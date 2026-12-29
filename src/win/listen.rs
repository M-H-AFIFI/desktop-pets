//! Listens along with the speakers while something is playing, so the pets
//! can dance to the beat of it.
//!
//! What's played is read in snippets of a few milliseconds, straight from
//! the mix on its way to the speakers. Each snippet is boiled down to how
//! hard something was struck and how loud it was (see `music.rs`) and is
//! gone before the next one arrives. No sound is kept, written to a file or
//! sent anywhere, and the microphone is never touched.

use std::ffi::c_void;
use std::ptr::{null, null_mut};

use windows_sys::core::GUID;
use windows_sys::Win32::System::Com::CoTaskMemFree;

use super::audio::{activate, speakers, Com};
use crate::music::{Ear, Tempo, HOPS};

const IID_CLIENT: GUID = GUID::from_u128(0x1CB9AD4C_DBFA_4C32_B178_C2F568A703B2);
const IID_CAPTURE: GUID = GUID::from_u128(0xC8ADBD64_E71E_48A0_A4DE_185C395CD317);

// slots in the COM interfaces' function tables
const INITIALIZE: usize = 3; // IAudioClient::Initialize
const MIX_FORMAT: usize = 8; // IAudioClient::GetMixFormat
const START: usize = 10; // IAudioClient::Start
const STOP: usize = 11; // IAudioClient::Stop
const SERVICE: usize = 14; // IAudioClient::GetService
const GET_BUFFER: usize = 3; // IAudioCaptureClient::GetBuffer
const RELEASE_BUFFER: usize = 4; // IAudioCaptureClient::ReleaseBuffer
const NEXT_PACKET: usize = 5; // IAudioCaptureClient::GetNextPacketSize

const SHARED: i32 = 0; // AUDCLNT_SHAREMODE_SHARED
const LOOPBACK: u32 = 0x0002_0000; // AUDCLNT_STREAMFLAGS_LOOPBACK
const SILENT: u32 = 2; // AUDCLNT_BUFFERFLAGS_SILENT
/// Half a second, in the 100 ns steps Windows counts in. Plenty, since it's
/// emptied every frame.
const ROOM: i64 = 5_000_000;

type InitializeFn = unsafe extern "system" fn(*mut c_void, i32, u32, i64, i64, *const c_void, *const GUID) -> i32;
type FormatFn = unsafe extern "system" fn(*mut c_void, *mut *mut u8) -> i32;
type PlainFn = unsafe extern "system" fn(*mut c_void) -> i32;
type ServiceFn = unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> i32;
type NextFn = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
type GetFn = unsafe extern "system" fn(*mut c_void, *mut *mut u8, *mut u32, *mut u32, *mut u64, *mut u64) -> i32;
type LetGoFn = unsafe extern "system" fn(*mut c_void, u32) -> i32;

/// How samples are laid out in the mix.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Layout {
    rate: u32,
    channels: usize,
    /// Bytes from one moment to the next, all channels.
    step: usize,
    kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Float,
    Short,
}

impl Layout {
    /// Reads a WAVEFORMATEX, as raw bytes. `None` for anything but the two
    /// kinds of samples Windows mixes in.
    fn read(b: &[u8]) -> Option<Layout> {
        let two = |i: usize| b.get(i..i + 2).map(|v| u16::from_le_bytes([v[0], v[1]]));
        let four = |i: usize| b.get(i..i + 4).map(|v| u32::from_le_bytes([v[0], v[1], v[2], v[3]]));
        let mut tag = two(0)? as u32;
        if tag == 0xfffe {
            // the extended kind says what it holds further on
            tag = four(24)?;
        }
        let kind = match (tag, two(14)?) {
            (3, 32) => Kind::Float,
            (1, 16) => Kind::Short,
            _ => return None,
        };
        let l = Layout { rate: four(4)?, channels: two(2)? as usize, step: two(12)? as usize, kind };
        let size = if kind == Kind::Float { 4 } else { 2 };
        ((8_000..=768_000).contains(&l.rate) && l.channels > 0 && l.step >= l.channels * size).then_some(l)
    }

    /// One moment of sound with its first two channels mixed together.
    fn mono(&self, b: &[u8]) -> f32 {
        let n = self.channels.min(2);
        let sum: f32 = (0..n)
            .map(|c| match self.kind {
                Kind::Float => f32::from_le_bytes([b[c * 4], b[c * 4 + 1], b[c * 4 + 2], b[c * 4 + 3]]),
                Kind::Short => i16::from_le_bytes([b[c * 2], b[c * 2 + 1]]) as f32 / 32_768.0,
            })
            .sum();
        sum / n as f32
    }
}

/// An open line to the speakers' mix.
struct Line {
    client: Com,
    capture: Com,
    layout: Layout,
    ear: Ear,
    /// Seconds of sound we should have had by now but didn't get. When
    /// nothing plays, Windows sends nothing at all rather than silence.
    behind: f32,
}

impl Drop for Line {
    fn drop(&mut self) {
        unsafe {
            let stop: PlainFn = std::mem::transmute(self.client.method(STOP));
            stop(self.client.ptr());
        }
    }
}

impl Line {
    /// Needs COM started on this thread.
    unsafe fn open() -> Option<Line> {
        let client = activate(&speakers()?, &IID_CLIENT)?;
        let format: FormatFn = std::mem::transmute(client.method(MIX_FORMAT));
        let mut wave: *mut u8 = null_mut();
        if format(client.ptr(), &mut wave) < 0 || wave.is_null() {
            return None;
        }
        // 18 bytes, and as many more as the last two of those say
        let more = u16::from_le_bytes([*wave.add(16), *wave.add(17)]) as usize;
        let layout = Layout::read(std::slice::from_raw_parts(wave, 18 + more.min(64)));
        let init: InitializeFn = std::mem::transmute(client.method(INITIALIZE));
        let ok = layout.is_some() && init(client.ptr(), SHARED, LOOPBACK, ROOM, 0, wave.cast(), null()) >= 0;
        CoTaskMemFree(wave.cast());
        if !ok {
            return None;
        }
        let service: ServiceFn = std::mem::transmute(client.method(SERVICE));
        let capture = Com::make(|out| service(client.ptr(), &IID_CAPTURE, out))?;
        let start: PlainFn = std::mem::transmute(client.method(START));
        if start(client.ptr()) < 0 {
            return None;
        }
        let layout = layout?;
        Some(Line { client, capture, layout, ear: Ear::new(layout.rate as f32), behind: 0.0 })
    }

    /// Works through everything that has been played since last time and
    /// hands each strike to `heard`. False when the line has gone dead.
    unsafe fn drain(&mut self, dt: f32, mut heard: impl FnMut(f32, f32)) -> bool {
        let next: NextFn = std::mem::transmute(self.capture.method(NEXT_PACKET));
        let get: GetFn = std::mem::transmute(self.capture.method(GET_BUFFER));
        let let_go: LetGoFn = std::mem::transmute(self.capture.method(RELEASE_BUFFER));
        let at = self.capture.ptr();
        self.behind += dt;
        loop {
            let mut waiting = 0;
            if next(at, &mut waiting) < 0 {
                return false;
            }
            if waiting == 0 {
                break;
            }
            let (mut data, mut n, mut flags) = (null_mut(), 0, 0);
            if get(at, &mut data, &mut n, &mut flags, null_mut(), null_mut()) < 0 {
                return false;
            }
            if flags & SILENT != 0 || data.is_null() {
                for _ in 0..n {
                    if let Some((strike, level)) = self.ear.hear(0.0) {
                        heard(strike, level);
                    }
                }
            } else {
                let step = self.layout.step;
                for b in std::slice::from_raw_parts(data, n as usize * step).chunks_exact(step) {
                    if let Some((strike, level)) = self.ear.hear(self.layout.mono(b)) {
                        heard(strike, level);
                    }
                }
            }
            let_go(at, n);
            self.behind = (self.behind - n as f32 / self.layout.rate as f32).max(-0.1);
        }
        // a hiccup is made up for by the next packet; longer than that and
        // nothing is playing
        while self.behind > 0.12 {
            self.behind -= 1.0 / HOPS as f32;
            heard(0.0, 0.0);
        }
        true
    }
}

/// How long the line stays open after the music stops, in seconds.
const LINGER: f32 = 5.0;
/// How long to wait before trying a line that wouldn't open again.
const RETRY: f32 = 20.0;

/// Opens and closes the line as music comes and goes.
#[derive(Default)]
pub struct Listener {
    line: Option<Line>,
    quiet: f32,
    wait: f32,
}

impl Listener {
    pub fn is_open(&self) -> bool {
        self.line.is_some()
    }

    /// Something has started playing: starts listening, if it can.
    pub fn open(&mut self) -> bool {
        if self.line.is_none() && self.wait <= 0.0 {
            self.line = unsafe { Line::open() };
            self.quiet = 0.0;
            if self.line.is_none() {
                self.wait = RETRY;
            }
        }
        self.is_open()
    }

    pub fn close(&mut self) {
        self.line = None;
    }

    /// Passes on what was played in the last `dt` seconds. While `deaf`
    /// says so (the pets' own voices, or an app they don't dance to) it
    /// counts for nothing.
    pub fn follow(&mut self, tempo: &mut Tempo, dt: f32, deaf: Deaf) {
        self.wait = (self.wait - dt).max(0.0);
        let Some(line) = &mut self.line else { return };
        let mut loudest = 0.0f32;
        let alive = unsafe {
            line.drain(dt, |strike, level| {
                loudest = loudest.max(level);
                match deaf {
                    Deaf::No => tempo.push(strike, level),
                    Deaf::ToStrikes => tempo.push(0.0, level),
                    Deaf::Entirely => tempo.push(0.0, 0.0),
                }
            })
        };
        self.quiet = if loudest > 0.002 { 0.0 } else { self.quiet + dt };
        if !alive || self.quiet > LINGER {
            // gone quiet, or the speakers were unplugged
            self.line = None;
            self.wait = if alive { 0.0 } else { 1.0 };
        }
    }
}

/// What not to hear.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Deaf {
    No,
    ToStrikes,
    Entirely,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn format(tag: u16, channels: u16, rate: u32, bits: u16, sub: Option<u32>) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend(tag.to_le_bytes());
        b.extend(channels.to_le_bytes());
        b.extend(rate.to_le_bytes());
        b.extend((rate * channels as u32 * bits as u32 / 8).to_le_bytes());
        b.extend((channels * bits / 8).to_le_bytes());
        b.extend(bits.to_le_bytes());
        b.extend(if sub.is_some() { 22u16 } else { 0 }.to_le_bytes());
        if let Some(sub) = sub {
            b.extend(bits.to_le_bytes());
            b.extend(3u32.to_le_bytes());
            b.extend(sub.to_le_bytes());
            b.extend([0, 0, 0x10, 0, 0x80, 0, 0, 0xaa, 0, 0x38, 0x9b, 0x71]);
        }
        b
    }

    #[test]
    fn the_usual_mixes_are_understood() {
        let l = Layout::read(&format(0xfffe, 2, 48_000, 32, Some(3))).unwrap();
        assert_eq!((l.rate, l.channels, l.step, l.kind), (48_000, 2, 8, Kind::Float));
        let l = Layout::read(&format(0xfffe, 8, 96_000, 32, Some(3))).unwrap();
        assert_eq!((l.channels, l.step), (8, 32));
        assert_eq!(Layout::read(&format(1, 2, 44_100, 16, None)).unwrap().kind, Kind::Short);
        assert_eq!(Layout::read(&format(3, 1, 44_100, 32, None)).unwrap().channels, 1);
    }

    #[test]
    fn odd_ones_are_left_alone() {
        assert!(Layout::read(&format(0xfffe, 2, 48_000, 24, Some(1))).is_none());
        assert!(Layout::read(&format(85, 2, 48_000, 16, None)).is_none());
        assert!(Layout::read(&format(3, 0, 48_000, 32, None)).is_none());
        assert!(Layout::read(&format(3, 2, 0, 32, None)).is_none());
        assert!(Layout::read(&[1, 0, 2]).is_none());
        // an extended one that's been cut short
        assert!(Layout::read(&format(0xfffe, 2, 48_000, 32, Some(3))[..20]).is_none());
    }

    /// Put a song on and run this to see what it makes of it:
    /// `cargo test --release hears_what_is_playing -- --ignored --nocapture`
    #[test]
    #[ignore = "needs something playing"]
    fn hears_what_is_playing() {
        use windows_sys::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
        unsafe { CoInitializeEx(null(), COINIT_MULTITHREADED as u32) };
        let (mut ear, mut tempo) = (Listener::default(), Tempo::default());
        assert!(ear.open(), "couldn't listen to the speakers");
        println!("{:?}", ear.line.as_ref().map(|l| l.layout));
        let (start, mut last) = (std::time::Instant::now(), std::time::Instant::now());
        let mut hits = Vec::new();
        while start.elapsed().as_secs() < 15 {
            std::thread::sleep(std::time::Duration::from_millis(16));
            let dt = last.elapsed().as_secs_f32();
            last = std::time::Instant::now();
            ear.follow(&mut tempo, dt, Deaf::No);
            let b = tempo.beat();
            if b.hit {
                hits.push(start.elapsed().as_secs_f32());
            }
            if hits.len() % 8 == 1 && b.hit {
                println!("{:5.1} s: {:6.2} bpm, {:3.0}% sure", start.elapsed().as_secs_f32(), b.bpm, b.sure * 100.0);
            }
        }
        // how evenly the steps fall, once it's sure of itself
        let gap = 60.0 / tempo.beat().bpm;
        let steps: Vec<f32> = hits.windows(2).filter(|w| w[0] > 6.0).map(|w| (w[1] - w[0] - gap) * 1000.0).collect();
        println!("steps off by, in ms: {steps:.0?}");
        assert!(tempo.beat().steady(), "never found the beat");
    }

    #[test]
    fn left_and_right_are_mixed() {
        let l = Layout::read(&format(3, 2, 48_000, 32, None)).unwrap();
        let mut b = Vec::new();
        b.extend(0.5f32.to_le_bytes());
        b.extend((-0.25f32).to_le_bytes());
        assert_eq!(l.mono(&b), 0.125);
        let l = Layout::read(&format(1, 1, 48_000, 16, None)).unwrap();
        assert_eq!(l.mono(&(-16_384i16).to_le_bytes()), -0.5);
    }
}
