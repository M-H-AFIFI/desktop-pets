//! The Settings window. It's drawn by hand: shapes and pets go through the
//! same rasteriser as the pets, text goes through GDI on top. No common
//! controls means it looks the same in light and dark and costs almost
//! nothing when it's closed.

use std::ptr::{null, null_mut};
use std::time::Instant;

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::app::{app, App, UpdateState};
use super::dib::Dib;
use super::theme::{self, colorref, Palette};
use super::util::{self, wide};
use crate::activity::Tool;
use crate::config::{Behavior, Theme, BREAK_CHOICES, SIZE_MAX, SIZE_MIN};
use crate::hooks;
use crate::raster::{mix, Canvas};

const CLASS: &str = "DesktopPetsSettings";
const REPO: &str = "https://github.com/M-H-AFIFI/desktop-pets";
const W: f32 = 820.0;
const H: f32 = 700.0;
const MARGIN: f32 = 28.0;
// lives in the Controls module, which we otherwise have no use for
const WM_MOUSELEAVE: u32 = 0x02A3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tab {
    Pets,
    Activities,
    General,
    Coding,
    About,
    /// "What's new", opened after an update and from About; not in the tab row
    New,
}

const TABS: [Tab; 5] = [Tab::Pets, Tab::Activities, Tab::General, Tab::Coding, Tab::About];
const TAB_NAMES: [&str; 5] = ["Pets", "Activities", "General", "Coding", "About"];

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Hit {
    Tab(Tab),
    Pet(usize),
    Does(Behavior),
    Theme(Theme),
    Size,
    Autostart,
    HideFullscreen,
    Ghost,
    Break(u32),
    Sounds,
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
    PlayNow,
    GotIt,
    /// the update popup's two buttons
    UpdateNow,
    Later,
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
        Fonts([make(26.0, 600), make(20.0, 600), make(14.5, 600), make(13.0, 400), make(12.0, 400)])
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
}

pub struct Settings {
    pub hwnd: HWND,
    dib: Dib,
    canvas: Canvas,
    dpi: u32,
    fonts: Fonts,
    tab: Tab,
    hits: Vec<(RECT, Hit)>,
    hover: Option<Hit>,
    pressed: Option<Hit>,
    sliding: bool,
    copied: Option<(Tool, Instant)>,
    t0: Instant,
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
        s.tab = Tab::New;
        unsafe { InvalidateRect(s.hwnd, null(), 0) };
    }
}

/// Opens Settings on the About page, where an update shows its progress.
pub fn open_about(a: &mut App) {
    open(a);
    if let Some(s) = &mut a.settings {
        s.tab = Tab::About;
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
        let title = wide("Desktop Pets");
        let hwnd = CreateWindowExW(0, class.as_ptr(), title.as_ptr(), STYLE, x, y, w, h, null_mut(), null_mut(), a.instance, null());
        if hwnd.is_null() {
            return;
        }
        theme::set_title_bar(hwnd, a.dark);
        a.settings = Some(Settings {
            hwnd,
            dib: Dib::new(1, 1),
            canvas: Canvas::new(1, 1),
            dpi: GetDpiForWindow(hwnd),
            fonts: Fonts::new(GetDpiForWindow(hwnd) as f32 / 96.0),
            tab: Tab::Pets,
            hits: Vec::new(),
            hover: None,
            pressed: None,
            sliding: false,
            copied: None,
            t0: Instant::now(),
        });
        // repaint a few times a second so the pets in the cards move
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
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> RECT {
    RECT { left: x.round() as i32, top: y.round() as i32, right: (x + w).round() as i32, bottom: (y + h).round() as i32 }
}

impl Ui<'_> {
    pub(super) fn hit(&mut self, x: f32, y: f32, w: f32, h: f32, hit: Hit) -> bool {
        let k = self.k;
        self.hits.push((rect(x * k, y * k, w * k, h * k), hit));
        self.hover == Some(hit)
    }

    pub(super) fn text(&mut self, x: f32, y: f32, w: f32, h: f32, s: &str, font: Font, color: u32, flags: u32) {
        let k = self.k;
        self.texts.push(Text { r: rect(x * k, y * k, w * k, h * k), s: s.to_string(), font, color, flags });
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
        self.shadow(x, y, w, h, 12.0, 3.0);
        self.rrect(x, y, w, h, 12.0, surface);
        self.stroke(x, y, w, h, 12.0, 1.0, border);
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
            self.rrect(x, y, seg_w * n + 8.0, h + 4.0, 10.0, bg);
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
                    let c = mix(if accent { surface } else { bg }, text, 0.06);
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
        let (fill, fg) = if primary { (self.pal.accent, self.pal.accent_text) } else { (self.pal.bg, self.pal.text) };
        let fill = if hover { mix(fill, self.pal.text, 0.07) } else { fill };
        self.rrect(x, y, w, 32.0, 8.0, fill);
        if !primary {
            let b = self.pal.border;
            self.stroke(x, y, w, 32.0, 8.0, 1.0, b);
        }
        self.center(x, y, w, 32.0, label, Font::Body, fg);
    }

    pub(super) fn sprite(&mut self, f: &crate::sprite::Frame, palette: &[u32], cx: f32, bottom: f32, scale: f32, alpha: f32) {
        let k = self.k;
        let s = (scale * k).round().max(1.0);
        let left = (cx * k - f.w as f32 * s / 2.0).round();
        self.c.sprite(f, palette, left, (bottom * k).round(), s, 1.0, 1.0, false, alpha);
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

    let mut ui = Ui { c: &mut s.canvas, k: s.dpi as f32 / 96.0, pal, texts: Vec::new(), hits: Vec::new(), hover: s.hover };

    // header
    let mochi = &a.sheets[a.sheet_index("mochi").unwrap_or(0)];
    // a warm glow for the mascot to stand in, breathing slowly
    let glow = 0.5 + 0.5 * (t * 1.3).sin();
    let k = ui.k;
    ui.c.circle((MARGIN + 20.0) * k, 44.0 * k, (24.0 + glow * 2.0) * k, (pal.accent & 0x00FF_FFFF) | 0x1E00_0000);
    ui.c.ellipse((MARGIN + 20.0) * k, 62.0 * k, 15.0 * k, 3.0 * k, pal.shadow | 0x1000_0000);
    let version = format!("Version {}", env!("CARGO_PKG_VERSION"));
    let pill_w = 122.0;
    ui.rrect(W - MARGIN - pill_w, 30.0, pill_w, 26.0, 13.0, pal.surface);
    ui.stroke(W - MARGIN - pill_w, 30.0, pill_w, 26.0, 13.0, 1.0, pal.border);
    ui.c.circle((W - MARGIN - pill_w + 14.0) * k, 43.0 * k, 3.5 * k, 0xFF5CC98A);
    ui.left(W - MARGIN - pill_w + 24.0, 30.0, pill_w - 28.0, 26.0, &version, Font::Small, pal.subtext);
    ui.sprite(frame(mochi.anim("idle"), t), &mochi.palette, MARGIN + 20.0, 62.0, 2.0, 1.0);
    ui.left(MARGIN + 50.0, 20.0, 300.0, 28.0, "Desktop Pets", Font::Title, pal.text);
    ui.left(MARGIN + 50.0, 46.0, 300.0, 20.0, "Little friends for your taskbar", Font::Small, pal.subtext);

    // on "What's new" no tab is lit
    let sel = TABS.iter().position(|&x| x == s.tab).unwrap_or(TABS.len());
    let seg = (W - 2.0 * MARGIN - 8.0) / TABS.len() as f32;
    ui.segmented(MARGIN, 84.0, seg, &TAB_NAMES, sel, &TABS.map(Hit::Tab), true);

    match s.tab {
        Tab::Pets => draw_pets(&mut ui, a, t),
        Tab::Activities => draw_activities(&mut ui, a),
        Tab::New => draw_whats_new(&mut ui, a, t),
        Tab::General => draw_general(&mut ui, a),
        Tab::Coding => draw_coding(&mut ui, a, s.copied),
        Tab::About => draw_about(&mut ui, a, t),
    }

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
            DrawTextW(dc, ws.as_ptr(), ws.len() as i32, &mut r, tx.flags | DT_NOPREFIX);
        }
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

fn draw_pets(ui: &mut Ui, a: &App, t: f32) {
    let top = 140.0;
    // a sixth column keeps more than twenty pets on one screen
    let six = a.sheets.len() > 20;
    let cols = if six { 6 } else { 5 };
    let rows = a.sheets.len().div_ceil(cols);
    // past three rows the cards get shorter so every pet still fits
    let compact = rows > 3;
    let gap = if compact { 10.0 } else { 12.0 };
    let cw = (W - 2.0 * MARGIN - (cols - 1) as f32 * gap) / cols as f32;
    let ch = if compact { 124.0 } else { 164.0 };
    // each pet stands on a little stage at the top of its card and is clipped
    // to it, so nothing it does spills out over the card's edges
    let (stage_h, name_y, bio_y, bio_h, line_y, mid_y) =
        if compact { (62.0, 70.0, 88.0, 14.0, 105.0, 114.0) } else { (76.0, 86.0, 106.0, 30.0, 139.0, 151.0) };
    let bio_flags =
        if compact { DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS } else { DT_CENTER | DT_WORDBREAK | DT_END_ELLIPSIS };
    // narrower cards get a little less padding and smaller hearts, so the
    // switch still has room of its own on the right
    let pad = if six { 10.0 } else { 14.0 };
    let inset = 6.0;
    let (heart_scale, heart_step) = if six { (1.5, 10.5) } else { (2.0, 14.0) };
    let (sw, sh) = if compact { (32.0, 18.0) } else { (34.0, 20.0) };
    let pal = ui.pal;
    let heart = a.fx.anim("heart");
    for (i, sheet) in a.sheets.iter().enumerate() {
        let x = MARGIN + (i % cols) as f32 * (cw + gap);
        let y = top + (i / cols) as f32 * (ch + gap);
        let on = a.cfg.pets.contains(&sheet.id);
        let hover = ui.hit(x, y, cw, ch, Hit::Pet(i));
        // a hovered card rises a little off the page
        let y = if hover { y - 2.0 } else { y };
        ui.shadow(x, y, cw, ch, 14.0, if hover { 6.0 } else { 3.0 });
        let fill = if hover { pal.surface_hover } else { pal.surface };
        ui.rrect(x, y, cw, ch, 14.0, fill);
        if on {
            ui.stroke(x, y, cw, ch, 14.0, 2.0, pal.accent);
        } else {
            ui.stroke(x, y, cw, ch, 14.0, 1.0, pal.border);
        }

        // the stage, tinted with the pet's own colour; paler while it's home
        let (sx, sy, sw_, sh_) = (x + inset, y + inset, cw - 2.0 * inset, stage_h);
        let tint = body_colour(sheet);
        ui.rrect(sx, sy, sw_, sh_, 10.0, mix(fill, tint, if on { 0.22 } else { 0.1 }));
        let k = ui.k;
        let feet = sy + sh_ - 6.0;
        ui.c.ellipse((x + cw / 2.0) * k, (feet - 1.0) * k, 18.0 * k, 2.5 * k, pal.shadow | 0x1400_0000);
        // chosen pets look around and cheer when you point at them; the rest
        // nap until you pick them
        let (anim, alpha) = match (on, hover) {
            (_, true) if sheet.has("happy") => ("happy", 1.0),
            (true, _) => ("idle", 1.0),
            (false, _) => ("sleep", 0.75),
        };
        // stagger the animations so the cards don't move in lockstep
        let f = frame(sheet.anim(anim), t + i as f32 * 0.37);
        let scale = (3.0 * k).round().max(1.0);
        let left = ((x + cw / 2.0) * k - f.w as f32 * scale / 2.0).round();
        let clip = [(sx * k).ceil() as i32, (sy * k).ceil() as i32, ((sx + sw_) * k) as i32, ((sy + sh_) * k) as i32];
        ui.c.sprite_clipped(f, &sheet.palette, left, (feet * k).round(), scale, 1.0, 1.0, false, alpha, clip);

        ui.center(x + 6.0, y + name_y, cw - 12.0, 20.0, &sheet.name, Font::Heading, pal.text);
        ui.text(x + pad, y + bio_y, cw - 2.0 * pad, bio_h, first_sentence(&sheet.bio), Font::Small, pal.subtext, bio_flags);

        // footer: hearts on the left, the switch on the right, set apart from the text
        ui.divider(x + pad, y + line_y, cw - 2.0 * pad);
        let mid = y + mid_y;

        // happiness, one heart per fifth
        let happy = a
            .pets
            .iter()
            .find(|p| p.pet.id == sheet.id)
            .map(|p| p.pet.happiness)
            .or_else(|| a.saved.happiness.get(&sheet.id).copied())
            .unwrap_or(70.0);
        let full = (happy / 20.0).round() as usize;
        let hh = heart.frames[0].h as f32 * heart_scale;
        for hi in 0..5 {
            let alpha = if hi < full { 1.0 } else { 0.22 };
            let hx = x + pad + heart_step / 2.0 + hi as f32 * heart_step;
            ui.sprite(&heart.frames[0], &a.fx.palette, hx, mid + hh / 2.0, heart_scale, alpha);
        }
        ui.switch(x + cw - pad - sw, mid - sh / 2.0, sw, sh, on, Hit::Pet(i));
    }
    ui.center(
        MARGIN,
        top + rows as f32 * (ch + gap) + 2.0,
        W - 2.0 * MARGIN,
        20.0,
        "Click a pet to bring it out or send it home. Hearts show how happy it is.",
        Font::Small,
        pal.subtext,
    );
}

fn row_label(ui: &mut Ui, y: f32, h: f32, label: &str) {
    let c = ui.pal.text;
    ui.left(MARGIN + 20.0, y, 280.0, h, label, Font::Body, c);
}

fn draw_general(ui: &mut Ui, a: &App) {
    let pal = ui.pal;
    let x = MARGIN;
    let w = W - 2.0 * MARGIN;
    let right = x + w - 20.0;
    let row = 52.0;
    let mut y = 140.0;
    ui.card(x, y, w, row * 6.0);

    // theme
    row_label(ui, y, row, "Theme");
    let themes = [Theme::System, Theme::Light, Theme::Dark];
    let sel = themes.iter().position(|&t| t == a.cfg.theme).unwrap_or(0);
    ui.segmented(right - 3.0 * 74.0 - 8.0, y + 8.0, 74.0, &["System", "Light", "Dark"], sel, &themes.map(Hit::Theme), false);
    y += row;
    ui.divider(x + 20.0, y, w - 40.0);

    // size slider
    row_label(ui, y, row, "Pet size");
    let tw = 200.0;
    let tx = right - tw;
    let steps = (SIZE_MAX - SIZE_MIN) as f32;
    let at = (a.cfg.size - SIZE_MIN) as f32 / steps;
    let hover = ui.hit(tx - 10.0, y + 10.0, tw + 20.0, 32.0, Hit::Size);
    ui.rrect(tx, y + 24.0, tw, 4.0, 2.0, pal.track);
    ui.rrect(tx, y + 24.0, tw * at, 4.0, 2.0, pal.accent);
    for i in 0..=(SIZE_MAX - SIZE_MIN) {
        let dx = tx + tw * i as f32 / steps;
        let k = ui.k;
        let c = if i as f32 / steps <= at { pal.accent } else { pal.track };
        ui.c.circle(dx * k, (y + 26.0) * k, 3.0 * k, c);
    }
    let k = ui.k;
    let kx = tx + tw * at;
    ui.c.circle(kx * k, (y + 26.0) * k, if hover { 10.0 } else { 9.0 } * k, pal.accent);
    ui.c.circle(kx * k, (y + 26.0) * k, 6.0 * k, pal.surface);
    ui.left(tx - 70.0, y, 60.0, row, &format!("{}x", a.cfg.size), Font::Body, pal.subtext);
    y += row;
    ui.divider(x + 20.0, y, w - 40.0);

    let toggles = [
        ("Start with Windows", util::autostart_enabled(), Hit::Autostart),
        ("Hide during fullscreen games and videos", a.cfg.hide_in_fullscreen, Hit::HideFullscreen),
        ("Let clicks pass through the pets", a.cfg.ghost, Hit::Ghost),
    ];
    for (label, on, hit) in toggles {
        row_label(ui, y, row, label);
        ui.toggle(right - 40.0, y + 15.0, on, hit);
        y += row;
        ui.divider(x + 20.0, y, w - 40.0);
    }

    row_label(ui, y, row, "Break reminder");
    let sel = BREAK_CHOICES.iter().position(|&m| m == a.cfg.break_minutes).unwrap_or(0);
    ui.segmented(
        right - 4.0 * 60.0 - 8.0,
        y + 8.0,
        60.0,
        &["Off", "30 min", "45 min", "60 min"],
        sel,
        &BREAK_CHOICES.map(Hit::Break),
        false,
    );

    // sounds get a card of their own
    y += row + 16.0;
    ui.card(x, y, w, row * 2.0);
    row_label(ui, y, row, "Pet sounds");
    ui.toggle(right - 40.0, y + 15.0, a.cfg.sounds, Hit::Sounds);
    y += row;
    ui.divider(x + 20.0, y, w - 40.0);
    row_label(ui, y, row, "Sound volume");
    ui.segmented(
        right - 3.0 * 74.0 - 8.0,
        y + 8.0,
        74.0,
        &["Quiet", "Medium", "Loud"],
        a.cfg.sound_volume,
        &[Hit::Volume(0), Hit::Volume(1), Hit::Volume(2)],
        false,
    );
}

fn draw_coding(ui: &mut Ui, a: &App, copied: Option<(Tool, Instant)>) {
    let pal = ui.pal;
    let x = MARGIN;
    let w = W - 2.0 * MARGIN;
    let right = x + w - 20.0;
    let mut y = 140.0;
    ui.left(x + 4.0, y, 300.0, 22.0, "Coding buddies", Font::Heading, pal.text);
    ui.left(x + 4.0, y + 22.0, w, 20.0, "Pick a pet for each coding tool. It gets to work when the tool does.", Font::Small, pal.subtext);
    y += 50.0;
    let brow = 72.0;
    ui.card(x, y, w, brow * Tool::ALL.len() as f32);
    for (n, tool) in Tool::ALL.into_iter().enumerate() {
        let ry = y + brow * n as f32;
        if n > 0 {
            ui.divider(x + 20.0, ry, w - 40.0);
        }
        ui.left(x + 20.0, ry + 12.0, 300.0, 24.0, tool.label(), Font::Body, pal.text);
        ui.left(x + 20.0, ry + 36.0, 320.0, 20.0, hooks::setup_hint(tool), Font::Small, pal.subtext);

        let bw = 150.0;
        let by = ry + 20.0;
        let is_copied = matches!(copied, Some((t, at)) if t == tool && at.elapsed().as_secs_f32() < 2.0);
        ui.button(right - bw, by, bw, if is_copied { "Copied" } else { "Copy setup" }, Hit::CopyHooks(tool), false);

        let id = a.cfg.tool_pet(tool);
        let name = a.sheet_index(id).map_or("Nobody", |i| a.sheets[i].name.as_str());
        let px = right - bw - 16.0 - 150.0;
        ui.button(px, by, 32.0, "‹", Hit::ToolPrev(tool), false);
        ui.center(px + 32.0, by, 86.0, 32.0, name, Font::Body, pal.text);
        ui.button(px + 118.0, by, 32.0, "›", Hit::ToolNext(tool), false);
    }
    y += brow * Tool::ALL.len() as f32 + 10.0;
    ui.text(
        x + 4.0,
        y,
        w - 8.0,
        36.0,
        "Copy setup puts the text on your clipboard. Paste it where the line under each tool says, then restart that tool.",
        Font::Small,
        pal.subtext,
        DT_LEFT | DT_WORDBREAK,
    );
}

fn draw_activities(ui: &mut Ui, a: &App) {
    let pal = ui.pal;
    let x = MARGIN;
    let w = W - 2.0 * MARGIN;
    let mut y = 140.0;
    ui.left(x + 4.0, y, 400.0, 22.0, "What your pets do", Font::Heading, pal.text);
    ui.left(x + 4.0, y + 22.0, w, 20.0, "Turn each of these on or off. It changes right away for every pet.", Font::Small, pal.subtext);
    y += 50.0;
    // two columns, read across: each switch sits at the right of its own cell
    let rows = Behavior::ALL.len().div_ceil(2);
    // a little tighter once there are seven rows, so the note still fits
    let row = if rows > 6 { 60.0 } else { 66.0 };
    let lift = 66.0 - row;
    let col = w / 2.0;
    ui.card(x, y, w, row * rows as f32);
    for r in 1..rows {
        ui.divider(x + 20.0, y + row * r as f32, w - 40.0);
    }
    ui.c.fill_rect(
        ((x + col) * ui.k) as i32,
        ((y + 14.0) * ui.k) as i32,
        ui.k.max(1.0) as i32,
        ((row * rows as f32 - 28.0) * ui.k) as i32,
        pal.border,
    );
    for (n, b) in Behavior::ALL.into_iter().enumerate() {
        let cx = x + col * (n % 2) as f32;
        let ry = y + row * (n / 2) as f32;
        let tw = col - 20.0 - 40.0 - 36.0;
        ui.left(cx + 20.0, ry + 10.0 - lift / 2.0, tw, 22.0, b.title(), Font::Body, pal.text);
        ui.text(cx + 20.0, ry + 32.0 - lift, tw, 32.0, b.about(), Font::Small, pal.subtext, DT_LEFT | DT_WORDBREAK);
        ui.toggle(cx + col - 20.0 - 40.0, ry + 22.0 - lift / 2.0, a.cfg.does(b), Hit::Does(b));
    }
    y += row * rows as f32 + 12.0;
    ui.text(
        x + 4.0,
        y,
        w - 8.0,
        36.0,
        "Dancing only looks at how loud your speakers are, like the volume meter does. Joining in stays off until you turn it on, and then only looks at the name and title of the app you're using. Nothing is recorded, saved or sent anywhere.",
        Font::Small,
        pal.subtext,
        DT_LEFT | DT_WORDBREAK,
    );
}

fn draw_whats_new(ui: &mut Ui, a: &App, t: f32) {
    let pal = ui.pal;
    let x = MARGIN;
    let w = W - 2.0 * MARGIN;
    let mut y = 140.0;
    ui.left(x + 4.0, y, w, 28.0, &format!("What's new in {}", env!("CARGO_PKG_VERSION")), Font::Title, pal.text);
    ui.left(
        x + 4.0,
        y + 28.0,
        w,
        20.0,
        "Pom and Onyx join the gang, pets have moods and hobbies now, and they join in with more of your apps.",
        Font::Small,
        pal.subtext,
    );
    y += 62.0;

    // the two new pets share the big card
    let ch = 150.0;
    ui.card(x, y, w, ch);
    let k = ui.k;
    let (mx, my) = (x + 104.0, y + ch / 2.0);
    ui.c.circle(mx * k, my * k, 70.0 * k, (0x2E << 24) | (pal.accent & 0xFFFFFF));
    let new_pets = [("pom", "Pom"), ("onyx", "Onyx")];
    let found = new_pets.map(|(id, _)| a.sheets.iter().position(|s| s.id == id));
    for (n, i) in found.iter().enumerate() {
        if let Some(sheet) = i.map(|i| &a.sheets[i]) {
            // Pom bounces, Onyx sits and wags, a beat apart
            let (anim, hop) = if n == 0 { ("happy", (t * 3.0).sin().abs()) } else { ("idle", 0.0) };
            let cx = mx - 34.0 + 68.0 * n as f32;
            ui.sprite(frame(sheet.anim(anim), t + n as f32 * 0.4), &sheet.palette, cx, my + 30.0 - hop * 8.0, 3.0, 1.0);
        }
    }
    let tx = x + 210.0;
    ui.left(tx, y + 20.0, w - 230.0, 24.0, "Meet Pom and Onyx", Font::Heading, pal.text);
    ui.text(
        tx,
        y + 46.0,
        w - 240.0,
        40.0,
        "Pom is a round mint puff that bounces and rolls everywhere. Onyx is a black wolf pup with ice-blue eyes who howls at the moon.",
        Font::Small,
        pal.subtext,
        DT_LEFT | DT_WORDBREAK,
    );
    let mut bx = tx;
    for ((id, name), i) in new_pets.into_iter().zip(found) {
        let Some(i) = i else { continue };
        if a.cfg.pets.iter().any(|p| p == id) {
            ui.left(bx, y + 106.0, 140.0, 20.0, &format!("{name} is out"), Font::Small, pal.subtext);
        } else {
            ui.button(bx, y + 100.0, 130.0, &format!("Add {name}"), Hit::Pet(i), true);
        }
        bx += 142.0;
    }
    y += ch + 14.0;

    let rows = [
        ("heart", "Moods", "Pets get cheerful, bored, lonely, sleepy or grumpy. Hover the tray icon to see how they feel."),
        ("flower", "Hobbies", "Football, paper planes, gardening, reading and humming. Grumpy ones need a treat."),
        (
            "notepad",
            "More apps to join in with",
            "They paint while you draw, write while you write, read with you and keep quiet on calls.",
        ),
        ("note", "Sixteen new sounds", "Howls, kicks, coos, hums, snores and more, all a little softer than before."),
    ];
    let row = 56.0;
    ui.card(x, y, w, row * rows.len() as f32);
    for (n, (fx, title, about)) in rows.into_iter().enumerate() {
        let ry = y + row * n as f32;
        if n > 0 {
            ui.divider(x + 20.0, ry, w - 40.0);
        }
        let anim = a.fx.anim(fx);
        ui.sprite(frame(anim, t + n as f32 * 0.3), &a.fx.palette, x + 40.0, ry + row / 2.0 + 10.0, 3.0, 1.0);
        ui.left(x + 72.0, ry + 8.0, w - 100.0, 22.0, title, Font::Body, pal.text);
        ui.left(x + 72.0, ry + 29.0, w - 100.0, 20.0, about, Font::Small, pal.subtext);
    }
    y += row * rows.len() as f32 + 16.0;
    ui.button(x + w - 140.0, y, 140.0, "Got it", Hit::GotIt, true);
    ui.button(x + w - 140.0 - 12.0 - 140.0, y, 140.0, "Play time", Hit::PlayNow, false);
    ui.button(x + w - 292.0 - 12.0 - 170.0, y, 170.0, "Activity settings", Hit::Tab(Tab::Activities), false);
}

fn draw_about(ui: &mut Ui, a: &App, t: f32) {
    let pal = ui.pal;
    let cx = W / 2.0;
    let k = ui.k;
    ui.c.circle(cx * k, 206.0 * k, 66.0 * k, (0x2E << 24) | (pal.accent & 0xFFFFFF));
    let mochi = &a.sheets[a.sheet_index("mochi").unwrap_or(0)];
    ui.sprite(frame(mochi.anim("idle"), t), &mochi.palette, cx, 256.0, 6.0, 1.0);

    ui.center(0.0, 282.0, W, 36.0, "Desktop Pets", Font::Big, pal.text);
    ui.center(0.0, 318.0, W, 22.0, &format!("Version {}", env!("CARGO_PKG_VERSION")), Font::Body, pal.subtext);
    ui.center(0.0, 342.0, W, 22.0, "Made by M.H. Afifi", Font::Body, pal.text);
    let hover = ui.hit(cx - 150.0, 366.0, 300.0, 22.0, Hit::Repo);
    let link = if hover { mix(pal.accent, pal.text, 0.25) } else { pal.accent };
    ui.center(0.0, 366.0, W, 22.0, "github.com/M-H-AFIFI/desktop-pets", Font::Body, link);

    let x = MARGIN;
    let w = W - 2.0 * MARGIN;
    let y = 410.0;
    ui.card(x, y, w, 128.0);
    let ver = |tag: &str| tag.trim_start_matches('v').to_string();
    let (title, sub) = match &a.update {
        UpdateState::Available { tag, .. } => {
            (format!("Version {} is available", ver(tag)), "Your pets and settings stay as they are.".to_string())
        }
        UpdateState::Downloading { tag, pct, .. } => (format!("Downloading version {}…", ver(tag)), format!("{pct}%")),
        UpdateState::Installing { tag } => {
            (format!("Installing version {}…", ver(tag)), "Desktop Pets will open again in a moment.".into())
        }
        UpdateState::DownloadFailed { tag, .. } => {
            (format!("Couldn't download version {}", ver(tag)), "Try again, or get it from the release page.".into())
        }
        UpdateState::UpToDate => ("You're up to date".into(), "This is the newest release.".into()),
        UpdateState::Checking => ("Checking for updates…".into(), "Asking GitHub for the latest release.".into()),
        UpdateState::Failed => ("Couldn't check for updates".into(), "GitHub didn't answer. Try again later.".into()),
        UpdateState::Idle => ("Updates".into(), "Not checked yet.".into()),
    };
    let bx = x + w - 20.0 - 130.0;
    ui.left(x + 20.0, y + 12.0, 400.0, 22.0, &title, Font::Heading, pal.text);
    ui.left(x + 20.0, y + 34.0, 400.0, 20.0, &sub, Font::Small, pal.subtext);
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
    ui.divider(x + 20.0, y + 64.0, w - 40.0);
    row_label(ui, y + 64.0, 64.0, "Check for updates when the app starts");
    ui.toggle(x + w - 60.0, y + 85.0, a.cfg.check_updates, Hit::CheckUpdates);

    ui.center(0.0, 566.0, W, 20.0, "Released under the MIT License.", Font::Small, pal.subtext);
    let hover = ui.hit(cx - 150.0, 590.0, 140.0, 20.0, Hit::WhatsNew);
    let link = if hover { mix(pal.accent, pal.text, 0.25) } else { pal.accent };
    ui.center(cx - 150.0, 590.0, 140.0, 20.0, "See what's new", Font::Small, link);
    let hover = ui.hit(cx + 10.0, 590.0, 140.0, 20.0, Hit::Releases);
    let link = if hover { mix(pal.accent, pal.text, 0.25) } else { pal.accent };
    ui.center(cx + 10.0, 590.0, 140.0, 20.0, "Release notes", Font::Small, link);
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
                s.tab = t;
            }
        }
        Hit::Pet(i) => {
            let id = a.sheets[i].id.clone();
            a.toggle_pet(&id);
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
        Hit::Break(m) => {
            a.cfg.break_minutes = m;
            a.save_config();
        }
        Hit::Sounds => {
            a.cfg.sounds = !a.cfg.sounds;
            a.save_config();
            a.preview_sound();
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
            let exe = util::exe_path();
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
                s.tab = if hit == Hit::WhatsNew { Tab::New } else { Tab::Pets };
            }
        }
        Hit::UpdateNow | Hit::Later => {}
        Hit::PlayNow => {
            a.play_time();
            if let Some(s) = &mut a.settings {
                s.tab = Tab::Pets;
            }
        }
    }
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
        WM_TIMER => {
            let s = a.settings.as_ref().unwrap();
            if !matches!(s.tab, Tab::General | Tab::Coding | Tab::Activities) || s.copied.is_some() {
                InvalidateRect(hwnd, null(), 0);
            }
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
        WM_KEYDOWN => {
            let s = a.settings.as_mut().unwrap();
            let n = TABS.len();
            let i = TABS.iter().position(|&t| t == s.tab).unwrap_or(0);
            match wp as u16 {
                VK_ESCAPE => {
                    PostMessageW(hwnd, WM_CLOSE, 0, 0);
                }
                VK_LEFT => s.tab = TABS[(i + n - 1) % n],
                VK_RIGHT | VK_TAB => s.tab = TABS[(i + 1) % n],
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
            a.settings = None;
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
