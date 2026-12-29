//! Size, colours, screens and starting up.

use crate::config::{Screen, Theme, SIZE_MAX, SIZE_MIN};
use crate::raster::mix;
use crate::ui::kit::{body_colour, frame, Font, Ui};
use crate::ui::{Facts, Hit, State, CW, X};

/// The size slider's track: where it starts and how long it is.
const TRACK: (f32, f32) = (X + 24.0, 330.0);

/// The size a point along the slider stands for.
pub fn size_at(x: f32) -> u32 {
    let p = ((x - TRACK.0) / TRACK.1).clamp(0.0, 1.0);
    SIZE_MIN + (p * (SIZE_MAX - SIZE_MIN) as f32).round() as u32
}

pub fn draw(ui: &mut Ui, f: &Facts, s: &State, top: f32) -> f32 {
    let pal = ui.pal;
    let row = 62.0;
    // the size, next to somebody that size
    let h = 164.0;
    ui.card(X, top, CW, h);
    ui.left(X + 24.0, top + 20.0, 300.0, 24.0, "How big they are", Font::Name, pal.text);
    let names = ["Tiny", "Small", "Medium", "Big", "Enormous"];
    let at = (f.cfg.size.clamp(SIZE_MIN, SIZE_MAX) - SIZE_MIN) as usize;
    ui.left(X + 24.0, top + 44.0, 300.0, 20.0, names.get(at).copied().unwrap_or("Medium"), Font::Body, pal.subtext);
    slider(ui, f, top + 92.0);

    let host = &f.sheets[f.host()];
    let colour = mix(pal.surface, body_colour(host), if pal.dark { 0.26 } else { 0.28 });
    let stage = (X + CW - 258.0, top + 8.0, 250.0, h - 16.0);
    let size = ui.motion.spring("size", f.cfg.size as f32);
    ui.stage(frame(host.anim("idle"), s.t), &host.palette, stage, colour, size.max(1.0), 0.0);
    let mut y = top + h + 16.0;

    let screens = f.screens.min(4);
    let rows = if screens > 1 { 2.0 } else { 1.0 };
    ui.card(X, y, CW, row * rows);
    ui.row_text(X + 20.0, y, 280.0, row, "Colours", "Match Windows, or pick a side");
    let themes = [Theme::System, Theme::Light, Theme::Dark];
    let at = themes.iter().position(|&t| t == f.cfg.theme).unwrap_or(0);
    ui.choices(X + CW - 20.0, y + 14.0, &["Same as Windows", "Light", "Dark"], at, &themes.map(Hit::Theme), true);
    y += row;
    if screens > 1 {
        ui.divider(X + 20.0, y, CW - 40.0);
        ui.row_text(X + 20.0, y, 280.0, row, "Which screen", "Spread out gives each pet its own");
        let mut picks = vec![Screen::Main, Screen::Every];
        picks.extend((0..screens).map(Screen::Number));
        let mut labels = vec!["Main", "Spread out"];
        labels.extend(["1", "2", "3", "4"].iter().take(screens));
        let at = picks.iter().position(|&s| s == f.cfg.screen).unwrap_or(0);
        let hits: Vec<Hit> = picks.into_iter().map(Hit::Screen).collect();
        ui.choices(X + CW - 20.0, y + 14.0, &labels, at, &hits, true);
        y += row;
    }
    y += 16.0;

    let rows = [
        ("Start with Windows", "They're there before your coffee is", f.autostart, Hit::Autostart),
        ("Hide when something's full screen", "Films, games and presentations", f.cfg.hide_in_fullscreen, Hit::HideFullscreen),
        ("Let clicks through", "They get out of the way completely. The icon by the clock still opens the menu", f.cfg.ghost, Hit::Ghost),
    ];
    ui.card(X, y, CW, row * rows.len() as f32);
    for (n, (title, about, on, hit)) in rows.into_iter().enumerate() {
        if n > 0 {
            ui.divider(X + 20.0, y, CW - 40.0);
        }
        ui.switch_row(X, y, CW, row, title, about, on, hit);
        y += row;
    }
    y
}

fn slider(ui: &mut Ui, f: &Facts, y: f32) {
    let pal = ui.pal;
    let (x, w) = TRACK;
    ui.hit(x - 14.0, y - 18.0, w + 28.0, 44.0, Hit::Size);
    let (warm, push) = (ui.warm(Hit::Size), ui.pushed(Hit::Size));
    let steps = SIZE_MAX - SIZE_MIN;
    let p = (f.cfg.size.clamp(SIZE_MIN, SIZE_MAX) - SIZE_MIN) as f32 / steps as f32;
    let p = ui.motion.spring("slider", p);
    ui.fill(x, y, w, 6.0, 3.0, pal.track);
    ui.fill(x, y, (w * p).max(6.0), 6.0, 3.0, pal.accent);
    for n in 0..=steps {
        let on = n as f32 / steps as f32 <= p + 0.01;
        ui.dot(
            x + w * n as f32 / steps as f32,
            y + 3.0,
            2.0,
            if on { mix(pal.accent, pal.accent_text, 0.6) } else { mix(pal.track, pal.text, 0.35) },
        );
    }
    let r = 10.0 + warm + push * 1.5;
    let cx = x + w * p;
    ui.dot(cx, y + 4.5, r + 1.0, 0x2400_0000);
    ui.dot(cx, y + 3.0, r, 0xffff_ffff);
    ui.dot(cx, y + 3.0, 4.0 + push, pal.accent);
    if ui.focus == Some(Hit::Size) {
        ui.stroke(cx - 15.0, y - 12.0, 30.0, 30.0, 15.0, 2.0, pal.accent);
    }
}
