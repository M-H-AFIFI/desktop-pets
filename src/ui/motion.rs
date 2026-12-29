//! Things on the Settings pages glide to where they're going instead of
//! jumping there. Whoever draws something asks for its current value and
//! says where it's headed; this remembers how far along everything is.

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

#[derive(Clone, Copy)]
struct Moving {
    at: f32,
    speed: f32,
    /// The last frame it was asked about.
    seen: u32,
}

#[derive(Default)]
pub struct Motion {
    all: HashMap<u64, Moving>,
    dt: f32,
    frame: u32,
    /// Animations are switched off in Windows, so everything goes straight
    /// to its place.
    pub still: bool,
    /// Something was still on its way in this frame.
    pub busy: bool,
}

fn key(of: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    of.hash(&mut h);
    h.finish()
}

impl Motion {
    /// A new frame, `dt` seconds after the last.
    pub fn begin(&mut self, dt: f32) {
        self.dt = dt.clamp(0.0, 0.05);
        self.frame = self.frame.wrapping_add(1);
        self.busy = false;
        if self.frame % 600 == 0 {
            let now = self.frame;
            self.all.retain(|_, m| now.wrapping_sub(m.seen) < 600);
        }
    }

    /// Eases towards `target`. What hasn't been on screen starts there.
    pub fn to(&mut self, what: impl Hash, target: f32) -> f32 {
        self.go(key(what), target, target, 16.0, false)
    }

    /// The same, but it sets off from `start` when it first turns up.
    pub fn from(&mut self, what: impl Hash, start: f32, target: f32) -> f32 {
        self.go(key(what), start, target, 11.0, false)
    }

    /// Goes a touch too far and settles back.
    pub fn spring(&mut self, what: impl Hash, target: f32) -> f32 {
        self.go(key(what), target, target, 0.0, true)
    }

    fn go(&mut self, k: u64, start: f32, target: f32, rate: f32, springy: bool) -> f32 {
        let (now, dt) = (self.frame, self.dt);
        let m = self.all.entry(k).or_insert(Moving { at: start, speed: 0.0, seen: now });
        if now.wrapping_sub(m.seen) > 1 {
            // it's been away, on another page
            *m = Moving { at: start, speed: 0.0, seen: now };
        }
        m.seen = now;
        if self.still {
            m.at = target;
            m.speed = 0.0;
            return target;
        }
        if springy {
            // in small steps, so a slow frame can't make it fly off
            let steps = (dt / 0.008).ceil().max(1.0);
            let h = dt / steps;
            for _ in 0..steps as u32 {
                m.speed += ((target - m.at) * 420.0 - m.speed * 30.0) * h;
                m.at += m.speed * h;
            }
        } else {
            m.at += (target - m.at) * (1.0 - (-dt * rate).exp());
            m.speed = 0.0;
        }
        if (target - m.at).abs() < 0.002 && m.speed.abs() < 0.02 {
            m.at = target;
            m.speed = 0.0;
        } else {
            self.busy = true;
        }
        m.at
    }
}

/// Fast at first, then slower and slower. `p` runs from 0 to 1.
pub fn ease_out(p: f32) -> f32 {
    1.0 - (1.0 - p.clamp(0.0, 1.0)).powi(3)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(m: &mut Motion, frames: usize, f: impl Fn(&mut Motion) -> f32) -> Vec<f32> {
        (0..frames)
            .map(|_| {
                m.begin(1.0 / 60.0);
                f(m)
            })
            .collect()
    }

    #[test]
    fn it_gets_there_and_stops() {
        let mut m = Motion::default();
        run(&mut m, 1, |m| m.to("a", 0.0));
        let path = run(&mut m, 120, |m| m.to("a", 1.0));
        assert!(path[0] > 0.0 && path[0] < 0.5);
        assert!(path.windows(2).all(|w| w[1] >= w[0]));
        assert_eq!(*path.last().unwrap(), 1.0);
        assert!(!m.busy);
    }

    #[test]
    fn a_spring_goes_a_little_too_far() {
        let mut m = Motion::default();
        run(&mut m, 1, |m| m.spring("a", 0.0));
        let path = run(&mut m, 120, |m| m.spring("a", 1.0));
        let most = path.iter().copied().fold(0.0, f32::max);
        assert!(most > 1.0 && most < 1.15, "{most}");
        assert_eq!(*path.last().unwrap(), 1.0);
    }

    #[test]
    fn coming_back_to_a_page_starts_over() {
        let mut m = Motion::default();
        run(&mut m, 30, |m| m.from("a", 0.0, 1.0));
        run(&mut m, 5, |_| 0.0);
        let path = run(&mut m, 1, |m| m.from("a", 0.0, 1.0));
        assert!(path[0] < 0.4);
    }

    #[test]
    fn nothing_moves_when_animations_are_off() {
        let mut m = Motion { still: true, ..Motion::default() };
        run(&mut m, 1, |m| m.to("a", 0.0));
        assert_eq!(run(&mut m, 1, |m| m.spring("a", 1.0)), [1.0]);
        assert!(!m.busy);
    }
}
