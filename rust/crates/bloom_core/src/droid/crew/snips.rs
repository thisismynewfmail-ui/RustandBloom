//! Snips, who cuts hair, and what is under it.
//!
//! She was a dressing table, a pair of tailor's shears and a coat rack, in that order. The shears are what she walks on: two
//! blades on one screw, with the bows of them at her waist, and so she goes the way they go. The other pair is on her left
//! arm. What she has for a face is the glass one used to look into while one was being talked to; she has drawn the mouth on
//! it herself, and somebody else is still in there.

use crate::body::face::{FaceState, FACE};
use crate::body::mesh::{V, W, WHITE};
use crate::body::paint::Part;
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::droid::book::Mould;
use crate::droid::kit::*;
use crate::droid::shell::{self, Coat, Ink, Stuff};
use crate::droid::visage::{self, Mask};
use crate::droid::yard::*;
use crate::droid::Seat;
use crate::noise::tile_value;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

/// Two metres of nothing much: a waist one could close a hand round, and legs as thin as what they are.
pub static MOULD: Mould = Mould {
    torso: &[[0.0, 3.2, 2.0, 2.2], [1.6, 4.7, 2.5, 2.7], [4.0, 4.9, 3.0, 3.0], [8.0, 3.8, 2.6, 2.6], [11.6, 2.2, 1.9, 2.0], [14.0, 2.9, 2.2, 2.4], [17.0, 3.4, 2.4, 2.7], [20.0, 3.0, 2.2, 2.4]],
    arm: &[[0.0, 1.5, 1.7], [3.0, 1.6, 1.8], [8.6, 1.1, 1.25], [9.5, 0.95, 1.05], [11.0, 1.1, 1.25], [14.0, 1.15, 1.3], [19.0, 0.85, 0.95], [20.0, 0.8, 0.9]],
    leg: &[[0.0, 0.70, 0.9, 0.9, 1.5], [1.5, 0.70, 1.1, 1.1, 1.5], [4.5, 0.62, 1.75, 1.75, 1.5], [9.0, 0.56, 1.45, 1.45, 1.5], [12.0, 0.54, 1.0, 1.0, 1.5], [13.5, 0.54, 1.1, 1.1, 1.5], [16.0, 0.54, 1.65, 1.65, 1.5], [20.5, 0.48, 1.15, 1.15, 1.5], [24.8, 0.36, 0.45, 0.45, 1.5], [26.0, 0.36, 0.42, 0.42, 1.5]],
    head: [7.6, 8.0, 5.0], shoulder: 40.4, hip: 26.8, crotch: 25.4, knee: 14.4, ankle: 2.4, joint: 1.5, elbow: 12.0, wrist: 22.2, hand: 5.0, reach: 6.3, foot: [6.8, 2.4], neck: 1.4,
};

// ---------------------------------------------------------------- what Bodkin and Rake are made with too

/// Along some places as a wire bends that is held at every one of them. `t` counts them.
pub(super) fn bent(p: &[Vec3], t: f32) -> Vec3 {
    let i = (t.max(0.0) as usize).min(p.len().saturating_sub(2));
    let g = |j: i64| p[j.clamp(0, p.len() as i64 - 1) as usize];
    let (a, b, c, e, f) = (g(i as i64 - 1), g(i as i64), g(i as i64 + 1), g(i as i64 + 2), t - i as f32);
    ((b * 2.0) + (c - a) * f + (a * 2.0 - b * 5.0 + c * 4.0 - e) * f * f + (b * 3.0 - a - c * 3.0 + e) * f * f * f) * 0.5
}
/// Something that has grown: a rib, a sinew, a tine. It goes through some places, so thick at each of them, with `n` sides
/// to it and `m` steps from one to the next. Toward `lie` it is only `flat` of that.
#[allow(clippy::too_many_arguments)]
pub(super) fn horn(k: &mut Kit, p: &[Vec3], r: &[f32], sides: (usize, usize), flat: (Vec3, f32), d: Dab, w: &dyn Fn(f32) -> W) {
    grown(k, p, r, sides, flat, d, w, true)
}
/// The same, with its root in something else, where nobody sees that it is hollow.
#[allow(clippy::too_many_arguments)]
pub(super) fn shoot(k: &mut Kit, p: &[Vec3], r: &[f32], sides: (usize, usize), flat: (Vec3, f32), d: Dab, w: &dyn Fn(f32) -> W) {
    grown(k, p, r, sides, flat, d, w, false)
}
#[allow(clippy::too_many_arguments)]
fn grown(k: &mut Kit, p: &[Vec3], r: &[f32], (n, m): (usize, usize), (lie, flat): (Vec3, f32), d: Dab, w: &dyn Fn(f32) -> W, whole: bool) {
    let last = (p.len() - 1) as f32;
    let uv = k.dab(d);
    let ring = |i: usize| -> (Vec3, Vec<Vec3>) {
        let t = i as f32 / m as f32;
        let j = (t as usize).min(r.len() - 2);
        let (c, dir) = (bent(p, t), (bent(p, (t + 0.06).min(last)) - bent(p, (t - 0.06).max(0.0))).normalize_or(Vec3::Y));
        let b = (lie - dir * lie.dot(dir)).normalize_or(dir.any_orthonormal_vector());
        let (a, q) = (dir.cross(b), r[j] + (r[j + 1] - r[j]) * (t - j as f32));
        (c, (0..n).map(|j| { let g = (j as f32 + 0.5) / n as f32 * TAU; c + a * (g.cos() * q) + b * (g.sin() * q * flat) }).collect())
    };
    let all = (p.len() - 1) * m;
    let rings: Vec<_> = (0..=all).map(ring).collect();
    for (i, v) in rings.windows(2).enumerate() {
        let (wa, wb) = (w(i as f32 / all as f32), w((i + 1) as f32 / all as f32));
        let y = (i % 4) as f32 * 1.7;
        for j in 0..n {
            let e = (j + 1) % n;
            let x = (j % 4) as f32 * 1.7;
            let at = |p: Vec3, x: f32, y: f32, w: W| V { p, uv: uv + Vec2::new(x, y), w, c: WHITE };
            k.b.quad(at(v[0].1[j], x, y, wa), at(v[1].1[j], x, y + 1.6, wb), at(v[1].1[e], x + 1.6, y + 1.6, wb), at(v[0].1[e], x + 1.6, y, wa));
        }
    }
    for (i, back) in [(0, true), (all, false)] {
        let (c, v) = &rings[i];
        if (v[0] - *c).length() < 0.10 || back && !whole {
            continue;
        }
        let out = if back { rings[0].0 - rings[1].0 } else { rings[all].0 - rings[all - 1].0 };
        for j in (0..n).step_by(2) {
            k.flat([*c, v[j], v[(j + 1) % n], v[(j + 2) % n]], [uv + Vec2::splat(3.0), uv + Vec2::new(2.0, 2.0), uv + Vec2::new(4.0, 2.0), uv + Vec2::new(4.0, 4.0)], out, w(i as f32 / all as f32), WHITE);
        }
    }
}
/// Something beaten out of sheet, or cut out of leather, that is not flat: rows of places from the top down, each of them
/// from left to right as whoever looks at the face of it has them. Its back is so far behind its face. `pic` is a piece of
/// the part's own sheet, in half texels, for what is painted on it.
pub(super) fn leaf(k: &mut Kit, rows: &[Vec<Vec3>], thick: f32, [face, back]: [Dab; 2], pic: Option<[i32; 4]>, w: &dyn Fn(Vec3) -> W) {
    let (m, n) = (rows.len(), rows[0].len());
    let at = |i: usize, j: usize| rows[i.min(m - 1)][j.min(n - 1)];
    let under = |i: usize, j: usize| at(i, j) - (at(i + 1, j) - at(i.saturating_sub(1), j)).cross(at(i, j + 1) - at(i, j.saturating_sub(1))).normalize_or(Vec3::NEG_Z) * thick;
    let share = |i: usize, j: usize| Vec2::new(j as f32 / (n - 1) as f32, i as f32 / (m - 1) as f32);
    let (f, b) = (k.dab(face), k.dab(back));
    let (x0, y0, ..) = sheet(k.seat);
    let on = |q: Vec2| match pic { Some([x, y, w, h]) => Vec2::new(x0 as f32 + x as f32 * 0.5 + 0.02 + q.x * (w as f32 * 0.5 - 0.04), y0 as f32 + y as f32 * 0.5 + 0.02 + q.y * (h as f32 * 0.5 - 0.04)), None => f + q * 6.6 };
    let v = |p: Vec3, uv: Vec2| V { p, uv, w: w(p), c: WHITE };
    for i in 0..m - 1 {
        for j in 0..n - 1 {
            let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let [q0, q1, q2, q3] = c.map(|(i, j)| v(at(i, j), on(share(i, j))));
            k.b.quad(q0, q1, q2, q3);
            let [q0, q1, q2, q3] = c.map(|(i, j)| v(under(i, j), b + share(i, j) * 6.6));
            k.b.quad(q3, q2, q1, q0);
        }
    }
    // (and round the edge of it: down the left, along the bottom, up the right, back along the top)
    let round: Vec<(usize, usize)> = (0..m - 1).map(|i| (i, 0)).chain((0..n - 1).map(|j| (m - 1, j))).chain((1..m).rev().map(|i| (i, n - 1))).chain((1..n).rev().map(|j| (0, j))).collect();
    for (e, &(i, j)) in round.iter().enumerate() {
        let (a, c) = round[(e + 1) % round.len()];
        let t = b + Vec2::new((e % 6) as f32, 0.4);
        k.b.quad(v(under(i, j), t), v(under(a, c), t + Vec2::X), v(at(a, c), t + Vec2::ONE), v(at(i, j), t + Vec2::Y));
    }
}
/// Whatever has been added since `from`, seen through a glass of this colour.
pub(super) fn tint(k: &mut Kit, from: usize, c: [u8; 3]) {
    for v in &mut k.b.v[from..] {
        for (a, b) in v.c.iter_mut().zip(c) { *a = (*a as u16 * b as u16 / 255) as u8 }
    }
}
/// Sixty years of being taken hold of, and of that floor: whatever has been added since `from` is darker in some places than
/// in others, by `much` at the most. What gives light is not.
pub(super) fn handled(k: &mut Kit, from: usize, much: f32) {
    let (seed, lamp, limb) = (k.l.seed as u64 ^ 0x60FF, k.dab(Dab::Glow), !matches!(k.seat, Seat::Head | Seat::Torso));
    for v in &mut k.b.v[from..] {
        let on = v.uv - lamp;
        if (-0.6..7.5).contains(&on.x) && (-0.6..7.5).contains(&on.y) { continue }
        // (a limb has it wherever it is fitted, and so it is counted from the middle outward)
        let (q, x) = (v.p / k.k, if limb { v.p.x.abs() } else { v.p.x } / k.k);
        let n = tile_value(seed, (x + q.z * 0.7) * 0.30, (q.y - q.z * 0.2) * 0.30, 64) * 0.6 + tile_value(seed ^ 9, (x - q.z) * 0.8, q.y * 0.8, 64) * 0.4;
        let t = much * ((n - 0.30) / 0.45).clamp(0.0, 1.0);
        for (a, b) in v.c.iter_mut().zip([0.80f32, 1.0, 1.16]) { *a = (*a as f32 * (1.0 - (t * b).min(1.0))) as u8 }
    }
}
/// The look of somebody, by one who can tell when he is frightened: it does not always reach the eyes, but the brows go up,
/// and in, and nobody smiles. Then the eyes are made to follow.
pub(super) fn seen(m: &Mask, st: &FaceState) -> Look {
    let l = look(m, st);
    let (up, inn) = ((st.brow[0] + st.brow[1]) * 0.5, -(l.slant[0] + l.slant[1]) * 0.5);
    let fear = l.fear.max(((up - 0.35) * 2.2).clamp(0.0, 1.0) * ((inn - 0.2) * 2.0).clamp(0.0, 1.0) * ((0.1 - l.smile) * 8.0).clamp(0.0, 1.0));
    Look { fear, lid: l.lid.map(|v| if v > 0.15 { v + (1.2 - v).max(0.0) * fear } else { v }), ..l }
}
/// A plait, cut off whole: so many turns of it along some places, thinner toward the end, with a tuft where it was tied. Its
/// face is toward `out`; what crosses what is painted on.
pub(super) fn plait(k: &mut Kit, p: &[Vec3], r: f32, n: usize, out: Vec3, d: Dab, w: &dyn Fn(Vec3) -> W) {
    let last = (p.len() - 1) as f32;
    let uv = k.dab(d);
    let ring = |i: usize| -> [Vec3; 4] {
        let t = i as f32 / (n * 2) as f32 * last;
        let q = facing(-(bent(p, (t + 0.05).min(last)) - bent(p, (t - 0.05).max(0.0))).normalize_or(Vec3::NEG_Y), out);
        let g = r * (1.0 - 0.42 * t / last) * if i % 2 == 1 { 1.0 } else { 0.66 };
        let c = bent(p, t) + q * Vec3::X * g * 0.16 * [0.0, 1.0, 0.0, -1.0][i % 4];
        [(1.0f32, -0.78f32), (-1.0, -0.78), (-1.0, 0.78), (1.0, 0.78)].map(|(x, z)| c + q * Vec3::new(x * g, 0.0, z * g))
    };
    for i in 0..n * 2 {
        let (a, b) = (ring(i), ring(i + 1));
        let y = (i % 2) as f32 * 3.4;
        for j in 0..4 {
            let e = (j + 1) % 4;
            let v = |p: Vec3, x: f32, y: f32| V { p, uv: uv + Vec2::new(x, y), w: w(p), c: WHITE };
            k.b.quad(v(a[j], 0.1, y), v(b[j], 0.1, y + 3.4), v(b[e], 6.9, y + 3.4), v(a[e], 6.9, y));
        }
    }
    let (e, dir) = (p[p.len() - 1], (p[p.len() - 1] - p[p.len() - 2]).normalize_or(Vec3::NEG_Y));
    k.b.cut(e + dir * r * 1.1, Vec3::new(r * 0.7, r * 2.4, r * 0.6), facing(-dir, out), Vec2::new(1.7, 1.5), uv, WHITE, &|p| w(p));
}

// ---------------------------------------------------------------- her

/// Where in the picture of her face things are: the glass in the middle, the wing on either side of it, and the bulbs.
const GLASS: [f32; 4] = [0.0, 0.0, 38.0, 48.0];
const WING: [f32; 4] = [38.0, 0.0, 14.0, 48.0];
const BULBS: usize = 13;
/// How the glass is cut: across and up from the middle of it, in thirteenths of a head. The wings are said from their hinge
/// outward.
const ARCH: [[f32; 2]; 10] = [[4.2, -5.9], [4.2, 3.2], [3.5, 4.9], [2.2, 6.2], [0.8, 6.8], [-0.8, 6.8], [-2.2, 6.2], [-3.5, 4.9], [-4.2, 3.2], [-4.2, -5.9]];
const SIDE: [[f32; 2]; 6] = [[0.3, -5.6], [0.3, 3.2], [1.9, 3.4], [3.9, 2.4], [4.9, 0.4], [4.9, -4.6]];
/// (from the other one a corner has gone, and she has not said how)
const SIDE_CUT: [[f32; 2]; 6] = [[0.3, -5.6], [0.3, 3.2], [1.9, 3.4], [2.8, 2.9], [4.9, -1.2], [4.9, -4.6]];

/// A sheet of glass with some of her face on it: its corners, and the box they are measured in on the picture, `from`.
fn mirror(k: &mut Kit, s: &At, line: &[[f32; 2]], [x0, x1, y0, y1]: [f32; 4], from: [f32; 4]) {
    let v = |p: [f32; 2]| V { p: s.p([p[0], p[1], 0.0]), uv: Vec2::new(from[0] + ((p[0] - x0) / (x1 - x0)).clamp(0.01, 0.99) * from[2], from[1] + ((y0 - p[1]) / (y0 - y1)).clamp(0.01, 0.99) * from[3]), w: s.w, c: WHITE };
    let n = line.len() as f32;
    let mid = v([line.iter().map(|p| p[0]).sum::<f32>() / n, line.iter().map(|p| p[1]).sum::<f32>() / n]);
    let out = s.q * Vec3::NEG_Z;
    for i in (0..line.len()).step_by(2) {
        let [a, b, c] = [i, i + 1, i + 2].map(|j| v(line[j % line.len()]));
        if (b.p - mid.p).cross(c.p - a.p).dot(out) >= 0.0 { k.f.quad(mid, a, b, c) } else { k.f.quad(mid, c, b, a) }
    }
}
/// The frame round such a piece, and the board behind it.
fn framed(k: &mut Kit, s: &At, line: &[[f32; 2]], d: Dab) {
    let n = line.len();
    let mid = line.iter().fold([0.0f32; 2], |a, p| [a[0] + p[0] / n as f32, a[1] + p[1] / n as f32]);
    let rim: Vec<[f32; 2]> = line.iter().map(|p| [mid[0] + (p[0] - mid[0]) * 1.06, mid[1] + (p[1] - mid[1]) * 1.05]).collect();
    s.sheet(k, [0.0, 0.0, 0.42], &rim, 0.5, 0.0, Dab::ShellDark);
    let w = s.w;
    for i in 0..n {
        let (a, b) = (rim[i], rim[(i + 1) % n]);
        horn(k, &[s.p([a[0], a[1], 0.05]), s.p([b[0], b[1], 0.05])], &[0.42 * s.u; 2], (4, 1), (s.q * Vec3::Z, 1.0), d, &move |_| w);
    }
}
/// One half of a pair of shears, from the screw down, in its own plane: what it is cut out of, and the edge that is put on
/// it. `edge` is the side that cuts.
fn blade(k: &mut Kit, s: &At, long: f32, wide: f32, edge: f32) {
    let e = |x: f32, y: f32| [x * edge * wide, -y * long];
    s.sheet(k, [0.0, 0.0, 0.0], &[e(0.40, 0.0), e(0.44, 0.55), e(0.06, 1.0), e(-0.10, 0.95), e(-0.50, 0.55), e(-0.60, 0.14), e(-0.42, -0.03)], 0.42, 0.10, Dab::JointDark);
    s.sheet(k, [0.0, 0.0, -0.06], &[e(0.42, 0.04), e(0.52, 0.55), e(0.10, 1.015), e(-0.02, 0.97), e(0.16, 0.55), e(0.14, 0.04)], 0.46, 0.05, Dab::Joint);
    s.sheet(k, [0.0, 0.0, 0.0], &[e(-0.10, 0.16), e(-0.06, 0.56), e(-0.07, 0.70), e(-0.20, 0.55), e(-0.26, 0.20)], 0.52, 0.0, Dab::Black);
}
/// A bow to put fingers through: longer than it is wide, if it is the larger of the two.
fn bow(k: &mut Kit, s: &At, r: [f32; 2], thick: f32) {
    let v: Vec<Vec3> = (0..=8).map(|i| { let g = i as f32 / 8.0 * TAU; s.p([g.sin() * r[0], -g.cos() * r[1], 0.0]) }).collect();
    let (t, w) = (thick * s.u, s.w);
    horn(k, &v, &[t, t, t * 0.8, t * 0.8, t * 0.8, t * 0.8, t * 0.8, t, t], (if thick < 0.2 { 3 } else { 5 }, 1), (s.d([0.0, 0.0, 1.0]), 1.0), Dab::Trim, &move |_| w);
}

pub fn part(k: &mut Kit) {
    let from = k.b.v.len();
    match k.seat {
        Seat::Head => glass(k),
        Seat::Torso => trunk(k),
        Seat::ArmL | Seat::ArmR => if k.made() < 0.0 { shears(k) } else { glove(k) },
        Seat::LegL | Seat::LegR => half(k),
    }
    handled(k, from, 0.40);
}

/// Her head.
fn glass(k: &mut Kit) {
    let h = head_at(k);
    neck_end(k, 1.9);
    let w = h.w;
    // a case with nothing much in it
    h.hull(k, [0.0, 0.0, 0.0], &[[12.4, 1.4, 0.8, 0.0, 0.0], [11.2, 2.9, 1.7, 0.0, 0.2], [6.4, 3.5, 2.2, 0.0, 0.4], [2.2, 2.7, 2.0, 0.0, 0.4], [0.2, 1.7, 1.6, 0.0, 0.3]], 0.40, Dab::Shell);
    // the glass one is to look into, and a wing on either side that one is to see oneself from the side in
    let g = h.to([0.0, 7.0, -2.6]);
    square(k, 0, |k| framed(k, &g, &ARCH, Dab::Own));
    mirror(k, &g.to([0.0, 0.0, 0.12]), &ARCH, [4.2, -4.2, 6.8, -5.9], GLASS);
    let wing = |m: f32| h.flip(m).to([4.45, 7.0, -2.6]).turn(0.0, if m > 0.0 { 46.0 } else { 38.0 }, 0.0);
    for m in [-1.0f32, 1.0] {
        let s = wing(m);
        let line = if m < 0.0 { &SIDE } else { &SIDE_CUT };
        square(k, 0, |k| framed(k, &s, line, Dab::Own));
        mirror(k, &s.to([0.0, 0.0, 0.12]), line, [0.3, 4.9, 6.8, -5.9], WING);
        for y in [-4.0f32, 0.0, 2.4] { h.flip(m).hub(k, [4.45, 7.0 + y, -2.8], [0.0, 1.0, 0.0], 0.40, 1.4, 6, Dab::Joint, Dab::JointDark) }
        // they are held as a stone is held in a ring
        for (y, e) in [(-3.6f32, -0.9f32), (-0.9, 0.0), (1.6, 0.9)] {
            let v = [h.flip(m).p([0.4, 7.4 + y * 1.1, 2.6]), h.flip(m).p([4.4, 7.2 + y * 1.1, 2.4]), s.p([4.6, y, 1.6]), s.p([5.6, y + e * 0.2, 0.2]), s.p([5.2, y + e * 0.3, -0.7]), s.p([4.0, y + e * 0.5, -0.65])];
            horn(k, &v, &[0.60, 0.52, 0.46, 0.40, 0.28, 0.04].map(|r| r * h.u), (4, 1), (Vec3::Y, 1.0), Dab::Own, &move |_| w);
        }
    }
    // what carries it goes on up behind it
    for i in 0..5 {
        let y = 1.4 + 2.35 * i as f32;
        h.block(k, [0.0, y, 2.9], [1.8 - 0.14 * i as f32, 1.7, 1.4], 0.3, Dab::Own);
        horn(k, &[h.p([0.0, y + 0.3, 3.4]), h.p([0.0, y - 0.2, 4.6]), h.p([0.0, y - 1.3, 5.4])], &[0.6 * h.u, 0.36 * h.u, 0.03 * h.u], (4, 1), (Vec3::X, 0.6), Dab::Own, &move |_| w);
    }
    // (whose it is has been pasted on the back of it)
    let (r, l) = (wing(1.0), wing(-1.0));
    l.decal(k, [2.5, -1.2, 0.72], On::Back, 3.9, [0, 0, 48, 28]);
    h.hose(k, &[[3.2, 12.6, -1.6], [1.6, 12.0, 0.6], [1.9, 7.4, 2.7], [1.0, 2.4, 2.9], [0.9, -0.6, 1.9]], 0.24, Dab::Rubber);
    // bulbs round the whole of it
    let at: [(At, P); BULBS] = [
        (r, [5.4, -3.4, -0.1]), (r, [5.4, -1.6, -0.1]), (r, [3.7, 2.1, -0.1]), (r, [1.8, 4.1, -0.1]),
        (g, [3.9, 5.1, -0.1]), (g, [2.0, 7.0, -0.1]), (g, [0.0, 7.7, -0.1]), (g, [-2.0, 7.0, -0.1]), (g, [-3.9, 5.1, -0.1]),
        (l, [2.2, 4.1, -0.1]), (l, [4.4, 2.7, -0.1]), (l, [5.5, 0.4, -0.1]), (l, [5.5, -3.4, -0.1]),
    ];
    for (i, (s, c)) in at.iter().enumerate() {
        s.hub(k, [c[0], c[1], 0.45], [0.0, 0.0, 1.0], 0.44, 0.5, 6, Dab::JointDark, Dab::Joint);
        // (one is always gone, and it is never the same one)
        if k.l.seed as usize % BULBS != i { bulb(k, s, *c, &[(0.50, 0.26), (0.0, 0.60), (-0.50, 0.26)], 6, [(i * 4) as f32, 48.0, 4.0, 4.0]) }
    }
}

/// One of the two things she walks on: half of a pair of shears, with a knee in it.
fn half(k: &mut Kit) {
    let u = k.k;
    let [hi, kn, an, ft] = leg_at(k);
    let part = Part::Leg(k.side() as i8);
    // (the small bow is for a thumb, and goes before her; the other one is for all the rest of a hand)
    let thumb = k.made() > 0.0;
    let back = if thumb { -1.0f32 } else { 1.0 };
    if shell::open(&k.l) {
        // (where it has rusted through one sees what was laid in to stiffen it)
        for (a, b) in [(hi, kn), (kn, an)] { girder(k, a.p([0.0, -0.8, 0.0]), b.p([0.0, 0.8, 0.0]), 0.6 * u, 1.3 * u, Dab::Bone, a.w) }
    }
    // the blade, above the knee and below it, and a little across, so that from in front one sees that it is one
    let from = k.b.v.len();
    case(k, part, [1.0, 12.0], cut(0.55, [0.4, 0.2], [0.5, 0.2]), &same, hi.w, LIDS);
    case(k, part, [13.0, 25.6], cut(0.55, [0.5, 0.2], [0.4, 0.1]), &same, kn.w, LIDS);
    for (at, line) in [
        (hi, [[0.95f32, -0.9f32], [2.45, -3.4], [2.25, -5.2], [1.75, -9.2], [1.05, -11.4], [0.7, -6.0]]),
        (kn, [[0.95, -0.7], [2.40, -3.0], [2.05, -5.0], [1.25, -9.0], [0.25, -12.2], [0.5, -6.0]]),
    ] {
        at.turn(0.0, -90.0, 0.0).sheet(k, [0.0, 0.0, 0.0], &line.map(|p| [p[0] * back, p[1]]), 0.24, 0.0, Dab::Joint);
    }
    let q = ry(-30.0 * k.side());
    let axis = Vec3::new(hi.o.x, 0.0, 0.0);
    for v in &mut k.b.v[from..] { v.p = axis + q * (v.p - axis) }
    // the screw both of them turn on, and the one it has instead of a knee
    hi.hub(k, [0.45, 0.0, 0.0], [1.0, 0.0, 0.0], 1.75, 0.9, 12, Dab::JointDark, Dab::Joint);
    hi.to([0.94, 0.0, 0.0]).turn(24.0, 0.0, 0.0).slab(k, [0.0, 0.0, 0.0], [0.10, 0.44, 3.0], Dab::Black);
    kn.hub(k, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.15, 1.8, 10, Dab::JointDark, Dab::Joint);
    for m in [-1.0f32, 1.0] { kn.flip(k.side() * m).to([0.92, 0.0, 0.0]).turn(-50.0, 0.0, 0.0).slab(k, [0.0, 0.0, 0.0], [0.08, 0.30, 1.8], Dab::Black) }
    // up past the screw to a bow at her waist
    let w = hi.w;
    let b = hi.to([2.5, 6.0, 2.2 * back]).turn(0.0, 90.0 - 24.0 * back, 0.0);
    horn(k, &[hi.p([0.3, 0.4, 0.0]), hi.p([1.0, 2.0, 0.1 * back]), hi.p([2.1, 3.4, 1.0 * back])], &[1.35 * u, 0.95 * u, 0.62 * u], (6, 2), (hi.d([1.0, 0.0, 0.0]), 0.55), Dab::Trim, &move |_| w);
    bow(k, &b, if thumb { [2.0, 2.3] } else { [2.3, 3.4] }, 0.56);
    // shoes: a point, and one has to look twice to see that she has a heel
    let l = k.leg();
    let z0 = k.rest.at(l.bones[3]).z;
    let (f, t) = (l.bones[2], l.bones[3]);
    let on = |p: Vec3| W::mix(f, t, ((z0 - p.z) / (1.2 * u) + 0.5).clamp(0.0, 1.0));
    k.hull(ft.o, rx(90.0), &[[1.7, 0.55, 0.55, 0.0, -0.75], [1.0, 0.85, 0.70, 0.0, -0.85], [-1.2, 1.05, 0.50, 0.0, -0.62], [-3.2, 0.80, 0.26, 0.0, -0.36], [-5.6, 0.14, 0.13, 0.0, -0.16]].map(|r| r.map(|v| v * u)), 0.4, Dab::Rubber, &on);
    an.hub(k, [0.0, -0.1, 0.0], [1.0, 0.0, 0.0], 0.75, 1.3, 8, Dab::JointDark, Dab::Joint);
    ft.block(k, [0.0, 1.35, 0.15], [0.8, 1.3, 0.9], 0.2, Dab::Rubber);
}

fn trunk(k: &mut Kit) {
    let u = k.k;
    let [c, p] = trunk_at(k, 13.0);
    let s = k.s;
    let (cw, pw) = (c.w, p.w);
    if shell::open(&k.l) {
        trunk_bones(k, Works::Box);
    }
    // ---- the coat, which is open
    let sec = |r: f32| Kit::cast(s.torso(r), 0.32, 0.0);
    let uv = crate::body::paint::Layer::Skin.uv(crate::body::paint::unwrap(Part::Torso));
    let rows = [0.0f32, 0.7, 2.2, 4.2, 6.4, 8.6, 10.6, 12.2];
    let front = |i: usize, r: f32| i > 1 || r > 11.0;
    k.b.loft(&rows, &sec, &|r| if r < 0.1 { -0.5 * u } else { 0.0 }, &|_, _| cw, uv, Some(&front));
    let n = k.b.v.len();
    k.b.loft(&rows[1..], &sec, &|_| -0.30 * u, &|_, _| cw, uv, Some(&front));
    k.b.v[n..].iter_mut().for_each(|v| v.c = [40, 34, 34, 255]);
    k.lid_of(&sec(0.0), -0.5 * u, true, Dab::ShellDark, cw);
    // (where the cloth of it lies at a row, so far round from the middle, and so far off)
    let skin = |r: f32, x: f32, t: f32| -> Vec3 { let q = s.torso(r); let z = 1.0 - 0.30 * x.abs().powi(3); Vec3::new(q.hw * x * 0.94 + x.signum() * t * u * x.abs(), q.y, -(q.hf + t * u) * z) };
    for m in [1.0f32, -1.0] {
        // the breast of it on either side, hers left standing open like a door
        let inn = |r: f32| if m > 0.0 { (0.66 - 0.062 * r).max(-0.06) } else { (0.92 - 0.060 * r).max(0.10) };
        let r = [0.5f32, 2.4, 4.6, 7.0, 9.4, 12.0];
        let v: Vec<Vec<Vec3>> = r.iter().map(|r| { let mut v: Vec<Vec3> = [1.0f32, 0.62, 0.0].iter().map(|x| skin(*r, m * (inn(*r) + (0.97 - inn(*r)) * x), 0.10)).collect(); if m < 0.0 { v.reverse() } v }).collect();
        leaf(k, &v, 0.22 * u, [Dab::Shell, Dab::ShellDark], None, &|_| cw);
        // and what is turned back
        let v: Vec<Vec<Vec3>> = [(0.4f32, 0.05f32), (1.5, 0.30), (2.6, 0.42), (3.0, 0.30), (5.0, 0.30), (7.4, 0.17), (9.6, 0.02)].iter().map(|(r, w)| { let mut v = vec![skin(*r, m * (inn(*r) + w), 0.42), skin(*r, m * inn(*r), 0.24)]; if m < 0.0 { v.reverse() } v }).collect();
        leaf(k, &v, 0.16 * u, [Dab::Second, Dab::Second], None, &|_| cw);
        // a collar, that stands up behind and comes to two points
        let v: Vec<Vec<Vec3>> = [(2.0f32, 1.15f32), (0.0, 1.0)].iter().map(|(y, f)| { let mut v: Vec<Vec3> = [(0.0f32, 2.3f32), (1.7, 1.9), (2.7, 0.2), (2.3, -1.9)].iter().enumerate().map(|(i, (x, z))| c.p([m * x * f, y * [1.0, 0.95, 0.8, 1.25][i] - 0.2, 0.2 + z * f])).collect(); if m > 0.0 { v.reverse() } v }).collect();
        leaf(k, &v, -0.16 * u, [Dab::Shell, Dab::Second], None, &|_| cw);
    }
    // (who she is, for those who do not know it yet)
    let (a, b, up) = (skin(2.9, 0.94, 0.62), skin(2.9, 0.48, 0.62), Vec3::Y);
    let (r, o) = ((b - a).normalize_or(Vec3::NEG_X), ((a + b) * 0.5 - c.o) / u);
    c.lay(k, [o.x, o.y, o.z], r, up, 2.3, [0, 12, 25, 10]);
    let r = (skin(5.4, 0.66, 0.0) - skin(5.4, 0.92, 0.0)).normalize_or(Vec3::NEG_X);
    let t = At { o: skin(5.4, 0.79, 0.16), q: Quat::from_mat3(&glam::Mat3::from_cols(-r, up, -r.cross(up))), ..c };
    t.block(k, [0.0, -0.5, 0.0], [1.9, 1.3, 0.3], 0.08, Dab::ShellDark);
    square(k, 0, |k| t.block(k, [0.55, 0.5, 0.05], [0.7, 1.5, 0.16], 0.05, Dab::Own));
    t.slab(k, [-0.15, 0.7, 0.05], [0.30, 1.8, 0.14], Dab::Joint);
    t.wedge(k, [-0.65, 0.45, 0.0], [0.7, 1.0, 0.18], [1.7, 1.0], Dab::Trim);
    let b = skin(11.2, 0.05, 0.36);
    k.hub(b, Vec3::NEG_Z, 0.52 * u, 0.4 * u, 8, Dab::Trim, Dab::Trim, cw);
    // ---- what is in it: a cage, and in the cage what she talks with
    for i in 0..5 {
        let y = -1.5 - 1.42 * i as f32;
        let (o, w) = ([3.3f32, 3.6, 3.5, 3.0, 2.3][i], 0.36 - 0.02 * i as f32);
        for m in [1.0f32, -1.0] {
            let b = c.flip(m);
            horn(k, &[b.p([o * 0.95, y + 0.6, 1.4]), b.p([o * 1.06, y + 0.2, -0.8]), b.p([o * 0.66, y - 0.5, -2.35]), b.p([0.40, y - 0.9, -2.75])], &[w, w, w * 0.9, w * 0.6].map(|r| r * u), (3, 2), (c.d([0.0, 0.0, 1.0]), 0.8), Dab::Own, &move |_| cw);
        }
    }
    horn(k, &[c.p([0.0, -0.7, -2.2]), c.p([0.0, -1.7, -2.8]), c.p([0.0, -3.0, -3.0]), c.p([0.0, -6.0, -2.95]), c.p([0.0, -8.7, -2.2])], &[0.30, 0.95, 0.46, 0.50, 0.05].map(|r| r * u), (4, 2), (c.d([0.0, 0.0, 1.0]), 0.42), Dab::Own, &move |_| cw);
    for m in [-1.0f32, 1.0] {
        let b = c.flip(m);
        horn(k, &[b.p([0.4, -1.3, -2.9]), b.p([2.2, -0.6, -2.5]), b.p([4.2, -0.9, -1.0])], &[0.36 * u, 0.28 * u, 0.34 * u], (5, 2), (Vec3::Y, 1.0), Dab::Own, &move |_| cw);
    }
    let n = k.b.v.len();
    k.bellows(c.p([-1.5, -1.6, -0.5]), c.p([-1.3, -6.0, -0.5]), 1.55 * u, 0.42 * u, 4, &move |_| cw);
    swap(k, n, Dab::Rubber, Dab::Trim);
    c.hose(k, &[[-1.4, -1.6, -0.5], [-0.8, -0.6, -1.0], [0.0, 0.2, -0.6]], 0.42, Dab::Rubber);
    // ---- what the arms hang from
    for (i, m) in [-1.0f32, 1.0].into_iter().enumerate() {
        let a = s.arm_at(m);
        let (x0, x1) = (3.6 * u, a.x - s.arm(m, 1.5).hw + 0.25 * u);
        k.hub(Vec3::new(m * (x0 + x1) * 0.5, a.joint, 0.0), Vec3::X, 1.3 * u, x1 - x0, 10, Dab::Rubber, Dab::Black, cw);
        if k.bare[1 + i] { k.socket(Vec3::new(m * x1, a.joint, 0.0), Vec3::X * m, 1.1 * u, cw) }
    }
    neck(k, &c);
    small(k, &c);
    // ---- under the coat there is her back, and it goes down to a basin
    let y0 = s.torso(9.0).y;
    let hip = At::new(Vec3::new(0.0, s.leg_at(1.0).hip.max(s.leg_at(-1.0).hip), 0.0), u, 1.0, B::Pelvis);
    let long = (y0 - hip.o.y) / u;
    for i in 0..6 {
        let t = i as f32 / 5.0;
        let q = At { w: blend(cw, pw, t), ..hip }.to([0.0, long + (0.9 - long) * t, 1.2]);
        q.hub(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.95, 0.62, 8, Dab::Own, Dab::Black);
        q.cone(k, [0.0, 0.0, 0.6], [0.0, -0.5, 1.9], 0.42, 0.06, 4, Dab::Own, Dab::Own);
    }
    for m in [1.0f32, -1.0] {
        let b = hip.flip(m);
        let mut v = [[[0.4f32, 2.5, 2.1], [2.0, 3.5, 1.7], [3.1, 3.2, 0.2], [2.7, 2.2, -1.7]], [[0.5, 1.2, 1.9], [1.7, 1.7, 1.4], [2.1, 1.5, 0.1], [1.7, 0.9, -1.6]], [[0.25, -0.4, 1.3], [0.5, -0.6, 1.0], [0.75, -0.7, 0.1], [0.45, -0.7, -1.3]]].map(|r| r.map(|q| b.p(q)).to_vec()).to_vec();
        if m < 0.0 { for r in &mut v { r.reverse() } }
        leaf(k, &v, 0.40 * u, [Dab::Own, Dab::Own], None, &|_| pw);
        // sinews, from the one to the other
        horn(k, &[c.flip(m).p([1.6, -8.4, -1.0]), hip.flip(m).p([1.5, 4.2, -1.4]), hip.flip(m).p([2.0, 2.2, -1.3])], &[0.20 * u, 0.40 * u, 0.16 * u], (5, 2), (Vec3::Z, 1.0), Dab::Rubber, &move |t| blend(cw, pw, t));
    }
    for (i, m) in [-1.0f32, 1.0].into_iter().enumerate() {
        let q = s.leg_at(m);
        k.hub(Vec3::new(m * q.x * 0.42, q.hip, 0.0), Vec3::X, 0.85 * u, q.x * 0.84, 8, Dab::JointDark, Dab::Joint, pw);
        if k.bare[3 + i] { k.socket(Vec3::new(m * q.x * 0.84, q.hip, 0.0), Vec3::X * m, 1.0 * u, pw) }
    }
    // the tails of the coat, cut to a point
    for (m, long) in [(1.0f32, 21.0f32), (-1.0, 24.0)] {
        let b = c.flip(m);
        let mut v = [(0.0f32, 0.9f32, 2.5f32), (0.22, 0.7, 2.9), (0.6, 0.7, 2.7), (1.0, 1.2, 1.5)].map(|(t, x0, x1)| vec![b.p([x1, -8.7 - long * t, 1.4 + 1.1 * t]), b.p([(x0 + x1) * 0.5, -8.7 - long * t, 2.2 + 0.9 * t]), b.p([x0, -8.7 - long * t, 2.3 + 0.7 * t])]).to_vec();
        if m < 0.0 { for r in &mut v { r.reverse() } }
        leaf(k, &v, 0.18 * u, [Dab::Shell, Dab::Second], None, &trails(k, 2.0));
    }
    rack(k, &c);
}
/// What carries whatever hangs down behind her: her back, as far as the waist, and from there on something that swings, but
/// only half as far as it would by itself.
fn trails(k: &Kit, over: f32) -> impl Fn(Vec3) -> W {
    let (low, u) = (k.rest.at(B::FlapB).y, k.k);
    move |p: Vec3| { let t = ((low + over * u - p.y) / (over * u)).clamp(0.0, 1.0); W::four([(B::Chest, 1.0 - t), (B::Pelvis, t * 0.5), (B::FlapB, t * 0.5), (B::Root, 0.0)]) }
}
/// Two that grew at the breast bone, and are never still: they go along with whatever the rest of her is doing, a little
/// behind it.
fn small(k: &mut Kit, c: &At) {
    let u = k.k;
    let busy = |head: f32, l: f32, r: f32| W::four([(B::Chest, 1.0 - head - l - r), (B::Head, head), (B::FArmL, l), (B::FArmR, r)]);
    for (m, wv, el, wr) in [(1.0f32, busy(0.16, 0.0, 0.16), [3.1f32, -4.6, -5.0], [0.9f32, -3.7, -8.0]), (-1.0, busy(0.24, 0.10, 0.0), [2.7, -5.8, -4.4], [1.5, -5.9, -7.8])] {
        let b = c.flip(m);
        let v = At { w: wv, ..b };
        let (a, e, w) = (b.p([0.45, -1.5, -2.9]), b.p(el), b.p(wr));
        horn(k, &[a, b.p([1.5, -1.9, -3.9]), a.lerp(e, 0.72) + b.d([0.5, 0.5, 0.0]) * u, e], &[0.46 * u, 0.40 * u, 0.24 * u, 0.32 * u], (5, 1), (Vec3::Y, 1.0), Dab::Own, &|t| if t < 0.4 { b.w } else { wv });
        v.hub(k, el, [1.0, 0.3, 0.0], 0.42, 0.7, 6, Dab::JointDark, Dab::Joint);
        for o in [-0.16f32, 0.16] { horn(k, &[e + Vec3::Y * o * u, e.lerp(w, 0.5) + Vec3::Y * o * 1.8 * u, w], &[0.20 * u, 0.17 * u, 0.20 * u], (4, 1), (Vec3::Y, 1.0), Dab::Own, &move |_| wv) }
        // a palm no larger than a coin, and three fingers and a thumb round what it has hold of
        let q = At { o: w, q: facing((w - e).normalize_or(Vec3::NEG_Z) * -1.0, Vec3::Y), m: 1.0, ..v };
        q.block(k, [0.0, -0.45, 0.0], [0.95, 1.0, 0.42], 0.14, Dab::Own);
        for i in 0..3 {
            let x = -0.36 + 0.36 * i as f32;
            horn(k, &[q.p([x, -0.8, 0.0]), q.p([x * 1.3, -1.5, 0.22]), q.p([x * 1.2, -1.9, -0.2])], &[0.17 * u, 0.14 * u, 0.05 * u], (4, 1), (Vec3::X, 1.0), Dab::Own, &move |_| wv);
        }
        horn(k, &[q.p([0.42 * m, -0.4, -0.1]), q.p([0.7 * m, -1.0, -0.5]), q.p([0.2 * m, -1.6, -0.6])], &[0.18 * u, 0.15 * u, 0.05 * u], (4, 1), (Vec3::X, 1.0), Dab::Own, &move |_| wv);
        if m > 0.0 {
            // a comb, and it has had a good many through it
            let t = q.to([0.0, -1.6, -0.25]).turn(8.0, 0.0, 74.0);
            square(k, 0, |k| {
                t.block(k, [0.0, -0.4, 0.0], [0.7, 4.6, 0.22], 0.06, Dab::Own);
                for i in 0..9 { t.slab(k, [0.75, 1.55 - 0.48 * i as f32, 0.0], [1.0, 0.20, 0.12], Dab::Own) }
            });
        } else {
            // and the smallest pair of all of them, for ears
            for e in [-1.0f32, 1.0] {
                let t = q.to([0.0, -1.7, -0.2]).turn(0.0, 0.0, 15.0 * e);
                t.sheet(k, [0.0, 0.0, 0.05 * e], &[[-0.18, 0.1], [0.18, 0.1], [0.10, -1.6], [0.0, -2.3], [-0.14, -1.6]], 0.12, 0.0, Dab::Joint);
                bow(k, &t.to([-0.16 * e, 0.8, 0.0]), [0.36, 0.50], 0.12);
            }
        }
    }
}
/// What hangs down her back: a rail, a number to every hook, and on the hooks what she has kept.
fn rack(k: &mut Kit, c: &At) {
    let u = k.k;
    let z = 3.5 + guest(k)[1] * 0.4;
    c.hub(k, [0.0, -1.5, z], [1.0, 0.0, 0.0], 0.24, 9.4, 6, Dab::JointDark, Dab::Joint);
    for m in [-1.0f32, 1.0] { c.flip(m).block(k, [2.4, -1.6, z - 0.7], [0.6, 0.8, 1.6], 0.1, Dab::JointDark) }
    c.decal(k, [0.0, -0.75, z + 0.02], On::Back, 9.2, [0, 0, 80, 10]);
    c.block(k, [0.0, -0.75, z - 0.14], [9.6, 1.3, 0.24], 0.06, Dab::Second);
    const HAIR: [([u8; 3], f32, f32); 6] = [([226, 188, 110], 13.0, 0.86), ([62, 54, 70], 18.0, 0.96), ([214, 88, 42], 22.0, 1.0), ([190, 184, 174], 15.0, 0.80), ([206, 124, 136], 20.0, 0.88), ([122, 72, 44], 16.0, 1.0)];
    let (chest, on) = (c.w, trails(k, 3.5));
    for (i, (col, long, r)) in HAIR.into_iter().enumerate() {
        if !kept(k, 60 + i as i64) { continue }
        let x = 3.95 - 1.58 * i as f32;
        c.slab(k, [x, -1.85, z + 0.25], [0.24, 0.9, 0.24], Dab::Joint);
        let sway = if i % 2 == 0 { 0.4 } else { -0.3 };
        let p = [c.p([x, -2.3, z + 0.35]), c.p([x + sway, -2.2 - long * 0.35, z + 0.4]), c.p([x * 0.86 - sway, -2.2 - long * 0.7, z + 0.1]), c.p([x * 0.8, -2.2 - long, z])];
        let n = k.b.v.len();
        square(k, 1, |k| plait(k, &p, r * 0.92 * u, (long * 0.52) as usize, Vec3::Z, Dab::Own, &on));
        tint(k, n, col);
        for (at, w) in [(p[0], chest), (p[3] + Vec3::Y * 0.2 * u, on(p[3]))] { k.plate(at, Vec3::new(1.15 * r, 0.42, 0.95 * r) * u, Quat::IDENTITY, Dab::Trim, w) }
    }
}
/// It is a good deal longer than it need be, and all of it is seen.
fn neck(k: &mut Kit, c: &At) {
    let u = k.k;
    let long = (k.s.chin - k.s.shoulder) / u;
    let on = |t: f32| if t < 0.2 { W::mix(B::Chest, B::Neck, t * 5.0) } else { W::mix(B::Neck, B::Head, (t - 0.75) * 2.0) };
    let way = |t: f32| [0.0, 0.2 + (long - 1.0) * t, 0.35 + 0.65 * (t * 3.0).sin()];
    for i in 0..7 {
        let t = i as f32 / 6.0;
        let q = At { w: on(t), ..*c }.to(way(t));
        q.hub(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.10 - 0.2 * t, 0.44, 6, Dab::Own, Dab::Black);
        let w = q.w;
        horn(k, &[q.p([0.0, 0.1, 0.6]), q.p([0.0, -0.1, 1.5]), q.p([0.0, -0.7, 2.2])], &[0.46 * u, 0.30 * u, 0.03 * u], (4, 1), (Vec3::X, 0.6), Dab::Own, &move |_| w);
        for m in [-1.0f32, 1.0] { horn(k, &[q.flip(m).p([0.6, 0.05, 0.2]), q.flip(m).p([1.6, -0.3, 0.6])], &[0.34 * u, 0.03 * u], (3, 1), (Vec3::Y, 1.0), Dab::Own, &move |_| w) }
    }
    // a windpipe, and what turns her head
    k.bellows(c.p([0.0, long - 0.9, -0.55]), c.p([0.0, 0.1, -0.5]), 0.62 * u, 0.16 * u, 4, &|t| on(1.0 - t));
    for m in [-1.0f32, 1.0] {
        let b = c.flip(m);
        horn(k, &[b.p([0.9, long - 0.9, 0.7]), b.p([1.1, long * 0.5, 0.3]), b.p([1.9, 0.1, -1.3])], &[0.16 * u, 0.30 * u, 0.18 * u], (4, 2), (Vec3::X, 1.0), Dab::Rubber, &|t| on(1.0 - t));
    }
    for m in [-1.0f32, 1.0] {
        let b = c.flip(m);
        horn(k, &[b.p([0.5, long * 0.55, 0.9]), b.p([1.5, 1.0, 0.7]), b.p([4.3, -0.5, 0.2])], &[0.20 * u, 0.75 * u, 0.45 * u], (6, 2), (Vec3::Z, 0.8), Dab::Rubber, &|t| on(0.55 - t));
    }
    if k.bare[0] { k.socket(c.p([0.0, long - 0.9, 0.3]), Vec3::Y, 1.1 * u, W::one(B::Neck)) }
}
/// Her left. The sleeve is off it, and so is whatever was under the sleeve.
fn shears(k: &mut Kit) {
    let u = k.k;
    let [sh, el, wr, ha] = arm_at(k);
    let [.., fi, _] = k.arm().upper;
    let (sw, ew) = (sh.w, el.w);
    sh.hub(k, [-0.3, 0.0, 0.0], [1.0, 0.0, 0.0], 1.35, 1.9, 10, Dab::Rubber, Dab::JointDark);
    sh.hub(k, [0.8, 0.0, 0.0], [1.0, 0.0, 0.0], 0.8, 0.7, 8, Dab::Joint, Dab::JointDark);
    // what was left of the sleeve when she had done with it
    for (i, (a, l)) in [(-1.0f32, 3.0f32), (-0.35, 4.4), (0.35, 2.6), (1.0, 3.8), (1.7, 2.2)].into_iter().enumerate() {
        if !kept(k, 30 + i as i64) { continue }
        let q = sh.to([1.15 * a.cos(), 0.9, 1.5 * a.sin()]).turn(0.0, -a.to_degrees(), 14.0);
        q.wedge(k, [0.2, -l * 0.5, 0.0], [0.20, l, 1.3], [1.0, 0.12], if i % 2 == 0 { Dab::Shell } else { Dab::ShellDark });
    }
    sh.hull(k, [0.1, 0.9, 0.0], &[[1.0, 0.7, 0.9, 0.0, 0.0], [0.5, 1.4, 1.7, 0.0, 0.0], [-0.4, 1.65, 1.95, 0.0, 0.0]], 0.42, Dab::Shell);
    // bone, and what pulls at it
    horn(k, &[sh.p([0.0, -0.4, 0.0]), sh.p([0.2, -4.0, 0.3]), sh.p([0.0, -10.2, 0.0])], &[1.0 * u, 0.56 * u, 0.85 * u], (6, 2), (Vec3::Z, 1.0), Dab::Own, &move |_| sw);
    for (z, r) in [(-1.0f32, 0.62f32), (1.1, 0.5)] {
        horn(k, &[sh.p([0.3, -0.7, z * 0.8]), sh.p([0.4, -5.0, z * 1.3]), sh.p([0.1, -9.6, z * 0.8])], &[0.20 * u, r * u, 0.16 * u], (6, 2), (Vec3::Z, 1.0), Dab::Rubber, &move |_| sw);
    }
    el.hub(k, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.15, 1.5, 10, Dab::Own, Dab::JointDark);
    el.hub(k, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 0.62, 2.3, 8, Dab::JointDark, Dab::Joint);
    for z in [-0.62f32, 0.62] {
        horn(k, &[el.p([0.0, -0.4, z]), el.p([0.3, -4.4, z * 1.7]), el.p([0.0, -9.5, z * 0.9])], &[0.60 * u, 0.40 * u, 0.52 * u], (5, 2), (Vec3::Z, 1.0), Dab::Own, &move |_| ew);
    }
    // the fixed blade is the hand, and the other one is all its fingers
    let hand = k.arm().hand / u;
    wr.block(k, [0.0, 0.15, 0.0], [1.5, 1.3, 2.4], 0.3, Dab::JointDark);
    wr.bolts(k, [0.76, 0.15, -0.8], [0.76, 0.15, 0.8], 2, [1.0, 0.0, 0.0], 0.26, Dab::Joint);
    let q = ha.to([0.0, -0.5 * hand, 0.0]);
    q.hub(k, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.10, 1.3, 10, Dab::JointDark, Dab::Joint);
    q.to([0.0, 0.0, -0.68]).turn(0.0, 0.0, 30.0).slab(k, [0.0, 0.0, 0.0], [0.30, 1.6, 0.08], Dab::Black);
    blade(k, &q.to([0.0, 0.0, 0.25]), 13.4, 2.5, 1.0);
    bow(k, &q.to([0.5, 2.7, 0.25]), [1.5, 1.8], 0.46);
    let f = q.on(fi).turn(0.0, 0.0, 74.0);
    blade(k, &f.to([0.0, 0.0, -0.25]), 13.4, 2.5, -1.0);
    let b = f.to([-0.9, 3.1, -0.25]);
    bow(k, &b, [1.6, 2.1], 0.48);
    // and what shuts it
    ram(k, el.p([-0.9, -1.2, -0.3]), b.p([0.0, 2.1, 0.0]), 0.42 * u, Dab::Second, ew, f.w);
    let fw = f.w;
    wire(k, &[el.p([0.5, -1.0, 1.0]), el.p([1.1, -5.0, 1.2]), el.p([0.8, -8.6, 0.6]), q.p([0.7, 1.2, 0.3])], 0.16 * u, 0, &move |t| if t < 0.7 { ew } else { fw });
    // somebody's, that was caught in the screw
    let n = k.b.v.len();
    let hw = q.w;
    for (x, l) in [(-0.5f32, 5.6f32), (0.1, 7.2), (0.6, 4.8)] {
        horn(k, &[q.p([x * 0.6, -0.3, -0.66]), q.p([x * 1.8 + 0.3, -l * 0.4, -1.0]), q.p([x * 1.2, -l * 0.8, -0.9]), q.p([x * 2.4, -l, -1.1])], &[0.10 * u, 0.09 * u, 0.07 * u, 0.02 * u], (3, 2), (Vec3::Z, 1.0), Dab::Own, &move |_| hw);
    }
    tint(k, n, [214, 132, 84]);
}
/// Her right, that is dressed, and gloved, and as gentle as anything.
fn glove(k: &mut Kit) {
    let u = k.k;
    let [sh, el, _, ha] = arm(k, &Arm { upper: [3.4, 8.8], fore: [10.4, 18.0], cuts: [cut(0.40, [0.3, 0.3], [0.3, 0.2]), cut(0.40, [0.3, 0.2], [0.3, 0.2])], drum: [1.05, 2.2], ring: 0.9, link: 0.45 }, Works::Box);
    // a sleeve that was the height of fashion: as wide as her head at the shoulder, and pleated
    for (i, (y, w, d, a)) in [(1.9f32, 1.3f32, 1.5f32, 0.0f32), (0.9, 2.2, 2.4, 3.0), (-0.4, 2.55, 2.75, 5.0), (-1.7, 2.3, 2.5, 6.0), (-2.9, 1.8, 2.0, 6.0)].into_iter().enumerate() {
        if !kept(k, 10 + i as i64) { continue }
        sh.to([0.45, y, 0.0]).turn(0.0, 0.0, a).slack(k, 10 + i as i64).hull(k, [0.0, 0.0, 0.0], &[[0.95, w * 0.62, d * 0.62, 0.0, 0.0], [0.45, w * 0.96, d * 0.96, 0.0, 0.0], [-0.35, w, d, 0.0, 0.0], [-0.75, w * 0.80, d * 0.80, 0.0, 0.0]], 0.46, if i % 2 == 0 { Dab::Shell } else { Dab::ShellLight });
    }
    el.to([0.0, 0.0, 0.9]).turn(-20.0, 0.0, 0.0).cone(k, [0.0, 0.0, 1.6], [0.0, 0.0, 0.0], 0.1, 1.1, 8, Dab::Shell, Dab::Shell);
    // a cuff, turned back, with somebody's number for a link
    el.hull(k, [0.0, -8.7, 0.0], &[[1.5, 1.0, 1.15, 0.0, 0.0], [1.2, 1.35, 1.55, 0.0, 0.0], [-0.9, 1.65, 1.85, 0.0, 0.0], [-1.0, 1.2, 1.4, 0.0, 0.0]], 0.40, Dab::Second);
    el.hub(k, [1.7, -9.0, 0.0], [1.0, 0.0, 0.0], 0.5, 0.3, 8, Dab::Trim, Dab::Joint);
    if kept(k, 20) { for i in 0..4 { el.bolt(k, [1.12 + 0.03 * i as f32, -3.0 - 1.15 * i as f32, 0.75], [1.0, 0.0, 0.25], 0.30, Dab::Trim) } }
    // the hand
    let [.., fi, th] = k.arm().upper;
    let fore = k.side() * k.made();
    let w = ha.w;
    k.hull(ha.p([0.0, 0.2, 0.0]), Quat::IDENTITY, &[[0.0, 0.46, 0.70, 0.0, 0.0], [-0.6, 0.56, 0.88, 0.0, 0.0], [-2.1, 0.56, 1.20, 0.0, 0.0], [-2.9, 0.40, 1.08, 0.0, -0.04]].map(|r| r.map(|v| v * u)), 0.40, Dab::Own, &|_| w);
    for (i, (l, spread)) in [(1.0f32, 0.1f32), (1.12, 0.0), (1.04, -0.05), (0.84, -0.55)].into_iter().enumerate() {
        let f = ha.on(fi);
        let z = (-0.84 + 0.56 * i as f32) * fore;
        let e = |x: f32, y: f32, o: f32| f.p([x, -2.45 - y * l, z * (1.0 + o) - spread * y * 0.16 * fore]);
        horn(k, &[e(0.02, 0.0, 0.0), e(0.26, 1.35, 0.06), e(0.10, 2.75, 0.10), e(-0.55, 4.0, 0.12)], &[0.37 * u, 0.29 * u, 0.24 * u, 0.14 * u], (6, 1), (Vec3::X, 1.0), Dab::Own, &move |_| f.w);
        horn(k, &[e(-0.42, 3.75, 0.12), e(-0.95, 4.6, 0.12), e(-1.75, 5.2, 0.12)], &[0.19 * u, 0.15 * u, 0.02 * u], (4, 1), (Vec3::X, 0.6), Dab::Trim, &move |_| f.w);
    }
    let t = ha.on(th);
    horn(k, &[t.p([-0.1, -0.4, -0.7 * fore]), t.p([-0.4, -1.5, -1.6 * fore]), t.p([-0.8, -2.8, -2.0 * fore])], &[0.36 * u, 0.30 * u, 0.18 * u], (6, 1), (Vec3::X, 1.0), Dab::Own, &move |_| t.w);
    horn(k, &[t.p([-0.72, -2.55, -1.95 * fore]), t.p([-1.1, -3.5, -2.1 * fore]), t.p([-1.6, -4.1, -2.1 * fore])], &[0.20 * u, 0.15 * u, 0.02 * u], (4, 1), (Vec3::X, 0.6), Dab::Trim, &move |_| t.w);
}

pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let made = if q.l.seat.arm() && seat.arm() { q.l.seat } else { seat };
    let chalk = ink(0xDDE6E4, Stuff::Cloth);
    let left = made == Seat::LegL;
    let body = |part: Part, p: Pt| -> Ink {
        let tin = Ink::new(t.shell, Stuff::Metal).lit(if p.g.rem_euclid(5) == 2 { -0.8 } else if p.g.rem_euclid(5) == 3 { 0.7 } else { 0.0 });
        match part {
            // ground hollow, blue at the back of it and white at the edge; and whose they were is let into the one of them
            Part::Leg(_) => {
                let steel = Ink::new(t.joint, Stuff::Metal);
                let x = if left == p.out { p.x } else { -1 - p.x };
                let word = p.out && shell::written("GRAND HOTEL", p.y - 5, if left { p.x + 3 } else { 1 - p.x });
                let inch = p.out && p.y % 4 == 0 && x < if p.y % 16 == 0 { -4 } else { -6 };
                if word || inch { return Ink::new(t.joint.scale(if word { 0.42 } else { 0.62 }), Stuff::Metal) }
                let foxed = patch(q.seed, p.g, p.y, 6.0, 0.26 - 0.004 * p.y as f32);
                (if foxed { Ink::new(t.joint.mix(Rgb::hex(0x5A4636), 0.55), Stuff::Metal) } else { steel }).lit(match x { -9..=-6 => -1.2, -5..=0 => -0.4, 1..=4 => 0.3, _ => 1.4 })
            }
            // pressed, to look like cloth; and where it is to be taken in, or off, has been marked
            Part::Torso => if p.f % 2 == 1 && p.y == 12 + p.x * p.x / 9 && p.g % 4 != 0 || p.f == 2 && (p.a() == 7 && p.y % 4 != 0) { chalk } else if p.e() == 0 { tin.seam(0.7) } else { tin },
            Part::Arm(_) => {
                let line = (p.y == 11 || p.y == 30) && p.g % 4 != 0;
                let cross = p.f == 0 && (p.y - 23 == p.x || p.y - 23 == -p.x && p.a() < 3);
                if line || cross { chalk } else if p.out && p.a() == 0 { tin.seam(0.7) } else { tin }
            }
            _ => tin,
        }
    };
    let own = if made == Seat::ArmR { (0xEAE4D8, Stuff::Cloth) } else { (0xCFC4A8, Stuff::Plastic) };
    let pics = |x: i32, y: i32| -> Option<Ink> {
        if seat == Seat::Torso && x < 80 && y < 10 {
            // a number to every hook. (They were rooms, once)
            let (i, j) = (x.div_euclid(10), x.rem_euclid(10));
            let n = format!("{:02}", 11 + (q.seed as i32 + i * 7).rem_euclid(80));
            return Some(if shell::written(&n, j - 1, y - 3) { ink(0x2A2420, Stuff::Enamel) } else if j == 9 { ink(0x3A3430, Stuff::Enamel) } else { ink(0xC8A860, Stuff::Metal) });
        }
        if seat == Seat::Head {
            let edge = x == 0 || x == 47 || y == 0 || y == 27 || y == 14 && (8..40).contains(&x);
            let on = edge || shell::written("GRAND HOTEL", x - 2, y - 4) || shell::written("ROOM 12", x - 10, y - 18);
            return (x < 48 && y < 28 && !(x > 40 && y > 34 - x / 4)).then(|| ink(if on { 0x5A2A22 } else { 0xCBBE9C }, Stuff::Cloth));
        }
        if seat == Seat::Torso && x < 25 && (12..22).contains(&y) {
            let edge = x == 0 || x == 24 || y == 12 || y == 21;
            return Some(if edge || shell::written("SNIPS", x - 3, y - 14) { Ink::new(t.trim, Stuff::Enamel) } else { ink(0xE4DECE, Stuff::Cloth) });
        }
        None
    };
    let cloth = |n: usize, x: i32, y: i32| Some(match n {
        _ if seat == Seat::Head => ink(0xA8803E, Stuff::Metal).lit(0.8 - y as f32 * 0.12),
        // horn, and hair
        0 => ink(if (x * 3 + y * 5) % 11 < 4 { 0x5A3420 } else { 0x9A6434 }, Stuff::Plastic),
        // (one strand over the next, first from the one side and then from the other)
        _ => { let (d, i) = if y < 8 { (x, y) } else { (15 - x, y - 8) }; let e = d * 5 / 8 - i; ink(0xF4EEE4, Stuff::Cloth).lit(if e == 0 || e == -8 { -3.2 } else if (d + i * 2) % 5 == 0 { -1.0 } else if e > 0 { 0.5 } else { -0.5 }) }
    });
    coat(c, q, seat, Stuff::Metal, own, &body, &pics, &cloth);
}

/// A looking-glass. The eyes are two places where the silver has been scratched off from behind, and what comes through is
/// hers; the mouth she has put on herself, in lipstick, and when she is really pleased it goes on over the edge and along
/// the wings. Whoever sat there last is still to be seen in it, and has never once felt as she does.
pub fn face(m: &Mask, st: &FaceState) -> Canvas {
    let mut l = seen(m, st);
    // (she looks at everybody from under them. When they are all the way up something has happened)
    l.lid = l.lid.map(|v| if v > 1.0 { 0.64 + (v - 1.0) * 2.4 } else { v * 0.64 });
    l.slant = l.slant.map(|v| v * (1.0 - 0.85 * l.fear));
    let t = m.tints();
    let mut c = dark(m, 0x59676D);
    let (red, dried, white, pencil) = (t.trim.shift(0.09, 1.3, 0.0), t.trim.shift(-0.14, 0.7, 0.0), t.glow, Rgb::hex(0x17120F));
    let (glad, slant) = (l.smile.clamp(0.0, 1.0), (l.slant[0] + l.slant[1]) * 0.5);
    let afraid = l.fear > 0.15;
    let lit = 0.72 + 0.28 * l.power;
    let shake = if glad > 0.55 { ((l.clock * 23.0).sin() * 1.3) as i32 } else { 0 };
    for y in 0..48 {
        for x in 0..FACE {
            // silver, brighter toward the bulbs, with the damp come through it along the edges
            let (wing, px) = (x >= 38, if x >= 38 { x - 38 } else { x });
            let glare = (px + y * 3 / 4 + if wing { 9 } else { 0 }).rem_euclid(44);
            let mut col = Rgb::hex(0x82949A).lerp(Rgb::hex(0x46535A), (y as f32 / 46.0).clamp(0.0, 1.0)).scale(lit * if glare < 5 { 1.16 } else if glare < 7 { 1.08 } else { 1.0 });
            if l.on {
                // who is in the chair: full face in the middle, and from the side in either wing
                let (dx, dy, rx, ry) = if wing { ((px - shake) as f32 - 6.0, y as f32 - 27.0, 4.6, 8.4) } else { ((px - shake) as f32 - 18.5, y as f32 - 25.5, 13.6, 18.5) };
                let d = visage::oval(dx, dy, rx, ry, 2.3);
                let hair = visage::oval(dx - if wing { 1.6 } else { 0.0 }, dy + ry * 0.10, rx * 1.34, ry * 1.16, 2.4) < 1.0;
                let brow = dy < -ry * 0.62 || wing && dx > rx * 0.45;
                if d < 1.0 && !brow { col = col.lerp(Rgb::hex(0xC6C8C0), 0.42 - 0.16 * d) } else if hair { col = col.lerp(Rgb::hex(0x2A2624), 0.46) } else if dy > ry * 1.02 && (dx / rx).abs() < 1.5 { col = col.lerp(Rgb::hex(0x2C3238), 0.42) }
                // (and the mouth of them says the opposite of whatever she says)
                let (mx, my) = if wing { (dx + rx * 0.60, dy - 4.2) } else { (dx, dy - 13.4) };
                let says = if afraid { mx.abs() < if wing { 2.4 } else { 5.4 } && (my + mx * mx * if wing { 0.30 } else { 0.10 } - 0.8).abs() < 0.8 } else { visage::oval(mx, my, if wing { 1.0 + 0.9 * glad } else { 2.4 + 1.6 * glad }, 0.6 + 2.6 * glad, 2.0) < 1.0 };
                if says { col = col.lerp(if afraid { Rgb::hex(0xF4F6F2) } else { Rgb::hex(0x0E0E12) }, 0.66) }
                if wing {
                    let e = visage::oval(dx + rx * 0.42, dy + 2.6, 1.7, 1.3 + 0.7 * glad, 2.0);
                    if e < 1.0 { col = col.lerp(Rgb::hex(if e < 0.45 { 0x101014 } else { 0xE6E8E4 }), 0.6) }
                }
            }
            let edge = (y.min(47 - y)).min(if wing { 13 - px } else { px.min(37 - px) }) as f32;
            if tile_value(m.seed ^ 0x51F, x as f32 / 4.0, y as f32 / 4.0, 64) * 0.7 + m.h(x as i64 / 2 + 60 * (y as i64 / 2), 7) * 0.3 < 0.46 - 0.085 * edge { col = col.mix(Rgb::hex(0x2A241E), 0.72) }
            c.set(x, y, col);
        }
    }
    // ---- her eyes
    let hum = if l.fear > 0.2 { (l.clock * 33.0).sin() * 0.05 } else { 0.0 };
    for i in 0..2usize {
        let (cx, cy, r) = (if i == 0 { 10.4f32 } else { 27.6 }, 17.4f32, 6.6f32);
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let gone = l.gone(m) == i as i32;
        // (shut for joy they are two slits with the light coming through; shut for anything else there is a line)
        let shut = l.lid[i] < 0.22;
        let brow = st.brow[i].clamp(-1.0, 1.0);
        for y in 6..28 {
            for x in (cx - 9.0) as i32..=(cx + 9.0) as i32 {
                let dx = (x as f32 + 0.5 - cx) / r;
                let dy = (y as f32 + 0.5 - cy) / (5.4 + 1.4 * l.fear) + if shut { 0.06 } else { 0.20 } * dx * out;
                let (d, inn) = (visage::oval(dx, dy, 1.0, 1.0, 1.65), if i == 0 { dx } else { -dx });
                let top = -1.12 + 1.92 * (1.0 - l.lid[i]).clamp(0.0, 1.0) + 0.62 * (l.slant[i].max(0.0) * (0.35 + inn) + (-l.slant[i]).max(0.0) * (0.25 - inn)).max(0.0);
                let shade = || Rgb::hex(0x6470A0).lerp(Rgb::hex(0x3E4470), (dy * 0.5 + 0.5).clamp(0.0, 1.0)).scale(lit);
                if shut {
                    let arc = if glad > 0.45 { 0.62 * dx * dx - 0.30 } else { 0.42 - 0.55 * dx * dx };
                    let v = (dy - arc) * r;
                    if inn > 0.86 || inn < -1.12 { continue }
                    if v.abs() < 1.05 { if glad > 0.45 && !gone { light(&mut c, x, y, white, pencil, l.power) } else { c.set(x, y, pencil) } } else if v < 0.0 && d < 1.0 { c.over(x, y, shade(), 0.8) }
                    continue;
                }
                if d < 1.0 {
                    match slit(&l, i, dx, dy, 1.65) {
                        // (what is shut is painted, as lids are)
                        None => if dy < top { c.set(x, y, if (top - dy) * r < 1.2 { pencil } else { shade() }) } else { c.over(x, y, Rgb::hex(0x3E4450), 0.35) },
                        Some(e) => {
                            let g = (dx - l.gaze[0] * 0.40 - hum).hypot((dy + l.gaze[1] * 0.36) * 0.82);
                            let hole = 0.17 + 0.17 * st.pupil[i] * (1.0 - l.fear);
                            let k = if gone { 0.12 } else { l.power };
                            if g < hole { light(&mut c, x, y, pencil, Rgb::hex(0x0C0B0D), 0.0) } else { light(&mut c, x, y, if g < hole + 0.24 { white.mix(Rgb::hex(0x6E8CB4), 0.62) } else { white }, Rgb::hex(0x23272C), k * if e < 0.10 { 0.66 } else { 1.0 }) }
                        }
                    }
                } else if d < 1.16 && dy < top.max(-0.2) { c.over(x, y, pencil, 0.75) }
            }
        }
        // lashes, on the outside, that go up when everything else does
        for (j, long) in [3.4f32, 4.2, 3.6].into_iter().enumerate() {
            let a = (if shut { -8.0 } else { 14.0 + 26.0 * l.lid[i].min(1.2) } + 24.0 * j as f32).to_radians();
            for n in 0..(long * 2.0) as i32 {
                let q = r * 0.98 + n as f32 * 0.5;
                c.over((cx + out * a.cos() * q) as i32, (cy - a.sin() * q) as i32, pencil, 0.92);
            }
        }
        // and a brow no wider than a hair, that does most of the talking
        for n in 0..26 {
            let u = -1.0 + n as f32 / 12.5;
            let inn = -u * out;
            let y = cy - 8.2 - 2.2 * brow - 2.0 * (1.0 - u * u) + inn * (3.2 * l.slant[i]) + if inn < 0.0 { 0.8 * u * u } else { 0.0 };
            let x = cx + u * 6.6;
            c.over(x as i32, y as i32, pencil, 0.95);
            if u * out < 0.35 { c.over(x as i32, y as i32 + 1, pencil, 0.8) }
        }
        if l.tears > 0.05 { visage::run_down(&mut c, m, (cx + out * 1.5) as i32, 22, 6 + (12.0 * l.tears) as i32, pencil, 80 + i as i64) }
    }
    // ---- the mouth
    let s = 0.26 + 0.78 * l.smile;
    let half = 10.6 + 4.2 * l.wide + 3.2 * glad;
    let gape = (l.open * 9.0).max(if l.teeth > 0.4 { 5.6 * l.teeth } else { 0.0 }).max((glad - 0.62) * 13.0);
    for x in 0..FACE {
        // (past the edge of the glass it goes on along the wing, if there is enough of it)
        let u = if x < 38 { (x as f32 + 0.5 - 19.0) / half } else { (x as f32 - 38.0 + 19.6) / half };
        let far = 1.0 + 1.1 * (glad - 0.42).max(0.0);
        let a = u.abs();
        if a > far { continue }
        let end = (1.0 - (a / far).powf(2.4)).max(0.0);
        let twitch = if l.fear > 0.2 { (x as f32 * 1.3 + l.clock * 27.0).sin() * 1.1 } else { 0.0 };
        let mid = 35.6 + 1.6 * glad - s * 9.0 * a.powf(1.7) + twitch - 1.2 * slant.max(0.0) * (1.0 - a);
        let g = gape * 0.5 * end.powf(0.6);
        let bowed = 1.0 * (-((a - 0.17) / 0.11).powi(2)).exp() - 0.8 * (-(u / 0.07).powi(2)).exp();
        let (up, low) = ((0.8 + 1.5 * end + bowed) * if a > 1.0 { 0.75 } else { 1.0 }, 0.7 + 1.9 * end);
        // pinked, like the edge of a cloth that is not to fray: what is over goes in between what is under
        let saw = (((x as f32 + 0.5).rem_euclid(4.0) - 2.0).abs() - 1.0) * g.min(1.7);
        for y in 10..48 {
            let v = y as f32 + 0.5 - mid;
            if v < -g - up || v > g + low { continue }
            if v.abs() < g {
                let bite = (v - saw).abs() < 0.55 + (g - 2.6).max(0.0);
                if bite { c.set(x, y, Rgb::hex(0x16080A)) } else { light(&mut c, x, y, white.mix(Rgb::hex(0xFFF6E4), 0.5), Rgb::hex(0x8A8880), l.power * if v < saw { 0.96 } else { 0.76 }) }
            } else { light(&mut c, x, y, if v < 0.0 { red.scale(0.86) } else if v - g < 1.0 && a < 0.4 { red.lerp(Rgb::hex(0xFFD8D0), 0.30) } else { red }, dried, 0.88 * l.power) }
        }
    }
    // (her hand slipped, once, at the one end. And a spot, that is put on every morning in the same place)
    for (x, y, a) in [(33i32, 34i32, 0.5f32), (34, 34, 0.42), (35, 35, 0.34), (34, 36, 0.24), (36, 36, 0.2)] { c.over(x, y, dried.lerp(red, 0.5), a) }
    c.set(31, 28, pencil);
    visage::wear(&mut c, m, st, true);
    // ---- thirteen bulbs. When she is pleased they run round her
    for i in 0..BULBS as i32 {
        let run = ((l.clock * 7.0) as i32 - i).rem_euclid(4) == 0;
        let flick = if l.fear > 0.2 { 0.35 + 0.65 * m.h(i as i64, (l.clock * 12.0) as i64) } else if m.h(i as i64, 91) < 0.12 && (l.clock * 5.0 + i as f32).sin() > 0.7 { 0.4 } else { 1.0 };
        let k = l.power * flick * if glad > 0.6 && !run { 0.45 } else { 1.0 };
        for (x, y) in (0..4).flat_map(|y| (0..4).map(move |x| (x, y))) { light(&mut c, i * 4 + x, 48 + y, Rgb::hex(0xFFF0D0).mix(white, 0.3), Rgb::hex(0x4A4640), k) }
    }
    c
}
