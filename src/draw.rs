//! The part of drawing a pet that's the same everywhere: which frame shows,
//! how big the window has to be and what goes into it. Windows, Linux and
//! the Mac only differ in how the finished picture gets onto the screen.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::pet::{Fx, Pose};
use crate::raster::Canvas;
use crate::sprite::{Anim, Frame, Sheet};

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
pub fn pick<'a>(sheet: &Sheet, want: &'a str) -> &'a str {
    let mut name = want;
    // a short chain at most: dance -> happy -> idle
    for _ in 0..3 {
        if sheet.has(name) {
            return name;
        }
        name = match name {
            "dance" | "twirl" | "howl" => "happy",
            "sad" | "drowsy" => "blink",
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
        let wanted = pose.anim;
        pose.anim = pick(sheet, wanted);
        let anim = sheet.anim_at(pose.anim, pose.night);
        // a frame picked for a glance means nothing to another animation
        if wanted == "glance" && pose.anim != wanted {
            pose.frame = None;
        }
        let frame = match pose.frame {
            Some(n) => n % anim.frames.len().max(1),
            None => frame_index(anim.ms, anim.frames.len(), pose.t),
        };
        // below zero the pet is ducking behind the taskbar: the window stays on
        // the floor and the part that's gone down is cut off
        let sink = (-pose.y).max(0.0);
        let shadow = if sink > 0.0 { 1.0 - sink / (sh as f32 * scale * 0.4) } else { 1.0 - pose.y / (24.0 * scale) };
        let perch = pose.perch.max(0.0).round();
        Look {
            w: ((sheet.body_size().0 + SIDE_ROOM).max(sw) as f32 * scale) as i32,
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
        p.night.hash(&mut h);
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
            f.kind.hash(&mut h);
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
            c.ellipse(w / 2.0, ground, self.sheet.body_size().0 as f32 * s * 0.36, 2.2 * s, (a << 24) | 0x1a1420);
        }
        let left = (w - sw as f32 * s) / 2.0;
        let bottom = h + self.sink.round();
        let frame = &self.anim.frames[self.frame];
        if p.night {
            self.light(c, frame, left, bottom);
        }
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

    /// The light around a lit lantern, in steps the size of the pet's own
    /// pixels so it belongs to the same picture.
    fn light(&self, c: &mut Canvas, frame: &Frame, left: f32, bottom: f32) {
        const REACH: f32 = 8.5;
        let (Some(glow), s, p) = (self.sheet.glow, self.scale, &self.pose) else { return };
        let (mut n, mut mx, mut my) = (0.0, 0.0, 0.0);
        for (i, _) in frame.px.iter().enumerate().filter(|(_, &px)| px == glow) {
            n += 1.0;
            mx += (i % frame.w) as f32 + 0.5;
            my += (i / frame.w) as f32 + 0.5;
        }
        if n == 0.0 {
            return;
        }
        let (mut mx, my) = (mx / n, my / n);
        if p.flip {
            mx = frame.w as f32 - mx;
        }
        // where the flame is on screen, with the pet's lean and stretch
        let half = frame.w as f32 / 2.0;
        let (dx, dy) = ((mx - half) * s * p.sx, (frame.h as f32 * (1.0 - p.pivot) - my) * s * p.sy);
        let (sin, cos) = p.tilt.sin_cos();
        let cx = left + half * s + dx * cos + dy * sin;
        let cy = bottom - frame.h as f32 * s * p.sy * p.pivot - (dy * cos - dx * sin);
        let colour = self.sheet.palette[glow as usize] & 0x00ff_ffff | 0xff00_0000;
        let cells = REACH.ceil() as i32;
        for gy in -cells..=cells {
            for gx in -cells..=cells {
                let d = ((gx * gx + gy * gy) as f32).sqrt() / REACH;
                // four rings, brightest in the middle
                let ring = ((1.0 - d) * 4.0).ceil().clamp(0.0, 4.0);
                if ring == 0.0 {
                    continue;
                }
                let (x, y) = ((cx + (gx as f32 - 0.5) * s).round() as i32, (cy + (gy as f32 - 0.5) * s).round() as i32);
                let side = s.round().max(1.0) as i32;
                for py in y..y + side {
                    for px in x..x + side {
                        c.blend(px, py, colour, ring * 0.055 * p.alpha);
                    }
                }
            }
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
            frame: None,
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
            night: false,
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

#[cfg(test)]
mod film {
    use super::*;
    use crate::around::News;
    use crate::pet::{Ledge, Pet, World};
    use crate::raster::Canvas;
    use crate::scene::Scene;
    use std::io::Write;

    /// A premultiplied pixel on top of a solid one.
    fn over(top: u32, under: u32) -> u32 {
        let left = 255 - (top >> 24);
        let part = |shift: u32| (((under >> shift) & 0xff) * left / 255 + ((top >> shift) & 0xff)).min(255) << shift;
        0xff00_0000 | part(16) | part(8) | part(0)
    }

    /// Films pets side by side, as raw BGRA frames, 30 a second:
    /// `DO=own PETS=mochi,kai OUT=/tmp/film.raw cargo test film_the_pets -- --ignored`
    #[test]
    #[ignore = "writes a film, for looking at"]
    fn film_the_pets() {
        let var = |k: &str, or: &str| std::env::var(k).unwrap_or_else(|_| or.into());
        let (what, zoom) = (var("DO", "own"), var("ZOOM", "4").parse::<i32>().unwrap());
        let (cols, secs) = (var("COLS", "7").parse::<i32>().unwrap(), var("SECS", "5").parse::<f32>().unwrap());
        let (cw, ch) = (var("W", "34").parse::<i32>().unwrap() * zoom, var("H", "40").parse::<i32>().unwrap() * zoom);
        let back = u32::from_str_radix(&var("BACK", "ffcfdae6"), 16).unwrap();
        let mut sheets = crate::sprite::load_built_in();
        let wanted = var("PETS", "");
        if !wanted.is_empty() {
            sheets = wanted.split(',').map(|id| sheets.iter().find(|s| s.id == id).expect(id).clone()).collect();
        }
        let fx = crate::sprite::load_effects();
        let s = zoom as f32;
        let mut cast: Vec<Pet> = sheets
            .iter()
            .enumerate()
            .map(|(i, sh)| {
                let fidget = sh.anim("fidget");
                Pet::new(&sh.id, sh.traits.clone(), sh.size(), fidget.ms as f32 * fidget.frames.len() as f32 / 1000.0, 500.0, 40 + i as u64)
            })
            .collect();
        let rows = (sheets.len() as i32 + cols - 1) / cols;
        let (w, h) = (cw * cols, ch * rows);
        let mut out = std::io::BufWriter::new(std::fs::File::create(var("OUT", "/tmp/film.raw")).unwrap());
        let dt = 1.0 / 60.0;
        for n in 0..(secs * 30.0) as i32 {
            let mut c = Canvas::new(w, h);
            c.clear(back);
            for (i, pet) in cast.iter_mut().enumerate() {
                let high = pet.height(s);
                let mut world = World { dt, scale: s, left: 0.0, right: 1000.0, cursor: (3000.0, 0.0), ..World::quiet() };
                for step in 0..2 {
                    let first = n == 9 && step == 0;
                    match what.as_str() {
                        "own" if first => pet.show(true),
                        "love" if first => pet.show(false),
                        "treat" if first => pet.treat(s),
                        "hug" if (9..75).contains(&n) => pet.hold(dt),
                        "hug" if n == 75 => drop(pet.let_go()),
                        "boop" => {
                            world.playful = true;
                            world.cursor = (pet.x, high + 14.0 * s);
                        }
                        "shake" | "throw" if first => pet.start_drag((pet.x, 5.0)),
                        "shake" if (10..60).contains(&n) => {
                            let x = 500.0 + ((n / 4 % 2) as f32 * 2.0 - 1.0) * 6.0 * s;
                            pet.drag_to((x + (n % 4) as f32 * s, 12.0 * s), dt);
                        }
                        "shake" if n == 60 && step == 0 => pet.end_drag(),
                        "throw" if (10..16).contains(&n) => {
                            let k = (n - 10) as f32 + step as f32 / 2.0;
                            pet.drag_to((500.0 + k * 5.0 * s, 5.0 + k * 4.0 * s), dt)
                        }
                        "throw" if n == 16 && step == 0 => pet.end_drag(),
                        "app" => world.scene = Scene::from_key(&var("APP", "code")).unwrap(),
                        "news" if first => {
                            let key = var("NEWS", "download");
                            world.news = News::ALL.into_iter().find(|n| n.key() == key).map(|n| (n, true));
                        }
                        "ledge" => world.ledge = Ledge::of_window(100.0, -20.0, 900.0, (0.0, 1000.0, 200.0), s),
                        _ => {}
                    }
                    pet.tick(&world);
                }
                let pose = pet.pose();
                let look = Look::new(&sheets[i], &fx, pose, &pet.fx, s);
                let mut one = Canvas::new(look.w, look.h);
                look.paint(&mut one);
                let (col, row) = (i as i32 % cols, i as i32 / cols);
                // it stays in the middle of its square, unless it's been thrown
                let slip = match what.as_str() {
                    "throw" => pet.x - 500.0 - cw as f32 * 0.3,
                    "shake" => pet.x - 500.0,
                    _ => 0.0,
                };
                let (ox, floor) = (col * cw + (cw - look.w) / 2 + slip as i32, (row + 1) * ch - 3 * zoom);
                let oy = look.origin(floor as f32).1;
                for y in 0..look.h {
                    for x in 0..look.w {
                        let (tx, ty) = (ox + x, oy + y);
                        let inside = tx >= col * cw && tx < (col + 1) * cw && ty >= row * ch && ty < (row + 1) * ch;
                        if inside {
                            let to = &mut c.px[(ty * w + tx) as usize];
                            *to = over(one.px[(y * look.w + x) as usize], *to);
                        }
                    }
                }
            }
            for p in &c.px {
                out.write_all(&p.to_le_bytes()).unwrap();
            }
        }
        println!("size {w}x{h}");
    }
}
