//! The menu that opens from a pet or from the icon by the clock, and the
//! card that says there's a new version.

use super::kit::{body_colour, frame, Font, Text, Ui};
use super::pages::pets::feeling;
use super::{theme, Again, Drawn, Facts, Hit, State, UpdateState};
use crate::config::FOCUS_MINUTES;
use crate::raster::{mix, Canvas};

/// How wide the menu is, before display scaling.
pub const W: f32 = 284.0;
const PAD: f32 = 12.0;
const ROW: f32 = 34.0;
/// Faces across, with "everyone" in front.
const FACES: usize = 6;

/// The rows under the buttons, from top to bottom.
fn rows(f: &Facts, about: Option<usize>) -> Vec<Option<(Hit, &'static str, String)>> {
    let mut all = Vec::new();
    if let UpdateState::Available { tag, .. } | UpdateState::DownloadFailed { tag, .. } = f.update {
        all.push(Some((Hit::UpdateNow, "sparkle", format!("Update to {}", tag.trim_start_matches('v')))));
        all.push(None);
    }
    match about {
        Some(i) => all.push(Some((Hit::SendHome, "home", format!("Send {} home", f.sheets[i].name)))),
        None => all.push(Some((Hit::Tab(super::Tab::Pets), "paw", "Bring somebody out".into()))),
    }
    let focus = match f.focus_left {
        Some(m) => format!("Stop focusing, {m} min left"),
        None => format!("Focus for {} minutes", FOCUS_MINUTES as u32),
    };
    all.push(Some((Hit::Focus, "clock", focus)));
    all.push(Some((Hit::Sounds, if f.cfg.sounds { "sound" } else { "mute" }, "Pet sounds".into())));
    let (icon, label) = if f.paused { ("play", "Wake them up again") } else { ("pause", "Pause everybody") };
    all.push(Some((Hit::Pause, icon, label.into())));
    all.push(None);
    all.push(Some((Hit::Settings, "gear", "Settings".into())));
    all.push(Some((Hit::Quit, "power", "Quit".into())));
    all
}

/// Who the faces are for: the first few that are out.
fn faces(f: &Facts) -> Vec<usize> {
    f.out.iter().map(|o| o.sheet).take(FACES).collect()
}

pub fn height(f: &Facts, about: Option<usize>) -> f32 {
    let list: f32 = rows(f, about).iter().map(|r| if r.is_some() { ROW } else { 11.0 }).sum();
    let strip = if f.out.len() > 1 { 46.0 } else { 0.0 };
    let buttons = if f.out.is_empty() { 0.0 } else { 70.0 };
    PAD + 60.0 + strip + buttons + 6.0 + list + PAD - 4.0
}

/// Draws the menu.
pub fn draw(c: &mut Canvas, k: f32, dt: f32, f: &Facts, s: &mut State, measure: &dyn Fn(Font, &str) -> f32) -> Drawn {
    let pal = theme::palette(f.dark);
    let mut motion = s.tick(f, dt);
    let icons = s.icons.clone();
    c.clear(pal.surface);
    let h = c.h as f32 / k;
    let mut ui = Ui {
        c,
        k,
        pal,
        texts: Vec::new(),
        hits: Vec::new(),
        hover: s.hover,
        pressed: s.pressed,
        focus: s.focus,
        view: None,
        shown: 1.0,
        motion: &mut motion,
        icons: &icons,
        measure,
    };
    ui.stroke(0.0, 0.0, W, h, 9.0, 1.0, pal.border);
    // somebody may have been sent home while the menu was open
    let about = s.about.filter(|&i| f.out.iter().any(|o| o.sheet == i)).or_else(|| (f.out.len() == 1).then(|| f.out[0].sheet));

    let mut y = PAD;
    header(&mut ui, f, s, about, y);
    y += 60.0;
    if f.out.len() > 1 {
        let all = faces(f);
        let (size, gap) = (34.0, 6.0);
        let picks = std::iter::once(None).chain(all.into_iter().map(Some));
        for (n, who) in picks.enumerate() {
            let x = PAD + n as f32 * (size + gap - 2.8);
            let hit = Hit::MenuPet(who);
            ui.hit(x, y, size, size, hit);
            let warm = ui.warm(hit);
            let on = ui.motion.spring(hit, if who == about { 1.0 } else { 0.0 });
            let colour = who.map_or(mix(pal.surface, pal.text, 0.08), |i| mix(pal.surface, body_colour(&f.sheets[i]), 0.34 + warm * 0.1));
            if on > 0.02 {
                ui.fill(x - 2.0 * on, y - 2.0 * on, size + 4.0 * on, size + 4.0 * on, 10.0 + 2.0 * on, pal.accent);
                ui.fill(x, y, size, size, 10.0, pal.surface);
            }
            ui.fill(x, y, size, size, 10.0, colour);
            match who {
                Some(i) => {
                    let sheet = &f.sheets[i];
                    let clip = ui.clip_box(x + 1.0, y + 1.0, size - 2.0, size - 2.0);
                    ui.sprite_in(&sheet.anim("idle").frames[0], &sheet.palette, x + size / 2.0, y + size, 1.5, (1.0, 1.0), 1.0, clip);
                }
                None => ui.icon_at("paw", x + size / 2.0, y + size / 2.0, 1.5, [pal.text, pal.accent, colour], false),
            }
        }
        y += 46.0;
    }

    if !f.out.is_empty() {
        let all = [
            (Hit::Treat, "cookie", "Treat"),
            (Hit::Play, "ball", "Play"),
            (Hit::Call, "bell", "Call"),
            (Hit::DressUp, "shirt", "Dress up"),
        ];
        let gap = 6.0;
        let w = (W - PAD * 2.0 - gap * 3.0) / 4.0;
        for (n, (hit, icon, label)) in all.into_iter().enumerate() {
            let x = PAD + n as f32 * (w + gap);
            ui.hit(x, y, w, 58.0, hit);
            let (warm, push) = (ui.warm(hit), ui.pushed(hit));
            let fill = mix(mix(pal.surface, pal.text, 0.04), mix(pal.surface, pal.accent, if pal.dark { 0.24 } else { 0.16 }), warm);
            ui.fill(x, y + push, w, 58.0, 12.0, fill);
            ui.icon_at(icon, x + w / 2.0, y + 22.0 + push - warm * 1.5, 2.0, [pal.text, pal.accent, fill], false);
            ui.centre(x, y + 37.0 + push, w, 16.0, label, Font::Small, pal.text);
            if ui.focus == Some(hit) {
                ui.stroke(x, y, w, 58.0, 12.0, 2.0, pal.accent);
            }
        }
        y += 70.0;
    }

    y += 2.0;
    ui.divider(PAD, y - 2.0, W - PAD * 2.0);
    y += 3.0;
    for row in rows(f, about) {
        let Some((hit, icon, label)) = row else {
            ui.divider(PAD, y + 5.0, W - PAD * 2.0);
            y += 11.0;
            continue;
        };
        let x = PAD - 6.0;
        let w = W - x * 2.0;
        ui.hit(x, y, w, ROW, hit);
        let warm = ui.warm(hit);
        if warm > 0.0 {
            ui.fill(x, y + 1.0, w, ROW - 2.0, 9.0, mix(pal.surface, pal.text, warm * 0.07));
        }
        ui.icon_at(icon, x + 20.0, y + ROW / 2.0, 1.5, [mix(pal.subtext, pal.text, 0.4 + warm * 0.6), pal.accent, pal.surface], false);
        ui.left(x + 40.0, y, w - 60.0, ROW, &label, Font::Body, pal.text);
        if hit == Hit::Sounds {
            ui.switch(x + w - 50.0, y + 6.0, f.cfg.sounds, hit);
        } else if ui.focus == Some(hit) {
            ui.stroke(x, y + 1.0, w, ROW - 2.0, 9.0, 2.0, pal.accent);
        }
        y += ROW;
    }
    finish(ui.texts, ui.hits, motion, s)
}

fn finish(texts: Vec<Text>, hits: Vec<(super::kit::Area, Hit)>, motion: super::motion::Motion, s: &mut State) -> Drawn {
    s.motion = motion;
    Drawn { texts, hits, again: if s.motion.busy { Again::Smoothly } else { Again::Gently } }
}

/// Who it's about and how they're doing.
fn header(ui: &mut Ui, f: &Facts, s: &State, about: Option<usize>, y: f32) {
    let pal = ui.pal;
    let x = PAD;
    let who = about.unwrap_or_else(|| f.host());
    let sheet = &f.sheets[who];
    let colour = mix(pal.surface, body_colour(sheet), if pal.dark { 0.3 } else { 0.34 });
    let anim = match s.hover {
        Some(Hit::Treat) => "eat",
        Some(Hit::Play) => "dance",
        Some(Hit::Call) => "wave",
        Some(Hit::DressUp) => "happy",
        Some(Hit::SendHome) => "sad",
        Some(Hit::Quit | Hit::Pause) => "sleep",
        _ if f.paused => "sleep",
        _ => "idle",
    };
    ui.fill(x, y, 48.0, 48.0, 14.0, colour);
    let fr = frame(sheet.anim(crate::draw::pick(sheet, anim)), s.t);
    let clip = ui.clip_box(x + 1.0, y + 1.0, 46.0, 46.0);
    ui.sprite_in(fr, &sheet.palette, x + 24.0, y + 45.0, 2.0, (1.0, 1.0), 1.0, clip);

    let tx = x + 60.0;
    let tw = W - tx - PAD;
    let out = f.out.iter().find(|o| Some(o.sheet) == about);
    let (title, line) = match (out, f.out.len()) {
        (Some(o), _) => (sheet.name.clone(), if f.paused { "Having a nap".to_string() } else { capital(feeling(o.mood)) }),
        (None, 0) => ("Nobody's out".into(), "It's a bit quiet out here".into()),
        (None, n) => ("Everybody".into(), format!("{} of them are out", super::number(n))),
    };
    ui.left(tx, y + 4.0, tw, 22.0, &title, Font::Name, pal.text);
    ui.left(tx, y + 25.0, tw, 18.0, &line, Font::Small, pal.subtext);
    if let Some(o) = out {
        let full = (o.happiness / 20.0).round() as usize;
        let heart = &f.fx.anim("heart").frames[0];
        for n in 0..5 {
            ui.sprite(heart, &f.fx.palette, W - PAD - 48.0 + n as f32 * 10.0, y + 19.0, 1.0, if n < full { 1.0 } else { 0.18 });
        }
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// The size of the card about a new version.
pub const CARD: (f32, f32) = (380.0, 138.0);

/// Draws the card. Your first pet brings the news.
pub fn draw_card(c: &mut Canvas, k: f32, dt: f32, f: &Facts, s: &mut State, tag: &str, measure: &dyn Fn(Font, &str) -> f32) -> Drawn {
    let pal = theme::palette(f.dark);
    let mut motion = s.tick(f, dt);
    let icons = s.icons.clone();
    c.clear(pal.surface);
    let (w, h) = CARD;
    let mut ui = Ui {
        c,
        k,
        pal,
        texts: Vec::new(),
        hits: Vec::new(),
        hover: s.hover,
        pressed: s.pressed,
        focus: None,
        view: None,
        shown: 1.0,
        motion: &mut motion,
        icons: &icons,
        measure,
    };
    ui.stroke(0.0, 0.0, w, h, 9.0, 1.0, pal.border);
    let (sw, sh) = (104.0, h - 24.0);
    let cell = (2.0 * k).round().max(1.0);
    let (pw, ph) = ((sw * k / cell).ceil() as i32, (sh * k / cell).ceil() as i32);
    let host = &f.sheets[f.host()];
    s.scene.paint(pw, ph, &f.outside(), s.t, dt);
    // it jumps up and down with the news every now and then
    let beat = s.t % 2.6;
    let up = if beat < 0.5 { beat * (0.5 - beat) * 150.0 } else { 0.0 };
    s.scene.pet(host, "happy", s.t, pw as f32 / 2.0, up, (1.0, 1.0), true);
    let clip = ui.clip_box(12.0, 12.0, sw, sh);
    ui.c.picture(&s.scene.low, 12.0 * k, 12.0 * k, sw * k, sh * k, 12.0 * k, cell as i32, (clip[1], clip[3]));

    let x = 12.0 + sw + 16.0;
    let tw = w - x - 14.0;
    ui.left(x, 14.0, tw, 24.0, &format!("Version {} is out", tag.trim_start_matches('v')), Font::Name, pal.text);
    let about = format!("{} brought it over. Your pets, their looks and your settings stay as they are.", host.name);
    ui.paragraph(x, 40.0, tw, &about, Font::Small, pal.subtext);
    let first = ui.button(x, h - 48.0, 0.0, "", "Update now", Hit::UpdateNow, true);
    ui.button(x + first + 8.0, h - 48.0, 0.0, "", "Later", Hit::Later, false);
    let (texts, hits) = (ui.texts, ui.hits);
    let mut d = finish(texts, hits, motion, s);
    d.again = d.again.max(Again::Often);
    d
}
