//! The running app: one hidden host window that owns the timer and the tray
//! icon, plus one small layered window per pet. Everything happens on the UI
//! thread; the only other thread is the occasional update check.

use std::ptr::{null, null_mut};
use std::time::Instant;

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetLastInputInfo, ReleaseCapture, SetCapture, LASTINPUTINFO, VK_LBUTTON,
};
use windows_sys::Win32::UI::Shell::SHQueryUserNotificationState;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::audio::Meter;
use super::clock::{self, Clock};
use super::dib::Dib;
use super::util::{self, wide};
use super::{popup, settings, sfx, store, theme, tray, trayicon, update};
use crate::activity::{Activity, Tool, ToolState};
use crate::config::{Behavior, Config, DanceTo, Display, Saved, Screen, FOCUS_MINUTES};
use crate::draw::Look;
use crate::looks;
use crate::music::Groove;
use crate::pace::{self, Need, Pacer};
use crate::pet::{Ledge, Pet, State, World};
use crate::raster::Canvas;
use crate::rng::Rng;
use crate::scene::{self, Scene};
use crate::sound::Sound;
use crate::sprite::{self, Sheet};
use crate::version;

pub const HOST_CLASS: &str = "DesktopPetsHost";
const PET_CLASS: &str = "DesktopPetsPet";

/// WM_COPYDATA tags: a hook event, or a second copy asking us to show Settings.
pub const COPY_HOOK: usize = 0x5045_5401;
pub const COPY_OPEN: usize = 0x5045_5402;

const TIMER_FRAME: usize = 1;
const TIMER_UPDATE: usize = 2;
const TIMER_NEWS: usize = 3;

/// Pets that only came out because a coding tool started working go back in
/// after this long with nothing to do.
const TOOL_PET_LINGER: f32 = 20.0;
/// No keyboard or mouse for this long (and no sound) means you've stepped away.
const AWAY_AFTER: f32 = 300.0;
/// A little cheer after this much steady work, in seconds.
const CHEER_AFTER: f32 = 25.0 * 60.0;
/// A window in the taskbar flashing for attention (not in windows-sys).
const HSHELL_FLASH: usize = 0x8006;
/// The pets look up at a flashing app at most this often, in seconds.
const NOTICE_EVERY: f32 = 20.0;
/// A game of tag ends after this many turns of being "it", or this long.
const TAG_SWAPS: u32 = 4;
const TAG_SECS: f32 = 14.0;

// menu command ids
const CMD_PET: usize = 1000;
/// Each coding tool gets a block of 100 ids: the base is "Nobody", then one per pet.
const CMD_TOOL: usize = 1100;
const CMD_TOOL_STEP: usize = 100;
const CMD_TREAT: usize = 2000;
const CMD_PAUSE: usize = 2001;
const CMD_SETTINGS: usize = 2002;
const CMD_UPDATE: usize = 2003;
const CMD_QUIT: usize = 2004;
const CMD_CALL: usize = 2005;
const CMD_PLAY: usize = 2006;
const CMD_MUTE: usize = 2007;
const CMD_FOCUS: usize = 2008;
/// Main screen, every screen, then each screen from the left.
const CMD_SCREEN: usize = 2100;
/// After a focus session the pets celebrate for this long, in seconds.
const FOCUS_CHEER: f64 = 5.0;

#[derive(Clone, PartialEq)]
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

#[derive(Clone, Copy, PartialEq)]
pub enum Balloon {
    None,
    Update,
    Break,
}

/// The floor a pet walks on: the work area of its monitor.
#[derive(Clone, Copy, PartialEq)]
struct Floor {
    left: f32,
    right: f32,
    /// Screen y of the top of the taskbar (or the bottom of the screen when
    /// the taskbar is elsewhere or hidden).
    y: f32,
    scale: f32,
}

pub struct PetWin {
    hwnd: HWND,
    pub pet: Pet,
    pub sheet: usize,
    canvas: Canvas,
    dib: Dib,
    key: u64,
    pos: (i32, i32),
    size: (i32, i32),
    floor: Floor,
    /// Came out for a coding tool and isn't one of your chosen pets.
    from_tool: bool,
    idle_for: f32,
    press: Option<POINT>,
    dragging: bool,
}

pub struct App {
    pub host: HWND,
    pub instance: HINSTANCE,
    pub icon: HICON,
    /// Each pet as you've dressed it up, in the order the menus show them.
    pub sheets: Vec<Sheet>,
    /// The same pets as they were drawn, to dress up again from.
    plain: Vec<Sheet>,
    outfits: Sheet,
    pub fx: Sheet,
    pub cfg: Config,
    pub saved: Saved,
    pub pets: Vec<PetWin>,
    pub activity: Activity,
    pub update: UpdateState,
    pub dark: bool,
    pub paused: bool,
    pub settings: Option<settings::Settings>,
    /// the "new version" card above the clock
    pub popup: Option<popup::Popup>,
    /// a release to tell you about once you're not in a game or a slideshow
    popup_due: Option<String>,
    /// the card has been shown since the app started
    popup_shown: bool,
    hidden: bool,
    start: Instant,
    /// when to draw the next frame
    pace: Pacer,
    /// refresh rate of the screen the pets are on
    hz: f32,
    /// battery saver is on
    saver: bool,
    /// menus open, windows being moved: our message loop isn't running, so
    /// a plain timer keeps the pets going meanwhile
    modal: u32,
    cursor: POINT,
    slow_t: f32,
    save_t: f32,
    break_t: f32,
    balloon: Balloon,
    taskbar_created: u32,
    rng: Rng,
    meter: Meter,
    groove: Groove,
    sfx: sfx::Player,
    /// seconds since the speakers last played something
    quiet_t: f32,
    /// you've stepped away from the computer
    away: bool,
    /// seconds of steady work since the last cheer
    active_t: f32,
    /// the message Explorer sends about taskbar buttons
    shell_msg: u32,
    /// the moving picture in the notification area
    tray_icon: trayicon::TrayIcon,
    /// seconds until the pets may look up at a flashing app again
    notice_t: f32,
    /// What kind of app you're using, looked at every slow tick.
    scene: Scene,
    /// The window you're using, for the pets to climb on: left, top, right.
    front: Option<(i32, i32, i32)>,
    /// the left mouse button was down last frame
    mouse_down: bool,
    /// the hour the bell last rang for
    chimed: Option<u16>,
    /// two pets about to start a game of tag, and how soon
    tag_soon: Option<(String, String, f32)>,
    tag: Option<Tag>,
    /// what the tray tooltip says right now
    tip_shown: String,
    /// when the focus session ends, in `now()` seconds
    focus_end: Option<f64>,
    /// the pets celebrate a finished session until this time
    focus_cheer: f64,
}

/// A game of tag between two pets, found by their ids.
struct Tag {
    a: String,
    b: String,
    t: f32,
    /// time since the last swap, so the two don't swap back at once
    cool: f32,
    swaps: u32,
}

static mut APP: *mut App = null_mut();

/// The one App. Window procedures run on the UI thread only, and callers
/// never hold the reference across anything that runs a modal loop.
#[allow(static_mut_refs)]
pub fn app() -> Option<&'static mut App> {
    unsafe { APP.as_mut() }
}

fn config_path() -> std::path::PathBuf {
    util::data_dir().join("config.ini")
}

fn saved_path() -> std::path::PathBuf {
    util::data_dir().join("state.ini")
}

pub fn run() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        // the speaker meter that the dancing listens to is a COM object
        CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        let instance = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null());

        let icon = LoadImageW(instance, 1 as _, IMAGE_ICON, 0, 0, LR_DEFAULTSIZE | LR_SHARED) as HICON;
        register(instance, HOST_CLASS, Some(host_proc), icon);
        register(instance, PET_CLASS, Some(pet_proc), icon);
        settings::register(instance, icon);
        popup::register(instance);

        let sheets = sprite::load_built_in();
        let known: Vec<&str> = sheets.iter().map(|s| s.id.as_str()).collect();
        let cfg_text = std::fs::read_to_string(config_path()).unwrap_or_default();
        let cfg = Config::parse(&cfg_text, &known);
        if cfg_text.is_empty() {
            util::write_file(&config_path(), &cfg.to_text());
        }
        let saved_text = std::fs::read_to_string(saved_path()).unwrap_or_default();
        let mut saved = Saved::parse(&saved_text);
        // after an update, show what's new once; a fresh install just starts
        let show_news = !saved_text.is_empty() && saved.seen_version != env!("CARGO_PKG_VERSION");
        saved.seen_version = env!("CARGO_PKG_VERSION").to_string();

        let name = wide(HOST_CLASS);
        let title = wide("Taskbar Companions");
        let host = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            name.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );

        let msg = wide("TaskbarCreated");
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        let dark = theme::resolve(cfg.theme);
        let outfits = sprite::parse("outfits", sprite::OUTFITS).expect("outfits.pet is broken");
        let dressed = sheets.iter().map(|s| looks::dress(s, &cfg.look(&s.id), &outfits)).collect();
        let boxed = Box::new(App {
            host,
            instance,
            icon,
            sheets: dressed,
            plain: sheets,
            outfits,
            fx: sprite::load_effects(),
            cfg,
            saved,
            pets: Vec::new(),
            activity: Activity::default(),
            update: UpdateState::Idle,
            dark,
            paused: false,
            settings: None,
            hidden: false,
            start: Instant::now(),
            pace: Pacer::new(Instant::now()),
            hz: 60.0,
            saver: false,
            modal: 0,
            cursor: POINT { x: 0, y: 0 },
            slow_t: 10.0,
            save_t: 0.0,
            break_t: 0.0,
            balloon: Balloon::None,
            taskbar_created: RegisterWindowMessageW(msg.as_ptr()),
            rng: Rng::new(seed),
            meter: Meter::default(),
            groove: Groove::default(),
            sfx: sfx::Player::new(),
            quiet_t: 0.0,
            away: false,
            active_t: 0.0,
            shell_msg: 0,
            tray_icon: trayicon::TrayIcon::new(),
            notice_t: 0.0,
            scene: Scene::None,
            front: None,
            mouse_down: false,
            chimed: Some(util::local_time().0),
            tag_soon: None,
            tag: None,
            tip_shown: String::new(),
            focus_end: None,
            focus_cheer: 0.0,
            popup: None,
            popup_due: None,
            popup_shown: false,
        });
        APP = Box::into_raw(boxed);

        let a = app().unwrap();
        // to hear about apps flashing in the taskbar
        if RegisterShellHookWindow(host) != 0 {
            a.shell_msg = RegisterWindowMessageW(wide("SHELLHOOK").as_ptr());
        }
        theme::set_menu_mode(a.dark);
        tray::add(host, icon, &a.tip());
        a.sync_pets();
        clock::keep_timers_precise();
        a.check_screen();
        // the Microsoft Store keeps its copy up to date by itself
        if !store::packaged() {
            if a.cfg.check_updates {
                SetTimer(host, TIMER_UPDATE, 10_000, None);
            }
            // a setup left from an earlier update has finished by now
            std::thread::spawn(update::clear_downloads);
        }
        if show_news {
            a.save_state();
            SetTimer(host, TIMER_NEWS, 3_000, None);
        }

        // Our own loop rather than GetMessage, so a frame can be drawn at
        // the exact moment it's due instead of whenever a timer gets round
        // to it.
        let clock = Clock::new();
        let mut m: MSG = std::mem::zeroed();
        loop {
            while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if m.message == WM_QUIT {
                    return;
                }
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
            let Some(a) = app() else { return };
            a.frame_if_due();
            clock.wait_until(a.pace.due());
        }
    }
}

unsafe fn register(instance: HINSTANCE, class: &str, proc_: WNDPROC, icon: HICON) {
    let name = wide(class);
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: 0,
        lpfnWndProc: proc_,
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: instance,
        hIcon: icon,
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        hbrBackground: null_mut(),
        lpszMenuName: null(),
        lpszClassName: name.as_ptr(),
        hIconSm: icon,
    };
    RegisterClassExW(&wc);
}

fn floor_at(p: POINT, size: u32) -> Floor {
    unsafe {
        let mon = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(mon, &mut mi);
        let (mut dx, mut dy) = (96u32, 96u32);
        if GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) != 0 {
            dx = 96;
        }
        // whole pixels only, so the pixel art stays crisp at any display scale
        let scale = (size as f32 * dx as f32 / 96.0).round().max(1.0);
        let r = mi.rcWork;
        Floor { left: r.left as f32, right: r.right as f32, y: r.bottom as f32, scale }
    }
}

/// Every screen's work area, so the pets can be sent to one of them.
pub fn displays() -> Vec<Display> {
    unsafe extern "system" fn each(mon: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
        let out = &mut *(data as *mut Vec<Display>);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(mon, &mut mi) != 0 {
            let r = mi.rcWork;
            let main = mi.dwFlags & MONITORINFOF_PRIMARY != 0;
            out.push(Display { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top, main });
        }
        1
    }
    let mut out: Vec<Display> = Vec::new();
    unsafe { EnumDisplayMonitors(null_mut(), null(), Some(each), &mut out as *mut Vec<Display> as LPARAM) };
    out
}

impl App {
    pub fn now(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }

    /// A pet as it was drawn, before any dressing up.
    pub fn plain_sheet(&self, i: usize) -> &Sheet {
        &self.plain[i]
    }

    pub fn outfits(&self) -> &Sheet {
        &self.outfits
    }

    /// Apps that have played sound since they started, to pick which ones
    /// the pets dance to.
    pub fn heard_apps(&mut self) -> Vec<String> {
        self.meter.apps()
    }

    pub fn sheet_index(&self, id: &str) -> Option<usize> {
        self.sheets.iter().position(|s| s.id == id)
    }

    pub fn tip(&self) -> String {
        if self.paused {
            "Taskbar Companions (paused)".into()
        } else if let Some(min) = self.focus_minutes_left() {
            format!("Taskbar Companions: focusing, {min} min to go")
        } else if let UpdateState::Available { tag, .. } | UpdateState::DownloadFailed { tag, .. } = &self.update {
            format!("Taskbar Companions: {tag} is available")
        } else if let UpdateState::Downloading { tag, pct, .. } = &self.update {
            format!("Taskbar Companions: downloading {tag}, {pct}%")
        } else {
            let line = crate::pet::feelings(self.pets.iter().map(|p| (self.sheets[p.sheet].name.as_str(), p.pet.mood)));
            if line.is_empty() {
                "Taskbar Companions".into()
            } else {
                format!("Taskbar Companions: {line}")
            }
        }
    }

    /// Draws a frame if one is due.
    pub fn frame_if_due(&mut self) {
        let now = Instant::now();
        if self.pace.is_due(now) {
            let dt = self.pace.frame(now);
            self.tick(dt);
        }
    }

    /// A menu or a window move is about to hold up the message loop (or has
    /// finished). Frames run off a plain timer in the meantime.
    pub fn modal(&mut self, on: bool) {
        self.modal = if on { self.modal + 1 } else { self.modal.saturating_sub(1) };
        let ms = (self.pace.every().as_millis() as u32).max(10);
        unsafe {
            if self.modal > 0 {
                SetTimer(self.host, TIMER_FRAME, ms, None);
            } else {
                KillTimer(self.host, TIMER_FRAME);
            }
        }
    }

    /// Looks again at the screen's refresh rate and whether battery saver
    /// is on, which decide how often to draw.
    fn check_screen(&mut self) {
        let at = (self.pets.iter()).find(|p| p.pos.0 != i32::MIN).map(|p| POINT { x: p.pos.0, y: p.pos.1 }).unwrap_or(self.cursor);
        let dwm = clock::vblank();
        self.hz = clock::refresh_at(at).or(dwm.map(|d| d.1)).unwrap_or(60.0);
        // only line up with the compositor if it's running at this screen's rate
        self.pace.set_vblank(dwm.filter(|d| (d.1 - self.hz).abs() < 1.0).map(|d| d.0));
        self.saver = clock::saving_power();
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

    pub fn save_config(&self) {
        util::write_file(&config_path(), &self.cfg.to_text());
    }

    /// Dresses a pet up, or changes its name, and saves it.
    pub fn set_look(&mut self, id: &str, look: looks::Look) {
        let Some(idx) = self.sheet_index(id) else { return };
        let redraw = look.changes_picture(&self.cfg.look(id));
        let renamed = looks::tidy_name(&look.name) != looks::tidy_name(&self.cfg.look(id).name);
        self.cfg.set_look(id, look);
        self.save_config();
        if redraw || renamed {
            self.sheets[idx] = looks::dress(&self.plain[idx], &self.cfg.look(id), &self.outfits);
            let size = self.sheets[idx].size();
            let name = wide(&self.sheets[idx].name);
            for p in self.pets.iter_mut().filter(|p| p.sheet == idx) {
                p.pet.set_size(size);
                p.key = 0;
                unsafe { SetWindowTextW(p.hwnd, name.as_ptr()) };
            }
            self.tray_icon.forget();
        }
    }

    pub fn save_state(&mut self) {
        for p in &self.pets {
            self.saved.happiness.insert(p.pet.id.clone(), p.pet.happiness);
        }
        util::write_file(&saved_path(), &self.saved.to_text());
    }

    /// Which pet each coding tool is paired with.
    fn tool_pet(&self, tool: Tool) -> &str {
        self.cfg.tool_pet(tool)
    }

    fn tool_state_for(&self, id: &str, now: f64) -> ToolState {
        // during a focus session everyone gets to work with you
        if self.focus_end.is_some_and(|end| now < end) {
            return ToolState::Busy;
        }
        if now < self.focus_cheer {
            return ToolState::Done;
        }
        Tool::ALL.iter().filter(|&&t| self.tool_pet(t) == id).map(|&t| self.activity.state(t, now)).max().unwrap_or(ToolState::Idle)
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
        let ex = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | if self.cfg.ghost { WS_EX_TRANSPARENT } else { 0 };
        let class = wide(PET_CLASS);
        let title = wide(&sheet.name);
        let hwnd = unsafe {
            CreateWindowExW(ex, class.as_ptr(), title.as_ptr(), WS_POPUP, 0, 0, 1, 1, null_mut(), null_mut(), self.instance, null())
        };
        self.pets.push(PetWin {
            hwnd,
            pet,
            sheet: idx,
            canvas: Canvas::new(1, 1),
            dib: Dib::new(1, 1),
            key: 0,
            pos: (i32::MIN, 0),
            size: (0, 0),
            floor,
            from_tool,
            idle_for: 0.0,
            press: None,
            dragging: false,
        });
        let i = self.pets.len() - 1;
        self.render(i);
        if !self.hidden {
            unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
        }
    }

    /// The floor of the screen the `nth` pet belongs on.
    fn home_floor(&self, nth: usize) -> Floor {
        let (x, y) = self.cfg.screen.home(&displays(), nth).unwrap_or((0, 0));
        floor_at(POINT { x, y }, self.cfg.size)
    }

    /// Sends the pets to the screen picked in the settings. Pets already
    /// there stay where they are.
    pub fn set_screen(&mut self, screen: Screen) {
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
        unsafe { DestroyWindow(p.hwnd) };
    }

    /// Brings the pets on screen in line with the settings.
    pub fn sync_pets(&mut self) {
        let now = self.now();
        let mut i = 0;
        while i < self.pets.len() {
            let id = self.pets[i].pet.id.clone();
            let chosen = self.cfg.pets.contains(&id);
            let needed = self.tool_state_for(&id, now) != ToolState::Idle;
            if chosen {
                self.pets[i].from_tool = false;
            } else if needed {
                // still busy with a coding tool, it goes home once that's done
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
        let ghost = self.cfg.ghost;
        for p in &self.pets {
            unsafe {
                let ex = GetWindowLongPtrW(p.hwnd, GWL_EXSTYLE) as u32;
                let want = if ghost { ex | WS_EX_TRANSPARENT } else { ex & !WS_EX_TRANSPARENT };
                if want != ex {
                    SetWindowLongPtrW(p.hwnd, GWL_EXSTYLE, want as isize);
                }
            }
        }
        self.refresh_floors();
    }

    fn refresh_floors(&mut self) {
        let size = self.cfg.size;
        for p in &mut self.pets {
            if p.dragging {
                continue;
            }
            let at = POINT { x: p.pet.x as i32, y: p.floor.y as i32 - 1 };
            let f = floor_at(at, size);
            if f.scale != p.floor.scale {
                // keep the pet the same size relative to the new scale
                p.pet.y = p.pet.y / p.floor.scale * f.scale;
            }
            p.floor = f;
        }
    }

    pub fn set_dark(&mut self) {
        let dark = theme::resolve(self.cfg.theme);
        if dark != self.dark {
            self.dark = dark;
            theme::set_menu_mode(dark);
        }
        if let Some(s) = &self.settings {
            theme::set_title_bar(s.hwnd, dark);
            unsafe { InvalidateRect(s.hwnd, null(), 0) };
        }
    }

    fn set_hidden(&mut self, hidden: bool) {
        if hidden == self.hidden {
            return;
        }
        self.hidden = hidden;
        for p in &self.pets {
            unsafe { ShowWindow(p.hwnd, if hidden { SW_HIDE } else { SW_SHOWNOACTIVATE }) };
        }
    }

    // ---- the frame -----------------------------------------------------------

    /// The tray picture copies the first of your pets: walking when it walks,
    /// dancing when it dances, and fast asleep while the pets are paused or
    /// hidden.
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
        if let Some(icon) = self.tray_icon.update(&self.sheets, sheet, anim, t, now) {
            tray::set_icon(self.host, icon);
        }
    }

    fn tick(&mut self, dt: f32) {
        let now = self.now();

        let mut cursor = POINT { x: 0, y: 0 };
        unsafe { GetCursorPos(&mut cursor) };
        let moved = (((cursor.x - self.cursor.x).pow(2) + (cursor.y - self.cursor.y).pow(2)) as f32).sqrt();
        self.cursor = cursor;

        self.slow_t += dt;
        if self.slow_t >= 2.0 {
            self.slow_t = 0.0;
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
            self.pick_frame_rate();
            return;
        }

        let night = self.cfg.does(Behavior::NightNaps) && matches!(util::local_hour(), 23 | 0..=5);
        let winter = matches!(util::local_month(), 12 | 1 | 2);
        let (music, beat) = self.listen(dt);
        let wander = self.cfg.does(Behavior::Wander);
        let playful = self.cfg.does(Behavior::Play);
        let play_alone = self.cfg.does(Behavior::PlayAlone);
        let peek = self.cfg.does(Behavior::Peek);
        let taskbar = self.cfg.does(Behavior::Taskbar);
        let clicked = self.clicked_elsewhere(cursor);
        self.notice_t = (self.notice_t - dt).max(0.0);
        // only watched closely while someone is up there or on the way
        if self.pets.iter().any(|p| p.pet.state == State::Climb) {
            self.look_at_front_window();
        }
        for i in 0..self.pets.len() {
            let tool = self.tool_state_for(&self.pets[i].pet.id.clone(), now);
            let size = self.cfg.size;
            let p = &mut self.pets[i];
            if p.dragging {
                p.floor = floor_at(cursor, size);
                let at = (cursor.x as f32, p.floor.y - cursor.y as f32);
                p.pet.drag_to(at, dt);
            }
            let hovered = p.canvas.alpha_at(cursor.x - p.pos.0, cursor.y - p.pos.1) > 0;
            let ledge = self.front.and_then(|(l, t, r)| {
                let f = &p.floor;
                Ledge::of_window(l as f32, t as f32, r as f32, (f.left, f.right, f.y), f.scale)
            });
            // a pet you've kept out of the dancing doesn't hear the music
            let dances = self.cfg.looks.get(&p.pet.id).map_or(true, |l| l.dances);
            let (music, beat) = if dances { (music, beat) } else { (0.0, false) };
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
                music,
                beat,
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
            self.render(i);
        }
        if self.cfg.does(Behavior::Greet) {
            self.greetings();
        }
        self.play_tag(dt);
        self.break_reminder(dt);
        self.speak(now);
        self.pick_frame_rate();
    }

    fn pick_frame_rate(&mut self) {
        let every = pace::interval(self.hz, self.need(), self.saver);
        self.pace.set_every(every, Instant::now());
    }

    /// A fresh left click this frame that didn't land on a pet.
    fn clicked_elsewhere(&mut self, cursor: POINT) -> bool {
        let down = unsafe { GetAsyncKeyState(VK_LBUTTON as i32) } as u16 & 0x8000 != 0;
        let pressed = down && !self.mouse_down;
        self.mouse_down = down;
        pressed
            && !self.pets.iter().any(|p| p.dragging || p.press.is_some() || p.canvas.alpha_at(cursor.x - p.pos.0, cursor.y - p.pos.1) > 0)
    }

    /// Runs a game of tag: tells each pet where the other is, swaps who's
    /// "it" when they touch, and ends it after a few turns.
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
        if (xa - xb).abs() < 10.0 * s && g.cool > 0.8 {
            g.cool = 0.0;
            g.swaps += 1;
            self.pets[ia].pet.swap_tag();
            self.pets[ib].pet.swap_tag();
        }
        if let Some(g) = &self.tag {
            if g.swaps >= TAG_SWAPS || g.t >= TAG_SECS {
                self.end_tag();
            }
        }
    }

    /// Starts a game of tag between two pets on the same floor, if both
    /// are free to play. The one on the left is "it".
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

    /// Something in the taskbar is flashing for attention: a pet looks up.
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

    /// On the hour, one pet walks over toward the clock and rings a bell.
    fn ring_the_hour(&mut self) {
        let (hour, minute) = util::local_time();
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

    /// Everyone runs over to where the cursor is.
    pub fn call_over(&mut self) {
        let cx = self.cursor.x as f32;
        self.end_tag();
        for p in &mut self.pets {
            p.pet.come(cx);
        }
    }

    /// Two pets that share a floor play tag; otherwise everyone plays a game
    /// of their own.
    pub fn play_time(&mut self) {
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

    /// Plays what the pets want to say this frame, if sounds are on.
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

    /// A sample of the pet sounds at the chosen volume, for Settings.
    pub fn preview_sound(&mut self) {
        let now = self.now();
        let volume = self.cfg.volume();
        self.sfx.stop();
        // in the first pet's own voice
        let (kind, pitch) = self.pets.first().map(|p| (p.pet.voice_kind(), p.pet.voice())).unwrap_or_default();
        self.sfx.play(now, Sound::Hello, kind, pitch.max(0.85), volume, 7);
    }

    /// How loud the speakers are and whether this frame is on a beat, when
    /// the pets are allowed to dance.
    fn listen(&mut self, dt: f32) -> (f32, bool) {
        if !self.cfg.does(Behavior::Dance) {
            self.meter.close();
            self.groove.reset();
            self.quiet_t += dt;
            return (0.0, false);
        }
        let only = (self.cfg.dance_to == DanceTo::Picked).then_some(self.cfg.dance_apps.as_slice());
        let mut peak = self.meter.peak(dt, only);
        if only.is_none() && self.sfx.busy(self.now()) {
            // that's the pets themselves, not music
            peak = 0.0;
        }
        let (level, beat) = self.groove.feed(peak, dt);
        if level > 0.0 {
            self.quiet_t = 0.0;
        } else {
            self.quiet_t += dt;
        }
        (level, beat)
    }

    /// Notices when you step away from the computer and when you come back,
    /// and cheers you on after a long stretch of work.
    fn companion(&mut self) {
        let idle = unsafe {
            let mut li = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
            if GetLastInputInfo(&mut li) == 0 {
                return;
            }
            GetTickCount().wrapping_sub(li.dwTime) as f32 / 1000.0
        };
        if self.paused || self.hidden {
            return;
        }
        // watching a film isn't being away, so wait until it's quiet too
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

    /// Every couple of seconds: fullscreen apps, tool pets, taskbar moves.
    /// Works out what kind of app is in front so the pets can join in. Only
    /// the app's file name and window title are looked at, and only kept until
    /// the next look.
    fn look_at_apps(&mut self) {
        if !self.cfg.does(Behavior::Apps) {
            self.scene = Scene::None;
            return;
        }
        // the desktop, the taskbar and our own windows keep what was there
        if let Some((path, title)) = util::foreground_app() {
            self.scene = scene::classify(&path, &title);
        }
    }

    fn look_at_front_window(&mut self) {
        if !self.cfg.does(Behavior::Climb) {
            self.front = None;
        } else if let Some(front) = util::front_window() {
            self.front = front;
        }
    }

    fn slow_tick(&mut self, now: f64) {
        self.check_screen();
        if self.focus_end.is_some_and(|end| now >= end) {
            self.end_focus(true);
        }
        self.look_at_front_window();
        // moods change slowly, so the tooltip only needs a look now and then
        let tip = self.tip();
        if tip != self.tip_shown {
            tray::set_tip(self.host, &tip);
            self.tip_shown = tip;
        }
        let mut busy = false;
        if self.cfg.hide_in_fullscreen {
            let mut state = 0;
            unsafe { SHQueryUserNotificationState(&mut state) };
            // QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE
            busy = matches!(state, 2..=4);
        }
        self.set_hidden(busy);
        if !busy {
            self.show_update_popup();
        }
        self.look_at_apps();
        self.companion();
        self.ring_the_hour();

        self.activity.prune(now);
        // coding tool pets come out when their tool gets busy and go back in
        // a little while after it's done
        for tool in Tool::ALL {
            let id = self.tool_pet(tool).to_string();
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
        for p in &self.pets {
            unsafe { SetWindowPos(p.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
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
        tray::balloon(self.host, "Time for a short break", &text);
        self.balloon = Balloon::Break;
    }

    /// Draws a pet and moves its window. Skips the drawing when nothing that
    /// shows has changed, which is most frames for a sleeping pet.
    fn render(&mut self, i: usize) {
        let p = &mut self.pets[i];
        let look = Look::new(&self.sheets[p.sheet], &self.fx, p.pet.pose(), &p.pet.fx, p.floor.scale);
        let (w, h) = (look.w, look.h);
        let key = look.key();
        let (x, y) = look.origin(p.floor.y);

        if key != p.key || (w, h) != p.size {
            p.key = key;
            let c = &mut p.canvas;
            look.paint(c);
            p.dib.fit(w, h);
            p.dib.load(c);
            p.size = (w, h);
            p.pos = (x, y);
            let dst = POINT { x, y };
            let size = SIZE { cx: w, cy: h };
            let src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: 1 };
            unsafe { UpdateLayeredWindow(p.hwnd, null_mut(), &dst, &size, p.dib.dc, &src, 0, &blend, ULW_ALPHA) };
        } else if (x, y) != p.pos {
            p.pos = (x, y);
            unsafe { SetWindowPos(p.hwnd, null_mut(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
        }
    }

    // ---- things you do --------------------------------------------------------

    pub fn give_treats(&mut self) {
        for p in &mut self.pets {
            let s = p.floor.scale;
            p.pet.treat(s);
        }
    }

    pub fn toggle_pet(&mut self, id: &str) {
        if let Some(i) = self.cfg.pets.iter().position(|p| p == id) {
            self.cfg.pets.remove(i);
        } else {
            self.cfg.pets.push(id.to_string());
        }
        self.save_config();
        self.sync_pets();
    }

    pub fn set_tool_pet(&mut self, tool: Tool, id: &str) {
        self.cfg.tool_pets[tool.index()] = id.to_string();
        self.save_config();
        self.sync_pets();
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        tray::set_tip(self.host, &self.tip());
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.cfg.sounds = !muted;
        self.save_config();
        if muted {
            self.sfx.stop();
        } else {
            self.preview_sound();
        }
    }

    /// Whole minutes left in the focus session, rounded up.
    pub fn focus_minutes_left(&self) -> Option<u32> {
        let left = self.focus_end? - self.now();
        Some((left / 60.0).ceil().max(1.0) as u32)
    }

    pub fn start_focus(&mut self) {
        self.focus_end = Some(self.now() + FOCUS_MINUTES * 60.0);
        self.focus_cheer = 0.0;
        self.sfx.stop();
        tray::set_tip(self.host, &self.tip());
    }

    /// Ends the session early, or `finished` when the time is up.
    pub fn end_focus(&mut self, finished: bool) {
        if self.focus_end.take().is_none() {
            return;
        }
        if finished {
            self.focus_cheer = self.now() + FOCUS_CHEER;
            tray::balloon(self.host, "Focus session done", "25 minutes, nicely done. Have a stretch before the next one.");
            self.balloon = Balloon::Break;
        }
        tray::set_tip(self.host, &self.tip());
    }

    pub fn check_updates_now(&mut self) {
        if store::packaged() {
            return;
        }
        if matches!(self.update, UpdateState::Checking | UpdateState::Downloading { .. } | UpdateState::Installing { .. }) {
            return;
        }
        self.update = UpdateState::Checking;
        update::check(self.host);
    }

    fn show_update_popup(&mut self) {
        let Some(tag) = self.popup_due.take() else { return };
        // it may have started downloading from Settings in the meantime
        if !matches!(self.update, UpdateState::Available { .. }) {
            return;
        }
        self.popup_shown = true;
        if !popup::open(self, &tag) {
            tray::balloon(
                self.host,
                &format!("Taskbar Companions {tag} is out"),
                "Click here to update now. Your pets and settings stay as they are.",
            );
            self.balloon = Balloon::Update;
        }
    }

    /// Downloads the newer release, checks it and installs it. The pets and
    /// settings stay where they are, in the user's own folder.
    pub fn start_update(&mut self) {
        let (UpdateState::Available { tag, url } | UpdateState::DownloadFailed { tag, url }) = &self.update else { return };
        let (tag, url) = (tag.clone(), url.clone());
        popup::close(self);
        update::download(self.host, &tag);
        self.update = UpdateState::Downloading { tag, url, pct: 0 };
        self.update_changed();
    }

    /// The release page, for reading the notes or downloading by hand.
    pub fn open_release(&self) {
        match &self.update {
            UpdateState::Available { url, .. } | UpdateState::Downloading { url, .. } | UpdateState::DownloadFailed { url, .. } => {
                util::open_url(&update::safe_url(url))
            }
            _ => util::open_url(&format!("{}/latest", update::RELEASES)),
        }
    }

    fn update_changed(&self) {
        tray::set_tip(self.host, &self.tip());
        if let Some(s) = &self.settings {
            unsafe { InvalidateRect(s.hwnd, null(), 0) };
        }
    }

    fn got_update(&mut self, outcome: update::Outcome) {
        use update::Outcome;
        let downloading = match &self.update {
            UpdateState::Downloading { tag, url, .. } => Some((tag.clone(), url.clone())),
            _ => None,
        };
        match (outcome, downloading) {
            (Outcome::Latest { tag, url }, _) if version::is_newer(&tag, env!("CARGO_PKG_VERSION")) => {
                if self.saved.announced != tag {
                    self.saved.announced = tag.clone();
                    self.save_state();
                }
                // once each time the app starts, so a "Later" doesn't mean never
                if !self.popup_shown {
                    self.popup_due = Some(tag.clone());
                }
                self.update = UpdateState::Available { tag, url };
            }
            (Outcome::Latest { .. }, _) => self.update = UpdateState::UpToDate,
            (Outcome::Failed, _) => self.update = UpdateState::Failed,
            (Outcome::Progress(pct), Some((tag, url))) => self.update = UpdateState::Downloading { tag, url, pct },
            (Outcome::DownloadFailed, Some((tag, url))) => self.update = UpdateState::DownloadFailed { tag, url },
            (Outcome::Ready(path), Some((tag, url))) => {
                if update::install(&path, util::autostart_enabled()) {
                    // the setup waits for this copy to close, then opens the new one
                    self.update = UpdateState::Installing { tag };
                    self.update_changed();
                    self.quit();
                    return;
                }
                self.update = UpdateState::DownloadFailed { tag, url };
            }
            // progress from a download that's no longer wanted
            _ => {}
        }
        self.update_changed();
    }

    fn quit(&mut self) {
        self.sfx.stop();
        if self.shell_msg != 0 {
            unsafe { DeregisterShellHookWindow(self.host) };
        }
        self.save_state();
        tray::remove(self.host);
        self.tray_icon.free();
        if let Some(s) = &self.settings {
            unsafe { DestroyWindow(s.hwnd) };
        }
        unsafe { PostQuitMessage(0) };
    }
}

// ---- the tray menu ----------------------------------------------------------

fn first_sentence(bio: &str) -> &str {
    match bio.find(". ") {
        Some(i) => &bio[..=i],
        None => bio,
    }
}

unsafe fn append(menu: HMENU, flags: u32, id: usize, text: &str) {
    let t = wide(text);
    AppendMenuW(menu, flags, id, t.as_ptr());
}

/// Shows the menu at the cursor and acts on the choice. The App reference is
/// dropped while the menu is open, since the frame timer keeps running.
pub fn show_menu() {
    let menu;
    let host;
    unsafe {
        let Some(a) = app() else { return };
        host = a.host;
        menu = CreatePopupMenu();
        append(menu, MF_STRING | MF_DISABLED, 0, "Taskbar Companions");
        append(menu, MF_SEPARATOR, 0, "");

        let pets = CreatePopupMenu();
        for (i, s) in a.sheets.iter().enumerate() {
            let on = a.cfg.pets.contains(&s.id);
            append(pets, MF_STRING | if on { MF_CHECKED } else { 0 }, CMD_PET + i, &format!("{}\t{}", s.name, first_sentence(&s.bio)));
        }
        AppendMenuW(menu, MF_POPUP, pets as usize, wide("Pets").as_ptr());

        let buddies = CreatePopupMenu();
        for tool in Tool::ALL {
            let base = CMD_TOOL + tool.index() * CMD_TOOL_STEP;
            let sub = CreatePopupMenu();
            let current = a.tool_pet(tool).to_string();
            append(sub, MF_STRING | if current.is_empty() { MF_CHECKED } else { 0 }, base, "Nobody");
            for (i, s) in a.sheets.iter().enumerate().take(CMD_TOOL_STEP - 1) {
                append(sub, MF_STRING | if current == s.id { MF_CHECKED } else { 0 }, base + 1 + i, &s.name);
            }
            AppendMenuW(buddies, MF_POPUP, sub as usize, wide(tool.label()).as_ptr());
        }
        AppendMenuW(menu, MF_POPUP, buddies as usize, wide("Coding buddies").as_ptr());

        // only worth asking with more than one screen plugged in
        let screens = displays().len();
        if screens > 1 {
            let sub = CreatePopupMenu();
            let tick = |s: Screen| if a.cfg.screen == s { MF_CHECKED } else { 0 };
            append(sub, MF_STRING | tick(Screen::Main), CMD_SCREEN, "Main screen");
            append(sub, MF_STRING | tick(Screen::Every), CMD_SCREEN + 1, "Spread them out");
            append(sub, MF_SEPARATOR, 0, "");
            for n in 0..screens {
                let name = match n {
                    0 => "Screen 1, on the left".to_string(),
                    n if n + 1 == screens => format!("Screen {}, on the right", n + 1),
                    n => format!("Screen {}", n + 1),
                };
                append(sub, MF_STRING | tick(Screen::Number(n)), CMD_SCREEN + 2 + n, &name);
            }
            AppendMenuW(menu, MF_POPUP, sub as usize, wide("Which screen").as_ptr());
        }

        append(menu, MF_SEPARATOR, 0, "");
        append(menu, MF_STRING, CMD_TREAT, "Give everyone a treat");
        let none = if a.pets.is_empty() || a.paused { MF_GRAYED } else { 0 };
        append(menu, MF_STRING | none, CMD_CALL, "Call them over");
        append(menu, MF_STRING | none, CMD_PLAY, "Play time");

        append(menu, MF_SEPARATOR, 0, "");
        match a.focus_minutes_left() {
            Some(min) => append(menu, MF_STRING, CMD_FOCUS, &format!("Stop focusing ({min} min left)")),
            None => append(menu, MF_STRING, CMD_FOCUS, "Focus for 25 minutes"),
        }
        append(menu, MF_STRING | if a.cfg.sounds { 0 } else { MF_CHECKED }, CMD_MUTE, "Mute sounds");
        append(menu, MF_STRING | if a.paused { MF_CHECKED } else { 0 }, CMD_PAUSE, "Pause");

        append(menu, MF_SEPARATOR, 0, "");
        append(menu, MF_STRING, CMD_SETTINGS, "Settings…");
        match &a.update {
            UpdateState::Available { tag, .. } | UpdateState::DownloadFailed { tag, .. } => {
                append(menu, MF_STRING, CMD_UPDATE, &format!("Update to {tag}"));
            }
            UpdateState::Downloading { tag, pct, .. } => {
                append(menu, MF_STRING | MF_GRAYED, CMD_UPDATE, &format!("Downloading {tag}… {pct}%"));
            }
            _ => {}
        }
        append(menu, MF_SEPARATOR, 0, "");
        append(menu, MF_STRING, CMD_QUIT, "Quit");
    }

    let cmd = unsafe {
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(host);
        if let Some(a) = app() {
            a.modal(true);
        }
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY, pt.x, pt.y, 0, host, null());
        if let Some(a) = app() {
            a.modal(false);
        }
        PostMessageW(host, WM_NULL, 0, 0);
        DestroyMenu(menu);
        cmd as usize
    };

    let Some(a) = app() else { return };
    match cmd {
        CMD_TREAT => a.give_treats(),
        CMD_CALL => a.call_over(),
        CMD_PLAY => a.play_time(),
        CMD_PAUSE => {
            let p = !a.paused;
            a.set_paused(p);
        }
        CMD_MUTE => {
            let muted = a.cfg.sounds;
            a.set_muted(muted);
        }
        CMD_FOCUS => {
            if a.focus_end.is_some() {
                a.end_focus(false);
            } else {
                a.start_focus();
            }
        }
        CMD_SETTINGS => settings::open(a),
        CMD_SCREEN => a.set_screen(Screen::Main),
        c if c == CMD_SCREEN + 1 => a.set_screen(Screen::Every),
        c if (CMD_SCREEN + 2..CMD_SCREEN + 2 + 16).contains(&c) => a.set_screen(Screen::Number(c - CMD_SCREEN - 2)),
        CMD_UPDATE => {
            settings::open_about(a);
            a.start_update();
        }
        CMD_QUIT => a.quit(),
        c if (CMD_PET..CMD_PET + a.sheets.len()).contains(&c) => {
            let id = a.sheets[c - CMD_PET].id.clone();
            a.toggle_pet(&id);
        }
        c if (CMD_TOOL..CMD_TOOL + Tool::ALL.len() * CMD_TOOL_STEP).contains(&c) => {
            let tool = Tool::ALL[(c - CMD_TOOL) / CMD_TOOL_STEP];
            let slot = (c - CMD_TOOL) % CMD_TOOL_STEP;
            let id = if slot == 0 { Some(String::new()) } else { a.sheets.get(slot - 1).map(|s| s.id.clone()) };
            if let Some(id) = id {
                a.set_tool_pet(tool, &id);
            }
        }
        _ => {}
    }
    if let Some(s) = &a.settings {
        unsafe { InvalidateRect(s.hwnd, null(), 0) };
    }
}

// ---- window procedures --------------------------------------------------------

fn parse_state(s: &str) -> Option<ToolState> {
    Some(match s {
        "idle" => ToolState::Idle,
        "done" => ToolState::Done,
        "busy" => ToolState::Busy,
        "waiting" => ToolState::Waiting,
        _ => return None,
    })
}

pub fn state_key(s: ToolState) -> &'static str {
    match s {
        ToolState::Idle => "idle",
        ToolState::Done => "done",
        ToolState::Busy => "busy",
        ToolState::Waiting => "waiting",
    }
}

unsafe extern "system" fn host_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let Some(a) = app() else { return DefWindowProcW(hwnd, msg, wp, lp) };
    match msg {
        WM_TIMER if wp == TIMER_FRAME => {
            a.frame_if_due();
            0
        }
        WM_TIMER if wp == TIMER_NEWS => {
            KillTimer(hwnd, TIMER_NEWS);
            settings::open_whats_new(a);
            0
        }
        WM_TIMER if wp == TIMER_UPDATE => {
            // once soon after starting, then once a day
            SetTimer(hwnd, TIMER_UPDATE, 24 * 60 * 60 * 1000, None);
            if a.cfg.check_updates {
                a.check_updates_now();
            }
            0
        }
        tray::MSG => {
            match util::loword(lp as usize) {
                // NIN_SELECT, NIN_KEYSELECT
                0x400 | 0x401 => settings::open(a),
                WM_CONTEXTMENU => show_menu(),
                // NIN_BALLOONUSERCLICK
                0x405 => {
                    if a.balloon == Balloon::Update {
                        settings::open_about(a);
                        a.start_update();
                    }
                    a.balloon = Balloon::None;
                }
                _ => {}
            }
            0
        }
        update::MSG => {
            let outcome = Box::from_raw(lp as *mut update::Outcome);
            a.got_update(*outcome);
            0
        }
        WM_COPYDATA => {
            let cds = &*(lp as *const COPYDATASTRUCT);
            if cds.dwData == COPY_OPEN {
                settings::open(a);
            } else if cds.dwData == COPY_HOOK && !cds.lpData.is_null() && cds.cbData < 4096 {
                let bytes = std::slice::from_raw_parts(cds.lpData as *const u8, cds.cbData as usize);
                let text = String::from_utf8_lossy(bytes);
                let mut parts = text.splitn(3, '\t');
                if let (Some(tool), Some(state)) = (parts.next().and_then(Tool::from_key), parts.next().and_then(parse_state)) {
                    let session = parts.next().unwrap_or("default");
                    let now = a.now();
                    a.activity.set(tool, session, state, now);
                    // don't wait for the slow tick to bring a tool pet out
                    a.slow_t = 2.0;
                }
            }
            1
        }
        WM_SETTINGCHANGE | WM_DISPLAYCHANGE => {
            a.set_dark();
            a.refresh_floors();
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        // the setup asks a running copy to close before it replaces it
        WM_CLOSE => {
            a.quit();
            0
        }
        WM_QUERYENDSESSION => 1,
        WM_ENDSESSION => {
            a.save_state();
            0
        }
        _ if msg == a.shell_msg && msg != 0 => {
            if wp == HSHELL_FLASH {
                a.app_flashed();
            }
            0
        }
        _ if msg == a.taskbar_created && msg != 0 => {
            // Explorer restarted; the icon has to be added again
            tray::add(hwnd, a.tray_icon.current().unwrap_or(a.icon), &a.tip());
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe extern "system" fn pet_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let Some(a) = app() else { return DefWindowProcW(hwnd, msg, wp, lp) };
    let Some(i) = a.pets.iter().position(|p| p.hwnd == hwnd) else { return DefWindowProcW(hwnd, msg, wp, lp) };
    let mut cur = POINT { x: 0, y: 0 };
    GetCursorPos(&mut cur);
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE as isize,
        WM_SETCURSOR => {
            SetCursor(LoadCursorW(null_mut(), IDC_HAND));
            1
        }
        WM_LBUTTONDOWN => {
            a.pets[i].press = Some(cur);
            SetCapture(hwnd);
            0
        }
        WM_MOUSEMOVE => {
            let p = &mut a.pets[i];
            if let Some(start) = p.press {
                if !p.dragging && (cur.x - start.x).abs() + (cur.y - start.y).abs() > 4 {
                    p.dragging = true;
                    let at = (start.x as f32, p.floor.y - start.y as f32);
                    p.pet.start_drag(at);
                }
            }
            0
        }
        WM_LBUTTONUP => {
            let size = a.cfg.size;
            let p = &mut a.pets[i];
            let (pressed, dragged) = (p.press.take().is_some(), p.dragging);
            p.dragging = false;
            if dragged {
                p.floor = floor_at(cur, size);
                p.pet.end_drag();
            } else if pressed {
                let s = p.floor.scale;
                p.pet.click(s);
            }
            ReleaseCapture();
            0
        }
        WM_CAPTURECHANGED => {
            let p = &mut a.pets[i];
            p.press = None;
            if p.dragging {
                p.dragging = false;
                p.pet.end_drag();
            }
            0
        }
        WM_RBUTTONUP => {
            show_menu();
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
