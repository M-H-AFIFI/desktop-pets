//! How a pet behaves. Nothing in here knows about Windows: the app feeds in
//! where the floor is, where the cursor is and what the coding tools are up to,
//! and reads back which frame to draw and where. That keeps the fun part
//! testable on any machine.
//!
//! Coordinates are screen pixels. `x` is the middle of the pet and `y` is how
//! far its feet are above the floor (the top of the taskbar), so up is positive.

use crate::activity::ToolState;
use crate::around::News;
use crate::music::Beat;
use crate::rng::Rng;
use crate::scene::Scene;
use crate::season::Season;
use crate::sound::Sound;
use crate::sprite::Traits;
use crate::stats::{Joined, Tally};

mod apps;
mod climb;
mod crafts;
mod dance;
mod errands;
mod face;
mod flit;
pub mod hands;
mod hobbies;
mod moods;
pub mod own;
mod play;
mod quirks;

pub use flit::{free_spot, Crowd};

pub use moods::{feelings, Mood};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Idle,
    Walk,
    Sleep,
    Fidget,
    Happy,
    Drag,
    Fall,
    Work,
    Waiting,
    /// Music or a video is playing and the pet is dancing along.
    Dance,
    /// Showing off after a double-click.
    Trick,
    /// Tickled by a flurry of clicks.
    Giggle,
    /// Seeing stars after a big toss.
    Dizzy,
    /// Ducked down into the taskbar to pop up somewhere else.
    Peek,
    /// A burst of running back and forth.
    Zoomies,
    /// A big stretch and a yawn after a nap.
    Stretch,
    Sneeze,
    /// Glancing around.
    Look,
    /// Following a butterfly.
    Butterfly,
    /// Bouncing a ball off its head.
    Juggle,
    /// A game of tag with another pet.
    Chase,
    /// Watching a video with you, with a bucket of popcorn.
    Watch,
    /// Chatting along while a chat app is open.
    Chat,
    /// Playing along with a game, pad in paw.
    Game,
    /// Typing away with a warm drink while you write code.
    Code,
    /// Blowing soap bubbles and popping them.
    Bubbles,
    /// Catching snowflakes on its tongue.
    Snow,
    /// Looking up at the stars and making a wish.
    Stars,
    /// Round pets roll along instead of walking now and then.
    Roll,
    /// A happy spin on the spot.
    Twirl,
    /// Swaying and humming a little tune.
    Hum,
    /// Nose in a book.
    Read,
    /// A droopy sigh when it's been left alone a while.
    Sigh,
    /// Cross after a rough toss: stomps and turns its back.
    Huff,
    /// Ate too fast.
    Hiccup,
    /// Sits back and howls at the moon. Only pets that howl.
    Howl,
    /// Kicks a ball along the taskbar and runs after it.
    Kick,
    /// Folds a paper plane and throws it.
    Plane,
    /// Plants a seed, waters it and watches it bloom.
    Garden,
    /// Painting at an easel while you draw.
    Paint,
    /// Scribbling in a notepad while you write.
    Write,
    /// Keeping quiet while you're in a call.
    Hush,
    /// Sending letters off while you do your email.
    Mail,
    /// Sliding beads on an abacus while you're in a spreadsheet.
    Count,
    /// Going through flash cards while you learn something.
    Study,
    /// Posing for its own camera while you look at photos.
    Pose,
    /// Window shopping with a little bag while you shop.
    Shop,
    /// Skipping rope.
    Rope,
    /// Stacking up blocks until the tower falls over.
    Blocks,
    /// A cup of tea and a biscuit.
    Tea,
    /// Sits on the edge of the taskbar with its feet hanging over, kicking
    /// them now and then.
    Sit,
    /// Sits on the taskbar edge with a rod and waits for a bite.
    Fish,
    /// Jumps up onto the window you're using and sits on its top edge.
    Climb,
    /// Keeping the beat on a little drum while you make music.
    Drum,
    /// Calling "action" with a clapperboard while you edit a video.
    Direct,
    /// Ticking things off a checklist while your calendar or to-do list is open.
    Plan,
    /// Poring over a map and pinning places while you plan a trip.
    Trip,
    /// Stirring a pot of soup while you look at recipes.
    Cook,
    /// Reading its own paper while you read the news.
    News,
    /// Flying a kite on the breeze.
    Kite,
    /// A yo-yo, down and up, with a trick now and then.
    Yoyo,
    /// Blowing bubble gum until it pops.
    Gum,
    /// Winds up, curls into a ball and shoots across the taskbar. Only pets
    /// that dash.
    Dash,
    /// Soaking in a warm bath. Only pets that like one.
    Bath,
    /// A big roar that comes out small. Only pets that roar.
    Roar,
    /// Turning a little 3D cube round and round while you model something.
    Build,
    /// Headphones on, nodding along to your podcast or audiobook.
    Listen,
    /// Checking the sky under an umbrella while you look at the forecast.
    Weather,
    /// Waving a flag for your team while you follow the scores.
    Sports,
    /// Scrolling its own little phone while you scroll through a feed.
    Scroll,
    /// Sorting papers into a folder while you sort your files.
    Tidy,
    /// Tapping about with a spanner while you look after the computer.
    Tinker,
    /// The move that's its own. See `own.rs`.
    Own,
    /// Something it can't resist just happened.
    Love,
    /// Fluttering off to sit on something. Butterflies only.
    Flit,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum FxKind {
    Heart,
    Z,
    Alert,
    Bubble,
    Sparkle,
    Cup,
    Snack(hands::Snack),
    Note,
    Star,
    Puff,
    Butterfly,
    Ball,
    Dizzy,
    Question,
    Bell,
    Popcorn,
    Kernel,
    Pad,
    Soap,
    Flake,
    Shoot,
    Book,
    Cloud,
    Steam,
    Moon,
    Plane,
    Can,
    Drop,
    Sprout,
    Bud,
    Flower,
    Easel,
    Splat,
    Notepad,
    Mute,
    Letter,
    /// A letter on its way somewhere.
    Sent,
    Abacus,
    Card,
    Bulb,
    Camera,
    Flash,
    Bag,
    Coin,
    Block,
    BlockB,
    Rope,
    /// A fishing rod with its line over the taskbar edge.
    Rod,
    /// The same rod while something's nibbling.
    RodBite,
    Fish,
    Drum,
    /// The clapperboard open, ready for the next take.
    Clapper,
    /// The same clapperboard snapped shut.
    ClapperShut,
    /// A checklist on a clipboard.
    List,
    /// A tick flying off the checklist.
    Tick,
    Map,
    /// A pin dropping onto the map.
    Pin,
    Pot,
    /// A newspaper.
    Paper,
    Kite,
    Yoyo,
    /// A bubble of gum that grows frame by frame.
    Gum,
    /// A little 3D cube that turns while a pet works on it.
    Cube,
    /// The same cube, finished and painted.
    CubeDone,
    Headphones,
    Umbrella,
    Flag,
    /// Speed lines left behind by a dash.
    Trail,
    /// Signs it holds up when something happens on the PC.
    Charge,
    Battery,
    Stick,
    Parcel,
    Bin,
    Wifi,
    NoWifi,
    Loud,
    /// Little things that drift off a pet doing its own move.
    Petal,
    Leaf,
    Spark,
    Zap,
    Phone,
    Folder,
    /// A sheet of paper on its way into the folder.
    Sheet,
    Spanner,
    /// Anime wants noodles, not popcorn.
    Noodles,
}

impl FxKind {
    /// Animation name in `fx.pet`.
    pub fn anim(self) -> &'static str {
        match self {
            FxKind::Heart => "heart",
            FxKind::Z => "z",
            FxKind::Alert => "alert",
            FxKind::Bubble => "bubble",
            FxKind::Sparkle => "sparkle",
            FxKind::Cup => "cup",
            FxKind::Snack(s) => s.anim(),
            FxKind::Note => "note",
            FxKind::Star => "star",
            FxKind::Puff => "puff",
            FxKind::Butterfly => "butterfly",
            FxKind::Ball => "ball",
            FxKind::Dizzy => "dizzy",
            FxKind::Question => "question",
            FxKind::Bell => "bell",
            FxKind::Popcorn => "popcorn",
            FxKind::Kernel => "kernel",
            FxKind::Pad => "pad",
            FxKind::Soap => "soap",
            FxKind::Flake => "flake",
            FxKind::Shoot => "shoot",
            FxKind::Book => "book",
            FxKind::Cloud => "cloud",
            FxKind::Steam => "steam",
            FxKind::Moon => "moon",
            FxKind::Plane => "plane",
            FxKind::Can => "can",
            FxKind::Drop => "drop",
            FxKind::Sprout => "sprout",
            FxKind::Bud => "bud",
            FxKind::Flower => "flower",
            FxKind::Easel => "easel",
            FxKind::Splat => "splat",
            FxKind::Notepad => "notepad",
            FxKind::Mute => "mute",
            FxKind::Letter | FxKind::Sent => "letter",
            FxKind::Abacus => "abacus",
            FxKind::Card => "card",
            FxKind::Bulb => "bulb",
            FxKind::Camera => "camera",
            FxKind::Flash => "flash",
            FxKind::Bag => "bag",
            FxKind::Coin => "coin",
            FxKind::Block => "block",
            FxKind::BlockB => "block_b",
            FxKind::Rope => "rope",
            FxKind::Rod => "rod",
            FxKind::RodBite => "rod_bite",
            FxKind::Fish => "fish",
            FxKind::Drum => "drum",
            FxKind::Clapper => "clapper",
            FxKind::ClapperShut => "clapper_shut",
            FxKind::List => "list",
            FxKind::Tick => "tick",
            FxKind::Map => "map",
            FxKind::Pin => "pin",
            FxKind::Pot => "pot",
            FxKind::Paper => "paper",
            FxKind::Kite => "kite",
            FxKind::Yoyo => "yoyo",
            FxKind::Gum => "gum",
            FxKind::Cube => "cube",
            FxKind::CubeDone => "cube_done",
            FxKind::Headphones => "headphones",
            FxKind::Umbrella => "umbrella",
            FxKind::Flag => "flag",
            FxKind::Trail => "trail",
            FxKind::Charge => "charge",
            FxKind::Battery => "battery",
            FxKind::Stick => "stick",
            FxKind::Parcel => "parcel",
            FxKind::Bin => "bin",
            FxKind::Wifi => "wifi",
            FxKind::NoWifi => "nowifi",
            FxKind::Loud => "loud",
            FxKind::Petal => "petal",
            FxKind::Leaf => "leaf",
            FxKind::Spark => "spark",
            FxKind::Zap => "zap",
            FxKind::Phone => "phone",
            FxKind::Folder => "folder",
            FxKind::Sheet => "sheet",
            FxKind::Spanner => "spanner",
            FxKind::Noodles => "noodles",
        }
    }

    /// The small ones a pet file can ask for by name.
    pub fn from_key(key: &str) -> Option<FxKind> {
        const SMALL: [FxKind; 22] = [
            FxKind::Heart,
            FxKind::Alert,
            FxKind::Sparkle,
            FxKind::Note,
            FxKind::Star,
            FxKind::Puff,
            FxKind::Question,
            FxKind::Soap,
            FxKind::Flake,
            FxKind::Cloud,
            FxKind::Steam,
            FxKind::Drop,
            FxKind::Splat,
            FxKind::Bulb,
            FxKind::Coin,
            FxKind::Kernel,
            FxKind::Tick,
            FxKind::Flash,
            FxKind::Petal,
            FxKind::Leaf,
            FxKind::Spark,
            FxKind::Zap,
        ];
        SMALL.into_iter().find(|f| f.anim() == key)
    }

    /// Bubbles, snowflakes and shooting stars stay put on the screen while
    /// the pet moves under them.
    fn fixed(self) -> bool {
        matches!(self, FxKind::Soap | FxKind::Flake | FxKind::Shoot | FxKind::Moon)
    }

    /// Toys follow the pet around while it plays with them.
    fn toy(self) -> bool {
        matches!(
            self,
            FxKind::Ball
                | FxKind::Butterfly
                | FxKind::Popcorn
                | FxKind::Pad
                | FxKind::Book
                | FxKind::Plane
                | FxKind::Can
                | FxKind::Sprout
                | FxKind::Bud
                | FxKind::Flower
                | FxKind::Easel
                | FxKind::Notepad
                | FxKind::Mute
                | FxKind::Letter
                | FxKind::Abacus
                | FxKind::Card
                | FxKind::Camera
                | FxKind::Bag
                | FxKind::Block
                | FxKind::BlockB
                | FxKind::Rope
                | FxKind::Rod
                | FxKind::RodBite
                | FxKind::Drum
                | FxKind::Clapper
                | FxKind::ClapperShut
                | FxKind::List
                | FxKind::Map
                | FxKind::Pot
                | FxKind::Paper
                | FxKind::Kite
                | FxKind::Yoyo
                | FxKind::Gum
                | FxKind::Cube
                | FxKind::CubeDone
                | FxKind::Headphones
                | FxKind::Umbrella
                | FxKind::Flag
                | FxKind::Phone
                | FxKind::Folder
                | FxKind::Spanner
                | FxKind::Noodles
        )
    }
}

/// A little effect floating near the pet. Position is relative to the top
/// middle of the pet, in screen pixels, with up positive.
#[derive(Clone, Debug)]
pub struct Fx {
    pub kind: FxKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
    pub life: f32,
}

impl Fx {
    /// Fades in quickly and out over the last third of its life.
    pub fn alpha(&self) -> f32 {
        let a = (self.age / 0.12).min(1.0);
        let left = self.life - self.age;
        a * (left / (self.life / 3.0)).clamp(0.0, 1.0)
    }

    /// The plane points the way it flies and the watering can faces the
    /// plant. Everything else is drawn as it is in the sheet.
    pub fn flip(&self) -> bool {
        match self.kind {
            FxKind::Plane => self.x < 0.0,
            FxKind::Can => self.x < 0.0,
            // the lens looks right in the sheet, so turn it to face the pet
            FxKind::Camera => self.x > 0.0,
            // the rod points away from whoever's holding it
            FxKind::Rod | FxKind::RodBite => self.x < 0.0,
            FxKind::Fish => self.vx > 0.0,
            // the line runs back down to the paw that holds it
            FxKind::Kite => self.x < 0.0,
            // the umbrella's handle and the flag's pole are on the pet's side
            FxKind::Umbrella | FxKind::Flag | FxKind::Spanner => self.x < 0.0,
            // speed lines trail off behind
            FxKind::Trail => self.vx > 0.0,
            _ => false,
        }
    }
}

/// Everything a pet needs to know about the outside world for one step.
#[derive(Clone, Copy)]
pub struct World {
    pub dt: f32,
    /// Sprite pixels to screen pixels.
    pub scale: f32,
    /// Walkable span of the floor the pet is on.
    pub left: f32,
    pub right: f32,
    /// Cursor position in the same coordinates as the pet.
    pub cursor: (f32, f32),
    /// How far the cursor moved since the last step, in screen pixels.
    pub cursor_moved: f32,
    /// The cursor is over one of the pet's visible pixels.
    pub hovered: bool,
    /// Late at night pets get sleepy.
    pub night: bool,
    /// The coding tool assigned to this pet, if any.
    pub tool: ToolState,
    /// What's playing, and when its next beat falls. Silent when dancing is
    /// turned off.
    pub music: Beat,
    /// Which place this pet has in the row, counted from the left, and how
    /// many are in it.
    pub row: (usize, usize),
    /// Pets may stroll around on their own.
    pub wander: bool,
    /// Pets pounce when the cursor is wiggled near them.
    pub playful: bool,
    /// Pets start little games on their own: a ball, butterflies, zoomies.
    pub play_alone: bool,
    /// Pets duck into the taskbar now and then and peek back out.
    pub peek: bool,
    /// Pets notice clicks on the taskbar near them.
    pub taskbar: bool,
    /// Where the left button went down this step, if it did and not on a pet.
    /// Below zero is on the taskbar.
    pub click: Option<(f32, f32)>,
    /// What kind of app you're using right now. Stays `None` when joining in
    /// with apps is turned off.
    pub scene: Scene,
    /// The time of year, which decides what there is to play with outside.
    pub season: Season,
    /// The top edge of the window you're using, if there's one to sit on.
    pub ledge: Option<Ledge>,
    /// The nearest pet that would put up with a butterfly: where it is, and
    /// how high the top of its head.
    pub friend: Option<(f32, f32)>,
    /// Somebody else is standing right here: where, and how far apart the two
    /// of them should be.
    pub crush: Option<(f32, f32)>,
    /// Somebody heavy landed on this floor, here.
    pub thud: Option<f32>,
    /// Something happened on the PC, and whether this is the one to say so.
    pub news: Option<(News, bool)>,
}

#[cfg(test)]
impl World {
    /// An ordinary afternoon with nothing going on, for the tests.
    pub fn quiet() -> World {
        World {
            dt: 1.0 / 30.0,
            scale: 3.0,
            left: 0.0,
            right: 1920.0,
            cursor: (5000.0, 5000.0),
            cursor_moved: 0.0,
            hovered: false,
            night: false,
            tool: ToolState::Idle,
            music: Beat::default(),
            row: (0, 1),
            wander: true,
            playful: true,
            play_alone: true,
            peek: true,
            taskbar: true,
            click: None,
            scene: Scene::None,
            season: Season::Spring,
            ledge: None,
            friend: None,
            crush: None,
            thud: None,
            news: None,
        }
    }
}

/// The top edge of a window, in screen pixels, measured up from the pet's floor.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ledge {
    pub left: f32,
    pub right: f32,
    pub height: f32,
}

impl Ledge {
    /// The top edge of a window at screen `left..right`, `top`, as seen from
    /// a floor. Trimmed a little at the corners, which are often rounded,
    /// and only the part that's over this floor counts.
    pub fn of_window(left: f32, top: f32, right: f32, floor: (f32, f32, f32), scale: f32) -> Option<Ledge> {
        let (floor_left, floor_right, floor_y) = floor;
        let inset = 8.0 * scale;
        let (l, r) = ((left + inset).max(floor_left), (right - inset).min(floor_right));
        let height = floor_y - top;
        (r - l > 0.0 && height > 0.0).then_some(Ledge { left: l, right: r, height })
    }
}

/// Something to do once a walk gets where it was going.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Arrive {
    Nothing,
    /// Came over because you called.
    Come,
    /// Ring the hour by the clock.
    Chime,
}

/// What to draw this step.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub anim: &'static str,
    /// Seconds into the animation; the renderer turns this into a frame.
    pub t: f32,
    /// Which frame to show instead, counted on and on, when something other
    /// than the clock decides.
    pub frame: Option<usize>,
    /// Sprites are drawn looking left, so this is set when walking right.
    pub flip: bool,
    pub sx: f32,
    pub sy: f32,
    /// Lean in radians, clockwise, around a point `pivot` of the way up
    /// (0 the feet, 0.5 the middle, 1 the top).
    pub tilt: f32,
    pub pivot: f32,
    pub alpha: f32,
    pub x: f32,
    pub y: f32,
    /// Screen pixels hanging down over the taskbar edge while sitting.
    pub perch: f32,
    /// How far the dangling feet have swung sideways, in screen pixels.
    pub kick: f32,
    /// It's dark out, so lanterns are lit.
    pub night: bool,
}

pub struct Pet {
    pub id: String,
    traits: Traits,
    /// Sprite size in sprite pixels.
    size: (f32, f32),
    fidget_secs: f32,

    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    facing_right: bool,

    pub state: State,
    state_t: f32,
    state_len: f32,
    target_x: f32,
    anim_t: f32,
    face: face::Face,
    /// Seconds more it keeps looking at the cursor.
    watching: f32,
    hop_phase: f32,
    squash_t: f32,
    squash_amp: f32,
    alpha: f32,
    t: f32,
    scale: f32,

    /// 0 to 100. Petting and treats raise it, time lowers it.
    pub happiness: f32,
    rub: f32,
    heart_cooldown: f32,
    z_cooldown: f32,
    greet_cooldown: f32,
    /// How long before it makes room for somebody again.
    room_cooldown: f32,
    break_t: f32,
    treat_t: f32,
    last_tool: ToolState,
    grab: (f32, f32),
    drag_vx: f32,
    drag_vy: f32,

    /// Seconds of sound heard in a row, and of quiet since it stopped.
    music_t: f32,
    quiet_t: f32,
    /// The dancing's own count, in beats, and how long one lasts.
    count: f32,
    beat_len: f32,
    /// The beat is clear enough to jump to.
    steady: bool,
    /// The count reached a new beat this step.
    on_beat: bool,
    row: (usize, usize),
    /// Beats danced since this dance began.
    beats: u32,
    dance_home: f32,
    wiggle: f32,
    pounce_cooldown: f32,

    /// How far the pet has ducked below the taskbar edge, screen pixels.
    sink: f32,
    /// 0..1, how far up a flying pet is. It settles down to sleep or be carried.
    lift: f32,
    /// Which part of a multi-step action it's on.
    step: u8,
    /// When the current step started, seconds into the state.
    step_t: f32,
    trick: u8,
    spin_t: f32,
    /// When the last few clicks came, oldest first.
    clicks: [f32; 4],
    /// Bounces left after a big toss.
    bounces: u8,
    ball: (f32, f32),
    ball_v: (f32, f32),
    /// How far the pet ran this frame while chasing a toy.
    moved: f32,
    hits: u32,
    hits_wanted: u32,
    /// Which way it's running while it plays.
    play_dir: f32,
    puff_t: f32,
    /// Where the other pet in a game of tag is, and who's it.
    buddy_x: f32,
    chasing: bool,
    pending: Arrive,
    startle_cooldown: f32,
    /// You asked for play time from the tray.
    play_soon: bool,
    /// The kind of app it last saw you using.
    scene: Scene,
    /// Seconds until it joins in with that app.
    scene_wait: f32,
    /// Seconds before it joins in with an app again.
    scene_cool: f32,
    /// Seconds until the next little reaction while it joins in.
    react_t: f32,
    /// Snowflakes caught, bubbles popped.
    caught: u32,

    /// How it's feeling, worked out from the numbers below.
    pub mood: Mood,
    /// Seconds since anyone paid it any attention.
    alone_t: f32,
    /// 0 to 1: how cross it is about being thrown around. Fades on its own.
    grump: f32,
    /// Seconds since it last slept.
    awake_t: f32,
    /// How far it leans right now, eased toward what the state wants.
    tilt: f32,
    /// Where the lean pivots this step.
    pivot: f32,
    /// How far round it has rolled, radians.
    roll_angle: f32,
    /// Hiccups still to come after a hasty treat.
    hiccups: u8,
    /// Already snored this nap.
    snored: bool,
    /// Beats danced, pats and treats since the app last collected them.
    pub tally: Tally,
    /// Counts down after you've done something to it.
    with_you: f32,
    /// So pets standing side by side don't all breathe in step.
    breath: f32,
    /// Seconds into a nap when it next makes a sleepy sound.
    sleep_sound_at: f32,
    /// It's late at night, as of the last step.
    night: bool,

    pub fx: Vec<Fx>,
    /// Sounds to play this frame; the app empties it.
    pub sounds: Vec<Sound>,
    /// How high it was let go from, to pick the landing sound.
    dropped_from: f32,
    /// Where along the window's edge it sat down, so it can ride along.
    ledge_dx: f32,
    climb_cooldown: f32,
    /// What a butterfly is sitting on.
    perch: flit::Perch,
    /// Seconds since the cursor last moved.
    cursor_still: f32,
    /// Heard something about the PC: what, whether it's the one thing it
    /// can't resist, and how long until it sinks in.
    heard: Option<(News, bool, f32)>,
    /// It already showed how much it loves the app you're using.
    loved: bool,
    /// How long you've been holding the button down on it.
    held: f32,
    /// How much it's being shaken, which way it last went, and whether it's
    /// had enough.
    shake: f32,
    shake_dir: f32,
    woozy: bool,
    /// How far it has turned over since you threw it, and how fast it's going.
    tumble: f32,
    spin: f32,
    /// How high it has to jump to boop the cursor, while it's trying.
    reaching: Option<f32>,
    reach_cooldown: f32,
    /// Just landed hard enough for the others to feel it.
    pub thud: bool,
    rng: Rng,
}

/// Sprite pixels per second squared.
const GRAVITY: f32 = 350.0;
/// How much of that is left for a pet that falls as if it were on the moon.
const MOON: f32 = 0.17;
/// Upward speed of a little hop, sprite pixels per second.
const HOP: f32 = 44.0;
/// Speaker level that counts as something playing.
const MUSIC_ON: f32 = 0.04;
/// Seconds of sound before pets start dancing, and of quiet before they stop.
const DANCE_AFTER: f32 = 1.2;
const DANCE_UNTIL: f32 = 2.5;
/// Dropped from higher than this (sprite pixels), a pet whistles on the way down.
const FALL_WHISTLE: f32 = 12.0;

/// One step of a throw under gravity `g`. Exact for any step length, so a
/// toss goes as high at 30 frames a second as it does at 144.
fn ballistic(y: f32, vy: f32, g: f32, dt: f32) -> (f32, f32) {
    (y + vy * dt - 0.5 * g * dt * dt, vy - g * dt)
}

/// How far into a step of `dt` a body at height `y` going `vy` reaches the
/// floor, if it does.
fn touchdown(y: f32, vy: f32, g: f32, dt: f32) -> Option<f32> {
    if y <= 0.0 {
        return (vy < 0.0).then_some(0.0);
    }
    let t = (vy + (vy * vy + 2.0 * g * y).sqrt()) / g;
    (t <= dt).then_some(t)
}

impl Pet {
    pub fn new(id: &str, traits: Traits, size: (usize, usize), fidget_secs: f32, x: f32, seed: u64) -> Pet {
        let mut rng = Rng::new(seed);
        let face = face::Face::new(&mut rng);
        let breath = rng.range(0.0, std::f32::consts::TAU);
        Pet {
            id: id.to_string(),
            traits,
            size: (size.0 as f32, size.1 as f32),
            fidget_secs,
            x,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            facing_right: rng.chance(0.5),
            state: State::Idle,
            state_t: 0.0,
            state_len: 2.0,
            target_x: x,
            anim_t: 0.0,
            face,
            watching: 0.0,
            hop_phase: 0.0,
            squash_t: 10.0,
            squash_amp: 0.0,
            alpha: 1.0,
            t: 0.0,
            scale: 1.0,
            happiness: 70.0,
            rub: 0.0,
            heart_cooldown: 0.0,
            z_cooldown: 0.0,
            greet_cooldown: rng.range(10.0, 40.0),
            room_cooldown: 1.0,
            break_t: 0.0,
            treat_t: 0.0,
            last_tool: ToolState::Idle,
            grab: (0.0, 0.0),
            drag_vx: 0.0,
            drag_vy: 0.0,
            music_t: 0.0,
            quiet_t: 10.0,
            count: 0.0,
            beat_len: 0.6,
            steady: false,
            on_beat: false,
            row: (0, 1),
            beats: 0,
            dance_home: x,
            wiggle: 0.0,
            pounce_cooldown: 0.0,
            sink: 0.0,
            lift: 1.0,
            step: 0,
            step_t: 0.0,
            trick: 0,
            spin_t: 0.0,
            clicks: [-10.0; 4],
            bounces: 0,
            ball: (0.0, 0.0),
            ball_v: (0.0, 0.0),
            moved: 0.0,
            hits: 0,
            hits_wanted: 0,
            play_dir: 1.0,
            puff_t: 0.0,
            buddy_x: x,
            chasing: false,
            pending: Arrive::Nothing,
            startle_cooldown: 0.0,
            play_soon: false,
            scene: Scene::None,
            scene_wait: 0.0,
            scene_cool: 0.0,
            react_t: 0.0,
            caught: 0,
            mood: Mood::Content,
            alone_t: 0.0,
            grump: 0.0,
            awake_t: 0.0,
            tilt: 0.0,
            pivot: 0.0,
            roll_angle: 0.0,
            hiccups: 0,
            tally: Tally::default(),
            with_you: 0.0,
            snored: false,
            breath,
            sleep_sound_at: 6.0,
            night: false,
            fx: Vec::new(),
            sounds: Vec::new(),
            dropped_from: 0.0,
            ledge_dx: 0.0,
            climb_cooldown: rng.range(20.0, 60.0),
            perch: flit::Perch::Ground,
            cursor_still: 0.0,
            heard: None,
            loved: false,
            held: 0.0,
            shake: 0.0,
            shake_dir: 0.0,
            woozy: false,
            tumble: 0.0,
            spin: 0.0,
            reaching: None,
            reach_cooldown: 0.0,
            thud: false,
            rng,
        }
    }

    /// The sprite got bigger or smaller, as when a hat goes on.
    pub fn set_size(&mut self, size: (usize, usize)) {
        self.size = (size.0 as f32, size.1 as f32);
    }

    pub fn width(&self, scale: f32) -> f32 {
        self.size.0 * scale
    }

    pub fn height(&self, scale: f32) -> f32 {
        self.size.1 * scale
    }

    fn set(&mut self, state: State, len: f32) {
        if state != self.state {
            self.let_go_of_toys();
        }
        if state != State::Peek {
            self.sink = 0.0;
        }
        if state != State::Walk {
            self.pending = Arrive::Nothing;
        }
        if state != State::Roll {
            self.roll_angle = 0.0;
        }
        if state == State::Sleep {
            self.snored = false;
            self.sleep_sound_at = self.rng.range(5.0, 9.0);
        }
        self.step = 0;
        self.step_t = 0.0;
        self.state = state;
        self.state_t = 0.0;
        self.state_len = len;
        self.anim_t = 0.0;
    }

    fn squash(&mut self, amount: f32) {
        self.squash_t = 0.0;
        self.squash_amp = amount;
    }

    fn spawn(&mut self, kind: FxKind, x: f32, y: f32, vx: f32, vy: f32, life: f32) {
        // keep the list short; old effects simply make way, but not a toy
        // that's still being played with
        if self.fx.len() >= 12 {
            let old = self.fx.iter().position(|f| !f.kind.toy()).unwrap_or(0);
            self.fx.remove(old);
        }
        self.fx.push(Fx { kind, x, y, vx, vy, age: 0.0, life });
    }

    fn heart(&mut self, scale: f32) {
        let x = self.rng.range(-5.0, 5.0) * scale;
        let vx = self.rng.range(-6.0, 6.0) * scale;
        self.spawn(FxKind::Heart, x, 1.0 * scale, vx, 16.0 * scale, 1.3);
    }

    fn busy(&self) -> bool {
        matches!(self.state, State::Drag | State::Fall)
    }

    /// Just hanging around, so it's fine to start something new.
    fn free(&self) -> bool {
        matches!(
            self.state,
            State::Idle
                | State::Walk
                | State::Fidget
                | State::Look
                | State::Stretch
                | State::Sneeze
                | State::Hum
                | State::Read
                | State::Sigh
                | State::Roll
                | State::Sit
        )
    }

    /// In the middle of a game or a little show.
    fn playing(&self) -> bool {
        matches!(
            self.state,
            State::Trick
                | State::Giggle
                | State::Zoomies
                | State::Butterfly
                | State::Juggle
                | State::Chase
                | State::Peek
                | State::Dizzy
                | State::Bubbles
                | State::Snow
                | State::Stars
                | State::Twirl
                | State::Huff
                | State::Hiccup
                | State::Howl
                | State::Kick
                | State::Plane
                | State::Garden
                | State::Rope
                | State::Blocks
                | State::Tea
                | State::Fish
                | State::Kite
                | State::Yoyo
                | State::Gum
                | State::Dash
                | State::Bath
                | State::Roar
                | State::Own
        )
    }

    /// How high this pet's voice is: lively pets squeak a little higher.
    pub fn voice(&self) -> f32 {
        0.85 + self.traits.energy.clamp(0.0, 1.0) * 0.35
    }

    /// The pet's own kind of voice.
    pub fn voice_kind(&self) -> crate::sound::Voice {
        self.traits.voice
    }

    fn say(&mut self, s: Sound) {
        // nobody wants a squeak going out over the call
        if self.scene == Scene::Meeting {
            return;
        }
        // a wolf has its own way of saying some things
        let s = match s {
            Sound::Hello if self.traits.howls => Sound::Yelp,
            Sound::Sigh if self.traits.howls => Sound::Whine,
            Sound::Huff if self.traits.howls => Sound::Growl,
            other => other,
        };
        if let Some(secs) = s.spoken() {
            self.face.say(secs);
        }
        if self.sounds.len() < 4 {
            self.sounds.push(s);
        }
    }

    // ---- things the app tells the pet -------------------------------------

    /// The pet was clicked (pressed and released without dragging).
    pub fn click(&mut self, scale: f32) {
        self.attention();
        self.with_you = 4.0;
        self.tally.pats += 1;
        // keep the last few click times to spot double-clicks and tickles
        self.clicks.rotate_left(1);
        self.clicks[3] = self.t;
        let tickle = self.t - self.clicks[0] < 1.6;
        let double = self.t - self.clicks[2] < 0.4;
        match self.state {
            State::Drag | State::Fall => {}
            State::Peek => self.pop_up(),
            State::Sleep => {
                self.spawn(FxKind::Alert, 0.0, 2.0 * scale, 0.0, 0.0, 1.2);
                self.say(Sound::Wake);
                self.squash(0.35);
                self.set(State::Idle, 2.5);
            }
            State::Watch | State::Hush => {
                // shh, the video's on, or you're in a call
                self.heart(scale);
                self.happiness = (self.happiness + 2.0).min(100.0);
            }
            State::Bubbles => self.pop_nearest_bubble(),
            State::Work
            | State::Waiting
            | State::Chat
            | State::Game
            | State::Code
            | State::Paint
            | State::Write
            | State::Mail
            | State::Count
            | State::Study
            | State::Pose
            | State::Shop
            | State::Drum
            | State::Direct
            | State::Plan
            | State::Trip
            | State::Cook
            | State::News
            | State::Scroll
            | State::Tidy
            | State::Tinker => {
                // don't interrupt the typing, just say hi
                self.heart(scale);
                self.say(Sound::Boop);
                self.happiness = (self.happiness + 2.0).min(100.0);
            }
            _ if tickle => self.giggle(scale),
            State::Giggle => {
                self.heart(scale);
                self.state_len = self.state_len.max(self.state_t + 0.6);
            }
            _ if double && self.state != State::Trick => self.do_trick(scale),
            State::Trick => self.heart(scale),
            _ => {
                self.heart(scale);
                self.say(Sound::Boop);
                self.happiness = (self.happiness + 3.0).min(100.0);
                self.squash(-0.25);
                self.set(State::Happy, 1.4);
            }
        }
    }

    /// Picks the pet up. `at` is where the cursor grabbed it.
    pub fn start_drag(&mut self, at: (f32, f32)) {
        self.attention();
        self.grab = (at.0 - self.x, at.1 - self.y);
        (self.drag_vx, self.drag_vy) = (0.0, 0.0);
        self.fx.retain(|f| f.kind != FxKind::Z && f.kind != FxKind::Dizzy);
        self.say(Sound::Pickup);
        (self.shake, self.woozy, self.held) = (0.0, false, 0.0);
        self.set(State::Drag, f32::INFINITY);
    }

    pub fn drag_to(&mut self, at: (f32, f32), dt: f32) {
        if self.state != State::Drag {
            return;
        }
        let nx = at.0 - self.grab.0;
        if dt > 0.0 {
            // smoothed so a toss feels like a toss and not a twitch
            self.drag_vx = self.drag_vx * 0.6 + (nx - self.x) / dt * 0.4;
            self.drag_vy = self.drag_vy * 0.6 + ((at.1 - self.grab.1).max(0.0) - self.y) / dt * 0.4;
        }
        self.facing_right = nx > self.x + 0.5 || (self.facing_right && nx >= self.x - 0.5);
        self.x = nx;
        self.y = (at.1 - self.grab.1).max(0.0);
        self.shaken_about(self.drag_vx, dt);
    }

    pub fn end_drag(&mut self) {
        if self.state != State::Drag {
            return;
        }
        self.vx = self.drag_vx.clamp(-900.0, 900.0) * 0.5;
        // a proper fling, not just a set-down
        if self.drag_vx.abs() > 700.0 {
            self.grump = (self.grump + 0.35).min(1.0);
        }
        // up as well, if that's how you threw it
        self.vy = if self.drag_vy > 250.0 { self.drag_vy.min(1500.0) * 0.5 } else { 0.0 };
        self.bounces = 2;
        self.dropped_from = self.y / self.scale.max(0.1);
        // a whistle on the way down, unless it was barely off the ground
        if self.dropped_from > FALL_WHISTLE {
            self.say(Sound::Fall);
        }
        self.set(State::Fall, f32::INFINITY);
        self.thrown();
    }

    /// Gives the pet a treat from the tray menu.
    pub fn treat(&mut self, scale: f32) {
        if self.busy() {
            return;
        }
        self.attention();
        self.with_you = 6.0;
        self.tally.treats += 1;
        self.grump = 0.0;
        self.treat_t = hands::TREAT;
        self.drop_snack(scale);
        if self.state == State::Sleep {
            self.set(State::Idle, 1.0);
        }
    }

    /// Break reminder: the pet holds up a coffee cup for a while.
    pub fn remind_break(&mut self, scale: f32) {
        self.break_t = 8.0;
        self.spawn(FxKind::Cup, 0.0, 3.0 * scale, 0.0, 0.0, 8.0);
        self.say(Sound::Chime);
        if matches!(self.state, State::Sleep | State::Dance) || self.free() || self.playing() {
            self.set(State::Idle, 8.0);
        }
    }

    /// You've been away from the computer for a while: curl up and nap.
    pub fn nap(&mut self) {
        if self.free() {
            self.y = 0.0;
            self.hop_phase = 0.0;
            self.set(State::Sleep, f32::INFINITY);
        }
    }

    /// You're back. Wake up and say hello.
    pub fn welcome_back(&mut self, cursor_x: f32, scale: f32) {
        match self.state {
            State::Sleep => {
                self.fx.retain(|f| f.kind != FxKind::Z);
                self.spawn(FxKind::Alert, 0.0, 2.0 * scale, 0.0, 0.0, 1.0);
            }
            State::Happy => {}
            _ if self.free() || self.playing() => {}
            _ => return,
        }
        self.attention();
        self.facing_right = cursor_x > self.x;
        self.y = 0.0;
        for _ in 0..3 {
            self.heart(scale);
        }
        self.say(Sound::Welcome);
        self.happiness = (self.happiness + 4.0).min(100.0);
        self.squash(-0.35);
        self.set(State::Happy, 2.4);
    }

    /// You've been typing away for a long stretch: a little cheer.
    pub fn cheer(&mut self, scale: f32) {
        if !(self.free() || matches!(self.state, State::Happy | State::Dance)) {
            return;
        }
        for i in 0..3 {
            let x = (i as f32 - 1.0) * 7.0 * scale;
            self.spawn(FxKind::Sparkle, x, (2.0 + i as f32 % 2.0 * 3.0) * scale, 0.0, 6.0 * scale, 1.6);
        }
        self.heart(scale);
        self.say(Sound::Cheer);
        if self.state != State::Dance {
            self.y = 0.0;
            self.vy = HOP * scale * 0.8;
            self.y = 0.01;
            self.squash(-0.3);
            self.set(State::Happy, 1.8);
        }
    }

    /// Two pets bumped into each other. `other_x` is where the other one is.
    pub fn can_greet(&self) -> bool {
        self.greet_cooldown <= 0.0 && matches!(self.state, State::Idle | State::Walk)
    }

    /// `five` turns the hello into a high five: both hop up and clap paws.
    pub fn greet(&mut self, other_x: f32, scale: f32, five: bool) {
        self.greet_cooldown = self.rng.range(90.0, 180.0);
        // a friend's company helps, though not as much as yours
        self.alone_t *= 0.5;
        self.facing_right = other_x > self.x;
        if five {
            self.high_five(other_x, scale);
            return;
        }
        self.heart(scale);
        self.say(Sound::Hello);
        self.squash(-0.2);
        self.set(State::Happy, 1.6);
    }

    /// Moving fast enough that it's worth drawing more frames: in the air,
    /// squashing after a landing, hopping along or in the middle of
    /// something bouncy.
    pub fn lively(&self) -> bool {
        let settled_up_top = self.state == State::Climb && self.step > 0;
        let airborne = self.y > 0.0 && self.vy != 0.0 && !settled_up_top && self.state != State::Flit;
        let hopping = self.state == State::Walk && (self.traits.hops >= 0.99 || self.y > 0.0);
        let bouncy = matches!(
            self.state,
            State::Drag
                | State::Fall
                | State::Dance
                | State::Trick
                | State::Giggle
                | State::Zoomies
                | State::Juggle
                | State::Chase
                | State::Kick
                | State::Rope
                | State::Twirl
                | State::Roll
                | State::Dash
                | State::Own
                | State::Love
        );
        let bouncy = bouncy || self.state == State::Flit && self.step == 0;
        self.held > 0.0 || airborne || hopping || bouncy || self.squash_t < 0.5 || self.state == State::Climb && !settled_up_top
    }

    /// Quiet enough that a few pictures a second will do.
    pub fn still(&self) -> bool {
        let settled = matches!(
            self.state,
            State::Idle
                | State::Sleep
                | State::Sit
                | State::Read
                | State::Watch
                | State::Hush
                | State::Work
                | State::Waiting
                | State::Code
                | State::Write
                | State::Study
        );
        settled && self.held <= 0.0 && self.fx.is_empty() && self.squash_t > 0.8 && self.with_you <= 0.0 && self.vy == 0.0
    }

    // ---- the main step ----------------------------------------------------

    pub fn tick(&mut self, w: &World) {
        let dt = w.dt.min(0.25);
        let s = w.scale;
        self.scale = s;
        self.t += dt;
        self.state_t += dt;
        self.anim_t += dt;
        self.squash_t += dt;
        self.heart_cooldown -= dt;
        self.z_cooldown -= dt;
        self.greet_cooldown -= dt;
        self.room_cooldown -= dt;
        self.break_t -= dt;
        self.treat_t -= dt;
        self.startle_cooldown -= dt;
        self.climb_cooldown -= dt;
        self.night = w.night;
        // a point of happiness every three minutes
        self.happiness = (self.happiness - dt / 180.0).max(0.0);
        self.update_mood(w, dt);
        if self.traits.flies {
            let grounded = matches!(self.state, State::Sleep | State::Drag | State::Fall) || self.sitting_on_something();
            let target = if grounded { 0.0 } else { 1.0 };
            self.lift += (target - self.lift) * (dt * 3.0).min(1.0);
        }
        self.cursor_still = if w.cursor_moved > 0.5 { 0.0 } else { self.cursor_still + dt };
        self.hear(w);
        self.tell(w, dt);
        self.feel(w);

        self.pounce_cooldown -= dt;
        self.follow_tool(w);
        self.petting(w);
        self.reach_up(w);
        self.listen(w, dt);
        self.join_in(w, dt);
        self.play(w);
        self.taskbar_click(w);
        if self.play_soon && self.can_play() && self.y <= 0.0 {
            self.play_soon = false;
            let pick = self.rng.f();
            self.start_game(w, pick);
        }
        let (x0, y0) = (self.x, self.y);
        self.physics(w, dt);

        match self.state {
            State::Idle => self.idle(w),
            State::Walk => self.walk(w, dt),
            State::Sleep => self.sleep(w),
            State::Fidget | State::Happy => {
                if self.state_t >= self.state_len {
                    let len = self.rng.range(1.0, 3.0);
                    self.set(State::Idle, len);
                }
            }
            State::Dance => self.dance(w, dt),
            State::Trick => self.trick_step(w, dt),
            State::Giggle => self.giggle_step(w),
            State::Dizzy | State::Look | State::Stretch | State::Sneeze => self.show_step(w),
            State::Peek => self.peek_step(w, dt),
            State::Zoomies => self.zoomies_step(w, dt),
            State::Butterfly => self.butterfly_step(w, dt),
            State::Juggle => self.juggle_step(w, dt),
            State::Chase => self.chase_step(w, dt),
            State::Watch => self.watch_step(w, dt),
            State::Chat => self.chat_step(w, dt),
            State::Game => self.game_step(w, dt),
            State::Code => self.code_step(w, dt),
            State::Bubbles => self.bubbles_step(w, dt),
            State::Snow => self.snow_step(w, dt),
            State::Stars => self.stars_step(w, dt),
            State::Roll => self.roll_step(w, dt),
            State::Twirl | State::Hum | State::Read | State::Sigh | State::Huff | State::Hiccup | State::Sit => self.mood_step(w),
            State::Climb => self.climb_step(w),
            State::Howl => self.howl_step(w),
            State::Kick => self.kick_step(w, dt),
            State::Plane => self.plane_step(w, dt),
            State::Garden => self.garden_step(w),
            State::Paint => self.paint_step(w),
            State::Write => self.write_step(w),
            State::Hush => self.hush_step(w),
            State::Mail => self.mail_step(w),
            State::Count => self.count_step(w),
            State::Study => self.study_step(w),
            State::Pose => self.pose_step(w),
            State::Shop => self.shop_step(w),
            State::Rope => self.rope_step(w),
            State::Blocks => self.blocks_step(w),
            State::Tea => self.tea_step(w),
            State::Fish => self.fish_step(w),
            State::Drum => self.drum_step(w),
            State::Direct => self.direct_step(w),
            State::Plan => self.plan_step(w),
            State::Trip => self.trip_step(w),
            State::Cook => self.cook_step(w),
            State::News => self.news_step(w),
            State::Scroll => self.scroll_step(w),
            State::Tidy => self.tidy_step(w),
            State::Tinker => self.tinker_step(w),
            State::Kite => self.kite_step(w),
            State::Yoyo => self.yoyo_step(w),
            State::Gum => self.gum_step(w),
            State::Dash => self.dash_step(w, dt),
            State::Bath => self.bath_step(w),
            State::Roar => self.roar_step(w),
            State::Build => self.build_step(w),
            State::Listen => self.listen_step(w),
            State::Weather => self.weather_step(w),
            State::Sports => self.sports_step(w),
            State::Own | State::Love => self.act_step(w, dt),
            State::Flit => self.flit_step(w),
            State::Work | State::Waiting | State::Drag | State::Fall => {}
        }
        self.lean(dt);

        // things floating in the sky don't move when the pet does
        let (dx, dy) = (self.x - x0, self.y - y0);
        if dx != 0.0 || dy != 0.0 {
            for f in self.fx.iter_mut().filter(|f| f.kind.fixed()) {
                f.x -= dx;
                f.y -= dy;
            }
        }

        self.eat(dt);

        // a waiting pet keeps a bubble up so you notice it
        if self.state == State::Waiting && !self.fx.iter().any(|f| f.kind == FxKind::Bubble) {
            self.spawn(FxKind::Bubble, 4.0 * s, 3.0 * s, 0.0, 0.0, 2.4);
        }

        // shy pets go see-through when the cursor comes close
        let near = self.cursor_near(w, 26.0 * s);
        let want = if self.traits.shyness > 0.5 && near && !w.hovered && self.state != State::Drag { 0.45 } else { 1.0 };
        self.alpha += (want - self.alpha) * (dt * 4.0).min(1.0);

        let caught = self.caught_its_eye(w, dt);
        let free = matches!(self.state, State::Idle | State::Waiting | State::Sit | State::Look | State::Peek | State::Climb);
        self.face.step(dt, &mut self.rng, caught, free, self.mood);

        for f in &mut self.fx {
            f.age += dt;
            f.x += f.vx * dt;
            f.y += f.vy * dt;
        }
        self.move_toys(s);
        self.fx.retain(|f| f.age < f.life);
    }

    fn follow_tool(&mut self, w: &World) {
        let tool = w.tool;
        if tool == self.last_tool {
            return;
        }
        self.last_tool = tool;
        if self.busy() {
            return; // picked up; we'll catch up when it lands
        }
        match tool {
            ToolState::Busy => {
                self.fx.retain(|f| f.kind != FxKind::Z && f.kind != FxKind::Bubble);
                self.set(State::Work, f32::INFINITY);
            }
            ToolState::Waiting => {
                self.fx.retain(|f| f.kind != FxKind::Z);
                self.spawn(FxKind::Alert, 0.0, 2.0 * w.scale, 0.0, 0.0, 1.5);
                self.say(Sound::Ding);
                self.squash(0.3);
                self.set(State::Waiting, f32::INFINITY);
            }
            ToolState::Done => {
                self.fx.retain(|f| f.kind != FxKind::Bubble);
                for i in 0..3 {
                    let x = (i as f32 - 1.0) * 7.0 * w.scale;
                    self.spawn(FxKind::Sparkle, x, (2.0 + i as f32 % 2.0 * 3.0) * w.scale, 0.0, 6.0 * w.scale, 1.6);
                }
                self.say(Sound::Cheer);
                self.squash(-0.3);
                self.set(State::Happy, 2.5);
            }
            ToolState::Idle => {
                if matches!(self.state, State::Work | State::Waiting) {
                    self.set(State::Idle, 1.5);
                }
            }
        }
    }

    /// Wiggle the cursor near a pet and it pounces at it.
    fn play(&mut self, w: &World) {
        let s = w.scale;
        self.wiggle = (self.wiggle - w.dt * 90.0 * s).max(0.0);
        if !w.playful || !matches!(self.state, State::Idle | State::Walk | State::Fidget) {
            return;
        }
        let dx = w.cursor.0 - self.x;
        let close = dx.abs() < 110.0 * s && w.cursor.1 < 70.0 * s && w.cursor.1 > -10.0 * s;
        if !close || w.hovered || self.traits.shyness > 0.5 {
            return;
        }
        self.wiggle += w.cursor_moved;
        if self.wiggle < 160.0 * s || self.pounce_cooldown > 0.0 || self.y > 0.0 {
            return;
        }
        self.wiggle = 0.0;
        self.pounce_cooldown = 1.6;
        self.facing_right = dx > 0.0;
        self.hop_phase = 0.0;
        self.vx = (dx * 2.2).clamp(-170.0 * s, 170.0 * s);
        self.vy = HOP * s * 1.3;
        self.y = 0.01;
        self.squash(-0.35);
        self.spawn(FxKind::Sparkle, 0.0, 4.0 * s, 0.0, 6.0 * s, 0.9);
        self.say(Sound::Boing);
        self.happiness = (self.happiness + 1.0).min(100.0);
        self.set(State::Happy, 1.0);
    }

    fn petting(&mut self, w: &World) {
        if !w.hovered || self.busy() {
            self.rub = (self.rub - w.dt * 60.0 * w.scale).max(0.0);
            return;
        }
        self.rub += w.cursor_moved;
        if self.rub > 30.0 * w.scale && self.heart_cooldown <= 0.0 {
            self.rub = 0.0;
            self.heart_cooldown = 0.35;
            self.happiness = (self.happiness + 1.5).min(100.0);
            self.attention();
            self.with_you = 4.0;
            self.tally.pats += 1;
            self.grump = (self.grump - 0.15).max(0.0);
            self.heart(w.scale);
            let coo = self.rng.chance(0.4);
            self.say(if coo { Sound::Coo } else { Sound::Boop });
            // sleeping pets just enjoy it without waking up
            if matches!(self.state, State::Idle | State::Walk | State::Fidget) {
                self.facing_right = w.cursor.0 > self.x;
                self.set(State::Happy, 1.2);
            } else if self.state == State::Happy {
                self.state_len = self.state_len.max(self.state_t + 0.8);
            }
        }
    }

    fn physics(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        let half = self.width(s) / 2.0;
        let (lo, hi) = (w.left + half, (w.right - half).max(w.left + half));

        if self.state == State::Drag {
            return;
        }
        if self.state == State::Climb {
            self.climb_physics(w, dt);
            return;
        }
        if self.state == State::Flit {
            self.flit_physics(w, dt);
            return;
        }
        if self.state == State::Fall || self.y > 0.0 && self.state != State::Walk {
            let g = self.gravity() * s;
            // Step to the moment it touches down rather than past it, so how
            // high it bounces doesn't depend on how long the frame was.
            let hit = touchdown(self.y, self.vy, g, dt);
            let step = hit.unwrap_or(dt);
            (self.y, self.vy) = ballistic(self.y, self.vy, g, step);
            self.x += self.vx * step;
            self.tumble += self.spin * step;
            self.vx *= (-2.5 * step).exp();
            if self.x < lo || self.x > hi {
                self.x = self.x.clamp(lo, hi);
                self.vx = -self.vx * 0.4;
            }
            if hit.is_some() {
                self.y = 0.0;
            }
            if self.y <= 0.0 && self.state == State::Fall && self.bounces > 0 && self.vy < -200.0 * s {
                // a good toss bounces a couple of times before it settles
                self.bounces -= 1;
                (self.tumble, self.spin) = (0.0, 0.0);
                self.vy = -self.vy * 0.45;
                self.vx *= 0.7;
                // spend what's left of the frame on the way back up
                let rest = dt - step;
                (self.y, self.vy) = ballistic(0.0, self.vy, g, rest);
                self.y = self.y.max(0.01);
                self.x += self.vx * rest;
                self.squash(0.35 * (1.0 + self.traits.squish * 0.6));
                self.spawn(FxKind::Puff, 0.0, -self.height(s) + s, 0.0, 4.0 * s, 0.4);
                self.say(if self.traits.squish > 0.5 { Sound::Squish } else { Sound::Land });
                return;
            }
            if self.y <= 0.0 {
                let hard = self.vy < -250.0 * s;
                self.y = 0.0;
                self.vy = 0.0;
                self.vx = 0.0;
                let soft = 1.0 + self.traits.squish * 0.8;
                self.thud = self.traits.heavy && (hard || self.state == State::Trick || self.state == State::Own);
                self.squash(if hard { 0.4 } else { 0.25 } * soft);
                if self.state == State::Fall {
                    // a toss lands with a bump; a gentle set-down makes no sound
                    if hard || self.dropped_from > FALL_WHISTLE {
                        let squishy = self.traits.squish > 0.5;
                        self.say(match (hard, squishy) {
                            (_, true) => Sound::Squish,
                            (true, false) => Sound::Thud,
                            (false, false) => Sound::Land,
                        });
                    }
                    let high = self.dropped_from > 60.0;
                    if high {
                        self.grump = (self.grump + 0.25).min(1.0);
                    }
                    self.dropped_from = 0.0;
                    self.bounces = 0;
                    (self.tumble, self.spin) = (0.0, 0.0);
                    let dizzy = std::mem::take(&mut self.woozy) || high && !self.traits.nimble;
                    match self.last_tool {
                        ToolState::Busy => self.set(State::Work, f32::INFINITY),
                        ToolState::Waiting => self.set(State::Waiting, f32::INFINITY),
                        // a long way down leaves most of them seeing stars
                        _ if dizzy => self.start_dizzy(s),
                        // and cats taking a bow
                        _ if high => {
                            self.spawn(FxKind::Sparkle, 0.0, 2.0 * s, 0.0, 6.0 * s, 1.0);
                            self.set(State::Happy, 1.2);
                        }
                        _ => {
                            let len = self.rng.range(0.8, 2.0);
                            self.set(State::Idle, len)
                        }
                    }
                }
            }
            return;
        }
        // the taskbar moved or the monitor changed size
        self.x = self.x.clamp(lo, hi);
    }

    /// Sprite pixels per second squared, for this one.
    fn gravity(&self) -> f32 {
        let wings = self.state == State::Fall && (self.traits.flies || self.traits.float);
        match (self.traits.floaty, wings) {
            (true, _) => GRAVITY * MOON,
            // let go of a bird and it flaps the rest of the way
            (_, true) => GRAVITY * 0.25,
            _ => GRAVITY,
        }
    }

    /// Somebody heavy landed nearby: up it goes, whether it likes it or not.
    fn feel(&mut self, w: &World) {
        let Some(x) = w.thud else { return };
        let far = (self.x - x).abs() / w.scale;
        if self.traits.heavy || self.traits.flies || far > 150.0 || self.y > 0.0 || !(self.free() || self.state == State::Happy) {
            return;
        }
        self.hop(0.9 - far / 300.0);
        if self.state == State::Walk {
            self.set(State::Idle, 1.0);
        }
        if self.rng.chance(0.3) {
            self.say(Sound::Gasp);
        }
    }

    /// Pets keep an eye on the cursor while it moves about nearby, and on
    /// where it went for a moment after.
    fn caught_its_eye(&mut self, w: &World, dt: f32) -> Option<Option<face::Way>> {
        let s = w.scale;
        let (dx, up) = ((w.cursor.0 - self.x) / s, (w.cursor.1 - self.y) / s - self.size.1 * 0.5);
        // the nosy ones notice it from further off
        let far = 60.0 + 150.0 * self.traits.curiosity;
        if dx * dx + up * up > far * far {
            self.watching = 0.0;
        } else if w.cursor_moved > 0.5 * s {
            self.watching = 1.2 + 1.5 * self.traits.curiosity;
        }
        self.watching -= dt;
        (self.watching > 0.0).then(|| face::Way::to(dx, up, self.facing_right))
    }

    fn cursor_near(&self, w: &World, dist: f32) -> bool {
        let dx = w.cursor.0 - self.x;
        let dy = w.cursor.1 - (self.y + self.height(w.scale) / 2.0);
        dx * dx + dy * dy < dist * dist
    }

    fn energy(&self) -> f32 {
        // a happy pet is a livelier pet
        self.traits.energy * (0.6 + self.happiness / 160.0)
    }

    fn idle(&mut self, w: &World) {
        let s = w.scale;
        // look at the cursor when it's around
        let dx = w.cursor.0 - self.x;
        if dx.abs() < 80.0 * s && w.cursor.1 < 40.0 * s && self.traits.curiosity > 0.3 {
            self.facing_right = dx > 0.0;
        }
        if self.make_room(w) || self.state_t < self.state_len || self.break_t > 0.0 {
            return;
        }
        if self.mood == Mood::Grumpy && self.rng.chance(0.4) {
            self.start_huff(w);
            return;
        }
        if self.traits.howls && w.night && self.rng.chance(0.12) {
            self.start_howl(w);
            return;
        }
        if self.quirk(w) || self.rng.chance(0.3) && self.settle(w) {
            return;
        }
        let mut sleepy = self.traits.sleepiness * 0.22;
        if w.night {
            sleepy *= 2.5;
        }
        if self.mood == Mood::Sleepy {
            sleepy = (sleepy * 1.6).max(0.12);
        }
        if w.crush.is_some() {
            // not on top of somebody else
            sleepy = 0.0;
        }
        let shy_near = self.traits.shyness > 0.5 && self.cursor_near(w, 40.0 * s);
        let energy = self.energy();
        let r = &mut self.rng;
        let curious = self.traits.curiosity > 0.0
            && dx.abs() > 30.0 * s
            && dx.abs() < 400.0 * s
            && w.cursor.1 < 120.0 * s
            && r.chance(self.traits.curiosity * 0.5);

        if !w.wander {
            // staying put: no strolls, just naps and fidgets
            let roll = r.f();
            let pick = r.f();
            if roll < sleepy {
                let len = r.range(10.0, 30.0) * (0.5 + self.traits.sleepiness);
                self.set(State::Sleep, len);
            } else if roll < sleepy + 0.2 {
                let len = self.fidget_secs;
                self.set(State::Fidget, len);
            } else if w.play_alone && roll < sleepy + 0.28 {
                self.start_game(w, pick);
            } else if roll < sleepy + 0.38 {
                self.mood_idle(w, pick);
            } else if roll > 0.97 {
                self.start_sneeze();
            } else {
                let len = r.range(1.5, 4.5);
                self.set(State::Idle, len);
            }
            return;
        }
        if shy_near {
            // scoot away from the cursor
            let away = if dx > 0.0 { -1.0 } else { 1.0 };
            self.target_x = self.x + away * r.range(40.0, 90.0) * s;
            self.set(State::Walk, 20.0);
        } else if curious {
            self.target_x = w.cursor.0 - dx.signum() * 14.0 * s;
            self.set(State::Walk, 20.0);
        } else {
            let roll = r.f();
            let pick = r.f();
            let games = 0.06 + energy * 0.1;
            if roll < sleepy {
                let len = r.range(10.0, 30.0) * (0.5 + self.traits.sleepiness);
                self.set(State::Sleep, len);
            } else if w.play_alone && roll < sleepy + games {
                self.start_game(w, pick);
            } else if w.peek && roll > 0.965 {
                self.start_peek();
            } else if roll > 0.94 && roll <= 0.965 {
                if pick < 0.5 {
                    self.start_sneeze();
                } else {
                    let wonder = pick > 0.8;
                    self.look_around(wonder);
                }
            } else if roll > 0.86 && roll <= 0.94 {
                self.mood_idle(w, pick);
            } else if roll < sleepy + games + energy * 0.6 {
                let dist = r.range(25.0, 120.0) * s;
                let dir = if r.chance(0.5) { 1.0 } else { -1.0 };
                let rolls = r.chance(self.traits.roll);
                let (lo, hi) = self.bounds(w);
                let to = (self.x + dir * dist).clamp(lo, hi);
                if rolls {
                    self.start_roll(to);
                    return;
                }
                self.target_x = to;
                self.set(State::Walk, 20.0);
            } else if roll < sleepy + games + energy * 0.6 + 0.15 {
                let len = self.fidget_secs;
                self.set(State::Fidget, len);
            } else {
                let len = r.range(1.5, 4.5);
                self.set(State::Idle, len);
            }
        }
        let half = self.width(s) / 2.0;
        self.target_x = self.target_x.clamp(w.left + half, (w.right - half).max(w.left + half));
    }

    /// Steps aside when somebody is standing in the same place, so that you
    /// can see them both.
    fn make_room(&mut self, w: &World) -> bool {
        let Some((other, apart)) = w.crush else { return false };
        if self.room_cooldown > 0.0 || self.state_t < 0.5 || self.traits.flies {
            return false;
        }
        let (lo, hi) = self.bounds(w);
        let right = if self.x == other { self.rng.chance(0.5) } else { self.x > other };
        let ways = [other + apart, other - apart];
        let to = if right { ways } else { [ways[1], ways[0]] }.into_iter().find(|x| (lo..=hi).contains(x));
        let Some(to) = to else { return false };
        // a few of them could be at it for ever in a full house
        self.room_cooldown = self.rng.range(5.0, 12.0);
        self.target_x = to;
        self.set(State::Walk, 20.0);
        true
    }

    fn walk(&mut self, w: &World, dt: f32) {
        let s = w.scale;
        let half = self.width(s) / 2.0;
        self.target_x = self.target_x.clamp(w.left + half, (w.right - half).max(w.left + half));
        let dx = self.target_x - self.x;
        let mut speed = self.traits.speed * s * (0.85 + self.happiness / 400.0) * self.mood.pace();
        if self.pending == Arrive::Come {
            speed *= 1.8;
        }
        if dx.abs() < 1.0 || self.state_t > self.state_len {
            self.y = 0.0;
            self.hop_phase = 0.0;
            let arrived = self.pending;
            let len = self.rng.range(1.0, 3.0);
            self.set(State::Idle, len);
            match arrived {
                Arrive::Come => {
                    self.heart(s);
                    self.say(Sound::Hello);
                    self.squash(-0.3);
                    self.set(State::Happy, 1.4);
                }
                Arrive::Chime => {
                    self.facing_right = false;
                    self.spawn(FxKind::Bell, 0.0, 3.0 * s, 0.0, 2.0 * s, 1.8);
                    self.say(Sound::Chime);
                    self.squash(-0.3);
                    self.set(State::Happy, 1.8);
                }
                Arrive::Nothing => {}
            }
            return;
        }
        self.facing_right = dx > 0.0;
        let step = (speed * dt).min(dx.abs());
        self.x += step * dx.signum();

        if self.traits.hops >= 0.99 {
            // hoppers move in a string of little arcs
            let before = self.hop_phase;
            self.hop_phase = (self.hop_phase + dt * speed / (9.0 * s)) % 1.0;
            self.y = (self.hop_phase * std::f32::consts::PI).sin() * 5.0 * s;
            if self.hop_phase < before {
                self.squash(0.15);
            }
        } else if self.y <= 0.0 {
            self.y = 0.0;
            // nobody walks on the moon, they bound
            let often = if self.traits.floaty { 5.0 } else { self.traits.hops * 0.8 };
            if self.rng.chance(often * dt) {
                self.vy = HOP * s;
                self.y = 0.01;
                self.squash(-0.25);
            }
        } else {
            let y;
            (y, self.vy) = ballistic(self.y, self.vy, self.gravity() * s, dt);
            self.y = y.max(0.0);
            if self.y == 0.0 {
                self.squash(0.2);
            }
        }
    }

    fn sleep(&mut self, w: &World) {
        let s = w.scale;
        if self.z_cooldown <= 0.0 {
            self.z_cooldown = 1.3;
            let side = if self.facing_right { -1.0 } else { 1.0 };
            self.spawn(FxKind::Z, side * 5.0 * s, 0.0, side * 5.0 * s, 9.0 * s, 2.2);
        }
        if self.state_t > self.sleep_sound_at {
            // slow breaths, now and then a mumble, and a snore from the
            // sleepier ones, never more than one a nap
            self.sleep_sound_at += self.rng.range(9.0, 15.0);
            let pick = self.rng.f();
            if !self.snored && self.traits.sleepiness >= 0.45 && pick < 0.4 {
                self.snored = true;
                self.say(Sound::Snore);
            } else if pick > 0.8 {
                self.say(Sound::Dream);
                let side = if self.facing_right { -1.0 } else { 1.0 };
                self.spawn(FxKind::Note, side * 4.0 * s, 0.0, side * 3.0 * s, 5.0 * s, 1.2);
            } else {
                self.say(Sound::Breathe);
            }
        }
        // stay asleep longer at night
        let len = if w.night { self.state_len * 1.8 } else { self.state_len };
        if self.state_t > len {
            self.squash(-0.2);
            if self.rng.chance(0.6) {
                self.start_stretch();
            } else {
                self.set(State::Fidget, self.fidget_secs);
            }
        }
    }

    /// What it's joining in with right now, for its page of stats. `None`
    /// while it's doing something of its own.
    pub fn joined(&self) -> Option<Joined> {
        if self.with_you > 0.0 {
            return Some(Joined::You);
        }
        Some(match self.state {
            State::Drag | State::Fall | State::Trick | State::Giggle => Joined::You,
            State::Dance | State::Listen => Joined::Music,
            State::Watch | State::Sports => Joined::Videos,
            State::Work | State::Waiting | State::Code => Joined::Coding,
            State::Game => Joined::Games,
            State::Paint | State::Drum | State::Direct | State::Build | State::Pose => Joined::Making,
            State::Write | State::Count | State::Study | State::Plan | State::Tidy | State::Tinker => Joined::Work,
            State::Read if self.scene == Scene::Read => Joined::Work,
            State::Chat | State::Mail | State::Hush => Joined::Chats,
            State::Shop | State::Trip | State::Cook | State::News | State::Weather | State::Scroll => Joined::Browsing,
            _ => return None,
        })
    }

    /// How high off the ground it keeps itself, in sprite pixels.
    fn hover(&self) -> f32 {
        let t = self.t + self.breath;
        let walking = self.state == State::Walk;
        if self.traits.swims {
            // the whole sea holds it up
            return 6.0 + (t * 1.3).sin() * 1.8 + if walking { (t * 0.9).sin() * 2.0 } else { 0.0 };
        }
        if self.traits.flutters {
            // up a bit, down a bit, and then up again after all
            let wander = (t * 2.3).sin() * 1.6 + (t * 7.1).sin() * 1.1;
            return 7.0 + if walking { wander * 1.5 + (t * 1.7).sin() * 3.5 } else { wander };
        }
        // buzzes along, bobbing quickly, and weaves up and down on the move
        5.0 + (t * 6.5).sin() * 1.2 + if walking { (t * 3.1).sin() * 1.5 } else { 0.0 }
    }

    pub fn asleep(&self) -> bool {
        self.state == State::Sleep
    }

    pub fn pose(&self) -> Pose {
        let anim = match self.state {
            State::Idle | State::Waiting => "idle",
            State::Walk => "walk",
            State::Sleep => "sleep",
            State::Fidget => "fidget",
            State::Happy => "happy",
            State::Dance => "dance",
            State::Drag | State::Fall => "drag",
            State::Work => "work",
            State::Trick | State::Giggle | State::Juggle => "happy",
            State::Dizzy => "blink",
            State::Climb => self.climb_anim(),
            State::Peek | State::Look | State::Sit => "idle",
            State::Zoomies | State::Chase => "walk",
            State::Butterfly => {
                if self.y > 0.0 {
                    "happy"
                } else {
                    "walk"
                }
            }
            State::Stretch => {
                if self.step == 0 {
                    "happy"
                } else {
                    "blink"
                }
            }
            State::Watch
            | State::Chat
            | State::Game
            | State::Code
            | State::Bubbles
            | State::Snow
            | State::Stars
            | State::Paint
            | State::Write
            | State::Hush => self.join_anim(),
            State::Mail | State::Count | State::Study | State::Pose | State::Shop => self.errand_anim(),
            State::Howl | State::Kick | State::Plane | State::Garden | State::Rope | State::Blocks | State::Tea | State::Fish => {
                self.hobby_anim()
            }
            State::Drum
            | State::Direct
            | State::Plan
            | State::Trip
            | State::Cook
            | State::News
            | State::Scroll
            | State::Tidy
            | State::Tinker
            | State::Kite
            | State::Yoyo
            | State::Gum => self.craft_anim(),
            State::Sneeze => {
                if self.step == 0 {
                    "idle"
                } else {
                    "blink"
                }
            }
            State::Roll => "roll",
            State::Dash | State::Bath | State::Roar => self.quirk_anim(),
            State::Own => "own",
            State::Love => "love",
            State::Flit => self.flit_anim(),
            State::Build | State::Listen | State::Weather | State::Sports => self.craft_anim(),
            State::Twirl => "twirl",
            State::Hum => "hum",
            State::Read => "read",
            State::Sigh => "sad",
            State::Huff => "idle",
            State::Hiccup => {
                if self.state_t - self.step_t < 0.2 && self.step > 0 {
                    "blink"
                } else {
                    "idle"
                }
            }
        };
        let t = match self.state {
            State::Zoomies => self.anim_t * 2.4,
            State::Chase => self.anim_t * 1.8,
            State::Kick => self.anim_t * 1.6,
            State::Own | State::Love => self.state_t,
            State::Dash if self.step == 1 => self.anim_t * 2.0,
            _ => self.anim_t,
        };
        let (anim, t, frame) = if anim == "idle" { self.face.shown(t) } else { (anim, t, None) };

        // squash and stretch: a damped wobble after landings and jumps
        let k = (-self.squash_t * 9.0).exp() * (self.squash_t * 28.0).cos();
        let a = self.squash_amp * k;
        let (mut sx, mut sy) = (1.0 + a * 0.5, 1.0 - a * 0.6);
        match self.state {
            State::Sleep => {
                // slow breathing
                let b = (self.t * 1.8).sin() * 0.03;
                sx += b * 0.5;
                sy -= b;
            }
            State::Giggle => {
                let g = (self.t * 32.0).sin() * 0.07;
                sx += g;
                sy -= g * 0.5;
            }
            State::Trick if self.trick == 2 => sx += (self.state_t * 22.0).sin() * 0.12,
            State::Trick if self.trick == 3 && self.step == 0 => {
                sx *= 1.12;
                sy *= 0.82;
            }
            State::Stretch if self.step == 0 => {
                let k = (self.state_t / 0.9).min(1.0);
                sx *= 1.0 - 0.07 * k;
                sy *= 1.0 + 0.14 * k;
            }
            State::Stretch => {
                sx *= 1.1;
                sy *= 0.92;
            }
            State::Sneeze if self.step == 0 => {
                let k = (self.state_t / 0.7).min(1.0);
                sx *= 1.0 - 0.04 * k;
                sy *= 1.0 + 0.1 * k;
            }
            State::Idle
            | State::Waiting
            | State::Look
            | State::Read
            | State::Hum
            | State::Sigh
            | State::Sit
            | State::Write
            | State::Hush
            | State::Mail
            | State::Study
            | State::Tea
            | State::Plan
            | State::Trip
            | State::News
            | State::Kite
            | State::Gum
            | State::Bath
            | State::Listen
            | State::Weather => {
                // everyone breathes, just not all at once; whole pixels only,
                // so a still pet is only redrawn when it actually changes
                let h = self.size.1 * self.scale;
                let b = ((self.t * 1.9 + self.breath).sin() * 0.022 * h).round() / h.max(1.0);
                sy *= 1.0 + b;
                if matches!(self.mood, Mood::Sleepy | Mood::Lonely) || self.state == State::Sigh {
                    sy *= 0.97;
                    sx *= 1.015;
                }
            }
            _ => {}
        }

        let (jx, jsx, jsy) = self.join_wobble();
        sx *= jsx;
        sy *= jsy;
        let mut x = self.x + jx;
        let mut sway = dance::Sway::default();
        if self.state == State::Dance {
            sway = self.dance_pose();
            x += sway.dx;
            sx *= sway.sx;
            sy *= sway.sy;
        }
        sy *= 1.0 - self.nod() / self.size.1.max(1.0);
        if self.state == State::Dizzy {
            x += (self.t * 6.0).sin() * 1.5 * self.scale;
        }

        // below zero means ducked down behind the taskbar
        let mut y = self.y - self.sink;
        if self.traits.float {
            // ghosts hover a little above the floor and bob
            y += (2.0 + (self.t * 2.2).sin()) * self.scale;
        }
        if self.traits.flies {
            y += self.hover() * self.lift * self.scale;
        }
        let (ax, ay, turn, over) = self.act_pose();
        x += ax * self.scale;
        y += ay * self.scale;

        let mut flip = self.facing_right != sway.flip;
        if turn != 1.0 {
            sx *= turn.abs().max(0.15);
            flip ^= turn < 0.0;
        }
        if self.state == State::Twirl {
            // two quick turns: squeeze to a sliver and show the other side
            let a = (self.state_t / self.state_len.max(0.1)).min(1.0) * std::f32::consts::TAU * 2.0;
            let c = a.cos();
            sx *= c.abs().max(0.15);
            if c < 0.0 {
                flip = !flip;
            }
            y += (a * 0.5).sin().abs() * 3.0 * self.scale;
        }
        let rolling = self.state == State::Roll || (self.state == State::Dash && self.step == 1) || self.flipping();
        let over = if self.state == State::Fall { self.tumble } else { over };
        let hug = self.hugged();
        sx *= 1.0 + 0.07 * hug;
        sy *= 1.0 - (0.07 + 0.02 * (self.t * 5.0).sin()) * hug;
        let (tilt, pivot) = if over.abs() > 0.2 {
            (over, 0.5)
        } else if rolling {
            (self.roll_angle, 0.5)
        } else {
            (self.tilt + sway.tilt + over, self.pivot)
        };
        let (perch, kick) = self.perch();

        // dancing frames change on the half beat
        let frame = if self.state == State::Dance { Some((self.count * 2.0) as usize) } else { frame };
        Pose { anim, t, frame, flip, sx, sy, tilt, pivot, alpha: self.alpha, x, y, perch, kick, night: self.night }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(tool: ToolState) -> World {
        World { tool, ..World::quiet() }
    }

    fn pet() -> Pet {
        Pet::new("test", Traits::default(), (20, 18), 1.0, 900.0, 7)
    }

    fn run(p: &mut Pet, w: &World, secs: f32) {
        for _ in 0..(secs / w.dt) as usize {
            p.tick(w);
        }
    }

    #[test]
    fn stays_on_the_floor_and_inside_the_screen() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        for _ in 0..30 * 600 {
            p.tick(&w);
            let half = p.width(w.scale) / 2.0;
            assert!(p.x >= half - 0.01 && p.x <= w.right - half + 0.01, "x = {}", p.x);
            assert!(p.y >= 0.0);
        }
    }

    #[test]
    fn works_while_the_tool_is_busy() {
        let mut p = pet();
        run(&mut p, &world(ToolState::Busy), 1.0);
        assert_eq!(p.state, State::Work);
        assert_eq!(p.pose().anim, "work");
        run(&mut p, &world(ToolState::Waiting), 0.5);
        assert_eq!(p.state, State::Waiting);
        assert!(p.fx.iter().any(|f| f.kind == FxKind::Bubble));
        run(&mut p, &world(ToolState::Done), 0.5);
        assert_eq!(p.state, State::Happy);
        run(&mut p, &world(ToolState::Idle), 5.0);
        assert_ne!(p.state, State::Work);
    }

    #[test]
    fn falls_with_a_whistle_and_lands_with_a_bump() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        p.start_drag((p.x, 30.0));
        assert_eq!(p.sounds, vec![Sound::Pickup]);
        p.sounds.clear();
        p.drag_to((600.0, 400.0), w.dt);
        p.end_drag();
        assert_eq!(p.sounds, vec![Sound::Fall]);
        p.sounds.clear();
        run(&mut p, &w, 4.0);
        assert!(p.sounds.iter().any(|s| matches!(s, Sound::Land | Sound::Thud)), "{:?}", p.sounds);

        // a little hop down makes no fuss
        let mut p = pet();
        p.start_drag((p.x, 30.0));
        p.drag_to((p.x, 32.0), w.dt);
        p.sounds.clear();
        p.end_drag();
        run(&mut p, &w, 2.0);
        assert!(!p.sounds.iter().any(|s| matches!(s, Sound::Land | Sound::Thud | Sound::Squish)), "{:?}", p.sounds);
    }

    #[test]
    fn drag_and_drop_lands() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        p.start_drag((p.x, 30.0));
        p.drag_to((600.0, 400.0), w.dt);
        assert_eq!(p.state, State::Drag);
        assert!(p.y > 300.0);
        p.end_drag();
        run(&mut p, &w, 4.0);
        assert_eq!(p.y, 0.0);
        assert_ne!(p.state, State::Fall);
    }

    /// Height of the first bounce after a drop, run at `fps` frames a second.
    fn bounce_height(fps: f32) -> f32 {
        let mut p = pet();
        let mut w = world(ToolState::Idle);
        w.dt = 1.0 / fps;
        p.start_drag((p.x, 0.0));
        p.drag_to((p.x, 400.0), w.dt);
        p.end_drag();
        let mut landed = false;
        let mut peak: f32 = 0.0;
        for _ in 0..(3.0 * fps) as usize {
            let was_falling = p.vy < 0.0;
            p.tick(&w);
            if was_falling && p.vy > 0.0 {
                if landed {
                    break;
                }
                landed = true;
            }
            if landed {
                peak = peak.max(p.y);
                if p.vy < 0.0 && p.y < peak {
                    break;
                }
            }
        }
        peak
    }

    #[test]
    fn bounces_the_same_at_any_frame_rate() {
        let slow = bounce_height(20.0);
        let usual = bounce_height(60.0);
        let fast = bounce_height(144.0);
        assert!(usual > 20.0, "it should bounce, got {usual}");
        for h in [slow, fast] {
            assert!((h - usual).abs() < 1.5, "{slow} / {usual} / {fast}");
        }
    }

    #[test]
    fn dropped_while_busy_goes_back_to_work() {
        let mut p = pet();
        let w = world(ToolState::Busy);
        run(&mut p, &w, 0.2);
        p.start_drag((p.x, 10.0));
        p.drag_to((300.0, 200.0), w.dt);
        p.end_drag();
        run(&mut p, &w, 3.0);
        assert_eq!(p.state, State::Work);
    }

    #[test]
    fn petting_makes_hearts_and_happiness() {
        let mut p = pet();
        let before = p.happiness;
        let mut w = world(ToolState::Idle);
        w.hovered = true;
        w.cursor = (p.x, 20.0);
        w.cursor_moved = 15.0;
        run(&mut p, &w, 2.0);
        assert!(p.happiness > before);
        assert!(p.fx.iter().any(|f| f.kind == FxKind::Heart));
    }

    #[test]
    fn clicking_a_sleeping_pet_wakes_it() {
        let mut p = pet();
        p.set(State::Sleep, 100.0);
        p.click(3.0);
        assert_eq!(p.state, State::Idle);
        assert!(p.fx.iter().any(|f| f.kind == FxKind::Alert));
    }

    #[test]
    fn treats_raise_happiness() {
        let mut p = pet();
        p.happiness = 10.0;
        p.treat(3.0);
        run(&mut p, &world(ToolState::Idle), 2.0);
        assert!(p.happiness > 20.0);
    }

    #[test]
    fn sleepy_pets_sleep_more_at_night() {
        let traits = Traits { sleepiness: 0.8, energy: 0.2, ..Traits::default() };
        let count = |night: bool| {
            let mut p = Pet::new("s", traits.clone(), (20, 18), 1.0, 900.0, 3);
            let mut w = world(ToolState::Idle);
            w.night = night;
            let mut asleep = 0;
            for _ in 0..30 * 1200 {
                p.tick(&w);
                if p.state == State::Sleep {
                    asleep += 1;
                }
            }
            asleep
        };
        assert!(count(true) > count(false));
    }

    #[test]
    fn effects_expire() {
        let mut p = pet();
        p.click(3.0);
        assert!(!p.fx.is_empty());
        run(&mut p, &world(ToolState::Idle), 4.0);
        assert!(p.fx.iter().all(|f| f.kind == FxKind::Z || f.age < f.life));
    }

    #[test]
    fn dances_while_music_plays_and_stops_after() {
        let mut p = pet();
        let mut w = world(ToolState::Idle);
        w.music = Beat { level: 0.4, bpm: 120.0, next: 0.5, count: 0, sure: 1.0, hit: false };
        run(&mut p, &w, 2.0);
        assert_eq!(p.state, State::Dance);
        let mut hopped = false;
        for i in 0..30 * 6 {
            w.music.next = 0.5 - (i % 15) as f32 / 30.0;
            w.music.count = i / 15;
            p.tick(&w);
            hopped |= p.y > 0.0;
            assert!(p.y >= 0.0);
        }
        assert!(hopped);
        assert!(p.fx.iter().any(|f| f.kind == FxKind::Note) || p.beats >= 4);
        // stays near the spot where it started dancing
        assert!((p.x - p.dance_home).abs() < 60.0 * w.scale);
        w.music = Beat::default();
        run(&mut p, &w, 5.0);
        assert_ne!(p.state, State::Dance);
        assert_eq!(p.y, 0.0);
    }

    #[test]
    fn work_beats_dancing() {
        let mut p = pet();
        let mut w = world(ToolState::Idle);
        w.music.level = 0.4;
        run(&mut p, &w, 2.0);
        assert_eq!(p.state, State::Dance);
        w.tool = ToolState::Busy;
        run(&mut p, &w, 1.0);
        assert_eq!(p.state, State::Work);
    }

    #[test]
    fn no_dancing_when_quiet() {
        let mut p = pet();
        run(&mut p, &world(ToolState::Idle), 120.0);
        assert!(p.beats == 0);
    }

    #[test]
    fn stays_put_when_wandering_is_off() {
        let traits = Traits { energy: 1.0, curiosity: 1.0, ..Traits::default() };
        let mut p = Pet::new("w", traits, (20, 18), 1.0, 900.0, 5);
        let mut w = world(ToolState::Idle);
        w.wander = false;
        w.cursor = (600.0, 10.0);
        for _ in 0..30 * 300 {
            p.tick(&w);
            assert_ne!(p.state, State::Walk);
        }
        assert_eq!(p.x, 900.0);
    }

    #[test]
    fn pounces_at_a_wiggling_cursor() {
        let mut p = pet();
        let mut w = world(ToolState::Idle);
        w.cursor = (960.0, 20.0);
        w.cursor_moved = 40.0;
        let mut jumped = false;
        for _ in 0..30 {
            p.tick(&w);
            jumped |= p.y > 0.0;
        }
        assert!(jumped);
        w.playful = false;
        let mut q = pet();
        for _ in 0..30 {
            q.tick(&w);
            assert_eq!(q.y, 0.0);
        }
    }

    #[test]
    fn naps_while_you_are_away_and_says_hi_when_back() {
        let mut p = pet();
        p.nap();
        assert_eq!(p.state, State::Sleep);
        run(&mut p, &world(ToolState::Idle), 300.0);
        assert_eq!(p.state, State::Sleep);
        p.welcome_back(1000.0, 3.0);
        assert_eq!(p.state, State::Happy);
        assert!(p.facing_right);
        assert!(p.fx.iter().any(|f| f.kind == FxKind::Heart));
    }

    #[test]
    fn double_click_does_a_trick_and_lands() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        p.click(w.scale);
        p.click(w.scale);
        assert_eq!(p.state, State::Trick);
        assert!(p.sounds.contains(&Sound::Whee));
        run(&mut p, &w, 4.0);
        assert_eq!(p.y, 0.0);
        assert_ne!(p.state, State::Trick);
    }

    #[test]
    fn a_flurry_of_clicks_tickles() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        for _ in 0..4 {
            p.click(w.scale);
        }
        assert_eq!(p.state, State::Giggle);
        assert!(p.sounds.contains(&Sound::Giggle));
        run(&mut p, &w, 3.0);
        assert_ne!(p.state, State::Giggle);
    }

    #[test]
    fn a_big_toss_bounces_and_leaves_it_dizzy() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        p.start_drag((p.x, 30.0));
        p.drag_to((600.0, 500.0), w.dt);
        p.end_drag();
        p.sounds.clear();
        let mut bounced = false;
        for _ in 0..30 * 4 {
            p.tick(&w);
            bounced |= p.state == State::Fall && p.sounds.contains(&Sound::Land);
            if p.state != State::Fall {
                break;
            }
        }
        assert!(bounced, "{:?}", p.sounds);
        assert_eq!(p.state, State::Dizzy);
        assert!(p.fx.iter().any(|f| f.kind == FxKind::Dizzy));
        run(&mut p, &w, 3.0);
        assert_ne!(p.state, State::Dizzy);
        assert!(!p.fx.iter().any(|f| f.kind == FxKind::Dizzy));
    }

    #[test]
    fn peeks_out_of_the_taskbar_and_comes_back() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        let start = p.x;
        p.start_peek();
        let mut hidden = false;
        for _ in 0..30 * 8 {
            p.tick(&w);
            assert!(p.y >= 0.0);
            hidden |= p.pose().y < -p.height(w.scale);
            if p.state != State::Peek {
                break;
            }
        }
        assert!(hidden);
        assert_ne!(p.state, State::Peek);
        assert_eq!(p.sink, 0.0);
        assert!((p.x - start).abs() > 100.0);
    }

    #[test]
    fn juggles_a_ball_and_drops_it_at_the_end() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        p.start_juggle(w.scale);
        let wanted = p.hits_wanted;
        for _ in 0..30 * 16 {
            p.tick(&w);
            if p.state != State::Juggle {
                break;
            }
        }
        assert_ne!(p.state, State::Juggle);
        assert_eq!(p.hits, wanted);
        run(&mut p, &w, 1.0);
        assert!(!p.fx.iter().any(|f| f.kind == FxKind::Ball));
    }

    /// Plays until the game is over, or gives up after a while.
    fn play_out(p: &mut Pet, w: &World, state: State, secs: f32) {
        for _ in 0..(secs / w.dt) as usize {
            p.tick(w);
            if p.state != state {
                return;
            }
        }
        panic!("still in {state:?} after {secs}s");
    }

    #[test]
    fn kicks_a_ball_along_and_scores() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        p.start_kick(w.scale);
        let wanted = p.hits_wanted;
        let start = p.x;
        let mut furthest: f32 = 0.0;
        for _ in 0..30 * 30 {
            p.tick(&w);
            furthest = furthest.max((p.x - start).abs());
            if let Some(b) = p.fx.iter().find(|f| f.kind == FxKind::Ball) {
                // the ball stays inside the pet's window the whole time
                assert!(b.x.abs() <= p.width(w.scale) / 2.0 + 18.0 * w.scale, "{}", b.x);
            }
            if p.state != State::Kick {
                break;
            }
        }
        assert_ne!(p.state, State::Kick);
        assert_eq!(p.hits, wanted);
        assert!(furthest > 40.0, "{furthest}");
        run(&mut p, &w, 1.0);
        assert!(!p.fx.iter().any(|f| f.kind == FxKind::Ball));
    }

    #[test]
    fn kicks_the_ball_back_from_the_edge() {
        let mut p = Pet::new("test", Traits::default(), (20, 18), 1.0, 1880.0, 7);
        let w = world(ToolState::Idle);
        p.facing_right = true;
        p.start_kick(w.scale);
        play_out(&mut p, &w, State::Kick, 30.0);
        assert!(p.x < w.right);
    }

    #[test]
    fn throws_paper_planes_and_tidies_up() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        p.start_plane();
        assert!(p.fx.iter().any(|f| f.kind == FxKind::Plane));
        let wanted = p.hits_wanted;
        let mut flew = false;
        for _ in 0..30 * 20 {
            p.tick(&w);
            if let Some(f) = p.fx.iter().find(|f| f.kind == FxKind::Plane) {
                flew |= p.step == 1 && f.x.abs() > p.width(w.scale) / 2.0;
            }
            if p.state != State::Plane {
                break;
            }
        }
        assert!(flew);
        assert_eq!(p.hits, wanted);
        run(&mut p, &w, 1.0);
        assert!(!p.fx.iter().any(|f| f.kind == FxKind::Plane));
    }

    #[test]
    fn waters_a_seed_until_it_flowers() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        p.start_garden(w.scale);
        let mut watered = false;
        let mut bloomed = false;
        for _ in 0..30 * 20 {
            p.tick(&w);
            watered |= p.fx.iter().any(|f| f.kind == FxKind::Drop);
            bloomed |= p.fx.iter().any(|f| f.kind == FxKind::Flower);
            if p.state != State::Garden {
                break;
            }
        }
        assert!(watered && bloomed);
        run(&mut p, &w, 2.0);
        let left = [FxKind::Can, FxKind::Sprout, FxKind::Bud, FxKind::Flower];
        assert!(!p.fx.iter().any(|f| left.contains(&f.kind)));
    }

    #[test]
    fn skips_rope_hopping_each_time_it_comes_round() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        p.start_rope();
        assert!(p.fx.iter().any(|f| f.kind == FxKind::Rope));
        let mut air = 0;
        for _ in 0..30 * 12 {
            p.tick(&w);
            if p.y > 0.0 && p.state == State::Rope {
                air += 1;
            }
            if p.state != State::Rope {
                break;
            }
        }
        assert!(p.hits >= 6, "{}", p.hits);
        assert!(air > 0);
        run(&mut p, &w, 1.0);
        assert!(!p.fx.iter().any(|f| f.kind == FxKind::Rope));
    }

    #[test]
    fn builds_a_tower_until_it_topples() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        p.start_blocks(w.scale);
        let mut most = 0;
        let mut fell = false;
        for _ in 0..30 * 15 {
            p.tick(&w);
            let blocks = p.fx.iter().filter(|f| matches!(f.kind, FxKind::Block | FxKind::BlockB)).count();
            most = most.max(blocks);
            fell |= p.fx.iter().any(|f| f.kind == FxKind::Block && f.vx != 0.0);
            if p.state != State::Blocks {
                break;
            }
        }
        assert!(most >= 3 && fell);
        run(&mut p, &w, 1.0);
        assert!(!p.fx.iter().any(|f| matches!(f.kind, FxKind::Block | FxKind::BlockB)));
    }

    #[test]
    fn sitting_hangs_over_the_edge_and_gets_back_up() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        p.start_sit();
        run(&mut p, &w, 1.0);
        assert_eq!(p.state, State::Sit);
        assert!(p.pose().perch > 0.0);
        for _ in 0..30 * 16 {
            p.tick(&w);
            if p.state != State::Sit {
                break;
            }
        }
        assert_ne!(p.state, State::Sit);
        assert_eq!(p.pose().perch, 0.0);
    }

    #[test]
    fn fishing_puts_the_rod_away_at_the_end() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        p.start_fish();
        run(&mut p, &w, 2.5);
        assert_eq!(p.state, State::Fish, "packed up right after casting");
        let mut cast = false;
        for _ in 0..30 * 24 {
            p.tick(&w);
            cast |= p.fx.iter().any(|f| matches!(f.kind, FxKind::Rod | FxKind::RodBite));
            if p.state != State::Fish {
                break;
            }
        }
        assert!(cast);
        assert_ne!(p.state, State::Fish);
        run(&mut p, &w, 1.0);
        assert!(!p.fx.iter().any(|f| matches!(f.kind, FxKind::Rod | FxKind::RodBite)));
    }

    #[test]
    fn climbs_onto_a_window_and_rides_it() {
        let mut p = pet();
        let mut w = world(ToolState::Idle);
        run(&mut p, &w, 1.0);
        w.ledge = Some(Ledge { left: 600.0, right: 1300.0, height: 400.0 });
        p.climb_cooldown = 0.0;
        assert!(p.can_climb(&w));
        p.start_climb(&w);
        run(&mut p, &w, 2.0);
        assert_eq!((p.state, p.step), (State::Climb, 1), "never made it up");
        assert!((p.y - 400.0).abs() < 0.01);

        // the window gets dragged 150px right and 50px down
        let before = p.x;
        w.ledge = Some(Ledge { left: 750.0, right: 1450.0, height: 350.0 });
        p.tick(&w);
        assert!((p.x - before - 150.0).abs() < 0.01);
        assert!((p.y - 350.0).abs() < 0.01);

        // and then it's closed
        w.ledge = None;
        run(&mut p, &w, 3.0);
        assert_ne!(p.state, State::Climb);
        assert_eq!(p.y, 0.0);
    }

    #[test]
    fn leaves_small_windows_alone() {
        let mut p = pet();
        let mut w = world(ToolState::Idle);
        run(&mut p, &w, 1.0);
        p.climb_cooldown = 0.0;
        w.ledge = Some(Ledge { left: 880.0, right: 920.0, height: 400.0 });
        assert!(!p.can_climb(&w), "too narrow to sit on");
        w.ledge = Some(Ledge { left: 600.0, right: 1300.0, height: 30.0 });
        assert!(!p.can_climb(&w), "barely off the floor");
    }

    #[test]
    fn tea_time_ends_with_the_cup_put_away() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        p.start_tea(w.scale);
        let mut sipped = false;
        for _ in 0..30 * 14 {
            p.tick(&w);
            sipped |= p.sounds.contains(&Sound::Sip);
            p.sounds.clear();
            if p.state != State::Tea {
                break;
            }
        }
        assert!(sipped);
        run(&mut p, &w, 1.0);
        assert!(!p.fx.iter().any(|f| f.kind == FxKind::Cup));
    }

    #[test]
    fn only_wolves_howl() {
        let mut night = world(ToolState::Idle);
        night.night = true;
        night.wander = false;
        let wolf = Traits { howls: true, ..Traits::default() };
        let mut p = Pet::new("wolf", wolf, (20, 18), 1.0, 900.0, 3);
        let mut howled = false;
        for _ in 0..30 * 300 {
            p.tick(&night);
            howled |= p.state == State::Howl;
            p.sounds.clear();
            if howled {
                break;
            }
        }
        assert!(howled);
        assert!(p.fx.iter().any(|f| f.kind == FxKind::Moon));
        play_out(&mut p, &night, State::Howl, 5.0);

        let mut p = pet();
        for _ in 0..30 * 300 {
            p.tick(&night);
            assert_ne!(p.state, State::Howl);
        }
    }

    #[test]
    fn a_flier_hovers_and_lands_to_sleep() {
        let w = world(ToolState::Idle);
        let bee = Traits { flies: true, ..Traits::default() };
        let mut p = Pet::new("bee", bee, (20, 20), 1.0, 900.0, 4);
        for _ in 0..30 {
            p.tick(&w);
        }
        assert!(p.pose().y - p.y > 3.0 * w.scale, "should be up in the air");
        p.set(State::Sleep, f32::INFINITY);
        for _ in 0..30 * 3 {
            p.tick(&w);
        }
        assert!(p.pose().y - p.y < 0.5 * w.scale, "should have landed");
    }

    #[test]
    fn follows_a_butterfly_then_looks_around() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        p.start_butterfly();
        assert!(p.fx.iter().any(|f| f.kind == FxKind::Butterfly));
        let start = p.x;
        let mut moved = false;
        for _ in 0..30 * 10 {
            p.tick(&w);
            moved |= (p.x - start).abs() > 30.0;
            if p.state != State::Butterfly {
                break;
            }
        }
        assert!(moved);
        assert_eq!(p.state, State::Look);
    }

    #[test]
    fn two_pets_play_tag() {
        let w = world(ToolState::Idle);
        let mut a = Pet::new("a", Traits::default(), (20, 18), 1.0, 500.0, 1);
        let mut b = Pet::new("b", Traits::default(), (20, 18), 1.0, 900.0, 2);
        assert!(a.tag(true, b.x));
        assert!(b.tag(false, a.x));
        let (mut swaps, mut cool) = (0, 0.0);
        for _ in 0..30 * 14 {
            a.buddy_at(b.x);
            b.buddy_at(a.x);
            a.tick(&w);
            b.tick(&w);
            cool += w.dt;
            if (a.x - b.x).abs() < 10.0 * w.scale && cool > 0.8 {
                a.swap_tag();
                b.swap_tag();
                swaps += 1;
                cool = 0.0;
            }
        }
        assert!(swaps >= 1);
        assert_ne!(a.in_tag(), b.in_tag());
    }

    #[test]
    fn comes_over_when_called() {
        let mut p = pet();
        let w = world(ToolState::Idle);
        p.come(300.0);
        assert_eq!(p.state, State::Walk);
        let mut came = false;
        for _ in 0..30 * 12 {
            p.tick(&w);
            if p.state == State::Happy {
                came = true;
                break;
            }
        }
        assert!(came);
        assert!((p.x - 300.0).abs() < 70.0);
    }

    #[test]
    fn jumps_at_a_click_on_the_taskbar_nearby() {
        let mut p = pet();
        let mut w = world(ToolState::Idle);
        w.click = Some((p.x + 40.0, -10.0));
        p.tick(&w);
        assert_eq!(p.state, State::Look);
        assert!(p.fx.iter().any(|f| f.kind == FxKind::Alert));

        // a click far away, or with the switch off, goes unnoticed
        let mut p = pet();
        w.click = Some((p.x + 900.0, -10.0));
        p.tick(&w);
        assert_ne!(p.state, State::Look);
        w.click = Some((p.x, -10.0));
        w.taskbar = false;
        p.tick(&w);
        assert_ne!(p.state, State::Look);
    }
}
