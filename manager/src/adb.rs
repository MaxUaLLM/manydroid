//! The part of the Android Debug Bridge that the manager needs, spoken straight to the port of a device: nobody has to install adb. One connection for one command.
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::{Duration, Instant};

const CNXN: u32 = 0x4e58_4e43;
const OPEN: u32 = 0x4e45_504f;
const OKAY: u32 = 0x5941_4b4f;
const WRTE: u32 = 0x4554_5257;
const CLSE: u32 = 0x4553_4c43;
/// The most that one message of ours carries
const PIECE: usize = 64 << 10;
/// No honest device sends more at once
const MOST: usize = 4 << 20;

pub struct Adb { s: TcpStream, to: u32, most: usize, end: Instant }

fn message(cmd: u32, a: u32, b: u32, data: &[u8]) -> Vec<u8> {
    let sum = data.iter().fold(0u32, |x, y| x.wrapping_add(*y as u32));
    let mut m = Vec::with_capacity(24 + data.len());
    for v in [cmd, a, b, data.len() as u32, sum, !cmd] { m.extend(v.to_le_bytes()); }
    m.extend(data);
    m
}

impl Adb {
    /// Connect and open a service, such as `shell:ls` or `exec:screencap -p`
    pub fn open(port: u16, service: &str, limit: Duration) -> Result<Adb, String> {
        let s = TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, port)), Duration::from_secs(3)).map_err(|e| format!("adb port {port}: {e}"))?;
        let _ = s.set_nodelay(true);
        let mut c = Adb { s, to: 0, most: PIECE, end: Instant::now() + limit };
        c.put(&message(CNXN, 0x0100_0000, 256 << 10, b"host::features=shell_v2\0"))?;
        loop {
            let (cmd, _, most, _) = c.get()?;
            if cmd == CNXN { c.most = PIECE.min(most.max(4096) as usize); break; }
        }
        c.put(&message(OPEN, 1, 0, format!("{service}\0").as_bytes()))?;
        loop {
            match c.get()? { (OKAY, to, _, _) => { c.to = to; return Ok(c); } (CLSE, ..) => return Err(format!("the device refused: {service}")), _ => {} }
        }
    }
    fn put(&mut self, d: &[u8]) -> Result<(), String> { let _ = self.s.set_write_timeout(Some(self.left()?)); self.s.write_all(d).map_err(|e| format!("adb: {e}")) }
    fn left(&self) -> Result<Duration, String> { self.end.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()).ok_or_else(|| "the device took too long to answer".into()) }
    fn get(&mut self) -> Result<(u32, u32, u32, Vec<u8>), String> {
        let mut h = [0u8; 24];
        self.fill(&mut h)?;
        let w = |i: usize| u32::from_le_bytes(h[i * 4..i * 4 + 4].try_into().unwrap());
        if w(5) != !w(0) || w(3) as usize > MOST { return Err("this port does not speak adb".into()); }
        let mut d = vec![0; w(3) as usize];
        self.fill(&mut d)?;
        Ok((w(0), w(1), w(2), d))
    }
    fn fill(&mut self, b: &mut [u8]) -> Result<(), String> {
        let mut n = 0;
        while n < b.len() {
            let _ = self.s.set_read_timeout(Some(self.left()?));
            match self.s.read(&mut b[n..]) {
                Ok(0) => return Err("the device closed the connection".into()),
                Ok(k) => n += k,
                Err(e) if matches!(e.kind(), std::io::ErrorKind::Interrupted) => {}
                Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => return Err("the device took too long to answer".into()),
                Err(e) => return Err(format!("adb: {e}")),
            }
        }
        Ok(())
    }
    /// Everything that the service says until it ends
    pub fn read(mut self) -> Result<Vec<u8>, String> { let mut all = vec![]; self.rest(&mut all)?; Ok(all) }
    fn rest(&mut self, all: &mut Vec<u8>) -> Result<(), String> {
        loop {
            match self.get()? { (WRTE, _, _, d) => { all.extend(d); let ok = message(OKAY, 1, self.to, &[]); self.put(&ok)?; } (CLSE, ..) => return Ok(()), _ => {} }
        }
    }
    /// Feed it from a file, then hear what it says
    pub fn feed(mut self, from: &mut dyn Read) -> Result<Vec<u8>, String> {
        let (mut all, mut b) = (vec![], vec![0; self.most]);
        loop {
            let n = from.read(&mut b).map_err(|e| e.to_string())?;
            if n == 0 { break; }
            let m = message(WRTE, 1, self.to, &b[..n]);
            self.put(&m)?;
            loop {
                match self.get()? { (OKAY, ..) => break, (WRTE, _, _, d) => { all.extend(d); let ok = message(OKAY, 1, self.to, &[]); self.put(&ok)?; } (CLSE, ..) => return Ok(all), _ => {} }
            }
        }
        self.rest(&mut all)?;
        Ok(all)
    }
}

/// What a command has printed, and the code it ended with. None: the device went over to another app in the middle of it
pub struct Said { pub text: String, pub code: Option<u8> }
/// The first thing that comes from a command that has begun
const BEGUN: &[u8] = b"-begun-\n";
/// The second version of the protocol for shells: pieces with a number in front that says what they are. What was printed, and the code of the end
fn pieces(mut d: &[u8]) -> (Vec<u8>, Option<u8>) {
    let (mut o, mut c) = (vec![], None);
    while d.len() >= 5 {
        let n = u32::from_le_bytes(d[1..5].try_into().unwrap()) as usize;
        let Some(p) = d.get(5..5 + n) else { break };
        match d[0] { 1 | 2 => o.extend(p), 3 => c = p.first().copied(), _ => {} }
        d = &d[5 + n..];
    }
    (o, c)
}
/// Run a command in the shell of the device. While the device goes over to another app, a new command is closed before it begins: such a one is sent again, and no other.
pub fn shell(port: u16, cmd: &str, limit: Duration) -> Result<Said, String> {
    let end = Instant::now() + limit;
    loop {
        let mut all = vec![];
        let r = Adb::open(port, &format!("shell,v2,raw:echo -begun-\n{cmd}"), end.saturating_duration_since(Instant::now())).and_then(|mut a| a.rest(&mut all));
        let (o, code) = pieces(&all);
        if let Some(o) = o.strip_prefix(BEGUN) { return if let (None, Err(e), true) = (code, r, Instant::now() >= end) { Err(e) } else { Ok(Said { text: String::from_utf8_lossy(o).into_owned(), code }) }; }
        if end.saturating_duration_since(Instant::now()) < Duration::from_millis(200) { return Err(r.err().unwrap_or_else(|| "the device did not take the command".into())); }
        std::thread::sleep(Duration::from_millis(100));
    }
}
/// The same for data, for something that may be done twice: again if nothing came, for the same reason
pub fn exec(port: u16, cmd: &str, limit: Duration) -> Result<Vec<u8>, String> {
    let end = Instant::now() + limit;
    loop {
        let r = Adb::open(port, &format!("exec:{cmd}"), end.saturating_duration_since(Instant::now())).and_then(Adb::read);
        if r.as_ref().is_ok_and(|d| !d.is_empty()) || end.saturating_duration_since(Instant::now()) < Duration::from_millis(200) { return r; }
        std::thread::sleep(Duration::from_millis(100));
    }
}
/// Put a word between quotes, so that the shell takes it as it is
pub fn quote(s: &str) -> String { format!("'{}'", s.replace('\'', "'\\''")) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn words() { assert_eq!(quote("it's; rm"), "'it'\\''s; rm'"); }
    #[test]
    fn what_a_command_says() {
        let p = |k: u8, d: &[u8]| [&[k][..], &(d.len() as u32).to_le_bytes(), d].concat();
        assert_eq!(pieces(&[p(1, b"a"), p(2, b"b"), p(3, &[7])].concat()), (b"ab".to_vec(), Some(7)));
        assert_eq!(pieces(&[p(1, b"a"), p(1, b"bcd")[..6].to_vec()].concat()), (b"a".to_vec(), None));
    }
    /// A device that closes the first command before it begins, and the second one in the middle: the first is sent again, the second is not
    #[test]
    fn a_device_that_goes_over_to_another_app() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let t = std::thread::spawn(move || {
            for n in 0..2 {
                let (s, _) = l.accept().unwrap(); let mut c = Adb { s, to: 1, most: PIECE, end: Instant::now() + Duration::from_secs(5) };
                c.get().unwrap(); c.put(&message(CNXN, 0, 4096, b"device::\0")).unwrap(); assert!(c.get().unwrap().3.ends_with(b"\ntap\0"));
                c.put(&message(OKAY, 5, 1, &[])).unwrap();
                if n == 1 { c.put(&message(WRTE, 5, 1, &[&[1, 8, 0, 0, 0][..], BEGUN].concat())).unwrap(); c.get().unwrap(); }
                c.put(&message(CLSE, 5, 1, &[])).unwrap();
            }
            l.set_nonblocking(true).unwrap(); std::thread::sleep(Duration::from_millis(300)); assert!(l.accept().is_err(), "a third time");
        });
        let r = shell(port, "tap", Duration::from_secs(5)).unwrap();
        assert_eq!((&r.text[..], r.code), ("", None)); t.join().unwrap();
    }
    #[test]
    fn a_device_that_lies_about_lengths() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || { let (mut s, _) = l.accept().unwrap(); let mut m = message(CNXN, 0, 0, &[]); m[12..16].copy_from_slice(&u32::MAX.to_le_bytes()); let _ = s.write_all(&m); std::thread::sleep(Duration::from_secs(1)); });
        assert!(Adb::open(port, "shell:ls", Duration::from_secs(5)).is_err());
    }
}
