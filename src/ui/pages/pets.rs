//! Who's out, who's at home, and the picture of them all at the top.

use super::first_sentence;
use crate::pet::Mood;
use crate::raster::mix;
use crate::ui::diorama::BAR;
use crate::ui::kit::{body_colour, frame, Font, Ui};
use crate::ui::{head, Again, Facts, Filter, Hit, State, Tab, CW, NEW_PETS, X};

/// How tall the picture is, and how many of our pixels one of its own takes.
const SCENE: f32 = 174.0;
const CELL: f32 = 3.0;
const COLS: usize = 6;
const GAP: f32 = 12.0;

/// Where a point in the window falls in the picture: along, and up from the
/// taskbar, in sprite pixels.
pub fn in_scene((x, y): (f32, f32), scroll: f32) -> Option<(f32, f32)> {
    let top = head(Tab::Pets) + 4.0 - scroll;
    let inside = (X..X + CW).contains(&x) && (top..top + SCENE).contains(&y);
    inside.then_some(((x - X) / CELL, (top + SCENE - y) / CELL - BAR as f32))
}

/// The line under the title. It tells you about the pet the cursor is on.
pub fn line(f: &Facts, s: &State) -> String {
    let total = f.sheets.len();
    match s.hover {
        Some(Hit::Pet(i) | Hit::DressPet(i)) if i < total => {
            let sheet = &f.sheets[i];
            let snack = sheet.traits.snack.unwrap_or_default().plural();
            format!("{} Loves {snack}.", first_sentence(&sheet.bio))
        }
        Some(Hit::Scene) => match s.pointed_at().and_then(|id| f.out.iter().find(|o| f.sheets[o.sheet].id == id)) {
            Some(o) => format!("{} is {}.", f.sheets[o.sheet].name, feeling(o.mood)),
            None => "That's them, as they are right now. Click one to say hello.".into(),
        },
        Some(Hit::SurprisePet) => "Can't decide? Somebody at home will come out and say hello.".into(),
        _ => match f.cfg.pets.len() {
            0 => "Nobody's out. Click a pet to bring it to your taskbar.".into(),
            1 => format!("One of {total} is out. Click another to give it some company."),
            n => format!("{n} of {total} are out. Click one to bring it out or send it home."),
        },
    }
}

pub fn feeling(m: Mood) -> &'static str {
    match m {
        Mood::Cheerful => "having a lovely day",
        Mood::Content => "perfectly happy",
        Mood::Bored => "a bit bored. Play time?",
        Mood::Lonely => "missing you. A pat would help",
        Mood::Sleepy => "nearly asleep",
        Mood::Grumpy => "in a huff. Give it a minute, or a biscuit",
    }
}

pub fn draw(ui: &mut Ui, f: &Facts, s: &mut State, top: f32, dt: f32, again: &mut Again) -> f32 {
    let pal = ui.pal;
    if ui.visible(top, SCENE) {
        *again = Again::Often;
        draw_scene(ui, f, s, top, dt);
    }
    let mut y = top + SCENE + 16.0;

    let count = |x: Filter| (0..f.sheets.len()).filter(|&i| belongs(f, i, x)).count();
    let filters = [Filter::All, Filter::Out, Filter::Home, Filter::New];
    let labels = [
        format!("All {}", count(Filter::All)),
        format!("Out {}", count(Filter::Out)),
        format!("At home {}", count(Filter::Home)),
        format!("New {}", count(Filter::New)),
    ];
    let labels = labels.each_ref().map(String::as_str);
    let picked = filters.iter().position(|&x| x == s.filter).unwrap_or(0);
    ui.choices(X, y, &labels, picked, &filters.map(Hit::Filter), false);
    let w = 136.0;
    ui.button(X + CW - w, y, w, "dice", "Surprise me", Hit::SurprisePet, false);
    y += 34.0 + 16.0;

    let shown: Vec<usize> = (0..f.sheets.len()).filter(|&i| belongs(f, i, s.filter)).collect();
    if shown.is_empty() {
        let (title, about) = match s.filter {
            Filter::Out => ("It's very quiet out there", "Pick somebody from All and they'll drop in from the sky."),
            _ => ("The house is empty", "Everybody's on your desktop. That must be busy."),
        };
        ui.card(X, y, CW, 120.0);
        ui.centre(X, y + 34.0, CW, 26.0, title, Font::Name, pal.text);
        ui.centre(X, y + 62.0, CW, 20.0, about, Font::Body, pal.subtext);
        return y + 120.0;
    }
    let tw = ((CW - (COLS - 1) as f32 * GAP) / COLS as f32).floor();
    let th = 126.0;
    for (n, &i) in shown.iter().enumerate() {
        let x = X + (n % COLS) as f32 * (tw + GAP);
        let ty = y + (n / COLS) as f32 * (th + GAP);
        if ui.visible(ty - 8.0, th + 16.0) {
            pet_tile(ui, f, s, i, (x, ty, tw, th));
        }
    }
    y + shown.len().div_ceil(COLS) as f32 * (th + GAP) - GAP
}

fn belongs(f: &Facts, i: usize, x: Filter) -> bool {
    match x {
        Filter::All => true,
        Filter::Out => f.is_out(i),
        Filter::Home => !f.is_out(i),
        Filter::New => NEW_PETS.contains(&f.sheets[i].id.as_str()),
    }
}

fn draw_scene(ui: &mut Ui, f: &Facts, s: &mut State, y: f32, dt: f32) {
    let k = ui.k;
    let cell = (CELL * k).round().max(1.0);
    let (w, h) = ((CW * k / cell).ceil() as i32, (SCENE * k / cell).ceil() as i32);
    let ids: Vec<&str> = f.cfg.pets.iter().map(String::as_str).collect();
    let outside = f.outside();
    s.crowd.follow(&ids, f.sheets, w as f32, &mut s.rng);
    s.crowd.step(dt.min(0.05), w as f32, outside.night(), &mut s.rng);
    s.scene.paint(w, h, &outside, s.t, dt);
    s.crowd.paint(&mut s.scene, f.sheets);
    ui.shadow(X, y, CW, SCENE, 18.0, 5.0);
    let clip = ui.clip_box(X, y, CW, SCENE);
    ui.c.picture(&s.scene.low, X * k, y * k, CW * k, SCENE * k, 18.0 * k, cell as i32, (clip[1], clip[3]));
    ui.hit(X, y, CW, SCENE, Hit::Scene);

    if ids.is_empty() {
        let pal = ui.pal;
        let label = "Nobody's out yet";
        let lw = ui.width(Font::Name, label) + 32.0;
        ui.fill(X + (CW - lw) / 2.0, y + 60.0, lw, 34.0, 17.0, pal.surface);
        ui.centre(X, y + 60.0, CW, 34.0, label, Font::Name, pal.text);
    }
    // a name over whoever the cursor is on
    if let Some((id, i)) = s.pointed_at().filter(|_| s.hover == Some(Hit::Scene)).and_then(|id| f.find(&id).map(|i| (id, i))) {
        if let Some((px, up)) = s.crowd.place(&id) {
            let pal = ui.pal;
            let name = &f.sheets[i].name;
            let lw = (ui.width(Font::Strong, name) + 20.0).round();
            let cell = cell / k;
            let cx = (X + px * cell - lw / 2.0).clamp(X + 6.0, X + CW - lw - 6.0);
            let ty = (y + SCENE - (BAR as f32 + up + 22.0) * cell - 24.0).max(y + 6.0);
            ui.fill(cx, ty, lw, 22.0, 11.0, pal.ink);
            ui.centre(cx, ty, lw, 22.0, name, Font::Strong, pal.ink_text);
        }
    }
}

fn pet_tile(ui: &mut Ui, f: &Facts, s: &State, i: usize, (x, y, w, h): (f32, f32, f32, f32)) {
    let pal = ui.pal;
    let sheet = &f.sheets[i];
    let out = f.is_out(i);
    let hit = Hit::Pet(i);
    ui.hit(x, y, w, h, hit);
    let over = matches!(s.hover, Some(Hit::Pet(n) | Hit::DressPet(n)) if n == i);
    let warm = ui.motion.to(("tile", i), if over || ui.focus == Some(hit) { 1.0 } else { 0.0 });
    let on = ui.motion.spring(("out", i), if out { 1.0 } else { 0.0 });
    let push = ui.pushed(hit);
    let y = y - warm * 3.0 + push * 2.0;
    ui.shadow(x, y, w, h, 16.0, 3.0 + warm * 7.0);
    ui.fill(x, y, w, h, 16.0, mix(pal.surface, pal.raised, warm));
    ui.stroke(x, y, w, h, 16.0, 1.0, mix(pal.border, pal.text, warm * 0.12));
    if on > 0.02 {
        ui.stroke(x, y, w, h, 16.0, 2.0 * on.min(1.0), pal.accent);
    }

    // the ones that are out look about, and show you their party piece when
    // you point at them,
    // the rest nap until you do. Each runs a little behind the last, so
    // they don't move in step
    let anim = match (out, over) {
        // whatever it's best at
        (_, true) => "own",
        (true, _) => "idle",
        (false, _) => "sleep",
    };
    let fr = frame(sheet.anim(anim), s.t + i as f32 * 0.37);
    let colour = mix(pal.surface, body_colour(sheet), 0.2 + on.clamp(0.0, 1.0) * 0.12 + warm * 0.05);
    let hop = if over { (s.t * 7.0).sin().abs() * 3.0 * warm } else { 0.0 };
    ui.stage(fr, &sheet.palette, (x + 6.0, y + 6.0, w - 12.0, 78.0), colour, 3.0, hop);

    if on > 0.05 {
        let r = 9.0 * on.min(1.1);
        ui.dot(x + 18.0, y + 18.0, r, pal.accent);
        if on > 0.6 {
            ui.icon_at("check", x + 18.0, y + 18.0, 1.0, [pal.accent_text; 3], false);
        }
    } else if NEW_PETS.contains(&sheet.id.as_str()) {
        ui.tag(x + 10.0, y + 10.0, "New", pal.ink, pal.ink_text);
    }
    // a shortcut to the wardrobe
    if warm > 0.3 {
        ui.round_button(x + w - 19.0, y + 19.0, 12.0, "shirt", false, Hit::DressPet(i));
    }

    ui.centre(x + 4.0, y + 88.0, w - 8.0, 18.0, &sheet.name, Font::Name, pal.text);
    let full = (f.happiness(i) / 20.0).round() as usize;
    let heart = &f.fx.anim("heart").frames[0];
    let size = if ui.k < 1.3 { 1.0 } else { 1.34 };
    for n in 0..5 {
        let hx = x + w / 2.0 + (n as f32 - 2.0) * 11.0;
        ui.sprite(heart, &f.fx.palette, hx, y + 118.0, size, if n < full { 1.0 } else { 0.18 });
    }
}
