//! Loads the `.pet` text files that hold every pet's palette, personality and
//! animation frames. The format is meant to be edited by hand:
//!
//! ```text
//! name = Mochi
//! speed = 18
//! color k 4a3040
//! @idle 700
//! ....kk....
//! ```
//!
//! Each `@name ms` line starts an animation. Frames follow as rows of
//! characters, one character per pixel, with `.` for transparent pixels and a
//! blank line between frames.

use std::collections::HashMap;
use std::sync::Arc;

use crate::pet::hands::Snack;
use crate::pet::own::{Act, Cue};

#[derive(Clone, Debug)]
pub struct Frame {
    pub w: usize,
    pub h: usize,
    /// Palette indices, row by row. 0 is transparent.
    pub px: Vec<u8>,
    /// What it takes off for this frame: `NO_HAT`, `NO_KIT`, both or neither.
    pub off: u8,
}

/// Its hat is off: it's upside down, or there's something on its head already.
pub const NO_HAT: u8 = 1;
/// No clothes, glasses or anything in its paw: it's inside its shell, say.
pub const NO_KIT: u8 = 2;

#[derive(Clone, Debug)]
pub struct Anim {
    pub ms: u32,
    pub frames: Vec<Frame>,
}

/// How a pet behaves. Every value is read from the pet file so a new pet can
/// be added without touching the code.
#[derive(Clone, Debug)]
pub struct Traits {
    /// Walking speed in sprite pixels per second.
    pub speed: f32,
    /// 0..1, how often it chooses to go for a walk.
    pub energy: f32,
    /// 0..1, how readily it naps.
    pub sleepiness: f32,
    /// 0..1, how keen it is to follow the cursor.
    pub curiosity: f32,
    /// 0..1, how much it shies away from the cursor.
    pub shyness: f32,
    /// 0..1, chance of little hops while walking. 1 means it only ever hops.
    pub hops: f32,
    /// Floats a little above the ground instead of standing on it.
    pub float: bool,
    /// Flies about on little wings, well off the ground, and only lands to sleep.
    pub flies: bool,
    /// Flies, but the way a butterfly does: up, down, and not quite where it
    /// was going. Comes down to sit on things. Goes with `flies`.
    pub flutters: bool,
    /// Flies slowly and smoothly, as if the air were water.
    pub swims: bool,
    /// Falls as if it were on the moon.
    pub floaty: bool,
    /// Lands with a thud that others can feel.
    pub heavy: bool,
    /// Always lands on its feet.
    pub nimble: bool,
    /// 0..1, how often it rolls along instead of walking. Round pets only.
    pub roll: f32,
    /// 0..1, how soft it is: landings squash it flatter and it wobbles longer.
    pub squish: f32,
    /// How it sounds.
    pub voice: crate::sound::Voice,
    /// Sits up and howls at the moon now and then.
    pub howls: bool,
    /// Curls into a ball and dashes off across the taskbar now and then.
    pub dash: bool,
    /// Runs itself a warm bath now and then. Needs a `@bath` animation.
    pub bath: bool,
    /// Has a go at a big roar, which comes out small. Needs a `@roar` animation.
    pub roars: bool,
    /// What goes with its `@own` drawings, the move that's only its own.
    pub own: Option<Act>,
    /// The one thing on the PC it can't resist, and what goes with `@love`.
    pub love: Option<(Cue, Act)>,
    /// Its favourite snack.
    pub snack: Option<Snack>,
}

impl Default for Traits {
    fn default() -> Self {
        Traits {
            speed: 24.0,
            energy: 0.5,
            sleepiness: 0.4,
            curiosity: 0.4,
            shyness: 0.0,
            hops: 0.1,
            float: false,
            flies: false,
            flutters: false,
            swims: false,
            floaty: false,
            heavy: false,
            nimble: false,
            roll: 0.0,
            squish: 0.0,
            voice: crate::sound::Voice::Plain,
            howls: false,
            dash: false,
            bath: false,
            roars: false,
            own: None,
            love: None,
            snack: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Sheet {
    pub id: String,
    pub name: String,
    pub bio: String,
    pub traits: Traits,
    /// ARGB colours; index 0 is always transparent.
    pub palette: Vec<u32>,
    /// The colours its fur, feathers or skin are made of, main one first.
    /// Picking another coat in Dress up recolours these and leaves the
    /// outline, eyes and clothes alone.
    pub body: Vec<u8>,
    /// Coats drawn for this pet in particular, such as a white wolf: a name
    /// and the colours it swaps in.
    pub coats: Vec<Coat>,
    /// The colour of its eyes: the key `e`, unless the file names another.
    pub eye: Option<u8>,
    /// The soft light in the bottom corner of its eyes.
    pub glimmer: Option<u8>,
    /// The outline where the light falls on it. Everywhere else it's the
    /// first colour in the file.
    pub rim: Option<u8>,
    /// In the first frame of `@idle`: the row its eyes rest on, and the
    /// first row below its chin.
    pub face: Option<(i32, i32)>,
    /// The colours of its tummy and its cheeks.
    pub tummy: Vec<u8>,
    pub cheeks: Vec<u8>,
    /// Things of its own that can be recoloured: a collar, a hat, a wing.
    pub things: Vec<Thing>,
    /// What it carries about until you choose something, as `carry.<pet>`
    /// in the settings would say it.
    pub carries: String,
    pub fit: Fit,
    /// Empty columns added on each side, to make room for what it carries.
    pub pad: usize,
    /// Empty rows added above, for a hat or an umbrella.
    pub lift: usize,
    /// The colour a lantern lights up in, when it's holding one.
    pub glow: Option<u8>,
    /// Shared between copies of a sheet until one of them gets dressed.
    anims: HashMap<String, Arc<Anim>>,
    /// Only the few drawings it needs at home have been read in.
    pub resting: bool,
    /// Colours of things that are drawn with it but aren't part of it, like a
    /// rainbow behind a cloud. Hats don't go on top of those.
    pub aside: Vec<u8>,
    /// The same animations with whatever only comes out after dark.
    pub dark: HashMap<String, Arc<Anim>>,
}

/// Something that belongs to one pet in particular.
#[derive(Clone, Debug, PartialEq)]
pub struct Thing {
    pub key: String,
    pub title: String,
    /// Palette slots it's drawn in, the main one first.
    pub colours: Vec<u8>,
    /// What shows instead with it taken off, slot for slot. Empty for things
    /// that don't come off.
    pub bare: Vec<u8>,
}

/// Where clothes go on it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Fit {
    /// Below the chin, on everyone who stands up straight.
    #[default]
    Upright,
    /// The same, but there's hardly anything there. A butterfly's waist.
    Slim,
    /// On its back, for the ones on all fours: left, top, right and bottom
    /// of what a dog's coat would cover when it's standing still.
    Long(i32, i32, i32, i32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Coat {
    pub name: String,
    /// Palette index and the colour that replaces it.
    pub colours: Vec<(u8, u32)>,
}

impl Sheet {
    /// The same pet with only its first standing frame, for a small picture.
    pub fn still(&self) -> Sheet {
        let mut s = self.clone();
        s.dark.clear();
        s.anims.retain(|name, _| name == "idle");
        if let Some(idle) = s.anims.get_mut("idle").map(Arc::make_mut) {
            idle.frames.truncate(1);
        }
        s
    }

    pub fn anim(&self, name: &str) -> &Anim {
        self.anims.get(name).or_else(|| self.anims.get("idle")).expect("every sheet has an idle animation")
    }

    fn keep(&mut self, name: String, mut anim: Anim) {
        if !anim.frames.is_empty() {
            anim.frames.shrink_to_fit();
            self.anims.insert(name, Arc::new(anim));
        }
    }

    /// It's coming out: read in everything it can do.
    pub fn wake(&mut self) {
        if let (true, Some((id, src))) = (self.resting, BUILT_IN.iter().find(|(id, _)| *id == self.id)) {
            if let Ok(all) = parse(id, src) {
                *self = all;
            }
        }
    }

    /// It's gone home. There's no need to keep hundreds of drawings in
    /// memory for somebody who's asleep.
    pub fn rest(&mut self) {
        self.dark = HashMap::new();
        self.anims.retain(|name, _| at_home(name));
        self.anims.shrink_to_fit();
        self.resting = true;
    }

    pub fn has(&self, name: &str) -> bool {
        self.anims.contains_key(name)
    }

    #[cfg(test)]
    pub fn frames(&self) -> impl Iterator<Item = &Frame> {
        self.anims.values().flat_map(|a| a.frames.iter())
    }

    pub fn frames_mut(&mut self) -> impl Iterator<Item = &mut Frame> {
        self.reels_mut().flat_map(|frames| frames.iter_mut())
    }

    /// The frames, an animation at a time.
    pub fn reels_mut(&mut self) -> impl Iterator<Item = &mut Vec<Frame>> {
        self.anims.values_mut().chain(self.dark.values_mut()).map(|a| &mut Arc::make_mut(a).frames)
    }

    /// Every animation with its name.
    pub fn anims(&self) -> impl Iterator<Item = (&String, &Arc<Anim>)> {
        self.anims.iter()
    }

    /// Starts the after-dark versions of these off as copies of the everyday ones.
    pub fn copy_for_dark<'a>(&mut self, names: impl Iterator<Item = &'a String>) {
        self.dark = names.filter_map(|n| Some((n.clone(), self.anims.get(n)?.clone()))).collect();
    }

    /// The frames of one animation, to draw on: the ones for after dark, or
    /// the everyday ones.
    pub fn frames_of(&mut self, name: &str, night: bool) -> Option<&mut Vec<Frame>> {
        let from = if night { &mut self.dark } else { &mut self.anims };
        from.get_mut(name).map(|a| &mut Arc::make_mut(a).frames)
    }

    /// How big the pet itself is, without room for what it's carrying.
    pub fn body_size(&self) -> (usize, usize) {
        let (w, h) = self.size();
        (w - self.pad * 2, h)
    }

    /// The animation as it looks after dark.
    pub fn anim_at(&self, name: &str, night: bool) -> &Anim {
        match self.dark.get(name) {
            Some(a) if night => a,
            _ => self.anim(name),
        }
    }

    pub fn size(&self) -> (usize, usize) {
        let f = &self.anim("idle").frames[0];
        (f.w, f.h)
    }
}

/// Animations every pet needs. Effects sheets are exempt.
#[cfg(test)]
const REQUIRED: [&str; 8] = ["idle", "blink", "walk", "sleep", "happy", "drag", "work", "fidget"];

#[derive(Debug)]
pub struct ParseError {
    pub line: usize,
    pub msg: String,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.msg)
    }
}

pub fn parse(id: &str, src: &str) -> Result<Sheet, ParseError> {
    parse_some(id, src, |_| true)
}

/// Reads a pet file, but only the drawings of the animations that are `wanted`.
fn parse_some(id: &str, src: &str, wanted: fn(&str) -> bool) -> Result<Sheet, ParseError> {
    let mut sheet = Sheet {
        resting: false,
        id: id.to_string(),
        name: id.to_string(),
        bio: String::new(),
        traits: Traits::default(),
        palette: vec![0],
        body: Vec::new(),
        coats: Vec::new(),
        eye: None,
        glimmer: None,
        rim: None,
        face: None,
        tummy: Vec::new(),
        cheeks: Vec::new(),
        things: Vec::new(),
        carries: String::new(),
        fit: Fit::Upright,
        pad: 0,
        lift: 0,
        glow: None,
        anims: HashMap::new(),
        aside: Vec::new(),
        dark: HashMap::new(),
    };
    // read after the colours they name, at the end
    let mut body_keys = String::new();
    let mut coat_lines: Vec<(usize, String)> = Vec::new();
    let mut thing_lines: Vec<(usize, String)> = Vec::new();
    let (mut tummy_keys, mut cheek_keys, mut eye_key) = (String::new(), String::new(), String::from("e"));
    let (mut glimmer_key, mut rim_key, mut glow_key) = (String::new(), String::new(), String::new());
    let mut aside_keys = String::new();
    // `off = own hat 0-6`: which animation, what comes off, and when
    let mut off_lines: Vec<(usize, String)> = Vec::new();
    let mut keys: HashMap<char, u8> = HashMap::new();
    let mut current: Option<(String, Anim)> = None;
    let mut rows: Vec<&str> = Vec::new();
    let mut row_line = 0;

    // Turns the rows collected so far into a frame of the current animation.
    let flush =
        |rows: &mut Vec<&str>, current: &mut Option<(String, Anim)>, keys: &HashMap<char, u8>, line: usize| -> Result<(), ParseError> {
            if rows.is_empty() {
                return Ok(());
            }
            let Some((_, anim)) = current.as_mut() else {
                return Err(ParseError { line, msg: "pixels before any @animation line".into() });
            };
            let w = rows[0].chars().count();
            let mut px = Vec::with_capacity(w * rows.len());
            for (i, r) in rows.iter().enumerate() {
                if r.chars().count() != w {
                    return Err(ParseError { line: line + i, msg: format!("row is not {w} pixels wide") });
                }
                for c in r.chars() {
                    if c == '.' {
                        px.push(0);
                    } else {
                        match keys.get(&c) {
                            Some(&i) => px.push(i),
                            None => return Err(ParseError { line: line + i, msg: format!("unknown colour '{c}'") }),
                        }
                    }
                }
            }
            anim.frames.push(Frame { w, h: rows.len(), px, off: 0 });
            rows.clear();
            Ok(())
        };

    for (n, raw) in src.lines().enumerate() {
        let line = n + 1;
        let t = raw.trim_end();
        if t.is_empty() {
            flush(&mut rows, &mut current, &keys, row_line)?;
            continue;
        }
        if t.starts_with('#') && (current.is_none() || (rows.is_empty() && t.starts_with("# "))) {
            continue;
        }
        if let Some(rest) = t.strip_prefix('@') {
            flush(&mut rows, &mut current, &keys, row_line)?;
            if let Some((name, anim)) = current.take() {
                sheet.keep(name, anim);
            }
            let mut parts = rest.split_whitespace();
            let name = parts.next().unwrap_or_default().to_string();
            let ms = parts.next().and_then(|s| s.parse().ok()).unwrap_or(200);
            current = Some((name, Anim { ms, frames: Vec::new() }));
            continue;
        }
        if let Some((name, _)) = &current {
            if rows.is_empty() {
                row_line = line;
            }
            if wanted(name) {
                rows.push(t);
            }
            continue;
        }
        if let Some(rest) = t.strip_prefix("color ") {
            let mut parts = rest.split_whitespace();
            let key = parts.next().and_then(|k| k.chars().next());
            let rgb = parts.next().and_then(|h| u32::from_str_radix(h, 16).ok());
            match (key, rgb) {
                (Some(k), Some(rgb)) => {
                    if sheet.palette.len() >= 255 {
                        return Err(ParseError { line, msg: "too many colours".into() });
                    }
                    keys.insert(k, sheet.palette.len() as u8);
                    sheet.palette.push(0xff00_0000 | rgb);
                }
                _ => return Err(ParseError { line, msg: "expected `color <key> <rrggbb>`".into() }),
            }
            continue;
        }
        if let Some(rest) = t.strip_prefix("coat ") {
            coat_lines.push((line, rest.to_string()));
            continue;
        }
        if let Some(rest) = t.strip_prefix("thing ") {
            thing_lines.push((line, rest.to_string()));
            continue;
        }
        if let Some((k, v)) = t.split_once('=') {
            let (k, v) = (k.trim(), v.trim());
            let num = || v.parse::<f32>().map_err(|_| ParseError { line, msg: format!("`{k}` needs a number") });
            match k {
                "name" => sheet.name = v.to_string(),
                "bio" => sheet.bio = v.to_string(),
                "speed" => sheet.traits.speed = num()?,
                "energy" => sheet.traits.energy = num()?,
                "sleepiness" => sheet.traits.sleepiness = num()?,
                "curiosity" => sheet.traits.curiosity = num()?,
                "shyness" => sheet.traits.shyness = num()?,
                "hops" => sheet.traits.hops = num()?,
                "float" => sheet.traits.float = v == "true",
                "flies" => sheet.traits.flies = v == "true",
                "flutters" => (sheet.traits.flutters, sheet.traits.flies) = (v == "true", v == "true"),
                "swims" => (sheet.traits.swims, sheet.traits.flies) = (v == "true", v == "true"),
                "floaty" => sheet.traits.floaty = v == "true",
                "heavy" => sheet.traits.heavy = v == "true",
                "nimble" => sheet.traits.nimble = v == "true",
                "glow" => glow_key = v.to_string(),
                "howls" => sheet.traits.howls = v == "true",
                "dash" => sheet.traits.dash = v == "true",
                "bath" => sheet.traits.bath = v == "true",
                "roars" => sheet.traits.roars = v == "true",
                "own" => {
                    let words: Vec<&str> = v.split_whitespace().collect();
                    let bad = || ParseError { line, msg: "own wants seconds, then a move, a sound and an effect".into() };
                    sheet.traits.own = Some(Act::parse(&words).ok_or_else(bad)?);
                }
                "love" => {
                    let words: Vec<&str> = v.split_whitespace().collect();
                    let bad = || ParseError { line, msg: "love wants what it loves, seconds, then a move, a sound and an effect".into() };
                    let cue = words.first().and_then(|k| Cue::from_key(k)).ok_or_else(bad)?;
                    sheet.traits.love = Some((cue, Act::parse(&words[1..]).ok_or_else(bad)?));
                }
                "snack" => {
                    let bad = || ParseError { line, msg: format!("nobody has drawn `{v}` yet") };
                    sheet.traits.snack = Some(Snack::from_key(v).ok_or_else(bad)?);
                }
                "aside" => aside_keys = v.to_string(),
                "off" => off_lines.push((line, v.to_string())),
                "body" => body_keys = v.to_string(),
                "tummy" => tummy_keys = v.to_string(),
                "cheeks" => cheek_keys = v.to_string(),
                "eye" => eye_key = v.to_string(),
                "glimmer" => glimmer_key = v.to_string(),
                "rim" => rim_key = v.to_string(),
                "carries" => sheet.carries = v.to_string(),
                "fit" => {
                    let n: Vec<i32> = v.split_whitespace().skip(1).filter_map(|n| n.parse().ok()).collect();
                    sheet.fit = match (v.split_whitespace().next(), n.as_slice()) {
                        (Some("slim"), []) => Fit::Slim,
                        (Some("long"), &[l, t, r, b]) => Fit::Long(l, t, r, b),
                        _ => return Err(ParseError { line, msg: "`fit` is `slim`, or `long` and a box".into() }),
                    }
                }
                "face" => {
                    let mut rows = v.split_whitespace().map(|n| n.parse::<i32>());
                    match (rows.next(), rows.next()) {
                        (Some(Ok(eyes)), Some(Ok(chest))) => sheet.face = Some((eyes, chest)),
                        _ => return Err(ParseError { line, msg: "`face` needs two rows: the eyes and the chest".into() }),
                    }
                }
                "roll" => sheet.traits.roll = num()?,
                "squish" => sheet.traits.squish = num()?,
                "voice" => sheet.traits.voice = crate::sound::Voice::from_key(v).unwrap_or_default(),
                _ => {} // unknown keys are ignored so old builds can read newer files
            }
            continue;
        }
        return Err(ParseError { line, msg: format!("don't know what to do with `{t}`") });
    }
    flush(&mut rows, &mut current, &keys, row_line)?;
    if let Some((name, anim)) = current.take() {
        sheet.keep(name, anim);
    }
    if sheet.anims.is_empty() {
        return Err(ParseError { line: 0, msg: "no animations".into() });
    }
    let slots = |list: &str, line: usize| -> Result<Vec<u8>, ParseError> {
        let find = |k: &str| keys.get(&k.chars().next()?).copied();
        list.split_whitespace().map(|k| find(k).ok_or(ParseError { line, msg: format!("'{k}' isn't one of the colours") })).collect()
    };
    sheet.body = slots(&body_keys, 0)?;
    sheet.tummy = slots(&tummy_keys, 0)?;
    sheet.cheeks = slots(&cheek_keys, 0)?;
    sheet.eye = slots(&eye_key, 0).ok().and_then(|s| s.first().copied());
    sheet.glimmer = slots(&glimmer_key, 0)?.first().copied();
    sheet.rim = slots(&rim_key, 0)?.first().copied();
    sheet.glow = slots(&glow_key, 0)?.first().copied();
    sheet.aside = slots(&aside_keys, 0)?;
    for (line, rest) in off_lines {
        let bad = || ParseError { line, msg: "off wants an animation, `hat`, `kit` or `all`, and frames like 2-5".into() };
        let words: Vec<&str> = rest.split_whitespace().collect();
        let &[anim, what, when] = words.as_slice() else { return Err(bad()) };
        if !wanted(anim) {
            continue;
        }
        let what = match what {
            "hat" => NO_HAT,
            "kit" => NO_KIT,
            "all" => NO_HAT | NO_KIT,
            _ => return Err(bad()),
        };
        let (from, to) = when.split_once('-').unwrap_or((when, when));
        let (from, to) = (from.parse::<usize>().map_err(|_| bad())?, to.parse::<usize>().map_err(|_| bad())?);
        let frames = sheet.anims.get_mut(anim).and_then(|a| Arc::make_mut(a).frames.get_mut(from..=to)).ok_or_else(bad)?;
        for f in frames {
            f.off |= what;
        }
    }
    // `thing scarf Scarf r q / y y`: a key, a name, the colours it's drawn
    // in, and what shows in their place when it's off
    for (line, rest) in thing_lines {
        let mut parts = rest.splitn(3, ' ');
        let (key, title) = (parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
        let spec = parts.next().unwrap_or_default();
        let (on, off) = spec.split_once('/').unwrap_or((spec, ""));
        let (colours, bare) = (slots(on, line)?, slots(off, line)?);
        if colours.is_empty() || (!bare.is_empty() && bare.len() != colours.len()) {
            return Err(ParseError { line, msg: format!("`{key}` needs its colours, and as many after the slash") });
        }
        sheet.things.push(Thing { key: key.to_string(), title: title.replace('_', " "), colours, bare });
    }
    // `coat Snow y=f4f6fb s=c9cfdc`: a name, then the colours it changes
    for (line, rest) in coat_lines {
        let mut parts = rest.split_whitespace();
        let name = parts.next().unwrap_or_default().replace('_', " ");
        let mut colours = Vec::new();
        for p in parts {
            let swap = p.split_once('=').and_then(|(k, hex)| {
                let i = *keys.get(&k.chars().next()?)?;
                let rgb = u32::from_str_radix(hex, 16).ok()?;
                Some((i, 0xff00_0000 | rgb))
            });
            match swap {
                Some(c) => colours.push(c),
                None => return Err(ParseError { line, msg: format!("can't read `{p}` in this coat") }),
            }
        }
        sheet.coats.push(Coat { name, colours });
    }
    Ok(sheet)
}

/// The pets that ship inside the executable, in the order the menus show them.
pub const BUILT_IN: [(&str, &str); 42] = [
    ("mochi", include_str!("../pets/mochi.pet")),
    ("ember", include_str!("../pets/ember.pet")),
    ("bolt", include_str!("../pets/bolt.pet")),
    ("pip", include_str!("../pets/pip.pet")),
    ("biscuit", include_str!("../pets/biscuit.pet")),
    ("nori", include_str!("../pets/nori.pet")),
    ("moss", include_str!("../pets/moss.pet")),
    ("clover", include_str!("../pets/clover.pet")),
    ("bao", include_str!("../pets/bao.pet")),
    ("fig", include_str!("../pets/fig.pet")),
    ("pebble", include_str!("../pets/pebble.pet")),
    ("bramble", include_str!("../pets/bramble.pet")),
    ("sesame", include_str!("../pets/sesame.pet")),
    ("olive", include_str!("../pets/olive.pet")),
    ("lumi", include_str!("../pets/lumi.pet")),
    ("kai", include_str!("../pets/kai.pet")),
    ("rio", include_str!("../pets/rio.pet")),
    ("gummy", include_str!("../pets/gummy.pet")),
    ("toast", include_str!("../pets/toast.pet")),
    ("nimbus", include_str!("../pets/nimbus.pet")),
    ("blip", include_str!("../pets/blip.pet")),
    ("pom", include_str!("../pets/pom.pet")),
    ("onyx", include_str!("../pets/onyx.pet")),
    ("bizzy", include_str!("../pets/bizzy.pet")),
    ("puddle", include_str!("../pets/puddle.pet")),
    ("lazlo", include_str!("../pets/lazlo.pet")),
    ("praline", include_str!("../pets/praline.pet")),
    ("comet", include_str!("../pets/comet.pet")),
    ("squiggle", include_str!("../pets/squiggle.pet")),
    ("mallow", include_str!("../pets/mallow.pet")),
    ("yuzu", include_str!("../pets/yuzu.pet")),
    ("taro", include_str!("../pets/taro.pet")),
    ("pickle", include_str!("../pets/pickle.pet")),
    ("fudge", include_str!("../pets/fudge.pet")),
    ("sunny", include_str!("../pets/sunny.pet")),
    ("winkle", include_str!("../pets/winkle.pet")),
    ("saffron", include_str!("../pets/saffron.pet")),
    ("glim", include_str!("../pets/glim.pet")),
    ("pesto", include_str!("../pets/pesto.pet")),
    ("juno", include_str!("../pets/juno.pet")),
    ("cobble", include_str!("../pets/cobble.pet")),
    ("puck", include_str!("../pets/puck.pet")),
];

/// The hats, in `outfits.pet`, and the things to carry, in `carry.pet`.
pub const OUTFITS: &str = include_str!("../pets/outfits.pet");
pub const CARRY: &str = include_str!("../pets/carry.pet");

pub const EFFECTS: &str = include_str!("../pets/fx.pet");

/// What a pet that isn't out can do: stand there, or sleep.
fn at_home(anim: &str) -> bool {
    matches!(anim, "idle" | "sleep")
}

/// Every pet with everything it can do.
#[cfg(test)]
pub fn load_built_in() -> Vec<Sheet> {
    load(|_| true)
}

/// Every pet, resting. `Sheet::wake` reads in the rest.
pub fn load_resting() -> Vec<Sheet> {
    let mut all = load(at_home);
    all.iter_mut().for_each(|s| s.resting = true);
    all
}

fn load(wanted: fn(&str) -> bool) -> Vec<Sheet> {
    BUILT_IN
        .iter()
        .map(|(id, src)| {
            let sheet = parse_some(id, src, wanted).unwrap_or_else(|e| panic!("{id}.pet is broken: {e}"));
            assert!(sheet.has("idle"), "{id}.pet has no @idle animation");
            sheet
        })
        .collect()
}

pub fn load_effects() -> Sheet {
    let mut fx = parse("fx", EFFECTS).unwrap_or_else(|e| panic!("fx.pet is broken: {e}"));
    // the effects file has no idle frame of its own; reuse the heart so lookups never fail
    if !fx.has("idle") {
        let any = fx.anims.values().next().cloned().expect("fx.pet has animations");
        fx.anims.insert("idle".into(), any);
    }
    fx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_built_in_pet_has_its_own_voice() {
        let mut seen = Vec::new();
        for (id, src) in BUILT_IN {
            let v = parse(id, src).unwrap().traits.voice;
            assert_ne!(v, crate::sound::Voice::Plain, "{id} has no voice");
            assert!(!seen.contains(&v), "{id} sounds like another pet");
            seen.push(v);
        }
    }

    #[test]
    fn a_resting_pet_is_the_same_pet_once_its_awake() {
        for (mut rested, full) in load_resting().into_iter().zip(load_built_in()) {
            assert_eq!((rested.anims.len(), rested.size()), (2, full.size()), "{}", full.id);
            assert_eq!(rested.palette, full.palette);
            rested.wake();
            assert!(!rested.resting && rested.anims.len() == full.anims.len());
            assert_eq!(rested.anim("own").frames[0].px, full.anim("own").frames[0].px);
            rested.rest();
            assert!(rested.resting && rested.has("idle") && !rested.has("own"));
        }
    }

    #[test]
    fn built_in_pets_parse_and_are_complete() {
        for sheet in load_built_in() {
            let (w, h) = sheet.size();
            for name in REQUIRED {
                assert!(sheet.has(name), "{} is missing @{name}", sheet.id);
                for f in &sheet.anim(name).frames {
                    assert_eq!((f.w, f.h), (w, h), "{} @{name} has an odd frame size", sheet.id);
                }
            }
            assert!(!sheet.bio.is_empty(), "{} needs a bio", sheet.id);
            assert!(sheet.traits.speed > 0.0);
        }
    }

    #[test]
    fn effects_parse() {
        let fx = load_effects();
        for name in ["heart", "z", "alert", "bubble", "sparkle", "cup", "note"] {
            assert!(fx.has(name), "fx is missing @{name}");
        }
    }

    #[test]
    fn small_sheet() {
        let src = "name = Dot\nspeed = 5\ncolor a ff0000\n@idle 100\n.a\na.\n\n..\naa\n";
        let s = parse("dot", src).unwrap();
        assert_eq!(s.name, "Dot");
        assert_eq!(s.traits.speed, 5.0);
        let a = s.anim("idle");
        assert_eq!(a.frames.len(), 2);
        assert_eq!(a.frames[0].px, vec![0, 1, 1, 0]);
        assert_eq!(s.palette[1], 0xffff0000);
    }

    #[test]
    fn errors_point_at_the_line() {
        let err = parse("bad", "color a ff0000\n@idle 100\naa\na\n").unwrap_err();
        assert_eq!(err.line, 4);
        let err = parse("bad", "color a ff0000\n@idle 100\nab\n").unwrap_err();
        assert!(err.msg.contains("unknown colour"));
    }
}
