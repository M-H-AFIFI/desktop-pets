//! A small picture of your desktop with the pets in it: the sky at this
//! hour, hills for the time of year, and the taskbar they walk on. The top
//! of the Pets page, the Seasons page and the first-run page all use it.
//!
//! It's drawn in the pets' own pixels on a tiny canvas and then blown up,
//! which keeps it sharp and costs next to nothing.

use crate::air::{self, Air};
use crate::raster::{mix, Canvas};
use crate::rng::Rng;
use crate::season::Season;
use crate::sprite::Sheet;

/// How thick the taskbar is, in sprite pixels.
pub const BAR: i32 = 9;

/// What it looks like outside.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Outside {
    pub season: Option<Season>,
    /// Snow, petals or leaves in the air as well.
    pub air: bool,
    /// Hours since midnight, with the minutes behind the point.
    pub hour: f32,
    pub dark: bool,
}

impl Outside {
    pub fn night(&self) -> bool {
        !(6.0..19.5).contains(&self.hour)
    }
}

pub struct Diorama {
    pub low: Canvas,
    air: Option<Air>,
    drifting: Vec<u32>,
    left: f32,
}

impl Default for Diorama {
    fn default() -> Diorama {
        Diorama { low: Canvas::new(1, 1), air: None, drifting: Vec::new(), left: 0.0 }
    }
}

/// Top and bottom of the sky through the day.
const SKY: [(f32, u32, u32); 9] = [
    (0.0, 0x16183a, 0x2c2f63),
    (5.0, 0x1d2049, 0x4a3f78),
    (6.5, 0x5b6fb8, 0xf7b49a),
    (8.5, 0x7cc3ee, 0xd3edfa),
    (15.5, 0x74bdec, 0xd9f0fb),
    (18.0, 0x6d7cc4, 0xffc49a),
    (19.5, 0x3c3677, 0xf08c7a),
    (21.0, 0x1b1d45, 0x3b3873),
    (24.0, 0x16183a, 0x2c2f63),
];

fn sky(hour: f32) -> (u32, u32) {
    let h = hour.rem_euclid(24.0);
    let n = SKY.iter().rposition(|s| s.0 <= h).unwrap_or(0).min(SKY.len() - 2);
    let (a, b) = (SKY[n], SKY[n + 1]);
    let p = (h - a.0) / (b.0 - a.0);
    (mix(a.1, b.1, p) | 0xff00_0000, mix(a.2, b.2, p) | 0xff00_0000)
}

const CLOUD: [&str; 5] = ["....######........", "..##########.###..", ".################.", "##################", ".######--########."];

impl Diorama {
    /// Draws everything behind the pets, `w` by `h` sprite pixels.
    pub fn paint(&mut self, w: i32, h: i32, out: &Outside, t: f32, dt: f32) {
        self.low.resize(w, h);
        let ground = h - BAR;
        let (top, bottom) = sky(out.hour);
        let night = out.night();
        // how much the night tints whatever is lit by the sky
        let dusk = match out.hour {
            h if (8.0..17.0).contains(&h) => 0.0,
            h if (6.5..8.0).contains(&h) => (8.0 - h) / 1.5 * 0.35,
            h if (17.0..20.5).contains(&h) => ((h - 17.0) / 3.5) * 0.62,
            h if (5.0..6.5).contains(&h) => 0.62 - (h - 5.0) / 1.5 * 0.27,
            _ => 0.62,
        };
        self.paint_sky(w, ground, top, bottom);
        if dusk > 0.45 {
            self.paint_stars(w, ground, t, (dusk - 0.4) * 4.0);
        }
        self.paint_sun(w, ground, out.hour, night);
        for (n, (speed, y, big)) in [(1.6, 0.10, true), (1.1, 0.24, false), (2.1, 0.02, false)].into_iter().enumerate() {
            let span = w as f32 + 40.0;
            let x = (n as f32 * span * 0.37 + t * speed).rem_euclid(span) - 24.0;
            let white = mix(0xffff_ffff, bottom, 0.25 + dusk * 0.8);
            self.paint_cloud(x as i32, 2 + (ground as f32 * y) as i32, big, white, mix(white, top, 0.35));
        }
        self.paint_hills(w, ground, out.season, bottom, dusk);
        self.paint_bar(w, h, ground, out);
        if let (Some(season), true) = (out.season, out.air) {
            self.paint_air(w, ground, season, night, dt);
        } else {
            self.air = None;
        }
    }

    fn paint_sky(&mut self, w: i32, ground: i32, top: u32, bottom: u32) {
        // bands with a dithered edge, the way old games did it
        let bands = 7;
        for y in 0..ground {
            let p = y as f32 / ground as f32 * bands as f32;
            let (n, rest) = (p.floor(), p.fract());
            let (a, b) = (mix(top, bottom, n / bands as f32), mix(top, bottom, (n + 1.0) / bands as f32));
            for x in 0..w {
                let next = match (rest * 8.0) as i32 {
                    0..=4 => false,
                    5 => (x + y) % 4 == 0,
                    6 => (x + y) % 2 == 0,
                    _ => (x + y) % 4 != 0,
                };
                self.low.px[(y * w + x) as usize] = if next { b } else { a };
            }
        }
    }

    fn paint_stars(&mut self, w: i32, ground: i32, t: f32, bright: f32) {
        let mut rng = Rng::new(99);
        for n in 0..(w / 6) {
            let (x, y) = (rng.range(0.0, w as f32) as i32, rng.range(0.0, ground as f32 * 0.62) as i32);
            let wink = 0.45 + 0.55 * ((t * rng.range(0.6, 1.8) + n as f32).sin() * 0.5 + 0.5);
            self.low.blend(x, y, 0xffff_f6dc, (bright * wink * 0.8).clamp(0.0, 1.0));
        }
    }

    fn paint_sun(&mut self, w: i32, ground: i32, hour: f32, night: bool) {
        // rises on the left at 6 and sets on the right at 19.5; the moon
        // takes the night shift
        let p = if night { ((hour - 19.5).rem_euclid(24.0)) / 10.5 } else { (hour - 6.0) / 13.5 };
        let x = w as f32 * (0.1 + 0.8 * p);
        let y = ground as f32 * (0.62 - 0.46 * (p * std::f32::consts::PI).sin());
        let (colour, r) = if night { (0xfff7_f1d6, 4.6) } else { (0xffff_e9a3, 5.6) };
        for dy in -9..=9 {
            for dx in -9..=9 {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                let (px, py) = (x as i32 + dx, y as i32 + dy);
                if py >= ground {
                    continue;
                }
                if d <= r {
                    let bite = night && (((dx - 2) * (dx - 2) + (dy + 1) * (dy + 1)) as f32).sqrt() < 4.0;
                    if !bite {
                        self.low.blend(px, py, colour, 1.0);
                    }
                } else if d <= r + 3.0 && !night {
                    self.low.blend(px, py, colour, 0.22);
                }
            }
        }
    }

    fn paint_cloud(&mut self, x: i32, y: i32, big: bool, white: u32, shade: u32) {
        let rows = if big { &CLOUD[..] } else { &CLOUD[1..4] };
        for (dy, row) in rows.iter().enumerate() {
            for (dx, c) in row.bytes().enumerate() {
                if !big && dx % 5 == 4 {
                    continue;
                }
                let px = x + if big { dx as i32 } else { dx as i32 - dx as i32 / 5 };
                match c {
                    b'#' => self.low.blend(px, y + dy as i32, if dy + 1 == rows.len() { shade } else { white }, 0.92),
                    b'-' => self.low.blend(px, y + dy as i32, shade, 0.92),
                    _ => {}
                }
            }
        }
    }

    fn paint_hills(&mut self, w: i32, ground: i32, season: Option<Season>, haze: u32, dusk: f32) {
        let (far, near, lit, tree, tree_lit) = match season {
            Some(Season::Winter) => (0xffc3_d6ec, 0xffe3_eefa, 0xffff_ffff, 0xff5b_8a86, 0xfff4_f9ff),
            Some(Season::Autumn) => (0xffd9_a873, 0xffc9_8a4e, 0xffe0_a861, 0xffc2_5b35, 0xffe7_9142),
            Some(Season::Spring) => (0xffa9_d7a0, 0xff83_c77f, 0xffa9_de98, 0xffef_a3c0, 0xffff_cfe0),
            Some(Season::Summer) => (0xff8f_cf96, 0xff5d_b56b, 0xff8b_d07f, 0xff3b_8f57, 0xff6a_ba6b),
            None => (0xff9d_cdb0, 0xff70_b98a, 0xff97_d1a0, 0xff48_9270, 0xff78_b888),
        };
        let night = 0xff1a_1c40;
        let tint = |c: u32| mix(c, night, dusk);
        let (far, near, lit) = (mix(tint(far), haze, 0.45), tint(near), tint(lit));
        let (tree, tree_lit) = (tint(tree), tint(tree_lit));
        let high = |x: i32, a: f32, b: f32| ((x as f32 * a + b).sin() * 0.6 + (x as f32 * a * 0.43 + b * 2.0).sin() * 0.4) * 0.5 + 0.5;
        for x in 0..w {
            let f = ground - 9 - (high(x, 0.041, 1.0) * 11.0) as i32;
            for y in f.max(0)..ground {
                self.low.px[(y * w + x) as usize] = far;
            }
        }
        let hill = |x: i32| ground - 4 - (high(x, 0.063, 4.2) * 8.0) as i32;
        // a few trees along the near hill, always in the same places
        let mut rng = Rng::new(31);
        let mut x = 5;
        while x < w - 4 {
            let foot = hill(x) + 1;
            let tall = 5 + (rng.next_u64() % 4) as i32;
            let pine = matches!(season, Some(Season::Winter)) || (season.is_none() && rng.chance(0.5));
            for r in 0..tall {
                let half = if pine { r / 2 + r % 2 * (r > 1) as i32 } else { [1, 2, 3, 3, 3, 2, 2, 1][(r * 8 / tall) as usize] };
                for dx in -half..=half {
                    let c = if (pine && (r == 0 || dx == -half)) || (!pine && dx < 0 && r < tall / 2) { tree_lit } else { tree };
                    self.low.blend(x + dx, foot - 1 - tall + r, c, 1.0);
                }
            }
            self.low.blend(x, foot - 1, mix(tree, 0xff3a_2a28, 0.6), 1.0);
            x += 9 + (rng.next_u64() % 26) as i32;
        }
        for x in 0..w {
            let n = hill(x);
            for y in n.max(0)..ground {
                self.low.px[(y * w + x) as usize] = if y == n { lit } else { near };
            }
        }
    }

    /// The taskbar, with a few apps on it and the real time.
    fn paint_bar(&mut self, w: i32, h: i32, ground: i32, out: &Outside) {
        let (bar, edge, ink) = if out.dark { (0xff20_1f2b, 0xff3a_3849, 0xffb9_b5c8) } else { (0xffee_eff6, 0xffff_ffff, 0xff6c_6a80) };
        self.low.fill_rect(0, ground, w, BAR, bar);
        self.low.fill_rect(0, ground, w, 1, edge);
        let y = ground + (h - ground - 5) / 2 + 1;
        // a small picture has no room for the clock as well
        let clock = w >= 90;
        let apps = [0xff5b_8def, 0xfff2_b84b, 0xffee_6a47, 0xff4f_b49a, 0xff8f_7be8, 0xffe8_7bb8];
        let shown = if clock { apps.len() } else { 4 };
        let first = (w + 3 - shown as i32 * 8) / 2;
        for (n, c) in apps.into_iter().take(shown).enumerate() {
            let x = first + n as i32 * 8;
            self.low.fill_rect(x, y, 5, 5, c);
            self.low.blend(x, y, bar, 0.7);
            self.low.blend(x + 4, y, bar, 0.7);
            self.low.blend(x, y + 4, bar, 0.7);
            self.low.blend(x + 4, y + 4, bar, 0.7);
            self.low.fill_rect(x + 1, y + 1, 1, 1, mix(c, 0xffff_ffff, 0.6));
        }
        if !clock {
            return;
        }
        let minutes = (out.hour * 60.0 + 0.01) as i32;
        let (hour, minute) = (minutes / 60 % 24, minutes % 60);
        let mut x = w - 21;
        for d in [hour / 10, hour % 10, -1, minute / 10, minute % 10] {
            x += self.digit(x, y, d, ink);
        }
    }

    fn digit(&mut self, x: i32, y: i32, d: i32, ink: u32) -> i32 {
        const DIGITS: [u16; 10] = [
            0b111_101_101_101_111,
            0b010_110_010_010_111,
            0b111_001_111_100_111,
            0b111_001_011_001_111,
            0b101_101_111_001_001,
            0b111_100_111_001_111,
            0b111_100_111_101_111,
            0b111_001_010_010_010,
            0b111_101_111_101_111,
            0b111_101_111_001_111,
        ];
        let Some(bits) = usize::try_from(d).ok().and_then(|d| DIGITS.get(d)) else {
            self.low.blend(x, y + 1, ink, 1.0);
            self.low.blend(x, y + 3, ink, 1.0);
            return 2;
        };
        for n in 0..15 {
            if bits >> (14 - n) & 1 == 1 {
                self.low.blend(x + n % 3, y + n / 3, ink, 1.0);
            }
        }
        4
    }

    fn paint_air(&mut self, w: i32, ground: i32, season: Season, night: bool, dt: f32) {
        let wide = w as usize;
        if self.air.as_ref().map_or(true, |a| a.season != season || self.drifting.len() != wide * air::HIGH) {
            self.air = Some(Air::new(season, wide, 11));
            self.drifting = vec![0; wide * air::HIGH];
            self.left = 0.0;
        }
        let Some(air) = &mut self.air else { return };
        self.left += dt;
        while self.left >= air::STEP {
            self.left -= air::STEP;
            air.step(air::STEP, night);
        }
        air.paint(&mut self.drifting, wide, 1);
        // the strip stands on the taskbar; whatever is higher than the
        // picture is left out
        for y in 0..air::HIGH as i32 {
            let to = ground - air::HIGH as i32 + y;
            if to < 0 {
                continue;
            }
            for x in 0..w {
                let c = self.drifting[(y * w + x) as usize];
                let a = c >> 24;
                if a > 0 {
                    // it comes premultiplied, `blend` wants it plain
                    let ch = |s: u32| (((c >> s) & 0xff) * 255 / a).min(255) << s;
                    self.low.blend(x, to, 0xff00_0000 | ch(16) | ch(8) | ch(0), a as f32 / 255.0);
                }
            }
        }
    }

    /// Someone walked past at `x`.
    pub fn tread(&mut self, who: usize, x: f32) {
        if let Some(a) = &mut self.air {
            a.tread(who, x as i32);
        }
    }

    /// Puts a pet in, its feet `up` pixels above the taskbar.
    pub fn pet(&mut self, sheet: &Sheet, anim: &str, t: f32, x: f32, up: f32, (sx, sy): (f32, f32), flip: bool) {
        let f = super::kit::frame(sheet.anim(anim), t);
        let ground = (self.low.h - BAR) as f32;
        let shade = (1.0 - up / 30.0).clamp(0.2, 1.0);
        for dx in -6i32..=6 {
            let edge = if dx.abs() == 6 { 0.4 } else { 1.0 };
            self.low.blend(x as i32 + dx, ground as i32, 0xff10_0c20, 0.22 * shade * edge);
        }
        let left = (x - f.w as f32 / 2.0).round();
        self.low.sprite(f, &sheet.palette, left, (ground + 1.0 - up).round(), 1.0, sx, sy, flip, 1.0);
    }
}

/// Pets out for a stroll in the picture.
#[derive(Default)]
pub struct Crowd {
    walkers: Vec<Walker>,
}

struct Walker {
    id: String,
    x: f32,
    up: f32,
    vy: f32,
    /// -1 left, 1 right.
    way: f32,
    doing: Doing,
    left: f32,
    t: f32,
    squash: f32,
    /// Has wings, or doesn't need them.
    flies: bool,
}

impl Walker {
    /// How far off the ground it is.
    fn height(&self) -> f32 {
        let hovers = self.flies && self.up <= 0.0 && self.doing != Doing::Napping;
        self.up + if hovers { 19.0 + (self.x * 0.09 + self.t * 0.6).sin() * 3.0 } else { 0.0 }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Doing {
    Standing,
    /// Its party piece.
    Showing,
    Walking,
    Cheering,
    Napping,
    /// On its way home, off the edge of the picture.
    Leaving,
}

impl Crowd {
    /// Brings the crowd in line with who's out: new ones drop in from the
    /// sky, the ones sent home walk off. The first time, everyone's simply
    /// there.
    pub fn follow(&mut self, out: &[&str], sheets: &[Sheet], wide: f32, rng: &mut Rng) {
        let first = self.walkers.is_empty();
        for w in &mut self.walkers {
            let stays = out.contains(&w.id.as_str());
            if !stays && w.doing != Doing::Leaving {
                w.doing = Doing::Leaving;
                w.way = if w.x < wide / 2.0 { -1.0 } else { 1.0 };
            } else if stays && w.doing == Doing::Leaving {
                w.doing = Doing::Cheering;
                w.left = 1.0;
            }
        }
        let flies = |id: &str| sheets.iter().any(|s| s.id == id && s.traits.flies);
        // the ones on the ground share it out evenly, and so do the ones above
        let (mut above, mut below) = (0, 0);
        let up_there = out.iter().filter(|id| flies(id)).count();
        for id in out {
            let (n, of) = if flies(id) { (&mut above, up_there) } else { (&mut below, out.len() - up_there) };
            *n += 1;
            let share = if flies(id) { (*n as f32 - 0.5) / of as f32 } else { (*n as f32 - 0.3) / (of as f32 + 0.4) };
            if !self.walkers.iter().any(|w| w.id == *id) {
                let x = if first { wide * share } else { self.widest_gap(wide) };
                self.walkers.push(Walker {
                    id: id.to_string(),
                    x,
                    up: if first { 0.0 } else { 44.0 },
                    vy: 0.0,
                    way: if rng.chance(0.5) { 1.0 } else { -1.0 },
                    doing: Doing::Standing,
                    left: rng.range(0.4, 3.0),
                    t: rng.range(0.0, 3.0),
                    squash: 0.0,
                    flies: flies(id),
                });
            }
        }
    }

    /// The middle of the emptiest bit of ground.
    fn widest_gap(&self, wide: f32) -> f32 {
        let mut xs: Vec<f32> = self.walkers.iter().map(|w| w.x).chain([0.0, wide]).collect();
        xs.sort_by(f32::total_cmp);
        xs.windows(2).max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0]))).map_or(wide / 2.0, |g| (g[0] + g[1]) / 2.0)
    }

    pub fn step(&mut self, dt: f32, wide: f32, night: bool, rng: &mut Rng) {
        // elbow room, less of it when it's busy
        let grounded = self.walkers.iter().filter(|w| !w.flies).count();
        let room = (wide / (grounded as f32 + 1.0)).min(24.0);
        let spots: Vec<(f32, bool)> = self.walkers.iter().map(|w| (w.x, w.flies)).collect();
        for (n, w) in self.walkers.iter_mut().enumerate() {
            let near = |way: f32| {
                let wall = if way < 0.0 { w.x < 14.0 } else { w.x > wide - 14.0 };
                wall || spots.iter().enumerate().any(|(o, (x, f))| o != n && *f == w.flies && (0.0..room).contains(&((x - w.x) * way)))
            };
            let (ahead, behind) = (near(w.way), near(-w.way));
            w.t += dt;
            w.squash *= (-dt * 9.0).exp();
            if w.up > 0.0 {
                w.vy -= 220.0 * dt;
                w.up += w.vy * dt;
                if w.up <= 0.0 {
                    w.up = 0.0;
                    w.vy = 0.0;
                    w.squash = 0.3;
                    w.doing = Doing::Cheering;
                    w.left = 1.1;
                    w.t = 0.0;
                }
                continue;
            }
            w.left -= dt;
            match w.doing {
                Doing::Leaving => w.x += w.way * 30.0 * dt,
                Doing::Walking => {
                    w.x += w.way * 12.0 * dt;
                    if w.x < 14.0 || w.x > wide - 14.0 {
                        w.x = w.x.clamp(14.0, wide - 14.0);
                        w.way = -w.way;
                    }
                }
                _ => {}
            }
            if w.doing == Doing::Walking && ahead {
                // rather than walk through somebody, turn round or stay put
                if behind {
                    (w.doing, w.left, w.t) = (Doing::Standing, rng.range(1.0, 3.0), 0.0);
                } else {
                    w.way = -w.way;
                }
            }
            if w.left <= 0.0 && w.doing != Doing::Leaving {
                w.t = 0.0;
                (w.doing, w.left) = match rng.range(0.0, 1.0) {
                    r if r < 0.45 => (Doing::Walking, rng.range(1.5, 4.0)),
                    r if r < 0.52 => (Doing::Cheering, 1.2),
                    r if r < 0.62 => (Doing::Showing, 3.2),
                    r if r < if night { 0.86 } else { 0.68 } => (Doing::Napping, rng.range(4.0, 8.0)),
                    _ => (Doing::Standing, rng.range(1.5, 4.5)),
                };
                if w.doing == Doing::Walking && rng.chance(0.5) {
                    w.way = -w.way;
                }
            }
        }
        self.walkers.retain(|w| w.doing != Doing::Leaving || (w.x > -12.0 && w.x < wide + 12.0));
    }

    /// A little hop for the one that's been pointed at.
    pub fn poke(&mut self, id: &str) {
        if let Some(w) = self.walkers.iter_mut().find(|w| w.id == id && w.up <= 0.0 && w.doing != Doing::Leaving) {
            w.up = 0.1;
            w.vy = 52.0;
        }
    }

    pub fn paint(&self, scene: &mut Diorama, sheets: &[Sheet]) {
        for (n, w) in self.walkers.iter().enumerate() {
            let Some(sheet) = sheets.iter().find(|s| s.id == w.id) else { continue };
            let (anim, speed) = match w.doing {
                _ if w.up > 0.0 => ("fall", 1.0),
                Doing::Standing => ("idle", 1.0),
                Doing::Walking => ("walk", 1.0),
                Doing::Cheering => ("happy", 1.0),
                Doing::Showing => ("own", 1.0),
                Doing::Napping => ("sleep", 1.0),
                Doing::Leaving => ("walk", 1.6),
            };
            let anim = if sheet.has(anim) { anim } else { "idle" };
            if w.height() <= 0.0 && matches!(w.doing, Doing::Walking | Doing::Leaving) {
                scene.tread(n, w.x);
            }
            // sheets are drawn looking left
            scene.pet(sheet, anim, w.t * speed, w.x, w.height(), (1.0 + w.squash, 1.0 - w.squash), w.way > 0.0);
        }
    }

    /// Who's standing at `x`, if anyone, and where the top of them is.
    pub fn at(&self, x: f32, up: f32) -> Option<&str> {
        self.walkers.iter().rev().find(|w| (w.x - x).abs() < 9.0 && up >= w.height() - 1.0 && up < w.height() + 20.0).map(|w| w.id.as_str())
    }

    pub fn place(&self, id: &str) -> Option<(f32, f32)> {
        self.walkers.iter().find(|w| w.id == id).map(|w| (w.x, w.height()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noon(season: Option<Season>) -> Outside {
        Outside { season, air: true, hour: 12.5, dark: false }
    }

    #[test]
    fn it_draws_at_any_size_and_hour() {
        let mut d = Diorama::default();
        for (w, h) in [(226, 58), (30, 20), (12, 10), (300, 90)] {
            for hour in 0..24 {
                for season in [None, Some(Season::Winter), Some(Season::Summer)] {
                    d.paint(w, h, &Outside { hour: hour as f32 + 0.99, ..noon(season) }, 3.0, 0.1);
                    assert!(d.low.px.iter().all(|p| p >> 24 == 255), "{w}x{h} at {hour} has holes in it");
                }
            }
        }
    }

    #[test]
    fn new_pets_drop_in_and_old_ones_leave() {
        let mut rng = Rng::new(4);
        let mut c = Crowd::default();
        c.follow(&["mochi", "pip"], &[], 200.0, &mut rng);
        assert!(c.walkers.iter().all(|w| w.up == 0.0));
        c.follow(&["pip", "bolt"], &[], 200.0, &mut rng);
        assert!(c.place("bolt").unwrap().1 > 0.0);
        for _ in 0..1200 {
            c.step(1.0 / 60.0, 200.0, false, &mut rng);
        }
        assert!(c.place("mochi").is_none());
        assert_eq!(c.place("bolt").unwrap().1, 0.0);
        for _ in 0..6000 {
            c.step(1.0 / 60.0, 200.0, true, &mut rng);
            assert!(c.walkers.iter().all(|w| (13.0..187.1).contains(&w.x)));
        }
    }

    #[test]
    fn they_leave_each_other_room() {
        let mut rng = Rng::new(9);
        let mut c = Crowd::default();
        c.follow(&["mochi", "pip", "rio", "yuzu", "taro", "pickle"], &[], 226.0, &mut rng);
        let (mut close, mut looks) = (0, 0);
        for n in 0..30_000 {
            c.step(1.0 / 60.0, 226.0, false, &mut rng);
            if n % 30 == 0 {
                let mut xs: Vec<f32> = c.walkers.iter().map(|w| w.x).collect();
                xs.sort_by(f32::total_cmp);
                close += xs.windows(2).filter(|p| p[1] - p[0] < 14.0).count();
                looks += xs.len() - 1;
            }
        }
        let share = close * 100 / looks;
        assert!(share < 12, "{share}% of the time somebody's in front of somebody");
    }
}
