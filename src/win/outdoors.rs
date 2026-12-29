//! Puts the season above the taskbar: one see-through window on each screen
//! the pets live on. It sits behind them and lets every click through.

use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::dib::Dib;
use super::util::wide;
use crate::air::{Air, HIGH, STEP};
use crate::season::Season;

pub const CLASS: &str = "DesktopPetsOutdoors";

/// A stretch of taskbar with weather over it, in screen pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stretch {
    pub left: i32,
    pub right: i32,
    /// The top of the taskbar.
    pub floor: i32,
    /// Screen pixels to a sprite pixel.
    pub scale: i32,
}

struct Strip {
    hwnd: HWND,
    at: Stretch,
    air: Air,
    dib: Dib,
}

impl Drop for Strip {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.hwnd) };
    }
}

#[derive(Default)]
pub struct Outdoors {
    strips: Vec<Strip>,
    owed: f32,
}

impl Outdoors {
    /// Makes sure there's weather over exactly these stretches. Ones that
    /// were already there carry on as they were.
    pub fn over(&mut self, season: Option<Season>, stretches: &[Stretch], instance: HINSTANCE, seed: u64) {
        let Some(season) = season else {
            self.strips.clear();
            return;
        };
        self.strips.retain(|s| s.air.season == season && stretches.contains(&s.at));
        for (i, &at) in stretches.iter().enumerate() {
            if at.right - at.left < at.scale * 20 || self.strips.iter().any(|s| s.at == at) {
                continue;
            }
            let ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            let (class, title) = (wide(CLASS), wide(season.title()));
            let hwnd = unsafe {
                CreateWindowExW(ex, class.as_ptr(), title.as_ptr(), WS_POPUP, 0, 0, 1, 1, null_mut(), null_mut(), instance, null())
            };
            if hwnd.is_null() {
                continue;
            }
            let (w, h) = (at.right - at.left, HIGH as i32 * at.scale);
            let air = Air::new(season, (w / at.scale) as usize, seed.wrapping_add(i as u64));
            let mut strip = Strip { hwnd, at, air, dib: Dib::new(w, h) };
            strip.show();
            unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
            self.strips.push(strip);
        }
    }

    pub fn any(&self) -> bool {
        !self.strips.is_empty()
    }

    /// Moves everything along, ten times a second at most. `feet` are the
    /// pets walking about: who, where, and the floor they're on.
    pub fn tick(&mut self, dt: f32, night: bool, feet: impl Iterator<Item = (usize, f32, f32)> + Clone) {
        if self.strips.is_empty() {
            return;
        }
        self.owed += dt;
        if self.owed < STEP {
            return;
        }
        // after a long pause it carries on from where it was
        self.owed = (self.owed - STEP).min(STEP);
        for s in &mut self.strips {
            for (who, x, floor) in feet.clone() {
                if floor as i32 == s.at.floor && x as i32 >= s.at.left && (x as i32) < s.at.right {
                    s.air.tread(who, (x as i32 - s.at.left) / s.at.scale);
                }
            }
            s.air.step(STEP, night);
            s.show();
        }
    }

    pub fn hide(&self, hidden: bool) {
        for s in &self.strips {
            unsafe { ShowWindow(s.hwnd, if hidden { SW_HIDE } else { SW_SHOWNOACTIVATE }) };
        }
    }

    /// Back on top of other windows. The pets go on top of this right after.
    pub fn raise(&self) {
        for s in &self.strips {
            unsafe { SetWindowPos(s.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
        }
    }
}

impl Strip {
    fn show(&mut self) {
        let (w, h) = (self.dib.w, self.dib.h);
        self.air.paint(self.dib.pixels(), w as usize, self.at.scale as usize);
        let dst = POINT { x: self.at.left, y: self.at.floor - h };
        let size = SIZE { cx: w, cy: h };
        let src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: 1 };
        unsafe { UpdateLayeredWindow(self.hwnd, null_mut(), &dst, &size, self.dib.dc, &src, 0, &blend, ULW_ALPHA) };
    }
}
