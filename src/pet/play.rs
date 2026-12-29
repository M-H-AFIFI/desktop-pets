//! Games and little shows: tricks, tickles, peeking out of the taskbar,
//! a ball, butterflies, zoomies and tag.

use super::*;

impl Pet {
    // ---- things the app asks for --------------------------------------------

    /// Free to start a game or come over when asked.
    pub fn can_play(&self) -> bool {
        self.free() || self.state == State::Happy
    }

    /// Run over to `x` because you called them from the tray.
    pub fn come(&mut self, x: f32) {
        if !(self.can_play() || self.state == State::Sleep) {
            return;
        }
        self.wake_up();
        self.target_x = x + self.rng.range(-20.0, 20.0) * self.scale;
        self.set(State::Walk, 20.0);
        self.pending = Arrive::Come;
    }

    /// Walk over to the clock at `x` and ring the hour.
    pub fn chime(&mut self, x: f32) {
        if !self.can_play() {
            return;
        }
        self.target_x = x;
        self.set(State::Walk, 30.0);
        self.pending = Arrive::Chime;
    }

    /// An app on the taskbar wants attention.
    pub fn notice(&mut self) {
        if !(self.can_play() || self.state == State::Sleep) {
            return;
        }
        let s = self.scale;
        self.wake_up();
        self.spawn(FxKind::Alert, 0.0, 2.0 * s, 0.0, 0.0, 1.2);
        self.say(Sound::Wake);
        self.hop(0.7);
        self.look_around(false);
    }

    /// Start a game straight away, as soon as the pet is free.
    pub fn play_now(&mut self) {
        self.play_soon = true;
    }

    /// Start a game of tag: `it` chases, the other runs.
    pub fn tag(&mut self, it: bool, other_x: f32) -> bool {
        if !self.can_play() {
            return false;
        }
        self.chasing = it;
        self.buddy_x = other_x;
        self.squash(-0.3);
        self.say(Sound::Giggle);
        self.set(State::Chase, 16.0);
        true
    }

    /// Where the other pet in the game is now.
    pub fn buddy_at(&mut self, x: f32) {
        self.buddy_x = x;
    }

    /// `Some(true)` while chasing, `Some(false)` while running away.
    pub fn in_tag(&self) -> Option<bool> {
        (self.state == State::Chase).then_some(self.chasing)
    }

    /// Tagged, or tagged the other one: switch sides.
    pub fn swap_tag(&mut self) {
        let s = self.scale;
        self.chasing = !self.chasing;
        self.squash(-0.3);
        self.hop(0.6);
        if self.chasing {
            self.spawn(FxKind::Alert, 0.0, 2.0 * s, 0.0, 0.0, 0.8);
        } else {
            self.say(Sound::Giggle);
        }
    }

    /// The game of tag is over.
    pub fn end_tag(&mut self) {
        if self.state != State::Chase {
            return;
        }
        let s = self.scale;
        self.heart(s);
        self.heart(s);
        self.happiness = (self.happiness + 6.0).min(100.0);
        self.squash(-0.3);
        self.set(State::Happy, 1.4);
    }

    // ---- small helpers ----------------------------------------------------------

    pub(super) fn bounds(&self, w: &World) -> (f32, f32) {
        let half = self.width(w.scale) / 2.0;
        (w.left + half, (w.right - half).max(w.left + half))
    }

    pub(super) fn wake_up(&mut self) {
        if self.state == State::Sleep {
            self.fx.retain(|f| f.kind != FxKind::Z);
            self.squash(-0.2);
        }
    }

    /// A little jump; `size` is a share of a full hop.
    pub(super) fn hop(&mut self, size: f32) {
        if self.y <= 0.0 {
            self.hop_phase = 0.0;
            self.vy = HOP * self.scale * size * if self.traits.floaty { 0.75 } else { 1.0 };
            self.y = 0.01;
            self.squash(-0.25);
        }
    }

    pub(super) fn next_step(&mut self) {
        self.step += 1;
        self.step_t = self.state_t;
    }

    /// Time since the current step started.
    pub(super) fn in_step(&self) -> f32 {
        self.state_t - self.step_t
    }

    pub(super) fn look_around(&mut self, wonder: bool) {
        let s = self.scale;
        if wonder {
            self.spawn(FxKind::Question, 3.0 * s, 2.0 * s, 0.0, 3.0 * s, 1.6);
        }
        self.set(State::Look, 2.4);
    }

    /// The ball drops and the butterfly flies off when the game ends.
    pub(super) fn let_go_of_toys(&mut self) {
        let s = self.scale;
        let dir = if self.play_dir < 0.0 { -1.0 } else { 1.0 };
        let kicked = self.state == State::Kick;
        for f in &mut self.fx {
            match f.kind {
                // a ball on the ground just stops where it is
                FxKind::Ball if kicked => {
                    (f.vx, f.vy) = (0.0, 0.0);
                    f.life = f.life.min(f.age + 0.4);
                }
                FxKind::Ball => {
                    f.vx = 0.0;
                    f.vy = -40.0 * s;
                    f.life = f.life.min(f.age + 0.5);
                }
                FxKind::Butterfly => {
                    f.vx = dir * 30.0 * s;
                    f.vy = 24.0 * s;
                    f.life = f.life.min(f.age + 1.4);
                }
                FxKind::Popcorn | FxKind::Pad | FxKind::Flake => f.life = f.life.min(f.age + 0.5),
                FxKind::Book
                | FxKind::Notepad
                | FxKind::Can
                | FxKind::Cup
                | FxKind::Mute
                | FxKind::Letter
                | FxKind::Card
                | FxKind::Rope
                | FxKind::Rod
                | FxKind::RodBite => f.life = f.life.min(f.age + 0.3),
                FxKind::Abacus | FxKind::Camera | FxKind::Bag => f.life = f.life.min(f.age + 0.5),
                FxKind::Block | FxKind::BlockB => f.life = f.life.min(f.age + 0.6),
                FxKind::Easel | FxKind::Sprout | FxKind::Bud => f.life = f.life.min(f.age + 0.5),
                // a finished flower stays a moment longer to be admired
                FxKind::Flower => f.life = f.life.min(f.age + 1.5),
                FxKind::Plane => {
                    f.vy = -10.0 * s;
                    f.life = f.life.min(f.age + 0.6);
                }
                FxKind::Soap => f.life = f.life.min(f.age + 1.5),
                FxKind::List | FxKind::Map | FxKind::Paper | FxKind::Clapper | FxKind::ClapperShut => f.life = f.life.min(f.age + 0.3),
                FxKind::Drum | FxKind::Pot | FxKind::Yoyo | FxKind::Gum => f.life = f.life.min(f.age + 0.4),
                // the kite drifts off as the line goes slack
                FxKind::Kite => {
                    f.vy = -8.0 * s;
                    f.life = f.life.min(f.age + 0.6);
                }
                _ => {}
            }
        }
    }

    /// Keeps the ball and the butterfly where the game wants them.
    pub(super) fn move_toys(&mut self, s: f32) {
        match self.state {
            State::Juggle => {
                let (bx, by) = self.ball;
                for f in self.fx.iter_mut().filter(|f| f.kind == FxKind::Ball) {
                    (f.x, f.y, f.vx, f.vy) = (bx, by, 0.0, 0.0);
                }
            }
            State::Butterfly => {
                let half = self.width(s) / 2.0;
                let ahead = self.play_dir.signum() * (half + 7.0 * s);
                let (t, phase) = (self.t, self.play_dir.abs());
                for f in self.fx.iter_mut().filter(|f| f.kind == FxKind::Butterfly) {
                    f.x = ahead + (t * 2.3 + phase).sin() * 3.0 * s;
                    f.y = (6.0 + (t * 3.1).sin() * 4.0) * s;
                    (f.vx, f.vy) = (0.0, 0.0);
                }
            }
            State::Kick | State::Plane | State::Rope | State::Blocks | State::Tea | State::Fish => self.move_hobby_toys(s),
            _ => self.move_props(s),
        }
    }

    // ---- clicks -----------------------------------------------------------------

    pub(super) fn giggle(&mut self, s: f32) {
        self.clicks = [-10.0; 4];
        self.heart(s);
        self.heart(s);
        self.say(Sound::Giggle);
        self.happiness = (self.happiness + 5.0).min(100.0);
        self.squash(-0.3);
        self.set(State::Giggle, 1.6);
    }

    pub(super) fn giggle_step(&mut self, w: &World) {
        if self.in_step() > 0.45 {
            self.next_step();
            self.heart(w.scale);
        }
        if self.state_t >= self.state_len {
            self.set(State::Happy, 0.6);
        }
    }

    pub(super) fn do_trick(&mut self, s: f32) {
        // half the time you get the one only this pet can do
        if self.traits.own.is_some() && self.rng.chance(0.5) {
            self.happiness = (self.happiness + 4.0).min(100.0);
            self.start_own();
            return;
        }
        self.trick = (self.rng.f() * 5.0) as u8 % 5;
        self.say(Sound::Whee);
        self.happiness = (self.happiness + 4.0).min(100.0);
        self.fx.retain(|f| f.kind != FxKind::Z);
        self.set(State::Trick, 3.0);
        self.spin_t = 0.0;
        match self.trick {
            0 => self.hop(1.1),
            1 => self.hop(1.6),
            2 => self.heart(s),
            4 => self.hop(1.5),
            _ => self.squash(0.3),
        }
    }

    /// In the air in the middle of a backflip.
    pub(super) fn flipping(&self) -> bool {
        self.state == State::Trick && self.trick == 4 && self.y > 0.0
    }

    pub(super) fn trick_step(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        let landed = self.y <= 0.0 && self.state_t > 0.05;
        match self.trick {
            // a spin in the air
            0 | 3 if self.trick == 0 || self.step == 1 => {
                if self.y > 0.0 {
                    self.spin_t += dt;
                    if self.spin_t > 0.07 {
                        self.spin_t = 0.0;
                        self.facing_right = !self.facing_right;
                    }
                } else if landed {
                    self.spawn(FxKind::Sparkle, 0.0, 3.0 * s, 0.0, 7.0 * s, 1.0);
                    self.squash(0.3);
                    self.set(State::Happy, 0.8);
                }
            }
            // crouch first, then spring up into the spin
            3 => {
                if self.in_step() > 0.35 {
                    self.next_step();
                    self.hop(1.3);
                }
            }
            // a big jump with a burst of stars at the top
            1 => {
                if self.step == 0 && self.vy <= 0.0 && self.y > 0.0 {
                    self.next_step();
                    for i in 0..5 {
                        let a = std::f32::consts::PI * (0.1 + 0.2 * i as f32);
                        let (vx, vy) = (a.cos() * 30.0 * s, a.sin() * 24.0 * s);
                        self.spawn(FxKind::Star, vx * 0.1, 2.0 * s, vx, vy, 0.9);
                    }
                } else if landed {
                    self.squash(0.35);
                    self.set(State::Happy, 0.8);
                }
            }
            // a backflip: once round, timed to land the right way up
            4 => {
                if self.y > 0.0 {
                    let back = if self.facing_right { -1.0 } else { 1.0 };
                    let flight = 2.0 * HOP * 1.5 * if self.traits.floaty { 0.75 } else { 1.0 } / self.gravity();
                    self.roll_angle =
                        (self.roll_angle + back * dt * std::f32::consts::TAU / flight).clamp(-std::f32::consts::TAU, std::f32::consts::TAU);
                } else if landed {
                    self.roll_angle = 0.0;
                    self.spawn(FxKind::Star, 0.0, 3.0 * s, 0.0, 8.0 * s, 0.9);
                    self.squash(0.35);
                    self.set(State::Happy, 0.8);
                }
            }
            // a happy wiggle on the spot
            _ => {
                if self.step == 0 && self.state_t > 0.6 {
                    self.next_step();
                    self.heart(s);
                }
                if self.state_t > 1.2 {
                    self.set(State::Happy, 0.5);
                }
            }
        }
        if self.state == State::Trick && self.state_t > self.state_len {
            self.set(State::Idle, 1.0);
        }
    }

    pub(super) fn pop_up(&mut self) {
        let s = self.scale;
        self.say(Sound::Pop);
        self.spawn(FxKind::Sparkle, 0.0, 2.0 * s, 0.0, 8.0 * s, 0.9);
        self.happiness = (self.happiness + 2.0).min(100.0);
        self.set(State::Happy, 1.2);
        self.hop(0.9);
    }

    // ---- the taskbar ------------------------------------------------------------

    /// Jumps when you click the taskbar close by.
    pub(super) fn taskbar_click(&mut self, w: &World) {
        let Some((cx, cy)) = w.click else { return };
        let s = w.scale;
        if !w.taskbar || self.startle_cooldown > 0.0 || cy >= 0.0 || (cx - self.x).abs() > 70.0 * s {
            return;
        }
        if !(self.can_play() || self.state == State::Sleep) {
            return;
        }
        self.startle_cooldown = 2.0;
        self.facing_right = cx > self.x;
        self.spawn(FxKind::Alert, 0.0, 2.0 * s, 0.0, 0.0, 1.0);
        if self.state == State::Sleep {
            self.wake_up();
            self.say(Sound::Wake);
        } else {
            self.say(Sound::Gasp);
            self.hop(0.7);
        }
        self.look_around(false);
    }

    pub(super) fn start_peek(&mut self) {
        self.hits = 0;
        self.say(Sound::Pop);
        self.set(State::Peek, 20.0);
    }

    pub(super) fn peek_step(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        let deep = self.height(s) + 6.0 * s;
        let half_out = self.height(s) * 0.5;
        if !w.peek || self.state_t > self.state_len {
            self.pop_up();
            return;
        }
        match self.step {
            // duck down out of sight
            0 => {
                self.sink += deep / 0.25 * dt;
                if self.sink >= deep {
                    self.sink = deep;
                    let (lo, hi) = self.bounds(w);
                    let dir = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                    let mut to = self.x + dir * self.rng.range(120.0, 400.0) * s;
                    if to < lo || to > hi {
                        to = self.x - dir * self.rng.range(120.0, 400.0) * s;
                    }
                    self.target_x = to.clamp(lo, hi);
                    self.next_step();
                }
            }
            // sneak along under the taskbar
            1 => {
                let dx = self.target_x - self.x;
                let step = (260.0 * s * dt).min(dx.abs());
                self.x += step * dx.signum();
                self.facing_right = dx > 0.0;
                if dx.abs() < 1.0 {
                    self.next_step();
                }
            }
            // rise up halfway
            2 => {
                self.sink = (self.sink - deep / 0.4 * dt).max(half_out);
                if self.sink <= half_out {
                    self.next_step();
                }
            }
            // look around; duck once if the cursor comes close
            3 => {
                self.spin_t += dt;
                if self.spin_t > 0.7 {
                    self.spin_t = 0.0;
                    self.facing_right = !self.facing_right;
                }
                let near = (w.cursor.0 - self.x).abs() < 50.0 * s && w.cursor.1 < 60.0 * s && w.cursor.1 > -40.0 * s;
                // `hits` counts the ducks while peeking
                if near && self.hits == 0 {
                    self.hits = 1;
                    self.step = 4;
                    self.step_t = self.state_t;
                } else if self.in_step() > 2.6 {
                    self.pop_up();
                }
            }
            // ducked again: wait a moment and come back up
            _ => {
                self.sink = (self.sink + deep / 0.15 * dt).min(deep);
                if self.in_step() > 1.0 {
                    self.step = 2;
                    self.step_t = self.state_t;
                }
            }
        }
    }

    // ---- games on its own ---------------------------------------------------------

    /// Picks a game that fits the pet and whether it may walk around.
    pub(super) fn start_game(&mut self, w: &World, pick: f32) {
        let lively = self.energy() > 0.3;
        let s = w.scale;
        // the time of night and the time of year have games of their own
        let seasonal = self.rng.f();
        if w.night && seasonal < 0.3 {
            self.start_stars();
            return;
        }
        if w.season == Season::Winter && w.wander && seasonal < 0.55 {
            self.start_snow();
            return;
        }
        if !w.wander {
            // games that don't need any room
            if pick < 0.22 {
                self.start_juggle(s);
            } else if pick < 0.36 {
                self.start_bubbles();
            } else if pick < 0.44 {
                self.start_garden(s);
            } else if pick < 0.51 {
                self.start_plane();
            } else if pick < 0.58 {
                self.start_rope();
            } else if pick < 0.65 {
                self.start_blocks(s);
            } else if pick < 0.72 {
                self.start_tea(s);
            } else if pick < 0.79 {
                self.start_yoyo(s);
            } else if pick < 0.86 {
                self.start_gum(s);
            } else if pick < 0.92 {
                self.start_kite(s);
            } else if pick < 0.97 && self.can_sit(w) {
                self.start_fish();
            } else {
                self.look_around(true);
            }
            return;
        }
        match (pick * 14.0) as u8 {
            0 => self.start_juggle(s),
            1 => self.start_butterfly(),
            2 if lively && self.traits.dash => self.start_dash(w),
            2 if lively => {
                let len = self.rng.range(3.0, 5.0);
                self.set(State::Zoomies, len);
            }
            2 => self.start_butterfly(),
            3 => self.start_bubbles(),
            4 if lively => self.start_kick(s),
            4 => self.start_plane(),
            5 => self.start_plane(),
            6 => self.start_garden(s),
            7 if lively => self.start_rope(),
            7 | 9 => self.start_tea(s),
            8 => self.start_blocks(s),
            10 if self.can_sit(w) => self.start_fish(),
            11 => self.start_kite(s),
            12 if lively => self.start_yoyo(s),
            12 | 13 => self.start_gum(s),
            _ => self.look_around(true),
        }
    }

    pub(super) fn start_juggle(&mut self, s: f32) {
        self.set(State::Juggle, 16.0);
        self.hits = 0;
        self.hits_wanted = 4 + (self.rng.f() * 6.0) as u32;
        self.ball = (0.0, 4.0 * s);
        self.ball_v = (0.0, 60.0 * s);
        self.spawn(FxKind::Ball, 0.0, 4.0 * s, 0.0, 0.0, 30.0);
    }

    pub(super) fn juggle_step(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        let h = self.height(s);
        let g = GRAVITY * s * 0.8;
        let (mut bx, mut by) = self.ball;
        let (mut vx, mut vy) = self.ball_v;
        (by, vy) = ballistic(by, vy, g, dt);
        bx += vx * dt;
        if self.step == 0 {
            if by <= 0.0 && vy < 0.0 {
                // bonk: off the head and back up
                by = 0.0;
                vy = self.rng.range(90.0, 110.0) * s;
                vx = -bx * 2.0 + self.rng.range(-8.0, 8.0) * s;
                self.hits += 1;
                self.say(Sound::Tap);
                self.squash(0.15);
                self.hop(0.25);
                if self.hits >= self.hits_wanted {
                    // one last kick off to the side
                    let dir = if self.facing_right { 1.0 } else { -1.0 };
                    vx = dir * 40.0 * s;
                    vy = 70.0 * s;
                    self.next_step();
                }
            }
        } else {
            let edge = self.width(s) / 2.0 + 12.0 * s;
            if by <= -h {
                by = -h;
                vy = 0.0;
                vx *= (1.0 - dt * 3.0).max(0.0);
            }
            bx = bx.clamp(-edge, edge);
            if self.in_step() > 1.2 {
                if self.hits >= 5 {
                    for i in 0..3 {
                        let x = (i as f32 - 1.0) * 7.0 * s;
                        self.spawn(FxKind::Sparkle, x, 3.0 * s, 0.0, 6.0 * s, 1.2);
                    }
                }
                self.happiness = (self.happiness + 3.0).min(100.0);
                self.say(Sound::Cheer);
                self.set(State::Happy, 1.2);
                return;
            }
        }
        self.ball = (bx, by);
        self.ball_v = (vx, vy);
        if self.state_t > self.state_len {
            self.set(State::Idle, 1.0);
        }
    }

    pub(super) fn start_butterfly(&mut self) {
        let len = self.rng.range(5.0, 9.0);
        self.set(State::Butterfly, len);
        let dir = if self.facing_right { 1.0 } else { -1.0 };
        self.play_dir = dir * self.rng.range(1.0, 2.0);
        let s = self.scale;
        self.spawn(FxKind::Butterfly, dir * 12.0 * s, 6.0 * s, 0.0, 0.0, len + 3.0);
    }

    pub(super) fn butterfly_step(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        let (lo, hi) = self.bounds(w);
        let speed = self.traits.speed * s * 0.9;
        let dir = self.play_dir.signum();
        self.x = (self.x + dir * speed * dt).clamp(lo, hi);
        if (dir < 0.0 && self.x <= lo) || (dir > 0.0 && self.x >= hi) || self.rng.chance(dt * 0.15) {
            self.play_dir = -self.play_dir;
        }
        self.facing_right = self.play_dir > 0.0;
        if self.rng.chance(dt * 1.2) {
            self.hop(0.6);
        }
        if self.state_t > self.state_len {
            self.look_around(false);
        }
    }

    pub(super) fn zoomies_step(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        let (lo, hi) = self.bounds(w);
        if self.step == 0 {
            self.next_step();
            self.play_dir = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            self.say(Sound::Whee);
        }
        let speed = self.traits.speed * s * 3.0;
        let before = self.x;
        self.x = (self.x + self.play_dir * speed * dt).clamp(lo, hi);
        if self.x == before || (self.x - before).abs() < speed * dt * 0.5 || self.rng.chance(dt * 0.5) {
            self.play_dir = -self.play_dir;
            self.squash(0.2);
        }
        self.facing_right = self.play_dir > 0.0;
        self.puff_t -= dt;
        if self.puff_t <= 0.0 && self.y <= 0.0 {
            self.puff_t = 0.12;
            let back = -self.play_dir * self.width(s) * 0.3;
            let h = self.height(s);
            self.spawn(FxKind::Puff, back, -h + 1.0 * s, -self.play_dir * speed * 0.9, 4.0 * s, 0.35);
        }
        if self.rng.chance(dt * 1.5) {
            self.hop(0.6);
        }
        if self.state_t > self.state_len {
            self.heart(s);
            self.set(State::Happy, 1.0);
        }
    }

    pub(super) fn chase_step(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        let (lo, hi) = self.bounds(w);
        let away = if self.x >= self.buddy_x { 1.0 } else { -1.0 };
        let mut dir = if self.chasing { -away } else { away };
        if !self.chasing {
            if self.step == 0 && ((dir < 0.0 && self.x <= lo + 2.0) || (dir > 0.0 && self.x >= hi - 2.0)) {
                // cornered: dash back past the chaser
                self.step = 1;
                self.play_dir = -dir;
            }
            if self.step == 1 {
                dir = self.play_dir;
                if (self.x - self.buddy_x) * dir > 20.0 * s {
                    self.step = 0;
                }
            }
        } else {
            self.step = 0;
        }
        let speed = self.traits.speed * s * if self.chasing { 1.9 } else { 1.7 };
        self.x = (self.x + dir * speed * dt).clamp(lo, hi);
        self.facing_right = dir > 0.0;
        if self.rng.chance(dt) {
            self.hop(0.55);
        }
        if self.state_t > self.state_len {
            self.end_tag();
        }
    }

    // ---- little shows ---------------------------------------------------------------

    pub(super) fn start_sneeze(&mut self) {
        self.set(State::Sneeze, 1.4);
    }

    pub(super) fn start_stretch(&mut self) {
        self.set(State::Stretch, 2.0);
    }

    pub(super) fn start_dizzy(&mut self, s: f32) {
        self.spawn(FxKind::Dizzy, 0.0, 1.0 * s, 0.0, 0.0, 2.4);
        self.set(State::Dizzy, 2.4);
    }

    /// Dizzy, looking around, stretching and sneezing all just play out.
    pub(super) fn show_step(&mut self, w: &World) {
        let s = w.scale;
        match self.state {
            State::Look => {
                const TURNS: [f32; 3] = [0.6, 1.3, 1.9];
                if let Some(&at) = TURNS.get(self.step as usize) {
                    if self.state_t > at {
                        self.step += 1;
                        self.facing_right = !self.facing_right;
                    }
                }
            }
            State::Stretch => {
                if self.step == 0 && self.state_t > 0.9 {
                    self.next_step();
                    self.say(Sound::Yawn);
                }
            }
            State::Sneeze if self.step == 0 && self.state_t > 0.7 => {
                self.next_step();
                self.say(Sound::Sneeze);
                self.squash(0.35);
                let front = if self.facing_right { 1.0 } else { -1.0 };
                let x = front * (self.width(s) / 2.0 + 2.0 * s);
                let h = self.height(s);
                self.spawn(FxKind::Puff, x, -h * 0.55, front * 25.0 * s, 2.0 * s, 0.5);
                if w.wander {
                    // the sneeze pushes it back a step
                    let (lo, hi) = self.bounds(w);
                    self.x = (self.x - front * 3.0 * s).clamp(lo, hi);
                }
            }
            _ => {}
        }
        if self.state_t >= self.state_len {
            self.fx.retain(|f| f.kind != FxKind::Dizzy);
            let len = self.rng.range(1.0, 2.5);
            self.set(State::Idle, len);
        }
    }
}
