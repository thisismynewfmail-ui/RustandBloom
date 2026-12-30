//! The bench an android's parts are put together on: balls, drums, rods, plates, hoses, springs and shells, all in
//! texels, each carried by the bone it belongs to and coloured out of the sixteen dabs of paint that every part has to
//! itself.
//!
//! A part is built in the body it is on (`s`, `rest`), where its joints already are at the right height and distance:
//! whoever draws an arm asks `arm()` where shoulder, elbow and wrist lie and need not know whose shoulder it is. `k` is
//! the size of the part's own make. Forward is -Z, right is +X, up is +Y, as everywhere.

use super::{Limb, Model, Seat};
use crate::body::mesh::*;
use crate::body::paint::{self, Layer, Part};
use crate::body::shape::{Sec, Shape};
use crate::body::skeleton::{Rest, B};
use crate::rng::Rng;
use glam::{Mat3, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Sixteen little squares of eight texels that belong to one part: what everything that is not shell is coloured from.
/// How each is painted, and what age does to it, is in `shell::dabs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dab {
    Shell,
    ShellDark,
    ShellLight,
    Second,
    SecondDark,
    Trim,
    /// bright metal, lit from above: for balls and rings
    Joint,
    JointDark,
    /// what is in the gaps
    Rubber,
    Glow,
    Wire,
    Rust,
    Glass,
    Black,
    /// the frame inside
    Bone,
    /// for whatever the class wants: `Art` says (hair ribbon, brush bristles, a lamp shade)
    Own,
}
/// Where each part's sixteen are, on the skin layer of the atlas.
pub fn bank(s: Seat) -> (i32, i32) {
    match s { Seat::Head => (0, 60), Seat::Torso => (0, 76), Seat::ArmL => (0, 92), Seat::ArmR => (0, 108), Seat::LegL => (64, 76), Seat::LegR => (64, 92) }
}
/// Room on the skin layer that nobody else uses, for something drawn by hand: a dial, a notice, a screen. x, y, w, h.
pub fn sheet(s: Seat) -> (i32, i32, i32, i32) {
    match s { Seat::Head => (78, 46, 50, 14), Seat::Torso => (68, 25, 60, 21), Seat::ArmL => (84, 10, 22, 10), Seat::ArmR => (106, 10, 22, 10), Seat::LegL => (64, 108, 32, 20), Seat::LegR => (96, 108, 32, 20) }
}

pub fn dab(s: Seat, d: Dab) -> Vec2 {
    let (x, y) = bank(s);
    let i = d as i32;
    Vec2::new((x + i % 8 * 8) as f32 + 0.5, (y + i / 8 * 8) as f32 + 0.5)
}

/// Where the joints of an arm are, in the body it is on.
#[derive(Clone, Copy, Debug)]
pub struct ArmLine { pub x: f32, pub shoulder: Vec3, pub elbow: Vec3, pub wrist: Vec3, pub tip: Vec3, pub hand: f32, pub upper: [B; 6] }
#[derive(Clone, Copy, Debug)]
pub struct LegLine { pub x: f32, pub hip: Vec3, pub knee: Vec3, pub ankle: Vec3, pub sole: f32, pub foot: f32, pub wide: f32, pub bones: [B; 4] }

/// What of it is out of sight under something worn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Clad {
    pub chest: bool,
    pub hips: bool,
    /// down to so many rows of an arm, and of a leg from the top; and a leg from so many rows down
    pub sleeve: u8,
    pub legs: u8,
    pub shoes: bool,
    pub gloves: bool,
    pub hat: bool,
    pub face: bool,
    /// what it has before its eyes, for those whose eyes are not where a person's are: 0 nothing, 1 square glasses, 2 round
    /// ones, 3 dark ones, 4 a single one on a cord
    pub lenses: u8,
    /// a skirt or a coat hangs over the thighs
    pub skirt: bool,
}

pub struct Kit<'a> {
    pub b: &'a mut Builder,
    /// what is on the front of the head, and lives: a square of `face::FACE` texels
    pub f: &'a mut Builder,
    /// the body as it has been put together, and where its joints are
    pub s: &'a Shape,
    pub rest: &'a Rest,
    pub l: Limb,
    pub m: &'static Model,
    /// the socket it is in, which need not be the one it was made for
    pub seat: Seat,
    pub k: f32,
    pub clad: Clad,
    /// of a torso: which of its sockets have nothing in them, neck, arms, legs
    pub bare: [bool; 5],
    /// somebody has been made into this, and it is their own neck: nothing goes round it, and there is nothing to lead them by
    pub free: bool,
    /// what the android as a whole came out like
    pub cast: super::code::Cast,
    pub r: Rng,
}

/// Turn something that stands upright so that it lies along `axis`.
pub fn along(axis: Vec3) -> Quat {
    Quat::from_rotation_arc(Vec3::Y, axis.normalize_or(Vec3::Y))
}

impl Kit<'_> {
    // ---------------------------------------------------------------- where things are
    /// -1 on their left, +1 on their right.
    pub fn side(&self) -> f32 {
        self.seat.side()
    }
    /// The side it was made for: which way the thumb points.
    pub fn made(&self) -> f32 {
        if self.l.seat.side() == 0.0 { self.side() } else { self.l.seat.side() }
    }
    pub fn dab(&self, d: Dab) -> Vec2 {
        dab(self.seat, d)
    }
    pub fn arm(&self) -> ArmLine {
        let side = self.side();
        let q = self.s.arm_at(side);
        let x = side * q.x;
        let v = |y: f32| Vec3::new(x, y, 0.0);
        ArmLine { x, shoulder: v(q.joint), elbow: v(q.elbow), wrist: v(q.wrist), tip: v(q.wrist - q.hand_len), hand: q.hand_len, upper: B::arm(side) }
    }
    pub fn leg(&self) -> LegLine {
        let side = self.side();
        let q = self.s.leg_at(side);
        let b = B::leg(side);
        LegLine { x: self.s.leg(side, 1.0).cx, hip: self.rest.at(b[0]), knee: self.rest.at(b[1]), ankle: self.rest.at(b[2]), sole: q.sole, foot: q.foot_len, wide: q.foot_w, bones: b }
    }
    /// A place on the head: right, up from the chin, back, in thirteenths of it, as hair is measured.
    pub fn head(&self, x: f32, y: f32, z: f32) -> Vec3 {
        let hk = self.s.head_h / 13.0;
        Vec3::new(x * self.s.head_w / 13.0, self.s.chin + y * hk, z * self.s.head_d / 13.0 - 0.35 * hk)
    }
    /// A thirteenth of the head, in texels.
    pub fn hk(&self) -> f32 {
        self.s.head_h / 13.0
    }

    // ---------------------------------------------------------------- weights
    pub fn w_torso(&self, p: Vec3) -> W {
        let (pe, sp, ch) = (self.rest.at(B::Pelvis).y, self.rest.at(B::Spine).y, self.rest.at(B::Chest).y);
        let e = |t: f32| t * t * (3.0 - 2.0 * t);
        if p.y >= ch { W::one(B::Chest) } else if p.y >= sp { W::mix(B::Spine, B::Chest, e((p.y - sp) / (ch - sp).max(0.1))) } else { W::mix(B::Pelvis, B::Spine, e(((p.y - pe) / (sp - pe).max(0.1)).clamp(0.0, 1.0))) }
    }
    /// An arm bends at the elbow and nowhere else: hard parts, with a joint between them.
    pub fn w_arm(&self, r: f32) -> W {
        let [_, u, f, h, ..] = B::arm(self.side());
        if r < 9.6 { W::one(u) } else if r < 19.4 { W::one(f) } else { W::one(h) }
    }
    pub fn w_leg(&self, r: f32) -> W {
        let [t, s, f, _] = B::leg(self.side());
        if r < 12.5 { W::one(t) } else if r < 24.6 { W::one(s) } else { W::one(f) }
    }

    // ---------------------------------------------------------------- solids
    /// Polished metal shows what is round it: sky on whatever looks up, the ground on whatever looks down. Which of the two
    /// a face of it shows is settled here, for everything added since `from`.
    pub fn polish(&mut self, from: usize) {
        let at = self.dab(Dab::Joint);
        for f in self.b.v[from..].chunks_exact_mut(4) {
            if f.iter().any(|v| v.uv.x < at.x - 0.6 || v.uv.x > at.x + 7.4 || v.uv.y < at.y - 0.6 || v.uv.y > at.y + 7.4) {
                continue;
            }
            let n = (f[2].p - f[0].p).cross(f[3].p - f[1].p).normalize_or(Vec3::Y);
            let row = (0.5 - 0.5 * n.y) * 7.0;
            let mid = (f[0].uv.y + f[1].uv.y + f[2].uv.y + f[3].uv.y) * 0.25;
            for v in f {
                v.uv.y = (at.y + row + (v.uv.y - mid).clamp(-1.0, 1.0) * 0.30).clamp(at.y - 0.4, at.y + 7.3);
            }
        }
    }
    /// A ball, or an egg: `r` its half widths.
    pub fn ball(&mut self, c: Vec3, r: Vec3, d: Dab, w: W) {
        self.dome(c, r, Quat::IDENTITY, -1.0, 1.0, 5, 8, d, w);
    }
    /// The part of an egg between two heights of it (-1 the bottom .. 1 the top), turned.
    #[allow(clippy::too_many_arguments)]
    pub fn dome(&mut self, c: Vec3, r: Vec3, rot: Quat, lo: f32, hi: f32, rows: usize, n: usize, d: Dab, w: W) {
        let uv = self.dab(d);
        let at = |i: usize, j: usize| {
            let (a0, a1) = (lo.clamp(-1.0, 1.0).asin(), hi.clamp(-1.0, 1.0).asin());
            let a = a1 + (a0 - a1) * i as f32 / rows as f32;
            let t = (j as f32 + 0.5) / n as f32 * TAU;
            let p = c + rot * (Vec3::new(a.cos() * t.sin(), a.sin(), -a.cos() * t.cos()) * r);
            // (lit from above: the picture runs from the top of it to the bottom)
            let v = (1.0 - a.sin()) * 0.5 * 6.9;
            V { p, uv: uv + Vec2::new((j % 8) as f32 * 0.8, v), w, c: WHITE }
        };
        for i in 0..rows {
            for j in 0..n {
                let (a, b, e, f) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
                self.b.quad(f, e, b, a);
            }
        }
        // (flat where it is cut)
        for (cut, y, up) in [(hi < 0.98, hi, true), (lo > -0.98, lo, false)] {
            if cut {
                let q = (1.0 - y * y).max(0.0).sqrt();
                let p = |j: usize| { let t = (j as f32 + 0.5) / n as f32 * TAU; c + rot * (Vec3::new(q * t.sin(), y, -q * t.cos()) * r) };
                self.fan(&(0..n).map(p).collect::<Vec<_>>(), up, d, w);
            }
        }
    }
    /// A flat face on a ring of points that go round clockwise from the front, seen from above.
    fn fan(&mut self, p: &[Vec3], up: bool, d: Dab, w: W) {
        let uv = self.dab(d);
        let c = p.iter().copied().sum::<Vec3>() / p.len() as f32;
        let m = |q: Vec3, i: usize| V { p: q, uv: uv + Vec2::new((i % 3) as f32 * 1.6 + 1.0, if q == c { 3.0 } else { 1.0 }), w, c: WHITE };
        let n = p.len();
        let mut i = 0;
        while i < n {
            let (a, b, e) = (p[i], p[(i + 1) % n], p[(i + 2) % n]);
            if up { self.b.quad(m(c, 0), m(e, 2), m(b, 1), m(a, 0)) } else { self.b.quad(m(c, 0), m(a, 0), m(b, 1), m(e, 2)) }
            i += 2;
        }
    }
    /// A drum, or a cone cut short, from `a` to `b`, closed at both ends. `n` sides: an even number.
    #[allow(clippy::too_many_arguments)]
    pub fn cone(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, n: usize, d: Dab, cap: Dab, w: W) {
        self.cone2(a, b, ra, rb, n, d, cap, w, w);
    }
    /// The same with one end on another bone than the other.
    #[allow(clippy::too_many_arguments)]
    pub fn cone2(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, n: usize, d: Dab, cap: Dab, wa: W, wb: W) {
        let q = along(a - b);
        let uv = self.dab(d);
        let long = (a - b).length().min(6.9);
        let ring = |c: Vec3, r: f32| -> Vec<Vec3> { (0..n).map(|j| { let t = (j as f32 + 0.5) / n as f32 * TAU; c + q * Vec3::new(t.sin() * r, 0.0, -t.cos() * r) }).collect() };
        let (pa, pb) = (ring(a, ra), ring(b, rb));
        for j in 0..n {
            let e = (j + 1) % n;
            // (round it once is once across the dab, there and back, so that there is no seam)
            let u = |j: usize| { let t = j as f32 / n as f32 * 2.0; (if t > 1.0 { 2.0 - t } else { t }) * 6.9 };
            let m = |p: Vec3, j: usize, v: f32, w: W| V { p, uv: uv + Vec2::new(u(j), v), w, c: WHITE };
            self.b.quad(m(pa[e], j + 1, 0.0, wa), m(pb[e], j + 1, long, wb), m(pb[j], j, long, wb), m(pa[j], j, 0.0, wa));
        }
        if ra > 0.05 {
            self.fan(&pa, true, cap, wa);
        }
        if rb > 0.05 {
            self.fan(&pb, false, cap, wb);
        }
    }
    pub fn drum(&mut self, a: Vec3, b: Vec3, r: f32, n: usize, d: Dab, w: W) {
        self.cone(a, b, r, r, n, d, d, w);
    }
    /// A drum by its middle, its axis and its length.
    #[allow(clippy::too_many_arguments)]
    pub fn hub(&mut self, c: Vec3, axis: Vec3, r: f32, long: f32, n: usize, d: Dab, cap: Dab, w: W) {
        let h = axis.normalize_or(Vec3::Y) * long * 0.5;
        self.cone(c + h, c - h, r, r, n, d, cap, w);
    }
    /// A thin bar.
    pub fn rod(&mut self, a: Vec3, b: Vec3, r: f32, d: Dab, w: W) {
        self.drum(a, b, r, 6, d, w);
    }
    /// A ring that stands out from whatever goes through it.
    pub fn collar(&mut self, c: Vec3, axis: Vec3, r: f32, high: f32, d: Dab, w: W) {
        self.hub(c, axis, r, high, 12, d, d, w);
    }
    /// A square block, cut from a dab: whatever is larger than one has it stretched over itself.
    pub fn plate(&mut self, c: Vec3, size: Vec3, rot: Quat, d: Dab, w: W) {
        let uv = self.dab(d);
        self.b.cut(c, size, rot, Vec2::ONE, uv, WHITE, &|_| w);
    }
    /// The same, its lower end wider or narrower than its upper one.
    pub fn wedge(&mut self, c: Vec3, size: Vec3, rot: Quat, taper: Vec2, d: Dab, w: W) {
        let uv = self.dab(d);
        self.b.cut(c, size, rot, taper, uv, WHITE, &|_| w);
    }
    /// A block whose edges are broken: two plates, one inside the other.
    pub fn block(&mut self, c: Vec3, size: Vec3, rot: Quat, bevel: f32, d: Dab, w: W) {
        let b = bevel.min(size.min_element() * 0.45);
        let (x, y, z) = (size.x, size.y, size.z);
        // eight-sided from above, and drawn in at top and bottom
        let ring = |h: f32, inn: f32| -> Vec<Vec3> {
            let (hx, hz) = (x * 0.5 - inn, z * 0.5 - inn);
            [(hx - b, -hz), (hx, -hz + b), (hx, hz - b), (hx - b, hz), (-hx + b, hz), (-hx, hz - b), (-hx, -hz + b), (-hx + b, -hz)].iter().map(|(px, pz)| c + rot * Vec3::new(*px, h, *pz)).collect()
        };
        let rows = [(y * 0.5, b), (y * 0.5 - b, 0.0), (-y * 0.5 + b, 0.0), (-y * 0.5, b)].map(|(h, i)| ring(h, i));
        let uv = self.dab(d);
        let tall = [0.0, b, y - b, y].map(|v: f32| v.min(6.9));
        for i in 0..3 {
            for j in 0..8 {
                let e = (j + 1) % 8;
                let u = |j: usize| [0.6f32, 6.4, 0.6, 6.4, 0.6, 6.4, 0.6, 6.4][j % 8];
                let m = |p: Vec3, j: usize, v: f32| V { p, uv: uv + Vec2::new(u(j), v), w, c: WHITE };
                self.b.quad(m(rows[i][j], j, tall[i]), m(rows[i][e], e, tall[i]), m(rows[i + 1][e], e, tall[i + 1]), m(rows[i + 1][j], j, tall[i + 1]));
            }
        }
        self.fan(&rows[0], true, d, w);
        self.fan(&rows[3], false, d, w);
    }
    /// Any solid that can be drawn as one eight-sided slice after another. Each of them, from the top down: how high it lies,
    /// its half width, its half depth, and how far its middle is out of line. `ch` is what is cut off the corners, as a
    /// share of the smaller half.
    pub fn hull(&mut self, c: Vec3, rot: Quat, p: &[[f32; 5]], ch: f32, d: Dab, w: &dyn Fn(Vec3) -> W) {
        let uv = self.dab(d);
        self.b.slices(c, rot, p, ch, uv, WHITE, w);
    }
    /// An eight-sided plate that lies against something and looks along `out`: so high, so wide, so thick, its rim broken.
    #[allow(clippy::too_many_arguments)]
    pub fn boss(&mut self, c: Vec3, out: Vec3, high: f32, wide: f32, thick: f32, rim: f32, d: Dab, w: W) {
        let o = out.normalize_or(Vec3::X);
        let up = if o.y.abs() > 0.9 { Vec3::Z } else { Vec3::Y };
        let side = up.cross(o).normalize_or(Vec3::Z);
        let rot = Quat::from_mat3(&Mat3::from_cols(side.cross(o).normalize_or(Vec3::Y) * -1.0, o, side * -1.0));
        let rot = if (rot * Vec3::Y - o).length() < 0.01 { rot } else { along(o) };
        let (h, t) = (high * 0.5, thick * 0.5);
        self.hull(c, rot, &[[t, h - rim, wide * 0.5 - rim, 0.0, 0.0], [t - rim.min(thick * 0.6), h, wide * 0.5, 0.0, 0.0], [-t, h, wide * 0.5, 0.0, 0.0]], 0.5, d, &|_| w);
    }
    /// A band that follows a cross-section all the way round it, standing `t` off it: a gasket, a belt, a line of colour.
    pub fn band(&mut self, q: &Sec, t: f32, high: f32, d: Dab, w: W) {
        let uv = self.dab(d);
        let ring = [q.y + high * 0.5, q.y - high * 0.5].map(|y| Sec { y, ..*q }.ring(t));
        for i in 0..12 {
            let j = (i + 1) % 12;
            let m = |p: Vec3, a: f32, b: f32| V { p, uv: uv + Vec2::new(a, b), w, c: WHITE };
            self.b.quad(m(ring[0][i], 0.5, 2.0), m(ring[1][i], 0.5, 2.0 + high.min(4.0)), m(ring[1][j], 6.0, 2.0 + high.min(4.0)), m(ring[0][j], 6.0, 2.0));
        }
    }
    /// A hose or a cable along some points, bending as it goes.
    pub fn hose(&mut self, p: &[Vec3], r: f32, d: Dab, w: &dyn Fn(f32) -> W) {
        if p.len() < 2 {
            return;
        }
        let n = (p.len() - 1) * 3;
        let at = |t: f32| {
            let x = t * (p.len() - 1) as f32;
            let i = (x.floor() as usize).min(p.len() - 2);
            let g = |j: i64| p[j.clamp(0, p.len() as i64 - 1) as usize];
            let (a, b, c, e, f) = (g(i as i64 - 1), g(i as i64), g(i as i64 + 1), g(i as i64 + 2), x - i as f32);
            ((b * 2.0) + (c - a) * f + (a * 2.0 - b * 5.0 + c * 4.0 - e) * f * f + (b * 3.0 - a - c * 3.0 + e) * f * f * f) * 0.5
        };
        let uv = self.dab(d);
        let ring = |i: usize| -> [Vec3; 5] {
            let t = i as f32 / n as f32;
            let dir = (at((t + 0.02).min(1.0)) - at((t - 0.02).max(0.0))).normalize_or(Vec3::Y);
            let side = dir.cross(if dir.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalize_or(Vec3::X);
            let up = side.cross(dir);
            [0, 1, 2, 3, 4].map(|j| { let a = j as f32 / 5.0 * TAU; at(t) + (side * a.cos() + up * a.sin()) * r })
        };
        for i in 0..n {
            let (a, b) = (ring(i), ring(i + 1));
            let (ta, tb) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            for j in 0..5 {
                let e = (j + 1) % 5;
                let m = |p: Vec3, u: f32, v: f32, t: f32| V { p, uv: uv + Vec2::new(u, v), w: w(t), c: WHITE };
                let (u0, u1) = (j as f32 * 1.3, j as f32 * 1.3 + 1.3);
                let (v0, v1) = ((i % 6) as f32, (i % 6) as f32 + 0.95);
                self.b.quad(m(a[j], u0, v0, ta), m(b[j], u0, v1, tb), m(b[e], u1, v1, tb), m(a[e], u1, v0, ta));
            }
        }
    }
    /// A cable of one colour: 0 red, 1 blue, 2 yellow, 3 green.
    pub fn cable(&mut self, p: &[Vec3], r: f32, colour: usize, w: &dyn Fn(f32) -> W) {
        let at = self.dab(Dab::Wire) + Vec2::new((colour % 4) as f32 * 2.0, 0.0);
        let n = self.b.v.len();
        self.hose(p, r, Dab::Wire, w);
        for v in &mut self.b.v[n..] {
            v.uv = at + Vec2::new(((v.uv.x - at.x).rem_euclid(1.4)).min(1.2), (v.uv.y - at.y).clamp(0.0, 6.8));
        }
    }
    /// A spring round an axis.
    pub fn coil(&mut self, a: Vec3, b: Vec3, r: f32, turns: f32, thick: f32, d: Dab, w: W) {
        let q = along(a - b);
        let n = (turns * 6.0) as usize;
        let p: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32; let g = t * turns * TAU; a.lerp(b, t) + q * Vec3::new(g.sin() * r, 0.0, g.cos() * r) }).collect();
        for v in p.windows(2) {
            let uv = self.dab(d);
            let dir = v[1] - v[0];
            self.b.slab((v[0] + v[1]) * 0.5, Vec3::new(thick, dir.length() * 1.15, thick), along(dir), Vec2::ONE, uv, WHITE, &|_| w);
        }
    }
    /// A rod in a sleeve: what pushes and pulls.
    pub fn piston(&mut self, a: Vec3, b: Vec3, r: f32, w0: W, w1: W) {
        let m = a.lerp(b, 0.52);
        self.cone(a, m, r, r, 8, Dab::JointDark, Dab::Joint, w0);
        self.cone(a.lerp(b, 0.44), b, r * 0.55, r * 0.55, 6, Dab::Joint, Dab::Joint, w1);
        self.collar(m, a - b, r * 1.18, r * 0.5, Dab::Joint, w0);
    }
    /// The head of a bolt.
    pub fn bolt(&mut self, c: Vec3, out: Vec3, r: f32, d: Dab, w: W) {
        let n = out.normalize_or(Vec3::Y);
        self.cone(c + n * r * 0.55, c - n * r * 0.2, r * 0.86, r, 6, d, d, w);
    }
    /// A cog.
    #[allow(clippy::too_many_arguments)]
    pub fn cog(&mut self, c: Vec3, axis: Vec3, r: f32, thick: f32, teeth: usize, d: Dab, w: W) {
        self.hub(c, axis, r * 0.82, thick, 10, d, d, w);
        let q = along(axis);
        for i in 0..teeth {
            let a = i as f32 / teeth as f32 * TAU;
            let o = q * Vec3::new(a.sin(), 0.0, a.cos());
            self.plate(c + o * r * 0.86, Vec3::new(r * 0.30, thick * 0.9, r * 0.34), q * Quat::from_rotation_y(a), d, w);
        }
    }
    /// So many slats, one above the other, with the dark behind them.
    #[allow(clippy::too_many_arguments)]
    pub fn grille(&mut self, c: Vec3, size: Vec3, rot: Quat, n: usize, d: Dab, w: W) {
        self.plate(c + rot * Vec3::new(0.0, 0.0, size.z * 0.25), size * Vec3::new(1.0, 1.0, 0.5), rot, Dab::Black, w);
        let h = size.y / n as f32;
        for i in 0..n {
            let y = size.y * 0.5 - h * (i as f32 + 0.5);
            self.plate(c + rot * Vec3::new(0.0, y, -size.z * 0.12), Vec3::new(size.x, h * 0.52, size.z * 0.6), rot * Quat::from_rotation_x(0.5), d, w);
        }
    }
    /// Something turned on a lathe: heights and half widths, from the top down, round an upright axis, cut from a dab.
    pub fn lathe(&mut self, c: Vec3, rot: Quat, p: &[(f32, f32)], n: usize, d: Dab, w: W) {
        for v in p.windows(2) {
            let ((ya, ra), (yb, rb)) = (v[0], v[1]);
            let uv = self.dab(d);
            let at = |r: f32, y: f32, j: usize| { let t = (j as f32 + 0.5) / n as f32 * TAU; c + rot * Vec3::new(t.sin() * r, y, -t.cos() * r) };
            for j in 0..n {
                let u = |j: usize| { let t = (j % (n + 1)) as f32 / n as f32 * 2.0; (if t > 1.0 { 2.0 - t } else { t }) * 6.9 };
                let m = |p: Vec3, j: usize, v: f32| V { p, uv: uv + Vec2::new(u(j), v), w, c: WHITE };
                let (va, vb) = ((ya - p[p.len() - 1].0).abs() % 6.9, (yb - p[p.len() - 1].0).abs() % 6.9);
                self.b.quad(m(at(ra, ya, j + 1), j + 1, va), m(at(rb, yb, j + 1), j + 1, vb), m(at(rb, yb, j), j, vb), m(at(ra, ya, j), j, va));
            }
        }
        let ring = |r: f32, y: f32| -> Vec<Vec3> { (0..n).map(|j| { let t = (j as f32 + 0.5) / n as f32 * TAU; c + rot * Vec3::new(t.sin() * r, y, -t.cos() * r) }).collect() };
        let (a, z) = (p[0], p[p.len() - 1]);
        if a.1 > 0.05 {
            self.fan(&ring(a.1, a.0), true, d, w);
        }
        if z.1 > 0.05 {
            self.fan(&ring(z.1, z.0), false, d, w);
        }
    }
    /// The same with its picture on the skin layer, `at` its corner, `w` round and `h` down it: a helmet, a drum of glass.
    #[allow(clippy::too_many_arguments)]
    pub fn turned(&mut self, c: Vec3, rot: Quat, p: &[(f32, f32)], n: usize, at: (f32, f32), wide: f32, high: f32, squash: f32, w: W) {
        let tall: f32 = p.windows(2).map(|v| (v[0].0 - v[1].0).hypot(v[0].1 - v[1].1)).sum::<f32>().max(0.01);
        let mut gone = 0.0;
        for v in p.windows(2) {
            let ((ya, ra), (yb, rb)) = (v[0], v[1]);
            let step = (ya - yb).hypot(ra - rb);
            let (va, vb) = (gone / tall * high, (gone + step) / tall * high - 0.02);
            gone += step;
            let q = |r: f32, y: f32, j: usize| { let t = (j as f32 / n as f32 - 0.25) * TAU; c + rot * Vec3::new(-t.cos() * r, y, t.sin() * r * squash) };
            for j in 0..n {
                let u = |j: usize| (j as f32 / n as f32 * wide).clamp(0.02, wide - 0.02);
                let m = |p: Vec3, j: usize, v: f32| V { p, uv: Vec2::new(at.0 + u(j), at.1 + v), w, c: WHITE };
                self.b.quad(m(q(ra, ya, j), j, va), m(q(rb, yb, j), j, vb), m(q(rb, yb, j + 1), j + 1, vb), m(q(ra, ya, j + 1), j + 1, va));
            }
        }
    }

    // ---------------------------------------------------------------- shells: painted texel by texel (`shell`)
    /// A length of arm, of leg, of torso, from row to row, standing `t` off the measurements of the body. The picture on
    /// it is that part's own rectangle of the skin layer.
    pub fn shell(&mut self, part: Part, from: f32, to: f32, t: &dyn Fn(f32) -> f32) {
        self.shell_of(part, from, to, t, &|q, _| q);
    }
    /// The same with every cross-section passed through `cut` first: rounder, narrower, pushed forward.
    pub fn shell_of(&mut self, part: Part, from: f32, to: f32, t: &dyn Fn(f32) -> f32, cut: &dyn Fn(Sec, f32) -> Sec) {
        let uv = Layer::Skin.uv(paint::unwrap(part));
        let (s, side) = (self.s, self.side());
        let sec = |r: f32| cut(match part {
            Part::Torso | Part::Skirt => s.torso(r),
            Part::Leg(_) => s.leg(side, r),
            Part::Arm(_) => s.arm(side, r),
            Part::Neck => s.neck(r),
            Part::Head => s.head(r),
            Part::Foot(_) | Part::Hand(_) => s.leg(side, 25.0),
        }, r);
        let mut b = std::mem::take(self.b);
        let w = |r: f32, p: Vec3| match part {
            Part::Torso | Part::Skirt => self.w_torso(p),
            Part::Leg(_) => self.w_leg((from + to) * 0.5 + (r - (from + to) * 0.5) * 0.98),
            Part::Arm(_) => self.w_arm((from + to) * 0.5 + (r - (from + to) * 0.5) * 0.98),
            Part::Neck => W::mix(B::Neck, B::Chest, (r - 2.0) / 2.0),
            _ => W::one(B::Head),
        };
        // (whoever wants its edges broken says so by standing in at the very ends of it)
        let e = 0.42f32.min((to - from) * 0.2);
        let mut at = rows(from + e, to - e, 1.0);
        at.insert(0, from);
        at.push(to);
        b.loft(&at, &sec, t, &w, uv, None);
        if super::shell::open(&self.l) {
            // it is dark in there: the same shell once more, a little further in and as black as the inside of a boot
            let n = b.v.len();
            b.loft(&at, &sec, &|r| t(r) - 0.13 * self.k, &w, uv, None);
            b.v[n..].iter_mut().for_each(|v| v.c = [34, 31, 30, 255]);
        }
        *self.b = b;
    }
    /// Close the end of such a length, in one colour.
    pub fn lid(&mut self, part: Part, r: f32, t: f32, up: bool, d: Dab) {
        let (s, side) = (self.s, self.side());
        let q = match part { Part::Torso | Part::Skirt => s.torso(r), Part::Leg(_) => s.leg(side, r), Part::Arm(_) => s.arm(side, r), Part::Neck => s.neck(r), _ => s.head(r) };
        self.lid_of(&q, t, up, d, match part { Part::Torso | Part::Skirt => self.w_torso(Vec3::new(0.0, q.y, 0.0)), Part::Leg(_) => self.w_leg(if up { r + 0.1 } else { r - 0.1 }), Part::Arm(_) => self.w_arm(if up { r + 0.1 } else { r - 0.1 }), Part::Neck => W::one(B::Neck), _ => W::one(B::Head) });
    }
    pub fn lid_of(&mut self, q: &Sec, t: f32, up: bool, d: Dab, w: W) {
        let uv = self.dab(d);
        self.b.cap(q, t, up, w, uv, Vec2::splat(6.5));
    }
    /// A cross-section with rounder corners: 0 as square as it comes .. 1 as round as twelve sides can be.
    pub fn round(q: Sec, k: f32) -> Sec {
        let m = q.hw.min((q.hf + q.hb) * 0.5);
        Sec { ch: q.ch + (m * 0.52 - q.ch).max(0.0) * k, bu: m * 0.06 * k, ..q }
    }
    /// A casting: flat in front, behind and at the sides, with so much cut off its corners (a share of the smaller half) and
    /// so little of a swell to its faces that one only sees it by the light.
    pub fn cast(q: Sec, corner: f32, swell: f32) -> Sec {
        let m = q.hw.min((q.hf + q.hb) * 0.5);
        Sec { ch: m * corner, bu: m * swell, ..q }
    }
    /// Twelve sides of an egg: what a doll's limbs and body are turned to.
    pub fn egg(q: Sec) -> Sec {
        let m = q.hw.min((q.hf + q.hb) * 0.5);
        Sec { hw: q.hw * 0.965, hf: q.hf * 0.93, hb: q.hb * 0.93, ch: m * 0.50, bu: m * 0.085, ..q }
    }
    /// A rectangle of the living face, from corner to corner of whatever it is on, seen from the front: upper left (their
    /// right), upper right, lower right, lower left. `u` and `v` say which part of the picture lies on it, 0..1.
    pub fn screen(&mut self, p: [Vec3; 4], u: [f32; 2], v: [f32; 2]) {
        let n = crate::body::face::FACE as f32;
        let m = |p: Vec3, a: f32, b: f32| V { p, uv: Vec2::new(a * n, b * n), w: W::one(B::Head), c: WHITE };
        self.f.quad(m(p[0], u[0], v[0]), m(p[3], u[0], v[1]), m(p[2], u[1], v[1]), m(p[1], u[1], v[0]));
    }
    /// One that bulges: a tube, a visor. `size` of it across and up, `deep` how far the middle stands out, in `n` strips
    /// each way.
    pub fn bulge(&mut self, c: Vec3, size: Vec2, deep: f32, n: usize) {
        let at = |i: usize, j: usize| {
            let (a, b) = (i as f32 / n as f32, j as f32 / n as f32);
            let (x, y) = (a * 2.0 - 1.0, b * 2.0 - 1.0);
            c + Vec3::new(-x * -size.x * 0.5, -y * size.y * 0.5, -deep * (1.0 - x * x) * (1.0 - y * y).max(0.0).sqrt())
        };
        for i in 0..n {
            for j in 0..n {
                let (a, b) = ([i as f32 / n as f32, (i + 1) as f32 / n as f32], [j as f32 / n as f32, (j + 1) as f32 / n as f32]);
                // (their right is the left of the picture)
                let f = |i: usize, j: usize| at(n - i, j);
                self.screen([f(i, j), f(i + 1, j), f(i + 1, j + 1), f(i, j + 1)], a, b);
            }
        }
    }

    // ---------------------------------------------------------------- what is inside
    /// What carries an arm: two bars and something that pulls, above the elbow and below it.
    pub fn arm_frame(&mut self, w: Works) {
        let a = self.arm();
        let [_, u, f, h, ..] = a.upper;
        let (k, side) = (self.k, self.side());
        let g = |s: &Shape, r: f32| { let q = s.arm(side, r); q.hw.min(q.hf) };
        let (up, low) = (g(self.s, 5.0), g(self.s, 14.0));
        self.two_bars(a.shoulder, a.elbow, up * 0.62, W::one(u), w);
        self.two_bars(a.elbow, a.wrist, low * 0.58, W::one(f), w);
        self.hub(a.elbow, Vec3::X, up * 0.72, up * 1.6, 8, Dab::Joint, Dab::JointDark, W::one(f));
        self.hub(a.wrist, Vec3::Y, low * 0.62, 0.5 * k, 8, Dab::Joint, Dab::JointDark, W::one(h));
        let (o, b) = (Vec3::new(side * up * 0.5, 0.0, up * 0.7), Vec3::new(side * low * 0.3, 0.0, low * 0.8));
        self.hose(&[a.shoulder + o, a.shoulder.lerp(a.elbow, 0.5) + o * 1.15, a.elbow + b * 1.3, a.elbow.lerp(a.wrist, 0.6) + b, a.wrist], 0.20 * k, Dab::Wire, &move |t| if t < 0.5 { W::one(u) } else { W::one(f) });
    }
    pub fn leg_frame(&mut self, w: Works) {
        let l = self.leg();
        let [t, s, f, _] = l.bones;
        let (k, side) = (self.k, self.side());
        let g = |q: Sec| q.hw.min((q.hf + q.hb) * 0.5);
        let (up, low) = (g(self.s.leg(side, 6.0)), g(self.s.leg(side, 18.0)));
        let ax = |r: f32, y: Vec3| Vec3::new(self.s.leg(side, r).cx, y.y, y.z);
        let (hip, knee, ankle) = (ax(2.0, l.hip), ax(12.5, l.knee), ax(24.0, l.ankle));
        self.two_bars(hip, knee, up * 0.55, W::one(t), w);
        self.two_bars(knee, ankle, low * 0.60, W::one(s), w);
        self.hub(knee, Vec3::X, up * 0.52, up * 1.25, 8, Dab::Joint, Dab::JointDark, W::one(s));
        self.ball(ankle, Vec3::splat(low * 0.42), Dab::Joint, W::one(f));
        let b = Vec3::new(0.0, 0.0, up * 0.62);
        self.hose(&[hip + b, hip.lerp(knee, 0.5) + b * 1.1, knee + b * 0.9, knee.lerp(ankle, 0.5) + b * 0.8, ankle + b * 0.3], 0.24 * k, Dab::Wire, &move |q| if q < 0.5 { W::one(t) } else { W::one(s) });
    }
    /// Spine, ribs, and whatever keeps it going.
    pub fn torso_frame(&mut self, w: Works) {
        let k = self.k;
        let s = self.s;
        let (top, low) = (s.torso(0.2).y, s.torso(18.4).y);
        // a stack of discs, every other one narrower
        let back = s.torso(10.0).hb * 0.12;
        let n = 19;
        for i in 0..n {
            let y = low + (top - low) * i as f32 / (n - 1) as f32;
            let c = Vec3::new(0.0, y, back);
            let r = 1.36 * if i % 2 == 0 { 1.0 } else { 0.60 } * k;
            let wt = self.w_torso(c);
            self.hub(c, Vec3::Y, r, (top - low) / n as f32 * if i % 2 == 0 { 0.92 } else { 1.2 }, 8, if i % 2 == 0 { Dab::JointDark } else { Dab::Black }, if i % 4 == 0 { Dab::Joint } else { Dab::JointDark }, wt);
        }
        // what the arms hang from, what the legs hang from, and a plate with a number on it
        let (q, h) = (s.torso(1.7), s.torso(17.0));
        self.block(Vec3::new(0.0, q.y, back), Vec3::new(q.hw * 1.72, 1.25 * k, 1.5 * k), Quat::IDENTITY, 0.25 * k, Dab::Rust, W::one(B::Chest));
        self.plate(Vec3::new(0.9 * k, q.y + 0.1 * k, back - 0.84 * k), Vec3::new(1.5, 0.62, 0.12) * k, Quat::IDENTITY, Dab::ShellLight, W::one(B::Chest));
        self.block(Vec3::new(0.0, h.y, back), Vec3::new(h.hw * 1.70, 1.15 * k, 1.4 * k), Quat::IDENTITY, 0.25 * k, Dab::Rust, W::one(B::Pelvis));
        for side in [-1.0f32, 1.0] {
            self.rod(Vec3::new(side * h.hw * 0.62, h.y, back), Vec3::new(side * h.hw * 0.55, s.torso(20.0).y, 0.0), 0.5 * k, Dab::Rust, W::one(B::Pelvis));
        }
        if w == Works::Clock {
            // what kept the shell off the works: struts, most of them bent, that hold nothing now
            for (i, r) in [2.9f32, 4.3, 5.9, 7.3, 8.9, 10.6, 14.2].into_iter().enumerate() {
                let q = s.torso(r);
                let wt = self.w_torso(Vec3::new(0.0, q.y, 0.0));
                for side in [-1.0f32, 1.0] {
                    let long = q.hw * (0.42 + 0.40 * self.r.f32());
                    let c = Vec3::new(side * (0.9 * k + long * 0.5), q.y - 0.2 * k, back - 0.7 * k * self.r.f32());
                    let q = Quat::from_rotation_z(side * (self.r.f32() - 0.62) * 0.42) * Quat::from_rotation_y(side * 0.35);
                    self.plate(c, Vec3::new(long, 0.34 * k, 0.62 * k), q, if i % 3 == 1 { Dab::Bone } else { Dab::Black }, wt);
                }
            }
        } else {
            // ribs: only as many as it takes to keep the shell off the works
            for (i, r) in [3.4f32, 6.2, 8.8].into_iter().enumerate() {
                let q = s.torso(r);
                let wt = self.w_torso(Vec3::new(0.0, q.y, 0.0));
                for side in [-1.0f32, 1.0] {
                    let p = [Vec3::new(0.0, q.y, back), Vec3::new(side * q.hw * 0.70, q.y + 0.2 * k, q.hb * 0.26), Vec3::new(side * q.hw * 0.76, q.y - 0.3 * k, -q.hf * 0.35), Vec3::new(side * q.hw * 0.24, q.y - 0.7 * k, -q.hf * 0.70)];
                    self.hose(&p, 0.32 * k, if i % 2 == 0 { Dab::JointDark } else { Dab::Bone }, &|_| wt);
                }
            }
        }
        // what keeps it going, that glows as long as it does
        let c = Vec3::new(-0.2 * k, s.torso(5.0).y, -0.9 * k);
        self.hub(c, Vec3::Y, 0.95 * k, 1.9 * k, 8, Dab::Glow, Dab::Joint, W::one(B::Chest));
        for d in [-1.0f32, 1.0] {
            self.collar(c + Vec3::Y * d * 1.05 * k, Vec3::Y, 1.16 * k, 0.4 * k, Dab::JointDark, W::one(B::Chest));
        }
        // and the cables, that nobody has tied up again: the main one down the middle, and what goes off to the sides
        let (pe, sp) = (self.rest.at(B::Pelvis).y, self.rest.at(B::Chest).y);
        for (x, z, r, n, from, to) in [(-0.35f32, -1.65f32, 0.36f32, 0usize, 2.6f32, 15.5f32), (2.2, -0.8, 0.26, 1, 2.6, 10.4), (-2.3, -0.4, 0.24, 1, 3.4, 16.6), (1.5, -1.3, 0.20, 3, 1.8, 13.0)] {
            let p = [Vec3::new(x * 1.9 * k, s.torso(from).y, z * 0.6 * k), Vec3::new(x * 1.1 * k, s.torso(from + (to - from) * 0.36).y, z * 1.05 * k), Vec3::new(x * 0.7 * k, s.torso(from + (to - from) * 0.68).y, z * 0.95 * k), Vec3::new(x * 1.1 * k, s.torso(to).y, z * 0.7 * k)];
            let (y0, y1) = (p[0].y, p[3].y);
            self.cable(&p, r * k, n, &move |t| { let y = y0 + (y1 - y0) * t; W::mix(B::Pelvis, B::Chest, ((y - pe) / (sp - pe).max(0.1)).clamp(0.0, 1.0)) });
        }
        // a yard of it left over, coiled up and hung where there was room
        let c = Vec3::new(2.0 * k, s.torso(10.4).y, -1.2 * k);
        let p: Vec<Vec3> = (0..7).map(|i| { let a = i as f32 * 1.9; c + Vec3::new(a.sin() * 0.62, a.cos() * 0.95, -0.10 * i as f32) * k }).collect();
        self.cable(&p, 0.17 * k, 2, &|_| W::one(B::Spine));
    }
    fn two_bars(&mut self, a: Vec3, b: Vec3, r: f32, w: W, of: Works) {
        let k = self.k;
        match of {
            Works::Clock => {
                // a pipe, gone brown, with rings on it, and what runs along it
                self.cone(a, b, r * 0.66, r * 0.60, 8, Dab::Rust, Dab::Rust, w);
                for t in [0.16f32, 0.46, 0.78] {
                    self.collar(a.lerp(b, t), a - b, r * 0.80, 0.34 * k, if t == 0.46 { Dab::Joint } else { Dab::JointDark }, w);
                }
                let c = (1, [0, 2, 0, 1][self.r.below(4)]);
                for (x, z, n) in [(0.95f32, 0.35f32, c.0), (-0.80, -0.62, c.1)] {
                    let o = Vec3::new(x * r, 0.0, z * r);
                    self.cable(&[a + o * 0.5, a.lerp(b, 0.3) + o * 1.05, a.lerp(b, 0.68) + o * 0.88, b + o * 0.5], 0.18 * k, n, &|_| w);
                }
            }
            Works::Fibre => {
                self.rod(a, b, r * 0.34, Dab::Bone, w);
                for (x, z, d) in [(0.6f32, 0.3f32, Dab::Rubber), (-0.6, 0.3, Dab::Rubber), (0.0, -0.65, Dab::Glow)] {
                    let o = Vec3::new(x * r, 0.0, z * r);
                    self.hose(&[a + o * 0.4, a.lerp(b, 0.3) + o * 1.1, a.lerp(b, 0.7) + o, b + o * 0.4], 0.20 * k, d, &|_| w);
                }
            }
            Works::Box => {
                let m = (a + b) * 0.5;
                self.plate(m, Vec3::new(r * 0.9, (a - b).length(), r * 0.55), along(a - b), Dab::Bone, w);
                for x in [-0.62f32, 0.62] {
                    self.plate(m + Vec3::new(x * r, 0.0, 0.0), Vec3::new(0.16 * k, (a - b).length() * 0.86, r * 0.8), along(a - b), Dab::Wire, w);
                }
                self.bolt(a.lerp(b, 0.2) + Vec3::new(0.0, 0.0, -r * 0.28), Vec3::NEG_Z, 0.32 * k, Dab::Joint, w);
                self.bolt(a.lerp(b, 0.8) + Vec3::new(0.0, 0.0, -r * 0.28), Vec3::NEG_Z, 0.32 * k, Dab::Joint, w);
            }
            Works::Hydraulic => {
                self.plate((a + b) * 0.5 + Vec3::Z * r * 0.35, Vec3::new(r * 1.1, (a - b).length(), r * 0.6), along(a - b), Dab::Bone, w);
                self.piston(a.lerp(b, 0.06) + Vec3::new(r * 0.45, 0.0, -r * 0.5), b.lerp(a, 0.06) + Vec3::new(r * 0.45, 0.0, -r * 0.5), r * 0.34, w, w);
                self.piston(b.lerp(a, 0.06) + Vec3::new(-r * 0.45, 0.0, -r * 0.5), a.lerp(b, 0.10) + Vec3::new(-r * 0.45, 0.0, -r * 0.5), r * 0.30, w, w);
            }
            Works::Scrap => {
                let o = (self.r.f32() - 0.5) * 0.6;
                self.rod(a, b, r * 0.30, Dab::Rust, w);
                self.plate(a.lerp(b, 0.45) + Vec3::new(r * o, 0.0, -r * 0.4), Vec3::new(r * 1.2, (a - b).length() * 0.5, 0.3 * k), along(a - b) * Quat::from_rotation_y(o), Dab::Bone, w);
                self.hose(&[a, a.lerp(b, 0.4) + Vec3::new(-r * 0.9, 0.0, r * 0.4), a.lerp(b, 0.8) + Vec3::new(r * 0.5, 0.0, r * 0.7), b], 0.22 * k, Dab::Wire, &|_| w);
            }
        }
    }
    /// The end of something that has been taken off or never fitted: a socket, with contacts in it.
    pub fn socket(&mut self, c: Vec3, out: Vec3, r: f32, w: W) {
        let n = out.normalize_or(Vec3::Y);
        self.hub(c + n * r * 0.10, n, r, r * 0.5, 12, Dab::JointDark, Dab::Joint, w);
        self.hub(c + n * r * 0.30, n, r * 0.74, r * 0.24, 10, Dab::Rubber, Dab::Black, w);
        let q = along(n);
        for i in 0..5 {
            let a = i as f32 / 5.0 * TAU;
            self.rod(c + n * r * 0.30 + q * Vec3::new(a.sin(), 0.0, a.cos()) * r * 0.45, c + n * r * 0.62 + q * Vec3::new(a.sin(), 0.0, a.cos()) * r * 0.45, r * 0.09, Dab::Trim, w);
        }
        self.ball(c + n * r * 0.34, Vec3::splat(r * 0.24), Dab::Glow, w);
    }
}

/// How the inside of it is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Works {
    /// brass, springs and cogs
    Clock,
    /// one dark bone, and light going along it
    Fibre,
    /// pressed steel, bolts, ribbon cable
    Box,
    /// what pushes, and what it pushes against
    Hydraulic,
    /// whatever there was
    Scrap,
}

/// A turn round the upright, in degrees, and so on: short names for whoever sets a plate at a slant.
pub fn rx(d: f32) -> Quat {
    Quat::from_rotation_x(d * PI / 180.0)
}
pub fn ry(d: f32) -> Quat {
    Quat::from_rotation_y(d * PI / 180.0)
}
pub fn rz(d: f32) -> Quat {
    Quat::from_rotation_z(d * PI / 180.0)
}
/// Axes for something that points along `y` with its face toward `out`.
pub fn facing(y: Vec3, out: Vec3) -> Quat {
    let y = y.normalize_or(Vec3::Y);
    let z = -(out - y * out.dot(y)).normalize_or(Vec3::NEG_Z);
    let x = y.cross(z).normalize_or(Vec3::X);
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
}
