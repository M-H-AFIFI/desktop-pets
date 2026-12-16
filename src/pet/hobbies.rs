//! Things a pet gets up to on its own when it's in the mood to play: kicking
//! a ball along the taskbar, throwing paper planes, growing a flower. And
//! for the pets that howl, a song for the moon.

use super::*;

/// How far past its side the pet lets the ball roll before it catches up, in
/// sprite pixels. Any further and the ball would leave the pet's window.
const KICK_REACH: f32 = 15.0;

/// How long each frame of the skipping rope shows, as in `fx.pet`.
const ROPE_MS: f32 = 350.0;

impl Pet {
    // ---- howling --------------------------------------------------------------

    pub(super) fn start_howl(&mut self, w: &World) {
        let s = w.scale;
        self.set(State::Howl, 3.2);
        if w.night {
            let dir = if self.facing_right { 1.0 } else { -1.0 };
            self.spawn(FxKind::Moon, dir * 13.0 * s, 19.0 * s, 0.0, 0.0, 3.6);
        }
    }

    /// Sits back for a moment, then points its nose at the sky.
    pub(super) fn howl_step(&mut self, w: &World) {
        let s = w.scale;
        let dir = if self.facing_right { 1.0 } else { -1.0 };
        match self.step {
            0 if self.in_step() > 0.5 => {
                self.next_step();
                self.say(Sound::Howl);
                self.squash(-0.2);
                self.spawn(FxKind::Note, dir * 6.0 * s, 3.0 * s, dir * 4.0 * s, 8.0 * s, 1.4);
            }
            1 if self.in_step() > 1.1 => {
                self.next_step();
                self.spawn(FxKind::Note, dir * 8.0 * s, 5.0 * s, dir * 5.0 * s, 7.0 * s, 1.2);
            }
            _ => {}
        }
        if self.state_t > self.state_len {
            self.happiness = (self.happiness + 3.0).min(100.0);
            self.squash(-0.2);
            self.set(State::Happy, 1.0);
        }
    }

    // ---- football ---------------------------------------------------------------

    pub(super) fn start_kick(&mut self, s: f32) {
        let dir = if self.facing_right { 1.0 } else { -1.0 };
        let half = self.width(s) / 2.0;
        self.set(State::Kick, 25.0);
        self.play_dir = dir;
        self.hits = 0;
        self.hits_wanted = 4 + (self.rng.f() * 4.0) as u32;
        self.ball = (self.x + dir * (half + 2.5 * s), 0.0);
        self.ball_v = (0.0, 0.0);
        self.react_t = 0.5;
        self.moved = 0.0;
        let h = self.height(s);
        self.spawn(FxKind::Ball, dir * (half + 2.5 * s), -h, 0.0, 0.0, 26.0);
    }

    /// Dribbles the ball along the taskbar: a kick, a run to catch up, and
    /// another kick, turning round before it hits the end.
    pub(super) fn kick_step(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        let half = self.width(s) / 2.0;
        let (lo, hi) = self.bounds(w);
        let (blo, bhi) = (w.left + 3.0 * s, w.right - 3.0 * s);

        // the ball rolls and slows down, and bounces off the ends
        let (mut bx, _) = self.ball;
        let mut vx = self.ball_v.0;
        bx += vx * dt;
        vx *= (-2.0 * dt).exp();
        if bx < blo || bx > bhi {
            bx = bx.clamp(blo, bhi);
            vx = -vx * 0.5;
            if vx.abs() > 6.0 * s {
                self.say(Sound::Tap);
            }
        }
        let reach = half + KICK_REACH * s;
        bx = bx.clamp(self.x - reach, self.x + reach);
        self.ball = (bx, 0.0);
        self.ball_v = (vx, 0.0);

        // run round behind it, ready for the next kick
        let target = (bx - self.play_dir * (half + 2.0 * s)).clamp(lo, hi);
        let gap = target - self.x;
        let before = self.x;
        if gap.abs() > 1.0 * s {
            let step = (self.traits.speed * s * 2.0 * dt).min(gap.abs());
            self.x = (self.x + gap.signum() * step).clamp(lo, hi);
            self.facing_right = gap > 0.0;
        } else {
            self.facing_right = self.play_dir > 0.0;
        }
        self.moved = (self.x - before).abs();

        let ready = gap.abs() <= 1.0 * s && vx.abs() < 10.0 * s && self.react_t <= 0.0 && self.y <= 0.0;
        if ready {
            if self.hits >= self.hits_wanted {
                // goal!
                self.spawn(FxKind::Star, 0.0, 3.0 * s, 0.0, 12.0 * s, 1.0);
                self.heart(s);
                self.say(Sound::Cheer);
                self.happiness = (self.happiness + 4.0).min(100.0);
                self.squash(-0.25);
                self.set(State::Happy, 1.2);
                return;
            }
            let room = if self.play_dir > 0.0 { bhi - bx } else { bx - blo };
            if room < 30.0 * s || self.rng.chance(0.2) {
                // turn and walk round to the other side of it first
                self.play_dir = -self.play_dir;
                self.react_t = 0.3;
                return;
            }
            self.ball_v.0 = self.play_dir * self.rng.range(40.0, 55.0) * s;
            self.hits += 1;
            self.react_t = 0.6;
            self.say(Sound::Kick);
            self.squash(0.2);
            let h = self.height(s);
            self.spawn(FxKind::Puff, bx - self.x, -h, 0.0, 3.0 * s, 0.3);
            if self.rng.chance(0.25) {
                self.hop(0.35);
            }
        }
        if self.state_t > self.state_len {
            self.squash(-0.2);
            self.set(State::Happy, 1.0);
        }
    }

    // ---- paper planes -----------------------------------------------------------

    pub(super) fn start_plane(&mut self) {
        self.set(State::Plane, 20.0);
        self.play_dir = if self.facing_right { 1.0 } else { -1.0 };
        self.hits = 0;
        self.hits_wanted = 2 + (self.rng.f() * 2.0) as u32;
        self.moved = 0.0;
        self.fold_plane();
    }

    fn fold_plane(&mut self) {
        self.fx.retain(|f| f.kind != FxKind::Plane);
        self.spawn(FxKind::Plane, 0.0, 0.0, 0.0, 0.0, 10.0);
        self.say(Sound::Page);
        self.move_hobby_toys(self.scale);
    }

    /// Folds a plane, throws it and trots after it, two or three times.
    pub(super) fn plane_step(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        let (lo, hi) = self.bounds(w);
        self.moved = 0.0;
        if self.step == 0 && self.in_step() > 0.9 {
            // throw it the way there's room to run after it
            let room = if self.play_dir > 0.0 { hi - self.x } else { self.x - lo };
            if room < 40.0 * s {
                self.play_dir = -self.play_dir;
            }
            self.facing_right = self.play_dir > 0.0;
            self.next_step();
            for f in self.fx.iter_mut().filter(|f| f.kind == FxKind::Plane) {
                f.age = 0.0;
                f.life = 1.7;
            }
            self.say(Sound::Swoosh);
            self.squash(-0.2);
        } else if self.step == 1 {
            if w.wander && self.in_step() > 0.25 {
                let before = self.x;
                self.x = (self.x + self.play_dir * self.traits.speed * s * 1.3 * dt).clamp(lo, hi);
                self.moved = (self.x - before).abs();
            }
            if self.in_step() > 1.7 {
                self.hits += 1;
                if self.hits >= self.hits_wanted {
                    self.heart(s);
                    self.say(Sound::Cheer);
                    self.squash(-0.25);
                    self.set(State::Happy, 1.2);
                    return;
                }
                // picks it up for another go
                self.step = 0;
                self.step_t = self.state_t;
                self.fold_plane();
            }
        }
        if self.state_t > self.state_len {
            self.set(State::Happy, 1.0);
        }
    }

    // ---- gardening --------------------------------------------------------------

    pub(super) fn start_garden(&mut self, s: f32) {
        self.set(State::Garden, 16.0);
        self.fx.retain(|f| !matches!(f.kind, FxKind::Sprout | FxKind::Bud | FxKind::Flower));
        let h = self.height(s);
        let side = self.side(s);
        self.spawn(FxKind::Sprout, side, -h, 0.0, 0.0, 16.5);
        self.spawn(FxKind::Puff, side, -h, 0.0, 2.0 * s, 0.35);
        self.say(Sound::Tap);
        self.react_t = 0.0;
    }

    /// Pats down a seed, waters it, and watches it come up as a flower.
    pub(super) fn garden_step(&mut self, w: &World) {
        let s = w.scale;
        let h = self.height(s);
        let side = self.side(s);
        let dir = side.signum();
        let half = self.width(s) / 2.0;
        match self.step {
            0 if self.in_step() > 1.0 => {
                self.next_step();
                self.spawn(FxKind::Can, dir * (half - 1.0 * s), -h * 0.3, 0.0, 0.0, 2.8);
                self.say(Sound::Drip);
                self.react_t = 0.3;
            }
            1 => {
                if self.react_t <= 0.0 && self.in_step() < 2.2 {
                    self.react_t = 0.22;
                    // from the spout down to the top of the sprout
                    let x = dir * (half + 4.0 * s) + self.rng.range(-0.5, 0.5) * s;
                    let top = -h * 0.3 + 4.0 * s;
                    let fall = 30.0 * s;
                    let life = ((top + h - 4.0 * s) / fall).max(0.1);
                    self.spawn(FxKind::Drop, x, top, 0.0, -fall, life);
                }
                if self.in_step() > 2.5 {
                    self.next_step();
                    for f in self.fx.iter_mut().filter(|f| f.kind == FxKind::Can) {
                        f.life = f.life.min(f.age + 0.3);
                    }
                    self.grow(FxKind::Sprout, FxKind::Bud, side, h);
                    self.spawn(FxKind::Sparkle, side, -h + 8.0 * s, 0.0, 5.0 * s, 0.7);
                    self.say(Sound::Pop);
                }
            }
            2 if self.in_step() > 1.6 => {
                self.next_step();
                self.grow(FxKind::Bud, FxKind::Flower, side, h);
                for i in 0..3 {
                    let x = side + (i as f32 - 1.0) * 3.0 * s;
                    let y = -h + (9.0 + (i % 2) as f32 * 2.0) * s;
                    self.spawn(FxKind::Sparkle, x, y, 0.0, 6.0 * s, 0.9);
                }
                self.heart(s);
                self.say(Sound::Coo);
                self.squash(-0.25);
                self.happiness = (self.happiness + 4.0).min(100.0);
            }
            3 if self.in_step() > 2.6 => self.set(State::Happy, 1.2),
            _ => {}
        }
        if self.state_t > self.state_len {
            self.set(State::Happy, 1.0);
        }
    }

    /// Swaps one stage of the plant for the next in the same spot.
    fn grow(&mut self, from: FxKind, to: FxKind, x: f32, h: f32) {
        self.fx.retain(|f| f.kind != from);
        let life = (self.state_len - self.state_t).max(1.0) + 1.0;
        self.spawn(to, x, -h, 0.0, 0.0, life);
    }

    // ---- skipping rope ------------------------------------------------------------

    pub(super) fn start_rope(&mut self) {
        let len = self.rng.range(6.0, 9.0);
        self.set(State::Rope, len);
        self.hits = 0;
        self.react_t = 0.0;
        let h = self.height(self.scale);
        self.spawn(FxKind::Rope, 0.0, -h, 0.0, 0.0, len + 0.3);
    }

    /// Over the head, under the feet: a hop every time the rope comes round.
    pub(super) fn rope_step(&mut self, w: &World) {
        let s = w.scale;
        // the rope's two frames are 350ms each, so this follows the drawing
        let under = ((self.state_t * 1000.0 / ROPE_MS) as u32) % 2 == 1;
        if under && self.step % 2 == 0 {
            self.next_step();
            self.hop(1.1);
            self.hits += 1;
            if self.hits % 2 == 0 {
                self.say(Sound::Tap);
            }
        } else if !under && self.step % 2 == 1 {
            self.next_step();
        }
        if self.state_t > self.state_len && self.y <= 0.0 {
            self.spawn(FxKind::Star, 0.0, 3.0 * s, 0.0, 10.0 * s, 1.0);
            self.flair();
            self.happiness = (self.happiness + 3.0).min(100.0);
            self.set(State::Happy, 1.2);
        }
    }

    // ---- building blocks ------------------------------------------------------------

    pub(super) fn start_blocks(&mut self, s: f32) {
        self.set(State::Blocks, 14.0);
        self.fx.retain(|f| !matches!(f.kind, FxKind::Block | FxKind::BlockB));
        self.play_dir = self.side(s).signum();
        self.hits = 0;
        self.hits_wanted = 3 + (self.rng.f() * 3.0) as u32;
        self.react_t = 0.6;
    }

    /// Stacks blocks one on another, admires the tower, and over it goes.
    pub(super) fn blocks_step(&mut self, w: &World) {
        let s = w.scale;
        let h = self.height(s);
        let x = self.play_dir * (self.width(s) / 2.0 + 5.0 * s);
        match self.step {
            0 if self.react_t <= 0.0 => {
                self.react_t = 0.9;
                let kind = if self.hits % 2 == 0 { FxKind::Block } else { FxKind::BlockB };
                let y = -h + self.hits as f32 * 6.0 * s;
                self.spawn(kind, x, y, 0.0, 0.0, 14.0);
                self.hits += 1;
                self.say(Sound::Tap);
                self.squash(-0.12);
                if self.hits >= self.hits_wanted {
                    self.next_step();
                }
            }
            1 if self.in_step() > 1.2 => {
                // wobble, wobble...
                self.next_step();
                let dir = self.play_dir;
                let mut i = 0.0;
                for f in self.fx.iter_mut().filter(|f| matches!(f.kind, FxKind::Block | FxKind::BlockB)) {
                    i += 1.0;
                    f.vx = dir * (6.0 + i * 4.0) * s;
                    f.vy = -(4.0 + i * 3.0) * s;
                    f.life = f.age + 0.7;
                }
                self.say(Sound::Clatter);
                self.spawn(FxKind::Alert, 0.0, 2.0 * s, 0.0, 0.0, 0.9);
                self.squash(0.35);
            }
            2 if self.in_step() > 1.0 => {
                self.next_step();
                // it was the best bit anyway
                self.flair();
                self.squash(-0.25);
                self.set(State::Happy, 1.2);
            }
            _ => {}
        }
        if self.state_t > self.state_len {
            self.set(State::Happy, 1.0);
        }
    }

    // ---- tea time --------------------------------------------------------------------

    pub(super) fn start_tea(&mut self, s: f32) {
        let len = self.rng.range(8.0, 11.0);
        self.set(State::Tea, len);
        self.fx.retain(|f| f.kind != FxKind::Cup);
        self.spawn(FxKind::Cup, 0.0, 0.0, 0.0, 0.0, len + 0.3);
        self.move_hobby_toys(s);
        self.react_t = 1.2;
    }

    /// Sips, a biscuit, more sips, and a contented sigh.
    pub(super) fn tea_step(&mut self, w: &World) {
        let s = w.scale;
        if self.react_t <= 0.0 {
            self.react_t = self.rng.range(1.6, 2.4);
            self.next_step();
            let h = self.height(s);
            let dir = if self.facing_right { 1.0 } else { -1.0 };
            if self.step == 3 {
                self.spawn(FxKind::Cookie, -dir * 3.0 * s, -h * 0.35, 0.0, 2.0 * s, 0.8);
                self.spawn(FxKind::Puff, -dir * 4.0 * s, -h * 0.5, -dir * 4.0 * s, -3.0 * s, 0.4);
                self.say(Sound::Munch);
                self.squash(-0.15);
            } else {
                self.say(Sound::Sip);
                self.squash(-0.08);
            }
        }
        if self.state_t > self.state_len {
            self.heart(s);
            self.flair();
            self.happiness = (self.happiness + 4.0).min(100.0);
            self.set(State::Happy, 1.2);
        }
    }

    // ---- fishing off the taskbar ------------------------------------------------------

    pub(super) fn start_fish(&mut self) {
        let len = self.rng.range(14.0, 22.0);
        self.set(State::Fish, len);
        self.react_t = 0.8;
    }

    /// Sit down, cast, wait, a nibble, and then either a fish or a shrug.
    pub(super) fn fish_step(&mut self, w: &World) {
        let s = w.scale;
        match self.step {
            // settled on the edge, out goes the line
            0 if self.react_t <= 0.0 => {
                self.spawn(FxKind::Rod, 0.0, 0.0, 0.0, 0.0, self.state_len);
                self.say(Sound::Whee);
                self.squash(-0.1);
                self.react_t = self.rng.range(3.0, 6.0);
                self.next_step();
            }
            // waiting, feet swinging
            1 if self.react_t <= 0.0 => {
                for f in self.fx.iter_mut().filter(|f| f.kind == FxKind::Rod) {
                    f.kind = FxKind::RodBite;
                }
                self.say(Sound::Gasp);
                self.react_t = 1.3;
                self.next_step();
            }
            2 if self.react_t <= 0.0 => {
                for f in self.fx.iter_mut().filter(|f| f.kind == FxKind::RodBite) {
                    f.kind = FxKind::Rod;
                }
                let dir = if self.facing_right { 1.0 } else { -1.0 };
                let tip = dir * (self.width(s) * 0.2 + 10.0 * s);
                if self.rng.chance(0.65) {
                    // out it comes, flapping, and goes straight back in
                    self.spawn(FxKind::Fish, tip, -self.height(s) + 4.0 * s, -dir * 8.0 * s, 26.0 * s, 1.1);
                    self.spawn(FxKind::Sparkle, tip, -self.height(s) + 6.0 * s, 0.0, 10.0 * s, 0.7);
                    self.say(Sound::Cheer);
                    self.hop(0.25);
                    self.happiness = (self.happiness + 5.0).min(100.0);
                    self.react_t = 1.6;
                    self.step = 3;
                } else {
                    // got away
                    self.spawn(FxKind::Puff, tip, -self.height(s) + 3.0 * s, 0.0, 4.0 * s, 0.5);
                    self.say(Sound::Sigh);
                    self.react_t = self.rng.range(3.0, 5.0);
                    self.step = 1;
                }
            }
            3 if self.react_t <= 0.0 => {
                self.heart(s);
                self.flair();
                self.set(State::Happy, 1.2);
                return;
            }
            _ => {}
        }
        // the rod can be knocked away by a drag or a state change, so look again here
        let rod_out = self.fx.iter().any(|f| matches!(f.kind, FxKind::Rod | FxKind::RodBite));
        if self.state_t > self.state_len || (self.step > 0 && !rod_out) {
            self.hop(0.3);
            self.set(State::Idle, 1.0);
        }
    }

    // ---- drawing ----------------------------------------------------------------

    /// Running after the ball or the plane, so the pose walks and the pet
    /// leans into it.
    pub(super) fn hobby_moving(&self) -> bool {
        self.moved > 0.0
    }

    pub(super) fn hobby_anim(&self) -> &'static str {
        let blink = if self.blink_t > 0.0 { "blink" } else { "idle" };
        match self.state {
            State::Howl if self.step == 0 => blink,
            State::Howl => "howl",
            State::Kick | State::Plane if self.y > 0.0 => "happy",
            State::Kick | State::Plane if self.moved > 0.0 => "walk",
            State::Kick if self.hits > 0 && self.react_t > 0.35 => "happy",
            State::Plane if self.step == 0 => "read",
            State::Plane if self.in_step() < 0.4 => "happy",
            State::Garden if self.step < 2 => "read",
            State::Garden if self.step == 3 => "happy",
            State::Rope if self.y > 0.0 => "happy",
            State::Blocks if self.step == 2 && self.in_step() > 0.4 => "happy",
            State::Blocks if self.step == 0 && self.react_t > 0.6 => "work",
            // a tug on the line pulls them about like being dragged
            State::Fish if self.step == 2 => "drag",
            State::Fish if self.step == 3 => "happy",
            State::Tea if self.step == 3 && self.in_step() < 0.8 => "happy",
            State::Tea if self.step > 0 && self.step != 3 && self.in_step() < 0.6 => "blink",
            _ => blink,
        }
    }

    /// Keeps the ball on the ground where it rolled, and the plane in the
    /// pet's paws or in the air.
    pub(super) fn move_hobby_toys(&mut self, s: f32) {
        let half = self.width(s) / 2.0;
        let h = self.height(s);
        let dir = if self.play_dir < 0.0 { -1.0 } else { 1.0 };
        let (ball_x, lift) = (self.ball.0 - self.x, self.y);
        let (state, step) = (self.state, self.step);
        let paw = if self.facing_right { 1.0 } else { -1.0 } * half * 0.4;
        let sip = if state == State::Tea && step > 0 && step != 3 && self.in_step() < 0.6 { 2.0 * s } else { 0.0 };
        for f in &mut self.fx {
            match (state, f.kind) {
                (State::Rope, FxKind::Rope) => (f.x, f.y) = (0.0, -h),
                (State::Tea, FxKind::Cup) => (f.x, f.y) = (paw, -h * 0.45 + sip),
                // handle in the paw, line down over the edge
                (State::Fish, FxKind::Rod | FxKind::RodBite) => (f.x, f.y) = (paw + paw.signum() * 5.0 * s, -h),
                (State::Kick, FxKind::Ball) => (f.x, f.y) = (ball_x, -h - lift),
                (State::Plane, FxKind::Plane) if step == 0 => (f.x, f.y) = (dir * half * 0.4, -h * 0.4),
                (State::Plane, FxKind::Plane) => {
                    // a quick climb, then a long wobbly glide
                    let a = f.age;
                    f.x = dir * (half * 0.4 + 14.0 * s * (1.0 - (-a * 2.0).exp()));
                    f.y = -h * 0.4 + s * (10.0 * a - 7.0 * a * a) + (a * 8.0).sin() * 0.8 * s;
                }
                _ => continue,
            }
            (f.vx, f.vy) = (0.0, 0.0);
        }
    }
}
