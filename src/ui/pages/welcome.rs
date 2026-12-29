//! The very first page, before there's anybody on the taskbar to talk to.

use super::about::small_print;
use super::sound::LISTENING;
use crate::config::Behavior;
use crate::raster::mix;
use crate::ui::kit::{body_colour, frame, Font, Ui};
use crate::ui::{Again, Facts, Hit, State, W};

const SCENE: f32 = 240.0;
const CELL: f32 = 3.0;
/// A few to choose from. The rest are on the Pets page.
const FIRST: [&str; 16] = [
    "mochi", "biscuit", "clover", "olive", "pip", "ember", "yuzu", "pickle", "rio", "bolt", "sunny", "taro", "onyx", "kai", "nimbus",
    "toast",
];

pub fn draw(ui: &mut Ui, f: &Facts, s: &mut State, top: f32, bottom: f32, dt: f32, again: &mut Again) -> f32 {
    let pal = ui.pal;
    *again = Again::Often;
    let k = ui.k;
    let cell = (CELL * k).round().max(1.0);
    let (w, h) = ((W * k / cell).ceil() as i32, (SCENE * k / cell).ceil() as i32);
    let ids: Vec<&str> = f.cfg.pets.iter().map(String::as_str).collect();
    s.crowd.follow(&ids, f.sheets, w as f32, &mut s.rng);
    s.crowd.step(dt.min(0.05), w as f32, f.outside().night(), &mut s.rng);
    s.scene.paint(w, h, &f.outside(), s.t, dt);
    s.crowd.paint(&mut s.scene, f.sheets);
    let y0 = top - 4.0;
    ui.c.picture(&s.scene.low, 0.0, y0 * k, W * k, SCENE * k, 0.0, cell as i32, (0, (bottom * k) as i32));

    let x = 48.0;
    let wide = W - x * 2.0;
    let mut y = y0 + SCENE + 20.0;
    ui.left(x, y, 600.0, 34.0, "Hello! Who's moving in?", Font::Title, pal.text);
    let n = f.cfg.pets.len();
    let line = match n {
        0 => format!("Pick as many as you like. There are {} in all, and you can swap them any time.", f.sheets.len()),
        1 => "One so far. They like company, but they manage.".into(),
        _ => format!("{} so far. The other {} are on the Pets page, whenever you want them.", crate::ui::number(n), f.sheets.len() - n),
    };
    ui.left(x, y + 34.0, wide, 20.0, &line, Font::Body, pal.subtext);
    y += 68.0;

    let gap = 10.0;
    let cols = FIRST.len() / 2;
    let tw = (wide - gap * (cols - 1) as f32) / cols as f32;
    let th = 82.0;
    for (n, i) in FIRST.iter().filter_map(|id| f.find(id)).enumerate() {
        let (tx, ty) = (x + (n % cols) as f32 * (tw + gap), y + (n / cols) as f32 * (th + gap));
        let sheet = &f.sheets[i];
        let out = f.is_out(i);
        let hit = Hit::Pet(i);
        let warm = ui.tile(tx, ty, tw, th, out, hit);
        let ty = ty - warm;
        let colour = mix(pal.surface, body_colour(sheet), 0.2 + warm * 0.08 + out as i32 as f32 * 0.12);
        let anim = if s.hover == Some(hit) || out { "happy" } else { "idle" };
        ui.stage(frame(sheet.anim(anim), s.t + n as f32 * 0.37), &sheet.palette, (tx + 4.0, ty + 4.0, tw - 8.0, 54.0), colour, 2.0, 0.0);
        ui.centre(tx, ty + 59.0, tw, 20.0, &sheet.name, if out { Font::Strong } else { Font::Body }, pal.text);
        if out {
            ui.dot(tx + tw - 14.0, ty + 14.0, 8.0, pal.accent);
            ui.icon_at("check", tx + tw - 14.0, ty + 14.0, 1.0, [pal.accent_text; 3], false);
        }
    }
    y += (th + gap) * 2.0 + 8.0;

    // three things worth asking about on day one
    let w = (wide - 24.0) / 3.0;
    let asks = [
        ("Start with Windows", f.autostart, Hit::Autostart),
        ("Pet sounds", f.cfg.sounds, Hit::Sounds),
        ("Dance to your music", f.cfg.does(Behavior::Dance), Hit::Does(Behavior::Dance)),
    ];
    ui.fill(x, y, wide, 50.0, 14.0, mix(pal.bg, pal.text, if pal.dark { 0.05 } else { 0.035 }));
    for (n, (title, on, hit)) in asks.into_iter().enumerate() {
        ui.switch_row(x + n as f32 * (w + 12.0), y, w, 50.0, title, "", on, hit);
    }
    y += 62.0;
    small_print(ui, x, y, wide - 210.0, LISTENING);
    let label = if n == 0 { "Just Mochi, then" } else { "Let them in" };
    ui.button(x + wide - 180.0, y, 180.0, "paw", label, Hit::Start, true);
    y + 40.0
}
