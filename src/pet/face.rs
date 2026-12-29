//! What a pet's face is doing while the rest of it stands still: where it's
//! looking, when it blinks and whether its mouth is open.

use super::Mood;
use crate::rng::Rng;

/// How long a blink takes, and how much of either end of it the lids are
/// only half shut for.
const BLINK: f32 = 0.2;
const HALF_SHUT: f32 = 0.045;
/// The eyes go first and the head follows.
const EYES_FIRST: f32 = 0.09;

/// Which way it's looking, as seen in its drawings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Way {
    /// Further the way it's facing already.
    Ahead,
    Behind,
    Up,
}

impl Way {
    /// Its frames in `@glance`: only the eyes, then the head as well.
    fn frame(self, head: bool) -> usize {
        match self {
            Way::Ahead => head as usize,
            Way::Behind => 2 + head as usize,
            Way::Up => 4,
        }
    }

    /// Where something is, `dx` to the right and `up` above the eyes, in
    /// sprite pixels. None when it's straight in front.
    pub(super) fn to(dx: f32, up: f32, facing_right: bool) -> Option<Way> {
        if up > 24.0 && dx.abs() < up * 0.7 {
            return Some(Way::Up);
        }
        if dx.abs() < 9.0 {
            return None;
        }
        Some(if (dx > 0.0) == facing_right { Way::Ahead } else { Way::Behind })
    }
}

pub(super) struct Face {
    /// Counts down through a blink.
    blink: f32,
    blink_in: f32,
    /// Blinks once more straight after this one.
    twice: bool,
    way: Option<Way>,
    /// Seconds since it last turned, and which way it was looking before.
    turned: f32,
    was: Option<Way>,
    /// Seconds left of a look around, or until the next one.
    look: f32,
    /// Seconds left of whatever it's saying, and how far into it.
    saying: f32,
    said: f32,
    heavy: bool,
}

/// How a standing pet should be drawn: an animation, the seconds into it,
/// and a frame when the clock doesn't pick one.
pub(super) type Shown = (&'static str, f32, Option<usize>);

impl Face {
    pub(super) fn new(rng: &mut Rng) -> Face {
        Face {
            blink: 0.0,
            blink_in: rng.range(1.0, 4.0),
            twice: false,
            way: None,
            turned: 10.0,
            was: None,
            look: rng.range(2.0, 6.0),
            saying: 0.0,
            said: 0.0,
            heavy: false,
        }
    }

    /// `caught` is where the thing it's watching is, if anything has caught
    /// its eye; None there means straight ahead. `free` pets have nothing
    /// better to do than look around.
    pub(super) fn step(&mut self, dt: f32, rng: &mut Rng, caught: Option<Option<Way>>, free: bool, mood: Mood) {
        self.blink -= dt;
        self.blink_in -= dt;
        if self.blink <= 0.0 && std::mem::take(&mut self.twice) {
            self.blink = BLINK;
        }
        if self.blink_in <= 0.0 {
            self.blink = BLINK;
            self.twice = rng.chance(0.18);
            self.blink_in = rng.range(2.0, 6.0);
        }

        self.turned += dt;
        self.look -= dt;
        if !free {
            self.turn(None, rng);
        } else if let Some(way) = caught {
            self.turn(way, rng);
            self.look = self.look.max(1.5);
        } else if self.look <= 0.0 {
            let around = self.way.is_none();
            let way = [Way::Ahead, Way::Behind, Way::Behind, Way::Up][rng.range(0.0, 3.99) as usize];
            self.turn(around.then_some(way), rng);
            self.look = if around { rng.range(0.6, 1.7) } else { rng.range(3.0, 9.0) };
        }

        // the lids of a sleepy pet hang for a while before they shut
        self.heavy = mood == Mood::Sleepy && free && self.blink_in < 1.1;

        self.saying -= dt;
        self.said += dt;
    }

    fn turn(&mut self, way: Option<Way>, rng: &mut Rng) {
        if way == self.way {
            return;
        }
        self.was = self.way;
        self.way = way;
        self.turned = 0.0;
        // people blink when they turn their head, and so do pets
        if self.blink <= 0.0 && rng.chance(0.3) {
            self.blink = BLINK;
        }
    }

    /// Opens its mouth for `secs`.
    pub(super) fn say(&mut self, secs: f32) {
        self.saying = secs;
        self.said = 0.0;
    }

    pub(super) fn shut(&self) -> bool {
        self.blink > HALF_SHUT && self.blink < BLINK - HALF_SHUT
    }

    /// What to draw instead of `@idle`, `t` seconds into it.
    pub(super) fn shown(&self, t: f32) -> Shown {
        if self.shut() {
            return ("blink", t, None);
        }
        if self.blink > 0.0 || self.heavy {
            return ("drowsy", t, None);
        }
        if self.saying > 0.0 {
            return ("talk", self.said, None);
        }
        let late = self.turned > EYES_FIRST;
        match (self.way, self.was) {
            (Some(w), _) => ("glance", t, Some(w.frame(late))),
            // on the way back the eyes come round last
            (None, Some(w)) if !late && w != Way::Up => ("glance", t, Some(w.frame(false))),
            _ => ("idle", t, None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn names(f: &mut Face, rng: &mut Rng, secs: f32, caught: Option<Option<Way>>, free: bool) -> Vec<(&'static str, Option<usize>)> {
        let mut seen = Vec::new();
        for _ in 0..(secs / DT) as usize {
            f.step(DT, rng, caught, free, Mood::Content);
            let (a, _, n) = f.shown(0.0);
            if seen.last() != Some(&(a, n)) {
                seen.push((a, n));
            }
        }
        seen
    }

    #[test]
    fn a_blink_goes_half_way_first() {
        let mut rng = Rng::new(3);
        let mut f = Face::new(&mut rng);
        let seen: Vec<&str> = names(&mut f, &mut rng, 8.0, Some(None), true).into_iter().map(|(a, _)| a).collect();
        let shut = seen.iter().position(|&a| a == "blink").expect("it never blinked");
        assert_eq!((seen[shut - 1], seen[shut + 1]), ("drowsy", "drowsy"));
    }

    #[test]
    fn the_eyes_lead_and_the_head_follows() {
        let mut rng = Rng::new(5);
        let mut f = Face::new(&mut rng);
        f.blink_in = 100.0;
        let there = names(&mut f, &mut rng, 0.5, Some(Some(Way::Behind)), true);
        let turns: Vec<_> = there.iter().filter(|(a, _)| *a == "glance").map(|(_, n)| n.unwrap()).collect();
        assert_eq!(turns.last(), Some(&3), "{there:?}");
        assert!(turns.windows(2).all(|w| w[0] <= w[1]), "{there:?}");
        // and it looks straight again once there's nothing to see
        let back = names(&mut f, &mut rng, 0.5, Some(None), true);
        assert_eq!(back.last(), Some(&("idle", None)), "{back:?}");
    }

    #[test]
    fn knows_which_way_to_look() {
        assert_eq!(Way::to(60.0, 0.0, true), Some(Way::Ahead));
        assert_eq!(Way::to(60.0, 0.0, false), Some(Way::Behind));
        assert_eq!(Way::to(-60.0, 10.0, false), Some(Way::Ahead));
        assert_eq!(Way::to(10.0, 80.0, false), Some(Way::Up));
        assert_eq!(Way::to(3.0, 0.0, false), None);
    }

    #[test]
    fn a_busy_pet_keeps_its_eyes_on_its_work() {
        let mut rng = Rng::new(9);
        let mut f = Face::new(&mut rng);
        let seen = names(&mut f, &mut rng, 40.0, None, false);
        assert!(seen.iter().all(|(a, _)| *a != "glance"), "{seen:?}");
        // left alone it looks around now and then, but mostly just stands there
        let mut looking = 0;
        for _ in 0..(120.0 / DT) as usize {
            f.step(DT, &mut rng, None, true, Mood::Content);
            looking += (f.shown(0.0).0 == "glance") as usize;
        }
        let share = looking as f32 * DT / 120.0;
        assert!((0.05..0.35).contains(&share), "looking around {share} of the time");
    }

    #[test]
    fn the_mouth_moves_while_it_speaks() {
        let mut rng = Rng::new(2);
        let mut f = Face::new(&mut rng);
        f.blink_in = 100.0;
        f.say(0.4);
        assert_eq!(names(&mut f, &mut rng, 0.3, Some(None), true), [("talk", None)]);
        assert_eq!(names(&mut f, &mut rng, 0.5, Some(None), true).last(), Some(&("idle", None)));
    }
}
