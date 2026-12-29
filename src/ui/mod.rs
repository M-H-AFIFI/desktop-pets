//! The app's own windows: Settings with all its pages, the menu that opens
//! from a pet or the tray, and the card about a new version.
//!
//! Nothing in here talks to the system. A window hands over what's going on
//! ([`Facts`]) and a canvas, and gets back a picture, the text that goes on
//! top and a list of what can be clicked. That way every page can be drawn,
//! and clicked all over, in a test on any computer.

pub mod diorama;
pub mod kit;
pub mod menu;
pub mod motion;
pub mod pages;
pub mod theme;

#[cfg(test)]
mod tests;

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use crate::activity::Tool;
use crate::config::{Behavior, Config, DanceTo, Saved, Screen, Theme};
use crate::looks::{self, Look, Outfit, Wardrobe, Wear};
pub use crate::looks::{Pick, Side};
use crate::music::Beat;
use crate::pet::Mood;
use crate::raster::{mix, Canvas};
use crate::rng::Rng;
use crate::season::{Dressing, Season};
use crate::sprite::Sheet;
use crate::stats::Stats;
use diorama::{Crowd, Diorama, Outside};
use kit::{frame, Font, Text, Ui};
use motion::{ease_out, Motion};
use pages::dress_up::Thumbs;

/// The size of the Settings window, before display scaling.
pub const W: f32 = 940.0;
pub const H: f32 = 668.0;
/// The list of pages on the left.
const SIDE: f32 = 204.0;
/// Where a page starts, and how wide it is.
const X: f32 = SIDE + 32.0;
const CW: f32 = W - X - 32.0;

/// The pets that came with 1.8 and 1.9. For someone who last looked at 1.7
/// they're all new.
pub const NEW_PETS: [&str; 12] =
    ["winkle", "saffron", "glim", "pesto", "juno", "cobble", "puck", "yuzu", "taro", "pickle", "fudge", "sunny"];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Tab {
    Pets,
    DressUp,
    Diary,
    Habits,
    Sound,
    Computer,
    Coding,
    Seasons,
    General,
    News,
    About,
    /// Only the first time the app opens. It fills the window.
    Welcome,
}

/// The pages in the list, with a little room between the groups.
pub const TABS: [&[Tab]; 3] = [
    &[Tab::Pets, Tab::DressUp, Tab::Diary],
    &[Tab::Habits, Tab::Sound, Tab::Computer, Tab::Coding, Tab::Seasons],
    &[Tab::General, Tab::News, Tab::About],
];

impl Tab {
    pub fn title(self) -> &'static str {
        match self {
            Tab::Pets => "Pets",
            Tab::DressUp => "Dress up",
            Tab::Diary => "Diary",
            Tab::Habits => "Habits",
            Tab::Sound => "Music and sound",
            Tab::Computer => "Around your PC",
            Tab::Coding => "Coding buddies",
            Tab::Seasons => "Seasons",
            Tab::General => "General",
            Tab::News => "What's new",
            Tab::About => "About",
            Tab::Welcome => "Welcome",
        }
    }

    fn icon(self, season: Season) -> &'static str {
        match self {
            Tab::Pets | Tab::Welcome => "paw",
            Tab::DressUp => "shirt",
            Tab::Diary => "diary",
            Tab::Habits => "ball",
            Tab::Sound => "note",
            Tab::Computer => "monitor",
            Tab::Coding => "laptop",
            Tab::Seasons => match season {
                Season::Spring => "blossom",
                Season::Summer => "sun",
                Season::Autumn => "leaf",
                Season::Winter => "flake",
            },
            Tab::General => "sliders",
            Tab::News => "sparkle",
            Tab::About => "heart",
        }
    }
}

/// Which pets the Pets page lists.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Filter {
    All,
    Out,
    Home,
    New,
}

/// The drawers of the wardrobe.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Drawer {
    Coat,
    Eyes,
    Hat,
    Face,
    Clothes,
    Carry,
    Own,
}

/// Everything that can be clicked.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Hit {
    Tab(Tab),
    Pet(usize),
    /// Straight to the Dress up page with this pet.
    DressPet(usize),
    Filter(Filter),
    SurprisePet,
    /// The picture at the top of the Pets page.
    Scene,
    Does(Behavior),
    Theme(Theme),
    Size,
    Autostart,
    HideFullscreen,
    Ghost,
    Screen(Screen),
    Break(u32),
    Sounds,
    Focus,
    Volume(usize),
    ToolPet(Tool, i8),
    CopyHooks(Tool),
    Repo,
    GetUpdate,
    ReleasePage,
    CheckNow,
    CheckUpdates,
    Releases,
    /// The Pets page with only the new ones.
    NewPets,
    UpdateNow,
    Later,
    // the wardrobe
    Drawer(Drawer),
    EyeSide(Side),
    Move(usize),
    Rename,
    Look(Pick),
    /// A pet in the row of faces, and paging through the row.
    Face(usize),
    Everyone,
    Row(i8),
    // the diary
    KeepDiary,
    StartOver,
    ReallyStartOver,
    // seasons
    Season(Dressing),
    SeasonAir,
    SeasonClothes,
    South,
    // music
    KeepTime,
    DanceTo(DanceTo),
    /// An app in the dancing list, by its place in it.
    DanceApp(usize),
    // the first run
    Start,
    // the menu
    /// Who it's about; nobody in particular is everyone.
    MenuPet(Option<usize>),
    Treat,
    Play,
    Call,
    DressUp,
    SendHome,
    Pause,
    Settings,
    Quit,
}

#[derive(Clone, PartialEq, Debug)]
pub enum UpdateState {
    Idle,
    Checking,
    UpToDate,
    Available {
        tag: String,
        url: String,
    },
    Failed,
    /// Getting the setup; `pct` of it has arrived.
    Downloading {
        tag: String,
        url: String,
        pct: u8,
    },
    /// The setup is running and the app is about to close.
    Installing {
        tag: String,
    },
    /// The setup couldn't be fetched or didn't match its checksum.
    DownloadFailed {
        tag: String,
        url: String,
    },
}

/// How the pets are hearing the music.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hearing {
    /// Nothing is playing, or they aren't dancing.
    Nothing,
    /// Only how loud it is.
    Loudness,
    /// The sound itself, for the beat.
    Listening,
}

/// One of the pets on the taskbar.
#[derive(Clone, Copy, Debug)]
pub struct Out {
    /// Its place in the list of all pets.
    pub sheet: usize,
    pub happiness: f32,
    pub mood: Mood,
}

/// What's going on in the app, for the pages to show.
pub struct Facts<'a> {
    /// Every pet as it's dressed now, and as it was drawn.
    pub sheets: &'a [Sheet],
    pub plain: &'a [Sheet],
    pub fx: &'a Sheet,
    pub wardrobe: &'a Wardrobe,
    pub cfg: &'a Config,
    pub saved: &'a Saved,
    pub stats: &'a Stats,
    pub out: Vec<Out>,
    pub beat: Beat,
    pub hearing: Hearing,
    pub update: &'a UpdateState,
    /// Installed from the Store, which looks after updates itself.
    pub store: bool,
    pub autostart: bool,
    pub screens: usize,
    pub focus_left: Option<u32>,
    pub paused: bool,
    /// Hours since midnight, the month (1 to 12) and the day number.
    pub hour: f32,
    pub month: u16,
    pub today: u32,
    pub dark: bool,
    /// Animations are switched off in Windows.
    pub still: bool,
}

impl Again {
    pub fn ms(self) -> u32 {
        match self {
            Again::Slowly => 1000,
            Again::Gently => 120,
            Again::Often => 33,
            Again::Smoothly => 15,
        }
    }
}

impl Facts<'_> {
    pub fn is_out(&self, i: usize) -> bool {
        self.cfg.pets.contains(&self.sheets[i].id)
    }

    pub fn happiness(&self, i: usize) -> f32 {
        let live = self.out.iter().find(|o| o.sheet == i).map(|o| o.happiness);
        live.or_else(|| self.saved.happiness.get(&self.sheets[i].id).copied()).unwrap_or(70.0)
    }

    pub fn find(&self, id: &str) -> Option<usize> {
        self.sheets.iter().position(|s| s.id == id)
    }

    /// Mochi, or the first pet you've got out.
    pub fn host(&self) -> usize {
        self.cfg.pets.first().and_then(|id| self.find(id)).or_else(|| self.find("mochi")).unwrap_or(0)
    }

    pub fn season(&self) -> Option<Season> {
        self.cfg.season.season(self.month, self.cfg.south)
    }

    pub fn outside(&self) -> Outside {
        Outside { season: self.season(), air: self.cfg.season_air, hour: self.hour, dark: self.dark }
    }
}

/// How soon the window should be drawn again.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Again {
    /// Once a second, for the clock.
    Slowly,
    /// Eight times a second, for a pet standing about.
    Gently,
    /// Thirty times, for pets walking and snow falling.
    Often,
    /// Sixty times, while something glides.
    Smoothly,
}

/// Where you are in the Settings window.
pub struct State {
    pub tab: Tab,
    pub filter: Filter,
    /// How far down the page is, where it's gliding to and how far it goes.
    pub scroll: f32,
    pub scroll_to: f32,
    pub max_scroll: f32,
    pub hover: Option<Hit>,
    pressed: Option<Hit>,
    pub focus: Option<Hit>,
    /// Where the cursor is, in our own pixels.
    pub cursor: (f32, f32),
    pub motion: Motion,
    /// Seconds since the window opened, and since the page did.
    pub t: f32,
    opened: f32,
    /// The pet on the Dress up page, and its new name while you type it.
    pub dress: usize,
    pub drawer: Drawer,
    pub side: Side,
    /// Which move the big pet is showing.
    pub show: usize,
    pub typing: Option<String>,
    /// The first face in the row of pets.
    row: usize,
    /// Whose page of the diary is open; nobody's is everyone's.
    pub diary: Option<usize>,
    /// Seconds left to say you really do want to start over.
    pub sure: f32,
    pub copied: Option<(Tool, f32)>,
    /// Apps that have played sound, for the dancing list.
    pub heard: Vec<String>,
    /// Which pet the menu is about, if it's only one.
    pub about: Option<usize>,
    crowd: Crowd,
    /// The new pets, on the What's new page.
    parade: Crowd,
    scene: Diorama,
    small: Vec<Diorama>,
    /// The pets on the What's new page, dressed for it.
    news: Vec<Sheet>,
    /// Your pets in the clothes of the season being looked at, and what they
    /// were made from.
    seasonal: Option<(u64, Rc<Vec<Sheet>>)>,
    thumbs: Thumbs,
    icons: Rc<Sheet>,
    pub rng: Rng,
}

impl State {
    pub fn new(tab: Tab, dress: usize, seed: u64) -> State {
        State {
            tab,
            filter: Filter::All,
            scroll: 0.0,
            scroll_to: 0.0,
            max_scroll: 0.0,
            hover: None,
            pressed: None,
            focus: None,
            cursor: (-1.0, -1.0),
            motion: Motion::default(),
            t: 0.0,
            opened: 0.0,
            dress,
            drawer: Drawer::Coat,
            side: Side::Both,
            show: 0,
            typing: None,
            row: 0,
            diary: None,
            sure: 0.0,
            copied: None,
            heard: Vec::new(),
            about: None,
            crowd: Crowd::default(),
            parade: Crowd::default(),
            scene: Diorama::default(),
            small: Vec::new(),
            news: Vec::new(),
            seasonal: None,
            thumbs: Thumbs::default(),
            icons: icons(),
            rng: Rng::new(seed),
        }
    }

    pub fn go(&mut self, tab: Tab) {
        if self.tab != tab {
            self.opened = 0.0;
        }
        self.tab = tab;
        self.scroll = 0.0;
        self.scroll_to = 0.0;
        self.sure = 0.0;
        self.focus = None;
    }

    /// Turns the wheel, or presses an arrow key.
    pub fn scroll_by(&mut self, dy: f32) {
        self.scroll_to = (self.scroll_to + dy).clamp(0.0, self.max_scroll);
    }

    pub fn press(&mut self, hit: Option<Hit>) {
        self.pressed = hit;
        self.focus = None;
    }

    pub fn let_go(&mut self) -> Option<Hit> {
        self.pressed.take()
    }

    /// The next thing the keyboard can reach, or the one before.
    pub fn step_focus(&mut self, hits: &[(kit::Area, Hit)], back: bool) {
        let mut all: Vec<Hit> = Vec::new();
        for (_, h) in hits {
            if !all.contains(h) && *h != Hit::Scene {
                all.push(*h);
            }
        }
        if all.is_empty() {
            return;
        }
        let at = self.focus.and_then(|f| all.iter().position(|h| *h == f));
        let n = all.len();
        self.focus = Some(
            all[match (at, back) {
                (None, false) => 0,
                (None, true) => n - 1,
                (Some(i), false) => (i + 1) % n,
                (Some(i), true) => (i + n - 1) % n,
            }],
        );
    }

    /// Moves the clocks on and hands out the motion for one picture. It has
    /// to be put back afterwards.
    fn tick(&mut self, f: &Facts, dt: f32) -> Motion {
        self.t += dt;
        self.opened += dt;
        self.sure = (self.sure - dt).max(0.0);
        if let Some((_, left)) = &mut self.copied {
            *left -= dt;
            if *left <= 0.0 {
                self.copied = None;
            }
        }
        let mut motion = std::mem::take(&mut self.motion);
        motion.still = f.still;
        motion.begin(dt);
        motion
    }

    /// The part of a click that only changes what the window shows. Says
    /// whether that was all there was to it.
    pub fn act(&mut self, hit: Hit, f: &Facts) -> bool {
        match hit {
            Hit::Tab(t) => self.go(t),
            Hit::Filter(x) => {
                self.filter = x;
                self.scroll_to = 0.0;
            }
            Hit::DressPet(i) => {
                self.dress = i;
                self.show_face(f, i);
                self.go(Tab::DressUp);
            }
            Hit::Scene => {
                if let Some(id) = self.pointed_at() {
                    self.crowd.poke(&id);
                }
            }
            Hit::Drawer(d) => {
                self.drawer = d;
                self.scroll_to = 0.0;
                self.scroll = 0.0;
            }
            Hit::EyeSide(s) => self.side = s,
            Hit::Move(n) => self.show = n,
            Hit::Face(i) => match self.tab {
                Tab::Diary => {
                    self.diary = Some(i);
                    self.sure = 0.0;
                }
                _ => self.dress = i,
            },
            Hit::Everyone => {
                self.diary = None;
                self.sure = 0.0;
            }
            Hit::Row(way) => {
                let last = f.sheets.len().saturating_sub(pages::FACES);
                self.row = (self.row as i32 + way as i32 * (pages::FACES as i32 - 2)).clamp(0, last as i32) as usize;
            }
            Hit::StartOver => self.sure = 5.0,
            Hit::MenuPet(i) => self.about = i,
            Hit::NewPets => {
                self.go(Tab::Pets);
                self.filter = Filter::New;
            }
            _ => return false,
        }
        true
    }

    /// Turns the row of faces to where this pet is.
    fn show_face(&mut self, f: &Facts, i: usize) {
        let at = pages::row_order(f).iter().position(|&n| n == i).unwrap_or(0);
        self.row = at.saturating_sub(pages::FACES / 2).min(f.sheets.len().saturating_sub(pages::FACES));
    }

    /// The pets that are out, dressed for a season they may not be in.
    fn season_looks(&mut self, f: &Facts, season: Option<Season>) -> Rc<Vec<Sheet>> {
        let mut h = DefaultHasher::new();
        (season, f.cfg.season_clothes, &f.cfg.pets).hash(&mut h);
        format!("{:?}", f.cfg.looks).hash(&mut h);
        let key = h.finish();
        if let Some((k, made)) = &self.seasonal {
            if *k == key {
                return made.clone();
            }
        }
        let made: Vec<Sheet> = (f.cfg.pets.iter().enumerate())
            .filter_map(|(n, id)| f.find(id).map(|i| (n, &f.plain[i])))
            .map(|(n, plain)| {
                let look = f.cfg.look(&plain.id);
                let look = match season {
                    Some(s) if f.cfg.season_clothes => look.in_season(s, n, plain),
                    _ => look,
                };
                looks::dress(plain, &look, f.wardrobe)
            })
            .collect();
        let made = Rc::new(made);
        self.seasonal = Some((key, made.clone()));
        made
    }

    /// Dresses the pets on the What's new page, the first time it opens.
    fn dress_news(&mut self, f: &Facts, who: impl Fn() -> Vec<(&'static str, Option<(Outfit, usize, Wear, usize)>)>) {
        if !self.news.is_empty() {
            return;
        }
        for (id, wears) in who() {
            let plain = &f.plain[f.find(id).unwrap_or(0)];
            let mut look = Look::default();
            if let Some((hat, hat_colour, wear, wear_colour)) = wears {
                look = Look { outfit: hat, outfit_colour: hat_colour, wear, wear_colour, ..look };
            }
            self.news.push(looks::dress(plain, &look, f.wardrobe));
        }
    }

    /// The pet in the picture that the cursor is on.
    fn pointed_at(&self) -> Option<String> {
        let (x, up) = pages::pets::in_scene(self.cursor, self.scroll)?;
        self.crowd.at(x, up).map(str::to_string)
    }
}

/// Small numbers in words, as they're written at the start of a line.
fn number(n: usize) -> String {
    const WORDS: [&str; 13] = ["None", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Eleven", "Twelve"];
    WORDS.get(n).map_or_else(|| n.to_string(), |w| w.to_string())
}

/// `Yuzu, Taro and Pickle`
fn list_of(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The little pictures on buttons and in the list of pages.
pub fn icons() -> Rc<Sheet> {
    Rc::new(crate::sprite::parse("icons", include_str!("../../pets/icons.pet")).expect("icons.pet is broken"))
}

/// A finished page, all but the text.
pub struct Drawn {
    pub texts: Vec<Text>,
    pub hits: Vec<(kit::Area, Hit)>,
    pub again: Again,
}

/// How tall the band at the top of a page is. Pages scroll underneath it.
fn head(tab: Tab) -> f32 {
    match tab {
        Tab::DressUp | Tab::Diary => 164.0,
        _ => 88.0,
    }
}

/// Draws the Settings window. `k` is the display scaling and `dt` the time
/// since the last picture.
pub fn draw(c: &mut Canvas, k: f32, dt: f32, f: &Facts, s: &mut State, measure: &dyn Fn(Font, &str) -> f32) -> Drawn {
    let pal = theme::palette(f.dark);
    let dt = dt.clamp(0.0, 0.25);
    let mut motion = s.tick(f, dt);
    // the page glides after the wheel
    s.scroll_to = s.scroll_to.clamp(0.0, s.max_scroll);
    s.scroll = if f.still { s.scroll_to } else { s.scroll + (s.scroll_to - s.scroll) * (1.0 - (-dt * 18.0).exp()) };
    if (s.scroll_to - s.scroll).abs() < 0.3 {
        s.scroll = s.scroll_to;
    } else {
        motion.busy = true;
    }

    c.clear(pal.bg);
    let (right, bottom) = (c.w as f32 / k, c.h as f32 / k);
    let shown = if f.still { 1.0 } else { ease_out(s.opened / 0.28) };
    if shown < 1.0 {
        motion.busy = true;
    }
    let icons = s.icons.clone();
    let band = if s.tab == Tab::Welcome { 0.0 } else { head(s.tab) };
    let mut ui = Ui {
        c,
        k,
        pal,
        texts: Vec::new(),
        hits: Vec::new(),
        hover: s.hover,
        pressed: s.pressed,
        focus: s.focus,
        view: Some((band, bottom)),
        shown,
        motion: &mut motion,
        icons: &icons,
        measure,
    };

    let mut again = Again::Gently;
    // the page first, so the band and the list can cover whatever has
    // scrolled up underneath them
    let top = band + 4.0 - s.scroll + (1.0 - shown) * 10.0;
    let end = pages::draw(&mut ui, f, s, top, bottom, dt, &mut again);
    s.max_scroll = (end - top + 4.0 + band + 28.0 - bottom).max(0.0);
    ui.view = None;
    if shown < 1.0 {
        // fades in over the plain background
        let a = ((1.0 - shown) * 255.0) as u32;
        let from = if s.tab == Tab::Welcome { 0.0 } else { SIDE };
        ui.fill(from, band, right - from, bottom - band, 0.0, (pal.bg & 0x00ff_ffff) | a << 24);
    }
    if s.tab != Tab::Welcome {
        ui.fill(SIDE, 0.0, right - SIDE, band, 0.0, pal.bg);
        let edge = (s.scroll / 12.0).clamp(0.0, 1.0);
        if edge > 0.0 {
            ui.fill(SIDE, band, right - SIDE, 1.0, 0.0, mix(pal.bg, pal.border, edge));
        }
        pages::draw_heading(&mut ui, f, s);
        if s.max_scroll > 0.0 {
            let track = bottom - band - 16.0;
            let thumb = (track * track / (track + s.max_scroll)).max(36.0);
            let y = band + 8.0 + (track - thumb) * s.scroll / s.max_scroll;
            ui.fill(right - 11.0, y, 5.0, thumb, 2.5, mix(pal.bg, pal.text, 0.22));
        }
        ui.shown = 1.0;
        draw_list(&mut ui, f, s, bottom);
    }
    let (texts, hits) = (ui.texts, ui.hits);
    s.motion = motion;
    if s.motion.busy {
        again = Again::Smoothly;
    }
    Drawn { texts, hits, again }
}

/// The list of pages down the left, with sound and focus at the bottom.
fn draw_list(ui: &mut Ui, f: &Facts, s: &State, bottom: f32) {
    let pal = ui.pal;
    let k = ui.k;
    let tall = (bottom * k).ceil() as i32 + 1;
    ui.c.fill_rect(0, 0, (SIDE * k).round() as i32, tall, pal.side);
    ui.c.fill_rect((SIDE * k).round() as i32 - 1, 0, (k.round() as i32).max(1), tall, pal.border);

    // your first pet looks after the door
    let host = &f.sheets[f.host()];
    let colour = mix(pal.side, kit::body_colour(host), if pal.dark { 0.3 } else { 0.34 });
    ui.fill(16.0, 16.0, 48.0, 48.0, 14.0, colour);
    let anim = host.anim(if s.hover == Some(Hit::Tab(Tab::About)) { "happy" } else { "idle" });
    // no room for a balloon in here, so not for the end of its string either
    let holds = f.cfg.look(&host.id).carrying(&f.plain[f.host()]).item != crate::looks::Item::None;
    let left = if holds { 20.0 } else { 16.0 };
    let clip = ui.clip_box(left, 6.0, 64.0 - left, 58.0);
    ui.sprite_in(frame(anim, s.t), &host.palette, 40.0, 61.0, 2.0, (1.0, 1.0), 1.0, clip);
    ui.left(74.0, 20.0, SIDE - 80.0, 20.0, "Taskbar", Font::Name, pal.text);
    ui.left(74.0, 39.0, SIDE - 80.0, 20.0, "Companions", Font::Name, pal.text);

    let mut y = 82.0;
    let season = f.season().unwrap_or_else(|| Season::of_month(f.month, f.cfg.south));
    let mut open = None;
    let mut rows = Vec::new();
    // a small laptop screen gets a shorter window, and the list squeezes in
    let count = TABS.iter().map(|g| g.len()).sum::<usize>() as f32;
    let row = ((bottom - y - 108.0 - 20.0) / count).clamp(24.0, 35.0);
    for group in TABS {
        for &tab in group {
            if tab == s.tab {
                open = Some(y);
            }
            rows.push((tab, y));
            y += row;
        }
        y += 10.0;
    }
    if let Some(at) = open {
        let py = ui.motion.spring("list", at);
        ui.fill(10.0, py, SIDE - 20.0, row - 2.0, 10.0, mix(pal.side, pal.accent, if pal.dark { 0.2 } else { 0.13 }));
    }
    for (tab, y) in rows {
        let on = tab == s.tab;
        let hit = Hit::Tab(tab);
        ui.hit(10.0, y, SIDE - 20.0, row, hit);
        let warm = ui.warm(hit);
        if !on && warm > 0.0 {
            ui.fill(10.0, y, SIDE - 20.0, row - 2.0, 10.0, mix(pal.side, pal.text, warm * 0.05));
        }
        let c = if on { pal.text } else { mix(pal.subtext, pal.text, 0.25 + warm * 0.75) };
        let nudge = warm * 2.0 * (!on) as i32 as f32;
        ui.icon_at(
            tab.icon(season),
            31.0 + nudge,
            y + row / 2.0 - 1.0,
            1.5,
            [c, if on { pal.accent } else { mix(c, pal.accent, 0.7) }, pal.side],
            false,
        );
        ui.left(50.0 + nudge, y, SIDE - 66.0, row - 2.0, tab.title(), if on { Font::Strong } else { Font::Body }, c);
        if ui.focus == Some(hit) {
            ui.stroke(10.0, y, SIDE - 20.0, row - 2.0, 10.0, 2.0, pal.accent);
        }
        if tab == Tab::News && f.saved.seen_version != env!("CARGO_PKG_VERSION") {
            ui.dot(SIDE - 26.0, y + row / 2.0 - 1.0, 4.0, pal.accent);
        }
    }

    // sound and focus, the two you reach for most
    let (x, w, h) = (12.0, SIDE - 24.0, 88.0);
    let y = bottom - h - 12.0;
    ui.fill(x, y, w, h, 14.0, mix(pal.side, pal.text, if pal.dark { 0.05 } else { 0.035 }));
    let icon = if f.cfg.sounds { "sound" } else { "mute" };
    ui.icon_at(icon, x + 20.0, y + 22.0, 1.5, [pal.text, pal.accent, pal.side], false);
    ui.left(x + 38.0, y + 6.0, 90.0, 32.0, "Sounds", Font::Body, pal.text);
    ui.switch(x + w - 52.0, y + 11.0, f.cfg.sounds, Hit::Sounds);
    let label = match f.focus_left {
        Some(m) => format!("Stop, {m} min left"),
        None => format!("Focus for {} min", crate::config::FOCUS_MINUTES as u32),
    };
    ui.button(x + 8.0, y + 45.0, w - 16.0, "clock", &label, Hit::Focus, f.focus_left.is_some());
}
