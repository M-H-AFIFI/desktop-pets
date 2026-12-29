//! More things to join in with: posting letters while you do your email,
//! counting on an abacus in a spreadsheet, flash cards while you learn,
//! posing for photos and a little shopping bag. And each pet's own way of
//! showing it's pleased with how something went.

use super::*;
use crate::sound::Voice;

/// Most things it buys in one trip, so the coins don't go on all day.
const MAX_BUYS: u32 = 4;

impl Pet {
    /// Starts the activity for one of the newer kinds of app. Returns false
    /// for a scene that isn't one of these.
    pub(super) fn start_errand(&mut self, scene: Scene, s: f32) -> bool {
        let h = self.height(s);
        let side = self.side(s);
        self.caught = 0;
        match scene {
            Scene::Mail => {
                let len = self.rng.range(12.0, 22.0);
                self.set(State::Mail, len);
                self.spawn(FxKind::Letter, 0.0, 0.0, 0.0, 0.0, len + 0.3);
                self.react_t = 1.0;
            }
            Scene::Sheets => {
                let len = self.rng.range(12.0, 20.0);
                self.set(State::Count, len);
                self.spawn(FxKind::Abacus, side, -h, 0.0, 0.0, len + 0.4);
                self.react_t = 0.6;
            }
            Scene::Learn => {
                let len = self.rng.range(14.0, 24.0);
                self.set(State::Study, len);
                self.spawn(FxKind::Card, 0.0, 0.0, 0.0, 0.0, len + 0.3);
                self.say(Sound::Page);
                self.react_t = 1.5;
            }
            Scene::Photo => {
                let len = self.rng.range(10.0, 18.0);
                self.set(State::Pose, len);
                // the camera stays put while the pet turns this way and that
                self.play_dir = side.signum();
                self.spawn(FxKind::Camera, 0.0, -h, 0.0, 0.0, len + 0.4);
                self.react_t = 1.2;
            }
            Scene::Shop => {
                let len = self.rng.range(12.0, 20.0);
                self.set(State::Shop, len);
                self.spawn(FxKind::Bag, side, -h, 0.0, 0.0, len + 0.4);
                self.react_t = 1.0;
            }
            _ => return false,
        }
        self.move_props(s);
        true
    }

    /// Writes a letter, folds it and sends it flying. Now and then one comes in.
    pub(super) fn mail_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(1.8, 3.0);
            self.next_step();
            let h = self.height(s);
            let dir = if self.facing_right { 1.0 } else { -1.0 };
            let half = self.width(s) / 2.0;
            if self.rng.chance(0.7) {
                self.spawn(FxKind::Sent, dir * half * 0.5, -h * 0.35, dir * 24.0 * s, 16.0 * s, 0.8);
                self.say(Sound::Swoosh);
                self.squash(-0.15);
            } else {
                // you've got mail
                self.spawn(FxKind::Sent, -dir * 20.0 * s, 6.0 * s, dir * 22.0 * s, -6.0 * s, 0.75);
                self.spawn(FxKind::Bell, 0.0, 2.0 * s, 0.0, 3.0 * s, 0.9);
                self.say(Sound::Boop);
                self.squash(0.25);
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    /// Slides the beads along, and every so often the sum comes out.
    pub(super) fn count_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(0.5, 0.9);
            self.next_step();
            let h = self.height(s);
            let side = self.side(s);
            if self.step % 6 == 5 {
                // that adds up
                self.react_t = 1.4;
                self.spawn(FxKind::Sparkle, side, -h + 9.0 * s, 0.0, 6.0 * s, 0.8);
                self.say(Sound::Idea);
                self.squash(-0.2);
                if self.rng.chance(0.4) {
                    self.flair();
                }
            } else if self.rng.chance(0.12) {
                self.spawn(FxKind::Question, 3.0 * s, 2.0 * s, 0.0, 3.0 * s, 1.1);
            } else if self.rng.chance(0.4) {
                self.say(Sound::Tap);
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    /// Flash cards: a think, then either a bright idea or a puzzled look.
    pub(super) fn study_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(2.0, 3.5);
            self.next_step();
            if self.rng.chance(0.65) {
                self.caught += 1;
                self.spawn(FxKind::Bulb, 3.0 * s, 3.0 * s, 0.0, 4.0 * s, 1.2);
                self.say(Sound::Idea);
                self.squash(-0.2);
                if self.caught % 3 == 0 {
                    self.spawn(FxKind::Star, -3.0 * s, 3.0 * s, 0.0, 10.0 * s, 1.0);
                    self.flair();
                }
            } else {
                self.spawn(FxKind::Question, 3.0 * s, 2.0 * s, 0.0, 3.0 * s, 1.2);
                self.squash(0.1);
                if self.rng.chance(0.5) {
                    self.say(Sound::Page);
                }
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    /// Strikes a pose, the camera flashes, then a different pose.
    pub(super) fn pose_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(2.4, 3.8);
            self.next_step();
            let h = self.height(s);
            let cam = self.camera_x(s);
            self.spawn(FxKind::Flash, cam - self.play_dir * 3.0 * s, -h + 9.0 * s, 0.0, 0.0, 0.3);
            self.say(Sound::Shutter);
            self.squash(-0.25);
            if self.step % 3 == 0 {
                self.flair();
            } else if self.rng.chance(0.5) {
                self.spawn(FxKind::Sparkle, 0.0, 2.0 * s, 0.0, 6.0 * s, 0.8);
            }
        }
        // the next pose, once the flash has gone
        if self.step > 0 && self.in_step() > 0.9 && self.in_step() - w.dt <= 0.9 {
            self.facing_right = self.rng.chance(0.5);
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    /// Browses: likes some things, wonders about others, buys a few.
    pub(super) fn shop_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(1.5, 3.0);
            self.next_step();
            let h = self.height(s);
            let side = self.side(s);
            let roll = self.rng.f();
            if roll < 0.35 && self.caught < MAX_BUYS {
                // into the bag it goes
                self.caught += 1;
                let from = side * 0.3;
                self.spawn(FxKind::Coin, from, -h * 0.35, (side - from) / 0.5, 8.0 * s, 0.5);
                self.spawn(FxKind::Sparkle, side, -h + 8.0 * s, 0.0, 6.0 * s, 0.8);
                self.say(Sound::Coin);
                self.squash(-0.2);
            } else if roll < 0.7 {
                self.heart(s);
            } else {
                self.spawn(FxKind::Question, 3.0 * s, 2.0 * s, 0.0, 3.0 * s, 1.1);
                self.squash(0.1);
            }
        }
        if self.state_t > self.state_len {
            if self.caught > 0 {
                self.flair();
            }
            self.done_joining();
        }
    }

    /// Where the camera stands, to the side of where the pet first faced.
    fn camera_x(&self, s: f32) -> f32 {
        self.play_dir * (self.width(s) / 2.0 + 6.0 * s)
    }

    pub(super) fn errand_anim(&self) -> &'static str {
        let fresh = self.step > 0 && self.in_step() < 0.45;
        match self.state {
            State::Mail if fresh => "happy",
            State::Mail | State::Study => "read",
            State::Count if self.step % 6 == 5 && fresh => "happy",
            State::Count => "work",
            State::Pose if self.step > 0 && self.in_step() < 0.9 => "happy",
            State::Shop if fresh => "happy",
            _ => "idle",
        }
    }

    /// A tap on the abacus, a bob while browsing.
    pub(super) fn errand_wobble(&self) -> (f32, f32, f32) {
        let s = self.scale;
        let dir = if self.facing_right { 1.0 } else { -1.0 };
        match self.state {
            State::Count if self.in_step() < 0.15 => (dir * 0.5 * s, 1.02, 0.98),
            State::Mail => ((self.t * 24.0).sin() * 0.12 * s, 1.0, 1.0),
            State::Shop => {
                let b = (self.t * 3.0).sin() * 0.02;
                (0.0, 1.0 - b * 0.5, 1.0 + b)
            }
            _ => self.craft_wobble(),
        }
    }

    /// Keeps the letter, card, camera and bag where they belong.
    pub(super) fn move_errand_props(&mut self, s: f32) {
        let side = self.side(s);
        let h = self.height(s);
        let dir = side.signum();
        let half = self.width(s) / 2.0;
        let cam = self.camera_x(s);
        let state = self.state;
        for f in &mut self.fx {
            match (state, f.kind) {
                (State::Mail, FxKind::Letter) => (f.x, f.y) = (dir * half * 0.4, -h * 0.42),
                (State::Study, FxKind::Card) => (f.x, f.y) = (dir * half * 0.4, -h * 0.4),
                (State::Count, FxKind::Abacus) | (State::Shop, FxKind::Bag) => (f.x, f.y) = (side, -h),
                (State::Pose, FxKind::Camera) => (f.x, f.y) = (cam, -h),
                _ => continue,
            }
            (f.vx, f.vy) = (0.0, 0.0);
        }
        self.move_craft_props(s);
    }

    /// Each pet celebrates in its own way.
    pub(super) fn flair(&mut self) {
        let s = self.scale;
        let h = self.height(s);
        let dir = if self.facing_right { 1.0 } else { -1.0 };
        match self.traits.voice {
            Voice::Tabby => {
                self.heart(s);
                self.heart(s);
                self.say(Sound::Coo);
            }
            Voice::Puppy => {
                self.hop(0.9);
                self.spawn(FxKind::Star, 0.0, 3.0 * s, 0.0, 10.0 * s, 1.0);
            }
            Voice::Alien => {
                for i in 0..5 {
                    let a = i as f32 * 1.256;
                    self.spawn(FxKind::Sparkle, a.cos() * 9.0 * s, a.sin() * 4.0 * s, a.cos() * 6.0 * s, 4.0 * s, 0.8);
                }
                self.say(Sound::Whirl);
            }
            Voice::Panda => {
                self.spawn(FxKind::Snack(hands::Snack::default()), dir * 4.0 * s, -h * 0.4, 0.0, 4.0 * s, 0.9);
                self.say(Sound::Munch);
            }
            Voice::Robot => {
                self.spawn(FxKind::Sparkle, -3.0 * s, 2.0 * s, -6.0 * s, 8.0 * s, 0.6);
                self.spawn(FxKind::Sparkle, 3.0 * s, 2.0 * s, 6.0 * s, 8.0 * s, 0.6);
                self.say(Sound::Ding);
            }
            Voice::Rabbit => {
                self.hop(0.8);
                self.squash(-0.3);
                self.say(Sound::Boing);
            }
            Voice::Dragon => {
                for i in 0..3 {
                    let x = (i as f32 - 1.0) * 4.0 * s;
                    self.spawn(FxKind::Puff, x, -h * 0.2, x * 0.8, 10.0 * s, 0.5);
                }
                self.say(Sound::Pop);
            }
            Voice::Fox => {
                self.facing_right = !self.facing_right;
                self.spawn(FxKind::Sparkle, 0.0, 2.0 * s, 0.0, 6.0 * s, 0.7);
                self.say(Sound::Whirl);
            }
            Voice::Jelly => {
                self.squash(0.45);
                self.say(Sound::Squish);
            }
            Voice::Turtle => {
                self.squash(0.2);
                self.spawn(FxKind::Puff, dir * 6.0 * s, -h * 0.3, dir * 5.0 * s, 3.0 * s, 0.5);
                self.say(Sound::Huff);
            }
            Voice::Axolotl => {
                for i in 0..3 {
                    let x = (i as f32 - 1.0) * 5.0 * s;
                    self.spawn(FxKind::Soap, x, 1.0 * s, 0.0, 7.0 * s, 1.4);
                }
                self.say(Sound::Pop);
            }
            Voice::Frog => {
                self.hop(1.1);
                self.spawn(FxKind::Note, dir * 5.0 * s, 3.0 * s, dir * 4.0 * s, 8.0 * s, 1.1);
            }
            Voice::Cloud => {
                for i in 0..4 {
                    let x = (i as f32 - 1.5) * 4.0 * s;
                    self.spawn(FxKind::Drop, x, 4.0 * s, 0.0, -14.0 * s, 0.6);
                }
                self.say(Sound::Drip);
            }
            Voice::Butterfly => {
                for i in 0..6 {
                    let a = i as f32 * 1.047;
                    self.spawn(FxKind::Sparkle, a.cos() * 8.0 * s, -h * 0.4 + a.sin() * 6.0 * s, a.cos() * 9.0 * s, a.sin() * 9.0 * s, 0.7);
                }
            }
            Voice::Phoenix => {
                self.hop(0.9);
                for i in 0..4 {
                    let x = (i as f32 - 1.5) * 4.0 * s;
                    self.spawn(FxKind::Star, x, 1.0 * s, x * 0.6, 12.0 * s, 0.8);
                }
            }
            Voice::Anglerfish => {
                self.spawn(FxKind::Bulb, dir * 9.0 * s, 1.0 * s, 0.0, 4.0 * s, 0.9);
                self.say(Sound::Ding);
            }
            Voice::Chameleon => {
                self.facing_right = !self.facing_right;
                self.say(Sound::Pop);
            }
            Voice::Astronaut => {
                self.hop(1.0);
                self.spawn(FxKind::Star, -5.0 * s, 2.0 * s, -3.0 * s, 5.0 * s, 1.2);
                self.spawn(FxKind::Star, 5.0 * s, 4.0 * s, 3.0 * s, 5.0 * s, 1.2);
            }
            Voice::Golem => {
                self.squash(0.2);
                for side in [-1.0, 1.0] {
                    self.spawn(FxKind::Puff, side * 7.0 * s, -h + 1.0 * s, side * 12.0 * s, 4.0 * s, 0.45);
                }
                self.say(Sound::Land);
            }
            Voice::Seal => {
                self.squash(-0.25);
                for side in [-1.0, 1.0] {
                    self.spawn(FxKind::Drop, side * 6.0 * s, -h * 0.5, side * 10.0 * s, 14.0 * s, 0.6);
                }
                self.say(Sound::Splash);
            }
            Voice::Penguin => {
                for i in 0..3 {
                    let x = (i as f32 - 1.0) * 7.0 * s;
                    self.spawn(FxKind::Sparkle, x, 5.0 * s, 0.0, -5.0 * s, 1.0);
                }
                self.say(Sound::Cheer);
            }
            Voice::Owl | Voice::Parrot => {
                self.spawn(FxKind::Note, -4.0 * s, 3.0 * s, -4.0 * s, 8.0 * s, 1.1);
                self.spawn(FxKind::Note, 4.0 * s, 4.0 * s, 4.0 * s, 7.0 * s, 1.1);
                self.say(Sound::Hum);
            }
            Voice::Wolf => {
                self.spawn(FxKind::Note, dir * 6.0 * s, 3.0 * s, dir * 4.0 * s, 8.0 * s, 1.2);
                self.say(Sound::Howl);
            }
            Voice::Hamster | Voice::Pompom => {
                self.squash(-0.35);
                self.spawn(FxKind::Puff, 0.0, -h, 0.0, 3.0 * s, 0.4);
                self.say(Sound::Roll);
            }
            Voice::Ghost => {
                self.hop(1.0);
                self.spawn(FxKind::Sparkle, 0.0, 1.0 * s, 0.0, 5.0 * s, 0.9);
                self.say(Sound::Whee);
            }
            Voice::Kitten => {
                self.spawn(FxKind::Sparkle, dir * 4.0 * s, 2.0 * s, 0.0, 6.0 * s, 0.8);
                self.say(Sound::Coo);
            }
            Voice::Toaster => {
                self.spawn(FxKind::Steam, 0.0, 1.0 * s, 0.0, 5.0 * s, 0.9);
                self.say(Sound::Pop);
            }
            Voice::Hedgehog => {
                self.spawn(FxKind::Puff, dir * 7.0 * s, -h * 0.4, dir * 4.0 * s, 2.0 * s, 0.5);
                self.squash(0.15);
                self.say(Sound::Sneeze);
            }
            Voice::Bee => {
                for i in 0..4 {
                    let x = -dir * (3.0 + i as f32 * 3.0) * s;
                    self.spawn(FxKind::Sparkle, x, -h * 0.2 + i as f32 * 2.0 * s, 0.0, 3.0 * s, 0.5 + i as f32 * 0.15);
                }
                self.say(Sound::Whirl);
            }
            // the rubber duck gets the "aha" moment, squeak and all
            Voice::Duck => {
                self.squash(0.4);
                self.spawn(FxKind::Bulb, 0.0, 3.0 * s, 0.0, 6.0 * s, 1.1);
                self.say(Sound::Idea);
            }
            // Lazlo flicks a little paint around, in no hurry at all
            Voice::Sloth => {
                for i in 0..2 {
                    let x = (i as f32 * 2.0 - 1.0) * 6.0 * s;
                    self.spawn(FxKind::Splat, x, -h * 0.3, 0.0, 0.0, 0.9);
                }
                self.spawn(FxKind::Sparkle, 0.0, 2.0 * s, 0.0, 3.0 * s, 1.2);
                self.say(Sound::Scribble);
            }
            // Praline sets down a fresh cup, steam and all
            Voice::Lamb => {
                self.spawn(FxKind::Steam, dir * 5.0 * s, 1.0 * s, 0.0, 5.0 * s, 0.9);
                self.spawn(FxKind::Heart, -dir * 4.0 * s, 2.0 * s, 0.0, 6.0 * s, 1.0);
                self.say(Sound::Sip);
            }
            // Comet does a lap of nothing and leaves a trail of dust
            Voice::Cheetah => {
                for i in 0..3 {
                    let x = -dir * (4.0 + i as f32 * 4.0) * s;
                    self.spawn(FxKind::Puff, x, -h * 0.9, -dir * 6.0 * s, 1.0 * s, 0.35 + i as f32 * 0.1);
                }
                self.hop(0.6);
                self.say(Sound::Whee);
            }
            // Squiggle blows a few bubbles from somewhere
            Voice::Octopus => {
                for i in 0..3 {
                    let x = (i as f32 - 1.0) * 4.0 * s;
                    self.spawn(FxKind::Soap, x, 2.0 * s, x * 0.3, 5.0 * s + i as f32 * s, 1.1);
                }
                self.squash(0.3);
                self.say(Sound::Pop);
            }
            // Mallow jumps in a puddle, splashing both ways, and Dot loves it
            Voice::Girl => {
                for side in [-1.0, 1.0] {
                    self.spawn(FxKind::Puff, side * 5.0 * s, -h * 0.95, side * 14.0 * s, 4.0 * s, 0.45);
                }
                self.spawn(FxKind::Heart, dir * 6.0 * s, -h * 0.4, 0.0, 6.0 * s, 1.0);
                self.hop(0.5);
                self.say(Sound::Giggle);
            }
            // Yuzu's tail puffs up and sheds a few sparks of fox fire
            Voice::Kitsune => {
                for i in 0..3 {
                    let x = -dir * (3.0 + i as f32 * 3.0) * s;
                    self.spawn(FxKind::Sparkle, x, -h * 0.3, -dir * 2.0 * s, (6.0 + i as f32 * 2.0) * s, 0.9);
                }
                self.squash(0.25);
                self.say(Sound::Hello);
            }
            // Taro pats his belly, twice, and the leaf on his head jumps
            Voice::Tanuki => {
                self.squash(-0.3);
                self.spawn(FxKind::Note, dir * 5.0 * s, 2.0 * s, dir * 3.0 * s, 7.0 * s, 1.0);
                self.say(Sound::Drum);
            }
            // Pickle tries a roar
            Voice::Dinosaur => {
                self.squash(0.35);
                self.spawn(FxKind::Alert, 0.0, 2.0 * s, 0.0, 5.0 * s, 0.8);
                self.say(Sound::Rawr);
            }
            // Fudge does a loop the loop
            Voice::Bat => {
                self.hop(1.0);
                self.spawn(FxKind::Sparkle, 0.0, 1.0 * s, 0.0, 6.0 * s, 0.9);
                self.say(Sound::Whee);
            }
            // Sunny doesn't do much, and that's the point
            Voice::Capybara => {
                self.heart(s);
                self.spawn(FxKind::Steam, dir * 4.0 * s, 1.0 * s, 0.0, 4.0 * s, 1.0);
                self.say(Sound::Coo);
            }
            Voice::Plain => {
                self.spawn(FxKind::Star, 0.0, 3.0 * s, 0.0, 10.0 * s, 1.0);
                self.say(Sound::Cheer);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::Voice;

    fn world(scene: Scene) -> World {
        World { scene, play_alone: false, peek: false, ..World::quiet() }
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

    #[test]
    fn new_apps_bring_out_their_props() {
        for (scene, state, prop) in [
            (Scene::Mail, State::Mail, FxKind::Letter),
            (Scene::Sheets, State::Count, FxKind::Abacus),
            (Scene::Learn, State::Study, FxKind::Card),
            (Scene::Photo, State::Pose, FxKind::Camera),
            (Scene::Shop, State::Shop, FxKind::Bag),
        ] {
            let mut p = Pet::new("test", Traits::default(), (20, 18), 1.0, 900.0, 11);
            let w = world(scene);
            assert!(run_until(&mut p, &w, 30.0, |p| p.state == state), "{scene:?}");
            assert!(p.fx.iter().any(|f| f.kind == prop), "{scene:?}");
            // and it puts the prop away when you leave the app
            let away = world(Scene::None);
            assert!(run_until(&mut p, &away, 3.0, |p| !p.fx.iter().any(|f| f.kind == prop)), "{scene:?}");
        }
    }

    #[test]
    fn the_camera_stays_put_while_the_pet_poses() {
        let mut p = Pet::new("test", Traits::default(), (20, 18), 1.0, 900.0, 5);
        let w = world(Scene::Photo);
        assert!(run_until(&mut p, &w, 30.0, |p| p.state == State::Pose));
        let at = p.fx.iter().find(|f| f.kind == FxKind::Camera).unwrap().x;
        for _ in 0..30 * 8 {
            p.tick(&w);
            if let Some(f) = p.fx.iter().find(|f| f.kind == FxKind::Camera) {
                if p.state == State::Pose {
                    assert_eq!(f.x, at);
                }
            }
        }
    }

    #[test]
    fn every_voice_has_a_flourish_that_fits_in_the_window() {
        let w = world(Scene::None);
        for v in Voice::ALL {
            let traits = Traits { voice: v, ..Traits::default() };
            let mut p = Pet::new("test", traits, (20, 18), 1.0, 900.0, 3);
            p.tick(&w);
            p.fx.clear();
            p.flair();
            assert!(!p.fx.is_empty() || !p.sounds.is_empty() || p.squash_amp != 0.0, "{v:?}");
            let s = w.scale;
            for f in &p.fx {
                assert!(f.x.abs() < 28.0 * s && f.y < 28.0 * s, "{v:?} {:?}", f.kind);
            }
        }
    }
}
