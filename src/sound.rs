//! The pets' little sounds. Every one of them is made right here: small
//! voices that open and close like a mouth, plucked notes, pats and puffs
//! of air. So there are no sound files to ship and nothing borrowed from
//! anywhere else. The result is a ready-to-play WAV in memory.
//!
//! They play next to someone who's working, so they're kept soft: nothing
//! starts sharply, nothing is shrill, no pet is louder than another, and
//! [`Manners`] keeps a busy taskbar from chattering.

mod synth;
mod voice;

pub use voice::{Mood, Voice};

use synth::Synth;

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
    /// A little tune to itself when it's content.
    Hum,
    /// Feeling a bit lonely.
    Sigh,
    /// A soft, pleased coo while being petted.
    Coo,
    /// Cross about being thrown around.
    Huff,
    /// Startled by something.
    Gasp,
    /// Spinning on the spot.
    Whirl,
    /// Rolling along the floor.
    Roll,
    /// Turning a page.
    Page,
    /// Ate too fast.
    Hiccup,
    /// A tiny snore in a deep nap.
    Snore,
    /// A soft pet landing with a squish.
    Squish,
    /// A long wolfy "awoo" at the moon.
    Howl,
    /// Kicked a ball along the floor.
    Kick,
    /// A paper plane leaving its paw.
    Swoosh,
    /// Watering a flower.
    Drip,
    /// Scribbling or painting something.
    Scribble,
    /// A camera going off.
    Shutter,
    /// A coin dropping into the till.
    Coin,
    /// A bright little "oh!" when it works something out.
    Idea,
    /// Toy blocks tumbling over.
    Clatter,
    /// A sip of something warm, then "ahh".
    Sip,
    /// A quick roll on a little drum, then a cymbal tap.
    Drum,
    /// A film clapperboard snapping shut.
    Clack,
    /// Ticking something off a list.
    Tick,
    /// Unfolding a paper map.
    Rustle,
    /// A pot bubbling away on the stove.
    Simmer,
    /// A yo-yo running down its string and back.
    Zip,
    /// A kite catching the wind.
    Flutter,
    /// Two paws meeting in a high five.
    Clap,
    /// Breathing slowly while asleep.
    Breathe,
    /// Mumbling in its sleep.
    Dream,
    /// A wolf's short, happy "awoo".
    Yelp,
    /// A wolf whining when it's been left alone.
    Whine,
    /// Out of breath after a run.
    Pant,
    /// A wolf's play growl.
    Growl,
    /// Winding up before a dash.
    Rev,
    /// Climbing into a warm bath.
    Splash,
    /// A big roar that comes out small.
    Rawr,
}

impl Sound {
    pub const ALL: [Sound; 57] = [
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
        Sound::Hum,
        Sound::Sigh,
        Sound::Coo,
        Sound::Huff,
        Sound::Gasp,
        Sound::Whirl,
        Sound::Roll,
        Sound::Page,
        Sound::Hiccup,
        Sound::Snore,
        Sound::Squish,
        Sound::Howl,
        Sound::Kick,
        Sound::Swoosh,
        Sound::Drip,
        Sound::Scribble,
        Sound::Shutter,
        Sound::Coin,
        Sound::Idea,
        Sound::Clatter,
        Sound::Sip,
        Sound::Drum,
        Sound::Clack,
        Sound::Tick,
        Sound::Rustle,
        Sound::Simmer,
        Sound::Zip,
        Sound::Flutter,
        Sound::Clap,
        Sound::Breathe,
        Sound::Dream,
        Sound::Yelp,
        Sound::Whine,
        Sound::Pant,
        Sound::Growl,
        Sound::Rev,
        Sound::Splash,
        Sound::Rawr,
    ];

    /// By its name in lower case, as the pet files write it.
    pub fn from_key(key: &str) -> Option<Sound> {
        Sound::ALL.into_iter().find(|s| format!("{s:?}").eq_ignore_ascii_case(key))
    }

    /// When two sounds want to play at once, the bigger moment wins.
    pub fn priority(self) -> u8 {
        match self {
            Sound::Boop | Sound::Tap | Sound::Coo | Sound::Page | Sound::Snore | Sound::Drip | Sound::Scribble | Sound::Sip => 1,
            Sound::Tick | Sound::Rustle | Sound::Simmer | Sound::Zip | Sound::Flutter => 1,
            Sound::Breathe | Sound::Dream | Sound::Pant => 1,
            Sound::Whine | Sound::Growl | Sound::Rev | Sound::Splash => 2,
            Sound::Yelp | Sound::Rawr => 3,
            Sound::Shutter | Sound::Idea | Sound::Drum | Sound::Clack => 2,
            Sound::Hello | Sound::Wake | Sound::Boing | Sound::Pop | Sound::Yawn => 2,
            Sound::Hum | Sound::Sigh | Sound::Hiccup | Sound::Gasp | Sound::Squish | Sound::Kick | Sound::Swoosh => 2,
            Sound::Pickup | Sound::Land | Sound::Munch | Sound::Whee | Sound::Giggle | Sound::Sneeze => 3,
            Sound::Huff | Sound::Whirl | Sound::Roll | Sound::Howl | Sound::Clatter | Sound::Clap => 3,
            Sound::Coin => 4,
            Sound::Fall | Sound::Thud | Sound::Welcome => 4,
            Sound::Cheer | Sound::Ding | Sound::Chime => 5,
        }
    }

    /// How long the pet's mouth moves for, when it's the one speaking.
    pub fn spoken(self) -> Option<f32> {
        match self {
            Sound::Yelp | Sound::Boop => Some(0.3),
            Sound::Hello | Sound::Wake | Sound::Coo | Sound::Huff | Sound::Growl => Some(0.5),
            Sound::Whine | Sound::Welcome | Sound::Cheer => Some(0.75),
            _ => None,
        }
    }

    /// Goes with something the pet does by itself, over and over. These are
    /// the ones that could get on your nerves, so they're spaced out.
    fn ambient(self) -> bool {
        matches!(
            self,
            Sound::Tap
                | Sound::Hum
                | Sound::Sigh
                | Sound::Page
                | Sound::Snore
                | Sound::Drip
                | Sound::Scribble
                | Sound::Shutter
                | Sound::Coin
                | Sound::Clatter
                | Sound::Sip
                | Sound::Drum
                | Sound::Clack
                | Sound::Tick
                | Sound::Rustle
                | Sound::Simmer
                | Sound::Zip
                | Sound::Flutter
                | Sound::Breathe
                | Sound::Dream
                | Sound::Pant
                | Sound::Kick
                | Sound::Roll
                | Sound::Swoosh
        )
    }

    /// How loud it's meant to be, in dB.
    fn level(self) -> f32 {
        match self {
            Sound::Breathe | Sound::Snore | Sound::Dream | Sound::Simmer => -30.0,
            s if s.ambient() => -25.0,
            Sound::Cheer | Sound::Chime | Sound::Ding | Sound::Welcome => -18.5,
            _ => -20.5,
        }
    }

    /// The raw samples, -1 to 1, in the pet's own `voice`. `pitch` makes
    /// small pets squeakier and big ones lower; 1.0 is the middle. Every
    /// `seed` comes out a little different.
    pub fn samples(self, voice: Voice, pitch: f32, seed: u64) -> Vec<f32> {
        let mut s = Synth::new(seed, voice.throat(), pitch);
        let pick = s.rng.next_u64();
        match self {
            Sound::Boop => match pick % 4 {
                0 => voice.speak(&mut s, Mood::Ask, 0.0),
                _ => voice.speak(&mut s, Mood::Short, 0.0),
            },
            Sound::Wake => voice.speak(&mut s, Mood::Ask, 0.0),
            Sound::Pickup => s.sing(0.0, 0.27, [380.0, 520.0, 740.0], 0.5),
            Sound::Fall => s.sing(0.0, 0.6, [820.0, 640.0, 330.0], 0.45),
            Sound::Land => {
                s.pat(0.0, 0.16, 190.0, 90.0, 0.8);
                s.puff(0.0, 0.1, 0.12, (700.0, 400.0));
            }
            Sound::Thud => {
                s.pat(0.0, 0.22, 165.0, 70.0, 0.9);
                s.puff(0.0, 0.14, 0.16, (700.0, 350.0));
                // a small "oof"
                s.sing(0.12, 0.17, [470.0, 420.0, 320.0], 0.3);
            }
            Sound::Boing => s.slide(0.0, 0.34, 260.0, 540.0, 0.5, (15.0, 0.07)),
            Sound::Hello => voice.speak(&mut s, Mood::Happy, 0.0),
            Sound::Munch => {
                for i in 0..3 {
                    let at = i as f32 * 0.16;
                    s.puff(at, 0.08, 0.3, (1500.0, 900.0));
                    s.pat(at + 0.01, 0.08, 260.0, 170.0, 0.3);
                }
                s.sing(0.5, 0.2, [430.0, 520.0, 440.0], 0.25);
            }
            Sound::Chime => {
                s.pluck(0.0, 0.8, 659.3, 0.4);
                s.pluck(0.2, 0.65, 880.0, 0.34);
            }
            Sound::Cheer => {
                // up a chord, on a thumb piano, and a word of its own on top
                for (i, f) in [392.0, 523.3, 659.3, 784.0].into_iter().enumerate() {
                    s.pluck(i as f32 * 0.1, 0.5, f, 0.34);
                }
                voice.speak(&mut s, Mood::Short, 0.42);
            }
            Sound::Ding => {
                s.pluck(0.0, 0.55, 784.0, 0.36);
                s.pluck(0.17, 0.65, 987.8, 0.32);
            }
            Sound::Welcome => {
                for (i, f) in [523.3, 659.3, 587.3, 784.0].into_iter().enumerate() {
                    let len = if i == 3 { 0.28 } else { 0.12 };
                    s.sing(i as f32 * 0.115, len, [f * 0.96, f, f * 0.98], 0.42);
                }
            }
            Sound::Whee => s.sing(0.0, 0.42, [420.0, 700.0, 820.0], 0.5),
            Sound::Giggle => {
                // real giggles start high and tumble down
                let n = 3 + pick % 3;
                for i in 0..n {
                    let f = 740.0 - i as f32 * 38.0 + s.rng.range(-20.0, 20.0);
                    let at = i as f32 * 0.115;
                    s.puff(at, 0.05, 0.04, (1500.0, 1200.0));
                    s.sing(at + 0.015, 0.1, [f * 0.92, f, f * 0.84], 0.45);
                }
            }
            Sound::Sneeze => {
                // the breath in, then a very small "choo"
                s.sing(0.0, 0.22, [430.0, 520.0, 640.0], 0.25);
                s.puff(0.25, 0.14, 0.34, (2000.0, 1100.0));
                s.sing(0.26, 0.2, [700.0, 600.0, 460.0], 0.4);
            }
            Sound::Yawn => voice.speak(&mut s, Mood::Sleepy, 0.0),
            Sound::Pop => {
                s.slide(0.0, 0.07, 300.0, 620.0, 0.4, (0.0, 0.0));
                voice.speak(&mut s, Mood::Short, 0.08);
            }
            Sound::Tap => s.pat(0.0, 0.09, 330.0, 230.0, 0.5),
            Sound::Hum => {
                // one of a few little tunes, hummed in its own voice
                const TUNES: [[f32; 4]; 5] = [
                    [392.0, 440.0, 392.0, 329.6],
                    [329.6, 392.0, 440.0, 392.0],
                    [440.0, 392.0, 349.2, 392.0],
                    [392.0, 523.3, 493.9, 392.0],
                    [349.2, 440.0, 523.3, 440.0],
                ];
                let tune = TUNES[(pick % 5) as usize];
                for (i, f) in tune.into_iter().enumerate() {
                    let len = if i == 3 { 0.28 } else { 0.21 };
                    s.sing(i as f32 * 0.19, len, [f * 0.98, f, f], 0.35);
                }
            }
            Sound::Sigh => voice.speak(&mut s, Mood::Sleepy, 0.0),
            Sound::Coo => voice.speak(&mut s, if pick % 2 == 0 { Mood::Ask } else { Mood::Happy }, 0.0),
            Sound::Huff => voice.speak(&mut s, Mood::Grumpy, 0.0),
            Sound::Gasp => {
                s.puff(0.0, 0.1, 0.08, (900.0, 1400.0));
                voice.speak(&mut s, Mood::Short, 0.04);
            }
            Sound::Whirl => {
                s.slide(0.0, 0.44, 330.0, 640.0, 0.22, (9.0, 0.05));
                s.puff(0.0, 0.44, 0.12, (600.0, 1300.0));
                s.sing(0.36, 0.2, [600.0, 740.0, 700.0], 0.35);
            }
            Sound::Roll => {
                s.slide(0.0, 0.44, 150.0, 125.0, 0.3, (13.0, 0.1));
                s.puff(0.0, 0.44, 0.12, (420.0, 360.0));
                s.sing(0.38, 0.18, [560.0, 680.0, 640.0], 0.25);
            }
            Sound::Page => {
                s.puff(0.0, 0.13, 0.2, (1300.0, 2100.0));
                s.puff(0.1, 0.08, 0.1, (1700.0, 1200.0));
            }
            Sound::Hiccup => voice.speak(&mut s, Mood::Short, 0.0),
            Sound::Snore => {
                s.puff(0.0, 0.42, 0.22, (380.0, 520.0));
                s.slide(0.0, 0.4, 118.0, 132.0, 0.16, (22.0, 0.12));
                // and the little whistle on the way out
                s.slide(0.46, 0.3, 620.0, 700.0, 0.05, (5.0, 0.02));
            }
            Sound::Squish => {
                s.pat(0.0, 0.2, 230.0, 120.0, 0.5);
                s.sing(0.02, 0.19, [380.0, 330.0, 420.0], 0.3);
            }
            Sound::Howl => {
                // up into the long note, hold it, and let it fall away
                s.sing(0.0, 0.84, [340.0, 600.0, 380.0], 0.45);
            }
            Sound::Kick => {
                s.pat(0.0, 0.11, 240.0, 120.0, 0.6);
                s.sing(0.1, 0.13, [540.0, 640.0, 600.0], 0.2);
            }
            Sound::Swoosh => s.puff(0.0, 0.4, 0.3, (1500.0, 600.0)),
            Sound::Drip => {
                for (i, f) in [560.0, 680.0, 520.0].into_iter().enumerate() {
                    s.slide(i as f32 * 0.14, 0.08, f * 0.7, f * 1.25, 0.3, (0.0, 0.0));
                }
            }
            Sound::Scribble => {
                for (at, len) in [(0.0, 0.1), (0.12, 0.08), (0.22, 0.13)] {
                    s.puff(at, len, 0.2, (1700.0, 1300.0));
                }
            }
            Sound::Shutter => {
                // the click open and the clack shut
                s.pat(0.0, 0.07, 560.0, 400.0, 0.26);
                s.puff(0.0, 0.07, 0.16, (1700.0, 1400.0));
                s.pat(0.09, 0.07, 420.0, 280.0, 0.35);
                s.puff(0.09, 0.05, 0.14, (1500.0, 1000.0));
            }
            Sound::Coin => {
                s.pluck(0.0, 0.25, 784.0, 0.28);
                s.pluck(0.09, 0.5, 1046.5, 0.24);
            }
            Sound::Idea => {
                s.sing(0.0, 0.15, [500.0, 640.0, 740.0], 0.35);
                s.pluck(0.13, 0.5, 1046.5, 0.24);
            }
            Sound::Clatter => {
                // a handful of wooden blocks, each a little after the last
                for i in 0..5 {
                    let at = i as f32 * 0.075 + s.rng.range(0.0, 0.025);
                    let f = s.rng.range(300.0, 460.0);
                    s.pat(at, 0.1, f, f * 0.8, 0.4);
                }
            }
            Sound::Sip => {
                s.puff(0.0, 0.2, 0.12, (900.0, 1500.0));
                // ahh
                s.sing(0.26, 0.36, [520.0, 480.0, 390.0], 0.3);
            }
            Sound::Drum => {
                // ba-da-dum, with fingertips
                for (at, f, amp) in [(0.0, 210.0, 0.5), (0.1, 235.0, 0.4), (0.21, 170.0, 0.6)] {
                    s.pat(at, 0.17, f, f * 0.7, amp);
                }
                s.puff(0.32, 0.22, 0.05, (2200.0, 1800.0));
            }
            Sound::Clack => {
                s.pat(0.0, 0.08, 520.0, 380.0, 0.4);
                s.puff(0.0, 0.05, 0.2, (1700.0, 1100.0));
            }
            Sound::Tick => {
                s.puff(0.0, 0.07, 0.16, (1400.0, 1900.0));
                s.pluck(0.07, 0.25, 880.0, 0.2);
            }
            Sound::Rustle => {
                for i in 0..4 {
                    let at = i as f32 * 0.09 + s.rng.range(0.0, 0.03);
                    let hz = s.rng.range(1100.0, 1900.0);
                    s.puff(at, 0.12, 0.18, (hz, hz * 0.8));
                }
            }
            Sound::Simmer => {
                // a few bubbles coming up through the soup
                for i in 0..5 {
                    let at = i as f32 * 0.13 + s.rng.range(0.0, 0.05);
                    let f = s.rng.range(260.0, 420.0);
                    s.slide(at, 0.08, f, f * 1.5, 0.2, (0.0, 0.0));
                }
            }
            Sound::Zip => {
                s.slide(0.0, 0.26, 560.0, 300.0, 0.2, (22.0, 0.03));
                s.slide(0.27, 0.24, 300.0, 560.0, 0.2, (22.0, 0.03));
            }
            Sound::Flutter => {
                // small wings, or a kite's tail
                for i in 0..6 {
                    s.puff(i as f32 * 0.075, 0.07, 0.2 - i as f32 * 0.02, (1000.0, 700.0));
                }
            }
            Sound::Clap => {
                s.puff(0.0, 0.07, 0.34, (1500.0, 1000.0));
                s.pat(0.0, 0.08, 420.0, 300.0, 0.25);
                voice.speak(&mut s, Mood::Short, 0.13);
            }
            Sound::Breathe => {
                // in, and a longer, softer out
                s.puff(0.0, 0.34, 0.24, (500.0, 800.0));
                s.puff(0.36, 0.48, 0.2, (760.0, 420.0));
            }
            Sound::Dream => {
                // three sleepy syllables that don't make any sense
                for (i, f) in [[430.0, 470.0, 450.0], [480.0, 420.0, 400.0], [400.0, 380.0, 340.0]].into_iter().enumerate() {
                    s.sing(i as f32 * 0.2, 0.2, f, 0.25);
                }
            }
            Sound::Yelp => s.sing(0.0, 0.5, [440.0, 740.0, 520.0], 0.45),
            Sound::Whine => s.sing(0.0, 0.62, [620.0, 700.0, 450.0], 0.3),
            Sound::Pant => {
                for i in 0..4 {
                    s.puff(i as f32 * 0.17, 0.13, 0.22, (900.0, 700.0));
                }
            }
            Sound::Growl => {
                // more of a purr with an attitude, then a little "rf"
                s.slide(0.0, 0.42, 150.0, 170.0, 0.3, (24.0, 0.12));
                s.sing(0.4, 0.15, [480.0, 460.0, 380.0], 0.4);
            }
            Sound::Rev => {
                s.slide(0.0, 0.6, 190.0, 480.0, 0.25, (17.0, 0.06));
                s.puff(0.0, 0.6, 0.08, (500.0, 1100.0));
            }
            Sound::Splash => {
                s.puff(0.0, 0.24, 0.34, (1600.0, 700.0));
                for (i, f) in [420.0, 560.0, 480.0].into_iter().enumerate() {
                    s.slide(0.14 + i as f32 * 0.1, 0.08, f * 0.8, f * 1.3, 0.16, (0.0, 0.0));
                }
                // and a happy sigh
                s.sing(0.48, 0.32, [500.0, 460.0, 380.0], 0.25);
            }
            Sound::Rawr => {
                s.sing(0.0, 0.2, [330.0, 420.0, 470.0], 0.4);
                s.sing(0.18, 0.4, [480.0, 520.0, 360.0], 0.5);
            }
        }
        s.finish(self.level())
    }
}

impl Voice {
    /// One call on its own, as in the sound preview.
    #[cfg(test)]
    fn said(self, mood: Mood, pitch: f32, seed: u64) -> Vec<f32> {
        let mut s = Synth::new(seed, self.throat(), pitch);
        self.speak(&mut s, mood, 0.0);
        s.finish(if mood == Mood::Sleepy { -23.5 } else { -20.5 })
    }
}

/// Keeps the pets from chattering. Things you do always get an answer, only
/// softer when you keep at it. Little noises the pets make by themselves
/// wait their turn, and the more pets are out, the longer the turns.
#[derive(Default)]
pub struct Manners {
    /// What was heard lately: when, and how many times running.
    heard: Vec<(Sound, f64, u32)>,
    /// When the next little noise may come.
    next: f64,
}

/// Seconds between little noises with one pet out.
const TURN: f64 = 3.0;
/// After this long a sound counts as new again.
const FORGET: f64 = 12.0;

impl Manners {
    /// How loud `sound` may be right now, 0 to 1, or `None` for not at all.
    pub fn allow(&mut self, now: f64, sound: Sound, pets: usize) -> Option<f32> {
        self.heard.retain(|h| now - h.1 < FORGET);
        let crowd = 1.0 + 0.45 * (pets.max(1) - 1) as f64;
        let before = self.heard.iter().position(|h| h.0 == sound);
        if sound.ambient() {
            let again = before.is_some_and(|i| now - self.heard[i].1 < TURN * 1.6 * crowd);
            if now < self.next || again {
                return None;
            }
            self.next = now + TURN * crowd;
        }
        let times = match before {
            Some(i) => {
                let h = &mut self.heard[i];
                *h = (sound, now, h.2 + 1);
                h.2
            }
            None => {
                self.heard.push((sound, now, 0));
                0
            }
        };
        Some(0.86f32.powi(times.min(5) as i32))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_short_and_in_range() {
        for (s, voice) in Sound::ALL.into_iter().flat_map(|s| Voice::ALL.map(|v| (s, v))) {
            let samples = s.samples(voice, 1.0, 7);
            let secs = samples.len() as f32 / RATE as f32;
            // short enough never to set off the dancing, which waits for 1.2 s of sound
            assert!(secs > 0.05 && secs <= 0.9, "{s:?} is {secs} s");
            assert!(samples.iter().all(|v| v.is_finite() && v.abs() <= 1.0), "{s:?}");
            assert!(samples.iter().any(|v| v.abs() > 0.02), "{s:?} is silent");
            // starts and ends quietly, so there's no click
            assert!(samples[0].abs() < 0.01, "{s:?} starts with a click");
            assert!(samples[samples.len() - 1].abs() < 0.01, "{s:?} ends with a click");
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
        let a = Sound::Boop.samples(Voice::Plain, 1.0, 1);
        let b = Sound::Boop.samples(Voice::Plain, 1.3, 1);
        assert_ne!(a, b);
    }

    #[test]
    fn every_voice_sounds_different() {
        let all: Vec<Vec<f32>> = Voice::ALL.iter().map(|&v| Sound::Hello.samples(v, 1.0, 3)).collect();
        for i in 0..all.len() {
            for j in i + 1..all.len() {
                assert_ne!(all[i], all[j], "{:?} and {:?} sound the same", Voice::ALL[i], Voice::ALL[j]);
            }
        }
        // the thuds and bells are the same for everyone
        assert_eq!(Sound::Chime.samples(Voice::Robot, 1.0, 3), Sound::Chime.samples(Voice::Plain, 1.0, 3));
    }

    #[test]
    fn voice_keys_round_trip() {
        for v in Voice::ALL {
            assert_eq!(Voice::from_key(v.key()), Some(v));
        }
        assert_eq!(Voice::from_key("trumpet"), None);
    }

    #[test]
    fn bigger_moments_win() {
        assert!(Sound::Cheer.priority() > Sound::Boop.priority());
        assert!(Sound::Thud.priority() > Sound::Pickup.priority());
    }

    /// How much of the sound is above `hz`, 0 to 1.
    fn above(v: &[f32], hz: f32) -> f32 {
        let k = 1.0 - (-std::f32::consts::TAU * hz / RATE as f32).exp();
        let (mut a, mut b, mut high, mut all) = (0.0, 0.0, 0.0, 0.0);
        for &x in v {
            a += k * (x - a);
            b += k * (a - b);
            high += (x - b) * (x - b);
            all += x * x;
        }
        high / f32::max(all, 1e-9)
    }

    /// The steepest rise in loudness, over 2 ms, as a part of the peak. A
    /// click is all there at once; a pat takes its time.
    fn sharpest(v: &[f32]) -> f32 {
        let n = (0.002 * RATE as f32) as usize;
        let level: Vec<f32> = v.chunks(n).map(|c| c.iter().fold(0.0f32, |m, x| m.max(x.abs()))).collect();
        let peak = level.iter().fold(0.0f32, |m, &x| m.max(x));
        level.windows(2).map(|w| w[1] - w[0]).fold(level[0], f32::max) / peak
    }

    #[test]
    fn no_pet_is_louder_than_another() {
        for s in [Sound::Hello, Sound::Boop, Sound::Giggle, Sound::Coo, Sound::Whee] {
            for v in Voice::ALL {
                let loud = synth::loudness(&s.samples(v, 1.0, 5));
                assert!((loud - s.level()).abs() < 1.5, "{s:?} by {v:?} is {loud:.1} dB, not {:.1}", s.level());
            }
        }
    }

    #[test]
    fn nothing_is_shrill_or_sudden() {
        for s in Sound::ALL {
            for v in Voice::ALL {
                let x = s.samples(v, 1.2, 11);
                assert!(above(&x, 4500.0) < 0.12, "{s:?} by {v:?}: {:.2} above 4.5 kHz", above(&x, 4500.0));
                let sharp = sharpest(&x);
                assert!(sharp < 0.8, "{s:?} by {v:?} jumps in: {sharp:.2}");
            }
        }
    }

    #[test]
    fn the_same_sound_is_never_quite_the_same() {
        let a = Sound::Boop.samples(Voice::Kitten, 1.0, 1);
        assert!((2..20).all(|seed| Sound::Boop.samples(Voice::Kitten, 1.0, seed) != a));
    }

    #[test]
    fn a_crowd_doesnt_chatter() {
        // ten pets, each wanting to make some little noise every second
        let mut m = Manners::default();
        let mut heard = 0;
        for i in 0..600 {
            let s = [Sound::Page, Sound::Tick, Sound::Hum, Sound::Sip, Sound::Tap][i % 5];
            heard += m.allow(i as f64 * 0.1, s, 10).is_some() as u32;
        }
        assert!((2..=6).contains(&heard), "{heard} in a minute");
    }

    #[test]
    fn you_always_get_an_answer() {
        let mut m = Manners::default();
        let gains: Vec<f32> = (0..12).map(|i| m.allow(i as f64 * 0.4, Sound::Boop, 8).unwrap()).collect();
        assert_eq!(gains[0], 1.0);
        assert!(gains.windows(2).all(|w| w[1] <= w[0]) && gains[11] > 0.4);
        // after a while it's back to normal
        assert_eq!(m.allow(60.0, Sound::Boop, 8), Some(1.0));
    }

    /// Every pet's calls and every little effect as a file of its own, with
    /// the numbers.
    #[test]
    #[ignore = "writes sound files, for listening to"]
    fn sound_files() {
        let out = std::path::PathBuf::from(std::env::var("OUT").expect("set OUT to a folder"));
        let (voices, effects) = (out.join("voices"), out.join("effects"));
        std::fs::create_dir_all(&voices).unwrap();
        std::fs::create_dir_all(&effects).unwrap();
        for (n, pet) in crate::sprite::load_built_in().iter().enumerate() {
            let voice = pet.traits.voice;
            let pitch = 0.85 + pet.traits.energy.clamp(0.0, 1.0) * 0.35;
            for (m, mood) in [Mood::Happy, Mood::Short, Mood::Ask, Mood::Grumpy, Mood::Sleepy].into_iter().enumerate() {
                for take in 0..3u64 {
                    let x = voice.said(mood, pitch, n as u64 * 100 + m as u64 * 10 + take);
                    let name = format!("{}-{}-{}.wav", pet.id, format!("{mood:?}").to_lowercase(), take + 1);
                    std::fs::write(voices.join(name), to_wav(&x, 1.0)).unwrap();
                }
            }
            let h = Sound::Hello.samples(voice, pitch, 40);
            println!(
                "{:9} {:8} loud {:.1} dB  peak {:.2}  above 2k {:.2}",
                pet.id,
                voice.key(),
                synth::loudness(&h),
                h.iter().fold(0.0f32, |m, v| m.max(v.abs())),
                above(&h, 2000.0)
            );
        }
        for s in Sound::ALL {
            let x = s.samples(Voice::Plain, 1.0, 3);
            println!(
                "{s:?}: {:.2} s  loud {:.1}  above 2k {:.2}  sharpest {:.2}",
                x.len() as f32 / RATE as f32,
                synth::loudness(&x),
                above(&x, 2000.0),
                sharpest(&x)
            );
            std::fs::write(effects.join(format!("{}.wav", format!("{s:?}").to_lowercase())), to_wav(&x, 1.0)).unwrap();
        }
    }
}
