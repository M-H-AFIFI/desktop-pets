//! What your hands do to a pet, past a plain click: hugs, a good shake, a
//! throw, a snack, and the cursor held just out of reach over its head.

use super::*;

/// Everyone has a favourite: what the pet file calls it, its drawing in
/// `fx.pet`, and how to say it.
const SNACKS: [(&str, &str, &str); 25] = [
    ("cookie", "snack_cookie", "cookies"),
    ("fish", "snack_fish", "fish"),
    ("bone", "snack_bone", "bones"),
    ("shrimp", "snack_shrimp", "shrimp"),
    ("battery", "snack_battery", "fresh batteries"),
    ("chili", "snack_chili", "hot chillies"),
    ("bug", "snack_bug", "flies"),
    ("carrot", "snack_carrot", "carrots"),
    ("bamboo", "snack_bamboo", "bamboo"),
    ("berries", "snack_berries", "berries"),
    ("seed", "snack_seed", "sunflower seeds"),
    ("mushroom", "snack_mushroom", "mushrooms"),
    ("leaf", "snack_leaf", "crunchy leaves"),
    ("jam", "snack_jam", "strawberry jam"),
    ("candy", "snack_candy", "sweets"),
    ("banana", "snack_banana", "bananas"),
    ("drop", "snack_drop", "raindrops"),
    ("honey", "snack_honey", "honey"),
    ("cheese", "snack_cheese", "cheese"),
    ("orange", "snack_orange", "oranges"),
    ("cake", "snack_cake", "strawberry cake"),
    ("bread", "snack_bread", "warm bread"),
    ("dango", "snack_dango", "dango"),
    ("pickle", "snack_pickle", "pickles"),
    ("nectar", "snack_nectar", "nectar"),
];

/// What it would like when you give it a treat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Snack(u8);

impl Snack {
    pub fn from_key(key: &str) -> Option<Snack> {
        SNACKS.iter().position(|s| s.0 == key).map(|i| Snack(i as u8))
    }

    pub fn anim(self) -> &'static str {
        SNACKS[self.0 as usize].1
    }

    /// As in "Loves carrots".
    pub fn plural(self) -> &'static str {
        SNACKS[self.0 as usize].2
    }
}

/// Seconds a treat takes, from the moment you give it to the last crumb.
pub(super) const TREAT: f32 = 1.4;
/// Seconds of that before it's caught.
const CATCH: f32 = 0.42;
/// How long to press before it's a hug and not a click.
const HUG_AFTER: f32 = 0.5;
/// Changes of direction in a row that count as a shake.
const SHAKEN: f32 = 5.0;

impl Pet {
    pub fn snack(&self) -> Snack {
        self.traits.snack.unwrap_or_default()
    }

    /// You're holding the button down on it without moving. Call this every
    /// step while that lasts.
    pub fn hold(&mut self, dt: f32) {
        let before = self.held;
        self.held += dt;
        if self.held < HUG_AFTER || self.busy() {
            return;
        }
        let s = self.scale;
        // a heart to begin with, and another every so often
        let beats = |t: f32| ((t - HUG_AFTER).max(-0.01) / 0.8).floor();
        if before < HUG_AFTER || beats(before) != beats(self.held) {
            self.attention();
            self.with_you = 4.0;
            self.heart(s);
            self.happiness = (self.happiness + 2.0).min(100.0);
            self.grump = (self.grump - 0.3).max(0.0);
        }
        if before < HUG_AFTER {
            self.tally.pats += 1;
            self.say(Sound::Coo);
            self.squash(0.2);
        }
        // whatever it was doing can wait, unless it's asleep or helping you
        if self.y <= 0.0 && (self.can_play() || matches!(self.state, State::Giggle | State::Sit | State::Look)) {
            if self.state != State::Happy {
                self.set(State::Happy, 1.0);
            }
            self.state_len = self.state_t + 0.5;
        }
    }

    /// You let go of the button. True if that was a hug, so it isn't a click
    /// as well.
    pub fn let_go(&mut self) -> bool {
        std::mem::take(&mut self.held) >= HUG_AFTER
    }

    /// Being squeezed right now, 0 to 1.
    pub(super) fn hugged(&self) -> f32 {
        ((self.held - HUG_AFTER) * 5.0).clamp(0.0, 1.0)
    }

    /// Keeps count of how often it changes direction in your hand.
    pub(super) fn shaken_about(&mut self, vx: f32, dt: f32) {
        self.shake = (self.shake - dt * 2.2).max(0.0);
        if vx.abs() > 130.0 * self.scale && vx.signum() != self.shake_dir {
            self.shake_dir = vx.signum();
            self.shake += 1.0;
            if self.shake >= SHAKEN && !self.woozy {
                self.woozy = true;
                let cross = self.grump > 0.5;
                self.say(if cross { Sound::Huff } else { Sound::Giggle });
                self.spawn(FxKind::Dizzy, 0.0, 2.0 * self.scale, 0.0, 0.0, 2.0);
            }
        }
    }

    /// Let go with some speed. Lively pets make the most of it.
    pub(super) fn thrown(&mut self) {
        let fast = self.drag_vx.abs() / self.scale.max(0.1);
        (self.tumble, self.spin) = (0.0, 0.0);
        if fast < 110.0 || self.traits.flies || self.traits.float {
            return;
        }
        // as many turns as there's time for, so it lands on its feet
        let g = self.gravity() * self.scale;
        let air = (self.vy + (self.vy * self.vy + 2.0 * g * self.y).sqrt()) / g;
        let turns = (air / 0.65).round();
        self.spin = self.drag_vx.signum() * turns * std::f32::consts::TAU / air.max(0.1);
        if self.grump < 0.6 && self.traits.energy > 0.4 && self.dropped_from <= FALL_WHISTLE {
            self.say(Sound::Giggle);
        }
    }

    /// It comes down from a little way up and lands in its paws, just under
    /// its nose.
    pub(super) fn drop_snack(&mut self, s: f32) {
        let (from, to) = (14.0 * s, -0.72 * self.height(s));
        self.spawn(FxKind::Snack(self.snack()), 0.0, from, 0.0, (to - from) / CATCH, TREAT);
    }

    /// The treat you gave it, on its way down and then on its way in.
    pub(super) fn eat(&mut self, dt: f32) {
        let s = self.scale;
        if self.treat_t <= 0.0 && self.treat_t <= -dt {
            return;
        }
        let before = TREAT - self.treat_t - dt;
        let now = TREAT - self.treat_t;
        if before < CATCH && now >= CATCH {
            let snack = self.snack();
            if let Some(f) = self.fx.iter_mut().find(|f| f.kind == FxKind::Snack(snack)) {
                f.vy = 0.0;
            }
            self.squash(0.2);
            self.face.say(TREAT - CATCH);
            self.say(Sound::Munch);
        }
        if self.treat_t > 0.0 {
            return;
        }
        self.happiness = (self.happiness + 15.0).min(100.0);
        for _ in 0..3 {
            self.heart(s);
        }
        if !matches!(self.state, State::Work | State::Waiting | State::Drag | State::Fall | State::Peek) {
            self.squash(-0.3);
            self.set(State::Happy, 1.6);
            // gobbled it a bit fast
            if self.rng.chance(0.3) {
                self.hiccups = 3;
            }
        }
    }

    /// Hold the cursor still just over its head and it jumps up to boop it.
    pub(super) fn reach_up(&mut self, w: &World) {
        let s = w.scale;
        self.reach_cooldown -= w.dt;
        let gap = w.cursor.1 - self.height(s);
        if let Some(goal) = self.reaching {
            let missed = self.y <= 0.0 || (w.cursor.0 - self.x).abs() > 14.0 * s;
            if missed {
                self.reaching = None;
            } else if self.y >= goal {
                self.reaching = None;
                self.vy = self.vy.min(0.0);
                self.with_you = 4.0;
                self.tally.pats += 1;
                self.attention();
                self.heart(s);
                self.spawn(FxKind::Sparkle, 5.0 * s, 1.0 * s, 8.0 * s, 4.0 * s, 0.7);
                self.say(Sound::Boop);
                self.squash(0.3);
                self.happiness = (self.happiness + 3.0).min(100.0);
            }
            return;
        }
        let ready = w.playful
            && !w.hovered
            && self.reach_cooldown <= 0.0
            && self.y <= 0.0
            && matches!(self.state, State::Idle | State::Fidget)
            && self.traits.shyness < 0.5
            && !self.traits.flies
            && !self.traits.float;
        let there = (w.cursor.0 - self.x).abs() < 9.0 * s && gap > 3.0 * s && gap < 26.0 * s;
        if !ready || !there || !(0.9..4.0).contains(&self.cursor_still) {
            return;
        }
        self.reach_cooldown = self.rng.range(7.0, 14.0);
        self.reaching = Some(gap);
        self.vy = (2.0 * self.gravity() * s * gap).sqrt() * 1.04;
        self.y = 0.01;
        self.squash(-0.3);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: f32 = 3.0;

    fn world() -> World {
        World { scale: S, playful: true, cursor: (5000.0, 0.0), ..World::quiet() }
    }

    fn pet() -> Pet {
        let mut p = Pet::new("test", Traits { energy: 0.8, ..Traits::default() }, (20, 18), 1.0, 900.0, 7);
        p.tick(&World { dt: 0.001, ..world() });
        p
    }

    fn run(p: &mut Pet, w: &World, secs: f32) {
        for _ in 0..(secs / w.dt) as usize {
            p.tick(w);
        }
    }

    fn hearts(p: &Pet) -> usize {
        p.fx.iter().filter(|f| f.kind == FxKind::Heart).count()
    }

    #[test]
    fn a_long_press_is_a_hug_and_a_short_one_isnt() {
        let (mut p, w) = (pet(), world());
        for _ in 0..6 {
            p.hold(w.dt);
            p.tick(&w);
        }
        assert!(!p.let_go(), "that was a click");
        assert_eq!(hearts(&p), 0);
        let before = p.happiness;
        for _ in 0..60 {
            p.hold(w.dt);
            p.tick(&w);
        }
        assert_eq!(p.state, State::Happy);
        assert!(hearts(&p) > 0 && p.happiness > before + 3.0);
        assert!(p.pose().sx > 1.02, "it should look squeezed");
        assert!(p.let_go());
        assert!(!p.let_go(), "one hug is one hug");
        run(&mut p, &w, 2.0);
        assert_ne!(p.state, State::Happy);
    }

    #[test]
    fn hugging_a_sleeping_pet_doesnt_wake_it() {
        let (mut p, w) = (pet(), world());
        p.set(State::Sleep, 100.0);
        for _ in 0..60 {
            p.hold(w.dt);
            p.tick(&w);
        }
        assert_eq!(p.state, State::Sleep);
        assert!(hearts(&p) > 0);
    }

    #[test]
    fn a_shaken_pet_lands_seeing_stars() {
        let shake = |swings: usize| {
            let (mut p, w) = (pet(), world());
            p.start_drag((900.0, 10.0));
            for i in 0..swings {
                let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
                for k in 1..=4 {
                    p.drag_to((900.0 + dir * k as f32 * 25.0 - dir * 50.0, 30.0), w.dt);
                    p.tick(&w);
                }
            }
            p.drag_vx = 0.0;
            p.end_drag();
            run(&mut p, &w, 0.6);
            p.state == State::Dizzy
        };
        assert!(shake(12), "that was a proper shake");
        assert!(!shake(2), "that was only carrying");
    }

    #[test]
    fn a_throw_turns_it_over_and_it_lands_the_right_way_up() {
        let (mut p, w) = (pet(), world());
        p.start_drag((900.0, 10.0));
        p.drag_to((900.0, 260.0), w.dt);
        p.drag_vx = 900.0;
        p.end_drag();
        let mut most = 0.0f32;
        for _ in 0..200 {
            p.tick(&w);
            most = most.max(p.pose().tilt.abs());
            if p.y <= 0.0 {
                assert!(p.pose().tilt.abs() < 0.5);
            }
        }
        assert!(most > 2.0, "it never went over: {most}");
    }

    #[test]
    fn it_jumps_to_boop_a_cursor_held_over_its_head() {
        for up in [6.0, 14.0, 24.0] {
            let mut p = pet();
            let w = World { cursor: (p.x + 5.0, p.height(S) + up * S), ..world() };
            p.set(State::Idle, 60.0);
            let (mut booped, mut top) = (false, 0.0f32);
            for _ in 0..90 {
                p.tick(&w);
                top = top.max(p.y);
                booped |= p.sounds.drain(..).any(|s| s == Sound::Boop);
            }
            assert!(booped, "never reached {up}");
            assert!(top < (up + 6.0) * S, "jumped to {top} for {up}");
        }
        let mut p = pet();
        let w = World { cursor: (p.x, p.height(S) + 60.0 * S), ..world() };
        p.set(State::Idle, 3.0);
        run(&mut p, &w, 2.5);
        assert!(p.y <= 0.0, "that's far too high to try");
    }

    #[test]
    fn everyone_has_a_favourite_and_a_picture_of_it() {
        let fx = crate::sprite::load_effects();
        for (i, s) in SNACKS.iter().enumerate() {
            assert!(fx.has(s.1), "{} isn't drawn", s.1);
            assert_eq!(fx.anim(s.1).frames.len(), 3);
            assert_eq!(Snack::from_key(s.0), Some(Snack(i as u8)));
        }
        for s in crate::sprite::load_built_in() {
            assert!(s.traits.snack.is_some(), "{} will eat anything", s.id);
        }
    }
}
