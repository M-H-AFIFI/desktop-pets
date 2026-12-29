//! When to draw the next frame.
//!
//! A fixed "every 33 ms" timer looks fine on a 60 Hz screen with the laptop
//! plugged in and falls apart everywhere else: Windows rounds timers to its
//! 15.6 ms tick (so 33 ms became 47), battery saver lets the system bunch
//! timers together, and on a 144 Hz screen frames land on a different
//! refresh each time. Any of those makes a bouncing pet stutter.
//!
//! So instead the frame rate is picked from the screen's refresh rate (a
//! whole number of refreshes per frame, so every frame is shown for the same
//! time), frames are scheduled against fixed deadlines rather than "33 ms
//! after the last one", and the time step handed to the pets is the time
//! between deadlines, which is what the screen actually shows.

use std::time::{Duration, Instant};

/// How much is going on, which decides how many frames are worth drawing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Need {
    /// Paused, hidden or asleep: just enough to notice something changing.
    Rest,
    /// Everyone is standing or sitting still, or napping. Their pictures
    /// change a few times a second at most.
    Still,
    /// Walking, breathing, watching the cursor.
    Calm,
    /// Flying through the air, bouncing, being dragged, dancing.
    Lively,
}

/// Frames a second we aim for, before rounding to the screen's refresh.
fn target(need: Need, saver: bool) -> f32 {
    match (need, saver) {
        (Need::Rest, _) => 2.0,
        (Need::Still, false) => 15.0,
        (Need::Still, true) => 10.0,
        (Need::Calm, false) => 30.0,
        (Need::Calm, true) => 20.0,
        (Need::Lively, false) => 60.0,
        (Need::Lively, true) => 30.0,
    }
}

/// Time between frames on a screen refreshing `hz` times a second.
///
/// Lively frames round up to the next whole refresh so fast movement stays
/// smooth (a 144 Hz screen gets 72 frames a second, a 90 Hz one gets 90);
/// calm ones round to the nearest so a pet standing still costs less.
pub fn interval(hz: f32, need: Need, saver: bool) -> Duration {
    let hz = if hz.is_finite() && hz >= 20.0 { hz.min(500.0) } else { 60.0 };
    let want = target(need, saver);
    if need == Need::Rest {
        return Duration::from_secs_f32(1.0 / want);
    }
    let ratio = hz / want;
    let every = if need == Need::Lively { ratio.floor() } else { ratio.round() }.max(1.0);
    Duration::from_secs_f64(every as f64 / hz as f64)
}

/// The screen's refresh as a moment one happened and the time between them.
#[derive(Clone, Copy, Debug)]
pub struct Vblank {
    pub at: Instant,
    pub period: Duration,
}

/// Keeps frames on an even beat.
pub struct Pacer {
    due: Instant,
    last: Instant,
    every: Duration,
    vblank: Option<Vblank>,
}

/// Longest step the pets are handed, so a long stall (the laptop waking up)
/// doesn't throw them across the screen.
const MAX_STEP: f32 = 0.25;
/// How long after a refresh to draw, leaving the compositor the rest of the
/// refresh to pick the frame up.
const AFTER_VBLANK: Duration = Duration::from_micros(1500);

impl Pacer {
    pub fn new(now: Instant) -> Pacer {
        let every = interval(60.0, Need::Calm, false);
        Pacer { due: now, last: now, every, vblank: None }
    }

    /// When the next frame should be drawn.
    pub fn due(&self) -> Instant {
        self.due
    }

    pub fn is_due(&self, now: Instant) -> bool {
        now + Duration::from_micros(500) >= self.due
    }

    pub fn every(&self) -> Duration {
        self.every
    }

    /// Changes the frame rate. A faster rate takes effect straight away, so
    /// a pet that's just been thrown doesn't wait out a slow frame first.
    pub fn set_every(&mut self, every: Duration, now: Instant) {
        if every == self.every {
            return;
        }
        self.every = every;
        let sooner = self.last + every;
        if sooner < self.due {
            self.due = self.snap(sooner.max(now));
        }
    }

    /// Lines frames up with the screen's refreshes, where the platform can
    /// tell us when they happen.
    pub fn set_vblank(&mut self, v: Option<Vblank>) {
        self.vblank = v.filter(|v| v.period >= Duration::from_millis(2) && v.period <= Duration::from_millis(50));
    }

    /// Starts a frame: returns the seconds of animation it covers and moves
    /// the deadline on. Frames that were missed are skipped rather than
    /// drawn in a burst to catch up.
    pub fn frame(&mut self, now: Instant) -> f32 {
        let shown = self.due.max(self.last);
        let dt = shown.saturating_duration_since(self.last).as_secs_f32();
        // a frame that's very late counts from when it actually ran
        let late = now.saturating_duration_since(self.due) > self.every;
        let step = if late { now.saturating_duration_since(self.last).as_secs_f32() } else { dt };
        self.last = if late { now } else { shown };
        let mut next = self.due + self.every;
        if next <= now {
            let behind = now.duration_since(next).as_nanos();
            let skip = behind / self.every.as_nanos().max(1) + 1;
            next += self.every * skip as u32;
        }
        self.due = self.snap(next);
        step.min(MAX_STEP)
    }

    /// Moves a deadline onto the nearest refresh (plus a little).
    fn snap(&self, t: Instant) -> Instant {
        let Some(v) = self.vblank else { return t };
        let period = v.period.as_secs_f64();
        let base = v.at + AFTER_VBLANK;
        let off = if t >= base { t.duration_since(base).as_secs_f64() } else { -base.duration_since(t).as_secs_f64() };
        let n = (off / period).round();
        let snapped = n * period;
        if snapped >= 0.0 {
            base + Duration::from_secs_f64(snapped)
        } else {
            base.checked_sub(Duration::from_secs_f64(-snapped)).unwrap_or(t)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fps(d: Duration) -> f32 {
        (1.0 / d.as_secs_f64()) as f32
    }

    #[test]
    fn frames_are_whole_refreshes() {
        let close = |a: f32, b: f32| (a - b).abs() < 0.01;
        assert!(close(fps(interval(60.0, Need::Lively, false)), 60.0));
        assert!(close(fps(interval(144.0, Need::Lively, false)), 72.0));
        assert!(close(fps(interval(165.0, Need::Lively, false)), 82.5));
        assert!(close(fps(interval(90.0, Need::Lively, false)), 90.0));
        assert!(close(fps(interval(240.0, Need::Lively, false)), 60.0));
        assert!(close(fps(interval(60.0, Need::Calm, false)), 30.0));
        assert!(close(fps(interval(144.0, Need::Calm, false)), 28.8));
        assert!(close(fps(interval(60.0, Need::Still, false)), 15.0));
        assert!(close(fps(interval(144.0, Need::Still, false)), 14.4));
        assert!(close(fps(interval(60.0, Need::Lively, true)), 30.0));
        assert!(close(fps(interval(60.0, Need::Calm, true)), 20.0));
        // a screen slower than the target just gets every refresh
        assert!(close(fps(interval(30.0, Need::Lively, false)), 30.0));
        // nonsense from the system falls back to 60 Hz
        assert!(close(fps(interval(0.0, Need::Lively, false)), 60.0));
        assert!(close(fps(interval(f32::NAN, Need::Calm, false)), 30.0));
    }

    #[test]
    fn steady_steps_whatever_the_wakeups() {
        let start = Instant::now();
        let mut p = Pacer::new(start);
        p.set_every(Duration::from_millis(20), start);
        p.frame(start);
        // the system wakes us a little late each time, by different amounts
        for jitter in [3u64, 0, 7, 1, 4, 9, 2] {
            let dt = p.frame(p.due() + Duration::from_millis(jitter));
            assert!((dt - 0.020).abs() < 1e-4, "step was {dt}");
        }
        assert!(p.due() >= start + Duration::from_millis(160));
    }

    #[test]
    fn missed_frames_are_skipped_not_bunched() {
        let start = Instant::now();
        let mut p = Pacer::new(start);
        p.set_every(Duration::from_millis(10), start);
        p.frame(start);
        // stalled for 95 ms
        let now = start + Duration::from_millis(105);
        let dt = p.frame(now);
        assert!((dt - 0.105).abs() < 1e-3, "step was {dt}");
        assert!(p.due() > now);
        assert!(p.due() <= now + Duration::from_millis(10));
        // and a really long stall is capped
        let later = now + Duration::from_secs(5);
        assert!(p.frame(later) <= MAX_STEP);
    }

    #[test]
    fn speeding_up_is_immediate() {
        let start = Instant::now();
        let mut p = Pacer::new(start);
        p.set_every(Duration::from_millis(500), start);
        p.frame(start);
        let now = start + Duration::from_millis(30);
        p.set_every(Duration::from_millis(16), now);
        assert!(p.due() <= now + Duration::from_millis(1));
    }

    #[test]
    fn deadlines_follow_the_refresh() {
        let start = Instant::now();
        let mut p = Pacer::new(start);
        let period = Duration::from_micros(6944); // 144 Hz
        p.set_vblank(Some(Vblank { at: start + Duration::from_millis(3), period }));
        p.set_every(period * 2, start);
        p.frame(start);
        for _ in 0..50 {
            let due = p.due();
            let since = due.duration_since(start + Duration::from_millis(3) + AFTER_VBLANK).as_secs_f64();
            let refreshes = since / period.as_secs_f64();
            assert!((refreshes - refreshes.round()).abs() < 1e-3);
            p.frame(due);
        }
    }
}
