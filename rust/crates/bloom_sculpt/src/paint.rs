//! Colour, and the sheet it is laid on.
//!
//! Everything on somebody is painted on one sheet, each piece of it on a patch of its own, and measured there as the tailor measures it: in centimetres across and down. What paints a patch
//! is asked for the colour of a place, as often as there are dots on it; so nothing that is painted knows how fine the sheet is.

use crate::math::*;
use glam::{Vec2, Vec3};

/// A colour as one names it, each 0..1.
pub type Hue = Vec3;
pub const fn rgb(r: u8, g: u8, b: u8) -> Hue {
    Vec3::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}
pub const fn hex(v: u32) -> Hue {
    rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}
pub const WHITE: Hue = Vec3::ONE;

pub fn lum(c: Hue) -> f32 {
    c.x * 0.30 + c.y * 0.59 + c.z * 0.11
}
// (all of these are asked for every dot of everybody: so they are read off a line drawn once through the real thing)
const STEPS: usize = 2048;
fn lin(c: f32) -> f32 {
    static T: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
    off(T.get_or_init(|| (0..=STEPS + 1).map(|i| { let c = i as f32 / STEPS as f32; if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }).collect()), c)
}
/// (By the square root of it, in which it is nearly a straight line.)
fn srgb(c: f32) -> f32 {
    static T: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
    off(T.get_or_init(|| (0..=STEPS + 1).map(|i| { let q = i as f32 / STEPS as f32; let c = q * q; if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 } }).collect()), c.max(0.0).sqrt())
}
fn off(t: &[f32], x: f32) -> f32 {
    let q = x.clamp(0.0, 1.0) * STEPS as f32;
    let i = q as usize;
    t[i] + (t[i + 1] - t[i]) * (q - i as f32)
}
fn cbrt(x: f32) -> f32 {
    if x <= 1e-9 { return 0.0; }
    let mut y = f32::from_bits(x.to_bits() / 3 + 709_921_077);
    y -= (y - x / (y * y)) * (1.0 / 3.0);
    y - (y - x / (y * y)) * (1.0 / 3.0)
}
/// How light it is, how green against red, how blue against yellow: as an eye has it.
pub fn lab(c: Hue) -> Vec3 {
    let (r, g, b) = (lin(c.x), lin(c.y), lin(c.z));
    let l = cbrt(0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b);
    let m = cbrt(0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b);
    let s = cbrt(0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b);
    Vec3::new(0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s, 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s, 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s)
}
pub fn unlab(c: Vec3) -> Hue {
    let l = (c.x + 0.396_337_78 * c.y + 0.215_803_76 * c.z).powi(3);
    let m = (c.x - 0.105_561_346 * c.y - 0.063_854_17 * c.z).powi(3);
    let s = (c.x - 0.089_484_18 * c.y - 1.291_485_5 * c.z).powi(3);
    Vec3::new(srgb(4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s), srgb(-1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s), srgb(-0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s))
}
/// Two colours, as much of each as an eye would say.
pub fn blend(a: Hue, b: Hue, t: f32) -> Hue {
    unlab(lab(a).lerp(lab(b), t.clamp(0.0, 1.0)))
}
/// Lighter (above nought) or darker, as a painter has it: shade goes cooler and keeps its colour, light goes warmer and loses some.
pub fn tone(c: Hue, k: f32) -> Hue {
    if k.abs() < 0.004 { c } else { unlab(toned(lab(c), k)) }
}
/// The same of a colour that is told as an eye has it, for whoever does more than one thing to it.
pub fn toned(q: Vec3, k: f32) -> Vec3 {
    if k.abs() < 0.004 { return q; }
    if k < 0.0 {
        let (a, much) = (-k, (q.y * q.y + q.z * q.z).sqrt());
        Vec3::new(q.x * (1.0 - 0.62 * a), q.y * (1.0 + 0.10 * a), q.z * (1.0 - 0.10 * a) - 0.018 * a * (1.0 - (much * 5.0).min(0.6)))
    } else {
        Vec3::new(q.x + (1.0 - q.x) * 0.62 * k, q.y * (1.0 - 0.30 * k), q.z * (1.0 - 0.26 * k) + 0.012 * k)
    }
}
thread_local! { static LAST: std::cell::Cell<(Hue, Vec3)> = const { std::cell::Cell::new((Vec3::ZERO, Vec3::ZERO)) }; }
/// [`lab`] of a colour that is asked for again and again: a cloth's own.
pub fn lab_of(c: Hue) -> Vec3 {
    let (was, q) = LAST.get();
    if was == c { return q; }
    let q = lab(c);
    LAST.set((c, q));
    q
}
/// The colour a line has that is drawn on something: its own, and nearly black.
pub fn inked(c: Hue) -> Hue {
    let q = lab(c);
    unlab(Vec3::new((q.x * 0.40).min(0.34), q.y * 0.9, q.z * 0.8 - 0.01))
}

/// Something to be laid over something else: a colour, and how much of it.
#[derive(Clone, Copy, Debug)]
pub struct Wash(pub Hue, pub f32);
impl Wash {
    pub fn on(self, c: Hue) -> Hue {
        c.lerp(self.0, self.1.clamp(0.0, 1.0))
    }
}

/// A piece of the sheet, and how large it is as the tailor has it.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// centimetres across and down
    pub wide: f32,
    pub high: f32,
    side: f32,
}
impl Patch {
    /// Where on the sheet a place on it is, for a corner of whatever is covered with it.
    pub fn uv(&self, across: f32, down: f32) -> Vec2 {
        Vec2::new((self.x as f32 + across / self.wide * self.w as f32) / self.side, (self.y as f32 + down / self.high * self.h as f32) / self.side)
    }
    /// The same in shares of it, 0..1.
    pub fn share(&self, u: f32, v: f32) -> Vec2 {
        self.uv(u * self.wide, v * self.high)
    }
    /// How large a dot is, centimetres.
    pub fn dot(&self) -> f32 {
        self.wide / self.w as f32
    }
    /// A part of it.
    pub fn part(&self, u0: f32, v0: f32, u1: f32, v1: f32) -> Patch {
        let (x0, y0) = ((u0 * self.w as f32).round() as i32, (v0 * self.h as f32).round() as i32);
        let (x1, y1) = ((u1 * self.w as f32).round() as i32, (v1 * self.h as f32).round() as i32);
        Patch { x: self.x + x0, y: self.y + y0, w: x1 - x0, h: y1 - y0, wide: self.wide * (x1 - x0) as f32 / self.w as f32, high: self.high * (y1 - y0) as f32 / self.h as f32, side: self.side }
    }
}

/// The sheet: so many dots across, and as many down as it takes.
#[derive(Clone)]
pub struct Sheet {
    pub side: i32,
    pub high: i32,
    /// dots to a centimetre
    pub fine: f32,
    pub px: Vec<[u8; 4]>,
    shelf: Vec<(i32, i32, i32)>,
    low: i32,
    small: Vec<([u8; 4], Vec2)>,
    nook: Option<(i32, i32, i32)>,
    /// how often there was no more room
    pub full: u32,
    /// their two sides are not alike, and each is painted by itself
    pub apart: bool,
}
/// How far what is painted goes on past the edge of a patch, so that nobody sees the one beside it from afar.
const EDGE: i32 = 3;
/// It may become so many times as high as it is wide.
const MOST: i32 = 5;

impl Sheet {
    pub fn new(side: i32, fine: f32) -> Sheet {
        Sheet { side, high: 0, fine, px: vec![], shelf: vec![], low: 0, small: vec![], nook: None, full: 0, apart: false }
    }
    /// What a place down it has to be multiplied with when all of it is done: `Patch::uv` counts as if it were as high as it is wide.
    pub fn down(&self) -> f32 {
        self.side as f32 / self.high.max(1) as f32
    }
    /// Room for a piece so large, centimetres. When there is none left it is a piece of what there is, and looks like something else; `full` says so.
    pub fn patch(&mut self, wide: f32, high: f32) -> Patch {
        self.finer(wide, high, 1.0)
    }
    /// The same, painted so much more finely (or coarsely).
    pub fn finer(&mut self, wide: f32, high: f32, k: f32) -> Patch {
        let most = self.side * MOST;
        let q = |v: f32| ((v * self.fine * k).ceil() as i32).clamp(4, self.side - 2 * EDGE);
        let (w, h) = (q(wide), q(high));
        let (fw, fh) = (w + 2 * EDGE, h + 2 * EDGE);
        let side = self.side;
        // the shelf on which it leaves least over
        let best = self.shelf.iter().enumerate().filter(|(_, s)| s.1 >= fh && s.1 <= fh * 3 / 2 + 8 && s.2 + fw <= side).min_by_key(|(_, s)| s.1 - fh).map(|(i, _)| i);
        let (x, y) = match best {
            Some(i) => { let s = &mut self.shelf[i]; s.2 += fw; (s.2 - fw, s.0) }
            None if self.low + fh <= most => {
                self.shelf.push((self.low, fh, fw));
                self.low += fh;
                if self.low > self.high { self.high = (self.low + 127) / 128 * 128; self.px.resize((self.high * side) as usize, [0, 0, 0, 255]); }
                (0, self.low - fh)
            }
            None => match self.shelf.iter_mut().find(|s| s.1 >= fh && s.2 + fw <= side) {
                Some(s) => { s.2 += fw; (s.2 - fw, s.0) }
                None => { self.full += 1; (0, 0) }
            },
        };
        Patch { x: x + EDGE, y: y + EDGE, w, h, wide, high, side: side as f32 }
    }
    /// How much of it has been given away, 0..1.
    pub fn used(&self) -> f32 {
        self.low as f32 / self.side as f32
    }

    /// Paint a patch: told a place, centimetres across and down, and what it is to be there.
    pub fn fill(&mut self, p: &Patch, f: impl Fn(f32, f32) -> Hue) {
        self.cover(p, |x, y| (f(x, y), 1.0));
    }
    /// The same where there may be holes in it, or where it shines by itself (`GLOW`).
    pub fn cover(&mut self, p: &Patch, f: impl Fn(f32, f32) -> (Hue, f32)) {
        let (dx, dy) = (p.wide / p.w as f32, p.high / p.h as f32);
        for y in -EDGE..p.h + EDGE {
            let v = (y.clamp(0, p.h - 1) as f32 + 0.5) * dy;
            for x in -EDGE..p.w + EDGE {
                let (sx, sy) = (p.x + x, p.y + y);
                if sx < 0 || sy < 0 || sx >= self.side || sy >= self.high { continue; }
                let (c, a) = f((x.clamp(0, p.w - 1) as f32 + 0.5) * dx, v);
                self.px[(sy * self.side + sx) as usize] = dots(c, a);
            }
        }
    }
    /// A place of one colour, shared by everything that has it.
    pub fn plain(&mut self, c: Hue) -> Vec2 {
        self.tinted(c, 1.0)
    }
    pub fn tinted(&mut self, c: Hue, a: f32) -> Vec2 {
        const S: i32 = 8;
        let key = dots(c, a);
        if let Some(q) = self.small.iter().find(|q| q.0 == key) { return q.1; }
        let (x, y) = match self.nook {
            Some((x, y, end)) if x + S <= end => { self.nook = Some((x + S, y, end)); (x, y) }
            _ => {
                let w = 64 * S / S * 4;
                let r = self.finer(w as f32 / self.fine, (S - 2 * EDGE).max(1) as f32 / self.fine, 1.0);
                let (x, y) = (r.x - EDGE, r.y - EDGE);
                self.nook = Some((x + S, y, x + w));
                (x, y)
            }
        };
        for j in 0..S { for i in 0..S { if x + i < self.side && y + j < self.high { self.px[((y + j) * self.side + x + i) as usize] = key; } } }
        let uv = Vec2::new((x as f32 + S as f32 * 0.5) / self.side as f32, (y as f32 + S as f32 * 0.5) / self.side as f32);
        self.small.push((key, uv));
        uv
    }
}
/// Marked like that it shines by itself.
pub const GLOW: f32 = 0.95;
fn dots(c: Hue, a: f32) -> [u8; 4] {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    [q(c.x), q(c.y), q(c.z), q(a)]
}

// ---------------------------------------------------------------------------------------------- what is drawn on a patch
/// How much of a line is at a place so far from the middle of it: `w` how thick it is, `soft` how far it runs out.
pub fn stroke(d: f32, w: f32, soft: f32) -> f32 {
    1.0 - ease(w * 0.5 - soft * 0.5, w * 0.5 + soft * 0.5, d.abs())
}
/// A row of stitches along a seam: how far off it one is, and how far along.
pub fn stitch(d: f32, along: f32, w: f32, long: f32, soft: f32) -> f32 {
    let m = (along / long).rem_euclid(1.0);
    stroke(d, w, soft) * ease(0.0, 0.14, m) * (1.0 - ease(0.52, 0.66, m))
}
/// How far along is a line through several places, and how far off it is one: the nearest of its pieces.
pub fn along(p: Vec2, line: &[Vec2]) -> (f32, f32) {
    let mut best = (f32::MAX, 0.0);
    let mut l = 0.0;
    for w in line.windows(2) {
        let (d, t) = near(p, w[0], w[1]);
        let n = (w[1] - w[0]).length();
        if d < best.0 { best = (d, l + t * n); }
        l += n;
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Colours go there and back; shade is darker and light is lighter; and patches do not lie on one another.
    #[test]
    fn colours_and_patches() {
        for c in [hex(0x788E5C), hex(0xE0A080), hex(0x202028), hex(0xF0F0F8)] {
            assert!((unlab(lab(c)) - c).length() < 0.01);
            assert!(lum(tone(c, -0.4)) < lum(c) && lum(tone(c, 0.4)) > lum(c) && lum(inked(c)) < lum(c));
        }
        let mut s = Sheet::new(512, 4.0);
        let p: Vec<Patch> = (0..30).map(|i| s.patch(6.0 + (i % 5) as f32 * 3.0, 5.0 + (i % 7) as f32 * 2.0)).collect();
        assert_eq!(s.full, 0);
        for i in 0..p.len() { for j in 0..i {
            let (a, b) = (&p[i], &p[j]);
            assert!(a.x + a.w + 3 <= b.x - 3 || b.x + b.w + 3 <= a.x - 3 || a.y + a.h + 3 <= b.y - 3 || b.y + b.h + 3 <= a.y - 3, "{a:?} {b:?}");
        } }
        let (a, b) = (s.plain(hex(0x123456)), s.plain(hex(0x123457)));
        assert!(a != b && a == s.plain(hex(0x123456)));
    }
}
