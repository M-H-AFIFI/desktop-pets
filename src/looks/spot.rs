//! Finds a pet's face in each of its frames, so everything that goes on it
//! (glasses, scarves, a patch over one eye) stays put while it walks, naps
//! and jumps about.
//!
//! The pet file says where the eyes and the chest are when it's standing
//! still. In every other frame the eyes are looked for near there, and the
//! rest is measured from them.

use crate::sprite::{Frame, Sheet, NO_KIT};

/// Left, top, right, bottom, all inclusive.
pub type Box4 = (i32, i32, i32, i32);

/// Where the face is in one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// The eyes, left one first. A pet with a single eye has it twice.
    pub eyes: [Box4; 2],
    /// Halfway between the eyes.
    pub cx: i32,
    /// The row the eyes rest on. Shut eyes sit on the same row as open ones.
    pub line: i32,
    /// The first row below the chin, where a collar goes.
    pub chest: i32,
}

impl Spot {
    /// The same face after the frame got `x` columns and `y` rows bigger on
    /// the left and the top.
    pub fn moved(self, x: i32, y: i32) -> Spot {
        let eyes = self.eyes.map(|b| (b.0 + x, b.1 + y, b.2 + x, b.3 + y));
        Spot { eyes, cx: self.cx + x, line: self.line + y, chest: self.chest + y }
    }
}

pub fn at(f: &Frame, x: i32, y: i32) -> u8 {
    if x < 0 || y < 0 || x as usize >= f.w || y as usize >= f.h {
        0
    } else {
        f.px[y as usize * f.w + x as usize]
    }
}

/// Every patch of eye colour, as boxes. Corners touching count as joined.
fn patches(f: &Frame, eye: u8) -> Vec<Box4> {
    let mut seen = vec![false; f.px.len()];
    let mut out = Vec::new();
    for start in 0..f.px.len() {
        if f.px[start] != eye || seen[start] {
            continue;
        }
        let mut todo = vec![start];
        seen[start] = true;
        let mut b = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        while let Some(i) = todo.pop() {
            let (x, y) = ((i % f.w) as i32, (i / f.w) as i32);
            b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
            for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                if at(f, x + dx, y + dy) == eye {
                    let j = (y + dy) as usize * f.w + (x + dx) as usize;
                    if !seen[j] {
                        seen[j] = true;
                        todo.push(j);
                    }
                }
            }
        }
        out.push(b);
    }
    out
}

/// The eyes when it's standing still: the patches resting on the row the
/// pet file names, the outermost two.
fn home(sheet: &Sheet) -> Option<[Box4; 2]> {
    let (eye, face) = (sheet.eye?, sheet.face?);
    let on: Vec<Box4> = patches(&sheet.anim("idle").frames[0], eye).into_iter().filter(|b| b.3 == face.0).collect();
    let left = *on.iter().min_by_key(|b| b.0)?;
    let right = *on.iter().max_by_key(|b| b.2)?;
    Some([left, right])
}

/// How much of the head has to line up before a frame with no eyes to go by
/// still counts as showing the face.
const ALIKE: f32 = 0.46;

/// Looks for the faces of one sheet.
pub struct Finder {
    eye: u8,
    home: [Box4; 2],
    chin: i32,
    /// The pet standing still, down to its chin.
    still: Frame,
}

impl Finder {
    pub fn new(sheet: &Sheet) -> Option<Finder> {
        let home = home(sheet)?;
        let (line, chest) = sheet.face?;
        let f = &sheet.anim("idle").frames[0];
        let h = chest.clamp(1, f.h as i32) as usize;
        let still = Frame { w: f.w, h, px: f.px[..h * f.w].to_vec(), off: 0 };
        Some(Finder { eye: sheet.eye?, home, chin: chest - line, still })
    }

    /// The face in `f`, or `None` where it's hidden (behind a wing, or
    /// turned upside down).
    pub fn find(&self, f: &Frame) -> Option<Spot> {
        if f.off & NO_KIT != 0 {
            return None;
        }
        self.by_eye(f).or_else(|| self.by_shape(f))
    }

    /// Eyes squeezed shut are often drawn as a line in the outline's colour.
    /// Then the head is laid over the one standing still to see how far it
    /// has moved.
    fn by_shape(&self, f: &Frame) -> Option<Spot> {
        let mut best = (0.0, 0, 0);
        for dy in -5..=7 {
            for dx in -3..=3 {
                let score = self.alike(f, dx, dy) - (dx.abs() + dy.abs()) as f32 * 0.004;
                if score > best.0 {
                    best = (score, dx, dy);
                }
            }
        }
        let (score, dx, dy) = best;
        if score < ALIKE {
            return None;
        }
        // shut eyes rest where open ones do
        let eyes = self.home.map(|b| (b.0 + dx, b.3 + dy, b.2 + dx, b.3 + dy));
        let line = eyes[0].3.max(eyes[1].3);
        Some(Spot { eyes, cx: (eyes[0].0 + eyes[1].2 + 1) / 2, line, chest: line + self.chin })
    }

    /// The part of the head that's the same in `f`, shifted by this much.
    fn alike(&self, f: &Frame, dx: i32, dy: i32) -> f32 {
        let (mut same, mut all) = (0, 0);
        for y in 0..self.still.h as i32 {
            for x in 0..self.still.w as i32 {
                let (a, b) = (at(&self.still, x, y), at(f, x + dx, y + dy));
                if a != 0 || b != 0 {
                    all += 1;
                    same += (a == b) as i32;
                }
            }
        }
        same as f32 / all.max(1) as f32
    }

    fn by_eye(&self, f: &Frame) -> Option<Spot> {
        let all = patches(f, self.eye);
        let [l, r] = self.home;
        let mut best: Option<(i32, [Box4; 2])> = None;
        for a in &all {
            // how far the head has moved, if this is its left eye
            let (dx, dy) = (a.0 - l.0, a.3 - l.3);
            if dx.abs() > 4 || dy.abs() > 7 {
                continue;
            }
            for b in &all {
                let lean = (b.2 - r.2 - dx).abs() + (b.3 - r.3 - dy).abs() * 2;
                if lean > 3 || (l != r && b.0 <= a.2) {
                    continue;
                }
                let far = dx.abs() + dy.abs() + lean * 2;
                if best.map_or(true, |(d, _)| far < d) {
                    best = Some((far, [*a, *b]));
                }
            }
        }
        let (_, eyes) = best?;
        let line = eyes[0].3.max(eyes[1].3);
        Some(Spot { eyes, cx: (eyes[0].0 + eyes[1].2 + 1) / 2, line, chest: line + self.chin })
    }
}

/// Top row, bottom row and the middle column of what's drawn.
pub fn bounds(f: &Frame) -> Option<(usize, usize, i32)> {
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

/// The middle of the head and the top of it, given the middle of the face
/// where there's one to go by. Without a face the middle is worked out from
/// the top few rows. The top is the first row with something solid under a
/// hat, so it goes between a pair of ears and over a sprout or an antenna.
pub fn head(f: &Frame, face: Option<i32>) -> Option<(i32, usize)> {
    let (top, _, _) = bounds(f)?;
    let cx = face.unwrap_or_else(|| {
        let (mut sum, mut n) = (0i32, 0i32);
        for y in top..(top + 8).min(f.h) {
            for x in (0..f.w).filter(|x| f.px[y * f.w + x] != 0) {
                sum += x as i32;
                n += 1;
            }
        }
        (sum as f32 / n.max(1) as f32).round() as i32
    });
    let under = |y: usize, reach: i32| (cx - reach..cx + reach).filter(|&x| at(f, x, y as i32) != 0).count();
    let crown = (top..f.h).find(|&y| under(y, 4) >= 5).or_else(|| (top..f.h).find(|&y| under(y, 2) > 0))?;
    Some((cx, crown))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprite;

    #[test]
    fn every_pet_has_a_face_wherever_it_can_be_seen() {
        for s in sprite::load_built_in() {
            let finder = Finder::new(&s).unwrap_or_else(|| panic!("{} has no face", s.id));
            for name in ["idle", "blink", "walk", "happy", "drag", "work", "fidget"] {
                for (i, f) in s.anim(name).frames.iter().enumerate() {
                    let spot = finder.find(f);
                    assert!(spot.is_some(), "{} @{name} frame {i}: no face", s.id);
                    let spot = spot.unwrap();
                    let (_, bottom, _) = bounds(f).unwrap();
                    assert!(spot.chest <= bottom as i32 + 1, "{} @{name} frame {i}: its chest is under the floor", s.id);
                }
            }
        }
    }

    #[test]
    fn a_face_keeps_up_with_the_head() {
        for s in sprite::load_built_in() {
            let finder = Finder::new(&s).unwrap();
            let still = finder.find(&s.anim("idle").frames[0]).unwrap();
            assert_eq!((still.line, still.chest), s.face.unwrap(), "{}", s.id);
            // blinking doesn't move it
            for f in &s.anim("blink").frames {
                let shut = finder.find(f).unwrap();
                assert!((shut.line - still.line).abs() <= 1, "{} moves its face to blink", s.id);
                assert!((shut.cx - still.cx).abs() <= 1, "{} moves its face to blink", s.id);
            }
        }
    }
}
