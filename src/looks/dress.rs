//! Puts a look on a pet, frame by frame.

use super::colour::{repaint, shade, to_hsl};
use super::spot::{at, bounds, head, Finder, Spot};
use super::*;
use crate::raster::mix;
use crate::sprite::{Fit, Frame, NO_HAT, NO_KIT};

/// The line everything is outlined in: the first colour of every pet file.
const LINE: u8 = 1;
/// Palette slots of the colour you pick in `outfits.pet` and `carry.pet`:
/// `A` and its shade `a`.
const HAT_MAIN: usize = 2;
const HAT_SHADE: usize = 3;
const CARRY_GRIP: usize = 2;
const CARRY_MAIN: usize = 3;
const CARRY_SHADE: usize = 4;
const CARRY_GLOW: usize = 5;
const CARRY_CORE: usize = 6;

/// What there is to wear and to carry.
pub struct Wardrobe {
    pub hats: Sheet,
    pub carry: Sheet,
}

impl Wardrobe {
    pub fn load() -> Wardrobe {
        let read = |id, src| crate::sprite::parse(id, src).unwrap_or_else(|e| panic!("{id}.pet is broken: {e}"));
        Wardrobe { hats: read("outfits", crate::sprite::OUTFITS), carry: read("carry", crate::sprite::CARRY) }
    }
}

/// The hats' colours with the picked one in place.
pub fn outfit_palette(hats: &Sheet, colour: usize) -> Vec<u32> {
    let mut pal = hats.palette.clone();
    pal[HAT_MAIN] = swatch(colour);
    pal[HAT_SHADE] = shade(swatch(colour), -0.16);
    pal
}

/// The carried things' colours with the picked ones in place.
pub fn carry_palette(carry: &Sheet, colour: usize, glow: usize) -> Vec<u32> {
    let mut pal = carry.palette.clone();
    pal[CARRY_MAIN] = swatch(colour);
    pal[CARRY_SHADE] = shade(swatch(colour), -0.16);
    pal[CARRY_GLOW] = shade(swatch(glow), 0.08);
    pal[CARRY_CORE] = shade(swatch(glow), 0.3);
    pal
}

/// The pet in `base` as `look` dresses it.
pub fn dress(base: &Sheet, look: &Look, wardrobe: &Wardrobe) -> Sheet {
    let mut sheet = base.clone();
    let name = tidy_name(&look.name);
    if !name.is_empty() {
        sheet.name = name;
    }
    paint_coat(&mut sheet, &look.coat);
    if let Some(c) = look.tummy {
        repaint(&mut sheet.palette, &base.tummy, swatch(c));
    }
    if let Some(c) = look.cheeks {
        repaint(&mut sheet.palette, &base.cheeks, swatch(c));
    }
    for thing in &base.things {
        match look.things.get(&thing.key) {
            Some(Some(c)) => repaint(&mut sheet.palette, &thing.colours, swatch(*c)),
            Some(None) if !thing.bare.is_empty() => {
                for px in sheet.frames_mut().flat_map(|f| f.px.iter_mut()) {
                    if let Some(i) = thing.colours.iter().position(|c| c == px) {
                        *px = thing.bare[i];
                    }
                }
            }
            _ => {}
        }
    }
    let finder = Finder::new(base);
    let find = |f: &Frame| finder.as_ref().and_then(|x| x.find(f));
    if look.pattern != Pattern::None && !sheet.body.is_empty() {
        add_pattern(&mut sheet, look, &find);
    }
    if look.gaze != Gaze::Drawn {
        redraw_eyes(&mut sheet, look.gaze, &find);
    }
    if look.eyes != [None; 2] {
        paint_eyes(&mut sheet, look.eyes, &find);
    }
    if look.face != Face::None {
        add_face(&mut sheet, look, &find);
    }
    // from here on frames may grow, so faces are looked for in the part
    // that was there before
    let find = |f: &Frame, pad: usize, lift: usize| find(&inner(f, pad, lift)).map(|s| s.moved(pad as i32, lift as i32));
    if look.wear != Wear::None {
        add_clothes(&mut sheet, look, &find);
    }
    match look.outfit {
        Outfit::None => {}
        Outfit::Headphones => add_headphones(&mut sheet, swatch(look.outfit_colour), &find),
        o if wardrobe.hats.has(o.key()) => add_hat(&mut sheet, &wardrobe.hats, o, look.outfit_colour, &find),
        _ => {}
    }
    let carried = look.carrying(base);
    if carried.item != Item::None {
        add_carried(&mut sheet, carried, wardrobe, &find);
    }
    sheet
}

/// Finds the face in a frame that has grown by this many columns on each
/// side and rows on top.
type Find<'a> = &'a dyn Fn(&Frame, usize, usize) -> Option<Spot>;

fn paint_coat(sheet: &mut Sheet, coat: &str) {
    if coat.is_empty() {
        return;
    }
    if let Some(drawn) = find_coat(sheet, coat).cloned() {
        // shades the coat doesn't name keep their distance from the main one
        let named = |i: &u8| drawn.colours.iter().find(|(k, _)| k == i).map(|&(_, c)| c);
        if let Some(main) = sheet.body.first().and_then(named) {
            let body = sheet.body.clone();
            repaint(&mut sheet.palette, &body, main);
        }
        for &(i, c) in &drawn.colours {
            sheet.palette[i as usize] = c;
        }
    } else if let Some(i) = swatch_named(coat) {
        let body = sheet.body.clone();
        repaint(&mut sheet.palette, &body, swatch(i));
    }
}

/// Adds a colour to the pet's palette and gives its place.
fn mix_in(sheet: &mut Sheet, colour: u32) -> u8 {
    sheet.palette.push(colour);
    (sheet.palette.len() - 1) as u8
}

fn put(f: &mut Frame, x: i32, y: i32, c: u8) {
    if x >= 0 && y >= 0 && (x as usize) < f.w && (y as usize) < f.h {
        f.px[y as usize * f.w + x as usize] = c;
    }
}

/// Makes every frame bigger: `side` columns on the left and the right, so
/// the pet stays in the middle, and `top` rows above.
fn grow(sheet: &mut Sheet, side: usize, top: usize) {
    if side == 0 && top == 0 {
        return;
    }
    sheet.pad += side;
    sheet.lift += top;
    for f in sheet.frames_mut() {
        let (w, h) = (f.w + side * 2, f.h + top);
        let mut px = vec![0u8; w * h];
        for y in 0..f.h {
            let to = (y + top) * w + side;
            px[to..to + f.w].copy_from_slice(&f.px[y * f.w..(y + 1) * f.w]);
        }
        *f = Frame { w, h, px, off: f.off };
    }
}

// ---- the coat -------------------------------------------------------------

/// The colour a pattern has on a coat of `main` until you pick one.
pub fn marking_colour(pattern: Pattern, main: u32) -> u32 {
    let l = to_hsl(main).2;
    match pattern {
        // socks are lighter, unless the pet is already about as light as it gets
        Pattern::Socks if l < 0.8 => shade(main, 0.28),
        Pattern::Socks => shade(main, -0.18),
        Pattern::Stars | Pattern::Galaxy => 0xffff_f0b8,
        Pattern::Heart => swatch(7),
        _ if l < 0.28 => shade(main, 0.24),
        Pattern::Spots | Pattern::Stripes | Pattern::Patch => shade(main, -0.17),
        // darker, and a little towards plum, so it reads as fur and not as dirt
        _ => shade(mix(main, 0xff6b_2f4a, 0.3), -0.1),
    }
}

fn add_pattern(sheet: &mut Sheet, look: &Look, find: &dyn Fn(&Frame) -> Option<Spot>) {
    let pattern = look.pattern;
    let main = sheet.palette[sheet.body[0] as usize];
    let l = to_hsl(main).2;
    let colour = look.pattern_colour.map_or_else(|| marking_colour(pattern, main), swatch);
    let mark = mix_in(sheet, colour);
    let shaded = mix_in(sheet, shade(colour, -0.08));
    let faint = mix_in(sheet, shade(main, if l < 0.3 { 0.16 } else { -0.1 }));
    let mut body = sheet.body.clone();
    if matches!(pattern, Pattern::Heart | Pattern::Stars | Pattern::Freckles) {
        // small enough to look good on a tummy as well
        body.extend(&sheet.tummy);
    }
    for f in sheet.frames_mut() {
        let Some((top, bottom, mid)) = bounds(f) else { continue };
        let spot = find(f);
        for y in 0..f.h as i32 {
            for x in 0..f.w as i32 {
                let here = at(f, x, y);
                let Some(tone) = body.iter().position(|&b| b == here) else { continue };
                let old = Place { x: x - mid, y: y - top as i32 };
                let on = match pattern {
                    Pattern::None => 0,
                    // measured from the top middle, as they always were, so
                    // looks from before 1.9 don't shift
                    Pattern::Spots => {
                        let shift = if (old.y / 4) % 2 == 0 { 0 } else { 2 };
                        (old.y >= 3 && old.y % 4 == 2 && (old.x + 40 + shift) % 4 == 1) as u8
                    }
                    Pattern::Stripes => (old.y >= 3 && old.y % 3 == 0) as u8,
                    Pattern::Patch => ((-6..=-2).contains(&old.x) && (4..=9).contains(&old.y)) as u8,
                    Pattern::Socks => (y + 2 >= bottom as i32) as u8,
                    _ => match &spot {
                        Some(s) => marking(pattern, x, y, s, top as i32, bottom as i32),
                        None => 0,
                    },
                };
                let c = match on {
                    0 => continue,
                    1 if tone > 0 => shaded,
                    1 => mark,
                    _ => faint,
                };
                put(f, x, y, c);
            }
        }
    }
}

struct Place {
    x: i32,
    y: i32,
}

/// Small shapes for the patterns, a row at a time.
const HEART: [&str; 4] = [".#.#.", "#####", ".###.", "..#.."];
const PLUS: [&str; 3] = [".#.", "###", ".#."];

fn stamped(shape: &[&str], x: i32, y: i32) -> bool {
    y >= 0 && x >= 0 && shape.get(y as usize).and_then(|r| r.as_bytes().get(x as usize)) == Some(&b'#')
}

/// Whether a marking covers this pixel: 0 no, 1 yes, 2 faintly.
fn marking(pattern: Pattern, x: i32, y: i32, s: &Spot, top: i32, bottom: i32) -> u8 {
    // twice the distance from the middle of the face, so a face an even
    // number of pixels wide is still the same on both sides
    let across = (2 * x - (s.eyes[0].0 + s.eyes[1].2)).abs();
    let (dx, up, down) = (x - s.cx, y - s.line, y - s.chest);
    let yes = |b: bool| b as u8;
    match pattern {
        // an M on the forehead, whiskery stripes on the cheeks and bars down the sides
        Pattern::Tabby => {
            let brow = (up == -4 && across <= 1)
                || (up == -5 && (across <= 1 || (5..=7).contains(&across)))
                || (up <= -6 && (across <= 1 || (4..=6).contains(&across)));
            let cheek = (up == 1 || up == 3) && across >= 13 && down < 0;
            let side = down >= 0 && down % 2 == 0 && across >= 6;
            yes(brow || cheek || side)
        }
        Pattern::Cow => {
            let blob = |cx: i32, cy: i32, rx: i32, ry: i32, py: i32| {
                let (a, b) = ((dx - cx) * ry, (py - cy) * rx);
                a * a + b * b <= rx * rx * ry * ry + rx * ry
            };
            yes(blob(-5, -2, 3, 3, up) || blob(4, -6, 3, 1, up) || blob(3, 2, 3, 2, down) || blob(-6, 1, 1, 1, down))
        }
        Pattern::Hood => yes(up <= -4 || (up <= -2 && across >= 11) || (down < 0 && across >= 15)),
        Pattern::Mask => yes((-2..=0).contains(&up) || (up == 1 && across >= 5)),
        Pattern::Points => yes(y <= top + 2 || y + 1 >= bottom || across >= 19),
        Pattern::Dipped => match down {
            d if d >= 1 => 1,
            0 => yes(true),
            -1 => yes((x + y) % 2 == 0),
            _ => 0,
        },
        Pattern::Split => yes(2 * x > s.eyes[0].0 + s.eyes[1].2),
        Pattern::Freckles => {
            let w = s.eyes[1].2 - s.eyes[0].0;
            let side = across - (w - 4).max(2);
            yes((up == 2 && (side == 0 || side == 4)) || (up == 3 && side == 2))
        }
        Pattern::Heart => yes(stamped(&HEART, dx + 2, down)),
        Pattern::Stars => {
            let star = |cx: i32, cy: i32, py: i32| stamped(&PLUS, dx - cx + 1, py - cy + 1);
            let dot = |cx: i32, cy: i32, py: i32| dx == cx && py == cy;
            yes(star(-4, -5, up) || star(4, 1, down) || dot(3, -5, up) || dot(6, -3, up) || dot(-6, 1, down) || dot(-2, 2, down))
        }
        Pattern::Galaxy => {
            let n = ((dx + 31) * 7 + (y - s.line + 23) * 13 + (dx + 31) * (y - s.line + 23)) % 19;
            match n {
                0 => 1,
                5 | 11 => 2,
                _ => 0,
            }
        }
        Pattern::Checks => yes((dx + 40).div_euclid(2) % 2 == (up + 40).div_euclid(2) % 2),
        _ => 0,
    }
}

/// Moves the shine in the eyes about, or half shuts them. Eyes that are
/// already shut are left alone.
fn redraw_eyes(sheet: &mut Sheet, gaze: Gaze, find: &dyn Fn(&Frame) -> Option<Spot>) {
    let Some(eye) = sheet.eye else { return };
    let dark = sheet.palette[eye as usize];
    let shine = mix_in(sheet, 0xffff_ffff);
    let glimmer = mix_in(sheet, crate::raster::mix(dark, 0xffff_ffff, 0.42));
    let lid = sheet.body.get(1).or(sheet.body.first()).copied().unwrap_or(eye);
    for f in sheet.frames_mut() {
        let Some(s) = find(f) else { continue };
        for (side, b) in s.eyes.into_iter().enumerate() {
            if b.1 == b.3 {
                continue;
            }
            for y in b.1..=b.3 {
                for x in b.0..=b.2 {
                    put(f, x, y, eye);
                }
            }
            match gaze {
                Gaze::Drawn | Gaze::Beady => {}
                // on the outer side, which gives a softer look than the inner
                Gaze::Gentle => put(f, if side == 0 { b.0 } else { b.2 }, b.1, shine),
                Gaze::Sparkly => {
                    put(f, b.0, b.1, shine);
                    put(f, b.2, b.3, glimmer);
                }
                Gaze::Sleepy => {
                    for x in b.0..=b.2 {
                        put(f, x, b.1, lid);
                    }
                }
            }
        }
    }
}

/// Colours the eyes, darker at the top the way an iris is, and leaves shut
/// eyes as the line they are.
fn paint_eyes(sheet: &mut Sheet, eyes: [Option<usize>; 2], find: &dyn Fn(&Frame) -> Option<Spot>) {
    let Some(eye) = sheet.eye else { return };
    let glimmer = sheet.glimmer;
    let dark = sheet.palette[eye as usize];
    let tones = eyes.map(|c| {
        c.map(|c| {
            let c = swatch(c);
            let l = to_hsl(c).2;
            // pale colours need a little weight or the pet looks startled
            let c = shade(c, if l > 0.7 { -0.14 } else { 0.0 });
            let glow = mix_in(sheet, crate::raster::mix(c, 0xffff_ffff, 0.3));
            (mix_in(sheet, crate::raster::mix(dark, c, 0.45)), mix_in(sheet, c), glow)
        })
    });
    for f in sheet.frames_mut() {
        let Some(s) = find(f) else { continue };
        let one = s.eyes[0] == s.eyes[1];
        for (side, b) in s.eyes.iter().enumerate() {
            if b.1 == b.3 {
                continue;
            }
            for y in b.1..=b.3 {
                for x in b.0..=b.2 {
                    // a single big eye takes the second colour on its right half
                    let side = if one { (2 * x > b.0 + b.2) as usize } else { side };
                    let Some((upper, lower, glow)) = tones[side] else { continue };
                    let p = at(f, x, y);
                    if p == eye {
                        put(f, x, y, if y == b.3 { lower } else { upper });
                    } else if Some(p) == glimmer {
                        put(f, x, y, glow);
                    }
                }
            }
        }
    }
}

// ---- on the face ------------------------------------------------------------

fn add_face(sheet: &mut Sheet, look: &Look, find: &dyn Fn(&Frame) -> Option<Spot>) {
    let Some(eye) = sheet.eye else { return };
    let picked = swatch(look.face_colour);
    let edge = sheet.rim.unwrap_or(LINE);
    let rim = mix_in(sheet, picked);
    let shine = mix_in(sheet, 0xffff_ffff);
    let lens = mix_in(sheet, 0xff24_2130);
    let glint = mix_in(sheet, 0xff5d_5a78);
    let (red, blue) = (mix_in(sheet, 0xffe9_5560), mix_in(sheet, 0xff4a_c3e8));
    let gold = mix_in(sheet, 0xffe8_b84a);
    let kind = look.face;
    let tall = find(&sheet.anim("idle").frames[0]).map_or(1, |s| (s.eyes[0].3 - s.eyes[0].1).max(1));
    for f in sheet.frames_mut() {
        let Some(s) = find(f) else { continue };
        let mut eyes = s.eyes;
        for e in &mut eyes {
            // shut eyes are a single row, but the glasses stay the same size
            e.1 = e.1.min(e.3 - tall);
        }
        let ring = |f: &mut Frame, b: Box, c: u8| {
            for x in b.0 - 1..=b.2 + 1 {
                put(f, x, b.1 - 1, c);
                put(f, x, b.3 + 1, c);
            }
            for y in b.1..=b.3 {
                put(f, b.0 - 1, y, c);
                put(f, b.2 + 1, y, c);
            }
        };
        let fill = |f: &mut Frame, b: Box, c: u8| {
            for y in b.1..=b.3 {
                for x in b.0..=b.2 {
                    put(f, x, y, c);
                }
            }
        };
        let bridge = |f: &mut Frame, c: u8| {
            for x in eyes[0].2 + 2..=eyes[1].0 - 2 {
                put(f, x, eyes[0].1.min(eyes[1].1), c);
            }
        };
        match kind {
            Face::None => {}
            Face::Glasses => {
                for b in eyes {
                    ring(f, b, rim);
                    if at(f, b.2, b.1) != eye {
                        put(f, b.2, b.1, shine);
                    }
                }
                bridge(f, rim);
            }
            Face::Shades | Face::ThreeD => {
                let glass = if kind == Face::Shades { [lens, lens] } else { [red, blue] };
                for (b, g) in eyes.into_iter().zip(glass) {
                    let wide = (b.0 - 1, b.1, b.2 + 1, b.3);
                    fill(f, wide, g);
                    for x in wide.0..=wide.2 {
                        put(f, x, b.1 - 1, rim);
                    }
                    put(f, wide.0 + 1, b.1, if kind == Face::Shades { glint } else { shine });
                }
                for x in eyes[0].2 + 1..=eyes[1].0 - 1 {
                    put(f, x, eyes[0].1 - 1, rim);
                }
            }
            Face::Monocle => {
                let b = eyes[1];
                ring(f, b, gold);
                // the chain hangs down the side
                put(f, b.2 + 1, b.3 + 2, gold);
                put(f, b.2 + 2, b.3 + 3, gold);
            }
            Face::Eyepatch => {
                let b = eyes[0];
                fill(f, (b.0 - 1, b.1 - 1, b.2 + 1, b.3 + 1), lens);
                // round off the lower corners and run the strap over the brow
                for (i, x) in (b.2 + 2..=s.eyes[1].2 + 1).enumerate() {
                    let y = b.1 - 1 - (i as i32 + 2) / 4;
                    if ![0, LINE, edge].contains(&at(f, x, y)) {
                        put(f, x, y, rim);
                    }
                }
            }
        }
    }
}

type Box = super::spot::Box4;

// ---- clothes ------------------------------------------------------------------

/// The part of a frame a jumper would cover: for each row from the collar
/// down, the leftmost and rightmost pixel inside the outline.
fn torso(f: &Frame, s: &Spot, own: &[bool], rim: Option<u8>, least: i32) -> Vec<(i32, i32, i32)> {
    let cloth = |x: i32, y: i32| {
        let p = at(f, x, y);
        p != 0 && p != LINE && Some(p) != rim
    };
    let mut rows = Vec::new();
    let mut gap = 0;
    for y in s.chest..f.h as i32 {
        let Some(mid) = [0, -1, 1, -2, 2, -3, 3].into_iter().map(|d| s.cx + d).find(|&x| cloth(x, y)) else {
            // one row of outline may cross the body, as it does under a wolf's chin
            gap += 1;
            if gap > 1 || rows.is_empty() {
                break;
            }
            continue;
        };
        let (mut l, mut r) = (mid, mid);
        while cloth(l - 1, y) {
            l -= 1;
        }
        while cloth(r + 1, y) {
            r += 1;
        }
        // stop at the legs, and above a laptop or a book held in front
        if r - l < least || (l..=r).any(|x| !own[at(f, x, y) as usize]) {
            break;
        }
        rows.push((y, l, r));
    }
    rows
}

/// The same for someone on all fours: the rows of its back inside the box.
fn along(f: &Frame, (left, top, right, bottom): Box, own: &[bool], rim: Option<u8>) -> Vec<(i32, i32, i32)> {
    let fur = |x: i32, y: i32| {
        let p = at(f, x, y);
        p != 0 && p != LINE && Some(p) != rim && own[p as usize]
    };
    (top..=bottom)
        .filter_map(|y| {
            let l = (left..=right).find(|&x| fur(x, y))?;
            let r = (l..=right).take_while(|&x| fur(x, y)).last()?;
            (r - l > 2).then_some((y, l, r))
        })
        .collect()
}

/// What goes round the neck of someone on all fours, which is on its side.
fn collar(f: &mut Frame, kind: Wear, c: &Cloth, (left, top, _, bottom): Box, own: &[bool], rim: Option<u8>) {
    let mut last = None;
    for y in top..=bottom {
        for x in [left, left + 1] {
            let p = at(f, x, y);
            if p == 0 || p == LINE || Some(p) == rim || !own[p as usize] {
                continue;
            }
            let thin = matches!(kind, Wear::Bell | Wear::BowTie);
            if x == left || !thin {
                put(f, x, y, if x == left { c.main } else { c.dark });
            }
            last = Some((x, y));
        }
    }
    let Some((_, y)) = last else { return };
    let bits: &[(i32, i32, u8)] = match kind {
        Wear::Bell => &[(0, 0, c.gold), (-1, 0, c.gold), (0, -1, c.gold), (-1, -1, c.gold)],
        Wear::BowTie => &[(-1, -1, c.main), (0, 0, c.dark), (1, 1, c.main), (-1, 1, c.main), (1, -1, c.main), (0, -1, c.dark)],
        Wear::Bandana => &[(2, -2, c.main), (2, -3, c.main), (3, -3, c.main), (2, -4, c.main), (2, -1, c.dark)],
        _ => &[(2, -1, c.main), (3, -1, c.dark), (3, 0, c.white), (2, 0, c.white)],
    };
    for &(dx, dy, px) in bits {
        if at(f, left + dx, y + dy) != 0 {
            put(f, left + dx, y + dy, px);
        }
    }
}

/// The shades a piece of clothing is made of.
#[derive(Clone, Copy)]
struct Cloth {
    main: u8,
    dark: u8,
    light: u8,
    white: u8,
    gold: u8,
}

/// Every colour the pet is drawn in while it's just standing or walking.
/// Anything else in a frame is something it's holding.
fn own_colours(sheet: &Sheet) -> Vec<bool> {
    let mut own = vec![false; sheet.palette.len() + 1];
    for name in ["idle", "blink", "walk", "happy"] {
        for &p in sheet.anim(name).frames.iter().flat_map(|f| f.px.iter()) {
            own[p as usize] = true;
        }
    }
    own
}

fn add_clothes(sheet: &mut Sheet, look: &Look, find: Find) {
    let main = swatch(look.wear_colour);
    let l = to_hsl(main).2;
    let (own, rim) = (own_colours(sheet), sheet.rim);
    let c = Cloth {
        main: mix_in(sheet, main),
        dark: mix_in(sheet, shade(main, -0.13)),
        light: mix_in(sheet, shade(main, if l > 0.8 { -0.07 } else { 0.13 })),
        white: mix_in(sheet, if l > 0.85 { 0xffb9_c0d0 } else { 0xffff_fdf6 }),
        gold: mix_in(sheet, 0xffff_d45c),
    };
    let kind = look.wear;
    if matches!(kind, Wear::Cape | Wear::Tutu) {
        // these stick out past the pet's own outline
        grow(sheet, 1, 0);
    }
    let (pad, fit) = (sheet.pad, sheet.fit);
    let still = find(&sheet.anim("idle").frames[0], pad, 0);
    for frames in sheet.reels_mut() {
        let spots = keep_still(frames, frames.iter().map(|f| find(f, pad, 0)).collect());
        for (f, spot) in frames.iter_mut().zip(spots) {
            let Some(mut s) = spot else { continue };
            let rows = match fit {
                Fit::Long(l, t, r, b) => {
                    let Some(still) = still else { continue };
                    let (dx, dy) = (s.cx - still.cx, (s.line - still.line).max(0));
                    let on = (l + pad as i32 + dx, t + dy, r + pad as i32 + dx, b);
                    if matches!(kind, Wear::Scarf | Wear::Bandana | Wear::BowTie | Wear::Bell) {
                        collar(f, kind, &c, on, &own, rim);
                        continue;
                    }
                    s.cx = (on.0 + on.2) / 2;
                    s.eyes = [(s.cx, 0, s.cx, 0); 2];
                    along(f, on, &own, rim)
                }
                _ => torso(f, &s, &own, rim, if fit == Fit::Slim { 1 } else { 4 }),
            };
            let n = rows.len() as i32;
            for (i, &(y, left, right)) in rows.iter().enumerate() {
                let r = i as i32;
                for x in left..=right {
                    let across = (2 * x - (s.eyes[0].0 + s.eyes[1].2)).abs();
                    let edge = x == left || x == right;
                    if let Some(px) = clothing(kind, &c, r, n, across, x - s.cx, edge) {
                        put(f, x, y, px);
                    }
                }
            }
            match kind {
                Wear::Cape => cape(f, &rows, &c),
                Wear::Tutu => ruffle(f, &rows, &c),
                _ => {}
            }
        }
    }
}

/// A frame without the columns and rows that `grow` put on it.
fn inner(f: &Frame, side: usize, top: usize) -> Frame {
    let w = f.w - side * 2;
    let px = (top..f.h).flat_map(|y| f.px[y * f.w + side..y * f.w + side + w].iter().copied()).collect();
    Frame { w, h: f.h - top, px, off: f.off }
}

/// The frame with nothing in it but the pet.
fn alone(f: &Frame, aside: &[u8]) -> Frame {
    let px = f.px.iter().map(|p| if aside.contains(p) { 0 } else { *p }).collect();
    Frame { px, ..*f }
}

/// Where something goes in each frame of an animation. Frames that don't show
/// it borrow from the one before, or the first that does, so it doesn't come
/// and go. If it's mostly out of sight it stays away altogether.
fn keep_still<T: Copy>(frames: &[Frame], spots: Vec<Option<T>>) -> Vec<Option<T>> {
    let worn = |f: &Frame| f.off & NO_KIT == 0;
    let (seen, all) = (spots.iter().flatten().count(), frames.iter().filter(|f| worn(f)).count());
    if seen * 2 < all {
        return vec![None; spots.len()];
    }
    let mut last = spots.iter().flatten().next().copied();
    let mut keep = |(f, s): (&Frame, Option<T>)| {
        last = s.or(last);
        last.filter(|_| worn(f))
    };
    frames.iter().zip(spots).map(&mut keep).collect()
}

/// What colour a piece of clothing is at row `r` of `n`, `across` half
/// pixels out from the middle, `dx` pixels from it.
fn clothing(kind: Wear, c: &Cloth, r: i32, n: i32, across: i32, dx: i32, edge: bool) -> Option<u8> {
    let last = r == n - 1;
    let cloth = Some(if edge { c.dark } else { c.main });
    match kind {
        Wear::None => None,
        Wear::Scarf => match r {
            0 => cloth,
            1 => Some(if dx >= 1 { c.dark } else { c.main }),
            2..=3 if dx == -3 || dx == -2 => Some(if dx == -2 { c.dark } else { c.main }),
            4 if dx == -3 || dx == -2 => Some(c.white),
            _ => None,
        },
        Wear::Bandana => match r {
            0 => cloth,
            1 if across <= 7 => Some(if across == 3 || across == 4 { c.white } else { c.main }),
            2 if across <= 4 => Some(c.main),
            3 if across <= 1 => Some(c.dark),
            _ => None,
        },
        Wear::BowTie => match (r, across) {
            (0 | 1, 0..=1) => Some(c.dark),
            (0, 2..=6) => Some(c.main),
            (1, 2..=6) => Some(if across >= 5 { c.main } else { c.dark }),
            (2, 5..=6) if n > 3 => Some(c.dark),
            _ => None,
        },
        Wear::Bell => match (r, across) {
            (0, 0..=1) => Some(c.gold),
            (0, _) => cloth,
            (1, 0..=1) => Some(c.gold),
            _ => None,
        },
        Wear::Jumper => match r {
            0 => Some(c.light),
            _ if last && n > 2 => Some(c.light),
            _ if edge => Some(c.dark),
            // a cable down the front
            _ if (2..=3).contains(&across) && r % 2 == 1 => Some(c.light),
            _ => Some(c.main),
        },
        Wear::Stripy => match r {
            _ if r % 2 == 1 => Some(c.white),
            _ => cloth,
        },
        Wear::Hoodie => match r {
            0 => Some(c.dark),
            1 | 2 if (2..=3).contains(&across) && n > 3 => Some(c.white),
            _ if n > 3 && r == n - 2 && across <= 7 => Some(c.dark),
            _ => cloth,
        },
        Wear::Raincoat => match r {
            0 => Some(c.light),
            _ if across <= 1 => Some(if r % 2 == 1 { c.white } else { c.dark }),
            _ if last && n > 2 => Some(c.dark),
            _ => cloth,
        },
        Wear::Dungarees => {
            let bib = if n > 4 { 2 } else { 1 };
            match r {
                _ if r < bib => (5..=7).contains(&across).then_some(c.dark),
                _ if r == bib && (5..=7).contains(&across) => Some(c.gold),
                _ if r == bib && across > 9 && n > 4 => None,
                _ if r == bib + 1 && across <= 3 => Some(c.dark),
                _ => cloth,
            }
        }
        Wear::Waistcoat => match (r, across) {
            (_, 0..=2) if r < n - 1 => None,
            (_, 3..=4) if r % 2 == 1 => Some(c.gold),
            _ => cloth,
        },
        Wear::Robe => {
            let sash = (n / 2).max(1);
            match r {
                _ if r == sash && n > 2 => Some(c.gold),
                // the collar crosses over, left side on top
                _ if r < sash && (dx == -r - 1 || dx == r) => Some(c.white),
                _ => cloth,
            }
        }
        Wear::Cape => match (r, across) {
            (0, 0..=1) => Some(c.gold),
            (0, _) => Some(c.main),
            _ if edge => Some(c.dark),
            _ => None,
        },
        Wear::Tutu => {
            if r >= n - 2 && n > 1 {
                Some(if (dx + r) % 2 == 0 { c.light } else { c.main })
            } else {
                None
            }
        }
    }
}

/// The cape hangs down behind: it shows on either side, wider lower down.
fn cape(f: &mut Frame, rows: &[(i32, i32, i32)], c: &Cloth) {
    let n = rows.len() as i32;
    for (i, &(y, left, right)) in rows.iter().enumerate() {
        let out = (1 + i as i32 * 3 / n.max(1)).min(3);
        for (from, step) in [(left - 1, -1), (right + 1, 1)] {
            // step over the pet's outline, then fill what's empty beyond it
            let mut x = from;
            while at(f, x, y) != 0 && (x - from).abs() < 2 {
                x += step;
            }
            for k in 0..out {
                let px = x + k * step;
                if at(f, px, y) == 0 {
                    put(f, px, y, if k == out - 1 { LINE } else { c.main });
                }
            }
        }
    }
}

/// The tutu's frill pokes out on both sides.
fn ruffle(f: &mut Frame, rows: &[(i32, i32, i32)], c: &Cloth) {
    for (i, &(y, left, right)) in rows.iter().rev().take(2).enumerate() {
        for x in [left - 1, right + 1] {
            put(f, x, y, if i == 0 { c.light } else { c.main });
        }
        for x in [left - 2, right + 2] {
            if at(f, x, y) == 0 {
                put(f, x, y, if i == 0 { c.main } else { LINE });
            }
        }
    }
}

// ---- in its paw -----------------------------------------------------------------

/// Both paws are busy or it's upside down.
const HANDS_FULL: [&str; 7] = ["work", "read", "bath", "roll", "howl", "dash", "climb"];

/// The leftmost pixel of a frame between two rows.
fn left_edge(f: &Frame, from: i32, to: i32) -> Option<i32> {
    (0..f.w as i32).find(|&x| (from.max(0)..=to).any(|y| at(f, x, y) != 0))
}

/// `piece` with the row above the grip repeated `more` times.
fn stretched(piece: &Frame, grip: i32, more: usize) -> Frame {
    let row = (grip as usize - 1) * piece.w;
    let mut px = piece.px[..row].to_vec();
    for _ in 0..=more {
        px.extend_from_slice(&piece.px[row..row + piece.w]);
    }
    px.extend_from_slice(&piece.px[row + piece.w..]);
    Frame { w: piece.w, h: piece.h + more, px, off: 0 }
}

fn add_carried(sheet: &mut Sheet, what: Carried, wardrobe: &Wardrobe, find: Find) {
    let key = if what.item == Item::Lantern { format!("lantern-{}", what.shape.key()) } else { what.item.key().to_string() };
    if !wardrobe.carry.has(&key) {
        return;
    }
    let mut piece = wardrobe.carry.anim(&key).frames[0].clone();
    let grip_of =
        |piece: &Frame| piece.px.iter().position(|&p| p as usize == CARRY_GRIP).map(|i| ((i % piece.w) as i32, (i / piece.w) as i32));
    let Some((gx, mut gy)) = grip_of(&piece) else { return };

    let base = sheet.palette.len();
    for c in carry_palette(&wardrobe.carry, what.colour, what.glow).into_iter().skip(1) {
        sheet.palette.push(c);
    }
    let map = |i: u8| (base + i as usize - 1) as u8;
    if what.item == Item::Lantern {
        sheet.glow = Some(map(CARRY_CORE as u8));
    }

    let (pad, lift) = (sheet.pad, sheet.lift);
    // its paw is just under its chin
    let paw = |f: &Frame| Some((find(f, pad, lift)?.chest + 1).min(f.h as i32 - 2));
    if what.item == Item::Umbrella {
        // held high enough to clear its head, and whatever's on it
        let f = &sheet.anim("idle").frames[0];
        if let (Some(y), Some((top, _, _))) = (paw(f), bounds(f)) {
            let canopy = piece.px.chunks(piece.w).filter(|r| r.iter().filter(|&&p| p != 0).count() > 1).count() as i32;
            let more = (y - (top as i32 - 1) - (gy - canopy)).max(0);
            piece = stretched(&piece, gy, more as usize);
            gy += more;
        }
    }
    // it's held out to the side, clear of the face: where the grip goes, and
    // where the arm that holds it starts
    let hold = |name: &str, f: &Frame| -> Option<(i32, i32, i32)> {
        if name == "sleep" {
            // set down on the floor for a nap
            let y = f.h as i32 - piece.h as i32 + gy;
            let x = left_edge(f, y - gy, f.h as i32)?;
            return Some((x - 1, y, x));
        }
        // never so low that the bottom of it is under the floor
        let y = paw(f)?.min(f.h as i32 - piece.h as i32 + gy);
        let side = left_edge(f, y - gy, y - gy + piece.h as i32 - 1)?;
        let body = left_edge(f, y, y).unwrap_or(side);
        Some((side - 1, y, body))
    };
    // where it's held in each frame of an animation, if there's a paw to see
    type Spot = Option<(i32, i32, i32)>;
    let mut spots: Vec<(String, Vec<Spot>)> = Vec::new();
    let (mut side, mut top) = (0, 0);
    for (name, a) in sheet.anims().filter(|(n, _)| !HANDS_FULL.contains(&n.as_str())) {
        let holds = keep_still(&a.frames, a.frames.iter().map(|f| hold(name, &alone(f, &sheet.aside))).collect());
        for (x, y, _) in holds.iter().flatten() {
            side = side.max(gx - x);
            top = top.max(gy - y);
        }
        spots.push((name.clone(), holds));
    }
    grow(sheet, side as usize, top as usize);
    if what.night {
        sheet.copy_for_dark(spots.iter().map(|(n, _)| n));
    }
    for (name, spots) in spots {
        let Some(anim) = sheet.frames_of(&name, what.night) else { continue };
        for (f, spot) in anim.iter_mut().zip(spots) {
            let Some((x, y, body)) = spot else { continue };
            let (x, y, body) = (x + side, y + top, body + side);
            for ax in x + 1..body {
                put(f, ax, y, LINE);
            }
            for py in 0..piece.h as i32 {
                for px in 0..piece.w as i32 {
                    let p = at(&piece, px, py);
                    if p != 0 {
                        put(f, x - gx + px, y - gy + py, map(p));
                    }
                }
            }
        }
    }
}

// ---- on its head ------------------------------------------------------------------

fn add_hat(sheet: &mut Sheet, hats: &Sheet, hat: Outfit, colour: usize, find: Find) {
    let anim = hats.anim(hat.key());
    let piece = &anim.frames[0];
    // the number after the hat's name says how far down over the head it comes
    let sink = anim.ms as i32;
    let base = sheet.palette.len();
    for c in outfit_palette(hats, colour).into_iter().skip(1) {
        sheet.palette.push(c);
    }
    let map = |i: u8| (base + i as usize - 1) as u8;
    let pad = sheet.pad;
    let aside = sheet.aside.clone();
    let wears = |f: &&mut Frame| f.off & NO_HAT == 0;
    let on = |f: &mut Frame| wears(&f).then(|| head(&alone(f, &aside), find(f, pad, 0).map(|s| s.cx))).flatten();
    let spots: Vec<_> = sheet.frames_mut().map(on).collect();
    // how many rows need adding on top so nothing is cut off
    let room = spots.iter().flatten().map(|s| piece.h as i32 - sink - s.1 as i32).max().unwrap_or(0).max(0);
    grow(sheet, 0, room as usize);
    for (f, spot) in sheet.frames_mut().zip(spots) {
        let Some((cx, crown)) = spot else { continue };
        let left = cx - piece.w as i32 / 2;
        let top = crown as i32 + room + sink - piece.h as i32;
        for y in 0..piece.h as i32 {
            for x in 0..piece.w as i32 {
                let p = at(piece, x, y);
                if p != 0 {
                    put(f, left + x, top + y, map(p));
                }
            }
        }
    }
}

/// Headphones have to fit, so they're drawn around each pet's own head.
fn add_headphones(sheet: &mut Sheet, colour: u32, find: Find) {
    let cup = mix_in(sheet, colour);
    let shaded = mix_in(sheet, shade(colour, -0.16));
    let band = mix_in(sheet, 0xff3a_3a4c);
    grow(sheet, 1, 0);
    let pad = sheet.pad;
    let aside = sheet.aside.clone();
    let fit = |f: &Frame| {
        let s = find(f, pad, 0).filter(|_| f.off & NO_HAT == 0)?;
        let f = &alone(f, &aside);
        let (_, crown) = head(f, Some(s.cx))?;
        let y = s.line - 1;
        let (mut l, mut r) = (s.cx, s.cx);
        while at(f, l - 1, y) != 0 {
            l -= 1;
        }
        while at(f, r + 1, y) != 0 && r - s.cx < s.cx - l + 1 {
            r += 1;
        }
        Some((l, r, y, crown as i32))
    };
    let spots: Vec<_> = sheet.frames_mut().map(|f| fit(f)).collect();
    let room = spots.iter().flatten().map(|s| 1 - s.3).max().unwrap_or(0).max(0);
    grow(sheet, 0, room as usize);
    for (f, spot) in sheet.frames_mut().zip(spots) {
        let Some((l, r, y, crown)) = spot else { continue };
        let (y, top) = (y + room, crown + room - 1);
        // the band goes up one side, over the top and down the other
        for x in l + 3..=r - 3 {
            put(f, x, top, band);
        }
        for (k, dy) in [(2, 0), (1, 1), (0, 2)] {
            put(f, l + k, top + dy, band);
            put(f, r - k, top + dy, band);
        }
        for yy in top + 3..y - 1 {
            put(f, l, yy, band);
            put(f, r, yy, band);
        }
        for dy in -2..=1 {
            for (x, c) in [(l - 1, band), (l, cup), (l + 1, shaded), (r + 1, band), (r, cup), (r - 1, shaded)] {
                let corner = (dy == -2 || dy == 1) && (x == l - 1 || x == r + 1);
                if !corner {
                    put(f, x, y + dy, if dy == -2 || dy == 1 { band } else { c });
                }
            }
        }
    }
}
