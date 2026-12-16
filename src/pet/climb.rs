//! Hopping up onto the window you're using and sitting on its top edge.
//!
//! The ledge comes from the platform code as a span of screen x and a height
//! above this pet's floor. Once up there the pet just copies the ledge every
//! step, so dragging the window around takes the pet along for the ride.
//! If the window goes away (closed, minimised, or you switch to another one)
//! there's nothing left to sit on and down it comes.

use super::*;

/// The jump goes this many sprite pixels above the edge before dropping onto it.
const OVERSHOOT: f32 = 10.0;

impl Pet {
    /// A window to climb on, close enough to reach and with room to sit.
    pub(super) fn can_climb(&self, w: &World) -> bool {
        let Some(l) = w.ledge else { return false };
        let s = w.scale;
        let room = l.right - l.left > self.width(s) * 1.6;
        let near = self.x > l.left - 260.0 * s && self.x < l.right + 260.0 * s;
        let worth_it = l.height > self.height(s) * 1.5;
        self.climb_cooldown <= 0.0 && !self.traits.float && self.y <= 0.0 && room && near && worth_it
    }

    pub(super) fn start_climb(&mut self, w: &World) {
        let Some(l) = w.ledge else { return };
        let s = w.scale;
        let g = GRAVITY * s;
        let half = self.width(s) / 2.0;
        let target = self.x.clamp(l.left + half, l.right - half);
        // one big jump: up past the edge, then down onto it
        let extra = OVERSHOOT * s;
        self.vy = (2.0 * g * (l.height + extra)).sqrt();
        let air = self.vy / g + (2.0 * extra / g).sqrt();
        self.vx = (target - self.x) / air;
        self.facing_right = target >= self.x;
        self.y = 0.01;
        self.squash(-0.35);
        self.say(Sound::Boing);
        self.climb_cooldown = self.rng.range(60.0, 150.0);
        self.set(State::Climb, f32::INFINITY);
    }

    /// Stands in for the usual physics while climbing.
    pub(super) fn climb_physics(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        if self.step == 0 {
            self.vy -= GRAVITY * s * dt;
            self.y += self.vy * dt;
            self.x += self.vx * dt;
            if self.vy < 0.0 {
                if let Some(l) = w.ledge.filter(|l| self.y <= l.height && self.x > l.left && self.x < l.right) {
                    self.land_on(l, s);
                } else if self.y <= 0.0 {
                    // missed, or the window went while we were in the air
                    self.y = 0.0;
                    self.vx = 0.0;
                    self.vy = 0.0;
                    self.squash(0.3);
                    self.set(State::Idle, 1.0);
                }
            }
            return;
        }
        let edge = 2.0 * s;
        match w.ledge {
            Some(l) if l.left + self.ledge_dx > l.left + edge && l.left + self.ledge_dx < l.right - edge => {
                self.x = l.left + self.ledge_dx;
                self.y = l.height;
            }
            _ => self.slip_off(),
        }
    }

    fn land_on(&mut self, l: Ledge, s: f32) {
        self.y = l.height;
        self.vx = 0.0;
        self.vy = 0.0;
        self.ledge_dx = self.x - l.left;
        self.squash(0.3);
        self.spawn(FxKind::Puff, 0.0, -self.height(s) + s, 0.0, 4.0 * s, 0.4);
        self.say(Sound::Land);
        self.step = 1;
        self.state_t = 0.0;
        self.state_len = self.rng.range(12.0, 28.0);
    }

    /// The window moved out from under it. A little gasp on the way down,
    /// but no grudge: nobody threw it.
    fn slip_off(&mut self) {
        let s = self.scale;
        self.spawn(FxKind::Alert, 0.0, 2.0 * s, 0.0, 0.0, 0.8);
        self.say(Sound::Gasp);
        self.drop_down(0.0);
    }

    fn drop_down(&mut self, vy: f32) {
        self.vy = vy;
        self.vx = 0.0;
        self.bounces = 1;
        self.dropped_from = 0.0;
        self.set(State::Fall, f32::INFINITY);
    }

    /// Sitting up there: a tune now and then, and back down when it's had enough.
    pub(super) fn climb_step(&mut self, w: &World) {
        if self.step != 1 {
            return;
        }
        let s = w.scale;
        if self.state_t > 3.0 && self.rng.chance(w.dt / 6.0) {
            self.spawn(FxKind::Note, 0.0, 2.0 * s, 0.0, 10.0 * s, 1.4);
        }
        if self.state_t > self.state_len {
            self.vx = if self.facing_right { 40.0 } else { -40.0 } * s;
            self.say(Sound::Whee);
            self.squash(-0.2);
            let (vx, up) = (self.vx, 120.0 * s);
            self.drop_down(up);
            self.vx = vx;
        }
    }

    pub(super) fn climb_anim(&self) -> &'static str {
        match self.step {
            0 => "happy",
            _ if self.blink_t > 0.0 => "blink",
            _ => "idle",
        }
    }
}
