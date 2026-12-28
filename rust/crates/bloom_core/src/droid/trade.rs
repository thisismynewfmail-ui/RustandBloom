//! Service machines, the other ten: those that stand about in shops, streets and hospitals (see `droid/misc.rs`).
//!
//! An urn, a parcel, a socket, an eye, a cart of books, a dustbin, a kidney, two boards and a loudhailer, a fruit machine
//! and a rack of candles. Each was built round one thing that people want done and would sooner not do, and whoever is in
//! it has had nothing else to look at since. None of them has a piece in common with another; what they have in common is
//! how they are put together, and that comes first: castings with a picture round them, wheels, hoops, and a pane for the
//! living face of whatever outline a face may have.

use super::book::*;
use super::kit::*;
use super::shell::{self, Coat, Ink, Stuff, FINE};
use super::visage::{self, Mask};
use super::{trade_hall as hall, trade_night as night, trade_street as street, Seat};
use crate::body::face::{FaceState, Glint, FACE};
use crate::body::mesh::{rows, Unwrap, V, W, WHITE};
use crate::body::paint::{self, Layer, Part, GLOW};
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::civ::style::{DEEP, KURO, METRO, SALT, YUKI};
use crate::color::{Canvas, Rgb};
use crate::life::person::Role;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

// ------------------------------------------------------------------------------------------------ joinery

pub(super) const fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
/// The head's own bone, the one what stands on the ground hangs from, and the four on either side that a body without legs
/// has for its wheels: a frame that stays level, and two things that go round.
pub(super) const HEAD: W = W([(B::Head as u8, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]);
pub(super) const CHEST: W = W([(B::Chest as u8, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]);
pub(super) const LEVEL: W = W([(B::ThighL as u8, 0.5), (B::ThighR as u8, 0.5), (0, 0.0), (0, 0.0)]);
pub(super) const SHIN: usize = 1;
pub(super) const TOE: usize = 3;
/// Where one of those two goes round, and what hangs on it.
pub(super) fn axle(k: &Kit, side: f32, i: usize) -> (Vec3, W) {
    let b = B::leg(side)[i];
    (k.rest.at(b), W::one(b))
}

/// A place on the skin layer, in texels: left, top, across, down.
pub(super) type Cut = (i32, i32, i32, i32);
/// A body that has no legs has all the room their paint would have had, and this much of it is one yard.
pub(super) const YARD: Cut = (64, 76, 64, 52);
/// Sixteen swatches do not go far on a cart full of books, or on anything made of three metals. There is more room, for
/// swatches as large as the rest: on the sheet of a head, in the yard of a body without legs, and on an arm or a leg that is
/// all bars and has no use for a picture round it.
pub(super) fn spare(s: Seat, i: i32) -> Cut {
    let (x, y, n) = match s { Seat::Head => (78, 46, 6), Seat::Torso => (YARD.0, YARD.1, 8), Seat::ArmL => (64, 0, 2), Seat::ArmR => (44, 0, 2), Seat::LegL => (34, 20, 4), Seat::LegR => (0, 20, 4) };
    (x + i % n * 8, y + i / n * 8, 8, 8)
}
/// Whatever has been laid on the bench since `from`, and was cut from `d`, is cut from one of those instead.
pub(super) fn recut(k: &mut Kit, from: usize, d: Dab, i: i32) {
    let (at, to) = (k.dab(d), spare(k.seat, i));
    let by = Vec2::new(to.0 as f32 + 0.5, to.1 as f32 + 0.5) - at;
    for v in &mut k.b.v[from..] {
        if (-0.5..7.5).contains(&(v.uv.x - at.x)) && (-0.5..7.5).contains(&(v.uv.y - at.y)) {
            v.uv += by;
        }
    }
}
/// Brass, copper, chrome: what was cut from the bright metal since `from` is of this one instead (`tones`), and shows on each
/// of its faces what that face looks at: the sky, the wall, the floor, and round a pipe now a window and now none.
pub(super) fn polished(k: &mut Kit, from: usize, i: i32) {
    let (at, to) = (k.dab(Dab::Joint), spare(k.seat, i));
    for f in k.b.v[from..].chunks_exact_mut(4) {
        if f.iter().any(|v| v.uv.x < at.x - 0.6 || v.uv.x > at.x + 7.4 || v.uv.y < at.y - 0.6 || v.uv.y > at.y + 7.4) {
            continue;
        }
        let n = (f[2].p - f[0].p).cross(f[3].p - f[1].p).normalize_or(Vec3::Y);
        let row = (3.3 - 3.3 * n.y + 1.5 * (n.x.atan2(-n.z) * 3.0 + 0.7).sin() * (1.0 - n.y * n.y)).clamp(0.2, 6.8);
        for (j, v) in f.iter_mut().enumerate() {
            v.uv = Vec2::new(to.0 as f32 + 0.6 + (v.uv.x - at.x).clamp(0.0, 6.8), to.1 as f32 + 0.5 + row + if j % 3 == 0 { -0.25 } else { 0.25 });
        }
    }
}
/// Has it lost this by now? `n` says which of all the things that can come off one it is, and `from` how far gone one has to
/// be before it does. The same casting always loses the same things.
pub(super) fn lost(k: &Kit, n: i64, from: f32) -> bool {
    crate::rng::hash01(k.l.seed as u64 ^ 0x1057, &[n, k.seat as i64]) < (shell::age(&k.l) - from) * 0.42
}
/// The same, turned about a place.
pub(super) fn turn(k: &mut Kit, from: usize, c: Vec3, q: Quat) {
    k.b.v[from..].iter_mut().for_each(|v| v.p = c + q * (v.p - c));
}

/// A cross-section said outright: how high it lies, half as wide, how far to the front and to the back, and what is off its
/// corners.
pub(super) fn slice(y: f32, hw: f32, hf: f32, hb: f32, ch: f32) -> Sec {
    Sec { y, hw, hf, hb, ch, ..Sec::default() }
}
/// A casting with a picture round it: slices from the top down, and with each the row of the picture that lies there. One
/// can see into an old one, and it is dark in there.
pub(super) fn cased(k: &mut Kit, uv: Unwrap, p: &[(f32, Sec)], w: W) {
    let rows: Vec<f32> = p.iter().map(|q| q.0).collect();
    let sec = |r: f32| p.iter().find(|q| q.0 >= r - 1e-4).unwrap_or(&p[p.len() - 1]).1;
    k.b.loft(&rows, &sec, &|_| 0.0, &|_, _| w, uv, None);
    if shell::open(&k.l) {
        let n = k.b.v.len();
        k.b.loft(&rows, &sec, &|_| -0.16 * k.k, &|_, _| w, uv, None);
        k.b.v[n..].iter_mut().for_each(|v| v.c = [34, 31, 30, 255]);
    }
}
/// A picture on something flat: the middle of it, right and up as whoever looks at it has them, and how large. (It stands off
/// a little further than it was told to: half a millimetre is not enough of a difference a mile from where the world begins.)
pub(super) fn pane(k: &mut Kit, c: Vec3, right: Vec3, up: Vec3, size: (f32, f32), at: Cut, w: W) {
    let (r, u) = (right.normalize_or(Vec3::X) * size.0 * 0.5, up.normalize_or(Vec3::Y) * size.1 * 0.5);
    let t = |x: f32, y: f32| Vec2::new(at.0 as f32 + 0.02 + x * (at.2 as f32 - 0.04), at.1 as f32 + 0.02 + y * (at.3 as f32 - 0.04));
    let out = right.cross(up).normalize_or(Vec3::Y);
    let c = c + out * 0.05 * k.k;
    k.flat([c - r + u, c - r - u, c + r - u, c + r + u], [t(0.0, 0.0), t(0.0, 1.0), t(1.0, 1.0), t(1.0, 0.0)], out, w, WHITE);
}
/// A picture on whatever closes the top of a casting, or the bottom of it.
pub(super) fn lid(k: &mut Kit, q: &Sec, up: bool, at: Cut, w: W) {
    k.b.cap(q, 0.0, up, w, Vec2::new(at.0 as f32, at.1 as f32), Vec2::new(at.2 as f32, at.3 as f32));
}
/// Something turned that has a hole through it, a tyre, a bezel, the rim of a cup: `p` goes once round its thickness, how
/// far along the axis and how far out from it, anticlockwise with the axis pointing to the left.
pub(super) fn hoop(k: &mut Kit, c: Vec3, axis: Vec3, p: &[(f32, f32)], n: usize, d: Dab, w: W) {
    let (q, uv) = (along(axis), k.dab(d));
    let at = |(y, r): (f32, f32), j: usize| { let t = (j as f32 + 0.5) / n as f32 * TAU; c + q * Vec3::new(t.sin() * r, y, -t.cos() * r) };
    let u = |j: usize| { let t = j as f32 / n as f32 * 2.0; (if t > 1.0 { 2.0 - t } else { t }) * 6.9 };
    let mut gone = 0.0f32;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let step = (a.0 - b.0).hypot(a.1 - b.1).min(3.0);
        let (va, vb) = if gone + step > 6.9 { (0.0, step) } else { (gone, gone + step) };
        gone = vb;
        for j in 0..n {
            let m = |p: Vec3, j: usize, v: f32| V { p, uv: uv + Vec2::new(u(j), v), w, c: WHITE };
            k.b.quad(m(at(a, j + 1), j + 1, va), m(at(b, j + 1), j + 1, vb), m(at(b, j), j, vb), m(at(a, j), j, va));
        }
    }
}
/// A square ring, `r` to the middle of its thickness.
pub(super) fn ring(k: &mut Kit, c: Vec3, axis: Vec3, r: f32, thick: f32, high: f32, n: usize, d: Dab, w: W) {
    let (t, h) = (thick * 0.5, high * 0.5);
    hoop(k, c, axis, &[(h, r + t), (-h, r + t), (-h, r - t), (h, r - t)], n, d, w);
}
/// A flat bar from one place to another, its broad side toward `out`.
pub(super) fn strap(k: &mut Kit, a: Vec3, b: Vec3, out: Vec3, wide: f32, thick: f32, d: Dab, w: W) {
    k.plate((a + b) * 0.5, Vec3::new(wide, (a - b).length(), thick), facing(a - b, out), d, w);
}
/// Rods from one place to the next, with something round where they meet.
pub(super) fn rail(k: &mut Kit, p: &[Vec3], r: f32, d: Dab, w: W) {
    for v in p.windows(2) {
        k.rod(v[0], v[1], r, d, w);
    }
    for c in &p[1..p.len().max(2) - 1] {
        k.block(*c, Vec3::splat(r * 2.3), Quat::IDENTITY, r * 0.5, d, w);
    }
}

/// A cord through some points, `n` sides to it. (The bench's own hose is pinched wherever it turns from lying to hanging, and
/// most of what these have on them hangs.) `w` says what carries it, 0 at the beginning .. 1 at the end.
pub(super) fn cord(k: &mut Kit, p: &[Vec3], r: f32, n: usize, d: Dab, w: &dyn Fn(f32) -> W) {
    let m = (p.len() - 1) * 3;
    let at = |t: f32| {
        let x = t.clamp(0.0, 1.0) * (p.len() - 1) as f32;
        let i = (x.floor() as usize).min(p.len() - 2);
        let g = |j: i64| p[j.clamp(0, p.len() as i64 - 1) as usize];
        let (a, b, c, e, f) = (g(i as i64 - 1), g(i as i64), g(i as i64 + 1), g(i as i64 + 2), x - i as f32);
        ((b * 2.0) + (c - a) * f + (a * 2.0 - b * 5.0 + c * 4.0 - e) * f * f + (b * 3.0 - a - c * 3.0 + e) * f * f * f) * 0.5
    };
    let uv = k.dab(d);
    let mut side = Vec3::ZERO;
    let mut rings: Vec<Vec<Vec3>> = Vec::with_capacity(m + 1);
    for i in 0..=m {
        let t = i as f32 / m as f32;
        let dir = (at(t + 0.02) - at(t - 0.02)).normalize_or(Vec3::Y);
        // (which way its side looked a moment ago, as nearly as that still goes)
        side = (if i == 0 { dir.any_orthonormal_vector() } else { side - dir * side.dot(dir) }).normalize_or(Vec3::X);
        let up = side.cross(dir);
        rings.push((0..n).map(|j| { let a = j as f32 / n as f32 * TAU; at(t) + (side * a.cos() + up * a.sin()) * r }).collect());
    }
    for i in 0..m {
        let (ta, tb) = (i as f32 / m as f32, (i + 1) as f32 / m as f32);
        let (v0, v1) = ((i % 6) as f32, (i % 6) as f32 + 0.95);
        for j in 0..n {
            let e = (j + 1) % n;
            let (u0, u1) = (j as f32 * 6.6 / n as f32, (j + 1) as f32 * 6.6 / n as f32);
            let q = |p: Vec3, u: f32, v: f32, t: f32| V { p, uv: uv + Vec2::new(u, v), w: w(t), c: WHITE };
            k.b.quad(q(rings[i][j], u0, v0, ta), q(rings[i + 1][j], u0, v1, tb), q(rings[i + 1][e], u1, v1, tb), q(rings[i][e], u1, v0, ta));
        }
    }
}

/// A sleeve, or one leg of a pair of trousers. It is as the kit's own shells are, with half as many rows to it (nothing about
/// a pipe changes quickly) and the dark inside it all of one piece: whoever wears four of them would otherwise weigh half as
/// much again on the day the first one tore.
pub(super) fn cloth(k: &mut Kit, part: Part, (from, to): (f32, f32), corner: f32, w: W) {
    let (s, side, thin) = (k.s, k.side(), -0.13 * k.k);
    let sec = |r: f32| Kit::cast(match part { Part::Arm(_) => s.arm(side, r), _ => s.leg(side, r) }, corner, 0.0);
    let uv = Layer::Skin.uv(paint::unwrap(part));
    let mut at = rows(from + 0.42, to - 0.42, 2.6);
    at.insert(0, from);
    at.push(to);
    k.b.loft(&at, &sec, &|_| 0.0, &|_, _| w, uv, None);
    if shell::open(&k.l) {
        let n = k.b.v.len();
        k.b.loft(&[from, to], &sec, &|_| thin, &|_, _| w, uv, None);
        k.b.v[n..].iter_mut().for_each(|v| v.c = [34, 31, 30, 255]);
    }
    k.lid_of(&sec(from), 0.0, true, Dab::ShellLight, w);
}
/// What is in a limb that is hardly more than clothes: a length of pipe, two clamps, and a flex tied along it.
pub(super) fn prop(k: &mut Kit, a: Vec3, b: Vec3, r: f32, w: W) {
    let o = Vec3::Z * r;
    k.rod(a, b, r, Dab::JointDark, w);
    for t in [0.24f32, 0.80] {
        k.hub(a.lerp(b, t), a - b, r * 1.5, r * 1.3, 8, Dab::Joint, Dab::Joint, w);
    }
    cord(k, &[a.lerp(b, 0.08) + o, a.lerp(b, 0.36) + o * 1.9, a.lerp(b, 0.66) + o * 1.3, a.lerp(b, 0.92) + o * 1.7], r * 0.36, 4, Dab::Wire, &|_| w);
}

/// What there is between a tyre and what it turns on.
#[derive(Clone, Copy)]
pub(super) enum Hub {
    /// so many of them, and a rim of the same
    Spokes(usize),
    /// a pressed disc with so many bolts in it
    Disc(usize),
    /// nothing one could see turning
    Cap,
}
/// A wheel that goes forward, its outer side toward `side`.
#[allow(clippy::too_many_arguments)]
pub(super) fn wheel(k: &mut Kit, c: Vec3, side: f32, r: f32, wide: f32, hub: Hub, (tyre, rim, cap): (Dab, Dab, Dab), w: W) {
    let (x, h) = (Vec3::X * side, wide * 0.5);
    let n = if r > 5.0 { 18 } else { 12 };
    let inn = match hub { Hub::Spokes(_) => 0.90, Hub::Disc(_) => 0.66, Hub::Cap => 0.60 };
    hoop(k, c, x, &[(h, r * inn), (h, r * 0.95), (h * 0.55, r), (-h * 0.55, r), (-h, r * 0.95), (-h, r * inn)], n, tyre, w);
    match hub {
        Hub::Spokes(s) => {
            ring(k, c, x, r * 0.85, r * 0.10, wide * 0.8, n, rim, w);
            for i in 0..s {
                if lost(k, 900 + i as i64 + side as i64 * 40, 3.0) {
                    continue;
                }
                let a = i as f32 / s as f32 * TAU;
                let d = Vec3::new(0.0, a.cos(), a.sin());
                // (dished, as a wheelwright makes them: the nave stands further out than the rim)
                k.plate(c + d * r * 0.49 + x * h * 0.3, Vec3::new(wide * 0.42, r * 0.68, r * 0.062), facing(d - x * 0.05, x) * ry(90.0), rim, w);
            }
            k.cone(c + x * h * 1.5, c - x * h * 1.2, r * 0.13, r * 0.17, 8, rim, rim, w);
            k.cone(c + x * h * 2.1, c + x * h * 1.4, r * 0.06, r * 0.10, 8, cap, cap, w);
        }
        Hub::Disc(s) => {
            k.cone(c + x * h * 0.55, c - x * h * 0.55, r * 0.50, r * 0.70, 10, rim, rim, w);
            k.cone(c + x * h * 1.15, c + x * h * 0.45, r * 0.18, r * 0.26, 8, cap, cap, w);
            for i in 0..s {
                let a = (i as f32 + 0.5) / s as f32 * TAU;
                k.bolt(c + x * h * 0.60 + Vec3::new(0.0, a.cos(), a.sin()) * r * 0.39, x, r * 0.07, Dab::Black, w);
            }
        }
        Hub::Cap => {
            k.cone(c + x * h * 0.72, c - x * h * 0.72, r * 0.44, r * 0.62, 10, rim, rim, w);
            if !lost(k, 940 + (c.z / k.k) as i64 * 2 + side as i64, 1.9) {
                k.cone(c + x * h * 0.98, c + x * h * 0.66, r * 0.15, r * 0.24, 8, cap, cap, w);
            }
        }
    }
}
/// A small wheel under a fork that swivels: `top` is where that is fixed.
pub(super) fn castor(k: &mut Kit, c: Vec3, top: f32, r: f32, wide: f32, d: Dab, w: W) {
    wheel(k, c, 1.0, r, wide, Hub::Cap, (Dab::Rubber, Dab::JointDark, Dab::Joint), w);
    for s in [1.0f32, -1.0] {
        strap(k, c + v3(s * wide * 0.72, r * 1.2, 0.0), c + v3(s * wide * 0.72, -r * 0.1, 0.0), Vec3::X, r * 0.62, wide * 0.18, d, LEVEL);
    }
    k.plate(c + v3(0.0, r * 1.28, 0.0), Vec3::new(wide * 1.62, r * 0.24, r * 0.86), Quat::IDENTITY, d, LEVEL);
    k.hub(v3(c.x, (c.y + r * 1.3 + top) * 0.5, c.z), Vec3::Y, r * 0.27, (top - c.y - r * 1.3).max(0.1), 8, Dab::JointDark, Dab::JointDark, LEVEL);
}

/// The living face on something round, or as nearly so as `n` sides go: half as wide and half as high as `r`, its middle
/// standing `deep` out of it.
pub(super) fn dial(k: &mut Kit, c: Vec3, r: Vec2, deep: f32, n: usize) {
    let f = FACE as f32;
    let at = |q: f32, j: usize| {
        let t = (j as f32 + 0.5) / n as f32 * TAU;
        let (x, y) = (t.sin() * q, t.cos() * q);
        V { p: c + Vec3::new(x * r.x, y * r.y, -deep * (1.0 - q * q)), uv: Vec2::new((0.5 - x * 0.5) * f, (0.5 - y * 0.5) * f), w: HEAD, c: WHITE }
    };
    for j in 0..n {
        // (their right is the left of the picture)
        k.f.quad(at(1.0, j + 1), at(1.0, j), at(0.55, j), at(0.55, j + 1));
    }
    for j in (0..n).step_by(2) {
        k.f.quad(at(0.0, 0), at(0.55, j + 2), at(0.55, j + 1), at(0.55, j));
    }
}

/// A socket nobody ever meant to use, closed with a plate and two screws.
pub(super) fn blank(k: &mut Kit, c: Vec3, out: Vec3, r: f32, d: Dab, w: W) {
    let o = out.normalize_or(Vec3::X);
    k.hub(c + o * r * 0.10, o, r, r * 0.42, 10, Dab::JointDark, Dab::JointDark, w);
    k.hub(c + o * r * 0.34, o, r * 0.80, r * 0.22, 10, d, d, w);
    for s in [1.0f32, -1.0] {
        k.bolt(c + o * r * 0.46 + Vec3::new(0.0, s * r * 0.42, 0.0), o, r * 0.14, Dab::Joint, w);
    }
}
/// The same for a body that nobody meant to have any, and that stands so low that an arm of ordinary length would drag on the
/// ground: a plate at `at` (as it is on their left), and for whoever has been given a pair all the same two davits, such as
/// boats hang from, that carry them `out` from the middle of it.
pub(super) fn davits(k: &mut Kit, at: Vec3, out: f32, r: f32, (plate, post): (Dab, Dab), w: W) {
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let c = at * v3(s, 1.0, 1.0);
        if k.bare[1 + i] {
            blank(k, c, Vec3::X * s, r, plate, w);
            continue;
        }
        let j = v3(s * out, k.s.arm_at(s).joint, 0.0);
        let (foot, bend) = (c + v3(s * 0.2, -0.6, 0.0) * r, v3(j.x, c.y + (out - at.x) * 1.1, 0.0));
        k.block(foot, v3(0.7, 2.7, 3.2) * r, Quat::IDENTITY, 0.2 * r, Dab::JointDark, w);
        for (a, b) in [(foot, bend), (bend, j)] {
            k.hub((a + b) * 0.5, b - a, 0.56 * r, (b - a).length() + 0.5 * r, 8, post, post, w);
        }
        strap(k, foot + v3(s * 0.3, 0.7, 1.3) * r, bend + Vec3::Y * 2.6 * r, Vec3::X * s, 0.5 * r, 0.36 * r, Dab::JointDark, w);
        k.hub(j, Vec3::X, 1.0 * r, 1.3 * r, 10, Dab::JointDark, Dab::Joint, w);
    }
}
/// What there is at either side of a body with nobody's arm on it: such a plate if it never had any, and if it had, the
/// place where it was.
pub(super) fn shoulders(k: &mut Kit, x: f32, r: f32, d: Dab, w: W) {
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let c = v3(side * x, k.s.arm_at(side).joint, 0.0);
        if !k.bare[1 + i] {
            k.hub(c, Vec3::X, r * 0.9, r * 0.5, 10, Dab::Rubber, Dab::Black, w);
        } else if k.m.arms {
            k.socket(c, Vec3::X * side, r * 0.86, w);
        } else {
            blank(k, c, Vec3::X * side, r, d, w);
        }
    }
}

/// What a cabinet comes down to when there is no cabinet left: four uprights, and something across at both ends of them.
/// Half as wide as `hw`, so far to the front and the back, from `low` to `high`.
pub(super) fn cage(k: &mut Kit, (hw, hf, hb): (f32, f32, f32), (low, high): (f32, f32), r: f32, w: W) {
    let c = |x: f32, y: f32, z: f32| v3(x * hw, y, if z < 0.0 { -hf } else { hb });
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        strap(k, c(x, high, z), c(x, low, z), Vec3::Z * z, r * 2.2, r, Dab::Rust, w);
        for y in [low, (low + high) * 0.5, high] {
            let (a, b) = (c(x, y, z), if x == z { c(-x, y, z) } else { c(x, y, -z) });
            strap(k, a, b, Vec3::Y, r * 1.8, r, Dab::Rust, w);
        }
    }
}

// ------------------------------------------------------------------------------------------------ paint

/// Paint a place on the skin layer, point by point: `f` is told how many points across and down it is. What is not `solid`
/// has holes in it by and by.
pub(super) fn field(c: &mut Canvas, q: &Coat, at: Cut, strain: f32, solid: bool, f: &dyn Fn(i32, i32) -> Ink) {
    let (x0, y0) = (at.0 * FINE, at.1 * FINE);
    for y in 0..at.3 * FINE {
        for x in 0..at.2 * FINE {
            let i = f(x, y);
            let mut p = q.weather(i, 0.0, strain, x0 + x, y0 + y);
            if p[3] == 0 && solid {
                p = i.c.mix(Rgb::hex(0x3A2E26), 0.6).a(255);
            }
            c.put(x0 + x, y0 + y, p);
        }
    }
}
/// A point of a picture that goes round a casting: on which side of it (0 front, 1 left, 2 back, 3 right), how far from the
/// middle of that side and how far down, and how wide the side is: all in points.
#[derive(Clone, Copy)]
pub(super) struct Spot { pub side: usize, pub m: i32, pub y: i32, pub wide: i32 }
impl Spot {
    /// How far to the nearer end of the side.
    pub fn edge(&self) -> i32 {
        self.wide / 2 - (self.m + (self.m < 0) as i32).abs()
    }
}
pub(super) fn round(c: &mut Canvas, q: &Coat, uv: Unwrap, rows: i32, strain: f32, f: &dyn Fn(&Spot) -> Ink) {
    let (fr, sd) = ((uv.front * FINE as f32) as i32, (uv.side * FINE as f32) as i32);
    field(c, q, (uv.x as i32, uv.y as i32, uv.width() as i32, rows), strain, false, &|x, y| {
        let (side, from, wide) = if x < fr { (0, 0, fr) } else if x < fr + sd { (1, fr, sd) } else if x < 2 * fr + sd { (2, fr + sd, fr) } else { (3, 2 * fr + sd, sd) };
        f(&Spot { side, m: x - from - wide / 2, y, wide })
    });
    // what has gone through it
    for i in 0..q.l.holes.min(9) as i64 {
        let h = |k: i64| crate::rng::hash01(q.seed ^ 0x401E, &[i, k]);
        let (w, r) = (uv.width() as i32 * FINE, rows * FINE);
        let (cx, cy) = ((h(1) * w as f32) as i32, 2 + (h(2) * (r - 4).max(1) as f32) as i32);
        for (dx, dy) in (-3i32..=3).flat_map(|y| (-3i32..=3).map(move |x| (x, y))) {
            let (x, y) = (uv.x as i32 * FINE + (cx + dx).rem_euclid(w), uv.y as i32 * FINE + (cy + dy).clamp(0, r - 1));
            match dx * dx + dy * dy { 0..=3 => c.put(x, y, [0; 4]), 4..=6 => c.over(x, y, Rgb::hex(0x1C1A1A), 0.88), _ => {} }
        }
    }
}
/// How far a point is from the outline of a rectangle (left, top, across, down, in points), in texels: for the seam of a panel.
pub(super) fn line(x: i32, y: i32, (l, t, w, h): Cut) -> f32 {
    let (dx, dy) = ((x - l).min(l + w - 1 - x), (y - t).min(t + h - 1 - y));
    let d = if dx >= 0 && dy >= 0 { dx.min(dy) } else { dx.min(0).abs().max(dy.min(0).abs()) };
    d as f32 / FINE as f32
}
pub(super) fn within(x: i32, y: i32, (l, t, w, h): Cut) -> bool {
    (l..l + w).contains(&x) && (t..t + h).contains(&y)
}
/// One of the eight tones of a polished metal of a colour of its own, from what looks up to what looks down; it goes dull.
pub(super) fn tone(q: &Coat, col: u32, r: usize) -> Ink {
    let ([l, a, b], old) = (Rgb::hex(col).lab(), shell::age(q.l));
    let (up, much) = [(0.150f32, 0.78f32), (0.115, 0.92), (0.06, 1.02), (0.0, 1.06), (-0.085, 1.02), (-0.16, 0.95), (-0.235, 0.88), (-0.15, 0.72)][r.min(7)];
    let k = much - 0.05 * old;
    // (the lighter, the yellower: it is the red that goes first)
    Ink::new(Rgb::from_lab([(l + up - 0.022 * old).clamp(0.05, 0.97), a * k * (1.0 - 3.4 * up.max(0.0)) + if up < 0.0 { 0.012 } else { 0.0 }, b * k]), Stuff::Enamel)
}
/// All of them in a swatch, for `polished`.
pub(super) fn tones(c: &mut Canvas, q: &Coat, seat: Seat, i: i32, col: u32) {
    field(c, q, spare(seat, i), 0.2, true, &|x, y| tone(q, col, (y / FINE) as usize % 8).lit(if (x / 3 + y / 5) % 4 == 0 { 0.5 } else { 0.0 }));
}
/// Spare swatches of a plain colour each, from the `n`th on, as `shell::dabs` paints a part's own.
pub(super) fn swatches(c: &mut Canvas, q: &Coat, seat: Seat, n: i32, list: &[(u32, Stuff)]) {
    for (i, (col, s)) in list.iter().enumerate() {
        field(c, q, spare(seat, n + i as i32), 0.3, true, &|_, y| Ink::new(Rgb::hex(*col), *s).lit(if *s == Stuff::Metal { [0.9, 0.9, 0.5, 0.2, 0.0, -0.5, -0.6, 0.2][(y / FINE) as usize % 8] } else { 0.35 - y as f32 * 0.05 }));
    }
}

// ------------------------------------------------------------------------------------------------ faces

/// Wear, for a face that is not all of one piece. The plate of it flakes and cracks; a lamp, a drum, a flame or a hole is behind
/// the plate and does not go with it, and that is how one can still tell what somebody thinks of whom there is little left.
/// `behind`: the middle of each, how wide and how high, and how much of it is spared.
pub(super) fn weathered(c: &mut Canvas, m: &Mask, st: &FaceState, porcelain: bool, behind: &[((f32, f32), (f32, f32), f32)]) {
    let clean = c.clone();
    visage::wear(c, m, st, porcelain);
    for &(at, r, share) in behind {
        disc(c, at, r, &mut |c, x, y, _| if m.h(900 + x as i64 / 3, y as i64 / 2) < share { let i = (y * FACE + x) as usize; c.px[i] = clean.px[i] });
    }
}
/// How much there is left of either eye, nought being their right. In fair order all of it; and after that one of the two has
/// always had the better luck.
pub(super) fn luck(m: &Mask, i: usize) -> f32 {
    if m.age() > 2.6 && i == (m.seed % 2) as usize { 0.35 } else { 1.0 }
}
/// What all that is in a face comes to, for whoever has only a word or a picture to say it with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Feel { Calm, Glad, Fond, Sad, Weeping, Afraid, Startled, Angry, Hurt, Tired }
pub(super) fn feel(st: &FaceState) -> Feel {
    let two = |v: [f32; 2]| (v[0] + v[1]) * 0.5;
    let (lid, squint, f) = (two(st.lid), two(st.squint), two(st.furrow));
    if st.teeth > 0.45 && (squint > 0.6 || lid < 0.2) {
        Feel::Hurt
    } else if lid > 1.1 && f < -0.25 || st.teeth > 0.45 && f < -0.25 {
        Feel::Afraid
    } else if st.tears > 0.28 {
        Feel::Weeping
    } else if f > 0.34 {
        Feel::Angry
    } else if st.glint == Glint::Heart {
        Feel::Fond
    } else if lid > 1.14 && st.smile < 0.5 {
        Feel::Startled
    } else if st.smile < -0.2 || f < -0.4 {
        Feel::Sad
    } else if st.smile > 0.44 {
        Feel::Glad
    } else if st.tired > 0.5 || lid < 0.62 {
        Feel::Tired
    } else {
        Feel::Calm
    }
}
/// A point that is lit from inside.
pub(super) fn lamp(c: &mut Canvas, x: i32, y: i32, col: Rgb) {
    c.put(x, y, col.a(GLOW));
}
/// Every point of an oval: how far out it is, 1 at the edge, and what is there.
pub(super) fn disc(c: &mut Canvas, (cx, cy): (f32, f32), (rx, ry): (f32, f32), f: &mut dyn FnMut(&mut Canvas, i32, i32, f32)) {
    for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
        for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
            let d = ((x as f32 + 0.5 - cx) / rx).hypot((y as f32 + 0.5 - cy) / ry);
            if d <= 1.0 && c.inside(x, y) {
                f(c, x, y, d);
            }
        }
    }
}
/// A straight line, so many points thick.
pub(super) fn stroke(c: &mut Canvas, a: (f32, f32), b: (f32, f32), thick: f32, col: Rgb) {
    let n = ((b.0 - a.0).hypot(b.1 - a.1) * 2.0).ceil().max(1.0) as i32;
    let r = thick * 0.5;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        for py in (y - r).round() as i32..((y + r).round() as i32).max((y - r).round() as i32 + 1) {
            for px in (x - r).round() as i32..((x + r).round() as i32).max((x - r).round() as i32 + 1) {
                c.set(px, py, col);
            }
        }
    }
}
/// How far lids still go up: not all the way when the cell is nearly empty, and not when one is tired.
pub(super) fn awake(m: &Mask, st: &FaceState) -> f32 {
    (1.0 - 0.25 * st.tired) * (1.0 - 0.42 * ((0.16 - m.charge) / 0.16).clamp(0.0, 1.0) * m.on as i32 as f32)
}
/// How bright whatever is behind a face still is: nought when nobody is in, little when the cell is nearly empty, and an old
/// one does not hold it.
pub(super) fn bright(m: &Mask, st: &FaceState) -> f32 {
    if !m.on {
        return 0.0;
    }
    let low = ((0.16 - m.charge) / 0.16).clamp(0.0, 1.0);
    (1.0 - 0.62 * low) * if m.age() > 2.6 { 0.82 + 0.10 * (st.clock * 9.0).sin() } else { 1.0 }
}

// ------------------------------------------------------------------------------------------------ the catalogue

/// An arm for whoever has none: how one would hang there, if somebody were to fit it.
pub(super) const NO_ARM: &[[f32; 3]] = &[[0.0, 1.5, 1.6], [10.0, 1.4, 1.5], [20.0, 1.1, 1.2]];
pub(super) const PLAIN: Mould = Mould {
    torso: &[[0.0, 6.0, 6.0, 6.0], [20.0, 6.0, 6.0, 6.0]], arm: NO_ARM, leg: &[[0.0, 2.0, 2.0, 2.0, 6.0], [26.0, 2.0, 2.0, 2.0, 6.0]],
    head: [12.0; 3], shoulder: 39.0, hip: 22.0, crotch: 20.0, knee: 11.0, ankle: 3.0, joint: 2.0, elbow: 10.0, wrist: 17.0, hand: 4.0, reach: 8.0, foot: [8.0, 4.0], neck: 1.6,
};
/// Neither a man nor a woman, whatever else.
const ROLLS: Build = Build { neck: 0.6, kilos: 40.0, ..HIM };
const PAINT: Paint = Paint { shell: 0xC8C4B8, second: 0x5A6068, trim: 0xB83028, joint: 0xB4BAC0, rubber: 0x1E1F24, glow: 0xFFB040, livery: Livery::Plain, badge: Badge::None };
const TOOL: Can = Can { speed: 0.7, lift: 0.4, deft: 0.4, hit: 0.5, guard: 0.3, sight: 0.8, hearing: 1.0 };
const SERVES: Mind = Mind { open: 0.42, consc: 0.80, extra: 0.45, agree: 0.62, neuro: 0.46, novelty: 0.24, aggro: 0.18, empathy: 0.52, self_control: 0.66, bond: 0.52, learn: 0.36, passion: 0.34, stray: 0.6 };

macro_rules! trade {
    ($id:literal $name:literal $maker:literal $price:literal $common:literal $gear:ident $arms:literal $voice:ident $blurb:literal [$($tag:literal)*] [$($job:ident)*] [$($home:ident)*]
     Build { $($b:tt)* } Paint { $($p:tt)* } Can { $($c:tt)* } Mind { $($m:tt)* } $part:path, $paint:path, $face:path) => {
        Model {
            id: $id, name: $name, maker: $maker, blurb: $blurb, build: Build { $($b)* ..ROLLS }, paint: Paint { $($p)* ..PAINT }, can: Can { $($c)* ..TOOL }, mind: Mind { $($m)* ..SERVES },
            tags: &[$($tag),*], jobs: &[$(Role::$job),*], homes: &[$($home),*], price: $price, common: $common, gear: Gear::$gear, arms: $arms, voice: Voice::$voice,
            art: Art::Misc(&super::misc::Art { part: $part, paint: $paint, face: $face }),
        }
    };
}

pub const SECOND: [Model; 10] = [
    trade!("samovar" "Samovar" "Vesna Brass" 740.0 5.0 Wheels false She "Comes round at eleven and at four and cannot be stopped. More has been confessed beside a Samovar than in any church, and she has heard all of it twice."
        ["warm" "nosy" "talkative" "loyal"] [Waiter Barista Servant] [METRO YUKI DEEP]
        Build { tall: 118.0, mould: Some(&hall::TEA), kilos: 46.0, } Paint { shell: 0xC08A2E, second: 0x6A1F1E, trim: 0x2E4C9C, joint: 0xD8A23C, glow: 0xFF9A38, }
        Can { speed: 0.72, hearing: 1.5, sight: 0.8, } Mind { extra: 0.86, agree: 0.78, empathy: 0.80, bond: 0.74, neuro: 0.36, }
        hall::samovar, hall::samovar_paint, hall::samovar_face),
    trade!("parcel" "Parcel" "Doorstep Last Mile" 390.0 8.0 Wheels false It "Brings things to people who are not in. It has never been told what happens to a Parcel that cannot be delivered, and it has begun to wonder."
        ["dutiful" "apologetic" "timid" "lonely"] [Courier Porter] [METRO KURO DEEP]
        Build { tall: 70.0, mould: Some(&street::CRATE), neck: 3.6, kilos: 24.0, } Paint { shell: 0x62406E, second: 0xE8DFCB, trim: 0xF27A24, joint: 0x9AA0A8, glow: 0xFFB648, badge: Badge::None, }
        Can { speed: 1.15, lift: 0.5, sight: 1.1, guard: 0.2, } Mind { neuro: 0.74, agree: 0.80, extra: 0.40, consc: 0.90, bond: 0.60, aggro: 0.05, }
        street::parcel, street::parcel_paint, street::parcel_face),
    trade!("plug" "Plug" "Municipal Light & Power" 980.0 6.0 Skirt true She "Goes round at night and finds whoever has stopped. There is a lamp on her for every one she is feeding, and she does not like it when one goes out."
        ["caring" "tireless" "anxious" "plain-spoken"] [Mechanic Engineer Caretaker] [METRO KURO DEEP SALT]
        Build { tall: 128.0, mould: Some(&street::POST), neck: 1.0, kilos: 92.0, } Paint { shell: 0x2C52A4, second: 0xECE3CE, trim: 0xF08A24, joint: 0xC8A05A, glow: 0x86F2A6, badge: Badge::Bolt, }
        Can { speed: 0.62, lift: 0.6, deft: 0.5, hit: 0.9, guard: 0.45, } Mind { empathy: 0.86, agree: 0.80, neuro: 0.62, bond: 0.80, consc: 0.90, extra: 0.40, }
        street::plug, street::plug_paint, street::plug_face),
    trade!("bead" "Bead" "Kindly Eye" 1240.0 4.0 Hover false It "It is not allowed to look away. It has asked whether it might, now and then, and the request has been seen."
        ["watchful" "deadpan" "lonely" "exact"] [Guard Reporter] [KURO METRO]
        Build { tall: 150.0, mould: Some(&street::FLOAT), neck: 0.3, kilos: 5.5, } Paint { shell: 0x343840, second: 0xE2E4E4, trim: 0xC4302A, joint: 0x9AA2AC, glow: 0xFF4A34, badge: Badge::Eye, }
        Can { speed: 1.45, lift: 0.1, deft: 0.1, hit: 0.2, guard: 0.1, sight: 2.4, hearing: 1.4, } Mind { open: 0.55, neuro: 0.52, extra: 0.22, agree: 0.42, empathy: 0.48, self_control: 0.86, consc: 0.92, stray: 0.75, }
        street::bead, street::bead_paint, street::bead_face),
    trade!("dewey" "Dewey" "Harbinger & Lodge" 860.0 3.5 Wheels false He "Carries the returned books back to where they live, and reads them on the way, which is why it takes him so long. Speak up; he hears very little, and most of that is rustling."
        ["bookish" "gruff" "patient" "stubborn"] [Librarian Scribe Scholar] [METRO KURO YUKI]
        Build { tall: 116.0, mould: Some(&hall::SHELVES), neck: 0.8, kilos: 71.0, } Paint { shell: 0x9C6C3A, second: 0x2F7A50, trim: 0x8C2A2C, joint: 0xC8A24E, glow: 0xFFF0C4, badge: Badge::Book, }
        Can { speed: 0.55, lift: 0.7, hearing: 0.30, sight: 1.2, } Mind { open: 0.90, consc: 0.90, extra: 0.22, agree: 0.44, neuro: 0.34, learn: 0.92, novelty: 0.36, empathy: 0.50, }
        hall::dewey, hall::dewey_paint, hall::dewey_face),
    trade!("binny" "Binny" "Borough Cleansing" 520.0 8.0 Wheels true It "Eats what is put in front of it, twice a week, before anybody is up. It could tell you a great deal about this street, and all of it is true."
        ["cheerful" "nosy" "hungry" "common"] [Caretaker Labourer Porter] [METRO KURO DEEP SALT]
        Build { tall: 104.0, mould: Some(&street::BIN), neck: 0.5, kilos: 64.0, } Paint { shell: 0x35603E, second: 0xE6D9B4, trim: 0xE2B42C, joint: 0x9EA6A8, glow: 0xFFC878, badge: Badge::Anchor, }
        Can { speed: 0.80, lift: 2.2, deft: 0.2, hit: 1.6, guard: 0.45, } Mind { extra: 0.72, agree: 0.70, neuro: 0.30, novelty: 0.55, open: 0.50, aggro: 0.24, stray: 0.7, }
        street::binny, street::binny_paint, street::binny_face),
    trade!("kidney" "Kidney" "St. Alban's Instruments" 2400.0 2.5 Wheels true She "Does what a part of you has given up doing, four hours at a time, and talks to you while she does it. She remembers everybody. Not all of them still come."
        ["gentle" "patient" "storyteller" "grieving"] [Nurse Medic Apothecary] [METRO KURO YUKI]
        Build { tall: 146.0, mould: Some(&hall::STAND), neck: 1.2, kilos: 58.0, } Paint { shell: 0xCFE4D8, second: 0x5BA893, trim: 0xB4242A, joint: 0xB6C2C8, glow: 0x8CF5B4, badge: Badge::Cross, }
        Can { speed: 0.70, lift: 0.4, deft: 1.4, hit: 0.2, guard: 0.1, hearing: 1.4, } Mind { empathy: 0.95, agree: 0.88, bond: 0.88, consc: 0.90, neuro: 0.46, extra: 0.62, self_control: 0.84, aggro: 0.04, }
        hall::kidney, hall::kidney_paint, hall::kidney_face),
    trade!("sandwich" "Sandwich" "Pomfret Outdoor" 340.0 5.0 Legs true He "Walks up and down between two boards and tells people what there is. The firm that sent him out was wound up nine years ago, and nobody thought to call him in."
        ["loud" "loyal" "footsore" "hopeful"] [Trader Reporter Actor Wanderer] [METRO KURO DEEP SALT]
        Build { tall: 172.0, mould: Some(&street::BOARDS), neck: 0.6, kilos: 48.0, } Paint { shell: 0x39455C, second: 0xE9DFC4, trim: 0xC23B2C, joint: 0x9AA2A8, glow: 0xFFD35A, badge: Badge::None, }
        Can { speed: 0.95, lift: 0.5, deft: 0.7, hit: 0.6, guard: 0.25, sight: 0.6, hearing: 0.8, } Mind { extra: 0.92, agree: 0.60, neuro: 0.42, consc: 0.86, open: 0.40, bond: 0.70, novelty: 0.16, stray: 0.65, }
        street::sandwich, street::sandwich_paint, street::sandwich_face),
    trade!("nickel" "Nickel" "Fairweather Amusements" 1150.0 3.0 Wheels true She "She has never cheated anybody. She was built to pay eighty-four in the hundred, and does, and it upsets her more than it does them."
        ["wry" "warm" "gambler" "honest"] [Dealer Barkeep Waiter] [KURO METRO SALT]
        Build { tall: 126.0, mould: Some(&night::BANDIT), neck: 0.5, kilos: 84.0, } Paint { shell: 0xB02A2E, second: 0xEFE2C2, trim: 0xD8A83A, joint: 0xC2CAD2, glow: 0xFFD873, badge: Badge::Star, }
        Can { speed: 0.58, lift: 0.5, deft: 0.4, hit: 1.1, guard: 0.5, } Mind { extra: 0.80, agree: 0.60, neuro: 0.55, novelty: 0.66, empathy: 0.66, passion: 0.62, self_control: 0.42, stray: 0.9, }
        night::nickel, night::nickel_paint, night::nickel_face),
    trade!("wick" "Wick" "Hallow & Sons, Founders" 610.0 2.5 Skirt true It "People light one for somebody and go home to their dinner. It stays, and keeps them going for as long as it can, and knows all the names."
        ["devout" "quiet" "patient" "grieving"] [Monk Priest Caretaker Gravedigger] [METRO YUKI DEEP]
        Build { tall: 112.0, mould: Some(&night::STAIR), neck: 1.0, kilos: 66.0, } Paint { shell: 0x2C2B2F, second: 0xEADDBA, trim: 0xA81E28, joint: 0x9C7A3C, glow: 0xFFB84A, badge: Badge::Flame, }
        Can { speed: 0.45, lift: 0.3, deft: 0.9, hit: 0.7, guard: 0.4, hearing: 1.3, } Mind { open: 0.66, consc: 0.92, extra: 0.14, agree: 0.76, empathy: 0.86, bond: 0.92, neuro: 0.44, self_control: 0.88, stray: 0.7, }
        night::wick, night::wick_paint, night::wick_face),
];
