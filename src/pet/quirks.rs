//! Things only some pets do, switched on by a line in their pet file:
//! Comet's rolling dash (`dash`), Sunny's bath (`bath`) and Pickle's roar
//! (`roars`). Yuzu's lantern (`lantern`) needs no state of its own: she just
//! holds it up while she idles at night.

use super::*;

/// How long a dash winds up before it goes.
const WIND_UP: f32 = 0.8;
/// How much faster than a walk a dash goes.
const DASH_SPEED: f32 = 3.4;

impl Pet {
    /// Every now and then, instead of the usual idle choices, a pet with a
    /// quirk does its own thing. Returns true if it started something.
    pub(super) fn quirk(&mut self, w: &World) -> bool {
        let t = &self.traits;
        if self.y > 0.0 || !(t.dash || t.bath || t.roars) {
            return false;
        }
        let pick = self.rng.f();
        if self.traits.dash && w.wander && w.play_alone && self.energy() > 0.3 && pick < 0.1 {
            self.start_dash(w);
            return true;
        }
        if self.traits.bath && w.play_alone && pick < 0.06 {
            self.start_bath();
            return true;
        }
        if self.traits.roars && pick < 0.07 {
            self.start_roar(w.scale);
            return true;
        }
        false
    }

    pub(super) fn quirk_anim(&self) -> &'static str {
        match self.state {
            State::Dash => match self.step {
                0 => "dash",
                1 => "roll",
                _ => "happy",
            },
            State::Bath => {
                if self.step == 0 {
                    "idle"
                } else {
                    "bath"
                }
            }
            State::Roar => "roar",
            _ => "idle",
        }
    }

    // ---- the dash ----------------------------------------------------------

    /// Crouches, curls up and rolls off to whichever end has more room.
    pub(super) fn start_dash(&mut self, w: &World) {
        let (lo, hi) = self.bounds(w);
        self.target_x = if self.x - lo > hi - self.x { lo } else { hi };
        self.facing_right = self.target_x > self.x;
        self.say(Sound::Rev);
        self.set(State::Dash, 8.0);
    }

    pub(super) fn dash_step(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        let (lo, hi) = self.bounds(w);
        let dir = if self.facing_right { 1.0 } else { -1.0 };
        let h = self.height(s);
        self.puff_t -= dt;
        match self.step {
            0 => {
                // revving up: little clouds of dust kicked out behind
                if self.puff_t <= 0.0 {
                    self.puff_t = 0.12;
                    self.spawn(FxKind::Puff, -dir * self.width(s) * 0.35, -h + 1.0 * s, -dir * 14.0 * s, 3.0 * s, 0.3);
                }
                if self.in_step() > WIND_UP {
                    self.next_step();
                    self.say(Sound::Swoosh);
                    self.squash(-0.2);
                }
            }
            1 => {
                let speed = self.traits.speed * s * DASH_SPEED;
                let target = self.target_x.clamp(lo, hi);
                self.x = (self.x + dir * speed * dt).clamp(lo, hi);
                // a ball rolls as far round as it goes along
                self.roll_angle += dir * speed * dt / (h * 0.45).max(1.0);
                if self.puff_t <= 0.0 {
                    self.puff_t = 0.07;
                    self.spawn(FxKind::Trail, -dir * self.width(s) * 0.6, -h * 0.35, -dir * 2.0 * s, 0.0, 0.22);
                }
                let arrived = (target - self.x) * dir <= 0.5;
                if arrived || self.in_step() > 4.0 {
                    self.next_step();
                    self.roll_angle = 0.0;
                    self.squash(0.35);
                    for side in [-1.0, 1.0] {
                        self.spawn(FxKind::Puff, side * 5.0 * s, -h + 1.0 * s, side * 10.0 * s, 4.0 * s, 0.4);
                    }
                    self.say(Sound::Land);
                }
            }
            _ => {
                // pops up, turns round and looks pleased with itself
                if self.in_step() > 0.25 && self.in_step() - dt <= 0.25 {
                    self.facing_right = !self.facing_right;
                    self.spawn(FxKind::Sparkle, 0.0, 3.0 * s, 0.0, 7.0 * s, 0.9);
                    self.say(Sound::Pant);
                }
                if self.in_step() > 1.2 {
                    self.happiness = (self.happiness + 3.0).min(100.0);
                    self.set(State::Happy, 0.8);
                }
            }
        }
    }

    // ---- the bath ----------------------------------------------------------

    pub(super) fn start_bath(&mut self) {
        let len = self.rng.range(16.0, 28.0);
        self.set(State::Bath, len);
        self.react_t = 0.6;
    }

    pub(super) fn bath_step(&mut self, w: &World) {
        let s = w.scale;
        let h = self.height(s);
        if self.step == 0 && self.state_t > 0.6 {
            // in she goes
            self.next_step();
            self.say(Sound::Splash);
            self.squash(0.25);
            for side in [-1.0, 1.0] {
                self.spawn(FxKind::Drop, side * 7.0 * s, -h * 0.6, side * 12.0 * s, 16.0 * s, 0.6);
            }
        }
        if self.step > 0 && self.state_t - self.step_t > self.react_t {
            self.react_t = self.rng.range(1.8, 3.2);
            self.step_t = self.state_t;
            let x = self.rng.range(-6.0, 6.0) * s;
            self.spawn(FxKind::Steam, x, -h * 0.35, 0.0, 5.0 * s, 1.6);
            if self.rng.chance(0.25) {
                self.heart(s);
            }
        }
        if self.state_t > self.state_len {
            self.say(Sound::Splash);
            self.happiness = (self.happiness + 6.0).min(100.0);
            self.squash(-0.25);
            self.set(State::Happy, 1.2);
        }
    }

    // ---- the roar ----------------------------------------------------------

    pub(super) fn start_roar(&mut self, s: f32) {
        self.say(Sound::Rawr);
        self.squash(0.3);
        self.spawn(FxKind::Alert, 0.0, 2.0 * s, 0.0, 5.0 * s, 0.9);
        self.set(State::Roar, 1.4);
    }

    pub(super) fn roar_step(&mut self, w: &World) {
        if self.state_t > 0.5 && self.state_t - w.dt <= 0.5 {
            // it was louder in his head
            self.squash(-0.15);
        }
        if self.state_t > self.state_len {
            self.set(State::Happy, 0.8);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> World {
        World {
            dt: 1.0 / 30.0,
            scale: 3.0,
            left: 0.0,
            right: 1200.0,
            cursor: (-1000.0, 1000.0),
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

    #[test]
    fn a_dash_winds_up_rolls_over_and_stops() {
        let traits = Traits { dash: true, speed: 60.0, ..Traits::default() };
        let mut p = Pet::new("comet", traits, (20, 18), 2.0, 300.0, 4);
        let w = world();
        p.start_dash(&w);
        assert_eq!(p.state, State::Dash);
        assert_eq!(p.quirk_anim(), "dash");
        let start = p.x;
        let mut rolled = false;
        for _ in 0..600 {
            p.tick(&w);
            if p.state == State::Dash && p.step == 1 {
                rolled = true;
                assert_eq!(p.pose().anim, "roll");
            }
            if p.state != State::Dash {
                break;
            }
        }
        assert!(rolled, "never got going");
        assert_ne!(p.state, State::Dash, "never stopped");
        assert!((p.x - start).abs() > 100.0, "only went {}", p.x - start);
        assert_eq!(p.pose().tilt, 0.0, "should end the right way up");
    }

    #[test]
    fn a_bath_ends_happy() {
        let traits = Traits { bath: true, ..Traits::default() };
        let mut p = Pet::new("sunny", traits, (20, 18), 2.0, 300.0, 4);
        let w = world();
        p.start_bath();
        let before = p.happiness;
        for _ in 0..30 * 40 {
            p.tick(&w);
            if p.state != State::Bath {
                break;
            }
        }
        assert_ne!(p.state, State::Bath);
        assert!(p.happiness > before);
    }

    #[test]
    fn wolves_yelp_and_whine() {
        let traits = Traits { howls: true, ..Traits::default() };
        let mut p = Pet::new("onyx", traits, (20, 18), 2.0, 300.0, 4);
        p.say(Sound::Hello);
        p.say(Sound::Sigh);
        p.say(Sound::Boop);
        assert_eq!(p.sounds, vec![Sound::Yelp, Sound::Whine, Sound::Boop]);
    }

    #[test]
    fn only_pets_with_the_quirk_do_it() {
        let w = world();
        let mut p = Pet::new("mochi", Traits::default(), (20, 18), 2.0, 300.0, 4);
        for _ in 0..500 {
            assert!(!p.quirk(&w));
        }
    }
}
