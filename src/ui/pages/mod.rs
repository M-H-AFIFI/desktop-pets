//! One file for each page of the Settings window.

pub mod about;
pub mod coding;
pub mod computer;
pub mod diary;
pub mod dress_up;
pub mod general;
pub mod habits;
pub mod pets;
pub mod seasons;
pub mod sound;
pub mod welcome;

use super::kit::{body_colour, Font, Ui};
use super::{Again, Facts, Hit, State, Tab, CW, X};
use crate::raster::mix;

/// Draws the open page from `top` down and returns where it ends.
pub fn draw(ui: &mut Ui, f: &Facts, s: &mut State, top: f32, bottom: f32, dt: f32, again: &mut Again) -> f32 {
    match s.tab {
        Tab::Pets => pets::draw(ui, f, s, top, dt, again),
        Tab::DressUp => dress_up::draw(ui, f, s, top, bottom),
        Tab::Diary => diary::draw(ui, f, s, top),
        Tab::Habits => habits::draw(ui, f, s, top),
        Tab::Sound => sound::draw(ui, f, s, top, again),
        Tab::Computer => computer::draw(ui, f, top, again),
        Tab::Coding => coding::draw(ui, f, s, top),
        Tab::Seasons => seasons::draw(ui, f, s, top, dt, again),
        Tab::General => general::draw(ui, f, s, top),
        Tab::News => about::draw_news(ui, f, s, top, dt, again),
        Tab::About => about::draw(ui, f, s, top),
        Tab::Welcome => welcome::draw(ui, f, s, top, bottom, dt, again),
    }
}

/// The page's title and the line under it.
pub fn draw_heading(ui: &mut Ui, f: &Facts, s: &State) {
    let pal = ui.pal;
    let line: String = match s.tab {
        Tab::Pets => pets::line(f, s),
        Tab::DressUp => "Everything you pick shows on your desktop straight away.".into(),
        Tab::Diary => "What they've been up to while you were busy.".into(),
        Tab::Habits => "What they do with their day. Switch off whatever gets on your nerves.".into(),
        Tab::Sound => "What they dance to, and what they sound like.".into(),
        Tab::Computer => "What they notice on your computer, and what they leave alone.".into(),
        Tab::Coding => "A pet sits down to work when your coding tool does, and cheers when it's done.".into(),
        Tab::Seasons => "Snow, petals, fireflies or leaves around your taskbar.".into(),
        Tab::General => "How big, how bright and how much in your way.".into(),
        Tab::News => format!("Version {}, and everything from 1.8 as well.", env!("CARGO_PKG_VERSION")),
        Tab::About | Tab::Welcome => "Small company for the edge of your screen.".into(),
    };
    ui.left(X, 20.0, CW - 200.0, 34.0, s.tab.title(), Font::Title, pal.text);
    ui.left(X, 54.0, CW, 20.0, &line, Font::Body, pal.subtext);
    match s.tab {
        Tab::DressUp => draw_faces(ui, f, s, Some(s.dress), false),
        Tab::Diary => draw_faces(ui, f, s, s.diary, true),
        _ => {}
    }
}

/// How many faces fit in the row.
pub const FACES: usize = 10;

/// The ones that are out first, then the rest.
pub fn row_order(f: &Facts) -> Vec<usize> {
    let mut out: Vec<usize> = f.cfg.pets.iter().filter_map(|id| f.find(id)).collect();
    let rest: Vec<usize> = (0..f.sheets.len()).filter(|i| !out.contains(i)).collect();
    out.extend(rest);
    out
}

/// The row of faces under the title, for picking a pet.
fn draw_faces(ui: &mut Ui, f: &Facts, s: &State, picked: Option<usize>, everyone: bool) {
    let pal = ui.pal;
    let (y, size) = (88.0, 52.0);
    let order = row_order(f);
    let last = order.len().saturating_sub(FACES);
    let first = s.row.min(last);
    ui.round_button(X + 13.0, y + size / 2.0, 13.0, "back", false, Hit::Row(-1));
    ui.round_button(X + CW - 13.0, y + size / 2.0, 13.0, "back", true, Hit::Row(1));
    let mut x = X + 36.0;
    let gap = if everyone { 6.0 } else { (CW - 72.0 - size * FACES as f32) / (FACES - 1) as f32 };
    let mut n = FACES;
    if everyone {
        let on = ui.motion.spring("everyone", if picked.is_none() { 1.0 } else { 0.0 });
        ui.hit(x, y, 74.0, size, Hit::Everyone);
        let warm = ui.warm(Hit::Everyone);
        ui.fill(x, y, 74.0, size, 14.0, mix(mix(pal.bg, pal.text, 0.04 + warm * 0.04), pal.ink, on));
        ui.centre(x, y, 74.0, size, "Everyone", Font::Strong, mix(pal.text, pal.ink_text, on));
        x += 74.0 + gap;
        n = ((X + CW - 36.0 - x + gap) / (size + gap)) as usize;
    }
    for &i in order.iter().skip(first).take(n) {
        let sheet = &f.sheets[i];
        let hit = Hit::Face(i);
        ui.hit(x, y, size, size, hit);
        let on = ui.motion.spring(("face", i), if picked == Some(i) { 1.0 } else { 0.0 });
        let warm = ui.warm(hit);
        let colour = mix(pal.bg, body_colour(sheet), if pal.dark { 0.26 } else { 0.32 } + warm * 0.12);
        if on > 0.02 {
            ui.fill(x - 3.0 * on, y - 3.0 * on, size + 6.0 * on, size + 6.0 * on, 14.0 + 3.0 * on, pal.accent);
            ui.fill(x - on, y - on, size + 2.0 * on, size + 2.0 * on, 14.0 + on, pal.bg);
        }
        ui.fill(x, y, size, size, 14.0, colour);
        // close up, so it's the face you see
        let idle = &sheet.anim("idle").frames[0];
        let clip = ui.clip_box(x + 1.0, y + 1.0, size - 2.0, size - 2.0);
        ui.sprite_in(idle, &sheet.palette, x + size / 2.0, y + size + 1.0 - warm * 2.0, 2.67, (1.0, 1.0), 1.0, clip);
        if f.is_out(i) {
            ui.dot(x + size - 6.0, y + 6.0, 5.0, pal.bg);
            ui.dot(x + size - 6.0, y + 6.0, 3.5, 0xff4f_b98a);
        }
        x += size + gap;
    }
}

/// The first sentence of a pet's story.
pub fn first_sentence(bio: &str) -> &str {
    match bio.find(". ") {
        Some(i) => &bio[..=i],
        None => bio,
    }
}
