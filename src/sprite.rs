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

#[derive(Clone, Debug)]
pub struct Frame {
    pub w: usize,
    pub h: usize,
    /// Palette indices, row by row. 0 is transparent.
    pub px: Vec<u8>,
}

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
    /// 0..1, how often it rolls along instead of walking. Round pets only.
    pub roll: f32,
    /// 0..1, how soft it is: landings squash it flatter and it wobbles longer.
    pub squish: f32,
    /// How it sounds.
    pub voice: crate::sound::Voice,
    /// Sits up and howls at the moon now and then.
    pub howls: bool,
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
            roll: 0.0,
            squish: 0.0,
            voice: crate::sound::Voice::Plain,
            howls: false,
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
    anims: HashMap<String, Anim>,
}

impl Sheet {
    pub fn anim(&self, name: &str) -> &Anim {
        self.anims.get(name).or_else(|| self.anims.get("idle")).expect("every sheet has an idle animation")
    }

    pub fn has(&self, name: &str) -> bool {
        self.anims.contains_key(name)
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
    let mut sheet = Sheet {
        id: id.to_string(),
        name: id.to_string(),
        bio: String::new(),
        traits: Traits::default(),
        palette: vec![0],
        anims: HashMap::new(),
    };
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
            anim.frames.push(Frame { w, h: rows.len(), px });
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
        if t.starts_with('#') && current.is_none() {
            continue;
        }
        if let Some(rest) = t.strip_prefix('@') {
            flush(&mut rows, &mut current, &keys, row_line)?;
            if let Some((name, anim)) = current.take() {
                sheet.anims.insert(name, anim);
            }
            let mut parts = rest.split_whitespace();
            let name = parts.next().unwrap_or_default().to_string();
            let ms = parts.next().and_then(|s| s.parse().ok()).unwrap_or(200);
            current = Some((name, Anim { ms, frames: Vec::new() }));
            continue;
        }
        if current.is_some() {
            if rows.is_empty() {
                row_line = line;
            }
            rows.push(t);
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
                "howls" => sheet.traits.howls = v == "true",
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
        sheet.anims.insert(name, anim);
    }
    if sheet.anims.is_empty() {
        return Err(ParseError { line: 0, msg: "no animations".into() });
    }
    Ok(sheet)
}

/// The pets that ship inside the executable, in the order the menus show them.
pub const BUILT_IN: [(&str, &str); 30] = [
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
];

pub const EFFECTS: &str = include_str!("../pets/fx.pet");

pub fn load_built_in() -> Vec<Sheet> {
    BUILT_IN
        .iter()
        .map(|(id, src)| {
            let sheet = parse(id, src).unwrap_or_else(|e| panic!("{id}.pet is broken: {e}"));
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
