//! What the app's own windows are drawn with: cards, switches, buttons,
//! sliders and pets on little stages. Shapes and pets go straight onto the
//! canvas. Text is collected in a list and drawn on top by whoever owns the
//! window, since every system has its own way with letters.

use super::motion::Motion;
use super::theme::Palette;
use super::Hit;
use crate::raster::{mix, Canvas};
use crate::sprite::{Anim, Frame, Sheet};

/// The size and weight of a piece of text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Font {
    /// The page's name.
    Title,
    /// Big friendly numbers.
    Number,
    /// Names of pets and cards.
    Name,
    Strong,
    Body,
    Small,
}

impl Font {
    pub const ALL: [Font; 6] = [Font::Title, Font::Number, Font::Name, Font::Strong, Font::Body, Font::Small];

    /// Height in px before scaling, and weight.
    pub fn size(self) -> (f32, i32) {
        match self {
            Font::Title => (25.0, 600),
            Font::Number => (21.0, 600),
            Font::Name => (15.0, 600),
            Font::Strong => (13.5, 600),
            Font::Body => (13.5, 400),
            Font::Small => (12.0, 400),
        }
    }

    /// From one line to the next.
    pub fn line(self) -> f32 {
        (self.size().0 * 1.36).round()
    }

    /// Titles, names and numbers are set in Fredoka, which comes with the
    /// app. Everything else uses the system's own font.
    pub fn round(self) -> bool {
        matches!(self, Font::Title | Font::Number | Font::Name)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Align {
    Left,
    Centre,
    Right,
    /// Several lines, from the top.
    Wrap,
    WrapCentre,
}

/// A box in screen pixels: left, top, right, bottom.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Area {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}

impl Area {
    fn of(x: f32, y: f32, w: f32, h: f32) -> Area {
        Area { l: x.round() as i32, t: y.round() as i32, r: (x + w).round() as i32, b: (y + h).round() as i32 }
    }

    pub fn holds(&self, x: i32, y: i32) -> bool {
        x >= self.l && x < self.r && y >= self.t && y < self.b
    }
}

pub struct Text {
    pub at: Area,
    pub text: String,
    pub font: Font,
    pub colour: u32,
    pub align: Align,
    /// Text on a scrolled page is cut off where the page ends: top, bottom.
    pub clip: Option<(i32, i32)>,
}

pub struct Ui<'a> {
    pub c: &'a mut Canvas,
    /// Screen pixels to one of ours.
    pub k: f32,
    pub pal: Palette,
    pub texts: Vec<Text>,
    pub hits: Vec<(Area, Hit)>,
    pub hover: Option<Hit>,
    pub pressed: Option<Hit>,
    /// Picked with the keyboard.
    pub focus: Option<Hit>,
    /// The part of the window a scrolling page shows in, top to bottom.
    /// Text and buttons outside it are left out.
    pub view: Option<(f32, f32)>,
    /// How far a page that's just been opened has faded in.
    pub shown: f32,
    pub motion: &'a mut Motion,
    pub icons: &'a Sheet,
    pub measure: &'a dyn Fn(Font, &str) -> f32,
}

pub fn frame(anim: &Anim, t: f32) -> &Frame {
    let i = ((t.max(0.0) * 1000.0 / anim.ms.max(1) as f32) as usize) % anim.frames.len();
    &anim.frames[i]
}

impl Ui<'_> {
    // ---- the cursor ----

    /// Something you can click. Says whether the cursor is on it.
    pub fn hit(&mut self, x: f32, y: f32, w: f32, h: f32, hit: Hit) -> bool {
        let (mut top, mut bottom) = (y, y + h);
        if let Some((v0, v1)) = self.view {
            top = top.max(v0);
            bottom = bottom.min(v1);
            if bottom <= top {
                return false;
            }
        }
        let k = self.k;
        self.hits.push((Area::of(x * k, top * k, w * k, (bottom - top) * k), hit));
        self.hover == Some(hit)
    }

    /// 0 to 1 as the cursor comes onto something, and back as it leaves.
    pub fn warm(&mut self, hit: Hit) -> f32 {
        let on = self.hover == Some(hit) || self.focus == Some(hit);
        self.motion.to(("warm", hit), if on { 1.0 } else { 0.0 })
    }

    /// The same for being held down.
    pub fn pushed(&mut self, hit: Hit) -> f32 {
        let down = self.pressed == Some(hit) && self.hover == Some(hit);
        self.motion.to(("push", hit), if down { 1.0 } else { 0.0 })
    }

    /// A ring around whatever the keyboard is on.
    fn ring(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, hit: Hit) {
        if self.focus == Some(hit) {
            let c = self.pal.accent;
            self.stroke(x - 3.0, y - 3.0, w + 6.0, h + 6.0, r + 3.0, 2.0, c);
        }
    }

    // ---- text ----

    pub fn text(&mut self, x: f32, y: f32, w: f32, h: f32, s: &str, font: Font, colour: u32, align: Align) {
        // DrawTextW can read through the pointer of an empty string, which
        // for an empty Vec is no real address at all
        if s.is_empty() || w <= 0.0 {
            return;
        }
        let k = self.k;
        let clip = match self.view {
            Some((v0, v1)) if y + h <= v0 || y >= v1 => return,
            Some((v0, v1)) if y < v0 || y + h > v1 => Some(((v0 * k).round() as i32, (v1 * k).round() as i32)),
            _ => None,
        };
        let colour = if self.shown < 1.0 { mix(self.pal.bg, colour, self.shown) } else { colour };
        self.texts.push(Text { at: Area::of(x * k, y * k, w * k, h * k), text: s.to_string(), font, colour, align, clip });
    }

    pub fn left(&mut self, x: f32, y: f32, w: f32, h: f32, s: &str, font: Font, colour: u32) {
        self.text(x, y, w, h, s, font, colour, Align::Left);
    }

    pub fn centre(&mut self, x: f32, y: f32, w: f32, h: f32, s: &str, font: Font, colour: u32) {
        self.text(x, y, w, h, s, font, colour, Align::Centre);
    }

    pub fn right(&mut self, x: f32, y: f32, w: f32, h: f32, s: &str, font: Font, colour: u32) {
        self.text(x, y, w, h, s, font, colour, Align::Right);
    }

    pub fn wrap(&mut self, x: f32, y: f32, w: f32, h: f32, s: &str, font: Font, colour: u32) {
        self.text(x, y, w, h, s, font, colour, Align::Wrap);
    }

    /// Text over several lines, and how tall it came out.
    pub fn paragraph(&mut self, x: f32, y: f32, w: f32, s: &str, font: Font, colour: u32) -> f32 {
        let h = self.lines(font, s, w) as f32 * font.line();
        self.wrap(x, y, w, h + 4.0, s, font, colour);
        h
    }

    /// How many lines it takes in a box `w` wide.
    pub fn lines(&self, font: Font, s: &str, w: f32) -> usize {
        // a hair narrower than the box, since every system measures its own way
        let w = w * 0.985;
        let (mut lines, mut line) = (1, String::new());
        for word in s.split_whitespace() {
            let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && self.width(font, &longer) > w {
                lines += 1;
                line = word.to_string();
            } else {
                line = longer;
            }
        }
        lines
    }

    pub fn width(&self, font: Font, s: &str) -> f32 {
        (self.measure)(font, s)
    }

    // ---- shapes ----

    /// Whether any of it would show on a scrolled page.
    pub fn visible(&self, y: f32, h: f32) -> bool {
        self.view.map_or(true, |(v0, v1)| y + h > v0 && y < v1)
    }

    pub fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, colour: u32) {
        if self.visible(y, h) {
            let k = self.k;
            self.c.round_rect(x * k, y * k, w * k, h * k, r * k, colour);
        }
    }

    pub fn fade(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, top: u32, bottom: u32) {
        if self.visible(y, h) {
            let k = self.k;
            self.c.round_rect_fade(x * k, y * k, w * k, h * k, r * k, top, bottom);
        }
    }

    pub fn stroke(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, t: f32, colour: u32) {
        if self.visible(y, h) {
            let k = self.k;
            self.c.round_rect_stroke(x * k, y * k, w * k, h * k, r * k, (t * k).max(1.0), colour);
        }
    }

    pub fn dot(&mut self, cx: f32, cy: f32, r: f32, colour: u32) {
        if self.visible(cy - r, r * 2.0) {
            let k = self.k;
            self.c.circle(cx * k, cy * k, r * k, colour);
        }
    }

    /// A soft shadow under something that's drawn right after it.
    pub fn shadow(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, lift: f32) {
        if self.visible(y, h + lift) {
            let (k, c) = (self.k, self.pal.shadow);
            self.c.shadow(x * k, y * k, w * k, h * k, r * k, lift * k, c);
        }
    }

    pub fn card(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let (surface, border) = (self.pal.surface, self.pal.border);
        self.shadow(x, y, w, h, 16.0, 4.0);
        self.fill(x, y, w, h, 16.0, surface);
        self.stroke(x, y, w, h, 16.0, 1.0, border);
    }

    pub fn divider(&mut self, x: f32, y: f32, w: f32) {
        let c = self.pal.border;
        self.fill(x, y, w, 1.0, 0.0, c);
    }

    // ---- pictures ----

    /// One of the little pictures from `icons.pet`, around a middle point.
    /// Its pixels are `scale` of ours, or the nearest whole number on screen.
    pub fn icon_at(&mut self, name: &str, cx: f32, cy: f32, scale: f32, [line, accent, behind]: [u32; 3], flip: bool) {
        if !self.visible(cy - 12.0, 24.0) {
            return;
        }
        let k = self.k;
        let f = &self.icons.anim(name).frames[0];
        let s = (scale * k).round().max(1.0);
        let left = (cx * k - f.w as f32 * s / 2.0).round();
        let bottom = (cy * k + f.h as f32 * s / 2.0).round();
        let clip = self.clip_all();
        self.c.sprite_clipped(f, &[0, line, accent, behind], left, bottom, s, 1.0, 1.0, flip, 1.0, clip);
    }

    /// The visible part of the page as a clip box in screen pixels.
    fn clip_all(&self) -> [i32; 4] {
        let k = self.k;
        let (t, b) = self.view.map_or((0, self.c.h), |(a, b)| ((a * k).round() as i32, (b * k).round() as i32));
        [0, t, self.c.w, b]
    }

    /// A drawing standing on `bottom`, clipped to the page.
    pub fn sprite(&mut self, f: &Frame, palette: &[u32], cx: f32, bottom: f32, scale: f32, alpha: f32) {
        let clip = self.clip_all();
        self.sprite_in(f, palette, cx, bottom, scale, (1.0, 1.0), alpha, clip);
    }

    pub fn sprite_in(
        &mut self,
        f: &Frame,
        palette: &[u32],
        cx: f32,
        bottom: f32,
        scale: f32,
        (sx, sy): (f32, f32),
        alpha: f32,
        clip: [i32; 4],
    ) {
        let k = self.k;
        let s = (scale * k).round().max(1.0);
        let left = (cx * k - f.w as f32 * s / 2.0).round();
        self.c.sprite_clipped(f, palette, left, (bottom * k).round(), s, sx, sy, false, alpha, clip);
    }

    /// A pet on a little stage in its own colour. It's clipped to the stage,
    /// so a jump never spills out.
    pub fn stage(&mut self, f: &Frame, palette: &[u32], at: (f32, f32, f32, f32), colour: u32, scale: f32, hop: f32) {
        self.stage_as(f, palette, at, colour, (scale, (1.0, 1.0)), hop);
    }

    /// The same, squashed or stretched.
    pub fn stage_as(
        &mut self,
        f: &Frame,
        palette: &[u32],
        (x, y, w, h): (f32, f32, f32, f32),
        colour: u32,
        (scale, sized): (f32, (f32, f32)),
        hop: f32,
    ) {
        if !self.visible(y, h) {
            return;
        }
        let k = self.k;
        self.fade(x, y, w, h, 12.0, mix(colour, self.pal.surface, 0.12), colour);
        let feet = y + h - (h * 0.11).max(7.0);
        let s = (scale * k).round().max(1.0);
        let shade = if self.pal.dark { 0x4a00_0000 } else { 0x2220_1830 };
        self.c.ellipse((x + w / 2.0) * k, feet * k, 6.4 * s * (1.0 - hop / 40.0), 1.0 * s, shade);
        let clip = self.clip_box(x, y, w, h);
        self.sprite_in(f, palette, x + w / 2.0, feet - hop, scale, sized, 1.0, clip);
    }

    pub fn clip_box(&self, x: f32, y: f32, w: f32, h: f32) -> [i32; 4] {
        let (k, all) = (self.k, self.clip_all());
        [(x * k).ceil() as i32, ((y * k).ceil() as i32).max(all[1]), ((x + w) * k) as i32, (((y + h) * k) as i32).min(all[3])]
    }

    // ---- controls ----

    /// An on/off switch, 40 by 22, that slides across.
    pub fn switch(&mut self, x: f32, y: f32, on: bool, hit: Hit) {
        self.hit(x - 8.0, y - 8.0, 56.0, 38.0, hit);
        self.switch_face(x, y, on, hit);
    }

    fn switch_face(&mut self, x: f32, y: f32, on: bool, hit: Hit) {
        let p = self.motion.spring(("switch", hit), if on { 1.0 } else { 0.0 });
        let (warm, push) = (self.warm(hit), self.pushed(hit));
        let pal = self.pal;
        let track = mix(mix(pal.track, pal.accent, p), pal.text, warm * 0.08);
        self.fill(x, y, 40.0, 22.0, 11.0, track);
        // the knob stretches a little while it's held
        let w = 16.0 + push * 4.0;
        let kx = x + 3.0 + (18.0 - push * 4.0) * p.clamp(-0.05, 1.05);
        self.fill(kx, y + 3.5, w, 16.0, 8.0, 0x2000_0000);
        self.fill(kx, y + 3.0, w, 16.0, 8.0, 0xffff_ffff);
        self.ring(x, y, 40.0, 22.0, 11.0, hit);
    }

    /// A row in a card with a title, a line about it and a switch. The whole
    /// row can be clicked.
    pub fn switch_row(&mut self, x: f32, y: f32, w: f32, h: f32, title: &str, about: &str, on: bool, hit: Hit) {
        self.hit(x, y, w, h, hit);
        self.row_text(x + 20.0, y, w - 100.0, h, title, about);
        self.switch_face(x + w - 60.0, y + (h - 22.0) / 2.0, on, hit);
    }

    pub fn row_text(&mut self, x: f32, y: f32, w: f32, h: f32, title: &str, about: &str) {
        let (text, sub) = (self.pal.text, self.pal.subtext);
        if about.is_empty() {
            self.left(x, y, w, h, title, Font::Body, text);
        } else {
            self.left(x, y + h / 2.0 - 20.0, w, 21.0, title, Font::Body, text);
            self.left(x, y + h / 2.0 + 1.0, w, 18.0, about, Font::Small, sub);
        }
    }

    /// Choices side by side, with a pill that slides to the one picked.
    /// Returns how wide it came out; `right` lines it up with its right edge.
    pub fn choices(&mut self, x: f32, y: f32, labels: &[&str], picked: usize, hits: &[Hit], right: bool) -> f32 {
        let widths: Vec<f32> = labels.iter().map(|l| (self.width(Font::Body, l) + 26.0).max(34.0).round()).collect();
        let total: f32 = widths.iter().sum::<f32>() + 8.0;
        self.choices_of(if right { x - total } else { x }, y, &widths, labels, picked, hits);
        total
    }

    /// The same, sharing out a given width evenly.
    pub fn choices_in(&mut self, x: f32, y: f32, w: f32, labels: &[&str], picked: usize, hits: &[Hit]) {
        let widths = vec![(w - 8.0) / labels.len() as f32; labels.len()];
        self.choices_of(x, y, &widths, labels, picked, hits);
    }

    fn choices_of(&mut self, x: f32, y: f32, widths: &[f32], labels: &[&str], picked: usize, hits: &[Hit]) {
        let total: f32 = widths.iter().sum::<f32>() + 8.0;
        let pal = self.pal;
        self.fill(x, y, total, 34.0, 11.0, if pal.dark { mix(pal.surface, 0xff00_0000, 0.28) } else { mix(pal.bg, pal.text, 0.045) });
        let at = |n: usize| x + 4.0 + widths[..n].iter().sum::<f32>();
        let px = self.motion.spring(("pill-x", hits[0]), at(picked) - x);
        let pw = self.motion.spring(("pill-w", hits[0]), widths[picked]);
        let pill = if pal.dark { mix(pal.surface, pal.text, 0.16) } else { pal.surface };
        self.fill(x + px, y + 5.0, pw, 26.0, 8.0, pal.shadow);
        self.fill(x + px, y + 4.0, pw, 26.0, 8.0, pill);
        for (n, label) in labels.iter().enumerate() {
            self.hit(at(n), y, widths[n], 34.0, hits[n]);
            let warm = self.warm(hits[n]);
            let c = if n == picked { pal.text } else { mix(pal.subtext, pal.text, warm) };
            self.centre(at(n), y + 4.0, widths[n], 26.0, label, if n == picked { Font::Strong } else { Font::Body }, c);
            self.ring(at(n), y + 4.0, widths[n], 26.0, 8.0, hits[n]);
        }
    }

    /// A button as wide as `w`, or as wide as it needs to be if that's 0.
    /// An icon goes in front of the label. Returns its width.
    pub fn button(&mut self, x: f32, y: f32, w: f32, icon: &str, label: &str, hit: Hit, main: bool) -> f32 {
        let lw = self.width(Font::Strong, label);
        let iw = match (icon.is_empty(), label.is_empty()) {
            (true, _) => 0.0,
            (false, true) => 18.0,
            (false, false) => 26.0,
        };
        let w = if w > 0.0 { w } else { (lw + iw + 30.0).round() };
        let h = 34.0;
        self.hit(x, y, w, h, hit);
        let (warm, push) = (self.warm(hit), self.pushed(hit));
        let pal = self.pal;
        let (fill, text) = if main { (pal.ink, pal.ink_text) } else { (pal.surface, pal.text) };
        let fill = mix(fill, if main { pal.accent } else { pal.text }, if main { warm * 0.35 } else { warm * 0.05 });
        let y = y + push;
        if !main || warm > 0.0 {
            self.shadow(x, y, w, h, 11.0, 2.0 + warm * 2.0 - push * 2.0);
        }
        self.fill(x, y, w, h, 11.0, fill);
        if !main {
            self.stroke(x, y, w, h, 11.0, 1.0, mix(pal.border, pal.text, warm * 0.12));
        }
        let start = x + (w - lw - iw) / 2.0;
        if !icon.is_empty() {
            let accent = if main { mix(pal.accent, pal.ink_text, 0.25) } else { pal.accent };
            let cx = if label.is_empty() { x + w / 2.0 } else { start + 9.0 };
            self.icon_at(icon, cx, y + h / 2.0, if self.k < 1.2 { 1.5 } else { 1.4 }, [text, accent, fill], false);
        }
        self.left(start + iw, y, lw + 6.0, h, label, Font::Strong, text);
        self.ring(x, y, w, h, 11.0, hit);
        w
    }

    /// A small round button with only a picture on it.
    pub fn round_button(&mut self, cx: f32, cy: f32, r: f32, icon: &str, flip: bool, hit: Hit) {
        self.hit(cx - r, cy - r, r * 2.0, r * 2.0, hit);
        let (warm, push) = (self.warm(hit), self.pushed(hit));
        let pal = self.pal;
        let fill = mix(pal.surface, pal.text, 0.03 + warm * 0.07);
        let cy = cy + push;
        self.fill(cx - r, cy - r, r * 2.0, r * 2.0, r, pal.border);
        self.fill(cx - r + 1.0, cy - r + 1.0, r * 2.0 - 2.0, r * 2.0 - 2.0, r - 1.0, fill);
        self.icon_at(icon, cx, cy, 1.5, [mix(pal.subtext, pal.text, warm), pal.accent, fill], flip);
        self.ring(cx - r, cy - r, r * 2.0, r * 2.0, r, hit);
    }

    /// Coloured text you can click. `x` is its left edge; returns its width.
    pub fn link(&mut self, x: f32, y: f32, label: &str, hit: Hit) -> f32 {
        let w = self.width(Font::Strong, label) + 2.0;
        self.hit(x - 4.0, y - 2.0, w + 8.0, 24.0, hit);
        let warm = self.warm(hit);
        let pal = self.pal;
        let c = if pal.dark { pal.accent } else { mix(pal.accent, pal.text, 0.22) };
        self.left(x, y, w + 8.0, 20.0, label, Font::Strong, mix(c, pal.text, warm * 0.4));
        self.fill(x, y + 19.0, w * warm, 1.5, 0.0, c);
        self.ring(x - 4.0, y - 2.0, w + 8.0, 24.0, 6.0, hit);
        w
    }

    /// A round colour to pick, ringed when it's the one.
    pub fn swatch(&mut self, cx: f32, cy: f32, r: f32, colour: u32, picked: bool, hit: Hit) {
        self.hit(cx - r - 3.0, cy - r - 3.0, 2.0 * r + 6.0, 2.0 * r + 6.0, hit);
        let on = self.motion.spring(("swatch", hit), if picked { 1.0 } else { 0.0 });
        let warm = self.warm(hit);
        let pal = self.pal;
        if on > 0.02 {
            self.dot(cx, cy, r + 4.0 * on, pal.text);
            self.dot(cx, cy, r + 2.0 * on, pal.surface);
        }
        let r = r + warm * 1.2 - on * 0.5;
        // a hairline keeps the very pale ones from vanishing
        self.dot(cx, cy, r, mix(colour, if pal.dark { 0xffff_ffff } else { 0xff00_0000 }, 0.16));
        self.dot(cx, cy, r - 1.0, colour);
    }

    /// Nothing picked, or left as it was drawn: a circle with a line through.
    pub fn no_swatch(&mut self, cx: f32, cy: f32, r: f32, own: Option<u32>, picked: bool, hit: Hit) {
        self.swatch(cx, cy, r, own.unwrap_or(self.pal.surface), picked, hit);
        // its own colour gets a little light in it, like an eye
        let k = self.k;
        self.c.circle((cx - r * 0.3) * k, (cy - r * 0.3) * k, r * 0.26 * k, 0xd0ff_ffff);
    }

    /// A tile to pick something from. Draws the frame and says how warm it
    /// is; what goes inside is up to the caller.
    pub fn tile(&mut self, x: f32, y: f32, w: f32, h: f32, picked: bool, hit: Hit) -> f32 {
        self.hit(x, y, w, h, hit);
        let on = self.motion.spring(("tile", hit), if picked { 1.0 } else { 0.0 });
        let warm = self.warm(hit);
        let pal = self.pal;
        let y = y - warm;
        self.shadow(x, y, w, h, 12.0, 1.5 + warm * 3.0);
        self.fill(x, y, w, h, 12.0, mix(pal.surface, pal.raised, warm));
        self.stroke(x, y, w, h, 12.0, 1.0, mix(pal.border, pal.text, warm * 0.15));
        if on > 0.02 {
            let t = 2.0 * on.min(1.0);
            self.stroke(x, y, w, h, 12.0, t, pal.accent);
        }
        self.ring(x, y, w, h, 12.0, hit);
        warm
    }

    /// A little label in a pill. Returns its width.
    pub fn tag(&mut self, x: f32, y: f32, label: &str, fill: u32, text: u32) -> f32 {
        let w = (self.width(Font::Small, label) + 14.0).round();
        self.fill(x, y, w, 18.0, 9.0, fill);
        self.centre(x, y, w, 18.0, label, Font::Small, text);
        w
    }

    /// A heading over a card.
    pub fn heading(&mut self, x: f32, y: f32, title: &str) -> f32 {
        let c = self.pal.text;
        self.left(x, y, 400.0, 22.0, title, Font::Name, c);
        y + 32.0
    }
}

/// The colour of a pet's stage and its tiles: whatever colour there's most of
/// on it. White, grey and black pets go by a scarf, an ear or a beak instead,
/// or they'd stand on a white stage.
pub fn body_colour(sheet: &Sheet) -> u32 {
    let f = &sheet.anim("idle").frames[0];
    let mut counts = vec![0u32; sheet.palette.len()];
    for &i in f.px.iter().filter(|&&i| i != 0) {
        counts[i as usize] += 1;
    }
    let vivid = |c: u32| -> f32 {
        let (_, s, l): (f32, f32, f32) = crate::looks::to_hsl(c);
        s * (1.0 - (2.0 * l - 1.0).abs()).max(0.0)
    };
    let worth = |i: usize| counts[i] as f32 * (vivid(sheet.palette[i]) - 0.12).max(0.0);
    let best = (1..counts.len()).max_by(|&a, &b| worth(a).total_cmp(&worth(b)));
    // a green pet in a red jumper is still a green pet
    if let Some(&coat) = sheet.body.first() {
        if vivid(sheet.palette[coat as usize]) > 0.2 {
            return sheet.palette[coat as usize];
        }
    }
    // under a handful of pixels it isn't really its colour
    match best {
        Some(i) if worth(i) > 2.0 => sheet.palette[i],
        _ => 0xff9d_97c4,
    }
}
