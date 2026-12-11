//! Turns the speaker level into something a pet can dance to: how loud it is
//! right now, and whether this moment is a beat.
//!
//! The level comes from the system's output meter a few dozen times a second.
//! A beat is a jump well above the recent average, with a short rest after it
//! so one drum hit doesn't count twice.

/// Below this the room counts as quiet.
const FLOOR: f32 = 0.02;
/// How far above the recent average a peak has to be to count as a beat.
const JUMP: f32 = 1.35;
/// The shortest gap between two beats, in seconds (about 200 bpm).
const REST: f32 = 0.28;

#[derive(Debug, Default, Clone)]
pub struct Groove {
    fast: f32,
    slow: f32,
    since: f32,
}

impl Groove {
    /// Feeds one meter reading (0 to 1) taken `dt` seconds after the last.
    /// Returns the smoothed level and whether this reading is a beat.
    pub fn feed(&mut self, peak: f32, dt: f32) -> (f32, bool) {
        let peak = if peak.is_finite() { peak.clamp(0.0, 1.0) } else { 0.0 };
        let dt = dt.clamp(0.0, 0.5);
        self.since += dt;
        // the fast follower jumps up at once and falls back gently
        self.fast = if peak > self.fast { peak } else { self.fast + (peak - self.fast) * (dt * 8.0).min(1.0) };
        // the slow one is the average loudness of the last second or so
        self.slow += (peak - self.slow) * (dt * 1.5).min(1.0);
        let beat = peak > FLOOR * 2.0 && peak > self.slow * JUMP && self.since >= REST;
        if beat {
            self.since = 0.0;
        }
        (if self.fast < FLOOR { 0.0 } else { self.fast }, beat)
    }

    /// Forgets everything, as when the sound device changes.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 30.0;

    #[test]
    fn silence_is_quiet_and_has_no_beats() {
        let mut g = Groove::default();
        for _ in 0..300 {
            let (level, beat) = g.feed(0.0, DT);
            assert_eq!(level, 0.0);
            assert!(!beat);
        }
    }

    #[test]
    fn finds_a_steady_beat() {
        let mut g = Groove::default();
        let mut beats = 0;
        // 120 bpm: a loud hit every 15 frames over a soft hum, for 10 seconds
        for i in 0..300 {
            let peak = if i % 15 == 0 { 0.8 } else { 0.15 };
            let (level, beat) = g.feed(peak, DT);
            assert!(level > 0.0);
            beats += beat as u32;
        }
        assert!((16..=21).contains(&beats), "{beats} beats");
    }

    #[test]
    fn a_steady_tone_is_loud_but_not_a_beat_every_frame() {
        let mut g = Groove::default();
        let mut beats = 0;
        for _ in 0..300 {
            let (level, beat) = g.feed(0.5, DT);
            beats += beat as u32;
            assert!(level > 0.0);
        }
        assert!(beats <= 2, "{beats} beats");
    }

    #[test]
    fn ignores_nonsense_readings() {
        let mut g = Groove::default();
        assert_eq!(g.feed(f32::NAN, DT), (0.0, false));
        let (level, _) = g.feed(7.0, DT);
        assert!(level <= 1.0);
        g.reset();
        assert_eq!(g.feed(0.0, DT), (0.0, false));
    }
}
