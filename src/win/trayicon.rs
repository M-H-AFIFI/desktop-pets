//! Turns a pet frame into an icon for the notification area, and keeps the
//! one on show so it can be swapped for the next frame and freed after.

use std::ptr::null_mut;

use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::icon;
use crate::sprite::Sheet;

/// How often the picture may change. The notification area redraws every
/// icon we hand it, so faster than this only costs Explorer work.
const MIN_GAP: f64 = 0.15;

pub struct TrayIcon {
    shown: HICON,
    /// sheet, animation and frame on show
    key: Option<(usize, &'static str, usize)>,
    /// the sheet whose box is cached, and the box
    bounds: Option<(usize, (usize, usize, usize, usize))>,
    changed_at: f64,
}

impl TrayIcon {
    pub fn new() -> TrayIcon {
        TrayIcon { shown: null_mut(), key: None, bounds: None, changed_at: 0.0 }
    }

    /// The icon on show, if one has been made yet.
    pub fn current(&self) -> Option<HICON> {
        (!self.shown.is_null()).then_some(self.shown)
    }

    /// Makes the icon for this frame when it differs from the one on show.
    /// Returns the new icon for the caller to hand to the tray.
    pub fn update(&mut self, sheets: &[Sheet], sheet: usize, anim: &'static str, t: f32, now: f64) -> Option<HICON> {
        let s = sheets.get(sheet)?;
        let frame = icon::frame_index(s, anim, t);
        let key = (sheet, anim, frame);
        if self.key == Some(key) || (self.key.is_some() && now - self.changed_at < MIN_GAP) {
            return None;
        }
        let bounds = match self.bounds {
            Some((i, b)) if i == sheet => b,
            _ => {
                let b = icon::bounds(s);
                self.bounds = Some((sheet, b));
                b
            }
        };
        let size = unsafe { GetSystemMetrics(SM_CXSMICON) }.clamp(16, 64) as usize;
        let px = icon::pixels(&s.anim(anim).frames[frame], &s.palette, bounds, size);
        let made = make(&px, size)?;
        self.free();
        self.shown = made;
        self.key = Some(key);
        self.changed_at = now;
        Some(made)
    }

    /// A pet's picture changed, so the next update draws it afresh.
    pub fn forget(&mut self) {
        self.key = None;
        self.bounds = None;
    }

    /// Lets go of the icon on show. Call after the tray icon is removed.
    pub fn free(&mut self) {
        if !self.shown.is_null() {
            unsafe { DestroyIcon(self.shown) };
            self.shown = null_mut();
        }
    }
}

/// A `size` square icon from straight ARGB pixels.
fn make(px: &[u32], size: usize) -> Option<HICON> {
    unsafe {
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = size as i32;
        bi.bmiHeader.biHeight = -(size as i32); // rows top to bottom
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        bi.bmiHeader.biCompression = BI_RGB;
        let mut bits: *mut core::ffi::c_void = null_mut();
        let color = CreateDIBSection(null_mut(), &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if color.is_null() || bits.is_null() {
            if !color.is_null() {
                DeleteObject(color);
            }
            return None;
        }
        std::ptr::copy_nonoverlapping(px.as_ptr(), bits as *mut u32, size * size);

        // With a 32 bit colour bitmap the alpha does the masking; the mask
        // only has to exist, cleared so nothing is inverted.
        let stride = size.div_ceil(16) * 2;
        let zeros = vec![0u8; stride * size];
        let mask = CreateBitmap(size as i32, size as i32, 1, 1, zeros.as_ptr() as *const _);
        if mask.is_null() {
            DeleteObject(color);
            return None;
        }

        let info = ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
        let made = CreateIconIndirect(&info);
        // the icon keeps its own copies of both bitmaps
        DeleteObject(color);
        DeleteObject(mask);
        (!made.is_null()).then_some(made)
    }
}
