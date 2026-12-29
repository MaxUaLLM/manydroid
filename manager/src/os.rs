//! What differs between Linux and Windows
use std::path::Path;
use std::process::Command;

/// Memory in bytes, and seconds of work so far
pub struct Load { pub ram: u64, pub cpu: f64 }

#[cfg(unix)]
mod sys {
    use super::*;
    /// The device outlives the manager: it gets a session of its own
    pub fn detach(c: &mut Command) { use std::os::unix::process::CommandExt; unsafe { c.pre_exec(|| { libc::setsid(); Ok(()) }); } }
    /// Is this process still the device with this folder? A number can belong to somebody else by now.
    pub fn alive(pid: u32, data: &Path) -> bool {
        let d = data.to_string_lossy();
        for _ in 0..500 {
            let Ok(l) = std::fs::read(format!("/proc/{pid}/cmdline")) else { return false };
            if !l.is_empty() { return l.split(|b| *b == 0).any(|a| a == d.as_bytes()); }
            // nothing there: it has ended and nobody has taken note of that yet, or it is just being replaced by the process for another app
            let t = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
            if !t.rsplit_once(") ").is_some_and(|x| !x.1.starts_with(['Z', 'X'])) { return false; }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        true
    }
    pub fn stop(pid: u32, hard: bool) { unsafe { libc::kill(pid as i32, if hard { libc::SIGKILL } else { libc::SIGTERM }); } }
    pub fn load(pid: u32) -> Option<Load> {
        // Pss would be fairer to what devices share, but needs a walk through all pages; what is private is what one more device costs
        let s = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
        let kb = |k: &str| s.lines().find_map(|l| l.strip_prefix(k)?.trim().trim_end_matches(" kB").parse::<u64>().ok()).unwrap_or(0);
        let t = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        let w: Vec<&str> = t.rsplit_once(") ")?.1.split(' ').collect();
        let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) }.max(1) as f64;
        Some(Load { ram: kb("VmRSS:") << 10, cpu: (w.get(11)?.parse::<f64>().ok()? + w.get(12)?.parse::<f64>().ok()?) / hz })
    }
    pub fn browse(url: &str) { let _ = Command::new("xdg-open").arg(url).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn(); }
    pub fn home() -> std::path::PathBuf {
        let v = |k: &str| std::env::var_os(k).filter(|x| !x.is_empty()).map(std::path::PathBuf::from);
        v("XDG_DATA_HOME").or_else(|| v("HOME").map(|h| h.join(".local/share"))).unwrap_or_else(|| ".".into()).join("manydroid")
    }
}

#[cfg(windows)]
mod sys {
    use super::*;
    use std::os::windows::process::CommandExt;
    type H = isize;
    #[repr(C)] #[derive(Default)] struct Memory { size: u32, faults: u32, peak: usize, set: usize, rest: [usize; 7] }
    #[repr(C)] struct Program { size: u32, usage: u32, pid: u32, heap: usize, module: u32, threads: u32, parent: u32, pri: i32, flags: u32, exe: [u16; 260] }
    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> H;
        fn CloseHandle(h: H) -> i32;
        fn GetStdHandle(which: u32) -> H;
        fn SetHandleInformation(h: H, which: u32, to: u32) -> i32;
        fn GetExitCodeProcess(h: H, code: *mut u32) -> i32;
        fn GetProcessTimes(h: H, made: *mut u64, ended: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
        fn K32GetProcessMemoryInfo(h: H, m: *mut Memory, n: u32) -> i32;
        fn CreateToolhelp32Snapshot(what: u32, pid: u32) -> H;
        fn Process32FirstW(l: H, p: *mut Program) -> i32;
        fn Process32NextW(l: H, p: *mut Program) -> i32;
    }
    /// No console, a group of its own; and what this program writes to stays with it. A device would inherit that, too, and whoever reads what a command prints would wait for as long as the device runs
    pub fn detach(c: &mut Command) { c.creation_flags(0x0800_0000 | 0x200); for k in [-10i32, -11, -12] { unsafe { SetHandleInformation(GetStdHandle(k as u32), 1, 0); } } }
    fn list() -> Vec<(u32, u32, bool)> {
        unsafe {
            let l = CreateToolhelp32Snapshot(2, 0);
            let (mut e, mut all): (Program, Vec<_>) = (std::mem::zeroed(), vec![]);
            e.size = std::mem::size_of::<Program>() as u32;
            let mut more = Process32FirstW(l, &mut e);
            while more != 0 { all.push((e.pid, e.parent, String::from_utf16_lossy(&e.exe).to_lowercase().starts_with("tinydroid"))); more = Process32NextW(l, &mut e); }
            CloseHandle(l);
            all
        }
    }
    /// A device is a chain of processes here, because none can replace itself: the first one waits for the others
    pub fn alive(pid: u32, _: &Path) -> bool {
        unsafe {
            let h = OpenProcess(0x1000, 0, pid);
            if h == 0 { return false; }
            let mut c = 0;
            let on = GetExitCodeProcess(h, &mut c) != 0 && c == 259;
            CloseHandle(h);
            on && list().iter().any(|p| p.0 == pid && p.2)
        }
    }
    pub fn stop(pid: u32, _: bool) { let _ = Command::new("taskkill").args(["/T", "/F", "/PID", &pid.to_string()]).creation_flags(0x0800_0000).output(); }
    pub fn load(pid: u32) -> Option<Load> {
        let (all, mut mine) = (list(), vec![pid]);
        let mut i = 0;
        while i < mine.len() { for p in &all { if p.1 == mine[i] && p.2 && !mine.contains(&p.0) { mine.push(p.0); } } i += 1; }
        let mut l = Load { ram: 0, cpu: 0. };
        for p in mine {
            unsafe {
                let h = OpenProcess(0x1000, 0, p);
                if h == 0 { continue; }
                let (mut m, mut t) = (Memory { size: std::mem::size_of::<Memory>() as u32, ..Default::default() }, [0u64; 4]);
                if K32GetProcessMemoryInfo(h, &mut m, m.size) != 0 { l.ram += m.set as u64; }
                let [a, b, c, d] = &mut t;
                if GetProcessTimes(h, a, b, c, d) != 0 { l.cpu += (*c + *d) as f64 / 1e7; }
                CloseHandle(h);
            }
        }
        Some(l)
    }
    pub fn browse(url: &str) { let _ = Command::new("explorer").arg(url).spawn(); }
    pub fn home() -> std::path::PathBuf { std::env::var_os("LOCALAPPDATA").map_or(".".into(), std::path::PathBuf::from).join("Manydroid") }
}
pub use sys::*;

/// Copy a folder with everything in it. Where the file system can, the copies share their blocks until one of them changes.
pub fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let (a, b, t) = (e.path(), to.join(e.file_name()), e.file_type()?);
        // the claim of a device is its own
        if e.file_name() == ".lock" { continue; }
        if t.is_dir() { copy(&a, &b)?; continue; }
        #[cfg(unix)]
        if t.is_symlink() { std::os::unix::fs::symlink(std::fs::read_link(&a)?, &b)?; continue; }
        if t.is_file() { std::fs::copy(&a, &b)?; }
    }
    Ok(())
}
