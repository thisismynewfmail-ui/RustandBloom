//! The atlas painter: skin, underclothes and garments.
//!
//! The 256x256 atlas is four 128x128 layers with an identical part layout, so any
//! texel on the body has a twin on every garment worn over it. That is how a stab
//! wound lands on skin, shirt and coat in the same place.

use super::mesh::Unwrap;
use super::shape::*;
use super::tone;
use super::wardrobe::*;
use crate::color::{Canvas, Ramp, Rgb};
use crate::noise::tile_value;
use crate::rng::hash01;

pub const ATLAS: i32 = 256;
pub const QUAD: i32 = 128;
/// Texels with this alpha glow in the dark.
pub const GLOW: u8 = 245;
/// And of what is only lit from behind: an eye of glass with somebody at home.
pub const GLIMMER: u8 = 215;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Skin,
    Top,
    Bottom,
    Over,
}
impl Layer {
    pub fn at(self) -> (i32, i32) {
        match self {
            Layer::Skin => (0, 0),
            Layer::Top => (QUAD, 0),
            Layer::Bottom => (0, QUAD),
            Layer::Over => (QUAD, QUAD),
        }
    }
    pub fn uv(self, u: Unwrap) -> Unwrap {
        let (x, y) = self.at();
        Unwrap { x: u.x + x as f32, y: u.y + y as f32, ..u }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Torso,
    Leg(i8),
    Arm(i8),
    Neck,
    Foot(i8),
    Hand(i8),
    Head,
    Skirt,
}

pub const TORSO: Unwrap = Unwrap { x: 0.0, y: 0.0, front: 14.0, side: 8.0 };
pub const NECK: Unwrap = Unwrap { x: 84.0, y: 0.0, front: 5.0, side: 5.0 };
pub const HEAD: Unwrap = Unwrap { x: 0.0, y: 46.0, front: 13.0, side: 13.0 };
pub const SKIRT: Unwrap = Unwrap { x: 0.0, y: 60.0, front: 16.0, side: 16.0 };
pub const HEAD_TOP: (i32, i32) = (52, 46);
pub const HEAD_BOT: (i32, i32) = (65, 46);
pub const SKIRT_ROWS: f32 = 28.0;
/// Flat 8x8 swatches for straps, buckles, soles and the like.
pub const SWATCH: (i32, i32) = (64, 60);
/// The same again for whatever is on the head, on the Top layer.
pub const HAT: (i32, i32) = (64, 80);
/// Hair strata, on the Bottom layer: 48 wide, 40 tall, crown to tips.
pub const HAIR: (i32, i32, i32, i32) = (0, 88, 48, 40);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sw {
    Main, MainDark, MainLight, Second, SecondDark, Leather, LeatherDark, Metal, MetalLight, Rope, Sole, Glow, White, Black, Glass, Red,
}
impl Sw {
    pub fn uv(self, l: Layer) -> glam::Vec2 {
        let (x, y) = l.at();
        let i = self as i32;
        glam::Vec2::new((x + SWATCH.0 + (i % 8) * 8) as f32 + 0.5, (y + SWATCH.1 + (i / 8) * 8) as f32 + 0.5)
    }
    pub fn hat(self) -> glam::Vec2 {
        self.uv(Layer::Top) + glam::Vec2::new((HAT.0 - SWATCH.0) as f32, (HAT.1 - SWATCH.1) as f32)
    }
}

pub fn unwrap(p: Part) -> Unwrap {
    match p {
        Part::Torso => TORSO,
        Part::Leg(s) => Unwrap { x: if s > 0 { 0.0 } else { 34.0 }, y: 20.0, front: 8.0, side: 9.0 },
        Part::Arm(s) => Unwrap { x: if s > 0 { 44.0 } else { 64.0 }, y: 0.0, front: 5.0, side: 5.0 },
        Part::Neck => NECK,
        Part::Foot(s) => Unwrap { x: if s > 0 { 68.0 } else { 98.0 }, y: 20.0, front: 5.0, side: 9.0 },
        Part::Hand(s) => Unwrap { x: if s > 0 { 84.0 } else { 104.0 }, y: 4.0, front: 4.0, side: 5.0 },
        Part::Head => HEAD,
        Part::Skirt => SKIRT,
    }
}
pub fn rows_of(p: Part) -> i32 {
    match p {
        Part::Torso => 20,
        Part::Leg(_) => 26,
        Part::Arm(_) => 20,
        Part::Neck => 4,
        Part::Foot(_) => 5,
        Part::Hand(_) => 6,
        Part::Head => 13,
        Part::Skirt => 28,
    }
}

/// A texel with its anatomy: which part, which face, where on it.
#[derive(Clone, Copy, Debug)]
pub struct Tx {
    pub part: Part,
    /// 0 front, 1 left, 2 back, 3 right
    pub face: u8,
    /// column within the face and face width
    pub ux: i32,
    pub fw: i32,
    pub row: i32,
    /// column around the whole part
    pub gx: i32,
    /// which quarter of the texel, for whatever is painted finer than cloth is (`droid::shell`)
    pub sub: [i32; 2],
}
impl Tx {
    /// signed distance from the middle of the face, texels
    pub fn mid(&self) -> f32 {
        self.ux as f32 + 0.5 - self.fw as f32 * 0.5
    }
    /// Facing the body's midline?
    pub fn inner(&self) -> bool {
        match self.part {
            Part::Leg(s) | Part::Arm(s) | Part::Foot(s) | Part::Hand(s) => (s > 0 && self.face == 1) || (s < 0 && self.face == 3),
            _ => false,
        }
    }
}

pub fn each(p: Part, mut f: impl FnMut(Tx, i32, i32)) {
    let u = unwrap(p);
    let (fr, sd) = (u.front as i32, u.side as i32);
    for row in 0..rows_of(p) {
        for gx in 0..2 * (fr + sd) {
            let (face, ux, fw) = if gx < fr {
                (0, gx, fr)
            } else if gx < fr + sd {
                (1, gx - fr, sd)
            } else if gx < 2 * fr + sd {
                (2, gx - fr - sd, fr)
            } else {
                (3, gx - 2 * fr - sd, sd)
            };
            f(Tx { part: p, face, ux, fw, row, gx, sub: [0; 2] }, u.x as i32 + gx, u.y as i32 + row);
        }
    }
}

const PARTS: [Part; 11] = [
    Part::Torso, Part::Leg(1), Part::Leg(-1), Part::Arm(1), Part::Arm(-1), Part::Neck,
    Part::Foot(1), Part::Foot(-1), Part::Hand(1), Part::Hand(-1), Part::Head,
];

/// Soft two-texel mottling, never per-texel static.
fn mottle(seed: u64, x: i32, y: i32) -> f32 {
    let a = tile_value(seed, x as f32 / 5.0, y as f32 / 6.0, 64);
    let b = hash01(seed, &[(x / 2) as i64, (y / 3) as i64, 5]);
    (a - 0.5) * 1.1 + (b - 0.5) * 0.55
}

pub struct SkinLook<'a> {
    pub skin: Rgb,
    pub shape: &'a Shape,
    pub muscle: f32,
    pub freckle: f32,
    pub age: f32,
    pub seed: u64,
    pub base: Rgb,
    /// scars, and what has been pricked into it
    pub marks: &'a [super::build::Mark],
}

/// Bare skin plus the base garment that every body has.
pub fn skin(c: &mut Canvas, k: &SkinLook) {
    let sk = tone::skin_ramp(k.skin);
    let rosy = k.skin.mix(Rgb::hex(0xDD7F74), 0.20);
    for p in PARTS {
        each(p, |t, x, y| {
            let r = t.row as f32;
            let mut tone = 3.0 + mottle(k.seed, x, y) * 0.5;
            let mut warm = 0.0f32;
            match p {
                Part::Torso => {
                    tone += if t.face % 2 == 1 { -0.35 } else { 0.0 };
                    tone += if r < 2.0 { 0.55 } else { 0.0 };
                    if t.face == 0 {
                        if t.row == 1 && t.mid().abs() > 1.0 && t.mid().abs() < 5.0 {
                            tone += 0.9; // collarbones
                        }
                        if t.row == 12 && t.mid().abs() < 0.6 {
                            tone -= 1.7; // navel
                        }
                        if k.muscle > 0.55 && (8..13).contains(&t.row) {
                            if t.mid().abs() < 0.6 || (t.row % 2 == 0 && t.mid().abs() < 3.5) {
                                tone -= 0.9 * (k.muscle - 0.45);
                            }
                        }
                    }
                    if t.face == 2 && t.mid().abs() < 0.6 && t.row > 2 {
                        tone -= 0.7; // spine
                    }
                }
                Part::Leg(_) => {
                    tone += 0.25 - r * 0.025 + if t.inner() { -0.4 } else { 0.0 };
                    if (12..=14).contains(&t.row) && t.face == 0 && t.mid().abs() < 2.6 {
                        warm = 0.6;
                    }
                    if r > 23.0 {
                        warm = 0.35;
                    }
                }
                Part::Arm(_) => {
                    tone += 0.45 - r * 0.035 + if t.inner() { -0.4 } else { 0.0 };
                    if (9..=10).contains(&t.row) && t.face == 2 {
                        warm = 0.6;
                    }
                    if t.row < 2 && t.face != 2 {
                        warm = 0.2;
                    }
                }
                Part::Hand(_) => {
                    warm = if t.row > 3 { 0.65 } else { 0.25 };
                    if t.row >= 3 && t.face % 2 == 1 && t.ux % 2 == 1 {
                        tone -= 0.55; // the gaps between fingers
                    }
                }
                Part::Foot(_) => warm = if t.row >= 3 { 0.6 } else { 0.2 },
                Part::Neck => tone -= 0.8,
                Part::Head => tone += if r > 10.0 { -0.5 } else { 0.0 },
                Part::Skirt => {}
            }
            let mut col = sk.at(tone.round() as i32);
            // half-steps keep the transitions soft
            col = col.mix(sk.at((tone + 0.5).round() as i32), 0.5).mix(rosy, warm);
            if k.freckle > 0.3 && matches!(p, Part::Arm(_) | Part::Torso) && t.row < 6 && hash01(k.seed, &[x as i64, y as i64, 8]) < 0.10 * k.freckle {
                col = col.mix(Rgb::hex(0xB06A44), 0.4);
            }
            if k.age > 60.0 && hash01(k.seed, &[x as i64, y as i64, 9]) < 0.03 {
                col = col.mix(Rgb::hex(0x9A6A4C), 0.35);
            }
            c.set(x, y, col);
        });
    }
    // head ends
    for (ox, oy) in [HEAD_TOP, HEAD_BOT] {
        c.rect(ox, oy, 13, 13, sk.at(if oy == HEAD_TOP.1 && ox == HEAD_TOP.0 { 3 } else { 2 }));
    }
    swatches(c, Layer::Skin, SWATCH, &Ramp::soft(k.skin), &Ramp::soft(k.base), Rgb::hex(0xFFFFFF));

    for m in k.marks {
        super::build::mark(c, m);
    }

    // The base garment. Deliberately not a wardrobe item: nothing can remove it.
    let br = Ramp::soft(k.base);
    let (top, legs) = if !k.shape.adult { ((1, 14), 5) } else if k.shape.male { ((99, 99), 4) } else { ((3, 8), 3) };
    each(Part::Torso, |t, x, y| {
        let on_top = t.row >= top.0 && t.row < top.1;
        let strap = top.0 == 3 && t.row < 3 && t.face % 2 == 0 && (3.4..5.0).contains(&t.mid().abs());
        let low = t.row >= 14;
        if on_top || strap || low {
            let hem = t.row == top.1 - 1 || t.row == 14;
            c.set(x, y, br.at(if hem { 1 } else { 3 + (mottle(k.seed ^ 5, x, y) * 1.4).round() as i32 }));
        }
    });
    for s in [1, -1] {
        each(Part::Leg(s), |t, x, y| {
            if t.row < legs {
                c.set(x, y, br.at(if t.row == legs - 1 { 1 } else { 3 }));
            }
        });
    }
}

fn swatches(c: &mut Canvas, l: Layer, at: (i32, i32), a: &Ramp, b: &Ramp, glow: Rgb) {
    let (ox, oy) = l.at();
    let lea = Ramp::hard(Rgb::hex(0x6A4730));
    let met = Ramp::hard(Rgb::hex(0x9AA1A8));
    let cols: [(Rgb, Rgb); 16] = [
        (a.at(3), a.at(4)), (a.at(1), a.at(2)), (a.at(5), a.at(4)), (b.at(3), b.at(4)),
        (b.at(1), b.at(2)), (lea.at(3), lea.at(2)), (lea.at(1), lea.at(2)), (met.at(3), met.at(2)),
        (met.at(5), met.at(6)), (Rgb::hex(0xB79A66), Rgb::hex(0x947A4C)), (Rgb::hex(0x2B2A2E), Rgb::hex(0x38363B)), (glow, glow),
        (Rgb::hex(0xEDE9E0), Rgb::hex(0xDCD6CA)), (Rgb::hex(0x1C1B20), Rgb::hex(0x27262C)), (Rgb::hex(0x9FC4D6), Rgb::hex(0xCDE6F0)), (Rgb::hex(0xA7262B), Rgb::hex(0x8A1C22)),
    ];
    for (i, (m, n)) in cols.iter().enumerate() {
        let (x0, y0) = (ox + at.0 + (i as i32 % 8) * 8, oy + at.1 + (i as i32 / 8) * 8);
        for y in 0..8 {
            for x in 0..8 {
                let col = if hash01(i as u64, &[(x / 2) as i64, (y / 2) as i64]) < 0.35 { *n } else { *m };
                c.put(x0 + x, y0 + y, if i == Sw::Glow as usize { [col.0, col.1, col.2, GLOW] } else { col.a(255) });
            }
        }
    }
}

/// Where a cut covers the body. `None` means bare; the value is distance to an edge
/// in texels, so trims and hems know where they are.
pub fn cover(d: &Def, t: &Tx) -> Option<f32> {
    let q = &d.cut;
    let r = t.row as f32;
    match t.part {
        Part::Torso => {
            if q.front == Front::Bib && d.slot == Slot::OuterBottom {
                // overalls: a bib in front, straps over the shoulders
                if r >= 11.0 {
                    return Some(20.0 - r);
                }
                let m = t.mid().abs();
                if t.face == 0 && r >= 4.0 && m < 4.6 {
                    return Some((r - 4.0).min(4.6 - m));
                }
                if t.face % 2 == 0 && r < 11.0 && (2.9..4.6).contains(&m) && (t.face == 2 || r < 4.0) {
                    return Some(0.4);
                }
                return None;
            }
            if q.top < 0.0 || r < q.top.floor() || r >= q.hem {
                return None;
            }
            let m = t.mid().abs();
            let mut edge = q.hem - 1.0 - r;
            if t.face == 0 {
                let depth = match q.neck {
                    Neckline::Crew => 1.4 - (m / 3.2).powi(2),
                    Neckline::Vee => 3.6 - m * 1.05,
                    Neckline::Scoop => 2.6 - (m / 3.4).powi(2) * 1.4,
                    Neckline::Square => if m < 4.2 { 2.6 } else { 0.0 },
                    Neckline::Collar => 2.4 - m * 1.0,
                    Neckline::Wrap => 3.8 - (t.mid() + 0.8).abs() * 1.0,
                    Neckline::Cowl => 2.5 - m * 0.72,
                    Neckline::Strap | Neckline::Turtle | Neckline::High => 0.0,
                };
                if r < depth {
                    return None;
                }
                edge = edge.min(r - depth);
                if q.front == Front::Open && m < 2.1 {
                    return None;
                }
            }
            if q.neck == Neckline::Strap {
                let lim = if t.face == 0 { 3.0 } else if t.face == 2 { 3.6 } else { 4.0 };
                if r < lim {
                    if t.face % 2 == 0 && (3.2..5.2).contains(&m) {
                        return Some(0.3);
                    }
                    return None;
                }
                edge = edge.min(r - lim);
            }
            Some(edge)
        }
        Part::Arm(_) => {
            if d.slot == Slot::Hands {
                return if r >= q.sleeve { Some(r - q.sleeve) } else { None };
            }
            if q.sleeve < 0.0 || r >= q.sleeve { None } else { Some(q.sleeve - 1.0 - r) }
        }
        Part::Leg(_) => match d.slot {
            Slot::FeetInner | Slot::FeetOuter => if r >= q.legs { Some(r - q.legs) } else { None },
            _ => if q.legs < 0.0 || r >= q.legs { None } else { Some(q.legs - 1.0 - r) },
        },
        Part::Foot(_) => matches!(d.slot, Slot::FeetInner | Slot::FeetOuter).then_some(9.0),
        Part::Hand(_) => (d.slot == Slot::Hands).then_some(9.0),
        Part::Neck => (matches!(q.neck, Neckline::Turtle | Neckline::High) && q.top >= 0.0).then_some(3.0 - r),
        Part::Head => None,
        Part::Skirt => {
            if q.skirt < 0.0 { None } else if r < q.skirt.ceil() { Some(q.skirt.ceil() - 1.0 - r) } else { None }
        }
    }
}

struct Cloth<'a> {
    g: &'a Garment,
    d: &'static Def,
    a: Ramp,
    b: Ramp,
    seed: u64,
}

impl Cloth<'_> {
    /// Light from form and fall, in ramp steps.
    fn tone(&self, t: &Tx, x: i32, y: i32) -> f32 {
        let r = t.row as f32;
        let m = mottle(self.seed, x, y);
        let form = match t.part {
            Part::Torso => {
                let f = match t.row {
                    0..=1 => 1.0,
                    2..=4 => 0.7,
                    5..=6 => 0.1,
                    7..=8 => -0.9,
                    9..=11 => -0.4,
                    _ => -0.1,
                };
                (if t.face == 0 { f } else { f * 0.5 }) - if t.face % 2 == 1 { 0.35 } else { 0.0 }
            }
            Part::Arm(_) => 0.8 - r * 0.075 - if t.inner() { 0.6 } else { 0.0 },
            Part::Leg(_) => {
                let c = if t.face % 2 == 0 { 0.55 * (1.0 - (t.mid() / 4.0).powi(2)) } else { 0.0 };
                0.75 + c - r * 0.095 - if t.inner() { 0.5 } else { 0.0 }
            }
            Part::Skirt => {
                let fold = ((t.gx as f32 * 0.785).sin() + (t.gx as f32 * 0.39).sin()) * 0.45;
                0.5 - r * 0.04 + fold
            }
            Part::Foot(_) => 0.4 - r * 0.35,
            _ => 0.0,
        };
        let weave = match self.d.fabric {
            Fabric::Denim => if (x + y) % 3 == 0 { 0.35 } else { -0.05 },
            Fabric::Knit => (if t.gx % 2 == 0 { 0.45 } else { -0.45 }) + (if (y + (t.gx / 2)) % 4 == 0 { -0.5 } else { 0.0 }),
            Fabric::Silk => ((t.gx as f32 * 0.9 + r * 0.25).sin()) * 0.75,
            Fabric::Stretch => (if t.face % 2 == 0 && (t.mid() + 1.0).abs() < 1.0 { 0.7 } else { 0.0 }) - m * 0.6,
            Fabric::Leather | Fabric::Rubber => {
                let hi = hash01(self.seed, &[(t.gx / 3) as i64, (t.row / 4) as i64, 2]);
                if hi > 0.72 { 1.1 } else if hi < 0.2 { -0.7 } else { 0.0 }
            }
            Fabric::Mail => if (x + y) % 2 == 0 { 0.9 } else { -0.9 },
            Fabric::Plate => {
                if t.row % 5 == 0 { 1.5 } else if t.row % 5 == 4 { -1.4 } else if t.ux == 1 { 0.9 } else { 0.0 }
            }
            Fabric::Fur => (hash01(self.seed, &[x as i64, (y / 2) as i64, 6]) - 0.5) * 1.9,
            Fabric::Straw => if t.row % 2 == 0 { 0.5 } else { -0.5 },
            Fabric::Linen => if hash01(self.seed, &[(x / 3) as i64, y as i64, 4]) > 0.8 { -0.5 } else { 0.0 },
            Fabric::Carapace => if t.row % 3 == 0 { -1.6 } else { 0.4 },
            _ => 0.0,
        };
        3.0 + form + m * 0.95 + weave
    }

    /// 0 = primary, 1 = secondary, and whether the texel glows.
    fn pattern(&self, t: &Tx) -> (f32, bool) {
        let (x, r) = (t.gx, t.row);
        let h = |a: i32, b: i32, k: i64| hash01(self.seed, &[a as i64, b as i64, k]);
        match self.g.pat {
            Pattern::Solid => (0.0, false),
            Pattern::StripeH => (if r % 4 < 2 { 1.0 } else { 0.0 }, false),
            Pattern::StripeV => (if x % 3 == 0 { 0.55 } else { 0.0 }, false),
            Pattern::Plaid => {
                let (a, b) = ((x % 6) < 2, (r % 6) < 2);
                let line = x % 6 == 4 || r % 6 == 4;
                (if a && b { 0.9 } else if a || b { 0.48 } else if line { 0.2 } else { 0.0 }, false)
            }
            Pattern::Check => (if (x / 2 + r / 2) % 2 == 0 { 0.8 } else { 0.0 }, false),
            Pattern::Dots => (if (r % 4 == 1 && x % 4 == 1) || (r % 4 == 3 && x % 4 == 3) { 1.0 } else { 0.0 }, false),
            Pattern::Floral => {
                let (cx, cy) = (x.div_euclid(5), r.div_euclid(5));
                let (px, py) = (1 + (h(cx, cy, 1) * 3.0) as i32, 1 + (h(cx, cy, 2) * 3.0) as i32);
                let d = (x.rem_euclid(5) - px).abs() + (r.rem_euclid(5) - py).abs();
                (if h(cx, cy, 3) < 0.7 { if d == 0 { 0.45 } else if d == 1 { 1.0 } else { 0.0 } } else { 0.0 }, false)
            }
            Pattern::Camo => {
                let n = tile_value(self.seed, x as f32 / 3.2, r as f32 / 2.6, 64);
                (if n > 0.62 { 0.8 } else if n < 0.34 { 0.35 } else { 0.0 }, false)
            }
            Pattern::Chevron => (if (r + (x % 8 - 4).abs()) % 5 == 0 { 1.0 } else { 0.0 }, false),
            Pattern::Circuit => {
                let (cx, cy) = (x.div_euclid(5), r.div_euclid(5));
                let (lx, ly) = (x.rem_euclid(5), r.rem_euclid(5));
                let k = h(cx, cy, 1);
                let on = if k < 0.30 { lx == 2 } else if k < 0.46 { ly == 2 } else if k < 0.56 { (lx == 2 && ly >= 2) || (ly == 2 && lx >= 2) } else { false };
                (if on { 1.0 } else { 0.0 }, on)
            }
            Pattern::Brocade => {
                let (lx, ly) = (x.rem_euclid(6) - 3, r.rem_euclid(6) - 3);
                (if lx.abs() + ly.abs() == 3 { 0.75 } else if lx == 0 && ly == 0 { 1.0 } else { 0.0 }, false)
            }
            Pattern::Panel => {
                let on = match t.part {
                    Part::Torso => t.face % 2 == 1 || (t.face == 0 && t.mid().abs() > 5.4),
                    Part::Leg(_) => t.face % 2 == 1 && !t.inner() && (3..6).contains(&t.ux),
                    Part::Arm(_) => t.face % 2 == 1 && !t.inner() && t.ux == 2,
                    Part::Skirt => t.gx % 16 < 3,
                    Part::Foot(_) => t.row < 2,
                    _ => false,
                };
                (if on { 1.0 } else { 0.0 }, false)
            }
            // the pale chest of the reference shirt, with its notched lower edge
            Pattern::Yoke => (0.0, false),
            Pattern::Ribs => (if r % 2 == 0 { 0.22 } else { 0.0 }, false),
            Pattern::Quilt => (if (x + r) % 5 == 0 || (x - r).rem_euclid(5) == 0 { 0.5 } else { 0.0 }, false),
            Pattern::Hazard => {
                let bar = t.part == Part::Torso && t.face == 0 && (4..7).contains(&r) && t.mid().abs() < 5.0;
                (if bar && h(x, 0, 7) < 0.55 { 1.0 } else { 0.0 }, false)
            }
        }
    }

    fn texel(&self, t: &Tx, edge: f32, x: i32, y: i32) -> [u8; 4] {
        let mut tone = self.tone(t, x, y);
        if self.d.cut.extra.uniform() {
            // starched and ironed: it lies in little flat places, and no two of them the same way
            let h = |a: i32, b: i32, k: i64| crate::rng::hash01(self.seed ^ 0x9122, &[a as i64, b as i64, k]);
            tone = 3.2 + (tone - 3.0) * 0.40 + (h(t.gx, t.row, 1) - 0.5) * 1.3 + (h(t.gx.div_euclid(2), t.row.div_euclid(2), 2) - 0.5) * 1.1 + (h(t.gx, 0, 3) - 0.5) * 1.2;
        }
        let (k, glow) = self.pattern(t);
        if glow {
            let c = self.g.b;
            return [c.0, c.1, c.2, GLOW];
        }
        let q = self.d.cut;
        let is_top = matches!(self.d.slot, Slot::OuterTop | Slot::Jacket);
        let r = t.row as f32;
        let mut second = k;
        let mut hard: Option<Rgb> = None;

        if self.g.pat == Pattern::Yoke && t.part == Part::Torso && t.face == 0 {
            let notch = if t.mid().abs() < 1.0 { 7.0 } else if t.mid().abs() < 3.0 { 6.0 } else { 6.4 };
            if r < notch && r >= 1.0 && t.mid().abs() < 6.4 {
                // two lit blocks on a pale field, darker where the cloth turns under
                let m = t.mid().abs();
                let lit = (2..5).contains(&t.row) && (1.6..4.6).contains(&m);
                let pale = self.a.at(3).shift(if lit { 0.165 } else { 0.115 }, 0.86, 0.06);
                hard = Some(if t.row >= 6 { pale.mix(self.a.at(3), 0.35) } else { pale });
            }
        }
        // construction
        match t.part {
            Part::Torso if is_top || self.d.slot == Slot::OuterBottom => {
                let m = t.mid();
                if t.face == 0 && r > 2.0 {
                    match q.front {
                        Front::Buttons if m.abs() < 0.6 || (0.4..1.1).contains(&m) => {
                            tone -= if m > 0.4 { 1.0 } else { 0.0 };
                            if t.row % 3 == 1 && m.abs() < 0.6 && m < 0.0 {
                                hard = Some(self.b.at(5));
                            }
                        }
                        Front::Zip if m.abs() < 0.6 => hard = Some(Rgb::hex(if t.row % 2 == 0 { 0xB9BEC4 } else { 0x6E747C })),
                        Front::Laces if m.abs() < 1.6 && t.row < 7 => {
                            if m.abs() < 0.6 { tone -= 1.6 }
                            if t.row % 2 == 0 { hard = Some(self.b.at(4)) }
                        }
                        Front::Double if (m.abs() - 2.4).abs() < 0.5 && t.row % 3 == 1 => hard = Some(Rgb::hex(0xD8B863)),
                        Front::Wrap if (r - 3.0 - (m + 0.8) * 0.9).abs() < 0.8 && r < 11.0 && m > -1.0 => second = 1.0,
                        Front::Tabard if m.abs() < 2.6 => second = second.max(0.85),
                        _ => {}
                    }
                    if self.d.slot == Slot::Jacket && q.front == Front::Open && m.abs() < 3.4 && r < 8.0 {
                        tone += 1.0; // lapels
                    }
                }
                if q.front == Front::Bib && self.d.slot == Slot::OuterBottom && t.face == 0 {
                    if (6..9).contains(&t.row) && m.abs() < 2.6 {
                        tone += if t.row == 6 || m.abs() > 1.9 { -1.2 } else { 0.6 };
                    }
                    if t.row == 4 && (3.0..4.4).contains(&m.abs()) {
                        hard = Some(Rgb::hex(0xD0B05A));
                    }
                }
                if self.d.slot == Slot::OuterBottom && q.legs > 0.0 {
                    if t.face == 0 && m.abs() < 0.6 && r > 13.0 { tone -= 0.8 }
                    if t.face == 2 && r > 15.0 && (1.6..5.6).contains(&m.abs()) && r < 19.0 {
                        tone += if t.row == 16 || m.abs() > 4.8 || m.abs() < 2.2 { -0.8 } else { 0.35 };
                    }
                    if t.face == 2 && m.abs() < 0.6 { tone -= 0.8 }
                }
            }
            Part::Leg(_) if self.d.slot == Slot::OuterBottom && q.legs > 15.0 => {
                let plain = !matches!(self.d.fabric, Fabric::Stretch | Fabric::Plate | Fabric::Silk);
                if plain && t.row == 13 && t.face != 2 {
                    tone += 1.35; // knee seam
                }
                if plain && t.face % 2 == 1 && t.ux == 4 {
                    tone += if t.inner() { 0.8 } else { -0.9 };
                }
                if self.d.fabric == Fabric::Denim && t.face == 0 && (4..13).contains(&t.row) && t.mid().abs() < 2.0 {
                    tone += 0.9;
                }
                if self.d.id == "cargo" && t.face % 2 == 1 && !t.inner() && (8..13).contains(&t.row) && (2..8).contains(&t.ux) {
                    tone += if t.row == 8 || t.row == 9 { 0.9 } else { 0.3 };
                }
            }
            Part::Foot(_) => {
                if t.row >= 4 {
                    hard = Some(Rgb::hex(if self.d.form == Form::Sneaker { 0xE9E6DE } else { 0x2A282C }));
                } else if t.row == 3 && self.d.form != Form::Sandal {
                    tone += 0.9;
                }
            }
            _ => {}
        }
        // hems and cuffs
        if edge < 0.95 {
            match t.part {
                Part::Arm(_) if self.d.slot != Slot::Hands => {
                    if matches!(self.d.id, "alexshirt" | "uniform" | "maiddress" | "tshirt" | "kimono" | "haori") { second = 1.0 }
                    tone -= 0.7;
                }
                _ => tone -= 1.0,
            }
        } else if edge < 1.95 && self.d.id == "alexshirt" && matches!(t.part, Part::Arm(_)) {
            second = 1.0;
        }
        if matches!(q.front, Front::Pinny | Front::Reading | Front::Ward) {
            match (match q.front { Front::Pinny => pinny, Front::Reading => reading, _ => ward })(t, &q) {
                None => return [0; 4],
                Some(p) => { second = p.0; tone += p.1; }
            }
        }
        let step = tone.round() as i32;
        let mut c = if second > 0.0 { self.a.at(step).mix(self.b.at(step), second) } else { self.a.at(step) };
        if let Some(h) = hard {
            c = h;
        }
        self.wear(t, edge, x, y, c)
    }

    /// Dirt, fading, patches, rips and blood.
    fn wear(&self, t: &Tx, edge: f32, x: i32, y: i32, mut c: Rgb) -> [u8; 4] {
        let q = self.g.quality;
        let n = tile_value(self.seed ^ 0xD1, x as f32 / 3.5, y as f32 / 3.5, 64);
        // strain points: knees, elbows, hems, seat
        let strain = match t.part {
            Part::Leg(_) => (1.0 - ((t.row as f32 - 13.0) / 4.0).abs()).max(0.0).max(((t.row - 20) as f32 / 5.0).clamp(0.0, 1.0)),
            Part::Arm(_) => (1.0 - ((t.row as f32 - 10.0) / 3.0).abs()).max(0.0),
            Part::Torso => ((t.row - 11) as f32 / 5.0).clamp(0.0, 0.8),
            Part::Foot(_) => 0.8,
            Part::Skirt => (1.0 - edge / 6.0).max(0.0),
            _ => 0.2,
        };
        if q >= 2 {
            let amount = [0.0, 0.0, 0.18, 0.34, 0.50, 0.66][q as usize] * (0.45 + 0.75 * strain);
            if n < amount {
                c = c.mix(Rgb::hex(0x57442F), 0.28 + 0.10 * (q as f32 - 2.0));
            }
        }
        if q >= 3 {
            let [l, a, b] = c.lab();
            let f = 0.07 * (q as f32 - 2.0);
            c = Rgb::from_lab([l + f * 0.35, a * (1.0 - f * 1.6), b * (1.0 - f * 1.2)]);
            // sewn patches
            let (cx, cy) = (x.div_euclid(7), y.div_euclid(7));
            if hash01(self.seed, &[cx as i64, cy as i64, 21]) < 0.05 * (q as f32 - 1.5) {
                let (lx, ly) = (x.rem_euclid(7), y.rem_euclid(7));
                if (1..6).contains(&lx) && (1..6).contains(&ly) {
                    let rim = lx == 1 || lx == 5 || ly == 1 || ly == 5;
                    // (thread close to the colour of the cloth: a pale stitch by itself, where the
                    // rest of the patch is round a corner, looks like a hole)
                    c = if rim && (lx + ly) % 2 == 0 { c.mix(Rgb::hex(0xCBBE9E), 0.34) } else { self.b.at(2).mix(c, 0.25) };
                }
            }
        }
        if q >= 4 && !matches!(t.part, Part::Foot(_)) {
            let rip = tile_value(self.seed ^ 0x77, x as f32 / 2.4, y as f32 / 1.7, 64);
            let lim = (0.09 + 0.09 * (q as f32 - 4.0)) * (0.4 + strain);
            if rip < lim {
                return [0; 4];
            }
            if rip < lim + 0.045 {
                c = c.mix(Rgb::hex(0xD8CDB4), 0.45); // frayed thread
            }
            if edge < 2.0 && hash01(self.seed, &[t.gx as i64, 31]) > 0.45 + 0.25 * edge {
                return [0; 4]; // tattered hem
            }
        }
        if self.g.blood > 0.01 && tile_value(self.seed ^ 0xB1, x as f32 / 4.0, y as f32 / 5.0, 64) < self.g.blood * 0.8 {
            c = c.mix(Rgb::hex(0x5E0F14), 0.78);
        }
        c.a(255)
    }
}

/// Where the pinafore over a gown is: 0 the gown .. 1 the pinafore or the lace under the hem, and how much lighter. Nothing
/// where the lace has a hole in it.
fn pinny(t: &Tx, q: &Cut) -> Option<(f32, f32)> {
    let (r, m) = (t.row as f32, t.mid().abs());
    Some(match t.part {
        Part::Torso if t.face == 0 => {
            let bib = if r < 3.0 { false } else if r < 4.0 { m < 4.6 } else { m < 6.6 - 0.16 * (r - 4.0) };
            let strap = r < 4.0 && (4.4..6.4).contains(&m);
            if bib || strap { (1.0, if t.row == 3 && bib { 0.9 } else { 0.0 }) } else { (0.0, 0.0) }
        }
        Part::Skirt => {
            let lace = r - (q.skirt.ceil() - 3.0);
            if lace >= 0.0 {
                return match super::gown::lace(t.gx, lace as i32, 1) { 0 => None, 2 => Some((1.0, -1.6)), _ => Some((1.0, 0.5)) };
            }
            // it goes half the way round, and its lower corners are round
            let d = (t.gx as f32 + 0.5).min(63.5 - t.gx as f32);
            let low = q.skirt.ceil() - 3.0 - ((d - 9.5).max(0.0) / 4.6).powi(2) * 2.4;
            if d < 14.6 && r < low { (1.0, if d > 13.4 { -0.9 } else { 0.0 }) } else { (0.0, 0.0) }
        }
        _ => (0.0, 0.0),
    })
}

/// A waistcoat and a skirt of one cloth over a blouse of another: for whoever stands behind a desk with a lamp on it.
fn reading(t: &Tx, q: &Cut) -> Option<(f32, f32)> {
    let (r, m) = (t.row as f32, t.mid().abs());
    Some(match t.part {
        Part::Torso if t.face == 0 => {
            let open = 4.3 - 0.52 * r;
            if m < open { (1.0, if m < 0.6 { -0.9 } else if m > open - 1.0 { -1.6 } else { 0.0 }) } else if m < 0.6 { (0.0, -1.2) } else if m < open + 1.0 { (0.0, 0.9) } else { (0.0, 0.0) }
        }
        Part::Arm(_) => (1.0, if t.row % 5 == 4 { -0.5 } else { 0.0 }),
        Part::Skirt => {
            let low = r - (q.skirt.ceil() - 3.0);
            // knife pleats, and two rows of braid round the foot of it
            (0.0, if low >= 0.0 { [-1.9, 0.5, -1.5][(low as usize).min(2)] } else if t.gx % 4 == 3 { -1.3 } else if t.gx % 4 == 0 { 0.6 } else { 0.0 })
        }
        _ => (0.0, 0.0),
    })
}

/// A white apron from the collar to the hem, over a plain gown with short sleeves: the wards.
fn ward(t: &Tx, q: &Cut) -> Option<(f32, f32)> {
    let (r, m) = (t.row as f32, t.mid().abs());
    Some(match t.part {
        Part::Torso if t.face == 0 => if r >= 1.0 && m < 5.6 - 0.10 * r { (1.0, if m > 4.6 - 0.10 * r || t.row == 1 { -0.8 } else { 0.0 }) } else { (0.0, 0.0) },
        Part::Skirt => {
            let d = (t.gx as f32 + 0.5).min(63.5 - t.gx as f32);
            if d < 17.6 && r < q.skirt.ceil() - 2.0 { (1.0, if d > 16.4 || r + 1.0 >= q.skirt.ceil() - 2.0 { -0.9 } else { 0.0 }) } else { (0.0, if r + 1.0 >= q.skirt.ceil() { -1.0 } else { 0.0 }) }
        }
        _ => (0.0, 0.0),
    })
}

/// The sixteen dabs of the skin layer on a body that has no skin: straps and buckles are coloured from them all the same.
pub fn plain_dabs(c: &mut Canvas) {
    swatches(c, Layer::Skin, SWATCH, &Ramp::soft(Rgb::hex(0xD9D6D5)), &Ramp::soft(Rgb::hex(0x6F7785)), Rgb::hex(0xFFFFFF));
}

/// Paint one garment onto a layer.
pub fn garment(c: &mut Canvas, l: Layer, g: &Garment) {
    garment_on(c, l, g, &|_| true);
}
/// The same, but only on those parts that anything will go on.
pub fn garment_on(c: &mut Canvas, l: Layer, g: &Garment, on: &dyn Fn(Part) -> bool) {
    let d = g.def();
    let k = Cloth {
        g,
        d,
        a: if d.cut.extra.uniform() {
            // (one dye, boiled every week: it is lighter or darker and never another colour)
            Ramp::new(g.a, 0.040, 0.05)
        } else if matches!(d.fabric, Fabric::Plate | Fabric::Mail | Fabric::Leather | Fabric::Rubber | Fabric::Silk) { Ramp::hard(g.a) } else { Ramp::new(g.a, 0.052, 0.45) },
        b: if d.cut.extra.uniform() { Ramp::new(g.b, 0.046, 0.08) } else { Ramp::new(g.b, 0.052, 0.45) },
        seed: g.seed as u64 * 7919 + 13,
    };
    let (ox, oy) = l.at();
    let parts: &[Part] = match d.slot {
        Slot::OuterTop | Slot::Jacket | Slot::InnerTop => &[Part::Torso, Part::Arm(1), Part::Arm(-1), Part::Neck, Part::Skirt],
        Slot::OuterBottom | Slot::InnerBottom => &[Part::Torso, Part::Leg(1), Part::Leg(-1), Part::Skirt],
        Slot::FeetInner | Slot::FeetOuter => &[Part::Leg(1), Part::Leg(-1), Part::Foot(1), Part::Foot(-1)],
        Slot::Hands => &[Part::Arm(1), Part::Arm(-1), Part::Hand(1), Part::Hand(-1)],
        _ => &[],
    };
    for &p in parts.iter().filter(|p| on(**p)) {
        each(p, |t, x, y| {
            if let Some(e) = cover(d, &t) {
                let px = k.texel(&t, e, x, y);
                // inner wear is painted straight onto the skin, so a hole shows skin
                if px[3] > 0 || l != Layer::Skin {
                    c.put(ox + x, oy + y, px);
                }
            }
        });
    }
    // what has gone through it since
    let wet = (0.30 + g.blood * 3.0).min(1.0);
    for m in &g.torn {
        super::build::tear(c, l, &super::build::Mark { heal: 1.0 - wet, ..*m });
    }
    if l != Layer::Skin {
        let mut a = k.a;
        if g.pat == Pattern::Yoke {
            a.0[5] = g.a.shift(0.135, 0.86, 0.06);
            a.0[4] = g.a.shift(0.10, 0.88, 0.06);
        }
        swatches(c, l, SWATCH, &a, &k.b, g.b);
    }
}

/// A hat's colours, whatever else is being worn.
pub fn hat(c: &mut Canvas, g: &Garment) {
    let hard = matches!(g.def().fabric, Fabric::Plate | Fabric::Mail | Fabric::Leather | Fabric::Rubber | Fabric::Silk);
    swatches(c, Layer::Top, HAT, &if hard { Ramp::hard(g.a) } else { Ramp::new(g.a, 0.052, 0.45) }, &Ramp::new(g.b, 0.052, 0.45), g.b);
}

/// Hair strata: sunlit crown, a highlight band, then deeper and redder to the tips.
pub fn hair(c: &mut Canvas, base: Rgb, dye: Option<Rgb>, curl: f32, seed: u64) {
    let main = dye.unwrap_or(base);
    let lum = main.lab()[0];
    // Shadowed hair leans to wine, lit hair to honey: the hue moves with the value.
    let warm_dark = main.mix(Rgb::hex(0x7A2A3C), 0.42).mix(Rgb::hex(0x24141C), 0.26 + 0.22 * (1.0 - lum));
    let light = main.shift(0.055 + 0.03 * (1.0 - lum), 0.98, 0.10);
    let ramp = [
        light.mix(Rgb::hex(0xFFE6B0), 0.10), light, main.mix(light, 0.4), main.mix(warm_dark, 0.10), main.mix(warm_dark, 0.32), main.mix(warm_dark, 0.54), main.mix(warm_dark, 0.78), warm_dark,
    ];
    let (hx, hy, hw, hh) = HAIR;
    let (ox, oy) = Layer::Bottom.at();
    let col = |x: i32, v: f32, k: i64| -> Rgb {
        // wide clumps with a slow drift, the odd bright or shadowed lock
        let clump = hash01(seed, &[(x / 2) as i64, k, 1]);
        let band = if (0.16..0.26).contains(&v) { -1.25 } else { 0.0 };
        let wave = if curl > 0.5 { ((v * 26.0) + x as f32 * 0.7).sin() * 0.7 } else { 0.0 };
        // slabs of light and shade a few texels wide, not a smooth gradient
        let slab = tile_value(seed ^ 0x51, x as f32 / 4.5, v * 9.0, 64);
        let i = v * 7.4 + 0.35 + band + (clump - 0.5) * 1.7 + (slab - 0.5) * 2.4 + wave;
        let i = i.clamp(0.0, 7.0);
        let (a, b) = (i.floor() as usize, (i.ceil() as usize).min(7));
        ramp[a].mix(ramp[b], if i.fract() > 0.5 { 0.5 } else { 0.0 })
    };
    for y in 0..hh {
        for x in 0..hw {
            let v = (y / 2 * 2) as f32 / hh as f32;
            c.set(ox + hx + x, oy + hy + y, col(x, v, (y / 5) as i64));
        }
    }
    // the cap hugging the skull uses the head layout, with a ragged lower edge
    each(Part::Head, |t, x, y| {
        let v = t.row as f32 / 13.0 * 0.62 + 0.10;
        let rag = (hash01(seed, &[(t.gx / 2) as i64, 41]) * 2.4) as i32;
        let limit = match t.face {
            0 => {
                // widow's peak: hair comes lower at the temples
                let m = t.mid().abs();
                if m > 4.8 { 7 + rag } else if m > 3.0 { 3 + rag } else { 2 + rag / 2 }
            }
            2 => 13,
            _ => {
                // sideburn at the front, full coverage behind the ear
                let front = if t.face == 1 { t.ux } else { t.fw - 1 - t.ux };
                if front < 3 { 9 + rag } else if front < 5 { 10 + rag } else { 13 }
            }
        };
        if t.row < limit {
            c.set(ox + x, oy + y, col(t.gx, v, (t.row / 4) as i64));
        } else {
            c.put(ox + x, oy + y, [0; 4]);
        }
    });
    for y in 0..13 {
        for x in 0..13 {
            c.set(ox + HEAD_TOP.0 + x, oy + HEAD_TOP.1 + y, col(x, 0.03 + 0.10 * hash01(seed, &[(x / 3) as i64, (y / 3) as i64, 2]), 9));
            c.set(ox + HEAD_BOT.0 + x, oy + HEAD_BOT.1 + y, warm_dark);
        }
    }
}
