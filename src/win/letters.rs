//! Text for the app's windows. Titles and names are set in Fredoka, which
//! travels inside the program; everything else in Segoe UI. GDI does the
//! drawing, so text looks like the rest of Windows.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ptr::{null, null_mut};
use std::sync::OnceLock;

use windows_sys::Win32::Foundation::{RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::*;

use super::theme::colorref;
use super::util::wide;
use crate::ui::kit::{Align, Font, Text};

const FREDOKA: &[u8] = include_bytes!("../../assets/fonts/Fredoka-SemiBold.ttf");

/// Hands the font to Windows, for this program only and until it closes.
/// Says whether that worked.
fn fredoka() -> bool {
    static LOADED: OnceLock<bool> = OnceLock::new();
    *LOADED.get_or_init(|| {
        let n = 0;
        let h = unsafe { AddFontMemResourceEx(FREDOKA.as_ptr().cast(), FREDOKA.len() as u32, null(), &n) };
        !h.is_null() && n > 0
    })
}

/// Fredoka only knows Latin letters. A pet called ميشمش gets Segoe UI.
fn in_fredoka(s: &str) -> bool {
    s.chars().all(|c| (' '..='\u{17f}').contains(&c) || ('\u{2010}'..='\u{2026}').contains(&c))
}

pub struct Fonts {
    /// Two of each: the one it's meant to be, and Segoe UI at that size.
    made: [[HFONT; 2]; Font::ALL.len()],
    /// How wide each piece of text came out, by font. Pages ask for the
    /// same few hundred over and over.
    widths: RefCell<[HashMap<String, f32>; Font::ALL.len()]>,
    k: f32,
    dc: HDC,
}

impl Fonts {
    /// For a screen scaled by `k`.
    pub fn new(k: f32) -> Fonts {
        let round = fredoka();
        let make = |face: &str, px: f32, weight: i32| unsafe {
            let face = wide(face);
            // CLEARTYPE_QUALITY
            CreateFontW(-((px * k).round() as i32), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr())
        };
        let made = Font::ALL.map(|f| {
            let (px, weight) = f.size();
            // the in-between weight goes by a name of its own
            let plain = if weight >= 600 { "Segoe UI Semibold" } else { "Segoe UI" };
            [make(if f.round() && round { "Fredoka Light SemiBold" } else { plain }, px, weight), make(plain, px, weight)]
        });
        let dc = unsafe { CreateCompatibleDC(null_mut()) };
        Fonts { made, widths: RefCell::default(), k, dc }
    }

    fn pick(&self, f: Font, s: &str) -> HFONT {
        self.made[f as usize][(f.round() && !in_fredoka(s)) as usize]
    }

    /// How wide a line of text comes out, in our own pixels.
    pub fn width(&self, f: Font, s: &str) -> f32 {
        if s.is_empty() {
            return 0.0;
        }
        let known = &mut self.widths.borrow_mut()[f as usize];
        if let Some(&w) = known.get(s) {
            return w;
        }
        let ws: Vec<u16> = s.encode_utf16().collect();
        let mut size = SIZE { cx: 0, cy: 0 };
        unsafe {
            SelectObject(self.dc, self.pick(f, s));
            GetTextExtentPoint32W(self.dc, ws.as_ptr(), ws.len() as i32, &mut size);
        }
        let w = size.cx as f32 / self.k;
        // clocks and percentages keep making new ones
        if known.len() > 600 {
            known.clear();
        }
        known.insert(s.to_string(), w);
        w
    }

    pub fn draw(&self, dc: HDC, texts: &[Text]) {
        unsafe {
            SetBkMode(dc, TRANSPARENT as _);
            for t in texts {
                let ws: Vec<u16> = t.text.encode_utf16().collect();
                // DrawTextW reads through the pointer of an empty string
                if ws.is_empty() {
                    continue;
                }
                SelectObject(dc, self.pick(t.font, &t.text));
                SetTextColor(dc, colorref(t.colour));
                let mut r = RECT { left: t.at.l, top: t.at.t, right: t.at.r, bottom: t.at.b };
                let line = DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS;
                let flags = match t.align {
                    Align::Left => DT_LEFT | line,
                    Align::Centre => DT_CENTER | line,
                    Align::Right => DT_RIGHT | line,
                    Align::Wrap => DT_LEFT | DT_WORDBREAK | DT_NOCLIP,
                    Align::WrapCentre => DT_CENTER | DT_WORDBREAK | DT_NOCLIP,
                };
                if let Some((top, bottom)) = t.clip {
                    SaveDC(dc);
                    IntersectClipRect(dc, 0, top, 100_000, bottom);
                }
                DrawTextW(dc, ws.as_ptr(), ws.len() as i32, &mut r, flags | DT_NOPREFIX);
                if t.clip.is_some() {
                    RestoreDC(dc, -1);
                }
            }
        }
    }
}

impl Drop for Fonts {
    fn drop(&mut self) {
        unsafe {
            for f in self.made.into_iter().flatten() {
                DeleteObject(f);
            }
            DeleteDC(self.dc);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_it_cannot_write_use_the_other_font() {
        assert!(in_fredoka("Mochi"));
        assert!(in_fredoka("Zoë, 118…"));
        assert!(!in_fredoka("ميشمش"));
        assert!(!in_fredoka("もち"));
    }

    #[test]
    fn it_measures_and_draws() {
        let f = Fonts::new(1.5);
        let (a, b) = (f.width(Font::Title, "Mochi"), f.width(Font::Title, "Mochi and Pip"));
        assert!(a > 10.0 && b > a * 1.5, "{a} {b}");
        assert_eq!(f.width(Font::Body, ""), 0.0);
        assert_eq!(f.width(Font::Title, "Mochi"), a);
    }
}
