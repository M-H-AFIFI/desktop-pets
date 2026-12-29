//! A small software rasteriser. Pets are drawn into a 32-bit premultiplied
//! buffer that Windows composites with per-pixel alpha, and the Settings
//! window uses the same code for its rounded cards and toggles. Shapes are
//! anti-aliased with a signed distance, which is plenty for UI this size.

use crate::sprite::Frame;

/// Premultiplied 0xAARRGGBB, which is exactly the byte order of a 32-bit DIB.
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

#[inline]
fn premul(argb: u32, alpha: f32) -> (f32, f32, f32, f32) {
    let a = ((argb >> 24) & 0xff) as f32 / 255.0 * alpha;
    let r = ((argb >> 16) & 0xff) as f32 * a;
    let g = ((argb >> 8) & 0xff) as f32 * a;
    let b = (argb & 0xff) as f32 * a;
    (a, r, g, b)
}

/// How far a point is outside a box, or how deep inside if it's negative,
/// from how far it is past each side.
fn from_edge(qx: f32, qy: f32) -> f32 {
    if qx > 0.0 && qy > 0.0 {
        (qx * qx + qy * qy).sqrt()
    } else {
        qx.max(qy)
    }
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Canvas {
        Canvas { w, h, px: vec![0; (w.max(0) * h.max(0)) as usize] }
    }

    pub fn resize(&mut self, w: i32, h: i32) {
        if (w, h) != (self.w, self.h) {
            *self = Canvas::new(w, h);
        }
    }

    pub fn clear(&mut self, argb: u32) {
        let (a, r, g, b) = premul(argb, 1.0);
        let v = ((a * 255.0) as u32) << 24 | (r as u32) << 16 | (g as u32) << 8 | b as u32;
        self.px.fill(v);
    }

    /// Alpha of the pixel at (x, y), used for hit testing.
    pub fn alpha_at(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return 0;
        }
        (self.px[(y * self.w + x) as usize] >> 24) as u8
    }

    /// Source-over blend of a straight-alpha colour with extra coverage.
    #[inline]
    pub fn blend(&mut self, x: i32, y: i32, argb: u32, cover: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || cover <= 0.0 {
            return;
        }
        if cover >= 1.0 && argb >> 24 == 255 {
            self.px[(y * self.w + x) as usize] = argb;
            return;
        }
        let (sa, sr, sg, sb) = premul(argb, cover.min(1.0));
        if sa <= 0.0 {
            return;
        }
        let d = &mut self.px[(y * self.w + x) as usize];
        let inv = 1.0 - sa;
        let da = ((*d >> 24) & 0xff) as f32;
        let dr = ((*d >> 16) & 0xff) as f32;
        let dg = ((*d >> 8) & 0xff) as f32;
        let db = (*d & 0xff) as f32;
        let a = (sa * 255.0 + da * inv).round().min(255.0) as u32;
        let r = (sr + dr * inv).round().min(255.0) as u32;
        let g = (sg + dg * inv).round().min(255.0) as u32;
        let b = (sb + db * inv).round().min(255.0) as u32;
        *d = a << 24 | r << 16 | g << 8 | b;
    }

    /// One row of pixels from `x0` up to `x1`, all covered by the same amount.
    fn span(&mut self, y: i32, x0: i32, x1: i32, argb: u32, cover: f32) {
        let (x0, x1) = (x0.max(0), x1.min(self.w));
        if y < 0 || y >= self.h || x1 <= x0 || cover <= 0.0 {
            return;
        }
        let row = (y * self.w) as usize;
        let px = &mut self.px[row + x0 as usize..row + x1 as usize];
        let a = ((argb >> 24) as f32 * cover.min(1.0)).round() as u32;
        if a == 255 {
            px.fill(argb);
            return;
        }
        let part = |s: u32| ((argb >> s) & 0xff) * a / 255;
        let over = a << 24 | part(16) << 16 | part(8) << 8 | part(0);
        let rest = 255 - a;
        for d in px {
            // two channels at a time
            let rb = (*d & 0x00ff_00ff) * rest + 0x0080_0080;
            let ag = ((*d >> 8) & 0x00ff_00ff) * rest + 0x0080_0080;
            let rb = ((rb + ((rb >> 8) & 0x00ff_00ff)) >> 8) & 0x00ff_00ff;
            let ag = (ag + ((ag >> 8) & 0x00ff_00ff)) & 0xff00_ff00;
            *d = over.wrapping_add(rb | ag);
        }
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, argb: u32) {
        for yy in y.max(0)..(y + h).min(self.h) {
            self.span(yy, x, x + w, argb, 1.0);
        }
    }

    /// Rounded rectangle with soft edges. Coordinates are floats so things
    /// can sit on half pixels during animations.
    pub fn round_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, argb: u32) {
        self.round_rect_fade(x, y, w, h, r, argb, argb);
    }

    /// The same, running from one colour at the top to another at the bottom.
    pub fn round_rect_fade(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, top: u32, bottom: u32) {
        self.round_rect_around(x, y, w, h, r, top, bottom, [0; 4]);
    }

    /// The same, leaving out the middle: `hole` is left, top, right, bottom.
    /// A shadow has no use for the part under its card.
    fn round_rect_around(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, top: u32, bottom: u32, hole: [i32; 4]) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
        let (cx, cy) = (x + w / 2.0, y + h / 2.0);
        let (hx, hy) = (w / 2.0 - r, h / 2.0 - r);
        let (x0, x1) = ((x - 1.0).floor() as i32, (x + w + 1.0).ceil() as i32);
        for py in ((y - 1.0).floor() as i32).max(0)..((y + h + 1.0).ceil() as i32).min(self.h) {
            let qy = (py as f32 + 0.5 - cy).abs() - hy;
            let argb = if top == bottom { top } else { mix(top, bottom, (py as f32 + 0.5 - y) / h) };
            // between these a whole row can be filled in one go. Beside the
            // corners that starts where the curve ends, elsewhere at the edge
            let side = if qy > 0.0 { r.max(1.0) } else { 1.0 };
            let (in0, in1) = ((x + side).ceil() as i32, (x + w - side).floor() as i32);
            let edge = |c: &mut Canvas, from: i32, to: i32| {
                for px in from.max(0)..to.min(c.w) {
                    let d = from_edge((px as f32 + 0.5 - cx).abs() - hx, qy) - r;
                    c.blend(px, py, argb, (0.5 - d).clamp(0.0, 1.0));
                }
            };
            if in1 <= in0 {
                edge(self, x0, x1);
                continue;
            }
            edge(self, x0, in0);
            let cover = (0.5 - (qy - r)).clamp(0.0, 1.0);
            if py >= hole[1] && py < hole[3] {
                self.span(py, in0, hole[0].clamp(in0, in1), argb, cover);
                self.span(py, hole[2].clamp(in0, in1), in1, argb, cover);
            } else {
                self.span(py, in0, in1, argb, cover);
            }
            edge(self, in1, x1);
        }
    }

    /// A soft shadow for a card that's drawn on top of it afterwards: a few
    /// faint layers, each a little wider and lower than the last.
    pub fn shadow(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, lift: f32, argb: u32) {
        let hole = [(x + r).ceil() as i32, (y + 1.0).ceil() as i32, (x + w - r).floor() as i32, (y + h - 1.0).floor() as i32];
        for i in 1..=3 {
            let s = i as f32 * lift / 3.0;
            self.round_rect_around(x - s / 2.0, y + s, w + s, h, r + s / 2.0, argb, argb, hole);
        }
    }

    /// Outline of a rounded rectangle, `t` pixels thick.
    pub fn round_rect_stroke(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, t: f32, argb: u32) {
        let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
        let (cx, cy) = (x + w / 2.0, y + h / 2.0);
        let (hx, hy) = (w / 2.0 - r, h / 2.0 - r);
        let (x0, x1) = ((x - 1.0).floor() as i32, (x + w + 1.0).ceil() as i32);
        let inside = |d: f32| (0.5 - d).clamp(0.0, 1.0) * (0.5 + d + t).clamp(0.0, 1.0);
        for py in ((y - 1.0).floor() as i32).max(0)..((y + h + 1.0).ceil() as i32).min(self.h) {
            let qy = (py as f32 + 0.5 - cy).abs() - hy;
            // the middle of the row only holds the top or bottom edge
            let side = (if qy > 0.0 { r.max(t) } else { t } + 2.0).ceil() as i32;
            let (in0, in1) = ((x0 + side).min(x1), (x1 - side).max(x0 + side).min(x1));
            for px in (x0.max(0)..in0.min(self.w)).chain(in1.max(0)..x1.min(self.w)) {
                let d = from_edge((px as f32 + 0.5 - cx).abs() - hx, qy) - r;
                self.blend(px, py, argb, inside(d));
            }
            self.span(py, in0, in1, argb, inside(qy - r));
        }
    }

    /// Copies a small picture in at `scale` screen pixels to one of its own,
    /// filling a rounded box `w` by `h`. The bottom left corners line up.
    pub fn picture(&mut self, from: &Canvas, x: f32, y: f32, w: f32, h: f32, r: f32, scale: i32, clip: (i32, i32)) {
        let scale = scale.max(1);
        let (x0, y0) = (x.round() as i32, y.round() as i32);
        let (x1, y1) = ((x + w).round() as i32, (y + h).round() as i32);
        let (cx, cy) = ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0);
        let r = r.min((x1 - x0) as f32 / 2.0).min((y1 - y0) as f32 / 2.0);
        let (hx, hy) = ((x1 - x0) as f32 / 2.0 - r, (y1 - y0) as f32 / 2.0 - r);
        let corner = r.ceil() as i32 + 1;
        for py in y0.max(clip.0).max(0)..y1.min(clip.1).min(self.h) {
            let v = from.h - 1 - (y1 - 1 - py) / scale;
            if v < 0 {
                continue;
            }
            let row = &from.px[(v * from.w) as usize..((v + 1) * from.w) as usize];
            let near = py - y0 < corner || y1 - py <= corner;
            for px in x0.max(0)..x1.min(self.w) {
                let Some(&c) = row.get(((px - x0) / scale) as usize) else { break };
                if near && (px - x0 < corner || x1 - px <= corner) {
                    let qx = ((px as f32 + 0.5 - cx).abs() - hx).max(0.0);
                    let qy = ((py as f32 + 0.5 - cy).abs() - hy).max(0.0);
                    let d = (qx * qx + qy * qy).sqrt() - r;
                    self.blend(px, py, c | 0xff00_0000, (0.5 - d).clamp(0.0, 1.0));
                } else {
                    self.px[(py * self.w + px) as usize] = c | 0xff00_0000;
                }
            }
        }
    }

    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, argb: u32) {
        self.ellipse(cx, cy, r, r, argb);
    }

    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, argb: u32) {
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        for py in ((cy - ry - 1.0) as i32).max(0)..((cy + ry + 2.0) as i32).min(self.h) {
            for px in ((cx - rx - 1.0) as i32).max(0)..((cx + rx + 2.0) as i32).min(self.w) {
                let dx = (px as f32 + 0.5 - cx) / rx;
                let dy = (py as f32 + 0.5 - cy) / ry;
                // distance in pixels, roughly
                let d = ((dx * dx + dy * dy).sqrt() - 1.0) * rx.min(ry);
                self.blend(px, py, argb, (0.5 - d).clamp(0.0, 1.0));
            }
        }
    }

    /// Draws a pixel-art frame. `left`/`bottom` place the unsquashed sprite;
    /// squash and stretch happen around the bottom middle so feet stay put.
    #[allow(clippy::too_many_arguments)]
    pub fn sprite(&mut self, f: &Frame, palette: &[u32], left: f32, bottom: f32, scale: f32, sx: f32, sy: f32, flip: bool, alpha: f32) {
        let all = [0, 0, self.w, self.h];
        self.sprite_clipped(f, palette, left, bottom, scale, sx, sy, flip, alpha, all);
    }

    /// `sprite`, but nothing lands outside `clip` (left, top, right, bottom).
    /// The Pets page uses it to keep each pet inside its own card.
    #[allow(clippy::too_many_arguments)]
    pub fn sprite_clipped(
        &mut self,
        f: &Frame,
        palette: &[u32],
        left: f32,
        bottom: f32,
        scale: f32,
        sx: f32,
        sy: f32,
        flip: bool,
        alpha: f32,
        clip: [i32; 4],
    ) {
        let [cl, ct, cr, cb] = [clip[0].max(0), clip[1].max(0), clip[2].min(self.w), clip[3].min(self.h)];
        let cell_w = scale * sx;
        let cell_h = scale * sy;
        if cell_w <= 0.0 || cell_h <= 0.0 {
            return;
        }
        let mid = left + f.w as f32 * scale / 2.0;
        let dw = f.w as f32 * cell_w;
        let dh = f.h as f32 * cell_h;
        let x0 = mid - dw / 2.0;
        let y0 = bottom - dh;
        // the first screen pixel of a column, going by pixel middles
        let from = |u: usize| ((x0 + u as f32 * cell_w - 0.5).ceil() as i32).clamp(cl, cr.max(cl));
        for py in (y0.floor() as i32).max(ct)..(bottom.ceil() as i32).min(cb) {
            let v = ((py as f32 + 0.5 - y0) / cell_h).floor();
            if v < 0.0 || v >= f.h as f32 {
                continue;
            }
            let row = &f.px[v as usize * f.w..(v as usize + 1) * f.w];
            let at = |u: usize| if flip { row[f.w - 1 - u] } else { row[u] };
            // neighbours of the same colour go in together
            let mut u = 0;
            while u < f.w {
                let idx = at(u);
                let start = u;
                while u < f.w && at(u) == idx {
                    u += 1;
                }
                if idx != 0 {
                    self.span(py, from(start), from(u), palette[idx as usize], alpha);
                }
            }
        }
    }

    /// Same as `sprite`, turned `tilt` radians clockwise around a point
    /// `pivot` of the way up the sprite (0 the feet, 1 the top). Still
    /// nearest neighbour, so the pixels stay sharp; they just step a little
    /// on the slope.
    #[allow(clippy::too_many_arguments)]
    pub fn sprite_turned(
        &mut self,
        f: &Frame,
        palette: &[u32],
        left: f32,
        bottom: f32,
        scale: f32,
        (sx, sy): (f32, f32),
        flip: bool,
        alpha: f32,
        (tilt, pivot): (f32, f32),
    ) {
        if tilt.abs() < 0.004 {
            self.sprite(f, palette, left, bottom, scale, sx, sy, flip, alpha);
            return;
        }
        let cell_w = scale * sx;
        let cell_h = scale * sy;
        if cell_w <= 0.0 || cell_h <= 0.0 {
            return;
        }
        let mid = left + f.w as f32 * scale / 2.0;
        let dw = f.w as f32 * cell_w;
        let dh = f.h as f32 * cell_h;
        let x0 = mid - dw / 2.0;
        let y0 = bottom - dh;
        let (cx, cy) = (mid, bottom - dh * pivot);
        let (sin, cos) = tilt.sin_cos();

        // the box the turned sprite covers
        let (mut lo_x, mut lo_y, mut hi_x, mut hi_y) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for (x, y) in [(x0, y0), (x0 + dw, y0), (x0, bottom), (x0 + dw, bottom)] {
            let (dx, dy) = (x - cx, y - cy);
            let (rx, ry) = (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos);
            lo_x = lo_x.min(rx);
            lo_y = lo_y.min(ry);
            hi_x = hi_x.max(rx);
            hi_y = hi_y.max(ry);
        }
        for py in (lo_y.floor() as i32).max(0)..(hi_y.ceil() as i32).min(self.h) {
            let dy = py as f32 + 0.5 - cy;
            for px in (lo_x.floor() as i32).max(0)..(hi_x.ceil() as i32).min(self.w) {
                let dx = px as f32 + 0.5 - cx;
                // turn the screen pixel back to find which sprite pixel lands here
                let ux = cx + dx * cos + dy * sin;
                let uy = cy - dx * sin + dy * cos;
                let u = ((ux - x0) / cell_w).floor();
                let v = ((uy - y0) / cell_h).floor();
                if u < 0.0 || v < 0.0 || u >= f.w as f32 || v >= f.h as f32 {
                    continue;
                }
                let u = if flip { f.w - 1 - u as usize } else { u as usize };
                let idx = f.px[v as usize * f.w + u] as usize;
                if idx != 0 {
                    self.blend(px, py, palette[idx], alpha);
                }
            }
        }
    }
}

/// Mixes two straight-alpha colours; `t` = 0 gives `a`, 1 gives `b`.
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |s: u32| {
        let x = ((a >> s) & 0xff) as f32;
        let y = ((b >> s) & 0xff) as f32;
        ((x + (y - x) * t).round() as u32) << s
    };
    ch(24) | ch(16) | ch(8) | ch(0)
}

#[cfg(test)]
impl Canvas {
    /// Saves the picture as a PAM file, for looking at drawings by eye.
    /// `convert drawing.pam drawing.png` turns it into something friendlier.
    pub fn save(&self, path: &std::path::Path) {
        let mut out = format!("P7\nWIDTH {}\nHEIGHT {}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n", self.w, self.h).into_bytes();
        for &p in &self.px {
            let a = p >> 24;
            let ch = |s: u32| ((((p >> s) & 0xff) * 255).checked_div(a).unwrap_or(0)).min(255) as u8;
            out.extend([ch(16), ch(8), ch(0), a as u8]);
        }
        std::fs::write(path, out).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_over_transparent_keeps_colour() {
        let mut c = Canvas::new(2, 1);
        c.blend(0, 0, 0xff336699, 1.0);
        assert_eq!(c.px[0], 0xff336699);
        c.blend(1, 0, 0xffffffff, 0.5);
        assert_eq!(c.px[1] >> 24, 128);
        // premultiplied, so the colour is halved too
        assert_eq!((c.px[1] >> 16) & 0xff, 128);
    }

    #[test]
    fn fills_are_solid_in_the_middle_and_soft_at_the_edge() {
        for r in [0.0, 3.0, 9.0] {
            let mut c = Canvas::new(40, 30);
            c.clear(0xffff_ffff);
            c.round_rect(4.0, 5.0, 30.0, 20.0, r, 0xff00_0000);
            assert_eq!(c.px[15 * 40 + 20], 0xff00_0000, "r {r}");
            assert_eq!(c.px[15 * 40 + 4], 0xff00_0000, "r {r}");
            assert_eq!(c.px[15 * 40 + 33], 0xff00_0000, "r {r}");
            assert_eq!(c.px[5 * 40 + 20], 0xff00_0000, "r {r}");
            assert_eq!(c.px[15 * 40 + 34], 0xffff_ffff, "r {r}");
            assert_eq!(c.px[4 * 40 + 20], 0xffff_ffff, "r {r}");
            // only round corners are cut off
            assert_eq!(c.px[5 * 40 + 4] == 0xff00_0000, r == 0.0, "r {r}");
        }
    }

    #[test]
    fn a_shadow_only_skips_what_its_card_covers() {
        let (mut all, mut quick) = (Canvas::new(60, 50), Canvas::new(60, 50));
        all.clear(0xffff_ffff);
        quick.clear(0xffff_ffff);
        for i in 1..=3 {
            let s = i as f32 * 2.0;
            all.round_rect(10.0 - s / 2.0, 8.0 + s, 36.0 + s, 24.0, 7.0 + s / 2.0, 0x2000_0000);
        }
        quick.shadow(10.0, 8.0, 36.0, 24.0, 7.0, 6.0, 0x2000_0000);
        for c in [&mut all, &mut quick] {
            c.round_rect(10.0, 8.0, 36.0, 24.0, 7.0, 0xffff_ffff);
        }
        assert_eq!(all.px, quick.px);
    }

    #[test]
    fn out_of_bounds_is_ignored() {
        let mut c = Canvas::new(4, 4);
        c.blend(-1, 0, 0xffffffff, 1.0);
        c.blend(4, 4, 0xffffffff, 1.0);
        c.round_rect(-10.0, -10.0, 100.0, 100.0, 5.0, 0xff000000);
        assert!(c.px.iter().all(|&p| p == 0xff000000));
    }

    #[test]
    fn sprite_scales_and_flips() {
        let f = Frame { w: 2, h: 1, px: vec![1, 0], off: 0 };
        let pal = [0, 0xffff0000];
        let mut c = Canvas::new(4, 2);
        c.sprite(&f, &pal, 0.0, 2.0, 2.0, 1.0, 1.0, false, 1.0);
        assert_eq!(c.alpha_at(0, 0), 255);
        assert_eq!(c.alpha_at(1, 1), 255);
        assert_eq!(c.alpha_at(2, 0), 0);
        let mut c = Canvas::new(4, 2);
        c.sprite(&f, &pal, 0.0, 2.0, 2.0, 1.0, 1.0, true, 1.0);
        assert_eq!(c.alpha_at(0, 0), 0);
        assert_eq!(c.alpha_at(3, 1), 255);
    }

    #[test]
    fn a_quarter_turn_lies_the_sprite_down() {
        // a 1x3 stick, turned a quarter around its middle, lies flat
        let f = Frame { w: 1, h: 3, px: vec![1, 1, 1], off: 0 };
        let pal = [0, 0xff00ff00];
        let mut c = Canvas::new(5, 5);
        c.sprite_turned(&f, &pal, 2.0, 4.0, 1.0, (1.0, 1.0), false, 1.0, (std::f32::consts::FRAC_PI_2, 0.5));
        assert_eq!(c.alpha_at(1, 2), 255);
        assert_eq!(c.alpha_at(3, 2), 255);
        assert_eq!(c.alpha_at(2, 1), 0);
        // no turn draws exactly what sprite does
        let mut a = Canvas::new(6, 4);
        let mut b = Canvas::new(6, 4);
        a.sprite(&f, &pal, 1.0, 4.0, 1.0, 1.0, 1.0, false, 1.0);
        b.sprite_turned(&f, &pal, 1.0, 4.0, 1.0, (1.0, 1.0), false, 1.0, (0.0, 0.0));
        assert_eq!(a.px, b.px);
    }

    #[test]
    fn circle_is_round() {
        let mut c = Canvas::new(21, 21);
        c.circle(10.5, 10.5, 8.0, 0xffffffff);
        assert_eq!(c.alpha_at(10, 10), 255);
        assert_eq!(c.alpha_at(0, 0), 0);
        assert_eq!(c.alpha_at(10, 1), 0);
        assert!(c.alpha_at(10, 3) > 200);
    }

    #[test]
    fn mixing() {
        assert_eq!(mix(0xff000000, 0xffffffff, 0.0), 0xff000000);
        assert_eq!(mix(0xff000000, 0xffffffff, 1.0), 0xffffffff);
        assert_eq!(mix(0xff000000, 0xff0000ff, 0.5), 0xff000080);
    }
}
