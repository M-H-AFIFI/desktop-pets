//! Dancing. Everybody follows the same count, so a row of pets changes
//! moves together and lands together, the way a line dance does.
//!
//! The music module says when the next beat falls. A hop is planned
//! backwards from that: the pet leaves the ground early enough to come down
//! exactly on it.

use super::*;

/// Beats before everyone moves on to the next move.
const PHRASE: u32 = 8;
/// The count starts over after this many beats.
const ROUND: f32 = 64.0;
/// Seconds a beat takes when there's music but no telling where the beat is.
const OWN_TIME: f32 = 0.64;
/// Beats closer together than this get one step for every two of them.
const TOO_FAST: f32 = 0.4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Move {
    /// Side, together, side, together.
    Step,
    /// A hop on every beat.
    Bounce,
    /// Feet planted, leaning from one side to the other.
    Sway,
    /// One after the other along the row.
    Wave,
    /// Turns to face the other way on each beat, with a spin every fourth.
    Turn,
    /// A quick little shake.
    Shimmy,
    /// Winds up lower and lower, then one big jump.
    Leap,
}

const ROUTINE: [Move; 8] = [Move::Step, Move::Bounce, Move::Sway, Move::Wave, Move::Step, Move::Turn, Move::Shimmy, Move::Leap];

/// What the dancing adds to a pet's pose.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sway {
    pub dx: f32,
    pub sx: f32,
    pub sy: f32,
    pub tilt: f32,
    pub flip: bool,
}

impl Default for Sway {
    fn default() -> Sway {
        Sway { dx: 0.0, sx: 1.0, sy: 1.0, tilt: 0.0, flip: false }
    }
}

/// Eases in and out between 0 and 1.
fn ease(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    v * v * (3.0 - 2.0 * v)
}

impl Pet {
    /// Keeps track of whether something is playing and starts the dancing.
    pub(super) fn listen(&mut self, w: &World, dt: f32) {
        if w.music.level > MUSIC_ON {
            self.music_t += dt;
            self.quiet_t = 0.0;
        } else {
            self.quiet_t += dt;
            if self.quiet_t > 1.0 {
                self.music_t = 0.0;
            }
        }
        self.keep_time(w, dt);
        let free = matches!(self.state, State::Idle | State::Walk | State::Fidget | State::Sleep);
        // music apps get a dance going sooner; a video gets watched instead
        let after = if self.scene == Scene::Music { DANCE_AFTER * 0.4 } else { DANCE_AFTER };
        // and a call's voices aren't music
        let busy_screen = matches!(self.scene, Scene::Video | Scene::Meeting);
        if !free || busy_screen || self.music_t < after || self.break_t > 0.0 || self.treat_t > 0.0 {
            return;
        }
        if self.state == State::Sleep {
            // a good song is worth waking up for
            self.fx.retain(|f| f.kind != FxKind::Z);
            self.spawn(FxKind::Alert, 0.0, 2.0 * w.scale, 0.0, 0.0, 1.0);
        }
        if self.traits.hops >= 0.99 || self.state == State::Walk {
            self.y = 0.0;
            self.hop_phase = 0.0;
        }
        self.dance_home = self.x;
        self.beats = 0;
        self.squash(-0.3);
        self.note(w.scale);
        self.set(State::Dance, f32::INFINITY);
    }

    pub(super) fn note(&mut self, scale: f32) {
        let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        let x = side * self.rng.range(4.0, 8.0) * scale;
        let vx = side * self.rng.range(3.0, 7.0) * scale;
        self.spawn(FxKind::Note, x, 2.0 * scale, vx, 14.0 * scale, 1.6);
    }

    /// Runs the count along with the song.
    fn keep_time(&mut self, w: &World, dt: f32) {
        let b = &w.music;
        self.steady = b.steady();
        if b.level <= 0.0 {
            return;
        }
        self.row = w.row;
        let was = self.count;
        if self.steady {
            self.beat_len = b.period();
            let song = (b.count % ROUND as u32) as f32 + b.phase();
            let mut off = song - self.count - dt / self.beat_len;
            off -= (off / ROUND).round() * ROUND;
            if off.abs() > 0.6 {
                // just joined in, or the song jumped
                self.count = song;
            } else {
                self.count += dt / self.beat_len + off * (dt * 10.0).min(1.0);
            }
        } else {
            self.beat_len = OWN_TIME;
            self.count += dt / OWN_TIME;
        }
        self.count = self.count.rem_euclid(ROUND);
        self.on_beat = self.count.floor() != was.floor();
    }

    /// The count to dance to, and how long one of its beats lasts. Very fast
    /// songs are danced in half time.
    fn dance_count(&self) -> (f32, f32) {
        if self.beat_len < TOO_FAST {
            (self.count / 2.0, self.beat_len * 2.0)
        } else {
            (self.count, self.beat_len)
        }
    }

    fn move_now(&self) -> Move {
        let (count, _) = self.dance_count();
        let phrase = (count as u32 / PHRASE) as usize;
        let m = ROUTINE[phrase % ROUTINE.len()];
        // no jumping about while the beat isn't clear
        match m {
            _ if self.steady => m,
            Move::Step | Move::Turn | Move::Wave => Move::Step,
            _ => Move::Sway,
        }
    }

    /// Height of a hop that takes `air` seconds and lands on the next beat,
    /// in sprite pixels.
    fn hop_to_beat(&self, part: f32, len: f32, air: f32) -> f32 {
        let air = air.min(len * 0.72);
        let left = (1.0 - part) * len;
        if left >= air {
            return 0.0;
        }
        let v = 1.0 - left / air;
        GRAVITY * air * air / 2.0 * v * (1.0 - v)
    }

    pub(super) fn dance(&mut self, w: &World, _dt: f32) {
        let s = w.scale;
        if self.quiet_t > DANCE_UNTIL {
            // the music stopped: land, take a bow and go back to normal
            self.y = 0.0;
            self.vy = 0.0;
            self.squash(-0.25);
            self.set(State::Happy, 1.2);
            return;
        }
        let (count, len) = self.dance_count();
        let (beat, part) = (count as u32, count.fract());
        let in_phrase = beat % PHRASE;
        let step = self.move_now();
        let pep = (0.75 + 0.4 * self.energy()).min(1.15) * (0.8 + 0.4 * (w.music.level * 1.5).min(1.0));
        let hop = 0.27 * pep;
        self.vy = 0.0;
        self.y = s * match step {
            Move::Bounce | Move::Turn => self.hop_to_beat(part, len, hop),
            Move::Step => self.hop_to_beat(part, len, 0.17),
            Move::Wave => {
                let n = self.row.1.clamp(2, 4) as u32;
                // the turn goes to whoever lands on the coming beat
                if (beat + 1) % n == self.row.0 as u32 % n {
                    self.hop_to_beat(part, len, hop * 1.35)
                } else {
                    0.0
                }
            }
            // up from the seventh beat and down on the first of the next eight
            Move::Leap if in_phrase == PHRASE - 1 => self.hop_to_beat(part, len, 0.46 * pep),
            _ => 0.0,
        };
        if !self.on_beat || (self.beat_len < TOO_FAST && self.count as u32 % 2 == 1) {
            return;
        }
        self.beats += 1;
        self.tally.beats += 1;
        // the dancing drifts back to where it started
        let home = self.dance_home - self.x;
        if home.abs() > s {
            self.x += home.signum() * s;
        }
        if step == Move::Turn {
            self.facing_right = beat % 2 == 0;
        }
        if beat % 4 == 0 {
            self.note(s);
        }
        if in_phrase == 0 && self.steady && ROUTINE[(beat / PHRASE) as usize % ROUTINE.len()] == ROUTINE[0] && beat % ROUND as u32 == 0 {
            // that big jump just landed
            for i in 0..3 {
                let x = (i as f32 - 1.0) * 8.0 * s;
                self.spawn(FxKind::Sparkle, x, 4.0 * s, 0.0, 8.0 * s, 1.2);
            }
        }
    }

    /// The lean, dip or shake for this very moment of the dance.
    pub(super) fn dance_pose(&self) -> Sway {
        let (count, len) = self.dance_count();
        let (beat, part) = (count as u32, count.fract());
        let odd = beat % 2 == 1;
        let side = if odd { 1.0 } else { -1.0 };
        let px = self.scale;
        // everything gives a little as the beat lands
        let give = (-part * len * 11.0).exp();
        // and gathers itself just before a jump
        let ready = |air: f32| {
            let air = air.min(len * 0.72);
            let to_go = (1.0 - part) * len - air;
            if (0.0..0.09).contains(&to_go) {
                1.0 - to_go / 0.09
            } else {
                0.0
            }
        };
        let mut out = Sway::default();
        let squeeze = |out: &mut Sway, by: f32| {
            out.sy *= 1.0 - by;
            out.sx *= 1.0 + by * 0.6;
        };
        match self.move_now() {
            Move::Step => {
                let slide = ease((part - 0.62) / 0.38);
                out.dx = side * (3.0 - 6.0 * slide) * px;
                out.tilt = side * -0.07 * (slide * std::f32::consts::PI).sin();
                squeeze(&mut out, 0.09 * give);
            }
            Move::Bounce => squeeze(&mut out, 0.13 * give + 0.07 * ready(0.27)),
            Move::Wave => {
                let n = self.row.1.clamp(2, 4) as u32;
                let mine = beat % n == self.row.0 as u32 % n;
                squeeze(&mut out, if mine { 0.16 } else { 0.05 } * give);
            }
            Move::Sway => {
                let lean = side * (std::f32::consts::PI * part).cos();
                out.tilt = -0.13 * lean;
                out.dx = 1.5 * px * lean;
                squeeze(&mut out, 0.05 * give);
            }
            Move::Turn => {
                if beat % 4 == 3 {
                    // once round on the way to the next bar
                    let a = ease((part - 0.35) / 0.65) * std::f32::consts::TAU;
                    out.sx *= a.cos().abs().max(0.15);
                    out.flip = a.cos() < 0.0;
                } else {
                    squeeze(&mut out, 0.12 * give);
                }
            }
            Move::Shimmy => {
                let shake = (count * 4.0) as i32 % 2;
                out.dx = if shake == 0 { px } else { 0.0 };
                squeeze(&mut out, 0.08 * give);
            }
            Move::Leap => {
                let i = (beat % PHRASE) as f32 + part;
                // sinks a bit further with every beat, then lets go
                let wound = ((i - 2.0) / 5.0).clamp(0.0, 1.0);
                if self.y <= 0.0 {
                    squeeze(&mut out, 0.16 * wound + 0.05 * give);
                    if wound > 0.6 {
                        out.dx = if (count * 8.0) as i32 % 2 == 0 { px * 0.5 } else { 0.0 };
                    }
                } else {
                    out.sy *= 1.06;
                    out.sx *= 0.96;
                }
            }
        }
        out
    }

    /// Someone who's busy still nods along: down a pixel on every beat.
    pub(super) fn nod(&self) -> f32 {
        let along = matches!(
            self.state,
            State::Work
                | State::Code
                | State::Write
                | State::Paint
                | State::Build
                | State::Study
                | State::Mail
                | State::Plan
                | State::Tea
                | State::Read
        );
        if along && self.steady && self.quiet_t < 0.5 {
            let (count, len) = self.dance_count();
            if count.fract() * len < 0.16 {
                return 1.0;
            }
        }
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::Beat;

    /// A song at `bpm`, `t` seconds in.
    fn song(bpm: f32, t: f32) -> Beat {
        let beats = t * bpm / 60.0;
        Beat { level: 0.5, bpm, next: (1.0 - beats.fract()) * 60.0 / bpm, count: beats as u32, sure: 1.0, hit: false }
    }

    fn dancer(seed: u64) -> Pet {
        Pet::new("test", Traits::default(), (20, 18), 1.0, 900.0, seed)
    }

    #[test]
    fn feet_are_on_the_floor_on_every_beat_and_off_it_in_between() {
        for bpm in [78.0, 100.0, 124.0, 170.0] {
            for fps in [30.0, 60.0, 144.0] {
                let mut p = dancer(1);
                let mut w = World { dt: 1.0 / fps, ..World::quiet() };
                let mut hops = 0;
                let mut up = false;
                for i in 0..(40.0 * fps) as usize {
                    let t = i as f32 / fps;
                    w.music = song(bpm, t);
                    p.tick(&w);
                    if t < 5.0 {
                        continue;
                    }
                    assert_eq!(p.state, State::Dance);
                    // the fastest one is danced in half time
                    let len = if bpm > 150.0 { 120.0 } else { 60.0 } / bpm;
                    let from_beat = (t / len - (t / len).round()).abs() * len;
                    if from_beat < 0.5 / fps {
                        // half a frame of falling, at 30 frames about two pixels
                        let close = if fps < 40.0 { 2.2 } else { 1.5 };
                        assert!(p.y <= close * w.scale, "{bpm} bpm at {fps} fps: {} up on the beat", p.y / w.scale);
                    }
                    if p.y > 0.0 && !up {
                        hops += 1;
                    }
                    up = p.y > 0.0;
                }
                assert!(hops > 15, "{bpm} bpm at {fps} fps: only {hops} hops");
            }
        }
    }

    #[test]
    fn a_row_of_pets_moves_as_one() {
        let mut row: Vec<Pet> = (0..3).map(|i| dancer(i + 10)).collect();
        // one of them turns up late
        let mut w = World { dt: 1.0 / 60.0, ..World::quiet() };
        for i in 0..60 * 30 {
            let t = i as f32 / 60.0;
            for (seat, p) in row.iter_mut().enumerate() {
                w.row = (seat, 3);
                w.music = if seat == 2 && t < 6.0 { Beat::default() } else { song(118.0, t) };
                p.tick(&w);
            }
            if t > 10.0 {
                assert!((row[0].count - row[2].count).abs() < 0.02, "{} and {}", row[0].count, row[2].count);
                assert_eq!(row[0].move_now(), row[1].move_now());
            }
        }
    }

    #[test]
    fn without_a_clear_beat_it_only_sways() {
        let mut p = dancer(4);
        let mut w = World { dt: 1.0 / 60.0, ..World::quiet() };
        w.music = Beat { level: 0.4, ..Beat::default() };
        for _ in 0..60 * 20 {
            p.tick(&w);
            assert!(p.y < 3.0 * w.scale, "{}", p.y);
        }
        assert_eq!(p.state, State::Dance);
    }

    #[test]
    fn stays_where_it_started() {
        let mut p = dancer(9);
        let mut w = World { dt: 1.0 / 60.0, ..World::quiet() };
        for i in 0..60 * 60 {
            w.music = song(124.0, i as f32 / 60.0);
            p.tick(&w);
            if p.state == State::Dance {
                assert!((p.pose().x - p.dance_home).abs() < 6.0 * w.scale);
            }
        }
    }

    #[test]
    fn a_busy_pet_nods_along() {
        let mut p = dancer(2);
        let mut w = World { dt: 1.0 / 30.0, tool: ToolState::Busy, ..World::quiet() };
        let mut nods = 0;
        let mut down = false;
        for i in 0..30 * 10 {
            w.music = song(120.0, i as f32 / 30.0);
            p.tick(&w);
            assert_eq!(p.state, State::Work);
            nods += (p.nod() > 0.0 && !down) as u32;
            down = p.nod() > 0.0;
        }
        assert!((18..=21).contains(&nods), "{nods} nods to 20 beats");
    }
}
