//! How people are painted: pixel art, two texels to a square, few tones and clean ones.
//!
//! [`ramp`] makes a colour lighter or darker the way a painter does it: shadows turn cool and a little richer, light turns warm. [`Cloth`] is the painter of one garment: its weave, its
//! pattern, where it folds, and what the years have done to it. Its quality (1 new .. 5 in rags) shows as a story and not as speckle: a fade first, then dirt that climbs from the hem and
//! gathers where a body leans, a stain, a mend in another cloth, frayed edges, and a rip through which whatever is worn under it is seen.

use crate::color::Rgb;
use crate::rng::Rng;
use glam::Vec3;

/// A colour, 0..255 each.
pub type Tint = Vec3;
pub const fn tint(r: f32, g: f32, b: f32) -> Tint {
    Vec3::new(r, g, b)
}
pub fn of(c: Rgb) -> Tint {
    Vec3::new(c.0 as f32, c.1 as f32, c.2 as f32)
}
pub fn rgb(c: Tint) -> Rgb {
    let q = |v: f32| (v + 0.5).clamp(0.0, 255.0) as u8;
    Rgb(q(c.x), q(c.y), q(c.z))
}
pub fn hex(v: u32) -> Tint {
    of(Rgb::hex(v))
}
pub fn mix(a: Tint, b: Tint, t: f32) -> Tint {
    a + (b - a) * t
}

/// A number for a place on something, 0..1, always the same one.
pub fn noise(x: i32, y: i32, s: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77).rotate_left(13) ^ (s as u32).wrapping_mul(0xC2B2_AE3D).rotate_left(7) ^ 0x5B;
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0xFF_FFFF) as f32 / 16_777_216.0
}

pub const DIRT: Tint = tint(86.0, 66.0, 44.0);
pub const WHITE: Tint = tint(246.0, 244.0, 238.0);
pub const GOLD: Tint = tint(216.0, 176.0, 74.0);
pub const TEAL: Tint = tint(52.0, 150.0, 150.0);
pub const SILVER: Tint = tint(196.0, 202.0, 212.0);
pub const NEON: Tint = tint(70.0, 232.0, 240.0);
pub const COPPER: Tint = tint(186.0, 108.0, 62.0);
pub const JADE: Tint = tint(70.0, 158.0, 118.0);
pub const BONE: Tint = tint(222.0, 212.0, 188.0);

/// Lighter (above nought) or darker. What a colour's shade leans to: warm ones to rose, greens to teal, the rest to a cool violet.
pub fn ramp(c: Tint, k: f32) -> Tint {
    if k == 0.0 {
        return c;
    }
    if k < 0.0 {
        let a = (-k).min(1.0);
        let to = if c.x > c.z * 1.12 && c.x > c.y { tint(118.0, 30.0, 62.0) } else if c.y >= c.x && c.y > c.z { tint(14.0, 52.0, 66.0) } else { tint(40.0, 34.0, 78.0) };
        return c * (1.0 - a * 0.7) + to * a * tint(0.2, 0.2, 0.22);
    }
    mix(c, tint(255.0, 243.0, 206.0), k.min(1.0) * 0.56)
}
/// Soft patches: clumps of a few texels of one tone, five tones -1..1, the middle one oftenest. It is what keeps a surface alive.
pub fn patch(x: i32, y: i32, s: i32, w: i32, h: i32) -> f32 {
    let n = noise(x.div_euclid(w), y.div_euclid(h), s) * 0.6 + noise((x + 1).div_euclid(w + 1), (y + 2).div_euclid(h + 1), s + 3) * 0.4;
    if n < 0.22 { -1.0 } else if n < 0.38 { -0.5 } else if n < 0.63 { 0.0 } else if n < 0.79 { 0.5 } else { 1.0 }
}
pub fn lum(c: Tint) -> f32 {
    (c.x * 0.3 + c.y * 0.59 + c.z * 0.11) / 255.0
}
pub fn desat(c: Tint, k: f32) -> Tint {
    mix(c, Vec3::splat(c.x * 0.33 + c.y * 0.45 + c.z * 0.22), k)
}
/// One that shows on another: lighter on a dark one, darker on a light one.
pub fn against(c: Tint, k: f32) -> Tint {
    ramp(c, if lum(c) > 0.42 { -k } else { k * 1.1 })
}

/// Which side of a thing a texel is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Side { Right, Front, Left, Back, Top, Bottom }
impl Side {
    pub const ROUND: [Side; 4] = [Side::Right, Side::Front, Side::Left, Side::Back];
    pub const ALL: [Side; 6] = [Side::Right, Side::Front, Side::Left, Side::Back, Side::Top, Side::Bottom];
    pub fn i(self) -> usize {
        self as usize
    }
    pub fn end(self) -> bool {
        matches!(self, Side::Top | Side::Bottom)
    }
    pub fn flat(self) -> bool {
        matches!(self, Side::Front | Side::Back)
    }
}

/// A texel of something that is being painted: where on the sheet, where on the surface as a whole (its sides as one strip), and where on its own side of it.
#[derive(Clone, Copy, Debug)]
pub struct Tx {
    pub x: i32,
    pub y: i32,
    pub sx: i32,
    pub sy: i32,
    pub side: Side,
    pub fx: i32,
    pub fy: i32,
    pub fw: i32,
    pub fh: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Weave { #[default] Plain, Linen, Wool, Knit, Denim, Leather, Silk, Velvet, Fur, Mail, Scale, Plate, Straw, Canvas, Quilt, Puffer, Rib }
impl Weave {
    /// How light a texel is against the cloth's own colour.
    fn at(self, x: i32, y: i32, s: i32) -> f32 {
        let odd = (x + y).rem_euclid(2) == 1;
        match self {
            Weave::Plain => 0.0,
            Weave::Linen => (if odd { -0.025 } else { 0.025 }) + if noise(x, y >> 2, s) < 0.12 { -0.05 } else { 0.0 },
            Weave::Wool => (noise(x, y, s) - 0.5) * 0.12,
            Weave::Knit => (if y.rem_euclid(2) == 1 { -0.09 } else { 0.03 }) + if x.rem_euclid(3) == 0 { -0.05 } else { 0.0 },
            Weave::Denim => (if (x + y).rem_euclid(4) == 0 { 0.13 } else { 0.0 }) + (noise(x, y, s) - 0.5) * 0.08,
            Weave::Leather => (noise(x >> 1, y >> 1, s) - 0.5) * 0.2 + if noise(x, y, s + 1) < 0.05 { 0.16 } else { 0.0 },
            Weave::Silk => (noise(x >> 1, 3, s) - 0.45) * 0.3,
            Weave::Velvet => (noise(x >> 1, y >> 2, s) - 0.5) * 0.24 - 0.05,
            Weave::Fur => (noise(x, y >> 1, s) - 0.4) * 0.4,
            Weave::Mail => if (x + (y >> 1)).rem_euclid(2) == 1 { 0.2 } else { -0.28 },
            Weave::Scale => {
                let (r, q) = (y.rem_euclid(4), (x + y.div_euclid(4).rem_euclid(2) * 2).rem_euclid(4));
                if r == 3 || r == 2 && (q == 0 || q == 3) { -0.34 } else if r == 0 && (q == 1 || q == 2) { 0.24 } else { 0.0 }
            }
            Weave::Plate => match y.rem_euclid(7) { 0 | 1 => 0.32, 6 => -0.3, _ => 0.0 },
            Weave::Straw => if ((x >> 1) + (y >> 1)).rem_euclid(2) == 1 { -0.15 } else { 0.08 },
            Weave::Canvas => (if odd { -0.05 } else { 0.02 }) + (noise(x >> 1, y >> 1, s) - 0.5) * 0.1,
            Weave::Quilt => if (x + y).rem_euclid(6) == 0 || (x - y).rem_euclid(6) == 0 { -0.28 } else if (x + y).rem_euclid(6) == 3 { 0.08 } else { 0.0 },
            Weave::Puffer => match y.rem_euclid(6) { 0 => -0.34, 2 | 3 => 0.16, _ => 0.0 },
            Weave::Rib => if x.rem_euclid(2) == 1 { -0.16 } else { 0.05 },
        }
    }
}

/// How the second colour lies on the first. Each of the peoples has some of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Print { #[default] None, Woven, Stripes, Pinstripe, Plaid, Check, Dots, Floral, Sashiko, Chevron, Diamond, Key, Waves, Leaves, Circuit, Patchwork, Camo, Ribs }
impl Print {
    fn at(self, x: i32, y: i32, s: i32, b: Tint, c: Tint) -> Tint {
        let m = |v: i32, n: i32| v.rem_euclid(n);
        match self {
            Print::None => b,
            Print::Woven => if m(y, 6) == 0 { mix(b, c, 0.42) } else { b },
            Print::Stripes => if m(y, 6) < 2 { c } else { b },
            Print::Pinstripe => if m(x, 4) == 1 { ramp(b, if lum(b) < 0.4 { 0.34 } else { -0.3 }) } else { b },
            Print::Plaid => { let (p, q) = (m(x, 8) < 2, m(y, 8) < 2); if p && q { c } else if p || q { mix(b, c, 0.45) } else { b } }
            Print::Check => if m((x >> 1) + (y >> 1), 2) == 1 { mix(b, c, 0.55) } else { b },
            Print::Dots => if m(x, 5) == 2 && m(y, 5) == if m(x.div_euclid(5), 2) == 1 { 2 } else { 4 } { c } else { b },
            Print::Floral => {
                let (gx, gy) = (x.div_euclid(7), y.div_euclid(7));
                let d = (m(x, 7) - 2 - (noise(gx, gy, s) * 3.0) as i32).abs() + (m(y, 7) - 2 - (noise(gy, gx, s) * 3.0) as i32).abs();
                match d { 1 => c, 0 => ramp(b, 0.8), _ => b }
            }
            Print::Sashiko => if m(y, 4) == 0 && m(x, 4) < 2 || m(x, 4) == 2 && m(y, 4) == 2 { mix(b, tint(236.0, 232.0, 220.0), 0.72) } else { b },
            Print::Chevron => if m(y + (m(x, 8) - 4).abs(), 6) < 2 { c } else { b },
            Print::Diamond => { let d = (m(x, 8) - 4).abs() + (m(y, 8) - 4).abs(); if d == 3 || d == 0 { c } else { b } }
            Print::Key => { let (q, r) = (m(x, 6), m(y, 8)); if r == 1 || r == 6 || r > 1 && r < 6 && (q == 0 || q == 3 && r > 2 || r == 3 && q > 2) { c } else { b } }
            Print::Waves => if m(y + ((x as f32 * 0.8).sin() * 1.4).round() as i32, 6) == 0 { c } else { b },
            Print::Leaves => { let (q, r) = (m(x, 6), m(y + m(x.div_euclid(6), 2) * 3, 6)); if q == 2 && r > 0 && r < 5 || (q == 1 || q == 3) && (r == 2 || r == 3) { c } else { b } }
            Print::Circuit => {
                let h = noise(x.div_euclid(5), y.div_euclid(5), s);
                if if h < 0.5 { m(y, 5) == 2 && m(x, 5) < 4 } else { m(x, 5) == 2 && m(y, 5) < 4 } { mix(b, c, 0.7) } else if m(x, 5) == 2 && m(y, 5) == 2 { c } else { b }
            }
            Print::Patchwork => {
                let h = noise(x.div_euclid(6), y.div_euclid(6), s);
                if m(x, 6) == 0 || m(y, 6) == 0 { ramp(b, -0.4) } else if h < 0.33 { mix(b, c, 0.6) } else if h < 0.55 { ramp(b, -0.18) } else if h < 0.7 { ramp(b, 0.14) } else { b }
            }
            Print::Camo => { let n = patch(x, y, s, 4, 3); if n > 0.4 { mix(b, c, 0.8) } else if n < -0.4 { mix(b, c, 0.4) } else { b } }
            Print::Ribs => if m(y, 2) == 0 { mix(b, c, 0.22) } else { b },
        }
    }
}

/// How one garment is painted.
#[derive(Clone, Copy, Debug)]
pub struct Way {
    pub weave: Weave,
    /// 0 .. 1, how it folds
    pub loose: f32,
    /// its last row, texels, frayed and worn, when it has one; its first; and how large the surface is, for its holes
    pub hem: Option<f32>,
    pub top: f32,
    pub span: [f32; 2],
    pub whole: bool,
    /// added to its light; how lively it is; how much its form shows; and how far down the body it begins (dirt climbs from below)
    pub dark: f32,
    pub lively: f32,
    pub form: f32,
    pub low: f32,
}
impl Default for Way {
    fn default() -> Way {
        Way { weave: Weave::Plain, loose: 0.0, hem: None, top: 0.0, span: [40.0, 24.0], whole: false, dark: 0.0, lively: 0.055, form: 1.0, low: 0.0 }
    }
}

/// The painter of one garment.
#[derive(Clone, Debug)]
pub struct Cloth {
    pub base: Tint,
    pub second: Tint,
    /// 1 new .. 5 in rags; the same as 0..1; and its own number
    pub q: u8,
    pub worn: f32,
    pub seed: i32,
    print: Print,
    way: Way,
    folds: f32,
    holes: Vec<[f32; 3]>,
    stains: Vec<[f32; 3]>,
    mends: Vec<[i32; 5]>,
}
impl Cloth {
    pub fn new(a: Tint, b: Tint, print: Print, quality: u8, seed: u32, way: Way) -> Cloth {
        let q = quality.clamp(1, 5);
        let k = (q - 1) as f32 / 4.0;
        let s = (seed % 99_991) as i32;
        let old = |c: Tint| desat(ramp(c, k * 0.1), k * 0.34);
        let [sx, sy] = way.span;
        let mut r = Rng::new(s as u64 + 31);
        let big = if sx * sy > 700.0 { 2 } else { 1 };
        let many = |n: u8| if q >= n { (q - n + 1) as usize * big } else { 0 };
        let holes = if way.whole { vec![] } else { (0..many(4) * 2).map(|_| [r.f32() * sx, way.top + r.f32() * sy, 0.9 + r.f32() * (q - 3) as f32]).collect() };
        let stains = (0..many(3)).map(|_| [r.f32() * sx, way.top + sy * (0.25 + r.f32() * 0.75), 1.6 + r.f32() * 2.4]).collect();
        let mends = if way.whole { vec![] } else { (0..many(3).min(2 * big)).filter_map(|_| (r.f32() < 0.7).then(|| [(r.f32() * sx) as i32, (way.top + r.f32() * sy) as i32, 3 + (r.f32() * 2.0).round() as i32, 3 + r.f32().round() as i32, if r.f32() < 0.5 { 1 } else { -1 }])).collect() };
        Cloth { base: old(a), second: old(b), q, worn: k, seed: s, print, way, folds: 0.1 + way.loose * 0.13, holes, stains, mends }
    }
    /// The colour of a texel, or nothing where there is a hole.
    pub fn at(&self, c: &Tx) -> Option<Tint> {
        let (sx, sy, s, k, o) = (c.sx, c.sy, self.seed, self.worn, &self.way);
        let (fx, fy) = (sx as f32, sy as f32);
        for h in &self.holes {
            let (dx, dy) = ((fx - h[0]) / h[2], (fy - h[1]) / (h[2] * 0.8));
            if dx * dx + dy * dy < 0.8 + noise(sx, sy, s) * 0.5 { return None; }
        }
        if let Some(hem) = o.hem.filter(|h| self.q >= 4 && fy >= h - 2.0) {
            if noise(sx, 5, s + 7) < (self.q - 3) as f32 * 0.3 * if fy >= hem - 1.0 { 1.0 } else { 0.45 } { return None; }
        }
        let mut col = self.print.at(sx, sy, s, self.base, self.second);
        // the light: from above, off at the sides of each face, over the folds
        let mut l = o.weave.at(sx, sy, s) + o.dark + patch(sx, sy, s + 19, 2, 3) * o.lively;
        if !c.side.end() {
            l += 0.07 - 0.17 * ((o.low + fy) / 24.0).clamp(0.0, 1.0);
            if c.fw > 0 {
                let m = ((c.fx as f32 + 0.5) / c.fw as f32 - 0.5).abs() * 2.0;
                l += if m < 0.3 { 0.055 } else if m > 0.84 { -0.11 } else if m > 0.6 { -0.035 } else { 0.0 } * o.form;
            }
            let n = noise(sx, 1, s + 3);
            if n < self.folds { if noise(sx, sy >> 2, s + 4) < 0.72 { l -= 0.1; } } else if n > 1.0 - self.folds * 0.6 && noise(sx, sy >> 2, s + 5) < 0.6 { l += 0.07; }
            if o.hem.is_some_and(|h| fy >= h - 1.0) { l -= 0.12; }
        } else {
            l += if c.side == Side::Top { 0.07 } else { -0.3 };
        }
        col = ramp(col, l);
        if k > 0.0 {
            for m in &self.mends {
                if (m[0]..m[0] + m[2]).contains(&sx) && (m[1]..m[1] + m[3]).contains(&sy) {
                    let rim = sx == m[0] || sx == m[0] + m[2] - 1 || sy == m[1] || sy == m[1] + m[3] - 1;
                    col = if rim { ramp(col, if (sx + sy) % 2 != 0 { -0.4 } else { 0.3 }) } else { ramp(mix(col, self.second, 0.4), 0.1 * m[4] as f32) };
                }
            }
            // dirt: up from the hem, in clumps
            let low = ((o.low + fy) / 24.0).clamp(0.0, 1.0);
            let d = k * (0.12 + 0.75 * low * low) - (noise(sx >> 1, sy >> 1, s + 11) * 0.65 + noise(sx, sy, s + 12) * 0.35) * 0.62;
            if d > -0.18 { col = mix(col, DIRT, ((d + 0.18) * 1.5).clamp(0.0, 1.0) * 0.6); }
            for t in &self.stains {
                let r = ((fx - t[0]) / t[2]).hypot((fy - t[1]) / (t[2] * 0.85));
                if r < 1.0 { col = if r > 0.72 { mix(col, tint(66.0, 48.0, 34.0), 0.36) } else { mix(col, tint(92.0, 74.0, 52.0), 0.22) }; }
            }
        }
        Some(col)
    }
}

/// A hard thing (a buckle, a button, a jewel, horn, brass): light on its top and one edge, dark below.
#[derive(Clone, Copy, Debug)]
pub struct Hard {
    pub c: Tint,
    pub gloss: f32,
    pub rough: f32,
    pub seed: i32,
}
impl Hard {
    pub fn new(c: Tint) -> Hard {
        Hard { c, gloss: 0.25, rough: 0.0, seed: 7 }
    }
    pub fn at(&self, t: &Tx) -> Tint {
        let (x, y) = (t.fx, t.fy);
        let k = match t.side { Side::Top => self.gloss, Side::Bottom => -0.42, _ => 0.02 }
            + if x == 0 && t.side != Side::Bottom { self.gloss * 0.7 } else if x == t.fw - 1 { -0.16 } else { 0.0 }
            + if y == t.fh - 1 && t.side != Side::Top { -0.18 } else { 0.0 }
            + if self.rough > 0.0 { (noise(x, y, self.seed) - 0.5) * self.rough } else { 0.0 };
        ramp(self.c, k)
    }
}
