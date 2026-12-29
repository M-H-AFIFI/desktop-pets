//! How each pet talks. Most are modelled on the real animal: how high it
//! calls, how long, what the note does on the way, how rough it is and what
//! the mouth does. Then made smaller and softer, because it has to live on
//! a taskbar next to someone who's working. The ones with no real animal
//! behind them get a sound nobody else could make.

use super::synth::{Mouth, Synth, Throat, A, AE, E, I, M, O, U};

/// Whose voice it is. It changes the spoken part of every sound (hellos,
/// boops, giggles), not the thuds and bells.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Voice {
    /// The soft little voice every pet had before they got their own.
    #[default]
    Plain,
    /// A rolled "mrrp" and a lazy "mrrow".
    Tabby,
    /// A clear, thin "mew".
    Kitten,
    /// Small barks, and a whimper when it wants something.
    Puppy,
    /// A chirrup, a crackle and a puff of smoke.
    Dragon,
    /// Rib-bit.
    Frog,
    /// Round beeps, and a sad one going down.
    Robot,
    /// Rabbits hardly speak: soft grunts, sniffs and a thump.
    Rabbit,
    /// A wavering bleat, much more like a lamb than a bear.
    Panda,
    /// Wow-wow-wow.
    Fox,
    /// Quick little squeaks, and chattering teeth.
    Hamster,
    /// Snuffling, and a whistle in its nose.
    Hedgehog,
    /// Hoo, hoo-hoo.
    Owl,
    /// Bubbles.
    Axolotl,
    /// A short "hup!" and a knock on the shell.
    Turtle,
    /// A squawk, a whistle and a clicking beak.
    Parrot,
    /// Boi-oi-oing.
    Jelly,
    /// The pop of a toaster and a crunch.
    Toaster,
    /// Wind, a few drops and very small thunder.
    Cloud,
    /// A warble that bends all over the place.
    Alien,
    /// Pom! Pom-pom!
    Pompom,
    /// Yips, and a howl that opens out.
    Wolf,
    /// Bzz, bzz-bzzt.
    Bee,
    /// Quack-quack-quack, each softer than the last.
    Duck,
    /// One long, slow, high "eeeh".
    Sloth,
    /// Me-e-e-eh.
    Lamb,
    /// Cheetahs can't roar. They chirp, like birds, and purr.
    Cheetah,
    /// Eight suckers letting go, one after the other.
    Octopus,
    /// A giggle, with a chick's peep right behind it.
    Girl,
    /// Kon! Kon!
    Kitsune,
    /// Pon, poko, pon: a drum on a round belly.
    Tanuki,
    /// A growl that cracks into a squeak.
    Dinosaur,
    /// Chirps, falling, almost too quick to hear apart.
    Bat,
    /// A clucking purr, and a rising whistle.
    Capybara,
    /// Oo-ooOOoo.
    Ghost,
    /// A little trumpet: honk, honk, hooo.
    Penguin,
    /// Butterflies don't make a sound. Wings, then, and something like a
    /// music box a long way off.
    Butterfly,
    /// A songbird's trill with embers in it.
    Phoenix,
    /// Fish do hum, the ones that live deep enough. And bubbles.
    Anglerfish,
    /// A purr you feel more than hear, and a tongue: thwip.
    Chameleon,
    /// Kssh. Somebody saying mm-hm in a helmet. Beep.
    Astronaut,
    /// Two stones and a cave.
    Golem,
    /// Ow, ow, ow! And a pup's "maa" when it wants its fish.
    Seal,
}

/// What it's trying to say.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Happy,
    /// Wondering, or wanting something.
    Ask,
    Grumpy,
    Sleepy,
    /// One small word, for when you poke it.
    Short,
}

impl Voice {
    pub const ALL: [Voice; 43] = [
        Voice::Plain,
        Voice::Tabby,
        Voice::Kitten,
        Voice::Puppy,
        Voice::Dragon,
        Voice::Frog,
        Voice::Robot,
        Voice::Rabbit,
        Voice::Panda,
        Voice::Fox,
        Voice::Hamster,
        Voice::Hedgehog,
        Voice::Owl,
        Voice::Axolotl,
        Voice::Turtle,
        Voice::Parrot,
        Voice::Jelly,
        Voice::Toaster,
        Voice::Cloud,
        Voice::Alien,
        Voice::Pompom,
        Voice::Wolf,
        Voice::Bee,
        Voice::Duck,
        Voice::Sloth,
        Voice::Lamb,
        Voice::Cheetah,
        Voice::Octopus,
        Voice::Girl,
        Voice::Kitsune,
        Voice::Tanuki,
        Voice::Dinosaur,
        Voice::Bat,
        Voice::Capybara,
        Voice::Ghost,
        Voice::Penguin,
        Voice::Butterfly,
        Voice::Phoenix,
        Voice::Anglerfish,
        Voice::Chameleon,
        Voice::Astronaut,
        Voice::Golem,
        Voice::Seal,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Voice::Plain => "plain",
            Voice::Tabby => "tabby",
            Voice::Kitten => "kitten",
            Voice::Puppy => "puppy",
            Voice::Dragon => "dragon",
            Voice::Frog => "frog",
            Voice::Robot => "robot",
            Voice::Rabbit => "rabbit",
            Voice::Panda => "panda",
            Voice::Fox => "fox",
            Voice::Hamster => "hamster",
            Voice::Hedgehog => "hedgehog",
            Voice::Owl => "owl",
            Voice::Axolotl => "axolotl",
            Voice::Turtle => "turtle",
            Voice::Parrot => "parrot",
            Voice::Jelly => "jelly",
            Voice::Toaster => "toaster",
            Voice::Cloud => "cloud",
            Voice::Alien => "alien",
            Voice::Pompom => "pompom",
            Voice::Wolf => "wolf",
            Voice::Bee => "bee",
            Voice::Duck => "duck",
            Voice::Sloth => "sloth",
            Voice::Lamb => "lamb",
            Voice::Cheetah => "cheetah",
            Voice::Octopus => "octopus",
            Voice::Girl => "girl",
            Voice::Kitsune => "kitsune",
            Voice::Tanuki => "tanuki",
            Voice::Dinosaur => "dinosaur",
            Voice::Bat => "bat",
            Voice::Capybara => "capybara",
            Voice::Ghost => "ghost",
            Voice::Penguin => "penguin",
            Voice::Butterfly => "butterfly",
            Voice::Phoenix => "phoenix",
            Voice::Anglerfish => "anglerfish",
            Voice::Chameleon => "chameleon",
            Voice::Astronaut => "astronaut",
            Voice::Golem => "golem",
            Voice::Seal => "seal",
        }
    }

    pub fn from_key(k: &str) -> Option<Voice> {
        Voice::ALL.into_iter().find(|v| v.key() == k)
    }

    pub(super) fn throat(self) -> Throat {
        let base = Throat {
            pitch: 1.0,
            round: 1.5,
            hollow: 0.0,
            rough: (0.0, 0.0),
            hoarse: 0.0,
            vib: (5.0, 0.008),
            shake: 0.01,
            breath: 0.03,
            attack: 0.022,
            mouth: [M, O, U],
        };
        match self {
            Voice::Plain => base,
            Voice::Tabby => Throat { pitch: 0.86, rough: (26.0, 0.4), mouth: [M, A, U], ..base },
            Voice::Kitten => Throat { pitch: 1.12, round: 1.2, mouth: [I, A, U], vib: (6.0, 0.012), ..base },
            Voice::Puppy => Throat {
                pitch: 1.0,
                round: 0.8,
                rough: (95.0, 0.3),
                breath: 0.34,
                hoarse: 0.3,
                shake: 0.05,
                attack: 0.008,
                mouth: [O, A, O],
                ..base
            },
            Voice::Dragon => Throat { pitch: 0.95, rough: (38.0, 0.5), breath: 0.1, mouth: [O, A, E], ..base },
            Voice::Frog => Throat { pitch: 0.7, rough: (86.0, 0.7), round: 1.1, mouth: [O, E, I], ..base },
            Voice::Robot => Throat { hollow: 0.9, vib: (0.0, 0.0), shake: 0.0, breath: 0.0, attack: 0.01, mouth: [O, O, O], ..base },
            Voice::Rabbit => Throat { pitch: 0.75, round: 1.3, breath: 0.2, rough: (45.0, 0.35), mouth: [M, U, M], ..base },
            Voice::Panda => Throat { pitch: 0.95, round: 1.05, vib: (10.5, 0.075), mouth: [M, AE, O], ..base },
            Voice::Fox => Throat { pitch: 1.1, round: 1.1, breath: 0.12, shake: 0.02, attack: 0.012, mouth: [U, A, O], ..base },
            Voice::Hamster => Throat { pitch: 1.4, round: 2.4, attack: 0.012, mouth: [I, I, E], ..base },
            Voice::Hedgehog => Throat { pitch: 0.95, round: 2.2, breath: 0.3, mouth: [M, U, M], ..base },
            Voice::Owl => Throat { pitch: 0.75, round: 2.8, breath: 0.08, attack: 0.04, vib: (6.0, 0.012), mouth: [U, U, U], ..base },
            Voice::Axolotl => Throat { round: 2.7, vib: (8.0, 0.03), attack: 0.012, mouth: [M, U, O], ..base },
            Voice::Turtle => Throat { pitch: 0.72, round: 1.2, breath: 0.2, attack: 0.012, mouth: [E, A, U], ..base },
            Voice::Parrot => {
                Throat { pitch: 1.05, round: 0.55, rough: (74.0, 0.75), shake: 0.07, breath: 0.4, hoarse: 0.55, mouth: [E, A, O], ..base }
            }
            Voice::Jelly => Throat { round: 1.9, vib: (9.0, 0.09), mouth: [U, O, I], ..base },
            Voice::Toaster => Throat { pitch: 0.85, round: 1.3, breath: 0.25, rough: (31.0, 0.6), mouth: [A, O, M], ..base },
            Voice::Cloud => Throat { pitch: 0.8, round: 2.6, breath: 0.35, attack: 0.06, mouth: [U, O, U], ..base },
            Voice::Alien => Throat { pitch: 1.05, round: 2.2, hollow: 0.5, vib: (11.0, 0.07), mouth: [U, I, U], ..base },
            Voice::Pompom => Throat { round: 2.0, attack: 0.01, mouth: [M, O, M], ..base },
            Voice::Wolf => Throat { pitch: 0.82, round: 1.5, vib: (4.6, 0.016), breath: 0.06, attack: 0.03, mouth: [U, O, U], ..base },
            Voice::Bee => Throat { pitch: 0.7, round: 0.8, rough: (30.0, 0.25), vib: (7.0, 0.02), shake: 0.02, mouth: [M, I, M], ..base },
            Voice::Duck => Throat {
                pitch: 0.75,
                round: 0.65,
                hoarse: 0.3,
                rough: (52.0, 0.4),
                shake: 0.02,
                breath: 0.05,
                attack: 0.012,
                mouth: [AE, AE, O],
                ..base
            },
            Voice::Sloth => Throat { pitch: 0.9, round: 1.9, breath: 0.1, attack: 0.09, mouth: [E, AE, E], ..base },
            Voice::Lamb => Throat { pitch: 0.95, round: 0.95, rough: (8.0, 0.55), vib: (8.0, 0.03), mouth: [M, AE, AE], ..base },
            Voice::Cheetah => Throat { pitch: 1.2, round: 2.2, attack: 0.014, mouth: [I, E, U], ..base },
            Voice::Octopus => Throat { pitch: 0.85, round: 2.5, vib: (7.0, 0.05), mouth: [O, U, O], ..base },
            Voice::Girl => Throat { pitch: 1.05, round: 1.35, breath: 0.09, mouth: [E, A, E], ..base },
            Voice::Kitsune => Throat { pitch: 1.12, round: 1.2, attack: 0.01, mouth: [O, O, M], ..base },
            Voice::Tanuki => Throat { pitch: 0.7, round: 2.0, breath: 0.06, mouth: [M, U, M], ..base },
            Voice::Dinosaur => Throat { pitch: 0.95, hoarse: 0.3, round: 1.1, rough: (34.0, 0.6), breath: 0.1, mouth: [O, A, E], ..base },
            Voice::Bat => Throat { pitch: 1.35, round: 2.6, attack: 0.008, mouth: [I, I, I], ..base },
            Voice::Capybara => Throat { pitch: 0.95, round: 1.9, vib: (8.0, 0.02), mouth: [U, E, I], ..base },
            Voice::Ghost => Throat { pitch: 0.95, round: 2.5, vib: (4.4, 0.04), breath: 0.14, attack: 0.07, mouth: [U, O, U], ..base },
            Voice::Penguin => Throat { pitch: 0.8, round: 0.95, rough: (58.0, 0.35), breath: 0.06, mouth: [M, A, O], ..base },
            Voice::Butterfly => Throat { pitch: 1.2, round: 2.8, breath: 0.12, attack: 0.02, mouth: [I, I, I], ..base },
            Voice::Phoenix => Throat { pitch: 1.15, round: 1.7, vib: (17.0, 0.07), breath: 0.05, attack: 0.02, mouth: [U, E, I], ..base },
            Voice::Anglerfish => Throat { pitch: 0.62, round: 1.8, hollow: 0.55, vib: (3.2, 0.03), attack: 0.05, mouth: [M, U, M], ..base },
            Voice::Chameleon => Throat { pitch: 0.7, round: 1.5, rough: (33.0, 0.75), attack: 0.03, mouth: [M, M, U], ..base },
            Voice::Astronaut => Throat { pitch: 0.85, round: 1.5, hollow: 0.35, hoarse: 0.1, breath: 0.2, mouth: [M, E, M], ..base },
            Voice::Golem => {
                Throat { pitch: 0.55, round: 1.7, hollow: 0.25, rough: (19.0, 0.35), breath: 0.1, attack: 0.05, mouth: [M, O, M], ..base }
            }
            Voice::Seal => {
                Throat { pitch: 0.82, round: 0.9, rough: (62.0, 0.5), hoarse: 0.2, breath: 0.12, attack: 0.012, mouth: [O, A, O], ..base }
            }
        }
    }

    /// Says something, starting `at` seconds in. Everyone has a few ways of
    /// putting it, and `pick` chooses.
    pub(super) fn speak(self, s: &mut Synth, mood: Mood, at: f32) {
        let pick = s.rng.next_u64();
        let t = self.throat();
        let smooth = Throat { rough: (0.0, 0.0), hoarse: 0.0, ..t };
        // most animals have one syllable that they put in every order
        match (self, mood) {
            (Voice::Plain, Mood::Happy) => {
                s.sing(at, 0.15, [520.0, 560.0, 540.0], 0.45);
                s.sing(at + 0.16, 0.24, [660.0, 740.0, 690.0], 0.5);
            }
            (Voice::Plain, Mood::Ask) => s.sing(at, 0.28, [470.0, 560.0, 680.0], 0.4),
            (Voice::Plain, Mood::Grumpy) => s.sing(at, 0.25, [420.0, 380.0, 300.0], 0.4),
            (Voice::Plain, Mood::Sleepy) => s.sing(at, 0.5, [430.0, 470.0, 320.0], 0.3),
            (Voice::Plain, Mood::Short) => s.sing(at, 0.17, [440.0, 580.0, 560.0], 0.5),

            // a rolled chirrup, and only then the meow, if it can be bothered
            (Voice::Tabby, Mood::Happy) => {
                s.call(Throat { rough: (27.0, 0.85), ..t }, at, 0.17, [390.0, 450.0, 520.0], [M, M, O], 0.45);
                s.call(smooth, at + 0.17, 0.36, [540.0, 640.0, 410.0], [E, A, U], 0.5);
            }
            (Voice::Tabby, Mood::Ask) => s.call(Throat { rough: (27.0, 0.75), ..t }, at, 0.27, [370.0, 460.0, 690.0], [M, O, A], 0.45),
            (Voice::Tabby, Mood::Grumpy) => s.call(Throat { rough: (31.0, 0.6), ..t }, at, 0.4, [430.0, 400.0, 280.0], [M, AE, M], 0.45),
            (Voice::Tabby, Mood::Sleepy) => {
                // in and out, never stopping
                s.pulses(at, 0.34, (23.0, 25.0), (330.0, 350.0), 0.012, 0.35);
                s.puff(at, 0.34, 0.05, (500.0, 700.0));
                s.pulses(at + 0.4, 0.4, (26.0, 24.0), (300.0, 270.0), 0.012, 0.42);
                s.puff(at + 0.4, 0.4, 0.05, (650.0, 450.0));
            }
            (Voice::Tabby, Mood::Short) => s.call(Throat { rough: (27.0, 0.85), ..t }, at, 0.2, [400.0, 500.0, 600.0], [M, O, O], 0.45),

            (Voice::Kitten, Mood::Happy) => {
                s.call(t, at, 0.2, [700.0, 860.0, 700.0], [I, E, U], 0.42);
                s.call(t, at + 0.25, 0.36, [720.0, 920.0, 600.0], [I, A, U], 0.5);
            }
            (Voice::Kitten, Mood::Ask) => s.call(t, at, 0.5, [600.0, 760.0, 900.0], [I, A, O], 0.45),
            (Voice::Kitten, Mood::Grumpy) => s.call(Throat { rough: (30.0, 0.35), ..t }, at, 0.46, [560.0, 600.0, 380.0], [I, AE, U], 0.45),
            (Voice::Kitten, Mood::Sleepy) => s.call(Throat { breath: 0.14, ..t }, at, 0.55, [620.0, 700.0, 470.0], [M, E, M], 0.3),
            (Voice::Kitten, Mood::Short) => s.call(t, at, 0.24, [680.0, 850.0, 640.0], [I, A, U], 0.45),

            // a bark is a very short note that falls, with a rush of air on it
            (Voice::Puppy, Mood::Happy) => {
                let n = 2 + pick % 2;
                for i in 0..n {
                    let up = 1.0 + 0.05 * (i % 2) as f32;
                    bark(s, t, at + i as f32 * 0.2, 0.13, 640.0 * up);
                }
            }
            (Voice::Puppy, Mood::Ask) => {
                // the whimper through the nose, up at the end
                let whine = Throat { rough: (0.0, 0.0), hoarse: 0.0, round: 1.9, breath: 0.06, attack: 0.05, vib: (7.0, 0.015), ..t };
                s.call(whine, at, 0.42, [640.0, 780.0, 960.0], [M, U, M], 0.4);
                bark(s, t, at + 0.5, 0.1, 600.0);
            }
            (Voice::Puppy, Mood::Grumpy) => {
                s.pulses(at, 0.36, (36.0, 42.0), (380.0, 430.0), 0.009, 0.5);
                bark(s, t, at + 0.36, 0.14, 470.0);
            }
            (Voice::Puppy, Mood::Sleepy) => {
                s.puff(at, 0.2, 0.14, (700.0, 1000.0));
                s.call(
                    Throat { rough: (0.0, 0.0), hoarse: 0.0, breath: 0.2, attack: 0.06, ..t },
                    at + 0.2,
                    0.46,
                    [520.0, 450.0, 310.0],
                    [M, U, M],
                    0.35,
                );
            }
            (Voice::Puppy, Mood::Short) => bark(s, t, at, 0.12, 620.0 + (pick % 3) as f32 * 40.0),

            (Voice::Dragon, Mood::Happy) => {
                s.call(t, at, 0.14, [420.0, 560.0, 700.0], [O, A, E], 0.45);
                s.call(t, at + 0.16, 0.18, [560.0, 760.0, 640.0], [O, A, E], 0.5);
                crackle(s, at + 0.34, 0.26, 0.3);
            }
            (Voice::Dragon, Mood::Ask) => {
                s.call(t, at, 0.3, [400.0, 480.0, 700.0], [M, O, E], 0.45);
                crackle(s, at + 0.28, 0.12, 0.16);
            }
            (Voice::Dragon, Mood::Grumpy) => {
                s.pulses(at, 0.3, (40.0, 34.0), (420.0, 340.0), 0.01, 0.5);
                s.puff(at + 0.28, 0.36, 0.3, (1300.0, 600.0));
            }
            (Voice::Dragon, Mood::Sleepy) => {
                s.call(t, at, 0.32, [420.0, 390.0, 290.0], [O, O, M], 0.3);
                s.puff(at + 0.28, 0.44, 0.14, (900.0, 500.0));
            }
            (Voice::Dragon, Mood::Short) => {
                s.call(t, at, 0.17, [430.0, 620.0, 660.0], [O, A, E], 0.45);
                crackle(s, at + 0.15, 0.1, 0.18);
            }

            // eleven pulses, a breath, five more: that's what a tree frog does
            (Voice::Frog, Mood::Happy) => {
                ribbit(s, at, 1.0);
                ribbit(s, at + 0.4, 1.06);
            }
            (Voice::Frog, Mood::Ask) => {
                s.pulses(at, 0.13, (80.0, 86.0), (640.0, 720.0), 0.006, 0.45);
                s.pulses(at + 0.18, 0.13, (90.0, 100.0), (820.0, 1200.0), 0.006, 0.5);
            }
            (Voice::Frog, Mood::Grumpy) => s.pulses(at, 0.55, (46.0, 34.0), (470.0, 390.0), 0.011, 0.5),
            (Voice::Frog, Mood::Sleepy) => s.pulses(at, 0.78, (26.0, 13.0), (430.0, 350.0), 0.014, 0.4),
            (Voice::Frog, Mood::Short) => ribbit(s, at, 0.97 + (pick % 3) as f32 * 0.03),

            (Voice::Robot, Mood::Happy) => {
                let tune = [[523.0, 659.0, 784.0], [659.0, 523.0, 880.0], [587.0, 587.0, 784.0]][(pick % 3) as usize];
                for (i, f) in tune.into_iter().enumerate() {
                    s.call(t, at + i as f32 * 0.13, 0.12, [f, f, f], [O, O, O], 0.4);
                }
            }
            (Voice::Robot, Mood::Ask) => {
                s.call(t, at, 0.1, [523.0, 523.0, 523.0], [U, U, U], 0.35);
                s.call(t, at + 0.12, 0.22, [523.0, 640.0, 880.0], [U, O, E], 0.42);
            }
            (Voice::Robot, Mood::Grumpy) => {
                s.call(t, at, 0.18, [392.0, 392.0, 392.0], [O, O, O], 0.4);
                s.call(t, at + 0.2, 0.32, [294.0, 294.0, 277.0], [O, O, U], 0.42);
            }
            (Voice::Robot, Mood::Sleepy) => s.call(Throat { attack: 0.03, ..t }, at, 0.7, [587.0, 370.0, 196.0], [E, O, M], 0.35),
            (Voice::Robot, Mood::Short) => {
                let f = [523.0, 587.0, 659.0][(pick % 3) as usize];
                s.call(t, at, 0.08, [f, f, f], [O, O, O], 0.4);
                s.call(t, at + 0.09, 0.1, [f * 1.335, f * 1.335, f * 1.335], [O, O, O], 0.4);
            }

            (Voice::Rabbit, Mood::Happy) => {
                // the honking a rabbit does while it runs round your feet
                for i in 0..4 {
                    s.call(t, at + i as f32 * 0.15, 0.1, [330.0, 390.0 + i as f32 * 14.0, 330.0], [M, U, M], 0.45);
                }
            }
            (Voice::Rabbit, Mood::Ask) => {
                for i in 0..4 {
                    s.puff(at + i as f32 * 0.1, 0.07, 0.24, (1300.0, 1700.0));
                }
                s.call(t, at + 0.42, 0.14, [360.0, 430.0, 520.0], [M, U, U], 0.35);
            }
            (Voice::Rabbit, Mood::Grumpy) => {
                s.call(t, at, 0.16, [360.0, 330.0, 260.0], [M, O, M], 0.45);
                s.pat(at + 0.22, 0.16, 190.0, 95.0, 0.8);
            }
            (Voice::Rabbit, Mood::Sleepy) => s.pulses(at, 0.75, (13.0, 11.0), (760.0, 700.0), 0.006, 0.3),
            (Voice::Rabbit, Mood::Short) => s.call(t, at, 0.12, [340.0, 420.0, 350.0], [M, U, M], 0.45),

            (Voice::Panda, Mood::Happy) => {
                s.call(t, at, 0.24, [520.0, 600.0, 540.0], [M, AE, AE], 0.45);
                s.call(t, at + 0.27, 0.44, [560.0, 610.0, 430.0], [M, AE, O], 0.5);
            }
            (Voice::Panda, Mood::Ask) => s.call(t, at, 0.48, [430.0, 520.0, 660.0], [M, AE, E], 0.45),
            (Voice::Panda, Mood::Grumpy) => {
                s.puff(at, 0.1, 0.22, (900.0, 600.0));
                s.call(Throat { vib: (5.0, 0.01), rough: (40.0, 0.4), ..t }, at + 0.08, 0.24, [420.0, 390.0, 290.0], [M, O, M], 0.45);
            }
            (Voice::Panda, Mood::Sleepy) => {
                s.call(Throat { vib: (6.0, 0.03), breath: 0.08, ..t }, at, 0.7, [400.0, 430.0, 300.0], [M, O, M], 0.35)
            }
            (Voice::Panda, Mood::Short) => s.call(t, at, 0.27, [500.0, 590.0, 500.0], [M, AE, O], 0.45),

            (Voice::Fox, Mood::Happy) => {
                for i in 0..4 {
                    let f = 1.0 - i as f32 * 0.03;
                    s.call(t, at + i as f32 * 0.15, 0.12, [560.0 * f, 860.0 * f, 520.0 * f], [U, A, O], 0.5);
                }
            }
            (Voice::Fox, Mood::Ask) => s.call(t, at, 0.24, [560.0, 700.0, 980.0], [U, A, E], 0.45),
            (Voice::Fox, Mood::Grumpy) => {
                // the stuttering row two foxes have
                for i in 0..7 {
                    let f = 520.0 + s.rng.range(-50.0, 50.0);
                    s.call(t, at + i as f32 * 0.07, 0.055, [f, f * 1.12, f * 0.9], [E, AE, E], 0.45);
                }
            }
            (Voice::Fox, Mood::Sleepy) => {
                s.call(Throat { breath: 0.14, attack: 0.08, ..t }, at, 0.62, [600.0, 760.0, 400.0], [M, A, M], 0.32)
            }
            (Voice::Fox, Mood::Short) => s.call(t, at, 0.14, [560.0, 860.0, 540.0], [U, A, O], 0.5),

            (Voice::Hamster, Mood::Happy) => {
                for i in 0..(4 + pick % 2) {
                    let f = 960.0 + s.rng.range(-60.0, 110.0);
                    s.call(t, at + i as f32 * 0.095, 0.065, [f * 0.8, f, f * 0.86], [I, I, E], 0.45);
                }
            }
            (Voice::Hamster, Mood::Ask) => {
                s.call(t, at, 0.07, [800.0, 880.0, 900.0], [I, I, I], 0.4);
                s.call(t, at + 0.1, 0.12, [860.0, 1000.0, 1150.0], [I, I, I], 0.45);
            }
            (Voice::Hamster, Mood::Grumpy) => {
                s.pulses(at, 0.36, (19.0, 22.0), (900.0, 860.0), 0.004, 0.4);
                s.call(t, at + 0.4, 0.13, [820.0, 760.0, 600.0], [I, E, I], 0.42);
            }
            (Voice::Hamster, Mood::Sleepy) => {
                for (i, f) in [760.0, 700.0].into_iter().enumerate() {
                    s.call(Throat { breath: 0.16, ..t }, at + i as f32 * 0.34, 0.2, [f, f * 1.08, f * 0.8], [M, I, M], 0.3);
                }
            }
            (Voice::Hamster, Mood::Short) => s.call(t, at, 0.09, [800.0, 1040.0, 900.0], [I, I, E], 0.45),

            (Voice::Hedgehog, Mood::Happy) => {
                snuffle(s, at, 5, 0.24);
                s.whistle(at + 0.5, 0.24, [620.0, 760.0, 700.0], 0.16);
            }
            (Voice::Hedgehog, Mood::Ask) => {
                snuffle(s, at, 3, 0.24);
                s.call(t, at + 0.34, 0.2, [430.0, 500.0, 640.0], [M, U, U], 0.35);
            }
            (Voice::Hedgehog, Mood::Grumpy) => {
                s.puff(at, 0.16, 0.4, (1100.0, 700.0));
                s.pat(at + 0.03, 0.1, 260.0, 170.0, 0.3);
                s.puff(at + 0.24, 0.13, 0.32, (1000.0, 650.0));
            }
            (Voice::Hedgehog, Mood::Sleepy) => {
                s.puff(at, 0.32, 0.16, (500.0, 800.0));
                s.whistle(at + 0.36, 0.4, [560.0, 640.0, 540.0], 0.12);
            }
            (Voice::Hedgehog, Mood::Short) => {
                snuffle(s, at, 2, 0.24);
                s.call(t, at + 0.2, 0.13, [470.0, 560.0, 520.0], [M, U, M], 0.35);
            }

            (Voice::Owl, Mood::Happy) => {
                s.call(t, at, 0.2, [400.0, 440.0, 410.0], [U, U, U], 0.45);
                s.call(t, at + 0.26, 0.12, [420.0, 450.0, 430.0], [U, U, U], 0.4);
                s.call(t, at + 0.4, 0.38, [440.0, 470.0, 390.0], [U, U, U], 0.5);
            }
            (Voice::Owl, Mood::Ask) => s.call(t, at, 0.42, [390.0, 420.0, 560.0], [U, U, O], 0.45),
            (Voice::Owl, Mood::Grumpy) => {
                // claps its beak at you
                s.pat(at, 0.06, 620.0, 430.0, 0.4);
                s.pat(at + 0.11, 0.06, 600.0, 420.0, 0.4);
                s.call(t, at + 0.2, 0.36, [400.0, 370.0, 290.0], [U, U, U], 0.45);
            }
            (Voice::Owl, Mood::Sleepy) => s.call(Throat { rough: (11.0, 0.7), ..t }, at, 0.78, [470.0, 430.0, 330.0], [U, U, U], 0.4),
            (Voice::Owl, Mood::Short) => s.call(t, at, 0.24, [390.0, 450.0, 410.0], [U, U, U], 0.45),

            (Voice::Axolotl, Mood::Happy) => {
                for (i, f) in [330.0, 400.0, 360.0, 470.0].into_iter().enumerate() {
                    bubble(s, at + i as f32 * 0.12, f, 0.4);
                }
                s.call(t, at + 0.46, 0.2, [520.0, 640.0, 600.0], [M, U, O], 0.3);
            }
            (Voice::Axolotl, Mood::Ask) => {
                bubble(s, at, 340.0, 0.4);
                s.call(t, at + 0.12, 0.24, [420.0, 520.0, 680.0], [M, U, O], 0.4);
            }
            (Voice::Axolotl, Mood::Grumpy) => {
                for (i, f) in [260.0, 220.0, 190.0].into_iter().enumerate() {
                    bubble(s, at + i as f32 * 0.16, f, 0.5);
                }
            }
            (Voice::Axolotl, Mood::Sleepy) => {
                for (i, f) in [300.0, 260.0].into_iter().enumerate() {
                    bubble(s, at + i as f32 * 0.38, f, 0.35);
                }
            }
            (Voice::Axolotl, Mood::Short) => {
                bubble(s, at, 380.0, 0.4);
                bubble(s, at + 0.1, 480.0, 0.42);
            }

            (Voice::Turtle, Mood::Happy) => {
                tock(s, at, 0.4);
                tock(s, at + 0.12, 0.34);
                s.call(t, at + 0.22, 0.17, [470.0, 560.0, 400.0], [E, A, U], 0.5);
            }
            (Voice::Turtle, Mood::Ask) => {
                s.call(t, at, 0.26, [330.0, 360.0, 470.0], [M, U, O], 0.42);
                tock(s, at + 0.3, 0.3);
            }
            (Voice::Turtle, Mood::Grumpy) => {
                // the air a turtle lets out when it pulls its head in
                s.puff(at, 0.42, 0.34, (1500.0, 800.0));
                tock(s, at + 0.4, 0.34);
            }
            (Voice::Turtle, Mood::Sleepy) => {
                s.call(Throat { breath: 0.32, attack: 0.1, ..t }, at, 0.7, [320.0, 340.0, 240.0], [M, O, M], 0.35)
            }
            (Voice::Turtle, Mood::Short) => s.call(t, at, 0.15, [420.0, 540.0, 410.0], [E, A, U], 0.5),

            (Voice::Parrot, Mood::Happy) => {
                if pick % 3 == 0 {
                    // the whistle every parrot learns first
                    s.whistle(at, 0.24, [760.0, 960.0, 1380.0], 0.3);
                    s.whistle(at + 0.3, 0.36, [880.0, 1240.0, 700.0], 0.34);
                } else {
                    squawk(s, t, at, 0.2, 1.0);
                    squawk(s, t, at + 0.25, 0.36, 1.1);
                }
            }
            (Voice::Parrot, Mood::Ask) => {
                s.pulses(at, 0.12, (24.0, 30.0), (900.0, 950.0), 0.005, 0.35);
                s.call(Throat { rough: (60.0, 0.5), ..t }, at + 0.14, 0.32, [520.0, 600.0, 860.0], [O, A, AE], 0.45);
            }
            (Voice::Parrot, Mood::Grumpy) => {
                s.pulses(at, 0.22, (30.0, 34.0), (620.0, 660.0), 0.008, 0.45);
                squawk(s, t, at + 0.22, 0.34, 0.78);
            }
            (Voice::Parrot, Mood::Sleepy) => {
                // grinding its beak, which is what they do just before they nod off
                for i in 0..3 {
                    s.pulses(at + i as f32 * 0.27, 0.17, (31.0, 27.0), (840.0, 780.0), 0.005, 0.32);
                }
            }
            (Voice::Parrot, Mood::Short) => squawk(s, t, at, 0.22, 1.0 + (pick % 3) as f32 * 0.05),

            (Voice::Jelly, Mood::Happy) => {
                s.call(Throat { vib: (10.0, 0.14), ..t }, at, 0.28, [300.0, 520.0, 420.0], [M, O, I], 0.45);
                s.call(Throat { vib: (8.0, 0.16), ..t }, at + 0.28, 0.44, [360.0, 640.0, 560.0], [M, O, I], 0.5);
            }
            (Voice::Jelly, Mood::Ask) => s.call(Throat { vib: (9.0, 0.1), ..t }, at, 0.36, [320.0, 420.0, 720.0], [M, O, I], 0.45),
            (Voice::Jelly, Mood::Grumpy) => s.call(Throat { vib: (6.0, 0.12), ..t }, at, 0.44, [420.0, 330.0, 220.0], [O, U, M], 0.45),
            (Voice::Jelly, Mood::Sleepy) => {
                s.call(Throat { vib: (4.0, 0.1), attack: 0.08, ..t }, at, 0.72, [360.0, 340.0, 250.0], [M, U, M], 0.35)
            }
            (Voice::Jelly, Mood::Short) => s.call(Throat { vib: (11.0, 0.13), ..t }, at, 0.22, [320.0, 560.0, 520.0], [M, O, I], 0.45),

            (Voice::Toaster, Mood::Happy) => {
                // the lever, the spring, and up it comes
                s.pat(at, 0.07, 420.0, 260.0, 0.5);
                s.slide(at + 0.06, 0.1, 280.0, 620.0, 0.34, (0.0, 0.0));
                s.pluck(at + 0.16, 0.5, 880.0, 0.24);
                crunch(s, at + 0.36, 3, 0.22);
            }
            (Voice::Toaster, Mood::Ask) => {
                crunch(s, at, 2, 0.26);
                s.call(t, at + 0.2, 0.2, [400.0, 480.0, 620.0], [M, O, A], 0.4);
            }
            (Voice::Toaster, Mood::Grumpy) => {
                // butter scraped on too thin
                s.puff(at, 0.2, 0.26, (1300.0, 1000.0));
                s.puff(at + 0.22, 0.26, 0.26, (1100.0, 700.0));
            }
            (Voice::Toaster, Mood::Sleepy) => {
                // going cold
                for (i, f) in [520.0, 470.0, 430.0].into_iter().enumerate() {
                    s.pat(at + i as f32 * (0.2 + i as f32 * 0.05), 0.06, f, f * 0.85, 0.3);
                }
            }
            (Voice::Toaster, Mood::Short) => {
                crunch(s, at, 1, 0.28);
                s.slide(at + 0.07, 0.09, 300.0, 560.0, 0.3, (0.0, 0.0));
            }

            (Voice::Cloud, Mood::Happy) => {
                s.call(t, at, 0.42, [400.0, 560.0, 680.0], [U, O, U], 0.4);
                for (i, f) in [900.0, 760.0, 1000.0].into_iter().enumerate() {
                    s.slide(at + 0.36 + i as f32 * 0.09, 0.06, f * 0.8, f, 0.14, (0.0, 0.0));
                }
            }
            (Voice::Cloud, Mood::Ask) => s.call(t, at, 0.42, [380.0, 440.0, 640.0], [U, U, O], 0.4),
            (Voice::Cloud, Mood::Grumpy) => {
                s.pulses(at, 0.62, (24.0, 15.0), (240.0, 170.0), 0.022, 0.6);
                s.puff(at, 0.6, 0.2, (420.0, 260.0));
            }
            (Voice::Cloud, Mood::Sleepy) => {
                s.puff(at, 0.4, 0.26, (400.0, 760.0));
                s.puff(at + 0.36, 0.44, 0.24, (740.0, 340.0));
            }
            (Voice::Cloud, Mood::Short) => {
                s.call(t, at, 0.24, [420.0, 560.0, 520.0], [U, O, U], 0.4);
                s.slide(at + 0.22, 0.06, 700.0, 900.0, 0.14, (0.0, 0.0));
            }

            (Voice::Alien, Mood::Happy) => {
                s.call(t, at, 0.3, [420.0, 860.0, 560.0], [U, I, U], 0.42);
                s.call(t, at + 0.3, 0.34, [560.0, 700.0, 1040.0], [O, E, I], 0.42);
            }
            (Voice::Alien, Mood::Ask) => s.call(Throat { vib: (13.0, 0.1), ..t }, at, 0.4, [480.0, 520.0, 960.0], [U, U, I], 0.42),
            (Voice::Alien, Mood::Grumpy) => s.call(Throat { vib: (7.0, 0.1), ..t }, at, 0.44, [620.0, 420.0, 300.0], [I, O, U], 0.42),
            (Voice::Alien, Mood::Sleepy) => {
                s.call(Throat { vib: (3.6, 0.09), attack: 0.08, ..t }, at, 0.74, [560.0, 480.0, 340.0], [U, O, M], 0.32)
            }
            (Voice::Alien, Mood::Short) => s.call(t, at, 0.2, [500.0, 860.0, 640.0], [U, I, U], 0.42),

            (Voice::Pompom, Mood::Happy) => {
                for (i, f) in [470.0, 470.0, 620.0].into_iter().enumerate() {
                    s.call(t, at + i as f32 * 0.17, 0.15, [f * 0.72, f, f * 0.94], [M, O, M], 0.5);
                }
            }
            (Voice::Pompom, Mood::Ask) => s.call(t, at, 0.24, [380.0, 470.0, 640.0], [M, O, O], 0.45),
            (Voice::Pompom, Mood::Grumpy) => s.call(t, at, 0.26, [440.0, 380.0, 280.0], [M, O, M], 0.45),
            (Voice::Pompom, Mood::Sleepy) => {
                s.call(Throat { attack: 0.05, ..t }, at, 0.26, [360.0, 390.0, 340.0], [M, U, M], 0.35);
                s.call(Throat { attack: 0.05, ..t }, at + 0.32, 0.36, [340.0, 350.0, 270.0], [M, U, M], 0.32);
            }
            (Voice::Pompom, Mood::Short) => s.call(t, at, 0.16, [360.0, 520.0, 480.0], [M, O, M], 0.5),

            (Voice::Wolf, Mood::Happy) => {
                s.call(Throat { attack: 0.01, breath: 0.16, ..t }, at, 0.11, [520.0, 700.0, 460.0], [U, A, O], 0.45);
                s.call(t, at + 0.16, 0.6, [380.0, 640.0, 500.0], [U, O, U], 0.48);
            }
            (Voice::Wolf, Mood::Ask) => s.call(Throat { round: 1.9, attack: 0.06, ..t }, at, 0.46, [620.0, 700.0, 860.0], [M, U, M], 0.4),
            (Voice::Wolf, Mood::Grumpy) => s.pulses(at, 0.6, (32.0, 38.0), (330.0, 380.0), 0.012, 0.5),
            (Voice::Wolf, Mood::Sleepy) => {
                s.call(Throat { breath: 0.16, attack: 0.1, ..t }, at, 0.7, [470.0, 420.0, 270.0], [M, U, M], 0.35)
            }
            (Voice::Wolf, Mood::Short) => {
                s.call(Throat { attack: 0.012, breath: 0.16, ..t }, at, 0.15, [460.0, 660.0, 420.0], [U, A, O], 0.45)
            }

            (Voice::Bee, Mood::Happy) => {
                buzz(s, t, at, 0.22, [230.0, 270.0, 250.0]);
                buzz(s, t, at + 0.26, 0.14, [260.0, 300.0, 290.0]);
                buzz(s, t, at + 0.42, 0.28, [280.0, 350.0, 320.0]);
            }
            (Voice::Bee, Mood::Ask) => buzz(s, t, at, 0.36, [230.0, 260.0, 380.0]),
            (Voice::Bee, Mood::Grumpy) => buzz(s, Throat { rough: (22.0, 0.5), ..t }, at, 0.5, [230.0, 220.0, 190.0]),
            (Voice::Bee, Mood::Sleepy) => buzz(s, Throat { rough: (9.0, 0.6), ..t }, at, 0.78, [230.0, 200.0, 150.0]),
            (Voice::Bee, Mood::Short) => buzz(s, t, at, 0.17, [230.0, 300.0, 280.0]),

            // the first quack is the big one, and then it runs out of quack
            (Voice::Duck, Mood::Happy) => {
                for i in 0..3 {
                    let k = i as f32;
                    quack(s, t, at + k * 0.23, 0.2 - k * 0.03, 1.0 - k * 0.07, 0.5 - k * 0.12);
                }
            }
            (Voice::Duck, Mood::Ask) => s.call(t, at, 0.28, [270.0, 320.0, 420.0], [AE, AE, E], 0.45),
            (Voice::Duck, Mood::Grumpy) => {
                quack(s, t, at, 0.16, 0.76, 0.45);
                quack(s, t, at + 0.2, 0.2, 0.7, 0.45);
            }
            (Voice::Duck, Mood::Sleepy) => {
                for i in 0..3 {
                    quack(s, Throat { breath: 0.2, ..t }, at + i as f32 * 0.24, 0.11, 0.68, 0.3 - i as f32 * 0.05);
                }
            }
            (Voice::Duck, Mood::Short) => quack(s, t, at, 0.18, 0.98 + (pick % 3) as f32 * 0.05, 0.5),

            (Voice::Sloth, Mood::Happy) => s.call(t, at, 0.78, [560.0, 760.0, 680.0], [E, AE, I], 0.42),
            (Voice::Sloth, Mood::Ask) => s.call(t, at, 0.68, [520.0, 560.0, 760.0], [M, E, I], 0.4),
            (Voice::Sloth, Mood::Grumpy) => s.call(t, at, 0.7, [480.0, 440.0, 330.0], [E, O, M], 0.4),
            (Voice::Sloth, Mood::Sleepy) => s.call(Throat { breath: 0.2, ..t }, at, 0.84, [420.0, 470.0, 260.0], [M, A, M], 0.32),
            (Voice::Sloth, Mood::Short) => s.call(t, at, 0.42, [540.0, 680.0, 600.0], [E, AE, E], 0.42),

            (Voice::Lamb, Mood::Happy) => {
                s.call(t, at, 0.22, [520.0, 580.0, 560.0], [M, AE, AE], 0.45);
                s.call(t, at + 0.26, 0.5, [560.0, 610.0, 500.0], [M, AE, AE], 0.5);
            }
            (Voice::Lamb, Mood::Ask) => s.call(t, at, 0.46, [500.0, 560.0, 720.0], [M, AE, E], 0.45),
            (Voice::Lamb, Mood::Grumpy) => s.call(Throat { rough: (11.0, 0.6), ..t }, at, 0.42, [470.0, 440.0, 350.0], [M, AE, O], 0.45),
            (Voice::Lamb, Mood::Sleepy) => {
                s.call(Throat { rough: (6.0, 0.45), attack: 0.08, ..t }, at, 0.76, [450.0, 460.0, 360.0], [M, AE, M], 0.35)
            }
            (Voice::Lamb, Mood::Short) => s.call(t, at, 0.28, [510.0, 580.0, 530.0], [M, AE, AE], 0.45),

            (Voice::Cheetah, Mood::Happy) => {
                for i in 0..3 {
                    s.call(t, at + i as f32 * 0.2, 0.15, [1080.0, 1140.0, 600.0], [I, E, U], 0.45);
                }
            }
            (Voice::Cheetah, Mood::Ask) => s.call(t, at, 0.24, [760.0, 1000.0, 1120.0], [U, E, I], 0.42),
            (Voice::Cheetah, Mood::Grumpy) => {
                s.pulses(at, 0.34, (28.0, 32.0), (420.0, 380.0), 0.01, 0.5);
                s.call(t, at + 0.36, 0.2, [900.0, 820.0, 480.0], [E, A, U], 0.45);
            }
            (Voice::Cheetah, Mood::Sleepy) => {
                s.pulses(at, 0.36, (21.0, 23.0), (300.0, 320.0), 0.015, 0.4);
                s.pulses(at + 0.42, 0.4, (24.0, 21.0), (280.0, 250.0), 0.015, 0.46);
            }
            (Voice::Cheetah, Mood::Short) => s.call(t, at, 0.17, [1000.0, 1120.0, 620.0], [I, E, U], 0.45),

            (Voice::Octopus, Mood::Happy) => {
                for i in 0..8 {
                    let f = s.rng.range(250.0, 520.0);
                    pop(s, at + i as f32 * 0.085, f, 0.42);
                }
            }
            (Voice::Octopus, Mood::Ask) => {
                for (i, f) in [260.0, 330.0, 440.0].into_iter().enumerate() {
                    pop(s, at + i as f32 * 0.11, f, 0.42);
                }
                s.call(t, at + 0.32, 0.2, [400.0, 480.0, 600.0], [U, O, O], 0.32);
            }
            (Voice::Octopus, Mood::Grumpy) => {
                pop(s, at, 230.0, 0.5);
                s.call(t, at + 0.08, 0.4, [360.0, 300.0, 220.0], [O, U, M], 0.4);
            }
            (Voice::Octopus, Mood::Sleepy) => {
                for (i, f) in [300.0, 270.0, 230.0].into_iter().enumerate() {
                    pop(s, at + i as f32 * 0.28, f, 0.34);
                }
            }
            (Voice::Octopus, Mood::Short) => {
                pop(s, at, 300.0, 0.45);
                pop(s, at + 0.09, 430.0, 0.45);
            }

            (Voice::Girl, Mood::Happy) => {
                for i in 0..3 {
                    let f = 640.0 - i as f32 * 30.0;
                    s.puff(at + i as f32 * 0.13, 0.04, 0.05, (1400.0, 1100.0));
                    s.call(t, at + 0.02 + i as f32 * 0.13, 0.1, [f * 0.94, f, f * 0.86], [E, A, E], 0.45);
                }
                peep(s, at + 0.46);
                peep(s, at + 0.58);
            }
            (Voice::Girl, Mood::Ask) => {
                s.call(t, at, 0.28, [440.0, 460.0, 640.0], [M, M, M], 0.42);
                peep(s, at + 0.36);
            }
            (Voice::Girl, Mood::Grumpy) => s.call(t, at, 0.34, [520.0, 480.0, 360.0], [M, E, M], 0.42),
            (Voice::Girl, Mood::Sleepy) => {
                s.call(Throat { breath: 0.18, attack: 0.09, ..t }, at, 0.72, [470.0, 560.0, 330.0], [M, A, M], 0.35)
            }
            (Voice::Girl, Mood::Short) => {
                s.call(t, at, 0.16, [520.0, 620.0, 580.0], [U, O, O], 0.45);
                if pick % 2 == 0 {
                    peep(s, at + 0.2);
                }
            }

            (Voice::Kitsune, Mood::Happy) => {
                kon(s, t, at, 700.0);
                kon(s, t, at + 0.27, 780.0);
            }
            (Voice::Kitsune, Mood::Ask) => {
                s.puff(at, 0.03, 0.2, (1500.0, 1000.0));
                s.call(t, at + 0.015, 0.3, [600.0, 660.0, 900.0], [O, O, M], 0.45);
            }
            (Voice::Kitsune, Mood::Grumpy) => s.call(t, at, 0.44, [760.0, 640.0, 420.0], [I, U, U], 0.42),
            (Voice::Kitsune, Mood::Sleepy) => {
                s.call(Throat { attack: 0.08, breath: 0.12, ..t }, at, 0.66, [560.0, 640.0, 440.0], [M, U, M], 0.32)
            }
            (Voice::Kitsune, Mood::Short) => kon(s, t, at, 720.0),

            (Voice::Tanuki, Mood::Happy) => {
                for (i, (when, f)) in [(0.0, 230.0), (0.2, 290.0), (0.3, 270.0), (0.42, 220.0)].into_iter().enumerate() {
                    pon(s, at + when, f, if i == 1 || i == 2 { 0.5 } else { 0.7 });
                }
            }
            (Voice::Tanuki, Mood::Ask) => {
                pon(s, at, 250.0, 0.6);
                s.call(t, at + 0.14, 0.3, [400.0, 440.0, 580.0], [M, U, U], 0.34);
            }
            (Voice::Tanuki, Mood::Grumpy) => {
                s.call(t, at, 0.3, [380.0, 350.0, 260.0], [M, O, M], 0.42);
                pon(s, at + 0.32, 190.0, 0.7);
            }
            (Voice::Tanuki, Mood::Sleepy) => {
                s.call(Throat { attack: 0.08, ..t }, at, 0.4, [330.0, 350.0, 300.0], [M, M, M], 0.36);
                s.puff(at + 0.42, 0.36, 0.14, (700.0, 420.0));
            }
            (Voice::Tanuki, Mood::Short) => pon(s, at, 240.0 + (pick % 3) as f32 * 25.0, 0.7),

            (Voice::Dinosaur, Mood::Happy) => {
                // it starts out so well
                s.call(t, at, 0.3, [330.0, 400.0, 430.0], [O, A, A], 0.48);
                s.call(smooth, at + 0.29, 0.2, [780.0, 960.0, 760.0], [E, I, E], 0.42);
            }
            (Voice::Dinosaur, Mood::Ask) => {
                s.call(t, at, 0.2, [360.0, 420.0, 460.0], [O, O, A], 0.45);
                s.call(smooth, at + 0.2, 0.16, [640.0, 760.0, 940.0], [E, I, I], 0.4);
            }
            (Voice::Dinosaur, Mood::Grumpy) => {
                s.pulses(at, 0.4, (30.0, 36.0), (390.0, 440.0), 0.01, 0.5);
                s.call(t, at + 0.36, 0.26, [470.0, 440.0, 330.0], [A, A, O], 0.45);
            }
            (Voice::Dinosaur, Mood::Sleepy) => {
                s.call(Throat { rough: (15.0, 0.6), attack: 0.08, ..t }, at, 0.72, [380.0, 420.0, 270.0], [M, A, M], 0.36)
            }
            (Voice::Dinosaur, Mood::Short) => {
                s.call(t, at, 0.1, [380.0, 420.0, 440.0], [O, A, A], 0.45);
                s.call(smooth, at + 0.1, 0.12, [700.0, 860.0, 740.0], [E, I, E], 0.4);
            }

            (Voice::Bat, Mood::Happy) => {
                for i in 0..6 {
                    let f = 1.0 + s.rng.range(-0.06, 0.1);
                    s.whistle(at + i as f32 * 0.085, 0.05, [1400.0 * f, 1200.0 * f, 860.0 * f], 0.3);
                }
            }
            (Voice::Bat, Mood::Ask) => {
                s.whistle(at, 0.06, [900.0, 1050.0, 1100.0], 0.28);
                s.whistle(at + 0.1, 0.11, [960.0, 1200.0, 1450.0], 0.3);
            }
            (Voice::Bat, Mood::Grumpy) => {
                for i in 0..4 {
                    s.whistle(at + i as f32 * 0.07, 0.055, [1000.0, 820.0, 620.0], 0.3);
                }
                s.puff(at + 0.3, 0.12, 0.2, (900.0, 600.0));
            }
            (Voice::Bat, Mood::Sleepy) => {
                for (i, f) in [900.0, 820.0].into_iter().enumerate() {
                    s.whistle(at + i as f32 * 0.32, 0.16, [f, f * 0.94, f * 0.76], 0.2);
                }
            }
            (Voice::Bat, Mood::Short) => {
                s.whistle(at, 0.05, [1350.0, 1150.0, 860.0], 0.3);
                s.whistle(at + 0.08, 0.06, [1400.0, 1220.0, 900.0], 0.3);
            }

            (Voice::Capybara, Mood::Happy) => {
                // puip-puip-puip
                for i in 0..5 {
                    let f = 420.0 + i as f32 * 16.0;
                    s.call(t, at + i as f32 * 0.12, 0.085, [f * 0.8, f * 1.1, f * 1.6], [U, E, I], 0.45);
                }
            }
            (Voice::Capybara, Mood::Ask) => s.whistle(at, 0.4, [560.0, 700.0, 1080.0], 0.32),
            (Voice::Capybara, Mood::Grumpy) => {
                s.call(Throat { rough: (36.0, 0.5), breath: 0.12, ..t }, at, 0.2, [420.0, 400.0, 300.0], [O, A, O], 0.45);
                s.pulses(at + 0.24, 0.3, (18.0, 20.0), (560.0, 520.0), 0.006, 0.4);
            }
            (Voice::Capybara, Mood::Sleepy) => s.pulses(at, 0.8, (15.0, 11.0), (500.0, 430.0), 0.01, 0.4),
            (Voice::Capybara, Mood::Short) => {
                s.call(t, at, 0.09, [360.0, 480.0, 700.0], [U, E, I], 0.45);
                s.call(t, at + 0.12, 0.1, [380.0, 520.0, 780.0], [U, E, I], 0.45);
            }

            (Voice::Ghost, Mood::Happy) => {
                s.call(t, at, 0.34, [400.0, 520.0, 480.0], [U, O, U], 0.4);
                s.call(t, at + 0.3, 0.52, [480.0, 700.0, 560.0], [U, O, U], 0.44);
            }
            (Voice::Ghost, Mood::Ask) => s.call(t, at, 0.52, [400.0, 460.0, 680.0], [U, U, O], 0.42),
            (Voice::Ghost, Mood::Grumpy) => s.call(t, at, 0.58, [440.0, 380.0, 270.0], [O, U, U], 0.42),
            (Voice::Ghost, Mood::Sleepy) => s.call(Throat { breath: 0.3, ..t }, at, 0.82, [330.0, 380.0, 280.0], [U, U, M], 0.32),
            (Voice::Ghost, Mood::Short) => s.call(Throat { attack: 0.04, ..t }, at, 0.26, [420.0, 580.0, 500.0], [U, O, U], 0.42),

            (Voice::Penguin, Mood::Happy) => {
                s.call(t, at, 0.14, [330.0, 390.0, 350.0], [M, A, O], 0.45);
                s.call(t, at + 0.18, 0.14, [350.0, 410.0, 370.0], [M, A, O], 0.45);
                s.call(t, at + 0.36, 0.42, [360.0, 460.0, 330.0], [M, A, U], 0.5);
            }
            (Voice::Penguin, Mood::Ask) => s.call(t, at, 0.4, [330.0, 380.0, 520.0], [M, O, A], 0.45),
            (Voice::Penguin, Mood::Grumpy) => {
                for i in 0..3 {
                    s.call(Throat { breath: 0.16, ..t }, at + i as f32 * 0.17, 0.12, [300.0, 290.0, 240.0], [M, AE, O], 0.45);
                }
            }
            (Voice::Penguin, Mood::Sleepy) => {
                s.call(Throat { rough: (20.0, 0.4), attack: 0.08, ..t }, at, 0.7, [320.0, 330.0, 230.0], [M, O, M], 0.35)
            }
            (Voice::Penguin, Mood::Short) => s.call(t, at, 0.2, [330.0, 420.0, 360.0], [M, A, O], 0.45),

            (Voice::Butterfly, Mood::Happy) => {
                flutter(s, at, 0.34, 0.1);
                for (i, f) in [659.0, 784.0, 988.0].into_iter().enumerate() {
                    s.pluck(at + 0.06 + i as f32 * 0.11, 0.5, f, 0.34);
                }
            }
            (Voice::Butterfly, Mood::Ask) => {
                flutter(s, at, 0.2, 0.09);
                s.pluck(at + 0.08, 0.4, 740.0, 0.3);
                s.pluck(at + 0.24, 0.5, 932.0, 0.32);
            }
            (Voice::Butterfly, Mood::Grumpy) => {
                flutter(s, at, 0.42, 0.16);
                s.pluck(at + 0.1, 0.4, 622.0, 0.3);
                s.pluck(at + 0.21, 0.45, 587.0, 0.3);
            }
            (Voice::Butterfly, Mood::Sleepy) => {
                flutter(s, at, 0.2, 0.06);
                s.pluck(at + 0.05, 0.7, 659.0, 0.26);
                s.pluck(at + 0.36, 0.8, 494.0, 0.24);
            }
            (Voice::Butterfly, Mood::Short) => {
                flutter(s, at, 0.13, 0.1);
                s.pluck(at + 0.04, 0.45, [784.0, 880.0, 988.0][(pick % 3) as usize], 0.34);
            }

            (Voice::Phoenix, Mood::Happy) => {
                s.call(smooth, at, 0.13, [620.0, 800.0, 900.0], [U, O, E], 0.42);
                s.call(t, at + 0.14, 0.42, [900.0, 1060.0, 800.0], [O, E, I], 0.45);
                crackle(s, at + 0.3, 0.34, 0.2);
            }
            (Voice::Phoenix, Mood::Ask) => {
                s.call(t, at, 0.3, [640.0, 760.0, 1050.0], [U, O, E], 0.42);
                crackle(s, at + 0.24, 0.12, 0.13);
            }
            (Voice::Phoenix, Mood::Grumpy) => {
                s.call(Throat { rough: (44.0, 0.45), ..t }, at, 0.24, [820.0, 760.0, 520.0], [E, A, O], 0.42);
                crackle(s, at + 0.12, 0.36, 0.3);
            }
            (Voice::Phoenix, Mood::Sleepy) => {
                s.call(Throat { vib: (6.0, 0.03), attack: 0.08, ..t }, at, 0.6, [640.0, 700.0, 480.0], [U, O, U], 0.32);
                crackle(s, at + 0.4, 0.3, 0.08);
            }
            (Voice::Phoenix, Mood::Short) => {
                s.call(t, at, 0.22, [700.0, 920.0, 960.0], [U, E, E], 0.42);
                crackle(s, at + 0.16, 0.1, 0.16);
            }

            (Voice::Anglerfish, Mood::Happy) => {
                s.call(t, at, 0.3, [330.0, 440.0, 400.0], [M, U, O], 0.45);
                s.call(t, at + 0.32, 0.36, [420.0, 540.0, 470.0], [M, U, O], 0.45);
                for (i, f) in [420.0, 560.0, 700.0].into_iter().enumerate() {
                    bubble(s, at + 0.42 + i as f32 * 0.09, f, 0.2);
                }
            }
            (Voice::Anglerfish, Mood::Ask) => {
                s.call(t, at, 0.42, [320.0, 380.0, 560.0], [M, U, U], 0.42);
                bubble(s, at + 0.42, 640.0, 0.24);
            }
            (Voice::Anglerfish, Mood::Grumpy) => {
                s.call(Throat { rough: (27.0, 0.5), ..t }, at, 0.5, [330.0, 300.0, 230.0], [M, O, M], 0.45);
                bubble(s, at + 0.44, 260.0, 0.3);
            }
            (Voice::Anglerfish, Mood::Sleepy) => {
                s.call(Throat { attack: 0.12, ..t }, at, 0.7, [300.0, 330.0, 240.0], [M, U, M], 0.34);
                bubble(s, at + 0.6, 340.0, 0.14);
            }
            (Voice::Anglerfish, Mood::Short) => {
                s.call(t, at, 0.26, [340.0, 460.0, 430.0], [M, U, U], 0.45);
                bubble(s, at + 0.2, 480.0 + (pick % 3) as f32 * 80.0, 0.22);
            }

            (Voice::Chameleon, Mood::Happy) => {
                s.pulses(at, 0.26, (30.0, 40.0), (330.0, 470.0), 0.012, 0.45);
                thwip(s, at + 0.3, 1.0);
                s.call(smooth, at + 0.42, 0.2, [430.0, 560.0, 500.0], [M, O, M], 0.4);
            }
            (Voice::Chameleon, Mood::Ask) => {
                s.pulses(at, 0.2, (26.0, 34.0), (320.0, 420.0), 0.012, 0.4);
                s.call(smooth, at + 0.22, 0.24, [400.0, 480.0, 640.0], [M, U, O], 0.4);
            }
            (Voice::Chameleon, Mood::Grumpy) => {
                s.puff(at, 0.4, 0.26, (1300.0, 900.0));
                s.pulses(at + 0.1, 0.34, (36.0, 26.0), (360.0, 280.0), 0.012, 0.36);
            }
            (Voice::Chameleon, Mood::Sleepy) => s.pulses(at, 0.8, (22.0, 12.0), (330.0, 260.0), 0.016, 0.4),
            (Voice::Chameleon, Mood::Short) => {
                thwip(s, at, 0.92 + (pick % 3) as f32 * 0.08);
                s.pulses(at + 0.11, 0.14, (34.0, 30.0), (400.0, 350.0), 0.012, 0.36);
            }

            (Voice::Astronaut, Mood::Happy) => {
                hiss(s, at, 0.09, 0.14);
                s.call(t, at + 0.1, 0.15, [420.0, 480.0, 460.0], [M, E, M], 0.42);
                s.call(t, at + 0.27, 0.24, [520.0, 620.0, 540.0], [M, A, M], 0.45);
                beep(s, at + 0.56, 784.0);
            }
            (Voice::Astronaut, Mood::Ask) => {
                beep(s, at, 698.0);
                hiss(s, at + 0.12, 0.05, 0.1);
                s.call(t, at + 0.16, 0.28, [430.0, 470.0, 660.0], [M, O, E], 0.42);
            }
            (Voice::Astronaut, Mood::Grumpy) => {
                hiss(s, at, 0.16, 0.2);
                s.call(t, at + 0.14, 0.3, [430.0, 400.0, 300.0], [M, O, M], 0.42);
                beep(s, at + 0.48, 440.0);
            }
            (Voice::Astronaut, Mood::Sleepy) => {
                s.puff(at, 0.34, 0.14, (500.0, 800.0));
                s.puff(at + 0.42, 0.4, 0.14, (800.0, 450.0));
                beep(s, at + 0.84, 523.0);
            }
            (Voice::Astronaut, Mood::Short) => {
                beep(s, at, [659.0, 698.0, 784.0][(pick % 3) as usize]);
                s.call(t, at + 0.11, 0.16, [450.0, 540.0, 500.0], [M, E, M], 0.42);
            }

            (Voice::Golem, Mood::Happy) => {
                knock(s, at, 300.0, 0.6);
                knock(s, at + 0.13, 380.0, 0.6);
                s.call(t, at + 0.2, 0.46, [360.0, 470.0, 400.0], [M, O, U], 0.42);
            }
            (Voice::Golem, Mood::Ask) => {
                s.call(t, at, 0.42, [340.0, 380.0, 520.0], [M, O, O], 0.42);
                knock(s, at + 0.44, 420.0, 0.5);
            }
            (Voice::Golem, Mood::Grumpy) => {
                s.pulses(at, 0.44, (17.0, 13.0), (300.0, 230.0), 0.016, 0.5);
                knock(s, at + 0.46, 220.0, 0.8);
            }
            (Voice::Golem, Mood::Sleepy) => {
                s.call(Throat { attack: 0.14, rough: (9.0, 0.4), ..t }, at, 0.8, [330.0, 340.0, 260.0], [M, O, M], 0.36)
            }
            (Voice::Golem, Mood::Short) => {
                knock(s, at, 320.0 + (pick % 3) as f32 * 40.0, 0.6);
                s.call(t, at + 0.06, 0.24, [370.0, 430.0, 380.0], [M, O, M], 0.42);
            }

            // a short, wet, hollow bark, always in a row
            (Voice::Seal, Mood::Happy) => {
                for i in 0..3 + pick % 2 {
                    let up = 1.0 + 0.04 * (i % 2) as f32;
                    s.call(t, at + i as f32 * 0.19, 0.13, [430.0 * up, 540.0 * up, 400.0 * up], [O, A, O], 0.48);
                }
            }
            (Voice::Seal, Mood::Ask) => {
                let pup = Throat { rough: (12.0, 0.25), hoarse: 0.0, round: 1.2, attack: 0.04, breath: 0.05, ..t };
                s.call(pup, at, 0.5, [500.0, 600.0, 760.0], [M, A, A], 0.45);
            }
            (Voice::Seal, Mood::Grumpy) => {
                s.puff(at, 0.1, 0.22, (900.0, 600.0));
                s.call(Throat { rough: (40.0, 0.6), ..t }, at + 0.08, 0.34, [420.0, 390.0, 290.0], [O, A, O], 0.46);
            }
            (Voice::Seal, Mood::Sleepy) => {
                let pup = Throat { rough: (0.0, 0.0), hoarse: 0.0, breath: 0.16, attack: 0.09, round: 1.6, ..t };
                s.call(pup, at, 0.64, [460.0, 480.0, 330.0], [M, A, M], 0.34);
                s.puff(at + 0.62, 0.16, 0.14, (700.0, 500.0));
            }
            (Voice::Seal, Mood::Short) => {
                let up = 0.97 + (pick % 3) as f32 * 0.05;
                s.call(t, at, 0.15, [420.0 * up, 550.0 * up, 400.0 * up], [O, A, O], 0.48);
            }
        }
    }
}

fn bark(s: &mut Synth, t: Throat, at: f32, len: f32, top: f32) {
    s.puff(at, 0.05, 0.16, (1400.0, 900.0));
    s.call(t, at, len, [top * 0.86, top, top * 0.52], [O, A, U], 0.5);
}

/// Embers popping.
fn crackle(s: &mut Synth, at: f32, len: f32, amp: f32) {
    let mut t = 0.0;
    while t < len {
        let hz = s.rng.range(900.0, 1700.0);
        s.puff(at + t, 0.03, amp, (hz, hz * 0.8));
        t += s.rng.range(0.025, 0.06);
    }
}

fn ribbit(s: &mut Synth, at: f32, up: f32) {
    s.pulses(at, 0.13, (84.0, 88.0), (620.0 * up, 740.0 * up), 0.0065, 0.5);
    s.pulses(at + 0.187, 0.075, (90.0, 94.0), (840.0 * up, 1040.0 * up), 0.0065, 0.5);
}

fn snuffle(s: &mut Synth, at: f32, times: usize, amp: f32) {
    for i in 0..times {
        let hz = s.rng.range(760.0, 1150.0);
        s.puff(at + i as f32 * 0.1, 0.07, amp, (hz, hz * 1.2));
    }
}

fn bubble(s: &mut Synth, at: f32, f: f32, amp: f32) {
    let f = f * (1.0 + s.rng.range(-0.05, 0.05));
    s.slide(at, 0.1, f, f * 1.9, amp, (0.0, 0.0));
}

/// A knuckle on a shell.
fn tock(s: &mut Synth, at: f32, amp: f32) {
    s.pat(at, 0.09, 520.0, 400.0, amp);
}

/// Starts with a rattle in the throat, jumps up, and drops off a cliff.
fn squawk(s: &mut Synth, t: Throat, at: f32, len: f32, up: f32) {
    s.pulses(at, 0.05, (46.0, 60.0), (800.0 * up, 1000.0 * up), 0.006, 0.3);
    s.call(t, at + 0.02, len, [560.0 * up, 760.0 * up, 430.0 * up], [E, A, O], 0.5);
}

fn crunch(s: &mut Synth, at: f32, bites: usize, amp: f32) {
    for i in 0..bites {
        for j in 0..3 {
            let hz = s.rng.range(1000.0, 1900.0);
            s.puff(at + i as f32 * 0.14 + j as f32 * 0.022, 0.035, amp, (hz, hz * 0.7));
        }
    }
}

fn buzz(s: &mut Synth, t: Throat, at: f32, len: f32, f: [f32; 3]) {
    s.call(t, at, len, f, [Mouth(420.0, 1300.0, 2300.0, 0.9); 3], 0.42);
}

fn quack(s: &mut Synth, t: Throat, at: f32, len: f32, up: f32, amp: f32) {
    s.call(t, at, len, [350.0 * up, 330.0 * up, 240.0 * up], [AE, AE, O], amp);
}

/// A sucker letting go of the glass.
fn pop(s: &mut Synth, at: f32, f: f32, amp: f32) {
    s.slide(at, 0.055, f, f * 2.1, amp, (0.0, 0.0));
}

/// Dot, the chick.
fn peep(s: &mut Synth, at: f32) {
    s.whistle(at, 0.07, [1150.0, 1420.0, 1250.0], 0.2);
}

fn kon(s: &mut Synth, t: Throat, at: f32, f: f32) {
    s.puff(at, 0.03, 0.2, (1500.0, 1000.0));
    s.call(t, at + 0.015, 0.18, [f, f * 0.98, f * 0.84], [O, O, M], 0.5);
}

/// A flat hand on a round belly.
fn pon(s: &mut Synth, at: f32, f: f32, amp: f32) {
    s.pat(at, 0.17, f * 1.25, f * 0.92, amp);
    s.puff(at, 0.05, 0.08, (900.0, 500.0));
}

/// Four wings, softly.
fn flutter(s: &mut Synth, at: f32, len: f32, amp: f32) {
    let mut t = 0.0;
    while t < len {
        s.puff(at + t, 0.05, amp, (900.0, 600.0));
        t += s.rng.range(0.055, 0.07);
    }
}

/// A tongue going out and coming back.
fn thwip(s: &mut Synth, at: f32, up: f32) {
    s.slide(at, 0.06, 330.0 * up, 860.0 * up, 0.34, (0.0, 0.0));
    s.puff(at, 0.05, 0.12, (1500.0, 900.0));
    s.pat(at + 0.075, 0.07, 420.0 * up, 300.0 * up, 0.5);
}

fn hiss(s: &mut Synth, at: f32, len: f32, amp: f32) {
    s.puff(at, len, amp, (1500.0, 1300.0));
}

/// The tone that says the other one can talk now.
fn beep(s: &mut Synth, at: f32, f: f32) {
    let t = Throat {
        round: 2.4,
        hollow: 0.6,
        vib: (0.0, 0.0),
        shake: 0.0,
        breath: 0.0,
        rough: (0.0, 0.0),
        hoarse: 0.0,
        attack: 0.008,
        ..s.throat
    };
    s.call(t, at, 0.09, [f, f, f], [O, O, O], 0.3);
}

/// Stone on stone, with the cave it's in.
fn knock(s: &mut Synth, at: f32, f: f32, amp: f32) {
    s.pat(at, 0.11, f * 1.2, f, amp);
    s.pat(at + 0.012, 0.06, f * 2.3, f * 2.0, amp * 0.25);
}
