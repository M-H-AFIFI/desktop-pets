//! Even more to join in with: a drum while you make music, a clapperboard
//! while you cut a video, a checklist for your calendar, a map for planning
//! a trip, a pot of soup next to a recipe and a paper of its own while you
//! read the news. Plus three things to do on its own: a kite, a yo-yo and
//! bubble gum. And a high five when two pets meet.
//!
//! Since 1.8: a cube to turn over while you model something in 3D or work
//! on a game, headphones for podcasts and audiobooks, an umbrella for the
//! forecast and a flag for the football.

use super::*;

/// How long one throw of the yo-yo takes: seven frames of 90 ms in `fx.pet`.
const YOYO_THROW: f32 = 0.63;
/// The gum bubble pops once it reaches its biggest frame (the fifth, 160 ms each).
const GUM_POP: f32 = 0.72;
/// Ticks on the checklist before it's all done.
const LIST_ITEMS: u32 = 5;
/// The kite's line ends at the bottom corner of its sprite, this far from
/// the middle (half its width in `fx.pet`).
const KITE_HALF: f32 = 7.0;

impl Pet {
    /// Starts the activity for the newest kinds of app. Returns false for a
    /// scene that isn't one of these.
    pub(super) fn start_craft(&mut self, scene: Scene, s: f32) -> bool {
        let side = self.side(s);
        let h = self.height(s);
        self.caught = 0;
        match scene {
            Scene::Studio => {
                let len = self.rng.range(12.0, 20.0);
                self.set(State::Drum, len);
                self.spawn(FxKind::Drum, side, -h, 0.0, 0.0, len + 0.4);
                self.react_t = 0.8;
            }
            Scene::Film => {
                let len = self.rng.range(12.0, 20.0);
                self.set(State::Direct, len);
                self.spawn(FxKind::Clapper, 0.0, 0.0, 0.0, 0.0, len + 0.3);
                self.react_t = 1.4;
            }
            Scene::Plan => {
                let len = self.rng.range(12.0, 18.0);
                self.set(State::Plan, len);
                self.spawn(FxKind::List, 0.0, 0.0, 0.0, 0.0, len + 0.3);
                self.react_t = 1.6;
            }
            Scene::Travel => {
                let len = self.rng.range(12.0, 20.0);
                self.set(State::Trip, len);
                self.spawn(FxKind::Map, 0.0, 0.0, 0.0, 0.0, len + 0.3);
                self.say(Sound::Rustle);
                self.react_t = 1.8;
            }
            Scene::Cook => {
                let len = self.rng.range(14.0, 22.0);
                self.set(State::Cook, len);
                self.spawn(FxKind::Pot, side, -h, 0.0, 0.0, len + 0.4);
                self.say(Sound::Simmer);
                self.react_t = 1.5;
            }
            Scene::News => {
                let len = self.rng.range(14.0, 24.0);
                self.set(State::News, len);
                self.spawn(FxKind::Paper, 0.0, 0.0, 0.0, 0.0, len + 0.3);
                self.say(Sound::Rustle);
                self.react_t = 2.0;
            }
            Scene::Social => {
                let len = self.rng.range(12.0, 20.0);
                self.set(State::Scroll, len);
                self.spawn(FxKind::Phone, 0.0, 0.0, 0.0, 0.0, len + 0.3);
                self.react_t = 1.0;
            }
            Scene::Files => {
                let len = self.rng.range(12.0, 20.0);
                self.set(State::Tidy, len);
                self.spawn(FxKind::Folder, 0.0, 0.0, 0.0, 0.0, len + 0.6);
                self.say(Sound::Rustle);
                self.react_t = 0.8;
            }
            Scene::System => {
                let len = self.rng.range(12.0, 20.0);
                self.set(State::Tinker, len);
                self.spawn(FxKind::Spanner, 0.0, 0.0, 0.0, 0.0, len + 0.3);
                self.react_t = 0.8;
            }
            Scene::Build => {
                let len = self.rng.range(14.0, 22.0);
                self.set(State::Build, len);
                self.spawn(FxKind::Cube, 0.0, 0.0, 0.0, 0.0, len + 0.6);
                self.react_t = 1.2;
            }
            Scene::Listen => {
                let len = self.rng.range(20.0, 36.0);
                self.set(State::Listen, len);
                self.spawn(FxKind::Headphones, 0.0, 0.0, 0.0, 0.0, len + 0.3);
                self.react_t = 2.5;
            }
            Scene::Weather => {
                let len = self.rng.range(10.0, 16.0);
                self.set(State::Weather, len);
                self.spawn(FxKind::Umbrella, 0.0, 0.0, 0.0, 0.0, len + 0.4);
                self.react_t = 0.4;
            }
            Scene::Sports => {
                let len = self.rng.range(14.0, 24.0);
                self.set(State::Sports, len);
                self.spawn(FxKind::Flag, 0.0, 0.0, 0.0, 0.0, len + 0.3);
                self.react_t = 1.0;
            }
            _ => return false,
        }
        self.move_props(s);
        true
    }

    /// Taps out a beat. Every so often it gets carried away with a fill and
    /// the notes fly.
    pub(super) fn drum_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.next_step();
            let side = self.side(s);
            let h = self.height(s);
            if self.step % 8 == 0 {
                // a fill: a quick roll and a crash
                self.react_t = 1.2;
                for i in 0..3 {
                    let x = side + (i as f32 - 1.0) * 4.0 * s;
                    self.spawn(FxKind::Note, x, -h + 8.0 * s, x * 0.3, (9.0 + i as f32 * 2.0) * s, 1.0);
                }
                self.say(Sound::Drum);
                self.squash(-0.25);
                if self.rng.chance(0.4) {
                    self.flair();
                }
            } else {
                // a steady beat, with the odd note floating off
                self.react_t = if self.step % 2 == 0 { 0.4 } else { 0.5 };
                self.say(Sound::Drum);
                self.squash(-0.08);
                if self.rng.chance(0.25) {
                    self.spawn(FxKind::Note, side, -h + 8.0 * s, side.signum() * 3.0 * s, 8.0 * s, 0.9);
                }
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    /// Snaps the clapperboard for each take and acts out the scene.
    pub(super) fn direct_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(2.6, 3.8);
            self.next_step();
            self.say(Sound::Clack);
            self.squash(-0.15);
        }
        // a beat after the clap, the scene: a hop, a spin or a little bow
        if self.step > 0 && self.in_step() > 0.5 && self.in_step() - w.dt <= 0.5 {
            match self.step % 3 {
                0 => self.flair(),
                1 => {
                    self.hop(0.6);
                    self.spawn(FxKind::Star, 0.0, 3.0 * s, 0.0, 9.0 * s, 0.9);
                }
                _ => {
                    self.facing_right = !self.facing_right;
                    self.spawn(FxKind::Sparkle, 0.0, 2.0 * s, 0.0, 6.0 * s, 0.8);
                }
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    /// Reads down the list and ticks things off, one by one.
    pub(super) fn plan_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(1.6, 2.6);
            self.next_step();
            let h = self.height(s);
            let dir = if self.facing_right { 1.0 } else { -1.0 };
            let half = self.width(s) / 2.0;
            if self.caught < LIST_ITEMS && self.rng.chance(0.75) {
                self.caught += 1;
                self.spawn(FxKind::Tick, dir * half * 0.4, -h * 0.25, dir * 3.0 * s, 10.0 * s, 0.8);
                self.say(Sound::Tick);
                self.squash(-0.1);
                if self.caught == LIST_ITEMS {
                    // everything done
                    self.spawn(FxKind::Sparkle, 0.0, 2.0 * s, 0.0, 6.0 * s, 0.9);
                    self.flair();
                }
            } else {
                // hmm, when was that again?
                self.spawn(FxKind::Question, 3.0 * s, 2.0 * s, 0.0, 3.0 * s, 1.1);
                self.say(Sound::Page);
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    /// Turns the map about, looks around and pins the places it likes.
    pub(super) fn trip_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(1.8, 3.0);
            self.next_step();
            let h = self.height(s);
            let dir = if self.facing_right { 1.0 } else { -1.0 };
            let half = self.width(s) / 2.0;
            let roll = self.rng.f();
            if roll < 0.45 {
                // there: a pin goes in
                let x = dir * (half * 0.4 + self.rng.range(-2.0, 2.0) * s);
                self.spawn(FxKind::Pin, x, -h * 0.1, 0.0, -10.0 * s, 0.45);
                self.say(Sound::Tap);
                self.heart(s);
                self.squash(-0.15);
            } else if roll < 0.75 {
                // which way up does this go?
                self.facing_right = !self.facing_right;
                self.say(Sound::Rustle);
            } else {
                self.spawn(FxKind::Question, 3.0 * s, 2.0 * s, 0.0, 3.0 * s, 1.1);
            }
        }
        if self.state_t > self.state_len {
            if self.rng.chance(0.5) {
                self.spawn(FxKind::Plane, 0.0, 2.0 * s, self.side(s).signum() * 20.0 * s, 8.0 * s, 1.0);
                self.say(Sound::Swoosh);
            }
            self.done_joining();
        }
    }

    /// Stirs, lets it bubble and has a taste. Sometimes it's still too hot.
    pub(super) fn cook_step(&mut self, w: &World) {
        let s = w.scale;
        let side = self.side(s);
        let h = self.height(s);
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(1.8, 2.8);
            self.next_step();
            self.spawn(FxKind::Steam, side, -h + 10.0 * s, 0.0, 6.0 * s, 1.0);
            if self.step % 4 == 0 {
                // a taste
                self.react_t = 1.6;
                if self.rng.chance(0.3) {
                    self.spawn(FxKind::Puff, side * 0.4, -h * 0.35, side.signum() * 6.0 * s, 4.0 * s, 0.5);
                    self.say(Sound::Huff);
                    self.squash(0.2);
                } else {
                    self.heart(s);
                    self.say(Sound::Sip);
                    self.squash(-0.2);
                }
            } else {
                self.say(Sound::Simmer);
            }
        }
        if self.state_t > self.state_len {
            self.flair();
            self.done_joining();
        }
    }

    /// Turns the pages. Some stories are a surprise, some are a puzzle.
    pub(super) fn news_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(2.4, 4.0);
            self.next_step();
            let roll = self.rng.f();
            if roll < 0.55 {
                self.say(Sound::Page);
            } else if roll < 0.75 {
                self.spawn(FxKind::Alert, 0.0, 2.0 * s, 0.0, 3.0 * s, 1.0);
                self.say(Sound::Gasp);
                self.squash(0.25);
            } else if roll < 0.9 {
                self.spawn(FxKind::Question, 3.0 * s, 2.0 * s, 0.0, 3.0 * s, 1.1);
            } else {
                self.heart(s);
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    /// Flicks through its feed: mostly hearts, now and then something it has
    /// to laugh at.
    pub(super) fn scroll_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(0.9, 2.2);
            self.next_step();
            let x = self.paw_x(s);
            match (self.rng.f() * 10.0) as u8 {
                0..=4 => {
                    let drift = self.rng.range(-4.0, 4.0) * s;
                    self.spawn(FxKind::Heart, x, -self.height(s) * 0.3, drift, 16.0 * s, 1.1);
                    if self.step % 3 == 0 {
                        self.say(Sound::Pop);
                    }
                }
                5 | 6 => {
                    self.say(Sound::Giggle);
                    self.squash(-0.2);
                }
                7 => {
                    self.spawn(FxKind::Alert, 0.0, 2.0 * s, 0.0, 3.0 * s, 1.0);
                    self.say(Sound::Gasp);
                    self.squash(0.25);
                }
                _ => {}
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    /// One sheet after another into the folder. It loses count now and then.
    pub(super) fn tidy_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(1.1, 1.8);
            self.next_step();
            if self.step % 6 == 5 {
                self.spawn(FxKind::Question, 3.0 * s, 2.0 * s, 0.0, 3.0 * s, 1.1);
            } else {
                let (h, side) = (self.height(s), self.side(s));
                self.spawn(FxKind::Sheet, -side * 0.6, -h * 0.35, side * 2.2, -4.0 * s, 0.7);
                self.say(if self.step % 2 == 0 { Sound::Page } else { Sound::Rustle });
                self.squash(-0.08);
            }
        }
        if self.state_t > self.state_len {
            self.spawn(FxKind::Tick, 0.0, 2.0 * s, 0.0, 6.0 * s, 1.0);
            self.done_joining();
        }
    }

    /// Tap, tap, a spark, and a long look at what it did.
    pub(super) fn tinker_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.next_step();
            let paw = self.paw_x(s);
            if self.step % 4 == 0 {
                self.react_t = 1.8;
                let what = if self.rng.chance(0.6) { FxKind::Question } else { FxKind::Bulb };
                self.spawn(what, 3.0 * s, 2.0 * s, 0.0, 3.0 * s, 1.2);
                if what == FxKind::Bulb {
                    self.say(Sound::Idea);
                }
            } else {
                self.react_t = self.rng.range(0.5, 0.8);
                self.say(Sound::Tap);
                self.spawn(FxKind::Spark, paw * 1.3, -self.height(s) * 0.8, paw * 0.8, 10.0 * s, 0.4);
                self.squash(0.1);
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    /// Turns the cube round, nudges a corner, and every so often stands
    /// back to look. At the end it gets its colours.
    pub(super) fn build_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(1.4, 2.6);
            self.next_step();
            if self.step % 4 == 0 {
                self.spawn(FxKind::Question, 3.0 * s, 2.0 * s, 0.0, 3.0 * s, 1.1);
            } else {
                self.say(Sound::Tick);
                self.squash(-0.08);
            }
        }
        if self.state_t > self.state_len - 1.0 && !self.fx.iter().any(|f| f.kind == FxKind::CubeDone) {
            for f in self.fx.iter_mut().filter(|f| f.kind == FxKind::Cube) {
                f.kind = FxKind::CubeDone;
            }
            self.say(Sound::Ding);
            self.spawn(FxKind::Sparkle, self.paw_x(s), -self.height(s) * 0.2, 0.0, 6.0 * s, 0.9);
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    /// Headphones on. Nods along, laughs at the jokes and now and then
    /// looks very thoughtful.
    pub(super) fn listen_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(3.0, 6.0);
            self.next_step();
            let roll = self.rng.f();
            if roll < 0.35 {
                self.squash(-0.15);
                self.say(Sound::Giggle);
            } else if roll < 0.6 {
                self.spawn(FxKind::Bulb, 0.0, 4.0 * s, 0.0, 4.0 * s, 1.2);
            } else {
                self.spawn(FxKind::Note, self.side(s), 0.0, self.side(s).signum() * 3.0 * s, 6.0 * s, 1.2);
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    /// Rain on the umbrella, then the sun comes out and it gets put away.
    pub(super) fn weather_step(&mut self, w: &World) {
        let s = w.scale;
        let sunny = self.state_t > self.state_len * 0.65;
        if self.react_t <= 0.0 && !sunny {
            self.react_t = self.rng.range(0.25, 0.5);
            let x = self.paw_x(s) + self.rng.range(-6.0, 6.0) * s;
            self.spawn(FxKind::Drop, x, 14.0 * s, 0.0, -18.0 * s, 0.5);
            if self.rng.chance(0.2) {
                self.say(Sound::Drip);
            }
        }
        if sunny && self.step == 0 {
            self.next_step();
            for f in self.fx.iter_mut().filter(|f| f.kind == FxKind::Umbrella) {
                f.life = f.life.min(f.age + 0.4);
            }
            self.spawn(FxKind::Sparkle, 0.0, 4.0 * s, 0.0, 5.0 * s, 1.2);
            self.say(Sound::Hello);
            self.hop(0.6);
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    /// Waves the flag, and goes wild now and then, as if someone scored.
    pub(super) fn sports_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(2.0, 4.0);
            self.next_step();
            if self.step % 5 == 0 {
                self.hop(1.0);
                for i in 0..3 {
                    let x = (i as f32 - 1.0) * 6.0 * s;
                    self.spawn(FxKind::Star, x, 3.0 * s, x, 10.0 * s, 0.9);
                }
                self.say(Sound::Cheer);
            } else if self.rng.chance(0.3) {
                self.spawn(FxKind::Alert, 0.0, 2.0 * s, 0.0, 3.0 * s, 0.9);
                self.say(Sound::Gasp);
            } else {
                self.squash(-0.1);
                self.say(Sound::Clap);
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    // ---- on its own ---------------------------------------------------------------

    pub(super) fn start_kite(&mut self, s: f32) {
        let len = self.rng.range(10.0, 16.0);
        self.set(State::Kite, len);
        self.spawn(FxKind::Kite, 0.0, 0.0, 0.0, 0.0, len + 0.3);
        self.move_props(s);
        self.react_t = 1.0;
    }

    /// Holds the line while the kite bobs about, and leans into the gusts.
    pub(super) fn kite_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(1.8, 3.2);
            self.next_step();
            if self.rng.chance(0.45) {
                self.say(Sound::Flutter);
            }
            if self.step % 4 == 0 {
                // a big gust
                self.hop(0.5);
                self.spawn(FxKind::Sparkle, self.kite_x(s), 14.0 * s, 0.0, 4.0 * s, 0.8);
                self.say(Sound::Whee);
            }
        }
        if self.state_t > self.state_len {
            self.heart(s);
            self.set(State::Happy, 1.2);
        }
    }

    pub(super) fn start_yoyo(&mut self, s: f32) {
        // a whole number of throws, so it ends with the yo-yo back in the paw
        let throws = 8.0 + (self.rng.f() * 6.0).floor();
        let len = throws * YOYO_THROW;
        self.set(State::Yoyo, len);
        self.spawn(FxKind::Yoyo, 0.0, 0.0, 0.0, 0.0, len + 0.2);
        self.move_props(s);
        self.react_t = 0.0;
    }

    /// Down and up, again and again, with a spin at the bottom.
    pub(super) fn yoyo_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t += YOYO_THROW;
            self.next_step();
            self.say(Sound::Zip);
            if self.step % 5 == 0 {
                self.spawn(FxKind::Sparkle, self.paw_x(s), -self.height(s) * 0.6, 0.0, 5.0 * s, 0.7);
            }
        }
        if self.state_t > self.state_len {
            self.flair();
            self.set(State::Happy, 1.2);
        }
    }

    pub(super) fn start_gum(&mut self, s: f32) {
        let len = self.rng.range(6.0, 9.0);
        self.set(State::Gum, len);
        self.react_t = 0.6;
        let _ = s;
    }

    /// Chews, blows a bubble, and pop. Then again.
    pub(super) fn gum_step(&mut self, w: &World) {
        let s = w.scale;
        let blowing = self.fx.iter().find(|f| f.kind == FxKind::Gum).map(|f| f.age);
        match blowing {
            Some(age) if age >= GUM_POP => {
                self.fx.retain(|f| f.kind != FxKind::Gum);
                let (x, y) = self.gum_spot(s);
                self.spawn(FxKind::Puff, x, y + 3.0 * s, 0.0, 2.0 * s, 0.35);
                self.say(Sound::Pop);
                self.squash(0.3);
                self.caught += 1;
                self.next_step();
                self.react_t = self.rng.range(0.8, 1.4);
            }
            Some(_) => {}
            None if self.react_t <= 0.0 && self.state_t + GUM_POP < self.state_len => {
                let (x, y) = self.gum_spot(s);
                self.spawn(FxKind::Gum, x, y, 0.0, 0.0, GUM_POP + 0.5);
            }
            None => {}
        }
        if self.state_t > self.state_len && blowing.is_none() {
            if self.caught >= 3 {
                self.spawn(FxKind::Star, 0.0, 3.0 * s, 0.0, 9.0 * s, 0.9);
            }
            self.set(State::Happy, 1.0);
        }
    }

    // ---- saying hello -------------------------------------------------------------

    /// Hops up and claps paws with the pet next to it.
    pub(super) fn high_five(&mut self, other_x: f32, s: f32) {
        self.set(State::Happy, 1.6);
        self.hop(0.7);
        // the two pets do this at once, so only the one on the left claps
        // out loud and draws the star where their paws meet
        if other_x > self.x {
            let mid = ((other_x - self.x) / 2.0).min(self.width(s));
            self.spawn(FxKind::Star, mid, 2.0 * s, 0.0, 10.0 * s, 0.9);
            self.spawn(FxKind::Sparkle, mid, 0.0, 0.0, 6.0 * s, 0.7);
            self.say(Sound::Clap);
        } else {
            self.heart(s);
        }
    }

    // ---- looks --------------------------------------------------------------------

    /// The paw on the side the pet faces.
    fn paw_x(&self, s: f32) -> f32 {
        let dir = if self.facing_right { 1.0 } else { -1.0 };
        dir * self.width(s) / 2.0 * 0.4
    }

    /// Where the kite flies: up and out past the paw holding the line. The
    /// line in the sprite runs down to its bottom corner.
    fn kite_x(&self, s: f32) -> f32 {
        let paw = self.paw_x(s);
        paw + paw.signum() * KITE_HALF * s
    }

    /// Just in front of the mouth, where the bubble grows.
    fn gum_spot(&self, s: f32) -> (f32, f32) {
        (self.paw_x(s) * 0.6, -self.height(s) * 0.3 - 3.5 * s)
    }

    pub(super) fn craft_anim(&self) -> &'static str {
        let fresh = self.step > 0 && self.in_step() < 0.45;
        match self.state {
            State::Drum if self.step % 8 == 0 && fresh => "happy",
            State::Drum if self.in_step() < 0.15 => "work",
            State::Direct if self.step > 0 && (0.5..1.4).contains(&self.in_step()) => "happy",
            State::Plan | State::Trip if fresh => "happy",
            State::Scroll if self.step > 0 && fresh => "happy",
            State::Tinker if self.step % 4 == 0 && self.step > 0 => "blink",
            State::Tidy | State::Tinker => "work",
            State::Plan | State::Trip | State::News | State::Scroll => "read",
            State::Cook if self.step % 4 == 0 && fresh => "happy",
            State::Cook => "work",
            State::Kite if self.y > 0.0 => "happy",
            State::Yoyo if self.step % 5 == 0 && fresh => "happy",
            State::Gum if fresh => "blink",
            State::Build if self.step % 4 == 0 && self.step > 0 => "blink",
            State::Build => "work",
            State::Listen if self.step > 0 && self.in_step() < 0.6 => "happy",
            State::Listen => "hum",
            State::Weather if self.step > 0 => "happy",
            State::Sports if self.step % 5 == 0 && fresh => "happy",
            State::Sports if fresh => "dance",
            _ => "idle",
        }
    }

    /// A nod on the beat, a stir of the pot and a lean into the wind.
    pub(super) fn craft_wobble(&self) -> (f32, f32, f32) {
        let s = self.scale;
        let dir = if self.facing_right { 1.0 } else { -1.0 };
        match self.state {
            State::Drum if self.in_step() < 0.12 => (dir * 0.4 * s, 1.03, 0.97),
            State::Cook => ((self.t * 5.0).sin() * 0.5 * s, 1.0, 1.0),
            State::Kite => (-dir * (self.t * 1.3).sin().abs() * 0.4 * s, 1.0, 1.0),
            // a slow nod along to the talking
            State::Listen => {
                let n = ((self.t * 2.2).sin() * 0.02 * 8.0).round() / 8.0;
                (0.0, 1.0, 1.0 - n.abs())
            }
            State::Gum if self.fx.iter().any(|f| f.kind == FxKind::Gum) => (0.0, 1.0, 1.0),
            State::Gum => {
                // chewing
                let c = (self.t * 9.0).sin() * 0.02;
                (0.0, 1.0 - c, 1.0 + c * 0.5)
            }
            _ => (0.0, 1.0, 1.0),
        }
    }

    /// Keeps each prop in the paws or on the floor beside the pet.
    pub(super) fn move_craft_props(&mut self, s: f32) {
        let side = self.side(s);
        let h = self.height(s);
        let paw = self.paw_x(s);
        let kite = (self.kite_x(s), -h * 0.45 + ((self.t * 1.7).sin() * 1.2).round() * s);
        let gum = self.gum_spot(s);
        // the board shuts for a moment on each take
        let shut = self.state == State::Direct && self.step > 0 && self.in_step() < 0.3;
        let tap = self.in_step() < 0.1;
        let state = self.state;
        for f in &mut self.fx {
            match (state, f.kind) {
                (State::Drum, FxKind::Drum) | (State::Cook, FxKind::Pot) => (f.x, f.y) = (side, -h),
                (State::Direct, FxKind::Clapper | FxKind::ClapperShut) => {
                    f.kind = if shut { FxKind::ClapperShut } else { FxKind::Clapper };
                    (f.x, f.y) = (paw * 1.1, -h * 0.45);
                }
                (State::Plan, FxKind::List) => (f.x, f.y) = (paw, -h * 0.5),
                (State::Trip, FxKind::Map) => (f.x, f.y) = (paw, -h * 0.45),
                (State::News, FxKind::Paper) => (f.x, f.y) = (paw * 0.9, -h * 0.45),
                (State::Scroll, FxKind::Phone) => (f.x, f.y) = (paw * 0.9, -h * 0.4),
                (State::Tidy, FxKind::Folder) => (f.x, f.y) = (side, -h),
                (State::Tinker, FxKind::Spanner) => (f.x, f.y) = (paw * 1.1, -h * 0.4 + if tap { 2.0 * s } else { 0.0 }),
                (State::Kite, FxKind::Kite) => (f.x, f.y) = kite,
                // the string hangs from the paw, so the sprite's top is there
                (State::Yoyo, FxKind::Yoyo) => (f.x, f.y) = (paw, -h * 0.35 - 9.0 * s),
                (State::Gum, FxKind::Gum) => (f.x, f.y) = gum,
                (State::Build, FxKind::Cube | FxKind::CubeDone) => (f.x, f.y) = (paw * 1.2, -h * 0.35),
                (State::Listen, FxKind::Headphones) => (f.x, f.y) = (0.0, -s),
                (State::Weather, FxKind::Umbrella) => (f.x, f.y) = (paw, 8.0 * s),
                (State::Sports, FxKind::Flag) => (f.x, f.y) = (paw, -h * 0.25),
                _ => continue,
            }
            (f.vx, f.vy) = (0.0, 0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(scene: Scene) -> World {
        World { scene, play_alone: false, peek: false, ..World::quiet() }
    }

    fn pet() -> Pet {
        Pet::new("test", Traits::default(), (20, 18), 1.0, 900.0, 7)
    }

    fn run_until(p: &mut Pet, w: &World, secs: f32, done: impl Fn(&Pet) -> bool) -> bool {
        for _ in 0..(secs / w.dt) as usize {
            p.tick(w);
            if done(p) {
                return true;
            }
        }
        false
    }

    /// Runs until the state changes, collecting every sound on the way.
    fn play_out(p: &mut Pet, w: &World, state: State, secs: f32) -> Vec<Sound> {
        let mut heard = Vec::new();
        for _ in 0..(secs / w.dt) as usize {
            p.tick(w);
            heard.append(&mut p.sounds);
            if p.state != state {
                break;
            }
        }
        heard
    }

    #[test]
    fn newest_apps_bring_out_their_props_and_sounds() {
        for (scene, state, prop, sound) in [
            (Scene::Studio, State::Drum, FxKind::Drum, Sound::Drum),
            (Scene::Film, State::Direct, FxKind::Clapper, Sound::Clack),
            (Scene::Plan, State::Plan, FxKind::List, Sound::Tick),
            (Scene::Travel, State::Trip, FxKind::Map, Sound::Rustle),
            (Scene::Cook, State::Cook, FxKind::Pot, Sound::Simmer),
            (Scene::News, State::News, FxKind::Paper, Sound::Rustle),
            (Scene::Files, State::Tidy, FxKind::Folder, Sound::Page),
            (Scene::System, State::Tinker, FxKind::Spanner, Sound::Tap),
        ] {
            let mut p = pet();
            let w = world(scene);
            assert!(run_until(&mut p, &w, 30.0, |p| p.state == state), "{scene:?}");
            assert!(p.fx.iter().any(|f| f.kind == prop), "{scene:?}");
            let mut heard = std::mem::take(&mut p.sounds);
            heard.extend(play_out(&mut p, &w, state, 30.0));
            assert!(heard.contains(&sound), "{scene:?} {heard:?}");
            // the prop goes away once it's done
            assert!(run_until(&mut p, &w, 3.0, |p| !p.fx.iter().any(|f| f.kind == prop)), "{scene:?}");
        }
    }

    #[test]
    fn the_clapperboard_snaps_shut_for_each_take() {
        let mut p = pet();
        let w = world(Scene::Film);
        assert!(run_until(&mut p, &w, 30.0, |p| p.state == State::Direct));
        assert!(run_until(&mut p, &w, 6.0, |p| p.fx.iter().any(|f| f.kind == FxKind::ClapperShut)));
        assert!(run_until(&mut p, &w, 2.0, |p| p.fx.iter().any(|f| f.kind == FxKind::Clapper)));
    }

    #[test]
    fn the_checklist_gets_finished() {
        let mut p = pet();
        let w = world(Scene::Plan);
        assert!(run_until(&mut p, &w, 30.0, |p| p.state == State::Plan));
        p.state_len = 60.0;
        assert!(run_until(&mut p, &w, 60.0, |p| p.caught == LIST_ITEMS));
    }

    #[test]
    fn the_kite_flies_above_the_pet_on_its_side() {
        let w = world(Scene::None);
        for facing_right in [true, false] {
            let mut p = pet();
            p.facing_right = facing_right;
            p.start_kite(w.scale);
            p.tick(&w);
            let k = p.fx.iter().find(|f| f.kind == FxKind::Kite).unwrap();
            assert_eq!(k.x > 0.0, facing_right);
            // the line's end reaches back to the paw
            let line_end = k.x - k.x.signum() * KITE_HALF * w.scale;
            assert!((line_end - p.paw_x(w.scale)).abs() < 0.01);
            let heard = play_out(&mut p, &w, State::Kite, 20.0);
            assert_ne!(p.state, State::Kite);
            assert!(heard.contains(&Sound::Flutter) || heard.contains(&Sound::Whee), "{heard:?}");
        }
    }

    #[test]
    fn the_yoyo_ends_back_in_the_paw() {
        let mut p = pet();
        let w = world(Scene::None);
        p.start_yoyo(w.scale);
        let len = p.state_len;
        // a whole number of throws, so the last frame is the yo-yo in hand
        let throws = len / YOYO_THROW;
        assert!((throws - throws.round()).abs() < 1e-3);
        let heard = play_out(&mut p, &w, State::Yoyo, 20.0);
        let zips = heard.iter().filter(|&&s| s == Sound::Zip).count();
        assert!(zips as f32 >= throws.round() - 1.0, "{zips} of {throws}");
    }

    #[test]
    fn gum_bubbles_pop() {
        let mut p = pet();
        let w = world(Scene::None);
        p.start_gum(w.scale);
        let heard = play_out(&mut p, &w, State::Gum, 15.0);
        assert_ne!(p.state, State::Gum);
        assert!(heard.iter().filter(|&&s| s == Sound::Pop).count() >= 2, "{heard:?}");
        // and no bubble is left hanging in the air
        assert!(!p.fx.iter().any(|f| f.kind == FxKind::Gum));
    }

    #[test]
    fn two_pets_high_five_with_one_clap() {
        let w = world(Scene::None);
        let (mut a, mut b) = (pet(), Pet::new("test", Traits::default(), (20, 18), 1.0, 950.0, 9));
        a.tick(&w);
        b.tick(&w);
        a.sounds.clear();
        b.sounds.clear();
        let (ax, bx) = (a.x, b.x);
        a.greet(bx, w.scale, true);
        b.greet(ax, w.scale, true);
        let claps = [&a, &b].iter().filter(|p| p.sounds.contains(&Sound::Clap)).count();
        assert_eq!(claps, 1);
        assert!(a.y > 0.0 && b.y > 0.0, "both hop");
    }
}
