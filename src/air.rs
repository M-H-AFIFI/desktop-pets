//! The season outside: snow, petals, dandelion fluff or falling leaves in a
//! strip above the taskbar, and what gathers on the ground there.
//!
//! It's a decoration, so it keeps out of the way. The strip is only as high
//! as a few pets, clicks go straight through it, it's gone while an app is
//! full screen, and it moves ten times a second rather than sixty.
//! Everything is counted in the pets' own pixels.

use crate::raster::mix;
use crate::rng::Rng;
use crate::season::Season;
use crate::sprite::{self, Frame, Sheet};

/// How high the strip is, in sprite pixels.
pub const HIGH: usize = 58;
/// Seconds between two steps.
pub const STEP: f32 = 0.1;

/// Something in the air.
#[derive(Clone, Copy, Debug)]
struct Bit {
    kind: &'static str,
    x: f32,
    /// Up from the ground.
    y: f32,
    vx: f32,
    vy: f32,
    /// Seconds it's been about, and where in its sway it started.
    age: f32,
    phase: f32,
    /// Kicked up by a pet, so gravity has a say.
    kicked: bool,
}

/// Something on the ground.
#[derive(Clone, Copy, Debug)]
struct Lying {
    kind: &'static str,
    x: i32,
    frame: usize,
    /// How far it has grown or, for a petal, how long it has been there.
    age: f32,
    /// Leaning over after a pet brushed past.
    bent: f32,
}

pub struct Air {
    pub season: Season,
    wide: usize,
    art: Sheet,
    bits: Vec<Bit>,
    ground: Vec<Lying>,
    /// Depth of the snow in every column, and how deep it may get there.
    snow: Vec<u8>,
    deep: Vec<u8>,
    /// Where each pet last put its foot down.
    feet: Vec<i32>,
    night: bool,
    rng: Rng,
    t: f32,
}

const SNOW: &[&str] = &["flake-1", "flake-1", "flake-4", "flake-4", "flake-2", "flake-2", "flake-3"];
const LEAVES: &[&str] = &["leaf-1", "leaf-2", "leaf-3", "leaf-4"];
const PETALS: &[&str] = &["petal-1", "petal-2", "petal-2"];
const TUFTS: &[&str] = &["tuft-1", "tuft-2", "tuft-3"];
const SPRING_FLOWERS: &[&str] = &["tulip", "bluebell", "daisy"];
const SUMMER_FLOWERS: &[&str] = &["poppy", "daisy", "sunflower"];
/// A flower takes this long to come up, in seconds.
const SPROUT: f32 = 25.0;
const BUD: f32 = 60.0;

impl Air {
    /// The air over a stretch of taskbar `wide` sprite pixels long. It
    /// starts as if it had been going for a while.
    pub fn new(season: Season, wide: usize, seed: u64) -> Air {
        let mut rng = Rng::new(seed);
        // drifts: two slow waves on top of each other
        let (a, b) = (rng.range(0.0, 6.0), rng.range(0.0, 6.0));
        let deep: Vec<u8> = (0..wide)
            .map(|x| {
                let x = x as f32;
                let v = 1.9 + 1.2 * (x * 0.071 + a).sin() + 0.9 * (x * 0.023 + b).sin();
                v.round().clamp(0.0, 4.0) as u8
            })
            .collect();
        let snow = if season == Season::Winter { deep.iter().map(|d| d.saturating_sub(1)).collect() } else { vec![0; wide] };
        let mut air = Air {
            season,
            wide,
            art: sprite::parse("air", include_str!("../pets/air.pet")).expect("air.pet is broken"),
            bits: Vec::new(),
            ground: Vec::new(),
            snow,
            deep,
            feet: Vec::new(),
            night: false,
            rng,
            t: 0.0,
        };
        for _ in 0..air.crowd() {
            let y = air.rng.range(0.0, HIGH as f32);
            air.let_go(y);
        }
        air.plant();
        air
    }

    /// How many bits are in the air at once.
    fn crowd(&self) -> usize {
        let apart = match self.season {
            Season::Winter => 13,
            Season::Spring => 42,
            Season::Summer => 60,
            Season::Autumn => 38,
        };
        (self.wide / apart).clamp(4, 160)
    }

    fn pick(&mut self, from: &[&'static str]) -> &'static str {
        from[(self.rng.next_u64() % from.len() as u64) as usize]
    }

    /// Adds one more to the air, `y` above the ground.
    fn let_go(&mut self, y: f32) {
        let x = self.rng.range(0.0, self.wide as f32);
        let phase = self.rng.range(0.0, std::f32::consts::TAU);
        let (kind, vx, vy) = match self.season {
            Season::Winter => {
                let kind = self.pick(SNOW);
                // the big ones come down slowest, like the real thing
                let fall = if kind == "flake-3" { 5.0 } else { self.rng.range(6.0, 11.0) };
                (kind, self.rng.range(-1.0, 2.0), -fall)
            }
            Season::Spring => (self.pick(PETALS), self.rng.range(2.0, 5.0), -self.rng.range(4.0, 7.0)),
            Season::Summer if self.night => ("fly", 0.0, 0.0),
            Season::Summer => ("fluff", self.rng.range(3.0, 6.0), -self.rng.range(1.0, 2.5)),
            Season::Autumn => (self.pick(LEAVES), self.rng.range(-3.0, 4.0), -self.rng.range(6.0, 10.0)),
        };
        let y = if kind == "fly" { self.rng.range(5.0, HIGH as f32 * 0.7) } else { y };
        self.bits.push(Bit { kind, x, y, vx, vy, age: self.rng.range(0.0, 3.0), phase, kicked: false });
    }

    /// Puts something on the ground to begin with.
    fn plant(&mut self) {
        let wide = self.wide as i32;
        let mut x = self.rng.range(2.0, 14.0) as i32;
        while x < wide - 8 {
            let (kind, gap) = match self.season {
                Season::Winter => return,
                Season::Spring if self.rng.chance(0.45) => (self.pick(SPRING_FLOWERS), 12.0),
                Season::Summer if self.rng.chance(0.4) => (self.pick(SUMMER_FLOWERS), 14.0),
                Season::Spring | Season::Summer => (self.pick(TUFTS), 9.0),
                Season::Autumn if self.rng.chance(0.06) => ("acorn", 8.0),
                Season::Autumn => (self.pick(LEAVES), 4.0),
            };
            let frame = self.rng.range(0.0, 4.0) as usize;
            // some of the flowers are still to come up
            let age = if self.rng.chance(0.6) { BUD } else { self.rng.range(0.0, BUD) };
            self.ground.push(Lying { kind, x, frame, age, bent: 0.0 });
            // in clumps, with room in between
            x += (gap + if self.rng.chance(0.3) { self.rng.range(20.0, 70.0) } else { self.rng.range(0.0, 8.0) }) as i32;
        }
    }

    /// Moves everything along. Call it every [`STEP`] seconds.
    pub fn step(&mut self, dt: f32, night: bool) {
        self.t += dt;
        if night != self.night {
            self.night = night;
            if self.season == Season::Summer {
                // the fireflies come out, or go in
                self.bits.clear();
            }
        }
        // a breeze that comes and goes
        let wind = (self.t * 0.13).sin() * 1.6 + (self.t * 0.041).sin() * 1.2;
        let wide = self.wide as f32;
        let mut landed = Vec::new();
        let t = self.t;
        self.bits.retain_mut(|b| {
            b.age += dt;
            if b.kind == "fly" {
                // wanders about in loops
                b.x += ((t * 0.7 + b.phase).sin() * 4.0 + (t * 0.31 + b.phase * 2.0).cos() * 3.0) * dt;
                b.y = (b.y + (t * 0.9 + b.phase * 3.0).sin() * 3.0 * dt).clamp(3.0, HIGH as f32 * 0.75);
                return b.age < 40.0;
            }
            let sway = match b.kind {
                "flake-1" | "flake-4" => 1.0,
                "flake-2" | "flake-3" => 2.0,
                "fluff" => 1.5,
                _ => 5.0,
            };
            if b.kicked {
                b.vy -= 60.0 * dt;
                b.kicked = b.vy > -8.0;
            }
            b.x += (b.vx + wind + (b.age * 1.7 + b.phase).cos() * sway) * dt;
            b.y += (b.vy + if b.kicked { 0.0 } else { (b.age * 3.4 + b.phase).sin().abs() * sway * 0.5 }) * dt;
            if b.x < -6.0 {
                b.x += wide + 10.0;
            } else if b.x > wide + 6.0 {
                b.x -= wide + 10.0;
            }
            if b.y <= 0.0 {
                landed.push(*b);
                return false;
            }
            true
        });
        for b in landed {
            self.land(b);
        }
        if self.bits.len() < self.crowd() && self.rng.chance(0.6) {
            // fluff and fireflies turn up anywhere, the rest from above
            let y = if self.season == Season::Summer { self.rng.range(15.0, HIGH as f32) } else { HIGH as f32 };
            self.let_go(y);
        }
        for l in &mut self.ground {
            l.age += dt;
            l.bent = (l.bent - dt * 1.5).max(0.0);
        }
        self.ground.retain(|l| !l.kind.starts_with("petal") || l.age < 30.0);
    }

    fn land(&mut self, b: Bit) {
        let x = (b.x.round() as i32).clamp(0, self.wide as i32 - 1);
        match self.season {
            Season::Winter => {
                // slides down to the lowest spot beside it
                let depth = |x: i32| self.snow.get(x.max(0) as usize).copied().unwrap_or(u8::MAX);
                let at = [x, x - 1, x + 1].into_iter().min_by_key(|&x| depth(x)).unwrap_or(x).max(0) as usize;
                if at < self.wide && self.snow[at] < self.deep[at] {
                    self.snow[at] += 1;
                }
            }
            Season::Summer => {}
            _ => {
                self.ground.push(Lying { kind: b.kind, x, frame: (b.age * 4.5) as usize, age: 0.0, bent: 0.0 });
                // the oldest leaves blow away in the end
                let most = self.wide / 6;
                if self.season == Season::Autumn && self.ground.len() > most {
                    self.ground.remove(0);
                }
            }
        }
    }

    /// Pet number `who` is walking on the ground at `x`: leaves footprints
    /// in the snow, kicks up leaves and brushes past flowers.
    pub fn tread(&mut self, who: usize, x: i32) {
        if self.feet.len() <= who {
            self.feet.resize(who + 1, i32::MIN / 2);
        }
        if (x - self.feet[who]).abs() < 4 || x < 0 || x >= self.wide as i32 {
            return;
        }
        let going = (x - self.feet[who]).signum() as f32;
        self.feet[who] = x;
        match self.season {
            Season::Winter => {
                for i in x..(x + 2).min(self.wide as i32) {
                    let d = &mut self.snow[i as usize];
                    *d = d.saturating_sub(2);
                }
            }
            Season::Autumn => {
                let mut kicked = Vec::new();
                let rng = &mut self.rng;
                self.ground.retain(|l| {
                    let hit = l.kind != "acorn" && (l.x - x).abs() <= 3 && rng.chance(0.5);
                    if hit {
                        kicked.push(*l);
                    }
                    !hit
                });
                for l in kicked {
                    let (vx, vy) = (going * self.rng.range(2.0, 9.0), self.rng.range(14.0, 26.0));
                    self.bits.push(Bit { kind: l.kind, x: l.x as f32, y: 0.5, vx, vy, age: 0.0, phase: 0.0, kicked: true });
                }
            }
            _ => {
                for l in self.ground.iter_mut().filter(|l| (l.x - x).abs() <= 4) {
                    l.bent = 1.0;
                }
            }
        }
    }

    /// Draws the lot into `px`, a picture `w` screen pixels wide and
    /// `HIGH * scale` high, with room for `wide` sprite pixels.
    pub fn paint(&self, px: &mut [u32], w: usize, scale: usize) {
        px.fill(0);
        let mut c = Cells { px, w, scale };
        let ground = HIGH as i32;
        for (x, &d) in self.snow.iter().enumerate().filter(|(_, &d)| d > 0) {
            for y in 0..d as i32 {
                // white on top, a little blue further down
                let colour = if y == d as i32 - 1 { 0xffff_ffff } else { 0xffdb_e8f6 };
                c.cell(x as i32, ground - 1 - y, colour, 0.96);
            }
        }
        for l in &self.ground {
            let f = self.lying_frame(l);
            let lean = if l.bent > 0.0 { 1 } else { 0 };
            c.sprite(f, &self.art.palette, l.x, ground - f.h as i32, lean, 1.0);
        }
        for b in &self.bits {
            let a = self.art.anim(b.kind);
            let f = &a.frames[(b.age * 1000.0 / a.ms as f32) as usize % a.frames.len()];
            let (x, y) = (b.x.round() as i32, ground - b.y.round() as i32 - f.h as i32);
            if b.kind == "fly" {
                let on = ((b.age * 1.6 + b.phase).sin() * 0.5 + 0.5).powi(2) * (b.age.min(40.0 - b.age) / 2.0).clamp(0.0, 1.0);
                c.glow(x, y, self.art.palette[f.px[0] as usize], on);
                continue;
            }
            // fades in at the top of the strip, so there's no hard edge
            let fade = ((y + 2) as f32 / 12.0).clamp(0.0, 1.0);
            c.sprite(f, &self.art.palette, x, y, 0, fade);
        }
    }

    fn lying_frame(&self, l: &Lying) -> &Frame {
        let flower = SPRING_FLOWERS.contains(&l.kind) || SUMMER_FLOWERS.contains(&l.kind);
        let kind = match l.kind {
            _ if flower && l.age < SPROUT => "sprout",
            _ if flower && l.age < BUD => "bud",
            k => k,
        };
        let a = self.art.anim(kind);
        &a.frames[l.frame % a.frames.len()]
    }
}

/// A picture made of big square pixels. Colours are premultiplied, the way
/// the screen wants them.
struct Cells<'a> {
    px: &'a mut [u32],
    w: usize,
    scale: usize,
}

impl Cells<'_> {
    fn cell(&mut self, x: i32, y: i32, colour: u32, alpha: f32) {
        let s = self.scale;
        if x < 0 || y < 0 || (x as usize + 1) * s > self.w || (y as usize + 1) * s * self.w > self.px.len() {
            return;
        }
        let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u32;
        let ch = |v: u32| (v & 0xff) * a / 255;
        let over = a << 24 | ch(colour >> 16) << 16 | ch(colour >> 8) << 8 | ch(colour);
        let (x, y) = (x as usize * s, y as usize * s);
        for row in y..y + s {
            for d in &mut self.px[row * self.w + x..row * self.w + x + s] {
                // whatever's already there shows through what isn't solid
                *d = if *d == 0 || a == 255 { over } else { blend(over, *d) };
            }
        }
    }

    fn sprite(&mut self, f: &Frame, palette: &[u32], x: i32, y: i32, lean: i32, alpha: f32) {
        for (i, &p) in f.px.iter().enumerate().filter(|(_, &p)| p != 0) {
            let (px, py) = ((i % f.w) as i32, (i / f.w) as i32);
            // the top half gives when something brushes past
            let off = if py < f.h as i32 / 2 { lean } else { 0 };
            self.cell(x + px + off, y + py, palette[p as usize], alpha);
        }
    }

    /// A firefly: a bright pixel with a soft cross of light around it.
    fn glow(&mut self, x: i32, y: i32, colour: u32, on: f32) {
        if on < 0.05 {
            return;
        }
        for (dx, dy, k) in [(0, -2, 0.12), (0, 2, 0.12), (-2, 0, 0.12), (2, 0, 0.12)] {
            self.cell(x + dx, y + dy, colour, on * k);
        }
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            self.cell(x + dx, y + dy, colour, on * 0.38);
        }
        for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            self.cell(x + dx, y + dy, colour, on * 0.18);
        }
        self.cell(x, y, mix(colour, 0xffff_ffff, on * 0.6), on);
    }
}

/// `top` over `under`, both premultiplied.
fn blend(top: u32, under: u32) -> u32 {
    let rest = 255 - (top >> 24);
    let ch = |s: u32| (((top >> s) & 0xff) + ((under >> s) & 0xff) * rest / 255).min(255) << s;
    ch(24) | ch(16) | ch(8) | ch(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(air: &mut Air, secs: f32) {
        for _ in 0..(secs / STEP) as usize {
            air.step(STEP, false);
        }
    }

    #[test]
    fn it_never_gets_crowded() {
        for season in Season::ALL {
            let mut air = Air::new(season, 640, 5);
            let most = air.crowd() + 4;
            run(&mut air, 600.0);
            assert!(air.bits.len() <= most, "{season:?}: {} in the air", air.bits.len());
            assert!(air.ground.len() < 260, "{season:?}: {} on the ground", air.ground.len());
        }
    }

    #[test]
    fn snow_stays_low_and_keeps_footprints() {
        let mut air = Air::new(Season::Winter, 400, 9);
        run(&mut air, 900.0);
        assert!(air.snow.iter().all(|&d| d <= 4), "it shouldn't bury the windows");
        assert!(air.snow.iter().filter(|&&d| d > 0).count() > 200, "there should be some");
        let x = air.snow.iter().position(|&d| d >= 3).unwrap();
        let before = air.snow[x];
        air.tread(0, x as i32);
        assert_eq!(air.snow[x], before - 2);
        // standing still doesn't dig a hole
        air.tread(0, x as i32 + 1);
        assert_eq!(air.snow[x], before - 2);
    }

    #[test]
    fn leaves_fly_up_when_someone_runs_through() {
        let mut air = Air::new(Season::Autumn, 400, 3);
        let was = air.ground.len();
        for x in (0..400).step_by(4) {
            air.tread(0, x);
        }
        let up = air.bits.iter().filter(|b| b.kicked).count();
        assert!(up > 10 && air.ground.len() < was);
        run(&mut air, 30.0);
        assert!(air.bits.iter().all(|b| !b.kicked), "and they come down again");
    }

    #[test]
    fn painting_stays_inside_the_picture() {
        for season in Season::ALL {
            for scale in [1usize, 3, 5] {
                // a screen that isn't a whole number of sprite pixels wide
                let w = 211 * scale + scale / 2;
                let mut air = Air::new(season, w.div_ceil(scale), 1);
                for night in [false, true] {
                    air.step(STEP, night);
                    run(&mut air, 5.0);
                    let mut px = vec![0; w * HIGH * scale];
                    air.paint(&mut px, w, scale);
                    assert!(px.iter().any(|&p| p != 0), "{season:?} at {scale}");
                    // premultiplied: no colour brighter than its alpha
                    for p in px {
                        let a = p >> 24;
                        assert!([16, 8, 0].iter().all(|s| (p >> s) & 0xff <= a), "{p:08x}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_narrow_screen_is_fine() {
        for season in Season::ALL {
            let mut air = Air::new(season, 3, 1);
            run(&mut air, 60.0);
            air.tread(4, 1);
            air.tread(0, 99);
        }
    }

    /// `OUT=/tmp/air cargo test draw_the_seasons -- --ignored`
    #[test]
    #[ignore = "writes pictures, for looking at"]
    fn draw_the_seasons() {
        let out = std::path::PathBuf::from(std::env::var("OUT").expect("set OUT to a folder"));
        std::fs::create_dir_all(&out).unwrap();
        for (season, night) in Season::ALL.into_iter().map(|s| (s, false)).chain([(Season::Summer, true)]) {
            let mut air = Air::new(season, 420, 4);
            air.step(STEP, night);
            for _ in 0..600 {
                air.step(STEP, night);
            }
            if season == Season::Winter {
                for x in (60..150).step_by(5) {
                    air.tread(0, x);
                }
            }
            let mut c = crate::raster::Canvas::new(420 * 4, HIGH as i32 * 4);
            air.paint(&mut c.px, 420 * 4, 4);
            let mut back = crate::raster::Canvas::new(c.w, c.h);
            back.clear(if night { 0xff1c_2033 } else { 0xffbc_d3e6 });
            for (b, &t) in back.px.iter_mut().zip(&c.px) {
                *b = blend(t, *b);
            }
            back.save(&out.join(format!("{}{}.pam", season.key(), if night { "-night" } else { "" })));
        }
    }
}
