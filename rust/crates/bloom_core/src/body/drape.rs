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
    /// How long something hangs on them that is cut so many rows long and sewn on there. (A trunk that was born is shorter than the ones that were cast, for its legs: so it goes by how
    /// far down a leg the hem is to be, and what is long goes down to the ankles.)
    pub fn long(s: &Shape, from: f32, skirt: f32) -> f32 {
        if s.born.is_none() { return skirt; }
        let down = ((skirt - (20.0 - from) * 0.84) / 25.0 * 1.3 + 0.13).clamp(0.06, 0.955);
        ((s.torso(from).y - s.hip + down * (s.hip - s.ankle)) / row(s)).max(2.0)
    }
    /// What hangs from somebody's clothes, if anything does. `worn` is what can be seen on a slot.
    pub fn of<'a>(worn: impl Fn(Slot) -> Option<&'a Garment>, s: &Shape) -> Option<Drape> {
        let mut out: Option<Drape> = None;
        let under = Drape::beneath(&worn);
        for slot in [Slot::OuterTop, Slot::OuterBottom, Slot::Jacket] {
            let Some(g) = worn(slot) else { continue };
            let q = g.def().cut;
            let d = if q.skirt > 0.0 {
                Drape { from: q.hem.min(14.0), len: Drape::long(s, q.hem.min(14.0), q.skirt), flare: q.flare, stiff: g.def().fabric.body(), under, bell: q.extra.uniform() }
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

    /// How far a ring as round as that reaches at its corners, as a share of what it does at its sides, when it is drawn with as many knots as there are.
    fn corner(round: f32) -> f32 {
        (0.5f32.powf(round) + 0.866_025_4f32.powf(round)) * 0.5
    }
    /// Half as wide as whoever was born is at a height, and how far they go forward and back there: trunk, or both thighs together.
    fn body_at(s: &Shape, y: f32) -> [f32; 3] {
        let (top, end) = (s.shoulder, s.torso(20.0).y);
        if y > end {
            let q = s.torso((top - y) / (top - end) * 20.0);
            return [q.hw, q.hf, q.hb];
        }
        // (down to the knee; and what is under that is under it anyway)
        let from = s.leg(1.0, 0.0).y;
        let q = s.leg(1.0, ((from - y) / (from - s.knee).max(1e-3) * 12.5).clamp(0.0, 12.5));
        [q.cx + q.hw, q.hf, q.hb]
    }

    /// How far out it is cut at `r` rows down, with `t` texels of cloth on top of the body.
    pub fn ring(&self, s: &Shape, r: f32, t: f32) -> Ring {
        let k = s.s;
        let a = s.torso(self.from);
        // over the widest of the hips, and from there as it was cut
        let hips = s.torso(17.5);
        let v = (r / self.len.max(1.0)).clamp(0.0, 1.0);
        let y = a.y - r * row(s);
        // (whoever was born is square at the hips, and it goes round their corners, and not through them)
        // (and whoever is smooth, `real`, is as round as it is)
        let soft = s.smooth();
        let over = |round: f32| if soft { Drape::body_at(s, y).map(|v| (v + t + 0.12 * k) * 1.05) } else if s.born.is_some() { Drape::body_at(s, y).map(|v| (v + t + 0.12 * k) / Drape::corner(round)) } else { [0.0; 3] };
        if self.bell {
            // in one long curve from the waist to the hem, clear of the hips on its way over them; and at the hem there is nearly
            // as much of it in front and behind as there is at the sides
            let fall = 1.0 - (1.0 - v).powf(1.9);
            let (on, out) = (s.torso((self.from + r).min(18.0)), t + 0.45 * k + self.flare * 0.34 * k * self.len);
            let go = |a: f32, on: f32, hem: f32| (a + t + (hem - a - t) * fall).max(if self.from + r < 18.0 { on + t + 0.10 * k } else { 0.0 });
            let deep = |h: f32| h + (hips.hw - h).max(0.0) * 0.86 + out;
            let round = if soft { 0.83 + 0.14 * (v / 0.6).min(1.0) } else if s.born.is_some() { 0.18 + 0.52 * (v / 0.6).min(1.0) } else { 0.46 + 0.34 * (v / 0.6).min(1.0) };
            let q = over(round);
            return Ring { y, wide: go(a.hw, on.hw, hips.hw + out).max(q[0]), fore: go(a.hf, on.hf, deep(hips.hf)).max(q[1]), back: go(a.hb, on.hb, deep(hips.hb)).max(q[2]), round };
        }
        let e = (r / 4.5).min(1.0);
        // (whoever was born, and not cast, wears them as wide as they were ever cut: the longer it is, the more of it there is at the hem)
        let full = if s.born.is_some() { 1.0 + (0.15 + 0.75 * ((self.len - 9.0) / 12.0).clamp(0.0, 1.0)) * ((self.flare - 0.2) / 0.3).clamp(0.0, 1.0) } else { 1.0 };
        // (over a smooth hip it falls: out from there as far as it is cut, and then more and more straight down)
        let open = if soft { self.flare * 0.34 * k * self.len * (1.0 - (1.0 - v * 0.82).powf(1.5)) * (0.62 + 0.10 * (full - 1.0)) } else { self.flare * 0.34 * k * r * full };
        // square like the hips where it lies on them, rounder the wider it swings
        let swings = (open / (3.0 * k)).min(1.0);
        let round = if soft { 0.83 + 0.14 * swings } else if s.born.is_some() { 0.16 + 0.44 * swings } else { 0.40 + 0.20 * swings };
        // (and over whatever there is of them at that height: it lies on the hips on its way down)
        let on = over(round);
        // (over a smooth hip what is cut straight lies as close as it is cut)
        let room = if soft { 0.45 * k * (self.flare / 0.3).min(1.0) } else { 0.45 * k };
        let to = |a: f32, h: f32, on: f32| (a + (h.max(a) - a) * e + t + open + room * e).max(on);
        Ring { y, wide: to(a.hw, hips.hw, on[0]), fore: to(a.hf, hips.hf, on[1]), back: to(a.hb, hips.hb, on[2]), round }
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
