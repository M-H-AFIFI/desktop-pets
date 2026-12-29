//! A memory DC with a 32-bit top-down DIB selected into it. Pets and the
//! weather hand it to UpdateLayeredWindow, the other windows blit it to the
//! screen.

use std::ptr::null_mut;

use windows_sys::Win32::Graphics::Gdi::*;

use crate::raster::Canvas;

pub struct Dib {
    pub dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    pub w: i32,
    pub h: i32,
}

impl Dib {
    pub fn new(w: i32, h: i32) -> Dib {
        let w = w.max(1);
        let h = h.max(1);
        unsafe {
            let screen = GetDC(null_mut());
            let dc = CreateCompatibleDC(screen);
            ReleaseDC(null_mut(), screen);
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = w;
            info.bmiHeader.biHeight = -h; // top-down, same row order as Canvas
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let mut bits = null_mut();
            let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let old = SelectObject(dc, bmp);
            Dib { dc, bmp, old, bits: bits.cast(), w, h }
        }
    }

    /// Makes sure the DIB is exactly this size, recreating it if not.
    pub fn fit(&mut self, w: i32, h: i32) {
        if self.w != w.max(1) || self.h != h.max(1) {
            *self = Dib::new(w, h);
        }
    }

    /// The picture itself, to draw straight into.
    pub fn pixels(&mut self) -> &mut [u32] {
        if self.bits.is_null() {
            return &mut [];
        }
        // GDI may still be busy with the last thing it was asked for
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, (self.w * self.h) as usize)
        }
    }

    pub fn load(&mut self, c: &Canvas) {
        if self.bits.is_null() {
            return;
        }
        if c.w == self.w && c.h == self.h {
            unsafe { std::ptr::copy_nonoverlapping(c.px.as_ptr(), self.bits, c.px.len()) };
        }
    }
}

impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}
