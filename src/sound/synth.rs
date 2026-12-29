//! The instruments behind the sounds: a small throat, a string of pulses,
//! plucked tines, pats, whistles and puffs of air. Everything opens and
//! closes softly, nothing much is left above 4 kHz, and at the end each
//! sound is brought to the loudness it's meant to have.

use super::RATE;
use crate::rng::Rng;

const TAU: f32 = std::f32::consts::TAU;
const PI: f32 = std::f32::consts::PI;
/// Three soft reflections, as if in a small room with a carpet: delay in
/// seconds and level.
const ROOM: [(f32, f32); 3] = [(0.023, 0.13), (0.037, 0.09), (0.052, 0.06)];
/// Every sound fits in this many seconds.
pub(super) const LONGEST: f32 = 0.9;
/// Voices going higher than this are held back, so excitement never turns
/// into a shriek.
const HIGH: f32 = 1150.0;
/// The most overtones a voice is made of.
const OVERTONES: usize = 20;

/// The mouth, by the three bands it lets through (in Hz) and how far open it
/// is.
#[derive(Clone, Copy)]
pub(super) struct Mouth(pub f32, pub f32, pub f32, pub f32);

/// Shut, humming through the nose.
pub(super) const M: Mouth = Mouth(280.0, 1000.0, 2200.0, 0.3);
pub(super) const U: Mouth = Mouth(340.0, 800.0, 2250.0, 0.8);
pub(super) const O: Mouth = Mouth(480.0, 900.0, 2400.0, 1.0);
pub(super) const A: Mouth = Mouth(850.0, 1300.0, 2600.0, 1.0);
/// The flat a of a lamb or a duck.
pub(super) const AE: Mouth = Mouth(760.0, 1750.0, 2550.0, 1.0);
pub(super) const E: Mouth = Mouth(500.0, 1850.0, 2600.0, 0.9);
pub(super) const I: Mouth = Mouth(330.0, 2300.0, 2900.0, 0.8);

/// What makes one throat different from another.
#[derive(Clone, Copy)]
pub(super) struct Throat {
    /// Next to a middling pet, for tunes everyone hums.
    pub pitch: f32,
    /// How quickly the overtones die away. 0.6 is reedy, 3 nearly a whistle.
    pub round: f32,
    /// How much of every other overtone is missing: woody, like a pipe.
    pub hollow: f32,
    /// How rough: pulses per second and how deep, 0 to 1.
    pub rough: (f32, f32),
    /// How much every other wave is held back, which sounds hoarse.
    pub hoarse: f32,
    /// Wobbles in pitch: rate per second and depth as a fraction.
    pub vib: (f32, f32),
    /// How unsteady the note is, as a fraction.
    pub shake: f32,
    /// Breath mixed in.
    pub breath: f32,
    /// Seconds it takes to open up.
    pub attack: f32,
    /// The mouth it hums a tune with.
    pub mouth: [Mouth; 3],
}

pub(super) struct Synth {
    buf: Vec<f32>,
    pub rng: Rng,
    pub throat: Throat,
    pitch: f32,
}

/// Up over `attack` seconds and down over the rest, both without corners.
fn swell(t: f32, len: f32, attack: f32) -> f32 {
    let attack = attack.min(len * 0.45);
    let up = if t < attack { 0.5 - 0.5 * (PI * t / attack).cos() } else { 1.0 };
    let from = (len * 0.45).max(attack);
    let down = if t > from { 0.5 + 0.5 * (PI * (t - from) / (len - from)).cos() } else { 1.0 };
    up * down
}

/// From the first value over the second to the third.
fn through(v: [f32; 3], k: f32) -> f32 {
    let ease = |x: f32| x * x * (3.0 - 2.0 * x);
    if k < 0.5 {
        v[0] + (v[1] - v[0]) * ease(k * 2.0)
    } else {
        v[1] + (v[2] - v[1]) * ease(k * 2.0 - 1.0)
    }
}

impl Synth {
    pub fn new(seed: u64, throat: Throat, pitch: f32) -> Synth {
        let mut rng = Rng::new(seed);
        // never quite the same twice
        let pitch = pitch.clamp(0.5, 2.0) * (1.0 + rng.range(-0.045, 0.045));
        Synth { buf: Vec::new(), rng, throat, pitch }
    }

    fn span(&mut self, at: f32, len: f32) -> (usize, usize) {
        let start = (at.max(0.0) * RATE as f32) as usize;
        let n = (len * RATE as f32) as usize;
        if self.buf.len() < start + n {
            self.buf.resize(start + n, 0.0);
        }
        (start, n)
    }

    /// One syllable of a tune or a made-up word, in this pet's own throat.
    /// `f` is where the note goes, in Hz for a middling pet.
    pub fn sing(&mut self, at: f32, len: f32, f: [f32; 3], amp: f32) {
        let t = self.throat;
        self.call(t, at, len, f.map(|f| f * t.pitch), t.mouth, amp);
    }

    /// One syllable: how long, where the note goes (start, middle, end, in
    /// Hz) and what the mouth does meanwhile.
    pub fn call(&mut self, v: Throat, at: f32, len: f32, f: [f32; 3], mouth: [Mouth; 3], amp: f32) {
        let len = len * (1.0 + self.rng.range(-0.06, 0.06));
        let (start, n) = self.span(at, len);
        let f = f.map(|f| (f * self.pitch).ln());
        let bands = [mouth.map(|m| m.0), mouth.map(|m| m.1), mouth.map(|m| m.2), mouth.map(|m| m.3)];
        let size = self.pitch.powf(0.3);
        let (mut phase, mut half, mut pulse, mut drift) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let (mut air, mut dull) = (0.0f32, 0.0f32);
        let mut gains = [0.0f32; OVERTONES];
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            let k = t / len;
            if i % 64 == 0 {
                drift += (self.rng.range(-1.0, 1.0) - drift) * 0.4;
            }
            let mut hz = through(f, k).exp() * (1.0 + v.vib.1 * (TAU * v.vib.0 * t).sin() + v.shake * drift);
            if hz > HIGH {
                hz = HIGH + (hz - HIGH) * 0.35;
            }
            if i % 48 == 0 {
                // where the mouth is now decides which overtones get out
                let at = [0, 1, 2].map(|b| through(bands[b], k) * size);
                for (h, g) in gains.iter_mut().enumerate() {
                    let n = (h + 1) as f32;
                    let f = hz * n;
                    let near = |c: f32, w: f32| 1.0 / (1.0 + ((f - c) / w).powi(2));
                    let out = 0.12 + near(at[0], 130.0) + 0.75 * near(at[1], 190.0) + 0.3 * near(at[2], 260.0);
                    let odd = if h % 2 == 1 { 1.0 - v.hollow } else { 1.0 };
                    let top = (1.0 - (f - 3200.0) / 1600.0).clamp(0.0, 1.0);
                    *g = n.powf(-v.round) * out * odd * top;
                }
            }
            phase = (phase + TAU * hz / RATE as f32) % TAU;
            // sin(nx) from the two before it, which is much cheaper
            let (mut before, mut now, turn) = (0.0f32, phase.sin(), 2.0 * phase.cos());
            let mut out = 0.0;
            for g in gains {
                out += now * g;
                (before, now) = (now, turn * now - before);
            }
            if v.breath > 0.0 {
                air += (self.rng.range(-1.0, 1.0) - air) * 0.35;
                dull += (air - dull) * 0.35;
                out += dull * v.breath * 2.6;
            }
            if v.hoarse > 0.0 {
                half = (half + PI * hz / RATE as f32) % TAU;
                out *= 1.0 - v.hoarse * (0.5 + 0.5 * half.sin());
            }
            if v.rough.1 > 0.0 {
                pulse = (pulse + v.rough.0 * (1.0 + drift * 0.12) / RATE as f32) % 1.0;
                // each pulse opens in a moment and closes slower
                let open = if pulse < 0.3 { (PI * pulse / 0.6).sin() } else { (1.0 - (pulse - 0.3) / 0.7).powi(2) };
                out *= 1.0 - v.rough.1 * (1.0 - open);
            }
            self.buf[start + i] += out * amp * through(bands[3], k) * swell(t, len, v.attack);
        }
    }

    /// A string of little pulses, each ringing at `ring` Hz: what a frog, a
    /// purr and a growl have in common. `rate` is pulses per second.
    pub fn pulses(&mut self, at: f32, len: f32, rate: (f32, f32), ring: (f32, f32), hold: f32, amp: f32) {
        let mut t = 0.0;
        while t < len {
            let k = t / len;
            let hz = (ring.0 + (ring.1 - ring.0) * k) * self.pitch * (1.0 + self.rng.range(-0.02, 0.02));
            let level = amp * swell(t + 0.004, len + 0.008, len * 0.2) * (1.0 + self.rng.range(-0.12, 0.12));
            let (start, n) = self.span(at + t, hold * 5.0);
            let open = (hold * 0.45).max(0.0032);
            let mut dull = 0.0;
            for i in 0..n {
                let s = i as f32 / RATE as f32;
                let v = (TAU * hz * s).sin() + 0.3 * (TAU * hz * 2.02 * s).sin() + 0.35 * (TAU * hz * 0.5 * s).sin();
                let env = (1.0 - (-s / open).exp()) * (-s / hold).exp();
                dull += (v * env - dull) * 0.6;
                self.buf[start + i] += dull * level;
            }
            t += 1.0 / (rate.0 + (rate.1 - rate.0) * k) * (1.0 + self.rng.range(-0.04, 0.04));
        }
    }

    /// A plucked tine, like a thumb piano: a round note and a quick little
    /// knock of an overtone.
    pub fn pluck(&mut self, at: f32, len: f32, f: f32, amp: f32) {
        let (start, n) = self.span(at, len);
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            let fade = (-t * 4.5 / len).exp() * swell(t, len, 0.009);
            let knock = (TAU * f * 5.4 * t).sin() * 0.06 * (-t * 70.0).exp();
            let v = (TAU * f * t).sin() + (TAU * f * 2.0 * t).sin() * 0.16 * (-t * 14.0).exp() + knock;
            self.buf[start + i] += v * amp * fade;
        }
    }

    /// A soft pat on the floor: a low note that drops.
    pub fn pat(&mut self, at: f32, len: f32, f0: f32, f1: f32, amp: f32) {
        let (start, n) = self.span(at, len);
        let mut phase = 0.0f32;
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            let k = t / len;
            phase = (phase + TAU * f0 * (f1 / f0).powf(k.sqrt()) / RATE as f32) % TAU;
            let v = phase.sin() + (phase * 2.0).sin() * 0.2;
            self.buf[start + i] += v * amp * swell(t, len, 0.007) * (1.0 - k);
        }
    }

    /// A whistle or a bubble: one pure tone gliding from `f0` to `f1`.
    pub fn slide(&mut self, at: f32, len: f32, f0: f32, f1: f32, amp: f32, wobble: (f32, f32)) {
        let (start, n) = self.span(at, len);
        let mut phase = 0.0f32;
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            let k = t / len;
            let f = f0 * (f1 / f0).powf(k) * (1.0 + wobble.1 * (TAU * wobble.0 * t).sin());
            phase = (phase + TAU * f / RATE as f32) % TAU;
            self.buf[start + i] += phase.sin() * amp * swell(t, len, 0.012);
        }
    }

    /// A whistled note that bends on the way, in this pet's own pitch.
    pub fn whistle(&mut self, at: f32, len: f32, f: [f32; 3], amp: f32) {
        let pitch = self.pitch;
        let (start, n) = self.span(at, len);
        let f = f.map(|f| (f * pitch).ln());
        let mut phase = 0.0f32;
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            phase = (phase + TAU * through(f, t / len).exp() / RATE as f32) % TAU;
            let v = phase.sin() + (phase * 2.0).sin() * 0.06;
            self.buf[start + i] += v * amp * swell(t, len, 0.02);
        }
    }

    /// Air moving: a breath, a page, a swish. `tone` is roughly where the
    /// sound sits in Hz, at the start and at the end.
    pub fn puff(&mut self, at: f32, len: f32, amp: f32, tone: (f32, f32)) {
        let (start, n) = self.span(at, len);
        let (mut a, mut b, mut under) = (0.0f32, 0.0f32, 0.0f32);
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            let hz = tone.0 + (tone.1 - tone.0) * t / len;
            let k = 1.0 - (-TAU * hz / RATE as f32).exp();
            a += (self.rng.range(-1.0, 1.0) - a) * k;
            b += (a - b) * k;
            // and nothing far below it either, so it doesn't rumble
            under += (b - under) * k * 0.25;
            let level = amp * 2.2 * (1500.0 / hz.max(200.0)).sqrt();
            self.buf[start + i] += (b - under) * level * swell(t, len, (len * 0.3).min(0.03));
        }
    }

    /// Adds the room, takes off the edge and sets the loudness, in dB.
    pub fn finish(mut self, loud: f32) -> Vec<f32> {
        let most = (LONGEST * RATE as f32) as usize;
        self.buf.truncate(most);
        let dry = self.buf.len();
        let tail = (ROOM[2].0 * RATE as f32) as usize;
        self.buf.resize((dry + tail).min(most), 0.0);
        let copy = self.buf[..dry].to_vec();
        let mut dull = 0.0f32;
        for (delay, gain) in ROOM {
            let d = (delay * RATE as f32) as usize;
            for i in d..self.buf.len().min(dry + d) {
                // the walls soak up what's bright
                dull += (copy[i - d] - dull) * 0.35;
                self.buf[i] += dull * gain;
            }
        }
        // rounds off the top and drops any offset
        let k = 1.0 - (-TAU * 3800.0 / RATE as f32).exp();
        let (mut a, mut b, mut last_in, mut last_out) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for v in &mut self.buf {
            a += k * (*v - a);
            b += k * (a - b);
            let out = b - last_in + 0.992 * last_out;
            last_in = b;
            last_out = out;
            *v = out;
        }
        let gain = 10f32.powf((loud - loudness(&self.buf)) / 20.0);
        let peak = self.buf.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let gain = gain.min(0.8 / peak.max(1e-6));
        let n = self.buf.len();
        let fade = ((0.02 * RATE as f32) as usize).min(n);
        for (i, v) in self.buf.iter_mut().enumerate() {
            let end = (n - 1 - i).min(fade) as f32 / fade as f32;
            *v *= gain * end;
        }
        self.buf
    }
}

/// How loud it seems at its loudest moment, in dB. Ears hear less of the
/// lows and more of what's between 2 and 4 kHz, so those count that way.
pub(super) fn loudness(v: &[f32]) -> f32 {
    let hp = (-TAU * 280.0 / RATE as f32).exp();
    let k = 1.0 - (-TAU * 1500.0 / RATE as f32).exp();
    let (mut low, mut mid) = (0.0f32, 0.0f32);
    let weighed: Vec<f32> = v
        .iter()
        .map(|&x| {
            low = low * hp + x * (1.0 - hp);
            let x = x - low * 0.8;
            mid += (x - mid) * k;
            // the highs count for half as much again
            let x = x + (x - mid) * 0.5;
            x * x
        })
        .collect();
    let window = (0.09 * RATE as f32) as usize;
    let mut sum = 0.0f64;
    let mut most = 0.0f64;
    for i in 0..weighed.len() {
        sum += weighed[i] as f64;
        if i >= window {
            sum -= weighed[i - window] as f64;
        }
        most = most.max(sum);
    }
    10.0 * ((most / window as f64) as f32).max(1e-9).log10()
}
