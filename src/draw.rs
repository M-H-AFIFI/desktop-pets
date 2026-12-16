//! The part of drawing a pet that's the same everywhere: which frame shows,
//! how big the window has to be and what goes into it. Windows, Linux and
//! the Mac only differ in how the finished picture gets onto the screen.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::pet::{Fx, Pose};
use crate::raster::Canvas;
use crate::sprite::{Anim, Sheet};

/// Room around the sprite in sprite pixels: some on each side for toys and
/// butterflies, more above for hops, stars and thought bubbles.
const SIDE_ROOM: usize = 36;
const TOP_ROOM: usize = 30;

/// Which frame of an animation with `n` frames of `ms` each shows `t` seconds in.
pub fn frame_index(ms: u32, n: usize, t: f32) -> usize {
    ((t.max(0.0) * 1000.0 / ms.max(1) as f32) as usize) % n.max(1)
}

/// The animation to use for `want`. Pets drawn for an older version don't
/// have every move, so newer ones borrow the closest one they do have.
pub fn pick(sheet: &Sheet, want: &'static str) -> &'static str {
    let mut name = want;
    // a short chain at most: dance -> happy -> idle
    for _ in 0..3 {
        if sheet.has(name) {
            return name;
        }
        name = match name {
            "dance" | "twirl" | "howl" => "happy",
            "sad" => "blink",
            "roll" | "read" | "hum" => "idle",
            _ => "idle",
        };
    }
    "idle"
}

fn hash_px(h: &mut DefaultHasher, v: f32) {
    (v.round() as i32).hash(h);
}

/// One frame of one pet, worked out but not drawn yet.
pub struct Look<'a> {
    /// Window size in screen pixels.
    pub w: i32,
    pub h: i32,
    sheet: &'a Sheet,
    fx_sheet: &'a Sheet,
    fx: &'a [Fx],
    pose: Pose,
    anim: &'a Anim,
    frame: usize,
    scale: f32,
    /// How far the pet has ducked behind the taskbar.
    sink: f32,
    /// Extra window height below the floor, for feet hanging over the edge.
    perch: f32,
    shadow: f32,
}

impl<'a> Look<'a> {
    pub fn new(sheet: &'a Sheet, fx_sheet: &'a Sheet, mut pose: Pose, fx: &'a [Fx], scale: f32) -> Look<'a> {
        let (sw, sh) = sheet.size();
        pose.anim = pick(sheet, pose.anim);
        let anim = sheet.anim(pose.anim);
        let frame = frame_index(anim.ms, anim.frames.len(), pose.t);
        // below zero the pet is ducking behind the taskbar: the window stays on
        // the floor and the part that's gone down is cut off
        let sink = (-pose.y).max(0.0);
        let shadow = if sink > 0.0 { 1.0 - sink / (sh as f32 * scale * 0.4) } else { 1.0 - pose.y / (24.0 * scale) };
        let perch = pose.perch.max(0.0).round();
        Look {
            w: ((sw + SIDE_ROOM) as f32 * scale) as i32,
            h: ((sh + TOP_ROOM) as f32 * scale + perch) as i32,
            sheet,
            fx_sheet,
            fx,
            pose,
            anim,
            frame,
            scale,
            sink,
            perch,
            shadow: shadow.clamp(0.0, 1.0),
        }
    }

    /// Changes whenever the picture would. Squash, stretch and tilt count in
    /// whole screen pixels, so a slow breath only redraws when it shows.
    pub fn key(&self) -> u64 {
        let (sw, sh) = self.sheet.size();
        let s = self.scale;
        let p = &self.pose;
        let mut h = DefaultHasher::new();
        p.anim.hash(&mut h);
        self.frame.hash(&mut h);
        p.flip.hash(&mut h);
        hash_px(&mut h, sw as f32 * s * p.sx);
        hash_px(&mut h, sh as f32 * s * p.sy);
        // how far the top swings sideways
        hash_px(&mut h, p.tilt * sh as f32 * s * (1.0 - p.pivot) * 2.0);
        hash_px(&mut h, p.pivot * 4.0);
        hash_px(&mut h, p.alpha * 40.0);
        hash_px(&mut h, self.shadow * 20.0);
        hash_px(&mut h, s);
        hash_px(&mut h, self.sink);
        hash_px(&mut h, self.perch);
        hash_px(&mut h, p.kick);
        for f in self.fx {
            let a = self.fx_sheet.anim(f.kind.anim());
            (f.kind as u8).hash(&mut h);
            frame_index(a.ms, a.frames.len(), f.age).hash(&mut h);
            hash_px(&mut h, f.x);
            hash_px(&mut h, f.y);
            hash_px(&mut h, f.alpha() * 20.0);
            f.flip().hash(&mut h);
        }
        h.finish()
    }

    /// Top left corner of the window for a floor at `floor_y`.
    pub fn origin(&self, floor_y: f32) -> (i32, i32) {
        let x = (self.pose.x - self.w as f32 / 2.0).round() as i32;
        // a sitting pet's window reaches down past the floor by `perch`
        let y = (floor_y - self.pose.y.max(0.0).round() - self.h as f32 + self.perch) as i32;
        (x, y)
    }

    /// Draws the shadow, the pet and its effects into `c`, sized to fit.
    pub fn paint(&self, c: &mut Canvas) {
        let (sw, sh) = self.sheet.size();
        let s = self.scale;
        let p = &self.pose;
        let (w, h) = (self.w as f32, self.h as f32);
        c.resize(self.w, self.h);
        c.clear(0);
        // where the floor is inside the window
        let ground = h - self.perch;
        if self.shadow > 0.0 && self.perch == 0.0 {
            let a = (self.shadow * 0.18 * 255.0) as u32;
            c.ellipse(w / 2.0, ground, sw as f32 * s * 0.36, 2.2 * s, (a << 24) | 0x1a1420);
        }
        let left = (w - sw as f32 * s) / 2.0;
        let bottom = h + self.sink.round();
        let frame = &self.anim.frames[self.frame];
        if self.perch > 0.0 {
            // sitting on the edge: everything above the floor stays put and
            // the feet below it swing on their own
            let (wi, hi, gi) = (self.w, self.h, ground as i32);
            let pal = &self.sheet.palette;
            c.sprite_clipped(frame, pal, left, bottom, s, p.sx, p.sy, p.flip, p.alpha, [0, 0, wi, gi]);
            c.sprite_clipped(frame, pal, left + p.kick, bottom, s, p.sx, p.sy, p.flip, p.alpha, [0, gi, wi, hi]);
        } else {
            c.sprite_turned(frame, &self.sheet.palette, left, bottom, s, (p.sx, p.sy), p.flip, p.alpha, (p.tilt, p.pivot));
        }
        let top = bottom - sh as f32 * s * p.sy;
        for f in self.fx {
            let a = self.fx_sheet.anim(f.kind.anim());
            let fr = &a.frames[frame_index(a.ms, a.frames.len(), f.age)];
            let fl = w / 2.0 + f.x - fr.w as f32 * s / 2.0;
            c.sprite(fr, &self.fx_sheet.palette, fl.round(), (top - f.y).round(), s, 1.0, 1.0, f.flip(), f.alpha());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_moves_fall_back_to_older_ones() {
        let sheets = crate::sprite::load_built_in();
        let toast = sheets.iter().find(|s| s.id == "toast").unwrap();
        let mochi = sheets.iter().find(|s| s.id == "mochi").unwrap();
        assert_eq!(pick(toast, "dance"), "dance");
        assert_eq!(pick(mochi, "dance"), if mochi.has("dance") { "dance" } else { "happy" });
        assert_eq!(pick(mochi, "roll"), if mochi.has("roll") { "roll" } else { "idle" });
        assert_eq!(pick(mochi, "nonsense"), "idle");
    }

    #[test]
    fn sitting_hangs_over_the_floor() {
        let sheets = crate::sprite::load_built_in();
        let mochi = sheets.iter().find(|s| s.id == "mochi").unwrap();
        let pose = |perch| Pose {
            anim: "idle",
            t: 0.0,
            flip: false,
            sx: 1.0,
            sy: 1.0,
            tilt: 0.0,
            pivot: 0.0,
            alpha: 1.0,
            x: 50.0,
            y: 0.0,
            perch,
            kick: 0.0,
        };
        let (stand, sit) = (Look::new(mochi, mochi, pose(0.0), &[], 2.0), Look::new(mochi, mochi, pose(8.0), &[], 2.0));
        assert_eq!(sit.h, stand.h + 8);
        // same top edge, the extra height goes below the floor
        assert_eq!(sit.origin(500.0).1, stand.origin(500.0).1);
        let mut c = Canvas::new(1, 1);
        sit.paint(&mut c);
        let below = (sit.h - 8..sit.h).any(|y| (0..sit.w).any(|x| c.px[(y * sit.w + x) as usize] >> 24 != 0));
        assert!(below, "feet should show under the floor line");
    }

    #[test]
    fn frames_wrap_around() {
        assert_eq!(frame_index(100, 4, 0.0), 0);
        assert_eq!(frame_index(100, 4, 0.25), 2);
        assert_eq!(frame_index(100, 4, 0.45), 0);
        assert_eq!(frame_index(100, 0, 1.0), 0);
    }
}
