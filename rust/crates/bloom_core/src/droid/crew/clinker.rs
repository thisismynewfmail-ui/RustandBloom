//! Clinker, who rakes the slag.
//!
//! It went in, the winter before last, and got out again by itself. What was round it at that moment went cold on the way: the splash still stands up round its head.
//! Half of it has run together and half is what it was. It thinks that it was funny. There was somebody else in the pot at the time, and they are still
//! together; one of the points of the splash is an arm.

use super::hob::{disc, grow, heat, hill, mien, shade, side, spread};
use crate::body::face::{FaceState, FACE};
use crate::body::mesh::{V, W, WHITE};
use crate::body::paint::{unwrap, Layer, Part};
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::color::{Canvas, Rgb};
use crate::droid::book::Mould;
use crate::droid::kit::*;
use crate::droid::shell::{self, Coat, Ink, Stuff};
use crate::droid::visage::{self, Mask};
use crate::droid::yard::*;
use crate::droid::Seat;
use crate::noise::{tile_value, worley2};
use crate::rng::hash01;
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// A heap that stands on two short legs, as broad as it is high, with its hands on the ground.
pub static MOULD: Mould = Mould {
    torso: &[
        [0.0, 6.20, 5.00, 6.00], [1.2, 9.20, 6.80, 8.00], [4.0, 10.60, 8.20, 9.00], [8.0, 10.80, 9.40, 9.00], [12.0, 11.60, 10.20, 8.80], [15.5, 11.80, 10.00, 8.60], [18.0, 10.60, 8.40, 7.80], [20.0, 7.00, 5.60, 5.80],
    ],
    arm: &[[0.0, 2.50, 2.70], [3.0, 2.80, 3.00], [8.2, 2.50, 2.70], [9.5, 2.20, 2.40], [11.5, 3.10, 3.30], [15.0, 3.20, 3.40], [19.0, 2.50, 2.70], [20.0, 2.00, 2.10]],
    leg: &[
        [0.0, 3.40, 3.60, 3.60, 5.40], [3.0, 3.70, 3.90, 3.90, 5.50], [8.0, 3.60, 3.80, 3.80, 5.60], [11.4, 3.20, 3.40, 3.40, 5.60], [12.5, 2.80, 2.80, 2.80, 5.60],
        [14.5, 3.20, 3.20, 3.40, 5.60], [19.0, 3.40, 3.40, 3.60, 5.60], [23.0, 3.60, 3.60, 3.80, 5.60], [26.0, 3.80, 3.80, 3.80, 5.60],
    ],
    head: [11.0, 9.0, 10.0], shoulder: 43.6, hip: 14.4, crotch: 12.8, knee: 8.2, ankle: 2.6, joint: 5.00, elbow: 17.6, wrist: 28.6, hand: 7.4, reach: 14.20, foot: [9.0, 8.0], neck: 2.60,
};

/// What is on the sheet of the trunk, in half texels: the one who is still in it.
const OTHER: [i32; 4] = [0, 0, 30, 38];

pub fn part(k: &mut Kit) {
    match k.seat {
        Seat::Head => lump(k),
        Seat::Torso => heap(k),
        Seat::ArmL | Seat::ArmR => if k.made() > 0.0 { rake(k) } else { flip(k) },
        Seat::LegL | Seat::LegR => stump(k),
    }
}

/// How far out of the round a thing like this is, at a place on it: two slow swells and a quick one.
fn swell(seed: f32, r: f32, a: f32) -> f32 {
    0.50 * (a * 2.0 + r * 0.55 + seed).sin() + 0.34 * (a * 3.0 - r * 0.9 + seed * 2.0).sin() + 0.26 * (a * 5.0 + r * 1.7 + seed * 3.0).sin()
}
/// What it is like where it is not cold yet, at a place so far from the middle of it: red here, and black already there.
fn ember(d: Vec3, y: f32) -> [f32; 3] {
    let t = (0.5 + 0.5 * (y * 0.74 + 1.0).sin() * (d.x.atan2(-d.z) * 3.0 + y * 0.37).sin()).powi(3);
    [0.09 + 0.66 * t, 0.035 + 0.24 * t, 0.027 + 0.055 * t]
}
/// Where the skin of it came to lie: row by row, with the middle of that and the twelve points round it.
type Laid = Vec<((Vec3, [Vec3; 12]), f32)>;
/// The place on it so far down, in rows, and so far round from the front to its right; and which way is out from there.
fn on_skin(v: &Laid, r: f32, a: f32) -> (Vec3, Vec3) {
    let j = v.iter().rposition(|q| q.1 <= r).unwrap_or(0).min(v.len() - 2);
    let t = ((r - v[j].1) / (v[j + 1].1 - v[j].1)).clamp(0.0, 1.0);
    let x = (1.0 - a / TAU * 12.0).rem_euclid(12.0);
    let (i, f) = (x as usize % 12, x.fract());
    let [(c0, p0), (c1, p1)] = [j, j + 1].map(|j| { let (c, p) = v[j].0; (c, p[i].lerp(p[(i + 1) % 12], f)) });
    let (c, p) = (c0.lerp(c1, t), p0.lerp(p1, t));
    (p, ((p - c) * Vec3::new(1.0, 0.0, 1.0)).normalize_or(Vec3::NEG_Z))
}
/// The skin of a length of it, that has run and gone cold: as `Kit::shell` lays it on, but with every point of it pushed out or in by `push`, which is told the row and
/// how far round, and says how far out and how far down.
fn rind(k: &mut Kit, part: Part, rows: &[f32], sec: &dyn Fn(f32) -> Sec, push: &dyn Fn(f32, f32) -> [f32; 2], w: &dyn Fn(Vec3) -> W, lids: [Option<Dab>; 2]) -> Laid {
    let uv = Layer::Skin.uv(unwrap(part));
    // (as much of the picture to one side of it as to another, whatever `Part` calls them)
    let cols: [f32; 13] = std::array::from_fn(|i| (uv.width() * i as f32 / 12.0).clamp(0.02, uv.width() - 0.02));
    let ring = |r: f32| -> (Vec3, [Vec3; 12]) {
        let q = Kit::round(sec(r), 1.0);
        let c = Vec3::new(q.cx, q.y, q.cz + (q.hb - q.hf) * 0.5);
        (c, q.ring(0.0).map(|p| { let d = p - c; let [out, down] = push(r, d.x.atan2(-d.z)); p + d.normalize_or(Vec3::X) * out - Vec3::Y * down }))
    };
    let at: Laid = rows.iter().map(|r| (ring(*r), *r)).collect();
    let open = shell::open(&k.l);
    for v in at.windows(2) {
        let (((ca, a), ra), ((cb, b), rb)) = (&v[0], &v[1]);
        for i in 0..12 {
            let j = (i + 1) % 12;
            let out = a[i] + a[j] + b[i] + b[j] - (*ca + *cb) * 2.0;
            let q = |p: Vec3, u: f32, r: f32| V { p, uv: Vec2::new(uv.x + u, uv.y + r), w: w(p), c: WHITE };
            side(k, [q(a[i], cols[i], *ra), q(b[i], cols[i], *rb), q(b[j], cols[i + 1], *rb), q(a[j], cols[i + 1], *ra)], out);
            if open {
                let (at, u) = (k.dab(Dab::Glow) + Vec2::splat(3.0), k.k);
                let q = |p: Vec3, c0: Vec3| { let (d, [r, g, b]) = (p - c0, ember(p - c0, p.y / u)); V { p: p - d.normalize_or(Vec3::X) * 0.7 * u, uv: at, w: w(p), c: [(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8, 255] } };
                side(k, [q(a[i], *ca), q(b[i], *cb), q(b[j], *cb), q(a[j], *ca)], out);
            }
        }
    }
    for (n, (((c, p), _), d)) in [(&at[0], lids[0]), (&at[at.len() - 1], lids[1])].into_iter().enumerate() {
        let Some(d) = d else { continue };
        let uv = k.dab(d);
        let q = |p: Vec3, x: f32| V { p, uv: uv + Vec2::new(x, 2.0), w: w(p), c: WHITE };
        for i in (0..12).step_by(2) { side(k, [q(*c, 3.0), q(p[i], 1.0), q(p[i + 1], 2.0), q(p[(i + 2) % 12], 1.0)], if n == 0 { Vec3::Y } else { Vec3::NEG_Y }) }
    }
    at
}
/// Something that dropped and set where it fell, or bulged and burst: ring over ring from the top down, each so high, so far across and so far out of the middle; and not
/// round.
#[allow(clippy::too_many_arguments)]
fn clot(k: &mut Kit, at: &At, c: P, p: &[[f32; 4]], seed: f32, rough: f32, n: usize, d: Dab) {
    let (uv, w) = (k.dab(d), at.w);
    let ring = |q: &[f32; 4]| -> Vec<Vec3> { (0..n).map(|i| { let a = i as f32 / n as f32 * TAU; let r = q[1] * (1.0 + rough * swell(seed, q[0] * 0.6, a)); at.p([c[0] + q[2] + a.sin() * r, c[1] + q[0], c[2] + q[3] - a.cos() * r]) }).collect() };
    let rings: Vec<Vec<Vec3>> = p.iter().map(ring).collect();
    let mid = |v: &[Vec3]| v.iter().copied().sum::<Vec3>() / n as f32;
    let fold = |v: f32| { let t = v.rem_euclid(13.2); if t > 6.6 { 13.2 - t } else { t } };
    let wide = p.iter().map(|q| q[1]).fold(0.0, f32::max) * at.u * TAU / n as f32;
    let mut down = 0.0;
    for v in rings.windows(2) {
        let c = (mid(&v[0]) + mid(&v[1])) * 2.0;
        let step = (v[0][0] - v[1][0]).length();
        for i in 0..n {
            let e = (i + 1) % n;
            let q = |p: Vec3, i: usize, y: f32| V { p, uv: uv + Vec2::new(fold(i as f32 * wide), fold(y)), w, c: WHITE };
            side(k, [q(v[0][i], i, down), q(v[1][i], i, down + step), q(v[1][e], i + 1, down + step), q(v[0][e], i + 1, down)], v[0][i] + v[0][e] + v[1][i] + v[1][e] - c);
        }
        down += step;
    }
    let c = mid(&rings[0]);
    let q = |p: Vec3, x: f32| V { p, uv: uv + Vec2::new(x, 2.0), w, c: WHITE };
    for i in (0..n).step_by(2) { side(k, [q(c, 3.0), q(rings[0][i], 1.0), q(rings[0][(i + 1) % n], 2.0), q(rings[0][(i + 2) % n], 1.0)], at.d([0.0, 1.0, 0.0])) }
}
/// What hangs from it. The end of it is the last to go out.
fn drip(k: &mut Kit, at: &At, c: P, r: f32, long: f32, hot: bool) {
    let hang = |down: f32, w: f32, t: f32| [c[0], c[1] - down, c[2], w, t];
    grow(k, at, &[hang(-r * 0.8, r * 1.3, r * 1.2), hang(long * 0.35, r * 0.62, r * 0.6), hang(long * 0.78, r * 0.42, r * 0.42), hang(long * 0.92, r * 0.50, r * 0.50), hang(long + r * 0.4, 0.05, 0.05)], [c[0], c[1], c[2] + 9.0], 5, 1, Dab::Black, at.w);
    if hot {
        let from = k.b.v.len();
        grow(k, at, &[hang(long * 0.70, r * 0.46, r * 0.46), hang(long * 0.92, r * 0.54, r * 0.54), hang(long + r * 0.5, 0.05, 0.05)], [c[0], c[1], c[2] + 9.0], 5, 1, Dab::Glow, at.w);
        let (y0, y1) = (at.p([c[0], c[1] - long * 0.70, c[2]]).y, at.p([c[0], c[1] - long - r * 0.5, c[2]]).y);
        shade(k, from, &|p| { let t = ((y0 - p.y) / (y0 - y1).max(0.01)).clamp(0.0, 1.0); [0.30 + 0.70 * t, 0.08 + 0.60 * t, 0.06 + 0.36 * t] });
    }
}

// ================================================================ head

/// How far down whatever is at a point of its face has come since it was soft, in points of the picture: on its right nothing has, and on its left nearly everything.
fn ran(x: f32, y: f32) -> f32 {
    let t = ((x - 23.0) / 21.0).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t) * (2.0 + 11.5 * (y / 52.0).max(0.0).powf(1.4)) * (0.94 + 0.16 * (x * 0.95 + 1.0).sin() + 0.10 * (x * 2.1).sin())
}
/// Where a point of its face lies, so far round to its right and so far up.
fn slid(x: f32, y: f32) -> P {
    // (what is where is said of a face like other people's, and then that runs)
    let (px, py) = ((0.5 - x / 2.8) * 52.0, (0.5 - 0.5 * y) * 52.0);
    let sy = py - ran(px, py);
    let (a, q) = ((px - 26.0).abs(), px - 26.0);
    let left = ((px - 23.0) / 21.0).clamp(0.0, 1.0);
    let wide = 5.7 + 0.5 * hill(y + 0.1, 0.6) + 1.3 * left * hill(y + 0.60, 0.42) - 1.1 * (-0.6 - y).max(0.0) - 0.9 * (y - 0.6).max(0.0);
    let deep = 6.0 + 0.3 * hill(y + 0.2, 0.5) - 1.4 * (y - 0.6).max(0.0) - 1.0 * (-0.75 - y).max(0.0);
    let brow = 0.95 * hill(sy - 12.6, 2.6) * hill(a - 10.0, 9.0);
    let eyes = -0.80 * hill(a - 10.0, 5.0) * hill(sy - 20.0, 3.6);
    let nose = 1.55 * hill(q, 2.5) * if sy > 29.0 { hill(sy - 29.0, 1.6) } else { 0.40 + 0.60 * hill(sy - 29.0, 6.0) } * ((sy - 14.0) / 6.0).clamp(0.0, 1.0);
    let cheek = 0.85 * hill(a - 14.5, 5.0) * hill(sy - 28.5, 3.4);
    let lips = (0.55 * hill(sy - 34.0, 1.6) + 0.70 * hill(sy - 44.0, 2.0) - 0.30 * hill(sy - 38.5, 3.0)) * hill(q, 15.0);
    let chin = 0.55 * hill(q, 7.0) * hill(sy - 48.5, 2.4);
    let r = brow + eyes + nose + cheek + lips + chin + left * 0.28 * swell(2.0, y * 3.0, x * 2.0);
    [(wide + r) * x.sin(), 5.9 + 6.0 * y, -(deep + r) * x.cos()]
}
fn lump(k: &mut Kit) {
    let h = head_at(k);
    neck_end(k, 3.2);
    h.hull(k, [0.0, 0.0, 0.0], &[[12.4, 2.6, 2.6, 1.0, 2.6], [11.2, 4.6, 3.4, 0.6, 2.4], [7.6, 5.6, 3.9, 0.2, 2.4], [3.6, 5.8, 3.9, -0.2, 2.4], [0.8, 4.6, 3.2, -0.3, 2.0], [-0.4, 3.4, 2.8, -0.2, 1.0]], 0.46, Dab::Shell);
    mien(k, [14, 15], [0.0, 0.0, 52.0, 52.0], &|u, v| h.p(slid((0.5 - u) * 2.8, 1.0 - v * 2.0)));
    // what came up when it did, and set
    square(k, 0, |k| {
        clot(k, &h, [2.0, 11.0, 2.0], &[[2.0, 0.9, 0.4, 0.2], [1.2, 2.3, 0.2, 0.0], [-0.4, 3.2, 0.0, 0.0], [-2.4, 2.6, 0.2, 0.2]], 1.0, 0.26, 8, Dab::Own);
        clot(k, &h, [-3.6, 8.8, 2.4], &[[2.2, 0.9, 0.4, 0.0], [1.0, 2.5, 0.0, 0.0], [-1.6, 3.1, -0.4, 0.0], [-4.6, 2.4, -0.6, 0.2]], 4.0, 0.24, 8, Dab::Own);
        clot(k, &h, [0.2, 6.6, 5.6], &[[3.4, 1.0, 0.0, -0.8], [1.8, 2.8, 0.0, 0.0], [-2.0, 3.2, 0.0, 0.2], [-5.0, 2.4, 0.0, -0.8]], 9.0, 0.22, 8, Dab::Own);
        clot(k, &h, [5.6, 5.4, 2.4], &[[2.2, 0.8, -0.6, 0.0], [1.0, 1.7, 0.0, 0.0], [-1.4, 1.9, 0.0, 0.0], [-3.0, 1.2, -0.4, 0.0]], 7.0, 0.26, 6, Dab::Own);
    });
    // it has run over the one ear and stopped at the jaw
    for (x, z, r, l) in [(-5.7f32, -3.2f32, 0.75f32, 3.0f32), (-6.4, -1.2, 1.0, 4.2), (-6.3, 1.0, 0.9, 3.2), (5.9, 0.2, 0.7, 2.0)] {
        grow(k, &h, &[[x * 0.74, 11.2, z * 0.8, r * 0.7, r * 0.5], [x * 1.00, 8.2, z, r, r * 0.6], [x * 1.10, 4.8, z, r * 0.95, r * 0.7], [x * 1.08, 4.2 - l, z, r * 0.60, r * 0.6], [x * 1.08, 3.7 - l - r, z, 0.08, 0.08]], [0.0, 6.0, 1.0], 5, 1, Dab::Black, h.w);
    }
}

// ================================================================ trunk

/// Where the splash had begun to come to pieces: so far round from the front, how long that is, how thick, and how far over it leans.
const FLUNG: [[f32; 4]; 9] = [[0.62, 2.2, 0.46, 0.5], [0.98, 5.0, 0.62, 0.9], [1.30, 3.0, 0.50, 0.4], [1.62, 8.0, 0.80, 0.8], [2.02, 3.8, 0.56, 0.2], [2.36, 6.6, 0.74, 0.7], [2.86, 3.0, 0.50, 0.3], [3.18, 4.6, 0.60, 0.6], [4.10, 2.2, 0.44, 0.4]];
/// The splash: so far round from the front, 0..1 of the way to its edge. It came up over its right shoulder, and was about to come down on it.
fn splash(g: [f32; 2], a: f32, t: f32) -> P {
    let n = ((a - 0.10) / 4.30).clamp(0.0, 1.0);
    let w = (n * PI).sin().max(0.0).powf(0.70) * (1.18 - 0.62 * n);
    // (it is highest wherever something was just leaving it)
    let high = 9.0 * w + 2.4 * FLUNG.iter().map(|f| hill(a - f[0], 0.10) * f[1] * 0.16).sum::<f32>() * w.min(1.0) + 0.6 * swell(3.0, 0.0, a * 1.7) * w;
    let out = w * (7.4 * t - 6.0 * t * t * t);
    [a.sin() * (8.4 + g[0] + out), -3.0 + (high + 3.0) * t.powf(0.85), -a.cos() * (6.8 + g[1] + out) + 1.2 + 0.4 * g[1]]
}
/// Where it tore across the belly: how far down that is, in rows, so far round from the front.
fn tear(a: f32) -> f32 {
    12.0 + 2.5 * (a * 2.3 + 0.5).sin() + 0.75 * (a * 11.0).sin()
}
fn heap(k: &mut Kit) {
    let u = k.k;
    let [c, p] = trunk_at(k, 17.6);
    let s = k.s;
    let y = |r: f32| (s.torso(r).y - s.torso(0.0).y) / u;
    sockets(k, 2.6, 3.3);
    let g = guest(k);
    // ---- it leans to its right, where most of it ran to, and it is all runnels
    let sec = |r: f32| { let q = s.torso(r); let e = hill(r - 12.0, 6.0); Sec { cx: 1.1 * e * u, hw: q.hw + 0.3 * e * u, ..q } };
    let push = |r: f32, a: f32| -> f32 { let t = (r / 4.0).min(1.0); t * (0.75 * swell(0.6, r * 0.6, a) + 0.75 * (a * 6.0 + 0.7 * (r * 0.5).sin()).sin().abs().sqrt() * (r / 12.0).min(1.2) - 0.3) };
    // (and the hem of it is where it stopped, which is nowhere in particular)
    let sag = |r: f32, a: f32| -> f32 { ((r - 12.0) / 7.0).clamp(0.0, 1.0).powi(2) * (2.6 * (a * 2.5 + 0.6).sin().max(0.0) + 1.8 * (a * 4.0 + 2.0).sin().max(0.0) + 2.4 * hill(a - 1.3, 0.7) - 0.8) };
    let (pe, sp, ch) = (k.rest.at(B::Pelvis).y, k.rest.at(B::Spine).y, k.rest.at(B::Chest).y);
    let carry = move |p: Vec3| if p.y >= ch { W::one(B::Chest) } else if p.y >= sp { W::mix(B::Spine, B::Chest, (p.y - sp) / (ch - sp)) } else { W::mix(B::Pelvis, B::Spine, ((p.y - pe) / (sp - pe)).clamp(0.0, 1.0)) };
    let laid = rind(k, Part::Torso, &[0.0, 1.0, 2.6, 4.6, 6.6, 8.6, 10.6, 12.6, 14.6, 16.4, 18.0, 19.2], &sec, &|r, a| [u * push(r, a), u * sag(r, a)], &carry, [Some(Dab::Black), Some(Dab::Black)]);
    let skin = |r: f32, a: f32, out: f32| -> P { let (p, d) = on_skin(&laid, r, a); (((p - c.o) / u) + d * out).to_array() };
    // where it was still coming down when it stopped, one tongue over another
    square(k, 0, |k| for (i, (a, r, l, w)) in [(1.06f32, 6.8f32, 10.4f32, 2.6f32), (1.66, 4.0, 9.0, 3.0), (2.25, 8.0, 10.0, 2.7), (3.05, 10.0, 8.8, 3.3), (-2.35, 6.0, 8.6, 2.4), (-0.98, 13.0, 5.6, 2.0), (0.30, 14.6, 4.2, 2.4)].into_iter().enumerate() {
        let v: Vec<[f32; 5]> = (0..6).map(|j| {
            let t = j as f32 / 5.0;
            let at = skin((r + l * t).min(19.0), a + 0.10 * (t * 4.0 + i as f32).sin(), 0.60 * t - 0.42);
            let fat = [0.55f32, 0.90, 0.84, 0.98, 1.10, 0.34][j];
            [at[0], at[1] - if j == 5 { 0.5 } else { 0.0 }, at[2], w * fat, 0.90 * fat]
        }).collect();
        grow(k, &At { w: carry(c.p(skin(r + l * 0.5, a, 0.0))), ..c }, &v, [0.0, y(r + l * 0.5), 0.0], 7, 1, Dab::Own, carry(c.p(skin(r + l * 0.5, a, 0.0))));
    });
    // and over all of that a glaze, from under the splash, that was thinner and got further
    square(k, 2, |k| for (i, (a, r, l, w)) in [(0.66f32, 0.8f32, 5.4f32, 1.25f32), (0.98, 0.9, 7.4, 1.7), (-0.52, 0.9, 2.6, 1.0), (-0.74, 0.8, 4.2, 1.3), (2.62, 1.0, 5.6, 1.5), (2.05, 0.9, 6.8, 1.8), (-2.75, 0.9, 3.0, 1.2)].into_iter().enumerate() {
        let v: Vec<[f32; 5]> = (0..6).map(|j| {
            let t = j as f32 / 5.0;
            let at = skin(r + l * t, a + 0.05 * (t * 5.0 + i as f32 * 1.7).sin(), 0.10 + 0.16 * t);
            let fat = [1.30f32, 0.80, 0.62, 0.60, 0.92, 0.26][j];
            [at[0], at[1], at[2], w * fat, [0.30f32, 0.34, 0.36, 0.46, 0.72, 0.20][j]]
        }).collect();
        grow(k, &c, &v, [0.0, y(r + l * 0.5), 0.0], 6, 1, Dab::Own, c.w);
    });
    // and strings of it to the arm, that have not snapped yet. (They have, where there is none)
    let (there, x) = (!k.bare[2], s.arm_at(1.0).x / u);
    let aw = if there { W::one(B::arm(1.0)[1]) } else { c.w };
    for (r, z, d, w) in [(5.6f32, -3.4f32, 1.6f32, 0.62f32), (7.2, 0.6, 2.4, 0.80), (6.2, 3.6, 1.2, 0.5)] {
        let q = sec(r);
        let (x0, x1, y0) = ((q.cx + q.hw) / u - 0.6, x - 1.4, y(r));
        let v = if there {
            [[x0, y0, z, w * 1.7, w * 1.7], [x0 + (x1 - x0) * 0.35, y0 - d * 0.7, z, w * 0.8, w * 0.8], [x0 + (x1 - x0) * 0.65, y0 - d, z * 0.8, w * 0.7, w * 0.7], [x1, y0 - d * 0.5, z * 0.5, w * 1.6, w * 1.6]]
        } else {
            [[x0, y0, z, w * 1.7, w * 1.7], [x0 + 1.5, y0 - 1.0, z, w * 0.8, w * 0.8], [x0 + 1.9, y0 - 1.6 - d, z, w * 0.7, w * 0.7], [x0 + 1.8, y0 - 2.4 - 1.8 * d, z, w * 0.9, w * 0.9]]
        };
        grow(k, &c, &v, [x, 0.0, 0.0], 5, 1, Dab::Black, aw);
    }
    // what was already hard on it broke when it bent, and lies along the tear as ice does along a river: up at the edge, and lit from under there
    square(k, 0, |k| for (i, (a, h, w, up)) in [
        (0.98f32, -1.0f32, 0.23f32, 0.9f32), (0.62, -1.0, 0.20, 1.5), (0.26, -1.0, 0.23, 1.1), (-0.14, -1.0, 0.21, 1.7), (-0.50, -1.0, 0.22, 1.0), (-0.86, -1.0, 0.20, 1.4),
        (0.80, 1.0, 0.22, 1.3), (0.42, 1.0, 0.21, 0.9), (0.06, 1.0, 0.22, 1.6), (-0.32, 1.0, 0.23, 1.1), (-0.70, 1.0, 0.20, 1.5), (-1.02, 1.0, 0.17, 1.0),
    ].into_iter().enumerate() {
        let n = i as f32;
        // (six corners, and no two of these alike; the first two are the edge that stands up)
        let (l, e) = (1.7 + 0.6 * (n * 2.4).sin(), 0.5 + 0.35 * (n * 1.7).cos());
        let v = [[-0.96f32, 0.35 + 0.3 * e, 1.0f32], [0.95, 0.30, 0.75 + 0.3 * e], [1.12, 0.35 + 0.55 * l, 0.42], [0.45 + 0.3 * (n * 3.1).sin(), 0.35 + l, 0.15], [-0.40, 0.35 + 0.92 * l, 0.15], [-1.10, 0.35 + 0.60 * l, 0.36]];
        let put = |q: [f32; 3], less: f32| -> Vec3 { let g = a + q[0] * w; c.p(skin((tear(-g) + h * (q[1] + 0.55 * hill(g - 0.10, 0.42))).clamp(1.0, 19.0), g, 0.25 + up * q[2] - less)) };
        let (top, low) = (v.map(|q| put(q, 0.0)), v.map(|q| put(q, 0.9)));
        let (o, uv, hot) = (top.iter().copied().sum::<Vec3>() / 6.0, k.dab(Dab::Own), k.dab(Dab::Glow) + Vec2::splat(3.0));
        let q = |p: Vec3| V { p, uv: uv + (Vec2::splat(3.4) + Vec2::new(p.x - o.x, p.y - o.y) * 0.7).clamp(Vec2::splat(0.2), Vec2::splat(6.6)), w: carry(p), c: WHITE };
        for j in [0, 2, 4] { side(k, [q(o), q(top[j]), q(top[j + 1]), q(top[(j + 2) % 6])], Vec3::new(a.sin(), 0.0, -a.cos())) }
        for j in 0..6 {
            let e = (j + 1) % 6;
            // (what looks into the tear is as red as that is)
            let lit = |p: Vec3, d: f32| V { p, uv: if j == 0 { hot } else { uv + Vec2::splat(1.0) }, w: carry(p), c: if j == 0 { [(30.0 + 190.0 * d) as u8, (10.0 + 66.0 * d) as u8, (8.0 + 18.0 * d) as u8, 255] } else { [150, 150, 150, 255] } };
            side(k, [lit(top[j], 0.0), lit(low[j], 1.0), lit(low[e], 1.0), lit(top[e], 0.0)], (top[j] + top[e]) * 0.5 - o);
        }
    });
    // (and it draws threads from the one side to the other, as a mouth does that has been shut for some time)
    for (i, (a, b)) in [(0.54f32, 0.47f32), (0.33, 0.38), (0.18, 0.13), (-0.02, -0.10), (-0.26, -0.20), (-0.50, -0.45)].into_iter().enumerate() {
        let w = [0.26f32, 0.18, 0.34, 0.20, 0.30, 0.18][i];
        let v = [(-1.9f32, 0.80f32, 1.5f32), (-0.9, 1.50, 0.95), (0.1, 1.35, 0.42), (0.9, 1.60, 0.95), (1.9, 0.80, 1.5)].map(|(r, out, f)| {
            let g = a + (b - a) * (0.5 + r / 4.2);
            let q = skin(tear(-g) + r, g, out);
            [q[0], q[1], q[2], w * f, w * f * 0.9]
        });
        grow(k, &c, &v, [0.0, 0.0, 0.0], 4, 1, Dab::Black, c.w);
    }
    // from the hem of it, all round
    for (i, a) in [0.30f32, 0.80, 1.45, 2.0, 2.65, 3.3, 4.0, 4.7, 5.3, 5.85].into_iter().enumerate() {
        let l = [4.2f32, 6.0, 5.2, 3.4, 5.4, 3.6, 5.6, 3.8, 5.0, 3.2][i];
        let b = if a > PI { a - TAU } else { a };
        drip(k, &p, [1.0 + a.sin() * 9.8, 0.8 - sag(18.2, b), -a.cos() * 8.0], 1.15, l, i % 4 == 1);
    }
    // ---- on its left it has come off again, and there is what it was: ribs, and some of the plate that was over them
    let f = c.flip(-1.0);
    for i in 0..4 {
        let r = 4.6 + 1.9 * i as f32;
        let q = s.torso(r);
        let (hw, hf, hb) = (q.hw / u + 0.75, q.hf / u, q.hb / u);
        grow(k, &f, &[[hw * 0.72, y(r) + 0.9, hb * 0.76, 0.4, 0.34], [hw * 0.98, y(r) + 0.6, hb * 0.30, 0.56, 0.36], [hw * 1.02, y(r), -hf * 0.22, 0.56, 0.36], [hw * 0.86, y(r) - 0.7, -hf * 0.66, 0.42, 0.32]], [0.0, y(r), 0.0], 5, 2, Dab::Bone, c.w);
    }
    let q = s.torso(3.4);
    let from = k.b.v.len();
    f.to([q.hw / u - 0.4, y(3.4), -q.hf / u * 0.70]).turn(4.0, 38.0, -8.0).sheet(k, [0.0, 0.0, 0.0], &[[-2.4, 2.3], [2.6, 2.6], [3.0, 0.4], [2.2, -1.2], [2.6, -3.0], [0.8, -2.2], [-0.4, -3.6], [-1.6, -1.6], [-3.2, -1.2]], 0.7, 0.16, Dab::Second);
    f.to([q.hw / u + 0.4, y(3.4), 0.8]).turn(0.0, 88.0, -6.0).sheet(k, [0.0, 0.0, 0.0], &[[-2.8, 2.0], [2.6, 1.6], [3.2, -0.6], [1.6, -1.0], [0.8, -2.6], [-0.8, -1.4], [-2.4, -2.0]], 0.7, 0.16, Dab::Second);
    let low = c.p([0.0, y(6.0), 0.0]).y;
    shade(k, from, &|p| { let t = ((p.y - low) / (6.0 * u)).clamp(0.0, 1.0); [0.42 + 0.58 * t, 0.36 + 0.60 * t, 0.30 + 0.62 * t] });
    // ---- what it has won. It keeps them where one can see them
    for (i, (a, r, t)) in [(0.30f32, 4.0f32, 10.0f32), (-0.24, 4.7, -16.0), (0.56, 6.3, 24.0), (0.06, 6.9, 5.0), (-0.42, 7.8, -28.0), (0.34, 8.9, -9.0)].into_iter().enumerate() {
        if !kept(k, 20 + i as i64) { continue }
        let (l, r1) = (skin(r, a + 0.06, 0.0), skin(r, a - 0.06, 0.0));
        let lean = { let (hi, lo) = (skin(r - 0.8, a, 0.0), skin(r + 0.8, a, 0.0)); (hi[2] - lo[2]).atan2(hi[1] - lo[1]).to_degrees() };
        let v = c.to(skin(r, a, [0.30f32, 0.16, 0.24][i % 3])).turn(0.0, (l[2] - r1[2]).atan2(r1[0] - l[0]).to_degrees() + 180.0, 0.0).turn(lean, 0.0, t);
        v.block(k, [0.0, 0.0, 0.0], [2.8, 2.1, 0.5], 0.12, if i % 3 == 2 { Dab::JointDark } else { Dab::Trim });
        v.say(k, &format!("{:02}", (k.l.seed as usize % 97 + i * 31) % 97 + 2), [0.1, 0.0, -0.27], On::Front, 1.25, Dab::Black);
    }

    // ---- the splash, as thin as a leaf, with a bead along the edge of it
    let (cw, uv) = (c.w, k.dab(Dab::Own));
    const N: usize = 30;
    let on = |i: usize| 0.10 + 4.30 * i as f32 / N as f32;
    square(k, 2, |k| for i in 0..N { for j in 0..4 {
        let q = |i: usize, j: usize| V { p: c.p(splash(g, on(i), j as f32 / 4.0)), uv: uv + Vec2::new((i % 5) as f32 * 1.6, j as f32 * 1.6), w: cw, c: WHITE };
        let a = on(i);
        side(k, [q(i, j), q(i, j + 1), q(i + 1, j + 1), q(i + 1, j)], Vec3::new(a.sin(), -0.2, -a.cos()));
    } });
    let rim: Vec<[f32; 5]> = (0..=N).map(|i| { let v = splash(g, on(i), 1.0); [v[0], v[1], v[2], 0.30, 0.30] }).collect();
    grow(k, &c, &rim, [0.0, 2.0, 0.0], 4, 1, Dab::Black, c.w);
    // and what was going on from there, with a drop on the end of each that had not quite let go
    for (i, [a, l, r, lean]) in FLUNG.into_iter().enumerate() {
        let (b, e) = (splash(g, a, 0.86), splash(g, a, 1.0));
        let o = |t: f32| -> P { let d = lean * l * t * t; [e[0] + a.sin() * d - 0.4 * l * lean * t * a.cos(), e[1] + l * (t - 0.22 * lean * t * t), e[2] - a.cos() * d - 0.4 * l * lean * t * a.sin()] };
        let at = |t: f32, q: f32| { let v = o(t); [v[0], v[1], v[2], r * q, r * q] };
        // (a thread, and a drop that is as round as they are)
        let k1 = 0.75 * r / l;
        let (f, h) = (splash(g, a, 0.12), splash(g, a, 0.55));
        let mut v = vec![[f[0], f[1], f[2], r * 0.4, r * 0.3], [h[0], h[1], h[2], r * 0.9, r * 0.6], [b[0], b[1], b[2], r * 1.5, r * 0.9], at(0.30, 0.66), at(0.66, 0.30)];
        if i % 4 != 2 { v.extend([at(1.0 - 1.6 * k1, 0.42), at(1.0 - 0.8 * k1, 0.98), at(1.0 + 0.2 * k1, 1.16), at(1.0 + 1.2 * k1, 0.86), at(1.0 + 1.8 * k1, 0.20)]) } else { v.push(at(1.0, 0.08)) }
        square(k, 2, |k| grow(k, &c, &v, [0.0, 0.0, 1.0], 6, 1, Dab::Own, c.w));
    }
    // one of them is somebody's arm
    let (b, m) = (skin(1.6, -2.45, -1.6), splash(g, 3.72, 1.0));
    let t = [m[0] - 1.2, m[1] + 7.4, m[2] - 1.0];
    square(k, 1, |k| {
        grow(k, &c, &[[b[0], b[1], b[2], 1.6, 1.5], [m[0], m[1] + 0.6, m[2], 1.35, 1.25], [t[0], t[1], t[2], 0.74, 0.64]], [0.0, 3.0, 9.0], 8, 2, Dab::Own, c.w);
        let w = c.to(t).turn(-10.0, 24.0, 10.0);
        w.hull(k, [0.0, 0.0, 0.0], &[[2.4, 1.25, 0.42, 0.0, 0.0], [1.8, 1.45, 0.52, 0.0, 0.0], [0.4, 1.0, 0.56, 0.0, 0.0], [-0.4, 0.74, 0.6, 0.0, 0.0]], 0.40, Dab::Own);
        for (x, s, l) in [(-1.05f32, -0.85f32, 2.3f32), (-0.36, -0.30, 2.8), (0.36, 0.24, 2.7), (1.02, 0.80, 2.0)] {
            grow(k, &w, &[[x, 2.1, 0.0, 0.34, 0.32], [x + s * 0.5, 2.2 + l * 0.52, -0.16, 0.31, 0.29], [x + s * 0.6, 2.1 + l * 0.92, -0.90, 0.14, 0.14]], [0.0, 3.0, 9.0], 5, 1, Dab::Own, w.w);
        }
        grow(k, &w, &[[1.0, 0.6, 0.0, 0.38, 0.36], [2.1, 1.4, -0.5, 0.34, 0.32], [2.5, 2.4, -1.1, 0.15, 0.15]], [0.0, 3.0, 9.0], 5, 1, Dab::Own, w.w);
    });
    let f = c.to([m[0], m[1] + 1.0, m[2]]);
    for (x, z, l) in [(1.0f32, -1.0f32, 2.6f32), (-1.2, -0.6, 1.8), (0.1, 1.3, 2.4)] { drip(k, &f, [x, 0.8, z], 0.55, l, false) }

    // ---- and this is whose. She has been round there since, and looks at whoever has been passed
    let r = 6.6;
    let z = sec(r).hb / u + 0.5;
    let f = c.to([-1.6, y(r) + 0.6, z]).turn(8.0, 0.0, 9.0);
    let fw = f.w;
    spread(k, [5, 6], OTHER, fw, Vec3::Z, &|a, v| { let (x, y) = (a * 2.0 - 1.0, 1.0 - v * 2.0); f.p([x * 3.2, y * 4.0, 1.3 - 1.3 * x * x - 0.8 * y * y + 0.55 * hill(x, 0.14) * hill(y + 0.06, 0.22) + 0.24 * hill(x, 0.3) * hill(y + 0.52, 0.10)]) });
    square(k, 0, |k| {
        clot(k, &f, [-1.6, 3.6, 0.2], &[[1.4, 0.8, 0.0, 0.2], [0.6, 2.2, 0.0, 0.4], [-0.9, 2.5, 0.0, 0.5], [-1.9, 1.5, 0.6, 0.6]], 2.0, 0.26, 8, Dab::Own);
        clot(k, &f, [2.9, -1.8, -0.2], &[[2.6, 0.7, 0.2, 0.0], [1.4, 1.5, 0.2, 0.3], [-1.2, 1.7, 0.0, 0.3], [-2.8, 1.0, -0.6, 0.2]], 5.0, 0.26, 8, Dab::Own);
    });
    // (with the other hand she had got hold of the edge)
    square(k, 1, |k| for (x, y, s, l) in [(3.9f32, -0.2f32, -0.9f32, 2.1f32), (4.8, 0.4, -0.3, 2.7), (5.7, 0.2, 0.4, 2.6), (6.5, -0.6, 1.0, 1.9)] {
        grow(k, &f, &[[x * 0.96, y - 2.4, 0.2 - 0.10 * x, 0.50, 0.46], [x, y - 0.6, 1.0 - 0.14 * x, 0.42, 0.40], [x + s * 0.5, y + l * 0.45, 1.1 - 0.16 * x, 0.38, 0.35], [x + s * 0.7, y + l, 0.2 - 0.16 * x, 0.18, 0.16]], [x, 0.0, -4.0], 5, 1, Dab::Own, f.w);
    });
    for (x, z, l) in [(-2.6f32, 1.5f32, 4.4f32), (-1.0, 1.9, 3.0), (3.0, 1.2, 3.8)] { drip(k, &f, [x, if x > 0.0 { -3.6 } else { 2.4 }, z], 0.62, l, x > 0.0) }
}

// ================================================================ limbs

/// The one that went in first. What it had in its hand is its hand.
fn rake(k: &mut Kit) {
    let u = k.k;
    let [sh, el, _, ha] = arm_at(k);
    let fi = k.arm().upper[4];
    let fore = k.side() * k.made();
    let m = k.side();
    let part = Part::Arm(m as i8);
    let s = k.s;
    k.hub(sh.o, Vec3::X, 2.4 * u, 4.4 * u, 10, Dab::Black, Dab::Black, sh.w);
    let (sw, ew) = (sh.w, el.w);
    let fat = |q: Sec, e: f32| Sec { hw: q.hw + e * u, hf: q.hf + e * u, hb: q.hb + e * u, ..q };
    let ends = [Some(Dab::Black), Some(Dab::Black)];
    rind(k, part, &[0.4, 2.0, 4.0, 6.0, 7.8, 9.3], &|r| fat(s.arm(m, r), 0.9 * hill(r - 2.6, 2.4) - 0.3 * hill(r - 9.4, 0.9)), &|r, a| [u * 0.70 * swell(1.4, r, a), 0.0], &move |_| sw, ends);
    square(k, 0, |k| clot(k, &sh, [0.4, 1.0, 0.2], &[[2.4, 1.2, 0.0, 0.0], [1.4, 2.9, 0.2, 0.0], [-0.6, 3.8, 0.4, 0.0], [-3.0, 3.5, 0.7, 0.0]], 3.0, 0.16, 10, Dab::Own));
    for (x, z, l, hot) in [(4.0f32, -1.4f32, 3.6f32, true), (3.4, 1.8, 2.4, false), (1.8, -3.3, 3.0, false)] { drip(k, &sh, [x, -1.8, z], 0.80, l, hot) }
    // (where it bends it has never quite set)
    let from = k.b.v.len();
    k.ball(el.o, Vec3::new(2.0, 1.9, 2.1) * u, Dab::Glow, el.w);
    shade(k, from, &|p| ember(p - el.o, 2.0 * p.y / u));
    rind(k, part, &[9.7, 10.8, 12.6, 14.6, 16.8, 18.8, 19.9], &|r| fat(s.arm(m, r), 0.35 - 0.2 * hill(r - 9.4, 0.9)), &|r, a| [u * 0.80 * swell(5.0, r, a), 0.0], &move |_| ew, ends);
    for (x, y, z, l, hot) in [(1.4f32, -5.6f32, 3.2f32, 4.2f32, true), (-1.0, -7.4, 2.8, 2.8, false), (3.0, -8.4, -0.6, 3.4, false)] { drip(k, &el, [x, y, z], 0.80, l, hot) }
    // a rake for slag: an iron bar, and seven teeth that it can close
    let a = ha.to([0.2, 0.0, 0.0]).turn(0.0, 34.0, 0.0);
    a.cone(k, [0.0, 1.0, 0.0], [0.0, -2.6, 0.0], 1.4, 1.0, 8, Dab::JointDark, Dab::Black);
    square(k, 0, |k| clot(k, &a, [0.0, -0.8, 0.0], &[[1.4, 1.2, 0.0, 0.0], [0.4, 2.2, 0.0, 0.2], [-1.0, 1.9, 0.0, 0.0], [-2.0, 1.1, 0.0, 0.0]], 8.0, 0.28, 8, Dab::Own));
    a.block(k, [0.0, -2.6, 0.0], [1.7, 1.4, 12.0], 0.3, Dab::JointDark);
    let f = a.on(fi);
    for i in 0..7 {
        let z = (-5.4 + 1.8 * i as f32) * fore;
        let l = [5.8f32, 6.8, 6.4, 3.6, 7.0, 6.6, 6.0][i];
        grow(k, &f, &[[0.0, -2.6, z, 0.60, 0.60], [1.1, -2.6 - l * 0.42, z, 0.56, 0.56], [0.8, -2.6 - l * 0.78, z, 0.44, 0.44], [-1.0, -2.6 - l, z, 0.08, 0.08]], [-6.0, -4.0, z], 5, 1, if i == 3 { Dab::Rust } else { Dab::JointDark }, f.w);
        if i % 3 == 1 { square(k, 0, |k| clot(k, &f, [0.6, -2.6 - l * 0.5, z], &[[0.9, 0.5, 0.0, 0.0], [0.2, 1.0, 0.0, 0.0], [-0.8, 0.8, 0.0, 0.0], [-1.4, 0.3, 0.0, 0.0]], i as f32, 0.3, 6, Dab::Own)) }
    }
}
/// And the one it held up. It still has all the fingers but one, and does tricks with them.
fn flip(k: &mut Kit) {
    let u = k.k;
    let [sh, el, _, ha] = arm_at(k);
    let [.., fi, th] = k.arm().upper;
    let fore = k.side() * k.made();
    k.hub(sh.o, Vec3::X, 2.0 * u, 4.4 * u, 10, Dab::Rubber, Dab::Black, sh.w);
    grow(k, &sh, &[[0.0, -0.4, 0.0, 1.7, 1.7], [0.1, -5.0, 0.0, 0.95, 0.95], [0.0, -10.0, 0.0, 0.95, 0.95], [0.0, -12.8, 0.0, 1.5, 1.5]], [0.0, 0.0, -9.0], 6, 1, Dab::JointDark, sh.w);
    let pull = |k: &mut Kit, a: &At, p: &[[f32; 4]]| { let v: Vec<[f32; 5]> = p.iter().map(|q| [q[0], q[1], q[2], q[3], q[3] * 0.84]).collect(); let w = a.w; square(k, 0, |k| grow(k, a, &v, [0.0, -5.0, 0.0], 6, 2, Dab::Own, w)) };
    pull(k, &sh, &[[1.2, -1.0, -1.4, 0.6], [1.9, -5.0, -1.6, 1.30], [0.8, -9.6, -1.1, 0.75], [0.2, -12.4, -1.1, 0.35]]);
    pull(k, &sh, &[[0.8, -1.0, 1.7, 0.6], [1.5, -5.6, 1.8, 1.15], [0.6, -10.4, 1.3, 0.70], [0.0, -12.4, 1.3, 0.35]]);
    // (this much of it still has its paint, and some of the other stuff got as far as this)
    sh.hull(k, [0.4, 0.8, 0.0], &[[2.6, 1.2, 1.8, 0.0, 0.0], [1.8, 2.6, 3.2, 0.0, 0.0], [-0.6, 3.1, 3.7, 0.0, 0.0], [-2.4, 2.8, 3.4, 0.2, 0.0]], 0.44, Dab::Second);
    sh.say(k, &k.serial(2), [3.55, 0.6, 0.0], On::Out, 1.9, Dab::Black);
    clot(k, &sh, [-0.4, 2.4, -0.6], &[[1.5, 0.9, 0.0, 0.0], [0.8, 2.1, 0.0, 0.0], [-0.6, 2.7, 0.0, 0.0], [-1.4, 2.5, 0.0, 0.0]], 6.0, 0.26, 9, Dab::Black);
    for (x, z, l, hot) in [(2.0f32, -3.0f32, 4.0f32, false), (-0.6, -3.6, 3.0, true), (2.9, 1.0, 2.6, false)] { drip(k, &sh, [x, 1.4, z], 0.62, l, hot) }
    drum(k, el.o, 1.9 * u, 4.6 * u, el.w);
    for (x, z, d) in [(1.0f32, -0.8f32, Dab::JointDark), (-0.9, 0.9, Dab::Rust)] {
        grow(k, &el, &[[x, -0.8, z, 1.0, 1.0], [x * 1.1, -4.6, z * 1.1, 0.62, 0.62], [x * 0.9, -8.6, z * 0.6, 0.62, 0.62], [x * 0.5, -10.8, z * 0.3, 0.9, 0.9]], [0.0, -5.0, 0.0], 6, 1, d, el.w);
    }
    pull(k, &el, &[[1.4, -0.6, 1.0, 0.7], [1.9, -3.8, 0.9, 1.20], [1.0, -8.0, 0.6, 0.50], [0.4, -10.6, 0.3, 0.3]]);
    pull(k, &el, &[[-1.1, -0.8, -1.3, 0.6], [-1.4, -4.2, -1.2, 1.05], [-0.8, -8.4, -0.8, 0.45], [-0.3, -10.6, -0.4, 0.3]]);
    // round the wrist of it a wire with the numbers of those that are still to come
    el.hub(k, [0.0, -9.4, 0.0], [0.0, 1.0, 0.0], 1.8, 0.4, 8, Dab::Rust, Dab::Rust);
    for (i, a) in [0.3f32, 1.5, 2.6, 4.4].into_iter().enumerate() {
        if !kept(k, 30 + i as i64) { continue }
        let (wide, thick) = if i % 2 == 0 { (0.16, 1.0) } else { (1.0, 0.16) };
        el.to([a.sin() * 1.9, -9.5, -a.cos() * 1.9]).turn(0.0, 0.0, [8.0f32, -10.0, 14.0, -4.0][i]).slab(k, [0.0, -0.9, 0.0], [wide, 1.6, thick], if i == 2 { Dab::Joint } else { Dab::Trim });
    }
    // a hand like a tongs-maker's, and on the thumb of it somebody's number, ready to go up
    let h = ha.to([0.0, -0.3, 0.0]);
    h.hull(k, [0.0, 0.0, 0.0], &[[0.6, 1.0, 1.4, 0.0, 0.0], [-0.8, 1.2, 2.2, 0.0, 0.0], [-3.2, 1.1, 2.7, 0.1, 0.0], [-4.0, 0.8, 2.3, 0.1, 0.0]], 0.40, Dab::Shell);
    let f = h.on(fi);
    for (i, (z, l, r)) in [(-1.75f32, 0.96f32, 0.66f32), (-0.55, 1.0, 0.68), (0.95, 0.86, 1.0)].into_iter().enumerate() {
        let z = z * fore;
        let q = [[0.2, -3.8, z], [1.0, -6.0 * l - 0.2, z * 1.12], [0.6, -8.2 * l, z * 1.18], [-0.9, -9.8 * l, z * 1.14]];
        let v: [[f32; 5]; 4] = std::array::from_fn(|j| [q[j][0], q[j][1], q[j][2], r * [1.0, 0.90, 0.78, 0.28][j], r * [0.92, 0.84, 0.72, 0.24][j]]);
        grow(k, &f, &v, [-3.0, -6.0, z], 6, 1, if i == 2 { Dab::Black } else { Dab::JointDark }, f.w);
        if i < 2 { for (j, g) in [(1usize, 0.80f32), (2, 0.68)] { f.hub(k, q[j], [0.0, 0.0, 1.0], g, 1.1, 6, Dab::Rust, Dab::Black) } }
    }
    drip(k, &f, [0.7, -7.2, 1.2 * fore], 0.6, 2.6, true);
    let t = h.on(th);
    let z = -fore;
    grow(k, &t, &[[-0.4, -1.2, 2.0 * z, 0.80, 0.72], [-0.9, -3.4, 3.5 * z, 0.72, 0.66], [-1.5, -5.4, 3.9 * z, 0.60, 0.55], [-2.2, -6.8, 3.5 * z, 0.26, 0.22]], [3.0, -3.0, 0.0], 6, 1, Dab::JointDark, t.w);
    let g = t.to([-2.5, -6.9, 3.0 * z]).turn(20.0, 0.0, 62.0);
    g.hub(k, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.25, 0.26, 10, Dab::Trim, Dab::Trim);
    disc(k, &g, [0.0, 0.16, 0.0], [0.0, 1.0, 0.0], 0.34, 6, Dab::Black);
}
fn stump(k: &mut Kit) {
    let u = k.k;
    let [hi, kn, _, ft] = leg_at(k);
    let m = k.side();
    let part = Part::Leg(m as i8);
    let s = k.s;
    let (hw, sw) = (hi.w, kn.w);
    let sunk = k.made() > 0.0;
    k.hub(hi.o, Vec3::X, 2.5 * u, 5.4 * u, 10, Dab::Rubber, Dab::Black, hi.w);
    if sunk {
        let from = k.b.v.len();
        k.ball(kn.o, Vec3::new(2.6, 2.0, 2.7) * u, Dab::Glow, kn.w);
        shade(k, from, &|p| ember(p - kn.o, 2.0 * p.y / u));
    } else {
        drum(k, kn.o, 2.2 * u, 5.0 * u, kn.w);
    }
    let fat = |q: Sec, e: f32| Sec { hw: q.hw + e * u, hf: q.hf + e * u, hb: q.hb + e * u, ..q };
    let ends = [Some(Dab::Black), Some(Dab::Black)];
    let (e, turn) = if sunk { (0.35, 2.6) } else { (-0.7, 7.6) };
    rind(k, part, &[1.0, 3.4, 6.4, 9.4, 12.2], &|r| fat(s.leg(m, r), e), &|r, a| [u * 0.6 * swell(turn, r, a), 0.0], &move |_| hw, ends);
    if sunk {
        rind(k, part, &[12.9, 15.0, 18.2, 21.2, 23.6], &|r| fat(s.leg(m, r), 0.35 + 0.10 * (r - 13.0)), &|r, a| [u * 0.6 * swell(4.4, r, a), 0.0], &move |_| sw, ends);
        // it stood about while it was still soft, and took some of the floor with it
        square(k, 0, |k| clot(k, &ft, [0.3, 0.0, -1.0], &[[2.9, 3.4, 0.0, 0.9], [2.0, 4.6, 0.0, 0.4], [1.0, 6.0, 0.2, -0.2], [0.35, 6.9, 0.3, -0.4], [0.0, 6.7, 0.3, -0.4]], 3.4, 0.17, 14, Dab::Own));
    } else {
        // iron, and a boot that was too large even before
        grow(k, &kn, &[[0.0, -0.6, 0.0, 1.8, 1.8], [0.2, -3.0, 0.4, 1.1, 1.1], [0.0, -6.0, 0.2, 1.3, 1.3]], [0.0, 0.0, -9.0], 6, 1, Dab::JointDark, kn.w);
        for (x, z) in [(1.4f32, 1.6f32), (-1.3, 1.7), (0.6, -1.7)] { let w = kn.w; square(k, 1, |k| grow(k, &kn, &[[x, -0.4, z, 0.5, 0.45], [x * 1.4, -2.8, z * 1.2, 1.05, 0.9], [x * 0.6, -6.0, z * 0.6, 0.4, 0.4]], [0.0, -3.0, 0.0], 6, 2, Dab::Own, w)) }
        let from = k.b.v.len();
        let v = kn.to([0.1, -3.0, -2.1]).turn(5.0, 6.0, 0.0);
        v.sheet(k, [0.0, 0.0, 0.0], &[[-2.0, 2.9], [0.4, 3.2], [1.3, 2.3], [2.3, 2.7], [2.5, -0.6], [1.7, -1.4], [2.0, -2.9], [-1.5, -3.1], [-2.3, -0.4]], 1.3, 0.34, Dab::Second);
        for (x, y) in [(-1.3f32, 2.2f32), (-1.1, -2.4), (1.6, -0.6)] { v.bolt(k, [x, y, -0.64], [0.0, 0.0, -1.0], 0.34, Dab::Rust) }
        let (y0, x0) = (v.p([0.0, -3.0, 0.0]).y, v.o.x);
        shade(k, from, &|p| { let t = (0.62 + 0.10 * (p.y - y0) / u - 0.12 * (p.x - x0) * m / u).clamp(0.30, 1.0); [t, t * 0.94, t * 0.86] });
        let from = k.b.v.len();
        foot(k, 8.4, 6.0, 2.0, [4.4, 1.3, 4.2], Dab::Second);
        let toe = ft.on(k.leg().bones[3]);
        for (x, l) in [(-1.9f32, 0.8f32), (-0.6, 1.0), (0.7, 0.94), (1.9, 0.74)] { grow(k, &toe, &[[x * 0.9, 1.2, -3.8, 0.62, 0.60], [x * 1.06, 1.3, -5.2 * l, 0.56, 0.54], [x * 1.1, 0.4, -6.6 * l, 0.30, 0.26]], [x, -2.0, -5.0], 5, 1, Dab::JointDark, toe.w) }
        let (y0, z0) = (ft.p([0.0, 0.0, 0.0]).y, ft.p([0.0, 0.0, -4.0]).z);
        shade(k, from, &|p| { let t = (0.45 + 0.30 * (p.y - y0) / (2.0 * u) + 0.10 * (p.z - z0) / u).clamp(0.40, 1.0); [t, t * 0.94, t * 0.88] });
        square(k, 0, |k| clot(k, &ft, [1.4, 1.6, 1.4], &[[1.6, 1.0, 0.0, 0.0], [0.8, 2.0, 0.2, 0.0], [-0.6, 2.5, 0.4, 0.0], [-1.6, 2.7, 0.6, 0.0]], 5.4, 0.20, 8, Dab::Own));
    }
    for (x, y, z, l, hot) in [(2.4f32, -4.4f32, -2.8f32, 2.6f32, sunk), (-1.8, -5.2, -3.0, 1.8, false), (3.4, -3.8, 1.0, 2.2, false)] { drip(k, &hi, [x, y, z], 0.7, l, hot) }
}

// ================================================================ paint

/// Crust: black glass in lumps, green and violet where the light catches it, grey where the ash lay; and between the lumps, here and there, one sees that it is not cold.
fn crust(seed: u64, x: i32, y: i32, size: f32, hot: f32, shell: Rgb) -> Ink {
    // (no two rows of it level)
    let at = |x: f32, y: f32| worley2(seed as u32 ^ 0x51A6, (x + 2.2 * (y * 0.42).sin()) / size, (y + 2.4 * (x * 0.29 + 1.0).sin() + 1.1 * (x * 0.77).sin()) / size);
    let (f1, f2, id) = at(x as f32, y as f32);
    let sort = (id >> 5) % 100;
    // (a line one point wide wherever two of them meet)
    let seam = at(x as f32 + 1.0, y as f32).2 != id || at(x as f32, y as f32 + 1.0).2 != id;
    let warm = tile_value(seed ^ 0x77, x as f32 / 13.0, y as f32 / 11.0, 64) * 0.85 + hot;
    if seam || warm > 0.80 && f2 - f1 < 0.10 {
        return if warm > 0.60 { Ink::new(heat(0.03 + 1.20 * (warm - 0.60)), Stuff::Lamp) } else { Ink::new(Rgb::hex(0x0C0A0A).mix(heat(0.16), (1.6 * (warm - 0.36)).clamp(0.0, 0.7)), Stuff::Enamel) };
    }
    let c = match sort { 0..=63 => shell, 64..=75 => Rgb::hex(0x273A38), 76..=84 => Rgb::hex(0x35303C), 85..=91 => Rgb::hex(0x3A2A22), _ => Rgb::hex(0x565049) };
    // (each lump is round, and has a side to the light)
    let up = ((at(x as f32 - 1.2, y as f32 - 1.6).0 - f1) * 6.5).clamp(-2.4, 2.6);
    if (64..=84).contains(&sort) && up > 1.7 { return Ink::new(c.mix(Rgb::hex(0xB8D4D0), 0.42), Stuff::Glass) }
    Ink::new(c, Stuff::Enamel).lit(up)
}
pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let t = q.t;
    let seed = q.seed;
    let made = if q.l.seat.arm() == seat.arm() && q.l.seat.leg() == seat.leg() { q.l.seat } else { seat };
    let sunk = !matches!(made, Seat::ArmL | Seat::LegL);
    let body = |part: Part, p: Pt| -> Ink {
        match part {
            Part::Torso => {
                // (so far round from the middle of its front to its left, as `rind` lays it on)
                let a = (p.g as f32 / 88.0 - 1.0 / 12.0) * TAU;
                let a = if a > PI { a - TAU } else { a };
                let y = p.y as f32;
                // one long tear across the belly of it
                if a.abs() < 1.25 {
                    let d = (y - 2.0 * tear(a)).abs() - 1.5 * hill(a, 0.80) * (0.35 + 1.0 * hash01(seed, &[p.g as i64 / 2, 5]));
                    if d < 0.0 { return Ink::new(heat(0.52 + 0.40 * hill(a + 0.1, 0.45) + 0.12 * d), Stuff::Lamp) }
                    if d < 0.8 { return Ink::new(heat(0.32), Stuff::Lamp) }
                    if d < 2.2 { return Ink::new(t.shell.mix(heat(0.24), 0.55 - 0.2 * d), Stuff::Enamel) }
                }
                // and on the left of it, between the ribs, the dark, and what is left of a lamp
                let hole = visage::oval(a - 1.52, (y - 16.0) / 13.0, 0.62, 0.62, 3.0);
                if hole < 1.0 {
                    let lamp = ((a - 1.45) * 9.0).hypot(y - 14.5);
                    return if hole > 0.90 { ink(0x4A3A2E, Stuff::Metal) } else if lamp < 2.8 { Ink::new(heat(0.92 - 0.24 * lamp), Stuff::Lamp) } else { ink(if p.y % 4 == 0 { 0x3A3430 } else { 0x0E0C0C }, Stuff::Metal) };
                }
                // (it is warm for a little way on either side of that, and nowhere else)
                let near = hill(y - 24.0 - 5.0 * (a * 2.3 + 0.5).sin(), 5.5) * hill(a, 1.5);
                crust(seed, p.g, p.y, 7.2, -0.12 + 0.34 * near + 0.10 * hill(y - 37.0, 5.0), t.shell)
            }
            Part::Arm(_) => crust(seed, p.g, p.y, 6.0, if sunk { -0.02 } else { -0.2 }, t.shell),
            Part::Leg(_) => crust(seed, p.g, p.y, 6.0, if sunk { -0.10 + 0.005 * p.y as f32 } else { -0.10 }, t.shell),
            _ => crust(seed, p.x + 20, p.y, 4.6, 0.0, t.shell),
        }
    };
    let pics = |x: i32, y: i32| -> Option<Ink> { if seat == Seat::Torso && x < OTHER[2] && y < OTHER[3] { other(seed, x, y) } else { None } };
    let cloth = |i: usize, x: i32, y: i32| -> Option<Ink> {
        Some(match (made, i) {
            // an arm of china that has been in there: white at the fingers, and nothing to speak of at the other end
            (Seat::Torso, 1) => { let n = tile_value(seed ^ 9, x as f32 / 2.2, y as f32 / 2.8, 64); ink(if n > 0.62 { 0x6A5248 } else { 0xC4B4A4 }, Stuff::Porcelain).lit((n - 0.5) * 2.0 - x as f32 * 0.05) }
            (Seat::ArmL, 0) | (Seat::LegL, 1) | (Seat::LegR, 1) => ink(0x4A3430, Stuff::Rubber).lit(if x % 3 == 0 { -1.7 } else if x % 3 == 1 { 0.9 } else { 0.0 } - x as f32 * 0.08 + if y % 7 == 0 { -1.2 } else { 0.0 }),
            // glass, that was as thin as a leaf when it stopped, and one sees a little light through it at the foot
            (Seat::Torso, 2) => { let n = tile_value(seed ^ 0x2B, x as f32 / 3.0, y as f32 / 5.0, 64); if y > 13 { ink(0x2E1A16, Stuff::Glass) } else { Ink::new(Rgb::hex(0x1E2424).mix(Rgb::hex(0x3E5450), (n - 0.35).max(0.0)), Stuff::Glass).lit((n - 0.5) * 2.2) } }
            _ => crust(seed ^ 0x40 ^ i as u64, x + 71, y + 40, 6.2, if made == Seat::Head { -0.04 } else { -0.02 }, t.shell),
        })
    };
    coat(c, q, seat, Stuff::Enamel, (0x1E1A18, Stuff::Enamel), &body, &pics, &cloth);
}
/// The other one. One eye is under it. In the other there is a light, about as large as the head of a pin.
fn other(seed: u64, x: i32, y: i32) -> Option<Ink> {
    let (fx, fy) = ((x as f32 - 14.5) / 15.0, (y as f32 - 18.5) / 19.0);
    if visage::oval(fx, fy, 1.0 - 0.14 * fy.max(0.0), 1.0, 2.4) > 1.0 { return None }
    let h = |i: i64, j: i64| hash01(seed ^ 0x07E8, &[i, j]);
    let burnt = (0.95 * tile_value(seed ^ 0x81, x as f32 / 6.0, y as f32 / 7.0, 64) - 0.36 + 0.5 * (fx.hypot(fy) - 0.66).max(0.0)).clamp(0.0, 0.85);
    let base = Rgb::hex(0xCFC2B4).mix(Rgb::hex(0x3E2A22), burnt);
    // (as one reads her: her left eye is on the right, and is the one that is left)
    let (ex, ey) = (x as f32 - 20.5, y as f32 - 15.5);
    let d = visage::oval(ex, ey, 4.6, 3.4, 2.2);
    if d < 1.0 {
        if ex.hypot(ey - 0.4) < 0.9 { return Some(ink(0xD8F4FF, Stuff::Lamp)) }
        return Some(if ex.hypot(ey - 0.3) < 2.3 { ink(0x2A4A60, Stuff::Glass) } else if ey < -1.6 { ink(0x2A1E1A, Stuff::Porcelain) } else { ink(0xB8AEA4, Stuff::Porcelain) });
    }
    if d < 1.34 && ey < 0.0 { return Some(ink(0x2A1E1A, Stuff::Porcelain)) }
    let mouth = visage::oval(x as f32 - 15.0, y as f32 - 30.0, 3.4, 1.8, 2.0);
    if mouth < 1.0 { return Some(if y == 29 && x % 2 == 0 { ink(0xC8C0B4, Stuff::Porcelain) } else { ink(0x140C0C, Stuff::Metal) }) }
    if mouth < 1.6 { return Some(ink(0x8A4A44, Stuff::Porcelain)) }
    if y == 24 && (13..=17).contains(&x) { return Some(Ink::new(base, Stuff::Porcelain).lit(-1.8)) }
    // what it did to the glaze
    let crack = (tile_value(seed ^ 0x5C, x as f32 / 5.0, y as f32 / 5.5, 64) - 0.5).abs() < 0.022;
    Some(if crack { ink(0x3A2A24, Stuff::Porcelain) } else { Ink::new(base, Stuff::Porcelain).lit((h(x as i64 / 2, y as i64 / 2) - 0.5) * 0.8) })
}

/// It was laughing when it went in, or has been since. On its right there is a plain face of the works, in cream enamel, and there is nothing wrong with that. Then it runs.
pub fn face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    // (it is never quite straight-faced, but for when nothing falls. Then the lids of it come down, and so does that)
    let awake = (l.lid[0] + l.lid[1]) * 0.5;
    let dull = ((0.97 - awake) * 6.0).clamp(0.0, 1.0) * (1.0 - (l.slant[0].abs() + l.slant[1].abs()) * 1.5).clamp(0.0, 1.0) * (1.0 - 4.0 * l.smile.abs()).clamp(0.0, 1.0);
    let rest = 0.38 - 0.34 * dull;
    let l = Look { smile: (rest + l.smile * if l.smile > 0.0 { 1.0 - rest } else { 0.97 + rest }).clamp(-1.0, 1.0), lid: l.lid.map(|q| if q < 1.0 { q - 1.15 * q * q * (1.0 - q) * (1.0 - l.smile.clamp(0.0, 1.0)) } else { q }), ..l };
    let t = m.tints();
    let (dead, glad) = (Rgb::hex(0x120D0C), l.smile.max(0.0));
    let sel = m.seed & 0xFFFF;
    let mut c = Canvas::filled(FACE, FACE, t.shell);
    let half = 12.4 + 2.2 * l.wide + 3.4 * glad;
    for y in 0..FACE {
        for x in 0..FACE {
            let (fx, py) = (x as f32 + 0.5, y as f32 + 0.5);
            // (what is said here is said of the face it had, and what is seen is where that has got to)
            let fy = py - ran(fx, py);
            let (q, a) = (fx - 26.0, (fx - 26.0).abs());
            let far = ((fx - 23.0) / 21.0).clamp(0.0, 1.0);
            let rim = visage::oval(q, fy - 25.0, 20.8, 24.6, 2.6) + 0.10 * (tile_value(sel ^ 0x12, fx / 3.0, py / 6.0, 64) - 0.5);
            if rim > 1.0 {
                let (f1, f2, id) = worley2(sel as u32 ^ 0xC2, fx / 7.0, py / 6.0);
                let warm = tile_value(sel ^ 0x77, fx / 11.0, py / 9.0, 64) + 0.22 * glad - 0.2 * l.fear;
                if f2 - f1 < 0.12 * (warm - 0.55).max(0.0) + 0.02 && warm > 0.55 { light(&mut c, x, y, heat(0.18 + 0.8 * (warm - 0.55)), dead, l.power) }
                else { c.set(x, y, t.shell.scale(if rim < 1.06 { 0.45 } else { 0.8 + 0.9 * (0.5 - f1).max(0.0) + ((id >> 5) % 4) as f32 * 0.08 })) }
                continue;
            }
            // enamel: chipped, and brown wherever it was hot, which is the further to its left the more
            let burnt = (0.92 * far + 0.55 * (rim - 0.72).max(0.0) * 3.0 + 0.7 * (tile_value(sel ^ 0x33, fx / 8.0, py / 7.0, 64) - 0.55)).clamp(0.0, 0.92);
            let high = 0.20 * hill(a - 10.0, 7.0) * hill(fy - 12.0, 2.0) + 0.24 * hill(q + 1.0, 2.0) * hill(fy - 25.0, 5.0) + 0.16 * hill(a - 14.0, 4.0) * hill(fy - 28.0, 3.0);
            let deep = 0.34 * hill(a - 10.0, 7.0) * hill(fy - 17.0, 2.4) + 0.40 * hill(q, 3.6) * hill(fy - 31.8, 1.4) + 0.30 * hill(a - 19.0, 3.0);
            let base = t.second.mix(Rgb::hex(0x4A2E20), burnt);
            let craze = (tile_value(sel ^ 0x5C, fx / 6.0, py / 6.5, 64) - 0.5).abs() < 0.014 + 0.012 * far;
            let chip = tile_value(sel ^ 0x5D, fx / 5.5, py / 4.6, 64) * 0.86 + 0.14 * hash01(sel, &[x as i64 / 2, y as i64 / 2]) > 0.83 - 0.12 * far;
            let mut col = base.scale((1.0 + high - deep).max(0.2));
            if chip { col = Rgb::hex(0x3A302A) } else if craze { col = col.scale(0.55) }
            // (the plate of its jaw, that goes down when it talks)
            let jaw = (a - 9.6 - 0.10 * (fy - 40.0)).abs() < 0.55 && fy > 41.0 || (a - 21.0).abs() < 0.6 && (16.0..24.0).contains(&fy);
            if jaw { col = col.scale(0.42) }
            c.set(x, y, col);

            // ---- the eyes: a hole each, with a lamp a good way in
            let i = (fx > 26.0) as usize;
            let cx = if i == 0 { 15.8f32 } else { 36.2 };
            let out = if i == 0 { -1.0f32 } else { 1.0 };
            let (dx, dy) = (fx - cx, fy - 20.0 + 0.10 * (fx - cx) * out);
            let (wrath, woe) = (l.slant[i].max(0.0), (-l.slant[i]).max(0.0));
            let (rx, ry) = (6.6 + 0.6 * l.fear, 4.5 + 1.5 * l.fear + 0.8 * (l.lid[i] - 1.0).max(0.0) * 4.0);
            let u = dx / rx;
            if u.abs() < 1.18 && dy.abs() < ry + 2.6 {
                let arch = (1.0 - u * u).max(0.0).powf(0.62);
                let lid = ((l.lid[i] + 0.55 * ((l.smile - 0.75) * 4.0).clamp(0.0, 1.0)).min(1.0) * if i == 1 { 0.92 } else { 1.0 }).max(0.0);
                let up = -ry * arch * (2.0 * lid - 1.0) + 3.0 * wrath * (0.35 - u * out).max(0.0) + 2.6 * woe * (0.30 + u * out).max(0.0);
                let low = ry * arch * 0.86 - 1.10 * ry * ((l.smile - 0.55) * 2.2).clamp(0.0, 1.0) * arch;
                let burn = if l.gone(m) == i as i32 { 0.0 } else { l.power };
                if u.abs() < 1.0 && dy > up && dy < low {
                    let (ex, ey) = (dx - l.gaze[0] * 2.8, dy + l.gaze[1] * 1.6);
                    let (d, r) = (ex.hypot(ey), 2.9 - 0.7 * l.fear + 0.3 * glad);
                    let pool = if i == 1 { ((dy + 0.4) / 3.0).clamp(0.0, 1.0) } else { 0.0 };
                    if d < 0.95 { light(&mut c, x, y, dead, dead, 0.1) }
                    else if d < r + 1.0 { light(&mut c, x, y, heat(if d < r { 0.98 - 0.16 * (d - 0.9) } else { 0.40 }), dead, burn) }
                    else if pool > 0.25 { light(&mut c, x, y, heat(0.26 + 0.40 * pool), dead, burn) }
                    else { c.set(x, y, dead) }
                } else if u.abs() < 1.12 && (dy - up).abs() < 1.3 && dy <= up { c.set(x, y, dead) }
                else if u.abs() < 1.12 && dy >= low && dy < low + 1.0 { c.set(x, y, base.scale(0.42)) }
                else if u.abs() < 1.0 && dy > -ry * arch - 0.6 && dy < up { c.set(x, y, base.scale(0.80)) }
            }
            // a brow to each, let in with a brush
            let by = 11.6 - 2.0 * st.brow[i] - 1.0 * glad + 0.030 * dx * dx + 2.0 * l.slant[i] * -(dx * out) / 6.6 * 1.0;
            if dx.abs() < 6.4 && (fy - by).abs() < 1.05 { c.set(x, y, Rgb::hex(0x2A1C16).mix(base, 0.10)) }

            // ---- the mouth
            let u = (fx - 25.6) / half;
            if u.abs() < 1.0 {
                let round = (1.0 - u.abs().powf(3.0)).max(0.0).sqrt();
                let mid = 38.4 - (0.6 + 5.4 * l.smile) * u.abs().powf(2.0) + 2.0 * glad;
                let row = (1.9 + 1.0 * glad + 1.0 * l.teeth) * round;
                let gape = (0.2 + 7.4 * l.open + 1.6 * glad + 0.8 * l.fear) * round * 0.5;
                let v = fy - mid;
                let e = v.abs();
                if e < gape + row {
                    // teeth, as they are given out by the works; on the left of it they have come down with the rest
                    let tooth = (fx * (1.0 - 0.16 * far) + 40.0).rem_euclid(4.0);
                    let long = row * if v < 0.0 { 1.0 + 1.3 * far * (0.4 + 0.6 * m.h((fx / 4.2) as i64, 7)) } else { 1.0 };
                    let in_row = if v < 0.0 { v + gape + row < long } else { e > gape };
                    let string = far > 0.16 && (0..4i64).any(|n| { let at = 0.10 + 0.23 * n as f32 + 0.05 * m.h(n, 3); let k = e / (gape + row); (u - at).abs() < (0.030 + 0.03 * m.h(n, 4)) * (0.35 + 0.9 * k * k) * (1.3 - l.open) });
                    if string { c.set(x, y, Rgb::hex(0x3A2820)) }
                    else if in_row && tooth > 0.95 { c.set(x, y, Rgb::hex(0xD8CCB0).mix(Rgb::hex(0x6A4A30), 0.72 * far).scale(if v < 0.0 { 0.98 - 0.10 * (gape + row - e) } else { 0.70 })) }
                    else { light(&mut c, x, y, heat((0.46 + 0.34 * l.open + 0.16 * (1.0 - e / (gape + row)) + 0.16 * (tile_value(sel ^ 0x71F, fx / 3.0, py / 3.0 - l.clock * 1.8, 64) - 0.5)) * if gape < 0.6 { 0.8 } else { 1.0 }), dead, l.power) }
                } else if e < gape + row + 1.0 { c.set(x, y, base.scale(0.34)) }
            }
        }
    }
    visage::wear(&mut c, m, st, false);
    // when it has laughed too much, or is not laughing at all, it runs
    let wet = l.tears.max(if glad > 0.7 { 0.45 } else { 0.0 });
    if wet > 0.05 && l.on {
        for (i, (x, y)) in [(14i32, 25i32), (38, 33)].into_iter().enumerate() {
            let q = (l.clock * 0.30 + i as f32 * 0.5).fract();
            for j in 0..(3.0 + 9.0 * q * wet) as i32 { for d in 0..2 { light(&mut c, x + d, y + j, heat(0.78 - 0.05 * j as f32), dead, 1.0) } }
        }
    }
    c
}
