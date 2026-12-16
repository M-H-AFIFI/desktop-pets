//! Moods, and the small things a pet does because of them: humming when
//! it's content, a sigh when it's been left on its own too long, a huff after
//! a rough toss. Also rolling, for the round ones, and the lean that makes
//! walking, swinging and dancing look less stiff.

use super::{FxKind, Pet, State, World};
use crate::sound::Sound;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Cheerful,
    Content,
    Bored,
    Lonely,
    Sleepy,
    Grumpy,
}

impl Mood {
    /// For the tray tooltip: "Mochi is cheerful".
    pub fn word(self) -> &'static str {
        match self {
            Mood::Cheerful => "cheerful",
            Mood::Content => "content",
            Mood::Bored => "bored",
            Mood::Lonely => "lonely",
            Mood::Sleepy => "sleepy",
            Mood::Grumpy => "grumpy",
        }
    }

    /// Walking speed in this mood, as a share of the usual.
    pub(super) fn pace(self) -> f32 {
        match self {
            Mood::Cheerful => 1.12,
            Mood::Content => 1.0,
            Mood::Bored => 0.9,
            Mood::Lonely => 0.8,
            Mood::Sleepy => 0.75,
            Mood::Grumpy => 1.05,
        }
    }
}

/// "Mochi is cheerful, Pom is sleepy" for the tray tooltip. Three at most,
/// so it fits.
pub fn feelings<'a>(pets: impl Iterator<Item = (&'a str, Mood)>) -> String {
    let all: Vec<_> = pets.collect();
    let mut line = all.iter().take(3).map(|(name, mood)| format!("{name} is {}", mood.word())).collect::<Vec<_>>().join(", ");
    if all.len() > 3 {
        line += &format!(" and {} more", all.len() - 3);
    }
    line
}

/// Left alone this long it gets bored, and lonely after that.
const BORED_AFTER: f32 = 7.0 * 60.0;
const LONELY_AFTER: f32 = 15.0 * 60.0;

impl Pet {
    /// Someone clicked, petted, fed or picked it up.
    pub(super) fn attention(&mut self) {
        self.alone_t = 0.0;
    }

    pub(super) fn update_mood(&mut self, w: &World, dt: f32) {
        self.alone_t += dt;
        if self.state == State::Sleep {
            self.awake_t = 0.0;
        } else {
            self.awake_t += dt;
        }
        self.grump = (self.grump - dt / 90.0).max(0.0);

        self.mood = if self.grump > 0.6 {
            Mood::Grumpy
        } else if (w.night && self.awake_t > 8.0 * 60.0) || self.awake_t > 20.0 * 60.0 {
            Mood::Sleepy
        } else if self.happiness >= 80.0 {
            Mood::Cheerful
        } else if self.alone_t > LONELY_AFTER && self.happiness < 60.0 {
            Mood::Lonely
        } else if self.alone_t > BORED_AFTER {
            Mood::Bored
        } else {
            Mood::Content
        };

        if self.hiccups > 0 && self.state == State::Idle && self.y <= 0.0 {
            self.set(State::Hiccup, 2.6);
        }
    }

    /// Something to do that suits the mood, picked now and then instead of
    /// a stroll or a fidget.
    pub(super) fn mood_idle(&mut self, w: &World, pick: f32) {
        // the taskbar edge makes a good bench, for pets with legs to dangle
        let can_sit = self.can_sit(w);
        // and the window you're on makes a better one, now and then
        let climb = match self.mood {
            Mood::Cheerful => (0.45..0.6).contains(&pick),
            Mood::Content => (0.3..0.4).contains(&pick),
            Mood::Bored => (0.75..0.85).contains(&pick),
            _ => false,
        };
        if climb && self.can_climb(w) {
            self.start_climb(w);
            return;
        }
        match self.mood {
            Mood::Content | Mood::Sleepy if can_sit && pick < 0.3 => self.start_sit(),
            Mood::Bored if can_sit && pick > 0.85 => self.start_sit(),
            Mood::Cheerful if self.traits.howls && pick < 0.15 => self.start_howl(w),
            Mood::Cheerful if pick < 0.45 => self.start_twirl(w.scale),
            Mood::Cheerful => self.start_hum(),
            Mood::Content if pick < 0.6 => self.start_hum(),
            Mood::Content => self.start_read(w.scale),
            Mood::Bored if pick < 0.4 => self.start_read(w.scale),
            Mood::Bored if pick < 0.75 => self.start_sigh(w.scale),
            Mood::Bored | Mood::Sleepy => self.start_stretch(),
            Mood::Lonely => {
                // looks over to where you are, then sighs
                self.facing_right = w.cursor.0 > self.x;
                self.start_sigh(w.scale);
            }
            Mood::Grumpy => self.start_huff(w),
        }
    }

    pub(super) fn start_twirl(&mut self, s: f32) {
        self.say(Sound::Whirl);
        self.spawn(FxKind::Sparkle, 0.0, 4.0 * s, 0.0, 8.0 * s, 1.0);
        self.set(State::Twirl, 1.2);
    }

    pub(super) fn start_hum(&mut self) {
        self.say(Sound::Hum);
        let len = self.rng.range(4.0, 6.0);
        self.set(State::Hum, len);
    }

    /// The taskbar edge makes a good bench, for pets with legs to dangle.
    pub(super) fn can_sit(&self, w: &World) -> bool {
        w.peek && !self.traits.flies && !self.traits.float
    }

    pub(super) fn start_sit(&mut self) {
        let len = self.rng.range(7.0, 15.0);
        self.squash(0.2);
        self.set(State::Sit, len);
    }

    /// How far the pet hangs over the edge and where its feet are, for the
    /// sitting pose. Eases down onto the edge and back up again.
    pub(super) fn perch(&self) -> (f32, f32) {
        let on_ledge = self.state == State::Climb && self.step == 1;
        if !matches!(self.state, State::Sit | State::Fish) && !on_ledge {
            return (0.0, 0.0);
        }
        let s = self.scale;
        let into = (self.state_t / 0.35).min(1.0);
        let out = ((self.state_len - self.state_t) / 0.3).clamp(0.0, 1.0);
        let down = (4.0 * into.min(out)).round() * s;
        // swings for a few seconds, rests, swings again
        let swinging = (self.state_t % 5.0) < 3.0 && into >= 1.0 && out >= 1.0 && (self.state != State::Fish || self.step == 1);
        let kick = if swinging { ((self.t * 4.5).sin() * 1.4).round() * s } else { 0.0 };
        (down, kick)
    }

    pub(super) fn start_read(&mut self, s: f32) {
        let len = self.rng.range(8.0, 14.0);
        self.fx.retain(|f| f.kind != FxKind::Book);
        self.spawn(FxKind::Book, 0.0, 0.0, 0.0, 0.0, len + 0.3);
        self.say(Sound::Page);
        self.move_props(s);
        self.set(State::Read, len);
    }

    pub(super) fn start_sigh(&mut self, s: f32) {
        let side = if self.facing_right { 1.0 } else { -1.0 };
        self.spawn(FxKind::Cloud, side * 6.0 * s, 3.0 * s, side * 2.0 * s, 3.0 * s, 2.2);
        self.say(Sound::Sigh);
        self.set(State::Sigh, 2.2);
    }

    pub(super) fn start_huff(&mut self, w: &World) {
        // turn its back on whoever did the throwing
        self.facing_right = w.cursor.0 < self.x;
        self.spawn(FxKind::Steam, 0.0, 2.0 * w.scale, 0.0, 6.0 * w.scale, 1.2);
        self.say(Sound::Huff);
        self.set(State::Huff, 1.8);
    }

    /// Rolls `dist` screen pixels one way or the other.
    pub(super) fn start_roll(&mut self, target_x: f32) {
        self.target_x = target_x;
        self.facing_right = target_x > self.x;
        self.say(Sound::Roll);
        self.set(State::Roll, 12.0);
    }

    pub(super) fn roll_step(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        let (lo, hi) = self.bounds(w);
        self.target_x = self.target_x.clamp(lo, hi);
        let dx = self.target_x - self.x;
        if dx.abs() < 1.0 || self.state_t > self.state_len {
            // ends the right way up, with a little wobble
            self.squash(0.25 * (1.0 + self.traits.squish));
            let len = self.rng.range(1.0, 2.5);
            self.set(State::Idle, len);
            return;
        }
        let speed = self.traits.speed * s * 1.4 * self.mood.pace();
        // speeds up from a standstill and slows into the stop
        let ease = (self.state_t / 0.3).min(1.0) * (dx.abs() / (12.0 * s)).clamp(0.35, 1.0);
        let step = (speed * ease * dt).min(dx.abs()) * dx.signum();
        self.x += step;
        let radius = (self.height(s) / 2.0).max(1.0);
        self.roll_angle += step / radius;
    }

    pub(super) fn mood_step(&mut self, w: &World) {
        let s = w.scale;
        match self.state {
            State::Hum => {
                // a note now and then while it sways
                if self.in_step() > 1.1 {
                    self.next_step();
                    self.note(s);
                    if self.step == 3 {
                        self.say(Sound::Hum);
                    }
                }
            }
            State::Sit => {
                // the odd hummed note while it sits and watches the world go by
                if self.in_step() > 4.0 {
                    self.next_step();
                    if self.mood == Mood::Content && self.rng.chance(0.5) {
                        self.note(s);
                    }
                }
            }
            State::Read => {
                if self.in_step() > 3.0 {
                    self.next_step();
                    self.say(Sound::Page);
                }
            }
            State::Huff => {
                // two stomps
                let at = [0.35, 0.95];
                if (self.step as usize) < at.len() && self.state_t > at[self.step as usize] {
                    self.next_step();
                    self.squash(0.3);
                    self.spawn(FxKind::Puff, 0.0, -self.height(s) + s, 0.0, 3.0 * s, 0.35);
                }
            }
            State::Hiccup => {
                let at = [0.3, 1.1, 1.9];
                if (self.step as usize) < at.len() && self.state_t > at[self.step as usize] {
                    self.next_step();
                    self.hiccups = self.hiccups.saturating_sub(1);
                    self.say(Sound::Hiccup);
                    self.hop(0.35);
                    self.spawn(FxKind::Bubble, 4.0 * s, 2.0 * s, 2.0 * s, 8.0 * s, 0.6);
                }
            }
            _ => {}
        }
        if self.state_t >= self.state_len {
            match self.state {
                State::Huff => self.grump = (self.grump - 0.3).max(0.0),
                State::Hiccup => self.hiccups = 0,
                // back up onto its feet with a little hop
                State::Sit => self.hop(0.3),
                _ => {}
            }
            self.fx.retain(|f| f.kind != FxKind::Book);
            let len = self.rng.range(1.0, 3.0);
            self.set(State::Idle, len);
        }
    }

    /// Eases the lean toward what the pet is doing right now.
    pub(super) fn lean(&mut self, dt: f32) {
        let dir = if self.facing_right { 1.0 } else { -1.0 };
        let s = self.scale.max(0.1);
        let t = self.state_t;
        let (want, pivot) = match self.state {
            // a waddle, leaning into the step
            State::Walk if self.traits.hops < 0.99 && !self.traits.float && !self.traits.flies => {
                ((self.anim_t * 7.0).sin() * 0.035 + 0.03 * dir, 0.0)
            }
            State::Zoomies | State::Chase => (0.12 * dir, 0.0),
            State::Look => (0.07 * dir, 0.0),
            State::Dizzy => ((self.t * 6.0).sin() * 0.12, 0.0),
            State::Happy if t < 0.6 => ((t * 14.0).sin() * 0.05 * (1.0 - t / 0.6), 0.0),
            State::Dance => ((self.t * 5.0).sin() * 0.08, 0.0),
            State::Hum => ((self.t * 2.5).sin() * 0.06, 0.0),
            State::Read | State::Write => (0.04 * dir, 0.0),
            State::Paint => (0.05 * dir, 0.0),
            // nose up to the sky
            State::Howl if self.step > 0 => (-0.09 * dir, 0.0),
            State::Kick | State::Plane if self.y <= 0.0 && self.hobby_moving() => (0.08 * dir, 0.0),
            State::Garden if self.step == 1 => (0.06 * dir, 0.0),
            // hangs from where it was grabbed and swings behind the cursor
            State::Drag => ((self.drag_vx / s * 0.003).clamp(-0.35, 0.35), 1.0),
            State::Fall => ((self.vx / s * 0.0012).clamp(-0.3, 0.3), 0.5),
            _ => (0.0, 0.0),
        };
        let k = 1.0 - (-12.0 * dt).exp();
        self.tilt += (want - self.tilt) * k;
        self.pivot += (pivot - self.pivot) * k;
        if self.tilt.abs() < 0.001 {
            self.tilt = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::activity::ToolState;
    use crate::scene::Scene;
    use crate::sprite::Traits;

    fn world() -> World {
        World {
            dt: 1.0 / 30.0,
            scale: 3.0,
            left: 0.0,
            right: 1920.0,
            cursor: (5000.0, 5000.0),
            cursor_moved: 0.0,
            hovered: false,
            night: false,
            tool: ToolState::Idle,
            music: 0.0,
            beat: false,
            wander: true,
            playful: true,
            play_alone: true,
            peek: true,
            taskbar: true,
            click: None,
            scene: Scene::None,
            winter: false,
            ledge: None,
        }
    }

    fn run(p: &mut Pet, w: &World, secs: f32) {
        for _ in 0..(secs * 30.0) as usize {
            p.tick(w);
        }
    }

    #[test]
    fn tooltip_line_reads_naturally() {
        assert_eq!(feelings([("Mochi", Mood::Cheerful)].into_iter()), "Mochi is cheerful");
        let many = [("A", Mood::Bored), ("B", Mood::Sleepy), ("C", Mood::Content), ("D", Mood::Lonely), ("E", Mood::Grumpy)];
        assert_eq!(feelings(many.into_iter()), "A is bored, B is sleepy, C is content and 2 more");
        assert_eq!(feelings(std::iter::empty()), "");
    }

    #[test]
    fn left_alone_it_gets_bored_then_lonely() {
        let mut p = Pet::new("m", Traits::default(), (20, 18), 1.0, 900.0, 5);
        p.happiness = 50.0;
        let w = world();
        run(&mut p, &w, 60.0);
        assert_eq!(p.mood, Mood::Content);
        p.alone_t = BORED_AFTER + 1.0;
        run(&mut p, &w, 0.1);
        assert_eq!(p.mood, Mood::Bored);
        p.alone_t = LONELY_AFTER + 1.0;
        run(&mut p, &w, 0.1);
        assert_eq!(p.mood, Mood::Lonely);
        p.click(3.0);
        run(&mut p, &w, 0.1);
        assert_ne!(p.mood, Mood::Lonely);
    }

    #[test]
    fn rough_tosses_make_it_grumpy_and_treats_fix_that() {
        let mut p = Pet::new("m", Traits::default(), (20, 18), 1.0, 900.0, 5);
        let w = world();
        run(&mut p, &w, 0.5);
        for _ in 0..2 {
            p.start_drag((900.0, 10.0));
            p.drag_to((1300.0, 400.0), 0.05);
            p.drag_to((1700.0, 400.0), 0.05);
            p.end_drag();
            run(&mut p, &w, 4.0);
        }
        assert_eq!(p.mood, Mood::Grumpy);
        p.treat(3.0);
        run(&mut p, &w, 0.1);
        assert_ne!(p.mood, Mood::Grumpy);
    }

    #[test]
    fn round_pets_roll_and_end_upright() {
        let traits = Traits { roll: 1.0, ..Traits::default() };
        let mut p = Pet::new("r", traits, (20, 20), 1.0, 900.0, 5);
        let w = world();
        run(&mut p, &w, 0.2);
        p.start_roll(1100.0);
        let mut turned = 0.0f32;
        for _ in 0..30 * 6 {
            p.tick(&w);
            turned = turned.max(p.pose().tilt.abs());
        }
        assert!(p.x > 1090.0, "got to {}", p.x);
        assert!(turned > 1.0, "should actually turn over, got {turned}");
        assert_ne!(p.state, State::Roll);
        assert_eq!(p.pose().tilt, 0.0);
    }

    #[test]
    fn mood_activities_finish_and_drop_their_props() {
        let w = world();
        for mood in [Mood::Cheerful, Mood::Content, Mood::Bored, Mood::Lonely, Mood::Sleepy, Mood::Grumpy] {
            for pick in [0.1, 0.5, 0.9] {
                let mut p = Pet::new("m", Traits::default(), (20, 18), 1.0, 900.0, 5);
                run(&mut p, &w, 0.2);
                p.mood = mood;
                p.mood_idle(&w, pick);
                let mut wd = world();
                wd.wander = false;
                wd.play_alone = false;
                wd.peek = false;
                run(&mut p, &wd, 16.0);
                assert!(!p.fx.iter().any(|f| f.kind == FxKind::Book), "{mood:?} {pick} still holds the book");
                assert!(p.sounds.len() <= 4);
            }
        }
    }

    #[test]
    fn hiccups_come_in_threes_then_stop() {
        let mut p = Pet::new("h", Traits::default(), (20, 18), 1.0, 900.0, 5);
        let w = world();
        run(&mut p, &w, 0.2);
        p.hiccups = 3;
        p.set(State::Idle, 5.0);
        let mut heard = 0;
        for _ in 0..30 * 4 {
            p.tick(&w);
            heard += p.sounds.iter().filter(|s| **s == Sound::Hiccup).count();
            p.sounds.clear();
        }
        assert_eq!(heard, 3);
        assert_eq!(p.hiccups, 0);
    }
}
