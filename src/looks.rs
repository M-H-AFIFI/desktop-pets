//! Dress up: a name of your own, another coat, a pattern and something to
//! wear, for each pet. Nothing is drawn twice: the pet's own frames are
//! recoloured and the outfit is placed on top of its head in each one, once,
//! when the look changes. After that it's an ordinary sheet like any other.

use crate::sprite::{Frame, Sheet};

/// Colours to pick from, for a coat or for what a pet is wearing.
pub const SWATCHES: [(&str, u32); 12] = [
    ("Snow", 0xf4f3f0),
    ("Cream", 0xf3dfbd),
    ("Honey", 0xf2b54a),
    ("Ginger", 0xe8803a),
    ("Cocoa", 0x8a5a3c),
    ("Charcoal", 0x3e3b48),
    ("Cherry", 0xe25a5a),
    ("Rose", 0xf49ab8),
    ("Lilac", 0xb69be8),
    ("Sky", 0x6fb3ec),
    ("Mint", 0x7fd8b4),
    ("Leaf", 0x7cc45a),
];

/// Palette slots of the outfit colours you pick: `A` and its shade `a`.
const OUTFIT_MAIN: usize = 2;
const OUTFIT_SHADE: usize = 3;

/// The longest name the app keeps.
pub const NAME_MAX: usize = 14;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Pattern {
    #[default]
    None,
    Spots,
    Stripes,
    /// A patch over one eye.
    Patch,
    /// Lighter feet.
    Socks,
}

impl Pattern {
    pub const ALL: [Pattern; 5] = [Pattern::None, Pattern::Spots, Pattern::Stripes, Pattern::Patch, Pattern::Socks];

    pub fn key(self) -> &'static str {
        match self {
            Pattern::None => "none",
            Pattern::Spots => "spots",
            Pattern::Stripes => "stripes",
            Pattern::Patch => "patch",
            Pattern::Socks => "socks",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Pattern::None => "Plain",
            Pattern::Spots => "Spots",
            Pattern::Stripes => "Stripes",
            Pattern::Patch => "Eye patch",
            Pattern::Socks => "Socks",
        }
    }

    pub fn from_key(v: &str) -> Option<Pattern> {
        Pattern::ALL.into_iter().find(|p| p.key() == v.trim().to_ascii_lowercase())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Outfit {
    #[default]
    None,
    Beanie,
    Bow,
    Party,
    Crown,
    Flower,
    Cap,
    TopHat,
    Glasses,
}

impl Outfit {
    pub const ALL: [Outfit; 9] = [
        Outfit::None,
        Outfit::Beanie,
        Outfit::Bow,
        Outfit::Party,
        Outfit::Crown,
        Outfit::Flower,
        Outfit::Cap,
        Outfit::TopHat,
        Outfit::Glasses,
    ];

    /// Its name in the settings file, and in `outfits.pet`.
    pub fn key(self) -> &'static str {
        match self {
            Outfit::None => "none",
            Outfit::Beanie => "beanie",
            Outfit::Bow => "bow",
            Outfit::Party => "party",
            Outfit::Crown => "crown",
            Outfit::Flower => "flower",
            Outfit::Cap => "cap",
            Outfit::TopHat => "tophat",
            Outfit::Glasses => "glasses",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Outfit::None => "Nothing",
            Outfit::Beanie => "Beanie",
            Outfit::Bow => "Bow",
            Outfit::Party => "Party hat",
            Outfit::Crown => "Crown",
            Outfit::Flower => "Flower",
            Outfit::Cap => "Cap",
            Outfit::TopHat => "Top hat",
            Outfit::Glasses => "Glasses",
        }
    }

    pub fn from_key(v: &str) -> Option<Outfit> {
        Outfit::ALL.into_iter().find(|o| o.key() == v.trim().to_ascii_lowercase())
    }
}

/// How one pet is dressed up. The default is the pet as it was drawn.
#[derive(Clone, PartialEq, Debug)]
pub struct Look {
    /// Empty keeps the pet's own name.
    pub name: String,
    /// Empty for its own colours, otherwise a coat from its pet file or one
    /// of the `SWATCHES`, by name.
    pub coat: String,
    pub pattern: Pattern,
    pub outfit: Outfit,
    /// Index into `SWATCHES` for what it's wearing.
    pub outfit_colour: usize,
    /// Joins in when there's music. On unless you say otherwise.
    pub dances: bool,
}

impl Default for Look {
    fn default() -> Look {
        Look { name: String::new(), coat: String::new(), pattern: Pattern::None, outfit: Outfit::None, outfit_colour: 6, dances: true }
    }
}

impl Look {
    pub fn is_plain(&self) -> bool {
        *self == Look::default()
    }

    /// Only the parts that change the picture.
    pub fn changes_picture(&self, other: &Look) -> bool {
        (&self.coat, self.pattern, self.outfit, self.outfit_colour) != (&other.coat, other.pattern, other.outfit, other.outfit_colour)
    }
}

/// Every coat on offer for `sheet`: its own colours first (as an empty
/// name), then any drawn for it, then the swatches.
pub fn coats(sheet: &Sheet) -> Vec<String> {
    let mut out = vec![String::new()];
    out.extend(sheet.coats.iter().map(|c| c.name.clone()));
    out.extend(SWATCHES.iter().map(|(n, _)| n.to_string()));
    out
}

/// The colour to show for a coat on its little round button.
pub fn coat_colour(sheet: &Sheet, coat: &str) -> u32 {
    let main = sheet.body.first().copied();
    let own = main.map_or(0xffb0_b0b0, |m| sheet.palette[m as usize]);
    if coat.is_empty() {
        return own;
    }
    if let Some(drawn) = find_coat(sheet, coat) {
        let pick = drawn.colours.iter().find(|&&(i, _)| Some(i) == main).or(drawn.colours.first());
        return pick.map_or(own, |&(_, c)| c);
    }
    swatch(coat).unwrap_or(own)
}

/// The outfits sheet's colours with the picked one in place, for showing
/// an outfit on its own.
pub fn outfit_palette(outfits: &Sheet, colour: usize) -> Vec<u32> {
    let c = 0xff00_0000 | SWATCHES[colour.min(SWATCHES.len() - 1)].1;
    let mut pal = outfits.palette.clone();
    pal[OUTFIT_MAIN] = c;
    pal[OUTFIT_SHADE] = shade(c, -0.16);
    pal
}

/// Keeps a typed name tidy: no line breaks or control characters, no
/// spaces at either end, and not too long.
pub fn tidy_name(name: &str) -> String {
    let clean: String = name.chars().filter(|c| !c.is_control()).collect();
    clean.trim().chars().take(NAME_MAX).collect()
}

// ---- colours -------------------------------------------------------------

fn to_hsl(c: u32) -> (f32, f32, f32) {
    let r = ((c >> 16) & 0xff) as f32 / 255.0;
    let g = ((c >> 8) & 0xff) as f32 / 255.0;
    let b = (c & 0xff) as f32 / 255.0;
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let l = (max + min) / 2.0;
    if max - min < 1e-4 {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h / 6.0, s, l)
}

fn from_hsl(h: f32, s: f32, l: f32) -> u32 {
    let l = l.clamp(0.0, 1.0);
    let channel = |t: f32| -> u32 {
        let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
        let p = 2.0 * l - q;
        let t = t.rem_euclid(1.0);
        let v = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };
        (v.clamp(0.0, 1.0) * 255.0).round() as u32
    };
    0xff00_0000 | channel(h + 1.0 / 3.0) << 16 | channel(h) << 8 | channel(h - 1.0 / 3.0)
}

/// `c` made lighter (positive) or darker by `by`, 0 to 1.
fn shade(c: u32, by: f32) -> u32 {
    let (h, s, l) = to_hsl(c);
    from_hsl(h, s, (l + by).clamp(0.04, 0.97))
}

fn swatch(name: &str) -> Option<u32> {
    SWATCHES.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|&(_, c)| 0xff00_0000 | c)
}

// ---- dressing up ---------------------------------------------------------

/// The pet in `base` as `look` dresses it. `outfits` is the sheet from
/// `outfits.pet`.
pub fn dress(base: &Sheet, look: &Look, outfits: &Sheet) -> Sheet {
    let mut sheet = base.clone();
    let name = tidy_name(&look.name);
    if !name.is_empty() {
        sheet.name = name;
    }
    recolour(&mut sheet, &look.coat);
    if look.pattern != Pattern::None && !sheet.body.is_empty() {
        add_pattern(&mut sheet, look.pattern);
    }
    match look.outfit {
        Outfit::None => {}
        Outfit::Glasses => add_glasses(&mut sheet, SWATCHES[look.outfit_colour.min(SWATCHES.len() - 1)].1),
        o if outfits.has(o.key()) => add_outfit(&mut sheet, outfits, o, SWATCHES[look.outfit_colour.min(SWATCHES.len() - 1)].1),
        _ => {}
    }
    sheet
}

/// A coat drawn for this pet, by name. `snow_leopard` finds "Snow leopard",
/// since that's how it's easiest to type in the settings file.
fn find_coat<'a>(sheet: &'a Sheet, coat: &str) -> Option<&'a crate::sprite::Coat> {
    let want = coat.replace('_', " ");
    sheet.coats.iter().find(|c| c.name.eq_ignore_ascii_case(want.trim()))
}

fn recolour(sheet: &mut Sheet, coat: &str) {
    if coat.is_empty() {
        return;
    }
    if let Some(drawn) = find_coat(sheet, coat).cloned() {
        for (i, c) in drawn.colours {
            sheet.palette[i as usize] = c;
        }
        return;
    }
    let (Some(target), Some(&main)) = (swatch(coat), sheet.body.first()) else { return };
    // each body colour keeps how much lighter or darker than the main one
    // it was, so the shading survives
    let (h, s, l) = to_hsl(target);
    let main_l = to_hsl(sheet.palette[main as usize]).2;
    for &i in &sheet.body.clone() {
        let li = to_hsl(sheet.palette[i as usize]).2;
        sheet.palette[i as usize] = from_hsl(h, s, (l + li - main_l).clamp(0.05, 0.97));
    }
}

/// Where a frame's pixels are: top row, bottom row and the middle column.
fn bounds(f: &Frame) -> Option<(usize, usize, i32)> {
    let (mut top, mut bottom, mut left, mut right) = (usize::MAX, 0, usize::MAX, 0);
    for y in 0..f.h {
        for x in 0..f.w {
            if f.px[y * f.w + x] != 0 {
                top = top.min(y);
                bottom = bottom.max(y);
                left = left.min(x);
                right = right.max(x);
            }
        }
    }
    (top != usize::MAX).then_some((top, bottom, ((left + right) / 2) as i32))
}

fn add_pattern(sheet: &mut Sheet, pattern: Pattern) {
    let main = sheet.palette[sheet.body[0] as usize];
    let l = to_hsl(main).2;
    let colour = match pattern {
        // socks are lighter, unless the pet is already about as light as it gets
        Pattern::Socks if l < 0.8 => shade(main, 0.28),
        Pattern::Socks => shade(main, -0.18),
        _ if l < 0.28 => shade(main, 0.2),
        _ => shade(main, -0.17),
    };
    let new = sheet.palette.len() as u8;
    sheet.palette.push(colour);
    let body = sheet.body.clone();
    for f in sheet.frames_mut() {
        let Some((top, bottom, cx)) = bounds(f) else { continue };
        for y in 0..f.h {
            for x in 0..f.w {
                let i = y * f.w + x;
                if !body.contains(&f.px[i]) {
                    continue;
                }
                // measured from the top middle, so the pattern moves with the pet
                let (rx, ry) = (x as i32 - cx, y as i32 - top as i32);
                let on = match pattern {
                    Pattern::None => false,
                    Pattern::Spots => {
                        let shift = if (ry / 4) % 2 == 0 { 0 } else { 2 };
                        ry >= 3 && ry % 4 == 2 && (rx + 40 + shift) % 4 == 1
                    }
                    Pattern::Stripes => ry >= 3 && ry % 3 == 0,
                    Pattern::Patch => (-6..=-2).contains(&rx) && (4..=9).contains(&ry),
                    Pattern::Socks => y + 2 >= bottom,
                };
                if on {
                    f.px[i] = new;
                }
            }
        }
    }
}

/// The middle of the head and the top of it, in one frame. The middle is
/// worked out from the top few rows, so a tail sticking out to one side
/// doesn't pull the hat over, and the top is looked for close to the middle,
/// so the hat sits between a pair of ears rather than on one of them.
fn head(f: &Frame) -> Option<(i32, usize)> {
    let (top, _, _) = bounds(f)?;
    let (mut sum, mut n) = (0i32, 0i32);
    for y in top..(top + 8).min(f.h) {
        for x in 0..f.w {
            if f.px[y * f.w + x] != 0 {
                sum += x as i32;
                n += 1;
            }
        }
    }
    let cx = (sum as f32 / n.max(1) as f32).round() as i32;
    let near = |x: usize| (x as i32 - cx).abs() <= 2;
    let crown = (0..f.h).find(|&y| (0..f.w).any(|x| near(x) && f.px[y * f.w + x] != 0))?;
    Some((cx, crown))
}

fn add_outfit(sheet: &mut Sheet, outfits: &Sheet, outfit: Outfit, colour: u32) {
    let anim = outfits.anim(outfit.key());
    let piece = &anim.frames[0];
    // the number after the outfit's name says how far down over the head it comes
    let sink = anim.ms as i32;
    // outfit colours join the pet's palette, with A and a (the second and
    // third colours in outfits.pet) swapped for the picked colour
    let base = sheet.palette.len();
    for (i, &c) in outfits.palette.iter().enumerate().skip(1) {
        sheet.palette.push(match i {
            OUTFIT_MAIN => 0xff00_0000 | colour,
            OUTFIT_SHADE => shade(0xff00_0000 | colour, -0.16),
            _ => c,
        });
    }
    let map = |i: u8| if i == 0 { 0 } else { (base + i as usize - 1) as u8 };

    // first, how many rows each frame needs adding on top so nothing is cut off
    let mut room = 0;
    for f in sheet.frames_mut() {
        if let Some((_, crown)) = head(f) {
            room = room.max(piece.h as i32 - sink - crown as i32);
        }
    }
    let room = room.max(0) as usize;
    for f in sheet.frames_mut() {
        if room > 0 {
            let mut px = vec![0u8; room * f.w];
            px.extend_from_slice(&f.px);
            f.px = px;
            f.h += room;
        }
        let Some((cx, crown)) = head(f) else { continue };
        let left = cx - piece.w as i32 / 2;
        let top = crown as i32 + sink - piece.h as i32;
        for y in 0..piece.h {
            for x in 0..piece.w {
                let p = piece.px[y * piece.w + x];
                let (fx, fy) = (left + x as i32, top + y as i32);
                if p != 0 && fx >= 0 && fy >= 0 && (fx as usize) < f.w && (fy as usize) < f.h {
                    f.px[fy as usize * f.w + fx as usize] = map(p);
                }
            }
        }
    }
}

/// A round frame around each eye and a bridge between them.
fn add_glasses(sheet: &mut Sheet, colour: u32) {
    let Some(eye) = sheet.eye else { return };
    let rim = sheet.palette.len() as u8;
    sheet.palette.push(0xff00_0000 | colour);
    let shine = sheet.palette.len() as u8;
    sheet.palette.push(0xffff_ffff);
    for f in sheet.frames_mut() {
        let Some((_, _, cx)) = bounds(f) else { continue };
        let mut sides = [(i32::MAX, i32::MAX, i32::MIN, i32::MIN); 2];
        for y in 0..f.h {
            for x in 0..f.w {
                if f.px[y * f.w + x] == eye {
                    let s = &mut sides[(x as i32 > cx) as usize];
                    *s = (s.0.min(x as i32), s.1.min(y as i32), s.2.max(x as i32), s.3.max(y as i32));
                }
            }
        }
        if sides.iter().any(|s| s.0 == i32::MAX) {
            continue;
        }
        let set = |x: i32, y: i32, c: u8, f: &mut Frame| {
            if x >= 0 && y >= 0 && (x as usize) < f.w && (y as usize) < f.h && f.px[y as usize * f.w + x as usize] != eye {
                f.px[y as usize * f.w + x as usize] = c;
            }
        };
        for &(x0, y0, x1, y1) in &sides {
            // shut eyes are a single row, but the glasses stay the same size
            let y0 = y0.min(y1 - 1);
            for x in x0 - 1..=x1 + 1 {
                set(x, y0 - 1, rim, f);
                set(x, y1 + 1, rim, f);
            }
            for y in y0..=y1 {
                set(x0 - 1, y, rim, f);
                set(x1 + 1, y, rim, f);
            }
            set(x1, y0, shine, f);
        }
        let (l, r) = (sides[0], sides[1]);
        for x in l.2 + 2..=r.0 - 2 {
            set(x, l.1.min(l.3 - 1), rim, f);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprite;

    fn sheets() -> (Vec<Sheet>, Sheet) {
        (sprite::load_built_in(), sprite::parse("outfits", sprite::OUTFITS).unwrap())
    }

    #[test]
    fn drawn_coats_answer_to_underscores() {
        let (pets, _) = sheets();
        let comet = pets.iter().find(|s| s.id == "comet").unwrap();
        assert!(find_coat(comet, "snow_leopard").is_some());
        assert!(find_coat(comet, "Snow leopard").is_some());
        assert!(find_coat(comet, "tiger").is_none());
    }

    #[test]
    fn colours_round_trip() {
        for c in [0xff123456u32, 0xffffffff, 0xff000000, 0xfff2b54a, 0xff7cc45a] {
            let (h, s, l) = to_hsl(c);
            let back = from_hsl(h, s, l);
            for shift in [0, 8, 16] {
                let (a, b) = ((c >> shift) & 0xff, (back >> shift) & 0xff);
                assert!(a.abs_diff(b) <= 1, "{c:08x} came back as {back:08x}");
            }
        }
    }

    #[test]
    fn a_plain_look_changes_nothing() {
        let (all, outfits) = sheets();
        for s in &all {
            let d = dress(s, &Look::default(), &outfits);
            assert_eq!(d.palette, s.palette);
            assert_eq!(d.name, s.name);
            assert_eq!(d.size(), s.size());
        }
    }

    #[test]
    fn every_pet_says_what_its_body_is() {
        let (all, _) = sheets();
        for s in &all {
            assert!(!s.body.is_empty(), "{} has no body colours", s.id);
        }
    }

    #[test]
    fn a_white_wolf_and_a_green_parrot() {
        let (all, outfits) = sheets();
        let onyx = all.iter().find(|s| s.id == "onyx").unwrap();
        let snow = dress(onyx, &Look { coat: "snow".into(), ..Look::default() }, &outfits);
        let main = snow.palette[snow.body[0] as usize];
        assert!(to_hsl(main).2 > 0.85, "a white wolf should be white");
        assert_eq!(snow.palette[snow.eye.unwrap() as usize], onyx.palette[onyx.eye.unwrap() as usize], "eyes stay the same");

        let rio = all.iter().find(|s| s.id == "rio").unwrap();
        let lime = dress(rio, &Look { coat: "Lime".into(), ..Look::default() }, &outfits);
        let (r, g, b) = {
            let c = lime.palette[lime.body[0] as usize];
            ((c >> 16) & 0xff, (c >> 8) & 0xff, c & 0xff)
        };
        assert!(g > r && g > b, "should be green");
    }

    #[test]
    fn any_pet_takes_any_swatch() {
        let (all, outfits) = sheets();
        for s in &all {
            for (name, _) in SWATCHES {
                let d = dress(s, &Look { coat: name.into(), ..Look::default() }, &outfits);
                assert_eq!(d.palette.len(), s.palette.len());
                // the outline doesn't change
                let first = s.anim("idle").frames[0].px.iter().find(|&&i| i != 0 && !s.body.contains(&i)).copied();
                if let Some(i) = first {
                    assert_eq!(d.palette[i as usize], s.palette[i as usize], "{} {name}", s.id);
                }
            }
        }
    }

    #[test]
    fn outfits_fit_every_pet_and_keep_frames_the_same_size() {
        let (all, outfits) = sheets();
        for s in &all {
            for outfit in Outfit::ALL {
                for pattern in Pattern::ALL {
                    let look = Look { outfit, pattern, coat: "Mint".into(), ..Look::default() };
                    let d = dress(s, &look, &outfits);
                    let (w, h) = d.size();
                    assert_eq!(w, s.size().0);
                    assert!(h >= s.size().1);
                    for f in d.frames() {
                        assert_eq!((f.w, f.h), (w, h), "{} in {:?}", s.id, outfit);
                        assert!(f.px.iter().all(|&i| (i as usize) < d.palette.len()));
                    }
                }
            }
        }
    }

    #[test]
    fn a_hat_goes_on_top() {
        let (all, outfits) = sheets();
        let mochi = all.iter().find(|s| s.id == "mochi").unwrap();
        let d = dress(mochi, &Look { outfit: Outfit::Crown, ..Look::default() }, &outfits);
        let f = &d.anim("idle").frames[0];
        let (top, _, _) = bounds(f).unwrap();
        // the crown's gold shows in the top row
        let gold = d.palette.iter().position(|&c| c == 0xffffd65c).unwrap() as u8;
        assert!((0..f.w).any(|x| f.px[top * f.w + x] == gold || f.px[(top + 1) * f.w + x] == gold));
    }

    #[test]
    fn names_are_kept_tidy() {
        assert_eq!(tidy_name("  Snowy\n"), "Snowy");
        assert_eq!(tidy_name("A really very long name indeed"), "A really very ");
        assert_eq!(tidy_name("\u{7}"), "");
        let (all, outfits) = sheets();
        let d = dress(&all[0], &Look { name: "Biscotti".into(), ..Look::default() }, &outfits);
        assert_eq!(d.name, "Biscotti");
    }

    #[test]
    fn outfit_colours_are_where_the_code_expects() {
        let src = sprite::OUTFITS;
        let keys: Vec<char> = src.lines().filter_map(|l| l.strip_prefix("color ")).filter_map(|l| l.chars().next()).collect();
        assert_eq!(keys.get(OUTFIT_MAIN - 1), Some(&'A'));
        assert_eq!(keys.get(OUTFIT_SHADE - 1), Some(&'a'));
        let (_, outfits) = sheets();
        for o in Outfit::ALL.into_iter().filter(|&o| o != Outfit::None && o != Outfit::Glasses) {
            assert!(outfits.has(o.key()), "outfits.pet has no {}", o.key());
        }
    }

    #[test]
    fn keys_round_trip() {
        for p in Pattern::ALL {
            assert_eq!(Pattern::from_key(p.key()), Some(p));
        }
        for o in Outfit::ALL {
            assert_eq!(Outfit::from_key(o.key()), Some(o));
        }
    }
}
