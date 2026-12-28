//! NOT YET: being built.

use super::shapes::{turn_to, Skin, IVORY, OILED, RUB};
use crate::color::Rgb;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

// ---- the joints. Its two great arms, and what is on the end of each
const GREAT: [[u8; 3]; 2] = [[1, 2, 3], [4, 5, 6]];
const PAD: [u8; 2] = [7, 8];
const RIB: u8 = 9;
/// the two small ones, that do the work: shoulder, elbow, wrist, fingers and thumb
const SMALL: [[u8; 5]; 2] = [[15, 16, 17, 18, 19], [20, 21, 22, 23, 24]];
const CAR: u8 = 25;
const STEM: u8 = 26;
const POINT: [u8; 2] = [27, 28];
const FACE: u8 = 29;
const WING: [u8; 2] = [30, 31];
const DRUM: u8 = 32;
/// what the second is made of, piece by piece
const CAGE: u8 = 33;
const COIL: u8 = 34;
const BALL: [u8; 2] = [35, 36];
const JAW: u8 = 37;
const VISAGE: u8 = 38;
const HAIR: u8 = 39;
/// two pictures in brass, a cloth, and a needle for each of the two
const SLIDE: [u8; 2] = [40, 41];
const CLOTH: u8 = 42;
const PROBE: [u8; 2] = [43, 44];

/// Where the ends of their necks are. The first is whoever was there before.
const SEAT: [Vec3; 2] = [Vec3::new(-42.0, 48.0, 0.0), Vec3::new(42.0, 48.0, 0.0)];
/// The great arms, on the side of the second; the other is the same the other way round.
const SHOULDER: Vec3 = Vec3::new(27.0, 80.0, 20.0);
const ELBOW: Vec3 = Vec3::new(69.0, 61.0, 27.0);
const WRIST: Vec3 = Vec3::new(43.0, 53.0, 14.5);
/// And the small ones.
const COLLAR: Vec3 = Vec3::new(12.0, 63.0, 2.0);
const CROOK: Vec3 = Vec3::new(35.0, 50.0, -4.0);
const HAND: Vec3 = Vec3::new(8.5, 43.0, -20.0);
/// The lamp, and the bar that the callipers go to and fro on.
const LAMP: Vec3 = Vec3::new(0.0, 95.0, 4.0);
const BAR: Vec3 = Vec3::new(0.0, 72.0, -5.0);

fn side(v: Vec3, q: f32) -> Vec3 {
    Vec3::new(v.x * q, v.y, v.z)
}

// ---------------------------------------------------------------------------------------- shapes

/// So many squares each way through wherever `f` says, both of them 0..1: from the left to the right of whoever looks at the outside of it, and from below upwards. Its picture goes
/// on from one to the next. `both`: it is as thin as cloth, and has an inside; and some of the squares may be left out.
fn sheet(m: &mut M, [nu, nv]: [usize; 2], both: bool, gone: &[[usize; 2]], t: &str, c: Rgb, f: impl Fn(f32, f32) -> Vec3) {
    let at = |i: usize, j: usize| f(i as f32 / nu as f32, j as f32 / nv as f32);
    let wide: f32 = (0..nu).map(|i| at(i + 1, nv / 2).distance(at(i, nv / 2))).sum();
    let high: f32 = (0..nv).map(|j| at(nu / 2, j + 1).distance(at(nu / 2, j))).sum();
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    let (mut v, mut uv) = (vec![], vec![]);
    for j in 0..nv {
        for i in (0..nu).filter(|i| !gone.contains(&[*i, j])) {
            let p = [at(i, j + 1), at(i, j), at(i + 1, j), at(i + 1, j + 1)];
            let n = (p[1] - p[0]).cross(p[2] - p[1]) + (p[2] - p[1]).cross(p[3] - p[2]);
            if n.length_squared() < 1e-6 {
                continue;
            }
            for q in p {
                (lo, hi) = (lo.min(q), hi.max(q));
            }
            let (a, b) = ([i as f32, i as f32 + 1.0].map(|k| k / nu as f32 * wide / 32.0), [(nv - j - 1) as f32, (nv - j) as f32].map(|k| k / nv as f32 * high / 32.0));
            let u = [[a[0], b[0]], [a[0], b[1]], [a[1], b[1]], [a[1], b[0]]].map(Vec2::from);
            let thin = n.normalize() * if both { 0.05 } else { 0.0 };
            v.push((p.map(|q| q + thin), 0.0));
            uv.push(u);
            if both {
                v.push(([p[3], p[2], p[1], p[0]].map(|q| q - thin), 0.0));
                uv.push([u[3], u[2], u[1], u[0]]);
            }
        }
    }
    let from = m.q.len();
    m.faces((lo + hi) * 0.5, ((hi - lo) * 0.5).max(Vec3::splat(0.2)), Quat::IDENTITY, t, c, v);
    for (q, uv) in m.q[from..].iter_mut().zip(uv) {
        q.uv = uv;
    }
}
/// A pipe through so many points, open at both ends: for whatever begins in one thing and ends in another.
fn cord(m: &mut M, pts: &[Vec3], r: &[f32], n: usize, t: &str, c: Rgb) {
    let way = |i: usize| (pts[(i + 1).min(pts.len() - 1)] - pts[i.saturating_sub(1)]).normalize_or(Vec3::Y);
    let mut x = way(0).any_orthonormal_vector();
    let mut rings: Vec<Vec<Vec3>> = vec![];
    for (i, at) in pts.iter().enumerate() {
        let w = way(i);
        x = (x - w * x.dot(w)).normalize_or(w.any_orthonormal_vector());
        let z = x.cross(w);
        let r = r[i.min(r.len() - 1)];
        rings.push((0..n).map(|k| { let (s, c) = ((k as f32 + 0.5) / n as f32 * TAU).sin_cos(); *at + (x * c + z * s) * r }).collect());
    }
    let (mut from, mut v) = (0.0, vec![]);
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for i in 0..pts.len() - 1 {
        let (a, b) = (&rings[i], &rings[i + 1]);
        for k in 0..n {
            let j = (k + 1) % n;
            v.push(([b[k], a[k], a[j], b[j]], from));
            (lo, hi) = (lo.min(a[k]).min(b[k]), hi.max(a[k]).max(b[k]));
        }
        from += pts[i].distance(pts[i + 1]);
    }
    m.faces((lo + hi) * 0.5, (hi - lo) * 0.5, Quat::IDENTITY, t, c, v);
}
/// A length of an arm: a knob at each end of it, and thin between.
fn bone(m: &mut M, a: Vec3, b: Vec3, r: f32, n: usize, t: &str, c: Rgb) {
    cord(m, &[a, a.lerp(b, 0.13), a.lerp(b, 0.36), a.lerp(b, 0.72), a.lerp(b, 0.90), b], &[r * 0.8, r * 1.15, r * 0.68, r * 0.62, r * 1.0, r * 0.7], n, t, c);
}
/// Something flat and round that looks `out`.
fn hub(m: &mut M, at: Vec3, axis: Vec3, half: f32, r: f32, n: usize, t: &str, c: Rgb) {
    m.horn(&[(at - axis * half).into(), (at + axis * half).into()], &[r, r * 0.94], n, t, c);
}

/// What it wears, for whoever has bought it.
struct Dress {
    gown: (&'static str, Rgb),
    cap: (&'static str, Rgb),
    trim: (&'static str, Rgb),
    pad: Rgb,
    light: Rgb,
}
fn dress(k: &Skin) -> Dress {
    let (gown, cap, trim) = match (k.tier, k.kuro) {
        (0, _) => (("rust_plate", hx(0xB8A8A0)), ("siding_peeling", W), ("rust_plate", W)),
        (1, false) => (("plastic", hx(0x566A62)), ("crackle", hx(0xD4CCB8)), ("brass", hx(0xB0A080))),
        (1, true) => (("steel_dark", hx(0xC8C8D8)), ("cladding_red", hx(0xC0B0B0)), ("steel", W)),
        (2, false) => (("plastic", hx(0x4A5E62)), ("ceramic", hx(0xF0E8DC)), ("brass", W)),
        (_, false) => (("plastic", hx(0x3E4450)), ("ceramic", W), ("brass", W)),
        (_, true) => (("cladding_black", W), ("red_lacquer", W), ("brushed", W)),
    };
    Dress { gown, cap, trim, pad: hx(0xC89878), light: if k.kuro { hx(0xD0F0FF) } else { hx(0xFFE2B0) } }
}

// ---------------------------------------------------------------------------------------- how it is made

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let d = dress(&k);
    let on = f > 0.5;
    gown(m, &k, &d);
    back(m, &k, &d);
    breast(m, &k, &d, on);
    lap(m, s, &k, &d);
    for (i, q) in LR.into_iter().enumerate() {
        great(m, i, q, &k, &d, on);
        small(m, i, q, &k, &d);
    }
    callipers(m, &k, &d, on);
    lamp(m, &k, &d, on);
    second(m, &k);
    let _ = (IVORY, OILED, turn_to);
}

/// How far out the gown is: so many degrees round from the front, and from the hem of it up to the waist, 0..1. It goes over a pair of knees.
fn bell(a: f32, v: f32) -> Vec3 {
    // (how high, how wide, how far to the front, and to the back)
    const LINE: [[f32; 4]; 6] = [[1.0, 60.0, 45.0, 33.0], [8.0, 53.0, 38.5, 31.0], [22.0, 50.0, 36.0, 30.0], [30.0, 45.0, 32.0, 27.0], [33.6, 34.0, 22.0, 24.0], [37.0, 20.0, 5.0, 18.0]];
    let x = (v * 5.0).clamp(0.0, 4.999);
    let (i, k) = (x as usize, x.fract());
    let l = |n: usize| LINE[i][n] + (LINE[i + 1][n] - LINE[i][n]) * k;
    let (s, c) = a.to_radians().sin_cos();
    let q = |v: f32| v.signum() * v.abs().powf(0.80);
    Vec3::new(q(s) * l(1), l(0), 2.0 - q(c) * if c > 0.0 { l(2) } else { l(3) })
}
/// Six folds to each side, out of sheet iron, from the waist over the knees to the floor. In front it is parted.
fn gown(m: &mut M, k: &Skin, d: &Dress) {
    const N: usize = 6;
    for q in LR {
        for i in 0..N {
            let j = |n: i64| m.s.h(300 + i as i64 * 4 + n + 60 * (q > 0.0) as i64);
            let (deep, tint) = (3.4 + 2.4 * j(0), d.gown.1.scale(0.86 + 0.2 * j(1)));
            let edge = |n: usize| 17.0 + 100.0 * n as f32 / N as f32 + if n > 0 && n < N { 5.0 * (m.s.h(380 + n as i64 + 9 * (q > 0.0) as i64) - 0.5) } else { 0.0 };
            let (a, b) = (edge(i), edge(i + 1));
            // (what is over the knee hardly folds, and what hangs from it does)
            let p = |u: f32, v: f32| {
                let o = bell(q * (a + (b - a) * u), v);
                let out = Vec3::new(o.x, 0.0, o.z - 2.0).normalize_or(Vec3::NEG_Z);
                let fold = if u > 0.2 && u < 0.8 { deep } else { -1.0 };
                o + out * fold * [1.0, 0.86, 0.62, 0.40, 0.16, 0.0][(v * 5.0).round() as usize] + Vec3::Y * if v < 0.1 { -0.6 * fold.signum() } else { 0.0 }
            };
            sheet(m, [3, 5], false, &[], d.gown.0, tint, |u, v| if q > 0.0 { p(1.0 - (u * 3.0).round() / 3.0, v) } else { p((u * 3.0).round() / 3.0, v) });
        }
        // the edge of it, turned back
        let hem: Vec<Vec3> = [0.0f32, 0.2, 0.4, 0.6, 0.8, 1.0].map(|v| bell(q * 17.0, v) + Vec3::new(-q * 0.6, 0.0, 0.4)).to_vec();
        cord(m, &hem, &[1.5, 1.3, 1.2, 1.1, 1.0, 1.0], 4, d.trim.0, d.trim.1);
        m.taper([q * 40.0, 0.0, 26.0], [q * 30.0, 40.0, 34.0], [12.0, 12.0], [7.0, 6.0], 0.0, k.plate, k.coat);
    }
    m.taper([0.0, 0.0, 33.0], [0.0, 44.0, 38.0], [34.0, 12.0], [16.0, 9.0], 0.0, k.plate, k.coat);
    // ---- and behind that a chest of drawers, where one would think there was a body
    m.b(0.0, 0.0, -12.0, 30.0, 31.0, 34.0, k.joint);
    m.b(0.0, 31.0, -13.0, 33.0, 1.6, 37.0, d.trim.0);
    for i in 0..4 {
        let (y, out) = (2.0 + 7.2 * i as f32, [0.0, 8.0, 0.0, 3.4][i]);
        m.b(0.0, y, -29.6 - out, 26.0, 6.4, 1.6, "dark_planks");
        for q in LR {
            m.round([q * 6.0, y + 3.2, -30.2 - out], [q * 6.0, y + 3.2, -31.8 - out], 0.9, 1.2, 6, d.trim.0, d.trim.1);
        }
        if out > 0.0 {
            for q in LR {
                m.b(q * 12.0, y + 0.4, -29.0 - out * 0.5, 0.9, 5.0, out, "dark_planks");
            }
            m.b(0.0, y + 0.3, -29.0 - out * 0.5, 23.2, 0.8, out, "dark_planks");
        }
    }
}

fn back(m: &mut M, k: &Skin, d: &Dress) {
    // ---- a row of vertebrae, that goes on up into a neck and bends over
    let line = [[34.0, 37.0], [48.0, 40.0], [63.0, 40.0], [77.0, 37.0], [86.0, 31.0], [93.0, 22.0], [95.6, 9.0]].map(|[y, z]| Vec3::new(0.0, y, z));
    cord(m, &line, &[5.4, 5.2, 5.0, 4.8, 4.0, 3.6, 3.4], 6, "vertebrae", k.tint);
    for i in 0..9 {
        let x = i as f32 * 0.62 + 0.3;
        let (a, b) = (line[x as usize], line[(x as usize + 1).min(6)]);
        let (at, w) = (a.lerp(b, x.fract()), (b - a).normalize());
        let out = w.cross(Vec3::X).normalize() * -1.0;
        let out = if out.z < 0.0 { -out } else { out };
        let big = 1.0 - 0.055 * i as f32;
        m.taper((at + out * 3.0 * big).into(), (at + out * 8.6 * big - w * 4.0 * big).into(), [3.0 * big, 3.4 * big], [1.2 * big, 1.6 * big], 0.0, k.bone, k.tint.scale(0.92));
    }
    // ---- five pairs of ribs, that do not meet
    for i in 0..5 {
        let y = 48.0 + 7.6 * i as f32;
        let (w, z) = ([17.0, 21.0, 23.0, 22.6, 19.0][i], [8.0, 5.0, 4.0, 5.0, 7.0][i]);
        for q in LR {
            let pts = [(0.10, 36.0, 3.0), (0.72, 33.0, 2.4), (1.0, 22.0, 0.6), (0.90, z + 5.0, -1.6), (0.44, z, -2.6)].map(|(x, z, up)| Vec3::new(q * w * x, y + up, z));
            cord(m, &pts, &[1.9, 2.3, 2.1, 1.8, 1.0], 5, k.bone, k.tint.scale(0.90 + 0.03 * i as f32));
        }
    }
    // ---- shoulders
    for q in LR {
        let a = side(SHOULDER, q);
        m.horn(&[[q * 5.0, 84.0, 33.0], [q * 13.0, 86.0, 28.0], a.into()], &[4.0, 3.4, 5.0], 6, k.bone, k.tint);
        cord(m, &[Vec3::new(q * 8.0, 79.0, 9.0), Vec3::new(q * 17.0, 82.6, 9.0), a + Vec3::new(-q * 2.0, 1.0, -4.0)], &[1.7, 1.4, 2.2], 5, k.bone, k.tint);
        // a cup, over the ball
        m.lathe(a.into(), [q * 0.7, 0.9, -0.1], &[[0.0, 8.6], [5.0, 7.6], [8.6, 4.0], [9.2, 0.0], [7.6, 0.0]], 8, d.gown.0, d.gown.1);
    }
}

fn breast(m: &mut M, k: &Skin, d: &Dress, on: bool) {
    // ---- a comb of nerves, in glass
    m.b(0.0, 47.0, 15.0, 21.0, 2.4, 6.0, d.trim.0);
    m.b(0.0, 75.0, 15.0, 19.0, 2.0, 5.4, d.trim.0);
    for i in 0..6 {
        let x = -8.0 + 3.2 * i as f32;
        let j = |n: i64| m.s.h(340 + i as i64 * 4 + n) - 0.5;
        let pts = [Vec3::new(x, 49.0, 15.0), Vec3::new(x + 1.2 * j(0), 57.0, 15.0 + j(1)), Vec3::new(x + 1.4 * j(2), 66.0, 15.0 - j(1)), Vec3::new(x, 75.4, 15.0)];
        cord(m, &pts, &[0.9, 0.5, 0.8, 0.4], 4, if on { "bio_sac" } else { "bio_vein" }, if on { hx(0xF0A070) } else { hx(0x907070) });
        m.b(x, 49.4, 15.0, 2.6, 25.6, 2.6, "glass");
    }
    // ---- a drum, with a pattern on it, and what reads that with its nails
    m.joint(DRUM, [0.0, 41.0, 3.0], |m| {
        m.round([-14.0, 41.0, 3.0], [14.0, 41.0, 3.0], 6.6, 6.6, 10, "stave", hx(0xE8D8B8));
        for q in LR {
            m.round([q * 14.0, 41.0, 3.0], [q * 15.4, 41.0, 3.0], 7.6, 7.6, 10, d.trim.0, d.trim.1);
        }
        m.round([-18.0, 41.0, 3.0], [18.0, 41.0, 3.0], 1.3, 1.3, 6, "brushed", W);
    });
    for q in LR {
        m.taper([q * 17.6, 34.0, 5.0], [q * 17.0, 43.0, 3.0], [3.0, 9.0], [2.4, 4.0], 0.0, k.joint, W);
    }
    // ---- a bar from one shoulder to the other
    m.horn(&[(BAR - Vec3::X * 31.0).into(), (BAR + Vec3::X * 31.0).into()], &[1.3], 6, "brushed", W);
    for q in LR {
        m.horn(&[[q * 31.0, BAR.y, BAR.z], [q * 32.0, 75.0, 2.0], [q * 27.0, 80.0, 14.0]], &[2.1, 1.7, 2.6], 6, d.trim.0, d.trim.1);
    }
    // ---- a wire like a necklace, and a window in brass that hangs on it
    let wire: Vec<Vec3> = (0..=8).map(|i| { let x = (i as f32 / 4.0 - 1.0) * 34.0; strung(x) }).collect();
    cord(m, &wire, &[0.35], 3, "brushed", OILED);
    let o = strung(0.0);
    for q in LR {
        m.b(q * 6.2, o.y - 9.6, o.z, 1.4, 10.4, 1.6, d.trim.0);
        m.b(0.0, o.y - 10.0 + if q > 0.0 { 10.0 } else { 0.0 }, o.z, 13.8, 1.2, 1.8, d.trim.0);
    }
}
/// Where the wire is, so far to the right of whoever sits there.
fn strung(x: f32) -> Vec3 {
    let k = (x / 34.0).powi(2);
    Vec3::new(x, 81.0 + 5.0 * k, -11.0 + 17.0 * k * k)
}

/// What there is in its lap, and what hangs on the edge of it.
fn lap(m: &mut M, s: &Look, k: &Skin, d: &Dress) {
    let _ = (s, k, d);
    m.r(2.0, 35.0, -20.0, 26.0, 1.4, 14.0, [-10.0, 0.0, 0.0], "tin", W);
    // a row of faces
    m.horn(&[[27.0, 33.0, -36.0], [67.0, 33.0, -25.0]], &[0.7], 5, d.trim.0, d.trim.1);
    for i in 0..5 {
        let o = Vec3::new(31.0 + 8.0 * i as f32, 26.0, -36.0 + 2.2 * i as f32);
        visage(m, o, Quat::from_rotation_y(-0.27), 0.78, false, [hx(0xF0E0D0), hx(0xD8B098), hx(0xA87858), hx(0xE8D0C0), hx(0x786058)][i]);
    }
}

/// Nobody's face, as thin as it is: two holes in it, and a mouth that is only drawn. `at` is where the end of the neck would be, and it looks to the front.
fn visage(m: &mut M, at: Vec3, turn: Quat, big: f32, both: bool, c: Rgb) {
    const X: [f32; 6] = [1.0, 0.60, 0.17, -0.17, -0.60, -1.0];
    // (how high, how wide, how far out in the middle, and at the edge)
    const ROW: [[f32; 4]; 7] = [[0.6, 2.3, 5.0, 4.2], [2.2, 4.0, 5.9, 3.6], [4.4, 5.1, 6.1, 2.6], [6.0, 5.5, 5.8, 2.0], [7.9, 5.5, 5.9, 1.8], [10.0, 5.0, 5.4, 1.4], [11.8, 3.8, 3.8, 0.8]];
    let f = |u: f32, v: f32| {
        let (i, j) = ((u * 5.0).round() as usize, (v * 6.0).round() as usize);
        let [y, w, mid, edge] = ROW[j];
        let out = X[i].abs();
        let nose = if out < 0.2 { [0.0, 0.1, 1.3, 0.5, 0.1, 0.0, 0.0][j] } else { 0.0 };
        let z = mid + (edge - mid) * out.powi(3) + nose - if out > 0.5 && out < 0.7 && (3..5).contains(&j) { 0.4 } else { 0.0 };
        at + turn * (Vec3::new(X[i] * w, y, -z) * big)
    };
    sheet(m, [5, 6], both, &[[1, 3], [3, 3]], "wax", c, f);
}

/// A great arm; and on the end of it, for the first of them, a hand behind the head, and for the second, a lap.
fn great(m: &mut M, i: usize, q: f32, k: &Skin, d: &Dress, on: bool) {
    let (a, b, c) = (side(SHOULDER, q), side(ELBOW, q), side(WRIST, q));
    let [s, e, w] = GREAT[i];
    let bend = (b - a).cross(c - b).normalize();
    m.joint(s, a.into(), |m| {
        m.lathe(a.into(), bend.into(), &[[0.0, -6.6], [4.8, -5.0], [6.8, 0.0], [4.8, 5.0], [0.0, 6.6]], 8, k.joint, W);
        bone(m, a, b, 4.6, 6, k.bone, k.tint);
        // a sleeve, in four pieces that lie over one another
        let (along, up) = ((b - a).normalize(), bend * bend.y.signum());
        let out = along.cross(up).normalize();
        for n in 0..4 {
            let (from, r) = (0.10 + 0.19 * n as f32, 8.6 - 0.5 * n as f32);
            sheet(m, [5, 1], true, &[], d.gown.0, d.gown.1.scale(0.92 + 0.05 * n as f32), |u, v| {
                let (s, c) = ((u - 0.5) * 3.7 * q).sin_cos();
                let r = r + 2.4 * (1.0 - v);
                a.lerp(b, from + 0.26 * (1.0 - v)) + (up * c + out * s) * r - up * 2.0
            });
        }
        m.joint(e, b.into(), |m| {
            hub(m, b, bend, 4.2, 4.4, 8, k.joint, W);
            hub(m, b, bend, 4.9, 1.9, 6, d.trim.0, d.trim.1);
            bone(m, b, c, 3.6, 6, k.bone, k.tint.scale(1.04));
            cord(m, &[b - Vec3::Y * 3.4, b.lerp(c, 0.5) - Vec3::Y * 4.6, c - Vec3::Y * 1.6], &[1.2], 5, k.hose, RUB);
            m.joint(w, c.into(), |m| {
                hub(m, c, Vec3::Y, 2.6, 2.9, 7, k.joint, W);
                if i == 0 { clasp(m, k, d, on) } else { nest(m, k, d, on) }
            });
        });
    });
}
/// What a neck goes into.
fn collar(m: &mut M, o: Vec3, d: &Dress, on: bool) {
    m.lathe(o.into(), [0.0, 1.0, 0.0], &[[2.2, -3.4], [4.6, -2.4], [5.0, -0.6], [4.0, 0.3], [2.6, -0.2]], 8, d.trim.0, d.trim.1);
    m.mat(o.x, o.y - 0.12, o.z, 5.0, 5.0, 0.0, "copper", W);
    if on {
        m.glow(o.x, o.y - 2.2, o.z - 4.9, 1.6, 0.8, 0.5, "lamp_white", d.light);
    }
}
fn clasp(m: &mut M, k: &Skin, d: &Dress, on: bool) {
    let o = SEAT[0];
    let at = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z);
    collar(m, o, d, on);
    // under the neck; and the palm of it, behind
    cord(m, &[at(-1.0, 4.0, 13.0), at(0.0, -1.0, 11.0), at(0.0, -4.0, 6.0), at(0.0, -3.2, 0.0)], &[2.4, 2.2, 1.9, 2.0], 6, k.bone, k.tint);
    m.taper(at(-0.6, 4.0, 13.0).into(), at(0.0, 11.0, 9.6).into(), [6.0, 3.0], [10.0, 2.4], 0.0, k.bone, k.tint);
    // three fingers up the back of the skull
    for x in [-3.6f32, 0.0, 3.6] {
        let r = 1.0 - 0.06 * x.abs();
        cord(m, &[at(x, 10.0, 10.0), at(x * 1.3, 15.4, 8.8), at(x * 1.35, 18.0 * r, 4.4), at(x * 1.2, 17.6 * r, 0.4)], &[1.3, 1.2, 0.95, 0.45], 5, k.bone, k.tint.scale(1.05));
    }
    // and one round each side, with a cushion on the end of it
    for (id, q) in PAD.into_iter().zip(LR) {
        m.joint(id, at(q * 5.4, 9.0, 10.0).into(), |m| {
            cord(m, &[at(q * 4.6, 9.0, 10.4), at(q * 9.0, 9.6, 8.4), at(q * 10.4, 9.4, 3.4), at(q * 8.8, 8.8, -1.0)], &[1.5, 1.4, 1.2, 1.0], 5, k.bone, k.tint.scale(1.05));
            m.r(o.x + q * 7.4, o.y + 8.6, o.z - 1.2, 1.8, 4.4, 3.6, [0.0, 0.0, 0.0], "leather", d.pad);
        });
    }
}
/// Five leaves of an umbrella with four ribs to each, and a socket in the middle.
fn nest(m: &mut M, k: &Skin, d: &Dress, on: bool) {
    let o = SEAT[1];
    let at = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z);
    collar(m, o, d, on);
    cord(m, &[at(1.0, 4.0, 13.0), at(0.6, -3.0, 12.0), at(0.0, -7.0, 6.0), at(0.0, -6.0, 0.0)], &[2.4, 2.2, 2.0, 2.4], 6, k.bone, k.tint);
    m.lathe(o.into(), [0.0, 1.0, 0.0], &[[0.0, -8.6], [3.0, -8.0], [8.0, -4.6], [9.0, -2.6], [7.2, -2.0], [3.6, -3.4]], 10, k.joint, W);
    for i in 0..5u8 {
        let a = 36.0 + 72.0 * i as f32;
        let hinge = at(0.0, -2.4, 0.0) + round(a) * 8.6;
        m.joint(RIB + i, hinge.into(), |m| {
            hub(m, hinge, round(a + 90.0), 3.4, 0.9, 5, d.trim.0, d.trim.1);
            let rib = |b: f32, i: usize| { let (r, y) = [(8.6, -2.4), (10.4, 3.6), (10.2, 10.2), (5.4, 16.0), (0.9, 18.2)][i]; at(0.0, y, 0.0) + round(a + b) * r };
            for n in 0..4 {
                let b = -27.0 + 18.0 * n as f32;
                let pts: Vec<Vec3> = (0..5).map(|i| rib(b, i)).collect();
                cord(m, &pts, &[0.8, 0.7, 0.6, 0.45, 0.12], 3, k.bone, k.tint);
            }
            // (between them it has its cloth, but not as far as the fingers)
            sheet(m, [3, 2], true, &[], "bio_membrane", hx(0xD8B8A0), |u, v| rib(27.0 - 54.0 * u, (v * 2.0).round() as usize) * 1.0);
        });
    }
}
/// So many degrees round from the front, to the side of the second.
fn round(a: f32) -> Vec3 {
    let (s, c) = a.to_radians().sin_cos();
    Vec3::new(s, 0.0, -c)
}

/// One of the two that do the work. It is drawn with the fingers to the front, and the palm down.
fn small(m: &mut M, i: usize, q: f32, k: &Skin, d: &Dress) {
    let (a, b, c) = (side(COLLAR, q), side(CROOK, q), side(HAND, q));
    let [s, e, w, fingers, thumb] = SMALL[i];
    let bend = (b - a).cross(c - b).normalize();
    m.joint(s, a.into(), |m| {
        hub(m, a, bend, 2.2, 2.3, 6, k.joint, W);
        bone(m, a, b, 1.7, 5, k.bone, k.tint);
        m.joint(e, b.into(), |m| {
            hub(m, b, bend, 1.9, 1.7, 6, d.trim.0, d.trim.1);
            bone(m, b, c, 1.35, 5, k.bone, k.tint);
            m.joint(w, c.into(), |m| {
                let at = |x: f32, y: f32, z: f32| c + Vec3::new(x * -q, y, -z);
                cord(m, &[at(0.0, 0.0, -1.4), at(0.0, 0.0, 1.6)], &[1.5, 1.2], 6, d.trim.0, d.trim.1);
                m.taper(at(0.0, 0.0, 1.0).into(), at(0.0, -0.2, 5.4).into(), [2.2, 1.5], [4.2, 1.2], 0.0, k.bone, k.tint);
                m.joint(fingers, at(0.0, -0.2, 5.2).into(), |m| {
                    for x in [-1.45f32, 0.0, 1.45] {
                        let l = 1.0 - 0.09 * x.abs();
                        cord(m, &[at(x, -0.2, 5.0), at(x * 1.12, 0.1, 5.0 + 3.0 * l), at(x * 1.05, -1.0, 5.0 + 5.8 * l)], &[0.72, 0.66, 0.34], 4, k.bone, k.tint.scale(1.06));
                    }
                });
                m.joint(thumb, at(1.6, -0.4, 2.4).into(), |m| cord(m, &[at(1.4, -0.3, 2.0), at(3.3, -1.1, 4.4), at(2.4, -1.9, 7.2)], &[0.85, 0.75, 0.36], 4, k.bone, k.tint.scale(1.06)));
            });
        });
    });
}

/// It goes to and fro on the bar: three lenses in a row, and in front of them two needles.
fn callipers(m: &mut M, k: &Skin, d: &Dress, on: bool) {
    let o = BAR;
    m.joint(CAR, o.into(), |m| {
        m.b(o.x, o.y - 2.0, o.z, 5.6, 4.4, 5.0, k.joint);
        m.round([o.x, o.y - 2.4, o.z - 1.0], [o.x, o.y - 2.4, o.z - 5.0], 2.4, 1.8, 6, d.trim.0, d.trim.1);
        let ball = o + Vec3::new(0.0, -2.4, -4.0);
        m.joint(STEM, ball.into(), |m| {
            let at = |x: f32, y: f32, z: f32| ball + Vec3::new(x, y, -z);
            m.horn(&[at(0.0, 0.0, -9.0).into(), at(0.0, 0.0, 8.0).into()], &[0.9], 5, "brushed", W);
            m.taper(at(0.0, 0.0, 7.0).into(), at(0.0, 0.0, 9.0).into(), [11.0, 2.4], [12.0, 2.8], 0.0, k.plate, k.coat);
            for x in [-1.0f32, 0.0, 1.0] {
                let r = 2.5 - 0.7 * x.abs();
                m.round(at(x * 4.6, 0.0, 8.6).into(), at(x * 4.6, 0.0, 11.0).into(), r, r * 1.08, 7, d.trim.0, d.trim.1);
                let c = at(x * 4.6, -r * 0.9, 11.1);
                m.pic(c.x, c.y, c.z, r * 1.8, r * 1.8, [0.0; 3], "lens", W);
            }
            if on {
                m.glow(at(0.0, 0.0, 0.0).x, ball.y + 1.7, ball.z - 9.4, 4.0, 0.9, 0.8, "lamp_white", d.light);
            }
            for (id, q) in POINT.into_iter().zip(LR) {
                m.joint(id, at(q * 6.6, 0.0, 9.0).into(), |m| {
                    cord(m, &[at(q * 6.6, 0.0, 8.0), at(q * 7.8, 0.0, 12.0), at(q * 7.2, 0.0, 16.6), at(q * 6.2, 0.0, 20.0)], &[0.9, 0.7, 0.4, 0.08], 4, "brushed", W);
                });
            }
        });
    });
}

/// Its face, if that is what it is: a lamp, and over that a cap with two wings, that come down before it when there is to be less light.
fn lamp(m: &mut M, k: &Skin, d: &Dress, on: bool) {
    let o = LAMP;
    m.joint(FACE, o.into(), |m| {
        // a hood, higher than it is wide: how large it is there, and how far along the way it looks
        const RING: [[f32; 2]; 8] = [[0.24, -6.0], [0.70, -4.4], [0.98, 1.0], [1.06, 7.0], [1.0, 9.4], [0.90, 8.8], [0.84, 4.6], [0.80, 4.4]];
        let oval = |u: f32, [r, z]: [f32; 2]| { let (s, c) = (u * TAU).sin_cos(); o + Vec3::new(-s * 8.4 * r, c * 11.0 * r - 0.5 * z * (1.0 - r), -z) };
        sheet(m, [12, 4], false, &[], d.gown.0, d.gown.1, |u, v| oval(-u, RING[(v * 4.0).round() as usize]));
        sheet(m, [12, 3], false, &[], k.joint, W, |u, v| oval(-u, RING[4 + (v * 3.0).round() as usize]));
        // nothing is in there but the light
        m.glow = on;
        let (t, c) = if on { ("lamp_white", d.light) } else { ("glass_dark", W) };
        for (n, (a, b)) in [(0.82f32, 0.58f32), (0.58, 0.30), (0.30, 0.0)].into_iter().enumerate() {
            sheet(m, [12, 1], false, &[], t, c.scale(if on { [0.55, 0.80, 1.0][n] } else { 1.0 }), |u, v| oval(-u, if v < 0.5 { [a, 4.6 - 0.9 * n as f32] } else { [b, 3.7 - 0.9 * n as f32] }));
        }
        m.glow = false;
        for (id, q) in WING.into_iter().zip(LR) {
            let h = o + Vec3::new(q * 0.8, 11.4, -8.2);
            m.joint(id, h.into(), |m| {
                // out over the brow, up like the wing of a gull, and down again at the end; and the edge of it is folded over in front
                const OUT: [[f32; 4]; 5] = [[0.0, 0.0, 12.0, 5.4], [9.0, 3.4, 13.0, 7.4], [19.0, 7.4, 12.0, 7.0], [28.0, 8.0, 8.0, 4.6], [35.0, 3.2, 1.6, 0.8]];
                let wing = |u: f32, v: f32| {
                    let [x, y, deep, lip] = OUT[(u * 4.0).round() as usize];
                    let bow = (u * std::f32::consts::PI).sin();
                    h + match (v * 2.0).round() as usize { 0 => Vec3::new(q * (x - 1.4 * bow), y - lip, -1.0 - 2.6 * bow), 1 => Vec3::new(q * x, y, -2.2 - 3.0 * bow), _ => Vec3::new(q * (x - 1.0 * bow), y + 1.2, deep - 1.0) }
                };
                sheet(m, [4, 2], true, &[], d.cap.0, d.cap.1, |u, v| if q > 0.0 { wing(1.0 - u, v) } else { wing(u, v) });
            });
        }
        // the band of it, round the brow and down both sides
        let band: Vec<Vec3> = [0.36f32, 0.24, 0.12, 0.0, -0.12, -0.24, -0.36].map(|u| oval(u, [1.10, 7.6])).to_vec();
        cord(m, &band, &[0.7, 1.4, 1.7, 1.9, 1.7, 1.4, 0.7], 4, d.cap.0, d.cap.1);
    });
}

/// What the second is made of, as it lies about. (It is drawn where it belongs in the end, and put where it is.)
fn second(m: &mut M, k: &Skin) {
    let _ = (m, k);
}

fn plan(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
    vec![Beat::of(1, r.below(8) as u8, 5.0)]
}

fn pose(c: &Cue, j: &mut Joints) {
    j.turn(DRUM, Vec3::X, c.t * 20.0);
}
fn hold(_: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    let i = hand as usize;
    (i < 2).then(|| Grip::new(place(j.point(GREAT[i][2], SEAT[i].into()), Quat::from_mat3a(&j.at(GREAT[i][2]).matrix3).normalize())))
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::TWINNER,
    draw: frame,
    calls: "the twinner",
    says: "x",
    ways: &[Way { calls: "build a second", says: "x", plan }],
    pose,
    hold,
    fx: no_fx,
    feels: unfelt,
    heard: unheard,
    hum: None,
    places: 2,
    ports: &[],
    solid: &[],
}];
const _: Option<Motion> = None;
