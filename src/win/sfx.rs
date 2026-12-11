//! Plays the pets' little sounds. They're made in memory by `crate::sound`,
//! so there are no sound files to ship, and only one plays at a time: a
//! bigger moment (a cheer, a thud) cuts off a smaller one (a boop).

use std::ptr::null;

use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

use crate::sound::{Sound, Voice};

/// Sounds closer together than this would just sound like noise.
const GAP: f64 = 0.12;
/// Our own sounds come out of the speakers too; the dancing ignores them
/// for this long after one ends.
const TAIL: f64 = 0.3;

pub struct Player {
    /// The WAV that's playing. Windows reads it while it plays, so it has
    /// to stay put until the sound is stopped or replaced.
    wav: Vec<u8>,
    until: f64,
    started: f64,
    priority: u8,
}

impl Player {
    pub fn new() -> Player {
        Player { wav: Vec::new(), until: f64::MIN, started: f64::MIN, priority: 0 }
    }

    /// Plays `sound` unless something more important is still playing.
    /// `now` is the app's clock in seconds.
    pub fn play(&mut self, now: f64, sound: Sound, voice: Voice, pitch: f32, volume: f32, seed: u64) {
        if volume <= 0.0 {
            return;
        }
        let playing = now < self.until;
        if playing && sound.priority() <= self.priority {
            return;
        }
        if now - self.started < GAP && sound.priority() <= self.priority {
            return;
        }
        self.stop();
        let samples = sound.samples(voice, pitch, seed);
        self.wav = crate::sound::to_wav(&samples, volume);
        let ok = unsafe { PlaySoundW(self.wav.as_ptr() as *const u16, 0 as _, SND_MEMORY | SND_ASYNC | SND_NODEFAULT) };
        if ok != 0 {
            self.started = now;
            self.until = now + samples.len() as f64 / crate::sound::RATE as f64;
            self.priority = sound.priority();
        }
    }

    /// True while one of our sounds is playing, or just finished.
    pub fn busy(&self, now: f64) -> bool {
        now < self.until + TAIL
    }

    pub fn stop(&mut self) {
        if !self.wav.is_empty() {
            // a null sound stops whatever this app is playing, and waits
            // until Windows has let go of the old buffer
            unsafe { PlaySoundW(null(), 0 as _, 0) };
            self.wav.clear();
        }
        self.until = f64::MIN;
        self.priority = 0;
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.stop();
    }
}
