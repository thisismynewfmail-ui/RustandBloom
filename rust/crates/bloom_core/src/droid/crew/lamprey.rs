//! Lamprey, who lives under the grating, and drinks what runs down.
//!
//! It is a length of the widest hose they ever had there, and somebody is in it. He has never been out, as far as anybody knows; he looks through the end of it, up, and that is all one sees of him.
//! What he thinks of one is told by how near he has come. The end itself is a mouth: people's teeth, all the way round, and he keeps them clean. On its back it wears the lid of the hole it lives in,
//! and under that is what it has not finished. It has beautiful manners. It was a waiter's glove it found first.

use super::deacon::{finger, grow, grown, stained, thorn};
use crate::body::face::{FaceState, FACE};
use crate::body::mesh::{V, W, WHITE};
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::droid::book::Mould;
use crate::droid::kit::*;
use crate::droid::misc::{belt, disc, hoop, nape, plot, porthole, scruff, set, there, unit, Skin};
use crate::droid::shell::{self, Coat, Ink, Stuff};
use crate::droid::visage::{self, Mask};
use crate::droid::yard::{blend, coat, dark, ink, light, look, patch, slit, square, At, Look, On};
use crate::droid::Seat;
use crate::noise::tile_value;
use crate::rng::hash01;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

/// How high it was drawn, in texels, and its head.
const HIGH: f32 = 30.7;
const HEAD: f32 = 10.6;
pub static MOULD: Mould = { const G: f32 = 53.0 / HIGH; Mould {
    torso: &[[0.0, 5.0 * G, 4.4 * G, 8.0 * G], [5.0, 7.0 * G, 5.2 * G, 14.0 * G], [12.0, 8.4 * G, 5.2 * G, 20.0 * G], [20.0, 7.0 * G, 4.0 * G, 14.0 * G]], arm: &[[0.0, 1.0 * G, 1.0 * G], [9.5, 0.8 * G, 0.8 * G], [20.0, 0.7 * G, 0.7 * G]],
    leg: &[[0.0, 1.9 * G, 3.4 * G, 3.4 * G, 6.4 * G], [26.0, 1.9 * G, 3.4 * G, 3.4 * G, 6.4 * G]],
    head: [14.6 * G, HEAD * G, 12.0 * G], shoulder: 14.0 * G, hip: 6.4 * G, crotch: 5.0 * G, knee: 3.5 * G, ankle: 11.67 * G, joint: 0.8 * G, elbow: 7.4 * G, wrist: 13.2 * G, hand: 3.4 * G, reach: 10.0 * G, foot: [-32.0 * G, 3.0 * G], neck: 1.5 * G,
} };

pub fn part(k: &mut Kit) {
    match k.seat {
        Seat::Head => maw(k),
        Seat::Torso => trunk(k),
        Seat::ArmL | Seat::ArmR => arm(k),
        // (it was never meant to stand up)
        _ => crate::droid::misc::stock(k),
    }
}

// ---------------------------------------------------------------- hide

/// One ring of it: its middle, the places on it (the first of them underneath), and how much light gets there.
type Ring = (Vec3, Vec<Vec3>, u8);
/// The room the hide has on the picture: of the trunk where legs would be, and of the head where a head would be.
const HIDE: Skin = Skin { x: 0, y: 20, front: 17, side: 17, rows: 26 };
const NAPE: Skin = Skin { x: 0, y: 46, front: 13, side: 13, rows: 13 };
/// How many folds there are to the trunk.
const FOLDS: usize = 13;

/// A ring round a place, across the way `on` that it goes there: how far out to the sides, up and down it reaches. (Below it sags: it has been full for a long time.)
fn ring(c: Vec3, on: Vec3, [side, up, down]: [f32; 3], n: usize, light: u8) -> Ring {
    let y = on.normalize_or(Vec3::Z).cross(Vec3::X).normalize_or(Vec3::Y);
    let p = (0..n).map(|j| {
        let (s, k) = (j as f32 / n as f32 * TAU).sin_cos();
        let (x, h) = if k > 0.0 { (s.abs().powf(0.62) * s.signum(), -k * down) } else { (s, -k * up) };
        c + Vec3::X * x * side + y * h
    }).collect();
    (c, p, light)
}
/// The hide over some rings. The seam of the picture is underneath, where nobody looks.
fn hide(k: &mut Kit, s: Skin, rings: &[Ring], w: &dyn Fn(f32) -> W) {
    let (m, n) = (rings.len() - 1, rings[0].1.len());
    let (wide, high) = (2.0 * (s.front + s.side) as f32, s.rows as f32);
    let v = |i: usize, j: usize| { let (_, p, c) = &rings[i]; let t = i as f32 / m as f32; V { p: p[j % n], uv: Vec2::new(s.x as f32 + (j as f32 / n as f32 * wide).clamp(0.03, wide - 0.03), s.y as f32 + (t * high).clamp(0.03, high - 0.03)), w: w(t), c: [*c, *c, *c, 255] } };
    for (i, j) in (0..m).flat_map(|i| (0..n).map(move |j| (i, j))) {
        let q = [v(i, j), v(i + 1, j), v(i + 1, j + 1), v(i, j + 1)];
        let out = q[0].p + q[2].p - rings[i].0 - rings[i + 1].0;
        if (q[2].p - q[0].p).cross(q[3].p - q[1].p).dot(out) >= 0.0 { k.b.quad(q[0], q[1], q[2], q[3]) } else { k.b.quad(q[3], q[2], q[1], q[0]) }
    }
}
/// The spur of a bone that lies under it, and has come through.
fn spur(k: &mut Kit, s: &At, long: f32) {
    let u = s.u;
    grow(k, &[(s.p([0.0, -0.3, -0.5]), 0.80 * u), (s.p([0.0, 0.42 * long, 0.35 * long]), 0.52 * u), (s.p([0.08, 0.72 * long, 1.25 * long]), 0.05 * u)], &|_| s.d([1.0, 0.0, 0.0]), grown(4, 1, 0.55, 0.72, Dab::Bone), &|_| s.w);
}

// ---------------------------------------------------------------- the mouth

/// Where the middle of it is from where the neck begins, how far it looks up, how wide its lip is, how wide the living part, and how far that goes in.
const MOUTH: [f32; 3] = [0.0, 5.2, -10.2];
const UP: f32 = 30.0;
const LIP: f32 = 7.1;
const WIDE: f32 = 6.1;
const DEEP: f32 = 4.8;

fn maw(k: &mut Kit) {
    let u = unit(k, HEAD);
    let w = W::one(B::Head);
    let at = At { o: Vec3::new(0.0, k.s.chin, 0.35 * k.k), u, m: 1.0, q: Quat::IDENTITY, w };
    let s = At { q: rx(UP), ..at.to(MOUTH) };
    // ---- from the lip back to the neck, and down into whatever it stands on
    let line: Vec<(Vec3, f32)> = [(-0.5f32, 6.9f32), (0.3, 7.6), (1.5, 7.55), (2.6, 6.7), (3.7, 5.5), (4.8, 4.35), (5.9, 3.45)].iter().map(|(z, r)| (s.p([0.0, 0.0, *z]), *r))
        .chain([([0.0f32, 1.75, -3.7], 2.85f32), ([0.0, 1.85, -2.6], 3.10), ([0.0, 2.0, -1.5], 2.70), ([0.0, 1.55, -0.6], 2.95), ([0.0, 0.8, 0.0], 2.55), ([0.0, 0.0, 0.2], 2.85), ([0.0, -0.8, 0.3], 2.45)].iter().map(|(p, r)| (at.p(*p), *r))).collect();
    let rings: Vec<Ring> = (0..line.len()).map(|i| {
        let (a, b) = (line[i.saturating_sub(1)].0, line[(i + 1).min(line.len() - 1)].0);
        ring(line[i].0, b - a, [line[i].1 * u; 3], 16, if i < 7 { 255 - 12 * i as u8 } else if i % 2 == 0 { 235 } else { 150 })
    }).collect();
    hide(k, NAPE, &rings, &|_| w);
    k.hub(at.p([0.0, -0.7, 0.3]), Vec3::Y, 2.7 * u.max(k.s.neck_r * 0.42), 0.7 * u, 10, Dab::Second, Dab::JointDark, w);
    // the clip it is held on by, with its screw. It has been tightened
    let clip = s.to([0.0, 0.0, 5.5]);
    hoop(k, clip.o, clip.d([0.0, 0.0, 1.0]), 4.05 * u, 0.6 * u, 0.9 * u, 14, Dab::JointDark, w);
    clip.block(k, [2.9, 3.1, 0.0], [1.5, 1.2, 1.3], 0.2, Dab::JointDark);
    clip.hub(k, [3.7, 2.4, 0.0], [0.6, -0.8, 0.0], 0.42, 1.0, 6, Dab::Bone, Dab::Black);
    for (z, y, long) in [(-3.4f32, 4.5f32, 1.5f32), (-1.9, 4.7, 1.7), (-0.3, 4.0, 1.5)] { spur(k, &at.to([0.0, y, z]).turn(-14.0, 0.0, 0.0), long) }

    // ---- the end of it. First what is alive in there
    set(k, s.o, s.q, |k| porthole(k, Vec3::new(0.0, 0.0, -0.15) * u, Vec2::splat(WIDE * u), -DEEP * u, 16));
    let bed = |r: f32| -0.15 + DEEP * (1.0 - (r / WIDE).powi(2));
    let round = |g: f32, r: f32, z: f32| s.p([g.sin() * r, g.cos() * r, z]);
    let gum: Vec<(Vec3, f32)> = (0..=18).map(|i| { let g = (i as f32 / 18.0 + 0.5) * TAU; (round(g, 6.55 + 0.10 * (g * 5.0).sin(), -0.55), (0.72 + 0.08 * (g * 3.0).cos()) * u) }).collect();
    square(k, 0, |k| grow(k, &gum, &|_| s.d([0.0, 0.0, -1.0]), grown(5, 1, 0.8, 0.45, Dab::Own), &|_| w));
    // ---- teeth, all the way round. They were other people's. One is gold, one is dead, and one he has lent to somebody
    const MANY: usize = 25;
    for i in 0..MANY {
        let h = |j: i64| hash01(41, &[i as i64, j]) - 0.5;
        if i == 9 || !there(k, 60 + i as i64, 0.45) { continue }
        let g = (i as f32 + 0.12 * h(1)) / MANY as f32 * TAU;
        // (cutters, and here and there what is beside those in a mouth, which has a point)
        let eye = i % 8 == 3;
        let (long, wide, lean) = (2.15 + 0.50 * h(2) + if eye { 0.35 } else { 0.0 }, 0.72 + 0.10 * h(3), g + 0.09 * h(4));
        let out = 0.22 * h(6);
        let v = [(g, 0.0, -0.62, 0.66f32), (g, 0.40, -1.10, 0.94), (lean, 0.86, -1.12, if eye { 0.62 } else { 1.0 }), (lean, 1.0, -0.98, if eye { 0.22 } else { 0.78 })].map(|(g, t, z, r)| (round(g, 6.55 - t * long, z - out * t), r * wide * u));
        let from = k.b.v.len();
        let tooth = |k: &mut Kit| grow(k, &v, &|_| s.d([0.0, 0.0, -1.0]), grown(6, 1, 0.52, 0.40, Dab::Own).shut(), &|_| w);
        if i == 15 { square(k, 1, tooth) } else { tooth(k) }
        // (they are brushed, but not where they come out of the gum)
        for v in &mut k.b.v[from..] {
            let t = ((6.55 - (s.q.inverse() * (v.p - s.o)).truncate().length() / u) / long).clamp(0.0, 1.0);
            let [r, g, b] = if i == 5 { [104.0, 90.0, 76.0] } else if i == 15 { [255.0; 3] } else { let n = 246.0 + 36.0 * h(5); [n * (0.62 + 0.38 * t), n * (0.50 + 0.48 * t), n * (0.36 + 0.58 * t)] };
            for (c, k) in v.c.iter_mut().zip([r, g, b]) { *c = (*c as f32 * (k / 255.0f32).min(1.0)) as u8 }
        }
    }
    // ---- and behind those, two rows of another kind, that all point one way
    for (n, r, long, thick, turn) in [(15usize, 4.75f32, 1.35f32, 0.36f32, 0.1f32), (11, 3.9, 1.10, 0.31, 0.35)] {
        for i in 0..n {
            let h = |j: i64| hash01(17 + n as u64, &[i as i64, j]);
            if !there(k, 90 + (n * 20 + i) as i64, 0.6) { continue }
            let g = (i as f32 + turn) / n as f32 * TAU + 0.14 * (h(1) - 0.5);
            let long = long * (0.70 + 0.55 * h(2));
            let from = k.b.v.len();
            grow(k, &[(round(g, r + 0.25, bed(r) + 0.25), thick * 1.15), (round(g, r - 0.35 * long, bed(r) - 0.55), thick * 0.85), (round(g, r - long, bed(r) - 0.35), thick * 0.05)].map(|(p, r)| (p, r * u)), &|_| s.d([0.0, 0.0, -1.0]), grown(4, 1, 0.9, 0.5, Dab::Own), &|_| w);
            stained(k, from, [206, 158, 88]);
        }
    }
    // ---- a fringe, thickest below; and four longer ones, to feel for a drop with
    for i in 0..26 {
        let h = |j: i64| hash01(91, &[i as i64, j]);
        let g = (i as f32 + 0.8 * h(1)) / 26.0 * TAU;
        let low = 0.5 - 0.5 * g.cos();
        if h(5) > 0.30 + 0.9 * low { continue }
        let long = 0.25 + (0.3 + 1.5 * low) * h(2);
        grow(k, &[(round(g, 7.25, -0.30), 0.26 * u), (round(g + 0.10 * (h(3) - 0.5), 7.5 + long, 0.35 + 0.8 * h(4)), 0.05 * u)], &|_| s.d([0.0, 0.0, -1.0]), grown(4, 1, 0.8, 0.6, Dab::Rubber), &|_| w);
    }
    for (i, (g, long)) in [(2.05f32, 6.6f32), (2.62, 9.4), (3.50, 7.4), (4.12, 10.6)].into_iter().enumerate() {
        let a = round(g, LIP, -0.5);
        let d = |x: f32, y: f32, z: f32| a + Vec3::new(x + g.sin() * 0.16 * -y, y, z) * u;
        grow(k, &[(a, 0.40 * u), (d(0.5, -0.12 * long, -1.3), 0.30 * u), (d(0.1, -0.60 * long, -1.0), 0.19 * u), (d(0.3, -long, -0.9 + 0.3 * i as f32), 0.10 * u)], &|_| Vec3::NEG_Z, grown(4, 3, 1.0, 0.6, Dab::Rubber), &|_| w);
        // (it has found one)
        if i % 2 == 1 { let e = d(0.3, -long, -0.9 + 0.3 * i as f32); grow(k, &[(e + Vec3::Y * 0.25 * u, 0.05 * u), (e - Vec3::Y * 0.35 * u, 0.24 * u), (e - Vec3::Y * 0.72 * u, 0.05 * u)], &|_| Vec3::NEG_Z, grown(5, 1, 1.0, 1.0, Dab::Glass), &|_| w) }
    }

    // ---- a lamp, on a stalk: a drop that is always about to fall
    let a = B::Ahoge;
    let nod = |t: f32| W::mix(B::Head, a, ((t - 0.12) * 1.8).clamp(0.0, 1.0));
    let stalk = [([1.0f32, 3.2, -4.4], 0.74f32), ([2.3, 8.6, -3.4], 0.52), ([4.2, 13.6, -5.0], 0.42), ([6.0, 15.2, -9.0], 0.34), ([6.6, 13.2, -12.4], 0.28)];
    grow(k, &stalk.map(|(p, r)| (at.p(p), r * u)), &|_| Vec3::X, grown(5, 3, 1.0, 0.6, Dab::Rubber), &nod);
    let l = at.to([6.6, 12.6, -12.6]).on(a);
    square(k, 1, |k| {
        l.lathe(k, [0.0; 3], &[(0.9, 0.30), (0.5, 0.62), (0.0, 0.66), (-0.2, 0.50)], 7, Dab::Own);
        for i in 0..3 { let g = i as f32 / 3.0 * TAU + 0.4; grow(k, &[(l.p([g.sin() * 0.6, 0.1, g.cos() * 0.6]), 0.13 * u), (l.p([g.sin() * 1.42, -1.7, g.cos() * 1.42]), 0.12 * u), (l.p([g.sin() * 0.95, -3.0, g.cos() * 0.95]), 0.12 * u), (l.p([0.0, -3.5, 0.0]), 0.13 * u)], &|q| q - l.o, grown(3, 1, 1.0, 0.6, Dab::Own), &|_| l.w) }
    });
    // (its light is in a corner of the picture, where nothing of the mouth is)
    for q in [(-0.2f32, 0.16f32), (-0.9, 0.52), (-1.7, 1.02), (-2.35, 1.10), (-2.95, 0.70), (-3.2, 0.10)].windows(2) {
        for j in 0..7 {
            let g = |j: usize| j as f32 / 7.0 * TAU;
            let p = |j: usize, (y, r): (f32, f32)| V { p: l.p([g(j).sin() * r, y, -g(j).cos() * r]), uv: Vec2::new(0.8 + j as f32 * 0.7, 0.7 - y * 1.7), w: l.w, c: WHITE };
            k.f.quad(p(j, q[0]), p(j, q[1]), p(j + 1, q[1]), p(j + 1, q[0]));
        }
    }
}

// ---------------------------------------------------------------- the rest of it

/// The line it lies along, from the breast to the end of it: how far back, how high, and how far it goes out, up and down from there.
const LINE: [[f32; 5]; 10] = [
    [-5.0, 11.0, 3.6, 2.2, 3.4], [-3.6, 11.0, 5.6, 3.2, 4.4], [-1.0, 11.2, 7.2, 4.0, 5.0], [3.0, 11.3, 8.4, 3.9, 5.2], [9.0, 11.2, 9.0, 3.7, 5.4], [14.0, 10.8, 8.6, 3.9, 5.2], [18.0, 9.4, 7.4, 4.7, 5.0],
    [22.0, 6.9, 5.7, 4.3, 4.5], [26.0, 4.4, 3.8, 3.1, 3.3], [29.0, 2.9, 2.2, 2.0, 2.1],
];
const LONG: f32 = 34.0;
fn along_line(z: f32) -> [f32; 4] {
    let i = LINE.windows(2).position(|v| z <= v[1][0]).unwrap_or(LINE.len() - 2);
    let (a, b) = (LINE[i], LINE[i + 1]);
    let t = ((z - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    [1, 2, 3, 4].map(|j| a[j] + (b[j] - a[j]) * t)
}
/// A place on its hide: how far back, and how far round from the top.
fn on_it(z: f32, g: f32) -> [f32; 3] {
    let [y, side, up, _] = along_line(z);
    [side * g.sin(), y + up * g.cos(), z]
}
/// The front of it goes with its arms, and the end of it with the belts.
fn lies(z: f32) -> W {
    if z < 6.0 { W::mix(B::Chest, B::Spine, ((z + 3.0) / 8.0).clamp(0.0, 1.0)) } else { W::mix(B::Spine, B::Pelvis, ((z - 6.0) / 5.0).clamp(0.0, 1.0)) }
}

fn trunk(k: &mut Kit) {
    let u = unit(k, HIGH);
    let c = At { o: Vec3::ZERO, u, m: 1.0, q: Quat::IDENTITY, w: W::one(B::Pelvis) };
    // ---- itself, in folds, each hung over the one behind it
    let rings: Vec<Ring> = (0..=FOLDS * 3).map(|i| {
        let z = -5.0 + LONG * i as f32 / (FOLDS * 3) as f32;
        let ([y, a, b, d], full) = (along_line(z), 1.0 + 0.07 * (hash01(29, &[(i / 3) as i64]) - 0.5));
        let x = 0.5 * (z * 0.19).sin();
        let k = if i == 0 { 1.0 } else { [0.86, 1.03, 0.98][i % 3] * full };
        ring(c.p([x, y, z]), Vec3::new(0.0, along_line(z + 0.5)[0] - along_line(z - 0.5)[0], 1.0), [a * k * u, b * k * u, d * k * u], 16, [120u8, 255, 214][i % 3])
    }).collect();
    hide(k, HIDE, &rings, &|t| lies(-5.0 + LONG * t));
    for (z, long) in [(0.4f32, 1.4f32), (18.0, 1.8), (20.2, 2.2), (22.6, 2.0), (25.0, 1.7), (27.2, 1.2)] {
        if there(k, 20 + z as i64, 0.6) { let p = on_it(z, 0.0); spur(k, &At { w: lies(z), ..c.to([p[0], p[1] - 0.1, p[2]]) }, long) }
    }
    belts(k, &c);
    // ---- seven holes to a side. One can hear them, when it is quiet
    for (i, side) in (0..7).flat_map(|i| [(i, -1.0f32), (i, 1.0)]) {
        let z = -5.0 + LONG / FOLDS as f32 * (i as f32 + 2.62);
        let (p, w) = (c.p(on_it(z, side * 1.18)), lies(z));
        let out = Vec3::new(side * 0.88, 0.46, -0.18).normalize();
        let size = [0.80f32, 0.96, 1.05, 1.05, 0.98, 0.88, 0.74][i];
        let up = (Vec3::Y - out * out.y).normalize();
        let x = up.cross(out);
        let v = [(1.75f32, 0.10f32, 0.10f32), (0.95, -0.30, 0.40), (0.0, -0.42, 0.50), (-0.95, -0.30, 0.40), (-1.75, 0.10, 0.10)].map(|(h, z, r)| (p + (up * h * size + x * side * (z + 0.05) - out * (0.05 * h * h)) * u + out * 0.30 * u, r * u));
        grow(k, &v, &|_| (out - x * side * 0.7).normalize(), grown(4, 1, 0.62, 0.30, Dab::Shell), &|_| w);
        // (something hangs out of every third of them, and has for some time)
        if (i + (side > 0.0) as usize).is_multiple_of(3) {
            let long = 1.6 + 2.0 * hash01(23, &[i as i64, side as i64]);
            grow(k, &[(p + out * 0.3 * u - up * 0.8 * size * u, 0.20 * u), (p + (out * 0.55 - Vec3::Y * (1.0 + long * 0.6)) * u, 0.12 * u), (p + (out * 0.5 - Vec3::Y * (1.0 + long)) * u, 0.24 * u), (p + (out * 0.5 - Vec3::Y * (1.5 + long)) * u, 0.04 * u)], &|_| out, grown(4, 1, 1.0, 0.8, Dab::Glass), &|_| w);
        }
    }
    well(k, &c);
    front(k, &c);
    // ---- behind, what it wipes up after itself with
    for i in 0..13 {
        let h = |j: i64| hash01(57, &[i as i64, j]) - 0.5;
        let x = (i as f32 - 6.0) * 0.36;
        let from = k.b.v.len();
        grow(k, &[(c.p([0.3 + x * 0.6, 2.9 + 0.7 * h(6), 28.4]), 0.42 * u), (c.p([0.3 + x * 1.7, 1.5 + 0.9 * h(1), 30.6]), 0.40 * u), (c.p([0.3 + x * 3.0 + h(2), 0.34, 33.0 + 3.0 * h(3)]), 0.32 * u), (c.p([0.3 + x * 3.9 + 2.6 * h(4), 0.12, 36.4 + 5.0 * h(5)]), 0.10 * u)], &|_| Vec3::Y, grown(3, 1, 1.0, 0.6, Dab::Bone), &|_| c.w);
        // (it is wrung out every evening. It does not come clean any more)
        for v in &mut k.b.v[from..] { let t = (v.p.y / (2.8 * u)).clamp(0.0, 1.0); for (j, n) in [(0usize, [92.0f32, 222.0]), (1, [84.0, 214.0]), (2, [66.0, 190.0])] { v.c[j] = (v.c[j] as f32 * (n[0] + (n[1] - n[0]) * t) / 255.0) as u8 } }
    }
    k.hub(c.p([0.3, 2.9, 28.7]), Vec3::new(0.0, 0.4, 1.0), 2.35 * u, 1.1 * u, 9, Dab::JointDark, Dab::JointDark, c.w);
    // ---- the shoulders, and the neck
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let a = k.s.arm_at(side);
        let j = Vec3::new(side * a.x, a.joint, 0.0);
        let w = W::one(B::Chest);
        grow(k, &[(c.p([side * 5.4, 12.0, 0.6]), 2.7 * u), (c.p([side * 7.6, 12.9, 0.2]), 1.9 * u), (j - Vec3::X * side * 0.9 * u, 1.35 * u)], &|_| Vec3::Y, grown(8, 2, 0.9, 0.45, Dab::Shell), &|_| w);
        k.hub(j - Vec3::X * side * 0.8 * u, Vec3::X, 1.6 * u, 0.7 * u, 10, Dab::Second, Dab::JointDark, w);
        if k.bare[1 + i] { k.socket(j - Vec3::X * side * 0.3 * u, Vec3::X * side, 1.1 * u, w) }
    }
    let (a, b) = (Vec3::new(0.0, k.s.chin + 0.2 * u, 0.5 * u), c.p([0.0, 13.2, 0.6]));
    let w = nape(B::Chest, b.y, a.y);
    k.bellows(a, b, 3.2 * u, 0.5 * u, 3, &|t| w(a.y + (b.y - a.y) * t));
    scruff(k, 2.2 * u);
}
/// What it goes on. It would rather that one did not look, and has hung something before them.
fn belts(k: &mut Kit, c: &At) {
    let u = c.u;
    for side in [-1.0f32, 1.0] {
        let [th, sh, _, toe] = B::leg(side).map(W::one);
        let x = side * 6.4;
        belt(k, x * u, &[[-6.2, 3.2, 2.4], [0.0, 3.5, 2.7], [13.44, 3.5, 2.7]].map(|q| q.map(|n| n * u)), 3.4 * u, 0.55 * u, 38, th);
        disc(k, c.p([x, 3.5, 0.0]), side, 2.55 * u, 2.8 * u, Dab::Second, 5, sh);
        disc(k, c.p([x, 3.5, 13.44]), side, 2.55 * u, 2.8 * u, Dab::JointDark, 6, toe);
        k.hub(c.p([x, 3.2, -6.2]), Vec3::X, 2.2 * u, 2.8 * u, 9, Dab::Second, Dab::JointDark, th);
        for z in [4.6f32, 8.8] { k.hub(c.p([x, 1.8, z]), Vec3::X, 1.3 * u, 2.6 * u, 7, Dab::Rubber, Dab::JointDark, th) }
        for z in [-4.0f32, 11.0] { grow(k, &[(c.p([x - side * 1.6, 3.8, z]), 0.8 * u), (c.p([side * 3.4, 8.2, z + 0.6]), 1.1 * u)], &|_| Vec3::Y, grown(5, 1, 1.0, 0.5, Dab::JointDark), &|t| blend(th, c.w, t)) }
        // a rail, and strips of whatever there was, cut by hand; so that one does not see what goes round there
        grow(k, &[(c.p([side * 7.9, 9.6, -6.0]), 0.42 * u), (c.p([side * 8.9, 9.8, 6.0]), 0.42 * u), (c.p([side * 8.2, 9.4, 17.0]), 0.42 * u)], &|_| Vec3::X * side, grown(5, 2, 1.0, 0.5, Dab::JointDark), &|_| c.w);
        let mut z = -6.0f32;
        for i in 0..13i64 {
            let h = |j: i64| hash01(67, &[i, j, side as i64]);
            let wide = 1.5 + 1.0 * h(1);
            let at = z + wide * 0.5;
            z += wide * (0.80 + 0.12 * h(2));
            // (not where the arm hangs; and one of them somebody has held on to)
            if (at + 0.2).abs() < 1.5 || (i, side) == (8, -1.0) || !there(k, 120 + i * 2 + (side > 0.0) as i64, 0.4) { continue }
            let (long, turn) = (4.2 + 2.6 * h(3), 0.5 * (h(4) - 0.5));
            let x0 = 7.9 + 1.0 * (1.0 - ((at - 6.0) / 12.0).powi(2)) + 0.35 + 0.18 * (i % 3) as f32;
            let p = |a: f32, t: f32, inn: f32| { let s = a * wide * 0.5; c.p([side * (x0 - inn + turn * s + 0.9 * t * (1.0 - 0.6 * t)), 10.0 - long * t - if t > 0.9 { 0.8 * (h(5 + a as i64) - 0.5) } else { 0.0 }, at + s + 0.5 * t * (h(9) - 0.5)]) };
            // (one is off an oilskin, and one off somebody's apron)
            let (uv, shade) = match (i, side > 0.0) { (4, true) => (k.dab(Dab::Trim), 210), (6, false) => (k.dab(Dab::Bone), 190), _ => (k.dab(Dab::Second), (110.0 + 110.0 * h(8)) as u8) };
            for (a, t) in [(-1.0f32, 0.0f32), (0.0, 0.0), (-1.0, 0.45), (0.0, 0.45)] {
                let b = if t < 0.1 { 0.45 } else { 1.0 };
                let q = |inn: f32| [p(a, t, inn), p(a, b, inn), p(a + 1.0, b, inn), p(a + 1.0, t, inn)];
                let tx = |x: f32, y: f32| uv + Vec2::new(3.4 + x * 3.0, 0.4 + y * 6.0);
                let c4 = |f: f32| { let s = (shade as f32 * f) as u8; [s, s, s, 255] };
                k.flat(q(0.0), [tx(a, t), tx(a, b), tx(a + 1.0, b), tx(a + 1.0, t)], Vec3::X * side, c.w, c4(if a < -0.5 { 1.0 } else { 0.84 }));
                k.flat(q(0.12), [tx(a, t), tx(a, b), tx(a + 1.0, b), tx(a + 1.0, t)], Vec3::NEG_X * side, c.w, c4(0.45));
            }
        }
    }
}
/// It wears the lid of the hole it lives in: so nobody sees it who only sees a drain. Under that stands what it has not finished. Somebody got an arm out of there once.
fn well(k: &mut Kit, c: &At) {
    let u = c.u;
    let d = c.to([0.4, 16.6, 9.2]).turn(-6.0, 0.0, 4.0);
    let up = d.d([0.0, 1.0, 0.0]);
    hoop(k, d.p([0.0, -1.7, 0.0]), up, 6.8 * u, 0.7 * u, 3.6 * u, 16, Dab::Second, d.w);
    hoop(k, d.p([0.0, 0.1, 0.0]), up, 7.45 * u, 1.35 * u, 0.55 * u, 16, Dab::Second, d.w);
    // it is black, and there is a skin on it, and something has turned its face up under that
    square(k, 1, |k| {
        let uv = k.dab(Dab::Own) + Vec2::splat(3.5);
        let p = |j: usize| { let (s, z) = (j as f32 / 16.0 * TAU).sin_cos(); (d.p([s * 6.1, -1.10, z * 6.1]), uv + Vec2::new(s, z) * 3.35) };
        for j in (0..16).step_by(2) { let (a, b, e) = (p(j), p(j + 1), p(j + 2)); k.flat([d.p([0.0, -1.10, 0.0]), a.0, b.0, e.0], [uv, a.1, b.1, e.1], up, d.w, WHITE) }
    });
    for (i, x) in [-4.65f32, -3.1, -1.55, 0.0, 1.55, 3.1, 4.65].into_iter().enumerate() {
        if !there(k, 40 + i as i64, 0.35) { continue }
        let long = (6.2f32 * 6.2 - x * x).sqrt();
        // (two of them have been pushed apart. That was from below as well)
        let [out, high] = [[0.0f32, 0.0], [0.0, 0.0], [0.0, 0.0], [-0.35, 0.10], [0.75, 0.55], [0.0, 0.0], [0.0, 0.0]][i];
        grow(k, &[(d.p([x, 0.05, -long]), 0.42 * u), (d.p([x + out, 0.10 + high, 0.6]), 0.42 * u), (d.p([x, 0.05, long]), 0.42 * u)], &|_| up, grown(4, 2, 0.9, 0.4, Dab::Bone), &|_| d.w);
    }
    grow(k, &[(d.p([-5.6, -0.30, 2.6]), 0.42 * u), (d.p([5.6, -0.30, 2.6]), 0.42 * u)], &|_| up, grown(4, 1, 0.8, 0.4, Dab::JointDark), &|_| d.w);
    for x in [-2.0f32, 2.0] { d.hub(k, [x, 0.35, 6.9], [1.0, 0.0, 0.0], 0.62, 1.5, 7, Dab::JointDark, Dab::Black); }
    d.arc(k, [-3.2, 0.62, -5.0], [0.3, 1.0, 0.2], 0.85, 0.26, 8, 0.0, 1.0, Dab::JointDark);
    // ---- the arm. It came up between those two, and got as far as the edge
    let a = |out: f32, by: f32, high: f32| d.p([0.72 * out - 0.69 * by, high, -0.69 * out - 0.72 * by]);
    let from = k.b.v.len();
    square(k, 2, |k| {
        grow(k, &[(a(-1.5, -1.3, -2.2), 1.15 * u), (a(0.8, -0.6, 0.0), 1.06 * u), (a(2.9, -0.2, 0.88), 0.86 * u), (a(4.6, 0.0, 1.14), 0.62 * u)], &|_| up, grown(8, 1, 0.92, 0.5, Dab::Own), &|_| d.w);
        grow(k, &[(a(4.1, 0.0, 1.10), 0.74 * u), (a(4.9, 0.0, 1.24), 0.96 * u), (a(5.9, 0.0, 1.22), 1.34 * u), (a(6.75, 0.0, 1.04), 1.42 * u), (a(7.1, 0.0, 0.94), 1.10 * u)], &|_| up, grown(8, 1, 0.44, 0.5, Dab::Own).shut(), &|_| d.w);
        for i in 0..4 {
            let b = (i as f32 - 1.5) * 0.74;
            let far = [0.0f32, 0.35, 0.25, -0.25][i];
            let v = [(a(5.9, b * 0.9, 1.24), 0.36f32), (a(6.8, b, 1.20), 0.42), (a(7.55 + 0.3 * far, b * 1.10, 1.02), 0.36), (a(8.15 + 0.2 * far, b * 1.14, 0.12), 0.29), (a(8.0, b * 1.15, -0.95 - far), 0.27), (a(7.85, b * 1.15, -1.35 - far), 0.09)].map(|(p, r)| (p, r * u));
            grow(k, &v, &|p| p - a(7.0, b, 0.2), grown(6, 1, 1.0, 0.62, Dab::Own), &|_| d.w);
        }
        grow(k, &[(a(5.0, 1.0, 1.10), 0.46 * u), (a(6.2, 1.95, 0.92), 0.38 * u), (a(7.35, 2.05, 0.74), 0.34 * u), (a(7.75, 2.0, 0.55), 0.10 * u)], &|_| up, grown(6, 1, 1.0, 0.62, Dab::Own), &|_| d.w);
    });
    stained(k, from, [226, 226, 204]);
    // (it had something round its wrist, with a number on)
    hoop(k, a(3.7, -0.05, 1.02), a(4.5, 0.0, 1.12) - a(2.9, -0.2, 0.88), 0.94 * u, 0.16 * u, 0.46 * u, 10, Dab::Trim, d.w);
    // ---- the hose, from there to its left shoulder; and what there is too much of, on a hook on the other side
    let l = k.s.arm_at(-1.0);
    let e = Vec3::new(-l.x + 0.5 * u, l.joint + 1.5 * u, 0.5 * u);
    square(k, 3, |k| { d.hub(k, [-7.2, -1.7, -0.6], [1.0, 0.0, 0.0], 1.10, 1.4, 8, Dab::Own, Dab::Own); d.hub(k, [-7.8, -1.7, -0.6], [1.0, 0.0, 0.0], 1.36, 0.5, 6, Dab::Own, Dab::Own) });
    let v = [d.p([-7.8, -1.7, -0.6]), d.p([-9.6, -1.7, -1.2]), c.p([-11.0, 15.9, 5.4]), c.p([-11.2, 16.2, 2.4]), e].map(|q| (q, 0.95 * u));
    grow(k, &v, &|_| Vec3::Y, grown(7, 3, 1.0, 0.5, Dab::Rubber), &|t| if t < 0.5 { d.w } else { W::mix(B::Pelvis, B::Chest, (t - 0.5) * 2.0) });
    if there(k, 40, 0.8) {
        let coil: Vec<(Vec3, f32)> = (0..=22).map(|i| { let g = i as f32 / 22.0 * TAU * 2.0; let r = 2.9 - 0.3 * (i / 11) as f32; (c.p([9.9 + 0.045 * i as f32, 11.0 + g.cos() * r, 11.6 + g.sin() * r]), 0.66 * u) }).collect();
        grow(k, &coil, &|_| Vec3::X, grown(5, 1, 1.0, 0.5, Dab::Shell), &|_| c.w);
        grow(k, &[(c.p([7.4, 14.2, 11.6]), 0.4 * u), (c.p([9.6, 13.6, 11.6]), 0.42 * u), (c.p([11.3, 13.7, 11.6]), 0.36 * u), (c.p([11.5, 15.0, 11.6]), 0.08 * u)], &|_| Vec3::Y, grown(4, 1, 1.0, 0.6, Dab::Bone), &|_| c.w);
    }
}
/// Before its breast hangs a notice that was over a tap once. And under that is what it takes up with whatever there is, so that it leaves the floor dry.
fn front(k: &mut Kit, c: &At) {
    let u = c.u;
    let s = At { w: W::one(B::Chest), ..c.to([0.1, 9.75, -6.3]) }.turn(5.0, 0.0, -2.0);
    s.slab(k, [0.0; 3], [8.5, 8.1, 0.30], Dab::JointDark);
    s.decal(k, [0.0, 0.0, -0.16], On::Front, 8.5, [0, 0, 44, 42]);
    for m in [-1.0f32, 1.0] {
        s.arc(k, [3.6 * m, 4.15, 0.0], [1.0, 0.0, 0.0], 0.42, 0.18, 6, 0.0, 1.0, Dab::JointDark);
        s.chain(k, &[[3.6 * m, 4.5, 0.05], [2.9 * m, 5.6, 1.6], [2.0 * m, 6.2, 3.8]], 0.95, Dab::JointDark);
    }
    let pan = [[-6.4f32, 1.75, -8.8], [-3.6, 1.62, -10.3], [0.0, 1.55, -10.9], [3.6, 1.62, -10.3], [6.4, 1.75, -8.8]];
    let fwd = |q: Vec3| Vec3::new(q.x * 0.5, 0.0, -9.0 * u);
    square(k, 3, |k| grow(k, &pan.map(|p| (c.p(p), 0.62 * u)), &fwd, grown(4, 2, 0.8, 0.5, Dab::Own).shut(), &|_| c.w));
    grow(k, &pan.map(|p| (c.p([p[0], 0.72, p[2] - 0.1]), 0.86 * u)), &fwd, grown(4, 2, 0.22, 0.6, Dab::Rubber).shut(), &|_| c.w);
    for m in [-1.0f32, 1.0] { grow(k, &[(c.p([3.0 * m, 1.8, -10.4]), 0.40 * u), (c.p([3.2 * m, 3.6, -8.4]), 0.46 * u), (c.p([2.8 * m, 7.2, -3.6]), 0.60 * u)], &|_| Vec3::X * m, grown(5, 1, 1.0, 0.5, Dab::JointDark), &|_| c.w) }
}

// ---------------------------------------------------------------- arms

fn arm(k: &mut Kit) {
    let a = k.arm();
    let (u, side) = (unit(k, HIGH), k.side());
    let [_, up, fo, ha, fi, th] = a.upper;
    let on = |o: Vec3, b: B| At::new(o, u, side, b);
    let (sh, el, wr) = (on(a.shoulder, up), on(a.elbow, fo), on(a.wrist, ha));
    k.hub(sh.o, Vec3::X, 1.15 * u, 1.8 * u, 10, Dab::Second, Dab::Black, sh.w);
    if k.made() < 0.0 {
        // ---- the left is more of the hose. It bends anywhere, and one end of it is always thirsty
        let v = [sh.p([0.3, 0.2, 0.0]), sh.p([1.2, -2.6, 0.5]), el.p([0.9, 0.6, 0.7]), el.p([0.2, -2.6, 0.3]), wr.p([0.0, 0.2, 0.0])];
        let n = 26;
        let p = |t: f32| { let x = t * 4.0; let i = (x as usize).min(3); let f = x - i as f32; let g = |j: i64| v[j.clamp(0, 4) as usize]; let (a, b, c, e) = (g(i as i64 - 1), g(i as i64), g(i as i64 + 1), g(i as i64 + 2)); ((b * 2.0) + (c - a) * f + (a * 2.0 - b * 5.0 + c * 4.0 - e) * f * f + (b * 3.0 - a - c * 3.0 + e) * f * f * f) * 0.5 };
        let line: Vec<(Vec3, f32)> = (0..=n).map(|i| { let t = i as f32 / n as f32; (p(t), (1.22 - 0.24 * t) * if i % 2 == 0 { 1.0 } else { 0.80 } * u) }).collect();
        grow(k, &line, &|_| sh.d([1.0, 0.0, -0.3]), grown(7, 1, 1.0, 0.45, Dab::Shell), &|t| if t < 0.38 { sh.w } else if t < 0.56 { blend(sh.w, el.w, (t - 0.38) / 0.18) } else if t < 0.92 { el.w } else { blend(el.w, wr.w, (t - 0.92) / 0.08) });
        k.hub(el.p([0.6, 0.0, 0.55]), Vec3::Y, 1.32 * u, 0.7 * u, 10, Dab::JointDark, Dab::JointDark, el.w);
        sucker(k, &wr);
        return;
    }
    // ---- the right it was given for serving with
    for (p, q, w, r) in [(sh, el, sh.w, 0.50f32), (el, wr, el.w, 0.42)] {
        grow(k, &[(p.p([0.0, 0.3, 0.0]), r * 1.5 * u), (p.o.lerp(q.o, 0.5) + p.d([0.35, 0.0, 0.2]) * u, r * u), (q.o, r * 1.45 * u)], &|_| p.d([1.0, 0.0, -0.3]), grown(6, 2, 1.0, 0.5, Dab::Bone), &|_| w);
        grow(k, &[(p.p([-0.5, -0.4, 0.7]), 0.26 * u), (p.o.lerp(q.o, 0.5) + p.d([-0.5, 0.0, 1.0]) * u, 0.26 * u), (q.p([-0.4, 0.4, 0.6]), 0.26 * u)], &|_| Vec3::Z, grown(4, 1, 1.0, 0.6, Dab::Shell), &|_| w);
    }
    k.hub(el.o, Vec3::X, 0.95 * u, 1.8 * u, 8, Dab::Second, Dab::JointDark, el.w);
    let fore = side * k.made();
    // a glove, white once
    let f = At { w: W::one(fi), ..wr };
    square(k, 0, |k| {
        wr.hull(k, [0.0, -0.8, 0.0], &[[0.9, 0.52, 0.62, 0.0, 0.0], [0.45, 0.46, 0.56, 0.0, 0.0], [0.0, 0.46, 0.78, 0.0, 0.0], [-0.8, 0.38, 0.98, 0.0, 0.0]], 0.46, Dab::Own);
        for i in 0..4 {
            let z = (i as f32 - 1.5) * fore;
            // (the smallest of them is held a little away from the others)
            let e = finger(k, f.to([0.0, -1.55, 0.52 * z]).turn(-(5.0 + if i == 3 { 16.0 } else { 0.0 }) * z, 0.0, 0.0), 0.31, &[(0.85, 6.0), (0.75, 14.0), (0.60, 14.0)], Dab::Own);
            // (what is in it has come through at the ends)
            let from = k.b.v.len();
            thorn(k, e.p([0.0, 0.1, 0.0]), e.p([0.0, -0.5, 0.0]), 0.24 * u, Dab::Own, e.w);
            stained(k, from, [52, 44, 38]);
        }
        finger(k, At { w: W::one(th), ..wr }.to([-0.1, -0.7, -0.7 * fore]).turn(42.0 * fore, 0.0, -6.0), 0.33, &[(0.85, 4.0), (0.7, 12.0)], Dab::Own);
        // a cuff to it, starched, with nothing much inside
        can(k, &wr.to([0.05, 1.75, 0.0]), [0.98, 0.84], [1.0, -0.95], wr.w);
        wr.hub(k, [0.80, 1.5, 0.30 * fore], [1.0, 0.0, 0.3 * fore], 0.18, 0.3, 6, Dab::JointDark, Dab::JointDark);
    });
    if there(k, 3, 0.8) { cup(k, &f, fore) }
}
/// Something round and open at both ends, one looks into it: how wide it is above and below, and from where to where it goes.
fn can(k: &mut Kit, c: &At, [r0, r1]: [f32; 2], [y0, y1]: [f32; 2], w: W) {
    let uv = k.dab(Dab::Own);
    for (inn, shade) in [(0.0f32, 255u8), (0.12, 105)] {
        for j in 0..8 {
            let p = |j: usize, y: f32, r: f32| { let (s, z) = ((j as f32 + 0.5) / 8.0 * TAU).sin_cos(); c.p([s * (r - inn), y, -z * (r - inn)]) };
            let t = Vec2::new((j % 4) as f32 * 1.6, 0.5);
            let q = [p(j, y0, r0), p(j, y1, r1), p(j + 1, y1, r1), p(j + 1, y0, r0)];
            let out = (q[0] + q[1] + q[2] + q[3]) * 0.25 - c.p([0.0, (y0 + y1) * 0.5, 0.0]);
            k.flat(q, [uv + t, uv + t + Vec2::new(0.0, 5.0), uv + t + Vec2::new(1.4, 5.0), uv + t + Vec2::new(1.4, 0.0)], if inn > 0.0 { -out } else { out }, w, [shade, shade, shade, 255]);
        }
    }
}
/// A tin cup. It hangs from the first finger by its handle, and it is rinsed every evening.
fn cup(k: &mut Kit, f: &At, fore: f32) {
    let u = f.u;
    let c = f.to([-0.9, -1.9, -2.2 * fore]).turn(-14.0, 0.0, -20.0);
    can(k, &c, [1.15, 0.97], [0.9, -1.1], f.w);
    c.hub(k, [0.0, -1.0, 0.0], [0.0, 1.0, 0.0], 0.96, 0.16, 8, Dab::Own, Dab::Black);
    let handle: Vec<(Vec3, f32)> = [[0.5f32, 1.05], [0.6, 1.9], [-0.1, 2.15], [-0.7, 1.75], [-0.7, 1.0]].iter().map(|p| (c.p([0.0, p[0], p[1] * fore]), 0.17 * u)).collect();
    grow(k, &handle, &|_| Vec3::X, grown(4, 1, 1.0, 0.7, Dab::Own), &|_| f.w);
}
/// The other mouth. There is nobody in this one.
fn sucker(k: &mut Kit, wr: &At) {
    let u = wr.u;
    let [.., fi, th] = k.arm().upper;
    wr.lathe(k, [0.0; 3], &[(0.5, 1.05), (-0.2, 1.30), (-0.5, 1.10)], 10, Dab::JointDark);
    square(k, 0, |k| wr.lathe(k, [0.0; 3], &[(-0.5, 1.0), (-1.3, 1.45), (-2.0, 1.75)], 10, Dab::Own));
    wr.hub(k, [0.0, -1.98, 0.0], [0.0, 1.0, 0.0], 1.45, 0.2, 10, Dab::Black, Dab::Black);
    for i in 0..11 {
        let g = i as f32 / 11.0 * TAU;
        let (x, z) = (g.sin(), g.cos());
        // (what is on the outer side of it closes, and what is before it as well; the rest stays where it is and is closed on)
        let w = W::one(if x > 0.25 { fi } else if z.abs() > 0.8 { th } else { B::arm(k.side())[3] });
        let s = At { w, ..*wr };
        let long = 1.4 + 0.8 * hash01(31, &[i, 1]);
        grow(k, &[(s.p([x * 1.50, -1.70, z * 1.50]), 0.34 * u), (s.p([x * 1.92, -2.6, z * 1.92]), 0.27 * u), (s.p([x * 1.70, -2.2 - 0.55 * long, z * 1.70]), 0.20 * u), (s.p([x * 0.95, -2.0 - long, z * 0.95]), 0.03 * u)], &|q| q - s.p([0.0, -2.0, 0.0]), grown(4, 1, 0.8, 0.5, Dab::Bone), &|_| s.w);
    }
}

// ---------------------------------------------------------------- paint

/// A point of the hide. It is marbled like an eel's, pale underneath, and never dry: `a` is how far round it is, 0 and 1 underneath and a half along the back, and `fold` where in a fold, 0 in the depth of it.
fn eel(q: &Coat, a: f32, x: i32, y: i32, fold: i32) -> Ink {
    let n = |w: f32, h: f32, k: u64| tile_value(q.seed ^ k, x as f32 / w, y as f32 / h, 64);
    let back = 1.0 - (a - 0.5).abs() * 2.0;
    let vein = |w: f32, h: f32, k: u64| (n(w, h, k) * 0.72 + n(w * 0.38, h * 0.42, k + 1) * 0.28 - 0.5).abs();
    let own = q.t.shell;
    // (dark along the back, and a net over all of it, as over whatever has lain long in water)
    let mut c = own.scale(1.12 - 0.34 * back).mix(Rgb::hex(0x8A8876), 0.16 * n(11.0, 7.0, 0x55));
    let fine = hash01(q.seed ^ 0x57, &[x as i64, y as i64]);
    if vein(10.0, 6.0, 0x51) < 0.024 { c = c.scale(0.55) } else if vein(5.4, 3.4, 0x61) < 0.018 { c = c.scale(0.74) } else if fine < 0.05 { c = c.mix(Rgb::hex(0xA8A48C), 0.22) } else if fine > 0.94 { c = c.scale(0.80) }
    c = c.mix(Rgb::hex(0x8E8A78), ((0.34 - back) * 3.4).clamp(0.0, 0.62));
    // (the light of whatever hangs over it lies along every fold, in pieces)
    if fold == 1 && (0.50..0.97).contains(&back) && hash01(q.seed ^ 0x54, &[x as i64 / 2, y as i64]) > 0.86 - 0.5 * (n(9.0, 5.0, 0x56) - 0.5) { return Ink::new(c.mix(Rgb::hex(0xD4DCC4), 0.55), Stuff::Rubber).lit(1.0) }
    Ink::new(c, Stuff::Rubber).lit(match fold { 0 => -2.4, 1 => 1.1, 2 => 0.2, _ => -0.8 })
}

pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    if seat.leg() { return crate::droid::misc::stock_paint(c, q, seat) }
    let seed = q.seed;
    let glove = q.l.seat == Seat::ArmR;
    // (gum: it is nearly black, and it is always wet)
    let gum = |x: i32, y: i32| ink(if patch(seed, x, y, 4.0, 0.45) { 0x321E20 } else { 0x4A2C2C }, Stuff::Enamel).lit(if (x + y * 2) % 7 == 0 { 1.8 } else { 0.0 });
    let linen = |x: i32, y: i32| { let c = Rgb::hex(0xBDB6A2); Ink::new(if patch(seed, x, y, 5.0, 0.46) { c.mix(Rgb::hex(0x5A4A34), 0.40) } else { c }, Stuff::Cloth).lit(if x % 5 == 0 { -0.8 } else { 0.0 }) };
    let cloth = |n: usize, x: i32, y: i32| Some(match (seat, n) {
        (Seat::ArmL | Seat::ArmR, _) if glove => linen(x, y),
        (_, 0) => gum(x, y),
        // what it drinks. Far down in it is something paler, that has two dark places, and one under those
        (Seat::Torso, 1) => {
            let (dx, dy) = (x as f32 - 4.9, y as f32 - 8.0);
            let pale = 1.0 - (dx / 3.7).hypot(dy / 5.0);
            let dark = (dx.abs() - 1.5).hypot(dy - 1.3) < 0.8 || dx.hypot((dy + 2.4) * 0.8) < 1.0;
            let film = tile_value(seed, x as f32 / 5.0, y as f32 / 2.4, 64);
            ink(if pale > 0.0 { if dark { 0x0A0C08 } else if pale < 0.30 { 0x2C3226 } else { 0x4C5442 } } else if film > 0.66 { 0x1A2322 } else if film > 0.58 { 0x211B26 } else { 0x0E110C }, Stuff::Rubber).lit(if (x + 2 * y) % 13 == 0 && pale < 0.0 { 2.4 } else { 0.0 })
        }
        (Seat::Torso, 2) => ink(0xCFC8B6, Stuff::Porcelain),
        _ => ink(0x86703A, Stuff::Metal).lit(1.0 - y as f32 * 0.14),
    });
    let own = match seat { Seat::Head => (0xD6CBAC, Stuff::Porcelain), Seat::Torso => (0x3A3426, Stuff::Plastic), _ => (0x9A9E98, Stuff::Metal) };
    coat(c, q, seat, Stuff::Enamel, own, &|_, _| ink(0x2E3630, Stuff::Enamel), &|x, y| if seat == Seat::Torso { notice(q, x, y) } else { None }, &cloth);
    match seat {
        Seat::Head => plot(c, q, NAPE, 0.4, &|o| Some(eel(q, (o.gx as f32 + 0.5) / 104.0, o.gx, o.py + 60, if o.py < 13 { 2 } else { (o.py + 1) % 2 }))),
        Seat::Torso => plot(c, q, HIDE, 0.5, &|o| Some(flank(q, o.gx, o.py))),
        _ => {}
    }
}
/// The hide of the trunk: what has run down from the holes in it, and where it has been mended.
fn flank(q: &Coat, x: i32, y: i32) -> Ink {
    let a = (x as f32 + 0.5) / 136.0;
    let (n, fold) = (y / 4, y % 4);
    // ---- a tube once had a hole in it, and so had this. On their left, over three folds
    let (px, py) = (x - 92, y - 33);
    if (0..17).contains(&px) && (0..10).contains(&py) && !((px == 0 || px == 16) && (py == 0 || py == 9)) {
        let edge = px == 0 || px == 16 || py == 0 || py == 9;
        return if edge { ink(0x7E4630, Stuff::Rubber) } else { ink(if patch(q.seed, x, y, 4.0, 0.36) { 0x44241E } else { 0x5C3028 }, Stuff::Rubber).lit(if fold == 0 { -1.4 } else { 0.0 }) };
    }
    // ---- seven to a side: what one looks into, and what has run down from there
    if (2..9).contains(&n) {
        let side = a > 0.5;
        let from = (x as f32 + 0.5 - if side { 94.0 } else { 42.0 }) * if side { 1.0 } else { -1.0 };
        let size = [0.80f32, 0.96, 1.05, 1.05, 0.98, 0.88, 0.74][n as usize - 2];
        if (1..3).contains(&fold) && from.abs() < 4.6 * size { return ink(0x060605, Stuff::Rubber) }
        let long = 5.0 + 22.0 * hash01(q.seed ^ 0x9C, &[n as i64, side as i64]);
        if fold > 0 && (4.0..long).contains(&from) && (fold == 2 || from < long * 0.55) { return ink(if fold == 2 { 0x454E30 } else { 0x17190F }, Stuff::Rubber).lit(if fold == 2 && x % 4 == 0 { 2.2 } else { 0.0 }) }
    }
    eel(q, a, x, y, fold)
}
/// The notice from over the tap.
fn notice(q: &Coat, x: i32, y: i32) -> Option<Ink> {
    if !(0..44).contains(&x) || !(0..42).contains(&y) { return None }
    let e = x.min(43 - x).min(y).min(41 - y);
    // (chipped where it was knocked, and eaten from below, where it has stood in it)
    let bite = tile_value(q.seed ^ 0xB17E, x as f32 / 4.0, y as f32 / 4.0, 64) * 0.75 + 0.25 * tile_value(q.seed ^ 0xB17F, x as f32 / 1.5, y as f32 / 1.5, 64);
    let wet = ((y - 27) as f32 / 14.0).clamp(0.0, 1.0);
    if bite < 0.33 + 0.16 * wet - 0.045 * e.min(5) as f32 { return Some(ink(if bite < 0.22 { 0x2A201A } else { 0x5A3420 }, Stuff::Metal)) }
    let hole = [(5, 4), (38, 4), (5, 37), (38, 37)].iter().any(|p| (x - p.0).abs().max((y - p.1).abs()) < 2);
    if hole { return Some(ink(0x5A3420, Stuff::Metal)) }
    let rows = [("NOT", 9), ("DRINKING", 18), ("WATER", 27)];
    let says = rows.iter().any(|(s, top)| shell::written(s, x - 22 + shell::long(s) / 2, y - top));
    let line = e == 2;
    let c = Rgb::hex(0xA6A894).mix(Rgb::hex(0x5E4E32), (0.12 + 0.62 * wet + 0.60 * (tile_value(q.seed ^ 0x57, x as f32 / 2.0, y as f32 / 14.0, 64) - 0.45)).clamp(0.0, 0.7));
    Some(Ink::new(if says || line { Rgb::hex(0x1E2A30).mix(c, 0.12) } else { c }, Stuff::Enamel).lit(if says || line { 0.0 } else { 0.6 }))
}

// ---------------------------------------------------------------- who is in it

/// What there is in the end of a pipe. All round, what the teeth stand in; then a hole, that opens and closes a little; and at the bottom of that is he. He is not lit by anything but his own lamp,
/// which hangs outside. When he is bored he is far down. When he is pleased he comes up, and when he is very pleased there is hardly room for all of it. When something is new to him he puts
/// one eye to the hole.
pub fn face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let mut c = dark(m, 0x100C0C);
    let glow = m.tints().glow;
    let n = |x: f32, y: f32, k: u64| tile_value(m.seed ^ k, x + 40.0, y + 40.0, 64);
    let lid = (l.lid[0] + l.lid[1]) * 0.5;
    let (glad, sorry, ire) = (l.smile.max(0.0), (-l.smile).max(0.0), ((l.slant[0] + l.slant[1]) * 0.5).max(0.0));
    // (eyes that are wide open may be so for two reasons. It is the brows that say which)
    let woe = (l.slant[0] + l.slant[1]) < -0.4 || l.smile < -0.08;
    let fear = if woe { l.fear } else { 0.0 };
    let keen = if woe { 0.0 } else { ((lid - 1.04) * 9.0).clamp(0.0, 1.0) * (1.0 - glad).max(0.0) };
    let idle = ((0.92 - lid) * 6.0).clamp(0.0, 1.0) * (1.0 - 2.2 * glad.max(sorry).max(ire)).clamp(0.0, 1.0) * if l.on { 1.0 } else { 0.0 };
    // (he does not open them all the way for just anybody)
    let l = Look { lid: l.lid.map(|v| if woe { v } else { v * (0.80 + 0.20 * keen) }), ..l };
    // ---- how near he is, and where. An eye of his is at (5.9, -3.7) from between them
    let size = 0.90 + 0.36 * glad.powf(1.3) - 0.27 * idle - 0.36 * fear + 0.14 * ire;
    let shake = if fear > 0.0 { (l.clock * 23.0).sin() * 0.7 } else { 0.0 };
    let size = size + (2.9 - size) * keen;
    let (cx, cy) = (l.gaze[0] * 1.4 * (1.0 - keen) + 5.9 * size * keen + shake + 3.0 * idle * (l.clock * 0.31).sin(), (0.4 + 1.6 * idle - 1.4 * glad) * (1.0 - keen) + 3.7 * size * keen);
    let near = ((size - 0.42) / 0.80).clamp(0.10, 1.0);
    // ---- how wide the hole stands
    let hole = 16.4 + 1.8 * glad + 1.0 * l.open + 1.2 * keen - 6.4 * fear - 2.0 * ire - 1.4 * idle + 0.45 * (l.clock * 1.2).sin();
    let drowned = if fear + ire + l.pain > 0.25 { 0.0 } else { ((sorry - 0.30) * 1.5).clamp(0.0, 1.0).max(l.tears * 0.9) };
    let courtesy = if sorry > 0.12 || fear > 0.0 { l.smile } else { 0.34 + 0.66 * l.smile };
    let half = 5.4 + 4.6 * glad + 1.4 * l.wide.max(0.0) + 1.6 * l.teeth - 1.4 * fear;
    let tall = 0.55 + 3.2 * l.open + 1.9 * l.teeth + 3.1 * glad * glad;
    for (x, y) in (0..FACE).flat_map(|y| (0..FACE).map(move |x| (x, y))) {
        let (dx, dy) = (x as f32 + 0.5 - 26.0, y as f32 + 0.5 - 26.0);
        let (r, g) = (dx.hypot(dy), dy.atan2(dx));
        // ---- round the hole: what they stand in, in folds that all go in, and a last row of them, small, that goes with it
        let s = (g / TAU * 17.0 + 0.3).rem_euclid(1.0);
        let thorn = (3.0 + 1.6 * ire + 1.0 * fear) * (1.0 - (2.0 * s - 1.0).abs() * 1.25).max(0.0);
        if r > hole - thorn {
            let t = ((r - hole) / (26.0 - hole).max(2.0)).clamp(0.0, 1.0);
            let fold = (g * 19.0 + 2.4 * n(dx / 6.0, dy / 6.0, 0x31)).sin();
            let col = if r < hole { Rgb::hex(0xA6843E).scale(0.50 + 0.55 * (r - hole + thorn) / thorn.max(0.5) * if s < 0.5 { 1.0 } else { 0.62 }) } else {
                let c = Rgb::hex(0x120A0B).lerp(Rgb::hex(0x5A3432), (0.10 + 0.72 * t + 0.20 * fold).clamp(0.0, 1.0));
                if fold > 0.80 && n(dx / 2.4, dy / 2.4, 0x32) > 0.60 { c.lerp(Rgb::hex(0xDCD4C4), 0.50) } else { c }
            };
            c.set(x, y, if l.on { col } else { col.scale(0.6) });
            continue;
        }
        if !l.on {
            // (it has gone down, and there is only water)
            let col = if (y - 24 - ((x / 5) % 2)).abs() < 1 { Rgb::hex(0x3A4036) } else { Rgb::hex(0x060706) };
            c.set(x, y, col);
            continue;
        }
        // ---- what stands in there when he is sad. It is not clear how much of that is his own
        let level = 14.5 - 15.5 * drowned + 0.8 * (dx * 0.6 + l.clock * 2.6).sin();
        let under = drowned > 0.02 && dy > level;
        let wave = if under { 0.9 * (dy * 1.3 + l.clock * 3.0).sin() } else { 0.0 };
        let (px, py) = ((dx - cx + wave) / size, (dy - cy) / size);
        // ---- he
        let side = if px < 0.0 { 0usize } else { 1 };
        let oval = (px / 13.4).hypot((py - 1.5) / 17.5);
        let g = |x: f32, y: f32, w: f32| (-(x * x + y * y) / w).exp();
        let form = 0.60 - 0.42 * oval * oval - 0.012 * py + 0.26 * g(px, 0.0, 2.2) * ((py + 5.0) * 0.4).clamp(0.0, 1.0) * ((6.0 - py) * 0.8).clamp(0.0, 1.0) + 0.20 * g(px.abs() - 6.6, py - 3.4, 9.0) - 0.40 * g(px.abs() - 5.6, py + 3.7, 16.0) - 0.24 * g(px, py - 6.2, 3.0)
            - 0.16 * g(px.abs() - half - 1.0, py - 7.4, 4.0) + 0.10 * g(px, py - 13.0, 8.0);
        // (sixty years of it: his skin has gone as the tips of one's fingers do)
        let pruned = (py * 2.0 + 7.0 * n(px / 4.0, py / 6.0, 0x33) + 0.06 * px * px * if py < 0.0 { 1.0 } else { -1.0 }).sin();
        let mut lum = (form + if pruned > 0.60 { -0.10 } else if pruned < -0.8 { 0.05 } else { 0.0 } + 0.05 * (n(px / 1.3, py / 1.3, 0x35) - 0.5)).max(0.0);
        if oval > 1.0 { lum = 0.0 }
        let mut col = Rgb::hex(0x9CA48C).scale((lum * (0.16 + 0.74 * near)).clamp(0.03, 1.0));
        // ---- his eyes. They look up, always, and there is white under them
        let (ex, ey) = (px - if side == 0 { -5.9 } else { 5.9 }, py + 3.7);
        if (ex / 5.0).hypot(ey / 3.9) < 1.0 {
            match if l.gone(m) == side as i32 { None } else { slit(&l, side, ex / 4.7, ey / 3.5, 2.0) } {
                Some(d) => {
                    let (ix, iy) = (ex - l.gaze[0] * 1.5 * (1.0 - 0.7 * keen), ey + 0.55 + l.gaze[1] * 1.1 * (1.0 - 0.7 * keen));
                    let e = ix.hypot(iy);
                    let pupil = 0.75 + 0.85 * (st.pupil[0] + st.pupil[1]) * 0.5 - 0.35 * fear + 0.2 * keen;
                    let shade = 0.42 + 0.58 * near;
                    col = if d < 0.05 { Rgb::hex(0x140E0C) }
                        else if (ix + 0.75).hypot(iy + 0.85) < 0.55 { Rgb::hex(0xFFFFF4) }
                        else if e < pupil { Rgb::hex(0x040404) }
                        else if e < 2.25 { let spoke = ((iy.atan2(ix) * 9.0).sin() > 0.3) as i32 as f32; glow.lerp(Rgb::hex(0x46543A), (0.62 - 0.42 * (e - pupil) + 0.18 * spoke).clamp(0.05, 0.8)) }
                        else if e < 2.55 { Rgb::hex(0x20260F) }
                        else { let vein = (n(ex * 1.7, ey * 1.2, 0x34) - 0.5).abs() < 0.035 && ex.abs() > 2.2; Rgb::hex(if vein { 0x8E5444 } else { 0xB4B49E }).scale(shade * (0.52 + 0.75 * d)) };
                }
                None => { let crease = (ey - 1.5 - 0.10 * ex * ex * -0.4).abs() < 0.42 && lid < 0.4; col = Rgb::hex(0x8E9480).scale((0.30 + 0.05 * (3.0 - ey)) * (0.20 + 0.80 * near) * if crease { 0.25 } else { 1.0 }) }
            }
        }
        // ---- and his own mouth, which is quite small, until it is not
        let u = px / half;
        if u.abs() < 1.0 && py > 3.0 {
            let mid = 8.4 - courtesy * u.abs().powf(2.2) * (3.0 + 1.6 * glad) + 0.9 * glad + 0.5 * courtesy;
            let t = tall * (1.0 - u.abs().powf(2.6)).max(0.0).powf(0.55);
            let v = py - mid;
            if v.abs() < t {
                let edge = t - v.abs();
                let long = (1.5 + 1.3 * glad + 0.9 * l.teeth).min(t * if l.open > 0.25 { 0.72 } else { 1.0 });
                let pitch = (2.5 * size).round().max(3.0);
                let gap = (dx - cx + if v < 0.0 { 0.0 } else { pitch * 0.5 }).rem_euclid(pitch) < 1.0;
                col = if t > 0.9 && edge < long { Rgb::hex(if gap { 0x5E5236 } else { 0xDCD3B0 }).scale((0.40 + 0.60 * near) * if edge < 0.45 { 0.55 } else { 1.0 } * (1.0 - 0.30 * u.abs())) } else { Rgb::hex(0x0C0706) };
            } else if v.abs() < t + 0.75 { col = col.scale(0.45) }
        }
        if under { col = col.lerp(Rgb::hex(0x1A2416), 0.45).scale(0.80) }
        if drowned > 0.02 && (dy - level).abs() < 0.6 { col = Rgb::hex(0xA8B692) }
        // (it is dark round him, and darkest under the edge)
        let rim = ((hole - r) * 0.22).clamp(0.30, 1.0);
        light(&mut c, x, y, col.scale(rim), Rgb::hex(0x0A0B08), 0.36 + 0.64 * l.power);
    }
    if l.on {
        // ---- it drips. He likes to watch that
        let top = 26.0 - hole;
        let q = (l.clock * 0.29).fract();
        let (dx, dy) = (30, (top + (q.powi(3) * (2.0 * hole - 4.0))) as i32);
        if lid > 0.2 && fear < 0.1 && dy > 2 { for (x, y) in [(0, 0), (0, 1), (1, 1), (0, 2), (1, 2)] { c.over(dx + x, dy + y, Rgb::hex(0xE4F0DC), 0.75) } }
        if drowned > 0.3 {
            for i in 0..4 {
                let q = (l.clock * 0.45 + i as f32 * 0.29).fract();
                let (bx, by) = (26.0 + 3.0 * ((i * 7) as f32).sin() + (q * 9.0 + i as f32).sin(), 40.0 - q * (38.0 - 12.0 + 13.0 * drowned));
                if by - 26.0 > 15.5 - 15.5 * drowned { c.over(bx as i32, by as i32, Rgb::hex(0xC8D8AC), 0.85) }
            }
        }
    }
    // (what comes off a thing with the years comes off the outside of it. He is not on the outside: only it has got murky where he is)
    let within = c.clone();
    visage::wear(&mut c, m, st, false);
    let murk = ((l.age - 1.6) * 0.16).clamp(0.0, 0.42);
    for (x, y) in (0..FACE).flat_map(|y| (0..FACE).map(move |x| (x, y))).filter(|(x, y)| (*x as f32 - 25.5).hypot(*y as f32 - 25.5) < hole - 1.0) {
        c.put(x, y, within.get(x, y));
        if n(x as f32 / 7.0, y as f32 / 3.0, 0x3B) < 0.30 + murk { c.over(x, y, Rgb::hex(0x2A2C1C), murk) }
    }
    // ---- the lamp: it burns up when there is something to look at, and hardly at all when there is something to be afraid of
    let k = if l.on { l.power * (0.80 + 0.20 * glad - 0.45 * fear + 0.06 * (l.clock * 5.0).sin()) } else { 0.0 };
    for (x, y) in (0..7).flat_map(|y| (0..7).map(move |x| (x, y))) { light(&mut c, x, y, glow.lerp(Rgb::hex(0xFFFFE8), if (3..6).contains(&y) { 0.6 } else { 0.15 }), Rgb::hex(0x3A4030), k) }
    c
}
