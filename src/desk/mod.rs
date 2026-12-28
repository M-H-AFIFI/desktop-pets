//! Taskbar Companions on Linux and macOS. The pets, their sounds and everything
//! they do are the same code as on Windows; this part runs the loop and
//! talks to the system through a small `Backend`: an X11 one on Linux and an
//! AppKit one on macOS.
//!
//! There's no Settings window here. Everything lives in the tray menu, and
//! the config file in the settings folder can be edited by hand.

use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use crate::activity::{json_field, Activity, Tool, ToolState};
use crate::config::{Behavior, Config, Display, Saved, Screen, BREAK_CHOICES, FOCUS_MINUTES, SIZE_MAX, SIZE_MIN, VOLUMES};
use crate::draw::Look;
use crate::looks::{self, Outfit, Pattern};
use crate::pace::{self, Need, Pacer};
use crate::pet::{Ledge, Pet, State, World};
use crate::raster::Canvas;
use crate::rng::Rng;
use crate::scene::{self, Scene};
use crate::sound::Sound;
use crate::sprite::{self, Sheet};

mod sys;
mod update;

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "linux")]
mod sni;
#[cfg(target_os = "linux")]
mod x11;

/// Pets that only came out because a coding tool started working go back in
/// after this long with nothing to do.
const TOOL_PET_LINGER: f32 = 20.0;
/// No keyboard or mouse for this long (and no sound) means you've stepped away.
const AWAY_AFTER: f32 = 300.0;
/// A little cheer after this much steady work, in seconds.
const CHEER_AFTER: f32 = 25.0 * 60.0;
/// The pets look up at an app asking for attention at most this often.
const NOTICE_EVERY: f32 = 20.0;
const TAG_SWAPS: u32 = 4;
const TAG_SECS: f32 = 14.0;
/// How often the tray picture may change.
const TRAY_GAP: f64 = 0.2;

/// The floor a pet walks on: the usable part of its screen, in the system's
/// own screen units with the origin at the top left.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Floor {
    pub left: f32,
    pub right: f32,
    /// The top of the dock or panel, or the bottom of the screen.
    pub y: f32,
    pub scale: f32,
}

#[derive(Clone, Copy, Default)]
pub struct Pointer {
    pub x: i32,
    pub y: i32,
    pub left: bool,
    pub right: bool,
}

/// Something picked in the tray menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cmd {
    Pet(usize),
    /// A tool by index and a sheet by index plus one; zero is nobody.
    ToolPet(usize, usize),
    Does(usize),
    Size(u32),
    Screen(Screen),
    Sounds,
    Mute,
    Focus,
    Volume(usize),
    Break(u32),
    Treat,
    Call,
    Play,
    Pause,
    Fullscreen,
    Ghost,
    Autostart,
    CheckUpdates,
    CheckNow,
    Install,
    OpenRelease,
    Folder,
    Quit,
    /// Dressing up the pet with this sheet index.
    Dress(usize, Dress),
}

/// One choice in a pet's Dress up menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dress {
    /// a coat by its place in `looks::coats`
    Coat(usize),
    Pattern(Pattern),
    Outfit(Outfit),
    /// a colour from `looks::SWATCHES` for what it's wearing
    Colour(usize),
    Reset,
}

/// One line of the tray menu.
pub enum Item {
    Action(String, Option<Cmd>),
    Check(String, bool, Cmd),
    Sub(String, Vec<Item>),
    Sep,
}

pub trait Backend {
    /// A new pet window, hidden until it's first shown.
    fn new_window(&mut self, title: &str) -> usize;
    /// Puts a picture in the window and moves it, showing it if it's hidden.
    fn show(&mut self, win: usize, canvas: &Canvas, x: i32, y: i32);
    fn move_to(&mut self, win: usize, x: i32, y: i32);
    fn set_visible(&mut self, win: usize, on: bool);
    /// Whether clicks land on the window or go through to what's behind.
    fn set_clickable(&mut self, win: usize, on: bool);
    fn raise(&mut self, win: usize);
    fn close(&mut self, win: usize);
    fn pointer(&mut self) -> Pointer;
    fn floor_at(&mut self, x: i32, y: i32, size: u32) -> Floor;
    /// Every screen's usable area, top-left based like the pointer.
    fn displays(&mut self) -> Vec<Display> {
        Vec::new()
    }
    /// Seconds since the last key press or mouse move anywhere.
    fn idle_secs(&mut self) -> f32;
    /// The program and window title in front, or `None` for the desktop and
    /// our own windows.
    fn foreground_app(&mut self) -> Option<(String, String)>;
    /// Left, top and right of the window you're using, for the pets to sit
    /// on. The outer `None` means one of our own windows is in front, which
    /// changes nothing. Only the position is ever looked at.
    fn front_window(&mut self) -> Option<Option<(i32, i32, i32)>> {
        Some(None)
    }
    fn fullscreen(&mut self) -> bool;
    /// A window started asking for attention since the last call.
    fn attention(&mut self) -> bool;
    /// The size of the tray picture, in pixels.
    fn tray_size(&self) -> usize;
    /// Straight ARGB pixels, `tray_size` square.
    fn set_tray(&mut self, px: &[u32], tip: &str);
    fn set_menu(&mut self, items: &[Item]);
    /// Shows the tray menu at the cursor, where the system allows it.
    fn popup_menu(&mut self) {}
    /// Handles the system's events until `until`, and returns the menu
    /// picks that came in. Returns early when there are picks.
    fn pump(&mut self, until: Instant) -> Vec<Cmd>;
    /// How many times a second the screen at this point refreshes, if the
    /// system says.
    fn refresh_at(&mut self, _x: i32, _y: i32) -> Option<f32> {
        None
    }
    /// The system is trying to save power (battery saver, low power mode).
    fn saving_power(&mut self) -> bool {
        false
    }
}

#[derive(Clone, PartialEq)]
enum UpdateState {
    Idle,
    Checking,
    UpToDate,
    Available { tag: String, url: String },
    Installing { tag: String, url: String },
    Failed,
}

struct DeskPet {
    win: usize,
    pet: Pet,
    sheet: usize,
    canvas: Canvas,
    key: u64,
    pos: (i32, i32),
    size: (i32, i32),
    floor: Floor,
    from_tool: bool,
    idle_for: f32,
    press: Option<(i32, i32)>,
    dragging: bool,
    clickable: bool,
    shown: bool,
}

struct Tag {
    a: String,
    b: String,
    t: f32,
    cool: f32,
    swaps: u32,
}

struct App<B: Backend> {
    sys: B,
    /// each pet as you've dressed it up, and as it was drawn
    sheets: Vec<Sheet>,
    plain: Vec<Sheet>,
    outfits: Sheet,
    fx: Sheet,
    cfg: Config,
    saved: Saved,
    pets: Vec<DeskPet>,
    activity: Activity,
    update: UpdateState,
    updates: Option<Receiver<Option<(String, String)>>>,
    install: Option<(Receiver<Option<String>>, std::path::PathBuf)>,
    /// The "new version" popup, waiting for Update now or Later.
    asking: Option<Receiver<bool>>,
    /// A release to tell you about once you're out of fullscreen.
    popup_due: Option<String>,
    /// The popup has been shown since the app started.
    popup_shown: bool,
    inbox: Receiver<String>,
    paused: bool,
    /// When the focus session ends, in `now()` seconds.
    focus_end: Option<f64>,
    /// The pets celebrate a finished session until this time.
    focus_cheer: f64,
    hidden: bool,
    quit: bool,
    start: Instant,
    pace: Pacer,
    /// The screen's refresh rate, and whether it's saving power.
    hz: f32,
    saver: bool,
    cursor: Pointer,
    slow_t: f32,
    save_t: f32,
    break_t: f32,
    update_t: f32,
    /// Whether the check that's running was asked for from the menu.
    update_asked: bool,
    rng: Rng,
    sfx: sys::Player,
    quiet_t: f32,
    away: bool,
    active_t: f32,
    notice_t: f32,
    scene: Scene,
    /// The window you're using, for the pets to climb on: left, top, right.
    front: Option<(i32, i32, i32)>,
    chimed: Option<u16>,
    tag_soon: Option<(String, String, f32)>,
    tag: Option<Tag>,
    menu_dirty: bool,
    /// How many screens there were when the menu was last built.
    screens: usize,
    tray_key: Option<(usize, &'static str, usize)>,
    tray_bounds: Option<(usize, (usize, usize, usize, usize))>,
    tray_at: f64,
    tray_tip: String,
}

fn first_sentence(bio: &str) -> &str {
    match bio.find(". ") {
        Some(i) => &bio[..=i],
        None => bio,
    }
}

fn parse_state(s: &str) -> Option<ToolState> {
    Some(match s {
        "idle" => ToolState::Idle,
        "done" => ToolState::Done,
        "busy" => ToolState::Busy,
        "waiting" => ToolState::Waiting,
        _ => return None,
    })
}

fn state_key(s: ToolState) -> &'static str {
    match s {
        ToolState::Idle => "idle",
        ToolState::Done => "done",
        ToolState::Busy => "busy",
        ToolState::Waiting => "waiting",
    }
}

// ---- the commands -------------------------------------------------------------

/// `desktop-pets`: starts the pets, or calls them over if they're running.
pub fn run() {
    let Some(inbox) = sys::listen() else {
        // already running: the pets come over to say hi
        sys::send("open");
        return;
    };
    crate::note_panics(sys::data_dir());
    #[cfg(target_os = "linux")]
    sys::rename_entries();
    #[cfg(target_os = "linux")]
    let backend = match x11::X11::new() {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Taskbar Companions needs an X11 display (XWayland works too): {e}");
            sys::unlisten();
            return;
        }
    };
    #[cfg(target_os = "macos")]
    let backend = mac::Mac::new();
    App::new(backend, inbox).run();
    sys::unlisten();
}

/// `desktop-pets hook <tool> <event>`: called by a coding tool, passes on
/// what it's doing to the running pets.
pub fn hook(tool: &str, event: &str) {
    let Some(tool) = Tool::from_key(tool) else { return };
    let payload = sys::read_piped_stdin(256 * 1024, Duration::from_millis(1500));
    if let Some(reply) = crate::hooks::hook_reply(tool, event) {
        print!("{reply}");
    }
    let Some(state) = crate::activity::event_state(tool, event, &payload) else { return };
    let session = json_field(&payload, "session_id").or_else(|| json_field(&payload, "conversationId")).unwrap_or("default");
    // keep the message on one line whatever the tool sends
    let session: String = session.chars().filter(|c| !c.is_control()).take(200).collect();
    sys::send(&format!("hook\t{}\t{}\t{}", tool.key(), state_key(state), session));
}

/// `desktop-pets hooks`: prints the snippets to paste into each tool's config.
pub fn print_hooks() {
    let exe = sys::exe_path();
    let text: String = Tool::ALL
        .iter()
        .map(|&t| format!("{}: {}\n\n{}\n\n", t.label(), crate::hooks::setup_hint(t), crate::hooks::setup(t, &exe, &exe)))
        .collect();
    print!("{text}");
}

// ---- the app ------------------------------------------------------------------

impl<B: Backend> App<B> {
    fn new(sys: B, inbox: Receiver<String>) -> App<B> {
        let plain = sprite::load_built_in();
        let known: Vec<&str> = plain.iter().map(|s| s.id.as_str()).collect();
        let cfg_text = std::fs::read_to_string(sys::config_path()).unwrap_or_default();
        let cfg = Config::parse(&cfg_text, &known);
        let outfits = sprite::parse("outfits", sprite::OUTFITS).expect("outfits.pet is broken");
        let sheets = plain.iter().map(|s| looks::dress(s, &cfg.look(&s.id), &outfits)).collect();
        if cfg_text.is_empty() {
            sys::write_file(&sys::config_path(), &cfg.to_text());
        }
        let saved_text = std::fs::read_to_string(sys::saved_path()).unwrap_or_default();
        let saved = Saved::parse(&saved_text);
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        App {
            sys,
            sheets,
            plain,
            outfits,
            fx: sprite::load_effects(),
            cfg,
            saved,
            pets: Vec::new(),
            activity: Activity::default(),
            update: UpdateState::Idle,
            updates: None,
            install: None,
            inbox,
            paused: false,
            focus_end: None,
            focus_cheer: 0.0,
            hidden: false,
            quit: false,
            start: Instant::now(),
            pace: Pacer::new(Instant::now()),
            hz: 60.0,
            saver: false,
            cursor: Pointer::default(),
            slow_t: 10.0,
            save_t: 0.0,
            break_t: 0.0,
            update_t: 0.0,
            update_asked: false,
            asking: None,
            popup_due: None,
            popup_shown: false,
            rng: Rng::new(seed),
            sfx: sys::Player::new(),
            quiet_t: 0.0,
            away: false,
            active_t: 0.0,
            notice_t: 0.0,
            scene: Scene::None,
            front: None,
            chimed: Some(sys::local_time().0),
            tag_soon: None,
            tag: None,
            menu_dirty: true,
            screens: 1,
            tray_key: None,
            tray_bounds: None,
            tray_at: f64::MIN,
            tray_tip: String::new(),
        }
    }

    fn run(mut self) {
        let fresh = !sys::saved_path().exists();
        let news = !fresh && self.saved.seen_version != env!("CARGO_PKG_VERSION");
        self.saved.seen_version = env!("CARGO_PKG_VERSION").to_string();
        if fresh || news {
            self.save_state();
        }
        self.sync_pets();
        if fresh || news {
            let what = if fresh { "Your pets are on the way" } else { "Taskbar Companions has been updated" };
            sys::notify(
                what,
                "Their menu is in the tray. Joining in with apps starts switched off: turn it on under Activities if you'd like the pets to react to videos, chats and games.",
            );
        }
        self.check_screen();
        while !self.quit {
            for cmd in self.sys.pump(self.pace.due()) {
                self.command(cmd);
            }
            while let Ok(msg) = self.inbox.try_recv() {
                self.message(&msg);
            }
            if self.quit {
                break;
            }
            let now = Instant::now();
            if self.pace.is_due(now) {
                let dt = self.pace.frame(now);
                self.tick(dt);
                self.pick_frame_rate();
            }
            if self.menu_dirty {
                self.menu_dirty = false;
                self.screens = self.sys.displays().len();
                let menu = self.menu();
                self.sys.set_menu(&menu);
            }
        }
        self.save_state();
        self.sfx.stop();
        for p in std::mem::take(&mut self.pets) {
            self.sys.close(p.win);
        }
    }

    fn now(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }

    fn sheet_index(&self, id: &str) -> Option<usize> {
        self.sheets.iter().position(|s| s.id == id)
    }

    fn save_config(&mut self) {
        sys::write_file(&sys::config_path(), &self.cfg.to_text());
        self.menu_dirty = true;
    }

    fn save_state(&mut self) {
        for p in &self.pets {
            self.saved.happiness.insert(p.pet.id.clone(), p.pet.happiness);
        }
        sys::write_file(&sys::saved_path(), &self.saved.to_text());
    }

    fn tip(&self) -> String {
        if self.paused {
            "Taskbar Companions (paused)".into()
        } else if let Some(end) = self.focus_end {
            let min = ((end - self.now()) / 60.0).ceil().max(1.0);
            format!("Taskbar Companions: focusing, {min} min to go")
        } else if let UpdateState::Available { tag, .. } = &self.update {
            format!("Taskbar Companions: {tag} is available")
        } else if let UpdateState::Installing { tag, .. } = &self.update {
            format!("Taskbar Companions: updating to {tag}")
        } else {
            let line = crate::pet::feelings(self.pets.iter().map(|p| (self.sheets[p.sheet].name.as_str(), p.pet.mood)));
            if line.is_empty() {
                "Taskbar Companions".into()
            } else {
                format!("Taskbar Companions: {line}")
            }
        }
    }

    fn tool_state_for(&self, id: &str, now: f64) -> ToolState {
        // during a focus session everyone gets to work with you
        if self.focus_end.is_some_and(|end| now < end) {
            return ToolState::Busy;
        }
        if now < self.focus_cheer {
            return ToolState::Done;
        }
        Tool::ALL.iter().filter(|&&t| self.cfg.tool_pet(t) == id).map(|&t| self.activity.state(t, now)).max().unwrap_or(ToolState::Idle)
    }

    fn spawn_pet(&mut self, idx: usize, from_tool: bool) {
        let floor = self.home_floor(self.pets.len());
        let sheet = &self.sheets[idx];
        let span = floor.right - floor.left;
        let x = floor.left + span * self.rng.range(0.3, 0.85);
        let fidget = sheet.anim("fidget");
        let fidget_secs = fidget.ms as f32 * fidget.frames.len() as f32 / 1000.0;
        let mut pet = Pet::new(&sheet.id, sheet.traits.clone(), sheet.size(), fidget_secs, x, self.rng.next_u64());
        if let Some(&h) = self.saved.happiness.get(&sheet.id) {
            pet.happiness = h;
        }
        let win = self.sys.new_window(&sheet.name);
        self.pets.push(DeskPet {
            win,
            pet,
            sheet: idx,
            canvas: Canvas::new(1, 1),
            key: 0,
            pos: (i32::MIN, 0),
            size: (0, 0),
            floor,
            from_tool,
            idle_for: 0.0,
            press: None,
            dragging: false,
            clickable: true,
            shown: false,
        });
        let i = self.pets.len() - 1;
        self.set_clickable(i, false);
        self.render(i);
    }

    /// The floor of the screen the `nth` pet belongs on. Falls back to
    /// wherever the pointer is if we can't list the screens.
    fn home_floor(&mut self, nth: usize) -> Floor {
        let displays = self.sys.displays();
        let (x, y) = self.cfg.screen.home(&displays, nth).unwrap_or((self.cursor.x, self.cursor.y));
        self.sys.floor_at(x, y, self.cfg.size)
    }

    fn set_screen(&mut self, screen: Screen) {
        self.cfg.screen = screen;
        self.save_config();
        for i in 0..self.pets.len() {
            let f = self.home_floor(i);
            let p = &mut self.pets[i];
            let here = p.pet.x >= f.left && p.pet.x <= f.right && p.floor.y == f.y;
            if p.dragging || here {
                continue;
            }
            p.pet.y = p.pet.y / p.floor.scale * f.scale;
            p.pet.x = f.left + (f.right - f.left) * self.rng.range(0.2, 0.8);
            p.floor = f;
        }
    }

    fn remove_pet(&mut self, i: usize) {
        let p = self.pets.remove(i);
        self.saved.happiness.insert(p.pet.id.clone(), p.pet.happiness);
        self.sys.close(p.win);
        self.menu_dirty = true;
    }

    fn sync_pets(&mut self) {
        let now = self.now();
        let mut i = 0;
        while i < self.pets.len() {
            let id = self.pets[i].pet.id.clone();
            let chosen = self.cfg.pets.contains(&id);
            let needed = self.tool_state_for(&id, now) != ToolState::Idle;
            if chosen {
                self.pets[i].from_tool = false;
            } else if needed {
                self.pets[i].from_tool = true;
            } else {
                self.remove_pet(i);
                continue;
            }
            i += 1;
        }
        for id in self.cfg.pets.clone() {
            if !self.pets.iter().any(|p| p.pet.id == id) {
                if let Some(idx) = self.sheet_index(&id) {
                    self.spawn_pet(idx, false);
                }
            }
        }
        self.refresh_floors();
        self.menu_dirty = true;
    }

    fn refresh_floors(&mut self) {
        let size = self.cfg.size;
        for i in 0..self.pets.len() {
            if self.pets[i].dragging {
                continue;
            }
            let (x, y) = (self.pets[i].pet.x as i32, self.pets[i].floor.y as i32 - 1);
            let f = self.sys.floor_at(x, y, size);
            let p = &mut self.pets[i];
            if f.scale != p.floor.scale {
                p.pet.y = p.pet.y / p.floor.scale * f.scale;
            }
            p.floor = f;
        }
    }

    fn set_clickable(&mut self, i: usize, on: bool) {
        let on = on && !self.cfg.ghost;
        let p = &mut self.pets[i];
        if p.clickable != on {
            p.clickable = on;
            self.sys.set_clickable(p.win, on);
        }
    }

    fn set_hidden(&mut self, hidden: bool) {
        if hidden == self.hidden {
            return;
        }
        self.hidden = hidden;
        for p in &mut self.pets {
            if p.shown {
                self.sys.set_visible(p.win, !hidden);
            }
        }
    }

    fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        self.menu_dirty = true;
    }

    fn start_focus(&mut self) {
        self.focus_end = Some(self.now() + FOCUS_MINUTES * 60.0);
        self.focus_cheer = 0.0;
        self.sfx.stop();
        self.menu_dirty = true;
    }

    /// Ends the session early, or `finished` when the time is up.
    fn end_focus(&mut self, finished: bool) {
        if self.focus_end.take().is_none() {
            return;
        }
        if finished {
            self.focus_cheer = self.now() + 5.0;
            sys::notify("Focus session done", "25 minutes, nicely done. Have a stretch before the next one.");
        }
        self.menu_dirty = true;
    }

    // ---- the frame ------------------------------------------------------------

    /// Looks again at the screen's refresh rate and whether the system is
    /// saving power, which decide how often to draw.
    fn check_screen(&mut self) {
        let at = self.pets.first().map(|p| (p.pos.0 + p.size.0 / 2, p.pos.1 + p.size.1 / 2)).unwrap_or((self.cursor.x, self.cursor.y));
        self.hz = self.sys.refresh_at(at.0, at.1).unwrap_or(60.0);
        self.saver = self.sys.saving_power();
    }

    /// How much is going on, for picking the frame rate.
    fn need(&self) -> Need {
        if self.paused || self.hidden || self.pets.is_empty() {
            Need::Rest
        } else if self.pets.iter().any(|p| p.dragging || p.pet.lively()) {
            Need::Lively
        } else {
            Need::Calm
        }
    }

    fn pick_frame_rate(&mut self) {
        let every = pace::interval(self.hz, self.need(), self.saver);
        self.pace.set_every(every, Instant::now());
    }

    fn tick(&mut self, dt: f32) {
        let now = self.now();

        let cursor = self.sys.pointer();
        let moved = (((cursor.x - self.cursor.x).pow(2) + (cursor.y - self.cursor.y).pow(2)) as f32).sqrt();
        let was = self.cursor;
        self.cursor = cursor;

        self.check_updates(dt);

        self.slow_t += dt;
        if self.slow_t >= 2.0 {
            self.slow_t = 0.0;
            self.check_screen();
            self.slow_tick(now);
        }
        self.save_t += dt;
        if self.save_t > 300.0 {
            self.save_t = 0.0;
            self.save_state();
        }

        self.animate_tray(now);

        if self.paused || self.hidden {
            for p in &mut self.pets {
                p.pet.sounds.clear();
            }
            return;
        }

        let clicked = self.mouse(was, cursor);
        let night = self.cfg.does(Behavior::NightNaps) && matches!(sys::local_time().0, 23 | 0..=5);
        let winter = matches!(sys::local_month(), 12 | 1 | 2);
        // no speaker meter here, so the pets don't dance to music
        self.quiet_t += dt;
        let wander = self.cfg.does(Behavior::Wander);
        let playful = self.cfg.does(Behavior::Play);
        let play_alone = self.cfg.does(Behavior::PlayAlone);
        let peek = self.cfg.does(Behavior::Peek);
        let taskbar = self.cfg.does(Behavior::Taskbar);
        self.notice_t = (self.notice_t - dt).max(0.0);
        // only watched closely while someone is up there or on the way
        if self.pets.iter().any(|p| p.pet.state == State::Climb) {
            self.look_at_front_window();
        }
        for i in 0..self.pets.len() {
            let tool = self.tool_state_for(&self.pets[i].pet.id.clone(), now);
            if self.pets[i].dragging {
                let f = self.sys.floor_at(cursor.x, cursor.y, self.cfg.size);
                let p = &mut self.pets[i];
                p.floor = f;
                let at = (cursor.x as f32, p.floor.y - cursor.y as f32);
                p.pet.drag_to(at, dt);
            }
            let p = &mut self.pets[i];
            let hovered = p.canvas.alpha_at(cursor.x - p.pos.0, cursor.y - p.pos.1) > 0;
            let ledge = self.front.and_then(|(l, t, r)| {
                let f = &p.floor;
                Ledge::of_window(l as f32, t as f32, r as f32, (f.left, f.right, f.y), f.scale)
            });
            let world = World {
                dt,
                scale: p.floor.scale,
                left: p.floor.left,
                right: p.floor.right,
                cursor: (cursor.x as f32, p.floor.y - cursor.y as f32),
                cursor_moved: moved,
                hovered,
                night,
                tool,
                music: 0.0,
                beat: false,
                wander,
                playful,
                play_alone,
                peek,
                taskbar,
                click: clicked.then_some((cursor.x as f32, p.floor.y - cursor.y as f32)),
                scene: self.scene,
                winter,
                ledge,
            };
            p.pet.tick(&world);
            let keep = hovered || p.press.is_some() || p.dragging;
            self.set_clickable(i, keep);
            self.render(i);
        }
        if self.cfg.does(Behavior::Greet) {
            self.greetings();
        }
        self.play_tag(dt);
        self.break_reminder(dt);
        self.speak(now);
    }

    /// Presses, drags and clicks on the pets, found by polling the mouse.
    /// Returns true for a fresh left click that didn't land on a pet.
    fn mouse(&mut self, was: Pointer, now: Pointer) -> bool {
        let over = |p: &DeskPet| p.canvas.alpha_at(now.x - p.pos.0, now.y - p.pos.1) > 0;
        // the one drawn last is on top
        let hit = self.pets.iter().rposition(over);
        let mut elsewhere = false;
        if now.left && !was.left {
            match hit {
                Some(i) if !self.cfg.ghost => self.pets[i].press = Some((now.x, now.y)),
                _ => elsewhere = true,
            }
        }
        if now.right && !was.right && hit.is_some() && !self.cfg.ghost {
            self.sys.popup_menu();
        }
        let size = self.cfg.size;
        for i in 0..self.pets.len() {
            let Some(start) = self.pets[i].press else { continue };
            if now.left {
                let p = &mut self.pets[i];
                if !p.dragging && (now.x - start.0).abs() + (now.y - start.1).abs() > 4 {
                    p.dragging = true;
                    let at = (start.0 as f32, p.floor.y - start.1 as f32);
                    p.pet.start_drag(at);
                }
            } else {
                let f = self.sys.floor_at(now.x, now.y, size);
                let p = &mut self.pets[i];
                p.press = None;
                if p.dragging {
                    p.dragging = false;
                    p.floor = f;
                    p.pet.end_drag();
                } else {
                    let s = p.floor.scale;
                    p.pet.click(s);
                }
            }
        }
        elsewhere
    }

    fn animate_tray(&mut self, now: f64) {
        let asleep = self.paused || self.hidden;
        let (sheet, anim, t) = match self.pets.iter().find(|p| !p.from_tool).or(self.pets.first()) {
            Some(p) => {
                let pose = p.pet.pose();
                let anim = crate::icon::tray_anim(&self.sheets[p.sheet], pose.anim, asleep);
                (p.sheet, anim, if asleep { now as f32 } else { pose.t })
            }
            None => match self.sheet_index("mochi").or((!self.sheets.is_empty()).then_some(0)) {
                Some(i) => (i, if asleep { "sleep" } else { "idle" }, now as f32),
                None => return,
            },
        };
        let tip = self.tip();
        let s = &self.sheets[sheet];
        let frame = crate::icon::frame_index(s, anim, t);
        let key = (sheet, anim, frame);
        let same = self.tray_key == Some(key) || (self.tray_key.is_some() && now - self.tray_at < TRAY_GAP);
        if same && tip == self.tray_tip {
            return;
        }
        let bounds = match self.tray_bounds {
            Some((i, b)) if i == sheet => b,
            _ => {
                let b = crate::icon::bounds(s);
                self.tray_bounds = Some((sheet, b));
                b
            }
        };
        let size = self.sys.tray_size();
        let px = crate::icon::pixels(&s.anim(anim).frames[frame], &s.palette, bounds, size);
        self.sys.set_tray(&px, &tip);
        self.tray_key = Some(key);
        self.tray_at = now;
        self.tray_tip = tip;
    }

    fn play_tag(&mut self, dt: f32) {
        if let Some((a, b, t)) = &mut self.tag_soon {
            *t -= dt;
            if *t <= 0.0 {
                let (a, b) = (a.clone(), b.clone());
                self.tag_soon = None;
                self.start_tag(&a, &b);
            }
        }
        let Some(g) = &mut self.tag else { return };
        g.t += dt;
        g.cool += dt;
        let ia = self.pets.iter().position(|p| p.pet.id == g.a);
        let ib = self.pets.iter().position(|p| p.pet.id == g.b);
        let (Some(ia), Some(ib)) = (ia, ib) else {
            self.end_tag();
            return;
        };
        let (xa, xb) = (self.pets[ia].pet.x, self.pets[ib].pet.x);
        self.pets[ia].pet.buddy_at(xb);
        self.pets[ib].pet.buddy_at(xa);
        let same_floor = self.pets[ia].floor == self.pets[ib].floor;
        if !same_floor || self.pets[ia].pet.in_tag().is_none() || self.pets[ib].pet.in_tag().is_none() {
            self.end_tag();
            return;
        }
        let s = self.pets[ia].floor.scale;
        if let Some(g) = &mut self.tag {
            if (xa - xb).abs() < 10.0 * s && g.cool > 0.8 {
                g.cool = 0.0;
                g.swaps += 1;
                self.pets[ia].pet.swap_tag();
                self.pets[ib].pet.swap_tag();
            }
        }
        if let Some(g) = &self.tag {
            if g.swaps >= TAG_SWAPS || g.t >= TAG_SECS {
                self.end_tag();
            }
        }
    }

    fn start_tag(&mut self, a: &str, b: &str) -> bool {
        if self.tag.is_some() {
            return false;
        }
        let ia = self.pets.iter().position(|p| p.pet.id == a);
        let ib = self.pets.iter().position(|p| p.pet.id == b);
        let (Some(ia), Some(ib)) = (ia, ib) else { return false };
        if self.pets[ia].floor != self.pets[ib].floor || !self.pets[ia].pet.can_play() || !self.pets[ib].pet.can_play() {
            return false;
        }
        let (xa, xb) = (self.pets[ia].pet.x, self.pets[ib].pet.x);
        let a_it = self.rng.chance(0.5);
        self.pets[ia].pet.tag(a_it, xb);
        self.pets[ib].pet.tag(!a_it, xa);
        self.tag = Some(Tag { a: a.to_string(), b: b.to_string(), t: 0.0, cool: 0.0, swaps: 0 });
        true
    }

    fn end_tag(&mut self) {
        if let Some(g) = self.tag.take() {
            for p in &mut self.pets {
                if p.pet.id == g.a || p.pet.id == g.b {
                    p.pet.end_tag();
                }
            }
        }
    }

    fn app_flashed(&mut self) {
        if !self.cfg.does(Behavior::Taskbar) || self.paused || self.hidden || self.notice_t > 0.0 || self.pets.is_empty() {
            return;
        }
        self.notice_t = NOTICE_EVERY;
        let free: Vec<usize> = (0..self.pets.len()).filter(|&i| !self.pets[i].dragging).collect();
        if free.is_empty() {
            return;
        }
        let i = free[(self.rng.next_u64() % free.len() as u64) as usize];
        self.pets[i].pet.notice();
    }

    fn ring_the_hour(&mut self) {
        let (hour, minute) = sys::local_time();
        if minute != 0 {
            return;
        }
        if self.chimed == Some(hour) || !self.cfg.does(Behavior::Chime) || self.paused || self.hidden || self.pets.is_empty() {
            self.chimed = Some(hour);
            return;
        }
        self.chimed = Some(hour);
        let i = (self.rng.next_u64() % self.pets.len() as u64) as usize;
        let p = &mut self.pets[i];
        let s = p.floor.scale;
        let half = self.sheets[p.sheet].size().0 as f32 * s / 2.0;
        p.pet.chime(p.floor.right - half - 10.0 * s);
    }

    fn call_over(&mut self) {
        let cx = self.cursor.x as f32;
        self.end_tag();
        for p in &mut self.pets {
            p.pet.come(cx);
        }
    }

    fn play_time(&mut self) {
        self.end_tag();
        self.tag_soon = None;
        if self.cfg.does(Behavior::PlayTogether) {
            for i in 0..self.pets.len() {
                for j in i + 1..self.pets.len() {
                    if self.pets[i].floor == self.pets[j].floor {
                        let (a, b) = (self.pets[i].pet.id.clone(), self.pets[j].pet.id.clone());
                        if self.start_tag(&a, &b) {
                            for (k, p) in self.pets.iter_mut().enumerate() {
                                if k != i && k != j {
                                    p.pet.play_now();
                                }
                            }
                            return;
                        }
                    }
                }
            }
        }
        for p in &mut self.pets {
            p.pet.play_now();
        }
    }

    fn speak(&mut self, now: f64) {
        let volume = if self.focus_end.is_some() { 0.0 } else { self.cfg.volume() };
        for i in 0..self.pets.len() {
            let said = std::mem::take(&mut self.pets[i].pet.sounds);
            if volume <= 0.0 {
                continue;
            }
            let voice = self.pets[i].pet.voice();
            let kind = self.pets[i].pet.voice_kind();
            for s in said {
                let pitch = voice * self.rng.range(0.97, 1.03);
                let seed = self.rng.next_u64();
                self.sfx.play(now, s, kind, pitch, volume, seed);
            }
        }
    }

    fn preview_sound(&mut self) {
        let now = self.now();
        let volume = self.cfg.volume();
        self.sfx.stop();
        let (kind, pitch) = self.pets.first().map(|p| (p.pet.voice_kind(), p.pet.voice())).unwrap_or_default();
        self.sfx.play(now, Sound::Hello, kind, pitch.max(0.85), volume, 7);
    }

    fn companion(&mut self) {
        let idle = self.sys.idle_secs();
        if self.paused || self.hidden {
            return;
        }
        if !self.away && idle >= AWAY_AFTER && self.quiet_t >= 60.0 {
            self.away = true;
            self.active_t = 0.0;
            if self.cfg.does(Behavior::WelcomeBack) {
                for p in &mut self.pets {
                    p.pet.nap();
                }
            }
        } else if self.away && idle < 3.0 {
            self.away = false;
            if self.cfg.does(Behavior::WelcomeBack) {
                let cx = self.cursor.x as f32;
                for p in &mut self.pets {
                    let s = p.floor.scale;
                    p.pet.welcome_back(cx, s);
                }
            }
        }
        if idle < 60.0 {
            self.active_t += 2.0;
        }
        if self.active_t >= CHEER_AFTER {
            self.active_t = 0.0;
            if self.cfg.does(Behavior::Cheer) && !self.pets.is_empty() {
                let i = (self.rng.next_u64() % self.pets.len() as u64) as usize;
                let s = self.pets[i].floor.scale;
                self.pets[i].pet.cheer(s);
            }
        }
    }

    /// Works out what kind of app is in front so the pets can join in. Only
    /// when it's switched on, and only the program's name and window title
    /// are looked at, kept until the next look.
    fn look_at_apps(&mut self) {
        if !self.cfg.does(Behavior::Apps) {
            self.scene = Scene::None;
            return;
        }
        if let Some((path, title)) = self.sys.foreground_app() {
            self.scene = scene::classify(&path, &title);
        }
    }

    fn look_at_front_window(&mut self) {
        if !self.cfg.does(Behavior::Climb) {
            self.front = None;
        } else if let Some(front) = self.sys.front_window() {
            self.front = front;
        }
    }

    fn slow_tick(&mut self, now: f64) {
        if self.focus_end.is_some_and(|end| now >= end) {
            self.end_focus(true);
        }
        self.look_at_front_window();
        let busy = self.cfg.hide_in_fullscreen && self.sys.fullscreen();
        self.set_hidden(busy);
        self.look_at_apps();
        self.companion();
        self.ring_the_hour();
        if self.sys.attention() {
            self.app_flashed();
        }

        self.activity.prune(now);
        for tool in Tool::ALL {
            let id = self.cfg.tool_pet(tool).to_string();
            if id.is_empty() || self.activity.state(tool, now) == ToolState::Idle {
                continue;
            }
            if !self.pets.iter().any(|p| p.pet.id == id) {
                if let Some(idx) = self.sheet_index(&id) {
                    self.spawn_pet(idx, true);
                }
            }
        }
        let mut i = 0;
        while i < self.pets.len() {
            let id = self.pets[i].pet.id.clone();
            if self.pets[i].from_tool && !self.pets[i].dragging {
                if self.tool_state_for(&id, now) == ToolState::Idle {
                    self.pets[i].idle_for += 2.0;
                    if self.pets[i].idle_for > TOOL_PET_LINGER {
                        self.remove_pet(i);
                        continue;
                    }
                } else {
                    self.pets[i].idle_for = 0.0;
                }
            }
            i += 1;
        }
        self.refresh_floors();
        if !self.hidden {
            for p in &self.pets {
                self.sys.raise(p.win);
            }
        }
    }

    fn greetings(&mut self) {
        let n = self.pets.len();
        for i in 0..n {
            for j in i + 1..n {
                let (a, b) = self.pets.split_at_mut(j);
                let (a, b) = (&mut a[i], &mut b[0]);
                if a.floor != b.floor || a.pet.y > 0.5 || b.pet.y > 0.5 {
                    continue;
                }
                let s = a.floor.scale;
                if (a.pet.x - b.pet.x).abs() < 22.0 * s && a.pet.can_greet() && b.pet.can_greet() {
                    let (ax, bx) = (a.pet.x, b.pet.x);
                    // now and then a hello turns into a high five
                    let five = self.rng.chance(0.35);
                    a.pet.greet(bx, s, five);
                    b.pet.greet(ax, s, five);
                    if !five
                        && self.cfg.does(Behavior::PlayTogether)
                        && self.tag.is_none()
                        && self.tag_soon.is_none()
                        && self.rng.chance(0.4)
                    {
                        self.tag_soon = Some((a.pet.id.clone(), b.pet.id.clone(), 1.7));
                    }
                }
            }
        }
    }

    fn break_reminder(&mut self, dt: f32) {
        // a focus session has its own ending, so the reminder waits
        if self.focus_end.is_some() {
            return;
        }
        if self.cfg.break_minutes == 0 {
            self.break_t = 0.0;
            return;
        }
        self.break_t += dt;
        if self.break_t < self.cfg.break_minutes as f32 * 60.0 {
            return;
        }
        self.break_t = 0.0;
        if let Some(p) = self.pets.first_mut() {
            let s = p.floor.scale;
            p.pet.remind_break(s);
        }
        let text = format!("You've been at it for {} minutes. Stand up, stretch and rest your eyes for a bit.", self.cfg.break_minutes);
        sys::notify("Time for a short break", &text);
    }

    fn render(&mut self, i: usize) {
        let p = &mut self.pets[i];
        let look = Look::new(&self.sheets[p.sheet], &self.fx, p.pet.pose(), &p.pet.fx, p.floor.scale);
        let (w, h) = (look.w, look.h);
        let key = look.key();
        let (x, y) = look.origin(p.floor.y);

        if key != p.key || (w, h) != p.size || !p.shown {
            p.key = key;
            let c = &mut p.canvas;
            look.paint(c);
            p.size = (w, h);
            p.pos = (x, y);
            if !self.hidden {
                self.sys.show(p.win, c, x, y);
                p.shown = true;
            }
        } else if (x, y) != p.pos {
            p.pos = (x, y);
            self.sys.move_to(p.win, x, y);
        }
    }

    // ---- updates ----------------------------------------------------------------

    fn check_updates(&mut self, dt: f32) {
        if let Some((rx, target)) = &self.install {
            if let Ok(failed) = rx.try_recv() {
                let target = target.clone();
                self.install = None;
                self.installed(failed, &target);
            }
        }
        if let Some(rx) = &self.asking {
            if let Ok(yes) = rx.try_recv() {
                self.asking = None;
                if yes {
                    self.start_install();
                }
            }
        }
        if !self.hidden {
            self.show_update_popup();
        }
        if let Some(rx) = &self.updates {
            if let Ok(found) = rx.try_recv() {
                self.updates = None;
                self.got_update(found);
            }
        }
        if !self.cfg.check_updates {
            return;
        }
        // first look ten seconds in, then twice a day
        let before = self.update_t;
        self.update_t += dt;
        if (before < 10.0 && self.update_t >= 10.0) || self.update_t >= 12.0 * 3600.0 {
            if self.update_t >= 12.0 * 3600.0 {
                self.update_t = 10.0;
            }
            self.check_now(false);
        }
    }

    fn check_now(&mut self, asked: bool) {
        if matches!(self.update, UpdateState::Checking | UpdateState::Installing { .. }) {
            return;
        }
        // a check you asked for always says how it went
        self.update_asked = asked;
        self.update = UpdateState::Checking;
        self.updates = Some(sys::latest_release());
        self.menu_dirty = true;
    }

    fn got_update(&mut self, found: Option<(String, String)>) {
        let asked = self.update_asked;
        self.update = match found {
            Some((tag, url)) if crate::version::is_newer(&tag, env!("CARGO_PKG_VERSION")) => {
                if self.saved.announced != tag {
                    self.saved.announced = tag.clone();
                    self.save_state();
                }
                // once each time the app starts, so a "Later" doesn't mean never
                if !self.popup_shown {
                    self.popup_due = Some(tag.clone());
                }
                UpdateState::Available { tag, url }
            }
            Some(_) => UpdateState::UpToDate,
            None if asked => UpdateState::Failed,
            None => UpdateState::Idle,
        };
        self.menu_dirty = true;
    }

    fn show_update_popup(&mut self) {
        let Some(tag) = self.popup_due.take() else { return };
        if !matches!(self.update, UpdateState::Available { .. }) {
            return;
        }
        self.popup_shown = true;
        let title = format!("Taskbar Companions {tag} is ready");
        if update::target().is_some() {
            let body = "New pets and fixes are waiting. Your pets and settings stay just as they are.";
            self.asking = Some(sys::ask_update(&title, body));
        } else {
            sys::notify(&title, "Pick Get the update in the tray menu to download it from the release page.");
        }
    }

    fn start_install(&mut self) {
        let UpdateState::Available { tag, url } = &self.update else { return };
        let Some(target) = update::target() else {
            sys::open(&safe_url(url));
            return;
        };
        let work = sys::data_dir().join("update");
        self.install = Some((update::install(tag.clone(), target.clone(), work), target));
        self.update = UpdateState::Installing { tag: tag.clone(), url: url.clone() };
        self.menu_dirty = true;
    }

    fn installed(&mut self, failed: Option<String>, target: &std::path::Path) {
        let UpdateState::Installing { tag, url } = std::mem::replace(&mut self.update, UpdateState::Idle) else { return };
        match failed {
            None => {
                update::relaunch(target);
                self.quit = true;
            }
            Some(why) => {
                sys::notify(
                    "The update didn't go in",
                    &format!("Taskbar Companions is still on {}: {why}. The release page has the download.", env!("CARGO_PKG_VERSION")),
                );
                sys::open(&safe_url(&url));
                self.update = UpdateState::Available { tag, url };
            }
        }
        self.menu_dirty = true;
    }

    // ---- commands -------------------------------------------------------------

    fn message(&mut self, msg: &str) {
        let mut parts = msg.trim_end().split('\t');
        match parts.next() {
            Some("open") => {
                sys::notify("Taskbar Companions is already running", "Its menu is in the tray. Your pets are coming over to say hi.");
                self.call_over();
            }
            Some("hook") => {
                if let (Some(tool), Some(state)) = (parts.next().and_then(Tool::from_key), parts.next().and_then(parse_state)) {
                    let session = parts.next().unwrap_or("default");
                    let now = self.now();
                    self.activity.set(tool, session, state, now);
                    self.slow_t = 2.0;
                }
            }
            _ => {}
        }
    }

    fn command(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Pet(i) => {
                if let Some(id) = self.sheets.get(i).map(|s| s.id.clone()) {
                    if let Some(k) = self.cfg.pets.iter().position(|p| *p == id) {
                        self.cfg.pets.remove(k);
                    } else {
                        self.cfg.pets.push(id);
                    }
                    self.save_config();
                    self.sync_pets();
                }
            }
            Cmd::ToolPet(t, s) => {
                let id = if s == 0 { Some(String::new()) } else { self.sheets.get(s - 1).map(|s| s.id.clone()) };
                if let (Some(tool), Some(id)) = (Tool::ALL.get(t), id) {
                    self.cfg.tool_pets[tool.index()] = id;
                    self.save_config();
                    self.sync_pets();
                }
            }
            Cmd::Does(i) => {
                if let Some(&b) = Behavior::ALL.get(i) {
                    let on = !self.cfg.does(b);
                    self.cfg.set_does(b, on);
                    if b == Behavior::Apps && !on {
                        self.scene = Scene::None;
                    }
                    self.save_config();
                }
            }
            Cmd::Size(n) => {
                self.cfg.size = n.clamp(SIZE_MIN, SIZE_MAX);
                self.save_config();
                self.refresh_floors();
            }
            Cmd::Screen(screen) => self.set_screen(screen),
            Cmd::Sounds => {
                self.cfg.sounds = !self.cfg.sounds;
                self.save_config();
                if self.cfg.sounds {
                    self.preview_sound();
                } else {
                    self.sfx.stop();
                }
            }
            Cmd::Mute => {
                self.cfg.sounds = !self.cfg.sounds;
                self.save_config();
                if self.cfg.sounds {
                    self.preview_sound();
                } else {
                    self.sfx.stop();
                }
            }
            Cmd::Focus => {
                if self.focus_end.is_some() {
                    self.end_focus(false);
                } else {
                    self.start_focus();
                }
            }
            Cmd::Volume(v) => {
                self.cfg.sound_volume = v.min(VOLUMES.len() - 1);
                self.cfg.sounds = true;
                self.save_config();
                self.preview_sound();
            }
            Cmd::Break(m) => {
                self.cfg.break_minutes = m;
                self.break_t = 0.0;
                self.save_config();
            }
            Cmd::Treat => {
                for p in &mut self.pets {
                    let s = p.floor.scale;
                    p.pet.treat(s);
                }
            }
            Cmd::Call => self.call_over(),
            Cmd::Play => self.play_time(),
            Cmd::Pause => {
                let p = !self.paused;
                self.set_paused(p);
            }
            Cmd::Fullscreen => {
                self.cfg.hide_in_fullscreen = !self.cfg.hide_in_fullscreen;
                self.save_config();
            }
            Cmd::Ghost => {
                self.cfg.ghost = !self.cfg.ghost;
                self.save_config();
                for i in 0..self.pets.len() {
                    let on = self.pets[i].clickable;
                    // set it again so the new mode takes effect at once
                    self.pets[i].clickable = !on;
                    self.set_clickable(i, on);
                }
            }
            Cmd::Autostart => {
                sys::set_autostart(!sys::autostart());
                self.menu_dirty = true;
            }
            Cmd::CheckUpdates => {
                self.cfg.check_updates = !self.cfg.check_updates;
                self.save_config();
            }
            Cmd::CheckNow => self.check_now(true),
            Cmd::Install => self.start_install(),
            Cmd::OpenRelease => match &self.update {
                UpdateState::Available { url, .. } => sys::open(&safe_url(url)),
                _ => sys::open(&format!("{RELEASES}/latest")),
            },
            Cmd::Folder => sys::open_folder(&sys::data_dir()),
            Cmd::Dress(i, d) => self.dress(i, d),
            Cmd::Quit => self.quit = true,
        }
        self.menu_dirty = true;
    }

    fn dress(&mut self, i: usize, d: Dress) {
        let Some(id) = self.sheets.get(i).map(|s| s.id.clone()) else { return };
        let mut look = self.cfg.look(&id);
        match d {
            Dress::Coat(n) => look.coat = looks::coats(&self.plain[i]).get(n).cloned().unwrap_or_default(),
            Dress::Pattern(p) => look.pattern = p,
            Dress::Outfit(o) => look.outfit = o,
            Dress::Colour(c) => {
                look.outfit_colour = c;
                if look.outfit == Outfit::None {
                    look.outfit = Outfit::Beanie;
                }
            }
            Dress::Reset => look = looks::Look { name: look.name.clone(), dances: look.dances, ..looks::Look::default() },
        }
        self.cfg.set_look(&id, look);
        self.save_config();
        self.sheets[i] = looks::dress(&self.plain[i], &self.cfg.look(&id), &self.outfits);
        let size = self.sheets[i].size();
        for p in self.pets.iter_mut().filter(|p| p.sheet == i) {
            p.pet.set_size(size);
        }
        self.tray_key = None;
        self.tray_bounds = None;
    }

    /// The Dress up menu: one entry for each pet that's out.
    fn dress_menu(&self) -> Vec<Item> {
        let check = |label: &str, on: bool, cmd: Cmd| Item::Check(label.to_string(), on, cmd);
        let mut out = Vec::new();
        for (i, s) in self.sheets.iter().enumerate().filter(|(_, s)| self.cfg.pets.contains(&s.id)) {
            let look = self.cfg.look(&s.id);
            let coats = looks::coats(&self.plain[i]).into_iter().enumerate().map(|(n, c)| {
                let label = if c.is_empty() { "Its own colours".to_string() } else { c.clone() };
                check(&label, look.coat.eq_ignore_ascii_case(&c), Cmd::Dress(i, Dress::Coat(n)))
            });
            let patterns = Pattern::ALL.map(|p| check(p.title(), look.pattern == p, Cmd::Dress(i, Dress::Pattern(p))));
            let outfits = Outfit::ALL.map(|o| check(o.title(), look.outfit == o, Cmd::Dress(i, Dress::Outfit(o))));
            let colours = looks::SWATCHES
                .iter()
                .enumerate()
                .map(|(n, (name, _))| check(name, look.outfit_colour == n, Cmd::Dress(i, Dress::Colour(n))));
            out.push(Item::Sub(
                s.name.clone(),
                vec![
                    Item::Sub("Coat".into(), coats.collect()),
                    Item::Sub("Pattern".into(), patterns.into_iter().collect()),
                    Item::Sub("Wearing".into(), outfits.into_iter().collect()),
                    Item::Sub("Colour of what it wears".into(), colours.collect()),
                    Item::Sep,
                    Item::Action("Back to how it was drawn".into(), Some(Cmd::Dress(i, Dress::Reset))),
                ],
            ));
        }
        if out.is_empty() {
            out.push(Item::Action("Bring a pet out first".into(), None));
        }
        out.push(Item::Sep);
        out.push(Item::Action("Names go in the settings file".into(), None));
        out
    }

    fn menu(&self) -> Vec<Item> {
        let check = |label: &str, on: bool, cmd: Cmd| Item::Check(label.to_string(), on, cmd);
        let mut items = vec![Item::Action(format!("Taskbar Companions {}", env!("CARGO_PKG_VERSION")), None), Item::Sep];

        let pets = self.sheets.iter().enumerate().map(|(i, s)| {
            let label = format!("{}: {}", s.name, first_sentence(&s.bio));
            check(&label, self.cfg.pets.contains(&s.id), Cmd::Pet(i))
        });
        items.push(Item::Sub("Pets".into(), pets.collect()));
        items.push(Item::Sub("Dress up".into(), self.dress_menu()));

        let buddies = Tool::ALL.iter().enumerate().map(|(t, &tool)| {
            let current = self.cfg.tool_pet(tool);
            let mut sub = vec![check("Nobody", current.is_empty(), Cmd::ToolPet(t, 0))];
            sub.extend(self.sheets.iter().enumerate().map(|(i, s)| check(&s.name, current == s.id, Cmd::ToolPet(t, i + 1))));
            Item::Sub(tool.label().to_string(), sub)
        });
        items.push(Item::Sub("Coding buddies".into(), buddies.collect()));

        let does = Behavior::ALL.iter().enumerate().map(|(i, &b)| check(b.title(), self.cfg.does(b), Cmd::Does(i)));
        let mut does: Vec<Item> = does.collect();
        does.push(Item::Sep);
        does.push(Item::Action("Dancing to music is on Windows only for now.".into(), None));
        items.push(Item::Sub("Activities".into(), does));

        let sizes = (SIZE_MIN..=SIZE_MAX).map(|n| check(&format!("{n}x"), self.cfg.size == n, Cmd::Size(n)));
        items.push(Item::Sub("Size".into(), sizes.collect()));

        if self.screens > 1 {
            let now = self.cfg.screen;
            let mut on = vec![
                check("Main screen", now == Screen::Main, Cmd::Screen(Screen::Main)),
                check("Spread them out", now == Screen::Every, Cmd::Screen(Screen::Every)),
                Item::Sep,
            ];
            for n in 0..self.screens {
                let label = match n {
                    0 => "Screen 1, on the left".to_string(),
                    n if n + 1 == self.screens => format!("Screen {}, on the right", n + 1),
                    n => format!("Screen {}", n + 1),
                };
                on.push(check(&label, now == Screen::Number(n), Cmd::Screen(Screen::Number(n))));
            }
            items.push(Item::Sub("Which screen".into(), on));
        }

        let mut sound = vec![check("Pet sounds", self.cfg.sounds, Cmd::Sounds), Item::Sep];
        sound.extend(VOLUMES.iter().enumerate().map(|(i, (name, _))| {
            let mut label = name.to_string();
            label[..1].make_ascii_uppercase();
            check(&label, self.cfg.sounds && self.cfg.sound_volume == i, Cmd::Volume(i))
        }));
        items.push(Item::Sub("Sounds".into(), sound));

        let breaks = BREAK_CHOICES.iter().map(|&m| {
            let label = if m == 0 { "Off".to_string() } else { format!("Every {m} minutes") };
            check(&label, self.cfg.break_minutes == m, Cmd::Break(m))
        });
        items.push(Item::Sub("Break reminder".into(), breaks.collect()));

        items.push(Item::Sep);
        let none = self.pets.is_empty() || self.paused;
        items.push(Item::Action("Give everyone a treat".into(), Some(Cmd::Treat)));
        items.push(Item::Action("Call them over".into(), (!none).then_some(Cmd::Call)));
        items.push(Item::Action("Play time".into(), (!none).then_some(Cmd::Play)));

        items.push(Item::Sep);
        let focus = if self.focus_end.is_some() { "Stop focusing" } else { "Focus for 25 minutes" };
        items.push(Item::Action(focus.into(), Some(Cmd::Focus)));
        items.push(check("Mute sounds", !self.cfg.sounds, Cmd::Mute));
        items.push(check("Pause", self.paused, Cmd::Pause));

        items.push(Item::Sep);
        let mut options = vec![
            check("Hide when an app is full screen", self.cfg.hide_in_fullscreen, Cmd::Fullscreen),
            check("Let clicks go through the pets", self.cfg.ghost, Cmd::Ghost),
            check("Start when I log in", sys::autostart(), Cmd::Autostart),
            check("Look for updates", self.cfg.check_updates, Cmd::CheckUpdates),
            Item::Sep,
        ];
        options.push(Item::Action("Open the settings folder".into(), Some(Cmd::Folder)));
        items.push(Item::Sub("Options".into(), options));

        match &self.update {
            UpdateState::Available { tag, .. } if update::target().is_some() => {
                items.push(Item::Action(format!("Update now to {tag}"), Some(Cmd::Install)));
                items.push(Item::Action(format!("What's new in {tag}"), Some(Cmd::OpenRelease)));
            }
            UpdateState::Available { tag, .. } => items.push(Item::Action(format!("Get the update to {tag}"), Some(Cmd::OpenRelease))),
            UpdateState::Installing { tag, .. } => items.push(Item::Action(format!("Updating to {tag}…"), None)),
            UpdateState::Checking => items.push(Item::Action("Looking for updates…".into(), None)),
            UpdateState::UpToDate => items.push(Item::Action("You have the newest version".into(), Some(Cmd::CheckNow))),
            UpdateState::Failed => items.push(Item::Action("Couldn't look for updates. Try again".into(), Some(Cmd::CheckNow))),
            UpdateState::Idle => items.push(Item::Action("Look for updates now".into(), Some(Cmd::CheckNow))),
        }
        items.push(Item::Sep);
        items.push(Item::Action("Quit".into(), Some(Cmd::Quit)));
        items
    }
}

const RELEASES: &str = "https://github.com/M-H-AFIFI/desktop-pets/releases";

/// Only release pages of this repository are ever opened.
fn safe_url(url: &str) -> String {
    if url.starts_with("https://github.com/M-H-AFIFI/desktop-pets/releases/") && !url.contains(char::is_whitespace) {
        url.to_string()
    } else {
        format!("{RELEASES}/latest")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_round_trip() {
        for s in [ToolState::Idle, ToolState::Done, ToolState::Busy, ToolState::Waiting] {
            assert_eq!(parse_state(state_key(s)), Some(s));
        }
        assert_eq!(parse_state("nope"), None);
    }

    #[test]
    fn only_our_release_pages_open() {
        assert_eq!(
            safe_url("https://github.com/M-H-AFIFI/desktop-pets/releases/tag/v1.3.0"),
            "https://github.com/M-H-AFIFI/desktop-pets/releases/tag/v1.3.0"
        );
        assert_eq!(safe_url("https://example.com/releases/"), format!("{RELEASES}/latest"));
        assert_eq!(safe_url("https://github.com/M-H-AFIFI/desktop-pets/releases/x y"), format!("{RELEASES}/latest"));
    }

    #[test]
    fn first_sentence_stops_at_the_first_full_stop() {
        assert_eq!(first_sentence("A cat. Likes naps."), "A cat.");
        assert_eq!(first_sentence("A cat"), "A cat");
    }
}
