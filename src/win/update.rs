//! Looks for a newer release on GitHub and, when asked, downloads its setup
//! and checks it against the release's published checksum. Everything runs on
//! its own thread, never blocks the pets and keeps quiet when anything goes
//! wrong: no network, a proxy in the way, or a release without a setup.

use std::path::PathBuf;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Networking::WinHttp::*;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, SW_SHOWNORMAL, WM_APP};

use super::util::wide;
use crate::activity::json_field;
use crate::sha256::{parse_sum, Sha256};
use crate::version::{has_download, plain_tag, running_tag};

pub const MSG: u32 = WM_APP + 2;
pub const RELEASES: &str = "https://github.com/M-H-AFIFI/desktop-pets/releases";

/// A setup bigger than this isn't ours.
const MAX_SETUP: usize = 64 * 1024 * 1024;

pub enum Outcome {
    Latest {
        tag: String,
        url: String,
    },
    Failed,
    /// How much of the setup has arrived, 0 to 100.
    Progress(u8),
    /// The setup is on disk and matches its checksum.
    Ready(PathBuf),
    DownloadFailed,
}

fn post(hwnd: usize, outcome: Outcome) {
    let ptr = Box::into_raw(Box::new(outcome));
    if unsafe { PostMessageW(hwnd as HWND, MSG, 0, ptr as isize) } == 0 {
        drop(unsafe { Box::from_raw(ptr) });
    }
}

/// Starts a check; the answer arrives at `hwnd` as `MSG` with a boxed
/// `Outcome` in lParam.
pub fn check(hwnd: HWND) {
    let hwnd = hwnd as usize;
    std::thread::spawn(move || {
        let outcome = latest().map_or(Outcome::Failed, |(tag, url)| Outcome::Latest { tag, url });
        post(hwnd, outcome);
    });
}

/// Starts downloading the setup of release `tag`. Progress and the result
/// arrive at `hwnd` the same way as a check's answer.
pub fn download(hwnd: HWND, tag: &str) {
    let hwnd = hwnd as usize;
    let tag = tag.to_string();
    std::thread::spawn(move || {
        let outcome = fetch_setup(hwnd, &tag).map_or(Outcome::DownloadFailed, Outcome::Ready);
        post(hwnd, outcome);
    });
}

/// Runs a downloaded setup as an update: it shows only its progress, keeps
/// the install folder and the Start menu entry, matches "Start with Windows"
/// to `autostart` and opens the new version when it's done.
pub fn install(setup: &std::path::Path, autostart: bool) -> bool {
    let tasks = if autostart { "startup" } else { "!startup" };
    let params = format!("/SILENT /SUPPRESSMSGBOXES /NORESTART /SP- /UPDATE=1 /MERGETASKS=\"{tasks}\"");
    let file = wide(&setup.to_string_lossy());
    let params = wide(&params);
    let verb = wide("open");
    let r = unsafe { ShellExecuteW(null_mut(), verb.as_ptr(), file.as_ptr(), params.as_ptr(), null_mut(), SW_SHOWNORMAL) };
    r as isize > 32
}

/// Where a download waits to be installed. Cleared at start, once the setup
/// that used it has long finished.
pub fn download_dir() -> PathBuf {
    std::env::temp_dir().join("DesktopPets-update")
}

pub fn clear_downloads() {
    let _ = std::fs::remove_dir_all(download_dir());
}

pub fn setup_name(tag: &str) -> String {
    format!("desktop-pets-{tag}-setup.exe")
}

/// Only release pages of this repository are ever opened.
pub fn safe_url(url: &str) -> String {
    if url.starts_with("https://github.com/M-H-AFIFI/desktop-pets/releases/") {
        url.to_string()
    } else {
        format!("{RELEASES}/latest")
    }
}

fn latest() -> Option<(String, String)> {
    let body = get(
        "api.github.com",
        "/repos/M-H-AFIFI/desktop-pets/releases/latest",
        "Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28",
        256 * 1024,
        &mut |_, _| {},
    )?;
    let text = String::from_utf8_lossy(&body);
    let mut tag = json_field(&text, "tag_name")?.to_string();
    let url = json_field(&text, "html_url").map(safe_url).unwrap_or_else(|| format!("{RELEASES}/latest"));
    // A release whose setup isn't up yet isn't one we can install.
    if !has_download(&text, &tag, &setup_name(&tag)) {
        tag = running_tag();
    }
    Some((tag, url))
}

fn fetch_setup(hwnd: usize, tag: &str) -> Option<PathBuf> {
    if !plain_tag(tag) {
        return None;
    }
    let name = setup_name(tag);
    let base = format!("/M-H-AFIFI/desktop-pets/releases/download/{tag}/{name}");
    let sum = get("github.com", &format!("{base}.sha256"), "", 4096, &mut |_, _| {})?;
    let want = parse_sum(&String::from_utf8_lossy(&sum))?;

    let mut shown = 0u8;
    let exe = get("github.com", &base, "", MAX_SETUP, &mut |got, total| {
        if total > 0 {
            let pct = ((got as u64 * 100) / total as u64).min(100) as u8;
            if pct != shown {
                shown = pct;
                post(hwnd, Outcome::Progress(pct));
            }
        }
    })?;
    if !exe.starts_with(b"MZ") {
        return None;
    }
    let mut hash = Sha256::new();
    hash.update(&exe);
    if hash.hex() != want {
        return None;
    }
    let dir = download_dir();
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(name);
    std::fs::write(&path, &exe).ok()?;
    Some(path)
}

struct Handle(*mut core::ffi::c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

/// GETs `https://{host}{path}`, following redirects, and returns the body
/// when the answer is 200 and no bigger than `limit`. `progress` hears the
/// bytes so far and the full size, when the server gives it.
fn get(host: &str, path: &str, headers: &str, limit: usize, progress: &mut dyn FnMut(usize, usize)) -> Option<Vec<u8>> {
    let agent = wide(&format!("DesktopPets/{}", env!("CARGO_PKG_VERSION")));
    let host = wide(host);
    let path = wide(path);
    let verb = wide("GET");
    let headers = wide(headers);
    unsafe {
        let session = Handle(WinHttpOpen(agent.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null_mut(), null_mut(), 0));
        if session.0.is_null() {
            return None;
        }
        WinHttpSetTimeouts(session.0, 5000, 10000, 15000, 30000);
        let conn = Handle(WinHttpConnect(session.0, host.as_ptr(), 443, 0));
        if conn.0.is_null() {
            return None;
        }
        let req = Handle(WinHttpOpenRequest(conn.0, verb.as_ptr(), path.as_ptr(), null_mut(), null_mut(), null_mut(), WINHTTP_FLAG_SECURE));
        if req.0.is_null() {
            return None;
        }
        if headers.len() > 1 {
            WinHttpAddRequestHeaders(req.0, headers.as_ptr(), u32::MAX, WINHTTP_ADDREQ_FLAG_ADD);
        }
        if WinHttpSendRequest(req.0, null_mut(), 0, null_mut(), 0, 0, 0) == 0 || WinHttpReceiveResponse(req.0, null_mut()) == 0 {
            return None;
        }
        // 404 is what a release without this file, or a private repository, looks like
        if query_number(req.0, WINHTTP_QUERY_STATUS_CODE) != Some(200) {
            return None;
        }
        let total = query_number(req.0, WINHTTP_QUERY_CONTENT_LENGTH).unwrap_or(0) as usize;
        if total > limit {
            return None;
        }
        let mut body = Vec::with_capacity(total);
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let mut n = 0u32;
            if WinHttpReadData(req.0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut n) == 0 {
                return None;
            }
            if n == 0 {
                break;
            }
            body.extend_from_slice(&buf[..n as usize]);
            if body.len() > limit {
                return None;
            }
            progress(body.len(), total);
        }
        if total > 0 && body.len() != total {
            return None;
        }
        Some(body)
    }
}

unsafe fn query_number(req: *mut core::ffi::c_void, what: u32) -> Option<u32> {
    let mut value = 0u32;
    let mut size = 4u32;
    let ok = WinHttpQueryHeaders(req, what | WINHTTP_QUERY_FLAG_NUMBER, null_mut(), (&mut value as *mut u32).cast(), &mut size, null_mut());
    (ok != 0).then_some(value)
}
