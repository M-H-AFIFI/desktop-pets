//! The bits of Linux and macOS the pets need that aren't windows: where
//! settings live, the local time, playing a sound, showing a notification,
//! starting at login, looking for updates and talking to a running copy.

use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

use crate::sound::{Sound, Voice};

// ---- places -------------------------------------------------------------------

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/tmp"))
}

/// Where the settings and the pets' happiness are kept.
pub fn data_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    let dir = home().join("Library/Application Support/Desktop Pets");
    #[cfg(not(target_os = "macos"))]
    let dir = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => home().join(".config"),
    }
    .join("desktop-pets");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.ini")
}

pub fn saved_path() -> PathBuf {
    data_dir().join("state.ini")
}

pub fn stats_path() -> PathBuf {
    data_dir().join("stats.ini")
}

/// A folder only this user can read, for the socket and the sound files.
fn runtime_dir() -> PathBuf {
    #[cfg(not(target_os = "macos"))]
    if let Some(d) = std::env::var_os("XDG_RUNTIME_DIR") {
        let d = PathBuf::from(d);
        if d.is_dir() {
            return d;
        }
    }
    data_dir()
}

fn socket_path() -> PathBuf {
    runtime_dir().join("desktop-pets.sock")
}

/// Writes through a temporary file so a crash never leaves half a file.
pub fn write_file(path: &Path, text: &str) {
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

pub fn exe_path() -> String {
    std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_else(|_| "desktop-pets".into())
}

// ---- time ---------------------------------------------------------------------

#[repr(C)]
struct Tm {
    sec: i32,
    min: i32,
    hour: i32,
    mday: i32,
    mon: i32,
    year: i32,
    wday: i32,
    yday: i32,
    isdst: i32,
    gmtoff: std::ffi::c_long,
    zone: *const std::ffi::c_char,
}

extern "C" {
    fn time(t: *mut i64) -> i64;
    fn localtime_r(t: *const i64, out: *mut Tm) -> *mut Tm;
}

fn local_tm() -> Option<Tm> {
    let mut tm = Tm { sec: 0, min: 0, hour: 0, mday: 0, mon: 0, year: 0, wday: 0, yday: 0, isdst: 0, gmtoff: 0, zone: std::ptr::null() };
    // SAFETY: both pointers are to live locals; localtime_r only writes `tm`.
    let ok = unsafe {
        let now = time(std::ptr::null_mut());
        !localtime_r(&now, &mut tm).is_null()
    };
    ok.then_some(tm)
}

/// The hour and minute on the wall clock.
pub fn local_time() -> (u16, u16) {
    local_tm().map_or((12, 30), |t| (t.hour as u16, t.min as u16))
}

/// Today's year, month (1 for January) and day.
pub fn today() -> (u16, u16, u16) {
    local_tm().map_or((2026, 6, 1), |t| (t.year as u16 + 1900, t.mon as u16 + 1, t.mday as u16))
}

// ---- programs -----------------------------------------------------------------

fn on_path(name: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else { return false };
    std::env::split_paths(&path).any(|d| d.join(name).is_file())
}

fn spawn_quiet(cmd: &mut Command) -> Option<Child> {
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok()
}

/// Starts a helper and forgets about it. A thread waits for it so it
/// doesn't linger as a zombie.
fn run_detached(cmd: &mut Command) {
    if let Some(mut child) = spawn_quiet(cmd) {
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
}

pub fn notify(title: &str, body: &str) {
    #[cfg(target_os = "macos")]
    {
        let q = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        let script = format!("display notification \"{}\" with title \"{}\"", q(body), q(title));
        run_detached(Command::new("osascript").arg("-e").arg(script));
    }
    #[cfg(not(target_os = "macos"))]
    if on_path("notify-send") {
        run_detached(Command::new("notify-send").args(["-a", "Taskbar Companions", "--", title, body]));
    }
}

/// A small popup with an "Update now" and a "Later" button. The answer comes
/// back on the channel: true for update now. On macOS it's a little dialog;
/// on Linux it's a notification with buttons where the desktop supports them,
/// then zenity or kdialog, and a plain notification as the last resort.
pub fn ask_update(title: &str, body: &str) -> Receiver<bool> {
    let (tx, rx) = channel();
    let (title, body) = (title.to_string(), body.to_string());
    std::thread::spawn(move || {
        let _ = tx.send(ask_update_now(&title, &body));
    });
    rx
}

fn answered(cmd: &mut Command) -> Option<std::process::Output> {
    cmd.stdin(Stdio::null()).stderr(Stdio::null()).output().ok()
}

#[cfg(target_os = "macos")]
fn ask_update_now(title: &str, body: &str) -> bool {
    let q = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let script = format!(
        "display dialog \"{}\" with title \"{}\" buttons {{\"Later\", \"Update now\"}} \
         default button \"Update now\" cancel button \"Later\" with icon note giving up after 300",
        q(body),
        q(title)
    );
    answered(Command::new("osascript").arg("-e").arg(script))
        .is_some_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).contains("Update now"))
}

#[cfg(not(target_os = "macos"))]
fn ask_update_now(title: &str, body: &str) -> bool {
    // notify-send learned buttons in libnotify 0.7.9; older ones just fail
    if on_path("notify-send") {
        let mut cmd = Command::new("notify-send");
        cmd.args(["-a", "Taskbar Companions", "-u", "normal", "-A", "update=Update now", "-A", "later=Later", "--wait", "--", title, body]);
        if let Some(o) = answered(&mut cmd) {
            if o.status.success() {
                return String::from_utf8_lossy(&o.stdout).trim() == "update";
            }
        }
    }
    if on_path("zenity") {
        let text = format!("<b>{title}</b>\n\n{body}");
        let mut cmd = Command::new("zenity");
        cmd.args(["--question", "--title", "Taskbar Companions", "--ok-label", "Update now", "--cancel-label", "Later", "--width", "340"]);
        cmd.arg("--text").arg(text);
        if let Some(o) = answered(&mut cmd) {
            return o.status.success();
        }
    }
    if on_path("kdialog") {
        let mut cmd = Command::new("kdialog");
        cmd.args(["--title", "Taskbar Companions", "--yes-label", "Update now", "--no-label", "Later", "--yesno"]);
        cmd.arg(format!("{title}\n\n{body}"));
        if let Some(o) = answered(&mut cmd) {
            return o.status.success();
        }
    }
    notify(title, &format!("{body} Pick Update now in the tray menu."));
    false
}

/// Opens a web page in the browser. Only https pages are ever opened.
pub fn open(url: &str) {
    if !url.starts_with("https://") {
        return;
    }
    #[cfg(target_os = "macos")]
    run_detached(Command::new("open").arg(url));
    #[cfg(not(target_os = "macos"))]
    run_detached(Command::new("xdg-open").arg(url));
}

pub fn open_folder(dir: &Path) {
    #[cfg(target_os = "macos")]
    run_detached(Command::new("open").arg(dir));
    #[cfg(not(target_os = "macos"))]
    run_detached(Command::new("xdg-open").arg(dir));
}

// ---- sound --------------------------------------------------------------------

/// Sounds closer together than this would just sound like noise.
const GAP: f64 = 0.12;

/// Plays the pets' sounds through the system's own player: `paplay`,
/// `pw-play` or `aplay` on Linux, `afplay` on macOS. Like on Windows, only
/// one plays at a time and a bigger moment cuts off a smaller one.
pub struct Player {
    program: Option<(&'static str, &'static [&'static str])>,
    child: Option<Child>,
    slot: usize,
    until: f64,
    started: f64,
    priority: u8,
}

impl Player {
    pub fn new() -> Player {
        #[cfg(target_os = "macos")]
        let choices: &[(&str, &[&str])] = &[("afplay", &[])];
        #[cfg(not(target_os = "macos"))]
        let choices: &[(&str, &[&str])] = &[("paplay", &[]), ("pw-play", &[]), ("aplay", &["-q"])];
        let program = choices.iter().copied().find(|(name, _)| on_path(name));
        Player { program, child: None, slot: 0, until: f64::MIN, started: f64::MIN, priority: 0 }
    }

    pub fn play(&mut self, now: f64, sound: Sound, voice: Voice, pitch: f32, volume: f32, seed: u64) {
        let Some((program, args)) = self.program else { return };
        if volume <= 0.0 {
            return;
        }
        if now < self.until && sound.priority() <= self.priority {
            return;
        }
        if now - self.started < GAP && sound.priority() <= self.priority {
            return;
        }
        self.stop();
        let samples = sound.samples(voice, pitch, seed);
        let wav = crate::sound::to_wav(&samples, volume);
        // a few files in turn, so the one playing is never rewritten
        self.slot = (self.slot + 1) % 4;
        let path = runtime_dir().join(format!("desktop-pets-sound-{}.wav", self.slot));
        if std::fs::write(&path, wav).is_err() {
            return;
        }
        self.child = spawn_quiet(Command::new(program).args(args).arg(&path));
        if self.child.is_some() {
            self.started = now;
            self.until = now + samples.len() as f64 / crate::sound::RATE as f64;
            self.priority = sound.priority();
        }
    }

    pub fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            if matches!(c.try_wait(), Ok(None)) {
                let _ = c.kill();
            }
            let _ = c.wait();
        }
        self.until = f64::MIN;
        self.priority = 0;
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.stop();
        for i in 0..4 {
            let _ = std::fs::remove_file(runtime_dir().join(format!("desktop-pets-sound-{i}.wav")));
        }
    }
}

// ---- one copy at a time -------------------------------------------------------

/// Becomes the running copy: listens for messages from coding tools and
/// from a second launch. `None` when another copy is already running.
pub fn listen() -> Option<Receiver<String>> {
    let path = socket_path();
    if UnixStream::connect(&path).is_ok() {
        return None;
    }
    // left over from a copy that didn't shut down cleanly
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path).ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { continue };
            let _ = s.set_read_timeout(Some(Duration::from_millis(500)));
            let mut buf = Vec::new();
            let _ = Read::by_ref(&mut s).take(4096).read_to_end(&mut buf);
            if tx.send(String::from_utf8_lossy(&buf).into_owned()).is_err() {
                break;
            }
        }
    });
    Some(rx)
}

pub fn unlisten() {
    let _ = std::fs::remove_file(socket_path());
}

/// Sends one message to the running copy, if there is one.
pub fn send(msg: &str) {
    if let Ok(mut s) = UnixStream::connect(socket_path()) {
        let _ = s.set_write_timeout(Some(Duration::from_millis(500)));
        let _ = s.write_all(msg.as_bytes());
    }
}

/// What a coding tool pipes in, or nothing when there's no pipe.
pub fn read_piped_stdin(limit: usize, timeout: Duration) -> String {
    use std::io::IsTerminal;
    if std::io::stdin().is_terminal() {
        return String::new();
    }
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = std::io::stdin().take(limit as u64).read_to_end(&mut buf);
        let _ = tx.send(buf);
    });
    rx.recv_timeout(timeout).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
}

// ---- start at login -----------------------------------------------------------

#[cfg(target_os = "macos")]
fn autostart_path() -> PathBuf {
    home().join("Library/LaunchAgents/com.mhafifi.desktop-pets.plist")
}

#[cfg(not(target_os = "macos"))]
fn autostart_path() -> PathBuf {
    let config = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => home().join(".config"),
    };
    config.join("autostart/desktop-pets.desktop")
}

pub fn autostart() -> bool {
    autostart_path().is_file()
}

/// Gives the menu and login entries an older version wrote the app's new
/// name. The files keep their names so nothing else has to change.
#[cfg(not(target_os = "macos"))]
pub fn rename_entries() {
    let data = match std::env::var_os("XDG_DATA_HOME") {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => home().join(".local/share"),
    };
    for path in [data.join("applications/desktop-pets.desktop"), autostart_path()] {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Some(fixed) = renamed_entry(&text) {
                write_file(&path, &fixed);
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn renamed_entry(text: &str) -> Option<String> {
    let mut changed = false;
    let lines: Vec<&str> = text
        .lines()
        .map(|l| {
            if l == "Name=Desktop Pets" {
                changed = true;
                "Name=Taskbar Companions"
            } else {
                l
            }
        })
        .collect();
    changed.then(|| lines.join("\n") + "\n")
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn set_autostart(on: bool) {
    let path = autostart_path();
    if !on {
        let _ = std::fs::remove_file(path);
        return;
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let exe = exe_path();
    #[cfg(target_os = "macos")]
    let text = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n  <key>Label</key><string>com.mhafifi.desktop-pets</string>\n  <key>ProgramArguments</key><array><string>{}</string></array>\n  <key>RunAtLoad</key><true/>\n</dict>\n</plist>\n",
        xml_escape(&exe)
    );
    #[cfg(not(target_os = "macos"))]
    let text = {
        let _ = xml_escape;
        // the Exec line quotes the path in case it has spaces
        let quoted = format!("\"{}\"", exe.replace('\\', "\\\\").replace('"', "\\\"").replace('`', "\\`").replace('$', "\\$"));
        format!("[Desktop Entry]\nType=Application\nName=Taskbar Companions\nComment=Small pixel pets that live on your taskbar\nExec={quoted}\nIcon=desktop-pets\nTerminal=false\nX-GNOME-Autostart-enabled=true\n")
    };
    write_file(&path, &text);
}

// ---- updates ------------------------------------------------------------------

/// Asks GitHub for the newest release, off the main thread. The answer is
/// the tag and the release page, or `None` when the check didn't work.
pub fn latest_release() -> Receiver<Option<(String, String)>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let out = Command::new("curl")
            .args([
                "-fsSL",
                "--max-time",
                "20",
                "-H",
                "Accept: application/vnd.github+json",
                "-H",
                concat!("User-Agent: desktop-pets/", env!("CARGO_PKG_VERSION")),
                "https://api.github.com/repos/M-H-AFIFI/desktop-pets/releases/latest",
            ])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output();
        let found = out.ok().filter(|o| o.status.success()).and_then(|o| {
            let json = String::from_utf8_lossy(&o.stdout).into_owned();
            let mut tag = crate::activity::json_field(&json, "tag_name")?.to_string();
            let url = crate::activity::json_field(&json, "html_url").unwrap_or_default().to_string();
            // Nothing to offer until this platform's download is up.
            if !crate::version::has_download(&json, &tag, &super::update::asset(&tag)) {
                tag = crate::version::running_tag();
            }
            Some((tag, url))
        });
        let _ = tx.send(found);
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_reads() {
        let (h, m) = local_time();
        assert!(h < 24 && m < 60);
        let (y, m, d) = today();
        assert!(y >= 2026 && (1..=12).contains(&m) && (1..=31).contains(&d));
    }

    #[test]
    fn settings_live_in_a_folder_of_their_own() {
        assert!(config_path().ends_with("config.ini"));
        assert!(saved_path().parent() == config_path().parent());
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn old_menu_entries_get_the_new_name() {
        let old = "[Desktop Entry]\nType=Application\nName=Desktop Pets\nComment=Desktop Pets lives here\nExec=desktop-pets\n";
        let new = renamed_entry(old).expect("the name changes");
        assert!(new.contains("\nName=Taskbar Companions\n"));
        assert!(new.contains("Exec=desktop-pets\n"));
        assert!(renamed_entry(&new).is_none());
    }
}
