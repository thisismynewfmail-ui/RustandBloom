//! What clothes are made of: how it is woven, what is printed on it, what the years have done to it, and how it folds.
//!
//! All of it is asked for by place, centimetres along the cloth; so a stripe is as broad on a sleeve as it is on a skirt. Folds are both: the surface goes up and down in them, and a stroke is
//! painted where one lies in the shade of the next ([`Folds`]), for two tones of light say too little about something so small.

use crate::math::*;
use crate::mesh::Stuff;
use crate::paint::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Weave { #[default] Plain, Linen, Wool, Knit, Denim, Leather, Silk, Stretch, Fur, Mail, Plate, Straw, Canvas, Quilt, Puffer, Rubber, Shell }
impl Weave {
    /// How it takes the light.
    pub fn stuff(self) -> Stuff {
        match self { Weave::Silk | Weave::Stretch => Stuff::Silk, Weave::Leather | Weave::Rubber => Stuff::Leather, Weave::Mail | Weave::Plate => Stuff::Metal, Weave::Fur => Stuff::Fur, Weave::Shell => Stuff::Gloss, _ => Stuff::Cloth }
    }
    /// How light a place is against the cloth's own colour, -1..1.
    fn at(self, x: f32, y: f32, s: i32, soft: f32) -> f32 {
        match self {
            Weave::Plain | Weave::Silk | Weave::Stretch | Weave::Shell => 0.0,
            Weave::Linen => (rough(x * 1.2, y * 7.0, s) + rough(x * 7.0, y * 1.2, s + 4) - 1.0) * 0.16,
            Weave::Wool => (rough(x * 2.6, y * 2.6, s) - 0.5) * 0.16,
            Weave::Knit => { let u = (x / 0.62).fract() - 0.5; -0.20 * (1.0 - ease(0.0, 0.30, u.abs() * 2.0)) + 0.05 * ((y / 0.55 + (u.abs() * 1.6)) * TAU).sin() }
            Weave::Denim => 0.06 * (((x + y) / 0.34).fract() - 0.5) * (1.0 - ease(0.10, 0.25, soft)) + (rough(x * 0.5, y * 0.5, s) - 0.5) * 0.22,
            Weave::Leather => (rough(x * 0.9, y * 0.9, s) - 0.5) * 0.20,
            Weave::Rubber => (rough(x * 0.5, y * 0.5, s) - 0.5) * 0.10,
            Weave::Fur => (rough(x * 2.2, y * 0.8, s) - 0.5) * 0.55,
            Weave::Mail => { let r = (y / 0.55).floor(); let u = (x / 0.62 + r * 0.5).fract() - 0.5; let v = (y / 0.55).fract() - 0.5; let d = (u * u * 1.2 + v * v).sqrt(); 0.45 * stroke(d - 0.36, 0.16, 0.12) - 0.42 }
            Weave::Plate => (rough(x * 0.25, y * 2.2, s) - 0.5) * 0.16,
            Weave::Straw => { let (i, j) = ((x / 0.9).floor() as i32, (y / 0.9).floor() as i32); if (i + j) % 2 == 0 { 0.10 - 0.18 * ((x / 0.9).fract() - 0.5).abs() } else { -0.10 - 0.18 * ((y / 0.9).fract() - 0.5).abs() } }
            Weave::Canvas => (rough(x * 1.6, y * 1.6, s) - 0.5) * 0.14,
            Weave::Quilt | Weave::Puffer => (rough(x * 0.8, y * 0.8, s) - 0.5) * 0.08,
        }
    }
}

/// How the second colour lies on the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Print { #[default] None, Stripes, Pinstripe, Plaid, Check, Dots, Floral, Sashiko, Chevron, Diamond, Key, Waves, Leaves, Circuit, Patchwork, Camo, Ribs, Brocade }
impl Print {
    /// How much of it there is at a place, 0..1.
    fn at(self, x: f32, y: f32, s: i32, soft: f32) -> f32 {
        let m = |v: f32, n: f32| v.rem_euclid(n);
        let band = |v: f32, n: f32, w: f32| stroke(m(v, n) - n * 0.5, w, 0.06 + soft);
        match self {
            Print::None => 0.0,
            Print::Stripes => band(y, 4.2, 1.5),
            Print::Pinstripe => band(x, 2.3, 0.16) * 0.75,
            Print::Plaid => (band(x, 7.0, 2.2) * 0.5 + band(y, 7.0, 2.2) * 0.5 + band(x + 2.6, 7.0, 0.22) * 0.5 + band(y + 2.6, 7.0, 0.22) * 0.5).min(1.0),
            Print::Check => if (m(x, 3.6) < 1.8) != (m(y, 3.6) < 1.8) { 0.55 } else { 0.0 },
            Print::Dots => { let r = (y / 2.6).floor(); let (u, v) = (m(x + r * 1.5, 3.0) - 1.5, m(y, 2.6) - 1.3); 1.0 - ease(0.42, 0.50 + soft, u.hypot(v)) }
            Print::Floral => {
                let (i, j) = ((x / 5.2).floor(), (y / 5.2).floor());
                let (cx, cy) = ((i + 0.3 + 0.4 * hash(i as i32, j as i32, s)) * 5.2, (j + 0.3 + 0.4 * hash(j as i32, i as i32, s + 1)) * 5.2);
                let (u, v) = (x - cx, y - cy);
                let (r, a) = (u.hypot(v), v.atan2(u) + hash(i as i32, j as i32, s + 5) * 6.0);
                let petal = 0.75 + 0.45 * (a * 5.0).cos().abs();
                (1.0 - ease(petal, petal + 0.10 + soft, r)) * ease(0.20, 0.30, r)
            }
            Print::Sashiko => { let (u, v) = (m(x, 4.0) - 2.0, m(y, 4.0) - 2.0); let d = (u.hypot(v) - 2.0).abs().min(((u.abs() - 2.0).hypot(v.abs() - 2.0) - 2.0).abs()); stroke(d, 0.13, 0.08 + soft) * if m(x + y, 0.9) < 0.6 { 0.85 } else { 0.25 } }
            Print::Chevron => band(y + (m(x, 5.0) - 2.5).abs(), 3.4, 1.0),
            Print::Diamond => { let d = (m(x, 6.0) - 3.0).abs() + (m(y, 6.0) - 3.0).abs(); stroke(d - 2.1, 0.30, 0.08 + soft).max(1.0 - ease(0.4, 0.5, d)) }
            Print::Key => { let (u, v) = (m(x, 4.0), m(y, 5.0)); let w = |a: f32, b: f32, c: f32, d: f32| ((u > a && u < b && v > c && v < d) as i32) as f32; w(0.0, 4.0, 0.4, 0.8).max(w(0.0, 4.0, 4.2, 4.6)).max(w(0.0, 0.4, 0.8, 4.2)).max(w(1.0, 3.0, 1.4, 1.8)).max(w(2.6, 3.0, 1.4, 3.2)).max(w(1.0, 1.4, 1.4, 3.2)) }
            Print::Waves => { let r = (y / 1.6).floor(); let (u, v) = (m(x + r * 1.6, 3.2) - 1.6, m(y, 1.6)); let d = u.hypot(v); (stroke(d - 1.5, 0.16, 0.06 + soft) + stroke(d - 1.0, 0.13, 0.06 + soft) + stroke(d - 0.55, 0.12, 0.06 + soft)).min(1.0) * 0.8 }
            Print::Leaves => { let r = (y / 3.4).floor(); let (u, v) = (m(x + r * 1.7, 3.4) - 1.7, m(y, 3.4) - 1.7); let w = 0.62 * (1.0 - (v / 1.45).powi(2)).max(0.0).sqrt() * (0.5 + 0.5 * (1.2 - v)).clamp(0.3, 1.0); (1.0 - ease(w, w + 0.08 + soft, u.abs())) * if u.abs() < 0.07 { 0.3 } else { 1.0 } }
            Print::Circuit => {
                let (i, j) = ((x / 3.0).floor() as i32, (y / 3.0).floor() as i32);
                let (u, v, h) = (m(x, 3.0) - 1.5, m(y, 3.0) - 1.5, hash(i, j, s));
                let line = if h < 0.35 { stroke(v, 0.14, 0.05 + soft) } else if h < 0.7 { stroke(u, 0.14, 0.05 + soft) } else if u < 0.0 { stroke(v, 0.14, 0.05 + soft) * (u < 0.07) as i32 as f32 } else { stroke(u, 0.14, 0.05 + soft) * (v > -0.07) as i32 as f32 };
                line.max(if h > 0.62 { 1.0 - ease(0.26, 0.32 + soft, u.hypot(v)) } else { 0.0 })
            }
            Print::Patchwork => { let (i, j) = ((x / 8.0).floor() as i32, (y / 8.0).floor() as i32); [0.0, 0.55, 0.15, 0.35][(hash(i, j, s) * 4.0) as usize % 4] }
            Print::Camo => { let n = rough(x * 0.16, y * 0.16, s); ease(0.52, 0.53 + soft * 0.1, n) * 0.8 + ease(0.64, 0.65 + soft * 0.1, n) * 0.2 }
            Print::Ribs => band(x, 1.1, 0.34) * 0.35,
            Print::Brocade => { let r = (y / 7.0).floor(); let (u, v) = (m(x + r * 3.5, 7.0) - 3.5, m(y, 7.0) - 3.5); let (d, a) = (u.hypot(v), v.atan2(u)); let w = 2.3 + 0.55 * (a * 4.0).cos(); (stroke(d - w, 0.20, 0.06 + soft).max(stroke(d - w * 0.62, 0.16, 0.06 + soft)).max((1.0 - ease(0.30, 0.40, d)) * 0.9)) * 0.7 }
        }
    }
}

/// One cloth: two colours, how it is woven and printed, how worn it is, 0 new .. 1 in rags, and its own number.
#[derive(Clone, Copy, Debug)]
pub struct Cloth { pub base: Hue, pub second: Hue, pub weave: Weave, pub print: Print, pub worn: f32, pub seed: i32 }
impl Cloth {
    /// One that is to be seen on it: its second colour, or if that is too near to the first something that shows.
    pub fn trim(&self) -> Hue {
        if (lum(self.base) - lum(self.second)).abs() > 0.14 { self.second } else { against(self.base, 0.5) }
    }
    /// The colour of a place, `soft` being how large a dot there is. How deep it lies (a fold, a hollow) is laid over it by whoever knows that.
    pub fn at(&self, x: f32, y: f32, soft: f32) -> Hue {
        let mut c = self.base;
        let p = self.print.at(x, y, self.seed, soft);
        if p > 0.0 { c = Wash(self.trim(), p).on(c); }
        let w = self.weave.at(x, y, self.seed, soft);
        let w = w + match self.weave {
            Weave::Quilt => { let (u, v) = ((x + y) / 5.0, (x - y) / 5.0); let d = ((u.fract() - 0.5).abs() - 0.5).abs().min(((v.rem_euclid(1.0)) - 0.5).abs().mul_add(-1.0, 0.5).abs()); -0.55 * (1.0 - ease(0.0, 0.055, d)) }
            _ => 0.0,
        };
        if w.abs() < 0.004 && self.worn <= 0.0 { return c; }
        let q = toned(if p > 0.0 { lab(c) } else { lab_of(c) }, w);
        if self.worn > 0.0 { self.aged(q, x, y) } else { unlab(q) }
    }
    /// The years: it fades, and where it is rubbed it goes pale, and there are stains.
    fn aged(&self, q: glam::Vec3, x: f32, y: f32) -> Hue {
        let k = self.worn;
        let c = unlab(glam::Vec3::new(q.x + (0.62 - q.x) * 0.10 * k, q.y * (1.0 - 0.34 * k), q.z * (1.0 - 0.30 * k)));
        let n = ease(0.60, 0.80, rough(x * 0.13, y * 0.13, self.seed + 31));
        let c = if n > 0.0 { Wash(hex(0x4A3626), 0.42 * k * n).on(c) } else { c };
        let n = ease(0.66, 0.74, rough(x * 0.6, y * 0.25, self.seed + 77));
        if n > 0.0 { Wash(tone(c, 0.5), 0.35 * k * n).on(c) } else { c }
    }
}
/// Lighter on something dark, darker on something light.
pub fn against(c: Hue, k: f32) -> Hue {
    tone(c, if lum(c) > 0.45 { -k } else { k })
}

/// A fold: a ridge from one place to another, so broad and so high, sharp on the one side of it.
#[derive(Clone, Copy, Debug)]
pub struct Fold { pub a: [f32; 2], pub b: [f32; 2], pub wide: f32, pub high: f32, pub bow: f32 }
/// All the folds of a piece of cloth, and how crumpled it is where it has been pushed together.
#[derive(Clone, Debug, Default)]
pub struct Folds {
    pub list: Vec<Fold>,
    /// where it is pushed together along itself: from, to, how high, and how close together they lie
    pub heaps: Vec<[f32; 4]>,
    /// straight down it, all the way round: how many centimetres from one to the next, how high, and from where down they begin
    pub falls: Option<[f32; 4]>,
    pub seed: i32,
    /// how far it is round it, when it meets itself there
    pub round: f32,
}
impl Folds {
    pub fn new(seed: i32, round: f32) -> Folds {
        Folds { seed, round, ..Folds::default() }
    }
    pub fn add(&mut self, a: [f32; 2], b: [f32; 2], wide: f32, high: f32, bow: f32) -> &mut Self {
        self.list.push(Fold { a, b, wide, high, bow });
        self
    }
    /// How high it stands at a place, centimetres; and how deep that lies in the shade, 0..1. `x` is round it and `y` along it, downwards.
    pub fn at(&self, x: f32, y: f32) -> (f32, f32) {
        let (mut h, mut d) = (0.0f32, 0.0f32);
        for f in &self.list {
            // (the nearest way round)
            let mid = (f.a[0] + f.b[0]) * 0.5;
            let x = if self.round > 0.0 { x - ((x - mid) / self.round).round() * self.round } else { x };
            let (ux, uy) = (f.b[0] - f.a[0], f.b[1] - f.a[1]);
            let l = (ux * ux + uy * uy).sqrt().max(1e-3);
            let (mx, my) = (x - mid, y - (f.a[1] + f.b[1]) * 0.5);
            let far = l * 0.78 + f.wide * 2.2;
            if mx * mx + my * my > far * far { continue; }
            let t = ((x - f.a[0]) * ux + (y - f.a[1]) * uy) / (l * l);
            if !(-0.25..1.25).contains(&t) { continue; }
            let c = t.clamp(0.0, 1.0);
            let off = ((x - f.a[0]) * uy - (y - f.a[1]) * ux) / l - f.bow * l * 4.0 * c * (1.0 - c) * 0.25;
            let along = (1.0 - ((t - 0.42) / 0.66).powi(2)).max(0.0);
            // (it rises slowly and falls off steeply)
            let w = if off < 0.0 { f.wide } else { f.wide * 0.52 };
            h += f.high * along * lump((off / (w * 2.0)).abs().min(1.0));
            d += 0.75 * along * (f.high / 0.5).min(1.2) * bell((off - f.wide * 0.66) / (f.wide * 0.30));
        }
        for (i, q) in self.heaps.iter().enumerate() {
            let [a, b, high, step] = *q;
            if y < a - step || y > b + step { continue; }
            let much = ease(a - step * 0.5, a + step, y) * ease(b + step * 0.3, b - step * 0.4, y);
            // it goes down in zigzags: each ridge runs slantwise into the next one, and none goes all the way round
            let s = self.seed + i as i32 * 17;
            let a_ = if self.round > 0.0 { x / self.round * TAU } else { x * 0.25 };
            let v0 = (y - a) / step;
            let slant = 0.85 * (a_ * 1.0 + s as f32 + 0.9 * v0).sin() + 0.45 * (2.0 * a_ + s as f32 * 1.7 - 1.3 * v0).sin();
            let v = v0 + slant;
            let (n, u) = (v.floor(), v.fract());
            let own = hash(n as i32, s, 11);
            let gone = ease(0.10, 0.62, 0.5 + 0.5 * (a_ * (1.0 + (own * 2.0).floor()) + own * 19.0 + s as f32).sin());
            let ridge = if u < 0.66 { ease(0.0, 0.66, u) } else { 1.0 - ease(0.66, 1.0, u) };
            h += high * much * gone * ridge;
            d += 0.72 * much * gone * (bell((u - 0.95) / 0.11) + bell((u + 0.05) / 0.11)) * (high / 0.45).min(1.2);
        }
        if let Some([step, high, from, full]) = self.falls {
            let much = ease(from, full, y);
            if much > 0.0 {
                let n = if self.round > 0.0 { (self.round / step).round().max(1.0) } else { 1.0 };
                let u = if self.round > 0.0 { x / self.round * n } else { x / step };
                let v = u + 0.22 * (u * 0.9 + self.seed as f32).sin() + 0.10 * (y * 0.05 + u * 1.7).sin();
                let (i, f) = (v.floor() as i32, v.fract());
                let own = 0.55 + 0.45 * hash(i.rem_euclid(n as i32), 5, self.seed);
                let ridge = if f < 0.62 { ease(0.0, 0.62, f) } else { 1.0 - ease(0.62, 1.0, f) };
                h += high * much * own * ridge;
                d += 0.70 * much * own * (bell((f - 0.95) / 0.11) + bell((f + 0.05) / 0.11));
            }
        }
        (h, d.min(1.0))
    }
}
/// A cloth's colour where a fold lies so deep.
pub fn folded(c: Hue, d: f32) -> Hue {
    if d <= 0.012 { c } else { tone(c, -0.46 * d.min(1.0)) }
}
/// Two rows of stitches or one, along a seam: `d` how far off it a place is, `l` how far along.
pub fn sewn_line(c: Hue, thread: Hue, d: f32, l: f32, soft: f32) -> Hue {
    if d.abs() > 0.52 + soft { return c; }
    let c = Wash(tone(c, -0.5), 0.70 * stroke(d, 0.10, 0.06 + soft)).on(c);
    Wash(thread, 0.75 * stitch(d.abs() - 0.34, l, 0.085, 0.52, 0.05 + soft)).on(c)
}
/// Pressed in: a seam without a thread.
pub fn seam(c: Hue, d: f32, soft: f32) -> Hue {
    if d.abs() > 0.34 + soft { return c; }
    let c = Wash(tone(c, -0.55), 0.75 * stroke(d, 0.11, 0.06 + soft)).on(c);
    Wash(tone(c, 0.35), 0.35 * stroke(d + 0.16, 0.10, 0.08 + soft)).on(c)
}
