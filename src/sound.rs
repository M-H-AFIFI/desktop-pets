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

/// Each pet's own way of talking. It changes the sound of the "voice" parts
/// of every sound (boops, hellos, giggles), not the thuds and bells.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Voice {
    /// The soft little voice every pet had before they got their own.
    #[default]
    Plain,
    /// A rumbly purr.
    Purr,
    /// A "mew" that rises into the note.
    Meow,
    /// A bright yip that drops at the end.
    Yip,
    /// Beeps and boops.
    Robot,
    /// A snuffly, sniffly voice.
    Snuffle,
    /// A clean little squeak.
    Squeak,
    /// Crackly, like sparks.
    Crackle,
    /// A quick chattering trill.
    Chitter,
    /// A short, low "hai!".
    Gruff,
    /// Bubbly bloops that rise.
    Bloop,
    /// A ribbity croak.
    Croak,
    /// A reedy honk.
    Honk,
    /// A round, breathy hoot.
    Hoot,
    /// A tiny, very high peep.
    Peep,
    /// An airy, wobbly "ooo".
    Ghost,
    /// A low, mumbly voice.
    Mumble,
    /// A loud, raspy parrot squawk that jumps up.
    Squawk,
    /// A jiggly, jelly wobble.
    Wobble,
    /// A crunchy, crumbly little voice.
    Crunch,
    /// A soft, windy whoosh that sinks.
    Whoosh,
    /// A wavy, spacey warble that slides up into the note.
    Warble,
    /// A round, airy "pwuh" that pops up into the note.
    Puff,
    /// A low, breathy voice that swoops up into the note like a little howl.
    Howl,
    /// A fast, fuzzy little buzz, like wings going very quickly.
    Buzz,
    /// A rubber-duck quack, a little squeezy.
    Quack,
    /// A slow, low, sleepy drawl.
    Drawl,
    /// A bright little clink, like a spoon on a teacup.
    Chime,
    /// A quick zip that shoots up into the note.
    Zoom,
    /// A wet, wiggly gloop from somewhere under the sea.
    Gloop,
    /// A bright, bubbly little giggle.
    Giggle,
    /// A fox kit's chirpy "kyu", up at the end.
    Kyu,
    /// A low, round hum from somewhere in a big belly.
    Thrum,
    /// A small dinosaur doing its best.
    Rawr,
    /// Quick, high clicks.
    Click,
    /// A soft whistle that wobbles.
    Wheek,
}

#[derive(Clone, Copy)]
enum Timbre {
    Soft,
    Sine,
    /// Odd harmonics: hollow and buzzy, like an old game.
    Square,
    /// Every harmonic: bright and rough.
    Saw,
    /// A strong second and third harmonic, like a reed.
    Reed,
    /// A pure tone with a quiet third: round and woody.
    Hollow,
}

/// How a voice changes a tone.
struct Shape {
    pitch: f32,
    timbre: Timbre,
    /// Wobbles in loudness: rate per second and depth 0 to 1.
    trem: (f32, f32),
    /// Extra wobble in pitch: rate per second and depth as a fraction.
    vib: (f32, f32),
    /// Breath mixed in, and how dull it is (near 1 is duller).
    breath: (f32, f32),
    /// Starts this much above (or below, if negative) the note and slides in.
    bend: f32,
}

impl Voice {
    pub const ALL: [Voice; 36] = [
        Voice::Plain,
        Voice::Purr,
        Voice::Meow,
        Voice::Yip,
        Voice::Robot,
        Voice::Snuffle,
        Voice::Squeak,
        Voice::Crackle,
        Voice::Chitter,
        Voice::Gruff,
        Voice::Bloop,
        Voice::Croak,
        Voice::Honk,
        Voice::Hoot,
        Voice::Peep,
        Voice::Ghost,
        Voice::Mumble,
        Voice::Squawk,
        Voice::Wobble,
        Voice::Crunch,
        Voice::Whoosh,
        Voice::Warble,
        Voice::Puff,
        Voice::Howl,
        Voice::Buzz,
        Voice::Quack,
        Voice::Drawl,
        Voice::Chime,
        Voice::Zoom,
        Voice::Gloop,
        Voice::Giggle,
        Voice::Kyu,
        Voice::Thrum,
        Voice::Rawr,
        Voice::Click,
        Voice::Wheek,
    ];

    /// The name used in pet files, as in `voice purr`.
    pub fn key(self) -> &'static str {
        match self {
            Voice::Plain => "plain",
            Voice::Purr => "purr",
            Voice::Meow => "meow",
            Voice::Yip => "yip",
            Voice::Robot => "robot",
            Voice::Snuffle => "snuffle",
            Voice::Squeak => "squeak",
            Voice::Crackle => "crackle",
            Voice::Chitter => "chitter",
            Voice::Gruff => "gruff",
            Voice::Bloop => "bloop",
            Voice::Croak => "croak",
            Voice::Honk => "honk",
            Voice::Hoot => "hoot",
            Voice::Peep => "peep",
            Voice::Ghost => "ghost",
            Voice::Mumble => "mumble",
            Voice::Squawk => "squawk",
            Voice::Wobble => "wobble",
            Voice::Crunch => "crunch",
            Voice::Whoosh => "whoosh",
            Voice::Warble => "warble",
            Voice::Puff => "puff",
            Voice::Howl => "howl",
            Voice::Buzz => "buzz",
            Voice::Quack => "quack",
            Voice::Drawl => "drawl",
            Voice::Chime => "chime",
            Voice::Zoom => "zoom",
            Voice::Gloop => "gloop",
            Voice::Giggle => "giggle",
            Voice::Kyu => "kyu",
            Voice::Thrum => "thrum",
            Voice::Rawr => "rawr",
            Voice::Click => "click",
            Voice::Wheek => "wheek",
        }
    }

    pub fn from_key(key: &str) -> Option<Voice> {
        Voice::ALL.into_iter().find(|v| v.key() == key)
    }

    fn shape(self) -> Shape {
        let base = Shape { pitch: 1.0, timbre: Timbre::Soft, trem: (0.0, 0.0), vib: (0.0, 0.0), breath: (0.0, 0.5), bend: 0.0 };
        match self {
            Voice::Plain => base,
            Voice::Purr => Shape { pitch: 0.9, trem: (24.0, 0.55), breath: (0.05, 0.7), ..base },
            Voice::Meow => Shape { pitch: 1.05, timbre: Timbre::Reed, vib: (6.0, 0.02), bend: -0.25, ..base },
            Voice::Yip => Shape { pitch: 1.1, breath: (0.08, 0.4), bend: 0.3, ..base },
            Voice::Robot => Shape { timbre: Timbre::Square, vib: (30.0, 0.01), ..base },
            Voice::Snuffle => Shape { pitch: 0.95, timbre: Timbre::Sine, trem: (14.0, 0.3), breath: (0.3, 0.55), ..base },
            Voice::Squeak => Shape { pitch: 1.45, timbre: Timbre::Sine, bend: -0.15, ..base },
            Voice::Crackle => Shape { pitch: 1.05, timbre: Timbre::Saw, vib: (9.0, 0.03), breath: (0.22, 0.1), ..base },
            Voice::Chitter => Shape { pitch: 1.25, trem: (38.0, 0.7), ..base },
            Voice::Gruff => Shape { pitch: 0.72, timbre: Timbre::Saw, trem: (18.0, 0.25), breath: (0.1, 0.6), bend: 0.15, ..base },
            Voice::Bloop => Shape { pitch: 0.85, timbre: Timbre::Sine, bend: -0.5, ..base },
            Voice::Croak => Shape { pitch: 0.6, timbre: Timbre::Square, trem: (30.0, 0.6), ..base },
            Voice::Honk => Shape { pitch: 0.8, timbre: Timbre::Reed, breath: (0.15, 0.6), ..base },
            Voice::Hoot => Shape { pitch: 0.7, timbre: Timbre::Hollow, vib: (4.0, 0.02), breath: (0.12, 0.8), ..base },
            Voice::Peep => Shape { pitch: 1.7, timbre: Timbre::Sine, bend: 0.2, ..base },
            Voice::Ghost => Shape { pitch: 1.05, timbre: Timbre::Sine, vib: (5.5, 0.06), breath: (0.2, 0.9), ..base },
            Voice::Mumble => Shape { pitch: 0.75, trem: (10.0, 0.3), breath: (0.1, 0.6), ..base },
            Voice::Squawk => Shape { pitch: 1.3, timbre: Timbre::Reed, breath: (0.25, 0.3), bend: 0.4, ..base },
            Voice::Wobble => Shape { pitch: 1.0, timbre: Timbre::Sine, vib: (11.0, 0.09), trem: (11.0, 0.2), ..base },
            Voice::Crunch => Shape { pitch: 0.9, timbre: Timbre::Square, trem: (46.0, 0.5), breath: (0.3, 0.15), ..base },
            Voice::Whoosh => Shape { pitch: 0.85, timbre: Timbre::Hollow, breath: (0.4, 0.95), bend: -0.3, ..base },
            Voice::Warble => Shape { pitch: 1.3, timbre: Timbre::Hollow, vib: (17.0, 0.13), bend: -0.35, ..base },
            Voice::Puff => Shape { pitch: 1.15, timbre: Timbre::Hollow, vib: (6.0, 0.025), breath: (0.07, 0.85), bend: -0.5, ..base },
            Voice::Howl => Shape { pitch: 0.82, timbre: Timbre::Hollow, vib: (5.0, 0.03), breath: (0.09, 0.8), bend: -0.35, ..base },
            Voice::Buzz => Shape { pitch: 1.1, timbre: Timbre::Saw, trem: (62.0, 0.45), vib: (8.0, 0.02), breath: (0.06, 0.5), ..base },
            Voice::Quack => Shape { pitch: 1.0, timbre: Timbre::Reed, trem: (26.0, 0.5), breath: (0.18, 0.35), bend: 0.25, ..base },
            Voice::Drawl => Shape { pitch: 0.6, timbre: Timbre::Sine, trem: (3.0, 0.35), breath: (0.08, 0.75), bend: -0.15, ..base },
            Voice::Chime => Shape { pitch: 1.6, timbre: Timbre::Hollow, vib: (7.0, 0.015), bend: 0.05, ..base },
            Voice::Zoom => Shape { pitch: 1.2, timbre: Timbre::Saw, breath: (0.12, 0.3), bend: -0.6, ..base },
            Voice::Gloop => Shape { pitch: 0.78, timbre: Timbre::Sine, vib: (9.0, 0.06), breath: (0.06, 0.8), bend: 0.45, ..base },
            Voice::Giggle => Shape { pitch: 1.4, timbre: Timbre::Sine, trem: (15.0, 0.4), vib: (6.0, 0.02), bend: 0.2, ..base },
            Voice::Kyu => Shape { pitch: 1.35, timbre: Timbre::Reed, vib: (8.0, 0.03), breath: (0.05, 0.6), bend: -0.4, ..base },
            Voice::Thrum => Shape { pitch: 0.66, timbre: Timbre::Hollow, trem: (7.0, 0.35), breath: (0.05, 0.85), bend: 0.1, ..base },
            Voice::Rawr => Shape { pitch: 0.95, timbre: Timbre::Saw, trem: (22.0, 0.3), breath: (0.14, 0.45), bend: -0.3, ..base },
            Voice::Click => Shape { pitch: 1.8, timbre: Timbre::Square, trem: (55.0, 0.75), bend: 0.1, ..base },
            Voice::Wheek => Shape { pitch: 1.2, timbre: Timbre::Sine, vib: (13.0, 0.05), breath: (0.03, 0.9), bend: -0.2, ..base },
        }
    }
}

impl Sound {
    #[cfg(test)]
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

    /// The raw samples, -1 to 1, in the pet's own `voice`. `pitch` makes
    /// small pets squeakier and big ones lower; 1.0 is the middle.
    pub fn samples(self, voice: Voice, pitch: f32, seed: u64) -> Vec<f32> {
        let mut s = Synth::new(seed, voice);
        // never quite the same twice: a boop a hair higher or lower each time
        let p = pitch.clamp(0.5, 2.0) * (1.0 + s.rng.range(-0.02, 0.02));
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
            Sound::Hum => {
                // one of a few little tunes, hummed in its own voice
                const TUNES: [[f32; 4]; 3] = [[392.0, 440.0, 392.0, 329.6], [329.6, 392.0, 440.0, 392.0], [440.0, 392.0, 349.2, 392.0]];
                let tune = TUNES[(seed % 3) as usize];
                for (i, f) in tune.into_iter().enumerate() {
                    let len = if i == 3 { 0.22 } else { 0.15 };
                    s.vibrato_wave(i as f32 * 0.14, len, f * p, f * p, 0.26, 5.0, 0.01, Wave::Soft);
                }
            }
            Sound::Sigh => {
                s.noise(0.0, 0.5, 0.16, 0.92);
                s.vibrato_wave(0.04, 0.46, 520.0 * p, 330.0 * p, 0.2, 4.0, 0.01, Wave::Soft);
            }
            Sound::Coo => {
                s.tone(0.0, 0.1, 600.0 * p, 720.0 * p, 0.32, Wave::Soft);
                s.tone(0.09, 0.15, 720.0 * p, 560.0 * p, 0.3, Wave::Soft);
            }
            Sound::Huff => {
                for (at, len) in [(0.0, 0.13), (0.17, 0.09)] {
                    s.noise(at, len, 0.3, 0.6);
                    s.tone(at, len, 320.0 * p, 230.0 * p, 0.22, Wave::Soft);
                }
            }
            Sound::Gasp => {
                s.noise(0.0, 0.1, 0.18, 0.5);
                s.tone(0.02, 0.12, 700.0 * p, 1150.0 * p, 0.36, Wave::Soft);
            }
            Sound::Whirl => {
                s.vibrato(0.0, 0.42, 380.0 * p, 1250.0 * p, 0.28, 13.0, 0.06);
                s.noise(0.0, 0.42, 0.08, 0.8);
                s.tone(0.32, 0.16, 1100.0 * p, 1320.0 * p, 0.26, Wave::Soft);
            }
            Sound::Roll => {
                // a rumbly "brrr" and a happy squeak at the end
                s.vibrato(0.0, 0.42, 120.0, 95.0, 0.32, 16.0, 0.12);
                s.noise(0.0, 0.42, 0.14, 0.94);
                s.tone(0.36, 0.14, 820.0 * p, 1050.0 * p, 0.26, Wave::Soft);
            }
            Sound::Page => {
                s.noise(0.0, 0.07, 0.14, 0.15);
                s.noise(0.06, 0.05, 0.08, 0.3);
            }
            Sound::Hiccup => {
                s.noise(0.0, 0.02, 0.15, 0.4);
                s.tone(0.015, 0.06, 760.0 * p, 1250.0 * p, 0.42, Wave::Soft);
            }
            Sound::Snore => {
                s.vibrato(0.0, 0.42, 72.0, 82.0, 0.24, 28.0, 0.2);
                s.noise(0.0, 0.42, 0.12, 0.96);
                // and the little whistle on the way out
                s.tone(0.46, 0.18, 950.0 * p, 1150.0 * p, 0.12, Wave::Soft);
            }
            Sound::Squish => {
                s.tone(0.0, 0.16, 190.0, 95.0, 0.5, Wave::Sine);
                s.tone(0.02, 0.14, 320.0 * p, 250.0 * p, 0.26, Wave::Soft);
                s.noise(0.0, 0.06, 0.1, 0.9);
            }
            Sound::Howl => {
                // up into the long note, hold it, and let it fall away
                s.vibrato_wave(0.0, 0.2, 360.0 * p, 600.0 * p, 0.28, 5.0, 0.01, Wave::Soft);
                s.vibrato_wave(0.18, 0.56, 600.0 * p, 420.0 * p, 0.32, 5.5, 0.025, Wave::Soft);
                s.noise(0.0, 0.7, 0.05, 0.93);
            }
            Sound::Kick => {
                s.tone(0.0, 0.07, 210.0, 90.0, 0.7, Wave::Sine);
                s.noise(0.0, 0.03, 0.2, 0.6);
                s.tone(0.09, 0.1, 760.0 * p, 980.0 * p, 0.24, Wave::Soft);
            }
            Sound::Swoosh => {
                s.noise(0.0, 0.34, 0.26, 0.82);
                s.tone(0.0, 0.34, 900.0, 520.0, 0.08, Wave::Sine);
            }
            Sound::Drip => {
                for (i, f) in [1300.0, 1550.0, 1200.0].into_iter().enumerate() {
                    let at = i as f32 * 0.12;
                    s.tone(at, 0.06, f * 0.6, f, 0.3, Wave::Sine);
                }
            }
            Sound::Scribble => {
                for (at, len) in [(0.0, 0.08), (0.11, 0.06), (0.2, 0.1)] {
                    s.noise(at, len, 0.12, 0.2);
                }
            }
            Sound::Shutter => {
                // the click open and the clack shut
                s.noise(0.0, 0.025, 0.32, 0.25);
                s.tone(0.0, 0.03, 2200.0, 1500.0, 0.18, Wave::Sine);
                s.noise(0.07, 0.04, 0.26, 0.45);
                s.tone(0.07, 0.04, 900.0, 600.0, 0.16, Wave::Sine);
            }
            Sound::Coin => {
                s.tone(0.0, 0.03, 380.0, 260.0, 0.25, Wave::Sine);
                s.bell(0.03, 0.22, 1568.0, 0.28);
                s.bell(0.1, 0.5, 2093.0, 0.3);
            }
            Sound::Idea => {
                s.tone(0.0, 0.07, 700.0 * p, 1050.0 * p, 0.32, Wave::Soft);
                s.bell(0.07, 0.4, 1760.0, 0.22);
            }
            Sound::Clatter => {
                // a handful of blocks, each landing a little after the last
                for i in 0..5 {
                    let at = i as f32 * 0.065 + s.rng.range(0.0, 0.02);
                    let f = s.rng.range(260.0, 420.0);
                    s.tone(at, 0.06, f, f * 0.7, 0.36, Wave::Sine);
                    s.noise(at, 0.03, 0.14, 0.6);
                }
            }
            Sound::Sip => {
                s.noise(0.0, 0.16, 0.1, 0.55);
                s.tone(0.0, 0.16, 260.0 * p, 420.0 * p, 0.08, Wave::Sine);
                // ahh
                s.vibrato_wave(0.24, 0.3, 560.0 * p, 420.0 * p, 0.2, 4.0, 0.01, Wave::Soft);
            }
            Sound::Drum => {
                // ba-da-dum, and a little tss
                for (at, f, amp) in [(0.0, 190.0, 0.5), (0.08, 210.0, 0.42), (0.16, 150.0, 0.6)] {
                    s.tone(at, 0.1, f, f * 0.55, amp, Wave::Sine);
                    s.noise(at, 0.025, 0.16, 0.5);
                }
                s.noise(0.27, 0.32, 0.12, 0.05);
            }
            Sound::Clack => {
                s.noise(0.0, 0.03, 0.4, 0.3);
                s.tone(0.0, 0.05, 1200.0, 700.0, 0.26, Wave::Sine);
                s.tone(0.0, 0.08, 240.0, 160.0, 0.22, Wave::Sine);
            }
            Sound::Tick => {
                s.noise(0.0, 0.05, 0.12, 0.25);
                s.tone(0.05, 0.08, 980.0 * p, 1320.0 * p, 0.26, Wave::Soft);
            }
            Sound::Rustle => {
                for i in 0..4 {
                    let at = i as f32 * 0.07 + s.rng.range(0.0, 0.03);
                    s.noise(at, 0.09, 0.14, 0.35);
                }
            }
            Sound::Simmer => {
                // a few bubbles coming up through the soup
                for i in 0..5 {
                    let at = i as f32 * 0.11 + s.rng.range(0.0, 0.04);
                    let f = s.rng.range(320.0, 520.0);
                    s.tone(at, 0.05, f, f * 1.6, 0.18, Wave::Sine);
                }
                s.noise(0.0, 0.6, 0.03, 0.9);
            }
            Sound::Zip => {
                s.vibrato(0.0, 0.22, 900.0, 300.0, 0.14, 40.0, 0.05);
                s.vibrato(0.24, 0.2, 300.0, 900.0, 0.14, 40.0, 0.05);
            }
            Sound::Flutter => {
                // the wind, and the tail snapping about in it
                s.noise(0.0, 0.5, 0.1, 0.9);
                for i in 0..4 {
                    s.noise(0.08 + i as f32 * 0.09, 0.03, 0.12, 0.4);
                }
            }
            Sound::Clap => {
                s.noise(0.0, 0.05, 0.42, 0.2);
                s.tone(0.0, 0.05, 520.0, 300.0, 0.2, Wave::Sine);
                s.tone(0.09, 0.14, 880.0 * p, 1320.0 * p, 0.32, Wave::Soft);
            }
            Sound::Breathe => {
                // in, and a longer, softer out
                s.noise(0.0, 0.3, 0.16, 0.95);
                s.noise(0.34, 0.46, 0.14, 0.96);
                s.tone(0.36, 0.4, 300.0 * p, 240.0 * p, 0.1, Wave::Soft);
            }
            Sound::Dream => {
                // three sleepy syllables that don't make any sense
                for (i, (a, b)) in [(520.0, 600.0), (600.0, 470.0), (480.0, 420.0)].into_iter().enumerate() {
                    s.vibrato_wave(i as f32 * 0.17, 0.15, a * p, b * p, 0.12, 6.0, 0.02, Wave::Soft);
                }
            }
            Sound::Yelp => {
                s.tone(0.0, 0.07, 700.0 * p, 900.0 * p, 0.3, Wave::Soft);
                s.vibrato_wave(0.08, 0.36, 760.0 * p, 980.0 * p, 0.3, 6.0, 0.02, Wave::Soft);
                s.vibrato_wave(0.42, 0.22, 980.0 * p, 700.0 * p, 0.2, 6.0, 0.02, Wave::Soft);
            }
            Sound::Whine => {
                s.vibrato_wave(0.0, 0.55, 1100.0 * p, 760.0 * p, 0.22, 9.0, 0.04, Wave::Soft);
                s.noise(0.0, 0.5, 0.04, 0.95);
            }
            Sound::Pant => {
                for i in 0..4 {
                    let at = i as f32 * 0.15;
                    s.noise(at, 0.09, 0.2, 0.5);
                    s.tone(at, 0.08, 520.0 * p, 440.0 * p, 0.06, Wave::Soft);
                }
            }
            Sound::Growl => {
                // more of a purr with an attitude, then a little "rf"
                s.vibrato(0.0, 0.42, 110.0, 120.0, 0.28, 32.0, 0.18);
                s.noise(0.0, 0.42, 0.1, 0.9);
                s.tone(0.46, 0.08, 620.0 * p, 520.0 * p, 0.3, Wave::Soft);
            }
            Sound::Rev => {
                s.vibrato(0.0, 0.6, 180.0, 720.0, 0.2, 40.0, 0.08);
                s.noise(0.0, 0.6, 0.06, 0.7);
            }
            Sound::Splash => {
                s.noise(0.0, 0.18, 0.4, 0.55);
                for (i, f) in [900.0, 1250.0, 1050.0, 1400.0].into_iter().enumerate() {
                    let at = 0.12 + i as f32 * 0.09;
                    s.tone(at, 0.06, f * 0.6, f, 0.16, Wave::Sine);
                }
                // and a happy sigh
                s.vibrato_wave(0.5, 0.3, 560.0 * p, 420.0 * p, 0.16, 4.0, 0.01, Wave::Soft);
            }
            Sound::Rawr => {
                s.vibrato_wave(0.0, 0.18, 300.0 * p, 520.0 * p, 0.34, 20.0, 0.06, Wave::Soft);
                s.vibrato_wave(0.16, 0.34, 520.0 * p, 380.0 * p, 0.32, 24.0, 0.08, Wave::Soft);
                s.noise(0.0, 0.48, 0.08, 0.7);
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
    voice: Shape,
}

const TAU: f32 = std::f32::consts::TAU;
/// Plain sine tones (whistles, boings) stay the same for every pet.
const PLAIN_SINE: Shape = Shape { pitch: 1.0, timbre: Timbre::Sine, trem: (0.0, 0.0), vib: (0.0, 0.0), breath: (0.0, 0.5), bend: 0.0 };
/// Fades in over this long so nothing clicks.
const ATTACK: f32 = 0.006;
/// Two soft reflections, as if in a small room: delay in seconds and level.
const ROOM: [(f32, f32); 2] = [(0.031, 0.14), (0.057, 0.08)];

fn envelope(t: f32, len: f32) -> f32 {
    let rise = (t / ATTACK).min(1.0);
    let fall = (1.0 - t / len).max(0.0);
    rise * fall * fall.sqrt()
}

impl Synth {
    fn new(seed: u64, voice: Voice) -> Synth {
        Synth { buf: Vec::new(), rng: Rng::new(seed), voice: voice.shape() }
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
        // the soft tones are the pet's voice, so they take its shape
        let v = match wave {
            Wave::Soft => &self.voice,
            Wave::Sine => &PLAIN_SINE,
        };
        let (pitch, timbre, trem, vib, breath, bend) = (v.pitch, v.timbre, v.trem, v.vib, v.breath, v.bend);
        let mut phase = 0.0f32;
        let mut air = 0.0f32;
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            let k = t / len;
            let scoop = 1.0 + bend * (1.0 - (k * 4.0).min(1.0)).powi(2);
            let wobble = 1.0 + depth * (TAU * rate * t).sin() + vib.1 * (TAU * vib.0 * t).sin();
            let f = (f0 * (f1 / f0).powf(k) * pitch * scoop * wobble).min(RATE as f32 * 0.2);
            phase = (phase + TAU * f / RATE as f32) % TAU;
            let x = phase;
            let mut v = match timbre {
                Timbre::Sine => x.sin(),
                Timbre::Soft => x.sin() * 0.8 + (2.0 * x).sin() * 0.2,
                Timbre::Square => x.sin() + (3.0 * x).sin() / 3.0 + (5.0 * x).sin() / 5.0,
                Timbre::Saw => x.sin() + (2.0 * x).sin() / 2.0 + (3.0 * x).sin() / 3.0 + (4.0 * x).sin() / 4.0,
                Timbre::Reed => x.sin() * 0.6 + (2.0 * x).sin() * 0.35 + (3.0 * x).sin() * 0.25,
                Timbre::Hollow => x.sin() + (3.0 * x).sin() * 0.25,
            };
            if !matches!(timbre, Timbre::Sine | Timbre::Soft) {
                v *= 0.7;
            }
            if trem.1 > 0.0 {
                v *= 1.0 - trem.1 * (0.5 + 0.5 * (TAU * trem.0 * t).sin());
            }
            if breath.0 > 0.0 {
                let raw = self.rng.range(-1.0, 1.0);
                air = air * breath.1 + raw * (1.0 - breath.1);
                v += air * breath.0 * 2.0;
            }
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
        // a short, quiet echo so the sounds don't feel so dry, kept inside
        // the 0.9 s every sound has to fit in
        let len = self.buf.len();
        let tail = ((ROOM[1].0 * RATE as f32) as usize).min((0.9 * RATE as f32) as usize - len.min((0.9 * RATE as f32) as usize));
        self.buf.resize(len + tail, 0.0);
        for i in (0..self.buf.len()).rev() {
            for (delay, gain) in ROOM {
                let d = (delay * RATE as f32) as usize;
                if i >= d && i - d < len {
                    self.buf[i] += self.buf[i - d] * gain;
                }
            }
        }

        // take the edge off the buzzier voices, drop any offset, and limit
        // gently so stacked tones never crackle
        let a = 1.0 - (-TAU * 6500.0 / RATE as f32).exp();
        let (mut low, mut last_in, mut last_out) = (0.0f32, 0.0f32, 0.0f32);
        for v in &mut self.buf {
            low += a * (*v - low);
            let out = low - last_in + 0.995 * last_out;
            last_in = low;
            last_out = out;
            *v = out.tanh();
        }

        // and a few milliseconds of fade so the end never clicks
        let fade = ((0.006 * RATE as f32) as usize).min(self.buf.len());
        let n = self.buf.len();
        for (k, v) in self.buf[n - fade..].iter_mut().enumerate() {
            *v *= 1.0 - (k + 1) as f32 / fade as f32;
        }
        self.buf
    }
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
        let a = Sound::Boop.samples(Voice::Plain, 1.0, 1);
        let b = Sound::Boop.samples(Voice::Plain, 1.3, 1);
        assert_eq!(a.len(), b.len());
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
}
