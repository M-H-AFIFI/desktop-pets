//! Colours to pick from, and making a whole set of shades out of one.

/// Colours to pick from, for coats, eyes, clothes and everything else. New
/// ones go at the end: the settings keep names, but older code counted.
pub const SWATCHES: [(&str, u32); 20] = [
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
    ("Peach", 0xf9bd94),
    ("Coral", 0xf6775f),
    ("Plum", 0x9a4c78),
    ("Violet", 0x6d55bd),
    ("Ocean", 0x3a6cc2),
    ("Teal", 0x2c9a93),
    ("Moss", 0x6e8142),
    ("Silver", 0xa9b1c2),
];

/// A swatch as a colour to draw with. Out of range gives the last one.
pub fn swatch(i: usize) -> u32 {
    0xff00_0000 | SWATCHES[i.min(SWATCHES.len() - 1)].1
}

/// Which swatch goes by this name.
pub fn swatch_named(name: &str) -> Option<usize> {
    SWATCHES.iter().position(|(n, _)| n.eq_ignore_ascii_case(name.trim()))
}

/// Its name as the settings file has it.
pub fn swatch_key(i: usize) -> String {
    SWATCHES[i.min(SWATCHES.len() - 1)].0.to_ascii_lowercase()
}

pub fn to_hsl(c: u32) -> (f32, f32, f32) {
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

pub fn from_hsl(h: f32, s: f32, l: f32) -> u32 {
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
pub fn shade(c: u32, by: f32) -> u32 {
    let (h, s, l) = to_hsl(c);
    from_hsl(h, s, (l + by).clamp(0.04, 0.97))
}

/// Recolours a group of palette slots to `target`. The first is the main
/// one; the others keep how much lighter or darker than it they were, so
/// the shading survives.
pub fn repaint(palette: &mut [u32], slots: &[u8], target: u32) {
    let Some(&main) = slots.first() else { return };
    let (h, s, l) = to_hsl(target);
    let main_l = to_hsl(palette[main as usize]).2;
    for &i in slots {
        let li = to_hsl(palette[i as usize]).2;
        palette[i as usize] = from_hsl(h, s, (l + li - main_l).clamp(0.05, 0.97));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn names_find_their_colour() {
        for (i, (n, _)) in SWATCHES.iter().enumerate() {
            assert_eq!(swatch_named(n), Some(i));
            assert_eq!(swatch_named(&swatch_key(i)), Some(i));
        }
        assert_eq!(swatch_named("beige"), None);
        // the first twelve are the ones 1.8.0 had, in the same order
        assert_eq!(SWATCHES[6].0, "Cherry");
        assert_eq!(SWATCHES[11].0, "Leaf");
    }
}
