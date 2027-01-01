//! Wigs. A people's hair is slabs (`body::hair`); an android's was made in a workshop, and is all of a piece: locks
//! drawn along a curve, round on the outside, combed, and ending in points. A wig is a list of them.
//!
//! Every lock takes its colour from the same strata as everybody's hair (`paint::hair`), by how far down it hangs, so
//! that light runs across all of them in one band. Where a lock swings, it hangs on the bones that hair hangs on.

use super::code::Cast;
use crate::body::mesh::*;
use crate::body::paint::{each, Layer, Part, HAIR, HEAD, HEAD_BOT, HEAD_TOP};
use crate::body::shape::Shape;
use crate::body::skeleton::B;
use crate::body::wardrobe::Form;
use crate::color::{Canvas, Rgb};
use crate::noise::tile_value;
use crate::rng::{hash01, Rng};
use glam::{Mat3, Quat, Vec2, Vec3};

/// What carries a lock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sway {
    /// pinned: it goes with the head
    Head,
    /// loose at the side it is on
    Side,
    /// loose at the back
    Tail,
}

/// How a lock is made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Made {
    /// combed, ending in so many points
    Combed(u8),
    /// waved from side to side: how far, and how often
    Waved(f32, f32),
    /// put up in papers: a ringlet, so many turns to it
    Ringlet(f32),
    /// plaited, so many crossings
    Plait(u8),
    /// rolled under or over at the end, by so much
    Rolled(f32),
}

/// One lock. Places are right, up from the chin, and back, in thirteenths of the head, as in `body::hair`.
#[derive(Clone, Copy, Debug)]
pub struct Lock {
    pub p: &'static [[f32; 3]],
    /// how wide at the root, at its fullest, and at the tip
    pub w: [f32; 3],
    pub t: f32,
    /// which way it faces
    pub out: [f32; 3],
    pub made: Made,
    /// lighter or darker than the rest
    pub shade: f32,
    pub sway: Sway,
    /// and another on the other side
    pub pair: bool,
}

pub struct Wig {
    /// how thick the scalp of it stands off the skull, and how much of it there is: 0 none, 1 the usual, 2 down over the ears
    pub cap: f32,
    /// put up: it leaves the ears and the nape bare
    pub up: bool,
    /// in groups, so that two wigs can share a back
    pub locks: &'static [&'static [Lock]],
    /// something tied, pinned or worn in it
    pub pins: &'static [Pin],
}
impl Wig {
    pub fn rolled(&self) -> bool {
        self.locks.iter().any(|g| g.iter().any(|l| matches!(l.made, Made::Ringlet(_))))
    }
}
/// What it is dressed with.
#[derive(Clone, Copy, Debug)]
pub enum Pin {
    /// a bow: where, how large
    Bow([f32; 3], f32),
    /// a band over the crown, so far forward
    Band(f32),
    /// a clip or a comb: where, which way it lies
    Clip([f32; 3], f32),
    /// little round flowers
    Posy([f32; 3], u8),
    /// a drop at the ear
    Drops,
    /// a tie round a tail
    Tie([f32; 3], f32),
    /// a kerchief knotted over the forehead
    Kerchief,
    /// spectacles pushed up into it
    Specs,
}

/// So much of the hair's picture, at the right of it, is for what is rolled: there the strands are short and lie anyhow.
const ROLLED: i32 = 14;

struct Comb<'a> {
    b: &'a mut Builder,
    s: &'a Shape,
    k: f32,
    top: f32,
    span: f32,
    r: Rng,
    /// some of it is in rolls
    rolled: bool,
}

impl Comb<'_> {
    fn at(&self, p: [f32; 3], q: f32) -> Vec3 {
        Vec3::new(p[0] * q * self.s.head_w / 13.0, self.s.chin + p[1] * self.k, p[2] * self.s.head_d / 13.0 - 0.35 * self.k)
    }
    fn v(&self, y: f32) -> f32 {
        ((self.top - y) / self.span).clamp(0.0, 0.965) * HAIR.3 as f32
    }
    fn weigh(&self, sway: Sway, q: f32, p: Vec3) -> W {
        let k = self.k;
        match sway {
            Sway::Head => W::one(B::Head),
            Sway::Side => {
                let (a, c) = if q > 0.0 { (B::LockR1, B::LockR2) } else { (B::LockL1, B::LockL2) };
                let t = ((self.s.chin + 6.5 * k - p.y) / (5.0 * k)).clamp(0.0, 1.0);
                if t < 0.5 { W::mix(B::Head, a, t * 2.0) } else { W::mix(a, c, t * 2.0 - 1.0) }
            }
            Sway::Tail => {
                let y0 = self.s.chin + 3.2 * k;
                let t = ((y0 - p.y) / (3.6 * k)).clamp(-1.0, 3.0);
                if t < 0.0 { return W::mix(B::Tail1, B::Head, (-t * 1.4).min(1.0)); }
                let i = (t as usize).min(2);
                let bones = [B::Tail1, B::Tail2, B::Tail3, B::Tail4];
                W::mix(bones[i], bones[i + 1], ((t - i as f32) * 1.6 - 0.3).clamp(0.0, 1.0))
            }
        }
    }

    /// Along a curve through some points.
    fn along(p: &[Vec3], t: f32) -> Vec3 {
        let x = t.clamp(0.0, 1.0) * (p.len() - 1) as f32;
        let i = (x.floor() as usize).min(p.len().saturating_sub(2));
        let g = |j: i64| p[j.clamp(0, p.len() as i64 - 1) as usize];
        let (a, b, c, e, f) = (g(i as i64 - 1), g(i as i64), g(i as i64 + 1), g(i as i64 + 2), x - i as f32);
        ((b * 2.0) + (c - a) * f + (a * 2.0 - b * 5.0 + c * 4.0 - e) * f * f + (b * 3.0 - a - c * 3.0 + e) * f * f * f) * 0.5
    }

    /// Where a strand of it is on the picture: `a` across the lock, -1..1, `w` how wide that is, and how high up it hangs.
    fn uv(&self, u0: f32, a: f32, w: f32, y: f32) -> Vec2 {
        let (ox, oy) = Layer::Bottom.at();
        Vec2::new((ox + HAIR.0) as f32 + u0 + 0.1 + (a + 1.0) * 0.5 * (w / self.k).clamp(0.8, 11.5), (oy + HAIR.1) as f32 + self.v(y).clamp(0.2, HAIR.3 as f32 - 0.4))
    }

    fn lock(&mut self, l: &Lock, q: f32, full: f32, curl: f32, long: f32) {
        let mut p: Vec<Vec3> = l.p.iter().map(|p| self.at(*p, q)).collect();
        if p.len() < 2 {
            return;
        }
        // (the end of it a little further down, or cut a little shorter)
        let n = p.len();
        if l.sway != Sway::Head {
            let d = p[n - 1] - p[n - 2];
            p[n - 1] += d * (0.16 * long.clamp(-2.0, 2.0));
        }
        let out = Vec3::new(l.out[0] * q, l.out[1], l.out[2]).normalize_or(Vec3::NEG_Z);
        let k = self.k;
        let len: f32 = p.windows(2).map(|v| (v[1] - v[0]).length()).sum();
        match l.made {
            Made::Ringlet(turns) => return self.ringlet(&p, l, q, full, if turns > 1.2 { turns * (1.0 + 0.12 * curl) } else { turns }),
            Made::Plait(n) => return self.plait(&p, l, q, full, n),
            _ => {}
        }
        // cut in facets, and in as few of them as will turn the corner
        let fold = if let Made::Waved(_, often) = l.made { (often * 2.0).round().max(2.0) as usize } else { 0 };
        let rows = if fold > 0 { fold } else { ((len / (3.5 * k)).round() as usize).clamp(2, 6) };
        let wide = |t: f32| { let [a, m, z] = l.w; (if t < 0.45 { let u = t / 0.45; a + (m - a) * u * (2.0 - u) } else { let u = (t - 0.45) / 0.55; m + (z - m) * u * u }) * k * full };
        // what hangs is a board with its edges broken; what is combed over the forehead is a ribbon, a little bowed. Both are
        // open and dark behind
        const BOARD: [(f32, f32); 8] = [(-1.0, -0.22), (-1.0, 0.46), (-0.80, 1.0), (0.0, 1.0), (0.80, 1.0), (1.0, 0.46), (1.0, -0.22), (0.0, -0.26)];
        const RIBBON: [(f32, f32); 8] = [(-1.0, -0.62), (-0.99, -0.02), (-0.70, 0.62), (-0.14, 1.0), (0.48, 0.88), (0.95, 0.26), (1.0, -0.62), (0.0, -0.40)];
        let cut: &'static [(f32, f32)] = if l.sway == Sway::Head && l.out[2] < -0.5 { &RIBBON } else { &BOARD };
        let m = cut.len();
        let u0 = (self.r.f32() * (HAIR.2 as f32 - 12.5 - if self.rolled { ROLLED as f32 } else { 0.0 }) * 2.0).floor() * 0.5;
        let odd = if self.r.f32() < 0.5 { 1.0f32 } else { -1.0 };
        // (no two folded at quite the same places, or as deep)
        let late = (self.r.f32() - 0.5) * 0.56;
        let deep = 0.80 + 0.42 * self.r.f32();
        let jog: Vec<f32> = (0..=rows).map(|_| (self.r.f32() - 0.5) * 0.30).collect();
        let frame = |t: f32| {
            let at = Self::along(&p, t);
            let dir = (Self::along(&p, (t + 0.04).min(1.0)) - Self::along(&p, (t - 0.04).max(0.0))).normalize_or(Vec3::NEG_Y);
            let o = (out - dir * out.dot(dir)).normalize_or(Vec3::NEG_Z);
            (at, dir, o, dir.cross(o).normalize_or(Vec3::X))
        };
        let ring = |i: usize| -> (Vec<Vec3>, f32, f32) {
            let t = if fold > 0 && i > 0 && i < rows { (i as f32 + late + jog[i]) / rows as f32 } else { i as f32 / rows as f32 };
            let (mut c, _, mut o, x) = frame(t);
            let mut w = wide(t);
            let mut thick = l.t * k * (0.62 + 0.38 * full) * (1.0 - 0.16 * t);
            match l.made {
                Made::Waved(far, _) => {
                    // out, and in again: folded, not curved
                    let z = if i % 2 == 0 { -1.0f32 } else { 1.0 };
                    c += o * (z * far * deep * k * if i == 0 { 0.3 } else { 1.0 }) + x * (z * odd * far * 0.26 * k * t);
                }
                Made::Rolled(r) => {
                    // the last third goes round something
                    let u = ((t - 0.60) / 0.40).clamp(0.0, 1.0);
                    let a = u * 2.2 * r.signum();
                    c += o * (r.abs() * k * (1.0 - a.cos()) * r.signum()) + (Self::along(&p, 1.0) - Self::along(&p, 0.9)).normalize_or(Vec3::NEG_Y) * (-(u * 0.55) * r.abs() * k);
                    o = Quat::from_axis_angle(x, -a * 0.8) * o;
                    w *= 1.0 - 0.10 * u;
                    thick *= 1.0 - 0.25 * u;
                }
                _ => {}
            }
            (cut.iter().map(|(a, b)| c + x * *a * w * 0.5 + o * *b * thick).collect(), c.y, w)
        };
        let rings: Vec<(Vec<Vec3>, f32, f32)> = (0..=rows).map(ring).collect();
        let sway = l.sway;
        let shade = |j: usize| { let g = l.shade * if cut[j].1 < 0.0 && cut[(j + 1) % m].1 < 0.0 { 0.56 } else { 1.0 }; let c = (255.0 * g).clamp(0.0, 255.0) as u8; [c, c, c, 255] };
        for v in rings.windows(2) {
            let ((a, ya, wa), (b, yb, wb)) = (&v[0], &v[1]);
            let core = (a.iter().copied().sum::<Vec3>() + b.iter().copied().sum::<Vec3>()) / (2 * m) as f32;
            for j in 0..m {
                let e = (j + 1) % m;
                let g = |p: Vec3, j: usize, w: f32, y: f32| V { p, uv: self.uv(u0, cut[j].0, w, y), w: self.weigh(sway, q, p), c: shade(j.min(e)) };
                let f = [g(a[j], j, *wa, *ya), g(b[j], j, *wb, *yb), g(b[e], e, *wb, *yb), g(a[e], e, *wa, *ya)];
                // (which way round depends on which way it faces; the shader does not mind, the light does)
                let nrm = (f[2].p - f[0].p).cross(f[3].p - f[1].p);
                let mid = (a[j] + b[j] + b[e] + a[e]) * 0.25;
                if nrm.dot(mid - core) > 0.0 { self.b.quad(f[0], f[1], f[2], f[3]) } else { self.b.quad(f[3], f[2], f[1], f[0]) }
            }
        }
        // both ends of it
        for (r, first) in [(&rings[0], true), (&rings[rows], false)] {
            let (r, y, w) = (&r.0, r.1, r.2);
            let c = r.iter().copied().sum::<Vec3>() / m as f32;
            let (_, dir, ..) = frame(if first { 0.0 } else { 1.0 });
            let out = if first { -dir } else { dir };
            for j in (0..m).step_by(2) {
                let g = |p: Vec3, j: usize| V { p, uv: self.uv(u0, cut[j % m].0, w, y), w: self.weigh(sway, q, p), c: [206; 4].map(|v: u8| v) };
                let mut f = [g(c, 3), g(r[j], j), g(r[(j + 1) % m], j + 1), g(r[(j + 2) % m], j + 2)];
                f.iter_mut().for_each(|v| v.c[3] = 255);
                let n = (f[2].p - f[0].p).cross(f[3].p - f[1].p);
                if n.dot(out) > 0.0 { self.b.quad(f[0], f[1], f[2], f[3]) } else { self.b.quad(f[0], f[3], f[2], f[1]) }
            }
        }
        let tips = match l.made { Made::Combed(n) => n as usize, Made::Waved(..) if l.w[2] > 1.4 => (l.w[2] / 1.25).round() as usize, _ => 0 };
        if tips == 0 {
            return;
        }
        // the end of it is cut in steps, no two as long: each goes on in the face of the lock as if nothing had happened
        let (_, dir, _, x) = frame(1.0);
        let last = &rings[rows].0;
        let w = rings[rows].2;
        let front: Vec<(f32, Vec3)> = (0..m).filter(|j| cut[*j].1 > -0.1).map(|j| (cut[j].0, last[j])).collect();
        let on = |a: f32| -> Vec3 {
            let i = front.windows(2).position(|v| a <= v[1].0).unwrap_or(front.len() - 2);
            let ((a0, p0), (a1, p1)) = (front[i], front[i + 1]);
            p0.lerp(p1, ((a - a0) / (a1 - a0).max(0.01)).clamp(0.0, 1.0))
        };
        let o = { let c = last.iter().copied().sum::<Vec3>() / m as f32; (on(0.0) - c).normalize_or(out) };
        let deep = l.t * k * if tips == 1 { 0.7 } else { 0.92 };
        let mut was = 0.0f32;
        for i in 0..tips {
            let (a0, a1) = (-0.995 + 1.99 * i as f32 / tips as f32, -0.995 + 1.99 * (i + 1) as f32 / tips as f32);
            let mut long = (0.35 + 1.55 * self.r.f32()) * k;
            if (long - was).abs() < 0.35 * k {
                long = if long > 1.0 * k { long - 0.7 * k } else { long + 0.7 * k };
            }
            was = long;
            let (p0, p1) = (on(a0), on(a1));
            // (it draws in a little, and the last of it more)
            let (q0, q1) = (p0 + dir * long + x * 0.05 * w * -a0 - o * 0.10 * long, p1 + dir * long + x * 0.05 * w * -a1 - o * 0.10 * long);
            let (b0, b1, c0, c1) = (p0 - o * deep, p1 - o * deep, q0 - o * deep * 0.72, q1 - o * deep * 0.72);
            let shade = |g: f32| { let c = (255.0 * l.shade * g).clamp(0.0, 255.0) as u8; [c, c, c, 255] };
            let mid = (p0 + p1 + q0 + q1 + b0 + b1 + c0 + c1) / 8.0;
            let mut face = |v: [(Vec3, f32); 4], g: f32| {
                let f = v.map(|(p, a)| V { p, uv: self.uv(u0, a, w, p.y), w: self.weigh(sway, q, p), c: shade(g) });
                let n = (f[2].p - f[0].p).cross(f[3].p - f[1].p);
                let c = (f[0].p + f[1].p + f[2].p + f[3].p) * 0.25;
                if n.dot(c - mid) > 0.0 { self.b.quad(f[0], f[1], f[2], f[3]) } else { self.b.quad(f[3], f[2], f[1], f[0]) }
            };
            face([(p0, a0), (q0, a0), (q1, a1), (p1, a1)], 1.0);
            face([(p0, a0), (q0, a0), (c0, a0 + 0.1), (b0, a0 + 0.1)], 0.86);
            face([(p1, a1), (q1, a1), (c1, a1 - 0.1), (b1, a1 - 0.1)], 0.86);
            face([(q0, a0), (q1, a1), (c1, a1), (c0, a0)], 0.62);
            face([(b0, a0), (b1, a1), (c1, a1), (c0, a0)], 0.56);
        }
    }

    /// Hair wound round a finger and let go.
    fn ringlet(&mut self, p: &[Vec3], l: &Lock, q: f32, full: f32, turns: f32) {
        let k = self.k;
        let n = (turns * 2.0).round().max(1.0) as usize;
        let (ox, oy) = Layer::Bottom.at();
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let c = Self::along(p, t);
            let dir = (Self::along(p, (t + 0.05).min(1.0)) - Self::along(p, (t - 0.05).max(0.0))).normalize_or(Vec3::NEG_Y);
            let [a, m, z] = l.w;
            let w = (if t < 0.45 { a + (m - a) * t / 0.45 } else { m + (z - m) * ((t - 0.45) / 0.55).powi(2) }) * k * full;
            let long = p.windows(2).map(|v| (v[1] - v[0]).length()).sum::<f32>() / n as f32;
            // each turn leans the other way from the last
            let lean = if i % 2 == 0 { 0.34 } else { -0.34 } * q;
            let up = -dir;
            let x = up.cross(Vec3::Z).normalize_or(Vec3::X);
            // (one flat side of it to the front)
            let rot = Quat::from_mat3(&Mat3::from_cols(x, up, x.cross(up))) * Quat::from_rotation_z(lean * 0.40) * Quat::from_rotation_y((self.r.f32() - 0.5) * 0.36);
            let g = (255.0 * l.shade * if i % 2 == 0 { 1.0 } else { 0.92 }).clamp(0.0, 255.0) as u8;
            let u = self.r.f32() * 10.0;
            let sway = l.sway;
            // a turn of it: a block with its edges broken, no two of them quite as square
            let (r, h) = (w * 0.5 * (0.94 + 0.13 * self.r.f32()), long * (0.93 + 0.10 * self.r.f32()));
            let slack: [f32; 8] = std::array::from_fn(|_| 0.95 + 0.12 * self.r.f32());
            let me: &Self = self;
            let mut b = Builder::default();
            const N: usize = 8;
            // square, with the corners off
            let corner: [(f32, f32); N] = [(0.70, -1.0), (1.0, -0.70), (1.0, 0.70), (0.70, 1.0), (-0.70, 1.0), (-1.0, 0.70), (-1.0, -0.70), (-0.70, -1.0)];
            let prof = [(0.5f32, 0.78f32), (0.39, 0.98), (0.02, 1.01), (-0.38, 0.99), (-0.5, 0.80)];
            let at = |y: f32, f: f32, j: usize| { let (x, z) = corner[j % N]; let f = f * slack[j % N]; c + rot * Vec3::new(x * r * f, y * h, z * r * f * 0.94) };
            let g8 = |v: f32| { let q = (g as f32 * v).clamp(0.0, 255.0) as u8; [q, q, q, 255] };
            // (its picture is as fine again as that of the rest, and is folded round it)
            let round = 2.0 * (8.0 * r / k) / N as f32;
            let fold = |v: f32| { let t = v.rem_euclid(2.0 * (ROLLED as f32 - 0.6)); if t > ROLLED as f32 - 0.6 { 2.0 * (ROLLED as f32 - 0.6) - t } else { t } };
            let (x0, y0, tall) = ((ox + HAIR.0 + HAIR.2 - ROLLED) as f32 + 0.3, (oy + HAIR.1) as f32, 1.7 * h / k);
            let v0 = (me.v(c.y) * 0.9 - tall * 0.5).clamp(0.3, HAIR.3 as f32 - 0.5 - tall);
            let uv = |a: f32, y: f32| Vec2::new(x0 + fold(u + a * round), y0 + v0 + (0.5 - y) * tall);
            for (i, v) in prof.windows(2).enumerate() {
                let ((ya, ra), (yb, rb)) = (v[0], v[1]);
                for j in 0..N {
                    let mk = |p: Vec3, a: usize, y: f32| V { p, uv: uv(a as f32, y), w: me.weigh(sway, q, p), c: g8(if j % 2 == 1 { 0.94 } else if i == 1 { 1.0 } else { 0.97 }) };
                    b.quad(mk(at(ya, ra, j), j, ya), mk(at(ya, ra, j + 1), j + 1, ya), mk(at(yb, rb, j + 1), j + 1, yb), mk(at(yb, rb, j), j, yb));
                }
            }
            for (y0, f, top) in [(0.5f32, 0.78f32, true), (-0.5, 0.76, false)] {
                let m = c + rot * Vec3::Y * y0 * h;
                let mk = |p: Vec3, a: f32| V { p, uv: uv(a, 0.3), w: me.weigh(sway, q, p), c: g8(if top { 0.96 } else { 0.66 }) };
                for j in (0..N).step_by(2) {
                    let (a, b2, d) = (at(y0, f, j), at(y0, f, j + 1), at(y0, f, j + 2));
                    if top { b.quad(mk(m, 2.0), mk(d, 4.0), mk(b2, 3.0), mk(a, 1.0)) } else { b.quad(mk(m, 2.0), mk(a, 1.0), mk(b2, 3.0), mk(d, 4.0)) }
                }
            }
            self.b.v.extend(b.v);
        }
    }

    fn plait(&mut self, p: &[Vec3], l: &Lock, q: f32, full: f32, n: u8) {
        let k = self.k;
        let long = p.windows(2).map(|v| (v[1] - v[0]).length()).sum::<f32>() / n as f32;
        let (ox, oy) = Layer::Bottom.at();
        for i in 0..n as usize {
            let t = (i as f32 + 0.5) / n as f32;
            let c = Self::along(p, t);
            let dir = (Self::along(p, (t + 0.05).min(1.0)) - Self::along(p, (t - 0.05).max(0.0))).normalize_or(Vec3::NEG_Y);
            let [a, m, z] = l.w;
            let w = (if t < 0.4 { a + (m - a) * t / 0.4 } else { m + (z - m) * (t - 0.4) / 0.6 }) * k * full;
            let up = -dir;
            let x = up.cross(Vec3::Z).normalize_or(Vec3::X);
            let base = Quat::from_mat3(&Mat3::from_cols(x, up, x.cross(up)));
            let sway = l.sway;
            for (s, back) in [(1.0f32, false), (-1.0, false), (if i % 2 == 0 { 1.0 } else { -1.0 }, true)] {
                let rot = base * Quat::from_rotation_z(s * 0.62) * Quat::from_rotation_y(s * 0.35);
                let o = base * Vec3::new(s * w * 0.20, if s > 0.0 { long * 0.22 } else { -long * 0.22 }, if back { w * 0.22 } else { -w * 0.10 });
                let u = (self.r.f32() * (HAIR.2 as f32 - 8.0)).floor();
                let y = self.v(c.y).min(HAIR.3 as f32 - 8.0);
                let g = (255.0 * l.shade * if back { 0.78 } else if s > 0.0 { 1.0 } else { 0.92 }).clamp(0.0, 255.0) as u8;
                let me: &Self = self;
                let mut b = Builder::default();
                b.cut(c + o, Vec3::new(w * 0.62, long * 1.30, w * 0.50), rot, Vec2::new(0.74, 0.84), Vec2::new((ox + HAIR.0) as f32 + u + 0.4, (oy + HAIR.1) as f32 + y), [g, g, g, 255], &|p| me.weigh(sway, q, p));
                self.b.v.extend(b.v);
            }
        }
        // what is left over, under the ribbon
        let (e, d) = (Self::along(p, 1.0), (Self::along(p, 1.0) - Self::along(p, 0.92)).normalize_or(Vec3::NEG_Y));
        for (s, h) in [(-0.35f32, 1.7f32), (0.3, 2.2), (0.0, 2.6)] {
            let w = l.w[2] * k * full;
            let me: &Self = self;
            let mut b = Builder::default();
            b.cut(e + d * h * 0.5 * k + Vec3::X * s * w, Vec3::new(w * 0.42, h * k, w * 0.36), Quat::from_rotation_z(s * 0.4), Vec2::new(0.45, 0.6), Vec2::new((ox + HAIR.0) as f32 + 10.4, (oy + HAIR.1 + HAIR.3) as f32 - 7.5), [226, 226, 226, 255], &|p| me.weigh(l.sway, q, p));
            self.b.v.extend(b.v);
        }
    }
}

/// Colour a wig: strand by strand, as it was dyed, on the picture of an android, which is finer than cloth (`shell::FINE`).
/// `up`: it is put up, and stops above the ears. `old`: 0 new .. 5 it has
/// been out in all weathers.
pub fn dye(c: &mut Canvas, col: Rgb, up: bool, rolled: bool, seed: u64, old: f32) {
    let [l, a, b] = col.lab();
    let h = |v: &[i64]| hash01(seed ^ 0xD7E, v);
    // light hair darkens toward brown and dark hair toward ink; what light there is on it is warm
    let deep = col.mix(Rgb::hex(0x5A2C1C), 0.36).shift(-0.10 - 0.05 * l, 1.06, 0.0);
    let honey = Rgb::hex(0xFFE9B8);
    // thirteen steps of it, six down and six up: the difference between one strand and the next is a small one
    let ramp: [Rgb; 13] = std::array::from_fn(|i| { let d = i as f32 - 6.0; if d < 0.0 { col.mix(deep, (-d / 5.0).min(1.0)) } else { Rgb::from_lab([l + 0.011 * d, a, b + 0.001 * d]).mix(honey, 0.035 * d) } });
    let fine = super::shell::FINE;
    // a strand is one point wide, or two; it is one colour for as long as one can follow it
    let strand = |x: i32, y: i32, down: f32| -> Rgb {
        let x = x as i64;
        let who = if h(&[x.div_euclid(2), 1]) < 0.22 { x.div_euclid(2) * 2 } else { x };
        let n = h(&[who, 2]);
        let long = 16 + (h(&[who, 3]) * 30.0) as i64;
        let part = h(&[who, (y as i64 + (h(&[who, 4]) * 20.0) as i64).div_euclid(long), 5]);
        let mut t = 6.2 + if n < 0.15 { -2.2 } else if n < 0.40 { -1.1 } else if n > 0.91 { 1.7 } else if n > 0.66 { 0.9 } else { 0.0 };
        t += if part < 0.16 { -1.2 } else if part > 0.86 { 1.1 } else { 0.0 };
        t += (1.9 - 8.4 * down).max(-3.6);
        // (here and there one of them ends, or turns over)
        let nick = h(&[x.div_euclid(2), (y as i64 + x * 5).div_euclid(3), 8]);
        t += if nick < 0.030 { -3.2 } else if nick > 0.975 { 1.4 } else { 0.0 };
        // dust, and what the sun has done to it
        let dull = 0.055 * old;
        let c = ramp[t.round().clamp(0.0, 12.0) as usize];
        if dull > 0.02 { c.mix(Rgb::hex(0x8A8074), dull + if h(&[x, y as i64, 6]) < 0.12 * old { 0.10 } else { 0.0 }) } else { c }
    };
    // what is rolled up shows a little of every strand of it and not much of any
    let roll = |x: i32, y: i32, down: f32| -> Rgb {
        let (gx, gy) = (x as i64, y as i64);
        let broad = tile_value(seed ^ 0x2011, x as f32 / 6.0, y as f32 / 5.0, 64) - 0.5;
        let line = h(&[gx, (gy + (h(&[gx, 12]) * 9.0) as i64).div_euclid(6), 13]);
        let bit = h(&[gx.div_euclid(2), gy.div_euclid(2), 14]);
        let one = h(&[gx, gy, 15]);
        let mut t = 7.2 + broad * 8.0 - 2.4 * down;
        t += if line < 0.22 { -1.5 } else if line > 0.82 { 1.5 } else { 0.0 };
        t += if bit < 0.16 { -1.3 } else if bit > 0.86 { 1.2 } else { 0.0 };
        t += if one < 0.045 { -3.4 } else if one > 0.95 { 1.2 } else { 0.0 };
        let c = ramp[t.round().clamp(0.0, 12.0) as usize];
        if old > 0.4 { c.mix(Rgb::hex(0x7A6E60), 0.05 * old + if one < 0.10 * old { 0.16 } else { 0.0 }) } else { c }
    };
    let (ox, oy) = Layer::Bottom.at();
    for y in 0..HAIR.3 * fine {
        for x in 0..HAIR.2 * fine {
            let down = y as f32 / (HAIR.3 * fine) as f32;
            c.set((ox + HAIR.0) * fine + x, (oy + HAIR.1) * fine + y, if rolled && x >= (HAIR.2 - ROLLED) * fine { roll(x, y, down) } else { strand(x, y, down) });
        }
    }
    // what is glued to the skull, ending in a fringe
    each(Part::Head, |t, x, y| {
        for i in 0..fine * fine {
            let (sx, sy) = (i % fine, i / fine);
            let (gx, row) = (t.gx * fine + sx, t.row * fine + sy);
            let rag = (h(&[(t.gx * fine + sx).div_euclid(3) as i64, 41]) * 5.0) as i32;
            let limit = match t.face {
                0 => { let m = t.mid().abs(); if m > 4.8 { 9 + rag } else if m > 3.0 { 5 + rag } else { 3 + rag / 2 } }
                2 => if up { 19 + rag / 2 } else { 24 },
                _ if up => 11 + rag / 2,
                _ => { let front = if t.face == 1 { t.ux } else { t.fw - 1 - t.ux }; if front < 3 { 13 + rag } else if front < 5 { 17 + rag } else { 22 + rag / 3 } }
            };
            let to = ((ox + x) * fine + sx, (oy + y) * fine + sy);
            if row < limit { c.set(to.0, to.1, strand(gx + 7, row, row as f32 / 44.0)) } else { c.put(to.0, to.1, [0; 4]) }
        }
    });
    for y in 0..13 * fine {
        for x in 0..13 * fine {
            c.set((ox + HEAD_TOP.0) * fine + x, (oy + HEAD_TOP.1) * fine + y, strand(x + 31, y, 0.02));
            c.put((ox + HEAD_BOT.0) * fine + x, (oy + HEAD_BOT.1) * fine + y, ramp[0].a(if up { 0 } else { 255 }));
        }
    }
}

/// Put a wig on a head. `hat`: how far down something on the head hides it, in thirteenths from the crown.
/// `keep`: how much of it is left, 0..1; an old one has bald places.
pub fn build(b: &mut Builder, s: &Shape, w: &Wig, c: &Cast, seed: u64, hat: Option<f32>, keep: f32) {
    let k = s.head_h / 13.0;
    let mut m = Comb { b, s, k, top: s.chin + s.head_h * 1.04, span: 27.0 * k, r: Rng::new(seed ^ 0x3116), rolled: w.rolled() };
    let sewn = m.b.v.len();
    if w.cap > 0.0 && keep > 0.45 {
        let t = 0.62 * k * w.cap;
        let from = hat.unwrap_or(0.0).min(5.0);
        let uv = Layer::Bottom.uv(HEAD);
        let sec = |r: f32| { let q = s.head(r); let i = if r < 0.9 { (0.9 - r) * 0.55 * k } else { 0.0 }; crate::body::shape::Sec { hw: s.head_w * 0.5 - i, hf: s.head_d * 0.5 + 0.10 * k - i * 0.12, hb: s.head_d * 0.5 - i, ch: 0.45 * k, y: q.y + (1.0 - r.min(1.0)) * t * 0.85, ..q } };
        m.b.loft(&[&[from][..], &rows(from.max(0.9), 13.0, 2.0)[..]].concat(), &sec, &|_| t, &|_, _| W::one(B::Head), uv, None);
        let (ox, oy) = Layer::Bottom.at();
        let v = |p: (i32, i32)| Vec2::new((ox + p.0) as f32, (oy + p.1) as f32);
        m.b.cap(&sec(from), t, true, W::one(B::Head), v(HEAD_TOP), Vec2::splat(13.0));
        let mut low = s.head(12.6);
        low.cz += low.hb * 0.55;
        low.hf *= 0.42;
        low.hb *= 0.45;
        m.b.cap(&low, t * 0.6, false, W::one(B::Head), v(HEAD_BOT), Vec2::splat(13.0));
        m.b.is_hair(sewn, Hair::Sewn);
    }
    let full = (1.0 + 0.05 * c.girth + 0.05 * c.wig_curl).clamp(0.86, 1.18);
    for (i, l) in w.locks.iter().flat_map(|g| g.iter()).enumerate() {
        // (nothing sticks up through a hat)
        let high = l.p.iter().map(|p| p[1]).fold(0.0f32, f32::max);
        if hat.is_some_and(|h| h > 1.0 && high > 14.8) {
            continue;
        }
        for q in if l.pair { &[1.0f32, -1.0][..] } else { &[1.0f32][..] } {
            if hash01(seed, &[i as i64, *q as i64, 0xBA1D]) <= keep {
                let at = m.b.v.len();
                m.lock(l, *q, full, c.wig_curl, c.wig_long);
                m.b.is_hair(at, Hair::Lock);
            }
        }
    }
}

/// How far down a hat comes in front, and how far round the sides, in thirteenths of the head from the crown (`body::build::hat_mesh`). Nothing, of what only sits on top.
pub fn edge(hat: Form) -> Option<(f32, f32)> {
    Some(match hat {
        Form::Headset | Form::Crown | Form::Lobes | Form::Folded => return None,
        Form::Beret => (0.9, 0.9),
        Form::WideBrim | Form::Straw | Form::Fedora | Form::Tricorn | Form::TopHat => (1.9, 1.9),
        Form::Beanie => (4.4, 4.4),
        Form::Bonnet | Form::Coif | Form::HoodUp => (1.6, 11.6),
        Form::Helmet => (3.6, 3.6),
        Form::Hard | Form::Kabuto => (3.8, 3.8),
        _ => (3.4, 3.4),
    })
}
/// Whatever hair there is on a head that has a hat put on it: under the hat it lies flat on the skull, and below the edge of it it stands out again as it likes. (A wig is a good
/// deal larger than hair, and would come through the brim.)
pub fn press(b: &mut Builder, s: &Shape, hat: Form) {
    let Some((front, round)) = edge(hat) else { return };
    let k = s.head_h / 13.0;
    let crown = s.chin + s.head_h;
    for (from, to, _) in b.hair.clone() {
        for v in &mut b.v[from as usize..to as usize] {
            let r = (crown - v.p.y) / k;
            let q = s.head(r.clamp(0.0, 13.0));
            let (dx, dz) = (v.p.x - q.cx, v.p.z - q.cz);
            // (a hair's breadth under the skin of it: from there to where it comes out again it goes under the edge, and not through it)
            let (hw, hd) = (q.hw - 0.3 * k, if dz < 0.0 { q.hf } else { q.hb } - 0.3 * k);
            let face = dz < -0.9 * hd && dx.abs() < 0.92 * hw;
            // (it takes a finger's breadth to come out again)
            let u = ((if face { front } else { round } + 0.9 - r) / 0.9).clamp(0.0, 1.0);
            let over = (dx.abs() / hw).max(dz.abs() / hd);
            if u <= 0.0 {
                continue;
            }
            if over > 1.0 {
                let m = 1.0 + (1.0 / over - 1.0) * u;
                (v.p.x, v.p.z) = (q.cx + dx * m, q.cz + dz * m);
            }
            v.p.y = v.p.y.min(crown + 0.35 * k);
        }
    }
}

/// Locks by themselves, to go with a wig or in place of one: for whoever has hair of more than one colour. They are combed and
/// dyed like any others; what `tint` says of a place is laid over that. `keep` as for `build`.
#[allow(clippy::too_many_arguments)]
pub fn strands(b: &mut Builder, s: &Shape, locks: &[&[Lock]], rolled: bool, c: &Cast, seed: u64, keep: f32, tint: &dyn Fn(Vec3) -> [u8; 3]) {
    let k = s.head_h / 13.0;
    let from = b.v.len();
    let mut m = Comb { b, s, k, top: s.chin + s.head_h * 1.04, span: 27.0 * k, r: Rng::new(seed ^ 0x7136), rolled };
    let full = (1.0 + 0.05 * c.girth + 0.05 * c.wig_curl).clamp(0.86, 1.18);
    for (i, l) in locks.iter().flat_map(|g| g.iter()).enumerate() {
        for q in if l.pair { &[1.0f32, -1.0][..] } else { &[1.0f32][..] } {
            if hash01(seed, &[i as i64, *q as i64, 0xBA1E]) <= keep {
                let at = m.b.v.len();
                m.lock(l, *q, full, c.wig_curl, c.wig_long);
                m.b.is_hair(at, Hair::Lock);
            }
        }
    }
    for v in &mut b.v[from..] {
        let t = tint(v.p);
        for i in 0..3 {
            v.c[i] = (v.c[i] as u16 * t[i] as u16 / 255) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{book, Class};
    use super::*;

    /// Every lock of every wig has somewhere to go and takes no more than it must to be drawn.
    #[test]
    fn wigs_are_whole() {
        for m in book::models(Class::Nandroid) {
            let book::Art::Nan(a) = m.art else { panic!("{}", m.id) };
            let s = m.build.shape(0.0, 0.0);
            let mut b = Builder::default();
            build(&mut b, &s, a.wig, &Cast::plain(), 3, None, 1.0);
            let n = b.v.len() / 4;
            assert!((150..5200).contains(&n), "{}: {n} faces of hair", m.id);
            for v in &b.v {
                assert!(v.p.is_finite() && v.p.length() < 130.0, "{}: {:?}", m.id, v.p);
                let (x, y) = (v.uv.x, v.uv.y);
                assert!((-0.1..256.1).contains(&x) && (-0.1..256.1).contains(&y), "{}: off the picture at {x} {y}", m.id);
            }
            for l in a.wig.locks.iter().flat_map(|g| g.iter()) {
                assert!(l.p.len() >= 2 && l.w.iter().all(|w| *w > 0.1 && *w < 14.0) && l.shade > 0.4, "{}", m.id);
            }
        }
    }
}
