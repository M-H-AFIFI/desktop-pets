//! Small Win32 helpers that don't belong anywhere in particular.

use std::path::PathBuf;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Storage::FileSystem::*;
use windows_sys::Win32::System::Console::*;
use windows_sys::Win32::System::DataExchange::*;
use windows_sys::Win32::System::LibraryLoader::*;
use windows_sys::Win32::System::Memory::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// UTF-16 with a trailing nul, for passing to the W functions.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Text that Windows hands over as a pointer, up to its closing zero.
pub unsafe fn from_wide_ptr(p: *const u16) -> String {
    let len = (0..32768).take_while(|&i| *p.add(i) != 0).count();
    String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
}

pub fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// Copies `s` into a fixed-size UTF-16 field, truncating if needed.
pub fn fill_wide(dst: &mut [u16], s: &str) {
    let mut n = 0;
    for c in s.encode_utf16() {
        if n + 1 >= dst.len() {
            break;
        }
        dst[n] = c;
        n += 1;
    }
    dst[n] = 0;
}

pub fn exe_path() -> String {
    let mut buf = vec![0u16; 1024];
    let n = unsafe { GetModuleFileNameW(null_mut(), buf.as_mut_ptr(), buf.len() as u32) } as usize;
    String::from_utf16_lossy(&buf[..n])
}

/// The path to put in hook commands. The Store package lives in a folder
/// named after its version, so there it's the command alias Windows keeps
/// in the user's WindowsApps folder instead.
pub fn command_path() -> String {
    if super::store::packaged() {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let alias = PathBuf::from(local).join(r"Microsoft\WindowsApps").join(super::store::ALIAS);
            return alias.to_string_lossy().into_owned();
        }
    }
    exe_path()
}

/// The 8.3 form of a path, so it can go on a command line without quotes.
/// Falls back to the long path if short names are turned off on that drive.
pub fn short_path(path: &str) -> String {
    if !path.contains(' ') {
        return path.to_string();
    }
    let long = wide(path);
    let mut buf = vec![0u16; 1024];
    let n = unsafe { GetShortPathNameW(long.as_ptr(), buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n >= buf.len() {
        return path.to_string();
    }
    String::from_utf16_lossy(&buf[..n])
}

/// `%APPDATA%\desktop-pets`, created on first use.
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("desktop-pets");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Writes through a temporary file so a crash never leaves half a config.
pub fn write_file(path: &std::path::Path, text: &str) {
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

pub fn local_hour() -> u16 {
    local_time().0
}

/// The hour and minute on the clock.
pub fn local_time() -> (u16, u16) {
    let mut t = SYSTEMTIME { wYear: 0, wMonth: 0, wDayOfWeek: 0, wDay: 0, wHour: 0, wMinute: 0, wSecond: 0, wMilliseconds: 0 };
    unsafe { GetLocalTime(&mut t) };
    (t.wHour, t.wMinute)
}

pub fn open_url(url: &str) {
    // only ever hand web addresses to the shell
    if !url.starts_with("https://") {
        return;
    }
    let verb = wide("open");
    let url = wide(url);
    unsafe { ShellExecuteW(null_mut(), verb.as_ptr(), url.as_ptr(), null(), null(), SW_SHOWNORMAL) };
}

/// Opens a page of the Settings app, such as `ms-settings:startupapps`.
pub fn open_settings(page: &str) {
    if !page.starts_with("ms-settings:") {
        return;
    }
    let verb = wide("open");
    let page = wide(page);
    unsafe { ShellExecuteW(null_mut(), verb.as_ptr(), page.as_ptr(), null(), null(), SW_SHOWNORMAL) };
}

pub fn copy_text(owner: HWND, text: &str) -> bool {
    let data = wide(text);
    let bytes = data.len() * 2;
    unsafe {
        if OpenClipboard(owner) == 0 {
            return false;
        }
        EmptyClipboard();
        let mem = GlobalAlloc(GMEM_MOVEABLE, bytes);
        let mut ok = false;
        if !mem.is_null() {
            let p = GlobalLock(mem) as *mut u16;
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(data.as_ptr(), p, data.len());
                GlobalUnlock(mem);
                // CF_UNICODETEXT; the clipboard owns the memory from here on
                ok = !SetClipboardData(13, mem).is_null();
            }
        }
        CloseClipboard();
        ok
    }
}

// ---- registry ---------------------------------------------------------------

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "DesktopPets";

fn reg_string(key: &str, value: &str) -> Option<String> {
    let (k, v) = (wide(key), wide(value));
    let mut buf = vec![0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    let err =
        unsafe { RegGetValueW(HKEY_CURRENT_USER, k.as_ptr(), v.as_ptr(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr().cast(), &mut size) };
    (err == ERROR_SUCCESS).then(|| from_wide(&buf))
}

fn reg_dword(key: &str, value: &str) -> Option<u32> {
    let (k, v) = (wide(key), wide(value));
    let mut out = 0u32;
    let mut size = 4u32;
    let err = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, k.as_ptr(), v.as_ptr(), RRF_RT_REG_DWORD, null_mut(), (&mut out as *mut u32).cast(), &mut size)
    };
    (err == ERROR_SUCCESS).then_some(out)
}

pub fn autostart_enabled() -> bool {
    if super::store::packaged() {
        return super::store::starts_with_windows();
    }
    reg_string(RUN_KEY, RUN_VALUE).is_some()
}

pub fn set_autostart(on: bool) {
    if super::store::packaged() {
        return super::store::set_starts_with_windows(on);
    }
    let (k, v) = (wide(RUN_KEY), wide(RUN_VALUE));
    unsafe {
        if on {
            let cmd = wide(&format!("\"{}\"", exe_path()));
            RegSetKeyValueW(HKEY_CURRENT_USER, k.as_ptr(), v.as_ptr(), REG_SZ, cmd.as_ptr().cast(), (cmd.len() * 2) as u32);
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, k.as_ptr(), v.as_ptr());
        }
    }
}

/// Whether apps should use the dark theme, as set in Windows personalisation.
pub fn system_prefers_dark() -> bool {
    reg_dword(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "AppsUseLightTheme") == Some(0)
}

// ---- console output for the command line modes -----------------------------

/// Prints to whatever is listening: a pipe or file if stdout is redirected,
/// otherwise the console we were started from. We're a GUI program, so there
/// is no console of our own.
pub fn print(text: &str) {
    unsafe {
        let mut out = GetStdHandle(STD_OUTPUT_HANDLE);
        let redirected = !out.is_null() && out != INVALID_HANDLE_VALUE && GetFileType(out) != FILE_TYPE_UNKNOWN;
        if !redirected {
            if AttachConsole(ATTACH_PARENT_PROCESS) == 0 {
                return;
            }
            let name = wide("CONOUT$");
            out = CreateFileW(name.as_ptr(), GENERIC_WRITE, FILE_SHARE_WRITE, null(), OPEN_EXISTING, 0, null_mut());
            if out == INVALID_HANDLE_VALUE {
                return;
            }
        }
        let bytes = text.as_bytes();
        let mut written = 0;
        WriteFile(out, bytes.as_ptr(), bytes.len() as u32, &mut written, null_mut());
    }
}

/// Reads hook input from stdin, but only if something was actually piped in.
/// Reading an interactive console would block forever.
pub fn read_piped_stdin(limit: usize, wait: std::time::Duration) -> String {
    unsafe {
        let h = GetStdHandle(STD_INPUT_HANDLE);
        if h.is_null() || h == INVALID_HANDLE_VALUE {
            return String::new();
        }
        let kind = GetFileType(h);
        if kind != FILE_TYPE_PIPE && kind != FILE_TYPE_DISK {
            return String::new();
        }
        // Read on a side thread so a caller that never closes the pipe can't
        // leave the hook hanging. Whatever arrived in time is enough.
        let handle = h as usize;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut data = Vec::new();
            let mut buf = [0u8; 4096];
            while data.len() < limit {
                let mut n = 0u32;
                if ReadFile(handle as HANDLE, buf.as_mut_ptr(), buf.len() as u32, &mut n, null_mut()) == 0 || n == 0 {
                    break;
                }
                data.extend_from_slice(&buf[..n as usize]);
            }
            data.truncate(limit);
            let _ = tx.send(data);
        });
        let data = rx.recv_timeout(wait).unwrap_or_default();
        String::from_utf8_lossy(&data).into_owned()
    }
}

pub fn loword(v: usize) -> u32 {
    (v & 0xffff) as u32
}

pub fn get_x(l: LPARAM) -> i32 {
    (l & 0xffff) as i16 as i32
}

pub fn get_y(l: LPARAM) -> i32 {
    ((l >> 16) & 0xffff) as i16 as i32
}

/// Today's year, month (1 to 12) and day.
pub fn today() -> (u16, u16, u16) {
    let mut t = SYSTEMTIME { wYear: 0, wMonth: 0, wDayOfWeek: 0, wDay: 0, wHour: 0, wMinute: 0, wSecond: 0, wMilliseconds: 0 };
    unsafe { GetLocalTime(&mut t) };
    (t.wYear, t.wMonth, t.wDay)
}

/// Whether "Animation effects" is switched off in Windows. The app's windows
/// keep still then.
pub fn prefers_still() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION};
    let mut on = 1i32;
    let ok = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&mut on as *mut i32).cast(), 0) };
    ok != 0 && on == 0
}

/// The program and window title of the window you're using, so the pets
/// can join in. `None` when it's the desktop, the taskbar or one of our own
/// windows, which say nothing about what you're doing. Nothing is kept.
pub fn foreground_app() -> Option<(String, String)> {
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId};
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let mut class = [0u16; 64];
        let n = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32);
        let class = from_wide(&class[..n.max(0) as usize]);
        if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 || pid == GetCurrentProcessId() {
            return None;
        }
        let mut title = [0u16; 512];
        let n = GetWindowTextW(hwnd, title.as_mut_ptr(), title.len() as i32);
        let title = from_wide(&title[..n.max(0) as usize]);
        Some((process_path(pid).unwrap_or_default(), title))
    }
}

/// The full path of the program running as `pid`, when Windows lets us see it.
pub fn process_path(pid: u32) -> Option<String> {
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut path = [0u16; 1024];
        let mut len = path.len() as u32;
        let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, path.as_mut_ptr(), &mut len);
        CloseHandle(process);
        (ok != 0).then(|| from_wide(&path[..len as usize]))
    }
}

/// Left, top and right of the window you're using, in screen pixels, when
/// it's an ordinary window a pet could sit on. Maximised, minimised,
/// fullscreen, the desktop and the taskbar don't count. The outer `None`
/// means one of our own windows is in front (settings, the tray menu), which
/// shouldn't knock anyone off. Only the position is looked at.
pub fn front_window() -> Option<Option<(i32, i32, i32)>> {
    let mut ours = false;
    let found = front_window_inner(&mut ours);
    (!ours).then_some(found)
}

fn front_window_inner(ours: &mut bool) -> Option<(i32, i32, i32)> {
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
    use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowThreadProcessId, IsIconic, IsWindowVisible, IsZoomed,
    };
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() || IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 || IsZoomed(hwnd) != 0 {
            return None;
        }
        let mut class = [0u16; 64];
        let n = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32);
        let class = from_wide(&class[..n.max(0) as usize]);
        if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        *ours = pid == GetCurrentProcessId();
        if pid == 0 || *ours {
            return None;
        }
        // a cloaked window is on another virtual desktop or still opening
        let mut cloaked = 0u32;
        DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED as u32, &mut cloaked as *mut u32 as *mut _, 4);
        if cloaked != 0 {
            return None;
        }
        // the frame bounds leave out the invisible resize border, so the
        // pet sits on the edge you actually see
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        let size = std::mem::size_of::<RECT>() as u32;
        if DwmGetWindowAttribute(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS as u32, &mut r as *mut RECT as *mut _, size) != 0 {
            return None;
        }
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut mi) == 0 {
            return None;
        }
        let work = mi.rcWork;
        let fills = r.left <= work.left && r.right >= work.right && r.top <= work.top && r.bottom >= work.bottom;
        // the top edge has to be on screen with room above it for a pet
        if fills || r.top <= work.top + 40 || r.right - r.left < 120 {
            return None;
        }
        Some((r.left, r.top, r.right))
    }
}
