//! The wardrobe. The pet stays put on the left while the drawers on the
//! right scroll, and every choice is shown on the pet itself.

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use crate::looks::{self, swatch, Carried, Face, Gaze, Item, Look, Outfit, Pattern, Shape, Wear, SWATCHES};
use crate::raster::mix;
use crate::rng::Rng;
use crate::sprite::{Frame, Sheet};
use crate::ui::kit::{body_colour, frame, Font, Ui};
use crate::ui::{head, Drawer, Facts, Hit, Pick, Side, State, Tab, CW, X};

/// The pet's side of the page, and the drawers' side.
const LEFT: f32 = 224.0;
const RX: f32 = X + LEFT + 18.0;
const RW: f32 = CW - LEFT - 18.0;

const DRAWERS: [(Drawer, &str, &str); 7] = [
    (Drawer::Coat, "brush", "Coat"),
    (Drawer::Eyes, "eye", "Eyes"),
    (Drawer::Hat, "hat", "Hats"),
    (Drawer::Face, "glasses", "Face"),
    (Drawer::Clothes, "shirt", "Clothes"),
    (Drawer::Carry, "lantern", "Carry"),
    (Drawer::Own, "star", "Its own"),
];

/// What the big pet can show off.
pub const MOVES: [(&str, &str); 4] = [("idle", "Stand"), ("walk", "Walk"), ("dance", "Dance"), ("sleep", "Sleep")];

/// Small pictures of a pet in something, kept so they're only made once.
#[derive(Default)]
pub struct Thumbs {
    made: HashMap<u64, Sheet>,
    /// The pet they're of, with nothing but its standing frame.
    base: Option<Sheet>,
}

impl Thumbs {
    fn of(&mut self, plain: &Sheet, look: &Look, f: &Facts) -> &Sheet {
        if self.base.as_ref().map(|b| b.id.as_str()) != Some(plain.id.as_str()) {
            self.base = Some(plain.still());
            self.made.clear();
        }
        if self.made.len() > 300 {
            self.made.clear();
        }
        let mut h = DefaultHasher::new();
        format!("{look:?}").hash(&mut h);
        let base = self.base.get_or_insert_with(|| plain.still());
        self.made.entry(h.finish()).or_insert_with(|| looks::dress(base, look, f.wardrobe))
    }
}

pub fn draw(ui: &mut Ui, f: &Facts, s: &mut State, top: f32, bottom: f32) -> f32 {
    let i = s.dress.min(f.sheets.len() - 1);
    let (sheet, plain) = (&f.sheets[i], &f.plain[i]);
    let look = f.cfg.look(&sheet.id);

    let fixed = head(Tab::DressUp) + 4.0;
    let mut y = top + 70.0;
    y = match s.drawer {
        Drawer::Coat => coat(ui, f, s, y, plain, &look),
        Drawer::Eyes => eyes(ui, f, s, y, plain, &look),
        Drawer::Hat => {
            let y = tiles(ui, f, s, y, plain, &look, "", Outfit::ALL, look.outfit, Outfit::title, Pick::Hat);
            colours(ui, y, "Its colour", look.outfit_colour, Pick::HatColour, look.outfit != Outfit::None)
        }
        Drawer::Face => {
            let y = tiles(ui, f, s, y, plain, &look, "", Face::ALL, look.face, Face::title, Pick::Face);
            colours(ui, y, "Colour of the frame", look.face_colour, Pick::FaceColour, look.face != Face::None)
        }
        Drawer::Clothes => {
            let y = tiles(ui, f, s, y, plain, &look, "", Wear::ALL, look.wear, Wear::title, Pick::Wear);
            colours(ui, y, "Its colour", look.wear_colour, Pick::WearColour, look.wear != Wear::None)
        }
        Drawer::Carry => carry(ui, f, s, y, plain, &look),
        Drawer::Own => own(ui, y, sheet, plain, &look),
    };

    // the drawers' handles stay at the top, over whatever scrolls by
    let view = ui.view.take();
    let bg = ui.pal.bg;
    ui.fill(RX - 8.0, fixed - 4.0, RW + 16.0, 66.0, 0.0, bg);
    handles(ui, s, fixed);
    mirror(ui, f, s, i, &look, fixed, bottom);
    ui.view = view;
    y
}

/// The pet, big, with its name and a few moves to look at.
fn mirror(ui: &mut Ui, f: &Facts, s: &State, i: usize, look: &Look, y: f32, bottom: f32) {
    let pal = ui.pal;
    let sheet = &f.sheets[i];
    let h = (bottom - y - 20.0).max(300.0);
    ui.card(X, y, LEFT, h);
    let show = MOVES[s.show.min(MOVES.len() - 1)].0;
    let show = if s.hover == Some(Hit::Look(Pick::Surprise)) { "happy" } else { crate::draw::pick(sheet, show) };
    let tall = (h - 162.0).max(120.0);
    let colour = mix(pal.surface, body_colour(sheet), if pal.dark { 0.3 } else { 0.32 });
    // what only comes out after dark still shows while you're picking it
    let night = f.outside().night() || s.drawer == Drawer::Carry;
    let anim = sheet.anim_at(show, night);
    let fr = frame(anim, s.t);
    // as big as fits. What it carries sticks out on one side, so it moves
    // over instead of shrinking
    let (first, last, rows) = inked(&anim.frames);
    let wide = (last - first) as f32;
    let fits = |z: &f32| rows as f32 * z < tall * 0.7 && wide * z < LEFT - 26.0;
    let scale = [8.0, 7.0, 6.0, 5.0, 4.0].into_iter().find(fits).unwrap_or(3.0);
    let holds = look.carrying(&f.plain[i]).item != Item::None;
    let aside = if holds { (fr.w as f32 - (first + last) as f32) / 2.0 * scale } else { 0.0 };
    let aside = ui.motion.spring("mirror", aside);
    room(ui, fr, &sheet.palette, (X + 8.0, y + 8.0, LEFT - 16.0, tall), colour, (scale, aside));

    let mut cy = y + tall + 16.0;
    let labels = MOVES.map(|m| m.1);
    ui.choices_in(X + 8.0, cy, LEFT - 16.0, &labels, s.show.min(3), &[0, 1, 2, 3].map(Hit::Move));
    cy += 46.0;

    // its name, which you can click and type over
    let (nx, nw) = (X + 12.0, LEFT - 24.0);
    ui.hit(nx, cy, nw, 36.0, Hit::Rename);
    let warm = ui.warm(Hit::Rename);
    let field = if pal.dark { mix(pal.surface, 0xff00_0000, 0.25) } else { mix(pal.bg, pal.text, 0.03) };
    match &s.typing {
        Some(text) => {
            ui.fill(nx, cy, nw, 36.0, 10.0, field);
            ui.stroke(nx, cy, nw, 36.0, 10.0, 2.0, pal.accent);
            let tw = ui.width(Font::Name, text);
            let tx = nx + (nw - tw) / 2.0;
            ui.left(tx, cy, tw + 8.0, 36.0, text, Font::Name, pal.text);
            if (s.t * 1.8).fract() < 0.55 {
                ui.fill(tx + tw + 1.0, cy + 9.0, 1.5, 18.0, 0.0, pal.text);
            }
        }
        None => {
            ui.fill(nx, cy, nw, 36.0, 10.0, mix(pal.surface, field, 0.6 + warm * 0.4));
            let tw = ui.width(Font::Name, &sheet.name);
            ui.centre(nx, cy, nw - 18.0, 36.0, &sheet.name, Font::Name, pal.text);
            ui.icon_at(
                "pencil",
                nx + (nw - 18.0 + tw) / 2.0 + 14.0,
                cy + 18.0,
                1.0,
                [mix(pal.subtext, pal.text, warm), pal.accent, field],
                false,
            );
        }
    }
    cy += 46.0;
    let bw = (LEFT - 32.0) / 2.0;
    ui.button(X + 12.0, cy, bw, "dice", "Surprise", Hit::Look(Pick::Surprise), false);
    let plain = Look { name: String::new(), dances: true, ..look.clone() }.is_plain();
    ui.button(X + 20.0 + bw, cy, bw, "undo", if plain { "As drawn" } else { "Undress" }, Hit::Look(Pick::Reset), false);
}

/// The columns that get drawn in at some point in a move, first and last, and
/// how tall it gets.
fn inked(frames: &[Frame]) -> (usize, usize, usize) {
    let (mut first, mut last, mut rows) = (usize::MAX, 0, 1);
    for fr in frames {
        for (n, _) in fr.px.iter().enumerate().filter(|(_, &p)| p != 0) {
            first = first.min(n % fr.w);
            last = last.max(n % fr.w + 1);
            rows = rows.max(fr.h - n / fr.w);
        }
    }
    (first.min(last), last, rows)
}

/// Where the pet gets dressed: a wall, a floor and a round rug.
fn room(ui: &mut Ui, fr: &Frame, palette: &[u32], (x, y, w, h): (f32, f32, f32, f32), colour: u32, (scale, aside): (f32, f32)) {
    let pal = ui.pal;
    let k = ui.k;
    let floor = (h * 0.27).round();
    ui.fade(x, y, w, h, 12.0, mix(colour, pal.surface, 0.3), mix(colour, pal.surface, 0.08));
    let wood = mix(colour, if pal.dark { 0xff00_0000 } else { pal.text }, if pal.dark { 0.24 } else { 0.1 });
    ui.fill(x, y + h - floor, w, floor, 12.0, wood);
    ui.fill(x, y + h - floor, w, 14.0, 0.0, wood);
    ui.fill(x, y + h - floor, w, 2.0, 0.0, mix(wood, pal.text, 0.12));
    let feet = y + h - floor * 0.46;
    let (cx, rug) = (x + w / 2.0, mix(colour, pal.surface, if pal.dark { 0.02 } else { 0.55 }));
    ui.c.ellipse(cx * k, feet * k, w * 0.43 * k, floor * 0.36 * k, mix(rug, pal.accent, 0.35));
    ui.c.ellipse(cx * k, feet * k, w * 0.40 * k, floor * 0.31 * k, rug);
    ui.c.ellipse(cx * k, feet * k, w * 0.32 * k, floor * 0.23 * k, mix(rug, pal.accent, 0.14));
    let shade = if pal.dark { 0x5a00_0000 } else { 0x2820_1830 };
    ui.c.ellipse((cx + aside) * k, feet * k, 6.6 * scale * k, 0.9 * scale * k, shade);
    let clip = ui.clip_box(x, y, w, h);
    ui.sprite_in(fr, palette, cx + aside, feet, scale, (1.0, 1.0), 1.0, clip);
}

fn handles(ui: &mut Ui, s: &State, y: f32) {
    let pal = ui.pal;
    let w = (RW / DRAWERS.len() as f32).floor();
    let open = DRAWERS.iter().position(|d| d.0 == s.drawer).unwrap_or(0);
    ui.card(RX, y, RW, 56.0);
    let px = ui.motion.spring("handle", open as f32 * w);
    ui.fill(RX + 4.0 + px, y + 4.0, w - 4.0, 48.0, 12.0, mix(pal.surface, pal.accent, if pal.dark { 0.2 } else { 0.13 }));
    for (n, (d, icon, label)) in DRAWERS.into_iter().enumerate() {
        let x = RX + 2.0 + n as f32 * w;
        let hit = Hit::Drawer(d);
        ui.hit(x, y, w, 56.0, hit);
        let warm = ui.warm(hit);
        let c = if n == open { pal.text } else { mix(pal.subtext, pal.text, warm) };
        ui.icon_at(icon, x + w / 2.0, y + 19.0 - warm, 1.5, [c, pal.accent, pal.surface], false);
        ui.centre(x, y + 32.0, w, 18.0, label, Font::Small, c);
    }
}

/// A title over a group, with what's picked (or pointed at) beside it.
fn group(ui: &mut Ui, y: f32, title: &str, note: &str) -> f32 {
    let pal = ui.pal;
    ui.left(RX + 2.0, y, RW, 22.0, title, Font::Name, pal.text);
    ui.right(RX, y, RW - 2.0, 22.0, note, Font::Small, pal.subtext);
    y + 30.0
}

/// Every item on a list, worn by the pet.
fn tiles<T: Copy + PartialEq>(
    ui: &mut Ui,
    f: &Facts,
    s: &mut State,
    y: f32,
    plain: &Sheet,
    look: &Look,
    title: &str,
    all: &[T],
    on: T,
    name: fn(T) -> &'static str,
    pick: fn(T) -> Pick,
) -> f32 {
    let over = all.iter().find(|&&t| s.hover == Some(Hit::Look(pick(t))));
    let note = name(*over.unwrap_or(&on));
    let y = if title.is_empty() { group(ui, y, note, "") } else { group(ui, y, title, note) };
    let (cols, gap) = (6, 8.0);
    let w = ((RW - (cols - 1) as f32 * gap) / cols as f32).floor();
    let h = 68.0;
    for (n, &t) in all.iter().enumerate() {
        let (x, ty) = (RX + (n % cols) as f32 * (w + gap), y + (n / cols) as f32 * (h + gap));
        if !ui.visible(ty - 4.0, h + 8.0) {
            continue;
        }
        let mut worn = look.clone();
        pick(t).apply(&mut worn, plain, &mut Rng::new(1));
        // hands empty, unless it's what goes in them that you're picking, and
        // the little pictures are all taken by day
        if s.drawer != Drawer::Carry {
            worn.carry = Some(Carried::default());
        }
        let held = worn.carrying(plain);
        if held.night && held.item != Item::None {
            worn.carry = Some(Carried { night: false, ..held });
        }
        let thumb = s.thumbs.of(plain, &worn, f);
        worn_tile(ui, thumb, (x, ty, w, h), t == on, title == "Markings", Hit::Look(pick(t)));
    }
    y + all.len().div_ceil(cols) as f32 * (h + gap) + 14.0
}

fn worn_tile(ui: &mut Ui, thumb: &Sheet, (x, y, w, h): (f32, f32, f32, f32), on: bool, big: bool, hit: Hit) {
    let warm = ui.tile(x, y, w, h, on, hit);
    let y = y - warm;
    let fr: &Frame = &thumb.anim("idle").frames[0];
    let clip = ui.clip_box(x + 2.0, y + 2.0, w - 4.0, h - 4.0);
    if big {
        // close enough to see the fur, tail or no tail
        let cx = x + w / 2.0 + (fr.w as f32 - 20.0).max(0.0) * 1.5;
        ui.sprite_in(fr, &thumb.palette, cx, y + h - 3.0, 3.0, (1.0, 1.0), 1.0, clip);
        return;
    }
    // something held out in front is what you want to see, so the tail goes
    // out of the picture instead
    if fr.w as f32 * 2.67 > w + 4.0 {
        let cx = (x + 3.0 + fr.w as f32).max(x + w / 2.0);
        ui.sprite_in(fr, &thumb.palette, cx, y + h - 6.0, 2.0, (1.0, 1.0), 1.0, clip);
        return;
    }
    let scale = if fr.h as f32 * 2.67 > h - 8.0 { 2.0 } else { 2.67 };
    ui.sprite_in(fr, &thumb.palette, x + w / 2.0, y + h - 6.0, scale, (1.0, 1.0), 1.0, clip);
}

/// Colours to pick from. The first is "as it was drawn", if there is one.
fn dots(ui: &mut Ui, y: f32, own: Option<u32>, picked: Option<usize>, pick: &dyn Fn(Option<usize>) -> Pick) -> f32 {
    let (r, gap) = (11.0, 9.4);
    let per_row = ((RW + gap) / (r * 2.0 + gap)).floor() as usize;
    let first = own.is_some() as usize;
    for n in 0..SWATCHES.len() + first {
        let cx = RX + 3.0 + r + (n % per_row) as f32 * (r * 2.0 + gap);
        let cy = y + r + 2.0 + (n / per_row) as f32 * (r * 2.0 + gap);
        match own {
            Some(own) if n == 0 => ui.no_swatch(cx, cy, r, Some(own), picked.is_none(), Hit::Look(pick(None))),
            _ => {
                let c = n - first;
                ui.swatch(cx, cy, r, swatch(c), picked == Some(c), Hit::Look(pick(Some(c))));
            }
        }
    }
    y + (SWATCHES.len() + first).div_ceil(per_row) as f32 * (r * 2.0 + gap) + 16.0
}

fn colour_name(c: Option<usize>) -> &'static str {
    c.map_or("As drawn", |c| SWATCHES[c.min(SWATCHES.len() - 1)].0)
}

/// The name of the colour being pointed at, or of the one picked.
fn colour_note(ui: &Ui, picked: Option<usize>, pick: &dyn Fn(Option<usize>) -> Pick) -> &'static str {
    let over = std::iter::once(None).chain((0..SWATCHES.len()).map(Some)).find(|&c| ui.hover == Some(Hit::Look(pick(c))));
    colour_name(over.unwrap_or(picked))
}

fn colours(ui: &mut Ui, y: f32, title: &str, picked: usize, pick: fn(usize) -> Pick, on: bool) -> f32 {
    if !on {
        return y;
    }
    let pick = |c: Option<usize>| pick(c.unwrap_or(0));
    let note = colour_note(ui, Some(picked), &pick);
    let y = group(ui, y, title, note);
    dots(ui, y, None, Some(picked), &pick)
}

fn maybe_colours(ui: &mut Ui, y: f32, title: &str, own: u32, picked: Option<usize>, pick: fn(Option<usize>) -> Pick) -> f32 {
    let note = colour_note(ui, picked, &pick);
    let y = group(ui, y, title, note);
    dots(ui, y, Some(own), picked, &pick)
}

fn slot(plain: &Sheet, slots: &[u8]) -> Option<u32> {
    slots.first().map(|&i| plain.palette[i as usize])
}

fn coat(ui: &mut Ui, f: &Facts, s: &mut State, y: f32, plain: &Sheet, look: &Look) -> f32 {
    let coats = looks::coats(plain);
    let title = |c: &str| if c.is_empty() { "As drawn".to_string() } else { c.to_string() };
    let shown = match s.hover {
        Some(Hit::Look(Pick::Coat(n))) if n < coats.len() => title(&coats[n]),
        _ => title(&look.coat.replace('_', " ")),
    };
    let mut y = group(ui, y, "Colour", &shown);
    let (r, gap) = (13.0, 9.0);
    let per_row = ((RW + gap) / (r * 2.0 + gap)).floor() as usize;
    for (n, coat) in coats.iter().enumerate() {
        let cx = RX + 3.0 + r + (n % per_row) as f32 * (r * 2.0 + gap);
        let cy = y + r + 2.0 + (n / per_row) as f32 * (r * 2.0 + gap);
        let on = look.coat.replace('_', " ").eq_ignore_ascii_case(coat);
        let hit = Hit::Look(Pick::Coat(n));
        let colour = looks::coat_colour(plain, coat);
        if n <= plain.coats.len() {
            // the ones drawn for this pet have a glint in them
            ui.no_swatch(cx, cy, r, Some(colour), on, hit);
        } else {
            ui.swatch(cx, cy, r, colour, on, hit);
        }
    }
    y += coats.len().div_ceil(per_row) as f32 * (r * 2.0 + gap) + 16.0;
    // some markings land on fur that isn't there: a penguin has no room for
    // an eye patch. Those aren't offered.
    let worth_it: Vec<Pattern> =
        Pattern::ALL.iter().copied().filter(|&p| p == look.pattern || p == Pattern::None || shows(s, f, plain, look, p) > 4).collect();
    y = tiles(ui, f, s, y, plain, look, "Markings", &worth_it, look.pattern, Pattern::title, Pick::Pattern);
    if look.pattern != Pattern::None {
        let own = looks::marking_colour(look.pattern, looks::coat_colour(plain, &look.coat));
        y = maybe_colours(ui, y, "Colour of the markings", own, look.pattern_colour, Pick::PatternColour);
    }
    if let Some(c) = slot(plain, &plain.tummy) {
        y = maybe_colours(ui, y, "Tummy", c, look.tummy, Pick::Tummy);
    }
    if let Some(c) = slot(plain, &plain.cheeks) {
        y = maybe_colours(ui, y, "Cheeks", c, look.cheeks, Pick::Cheeks);
    }
    y
}

/// How many pixels of the pet a marking changes.
fn shows(s: &mut State, f: &Facts, plain: &Sheet, look: &Look, pattern: Pattern) -> usize {
    let mut seen = |pattern| {
        let sheet = s.thumbs.of(plain, &Look { pattern, ..look.clone() }, f);
        let frame = &sheet.anim("idle").frames[0];
        frame.px.iter().map(|&p| sheet.palette[p as usize]).collect::<Vec<u32>>()
    };
    let (bare, marked) = (seen(Pattern::None), seen(pattern));
    bare.iter().zip(&marked).filter(|(a, b)| a != b).count()
}

fn eyes(ui: &mut Ui, f: &Facts, s: &mut State, y: f32, plain: &Sheet, look: &Look) -> f32 {
    let y = tiles(ui, f, s, y, plain, look, "Shape", Gaze::ALL, look.gaze, Gaze::title, Pick::Gaze);
    let sides = [Side::Both, Side::Left, Side::Right];
    let at = sides.iter().position(|&x| x == s.side).unwrap_or(0);
    let y = group(ui, y, "Colour", "");
    ui.choices(RX, y, &["Both", "Left", "Right"], at, &sides.map(Hit::EyeSide), false);
    let picked = match s.side {
        Side::Both if look.eyes[0] == look.eyes[1] => look.eyes[0],
        Side::Both => None,
        Side::Left => look.eyes[0],
        Side::Right => look.eyes[1],
    };
    let side = s.side;
    let pick = move |c| Pick::Eyes(side, c);
    let note = colour_note(ui, picked, &pick);
    let sub = ui.pal.subtext;
    ui.right(RX, y, RW - 2.0, 34.0, note, Font::Small, sub);
    let own = plain.eye.map_or(0xff30_2838, |e| plain.palette[e as usize]);
    dots(ui, y + 48.0, Some(own), picked, &pick)
}

fn carry(ui: &mut Ui, f: &Facts, s: &mut State, y: f32, plain: &Sheet, look: &Look) -> f32 {
    let held = look.carrying(plain);
    let own = Carried::parse(&plain.carries).filter(|c| c.item != Item::None);
    // Yuzu was drawn with a lantern, so "nothing" has to be a choice of its
    // own there
    let all: Vec<Option<Item>> = match own {
        Some(_) => std::iter::once(None).chain(Item::ALL.iter().map(|&i| Some(i))).collect(),
        None => Item::ALL.iter().map(|&i| Some(i)).collect(),
    };
    let on = if own.is_some() && look.carry.is_none() { None } else { Some(held.item) };
    let name = |i: Option<Item>| i.map_or("As drawn", Item::title);
    let mut y = tiles(ui, f, s, y, plain, look, "", &all, on, name, Pick::Carry);
    if held.item == Item::None {
        return y;
    }
    y = colours(ui, y, "Its colour", held.colour, Pick::CarryColour, true);
    if held.item == Item::Lantern {
        y = tiles(ui, f, s, y, plain, look, "Shape", Shape::ALL, held.shape, Shape::title, Pick::Shape);
        y = colours(ui, y, "Colour of the light", held.glow, Pick::Glow, true);
    }
    ui.card(RX, y, RW, 60.0);
    ui.switch_row(RX, y, RW, 60.0, "Only after dark", "It stays at home until the evening", held.night, Hit::Look(Pick::AfterDark));
    y + 60.0
}

/// The things a pet was drawn with: a collar, a beret, a jumper.
fn own(ui: &mut Ui, mut y: f32, sheet: &Sheet, plain: &Sheet, look: &Look) -> f32 {
    let pal = ui.pal;
    for (n, t) in plain.things.iter().enumerate() {
        let set = look.things.get(&t.key);
        let off = set == Some(&None);
        let picked = set.copied().flatten();
        let pick = |c| Pick::ThingColour(n, c);
        let note = if off { "Taken off" } else { colour_note(ui, picked, &pick) };
        y = group(ui, y, &t.title, note);
        let own = slot(plain, &t.colours).unwrap_or(pal.surface);
        // with it off, nothing in the row is the one that's picked
        let shown = if off { Some(usize::MAX) } else { picked };
        y = dots(ui, y, Some(own), shown, &pick);
        if !t.bare.is_empty() {
            let label = if off { "Put it back on" } else { "Take it off" };
            ui.link(RX + 2.0, y - 10.0, label, Hit::Look(Pick::ThingOff(n)));
            y += 24.0;
        }
    }
    if plain.things.is_empty() {
        y = group(ui, y, "Nothing of its own", "");
        let about = format!("{} came as it is. The other drawers have plenty to choose from.", sheet.name);
        ui.wrap(RX + 2.0, y - 6.0, RW - 4.0, 40.0, &about, Font::Body, pal.subtext);
        y += 40.0;
    }
    y += 6.0;
    ui.card(RX, y, RW, 60.0);
    ui.switch_row(RX, y, RW, 60.0, "Dances to music", "Off lets it sit the dancing out", look.dances, Hit::Look(Pick::Dances));
    y + 60.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_hat_comes_in_its_own_colour() {
        let plain = crate::sprite::load_built_in().remove(0);
        let mut rng = Rng::new(3);
        let mut l = Look::default();
        Pick::Hat(Outfit::Leaf).apply(&mut l, &plain, &mut rng);
        assert_eq!(l.outfit_colour, Outfit::Leaf.natural());
        Pick::Hat(Outfit::TopHat).apply(&mut l, &plain, &mut rng);
        assert_eq!(l.outfit_colour, Outfit::TopHat.natural());
        // but a colour you picked stays
        Pick::HatColour(3).apply(&mut l, &plain, &mut rng);
        Pick::Hat(Outfit::Crown).apply(&mut l, &plain, &mut rng);
        assert_eq!(l.outfit_colour, 3);
    }

    #[test]
    fn undressing_keeps_the_name() {
        let plain = crate::sprite::load_built_in().remove(0);
        let mut rng = Rng::new(3);
        let mut l = Look { name: "Biscotti".into(), ..Look::default() };
        for _ in 0..50 {
            Pick::Surprise.apply(&mut l, &plain, &mut rng);
            assert_eq!(l.name, "Biscotti");
        }
        Pick::Reset.apply(&mut l, &plain, &mut rng);
        assert_eq!(l, Look { name: "Biscotti".into(), ..Look::default() });
    }

    #[test]
    fn things_come_off_and_go_back_on() {
        let pets = crate::sprite::load_built_in();
        let pickle = pets.iter().find(|p| p.id == "pickle").unwrap();
        let mut rng = Rng::new(3);
        let mut l = Look::default();
        Pick::ThingOff(0).apply(&mut l, pickle, &mut rng);
        assert_eq!(l.things.values().next(), Some(&None));
        Pick::ThingOff(0).apply(&mut l, pickle, &mut rng);
        assert!(l.is_plain());
        // out of range does nothing
        Pick::ThingOff(99).apply(&mut l, pickle, &mut rng);
        assert!(l.is_plain());
    }
}
