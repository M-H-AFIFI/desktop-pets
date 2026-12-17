//! The little card that slides in above the clock when a new version is out.
//! It's drawn with the same bits as Settings and holds one of your pets, so
//! it looks like part of the app rather than a system nag. One click on
//! "Update now" downloads and installs it; "Later" puts it away until the
//! next time the app starts.

use std::ptr::{null, null_mut};
use std::time::Instant;

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::app::{app, App};
use super::dib::Dib;
use super::settings::{self, frame, Font, Fonts, Hit, Ui};
use super::theme::{self, colorref};
use super::util::{self, wide};
use crate::raster::{mix, Canvas};

const CLASS: &str = "DesktopPetsUpdate";
const W: f32 = 372.0;
const H: f32 = 136.0;
/// how long the card takes to fade in, in seconds
const FADE: f32 = 0.25;
const WM_MOUSELEAVE: u32 = 0x02A3;
const TIMER_FRAME: usize = 1;

pub struct Popup {
    pub hwnd: HWND,
    tag: String,
    dib: Dib,
    canvas: Canvas,
    dpi: u32,
    fonts: Fonts,
    hits: Vec<(RECT, Hit)>,
    hover: Option<Hit>,
    pressed: Option<Hit>,
    t0: Instant,
}

pub fn register(instance: HINSTANCE) {
    let name = wide(CLASS);
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: CS_HREDRAW | CS_VREDRAW | CS_DROPSHADOW,
        lpfnWndProc: Some(proc_),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: instance,
        hIcon: null_mut(),
        hCursor: unsafe { LoadCursorW(null_mut(), IDC_ARROW) },
        hbrBackground: null_mut(),
        lpszMenuName: null(),
        lpszClassName: name.as_ptr(),
        hIconSm: null_mut(),
    };
    unsafe { RegisterClassExW(&wc) };
}

/// Shows the card for `tag`. Returns false if the window couldn't be made,
/// so the caller can fall back to a tray balloon.
pub fn open(a: &mut App, tag: &str) -> bool {
    if let Some(p) = &mut a.popup {
        p.tag = tag.to_string();
        unsafe { InvalidateRect(p.hwnd, null(), 0) };
        return true;
    }
    unsafe {
        // the corner with the clock, on the main screen
        let mon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(mon, &mut mi);
        let (mut dpi, mut dy) = (96, 96);
        GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dpi, &mut dy);
        let k = dpi as f32 / 96.0;
        let (w, h) = ((W * k) as i32, (H * k) as i32);
        let gap = (12.0 * k) as i32;
        let wa = mi.rcWork;
        let (x, y) = (wa.right - w - gap, wa.bottom - h - gap);

        let class = wide(CLASS);
        let title = wide("Taskbar Companions update");
        let ex = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let hwnd = CreateWindowExW(ex, class.as_ptr(), title.as_ptr(), WS_POPUP, x, y, w, h, null_mut(), null_mut(), a.instance, null());
        if hwnd.is_null() {
            return false;
        }
        // rounded corners on Windows 11; older versions keep it square
        let round: i32 = 2;
        DwmSetWindowAttribute(hwnd, 33, (&round as *const i32).cast(), 4);
        SetLayeredWindowAttributes(hwnd, 0, 0, LWA_ALPHA);
        a.popup = Some(Popup {
            hwnd,
            tag: tag.to_string(),
            dib: Dib::new(1, 1),
            canvas: Canvas::new(1, 1),
            dpi,
            fonts: Fonts::new(k),
            hits: Vec::new(),
            hover: None,
            pressed: None,
            t0: Instant::now(),
        });
        // fast at first for the fade, then just enough to keep the pet moving
        SetTimer(hwnd, TIMER_FRAME, 16, None);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    true
}

pub fn close(a: &mut App) {
    if let Some(p) = a.popup.take() {
        unsafe { DestroyWindow(p.hwnd) };
    }
}

fn draw(p: &mut Popup, a: &App) {
    let mut cr = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe { GetClientRect(p.hwnd, &mut cr) };
    let (w, h) = (cr.right.max(1), cr.bottom.max(1));
    let pal = theme::palette(a.dark);
    p.canvas.resize(w, h);
    p.canvas.clear(pal.surface);
    let t = p.t0.elapsed().as_secs_f32();
    let k = p.dpi as f32 / 96.0;
    let mut ui = Ui { c: &mut p.canvas, k, pal, texts: Vec::new(), hits: Vec::new(), hover: p.hover, view: None };

    ui.stroke(0.5, 0.5, W - 1.0, H - 1.0, 8.0, 1.0, pal.border);

    // a pet you know, cheering on a little stage
    let id = a.cfg.pets.first().map(String::as_str).unwrap_or("mochi");
    let sheet = &a.sheets[a.sheet_index(id).or_else(|| a.sheet_index("mochi")).unwrap_or(0)];
    let (sx, sy, sw, sh) = (14.0, 14.0, 92.0, H - 28.0);
    ui.rrect(sx, sy, sw, sh, 12.0, mix(pal.surface, pal.accent, 0.14));
    let feet = sy + sh - 12.0;
    ui.c.ellipse((sx + sw / 2.0) * k, (feet - 1.0) * k, 18.0 * k, 2.5 * k, pal.shadow | 0x1400_0000);
    let anim = if sheet.has("happy") { "happy" } else { "idle" };
    let f = frame(sheet.anim(anim), t);
    let scale = (3.0 * k).round().max(1.0);
    let left = ((sx + sw / 2.0) * k - f.w as f32 * scale / 2.0).round();
    let clip = [(sx * k).ceil() as i32, (sy * k).ceil() as i32, ((sx + sw) * k) as i32, ((sy + sh) * k) as i32];
    ui.c.sprite_clipped(f, &sheet.palette, left, (feet * k).round(), scale, 1.0, 1.0, false, 1.0, clip);

    let x = sx + sw + 14.0;
    let tw = W - x - 16.0;
    ui.left(x, 14.0, tw, 24.0, &format!("Version {} is ready", p.tag.trim_start_matches('v')), Font::Heading, pal.text);
    ui.text(
        x,
        40.0,
        tw,
        40.0,
        "New pets and fixes are waiting. Your pets and settings stay just as they are.",
        Font::Small,
        pal.subtext,
        DT_LEFT | DT_WORDBREAK | DT_END_ELLIPSIS,
    );
    let bw = (tw - 8.0) / 2.0;
    ui.button(x, H - 46.0, bw + 14.0, "Update now", Hit::UpdateNow, true);
    ui.button(x + bw + 22.0, H - 46.0, bw - 14.0, "Later", Hit::Later, false);

    p.hits = ui.hits;
    let texts = ui.texts;
    p.dib.fit(w, h);
    p.dib.load(&p.canvas);
    unsafe {
        let dc = p.dib.dc;
        SetBkMode(dc, TRANSPARENT as _);
        for tx in &texts {
            SelectObject(dc, p.fonts.get(tx.font));
            SetTextColor(dc, colorref(tx.color));
            let mut r = tx.r;
            let ws: Vec<u16> = tx.s.encode_utf16().collect();
            DrawTextW(dc, ws.as_ptr(), ws.len() as i32, &mut r, tx.flags | DT_NOPREFIX);
        }
    }
}

fn hit_at(p: &Popup, x: i32, y: i32) -> Option<Hit> {
    p.hits.iter().rev().find(|(r, _)| x >= r.left && x < r.right && y >= r.top && y < r.bottom).map(|&(_, h)| h)
}

unsafe extern "system" fn proc_(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let Some(a) = app() else { return DefWindowProcW(hwnd, msg, wp, lp) };
    if a.popup.as_ref().map(|p| p.hwnd) != Some(hwnd) {
        return DefWindowProcW(hwnd, msg, wp, lp);
    }
    let (x, y) = (util::get_x(lp), util::get_y(lp));
    match msg {
        WM_PAINT => {
            let mut p = a.popup.take().unwrap();
            draw(&mut p, a);
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            BitBlt(dc, 0, 0, p.dib.w, p.dib.h, p.dib.dc, 0, 0, SRCCOPY);
            EndPaint(hwnd, &ps);
            a.popup = Some(p);
            0
        }
        WM_ERASEBKGND => 1,
        WM_TIMER => {
            let p = a.popup.as_ref().unwrap();
            let t = p.t0.elapsed().as_secs_f32();
            if t < FADE + 0.05 {
                let alpha = (t / FADE).min(1.0);
                // ease out, so it settles in rather than stopping dead
                let alpha = 1.0 - (1.0 - alpha) * (1.0 - alpha);
                SetLayeredWindowAttributes(hwnd, 0, (alpha * 255.0) as u8, LWA_ALPHA);
            } else {
                SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA);
                SetTimer(hwnd, TIMER_FRAME, 120, None);
            }
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        WM_MOUSEMOVE => {
            let p = a.popup.as_mut().unwrap();
            let h = hit_at(p, x, y);
            if h != p.hover {
                p.hover = h;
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
            let p = a.popup.as_mut().unwrap();
            if p.hover.take().is_some() {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_SETCURSOR if util::loword(lp as usize) == HTCLIENT => {
            let hand = a.popup.as_ref().unwrap().hover.is_some();
            SetCursor(LoadCursorW(null_mut(), if hand { IDC_HAND } else { IDC_ARROW }));
            1
        }
        WM_LBUTTONDOWN => {
            let p = a.popup.as_mut().unwrap();
            p.pressed = hit_at(p, x, y);
            SetCapture(hwnd);
            0
        }
        WM_LBUTTONUP => {
            let p = a.popup.as_mut().unwrap();
            let pressed = p.pressed.take();
            let h = hit_at(p, x, y);
            ReleaseCapture();
            match h.filter(|&h| Some(h) == pressed) {
                Some(Hit::UpdateNow) => {
                    close(a);
                    // About shows the download as it goes
                    settings::open_about(a);
                    a.start_update();
                }
                Some(Hit::Later) => close(a),
                _ => {}
            }
            0
        }
        WM_KEYDOWN if wp as u16 == VK_ESCAPE => {
            close(a);
            0
        }
        WM_DESTROY => {
            if a.popup.as_ref().map(|p| p.hwnd) == Some(hwnd) {
                a.popup = None;
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
