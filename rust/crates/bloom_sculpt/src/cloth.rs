//! Cloth over a body: the few tools everything that is worn is cut with.
//!
//! A piece of cloth is the skin once more, a little further out, between an upper edge and a lower one that may go wherever they like on their way round; and it has a thickness, which one
//! sees along its edges. What it does between them, folds, a seam, a pocket, is told place by place: how far out it lies there, and what colour it has.

use crate::body::*;
use crate::bones::way;
use crate::head::Fine;
use crate::math::*;
use crate::mesh::*;
use crate::paint::*;
use crate::skin;
use glam::{Vec2, Vec3};

/// The colour of something that lies close on a body, where it is so deep in the shade (`Body::shade`).
pub fn close(c: Hue, d: f32) -> Hue {
    if d < 0.01 { c } else { tone(c, -0.62 * d.min(1.0)) }
}
/// Something that changes slowly from place to place on a trunk, worked out at a few of them and read off in between: for whatever has to be known for every dot of a picture.
pub struct Slow { hi: f32, step: f32, rows: usize, v: Vec<f32> }
impl Slow {
    const ROUND: usize = 120;
    /// From a height down to another, all the way round.
    pub fn new(b: &Body, hi: f32, lo: f32, f: impl Fn(f32, f32) -> f32) -> Slow {
        let step = 0.9 * b.b.k.max(0.3);
        let rows = ((hi - lo) / step).ceil().max(1.0) as usize + 1;
        let mut v = Vec::with_capacity((rows + 1) * Slow::ROUND);
        for i in 0..=rows { for j in 0..Slow::ROUND { v.push(f(j as f32 / Slow::ROUND as f32 * TAU - PI, hi - i as f32 * step)); } }
        Slow { hi, step, rows, v }
    }
    pub fn at(&self, a: f32, y: f32) -> f32 {
        let u = (a + PI) / TAU * Slow::ROUND as f32;
        let v = ((self.hi - y) / self.step).clamp(0.0, self.rows as f32 - 1e-3);
        let (i, j) = (v as usize, u.floor());
        let (fv, fu) = (v - i as f32, u - j);
        let j = (j as i32).rem_euclid(Slow::ROUND as i32) as usize;
        let k = (j + 1) % Slow::ROUND;
        let r = &self.v[i * Slow::ROUND..];
        lerp(lerp(r[j], r[k], fu), lerp(r[Slow::ROUND + j], r[Slow::ROUND + k], fu), fv)
    }
}

pub type Line<'a> = &'a dyn Fn(f32) -> f32;
pub type Lay<'a> = &'a dyn Fn(f32, f32) -> f32;
/// Where on its picture a place is, and how much light gets there: told how far round and how high (or along), and the place itself.
pub type At<'a> = &'a dyn Fn(f32, f32, Vec3) -> (Vec2, Vec3);

/// A piece round the trunk. `from`, `to`: which part of the way round, radians from straight before, their right above nought; it goes from `from` to `to` as one sees it from outside, from
/// the left to the right, so the first is the larger.
#[derive(Clone, Copy)]
pub struct Round<'a> {
    pub from: f32,
    pub to: f32,
    pub top: Line<'a>,
    pub low: Line<'a>,
    pub off: Lay<'a>,
    pub fit: Fit,
    pub edge: Edge,
    /// is there an arm in it, that covers what is under its root?
    pub arms: bool,
    /// how finely: one is as fine as a shirt
    pub fine: f32,
}
pub const AROUND: Round = Round { from: PI, to: -PI, top: &|_| 0.0, low: &|_| 0.0, off: &|_, _| 0.0, fit: CLOSE, edge: RAW, arms: false, fine: 1.0 };

pub fn round(m: &mut Mesh, b: &Body, f: Fine, mk: Make, r: &Round, at: At) -> u32 {
    let k = b.b.k;
    let share = ((r.from - r.to).abs() / TAU).min(1.0);
    let n = ((f.n(72, 32) as f32 * r.fine * share).round() as usize).max(3);
    // (rows as many as the longest of it wants)
    let (mut hi, mut lo) = (f32::MIN, f32::MAX);
    for i in 0..=24 { let a = near_front(lerp(r.from, r.to, i as f32 / 24.0)); hi = hi.max((r.top)(a)); lo = lo.min((r.low)(a)); }
    let rows = ((((hi - lo) / k / 52.0 * f.n(58, 24) as f32) * r.fine).ceil() as usize).clamp(3, 80);
    let share = spaced_share(hi, lo, rows, b);
    m.cloth(rows, n + 1, mk, r.edge, |i, j| {
        let a = near_front(lerp(r.from, r.to, j as f32 / n as f32));
        let y = lerp((r.top)(a), (r.low)(a), share[i]);
        let base = b.trunk(a, y, r.fit);
        let mut off = (r.off)(a, y);
        if r.arms { off -= b.sunk(base, y, a) * k; }
        let p = base + b.trunk_way(a, y, r.fit) * off;
        let (uv, c) = at(a, y, p);
        (p, uv, b.trunk_hold(base), c)
    })
}
/// The same way round, counted from straight before by the nearer side.
pub fn near_front(a: f32) -> f32 {
    if a > PI + 1e-4 { a - TAU } else if a < -PI - 1e-4 { a + TAU } else { a }
}
fn spaced_share(hi: f32, lo: f32, n: usize, b: &Body) -> Vec<f32> {
    skin::spaced(hi, lo, n, &|y| skin::even(b, y)).iter().map(|y| (hi - y) / (hi - lo).max(1e-4)).collect()
}

/// The picture of a piece round the trunk: as wide as that is on the whole, from a height down to another. It is unrolled from behind by their right side.
#[derive(Clone, Copy, Debug)]
pub struct Roll {
    pub p: Patch,
    pub hi: f32,
    wide: f32,
    from: f32,
}
impl Roll {
    pub fn new(s: &mut Sheet, b: &Body, hi: f32, lo: f32, fine: f32) -> Roll {
        Roll::part(s, b, [PI, -PI], hi, lo, fine)
    }
    /// Of a piece that goes only part of the way round: from one side of it to the other, as one sees it from outside.
    pub fn part(s: &mut Sheet, b: &Body, span: [f32; 2], hi: f32, lo: f32, fine: f32) -> Roll {
        let wide = 6.6 * b.b.chest.max(b.b.hip * 0.82);
        let share = ((span[0] - span[1]) / TAU).min(1.0);
        Roll { p: s.finer(wide * share, (hi - lo).max(1.0), fine), hi, wide, from: span[0] }
    }
    pub fn uv(&self, a: f32, y: f32) -> Vec2 {
        let mut u = self.from - a;
        if u > TAU + 1e-3 { u -= TAU; } else if u < -1e-3 { u += TAU; }
        self.p.uv((u / TAU * self.wide).clamp(0.0, self.p.wide), (self.hi - y).clamp(0.0, self.p.high))
    }
    /// Paint it: told how far round, how high, and how large a dot is, centimetres.
    pub fn fill(&self, s: &mut Sheet, f: impl Fn(f32, f32) -> Hue) {
        s.fill(&self.p, |x, y| f(near_front(self.from - x / self.wide * TAU), self.hi - y));
    }
    pub fn dot(&self) -> f32 {
        self.p.dot()
    }
}

/// A band of something round the trunk: a belt, a hem, a waistband. From one height to another, so far out and so thick.
#[allow(clippy::too_many_arguments)]
pub fn band(m: &mut Mesh, b: &Body, f: Fine, mk: Make, hi: Line, lo: Line, fit: Fit, off: Lay, thick: f32, uv: &dyn Fn(f32, f32) -> Vec2, tone: Hue) {
    // a flat band with round edges: in at the top, out, and in again below
    const CUT: [(f32, f32); 6] = [(0.0, 0.0), (0.02, 0.72), (0.14, 1.0), (0.86, 1.0), (0.98, 0.72), (1.0, 0.0)];
    let n = f.n(64, 30);
    m.grid(CUT.len(), n + 1, mk, |i, j| {
        let a = lerp(PI, -PI, j as f32 / n as f32);
        let (v, o) = CUT[i];
        let y = lerp(hi(a), lo(a), v);
        let p = b.trunk_off(a, y, fit, off(a, y) + thick * o);
        (p, uv(a, v), b.trunk_hold(p), tone * if i == 0 || i == 5 { 0.8 } else { 1.0 })
    });
}
/// And round a limb: an arm (`true`) from so far along to so far, or a leg from a height to another.
#[allow(clippy::too_many_arguments)]
pub fn ring(m: &mut Mesh, b: &Body, f: Fine, mk: Make, arm: bool, side: usize, from: f32, to: f32, off: &dyn Fn(f32, f32) -> f32, thick: f32, uv: &dyn Fn(f32, f32) -> Vec2, tone: Hue) {
    const CUT: [(f32, f32); 6] = [(0.0, 0.0), (0.03, 0.72), (0.14, 1.0), (0.86, 1.0), (0.97, 0.72), (1.0, 0.0)];
    let n = f.n(34, 16);
    m.grid(CUT.len(), n + 1, mk, |i, j| {
        let (v, o) = CUT[i];
        let t = j as f32 / n as f32;
        let s = lerp(from, to, v);
        let sh = tone * if i == 0 || i == 5 { 0.8 } else { 1.0 };
        if arm {
            let a = (j % n) as f32 / n as f32 * TAU * if side == 1 { 1.0 } else { -1.0 } + PI;
            let q = b.arm_t(s);
            let p = b.arm(side, a, q, CLOSE, off(a, s) + thick * o);
            (p, uv(t, v), b.arm_hold(side, a, q, p), sh)
        } else {
            let u = if side == 1 { 1.0 - t } else { t };
            let p = b.leg(side, u, s, CLOSE, off(u, s) + thick * o);
            (p, uv(t, v), b.leg_hold(side, p), sh)
        }
    });
}

/// The layer that everybody has on next to their skin, cut like what one runs in. It is no garment: nothing takes it off, and nobody is ever made without it. A woman has a close top and
/// shorts, a man shorts, and whoever is not grown up a vest and shorts.
pub fn under_layer(m: &mut Mesh, s: &mut Sheet, b: &Body, f: Fine, c: Hue, seen: &Under) {
    let k = b.b.k;
    let mk = m.make(Stuff::Silk, 0.8);
    let e = Edge { thick: 0.16 * k, deep: 0.5 * k, on: [true, true, false, false] };
    // (bound with something paler, the sides of it darker, and everything sewn flat)
    let (seam, pale, dark) = (tone(c, -0.42), tone(c, 0.52), tone(c, -0.26));
    let grown = b.b.grow >= 1.0;
    let fit = Fit { over: 0.80, hang: 0.30 };
    if seen.top && (b.b.fem > 0.0 || !grown) {
        let low = |a: f32| if grown { b.bust_y - 8.4 * k + 0.9 * k * ease(0.2, -0.9, a.cos()) } else { b.bust_y - 24.0 * k };
        let strap = b.b.shoulder * 0.46;
        let high = |a: f32| {
            // scooped before, higher where the straps begin, cut out round the arms, and straight behind
            let (x, front) = (b.trunk(a, b.bust_y + 8.0 * k, SKIN).x.abs(), a.cos());
            let scoop = if front > 0.0 { 6.2 } else { 6.8 };
            b.bust_y + (scoop + 3.0 * bell((x - strap) / (2.3 * k)) - 1.5 * ease(strap + 1.6 * k, b.b.chest, x) - 1.2 * bell(x / (3.4 * k)) * (front > 0.0) as i32 as f32) * k
        };
        let r = Roll::new(s, b, b.bust_y + 11.0 * k, b.bust_y - if grown { 9.5 } else { 25.0 } * k, 1.0);
        let d = r.dot();
        let dim = Slow::new(b, b.bust_y + 11.0 * k, b.bust_y - 25.0 * k, |a, y| b.shade(a, y));
        r.fill(s, |a, y| {
            let x = (a.abs() - PI * 0.5) * 12.0 * k;
            let mut q = c;
            // the sides
            let side = stroke(x - 0.6 * k * ((y - b.bust_y) / (6.0 * k)).sin(), 5.4 * k, d + 0.05);
            q = Wash(dark, side).on(q);
            q = Wash(seam, 0.7 * stroke(x.abs() - 2.7 * k - 0.6 * k * ((y - b.bust_y) / (6.0 * k)).sin() * x.signum(), 0.09, 0.08 + d)).on(q);
            // the band under it, and how it is bound above
            let (v, w) = (y - low(a), high(a) - y);
            q = Wash(dark, 1.0 - ease(1.9 * k, 2.0 * k + d, v)).on(q);
            q = Wash(seam, 0.7 * stroke(v - 2.0 * k, 0.10, 0.08 + d)).on(q);
            q = Wash(pale, stroke(v - 1.0 * k, 0.34 * k, 0.06 + d)).on(q);
            q = Wash(pale, 1.0 - ease(0.42 * k, 0.50 * k + d, w)).on(q);
            close(Wash(seam, 0.6 * stroke(w - 0.62 * k, 0.09, 0.08 + d)).on(q), dim.at(a, y))
        });
        round(m, b, f, mk, &Round { top: &high, low: &low, off: &|a, y| 0.22 * k + 0.10 * k * bell((y - low(a) - 1.0 * k) / (0.9 * k)), fit, edge: e, fine: 0.95, ..AROUND }, &|a, y, _| (r.uv(a, y), Vec3::ONE));
        // the straps, over the shoulders, on what they lie on
        let st = s.finer(3.0, 1.2, 1.4);
        s.fill(&st, |x, _| { let w = 1.5 - (x - 1.5).abs(); Wash(seam, 0.6 * stroke(w - 0.52, 0.07, 0.10)).on(Wash(pale, 1.0 - ease(0.34, 0.44, w)).on(c)) });
        for side in 0..2 {
            let w = way(side);
            // (its ends go in under the edge they are sewn to)
            let p: Vec<Vec3> = b.over(side, [strap, strap * 0.97, strap], b.bust_y + 5.0 * k, b.bust_y + 5.4 * k, fit, 0.20 * k).into_iter().map(|q| q - b.lies(q, w) * (0.42 * k * ease(b.bust_y + 9.4 * k, b.bust_y + 7.8 * k, q.y))).collect();
            let mk = m.make(Stuff::Silk, 0.7);
            ribbon(m, &p, f.n(34, 14), &|t| (2.5 + 0.9 * (1.0 - (t * PI).sin())) * k, 0.16 * k, mk, &|_, u| st.share(u, 0.5), &|q| b.trunk_hold(q), &|q| b.lies(q, w));
        }
    }
    if seen.low {
        let waist = |a: f32| lerp(b.hip_y, b.b.waist_y, 0.58) - 0.9 * k * ease(0.0, 1.0, a.cos());
        let r = Roll::new(s, b, b.b.waist_y, b.split - 1.0 * k, 1.0);
        let d = r.dot();
        let dim = Slow::new(b, b.b.waist_y, b.split - 1.0 * k, |a, y| b.shade(a, y));
        // (down to where a leg's own picture begins it is the same: the panels at the sides)
        let panel = |x: f32| x.abs() - 2.5 * k;
        r.fill(s, |a, y| {
            let x = (a.abs() - PI * 0.5) * 15.5 * k;
            let mut q = Wash(dark, 1.0 - ease(0.0, d + 0.05, panel(x))).on(c);
            q = Wash(seam, 0.7 * stroke(panel(x), 0.09, 0.08 + d)).on(q);
            let v = waist(a) - y;
            q = Wash(dark, 1.0 - ease(2.4 * k, 2.5 * k + d, v)).on(q);
            q = Wash(seam, 0.7 * stroke(v - 2.5 * k, 0.10, 0.08 + d)).on(q);
            q = Wash(pale, stroke(v - 1.25 * k, 0.40 * k, 0.06 + d)).on(q);
            q = Wash(seam, 0.45 * stroke(a * 8.0 * k, 0.09, 0.08 + d) * ease(2.5 * k, 2.8 * k, v)).on(q);
            close(Wash(seam, 0.6 * stroke((PI - a.abs()) * 9.0 * k, 0.10, 0.08 + d) * ease(2.5 * k, 2.8 * k, v)).on(q), dim.at(a, y))
        });
        // (it lies close, and goes in where whoever wears it does)
        let fit = Fit { over: 0.30, hang: 0.0 };
        let off = |a: f32, y: f32| 0.24 * k + 0.10 * k * bell((y - waist(a) + 1.2 * k) / (1.1 * k));
        round(m, b, f, mk, &Round { top: &waist, low: &|_| b.split, off: &off, fit, edge: Edge { on: [true, false, false, false], ..e }, fine: 0.95, ..AROUND }, &|a, y, _| (r.uv(a, y), Vec3::ONE));
        skin::floor(m, b, mk, s.plain(c), fit, 0.24 * k, f.n(64, 28));
        // the legs of it: longer inside than outside
        let out = |u: f32| ((u / SHARE - 0.5) * PI).cos().max(0.0) * (u < SHARE) as i32 as f32;
        let short = if grown && b.b.fem > 0.0 { 5.6 } else { 11.0 } * k;
        let end = |u: f32| b.split - short + 2.6 * k * out(u);
        let wide = 46.0 * k;
        let p = s.finer(wide, short + 0.4, 0.9);
        s.fill(&p, |x, y| {
            let u = x / wide;
            let z = (u - SHARE * 0.5) / (SHARE * 0.5) * PI * 0.5 * 14.5 * k;
            let mut q = Wash(dark, if u < SHARE { 1.0 - ease(0.0, d + 0.05, panel(z)) } else { 0.0 }).on(c);
            if u < SHARE { q = Wash(seam, 0.7 * stroke(panel(z), 0.09, 0.08 + d)).on(q); }
            let v = b.split - y - end(u);
            q = Wash(pale, 1.0 - ease(0.44 * k, 0.52 * k + d, v)).on(q);
            close(Wash(seam, 0.6 * stroke(v - 0.66 * k, 0.09, 0.08 + d)).on(q), b.leg_shade(u, b.split - y))
        });
        for side in 0..2 {
            skin::leg(m, b, side, f, mk, fit, &|u, y| 0.24 * k + 0.08 * k * bell((y - end(u)) / (0.8 * k)), &|_| b.split, &end, &|u, y, _| (p.uv(u * wide, b.split - y), Vec3::ONE), Edge { on: [false, true, false, false], ..e });
        }
    }
}
/// What of it is to be made: what is under something closed is not seen, and need not be.
#[derive(Clone, Copy, Debug)]
pub struct Under {
    pub top: bool,
    pub low: bool,
}

/// A flat strip along a way, so wide and so thick, lying on whatever it lies on: `up` says which way that looks.
#[allow(clippy::too_many_arguments)]
pub fn strap(m: &mut Mesh, path: &[Vec3], n: usize, wide: f32, thick: f32, mk: Make, uv: Vec2, hold: &dyn Fn(Vec3) -> Hold, up: &dyn Fn(Vec3) -> Vec3) {
    ribbon(m, path, n, &|_| wide, thick, mk, &|_, _| uv, hold, up)
}
/// The same with a picture on it, and as wide in every place as it is said to be: told how far along, 0..1; and for the picture how far across as well.
#[allow(clippy::too_many_arguments)]
pub fn ribbon(m: &mut Mesh, path: &[Vec3], n: usize, wide: Line, thick: f32, mk: Make, uv: &dyn Fn(f32, f32) -> Vec2, hold: &dyn Fn(Vec3) -> Hold, up: &dyn Fn(Vec3) -> Vec3) {
    let p = Path::new(path);
    // across it: the underside, the edges, and the upper side a little round
    const CUT: [(f32, f32); 7] = [(-1.0, 0.0), (-1.0, 0.72), (-0.86, 1.0), (0.0, 1.10), (0.86, 1.0), (1.0, 0.72), (1.0, 0.0)];
    m.grid(n + 1, CUT.len(), mk, |i, j| {
        let t = i as f32 / n as f32;
        let (c, y) = (p.at(t), p.way(t));
        let z = up(c);
        let z = (z - y * z.dot(y)).normalize_or(Vec3::Y);
        let x = y.cross(z).normalize_or(Vec3::X);
        let (u, h) = CUT[j];
        let q = c - x * (u * wide(t) * 0.5) + z * (h * thick);
        (q, uv(t, u * 0.5 + 0.5), hold(c), Vec3::splat(if h == 0.0 { 0.75 } else { 1.0 }))
    });
}
