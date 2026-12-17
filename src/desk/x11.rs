//! Linux: see-through pet windows on X11 (and XWayland), the tray through
//! StatusNotifierItem.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use x11rb::connection::{Connection, RequestConnection};
use x11rb::errors::ReplyOrIdError;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::screensaver::ConnectionExt as _;
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xproto::*;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;
use x11rb::NONE;

use super::sni::{self, Tray};
use super::{Backend, Cmd, Floor, Item, Pointer};
use crate::config::Display;
use crate::raster::Canvas;

x11rb::atom_manager! {
    Atoms: AtomsCookie {
        UTF8_STRING,
        _NET_ACTIVE_WINDOW,
        _NET_CLIENT_LIST,
        _NET_WM_NAME,
        _NET_WM_PID,
        _NET_WM_STATE,
        _NET_WM_STATE_FULLSCREEN,
        _NET_WM_STATE_DEMANDS_ATTENTION,
        _NET_WM_STATE_MAXIMIZED_VERT,
        _NET_WM_STATE_HIDDEN,
        _NET_WORKAREA,
        _NET_FRAME_EXTENTS,
        _GTK_FRAME_EXTENTS,
    }
}

/// How long to trust what we read about the screens and the compositor.
const CACHE: Duration = Duration::from_secs(2);
/// How long a tray menu pick can wait before the loop notices it.
const TRAY_POLL: Duration = Duration::from_millis(50);

struct Win {
    id: Window,
    gc: Gcontext,
    w: u16,
    h: u16,
    mapped: bool,
    clickable: bool,
    /// The parts of the picture that can be seen, row by row.
    shape: Vec<Rectangle>,
}

#[derive(Clone, Copy)]
struct Area {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    main: bool,
}

impl Area {
    fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    fn meet(&self, o: &Area) -> Option<Area> {
        let x = self.x.max(o.x);
        let y = self.y.max(o.y);
        let r = (self.x + self.w).min(o.x + o.w);
        let b = (self.y + self.h).min(o.y + o.h);
        (r > x && b > y).then_some(Area { x, y, w: r - x, h: b - y, main: o.main })
    }
}

pub struct X11 {
    conn: RustConnection,
    root: Window,
    screen_w: i32,
    screen_h: i32,
    depth: u8,
    visual: Visualid,
    colormap: Colormap,
    atoms: Atoms,
    cm_atom: Atom,
    has_shape: bool,
    has_randr: bool,
    has_idle: bool,
    wins: Vec<Option<Win>>,
    ours: HashSet<Window>,
    screens: Vec<Area>,
    /// Each lit-up output's area and refresh rate.
    rates: Vec<(Area, f32)>,
    work: Option<Area>,
    dpi: f32,
    screens_at: Option<Instant>,
    composited: bool,
    composited_at: Option<Instant>,
    asking: HashSet<Window>,
    tray: Tray,
    broken: bool,
}

impl X11 {
    pub fn new() -> Result<X11, Box<dyn std::error::Error>> {
        let (conn, num) = x11rb::connect(None)?;
        let screen = conn.setup().roots[num].clone();
        let root = screen.root;
        // a 32-bit visual gives the pets soft, see-through edges when a
        // compositor is running; without one the shape cuts them out instead
        let argb = screen
            .allowed_depths
            .iter()
            .filter(|d| d.depth == 32)
            .flat_map(|d| d.visuals.iter())
            .find(|v| v.class == VisualClass::TRUE_COLOR)
            .map(|v| v.visual_id);
        let (depth, visual, colormap) = match argb {
            Some(v) => {
                let cm = conn.generate_id()?;
                conn.create_colormap(ColormapAlloc::NONE, cm, root, v)?;
                (32, v, cm)
            }
            None => (screen.root_depth, screen.root_visual, screen.default_colormap),
        };
        let atoms = Atoms::new(&conn)?.reply()?;
        let cm_atom = conn.intern_atom(false, format!("_NET_WM_CM_S{num}").as_bytes())?.reply()?.atom;
        let has = |name: &'static str| conn.extension_information(name).ok().flatten().is_some();
        let has_shape = has(shape::X11_EXTENSION_NAME);
        let has_randr = has(x11rb::protocol::randr::X11_EXTENSION_NAME);
        let has_idle = has(x11rb::protocol::screensaver::X11_EXTENSION_NAME);
        let mut x = X11 {
            screen_w: screen.width_in_pixels as i32,
            screen_h: screen.height_in_pixels as i32,
            conn,
            root,
            depth,
            visual,
            colormap,
            atoms,
            cm_atom,
            has_shape,
            has_randr,
            has_idle,
            wins: Vec::new(),
            ours: HashSet::new(),
            screens: Vec::new(),
            work: None,
            dpi: 96.0,
            screens_at: None,
            rates: Vec::new(),
            composited: false,
            composited_at: None,
            asking: HashSet::new(),
            tray: Tray::new(),
            broken: false,
        };
        x.asking = x.asking_now();
        Ok(x)
    }

    fn win(&self, i: usize) -> Option<&Win> {
        self.wins.get(i).and_then(|w| w.as_ref())
    }

    fn composited(&mut self) -> bool {
        if !self.composited_at.is_some_and(|t| t.elapsed() < CACHE) {
            self.composited_at = Some(Instant::now());
            self.composited = self.depth == 32
                && self.conn.get_selection_owner(self.cm_atom).ok().and_then(|c| c.reply().ok()).is_some_and(|r| r.owner != NONE);
        }
        self.composited
    }

    fn prop32(&self, win: Window, prop: Atom, len: u32) -> Vec<u32> {
        self.conn
            .get_property(false, win, prop, AtomEnum::ANY, 0, len)
            .ok()
            .and_then(|c| c.reply().ok())
            .and_then(|r| r.value32().map(|v| v.collect()))
            .unwrap_or_default()
    }

    fn prop_bytes(&self, win: Window, prop: Atom, kind: Atom) -> Vec<u8> {
        self.conn.get_property(false, win, prop, kind, 0, 4096).ok().and_then(|c| c.reply().ok()).map(|r| r.value).unwrap_or_default()
    }

    fn read_screens(&mut self) {
        if self.screens_at.is_some_and(|t| t.elapsed() < CACHE) {
            return;
        }
        self.screens_at = Some(Instant::now());
        let mut screens = Vec::new();
        if self.has_randr {
            if let Some(r) = self.conn.randr_get_monitors(self.root, true).ok().and_then(|c| c.reply().ok()) {
                for m in r.monitors {
                    screens.push(Area { x: m.x as i32, y: m.y as i32, w: m.width as i32, h: m.height as i32, main: m.primary });
                }
            }
        }
        if screens.is_empty() {
            screens.push(Area { x: 0, y: 0, w: self.screen_w, h: self.screen_h, main: true });
        }
        self.screens = screens;
        self.rates = if self.has_randr { self.read_rates() } else { Vec::new() };
        let wa = self.prop32(self.root, self.atoms._NET_WORKAREA, 4);
        self.work = (wa.len() >= 4 && wa[2] > 0 && wa[3] > 0).then(|| Area {
            x: wa[0] as i32,
            y: wa[1] as i32,
            w: wa[2] as i32,
            h: wa[3] as i32,
            main: true,
        });
        let res = self.prop_bytes(self.root, AtomEnum::RESOURCE_MANAGER.into(), AtomEnum::STRING.into());
        self.dpi = xft_dpi(&String::from_utf8_lossy(&res)).unwrap_or(96.0);
    }

    /// The refresh rate of every output that's showing something, worked
    /// out from its video mode's timings the way xrandr does.
    fn read_rates(&self) -> Vec<(Area, f32)> {
        use x11rb::protocol::randr::ModeFlag;
        let Some(res) = self.conn.randr_get_screen_resources_current(self.root).ok().and_then(|c| c.reply().ok()) else {
            return Vec::new();
        };
        let mut rates = Vec::new();
        for &crtc in &res.crtcs {
            let Some(info) = self.conn.randr_get_crtc_info(crtc, res.config_timestamp).ok().and_then(|c| c.reply().ok()) else {
                continue;
            };
            let Some(mode) = res.modes.iter().find(|m| m.id == info.mode && info.mode != 0) else { continue };
            let lines = mode.htotal as f64 * mode.vtotal as f64;
            if lines <= 0.0 {
                continue;
            }
            let mut hz = mode.dot_clock as f64 / lines;
            let flags = u32::from(mode.mode_flags);
            if flags & u32::from(ModeFlag::DOUBLE_SCAN) != 0 {
                hz /= 2.0;
            }
            if flags & u32::from(ModeFlag::INTERLACE) != 0 {
                hz *= 2.0;
            }
            let area = Area { x: info.x as i32, y: info.y as i32, w: info.width as i32, h: info.height as i32, main: false };
            rates.push((area, hz as f32));
        }
        rates
    }

    fn active(&self) -> Option<Window> {
        let w = *self.prop32(self.root, self.atoms._NET_ACTIVE_WINDOW, 1).first()?;
        (w != NONE && !self.ours.contains(&w)).then_some(w)
    }

    fn has_state(&self, win: Window, state: Atom) -> bool {
        self.prop32(win, self.atoms._NET_WM_STATE, 32).contains(&state)
    }

    fn asking_now(&self) -> HashSet<Window> {
        self.prop32(self.root, self.atoms._NET_CLIENT_LIST, 1024)
            .into_iter()
            .filter(|&w| self.has_state(w, self.atoms._NET_WM_STATE_DEMANDS_ATTENTION))
            .collect()
    }

    fn title(&self, win: Window) -> String {
        let utf8 = self.prop_bytes(win, self.atoms._NET_WM_NAME, self.atoms.UTF8_STRING);
        let raw = if utf8.is_empty() { self.prop_bytes(win, AtomEnum::WM_NAME.into(), AtomEnum::ANY.into()) } else { utf8 };
        String::from_utf8_lossy(&raw).chars().filter(|c| !c.is_control()).take(300).collect()
    }

    fn program(&self, win: Window) -> String {
        if let Some(&pid) = self.prop32(win, self.atoms._NET_WM_PID, 1).first() {
            if let Ok(p) = std::fs::read_link(format!("/proc/{pid}/exe")) {
                return p.to_string_lossy().into_owned();
            }
        }
        // WM_CLASS holds two names; the second is the program's class
        let class = self.prop_bytes(win, AtomEnum::WM_CLASS.into(), AtomEnum::STRING.into());
        class.split(|&b| b == 0).rfind(|s| !s.is_empty()).map(|s| String::from_utf8_lossy(s).into_owned()).unwrap_or_default()
    }

    fn apply_shape(&self, win: &Win, composited: bool) {
        if !self.has_shape {
            return;
        }
        let rects: &[Rectangle] = &win.shape;
        if composited {
            let _ = self.conn.shape_mask(shape::SO::SET, shape::SK::BOUNDING, win.id, 0, 0, NONE);
        } else {
            let _ = self.conn.shape_rectangles(shape::SO::SET, shape::SK::BOUNDING, ClipOrdering::UNSORTED, win.id, 0, 0, rects);
        }
        // clicks land only on the pet itself, never on its empty corners
        let input: &[Rectangle] = if win.clickable { rects } else { &[] };
        let _ = self.conn.shape_rectangles(shape::SO::SET, shape::SK::INPUT, ClipOrdering::UNSORTED, win.id, 0, 0, input);
    }

    fn put(&self, win: &Win, canvas: &Canvas) {
        let w = canvas.w.max(1) as usize;
        let rows_per = ((self.conn.maximum_request_bytes().saturating_sub(64)) / (w * 4)).max(1);
        let mut y = 0usize;
        let h = canvas.h.max(0) as usize;
        while y < h {
            let n = rows_per.min(h - y);
            let data: Vec<u8> = if self.depth == 32 {
                canvas.px[y * w..(y + n) * w].iter().flat_map(|p| p.to_le_bytes()).collect()
            } else {
                // no alpha channel: keep the colour, the shape hides the rest
                canvas.px[y * w..(y + n) * w].iter().flat_map(|p| (p | 0xff00_0000).to_le_bytes()).collect()
            };
            let _ = self.conn.put_image(ImageFormat::Z_PIXMAP, win.id, win.gc, w as u16, n as u16, 0, y as i16, 0, self.depth, &data);
            y += n;
        }
    }
}

/// The parts of a picture that can be seen, as one rectangle per run of
/// pixels in each row.
fn visible_runs(c: &Canvas) -> Vec<Rectangle> {
    let mut out = Vec::new();
    for y in 0..c.h {
        let row = &c.px[(y * c.w) as usize..((y + 1) * c.w) as usize];
        let mut x = 0;
        while x < c.w {
            if row[x as usize] >> 24 < 0x60 {
                x += 1;
                continue;
            }
            let start = x;
            while x < c.w && row[x as usize] >> 24 >= 0x60 {
                x += 1;
            }
            out.push(Rectangle { x: start as i16, y: y as i16, width: (x - start) as u16, height: 1 });
        }
    }
    // join a run with the same run on the row above, so a pet is a few
    // dozen rectangles rather than hundreds
    let mut merged: Vec<Rectangle> = Vec::with_capacity(out.len());
    for r in out {
        if let Some(m) = merged.iter_mut().rev().take(64).find(|m| m.x == r.x && m.width == r.width && m.y + m.height as i16 == r.y) {
            m.height += 1;
        } else {
            merged.push(r);
        }
    }
    merged
}

fn xft_dpi(res: &str) -> Option<f32> {
    res.lines().find_map(|l| l.strip_prefix("Xft.dpi:")).and_then(|v| v.trim().parse::<f32>().ok()).filter(|d| *d >= 48.0 && *d <= 480.0)
}

impl Backend for X11 {
    fn new_window(&mut self, _title: &str) -> usize {
        let make = || -> Result<Win, ReplyOrIdError> {
            let id = self.conn.generate_id()?;
            let aux = CreateWindowAux::new()
                .background_pixel(0)
                .border_pixel(0)
                .colormap(self.colormap)
                .override_redirect(1)
                .event_mask(EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE);
            self.conn.create_window(self.depth, id, self.root, 0, 0, 1, 1, 0, WindowClass::INPUT_OUTPUT, self.visual, &aux)?;
            let _ = self.conn.change_property8(
                PropMode::REPLACE,
                id,
                AtomEnum::WM_CLASS,
                AtomEnum::STRING,
                b"desktop-pets\0Taskbar Companions\0",
            );
            let gc = self.conn.generate_id()?;
            self.conn.create_gc(gc, id, &CreateGCAux::new())?;
            Ok(Win { id, gc, w: 1, h: 1, mapped: false, clickable: true, shape: Vec::new() })
        };
        let win = match make() {
            Ok(w) => Some(w),
            Err(_) => {
                self.broken = true;
                None
            }
        };
        if let Some(w) = &win {
            self.ours.insert(w.id);
        }
        self.wins.push(win);
        self.wins.len() - 1
    }

    fn show(&mut self, i: usize, canvas: &Canvas, x: i32, y: i32) {
        let composited = self.composited();
        let Some(Some(win)) = self.wins.get_mut(i) else { return };
        let (w, h) = (canvas.w.max(1) as u16, canvas.h.max(1) as u16);
        let aux = ConfigureWindowAux::new().x(x).y(y).width(w as u32).height(h as u32);
        let _ = self.conn.configure_window(win.id, &aux);
        win.w = w;
        win.h = h;
        win.shape = visible_runs(canvas);
        let was_mapped = win.mapped;
        win.mapped = true;
        let win = self.wins[i].as_ref().expect("just checked");
        self.apply_shape(win, composited);
        if !was_mapped {
            let _ = self.conn.map_window(win.id);
        }
        self.put(win, canvas);
        let _ = self.conn.flush();
    }

    fn move_to(&mut self, i: usize, x: i32, y: i32) {
        if let Some(win) = self.win(i) {
            let _ = self.conn.configure_window(win.id, &ConfigureWindowAux::new().x(x).y(y));
            let _ = self.conn.flush();
        }
    }

    fn set_visible(&mut self, i: usize, on: bool) {
        let Some(Some(win)) = self.wins.get_mut(i) else { return };
        if on == win.mapped {
            return;
        }
        win.mapped = on;
        let id = win.id;
        let _ = if on { self.conn.map_window(id) } else { self.conn.unmap_window(id) };
        let _ = self.conn.flush();
    }

    fn set_clickable(&mut self, i: usize, on: bool) {
        let composited = self.composited();
        let Some(Some(win)) = self.wins.get_mut(i) else { return };
        if win.clickable == on {
            return;
        }
        win.clickable = on;
        let win = self.wins[i].as_ref().expect("just checked");
        self.apply_shape(win, composited);
        let _ = self.conn.flush();
    }

    fn raise(&mut self, i: usize) {
        if let Some(win) = self.win(i) {
            let _ = self.conn.configure_window(win.id, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE));
            let _ = self.conn.flush();
        }
    }

    fn close(&mut self, i: usize) {
        if let Some(Some(win)) = self.wins.get_mut(i).map(Option::take) {
            self.ours.remove(&win.id);
            let _ = self.conn.free_gc(win.gc);
            let _ = self.conn.destroy_window(win.id);
            let _ = self.conn.flush();
        }
    }

    fn pointer(&mut self) -> Pointer {
        match self.conn.query_pointer(self.root).ok().and_then(|c| c.reply().ok()) {
            Some(p) => Pointer {
                x: p.root_x as i32,
                y: p.root_y as i32,
                left: p.mask.contains(KeyButMask::BUTTON1),
                right: p.mask.contains(KeyButMask::BUTTON3),
            },
            None => {
                self.broken = true;
                Pointer { x: 0, y: 0, left: false, right: false }
            }
        }
    }

    fn displays(&mut self) -> Vec<Display> {
        self.read_screens();
        self.screens.iter().map(|s| Display { x: s.x, y: s.y, w: s.w, h: s.h, main: s.main }).collect()
    }

    fn floor_at(&mut self, x: i32, y: i32, size: u32) -> Floor {
        self.read_screens();
        let screen = self
            .screens
            .iter()
            .find(|s| s.contains(x, y))
            .or_else(|| self.screens.iter().min_by_key(|s| (s.x + s.w / 2 - x).abs() + (s.y + s.h / 2 - y).abs()))
            .copied()
            .unwrap_or(Area { x: 0, y: 0, w: self.screen_w, h: self.screen_h, main: true });
        // the work area covers every screen at once; it only tells us about
        // panels where it overlaps this one
        let area = self.work.and_then(|w| w.meet(&screen)).unwrap_or(screen);
        let scale = (size as f32 * self.dpi / 96.0).round().max(1.0);
        Floor { left: area.x as f32, right: (area.x + area.w) as f32, y: (area.y + area.h) as f32, scale }
    }

    fn idle_secs(&mut self) -> f32 {
        if !self.has_idle {
            return 0.0;
        }
        self.conn
            .screensaver_query_info(self.root)
            .ok()
            .and_then(|c| c.reply().ok())
            .map(|r| r.ms_since_user_input as f32 / 1000.0)
            .unwrap_or(0.0)
    }

    fn foreground_app(&mut self) -> Option<(String, String)> {
        let w = self.active()?;
        let program = self.program(w);
        if program.is_empty() {
            return None;
        }
        Some((program, self.title(w)))
    }

    fn front_window(&mut self) -> Option<Option<(i32, i32, i32)>> {
        let w = self.prop32(self.root, self.atoms._NET_ACTIVE_WINDOW, 1).first().copied().unwrap_or(NONE);
        if self.ours.contains(&w) {
            return None;
        }
        if w == NONE {
            return Some(None);
        }
        let a = self.atoms;
        let states = self.prop32(w, a._NET_WM_STATE, 32);
        if [a._NET_WM_STATE_MAXIMIZED_VERT, a._NET_WM_STATE_FULLSCREEN, a._NET_WM_STATE_HIDDEN].iter().any(|s| states.contains(s)) {
            return Some(None);
        }
        let geo = self.conn.get_geometry(w).ok().and_then(|c| c.reply().ok());
        let at = self.conn.translate_coordinates(w, self.root, 0, 0).ok().and_then(|c| c.reply().ok());
        let (Some(geo), Some(at)) = (geo, at) else { return Some(None) };
        let (mut left, mut top) = (at.dst_x as i32, at.dst_y as i32);
        let mut right = left + geo.width as i32;
        // the window manager's title bar sits above the window itself...
        if let [l, r, t, _] = self.prop32(w, a._NET_FRAME_EXTENTS, 4)[..] {
            left -= l as i32;
            right += r as i32;
            top -= t as i32;
        }
        // ...while GTK apps that draw their own put a shadow around it
        if let [l, r, t, _] = self.prop32(w, a._GTK_FRAME_EXTENTS, 4)[..] {
            left += l as i32;
            right -= r as i32;
            top += t as i32;
        }
        let area = self.work.unwrap_or(Area { x: 0, y: 0, w: i32::MAX, h: i32::MAX, main: true });
        Some((top > area.y + 40 && right - left >= 120).then_some((left, top, right)))
    }

    fn fullscreen(&mut self) -> bool {
        self.active().is_some_and(|w| self.has_state(w, self.atoms._NET_WM_STATE_FULLSCREEN))
    }

    fn attention(&mut self) -> bool {
        let now = self.asking_now();
        let fresh = now.iter().any(|w| !self.asking.contains(w));
        self.asking = now;
        fresh
    }

    fn tray_size(&self) -> usize {
        sni::ICON_SIZE
    }

    fn set_tray(&mut self, px: &[u32], tip: &str) {
        self.tray.set_icon(px, tip);
    }

    fn set_menu(&mut self, items: &[Item]) {
        self.tray.set_menu(items);
    }

    fn refresh_at(&mut self, x: i32, y: i32) -> Option<f32> {
        self.read_screens();
        let rates = &self.rates;
        rates.iter().find(|(a, _)| a.contains(x, y)).or(rates.first()).map(|r| r.1).filter(|hz| *hz >= 20.0)
    }

    fn saving_power(&mut self) -> bool {
        // set by power-profiles-daemon (and the desktop's power menu) on
        // laptops that support it
        std::fs::read_to_string("/sys/firmware/acpi/platform_profile").is_ok_and(|p| p.trim() == "low-power")
    }

    fn pump(&mut self, until: Instant) -> Vec<Cmd> {
        use std::os::fd::AsRawFd;
        let mut picks = Vec::new();
        loop {
            loop {
                match self.conn.poll_for_event() {
                    Ok(Some(_)) => {}
                    Ok(None) => break,
                    Err(_) => {
                        self.broken = true;
                        break;
                    }
                }
            }
            if self.broken || self.conn.flush().is_err() {
                // the display went away: nothing left to draw on
                picks.push(Cmd::Quit);
                return picks;
            }
            picks.extend(self.tray.picks());
            let left = until.saturating_duration_since(Instant::now());
            if !picks.is_empty() || left.is_zero() {
                return picks;
            }
            // sleep until the X server has something for us or the frame is
            // due; tray picks come in on another thread, so look for them
            // every so often too
            let ms = left.min(TRAY_POLL).as_micros().div_ceil(1000) as i32;
            let mut fd = libc::pollfd { fd: self.conn.stream().as_raw_fd(), events: libc::POLLIN, revents: 0 };
            // SAFETY: one valid pollfd, which lives across the call
            unsafe { libc::poll(&mut fd, 1, ms) };
        }
    }
}

impl Drop for X11 {
    fn drop(&mut self) {
        for i in 0..self.wins.len() {
            self.close(i);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpi_comes_from_the_resource_database() {
        assert_eq!(xft_dpi("Xft.antialias:\t1\nXft.dpi:\t144\n"), Some(144.0));
        assert_eq!(xft_dpi("Xft.hinting:\t1\n"), None);
        assert_eq!(xft_dpi("Xft.dpi:\t0\n"), None);
    }

    #[test]
    fn only_the_pet_catches_clicks() {
        let mut c = Canvas::new(4, 3);
        // a 2x2 block in the middle of the right half
        for y in 0..2 {
            for x in 2..4 {
                c.px[(y * 4 + x) as usize] = 0xff00_0000;
            }
        }
        let runs = visible_runs(&c);
        assert_eq!(runs.len(), 1);
        assert_eq!((runs[0].x, runs[0].y, runs[0].width, runs[0].height), (2, 0, 2, 2));
    }

    #[test]
    fn panels_only_count_where_they_meet_the_screen() {
        let left = Area { x: 0, y: 0, w: 1920, h: 1080, main: true };
        let work = Area { x: 0, y: 32, w: 3840, h: 1048, main: false };
        let a = work.meet(&left).unwrap();
        assert_eq!((a.x, a.y, a.w, a.h), (0, 32, 1920, 1048));
    }
}
