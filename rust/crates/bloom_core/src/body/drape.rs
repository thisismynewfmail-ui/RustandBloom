//! The cut of whatever hangs from the hips: a skirt, the skirts of a coat, a robe, a cape.
//!
//! However many such garments somebody has on, they move as one piece of cloth: a net of `COLS`
//! by `ROWS` knots (`anim::cloth`) as long as the longest of them. Each garment's mesh is tied
//! to that net by where it lies on it, so that what is worn over something stays over it.

use super::shape::Shape;
use super::skeleton::B;
use super::wardrobe::{Extra, Garment, Slot};
use glam::Vec3;
use std::f32::consts::TAU;

/// Knots round the net, clockwise from the front.
pub const COLS: usize = 12;
/// Knots down it, below the row that is sewn to the hips.
pub const ROWS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drape {
    /// the row of the torso it is sewn to
    pub from: f32,
    /// how far down it goes, in rows of a leg
    pub len: f32,
    /// 0 straight .. 1 a full circle
    pub flare: f32,
    /// 0 silk .. 1 felt: how much of its cut it keeps against its own weight
    pub stiff: f32,
    /// how thick whatever is worn beneath it is, over the thighs and over the shins (texels of a
    /// body of the usual size)
    pub under: [f32; 2],
    /// cut like a bell: out over the hips in one long curve, and straight down at the end of it
    pub bell: bool,
}

impl Default for Drape {
    fn default() -> Self {
        Drape { from: 14.0, len: 12.0, flare: 0.2, stiff: 0.4, under: [0.0; 2], bell: false }
    }
}

/// A garment cut across: how high, how far out it is to either side, in front and behind, and
/// how round (0.4 nearly a box .. 1 an ellipse).
pub struct Ring {
    pub y: f32,
    pub wide: f32,
    pub fore: f32,
    pub back: f32,
    pub round: f32,
}

/// A row of a leg, in texels: what lengths of cloth are counted in.
pub fn row(s: &Shape) -> f32 {
    (s.hip - s.ankle) / 25.0
}

impl Drape {
    /// What hangs from somebody's clothes, if anything does. `worn` is what can be seen on a slot.
    pub fn of<'a>(worn: impl Fn(Slot) -> Option<&'a Garment>, s: &Shape) -> Option<Drape> {
        let mut out: Option<Drape> = None;
        let under = Drape::beneath(&worn);
        for slot in [Slot::OuterTop, Slot::OuterBottom, Slot::Jacket] {
            let Some(g) = worn(slot) else { continue };
            let q = g.def().cut;
            let d = if q.skirt > 0.0 {
                Drape { from: q.hem.min(14.0), len: q.skirt, flare: q.flare, stiff: g.def().fabric.body(), under, bell: q.extra.uniform() }
            } else if q.extra == Extra::Cape {
                Drape { from: 13.0, len: ((s.torso(13.0).y - s.knee + 4.0 * s.s) / row(s)).max(6.0), flare: 0.3, stiff: g.def().fabric.body(), under, bell: false }
            } else {
                continue;
            };
            out = Some(match out {
                None => d,
                Some(a) => {
                    // one net for all of it: from the highest seam to the lowest hem
                    let foot = |d: &Drape| s.torso(d.from).y - d.len * row(s);
                    let from = a.from.min(d.from);
                    let low = foot(&a).min(foot(&d));
                    let long = if foot(&d) < foot(&a) { &d } else { &a };
                    Drape { from, len: (s.torso(from).y - low) / row(s), flare: long.flare, stiff: a.stiff.max(d.stiff), under, bell: long.bell }
                }
            });
        }
        out
    }

    /// Trousers and boots under it.
    fn beneath<'a>(worn: &impl Fn(Slot) -> Option<&'a Garment>) -> [f32; 2] {
        let mut out = [0.0f32; 2];
        if let Some(q) = worn(Slot::OuterBottom).map(|g| g.def().cut).filter(|q| q.legs > 6.0) {
            out = [0.30 + q.ease * 0.75, if q.legs > 14.0 { 0.30 + q.ease * 0.95 + q.flare * 1.2 } else { 0.0 }];
        }
        if worn(Slot::FeetOuter).is_some_and(|g| g.def().cut.legs < 22.0) {
            out[1] = out[1].max(0.75);
        }
        out
    }

    /// How long a step it lets them take: 1 is as long as they like. Nobody strides in a
    /// kimono.
    pub fn stride(&self) -> f32 {
        let tight = (self.len - 7.0).max(0.0) / 9.0 * (1.0 - self.flare / 0.40).max(0.0);
        1.0 - 0.30 * tight.min(1.0)
    }

    /// How far out it is cut at `r` rows down, with `t` texels of cloth on top of the body.
    pub fn ring(&self, s: &Shape, r: f32, t: f32) -> Ring {
        let k = s.s;
        let a = s.torso(self.from);
        // over the widest of the hips, and from there as it was cut
        let hips = s.torso(17.5);
        let v = (r / self.len.max(1.0)).clamp(0.0, 1.0);
        if self.bell {
            // in one long curve from the waist to the hem, clear of the hips on its way over them; and at the hem there is nearly
            // as much of it in front and behind as there is at the sides
            let fall = 1.0 - (1.0 - v).powf(1.9);
            let (on, out) = (s.torso((self.from + r).min(18.0)), t + 0.45 * k + self.flare * 0.34 * k * self.len);
            let go = |a: f32, on: f32, hem: f32| (a + t + (hem - a - t) * fall).max(if self.from + r < 18.0 { on + t + 0.10 * k } else { 0.0 });
            let deep = |h: f32| h + (hips.hw - h).max(0.0) * 0.86 + out;
            return Ring { y: a.y - r * row(s), wide: go(a.hw, on.hw, hips.hw + out), fore: go(a.hf, on.hf, deep(hips.hf)), back: go(a.hb, on.hb, deep(hips.hb)), round: 0.46 + 0.34 * (v / 0.6).min(1.0) };
        }
        let e = (r / 4.5).min(1.0);
        // (whoever was born, and not cast, wears them as wide as they were ever cut: the longer it is, the more of it there is at the hem)
        let full = if s.born.is_some() { 1.0 + (0.15 + 0.75 * ((self.len - 9.0) / 12.0).clamp(0.0, 1.0)) * ((self.flare - 0.2) / 0.3).clamp(0.0, 1.0) } else { 1.0 };
        let open = self.flare * 0.34 * k * r * full;
        let to = |a: f32, h: f32| a + (h.max(a) - a) * e + t + open + 0.45 * k * e;
        Ring {
            y: a.y - r * row(s),
            wide: to(a.hw, hips.hw),
            fore: to(a.hf, hips.hf),
            back: to(a.hb, hips.hb),
            // square like the hips where it lies on them, rounder the wider it swings
            round: 0.40 + 0.20 * (open / (3.0 * k)).min(1.0),
        }
    }

    /// How well something at a height is hidden by it: 0 it may be seen .. 1 it cannot be. What
    /// is hidden can be a little slimmer than it is, and then never shows through.
    pub fn hides(&self, s: &Shape, y: f32) -> f32 {
        let t = (s.torso(self.from).y - y) / (self.len * row(s));
        let ramp = |a: f32, b: f32| ((t - a) / (b - a)).clamp(0.0, 1.0);
        ramp(0.04, 0.12) * ramp(0.80, 0.62)
    }

    /// A point on that ring, `f` of the way round it clockwise from the front.
    pub fn at(q: &Ring, f: f32) -> Vec3 {
        let (x, z) = ((f * TAU).sin(), -(f * TAU).cos());
        let p = |v: f32| v.signum() * v.abs().powf(q.round);
        Vec3::new(p(x) * q.wide, q.y, p(z) * if z < 0.0 { q.fore } else { q.back })
    }

    /// How far round it is to a point `x` texels from the middle of the front (or, `back`, of the
    /// back).
    pub fn round(q: &Ring, x: f32, back: bool) -> f32 {
        let a = (x.abs() / q.wide).min(1.0).powf(1.0 / q.round).asin().copysign(x) / TAU;
        if back { 0.5 - a } else { a }
    }

    /// Where a knot is when nothing pulls at it. Row nought is the seam.
    pub fn knot(&self, s: &Shape, col: usize, row: usize) -> Vec3 {
        Drape::at(&self.ring(s, self.len * row as f32 / ROWS as f32, 0.4 * s.s), col as f32 / COLS as f32)
    }

    /// Which knots carry a point: how much of it belongs to the seam, and the four round it.
    /// `f` is how far round it is, `y` how high at rest.
    pub fn carry(&self, s: &Shape, f: f32, y: f32) -> (f32, [(B, f32); 4]) {
        let v = ((s.torso(self.from).y - y) / (self.len * self::row(s)) * ROWS as f32).clamp(0.0, ROWS as f32);
        let c = f.rem_euclid(1.0) * COLS as f32;
        let (c0, cf) = (c as usize % COLS, c.fract());
        let c1 = (c0 + 1) % COLS;
        let up = (v.ceil() as usize).clamp(1, ROWS);
        let t = v - (up - 1) as f32;
        let b = |c: usize, r: usize| if r == 0 { B::Pelvis } else { B::knot(c, r) };
        let seam = if up == 1 { 1.0 - t } else { 0.0 };
        (seam, [(b(c0, up - 1), (1.0 - cf) * (1.0 - t)), (b(c1, up - 1), cf * (1.0 - t)), (b(c0, up), (1.0 - cf) * t), (b(c1, up), cf * t)])
    }
}
