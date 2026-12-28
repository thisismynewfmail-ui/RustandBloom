//! Bodkin, who sews them up again.
//!
//! There were eleven of them on one table, and enough good in the lot for one. She has kept a number on every piece, so that
//! she can say whose it is, and she does. What she has under her skull-cap is a cushion for her pins; what she wears instead
//! of a skirt is the ribs of all eleven, on one backbone; and in the skirt, on a few threads, there is the one of them who
//! did not agree.

use super::snips::{bent, handled, horn, leaf, seen, tint};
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
use crate::rng::hash01;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

/// A dressmaker's dummy, as high as anybody.
pub static MOULD: Mould = Mould {
    torso: &[[0.0, 3.2, 2.1, 2.3], [1.5, 5.0, 2.8, 3.0], [4.2, 5.2, 3.6, 3.2], [7.5, 4.3, 3.1, 2.8], [10.6, 2.8, 2.2, 2.3], [12.0, 2.8, 2.2, 2.4], [14.5, 4.0, 2.8, 3.2], [17.5, 4.4, 3.0, 3.5], [20.0, 3.6, 2.6, 3.0]],
    arm: &[[0.0, 1.35, 1.5], [3.0, 1.45, 1.6], [8.6, 1.20, 1.35], [9.5, 1.05, 1.15], [11.0, 1.40, 1.55], [14.0, 1.45, 1.6], [19.0, 1.05, 1.15], [20.0, 0.95, 1.05]],
    leg: &[[0.0, 1.9, 2.0, 2.0, 2.6], [2.0, 2.0, 2.1, 2.1, 2.6], [6.0, 1.8, 1.9, 1.9, 2.6], [11.5, 1.4, 1.5, 1.5, 2.6], [12.5, 1.3, 1.3, 1.3, 2.6], [15.0, 1.6, 1.5, 1.8, 2.6], [20.0, 1.4, 1.3, 1.5, 2.6], [24.5, 1.0, 1.0, 1.0, 2.6], [26.0, 1.0, 1.0, 1.0, 2.6]],
    head: [7.8, 9.8, 8.0], shoulder: 40.2, hip: 24.4, crotch: 22.6, knee: 13.0, ankle: 2.6, joint: 1.7, elbow: 10.6, wrist: 18.2, hand: 4.6, reach: 6.9, foot: [7.0, 3.2], neck: 1.5,
};

/// A pin: where it goes in, which way it stands, how long it is, and the colour of the glass on the end of it.
fn pin(k: &mut Kit, at: Vec3, way: Vec3, long: f32, u: f32, col: [u8; 3], w: W) {
    let e = at + way * long;
    horn(k, &[at, e], &[0.10 * u; 2], (3, 1), (Vec3::X, 1.0), Dab::Joint, &move |_| w);
    let n = k.b.v.len();
    square(k, 1, |k| horn(k, &[e - way * 0.32 * u, e, e + way * 0.32 * u], &[0.02 * u, 0.36 * u, 0.02 * u], (5, 1), (Vec3::X, 1.0), Dab::Own, &move |_| w));
    tint(k, n, col);
}
const GLASS: [[u8; 3]; 6] = [[236, 70, 60], [246, 206, 90], [120, 190, 226], [250, 246, 236], [110, 196, 140], [60, 54, 66]];

pub fn part(k: &mut Kit) {
    let from = k.b.v.len();
    match k.seat {
        Seat::Head => head(k),
        Seat::Torso => trunk(k),
        Seat::ArmL | Seat::ArmR => arm_of(k),
        Seat::LegL | Seat::LegR => leg_of(k),
    }
    handled(k, from, 0.50);
    if k.seat == Seat::Torso { one_more(k) }
}

/// How her face is bent: a row of it from the brow down to the chin, five places across, and how far each of them stands
/// out.
const FEATURES: [([f32; 5], f32, [f32; 5]); 6] = [
    ([4.5, 2.5, 0.0, -2.5, -4.5], 8.6, [-2.6, -4.5, -5.0, -4.5, -2.6]),
    ([4.7, 2.6, 0.0, -2.6, -4.7], 6.9, [-2.4, -4.6, -5.2, -4.6, -2.4]),
    ([4.7, 2.3, 0.0, -2.3, -4.7], 4.9, [-2.2, -4.2, -5.7, -4.2, -2.2]),
    ([4.4, 2.4, 0.0, -2.4, -4.4], 3.5, [-2.1, -4.7, -6.2, -4.7, -2.1]),
    ([3.7, 2.1, 0.0, -2.1, -3.7], 1.9, [-2.0, -4.6, -5.3, -4.6, -2.0]),
    ([2.4, 1.5, 0.0, -1.5, -2.4], 0.2, [-2.0, -3.9, -4.7, -3.9, -2.0]),
];

fn head(k: &mut Kit) {
    let h = head_at(k);
    neck_end(k, 2.2);
    let w = h.w;
    // the back of a head, and a face on the front of that
    h.hull(k, [0.0, 0.0, 0.6], &[[8.9, 4.3, 3.9, 0.0, 0.2], [6.0, 4.7, 4.3, 0.0, 0.3], [3.0, 4.2, 3.8, 0.0, 0.2], [0.6, 2.6, 2.6, 0.0, -0.2]], 0.44, Dab::Shell);
    let n = FACE as f32;
    let at = |i: usize, j: usize| { let (x, y, z) = FEATURES[i]; V { p: h.p([x[j], y, z[j]]), uv: Vec2::new(((4.8 - x[j]) / 9.6).clamp(0.01, 0.99) * n, ((8.6 - y) / 8.6).clamp(0.01, 0.99) * n), w, c: WHITE } };
    for i in 0..5 { for j in 0..4 { k.f.quad(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)) } }
    for m in [-1.0f32, 1.0] { for (y, x, z) in [(7.6f32, 4.62f32, -2.5f32), (5.7, 4.74, -2.3), (4.1, 4.60, -2.1), (2.5, 4.05, -2.0)] { thread(k, &[h.p([m * (x - 0.12), y, z - 0.7]), h.p([m * (x + 0.10), y - 0.35, z + 0.9])], 0.075, &move |_| w) } }
    // it has been sawn round, and not by anybody who was going to look at it again
    let rim: Vec<Vec3> = (0..=12).map(|i| { let g = i as f32 / 12.0 * TAU; h.p([g.sin() * 4.5, 8.8 + [0.0, 0.5, -0.2, 0.3][i % 4], 0.4 - g.cos() * 4.7]) }).collect();
    horn(k, &rim, &[0.55 * h.u; 13], (4, 1), (Vec3::Y, 1.3), Dab::Own, &move |_| w);
    // needles that are threaded already, on the side where she can get at them
    for (x, z, long) in [(-4.6f32, 1.4f32, 8.6f32), (-4.7, 2.6, 6.6), (4.6, 2.2, 7.4)] {
        let (a, b) = if x < 0.0 { (B::LockL1, B::LockL2) } else { (B::LockR1, B::LockR2) };
        let way = move |t: f32| if t < 0.4 { W::mix(B::Head, a, t * 2.5) } else { W::mix(a, b, (t - 0.4) * 1.7) };
        let e = h.p([x * 1.10, 8.6 - long, z]);
        thread(k, &[h.p([x, 8.8, z]), h.p([x * 1.08, 8.6 - long * 0.5, z]), e], 0.07, &way);
        horn(k, &[e + Vec3::Y * 0.5 * h.u, e - Vec3::Y * 0.4 * h.u, e - Vec3::Y * 3.0 * h.u], &[0.10 * h.u, 0.18 * h.u, 0.02 * h.u], (4, 1), (Vec3::X, 1.0), Dab::Joint, &move |_| W::one(b));
    }
    // one ear. On the other side they found nothing to sew it to
    h.to([4.75, 5.0, 0.2]).turn(0.0, 0.0, 10.0).hull(k, [0.0, 0.0, 0.0], &[[1.3, 0.22, 0.5, 0.0, 0.3], [0.9, 0.42, 0.95, 0.0, 0.2], [-0.4, 0.40, 0.75, 0.0, 0.0], [-1.3, 0.22, 0.4, 0.0, -0.3]], 0.44, Dab::ShellLight);
    h.hub(k, [-4.75, 5.0, 0.4], [1.0, 0.0, 0.0], 0.85, 0.3, 8, Dab::ShellDark, Dab::Black);
    for i in 0..4 { let y = 4.1 + 0.6 * i as f32; thread(k, &[h.p([-4.92, y, -0.5]), h.p([-4.92, y + 0.3, 1.3])], 0.07, &move |_| w) }
    // (somebody has written on the back of it whose it was)
    h.say(k, &k.serial(4), [0.4, 5.6, 5.28], On::Back, 1.6, Dab::Second);
    // two halves of a cushion, in lobes, and a cord drawn tight between them
    let c = h.p([0.0, 8.8, 0.4]);
    let ring = |i: usize| -> Vec<Vec3> {
        let (y, r) = [(-0.2f32, 4.0f32), (1.3, 4.6), (2.9, 4.2), (4.0, 2.7), (4.4, 0.7)][i];
        (0..16).map(|j| {
            let g = j as f32 / 16.0 * TAU;
            let l = if j % 2 == 0 { 0.90 } else { 1.06 } * if j % 8 == 0 { 0.86 } else { 1.0 };
            let part = 0.9 * (1.0 - (g.sin().abs() / 0.36).min(1.0)) * (i as f32 / 4.0).min(1.0);
            c + Vec3::new(g.sin() * r * l, y - part - if j % 2 == 0 { 0.22 } else { 0.0 }, -g.cos() * r * l * 1.04) * h.u
        }).collect()
    };
    square(k, 0, |k| {
        let uv = k.dab(Dab::Own);
        for i in 0..4 {
            let (a, b) = (ring(i + 1), ring(i));
            for j in 0..16 {
                let e = (j + 1) % 16;
                let v = |p: Vec3, x: f32, y: f32| V { p, uv: uv + Vec2::new(x, y), w, c: WHITE };
                let (x, y) = ((j % 2) as f32 * 3.3, (3 - i) as f32 * 1.7);
                k.b.quad(v(a[e], x, y), v(b[e], x, y + 1.7), v(b[j], x + 3.3, y + 1.7), v(a[j], x + 3.3, y));
            }
        }
    });
    for i in 0..17 {
        if !kept(k, 10 + i as i64) { continue }
        let q = |j: i64| hash01(k.l.seed as u64 ^ 0x91A5, &[i as i64, j]);
        let (a, up) = ((i as f32 * 0.618).fract() * TAU, 0.08 + 0.90 * ((i as f32 + 0.5) / 17.0));
        let way = Vec3::new(a.sin() * (1.0 - up * up).sqrt(), up, a.cos() * (1.0 - up * up).sqrt()).normalize();
        let (long, col) = (2.6 + 2.8 * q(2), GLASS[(q(3) * 5.99) as usize]);
        pin(k, c + (Vec3::Y * 1.3 + way * Vec3::new(4.0, 2.7, 4.1)) * h.u, way, long * h.u, h.u, col, w);
    }
}

/// Where one is on the outside of her trunk: so many rows down, so far round it (0 and 2 are the corners of her front, their
/// right one first, 6 and 8 those of her back), and so far off it.
fn on(k: &Kit, r: f32, g: f32, off: f32) -> Vec3 {
    let v = Kit::cast(k.s.torso(r), 0.36, 0.0).ring(off * k.k);
    let (i, f) = (g.rem_euclid(12.0) as usize, g.rem_euclid(1.0));
    v[i].lerp(v[(i + 1) % 12], f)
}
/// A piece of somebody, cut out and laid on: between these rows and so far round, its lower edge pulled over by `skew`.
fn piece(k: &mut Kit, [r0, r1]: [f32; 2], [g0, g1]: [f32; 2], skew: f32, off: f32, d: Dab, w: W) {
    let n = ((g1 - g0).ceil() as usize + 1).max(3);
    let v: Vec<Vec<Vec3>> = (0..3).map(|i| { let t = i as f32 * 0.5; (0..n).map(|j| {
        let x = j as f32 / (n - 1) as f32;
        // one corner of it has never lain flat
        let up = if i == 2 && j == if skew > 0.0 { n - 1 } else { 0 } { 0.60 } else if i == 1 { 0.16 } else { 0.0 };
        on(k, r0 + (r1 - r0) * t + 0.35 * (x - 0.5) * skew, g0 + (g1 - g0) * x + skew * t * 0.4, off + up)
    }).collect() }).collect();
    let from = k.b.v.len();
    leaf(k, &v, 0.30 * k.k, [d, Dab::Black], None, &|_| w);
    // (what was in it has come out along the cut, and dried)
    let cut: Vec<Vec3> = v.iter().enumerate().flat_map(|(i, r)| r.iter().enumerate().filter(move |(j, _)| i != 1 || *j == 0 || *j == n - 1).map(|(_, p)| *p)).collect();
    for q in &mut k.b.v[from..] {
        if cut.iter().any(|c| (*c - q.p).length_squared() < 1e-6) { for (a, b) in q.c.iter_mut().zip([148u16, 128, 112]) { *a = (*a as u16 * b / 255) as u8 } }
    }
}
/// Thread: from one place to another and on, with light going along it.
fn thread(k: &mut Kit, p: &[Vec3], r: f32, w: &dyn Fn(f32) -> W) {
    horn(k, p, &vec![r * k.k; p.len()], (3, if p.len() > 2 { 2 } else { 1 }), (Vec3::Z, 1.0), Dab::Glow, w);
}
/// What holds two edges together: so many stitches from the one to the other, there and back.
fn lace(k: &mut Kit, a: [Vec3; 2], b: [Vec3; 2], n: usize, w: W) {
    for i in 0..n {
        if !kept(k, 70 + i as i64) { continue }
        let t = (i as f32 + 0.5) / n as f32;
        let (p, q) = (a[0].lerp(a[1], t), b[0].lerp(b[1], (t + if i % 2 == 0 { 0.45 } else { -0.45 } / n as f32).clamp(0.0, 1.0)));
        let o = (q - p) * 0.18;
        thread(k, &[p - o, q + o], 0.085, &|_| w);
    }
}
/// A reel, with somebody's colour on it, along `axis`.
fn reel(k: &mut Kit, c: Vec3, axis: Vec3, r: f32, long: f32, col: [u8; 3], w: W) {
    let u = k.k;
    let a = axis.normalize_or(Vec3::Y) * long * 0.5 * u;
    let n = k.b.v.len();
    square(k, 1, |k| k.cone(c + a * 0.8, c - a * 0.8, r * 0.82 * u, r * 0.82 * u, 6, Dab::Own, Dab::Own, w));
    tint(k, n, col);
    for s in [-1.0f32, 1.0] { k.hub(c + a * s * 0.92, axis, r * u, 0.18 * u, 6, Dab::Second, Dab::SecondDark, w) }
}

fn trunk(k: &mut Kit) {
    let u = k.k;
    let [c, p] = trunk_at(k, 11.4);
    if shell::open(&k.l) {
        trunk_bones(k, Works::Scrap);
    }
    let (cw, pw) = (c.w, p.w);
    // ---- something black, that was poured in to fill it
    case(k, Part::Torso, [0.0, 11.2], cut(0.36, [0.8, 0.7], [0.4, 0.2]), &same, cw, [Dab::Rubber, Dab::Black]);
    case(k, Part::Torso, [11.2, 18.0], cut(0.36, [0.4, 0.2], [0.6, 0.5]), &same, pw, [Dab::Rubber, Dab::Black]);
    sockets(k, 1.4, 1.9);
    // ---- and what was laid over that, piece by piece
    let q = |k: &mut Kit, n: usize, f: &dyn Fn(&mut Kit)| square(k, n, |k| f(k));
    piece(k, [0.9, 6.0], [-1.4, 0.72], 0.4, 0.22, Dab::Shell, cw);
    q(k, 2, &|k| piece(k, [0.6, 5.0], [1.22, 3.5], -0.3, 0.26, Dab::Own, cw));
    piece(k, [6.7, 10.9], [-0.7, 1.55], 0.5, 0.20, Dab::Second, cw);
    q(k, 3, &|k| piece(k, [5.7, 10.6], [2.0, 4.5], 0.3, 0.24, Dab::Own, cw));
    piece(k, [6.6, 10.8], [9.3, 10.9], -0.4, 0.22, Dab::ShellLight, cw);
    piece(k, [0.7, 6.6], [5.2, 7.5], 0.3, 0.24, Dab::Shell, cw);
    q(k, 3, &|k| piece(k, [1.2, 5.8], [7.9, 9.9], -0.3, 0.22, Dab::Own, cw));
    piece(k, [7.2, 10.9], [4.9, 8.8], 0.3, 0.20, Dab::ShellDark, cw);
    piece(k, [11.9, 16.6], [-1.0, 1.3], 0.3, 0.20, Dab::Shell, pw);
    q(k, 2, &|k| piece(k, [12.0, 16.9], [1.8, 4.4], -0.3, 0.22, Dab::Own, pw));
    piece(k, [11.8, 16.8], [4.9, 8.6], 0.2, 0.20, Dab::Second, pw);
    piece(k, [12.0, 16.4], [9.1, 10.6], 0.2, 0.22, Dab::ShellDark, pw);
    let e = |k: &Kit, r: [f32; 2], g: [f32; 2]| [on(k, r[0], g[0], 0.42), on(k, r[1], g[1], 0.42)];
    for (r, a, b, n) in [
        ([0.9f32, 5.2f32], [0.62f32, 0.82f32], [1.30f32, 1.18f32], 7usize), ([6.8, 10.4], [1.66, 1.86], [2.05, 2.15], 6),
        ([1.4, 6.2], [7.62, 7.72], [7.92, 7.8], 6), ([7.6, 10.6], [8.96, 9.0], [9.25, 9.3], 4), ([12.4, 16.2], [1.36, 1.46], [1.78, 1.66], 5),
    ] {
        let (x, y) = (e(k, r, a), e(k, r, b));
        lace(k, x, y, n, if r[0] > 11.0 { pw } else { cw });
    }
    for (r0, r1, g, n, w) in [(5.8f32, 6.8f32, [-0.8f32, 1.2f32], 6usize, cw), (5.1, 5.9, [2.0, 3.6], 5, cw), (6.6, 7.4, [5.4, 7.4], 5, cw), (10.7, 12.0, [-0.6, 1.2], 6, cw), (10.7, 12.0, [2.2, 4.0], 4, cw)] {
        let (x, y) = (e(k, [r0; 2], g), e(k, [r1; 2], g));
        lace(k, x, y, n, w);
    }
    // ---- a neck in rings, off three people, and a tape round it, as she left it. She has no need of the figures
    for (y, r, h, d) in [(0.1f32, 1.95f32, 0.9f32, Dab::Second), (1.0, 1.55, 0.7, Dab::Rubber), (1.7, 1.62, 0.6, Dab::ShellLight)] { c.hub(k, [0.0, y, 0.25], [0.0, 1.0, 0.0], r, h, 10, d, Dab::Black) }
    for i in 0..6 { let g = i as f32 / 6.0 * TAU; let v = |a: f32, y: f32| c.p([(g + a).sin() * 1.80, y, 0.25 + (g + a).cos() * 1.80]); thread(k, &[v(0.0, 0.35), v(0.35, 1.5)], 0.08, &|_| cw) }
    let lay = |k: &Kit, r: f32, g: f32, x: f32| on(k, r, g, 0.72) + Vec3::X * x * u;
    let tape: Vec<[Vec3; 2]> = vec![
        [lay(k, 7.4, 0.42, 0.55), lay(k, 7.3, 0.42, -0.55)], [lay(k, 3.6, 0.30, 0.6), lay(k, 3.8, 0.30, -0.5)],
        [c.p([3.2, 0.2, -1.6]), c.p([2.5, 0.5, -2.2])], [c.p([2.9, 0.9, 0.6]), c.p([2.0, 1.2, 0.2])], [c.p([1.2, 0.9, 2.9]), c.p([0.9, 1.4, 1.9])],
        [c.p([-1.6, 0.8, 2.8]), c.p([-1.2, 1.3, 1.9])], [c.p([-3.0, 0.7, 0.4]), c.p([-2.1, 1.1, 0.0])], [c.p([-2.6, 0.2, -2.4]), c.p([-3.3, -0.1, -1.6])],
        [lay(k, 4.2, 1.52, 0.5), lay(k, 4.0, 1.52, -0.6)], [lay(k, 9.0, 1.20, 0.7), lay(k, 8.7, 1.26, -0.5)],
        [lay(k, 13.4, 0.62, 0.5), lay(k, 13.2, 0.70, -0.6)], [lay(k, 16.8, 0.36, 0.4), lay(k, 16.9, 0.44, -0.7)],
    ];
    for v in tape.windows(2) {
        let rows: Vec<Vec<Vec3>> = v.iter().map(|p| p.to_vec()).collect();
        leaf(k, &rows, 0.10 * u, [Dab::ShellLight, Dab::ShellLight], Some([26, 21, 8, 12]), &|q| if q.y > p.o.y + 1.0 * u { cw } else { pw });
    }
    // ---- eleven ribs, and what they are all on
    let back = [p.p([0.0, -1.6, 3.2]), p.p([0.0, -6.0, 5.4]), p.p([0.0, -12.0, 6.9]), p.p([0.0, -18.0, 7.6]), p.p([0.0, -21.4, 9.4])];
    horn(k, &back, &[0.42 * u, 0.42 * u, 0.38 * u, 0.32 * u, 0.24 * u], (4, 1), (Vec3::X, 1.0), Dab::Rubber, &move |_| pw);
    for i in 0..10 {
        let t = i as f32 / 9.0 * 4.0;
        let (a, dir) = (bent(&back, t), (bent(&back, (t + 0.1).min(4.0)) - bent(&back, (t - 0.1).max(0.0))).normalize());
        let g = 1.0 - 0.06 * i as f32;
        k.hub(a, dir, 0.95 * g * u, 1.2 * u, 6, Dab::Own, Dab::Black, pw);
        horn(k, &[a, a + (Vec3::Z * 1.7 - Vec3::Y * 0.4) * g * u, a + (Vec3::Z * 2.3 - Vec3::Y * 1.5) * g * u], &[0.5 * g * u, 0.32 * g * u, 0.03 * u], (4, 1), (Vec3::X, 0.6), Dab::Own, &move |_| pw);
    }
    for i in 0..11 {
        if !kept(k, 40 + i as i64) { continue }
        let m = if i % 2 == 0 { -1.0f32 } else { 1.0 };
        let t = 0.35 + 3.25 * i as f32 / 10.0;
        let (a, r) = (bent(&back, t), 5.0 + 4.6 * (i as f32 / 10.0).powf(0.8));
        let y = (a.y - p.o.y) / u;
        let b = p.flip(m);
        let v = [a, b.p([r * 0.66, y + 0.3, a.z / u * 0.72]), b.p([r, y - 0.9, 0.0]), b.p([r * 0.80, y - 2.2, -r * 0.72]), b.p([r * 0.36, y - 2.6, -r * 0.98])];
        horn(k, &v, &[0.55, 0.52, 0.48, 0.42, 0.16].map(|q| q * u), (4, 2), (Vec3::Y, 1.6), [Dab::Own, Dab::JointDark, Dab::Own, Dab::Joint, Dab::Own, Dab::Rust][i % 6], &move |_| pw);
        // (whose it was)
        let o = bent(&v, 2.55);
        let t = At { o, q: Quat::from_rotation_y(-m * 0.7) * rz(m * 6.0), ..b };
        t.rod(k, [0.0, 0.0, -0.5], [0.0, -0.7, -0.6], 0.05, Dab::Joint);
        t.decal(k, [0.0, -1.5, -0.62], On::Front, 1.7, [26 + (i as i32 % 6) * 10, (i as i32 / 6) * 10, 10, 10]);
        t.decal(k, [0.0, -1.5, -0.58], On::Back, 1.7, [26 + (i as i32 % 6) * 10, (i as i32 / 6) * 10, 10, 10]);
    }
    // ---- what she has by her, for whoever may come: rolled up, as stuff is, and some of it still has a number on it
    let b = c.to([0.6, -4.6, 5.0 + guest(k)[1] * 0.5]).turn(0.0, 0.0, -27.0);
    for (i, (x, z, r, up, long, d)) in [(-1.3f32, 0.0f32, 1.25f32, 1.2f32, 15.0f32, Dab::ShellLight), (1.2, 0.2, 1.10, 2.4, 13.4, Dab::SecondDark), (0.0, 1.6, 1.15, 0.2, 14.2, Dab::Shell)].into_iter().enumerate() {
        if !kept(k, 30 + i as i64) { continue }
        b.cone(k, [x, up + long * 0.5, z], [x, up - long * 0.5, z], r, r * 0.94, 8, d, Dab::Black);
        for e in [0.5f32, -0.5] { b.hub(k, [x, up + (long + 0.06) * e, z], [0.0, 1.0, 0.0], r * 0.66, 0.12, 8, d, Dab::Black); b.hub(k, [x, up + (long + 0.16) * e, z], [0.0, 1.0, 0.0], r * 0.36, 0.14, 6, d, d) }
        thread(k, &[b.p([x + r, up + 2.0, z]), b.p([x + r * 0.8, up - 2.6, z + r * 0.7])], 0.075, &|_| cw);
    }
    for y in [3.4f32, -2.8] { b.block(k, [0.0, y, 0.5], [5.4, 0.8, 4.4], 0.3, Dab::Second) }
}

/// And one more, who hangs in the skirt, as low as the threads go, and looks up at whoever comes. That one is kept clean.
fn one_more(k: &mut Kit) {
    let (u, [_, p]) = (k.k, trunk_at(k, 11.4));
    let pw = p.w;
    let f = At { w: W::mix(B::Pelvis, B::FlapF, 0.7), ..p };
    let z = |x: f32, y: f32| -2.4 * (1.0 - (x * x) * 0.85).max(0.0).sqrt() - if x == 0.0 && (y + 0.18).abs() < 0.2 { 1.1 } else { 0.0 };
    let o = f.to([-0.3, -17.6, -3.9]).turn(-22.0, 8.0, 7.0);
    let rows: Vec<Vec<Vec3>> = [(1.0f32, 0.62f32), (0.62, 0.94), (0.18, 1.0), (-0.18, 0.98), (-0.62, 0.78), (-1.0, 0.34)].iter().map(|(y, w)| [1.0f32, 0.5, 0.0, -0.5, -1.0].iter().map(|x| o.p([x * w * 3.1, y * 4.0, z(x * w, *y)])).collect()).collect();
    leaf(k, &rows, 0.35 * u, [Dab::Own, Dab::Black], Some([0, 0, 26, 34]), &|_| f.w);
    for (x, y, a) in [(1.7f32, 3.7f32, [2.6f32, -2.6f32, -2.2f32]), (-1.7, 3.7, [-2.9, -2.2, -2.0]), (0.2, 4.0, [0.9, -3.8, -2.6]), (-2.9, 1.4, [-3.6, -3.4, -1.0])] { let (fw, b) = (f.w, p.p(a)); thread(k, &[b, o.p([x, y, z(x / 3.1, 1.0) + 0.2])], 0.075, &move |t| if t < 0.5 { pw } else { fw }) }
}

/// What one sees where a piece of her has come away: a bone that may have been anybody's, and thread.
fn within(k: &mut Kit, a: At, b: At) {
    let (u, w) = (k.k, a.w);
    girder(k, a.p([0.0, -0.6, 0.0]), b.p([0.0, 0.6, 0.0]), 0.9 * u, 1.1 * u, Dab::Bone, w);
    for (x, z) in [(0.7f32, -0.6f32), (-0.6, 0.7)] { thread(k, &[a.p([x * 0.6, -0.4, z]), a.o.lerp(b.o, 0.5) + a.d([x * 1.3, 0.0, -z]) * u, b.p([x, 0.4, z * 0.6])], 0.10, &move |_| w) }
}
/// A length of a limb between two rows, taken from somebody a little stouter or a little leaner, and not put on quite
/// straight; and the stitches that hold it to the next one down.
#[allow(clippy::too_many_arguments)]
fn slice(k: &mut Kit, part: Part, r: [f32; 2], stout: f32, off: [f32; 2], w: W, lids: [Dab; 2], below: Option<f32>) {
    let (u, side) = (k.k, k.side());
    let shift = move |q: Sec, _: f32| Sec { hw: q.hw * stout, hf: q.hf * stout, hb: q.hb * stout, cx: q.cx + off[0] * u * side, cz: q.cz + off[1] * u, ..q };
    case(k, part, r, cut(0.42, [0.35, 0.28], [0.35, 0.28]), &shift, w, lids);
    // (where there is no shell left there is nothing to sew)
    if let Some(next) = below.filter(|_| shell::age(&k.l) < 3.4) {
        let of = |k: &Kit, r: f32| match part { Part::Arm(_) => k.s.arm(side, r), _ => k.s.leg(side, r) };
        let (a, b) = (shift(of(k, r[1] - 0.35), 0.0), of(k, next + 0.45));
        for j in 0..7 {
            let g = |t: f32| Vec3::new((t * TAU / 7.0).sin(), 0.0, (t * TAU / 7.0).cos());
            let (p, q) = (g(j as f32), g(j as f32 + 0.42));
            let (x, y) = (Vec3::new(a.cx + p.x * a.hw * 1.03, a.y, a.cz + p.z * a.hf * 1.03), Vec3::new(b.cx + q.x * b.hw * 1.06, b.y, b.cz + q.z * b.hf * 1.06));
            thread(k, &[x, y], 0.085, &|_| w);
        }
    }
}
fn arm_of(k: &mut Kit) {
    let u = k.k;
    let [sh, el, wr, ha] = arm_at(k);
    let part = Part::Arm(k.side() as i8);
    let (sw, ew) = (sh.w, el.w);
    if shell::open(&k.l) {
        within(k, sh, el);
        if k.made() > 0.0 { within(k, el, wr) }
    }
    let [.., fi, th] = k.arm().upper;
    let fore = k.side() * k.made();
    const BONE: [Dab; 2] = [Dab::Rubber, Dab::Rubber];
    if k.made() > 0.0 {
        // hers was a parlour maid's, as far as it goes, and it does not go very far
        sh.hub(k, [-0.4, 0.0, 0.0], [1.0, 0.0, 0.0], 1.25, 2.2, 10, Dab::Rubber, Dab::Black);
        let cup = sh.to([0.25, -0.2, 0.0]).turn(0.0, 0.0, 16.0);
        k.dome(cup.o, Vec3::new(1.95, 2.0, 2.15) * u, cup.q, 0.02, 0.97, 3, 8, Dab::Own, sw);
        for i in 0..6 { let g = i as f32 / 6.0 * TAU + 0.3; let v = |r: f32, y: f32, a: f32| cup.p([r * (g + a).sin(), y, r * 1.08 * (g + a).cos()]); thread(k, &[v(1.95, 0.1, 0.0), v(1.45, -1.5, 0.3)], 0.085, &|_| sw) }
        slice(k, part, [2.5, 5.6], 0.90, [0.05, 0.0], sw, BONE, Some(6.0));
        slice(k, part, [6.0, 8.7], 1.02, [-0.10, 0.15], sw, BONE, None);
        el.hub(k, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 2.3, 8, Dab::Rubber, Dab::JointDark);
        // and from there on a docker's, which is too large for her, and she has never let it out
        slice(k, part, [10.6, 12.8], 0.98, [0.0, 0.1], ew, BONE, Some(13.2));
        slice(k, part, [13.2, 17.0], 1.44, [0.15, -0.1], ew, LIDS, Some(17.5));
        slice(k, part, [17.4, 19.2], 1.06, [0.0, 0.0], ew, BONE, None);
        el.bolts(k, [2.15, -3.4, -1.2], [2.15, -3.4, 1.2], 2, [1.0, 0.0, 0.0], 0.28, Dab::JointDark);
    } else {
        // the other is off somebody who kept a door, down to the rivets
        sh.hub(k, [-0.4, 0.0, 0.0], [1.0, 0.0, 0.0], 1.35, 2.2, 10, Dab::Rubber, Dab::Black);
        for (i, (y, w, a)) in [(1.0f32, 2.0f32, 4.0f32), (-0.6, 2.5, 9.0), (-2.1, 2.2, 13.0)].into_iter().enumerate() {
            if !kept(k, 20 + i as i64) { continue }
            sh.to([0.30, y, 0.0]).turn(0.0, 0.0, a).slack(k, 20 + i as i64).hull(k, [0.0, 0.0, 0.0], &[[0.8, w * 0.70, w * 0.84, 0.0, 0.0], [0.3, w, w * 1.16, 0.0, 0.0], [-0.8, w * 1.02, w * 1.18, 0.0, 0.0], [-1.0, w * 0.86, w * 1.0, 0.0, 0.0]], 0.36, if i == 1 { Dab::SecondDark } else { Dab::Second });
        }
        // (she puts them where she can find them)
        for i in 0..9 {
            if !kept(k, 24 + i as i64) { continue }
            let q = |j: i64| hash01(k.l.seed as u64 ^ 0x5417, &[i as i64, j]);
            let (a, up) = (-0.5 + 3.6 * q(0), 0.05 + 0.75 * q(1));
            let way = sh.d([a.sin() * (1.0 - up * up).sqrt(), up, -a.cos() * (1.0 - up * up).sqrt()]);
            let (long, col) = (1.9 + 1.9 * q(2), GLASS[(q(3) * 5.99) as usize]);
            pin(k, sh.p([0.3 + 2.0 * a.sin() * (1.0 - up * 0.5), -0.9 + 2.0 * up, -2.3 * a.cos() * (1.0 - up * 0.5)]), way, long * u, u, col, sw);
        }
        slice(k, part, [3.0, 6.4], 1.06, [0.05, 0.0], sw, BONE, Some(6.8));
        slice(k, part, [6.8, 8.8], 0.94, [-0.15, -0.1], sw, BONE, None);
        drum(k, el.o, 1.10 * u, 2.4 * u, ew);
        // bare from there: one bone, and round it the reels
        horn(k, &[el.p([0.0, -0.4, 0.5]), el.p([-0.1, -4.4, 0.7]), el.p([0.0, -7.6, 0.2])], &[0.62 * u, 0.42 * u, 0.56 * u], (6, 2), (Vec3::Z, 1.0), Dab::Own, &move |_| ew);
        horn(k, &[el.p([0.0, -0.6, 1.5]), el.p([-0.2, -3.4, 1.9]), el.p([0.0, -7.4, 0.9])], &[0.16 * u, 0.56 * u, 0.14 * u], (5, 2), (Vec3::Z, 1.0), Dab::Rubber, &move |_| ew);
        el.rod(k, [1.0, -0.9, -0.7], [1.0, -7.3, -0.7], 0.16, Dab::Joint);
        for (i, col) in [[150u8, 58, 62], [226, 216, 196], [58, 52, 66], [176, 148, 92]].into_iter().enumerate() { if kept(k, 12 + i as i64) { reel(k, el.p([1.0, -1.7 - 1.62 * i as f32, -0.7]), Vec3::Y, 0.95, 1.36, col, ew) } }
        el.block(k, [0.4, -7.5, -0.1], [2.2, 0.5, 2.4], 0.1, Dab::JointDark);
    }
    // ---- a hand that is good for one thing
    wr.hub(k, [0.0, 0.1, 0.0], [0.0, 1.0, 0.0], 1.0, 0.9, 8, Dab::JointDark, Dab::Joint);
    let hw = ha.w;
    k.hull(ha.p([0.0, 0.0, 0.0]), Quat::IDENTITY, &[[0.0, 0.62, 0.72, 0.0, 0.0], [-0.8, 0.72, 1.10, 0.0, 0.0], [-2.0, 0.66, 1.42, 0.0, 0.0], [-2.7, 0.44, 1.30, 0.0, 0.0]].map(|r| r.map(|v| v * u)), 0.40, Dab::Second, &|_| hw);
    let hook = k.made() < 0.0;
    for i in 0..4 {
        let n = i as f32 - 1.5;
        let f = ha.on(fi).to([0.0, -2.35, 0.72 * n * fore]).turn(-9.0 * n * fore, 0.0, 0.0);
        let fw = f.w;
        f.hub(k, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.46, 0.62, 6, Dab::JointDark, Dab::Joint);
        f.cone(k, [0.0, -0.2, 0.0], [0.05, -1.7, 0.0], 0.36, 0.27, 6, Dab::Own, Dab::Black);
        let long = [7.6f32, 9.0, 8.4, 6.8][i];
        // straight ones to go through with, and on the other side bent ones, to come out again where one went in
        let v: Vec<Vec3> = if hook { [[0.05f32, -1.5f32], [1.2, -3.8], [0.9, -6.6], [-1.4, -8.2]].map(|q| f.p([q[0], q[1], 0.0])).to_vec() } else { [[0.05f32, -1.5f32], [0.0, -4.0], [-0.1, -1.6 - long]].map(|q| f.p([q[0], q[1], 0.0])).to_vec() };
        let r: Vec<f32> = [0.29f32, 0.29, 0.23, 0.02][4 - v.len()..].iter().map(|r| r * u).collect();
        horn(k, &v, &r, (4, 2), (Vec3::X, 1.0), Dab::Joint, &move |_| fw);
        let eye = if hook { f.p([0.62, -2.6, 0.0]) } else { f.p([0.0, -2.5, 0.0]) };
        k.plate(eye, Vec3::new(0.70, 1.05, 0.18) * u, f.q, Dab::Joint, fw);
        k.plate(eye, Vec3::new(0.74, 0.55, 0.07) * u, f.q, Dab::Black, fw);
        if i % 2 == 0 || hook {
            // threaded
            let a = if hook { el.p([1.7, -1.7 - 1.62 * i as f32, -1.1]) } else { el.p([-0.6 - 0.3 * i as f32, -6.6, -2.2]) };
            thread(k, &[a, wr.p([1.2 - 0.4 * i as f32, 0.2, -1.9]), eye], 0.055, &move |t| if t < 0.4 { ew } else if t < 0.6 { hw } else { fw });
        }
    }
    let t = ha.on(th).to([-0.3, -0.6, -1.1 * fore]).turn(34.0 * fore, 0.0, -20.0);
    let tw = t.w;
    horn(k, &[t.p([0.0, 0.0, 0.0]), t.p([0.0, -1.2, 0.0]), t.p([-0.2, -2.3, 0.0])], &[0.42 * u, 0.36 * u, 0.34 * u], (6, 1), (Vec3::X, 1.0), Dab::Own, &move |_| tw);
    // a thimble, to push with
    t.cone(k, [-0.2, -3.5, 0.0], [-0.15, -2.1, 0.0], 0.36, 0.50, 8, Dab::Joint, Dab::Joint);
}
fn leg_of(k: &mut Kit) {
    let u = k.k;
    let [hi, kn, an, _] = leg_at(k);
    let part = Part::Leg(k.side() as i8);
    if shell::open(&k.l) {
        within(k, hi, kn);
        within(k, kn, an);
    }
    let (tw, sw) = (hi.w, kn.w);
    const BONE: [Dab; 2] = [Dab::Rubber, Dab::Rubber];
    if k.made() > 0.0 {
        // danced in
        drum(k, hi.o, 1.3 * u, 3.0 * u, tw);
        slice(k, part, [1.6, 6.6], 0.90, [0.0, 0.0], tw, BONE, Some(7.0));
        slice(k, part, [7.0, 11.6], 0.98, [0.10, -0.12], tw, BONE, None);
        k.ball(kn.o, Vec3::splat(1.2 * u), Dab::Joint, sw);
        slice(k, part, [13.4, 18.0], 0.88, [0.0, 0.1], sw, BONE, Some(18.4));
        slice(k, part, [18.4, 24.4], 0.86, [-0.06, 0.0], sw, BONE, None);
        k.ball(an.o, Vec3::splat(0.8 * u), Dab::Joint, sw);
        foot(k, 6.2, 2.4, 1.0, [1.1, 1.4, 1.5], Dab::SecondDark);
    } else {
        // and stood in, by somebody else, in water
        drum(k, hi.o, 1.45 * u, 3.4 * u, tw);
        slice(k, part, [1.6, 5.2], 1.02, [0.0, 0.0], tw, LIDS, Some(5.7));
        slice(k, part, [5.7, 11.0], 1.16, [0.12, 0.1], tw, LIDS, None);
        drum(k, kn.o, 1.45 * u, 3.4 * u, sw);
        slice(k, part, [14.2, 17.6], 1.18, [0.0, 0.0], sw, LIDS, Some(18.1));
        slice(k, part, [18.1, 23.8], 1.42, [0.05, 0.05], sw, LIDS, None);
        if kept(k, 1) { kn.slack(k, 1).block(k, [0.0, -0.1, -1.8], [2.8, 2.8, 0.8], 0.28, Dab::JointDark) }
        ram(k, hi.p([1.4, -6.0, 1.9]), kn.p([1.4, -3.4, 2.0]), 0.42 * u, Dab::Second, tw, sw);
        foot(k, 7.6, 4.4, 1.6, [3.0, 1.7, 3.0], Dab::JointDark);
    }
}

pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let made = if q.l.seat.arm() == seat.arm() && q.l.seat.leg() == seat.leg() { q.l.seat } else { seat };
    let china = t.shell.mix(Rgb::hex(0xECE4D6), 0.66);
    let (iron, yellow, black) = (Rgb::hex(0x3A3E44), Rgb::hex(0x86692C), Rgb::hex(0x24232A));
    let (hide, lead) = (t.shell.scale(0.86), Rgb::hex(0x6E7470));
    let body = |part: Part, p: Pt| -> Ink {
        let glazed = |c: Rgb| Ink::new(c, Stuff::Porcelain);
        // hers had a pattern on it, in blue, that somebody had taken trouble over
        let maid = |c: Rgb| {
            let (i, j) = (p.g.div_euclid(8), (p.y + 3).div_euclid(8));
            let (x, y) = (p.g.rem_euclid(8) - 2 - (hash01(seed, &[i as i64, j as i64, 61]) * 3.0) as i32, (p.y + 3).rem_euclid(8) - 3);
            let leaf = matches!((x, y), (0, -1) | (-1, 0) | (1, 0) | (0, 1)) || y == 2 && x == 0 || y == 3 && x == 1;
            if leaf && hash01(seed, &[i as i64, j as i64, 62]) < 0.62 { glazed(c.mix(Rgb::hex(0x3E5E94), if y > 1 { 0.40 } else { 0.66 })) } else { glazed(c) }
        };
        let riveted = |c: Rgb, y: i32| { let i = Ink::new(c, Stuff::Enamel); if rivet(p.g, y, 5) == 1 { i.lit(1.6) } else { i } };
        let plain = match (part, made) {
            (Part::Torso, _) => Ink::new(t.rubber.mix(t.second, 0.18), Stuff::Rubber).lit(if p.y % 4 == 0 { -0.8 } else { 0.0 }),
            // hers, with the glaze on it still; and then whoever was next
            (Part::Arm(_), Seat::ArmR) => match p.y {
                0..=11 => maid(china),
                12..=18 => glazed(hide),
                19..=25 => Ink::new(t.second, Stuff::Cloth).lit(if p.g % 3 == 0 { -0.5 } else { 0.0 }),
                28..=32 if bars(p.g, p.y, 3) => Ink::new(black, Stuff::Enamel),
                26..=34 => riveted(yellow, p.y - 26),
                _ => glazed(china.scale(0.9)),
            },
            (Part::Arm(_), _) => if p.y < 13 { riveted(iron, p.y - 7) } else { glazed(hide.scale(0.92)) },
            (Part::Leg(_), Seat::LegR) => match p.y {
                0..=13 => maid(china),
                14..=24 => glazed(hide.mix(china, 0.4)),
                25..=36 => maid(china.scale(0.94)),
                _ => Ink::new(t.second.scale(0.72), Stuff::Cloth).lit(if p.y == 37 { 1.0 } else if p.g % 3 == 0 { -0.6 } else { 0.0 }),
            },
            (Part::Leg(_), _) => {
                let wet = patch(seed, p.g, p.y, 7.0, (p.y as f32 - 22.0) / 30.0);
                if wet { Ink::new(Rgb::hex(0x6A3E26), Stuff::Metal) } else { match p.y { 0..=10 => riveted(iron, p.y - 3), 11..=26 => Ink::new(lead, Stuff::Metal), 27..=35 => Ink::new(t.second.scale(0.8), Stuff::Enamel), _ => riveted(lead.scale(0.8), p.y - 38) } }
            }
            _ => enamel(t.shell),
        };
        // ---- where each piece of a limb begins and ends, in half rows. It is dark along the cuts, and something has run down
        let ends: &[[i32; 2]] = match (part, made) {
            (Part::Arm(_), Seat::ArmR) => &[[5, 11], [12, 17], [21, 25], [26, 34], [35, 38]],
            (Part::Arm(_), _) => &[[6, 12], [13, 17]],
            (Part::Leg(_), Seat::LegR) => &[[3, 13], [14, 23], [27, 36], [37, 48]],
            (Part::Leg(_), _) => &[[3, 10], [11, 22], [28, 35], [36, 47]],
            _ => &[],
        };
        let Some([a, b]) = ends.iter().copied().find(|[a, b]| (*a..=*b).contains(&p.y)) else { return plain };
        let near = (p.y - a).min(b - p.y) as f32;
        let wet = hash01(seed, &[p.g as i64, a as i64, 71]) < 0.42 && ((p.y - a) as f32) < run(seed ^ a as u64, p.g * 2, 7.0);
        // (and what he had had done to his arm, when it was his)
        let name = made == Seat::ArmL && p.out && (12..=16).contains(&p.y) && shell::written("ROSA", p.x + 7, p.y - 12);
        let c = if name { plain.c.mix(Rgb::hex(0x24405A), 0.72) } else if wet { plain.c.mix(Rgb::hex(0x3A2418), 0.62) } else { plain.c };
        Ink { c, ..plain }.lit(-(2.4 - near).max(0.0) * 0.95).seam(near)
    };
    const LOOKS: [&str; 34] = [
        "..........................", ".......hhhhhhhhhhhh.......", ".....hhhhhhhhhhhhhhhh.....", "....hhhhhhhhhhhhhhhhhh....",
        "...hhhhhhhhhhhhhhhhhhhh...", "..hhhhwwwwwwwwwwwwwwhhhh..", "..hhwwwwwwwwwwwwwwwwwwhh..", ".hhwwwwwwwwwwwwwwwwwwwwhh.",
        ".hhwwbbbbwwwwwwwwbbbbwwhh.", ".hwwbwwwwbbwwwwbbwwwwbwwh.", ".wwwwwwwwwwwwwwwwwwwwwwww.", ".wwwkkkkkkwwwwwwkkkkkkwww.",
        ".wwkeeiieekwwwwkeeiieekww.", ".wwkeipkiekwwwwkeipkiekww.", ".wwkeipkiekwwwwkeipkiekww.", ".wwkeeiieekwwwwkeeiieekww.",
        ".wwwkkkkkkwwwwwwkkkkkkwww.", ".wwwwwwswwwwwwwwwwswwwwww.", ".wwwwwwswwwwwwwwwwswwwwww.", "..wwwwswwwwwddwwwwwswwww..",
        "..wwwwswwwwwddwwwwwswwww..", "..wwwwwwwwwwwwwwwwwwwwww..", "..wwwwwwwwwwwwwwwwwwwwww..", "...wwwxwxwxwxwxwxwxwwww...",
        "...rrrxrxrxrxrxrxrxrrrr...", "...wrrxrxrxrxrxrxrxrrrw...", "....wwxwxwxwxwxwxwxwww....", ".....wwwwwwwwwwwwwwww.....",
        ".....wwwwwwwwwwwwwwww.....", "......wwwwwwwwwwwwww......", ".......wwwwwwwwwwww.......", ".........wwwwwwww.........",
        "..........wwwwww..........", "..........................",
    ];
    let pics = |x: i32, y: i32| -> Option<Ink> {
        if seat != Seat::Torso { return None }
        if x < 26 && y < 34 {
            // the one who did not agree: she was heard out, and then they sewed that up
            let ch = LOOKS[y as usize].as_bytes()[x as usize];
            return Some(match ch {
                b'h' => ink(0x5A2E24, Stuff::Cloth).lit(if x % 3 == 0 { -0.8 } else { 0.2 }),
                b'x' => ink(0x16120F, Stuff::Cloth),
                b'i' => Ink::new(t.glow.mix(Rgb::hex(0x3E8A80), 0.35), Stuff::Lamp),
                b'p' => ink(0x12100F, Stuff::Glass),
                b'b' => ink(0x3A241E, Stuff::Porcelain),
                b'k' => ink(0x1C1618, Stuff::Porcelain),
                b'e' => ink(0xF2F0EA, Stuff::Porcelain),
                b's' => ink(0x7A6E68, Stuff::Porcelain),
                b'r' => ink(0xA84A48, Stuff::Porcelain),
                b'd' => Ink::new(china.scale(0.72), Stuff::Porcelain),
                _ => Ink::new(china, Stuff::Porcelain),
            });
        }
        if (26..86).contains(&x) && y < 20 {
            // so many of eleven
            let (i, j) = ((x - 26) / 10, (x - 26) % 10);
            let n = i + y / 10 * 6 + 1;
            if n > 11 { return None }
            let (word, r) = (format!("{n}"), y % 10);
            let on = shell::written(&word, j - 5 + (shell::long(&word) + 1) / 2, r - 4);
            return Some(ink(if on { 0x6A2A24 } else if r == 1 && (j == 4 || j == 5) { 0x3A3430 } else { 0xDCD0AE }, Stuff::Cloth));
        }
        if (26..34).contains(&x) && (21..33).contains(&y) {
            // inches
            let (i, r) = (x - 26, y - 21);
            return Some(ink(if r % 6 == 0 && i < 5 || r % 3 == 0 && i < 3 { 0x2A2420 } else { 0xC2A24C }, Stuff::Cloth));
        }
        None
    };
    let cloth = |n: usize, x: i32, y: i32| Some(match (seat, n) {
        (Seat::Head, 0) => Ink::new(t.second.mix(Rgb::hex(0xC88A86), 0.72), Stuff::Cloth).lit(0.9 - y as f32 * 0.13 + if (x + y) % 3 == 0 { -0.6 } else { 0.0 }),
        (_, 1) | (Seat::ArmL | Seat::ArmR, _) => ink(0xF4F2EC, Stuff::Cloth).lit(if y % 2 == 0 { -0.8 } else { 0.4 }),
        // tiles, off somebody who worked with meat
        (Seat::Torso, 2) => match courses(x, y, 8, 4) { None => ink(0x8A928C, Stuff::Cloth), Some(_) => ink(0xC6CEC8, Stuff::Porcelain) },
        // and off somebody who was not to be walked into
        (Seat::Torso, 3) => Ink::new(if bars(x, y, 4) && y > 9 { black } else { yellow }, Stuff::Enamel).lit(if rivet(x, y - 1, 5) == 1 { 1.5 } else { 0.0 }),
        _ => ink(0xF4F2EC, Stuff::Plastic),
    });
    let own = match made { Seat::ArmR | Seat::LegR => (0xEFE9DE, Stuff::Porcelain), _ => (0xCFC4A8, Stuff::Plastic) };
    coat(c, q, seat, Stuff::Enamel, own, &body, &pics, &cloth);
}

/// Two halves of two, and a chin that was a third's; two eyes that never met until they were in here, and the one of them
/// goes its own ways. The mouth does what the threads do that are tied to the ends of it, and it is always full of pins.
pub fn face(m: &Mask, st: &FaceState) -> Canvas {
    let mut l = seen(m, st);
    // (it is close work, and she is used to looking at it from under a lid)
    l.lid = l.lid.map(|v| if v > 1.0 { 0.78 + (v - 1.0) * 1.8 } else { v * 0.78 });
    let t = m.tints();
    let china = t.shell.mix(Rgb::hex(0xF4EFE6), 0.72);
    let (hide, chin) = (t.shell.scale(0.82), t.second.mix(t.shell, 0.60));
    let (glow, pitch) = (t.glow, Rgb::hex(0x1A1214));
    let mut c = dark(m, 0xC8B49A);
    // ---- what it was cut out of: hers on the one side, his on the other, and a chin of somebody's. How far a point is from
    // a seam, and how far along that it is
    let split = |y: f32| 27.0 + 3.0 * (y * 0.11).sin() - if y > 26.0 { (y - 26.0) * 0.18 } else { 0.0 };
    let jaw = |x: f32| 46.5 + 1.2 * (x * 0.23).sin();
    for y in 0..FACE {
        for x in 0..FACE {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let low = fy > jaw(fx);
            let (a, b) = ((fx - split(fy)).abs(), (fy - jaw(fx)).abs());
            let (d, along) = if b < a || low { (b, fx) } else { (a, fy) };
            let hers = fx < split(fy);
            let base = if low { chin } else if hers { china } else { hide };
            let n = m.h(x as i64 / 3 + if low { 90 } else { 0 }, y as i64 / 3) - 0.5;
            let edge = ((fx - 26.0).abs() / 26.0).powi(3);
            let hollow = if !low && !hers { 0.16 * (1.0 - ((fx - 40.0) / 9.0).hypot((fy - 29.0) / 5.0)).max(0.0) } else { 0.0 };
            let mut col = base.scale(1.0 + if hers { 0.06 } else { 0.14 } * n - 0.16 * edge - hollow);
            // (a little colour was still on the one of them)
            if !low && hers { let r = ((fx - 10.0) / 6.0).hypot((fy - 28.0) / 3.6); if r < 1.0 { col = col.lerp(Rgb::hex(0xC8605C), 0.34 * (1.0 - r * 0.5) * (1.0 - l.fear)) } }
            if d < 0.7 { col = pitch.lerp(base, 0.10) } else if d < 1.7 { col = col.scale(0.78) }
            c.set(x, y, col);
            // stitches, and the light that gets out between them
            if d < 2.2 && (along as i32).rem_euclid(5) == 2 && fy < 34.0 || low && d < 1.6 && (along as i32).rem_euclid(5) == 2 { light(&mut c, x, y, glow, pitch.lerp(glow, 0.25), 0.80 * l.power) }
        }
    }
    let glad = l.smile.clamp(0.0, 1.0);
    let shake = if l.fear > 0.2 { (l.clock * 31.0).sin() } else { 0.0 };
    // ---- the eyes. Her right was a maid's; the other one sat behind a grating, and had only ever to tell light from dark
    let roam = if l.fear > 0.2 || l.slant[0] > 0.3 { [0.0; 2] } else { [0.62 * (l.clock * 0.53 + 1.0).sin(), 0.40 * (l.clock * 0.37).sin()] };
    for i in 0..2usize {
        let (cx, cy, rx, ry, p) = if i == 0 { (13.4f32, 17.0f32, 6.8f32, 6.0f32 + 0.9 * l.fear, 1.9f32) } else { (39.2, 18.4, 5.0, 4.8, 2.0) };
        let gaze = if i == 0 { l.gaze } else { [(l.gaze[0] + roam[0]).clamp(-1.0, 1.0), (l.gaze[1] + roam[1]).clamp(-1.0, 1.0)] };
        let col = if i == 0 { glow } else { Rgb::hex(0xFFB45A) };
        let k = if l.gone(m) == i as i32 { 0.0 } else { l.power };
        let shut = l.lid[i] < 0.17;
        for y in (cy - ry - 3.0) as i32..=(cy + ry + 3.0) as i32 {
            for x in (cx - rx - 3.0) as i32..=(cx + rx + 3.0) as i32 {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                let d = visage::oval(dx, dy, 1.0, 1.0, p);
                if d > 1.0 {
                    if d < 1.0 + 1.5 / rx { c.over(x, y, pitch, if i == 0 { if dy < 0.1 { 0.95 } else { 0.45 } } else { 0.9 }) }
                    continue;
                }
                if shut {
                    let v = (dy - if glad > 0.45 { 0.70 * dx * dx - 0.34 } else { 0.40 - 0.50 * dx * dx }) * ry;
                    if v.abs() < 1.0 { if glad > 0.45 && k > 0.0 { light(&mut c, x, y, col, pitch, k) } else { c.set(x, y, pitch) } } else { c.over(x, y, pitch, 0.12) }
                    continue;
                }
                match slit(&l, i, dx, dy, p) {
                    None => c.set(x, y, if i == 0 { china.scale(if dy < 0.0 { 0.84 } else { 0.92 }) } else { Rgb::hex(if y % 2 == 0 { 0x3A3430 } else { 0x5A5048 }) }),
                    // (lashes, along the lid)
                    Some(e) if i == 0 && e < 0.15 && dy < 0.3 && l.lid[0] < 0.95 => c.set(x, y, pitch),
                    Some(e) if i == 0 => {
                        let g = ((dx - gaze[0] * 0.36) * rx + shake * 0.4).hypot((dy + gaze[1] * 0.34) * ry);
                        if g < (1.2 + 0.7 * st.pupil[0]) * (1.0 - 0.5 * l.fear) { c.set(x, y, pitch) } else if g < 4.0 - 1.5 * l.fear { light(&mut c, x, y, if g > 3.2 - 1.2 * l.fear { col.scale(0.66) } else { col }, Rgb::hex(0x2C3A38), k) } else { c.set(x, y, Rgb::hex(0xF4F2EA).scale(if e < 0.12 { 0.70 } else { 0.94 })) }
                    }
                    Some(_) => {
                        let g = ((dx - gaze[0] * 0.42) * rx).hypot((dy + gaze[1] * 0.42) * ry);
                        light(&mut c, x, y, if g < 1.5 { Rgb::hex(0xFFF2D0) } else { col }, Rgb::hex(0x241A14), if g < 1.5 { k } else if g < 2.7 - 0.6 * l.fear { 0.74 * k } else { 0.14 * k })
                    }
                }
            }
        }
        // a brow that was drawn on, and one that was sewn on
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        for n in 0..24 {
            let u = -1.0 + n as f32 / 11.5;
            let inn = -u * out;
            let (x, y) = (cx + u * (rx + 0.6), cy - ry - 3.2 - 2.0 * st.brow[i].clamp(-1.0, 1.0) - 1.4 * (1.0 - u * u) + inn * 2.8 * l.slant[i]);
            if i == 0 { c.over(x as i32, y as i32, pitch, 0.9); if u.abs() < 0.6 { c.over(x as i32, y as i32 + 1, pitch, 0.6) } } else if n % 6 < 2 { for j in -1..=1 { c.set(x as i32, y as i32 + j, pitch) } } else { c.over(x as i32, y as i32, pitch, 0.8) }
        }
        if l.tears > 0.05 { let x = (cx + out * 1.0) as i32; for j in 0..(4.0 + 12.0 * l.tears) as i32 { light(&mut c, x + (m.h(j as i64 / 3, 66 + i as i64) < 0.4) as i32, (cy + ry) as i32 + j, col, pitch, l.power * (0.9 - 0.04 * j as f32)) } }
    }
    // ---- a mouth, that was sewn up once and talked open again. The threads are still in it, and hold it up at the ends
    let s = 0.24 + 0.86 * l.smile;
    let half = 11.6 + 3.0 * l.wide + 4.0 * glad;
    let line = |u: f32| 37.6 + 2.0 * glad - s * 8.6 * u.abs().powf(1.8) + if l.fear > 0.2 { (u * 17.0 + l.clock * 23.0).sin() * 0.9 } else { 0.0 };
    let gape = (l.open * 8.0).max(if l.teeth > 0.4 { 4.6 * l.teeth } else { 0.0 }).max((glad - 0.55) * 11.0);
    for x in 0..FACE {
        let u = (x as f32 + 0.5 - 26.0) / half;
        if u.abs() > 1.0 { continue }
        let (g, thick) = (gape * 0.5 * (1.0 - u.abs().powf(2.6)), 0.8 + 1.3 * (1.0 - u * u).sqrt());
        let strand = (x - 26).rem_euclid(4) == 0;
        for y in 24..FACE {
            let v = y as f32 + 0.5 - line(u);
            if v.abs() < g.max(0.5) {
                if strand && g > 0.8 { light(&mut c, x, y, glow, pitch, l.power * (0.95 - 0.3 * (1.0 - v.abs() / g))) } else { c.set(x, y, Rgb::hex(0x120A0C)) }
            } else if v.abs() < g + thick {
                // (where a thread goes in)
                if strand && v.abs() > g + thick - 1.1 { light(&mut c, x, y, glow, pitch, l.power * 0.9) } else { c.set(x, y, if v < 0.0 { Rgb::hex(0x6E2A2C) } else { Rgb::hex(0x964240) }) }
            }
        }
    }
    for side in [-1.0f32, 1.0] {
        // the more she is pleased, the tighter they are
        let (x0, y0, x1) = (26.0 + side * half, line(1.0), 26.0 + side * 23.0);
        let slack = (1.0 - glad) * 3.4;
        for j in 0..=60 {
            let f = j as f32 / 60.0;
            let (x, y) = (x0 + (x1 - x0) * (1.0 - (1.0 - f).powi(2)) + side * slack * (f * 3.1).sin() * 0.4, y0 * (1.0 - f));
            light(&mut c, x as i32, y as i32, glow, pitch, l.power * (0.60 + 0.40 * glad));
        }
        for (dx, dy) in [(0i32, 0i32), (1, 0), (0, 1), (0, -1), (-1, 0)] { c.set(x0 as i32 + dx, y0 as i32 + dy, pitch) }
    }
    // five pins, in the corner where she keeps them. They go up and down when she talks
    for (n, head) in [0xE8483Cu32, 0xF4CC58, 0x74BCE0, 0xF8F4EA, 0x6CC088].into_iter().enumerate() {
        let u = 0.10 + 0.17 * n as f32;
        let jig = l.open * (l.clock * 15.0 + n as f32 * 2.1).sin() * 0.50 + shake * 0.12;
        let a = -0.35 + 0.36 * n as f32 + 0.45 * glad + jig;
        let long = (6.2 + 1.8 * m.h(n as i64, 32)) * (1.0 - 0.45 * l.slant[0].max(0.0));
        let (x, y) = (26.0 + u * half, line(u) + gape * 0.25);
        for j in 0..=(long * 2.0) as i32 { let q = j as f32 * 0.5; c.set((x + a.sin() * q) as i32, (y + a.cos() * q) as i32, Rgb::hex(0xE4E8EE)) }
        let (ex, ey) = ((x + a.sin() * (long + 0.6)) as i32, (y + a.cos() * (long + 0.6)) as i32);
        for (dx, dy) in (0..2).flat_map(|dy| (0..3).map(move |dx| (dx - 1, dy))) { c.set(ex + dx, ey + dy, Rgb::hex(head).scale(if dy == 1 { 0.74 } else { 1.0 })) }
    }
    visage::wear(&mut c, m, st, true);
    c
}
