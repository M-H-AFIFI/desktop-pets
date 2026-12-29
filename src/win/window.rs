//! The app's own windows on Windows: Settings, the menu that opens from a pet
//! or the tray, and the card about a new version. What's in them is drawn by
//! `crate::ui`. This owns the windows themselves, passes on clicks and keys,
//! and does whatever was asked for.

use std::ptr::{null, null_mut};
use std::time::Instant;

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::app::{app, App};
use super::dib::Dib;
use super::letters::Fonts;
use super::theme;
use super::util::{self, wide};
use crate::config::{DanceTo, SIZE_MAX, SIZE_MIN};
use crate::hooks;
use crate::looks;
use crate::raster::Canvas;
use crate::rng::Rng;
use crate::ui::kit::{Area, Font};
use crate::ui::pages::{general, sound};
use crate::ui::{self, menu, Again, Hit, State, Tab};

const FRAMED: &str = "DesktopPetsSettings";
const BARE: &str = "DesktopPetsCard";
pub const REPO: &str = "https://github.com/M-H-AFIFI/desktop-pets";

/// Not in windows-sys under this name.
const WM_MOUSELEAVE: u32 = 0x02A3;
const TIMER: usize = 1;
/// How long the menu and the card take to come in, in seconds.
const ARRIVE: f32 = 0.16;
const SETTINGS: u32 = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Settings,
    Menu,
    Card,
}

pub struct Window {
    pub hwnd: HWND,
    kind: Kind,
    pub state: State,
    /// The version the card is about.
    tag: String,
    canvas: Canvas,
    dib: Dib,
    /// Screen pixels to one of ours.
    k: f32,
    fonts: Fonts,
    hits: Vec<(Area, Hit)>,
    /// How soon it wants drawing again, in ms.
    every: u32,
    born: Instant,
    last: Instant,
    /// Where it comes to rest. The menu and the card slide up to it.
    home: (i32, i32),
    /// Fully faded in.
    settled: bool,
    /// In front of the pets, which stay on top of everything else.
    raised: bool,
    /// The size slider is being dragged.
    sliding: bool,
    ticks: u32,
}

pub fn register(instance: HINSTANCE, icon: HICON) {
    for (class, style, icon) in [(FRAMED, 0, icon), (BARE, CS_DROPSHADOW, null_mut())] {
        let name = wide(class);
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW | style,
            lpfnWndProc: Some(proc_),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: icon,
            hCursor: unsafe { LoadCursorW(null_mut(), IDC_ARROW) },
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: name.as_ptr(),
            hIconSm: icon,
        };
        unsafe { RegisterClassExW(&wc) };
    }
}

/// The screen a point is on: its work area and scaling.
fn screen_at(p: POINT, or: MONITOR_FROM_FLAGS) -> (RECT, u32) {
    unsafe {
        let mon = MonitorFromPoint(p, or);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(mon, &mut mi);
        let (mut dpi, mut dy) = (96, 96);
        if GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dpi, &mut dy) != 0 {
            dpi = 96;
        }
        (mi.rcWork, dpi)
    }
}

fn cursor() -> POINT {
    let mut p = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut p) };
    p
}

// ---- opening -------------------------------------------------------------------

/// Opens Settings, on `tab` if there is one. An open window comes to the front.
pub fn open(a: &mut App, tab: Option<Tab>) {
    close(a, Kind::Menu);
    if a.settings.is_none() {
        // it may have been switched in Task Manager since we last looked
        if super::store::packaged() {
            super::store::refresh();
        }
        a.autostart = util::autostart_enabled();
        a.wake_everyone();
        let dress = a.sheets.iter().position(|s| a.cfg.pets.contains(&s.id)).unwrap_or(0);
        a.settings = Window::settings(a, tab.unwrap_or(Tab::Pets), dress);
    } else if let Some(tab) = tab {
        finish_typing(a);
        if let Some(w) = &mut a.settings {
            w.state.go(tab);
            w.touch();
        }
    }
    if tab == Some(Tab::Sound) {
        refresh_heard(a);
    }
    if let Some(w) = &a.settings {
        unsafe {
            ShowWindow(w.hwnd, if IsIconic(w.hwnd) != 0 { SW_RESTORE } else { SW_SHOW });
            SetForegroundWindow(w.hwnd);
        }
    }
}

/// Opens the menu at the cursor. `about` is the pet that was clicked.
pub fn open_menu(a: &mut App, about: Option<usize>) {
    close(a, Kind::Menu);
    let at = cursor();
    let (wa, dpi) = screen_at(at, MONITOR_DEFAULTTONEAREST);
    let k = dpi as f32 / 96.0;
    let (w, h) = ((menu::W * k).round() as i32, (menu::height(&a.facts(), about) * k).round() as i32);
    let gap = (6.0 * k) as i32;
    // above the cursor, or below it when there's no room
    let x = (at.x - (34.0 * k) as i32).clamp(wa.left + gap, (wa.right - w - gap).max(wa.left + gap));
    let above = at.y.min(wa.bottom) - h - gap;
    let y = if above >= wa.top { above } else { (at.y + gap).min(wa.bottom - h - gap).max(wa.top) };
    a.menu = Window::bare(a, Kind::Menu, (x, y, w, h), k, about, "");
    if let Some(m) = &a.menu {
        unsafe {
            ShowWindow(m.hwnd, SW_SHOW);
            // so that clicking anywhere else puts it away
            SetForegroundWindow(m.hwnd);
        }
    }
}

/// Shows the card about version `tag`. False if there's no window to be had,
/// so the caller can say it another way.
pub fn open_card(a: &mut App, tag: &str) -> bool {
    close(a, Kind::Card);
    // the corner with the clock, on the main screen
    let (wa, dpi) = screen_at(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
    let k = dpi as f32 / 96.0;
    let (w, h) = ((menu::CARD.0 * k).round() as i32, (menu::CARD.1 * k).round() as i32);
    let gap = (12.0 * k) as i32;
    a.card = Window::bare(a, Kind::Card, (wa.right - w - gap, wa.bottom - h - gap, w, h), k, None, tag);
    if let Some(c) = &a.card {
        unsafe { ShowWindow(c.hwnd, SW_SHOWNOACTIVATE) };
    }
    a.card.is_some()
}

pub fn close(a: &mut App, kind: Kind) {
    if kind == Kind::Settings {
        finish_typing(a);
    }
    // out of its slot first, so the messages about closing find nobody home
    if let Some(w) = slot(a, kind).take() {
        unsafe { DestroyWindow(w.hwnd) };
    }
}

fn slot(a: &mut App, kind: Kind) -> &mut Option<Window> {
    match kind {
        Kind::Settings => &mut a.settings,
        Kind::Menu => &mut a.menu,
        Kind::Card => &mut a.card,
    }
}

impl Window {
    fn new(hwnd: HWND, kind: Kind, state: State, k: f32, home: (i32, i32), tag: &str) -> Window {
        Window {
            hwnd,
            kind,
            state,
            tag: tag.to_string(),
            canvas: Canvas::new(1, 1),
            dib: Dib::new(1, 1),
            k,
            fonts: Fonts::new(k),
            hits: Vec::new(),
            every: 0,
            born: Instant::now(),
            last: Instant::now(),
            home,
            settled: kind == Kind::Settings,
            raised: false,
            sliding: false,
            ticks: 0,
        }
    }

    fn settings(a: &mut App, tab: Tab, dress: usize) -> Option<Window> {
        let (wa, dpi) = screen_at(cursor(), MONITOR_DEFAULTTONEAREST);
        unsafe {
            let mut edge = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            AdjustWindowRectExForDpi(&mut edge, SETTINGS, 0, 0, dpi);
            let (ew, eh) = (edge.right - edge.left, edge.bottom - edge.top);
            let (k, w, h) = fit((wa.right - wa.left - ew, wa.bottom - wa.top - eh), dpi);
            let (w, h) = (w + ew, h + eh);
            let x = wa.left + (wa.right - wa.left - w) / 2;
            let y = wa.top + (wa.bottom - wa.top - h) / 2;
            let (class, title) = (wide(FRAMED), wide("Taskbar Companions"));
            let hwnd = CreateWindowExW(0, class.as_ptr(), title.as_ptr(), SETTINGS, x, y, w, h, null_mut(), null_mut(), a.instance, null());
            if hwnd.is_null() {
                return None;
            }
            theme::set_title_bar(hwnd, a.dark);
            Some(Window::new(hwnd, Kind::Settings, State::new(tab, dress, a.seed()), k, (x, y), ""))
        }
    }

    /// A window without a frame, on top of everything.
    fn bare(a: &mut App, kind: Kind, (x, y, w, h): (i32, i32, i32, i32), k: f32, about: Option<usize>, tag: &str) -> Option<Window> {
        let quiet = if kind == Kind::Card { WS_EX_NOACTIVATE } else { 0 };
        let ex = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | quiet;
        unsafe {
            let (class, title) = (wide(BARE), wide("Taskbar Companions"));
            let hwnd =
                CreateWindowExW(ex, class.as_ptr(), title.as_ptr(), WS_POPUP, x, y, w, h, null_mut(), null_mut(), a.instance, null());
            if hwnd.is_null() {
                return None;
            }
            theme::round_corners(hwnd);
            SetLayeredWindowAttributes(hwnd, 0, if a.still { 255 } else { 0 }, LWA_ALPHA);
            let mut state = State::new(Tab::Pets, 0, a.seed());
            state.about = about;
            let mut w = Window::new(hwnd, kind, state, k, (x, y), tag);
            w.settled = a.still;
            Some(w)
        }
    }

    /// Asks for a new picture soon.
    pub fn touch(&self) {
        unsafe { InvalidateRect(self.hwnd, null(), 0) };
    }

    fn hit_at(&self, x: i32, y: i32) -> Option<Hit> {
        // what was added last sits on top, like a switch on a card
        self.hits.iter().rev().find(|(r, _)| r.holds(x, y)).map(|h| h.1)
    }

    /// The menu and the card fade in while they slide the last bit up.
    fn arrive(&mut self) {
        if self.settled {
            return;
        }
        let t = (self.born.elapsed().as_secs_f32() / ARRIVE).min(1.0);
        let eased = 1.0 - (1.0 - t).powi(3);
        let up = ((1.0 - eased) * 10.0 * self.k).round() as i32;
        unsafe {
            SetLayeredWindowAttributes(self.hwnd, 0, (eased * 255.0) as u8, LWA_ALPHA);
            SetWindowPos(self.hwnd, null_mut(), self.home.0, self.home.1 + up, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
        self.settled = t >= 1.0;
    }

    /// While you're using Settings the pets go behind it, so nobody sits
    /// down on a button. Afterwards it's an ordinary window again.
    fn find_level(&mut self) {
        let front = unsafe { GetForegroundWindow() };
        let up = front == self.hwnd;
        if self.kind != Kind::Settings || up == self.raised {
            return;
        }
        self.raised = up;
        let stay = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        unsafe {
            if up {
                SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, stay);
            } else {
                SetWindowPos(self.hwnd, HWND_NOTOPMOST, 0, 0, 0, 0, stay);
                // and behind whatever you went to instead
                SetWindowPos(self.hwnd, front, 0, 0, 0, 0, stay);
            }
        }
    }

    pub fn on_top(&self) -> bool {
        self.kind != Kind::Settings || self.raised
    }

    fn paint(&mut self, a: &App) {
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        unsafe { GetClientRect(self.hwnd, &mut r) };
        self.canvas.resize(r.right.max(1), r.bottom.max(1));
        let dt = self.last.elapsed().as_secs_f32();
        self.last = Instant::now();
        let facts = a.facts();
        let fonts = &self.fonts;
        let measure = |f: Font, s: &str| fonts.width(f, s);
        let (c, k, s) = (&mut self.canvas, self.k, &mut self.state);
        let done = match self.kind {
            Kind::Settings => ui::draw(c, k, dt, &facts, s, &measure),
            Kind::Menu => menu::draw(c, k, dt, &facts, s, &measure),
            Kind::Card => menu::draw_card(c, k, dt, &facts, s, &self.tag, &measure),
        };
        self.hits = done.hits;
        self.dib.fit(self.canvas.w, self.canvas.h);
        self.dib.load(&self.canvas);
        self.fonts.draw(self.dib.dc, &done.texts);
        let front = self.kind != Kind::Settings || unsafe { GetForegroundWindow() } == self.hwnd;
        // behind your work it only needs to look alive
        let least = if front { Again::Smoothly } else { Again::Gently };
        let again = if self.settled { done.again.min(least) } else { Again::Smoothly };
        if again.ms() != self.every {
            self.every = again.ms();
            unsafe { SetTimer(self.hwnd, TIMER, self.every, None) };
        }
        // what's under a resting cursor changes when the page moves
        let mut p = cursor();
        unsafe {
            if self.state.hover.is_some() && ScreenToClient(self.hwnd, &mut p) != 0 {
                self.state.hover = self.hit_at(p.x, p.y);
            }
        }
    }
}

/// How big Settings can be in this much room: its scaling, width and height
/// in screen pixels. It only gets smaller where a screen is tiny.
fn fit(room: (i32, i32), dpi: u32) -> (f32, i32, i32) {
    let k = (dpi as f32 / 96.0).min(room.0 as f32 / ui::W);
    (k, (ui::W * k).round() as i32, ((ui::H * k).round() as i32).min(room.1))
}

// ---- doing things ----------------------------------------------------------------

/// Does what was clicked in `kind`.
fn act(a: &mut App, kind: Kind, hit: Hit) {
    if hit != Hit::Rename {
        finish_typing(a);
    }
    // some clicks only change what the window shows
    if let Some(mut w) = slot(a, kind).take() {
        let done = kind == Kind::Settings && w.state.act(hit, &a.facts()) || matches!(hit, Hit::MenuPet(_)) && w.state.act(hit, &a.facts());
        let (tab, about) = (w.state.tab, w.state.about);
        *slot(a, kind) = Some(w);
        if done {
            if hit == Hit::Tab(Tab::Sound) {
                refresh_heard(a);
            }
            if tab == Tab::News {
                a.saw_news();
            }
            return;
        }
        if kind != Kind::Settings {
            // the switch for sounds can be flicked without losing the menu
            if hit != Hit::Sounds {
                close(a, kind);
            }
            from_menu(a, hit, about);
            return;
        }
    }
    match hit {
        Hit::Pet(i) => {
            let id = a.sheets[i].id.clone();
            a.toggle_pet(&id);
        }
        Hit::SurprisePet => a.surprise_pet(),
        Hit::Does(b) => {
            let on = !a.cfg.does(b);
            a.cfg.set_does(b, on);
            a.save_config();
        }
        Hit::Theme(t) => {
            a.cfg.theme = t;
            a.save_config();
            a.set_dark();
        }
        Hit::Autostart => {
            util::set_autostart(!util::autostart_enabled());
            a.autostart = util::autostart_enabled();
        }
        Hit::HideFullscreen => {
            a.cfg.hide_in_fullscreen = !a.cfg.hide_in_fullscreen;
            a.save_config();
        }
        Hit::Ghost => {
            a.cfg.ghost = !a.cfg.ghost;
            a.save_config();
            a.sync_pets();
        }
        Hit::Screen(screen) => a.set_screen(screen),
        Hit::Break(m) => {
            a.cfg.break_minutes = m;
            a.save_config();
        }
        Hit::Sounds => a.set_muted(a.cfg.sounds),
        Hit::Focus => a.toggle_focus(),
        Hit::Volume(i) => {
            a.cfg.sound_volume = i;
            a.cfg.sounds = true;
            a.save_config();
            a.preview_sound();
        }
        Hit::ToolPet(tool, step) => {
            // nobody, then every pet in turn
            let n = a.sheets.len() as i32 + 1;
            let now = a.sheet_index(a.cfg.tool_pet(tool)).map_or(0, |i| i as i32 + 1);
            let next = (now + step as i32).rem_euclid(n) as usize;
            let id = next.checked_sub(1).map_or(String::new(), |i| a.sheets[i].id.clone());
            a.set_tool_pet(tool, &id);
        }
        Hit::CopyHooks(tool) => {
            let exe = util::command_path();
            let text = hooks::setup(tool, &exe, &util::short_path(&exe));
            if let Some(w) = &mut a.settings {
                if util::copy_text(w.hwnd, &text) {
                    w.state.copied = Some((tool, 2.5));
                }
            }
        }
        Hit::Repo => util::open_url(REPO),
        Hit::Releases => util::open_url(&format!("{REPO}/releases")),
        Hit::ReleasePage => a.open_release(),
        Hit::GetUpdate | Hit::UpdateNow => a.start_update(),
        Hit::CheckNow => a.check_updates_now(),
        Hit::CheckUpdates => {
            a.cfg.check_updates = !a.cfg.check_updates;
            a.save_config();
        }
        Hit::Rename => {
            if let Some(w) = &mut a.settings {
                if w.state.typing.is_none() {
                    w.state.typing = Some(a.sheets[w.state.dress].name.clone());
                }
            }
        }
        Hit::Look(pick) => {
            let Some(i) = a.settings.as_ref().map(|w| w.state.dress) else { return };
            let id = a.sheets[i].id.clone();
            let mut look = a.cfg.look(&id);
            let mut rng = Rng::new(a.seed());
            pick.apply(&mut look, a.plain_sheet(i), &mut rng);
            a.set_look(&id, look);
        }
        Hit::KeepDiary => {
            a.cfg.stats = !a.cfg.stats;
            a.save_config();
        }
        Hit::ReallyStartOver => {
            let whose = a.settings.as_mut().and_then(|w| {
                w.state.sure = 0.0;
                w.state.diary
            });
            match whose {
                Some(i) => {
                    let id = a.sheets[i].id.clone();
                    a.stats.forget(&id);
                }
                None => a.stats.forget_all(),
            }
            a.save_state();
        }
        Hit::Season(d) => {
            a.cfg.season = d;
            a.season_changed();
        }
        Hit::SeasonAir => {
            a.cfg.season_air = !a.cfg.season_air;
            a.season_changed();
        }
        Hit::SeasonClothes => {
            a.cfg.season_clothes = !a.cfg.season_clothes;
            a.season_changed();
        }
        Hit::South => {
            a.cfg.south = !a.cfg.south;
            a.season_changed();
        }
        Hit::KeepTime => {
            a.cfg.keep_time = !a.cfg.keep_time;
            a.save_config();
        }
        Hit::DanceTo(d) => {
            a.cfg.dance_to = d;
            a.save_config();
            if d == DanceTo::Picked {
                refresh_heard(a);
            }
        }
        Hit::DanceApp(n) => {
            let heard = a.settings.as_ref().map(|w| w.state.heard.clone()).unwrap_or_default();
            let list = sound::dance_list(&a.facts(), &heard);
            if let Some(app) = list.get(n) {
                match a.cfg.dance_apps.iter().position(|x| x == app) {
                    Some(at) => {
                        a.cfg.dance_apps.remove(at);
                    }
                    None => a.cfg.dance_apps.push(app.clone()),
                }
                a.save_config();
            }
        }
        Hit::Start => {
            if let Some(w) = &mut a.settings {
                w.state.go(Tab::Pets);
            }
        }
        // the slider has its own way, and the rest belong to the menu
        _ => {}
    }
}

/// The menu and the card are gone by the time this does its work.
fn from_menu(a: &mut App, hit: Hit, about: Option<usize>) {
    // the same rule the menu goes by for who it's about
    let about = about.or_else(|| (a.pets.len() == 1).then(|| a.pets[0].sheet));
    match hit {
        Hit::Treat => a.give_treats(about),
        Hit::Play => a.play_time(about),
        Hit::Call => a.call_over(about),
        Hit::DressUp => {
            let who = about.or_else(|| a.pets.first().map(|p| p.sheet));
            open(a, Some(Tab::DressUp));
            if let (Some(i), Some(mut w)) = (who, a.settings.take()) {
                w.state.act(Hit::DressPet(i), &a.facts());
                a.settings = Some(w);
            }
        }
        Hit::SendHome => {
            if let Some(i) = about {
                let id = a.sheets[i].id.clone();
                a.send_home(&id);
            }
        }
        Hit::Focus => a.toggle_focus(),
        Hit::Sounds => a.set_muted(a.cfg.sounds),
        Hit::Pause => a.set_paused(!a.paused),
        Hit::Tab(t) => open(a, Some(t)),
        Hit::Settings => open(a, None),
        Hit::UpdateNow => {
            open(a, Some(Tab::About));
            a.start_update();
        }
        Hit::Quit => a.quit(),
        _ => {}
    }
}

fn refresh_heard(a: &mut App) {
    let heard = a.heard_apps();
    if let Some(w) = &mut a.settings {
        w.state.heard = heard;
    }
}

fn set_size(a: &mut App, size: u32) {
    let size = size.clamp(SIZE_MIN, SIZE_MAX);
    if a.cfg.size != size {
        a.cfg.size = size;
        a.save_config();
        a.sync_pets();
    }
}

/// Keeps the name being typed, if there is one.
pub fn finish_typing(a: &mut App) {
    let Some((i, typed)) = a.settings.as_mut().and_then(|w| w.state.typing.take().map(|t| (w.state.dress, t))) else { return };
    let name = looks::tidy_name(&typed);
    let id = a.sheets[i].id.clone();
    let mut look = a.cfg.look(&id);
    // its own name back again is the same as no name at all
    look.name = if name == a.plain_sheet(i).name { String::new() } else { name };
    a.set_look(&id, look);
}

// ---- keys ------------------------------------------------------------------------

/// A key in Settings or the menu. Says whether it meant anything.
fn key(a: &mut App, kind: Kind, vk: VIRTUAL_KEY) -> bool {
    let (shift, ctrl) = unsafe { (GetKeyState(VK_SHIFT as i32) < 0, GetKeyState(VK_CONTROL as i32) < 0) };
    let Some(w) = slot(a, kind) else { return false };
    let page = w.canvas.h as f32 / w.k - 180.0;
    let s = &mut w.state;
    let menu = kind == Kind::Menu;
    match vk {
        VK_ESCAPE => close(a, kind),
        VK_TAB if ctrl && !menu => {
            let all: Vec<Tab> = ui::TABS.iter().flat_map(|g| g.iter().copied()).collect();
            let i = all.iter().position(|&t| t == s.tab).unwrap_or(0);
            let n = all.len();
            let next = all[(i + if shift { n - 1 } else { 1 }) % n];
            act(a, kind, Hit::Tab(next));
        }
        VK_TAB => s.step_focus(&w.hits, shift),
        VK_UP | VK_DOWN if menu => s.step_focus(&w.hits, vk == VK_UP),
        VK_RETURN | VK_SPACE => match s.focus {
            Some(h) if h != Hit::Size => act(a, kind, h),
            _ => return false,
        },
        VK_LEFT | VK_RIGHT if s.focus == Some(Hit::Size) => {
            let size = a.cfg.size as i32 + if vk == VK_RIGHT { 1 } else { -1 };
            set_size(a, size.max(1) as u32);
        }
        VK_UP => s.scroll_by(-56.0),
        VK_DOWN => s.scroll_by(56.0),
        VK_PRIOR => s.scroll_by(-page),
        VK_NEXT => s.scroll_by(page),
        VK_HOME => s.scroll_by(-1e6),
        VK_END => s.scroll_by(1e6),
        _ => return false,
    }
    true
}

/// A letter for the name being typed.
fn letter(a: &mut App, c: u32) {
    if c == VK_RETURN as u32 {
        return finish_typing(a);
    }
    let Some(text) = a.settings.as_mut().and_then(|w| w.state.typing.as_mut()) else { return };
    if c == VK_BACK as u32 {
        text.pop();
    } else if let Some(ch) = char::from_u32(c).filter(|ch| !ch.is_control()) {
        if text.chars().count() < looks::NAME_MAX {
            text.push(ch);
        }
    }
}

unsafe extern "system" fn proc_(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let Some(a) = app() else { return DefWindowProcW(hwnd, msg, wp, lp) };
    let mine = |w: &Option<Window>| w.as_ref().is_some_and(|w| w.hwnd == hwnd);
    let kind = match (mine(&a.settings), mine(&a.menu), mine(&a.card)) {
        (true, _, _) => Kind::Settings,
        (_, true, _) => Kind::Menu,
        (_, _, true) => Kind::Card,
        // still being made, or already on its way out
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    };
    let (x, y) = (util::get_x(lp), util::get_y(lp));
    // it's in its slot, or we wouldn't have got this far
    macro_rules! w {
        () => {
            match slot(a, kind) {
                Some(w) => w,
                None => return 0,
            }
        };
    }
    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            if let Some(mut w) = slot(a, kind).take() {
                w.paint(a);
                BitBlt(dc, 0, 0, w.dib.w, w.dib.h, w.dib.dc, 0, 0, SRCCOPY);
                *slot(a, kind) = Some(w);
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_ERASEBKGND => 1,
        // dragging the window runs its own loop until you let go
        WM_ENTERSIZEMOVE | WM_EXITSIZEMOVE => {
            a.modal(msg == WM_ENTERSIZEMOVE);
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_TIMER => {
            // nothing to see while it's minimised
            if IsIconic(hwnd) != 0 {
                return 0;
            }
            let w = w!();
            w.arrive();
            w.find_level();
            w.ticks = w.ticks.wrapping_add(1);
            w.touch();
            let listing = w.state.tab == Tab::Sound && kind == Kind::Settings;
            // in case something new has started playing
            if listing && w.ticks % 128 == 0 && a.cfg.dance_to == DanceTo::Picked {
                refresh_heard(a);
            }
            0
        }
        // the menu goes away when you click somewhere else
        WM_ACTIVATE if kind == Kind::Menu && util::loword(wp) == WA_INACTIVE => {
            close(a, kind);
            0
        }
        WM_ACTIVATE => {
            // coming back to the front speeds the picture up again
            w!().touch();
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_MOUSEACTIVATE if kind == Kind::Card => MA_NOACTIVATE as LRESULT,
        WM_MOUSEWHEEL => {
            let notches = ((wp >> 16) & 0xffff) as u16 as i16 as f32 / 120.0;
            let w = w!();
            w.state.scroll_by(-notches * 84.0);
            w.touch();
            0
        }
        WM_MOUSEMOVE => {
            let w = w!();
            let at = (x as f32 / w.k, y as f32 / w.k);
            let fresh = w.state.cursor.0 < 0.0;
            w.state.cursor = at;
            if w.sliding {
                set_size(a, general::size_at(at.0));
                w!().touch();
                return 0;
            }
            let hover = w.hit_at(x, y);
            if hover != w.state.hover {
                w.state.hover = hover;
                w.touch();
            }
            if fresh {
                let mut t = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut t);
            }
            0
        }
        WM_MOUSELEAVE => {
            let w = w!();
            w.state.hover = None;
            w.state.cursor = (-1.0, -1.0);
            w.touch();
            0
        }
        WM_SETCURSOR if util::loword(lp as usize) == HTCLIENT => {
            let shape = match w!().state.hover {
                Some(Hit::Rename) => IDC_IBEAM,
                Some(_) => IDC_HAND,
                None => IDC_ARROW,
            };
            SetCursor(LoadCursorW(null_mut(), shape));
            1
        }
        WM_LBUTTONDOWN => {
            let w = w!();
            let hit = w.hit_at(x, y);
            w.state.cursor = (x as f32 / w.k, y as f32 / w.k);
            w.state.press(hit);
            w.sliding = hit == Some(Hit::Size);
            let to = w.state.cursor.0;
            w.touch();
            SetCapture(hwnd);
            if hit == Some(Hit::Size) {
                set_size(a, general::size_at(to));
            } else if hit != Some(Hit::Rename) {
                finish_typing(a);
            }
            0
        }
        WM_LBUTTONUP => {
            let w = w!();
            let pressed = w.state.let_go();
            let slid = std::mem::take(&mut w.sliding);
            let hit = w.hit_at(x, y);
            w.touch();
            ReleaseCapture();
            if let Some(h) = hit.filter(|h| Some(*h) == pressed && !slid) {
                act(a, kind, h);
            }
            0
        }
        WM_CAPTURECHANGED => {
            let w = w!();
            w.sliding = false;
            0
        }
        // while a name is being typed the letters themselves come as WM_CHAR
        WM_KEYDOWN if kind == Kind::Settings && w!().state.typing.is_some() => {
            if wp as u16 == VK_ESCAPE {
                w!().state.typing = None;
            }
            w!().touch();
            0
        }
        WM_CHAR if kind == Kind::Settings && w!().state.typing.is_some() => {
            letter(a, wp as u32);
            w!().touch();
            0
        }
        WM_KEYDOWN => {
            if !key(a, kind, wp as u16) {
                return DefWindowProcW(hwnd, msg, wp, lp);
            }
            w!().touch();
            0
        }
        WM_DPICHANGED => {
            let r = &*(lp as *const RECT);
            let at = POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 };
            let dpi = (wp >> 16) as u32 & 0xffff;
            let (wa, _) = screen_at(at, MONITOR_DEFAULTTONEAREST);
            let mut edge = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            AdjustWindowRectExForDpi(&mut edge, SETTINGS, 0, 0, dpi);
            let (ew, eh) = (edge.right - edge.left, edge.bottom - edge.top);
            let (k, cw, ch) = fit((wa.right - wa.left - ew, wa.bottom - wa.top - eh), dpi);
            let w = w!();
            w.k = k;
            w.fonts = Fonts::new(k);
            SetWindowPos(hwnd, null_mut(), r.left, r.top, cw + ew, ch + eh, SWP_NOZORDER | SWP_NOACTIVATE);
            w!().touch();
            0
        }
        WM_DESTROY => {
            finish_typing(a);
            *slot(a, kind) = None;
            if kind == Kind::Settings {
                a.rest_the_others();
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_fits_the_screen() {
        // plenty of room
        assert_eq!(fit((1900, 1000), 96), (1.0, 940, 668));
        assert_eq!(fit((2540, 1360), 144), (1.5, 1410, 1002));
        // a small laptop at 125 %
        let (k, w, h) = fit((1350, 690), 120);
        assert_eq!((k, w, h), (1.25, 1175, 690));
        // and at 150 %, where even the width is tight
        let (k, w, h) = fit((900, 700), 144);
        assert!(k < 1.0 && w == 900 && h <= 700, "{k} {w} {h}");
    }
}
