//! The yard: what labouring androids are put together out of, and nobody else has a use for.
//!
//! The bench in a parlour has balls and polished rings on it. Here there is plate, cut square, broken at the edges and
//! bolted on; rams that go from one thing to another and push; eyes to lift by; chain, cages, tread, stripes to keep people
//! off. Things are put down by a place (`At`): so far out from the middle, so far up, so far back, in texels of whatever
//! body it is, and a left one is drawn by the same line as a right one.
//!
//! What is painted is said in half texels (`Pt`), because that is how finely a shell is painted; and a face that is made of
//! lamps says how bright each point of it is, and whether that can be seen in the dark (`light`).

use super::book::Badge;
use super::kit::*;
use super::shell::{self, Coat, Ink, Stuff};
use super::visage::Mask;
use super::Seat;
use crate::body::face::{FaceState, FACE};
use crate::body::mesh::*;
use crate::body::paint::{unwrap, Layer, Part, Tx, GLOW};
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::noise::tile_value;
use crate::rng::hash01;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

/// Out from the middle, up, back.
pub type P = [f32; 3];
pub fn v3(p: P) -> Vec3 {
    Vec3::from(p)
}

// ---------------------------------------------------------------- places

/// A place to put things: where it is, how large a texel is there, which way is out, how it is turned, and what carries it.
#[derive(Clone, Copy)]
pub struct At { pub o: Vec3, pub u: f32, pub m: f32, pub q: Quat, pub w: W }
/// Which side of a thing something is written on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum On { Front, Back, Out, In }

impl At {
    pub fn new(o: Vec3, u: f32, m: f32, b: B) -> At {
        At { o, u, m, q: Quat::IDENTITY, w: W::one(b) }
    }
    pub fn d(&self, v: P) -> Vec3 {
        self.q * Vec3::new(v[0] * self.m, v[1], v[2])
    }
    pub fn p(&self, v: P) -> Vec3 {
        self.o + self.d(v) * self.u
    }
    pub fn to(&self, v: P) -> At {
        At { o: self.p(v), ..*self }
    }
    pub fn on(&self, b: B) -> At {
        At { w: W::one(b), ..*self }
    }
    /// The same place, counted out to the other side.
    pub fn flip(&self, m: f32) -> At {
        At { m, ..*self }
    }
    /// Turned about its own axes, in degrees: a thing that hangs swings forward with `x`, its front turns in with `y`, and it
    /// swings outward with `z`.
    pub fn turn(&self, x: f32, y: f32, z: f32) -> At {
        At { q: self.q * ry(y * self.m) * rx(x) * rz(z * self.m), ..*self }
    }
    /// A little askew, if it is the kind of thing that works loose and it is old enough for that.
    pub fn slack(&self, k: &Kit, n: i64) -> At {
        let a = shell::age(&k.l);
        let h = |i: i64| hash01(k.l.seed as u64 ^ 0x5ACC, &[n, i]);
        if a < 2.2 || h(0) > (a - 1.6) * 0.30 { *self } else { self.turn((h(1) - 0.5) * 9.0 * (a - 1.4), 0.0, (h(2) - 0.4) * 9.0 * (a - 1.4)) }
    }

    // ---------------------------------------------------------------- what is put there
    /// A block with its edges broken: its middle, its size, what is off the edges.
    pub fn block(&self, k: &mut Kit, c: P, s: P, b: f32, d: Dab) {
        k.block(self.p(c), v3(s) * self.u, self.q, b * self.u, d, self.w)
    }
    /// One with sharp edges.
    pub fn slab(&self, k: &mut Kit, c: P, s: P, d: Dab) {
        k.plate(self.p(c), v3(s) * self.u, self.q, d, self.w)
    }
    /// The same, its lower end wider or narrower than its upper one.
    pub fn wedge(&self, k: &mut Kit, c: P, s: P, taper: [f32; 2], d: Dab) {
        k.wedge(self.p(c), v3(s) * self.u, self.q, taper.into(), d, self.w)
    }
    /// Eight-sided slices from the top down: how high, half as wide, half as deep, how far out and how far back.
    pub fn hull(&self, k: &mut Kit, c: P, p: &[[f32; 5]], ch: f32, d: Dab) {
        let u = self.u;
        let v: Vec<[f32; 5]> = p.iter().map(|q| [q[0] * u, q[1] * u, q[2] * u, q[3] * u * self.m, q[4] * u]).collect();
        let w = self.w;
        k.hull(self.p(c), self.q, &v, ch, d, &move |_| w)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn hub(&self, k: &mut Kit, c: P, axis: P, r: f32, long: f32, n: usize, d: Dab, cap: Dab) {
        k.hub(self.p(c), self.d(axis), r * self.u, long * self.u, n, d, cap, self.w)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn cone(&self, k: &mut Kit, a: P, b: P, ra: f32, rb: f32, n: usize, d: Dab, cap: Dab) {
        k.cone(self.p(a), self.p(b), ra * self.u, rb * self.u, n, d, cap, self.w)
    }
    pub fn rod(&self, k: &mut Kit, a: P, b: P, r: f32, d: Dab) {
        k.rod(self.p(a), self.p(b), r * self.u, d, self.w)
    }
    pub fn hose(&self, k: &mut Kit, p: &[P], r: f32, d: Dab) {
        let v: Vec<Vec3> = p.iter().map(|q| self.p(*q)).collect();
        let w = self.w;
        k.hose(&v, r * self.u, d, &move |_| w)
    }
    /// 0 red, 1 blue, 2 yellow, 3 green.
    pub fn cable(&self, k: &mut Kit, p: &[P], r: f32, colour: usize) {
        let v: Vec<Vec3> = p.iter().map(|q| self.p(*q)).collect();
        let w = self.w;
        k.cable(&v, r * self.u, colour, &move |_| w)
    }
    pub fn bolt(&self, k: &mut Kit, c: P, out: P, r: f32, d: Dab) {
        k.bolt(self.p(c), self.d(out), r * self.u, d, self.w)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn bolts(&self, k: &mut Kit, a: P, b: P, n: usize, out: P, r: f32, d: Dab) {
        k.bolts(self.p(a), self.p(b), n, self.d(out), r * self.u, d, self.w)
    }
    /// Turned on a lathe, round an axis that stands upright here: how high, and how far out.
    pub fn lathe(&self, k: &mut Kit, c: P, p: &[(f32, f32)], n: usize, d: Dab) {
        let v: Vec<(f32, f32)> = p.iter().map(|q| (q.0 * self.u, q.1 * self.u)).collect();
        k.lathe(self.p(c), self.q, &v, n, d, self.w)
    }
    /// An eight-sided plate with a broken rim that lies against something and looks along `out`.
    #[allow(clippy::too_many_arguments)]
    pub fn boss(&self, k: &mut Kit, c: P, out: P, high: f32, wide: f32, thick: f32, rim: f32, d: Dab) {
        let u = self.u;
        k.boss(self.p(c), self.d(out), high * u, wide * u, thick * u, rim * u, d, self.w)
    }
    /// A ring to put a hook through, in `n` straight pieces.
    #[allow(clippy::too_many_arguments)]
    pub fn eye(&self, k: &mut Kit, c: P, axis: P, r: f32, thick: f32, n: usize, d: Dab) {
        self.arc(k, c, axis, r, thick, n, 0.0, 1.0, d)
    }
    /// Part of one: from so far round to so far round, 0..1.
    #[allow(clippy::too_many_arguments)]
    pub fn arc(&self, k: &mut Kit, c: P, axis: P, r: f32, thick: f32, n: usize, from: f32, to: f32, d: Dab) {
        let (o, q, u) = (self.p(c), along(self.d(axis)), self.u);
        let at = |i: usize| { let g = (from + (to - from) * i as f32 / n as f32) * TAU; o + q * Vec3::new(g.sin(), 0.0, g.cos()) * r * u };
        for i in 0..n {
            let (a, b) = (at(i), at(i + 1));
            let y = (b - a).normalize_or(Vec3::Y);
            k.plate((a + b) * 0.5, Vec3::new(thick * u, (b - a).length() + thick * u * 0.45, thick * u), facing(y, (a + b) * 0.5 - o), d, self.w);
        }
    }
    /// Two posts and a bar between them, standing `out` off whatever they are on.
    pub fn handle(&self, k: &mut Kit, a: P, b: P, out: P, r: f32, d: Dab) {
        let up = |p: P| [p[0] + out[0], p[1] + out[1], p[2] + out[2]];
        self.rod(k, a, up(a), r, d);
        self.rod(k, b, up(b), r, d);
        let n = (v3(b) - v3(a)).normalize_or(Vec3::Y) * r;
        self.rod(k, (v3(up(a)) - n).into(), (v3(up(b)) + n).into(), r * 1.08, d);
    }
    /// Links of a chain along some points: every other one on edge.
    pub fn chain(&self, k: &mut Kit, p: &[P], size: f32, d: Dab) {
        let v: Vec<Vec3> = p.iter().map(|q| self.p(*q)).collect();
        let step = size * 0.92 * self.u;
        let (mut left, mut n) = (0.0f32, 0);
        for s in v.windows(2) {
            let (dir, long) = ((s[1] - s[0]).normalize_or(Vec3::NEG_Y), (s[1] - s[0]).length());
            let mut t = left;
            while t < long {
                let c = s[0] + dir * t;
                let q = along(dir) * Quat::from_rotation_y(if n % 2 == 0 { 0.0 } else { std::f32::consts::FRAC_PI_2 });
                k.plate(c, Vec3::new(size * 0.72, size * 1.10, size * 0.26) * self.u, q, d, self.w);
                k.plate(c, Vec3::new(size * 0.26, size * 0.56, size * 0.30) * self.u, q, Dab::Black, self.w);
                t += step;
                n += 1;
            }
            left = t - long;
        }
    }
    /// A strap along some points, so wide in the direction `wide` and hardly thicker than nothing.
    pub fn strap(&self, k: &mut Kit, p: &[P], wide: P, broad: f32, d: Dab) {
        let across = self.d(wide).normalize_or(Vec3::X);
        for s in p.windows(2) {
            let (a, b) = (self.p(s[0]), self.p(s[1]));
            let y = (a - b).normalize_or(Vec3::Y);
            let z = across.cross(y).normalize_or(Vec3::Z);
            let q = Quat::from_mat3(&glam::Mat3::from_cols(y.cross(z), y, z));
            k.plate((a + b) * 0.5, Vec3::new(broad * self.u, (a - b).length() + 0.12 * self.u, 0.22 * self.u), q, d, self.w);
        }
    }
    /// A flat piece cut to an outline: its corners in turn, out and up, all of them on a line of sight to the middle. So thick
    /// from front to back, and the front edge broken.
    pub fn sheet(&self, k: &mut Kit, c: P, line: &[[f32; 2]], thick: f32, bevel: f32, d: Dab) {
        let n = line.len();
        let mid = line.iter().fold([0.0f32; 2], |a, p| [a[0] + p[0] / n as f32, a[1] + p[1] / n as f32]);
        let ring = |z: f32, inn: f32| -> Vec<Vec3> { line.iter().map(|p| { let (x, y) = (p[0] - mid[0], p[1] - mid[1]); let s = 1.0 - (inn / x.hypot(y).max(0.01)).min(0.9); self.p([c[0] + mid[0] + x * s, c[1] + mid[1] + y * s, c[2] + z]) }).collect() };
        let (lo, hi) = line.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(l, h), p| ([l[0].min(p[0]), l[1].min(p[1])], [h[0].max(p[0]), h[1].max(p[1])]));
        let size = [(hi[0] - lo[0]).max(0.01), (hi[1] - lo[1]).max(0.01)];
        let uv = k.dab(d);
        let tx = |p: &[f32; 2]| uv + Vec2::new((p[0] - lo[0]) / size[0] * (size[0] * self.u).min(6.8), (hi[1] - p[1]) / size[1] * (size[1] * self.u).min(6.8));
        let h = thick * 0.5;
        let front = self.q * Vec3::NEG_Z;
        let mut rings = vec![ring(-h, bevel), ring(h, 0.0)];
        if bevel > 0.0 {
            rings.insert(1, ring(-h + bevel, 0.0));
        }
        let o = self.p([c[0] + mid[0], c[1] + mid[1], c[2]]);
        for r in rings.windows(2) {
            for i in 0..n {
                let j = (i + 1) % n;
                let out = (r[0][i] + r[0][j]) * 0.5 - o;
                let (a, b) = (tx(&line[i]), tx(&line[j]));
                let lip = Vec2::new(0.0, 0.3);
                k.flat([r[0][i], r[1][i], r[1][j], r[0][j]], [a, a + lip, b + lip, b], out - front * out.dot(front) * 0.99 + if bevel > 0.0 { front * 0.01 } else { Vec3::ZERO }, self.w, WHITE);
            }
        }
        for (r, out) in [(&rings[0], front), (&rings[rings.len() - 1], -front)] {
            let c = r.iter().copied().sum::<Vec3>() / n as f32;
            let mut i = 0;
            while i < n {
                let (a, b) = ((i + 1) % n, (i + 2).min(n) % n);
                k.flat([c, r[i], r[a], r[b]], [tx(&mid), tx(&line[i]), tx(&line[a]), tx(&line[b])], out, self.w, WHITE);
                i += 2;
            }
        }
    }

    // ---------------------------------------------------------------- what is written on it
    /// Right and up, as whoever reads that side of it has them.
    pub fn read(&self, f: On) -> (Vec3, Vec3) {
        let r = match f { On::Front => Vec3::NEG_X, On::Back => Vec3::X, On::Out => Vec3::new(0.0, 0.0, -self.m), On::In => Vec3::new(0.0, 0.0, self.m) };
        (self.q * r, self.q * Vec3::Y)
    }
    pub fn say(&self, k: &mut Kit, s: &str, c: P, f: On, high: f32, d: Dab) {
        let (r, u) = self.read(f);
        k.stencil(s, self.p(c), r, u, high * self.u, d, self.w)
    }
    pub fn badge(&self, k: &mut Kit, b: Badge, c: P, f: On, wide: f32, d: Dab, light: Dab) {
        let (r, u) = self.read(f);
        k.emblem(b, self.p(c), r, u, wide * self.u, d, light, self.w)
    }
    /// Slots to breathe through, one above the other.
    #[allow(clippy::too_many_arguments)]
    pub fn slots(&self, k: &mut Kit, c: P, f: On, wide: f32, high: f32, n: usize, d: Dab) {
        let (r, u) = self.read(f);
        k.slots(self.p(c), r, u, wide * self.u, high * self.u, n, d, self.w)
    }
    /// A piece of the part's own sheet laid flat on it: `from` is its corner there and its size, in half texels, and `wide`
    /// how wide it is here.
    pub fn decal(&self, k: &mut Kit, c: P, f: On, wide: f32, from: [i32; 4]) {
        let (r, u) = self.read(f);
        self.lay(k, c, r, u, wide, from)
    }
    pub fn lay(&self, k: &mut Kit, c: P, r: Vec3, u: Vec3, wide: f32, from: [i32; 4]) {
        let (x0, y0, ..) = sheet(k.seat);
        let [x, y, w, h] = from.map(|v| v as f32 * 0.5);
        let (o, out) = (self.p(c), r.cross(u));
        let (a, b) = (wide * 0.5 * self.u, wide * 0.5 * self.u * h / w);
        let at = |i: f32, j: f32| o + r * (i * a) + u * (j * b) + out * 0.045 * k.k;
        let e = 0.02;
        let (l, t) = (x0 as f32 + x, y0 as f32 + y);
        k.flat([at(-1.0, 1.0), at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0)], [Vec2::new(l + e, t + e), Vec2::new(l + e, t + h - e), Vec2::new(l + w - e, t + h - e), Vec2::new(l + w - e, t + e)], out, self.w, WHITE);
    }
}

/// Between one carrier and another.
pub fn blend(a: W, b: W, t: f32) -> W {
    if a == b { a } else { W::mix(B::from_index(a.0[0].0 as usize), B::from_index(b.0[0].0 as usize), t) }
}

/// What pushes: a sleeve and a bright rod, with an eye at either end. It stays on both of the things it goes between,
/// however they stand to each other.
#[allow(clippy::too_many_arguments)]
pub fn ram(k: &mut Kit, a: Vec3, b: Vec3, r: f32, sleeve: Dab, wa: W, wb: W) {
    let m = |t: f32| blend(wa, wb, t);
    let mid = a.lerp(b, 0.56);
    k.cone2(a, mid, r, r, 8, sleeve, Dab::JointDark, m(0.0), m(0.56));
    k.cone2(a.lerp(b, 0.50), b, r * 0.54, r * 0.54, 6, Dab::Joint, Dab::Joint, m(0.5), m(1.0));
    k.hub(mid, a - b, r * 1.22, r * 0.60, 8, Dab::JointDark, Dab::JointDark, m(0.56));
    let across = (a - b).cross(Vec3::Z).normalize_or(Vec3::X);
    k.hub(a, across, r * 1.05, r * 1.7, 6, Dab::JointDark, Dab::Joint, wa);
    k.hub(b, across, r * 0.92, r * 1.5, 6, Dab::JointDark, Dab::Joint, wb);
}
/// The rod one box hangs from another by: a collar, bright steel, and a wire that goes the same way.
pub fn link(k: &mut Kit, a: Vec3, b: Vec3, r: f32, side: f32, w: W) {
    k.cone(a, a.lerp(b, 0.42), r * 1.30, r * 1.30, 8, Dab::JointDark, Dab::JointDark, w);
    k.cone(a.lerp(b, 0.40), b, r, r, 8, Dab::Joint, Dab::Joint, w);
    let o = Vec3::new(-side * r * 1.16, 0.0, -r * 0.35);
    k.cable(&[a + o, a.lerp(b, 0.5) + o * 1.08, b + o], r * 0.16, 0, &move |_| w);
}

// ---------------------------------------------------------------- boxes

/// How a box is cut: what is off its corners, as a share of its smaller half, and how far down (in rows) and how far in (in
/// texels) its upper and its lower edge are broken.
#[derive(Clone, Copy)]
pub struct Cut { pub corner: f32, pub top: [f32; 2], pub low: [f32; 2] }
pub const CUT: Cut = Cut { corner: 0.32, top: [0.60, 0.55], low: [0.90, 0.75] };
pub const fn cut(corner: f32, top: [f32; 2], low: [f32; 2]) -> Cut {
    Cut { corner, top, low }
}

/// A box of plate along a limb or a trunk, from row to row, painted by the texel. `f` has a hand in every cross-section of it
/// first: narrower, further out, higher.
pub fn case(k: &mut Kit, part: Part, [r0, r1]: [f32; 2], c: Cut, f: &dyn Fn(Sec, f32) -> Sec, w: W, lids: [Dab; 2]) {
    let (s, side, u) = (k.s, k.side(), k.k);
    let sec = |r: f32| Kit::cast(f(match part { Part::Torso | Part::Skirt => s.torso(r), Part::Leg(_) => s.leg(side, r), Part::Arm(_) => s.arm(side, r), Part::Neck => s.neck(r), _ => s.head(r) }, r), c.corner, 0.0);
    let (a, b) = (r0 + c.top[0], r1 - c.low[0]);
    let mut at = vec![r0];
    at.extend(rows(a, b, 3.2));
    at.push(r1);
    let t = |r: f32| if r < r0 + 0.01 { -c.top[1] * u } else if r > r1 - 0.01 { -c.low[1] * u } else { 0.0 };
    let uv = Layer::Skin.uv(unwrap(part));
    k.b.loft(&at, &sec, &t, &|_, _| w, uv, None);
    if shell::open(&k.l) {
        // it is dark in there
        let n = k.b.v.len();
        k.b.loft(&at, &sec, &|r| t(r) - 0.13 * u, &|_, _| w, uv, None);
        k.b.v[n..].iter_mut().for_each(|v| v.c = [34, 31, 30, 255]);
    }
    if shell::age(&k.l) < 3.3 {
        k.lid_of(&sec(r0), t(r0), true, lids[0], w);
        k.lid_of(&sec(r1), t(r1), false, lids[1], w);
    }
}
pub const LIDS: [Dab; 2] = [Dab::ShellLight, Dab::ShellDark];
pub fn same(q: Sec, _: f32) -> Sec {
    q
}

/// Is the `n`th of whatever can come off still there? All of it is, until it is failing.
pub fn kept(k: &Kit, n: i64) -> bool {
    let a = shell::age(&k.l);
    a < 2.4 || hash01(k.l.seed as u64 ^ 0x10057, &[n]) > (a - 2.4) * 0.34 + 0.02
}

/// Whatever `f` cuts from the last dab of a part is cut from one of the squares on its sheet instead (`coat`).
pub fn square(k: &mut Kit, n: usize, f: impl FnOnce(&mut Kit)) {
    let from = k.b.v.len();
    f(k);
    let (a, b) = (k.dab(Dab::Own), square_at(k.seat, n));
    let to = Vec2::new(b.0 as f32 * 0.5 + 0.5, b.1 as f32 * 0.5 + 0.5);
    for v in &mut k.b.v[from..] {
        if (a.x - 0.6..a.x + 7.5).contains(&v.uv.x) && (a.y - 0.6..a.y + 7.5).contains(&v.uv.y) {
            v.uv += to - a;
        }
    }
}
/// How many of those there are, and where, in half texels of the skin layer.
pub const fn squares(s: Seat) -> usize {
    match s { Seat::Torso => 4, Seat::ArmL | Seat::ArmR => 1, _ => 2 }
}
fn square_at(s: Seat, n: usize) -> (i32, i32) {
    let (x, y, w, _) = sheet(s);
    let n = n as i32;
    let (dx, dy) = match s { Seat::Torso => (w - 16 + n % 2 * 8, n / 2 * 8), Seat::Head => (w - 16 + n % 2 * 8, 0), Seat::ArmL | Seat::ArmR => (w - 8, 0), _ => (w - 8, n % 2 * 8) };
    ((x + dx) * 2, (y + dy) * 2)
}
/// What is left of a sheet for pictures, in half texels.
pub const fn room(s: Seat) -> (i32, i32) {
    match s { Seat::Torso => (88, 42), Seat::Head => (68, 28), Seat::ArmL | Seat::ArmR => (28, 20), _ => (48, 40) }
}

// ---------------------------------------------------------------- paint

/// A point of a shell: which face of it (0 in front, 2 behind), and in half texels how far right of the middle of that face as
/// one looks at it, how far down, and how far round.
#[derive(Clone, Copy)]
pub struct Pt { pub f: u8, pub x: i32, pub y: i32, pub g: i32, pub half: i32, pub out: bool, pub inner: bool }
pub fn pt(t: &Tx) -> Pt {
    let inner = t.inner();
    Pt { f: t.face, x: t.ux * 2 + t.sub[0] - t.fw, y: t.row * 2 + t.sub[1], g: t.gx * 2 + t.sub[0], half: t.fw, out: t.face % 2 == 1 && !inner, inner }
}
impl Pt {
    /// How far from the middle of its face, whichever way.
    pub fn a(&self) -> i32 {
        if self.x >= 0 { self.x } else { -1 - self.x }
    }
    /// How far from the edge of it.
    pub fn e(&self) -> i32 {
        self.half - 1 - self.a()
    }
    pub fn within(&self, x0: i32, x1: i32, y0: i32, y1: i32) -> bool {
        (x0..x1).contains(&self.x) && (y0..y1).contains(&self.y)
    }
    /// How far inside a rectangle, or less than nought: 0 on its outermost line.
    pub fn deep(&self, x0: i32, x1: i32, y0: i32, y1: i32) -> i32 {
        (self.x - x0).min(x1 - 1 - self.x).min(self.y - y0).min(y1 - 1 - self.y)
    }
    /// Is there anything of a line of writing here, its middle at `x` and its top at `y`, `n` points to every one of a letter's?
    pub fn text(&self, s: &str, x: i32, y: i32, n: i32) -> bool {
        let l = shell::long(s) * n;
        shell::written(s, (self.x - x + l / 2).div_euclid(n), (self.y - y).div_euclid(n))
    }
}
pub fn enamel(c: Rgb) -> Ink {
    Ink::new(c, Stuff::Enamel)
}
pub fn ink(c: u32, s: Stuff) -> Ink {
    Ink::new(Rgb::hex(c), s)
}
/// Slanting bars, `n` wide.
pub fn bars(x: i32, y: i32, n: i32) -> bool {
    (x + y).rem_euclid(2 * n) < n
}
/// Tread plate: how much lighter or darker, for the little ridges on it that lie this way and that.
pub fn tread(x: i32, y: i32) -> f32 {
    let (i, j, a, b) = (x.div_euclid(3), y.div_euclid(3), x.rem_euclid(3), y.rem_euclid(3));
    if (i + j) % 2 == 0 { if a == b { 1.3 } else if a == b + 1 { -0.8 } else { 0.0 } } else if a + b == 2 { 1.3 } else if a + b == 3 { -0.8 } else { 0.0 }
}
/// Courses of brick, `w` by `h`, every other one half a brick along: is this mortar, and if not, which brick is it?
pub fn courses(x: i32, y: i32, w: i32, h: i32) -> Option<(i32, i32)> {
    let r = y.div_euclid(h);
    let x = x + if r.rem_euclid(2) == 1 { w / 2 } else { 0 };
    if y.rem_euclid(h) == h - 1 || x.rem_euclid(w) == w - 1 { None } else { Some((x.div_euclid(w), r)) }
}
/// The head of a rivet and the shade under it, every `n` points along a line: 1 the rivet, 2 the shade.
pub fn rivet(along: i32, off: i32, n: i32) -> i32 {
    if off == 0 && along.rem_euclid(n) == n / 2 { 1 } else if off == 1 && along.rem_euclid(n) == n / 2 { 2 } else { 0 }
}
/// Something that has run down from above and dried: how far down a point is allowed to be wet, at each place along.
pub fn run(seed: u64, x: i32, long: f32) -> f32 {
    let h = |k: i64| hash01(seed, &[x.div_euclid(2) as i64, k]);
    long * (0.25 + 0.75 * h(1).powi(2)) + (h(2) - 0.5) * 1.6
}
/// Moss, crust, soot: is there any of it at a point? `much` 0..1.
pub fn patch(seed: u64, x: i32, y: i32, size: f32, much: f32) -> bool {
    tile_value(seed ^ 0x3055, x.div_euclid(2) as f32 * 2.0 / size, y.div_euclid(2) as f32 * 2.0 / size, 64) * 0.72 + hash01(seed, &[x.div_euclid(2) as i64, y.div_euclid(2) as i64, 88]) * 0.28 < much
}
/// A little picture drawn in letters: what stands for what is in `key`, and whatever is not in it is not there.
pub fn picture(rows: &[&str], key: &[(char, u32)], x: i32, y: i32) -> Option<Rgb> {
    if x < 0 || y < 0 {
        return None;
    }
    let c = rows.get(y as usize)?.as_bytes().get(x as usize).copied()? as char;
    key.iter().find(|k| k.0 == c).map(|k| Rgb::hex(k.1))
}

/// Everything there is to paint on a part: its shells (`body` is told which, and the point), its sixteen dabs with the last
/// of them `own`, and its sheet, which has room for pictures (`pics`) and at the end of it a few squares to cut things out
/// of (`cloth`: which, and the point, 0..16 each way).
#[allow(clippy::too_many_arguments)]
pub fn coat(c: &mut Canvas, q: &Coat, seat: Seat, stuff: Stuff, own: (u32, Stuff), body: &dyn Fn(Part, Pt) -> Ink, pics: &dyn Fn(i32, i32) -> Option<Ink>, cloth: &dyn Fn(usize, i32, i32) -> Option<Ink>) {
    let sd = seat.side() as i8;
    let parts: &[Part] = match seat { Seat::Head => &[Part::Head], Seat::Torso => &[Part::Torso, Part::Neck], Seat::ArmL | Seat::ArmR => &[Part::Arm(0), Part::Hand(0)], _ => &[Part::Leg(0), Part::Foot(0)] };
    for p in parts {
        let p = match p { Part::Arm(_) => Part::Arm(sd), Part::Hand(_) => Part::Hand(sd), Part::Leg(_) => Part::Leg(sd), Part::Foot(_) => Part::Foot(sd), p => *p };
        q.part(c, p, &|t| body(p, pt(t)));
    }
    if seat == Seat::Head {
        q.crown(c, &|x, y, top| body(Part::Head, Pt { f: if top { 4 } else { 5 }, x: x * 2 - 13, y: y * 2 - 13, g: 0, half: 13, out: false, inner: false }));
    }
    q.dabs(c, seat, stuff, Rgb::hex(own.0));
    q.own(c, seat, Rgb::hex(own.0), own.1);
    let (x0, y0, ..) = sheet(seat);
    let (w, h) = room(seat);
    q.sheet(c, seat, &|x, y| {
        for n in 0..squares(seat) {
            let (sx, sy) = square_at(seat, n);
            let (i, j) = (x + x0 * 2 - sx, y + y0 * 2 - sy);
            if (0..16).contains(&i) && (0..16).contains(&j) {
                return cloth(n, i, j);
            }
        }
        if x < w && y < h { pics(x, y) } else { None }
    });
}
pub fn no_pics(_: i32, _: i32) -> Option<Ink> {
    None
}
pub fn no_cloth(_: usize, _: i32, _: i32) -> Option<Ink> {
    None
}

// ---------------------------------------------------------------- faces of lamps and plate

/// What there is to show, for whoever has to show it with a shutter and a bulb.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub on: bool,
    /// how far open either is: 0 shut, 1 as usual, 1.25 as far as it goes. Their right first, which is on the left of the picture
    pub lid: [f32; 2],
    /// -1 woe .. 1 wrath, each
    pub slant: [f32; 2],
    /// -1..1 to the right of whoever looks at it, and up
    pub gaze: [f32; 2],
    pub smile: f32,
    pub open: f32,
    pub wide: f32,
    pub teeth: f32,
    pub tears: f32,
    /// 0 .. 1: wide open, and not for joy
    pub fear: f32,
    /// 0 .. 1: shut tight against something
    pub pain: f32,
    /// how bright it burns: 1 full .. 0 out
    pub power: f32,
    pub age: f32,
    pub clock: f32,
}
pub fn look(m: &Mask, st: &FaceState) -> Look {
    let lid = [0, 1].map(|i| (st.lid[i] * (1.0 - 0.45 * st.squint[i].clamp(0.0, 1.0)) * (1.0 - 0.22 * st.tired)).clamp(0.0, 1.25));
    let slant = st.furrow.map(|f| f.clamp(-1.0, 1.0));
    let (l, s) = ((lid[0] + lid[1]) * 0.5, (slant[0] + slant[1]) * 0.5);
    let a = m.age();
    let low = ((0.16 - m.charge) / 0.16).clamp(0.0, 1.0);
    let flick = if low > 0.0 || a > 2.6 { 0.12 * ((st.clock * 11.0).sin() * (st.clock * 4.7 + m.seed as f32 % 7.0).sin()).max(0.0) } else { 0.0 };
    Look {
        on: m.on, lid, slant, gaze: [(st.gaze[0][0] + st.gaze[1][0]) * 0.5, (st.gaze[0][1] + st.gaze[1][1]) * 0.5], smile: st.smile, open: st.open.clamp(0.0, 1.0), wide: st.wide, teeth: st.teeth, tears: st.tears,
        fear: ((l - 1.04) * 6.0).clamp(0.0, 1.0) * (0.35 - s).clamp(0.0, 1.0).max(if st.smile < 0.0 { 0.6 } else { 0.0 }), pain: ((0.45 - l) * 3.0).clamp(0.0, 1.0) * ((st.teeth - 0.3) * 2.0).clamp(0.0, 1.0),
        power: if m.on { (1.0 - 0.58 * low - 0.06 * (a - 1.0).max(0.0) - flick).clamp(0.18, 1.0) } else { 0.0 }, age: a, clock: st.clock,
    }
}
impl Look {
    /// Is one of the lamps gone, with an old one? -1 neither, else which.
    pub fn gone(&self, m: &Mask) -> i32 {
        if self.age > 3.6 && m.h(5, 61) < 0.62 { (m.seed % 2) as i32 } else { -1 }
    }
}
/// A point of a lamp, `k` as bright as it can be: whatever is bright is seen in the dark.
pub fn light(c: &mut Canvas, x: i32, y: i32, col: Rgb, dead: Rgb, k: f32) {
    let k = k.clamp(0.0, 1.0);
    let q = dead.lerp(col, k);
    c.put(x, y, if k > 0.34 { [q.0, q.1, q.2, GLOW] } else { q.a(255) });
}
/// The ground of a face that is nothing but black glass or plate.
pub fn dark(m: &Mask, col: u32) -> Canvas {
    let base = Rgb::hex(col);
    let mut c = Canvas::filled(FACE, FACE, base);
    for y in 0..FACE {
        for x in 0..FACE {
            let n = tile_value(m.seed ^ 0x9A, x.div_euclid(4) as f32 / 3.0, y.div_euclid(4) as f32 / 3.0, 64) - 0.5;
            c.set(x, y, base.scale(1.0 + 0.16 * n));
        }
    }
    c
}
/// Something round on the face of a thing: eight corners of it, `n` strips across, `at` its middle on the picture and `r` how
/// far that reaches, in points of the picture.
pub fn round_screen(k: &mut Kit, c: Vec3, right: Vec3, up: Vec3, r: f32, at: [f32; 2], pr: f32, deep: f32) {
    let out = right.cross(up).normalize_or(Vec3::NEG_Z);
    const N: usize = 12;
    let m = |i: usize, s: f32| {
        let g = (i as f32 + 0.5) / N as f32 * TAU;
        let (x, y) = (g.sin() * s, g.cos() * s);
        V { p: c + right * x * r + up * y * r + out * deep * (1.0 - s * s), uv: Vec2::new((at[0] + x * pr).clamp(0.02, FACE as f32 - 0.02), (at[1] - y * pr).clamp(0.02, FACE as f32 - 0.02)), w: W::one(B::Head), c: WHITE }
    };
    let add = |k: &mut Kit, v: [V; 4]| if (v[2].p - v[0].p).cross(v[3].p - v[1].p).dot(out) >= 0.0 { k.f.quad(v[0], v[1], v[2], v[3]) } else { k.f.quad(v[3], v[2], v[1], v[0]) };
    for i in 0..N {
        add(k, [m(i, 1.0), m(i + 1, 1.0), m(i + 1, 0.55), m(i, 0.55)]);
    }
    for i in (0..N).step_by(2) {
        add(k, [m(i, 0.55), m(i + 1, 0.55), m(i + 2, 0.55), m(0, 0.0)]);
    }
}
/// A flat place on the face of a thing that shows a piece of the picture: its middle, how wide and high it is, and the
/// corner and size of what is on it, in points of the picture.
pub fn pane(k: &mut Kit, c: Vec3, q: Quat, wide: f32, high: f32, from: [f32; 4]) {
    let n = FACE as f32;
    let p = |x: f32, y: f32| c + q * Vec3::new(x * wide * 0.5, y * high * 0.5, 0.0);
    let [x, y, w, h] = from.map(|v| v / n);
    k.screen([p(1.0, 1.0), p(-1.0, 1.0), p(-1.0, -1.0), p(1.0, -1.0)], [x, x + w], [y, y + h]);
}
/// What can be seen of an eye, at a point of it: `x` and `y` from its middle as shares of its half width and height. How far in
/// from its edge that is, 0 .. 1 in the middle; nothing where a lid or the rim is. Eye 0 is their right, on the left of
/// the picture; `p` says how square it is.
pub fn slit(l: &Look, i: usize, x: f32, y: f32, p: f32) -> Option<f32> {
    let d = super::visage::oval(x, y, 1.0, 1.0, p);
    if d > 1.0 {
        return None;
    }
    let inn = if i == 0 { x } else { -x };
    let lid = l.lid[i];
    // (the upper lid comes down as one block; wrath lowers its inner end and woe its outer one)
    let top = -1.12 + 1.92 * (1.0 - lid).clamp(0.0, 1.0) + 0.62 * (l.slant[i].max(0.0) * (0.35 + inn) + (-l.slant[i]).max(0.0) * (0.25 - inn)).max(0.0);
    let glad = ((l.smile - 0.35) * 1.5).clamp(0.0, 1.0);
    let low = 1.05 - 0.95 * glad * (1.0 - 0.45 * x * x);
    if y < top || y > low { None } else { Some((1.0 - d).min((y - top) * 0.8).min((low - y) * 0.8).clamp(0.0, 1.0)) }
}
/// How the middle of a mouth lies at `x`, -1..1 from one corner to the other: up at the ends when it is glad.
pub fn bend(l: &Look, x: f32) -> f32 {
    -l.smile * x.abs().powf(2.2)
}

// ---------------------------------------------------------------- what every one of them has

/// The four places an arm is hung about: shoulder, elbow, and the wrist twice, as the forearm has it and as the hand does.
pub fn arm_at(k: &Kit) -> [At; 4] {
    let l = k.arm();
    let [_, up, fo, ha, ..] = l.upper;
    let (u, m) = (k.k, k.side());
    [At::new(l.shoulder, u, m, up), At::new(l.elbow, u, m, fo), At::new(l.wrist, u, m, fo), At::new(l.wrist, u, m, ha)]
}
/// And a leg: hip, knee, ankle, and where its sole is on the ground.
pub fn leg_at(k: &Kit) -> [At; 4] {
    let l = k.leg();
    let [th, sh, ft, _] = l.bones;
    let (u, m) = (k.k, k.side());
    let x = |r: f32| k.s.leg(m, r).cx;
    [At::new(Vec3::new(x(2.0), l.hip.y, 0.0), u, m, th), At::new(Vec3::new(x(12.5), l.knee.y, 0.0), u, m, sh), At::new(Vec3::new(x(24.0), l.ankle.y, 0.0), u, m, sh), At::new(Vec3::new(x(24.0), l.sole, 0.0), u, m, ft)]
}
/// A trunk: the middle of its upper edge, and the middle of the upper edge of its hips.
pub fn trunk_at(k: &Kit, hips: f32) -> [At; 2] {
    [At::new(Vec3::new(0.0, k.s.torso(0.0).y, 0.0), k.k, 1.0, B::Chest), At::new(Vec3::new(0.0, k.s.torso(hips).y, 0.0), k.k, 1.0, B::Pelvis)]
}
/// A head: the middle of its lower end, in thirteenths of its height.
pub fn head_at(k: &Kit) -> At {
    At::new(Vec3::new(0.0, k.s.chin, 0.0), k.hk(), 1.0, B::Head)
}

/// Where things are fitted to a trunk: a black gasket at each shoulder, `r` through its half, a ring to take a neck, and
/// a socket wherever there is nothing in it.
pub fn sockets(k: &mut Kit, r: f32, neck: f32) {
    let (s, u) = (k.s, k.k);
    let ch = W::one(B::Chest);
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let a = s.arm_at(side);
        let row = (s.shoulder - a.joint) / (s.shoulder - s.crotch) * 20.0;
        let (x0, x1) = (s.torso(row).hw - 0.7 * u, a.x - s.arm(side, 1.5).hw + 0.25 * u);
        let c = Vec3::new(side * x0.max(x1 - 2.4 * u), a.joint, 0.0);
        k.hub((c + Vec3::new(side * x1, a.joint, 0.0)) * 0.5, Vec3::X, r * u, (side * x1 - c.x).abs(), 10, Dab::Rubber, Dab::Black, ch);
        if k.bare[1 + i] {
            k.socket(Vec3::new(side * x1, a.joint, 0.0), Vec3::X * side, r * 0.80 * u, ch);
        }
        if k.bare[3 + i] {
            k.socket(Vec3::new(side * s.leg_at(side).x, s.torso(18.6).y, 0.0), Vec3::NEG_Y, 1.5 * u, W::one(B::Pelvis));
        }
    }
    let c = Vec3::new(0.0, s.shoulder + 0.05 * u, 0.2 * u);
    k.hub(c, Vec3::Y, neck * u, 0.9 * u, 12, Dab::JointDark, Dab::Black, ch);
    if k.bare[0] {
        k.socket(c + Vec3::Y * 0.42 * u, Vec3::Y, neck * 0.72 * u, ch);
    }
}
/// The lower end of a head, that goes into such a ring: finished, because it may be all one sees of it.
pub fn neck_end(k: &mut Kit, r: f32) {
    let (h, w) = (k.hk(), W::one(B::Head));
    let c = Vec3::new(0.0, k.s.chin, 0.25 * h);
    k.cone(c + Vec3::Y * 0.3 * h, c - Vec3::Y * 0.75 * h, r * 1.12 * h, r * h, 10, Dab::Rubber, Dab::Rubber, w);
    k.hub(c - Vec3::Y * 0.85 * h, Vec3::Y, r * 0.80 * h, 0.5 * h, 10, Dab::Joint, Dab::JointDark, w);
    k.hub(c - Vec3::Y * 1.12 * h, Vec3::Y, r * 0.44 * h, 0.16 * h, 8, Dab::Black, Dab::Trim, w);
}
/// The waist: black pleats from under the chest to the hips, between rows of the trunk, and on either side of them a column,
/// so far out, so far back, so thick, or none.
pub fn stalk(k: &mut Kit, [r0, r1]: [f32; 2], r: f32, pleats: usize, post: Option<[f32; 3]>) {
    let u = k.k;
    let (y0, y1) = (k.s.torso(r0).y + 0.5 * u, k.s.torso(r1).y - 0.5 * u);
    let (ch, pe) = (W::one(B::Chest), W::one(B::Pelvis));
    let at = |x: f32, y: f32, z: f32| Vec3::new(x * u, y, z * u);
    k.bellows(at(0.0, y0, 0.0), at(0.0, y1, 0.0), r * u, 0.36 * u, pleats, &move |t| blend(ch, pe, t));
    if let Some([x, z, q]) = post {
        for m in [-1.0f32, 1.0] {
            k.cone2(at(x * m, y0, z), at(x * m, y1, z), q * u, q * u, 8, Dab::Rubber, Dab::Black, ch, pe);
        }
    }
}

/// An arm of the usual make: a rod under the shoulder, a box, a drum, a box, a ring and another rod. What is over the
/// shoulder, on the boxes and at the end of it is the model's own.
pub struct Arm { pub upper: [f32; 2], pub fore: [f32; 2], pub cuts: [Cut; 2], pub drum: [f32; 2], pub ring: f32, pub link: f32 }
pub fn arm(k: &mut Kit, a: &Arm, works: Works) -> [At; 4] {
    let at = arm_at(k);
    let [sh, el, wr, ha] = at;
    let (u, side) = (k.k, k.side());
    if shell::open(&k.l) {
        k.arm_frame(works);
    }
    let p = Part::Arm(side as i8);
    let y = |k: &Kit, r: f32| Vec3::new(sh.o.x, k.s.arm(side, r).y, 0.0);
    k.hub(sh.o, Vec3::X, 1.25 * u, 2.6 * u, 10, Dab::Rubber, Dab::Black, sh.w);
    let (b, d) = (y(k, a.upper[0] + 0.3), y(k, a.upper[1] - 0.3));
    link(k, sh.o - Vec3::Y * 0.6 * u, b, a.link * u, side, sh.w);
    link(k, d, el.o + Vec3::Y * 0.4 * u, a.link * 0.9 * u, side, sh.w);
    case(k, p, a.upper, a.cuts[0], &same, sh.w, LIDS);
    k.knuckle(el.o, Vec3::X, a.drum[0] * u, a.drum[1] * u, el.w);
    case(k, p, a.fore, a.cuts[1], &same, el.w, LIDS);
    let c = y(k, a.fore[1] - 0.1);
    k.hub(c.lerp(wr.o, 0.45) + Vec3::Y * 0.12 * u, Vec3::Y, a.ring * u, 0.85 * u, 10, Dab::Rubber, Dab::Black, el.w);
    k.hub(wr.o, Vec3::Y, a.ring * 0.60 * u, 1.0 * u, 8, Dab::Joint, Dab::JointDark, ha.w);
    at
}
/// And a leg of it: a drum in the hip, a box, a drum, a box.
pub struct Leg { pub thigh: [f32; 2], pub shin: [f32; 2], pub cuts: [Cut; 2], pub hip: [f32; 2], pub drum: [f32; 2], pub link: f32 }
pub fn leg(k: &mut Kit, a: &Leg, works: Works) -> [At; 4] {
    let at = leg_at(k);
    let [hi, kn, an, _] = at;
    let (u, side) = (k.k, k.side());
    if shell::open(&k.l) {
        k.leg_frame(works);
    }
    let p = Part::Leg(side as i8);
    let y = |k: &Kit, r: f32| Vec3::new(hi.o.x, k.s.leg(side, r).y, 0.0);
    k.knuckle(hi.o, Vec3::X, a.hip[0] * u, a.hip[1] * u, hi.w);
    case(k, p, a.thigh, a.cuts[0], &same, hi.w, LIDS);
    k.knuckle(kn.o, Vec3::X, a.drum[0] * u, a.drum[1] * u, kn.w);
    let b = y(k, a.shin[0] + 0.3);
    link(k, kn.o - Vec3::Y * a.drum[0] * 0.7 * u, b, a.link * u, side, kn.w);
    case(k, p, a.shin, a.cuts[1], &same, kn.w, LIDS);
    let c = y(k, a.shin[1] - 0.3);
    k.cone(c, an.o, a.link * u, a.link * u, 8, Dab::Joint, Dab::JointDark, kn.w);
    at
}
/// A flat foot, low as a doorstep, on a black sole, with a black block for an ankle on it and a bright disc on either side
/// of that. `long` and `wide` are the whole of it. It gives at the toe.
pub fn foot(k: &mut Kit, long: f32, wide: f32, high: f32, ankle: P, top: Dab) {
    let l = k.leg();
    let u = k.k;
    let [_, _, ft, toe] = l.bones;
    let c = Vec3::new(l.ankle.x, l.sole, 0.0);
    let z0 = k.rest.at(toe).z;
    let on = |p: Vec3| W::mix(ft, toe, ((z0 - p.z) / (1.2 * u) + 0.5).clamp(0.0, 1.0));
    let lie = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let cut = |z: f32, w: f32, top: f32, low: f32| [z * long * u, w * wide * 0.5 * u, (top - low) * 0.5 * u, 0.0, -(top + low) * 0.5 * u];
    k.hull(c, lie, &[cut(0.36, 0.84, high * 0.80, 0.30), cut(0.28, 0.95, high, 0.30), cut(-0.10, 0.96, high, 0.30), cut(-0.50, 0.98, high * 0.62, 0.30), cut(-0.62, 0.82, high * 0.42, 0.30)], 0.36, top, &on);
    k.hull(c, lie, &[cut(0.39, 0.90, 0.36, 0.0), cut(0.31, 1.04, 0.36, 0.0), cut(-0.54, 1.08, 0.36, 0.0), cut(-0.66, 0.90, 0.36, 0.0)], 0.30, Dab::Black, &on);
    let a = At::new(c + Vec3::Y * (high + ankle[1] * 0.42) * u, u, k.side(), ft);
    a.block(k, [0.0, 0.0, 0.25], ankle, 0.40, Dab::Rubber);
    for m in [-1.0f32, 1.0] {
        a.hub(k, [m * ankle[0] * 0.5, 0.25, 0.25], [1.0, 0.0, 0.0], ankle[1] * 0.36, 0.30, 8, Dab::JointDark, Dab::Joint);
    }
}
/// A fist that hangs half shut, square as a parcel: a palm, four fingers in three blocks each, and a thumb across. `g` is how
/// large it is, 1 for one that goes with a wrist as wide as a drum's end. `back` is a plate over the knuckles. The palm
/// faces the body.
pub fn fist(k: &mut Kit, g: f32, skin: Dab, back: Option<Dab>) {
    let l = k.arm();
    let [_, _, _, ha, fi, th] = l.upper;
    let side = k.side();
    // (a left hand on the right has its thumb behind)
    let fore = side * k.made();
    let h = At::new(l.wrist - Vec3::Y * 0.42 * k.k, k.k * g, side, ha);
    h.block(k, [0.05, -1.10, 0.0], [1.55, 2.05, 3.0], 0.30, skin);
    if let Some(d) = back {
        h.block(k, [0.80, -0.95, 0.0], [0.42, 1.55, 2.2], 0.14, d);
    }
    let f = h.on(fi);
    let knob = |k: &mut Kit, at: &At, long: f32, wide: f32, thick: f32| at.hull(k, [0.0, -long * 0.5, 0.0], &[[long * 0.48, thick * 0.38, wide * 0.38, 0.0, 0.0], [long * 0.30, thick * 0.5, wide * 0.5, 0.0, 0.0], [-long * 0.46, thick * 0.46, wide * 0.46, 0.0, 0.0]], 0.34, skin);
    for i in 0..4 {
        let z = (-1.11 + 0.74 * i as f32) * fore;
        let short = if i == 3 { 0.84 } else { 1.0 };
        let mut at = f.to([0.10, -2.02, z]);
        for (long, bend, thick) in [(1.12f32, -9.0f32, 1.02f32), (0.98, -17.0, 0.94), (0.76, -20.0, 0.84)] {
            at = at.turn(0.0, 0.0, bend);
            knob(k, &at, long * short, 0.68, thick);
            at = at.to([0.0, -long * short * 0.94, 0.0]);
        }
    }
    let mut at = h.on(th).to([-0.45, -0.75, -1.45 * fore]).turn(38.0 * fore, 0.0, -14.0);
    for (long, bend) in [(1.25f32, -30.0f32), (0.95, -12.0)] {
        knob(k, &at, long, 0.82, 0.82);
        at = at.to([0.0, -long * 0.92, 0.0]).turn(bend * fore, 0.0, -10.0);
    }
}
/// Something round and lit on the face of a thing, that stands up from it: a beacon, a bulb. `from` is where its colour is on
/// the picture.
pub fn bulb(k: &mut Kit, at: &At, c: P, p: &[(f32, f32)], n: usize, from: [f32; 4]) {
    let v = |j: usize, i: usize| {
        let g = (j as f32 + 0.5) / n as f32 * TAU;
        let q = p[i];
        V { p: at.p([c[0] + g.sin() * q.1, c[1] + q.0, c[2] - g.cos() * q.1]), uv: Vec2::new(from[0] + (0.1 + 0.8 * (j % n) as f32 / n as f32) * from[2], from[1] + (0.1 + 0.8 * i as f32 / p.len() as f32) * from[3]), w: at.w, c: WHITE }
    };
    let mid = at.p([c[0], c[1] + (p[0].0 + p[p.len() - 1].0) * 0.5, c[2]]);
    for i in 0..p.len() - 1 {
        for j in 0..n {
            let q = [v(j, i), v(j + 1, i), v(j + 1, i + 1), v(j, i + 1)];
            let out = (q[0].p + q[1].p + q[2].p + q[3].p) * 0.25 - mid;
            if (q[2].p - q[0].p).cross(q[3].p - q[1].p).dot(out) >= 0.0 { k.f.quad(q[0], q[1], q[2], q[3]) } else { k.f.quad(q[3], q[2], q[1], q[0]) }
        }
    }
    let r: Vec<V> = (0..n).map(|j| v(j, 0)).collect();
    for i in (0..n).step_by(2) {
        let (a, b, d) = (r[i], r[(i + 1) % n], r[(i + 2) % n]);
        let o = V { p: at.p([c[0], c[1] + p[0].0, c[2]]), ..a };
        let q = [o, a, b, d];
        if (q[2].p - q[0].p).cross(q[3].p - q[1].p).dot(at.d([0.0, 1.0, 0.0])) >= 0.0 { k.f.quad(q[0], q[1], q[2], q[3]) } else { k.f.quad(q[3], q[2], q[1], q[0]) }
    }
}
/// How far out of one's own kind the head on a trunk is: how much more room it needs behind and beside it than the one the
/// trunk was made with, in texels of the trunk.
pub fn guest(k: &Kit) -> [f32; 2] {
    let own = k.m.build.mould.map_or([k.s.head_w / k.k, 0.0, k.s.head_d / k.k], |m| m.head);
    [((k.s.head_w / k.k - own[0]) * 0.5).max(0.0), ((k.s.head_d / k.k - own[2]) * 0.5).max(0.0)]
}
/// Is the head on this trunk of the make the trunk was made for? (Or is there none.) Some make room for their own.
pub fn own_head(k: &Kit) -> bool {
    k.bare[0] || k.m.build.mould.is_some_and(|m| (k.s.head_w / k.k - m.head[0]).abs() < 0.25 && (k.s.head_d / k.k - m.head[2]).abs() < 0.25)
}
/// The same as `slit` for whoever has only the one: wrath brings the middle of its lid down, and woe the ends.
pub fn single(l: &Look, x: f32, y: f32) -> Option<f32> {
    let d = x.hypot(y);
    if d > 1.0 {
        return None;
    }
    let (lid, s) = ((l.lid[0] + l.lid[1]) * 0.5, (l.slant[0] + l.slant[1]) * 0.5);
    let top = -1.12 + 1.92 * (1.0 - lid).clamp(0.0, 1.0) + 0.80 * s.max(0.0) * (0.75 - x.abs()).max(0.0) + 1.00 * (-s).max(0.0) * x.abs();
    let glad = ((l.smile - 0.35) * 1.5).clamp(0.0, 1.0);
    let low = 1.08 - 0.90 * glad * (1.0 - 0.55 * x * x) - 0.25 * s.max(0.0);
    if y < top || y > low { None } else { Some((1.0 - d).min((y - top) * 0.8).min((low - y) * 0.8).clamp(0.0, 1.0)) }
}
impl At {
    /// A cuff round an arm or a leg at row `r` of it, standing `t` off it, so high.
    pub fn band_at(&self, k: &mut Kit, r: f32, t: f32, high: f32, d: Dab) {
        let side = k.side();
        let q = if k.seat.leg() { k.s.leg(side, r) } else { k.s.arm(side, r) };
        k.band(&Kit::cast(q, 0.24, 0.0), t * self.u, high * self.u, d, self.w);
    }
}
