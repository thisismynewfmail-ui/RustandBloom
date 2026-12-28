//! Rake, who goes over the heap by hand.
//!
//! She was a harrow, and was left out. What she turns up she looks at, and what she likes she keeps, and it is always the
//! same thing that she likes. She has found something to do for each of them. There is a pair on a string who did not know
//! each other before; there is one that points, and one that waves; one holds the lamp for her; and those that she keeps
//! inside have taken hold of her ribs. The rest are in the sack. The one that she is fondest of lies against her cheek,
//! where it was put, and she leans on it.

use super::snips::{bent, handled, horn, leaf, seen, shoot, tint};
use crate::body::face::{FaceState, FACE};
use crate::body::mesh::{V, W, WHITE};
use crate::body::paint::Part;
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::droid::book::Mould;
use crate::droid::kit::*;
use crate::droid::shell::{self, Coat, Ink, Stuff};
use crate::droid::visage::{self, Mask};
use crate::droid::yard::*;
use crate::droid::Seat;
use crate::noise::tile_value;
use crate::rng::hash01;
use glam::{Mat3, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Bent, and all of it behind her head; and arms that reach the ground without her having to bend for it.
pub static MOULD: Mould = Mould {
    torso: &[[0.0, 5.0, 2.6, 4.6], [2.0, 6.3, 3.2, 6.0], [5.0, 6.7, 3.8, 6.2], [8.0, 5.9, 3.5, 5.2], [10.5, 4.3, 2.9, 3.8], [12.5, 3.9, 2.8, 3.2], [15.0, 4.9, 3.1, 3.5], [17.5, 4.7, 3.0, 3.4], [20.0, 3.6, 2.6, 2.8]],
    arm: &[[0.0, 1.7, 1.9], [3.0, 1.7, 1.9], [8.4, 1.3, 1.45], [9.5, 1.2, 1.3], [11.0, 1.4, 1.5], [14.0, 1.35, 1.45], [19.0, 1.0, 1.1], [20.0, 0.95, 1.05]],
    leg: &[[0.0, 2.3, 2.4, 2.5, 3.3], [2.0, 2.4, 2.6, 2.7, 3.3], [6.0, 2.2, 2.4, 2.4, 3.3], [11.0, 1.7, 1.9, 1.9, 3.3], [12.5, 1.5, 1.5, 1.5, 3.3], [15.0, 1.8, 1.8, 2.0, 3.3], [19.0, 1.8, 1.7, 1.9, 3.3], [24.0, 1.3, 1.3, 1.3, 3.3], [26.0, 1.3, 1.3, 1.3, 3.3]],
    head: [8.2, 9.6, 7.8], shoulder: 40.6, hip: 20.8, crotch: 19.2, knee: 11.2, ankle: 2.6, joint: 2.8, elbow: 15.4, wrist: 28.4, hand: 5.4, reach: 9.2, foot: [8.0, 4.6], neck: 2.0,
};

/// A hand that is nobody's now: from the wrist down, its palm turned in, `m` the side its thumb is on. How far each finger
/// of it is shut, 0 .. 1, from the first to the little one; and what it was cut from.
fn paw(k: &mut Kit, s: &At, g: f32, shut: [f32; 4], col: [u8; 3]) {
    let (n, w) = (k.b.v.len(), s.w);
    let u = g * s.u;
    let p = |x: f32, y: f32, z: f32| s.p([x * g, y * g, z * g]);
    let lie = (s.d([0.0, 0.0, 1.0]), 1.0);
    square(k, 0, |k| {
        k.b.cut(p(0.0, -0.95, 0.0), Vec3::new(0.84, 1.9, 1.18) * u, s.q, Vec2::new(0.86, 1.72), k.dab(Dab::Own), WHITE, &|_| w);
        for (i, c) in shut.into_iter().enumerate() {
            let z = -0.75 + 0.5 * i as f32;
            let mut at = p(0.0, -1.80 - [0.0f32, 0.08, 0.05, -0.08][i], z);
            let mut v = vec![at];
            let mut a = -0.08;
            for (long, bend) in [(1.12f32, 1.15f32), (0.82, 1.25), (0.62, 0.85)] {
                a -= 0.08 + bend * c;
                at += s.d([a.sin(), -a.cos(), z * 0.06]) * long * [0.98, 1.12, 1.04, 0.80][i] * u;
                v.push(at);
            }
            shoot(k, &v, &[0.33, 0.31, 0.27, 0.16].map(|r| r * u), (4, 1), lie, Dab::Own, &move |_| w);
        }
        let c = shut[0].min(0.8);
        shoot(k, &[p(-0.10, -0.40, -0.42), p(-0.42, -1.25, -1.18), p(-0.70 - 0.55 * c, -2.10, -1.55 + 0.55 * c)], &[0.42 * u, 0.33 * u, 0.17 * u], (4, 1), lie, Dab::Own, &move |_| w);
    });
    tint(k, n, col);
    // (where it came away)
    k.cone(p(0.0, 0.55, 0.0), p(0.0, -0.1, 0.0), 0.30 * u, 0.46 * u, 5, Dab::JointDark, Dab::Black, w);
}
/// And a ring on the third finger of it, that nobody has taken off.
fn ringed(k: &mut Kit, s: &At, g: f32, shut: f32) {
    let a = -0.16 - 1.15 * shut;
    let c = s.p([0.52 * a.sin() * g, (-1.85 - 0.52 * a.cos()) * g, 0.25 * g]);
    let (n, w) = (k.b.v.len(), s.w);
    square(k, 0, |k| k.hub(c, s.d([a.sin(), -a.cos(), 0.0]), 0.42 * g * s.u, 0.26 * g * s.u, 6, Dab::Own, Dab::Own, w));
    tint(k, n, [206, 158, 70]);
}
/// Four fingers of one that one does not see the rest of. It has hold of a bar, and it has hold of it from the inside. When
/// she turns her head they shift.
fn grip(k: &mut Kit, bar: &[Vec3], t: f32, g: f32, col: [u8; 3]) {
    let (o, z) = (bent(bar, t), (bent(bar, t + 0.1) - bent(bar, t - 0.1)).normalize_or(Vec3::Z));
    let x = (Vec3::new(o.x, 0.0, o.z) - z * z.dot(Vec3::new(o.x, 0.0, o.z))).normalize_or(Vec3::X);
    let (y, z) = if z.cross(x).y < 0.0 { (x.cross(z), -z) } else { (z.cross(x), z) };
    let (n, u) = (k.b.v.len(), g * k.k);
    let p = |a: f32, b: f32, c: f32| o + (x * a + y * b + z * c) * u;
    square(k, 0, |k| for i in 0..4 {
        let (c, l) = ((i as f32 - 1.5) * 0.56, [0.8f32, 1.1, 1.0, 0.7][i]);
        shoot(k, &[p(-1.3, 0.35, c * 0.85), p(0.12, 0.98, c), p(0.86, 0.16, c), p(0.66, -0.95 * l, c * 1.04)], &[0.33 * u, 0.33 * u, 0.29 * u, 0.16 * u], (4, 1), (z, 1.0), Dab::Own, &|t| W::mix(B::Chest, B::Head, 0.12 * t));
    });
    tint(k, n, col);
}
/// What goes on whatever hangs near a floor like that one: darker toward its lower end, from the one height to the other.
fn soil(k: &mut Kit, since: usize, [hi, lo]: [f32; 2], c: [u8; 3]) {
    for v in &mut k.b.v[since..] {
        let t = ((hi - v.p.y) / (hi - lo)).clamp(0.0, 1.0);
        for (a, b) in v.c.iter_mut().zip(c) { *a = (*a as f32 * (1.0 - (1.0 - b as f32 / 255.0) * t)) as u8 }
    }
}
/// Whose they may have been.
const SKINS: [[u8; 3]; 7] = [[240, 232, 218], [198, 160, 128], [98, 108, 124], [184, 146, 74], [148, 160, 150], [66, 60, 62], [148, 82, 68]];

pub fn part(k: &mut Kit) {
    let from = k.b.v.len();
    match k.seat {
        Seat::Head => head(k),
        Seat::Torso => trunk(k),
        Seat::ArmL | Seat::ArmR => arm_of(k),
        Seat::LegL | Seat::LegR => leg_of(k),
    }
    handled(k, from, 0.42);
}

/// How a spade is bent. A row of it, from the top down to the point: how high it is, how far it is from the middle to the
/// edge, and how far it stands out at the edge, halfway in, and in the middle.
const SPADE: [(f32, f32, [f32; 3]); 7] = [(10.6, 3.7, [-4.6, -4.9, -5.6]), (8.8, 4.4, [-4.2, -4.9, -5.9]), (6.7, 4.6, [-4.0, -4.9, -6.0]), (4.5, 4.4, [-4.1, -5.1, -5.8]), (2.2, 3.8, [-4.5, -5.4, -5.9]), (0.0, 2.5, [-5.2, -5.9, -6.3]), (-1.9, 0.7, [-6.5, -6.8, -7.0])];

fn head(k: &mut Kit) {
    let base = head_at(k);
    neck_end(k, 2.6);
    let w = base.w;
    // ---- it is carried well out in front of her, and low, on three joints of what had been a drag chain
    let h = base.to([0.0, -1.2, -3.4]);
    for (y, z, r) in [(0.4f32, -0.6f32, 1.9f32), (1.3, -1.9, 1.7), (2.3, -3.2, 1.9)] { base.hub(k, [0.0, y, z + 1.0], [0.0, 0.5, -1.0], r, 1.1, 8, Dab::Rust, Dab::Black) }
    h.hull(k, [0.0, 0.0, 0.4], &[[10.6, 2.2, 2.0, 0.0, 0.2], [9.2, 3.8, 3.0, 0.0, 0.2], [5.0, 4.1, 3.2, 0.0, 0.2], [1.4, 3.0, 2.8, 0.0, 0.0], [0.4, 2.2, 2.2, 0.0, 0.0]], 0.44, Dab::ShellDark);
    // ---- a spade for a face
    let n = FACE as f32;
    let at = |i: usize, j: usize, back: f32| {
        let ((y, x, z), q) = (SPADE[i], 1.0 - j as f32 * 0.25);
        let e = q.abs();
        let z = if e > 0.5 { z[1] + (z[0] - z[1]) * (e * 2.0 - 1.0) } else { z[2] + (z[1] - z[2]) * e * 2.0 };
        // (the eyes were beaten into it before they were punched through)
        let dent = [[0.0; 5], [0.0, -0.2, -0.35, -0.1, 0.0], [0.0, 0.45, 1.0, 0.45, 0.0], [0.0, -0.25, -0.15, 0.0, 0.0], [0.0, 0.1, 0.0, -0.3, -0.35], [0.0; 5], [0.0; 5]][i][4 - (e * 4.0) as usize];
        (h.p([x * q, y, z + dent + back]), Vec2::new(((4.7 - x * q) / 9.4).clamp(0.01, 0.99) * n, ((10.7 - y) / 12.7).clamp(0.01, 0.99) * n))
    };
    let v = |i: usize, j: usize| { let (p, uv) = at(i, j, 0.0); V { p, uv, w, c: WHITE } };
    for i in 0..6 { for j in 0..8 { k.f.quad(v(i, j), v(i + 1, j), v(i + 1, j + 1), v(i, j + 1)) } }
    let rows: Vec<Vec<Vec3>> = (0..7).map(|i| [8, 6, 4, 2, 0].map(|j| at(i, j, 0.8).0).to_vec()).collect();
    leaf(k, &rows, 0.2 * h.u, [Dab::ShellDark, Dab::Black], None, &|_| w);
    let edge: Vec<Vec3> = (0..7).map(|i| at(i, 0, 0.12).0).chain((0..7).rev().map(|i| at(i, 8, 0.12).0)).collect();
    horn(k, &edge, &[0.32 * h.u; 14], (4, 1), (Vec3::Z, 1.0), Dab::Joint, &move |_| w);
    // ---- a kerchief over it, tied under what she has for a chin. It was somebody's best
    let n0 = k.b.v.len();
    let hood: Vec<Vec<Vec3>> = [(-7.0f32, 0.93f32, 0.0f32), (-4.9, 1.08, 0.3), (-1.0, 1.13, 0.2), (2.5, 1.0, -0.4), (4.9, 0.66, -1.6), (6.0, 0.24, -2.8)].iter().enumerate().map(|(r, (z, f, low))| (0..9).map(|j| {
        let g = (j as f32 / 8.0 - 0.5) * 5.0;
        let fold = if j % 2 == 0 { 0.0 } else { 0.4 };
        h.p([g.sin() * (5.4 + fold) * f, 5.8 + g.cos() * (5.9 + fold) * f + low, z + if r == 0 { 1.5 * (g.abs() / 2.5) } else { 0.0 }])
    }).collect()).collect();
    leaf(k, &hood, 0.28 * h.u, [Dab::Own, Dab::Black], Some([0, 0, 68, 28]), &|_| w);
    let back: Vec<Vec<Vec3>> = [(3.6f32, 4.2f32, 4.8f32), (2.6, -0.4, 6.2), (0.3, -5.6, 6.8)].iter().map(|(x, y, z)| [-x, *x].map(|x| h.p([x, *y, *z])).to_vec()).collect();
    leaf(k, &back, 0.24 * h.u, [Dab::Own, Dab::Black], Some([10, 2, 40, 24]), &|_| w);
    h.block(k, [0.0, -0.4, -4.4], [2.0, 1.5, 1.5], 0.4, Dab::Own);
    for (m, l) in [(1.0f32, 3.6f32), (-1.0, 4.6)] { h.flip(m).to([0.6, -0.8, -4.7]).turn(-10.0, 0.0, 24.0).wedge(k, [0.0, -l * 0.5, 0.0], [1.0, l, 0.3], [2.0, 1.0], Dab::Own) }
    soil(k, n0, [h.p([0.0, 9.0, 0.0]).y, h.p([0.0, -2.0, 0.0]).y], [150, 136, 120]);
    // ---- the one she is fondest of. It is always warm, from her
    let s = h.flip(-1.0).to([-5.9, -0.3, -4.7]).turn(8.0, 24.0, 174.0);
    paw(k, &s, 1.55, [0.16, 0.20, 0.25, 0.34], SKINS[0]);
    ringed(k, &s, 1.55, 0.25);
    let hang = |t: f32| W::mix(B::Head, B::LockR1, (t - 0.3) * 0.16);
    let (a, e) = (s.p([0.0, 0.5, 0.0]), s.p([-0.5, 6.6, 0.6]));
    let n0 = k.b.v.len();
    square(k, 0, |k| horn(k, &[a, a.lerp(e, 0.5), e], &[1.05 * h.u, 1.25 * h.u, 1.15 * h.u], (8, 1), (Vec3::Z, 1.0), Dab::Own, &hang));
    tint(k, n0, SKINS[0]);
    k.hub(e, e - a, 0.85 * h.u, 0.5 * h.u, 8, Dab::JointDark, Dab::Black, hang(1.0));
    // (its cuff is still on it)
    k.cone(a.lerp(e, 0.10), a.lerp(e, 0.34), 1.75 * h.u, 1.25 * h.u, 8, Dab::ShellLight, Dab::Black, w);
    k.hub(a.lerp(e, 0.36), e - a, 1.38 * h.u, 0.4 * h.u, 8, Dab::Black, Dab::Black, hang(0.36));
    for (i, x) in [-0.4f32, 0.1, 0.5].into_iter().enumerate() { let o = s.d([x, 1.6, 0.4 * x]) * h.u; let hw = hang(1.0); wire(k, &[e, e + o * 0.6 + Vec3::Z * 0.3 * h.u, e + o + Vec3::X * x * h.u], 0.14 * h.u, i, &move |_| hw) }
}

/// How a thing lies, if one knows where its own x and y have to point.
fn turned(x: Vec3, y: Vec3) -> Quat {
    let (y, z) = (y.normalize_or(Vec3::Y), x.cross(y).normalize_or(Vec3::Z));
    Quat::from_mat3(&Mat3::from_cols(y.cross(z), y, z))
}
/// Two of them that have been introduced: each has hold of the other, thumbs up, and `s` is where they meet, the one coming
/// from its right and the other from its left.
fn clasp(k: &mut Kit, s: &At, g: f32, a: [u8; 3], b: [u8; 3]) {
    paw(k, &At { q: s.q * turned(Vec3::NEG_Z, Vec3::X), m: 1.0, ..s.to([2.15 * g, 0.0, -0.40 * g]) }, g, [0.50, 0.56, 0.60, 0.66], a);
    paw(k, &At { q: s.q * turned(Vec3::Z, Vec3::NEG_X), m: 1.0, ..s.to([-2.15 * g, 0.0, 0.40 * g]) }, g, [0.50, 0.56, 0.60, 0.66], b);
}

fn trunk(k: &mut Kit) {
    let u = k.k;
    let [c, p] = trunk_at(k, 11.6);
    let (cw, pw) = (c.w, p.w);
    if shell::open(&k.l) {
        trunk_bones(k, Works::Scrap);
    }
    // what there is of a trunk stands well in from the bars: there has to be room for them
    let inner = |q: Sec, r: f32| { let f = 1.0 - 0.21 * ((r - 1.6) / 2.4).clamp(0.0, 1.0); Sec { hw: q.hw * f, hf: q.hf * f, hb: q.hb * f, ..q } };
    case(k, Part::Torso, [0.0, 11.2], cut(0.40, [0.9, 1.0], [0.8, 0.6]), &inner, cw, [Dab::ShellDark, Dab::Black]);
    case(k, Part::Torso, [11.8, 17.6], cut(0.36, [0.4, 0.3], [0.6, 0.5]), &same, pw, [Dab::ShellDark, Dab::Black]);
    sockets(k, 1.9, 2.5);
    // ---- what she was: five bars, on a beam that bends over from her hips to above her head, and the teeth of them outward
    let far = guest(k)[1] * 0.6;
    let arch = [c.p([0.0, -15.6, 3.0]), c.p([0.0, -8.0, 6.6 + far]), c.p([0.0, -2.0, 7.8 + far]), c.p([0.0, 3.4, 8.2 + far]), c.p([0.0, 7.2, 7.4 + far]), c.p([0.0, 9.6, 5.2 + far])];
    let spine: Vec<Vec3> = (0..15).map(|i| bent(&arch, i as f32 * 5.0 / 14.0)).collect();
    let thick: Vec<f32> = (0..15).map(|i| (0.80 + 0.50 * (i as f32 / 14.0 * PI).sin()) * if i % 2 == 0 { 1.16 } else { 0.74 } * u).collect();
    horn(k, &spine, &thick, (6, 1), (Vec3::X, 1.0), Dab::ShellDark, &move |_| cw);
    for i in 0..5 {
        let t = 0.85 + i as f32 * 0.88;
        let (a, dir) = (bent(&arch, t), (bent(&arch, t + 0.1) - bent(&arch, t - 0.1)).normalize());
        let out = Vec3::X.cross(dir).normalize();
        let wide = [3.6f32, 4.8, 5.4, 4.8, 3.2][i];
        let tip = if i % 2 == 0 { 0.03 } else { -0.05 };
        k.plate(a + out * 0.9 * u, Vec3::new(wide * 2.1, 0.85, 0.85) * u, facing(dir, -out) * rz(tip * 57.3), Dab::Shell, cw);
        for j in 0..5 {
            let m = j as f32 * 0.5 - 1.0;
            if !kept(k, 40 + (i * 5 + j) as i64) { continue }
            let o = a + (out * 0.9 + Vec3::X * m * wide + dir * m * wide * tip) * u;
            let way = (out + Vec3::X * m * (0.34 + 0.12 * i as f32) + dir * 0.10 * i as f32).normalize();
            let long = (6.6 + 1.5 * hash01(k.l.seed as u64 ^ 0x7E, &[i as i64, j as i64])) * u * if i == 4 { 0.8 } else { 1.0 };
            let v = [o, o + way * long * 0.42 + Vec3::Y * long * 0.06, o + way * long * 0.80 - Vec3::Y * long * 0.04, o + way * long * 0.98 - Vec3::Y * long * 0.34];
            shoot(k, &v, &[0.46 * u, 0.40 * u, 0.27 * u, 0.02 * u], (4, 1), (Vec3::X, 1.0), Dab::Rust, &move |_| cw);
            // and each of these has something to do as well: that one points, that one holds on, that one waves
            let line = (v[2] - v[1]).normalize_or(Vec3::Z);
            let (q, shut, col) = match (i, j) {
                (3, 4) => (turned(Vec3::new(0.15, 0.0, 1.0), Vec3::new(-1.0, 0.35, 0.1)), [0.0, 0.85, 0.90, 0.95], 6),
                (2, 0) => (turned(line.cross(Vec3::Y).normalize_or(Vec3::X), Vec3::Y - line * line.y), [0.95; 4], 3),
                (3, 1) => (turned(-line, Vec3::new(0.25, -1.0, -0.1)), [0.0, 0.05, 0.10, 0.02], 4),
                (1, 3) => (turned(-line, Vec3::new(0.1, 1.0, 0.25)), [0.25, 0.35, 0.40, 0.50], 1),
                (0, 1) => (turned(line, Vec3::new(-0.2, 1.0, 0.3)), [0.45, 0.30, 0.40, 0.55], 0),
                _ => continue,
            };
            paw(k, &At { o: bent(&v, 1.8), q, ..c }.to([0.0, 1.2, 0.0]), 1.25, shut, SKINS[col]);
        }
    }
    // ---- the ribs of her, and who has hold of them
    let rib = |n: usize, m: f32| -> [Vec3; 6] {
        let (y, hw, z) = [(-3.8f32, 7.2f32, -5.0f32), (-6.4, 7.4, -5.3), (-9.0, 6.9, -5.0), (-11.3, 5.8, -4.4)][n];
        let (b, h) = (c.flip(m), c.p([0.0, y, 0.0]).y);
        let back = spine.iter().copied().min_by(|a, e| (a.y - h).abs().total_cmp(&(e.y - h).abs())).unwrap_or(arch[1]);
        [back, b.p([hw * 0.60, y + 0.6, 5.2]), b.p([hw * 0.96, y - 0.1, 2.4]), b.p([hw, y - 1.1, -1.2]), b.p([hw * 0.68, y - 2.0, z + 0.7]), b.p([1.2, y - 2.6, z])]
    };
    for n in 0..4 {
        for m in [-1.0f32, 1.0] {
            // (that one was always loose)
            if (n, m) == (1, 1.0) && !kept(k, 60) { continue }
            shoot(k, &rib(n, m), &[0.70, 0.66, 0.62, 0.58, 0.48, 0.08].map(|r| r * u), (4, 1), (Vec3::Y, 1.5), Dab::Shell, &move |_| cw);
        }
    }
    for (i, (n, m, t, col)) in [(2usize, -1.0f32, 3.85f32, 0usize), (3, 1.0, 3.7, 4), (1, 1.0, 2.6, 1), (2, 1.0, 1.35, 0), (1, -1.0, 1.6, 6)].into_iter().enumerate() {
        if kept(k, 62 + i as i64) { grip(k, &rib(n, m), t, 1.25, SKINS[col]) }
    }
    // ---- one of them holds the lamp for her. It has a whole arm to do it with, and turns the way that she does
    let lead = |t: f32| W::mix(B::Chest, B::Head, 0.35 * t);
    let (a, b, e) = (c.p([-0.6, 6.6, 6.6 + far]), c.p([-6.2, 10.6, 3.0]), c.p([-7.6, 9.2, -4.0]));
    let n0 = k.b.v.len();
    square(k, 0, |k| {
        horn(k, &[a, a.lerp(b, 0.45) + Vec3::Z * 0.3 * u, b], &[0.95 * u, 1.05 * u, 0.70 * u], (7, 1), (Vec3::X, 1.0), Dab::Own, &|t| lead(t * 0.4));
        horn(k, &[b, b.lerp(e, 0.4), e], &[0.80 * u, 0.90 * u, 0.58 * u], (7, 1), (Vec3::X, 1.0), Dab::Own, &|t| lead(0.4 + t * 0.6));
    });
    tint(k, n0, SKINS[1]);
    k.hub(b, Vec3::new(1.0, 0.5, 0.0), 0.95 * u, 1.5 * u, 8, Dab::JointDark, Dab::Joint, lead(0.4));
    k.hub(a, Vec3::new(0.3, 0.0, 1.0), 1.45 * u, 1.7 * u, 8, Dab::JointDark, Dab::Joint, cw);
    let s = At { o: e, q: turned(Vec3::new(0.0, 0.90, -0.42), Vec3::new(0.10, 0.42, 0.90)), w: lead(1.0), ..c };
    paw(k, &s.to([0.0, -0.4, 0.0]), 1.25, [0.52, 0.60, 0.62, 0.70], SKINS[1]);
    let l = At { q: Quat::IDENTITY, w: W::mix(B::Chest, B::Ahoge, 0.35), ..s.to([-0.95, -3.4, 0.0]) };
    let lw = l.w;
    horn(k, &[l.p([0.95, -1.5, 0.0]), l.p([0.75, -0.4, 0.0]), l.p([0.0, 0.0, 0.0]), l.p([-0.75, -0.4, 0.0]), l.p([-0.95, -1.5, 0.0])], &[0.12 * u; 5], (3, 1), (Vec3::Z, 1.0), Dab::Joint, &move |_| lw);
    l.cone(k, [0.0, -0.9, 0.0], [0.0, -1.5, 0.0], 0.35, 1.05, 8, Dab::Rust, Dab::JointDark);
    l.hub(k, [0.0, -2.3, 0.0], [0.0, 1.0, 0.0], 0.62, 1.6, 6, Dab::Glow, Dab::Glow);
    l.hub(k, [0.0, -3.3, 0.0], [0.0, 1.0, 0.0], 0.95, 0.5, 8, Dab::Rust, Dab::JointDark);
    for a in 0..4 { let a = a as f32 * 0.25 * TAU + 0.6; l.slab(k, [0.84 * a.cos(), -2.3, 0.84 * a.sin()], [0.16, 1.7, 0.16], Dab::JointDark) }
    // ---- a shawl, off a sack
    let n0 = k.b.v.len();
    for m in [1.0f32, -1.0] {
        let b = c.flip(m);
        let mut v = [
            [[0.0f32, 1.6, 4.0], [2.0, 1.7, 2.6], [3.3, 1.2, 0.2], [2.4, -0.4, -3.2], [0.4, -2.8, -4.6]],
            [[0.0, 0.2, 6.0], [4.0, 0.7, 4.4], [6.4, 0.5, 0.2], [4.4, -1.9, -4.0], [0.5, -3.6, -5.1]],
            [[0.0, -2.8, 6.8], [5.0, -1.6, 5.6], [7.9, -2.6, 0.2], [5.6, -3.6, -4.5], [0.9, -5.4, -5.2]],
        ].map(|r| r.map(|q| b.p(q)).to_vec()).to_vec();
        if m < 0.0 { for r in &mut v { r.reverse() } }
        leaf(k, &v, 0.24 * u, [Dab::Trim, Dab::Second], Some([44, 0, 44, 22]), &|_| cw);
    }
    soil(k, n0, [c.p([0.0, 1.5, 0.0]).y, c.p([0.0, -5.4, 0.0]).y], [176, 160, 142]);
    // ---- and on a string over that two whom she has made acquainted, and one who is still waiting for somebody
    let cord = |k: &mut Kit, v: &[Vec3]| horn(k, v, &vec![0.17 * u; v.len()], (3, 1), (Vec3::Z, 1.0), Dab::Second, &move |_| cw);
    if kept(k, 80) { clasp(k, &At { q: rz(5.0), ..c.to([0.2, -7.0, -6.3]) }, 1.25, SKINS[2], SKINS[0]) }
    let alone = At { q: turned(Vec3::new(-0.34, 0.1, 0.94), Vec3::new(-0.60, 0.80, -0.1)), ..c.to([-5.5, -2.7, -5.2]) };
    paw(k, &alone, 1.3, [0.10, 0.16, 0.22, 0.30], SKINS[3]);
    cord(k, &[c.p([3.5, -6.9, -6.2]), c.p([6.3, -4.0, -4.6]), c.p([6.4, 0.0, -1.6]), c.p([4.4, 1.6, 2.4])]);
    cord(k, &[c.p([-6.0, -2.0, -5.0]), c.p([-6.2, 0.2, -1.8]), c.p([-4.4, 1.6, 2.4])]);
    cord(k, &[c.p([-4.2, -6.2, -5.9]), c.p([-3.4, -6.9, -6.4]), c.p([-2.6, -7.0, -6.2])]);
    for (o, tip, wide, from) in [([0.5f32, -9.1, -6.9], -5.0f32, 4.4f32, [0i32, 34, 38, 8]), ([-4.6, -7.3, -6.2], 9.0, 2.4, [70, 22, 18, 8])] {
        let s = At { q: rx(-6.0) * rz(tip), ..c.to(o) };
        s.slab(k, [0.0, 0.0, 0.1], [wide, wide * 8.0 / from[2] as f32, 0.14], Dab::Trim);
        s.decal(k, [0.0, 0.0, 0.02], On::Front, wide, from);
        cord(k, &[s.p([0.0, 0.3, 0.0]), s.p([0.1, 1.5, 0.5])]);
    }
    // ---- round her hips what is left of a good many sacks
    let n0 = k.b.v.len();
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU + 0.26;
        if !kept(k, 50 + i as i64) { continue }
        let (sx, cz) = (a.sin(), -a.cos());
        let long = 9.0 + 6.5 * hash01(k.l.seed as u64 ^ 0x5AC, &[i as i64]);
        let half = 1.6f32;
        let at = |t: f32, e: f32| { let r = 1.0 + 0.30 * t * (1.3 - 0.75 * t) + if i % 2 == 0 { 0.05 } else { 0.0 }; let (x, z) = (sx * 5.2 * r, cz * 4.2 * r); let g = e * half * (1.0 + 0.25 * t - 0.75 * t * t); p.p([x + a.cos() * g, -0.8 - long * t + 0.7 * e * t * if i % 3 == 0 { -1.0 } else { 1.0 }, z + a.sin() * g]) };
        let w = if cz < -0.5 { W::mix(B::Pelvis, B::FlapF, 0.7) } else if cz > 0.5 { W::mix(B::Pelvis, B::FlapB, 0.7) } else { pw };
        let v: Vec<Vec<Vec3>> = [0.0f32, 0.35, 0.75, 1.0].iter().map(|t| vec![at(*t, 1.0), at(*t, -1.0)]).collect();
        leaf(k, &v, 0.12 * u, [if i % 3 == 0 { Dab::Second } else { Dab::Trim }, Dab::Black], (i % 3 != 0).then(|| [44 + (i * 5) % 10, 22, 16, 20]), &|q| if q.y > p.o.y - 1.6 * u { pw } else { w });
    }
    soil(k, n0, [p.p([0.0, -2.0, 0.0]).y, p.p([0.0, -15.0, 0.0]).y], [104, 86, 74]);
    // ---- the sack
    let n0 = k.b.v.len();
    let sash = k.rest.at(B::Sash1);
    let (y0, y1) = (sash.y - 3.0 * u, sash.y - 8.0 * u);
    let on = move |q: Vec3| W::mix(B::Sash1, B::Sash2, (y0 - q.y) / (y0 - y1));
    let o = At { o: sash, u, m: 1.0, q: Quat::IDENTITY, w: W::one(B::Sash1) }.to([-4.0, -2.4, -1.4]);
    square(k, 1, |k| k.hull(o.o, Quat::IDENTITY, &[[0.2, 3.0, 2.5, 0.0, 0.0], [-0.8, 2.6, 2.1, 0.0, 0.0], [-3.6, 3.5, 2.9, -0.2, 0.0], [-7.4, 4.3, 3.6, -0.3, -0.2], [-10.4, 3.7, 3.2, 0.1, 0.0], [-11.8, 2.0, 1.8, 0.3, 0.2]].map(|r| r.map(|v| v * u)), 0.5, Dab::Own, &on));
    // (and one that has not settled yet, down in there)
    let s = o.to([-3.3, -7.9, -2.75]).turn(8.0, 45.0, 14.0);
    let sw = W::mix(B::Sash1, B::Sash2, 0.8);
    square(k, 1, |k| for i in 0..4 {
        let (x, l) = ((i as f32 - 1.5) * 0.74, [0.7f32, 1.0, 1.1, 0.8][i]);
        horn(k, &[s.p([x * 0.7, -2.2, 0.5]), s.p([x, -0.4, -0.38]), s.p([x * 1.2, 1.1 * l, -0.34]), s.p([x * 1.35, 2.2 * l, 0.5])], &[0.40 * u, 0.46 * u, 0.40 * u, 0.24 * u], (4, 1), (s.d([1.0, 0.0, 0.0]), 1.0), Dab::Own, &move |_| sw);
    });
    soil(k, n0, [o.p([0.0, -5.0, 0.0]).y, o.p([0.0, -12.0, 0.0]).y], [140, 118, 98]);
    o.hub(k, [0.0, 0.26, 0.0], [0.0, 1.0, 0.0], 2.3, 0.1, 8, Dab::Black, Dab::Black);
    for (i, (at, t, shut, g, col)) in [
        ([-2.4f32, 1.4f32, -1.0f32], [10.0f32, 60.0, 0.0], [0.5f32, 0.55, 0.6, 0.6], 1.2f32, 5usize), ([0.9, 1.6, -2.2], [-10.0, -80.0, 8.0], [0.55, 0.60, 0.62, 0.70], 1.15, 0),
        ([1.3, 0.2, 0.6], [178.0, 40.0, 16.0], [0.2, 0.45, 0.5, 0.6], 1.2, 3), ([-1.0, 0.6, 0.9], [172.0, 120.0, -12.0], [0.1, 0.15, 0.2, 0.3], 1.25, 2),
    ].into_iter().enumerate() {
        if kept(k, 90 + i as i64) { paw(k, &o.to(at).turn(t[0], t[1], t[2]), g, shut, SKINS[col]) }
    }
    let print = At { w: W::mix(B::Sash1, B::Sash2, 0.5), ..o };
    print.to([0.2, -6.4, -3.92]).turn(-3.0, 0.0, 3.0).decal(k, [0.0, 0.0, 0.0], On::Front, 5.0, [0, 0, 42, 34]);
    p.hose(k, &[[-1.0, -0.6, -3.4], [-3.0, 0.1, -3.9], [-5.6, -0.4, -4.2]], 0.32, Dab::Second);
}

fn arm_of(k: &mut Kit) {
    let u = k.k;
    let [sh, el, wr, ha] = arm_at(k);
    let (sw, ew, hw) = (sh.w, el.w, ha.w);
    let [.., fi, th] = k.arm().upper;
    let fore = k.side() * k.made();
    // ---- all of it bar, and what pulls at the bar
    sh.hub(k, [-0.2, 0.0, 0.0], [1.0, 0.0, 0.0], 1.75, 2.6, 10, Dab::Rubber, Dab::JointDark);
    horn(k, &[sh.p([0.2, 0.6, 0.0]), sh.p([0.5, -5.6, 0.7]), sh.p([0.0, -12.4, 0.0])], &[1.35 * u, 0.72 * u, 1.0 * u], (6, 2), (Vec3::Z, 1.0), Dab::Shell, &move |_| sw);
    for (z, r) in [(-1.3f32, 0.72f32), (1.5, 0.62)] { horn(k, &[sh.p([0.3, -0.6, z * 0.8]), sh.p([0.5, -5.4, z * 1.35]), sh.p([0.1, -11.6, z * 0.7])], &[0.22 * u, r * u, 0.18 * u], (6, 2), (Vec3::Z, 1.0), Dab::Rubber, &move |_| sw) }
    el.hub(k, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.35, 1.9, 10, Dab::Rust, Dab::JointDark);
    el.hub(k, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 0.6, 2.7, 6, Dab::JointDark, Dab::Joint);
    horn(k, &[el.p([0.0, 1.8, 1.0]), el.p([0.2, -1.0, 0.7]), el.p([0.5, -6.0, 0.9]), el.p([0.0, -12.6, 0.0])], &[0.4 * u, 1.05 * u, 0.62 * u, 0.80 * u], (6, 2), (Vec3::Z, 1.0), Dab::Shell, &move |_| ew);
    horn(k, &[el.p([0.0, -0.8, -0.8]), el.p([0.1, -4.6, -1.5]), el.p([0.0, -11.6, -0.6])], &[0.24 * u, 0.66 * u, 0.18 * u], (6, 2), (Vec3::Z, 1.0), Dab::Rubber, &move |_| ew);
    if k.made() > 0.0 {
        if kept(k, 1) {
            let s = sh.to([0.9, 0.6, 0.0]).slack(k, 1);
            let v = [[[-1.6f32, 1.5, 2.6], [-1.2, 2.1, 0.2], [-1.4, 1.3, -2.8]], [[0.8, 0.9, 3.0], [1.3, 1.5, 0.0], [1.0, 0.7, -3.2]], [[2.0, -2.0, 2.4], [2.5, -1.6, -0.4], [2.0, -2.6, -3.0]], [[1.7, -5.6, 1.4], [2.3, -5.2, 0.0], [1.8, -6.6, -1.2]]].map(|r| r.map(|q| s.p(q)).to_vec());
            let mut v = v.to_vec();
            if k.side() < 0.0 { for r in &mut v { r.reverse() } }
            leaf(k, &v, 0.34 * u, [Dab::ShellLight, Dab::ShellDark], None, &|_| sw);
        }
        // rags, and on the rags what was on some of the wrists. She winds them
        for (i, y) in [-4.4f32, -5.9, -7.5, -8.9].into_iter().enumerate() {
            if !kept(k, 10 + i as i64) { continue }
            let b = el.to([0.35, y, 0.45]).turn(4.0 * i as f32 - 6.0, 0.0, 6.0 - 5.0 * i as f32);
            b.hub(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.08 - 0.06 * i as f32, 0.55, 8, if i % 2 == 0 { Dab::Second } else { Dab::Black }, Dab::Black);
            let a = [0.3f32, 1.5, 0.0, 0.9][i];
            b.hub(k, [1.12 * a.cos(), 0.0, -1.12 * a.sin()], [a.cos(), 0.0, -a.sin()], 0.66, 0.36, 8, Dab::Own, Dab::Own);
            square(k, 0, |k| b.hub(k, [1.20 * a.cos(), 0.0, -1.20 * a.sin()], [a.cos(), 0.0, -a.sin()], 0.52, 0.30, 8, Dab::Own, Dab::Own));
            b.to([1.37 * a.cos(), 0.0, -1.37 * a.sin()]).turn(0.0, a.to_degrees(), 0.0).turn(50.0 * i as f32, 0.0, 0.0).slab(k, [0.0, 0.16, 0.0], [0.05, 0.46, 0.12], Dab::Black);
        }
        // ---- a grapple: two and one
        ha.hub(k, [0.0, -0.4, 0.0], [0.0, 1.0, 0.0], 1.05, 1.4, 8, Dab::JointDark, Dab::Joint);
        ha.block(k, [0.0, -2.0, 0.0], [2.4, 2.0, 3.0], 0.5, Dab::Rust);
        for (b, z, out) in [(fi, -1.15f32, 1.0f32), (fi, 1.15, 1.0), (th, 0.0, -1.0)] {
            let f = ha.on(b);
            let fw = f.w;
            f.hub(k, [0.7 * out, -2.6, z * fore], [0.0, 0.0, 1.0], 0.85, 0.9, 8, Dab::JointDark, Dab::Joint);
            horn(k, &[f.p([0.7 * out, -2.6, z * fore]), f.p([2.6 * out, -4.4, z * fore * 1.5]), f.p([2.9 * out, -7.4, z * fore * 1.9]), f.p([0.9 * out, -9.6, z * fore * 1.7]), f.p([-1.5 * out, -8.9, z * fore * 1.5])], &[0.55 * u, 0.62 * u, 0.52 * u, 0.36 * u, 0.02 * u], (5, 2), (Vec3::Z, 1.0), Dab::Joint, &move |_| fw);
            ram(k, wr.p([0.6 * out, 2.6, z * fore * 0.5]), f.p([2.0 * out, -4.0, z * fore * 1.2]), 0.30 * u, Dab::Second, ew, fw);
        }
    } else {
        let n0 = k.b.v.len();
        for (i, (y, r, z)) in [(1.5f32, 1.35f32, 12.0f32), (0.6, 1.95, -5.0), (-0.5, 2.05, 9.0), (-1.7, 1.80, -8.0), (-2.9, 1.45, 6.0)].into_iter().enumerate() {
            if kept(k, 1 + i as i64) { sh.to([0.45, y, 0.0]).turn(7.0 - 4.0 * i as f32, 0.0, z).cone(k, [0.0, 0.75, 0.0], [0.0, -0.75, 0.0], r * 0.84, r, 9, if i == 2 { Dab::Second } else { Dab::Trim }, Dab::Black) }
        }
        // (the end of it, that has worked loose)
        let s = sh.to([1.9, -1.4, 0.6]).turn(0.0, 0.0, -7.0);
        let mut v: Vec<Vec<Vec3>> = [(0.8f32, 0.0f32), (0.95, -3.0), (0.7, -5.6), (0.1, -7.4)].iter().map(|(h, y)| [0.4 * y.sin() + h, 0.4 * y.sin() - h].map(|z| s.p([0.0, *y, z])).to_vec()).collect();
        if k.side() < 0.0 { for r in &mut v { r.reverse() } }
        leaf(k, &v, 0.12 * u, [Dab::Trim, Dab::Second], None, &|_| sw);
        soil(k, n0, [sh.p([0.0, 1.0, 0.0]).y, sh.p([0.0, -9.0, 0.0]).y], [128, 108, 92]);
        for (i, y) in [-3.4f32, -5.2, -7.0, -8.8].into_iter().enumerate() { el.to([0.35, y, 0.35]).turn(0.0, 0.0, if i % 2 == 0 { 12.0 } else { -9.0 }).hub(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.18 - 0.05 * i as f32, 1.7, 8, if i % 2 == 0 { Dab::Trim } else { Dab::Second }, Dab::Black) }
        // ---- and a rake, to feel with. The rings are off people who had no more use for them
        ha.hub(k, [0.0, -0.4, 0.0], [0.0, 1.0, 0.0], 0.95, 1.6, 8, Dab::JointDark, Dab::Joint);
        let f = ha.on(fi).to([0.0, -2.7, 0.0]).turn(0.0, 38.0, 0.0);
        let fw = f.w;
        horn(k, &[ha.p([0.0, -0.8, 0.0]), f.p([0.0, 0.4, -1.5]), f.p([0.0, 0.0, -2.6])], &[0.5 * u, 0.42 * u, 0.36 * u], (5, 1), (Vec3::Y, 1.0), Dab::Rust, &|t| if t < 0.3 { hw } else { fw });
        horn(k, &[ha.p([0.0, -0.8, 0.0]), f.p([0.0, 0.4, 1.5]), f.p([0.0, 0.0, 2.6])], &[0.5 * u, 0.42 * u, 0.36 * u], (5, 1), (Vec3::Y, 1.0), Dab::Rust, &|t| if t < 0.3 { hw } else { fw });
        f.block(k, [0.0, -0.2, 0.0], [1.0, 0.9, 8.4], 0.2, Dab::Shell);
        for i in 0..7 {
            let z = -3.75 + 1.25 * i as f32;
            let l = [0.92f32, 1.05, 0.98, 1.08, 0.7, 1.02, 0.95][i];
            horn(k, &[f.p([0.0, -0.4, z]), f.p([0.9, -2.8 * l, z * 1.04]), f.p([0.7, -5.4 * l, z * 1.08]), f.p([-1.3, -6.9 * l, z * 1.08])], &[0.36 * u, 0.36 * u, 0.28 * u, 0.02 * u], (4, 2), (Vec3::Z, 1.0), Dab::Joint, &move |_| fw);
            if [1usize, 2, 5].contains(&i) && kept(k, 20 + i as i64) { f.hub(k, [0.86, -3.0 - 0.7 * (i % 2) as f32, z * 1.04], [0.05, 1.0, 0.0], 0.60, 0.34, 6, Dab::Own, Dab::Own) }
        }
        let t = ha.on(th);
        let tw = t.w;
        horn(k, &[t.p([-0.4, -1.0, -0.9 * fore]), t.p([-1.6, -2.8, -1.6 * fore]), t.p([-1.9, -5.0, -1.4 * fore]), t.p([-0.4, -6.4, -fore])], &[0.50 * u, 0.46 * u, 0.34 * u, 0.02 * u], (5, 2), (Vec3::Z, 1.0), Dab::Joint, &move |_| tw);
    }
}
fn leg_of(k: &mut Kit) {
    let u = k.k;
    let [hi, kn, an, ft] = leg_at(k);
    let (tw, sw) = (hi.w, kn.w);
    // ---- bar, as her arms are, and it has been bent straight again more than once
    drum(k, hi.o, 1.6 * u, 4.0 * u, tw);
    horn(k, &[hi.p([0.0, 0.0, 0.0]), hi.p([0.8, -4.4, -0.9]), hi.p([0.0, -9.6, 0.0])], &[1.5 * u, 1.25 * u, 1.05 * u], (6, 2), (Vec3::Z, 1.1), Dab::Shell, &move |_| tw);
    horn(k, &[hi.p([0.2, -1.0, 1.4]), hi.p([0.5, -4.6, 2.0]), hi.p([0.0, -9.0, 1.2])], &[0.3 * u, 1.0 * u, 0.22 * u], (6, 2), (Vec3::Z, 1.0), Dab::Rubber, &move |_| tw);
    kn.hub(k, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.5, 2.6, 10, Dab::Rust, Dab::JointDark);
    kn.block(k, [0.0, 0.1, -1.6], [2.4, 2.6, 0.9], 0.36, Dab::Shell);
    let low = (an.o.y - kn.o.y) / u;
    horn(k, &[kn.p([0.0, -0.8, -0.5]), kn.p([0.3, low * 0.45, -0.9]), an.p([0.0, 0.2, 0.0])], &[1.05 * u, 0.82 * u, 0.78 * u], (6, 2), (Vec3::Z, 1.1), Dab::Shell, &move |_| sw);
    horn(k, &[kn.p([0.0, 0.2, 1.3]), kn.p([-0.2, low * 0.36, 1.9]), an.p([0.0, 0.8, 1.3])], &[0.3 * u, 1.05 * u, 0.24 * u], (6, 2), (Vec3::X, 1.1), Dab::Rubber, &move |_| sw);
    // bound, against what is lying about, with what was lying about; and no two days alike
    let n0 = k.b.v.len();
    let odd = if k.side() > 0.0 { 1.0f32 } else { 0.0 };
    for (i, (y, r, z)) in [(0.24f32, 1.75f32, 12.0f32), (0.38, 1.95, -9.0), (0.52, 1.85, 15.0), (0.66, 1.65, -12.0), (0.80, 1.4, 8.0)].into_iter().enumerate() {
        if i == 1 && odd == 1.0 || i == 4 && odd == 0.0 || !kept(k, 10 + i as i64) { continue }
        kn.to([0.05, low * (y + 0.03 * odd), 0.35]).turn(6.0 * (i as f32 - 2.0), 0.0, z).hub(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], r, 1.75, 9, if i == 2 { Dab::Second } else { Dab::Trim }, Dab::Black);
    }
    let s = kn.to([1.5, low * 0.30, 0.8]).turn(0.0, 0.0, -5.0);
    let mut v: Vec<Vec<Vec3>> = [(0.7f32, 0.0f32), (0.8, -2.2), (0.2, -4.6 - odd)].iter().map(|(h, y)| [0.5 * y.sin() + h, 0.5 * y.sin() - h].map(|z| s.p([0.0, *y, z])).to_vec()).collect();
    if k.side() < 0.0 { for r in &mut v { r.reverse() } }
    leaf(k, &v, 0.12 * u, [Dab::Trim, Dab::Second], None, &|_| sw);
    soil(k, n0, [kn.o.y, an.o.y], [104, 86, 74]);
    an.hub(k, [0.0, 0.1, 0.0], [1.0, 0.0, 0.0], 0.9, 2.4, 8, Dab::Rust, Dab::JointDark);
    // ---- and she goes on tines as well
    let toe = ft.on(k.leg().bones[3]);
    let (fw, ow) = (ft.w, toe.w);
    ft.block(k, [0.0, 1.35, 0.6], [2.8, 1.9, 3.2], 0.5, Dab::ShellDark);
    for i in 0..4 {
        let x = -1.35 + 0.9 * i as f32;
        horn(k, &[ft.p([x * 0.8, 1.6, -0.6]), ft.p([x * 1.35, 2.0, -3.0]), toe.p([x * 1.7, 0.9, -4.9]), toe.p([x * 1.8, 0.1, -6.2])], &[0.52 * u, 0.46 * u, 0.36 * u, 0.06 * u], (4, 2), (Vec3::X, 1.0), Dab::Joint, &|t| if t < 0.45 { fw } else { ow });
    }
    horn(k, &[ft.p([0.0, 1.6, 1.8]), ft.p([0.0, 1.0, 3.2]), ft.p([0.0, 0.1, 3.6])], &[0.5 * u, 0.36 * u, 0.06 * u], (4, 1), (Vec3::X, 1.0), Dab::Joint, &move |_| fw);
}

pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    // plate that has stood in a field: it comes off in leaves, and is a different red under every one of them
    let rust = |p: Pt| {
        let n = tile_value(seed ^ 0x2057, p.g as f32 / 7.0, p.y as f32 / 9.0, 64) * 0.7 + hash01(seed, &[p.g.div_euclid(3) as i64, p.y.div_euclid(2) as i64, 9]) * 0.3;
        Ink::new(if n > 0.62 { t.shell.mix(Rgb::hex(0x9A5A2C), 0.55) } else if n < 0.34 { t.shell.mix(t.second, 0.75) } else { t.shell }, Stuff::Metal)
    };
    // what one sees between her ribs: fingers, each row of them hanging over the next like slates, and dark between them
    let pile = |g: i32, y: i32| -> Ink {
        for row in [y.div_euclid(7) - 1, y.div_euclid(7)] {
            let (f, x) = ((g + row * 5).div_euclid(3), (g + row * 5).rem_euclid(3));
            let h = |n: i64| hash01(seed ^ 0x4A2D, &[f.div_euclid(4) as i64, row as i64, n]);
            let tip = row * 7 + 7 + [0, 2, 1, -1][f.rem_euclid(4) as usize] + (hash01(seed, &[f as i64, row as i64, 5]) * 2.0) as i32;
            if y > tip || x == 2 && y > row * 7 + 2 { continue }
            let [r, g, b] = SKINS[(h(0) * 6.99) as usize];
            let lit = if y == tip { 0.25 } else if x == 2 { 0.12 } else if y == tip - 1 { 1.25 } else if y < row * 7 + 3 { 0.55 } else { 1.0 };
            return Ink::new(Rgb(r, g, b).scale((0.34 + 0.40 * h(1)) * lit * if x == 1 { 0.78 } else { 1.0 }), Stuff::Porcelain);
        }
        Ink::new(Rgb::hex(0x0E0908), Stuff::Rubber)
    };
    let body = |part: Part, p: Pt| -> Ink {
        match part {
            Part::Torso if p.y < 23 => pile(p.g, p.y),
            Part::Torso => if rivet(p.g, p.y % 10 - 2, 6) == 1 { rust(p).lit(1.4) } else if p.y % 10 == 0 { rust(p).seam(0.7) } else { rust(p) },
            _ => rust(p),
        }
    };
    // sacking: so many threads one way and so many the other
    let weave = |x: i32, y: i32| Ink::new(t.trim, Stuff::Cloth).lit(if (x + y) % 2 == 0 { -0.7 } else { 0.4 } + if tile_value(seed ^ 0x5A, x as f32 / 6.0, y as f32 / 6.0, 64) < 0.36 { -1.0 } else { 0.0 });
    let pics = |x: i32, y: i32| -> Option<Ink> {
        if seat == Seat::Torso && x < 42 && y < 34 {
            let on = shell::written("SEED", x - 14, y - 4) || shell::written("OATS", x - 14, y - 12) || (9..33).contains(&x) && y == 20 || shell::written("1 CWT", x - 12, y - 24);
            return on.then(|| Ink::new(Rgb::hex(0x7A2E2A), Stuff::Cloth));
        }
        // two labels, in her own hand
        for (s, x0, y0, wide) in [("PAUL-LISE", 0, 34, 38), ("FREE", 70, 22, 18)] {
            if seat == Seat::Torso && (x0..x0 + wide).contains(&x) && (y0..y0 + 8).contains(&y) { return Some(if shell::written(s, x - x0 - 1, y - y0 - 1) { ink(0x2A2030, Stuff::Cloth) } else { ink(0xC8BA94, Stuff::Cloth) }) }
        }
        if seat == Seat::Torso {
            // (the good ones had a stripe down them)
            let (a, b) = ((x - 44).rem_euclid(22), y < 22);
            return Some(if !b && ((a - 6).abs() < 2 || (a - 17).abs() < 1) || b && ((3..5).contains(&y) || y == 7) { Ink { c: Rgb::hex(0x8A4238), ..weave(x, y) } } else { weave(x, y) });
        }
        // cotton, blue once, with a sprig on it
        (seat == Seat::Head).then(|| {
            let ground = Ink::new(t.trim.mix(Rgb::hex(0x46606E), 0.72), Stuff::Cloth).lit(if x % 9 == 0 { -0.8 } else { 0.0 });
            if !(2..26).contains(&y) { return ink(0x8A3A34, Stuff::Cloth) }
            let (i, j) = ((x + if y.div_euclid(6) % 2 == 0 { 0 } else { 5 }).rem_euclid(10), y.rem_euclid(6));
            match (i, j) { (4, 1) | (3, 2) | (5, 2) | (4, 3) => ink(0xC8584E, Stuff::Cloth), (4, 2) => ink(0xE8C878, Stuff::Cloth), (6, 4) | (7, 3) => ink(0x7E9A62, Stuff::Cloth), _ => ground }
        })
    };
    // (what is cut from the first of them is a hand, and has a joint in it wherever a finger has one)
    let cloth = |n: usize, x: i32, y: i32| Some(if n == 1 && seat == Seat::Torso { weave(x, y) } else if seat.arm() { ink(0xF6F2EA, Stuff::Porcelain) } else { Ink::new(Rgb::hex(0xF6F2EA), Stuff::Porcelain).lit(if y == 4 || y == 8 { -3.4 } else if hash01(seed, &[x as i64 / 2, y as i64 / 2, 31]) < 0.18 { -0.9 } else { 0.0 }) });
    let own = if seat.arm() { (0xC09A48, Stuff::Metal) } else { (0x5E7078, Stuff::Cloth) };
    coat(c, q, seat, Stuff::Metal, own, &body, &pics, &cloth);
}

/// How wide the spade is at a height of the picture, from the middle to the edge, in points of it.
fn breadth(y: f32) -> f32 {
    let at = 10.7 - y / 52.0 * 12.7;
    let i = (0..5).find(|i| at > SPADE[i + 1].0).unwrap_or(5);
    let ((y0, x0, _), (y1, x1, _)) = (SPADE[i], SPADE[i + 1]);
    (x0 + (x1 - x0) * ((y0 - at) / (y0 - y1)).clamp(0.0, 1.0)) / 9.4 * 52.0
}
/// Bright, as a spade is that is used every day, and brown only where nothing rubs against it. The eyes are two holes that
/// were punched through it; what looks out of them has the pupils that sheep have, and is nearly always half asleep. And she
/// sings. One does not hear what.
pub fn face(m: &Mask, st: &FaceState) -> Canvas {
    let mut l = seen(m, st);
    // (it takes a good deal to open them)
    l.lid = l.lid.map(|v| if v > 1.0 { 0.58 + (v - 1.0) * 2.5 } else { v * 0.58 });
    l.slant = l.slant.map(|v| v * (1.0 - 0.8 * l.fear));
    let t = m.tints();
    let mut c = dark(m, 0x8E959C);
    let (steel, black) = (Rgb::hex(0xA9B1B9), Rgb::hex(0x121214));
    let glad = l.smile.clamp(0.0, 1.0);
    let noise = |n: u64, x: f32, y: f32| tile_value(m.seed ^ 0x5BADE ^ n, x, y, 64);
    let shake = if l.fear > 0.2 { (l.clock * 29.0).sin() } else { 0.0 };
    const EYES: [f32; 2] = [13.2, 38.8];
    for y in 0..FACE {
        for x in 0..FACE {
            let (fx, fy) = (x as f32 + 0.5 - 26.0, y as f32 + 0.5);
            let n = noise(1, x as f32 / 7.0, y as f32 / 9.0) * 0.65 + m.h(x as i64 / 2 + 40 * (y as i64 / 2), 3) * 0.35;
            let rim = breadth(fy) - fx.abs();
            // brightest toward the point, and along the edge; and on the one cheek, where something always lies
            let worn = (0.30 + fy / 90.0 + (3.0 - rim).max(0.0) / 9.0 + 0.30 * (1.0 - ((fx + 17.0) / 6.0).hypot((fy - 22.0) / 9.0)).max(0.0) + (n - 0.5) * 0.5).clamp(0.0, 1.0);
            let scratch = (x + y * 2 + (noise(2, x as f32 / 9.0, y as f32 / 9.0) * 7.0) as i32).rem_euclid(9);
            let mut col = steel.scale(0.58 + 0.44 * worn + if scratch == 0 && worn > 0.45 { 0.12 } else if scratch == 4 { -0.08 } else { 0.0 });
            // it has gone at the top, where the wet stands, and down from the eyes, where it runs
            let under = EYES.iter().map(|e| (x as f32 + 0.5 - e).abs()).fold(99.0f32, f32::min);
            let run = fy > 17.0 && under < 4.4 && m.h(x as i64, 12) < 0.62 && fy < 20.0 + 15.0 * m.h(x as i64, 13);
            if n + fy / 26.0 < 0.62 { col = col.mix(Rgb::hex(0x7A4426), 0.72) } else if run { col = col.mix(Rgb::hex(0x8A4E2A), 0.55 - 0.012 * (fy - 17.0)) }
            // the socket that the handle went into, as far down as between the eyes, and the two rivets of it
            if fy < 23.0 - fx.abs() * 0.8 && fx.abs() < 3.4 { col = col.scale(if fx < -1.6 { 1.16 } else if fx > 1.6 { 0.66 } else { 1.04 }) }
            if fx.abs() < 1.0 && [4.0f32, 11.0].iter().any(|r| (fy - r).abs() < 1.0) { col = black.lerp(steel, 0.35) }
            c.set(x, y, col);
        }
    }
    // ---- eyes
    for i in 0..2usize {
        let (cx, cy, rx, ry) = (EYES[i], 16.4f32, 6.2f32, 4.9 + 1.3 * l.fear);
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let k = if l.gone(m) == i as i32 { 0.10 } else { l.power };
        let shut = l.lid[i] < 0.18;
        // (what gets out of the hole lies on the plate round it)
        let spill = k * 0.42 * (l.lid[i] * 1.5).clamp(0.12, 1.0);
        for y in (cy - ry - 6.0) as i32..=(cy + ry + 6.0) as i32 {
            for x in (cx - rx - 6.0) as i32..=(cx + rx + 6.0) as i32 {
                // (they hang a little, at the outside)
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry - 0.16 * dx * out * (1.0 - l.fear);
                let d = visage::oval(dx, dy, 1.0, 1.0, 1.8);
                if d > 1.0 {
                    if d < 1.15 { c.over(x, y, black, 0.90) } else if d < 1.30 { c.over(x, y, black, 0.42) } else if d < 2.0 { c.over(x, y, t.glow, spill * (2.0 - d) / 0.7) }
                    continue;
                }
                let lid = steel.scale(0.62 - 0.14 * dy + if (y - (cy - ry) as i32) % 3 == 0 { -0.14 } else { 0.0 });
                if shut {
                    let v = (dy - if glad > 0.45 { 0.72 * dx * dx - 0.30 } else { 0.42 - 0.50 * dx * dx }) * ry;
                    if v.abs() < if glad > 0.45 { 1.2 } else { 0.9 } { if glad > 0.45 && k > 0.2 { light(&mut c, x, y, t.glow, black, k) } else { c.set(x, y, black) } } else { c.set(x, y, lid) }
                    continue;
                }
                match slit(&l, i, dx, dy, 1.8) {
                    None => c.set(x, y, lid),
                    Some(e) => {
                        let (gx, gy) = ((dx - l.gaze[0] * 0.38) * rx + shake * 0.4, (dy + l.gaze[1] * 0.34) * ry);
                        // a bar that lies down; and hardly a dot, if something has frightened her
                        let bar = gx.abs() < 2.9 - 1.9 * l.fear && gy.abs() < 1.1 - 0.2 * l.fear;
                        let ring = gx.hypot(gy * 1.2) < 4.4;
                        if bar { c.set(x, y, black) } else { light(&mut c, x, y, if ring { t.glow } else { t.glow.scale(0.62) }, Rgb::hex(0x24261C), k * if e < 0.08 { 0.40 } else if ring { 1.0 } else { 0.55 }) }
                    }
                }
            }
        }
        if l.tears > 0.05 { visage::run_down(&mut c, m, (cx + out) as i32, (cy + ry) as i32, 5 + (13.0 * l.tears) as i32, Rgb::hex(0x7A3A1C), 80 + i as i64) }
        // no brows: there is a fold in the plate over each of them, and that moves
        for n in 0..20 {
            let u = -1.0 + n as f32 / 9.5;
            let y = cy - ry - 2.6 - 1.9 * st.brow[i].clamp(-1.0, 1.0) - 1.0 * (1.0 - u * u) + 0.8 * (u * out).max(0.0) - u * out * 2.8 * l.slant[i];
            c.over((cx + u * 6.8) as i32, y as i32, black, 0.80);
            c.over((cx + u * 6.8) as i32, y as i32 - 1, Rgb::hex(0xDCE2E8), 0.45);
        }
    }
    // ---- a mouth like the end of what she is called after. It was cut with something blunt, and goes as far as there was
    // any plate to cut
    let s = 0.24 + 0.84 * l.smile;
    let half = 11.6 + 2.6 * l.wide + 5.8 * glad;
    // (she is always at it, under her breath; and when she is switched off it hangs as it was)
    let hum = if !l.on { 3.2 } else if l.fear < 0.2 && l.lid[0] > 0.05 { 1.9 + 0.8 * (l.clock * 1.9 + (l.clock * 0.7).sin() * 2.0).sin() } else { 0.0 };
    let gape = (l.open * 9.0).max(if l.teeth > 0.4 { 6.0 * l.teeth } else { 0.0 }).max((glad - 0.45) * 15.0).max(hum);
    for x in 0..FACE {
        let u = (x as f32 + 0.5 - 26.0) / half;
        if u.abs() > 1.0 { continue }
        let mid = 34.2 + 2.0 * glad - s * 9.0 * u.abs().powf(1.9) + (m.h(x as i64 / 3, 41) - 0.5) * 1.3 + if l.fear > 0.2 { (u * 15.0 + l.clock * 21.0).sin() * 0.8 } else { 0.0 };
        let g = gape * 0.5 * (1.0 - u.abs().powf(if gape < 1.4 { 1.2 } else { 3.4 }));
        // tines, long and apart, each by itself, all of them from above; and one gone
        let (tooth, nth) = ((x - 26).rem_euclid(3), (x - 26).div_euclid(3));
        let long = (2.0 * g) * if nth == 2 { 0.20 } else { 0.76 + 0.24 * m.h(nth as i64, 44) };
        for y in 14..FACE {
            let v = y as f32 + 0.5 - mid;
            // (the edges of it are turned out, and catch the light)
            if v.abs() > g + 2.2 { continue }
            if v.abs() > g + 1.1 { c.over(x, y, if v < 0.0 { Rgb::hex(0xE2E8EE) } else { black }, if v < 0.0 { 0.62 } else { 0.30 }); continue }
            if v.abs() > g { c.set(x, y, if v < 0.0 { black } else { steel.scale(1.10) }); continue }
            let down = v + g;
            if tooth != 2 && g > 0.6 && down < long - if tooth == 0 { 0.0 } else { 1.2 } { light(&mut c, x, y, Rgb::hex(if tooth == 0 { 0xE8E0B8 } else { 0xB4A880 }), Rgb::hex(0x7A6E50), l.power * 0.72) } else { c.set(x, y, black) }
        }
    }
    visage::wear(&mut c, m, st, false);
    c
}
