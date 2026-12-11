//! Colours for the Settings window and dark mode for menus and title bars.

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

use super::util::wide;
use crate::config::Theme;

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: u32,
    pub surface: u32,
    pub surface_hover: u32,
    pub border: u32,
    pub text: u32,
    pub subtext: u32,
    pub accent: u32,
    pub accent_text: u32,
    pub track: u32,
    /// drawn in a few soft layers under cards
    pub shadow: u32,
}

const LIGHT: Palette = Palette {
    bg: 0xFFF6F4F1,
    surface: 0xFFFFFFFF,
    surface_hover: 0xFFFBF8F5,
    border: 0xFFE7E2DC,
    text: 0xFF2B2530,
    subtext: 0xFF7B7280,
    accent: 0xFFFF8A65,
    accent_text: 0xFFFFFFFF,
    track: 0xFFD9D3CC,
    shadow: 0x0C5A4632,
};

const DARK: Palette = Palette {
    bg: 0xFF1D1B22,
    surface: 0xFF27242E,
    surface_hover: 0xFF2E2A36,
    border: 0xFF34303D,
    text: 0xFFF2EEF6,
    subtext: 0xFFA39DB0,
    accent: 0xFFFF9E7A,
    accent_text: 0xFF1D1B22,
    track: 0xFF3E3A48,
    shadow: 0x26000000,
};

pub fn resolve(theme: Theme) -> bool {
    match theme {
        Theme::Light => false,
        Theme::Dark => true,
        Theme::System => super::util::system_prefers_dark(),
    }
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        DARK
    } else {
        LIGHT
    }
}

/// GDI wants 0x00BBGGRR.
pub fn colorref(argb: u32) -> u32 {
    ((argb & 0xff) << 16) | (argb & 0xff00) | ((argb >> 16) & 0xff)
}

pub fn set_title_bar(hwnd: HWND, dark: bool) {
    let v: i32 = dark as i32;
    // DWMWA_USE_IMMERSIVE_DARK_MODE
    unsafe { DwmSetWindowAttribute(hwnd, 20, (&v as *const i32).cast(), 4) };
}

/// Popup menus only follow dark mode through two unnamed uxtheme exports.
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
