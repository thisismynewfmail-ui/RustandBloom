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
use super::Seat;
use crate::body::face::{FaceState, Glint, FACE};
use crate::body::mesh::{Unwrap, V, W, WHITE};
use crate::body::paint::GLOW;
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::civ::style::{DEEP, KURO, METRO, SALT, YUKI};
use crate::color::{Canvas, Rgb};
use crate::life::person::Role;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// ------------------------------------------------------------------------------------------------ joinery

pub(super) const fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
/// The head's own bone, the one what stands on the ground hangs from, and the four on either side that a body without legs
/// has for its wheels: a frame that stays level, and three things that go round.
pub(super) const HEAD: W = W([(B::Head as u8, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]);
pub(super) const CHEST: W = W([(B::Chest as u8, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]);
pub(super) const LEVEL: W = W([(B::ThighL as u8, 0.5), (B::ThighR as u8, 0.5), (0, 0.0), (0, 0.0)]);
pub(super) const SHIN: usize = 1;
pub(super) const FOOT: usize = 2;
pub(super) const TOE: usize = 3;
/// Where one of those three goes round, and what hangs on it.
pub(super) fn axle(k: &Kit, side: f32, i: usize) -> (Vec3, W) {
    let b = B::leg(side)[i];
    (k.rest.at(b), W::one(b))
}

/// A place on the skin layer, in texels: left, top, across, down.
pub(super) type Cut = (i32, i32, i32, i32);
/// A body that has no legs has all the room their paint would have had: a strip as long as the layer, and a yard under it.
pub(super) const STRIP: Cut = (0, 20, 128, 26);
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
/// A picture on something flat: the middle of it, right and up as whoever looks at it has them, and how large.
pub(super) fn pane(k: &mut Kit, c: Vec3, right: Vec3, up: Vec3, size: (f32, f32), at: Cut, w: W) {
    let (r, u) = (right.normalize_or(Vec3::X) * size.0 * 0.5, up.normalize_or(Vec3::Y) * size.1 * 0.5);
    let t = |x: f32, y: f32| Vec2::new(at.0 as f32 + 0.02 + x * (at.2 as f32 - 0.04), at.1 as f32 + 0.02 + y * (at.3 as f32 - 0.04));
    k.flat([c - r + u, c - r - u, c + r - u, c + r + u], [t(0.0, 0.0), t(0.0, 1.0), t(1.0, 1.0), t(1.0, 0.0)], right.cross(up), w, WHITE);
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
            k.cone(c + x * h * 0.98, c + x * h * 0.66, r * 0.15, r * 0.24, 8, cap, cap, w);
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
    k.hub(v3(c.x, (c.y + r * 1.3 + top) * 0.5, c.z), Vec3::Y, r * 0.34, (top - c.y - r * 1.3).max(0.1), 8, Dab::JointDark, Dab::JointDark, LEVEL);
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
    Ink::new(Rgb::from_lab([(l + up - 0.022 * old).clamp(0.05, 0.97), a * k + if up < 0.0 { 0.012 } else { 0.0 }, b * k]), Stuff::Enamel)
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
const PLAIN: Mould = Mould {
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

pub const SECOND: [Model; 4] = [
    trade!("samovar" "Samovar" "Vesna Brass" 740.0 5.0 Wheels false She "Comes round at eleven and at four and cannot be stopped. More has been confessed beside a Samovar than in any church, and she has heard all of it twice."
        ["warm" "nosy" "talkative" "loyal"] [Waiter Barista Servant] [METRO YUKI DEEP]
        Build { tall: 118.0, mould: Some(&TEA), kilos: 46.0, } Paint { shell: 0xC08A2E, second: 0x6A1F1E, trim: 0x2E4C9C, joint: 0xD8A23C, glow: 0xFF9A38, }
        Can { speed: 0.72, hearing: 1.5, sight: 0.8, } Mind { extra: 0.86, agree: 0.78, empathy: 0.80, bond: 0.74, neuro: 0.36, }
        samovar, samovar_paint, samovar_face),
    trade!("parcel" "Parcel" "Doorstep Last Mile" 390.0 8.0 Wheels false It "Brings things to people who are not in. It has never been told what happens to a Parcel that cannot be delivered, and it has begun to wonder."
        ["dutiful" "apologetic" "timid" "lonely"] [Courier Porter] [METRO KURO DEEP]
        Build { tall: 70.0, mould: Some(&CRATE), neck: 3.6, kilos: 24.0, } Paint { shell: 0x62406E, second: 0xE8DFCB, trim: 0xF27A24, joint: 0x9AA0A8, glow: 0xFFB648, badge: Badge::None, }
        Can { speed: 1.15, lift: 0.5, sight: 1.1, guard: 0.2, } Mind { neuro: 0.74, agree: 0.80, extra: 0.40, consc: 0.90, bond: 0.60, aggro: 0.05, }
        parcel, parcel_paint, parcel_face),
    trade!("plug" "Plug" "Municipal Light & Power" 980.0 6.0 Skirt true She "Goes round at night and finds whoever has stopped. There is a lamp on her for every one she is feeding, and she does not like it when one goes out."
        ["caring" "tireless" "anxious" "plain-spoken"] [Mechanic Engineer Caretaker] [METRO KURO DEEP SALT]
        Build { tall: 128.0, mould: Some(&POST), neck: 1.0, kilos: 92.0, } Paint { shell: 0x2C52A4, second: 0xECE3CE, trim: 0xF08A24, joint: 0xC8A05A, glow: 0x86F2A6, badge: Badge::Bolt, }
        Can { speed: 0.62, lift: 0.6, deft: 0.5, hit: 0.9, guard: 0.45, } Mind { empathy: 0.86, agree: 0.80, neuro: 0.62, bond: 0.80, consc: 0.90, extra: 0.40, }
        plug, plug_paint, plug_face),
    trade!("bead" "Bead" "Kindly Eye" 1240.0 4.0 Hover false It "It is not allowed to look away. It has asked whether it might, now and then, and the request has been seen."
        ["watchful" "deadpan" "lonely" "exact"] [Guard Reporter] [KURO METRO]
        Build { tall: 150.0, mould: Some(&FLOAT), neck: 0.3, kilos: 5.5, } Paint { shell: 0x343840, second: 0xE2E4E4, trim: 0xC4302A, joint: 0x9AA2AC, glow: 0xFF4A34, badge: Badge::Eye, }
        Can { speed: 1.45, lift: 0.1, deft: 0.1, hit: 0.2, guard: 0.1, sight: 2.4, hearing: 1.4, } Mind { open: 0.55, neuro: 0.52, extra: 0.22, agree: 0.42, empathy: 0.48, self_control: 0.86, consc: 0.92, stray: 0.75, }
        bead, bead_paint, bead_face),
];

// ------------------------------------------------------------------------------------------------ 1 samovar

/// A tea wagon as they were built for railway hotels: two high wheels, two low ones in front, and a stove in the middle of it.
static TEA: Mould = Mould {
    torso: &[[0.0, 4.4, 4.4, 4.4], [4.0, 4.6, 4.6, 4.6], [4.6, 8.8, 13.4, 10.4], [9.4, 8.6, 13.0, 10.2], [10.0, 7.4, 11.0, 9.4], [20.0, 7.2, 10.8, 9.2]],
    leg: &[[0.0, 1.0, 1.0, 1.0, 9.6], [12.5, 1.0, 1.0, 1.0, 9.6], [24.0, 1.0, 1.0, 1.0, 6.0], [26.0, 1.0, 1.0, 1.0, 5.6]],
    head: [15.5, 22.4, 15.0], shoulder: 30.0, hip: 11.4, crotch: 9.4, knee: 10.4, ankle: 8.0, joint: 5.9, reach: 12.0, foot: [22.6, 4.0], neck: 1.9, ..PLAIN
};
const APRON: Unwrap = Unwrap { x: 0.0, y: 20.0, front: 14.0, side: 19.0 };
const TRAY: Cut = (68, 20, 14, 19);
const FIRE: Cut = (84, 20, 7, 4);

fn samovar(k: &mut Kit) {
    let from = k.b.v.len();
    match k.seat { Seat::Head => urn(k), Seat::Torso => wagon(k), _ => {} }
    polished(k, from, 0);
    recut(k, from, Dab::JointDark, 2);
}

fn urn(k: &mut Kit) {
    let (g, y0) = (k.hk(), k.s.chin);
    let p = |x: f32, y: f32, z: f32| v3(x * g, y0 + y * g, z * g);
    let up = |y: f32, r: f32| (y * g, r * g);
    let o = p(0.0, 0.0, 0.0);
    // the belly of it, in sixteen flutes, with its picture round it
    k.lathe(o, Quat::IDENTITY, &[up(1.0, 1.4), up(0.62, 2.0), up(0.42, 2.45), up(0.0, 2.55), up(-0.1, 2.3)], 12, Dab::Joint, HEAD);
    k.turned(o, Quat::IDENTITY, &[up(7.9, 2.7), up(7.5, 3.3), up(6.7, 3.68), up(5.2, 3.70), up(3.8, 3.42), up(2.6, 2.80), up(1.7, 1.86), up(0.95, 1.42)], 16, (0.0, 46.0), 52.0, 13.0, 1.0, HEAD);
    // its lid, the crown that a teapot goes on, and a chimney with a hat to it
    k.lathe(o, Quat::IDENTITY, &[up(9.3, 1.2), up(9.1, 1.7), up(8.6, 2.5), up(8.2, 2.95), up(7.9, 3.0), up(7.75, 2.8)], 12, Dab::Joint, HEAD);
    if shell::open(&k.l) {
        // the pipe that the fire goes up, and the water round it
        k.hub(p(0.0, 4.6, 0.0), Vec3::Y, 2.6 * g, 6.0 * g, 10, Dab::Black, Dab::Black, HEAD);
        for i in 0..5 {
            let a = i as f32 / 5.0 * TAU;
            k.plate(p(a.sin() * 2.5, 3.2 + (i % 2) as f32 * 1.7, a.cos() * 2.5), Vec3::new(0.5, 1.3, 0.3) * g, ry(a.to_degrees()), Dab::Glow, HEAD);
        }
    }
    let crown = !lost(k, 1, 2.2);
    if crown {
        ring(k, p(0.0, 9.95, 0.0), Vec3::Y, 1.95 * g, 0.22 * g, 0.24 * g, 12, Dab::Joint, HEAD);
    }
    for i in 0..if crown { 6 } else { 4 } {
        let a = (i as f32 + 0.5) / 6.0 * TAU;
        k.rod(p(a.sin() * 1.95, 9.95, a.cos() * 1.95), p(a.sin() * 1.75, 9.0, a.cos() * 1.75), 0.11 * g, Dab::Joint, HEAD);
    }
    let from = k.b.v.len();
    k.lathe(o, Quat::IDENTITY, &[up(12.0, 0.95), up(10.9, 1.0), up(10.8, 1.22), up(10.5, 1.22), up(10.4, 1.02), up(9.2, 1.06)], 10, Dab::Black, HEAD);
    if !lost(k, 2, 1.8) {
        for i in 0..3 {
            let a = i as f32 / 3.0 * TAU;
            k.rod(p(a.sin() * 0.8, 12.6, a.cos() * 0.8), p(a.sin() * 0.8, 11.7, a.cos() * 0.8), 0.10 * g, Dab::Joint, HEAD);
        }
        k.lathe(o, Quat::IDENTITY, &[up(13.2, 0.16), up(13.0, 0.3), up(12.5, 1.55), up(12.3, 1.62), up(12.25, 1.4)], 10, Dab::Joint, HEAD);
    }
    turn(k, from, p(0.0, 9.2, 0.0), rz(-4.5) * rx(2.0));
    for s in [1.0f32, -1.0] {
        // what the lid is lifted by, and what all of it is
        if !lost(k, 3 + s as i64, 1.6) {
            k.rod(p(s * 2.2, 8.4, 0.0), p(s * 2.35, 9.1, 0.0), 0.14 * g, Dab::Joint, HEAD);
            k.ball(p(s * 2.4, 9.3, 0.0), Vec3::splat(0.36 * g), Dab::Second, HEAD);
        }
        if lost(k, 6 + s as i64, 2.6) {
            // (where the ear was, two stumps)
            for y in [6.7f32, 4.7] {
                k.hub(p(s * 3.7, y, 0.2), Vec3::X, 0.3 * g, 0.7 * g, 6, Dab::JointDark, Dab::Black, HEAD);
            }
            continue;
        }
        k.hose(&[p(s * 3.4, 6.7, 0.2), p(s * 4.5, 7.2, 0.2), p(s * 5.3, 6.4, 0.2), p(s * 5.1, 5.1, 0.2), p(s * 4.2, 4.5, 0.2), p(s * 3.3, 4.7, 0.2)], 0.25 * g, Dab::Joint, &|_| HEAD);
        k.block(p(s * 5.28, 5.9, 0.2), Vec3::new(0.86, 1.7, 0.86) * g, rz(s * 6.0), 0.20 * g, Dab::Second, HEAD);
    }
    // the gauge: a brass ring, six screws, and a white dial behind glass
    let c = p(0.0, 4.85, -4.0);
    k.hub(c + v3(0.0, 0.0, 0.75 * g), Vec3::Z, 3.0 * g, 1.3 * g, 16, Dab::Joint, Dab::JointDark, HEAD);
    hoop(k, c, Vec3::NEG_Z, &[(0.50 * g, 3.14 * g), (0.40 * g, 3.48 * g), (-0.10 * g, 3.56 * g), (-0.40 * g, 3.20 * g), (0.0, 3.02 * g)], 16, Dab::Joint, HEAD);
    dial(k, c - v3(0.0, 0.0, 0.12 * g), Vec2::splat(3.10 * g), 0.30 * g, 16);
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU;
        k.bolt(c + v3(a.sin() * 3.33 * g, a.cos() * 3.33 * g, -0.42 * g), Vec3::NEG_Z, 0.15 * g, Dab::JointDark, HEAD);
    }
    // and the tap under it, that has dripped since it was new
    k.hub(p(0.0, 1.35, -3.3), Vec3::Z, 0.44 * g, 2.6 * g, 8, Dab::Joint, Dab::Joint, HEAD);
    k.cone(p(0.0, 1.95, -4.7), p(0.0, 0.70, -4.7), 0.52 * g, 0.62 * g, 8, Dab::Joint, Dab::JointDark, HEAD);
    k.hose(&[p(0.0, 1.3, -5.0), p(0.0, 1.25, -5.6), p(0.0, 0.7, -5.9), p(0.0, 0.1, -5.9)], 0.30 * g, Dab::Joint, &|_| HEAD);
    k.rod(p(0.0, 2.0, -4.7), p(0.0, 1.8, -4.7), 0.18 * g, Dab::Joint, HEAD);
    k.block(p(0.40, 2.12, -4.7), Vec3::new(1.7, 0.34, 0.42) * g, Quat::IDENTITY, 0.12 * g, Dab::Own, HEAD);
}

/// Eight sides, a foot and an ear to it: what tea is given one in. `c` is the middle of its brim.
fn cup(k: &mut Kit, c: Vec3, r: f32, high: f32, ear: Vec3, full: bool, w: W) {
    let q = |y: f32, x: f32| (y * high, x * r);
    k.lathe(c, Quat::IDENTITY, &[q(-0.32, 0.98), q(-0.72, 0.74), q(-0.90, 0.50), q(-1.0, 0.56)], 8, Dab::Own, w);
    hoop(k, c, Vec3::Y, &[(0.0, r), (-0.34 * high, r * 0.98), (-0.34 * high, r * 0.80), (0.0, r * 0.84)], 8, Dab::Trim, w);
    if full {
        k.hub(c - Vec3::Y * high * 0.22, Vec3::Y, r * 0.86, 0.1 * high, 8, Dab::Rust, Dab::Rust, w);
    }
    let e = ear.normalize_or(Vec3::X);
    let a = [c + e * r * 0.9 - Vec3::Y * high * 0.22, c + e * r * 1.5 - Vec3::Y * high * 0.30, c + e * r * 1.4 - Vec3::Y * high * 0.62, c + e * r * 0.72 - Vec3::Y * high * 0.72];
    for v in a.windows(2) {
        strap(k, v[0], v[1], e, r * 0.24, r * 0.24, Dab::Own, w);
    }
}

fn wagon(k: &mut Kit) {
    let u = k.k;
    let p = |x: f32, y: f32, z: f32| v3(x, y, z) * u;
    let old = shell::age(&k.l);
    // ---- what stays level: the axle, two springs, the forks in front and the feet it leans back on
    for s in [1.0f32, -1.0] {
        let (c, w) = axle(k, s, SHIN);
        wheel(k, c, s, c.y, 0.95 * u, Hub::Spokes(10), (Dab::JointDark, Dab::Second, Dab::Joint), w);
        let (c, w) = axle(k, s, TOE);
        castor(k, c, 11.4 * u, c.y, 1.3 * u, Dab::JointDark, w);
        k.hose(&[p(s * 6.6, 10.4, 0.0), p(s * 6.6, 9.6, 3.4), p(s * 6.6, 10.6, 5.6), p(s * 6.6, 11.8, 4.6)], 0.34 * u, Dab::JointDark, &|_| LEVEL);
        k.hose(&[p(s * 6.6, 10.4, 0.0), p(s * 6.6, 9.6, -3.4), p(s * 6.6, 10.6, -5.6), p(s * 6.6, 11.8, -4.6)], 0.34 * u, Dab::JointDark, &|_| LEVEL);
        k.hose(&[p(s * 6.4, 11.4, 8.4), p(s * 6.6, 6.0, 9.4), p(s * 6.8, 1.0, 8.6)], 0.42 * u, Dab::JointDark, &|_| LEVEL);
        k.hub(p(s * 6.8, 0.7, 8.6), Vec3::Y, 0.75 * u, 1.3 * u, 8, Dab::Rubber, Dab::Rubber, LEVEL);
    }
    k.rod(p(-9.2, 10.4, 0.0), p(9.2, 10.4, 0.0), 0.62 * u, Dab::JointDark, LEVEL);
    // ---- the shelf, with what keeps it going on it
    k.block(p(0.0, 12.2, -0.8), Vec3::new(14.8, 0.9, 20.4) * u, Quat::IDENTITY, 0.25 * u, Dab::Second, CHEST);
    for (z, x) in [(-9.6f32, 6.6f32), (8.0, 6.6)] {
        for s in [1.0f32, -1.0] {
            k.lathe(p(s * x, 0.0, z), Quat::IDENTITY, &[(21.4, 0.62), (19.4, 0.62), (18.6, 0.95), (17.8, 0.5), (15.0, 0.62), (14.0, 1.0), (13.2, 0.6), (11.8, 0.75)].map(|(y, r)| (y * u, r * u)), 6, Dab::Second, CHEST);
            k.ball(p(s * x, 18.6, z), Vec3::splat(0.98 * u), Dab::Joint, CHEST);
        }
    }
    scuttle(k, u);
    // ---- a black tray, painted by somebody who had time, and what hangs under the edge of it
    let q = |y: f32, d: f32| slice(y * u, (8.7 + d) * u, (13.3 + d) * u, (10.3 + d) * u, 1.6 * u);
    cased(k, APRON, &[(0.0, q(25.4, 0.35)), (0.6, q(24.8, 0.30)), (1.2, q(24.2, -0.1)), (4.6, q(20.9, -0.5)), (5.0, q(20.6, -0.8))], CHEST);
    lid(k, &q(24.75, 0.1), true, TRAY, CHEST);
    k.lid_of(&q(20.6, -0.8), 0.0, false, Dab::Black, CHEST);
    k.band(&q(25.3, 0.36), 0.05 * u, 0.42 * u, Dab::Joint, CHEST);
    // the rail: brass, and one place in it where somebody has backed it into a door
    let r = |x: f32, z: f32, y: f32| p(x, y, z);
    let top = 27.9;
    let bent = if old > 1.2 { 0.8 } else { 0.0 };
    rail(k, &[r(-7.9, 9.4, 25.2), r(-7.9, 9.4, top), r(-7.9, 0.0, top), r(-7.9, -12.2, top), r(0.0, -12.2 + bent, top - 0.5 * bent), r(7.9, -12.2, top), r(7.9, 0.0, top), r(7.9, 9.4, top), r(7.9, 9.4, 25.2)], 0.26 * u, Dab::Joint, CHEST);
    for (x, z) in [(-7.9f32, -12.2f32), (7.9, -12.2), (-7.9, -6.0), (7.9, -6.0), (-7.9, 0.0), (7.9, 0.0), (-4.0, -12.2), (4.0, -12.2), (0.0, -12.2 + bent)] {
        k.rod(p(x, top, z), p(x, 25.0, z), 0.20 * u, Dab::Joint, CHEST);
    }
    // what she is pushed by, when she has to be, and a cloth over it
    rail(k, &[p(-7.2, 21.6, 9.6), p(-7.2, 26.4, 12.4), p(-7.2, 31.6, 13.6), p(7.2, 31.6, 13.6), p(7.2, 26.4, 12.4), p(7.2, 21.6, 9.6)], 0.42 * u, Dab::Joint, CHEST);
    k.hub(p(0.0, 31.6, 13.6), Vec3::X, 0.72 * u, 8.4 * u, 8, Dab::Second, Dab::Second, CHEST);
    // cups on hooks, as many as there are left
    for (i, (x, z, e)) in [(-5.4f32, -13.0f32, 0.0f32), (-1.8, -13.0, 0.0), (1.8, -13.0, 0.0), (5.4, -13.0, 0.0), (-8.9, -10.6, 1.0), (8.9, -10.6, 1.0), (-8.9, 8.6, 1.0), (8.9, 8.6, 1.0)].into_iter().enumerate() {
        let gone = lost(k, 20 + i as i64, 1.4);
        k.rod(p(x, 21.2, z), p(x, 20.1, z), 0.16 * u, Dab::Joint, CHEST);
        if gone {
            continue;
        }
        // (they hang by the ear, all to one side)
        let from = k.b.v.len();
        let c = p(x, 18.2, z);
        cup(k, c, 1.35 * u, 2.3 * u, Vec3::Y, false, CHEST);
        turn(k, from, p(x, 20.0, z), rz(if e > 0.0 { 0.0 } else { 14.0 }) * rx(if e > 0.0 { 14.0 } else { 0.0 }));
    }
    // ---- the stove. It has a door, and behind that is what she runs on
    let warm = p(0.0, 0.0, 0.0);
    k.lathe(warm, Quat::IDENTITY, &[(30.5, 3.3), (30.2, 4.7), (29.6, 4.8), (29.3, 4.3), (25.9, 4.5), (25.5, 5.2), (24.9, 5.3)].map(|(y, r)| (y * u, r * u)), 12, Dab::Black, CHEST);
    k.block(p(0.0, 28.0, -4.4), Vec3::new(5.4, 3.0, 0.9) * u, Quat::IDENTITY, 0.25 * u, Dab::JointDark, CHEST);
    pane(k, p(0.0, 28.0, -4.88), Vec3::NEG_X, Vec3::Y, (4.4 * u, 2.3 * u), FIRE, CHEST);
    for i in 0..3 {
        k.plate(p(-1.1 + 1.1 * i as f32, 28.0, -4.96), Vec3::new(0.30, 2.4, 0.2) * u, Quat::IDENTITY, Dab::JointDark, CHEST);
    }
    k.rod(p(2.9, 28.6, -4.8), p(2.9, 27.4, -5.2), 0.22 * u, Dab::Joint, CHEST);
    // what the urn stands in, so hot that nobody touches it
    ring(k, p(0.0, 30.7, 0.0), Vec3::Y, 3.6 * u, 0.7 * u, 0.6 * u, 12, Dab::JointDark, CHEST);
    if k.bare[0] {
        k.socket(p(0.0, 30.5, 0.0), Vec3::Y, 1.7 * u, CHEST);
    } else {
        let y = k.s.chin;
        k.hub(v3(0.0, (y + 30.4 * u) * 0.5 + 0.3 * u, 0.2 * u), Vec3::Y, 1.5 * u, y - 30.0 * u + 0.8 * u, 10, Dab::Black, Dab::Black, W::one(B::Neck));
    }
    shoulders(k, 8.6 * u, 1.5 * u, Dab::Joint, CHEST);
    // ---- on the tray: one for whoever is next, and a pot
    k.lathe(p(0.0, 25.0, -10.4), Quat::IDENTITY, &[(0.35 * u, 2.0 * u), (0.0, 1.2 * u)], 8, Dab::Own, CHEST);
    cup(k, p(0.0, 27.5, -10.4), 1.45 * u, 2.3 * u, v3(1.0, 0.0, -0.3), true, CHEST);
    pot(k, p(-4.9, 24.9, 6.6), u);
}

/// Something to burn: a box of charcoal, with a shovel in it.
fn scuttle(k: &mut Kit, u: f32) {
    let c = v3(0.0, 12.7, -5.2) * u;
    k.wedge(c + v3(0.0, 1.9, 0.0) * u, Vec3::new(9.2, 3.8, 6.4) * u, Quat::IDENTITY, Vec2::new(0.82, 0.76), Dab::Black, CHEST);
    for i in 0..9 {
        let (a, b, t) = (k.r.f32() - 0.5, k.r.f32() - 0.5, k.r.f32());
        k.block(c + v3(a * 7.4, 3.8 + t * 0.7, b * 4.6) * u, Vec3::new(1.9, 1.5, 1.7) * u * (0.8 + 0.5 * t), Quat::from_rotation_y(i as f32) * rx(30.0 * a), 0.4 * u, Dab::JointDark, CHEST);
    }
    let d = v3(2.6, 6.4, 1.0) * u;
    k.rod(c + d, c + v3(3.6, 9.0, 3.6) * u, 0.26 * u, Dab::Joint, CHEST);
    // and what the water came in
    let from = k.b.v.len();
    let c = v3(0.6, 12.7, 4.6) * u;
    k.lathe(c, Quat::IDENTITY, &[(6.0, 0.4), (5.6, 1.2), (5.0, 2.2), (3.8, 3.2), (1.2, 3.5), (0.0, 3.2)].map(|(y, r)| (y * u, r * u)), 10, Dab::Joint, CHEST);
    k.rod(c + v3(0.0, 6.0, 0.0) * u, c + v3(0.0, 6.6, 0.0) * u, 0.4 * u, Dab::Second, CHEST);
    k.hose(&[c + v3(2.4, 1.6, -1.0) * u, c + v3(4.2, 2.6, -1.8) * u, c + v3(4.8, 4.8, -2.1) * u], 0.44 * u, Dab::Joint, &|_| CHEST);
    k.hose(&[c + v3(-2.0, 4.6, 0.0) * u, c + v3(-1.8, 7.6, 0.0) * u, c + v3(1.8, 7.6, 0.0) * u, c + v3(2.0, 4.6, 0.0) * u], 0.24 * u, Dab::Black, &|_| CHEST);
    polished(k, from, 1);
}
/// A teapot of the kind that is given to people when they leave.
fn pot(k: &mut Kit, c: Vec3, u: f32) {
    k.lathe(c, Quat::IDENTITY, &[(4.5, 0.3), (4.2, 0.5), (3.9, 0.36), (3.6, 1.3), (3.1, 2.0), (1.9, 2.5), (0.8, 2.1), (0.3, 1.3), (0.0, 1.4)].map(|(y, r)| (y * u, r * u)), 10, Dab::Own, CHEST);
    k.hose(&[c + v3(2.1, 1.4, 0.0) * u, c + v3(3.2, 1.8, 0.0) * u, c + v3(3.7, 3.4, 0.0) * u], 0.40 * u, Dab::Own, &|_| CHEST);
    for (a, b) in [((-2.1f32, 3.0f32), (-3.6f32, 2.9f32)), ((-3.6, 2.9), (-3.5, 1.4)), ((-3.5, 1.4), (-2.2, 1.1))] {
        strap(k, c + v3(a.0, a.1, 0.0) * u, c + v3(b.0, b.1, 0.0) * u, Vec3::Z, 0.44 * u, 0.44 * u, Dab::Own, CHEST);
    }
    ring(k, c + v3(0.0, 1.95, 0.0) * u, Vec3::Y, 2.46 * u, 0.2 * u, 0.5 * u, 10, Dab::Trim, CHEST);
}

/// Embers, and what stands over them: a picture of a fire, `w` across and `h` down.
pub(super) fn blaze(q: &Coat, x: i32, y: i32, w: i32, h: i32) -> Ink {
    let n = |k: i64| crate::rng::hash01(q.seed ^ 0xF1, &[x as i64, k]);
    let tall = h as f32 * (0.35 + 0.5 * (1.0 - ((x as f32 + 0.5) / w as f32 * 2.0 - 1.0).abs()) * (0.55 + 0.75 * n(1)));
    let up = (h - y) as f32;
    let old = shell::age(q.l) > 4.2;
    let c = if up <= 1.0 { if n(y as i64 + 5) < 0.4 { 0x7A1E10 } else { 0xD8441A } } else if up < tall * 0.45 { 0xFFE08A } else if up < tall * 0.8 { 0xFFA93A } else if up < tall { 0xE8601E } else { 0x2A100C };
    Ink::new(Rgb::hex(if old { 0x1A1412 } else { c }), if c == 0x2A100C || old { Stuff::Enamel } else { Stuff::Lamp })
}

/// Roses, as they are painted on trays: a dark heart, three rings of petals, and leaves wherever there is room. How far from
/// the middle of one, in points, and how large it is.
fn rose(dx: f32, dy: f32, r: f32) -> Option<Rgb> {
    let d = dx.hypot(dy) / r;
    let a = dy.atan2(dx);
    let lobe = 1.0 + 0.10 * (a * 5.0).sin();
    if d < 0.26 { Some(Rgb::hex(0x5E1018)) } else if d < 0.52 * lobe { Some(Rgb::hex(0xD23A34)) } else if d < 0.62 * lobe { Some(Rgb::hex(0x8A1C22)) } else if d < 0.98 * lobe { Some(Rgb::hex(if dy < 0.0 { 0xF08A74 } else { 0xC83A38 })) } else if d < 1.62 && (a * 2.5 + 0.6).sin() > 0.62 { Some(Rgb::hex(if d < 1.25 { 0x3E7A3A } else { 0x6AA050 })) } else { None }
}

fn samovar_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let brass = |r: usize| tone(q, 0xCF9430, r);
    match seat {
        Seat::Head => {
            field(c, q, (0, 46, 52, 13), 0.2, false, &|x, y| {
                // sixteen flutes, and each of them has its own light: a bright edge, and a dark one
                let f = (x as f32 / 6.5).fract();
                let mut i = brass(if f < 0.14 { 5 } else if f < 0.32 { 1 } else if f < 0.55 { 2 } else if f < 0.80 { 3 } else { 4 });
                // plain where it was stamped: three medals on either side, from exhibitions nobody remembers
                for (n, cx) in [26i32, 78].into_iter().enumerate() {
                    for j in -1..=1 {
                        let (dx, dy) = ((x - cx - j * 7) as f32 + 0.5, y as f32 - 8.5 + (j.abs() * 2) as f32);
                        let d = dx.hypot(dy);
                        if d < 3.4 {
                            i = brass(if d > 2.5 { 6 } else if (dx + dy + n as f32).abs() < 1.2 { 0 } else { 2 });
                        }
                    }
                }
                match y { 0 | 1 => brass(1), 2 | 21 => brass(6), 22..=25 => brass(2), _ => i }
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            q.own(c, seat, Rgb::hex(0xEDE6D2), Stuff::Porcelain);
        }
        Seat::Torso => {
            let lacquer = Ink::new(Rgb::hex(0x1B1719), Stuff::Enamel);
            let gold = |up: f32| Ink::new(Rgb::hex(0xC9992F), Stuff::Enamel).lit(up);
            round(c, q, APRON, 5, 0.3, &|s| {
                if s.y < 2 || s.y >= 9 { return gold(if s.y == 0 { 1.0 } else { -0.4 }) }
                let n = if s.side % 2 == 0 { 7 } else { 9 };
                let cell = (s.m + 70 * n).rem_euclid(n) - n / 2;
                if let Some(c) = rose(cell as f32, s.y as f32 - 5.2, 2.7) { return Ink::new(c, Stuff::Enamel) }
                if s.y == 5 && cell.abs() >= n / 2 { gold(0.6) } else { lacquer }
            });
            field(c, q, FIRE, 0.0, true, &|x, y| blaze(q, x, y, 14, 8));
            field(c, q, TRAY, 0.2, true, &|x, y| {
                let (dx, dy) = (x as f32 - 13.5, y as f32 - 18.5);
                let e = line(x, y, (1, 1, 26, 36));
                if e < 0.3 { return gold(0.4) }
                for (cx, cy, r) in [(-7.5f32, -12.0f32, 3.6f32), (7.5, -12.0, 3.6), (-8.0, 11.5, 3.6), (8.0, 11.5, 3.6), (0.0, -14.5, 2.6), (0.0, 14.6, 2.8), (-10.0, 0.0, 2.6), (10.0, 0.0, 2.6)] {
                    if let Some(c) = rose(dx - cx, dy - cy, r) { return Ink::new(c, Stuff::Enamel) }
                }
                lacquer
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            q.own(c, seat, Rgb::hex(0xE9E4DA), Stuff::Porcelain);
        }
        _ => {}
    }
    tones(c, q, seat, 0, 0xCF9430);
    tones(c, q, seat, 1, 0x96502A);
    swatches(c, q, seat, 2, &[(0x35312F, Stuff::Metal)]);
}

/// A gauge. Two windows in it, for whoever stokes to see the fire by, each with a shutter and a lever to work it; a pointer
/// that says how much of everything there is in her just now; and under it the glass that shows how the tea stands, which is
/// as near as brass comes to a mouth.
fn samovar_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let glow = bright(m, st);
    let brass = m.tints().shell;
    let lit = if m.on { 1.0 } else { 0.70 };
    visage::ground(&mut c, m, Rgb::hex(0xEFE8D6).scale(lit), 0.012);
    let ink = Rgb::hex(0x2A2422);
    let how = feel(st);
    // the scale goes most of the way round, and the end of it is red
    let at = |a: f32, r: f32| ((26.0 + a.sin() * r), (26.5 - a.cos() * r));
    for a in -140..=140 {
        let t = a as f32 * PI / 180.0;
        for r in 0..8 {
            let (x, y) = at(t, 20.5 + r as f32 * 0.5);
            if a > 76 { c.set(x as i32, y as i32, Rgb::hex(0xB8322C).scale(lit)) } else if a > 48 { c.set(x as i32, y as i32, Rgb::hex(0xDA9A3C).scale(lit)) }
        }
        let (x, y) = at(t, 24.4);
        c.set(x as i32, y as i32, ink);
        if a % 28 == 0 {
            stroke(&mut c, at(t, 20.0), at(t, 23.6), if a % 56 == 0 { 1.6 } else { 1.0 }, ink);
        }
    }
    let (lid, slant, g) = visage::mien(st);
    // warm on both sides of it, when there is something to be warm about
    for side in [-1.0f32, 1.0] {
        disc(&mut c, (26.0 + side * 13.2, 33.0), (4.6, 3.2), &mut |c, x, y, d| c.over(x, y, Rgb::hex(0xD8604A), (0.16 + 0.6 * st.blush) * (1.0 - d * 0.5) * lit));
    }
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (cx, cy) = (26.0 + side * 9.6, 22.0);
        let gone = st.ruined[i] > 0.35;
        let lid = if gone { 0.4 } else { lid * 0.88 * (1.0 - 0.2 * st.tired) };
        let (shut, merry) = (lid < 0.12, st.smile > 0.4);
        // (let down, a shutter lies level; pulled about by its lever it does not)
        let top = |px: f32| -6.0 + 12.0 * (1.0 - lid.min(1.0)) - slant * side * px * 0.52 + slant.abs() * 1.6;
        let low = 5.6 - 4.4 * ((st.squint[0] + st.squint[1]) * 0.5);
        disc(&mut c, (cx, cy), (7.0, 7.0), &mut |c, x, y, d| {
            let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            if d > 0.84 {
                c.set(x, y, brass.scale(if px + py < -2.0 { 1.20 } else if px + py > 3.0 { 0.58 } else { 0.86 }));
            } else if shut {
                let bend = if merry { 1.4 - px * px * -0.09 - 2.4 } else { 0.8 - px * px * 0.05 };
                c.set(x, y, if (py - bend).abs() < 0.8 { ink } else { brass.scale(0.92) });
            } else if py < top(px) || py > low {
                c.set(x, y, brass.scale(if py < top(px) && py > top(px) - 1.0 { 0.50 } else if py > low { 0.74 } else { 0.96 }));
            } else {
                let q = (px - g[0] * 2.4).hypot(py + g[1] * 2.4);
                let hot = Rgb::hex(0xFFE2A0).lerp(Rgb::hex(0xE4601C), (((px * 0.6).hypot(py - 3.0)) / 7.5).min(1.0));
                let col = Rgb::hex(0x241815).lerp(hot, if gone { 0.0 } else { glow });
                if m.on && !gone && q < 2.5 { c.set(x, y, Rgb::hex(0x1E1210)) } else if glow > 0.05 && !gone { lamp(c, x, y, col) } else { c.set(x, y, col) }
            }
        });
        if m.on && !shut && !gone {
            let (x, y) = ((cx + g[0] * 2.4 - 1.0) as i32, (cy - g[1] * 2.4 - 1.0) as i32);
            if y as f32 > cy + top(x as f32 - cx) { lamp(&mut c, x, y, Rgb::hex(0xFFF6DC)) }
        }
        // the lever
        let y = cy - 9.6 - 2.4 * st.brow[i] + if shut { 1.0 } else { 0.0 };
        stroke(&mut c, (cx - side * 4.6, y + slant * 3.0 + slant.max(0.0) * 1.0), (cx + side * 4.4, y - slant * 2.2), 2.0, ink);
        if m.on && !shut && st.tears > 0.05 {
            // (it is only steam, she says)
            let far = 4 + (13.0 * st.tears) as i32;
            for j in 0..far {
                let x = cx as i32 + side as i32 * 2;
                c.over(x, cy as i32 + 6 + j, Rgb::hex(0x7AA6BE), 0.80);
                if j == (st.clock * 9.0) as i32 % far { c.set(x, cy as i32 + 6 + j, Rgb::hex(0xDFF2FA)); c.set(x + 1, cy as i32 + 6 + j, Rgb::hex(0xDFF2FA)) }
            }
        }
    }
    // how much of it there is
    let full = if m.on { ((m.charge - 0.02) / 0.16).clamp(0.0, 1.0) } else { 0.0 };
    let to = match how { Feel::Glad | Feel::Fond => 16.0, Feel::Sad | Feel::Weeping => -118.0, Feel::Tired => -106.0, Feel::Afraid | Feel::Startled => 100.0 + 12.0 * (st.clock * 17.0).sin(), Feel::Angry => 116.0, Feel::Hurt => 138.0, Feel::Calm => -7.0 };
    let a = (-138.0 + (to + 12.0 * st.open * (st.clock * 11.0).sin() + 138.0) * full) * PI / 180.0;
    let hub = (26.0, 30.0);
    stroke(&mut c, (hub.0 - a.sin() * 4.6, hub.1 + a.cos() * 4.6), hub, 2.4, ink);
    stroke(&mut c, hub, (hub.0 + a.sin() * 10.0, hub.1 - a.cos() * 10.0), 1.6, ink);
    stroke(&mut c, hub, (hub.0 + a.sin() * 17.0, hub.1 - a.cos() * 17.0), 1.0, ink);
    disc(&mut c, hub, (2.6, 2.6), &mut |c, x, y, d| c.set(x, y, brass.scale(if d > 0.7 { 0.55 } else { 1.15 })));
    // the glass: it bends as she does, and it was blown with the ends of it turned up
    let open = (st.open * 6.0).round();
    let half = 6.8 + 2.6 * st.wide + 1.4 * st.smile.max(0.0);
    let bend = if m.on { (st.smile + 0.14).min(1.0) } else { 0.10 };
    for x in (26.0 - half - 0.5) as i32..=(25.5 + half) as i32 {
        let u = (x as f32 + 0.5 - 26.0) / half;
        let y = 40.8 + (bend + st.smirk * u * 0.8) * 5.4 * (0.40 - u * u);
        let (t, b) = ((y - 1.4 - open * 0.35).round() as i32, (y + 1.4 + open * 0.65).round() as i32);
        for py in t..=b {
            let rim = py == t || py == b || u.abs() > 0.90;
            let col = if rim { brass.scale(0.46) } else if st.teeth > 0.45 { if (x + py * 2) % 4 < 2 { Rgb::hex(0xF6E6C4) } else { Rgb::hex(0x9A5A2A) } } else if !m.on { Rgb::hex(0x4A443E) } else if py == t + 1 && open >= 2.0 { Rgb::hex(0xE9DCC0) } else { Rgb::hex(0xC4682A) };
            c.set(x, py, col);
        }
    }
    visage::wear(&mut c, m, st, false);
    c
}

// ------------------------------------------------------------------------------------------------ 2 parcel

/// A box as long as a doorstep, on six wheels that climb one.
static CRATE: Mould = Mould {
    torso: &[[0.0, 11.0, 15.0, 19.0], [3.0, 12.0, 18.0, 20.0], [12.0, 12.4, 20.0, 20.0], [18.0, 11.4, 19.0, 19.0], [20.0, 10.0, 17.0, 17.0]],
    leg: &[[0.0, 1.0, 1.0, 1.0, 14.6], [12.5, 1.0, 1.0, 1.0, 14.6], [24.0, 1.0, 1.0, 1.0, 14.6], [26.0, 1.0, 1.0, 1.0, 14.6]],
    head: [24.0, 19.9, 12.0], shoulder: 29.5, hip: 12.0, crotch: 8.5, knee: 6.3, ankle: 21.0, joint: 2.1, reach: 14.0, foot: [32.6, 5.0], neck: 2.2, ..PLAIN
};
const HULL: Unwrap = Unwrap { x: 0.0, y: 20.0, front: 12.0, side: 19.0 };
const HATCH: Cut = (62, 20, 12, 10);
const NOTE: Cut = (74, 20, 9, 6);
const CASE: Unwrap = Unwrap { x: 0.0, y: 46.0, front: 16.0, side: 10.0 };
const CARD: Cut = (78, 46, 9, 5);

fn parcel(k: &mut Kit) {
    match k.seat { Seat::Head => notice(k), Seat::Torso => crate_on_wheels(k), _ => {} }
}

/// A notice under a hood, a slot below it that puts out a card, and a flag, so that nobody shall back over it.
fn notice(k: &mut Kit) {
    let (g, y0) = (k.hk(), k.s.chin);
    let p = |x: f32, y: f32, z: f32| v3(x * g, y0 + y * g, z * g);
    let q = |y: f32, hw: f32, hf: f32, hb: f32| slice(y0 + y * g, hw * g, hf * g, hb * g, 0.7 * g);
    cased(k, CASE, &[(0.0, q(11.9, 7.0, 2.4, 2.6)), (1.0, q(11.4, 7.7, 3.0, 3.5)), (12.0, q(2.2, 7.7, 3.0, 3.2)), (13.0, q(1.5, 7.0, 2.5, 2.4))], HEAD);
    k.lid_of(&q(11.9, 7.0, 2.4, 2.6), 0.0, true, Dab::SecondDark, HEAD);
    k.lid_of(&q(1.5, 7.0, 2.5, 2.4), 0.0, false, Dab::SecondDark, HEAD);
    // the glass, let into a black frame, and the hood over it, that keeps the sun off
    k.block(p(0.0, 7.1, -3.0), Vec3::new(14.8, 9.0, 0.8) * g, Quat::IDENTITY, 0.35 * g, Dab::Black, HEAD);
    let e = |x: f32, y: f32| p(x, y, -3.46);
    k.screen([e(6.9, 11.2), e(-6.9, 11.2), e(-6.9, 3.0), e(6.9, 3.0)], [0.0, 1.0], [0.20, 0.794]);
    let from = k.b.v.len();
    k.plate(p(0.0, 12.0, -2.2), Vec3::new(16.8, 0.55, 8.4) * g, Quat::IDENTITY, Dab::Shell, HEAD);
    turn(k, from, p(0.0, 12.0, 2.0), rx(-7.0));
    for s in [1.0f32, -1.0] {
        if lost(k, 1 + s as i64, 2.4) {
            continue;
        }
        k.wedge(p(s * 8.15, 8.2, -2.7), Vec3::new(0.5, 7.4, 6.4) * g, Quat::IDENTITY, Vec2::new(1.0, 0.30), Dab::Shell, HEAD);
        // what it feels its way along a hedge with
        k.hub(p(s * 8.0, 5.0, 0.6), Vec3::X, 1.75 * g, 0.9 * g, 10, Dab::Black, Dab::Black, HEAD);
        k.hub(p(s * 8.4, 5.0, 0.6), Vec3::X, 1.15 * g, 0.7 * g, 10, Dab::Glow, Dab::JointDark, HEAD);
    }
    // the card it leaves, half out of its slot, and has been since the last house
    k.plate(p(0.0, 2.2, -2.95), Vec3::new(6.4, 0.7, 0.5) * g, Quat::IDENTITY, Dab::Black, HEAD);
    if !lost(k, 5, 1.8) {
        let q = rx(-30.0) * rz(3.0);
        k.plate(p(0.3, 1.50, -3.75), Vec3::new(4.7, 0.16, 2.6) * g, q, Dab::Second, HEAD);
        pane(k, p(0.3, 1.50, -3.75) + q * v3(0.0, 0.10, 0.0) * g, q * Vec3::NEG_X, q * Vec3::Z, (4.5 * g, 2.5 * g), CARD, HEAD);
    }
    // the turntable under it
    k.cone(p(0.0, 1.7, 0.2), p(0.0, 0.5, 0.2), 2.9 * g, 2.3 * g, 12, Dab::JointDark, Dab::JointDark, HEAD);
    k.hub(p(0.0, 0.2, 0.2), Vec3::Y, 2.6 * g, 0.7 * g, 12, Dab::Black, Dab::Black, HEAD);
    // the port at the back, and what cools it
    k.slots(p(0.0, 8.8, 3.52), Vec3::X, Vec3::Y, 7.0 * g, 3.4 * g, 4, Dab::Black, HEAD);
    // and the flag, on something that whips about
    let whip = W::one(B::Ahoge);
    k.hub(p(0.6, 12.5, -1.0), Vec3::Y, 0.62 * g, 1.0 * g, 8, Dab::Black, Dab::Black, HEAD);
    let tall = if lost(k, 6, 2.8) { 16.5 } else { 25.0 };
    k.rod(p(0.6, tall, -1.0), p(0.6, 12.6, -1.0), 0.17 * g, Dab::JointDark, whip);
    if tall > 20.0 {
        k.ball(p(0.6, 25.2, -1.0), Vec3::splat(0.40 * g), Dab::Glow, whip);
        let torn = shell::age(&k.l) > 1.6;
        let at = |t: f32, y: f32| p(0.7 + 0.9 * (t * 5.0).sin() * t, 22.2 + y * (2.4 - 1.5 * t), -0.8 + 8.2 * t);
        for i in 0..if torn { 3 } else { 5 } {
            let (a, b) = (i as f32 / 5.0, (i + 1) as f32 / 5.0);
            let uv = k.dab(Dab::Trim);
            let t = |x: f32, y: f32| uv + Vec2::new(0.5 + x * 6.0, 3.3 - y * 2.8);
            k.flat([at(a, 1.0), at(a, -1.0), at(b, -1.0), at(b, 1.0)], [t(a, 1.0), t(a, -1.0), t(b, -1.0), t(b, 1.0)], Vec3::X, whip, WHITE);
        }
    }
}

fn crate_on_wheels(k: &mut Kit) {
    let u = k.k;
    let p = |x: f32, y: f32, z: f32| v3(x, y, z) * u;
    // ---- six wheels, two and two and two on arms that give, so that five of them are always on the ground
    for s in [1.0f32, -1.0] {
        let (trim, wide) = ((Dab::Rubber, Dab::Second, Dab::Trim), 4.0 * u);
        for i in [SHIN, TOE] {
            let (c, w) = axle(k, s, i);
            wheel(k, c, s, c.y, wide, Hub::Cap, trim, w);
            tread(k, c, c.y, wide, w);
        }
        let c = p(s * 14.6, 6.3, 13.7);
        wheel(k, c, s, c.y, wide, Hub::Cap, trim, LEVEL);
        tread(k, c, c.y, wide, LEVEL);
        for (a, b) in [((13.7f32, 6.3f32), (6.0f32, 15.6f32)), ((6.0, 15.6), (-6.9, 13.0)), ((-6.9, 13.0), (0.0, 6.3)), ((-6.9, 13.0), (-13.7, 6.3))] {
            strap(k, p(s * 12.5, a.1, a.0), p(s * 12.5, b.1, b.0), Vec3::X, 1.9 * u, 0.9 * u, Dab::JointDark, LEVEL);
        }
        for (z, y, r) in [(6.0f32, 15.6f32, 2.0f32), (-6.9, 13.0, 1.7), (13.7, 6.3, 1.4), (0.0, 6.3, 1.4), (-13.7, 6.3, 1.4)] {
            k.hub(p(s * 12.7, y, z), Vec3::X, r * u, 1.8 * u, 10, Dab::Black, Dab::Joint, LEVEL);
        }
    }
    // ---- the box: a bow in front to push the rain aside, and a flat stern
    let q = |y: f32, hw: f32, hf: f32, hb: f32, ch: f32| slice(y * u, hw * u, hf * u, hb * u, ch * u);
    if shell::open(&k.l) {
        // what is still in there, and whom it was for
        let from = k.b.v.len();
        k.block(p(1.5, 16.5, 4.0), Vec3::new(12.0, 9.0, 14.0) * u, ry(9.0), 0.4 * u, Dab::Second, CHEST);
        k.plate(p(1.5, 16.5, 4.0), Vec3::new(12.3, 9.3, 1.2) * u, ry(9.0), Dab::Trim, CHEST);
        recut(k, from, Dab::Second, 0);
        recut(k, from, Dab::Trim, 2);
        cage(k, (10.0 * u, 14.6 * u, 17.6 * u), (9.4 * u, 28.4 * u), 0.7 * u, CHEST);
        k.hub(p(-5.6, 14.0, -9.0), Vec3::Z, 2.6 * u, 6.4 * u, 10, Dab::JointDark, Dab::Joint, CHEST);
        k.block(p(5.0, 13.0, -9.6), Vec3::new(6.4, 6.0, 7.4) * u, Quat::IDENTITY, 0.5 * u, Dab::Bone, CHEST);
        k.cable(&[p(5.0, 16.0, -9.6), p(3.0, 21.0, -7.0), p(0.6, 25.0, -2.0), p(0.0, 28.6, 0.0)], 0.44 * u, 0, &|_| CHEST);
        k.cable(&[p(-5.0, 16.6, -9.0), p(-3.4, 20.0, -4.0), p(-0.8, 24.0, -1.6), p(0.0, 28.6, 0.0)], 0.44 * u, 2, &|_| CHEST);
    }
    let top = q(29.0, 10.8, 14.0, 19.2, 2.6);
    cased(k, HULL, &[(0.0, top), (0.6, q(28.2, 11.6, 15.4, 19.9, 2.8)), (5.0, q(19.0, 12.4, 19.4, 20.2, 3.0)), (8.6, q(11.6, 12.0, 19.6, 19.8, 3.0)), (10.0, q(8.6, 10.2, 17.0, 17.4, 2.6))], CHEST);
    k.lid_of(&top, 0.0, true, Dab::Shell, CHEST);
    k.lid_of(&q(8.6, 10.2, 17.0, 17.4, 2.6), 0.0, false, Dab::Black, CHEST);
    // a rubber lip all the way round it, at the height of a shin
    k.band(&q(11.2, 12.0, 19.6, 19.8, 3.0), 0.55 * u, 1.7 * u, Dab::Rubber, CHEST);
    // the hatch: what it is all for. It opens for a number that somebody has forgotten
    let l = Sec { cz: 11.4 * u, ..q(30.9, 10.6, 7.4, 7.6, 1.6) };
    let low = Sec { y: 29.2 * u, hw: 11.4 * u, hf: 8.2 * u, hb: 8.4 * u, ..l };
    k.band(&Sec { y: 29.3 * u, ..low }, 0.12 * u, 0.7 * u, Dab::Rubber, CHEST);
    k.hull(v3(0.0, 0.0, 11.5 * u), Quat::IDENTITY, &[[30.9 * u, 10.6 * u, 7.5 * u, 0.0, 0.0], [30.2 * u, 11.4 * u, 8.3 * u, 0.0, 0.0], [29.3 * u, 11.4 * u, 8.3 * u, 0.0, 0.0]], 0.22, Dab::Second, &|_| CHEST);
    pane(k, p(0.0, 30.94, 11.5), Vec3::NEG_X, Vec3::Z, (18.4 * u, 13.4 * u), HATCH, CHEST);
    for s in [1.0f32, -1.0] {
        k.hub(p(s * 6.0, 30.0, 3.0), Vec3::X, 0.95 * u, 4.0 * u, 8, Dab::JointDark, Dab::Black, CHEST);
        k.rod(p(s * 4.0, 29.6, 20.0), p(s * 4.0, 30.0, 22.0), 0.5 * u, Dab::Black, CHEST);
        // lamps, fore and aft
        let c = p(s * 7.6, 22.4, -17.9);
        k.hub(c, v3(0.0, 0.16, -1.0), 2.3 * u, 1.5 * u, 10, Dab::Black, Dab::Black, CHEST);
        if !lost(k, 10 + s as i64, 1.7) {
            k.hub(c - v3(0.0, 0.0, 0.5 * u), v3(0.0, 0.16, -1.0), 1.7 * u, 1.0 * u, 8, Dab::Glow, Dab::Glow, CHEST);
        }
        let from = k.b.v.len();
        k.block(p(s * 8.4, 21.6, 20.3), Vec3::new(3.4, 1.7, 0.8) * u, Quat::IDENTITY, 0.25 * u, Dab::Glow, CHEST);
        recut(k, from, Dab::Glow, 1);
    }
    k.rod(p(-4.4, 30.0, 22.0), p(4.4, 30.0, 22.0), 0.7 * u, Dab::Black, CHEST);
    // somebody's, that would not go in with the rest
    if !lost(k, 14, 2.6) {
        let from = k.b.v.len();
        let r = ry(-14.0);
        k.block(p(-3.0, 33.4, 13.6), Vec3::new(9.6, 5.2, 7.2) * u, r, 0.25 * u, Dab::Second, CHEST);
        recut(k, from, Dab::Second, 0);
        let from = k.b.v.len();
        k.plate(p(-3.0, 33.4, 13.6), Vec3::new(9.8, 5.4, 0.55) * u, r, Dab::Second, CHEST);
        k.plate(p(-3.0, 33.4, 13.6), Vec3::new(0.55, 5.4, 7.4) * u, r, Dab::Second, CHEST);
        k.block(p(-3.0, 36.3, 13.6), Vec3::new(2.0, 0.7, 1.4) * u, r * ry(40.0), 0.2 * u, Dab::Second, CHEST);
        recut(k, from, Dab::Second, 2);
        pane(k, p(-3.0, 36.06, 13.6) + r * v3(2.5, 0.0, -1.8) * u, r * Vec3::NEG_X, r * Vec3::Z, (3.6 * u, 2.4 * u), NOTE, CHEST);
    }
    // ---- a stalk for what it says it with, and the plates where arms would have been a kindness
    let (y0, y1) = (28.8 * u, k.s.chin + 0.6 * u);
    k.cone(v3(0.0, y0 + 1.6 * u, 0.2 * u), v3(0.0, y0, 0.2 * u), 2.6 * u, 4.0 * u, 12, Dab::JointDark, Dab::JointDark, CHEST);
    if k.bare[0] {
        k.socket(v3(0.0, y0 + 1.8 * u, 0.2 * u), Vec3::Y, 2.3 * u, CHEST);
    } else {
        k.bellows(v3(0.0, y1, 0.2 * u), v3(0.0, y0 + 1.2 * u, 0.2 * u), 2.3 * u, 0.4 * u, 3, &|t| W::mix(B::Neck, B::Chest, t));
        k.cable(&[v3(2.0 * u, y1 - 0.6 * u, 1.4 * u), v3(2.9 * u, y0 + 3.0 * u, 2.6 * u), v3(2.6 * u, y0 + 0.4 * u, 3.6 * u)], 0.36 * u, 0, &|t| W::mix(B::Neck, B::Chest, t));
    }
    shoulders(k, 11.7 * u, 1.6 * u, Dab::Shell, CHEST);
}
/// Lugs on a tyre.
fn tread(k: &mut Kit, c: Vec3, r: f32, wide: f32, w: W) {
    for i in 0..8 {
        let a = (i as f32 + 0.25) / 8.0 * TAU;
        let d = v3(0.0, a.cos(), a.sin());
        for s in [1.0f32, -1.0] {
            let d = Quat::from_rotation_x(s * 0.2) * d;
            k.plate(c + d * r * 0.985 + Vec3::X * s * wide * 0.26, Vec3::new(wide * 0.44, r * 0.10, r * 0.24), facing(d, Vec3::X) * ry(90.0), Dab::Rubber, w);
        }
    }
}

fn parcel_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let (plum, cream) = (Ink::new(t.shell, Stuff::Enamel), Ink::new(t.second, Stuff::Enamel));
    let (black, white, red) = (Ink::new(Rgb::hex(0x24222A), Stuff::Enamel), Ink::new(Rgb::hex(0xEFECE4), Stuff::Plastic), Ink::new(Rgb::hex(0xC43A2E), Stuff::Plastic));
    let old = shell::age(q.l);
    let n = |k: i64| crate::rng::hash01(q.seed ^ 0xB007, &[k]);
    match seat {
        Seat::Head => {
            round(c, q, CASE, 13, 0.2, &|s| {
                let i = if s.side == 0 { cream.lit(-0.6) } else { cream };
                if s.side == 2 && s.y == 21 || s.side % 2 == 1 && (s.m == 0) && s.y > 3 { i.seam(0.4) } else if s.side == 2 && shell::written("DS4", s.m + 5, s.y - 15) { plum } else { i.seam((s.y.min(25 - s.y) as f32) * 0.5) }
            });
            field(c, q, CARD, 0.2, true, &|x, y| if y == 2 && within(x, y, (2, 2, 13, 1)) || y > 3 && y < 9 && y % 2 == 0 && within(x, y, (2, 0, 10 + y % 3, 9)) { black } else { white });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            round(c, q, HULL, 10, 0.6, &|s| {
                let (m, y) = (s.m, s.y);
                // a cream band with the firm's name in it, and under it whatever has been stuck on since
                let mut i = if (4..=10).contains(&y) { if s.side % 2 == 1 && shell::written("DOORSTEP", m + 15, y - 5) { plum } else { cream } } else { plum };
                if y == 4 || y == 10 { i = i.seam(0.6) }
                if y == 11 { i = Ink::new(t.trim, Stuff::Enamel) }
                match s.side {
                    1 | 3 => {
                        // this way up
                        if within(m, y, (8, 13, 9, 6)) { i = if y == 18 || matches!((m - 8, y - 13), (2, _) | (6, _) | (1, 1) | (3, 1) | (5, 1) | (7, 1)) { black } else { white } }
                        // and mind how you go
                        if within(m, y, (-17, 13, 15, 5)) && old > 0.7 { i = if within(m, y, (-16, 14, 13, 3)) && (m + y) % 3 != 0 { white } else { red } }
                    }
                    0 => {
                        // what it hears with and calls out with; what it is called
                        if within(m, y, (-5, 13, 10, 4)) && (m + y) % 2 == 0 { i = black }
                        if within(m, y, (-6, 5, 12, 5)) { i = if shell::written(&format!("{:03}", q.seed % 1000), m + 6, y - 5) { black } else { cream } }
                    }
                    _ => if within(m, y, (-8, 12, 16, 6)) { i = if (m + y).rem_euclid(6) < 3 { red } else { white } },
                }
                // somebody's boot
                for b in 0..if old > 0.8 { 3 + (old * 1.5) as i64 } else { 0 } {
                    if (n(b * 7) * 4.0) as usize != s.side {
                        continue;
                    }
                    let (bx, by) = ((n(b * 7 + 1) * 24.0) as i32 - 12, 7 + (n(b * 7 + 2) * 7.0) as i32);
                    let (dx, dy) = (m - bx, y - by);
                    if within(dx, dy, (0, 0, 9, 4)) && !(dx == 5 || dx == 0 && (dy == 0 || dy == 3) || dx == 8 && (dy == 0 || dy == 3)) { i = Ink { c: i.c.mix(Rgb::hex(0x4A4038), if dx % 2 == 0 { 0.62 } else { 0.30 }), ..i } }
                    if dy == 4 && (0..9).contains(&dx) { i = i.lit(1.2) }
                }
                i
            });
            field(c, q, HATCH, 0.2, true, &|x, y| {
                let e = line(x, y, (1, 1, 22, 18));
                // nine buttons and a lamp; a hand pointing at them
                let (kx, ky) = (x - 14, y - 4);
                if within(kx, ky, (0, 0, 8, 11)) { return if kx % 3 < 2 && ky % 3 < 2 && ky < 9 && kx < 8 { white } else if ky > 9 { Ink::new(Rgb::hex(0x6AD070), Stuff::Lamp) } else { black } }
                if shell::written("NO", x - 3, y - 4) || shell::written("CASH", x - 3 + 1, y - 11) && x < 14 { return plum }
                cream.seam(e.abs() + 0.2)
            });
            field(c, q, NOTE, 0.2, true, &|x, y| if y > 1 && y < 10 && y % 2 == 0 && x > 1 && x < 15 - (y % 3) * 2 { black } else { white });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            swatches(c, q, seat, 0, &[(0xB08A5C, Stuff::Cloth), (0xE0382C, Stuff::Lamp), (0xE8DDC0, Stuff::Cloth)]);
        }
        _ => {}
    }
}

/// It has a notice for everything, and all of them were written by somebody else, about something else.
fn parcel_says(how: Feel) -> [&'static str; 2] {
    match how {
        Feel::Calm => ["SORRY WE", "MISSED YOU"], Feel::Glad => ["YOU ARE IN", "SIGN HERE"], Feel::Fond => ["THIS ONE IS", "FOR YOU"], Feel::Sad => ["NOBODY", "AT HOME"], Feel::Weeping => ["PLEASE", "KEEP DRY"],
        Feel::Afraid => ["DO NOT DROP", "DO NOT KICK"], Feel::Startled => ["HELLO", "ANYONE"], Feel::Angry => ["RETURN TO", "SENDER"], Feel::Hurt => ["DAMAGED IN", "TRANSIT"], Feel::Tired => ["OUT OF", "HOURS"],
    }
}
fn parcel_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::filled(FACE, FACE, Rgb::hex(0x141019));
    let glow = bright(m, st);
    let back = Rgb::hex(0x1C1424).lerp(Rgb::hex(0x2E1E38), glow);
    visage::glass(&mut c, m, 0, 8, FACE, 36, back, 9.0);
    let how = feel(st);
    let col = m.tints().glow;
    let hue = match how { Feel::Angry | Feel::Hurt => Rgb::hex(0xFF6A3A), Feel::Sad | Feel::Weeping => col.mix(Rgb::hex(0x9AC0FF), 0.62), Feel::Fond => col.mix(Rgb::hex(0xFF8AA0), 0.5), _ => col };
    let hue = back.lerp(hue, glow);
    let (lid, slant, g) = visage::mien(st);
    let lid = lid * (1.0 - 0.25 * st.tired);
    if m.on {
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            // two blocks of dots for eyes: what is not lit is a lid
            let cx = 26.0 + side * 11.0 + g[0] * 2.0;
            let cy = 18.2 - g[1] * 1.6;
            for y in 11..27 {
                for x in 4..48 {
                    let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                    if px.abs() > 6.0 || py.abs() > 6.0 || px.abs() > 5.0 && py.abs() > 5.0 { continue }
                    let top = -6.0 + 12.0 * (1.0 - lid.min(1.0)) - (lid - 1.0).max(0.0) * 4.0 - slant * side * px * 0.62 + slant.abs() * 2.0;
                    let low = 6.0 - 5.0 * ((st.squint[0] + st.squint[1]) * 0.5);
                    let shut = lid < 0.12;
                    let on = if st.ruined[i] > 0.35 { m.h(x as i64, y as i64) < 0.12 } else if how == Feel::Hurt { (-px * side - 2.4 + py.abs() * 0.9).abs() < 1.5 } else if shut { (py - if st.smile > 0.4 { px * px * 0.06 - 1.0 } else { 1.5 }).abs() < 1.0 } else { py > top && py < low };
                    if !on { continue }
                    let (qx, qy) = (px - g[0] * 2.0, py + g[1] * 2.0);
                    // what it looks with: a hole in the light
                    if !shut && how != Feel::Hurt && qx.abs() < 2.0 && qy.abs() < 2.4 + 0.8 * st.pupil[i] { continue }
                    lamp(&mut c, x, y, if qx + qy < -5.0 { hue.lerp(Rgb::WHITE, 0.35 * glow) } else { hue });
                }
            }
            if st.tears > 0.05 {
                for j in 0..3 {
                    let y = 25 + ((st.clock * 12.0) as i32 + j * 4 + i as i32 * 2) % 14;
                    lamp(&mut c, (26.0 + side * 13.0) as i32, y, Rgb::hex(0x8AD0FF).scale(glow));
                    lamp(&mut c, (26.0 + side * 13.0) as i32, y + 1, Rgb::hex(0x8AD0FF).scale(glow));
                }
            }
        }
    }
    let said = if m.charge < 0.10 && m.on { ["LAST", "COLLECTION"] } else { parcel_says(how) };
    let (hurt, speaks) = (how == Feel::Hurt, m.on && st.open > 0.5 && how == Feel::Calm);
    let jump = if hurt { ((st.clock * 21.0).sin() * 1.6) as i32 } else { 0 };
    for (i, w) in said.iter().enumerate() {
        if speaks && i == 1 {
            continue;
        }
        let y = 29 + i as i32 * 7;
        let wide = shell::long(w);
        for dy in 0..5 {
            for dx in 0..wide {
                if shell::written(w, dx, dy) {
                    let (x, y) = (26 - wide / 2 + dx + if i == 0 { jump } else { -jump }, y + dy);
                    if m.on { lamp(&mut c, x, y, hue) } else { c.over(x, y, Rgb::hex(0x5A4A5E), 0.55) }
                }
            }
        }
    }
    // when it speaks, a line that jumps, where the end of the sentence was
    if speaks {
        for x in 5..47 {
            let a = (st.open * 3.8 * (x as f32 * 0.9 + st.clock * 19.0).sin() * (1.0 - ((x - 26) as f32 / 22.0).powi(2))).round() as i32;
            for y in a.min(0)..=a.max(0) {
                lamp(&mut c, x, 38 + y, hue.lerp(Rgb::WHITE, 0.25));
            }
        }
    }
    visage::scan(&mut c, m, st, 0, 8, FACE, 36, true);
    for y in 9..43 {
        for x in 0..FACE {
            // (what is lit is lit between the lines as well, only not so much)
            let p = c.rgb(x, y);
            if p.lum() > 0.34 { lamp(&mut c, x, y, p) }
        }
    }
    if m.age() > 2.2 {
        visage::crack(&mut c, m, (4.0 + 30.0 * m.h(1, 7), 9.0), (20.0 + 30.0 * m.h(1, 8), 42.0), 60, 0.9);
        visage::crack(&mut c, m, (50.0, 14.0 + 18.0 * m.h(2, 7)), (24.0, 24.0 + 10.0 * m.h(2, 8)), 90, 0.8);
    }
    visage::wear(&mut c, m, st, false);
    c
}

// ------------------------------------------------------------------------------------------------ 3 plug

/// A post on a skirt, with a drum of cable at either shoulder.
static POST: Mould = Mould {
    torso: &[[0.0, 5.0, 4.2, 4.2], [1.0, 5.9, 5.0, 5.0], [16.0, 6.3, 5.4, 5.4], [17.4, 9.0, 8.6, 8.6], [18.4, 10.6, 10.0, 10.0], [20.0, 11.0, 10.4, 10.4]],
    arm: &[[0.0, 1.7, 3.4], [4.0, 1.2, 1.4], [16.0, 1.1, 1.3], [20.0, 1.3, 1.5]],
    leg: &[[0.0, 1.0, 1.0, 1.0, 7.4], [12.5, 1.0, 1.0, 1.0, 7.4], [24.0, 1.0, 1.0, 1.0, 6.4], [26.0, 1.0, 1.0, 1.0, 6.4]],
    head: [13.6, 15.4, 8.0], shoulder: 36.6, hip: 8.0, crotch: 5.0, knee: 2.9, ankle: 4.6, joint: 2.9, elbow: 12.0, wrist: 20.4, hand: 5.4, reach: 8.2, foot: [14.0, 4.0], neck: 2.0,
};
const PILLAR: Unwrap = Unwrap { x: 0.0, y: 20.0, front: 12.0, side: 10.0 };
const SKIRT: Unwrap = Unwrap { x: 44.0, y: 20.0, front: 22.0, side: 20.0 };
const FACEPLATE: Unwrap = Unwrap { x: 0.0, y: 46.0, front: 17.0, side: 9.0 };

fn plug(k: &mut Kit) {
    let from = k.b.v.len();
    match k.seat { Seat::Head => outlet(k), Seat::Torso => post(k), Seat::ArmL | Seat::ArmR => flex(k), _ => {} }
    polished(k, from, 0);
}

/// A plate with two holes and an earth, in a box to keep the wet out, with the lid of it propped up for good.
fn outlet(k: &mut Kit) {
    let (g, y0) = (k.hk(), k.s.chin);
    let p = |x: f32, y: f32, z: f32| v3(x * g, y0 + y * g, z * g);
    let q = |y: f32, hw: f32, hf: f32, hb: f32| slice(y0 + y * g, hw * g, hf * g, hb * g, 0.9 * g);
    cased(k, FACEPLATE, &[(0.0, q(11.5, 5.4, 1.6, 2.6)), (0.8, q(11.0, 6.1, 2.2, 3.2)), (12.2, q(1.0, 6.1, 2.2, 3.2)), (13.0, q(0.5, 5.4, 1.6, 2.6))], HEAD);
    k.lid_of(&q(11.5, 5.4, 1.6, 2.6), 0.0, true, Dab::ShellLight, HEAD);
    k.lid_of(&q(0.5, 5.4, 1.6, 2.6), 0.0, false, Dab::ShellDark, HEAD);
    k.block(p(0.0, 6.0, -2.4), Vec3::new(11.5, 10.1, 0.9) * g, Quat::IDENTITY, 0.4 * g, Dab::Rubber, HEAD);
    k.block(p(0.0, 6.0, -2.8), Vec3::new(11.0, 9.6, 1.0) * g, Quat::IDENTITY, 0.5 * g, Dab::Second, HEAD);
    let e = |x: f32, y: f32| p(x, y, -3.34);
    k.screen([e(5.1, 10.4), e(-5.1, 10.4), e(-5.1, 1.6), e(5.1, 1.6)], [0.03, 0.97], [0.03, 0.97]);
    // the lid: two hinges, a lip all round, and a notice inside it that nobody has read
    if !lost(k, 1, 2.7) {
        let from = k.b.v.len();
        let c = |x: f32, y: f32, z: f32| p(x, 11.6 + y, -1.0 + z);
        k.block(c(0.0, 0.3, -3.6), Vec3::new(13.2, 0.8, 7.6) * g, Quat::IDENTITY, 0.3 * g, Dab::Shell, HEAD);
        for s in [1.0f32, -1.0] {
            k.wedge(c(s * 6.3, -0.5, -3.7), Vec3::new(0.7, 1.4, 7.2) * g, Quat::IDENTITY, Vec2::new(1.0, 0.9), Dab::Shell, HEAD);
        }
        k.wedge(c(0.0, -0.5, -7.1), Vec3::new(13.2, 1.4, 0.7) * g, Quat::IDENTITY, Vec2::new(0.94, 1.0), Dab::Shell, HEAD);
        k.plate(c(0.0, -0.13, -3.7), Vec3::new(9.4, 0.08, 4.6) * g, Quat::IDENTITY, Dab::SecondDark, HEAD);
        k.block(c(0.0, -1.1, -7.5), Vec3::new(2.4, 1.3, 0.6) * g, Quat::IDENTITY, 0.2 * g, Dab::Trim, HEAD);
        turn(k, from, p(0.0, 11.6, -1.0), rx(24.0));
    }
    for s in [1.0f32, -1.0] {
        k.hub(p(s * 3.6, 11.7, -0.8), Vec3::X, 0.62 * g, 2.0 * g, 8, Dab::JointDark, Dab::Joint, HEAD);
        // clips for a cable that is not in use, which none ever is
        k.hub(p(s * 6.3, 6.0, 0.8), Vec3::X, 1.5 * g, 0.7 * g, 10, Dab::Black, Dab::Black, HEAD);
        ring(k, p(s * 6.9, 6.0, 0.8), Vec3::X, 1.5 * g, 0.5 * g, 0.7 * g, 10, Dab::Trim, HEAD);
    }
    // what comes in at the back of it
    k.slots(p(0.0, 8.0, 3.24), Vec3::X, Vec3::Y, 6.0 * g, 3.6 * g, 4, Dab::Black, HEAD);
    k.hub(p(0.0, 3.4, 3.4), Vec3::Z, 1.5 * g, 1.2 * g, 10, Dab::Black, Dab::Joint, HEAD);
    k.hose(&[p(0.0, 3.4, 3.8), p(0.0, 2.9, 4.7), p(0.0, 1.0, 4.3), p(0.0, 0.0, 2.2)], 0.62 * g, Dab::Rubber, &|_| HEAD);
    k.hub(p(0.0, 0.25, 0.3), Vec3::Y, 2.6 * g, 0.9 * g, 12, Dab::Black, Dab::Black, HEAD);
}

fn post(k: &mut Kit) {
    let u = k.k;
    let p = |x: f32, y: f32, z: f32| v3(x, y, z) * u;
    let q = |y: f32, hw: f32, hd: f32, ch: f32| slice(y * u, hw * u, hd * u, hd * u, ch * u);
    // ---- under the skirt: wheels, and two copper brushes that feel for a live plate in the road
    for s in [1.0f32, -1.0] {
        let (c, w) = axle(k, s, SHIN);
        wheel(k, c, s, c.y, 2.0 * u, Hub::Cap, (Dab::Rubber, Dab::JointDark, Dab::Joint), w);
        let (c, w) = axle(k, s, TOE);
        k.hub(v3(c.x, 2.9 * u, c.z), Vec3::Y, 1.2 * u, 1.0 * u, 8, Dab::Black, Dab::Black, w);
        for i in 0..12 {
            let (a, r) = (i as f32 / 12.0 * TAU, if i % 2 == 0 { 2.1 } else { 1.7 });
            k.wedge(v3(c.x, 1.35 * u, c.z) + v3(a.sin(), 0.0, a.cos()) * r * 0.72 * u, Vec3::new(0.62, 2.5, 0.40) * u, Quat::from_rotation_y(a) * rx(-24.0), Vec2::new(1.5, 1.2), if i % 2 == 0 { Dab::Joint } else { Dab::Rust }, w);
        }
        wheel(k, p(s * 5.6, 1.6, 7.4), s, 1.6 * u, 1.4 * u, Hub::Cap, (Dab::Rubber, Dab::JointDark, Dab::Joint), LEVEL);
    }
    // ---- the skirt
    let skirt = [(0.0, q(10.2, 6.6, 5.7, 1.6)), (0.8, q(9.3, 8.6, 8.0, 2.8)), (1.6, q(8.2, 10.3, 9.7, 3.6)), (5.0, q(3.0, 11.0, 10.4, 4.0)), (6.0, q(1.9, 10.7, 10.1, 3.9))];
    cased(k, SKIRT, &skirt, CHEST);
    k.lid_of(&skirt[4].1, 0.0, false, Dab::Black, CHEST);
    k.band(&q(5.4, 10.7, 10.1, 3.8), 0.55 * u, 1.5 * u, Dab::Rubber, CHEST);
    // ---- the post, and what is in it
    if shell::open(&k.l) {
        // three coils on one iron core, that hum
        cage(k, (4.7 * u, 3.9 * u, 3.9 * u), (9.0 * u, 35.6 * u), 0.6 * u, CHEST);
        k.block(p(0.0, 20.0, 0.8), Vec3::new(8.0, 13.0, 2.4) * u, Quat::IDENTITY, 0.5 * u, Dab::Bone, CHEST);
        for x in [-2.7f32, 0.0, 2.7] {
            k.hub(p(x, 20.0, 0.8), Vec3::Y, 1.5 * u, 8.6 * u, 10, Dab::Joint, Dab::Black, CHEST);
        }
        k.cable(&[p(-3.6, 33.0, -1.6), p(-3.8, 28.0, -2.8), p(-3.0, 24.4, -2.0), p(-2.7, 23.6, 0.0)], 0.5 * u, 0, &|_| CHEST);
        k.cable(&[p(3.4, 33.0, -1.6), p(3.9, 27.0, -2.9), p(3.0, 24.4, -2.0), p(2.7, 23.6, 0.0)], 0.5 * u, 1, &|_| CHEST);
        k.cable(&[p(0.4, 33.0, -2.0), p(1.4, 27.0, -3.2), p(-0.6, 24.8, -2.0), p(0.0, 23.6, 0.0)], 0.5 * u, 3, &|_| CHEST);
    }
    let top = q(36.4, 5.0, 4.2, 1.2);
    cased(k, PILLAR, &[(0.0, top), (0.7, q(35.7, 5.8, 5.0, 1.4)), (23.4, q(11.0, 6.3, 5.4, 1.5)), (24.0, q(10.0, 6.4, 5.5, 1.5))], CHEST);
    k.lid_of(&top, 0.0, true, Dab::ShellLight, CHEST);
    // a lamp for every one she is feeding
    let busy = 2 + (crate::rng::hash01(k.l.seed as u64, &[88]) * 4.0) as usize;
    for i in 0..6 {
        let c = p(-3.0, 28.4 - 2.3 * i as f32, -5.22 - 0.018 * (7.7 + 2.3 * i as f32));
        k.hub(c, Vec3::Z, 0.90 * u, 0.5 * u, 8, Dab::Black, Dab::Black, CHEST);
        let on = i < busy && !lost(k, 30 + i as i64, 2.4);
        k.hub(c - v3(0.0, 0.0, 0.34 * u), Vec3::NEG_Z, 0.66 * u, 0.5 * u, 8, if on { Dab::Glow } else { Dab::Glass }, if on { Dab::Glow } else { Dab::Glass }, CHEST);
    }
    // a red knob that would put all of them out
    k.hub(p(2.6, 14.6, -5.6), Vec3::Z, 1.7 * u, 0.5 * u, 10, Dab::Trim, Dab::Trim, CHEST);
    let from = k.b.v.len();
    k.cone(p(2.6, 14.6, -7.0), p(2.6, 14.6, -5.7), 1.0 * u, 1.35 * u, 10, Dab::Second, Dab::Second, CHEST);
    recut(k, from, Dab::Second, 1);
    // and a handle at the back, for when it is she who has stopped
    for s in [1.0f32, -1.0] {
        k.block(p(s * 3.0, 30.0, 6.0), Vec3::new(1.0, 1.4, 2.2) * u, Quat::IDENTITY, 0.25 * u, Dab::Black, CHEST);
    }
    k.rod(p(-3.4, 30.0, 6.9), p(3.4, 30.0, 6.9), 0.55 * u, Dab::Black, CHEST);
    // ---- neck and shoulders
    let y = k.s.chin;
    k.cone(p(0.0, 37.0, 0.2), p(0.0, 36.2, 0.2), 2.6 * u, 3.6 * u, 12, Dab::JointDark, Dab::JointDark, CHEST);
    if k.bare[0] {
        k.socket(p(0.0, 36.9, 0.2), Vec3::Y, 2.0 * u, CHEST);
    } else {
        k.bellows(v3(0.0, y + 0.8 * u, 0.2 * u), p(0.0, 36.6, 0.2), 1.9 * u, 0.36 * u, 2, &|t| W::mix(B::Neck, B::Chest, t));
    }
    shoulders(k, 5.8 * u, 2.2 * u, Dab::Second, CHEST);
}

/// A drum with a good many yards on it, a length let off, and what it ends in.
fn flex(k: &mut Kit) {
    let a = k.arm();
    let (u, side) = (k.k, k.side());
    let [_, up, fo, ha, _, th] = a.upper;
    let x = Vec3::X * side;
    let c = a.shoulder;
    // the drum: two cheeks, and the cable wound between them
    for s in [1.0f32, -1.0] {
        let o = c + x * s * 1.25 * u;
        k.cone(o + x * s * 0.35 * u, o - x * s * 0.15 * u, 3.0 * u, 3.5 * u, 14, Dab::Shell, Dab::Shell, W::one(up));
    }
    let n = 12;
    for (i, r) in [2.95f32, 3.1, 2.9].into_iter().enumerate() {
        hoop(k, c + x * (i as f32 - 1.0) * 0.72 * u, x, &[(0.36 * u, 2.4 * u), (0.2 * u, r * u), (-0.2 * u, r * u), (-0.36 * u, 2.4 * u)], n, Dab::Trim, W::one(up));
    }
    k.hub(c + x * 1.75 * u, x, 1.5 * u, 0.5 * u, 10, Dab::Second, Dab::Second, W::one(up));
    k.stencil(if k.made() < 0.0 { "L" } else { "N" }, c + x * 2.02 * u, Vec3::NEG_Z * side, Vec3::Y, 1.5 * u, Dab::Black, W::one(up));
    // what is let off it hangs as it likes, and bends where an arm does
    let (e, w) = (a.elbow, a.wrist);
    let pts = [c + (x * 0.3 + v3(0.0, -1.6, -2.7)) * u, c.lerp(e, 0.42) + (x * 0.9 + v3(0.0, 0.0, -1.6)) * u, e + x * 0.4 * u, e.lerp(w, 0.55) + (x * 0.2 + v3(0.0, 0.0, 0.3)) * u, w + Vec3::Y * 0.9 * u];
    let bend = move |t: f32| { let q = ((t - 0.40) / 0.20).clamp(0.0, 1.0); W::mix(up, fo, q * q * (3.0 - 2.0 * q)) };
    k.hose(&pts, 0.95 * u, Dab::Trim, &bend);
    if shell::age(&k.l) > 1.7 {
        // mended, more than once, and not by anybody who was paid to
        let from = k.b.v.len();
        k.hub(c.lerp(e, 0.62) + x * 0.75 * u, (c - e).normalize() + x * 0.1, 1.15 * u, 1.6 * u, 8, Dab::Black, Dab::Black, W::one(up));
        k.hub(e.lerp(w, 0.62) + x * 0.2 * u, Vec3::Y, 1.12 * u, 1.3 * u, 8, Dab::Rubber, Dab::Rubber, W::one(fo));
        let _ = from;
    }
    let hw = W::one(ha);
    k.bellows(w + Vec3::Y * 1.3 * u, w - Vec3::Y * 0.9 * u, 1.35 * u, 0.32 * u, 3, &|_| hw);
    // the plug: something to hold it by, a face, two pins and a longer one
    let g = a.hand / 5.4;
    k.hull(w, Quat::IDENTITY, &[[-0.7 * g, 1.10 * g, 1.25 * g, 0.0, 0.0], [-1.3 * g, 1.65 * g, 1.95 * g, 0.0, 0.0], [-2.8 * g, 1.55 * g, 1.80 * g, 0.0, 0.0], [-3.3 * g, 1.75 * g, 2.35 * g, 0.0, 0.0], [-4.3 * g, 1.75 * g, 2.35 * g, 0.0, 0.0], [-4.6 * g, 1.45 * g, 2.05 * g, 0.0, 0.0]], 0.42, Dab::Second, &|_| hw);
    for (z, x2, long, r) in [(-1.05f32, -0.55f32, 1.5f32, 0.36f32), (1.05, -0.55, 1.5, 0.36), (0.0, 0.75, 1.9, 0.42)] {
        let b = w + v3(side * x2 * g, -4.5 * g, z * g);
        if !lost(k, 40 + (z * 2.0) as i64, 3.0) {
            k.cone(b, b - Vec3::Y * long * g, r * g, r * 0.8 * g, 8, Dab::Joint, Dab::Joint, hw);
        }
    }
    for i in 0..3 {
        k.plate(w + v3(side * 1.62 * g, (-1.7 - 0.45 * i as f32) * g, 0.0), Vec3::new(0.12, 0.2, 2.2) * g, Quat::IDENTITY, Dab::Black, hw);
    }
    // a catch to let go with
    let fore = k.side() * k.made();
    k.block(w + v3(0.0, -2.0 * g, -2.15 * g * fore), Vec3::new(1.1, 1.9, 0.7) * g, Quat::IDENTITY, 0.2 * g, Dab::Shell, W::one(th));
}

fn plug_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let (blue, cream) = (Ink::new(t.shell, Stuff::Enamel), Ink::new(t.second, Stuff::Plastic));
    let (black, white) = (Ink::new(Rgb::hex(0x211F22), Stuff::Enamel), Ink::new(Rgb::hex(0xF2EFE6), Stuff::Enamel));
    let sun = Ink::new(Rgb::hex(0xF0C030), Stuff::Enamel);
    match seat {
        Seat::Head => {
            round(c, q, FACEPLATE, 13, 0.2, &|s| if s.side % 2 == 1 && (s.m == -4) { blue.seam(0.4) } else { blue.seam(s.y.min(25 - s.y) as f32 * 0.5) });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            round(c, q, PILLAR, 24, 0.5, &|s| {
                let (m, y) = (s.m, s.y);
                let edge = s.edge();
                if edge < 1 || y < 2 { return blue.lit(0.6) }
                match s.side {
                    0 => {
                        // a cream plate, let in and screwed down: what has gone through her, whom to, and how one pays
                        let pl = (-9, 4, 19, 35);
                        if within(m, y, pl) {
                            let d = line(m, y, pl);
                            if matches!((m, y), (-8, 5) | (8, 5) | (-8, 37) | (8, 37)) { return black }
                            if within(m, y, (-8, 7, 17, 7)) {
                                let n = format!("{:04}", q.seed % 10000);
                                return if within(m, y, (4, 7, 5, 7)) { if shell::written(&n[3..], m - 5, y - 8) { white } else { Ink::new(Rgb::hex(0xB02A24), Stuff::Enamel) } } else if shell::written(&n[..3], m + 7, y - 8) { white } else { black };
                            }
                            if within(m, y, (-7, 17, 8, 8)) {
                                // hold it here
                                let r = ((m as f32 + 7.0).powi(2) + (y as f32 - 24.5).powi(2)).sqrt();
                                return if (r - 1.0).abs() < 0.7 || (r - 3.6).abs() < 0.6 || (r - 6.2).abs() < 0.6 { black } else { cream };
                            }
                            if within(m, y, (-7, 28, 9, 2)) { return if m == -7 || m == 1 { cream.lit(-2.0) } else { black } }
                            if within(m, y, (-7, 32, 8, 5)) { return if shell::written("KW", m + 7, y - 32) { Ink::new(t.shell, Stuff::Enamel) } else { cream } }
                            return cream.seam(d + 0.1);
                        }
                        // and what everybody knows who has ever touched one
                        let (dx, dy) = (m - 5, y - 40);
                        if (0..7).contains(&dy) && dx.abs() <= dy / 2 + 1 { return if dx.abs() == dy / 2 + 1 || dy == 6 { black } else if (dy == 2 || dy == 3) && dx == 0 || dy == 4 && dx == -1 { black } else { sun } }
                        blue
                    }
                    2 => {
                        if within(m, y, (-6, 14, 12, 8)) && y % 2 == 0 { return black }
                        for (i, w) in ["MIND", "THE", "CABLE"].into_iter().enumerate() {
                            if shell::written(w, m + shell::long(w) / 2, y - 26 - i as i32 * 6) { return white }
                        }
                        blue.seam(line(m, y, (-10, 4, 20, 41)) + 0.1)
                    }
                    _ => {
                        if within(m, y, (-5, 24, 10, 14)) && y % 3 != 0 { return if y % 3 == 1 { black } else { blue.lit(1.0) } }
                        if m == 0 && y < 20 && y > 12 { blue.seam(0.3) } else { blue }
                    }
                }
            });
            round(c, q, SKIRT, 6, 0.8, &|s| {
                // yellow and black round the hem of it, for whoever is not looking
                if s.y >= 7 { return if (s.m + s.y + 60).rem_euclid(8) < 4 { sun } else { black } }
                if s.y == 6 { return blue.seam(0.2) }
                blue
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            swatches(c, q, seat, 1, &[(0xC8281E, Stuff::Plastic)]);
        }
        Seat::ArmL | Seat::ArmR => {
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            // it is braided: orange, with a black thread in it
            let (x, y) = bank(seat);
            field(c, q, (x + 40, y, 8, 8), 0.4, true, &|x, y| { let i = Ink::new(t.trim, Stuff::Cloth); if (x + y) % 5 == 0 && (x - y).rem_euclid(5) == 0 || (x + y) % 8 == 0 { i.lit(-2.0) } else if (x - y).rem_euclid(4) == 0 { i.lit(-0.6) } else { i.lit(0.3) } });
        }
        _ => {}
    }
    tones(c, q, seat, 0, 0xC89848);
}

/// Two holes and an earth. There are shutters behind the holes, as the law requires, and a screw over each to keep the plate
/// on; it takes very little of any of them to make a face, and people have always seen one there.
fn plug_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::new(FACE, FACE);
    let cream = m.tints().second;
    visage::ground(&mut c, m, cream.scale(if m.on { 1.0 } else { 0.86 }), 0.016);
    let glow = bright(m, st);
    let how = feel(st);
    let (lid, slant, g) = visage::mien(st);
    let (dark, light) = (cream.scale(0.60), cream.mix(Rgb::WHITE, 0.6));
    // the edge of the moulding
    for i in 2..50 {
        for (x, y, up) in [(i, 2, true), (2, i, true), (i, 49, false), (49, i, false)] {
            c.over(x, y, if up { light } else { dark }, 0.55);
        }
    }
    // what a bad connection does
    let burnt = (0.22 * (m.age() - 1.0)).clamp(0.0, 0.8).max(if how == Feel::Hurt { 0.65 } else if how == Feel::Angry { 0.35 } else { 0.0 });
    let holes = [(15.5f32, 22.5f32), (36.5, 22.5)];
    for (cx, cy) in holes {
        disc(&mut c, (cx, cy + 1.0), (11.5, 11.0), &mut |c, x, y, d| if m.h(x as i64 / 2, y as i64 / 2) > d - 0.25 { c.over(x, y, Rgb::hex(0x2A1C14), burnt * (1.0 - d) * 1.1) });
        if st.blush > 0.1 {
            disc(&mut c, (cx, cy + 13.0), (5.0, 3.0), &mut |c, x, y, d| c.over(x, y, Rgb::hex(0xE0604A), 0.6 * st.blush * (1.0 - 0.5 * d)));
        }
    }
    for (i, (cx, cy)) in holes.into_iter().enumerate() {
        let side = i as f32 * 2.0 - 1.0;
        let gone = st.ruined[i] > 0.35;
        let lid = if gone { 1.0 } else { lid * (1.0 - 0.25 * st.tired) };
        let shut = lid < 0.12;
        let top = |px: f32| -7.0 + 14.0 * (1.0 - lid.min(1.0)) - slant * side * px * 0.62 + slant.abs() * 2.2;
        let low = 7.0 - 6.4 * ((st.squint[0] + st.squint[1]) * 0.5);
        disc(&mut c, (cx, cy), (8.2, 8.2), &mut |c, x, y, d| {
            let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            if d > 0.86 { c.set(x, y, if px + py < -1.0 { dark } else { light }); return }
            let seen = !shut && py >= top(px) && py <= low;
            if !seen {
                // the shutter: grey, and a little further in than the plate
                let edge = !shut && (py - top(px)).abs() < 1.0 || shut && (py - 1.0).abs() < 0.8;
                c.set(x, y, if edge { cream.scale(0.34) } else if d > 0.74 && px + py < 0.0 { cream.scale(0.56) } else { cream.scale(0.80) });
                return;
            }
            let mut col = Rgb::hex(0x0E0C10).lerp(Rgb::hex(0x2A2226), (py + 7.0).max(0.0) / 26.0);
            // what is right at the back of it: a brass cheek on either side, and between them what she looks with
            let (qx, qy) = (px - g[0] * 2.6, py + g[1] * 2.6);
            if qx.abs() > 2.2 && qx.abs() < 3.8 && qy.abs() < 3.4 { col = m.tints().joint.scale(if qx < 0.0 { 0.80 } else { 0.52 }) }
            c.set(x, y, col);
            if gone { if m.h(x as i64, y as i64) < 0.2 { c.set(x, y, Rgb::hex(0x6A4A2A)) } } else if m.on && qx.abs() < 1.2 && qy.abs() < 1.8 { lamp(c, x, y, Rgb::hex(0x10201A).lerp(Rgb::hex(0xC8FFE0), glow)) }
        });
        // a screw over each, that turns with what she thinks
        let (sx, sy) = (cx + side * 0.6, 8.0 - 2.2 * st.brow[i]);
        disc(&mut c, (sx, sy), (3.0, 3.0), &mut |c, x, y, d| c.set(x, y, m.tints().joint.scale(if d > 0.78 { 0.52 } else if (x + y) % 5 == 0 { 1.10 } else { 0.94 })));
        let a = slant * side * -0.85 + if slant.abs() < 0.08 { side * 0.12 } else { 0.0 };
        stroke(&mut c, (sx - a.cos() * 4.4, sy - a.sin() * 4.4), (sx + a.cos() * 4.4, sy + a.sin() * 4.4), 1.8, Rgb::hex(0x2A2220));
        if m.on && st.tears > 0.05 {
            // it has got into her, as it gets into everything
            let far = (6.0 + 14.0 * st.tears) as i32;
            for j in 0..far {
                c.over((cx + side * 3.0) as i32, cy as i32 + 7 + j, Rgb::hex(0x6AAAD0), 0.72);
                c.over((cx + side * 3.0) as i32 + 1, cy as i32 + 7 + j, Rgb::hex(0xC8ECFA), 0.60);
            }
            let y = cy as i32 + 7 + (st.clock * 13.0) as i32 % far;
            lamp(&mut c, (cx + side * 3.0) as i32, y, Rgb::hex(0xE8FAFF));
        }
    }
    // the earth: round below when all is well, and round above when it is not
    let smile = if m.on { (st.smile + 0.16).min(1.0) } else { 0.1 };
    let (w, h) = (4.6 + 2.6 * st.wide + 1.4 * smile.max(0.0) - 1.6 * st.open * (1.0 - st.wide), 2.4 + 5.0 * st.open + 1.4 * smile.abs());
    let cy = 39.5;
    for y in (cy - h - 3.0) as i32..=(cy + h + 3.0) as i32 {
        for x in (26.0 - w - 2.0) as i32..=(26.0 + w + 2.0) as i32 {
            let (px, py) = ((x as f32 + 0.5 - 26.0) / w, (y as f32 + 0.5 - cy) / h);
            let flat = (1.0 - px * px).max(0.0).sqrt();
            let k = smile.clamp(-1.0, 1.0) * (1.0 - st.open);
            let (t, b) = (-flat * (1.0 - k.max(0.0) * 1.25), flat * (1.0 + k.min(0.0) * 1.25));
            let inside = px.abs() < 1.0 && py > t && py < b;
            let near = px.abs() < 1.0 + 1.2 / w && py > t - 1.3 / h && py < b + 1.3 / h;
            if inside {
                let teeth = st.teeth > 0.45 && m.on;
                c.set(x, y, if teeth && (x + if py > 0.0 { 1 } else { 0 }) % 3 == 0 { m.tints().joint } else { Rgb::hex(0x141014) });
            } else if near {
                c.set(x, y, if py < 0.0 { dark } else { light });
            }
        }
    }
    // the sign for it, and a neon that says there is something there
    for (y, w) in [(47, 4), (48, 2), (49, 1)] {
        for x in 26 - w..26 + w { c.over(x, y, dark, 0.8) }
    }
    for y in 6..10 {
        for x in 24..28 {
            if glow > 0.1 && (x > 24 && x < 27 || y > 6 && y < 9) { lamp(&mut c, x, y, Rgb::hex(0x3A1A10).lerp(Rgb::hex(0xFF8A4A), glow)) } else { c.set(x, y, Rgb::hex(0x4A2A20)) }
        }
    }
    if how == Feel::Hurt && m.on {
        // and that is what it looks like from outside
        let mut last = (22.0f32, 22.0f32);
        for i in 1..=6 {
            let to = (22.0 + 8.0 * i as f32 / 6.0, 22.0 + 7.0 * (m.h(i, (st.clock * 8.0) as i64) - 0.5));
            let n = 5;
            for j in 0..=n {
                let f = j as f32 / n as f32;
                lamp(&mut c, (last.0 + (to.0 - last.0) * f) as i32, (last.1 + (to.1 - last.1) * f) as i32, Rgb::hex(0xE8F4FF));
            }
            last = to;
        }
    }
    visage::wear(&mut c, m, st, m.age() > 1.4);
    c
}

// ------------------------------------------------------------------------------------------------ 4 bead

/// Next to nothing, as high up as somebody's face.
static FLOAT: Mould = Mould {
    torso: &[[0.0, 2.6, 2.6, 2.6], [2.0, 4.0, 4.0, 4.0], [6.0, 9.6, 9.2, 9.2], [12.0, 9.6, 9.2, 9.2], [14.0, 4.0, 4.0, 4.0], [20.0, 2.6, 2.6, 2.6]],
    leg: &[[0.0, 0.6, 0.6, 0.6, 3.4], [26.0, 0.6, 0.6, 0.6, 3.4]],
    head: [8.8, 9.2, 8.8], shoulder: 43.5, hip: 40.0, crotch: 38.6, knee: 37.6, ankle: 36.4, joint: 1.6, reach: 5.6, foot: [9.0, 2.0], neck: 1.4, ..PLAIN
};
const DUCT: [(f32, f32); 4] = [(-6.7, -6.2), (6.7, -6.2), (-6.7, 6.2), (6.7, 6.2)];
const CAN: Unwrap = Unwrap { x: 0.0, y: 0.0, front: 14.0, side: 8.0 };
const BLUR: Cut = (0, 20, 14, 14);

fn bead(k: &mut Kit) {
    match k.seat { Seat::Head => eye(k), Seat::Torso => frame(k), _ => {} }
}

fn eye(k: &mut Kit) {
    let (g, y0) = (k.hk(), k.s.chin);
    let p = |x: f32, y: f32, z: f32| v3(x * g, y0 + y * g, z * g);
    let c = p(0.0, 7.0, 0.0);
    // a ball, in the colours of nothing in particular
    let r = 6.0;
    let prof: Vec<(f32, f32)> = (0..=8).map(|i| { let a = (i as f32 / 8.0 - 0.5) * PI * 0.96; (-a.sin() * r * g, a.cos() * r * g) }).collect();
    k.turned(c, Quat::IDENTITY, &prof, 16, (0.0, 46.0), 52.0, 13.0, 1.0, HEAD);
    if shell::open(&k.l) {
        k.ball(c, Vec3::splat(4.9 * g), Dab::Black, HEAD);
        k.cog(p(0.0, 7.0, 2.6), Vec3::Z, 3.6 * g, 0.7 * g, 9, Dab::Joint, HEAD);
        k.block(p(0.0, 9.6, 1.4), Vec3::new(5.0, 2.4, 4.4) * g, Quat::IDENTITY, 0.3 * g, Dab::Bone, HEAD);
        k.cable(&[p(-3.0, 9.0, -1.0), p(-4.6, 7.4, 1.4), p(-3.0, 4.6, 2.6)], 0.4 * g, 0, &|_| HEAD);
    }
    // the barrel, and the glass: it is nearly all of it glass
    hoop(k, p(0.0, 7.0, -4.6), Vec3::NEG_Z, &[(2.3 * g, 3.9 * g), (2.2 * g, 4.5 * g), (1.0 * g, 4.7 * g), (-0.4 * g, 5.0 * g), (-0.6 * g, 3.9 * g)], 16, Dab::Black, HEAD);
    ring(k, p(0.0, 7.0, -5.0), Vec3::NEG_Z, 4.95 * g, 0.4 * g, 0.5 * g, 16, Dab::Trim, HEAD);
    for i in 0..16 {
        let a = i as f32 / 16.0 * TAU;
        k.plate(p(a.sin() * 4.72, 7.0 + a.cos() * 4.72, -6.0), Vec3::new(0.7, 0.42, 1.1) * g, Quat::from_rotation_z(-a), Dab::JointDark, HEAD);
    }
    dial(k, p(0.0, 7.0, -6.2), Vec2::splat(3.95 * g), 0.75 * g, 16);
    // a lid that does not shut, to keep the sun out of it
    for i in 0..7 {
        let t = |i: i32| (i as f32 / 7.0 - 0.5) * 2.5;
        let (a, b) = (t(i), t(i + 1));
        let m = (a + b) * 0.5;
        k.plate(p(m.sin() * 5.05, 7.0 + m.cos() * 5.05, -6.0), Vec3::new(2.05, 0.42, 3.6 - 1.4 * m * m) * g, Quat::from_rotation_z(-m) * rx(5.0), Dab::Shell, HEAD);
    }
    // what it turns in: two pins and a yoke
    for s in [1.0f32, -1.0] {
        k.hub(p(s * 6.1, 7.0, 0.4), Vec3::X, 1.7 * g, 1.0 * g, 10, Dab::JointDark, Dab::Joint, HEAD);
        let y = [p(s * 6.9, 8.0, 0.4), p(s * 6.9, 4.4, 0.4), p(s * 5.2, 1.6, 0.4), p(s * 1.8, 0.5, 0.4)];
        for v in y.windows(2) {
            strap(k, v[0], v[1], Vec3::X * s + Vec3::NEG_Y * if v[1].y < y0 + 2.0 * g { 1.4 } else { 0.0 }, 1.9 * g, 0.55 * g, Dab::Second, HEAD);
        }
        k.lamp(p(s * 7.2, 7.0, 0.4), Vec3::X * s, 0.9 * g, HEAD);
    }
    k.hub(p(0.0, 0.3, 0.4), Vec3::Y, 2.5 * g, 1.1 * g, 12, Dab::Black, Dab::Black, HEAD);
    // two short ears
    for s in [1.0f32, -1.0] {
        if !lost(k, 3 + s as i64, 2.2) {
            k.rod(p(s * 2.9, 15.6, 6.2), p(s * 1.9, 12.2, 2.0), 0.18 * g, Dab::Black, HEAD);
            k.ball(p(s * 2.9, 15.6, 6.2), Vec3::splat(0.38 * g), Dab::Trim, HEAD);
        }
    }
}

fn frame(k: &mut Kit) {
    let u = k.k;
    let p = |x: f32, y: f32, z: f32| v3(x, y, z) * u;
    let q = |y: f32, r: f32| slice(y * u, r * u, r * u, r * u, r * 0.58 * u);
    // ---- a flat can with a cell in it
    let (top, low) = (q(43.4, 2.7), q(39.6, 2.6));
    cased(k, CAN, &[(0.0, top), (2.0, q(42.7, 3.6)), (14.0, q(40.9, 3.8)), (20.0, low)], CHEST);
    k.lid_of(&top, 0.0, true, Dab::ShellLight, CHEST);
    k.lid_of(&low, 0.0, false, Dab::ShellDark, CHEST);
    k.block(p(0.0, 41.6, 4.4), Vec3::new(4.0, 2.6, 2.6) * u, Quat::IDENTITY, 0.4 * u, Dab::SecondDark, CHEST);
    for i in 0..4 {
        k.plate(p(-1.2 + 0.8 * i as f32, 42.2, 5.75), Vec3::new(0.5, 0.5, 0.1) * u, Quat::IDENTITY, if i < 3 { Dab::Glow } else { Dab::Glass }, CHEST);
    }
    // ---- four arms, and a fan in a hoop at the end of each
    for (i, (x, z)) in DUCT.into_iter().enumerate() {
        let c = p(x, 42.0, z);
        let d = v3(x, 0.0, z).normalize();
        strap(k, p(0.0, 41.9, 0.0) + d * 3.2 * u, c - d * 2.9 * u, Vec3::Y, 1.5 * u, 0.7 * u, Dab::Black, CHEST);
        let o = v3(d.z, 0.0, -d.x) * 0.45 * u + Vec3::Y * 0.45 * u;
        k.cable(&[p(0.0, 41.9, 0.0) + d * 3.4 * u + o, p(0.0, 42.1, 0.0) + d * 4.8 * u + o * 1.4, c - d * 2.9 * u + o], 0.18 * u, i % 3, &|_| CHEST);
        let from = k.b.v.len();
        // (tipped outward, all four of them: that is what keeps it upright)
        let lean = Quat::from_axis_angle(v3(z, 0.0, -x).normalize(), 0.26);
        hoop(k, c, Vec3::Y, &[(0.95 * u, 2.78 * u), (0.98 * u, 3.12 * u), (0.60 * u, 3.32 * u), (-0.75 * u, 2.98 * u), (-0.85 * u, 2.62 * u)], 14, Dab::Second, CHEST);
        ring(k, c - Vec3::Y * 0.25 * u, Vec3::Y, 3.14 * u, 0.26 * u, 0.42 * u, 14, if i < 2 { Dab::Trim } else { Dab::ShellDark }, CHEST);
        if lost(k, 10 + i as i64, 2.7) {
            // (three will do, if one does not mind going round)
            k.hub(c, Vec3::Y, 0.8 * u, 1.6 * u, 8, Dab::Rust, Dab::Rust, CHEST);
            turn(k, from, c, lean);
            continue;
        }
        // too quick to be seen: only that there is something there
        for j in 0..7 {
            let at = |j: i32, r: f32| { let a = j as f32 / 14.0 * TAU; (c + v3(a.sin() * r * u, 0.35 * u, -a.cos() * r * u), Vec2::new(BLUR.0 as f32 + 7.0 + a.sin() * r / 2.8 * 6.9, BLUR.1 as f32 + 7.0 - a.cos() * r / 2.8 * 6.9)) };
            let (a, b, e, m) = (at(j * 2, 2.75), at(j * 2 + 1, 2.75), at(j * 2 + 2, 2.75), at(0, 0.0));
            k.flat([m.0, a.0, b.0, e.0], [m.1, a.1, b.1, e.1], Vec3::Y, CHEST, WHITE);
        }
        k.cone(c + Vec3::Y * 0.7 * u, c - Vec3::Y * 0.8 * u, 0.55 * u, 0.85 * u, 8, Dab::JointDark, Dab::Joint, CHEST);
        // the guard over it, for fingers
        ring(k, c + Vec3::Y * 0.90 * u, Vec3::Y, 1.75 * u, 0.16 * u, 0.16 * u, 12, Dab::Black, CHEST);
        for j in 0..4 {
            let a = (j as f32 + 0.5) / 4.0 * PI;
            k.plate(c + Vec3::Y * 0.90 * u, Vec3::new(0.16, 0.16, 5.8) * u, Quat::from_rotation_y(a), Dab::Black, CHEST);
        }
        // port and starboard
        let s = x.signum();
        let at = c + v3(s * 3.2, 0.15, 0.0) * u;
        let n = k.b.v.len();
        k.block(at, Vec3::new(0.6, 0.6, 1.2) * u, Quat::IDENTITY, 0.2 * u, Dab::Glow, CHEST);
        recut(k, n, Dab::Glow, if s > 0.0 { 1 } else { 0 });
        turn(k, from, c, lean);
    }
    // ---- what hangs under it: something to stand on, a lamp, and a horn to tell people to stand still with
    for s in [1.0f32, -1.0] {
        rail(k, &[p(s * 2.4, 40.0, -1.8), p(s * 4.2, 36.2, -4.0), p(s * 4.2, 36.2, 4.0), p(s * 2.4, 40.0, 1.8)], 0.26 * u, Dab::JointDark, LEVEL);
        for z in [-4.0f32, 4.0] {
            k.hub(p(s * 4.2, 36.2, z), Vec3::Z, 0.44 * u, 1.3 * u, 8, Dab::Rubber, Dab::Rubber, LEVEL);
        }
    }
    let o = v3(0.0, -0.55, -0.84);
    k.cone(p(0.0, 38.6, -1.6) + o * 1.9 * u, p(0.0, 38.6, -1.6), 1.5 * u, 0.9 * u, 10, Dab::Shell, Dab::Black, LEVEL);
    let from = k.b.v.len();
    k.hub(p(0.0, 38.6, -1.6) + o * 1.95 * u, o, 1.15 * u, 0.2 * u, 10, Dab::Glow, Dab::Glow, LEVEL);
    recut(k, from, Dab::Glow, 2);
    k.cone(p(0.0, 38.6, 1.4) - o * 1.4 * u * v3(1.0, -1.0, 1.0), p(0.0, 39.2, 0.6), 1.3 * u, 0.6 * u, 8, Dab::Trim, Dab::Black, LEVEL);
    // ---- the cup the eye sits in
    let y = k.s.chin;
    if k.bare[0] {
        k.socket(p(0.0, 43.4, 0.2), Vec3::Y, 1.6 * u, CHEST);
    } else {
        k.cone(v3(0.0, y + 0.3 * u, 0.2 * u), p(0.0, 43.2, 0.2), 1.5 * u, 2.2 * u, 12, Dab::Rubber, Dab::Rubber, W::one(B::Neck));
    }
    shoulders(k, 3.7 * u, 1.0 * u, Dab::Second, CHEST);
}

fn bead_paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let (dark, white) = (Ink::new(t.shell, Stuff::Enamel), Ink::new(t.second, Stuff::Enamel));
    match seat {
        Seat::Head => {
            field(c, q, (0, 46, 52, 13), 0.2, false, &|x, y| {
                // front is at either end of the picture, and the back in the middle of it
                let mut i = if (9..=16).contains(&y) { white } else { dark };
                if y == 8 || y == 17 { i = dark.seam(0.3) }
                if y == 5 { i = Ink::new(t.trim, Stuff::Enamel) }
                if (9..=16).contains(&y) {
                    if x % 26 == 13 { i = i.seam(0.3) }
                    for (w, at) in [("FOR YOUR", 52), ("SAFETY", 52)] {
                        let row = if w == "SAFETY" { 0 } else { 100 };
                        if row == 0 && shell::written(w, x - at + shell::long(w) / 2, y - 11) { i = dark }
                    }
                }
                if y > 19 && (x / 2 + y) % 5 == 0 && !(20..84).contains(&x) { i.lit(-1.2) } else { i }
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
        }
        Seat::Torso => {
            round(c, q, CAN, 20, 0.4, &|s| {
                if s.y < 5 || s.y > 30 { return dark }
                if s.y == 5 || s.y == 30 { return dark.seam(0.4) }
                if s.side == 0 && (10..24).contains(&s.y) { let w = format!("{:02}", q.seed % 100); if shell::written(&w, (s.m + 7) / 2, (s.y - 12) / 2) { return white } }
                if s.side == 2 && s.y % 4 < 2 && s.m.abs() < 9 { return dark.lit(-2.6) }
                dark
            });
            field(c, q, BLUR, 0.0, true, &|x, y| {
                let (dx, dy) = (x as f32 - 13.5, y as f32 - 13.5);
                let (r, a) = (dx.hypot(dy), dy.atan2(dx));
                let s = (a * 3.0 + r * 0.42).sin();
                Ink::new(Rgb::hex(if r < 4.0 { 0x3A3E44 } else if s > 0.72 { 0x9AA0A6 } else if s > 0.2 { 0x5C6066 } else { 0x2A2D32 }), Stuff::Plastic).lit(if r > 12.0 { 1.0 } else { 0.0 })
            });
            q.dabs(c, seat, Stuff::Enamel, t.trim);
            swatches(c, q, seat, 0, &[(0xFF3A2E, Stuff::Lamp), (0x4AF07A, Stuff::Lamp), (0xFFF2D0, Stuff::Lamp)]);
        }
        _ => {}
    }
}

/// One eye, and nothing else to say it with: how wide the iris is, how the two shutters stand, and a ring of lamps round it
/// that go when it speaks.
fn bead_face(m: &Mask, st: &FaceState) -> Canvas {
    let mut c = Canvas::filled(FACE, FACE, Rgb::hex(0x0E0F12));
    let glow = bright(m, st);
    let how = feel(st);
    let (lid, slant, g) = visage::mien(st);
    let hue = match how { Feel::Angry | Feel::Hurt => Rgb::hex(0xFF2A1E), Feel::Afraid | Feel::Startled => Rgb::hex(0xFFD8A0), Feel::Sad | Feel::Weeping => Rgb::hex(0x8AA8FF), Feel::Glad | Feel::Fond => Rgb::hex(0xFFB04A), _ => m.tints().glow };
    let (cx, cy) = (26.0 + g[0] * 3.4, 26.0 - g[1] * 3.4);
    // the hole: small when it is frightened, whatever the light, and wide when there is something it would like to see
    let wide = match how { Feel::Afraid | Feel::Startled => 4.2 + 1.0 * (st.clock * 13.0).sin(), Feel::Glad | Feel::Fond => 10.4, Feel::Hurt => 3.4, Feel::Angry => 6.0, _ => 5.6 + 4.6 * st.pupil[0].clamp(0.0, 1.0) };
    let wide = if m.on { wide } else { 0.0 };
    let gone = st.ruined[0].max(st.ruined[1]) > 0.35;
    disc(&mut c, (26.0, 26.0), (26.0, 26.0), &mut |c, x, y, _| {
        let (px, py) = (x as f32 + 0.5 - 26.0, y as f32 + 0.5 - 26.0);
        let r = px.hypot(py);
        if r > 21.0 {
            // black, and how far it is to whatever it is looking at, engraved round it
            let a = py.atan2(px);
            let tick = (a / TAU * 48.0).rem_euclid(1.0) < 0.36 && r > 23.0;
            c.set(x, y, if r > 25.0 { Rgb::hex(0x2A2C32) } else if tick { Rgb::hex(0xB8BCC2) } else { Rgb::hex(0x15161A) });
            return;
        }
        // glass, with what it is coated with showing on it like petrol on water
        let q = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
        let mut col = Rgb::hex(0x10131C).lerp(Rgb::hex(0x2C3350), (1.0 - r / 21.0).powi(2));
        if r > 17.4 { col = col.lerp(Rgb::hex(0x5A3A86), 0.55) } else if r > 15.6 { col = col.lerp(Rgb::hex(0x1E6A62), 0.50) }
        // seven blades
        let a = (y as f32 + 0.5 - cy).atan2(x as f32 + 0.5 - cx) + 0.4 + wide * 0.05;
        let seg = TAU / 7.0;
        let f = (a.rem_euclid(seg) - seg * 0.5).cos();
        let hole = wide * (seg * 0.5).cos() / f;
        if q < 14.6 {
            if q < hole {
                let k = (1.0 - q / hole.max(0.1)).clamp(0.0, 1.0);
                col = Rgb::hex(0x12060A).lerp(hue, (0.25 + 0.75 * k) * glow);
                if glow > 0.05 && !gone { lamp(c, x, y, col); return }
                col = Rgb::hex(0x08080A);
            } else {
                let lead = ((a + q * 0.055).rem_euclid(seg) / seg - 0.5).abs() > 0.43;
                col = Rgb::hex(0x4A4E58).scale(if lead { 0.45 } else { 0.72 + 0.30 * ((a * 2.0).sin() * 0.5 + 0.5) });
            }
        }
        c.set(x, y, col);
    });
    // light on it, from a window that is not there
    if !gone {
        for (x, y, k) in [(17, 14, 0.9f32), (18, 14, 0.9), (16, 15, 0.9), (17, 15, 1.0), (18, 15, 0.8), (15, 16, 0.7), (16, 16, 0.9), (17, 16, 0.6), (35, 36, 0.5), (36, 36, 0.5), (35, 37, 0.4)] {
            c.over(x, y, Rgb::hex(0xF4F8FF), k * if m.on { 1.0 } else { 0.4 });
        }
    } else {
        visage::within(&mut c, m, &|x, y| 13.0 - (x - 26.0).hypot(y - 26.0));
    }
    // two shutters. One cannot frown with one eye; but they can be let down crooked
    let shell = m.tints().second;
    let lid = lid * (1.0 - 0.3 * st.tired);
    let squint = (st.squint[0] + st.squint[1]) * 0.5;
    let shut = lid < 0.12;
    for y in 3..49 {
        for x in 3..49 {
            let (px, py) = (x as f32 + 0.5 - 26.0, y as f32 + 0.5 - 26.0);
            if px.hypot(py) > 21.2 { continue }
            let bow = 1.0 - (px / 21.0).powi(2);
            // down in the middle when it is angry, down at the ends when it is sad
            let top = -21.5 + 24.0 * (1.0 - lid.min(1.0)) + if slant > 0.0 { slant * (9.0 * (1.0 - (px.abs() / 21.0)) + 3.0) } else { -slant * (11.0 * (px.abs() / 21.0).powi(2) + 1.0) };
            let low = 21.5 - squint * (12.0 + 5.0 * bow * st.smile.max(0.0)) - if st.smile > 0.4 { 5.0 * bow } else { 0.0 } - (-st.smile).max(0.0) * 3.0;
            let (top, low) = if shut { (2.5 + if st.smile > 0.4 { -6.0 * bow } else { 1.6 * bow }, -30.0) } else { (top, low) };
            let (over, under) = (py < top, py > low || shut && py >= top);
            if over || under {
                let e = if over { top - py } else if shut { py - top } else { py - low };
                let mut col = shell.scale(if over { 0.92 } else { 0.76 });
                if e < 1.0 { col = Rgb::hex(0x16161A) } else if e < 2.0 { col = col.scale(1.08) } else if (e as i32) % 6 == 5 { col = col.scale(0.80) }
                if px.hypot(py) > 19.8 { col = col.scale(0.60) }
                c.set(x, y, col);
            }
        }
    }
    // the ring of lamps: so many of them are lit as there is left in the cell, and all of them run when it talks
    if m.on {
        let n = 24;
        for i in 0..n {
            let a = (i as f32 + 0.5) / n as f32 * TAU;
            let (x, y) = ((26.0 + a.sin() * 22.0) as i32, (26.0 - a.cos() * 22.0) as i32);
            let full = i as f32 / (n as f32) < m.charge.max(0.05);
            let loud = st.open * (0.5 + 0.5 * (i as f32 * 1.7 + st.clock * 23.0).sin());
            let v = if st.open > 0.06 { loud } else if full { 0.34 } else { 0.0 };
            if v > 0.05 { lamp(&mut c, x, y, Rgb::hex(0x201418).lerp(hue, v.min(1.0) * glow)); if v > 0.4 { lamp(&mut c, x + 1, y, Rgb::hex(0x201418).lerp(hue, v * 0.8 * glow)) } }
        }
        if st.tears > 0.05 {
            for j in 0..(8.0 + 12.0 * st.tears) as i32 {
                let y = 34 + j;
                c.over(26, y, Rgb::hex(0x8AC8F0), 0.8);
                if j == (st.clock * 14.0) as i32 % 16 { for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { c.set(26 + dx, y + dy, Rgb::hex(0xE4F8FF)) } }
            }
        }
    }
    if m.age() > 1.9 {
        for i in 0..(m.age() * 1.6) as i64 {
            let a = m.h(i, 5) * TAU;
            visage::crack(&mut c, m, (31.0, 20.0), (31.0 + a.cos() * 22.0, 20.0 + a.sin() * 22.0), 40 + i * 17, 0.9);
        }
    }
    visage::wear(&mut c, m, st, false);
    c
}
