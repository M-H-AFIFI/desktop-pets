//! The things only one pet does. Each has a move of its own, for when it's
//! in the mood or you double-click it, and one thing on the PC it can't
//! resist: an app you open, a USB stick, the dark.
//!
//! Both are drawn in the pet file, as `@own` and `@love`, and a line there
//! says what goes with them:
//!
//! ```text
//! own = 3 spin giggle star
//! love = usb_in 4 hop cheer heart
//! ```
//!
//! Seconds, how it moves, then a sound and an effect if it wants them.

use super::*;

/// How the whole pet moves while the drawing plays.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Motion {
    /// The drawing says it all.
    #[default]
    Still,
    Hop,
    Sway,
    /// Round and round on the spot.
    Spin,
    Shake,
    /// Up off the ground and slowly back.
    Rise,
    /// Off along the taskbar.
    Dart,
    /// Head over heels.
    Flip,
}

impl Motion {
    fn from_key(k: &str) -> Option<Motion> {
        Some(match k {
            "still" => Motion::Still,
            "hop" => Motion::Hop,
            "sway" => Motion::Sway,
            "spin" => Motion::Spin,
            "shake" => Motion::Shake,
            "rise" => Motion::Rise,
            "dart" => Motion::Dart,
            "flip" => Motion::Flip,
            _ => return None,
        })
    }
}

/// One of these moves.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Act {
    pub secs: f32,
    pub motion: Motion,
    pub sound: Option<Sound>,
    pub fx: Option<FxKind>,
}

impl Act {
    pub fn parse(words: &[&str]) -> Option<Act> {
        let secs: f32 = words.first()?.parse().ok()?;
        let mut act = Act { secs: secs.clamp(0.5, 20.0), motion: Motion::Still, sound: None, fx: None };
        for w in &words[1..] {
            if let Some(m) = Motion::from_key(w) {
                act.motion = m;
            } else if let Some(s) = Sound::from_key(w) {
                act.sound = Some(s);
            } else {
                act.fx = Some(FxKind::from_key(w)?);
            }
        }
        Some(act)
    }
}

/// What a pet can't resist.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cue {
    /// You opened this kind of app.
    App(Scene),
    /// This happened on the PC.
    Pc(News),
    /// It got dark.
    Dark,
}

impl Cue {
    pub fn from_key(k: &str) -> Option<Cue> {
        if k == "dark" {
            return Some(Cue::Dark);
        }
        let pc = News::ALL.into_iter().find(|n| n.key() == k).map(Cue::Pc);
        pc.or_else(|| Scene::from_key(k).map(Cue::App))
    }
}

impl Pet {
    /// Its own move. False if it hasn't got one.
    pub(super) fn start_own(&mut self) -> bool {
        let Some(act) = self.traits.own else { return false };
        self.start_act(act, State::Own);
        true
    }

    /// The thing it can't resist just happened.
    pub(super) fn start_love(&mut self) {
        if let Some((_, act)) = self.traits.love {
            self.start_act(act, State::Love);
            self.happiness = (self.happiness + 4.0).min(100.0);
        }
    }

    /// Straight to its own move, or to what it does when it's in love.
    #[cfg(test)]
    pub fn show(&mut self, own: bool) {
        if own {
            self.start_own();
        } else {
            self.start_love();
        }
    }

    fn start_act(&mut self, act: Act, state: State) {
        self.fx.retain(|f| f.kind != FxKind::Z);
        if let Some(s) = act.sound {
            self.say(s);
        }
        self.squash(-0.15);
        self.react_t = 0.25;
        self.set(state, act.secs);
    }

    fn act(&self) -> Option<Act> {
        match self.state {
            State::Own => self.traits.own,
            State::Love => self.traits.love.map(|(_, a)| a),
            _ => None,
        }
    }

    pub(super) fn act_step(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        let Some(act) = self.act() else {
            self.set(State::Idle, 1.0);
            return;
        };
        self.react_t -= dt;
        if let (Some(fx), true) = (act.fx, self.react_t <= 0.0) {
            self.react_t = self.rng.range(0.5, 0.9);
            let x = self.rng.range(-6.0, 6.0) * s;
            let (up, life) = if fx == FxKind::Puff { (3.0, 0.4) } else { (9.0, 1.1) };
            let y = if fx == FxKind::Puff { -self.height(s) + s } else { 2.0 * s };
            self.spawn(fx, x, y, x * 0.4, up * s, life);
        }
        if act.motion == Motion::Dart {
            let (lo, hi) = self.bounds(w);
            let dir = if self.facing_right { 1.0 } else { -1.0 };
            // off it goes, and slower towards the end
            let k = 1.0 - (self.state_t / self.state_len).min(1.0);
            self.x += dir * self.traits.speed.max(18.0) * 2.6 * k * s * dt;
            if self.x <= lo || self.x >= hi {
                self.x = self.x.clamp(lo, hi);
                self.facing_right = !self.facing_right;
            }
        }
        if self.state_t >= self.state_len {
            self.happiness = (self.happiness + 2.0).min(100.0);
            self.set(State::Happy, 0.8);
        }
    }

    /// Where the move takes it right now: across, up, how wide, and how far
    /// round. In sprite pixels and radians.
    pub(super) fn act_pose(&self) -> (f32, f32, f32, f32) {
        let Some(act) = self.act() else { return (0.0, 0.0, 1.0, 0.0) };
        let (t, k) = (self.state_t, (self.state_t / self.state_len.max(0.1)).clamp(0.0, 1.0));
        let tau = std::f32::consts::TAU;
        match act.motion {
            Motion::Still | Motion::Dart => (0.0, 0.0, 1.0, 0.0),
            Motion::Hop => (0.0, (t * 7.0).sin().abs() * 3.5, 1.0, 0.0),
            Motion::Sway => ((t * 3.6).sin() * 2.0, 0.0, 1.0, (t * 3.6).sin() * 0.09),
            Motion::Spin => {
                let turns = (act.secs * 1.4).round().max(1.0);
                (0.0, 0.0, (k * turns * tau).cos(), 0.0)
            }
            Motion::Shake => (((t * 14.0) as i32 % 2) as f32 * 2.0 - 1.0, 0.0, 1.0, 0.0),
            Motion::Rise => (0.0, (k * std::f32::consts::PI).sin() * 12.0, 1.0, 0.0),
            Motion::Flip => {
                // the first half of a second to get ready, then over
                let j = ((k - 0.2) / 0.5).clamp(0.0, 1.0);
                (0.0, (j * std::f32::consts::PI).sin() * 9.0, 1.0, j * tau)
            }
        }
    }

    /// How much it wants to be the one to tell you about this.
    pub(super) fn cares_about(&self, news: News) -> f32 {
        if self.traits.love.is_some_and(|(cue, _)| cue == Cue::Pc(news)) {
            3.0
        } else if self.free() && self.state != State::Sleep {
            1.0
        } else {
            0.0
        }
    }

    /// Something happened on the PC. `spokesman` is the one who tells you.
    pub(super) fn hear(&mut self, w: &World) {
        let Some((news, spokesman)) = w.news else { return };
        let loved = self.traits.love.is_some_and(|(cue, _)| cue == Cue::Pc(news));
        if (loved || spokesman) && !self.busy() {
            self.heard = Some((news, loved, self.rng.range(0.1, 0.6)));
        }
    }

    pub(super) fn tell(&mut self, w: &World, dt: f32) {
        let Some((news, loved, wait)) = self.heard else { return };
        if wait > 0.0 {
            self.heard = Some((news, loved, wait - dt));
            return;
        }
        if self.y > 0.0 || matches!(self.state, State::Drag | State::Fall | State::Peek | State::Climb) {
            return;
        }
        self.heard = None;
        let s = w.scale;
        let sign = match news {
            News::Charging | News::BatteryFull => FxKind::Charge,
            News::OnBattery | News::BatteryLow => FxKind::Battery,
            News::UsbIn | News::UsbOut => FxKind::Stick,
            News::Download => FxKind::Parcel,
            News::BinFull | News::BinEmptied => FxKind::Bin,
            News::Offline => FxKind::NoWifi,
            News::Online => FxKind::Wifi,
            News::Loud => FxKind::Loud,
            News::Muted => FxKind::Mute,
        };
        // hard at work: hold the sign up, but don't stop
        let working = matches!(self.state, State::Work | State::Waiting);
        self.spawn(sign, 0.0, 3.0 * s, 0.0, 1.5 * s, 3.0);
        if working {
            return;
        }
        if loved {
            self.start_love();
            return;
        }
        match news {
            News::Charging | News::BatteryFull | News::Online | News::BinEmptied => {
                self.say(Sound::Cheer);
                self.squash(-0.3);
                self.set(State::Happy, 1.8);
            }
            News::Download => {
                self.say(Sound::Ding);
                self.hop(0.8);
                self.set(State::Happy, 1.6);
            }
            News::BatteryLow | News::BinFull | News::Offline => {
                self.say(Sound::Sigh);
                self.set(State::Sigh, 3.0);
            }
            News::Loud => {
                self.say(Sound::Gasp);
                self.squash(0.35);
                self.set(State::Huff, 1.6);
            }
            News::UsbIn | News::UsbOut | News::OnBattery | News::Muted => {
                self.say(Sound::Idea);
                self.look_around(true);
            }
        }
    }

    /// Once in a while, or when an app it loves comes up.
    pub(super) fn tempted(&mut self, w: &World) -> bool {
        let Some((cue, _)) = self.traits.love else { return false };
        let now = match cue {
            Cue::App(scene) => w.scene == scene && w.scene != Scene::None,
            Cue::Dark => w.night,
            Cue::Pc(_) => false,
        };
        now && self.rng.chance(0.12)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn act(motion: Motion) -> Act {
        Act { secs: 2.0, motion, sound: Some(Sound::Giggle), fx: Some(FxKind::Star) }
    }

    fn pet(love: Option<Cue>) -> Pet {
        let traits = Traits { own: Some(act(Motion::Hop)), love: love.map(|c| (c, act(Motion::Spin))), ..Traits::default() };
        Pet::new("mochi", traits, (20, 18), 2.0, 300.0, 4)
    }

    #[test]
    fn reads_the_line_in_the_pet_file() {
        let a = Act::parse(&["3", "spin", "giggle", "star"]).unwrap();
        assert_eq!((a.secs, a.motion, a.sound, a.fx), (3.0, Motion::Spin, Some(Sound::Giggle), Some(FxKind::Star)));
        assert_eq!(Act::parse(&["2"]).unwrap().motion, Motion::Still);
        assert!(Act::parse(&["2", "fly_to_the_moon"]).is_none());
        assert!(Act::parse(&["soon"]).is_none());
        assert_eq!(Cue::from_key("usb_in"), Some(Cue::Pc(News::UsbIn)));
        assert_eq!(Cue::from_key("video"), Some(Cue::App(Scene::Video)));
        assert_eq!(Cue::from_key("dark"), Some(Cue::Dark));
        assert_eq!(Cue::from_key("tuesday"), None);
    }

    #[test]
    fn every_pet_has_two_things_nobody_else_does() {
        let mut seen: Vec<Vec<u8>> = Vec::new();
        for s in crate::sprite::load_built_in() {
            assert!(s.traits.own.is_some() && s.has("own"), "{} has no move of its own", s.id);
            assert!(s.traits.love.is_some() && s.has("love"), "{} doesn't love anything", s.id);
            for name in ["own", "love"] {
                let frames = &s.anim(name).frames;
                assert!(frames.len() >= 2, "{} {name}", s.id);
                for f in frames {
                    assert_eq!((f.w, f.h), s.size(), "{} {name}", s.id);
                }
                let all: Vec<u8> = frames.iter().flat_map(|f| f.px.iter().copied()).collect();
                assert!(!seen.contains(&all), "{} {name} is somebody else's", s.id);
                seen.push(all);
            }
        }
    }

    #[test]
    fn its_own_move_ends_and_it_lands_where_it_started() {
        let mut p = pet(None);
        let w = World::quiet();
        assert!(p.start_own());
        let x = p.x;
        let mut up: f32 = 0.0;
        while p.state == State::Own {
            up = up.max(p.act_pose().1);
            p.tick(&w);
            assert!(p.state_t < 3.0);
        }
        assert!(up > 2.0);
        assert_eq!(p.x, x);
        assert_eq!(p.act_pose(), (0.0, 0.0, 1.0, 0.0));
    }

    #[test]
    fn darting_stays_on_the_floor() {
        let mut p = pet(None);
        p.traits.own = Some(Act { secs: 20.0, ..act(Motion::Dart) });
        let w = World { right: 200.0, ..World::quiet() };
        p.x = 100.0;
        p.start_own();
        for _ in 0..500 {
            p.tick(&w);
            assert!((0.0..=200.0).contains(&p.x));
        }
    }

    #[test]
    fn it_comes_running_for_what_it_loves() {
        let w = World { news: Some((News::UsbIn, false)), ..World::quiet() };
        let calm = World::quiet();
        let mut fan = pet(Some(Cue::Pc(News::UsbIn)));
        let mut other = pet(Some(Cue::Pc(News::Download)));
        for p in [&mut fan, &mut other] {
            p.set(State::Idle, 100.0);
            p.tick(&w);
            for _ in 0..30 {
                p.tick(&calm);
            }
        }
        assert_eq!(fan.state, State::Love);
        assert_eq!(other.state, State::Idle, "it's not for everyone");
    }

    #[test]
    fn somebody_tells_you() {
        for news in News::ALL {
            let mut p = pet(None);
            p.set(State::Idle, 100.0);
            p.tick(&World { news: Some((news, true)), ..World::quiet() });
            let calm = World::quiet();
            let mut told = false;
            for _ in 0..40 {
                p.tick(&calm);
                told |= !p.fx.is_empty();
            }
            assert!(told, "{news:?} went unmentioned");
        }
    }

    #[test]
    fn working_pets_hold_up_a_sign_and_carry_on() {
        let mut p = pet(None);
        p.set(State::Work, f32::INFINITY);
        p.last_tool = ToolState::Busy;
        let busy = World { tool: ToolState::Busy, ..World::quiet() };
        p.tick(&World { news: Some((News::BatteryLow, true)), ..busy });
        for _ in 0..40 {
            p.tick(&busy);
        }
        assert_eq!(p.state, State::Work);
        assert!(p.fx.iter().any(|f| f.kind == FxKind::Battery));
    }
}
