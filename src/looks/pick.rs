//! The changes you can make to a pet, one at a time. The Dress up page and
//! the tray menus on Linux and macOS both go through here.

use super::{coats, Carried, Face, Gaze, Item, Look, Outfit, Pattern, Shape, Wear, SWATCHES};
use crate::rng::Rng;
use crate::sprite::Sheet;

/// One change to a look. Colours are places in `SWATCHES`, and `None` puts
/// back what was drawn.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Pick {
    /// By its place in `looks::coats`.
    Coat(usize),
    Tummy(Option<usize>),
    Cheeks(Option<usize>),
    Pattern(Pattern),
    PatternColour(Option<usize>),
    /// Which eyes, see [`Side`], and their colour.
    Eyes(Side, Option<usize>),
    Gaze(Gaze),
    Hat(Outfit),
    HatColour(usize),
    Face(Face),
    FaceColour(usize),
    Wear(Wear),
    WearColour(usize),
    /// `None` is whatever it carries of its own accord.
    Carry(Option<Item>),
    CarryColour(usize),
    Glow(usize),
    Shape(Shape),
    AfterDark,
    /// A thing it was drawn with, by its place in the pet's list.
    ThingColour(usize, Option<usize>),
    ThingOff(usize),
    Dances,
    Surprise,
    Reset,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Side {
    Both,
    Left,
    Right,
}

impl Pick {
    /// Makes the change. `plain` is the pet as it was drawn.
    pub fn apply(self, l: &mut Look, plain: &Sheet, rng: &mut Rng) {
        // something in its own colour takes the next one's own colour too
        let next = |old: usize, natural: usize, new: usize| if old == natural { new } else { old };
        match self {
            Pick::Coat(n) => l.coat = coats(plain).get(n).cloned().unwrap_or_default(),
            Pick::Tummy(c) => l.tummy = c,
            Pick::Cheeks(c) => l.cheeks = c,
            Pick::Pattern(p) => l.pattern = p,
            Pick::PatternColour(c) => {
                l.pattern_colour = c;
                if l.pattern == Pattern::None {
                    l.pattern = Pattern::Spots;
                }
            }
            Pick::Eyes(Side::Both, c) => l.eyes = [c; 2],
            Pick::Eyes(Side::Left, c) => l.eyes[0] = c,
            Pick::Eyes(Side::Right, c) => l.eyes[1] = c,
            Pick::Gaze(g) => l.gaze = g,
            Pick::Hat(o) => {
                l.outfit_colour = next(l.outfit_colour, l.outfit.natural(), o.natural());
                l.outfit = o;
            }
            Pick::HatColour(c) => {
                l.outfit_colour = c;
                // with nothing on, a colour puts the beanie on so you see it
                if l.outfit == Outfit::None {
                    l.outfit = Outfit::Beanie;
                }
            }
            Pick::Face(x) => l.face = x,
            Pick::FaceColour(c) => {
                l.face_colour = c;
                if l.face == Face::None {
                    l.face = Face::Glasses;
                }
            }
            Pick::Wear(w) => {
                l.wear_colour = next(l.wear_colour, l.wear.natural(), w.natural());
                l.wear = w;
            }
            Pick::WearColour(c) => {
                l.wear_colour = c;
                if l.wear == Wear::None {
                    l.wear = Wear::Scarf;
                }
            }
            Pick::Carry(None) => l.carry = None,
            Pick::Carry(Some(item)) => {
                let old = l.carrying(plain);
                let colour = next(old.colour, old.item.natural(), item.natural());
                l.carry = Some(Carried { item, colour, ..old });
            }
            Pick::CarryColour(colour) => {
                let old = l.carrying(plain);
                let item = if old.item == Item::None { Item::Balloon } else { old.item };
                l.carry = Some(Carried { item, colour, ..old });
            }
            Pick::Glow(glow) => l.carry = Some(Carried { glow, ..l.carrying(plain) }),
            Pick::Shape(shape) => l.carry = Some(Carried { shape, ..l.carrying(plain) }),
            Pick::AfterDark => {
                let old = l.carrying(plain);
                l.carry = Some(Carried { night: !old.night, ..old });
            }
            Pick::ThingColour(n, c) => {
                if let Some(t) = plain.things.get(n) {
                    match c {
                        Some(c) => l.things.insert(t.key.clone(), Some(c)),
                        None => l.things.remove(&t.key),
                    };
                }
            }
            Pick::ThingOff(n) => {
                if let Some(t) = plain.things.get(n) {
                    if l.things.get(&t.key) == Some(&None) {
                        l.things.remove(&t.key);
                    } else {
                        l.things.insert(t.key.clone(), None);
                    }
                }
            }
            Pick::Dances => l.dances = !l.dances,
            Pick::Reset => *l = Look { name: l.name.clone(), dances: l.dances, ..Look::default() },
            Pick::Surprise => surprise(l, plain, rng),
        }
    }
}

/// Something new to wear, but not everything at once.
fn surprise(l: &mut Look, plain: &Sheet, rng: &mut Rng) {
    fn one<T: Copy>(rng: &mut Rng, from: &[T]) -> T {
        from[(rng.next_u64() % from.len() as u64) as usize]
    }
    let colour = |rng: &mut Rng| (rng.next_u64() % SWATCHES.len() as u64) as usize;
    let mut new = Look { name: l.name.clone(), dances: l.dances, ..Look::default() };
    if rng.chance(0.55) {
        let coats = coats(plain);
        new.coat = coats[(rng.next_u64() % coats.len() as u64) as usize].clone();
    }
    if rng.chance(0.45) {
        new.pattern = one(rng, &Pattern::ALL[1..]);
    }
    if rng.chance(0.3) {
        new.eyes = [Some(colour(rng)); 2];
    }
    if rng.chance(0.2) {
        new.gaze = one(rng, Gaze::ALL);
    }
    if rng.chance(0.65) {
        new.outfit = one(rng, &Outfit::ALL[1..]);
        new.outfit_colour = if rng.chance(0.5) { new.outfit.natural() } else { colour(rng) };
    }
    if rng.chance(0.2) {
        new.face = one(rng, &Face::ALL[1..]);
    }
    if rng.chance(0.6) {
        new.wear = one(rng, &Wear::ALL[1..]);
        new.wear_colour = if rng.chance(0.4) { new.wear.natural() } else { colour(rng) };
    }
    if rng.chance(0.3) {
        let item = one(rng, &Item::ALL[1..]);
        new.carry = Some(Carried { item, colour: item.natural(), shape: one(rng, Shape::ALL), ..Carried::default() });
    }
    *l = new;
}
