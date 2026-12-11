//! The pets' little sounds. Every one of them is made right here from sine
//! waves and a bit of noise, so there are no sound files to ship and nothing
//! borrowed from anywhere else. The result is a ready-to-play WAV in memory.

use crate::rng::Rng;

/// Samples per second. Plenty for squeaks and boings, and small.
pub const RATE: u32 = 22_050;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sound {
    /// Clicked or petted.
    Boop,
    /// Woken up, or something caught its attention.
    Wake,
    /// Picked up with the mouse.
    Pickup,
    /// Let go from up high: a falling whistle.
    Fall,
    /// Back on the ground after a fall.
    Land,
    /// A hard landing.
    Thud,
    /// Pounced at the cursor.
    Boing,
    /// Said hi to another pet.
    Hello,
    /// Ate a treat.
    Munch,
    /// Break time.
    Chime,
    /// A little celebration.
    Cheer,
    /// A coding tool is waiting for you.
    Ding,
    /// You're back after a while away.
    Welcome,
    /// Did a trick.
    Whee,
    /// Tickled with a flurry of clicks.
    Giggle,
    /// Achoo.
    Sneeze,
    /// A big stretch after a nap.
    Yawn,
    /// Popped back up out of the taskbar.
    Pop,
    /// Bounced a ball off its head.
    Tap,
}

impl Sound {
    #[cfg(test)]
    pub const ALL: [Sound; 19] = [
        Sound::Boop,
        Sound::Wake,
        Sound::Pickup,
        Sound::Fall,
        Sound::Land,
        Sound::Thud,
        Sound::Boing,
        Sound::Hello,
        Sound::Munch,
        Sound::Chime,
        Sound::Cheer,
        Sound::Ding,
        Sound::Welcome,
        Sound::Whee,
        Sound::Giggle,
        Sound::Sneeze,
        Sound::Yawn,
        Sound::Pop,
        Sound::Tap,
    ];

    /// When two sounds want to play at once, the bigger moment wins.
    pub fn priority(self) -> u8 {
        match self {
            Sound::Boop | Sound::Tap => 1,
            Sound::Hello | Sound::Wake | Sound::Boing | Sound::Pop | Sound::Yawn => 2,
            Sound::Pickup | Sound::Land | Sound::Munch | Sound::Whee | Sound::Giggle | Sound::Sneeze => 3,
            Sound::Fall | Sound::Thud | Sound::Welcome => 4,
            Sound::Cheer | Sound::Ding | Sound::Chime => 5,
        }
    }

    /// The raw samples, -1 to 1. `pitch` makes small pets squeakier and
    /// big ones lower; 1.0 is the middle.
    pub fn samples(self, pitch: f32, seed: u64) -> Vec<f32> {
        let p = pitch.clamp(0.5, 2.0);
        let mut s = Synth::new(seed);
        match self {
            Sound::Boop => {
                s.tone(0.0, 0.09, 520.0 * p, 780.0 * p, 0.55, Wave::Soft);
            }
            Sound::Wake => {
                s.tone(0.0, 0.07, 660.0 * p, 880.0 * p, 0.45, Wave::Soft);
                s.tone(0.08, 0.10, 880.0 * p, 1320.0 * p, 0.45, Wave::Soft);
            }
            Sound::Pickup => {
                s.tone(0.0, 0.20, 300.0 * p, 900.0 * p, 0.45, Wave::Sine);
            }
            Sound::Fall => {
                s.vibrato(0.0, 0.55, 1400.0 * p, 350.0 * p, 0.32, 9.0, 0.02);
            }
            Sound::Land => {
                s.tone(0.0, 0.12, 170.0, 60.0, 0.8, Wave::Sine);
                s.noise(0.0, 0.05, 0.22, 0.85);
            }
            Sound::Thud => {
                s.tone(0.0, 0.18, 140.0, 45.0, 0.9, Wave::Sine);
                s.noise(0.0, 0.08, 0.35, 0.75);
                // a small "oof"
                s.tone(0.10, 0.12, 430.0 * p, 300.0 * p, 0.3, Wave::Soft);
            }
            Sound::Boing => {
                s.vibrato(0.0, 0.30, 240.0 * p, 620.0 * p, 0.45, 28.0, 0.12);
            }
            Sound::Hello => {
                s.tone(0.0, 0.09, 880.0 * p, 990.0 * p, 0.4, Wave::Soft);
                s.tone(0.11, 0.12, 1175.0 * p, 1320.0 * p, 0.4, Wave::Soft);
            }
            Sound::Munch => {
                for i in 0..3 {
                    let at = i as f32 * 0.14;
                    s.noise(at, 0.07, 0.32, 0.55);
                    s.tone(at, 0.06, 220.0 * p, 140.0 * p, 0.25, Wave::Sine);
                }
            }
            Sound::Chime => {
                s.bell(0.0, 0.8, 880.0, 0.32);
                s.bell(0.22, 0.6, 1175.0, 0.26);
            }
            Sound::Cheer => {
                // C, E, G and a high C held a little longer
                let notes = [523.25, 659.25, 783.99, 1046.5];
                for (i, f) in notes.into_iter().enumerate() {
                    let len = if i == 3 { 0.28 } else { 0.12 };
                    s.tone(i as f32 * 0.09, len, f * p, f * p, 0.38, Wave::Soft);
                }
            }
            Sound::Ding => {
                s.bell(0.0, 0.35, 1046.5, 0.32);
                s.bell(0.16, 0.45, 1318.5, 0.3);
            }
            Sound::Welcome => {
                let notes = [784.0, 988.0, 784.0, 988.0, 1175.0];
                for (i, f) in notes.into_iter().enumerate() {
                    let len = if i == 4 { 0.16 } else { 0.06 };
                    s.tone(i as f32 * 0.055, len, f * p, f * p, 0.35, Wave::Soft);
                }
            }
            Sound::Whee => {
                s.vibrato_wave(0.0, 0.34, 480.0 * p, 1500.0 * p, 0.42, 7.0, 0.03, Wave::Soft);
            }
            Sound::Giggle => {
                // a run of little "hee"s, each a touch higher
                for i in 0..5 {
                    let f = (900.0 + i as f32 * 60.0) * p;
                    s.tone(i as f32 * 0.075, 0.06, f, f * 1.25, 0.36, Wave::Soft);
                }
            }
            Sound::Sneeze => {
                // the breath in, then the "choo"
                s.vibrato_wave(0.0, 0.2, 420.0 * p, 760.0 * p, 0.22, 11.0, 0.02, Wave::Soft);
                s.noise(0.22, 0.12, 0.45, 0.35);
                s.tone(0.22, 0.12, 980.0 * p, 520.0 * p, 0.32, Wave::Soft);
            }
            Sound::Yawn => {
                s.vibrato_wave(0.0, 0.6, 560.0 * p, 300.0 * p, 0.3, 5.0, 0.015, Wave::Soft);
            }
            Sound::Pop => {
                s.tone(0.0, 0.05, 320.0 * p, 900.0 * p, 0.5, Wave::Sine);
                s.tone(0.05, 0.07, 900.0 * p, 1250.0 * p, 0.3, Wave::Soft);
            }
            Sound::Tap => {
                s.tone(0.0, 0.06, 300.0, 210.0, 0.5, Wave::Sine);
                s.noise(0.0, 0.025, 0.12, 0.7);
            }
        }
        s.finish()
    }
}

/// A finished sound as a 16-bit mono WAV file, scaled by `volume` (0 to 1).
pub fn to_wav(samples: &[f32], volume: f32) -> Vec<u8> {
    let volume = volume.clamp(0.0, 1.0);
    let data = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    for &v in samples {
        let v = (v * volume).clamp(-1.0, 1.0);
        out.extend_from_slice(&((v * i16::MAX as f32) as i16).to_le_bytes());
    }
    out
}

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    /// A sine with a touch of its octave, rounder and a bit cuter.
    Soft,
}

struct Synth {
    buf: Vec<f32>,
    rng: Rng,
}

const TAU: f32 = std::f32::consts::TAU;
/// Fades in over this long so nothing clicks.
const ATTACK: f32 = 0.006;

fn envelope(t: f32, len: f32) -> f32 {
    let rise = (t / ATTACK).min(1.0);
    let fall = (1.0 - t / len).max(0.0);
    rise * fall * fall.sqrt()
}

impl Synth {
    fn new(seed: u64) -> Synth {
        Synth { buf: Vec::new(), rng: Rng::new(seed) }
    }

    fn span(&mut self, at: f32, len: f32) -> (usize, usize) {
        let start = (at * RATE as f32) as usize;
        let n = (len * RATE as f32) as usize;
        if self.buf.len() < start + n {
            self.buf.resize(start + n, 0.0);
        }
        (start, n)
    }

    /// A tone gliding from `f0` to `f1` Hz.
    fn tone(&mut self, at: f32, len: f32, f0: f32, f1: f32, amp: f32, wave: Wave) {
        self.vibrato_wave(at, len, f0, f1, amp, 0.0, 0.0, wave);
    }

    /// A glide with a wobble: `rate` wobbles a second, `depth` as a fraction
    /// of the pitch.
    fn vibrato(&mut self, at: f32, len: f32, f0: f32, f1: f32, amp: f32, rate: f32, depth: f32) {
        self.vibrato_wave(at, len, f0, f1, amp, rate, depth, Wave::Sine);
    }

    #[allow(clippy::too_many_arguments)]
    fn vibrato_wave(&mut self, at: f32, len: f32, f0: f32, f1: f32, amp: f32, rate: f32, depth: f32, wave: Wave) {
        let (start, n) = self.span(at, len);
        let mut phase = 0.0f32;
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            let k = t / len;
            let f = f0 * (f1 / f0).powf(k) * (1.0 + depth * (TAU * rate * t).sin());
            phase = (phase + TAU * f / RATE as f32) % TAU;
            let v = match wave {
                Wave::Sine => phase.sin(),
                Wave::Soft => phase.sin() * 0.8 + (2.0 * phase).sin() * 0.2,
            };
            self.buf[start + i] += v * amp * envelope(t, len);
        }
    }

    /// A bell: a pure tone with a quieter, slightly out of tune overtone,
    /// fading slowly.
    fn bell(&mut self, at: f32, len: f32, f: f32, amp: f32) {
        let (start, n) = self.span(at, len);
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            let decay = (-t * 6.0 / len).exp() * (t / ATTACK).min(1.0) * (1.0 - t / len).max(0.0).sqrt();
            let v = (TAU * f * t).sin() + 0.25 * (TAU * f * 2.76 * t).sin() * (-t * 10.0 / len).exp();
            self.buf[start + i] += v * amp * decay;
        }
    }

    /// A burst of soft noise. `smooth` near 1 makes it duller.
    fn noise(&mut self, at: f32, len: f32, amp: f32, smooth: f32) {
        let (start, n) = self.span(at, len);
        let mut last = 0.0f32;
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            let raw = self.rng.range(-1.0, 1.0);
            last = last * smooth + raw * (1.0 - smooth);
            self.buf[start + i] += last * amp * 2.0 * envelope(t, len);
        }
    }

    fn finish(mut self) -> Vec<f32> {
        // gentle limiting, so stacked tones never crackle
        for v in &mut self.buf {
            *v = v.tanh();
        }
        self.buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_short_and_in_range() {
        for s in Sound::ALL {
            let samples = s.samples(1.0, 7);
            let secs = samples.len() as f32 / RATE as f32;
            // short enough never to set off the dancing, which waits for 1.2 s of sound
            assert!(secs > 0.05 && secs <= 0.9, "{s:?} is {secs} s");
            assert!(samples.iter().all(|v| v.is_finite() && v.abs() <= 1.0), "{s:?}");
            assert!(samples.iter().any(|v| v.abs() > 0.05), "{s:?} is silent");
            // starts and ends quietly, so there's no click
            assert!(samples[0].abs() < 0.05, "{s:?} starts with a click");
            assert!(samples[samples.len() - 1].abs() < 0.05, "{s:?} ends with a click");
        }
    }

    #[test]
    fn wav_header_and_volume() {
        let samples = vec![0.5f32; 100];
        let w = to_wav(&samples, 1.0);
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..16], b"WAVEfmt ");
        assert_eq!(&w[36..40], b"data");
        assert_eq!(w.len(), 44 + 200);
        assert_eq!(u32::from_le_bytes(w[4..8].try_into().unwrap()), 36 + 200);
        assert_eq!(u32::from_le_bytes(w[24..28].try_into().unwrap()), RATE);
        let loud = i16::from_le_bytes([w[44], w[45]]);
        let quiet = to_wav(&samples, 0.25);
        let quiet = i16::from_le_bytes([quiet[44], quiet[45]]);
        assert!((loud as i32 - 4 * quiet as i32).abs() <= 4);
        assert_eq!(i16::from_le_bytes([to_wav(&samples, 0.0)[44], 0]), 0);
    }

    #[test]
    fn pitch_changes_the_sound() {
        let a = Sound::Boop.samples(1.0, 1);
        let b = Sound::Boop.samples(1.3, 1);
        assert_eq!(a.len(), b.len());
        assert_ne!(a, b);
    }

    #[test]
    fn bigger_moments_win() {
        assert!(Sound::Cheer.priority() > Sound::Boop.priority());
        assert!(Sound::Thud.priority() > Sound::Pickup.priority());
    }
}
