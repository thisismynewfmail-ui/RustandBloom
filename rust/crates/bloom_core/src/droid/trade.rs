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
            k.cone(c + x * h * 0.8, c - x * h * 0.8, r * 0.46, r * 0.62, 10, rim, rim, w);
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

pub const SECOND: [Model; 1] = [
    trade!("samovar" "Samovar" "Vesna Brass" 740.0 5.0 Wheels false She "Comes round at eleven and at four and cannot be stopped. More has been confessed beside a Samovar than in any church, and she has heard all of it twice."
        ["warm" "nosy" "talkative" "loyal"] [Waiter Barista Servant] [METRO YUKI DEEP]
        Build { tall: 118.0, mould: Some(&TEA), kilos: 46.0, } Paint { shell: 0xC08A2E, second: 0x6A1F1E, trim: 0x2E4C9C, joint: 0xD8A23C, glow: 0xFF9A38, }
        Can { speed: 0.72, hearing: 1.5, sight: 0.8, } Mind { extra: 0.86, agree: 0.78, empathy: 0.80, bond: 0.74, neuro: 0.36, }
        samovar, samovar_paint, samovar_face),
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
