//! How a butterfly gets about: it settles on things. Your cursor if you
//! leave it alone for a bit, the top of a window, or another pet's head. It
//! rides along with whatever it's sitting on, and is off again as soon as
//! that moves too fast.

use super::*;

/// What it's sitting on, or on its way to.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(super) enum Perch {
    #[default]
    Ground,
    Cursor,
    /// This far along the window's edge.
    Window(f32),
    Head,
}

/// How long the cursor has to stay put before it's worth landing on.
const CURSOR_STILL: f32 = 3.5;
/// Faster than this, in sprite pixels a second, and it lets go.
const HOLD_ON: f32 = 260.0;
/// How fast it flies, in walks.
const FLYING: f32 = 2.4;

impl Pet {
    /// Somewhere to sit, if there's anywhere good. False if not.
    pub(super) fn settle(&mut self, w: &World) -> bool {
        if !self.traits.flutters || self.y > 0.0 {
            return false;
        }
        let s = w.scale;
        let cursor_near = w.cursor.0 > w.left && w.cursor.0 < w.right && w.cursor.1 > 20.0 * s && w.cursor.1 < 420.0 * s;
        let pick = self.rng.f();
        let to = if w.playful && self.cursor_still > CURSOR_STILL && cursor_near && pick < 0.45 {
            Perch::Cursor
        } else if w.friend.is_some() && pick < 0.75 {
            Perch::Head
        } else if let Some(l) = w.ledge {
            let half = self.width(s) / 2.0;
            Perch::Window(self.rng.range(half, (l.right - l.left - half).max(half + 1.0)))
        } else {
            return false;
        };
        self.fly_to(to);
        true
    }

    pub(super) fn fly_to(&mut self, to: Perch) {
        self.perch = to;
        self.set(State::Flit, f32::INFINITY);
        self.say(Sound::Flutter);
    }

    /// Where that is right now. Gone if it isn't there anymore.
    fn perch_at(&self, w: &World) -> Option<(f32, f32)> {
        let s = w.scale;
        match self.perch {
            Perch::Ground => Some((self.target_x, 0.0)),
            // just above the tip, so it's never between you and what you
            // want to click
            Perch::Cursor => (w.cursor.1 > 0.0).then_some((w.cursor.0, w.cursor.1 + 1.0 * s)),
            Perch::Window(along) => w.ledge.filter(|l| l.left + along < l.right).map(|l| (l.left + along, l.height)),
            Perch::Head => w.friend.map(|(x, top)| (x, top - 2.0 * s)),
        }
    }

    pub(super) fn sitting_on_something(&self) -> bool {
        self.state == State::Flit && self.step == 1
    }

    pub(super) fn flit_physics(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        let Some((x, y)) = self.perch_at(w) else {
            self.take_off(w);
            return;
        };
        if self.step == 1 {
            let went = ((x - self.x).powi(2) + (y - self.y).powi(2)).sqrt();
            if dt > 0.0 && went / dt > HOLD_ON * s {
                self.startled_off(w);
                return;
            }
            (self.x, self.y) = (x, y);
            return;
        }
        let (dx, dy) = (x - self.x, y - self.y);
        let far = (dx * dx + dy * dy).sqrt();
        // slows down for the last bit, as if it wasn't sure
        let speed = self.traits.speed * FLYING * s * (far / (18.0 * s)).clamp(0.35, 1.0);
        if dx.abs() > 2.0 * s {
            self.facing_right = dx > 0.0;
        }
        if far <= speed * dt || far < 0.5 * s {
            (self.x, self.y) = (x, y.max(0.0));
            self.touch_down();
            return;
        }
        // never in a straight line
        let weave = (self.t * 5.3 + self.breath).sin() * 14.0 * s * (far / (40.0 * s)).min(1.0);
        self.x += (dx / far * speed - dy / far * weave) * dt;
        self.y = (self.y + (dy / far * speed + dx / far * weave) * dt).max(0.0);
        let half = self.width(s) / 2.0;
        self.x = self.x.clamp(w.left + half, (w.right - half).max(w.left + half));
    }

    fn touch_down(&mut self) {
        if self.perch == Perch::Ground {
            self.y = 0.0;
            let len = self.rng.range(1.0, 3.0);
            self.set(State::Idle, len);
            return;
        }
        self.step = 1;
        self.step_t = self.state_t;
        self.state_len = self.state_t + self.rng.range(9.0, 24.0);
        self.squash(0.12);
        if self.perch == Perch::Head {
            let s = self.scale;
            self.heart(s);
        }
    }

    /// Time to go back down.
    fn take_off(&mut self, w: &World) {
        let s = w.scale;
        let half = self.width(s) / 2.0;
        let away = self.rng.range(-90.0, 90.0) * s;
        self.target_x = (self.x + away).clamp(w.left + half, (w.right - half).max(w.left + half));
        self.perch = Perch::Ground;
        self.step = 0;
        self.step_t = self.state_t;
    }

    fn startled_off(&mut self, w: &World) {
        self.say(Sound::Flutter);
        self.take_off(w);
    }

    pub(super) fn flit_step(&mut self, w: &World) {
        if self.step == 1 && self.state_t >= self.state_len {
            self.take_off(w);
        }
        // flown about for long enough without finding it
        if self.step == 0 && self.in_step() > 20.0 {
            if self.perch == Perch::Ground {
                self.y = 0.0;
                self.set(State::Idle, 1.0);
            } else {
                self.take_off(w);
            }
        }
    }

    pub(super) fn flit_anim(&self) -> &'static str {
        if self.step == 1 {
            "perch"
        } else {
            "walk"
        }
    }

    /// Whether something small could sit on its head, and how high up that is.
    pub fn head(&self) -> Option<f32> {
        let steady = !matches!(
            self.state,
            State::Drag
                | State::Fall
                | State::Peek
                | State::Zoomies
                | State::Chase
                | State::Dash
                | State::Roll
                | State::Flit
                | State::Trick
                | State::Rope
        );
        let on_foot = !self.traits.flies && !self.traits.float;
        (steady && on_foot).then(|| self.y + self.height(self.scale))
    }
}

/// What passes between the pets from one step to the next.
#[derive(Default)]
pub struct Crowd {
    /// Where everyone's head is on the screen, for the ones that stand still
    /// enough to be sat on.
    heads: Vec<Option<(f32, f32)>>,
    /// Who's standing where: the middle, half the width and the floor.
    feet: Vec<Option<(f32, f32, f32)>>,
    /// Somebody heavy came down here: where, and on which floor.
    thud: Option<(f32, f32)>,
    /// Things that happened on the PC and haven't been mentioned yet.
    news: Vec<News>,
    news_t: f32,
    telling: Option<(News, usize)>,
}

/// Seconds between two pieces of news.
const NEWS_EVERY: f32 = 5.0;

impl Crowd {
    /// `pets` is everyone and the height of the floor they're on.
    pub fn gather<'a>(&mut self, pets: impl Iterator<Item = (&'a mut Pet, f32)>, dt: f32, rng: &mut Rng) {
        self.heads.clear();
        self.feet.clear();
        self.thud = None;
        self.telling = None;
        self.news_t -= dt;
        let next = (self.news_t <= 0.0 && !self.news.is_empty()).then(|| self.news.remove(0));
        // whoever cares most tells you, and otherwise anyone who's free
        let (mut who, mut best) = (None, -1.0);
        for (i, (p, floor)) in pets.enumerate() {
            self.heads.push(p.head().map(|h| (p.x, floor - h)));
            self.feet.push(p.head().map(|_| (p.x, p.width(p.scale) / 2.0, floor)));
            if std::mem::take(&mut p.thud) {
                self.thud = Some((p.x, floor));
            }
            if let Some(news) = next {
                let score = p.cares_about(news) + rng.f();
                if score > best {
                    (who, best) = (Some(i), score);
                }
            }
        }
        if let (Some(news), Some(i)) = (next, who) {
            self.telling = Some((news, i));
            self.news_t = NEWS_EVERY;
        }
    }

    pub fn hear(&mut self, news: News) {
        // a USB stick going in and out ten times is one piece of news
        if !self.news.contains(&news) && self.news.len() < 4 {
            self.news.push(news);
        }
    }

    pub fn news(&self, i: usize) -> Option<(News, bool)> {
        self.telling.map(|(n, who)| (n, who == i))
    }

    /// The nearest head to `x`, as seen from the floor of pet `i`.
    pub fn friend(&self, i: usize, x: f32, floor: f32, scale: f32) -> Option<(f32, f32)> {
        let near = |h: &(f32, f32)| (h.0 - x).abs();
        (self.heads.iter().enumerate())
            .filter(|(j, _)| *j != i)
            .filter_map(|(_, h)| *h)
            .filter(|h| near(h) < 320.0 * scale && (floor - h.1) > 0.0 && (floor - h.1) < 320.0 * scale)
            .min_by(|a, b| near(a).total_cmp(&near(b)))
            .map(|(hx, top)| (hx, floor - top))
    }

    /// Somebody standing where pet `i` is, close enough to hide half of it:
    /// how far away the two would have to be, counted from the other one.
    pub fn crush(&self, i: usize) -> Option<(f32, f32)> {
        let (x, half, floor) = (*self.feet.get(i)?)?;
        (self.feet.iter().enumerate())
            .filter(|(j, _)| *j != i)
            .filter_map(|(_, f)| *f)
            .filter(|&(ox, other, f)| f == floor && (ox - x).abs() < (half + other) * 0.6)
            .min_by(|a, b| (a.0 - x).abs().total_cmp(&(b.0 - x).abs()))
            .map(|(ox, other, _)| (ox, (half + other) * 1.1))
    }

    pub fn thud(&self, floor: f32) -> Option<f32> {
        self.thud.filter(|(_, f)| *f == floor).map(|(x, _)| x)
    }
}

/// Somewhere between `lo` and `hi` for a new arrival, away from the others.
pub fn free_spot(taken: &[f32], lo: f32, hi: f32, rng: &mut Rng) -> f32 {
    let room = |x: f32| taken.iter().map(|t| (t - x).abs()).fold(f32::MAX, f32::min);
    let mut best = rng.range(lo, hi);
    for _ in 0..if taken.is_empty() { 0 } else { 6 } {
        let x = rng.range(lo, hi);
        if room(x) > room(best) {
            best = x;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn butterfly() -> Pet {
        let traits = Traits { flies: true, flutters: true, speed: 26.0, ..Traits::default() };
        let mut p = Pet::new("winkle", traits, (24, 18), 2.0, 600.0, 8);
        p.set(State::Idle, 0.0);
        p
    }

    /// Runs until it's sitting on something, and says how long that took.
    fn until_sitting(p: &mut Pet, w: &World) -> f32 {
        for i in 0..30 * 40 {
            p.tick(w);
            if p.sitting_on_something() {
                return i as f32 / 30.0;
            }
        }
        panic!("never sat down: {:?} at {},{}", p.perch, p.x, p.y);
    }

    #[test]
    fn it_sits_on_the_cursor_and_rides_along() {
        let mut p = butterfly();
        let mut w = World { cursor: (800.0, 400.0), ..World::quiet() };
        p.tick(&w);
        p.fly_to(Perch::Cursor);
        assert!(until_sitting(&mut p, &w) < 20.0);
        assert_eq!((p.x, p.y), (800.0, 403.0), "right above the tip");
        assert_eq!(p.pose().anim, "perch");
        w.cursor = (806.0, 402.0);
        w.cursor_moved = 6.0;
        p.tick(&w);
        assert_eq!((p.x, p.y), (806.0, 405.0));
        // and off with a fright
        w.cursor = (1200.0, 700.0);
        w.cursor_moved = 500.0;
        p.tick(&w);
        assert!(!p.sitting_on_something());
        for _ in 0..30 * 30 {
            p.tick(&w);
            assert!(p.y >= 0.0);
        }
    }

    #[test]
    fn it_never_covers_what_you_point_at() {
        let mut p = butterfly();
        let w = World { cursor: (800.0, 400.0), ..World::quiet() };
        p.tick(&w);
        p.fly_to(Perch::Cursor);
        until_sitting(&mut p, &w);
        for _ in 0..60 {
            p.tick(&w);
            if p.sitting_on_something() {
                let pose = p.pose();
                assert!(pose.y >= w.cursor.1, "its feet are at {}, the tip at {}", pose.y, w.cursor.1);
            }
        }
    }

    #[test]
    fn it_sits_on_a_window_until_the_window_goes() {
        let mut p = butterfly();
        let ledge = Ledge { left: 300.0, right: 1100.0, height: 500.0 };
        let open = World { ledge: Some(ledge), ..World::quiet() };
        p.tick(&open);
        p.fly_to(Perch::Window(200.0));
        until_sitting(&mut p, &open);
        assert_eq!((p.x, p.y), (500.0, 500.0));
        p.tick(&World::quiet());
        assert!(!p.sitting_on_something());
        for _ in 0..30 * 40 {
            p.tick(&World::quiet());
        }
        assert_eq!(p.y, 0.0, "back on the taskbar");
    }

    #[test]
    fn it_goes_for_whoever_sits_still() {
        let mut p = butterfly();
        let w = World { friend: Some((700.0, 54.0)), ..World::quiet() };
        let mut sat = false;
        for _ in 0..30 * 120 {
            p.tick(&w);
            sat |= p.sitting_on_something() && p.perch == Perch::Head;
        }
        assert!(sat);
    }

    #[test]
    fn nobody_stands_in_front_of_somebody_for_long() {
        let traits = || Traits { speed: 20.0, ..Traits::default() };
        let mut pets: Vec<Pet> = (0..4).map(|i| Pet::new("mochi", traits(), (20, 18), 2.0, 700.0 + i as f32, i)).collect();
        let (mut c, mut rng) = (Crowd::default(), Rng::new(5));
        // staying put otherwise, so that any step is one to make room
        let quiet = World { wander: false, play_alone: false, ..World::quiet() };
        for _ in 0..30 * 60 {
            c.gather(pets.iter_mut().map(|p| (p, 1000.0)), 1.0 / 30.0, &mut rng);
            for (i, p) in pets.iter_mut().enumerate() {
                p.tick(&World { crush: c.crush(i), ..quiet });
            }
        }
        let mut xs: Vec<f32> = pets.iter().map(|p| p.x).collect();
        xs.sort_by(f32::total_cmp);
        let w = pets[0].width(pets[0].scale);
        assert!(xs.windows(2).all(|x| x[1] - x[0] > w * 0.55), "{xs:?} are {w} wide");
    }

    #[test]
    fn nobody_nods_off_on_top_of_somebody() {
        let nap = |crush| {
            let sleepy = Traits { sleepiness: 1.0, flies: true, ..Traits::default() };
            let mut p = Pet::new("mochi", sleepy, (20, 18), 2.0, 700.0, 4);
            let w = World { wander: false, play_alone: false, crush, ..World::quiet() };
            (0..30 * 120).any(|_| {
                p.tick(&w);
                p.asleep()
            })
        };
        assert!(nap(None));
        assert!(!nap(Some((705.0, 60.0))));
    }

    #[test]
    fn a_new_arrival_finds_some_room() {
        let mut rng = Rng::new(11);
        let taken = [300.0, 420.0, 900.0];
        let near = |x: f32| taken.iter().map(|t| (t - x).abs()).fold(f32::MAX, f32::min);
        let mean = (0..200).map(|_| near(free_spot(&taken, 200.0, 1600.0, &mut rng))).sum::<f32>() / 200.0;
        assert!(mean > 300.0, "{mean}");
        assert!((200.0..=1600.0).contains(&free_spot(&[], 200.0, 1600.0, &mut rng)));
    }

    #[test]
    fn a_crowd_knows_who_is_near_and_who_tells_the_news() {
        let mut rng = Rng::new(3);
        let love = Some((own::Cue::Pc(News::UsbIn), own::Act { secs: 2.0, motion: own::Motion::Hop, sound: None, fx: None }));
        let mut pets = [
            butterfly(),
            Pet::new("mochi", Traits::default(), (20, 18), 2.0, 700.0, 1),
            Pet::new("pip", Traits { love, ..Traits::default() }, (20, 18), 2.0, 900.0, 2),
        ];
        for p in &mut pets {
            p.tick(&World::quiet());
        }
        let mut c = Crowd::default();
        c.hear(News::UsbIn);
        c.hear(News::UsbIn);
        c.hear(News::Online);
        pets[2].thud = true;
        c.gather(pets.iter_mut().map(|p| (p, 1000.0)), 0.1, &mut rng);
        let (x, top) = c.friend(0, 600.0, 1000.0, 3.0).unwrap();
        assert!((x - pets[1].x).abs() < 0.1 && top == 54.0, "{x} {top}");
        assert_eq!(c.friend(1, 700.0, 1000.0, 3.0).map(|f| f.0), Some(pets[2].x), "not the butterfly");
        assert_eq!(c.thud(1000.0), Some(pets[2].x));
        assert_eq!(c.thud(500.0), None);
        assert_eq!(c.news(2), Some((News::UsbIn, true)));
        assert_eq!(c.news(0), Some((News::UsbIn, false)));
        c.gather(pets.iter_mut().map(|p| (p, 1000.0)), 0.1, &mut rng);
        assert_eq!((c.news(2), c.thud(1000.0)), (None, None), "one thing at a time");
        c.gather(pets.iter_mut().map(|p| (p, 1000.0)), 6.0, &mut rng);
        assert_eq!(c.news(0).map(|n| n.0), Some(News::Online));
        c.gather(pets.iter_mut().map(|p| (p, 1000.0)), 6.0, &mut rng);
        assert_eq!(c.news(0), None);
    }
}
