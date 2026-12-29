//! Dress up: everything about a pet that you can change. Its name, coat,
//! pattern, eyes, hat, glasses, clothes, whatever it's carrying and the
//! things it was drawn with.
//!
//! Nothing is drawn twice. The pet's own frames are recoloured, and what it
//! wears is placed on it frame by frame, once, when the look changes. After
//! that it's an ordinary sheet like any other and costs nothing extra.

use std::collections::BTreeMap;

use crate::season::Season;
use crate::sprite::Sheet;

mod colour;
mod dress;
mod pick;
mod spot;

#[cfg(any(windows, test))]
pub use colour::to_hsl;
pub use colour::{swatch, swatch_key, swatch_named, SWATCHES};
#[cfg(any(windows, test))]
pub use dress::marking_colour;
pub use dress::{dress, Wardrobe};
pub use pick::{Pick, Side};

/// The longest name the app keeps.
pub const NAME_MAX: usize = 14;

/// A list of things to pick from: each has a key for the settings file and
/// a title for the menus.
macro_rules! choices {
    ($(#[$about:meta])* $name:ident { $first:ident = $first_key:literal, $first_title:literal; $($item:ident = $key:literal, $title:literal;)* }) => {
        $(#[$about])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
        pub enum $name {
            #[default]
            $first,
            $($item,)*
        }

        impl $name {
            pub const ALL: &'static [$name] = &[$name::$first, $($name::$item,)*];

            /// What the settings file calls it.
            pub fn key(self) -> &'static str {
                match self {
                    $name::$first => $first_key,
                    $($name::$item => $key,)*
                }
            }

            pub fn title(self) -> &'static str {
                match self {
                    $name::$first => $first_title,
                    $($name::$item => $title,)*
                }
            }

            pub fn from_key(v: &str) -> Option<$name> {
                let v = v.trim();
                $name::ALL.iter().copied().find(|c| c.key().eq_ignore_ascii_case(v))
            }
        }
    };
}

choices! {
    /// Markings, over the coat.
    Pattern {
        None = "none", "Plain";
        Spots = "spots", "Spots";
        Stripes = "stripes", "Stripes";
        Patch = "patch", "Eye patch";
        Socks = "socks", "Socks";
        Tabby = "tabby", "Tabby";
        Cow = "cow", "Blotches";
        Hood = "hood", "Hood";
        Mask = "mask", "Mask";
        Points = "points", "Ears and toes";
        Dipped = "dipped", "Dipped";
        Split = "split", "Half and half";
        Freckles = "freckles", "Freckles";
        Heart = "heart", "Heart";
        Stars = "stars", "Stars";
        Galaxy = "galaxy", "Night sky";
        Checks = "checks", "Checks";
    }
}

choices! {
    /// How its eyes are drawn.
    Gaze {
        Drawn = "drawn", "As drawn";
        Gentle = "gentle", "Gentle";
        Sparkly = "sparkly", "Sparkly";
        Beady = "beady", "Beady";
        Sleepy = "sleepy", "Sleepy";
    }
}

choices! {
    /// On its head.
    Outfit {
        None = "none", "Nothing";
        Beanie = "beanie", "Beanie";
        Bow = "bow", "Bow";
        Party = "party", "Party hat";
        Crown = "crown", "Crown";
        Flower = "flower", "Flower";
        Cap = "cap", "Cap";
        TopHat = "tophat", "Top hat";
        Headphones = "headphones", "Headphones";
        Straw = "straw", "Straw hat";
        Blossom = "blossom", "Blossoms";
        Leaf = "leaf", "Leaf";
        Bunny = "bunny", "Bunny ears";
        Chef = "chef", "Chef's hat";
        Halo = "halo", "Halo";
        Witch = "witch", "Witch's hat";
        Santa = "santa", "Santa hat";
        Antlers = "antlers", "Antlers";
    }
}

choices! {
    /// On its face.
    Face {
        None = "none", "Nothing";
        Glasses = "glasses", "Glasses";
        Shades = "shades", "Sunglasses";
        ThreeD = "3d", "3D glasses";
        Monocle = "monocle", "Monocle";
        Eyepatch = "eyepatch", "Pirate patch";
    }
}

choices! {
    /// On its body.
    Wear {
        None = "none", "Nothing";
        Scarf = "scarf", "Scarf";
        Bandana = "bandana", "Bandana";
        BowTie = "bowtie", "Bow tie";
        Bell = "bell", "Bell";
        Jumper = "jumper", "Jumper";
        Stripy = "stripy", "Stripy top";
        Hoodie = "hoodie", "Hoodie";
        Raincoat = "raincoat", "Raincoat";
        Dungarees = "dungarees", "Dungarees";
        Waistcoat = "waistcoat", "Waistcoat";
        Robe = "robe", "Robe";
        Cape = "cape", "Cape";
        Tutu = "tutu", "Tutu";
    }
}

choices! {
    /// In its paw.
    Item {
        None = "nothing", "Nothing";
        Lantern = "lantern", "Lantern";
        Balloon = "balloon", "Balloon";
        Umbrella = "umbrella", "Umbrella";
        Flag = "flag", "Flag";
        Flower = "flower", "Flower";
        Wand = "wand", "Magic wand";
        Lolly = "lolly", "Ice lolly";
        Teddy = "teddy", "Teddy";
        Mug = "mug", "Hot cocoa";
        Present = "present", "Present";
    }
}

choices! {
    /// The shape of a lantern.
    Shape {
        Round = "round", "Round";
        Paper = "paper", "Paper";
        Star = "star", "Star";
        Heart = "heart", "Heart";
        Moon = "moon", "Moon";
        Pumpkin = "pumpkin", "Pumpkin";
    }
}

/// Something a pet carries about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Carried {
    pub item: Item,
    pub shape: Shape,
    /// These two are places in `SWATCHES`.
    pub colour: usize,
    pub glow: usize,
    /// Only brought out after dark.
    pub night: bool,
}

impl Default for Carried {
    fn default() -> Carried {
        Carried { item: Item::None, shape: Shape::Round, colour: 6, glow: 2, night: false }
    }
}

impl Carried {
    /// `lantern star cherry honey night`: the thing, the shape if it's a
    /// lantern, its colour, the colour of its light, and whether it only
    /// comes out after dark. Anything after the first word may be left out.
    pub fn parse(v: &str) -> Option<Carried> {
        let mut words = v.split_whitespace();
        let mut c = Carried { item: Item::from_key(words.next()?)?, ..Carried::default() };
        let mut colours = 0;
        for w in words {
            if let Some(s) = Shape::from_key(w) {
                c.shape = s;
            } else if w.eq_ignore_ascii_case("night") {
                c.night = true;
            } else if let Some(i) = swatch_named(w) {
                if colours == 0 {
                    c.colour = i;
                } else {
                    c.glow = i;
                }
                colours += 1;
            }
        }
        Some(c)
    }

    pub fn to_text(self) -> String {
        let mut out = self.item.key().to_string();
        if self.item == Item::Lantern {
            out.push_str(&format!(" {}", self.shape.key()));
        }
        if self.item != Item::None {
            out.push_str(&format!(" {}", swatch_key(self.colour)));
        }
        if self.item == Item::Lantern {
            out.push_str(&format!(" {}", swatch_key(self.glow)));
        }
        if self.night && self.item != Item::None {
            out.push_str(" night");
        }
        out
    }
}

/// How one pet is dressed up. The default is the pet as it was drawn.
/// Colours are places in `SWATCHES`.
#[derive(Clone, PartialEq, Debug)]
pub struct Look {
    /// Empty keeps the pet's own name.
    pub name: String,
    /// Empty for its own colours, otherwise a coat from its pet file or one
    /// of the `SWATCHES`, by name.
    pub coat: String,
    pub tummy: Option<usize>,
    pub cheeks: Option<usize>,
    pub pattern: Pattern,
    /// Left alone, the markings are a darker or lighter shade of the coat.
    pub pattern_colour: Option<usize>,
    /// Left and right.
    pub eyes: [Option<usize>; 2],
    pub gaze: Gaze,
    pub outfit: Outfit,
    pub outfit_colour: usize,
    pub face: Face,
    pub face_colour: usize,
    pub wear: Wear,
    pub wear_colour: usize,
    /// `None` leaves it with whatever it carries of its own accord.
    pub carry: Option<Carried>,
    /// The things it was drawn with, by key: another colour, or `None` for
    /// taken off.
    pub things: BTreeMap<String, Option<usize>>,
    /// Joins in when there's music. On unless you say otherwise.
    pub dances: bool,
}

impl Default for Look {
    fn default() -> Look {
        Look {
            name: String::new(),
            coat: String::new(),
            tummy: None,
            cheeks: None,
            pattern: Pattern::None,
            pattern_colour: None,
            eyes: [None; 2],
            gaze: Gaze::Drawn,
            outfit: Outfit::None,
            outfit_colour: 6,
            face: Face::None,
            face_colour: 5,
            wear: Wear::None,
            wear_colour: 6,
            carry: None,
            things: BTreeMap::new(),
            dances: true,
        }
    }
}

impl Outfit {
    /// The colour it comes in until you pick one: a leaf is green.
    pub fn natural(self) -> usize {
        match self {
            Outfit::Leaf => 11,
            Outfit::Bunny | Outfit::Blossom => 7,
            Outfit::Witch => 15,
            Outfit::TopHat | Outfit::Headphones => 5,
            Outfit::Bow | Outfit::Flower => 7,
            _ => 6,
        }
    }
}

impl Wear {
    pub fn natural(self) -> usize {
        match self {
            Wear::Raincoat => 2,
            Wear::Dungarees => 16,
            Wear::Stripy => 9,
            Wear::Hoodie => 8,
            Wear::Waistcoat => 18,
            Wear::Tutu => 7,
            Wear::Robe => 17,
            _ => 6,
        }
    }
}

impl Item {
    pub fn natural(self) -> usize {
        match self {
            Item::Umbrella => 9,
            Item::Flower => 7,
            Item::Lolly => 10,
            Item::Mug => 13,
            Item::Teddy => 9,
            _ => 6,
        }
    }
}

impl Look {
    pub fn is_plain(&self) -> bool {
        *self == Look::default()
    }

    /// Whether the two would be drawn differently.
    pub fn changes_picture(&self, other: &Look) -> bool {
        let picture = |l: &Look| Look { name: String::new(), dances: true, ..l.clone() };
        picture(self) != picture(other)
    }

    /// What it's carrying: what you picked, or its own thing.
    pub fn carrying(&self, sheet: &Sheet) -> Carried {
        self.carry.or_else(|| Carried::parse(&sheet.carries)).unwrap_or_default()
    }

    /// The same look with something for the season added wherever you
    /// haven't picked anything yourself. `n` makes neighbours differ, and a
    /// pet that was drawn wearing something keeps to that.
    pub fn in_season(&self, season: Season, n: usize, sheet: &Sheet) -> Look {
        let mut l = self.clone();
        let own = |keys: &[&str]| sheet.things.iter().any(|t| keys.contains(&t.key.as_str()));
        let colours: [usize; 4] = match season {
            Season::Spring => [7, 11, 8, 2],
            Season::Summer => [9, 2, 13, 10],
            Season::Autumn => [3, 6, 18, 2],
            Season::Winter => [6, 9, 17, 0],
        };
        let c = colours[n % 4];
        if l.outfit == Outfit::None && !own(&["beret", "hat", "orange", "leaf"]) {
            let hats: &[Outfit] = match season {
                Season::Spring => &[Outfit::Blossom, Outfit::None, Outfit::Flower, Outfit::None],
                Season::Summer => &[Outfit::Straw, Outfit::None, Outfit::None, Outfit::Cap],
                Season::Autumn => &[Outfit::None, Outfit::Leaf, Outfit::Beanie],
                Season::Winter => &[Outfit::Beanie, Outfit::None, Outfit::Santa, Outfit::None, Outfit::Antlers],
            };
            l.outfit = hats[n % hats.len()];
            l.outfit_colour = if l.outfit == Outfit::Santa { 6 } else { c };
        }
        if l.face == Face::None && season == Season::Summer && n % 4 == 1 {
            l.face = Face::Shades;
            l.face_colour = 5;
        }
        if l.wear == Wear::None && !own(&["scarf", "jumper", "bandana", "dress", "pyjamas"]) {
            let clothes: &[Wear] = match season {
                Season::Spring => &[Wear::None, Wear::Bandana],
                Season::Summer => &[Wear::None, Wear::None, Wear::Bandana],
                Season::Autumn => &[Wear::Scarf, Wear::Jumper],
                Season::Winter => &[Wear::Scarf, Wear::Jumper, Wear::Scarf, Wear::Stripy],
            };
            l.wear = clothes[n % clothes.len()];
            l.wear_colour = c;
        }
        l
    }
}

/// Every coat on offer for `sheet`: its own colours first (as an empty
/// name), then any drawn for it, then the swatches. A coat drawn for the pet
/// takes the place of a swatch with the same name.
pub fn coats(sheet: &Sheet) -> Vec<String> {
    let mut out = vec![String::new()];
    out.extend(sheet.coats.iter().map(|c| c.name.clone()));
    out.extend(SWATCHES.iter().filter(|(n, _)| find_coat(sheet, n).is_none()).map(|(n, _)| n.to_string()));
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
    swatch_named(coat).map_or(own, swatch)
}

/// Keeps a typed name tidy: no line breaks or control characters, no
/// spaces at either end, and not too long.
pub fn tidy_name(name: &str) -> String {
    let clean: String = name.chars().filter(|c| !c.is_control()).collect();
    clean.trim().chars().take(NAME_MAX).collect()
}

/// A coat drawn for this pet, by name. `snow_leopard` finds "Snow leopard",
/// since that's how it's easiest to type in the settings file.
fn find_coat<'a>(sheet: &'a Sheet, coat: &str) -> Option<&'a crate::sprite::Coat> {
    let want = coat.replace('_', " ");
    sheet.coats.iter().find(|c| c.name.eq_ignore_ascii_case(want.trim()))
}

#[cfg(test)]
mod tests;
