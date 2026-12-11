//! The little picture in the notification area: one frame of a pet,
//! fitted into a square a few pixels wide.
//!
//! Every frame of a pet is fitted with the same box, so the pet doesn't
//! grow and shrink as its animation plays.

use crate::sprite::{Frame, Sheet};

/// The animations the tray picture ever shows.
/// Being dragged, fidgeting and typing all read as standing still at this
/// size, and leaving them out keeps the box tight around the pet.
const TRAY_ANIMS: [&str; 6] = ["idle", "blink", "walk", "sleep", "happy", "dance"];

/// The part of the sprite cell that the pet ever paints, across the
/// animations the tray shows: (left, top, right, bottom), right and
/// bottom exclusive.
pub fn bounds(sheet: &Sheet) -> (usize, usize, usize, usize) {
    let (mut l, mut t, mut r, mut b) = (usize::MAX, usize::MAX, 0, 0);
    for name in TRAY_ANIMS.iter().filter(|n| sheet.has(n)) {
        for f in &sheet.anim(name).frames {
            for y in 0..f.h {
                for x in 0..f.w {
                    if f.px[y * f.w + x] != 0 {
                        l = l.min(x);
                        t = t.min(y);
                        r = r.max(x + 1);
                        b = b.max(y + 1);
                    }
                }
            }
        }
    }
    if l == usize::MAX {
        (0, 0, 1, 1)
    } else {
        (l, t, r, b)
    }
}

/// `frame` drawn into a `size` by `size` square, as straight ARGB.
///
/// The box is made square around the pet and sat on the bottom edge, then
/// each output pixel averages a 4 by 4 grid of samples, so a 20 pixel pet
/// still reads cleanly at 16 pixels.
pub fn pixels(frame: &Frame, palette: &[u32], bounds: (usize, usize, usize, usize), size: usize) -> Vec<u32> {
    let (l, t, r, b) = bounds;
    let (w, h) = ((r - l) as f32, (b - t) as f32);
    let side = w.max(h);
    // the square's corner in sprite space: centred across, resting on the floor
    let x0 = l as f32 - (side - w) / 2.0;
    let y0 = b as f32 - side;
    let step = side / size as f32;
    const N: usize = 4;

    let mut out = vec![0u32; size * size];
    for oy in 0..size {
        for ox in 0..size {
            let (mut a, mut rr, mut gg, mut bb) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for sy in 0..N {
                for sx in 0..N {
                    let fx = x0 + (ox as f32 + (sx as f32 + 0.5) / N as f32) * step;
                    let fy = y0 + (oy as f32 + (sy as f32 + 0.5) / N as f32) * step;
                    if fx < 0.0 || fy < 0.0 {
                        continue;
                    }
                    let (px, py) = (fx as usize, fy as usize);
                    if px >= frame.w || py >= frame.h {
                        continue;
                    }
                    let i = frame.px[py * frame.w + px] as usize;
                    if i == 0 {
                        continue;
                    }
                    let c = palette.get(i).copied().unwrap_or(0);
                    let ca = (c >> 24) as f32 / 255.0;
                    a += ca;
                    rr += ((c >> 16) & 0xff) as f32 * ca;
                    gg += ((c >> 8) & 0xff) as f32 * ca;
                    bb += (c & 0xff) as f32 * ca;
                }
            }
            if a > 0.0 {
                let n = (N * N) as f32;
                let alpha = (a / n * 255.0).round() as u32;
                let (r8, g8, b8) = ((rr / a).round() as u32, (gg / a).round() as u32, (bb / a).round() as u32);
                out[oy * size + ox] = alpha << 24 | r8.min(255) << 16 | g8.min(255) << 8 | b8.min(255);
            }
        }
    }
    out
}

/// Which frame of `anim` shows `t` seconds in.
pub fn frame_index(sheet: &Sheet, anim: &str, t: f32) -> usize {
    let a = sheet.anim(anim);
    ((t.max(0.0) * 1000.0 / a.ms.max(1) as f32) as usize) % a.frames.len().max(1)
}

/// The animation the tray shows for what the pet is doing. Anything the
/// tray doesn't draw falls back to standing still.
pub fn tray_anim(sheet: &Sheet, pose_anim: &str, asleep: bool) -> &'static str {
    if asleep {
        return "sleep";
    }
    TRAY_ANIMS.iter().copied().find(|n| *n == pose_anim && sheet.has(n)).unwrap_or("idle")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheets() -> Vec<Sheet> {
        crate::sprite::load_built_in()
    }

    #[test]
    fn every_pet_fits_the_tray_at_every_size() {
        for s in sheets() {
            let bx = bounds(&s);
            assert!(bx.2 > bx.0 && bx.3 > bx.1, "{} has an empty box", s.id);
            for size in [16, 20, 24, 32] {
                let f = &s.anim("idle").frames[0];
                let px = pixels(f, &s.palette, bx, size);
                assert_eq!(px.len(), size * size);
                let solid = px.iter().filter(|c| *c >> 24 > 200).count();
                // the pet fills a good share of the square and leaves some air
                assert!(solid > size * size / 6, "{} too small at {size}: {solid}", s.id);
                assert!(solid < size * size, "{} has no transparent pixels at {size}", s.id);
            }
        }
    }

    #[test]
    fn the_pet_stands_near_the_bottom_edge() {
        for s in sheets() {
            let px = pixels(&s.anim("idle").frames[0], &s.palette, bounds(&s), 16);
            assert!(px[13 * 16..].iter().any(|c| c >> 24 > 0), "{} floats in the tray", s.id);
        }
    }

    #[test]
    fn frames_follow_the_clock_and_unknown_poses_stand_still() {
        let s = &sheets()[0];
        let walk = s.anim("walk");
        let ms = walk.ms as f32 / 1000.0;
        assert_eq!(frame_index(s, "walk", 0.0), 0);
        assert_eq!(frame_index(s, "walk", ms * 1.5), 1 % walk.frames.len());
        assert_eq!(tray_anim(s, "walk", false), "walk");
        assert_eq!(tray_anim(s, "walk", true), "sleep");
        assert_eq!(tray_anim(s, "something-new", false), "idle");
        assert_eq!(tray_anim(s, "drag", false), "idle");
    }
}
