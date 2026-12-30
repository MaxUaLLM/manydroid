use std::path::{Path, PathBuf};
use std::process::Command;

pub const BUILD_SHA: &str = env!("TINYDROID_SHA");
const API_URL: &str = "https://api.github.com/repos/Witnull/droidgame/releases/tags/latest";
#[cfg(windows)]
const ASSET: &str = "manydroid-windows-x86_64.zip";
#[cfg(not(windows))]
const ASSET: &str = "manydroid-linux-x86_64.tar.xz";
#[cfg(windows)]
const CURL: &str = "curl.exe";
#[cfg(not(windows))]
const CURL: &str = "curl";
#[cfg(windows)]
const TAR: &str = "tar.exe";
#[cfg(not(windows))]
const TAR: &str = "tar";

fn base_dir() -> Option<PathBuf> { std::env::current_exe().ok()?.parent().map(Path::to_path_buf) }

pub fn cleanup_in(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir.join(".update-tmp"));
    let _ = std::fs::remove_dir_all(dir.join("image.old"));
    for name in ["tinydroid.exe.old", "manydroid.exe.old", "tinydroid.old", "manydroid.old"] {
        let _ = std::fs::remove_file(dir.join(name));
    }
}

pub fn cleanup() {
    if let Some(d) = base_dir() { cleanup_in(&d); }
}

pub fn parse_release(json: &str, asset: &str) -> Option<(String, String)> {
    let sha = json.find("Commit ").and_then(|i| {
        let s: String = json[i + 7..].chars().take_while(|c| c.is_ascii_hexdigit()).collect();
        (s.len() >= 7).then(|| s[..7].to_ascii_lowercase())
    })?;
    let needle = format!("/{asset}\"");
    let end = json.find(&needle)? + needle.len() - 1;
    let start = json[..end].rfind('"')? + 1;
    let url = json[start..end].to_string();
    if !url.starts_with("https://") { return None; }
    Some((sha, url))
}

pub fn check_now() -> Result<Option<(String, String)>, String> {
    let out = Command::new(CURL)
        .args(["-fsSL", "--max-time", "8", "-H", "User-Agent: tinydroid-updater", API_URL])
        .output()
        .map_err(|e| format!("curl: {e}"))?;
    if !out.status.success() { return Err("Could not reach update server".into()); }
    let body = String::from_utf8_lossy(&out.stdout);
    let Some((sha, url)) = parse_release(&body, ASSET) else { return Ok(None); };
    if sha.eq_ignore_ascii_case(BUILD_SHA) { Ok(None) } else { Ok(Some((sha, url))) }
}

pub fn check_async(on_found: impl FnOnce(String, String) + Send + 'static) {
    std::thread::spawn(move || {
        if let Ok(Some((sha, url))) = check_now() { on_found(sha, url); }
    });
}

fn find_root(dir: &Path) -> Option<PathBuf> {
    let exe = if cfg!(windows) { "tinydroid.exe" } else { "tinydroid" };
    if dir.join(exe).is_file() && dir.join("image").is_dir() { return Some(dir.to_path_buf()); }
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        let p = entry.path();
        if p.is_dir() && p.join(exe).is_file() && p.join("image").is_dir() { return Some(p); }
    }
    None
}

pub fn apply(url: &str) -> Result<PathBuf, String> {
    let dir = base_dir().ok_or("Cannot find install directory")?;
    let tmp = dir.join(".update-tmp");
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(tmp.join("new")).map_err(|e| format!("mkdir: {e}"))?;
    let pkg = tmp.join(ASSET);
    let st = Command::new(CURL)
        .args(["-fsSL", "--max-time", "120", "-o"])
        .arg(&pkg)
        .arg(url)
        .status()
        .map_err(|e| { let _ = std::fs::remove_dir_all(&tmp); format!("download: {e}") })?;
    if !st.success() { let _ = std::fs::remove_dir_all(&tmp); return Err("Update download failed".into()); }
    let st = Command::new(TAR)
        .args(["-xf"])
        .arg(&pkg)
        .arg("-C")
        .arg(tmp.join("new"))
        .status()
        .map_err(|e| { let _ = std::fs::remove_dir_all(&tmp); format!("extract: {e}") })?;
    if !st.success() { let _ = std::fs::remove_dir_all(&tmp); return Err("Update extract failed".into()); }
    let src = find_root(&tmp.join("new")).ok_or_else(|| { let _ = std::fs::remove_dir_all(&tmp); "Invalid update archive".to_string() })?;
    cleanup_in(&dir);
    let bins: &[&str] = if cfg!(windows) { &["tinydroid.exe", "manydroid.exe"] } else { &["tinydroid", "manydroid"] };
    for b in bins {
        let cur = dir.join(b);
        let nxt = src.join(b);
        if nxt.is_file() {
            if cur.exists() { let _ = std::fs::rename(&cur, dir.join(format!("{b}.old"))); }
            std::fs::rename(&nxt, &cur).map_err(|e| format!("replace {b}: {e}"))?;
        }
    }
    let cur_img = dir.join("image");
    let nxt_img = src.join("image");
    if nxt_img.is_dir() {
        if cur_img.exists() { let _ = std::fs::rename(&cur_img, dir.join("image.old")); }
        std::fs::rename(&nxt_img, &cur_img).map_err(|e| format!("replace image: {e}"))?;
    }
    let _ = std::fs::remove_dir_all(&tmp);
    Ok(dir.join(bins[0]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_release_extracts_sha_and_asset_url() {
        let sample = r#"{"tag_name":"latest","body":"Commit 85c3cec","assets":[{"browser_download_url":"https://github.com/Witnull/droidgame/releases/download/latest/manydroid-windows-x86_64.zip"},{"browser_download_url":"https://github.com/Witnull/droidgame/releases/download/latest/manydroid-linux-x86_64.tar.xz"}]}"#;
        let (sha, url) = parse_release(sample, "manydroid-windows-x86_64.zip").unwrap();
        assert_eq!(sha, "85c3cec");
        assert!(url.ends_with("/manydroid-windows-x86_64.zip"));
        assert_eq!(parse_release("{}", "manydroid-windows-x86_64.zip"), None);
    }

    #[test]
    fn cleanup_removes_all_old_residue() {
        let d = std::env::temp_dir().join(format!("tinydroid-upd-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join(".update-tmp/new")).unwrap();
        std::fs::create_dir_all(d.join("image.old/system")).unwrap();
        std::fs::write(d.join("tinydroid.exe.old"), b"old").unwrap();
        std::fs::write(d.join("manydroid.exe.old"), b"old").unwrap();
        std::fs::write(d.join("tinydroid.exe"), b"keep").unwrap();
        cleanup_in(&d);
        assert!(!d.join(".update-tmp").exists());
        assert!(!d.join("image.old").exists());
        assert!(!d.join("tinydroid.exe.old").exists());
        assert!(!d.join("manydroid.exe.old").exists());
        assert!(d.join("tinydroid.exe").exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
