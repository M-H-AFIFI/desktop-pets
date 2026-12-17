//! Installing an update on Linux and macOS without a trip to the browser.
//!
//! The same files the release page offers are downloaded with curl, checked
//! against their .sha256 and unpacked next to the running copy. Then the old
//! copy is swapped out and the pets restart. Anything unexpected along the
//! way leaves the old copy alone and falls back to the release page.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver};

use crate::sha256::{parse_sum, Sha256};

const DOWNLOADS: &str = "https://github.com/M-H-AFIFI/desktop-pets/releases/download";

/// What the release calls this platform's download.
pub fn asset(tag: &str) -> String {
    if cfg!(target_os = "macos") {
        format!("desktop-pets-{tag}-macos.zip")
    } else {
        format!("desktop-pets-{tag}-linux-x64.tar.gz")
    }
}

/// Where the update goes: the binary on Linux, the whole app on macOS.
/// None when it can't be replaced in place, like an app macOS is running
/// from a read-only copy, or a binary that isn't ours to write over.
pub fn target() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    let target = if cfg!(target_os = "macos") {
        // .../Desktop Pets.app/Contents/MacOS/desktop-pets
        let app = exe.parent()?.parent()?.parent()?.to_path_buf();
        if app.extension()? != "app" || app.to_string_lossy().contains("/AppTranslocation/") {
            return None;
        }
        app
    } else {
        exe
    };
    writable(target.parent()?).then_some(target)
}

fn writable(dir: &Path) -> bool {
    let probe = dir.join(".desktop-pets-probe");
    let ok = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

/// Downloads, checks and puts the new version in place on a thread of its
/// own. The answer is None when it worked, or a short reason when it didn't.
pub fn install(tag: String, target: PathBuf, work: PathBuf) -> Receiver<Option<String>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _ = std::fs::remove_dir_all(&work);
        let result = std::fs::create_dir_all(&work)
            .map_err(|_| "couldn't make a folder for the download".to_string())
            .and_then(|_| fetch(&tag, &work))
            .and_then(|file| unpack(&file, &work))
            .and_then(|fresh| swap(&fresh, &target));
        let _ = std::fs::remove_dir_all(&work);
        let _ = tx.send(result.err());
    });
    rx
}

fn curl(url: &str, out: &Path, max_time: &str) -> bool {
    Command::new("curl")
        .args(["-fsSL", "--proto", "=https", "--max-time", max_time, "-o"])
        .arg(out)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn fetch(tag: &str, work: &Path) -> Result<PathBuf, String> {
    if !crate::version::plain_tag(tag) {
        return Err("the release has an odd name".into());
    }
    let name = asset(tag);
    let file = work.join(&name);
    let sum_file = work.join(format!("{name}.sha256"));
    let url = format!("{DOWNLOADS}/{tag}/{name}");
    if !curl(&format!("{url}.sha256"), &sum_file, "30") || !curl(&url, &file, "600") {
        return Err("the download didn't finish".into());
    }
    let want = std::fs::read_to_string(&sum_file).ok().and_then(|t| parse_sum(&t));
    let got = hash_file(&file);
    match (want, got) {
        (Some(w), Some(g)) if w == g => Ok(file),
        _ => Err("the download didn't match its checksum".into()),
    }
}

fn hash_file(path: &Path) -> Option<String> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).ok()?;
    let mut sha = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        sha.update(&buf[..n]);
    }
    Some(sha.hex())
}

fn unpack(file: &Path, work: &Path) -> Result<PathBuf, String> {
    let out = work.join("new");
    std::fs::create_dir_all(&out).map_err(|_| "couldn't unpack the update".to_string())?;
    let mut cmd = if cfg!(target_os = "macos") {
        let mut c = Command::new("ditto");
        c.args(["-x", "-k"]).arg(file).arg(&out);
        c
    } else {
        let mut c = Command::new("tar");
        c.arg("-xzf").arg(file).arg("-C").arg(&out);
        c
    };
    let ok = cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
    let fresh = if cfg!(target_os = "macos") {
        // the app folder may carry either name, so a later release can rename it
        ["Taskbar Companions.app", "Desktop Pets.app"]
            .iter()
            .map(|n| out.join(n))
            .find(|p| p.exists())
            .unwrap_or_else(|| out.join("Desktop Pets.app"))
    } else {
        out.join("desktop-pets").join("desktop-pets")
    };
    if ok && fresh.exists() {
        Ok(fresh)
    } else {
        Err("couldn't unpack the update".into())
    }
}

/// Moves the new copy in beside the old one first, so the last step is a
/// rename and a half-finished update can't leave the pets without a home.
fn swap(fresh: &Path, target: &Path) -> Result<(), String> {
    let dir = target.parent().ok_or("no folder to update")?;
    let name = target.file_name().ok_or("no file to update")?.to_string_lossy().into_owned();
    let staged = dir.join(format!(".{name}.new"));
    let _ = remove(&staged);
    copy(fresh, &staged).map_err(|_| "couldn't copy the new version in".to_string())?;

    if cfg!(target_os = "macos") {
        // a folder can't be renamed over another, so the old app steps aside
        let old = dir.join(format!(".{name}.old"));
        let _ = remove(&old);
        if std::fs::rename(target, &old).is_err() {
            let _ = remove(&staged);
            return Err("couldn't move the old version aside".into());
        }
        if std::fs::rename(&staged, target).is_err() {
            let _ = std::fs::rename(&old, target);
            let _ = remove(&staged);
            return Err("couldn't put the new version in place".into());
        }
        let _ = remove(&old);
    } else if std::fs::rename(&staged, target).is_err() {
        let _ = remove(&staged);
        return Err("couldn't put the new version in place".into());
    }
    Ok(())
}

fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    if cfg!(target_os = "macos") {
        // ditto keeps the app's signature and permissions as they were
        let ok = Command::new("ditto").arg(from).arg(to).stdin(Stdio::null()).status()?.success();
        return if ok { Ok(()) } else { Err(std::io::Error::other("ditto failed")) };
    }
    std::fs::copy(from, to)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(to, std::fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

fn remove(path: &Path) -> std::io::Result<()> {
    if path.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    }
}

/// Starts the new version once this one has quit and let go of its socket.
pub fn relaunch(target: &Path) {
    let script = if cfg!(target_os = "macos") { "sleep 2; open \"$0\"" } else { "sleep 2; exec \"$0\"" };
    let _ = Command::new("sh").args(["-c", script]).arg(target).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_for_the_file_the_release_has() {
        let name = asset("v1.4.0");
        if cfg!(target_os = "macos") {
            assert_eq!(name, "desktop-pets-v1.4.0-macos.zip");
        } else {
            assert_eq!(name, "desktop-pets-v1.4.0-linux-x64.tar.gz");
        }
    }

    #[test]
    fn hashes_files_like_sha256sum() {
        let dir = std::env::temp_dir().join(format!("pets-hash-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("abc");
        std::fs::write(&f, b"abc").unwrap();
        assert_eq!(hash_file(&f).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn odd_tags_are_never_downloaded() {
        let dir = std::env::temp_dir();
        assert!(fetch("v1.4.0/../../x", &dir).is_err());
        assert!(fetch("latest", &dir).is_err());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn swapping_replaces_the_binary_and_tidies_up() {
        let dir = std::env::temp_dir().join(format!("pets-swap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let old = dir.join("desktop-pets");
        let new = dir.join("fresh");
        std::fs::write(&old, b"old").unwrap();
        std::fs::write(&new, b"new").unwrap();
        swap(&new, &old).unwrap();
        assert_eq!(std::fs::read(&old).unwrap(), b"new");
        assert!(!dir.join(".desktop-pets.new").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
