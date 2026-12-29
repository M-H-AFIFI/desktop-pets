//! Light or dark, and telling Windows about it.

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

use super::util::wide;
use crate::config::Theme;

pub fn resolve(theme: Theme) -> bool {
    match theme {
        Theme::Light => false,
        Theme::Dark => true,
        Theme::System => super::util::system_prefers_dark(),
    }
}

/// GDI wants 0x00BBGGRR.
pub fn colorref(argb: u32) -> u32 {
    ((argb & 0xff) << 16) | (argb & 0xff00) | ((argb >> 16) & 0xff)
}

/// Makes the title bar match the window under it. The colour is only for
/// Windows 11; Windows 10 leaves it plain light or dark.
pub fn set_title_bar(hwnd: HWND, dark: bool) {
    let v = dark as i32;
    let colour = colorref(crate::ui::theme::palette(dark).side);
    unsafe {
        // DWMWA_USE_IMMERSIVE_DARK_MODE, then DWMWA_CAPTION_COLOR
        DwmSetWindowAttribute(hwnd, 20, (&v as *const i32).cast(), 4);
        DwmSetWindowAttribute(hwnd, 35, (&colour as *const u32).cast(), 4);
    }
}

/// Rounded corners for a window without a frame, on Windows 11.
pub fn round_corners(hwnd: HWND) {
    // DWMWA_WINDOW_CORNER_PREFERENCE: round
    let v = 2i32;
    unsafe { DwmSetWindowAttribute(hwnd, 33, (&v as *const i32).cast(), 4) };
}

/// The menu on the title bar only follows dark mode through two unnamed uxtheme exports.
/// They've been stable since 1809; if they're ever missing the menu simply
/// stays light.
pub fn set_menu_mode(dark: bool) {
    unsafe {
        let name = wide("uxtheme.dll");
        let lib = LoadLibraryW(name.as_ptr());
        if lib.is_null() {
            return;
        }
        let set_mode = GetProcAddress(lib, 135 as _);
        let flush = GetProcAddress(lib, 136 as _);
        if let (Some(set_mode), Some(flush)) = (set_mode, flush) {
            let set_mode: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(set_mode);
            let flush: unsafe extern "system" fn() = std::mem::transmute(flush);
            set_mode(if dark { 2 } else { 3 });
            flush();
        }
    }
}
