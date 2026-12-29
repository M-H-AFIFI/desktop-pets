//! The colours of the app's own windows.

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    /// Behind everything, and behind the list of pages.
    pub bg: u32,
    pub side: u32,
    pub surface: u32,
    /// A card with the cursor on it.
    pub raised: u32,
    pub border: u32,
    pub text: u32,
    pub subtext: u32,
    /// Mochi's orange.
    pub accent: u32,
    pub accent_text: u32,
    /// The one button on a page that matters most.
    pub ink: u32,
    pub ink_text: u32,
    pub track: u32,
    /// Drawn in a few faint layers under cards.
    pub shadow: u32,
}

const LIGHT: Palette = Palette {
    dark: false,
    bg: 0xfff3_f2f6,
    side: 0xfffb_fafc,
    surface: 0xffff_ffff,
    raised: 0xffff_ffff,
    border: 0xffe5_e2ea,
    text: 0xff26_2130,
    subtext: 0xff6c_6577,
    accent: 0xffee_6a47,
    accent_text: 0xffff_ffff,
    ink: 0xff2b_2538,
    ink_text: 0xffff_ffff,
    track: 0xffd3_cfdb,
    shadow: 0x0a2a_1f45,
};

const DARK: Palette = Palette {
    dark: true,
    bg: 0xff17_151d,
    side: 0xff1c_1a23,
    surface: 0xff23_202b,
    raised: 0xff2a_2734,
    border: 0xff34_303f,
    text: 0xfff4_f1f8,
    subtext: 0xffaa_a3b7,
    accent: 0xffff_8a68,
    accent_text: 0xff24_1512,
    ink: 0xfff1_edf6,
    ink_text: 0xff23_1f2c,
    track: 0xff4a_4558,
    shadow: 0x2400_0000,
};

pub fn palette(dark: bool) -> Palette {
    if dark {
        DARK
    } else {
        LIGHT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How much two colours stand out from each other, as WCAG counts it.
    fn contrast(a: u32, b: u32) -> f32 {
        let light = |c: u32| {
            let ch = |s: u32| {
                let v = ((c >> s) & 0xff) as f32 / 255.0;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * ch(16) + 0.7152 * ch(8) + 0.0722 * ch(0)
        };
        let (a, b) = (light(a), light(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn everything_can_be_read() {
        for p in [LIGHT, DARK] {
            for behind in [p.bg, p.side, p.surface, p.raised] {
                assert!(contrast(p.text, behind) > 10.0);
                assert!(contrast(p.subtext, behind) > 4.5, "{:x} on {behind:x}: {}", p.subtext, contrast(p.subtext, behind));
                // big shapes and switches need less
                assert!(contrast(p.accent, behind) > 2.7, "{:x}: {}", behind, contrast(p.accent, behind));
            }
            assert!(contrast(p.ink_text, p.ink) > 10.0);
        }
    }
}
