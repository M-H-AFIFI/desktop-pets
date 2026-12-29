//! What the pets do with their day.

use crate::config::{Behavior, BREAK_CHOICES};
use crate::raster::mix;
use crate::ui::kit::{body_colour, frame, Font, Ui};
use crate::ui::{Facts, Hit, State, CW, X};

pub const WITH_YOU: [Behavior; 4] = [Behavior::Play, Behavior::Wander, Behavior::WelcomeBack, Behavior::Cheer];
pub const TOGETHER: [Behavior; 5] = [Behavior::Greet, Behavior::PlayTogether, Behavior::PlayAlone, Behavior::Peek, Behavior::NightNaps];

/// What a pet does in the little picture next to each habit.
fn shows(b: Behavior) -> &'static str {
    match b {
        Behavior::Play => "pounce",
        Behavior::Wander => "walk",
        Behavior::WelcomeBack => "happy",
        Behavior::Cheer => "dance",
        Behavior::Greet => "wave",
        Behavior::PlayTogether => "run",
        Behavior::PlayAlone => "happy",
        Behavior::Peek => "peek",
        _ => "sleep",
    }
}

pub fn draw(ui: &mut Ui, f: &Facts, s: &State, top: f32) -> f32 {
    let mut y = ui.heading(X + 2.0, top, "Try this");
    y = hands(ui, f, s, y) + 24.0;
    y = ui.heading(X + 2.0, y, "With you");
    y = group(ui, f, s, y, &WITH_YOU, 0);
    // breaks belong with the things they do for you
    ui.divider(X + 20.0, y, CW - 40.0);
    ui.row_text(X + 84.0, y, 300.0, 68.0, "Remind you to take a break", "One comes over and does its stretches at you");
    picture(ui, f, s, y, 9, "stretch");
    let at = BREAK_CHOICES.iter().position(|&m| m == f.cfg.break_minutes).unwrap_or(0);
    ui.choices(X + CW - 20.0, y + 17.0, &["Off", "30", "45", "60 min"], at, &BREAK_CHOICES.map(Hit::Break), true);
    y += 68.0 + 24.0;
    y = ui.heading(X + 2.0, y, "With each other");
    group(ui, f, s, y, &TOGETHER, WITH_YOU.len())
}

/// What it's called, what your hand does and what the pet does about it.
const HANDS: [(&str, &str, &str); 5] = [
    ("Say hello", "Click", "happy"),
    ("Party piece", "Double-click", "own"),
    ("A hug", "Press and hold", "happy"),
    ("Somersault", "Pick up and throw", "drag"),
    ("Boop", "Hover just above", "idle"),
];

/// Five things nobody would find out by themselves, acted out.
fn hands(ui: &mut Ui, f: &Facts, s: &State, y: f32) -> f32 {
    let (gap, h) = (12.0, 140.0);
    let w = ((CW - gap * 4.0) / 5.0).floor();
    if !ui.visible(y, h) {
        return y + h;
    }
    let pal = ui.pal;
    let out: Vec<usize> = f.cfg.pets.iter().filter_map(|id| f.find(id)).collect();
    for (n, (name, how, anim)) in HANDS.iter().enumerate() {
        // the ones in the air have no use for the last two
        let jumps = |i: &&usize| n < 3 || !(f.sheets[**i].traits.flies || f.sheets[**i].traits.float);
        let fit: Vec<usize> = out.iter().filter(jumps).copied().collect();
        let i = if fit.is_empty() { [0, 4, 7, 13, 5][n] % f.sheets.len() } else { fit[n % fit.len()] };
        let sheet = &f.sheets[i];
        let x = X + n as f32 * (w + gap);
        ui.card(x, y, w, h);
        let t = s.t + n as f32 * 0.5;
        let colour = mix(pal.surface, body_colour(sheet), 0.24);
        // up and over, or up and down, every couple of seconds
        let jump = (t % 2.2 / 0.7).min(1.0);
        let (hop, sized) = match n {
            2 => (0.0, (1.07, 0.92 + 0.02 * (t * 5.0).sin())),
            3 => ((jump * std::f32::consts::PI).sin() * 22.0, (1.0, 1.0)),
            4 => ((jump * std::f32::consts::PI).sin() * 14.0, (1.0, 1.0)),
            _ => (0.0, (1.0, 1.0)),
        };
        let anim = if n == 3 && jump >= 1.0 { "happy" } else { anim };
        let fr = frame(sheet.anim(crate::draw::pick(sheet, anim)), t);
        ui.stage_as(fr, &sheet.palette, (x + 6.0, y + 6.0, w - 12.0, 82.0), colour, (3.0, sized), hop);
        if n == 0 || n == 2 {
            let up = t % 1.2 / 1.2;
            let heart = &f.fx.anim("heart").frames[0];
            ui.sprite(heart, &f.fx.palette, x + w / 2.0 + 14.0, y + 34.0 - up * 12.0, 1.5, (1.0 - up) * 1.4);
        }
        ui.centre(x, y + 93.0, w, 20.0, name, Font::Name, pal.text);
        ui.centre(x, y + 113.0, w, 16.0, how, Font::Small, pal.subtext);
    }
    y + h
}

/// Draws the card and returns where its last row ends.
fn group(ui: &mut Ui, f: &Facts, s: &State, y: f32, habits: &[Behavior], first: usize) -> f32 {
    let row = 68.0;
    let extra = if first == 0 { row } else { 0.0 };
    ui.card(X, y, CW, row * habits.len() as f32 + extra);
    for (n, &b) in habits.iter().enumerate() {
        let ry = y + n as f32 * row;
        if n > 0 {
            ui.divider(X + 20.0, ry, CW - 40.0);
        }
        ui.switch_row(X + 64.0, ry, CW - 64.0, row, b.title(), b.about(), f.cfg.does(b), Hit::Does(b));
        ui.hit(X, ry, 64.0, row, Hit::Does(b));
        picture(ui, f, s, ry, first + n, shows(b));
    }
    y + habits.len() as f32 * row
}

/// One of your own pets, doing it.
fn picture(ui: &mut Ui, f: &Facts, s: &State, y: f32, n: usize, anim: &str) {
    if !ui.visible(y, 68.0) {
        return;
    }
    let pal = ui.pal;
    let out: Vec<usize> = f.cfg.pets.iter().filter_map(|id| f.find(id)).collect();
    // with one pet out it shows them all; with more they take turns
    let i = if out.is_empty() { n * 4 % f.sheets.len() } else { out[n % out.len()] };
    let sheet = &f.sheets[i];
    let colour = mix(pal.surface, body_colour(sheet), 0.24);
    ui.fill(X + 16.0, y + 8.0, 52.0, 52.0, 14.0, colour);
    let fr = frame(sheet.anim(crate::draw::pick(sheet, anim)), s.t + n as f32 * 0.6);
    let clip = ui.clip_box(X + 17.0, y + 9.0, 50.0, 50.0);
    ui.sprite_in(fr, &sheet.palette, X + 42.0, y + 56.0, 2.0, (1.0, 1.0), 1.0, clip);
}

/// A quiet line or two in a box, under a card that needs explaining.
pub fn note(ui: &mut Ui, y: f32, icon: &str, text: &str) -> f32 {
    let pal = ui.pal;
    // worked out first, since the box goes under the text
    let w = CW - 66.0;
    let h = ui.lines(Font::Small, text, w) as f32 * Font::Small.line() + 22.0;
    ui.fill(X, y, CW, h, 14.0, mix(pal.bg, pal.text, if pal.dark { 0.05 } else { 0.035 }));
    ui.icon_at(icon, X + 24.0, y + 19.0, 1.5, [pal.subtext, pal.accent, pal.bg], false);
    ui.paragraph(X + 46.0, y + 11.0, w, text, Font::Small, pal.subtext);
    y + h
}
