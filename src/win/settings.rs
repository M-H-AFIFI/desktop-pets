//! The Settings window. It's drawn by hand: shapes and pets go through the
//! same rasteriser as the pets, text goes through GDI on top. No common
//! controls means it looks the same in light and dark and costs almost
//! nothing when it's closed.
//!
//! Pages are listed down the left, the open one fills the rest. A page
//! that's taller than the window scrolls under its title, which stays put.

use std::ptr::{null, null_mut};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::app::{app, displays, App, UpdateState};
use super::dib::Dib;
use super::theme::{self, colorref, Palette};
use super::util::{self, wide};
use crate::activity::Tool;
use crate::config::{Behavior, DanceTo, Screen, Theme, BREAK_CHOICES, FOCUS_MINUTES, SIZE_MAX, SIZE_MIN};
use crate::hooks;
use crate::looks::{self, Outfit, Pattern};
use crate::raster::{mix, Canvas};
use crate::rng::Rng;
use crate::sprite::Sheet;

const CLASS: &str = "DesktopPetsSettings";
const REPO: &str = "https://github.com/M-H-AFIFI/desktop-pets";
const W: f32 = 900.0;
const H: f32 = 640.0;
/// width of the page list on the left
const SIDE: f32 = 216.0;
/// where a page starts, and how wide it is
const X: f32 = SIDE + 36.0;
const CW: f32 = W - X - 36.0;
/// the band at the top with the page's title; pages scroll underneath it
const HEAD: f32 = 96.0;
// lives in the Controls module, which we otherwise have no use for
const WM_MOUSELEAVE: u32 = 0x02A3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tab {
    Pets,
    Looks,
    Coding,
    Activities,
    General,
    About,
    /// "What's new", opened after an update and from the sidebar
    New,
}

const TABS: [Tab; 6] = [Tab::Pets, Tab::Looks, Tab::Coding, Tab::Activities, Tab::General, Tab::About];

impl Tab {
    fn name(self) -> &'static str {
        match self {
            Tab::Pets => "Pets",
            Tab::Looks => "Dress up",
            Tab::Coding => "Coding buddies",
            Tab::Activities => "Activities",
            Tab::General => "General",
            Tab::About => "About",
            Tab::New => "What's new",
        }
    }

    /// The little picture next to it in the sidebar, from fx.pet.
    fn icon(self) -> &'static str {
        match self {
            Tab::Pets => "heart",
            Tab::Looks => "flower",
            Tab::Coding => "notepad",
            Tab::Activities => "plane",
            Tab::General => "cup",
            Tab::About => "star",
            Tab::New => "sparkle",
        }
    }

    /// Pages with nothing moving on them only need a repaint now and then.
    fn is_still(self) -> bool {
        matches!(self, Tab::Activities | Tab::General)
    }
}

/// Which pets the Pets page shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Filter {
    All,
    Out,
    Home,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Hit {
    Tab(Tab),
    Pet(usize),
    Filter(Filter),
    Surprise,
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
    ToolPrev(Tool),
    ToolNext(Tool),
    CopyHooks(Tool),
    Repo,
    GetUpdate,
    ReleasePage,
    CheckNow,
    CheckUpdates,
    Releases,
    WhatsNew,
    GotIt,
    /// the update popup's two buttons
    UpdateNow,
    Later,
    LookPrev,
    LookNext,
    LookName,
    /// a coat, by its place in `looks::coats`
    LookCoat(usize),
    LookPattern(Pattern),
    LookOutfit(Outfit),
    /// the colour of what it's wearing, by its place in `looks::SWATCHES`
    LookColour(usize),
    LookDances,
    LookReset,
    DanceTo(DanceTo),
    /// an app in the dancing list, by its place in `dance_list`
    DanceApp(usize),
}

#[derive(Clone, Copy)]
pub(super) enum Font {
    Big,
    Title,
    Heading,
    Body,
    Small,
}

pub(super) struct Fonts([HFONT; 5]);

impl Fonts {
    pub(super) fn new(k: f32) -> Fonts {
        let make = |px: f32, weight: i32| unsafe {
            let face = wide("Segoe UI");
            // CLEARTYPE_QUALITY
            CreateFontW(-((px * k).round() as i32), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr())
        };
        Fonts([make(26.0, 600), make(22.0, 600), make(14.5, 600), make(13.5, 400), make(12.0, 400)])
    }

    pub(super) fn get(&self, f: Font) -> HFONT {
        self.0[f as usize]
    }
}

impl Drop for Fonts {
    fn drop(&mut self) {
        for f in self.0 {
            unsafe { DeleteObject(f) };
        }
    }
}

pub(super) struct Text {
    pub(super) r: RECT,
    pub(super) s: String,
    pub(super) font: Font,
    pub(super) color: u32,
    pub(super) flags: u32,
    /// text on a scrolled page is cut off where the title band starts
    pub(super) clip: Option<RECT>,
}

pub struct Settings {
    pub hwnd: HWND,
    dib: Dib,
    canvas: Canvas,
    dpi: u32,
    fonts: Fonts,
    tab: Tab,
    filter: Filter,
    /// how far down the page is scrolled, and how far it can go
    scroll: f32,
    max_scroll: f32,
    hits: Vec<(RECT, Hit)>,
    hover: Option<Hit>,
    pressed: Option<Hit>,
    sliding: bool,
    copied: Option<(Tool, Instant)>,
    t0: Instant,
    ticks: u32,
    rng: Rng,
    /// the pet on the Dress up page, and its new name while you type it
    dress: usize,
    typing: Option<String>,
    /// apps that have played sound, for the dancing list
    heard: Vec<String>,
}

impl Settings {
    fn go(&mut self, tab: Tab) {
        self.tab = tab;
        self.scroll = 0.0;
    }

    fn scroll_by(&mut self, dy: f32) {
        let v = (self.scroll + dy).clamp(0.0, self.max_scroll);
        if v != self.scroll {
            self.scroll = v;
            // whatever was under the cursor has moved
            self.hover = None;
            unsafe { InvalidateRect(self.hwnd, null(), 0) };
        }
    }
}

pub fn register(instance: HINSTANCE, icon: HICON) {
    let name = wide(CLASS);
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: CS_HREDRAW | CS_VREDRAW,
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

const STYLE: u32 = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;

/// Opens Settings on the "What's new" page.
pub fn open_whats_new(a: &mut App) {
    open(a);
    if let Some(s) = &mut a.settings {
        s.go(Tab::New);
        unsafe { InvalidateRect(s.hwnd, null(), 0) };
    }
}

/// Opens Settings on the About page, where an update shows its progress.
pub fn open_about(a: &mut App) {
    open(a);
    if let Some(s) = &mut a.settings {
        s.go(Tab::About);
        unsafe { InvalidateRect(s.hwnd, null(), 0) };
    }
}

pub fn open(a: &mut App) {
    unsafe {
        if let Some(s) = &a.settings {
            ShowWindow(s.hwnd, SW_RESTORE);
            SetForegroundWindow(s.hwnd);
            return;
        }
        // it may have been switched in Task Manager since we last looked
        if super::store::packaged() {
            super::store::refresh();
        }
        let mut cur = POINT { x: 0, y: 0 };
        GetCursorPos(&mut cur);
        let mon = MonitorFromPoint(cur, MONITOR_DEFAULTTONEAREST);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(mon, &mut mi);
        let (mut dpi, mut dy) = (96, 96);
        GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dpi, &mut dy);
        let k = dpi as f32 / 96.0;
        let mut r = RECT { left: 0, top: 0, right: (W * k) as i32, bottom: (H * k) as i32 };
        AdjustWindowRectExForDpi(&mut r, STYLE, 0, 0, dpi);
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let wa = mi.rcWork;
        let x = wa.left + (wa.right - wa.left - w) / 2;
        let y = wa.top + ((wa.bottom - wa.top - h) / 2).max(0);

        let class = wide(CLASS);
        let title = wide("Taskbar Companions");
        let hwnd = CreateWindowExW(0, class.as_ptr(), title.as_ptr(), STYLE, x, y, w, h, null_mut(), null_mut(), a.instance, null());
        if hwnd.is_null() {
            return;
        }
        theme::set_title_bar(hwnd, a.dark);
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
        a.settings = Some(Settings {
            hwnd,
            dib: Dib::new(1, 1),
            canvas: Canvas::new(1, 1),
            dpi: GetDpiForWindow(hwnd),
            fonts: Fonts::new(GetDpiForWindow(hwnd) as f32 / 96.0),
            tab: Tab::Pets,
            filter: Filter::All,
            scroll: 0.0,
            max_scroll: 0.0,
            hits: Vec::new(),
            hover: None,
            pressed: None,
            sliding: false,
            copied: None,
            t0: Instant::now(),
            ticks: 0,
            rng: Rng::new(seed),
            dress: a.sheets.iter().position(|s| a.cfg.pets.contains(&s.id)).unwrap_or(0),
            typing: None,
            heard: Vec::new(),
        });
        // repaint a few times a second so the pets move
        SetTimer(hwnd, 1, 120, None);
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
    }
}

// ---- drawing ------------------------------------------------------------------

pub(super) struct Ui<'a> {
    pub(super) c: &'a mut Canvas,
    pub(super) k: f32,
    pub(super) pal: Palette,
    pub(super) texts: Vec<Text>,
    pub(super) hits: Vec<(RECT, Hit)>,
    pub(super) hover: Option<Hit>,
    /// the visible band of a scrolling page, top to bottom; text and hits
    /// outside it are dropped
    pub(super) view: Option<(f32, f32)>,
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> RECT {
    RECT { left: x.round() as i32, top: y.round() as i32, right: (x + w).round() as i32, bottom: (y + h).round() as i32 }
}

impl Ui<'_> {
    pub(super) fn hit(&mut self, x: f32, y: f32, w: f32, h: f32, hit: Hit) -> bool {
        let (mut top, mut bottom) = (y, y + h);
        if let Some((v0, v1)) = self.view {
            top = top.max(v0);
            bottom = bottom.min(v1);
            if bottom <= top {
                return false;
            }
        }
        let k = self.k;
        self.hits.push((rect(x * k, top * k, w * k, (bottom - top) * k), hit));
        self.hover == Some(hit)
    }

    pub(super) fn text(&mut self, x: f32, y: f32, w: f32, h: f32, s: &str, font: Font, color: u32, flags: u32) {
        // DrawTextW can read through the pointer of an empty string, which
        // for an empty Vec is no real address at all
        if s.is_empty() {
            return;
        }
        let k = self.k;
        let clip = match self.view {
            Some((v0, v1)) if y + h <= v0 || y >= v1 => return,
            Some((v0, v1)) if y < v0 || y + h > v1 => Some(rect(0.0, v0 * k, 10_000.0, (v1 - v0) * k)),
            _ => None,
        };
        self.texts.push(Text { r: rect(x * k, y * k, w * k, h * k), s: s.to_string(), font, color, flags, clip });
    }

    pub(super) fn left(&mut self, x: f32, y: f32, w: f32, h: f32, s: &str, font: Font, color: u32) {
        self.text(x, y, w, h, s, font, color, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    pub(super) fn center(&mut self, x: f32, y: f32, w: f32, h: f32, s: &str, font: Font, color: u32) {
        self.text(x, y, w, h, s, font, color, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    pub(super) fn rrect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32) {
        let k = self.k;
        self.c.round_rect(x * k, y * k, w * k, h * k, r * k, color);
    }

    pub(super) fn stroke(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, t: f32, color: u32) {
        let k = self.k;
        self.c.round_rect_stroke(x * k, y * k, w * k, h * k, r * k, t * k, color);
    }

    /// A soft shadow under a card, `lift` px tall: a few faint layers, each
    /// a little wider and lower than the last.
    pub(super) fn shadow(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, lift: f32) {
        let c = self.pal.shadow;
        for i in 1..=3 {
            let s = i as f32 * lift / 3.0;
            self.rrect(x - s / 2.0, y + s, w + s, h, r + s / 2.0, c);
        }
    }

    pub(super) fn card(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let (surface, border) = (self.pal.surface, self.pal.border);
        self.shadow(x, y, w, h, 14.0, 2.5);
        self.rrect(x, y, w, h, 14.0, surface);
        self.stroke(x, y, w, h, 14.0, 1.0, border);
    }

    pub(super) fn divider(&mut self, x: f32, y: f32, w: f32) {
        let k = self.k;
        let c = self.pal.border;
        self.c.fill_rect((x * k) as i32, (y * k) as i32, (w * k) as i32, k.max(1.0) as i32, c);
    }

    pub(super) fn toggle(&mut self, x: f32, y: f32, on: bool, hit: Hit) {
        self.switch(x, y, 40.0, 22.0, on, hit);
    }

    /// An on/off switch `w` wide and `h` tall, its knob inset 3 px.
    pub(super) fn switch(&mut self, x: f32, y: f32, w: f32, h: f32, on: bool, hit: Hit) {
        let hover = self.hit(x - 6.0, y - 6.0, w + 12.0, h + 12.0, hit);
        let mut track = if on { self.pal.accent } else { self.pal.track };
        if hover {
            track = mix(track, self.pal.text, 0.08);
        }
        let r = h / 2.0;
        self.rrect(x, y, w, h, r, track);
        let kx = if on { x + w - r } else { x + r };
        let k = self.k;
        self.c.circle(kx * k, (y + r) * k, (r - 3.0) * k, 0xFFFFFFFF);
    }

    /// Pills in a row; `accent` styles the selected one in the accent colour.
    pub(super) fn segmented(&mut self, x: f32, y: f32, seg_w: f32, labels: &[&str], selected: usize, hits: &[Hit], accent: bool) {
        let n = labels.len() as f32;
        let h = 32.0;
        let (bg, surface, border, text, sub) = (self.pal.bg, self.pal.surface, self.pal.border, self.pal.text, self.pal.subtext);
        if accent {
            self.rrect(x, y, seg_w * n + 8.0, h + 4.0, 12.0, surface);
            self.stroke(x, y, seg_w * n + 8.0, h + 4.0, 12.0, 1.0, border);
        } else {
            self.rrect(x, y, seg_w * n + 8.0, h + 4.0, 10.0, mix(bg, text, 0.04));
        }
        for (i, label) in labels.iter().enumerate() {
            let sx = x + 4.0 + seg_w * i as f32;
            let hover = self.hit(sx, y + 2.0, seg_w, h, hits[i]);
            let color = if i == selected {
                if accent {
                    let a = self.pal.accent;
                    self.rrect(sx, y + 2.0, seg_w, h, 9.0, a);
                    self.pal.accent_text
                } else {
                    self.rrect(sx, y + 2.0, seg_w, h, 8.0, surface);
                    self.stroke(sx, y + 2.0, seg_w, h, 8.0, 1.0, border);
                    text
                }
            } else {
                if hover {
                    let c = mix(if accent { surface } else { bg }, text, 0.08);
                    self.rrect(sx, y + 2.0, seg_w, h, 8.0, c);
                }
                sub
            };
            let font = if accent { Font::Heading } else { Font::Body };
            self.center(sx, y + 2.0, seg_w, h, label, font, color);
        }
    }

    pub(super) fn button(&mut self, x: f32, y: f32, w: f32, label: &str, hit: Hit, primary: bool) {
        let hover = self.hit(x, y, w, 32.0, hit);
        let (fill, fg) = if primary { (self.pal.accent, self.pal.accent_text) } else { (self.pal.surface, self.pal.text) };
        let fill = if hover { mix(fill, self.pal.text, 0.07) } else { fill };
        self.rrect(x, y, w, 32.0, 9.0, fill);
        if !primary {
            let b = self.pal.border;
            self.stroke(x, y, w, 32.0, 9.0, 1.0, b);
        }
        self.center(x, y, w, 32.0, label, Font::Body, fg);
    }

    /// Accent-coloured text you can click.
    fn link(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str, hit: Hit) {
        let hover = self.hit(x, y, w, h, hit);
        let c = if hover { mix(self.pal.accent, self.pal.text, 0.25) } else { self.pal.accent };
        self.center(x, y, w, h, label, Font::Small, c);
    }

    pub(super) fn sprite(&mut self, f: &crate::sprite::Frame, palette: &[u32], cx: f32, bottom: f32, scale: f32, alpha: f32) {
        let k = self.k;
        let s = (scale * k).round().max(1.0);
        let left = (cx * k - f.w as f32 * s / 2.0).round();
        self.c.sprite(f, palette, left, (bottom * k).round(), s, 1.0, 1.0, false, alpha);
    }

    /// A pet standing on a little stage tinted with its own colour. It's
    /// clipped to the stage so a jump or a wave never spills out of it.
    fn stage(&mut self, sheet: &crate::sprite::Sheet, anim: &str, t: f32, at: (f32, f32, f32, f32), tint: f32, alpha: f32) {
        self.stage_at(sheet, anim, t, at, tint, alpha, 3.0);
    }

    #[allow(clippy::too_many_arguments)]
    fn stage_at(
        &mut self,
        sheet: &crate::sprite::Sheet,
        anim: &str,
        t: f32,
        (x, y, w, h): (f32, f32, f32, f32),
        tint: f32,
        alpha: f32,
        scale: f32,
    ) {
        let pal = self.pal;
        self.rrect(x, y, w, h, 11.0, mix(pal.surface, body_colour(sheet), tint));
        let k = self.k;
        let feet = y + h - 8.0;
        self.c.ellipse((x + w / 2.0) * k, (feet - 1.0) * k, 6.0 * scale * k, 0.85 * scale * k, pal.shadow | 0x1400_0000);
        let f = frame(sheet.anim(anim), t);
        let scale = (scale * k).round().max(1.0);
        let left = ((x + w / 2.0) * k - f.w as f32 * scale / 2.0).round();
        let mut clip = [(x * k).ceil() as i32, (y * k).ceil() as i32, ((x + w) * k) as i32, ((y + h) * k) as i32];
        // and to the visible part of the page
        if let Some((v0, v1)) = self.view {
            clip[1] = clip[1].max((v0 * k).ceil() as i32);
            clip[3] = clip[3].min((v1 * k) as i32);
        }
        if clip[3] > clip[1] {
            self.c.sprite_clipped(f, &sheet.palette, left, (feet * k).round(), scale, 1.0, 1.0, false, alpha, clip);
        }
    }

    /// A small heading over a group of cards; returns where the cards start.
    fn section(&mut self, y: f32, title: &str) -> f32 {
        let c = self.pal.subtext;
        self.left(X + 4.0, y, CW, 22.0, title, Font::Heading, c);
        y + 30.0
    }

    /// A row's label, with an optional line under it.
    fn row_text(&mut self, y: f32, h: f32, title: &str, sub: Option<&str>, width: f32) {
        let (text, subtext) = (self.pal.text, self.pal.subtext);
        match sub {
            Some(sub) => {
                self.left(X + 20.0, y + h / 2.0 - 20.0, width, 22.0, title, Font::Body, text);
                self.left(X + 20.0, y + h / 2.0 + 1.0, width, 20.0, sub, Font::Small, subtext);
            }
            None => self.left(X + 20.0, y, width, h, title, Font::Body, text),
        }
    }
}

pub(super) fn frame(anim: &crate::sprite::Anim, t: f32) -> &crate::sprite::Frame {
    let i = ((t * 1000.0 / anim.ms.max(1) as f32) as usize) % anim.frames.len();
    &anim.frames[i]
}

fn first_sentence(bio: &str) -> &str {
    match bio.find(". ") {
        Some(i) => &bio[..=i],
        None => bio,
    }
}

fn draw(s: &mut Settings, a: &App) {
    let mut cr = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe { GetClientRect(s.hwnd, &mut cr) };
    let (w, h) = (cr.right.max(1), cr.bottom.max(1));
    let pal = theme::palette(a.dark);
    s.canvas.resize(w, h);
    s.canvas.clear(pal.bg);
    let t = s.t0.elapsed().as_secs_f32();
    let k = s.dpi as f32 / 96.0;
    let (right, bottom) = (w as f32 / k, h as f32 / k);

    let mut ui = Ui { c: &mut s.canvas, k, pal, texts: Vec::new(), hits: Vec::new(), hover: s.hover, view: Some((HEAD, bottom)) };

    // the page first, so the title band and the sidebar can cover whatever
    // has scrolled up under them
    let top = HEAD + 6.0 - s.scroll;
    let end = match s.tab {
        Tab::Pets => draw_pets(&mut ui, a, t, top, s.filter),
        Tab::Looks => draw_looks(&mut ui, a, t, top, s.dress, s.typing.as_deref()),
        Tab::Coding => draw_coding(&mut ui, a, t, top, s.copied),
        Tab::Activities => draw_activities(&mut ui, a, top, &s.heard),
        Tab::General => draw_general(&mut ui, a, top),
        Tab::About => draw_about(&mut ui, a, t, top),
        Tab::New => draw_whats_new(&mut ui, a, t, top),
    };
    s.max_scroll = (end + s.scroll + 28.0 - bottom).max(0.0);
    s.scroll = s.scroll.min(s.max_scroll);

    ui.view = None;
    ui.c.fill_rect((SIDE * k) as i32, 0, w, (HEAD * k).round() as i32, pal.bg);
    if s.scroll > 0.5 {
        ui.divider(SIDE, HEAD, right - SIDE);
    }
    draw_heading(&mut ui, a, s.tab, s.filter);

    if s.max_scroll > 0.0 {
        let track = bottom - HEAD - 16.0;
        let thumb = (track * track / (track + s.max_scroll)).max(32.0);
        let y = HEAD + 8.0 + (track - thumb) * s.scroll / s.max_scroll;
        ui.rrect(right - 11.0, y, 5.0, thumb, 2.5, mix(pal.bg, pal.text, 0.2));
    }

    draw_sidebar(&mut ui, a, t, s.tab, bottom);

    s.hits = ui.hits;
    let texts = ui.texts;

    s.dib.fit(w, h);
    s.dib.load(&s.canvas);
    unsafe {
        let dc = s.dib.dc;
        SetBkMode(dc, TRANSPARENT as _);
        for tx in &texts {
            SelectObject(dc, s.fonts.get(tx.font));
            SetTextColor(dc, colorref(tx.color));
            let mut r = tx.r;
            let ws: Vec<u16> = tx.s.encode_utf16().collect();
            if let Some(c) = tx.clip {
                SaveDC(dc);
                IntersectClipRect(dc, c.left, c.top, c.right, c.bottom);
            }
            DrawTextW(dc, ws.as_ptr(), ws.len() as i32, &mut r, tx.flags | DT_NOPREFIX);
            if tx.clip.is_some() {
                RestoreDC(dc, -1);
            }
        }
    }
}

fn draw_sidebar(ui: &mut Ui, a: &App, t: f32, tab: Tab, bottom: f32) {
    let pal = ui.pal;
    let k = ui.k;
    let tall = (bottom * k).ceil() as i32 + 1;
    ui.c.fill_rect(0, 0, (SIDE * k).round() as i32, tall, pal.surface);
    ui.c.fill_rect((SIDE * k).round() as i32, 0, k.max(1.0) as i32, tall, pal.border);

    // Mochi says hello from the corner, in a warm glow that breathes slowly
    let mochi = &a.sheets[a.sheet_index("mochi").unwrap_or(0)];
    let glow = 0.5 + 0.5 * (t * 1.3).sin();
    ui.c.circle(42.0 * k, 44.0 * k, (22.0 + glow * 2.0) * k, (pal.accent & 0x00FF_FFFF) | 0x2200_0000);
    ui.c.ellipse(42.0 * k, 61.0 * k, 14.0 * k, 3.0 * k, pal.shadow | 0x1000_0000);
    ui.sprite(frame(mochi.anim("idle"), t), &mochi.palette, 42.0, 61.0, 2.0, 1.0);
    // the name is too wide for one line beside Mochi, so it takes two
    ui.left(74.0, 17.0, SIDE - 84.0, 20.0, "Taskbar", Font::Heading, pal.text);
    ui.left(74.0, 35.0, SIDE - 84.0, 20.0, "Companions", Font::Heading, pal.text);
    ui.left(74.0, 56.0, SIDE - 84.0, 18.0, &format!("Version {}", env!("CARGO_PKG_VERSION")), Font::Small, pal.subtext);

    let mut y = 96.0;
    for p in TABS {
        let on = p == tab;
        let hover = ui.hit(12.0, y, SIDE - 24.0, 40.0, Hit::Tab(p));
        if on {
            ui.rrect(12.0, y, SIDE - 24.0, 40.0, 10.0, mix(pal.surface, pal.accent, 0.16));
        } else if hover {
            ui.rrect(12.0, y, SIDE - 24.0, 40.0, 10.0, mix(pal.surface, pal.text, 0.05));
        }
        // the open page's picture moves, the others sit still
        let icon = a.fx.anim(p.icon());
        let f = if on { frame(icon, t) } else { &icon.frames[0] };
        ui.sprite(f, &a.fx.palette, 36.0, y + 20.0 + f.h as f32, 2.0, if on { 1.0 } else { 0.7 });
        ui.left(58.0, y, SIDE - 72.0, 40.0, p.name(), if on { Font::Heading } else { Font::Body }, pal.text);
        y += 44.0;
    }

    // sound and focus, the two things you reach for most
    let qy = bottom - 142.0;
    let qw = SIDE - 24.0;
    ui.rrect(12.0, qy, qw, 96.0, 14.0, pal.bg);
    let note = a.fx.anim(if a.cfg.sounds { "note" } else { "mute" });
    let f = &note.frames[0];
    ui.sprite(f, &a.fx.palette, 34.0, qy + 24.0 + f.h as f32, 2.0, 0.85);
    ui.left(52.0, qy + 8.0, 100.0, 32.0, "Sounds", Font::Body, pal.text);
    ui.switch(12.0 + qw - 14.0 - 34.0, qy + 14.0, 34.0, 20.0, a.cfg.sounds, Hit::Sounds);
    let (label, focusing) = match a.focus_minutes_left() {
        Some(m) => (format!("Stop focus ({m} min left)"), true),
        None => (format!("Focus for {} min", FOCUS_MINUTES as u32), false),
    };
    ui.button(22.0, qy + 52.0, qw - 20.0, &label, Hit::Focus, focusing);

    let on = tab == Tab::New;
    let c = if on { pal.text } else { pal.subtext };
    let hover = ui.hit(12.0, bottom - 36.0, qw, 26.0, Hit::WhatsNew);
    let c = if hover { pal.accent } else { c };
    let sparkle = a.fx.anim("sparkle");
    ui.sprite(frame(sparkle, t), &a.fx.palette, 30.0, bottom - 18.0, 2.0, if on || hover { 1.0 } else { 0.6 });
    ui.left(44.0, bottom - 36.0, qw - 40.0, 26.0, &format!("What's new in {}", env!("CARGO_PKG_VERSION")), Font::Small, c);
}

/// The page's title and the line under it. On Pets the line tells you
/// about whichever pet the cursor is on.
fn draw_heading(ui: &mut Ui, a: &App, tab: Tab, filter: Filter) {
    let pal = ui.pal;
    let total = a.sheets.len();
    let out = a.sheets.iter().filter(|s| a.cfg.pets.contains(&s.id)).count();
    let sub = match tab {
        Tab::Pets => match ui.hover {
            Some(Hit::Pet(i)) => {
                let s = &a.sheets[i];
                format!("{}: {}", s.name, first_sentence(&s.bio))
            }
            Some(Hit::Surprise) => "Can't decide? One of the pets at home comes out to say hi.".into(),
            _ if out == 0 => "Nobody's out at the moment. Click a pet to bring it out.".into(),
            _ => format!("{out} of {total} out on your desktop. Click a pet to bring it out or send it home."),
        },
        Tab::Looks => "A name of your own, another coat, a pattern or a hat. Your pets change as you pick.".into(),
        Tab::Coding => "Pick a pet for each coding tool. It works along at its laptop and cheers when the tool is done.".into(),
        Tab::Activities => "What your pets get up to. Changes apply to every pet straight away.".into(),
        Tab::General => "How Taskbar Companions looks, sounds and fits in with the rest of your desktop.".into(),
        Tab::About => "Who made this, and keeping it up to date.".into(),
        Tab::New => "Five new pets, and a way to dress up all of them.".into(),
    };
    let title = if tab == Tab::New { format!("What's new in {}", env!("CARGO_PKG_VERSION")) } else { tab.name().to_string() };
    let pills = if tab == Tab::Pets { 3.0 * 80.0 + 8.0 } else { 0.0 };
    ui.left(X, 22.0, CW - pills - 12.0, 34.0, &title, Font::Title, pal.text);
    ui.left(X, 58.0, CW, 20.0, &sub, Font::Small, pal.subtext);

    if tab == Tab::Pets {
        let labels = [format!("All {total}"), format!("Out {out}"), format!("Home {}", total - out)];
        let labels = labels.each_ref().map(|s| s.as_str());
        let filters = [Filter::All, Filter::Out, Filter::Home];
        let sel = filters.iter().position(|&f| f == filter).unwrap_or(0);
        ui.segmented(X + CW - pills, 20.0, 80.0, &labels, sel, &filters.map(Hit::Filter), false);
    }
}

/// The colour a pet is mostly made of, for the little stage it stands on.
/// Outlines and eyes are dark, so very dark colours are skipped.
fn body_colour(sheet: &crate::sprite::Sheet) -> u32 {
    let f = &sheet.anim("idle").frames[0];
    let mut counts = vec![0u32; sheet.palette.len()];
    for &i in &f.px {
        if i != 0 {
            counts[i as usize] += 1;
        }
    }
    let light = |c: u32| {
        let (r, g, b) = ((c >> 16) & 0xff, (c >> 8) & 0xff, c & 0xff);
        r * 3 + g * 6 + b > 700
    };
    (1..counts.len()).filter(|&i| light(sheet.palette[i])).max_by_key(|&i| counts[i]).map_or(0xFFB0B0B0, |i| sheet.palette[i])
}

fn happiness(a: &App, id: &str) -> f32 {
    a.pets.iter().find(|p| p.pet.id == id).map(|p| p.pet.happiness).or_else(|| a.saved.happiness.get(id).copied()).unwrap_or(70.0)
}

fn draw_pets(ui: &mut Ui, a: &App, t: f32, top: f32, filter: Filter) -> f32 {
    let pal = ui.pal;
    let cols = 5;
    let gap = 14.0;
    let tw = (CW - (cols - 1) as f32 * gap) / cols as f32;
    let th = 142.0;
    let shown: Vec<usize> = (0..a.sheets.len())
        .filter(|&i| {
            let on = a.cfg.pets.contains(&a.sheets[i].id);
            match filter {
                Filter::All => true,
                Filter::Out => on,
                Filter::Home => !on,
            }
        })
        .collect();
    let surprise = filter != Filter::Out && a.sheets.iter().any(|s| !a.cfg.pets.contains(&s.id));
    let n = shown.len() + surprise as usize;
    if n == 0 {
        ui.card(X, top, CW, 120.0);
        ui.center(X, top + 34.0, CW, 24.0, "Nobody's out right now", Font::Heading, pal.text);
        ui.center(X, top + 60.0, CW, 20.0, "Pick someone from All and they'll pop up on your taskbar.", Font::Small, pal.subtext);
        return top + 120.0;
    }
    for slot in 0..n {
        let x = X + (slot % cols) as f32 * (tw + gap);
        let y = top + (slot / cols) as f32 * (th + gap);
        match shown.get(slot) {
            Some(&i) => pet_tile(ui, a, t, i, (x, y, tw, th)),
            None => surprise_tile(ui, a, t, (x, y, tw, th)),
        }
    }
    let y = top + n.div_ceil(cols) as f32 * (th + gap) + 4.0;
    ui.center(X, y, CW, 20.0, "Hearts show how happy a pet is. Treats and play time cheer them up.", Font::Small, pal.subtext);
    y + 20.0
}

fn pet_tile(ui: &mut Ui, a: &App, t: f32, i: usize, (x, y, w, h): (f32, f32, f32, f32)) {
    let pal = ui.pal;
    let sheet = &a.sheets[i];
    let on = a.cfg.pets.contains(&sheet.id);
    let hover = ui.hit(x, y, w, h, Hit::Pet(i));
    // a hovered tile rises a little off the page
    let y = if hover { y - 2.0 } else { y };
    ui.shadow(x, y, w, h, 16.0, if hover { 6.0 } else { 2.5 });
    ui.rrect(x, y, w, h, 16.0, if hover { pal.surface_hover } else { pal.surface });
    if on {
        ui.stroke(x, y, w, h, 16.0, 2.0, pal.accent);
    } else {
        ui.stroke(x, y, w, h, 16.0, 1.0, pal.border);
    }

    // pets that are out look around and cheer when you point at them; the
    // rest nap until you pick them. Each tile runs a little behind the last
    // so they don't all move in step.
    let (anim, alpha) = match (on, hover) {
        (_, true) if sheet.has("happy") => ("happy", 1.0),
        (true, _) => ("idle", 1.0),
        (false, _) => ("sleep", 0.75),
    };
    let stage = (x + 7.0, y + 7.0, w - 14.0, 84.0);
    ui.stage(sheet, anim, t + i as f32 * 0.37, stage, if on { 0.24 } else { 0.1 }, alpha);
    if on {
        ui.rrect(stage.0 + 6.0, stage.1 + 6.0, 34.0, 18.0, 9.0, pal.accent);
        ui.center(stage.0 + 6.0, stage.1 + 6.0, 34.0, 18.0, "Out", Font::Small, pal.accent_text);
    }

    ui.center(x + 6.0, y + 96.0, w - 12.0, 20.0, &sheet.name, Font::Heading, pal.text);

    // happiness, one heart per fifth
    let heart = a.fx.anim("heart");
    let full = (happiness(a, &sheet.id) / 20.0).round() as usize;
    let hh = heart.frames[0].h as f32 * 1.5;
    for n in 0..5 {
        let hx = x + w / 2.0 + (n as f32 - 2.0) * 12.0;
        ui.sprite(&heart.frames[0], &a.fx.palette, hx, y + 126.0 + hh / 2.0, 1.5, if n < full { 1.0 } else { 0.2 });
    }
}

fn surprise_tile(ui: &mut Ui, a: &App, t: f32, (x, y, w, h): (f32, f32, f32, f32)) {
    let pal = ui.pal;
    let hover = ui.hit(x, y, w, h, Hit::Surprise);
    let y = if hover { y - 2.0 } else { y };
    ui.rrect(x, y, w, h, 16.0, mix(pal.bg, pal.accent, if hover { 0.12 } else { 0.06 }));
    ui.stroke(x, y, w, h, 16.0, 1.5, mix(pal.border, pal.accent, 0.45));
    let q = a.fx.anim("question");
    let bob = (t * 3.0).sin() * 3.0;
    ui.sprite(frame(q, t), &a.fx.palette, x + w / 2.0, y + 70.0 + bob, 4.0, 1.0);
    ui.center(x + 6.0, y + 96.0, w - 12.0, 20.0, "Surprise me", Font::Heading, pal.text);
    ui.center(x + 6.0, y + 118.0, w - 12.0, 18.0, "Pick one for me", Font::Small, pal.subtext);
}

/// What the big pet on the Dress up page shows off, a few seconds each.
const SHOW_OFF: [&str; 4] = ["idle", "happy", "dance", "fidget"];

fn coat_title(coat: &str) -> &str {
    if coat.is_empty() {
        "Its own colours"
    } else {
        coat
    }
}

/// A little round colour button, ringed when it's the one picked.
fn chip(ui: &mut Ui, (cx, cy, r): (f32, f32, f32), colour: u32, picked: bool, hit: Hit) {
    let hover = ui.hit(cx - r - 3.0, cy - r - 3.0, 2.0 * r + 6.0, 2.0 * r + 6.0, hit);
    let k = ui.k;
    let pal = ui.pal;
    if picked {
        ui.c.circle(cx * k, cy * k, (r + 4.0) * k, pal.accent);
        ui.c.circle(cx * k, cy * k, (r + 2.0) * k, pal.surface);
    } else if hover {
        ui.c.circle(cx * k, cy * k, (r + 3.0) * k, mix(pal.surface, pal.text, 0.15));
        ui.c.circle(cx * k, cy * k, (r + 1.5) * k, pal.surface);
    }
    // a hairline keeps white and very pale colours from vanishing
    ui.c.circle(cx * k, cy * k, r * k, mix(colour, 0xff00_0000, 0.18));
    ui.c.circle(cx * k, cy * k, (r - 1.0) * k, colour);
}

fn draw_looks(ui: &mut Ui, a: &App, t: f32, top: f32, dress: usize, typing: Option<&str>) -> f32 {
    let pal = ui.pal;
    let i = dress.min(a.sheets.len() - 1);
    let sheet = &a.sheets[i];
    let plain = a.plain_sheet(i);
    let look = a.cfg.look(&sheet.id);
    let k = ui.k;

    // the pet, big, with arrows to step through them all
    let (lw, lh) = (230.0, 380.0);
    ui.card(X, top, lw, lh);
    ui.button(X + 14.0, top + 14.0, 36.0, "<", Hit::LookPrev, false);
    ui.button(X + lw - 50.0, top + 14.0, 36.0, ">", Hit::LookNext, false);
    ui.center(X + 52.0, top + 14.0, lw - 104.0, 32.0, &sheet.name, Font::Heading, pal.text);
    let shows: Vec<&str> = SHOW_OFF.into_iter().filter(|n| sheet.has(n)).collect();
    let anim = shows[(t / 3.2) as usize % shows.len()];
    ui.stage_at(sheet, anim, t, (X + 14.0, top + 58.0, lw - 28.0, 224.0), 0.3, 1.0, 6.0);
    let where_ = if a.cfg.pets.contains(&sheet.id) { "out on your desktop" } else { "at home" };
    ui.center(X + 14.0, top + 290.0, lw - 28.0, 20.0, &format!("{} of {}, {where_}", i + 1, a.sheets.len()), Font::Small, pal.subtext);
    ui.button(X + 14.0, top + lh - 52.0, lw - 28.0, "Back to how it was drawn", Hit::LookReset, false);

    let rx = X + lw + 18.0;
    let rw = CW - lw - 18.0;
    let heading = |ui: &mut Ui, y: f32, title: &str, note: &str| {
        ui.left(rx + 2.0, y, rw, 22.0, title, Font::Heading, pal.text);
        ui.text(rx, y, rw - 2.0, 22.0, note, Font::Small, pal.subtext, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
        y + 28.0
    };

    // name
    let renamed = !looks::tidy_name(&look.name).is_empty();
    let note = match (typing.is_some(), renamed) {
        (true, _) => "Enter to keep it".to_string(),
        (false, true) => format!("Was {}", plain.name),
        (false, false) => "Click to rename".to_string(),
    };
    let mut y = heading(ui, top, "Name", &note);
    let hover = ui.hit(rx, y, rw, 38.0, Hit::LookName);
    ui.rrect(rx, y, rw, 38.0, 10.0, if hover && typing.is_none() { pal.surface_hover } else { pal.surface });
    match typing {
        Some(text) => {
            ui.stroke(rx, y, rw, 38.0, 10.0, 2.0, pal.accent);
            // a blinking bar after what you've typed
            let caret = if (t * 1.8).fract() < 0.55 { "|" } else { "" };
            ui.left(rx + 14.0, y, rw - 28.0, 38.0, &format!("{text}{caret}"), Font::Body, pal.text);
        }
        None => {
            ui.stroke(rx, y, rw, 38.0, 10.0, 1.0, pal.border);
            ui.left(rx + 14.0, y, rw - 28.0, 38.0, &sheet.name, Font::Body, pal.text);
        }
    }
    y += 38.0 + 20.0;

    // coat
    let coats = looks::coats(plain);
    let shown = match ui.hover {
        Some(Hit::LookCoat(n)) if n < coats.len() => coat_title(&coats[n]).to_string(),
        _ => coat_title(&look.coat).to_string(),
    };
    y = heading(ui, y, "Coat", &shown);
    let (d, gap) = (28.0, 8.0);
    let per_row = ((rw + gap) / (d + gap)).floor().max(1.0) as usize;
    for (n, coat) in coats.iter().enumerate() {
        let cx = rx + 4.0 + d / 2.0 + (n % per_row) as f32 * (d + gap);
        let cy = y + 4.0 + d / 2.0 + (n / per_row) as f32 * (d + gap);
        let picked = look.coat.eq_ignore_ascii_case(coat);
        chip(ui, (cx, cy, d / 2.0), looks::coat_colour(plain, coat), picked, Hit::LookCoat(n));
        if n == 0 {
            // its own colours get a little dot, so they stand out from the swatches
            ui.c.circle(cx * k, cy * k, 3.0 * k, 0xffff_ffff);
        }
    }
    y += coats.len().div_ceil(per_row) as f32 * (d + gap) + 14.0;

    // pattern
    y = heading(ui, y, "Pattern", "");
    let titles = Pattern::ALL.map(Pattern::title);
    let sel = Pattern::ALL.iter().position(|&p| p == look.pattern).unwrap_or(0);
    let seg = ((rw - 8.0) / Pattern::ALL.len() as f32).floor();
    ui.segmented(rx, y, seg, &titles, sel, &Pattern::ALL.map(Hit::LookPattern), false);
    y += 36.0 + 20.0;

    // something to wear
    let wearing = match ui.hover {
        Some(Hit::LookOutfit(o)) => o.title(),
        _ => look.outfit.title(),
    };
    y = heading(ui, y, "Wearing", wearing);
    let n = Outfit::ALL.len() as f32;
    let tg = 5.0;
    let tw = ((rw - tg * (n - 1.0)) / n).floor();
    let outfit_pal = looks::outfit_palette(a.outfits(), look.outfit_colour);
    for (j, o) in Outfit::ALL.into_iter().enumerate() {
        let tx = rx + j as f32 * (tw + tg);
        let hover = ui.hit(tx, y, tw, tw, Hit::LookOutfit(o));
        ui.rrect(tx, y, tw, tw, 9.0, if hover { pal.surface_hover } else { mix(pal.bg, pal.text, 0.03) });
        if o == look.outfit {
            ui.stroke(tx, y, tw, tw, 9.0, 2.0, pal.accent);
        }
        let (cx, cy) = (tx + tw / 2.0, y + tw / 2.0);
        match o {
            Outfit::None => ui.center(tx, y, tw, tw, "None", Font::Small, pal.subtext),
            Outfit::Glasses => {
                let rim = 0xff00_0000 | looks::SWATCHES[look.outfit_colour.min(looks::SWATCHES.len() - 1)].1;
                for side in [-1.0, 1.0] {
                    ui.c.circle((cx + side * 6.5) * k, cy * k, 5.5 * k, rim);
                    ui.c.circle((cx + side * 6.5) * k, cy * k, 3.5 * k, 0xffff_ffff);
                }
                ui.c.fill_rect(((cx - 2.0) * k) as i32, ((cy - 1.0) * k) as i32, (4.0 * k) as i32, (1.5 * k).max(1.0) as i32, rim);
            }
            o => {
                let f = &a.outfits().anim(o.key()).frames[0];
                ui.sprite(f, &outfit_pal, cx, cy + f.h as f32, 2.0, 1.0);
            }
        }
    }
    y += tw + 20.0;

    // and its colour
    y = heading(ui, y, "Colour of what it wears", looks::SWATCHES[look.outfit_colour.min(looks::SWATCHES.len() - 1)].0);
    let (d, gap) = (22.0, 8.0);
    for (j, &(_, c)) in looks::SWATCHES.iter().enumerate() {
        let cx = rx + 4.0 + d / 2.0 + j as f32 * (d + gap);
        let c = 0xff00_0000 | c;
        let c = if look.outfit == Outfit::None { mix(c, pal.surface, 0.55) } else { c };
        chip(ui, (cx, y + 4.0 + d / 2.0, d / 2.0), c, j == look.outfit_colour, Hit::LookColour(j));
    }
    y += d + 8.0 + 20.0;

    // dancing
    ui.card(rx, y, rw, 58.0);
    ui.left(rx + 18.0, y + 8.0, rw - 90.0, 22.0, "Dances to music", Font::Body, pal.text);
    ui.left(rx + 18.0, y + 30.0, rw - 90.0, 20.0, "Off lets it sit the dancing out", Font::Small, pal.subtext);
    ui.toggle(rx + rw - 58.0, y + 18.0, look.dances, Hit::LookDances);
    (y + 58.0).max(top + lh)
}

fn draw_coding(ui: &mut Ui, a: &App, t: f32, top: f32, copied: Option<(Tool, Instant)>) -> f32 {
    let pal = ui.pal;
    let (x, w) = (X, CW);
    let row = 96.0;
    let n = Tool::ALL.len();
    ui.card(x, top, w, row * n as f32);
    for (j, tool) in Tool::ALL.into_iter().enumerate() {
        let ry = top + row * j as f32;
        if j > 0 {
            ui.divider(x + 20.0, ry, w - 40.0);
        }
        // the buddy at its laptop, or an empty chair
        let stage = (x + 16.0, ry + 12.0, 88.0, 72.0);
        let buddy = a.sheet_index(a.cfg.tool_pet(tool));
        match buddy {
            Some(i) => {
                let sheet = &a.sheets[i];
                let anim = if sheet.has("work") { "work" } else { "idle" };
                ui.stage(sheet, anim, t + j as f32 * 0.5, stage, 0.2, 1.0);
            }
            None => {
                ui.rrect(stage.0, stage.1, stage.2, stage.3, 11.0, mix(pal.surface, pal.text, 0.04));
                let z = a.fx.anim("z");
                ui.sprite(&z.frames[0], &a.fx.palette, stage.0 + stage.2 / 2.0, stage.1 + 46.0, 3.0, 0.3);
            }
        }

        let tx = x + 122.0;
        let bx = x + w - 20.0 - 164.0;
        ui.left(tx, ry + 22.0, bx - tx - 16.0, 24.0, tool.label(), Font::Heading, pal.text);
        ui.left(tx, ry + 48.0, bx - tx - 16.0, 20.0, hooks::setup_hint(tool), Font::Small, pal.subtext);

        let name = buddy.map_or("Nobody", |i| a.sheets[i].name.as_str());
        ui.button(bx, ry + 14.0, 32.0, "‹", Hit::ToolPrev(tool), false);
        ui.center(bx + 32.0, ry + 14.0, 100.0, 32.0, name, Font::Body, pal.text);
        ui.button(bx + 132.0, ry + 14.0, 32.0, "›", Hit::ToolNext(tool), false);
        let is_copied = matches!(copied, Some((t, at)) if t == tool && at.elapsed().as_secs_f32() < 2.0);
        ui.button(bx, ry + 52.0, 164.0, if is_copied { "Copied!" } else { "Copy setup" }, Hit::CopyHooks(tool), false);
    }
    let y = top + row * n as f32 + 14.0;
    ui.text(
        x + 4.0,
        y,
        w - 8.0,
        36.0,
        "Copy setup puts a few lines on your clipboard. Paste them where it says under the tool's name, then restart the tool.",
        Font::Small,
        pal.subtext,
        DT_LEFT | DT_WORDBREAK,
    );
    // Unsloth has no hooks of its own, but `unsloth start` opens these same
    // tools on a local model and leaves their settings where they are
    ui.text(
        x + 4.0,
        y + 40.0,
        w - 8.0,
        36.0,
        "Running a local model with Unsloth? Open Claude Code, OpenCode or Hermes through unsloth start and the same setup keeps working.",
        Font::Small,
        pal.subtext,
        DT_LEFT | DT_WORDBREAK,
    );
    y + 76.0
}

/// Activities, grouped by whether you set them off or the pets do.
const WITH_YOU: [Behavior; 7] =
    [Behavior::Dance, Behavior::Apps, Behavior::Play, Behavior::Cheer, Behavior::WelcomeBack, Behavior::Taskbar, Behavior::Chime];
const ON_THEIR_OWN: [Behavior; 7] =
    [Behavior::Wander, Behavior::Climb, Behavior::PlayAlone, Behavior::PlayTogether, Behavior::Greet, Behavior::Peek, Behavior::NightNaps];

/// The apps on the dancing list: the ones you've ticked, then any others
/// that have played sound.
fn dance_list(a: &App, heard: &[String]) -> Vec<String> {
    let mut list = a.cfg.dance_apps.clone();
    list.extend(heard.iter().filter(|h| !a.cfg.dance_apps.contains(h)).cloned());
    list
}

/// `spotify` as `Spotify`, with proper names for the usual suspects.
fn app_title(app: &str) -> String {
    let known = [
        ("msedge", "Microsoft Edge"),
        ("chrome", "Google Chrome"),
        ("firefox", "Firefox"),
        ("vlc", "VLC"),
        ("wmplayer", "Windows Media Player"),
        ("microsoft.media.player", "Media Player"),
        ("applemusic", "Apple Music"),
        ("itunes", "iTunes"),
        ("foobar2000", "foobar2000"),
        ("aimp", "AIMP"),
        ("mpv", "mpv"),
        ("obs64", "OBS Studio"),
    ];
    if let Some(&(_, t)) = known.iter().find(|(k, _)| *k == app) {
        return t.to_string();
    }
    let mut c = app.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

fn draw_activities(ui: &mut Ui, a: &App, top: f32, heard: &[String]) -> f32 {
    let pal = ui.pal;
    let row = 62.0;
    let mut y = ui.section(top, "Dancing");
    let picked = a.cfg.dance_to == DanceTo::Picked;
    let list = dance_list(a, heard);
    let rows = if picked { 1 + list.len().max(1) } else { 1 };
    let small = 48.0;
    ui.card(X, y, CW, row + small * (rows - 1) as f32);
    ui.row_text(y, row, "Dance along to", Some("Pick the apps whose sound gets them moving"), 300.0);
    ui.segmented(
        X + CW - 2.0 * 128.0 - 28.0,
        y + 13.0,
        128.0,
        &["Any sound", "Only these apps"],
        picked as usize,
        &[Hit::DanceTo(DanceTo::Anything), Hit::DanceTo(DanceTo::Picked)],
        false,
    );
    let mut ry = y + row;
    if picked {
        if list.is_empty() {
            ui.divider(X + 20.0, ry, CW - 40.0);
            ui.left(
                X + 20.0,
                ry,
                CW - 40.0,
                small,
                "Nothing has played sound yet. Start some music and it shows up here.",
                Font::Small,
                pal.subtext,
            );
        }
        for (n, app) in list.iter().enumerate() {
            ui.divider(X + 20.0, ry, CW - 40.0);
            ui.left(X + 20.0, ry, CW - 120.0, small, &app_title(app), Font::Body, pal.text);
            ui.toggle(X + CW - 60.0, ry + 13.0, a.cfg.dance_apps.contains(app), Hit::DanceApp(n));
            ry += small;
        }
    }
    y = y + row + small * (rows - 1) as f32 + 22.0;
    for (title, group) in [("With you", &WITH_YOU[..]), ("On their own", &ON_THEIR_OWN[..])] {
        y = ui.section(y, title);
        ui.card(X, y, CW, row * group.len() as f32);
        for (n, &b) in group.iter().enumerate() {
            let ry = y + row * n as f32;
            if n > 0 {
                ui.divider(X + 20.0, ry, CW - 40.0);
            }
            ui.row_text(ry, row, b.title(), Some(b.about()), CW - 100.0);
            ui.toggle(X + CW - 60.0, ry + 20.0, a.cfg.does(b), Hit::Does(b));
        }
        y += row * group.len() as f32 + 22.0;
    }
    ui.text(
        X + 4.0,
        y - 8.0,
        CW - 8.0,
        52.0,
        "Dancing only looks at how loud your speakers are, or the apps you picked, like the volume mixer does. Joining in stays off until you turn it on, and then only looks at the name and title of the app you're using. Nothing is recorded, saved or sent anywhere.",
        Font::Small,
        pal.subtext,
        DT_LEFT | DT_WORDBREAK,
    );
    y + 44.0
}

fn draw_general(ui: &mut Ui, a: &App, top: f32) -> f32 {
    let pal = ui.pal;
    let right = X + CW - 20.0;
    let row = 58.0;
    let mut y = ui.section(top, "Looks");
    ui.card(X, y, CW, row * 2.0);

    ui.row_text(y, row, "Theme", None, 280.0);
    let themes = [Theme::System, Theme::Light, Theme::Dark];
    let sel = themes.iter().position(|&t| t == a.cfg.theme).unwrap_or(0);
    ui.segmented(right - 3.0 * 76.0 - 8.0, y + 11.0, 76.0, &["System", "Light", "Dark"], sel, &themes.map(Hit::Theme), false);
    y += row;
    ui.divider(X + 20.0, y, CW - 40.0);

    // size slider
    ui.row_text(y, row, "Pet size", None, 280.0);
    let tw = 200.0;
    let tx = right - tw - 8.0;
    let mid = y + row / 2.0;
    let steps = (SIZE_MAX - SIZE_MIN) as f32;
    let at = (a.cfg.size - SIZE_MIN) as f32 / steps;
    let hover = ui.hit(tx - 10.0, mid - 16.0, tw + 20.0, 32.0, Hit::Size);
    ui.rrect(tx, mid - 2.0, tw, 4.0, 2.0, pal.track);
    ui.rrect(tx, mid - 2.0, tw * at, 4.0, 2.0, pal.accent);
    let k = ui.k;
    for i in 0..=(SIZE_MAX - SIZE_MIN) {
        let dx = tx + tw * i as f32 / steps;
        let c = if i as f32 / steps <= at { pal.accent } else { pal.track };
        ui.c.circle(dx * k, mid * k, 3.0 * k, c);
    }
    let kx = tx + tw * at;
    ui.c.circle(kx * k, mid * k, if hover { 10.0 } else { 9.0 } * k, pal.accent);
    ui.c.circle(kx * k, mid * k, 6.0 * k, pal.surface);
    ui.left(tx - 52.0, y, 40.0, row, &format!("{}x", a.cfg.size), Font::Body, pal.subtext);
    y += row + 22.0;

    y = ui.section(y, "On your desktop");
    let toggles = [
        ("Start with Windows", None, util::autostart_enabled(), Hit::Autostart),
        ("Hide during fullscreen games and videos", None, a.cfg.hide_in_fullscreen, Hit::HideFullscreen),
        ("Let clicks pass through the pets", Some("Handy when one sits on something you need"), a.cfg.ghost, Hit::Ghost),
    ];
    ui.card(X, y, CW, row * toggles.len() as f32);
    for (n, (label, sub, on, hit)) in toggles.into_iter().enumerate() {
        if n > 0 {
            ui.divider(X + 20.0, y, CW - 40.0);
        }
        ui.row_text(y, row, label, sub, CW - 100.0);
        ui.toggle(right - 40.0, y + 18.0, on, hit);
        y += row;
    }

    // only worth showing when there's actually a choice to make
    let screens = displays().len().min(4);
    if screens > 1 {
        y += 12.0;
        ui.card(X, y, CW, row);
        ui.row_text(y, row, "Which screen", Some("Spread gives each pet its own"), 220.0);
        let mut picks = vec![Screen::Main, Screen::Every];
        picks.extend((0..screens).map(Screen::Number));
        let mut labels = vec!["Main", "Spread"];
        labels.extend(["1", "2", "3", "4"].iter().take(screens));
        let sel = picks.iter().position(|&s| s == a.cfg.screen).unwrap_or(0);
        let w = 58.0;
        let hits: Vec<Hit> = picks.iter().map(|&s| Hit::Screen(s)).collect();
        ui.segmented(right - w * picks.len() as f32 - 8.0, y + 11.0, w, &labels, sel, &hits, false);
        y += row;
    }
    y += 22.0;

    y = ui.section(y, "Breaks and sound");
    ui.card(X, y, CW, row * 3.0);
    ui.row_text(y, row, "Break reminder", Some("A pet comes over to say it's time to stretch"), 280.0);
    let sel = BREAK_CHOICES.iter().position(|&m| m == a.cfg.break_minutes).unwrap_or(0);
    let labels = ["Off", "30 min", "45 min", "60 min"];
    ui.segmented(right - 4.0 * 62.0 - 8.0, y + 11.0, 62.0, &labels, sel, &BREAK_CHOICES.map(Hit::Break), false);
    y += row;
    ui.divider(X + 20.0, y, CW - 40.0);
    ui.row_text(y, row, "Pet sounds", Some("You can also mute them from the tray icon"), 300.0);
    ui.toggle(right - 40.0, y + 18.0, a.cfg.sounds, Hit::Sounds);
    y += row;
    ui.divider(X + 20.0, y, CW - 40.0);
    ui.row_text(y, row, "Volume", None, 280.0);
    ui.segmented(
        right - 3.0 * 76.0 - 8.0,
        y + 11.0,
        76.0,
        &["Quiet", "Medium", "Loud"],
        a.cfg.sound_volume,
        &[Hit::Volume(0), Hit::Volume(1), Hit::Volume(2)],
        false,
    );
    y + row
}

fn draw_whats_new(ui: &mut Ui, a: &App, t: f32, top: f32) -> f32 {
    let pal = ui.pal;
    let (x, w) = (X, CW);
    let mut y = top;

    // the headline: the five new pets, taking turns to hop
    let ch = 132.0;
    ui.card(x, y, w, ch);
    let k = ui.k;
    let (mx, my) = (x + 100.0, y + ch / 2.0);
    ui.c.circle(mx * k, my * k, 54.0 * k, (0x2E << 24) | (pal.accent & 0xFFFFFF));
    let new_pets = ["yuzu", "taro", "pickle", "fudge", "sunny"];
    let turn = new_pets[(t / 2.5) as usize % new_pets.len()];
    if let Some(sheet) = a.sheet_index(turn).map(|i| &a.sheets[i]) {
        // the arc of a real hop, up and down a bit over once a second
        let p = (t * 1.6).fract();
        let lift = 4.0 * p * (1.0 - p) * 22.0;
        ui.sprite(frame(sheet.anim("idle"), t), &sheet.palette, mx, my + 34.0 - lift, 3.0, 1.0);
    }
    let tx = x + 204.0;
    ui.left(tx, y + 20.0, w - 224.0, 24.0, "Five new pets", Font::Heading, pal.text);
    ui.text(
        tx,
        y + 46.0,
        w - 228.0,
        64.0,
        "Yuzu the fox spirit, Taro the tanuki, Pickle the little dinosaur, Fudge the bat and Sunny the capybara. Find them on the Pets page.",
        Font::Small,
        pal.subtext,
        DT_LEFT | DT_WORDBREAK,
    );
    y += ch + 16.0;

    let rows = [
        ("flower", "Dress up", "A new name, another coat, spots or stripes, and a hat or glasses."),
        ("trail", "Comet's rolling dash", "Comet curls up and rolls across the taskbar. Pets can backflip too."),
        ("moon", "Sleepy sounds", "Soft breathing, the odd snore and a dream now and then. Onyx howls and whines."),
        ("note", "Pick what they dance to", "Only Spotify, say, instead of every sound on your PC."),
        ("cube", "More apps to join in with", "Blender and other 3D apps, podcasts and audiobooks, the weather and live scores."),
    ];
    let row = 60.0;
    ui.card(x, y, w, row * rows.len() as f32);
    for (n, (fx, title, about)) in rows.into_iter().enumerate() {
        let ry = y + row * n as f32;
        if n > 0 {
            ui.divider(x + 20.0, ry, w - 40.0);
        }
        let anim = a.fx.anim(fx);
        let f = frame(anim, t + n as f32 * 0.3);
        ui.sprite(f, &a.fx.palette, x + 38.0, ry + row / 2.0 + f.h as f32 * 1.5, 3.0, 1.0);
        ui.left(x + 70.0, ry + 9.0, w - 90.0, 22.0, title, Font::Body, pal.text);
        ui.left(x + 70.0, ry + 31.0, w - 90.0, 20.0, about, Font::Small, pal.subtext);
    }
    y += row * rows.len() as f32 + 18.0;
    ui.button(x + w - 120.0, y, 120.0, "Got it", Hit::GotIt, true);
    ui.button(x + w - 120.0 - 12.0 - 190.0, y, 190.0, "Dress someone up", Hit::Tab(Tab::Looks), false);
    y + 32.0
}

fn draw_about(ui: &mut Ui, a: &App, t: f32, top: f32) -> f32 {
    let pal = ui.pal;
    let cx = X + CW / 2.0;
    let k = ui.k;
    let mut y = top + 8.0;
    ui.c.circle(cx * k, (y + 58.0) * k, 58.0 * k, (0x2E << 24) | (pal.accent & 0xFFFFFF));
    let mochi = &a.sheets[a.sheet_index("mochi").unwrap_or(0)];
    ui.sprite(frame(mochi.anim("idle"), t), &mochi.palette, cx, y + 102.0, 5.0, 1.0);
    y += 124.0;

    ui.center(X, y, CW, 36.0, "Taskbar Companions", Font::Big, pal.text);
    ui.center(X, y + 36.0, CW, 22.0, &format!("Version {}  ·  made by M.H. Afifi", env!("CARGO_PKG_VERSION")), Font::Body, pal.subtext);
    ui.link(cx - 150.0, y + 60.0, 300.0, 22.0, "github.com/M-H-AFIFI/desktop-pets", Hit::Repo);
    y += 100.0;

    if super::store::packaged() {
        ui.card(X, y, CW, 64.0);
        ui.left(X + 20.0, y + 12.0, CW - 40.0, 22.0, "Updates come from the Microsoft Store", Font::Heading, pal.text);
        ui.left(
            X + 20.0,
            y + 34.0,
            CW - 40.0,
            20.0,
            "It installs new versions for you. Your pets and settings stay as they are.",
            Font::Small,
            pal.subtext,
        );
        y += 86.0;
        return about_footer(ui, y, cx);
    }

    ui.card(X, y, CW, 128.0);
    let ver = |tag: &str| tag.trim_start_matches('v').to_string();
    let (title, sub) = match &a.update {
        UpdateState::Available { tag, .. } => {
            (format!("Version {} is available", ver(tag)), "Your pets and settings stay as they are.".to_string())
        }
        UpdateState::Downloading { tag, pct, .. } => (format!("Downloading version {}…", ver(tag)), format!("{pct}%")),
        UpdateState::Installing { tag } => {
            (format!("Installing version {}…", ver(tag)), "Taskbar Companions will open again in a moment.".into())
        }
        UpdateState::DownloadFailed { tag, .. } => {
            (format!("Couldn't download version {}", ver(tag)), "Try again, or get it from the release page.".into())
        }
        UpdateState::UpToDate => ("You're up to date".into(), "This is the newest release.".into()),
        UpdateState::Checking => ("Checking for updates…".into(), "Asking GitHub for the latest release.".into()),
        UpdateState::Failed => ("Couldn't check for updates".into(), "GitHub didn't answer. Try again later.".into()),
        UpdateState::Idle => ("Updates".into(), "Not checked yet.".into()),
    };
    let bx = X + CW - 20.0 - 130.0;
    ui.left(X + 20.0, y + 12.0, 320.0, 22.0, &title, Font::Heading, pal.text);
    ui.left(X + 20.0, y + 34.0, 320.0, 20.0, &sub, Font::Small, pal.subtext);
    match &a.update {
        UpdateState::Available { .. } => ui.button(bx, y + 16.0, 130.0, "Update now", Hit::GetUpdate, true),
        UpdateState::DownloadFailed { .. } => {
            ui.button(bx - 140.0, y + 16.0, 130.0, "Release page", Hit::ReleasePage, false);
            ui.button(bx, y + 16.0, 130.0, "Try again", Hit::GetUpdate, true);
        }
        UpdateState::Downloading { pct, .. } => {
            ui.rrect(bx, y + 28.0, 130.0, 8.0, 4.0, pal.track);
            ui.rrect(bx, y + 28.0, (130.0 * *pct as f32 / 100.0).max(8.0), 8.0, 4.0, pal.accent);
        }
        UpdateState::Installing { .. } => {}
        _ => ui.button(bx, y + 16.0, 130.0, "Check now", Hit::CheckNow, false),
    }
    ui.divider(X + 20.0, y + 64.0, CW - 40.0);
    ui.row_text(y + 64.0, 64.0, "Check for updates when the app starts", None, 320.0);
    ui.toggle(X + CW - 60.0, y + 85.0, a.cfg.check_updates, Hit::CheckUpdates);
    y += 150.0;
    about_footer(ui, y, cx)
}

fn about_footer(ui: &mut Ui, y: f32, cx: f32) -> f32 {
    let pal = ui.pal;
    ui.center(X, y, CW, 20.0, "Free and open source, under the MIT License.", Font::Small, pal.subtext);
    ui.link(cx - 150.0, y + 24.0, 140.0, 20.0, "See what's new", Hit::WhatsNew);
    ui.link(cx + 10.0, y + 24.0, 140.0, 20.0, "Release notes", Hit::Releases);
    y + 44.0
}

// ---- input --------------------------------------------------------------------------

fn hit_at(s: &Settings, x: i32, y: i32) -> Option<Hit> {
    // later entries sit on top (a toggle inside a card)
    s.hits.iter().rev().find(|(r, _)| x >= r.left && x < r.right && y >= r.top && y < r.bottom).map(|&(_, h)| h)
}

fn size_from_x(s: &Settings, x: i32) -> Option<u32> {
    let (r, _) = s.hits.iter().find(|(_, h)| *h == Hit::Size)?;
    let k = s.dpi as f32 / 96.0;
    let (x0, x1) = (r.left as f32 + 10.0 * k, r.right as f32 - 10.0 * k);
    let t = ((x as f32 - x0) / (x1 - x0)).clamp(0.0, 1.0);
    Some(SIZE_MIN + (t * (SIZE_MAX - SIZE_MIN) as f32).round() as u32)
}

fn set_size(a: &mut App, size: u32) {
    if a.cfg.size != size {
        a.cfg.size = size;
        a.save_config();
        a.sync_pets();
    }
}

fn cycle(a: &App, current: &str, step: i32) -> String {
    let mut ids: Vec<&str> = vec![""];
    ids.extend(a.sheets.iter().map(|s| s.id.as_str()));
    let i = ids.iter().position(|&x| x == current).unwrap_or(0) as i32;
    let n = ids.len() as i32;
    ids[((i + step).rem_euclid(n)) as usize].to_string()
}

fn act(a: &mut App, hit: Hit) {
    match hit {
        Hit::Tab(t) => {
            if let Some(s) = &mut a.settings {
                s.go(t);
            }
        }
        Hit::Pet(i) => {
            let id = a.sheets[i].id.clone();
            a.toggle_pet(&id);
        }
        Hit::Filter(f) => {
            if let Some(s) = &mut a.settings {
                s.filter = f;
                s.scroll = 0.0;
            }
        }
        Hit::Surprise => {
            let home: Vec<String> = a.sheets.iter().map(|s| s.id.clone()).filter(|id| !a.cfg.pets.contains(id)).collect();
            let pick = a.settings.as_mut().map(|s| s.rng.next_u64() as usize);
            if let (false, Some(r)) = (home.is_empty(), pick) {
                a.toggle_pet(&home[r % home.len()]);
            }
        }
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
        Hit::Size => {}
        Hit::Autostart => util::set_autostart(!util::autostart_enabled()),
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
        Hit::Focus => {
            if a.focus_minutes_left().is_some() {
                a.end_focus(false);
            } else {
                a.start_focus();
            }
        }
        Hit::Volume(i) => {
            a.cfg.sound_volume = i;
            a.cfg.sounds = true;
            a.save_config();
            a.preview_sound();
        }
        Hit::ToolPrev(tool) | Hit::ToolNext(tool) => {
            let step = if matches!(hit, Hit::ToolNext(_)) { 1 } else { -1 };
            let current = a.cfg.tool_pet(tool).to_string();
            let next = cycle(a, &current, step);
            a.set_tool_pet(tool, &next);
        }
        Hit::CopyHooks(tool) => {
            let exe = util::command_path();
            let text = hooks::setup(tool, &exe, &util::short_path(&exe));
            if let Some(s) = &mut a.settings {
                if util::copy_text(s.hwnd, &text) {
                    s.copied = Some((tool, Instant::now()));
                }
            }
        }
        Hit::Repo => util::open_url(REPO),
        Hit::GetUpdate => a.start_update(),
        Hit::ReleasePage => a.open_release(),
        Hit::CheckNow => a.check_updates_now(),
        Hit::CheckUpdates => {
            a.cfg.check_updates = !a.cfg.check_updates;
            a.save_config();
        }
        Hit::Releases => util::open_url(&format!("{REPO}/releases")),
        Hit::WhatsNew | Hit::GotIt => {
            if let Some(s) = &mut a.settings {
                s.go(if hit == Hit::WhatsNew { Tab::New } else { Tab::Pets });
            }
        }
        Hit::UpdateNow | Hit::Later => {}
        Hit::LookPrev | Hit::LookNext => {
            let n = a.sheets.len();
            if let Some(s) = &mut a.settings {
                s.dress = (s.dress + if hit == Hit::LookNext { 1 } else { n - 1 }) % n;
            }
        }
        Hit::LookName => {
            let name = a.settings.as_ref().map(|s| a.sheets[s.dress.min(a.sheets.len() - 1)].name.clone());
            if let (Some(s), Some(name)) = (&mut a.settings, name) {
                if s.typing.is_none() {
                    s.typing = Some(name);
                }
            }
        }
        Hit::LookCoat(n) => change_look(a, |l, plain| l.coat = looks::coats(plain).get(n).cloned().unwrap_or_default()),
        Hit::LookPattern(p) => change_look(a, |l, _| l.pattern = p),
        Hit::LookOutfit(o) => change_look(a, |l, _| l.outfit = o),
        Hit::LookColour(c) => change_look(a, |l, _| {
            l.outfit_colour = c;
            // picking a colour with nothing on puts the beanie on, so you see it
            if l.outfit == Outfit::None {
                l.outfit = Outfit::Beanie;
            }
        }),
        Hit::LookDances => change_look(a, |l, _| l.dances = !l.dances),
        Hit::LookReset => change_look(a, |l, _| {
            *l = looks::Look { name: l.name.clone(), dances: l.dances, ..looks::Look::default() };
        }),
        Hit::DanceTo(d) => {
            a.cfg.dance_to = d;
            a.save_config();
            if d == DanceTo::Picked {
                refresh_heard(a);
            }
        }
        Hit::DanceApp(n) => {
            let list = a.settings.as_ref().map(|s| dance_list(a, &s.heard)).unwrap_or_default();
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
    }
    if let Hit::Tab(Tab::Activities) = hit {
        refresh_heard(a);
    }
}

fn refresh_heard(a: &mut App) {
    let heard = a.heard_apps();
    if let Some(s) = &mut a.settings {
        s.heard = heard;
    }
}

/// Changes how the pet on the Dress up page looks, and saves it.
fn change_look(a: &mut App, f: impl FnOnce(&mut looks::Look, &Sheet)) {
    let Some(i) = a.settings.as_ref().map(|s| s.dress.min(a.sheets.len() - 1)) else { return };
    let id = a.sheets[i].id.clone();
    let mut look = a.cfg.look(&id);
    f(&mut look, a.plain_sheet(i));
    a.set_look(&id, look);
}

/// Keeps the name being typed, if there is one.
fn finish_typing(a: &mut App) {
    let Some((i, typed)) = a.settings.as_mut().and_then(|s| s.typing.take().map(|t| (s.dress, t))) else { return };
    let name = looks::tidy_name(&typed);
    let i = i.min(a.sheets.len() - 1);
    let keep = if name.is_empty() || name == a.plain_sheet(i).name { String::new() } else { name };
    let id = a.sheets[i].id.clone();
    let mut look = a.cfg.look(&id);
    look.name = keep;
    a.set_look(&id, look);
}

unsafe extern "system" fn proc_(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let Some(a) = app() else { return DefWindowProcW(hwnd, msg, wp, lp) };
    if a.settings.as_ref().map(|s| s.hwnd) != Some(hwnd) {
        return DefWindowProcW(hwnd, msg, wp, lp);
    }
    let (x, y) = (util::get_x(lp), util::get_y(lp));
    match msg {
        WM_PAINT => {
            let mut s = a.settings.take().unwrap();
            draw(&mut s, a);
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            BitBlt(dc, 0, 0, s.dib.w, s.dib.h, s.dib.dc, 0, 0, SRCCOPY);
            EndPaint(hwnd, &ps);
            a.settings = Some(s);
            0
        }
        WM_ERASEBKGND => 1,
        // dragging the window runs its own loop until you let go
        WM_ENTERSIZEMOVE | WM_EXITSIZEMOVE => {
            a.modal(msg == WM_ENTERSIZEMOVE);
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_TIMER => {
            let s = a.settings.as_mut().unwrap();
            s.ticks = s.ticks.wrapping_add(1);
            // every few seconds, in case something new starts playing
            if s.tab == Tab::Activities && a.cfg.dance_to == DanceTo::Picked && s.ticks % 40 == 0 {
                refresh_heard(a);
            }
            let s = a.settings.as_mut().unwrap();
            // still pages only need the sidebar's focus countdown kept fresh
            if !s.tab.is_still() || s.copied.is_some() || s.ticks % 8 == 0 {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_MOUSEWHEEL => {
            let notches = ((wp >> 16) & 0xffff) as u16 as i16 as f32 / 120.0;
            a.settings.as_mut().unwrap().scroll_by(-notches * 64.0);
            0
        }
        WM_MOUSEMOVE => {
            let s = a.settings.as_mut().unwrap();
            if s.sliding {
                if let Some(v) = size_from_x(s, x) {
                    set_size(a, v);
                }
                InvalidateRect(hwnd, null(), 0);
                return 0;
            }
            let h = hit_at(s, x, y);
            if h != s.hover {
                s.hover = h;
                InvalidateRect(hwnd, null(), 0);
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut tme);
            }
            0
        }
        WM_MOUSELEAVE => {
            let s = a.settings.as_mut().unwrap();
            if s.hover.take().is_some() {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_SETCURSOR if util::loword(lp as usize) == HTCLIENT => {
            let hand = a.settings.as_ref().unwrap().hover.is_some();
            SetCursor(LoadCursorW(null_mut(), if hand { IDC_HAND } else { IDC_ARROW }));
            1
        }
        WM_LBUTTONDOWN => {
            let s = a.settings.as_mut().unwrap();
            let h = hit_at(s, x, y);
            if s.typing.is_some() && h != Some(Hit::LookName) {
                finish_typing(a);
            }
            let s = a.settings.as_mut().unwrap();
            s.pressed = h;
            SetCapture(hwnd);
            if h == Some(Hit::Size) {
                s.sliding = true;
                if let Some(v) = size_from_x(s, x) {
                    set_size(a, v);
                }
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_LBUTTONUP => {
            let s = a.settings.as_mut().unwrap();
            let pressed = s.pressed.take();
            let was_sliding = std::mem::take(&mut s.sliding);
            let h = hit_at(s, x, y);
            ReleaseCapture();
            if !was_sliding {
                if let Some(h) = h.filter(|&h| Some(h) == pressed) {
                    act(a, h);
                }
            }
            if let Some(s) = &a.settings {
                InvalidateRect(s.hwnd, null(), 0);
            }
            0
        }
        WM_KEYDOWN if a.settings.as_ref().is_some_and(|s| s.typing.is_some()) => {
            // the letters themselves arrive as WM_CHAR
            if wp as u16 == VK_ESCAPE {
                a.settings.as_mut().unwrap().typing = None;
                InvalidateRect(hwnd, null(), 0);
                return 0;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_CHAR if a.settings.as_ref().is_some_and(|s| s.typing.is_some()) => {
            match wp as u32 {
                // Enter
                13 => finish_typing(a),
                // Backspace
                8 => {
                    a.settings.as_mut().unwrap().typing.as_mut().unwrap().pop();
                }
                c => {
                    let text = a.settings.as_mut().unwrap().typing.as_mut().unwrap();
                    if let Some(ch) = char::from_u32(c).filter(|ch| !ch.is_control()) {
                        if text.chars().count() < looks::NAME_MAX {
                            text.push(ch);
                        }
                    }
                }
            }
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_KEYDOWN => {
            let s = a.settings.as_mut().unwrap();
            let n = TABS.len();
            let i = TABS.iter().position(|&t| t == s.tab).unwrap_or(0);
            let page = H - HEAD - 60.0;
            match wp as u16 {
                VK_ESCAPE => {
                    PostMessageW(hwnd, WM_CLOSE, 0, 0);
                }
                // Tab and Shift+Tab step through the pages
                VK_TAB if GetKeyState(VK_SHIFT as i32) < 0 => s.go(TABS[(i + n - 1) % n]),
                VK_TAB => s.go(TABS[(i + 1) % n]),
                VK_UP => s.scroll_by(-48.0),
                VK_DOWN => s.scroll_by(48.0),
                VK_PRIOR => s.scroll_by(-page),
                VK_NEXT => s.scroll_by(page),
                VK_HOME => s.scroll_by(-s.scroll),
                VK_END => s.scroll_by(s.max_scroll),
                _ => return DefWindowProcW(hwnd, msg, wp, lp),
            }
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_DPICHANGED => {
            let s = a.settings.as_mut().unwrap();
            s.dpi = (wp >> 16) as u32 & 0xffff;
            s.fonts = Fonts::new(s.dpi as f32 / 96.0);
            let r = &*(lp as *const RECT);
            SetWindowPos(hwnd, null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_DESTROY => {
            finish_typing(a);
            a.settings = None;
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_activity_shows_up_once() {
        let listed: Vec<Behavior> = WITH_YOU.iter().chain(ON_THEIR_OWN.iter()).copied().collect();
        assert_eq!(listed.len(), Behavior::ALL.len());
        for b in Behavior::ALL {
            assert_eq!(listed.iter().filter(|&&x| x == b).count(), 1, "{}", b.title());
        }
    }

    #[test]
    fn empty_text_is_never_drawn() {
        let mut c = Canvas::new(10, 10);
        let mut ui = Ui { c: &mut c, k: 1.0, pal: theme::palette(false), texts: Vec::new(), hits: Vec::new(), hover: None, view: None };
        ui.text(0.0, 0.0, 10.0, 10.0, "", Font::Small, 0, DT_RIGHT | DT_SINGLELINE);
        ui.left(0.0, 0.0, 10.0, 10.0, "Hi", Font::Small, 0);
        assert_eq!(ui.texts.len(), 1);
    }

    #[test]
    fn sidebar_pictures_exist() {
        let fx = crate::sprite::load_effects();
        for t in TABS.into_iter().chain([Tab::New]) {
            assert!(fx.has(t.icon()), "fx.pet has no {}", t.icon());
        }
        for name in ["note", "mute", "question", "z", "sparkle", "heart"] {
            assert!(fx.has(name), "fx.pet has no {name}");
        }
    }
}
