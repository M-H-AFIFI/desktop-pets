//! Looks for a newer release on GitHub. It runs on its own thread, never
//! blocks the pets and keeps quiet when anything goes wrong: no network, a
//! proxy in the way, or a repository that isn't public yet.

use std::ptr::null_mut;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Networking::WinHttp::*;
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use super::util::wide;
use crate::activity::json_field;

pub const MSG: u32 = WM_APP + 2;
pub const RELEASES: &str = "https://github.com/M-H-AFIFI/desktop-pets/releases";

pub enum Outcome {
    Latest { tag: String, url: String },
    Failed,
}

/// Starts a check; the answer arrives at `hwnd` as `MSG` with a boxed
/// `Outcome` in lParam.
pub fn check(hwnd: HWND) {
    let hwnd = hwnd as usize;
    std::thread::spawn(move || {
        let outcome = fetch().map_or(Outcome::Failed, |(tag, url)| Outcome::Latest { tag, url });
        let ptr = Box::into_raw(Box::new(outcome));
        if unsafe { PostMessageW(hwnd as HWND, MSG, 0, ptr as isize) } == 0 {
            drop(unsafe { Box::from_raw(ptr) });
        }
    });
}

/// Only release pages of this repository are ever opened.
pub fn safe_url(url: &str) -> String {
    if url.starts_with("https://github.com/M-H-AFIFI/desktop-pets/releases/") {
        url.to_string()
    } else {
        format!("{RELEASES}/latest")
    }
}

struct Handle(*mut core::ffi::c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

fn fetch() -> Option<(String, String)> {
    let agent = wide(&format!("DesktopPets/{}", env!("CARGO_PKG_VERSION")));
    let host = wide("api.github.com");
    let path = wide("/repos/M-H-AFIFI/desktop-pets/releases/latest");
    let verb = wide("GET");
    let headers = wide("Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28");
    unsafe {
        let session = Handle(WinHttpOpen(agent.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null_mut(), null_mut(), 0));
        if session.0.is_null() {
            return None;
        }
        WinHttpSetTimeouts(session.0, 5000, 5000, 10000, 10000);
        let conn = Handle(WinHttpConnect(session.0, host.as_ptr(), 443, 0));
        if conn.0.is_null() {
            return None;
        }
        let req = Handle(WinHttpOpenRequest(conn.0, verb.as_ptr(), path.as_ptr(), null_mut(), null_mut(), null_mut(), WINHTTP_FLAG_SECURE));
        if req.0.is_null() {
            return None;
        }
        WinHttpAddRequestHeaders(req.0, headers.as_ptr(), u32::MAX, WINHTTP_ADDREQ_FLAG_ADD);
        if WinHttpSendRequest(req.0, null_mut(), 0, null_mut(), 0, 0, 0) == 0 || WinHttpReceiveResponse(req.0, null_mut()) == 0 {
            return None;
        }
        let mut status = 0u32;
        let mut size = 4u32;
        WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null_mut(),
            (&mut status as *mut u32).cast(),
            &mut size,
            null_mut(),
        );
        // 404 is what a private repository or one with no releases looks like
        if status != 200 {
            return None;
        }
        let mut body = Vec::new();
        let mut buf = [0u8; 8192];
        while body.len() < 256 * 1024 {
            let mut n = 0u32;
            if WinHttpReadData(req.0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut n) == 0 || n == 0 {
                break;
            }
            body.extend_from_slice(&buf[..n as usize]);
        }
        let text = String::from_utf8_lossy(&body);
        let tag = json_field(&text, "tag_name")?.to_string();
        let url = json_field(&text, "html_url").map(safe_url).unwrap_or_else(|| format!("{RELEASES}/latest"));
        Some((tag, url))
    }
}
