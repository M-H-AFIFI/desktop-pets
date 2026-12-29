//! Joining in with what you're doing (watching a video, chatting, gaming,
//! coding, drawing, writing, reading, sitting in a call) and a few quiet
//! games of their own: soap bubbles, snowflakes in winter and wishing on a
//! shooting star at night.

use super::*;

/// How long a pet waits after you switch apps before it joins in.
const JOIN_WAIT: (f32, f32) = (1.5, 5.0);
/// How long it leaves it before joining in with an app again.
const JOIN_REST: (f32, f32) = (30.0, 90.0);
/// A call can go on for ages, so the pets settle back into hushing sooner.
const HUSH_REST: (f32, f32) = (8.0, 15.0);

impl Pet {
    /// Joining in with the app you're using. Watching, chatting and gaming
    /// start a little while after you switch to the app, and stop when you
    /// leave it.
    pub(super) fn join_in(&mut self, w: &World, dt: f32) {
        self.scene_cool -= dt;
        self.react_t -= dt;
        if w.scene != self.scene {
            self.scene = w.scene;
            self.loved = false;
            self.scene_wait = self.rng.range(JOIN_WAIT.0, JOIN_WAIT.1);
            if self.joining() {
                // you moved on, so the pet does too
                self.squash(-0.2);
                self.set(State::Idle, 1.2);
            }
        }
        if matches!(self.scene, Scene::Video | Scene::Anime | Scene::Meeting) && self.state == State::Dance && self.y <= 0.0 {
            // the music belongs to the video, or it's people talking: sit
            // down instead
            self.set(State::Idle, 0.5);
        }
        self.scene_wait -= dt;
        if matches!(self.scene, Scene::None | Scene::Music)
            || self.scene_wait > 0.0
            || self.scene_cool > 0.0
            || !self.free()
            || self.y > 0.0
            || self.break_t > 0.0
            || self.treat_t > 0.0
        {
            return;
        }
        if !self.loved && self.traits.love.is_some_and(|(cue, _)| cue == own::Cue::App(self.scene)) {
            // its favourite! That comes first, then it joins in like anyone
            self.loved = true;
            self.start_love();
            self.scene_wait = self.state_len + 1.0;
            return;
        }
        let s = w.scale;
        self.react_t = self.rng.range(2.0, 4.0);
        match self.scene {
            Scene::Video | Scene::Anime => {
                let len = self.rng.range(25.0, 60.0);
                self.set(State::Watch, len);
                self.face_screen(w);
                let side = self.side(s);
                let h = self.height(s);
                let snack = if self.scene == Scene::Anime { FxKind::Noodles } else { FxKind::Popcorn };
                self.spawn(snack, side, -h, 0.0, 0.0, len + 2.0);
            }
            Scene::Chat => {
                let len = self.rng.range(8.0, 16.0);
                self.set(State::Chat, len);
                self.say(Sound::Hello);
                self.react_t = 0.3;
            }
            Scene::Game => {
                let len = self.rng.range(10.0, 20.0);
                self.set(State::Game, len);
                self.spawn(FxKind::Pad, 0.0, 0.0, 0.0, 0.0, len + 2.0);
                self.spawn(FxKind::Alert, 0.0, 2.0 * s, 0.0, 0.0, 1.0);
            }
            Scene::Code => {
                let len = self.rng.range(12.0, 25.0);
                self.set(State::Code, len);
                let side = self.side(s);
                let h = self.height(s);
                self.spawn(FxKind::Cup, side, -h + 7.0 * s, 0.0, 0.0, len + 1.0);
            }
            Scene::Draw => {
                let len = self.rng.range(14.0, 24.0);
                self.set(State::Paint, len);
                let side = self.side(s);
                let h = self.height(s);
                self.spawn(FxKind::Easel, side, -h, 0.0, 0.0, len + 0.5);
                self.react_t = 0.8;
            }
            Scene::Write => {
                let len = self.rng.range(12.0, 22.0);
                self.set(State::Write, len);
                self.spawn(FxKind::Notepad, 0.0, 0.0, 0.0, 0.0, len + 0.3);
                self.move_props(s);
                self.say(Sound::Page);
            }
            Scene::Read => {
                // a book of its own while you read yours
                self.start_read(s);
                let len = self.rng.range(14.0, 24.0);
                self.state_len = len;
                for f in self.fx.iter_mut().filter(|f| f.kind == FxKind::Book) {
                    f.life = len + 0.3;
                }
                // reading is one of the things it does anyway, so it needs
                // telling not to pick the book straight back up
                self.scene_cool = len + self.rng.range(JOIN_REST.0, JOIN_REST.1);
            }
            Scene::Meeting => {
                let len = self.rng.range(20.0, 40.0);
                self.set(State::Hush, len);
                self.spawn(FxKind::Mute, 0.0, 0.0, 0.0, 0.0, len + 0.3);
                self.move_props(s);
                self.react_t = self.rng.range(3.0, 6.0);
            }
            Scene::Mail | Scene::Sheets | Scene::Learn | Scene::Photo | Scene::Shop => {
                self.start_errand(self.scene, s);
            }
            Scene::Studio
            | Scene::Film
            | Scene::Plan
            | Scene::Travel
            | Scene::Cook
            | Scene::News
            | Scene::Build
            | Scene::Listen
            | Scene::Weather
            | Scene::Sports
            | Scene::Social
            | Scene::Files
            | Scene::System => {
                self.start_craft(self.scene, s);
            }
            Scene::None | Scene::Music => {}
        }
    }

    /// Watching, chatting, gaming, coding, painting, writing or keeping quiet
    /// along with you.
    pub(super) fn joining(&self) -> bool {
        matches!(
            self.state,
            State::Watch
                | State::Chat
                | State::Game
                | State::Code
                | State::Paint
                | State::Write
                | State::Hush
                | State::Mail
                | State::Count
                | State::Study
                | State::Pose
                | State::Shop
                | State::Drum
                | State::Direct
                | State::Plan
                | State::Trip
                | State::Cook
                | State::News
                | State::Build
                | State::Listen
                | State::Weather
                | State::Sports
                | State::Scroll
                | State::Tidy
                | State::Tinker
        )
    }

    /// Done joining in: rest a while before the next time.
    pub(super) fn done_joining(&mut self) {
        self.scene_cool = self.rng.range(JOIN_REST.0, JOIN_REST.1);
        if self.rng.chance(0.4) {
            self.flair();
        }
        self.squash(-0.25);
        self.set(State::Happy, 1.2);
    }

    /// Turn toward the middle of the screen, where the video is.
    fn face_screen(&mut self, w: &World) {
        let middle = (w.left + w.right) / 2.0;
        self.facing_right = middle > self.x;
    }

    /// Just in front of the pet, on the side it's facing.
    pub(super) fn side(&self, s: f32) -> f32 {
        let dir = if self.facing_right { 1.0 } else { -1.0 };
        dir * (self.width(s) / 2.0 + 3.0 * s)
    }

    pub(super) fn watch_step(&mut self, w: &World, _dt: f32) {
        let s = w.scale;
        self.face_screen(w);
        if self.step == 1 && self.in_step() > 1.1 {
            // done laughing
            self.step = 0;
        }
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(3.0, 7.0);
            let h = self.height(s);
            let side = self.side(s);
            match (self.rng.f() * 5.0) as u8 {
                0 | 1 if self.scene == Scene::Anime => {
                    // slurp
                    self.spawn(FxKind::Steam, side, -h * 0.5, 0.0, 8.0 * s, 0.9);
                    self.squash(-0.12);
                }
                0 | 1 => {
                    // a handful of popcorn
                    let back = -side.signum() * 6.0 * s;
                    self.spawn(FxKind::Kernel, side * 0.8, -h * 0.4, back, 14.0 * s, 0.6);
                    self.squash(-0.12);
                }
                2 => {
                    // something funny happened
                    self.next_step();
                    self.step = 1;
                    self.squash(-0.2);
                }
                3 => {
                    // something surprising happened
                    self.spawn(FxKind::Alert, 0.0, 2.0 * s, 0.0, 0.0, 1.0);
                    self.squash(0.35);
                }
                _ => self.heart(s),
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    pub(super) fn chat_step(&mut self, w: &World, _dt: f32) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(1.2, 2.4);
            // turn to the other side of the conversation
            self.facing_right = !self.facing_right;
            let x = if self.facing_right { 5.0 } else { -5.0 } * s;
            self.spawn(FxKind::Bubble, x, 3.0 * s, 0.0, 2.0 * s, 1.1);
            self.next_step();
            self.squash(-0.15);
            if self.rng.chance(0.2) {
                self.heart(s);
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    pub(super) fn game_step(&mut self, w: &World, _dt: f32) {
        let s = w.scale;
        if self.step == 1 && self.in_step() > 0.8 {
            self.step = 0;
        }
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(3.0, 5.0);
            self.next_step();
            self.step = 1;
            if self.rng.chance(0.6) {
                // won the round
                self.spawn(FxKind::Star, 0.0, 3.0 * s, 0.0, 12.0 * s, 1.0);
                self.say(Sound::Cheer);
                self.hop(0.5);
            } else {
                // oops
                let h = self.height(s);
                self.spawn(FxKind::Puff, 0.0, -h * 0.3, 0.0, 6.0 * s, 0.6);
                self.spawn(FxKind::Dizzy, 0.0, 2.0 * s, 0.0, 0.0, 0.8);
                self.squash(0.3);
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    pub(super) fn code_step(&mut self, w: &World, _dt: f32) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(4.0, 8.0);
            if self.rng.chance(0.5) {
                let x = self.rng.range(-5.0, 5.0) * s;
                self.spawn(FxKind::Sparkle, x, 2.0 * s, 0.0, 8.0 * s, 0.9);
            } else {
                self.spawn(FxKind::Question, 3.0 * s, 2.0 * s, 0.0, 3.0 * s, 1.2);
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    /// Dabbing paint on a little easel while you draw.
    pub(super) fn paint_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(0.6, 1.3);
            self.next_step();
            if self.step % 4 == 3 {
                // step back and look at it
                self.react_t = 1.4;
                if self.rng.chance(0.5) {
                    self.spawn(FxKind::Sparkle, self.side(s), 4.0 * s, 0.0, 6.0 * s, 0.8);
                }
            } else {
                let h = self.height(s);
                let x = self.side(s) + self.rng.range(-2.5, 2.5) * s;
                let y = -h + self.rng.range(4.0, 9.0) * s;
                self.spawn(FxKind::Splat, x, y, 0.0, 0.0, 0.5);
                if self.rng.chance(0.35) {
                    self.say(Sound::Scribble);
                }
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    /// Scribbling notes of its own while you write.
    pub(super) fn write_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(1.0, 2.2);
            self.next_step();
            if self.rng.chance(0.2) {
                // a good idea
                self.spawn(FxKind::Sparkle, 3.0 * s, 3.0 * s, 0.0, 6.0 * s, 0.8);
                self.squash(-0.15);
            } else if self.rng.chance(0.5) {
                self.say(Sound::Scribble);
            }
        }
        if self.state_t > self.state_len {
            self.done_joining();
        }
    }

    /// Sitting very still with a muted speaker over its head while you're
    /// in a call.
    pub(super) fn hush_step(&mut self, _w: &World) {
        if self.react_t <= 0.0 {
            // a little nod now and then, like it's listening too
            self.react_t = self.rng.range(4.0, 8.0);
            self.squash(0.08);
        }
        if self.state_t > self.state_len {
            self.scene_cool = self.rng.range(HUSH_REST.0, HUSH_REST.1);
            let len = self.rng.range(1.0, 2.0);
            self.set(State::Idle, len);
        }
    }

    // ---- games of their own -----------------------------------------------------

    pub(super) fn start_bubbles(&mut self) {
        self.set(State::Bubbles, 10.0);
        self.caught = 0;
        self.react_t = 0.2;
    }

    /// Soap bubbles: blow a few, then hop up to pop them. Wave the cursor
    /// over one to pop it too.
    pub(super) fn bubbles_step(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        let h = self.height(s);
        // bubbles wobble as they float up
        for f in self.fx.iter_mut().filter(|f| f.kind == FxKind::Soap) {
            f.vx = (f.age * 2.7 + f.life * 13.0).sin() * 5.0 * s;
        }
        if self.step == 0 {
            if self.react_t <= 0.0 && self.in_step() < 2.6 {
                self.react_t = 0.45;
                let dir = if self.facing_right { 1.0 } else { -1.0 };
                let life = self.rng.range(4.0, 6.0);
                self.spawn(FxKind::Soap, dir * 5.0 * s, -h * 0.35, dir * 8.0 * s, 7.0 * s, life);
                self.squash(-0.1);
            }
            if self.in_step() > 3.0 {
                self.next_step();
            }
        } else if self.y <= 0.0 && self.rng.chance(dt * 2.0) {
            // jump at a bubble overhead
            let half = self.width(s) / 2.0;
            let low = self.fx.iter().find(|f| f.kind == FxKind::Soap && f.x.abs() < half + 6.0 * s && f.y < 18.0 * s).map(|f| f.x);
            if let Some(x) = low {
                self.facing_right = x > 0.0;
                self.hop(0.8);
            }
        }
        // a bubble that touches the pet's head while it jumps pops
        if self.y > 2.0 * s {
            let half = self.width(s) / 2.0;
            if let Some(i) =
                self.fx.iter().position(|f| f.kind == FxKind::Soap && f.x.abs() < half * 0.8 && f.y < 2.0 * s && f.y > -h * 0.3)
            {
                self.pop(i);
            }
        }
        // and so does one the cursor touches
        let top = self.y + h;
        let near = 5.0 * s;
        if let Some(i) = self.fx.iter().position(|f| {
            f.kind == FxKind::Soap && (self.x + f.x - w.cursor.0).abs() < near && (top + f.y - w.cursor.1).abs() < near && f.age > 0.3
        }) {
            self.pop(i);
        }
        let left = self.fx.iter().any(|f| f.kind == FxKind::Soap);
        if self.step > 0 && (!left || self.state_t > self.state_len) && self.y <= 0.0 {
            if self.caught > 0 {
                self.heart(s);
            }
            self.squash(-0.25);
            self.set(State::Happy, 1.2);
        }
    }

    fn pop(&mut self, i: usize) {
        let f = self.fx.remove(i);
        self.spawn(FxKind::Puff, f.x, f.y, 0.0, 0.0, 0.3);
        self.say(Sound::Pop);
        self.caught += 1;
    }

    /// Clicked while blowing bubbles: pop the lowest one.
    pub(super) fn pop_nearest_bubble(&mut self) {
        let low = self.fx.iter().enumerate().filter(|(_, f)| f.kind == FxKind::Soap).min_by(|a, b| a.1.y.total_cmp(&b.1.y)).map(|(i, _)| i);
        match low {
            Some(i) => self.pop(i),
            None => self.heart(self.scale),
        }
    }

    pub(super) fn start_snow(&mut self) {
        self.set(State::Snow, 11.0);
        self.caught = 0;
        self.react_t = 0.0;
        self.play_dir = 0.0;
    }

    /// Snowflakes drift down and the pet shuffles under them to catch one on
    /// its tongue.
    pub(super) fn snow_step(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        let h = self.height(s);
        let half = self.width(s) / 2.0;
        if self.react_t <= 0.0 && self.state_t < self.state_len - 2.5 {
            self.react_t = self.rng.range(0.5, 0.9);
            let x = self.rng.range(-20.0, 20.0) * s;
            let fall = self.rng.range(8.0, 12.0) * s;
            self.spawn(FxKind::Flake, x, 24.0 * s, 0.0, -fall, 6.0);
        }
        // flakes flutter as they fall
        for f in self.fx.iter_mut().filter(|f| f.kind == FxKind::Flake) {
            f.vx = (f.age * 2.1 + f.life * 7.0 + f.y * 0.01).sin() * 4.0 * s;
            if f.y < -h {
                // melted on the ground
                f.life = f.life.min(f.age + 0.2);
                f.vy = 0.0;
            }
        }
        // shuffle under the lowest flake that's still falling
        let target = self.fx.iter().filter(|f| f.kind == FxKind::Flake && f.y > -h * 0.3).min_by(|a, b| a.y.total_cmp(&b.y)).map(|f| f.x);
        let (lo, hi) = self.bounds(w);
        let before = self.x;
        if let Some(tx) = target {
            if tx.abs() > 1.5 * s {
                let speed = (self.traits.speed * s * 0.6).min(tx.abs() / dt.max(0.001));
                self.x = (self.x + tx.signum() * speed * dt).clamp(lo, hi);
                self.facing_right = tx > 0.0;
            }
        }
        // remembered so the pose can show walking
        self.play_dir = self.x - before;
        // catch one on the tongue
        if let Some(i) = self.fx.iter().position(|f| f.kind == FxKind::Flake && f.x.abs() < half * 0.6 && f.y < -h * 0.25 && f.y > -h * 0.7)
        {
            self.fx.remove(i);
            self.caught += 1;
            self.next_step();
            self.squash(-0.2);
            self.spawn(FxKind::Sparkle, 0.0, 1.0 * s, 0.0, 6.0 * s, 0.6);
        }
        if self.state_t > self.state_len {
            for _ in 0..self.caught.min(3) {
                self.heart(s);
            }
            self.squash(-0.25);
            self.set(State::Happy, 1.4);
        }
    }

    pub(super) fn start_stars(&mut self) {
        self.set(State::Stars, 9.0);
        self.react_t = 0.0;
    }

    /// Gazing up at the night sky. A shooting star goes by and the pet makes
    /// a wish.
    pub(super) fn stars_step(&mut self, w: &World, _dt: f32) {
        let s = w.scale;
        match self.step {
            0 => {
                if self.react_t <= 0.0 {
                    self.react_t = self.rng.range(0.4, 0.8);
                    let x = self.rng.range(-20.0, 20.0) * s;
                    let y = self.rng.range(4.0, 20.0) * s;
                    self.spawn(FxKind::Sparkle, x, y, 0.0, 0.0, 1.1);
                }
                if self.in_step() > 3.5 {
                    self.next_step();
                    let dir = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                    self.spawn(FxKind::Shoot, -dir * 22.0 * s, 24.0 * s, dir * 42.0 * s, -12.0 * s, 1.1);
                    self.facing_right = dir < 0.0;
                }
            }
            1 => {
                if self.in_step() > 0.6 {
                    self.next_step();
                    self.spawn(FxKind::Alert, 0.0, 2.0 * s, 0.0, 0.0, 0.9);
                    self.squash(0.3);
                    self.say(Sound::Wake);
                }
            }
            2 => {
                // eyes shut, making a wish
                if self.in_step() > 2.2 {
                    self.next_step();
                    self.heart(s);
                    self.heart(s);
                    self.spawn(FxKind::Star, 0.0, 4.0 * s, 0.0, 10.0 * s, 1.2);
                    self.say(Sound::Cheer);
                    self.happiness = (self.happiness + 5.0).min(100.0);
                }
            }
            _ => {
                self.squash(-0.25);
                self.set(State::Happy, 1.2);
            }
        }
    }

    // ---- drawing ----------------------------------------------------------------

    /// Which animation to show while joining in or playing these games.
    pub(super) fn join_anim(&self) -> &'static str {
        match self.state {
            State::Watch if self.step == 1 => "happy",
            State::Watch => "idle",
            State::Chat if self.in_step() < 0.35 => "happy",
            State::Chat => "idle",
            State::Game if self.step == 1 => "happy",
            State::Game | State::Code => "work",
            State::Bubbles if self.y > 0.0 => "happy",
            State::Bubbles => "idle",
            State::Snow if self.step > 0 && self.in_step() < 0.35 => "happy",
            State::Snow if self.play_dir.abs() > 0.01 => "walk",
            State::Snow => "idle",
            State::Stars if self.step == 2 => "blink",
            State::Stars if self.step == 3 => "happy",
            State::Stars => "idle",
            State::Paint if self.step % 4 == 3 && self.in_step() < 0.7 => "happy",
            State::Paint => "idle",
            State::Write => "read",
            State::Hush => "idle",
            _ => "idle",
        }
    }

    /// Small extra movement on top of the pose: a sideways shift and a
    /// stretch, for laughing, button mashing and chatting.
    pub(super) fn join_wobble(&self) -> (f32, f32, f32) {
        let s = self.scale;
        match self.state {
            State::Watch if self.step == 1 => {
                let g = (self.t * 30.0).sin() * 0.06;
                (0.0, 1.0 + g, 1.0 - g * 0.5)
            }
            State::Game if self.step == 0 => ((self.t * 38.0).sin() * 0.35 * s, 1.0, 1.0),
            State::Chat => {
                let b = (self.t * 9.0).sin() * 0.025;
                (0.0, 1.0 - b * 0.5, 1.0 + b)
            }
            State::Stars if self.step < 2 => (0.0, 0.97, 1.04),
            State::Paint if self.step % 4 != 3 && self.in_step() < 0.18 => {
                // a quick dab toward the easel
                let dir = if self.facing_right { 1.0 } else { -1.0 };
                (dir * 0.6 * s, 1.03, 0.98)
            }
            State::Write => ((self.t * 26.0).sin() * 0.15 * s, 1.0, 1.0),
            _ => self.errand_wobble(),
        }
    }

    /// Keeps the popcorn and the game pad with the pet.
    pub(super) fn move_props(&mut self, s: f32) {
        let side = self.side(s);
        let h = self.height(s);
        let dir = side.signum();
        let half = self.width(s) / 2.0;
        let mash = if self.state == State::Game && self.step == 0 { (self.t * 38.0).sin() * 0.4 * s } else { 0.0 };
        let bob = (self.t * 2.2).sin() * 0.7 * s;
        for f in &mut self.fx {
            match (self.state, f.kind) {
                (State::Watch, FxKind::Popcorn) => (f.x, f.y) = (side, -h),
                (State::Game, FxKind::Pad) => (f.x, f.y) = (dir * half * 0.35 + mash, -h * 0.45),
                (State::Read, FxKind::Book) => (f.x, f.y) = (dir * half * 0.4, -h * 0.4),
                (State::Write, FxKind::Notepad) => (f.x, f.y) = (dir * half * 0.4, -h * 0.42),
                (State::Paint, FxKind::Easel) => (f.x, f.y) = (side, -h),
                (State::Hush, FxKind::Mute) => (f.x, f.y) = (0.0, 2.5 * s + bob.round()),
                _ => continue,
            }
            (f.vx, f.vy) = (0.0, 0.0);
        }
        self.move_errand_props(s);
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

    /// Runs until `done` says so, or gives up after `secs`.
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
    fn watches_a_video_with_popcorn_and_stops_when_you_leave() {
        let mut p = pet();
        let w = world(Scene::Video);
        assert!(run_until(&mut p, &w, 30.0, |p| p.state == State::Watch));
        assert!(p.fx.iter().any(|f| f.kind == FxKind::Popcorn));
        // the popcorn stays with the pet the whole time
        for _ in 0..30 * 5 {
            p.tick(&w);
            if p.state == State::Watch {
                assert!(p.fx.iter().any(|f| f.kind == FxKind::Popcorn));
            }
        }
        let away = world(Scene::None);
        p.tick(&away);
        assert!(!p.joining());
        assert!(run_until(&mut p, &away, 2.0, |p| !p.fx.iter().any(|f| f.kind == FxKind::Popcorn)));
    }

    #[test]
    fn each_app_gets_its_own_activity() {
        for (scene, state) in [
            (Scene::Chat, State::Chat),
            (Scene::Game, State::Game),
            (Scene::Code, State::Code),
            (Scene::Draw, State::Paint),
            (Scene::Write, State::Write),
            (Scene::Meeting, State::Hush),
            (Scene::Mail, State::Mail),
            (Scene::Sheets, State::Count),
            (Scene::Learn, State::Study),
            (Scene::Photo, State::Pose),
            (Scene::Shop, State::Shop),
            (Scene::Studio, State::Drum),
            (Scene::Film, State::Direct),
            (Scene::Plan, State::Plan),
            (Scene::Travel, State::Trip),
            (Scene::Cook, State::Cook),
            (Scene::News, State::News),
            (Scene::Anime, State::Watch),
            (Scene::Social, State::Scroll),
            (Scene::Files, State::Tidy),
            (Scene::System, State::Tinker),
        ] {
            let mut p = pet();
            let w = world(scene);
            assert!(run_until(&mut p, &w, 30.0, |p| p.state == state), "{scene:?}");
            // and it finishes, then rests before joining in again
            assert!(run_until(&mut p, &w, 40.0, |p| !p.joining()), "{scene:?}");
            assert!(p.scene_cool > 0.0);
        }
    }

    #[test]
    fn no_app_means_nothing_to_join() {
        let mut p = pet();
        let w = world(Scene::None);
        assert!(!run_until(&mut p, &w, 120.0, |p| p.joining()));
    }

    #[test]
    fn music_apps_start_the_dancing_sooner_and_videos_get_watched() {
        let loud = |scene| World { music: Beat { level: 0.3, ..Beat::default() }, ..world(scene) };
        let mut p = pet();
        assert!(run_until(&mut p, &loud(Scene::Music), 0.7, |p| p.state == State::Dance));
        let mut p = pet();
        assert!(!run_until(&mut p, &loud(Scene::Video), 20.0, |p| p.state == State::Dance));
    }

    #[test]
    fn bubbles_get_blown_and_popped() {
        let mut p = pet();
        let w = world(Scene::None);
        p.start_bubbles();
        assert!(run_until(&mut p, &w, 2.0, |p| p.fx.iter().any(|f| f.kind == FxKind::Soap)));
        // wave the cursor at a bubble
        let f = p.fx.iter().find(|f| f.kind == FxKind::Soap).cloned().unwrap();
        let top = p.y + p.height(w.scale);
        let mut at = World { cursor: (p.x + f.x, top + f.y), ..world(Scene::None) };
        at.cursor.1 += f.vy * at.dt;
        for _ in 0..20 {
            p.tick(&at);
        }
        assert!(p.caught > 0);
        assert!(run_until(&mut p, &w, 20.0, |p| p.state != State::Bubbles));
    }

    #[test]
    fn snowflakes_stay_put_while_the_pet_walks_under_them() {
        let mut p = pet();
        let w = World { season: Season::Winter, ..world(Scene::None) };
        p.start_snow();
        assert!(run_until(&mut p, &w, 2.0, |p| p.fx.iter().any(|f| f.kind == FxKind::Flake)));
        // where the first flake is on the screen, sideways
        let screen_x = |p: &Pet| p.fx.iter().find(|f| f.kind == FxKind::Flake).map(|f| p.x + f.x - f.vx * 0.0);
        let before = screen_x(&p).unwrap();
        p.tick(&w);
        if let Some(after) = screen_x(&p) {
            // only its own little flutter moves it
            assert!((after - before).abs() < 4.0 * w.scale * w.dt * 2.0 + 0.01, "{before} {after}");
        }
        assert!(run_until(&mut p, &w, 20.0, |p| p.state != State::Snow));
    }

    #[test]
    fn wishes_on_a_shooting_star() {
        let mut p = pet();
        let w = World { night: true, ..world(Scene::None) };
        p.start_stars();
        assert!(run_until(&mut p, &w, 6.0, |p| p.fx.iter().any(|f| f.kind == FxKind::Shoot)));
        assert!(run_until(&mut p, &w, 10.0, |p| p.state == State::Happy));
    }

    #[test]
    fn reads_along_with_you() {
        let mut p = pet();
        let w = world(Scene::Read);
        assert!(run_until(&mut p, &w, 30.0, |p| p.state == State::Read));
        assert!(p.fx.iter().any(|f| f.kind == FxKind::Book));
        assert!(run_until(&mut p, &w, 30.0, |p| p.state != State::Read));
        // it doesn't pick the book straight back up
        assert!(p.scene_cool > 0.0);
    }

    #[test]
    fn keeps_quiet_in_a_meeting() {
        let mut p = pet();
        let w = world(Scene::Meeting);
        assert!(run_until(&mut p, &w, 30.0, |p| p.state == State::Hush));
        assert!(p.fx.iter().any(|f| f.kind == FxKind::Mute));
        p.sounds.clear();
        p.click(w.scale);
        for _ in 0..30 * 5 {
            p.tick(&w);
            assert!(p.sounds.is_empty(), "made a sound during the call");
        }
        let away = world(Scene::None);
        assert!(run_until(&mut p, &away, 3.0, |p| !p.fx.iter().any(|f| f.kind == FxKind::Mute)));
    }

    #[test]
    fn every_effect_is_drawn() {
        let fx = crate::sprite::parse("fx", crate::sprite::EFFECTS).unwrap();
        for kind in [
            FxKind::Popcorn,
            FxKind::Kernel,
            FxKind::Pad,
            FxKind::Soap,
            FxKind::Flake,
            FxKind::Shoot,
            FxKind::Bell,
            FxKind::Moon,
            FxKind::Plane,
            FxKind::Can,
            FxKind::Drop,
            FxKind::Sprout,
            FxKind::Bud,
            FxKind::Flower,
            FxKind::Easel,
            FxKind::Splat,
            FxKind::Notepad,
            FxKind::Mute,
            FxKind::Letter,
            FxKind::Sent,
            FxKind::Abacus,
            FxKind::Card,
            FxKind::Bulb,
            FxKind::Camera,
            FxKind::Flash,
            FxKind::Bag,
            FxKind::Coin,
            FxKind::Block,
            FxKind::BlockB,
            FxKind::Rope,
            FxKind::Rod,
            FxKind::RodBite,
            FxKind::Fish,
            FxKind::Drum,
            FxKind::Clapper,
            FxKind::ClapperShut,
            FxKind::List,
            FxKind::Tick,
            FxKind::Map,
            FxKind::Pin,
            FxKind::Pot,
            FxKind::Paper,
            FxKind::Kite,
            FxKind::Yoyo,
            FxKind::Gum,
        ] {
            assert!(fx.has(kind.anim()), "{}", kind.anim());
        }
    }
}
