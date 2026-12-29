//! The claim of a device (crate::one) on Linux: two locks on the file `.lock` in its data folder. As many devices run beside each other as there are folders; two in one folder would write over each
//! other's databases. The kernel lets go of the locks when the process ends, however it ends. One of them (fcntl) belongs to the process. Who has it can pass on the open file, but not the lock,
//! and a process that replaces itself with the next app (`again`) keeps it. But it goes when the process closes the same file anywhere else. The other one (flock) belongs to the open file and
//! lasts until `look` has got the first one back.
use super::sock;
use crate::one::Claim;
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::sync::atomic::*;
use std::sync::Mutex;

/// The file of this device
static NODE: Mutex<String> = Mutex::new(String::new());
fn node() -> String { NODE.lock().unwrap().clone() }
/// Which folder it is about, before anything else here
pub fn at_folder(data: &str) { *NODE.lock().unwrap() = std::path::absolute(data).unwrap_or(data.into()).join(".lock").to_string_lossy().into_owned(); }
/// It stays open for as long as this process is the device. (More than once if somebody has put another one in its place)
static HELD: Mutex<Vec<i32>> = Mutex::new(Vec::new());
fn last() -> i32 { std::io::Error::last_os_error().raw_os_error().unwrap_or(5) }
/// Where the system shows an open file of this process
fn at(s: i32) -> String { format!("/proc/self/fd/{s}") }
/// Which file is that? None: it is not there, or no file
fn which(p: &str) -> Option<(u64, u64)> { let m = std::fs::metadata(p).ok()?; m.is_file().then(|| (m.dev(), m.ino())) }
fn open(make: bool) -> i32 { let Ok(p) = std::ffi::CString::new(node()) else { return -1 }; unsafe { libc::open(p.as_ptr(), libc::O_RDWR | libc::O_CLOEXEC | if make { libc::O_CREAT } else { 0 }, 0o600) } }
fn whole() -> libc::flock { libc::flock { l_type: libc::F_WRLCK as _, l_whence: libc::SEEK_SET as _, l_start: 0, l_len: 0, l_pid: 0 } }
/// Get both locks. Whoever has them already gets them again. 0, or why not; EAGAIN: somebody else has one of them
fn lock(s: i32) -> i32 { if unsafe { libc::flock(s, libc::LOCK_EX | libc::LOCK_NB) == 0 && libc::fcntl(s, libc::F_SETLK, &whole()) == 0 } { 0 } else { last() } }
pub fn claim() -> Claim {
    let me = std::process::id() as i32;
    let n = node();
    let mut held = HELD.lock().unwrap();
    if let Some(d) = std::path::Path::new(&n).parent() { let _ = std::fs::create_dir_all(d); }
    let here = which(&n);
    // If this process has replaced itself, it has them already. What somebody else has passed on is not marked with its number, and stays as it is
    *held = std::fs::read_dir("/proc/self/fd").into_iter().flatten().flatten().filter_map(|e| e.file_name().to_str()?.parse().ok()).filter(|s| here.is_some() && which(&at(*s)) == here && unsafe { libc::fcntl(*s, libc::F_GETOWN) } == me).collect();
    let heir = !held.is_empty();
    for s in held.iter() { sock::alone(*s); if lock(*s) == libc::EAGAIN { return Claim::Taken; } }
    if !heir {
        let s = open(true);
        let e = if s < 0 { last() } else { lock(s) };
        if e != 0 { if s >= 0 { sock::close(s); } return if e == libc::EAGAIN { Claim::Taken } else { Claim::Unknown(format!("{n}: {}", std::io::Error::from_raw_os_error(e))) }; }
        unsafe { libc::fcntl(s, libc::F_SETOWN, me); }
        held.push(s);
    }
    if heir { Claim::Heir } else { Claim::New }
}
/// This process is about to replace itself, and keeps them.
pub fn keep() { for s in HELD.lock().unwrap().iter() { if which(&at(*s)).is_some() { super::inherit(*s); } } }
/// Is it still there, or here again? It can go away by mistake once, not twice. (Where the folder cannot be locked nobody has asked for more)
pub fn look() -> bool {
    static LOST: AtomicBool = AtomicBool::new(false);
    let here = which(&node());
    let mine: Vec<i32> = HELD.lock().unwrap().clone();
    let there = mine.iter().all(|s| lock(*s) != libc::EAGAIN) && (mine.is_empty() || here.is_none() || mine.iter().any(|s| which(&at(*s)) == here));
    there || !LOST.swap(true, Ordering::Relaxed) && matches!(claim(), Claim::New | Claim::Heir)
}
/// The process that has it, if one can see it from here. (Not for the device itself: it would lose a lock by closing the node)
pub fn whose() -> Option<i32> {
    let (s, mut l) = (open(false), whole());
    if s < 0 { return None; }
    let r = unsafe { libc::fcntl(s, libc::F_GETLK, &mut l) };
    sock::close(s);
    (r == 0 && l.l_type != libc::F_UNLCK as i16 && l.l_pid > 0).then_some(l.l_pid)
}
/// Has the device started this process, with this same program? Or has a program of an app that it has started: those may start others, too, and all of them up to the device are this
/// same program.
pub fn child() -> bool {
    let file = |p: &str| std::fs::metadata(format!("/proc/{p}/exe")).map(|m| (m.dev(), m.ino())).ok();
    // (behind its name, in which anything may stand)
    let parent = |p: i32| std::fs::read_to_string(format!("/proc/{p}/stat")).ok()?.rsplit_once(") ")?.1.split(' ').nth(1)?.parse::<i32>().ok();
    let Some(me) = file("self") else { return false };
    let up: Vec<i32> = std::iter::successors(Some(std::os::unix::process::parent_id() as i32), |p| parent(*p)).take_while(|p| file(&p.to_string()) == Some(me)).collect();
    !up.is_empty() && whose().is_some_and(|p| up.contains(&p))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Another process gets a folder of its own, and not the one that is taken.
    #[test]
    fn folders() {
        let t = std::env::temp_dir().join(format!("manydroid-one-{}", std::process::id()));
        let other = |d: &str| std::process::Command::new("flock").args(["-n", &t.join(d).join(".lock").to_string_lossy(), "true"]).status().map(|s| s.success());
        at_folder(&t.join("a").to_string_lossy());
        assert!(matches!(claim(), Claim::New) && look());
        std::fs::create_dir_all(t.join("b")).unwrap();
        if let (Ok(a), Ok(b)) = (other("a"), other("b")) { assert_eq!((a, b), (false, true)); }
        assert!(matches!(claim(), Claim::Heir) && look());
        let _ = std::fs::remove_dir_all(&t);
    }
}
