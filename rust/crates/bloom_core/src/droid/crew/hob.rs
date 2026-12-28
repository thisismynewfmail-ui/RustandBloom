//! Hob, who keeps the fire.
//!
//! It was the stove of a canteen. It has kept the rail that wet gloves were hung on, the mugs, and the plate on which something was always being
//! kept warm; and it has kept the manners. What was the door is a gate of ribs now, and it is never quite shut, because it would like them to come in
//! of themselves. The step in front of it is worn, and so are the two handles beside it.

use crate::body::face::{FaceState, FACE};
use crate::body::mesh::{V, W, WHITE};
use crate::body::paint::{unwrap, Layer, Part};
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::droid::book::Mould;
use crate::droid::kit::*;
use crate::droid::shell::{self, written, Coat, Ink, Stuff};
use crate::droid::visage::{self, Mask};
use crate::droid::yard::*;
use crate::droid::Seat;
use crate::noise::tile_value;
use crate::rng::hash01;
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

/// A pot with a belly, on short bowed legs, and arms that reach the floor of it.
pub static MOULD: Mould = Mould {
    torso: &[
        [0.0, 5.40, 4.20, 5.00], [1.5, 7.60, 5.20, 6.20], [4.0, 8.40, 5.90, 6.60], [6.5, 8.70, 6.90, 6.40], [9.0, 9.50, 8.40, 6.30], [12.0, 10.00, 9.20, 6.20], [14.5, 9.40, 8.70, 5.80], [16.5, 7.90, 6.80, 5.20], [18.0, 6.20, 4.70, 4.40], [20.0, 4.60, 3.50, 3.60],
    ],
    arm: &[[0.0, 2.00, 2.20], [3.0, 2.10, 2.30], [8.2, 1.95, 2.10], [9.5, 1.70, 1.80], [11.2, 2.10, 2.25], [14.0, 2.05, 2.20], [18.9, 1.55, 1.65], [20.0, 1.30, 1.40]],
    leg: &[
        [0.0, 2.70, 2.90, 2.90, 4.30], [2.4, 3.00, 3.30, 3.10, 4.40], [6.0, 3.10, 3.50, 3.00, 4.60], [10.8, 2.60, 3.00, 2.50, 4.80], [12.5, 2.20, 2.40, 2.20, 4.80],
        [15.0, 2.30, 2.40, 2.40, 4.80], [19.0, 1.80, 1.80, 2.00, 4.80], [23.2, 1.50, 1.50, 1.60, 4.80], [24.5, 1.40, 1.40, 1.40, 4.80], [26.0, 1.40, 1.40, 1.40, 4.80],
    ],
    head: [8.6, 9.6, 9.0], shoulder: 42.0, hip: 17.4, crotch: 15.6, knee: 9.8, ankle: 2.9, joint: 3.00, elbow: 14.4, wrist: 24.6, hand: 6.6, reach: 11.70, foot: [8.0, 6.0], neck: 2.40,
};

// ================================================================ what the three who work by the fire are bent out of

/// Through some places as wire goes: 0 at the first of them, 1 at the last.
pub fn bent(p: &[Vec3], t: f32) -> Vec3 {
    let x = t.clamp(0.0, 1.0) * (p.len() - 1) as f32;
    let i = (x as usize).min(p.len() - 2);
    let g = |j: usize| p[j.min(p.len() - 1)];
    let (a, b, c, e, f) = (g(i.saturating_sub(1)), g(i), g(i + 1), g(i + 2), x - i as f32);
    ((b * 2.0) + (c - a) * f + (a * 2.0 - b * 5.0 + c * 4.0 - e) * f * f + (b * 3.0 - a - c * 3.0 + e) * f * f * f) * 0.5
}
/// Four corners in turn, each with a carrier of its own, looking along `out` whichever way round they were said.
pub fn side(k: &mut Kit, v: [V; 4], out: Vec3) {
    if (v[2].p - v[0].p).cross(v[3].p - v[1].p).dot(out) >= 0.0 { k.b.quad(v[0], v[1], v[2], v[3]) } else { k.b.quad(v[3], v[2], v[1], v[0]) }
}
/// Down a dab and up again, so that nothing long has a seam in it.
pub fn fold(v: f32) -> f32 {
    let t = v.rem_euclid(13.2);
    if t > 6.6 { 13.2 - t } else { t }
}
/// Something that has grown and was not cut: a rib, a claw, a sinew, a drip. Through some places, and at each of them half so broad and half so thick; the
/// flat of it looks away from `about`. What looks out has one edge of the dab on it and what looks in the other: so it can be black outside and red
/// where the fire is. `n` sides, `per` pieces between two places, `far` what carries the other end of it.
#[allow(clippy::too_many_arguments)]
pub fn grow(k: &mut Kit, at: &At, p: &[[f32; 5]], about: P, n: usize, per: usize, d: Dab, far: W) {
    let v: Vec<Vec3> = p.iter().map(|q| at.p([q[0], q[1], q[2]])).collect();
    let (eye, uv, m) = (at.p(about), k.dab(d), (p.len() - 1) * per);
    let half = |t: f32, i: usize| { let x = t * (p.len() - 1) as f32; let j = (x as usize).min(p.len() - 2); (p[j][i] + (p[j + 1][i] - p[j][i]) * (x - j as f32)) * at.u };
    let ring = |i: usize| -> (Vec3, Vec<Vec3>) {
        let t = i as f32 / m as f32;
        let (c, dir) = (bent(&v, t), (bent(&v, t + 0.02) - bent(&v, t - 0.02)).normalize_or(Vec3::Y));
        let out = c - eye;
        let out = (out - dir * out.dot(dir)).normalize_or(dir.any_orthonormal_vector());
        let across = dir.cross(out);
        (c, (0..n).map(|j| { let a = (j as f32 + 0.5) / n as f32 * TAU; c + out * (a.cos() * half(t, 4)) + across * (a.sin() * half(t, 3)) }).collect())
    };
    let u = |j: usize| 0.2 + 6.4 * (0.5 - 0.5 * ((j as f32 + 0.5) / n as f32 * TAU).cos());
    let mut gone = 0.0;
    let mut a = ring(0);
    for i in 0..m {
        let b = ring(i + 1);
        let step = (b.0 - a.0).length();
        let (wa, wb) = (blend(at.w, far, i as f32 / m as f32), blend(at.w, far, (i + 1) as f32 / m as f32));
        for j in 0..n {
            let e = (j + 1) % n;
            let q = |p: Vec3, j: usize, v: f32, w: W| V { p, uv: uv + Vec2::new(u(j), fold(v)), w, c: WHITE };
            side(k, [q(a.1[j], j, gone, wa), q(b.1[j], j, gone + step, wb), q(b.1[e], e, gone + step, wb), q(a.1[e], e, gone, wa)], a.1[j] + a.1[e] + b.1[j] + b.1[e] - (a.0 + b.0) * 2.0);
        }
        gone += step;
        a = b;
    }
    for (i, w) in [(0, at.w), (m, far)] {
        let (c, r) = ring(i);
        if (r[0] - c).length() < 0.10 { continue }
        let out = if i == 0 { c - ring(1).0 } else { c - ring(m - 1).0 };
        for j in (0..n).step_by(2) {
            let q = |p: Vec3, x: f32| V { p, uv: uv + Vec2::new(x, 2.0), w, c: WHITE };
            side(k, [q(c, 3.0), q(r[j], 1.0), q(r[(j + 1) % n], 2.0), q(r[(j + 2).min(n) % n], 1.0)], out);
        }
    }
}
/// Something round and flat that is only looked at from one side: the top of what is in a cup.
#[allow(clippy::too_many_arguments)]
pub fn disc(k: &mut Kit, at: &At, c: P, axis: P, r: f32, n: usize, d: Dab) {
    let (o, out, uv) = (at.p(c), at.d(axis).normalize_or(Vec3::Y), k.dab(d));
    let q = along(out);
    let v = |i: usize| { let a = i as f32 / n as f32 * TAU; V { p: o + q * Vec3::new(a.sin(), 0.0, a.cos()) * r * at.u, uv: uv + Vec2::new(3.2 + 2.8 * a.sin(), 3.2 + 2.8 * a.cos()), w: at.w, c: WHITE } };
    let mid = V { p: o, uv: uv + Vec2::splat(3.2), w: at.w, c: WHITE };
    for i in (0..n).step_by(2) { side(k, [mid, v(i), v(i + 1), v(i + 2)], out) }
}
/// A piece of the part's own sheet over something that is not flat: `f` says where each point of the picture lies, 0..1 to the right and 0..1 down as one looks at
/// it. `from` is the corner of it on the sheet and its size, in half texels; `n` so many pieces each way.
pub fn spread(k: &mut Kit, n: [usize; 2], from: [i32; 4], w: W, out: Vec3, f: &dyn Fn(f32, f32) -> Vec3) {
    let (x0, y0, ..) = sheet(k.seat);
    let q = |i: usize, j: usize| {
        let (a, b) = (i as f32 / n[0] as f32, j as f32 / n[1] as f32);
        V { p: f(a, b), uv: Vec2::new(x0 as f32 + (from[0] as f32 + 0.05 + a * (from[2] as f32 - 0.1)) * 0.5, y0 as f32 + (from[1] as f32 + 0.05 + b * (from[3] as f32 - 0.1)) * 0.5), w, c: WHITE }
    };
    for i in 0..n[0] {
        for j in 0..n[1] {
            side(k, [q(i, j), q(i, j + 1), q(i + 1, j + 1), q(i + 1, j)], out);
        }
    }
}
/// The living face over something that has a brow, a nose and cheeks: `f` says where each point of the picture lies, 0..1 to the right and down as one looks
/// at it, and `from` how much of the picture is on it, in points.
pub fn mien(k: &mut Kit, n: [usize; 2], from: [f32; 4], f: &dyn Fn(f32, f32) -> Vec3) {
    let line = |a: usize| -> Vec<f32> { (0..=n[a]).map(|i| from[a] + from[a + 2] * i as f32 / n[a] as f32).collect() };
    mien_at(k, &line(0), &line(1), &|x, y| f((x - from[0]) / from[2], (y - from[1]) / from[3]));
}
/// The same, bent along lines that are given, in points of the picture, and `f` is told those: where there is an edge there has to be one.
pub fn mien_at(k: &mut Kit, xs: &[f32], ys: &[f32], f: &dyn Fn(f32, f32) -> Vec3) {
    let on = |v: f32| (v / FACE as f32).clamp(0.0005, 0.9995);
    for x in xs.windows(2) {
        for y in ys.windows(2) {
            k.screen([f(x[0], y[0]), f(x[1], y[0]), f(x[1], y[1]), f(x[0], y[1])], [on(x[0]), on(x[1])], [on(y[0]), on(y[1])]);
        }
    }
}
/// Darker or redder, by where it is: for everything added since `from`. (Nothing can be made lighter so.)
pub fn shade(k: &mut Kit, from: usize, f: &dyn Fn(Vec3) -> [f32; 3]) {
    for v in &mut k.b.v[from..] {
        let q = f(v.p);
        for i in 0..3 { v.c[i] = (v.c[i] as f32 * q[i].clamp(0.0, 1.0)) as u8 }
    }
}
/// A hill of a height one, `wide` across at half of it.
pub fn hill(x: f32, wide: f32) -> f32 {
    (-(x / wide) * (x / wide) * 0.693).exp()
}
/// By its colour one tells how hot it is: 0 a red one can only see in the dark .. 1 white.
pub fn heat(k: f32) -> Rgb {
    let v = [0x2A0E0Cu32, 0x7A1C0C, 0xCC4212, 0xFF8420, 0xFFC04C, 0xFFF0C0].map(Rgb::hex);
    let q = k.clamp(0.0, 1.0) * 4.99;
    v[q as usize].lerp(v[(q as usize + 1).min(5)], q.fract())
}

// ================================================================ hob

/// From where to where it is open before the belly, in rows of the trunk.
const DOOR: [f32; 2] = [8.0, 15.4];
/// What is on the sheet of the trunk, in half texels: the fire, the apron, a face, a glove.
const FIRE: [i32; 4] = [0, 0, 44, 32];
const APRON: [i32; 4] = [44, 0, 24, 32];
const DEAR: [i32; 4] = [68, 0, 18, 20];
const GLOVE: [i32; 4] = [68, 20, 14, 20];

pub fn part(k: &mut Kit) {
    match k.seat {
        Seat::Head => skull(k),
        Seat::Torso => pot(k),
        Seat::ArmL | Seat::ArmR => arm_of(k),
        Seat::LegL | Seat::LegR => stand(k),
    }
}

/// How far a point is out from the middle of one of his windows, that are round above and straight below: 1 at the edge.
fn window(x: f32, y: f32) -> f32 {
    if y < 0.0 { visage::oval(x, y, 6.4, 8.2, 2.3) } else { visage::oval(x, y, 6.4, 6.8, 7.0) }
}
/// Where a point of the picture lies on him. It is the front of a stove: flat, and goes round a corner at either side. What stands out of it are the frames of the windows
/// and the grate, the awnings over them, a hinge, and the knob one opened it by.
fn cast_iron(px: f32, py: f32) -> P {
    const FLAT: f32 = 4.9;
    const ROUND: f32 = 1.5;
    // (so far along it from the middle, and from there so far round the corner)
    let along = (26.0 - px) * 0.30;
    let g = ((along.abs() - FLAT) / ROUND).clamp(0.0, FRAC_PI_2);
    let back = (along.abs() - FLAT - ROUND * FRAC_PI_2).max(0.0);
    let (dx, dy) = (px - if px < 26.0 { 15.0 } else { 37.0 }, py - 19.5);
    let (w, q) = (window(dx, dy), visage::oval(px - 26.0, py - 40.6, 18.4, 5.4, 3.2));
    let rim = |d: f32, wide: f32| 0.62 * hill(d - 1.0 - wide, wide) - 0.50 * ((1.0 - d) / 0.2).clamp(0.0, 1.0);
    let awning = 1.10 * hill(py - 10.4, 1.4) * hill(dx, 6.5);
    let hinge = 0.60 * hill(px - 26.0, 1.6) * ((py - 8.0) / 3.0).clamp(0.0, 1.0) * ((32.0 - py) / 2.0).clamp(0.0, 1.0) + 1.0 * hill((px - 26.0).hypot(py - 31.0), 1.9);
    let r = rim(w, 0.15) + rim(q, 0.13) + awning + hinge + 0.40 * (py - 31.0).clamp(0.0, 1.0) - 0.9 * ((py - 48.0) / 4.0).max(0.0).powi(2) - 0.5 * ((4.0 - py) / 4.0).max(0.0).powi(2);
    [along.signum() * (along.abs().min(FLAT) + (ROUND + r) * g.sin()), 12.5 - 12.0 * py / 52.0, -(6.5 - ROUND) - (ROUND + r) * g.cos() + back]
}
fn skull(k: &mut Kit) {
    let n = head_at(k);
    neck_end(k, 3.0);
    // it is let down before him on a duct, as a kettle is on its hook
    let from = k.b.v.len();
    grow(k, &n, &[[0.0, -0.3, 0.6, 3.1, 2.9], [0.0, 1.8, 0.4, 2.9, 2.7], [0.0, 4.4, -1.6, 2.9, 2.8]], [0.0, 2.0, -8.0], 8, 1, Dab::Rubber, n.w);
    for (y, z, a) in [(0.4f32, 0.6f32, 4.0f32), (1.5, 0.5, 14.0), (2.6, 0.1, 26.0)] { n.to([0.0, y, z]).turn(a, 0.0, 0.0).hub(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 3.35, 0.45, 8, Dab::JointDark, Dab::JointDark) }
    shade(k, from, &|_| [0.8; 3]);
    let h = n.to([0.0, -1.7, -4.4]).turn(-5.0, 0.0, 0.0);
    // the head of a stove: a plate on top to stand a kettle on, in rings, and it is lit under them
    h.hull(k, [0.0, 0.0, 0.0], &[[12.7, 5.3, 4.2, 0.0, 1.8], [11.9, 5.7, 4.4, 0.0, 1.9], [7.4, 5.8, 4.0, 0.0, 2.4], [2.4, 5.8, 3.9, 0.0, 2.5], [1.0, 5.3, 3.5, 0.0, 2.2], [0.3, 4.0, 2.8, 0.0, 1.8]], 0.42, Dab::Shell);
    h.hull(k, [0.0, 0.0, -2.8], &[[12.2, 5.5, 2.2, 0.0, 0.0], [11.7, 6.05, 2.4, 0.0, 0.0], [1.3, 6.05, 2.4, 0.0, 0.0], [0.5, 5.4, 2.2, 0.0, 0.0]], 0.14, Dab::Shell);
    h.hull(k, [0.0, 0.0, -1.3], &[[11.9, 6.25, 0.5, 0.0, 0.0], [1.1, 6.25, 0.5, 0.0, 0.0]], 0.10, Dab::Rust);
    h.hub(k, [0.0, 12.9, 0.4], [0.0, 1.0, 0.0], 6.1, 0.7, 12, Dab::JointDark, Dab::JointDark);
    disc(k, &h, [0.0, 13.30, 0.4], [0.0, 1.0, 0.0], 4.5, 12, Dab::Glow);
    h.hub(k, [0.0, 13.35, 0.4], [0.0, 1.0, 0.0], 3.9, 0.24, 12, Dab::JointDark, Dab::JointDark);
    disc(k, &h, [0.0, 13.51, 0.4], [0.0, 1.0, 0.0], 2.3, 10, Dab::Glow);
    disc(k, &h, [0.0, 13.56, 0.4], [0.0, 1.0, 0.0], 1.8, 10, Dab::Black);
    // two windows and a grate, that somebody took trouble over when it was only the front of something
    mien_at(k, &[0.0, 3.6, 6.2, 7.7, 9.0, 15.0, 21.0, 22.3, 26.0, 29.7, 31.0, 37.0, 43.0, 44.3, 45.8, 48.4, 52.0], &[0.0, 3.5, 8.6, 10.4, 12.2, 20.0, 26.0, 27.3, 28.8, 31.0, 33.4, 34.6, 36.0, 40.6, 45.2, 46.6, 48.4, 52.0], &|x, y| h.p(cast_iron(x, y)));
    // the slides that let the air in, one on either side. He hears by them
    for m in [-1.0f32, 1.0] {
        let e = h.flip(m).to([5.9, 6.9, 1.6]).turn(0.0, 0.0, 4.0);
        e.hub(k, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 2.1, 0.9, 10, Dab::JointDark, Dab::JointDark);
        for a in [0.0f32, 60.0, 120.0] { e.turn(a, 0.0, 0.0).slab(k, [0.46, 0.0, 0.0], [0.08, 3.0, 0.50], Dab::Glow) }
        e.hub(k, [0.5, 0.0, 0.0], [1.0, 0.0, 0.0], 0.6, 0.5, 6, Dab::Trim, Dab::Trim);
    }
}

fn pot(k: &mut Kit) {
    let u = k.k;
    let [c, p] = trunk_at(k, 16.4);
    let b = c.on(B::Spine);
    let s = k.s;
    let part = Part::Torso;
    let sec = |r: f32| Kit::cast(s.torso(r), 0.40, 0.0);
    // (a row of the trunk: how high it is, half as wide, how far to the front of it and to the back)
    let at = |r: f32| { let q = s.torso(r); [(q.y - s.torso(0.0).y) / u, q.hw / u, q.hf / u, q.hb / u] };
    sockets(k, 2.2, 3.1);

    // ---- the pot: before the belly there is no wall, and behind that a hollow with the fire in it
    let uv = Layer::Skin.uv(unwrap(part));
    let rows = [6.2f32, 7.0, DOOR[0], 9.8, 11.7, 13.6, DOOR[1], 16.4, 17.0];
    let t = |r: f32| if r < 6.3 { -0.9 * u } else if r > 16.9 { -1.2 * u } else { 0.0 };
    k.b.loft(&rows, &sec, &t, &|_, _| b.w, uv, Some(&|i, r| !(i < 2 && r > DOOR[0] && r < DOOR[1])));
    k.lid_of(&sec(17.0), t(17.0), false, Dab::ShellDark, b.w);
    spread(k, [8, 6], FIRE, b.w, Vec3::NEG_Z, &|a, v| {
        let q = sec(DOOR[0] + (DOOR[1] - DOOR[0]) * v);
        let d = (1.0 - (a * 2.0 - 1.0).abs().powf(3.4)) * (1.0 - (v * 2.0 - 1.0).abs().powf(3.0));
        Vec3::new((1.0 - a * 2.0) * (q.hw - q.ch), q.y, -q.hf + 8.6 * u * d)
    });

    // ---- ribs, from the spine round to the front, where they are a gate; and the left leaf of it stands open
    for m in [-1.0f32, 1.0] {
        let f = b.flip(m);
        let a: f32 = if m < 0.0 { 0.34 } else { 0.02 };
        let mut tips = vec![];
        for i in 0..6 {
            let [y, hw, hf, hb] = at(7.5 + 1.40 * i as f32);
            // (round from the back in eight pieces, and from the hinge on with the leaf)
            let (hx, hz) = (hw + 0.25, -hf * 0.52);
            let v: Vec<[f32; 5]> = (0..9).map(|j| {
                let t = j as f32 / 8.0;
                let g = 0.02 + t * 3.114;
                let (x, z) = ((hw + 0.60) * g.sin().abs().powf(0.44), g.cos().signum() * g.cos().abs().powf(0.46) * if g.cos() > 0.0 { hb + 1.1 } else { hf + 1.0 });
                let (dx, dz) = (x - hx, z - hz);
                let [x, z] = if z < hz { [hx + dx * a.cos() + dz * a.sin(), hz + dz * a.cos() + dx * a.sin()] } else { [x, z] };
                [x, y + 1.1 - 2.0 * t * t * (3.0 - 2.0 * t), z, 0.60 + 0.20 * (t * 3.1).sin() - 0.12 * t, 0.58 - 0.16 * t]
            }).collect();
            square(k, 0, |k| grow(k, &f, &v, [0.0, y, 0.0], 5, 1, Dab::Own, f.w));
            let ([ax, _, az, ..], [tx, _, tz, ..]) = (v[7], v[8]);
            tips.push([tx, y - 0.9, tz]);
            if m > 0.0 && i == 2 {
                // somebody has hold of it from inside
                let from = k.b.v.len();
                square(k, 1, |k| for j in 0..4 {
                    let x = 2.6 + 0.70 * j as f32;
                    let g = (x - tx) / (ax - tx);
                    let (yc, zc) = (y - 0.9 + 0.1 * g, tz + (az - tz) * g - 0.10);
                    let (l, s) = ([0.80f32, 1.0, 1.06, 0.66][j], [-0.34f32, -0.10, 0.10, 0.36][j]);
                    let over = [[x + 0.1, yc + 0.6, zc + 1.7, 0.22, 0.24], [x, yc + 0.72, zc + 0.1, 0.28, 0.26], [x + s * 0.4, yc + 0.22, zc - 0.66, 0.25, 0.22], [x + s, yc - 0.52 * l, zc - 0.78, 0.27, 0.23], [x + s * 1.3, yc - 1.25 * l, zc - 0.42, 0.15, 0.13]];
                    grow(k, &f, &over, [x, yc, zc], 5, 1, Dab::Own, f.w);
                });
                let low = f.p([0.0, y - 2.1, 0.0]).y;
                shade(k, from, &|p| { let t = ((p.y - low) / (1.5 * u)).clamp(0.0, 1.0); [0.30 + 0.56 * t, 0.22 + 0.58 * t, 0.18 + 0.60 * t] });
            }
        }
        // what holds the ends of them together, and what they turn on
        let (hi, lo) = (tips[0], tips[5]);
        let mut p: Vec<[f32; 5]> = vec![[hi[0], hi[1] + 1.2, hi[2] + 0.5, 0.20, 0.20]];
        p.extend(tips.iter().step_by(2).map(|q| [q[0], q[1], q[2] - 0.15, 0.44, 0.44]));
        p.extend([[lo[0], lo[1], lo[2] - 0.1, 0.44, 0.44], [lo[0], lo[1] - 1.0, lo[2] + 0.4, 0.20, 0.20]]);
        grow(k, &f, &p, [0.0, -15.0, 0.0], 6, 1, Dab::JointDark, f.w);
        let [y0, w0, f0, _] = at(7.4);
        let [y1, w1, f1, _] = at(15.2);
        f.rod(k, [w0 * 0.97 + 0.3, y0 + 0.9, -f0 * 0.55 - 0.3], [w1 * 0.97 + 0.5, y1 - 0.8, -f1 * 0.55 - 0.3], 0.42, Dab::Rust);
    }

    // ---- the step before it, worn in the middle, and two handles, worn as well
    let [y, _, hf, _] = at(15.9);
    b.block(k, [0.0, y - 0.3, -hf - 1.7], [10.2, 0.9, 4.0], 0.26, Dab::ShellDark);
    let from = k.b.v.len();
    b.hull(k, [0.0, y + 0.16, -hf - 2.3], &[[0.08, 2.4, 1.1, 0.0, 0.0], [0.0, 3.3, 1.5, 0.0, 0.0]], 0.60, Dab::Joint);
    shade(k, from, &|_| [0.62, 0.56, 0.50]);
    for m in [-1.0f32, 1.0] {
        let f = b.flip(m);
        grow(k, &f, &[[4.4, y - 0.6, -hf - 3.0, 0.4, 0.4], [4.8, y - 1.9, -hf - 1.6, 0.5, 0.5], [4.4, y - 2.9, -hf + 1.6, 0.6, 0.6]], [0.0, y, 0.0], 6, 2, Dab::Rust, f.w);
        let [ya, _, fa, _] = at(8.0);
        let from = k.b.v.len();
        grow(k, &f, &[[6.5, ya + 0.6, -fa - 0.2, 0.34, 0.34], [7.4, ya - 0.2, -fa - 2.2, 0.34, 0.34], [7.9, ya - 4.6, -fa - 3.2, 0.34, 0.34], [7.5, y + 1.6, -hf - 2.6, 0.34, 0.34], [6.6, y + 0.4, -hf - 0.6, 0.34, 0.34]], [0.0, -15.0, 0.0], 5, 2, Dab::Joint, f.w);
        let mid = f.p([7.8, ya - 4.8, -fa - 3.0]);
        shade(k, from, &|p| [0.92 - 0.085 * (p - mid).length() / u; 3]);
    }
    // under it a pan for what does not burn, and nobody has emptied it
    let a = b.to([0.5, y - 1.9, -hf - 2.0]).turn(3.0, 2.0, -2.0);
    a.slab(k, [0.0, -0.7, 0.0], [7.4, 0.3, 6.0], Dab::JointDark);
    for (x, z, w, d) in [(0.0f32, -3.0f32, 7.6f32, 0.4f32), (3.6, 0.0, 0.4, 6.0), (-3.6, 0.0, 0.4, 6.0)] { a.slab(k, [x, 0.0, z], [w, 1.5, d], Dab::JointDark) }
    a.handle(k, [-1.2, 0.1, -3.2], [1.2, 0.1, -3.2], [0.0, 0.0, -0.7], 0.22, Dab::Joint);
    square(k, 2, |k| a.hull(k, [0.0, 0.2, -1.2], &[[0.9, 1.0, 0.6, -0.9, 0.2], [0.5, 2.4, 1.2, -0.3, 0.0], [0.0, 3.4, 1.8, 0.0, 0.0]], 0.40, Dab::Own));
    square(k, 1, |k| {
        grow(k, &a, &[[1.6, 0.5, -2.0, 0.24, 0.24], [1.9, 1.3, -2.5, 0.27, 0.25], [2.2, 1.7, -3.1, 0.22, 0.2], [2.3, 1.6, -3.7, 0.13, 0.12]], [0.0, 0.0, -2.0], 5, 1, Dab::Own, a.w);
        grow(k, &a, &[[0.8, 0.5, -2.3, 0.22, 0.22], [0.9, 1.2, -3.0, 0.22, 0.2], [1.0, 1.0, -3.6, 0.12, 0.11]], [0.0, 0.0, -2.0], 5, 1, Dab::Own, a.w);
    });
    a.to([-1.9, 1.05, -2.0]).turn(38.0, 20.0, 12.0).slab(k, [0.0, 0.0, 0.0], [1.3, 0.9, 0.12], Dab::Trim);

    if shell::open(&k.l) {
        // the way the smoke goes
        c.hub(k, [0.0, -4.4, 0.2], [0.0, 1.0, 0.0], 2.3, 8.0, 8, Dab::Rust, Dab::Glow);
    }
    // ---- the breast of it: it says what room it was for, and there is the rail that wet gloves were hung on
    case(k, part, [0.0, 6.9], cut(0.38, [1.1, 1.7], [0.7, 0.5]), &same, c.w, LIDS);
    let [y, _, hf, _] = at(4.2);
    c.to([0.0, y, -hf - 0.1]).turn(5.0, 0.0, 0.0).block(k, [0.0, 0.0, 0.0], [10.4, 2.8, 0.7], 0.24, Dab::ShellDark);
    c.to([0.0, y, -hf - 0.1]).turn(5.0, 0.0, 0.0).say(k, "CANTEEN", [0.0, 0.0, -0.37], On::Front, 1.7, Dab::Trim);
    let [y, _, hf, _] = at(6.0);
    let r = b.to([0.0, y + 0.3, -hf - 2.7]);
    r.rod(k, [-7.0, 0.0, 0.0], [7.0, 0.0, 0.0], 0.28, Dab::Trim);
    for x in [-6.4f32, -0.3, 6.4] { r.arc(k, [x, 0.0, 1.5], [1.0, 0.0, 0.0], 1.5, 0.34, 3, 0.25, 0.52, Dab::JointDark) }
    for (x, a, h) in [(-5.5f32, 6.0f32, 6.2f32), (-1.9, -5.0, 5.7)] {
        let g = r.to([x, 0.5, 0.0]).turn(0.0, 0.0, a);
        let w = g.w;
        spread(k, [2, 4], GLOVE, w, Vec3::NEG_Z, &|a, v| { let (x, a) = (if x < -3.0 { a } else { 1.0 - a }, a - 0.5); g.p([(0.5 - x) * h * 0.60, -v * h, -0.34 - 0.22 * (v * 4.0).sin() + 0.5 * a * a]) });
        g.slab(k, [0.1, -0.5, -0.3], [0.34, 1.0, 0.5], Dab::Trim);
    }
    // and there are the mugs
    for (x, a, z) in [(1.4f32, 64.0f32, -14.0f32), (3.5, -82.0, -20.0), (5.6, 58.0, -10.0)] {
        let g = r.to([x, 0.0, 0.0]).turn(0.0, a, 0.0);
        g.arc(k, [0.0, -0.55, 0.0], [1.0, 0.0, 0.0], 0.75, 0.24, 5, 0.06, 0.94, Dab::ShellLight);
        let g = g.to([0.0, -1.1, 0.0]).turn(z, 0.0, 0.0);
        square(k, 3, |k| g.cone(k, [0.0, -1.0, 1.2], [0.0, -1.0, -1.3], 1.02, 1.16, 8, Dab::Own, Dab::Own));
        disc(k, &g, [0.0, -1.0, -1.34], [0.0, 0.0, -1.0], 0.96, 8, Dab::Black);
    }
    // ---- a hump, plate over plate, and up out of it what is left of the flue
    let z = guest(k)[1];
    let from = k.b.v.len();
    for (i, v) in [[[-1.2f32, 8.6f32, 4.9f32, 0.0f32, 0.0f32], [-7.4, 8.8, 3.6, 0.0, -0.5]], [[2.6, 7.7, 4.6, 0.2, 0.4], [-2.4, 9.2, 5.3, 0.0, 0.0]], [[5.6, 4.6, 2.6, 0.6, 1.4], [1.6, 8.6, 5.1, 0.2, 0.3]]].into_iter().enumerate() {
        c.hull(k, [0.0, 0.0, 4.0 + z], &[[v[0][0] + 0.5, v[0][1] - 1.0, v[0][2] - 0.9, v[0][3], v[0][4]], v[0], v[1], [v[1][0] - 0.3, v[1][1] - 0.4, v[1][2] - 0.4, v[1][3], v[1][4]]], 0.44, if i == 1 { Dab::Second } else { Dab::Shell });
    }
    let (y0, y1) = (c.o.y - 7.0 * u, c.o.y + 6.0 * u);
    shade(k, from, &|p| { let t = 0.60 + 0.40 * ((p.y - y0) / (y1 - y0)).clamp(0.0, 1.0); [t, t, t] });
    for (x, y, d) in [(3.6f32, 2.2f32, 9.40f32), (6.0, -1.8, 8.8)] { for m in [-1.0f32, 1.0] { c.flip(m).bolt(k, [x, y, d + z], [0.15, 0.2, 1.0], 0.42, Dab::JointDark) } }
    for (x, h, r, lean) in [(4.9f32, 12.0f32, 1.45f32, 5.0f32), (2.2, 8.4, 1.15, -3.0), (7.2, 6.4, 1.0, 14.0)] {
        let f = c.to([x, 1.5, 5.2 + z]).turn(4.0, 0.0, lean);
        f.hub(k, [0.0, h * 0.5 - 1.0, 0.0], [0.0, 1.0, 0.0], r, h + 2.0, 8, Dab::ShellDark, Dab::Black);
        for t in [0.30f32, 0.66] { f.hub(k, [0.0, h * t, 0.0], [0.0, 1.0, 0.0], r * 1.18, 0.5, 8, Dab::Rust, Dab::Rust) }
        f.hub(k, [0.0, h - 0.2, 0.0], [0.0, 1.0, 0.0], r * 1.22, 0.7, 8, Dab::JointDark, Dab::JointDark);
        disc(k, &f, [0.0, h + 0.19, 0.0], [0.0, 1.0, 0.0], r * 0.92, 8, Dab::Glow);
    }
    // ---- a spine, with a rib to either side of every joint of it, and what goes down beside it
    for i in 0..8 {
        let [y, _, _, hb] = at(if i < 2 { 1.2 + 3.0 * i as f32 } else { 7.5 + 1.40 * (i - 2) as f32 });
        let v = At { w: k.w_torso(c.p([0.0, y, 0.0])), ..c }.to([0.0, y + 0.9, hb + if i < 2 { 3.4 - 0.7 * i as f32 + z } else { 1.4 }]);
        let g = 1.10 - 0.05 * (i as f32 - 4.0).abs();
        v.hull(k, [0.0, 0.0, 0.0], &[[0.8, 1.6 * g, 0.9, 0.0, 0.0], [0.0, 2.6 * g, 1.4, 0.0, 0.0], [-0.8, 1.4 * g, 0.9, 0.0, 0.0]], 0.40, Dab::JointDark);
        grow(k, &v, &[[0.0, 0.2, 0.8, 0.56, 0.70], [0.0, -0.3, 2.1, 0.36, 0.48], [0.0, -1.6, 3.0, 0.14, 0.16]], [0.0, -4.0, 0.0], 5, 1, Dab::Bone, v.w);
    }
    for (x, r, d) in [(-2.7f32, 0.72f32, Dab::Rubber), (2.8, 0.66, Dab::Rubber), (-4.0, 0.46, Dab::Rust)] {
        let (a, e) = (at(6.0), at(15.6));
        grow(k, &At { w: c.w, ..c }, &[[x * 1.1, -1.4, a[3] + 1.6 + 0.8 * z, r * 1.5, r * 1.5], [x * 1.1, a[0] + 2.0, a[3] + 1.9, r, r], [x * 1.05, -13.0, a[3] + 1.5, r, r], [x, e[0], e[3] + 1.3, r, r], [x * 0.6, e[0] - 3.4, e[3] - 0.8, r, r]], [0.0, -12.0, 0.0], 5, 1, d, p.w);
    }
    // what one has beside a stove: a poker, and a fork for toast
    for (m, y, d) in [(1.0f32, 3.4f32, Dab::Rust), (-1.0, 2.6, Dab::JointDark)] {
        let f = c.flip(m).to([6.6, y, 9.0 + z]).turn(4.0, 0.0, if m > 0.0 { -9.0 } else { -14.0 });
        f.eye(k, [0.0, 0.9, 0.0], [0.0, 0.0, 1.0], 0.8, 0.26, 6, Dab::Trim);
        f.rod(k, [0.0, 0.2, 0.0], [0.0, -17.5, -0.6], 0.32, d);
        if m > 0.0 {
            grow(k, &f, &[[0.0, -17.0, -0.6, 0.36, 0.36], [0.2, -18.6, -0.6, 0.34, 0.34], [1.4, -19.4, -0.6, 0.26, 0.26], [2.2, -18.4, -0.6, 0.05, 0.05]], [1.0, -17.0, -0.6], 5, 1, d, f.w);
        } else {
            f.slab(k, [0.0, -17.4, -0.6], [2.2, 0.4, 0.4], d);
            for x in [-0.95f32, 0.0, 0.95] { f.cone(k, [x, -17.4, -0.6], [x, -20.2, -0.6], 0.22, 0.04, 4, d, d) }
        }
    }

    // ---- on its left shoulder the plate where something is always being kept warm. It is somebody it was fond of
    let o = c.to([-(8.4 + guest(k)[0]), 1.2, 0.4]);
    grow(k, &o, &[[2.6, -3.4, 0.6, 0.9, 0.9], [1.6, -1.6, 0.3, 0.7, 0.7], [0.2, -0.4, 0.0, 1.2, 1.2]], [0.0, 0.0, 9.0], 6, 1, Dab::Rust, o.w);
    o.hub(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 3.2, 0.7, 12, Dab::JointDark, Dab::JointDark);
    disc(k, &o, [0.0, 0.40, 0.0], [0.0, 1.0, 0.0], 2.8, 12, Dab::Glow);
    disc(k, &o, [0.0, 0.48, 0.0], [0.0, 1.0, 0.0], 2.2, 12, Dab::JointDark);
    let d = o.to([0.2, 1.3, 0.2]).turn(42.0, -20.0, -10.0);
    let w = d.w;
    spread(k, [4, 5], DEAR, w, Vec3::NEG_Z, &|a, v| { let (x, y) = (1.0 - a * 2.0, 1.0 - v * 2.0); d.p([x * 1.7, y * 1.9, 0.9 * x * x + 0.6 * y * y - 0.9 - 0.35 * hill(x, 0.16) * hill(y + 0.1, 0.22)]) });

    // ---- hips, and what hangs before them
    case(k, part, [16.6, 19.6], cut(0.40, [0.3, 0.4], [0.9, 0.9]), &same, p.w, LIDS);
    let [_, hw, hf, hb] = at(16.8);
    for m in [-1.0f32, 1.0] { p.strap(k, &[[5.0f32, -1.2f32, -5.2f32], [7.4, -1.0, -0.6], [5.4, -0.8, 4.2], [0.0, -0.7, 5.2]].map(|q| [q[0] * m * hw / 7.4, q[1], q[2] * hb / 5.0]), [0.0, 1.0, 0.0], 1.0, Dab::SecondDark) }
    for (x, y, l, a) in [(0.9f32, -0.5f32, 2.4f32, 58.0f32), (-0.9, -0.5, 2.2, -64.0), (0.4, -0.9, 4.6, 10.0), (-0.4, -0.9, 3.8, -7.0)] { p.to([x * 0.3, y, hb * 1.06]).turn(-4.0, 0.0, a).wedge(k, [0.0, -l * 0.5, 0.0], [0.7, l, 0.24], [1.5, 1.0], Dab::SecondDark) }
    let f = p.on(B::FlapF);
    let w = f.w;
    spread(k, [4, 5], APRON, w, Vec3::NEG_Z, &|a, v| { let x = 1.0 - a * 2.0; f.p([x * (4.6 + 0.9 * v), -1.4 - 10.4 * v, -hf + 0.6 - 0.8 * v + 1.3 * x * x + 0.25 * (x * 7.0).sin() * v]) });
}

/// Half a dozen strands with a skin on them, thick in the middle and thin where they are made fast.
fn sinew(k: &mut Kit, a: &At, p: &[[f32; 4]], about: P, d: Dab, far: W) {
    let v: Vec<[f32; 5]> = p.iter().map(|q| [q[0], q[1], q[2], q[3], q[3] * 0.86]).collect();
    grow(k, a, &v, about, 6, 2, d, far);
}

fn arm_of(k: &mut Kit) {
    let u = k.k;
    let [sh, el, _, ha] = arm_at(k);
    let ladle = k.made() > 0.0;
    let [.., fi, th] = k.arm().upper;
    let fore = k.side() * k.made();
    k.hub(sh.o, Vec3::X, 1.5 * u, 3.0 * u, 10, Dab::Rubber, Dab::Black, sh.w);
    // a bone, and what pulls on it
    grow(k, &sh, &[[0.0, -0.6, 0.0, 1.5, 1.5], [0.1, -4.0, 0.2, 0.9, 0.9], [0.0, -8.0, 0.1, 0.9, 0.9], [0.0, -11.2, 0.0, 1.4, 1.4]], [0.0, 0.0, -9.0], 6, 1, Dab::JointDark, sh.w);
    square(k, 0, |k| {
        sinew(k, &sh, &[[0.9, -1.0, -1.2, 0.5], [1.5, -4.4, -1.4, 1.15], [0.8, -8.2, -1.0, 0.8], [0.2, -10.8, -1.1, 0.3]], [0.0, -5.0, 0.0], Dab::Own, sh.w);
        sinew(k, &sh, &[[0.6, -1.0, 1.4, 0.5], [1.2, -5.0, 1.5, 1.05], [0.5, -9.0, 1.2, 0.7], [0.0, -11.0, 1.2, 0.3]], [0.0, -5.0, 0.0], Dab::Own, sh.w);
        sinew(k, &sh, &[[-1.2, -2.4, 0.2, 0.4], [-1.5, -5.6, 0.0, 0.85], [-1.0, -10.4, 0.0, 0.35]], [0.0, -5.0, 0.0], Dab::Own, sh.w);
    });
    drum(k, el.o, 1.7 * u, 4.4 * u, el.w);
    if ladle {
        // over the shoulder a crucible, the wrong way up, and what was left in it
        let s = sh.to([0.5, 0.4, 0.0]).turn(3.0, 0.0, -10.0);
        s.lathe(k, [0.0, 0.0, 0.0], &[(3.4, 1.5), (3.0, 2.5), (1.6, 3.4), (-0.8, 3.8), (-1.5, 4.3), (-2.2, 4.3), (-2.4, 3.7)], 10, Dab::Shell);
        for (x, z, h) in [(3.9f32, -1.2f32, 2.4f32), (3.2, -2.7, 1.4), (1.6, -3.9, 3.0), (3.7, 1.8, 1.7)] {
            grow(k, &s, &[[x, -1.6, z, 0.5, 0.5], [x, -2.4, z, 0.34, 0.34], [x, -2.4 - h, z, 0.05, 0.05]], [0.0, 0.0, 0.0], 5, 1, Dab::Black, s.w);
        }
        // a sleeve of iron, and at the end of it a bowl in a stirrup
        if shell::open(&k.l) {
            grow(k, &el, &[[0.0, -0.8, 0.0, 1.2, 1.2], [0.0, -4.5, 0.0, 0.7, 0.7], [0.0, -9.4, 0.0, 1.0, 1.0]], [0.0, 0.0, -9.0], 6, 1, Dab::JointDark, el.w);
            square(k, 0, |k| for z in [-0.9f32, 0.9] { grow(k, &el, &[[0.8, -0.8, z, 0.4, 0.4], [1.2, -3.6, z * 1.3, 1.0, 0.8], [0.4, -9.0, z * 0.6, 0.3, 0.3]], [0.0, -5.0, 0.0], 5, 1, Dab::Own, el.w) });
        }
        case(k, Part::Arm(k.side() as i8), [11.0, 18.8], cut(0.40, [0.5, 0.5], [0.6, 0.4]), &|q: Sec, r: f32| { let e = 0.55 * u * hill(r - 13.2, 2.4); Sec { hw: q.hw + e, hf: q.hf + e, hb: q.hb + e, ..q } }, el.w, LIDS);
        for y in [-2.0f32, -8.6] { el.hub(k, [0.0, y, 0.0], [0.0, 1.0, 0.0], if y > -4.0 { 2.7 } else { 2.2 }, 0.7, 10, Dab::JointDark, Dab::JointDark) }
        ha.cone(k, [0.0, 1.4, 0.0], [0.0, -0.6, 0.0], 1.1, 0.9, 8, Dab::Rubber, Dab::Black);
        ha.block(k, [0.0, -0.9, 0.0], [2.8, 1.5, 2.8], 0.4, Dab::JointDark);
        for m in [-1.0f32, 1.0] {
            grow(k, &ha, &[[m * 1.0, -1.2, 0.0, 0.8, 0.5], [m * 3.3, -2.0, 0.0, 0.8, 0.5], [m * 4.4, -4.0, 0.0, 0.7, 0.45], [m * 4.3, -6.0, 0.0, 0.9, 0.5]], [0.0, -5.0, 0.0], 6, 2, Dab::Rust, ha.w);
            ha.hub(k, [m * 4.3, -5.7, 0.0], [1.0, 0.0, 0.0], 0.8, 1.2, 8, Dab::Joint, Dab::JointDark);
        }
        ha.lathe(k, [0.0, -5.8, 0.0], &[(0.5, 3.8), (-1.2, 3.6), (-2.8, 2.7), (-3.6, 1.5), (-3.8, 0.5)], 10, Dab::Shell);
        let from = k.b.v.len();
        ha.lathe(k, [0.0, -5.8, 0.0], &[(1.4, 3.5), (1.5, 3.9), (1.0, 4.15), (0.4, 3.8)], 10, Dab::Glow);
        let mid = ha.p([0.0, -4.4, 0.0]);
        shade(k, from, &|p| { let t = (1.0 - ((p - mid).length() / u - 3.4) / 0.95).clamp(0.0, 1.0); [0.16 + 0.60 * t * t, 0.06 + 0.24 * t * t, 0.05 + 0.10 * t * t] });
        disc(k, &ha, [0.0, -4.34, 0.0], [0.0, 1.0, 0.0], 3.3, 12, Dab::Glow);
        ha.wedge(k, [0.0, -5.0, -4.1], [2.4, 1.3, 1.6], [0.5, 0.6], Dab::Shell);
        let from = k.b.v.len();
        grow(k, &ha, &[[0.0, -4.4, -3.6, 0.7, 0.2], [0.0, -4.8, -5.0, 0.55, 0.3], [0.1, -7.0, -5.0, 0.34, 0.3], [0.1, -9.6, -4.8, 0.30, 0.28], [0.1, -10.6, -4.8, 0.05, 0.05]], [0.0, -6.0, 0.0], 5, 2, Dab::Glow, ha.w);
        let lip = ha.p([0.0, -4.4, -4.0]).y;
        shade(k, from, &|p| { let t = ((lip - p.y) / (6.0 * u)).clamp(0.0, 1.0); [1.0 - 0.75 * t, 1.0 - 0.9 * t, 1.0 - 0.9 * t] });
        // its fingers are in there. They stir
        for (x, z, l) in [(0.9f32, -1.2f32, 3.2f32), (0.3, 0.0, 3.4), (0.6, 1.3, 3.0)] {
            let z = z * fore;
            grow(k, &ha.on(fi), &[[x * 0.6, -1.4, z * 0.6, 0.42, 0.42], [x + 0.5, -2.8, z, 0.40, 0.40], [x, -1.4 - l, z * 1.2, 0.30, 0.30]], [-2.0, -3.0, 0.0], 5, 2, Dab::Bone, ha.on(fi).w);
        }
    } else {
        let s = sh.to([0.4, 0.2, 0.0]);
        for (y, w, a) in [(-2.2f32, 3.2f32, -16.0f32), (-0.4, 3.7, -8.0), (1.2, 3.4, 0.0)] {
            s.to([0.2, y, 0.0]).turn(0.0, 0.0, a).hull(k, [0.0, 0.0, 0.0], &[[1.1, w * 0.62, w * 0.78, 0.0, 0.0], [0.5, w * 0.90, w * 1.06, 0.0, 0.0], [-0.9, w, w * 1.18, 0.0, 0.0], [-1.2, w * 0.9, w * 1.08, 0.0, 0.0]], 0.44, if y == -0.4 { Dab::Second } else { Dab::Shell });
        }
        // two bones to a forearm, and wire
        for (x, z, d) in [(0.9f32, -0.7f32, Dab::JointDark), (-0.8, 0.8, Dab::Bone)] {
            grow(k, &el, &[[x, -0.8, z, 0.9, 0.9], [x * 1.1, -4.0, z * 1.1, 0.55, 0.55], [x * 0.9, -7.6, z * 0.6, 0.55, 0.55], [x * 0.5, -9.9, z * 0.3, 0.8, 0.8]], [0.0, -5.0, 0.0], 6, 1, d, el.w);
        }
        square(k, 0, |k| {
            sinew(k, &el, &[[1.3, -0.4, 0.9, 0.6], [1.7, -3.2, 0.8, 1.05], [0.9, -7.0, 0.5, 0.45], [0.4, -9.8, 0.3, 0.25]], [0.0, -5.0, 0.0], Dab::Own, el.w);
            sinew(k, &el, &[[-1.0, -0.8, -1.2, 0.5], [-1.3, -3.6, -1.1, 0.95], [-0.7, -7.4, -0.7, 0.4], [-0.3, -9.8, -0.4, 0.25]], [0.0, -5.0, 0.0], Dab::Own, el.w);
        });
        for y in [-6.8f32, -8.6] { el.hub(k, [0.0, y, 0.0], [0.0, 1.0, 0.0], 1.7, 0.5, 8, Dab::Rust, Dab::Rust) }
        // the hand it touches them with: long, and the tips of the fingers are clean
        let h = ha.to([0.0, -0.3, 0.0]);
        h.hull(k, [0.0, 0.0, 0.0], &[[0.4, 0.8, 1.2, 0.0, 0.0], [-0.8, 1.0, 1.9, 0.0, 0.0], [-3.2, 0.9, 2.3, 0.1, 0.0], [-3.8, 0.7, 2.0, 0.1, 0.0]], 0.40, Dab::Shell);
        disc(k, &h, [-1.06, -2.2, 0.0], [-1.0, 0.0, 0.0], 1.45, 10, Dab::Glow);
        disc(k, &h, [-1.12, -2.2, 0.0], [-1.0, 0.0, 0.0], 0.95, 8, Dab::JointDark);
        let f = h.on(fi);
        for i in 0..4 {
            let z = (-1.62 + 1.08 * i as f32) * fore;
            let l = [0.92f32, 1.0, 0.97, 0.80][i];
            let q = [[0.1, -3.5, z], [0.75, -5.4 * l, z * 1.16], [0.45, -7.4 * l, z * 1.26], [-0.7, -9.0 * l, z * 1.22]];
            grow(k, &f, &[[q[0][0], q[0][1], q[0][2], 0.52, 0.50], [q[1][0], q[1][1], q[1][2], 0.48, 0.44], [q[2][0], q[2][1], q[2][2], 0.42, 0.38]], [-3.0, -6.0, z], 6, 1, Dab::ShellDark, f.w);
            let from = k.b.v.len();
            grow(k, &f, &[[q[2][0], q[2][1], q[2][2], 0.44, 0.40], [q[2][0] - 0.35, q[2][1] - 0.9, q[2][2], 0.40, 0.34], [q[3][0], q[3][1], q[3][2], 0.20, 0.16]], [-3.0, -6.0, z], 6, 1, Dab::Joint, f.w);
            shade(k, from, &|_| [0.74, 0.68, 0.62]);
            for (j, r) in [(1usize, 0.62f32), (2, 0.52)] { f.hub(k, q[j], [0.0, 0.0, 1.0], r, 0.86, 6, Dab::JointDark, Dab::Black) }
            grow(k, &h, &[[1.0, -0.4, z * 0.45, 0.24, 0.22], [1.25, -2.0, z * 0.8, 0.30, 0.26], [0.9, -3.8, z, 0.26, 0.22]], [-3.0, -2.0, z * 0.7], 4, 1, Dab::JointDark, h.w);
        }
        let t = h.on(th);
        let z = -fore;
        grow(k, &t, &[[-0.4, -1.0, 1.7 * z, 0.62, 0.56], [-0.7, -2.9, 3.0 * z, 0.54, 0.50], [-1.2, -4.6, 3.3 * z, 0.46, 0.42], [-1.9, -6.0, 3.0 * z, 0.20, 0.16]], [3.0, -3.0, 0.0], 6, 1, Dab::ShellDark, t.w);
        t.hub(k, [-0.7, -2.9, 3.0 * z], [1.0, 0.0, 0.4], 0.66, 1.0, 6, Dab::JointDark, Dab::Black);
    }
}

fn stand(k: &mut Kit) {
    let u = k.k;
    let [hi, kn, _, ft] = leg_at(k);
    let side = Part::Leg(k.side() as i8);
    // legs as stoves have them, bowed out at the knee and drawn in at the ankle
    if shell::open(&k.l) {
        for (a, x, l) in [(&hi, 0.5f32, 7.4f32), (&kn, 0.0, 6.4)] {
            grow(k, a, &[[0.0, -0.8, 0.0, 1.3, 1.3], [x, -l * 0.5, if x > 0.0 { -0.6 } else { 0.4 }, 0.75, 0.75], [0.0, -l, 0.0, 1.2, 1.2]], [0.0, 0.0, -9.0], 6, 1, Dab::JointDark, a.w);
            square(k, 0, |k| for z in [-1.1f32, 1.2] { grow(k, a, &[[x + 0.4, -0.6, z, 0.4, 0.4], [x + 0.9, -l * 0.42, z * 1.2, 1.0, 0.8], [0.3, -l, z * 0.7, 0.3, 0.3]], [0.0, -3.0, 0.0], 5, 1, Dab::Own, a.w) });
        }
    }
    drum(k, hi.o, 2.0 * u, 5.0 * u, hi.w);
    let m = k.side();
    case(k, side, [1.0, 11.6], cut(0.42, [0.8, 1.0], [1.0, 0.9]), &move |q: Sec, r: f32| { let e = hill(r - 5.6, 4.2); Sec { hw: q.hw + 0.5 * e * u, hf: q.hf + 0.7 * e * u, cx: q.cx + m * 0.6 * e * u, cz: q.cz - 0.5 * e * u, ..q } }, hi.w, LIDS);
    drum(k, kn.o, 1.8 * u, 4.6 * u, kn.w);
    kn.hull(k, [0.0, 0.2, -2.0], &[[2.2, 1.0, 0.5, 0.0, 0.5], [1.2, 2.1, 1.1, 0.0, 0.0], [-0.8, 2.2, 1.2, 0.0, 0.0], [-2.4, 1.0, 0.5, 0.0, 0.4]], 0.44, Dab::Shell);
    case(k, side, [13.4, 24.4], cut(0.42, [0.6, 0.6], [0.5, 0.4]), &move |q: Sec, r: f32| { let e = hill(r - 19.0, 3.4); Sec { cz: q.cz + 0.7 * e * u, ..q } }, kn.w, LIDS);
    // and a paw to each, that has hold of a ball
    let toe = ft.on(k.leg().bones[3]);
    ft.hull(k, [0.0, 0.0, 0.0], &[[4.0, 1.4, 1.5, 0.0, 0.2], [3.2, 1.9, 2.0, 0.0, 0.0], [2.0, 2.2, 2.4, 0.0, -0.4], [1.2, 1.8, 2.0, 0.0, -0.6]], 0.44, Dab::Shell);
    ft.hull(k, [0.0, 0.0, -1.6], &[[2.2, 1.0, 1.2, 0.0, 0.0], [1.6, 2.0, 2.3, 0.0, 0.0], [0.6, 2.2, 2.6, 0.0, 0.0], [0.0, 1.4, 1.8, 0.0, 0.0]], 0.44, Dab::JointDark);
    for (x, z, l) in [(-2.2f32, -4.0f32, 0.9f32), (0.0, -4.9, 1.0), (2.2, -4.0, 0.9)] {
        grow(k, &ft, &[[x * 0.5, 2.6, -0.8, 1.0, 1.0], [x * 0.95, 2.7 * l, z * 0.66, 0.95, 0.95], [x * 1.08, 1.7 * l, z, 0.72, 0.72], [x * 1.05, 0.1, z - 0.7, 0.14, 0.14]], [x, 0.0, -1.0], 6, 1, Dab::Shell, toe.w);
    }
    grow(k, &ft, &[[0.0, 2.6, 0.6, 1.0, 1.0], [0.0, 2.2, 2.4, 0.8, 0.8], [0.0, 0.1, 3.0, 0.14, 0.14]], [0.0, 0.0, 0.0], 6, 1, Dab::Shell, ft.w);
}

pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let soot = Rgb::hex(0x141010);
    let n = |k: u64, x: i32, y: i32, a: f32, b: f32| tile_value(seed ^ k, x as f32 / a, y as f32 / b, 64);
    let body = |part: Part, p: Pt| -> Ink {
        // black where it has been licked, in tongues that lick up; brown where nobody has blacked it
        let lick = n(0x50, p.g, p.y, 3.0, 12.0);
        let bare = n(0x51, p.g, p.y, 7.0, 6.0);
        let i = Ink::new(t.shell.mix(soot, (0.30 + 0.75 * (lick - 0.3)).clamp(0.0, 0.92)), Stuff::Enamel);
        let i = if bare > 0.74 { Ink { c: Rgb::hex(0x5A3828).mix(i.c, 0.35), ..i } } else { i };
        match part {
            Part::Torso if (15..34).contains(&p.y) => {
                // lit by what is behind the gate, and hot along the edge of that
                let d = match p.f { 0 => p.e(), 1 => p.x + p.half, 3 => p.half - 1 - p.x, _ => 99 };
                let k = 1.0 - d as f32 / 15.0;
                if d < 5 {
                    // it is lined with brick, and one sees the end of that
                    match courses(p.g, p.y, 7, 4) { None => ink(0x1A1210, Stuff::Cloth), Some((a, b)) => ink([0x7A3A22, 0x8E4A28, 0x5E2E20][(hash01(seed, &[a as i64, b as i64, 9]) * 2.99) as usize], Stuff::Cloth).lit(1.0 - 0.7 * d as f32) }
                } else if k > 0.0 { Ink { c: i.c.mix(heat(0.30), 0.55 * k * k), ..i } } else { i }
            }
            // cast with flutes in it, as they liked them, and a row of studs under that
            Part::Torso if p.y < 14 => if p.y < 3 || p.y == 11 { i.lit(-0.8) } else if p.y < 11 { i.lit([1.7, 0.4, -1.5, -0.6][p.g.rem_euclid(4) as usize]) } else if rivet(p.g, p.y - 12, 6) == 1 { i.lit(2.4) } else { i.lit(0.6) },
            _ => i,
        }
    };
    let pics = |x: i32, y: i32| -> Option<Ink> {
        if seat != Seat::Torso { return None }
        let lies = |r: [i32; 4]| (r[0]..r[0] + r[2]).contains(&x) && (r[1]..r[1] + r[3]).contains(&y);
        if lies(FIRE) { return Some(fire(seed, x - FIRE[0], y - FIRE[1])) }
        if lies(APRON) { return apron(seed, x - APRON[0], y - APRON[1]) }
        if lies(DEAR) { return dear(seed, x - DEAR[0], y - DEAR[1]) }
        if lies(GLOVE) { return glove(seed, x - GLOVE[0], y - GLOVE[1]) }
        None
    };
    let cloth = |i: usize, x: i32, y: i32| -> Option<Ink> {
        let r = x as f32 / 15.0;
        Some(if seat == Seat::Torso {
            match i {
                // iron with the fire behind it
                0 => {
                    let g = n(3, x, y, 2.0, 2.0) - 0.5;
                    if r > 0.56 { Ink::new(heat(0.12 + 1.1 * (r - 0.56) + 0.16 * g), Stuff::Lamp) }
                    else if r > 0.40 { Ink::new(t.shell.mix(heat(0.28), (r - 0.36) * 4.0), Stuff::Enamel) }
                    else { Ink::new(t.shell.mix(soot, 0.35), Stuff::Enamel).lit(1.6 - r * 3.4 + g * 1.8) }
                }
                // what a hand is made of, when it has been in there
                1 => ink(0xC8B8A4, Stuff::Porcelain).lit(-2.2 * r - 0.6 * n(5, x, y, 2.0, 3.0)),
                // ash
                2 => ink(0x9A948C, Stuff::Cloth).lit((n(7, x, y, 1.5, 1.5) - 0.5) * 3.0),
                // enamel, blue at the rim, and chipped
                _ => if n(8, x, y, 1.6, 1.6) > 0.76 && !(4..=10).contains(&y) { ink(0x2A2420, Stuff::Metal) } else { ink(if !(2..=12).contains(&y) { 0x2E4A78 } else { 0xB8B0A0 }, Stuff::Porcelain).lit(-2.6 * (n(9, x, y, 2.0, 9.0) - 0.4).max(0.0)) },
            }
        } else {
            // strands of wire in a black skin
            ink(0x3A3230, Stuff::Rubber).lit(if x % 3 == 0 { -1.6 } else if x % 3 == 1 { 0.9 } else { 0.0 } - 1.4 * r + if y % 7 == 0 { -1.2 } else { 0.0 })
        })
    };
    coat(c, q, seat, Stuff::Enamel, (0x4A3A30, Stuff::Metal), &body, &pics, &cloth);
}
/// What is in the pot. One has to look for a while before one sees that somebody is sitting in it.
fn fire(seed: u64, x: i32, y: i32) -> Ink {
    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
    let n = tile_value(seed ^ 0x31CA, fx / 4.0, fy / 10.0, 64);
    let mut k = 0.16 + 0.84 * (fy / 32.0).powf(0.9) - 0.30 * ((fx - 22.0) / 22.0).abs().powf(2.6) + 0.34 * (n - 0.5);
    if fy > 25.0 {
        // coals
        let g = tile_value(seed ^ 0x33, fx / 2.4, fy / 1.9, 64);
        k = if g > 0.55 { 0.24 + 0.2 * (fy - 25.0) / 7.0 } else { 0.98 - 0.5 * g };
    }
    let up = |a: f32, b: f32, r: f32, s: f32| 1.0 - ((fx - a) / r).hypot((fy - b) / s);
    let trunk = if fy > 17.0 { (2.4 + 3.2 * ((fy - 17.5) / 3.0).clamp(0.0, 1.0) - (fx - 31.4).abs()) / 2.0 } else { -1.0 };
    let knees = up(25.8, 27.0, 2.9, 4.6).max(up(36.4, 26.4, 2.9, 5.0));
    let (head, lap) = (up(30.4, 14.0, 3.2, 3.9), if (24.0..30.0).contains(&fy) { 1.0 - (fx - 31.2).abs() / 6.8 } else { -1.0 });
    if (y == 13 || y == 14) && (x == 28 || x == 31) { return ink(if y == 13 { 0xDDF4FF } else { 0x8CC8F0 }, Stuff::Lamp) }
    let who = trunk.max(knees).max(head).max(lap);
    if who > 0.0 {
        // (where one limb lies before another there is a red line)
        let seam = (knees > 0.0 && knees < 0.24) || (head < 0.1 && trunk > 0.0 && trunk < 0.35 && fy < 20.0);
        k = if who < 0.18 { 0.42 } else if seam { 0.26 } else { 0.03 };
    } else {
        k += 0.24 * (1.0 - ((fx - 31.4) / 11.0).hypot((fy - 18.0) / 13.0)).max(0.0);
    }
    Ink::new(heat(k), Stuff::Lamp)
}
/// Leather, of a good many kinds.
fn apron(seed: u64, x: i32, y: i32) -> Option<Ink> {
    let h = |a: i32, b: i32| hash01(seed ^ 0xA9, &[a as i64, b as i64]);
    let edge = 30 - (h(x / 2, 1) * 4.0) as i32;
    if y > edge { return None }
    let i = (x + (y / 9) % 2 * 3).div_euclid(9);
    let j = (y + i.rem_euclid(3) * 3).div_euclid(11);
    let (dx, dy) = ((x + (y / 9) % 2 * 3).rem_euclid(9), (y + i.rem_euclid(3) * 3).rem_euclid(11));
    let c = [0x5A3A26u32, 0x3E2A20, 0x7A5A40, 0x8A6A5A, 0x4A3226][(h(i, j) * 4.99) as usize];
    let c = Rgb::hex(c).mix(Rgb::hex(0x120E0C), (y as f32 / 32.0 * 0.6 + 0.35 * (1.0 - (x as f32 - 11.5).abs() / 12.0)).clamp(0.0, 0.8));
    Some(if y == edge { ink(0x120E0C, Stuff::Cloth) } else if dx == 0 || dy == 0 { if (x + y) % 2 == 0 { ink(0xA89878, Stuff::Cloth) } else { Ink::new(c, Stuff::Cloth).lit(-2.0) } } else { Ink::new(c, Stuff::Cloth).lit((h(x, y) - 0.5) * 1.2) })
}
/// Somebody it was fond of. The eyes are shut, and the cheek that lies on the iron has gone brown.
fn dear(seed: u64, x: i32, y: i32) -> Option<Ink> {
    let (fx, fy) = ((x as f32 - 8.5) / 9.0, (y as f32 - 9.5) / 10.0);
    let d = visage::oval(fx, fy * if fy > 0.0 { 1.0 } else { 0.96 }, 1.0 - 0.16 * fy.max(0.0), 1.0, 2.3);
    if d > 1.0 { return None }
    let lid = |cx: i32| y == 9 && (cx - 2..=cx + 2).contains(&x) || y == 8 && (x == cx - 3 || x == cx + 3) || y == 10 && (x == cx - 1 || x == cx + 1);
    let base = Rgb::hex(0xDCD0C2);
    let burnt = ((fx * 0.6 + fy * 0.5 + 0.35).max(0.0) * 0.9 + (d - 0.78).max(0.0) * 2.0).min(0.9);
    Some(if lid(5) || lid(12) { ink(0x2A1E1A, Stuff::Porcelain) }
        else if y == 15 && (7..=10).contains(&x) { ink(0x8A3A34, Stuff::Porcelain) }
        else if y == 13 && (x == 8 || x == 9) { Ink::new(base, Stuff::Porcelain).lit(-1.6) }
        else if hash01(seed, &[(x / 2) as i64, y as i64, 4]) < 0.05 { ink(0x4A3A30, Stuff::Porcelain) }
        else { Ink::new(base.mix(Rgb::hex(0x5A3620), burnt), Stuff::Porcelain) })
}
/// A glove; or what has been drawn off a hand as one draws off a glove.
fn glove(seed: u64, x: i32, y: i32) -> Option<Ink> {
    const G: [&[u8; 14]; 20] = [
        b"...aaaaaaa....", b"...aaaaaaa....", b"...baaaaab....", b"...aaaaaaa....", b"..aaaaaaaaa...", b"..aaaaaaaaaa..", b".aaaaaaaaaaab.", b".aaaaaaaaaaaab", b"aaaaaaaaaaabaa", b"aaaaaaaaaaabaa",
        b"aabaabaabaa.aa", b"aa.aa.aa.aa.aa", b"aa.aa.aa.aa.ab", b"aa.aa.aa.aa.b.", b"aa.aa.aa.ab...", b"ab.aa.aa.bb...", b"bb.aa.ab.bb...", b"bb.ab.bb.b....", b".b.bb.bb......", b"...b..b.......",
    ];
    let c = G.get(y as usize)?.get(x as usize)?;
    let down = y as f32 / 20.0;
    match c { b'a' | b'b' => Some(Ink::new(Rgb::hex(0xB08C74).mix(Rgb::hex(0x2A1812), (down * 1.0 - 0.25).clamp(0.0, 0.80)), Stuff::Cloth).lit(if *c == b'b' { -1.0 } else { (hash01(seed, &[x as i64, y as i64, 6]) - 0.5) * 0.8 })), _ => None }
}

/// The front of a stove, blacked every spring, with his name cast on it. There is a shutter to each window, and he looks out by whoever is sitting in there. The bars of the
/// grate are all of one piece, until he opens it.
pub fn face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    // (he is always a little pleased to see one)
    let l = Look { smile: l.smile + 0.20 * (1.0 - 1.6 * l.smile.abs()).clamp(0.0, 1.0), ..l };
    let t = m.tints();
    let iron = t.shell.mix(Rgb::hex(0x2A2D30), 0.40);
    let (glad, dead) = (l.smile.max(0.0), Rgb::hex(0x0E0D0D));
    let mut c = Canvas::filled(FACE, FACE, iron);
    let n = |k: u64, x: i32, y: i32, a: f32, b: f32| tile_value(m.seed ^ k, x as f32 / a, y as f32 / b, 64) - 0.5;
    for y in 0..FACE {
        for x in 0..FACE {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let a = (fx - 26.0).abs();
            // soot goes up from whatever is open, in tongues
            let lick = 1.0 + 1.6 * n(0x9B, x, y, 2.6, 9.0);
            let soot = (0.62 * hill(a - 11.0, 6.0) * ((fy - 1.0) / 8.0).clamp(0.0, 1.0) * ((16.0 - fy) / 5.0).clamp(0.0, 1.0) + 0.66 * hill(a, 15.0) * ((fy - 27.0) / 7.0).clamp(0.0, 1.0) * ((38.0 - fy) / 4.0).clamp(0.0, 1.0)) * lick;
            let mut q = iron.scale((1.0 + 0.34 * n(0x9A, x, y, 5.0, 4.0) - soot).max(0.25));
            if n(0x9C, x, y, 5.0, 6.0) + 0.3 * n(0x9D, x, y, 1.5, 1.5) > 0.30 { q = q.mix(Rgb::hex(0x5E3420), 0.55) }
            // a frame round all of it, screwed on; and the lower half of it is a plate by itself, that goes down when he talks
            let edge = fx.min(52.0 - fx).min(fy).min(52.0 - fy);
            if edge < 2.6 { q = q.scale(1.22) } else if edge < 3.6 { q = q.scale(0.50) }
            if fy > 31.0 && fy < 32.0 && a > 4.0 && edge > 3.0 { q = q.scale(0.40) } else if fy > 32.0 && fy < 33.0 && edge > 3.0 { q = q.scale(1.30) }
            let screw = |x: i32, y: i32| (x == 1 || x == 50) && y % 8 == 4 || (y == 1 || y == 50) && x % 8 == 5;
            if screw(x, y) { q = iron.scale(2.1) } else if screw(x, y - 1) { q = iron.scale(0.45) }
            // (the hinge, in three knuckles, and a brass knob that is still bright from hands)
            if a < 2.0 && (10.0..29.0).contains(&fy) { q = iron.scale(if y % 6 == 0 { 0.40 } else if fx < 26.0 { 1.55 } else { 0.85 }) }
            let k = (fx - 26.0).hypot(fy - 31.0);
            if k < 2.7 { q = t.trim.scale(1.25 - 0.16 * k - 0.16 * (fy - 31.0)) } else if k < 3.6 { q = q.scale(0.40) }
            // what is cast on it is what he is called
            if written("HOB", x - 21, y - 3) { q = iron.scale(1.95) } else if written("HOB", x - 21, y - 4) { q = iron.scale(0.45) }
            c.set(x, y, q);
        }
    }
    for i in 0..2 {
        let (cx, cy) = (if i == 0 { 15.0f32 } else { 37.0 }, 19.5f32);
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let burn = if l.gone(m) == i as i32 { 0.0 } else { l.power };
        let (wrath, woe) = (l.slant[i].max(0.0), (-l.slant[i]).max(0.0));
        // (the shutter is always down a little, as with people who sit by a stove. When he is pleased another comes up from below; and when he is afraid there is none)
        let down = if l.lid[i] > 1.0 { 0.20 - (l.lid[i] - 1.0) } else { 0.20 + (1.0 - l.lid[i]) * 0.92 }.max(0.0) * (1.0 - 0.5 * glad);
        let up = ((l.smile - 0.12) * 1.2).clamp(0.0, 1.0);
        for y in 9..30 {
            for x in (cx as i32 - 9)..(cx as i32 + 10) {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let d = window(dx, dy);
                if d > 1.36 { continue }
                if d > 1.0 { c.set(x, y, iron.scale(if d > 1.30 { 0.45 } else if dy < 0.0 && dx * dx < 30.0 || dx < -5.0 { 1.70 } else { 1.0 })); continue }
                let u = dx / 6.4;
                let top = -8.6 + 15.6 * down + 5.0 * wrath * (0.25 - u * out).max(0.0) + 4.6 * woe * (0.15 + u * out).max(0.0);
                let low = 7.2 - 8.4 * up * (1.0 - 0.55 * u * u);
                if dy < top || dy > low {
                    // slats, and it shines between them
                    let slat = if dy < top { (top - dy) as i32 } else { (dy - low) as i32 };
                    if slat % 3 == 2 && burn > 0.0 { c.set(x, y, iron.mix(heat(0.30), 0.55 * burn)) } else { c.set(x, y, iron.scale(if slat % 3 == 0 { 1.60 } else { 1.05 })) }
                    continue;
                }
                // somebody, a good way back, with the fire behind them
                let far = 1.0 + 0.10 * glad - 0.30 * l.fear;
                let (px, py) = ((dx - l.gaze[0] * 2.9) / far, (dy + l.gaze[1] * 1.8 - 0.4) / far);
                let head = px.hypot(py + 1.7);
                let who = head < 1.75 || (0.0..5.0).contains(&py) && px.abs() < 1.5 + 0.42 * py;
                let near = head.min((px.abs() - 1.0).max(0.0).hypot((py - 1.5).abs() * 0.5));
                let swim = tile_value(m.seed ^ 0x71E, x as f32 / 4.0, y as f32 / 3.0 + l.clock * 1.3, 64) - 0.5;
                let fire = 0.58 + 0.030 * dy + 0.20 * swim + 0.24 * l.fear + 0.10 * wrath - 0.14 * woe + 0.16 * hill(near, 2.6) - 0.20 * (d - 0.72).max(0.0);
                light(&mut c, x, y, if who { heat(0.03) } else { heat(fire) }, dead, if who { 0.3 } else { burn });
            }
        }
        // an awning over each, that goes up and down
        let s = l.slant[i];
        for j in -8..=8 {
            let u = j as f32 / 8.0;
            let y = cy - 9.8 - 1.5 * st.brow[i] - 0.5 * glad + 1.4 * u * u + s * -u * out * 2.4 + 1.1 * s.max(0.0);
            for d in 0..3 { c.set((cx + j as f32) as i32, y as i32 + d, iron.scale([2.0, 1.25, 0.38][d as usize])) }
        }
    }
    // the grate
    let half = 16.4 + 2.4 * l.wide + 2.4 * glad;
    let gap = 8.8 * l.open + 1.6 * l.fear + 1.4 * glad;
    for x in 3i32..49 {
        let u = (x as f32 + 0.5 - 26.0) / half;
        if u.abs() >= 1.0 { continue }
        let round = (1.0 - u.abs().powf(3.0)).max(0.0).sqrt();
        let mid = 40.4 + bend(&l, u) * 6.2 + 1.2 * glad;
        let (row, half_gap) = ((2.7 + 1.0 * glad + 1.7 * l.teeth) * round, gap * 0.5 * round);
        let bar = (x + 2).div_euclid(4) as i64;
        // (they part in the middle, no two at the same place, and one of them is gone)
        let from = half_gap * (0.62 + 0.70 * m.h(bar, 31)) - 0.1;
        let barred = (x + 2).rem_euclid(4) < 2 && bar != 4;
        for y in 32..FACE {
            let v = y as f32 + 0.5 - mid;
            let a = v.abs();
            if a > row + half_gap + 1.9 { continue }
            let hot = 0.48 + 0.034 * v + 0.22 * (tile_value(m.seed ^ 0x71F, x as f32 / 2.6, y as f32 / 2.6 - l.clock * 2.4, 64) - 0.5) + 0.16 * l.open + 0.06 * glad;
            if a > row + half_gap { c.set(x, y, iron.scale(if v < 0.0 { 1.75 } else if a > row + half_gap + 1.0 { 0.42 } else { 1.10 })) }
            else if barred && a > from {
                let tip = if gap > 1.0 { hill(a - from, 1.6) * l.power } else { 0.0 };
                c.set(x, y, iron.scale(if (x + 2).rem_euclid(4) == 0 { 0.95 } else { 0.48 }).mix(heat(0.36), 0.75 * tip));
            } else { light(&mut c, x, y, heat(hot), dead, l.power) }
        }
    }
    visage::wear(&mut c, m, st, false);
    if l.tears > 0.05 && l.on {
        for (i, x) in [11i32, 40].into_iter().enumerate() {
            let q = (l.clock * 0.35 + i as f32 * 0.5).fract();
            for j in 0..(4.0 + 9.0 * q) as i32 { for d in 0..2 { light(&mut c, x + d, 27 + j, heat(0.85 - 0.06 * j as f32), dead, 1.0) } }
        }
    }
    c
}
