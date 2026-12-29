//! Finds the beat in whatever is playing, so the pets can step on it.
//!
//! A pet that jumps when it *hears* a drum lands late: by the time the hit
//! has been noticed it's over. So this works out the tempo and where in the
//! bar the music is, and says when the *next* beat will fall. The pets jump
//! early and land on it.
//!
//! It goes in three steps:
//!
//! 1. [`Ear`] boils sound down to one number every 10 ms: how hard something
//!    was just struck (a drum, a plucked string, a new chord). The sound
//!    itself is dropped there and then; nothing keeps it, let alone saves it.
//! 2. [`Tempo`] keeps the last few seconds of those numbers and looks for
//!    the spacing at which they repeat, which is the tempo, and for the
//!    offset that lines up with the most of them, which is the beat.
//! 3. A clock runs at that tempo between looks. Small errors nudge it; it
//!    only jumps to a new place once the music has disagreed for a while,
//!    so one odd drum fill doesn't throw everybody off.

/// How many strikes a second [`Tempo`] works with.
pub const HOPS: usize = 100;
const HOP: f32 = 1.0 / HOPS as f32;

/// How much of the past the tempo is worked out from.
const KEEP: usize = 8 * HOPS;
/// How often it's worked out again.
const LOOK: usize = HOPS / 4;
/// It takes this much music before there's any point in guessing.
const WARM: usize = 2 * HOPS;

/// Tempos worth dancing at, in beats a minute. Anything outside is heard at
/// half or double speed, which is what people's feet do as well.
const SLOWEST: f32 = 62.0;
const FASTEST: f32 = 184.0;
/// Steps in the list of tempos tried, each about 1.1% faster than the last.
const TEMPOS: usize = 100;

/// Below this much level the room counts as quiet.
const FLOOR: f32 = 0.004;
/// Quiet for this long means the song is over, or paused.
const GONE: f32 = 1.2;

/// What the pets get told about the music, every frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Beat {
    /// How loud it is, 0 to 1. 0 means nothing is playing.
    pub level: f32,
    /// Beats a minute, or 0 while that isn't clear.
    pub bpm: f32,
    /// Seconds until the next beat.
    pub next: f32,
    /// Which beat is coming up, counted from when the music started.
    pub count: u32,
    /// How clear the beat is, 0 (guessing) to 1 (a drum machine).
    pub sure: f32,
    /// A beat fell inside this frame.
    pub hit: bool,
}

impl Beat {
    /// Seconds from one beat to the next.
    pub fn period(&self) -> f32 {
        if self.bpm > 0.0 {
            60.0 / self.bpm
        } else {
            0.0
        }
    }

    /// Clear enough to keep time to.
    pub fn steady(&self) -> bool {
        self.level > 0.0 && self.bpm > 0.0 && self.sure >= 0.4
    }

    /// Where we are between two beats: 0 on one, just under 1 before the next.
    pub fn phase(&self) -> f32 {
        let p = self.period();
        if p > 0.0 {
            (1.0 - self.next / p).clamp(0.0, 0.999)
        } else {
            0.0
        }
    }
}

/// Points in one look at the sound. At half the usual 48,000 samples a
/// second that's 21 ms, just long enough to tell a bass drum from a voice.
const LOOKS: usize = 512;
/// How many bands, from the bass up to the hiss of a cymbal, the sound is
/// split into.
const BANDS: usize = 20;

/// Listens to raw sound and keeps nothing but how hard things are struck.
///
/// Loudness alone won't do: released music is squashed so flat that the
/// volume barely moves when the drums come in. What does change is *where*
/// the sound is, so each stretch is split into bands and a strike is a band
/// that suddenly has more in it than it had 20 ms ago.
pub struct Ear {
    /// Samples (at half rate) that make up 10 ms.
    hop: f32,
    left: f32,
    /// The last 21 ms, as a ring.
    ring: [f32; LOOKS],
    at: usize,
    /// First half of a pair of samples, waiting for its other half.
    half: Option<f32>,
    /// Where each band ends, in steps of the transform.
    edges: [usize; BANDS + 1],
    /// How full each band was 10 and 20 ms ago.
    was: [[f32; BANDS]; 2],
    /// The fullest each band has been lately, so quiet songs and loud ones
    /// read the same.
    most: [f32; BANDS],
    peak: f32,
}

impl Ear {
    pub fn new(rate: f32) -> Ear {
        let rate = if rate.is_finite() { rate.clamp(16_000.0, 400_000.0) } else { 48_000.0 };
        let step = rate / 2.0 / LOOKS as f32;
        let mut edges = [0; BANDS + 1];
        // bands get wider as they go up, the way ears hear them
        let (lo, hi) = (35.0f32, 11_000.0f32);
        for (i, e) in edges.iter_mut().enumerate() {
            let hz = lo * (hi / lo).powf(i as f32 / BANDS as f32);
            *e = ((hz / step).round() as usize).clamp(1, LOOKS / 2 - 1);
        }
        for i in 1..=BANDS {
            edges[i] = edges[i].max((edges[i - 1] + 1).min(LOOKS / 2 - 1));
        }
        let hop = rate / 2.0 * HOP;
        Ear { hop, left: hop, ring: [0.0; LOOKS], at: 0, half: None, edges, was: [[0.0; BANDS]; 2], most: [0.05; BANDS], peak: 0.0 }
    }

    /// Takes one sample (left and right already mixed). Gives a strike and
    /// a level at the end of every 10 ms.
    pub fn hear(&mut self, s: f32) -> Option<(f32, f32)> {
        let s = if s.is_finite() { s } else { 0.0 };
        let Some(first) = self.half.take() else {
            self.half = Some(s);
            return None;
        };
        let v = (first + s) * 0.5;
        self.peak = self.peak.max(v.abs());
        self.ring[self.at] = v;
        self.at = (self.at + 1) % LOOKS;
        self.left -= 1.0;
        if self.left > 0.0 {
            return None;
        }
        self.left += self.hop;
        let level = std::mem::take(&mut self.peak).min(1.0);
        Some((self.strike(), level))
    }

    fn strike(&mut self) -> f32 {
        let mut re = [0.0f32; LOOKS];
        let mut im = [0.0f32; LOOKS];
        for (i, v) in re.iter_mut().enumerate() {
            // fade both ends, or the cut itself sounds like a click
            let w = 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / LOOKS as f32).cos();
            *v = self.ring[(self.at + i) % LOOKS] * w;
        }
        fft(&mut re, &mut im);
        let mut now = [0.0; BANDS];
        for b in 0..BANDS {
            let (from, to) = (self.edges[b], self.edges[b + 1].max(self.edges[b] + 1));
            let power: f32 = (from..to).map(|i| re[i] * re[i] + im[i] * im[i]).sum();
            let full = power.sqrt();
            self.most[b] = (self.most[b] * 0.9985).max(full).max(0.02);
            now[b] = (1.0 + 30.0 * full / self.most[b]).ln();
        }
        let mut strike = 0.0;
        for b in 0..BANDS {
            // compare with the neighbours too, so a sliding voice or a bent
            // guitar note isn't taken for a new one
            let before = self.was[1][b].max(self.was[1][b.saturating_sub(1)] * 0.9).max(self.was[1][(b + 1).min(BANDS - 1)] * 0.9);
            // the bass drum knows where the beat is, the cymbals mostly fill in
            let weight = match b {
                0..=4 => 3.0,
                17.. => 1.6,
                _ => 1.0,
            };
            strike += weight * (now[b] - before).max(0.0);
        }
        self.was = [now, self.was[0]];
        strike
    }
}

/// The plain fast Fourier transform, in place.
fn fft(re: &mut [f32; LOOKS], im: &mut [f32; LOOKS]) {
    let bits = LOOKS.trailing_zeros();
    for i in 0..LOOKS {
        let j = (i as u32).reverse_bits() as usize >> (32 - bits);
        if j > i {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= LOOKS {
        let turn = -std::f32::consts::TAU / len as f32;
        let (sr, si) = (turn.cos(), turn.sin());
        for start in (0..LOOKS).step_by(len) {
            let (mut wr, mut wi) = (1.0f32, 0.0f32);
            for i in start..start + len / 2 {
                let j = i + len / 2;
                let (tr, ti) = (re[j] * wr - im[j] * wi, re[j] * wi + im[j] * wr);
                (re[j], im[j]) = (re[i] - tr, im[i] - ti);
                (re[i], im[i]) = (re[i] + tr, im[i] + ti);
                (wr, wi) = (wr * sr - wi * si, wr * si + wi * sr);
            }
        }
        len *= 2;
    }
}

/// Makes strikes out of the volume mixer's meter, for when the app isn't
/// allowed to listen. The meter is one number, and on loud modern music it
/// hardly moves, so this finds the beat of a drum loop but not of much else.
#[derive(Default)]
pub struct Meter {
    was: f32,
    owed: f32,
}

impl Meter {
    /// Feeds a meter reading (0 to 1) taken `dt` seconds after the last.
    pub fn feed(&mut self, tempo: &mut Tempo, peak: f32, dt: f32) {
        let peak = tidy(peak).min(1.0);
        let loud = (1.0 + 30.0 * peak).ln();
        let mut strike = (loud - self.was).max(0.0);
        self.was = loud;
        self.owed = (self.owed + tidy(dt) * HOPS as f32).min(HOPS as f32 / 2.0);
        while self.owed >= 1.0 {
            self.owed -= 1.0;
            tempo.push(std::mem::take(&mut strike) * 12.0, peak);
        }
    }
}

/// Follows the tempo from strikes, and keeps time in between.
pub struct Tempo {
    /// The last few seconds of strikes, as a ring.
    past: Vec<f32>,
    at: usize,
    /// How many have gone in since the music started, up to `KEEP`.
    filled: usize,
    since_look: usize,
    /// Smoothed loudness, for the pets.
    level: f32,
    quiet: f32,
    /// Hops between beats, and hops until the next one.
    period: f32,
    next: f32,
    count: u32,
    sure: f32,
    /// Builds up while looks keep saying the clock is in the wrong place.
    doubt: f32,
    /// Builds up while they keep saying it's in the right one.
    agreed: f32,
    hit: bool,
    /// Working space, kept so looking doesn't allocate.
    line: Vec<f32>,
    flat: Vec<f32>,
    same: Vec<f32>,
}

/// Strikes averaging less than this aren't anybody playing anything. Even a
/// slow piano piece gets well past 1.
const FAINT: f32 = 0.4;
/// How fast the past stops mattering, in hops.
const FADE: f32 = 5.0 * HOPS as f32;
/// How late a strike is noticed, in hops, on average.
const LAG: f32 = 2.4;

/// Where a comb of beats lines up best with the strikes.
#[derive(Clone, Copy)]
struct Fit {
    period: f32,
    /// Hops since the last beat.
    since: f32,
    caught: f32,
}

/// Longest lag looked at: four beats of the slowest tempo.
const LAGS: usize = (4.0 * 60.0 * HOPS as f32 / SLOWEST) as usize + 2;

impl Default for Tempo {
    fn default() -> Self {
        Tempo {
            past: Vec::new(),
            at: 0,
            filled: 0,
            since_look: 0,
            level: 0.0,
            quiet: 0.0,
            period: 0.0,
            next: 0.0,
            count: 0,
            sure: 0.0,
            doubt: 0.0,
            agreed: 0.0,
            hit: false,
            line: Vec::new(),
            flat: Vec::new(),
            same: Vec::new(),
        }
    }
}

/// `v[at]` between two whole places.
fn between(v: &[f32], at: f32) -> f32 {
    let i = at as usize;
    if at < 0.0 || i + 1 >= v.len() {
        return 0.0;
    }
    let f = at - i as f32;
    v[i] * (1.0 - f) + v[i + 1] * f
}

impl Tempo {
    /// Forgets everything, as when the music stops or the speakers change.
    pub fn reset(&mut self) {
        *self = Tempo::default();
    }

    /// Takes the next 10 ms: how hard something was struck, and how loud
    /// it is.
    pub fn push(&mut self, strike: f32, level: f32) {
        let (strike, level) = (tidy(strike), tidy(level).min(1.0));
        self.level = if level > self.level { level } else { self.level + (level - self.level) * 0.08 };
        if level < FLOOR {
            self.quiet += HOP;
            if self.quiet > GONE && self.filled > 0 {
                self.reset();
                return;
            }
        } else {
            self.quiet = 0.0;
        }
        if self.filled == 0 && level < FLOOR {
            return;
        }
        if self.past.is_empty() {
            self.past = vec![0.0; KEEP];
            self.line = Vec::with_capacity(KEEP);
            self.flat = Vec::with_capacity(KEEP);
            self.same = vec![0.0; LAGS];
        }
        self.past[self.at] = strike;
        self.at = (self.at + 1) % KEEP;
        self.filled = (self.filled + 1).min(KEEP);
        if self.period > 0.0 {
            self.next -= 1.0;
            if self.next <= 0.0 {
                self.next += self.period;
                self.count += 1;
                self.hit = true;
            }
        }
        self.since_look += 1;
        if self.since_look >= LOOK && self.filled >= WARM {
            self.since_look = 0;
            self.look();
        }
    }

    /// What to tell the pets. Clears the "a beat fell" mark.
    pub fn beat(&mut self) -> Beat {
        if self.filled == 0 {
            return Beat::default();
        }
        let bpm = if self.period > 0.0 { 60.0 * HOPS as f32 / self.period } else { 0.0 };
        Beat {
            level: if self.level < FLOOR { 0.0 } else { self.level },
            bpm,
            next: self.next * HOP,
            count: self.count,
            sure: self.sure,
            hit: std::mem::take(&mut self.hit),
        }
    }

    /// Works out the tempo and the beat again from the last few seconds.
    fn look(&mut self) {
        // newest first, evened out a little so a drummer who isn't a
        // machine still lines up with themselves
        self.line.clear();
        let get = |i: usize| self.past[(self.at + KEEP - 1 - i) % KEEP];
        let get = |i: isize| if i >= 0 && (i as usize) < self.filled { get(i as usize) } else { 0.0 };
        for i in 0..self.filled as isize {
            self.line.push((get(i - 2) + get(i + 2)) * 0.16 + (get(i - 1) + get(i + 1)) * 0.21 + get(i) * 0.26);
        }
        let mean = self.line.iter().sum::<f32>() / self.line.len() as f32;
        if mean < FAINT {
            // a held note, or the hum of a fan: nothing is being struck
            self.sure = 0.0;
            self.agreed = 0.0;
            return;
        }
        for (i, v) in self.line.iter_mut().enumerate() {
            // one crash cymbal shouldn't outvote a bar of drums, and what
            // happened just now matters more than what happened long ago
            *v = (*v / mean).min(6.0) * (-(i as f32) / FADE).exp();
        }
        let (guess, clear) = self.guess_period();
        let fit = self.line_up(guess);
        self.settle(fit, clear);
    }

    /// The spacing at which the strikes repeat best, and how alike the
    /// repeats are (0 to 1).
    fn guess_period(&mut self) -> (f32, f32) {
        // the fading has to come after the average is taken off, or its own
        // slope looks like something that repeats
        let n = self.line.len();
        let fade = |i: usize| (-(i as f32) / FADE).exp();
        let avg = self.line.iter().enumerate().map(|(i, v)| v / fade(i)).sum::<f32>() / n as f32;
        self.flat.clear();
        self.flat.extend(self.line.iter().enumerate().map(|(i, v)| v - avg * fade(i)));
        let line = &self.flat;
        let lags = LAGS.min(n * 3 / 4);
        for lag in 0..lags {
            let sum: f32 = line[..n - lag].iter().zip(&line[lag..]).map(|(a, b)| a * b).sum();
            self.same[lag] = sum;
        }
        let zero = self.same[0].max(1e-6);
        let same = &self.same[..lags];
        let mut best = (f32::MIN, 60.0 * HOPS as f32 / 120.0, 0.0);
        for i in 0..=TEMPOS {
            let bpm = SLOWEST * (FASTEST / SLOWEST).powf(i as f32 / TEMPOS as f32);
            let p = 60.0 * HOPS as f32 / bpm;
            // two, three and four beats back should look alike as well
            let mut score = 0.0;
            let mut parts = 0.0;
            for k in 1..=4 {
                let lag = p * k as f32;
                if lag + 1.0 < lags as f32 {
                    let near = between(same, lag).max(between(same, lag - 0.6)).max(between(same, lag + 0.6));
                    score += near / zero;
                    parts += 1.0;
                }
            }
            if parts == 0.0 {
                continue;
            }
            // most songs sit around 120, so that settles a tie between a
            // tempo and its double
            let far = (bpm / 120.0).log2() / 0.8;
            let alike = score / parts;
            let mut score = alike * (-0.5 * far * far).exp();
            if self.period > 0.0 && (p / self.period - 1.0).abs() < 0.04 && score > 0.0 {
                score *= 1.0 + 0.25 * self.sure;
            }
            if score > best.0 {
                best = (score, p, alike);
            }
        }
        (best.1, best.2)
    }

    /// Lays a comb with teeth `guess` apart over the strikes, and slides and
    /// stretches it a little until it catches the most.
    fn line_up(&self, guess: f32) -> Fit {
        let mut best = Fit { period: guess, since: 0.0, caught: f32::MIN };
        for step in -6..=6 {
            let period = guess * (1.0 + step as f32 * 0.003);
            for since in 0..period as usize {
                best = self.better(best, period, since as f32);
            }
        }
        // then once more around there, with a finer comb
        let near = best;
        for step in -4..=4 {
            let period = near.period * (1.0 + step as f32 * 0.0006);
            for part in -4..=4 {
                best = self.better(best, period, near.since + part as f32 * 0.3);
            }
        }
        best
    }

    fn better(&self, best: Fit, period: f32, since: f32) -> Fit {
        let since = since.rem_euclid(period);
        let caught = self.comb(period, since);
        if caught > best.caught {
            Fit { period, since, caught }
        } else {
            best
        }
    }

    /// How much a comb with teeth `period` apart catches, the first tooth
    /// `since` hops ago.
    fn comb(&self, period: f32, since: f32) -> f32 {
        let n = self.line.len() as f32;
        let (mut sum, mut teeth) = (0.0, 0.0);
        let mut at = since;
        while at + 1.0 < n {
            sum += between(&self.line, at);
            teeth += (-at / FADE).exp();
            at += period;
        }
        sum / f32::max(teeth, 1e-6)
    }

    /// Moves the clock towards what the last look found.
    fn settle(&mut self, fit: Fit, clear: f32) {
        let sure = ((clear - 0.1) / 0.4).clamp(0.0, 1.0);
        let mut next = fit.period - fit.since - LAG;
        while next <= 0.0 {
            next += fit.period;
        }
        if self.period <= 0.0 {
            (self.period, self.next, self.sure, self.doubt) = (fit.period, next, sure, 0.0);
            return;
        }
        let same_tempo = (fit.period / self.period - 1.0).abs() < 0.04;
        // how far off the clock is, as part of a beat, -0.5 to 0.5
        let off = (next - self.next) / self.period;
        let off = off - off.round();
        if same_tempo && off.abs() < 0.18 {
            self.period += (fit.period - self.period) * 0.35;
            self.next += off * self.period * 0.35;
            if self.next <= 0.0 {
                self.next += self.period;
                self.count += 1;
                self.hit = true;
            }
            self.doubt = (self.doubt - 0.1).max(0.0);
            self.agreed = (self.agreed + 0.03).min(1.0);
            self.sure += (sure.max(self.agreed) - self.sure) * 0.3;
            return;
        }
        self.agreed = (self.agreed - 0.2).max(0.0);
        self.sure += (sure.max(self.agreed) - self.sure) * 0.3;
        // somewhere else fits better. By a lot, it's a new song; by a little,
        // it's a drum fill, and it takes a few seconds of that to budge us
        let mut since = self.period - self.next - LAG;
        while since < 0.0 {
            since += self.period;
        }
        let ours = (-1..=1).map(|d| self.comb(self.period, (since + d as f32).max(0.0))).fold(1e-6, f32::max);
        self.doubt += (fit.caught / ours - 1.03).clamp(0.0, 0.25);
        if self.doubt > 0.7 {
            (self.period, self.next, self.doubt) = (fit.period, next, 0.0);
            self.agreed = 0.0;
        }
    }
}

/// A reading that makes sense.
fn tidy(v: f32) -> f32 {
    if v.is_finite() {
        v.max(0.0)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What we promise in Settings and the README: the sound is worked through
    /// in memory and forgotten, never saved and never sent. All of that
    /// happens in these two files, so neither may have any way out.
    #[test]
    fn what_it_hears_goes_nowhere() {
        const WAYS_OUT: [&str; 14] = [
            "std::fs",
            "std::io",
            "std::net",
            "std::process",
            "File",
            "Write",
            "Http",
            "Internet",
            "Socket",
            "Clipboard",
            "print!",
            "println!",
            "static mut",
            "crate::stats",
        ];
        for (name, all) in [("music.rs", include_str!("music.rs")), ("win/listen.rs", include_str!("win/listen.rs"))] {
            let code = all.split("#[cfg(test)]").next().unwrap();
            let code: String = code.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
            for way in WAYS_OUT {
                assert!(!code.contains(way), "{name} has `{way}` in it");
            }
        }
    }
    use crate::rng::Rng;

    const RATE: f32 = 48_000.0;

    /// A band of three: a kick that thumps, a snare that hisses and a bass
    /// note under them, squashed flat the way released music is.
    struct Band {
        bpm: f64,
        t: f64,
        beat: f64,
        rng: Rng,
    }

    impl Band {
        fn new(bpm: f64) -> Band {
            Band { bpm, t: 0.0, beat: 0.0, rng: Rng::new(7) }
        }

        fn sample(&mut self) -> f32 {
            let since = (self.beat.fract() * 60.0 / self.bpm) as f32;
            let half = ((self.beat + 0.5).fract() * 60.0 / self.bpm) as f32;
            let kick = (std::f32::consts::TAU * (55.0 * since + 6.0 * (1.0 - (-since * 40.0).exp()))).sin() * (-since * 14.0).exp();
            let noise = self.rng.range(-1.0, 1.0);
            let snare = if self.beat as u32 % 2 == 1 { noise * (-since * 22.0).exp() } else { 0.0 };
            let hat = noise * 0.25 * (-half * 60.0).exp();
            let bass = 0.4 * (std::f64::consts::TAU * 82.0 * self.t).sin() as f32;
            self.t += 1.0 / RATE as f64;
            self.beat += self.bpm / 60.0 / RATE as f64;
            ((kick * 1.4 + snare + hat + bass) * 2.0).tanh() * 0.95
        }
    }

    /// Plays `secs` of the band. Gives how far each beat was called from
    /// the true one, in seconds, once it has had `settle` seconds.
    fn play(tempo: &mut Tempo, ear: &mut Ear, band: &mut Band, secs: f32, settle: f32) -> Vec<f32> {
        let mut out = Vec::new();
        for i in 0..(secs * RATE) as usize {
            let s = band.sample();
            if let Some((strike, level)) = ear.hear(s) {
                tempo.push(strike, level);
                if tempo.beat().hit && i as f32 / RATE > settle {
                    let part = band.beat - band.beat.round();
                    out.push((part * 60.0 / band.bpm) as f32);
                }
            }
        }
        out
    }

    #[test]
    fn steps_land_on_the_beat_at_any_tempo() {
        for bpm in [72.0, 90.5, 118.0, 128.0, 150.0, 174.0] {
            let (mut tempo, mut ear, mut band) = (Tempo::default(), Ear::new(RATE), Band::new(bpm));
            let off = play(&mut tempo, &mut ear, &mut band, 14.0, 5.0);
            let b = tempo.beat();
            let times = b.bpm / bpm as f32;
            assert!((times - times.round().max(1.0)).abs() < 0.006, "{bpm} came out as {}", b.bpm);
            assert!(b.steady(), "{bpm}: only {} sure", b.sure);
            let worst = off.iter().map(|e| e.abs()).fold(0.0, f32::max);
            let gap = 60.0 / bpm as f32;
            // half a beat out would be a pet clapping on the off-beat
            assert!(worst < 0.03 || (times > 1.5 && worst < gap * 0.5 + 0.03), "{bpm}: {worst:.3} s off");
        }
    }

    #[test]
    fn it_follows_a_change_of_tempo() {
        let (mut tempo, mut ear, mut band) = (Tempo::default(), Ear::new(RATE), Band::new(100.0));
        play(&mut tempo, &mut ear, &mut band, 10.0, 0.0);
        assert!((tempo.beat().bpm - 100.0).abs() < 1.0);
        band.bpm = 128.0;
        let off = play(&mut tempo, &mut ear, &mut band, 14.0, 7.0);
        assert!((tempo.beat().bpm - 128.0).abs() < 1.0, "{}", tempo.beat().bpm);
        assert!(off.iter().all(|e| e.abs() < 0.03), "{off:?}");
    }

    #[test]
    fn a_pause_is_noticed_and_the_song_picked_up_again() {
        let (mut tempo, mut ear, mut band) = (Tempo::default(), Ear::new(RATE), Band::new(120.0));
        play(&mut tempo, &mut ear, &mut band, 8.0, 0.0);
        for _ in 0..2 * HOPS {
            tempo.push(0.0, 0.0);
        }
        assert_eq!(tempo.beat(), Beat::default(), "nothing is playing");
        band.beat = 0.7; // it comes back at some other moment
        let off = play(&mut tempo, &mut ear, &mut band, 8.0, 4.0);
        assert!(off.len() >= 7 && off.iter().all(|e| e.abs() < 0.03), "{off:?}");
    }

    #[test]
    fn a_quiet_start_isnt_held_against_the_song() {
        let (mut tempo, mut ear, mut band) = (Tempo::default(), Ear::new(RATE), Band::new(118.0));
        // a held note that slowly swells, then the drums
        for i in 0..(6.0 * RATE) as usize {
            let t = i as f32 / RATE;
            let s = (std::f32::consts::TAU * 220.0 * t).sin() * 0.05 * (t / 6.0);
            if let Some((strike, level)) = ear.hear(s) {
                tempo.push(strike, level);
            }
        }
        assert!(!tempo.beat().steady(), "there is no beat yet");
        let off = play(&mut tempo, &mut ear, &mut band, 10.0, 5.0);
        assert!(off.iter().all(|e| e.abs() < 0.03), "{off:?}");
    }

    #[test]
    fn hiss_has_no_beat() {
        let (mut tempo, mut ear, mut rng) = (Tempo::default(), Ear::new(RATE), Rng::new(3));
        let mut steady = 0;
        for _ in 0..(20.0 * RATE) as usize {
            if let Some((strike, level)) = ear.hear(rng.range(-0.3, 0.3)) {
                tempo.push(strike, level);
                steady += tempo.beat().steady() as u32;
            }
        }
        assert!(steady < 2 * HOPS as u32, "danced to hiss for {} s", steady as f32 / HOPS as f32);
    }

    #[test]
    fn silence_costs_nothing_and_says_nothing() {
        let mut tempo = Tempo::default();
        for _ in 0..1000 {
            tempo.push(0.0, 0.0);
        }
        assert_eq!(tempo.beat(), Beat::default());
        assert!(tempo.past.is_empty(), "no room is taken until something plays");
    }

    #[test]
    fn odd_readings_are_shrugged_off() {
        let (mut tempo, mut ear) = (Tempo::default(), Ear::new(f32::NAN));
        for i in 0..100_000 {
            let s = match i % 4 {
                0 => f32::NAN,
                1 => f32::INFINITY,
                2 => -9e9,
                _ => 0.2,
            };
            if let Some((strike, level)) = ear.hear(s) {
                tempo.push(strike, level);
            }
        }
        let b = tempo.beat();
        assert!(b.level.is_finite() && b.bpm.is_finite() && b.next.is_finite() && b.sure.is_finite());
    }

    #[test]
    fn the_mixers_meter_still_finds_a_drum_loop() {
        let (mut tempo, mut meter) = (Tempo::default(), Meter::default());
        let mut t = 0.0f32;
        while t < 12.0 {
            let since = t % 0.5;
            meter.feed(&mut tempo, 0.1 + 0.7 * (-since * 12.0).exp(), 1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        let b = tempo.beat();
        assert!((b.bpm - 120.0).abs() < 1.5, "{}", b.bpm);
        assert!(b.steady());
    }

    #[test]
    fn the_phase_runs_from_beat_to_beat() {
        let b = Beat { level: 0.5, bpm: 120.0, next: 0.5, count: 4, sure: 1.0, hit: false };
        assert_eq!(b.phase(), 0.0);
        assert!((Beat { next: 0.125, ..b }.phase() - 0.75).abs() < 1e-5);
        assert_eq!(Beat::default().phase(), 0.0);
    }
}
