//! Pestle, who minds the hammer.
//!
//! The one arm is the hammer's, and its own hand still has hold of the neck of it. The other hand is small and white and was somebody else's. He keeps it very
//! clean: it is the one he steadies them with. What he likes is the time between. He has a glass for that, and a slate.

use super::hob::{fold, grow, hill, mien, shade, side, spread};
use crate::body::face::{FaceState, FACE};
use crate::body::mesh::{V, WHITE};
use crate::body::paint::{unwrap, Layer, Part};
use crate::body::shape::Sec;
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
use std::f32::consts::TAU;

/// A narrow frame, high in the shoulder, on two rams.
pub static MOULD: Mould = Mould {
    torso: &[
        [0.0, 5.20, 3.60, 4.00], [1.5, 6.40, 4.40, 4.80], [4.0, 6.60, 4.90, 5.10], [7.0, 5.90, 4.70, 4.80], [10.2, 4.50, 3.80, 4.10], [10.5, 2.20, 2.00, 2.00], [13.4, 2.20, 2.00, 2.00],
        [13.7, 5.20, 3.60, 3.80], [17.0, 4.70, 3.30, 3.50], [18.0, 3.50, 2.50, 2.70], [20.0, 3.00, 2.20, 2.40],
    ],
    arm: &[[0.0, 2.10, 2.30], [3.0, 2.20, 2.40], [8.3, 2.10, 2.30], [9.5, 1.80, 1.90], [11.2, 2.30, 2.50], [14.0, 2.40, 2.60], [18.9, 2.00, 2.20], [20.0, 1.60, 1.70]],
    leg: &[
        [0.0, 2.10, 2.30, 2.30, 3.20], [2.0, 2.20, 2.40, 2.40, 3.20], [6.0, 2.20, 2.40, 2.40, 3.20], [10.8, 2.00, 2.20, 2.20, 3.20], [12.5, 1.80, 1.80, 1.80, 3.20],
        [14.6, 2.00, 2.10, 2.20, 3.20], [18.6, 2.00, 2.10, 2.20, 3.20], [19.4, 1.10, 1.10, 1.10, 3.20], [24.5, 1.10, 1.10, 1.10, 3.20], [26.0, 1.10, 1.10, 1.10, 3.20],
    ],
    head: [9.4, 9.0, 8.6], shoulder: 42.6, hip: 22.6, crotch: 21.0, knee: 12.2, ankle: 3.0, joint: 2.40, elbow: 13.4, wrist: 23.0, hand: 5.0, reach: 10.20, foot: [7.6, 7.0], neck: 2.00,
};

/// What is on the sheet of the trunk, in half texels: the hollow of the chest, the slate, the glass.
const NICHE: [i32; 4] = [0, 0, 28, 42];
const SLATE: [i32; 4] = [28, 0, 30, 36];
const GLASS: [i32; 4] = [58, 0, 30, 32];
/// And on those of the arms: somebody who was hit; the time.
const FLAT: [i32; 4] = [0, 0, 28, 20];
const DIAL: [i32; 4] = [0, 0, 14, 14];
/// From where to where one can see into his chest.
const OPEN: [f32; 2] = [1.3, 7.3];

pub fn part(k: &mut Kit) {
    match k.seat {
        Seat::Head => anvil(k),
        Seat::Torso => frame(k),
        Seat::ArmL | Seat::ArmR => if k.made() > 0.0 { maul(k) } else { kind(k) },
        Seat::LegL | Seat::LegR => if k.made() > 0.0 { column(k) } else { lent(k) },
    }
    oiled(k);
}
/// Whatever is bright on him has had sixty years of oil on it, but for what he strikes with.
fn oiled(k: &mut Kit) {
    let at = k.dab(Dab::Joint);
    for v in &mut k.b.v {
        if v.c[0] > 250 && (at.x - 0.6..at.x + 7.5).contains(&v.uv.x) && (at.y - 0.6..at.y + 7.5).contains(&v.uv.y) { v.c = [120, 122, 130, 255] }
    }
}
/// Something forged, and struck every day since: one outline under another, each so high, half so broad, half so deep, so far out of true, and so far over to the side
/// and to the back. It has no corner that is one, and no two dents in it are alike.
fn forging(k: &mut Kit, at: &At, p: &[[f32; 6]], n: usize, seed: i64, d: Dab) {
    let (uv, w) = (k.dab(d), at.w);
    let h = |i: usize, j: usize, c: i64| hash01(0xF046E, &[i as i64, j as i64, c, seed]) - 0.5;
    let rings: Vec<Vec<Vec3>> = p.iter().enumerate().map(|(j, [y, a, b, r, dx, dz])| (0..n).map(|i| {
        let (s, c) = ((i as f32 + 0.5) / n as f32 * TAU).sin_cos();
        let e = (s.abs().powf(5.0) + c.abs().powf(5.0)).powf(-0.2);
        at.p([dx + s * e * (a + r * h(i, j, 1)), y + 0.6 * r * h(i, j, 2), dz - c * e * (b + r * h(i, j, 3))])
    }).collect()).collect();
    let mid = |v: &[Vec3]| v.iter().copied().sum::<Vec3>() / n as f32;
    let lit = |i: usize, j: usize| { let v = (232.0 + 90.0 * h(i % n, j, 4)).min(250.0) as u8; [v, v, v, 255] };
    // (where the picture turns back there is always a corner, or it would be drawn out there)
    let wide = 6.6 / (6.6 * n as f32 / (3.6 * at.u * p.iter().map(|q| q[1] + q[2]).fold(0.0, f32::max))).round().max(1.0);
    let (mut up, mut way) = (0.0f32, 1.0f32);
    for (j, v) in rings.windows(2).enumerate() {
        let c = (mid(&v[0]) + mid(&v[1])) * 2.0;
        let low = (up + way * (v[0][0] - v[1][0]).length()).clamp(0.0, 6.6);
        for i in 0..n {
            let e = (i + 1) % n;
            let q = |p: Vec3, i: usize, j: usize, y: f32| V { p, uv: uv + Vec2::new(fold(i as f32 * wide), y), w, c: lit(i, j) };
            side(k, [q(v[0][i], i, j, up), q(v[1][i], i, j + 1, low), q(v[1][e], i + 1, j + 1, low), q(v[0][e], i + 1, j, up)], v[0][i] + v[0][e] + v[1][i] + v[1][e] - c);
        }
        up = low;
        if up >= 6.6 { way = -1.0 } else if up <= 0.0 { way = 1.0 }
    }
    for (v, out) in [(&rings[0], 1.0f32), (&rings[p.len() - 1], -1.0)] {
        let c = mid(v);
        let q = |p: Vec3| V { p, uv: uv + Vec2::new(fold(3.0 + (p.x - c.x).abs()), fold(3.0 + (p.z - c.z).abs())), w, c: [232, 232, 232, 255] };
        for i in (0..n).step_by(2) { side(k, [q(c), q(v[i]), q(v[i + 1]), q(v[(i + 2) % n])], at.d([0.0, out, 0.0])) }
    }
}

/// Where a point of his face lies: so far round, in radians, and so far up, -1 the chin .. 1 the brow. It is small for a head like that.
fn stamped(x: f32, y: f32) -> P {
    let a = x.abs();
    let wide = 3.8 - 0.55 * y * y - 0.8 * (-0.3 - y).max(0.0);
    let deep = 4.8 - 0.35 * (y - 0.1).abs().powi(2);
    let nose = 1.05 * hill(x, 0.13) * if y < -0.16 { hill(y + 0.16, 0.05) } else { 0.35 + 0.65 * hill(y + 0.16, 0.24) } * (1.0 - ((y - 0.5) / 0.3).clamp(0.0, 1.0));
    let brow = 0.35 * hill(y - 0.46 + 0.16 * a * a, 0.10) * hill(a - 0.45, 0.5);
    let socket = -0.40 * hill(y - 0.18, 0.13) * hill(a - 0.48, 0.26);
    let lips = 0.42 * hill(y + 0.52, 0.10) * hill(x, 0.34);
    let chin = 0.42 * hill(x, 0.34) * hill(y + 0.86, 0.14);
    let cheek = 0.28 * hill(a - 0.72, 0.28) * hill(y + 0.10, 0.22);
    let r = nose + brow + socket + lips + chin + cheek;
    [(wide + r) * x.sin(), 5.1 + 5.1 * y, -(deep + r) * x.cos()]
}
fn anvil(k: &mut Kit) {
    let h = head_at(k);
    neck_end(k, 3.0);
    // it stands on its foot, is drawn in at the waist, and is flat on top, where the work was
    square(k, 0, |k| forging(k, &h, &[
        [13.3, 6.2, 4.5, 0.2, 0.9, 0.0], [12.9, 6.7, 5.0, 0.6, 0.9, 0.0], [10.7, 6.7, 5.1, 0.6, 0.9, 0.0], [8.8, 5.5, 3.9, 0.3, 0.5, 0.4], [7.2, 4.5, 3.2, 0.3, 0.0, 1.0], [5.0, 4.1, 2.8, 0.2, 0.0, 1.2],
        [3.2, 4.4, 3.2, 0.2, 0.0, 0.9], [2.2, 5.0, 4.1, 0.3, 0.0, 0.4], [1.6, 5.5, 4.7, 0.4, 0.0, 0.2], [0.3, 5.8, 5.0, 0.4, 0.0, 0.0], [-0.3, 5.3, 4.6, 0.0, 0.0, 0.0],
    ], 16, 3, Dab::Own));
    let from = k.b.v.len();
    h.hull(k, [0.9, 0.0, 0.0], &[[13.42, 5.9, 4.2, 0.0, 0.0], [13.2, 6.1, 4.4, 0.0, 0.0]], 0.20, Dab::Joint);
    shade(k, from, &|_| [0.62, 0.64, 0.70]);
    // a heel on his right, and a horn on his left with what he has taken off them hung on it
    h.wedge(k, [8.6, 11.6, 0.0], [4.0, 2.8, 7.4], [0.35, 0.9], Dab::Shell);
    h.slab(k, [9.4, 13.02, -1.8], [1.0, 0.1, 1.0], Dab::Black);
    grow(k, &h, &[[-4.4, 11.0, 0.0, 3.9, 2.3], [-8.0, 11.3, 0.0, 3.1, 1.9], [-11.6, 12.0, 0.0, 1.9, 1.3], [-14.6, 13.2, 0.0, 0.16, 0.16]], [-8.0, 2.0, 0.0], 8, 1, Dab::ShellLight, h.w);
    for (i, (x, r, t, a, d)) in [(-7.2f32, 3.0f32, 0.42f32, 7.0f32, Dab::Own), (-8.9, 2.7, 0.34, -9.0, Dab::Trim), (-10.3, 2.8, 0.40, 13.0, Dab::Rubber), (-11.8, 2.2, 0.30, -4.0, Dab::Joint)].into_iter().enumerate() {
        if !kept(k, 10 + i as i64) { continue }
        let o = h.to([x, 13.6 - r, 0.0]).turn(0.0, a, 5.0);
        let v: Vec<[f32; 5]> = (0..9).map(|j| { let g = j as f32 / 8.0 * TAU; [0.0, r * g.cos(), r * g.sin(), t * 1.5, t * 0.6] }).collect();
        grow(k, &o, &v, [0.0, 0.0, 0.0], 4, 1, d, o.w);
    }
    // somebody has let a face into it
    mien(k, [12, 13], [0.0, 0.0, 52.0, 52.0], &|u, v| h.p(stamped((0.5 - u) * 2.7, 1.0 - v * 2.0)));
}

fn frame(k: &mut Kit) {
    let u = k.k;
    let [c, p] = trunk_at(k, 13.6);
    let s = k.s;
    let part = Part::Torso;
    let sec = |r: f32| Kit::cast(s.torso(r), 0.30, 0.0);
    let at = |r: f32| { let q = s.torso(r); [(q.y - s.torso(0.0).y) / u, q.hw / u, q.hf / u, q.hb / u] };
    sockets(k, 2.0, 2.8);
    let g = guest(k);

    // ---- a chest without a front to it, and in the chest a glass
    let uv = Layer::Skin.uv(unwrap(part));
    let rows = [0.0f32, 0.9, OPEN[0], 3.3, 5.3, OPEN[1], 9.0, 10.0, 10.5];
    let t = |r: f32| if r < 0.1 { -0.9 * u } else if r > 10.4 { -u } else { 0.0 };
    k.b.loft(&rows, &sec, &t, &|_, _| c.w, uv, Some(&|i, r| !(i < 2 && r > OPEN[0] && r < OPEN[1])));
    k.lid_of(&sec(0.0), t(0.0), true, Dab::ShellLight, c.w);
    k.lid_of(&sec(10.5), t(10.5), false, Dab::ShellDark, c.w);
    spread(k, [6, 6], NICHE, c.w, Vec3::NEG_Z, &|a, v| {
        let q = sec(OPEN[0] + (OPEN[1] - OPEN[0]) * v);
        let d = (1.0 - (a * 2.0 - 1.0).abs().powf(4.0)) * (1.0 - (v * 2.0 - 1.0).abs().powf(4.0));
        Vec3::new((1.0 - a * 2.0) * (q.hw - q.ch), q.y, -q.hf + 6.6 * u * d)
    });
    let o = At { u: 0.84 * u, ..c.to([0.0, -4.9, -2.6]) };
    for y in [-3.5f32, 3.5] { o.hub(k, [0.0, y, 0.0], [0.0, 1.0, 0.0], 2.1, 0.5, 8, Dab::Trim, Dab::Trim) }
    for a in [0.6f32, 2.7, 4.8] { o.rod(k, [a.sin() * 1.8, -3.4, -a.cos() * 1.8], [a.sin() * 1.8, 3.4, -a.cos() * 1.8], 0.19, Dab::Trim) }
    const BULBS: [(f32, f32); 9] = [(3.2, 0.9), (2.9, 1.42), (1.9, 1.52), (0.8, 0.92), (0.0, 0.16), (-0.8, 0.92), (-1.9, 1.52), (-2.9, 1.42), (-3.2, 0.9)];
    spread(k, [8, 8], GLASS, o.w, Vec3::NEG_Z, &|a, v| { let (y, r) = BULBS[(v * 8.0).round() as usize]; let g = (a - 0.5) * std::f32::consts::PI; o.p([-g.sin() * r, y, -g.cos() * r]) });

    // (under it a plate. It was on the hammer, for whoever fed that)
    let [y, _, hf, _] = at(9.1);
    let f = c.to([0.0, y + 0.1, -hf - 1.55]).turn(-4.0, 0.0, 0.0);
    f.block(k, [0.0, 0.0, 0.0], [9.4, 5.0, 0.5], 0.16, Dab::ShellDark);
    f.say(k, "WAIT", [0.0, 0.1, -0.27], On::Front, 2.1, Dab::Trim);
    for (x, y) in [(-4.1f32, 1.9f32), (4.1, 1.9), (-4.1, -1.9), (4.1, -1.9)] { f.bolt(k, [x, y, -0.26], [0.0, 0.0, -1.0], 0.34, Dab::Bone) }

    // ---- springs for ribs, each with its eye to the front
    for i in 0..5 {
        let r = 1.7 + 1.66 * i as f32;
        let [y, hw, hf, hb] = at(r);
        for m in [-1.0f32, 1.0] {
            let f = c.flip(m);
            let v: Vec<[f32; 5]> = (0..8).map(|j| {
                let t = j as f32 / 7.0;
                let g = 0.03 + t * 2.86;
                let x = (hw + 0.45) * g.sin().abs().powf(0.55);
                let z = g.cos().signum() * g.cos().abs().powf(0.55) * if g.cos() > 0.0 { hb + 0.8 } else { hf + 0.9 };
                [x, y + 0.7 - 1.7 * t * t, z, 0.62, 0.20]
            }).collect();
            grow(k, &f, &v, [0.0, y, 0.0], 4, 1, if i % 2 == 0 { Dab::Second } else { Dab::JointDark }, f.w);
            let e = v[7];
            f.hub(k, [e[0] - 0.1, e[1], e[2] - 0.1], [0.0, 1.0, 0.0], 0.52, 1.5, 6, Dab::JointDark, Dab::Black);
        }
    }
    // ---- the block it all stands under, of oak, with two bands round it
    square(k, 0, |k| c.lathe(k, [0.0, 0.0, 0.2], &[(1.2, 3.2), (1.1, 4.5), (-2.4, 5.0), (-2.7, 4.2)], 10, Dab::Own));
    for (y, r) in [(0.4f32, 4.76f32), (-1.7, 5.05)] { c.lathe(k, [0.0, y, 0.2], &[(0.36, r - 0.03), (-0.36, r + 0.03)], 10, Dab::JointDark) }

    // ---- over his right shoulder the cylinder, on two legs, and what feeds it
    let x = 9.7 + g[0] * 0.8;
    for q in [[[1.6f32, -7.6f32, 5.4f32, 1.3f32, 0.8f32], [5.6, -1.6, 6.2, 1.2, 0.8], [8.4, 2.6, 4.6, 1.1, 0.8], [x, 4.0, 1.6, 1.3, 0.9]], [[3.4, -2.4, -4.6, 1.0, 0.7], [6.2, 0.6, -4.9, 1.0, 0.7], [8.4, 2.6, -3.6, 1.0, 0.7], [x, 3.6, -1.0, 1.2, 0.8]]] {
        grow(k, &c, &q, [4.0, -8.0, 0.0], 6, 2, Dab::Shell, c.w);
    }
    let y = c.to([x, 0.0, 0.2]);
    y.lathe(k, [0.0, 0.0, 0.0], &[(12.0, 0.9), (11.6, 1.8), (10.9, 2.3), (10.7, 3.2), (9.8, 3.2), (9.6, 2.5), (3.8, 2.5), (3.6, 3.2), (2.7, 3.2), (2.5, 1.6), (1.6, 1.4)], 10, Dab::Second);
    y.hub(k, [0.0, 0.2, 0.0], [0.0, 1.0, 0.0], 0.95, 4.0, 8, Dab::Joint, Dab::JointDark);
    y.block(k, [0.0, 7.0, -2.5], [3.6, 2.2, 0.3], 0.1, Dab::JointDark);
    y.say(k, "40CWT", [0.0, 7.0, -2.68], On::Front, 0.9, Dab::Trim);
    for i in 0..5 { let a = 0.5 + i as f32 * 1.2566; for h in [11.0f32, 4.0] { y.bolt(k, [a.sin() * 2.85, h, -a.cos() * 2.85], [0.0, 1.0, 0.0], 0.36, Dab::JointDark) } }
    grow(k, &y, &[[0.0, 9.0, 2.2, 0.6, 0.6], [-0.6, 9.6, 4.6, 0.6, 0.6], [-3.4, 6.4, 6.2, 0.6, 0.6], [-6.6, -1.0, 6.0, 0.6, 0.6], [-8.2, -7.6, 4.6, 0.6, 0.6]], [-6.0, 0.0, 0.0], 6, 2, Dab::Rust, c.w);

    // ---- a waist that goes in and out, and a spine of washers behind it
    let (cw, pw) = (c.w, p.w);
    let (y0, y1) = (k.s.torso(9.8).y, k.s.torso(14.2).y);
    k.cone2(Vec3::new(0.0, y0, 0.0), Vec3::new(0.0, y1, 0.0), 1.9 * u, 1.9 * u, 10, Dab::Joint, Dab::JointDark, cw, pw);
    ram(k, c.p([-2.9, -9.6, 1.0]), p.p([-2.9, -0.4, 1.0]), 0.8 * u, Dab::Second, cw, pw);
    ram(k, p.p([2.9, -0.4, 1.0]), c.p([2.9, -9.6, 1.0]), 0.8 * u, Dab::Second, pw, cw);
    for (x, z, b, r, d) in [(-1.6f32, -3.0f32, -1.2f32, 0.52f32, Dab::Rubber), (0.4, -3.4, 0.6, 0.62, Dab::Rubber), (1.9, -2.8, 1.8, 0.46, Dab::Rust), (-3.4, -1.6, -2.0, 0.44, Dab::Rubber)] {
        grow(k, &c, &[[x, -10.4, z + 0.8, r, r], [x + b * 0.5, -11.8, z - 0.5, r, r], [x + b * 0.8, -13.4, z - 0.6, r, r], [x + b * 0.4, -15.2, z + 0.8, r, r]], [0.0, -12.4, 0.0], 5, 2, d, pw);
    }
    let v: Vec<Vec3> = [0.6f32, 3.0, 6.0, 9.4, 12.0, 14.6].iter().map(|r| { let q = at(*r); c.p([0.0, q[0], if *r > 10.0 && *r < 13.6 { 3.6 } else { q[3] + 0.9 }]) }).collect();
    k.bellows(v[0], v[3], 1.5 * u, 0.55 * u, 7, &move |_| cw);
    k.bellows(v[3], v[5], 1.3 * u, 0.5 * u, 4, &move |t| blend(cw, pw, t));

    // ---- hips; on the one side the weights that keep him upright, on the other the slate
    case(k, part, [13.7, 17.4], cut(0.30, [0.30, 0.35], [0.8, 0.8]), &same, p.w, LIDS);
    p.block(k, [0.0, -0.4, 0.0], [11.2, 1.1, 8.2], 0.3, Dab::Second);
    let q = p.to([-5.2, 0.0, 4.4]);
    q.rod(k, [0.0, 0.4, 0.0], [0.0, -5.4, 0.0], 0.34, Dab::JointDark);
    for (i, r) in [2.6f32, 2.6, 2.2, 1.7].into_iter().enumerate() { if kept(k, 20 + i as i64) { q.turn(0.0, 26.0 * i as f32, 0.0).hub(k, [0.0, -4.7 + 1.1 * i as f32, 0.0], [0.0, 1.0, 0.0], r, 0.95, 10, if i == 1 { Dab::Rust } else { Dab::Second }, Dab::JointDark) } }
    let q = p.to([4.0, -0.2, -4.4]).turn(-2.0, -10.0, -3.0);
    square(k, 1, |k| for (x, l, z) in [(0.0f32, 5.6f32, 0.0f32), (0.7, 4.4, -0.24)] { q.wedge(k, [x, -l * 0.5, z], [2.0, l, 0.22], [1.25, 1.0], Dab::Own) });
    let q = p.to([-3.0, -0.8, -4.7]).turn(-3.0, 8.0, 3.0);
    q.block(k, [0.0, -3.2, 0.1], [5.4, 6.6, 0.5], 0.1, Dab::Own);
    let w = q.w;
    spread(k, [1, 1], SLATE, w, Vec3::NEG_Z, &|a, v| q.p([(0.5 - a) * 4.8, -3.2 + (0.5 - v) * 6.0, -0.18]));
    for x in [-2.2f32, 2.2] { q.rod(k, [x, 0.0, 0.0], [x * 0.7, 1.2, 0.3], 0.12, Dab::Wire) }
}

/// The arm that is the hammer's.
fn maul(k: &mut Kit) {
    let u = k.k;
    let [sh, el, _, ha] = arm_at(k);
    let [.., fi, th] = k.arm().upper;
    let fore = k.side() * k.made();
    let part = Part::Arm(k.side() as i8);
    drum(k, sh.o, 2.9 * u, 5.0 * u, sh.w);
    // a wheel with teeth that all lean one way: it goes up a click at a time, and he can leave it there. The click is somebody's finger
    let w = sh.to([0.0, 0.0, -2.3]);
    w.hub(k, [0.0, 0.0, -0.4], [0.0, 0.0, 1.0], 2.35, 0.7, 13, Dab::JointDark, Dab::JointDark);
    let (uv, jw) = (k.dab(Dab::JointDark), w.w);
    for i in 0..13 {
        let a = i as f32 / 13.0 * TAU;
        let v = |g: f32, r: f32, z: f32| V { p: w.p([(a + g).sin() * r, (a + g).cos() * r, z]), uv: uv + Vec2::new(1.0 + 1.6 * (r - 2.0), 2.0 + 8.0 * g), w: jw, c: WHITE };
        let (out, up) = (w.d([0.0, 0.0, -1.0]), w.d([a.sin(), a.cos(), 0.0]));
        side(k, [v(0.0, 2.2, -0.75), v(0.06, 3.15, -0.75), v(0.26, 2.72, -0.75), v(0.46, 2.2, -0.75)], out);
        side(k, [v(0.0, 2.2, -0.75), v(0.06, 3.15, -0.75), v(0.06, 3.15, -0.05), v(0.0, 2.2, -0.05)], w.d([-a.cos(), a.sin(), 0.0]));
        side(k, [v(0.06, 3.15, -0.75), v(0.46, 2.2, -0.75), v(0.46, 2.2, -0.05), v(0.06, 3.15, -0.05)], up);
    }
    w.hub(k, [0.0, 0.0, -0.85], [0.0, 0.0, 1.0], 1.0, 0.4, 8, Dab::Trim, Dab::Trim);
    grow(k, &w, &[[-0.5, -6.3, -0.7, 0.62, 0.60], [0.7, -5.4, -1.2, 0.60, 0.56], [1.5, -4.2, -1.2, 0.52, 0.48], [1.3, -2.9, -0.7, 0.24, 0.22]], [0.0, -3.0, 2.0], 6, 1, Dab::Bone, w.w);
    w.hub(k, [-0.6, -6.4, -0.6], [0.8, 0.6, -0.3], 0.86, 1.2, 8, Dab::Rust, Dab::Black);
    // two rams beside a bar
    if shell::open(&k.l) { grow(k, &el, &[[0.0, -0.8, 0.0, 1.6, 1.6], [0.0, -5.0, 0.0, 1.0, 1.0], [0.0, -9.0, 0.0, 1.3, 1.3]], [0.0, 0.0, -9.0], 6, 1, Dab::JointDark, el.w) }
    case(k, part, [2.4, 8.4], cut(0.30, [0.4, 0.5], [0.4, 0.4]), &|q: Sec, _| Sec { hw: q.hw * 0.72, ..q }, sh.w, LIDS);
    for z in [-1.9f32, 1.9] { ram(k, sh.p([1.3, -1.0, z]), el.p([1.3, -1.0, z]), 0.78 * u, Dab::Second, sh.w, el.w) }
    drum(k, el.o, 2.5 * u, 5.6 * u, el.w);
    case(k, part, [11.0, 19.0], cut(0.30, [0.6, 0.6], [0.5, 0.4]), &|q: Sec, r: f32| { let e = 0.6 * u * hill(r - 13.0, 2.2); Sec { hw: q.hw + e, hf: q.hf + e, hb: q.hb + e, ..q } }, el.w, LIDS);
    for y in [-2.0f32, -8.2] { el.hub(k, [0.0, y, 0.0], [0.0, 1.0, 0.0], if y > -4.0 { 3.3 } else { 2.7 }, 0.8, 10, Dab::Second, Dab::JointDark) }
    // the head of it. All over it he has scratched a line for each of them, in fives
    let m = ha;
    m.cone(k, [0.0, 1.4, 0.0], [0.0, -2.4, 0.0], 1.5, 1.7, 8, Dab::JointDark, Dab::Black);
    square(k, 0, |k| forging(k, &m, &[[-1.6, 2.5, 2.9, 0.2, 0.0, 0.0], [-3.0, 4.6, 5.2, 0.4, 0.0, 0.0], [-5.0, 4.85, 5.45, 0.2, 0.0, 0.0], [-7.6, 4.75, 5.35, 0.2, 0.0, 0.0], [-10.4, 4.85, 5.45, 0.4, 0.0, 0.0], [-11.4, 5.3, 6.0, 0.7, 0.0, 0.0]], 16, 1, Dab::Own));
    m.hull(k, [0.0, -3.7, 0.0], &[[0.6, 5.05, 5.7, 0.0, 0.0], [-0.6, 5.1, 5.8, 0.0, 0.0]], 0.30, Dab::Rust);
    for x in [-3.0f32, 0.0, 3.0] { m.bolt(k, [x, -3.7, -5.72], [0.0, 0.0, -1.0], 0.44, Dab::Bone) }
    // (it has spread where it strikes, and hangs over there, and has begun to split. That is the only part of it that shines)
    let from = k.b.v.len();
    forging(k, &m, &[[-11.3, 5.2, 5.9, 0.7, 0.0, 0.0], [-12.1, 6.0, 6.7, 1.3, 0.0, 0.0], [-12.9, 6.2, 6.9, 1.7, 0.2, 0.0], [-13.5, 5.7, 6.4, 0.9, 0.2, 0.0], [-13.9, 5.0, 5.7, 0.2, 0.2, 0.0]], 18, 2, Dab::Joint);
    for (g, l) in [(0.5f32, 1.3f32), (1.25, 0.8), (2.3, 1.4), (3.5, 1.0), (4.4, 0.9), (5.6, 1.1)] {
        let (s, c) = (g.sin(), -g.cos());
        let e = (s.abs().powf(5.0) + c.abs().powf(5.0)).powf(-0.2);
        let o = |r: f32, y: f32, w: f32, t: f32| [s * e * (5.9 + r), y, c * e * (6.6 + r), w, t];
        grow(k, &m, &[o(-0.4, -12.9, 1.1, 0.4), o(0.5 * l, -12.6, 0.9, 0.30), o(0.8 * l, -11.9, 0.6, 0.22), o(0.5 * l, -11.3, 0.12, 0.10)], [0.0, -8.0, 0.0], 4, 1, Dab::Joint, m.w);
    }
    let (y0, y1) = (m.p([0.0, -14.0, 0.0]).y, m.p([0.0, -11.2, 0.0]).y);
    shade(k, from, &|p| { let t = 0.34 + 0.44 * (1.0 - (p.y - y0) / (y1 - y0)).clamp(0.0, 1.0); [t * 0.94, t * 0.97, t] });
    // and in the middle of that a hollow, that nobody cut. It is what they had in common
    // (the right way up when he holds it before him)
    let (uv, w) = (k.dab(Dab::Own), m.w);
    const N: usize = 16;
    let at = |i: usize, j: usize| -> V {
        let (x, z) = (1.0 - 2.0 * j as f32 / N as f32, 1.0 - 2.0 * i as f32 / N as f32);
        let r = visage::oval(x, z, 1.0, 1.0, 3.0);
        let (x, z, r) = (x / r.max(1.0), z / r.max(1.0), r.min(1.0));
        let a = x.abs();
        let (nose, eyes, mouth) = (hill(x, 0.10) * hill(z - 0.06, 0.24), hill(a - 0.33, 0.14) * hill(z - 0.24, 0.08), hill(x, 0.24) * hill(z + 0.40, 0.055));
        let deep = 0.62 * (1.0 - (r / 0.84).powi(2)).max(0.0) + (0.34 * nose - 0.22 * eyes - 0.20 * mouth) * (1.0 - r / 0.84).max(0.0).sqrt();
        let rim = 1.05 * (1.0 - ((r - 0.88) / 0.12).clamp(0.0, 1.0));
        // (it goes in where a face comes out, and it is so smooth that one takes it for one)
        let g = if r > 0.84 { 0.92 } else { (0.34 + 0.26 * (1.0 - r) + 0.46 * nose + 0.16 * hill(a - 0.40, 0.16) * hill(z + 0.06, 0.16) + 0.16 * hill(x, 0.2) * hill(z + 0.62, 0.10) - 0.42 * eyes - 0.44 * mouth).clamp(0.10, 1.0) };
        V { p: m.p([0.2 + 4.6 * z, -13.86 - rim + deep, -5.2 * x]), uv: uv + Vec2::new((i % 7) as f32, (j % 7) as f32), w, c: [(g * 238.0) as u8, (g * 244.0) as u8, (g * 255.0) as u8, 255] }
    };
    for i in 0..N { for j in 0..N { side(k, [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], m.d([0.0, -1.0, 0.0])) } }
    // somebody who was in the way of it, and she has not come off since. Her hair went all ways
    let w = m.w;
    spread(k, [7, 5], FLAT, w, Vec3::NEG_Z, &|a, v| { let (x, y) = (1.0 - a * 2.0, 1.0 - v * 2.0); m.p([x * 4.5, -7.6 + y * 3.15, -5.80 - 0.24 * (1.0 - x * x) * (1.0 - y * y) - 0.18 * hill(x, 0.10) * hill(y + 0.1, 0.4) + 1.5 * (x.abs() - 0.70).max(0.0)]) });
    let lies = |x: f32, y: f32| -> P { let over = (x.abs() - 4.3).max(0.0); [x.clamp(-4.3, 4.3) + x.signum() * over.min(0.75), y, -5.66 + (over - 0.4).max(0.0)] };
    for i in 0..14 {
        let (n, m1) = (i as f32, if i % 2 == 0 { 1.0f32 } else { -1.0 });
        // (it was long, and parted, and lies to either side of her as it did when she lay down)
        let (g, out) = (0.42 + 0.085 * n, 4.55 + 0.16 * n + 0.25 * (n * 2.7).sin());
        let low = -11.2 + 1.5 * (n * 1.9).sin().abs() - 0.7 * (n * 0.9).cos();
        let v: Vec<[f32; 5]> = [(g.cos() * 3.7, -7.6 + g.sin() * 3.0, 0.34), (out * 0.98, -6.3 + 0.12 * n, 0.46), (out * 1.02, -8.6, 0.42), (out * 0.94 + 0.3 * (n * 1.3).sin(), low, 0.10)].into_iter().map(|(x, y, w)| {
            let q = lies(x * m1, y);
            [q[0], q[1], q[2] - 0.02 * n, w, 0.10]
        }).collect();
        grow(k, &m, &v, [0.0, -7.6, 0.0], 3, 1, Dab::Black, m.w);
    }
    // on the other side of it a hand, as flat as a leaf, and one can see that it was pushing
    const PALM: [&[u8; 15]; 16] = [
        b".....#.........", b"..#..##..#.....", b"..##.##.##.....", b"..##.##.##..#..", b"...#.##.##.##..", b"...##.#.#..##..", b"#...#.###.##...", b"##..######.#...",
        b".##..######....", b"..##.######....", b"...########....", b"....######.....", b".....#####.....", b".....####......", b"......###......", b"......##.......",
    ];
    if kept(k, 3) {
        let (r, up) = m.read(On::Out);
        k.cutout(m.p([5.06, -7.6, 0.2]), r, up, 0.40 * u, (15, 16), &|x, y| (PALM[y as usize][x as usize] == b'#').then_some(Dab::Bone), m.w);
    }
    // and the hand it had. It has never let go
    let f = m.on(fi);
    let from = k.b.v.len();
    m.hull(k, [1.6, -0.7, 0.0], &[[1.8, 0.7, 1.4, 0.0, 0.0], [0.8, 1.0, 2.1, 0.0, 0.0], [-0.7, 1.0, 2.4, 0.0, 0.0], [-1.3, 0.7, 2.1, 0.0, 0.0]], 0.40, Dab::Bone);
    for i in 0..4 {
        let z = (-1.80 + 1.2 * i as f32) * fore;
        let l = [0.94f32, 1.0, 0.96, 0.86][i];
        grow(k, &f, &[[2.1, -1.3, z, 0.56, 0.52], [2.0, -2.5, z * 1.06, 0.60, 0.56], [0.4, -3.1 * l, z * 1.14, 0.54, 0.50], [-1.5, -2.8 * l, z * 1.10, 0.48, 0.44], [-2.4, -1.8 * l, z, 0.24, 0.22]], [0.0, -1.4, z], 6, 1, Dab::Bone, f.w);
    }
    let t = m.on(th);
    grow(k, &t, &[[1.4, 0.3, -1.8 * fore, 0.62, 0.56], [0.4, -0.3, -2.8 * fore, 0.60, 0.54], [-1.2, -0.6, -2.6 * fore, 0.52, 0.48], [-2.4, -0.7, -1.5 * fore, 0.24, 0.22]], [0.0, -0.4, 0.0], 6, 1, Dab::Bone, t.w);
    shade(k, from, &|_| [0.92, 0.84, 0.76]);
}

/// And the one he steadies them with.
fn kind(k: &mut Kit) {
    let u = k.k;
    let [sh, el, _, ha] = arm_at(k);
    let [.., fi, th] = k.arm().upper;
    let fore = k.side() * k.made();
    k.hub(sh.o, Vec3::X, 1.5 * u, 3.2 * u, 10, Dab::Rubber, Dab::Black, sh.w);
    // (three springs have hold of the joint, as a hand has of a ball)
    for (z, l, d) in [(-1.9f32, 0.9f32, Dab::JointDark), (0.0, 1.06, Dab::Second), (1.9, 0.9, Dab::JointDark)] {
        grow(k, &sh, &[[-2.2, 1.9 * l, z * 0.8, 0.62, 0.26], [0.0, 2.7 * l, z, 0.80, 0.24], [2.0 * l, 1.9 * l, z * 1.05, 0.82, 0.22], [2.9 * l, -0.4, z, 0.70, 0.20], [2.5 * l, -2.4, z * 0.7, 0.22, 0.12]], [0.0, 0.0, 0.0], 4, 2, d, sh.w);
    }
    sh.cone(k, [0.2, 0.9, 0.0], [0.2, -2.4, 0.0], 1.9, 1.2, 8, Dab::Shell, Dab::ShellDark);
    grow(k, &sh, &[[0.0, -1.0, 0.0, 1.2, 1.2], [0.1, -4.6, 0.0, 0.70, 0.70], [0.0, -8.6, 0.0, 0.66, 0.66], [0.0, -10.8, 0.0, 1.0, 1.0]], [0.0, 0.0, -9.0], 6, 1, Dab::JointDark, sh.w);
    ram(k, sh.p([0.0, -1.4, 1.5]), el.p([0.0, -0.8, 1.4]), 0.44 * u, Dab::Second, sh.w, el.w);
    grow(k, &sh, &[[0.4, -1.2, -1.3, 0.36, 0.36], [0.6, -4.4, -1.6, 0.62, 0.5], [0.2, -10.2, -1.0, 0.24, 0.24]], [0.0, -5.0, 0.0], 5, 2, Dab::Rubber, sh.w);
    drum(k, el.o, 1.35 * u, 3.4 * u, el.w);
    for (x, z, d) in [(0.6f32, -0.5f32, Dab::JointDark), (-0.5, 0.6, Dab::Joint)] {
        let from = k.b.v.len();
        grow(k, &el, &[[x, -0.6, z, 0.62, 0.62], [x, -4.2, z, 0.38, 0.38], [x * 0.6, -8.8, z * 0.6, 0.46, 0.46]], [0.0, -5.0, 0.0], 6, 1, d, el.w);
        shade(k, from, &|_| [0.82; 3]);
    }
    // a cuff, starched
    square(k, 0, |k| {
        el.hull(k, [0.0, -8.0, 0.0], &[[1.1, 1.05, 1.15, 0.0, 0.0], [0.9, 1.30, 1.40, 0.0, 0.0], [-0.9, 1.45, 1.55, 0.0, 0.0], [-1.0, 1.2, 1.3, 0.0, 0.0]], 0.46, Dab::Own);
    });
    el.hub(k, [1.45, -8.3, 0.0], [1.0, 0.0, 0.0], 0.24, 0.24, 6, Dab::Trim, Dab::Trim);
    // a hand that was made to pour tea
    let h = ha.to([0.0, 0.5, 0.0]);
    square(k, 0, |k| {
        h.hull(k, [0.0, 0.0, 0.0], &[[0.0, 0.42, 0.60, 0.0, 0.0], [-0.5, 0.52, 0.84, 0.0, 0.0], [-1.9, 0.48, 1.20, 0.0, 0.0], [-2.3, 0.36, 1.10, 0.0, 0.0]], 0.40, Dab::Own);
        let f = h.on(fi);
        for i in 0..4 {
            let z = (-0.90 + 0.60 * i as f32) * fore;
            let l = [0.90f32, 1.0, 0.95, 0.76][i];
            grow(k, &f, &[[0.0, -2.2, z, 0.26, 0.26], [0.12, -3.2 * (0.3 + 0.7 * l), z * 1.10, 0.25, 0.24], [0.02, -4.2 * (0.2 + 0.8 * l), z * 1.16, 0.23, 0.21], [-0.3, -5.1 * (0.15 + 0.85 * l), z * 1.18, 0.10, 0.10]], [-3.0, -3.0, z], 5, 1, Dab::Own, f.w);
        }
        let t = h.on(th);
        grow(k, &t, &[[-0.1, -0.8, -0.8 * fore, 0.30, 0.28], [-0.4, -1.9, -1.5 * fore, 0.28, 0.26], [-0.7, -2.9, -1.8 * fore, 0.24, 0.22], [-0.9, -3.7, -1.8 * fore, 0.10, 0.10]], [3.0, -2.0, 0.0], 5, 1, Dab::Own, t.w);
    });
    for i in 0..4 { let z = (-0.90 + 0.60 * i as f32) * fore; h.on(fi).hub(k, [0.02, -2.32, z], [0.0, 1.0, 0.0], 0.29, 0.16, 6, Dab::Trim, Dab::Trim) }
    // the time, in the palm of it
    let w = h.w;
    h.hub(k, [-0.62, -1.7, 0.0], [1.0, 0.0, 0.0], 1.05, 0.4, 10, Dab::Trim, Dab::Trim);
    spread(k, [1, 1], DIAL, w, h.d([-1.0, 0.0, 0.0]), &|a, v| h.p([-0.86, -1.7 + (0.5 - v) * 1.9, (a - 0.5) * 1.9]));
    h.eye(k, [-0.6, -0.4, 0.0], [1.0, 0.0, 0.0], 0.34, 0.14, 5, Dab::Trim);
    grow(k, &h, &[[-0.6, -0.2, 0.0, 0.10, 0.10], [-0.9, 0.7, 0.5, 0.10, 0.10], [-0.4, 1.7, 1.4, 0.10, 0.10], [0.6, 1.9, 1.3, 0.10, 0.10]], [0.0, 0.0, 0.0], 4, 1, Dab::Trim, h.w);
}

/// The leg he stands on when he lifts it: a cylinder between two plates, a rod as thick as an arm, and round that a spring.
fn column(k: &mut Kit) {
    let u = k.k;
    let [hi, kn, an, ft] = leg_at(k);
    let part = Part::Leg(k.side() as i8);
    drum(k, hi.o, 2.1 * u, 5.0 * u, hi.w);
    case(k, part, [2.0, 11.2], cut(0.44, [0.6, 0.5], [0.6, 0.5]), &|q: Sec, _| Sec { hw: q.hw * 0.92, hf: q.hf * 0.92, hb: q.hb * 0.92, ..q }, hi.w, LIDS);
    square(k, 0, |k| {
        for (y, r) in [(-1.5f32, 3.1f32), (-7.6, 3.2)] { forging(k, &hi, &[[y + 0.6, r - 0.3, r - 0.2, 0.2, 0.0, 0.0], [y + 0.3, r, r + 0.1, 0.3, 0.0, 0.0], [y - 0.6, r, r + 0.1, 0.4, 0.0, 0.0], [y - 0.8, r - 0.4, r - 0.3, 0.2, 0.0, 0.0]], 12, y as i64, Dab::Own) }
    });
    for (x, z) in [(-2.3f32, -2.3f32), (2.3, -2.3), (-2.3, 2.3), (2.3, 2.3)] {
        hi.rod(k, [x, -1.6, z], [x, -8.0, z], 0.42, Dab::Joint);
        hi.bolt(k, [x, -0.8, z], [0.0, 1.0, 0.0], 0.62, Dab::JointDark);
    }
    // what pulls it straight again, down the back of it
    square(k, 1, |k| {
        let w = kn.w;
        for (x, r) in [(-1.3f32, 1.15f32), (1.2, 1.3)] { grow(k, &hi, &[[x * 0.7, 0.4, 2.2, 0.5, 0.5], [x, -3.6, 3.7, r, r * 0.9], [x * 1.1, -7.6, 3.4, r * 0.7, r * 0.6], [x * 0.9, -11.2, 2.5, 0.5, 0.5], [x * 0.5, -13.6, 2.0, 0.3, 0.3]], [0.0, -5.0, 0.0], 6, 1, Dab::Own, w) }
    });
    drum(k, kn.o, 2.1 * u, 5.4 * u, kn.w);
    // (a cap to the knee, that has knelt on things)
    let from = k.b.v.len();
    square(k, 0, |k| kn.hull(k, [0.0, 0.2, -1.9], &[[2.4, 1.1, 0.5, 0.0, 0.7], [1.3, 2.1, 1.1, 0.0, 0.0], [-0.9, 2.2, 1.2, 0.0, 0.0], [-2.6, 1.0, 0.5, 0.0, 0.5]], 0.44, Dab::Own));
    let y0 = kn.p([0.0, 0.0, 0.0]).y;
    shade(k, from, &|p| { let t = 1.0 - 0.09 * (p.y - y0).abs() / u; [t, t, t] });
    kn.lathe(k, [0.0, 0.0, 0.0], &[(-1.0, 1.9), (-2.2, 2.3), (-3.0, 2.3), (-3.2, 3.0), (-4.0, 3.0), (-4.2, 1.9)], 10, Dab::Shell);
    k.cone(kn.p([0.0, -4.0, 0.0]), an.p([0.0, 0.4, 0.0]), 1.25 * u, 1.25 * u, 8, Dab::Joint, Dab::JointDark, kn.w);
    let from = k.b.v.len();
    k.coil(kn.p([0.0, -4.3, 0.0]), an.p([0.0, 1.0, 0.0]), 1.95 * u, 3.0, 0.62 * u, Dab::Rust, kn.w);
    shade(k, from, &|_| [0.52, 0.50, 0.52]);
    ram(k, hi.p([3.6, -1.2, 0.2]), kn.p([3.4, -3.4, 0.2]), 1.0 * u, Dab::Second, hi.w, kn.w);
    // a foot like the foot of a press: it leaves a ring wherever he has stood
    let f = ft.to([0.0, 0.0, -0.7]);
    square(k, 0, |k| forging(k, &f, &[[3.9, 1.9, 1.9, 0.2, 0.0, 0.0], [2.7, 2.2, 2.2, 0.3, 0.0, 0.0], [1.9, 3.6, 3.6, 0.4, 0.0, 0.0], [1.6, 4.3, 4.3, 0.5, 0.0, 0.0], [0.5, 4.5, 4.5, 0.4, 0.0, 0.0], [0.0, 4.3, 4.3, 0.0, 0.0, 0.0]], 14, 5, Dab::Own));
    for i in 0..5 {
        let a = f.turn(0.0, 36.0 + 72.0 * i as f32, 0.0);
        a.wedge(k, [0.0, 2.5, -2.9], [0.5, 1.9, 2.2], [1.0, 1.6], Dab::JointDark);
        f.turn(0.0, 72.0 * i as f32, 0.0).bolt(k, [0.0, 1.75, -3.6], [0.0, 1.0, 0.0], 0.50, Dab::Rust);
    }
}
/// And the other. It was too long for whoever had it before, and he was asked to wait for that as well: it is a leg, in irons.
fn lent(k: &mut Kit) {
    let u = k.k;
    let [hi, kn, an, ft] = leg_at(k);
    drum(k, hi.o, 1.7 * u, 4.6 * u, hi.w);
    // a bone, and what is on it
    grow(k, &hi, &[[0.0, -0.4, 0.0, 1.5, 1.5], [0.5, -3.4, -0.4, 0.85, 0.85], [0.3, -7.0, -0.2, 0.85, 0.85], [0.0, -9.9, 0.0, 1.6, 1.5]], [0.0, 0.0, -9.0], 6, 1, Dab::JointDark, hi.w);
    square(k, 1, |k| {
        for v in [
            [[0.9f32, -0.8f32, -1.3f32, 0.5f32], [1.5, -4.2, -2.0, 1.35], [0.8, -8.0, -1.6, 0.75], [0.3, -10.2, -1.5, 0.4]], [[-0.7, -1.0, -1.2, 0.5], [-1.2, -4.8, -1.8, 1.15], [-0.6, -8.4, -1.5, 0.65], [0.0, -10.2, -1.5, 0.4]],
            [[0.8, -0.8, 1.4, 0.5], [1.3, -4.6, 2.0, 1.30], [0.9, -8.6, 1.6, 0.6], [0.7, -10.6, 1.3, 0.35]], [[-0.8, -0.8, 1.3, 0.5], [-1.2, -5.0, 1.8, 1.10], [-0.8, -8.8, 1.5, 0.5], [-0.6, -10.6, 1.3, 0.35]],
        ] { grow(k, &hi, &v.map(|q| [q[0], q[1], q[2], q[3], q[3] * 0.86]), [0.0, -5.0, 0.0], 6, 1, Dab::Own, hi.w) }
        for v in [
            [[0.7f32, -0.8f32, 1.5f32, 0.4f32], [1.1, -3.0, 2.0, 1.05], [0.4, -6.0, 1.2, 0.45], [0.1, -8.6, 1.1, 0.26]], [[-0.7, -0.8, 1.5, 0.4], [-1.0, -3.4, 1.9, 0.95], [-0.4, -6.2, 1.2, 0.40], [-0.1, -8.6, 1.1, 0.26]],
        ] { grow(k, &kn, &v.map(|q| [q[0], q[1], q[2], q[3], q[3] * 0.86]), [0.0, -4.0, 0.0], 6, 1, Dab::Own, kn.w) }
    });
    drum(k, kn.o, 1.5 * u, 3.6 * u, kn.w);
    k.cone(kn.p([0.0, -0.8, -0.3]), an.p([0.0, 0.3, 0.0]), 1.05 * u, 0.78 * u, 8, Dab::Joint, Dab::JointDark, kn.w);
    // the irons: a bar down either side of it, straps, and a key to do them up a little further every day
    for m in [-1.0f32, 1.0] {
        let x = m * 2.75;
        grow(k, &hi, &[[x * 0.9, -0.6, 0.0, 0.62, 0.22], [x, -5.0, 0.0, 0.62, 0.22], [x * 0.92, -10.2, 0.0, 0.62, 0.22]], [0.0, -5.0, 0.0], 4, 1, Dab::Rust, hi.w);
        grow(k, &kn, &[[x * 0.92, -0.2, 0.0, 0.58, 0.20], [x * 0.82, -4.4, 0.0, 0.54, 0.20], [x * 0.62, -8.6, 0.0, 0.50, 0.20]], [0.0, -4.0, 0.0], 4, 1, Dab::Rust, kn.w);
        k.hub(kn.p([x * 0.98, 0.0, 0.0]), Vec3::X, 1.05 * u, 0.5 * u, 8, Dab::JointDark, Dab::Trim, kn.w);
        hi.bolt(k, [x * 1.08, -2.4, 0.0], [m, 0.0, 0.0], 0.34, Dab::Bone);
        hi.bolt(k, [x * 1.08, -7.4, 0.0], [m, 0.0, 0.0], 0.34, Dab::Bone);
    }
    for (a, y, x, z) in [(&hi, -2.4f32, 2.75f32, 2.6f32), (&hi, -7.4, 2.65, 2.4), (&kn, -3.4, 2.30, 2.3)] { a.lathe(k, [0.0, y, 0.0], &[(0.62, (x + z) * 0.5), (0.5, (x + z) * 0.5 + 0.14), (-0.5, (x + z) * 0.5 + 0.14), (-0.62, (x + z) * 0.5)], 10, Dab::SecondDark) }
    hi.block(k, [0.6, -2.4, -2.9], [1.3, 1.5, 0.3], 0.1, Dab::Trim);
    hi.rod(k, [0.6, -2.4, -2.9], [0.6, -2.4, -3.7], 0.2, Dab::Trim);
    hi.eye(k, [0.6, -2.4, -4.2], [0.0, 1.0, 0.0], 0.5, 0.2, 6, Dab::Trim);
    // and it ends in a crutch
    let f = ft.to([0.0, 0.0, -0.4]);
    f.lathe(k, [0.0, 0.0, 0.0], &[(3.8, 1.0), (3.4, 1.6), (2.2, 1.7), (1.9, 2.5), (1.2, 2.9)], 10, Dab::Shell);
    f.lathe(k, [0.0, 0.0, 0.0], &[(1.3, 3.0), (0.9, 3.3), (0.2, 3.4), (0.0, 3.2)], 10, Dab::Rubber);
    for i in 0..4 { f.turn(0.0, 45.0 + 90.0 * i as f32, 0.0).wedge(k, [0.0, 2.0, -2.0], [0.4, 1.3, 1.4], [1.0, 1.6], Dab::JointDark) }
}

pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let oil = Rgb::hex(0x14161A);
    let n = |k: u64, x: i32, y: i32, a: f32, b: f32| tile_value(seed ^ k, x as f32 / a, y as f32 / b, 64);
    let body = |part: Part, p: Pt| -> Ink {
        // plate that has been wiped with an oily rag for sixty years; what has run down it since; and rust, wherever the rag does not get to
        let i = Ink::new(t.shell.mix(oil, (1.5 * (n(0x50, p.g, p.y, 2.0, 16.0) - 0.42) + 0.8 * (n(0x52, p.g, p.y, 7.0, 6.0) - 0.5)).clamp(0.0, 0.8)), Stuff::Enamel).lit((n(0x51, p.g, p.y, 1.5, 24.0) - 0.5) * 2.0);
        let i = if n(0x53, p.g, p.y, 4.0, 5.0) + 0.3 * n(0x54, p.g, p.y, 1.3, 1.6) > 0.98 { Ink::new(Rgb::hex(0x52301F).mix(i.c, 0.35), Stuff::Metal) } else { i };
        match part {
            Part::Torso if p.y < 21 => if p.y == 18 || p.f == 2 && p.a() == 9 { i.seam(0.6) } else if rivet(p.g, p.y - 3, 5) == 1 { i.lit(1.8) } else { i },
            Part::Leg(_) => if (5..21).contains(&p.y) && p.g.rem_euclid(6) == 0 { i.lit(-1.6) } else if (5..21).contains(&p.y) && p.g.rem_euclid(6) == 1 { i.lit(1.3) } else { i },
            _ => i,
        }
    };
    let made = if q.l.seat.arm() == seat.arm() { q.l.seat } else { seat };
    let pics = |x: i32, y: i32| -> Option<Ink> {
        let lies = |r: [i32; 4]| (r[0]..r[0] + r[2]).contains(&x) && (r[1]..r[1] + r[3]).contains(&y);
        match made {
            Seat::Torso if lies(NICHE) => Some(niche(x, y)),
            Seat::Torso if lies(SLATE) => slate(seed, x - SLATE[0], y - SLATE[1]),
            Seat::Torso if lies(GLASS) => Some(glass(seed, x - GLASS[0], y - GLASS[1])),
            Seat::ArmR if lies(FLAT) => flat(seed, x, y),
            Seat::ArmL if lies(DIAL) => dial(x, y),
            _ => None,
        }
    };
    let cloth = |i: usize, x: i32, y: i32| -> Option<Ink> {
        Some(match seat {
            Seat::Torso if i == 0 => ink(0x5E4834, Stuff::Timber).lit(if x % 5 == 0 { -1.8 } else if x % 5 == 1 { 0.8 } else { 0.0 }),
            Seat::Torso if i == 1 => ink(0xD8D2C6, Stuff::Cloth).lit(if x % 4 == 0 { -1.2 } else { 0.4 } - if y > 12 { 1.6 } else { 0.0 }),
            Seat::ArmL | Seat::ArmR => if made == Seat::ArmR { scale(seed, x, y, t.shell, true) } else { ink(0xE4DED4, Stuff::Porcelain).lit(-0.05 * y as f32) },
            // strands, in a skin that is wet
            Seat::LegL | Seat::LegR if i == 1 => ink(0x3A2C2A, Stuff::Rubber).lit(if x % 3 == 0 { -1.7 } else if x % 3 == 1 { 1.0 } else { 0.0 } - x as f32 * 0.07 + if y % 9 == 0 { -1.2 } else { 0.0 }),
            _ => scale(seed ^ i as u64, x, y, t.shell, false),
        })
    };
    coat(c, q, seat, Stuff::Enamel, if seat == Seat::Head { (0xD8D0C4, Stuff::Porcelain) } else if seat.arm() { (0x9AA2AC, Stuff::Metal) } else { (0x3A2A20, Stuff::Timber) }, &body, &pics, &cloth);
}
/// What is behind the glass: a small lamp, so that he can see how much there is left.
fn niche(x: i32, y: i32) -> Ink {
    let (fx, fy) = ((x as f32 - 13.5) / 14.0, (y as f32 - 20.5) / 21.0);
    let k = (1.0 - fx.hypot(fy * 0.8) * 1.05).clamp(0.0, 1.0);
    let v = [0x0E0D0Eu32, 0x2A1E16, 0x6E4A28, 0xC89048, 0xFFD8A0].map(Rgb::hex);
    let q = k * 3.99;
    let c = v[q as usize].lerp(v[(q as usize + 1).min(4)], q.fract());
    // (slats behind it, and the lamp shows between them)
    if y % 5 == 0 || k < 0.10 { Ink::new(c.scale(0.4), Stuff::Lamp) } else { Ink::new(c, Stuff::Lamp) }
}
/// How long each of them took. He has struck the others out: he only wants to know when they begin.
fn slate(seed: u64, x: i32, y: i32) -> Option<Ink> {
    let chalk = |k: f32| Some(ink(0xD8D8D0, Stuff::Cloth).lit(-k));
    const ROWS: [&str; 5] = ["41 38", "44 40", "39 52", "40 41", "40"];
    let (j, r) = (y - 2, (y - 2).div_euclid(7));
    if (0..5).contains(&r) {
        let (cx, cy) = (x - if r == 4 { 11 } else { 5 }, j.rem_euclid(7));
        if written(ROWS[r as usize], cx, cy) && hash01(seed, &[x as i64, y as i64]) > 0.08 { return chalk(if r == 4 { 0.0 } else { 0.8 }) }
        // a line through each, and two under the last
        if r < 4 && cy == 2 + (x % 7) / 4 && (3..27).contains(&x) && hash01(seed, &[x as i64, r as i64, 7]) > 0.25 { return chalk(1.6) }
        if r == 4 && (cy == 6 || cy == 5 && x % 2 == 0) && (9..21).contains(&x) { return chalk(0.4) }
    }
    Some(ink(0x24282C, Stuff::Cloth).lit(if tile_value(seed ^ 5, x as f32 / 6.0, y as f32 / 2.5, 64) > 0.68 { 1.2 } else { 0.0 }))
}
/// It is ground small, and it is white, and there is a little blue in it, and one does not want to know what that was.
fn glass(seed: u64, x: i32, y: i32) -> Ink {
    let u = (x as f32 - 14.5) / 15.0;
    let sand = |deep: f32| { let h = hash01(seed, &[x as i64, y as i64, 3]); Ink::new(if h > 0.965 { Rgb::hex(0x4A7AB0) } else if h < 0.04 { Rgb::hex(0x8A3A3A) } else { Rgb::hex(0xE8DCC8).scale(0.72 + 0.2 * h - 0.16 * deep) }, Stuff::Lamp) };
    let (top, heap) = (9.0 + 1.6 * (1.0 - u * u), 24.0 - 3.4 * (1.0 - u.abs()));
    if y < 15 && y as f32 > top { return sand(u.abs()) }
    if y as f32 > heap { return sand(u.abs()) }
    if (15..25).contains(&y) && u.abs() < 0.10 { return sand(0.0) }
    // glass: one sees the lamp through it, and at the edge one sees the glass
    let k = 1.0 - u.abs();
    if u.abs() > 0.80 { Ink::new(Rgb::hex(0xA8B8B8).scale(0.55), Stuff::Lamp) } else if (0.42..0.54).contains(&-u) { Ink::new(Rgb::hex(0xFFF4DC), Stuff::Lamp) } else { Ink::new(Rgb::hex(0x3A2A1C).lerp(Rgb::hex(0xD8A060), k * k), Stuff::Lamp) }
}
/// Iron with its scale on: black, brown where that has come off, and oil in whatever is deep. If he has kept the score on it, there is a line for each of them, and he
/// strikes the fifth across.
fn scale(seed: u64, x: i32, y: i32, shell: Rgb, score: bool) -> Ink {
    let n = |k: u64, a: f32, b: f32| tile_value(seed ^ k, x as f32 / a, y as f32 / b, 64);
    let (big, small) = (n(0x61, 5.0, 4.0), n(0x62, 1.7, 1.9));
    let i = if big > 0.72 && small > 0.4 { Ink::new(Rgb::hex(0x4A3022).mix(shell, 0.45), Stuff::Metal) } else { Ink::new(shell.mix(Rgb::hex(0x0C0D0F), (1.5 * (0.62 - big)).clamp(0.0, 0.72)), Stuff::Enamel) }.lit((small - 0.5) * 2.0);
    if !score { return i }
    // (two of them to a square, clear of where that is turned back)
    let (row, gy) = (y.div_euclid(7), y.rem_euclid(7));
    let h = |a: i32, k: i64| hash01(seed, &[a as i64, row as i64, k]);
    let four = (2..=8).contains(&x) && x % 2 == 0 && (1 + (h(x, 1) * 1.6) as i32..=4 + (h(x, 2) * 1.9) as i32).contains(&gy);
    let fifth = (0..=10).contains(&x) && gy == (4.6 - x as f32 * 0.32) as i32;
    if row < 2 && (four || fifth) && small < 0.74 { ink(0x787A78, Stuff::Metal).lit(-0.5 - small) } else { i }
}
/// Somebody, two hands across and as thick as a coin. She had one eye shut, and still has.
fn flat(seed: u64, x: i32, y: i32) -> Option<Ink> {
    const F: [&[u8; 28]; 20] = [
        b"........hhhhhhhhhhhh........", b".....hhhhhhhhhhhhhhhhhh.....", b"...hhhhhhaaahhhhhhhhhhhhh...", b"..hhhhaaaaaaahhhhaaaahhhhh..", b".hhhaaaaaaaaaaaaaaaacaahhhh.", b".hhaaaaaaaaaaaaaaaacaaaaahh.", b"ohaabbbbbaaaaaaaaacabbbbaaho", b"oaabbbbbbbaaaaaaacabbbbbbbao",
        b"oaalllllllaaaaaacaalllllllao", b"oaaalalalaaaaaacaallewpewlao", b"oaaaaaaaaaaaaacabaalewwelaao", b".oaaaaaaaaaaacaaabaaalllaaco", b".oaaaaaaaaaacaaabbaaaaaacca.", b"..oaaaaaaaccaannbnnaaaccaao.", b"..oaaaaaccaaaaaaaaaaaaaaaa..", b"...occccaaartttttraaaaaaao..",
        b"...oaaaaaaarmmmmmraaaaaao...", b"....oaaaaaaarrrrraaaaaao....", b"......oooaaaaaaaaaaoo.......", b".........ooo..oooo..........",
    ];
    let c = *F.get(y as usize)?.get(x as usize)?;
    let base = Rgb::hex(0xCFC6BA);
    // (it has been oiled with the rest)
    let dirt = (1.5 * (tile_value(seed ^ 0xF1A7, x as f32 / 5.0, y as f32 / 4.0, 64) - 0.45)).clamp(0.0, 0.6);
    let skin = |k: f32| Ink::new(base.mix(Rgb::hex(0x3A3430), dirt), Stuff::Porcelain).lit(k);
    Some(match c {
        b'a' => skin((hash01(seed, &[x as i64 / 3, y as i64 / 2]) - 0.5) * 1.1),
        b'b' => skin(-1.5),
        b'o' => skin(-3.0),
        b'h' => ink(0x1E1614, Stuff::Cloth).lit(if (x * 2 + y) % 5 == 0 { 1.6 } else { 0.0 }),
        b'c' => ink(0x2A2624, Stuff::Porcelain),
        b'l' => ink(0x1E1816, Stuff::Porcelain),
        b'e' => ink(0xE8E4DC, Stuff::Glass),
        b'w' => ink(0x5E7A8A, Stuff::Glass),
        b'p' | b'm' => ink(0x0C0A0A, Stuff::Glass),
        b'n' => skin(-3.6),
        b'r' => ink(0x8A6E66, Stuff::Porcelain),
        b't' => ink(0xB8B0A0, Stuff::Porcelain),
        _ => return None,
    })
}
/// It has one hand, and goes round once in a minute.
fn dial(x: i32, y: i32) -> Option<Ink> {
    let (dx, dy) = (x as f32 - 6.5, y as f32 - 6.5);
    let d = dx.hypot(dy);
    if d > 7.0 { return None }
    let a = dx.atan2(-dy).rem_euclid(TAU) / TAU;
    let hand = (dx * 0.86 + dy * 0.50).abs() < 0.7 && dx * -0.50 + dy * 0.86 > -1.0 && d < 5.4;
    Some(if hand { ink(0x9A2420, Stuff::Enamel) } else if d > 5.2 && (a * 12.0).fract() < 0.34 { ink(0x1C1E22, Stuff::Enamel) } else { ink(0xEDE8DA, Stuff::Enamel) })
}

/// A plate of steel, struck once and rubbed bright, with the face on it of somebody who can wait. It opens along two lines, and along a third; and when he is pleased the
/// third goes on for longer than there is a mouth.
pub fn face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let t = m.tints();
    let steel = t.shell.mix(Rgb::hex(0xA8B0B8), 0.52);
    let dead = Rgb::hex(0x101114);
    let glow = |k: f32| -> Rgb { let v = [0x3A2414u32, 0xA0662E, 0xF0B060, 0xFFE0AC, 0xFFFAEE].map(Rgb::hex); let q = k.clamp(0.0, 1.0) * 3.99; v[q as usize].lerp(v[(q as usize + 1).min(4)], q.fract()) };
    let mut c = Canvas::filled(FACE, FACE, steel);
    for y in 0..FACE {
        for x in 0..FACE {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let a = (fx - 26.0).abs();
            // the block over it keeps the light off his brow; what stands out is bright
            let roof = ((fy - 3.0) / 15.0).clamp(0.0, 1.0);
            let bright = 0.34 * hill(fx - 24.6, 2.2) * hill(fy - 24.0, 7.0) + 0.24 * hill(a - 13.0, 5.0) * hill(fy - 29.5, 3.4) + 0.22 * hill(a, 5.0) * hill(fy - 48.0, 2.4) + 0.20 * hill(a, 7.0) * hill(fy - 43.6, 1.4) + 0.16 * hill(a - 10.0, 6.0) * hill(fy - 15.0, 2.0);
            let deep = 0.44 * hill(a - 10.5, 7.0) * hill(fy - 19.0, 2.4) + 0.40 * hill(fx - 28.4, 1.6) * hill(fy - 27.0, 6.0) + 0.46 * hill(a, 3.4) * hill(fy - 34.0, 1.5) + 0.30 * hill(a, 6.0) * hill(fy - 46.0, 1.0) + 0.55 * ((a - 19.0) / 7.0).clamp(0.0, 1.0);
            let n = tile_value(m.seed ^ 0x9A, x as f32 / 7.0, y.div_euclid(2) as f32 / 1.6, 64) - 0.5;
            c.set(x, y, steel.scale(((0.36 + 0.64 * roof) * (1.0 + bright - deep + 0.10 * n)).max(0.1)));
        }
    }
    for i in 0..2 {
        let (cx, cy) = (if i == 0 { 15.0f32 } else { 37.0 }, 22.5f32);
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let burn = if l.gone(m) == i as i32 { 0.0 } else { l.power };
        let (wrath, woe) = (l.slant[i].max(0.0), (-l.slant[i]).max(0.0));
        // how far the line is open: hardly, as a rule
        let wide = (0.30 + 1.6 * (l.lid[i] - 1.0)).clamp(0.12, 1.0) * (l.lid[i] * 1.4).clamp(0.0, 1.0);
        let curve = 1.6 + 2.2 * l.smile.max(0.0);
        for y in 12..33 {
            for x in (cx as i32 - 9)..(cx as i32 + 10) {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let u = dx / 8.0;
                if u.abs() > 1.0 { continue }
                let arch = (1.0 - u * u).max(0.0);
                let low = curve * (0.45 - arch * if l.smile > 0.45 { 1.0 } else { -0.5 }) + 0.7 * u * out;
                let up = low - (0.5 + 6.6 * wide) * arch.powf(0.7) + 3.4 * wrath * (0.2 - u * out).max(0.0) * arch.sqrt() + 2.6 * woe * (0.2 + u * out).max(0.0) * arch.sqrt();
                if dy >= up && dy <= low + 0.4 && l.lid[i] > 0.10 {
                    let (px, py) = (dx - l.gaze[0] * 3.2, dy - (up + low) * 0.5 + l.gaze[1] * 1.4);
                    let q = px.hypot(py * 0.9);
                    let r = 1.9 - 0.5 * l.fear;
                    if q < r && wide > 0.42 { light(&mut c, x, y, dead, dead, 0.1) } else { light(&mut c, x, y, glow(0.62 + 0.30 * (1.0 - u.abs()) - 0.4 * (q / 9.0) + 0.2 * l.fear), dead, burn) }
                } else if (dy - low - 0.9).abs() < 0.8 || l.lid[i] <= 0.10 && (dy - low).abs() < 0.6 {
                    c.over(x, y, dead, 0.72);
                } else if (dy - up + 0.9).abs() < 0.6 {
                    c.over(x, y, Rgb::hex(0xE8EEF4), 0.40);
                } else if (dy - up + 4.6).abs() < 0.7 && u.abs() < 0.86 {
                    c.over(x, y, dead, 0.34);
                }
            }
        }
    }
    // the line of his mouth. One corner of it goes first
    let glad = ((l.smile - 0.30) * 1.45).clamp(0.0, 1.0);
    let half = 7.6 + 1.6 * l.wide + 11.0 * glad + 2.0 * l.teeth;
    let gap = 5.6 * l.open + 2.2 * glad + 0.8 * l.fear;
    for x in 1..51 {
        let u = (x as f32 + 0.5 - 26.0) / half;
        if u.abs() >= 1.0 { continue }
        let side = if u > 0.0 { 1.0 } else { 0.62 + 0.38 * glad };
        let mid = 41.0 - (l.smile * 2.0 + 0.5) * u.abs().powf(1.6) * side - 8.6 * glad * u.abs().powf(2.2) + 1.6 * glad;
        let round = (1.0 - u.abs().powf(2.4)).max(0.0).sqrt();
        let tall = gap * 0.5 * round;
        for y in 26..FACE {
            let v = y as f32 + 0.5 - mid;
            if v.abs() < tall + 0.55 {
                // (small and even, and rather a lot of them)
                let tooth = l.teeth > 0.45 || glad > 0.25;
                let edge = v.abs() > tall - 1.9;
                if tall < 0.7 && !tooth { c.set(x, y, dead) }
                else if tooth && edge && x.rem_euclid(3) != 0 && tall > 0.9 { c.set(x, y, Rgb::hex(0xD8D4C8).scale(if v < 0.0 { 1.0 } else { 0.76 })) }
                else { light(&mut c, x, y, glow(0.44 + 0.30 * l.open - 0.2 * u.abs()), dead, l.power) }
            } else if v < 0.0 && v > -tall - 2.4 {
                c.over(x, y, Rgb::hex(0xE8EEF4), 0.16 * (1.0 - u.abs()));
            } else if v > 0.0 && v < tall + 1.8 {
                c.over(x, y, Rgb::hex(0xE8EEF4), 0.34 * (1.0 - u.abs()));
            }
        }
    }
    // where the two halves of the die met
    for y in 0..FACE { if hash01(m.seed, &[y as i64 / 2, 5]) < 0.55 && !(34..48).contains(&y) { c.over(26, y, dead, 0.20) } }
    visage::wear(&mut c, m, st, false);
    if l.tears > 0.05 {
        for (i, x) in [13i32, 38].into_iter().enumerate() { visage::run_down(&mut c, m, x, 25, 6 + ((l.clock * 1.2 + i as f32 * 0.5).fract() * 12.0) as i32, Rgb::hex(0x16181C), 80 + i as i64) }
    }
    c
}
