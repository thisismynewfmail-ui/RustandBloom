//! Where there are two of them afterwards.
//!
//! Whoever built it had been told to build a cradle, and had thought about it. Somebody sits there, larger than anybody is, in a gown of sheet iron, with a white cap on, and has a head
//! on each arm. Where the face should be there is a lamp. In one of her hands is whoever has been brought; two fingers lie at the temples, so that they look over there and nowhere
//! else. The other hand is open, and there is nobody in it, yet. In her lap is what one needs: a cage for the skull, wire, glass eyes in a tray, sorted by colour, something with hair on
//! it. On a rail beside her knee hang faces. She has two smaller hands besides, and those do the work.
//!
//! The first has to watch, because it is made after them, and now and then they are measured. When the face is no good it is taken off again, held to the light, and dropped into the
//! basket with the others. In the end the hand shuts, and when it opens somebody is in it. Then she brings the two together, very near, as one does with children who are to like each
//! other. She has been told to compare them. After that she turns them both to whoever stands there.
//!
//! What there is to be afraid of is that she is so careful, and that she never says which.

use super::shapes::{Skin, OILED};
use crate::color::Rgb;
use crate::rng::{hash01, Rng};
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// ---- the beats: there is to be a second
const LOOK: u8 = 1;
const HUSH: u8 = 2;
const GAUGE: u8 = 3;
const OPEN: u8 = 4;
const STAND: u8 = 5;
const WIND: u8 = 6;
const EYE: u8 = 7;
const SWAP: u8 = 8;
const CHIN: u8 = 9;
const LAY: u8 = 10;
const PRESS: u8 = 11;
const SPOIL: u8 = 12;
const COMB: u8 = 13;
const SHUT: u8 = 14;
const BLOOM: u8 = 15;
const WAKE: u8 = 16;
const MEET: u8 = 17;
const PAIR: u8 = 18;
const SHOW: u8 = 19;
const REST: u8 = 20;
// ---- what the one can do
const PRICK: u8 = 21;
const RISE: u8 = 22;
const TRADE: u8 = 23;
const SLIP: u8 = 24;
const KNOW: u8 = 25;
// ---- and what the one remembers
const DIM: u8 = 26;
const PLATE: u8 = 27;
const STAY: u8 = 28;
const FLOOD: u8 = 29;
const WIPE: u8 = 30;
const LAST: u8 = 31;
/// What a beat remembers of those before it: what the second has already. (And that it is not going to be good.)
const HAS_CAGE: u8 = 1;
const HAS_COIL: u8 = 2;
const HAS_BALL: [u8; 2] = [4, 8];
const HAS_JAW: u8 = 16;
const HAS_FACE: u8 = 32;
const HAS_HAIR: u8 = 64;
const ILL: u8 = 128;

// ---- the joints. Her great arms, the one with a hand on the end of it and the other with a lap
const GREAT: [[u8; 3]; 2] = [[1, 2, 3], [4, 5, 6]];
const PAD: [u8; 2] = [7, 8];
const LEAF: u8 = 9;
const PROBE: [u8; 2] = [14, 15];
/// the small ones: shoulder, elbow, wrist, fingers and thumb
const SMALL: [[u8; 5]; 2] = [[16, 17, 18, 19, 20], [21, 22, 23, 24, 25]];
/// three lenses and two needles, on a stem that goes through a ball, on a carriage
const CAR: u8 = 26;
const STEM: u8 = 27;
const POINT: [u8; 2] = [28, 29];
const FACE: u8 = 30;
const WING: [u8; 2] = [31, 32];
const DRUM: u8 = 33;
/// what the second is made of
const CAGE: u8 = 34;
const COIL: u8 = 35;
const BALL: [u8; 2] = [36, 37];
const JAW: u8 = 38;
const VISAGE: u8 = 39;
const HAIR: u8 = 40;
const WIRE: u8 = 41;
/// two pictures in brass; and a cloth
const SLIDE: [u8; 2] = [42, 43];
const CLOTH: u8 = 44;

/// Where the ends of their necks are when nothing is going on. The first is whoever was there before.
const SEAT: [Vec3; 2] = [Vec3::new(-42.0, 48.0, 0.0), Vec3::new(42.0, 48.0, 0.0)];
/// The great arms on the side of the second, and the small ones. The others are the same the other way round.
const SHOULDER: Vec3 = Vec3::new(27.0, 80.0, 20.0);
const ELBOW: Vec3 = Vec3::new(69.0, 61.0, 27.0);
const WRIST: Vec3 = Vec3::new(43.0, 53.0, 14.5);
const BREAST: Vec3 = Vec3::new(12.0, 63.0, 2.0);
const CROOK: Vec3 = Vec3::new(33.0, 39.0, -8.0);
const PALM: Vec3 = Vec3::new(8.5, 43.0, -18.0);
/// The lamp; the bar that the callipers go to and fro on; and where the ball is on that, which their stem goes through.
const LAMP: Vec3 = Vec3::new(0.0, 95.0, 4.0);
const BAR: Vec3 = Vec3::new(0.0, 72.0, -5.0);
const SOCKET: Vec3 = Vec3::new(0.0, 69.6, -9.0);
/// The top of her lap, and the tray on it.
const KNEES: f32 = 32.6;
const TRAY: Vec3 = Vec3::new(6.6, 34.4, -21.0);
/// Where the wire comes from, and where the first of the faces hangs.
const SPOOL: Vec3 = Vec3::new(20.6, 41.0, 3.0);
const BIN: Vec3 = Vec3::new(51.0, 0.0, -35.4);
/// Over that is where she lets go of them.
const DROP: Vec3 = Vec3::new(-3.0, 30.0, 4.0);

/// A piece of the second: where it lies, about its own middle; where that belongs, said from the end of the neck; where the fingers have it; which way it is put in, and how far that is;
/// and which way the fingers and the palm look when it is taken, and when it is put there.
struct Piece {
    lies: Vec3,
    goes: Vec3,
    grip: Vec3,
    from: Vec3,
    pick: [Vec3; 2],
    put: [Vec3; 2],
}
const PIECES: [Piece; 6] = [
    Piece { lies: Vec3::new(26.0, 38.0, -15.0), goes: Vec3::ZERO, grip: Vec3::new(0.0, 12.4, 0.0), from: Vec3::new(0.0, 15.0, 0.0), pick: [Vec3::new(0.25, -1.0, -0.2), Vec3::new(0.9, 0.2, 0.2)], put: [Vec3::new(0.3, -1.0, 0.1), Vec3::new(0.9, 0.3, 0.2)] },
    Piece { lies: Vec3::new(2.9, 35.6, -25.6), goes: Vec3::new(-2.3, 6.9, -4.0), grip: Vec3::new(0.0, 0.0, -1.2), from: Vec3::new(0.0, 0.0, -8.0), pick: [Vec3::new(0.0, -1.0, -0.2), Vec3::new(0.0, -0.2, 1.0)], put: [Vec3::new(0.15, -0.1, 1.0), Vec3::new(0.0, -1.0, -0.1)] },
    Piece { lies: Vec3::new(10.3, 35.6, -25.6), goes: Vec3::new(2.3, 6.9, -4.0), grip: Vec3::new(0.0, 0.0, -1.2), from: Vec3::new(0.0, 0.0, -8.0), pick: [Vec3::new(0.0, -1.0, -0.2), Vec3::new(0.0, -0.2, 1.0)], put: [Vec3::new(0.15, -0.1, 1.0), Vec3::new(0.0, -1.0, -0.1)] },
    Piece { lies: Vec3::new(-10.4, 36.4, -25.4), goes: Vec3::new(0.0, 4.6, -0.4), grip: Vec3::new(0.0, -3.0, -5.4), from: Vec3::new(0.0, -7.0, -7.0), pick: [Vec3::new(0.0, -1.0, 0.2), Vec3::new(0.0, 0.2, 1.0)], put: [Vec3::new(0.1, 0.4, 1.0), Vec3::new(0.0, 1.0, -0.4)] },
    Piece { lies: Vec3::new(31.0, 22.0, -37.0), goes: Vec3::ZERO, grip: Vec3::new(0.0, 11.4, -4.4), from: Vec3::new(0.0, 4.0, -9.0), pick: [Vec3::new(0.1, -0.8, 0.6), Vec3::new(0.0, -0.6, -0.8)], put: [Vec3::new(0.0, -0.75, 0.7), Vec3::new(0.0, -0.7, -0.75)] },
    Piece { lies: Vec3::new(-10.0, 24.6, -14.6), goes: Vec3::ZERO, grip: Vec3::new(0.0, 13.4, 0.6), from: Vec3::new(0.0, 12.0, -1.0), pick: [Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.2, 0.0, 1.0)], put: [Vec3::new(0.2, -1.0, 0.2), Vec3::new(0.9, 0.2, 0.0)] },
];

fn side(v: Vec3, q: f32) -> Vec3 {
    Vec3::new(v.x * q, v.y, v.z)
}
/// So many degrees round from the front, to the side of the second.
fn round(a: f32) -> Vec3 {
    let (s, c) = a.to_radians().sin_cos();
    Vec3::new(s, 0.0, -c)
}

// ---------------------------------------------------------------------------------------- shapes

/// So many squares each way through wherever `f` says, both of them 0..1: from the left to the right of whoever looks at the outside of it, and from below upwards. Its picture goes
/// on from one to the next. `both`: it is as thin as cloth, and has an inside. Some of the squares may be left out.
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
            // (there is something between the two sides of it, or each would shine through the other)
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
    let rings: Vec<Vec<Vec3>> = pts.iter().enumerate().map(|(i, at)| {
        // (carried along, so that it does not twist where it bends)
        let w = way(i);
        x = (x - w * x.dot(w)).normalize_or(w.any_orthonormal_vector());
        let (z, r) = (x.cross(w), r[i.min(r.len() - 1)]);
        (0..n).map(|k| { let (s, c) = ((k as f32 + 0.5) / n as f32 * TAU).sin_cos(); *at + (x * c + z * s) * r }).collect()
    }).collect();
    let (mut from, mut v) = (0.0, vec![]);
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for (i, w) in rings.windows(2).enumerate() {
        for k in 0..n {
            let j = (k + 1) % n;
            v.push(([w[1][k], w[0][k], w[0][j], w[1][j]], from));
            (lo, hi) = (lo.min(w[0][k]).min(w[1][k]), hi.max(w[0][k]).max(w[1][k]));
        }
        from += pts[i].distance(pts[i + 1]);
    }
    m.faces((lo + hi) * 0.5, (hi - lo) * 0.5, Quat::IDENTITY, t, c, v);
}
/// A length of an arm: a knob at each end of it, and thin between.
fn bone(m: &mut M, a: Vec3, b: Vec3, r: f32, n: usize, t: &str, c: Rgb) {
    cord(m, &[a, a.lerp(b, 0.14), a.lerp(b, 0.42), a.lerp(b, 0.86), b], &[r * 0.8, r * 1.15, r * 0.62, r * 1.0, r * 0.7], n, t, c);
}
/// What an arm turns on.
fn hub(m: &mut M, at: Vec3, axis: Vec3, half: f32, r: f32, t: &str, c: Rgb) {
    m.horn(&[(at - axis * half).into(), (at + axis * half).into()], &[r, r * 0.94], 6, t, c);
}
/// Whatever shines shines as brightly at its edge as in the middle: only the middle of the picture is used.
fn even(m: &mut M, from: usize) {
    for q in &mut m.q[from..] {
        q.uv = q.uv.map(|v| Vec2::splat(0.5) + (v - v.floor() - 0.5) * 0.3);
    }
}

/// Her hands, and the first of the faces.
const SKIN: Rgb = Rgb(0xF0, 0xE0, 0xD0);

/// What she wears, for whoever has bought her.
struct Dress {
    gown: (&'static str, Rgb),
    cap: (&'static str, Rgb),
    trim: (&'static str, Rgb),
    pad: Rgb,
    light: Rgb,
    /// what is lit at the edge of things, if anything is
    line: Option<Rgb>,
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
    Dress { gown, cap, trim, pad: hx(0xC89878), light: if k.kuro { hx(0xD0F0FF) } else { hx(0xFFE2B0) }, line: (k.kuro && k.tier > 0).then_some(k.eye) }
}

// ---------------------------------------------------------------------------------------- how she is made

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let d = dress(&k);
    let on = f > 0.5;
    gown(m, &k, &d, on);
    back(m, &k, &d);
    breast(m, &k, &d, on);
    lap(m, &k, &d);
    for (i, q) in LR.into_iter().enumerate() {
        great(m, i, q, &k, &d, on);
        small(m, i, q, &k, &d);
    }
    callipers(m, &k, &d, on);
    lamp(m, &k, &d, on);
    second(m, &k, &d);
    keepsakes(m, &k, &d);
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
/// Five folds to each side, out of sheet iron, from the waist over the knees to the floor. In front it is parted.
fn gown(m: &mut M, k: &Skin, d: &Dress, on: bool) {
    const N: usize = 5;
    for q in LR {
        for i in 0..N {
            let j = |n: i64| m.s.h(300 + i as i64 * 4 + n + 60 * (q > 0.0) as i64);
            let (deep, tint) = (3.4 + 2.4 * j(0), d.gown.1.scale(0.88 + 0.2 * j(1)));
            let edge = |n: usize| 17.0 + 100.0 * n as f32 / N as f32 + if n > 0 && n < N { 5.0 * (m.s.h(380 + n as i64 + 9 * (q > 0.0) as i64) - 0.5) } else { 0.0 };
            let (a, b) = (edge(i), edge(i + 1));
            // (what is over the knee hardly folds, and what hangs from it does)
            let p = |n: usize, v: usize| {
                let o = bell(q * (a + (b - a) * n as f32 / 3.0), v as f32 / 5.0);
                let fold = if n == 1 || n == 2 { deep } else { -1.0 };
                o + Vec3::new(o.x, 0.0, o.z - 2.0).normalize_or(Vec3::NEG_Z) * fold * [1.0, 0.86, 0.62, 0.40, 0.16, 0.0][v] + Vec3::Y * if v == 0 { -0.6 * fold.signum() } else { 0.0 }
            };
            // the ridge of it, and its two sides, which are darker; over the knee it is all one
            for (n, dark) in [(0usize, 0.72f32), (1, 1.12), (2, 0.84)] {
                sheet(m, [1, 3], false, &[], d.gown.0, tint.scale(dark), |u, v| p(if (u < 0.5) == (q < 0.0) { n } else { n + 1 }, (v * 3.0).round() as usize));
            }
            sheet(m, [3, 2], false, &[], d.gown.0, d.gown.1, |u, v| p(if q < 0.0 { (u * 3.0).round() as usize } else { 3 - (u * 3.0).round() as usize }, 3 + (v * 2.0).round() as usize));
        }
        // the edge of it, turned back
        let hem: Vec<Vec3> = [0.0f32, 0.2, 0.4, 0.6, 0.8, 1.0].map(|v| bell(q * 17.0, v) + Vec3::new(-q * 0.6, 0.0, 0.4)).to_vec();
        m.glow = on && d.line.is_some();
        cord(m, &hem, &[1.5, 1.3, 1.2, 1.1, 1.0, 1.0], 4, if m.glow { "lamp_white" } else { d.trim.0 }, d.line.unwrap_or(d.trim.1));
        m.glow = false;
        cord(m, &[Vec3::new(q * 41.0, 0.0, 27.0), Vec3::new(q * 41.0, 7.0, 27.0), Vec3::new(q * 30.0, 40.0, 34.0)], &[8.4, 6.6, 4.4], 4, k.plate, k.coat);
    }
    m.taper([0.0, 0.0, 37.0], [0.0, 44.0, 37.0], [34.0, 13.0], [16.0, 9.0], 0.0, k.plate, k.coat);
    // ---- and behind that a chest of drawers, where one would think there was a body
    m.b(0.0, 0.0, -12.0, 30.0, KNEES - 1.6, 34.0, k.joint);
    m.b(0.0, KNEES - 1.6, -13.0, 33.0, 1.6, 37.0, d.trim.0);
    for i in 0..4 {
        let (y, out) = (2.0 + 7.2 * i as f32, [0.0, 9.0, 0.0, 4.4][i]);
        m.b(0.0, y, -29.6 - out, 26.0, 6.4, 1.6, "dark_planks");
        if i > 0 {
            m.b(0.0, y + 2.6, -30.6 - out, 9.0, 1.4, 1.4, d.trim.0);
        }
        if i == 1 {
            for q in LR {
                m.b(q * 12.0, y + 0.4, -29.0 - out * 0.5, 0.9, 5.0, out, "dark_planks");
            }
            m.b(0.0, y + 0.3, -29.0 - out * 0.5, 23.2, 0.8, out, "dark_planks");
        }
    }
    // hair hangs out of the top one
    for (i, (x, l, c)) in [(-8.6f32, 15.0f32, 0x2A2018u32), (-3.4, 21.0, 0xB08040), (4.4, 12.0, 0x7A3420), (9.4, 17.0, 0xC8C0B4)].into_iter().enumerate() {
        let o = Vec3::new(x, 28.6, -33.4);
        cord(m, &[o + Vec3::Z * 2.4, o + Vec3::new(0.0, 1.0, -1.8), o + Vec3::new(0.3, -l * 0.5, -2.8 - 0.2 * i as f32), o + Vec3::new(-0.4, -l, -2.4)], &[1.5, 1.9, 1.6, 0.4], 3, "hair", hx(c));
    }
    // and in the other they lie as they were put in: with their faces up
    m.mat(0.0, 14.0, -34.2, 23.0, 8.0, 180.0, "masks", hx(0xE8C8A8));
    if let Some(q) = m.q.last_mut() {
        q.uv = q.uv.map(|v| Vec2::new(v.x, v.y * 0.5));
    }
}

fn back(m: &mut M, k: &Skin, d: &Dress) {
    // ---- a row of vertebrae, that goes on up into a neck and bends over
    let line = [[34.0, 37.0], [48.0, 40.0], [63.0, 40.0], [77.0, 37.0], [86.0, 31.0], [93.0, 22.0], [95.6, 8.0]].map(|[y, z]| Vec3::new(0.0, y, z));
    cord(m, &line, &[5.4, 5.2, 5.0, 4.8, 4.0, 3.6, 3.4], 6, "vertebrae", k.tint);
    for i in 0..7 {
        let x = i as f32 * 0.80 + 0.3;
        let (a, b) = (line[x as usize], line[(x as usize + 1).min(6)]);
        let (at, w) = (a.lerp(b, x.fract()), (b - a).normalize());
        let out = Vec3::X.cross(w).normalize();
        let big = 1.0 - 0.07 * i as f32;
        cord(m, &[at + out * 3.0 * big, at + out * 9.0 * big - w * 4.4 * big], &[2.6 * big, 0.3], 3, k.bone, k.tint.scale(0.92));
    }
    // ---- five pairs of ribs, that do not meet. She breathes
    m.quick(Motion::Breathe { by: 0.035, every: 6.4 }, [0.0, 62.0, 34.0], |m| {
        for i in 0..5 {
            let y = 48.0 + 7.6 * i as f32;
            let (w, z) = ([17.0, 21.0, 23.0, 22.6, 19.0][i], [8.0, 5.0, 4.0, 5.0, 7.0][i]);
            for q in LR {
                let pts = [(0.40, 36.0, 3.0), (1.0, 24.0, 0.8), (0.86, z + 3.4, -1.8), (0.42, z, -2.8)].map(|(x, z, up)| Vec3::new(q * w * x, y + up, z));
                cord(m, &pts, &[2.2, 2.6, 2.0, 0.5], 3, k.bone, k.tint.scale(0.90 + 0.03 * i as f32));
            }
        }
    });
    // ---- shoulders
    for q in LR {
        let a = side(SHOULDER, q);
        cord(m, &[Vec3::new(q * 4.0, 83.0, 33.0), Vec3::new(q * 13.0, 87.0, 28.0), a + Vec3::Y * 2.0], &[4.0, 3.4, 5.6], 5, k.bone, k.tint);
        cord(m, &[Vec3::new(q * 7.0, 78.0, 9.0), Vec3::new(q * 17.0, 82.6, 9.0), a + Vec3::new(-q * 2.0, 1.0, -4.0)], &[1.0, 1.4, 2.2], 4, k.bone, k.tint);
        m.lathe(a.into(), [q * 0.7, 0.9, -0.1], &[[0.1, 8.8], [6.0, 7.2], [9.6, 1.0]], 7, d.gown.0, d.gown.1);
    }
}

fn breast(m: &mut M, k: &Skin, d: &Dress, on: bool) {
    // ---- a comb of nerves, in glass; and behind that something that beats
    m.b(0.0, 47.0, 14.0, 21.0, 2.4, 6.0, d.trim.0);
    m.b(0.0, 75.0, 14.0, 19.0, 2.0, 5.4, d.trim.0);
    for i in 0..6 {
        let x = -8.0 + 3.2 * i as f32;
        let j = |n: i64| m.s.h(340 + i as i64 * 4 + n) - 0.5;
        let pts = [Vec3::new(x, 49.0, 14.0), Vec3::new(x + 1.2 * j(0), 57.0, 14.0 + j(1)), Vec3::new(x + 1.4 * j(2), 66.0, 14.0 - j(1)), Vec3::new(x, 75.4, 14.0)];
        cord(m, &pts, &[1.0, 0.5, 0.8, 0.4], 3, if on { "bio_sac" } else { "bio_vein" }, if on { hx(0xF0A070) } else { hx(0x907070) });
    }
    sheet(m, [3, 1], false, &[], "glass", hx(0xE8F0F0), |u, v| Vec3::new(10.4 - 20.8 * u, 49.4 + 25.6 * v, 11.0 - 1.8 * (u * PI).sin()));
    m.quick(Motion::Beat { by: 0.22 }, [0.0, 60.0, 24.0], |m| m.lathe([0.0, 60.0, 24.0], [0.2, 1.0, 0.0], &[[6.4, -4.0], [6.2, 4.0], [0.0, 9.0]], 6, if on { "bio_sac" } else { "bio_vein" }, hx(0xC07858)));
    for q in LR {
        // what goes from there to the hands
        cord(m, &[Vec3::new(q * 3.0, 53.0, 24.0), Vec3::new(q * 11.0, 48.0, 22.0), Vec3::new(q * 17.0, 60.0, 22.0), Vec3::new(q * 24.0, 77.0, 22.0)], &[2.0, 2.4, 2.0, 1.8], 4, "cable_red", W);
        m.quick(Motion::Beat { by: 0.45 }, [q * 14.0, 53.0, 22.0], |m| m.lathe([q * 14.0, 53.0, 22.0], [q * 0.45, 1.0, 0.0], &[[1.6, -4.0], [3.0, 0.0], [1.6, 4.0]], 5, "cable_red", hx(0xF0D0C8)));
    }
    // ---- a drum, with a pattern on it, and what reads that with its nails
    m.joint(DRUM, [0.0, 41.0, 3.0], |m| {
        m.round([-14.0, 41.0, 3.0], [14.0, 41.0, 3.0], 6.4, 6.4, 10, "stave", hx(0xF0E4C8));
        for q in LR {
            cord(m, &[Vec3::new(q * 13.0, 41.0, 3.0), Vec3::new(q * 14.8, 41.0, 3.0)], &[7.4], 8, d.trim.0, d.trim.1);
        }
        cord(m, &[Vec3::new(-18.4, 41.0, 3.0), Vec3::new(18.4, 41.0, 3.0)], &[1.2], 4, "brushed", W);
    });
    for q in LR {
        m.taper([q * 17.6, KNEES, 5.0], [q * 17.0, 43.0, 3.0], [3.0, 9.0], [2.4, 4.0], 0.0, k.joint, W);
    }
    m.b(0.0, KNEES, -7.6, 27.0, 1.2, 4.0, d.trim.0);
    sheet(m, [9, 1], false, &[[1, 0], [3, 0], [5, 0], [7, 0]], "brushed", OILED, |u, v| Vec3::new(12.6 - 25.2 * u, 33.6 + 3.4 * v, -8.6 + 5.0 * v));
    // a spool, on the end of the axle
    hub(m, SPOOL, Vec3::X, 1.5, 3.4, "ribbed", hx(0xF08848));
    // ---- a bar from one shoulder to the other
    cord(m, &[BAR - Vec3::X * 31.0, BAR + Vec3::X * 31.0], &[1.3], 6, "brushed", W);
    for q in LR {
        cord(m, &[Vec3::new(q * 32.4, BAR.y - 0.4, BAR.z - 0.6), Vec3::new(q * 32.6, 74.6, 2.0), Vec3::new(q * 27.0, 80.0, 14.0)], &[2.2, 1.7, 2.6], 5, d.trim.0, d.trim.1);
        hub(m, Vec3::new(q * 32.0, BAR.y, BAR.z), Vec3::X, 1.2, 2.3, d.trim.0, d.trim.1);
    }
    // ---- a wire like a necklace, and a window in brass that hangs on it
    let wire: Vec<Vec3> = (0..=4).map(|i| strung((i as f32 / 2.0 - 1.0) * 34.0)).collect();
    cord(m, &wire, &[0.35], 3, "brushed", OILED);
    let o = strung(0.0);
    for q in LR {
        m.b(q * 6.4, o.y - 10.2, o.z, 1.6, 11.2, 1.8, d.trim.0);
        m.b(0.0, o.y - 10.6 + if q > 0.0 { 11.0 } else { 0.0 }, o.z, 14.8, 1.3, 2.2, d.trim.0);
    }
}
/// Where the wire is, so far to the side of the second.
fn strung(x: f32) -> Vec3 {
    let k = (x / 34.0).powi(2);
    Vec3::new(x, 82.0 + 4.0 * k, -11.0 + 17.0 * k * k)
}

/// What there is in her lap, and what hangs beside her knee.
fn lap(m: &mut M, k: &Skin, d: &Dress) {
    // ---- glass eyes, in a tray, by colour. Some of the hollows are empty; what was in two of them is what she takes
    let tilt = Quat::from_rotation_x(-0.14);
    let at = |x: f32, y: f32, z: f32| TRAY + tilt * Vec3::new(x, y, z);
    m.taper(at(0.0, -1.2, 0.0).into(), at(0.0, 0.4, 0.0).into(), [20.0, 15.0], [20.0, 15.0], 0.0, "velvet", hx(0x6A2430));
    for q in LR {
        m.taper(at(q * 10.2, -1.6, 0.0).into(), at(q * 10.2, 1.3, 0.0).into(), [1.0, 16.4], [1.0, 16.4], 0.0, d.trim.0, d.trim.1);
        m.taper(at(0.0, -1.6, q * 7.7).into(), at(0.0, 1.3, q * 7.7).into(), [19.4, 1.0], [19.4, 1.0], 0.0, d.trim.0, d.trim.1);
    }
    for i in 0..15 {
        let (r, n) = (i / 5, i % 5);
        if matches!(i, 1 | 3 | 7 | 11 | 14) {
            continue;
        }
        let c = [0x3E78C0, 0x4E8A48, 0x74441E, 0x7C8890, 0xC08020][n];
        let o = at(-7.4 + 3.7 * n as f32, 0.6, -4.8 + 4.7 * r as f32);
        // (none of them looks quite where the others do)
        let w = (tilt * Vec3::new(0.7 * (m.s.h(420 + i as i64) - 0.5), 1.0, -0.5 + 0.7 * (m.s.h(450 + i as i64) - 0.5))).normalize();
        glass_eye(m, o + Vec3::Y * 0.4, w, 1.6, hx(c));
    }
    // ---- a stand for whatever is a skull later on. (She darns stockings over the same one)
    let o = PIECES[0].lies;
    cord(m, &[Vec3::new(o.x + 1.0, 30.0, o.z + 1.0), o - Vec3::Y * 1.0], &[2.4, 1.1], 5, k.bone, k.tint);
    m.lathe((o - Vec3::Y * 1.6).into(), [0.0, 1.0, 0.0], &[[2.6, 0.0], [3.6, 1.0], [0.0, 1.4]], 6, d.trim.0, d.trim.1);
    // ---- a rail with a row of faces on it
    let (a, b) = (Vec3::new(27.0, 33.4, -40.6), Vec3::new(70.0, 33.4, -29.0));
    cord(m, &[a, b], &[0.75], 4, d.trim.0, d.trim.1);
    held_out(m, a, b, 1.0, k);
    for (i, c) in [0xC89878u32, 0xE8D0C0, 0x7A5A48].into_iter().enumerate() {
        let o = a.lerp(b, 0.33 + 0.215 * i as f32) - Vec3::new(0.0, 10.6, -2.8);
        visage(m, o, Quat::from_rotation_y(-0.26 + 0.10 * (m.s.h(470 + i as i64) - 0.5)), 0.92, false, hx(c));
    }
    // ---- and a basket, for those that were no good
    let o = BIN;
    m.lathe(o.into(), [0.0, 1.0, 0.0], &[[0.1, 0.4], [6.0, 0.4], [8.2, 14.0], [7.4, 14.0], [5.6, 2.0]], 8, "wicker", hx(0xB09878));
    visage(m, o + Vec3::new(-1.0, 11.0, 5.0), turned(-76.0, 24.0, 10.0), 0.74, false, hx(0xC8A088));
    // ---- on the other side a rail for the cloth, and a cushion with needles in it
    let (a, b) = (Vec3::new(-27.0, 33.4, -40.6), Vec3::new(-58.0, 33.4, -32.0));
    cord(m, &[a, b], &[0.75], 4, d.trim.0, d.trim.1);
    held_out(m, a, b, -1.0, k);
    m.lathe([-25.0, 32.4, -15.0], [0.0, 1.0, 0.0], &[[3.4, 0.0], [4.8, 2.4], [0.0, 4.8]], 7, "velvet", hx(0x8A2A34));
    for (x, z) in [(-1.8f32, 0.6f32), (1.4, -1.0)] {
        cord(m, &[Vec3::new(-25.0 + x, 36.0, -15.0 + z), Vec3::new(-25.0 + x * 2.2, 41.0, -15.0 + z * 2.4)], &[0.3, 0.12], 3, "brushed", W);
    }
}
/// What a rail is held out by, from under the gown: a short one, and one from below.
fn held_out(m: &mut M, a: Vec3, b: Vec3, q: f32, k: &Skin) {
    let (o, e) = (a.lerp(b, 0.06), a.lerp(b, 0.86));
    cord(m, &[o, bell(q * 32.0, 0.62)], &[0.9, 1.3], 3, k.joint, W);
    cord(m, &[e, bell(q * 66.0, 0.30)], &[0.9, 1.6], 3, k.joint, W);
}
/// One of the eyes: glass, and nobody behind it.
fn glass_eye(m: &mut M, o: Vec3, w: Vec3, r: f32, iris: Rgb) {
    cord(m, &[o - w * r * 0.3, o + w * r * 0.6], &[r, r * 0.76], 6, "plastic", W);
    iris_of(m, o, w, r, iris);
}
fn iris_of(m: &mut M, o: Vec3, w: Vec3, r: f32, c: Rgb) {
    let x = w.any_orthonormal_vector();
    let z = x.cross(w);
    let at = |k: usize, r: f32, h: f32| { let (s, c) = ((k as f32 + 0.5) / 6.0 * TAU).sin_cos(); o + (x * c + z * s) * r + w * h };
    let half = |a: usize, r: f32, h: f32| ([at(a + 3, r, h), at(a + 2, r, h), at(a + 1, r, h), at(a, r, h)], 0.0);
    m.faces(o + w * r * 0.6, Vec3::splat(r * 0.5), Quat::IDENTITY, "plastic", c, [half(0, r * 0.76, r * 0.61), half(3, r * 0.76, r * 0.61)]);
    m.faces(o + w * r * 0.7, Vec3::splat(r * 0.3), Quat::IDENTITY, "cast_black", hx(0x18181C), [([5, 3, 2, 0].map(|k| at(k, r * 0.36, r * 0.65)), 0.0)]);
}
/// Half a mouth. `o` is where it hangs, at the ears.
fn jaw(m: &mut M, o: Vec3, turn: Quat, big: f32) {
    let at = |x: f32, y: f32, z: f32| o + turn * (Vec3::new(x, y, z) * big);
    let c = hx(0xE8DCC4);
    cord(m, &[at(4.6, 0.4, 0.4), at(4.3, -2.6, -1.0), at(2.4, -3.4, -5.0), at(-2.4, -3.4, -5.0), at(-4.3, -2.6, -1.0), at(-4.6, 0.4, 0.4)], &[0.7, 1.3, 1.1, 1.1, 1.3, 0.7], 3, "bio_bone", c);
    let row = |u: f32, v: f32| { let a = (u - 0.5) * 2.5; at(-3.5 * a.sin(), -2.7 + 2.5 * v, -1.3 - 3.9 * a.cos()) };
    let from = m.q.len();
    sheet(m, [3, 1], true, &[], "bio_teeth", W, row);
    // (only the lower row of what is painted there: eight of them)
    for (n, q) in m.q[from..].iter_mut().enumerate() {
        let (a, b) = ((n / 2) as f32 / 3.0, (n / 2 + 1) as f32 / 3.0);
        let u = [[a, 0.56], [a, 0.95], [b, 0.95], [b, 0.56]].map(Vec2::from);
        q.uv = if n % 2 == 0 { u } else { [u[3], u[2], u[1], u[0]] };
    }
}
/// Nobody's face, as thin as it is: two holes in it, and a mouth. `at` is where the end of the neck would be, and it looks to the front.
fn visage(m: &mut M, at: Vec3, turn: Quat, big: f32, both: bool, c: Rgb) {
    const X: [f32; 6] = [1.0, 0.60, 0.17, -0.17, -0.60, -1.0];
    // (how high, how wide, how far out in the middle, and at the edge)
    const ROW: [[f32; 4]; 7] = [[0.6, 2.3, 5.0, 4.2], [2.2, 4.0, 5.9, 3.6], [4.4, 5.1, 6.1, 2.6], [6.0, 5.5, 5.8, 2.0], [7.9, 5.5, 5.9, 1.8], [10.0, 5.0, 5.4, 1.4], [11.8, 3.8, 3.8, 0.8]];
    let on = |x: f32, y: f32, z: f32| at + turn * (Vec3::new(x, y, -z) * big);
    let f = |u: f32, v: f32| {
        let (i, j) = ((u * 5.0).round() as usize, (v * 6.0).round() as usize);
        let [y, w, mid, edge] = ROW[j];
        let out = X[i].abs();
        let nose = if out < 0.2 { [0.0, 0.1, 1.4, 0.5, 0.1, 0.0, 0.0][j] } else { 0.0 };
        let hollow = if out > 0.5 && out < 0.7 && (3..5).contains(&j) { 0.4 } else { 0.0 };
        on(X[i] * w, y, mid + (edge - mid) * out.powi(3) + nose - hollow)
    };
    sheet(m, [5, 6], both, &[[1, 3], [3, 3]], "wax", c, f);
    m.faces(on(0.0, 3.0, 6.1), Vec3::splat(1.0), Quat::IDENTITY, "wax", c.scale(0.42), [([on(1.7, 3.2, 5.98), on(1.3, 2.7, 6.06), on(-1.3, 2.7, 6.06), on(-1.7, 3.2, 5.98)], 0.0)]);
}

/// A great arm; and on the end of it, for the first of them, a hand behind the head, and for the second, a lap.
fn great(m: &mut M, i: usize, q: f32, k: &Skin, d: &Dress, on: bool) {
    let (a, b, c) = (side(SHOULDER, q), side(ELBOW, q), side(WRIST, q));
    let [s, e, w] = GREAT[i];
    let bend = (b - a).cross(c - b).normalize();
    m.joint(s, a.into(), |m| {
        m.lathe(a.into(), bend.into(), &[[7.0, 0.0], [0.0, 6.8]], 6, k.joint, W);
        cord(m, &[a, a.lerp(b, 0.5), a.lerp(b, 0.9), b], &[4.2, 2.8, 4.6, 3.2], 5, k.bone, k.tint);
        // a sleeve, in four pieces that lie over one another
        let (along, up) = ((b - a).normalize(), bend * bend.y.signum());
        let out = along.cross(up).normalize();
        for n in 0..4 {
            let (from, r) = (0.10 + 0.19 * n as f32, 8.6 - 0.5 * n as f32);
            sheet(m, [5, 1], true, &[], d.gown.0, d.gown.1.scale(0.92 + 0.05 * n as f32), |u, v| {
                let (s, c) = ((u - 0.5) * 3.7 * q).sin_cos();
                a.lerp(b, from + 0.26 * (1.0 - v)) + (up * c + out * s) * (r + 2.4 * (1.0 - v)) - up * 2.0
            });
        }
        m.joint(e, b.into(), |m| {
            hub(m, b, bend, 4.2, 4.4, k.joint, W);
            hub(m, b, bend, 4.9, 1.9, d.trim.0, d.trim.1);
            bone(m, b, c, 3.6, 5, k.bone, k.tint.scale(1.04));
            cord(m, &[b - Vec3::Y * 3.4, b.lerp(c, 0.5) - Vec3::Y * 4.8, c - Vec3::Y * 1.6], &[1.3], 4, "cable_red", W);
            m.joint(w, c.into(), |m| {
                hub(m, c, Vec3::Y, 2.6, 2.9, k.joint, W);
                collar(m, SEAT[i], d, on);
                if i == 0 { clasp(m, k, d) } else { nest(m, k) }
                // a needle, that lies back until it is wanted
                let at = |y: f32, z: f32| SEAT[i] + Vec3::new(0.0, y, z);
                m.joint(PROBE[i], at(5.2, 14.0).into(), |m| cord(m, &[at(6.0, 19.0), at(5.6, 15.4), at(5.4, 13.0), at(5.0, 7.8)], &[1.3, 1.1, 0.5, 0.08], 4, "brushed", W));
            });
        });
    });
}
/// What a neck goes into.
fn collar(m: &mut M, o: Vec3, d: &Dress, on: bool) {
    m.lathe(o.into(), [0.0, 1.0, 0.0], &[[2.2, -3.4], [4.7, -2.4], [4.9, -0.4], [2.6, -0.1]], 8, d.trim.0, d.trim.1);
    m.mat(o.x, o.y - 0.16, o.z, 4.6, 4.6, 0.0, "copper", W);
    if on {
        m.glow(o.x, o.y - 2.2, o.z - 4.7, 1.6, 0.8, 0.5, "lamp_white", d.line.unwrap_or(d.light));
    }
}
fn clasp(m: &mut M, k: &Skin, d: &Dress) {
    let o = SEAT[0];
    let at = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z);
    // under the neck; and the palm of it, behind
    cord(m, &[at(-1.0, 4.0, 13.0), at(0.0, -1.0, 11.0), at(0.0, -4.0, 6.0), at(0.0, -3.2, 0.0)], &[2.4, 2.2, 1.9, 2.0], 5, k.bone, k.tint);
    m.taper(at(-0.6, 4.0, 13.0).into(), at(0.0, 11.0, 9.6).into(), [6.0, 3.0], [10.0, 2.4], 0.0, k.bone, k.tint);
    // three fingers up the back of the skull
    for x in [-3.6f32, 0.0, 3.6] {
        let r = 1.0 - 0.06 * x.abs();
        cord(m, &[at(x, 10.0, 10.0), at(x * 1.3, 15.4, 8.8), at(x * 1.35, 18.0 * r, 4.4), at(x * 1.2, 17.6 * r, 0.4)], &[1.4, 1.3, 1.0, 0.2], 4, k.bone, k.tint.scale(1.05));
    }
    // and one round each side, with a cushion on the end of it
    for (id, q) in PAD.into_iter().zip(LR) {
        m.joint(id, at(q * 5.4, 9.0, 10.0).into(), |m| {
            cord(m, &[at(q * 4.6, 9.0, 10.4), at(q * 9.0, 9.6, 8.4), at(q * 10.4, 9.4, 3.4), at(q * 8.4, 8.8, -1.2)], &[1.5, 1.4, 1.2, 0.8], 5, k.bone, k.tint.scale(1.05));
            m.r(o.x + q * 7.4, o.y + 8.6, o.z - 1.2, 1.8, 4.4, 3.6, [0.0; 3], "leather", d.pad);
        });
    }
}
/// Five leaves of an umbrella with four ribs to each, and a socket in the middle.
fn nest(m: &mut M, k: &Skin) {
    let o = SEAT[1];
    let at = |x: f32, y: f32, z: f32| o + Vec3::new(x, y, z);
    cord(m, &[at(1.0, 4.0, 13.0), at(0.6, -3.0, 12.0), at(0.0, -7.0, 6.0), at(0.0, -6.0, 0.0)], &[2.4, 2.2, 2.0, 2.4], 5, k.bone, k.tint);
    m.lathe(o.into(), [0.0, 1.0, 0.0], &[[4.4, -7.4], [9.0, -3.0], [4.0, -2.8]], 8, k.joint, W);
    for i in 0..5u8 {
        let a = leaf(i);
        let hinge = at(0.0, -2.4, 0.0) + round(a) * 8.6;
        m.joint(LEAF + i, hinge.into(), |m| {
            let rib = |b: f32, i: usize| { let (r, y) = [(8.6, -2.6), (10.6, 4.0), (10.0, 11.4), (0.9, 18.6)][i]; at(0.0, y, 0.0) + round(a + b) * r };
            for n in 0..4 {
                let b = -27.0 + 18.0 * n as f32;
                cord(m, &[rib(b, 0), rib(b, 1), rib(b, 2), rib(b, 3)], &[0.85, 0.75, 0.6, 0.12], 3, k.bone, k.tint);
            }
            // (between them it has its cloth, but not as far as the fingers)
            sheet(m, [3, 2], true, &[], "bio_membrane", hx(0xD8B8A0), |u, v| rib(27.0 - 54.0 * u, (v * 2.0).round() as usize));
        });
    }
}
/// So many degrees round from the front is the middle of one of the leaves.
fn leaf(i: u8) -> f32 {
    36.0 + 72.0 * i as f32
}

/// One of the two that do the work. It is drawn with the fingers to the front, and the palm down.
fn small(m: &mut M, i: usize, q: f32, k: &Skin, d: &Dress) {
    let (a, b, c) = (side(BREAST, q), side(CROOK, q), side(PALM, q));
    let [s, e, w, fingers, thumb] = SMALL[i];
    let bend = (b - a).cross(c - b).normalize();
    m.joint(s, a.into(), |m| {
        cord(m, &[a - bend * 2.2, a + bend * 2.2], &[2.3], 6, k.joint, W);
        bone(m, a, b, 1.7, 4, k.bone, k.tint);
        m.joint(e, b.into(), |m| {
            hub(m, b, bend, 1.9, 1.7, d.trim.0, d.trim.1);
            bone(m, b, c, 1.35, 4, k.bone, k.tint);
            m.joint(w, c.into(), |m| {
                let at = |x: f32, y: f32, z: f32| c + Vec3::new(x * -q, y, -z);
                // (a cuff; and these two have a skin, like the faces)
                cord(m, &[at(0.0, 0.0, -2.0), at(0.0, 0.0, 1.0)], &[1.3, 2.0], 5, d.cap.0, d.cap.1);
                m.taper(at(0.0, 0.0, 0.4).into(), at(0.0, -0.2, 5.6).into(), [2.6, 1.7], [4.8, 1.4], 0.0, "wax", SKIN);
                m.joint(fingers, at(0.0, -0.2, 5.2).into(), |m| {
                    for x in [-1.6f32, 0.0, 1.6] {
                        let l = 1.0 - 0.09 * x.abs();
                        cord(m, &[at(x, -0.2, 5.0), at(x * 1.12, 0.1, 5.0 + 3.0 * l), at(x * 1.05, -1.0, 5.0 + 5.8 * l)], &[1.0, 0.86, 0.3], 4, "wax", SKIN.scale(1.04));
                    }
                });
                m.joint(thumb, at(1.6, -0.4, 2.4).into(), |m| cord(m, &[at(1.4, -0.3, 2.0), at(3.3, -1.1, 4.4), at(2.4, -1.9, 7.2)], &[1.1, 0.95, 0.3], 4, "wax", SKIN.scale(1.04)));
            });
        });
    });
}

/// It goes to and fro on the bar: three lenses in a row, and in front of them two needles.
fn callipers(m: &mut M, k: &Skin, d: &Dress, on: bool) {
    let o = BAR;
    m.joint(CAR, o.into(), |m| {
        m.b(o.x, o.y - 2.0, o.z, 5.6, 4.4, 5.0, k.joint);
        m.lathe(SOCKET.into(), [0.0, 0.4, -1.0], &[[2.0, -3.0], [2.7, 0.0], [1.4, 1.8]], 6, d.trim.0, d.trim.1);
        m.joint(STEM, SOCKET.into(), |m| {
            let at = |x: f32, y: f32, z: f32| SOCKET + Vec3::new(x, y, -z);
            cord(m, &[at(0.0, 0.0, -10.0), at(0.0, 0.0, 8.0)], &[0.8], 4, "brushed", W);
            m.taper(at(0.0, 0.0, 7.0).into(), at(0.0, 0.0, 9.0).into(), [11.0, 2.4], [12.0, 2.8], 0.0, k.plate, k.coat);
            for x in [-1.0f32, 0.0, 1.0] {
                let r = 2.5 - 0.7 * x.abs();
                cord(m, &[at(x * 4.6, 0.0, 8.6), at(x * 4.6, 0.0, 11.0)], &[r, r * 1.08], 6, d.trim.0, d.trim.1);
                let c = at(x * 4.6, -r, 10.6);
                m.pic(c.x, c.y, c.z, r * 2.0, r * 2.0, [0.0; 3], "lens", W);
            }
            if on {
                m.glow(SOCKET.x, SOCKET.y + 2.6, SOCKET.z - 9.4, 4.0, 0.9, 0.8, "lamp_white", d.line.unwrap_or(d.light));
            }
            for (id, q) in POINT.into_iter().zip(LR) {
                m.joint(id, at(q * 6.6, 0.0, 9.0).into(), |m| cord(m, &[at(q * 6.6, 0.0, 8.0), at(q * 7.6, 0.0, 13.0), at(q * 6.0, 0.0, 20.0)], &[0.9, 0.6, 0.08], 4, "brushed", W));
            }
        });
    });
}

/// Her face, if that is what it is: a lamp, and over that a cap with two wings, that come down before it when there is to be less light.
fn lamp(m: &mut M, k: &Skin, d: &Dress, on: bool) {
    let o = LAMP;
    m.joint(FACE, o.into(), |m| {
        // a hood, higher than it is wide: how large it is there, and how far along the way it looks
        const RING: [[f32; 2]; 6] = [[0.30, -5.6], [0.92, -1.6], [1.06, 7.0], [1.0, 9.4], [0.86, 8.4], [0.80, 4.4]];
        let oval = |u: f32, [r, z]: [f32; 2]| { let (s, c) = (u * TAU).sin_cos(); o + Vec3::new(-s * 8.4 * r, c * 11.0 * r - 0.5 * z * (1.0 - r), -z) };
        sheet(m, [10, 3], false, &[], d.gown.0, d.gown.1, |u, v| oval(-u, RING[(v * 3.0).round() as usize]));
        sheet(m, [10, 2], false, &[], k.joint, W, |u, v| oval(-u, RING[3 + (v * 2.0).round() as usize]));
        // nothing is in there but the light
        let from = m.q.len();
        m.glow = on;
        for (n, (a, b)) in [(0.82f32, 0.52f32), (0.52, 0.0)].into_iter().enumerate() {
            let c = if on { d.light.scale([0.62, 1.0][n]) } else { hx(0x6A6860) };
            sheet(m, [10, 1], false, &[], if on { "lamp_white" } else { "plastic" }, c, |u, v| oval(-u, if v < 0.5 { [a, 4.6 - 1.2 * n as f32] } else { [b, 3.4 - 1.2 * n as f32] }));
        }
        m.glow = false;
        even(m, from);
        for (id, q) in WING.into_iter().zip(LR) {
            let h = o + Vec3::new(q * 0.2, 11.4, -8.2);
            m.joint(id, h.into(), |m| {
                // out over the brow, up like the wing of a gull, and down again at the end; and the edge of it is folded over in front
                const OUT: [[f32; 4]; 5] = [[-0.4, 0.0, 12.0, 5.4], [9.0, 3.4, 13.0, 7.4], [19.0, 7.4, 12.0, 7.0], [28.0, 8.0, 8.0, 4.6], [35.0, 3.2, 1.6, 0.8]];
                let wing = |u: f32, v: f32| {
                    let [x, y, deep, lip] = OUT[(u * 4.0).round() as usize];
                    let bow = (u * PI).sin();
                    h + match (v * 2.0).round() as usize { 0 => Vec3::new(q * (x - 1.4 * bow), y - lip, -1.0 - 2.6 * bow), 1 => Vec3::new(q * x, y, -2.2 - 3.0 * bow), _ => Vec3::new(q * (x - 1.0 * bow), y + 1.2, deep - 1.0) }
                };
                sheet(m, [4, 2], true, &[], d.cap.0, d.cap.1, |u, v| if q > 0.0 { wing(1.0 - u, v) } else { wing(u, v) });
            });
        }
        // the band of it, round the brow and down both sides
        let band: Vec<Vec3> = [0.36f32, 0.22, 0.10, -0.10, -0.22, -0.36].map(|u| oval(u, [1.10, 7.6])).to_vec();
        cord(m, &band, &[0.7, 1.5, 1.9, 1.9, 1.5, 0.7], 3, d.cap.0, d.cap.1);
    });
}

/// What the second is made of, each piece where it lies.
fn second(m: &mut M, k: &Skin, d: &Dress) {
    // ---- a skull, that is only ribs, and two hoops
    let o = PIECES[0].lies;
    let at = |a: f32, r: f32, y: f32| o + round(a) * r + Vec3::Y * y;
    m.joint(CAGE, o.into(), |m| {
        cord(m, &[o - Vec3::Y * 0.2, o + Vec3::Y * 2.6], &[2.2, 2.9], 6, d.trim.0, d.trim.1);
        for i in 0..6 {
            let a = 30.0 + i as f32 * 60.0;
            cord(m, &[at(a, 2.4, 2.2), at(a, 4.9, 5.4), at(a, 5.0, 9.2), at(a, 0.4, 12.4)], &[0.6, 0.6, 0.55, 0.5], 3, k.bone, k.tint.scale(1.06));
        }
        for (y, r) in [(5.2f32, 4.9f32), (9.0, 5.2)] {
            m.lathe(o.into(), [0.0, 1.0, 0.0], &[[r, y - 0.4], [r, y + 0.4]], 6, "copper", W);
        }
    });
    // ---- wire. It is laid round that from below, and there is none of it yet
    m.joint(COIL, (o + Vec3::Y * 3.0).into(), |m| {
        const LAID: [[f32; 2]; 5] = [[3.6, 0.0], [5.3, 2.4], [5.5, 6.0], [3.8, 8.6], [0.6, 9.6]];
        m.lathe((o + Vec3::Y * 3.0).into(), [0.0, 1.0, 0.0], &LAID, 8, "ribbed", hx(0xF08C50));
    });
    m.joint(WIRE, SPOOL.into(), |m| cord(m, &[SPOOL, SPOOL + Vec3::Y * 10.0], &[0.22], 3, "copper", hx(0xFFC090)));
    // ---- two eyes. (Behind, each of them has another colour)
    for (n, id) in BALL.into_iter().enumerate() {
        let o = PIECES[1 + n].lies;
        m.joint(id, o.into(), |m| {
            cord(m, &[o + Vec3::Z * 1.0, o, o - Vec3::Z * 1.2], &[1.1, 1.6, 1.1], 5, "plastic", W);
            iris_of(m, o, Vec3::NEG_Z, 1.62, hx(0x507848));
            iris_of(m, o, Vec3::Z, 1.45, hx([0x8A5A90, 0x6A4020][n]));
        });
    }
    let o = PIECES[3].lies;
    m.joint(JAW, o.into(), |m| jaw(m, o, Quat::IDENTITY, 1.0));
    let o = PIECES[4].lies;
    m.joint(VISAGE, o.into(), |m| visage(m, o, Quat::IDENTITY, 0.98, true, SKIN));
    // ---- hair, and what holds it together. It lies there flat
    let o = PIECES[5].lies;
    m.joint(HAIR, o.into(), |m| {
        let c = hx(0x5A3828);
        let cap = |u: f32, v: f32| {
            let (s, c) = (u * TAU).sin_cos();
            let (r, y) = [(6.4, 9.0), (6.2, 12.4), (0.0, 14.6)][(v * 2.0).round() as usize];
            o + Vec3::new(s * r, y + if v < 0.2 && c > 0.3 { 2.6 } else if v < 0.2 && c < -0.3 { -3.6 } else { 0.0 }, -c * r)
        };
        sheet(m, [9, 2], false, &[], "hair", c, |u, v| cap(-u, v));
        for (x, z, l) in [(-6.0f32, -1.4f32, 7.0f32), (6.0, -1.4, 7.6), (-3.8, 5.2, 10.4), (3.8, 5.2, 9.6)] {
            let a = o + Vec3::new(x, 11.0, z);
            cord(m, &[a, a + Vec3::new(x * 0.10, -l * 0.5, z * 0.08), a + Vec3::new(x * 0.02, -l, 0.0)], &[1.7, 1.5, 0.2], 3, "hair", c.scale(0.9));
        }
    });
}
/// Two pictures in brass, that somebody remembers; a cloth; and what whoever works there has left.
fn keepsakes(m: &mut M, k: &Skin, d: &Dress) {
    let of = if k.kuro { [["screen_crane", "art_face"], ["scroll_ink", "art_abstract"]] } else { [["art_land", "art_face"], ["art_sea", "sampler"]] };
    for (n, id) in SLIDE.into_iter().enumerate() {
        let o = kept(n);
        m.joint(id, o.into(), |m| {
            m.b(o.x, o.y - 4.4, o.z, 9.6, 8.8, 0.6, d.trim.0);
            m.pic(o.x, o.y - 3.6, o.z - 0.36, 8.0, 7.2, [0.0; 3], of[n][0], W);
            m.pic(o.x, o.y - 3.6, o.z + 0.36, 8.0, 7.2, [0.0, 180.0, 0.0], of[n][1], W);
        });
    }
    let o = HUNG;
    m.joint(CLOTH, o.into(), |m| sheet(m, [3, 2], true, &[], "cloth", hx(0xE8E0D0), |u, v| {
        let (i, j) = ((u * 3.0).round(), (v * 2.0).round());
        o + Vec3::new(4.0 - 8.0 * u, [-10.0, -4.6, 0.2][j as usize], [0.6, -0.7, 0.5, -0.5][i as usize] * (2.0 - j) * 0.7 - 1.0)
    }));
    // whose is whose. It says the same on both
    for q in LR {
        let o = bell(q * 26.0, 0.52);
        m.pic(o.x, o.y - 2.0, o.z - 4.6, 7.0, 4.6, [9.0, -q * 14.0, 0.0], "label", hx(0xE0D4B8));
    }
}
/// Where a picture is that nobody looks at: in the window, the one behind the other.
fn kept(n: usize) -> Vec3 {
    strung(0.0) + Vec3::new(0.0, -4.8, 0.3 + 1.0 * n as f32)
}
/// And the cloth.
const HUNG: Vec3 = Vec3::new(-38.0, 33.6, -39.0);

// ---------------------------------------------------------------------------------------- where the two are

/// How one of them is held: where the end of the neck is, which way they look (degrees, towards the side of the first), how far up, and how far over to one side.
#[derive(Clone, Copy)]
struct Lie {
    at: Vec3,
    yaw: f32,
    up: f32,
    lean: f32,
}
impl Lie {
    const fn new(at: [f32; 3], yaw: f32, up: f32) -> Lie {
        Lie { at: Vec3::new(at[0], at[1], at[2]), yaw, up, lean: 0.0 }
    }
    fn turn(&self) -> Quat {
        turned(self.up, self.yaw, self.lean)
    }
    /// Where something is of theirs, said from the end of the neck.
    fn on(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.at + self.turn() * Vec3::new(x, y, z)
    }
    fn to(self, o: Lie, k: f32) -> Lie {
        let f = |a: f32, b: f32| a + (b - a) * k;
        Lie { at: self.at.lerp(o.at, k), yaw: f(self.yaw, o.yaw), up: f(self.up, o.up), lean: f(self.lean, o.lean) }
    }
    fn plus(self, x: f32, y: f32, z: f32, yaw: f32, up: f32, lean: f32) -> Lie {
        Lie { at: self.at + Vec3::new(x, y, z), yaw: self.yaw + yaw, up: self.up + up, lean: self.lean + lean }
    }
}
/// Which way somebody has to look, from there, to see that.
fn yaw_to(at: Vec3, e: Vec3) -> f32 {
    (at.x - e.x).atan2(at.z - e.z).to_degrees()
}
/// How near whoever looks on has come: 0 .. 1 at arm's length.
fn near(c: &Cue) -> f32 {
    c.eye.map_or(0.0, |e| 1.0 - ease(((e.x.hypot(e.z) - 90.0) / 80.0).clamp(0.0, 1.0)))
}
fn you(c: &Cue) -> Vec3 {
    c.eye.unwrap_or(Vec3::new(0.0, 52.0, -140.0))
}
/// While she is at it: the first has to see it, and the second is where she can get at it.
const WATCH: Lie = Lie::new([-39.0, 48.5, -4.0], -60.0, 0.0);
const WORK: Lie = Lie::new([35.0, 47.5, -8.0], 40.0, 2.0);
/// The second, when it is being given somebody's hands: higher up, for there have to be hands under it.
const HANDED: Lie = Lie::new([31.0, 57.0, -12.0], 13.0, -4.0);
/// And both of them, looking at the window.
const SEEING: [Lie; 2] = [Lie::new([-38.0, 46.5, -7.0], -46.0, 13.0), Lie::new([38.0, 46.5, -7.0], 46.0, 13.0)];

/// Nobody has asked for anything. She rocks them. Whoever comes is looked at; and if there is nobody in one of her hands, it is held out to him.
fn rest(c: &Cue) -> [Lie; 2] {
    let (near, you) = (near(c), you(c));
    [0usize, 1].map(|i| {
        let (q, s, o) = (LR[i], c.seats[i], c.seats[1 - i]);
        let l = Lie { at: SEAT[i], yaw: 0.0, up: 0.0, lean: 0.0 };
        let there = yaw_to(l.at, you).clamp(-60.0, 60.0);
        if !s.here {
            let slack = c.sway(0.07, 0.3 * i as f32);
            return l.plus(-q * 2.0 * near, -2.6 + slack, -5.0 * near, q * 16.0 * (1.0 - near) + 0.6 * there * near, -7.0 - 9.0 * near + 2.0 * slack, 3.0 * c.sway(0.05, 0.2));
        }
        // (when they speak she stops)
        let much = (1.0 + 2.0 * s.fear) * (1.0 - 0.7 * c.voice.min(1.0)) * (0.5 + 0.5 * s.awake);
        let rock = c.sway(0.14, 0.5 * i as f32);
        let to = q * if o.here { 52.0 } else { 40.0 } + 9.0 * c.sway(0.027, 0.3 * i as f32);
        let yaw = to + (there - to) * near * (0.72 - 0.3 * o.voice.min(1.0));
        l.plus(0.0, 0.5 * c.sway(0.28, 0.5 * i as f32), 0.0, yaw, 1.4 * rock - 5.0 * (1.0 - s.awake), 1.7 * rock * much)
    })
}
/// How large the head is of whoever was there first, against one that is like most.
fn big(c: &Cue) -> [f32; 2] {
    let [h, w] = c.load.map_or([12.6, 11.0], |l| l.head);
    [(w / 11.0).clamp(0.8, 1.5), (h / 12.6).clamp(0.8, 1.6)]
}
/// Forehead to forehead, or nearly; and cheek to cheek, looking at whoever stands there.
fn close(c: &Cue) -> [Lie; 2] {
    let x = 5.9 * big(c)[0] + 2.4;
    LR.map(|q| Lie { at: Vec3::new(q * x, 51.0, -18.0), yaw: q * 90.0, up: 0.0, lean: 0.0 })
}
fn shown(c: &Cue) -> [Lie; 2] {
    let x = 5.5 * big(c)[0] + 3.2;
    LR.map(|q| { let at = Vec3::new(q * x, 51.5, -21.0); Lie { at, yaw: yaw_to(at, you(c)).clamp(-50.0, 50.0) - q * 5.0, up: 0.0, lean: q * 5.0 } })
}

/// Where both of them are from one moment to the next.
fn two(c: &Cue) -> [Lie; 2] {
    let b = c.beat;
    let r = rest(c);
    let afraid = c.load.map_or(0.0, |l| if l.awake { l.fear } else { 0.0 });
    let breath = |i: usize| 0.4 * c.sway(0.155, 0.4 * i as f32);
    // (it shrinks from that, and is brought back)
    let shy = |k: f32| WATCH.plus(-3.0 * k, breath(0) + 0.6 * k, 2.0 * k, 26.0 * k * afraid, 5.0 * k, -4.0 * k);
    let (watch, work) = (WATCH.plus(0.0, breath(0), 0.0, 0.0, 0.0, 0.0), WORK.plus(0.0, breath(1), 0.0, 0.0, 0.0, 0.0));
    // whatever the one does with its head when it is good at something, the other does as well from now on
    let habit = 15.0 * (c.die(9) - 0.5) + if c.die(9) < 0.5 { -5.0 } else { 5.0 };
    let nod = |k: f32| 2.4 * (c.since() * 5.2).sin() * k;
    let handed = HANDED.plus(0.0, breath(1), 0.0, 0.0, 0.0, 0.0);
    let seeing = [SEEING[0].plus(0.0, breath(0), 0.0, 0.0, 0.0, 0.0), SEEING[1].plus(0.0, breath(1), 0.0, 0.0, 0.0, 0.0)];
    match b.what {
        LOOK => {
            // up to the lamp first, and turned to both sides
            let look = c.over(0.12, 0.42, 0.62, 0.94);
            let l = r[0].to(watch, c.from(0.05, 0.9)).plus(9.0 * look, 5.0 * look, -9.0 * look, 0.0, 9.0 * look, 0.0);
            [Lie { yaw: l.yaw + 24.0 * look * (c.k * TAU * 1.5).sin(), ..l }, r[1].to(work, c.from(0.1, 0.9))]
        }
        HUSH => { let k = c.over(0.02, 0.30, 0.74, 0.98); [watch.plus(8.0 * k, 1.6 * k, -2.0 * k, 12.0 * k, -8.0 * k, -9.0 * k + 2.0 * k * (c.since() * 2.2).sin()), work] }
        LAY => [shy(c.over(0.62, 0.72, 0.80, 0.98)), work],
        SPOIL => [shy(c.over(0.24, 0.36, 0.60, 0.92)), work],
        CHIN => [shy(0.5 * c.over(0.66, 0.72, 0.84, 1.0)), work],
        GAUGE | OPEN | STAND | WIND | EYE | SWAP | PRESS | COMB => [watch, work],
        SHUT => { let k = c.from(0.3, 0.9); [shy(0.6 * c.over(0.55, 0.64, 0.8, 1.0)), work.plus(0.0, 3.0 * k, 0.0, -14.0 * k, -12.0 * k, 0.0)] }
        BLOOM => [watch, work.plus(0.0, 3.0, 0.0, -14.0, -12.0, 0.0)],
        WAKE => {
            let k = c.from(0.52, 0.80);
            let start = hump(((c.k - 0.52) / 0.16).clamp(0.0, 1.0));
            [shy(0.8 * c.over(0.54, 0.60, 0.74, 0.96)), work.plus(0.0, 3.0 - 3.0 * k + 0.8 * start, 0.0, -14.0 + 14.0 * k, -12.0 + 12.0 * k + 5.0 * start, 0.0)]
        }
        MEET => {
            // first in front of her, and then nearer, and then nearer than anybody would like
            let n = close(c);
            let k = [c.from(0.0, 0.56), c.from(0.06, 0.60)];
            let gap = 7.0 * (1.0 - c.from(0.62, 0.92));
            [watch.to(n[0], k[0]).plus(-gap * k[0], 3.0 * hump(k[0]), 0.0, 0.0, 0.0, 0.0), work.to(n[1], k[1]).plus(gap * k[1], 3.0 * hump(k[1]), 0.0, 0.0, 0.0, 0.0)]
        }
        PAIR => {
            // (what the one does with its head the other does. There is no saying which of them began)
            let n = close(c);
            let on = c.over(0.0, 0.2, 0.8, 1.0);
            let tilt = 9.0 * (c.since() * 1.3 + c.die(4) * 6.0).sin() * on;
            // (and both are turned about, so that she can see the one, and then the other)
            let round = 34.0 * (c.k * TAU).sin() * if c.die(8) < 0.5 { 1.0 } else { -1.0 };
            let mid = (n[0].at + n[1].at) * 0.5;
            [0, 1].map(|i| {
                let l = n[i].plus(LR[i] * 1.6 * hump(c.k), breath(0), 0.0, round, 0.0, -LR[i] * tilt);
                Lie { at: mid + Quat::from_rotation_y(round.to_radians()) * (l.at - mid), ..l }
            })
        }
        SHOW => {
            let (n, s) = (close(c), shown(c));
            let k = c.from(0.04, 0.46);
            [0, 1].map(|i| n[i].to(s[i], k).plus(LR[i] * 5.0 * hump(k), breath(0), 0.0, 0.0, 3.0 * c.over(0.5, 0.62, 0.7, 0.84), 0.0))
        }
        REST => {
            let from = match b.arg & 3 { 1 => shown(c), 2 => [watch, handed], 3 => seeing, _ => [watch, work] };
            let k = c.from(0.05, 0.92);
            [0, 1].map(|i| from[i].to(r[i], k).plus(0.0, 2.0 * hump(k), 0.0, 0.0, 0.0, 0.0))
        }
        PRICK => { let k = c.from(0.0, 0.5); let hurt = c.over(0.60, 0.64, 0.68, 0.9); [r[0].to(watch, k).plus(0.0, 0.6 * hurt, -1.4 * hurt, 0.0, 7.0 * hurt, 0.0), r[1].to(handed, k).plus(0.0, 0.6 * hurt, -1.4 * hurt, 0.0, 7.0 * hurt, 0.0)] }
        RISE => [watch.plus(0.0, 0.0, 0.0, 0.0, 0.0, habit * c.from(0.2, 0.8)), handed.plus(0.0, 0.0, 0.0, 0.0, -9.0 * c.over(0.3, 0.5, 0.85, 1.0), 0.0)],
        // (it takes the second a moment to hold it like that)
        TRADE => { let late = if b.arg & 8 > 0 { c.from(0.42, 0.66) } else { 1.0 }; [watch.plus(0.0, 0.0, 0.0, 0.0, nod(1.0), habit), handed.plus(0.0, 0.0, 0.0, 0.0, -6.0 + nod(late), habit * late)] }
        SLIP => { let k = c.over(0.05, 0.2, 0.7, 1.0); [watch.plus(0.0, 0.0, 0.0, 0.0, 6.0 * k, habit), handed.plus(0.0, 0.0, 0.0, -10.0 * k, -10.0 * k, habit)] }
        KNOW => { let k = c.from(0.1, 0.5); [watch.plus(0.0, 0.0, 0.0, 0.0, 0.0, habit * (1.0 - c.from(0.6, 0.95))), handed.plus(0.0, 0.0, 0.0, 0.0, -14.0 * k * (1.0 - c.from(0.72, 0.95)), habit * (1.0 - c.from(0.7, 0.95)))] }
        DIM => { let k = c.from(0.05, 0.85); [r[0].to(seeing[0], k), r[1].to(seeing[1], k)] }
        PLATE => {
            // drawn up a little with what comes out of it; and pressed down with what goes in
            let (up, down) = (c.over(0.16, 0.34, 0.40, 0.56), c.over(0.50, 0.62, 0.70, 0.84) * (b.arg >> 1 & 1) as f32);
            [seeing[0].plus(0.0, 2.0 * up, 0.0, 0.0, -6.0 * up, 3.0 * up), seeing[1].plus(0.0, -1.6 * down, 0.0, 0.0, -5.0 * down, 0.0)]
        }
        STAY => { let k = c.over(0.10, 0.34, 0.62, 0.94); [seeing[0].plus(-3.0 * k, 0.0, 3.0 * k, 34.0 * k, -14.0 * k, -6.0 * k), seeing[1].plus(4.0 * k, 3.0 * k, -4.0 * k, 10.0 * k, 4.0 * k, 5.0 * k)] }
        WIPE => { let k = c.over(0.12, 0.30, 0.84, 1.0); [seeing[0].plus(5.0 * k, 1.0 * k, -5.0 * k, 26.0 * k, -8.0 * k + 3.0 * k * (c.since() * 4.0).sin(), 4.0 * k * (c.since() * 2.6).sin()), seeing[1]] }
        LAST => { let down = c.over(0.50, 0.66, 0.74, 0.92); [seeing[0], seeing[1].plus(0.0, -1.8 * down, 0.0, 0.0, -13.0 * c.from(0.6, 0.9), 0.0)] }
        FLOOD => seeing,
        _ => r,
    }
}

// ---------------------------------------------------------------------------------------- what her small hands do

/// One of them: where whatever it has between its fingers is, how it is turned, and how far the fingers and the thumb are bent.
#[derive(Clone, Copy)]
struct Hand {
    at: Vec3,
    turn: Quat,
    bent: f32,
    thumb: f32,
    /// on which side it is, if it has to go by that (`Hand::to`)
    side: f32,
}
/// From the wrist to where finger and thumb meet, and to the middle of the palm; the thumb is towards the other hand.
fn pinch(q: f32) -> Vec3 {
    Vec3::new(-q * 1.0, -2.6, -8.4)
}
const FLAT: Vec3 = Vec3::new(0.0, -1.0, -5.6);
impl Hand {
    /// Which way the fingers go, and which way the palm looks.
    fn of(at: Vec3, f: Vec3, p: Vec3, bent: f32) -> Hand {
        Hand { at, turn: both(Vec3::NEG_Z, Vec3::NEG_Y, f, p), bent, thumb: bent, side: 0.0 }
    }
    /// Laid on something: the middle of the palm is there.
    fn flat(q: f32, at: Vec3, f: Vec3, p: Vec3, bent: f32) -> Hand {
        let h = Hand::of(at, f, p, bent);
        Hand { at: at + h.turn * (pinch(q) - FLAT), thumb: -8.0, ..h }
    }
    fn to(self, o: Hand, k: f32) -> Hand {
        let f = |a: f32, b: f32| a + (b - a) * k;
        // From in her lap to somebody's face is half a turn, or a little more, and the shorter way might be another one from one moment to the next. So it is always by the front: outwards
        // to whoever is on that side, and inwards to the other.
        let most = if o.at.x * self.side < -6.0 { 121.0 } else { 239.0 };
        let by = |q: Quat| { let a = -2.0 * self.side * q.y.atan2(q.w).to_degrees(); if a > most || a < most - 360.0 { -q } else { q } };
        let (a, b) = if self.side == 0.0 { (self.turn, if self.turn.dot(o.turn) < 0.0 { -o.turn } else { o.turn }) } else { (by(self.turn), by(o.turn)) };
        Hand { at: self.at.lerp(o.at, k), turn: (a * (1.0 - k) + b * k).normalize(), bent: f(self.bent, o.bent), thumb: f(self.thumb, o.thumb), side: self.side }
    }
    /// The same by a way that goes round through the open.
    fn by(self, o: Hand, k: f32, out: Vec3) -> Hand {
        let a = self.to(o, k);
        Hand { at: a.at + out * hump(k), ..a }
    }
}
/// Laid together in her lap. One of the fingers taps.
fn folded(c: &Cue, i: usize) -> Hand {
    let q = LR[i];
    let at = Vec3::new(-q * 1.8, 40.4 + 0.4 * c.sway(0.155, 0.1) + if i == 0 { 1.7 } else { 0.0 }, -25.0 - i as f32);
    Hand { side: q, ..Hand::of(at, Vec3::new(-q * 0.84, -0.12, -0.5), Vec3::new(0.0, -1.0, -0.1), 16.0 + 5.0 * c.sway(0.21, 0.4 * i as f32)) }
}
/// When nothing is going on: every now and then one of them is put straight, or stroked, whether it needs that or not; and where there is nobody, the place is dusted.
fn tends(c: &Cue, i: usize, h: &Lie) -> Hand {
    const EVERY: f32 = 13.0;
    let q = LR[i];
    let t = c.t / EVERY + 0.5 * i as f32;
    let (n, k) = (t.floor(), t - t.floor());
    let much = ease((k / 0.16).min(1.0)) * (1.0 - ease(((k - 0.40) / 0.16).clamp(0.0, 1.0)));
    let die = |s: i64| hash01(n as i64 as u64, &[s, i as i64]);
    let rest = folded(c, i);
    if much <= 0.0 || die(3) < 0.25 {
        return rest;
    }
    let stroke = ((k - 0.16) / 0.24).clamp(0.0, 1.0);
    let to = if !c.seats[i].here {
        let (s, o) = (stroke * TAU * 2.5).sin_cos();
        Hand::of(h.on(s * 2.4, 1.0, -1.0 + o * 2.0), h.turn() * Vec3::new(-q * 0.2, -0.8, 0.6), h.turn() * Vec3::new(0.0, -0.6, -0.8), 22.0)
    } else if die(4) < 0.5 {
        // down the cheek with the backs of the fingers
        Hand::of(h.on(-q * 6.6, 8.6 - 4.6 * ease(stroke), -5.0), h.turn() * Vec3::new(q * 0.3, 0.25, 0.9), h.turn() * Vec3::new(-q * 0.9, -0.2, 0.3), 30.0)
    } else {
        // over the brow, to one side
        Hand::of(h.on(-q * (1.0 + 4.6 * ease(stroke)), 12.0 + 0.8 * hump(stroke), -6.8), h.turn() * Vec3::new(q * 0.2, -0.1, 1.0), h.turn() * Vec3::new(0.0, -0.9, 0.3), 26.0)
    };
    rest.by(to, much, Vec3::new(0.0, 0.0, -7.0))
}

/// Which of the eyes it is about: that one which is not in there yet, or the one that was put in last. (Whether left or right is first is one throw.)
fn eye(c: &Cue) -> usize {
    let first = (c.die(5) < 0.5) as usize;
    let on = |n: usize| c.beat.arg & HAS_BALL[n] > 0;
    if c.is(EYE) { if on(first) { 1 - first } else { first } } else if on(1 - first) { 1 - first } else { first }
}
/// There by then; it has it; it is over its place; it is in it. (The jaw is in sooner, for it has to be tried.)
fn when(n: usize) -> [f32; 4] {
    if n == 3 { [0.15, 0.20, 0.42, 0.58] } else { [0.20, 0.27, 0.56, 0.78] }
}
const NEW: Quat = Quat::IDENTITY;

/// Where a piece of the second is at that moment, and how it is turned: where it lies, on its way, or where it belongs. (Nothing, if it is where it lies.)
fn piece(c: &Cue, n: usize, h: &Lie) -> Option<(Vec3, Quat)> {
    let q = &PIECES[n];
    let b = c.beat;
    if !matches!(b.what, HUSH | GAUGE | STAND..=SHUT) {
        return None;
    }
    // (a colour that is not theirs; and a face that will not lie straight)
    let wrong = |n: usize| if (1..3).contains(&n) && b.arg & ILL > 0 && matches!(b.what, EYE | GAUGE | SWAP) && eye(c) + 1 == n { turned(0.0, 180.0, 0.0) } else if n == 4 && b.arg & ILL > 0 && matches!(b.what, LAY | PRESS | SPOIL) { turned(3.0, -5.0, 11.0) } else { NEW };
    let turn = h.turn();
    let set = |own: Quat| (h.at + turn * q.goes, (turn * own).normalize());
    let about = [STAND, EYE, EYE, CHIN, LAY, COMB][n];
    let mine = b.what == about && (n == 0 || n > 2 || eye(c) + 1 == n);
    if mine {
        let own = wrong(n);
        let t = when(n);
        let (k, d) = (c.from(t[1], t[2]), c.from(t[2], t[3]));
        // carried by where the fingers have it
        let lift = [14.0, 10.0, 10.0, 9.0, 8.0, 12.0][n];
        let from = q.lies + q.grip;
        let (goes, full) = set(own);
        let into = goes + full * q.grip;
        let over = into + turn * q.from;
        let grip = from.lerp(over, k).lerp(into, d) + Vec3::Y * lift * hump(k);
        let twist = match n {
            // it hangs from the fingers like something wet, and is laid down from the brow
            4 => turned(-14.0 * hump(k) * (c.since() * 5.0).sin() - 46.0 * k * (1.0 - c.from(t[2] + 0.04, t[3] + 0.06)), 0.0, 0.0),
            // round, until it clicks
            0 => turned(0.0, 55.0 * k * (1.0 - c.from(t[3], t[3] + 0.12)), 0.0),
            _ => NEW,
        };
        let q1 = (Quat::IDENTITY.slerp(full, k) * twist).normalize();
        return Some((grip - q1 * q.grip, q1));
    }
    if b.what == SWAP && eye(c) + 1 == n {
        let (away, back) = (c.from(0.42, 0.62), c.from(0.72, 0.90));
        let ((a, p), (_, r)) = (set(wrong(n)), set(NEW));
        let out = a + turn * Vec3::new(0.0, 0.0, -7.0);
        let at = |k: f32| if k < 0.3 { a.lerp(out, k / 0.3) } else { let k = ease((k - 0.3) / 0.7); out.lerp(q.lies, k) + Vec3::Y * 9.0 * hump(k) };
        let own = if back > 0.0 { NEW.slerp(r, back) } else { p.slerp(turned(0.0, 180.0, 0.0), away).slerp(NEW, c.from(0.64, 0.71)) };
        return Some((at(away * (1.0 - back)), own.normalize()));
    }
    if n == 4 && b.what == SPOIL {
        // off again, by the brow; to the light; and into the basket
        let (own, light) = (wrong(4), LAMP + Vec3::new(9.0, -21.0, -25.0));
        let (a, p) = set(own);
        let grip = a + p * q.grip;
        let (off, up, down) = (c.from(0.16, 0.30), c.from(0.27, 0.42), c.from(0.56, 0.72));
        let drop = BIN + DROP;
        let g = (grip + turn * q.from * off).lerp(light, up).lerp(drop, down) + Vec3::new(0.0, 5.0, -6.0) * hump(down);
        let look = turned(-6.0, 180.0 * c.from(0.42, 0.54), 0.0);
        let p = (p * turned(-52.0 * off * (1.0 - up), 0.0, 0.0)).slerp(look, up).normalize();
        let at = g - p * q.grip;
        let fall = slam((c.k - 0.74) / 0.09);
        return Some((at.lerp(BIN + Vec3::new(0.0, 1.0, 3.0), fall), p.slerp(turned(-80.0, 160.0, 20.0), fall).normalize()));
    }
    const HAS: [u8; 6] = [HAS_CAGE, HAS_BALL[0], HAS_BALL[1], HAS_JAW, HAS_FACE, HAS_HAIR];
    if b.arg & HAS[n] == 0 {
        return None;
    }
    let (at, own) = set(wrong(n));
    // (while it is being wound it goes round)
    let own = if n == 0 && b.what == WIND { own * turned(0.0, 360.0 * 5.0 * wound(c), 0.0) } else { own };
    Some((at, own.normalize()))
}
/// How much of the wire is on.
fn wound(c: &Cue) -> f32 {
    match c.beat.what { WIND => c.from(0.16, 0.90), HUSH..=SHUT if c.beat.arg & HAS_COIL > 0 => 1.0, _ => 0.0 }
}
/// How large the pieces are. When there is somebody there they are nowhere; and the next ones come up from below, afterwards.
fn still_here(c: &Cue) -> f32 {
    match c.beat.what { SHUT if c.done() => 0.001, BLOOM..=SHOW => 0.001, REST if c.beat.arg & 3 == 1 => c.from(0.30, 0.90).max(0.001), _ => 1.0 }
}

/// Six things that somebody may be good at, as far as one sees it in their hands. They are said from the middle of where those are: to their right, up, and towards them.
fn trade(n: u8, i: usize, t: f32) -> (Vec3, Vec3, Vec3, f32) {
    let q = LR[i];
    let right = i == 1;
    let down = Vec3::NEG_Y;
    let ahead = Vec3::new(-q * 0.35, -0.25, -1.0);
    let beat = |s: f32| (t / s).fract();
    match n {
        // a needle: in, and drawn out as long as the thread is; the other holds the cloth
        0 => if right {
            let k = beat(1.5);
            let out = ease((k / 0.55).min(1.0)) * (1.0 - ease(((k - 0.62) / 0.38).clamp(0.0, 1.0)));
            (Vec3::new(1.0 + 10.0 * out, 0.4 + 7.0 * out, 1.0 - 2.0 * out), Vec3::new(-0.8, -0.35 + 0.5 * out, -0.4), Vec3::new(0.0, -1.0, 0.3), 38.0)
        } else {
            (Vec3::new(-2.6, 0.0, 0.0), Vec3::new(0.8, 0.0, -0.6), Vec3::new(0.1, -0.2, 1.0), 34.0)
        },
        // a pen, line by line
        1 => if right {
            let k = beat(2.4);
            let x = if k < 0.86 { -3.5 + 10.0 * k / 0.86 } else { 6.5 - 10.0 * ease((k - 0.86) / 0.14) };
            let line = 1.1 * (t / 2.4).floor().min(5.0) + 1.1 * ease(((k - 0.86) / 0.14).clamp(0.0, 1.0));
            (Vec3::new(x + 0.35 * (t * 19.0).sin(), -1.0 + 0.3 * (t * 27.0).sin().abs() + 1.4 * hump(((k - 0.86) / 0.14).clamp(0.0, 1.0)), -3.0 + line), Vec3::new(-0.5, -0.6, -0.7), Vec3::new(-0.6, -0.6, 0.2), 40.0)
        } else {
            (Vec3::new(-6.0, -1.2, -0.6), Vec3::new(0.5, 0.0, -0.9), down, 6.0)
        },
        // cards, off the top, in a row
        2 => if right {
            let k = beat(0.9);
            let n = (t / 0.9).floor() % 5.0;
            let lay = ease((k / 0.5).min(1.0)) * (1.0 - ease(((k - 0.62) / 0.38).clamp(0.0, 1.0)));
            (Vec3::new(-4.6, 1.4, 0.0).lerp(Vec3::new(-2.0 + 2.6 * n, -1.4, -3.6), lay) + Vec3::Y * 2.0 * hump(k), Vec3::new(-0.7, -0.3 - 0.4 * lay, -0.6), Vec3::new(-0.2, -1.0, 0.0), 30.0 - 14.0 * lay)
        } else {
            (Vec3::new(-6.0, 0.6, 0.6), Vec3::new(0.7, 0.1, -0.7), Vec3::new(0.3, 1.0, 0.0), 32.0)
        },
        // keys
        3 => {
            let (n, k) = ((t / 0.42 + 0.5 * i as f32).floor(), (t / 0.42 + 0.5 * i as f32).fract());
            let at = |n: f32| 5.0 * (hash01(n as i64 as u64, &[i as i64, 77]) - 0.4);
            let x = at(n) + (at(n + 1.0) - at(n)) * ease(((k - 0.6) / 0.4).clamp(0.0, 1.0));
            (Vec3::new(q * (3.6 + x.abs()), -0.4 - 1.5 * hump((k * 2.0).min(1.0)), -1.6), ahead, down, 24.0 + 16.0 * hump((k * 2.0).min(1.0)))
        }
        // dough
        4 => {
            let k = (t * 5.4 + PI * i as f32).sin();
            (Vec3::new(q * (3.0 + 1.0 * k), -1.0 - 1.4 * k.max(0.0), -1.0 - 3.4 * k), Vec3::new(-q * 0.3, 0.35 - 0.3 * k, -0.9), Vec3::new(0.0, -0.95, -0.3), 18.0 + 22.0 * (1.0 - k) * 0.5)
        }
        // somebody's hair, in three strands
        _ => {
            let k = (t * 3.6 + PI * i as f32).sin();
            (Vec3::new(q * 1.0 - 3.2 * k, 1.0 - 0.35 * (t % 5.0) + 0.8 * (t * 3.6 + PI * i as f32).cos(), -2.0 - 1.8 * (t * 3.6 + PI * i as f32).cos() * q), Vec3::new(-q * 0.7, 0.2, -0.7), Vec3::new(-q * 0.6, 0.1, 0.7), 40.0)
        }
    }
}
/// How far on they are with it. At first it goes by fits and starts.
fn tempo(c: &Cue) -> f32 {
    let t = c.since();
    if c.beat.arg & 8 == 0 {
        return t;
    }
    let slow = t.min(0.42 * c.beat.secs);
    let n = (slow / 0.7).floor();
    0.42 * (n * 0.7 + 0.7 * ease(((slow - n * 0.7) / 0.35).min(1.0))) + (t - slow) * 0.9
}

/// Where a picture is: so far from inside the first (0), up out of the crown (1), at the end of the wire (2), in the window (3), at the other end (4), over the second (5) and in there (6).
fn plate(c: &Cue, h: &[Lie; 2], k: f32) -> Vec3 {
    let low = Vec3::new(0.0, -4.8, 0.0);
    let crown = 12.6 * big(c)[1] - 2.4;
    let spot = |n: usize| match n {
        0 => h[0].on(0.0, crown, 1.4),
        1 => h[0].on(0.0, crown + 10.0, 1.4),
        2 => strung(-25.0) + low,
        3 => strung(0.0) + low + Vec3::NEG_Z * 0.6,
        4 => strung(25.0) + low,
        5 => h[1].on(0.0, 20.0, 1.4),
        _ => h[1].on(0.0, 10.2, 1.4),
    };
    let n = (k.max(0.0) as usize).min(5);
    spot(n).lerp(spot(n + 1), ease((k - n as f32).clamp(0.0, 1.0)))
}
/// How far on each of the two is, and how large. (In somebody's head they are not as large as they are outside.)
fn plates(c: &Cue) -> [(f32, f32); 2] {
    const IN: f32 = 0.02;
    let b = c.beat;
    let mine = (b.arg & 1) as usize;
    let along = |v: &[[f32; 2]]| {
        let k = v.windows(2).fold(v[0][1], |a, w| if c.k >= w[0][0] { w[0][1] + (w[1][1] - w[0][1]) * ((c.k - w[0][0]) / (w[1][0] - w[0][0])).clamp(0.0, 1.0) } else { a });
        (k, ((k * 2.6).min((6.0 - k) * 2.6)).clamp(IN, 1.0))
    };
    let none = (0.0, IN);
    let (one, other) = match b.what {
        PLATE => (along(&[[0.16, 0.0], [0.38, 1.0], [0.42, 1.0], [0.56, 2.0], [0.58, 2.0], [0.72, 3.0]]), if b.arg & 2 > 0 { along(&[[0.02, 3.0], [0.16, 4.0], [0.24, 4.0], [0.44, 5.0], [0.48, 5.0], [0.68, 6.0]]) } else { none }),
        STAY | WIPE => ((3.0, 1.0), none),
        FLOOD => {
            // one after another, along the wire; and back behind, where one does not see it
            let run = |late: f32| {
                let f = (c.from(0.05, 0.95) * (b.arg >> 2) as f32 + late).fract();
                if f < 0.72 { (2.0 + 2.0 * f / 0.72, (f * 9.0).min((0.72 - f) * 9.0).clamp(IN, 1.0)) } else { (4.0 - 2.0 * (f - 0.72) / 0.28, IN) }
            };
            (run(0.36), run(0.86))
        }
        LAST => (along(&[[0.02, 3.0], [0.18, 4.0], [0.24, 4.0], [0.46, 5.0], [0.50, 5.0], [0.72, 6.0]]), none),
        _ => (none, none),
    };
    if mine == 0 { [one, other] } else { [other, one] }
}

/// Both of them, from one moment to the next.
fn hands(c: &Cue, h: &[Lie; 2]) -> [Hand; 2] {
    let b = c.beat;
    let [w, t] = big(c);
    let lap = [folded(c, 0), folded(c, 1)];
    // where something is of the first (of whatever size that is), and which way that is; the same for the second
    let one = |x: f32, y: f32, z: f32| h[0].on(x * w, y * t, z * w);
    let two = |x: f32, y: f32, z: f32| h[1].on(x, y, z);
    let (to_one, to_two) = (h[0].turn(), h[1].turn());
    let v = Vec3::new;
    // laid over the eyes, from the side where the other one is
    let over = |q: f32| Hand::flat(q, one(0.6, 7.0, -7.4), to_one * v(q * 0.99, 0.05, 0.16), to_one * v(0.0, 0.0, 1.0), 7.0);
    let cheek = |i: usize, x: f32, y: f32| { let q = LR[i]; let (f, l) = if i == 0 { (to_one, one(x * 6.4, y, -2.6)) } else { (to_two, two(x * 6.4, y, -2.6)) }; Hand::flat(q, l, f * v(0.0, 0.8, 0.45), f * v(-x, 0.0, 0.12), 14.0) };
    let chin = |i: usize, y: f32| { let f = if i == 0 { to_one } else { to_two }; Hand::of(if i == 0 { one(0.0, y, -5.4) } else { two(0.0, y, -5.4) }, f * v(0.0, 0.9, 0.35), f * v(0.0, 0.3, 1.0), 26.0) };
    // the fingers go with whatever they have
    let fetch = |n: usize, k0: f32, k1: f32| {
        let (q, t) = (&PIECES[n], when(n));
        let took = Hand::of(q.lies + q.grip, q.pick[0], q.pick[1], 40.0);
        let have = match piece(c, n, &h[1]) {
            Some((at, turn)) => {
                let k = c.from(t[1], t[2]);
                Hand { at: at + turn * q.grip, ..took.to(Hand::of(took.at, to_two * q.put[0], to_two * q.put[1], 40.0), k) }
            }
            None => took,
        };
        let open = Hand { bent: 14.0, thumb: 2.0, ..have };
        lap[1].by(open.to(have, c.from(t[0], t[1])), c.from(0.0, t[0]), v(0.0, 3.0, -4.0)).to(open, c.from(t[3], t[3] + 0.05)).by(lap[1], c.from(k0, k1), v(0.0, 2.0, -8.0))
    };
    match b.what {
        IDLE => [tends(c, 0, &h[0]), tends(c, 1, &h[1])],
        // up, with one finger under the chin
        LOOK => [lap[0].by(chin(0, 0.6), c.over(0.08, 0.26, 0.74, 0.96), v(0.0, 0.0, -6.0)), lap[1]],
        HUSH => {
            let k = c.over(0.06, 0.30, 0.76, 0.98);
            let hair = Hand::flat(1.0, one(2.0, 14.2, -1.0 + 3.0 * c.sway(0.4, 0.0)), to_one * v(0.5, 0.0, 0.86), v(0.0, -1.0, 0.0), 12.0);
            [lap[0].by(over(-1.0), k, v(0.0, 0.0, -8.0)), if c.die(7) < 0.5 { lap[1].by(hair, c.over(0.20, 0.44, 0.62, 0.90), v(0.0, 8.0, -4.0)) } else { lap[1] }]
        }
        GAUGE => [lap[0].by(chin(0, 0.6), c.over(0.02, 0.16, 0.44, 0.62), v(0.0, 0.0, -6.0)), lap[1]],
        OPEN => {
            let (s, o) = (c.since() * 6.0).sin_cos();
            let wipe = Hand::of(two(s * 2.2, 1.0, -0.6 + o * 1.8), to_two * v(-0.2, -0.8, 0.6), to_two * v(0.0, -0.6, -0.8), 26.0);
            [lap[0], lap[1].by(wipe, c.over(0.30, 0.52, 0.78, 0.98), v(0.0, 0.0, -9.0))]
        }
        STAND => [lap[0].by(Hand::of(two(-5.6, 7.4, -2.2), to_two * v(0.75, -0.1, 0.6), to_two * v(0.2, 0.1, 0.9), 26.0), c.over(0.50, 0.70, 0.84, 1.0), v(0.0, 2.0, -8.0)), fetch(0, 0.86, 1.0)],
        WIND => {
            // the one hand feeds it, and with the other she keeps it going round
            let k = c.over(0.02, 0.14, 0.92, 1.0);
            let y = 3.4 + 8.4 * wound(c);
            let feed = Hand::of(two(1.4, y, -7.4 + 0.3 * (c.since() * 11.0).sin()), to_two * v(-0.25, -0.35, 0.9), to_two * v(0.1, -0.9, -0.3), 38.0);
            let push = c.since() * 1.9;
            let turn = Hand::flat(-1.0, two(-6.8 - 1.2 * (push * TAU).cos().max(0.0), 6.0, -2.0 + 3.0 * (push * TAU).sin()), to_two * v(0.5, 0.1, 0.8), to_two * v(1.0, 0.0, -0.1), 14.0);
            [lap[0].by(turn, k, v(0.0, 2.0, -8.0)), lap[1].by(feed, k, v(0.0, 2.0, -6.0))]
        }
        EYE => [lap[0], fetch(1 + eye(c), 0.83, 1.0)],
        SWAP => {
            let n = 1 + eye(c);
            let q = &PIECES[n];
            let (at, _) = piece(c, n, &h[1]).unwrap_or((q.lies, NEW));
            let put = Hand::of(at + to_two * q.grip, to_two * q.put[0], to_two * q.put[1], 40.0);
            let took = Hand::of(at + q.grip, q.pick[0], q.pick[1], 40.0);
            let have = put.to(took, c.over(0.46, 0.60, 0.74, 0.84));
            let open = Hand { bent: 14.0, thumb: 2.0, ..have };
            [lap[0], lap[1].by(open.to(have, c.from(0.36, 0.41)), c.from(0.16, 0.36), v(0.0, 3.0, -7.0)).to(open, c.from(0.90, 0.93)).by(lap[1], c.from(0.93, 1.0), v(0.0, 2.0, -6.0))]
        }
        CHIN => {
            // hung in; and then it is tried
            let held = chin(1, 0.9);
            let held = Hand { at: held.at + to_two * v(0.0, -1.6 * clack(c), 0.4), ..held };
            let r = fetch(3, 0.99, 1.0);
            [lap[0].by(Hand::flat(-1.0, two(0.0, 13.4, -0.6), to_two * v(0.4, 0.0, 0.9), v(0.0, -1.0, 0.0), 14.0), c.over(0.42, 0.62, 0.84, 1.0), v(0.0, 4.0, -8.0)), if c.k > when(3)[3] { r.to(held, c.from(when(3)[3], 0.66)).by(lap[1], c.from(0.87, 1.0), v(0.0, 0.0, -6.0)) } else { r }]
        }
        LAY => {
            // she has it by the chin with the other one
            let (at, turn) = piece(c, 4, &h[1]).unwrap_or((PIECES[4].lies, NEW));
            let low = Hand::of(at + turn * v(0.0, 0.6, -5.2), turn * v(0.1, 0.5, 0.85), turn * v(0.0, 0.9, -0.5), 34.0);
            [lap[0].by(low, c.over(0.40, 0.58, 0.84, 1.0), v(0.0, 0.0, -8.0)), fetch(4, 0.86, 1.0)]
        }
        PRESS => {
            // from the nose outwards, and again higher up, and once more; and back every time without touching it
            let at = (c.from(0.10, 0.90) * 3.0).min(2.999);
            let (n, f) = (at as usize, at.fract());
            let back = ((f - 0.66) / 0.34).clamp(0.0, 1.0);
            let k = ease((f / 0.66).min(1.0)) * (1.0 - ease(back));
            const HIGH: [f32; 4] = [4.4, 8.8, 6.4, 6.4];
            let y = HIGH[n] + (HIGH[n + 1] - HIGH[n]) * ease(back);
            let on = c.over(0.0, 0.12, 0.90, 1.0);
            [0, 1].map(|i| {
                let q = LR[i];
                let at = two(q * (1.6 + 4.2 * k), y + 1.2 * k, -7.2 + 3.6 * k * k - 3.0 * hump(back));
                lap[i].by(Hand::flat(q, at, to_two * v(q * 0.42 * k, 0.72, 0.42 + 0.4 * k), to_two * v(-q * 0.75 * k, 0.0, 1.0 - 0.4 * k), 9.0), on, v(0.0, 0.0, -9.0))
            })
        }
        SPOIL => {
            let q = &PIECES[4];
            let (at, turn) = piece(c, 4, &h[1]).unwrap_or((q.lies, NEW));
            let own = to_two * turned(0.0, 0.0, 11.0);
            let peel = Hand::of(at + turn * q.grip, own * q.put[0], own * q.put[1], 40.0);
            let show = Hand { at: at + turn * q.grip, ..Hand::of(at, v(-0.2, -0.6, 0.75), v(0.1, -0.75, -0.6), 40.0) };
            let drop = BIN + DROP;
            let have = peel.to(show, c.from(0.27, 0.42));
            let have = if c.k < 0.73 { have } else { Hand { at: drop, bent: 40.0 - 26.0 * c.from(0.73, 0.77), thumb: 40.0 - 40.0 * c.from(0.73, 0.77), ..show } };
            [lap[0], lap[1].by(have, c.over(0.0, 0.15, 0.80, 1.0), v(0.0, 3.0, -6.0))]
        }
        COMB => {
            let k = c.from(0.80, 0.98);
            let stroke = Hand::flat(-1.0, two(-6.2 - 0.6 * k, 12.6 - 6.0 * k, 0.6 - 1.4 * k), to_two * v(0.1, 0.35, 0.9), to_two * v(0.95, -0.25, 0.0), 16.0);
            [lap[0].by(stroke, c.over(0.62, 0.80, 0.94, 1.0), v(0.0, 4.0, -8.0)), fetch(5, 0.86, 1.0)]
        }
        // the one on the cheek of the first; and the other on the outside of it, as one does
        SHUT | BLOOM => {
            let k = if b.what == SHUT { c.from(0.12, 0.40) } else { 1.0 - c.from(0.10, 0.42) };
            let on = Hand::flat(1.0, two(-4.4, 9.4 + 0.5 * c.sway(0.8, 0.0), -10.8), to_two * v(-0.2, 0.86, 0.35), to_two * v(0.38, 0.0, 0.92), 13.0);
            [lap[0].by(cheek(0, 1.0, 4.6), k, v(0.0, 0.0, -9.0)), lap[1].by(on, k, v(0.0, 0.0, -9.0))]
        }
        WAKE => {
            // one finger, on the brow
            let tap = 1.6 * (1.0 - c.over(0.44, 0.50, 0.54, 0.60));
            [lap[0], lap[1].by(Hand::of(two(0.0, 9.4, -6.8 - tap), to_two * v(-0.1, -0.12, 1.0), to_two * v(0.1, -0.95, -0.1), 8.0), c.over(0.08, 0.40, 0.66, 0.96), v(0.0, 0.0, -8.0))]
        }
        MEET | PAIR => {
            // under both chins, open
            let k = if b.what == MEET { c.from(0.50, 0.86) } else { 1.0 - c.from(0.80, 1.0) };
            [0, 1].map(|i| { let q = LR[i]; lap[i].to(Hand::flat(q, h[i].on(0.0, -5.6 + 0.4 * c.sway(0.2, 0.3 * i as f32), -3.4), v(q * 0.25, 0.2, -1.0), v(-q * 0.5, 0.9, 0.1), 24.0), k) })
        }
        SHOW => {
            // and together, with a hand on each of the cheeks that are left
            let k = c.over(0.30, 0.56, 0.86, 1.0);
            [lap[0].by(cheek(0, -1.0, 4.8), k, v(-10.0, 0.0, -8.0)), lap[1].by(cheek(1, 1.0, 4.8), k, v(10.0, 0.0, -8.0))]
        }
        REST => lap,
        // ---- what it can do
        PRICK => {
            let k = c.over(0.24, 0.50, 0.80, 1.0);
            let brow = |i: usize| { let q = LR[i]; let f = if i == 0 { to_one } else { to_two }; Hand::flat(q, if i == 0 { one(0.0, 10.4, -6.4) } else { two(0.0, 10.4, -6.4) }, f * v(-q * 0.2, 0.55, 0.8), f * v(0.0, -0.3, 1.0), 12.0) };
            [lap[0].by(brow(0), k, v(0.0, 0.0, -8.0)), lap[1].by(brow(1), k, v(0.0, 0.0, -8.0))]
        }
        RISE => {
            // they come up under its chin, and are turned over, and turned back: it is to know that they are there
            let o = handed(h);
            [0, 1].map(|i| {
                let q = LR[i];
                let over = c.over(0.40, 0.56, 0.72, 0.88);
                let a = Hand::of(o.0 + o.1 * v(q * 5.0, 1.5 * over, -1.0), o.1 * v(-q * 0.2, 0.1, -1.0), Vec3::NEG_Y.lerp(v(-q * 0.6, 1.0, 0.3), over), 16.0 + 24.0 * hump(((c.k - 0.60) / 0.14).clamp(0.0, 1.0)));
                lap[i].by(a, c.from(0.04, 0.38), v(0.0, 0.0, -6.0))
            })
        }
        TRADE | SLIP | KNOW => {
            let o = handed(h);
            let t = if b.what == TRADE { tempo(c) } else { 0.0 };
            [0, 1].map(|i| {
                let q = LR[i];
                let (at, f, p, bent) = trade(b.arg & 7, i, t);
                let a = Hand::of(o.0 + o.1 * at, o.1 * f, o.1 * p, bent);
                // it does not come out right; the fingers are all in each other's way
                let lost = Hand::of(o.0 + o.1 * v(q * (1.4 + 0.6 * (c.since() * 23.0).sin()), 0.4 + 0.5 * (c.since() * 31.0 + i as f32).sin(), -2.0), o.1 * v(-q * 0.9, 0.2, -0.3), o.1 * v(0.0, -0.4, 0.9), 40.0 + 14.0 * (c.since() * 17.0 + 2.0 * i as f32).sin());
                let look = Hand::of(o.0 + o.1 * v(q * 4.6, 2.0, -2.0), o.1 * v(-q * 0.25, 0.25, -1.0), o.1 * v(-q * 0.5, 1.0, 0.35), 18.0 + 5.0 * c.sway(0.9, 0.3 * i as f32));
                match b.what {
                    SLIP => a.to(lost, c.over(0.02, 0.16, 0.44, 0.60)).to(look, c.over(0.44, 0.60, 0.84, 1.0)),
                    KNOW => a.to(look, c.from(0.04, 0.26)).by(lap[i], c.from(0.62, 0.96), v(0.0, 0.0, -6.0)),
                    _ => a,
                }
            })
        }
        // ---- what it remembers. What the one hand has taken out the other puts in
        PLATE | LAST | STAY | WIPE | FLOOD => {
            let p = plates(c);
            let mine = (b.arg & 1) as usize;
            let top = |n: usize| plate(c, h, p[n].0) + v(0.0, 4.4, 0.0);
            let grab = |q: f32, at: Vec3| Hand::of(at, v(q * 0.25, -0.86, 0.40), v(q * 0.1, -0.45, -0.9), 38.0);
            let reach = v(0.0, 0.0, -6.0);
            let take = |n: usize| {
                let a = grab(-1.0, if p[n].0 > 2.0 { plate(c, h, 2.0) + v(0.0, 4.4, 0.0) } else { top(n) });
                let open = Hand { bent: 12.0, thumb: 0.0, ..a };
                lap[0].by(open.to(a, c.from(0.13, 0.16)), c.from(0.0, 0.13), v(11.0, 9.0, -8.0)).to(open, c.from(0.57, 0.61)).by(lap[0], c.from(0.61, 0.88), reach)
            };
            let give = |n: usize, late: f32| {
                let a = grab(1.0, if p[n].0 < 4.0 { plate(c, h, 4.0) + v(0.0, 4.4, 0.0) } else { top(n) });
                let open = Hand { bent: 12.0, thumb: 0.0, ..a };
                lap[1].by(open.to(a, c.from(0.20, 0.24)), c.from(0.0, 0.21), v(-8.0, 4.0, -8.0)).to(open, c.from(late, late + 0.03)).by(lap[1], c.from(late + 0.05, late + 0.24), reach)
            };
            match b.what {
                PLATE => [take(mine), if b.arg & 2 > 0 { give(1 - mine, 0.70) } else { lap[1] }],
                LAST => [lap[0], give(mine, 0.74)],
                STAY => [lap[0].by(cheek(0, 1.0, 4.8), c.over(0.24, 0.44, 0.70, 0.96), v(0.0, 0.0, -9.0)), lap[1]],
                FLOOD => {
                    // the one deals them out, and the other takes them in
                    let on = c.over(0.0, 0.22, 0.80, 1.0);
                    let flick = |late: f32| 0.5 - 0.5 * ((c.from(0.05, 0.95) * (b.arg >> 2) as f32 + late) * TAU).cos();
                    let (f, g) = (flick(0.36), flick(0.86));
                    [lap[0].by(grab(-1.0, strung(-29.0) + v(9.0 * f, -0.6, -1.0 - 2.0 * f)), on, reach), lap[1].by(grab(1.0, strung(29.0) + v(-9.0 * g, -0.6, -1.0 - 2.0 * g)), on, reach)]
                }
                _ => {
                    // brow, cheek, under the eyes. She has done that before
                    let at = wiped(c, h, w, t);
                    let a = Hand::flat(-1.0, at.0, at.1, at.2, 12.0);
                    let hook = Hand::of(HUNG + v(0.0, 0.8, 0.0), v(-0.1, -0.7, -0.7), v(0.0, -0.6, 0.8), 38.0);
                    let k = c.over(0.16, 0.30, 0.78, 0.90);
                    [lap[0].by(hook, c.over(0.0, 0.12, 0.92, 1.0), v(0.0, 3.0, -4.0)).by(a, k, v(4.0, 8.0, -10.0)), lap[1]]
                }
            }
        }
        _ => lap,
    }
}
/// Where the hands of the second would be, if it had any; and which way that looks.
fn handed(h: &[Lie; 2]) -> (Vec3, Quat) {
    let l = Lie { up: 0.0, lean: 0.0, ..h[1] };
    (l.on(0.0, -12.0, -17.0), l.turn())
}
/// The jaw is tried: twice, and once more.
fn clack(c: &Cue) -> f32 {
    [0.69f32, 0.755, 0.84].into_iter().map(|t| hump((c.k - t) / 0.055 + 0.5).powi(2)).fold(0.0, f32::max)
}
/// Where the cloth is on the face of the first, and how the palm lies behind it.
fn wiped(c: &Cue, h: &[Lie; 2], w: f32, t: f32) -> (Vec3, Vec3, Vec3) {
    let k = c.from(0.32, 0.76) * 3.0;
    let q = h[0].turn();
    let (x, y) = [(-4.0f32, 10.4f32), (4.4, 10.0), (4.8, 5.0), (-4.4, 4.6)].windows(2).enumerate().fold((-4.0, 10.4), |a, (n, v)| if k >= n as f32 { let e = ease((k - n as f32).min(1.0)); (v[0].0 + (v[1].0 - v[0].0) * e, v[0].1 + (v[1].1 - v[0].1) * e) } else { a });
    let out = -7.6 + 0.06 * x * x;
    (h[0].on(x * w, y * t, out * w), q * Vec3::new(-0.75, 0.6, 0.3), q * Vec3::new(0.09 * -x, 0.0, 1.0))
}

// ---------------------------------------------------------------------------------------- how she stands

/// The callipers: how far along the bar, what they look at, how near the points of the needles are to that (-1 drawn back .. 0 .. 1 they touch it), how far apart, and which way up.
#[derive(Clone, Copy)]
struct Gauge {
    x: f32,
    to: Vec3,
    touch: f32,
    wide: f32,
    roll: f32,
}
impl Gauge {
    fn to(self, o: Gauge, k: f32) -> Gauge {
        let f = |a: f32, b: f32| a + (b - a) * k;
        Gauge { x: f(self.x, o.x), to: self.to.lerp(o.to, k), touch: f(self.touch, o.touch), wide: f(self.wide, o.wide), roll: f(self.roll, o.roll) }
    }
}
fn gauge(c: &Cue, h: &[Lie; 2]) -> Gauge {
    let b = c.beat;
    let [w, t] = big(c);
    let face = |i: usize| if i == 0 { h[0].on(0.0, 7.4 * t, -6.0 * w) } else { h[1].on(0.0, 7.4, -6.0) };
    let at = |i: usize| Gauge { x: LR[i] * 13.0, to: face(i), touch: 0.0, wide: 5.0, roll: 0.0 };
    // from the one to the other, and back; and at whoever stands there. It never has done with that
    let k = (c.t / 7.0).fract();
    let to = ease((k / 0.18).min(1.0));
    let n = (c.t / 7.0).floor() as i64;
    let goes = |n: i64| at(n.rem_euclid(2) as usize);
    let idle = goes(n - 1).to(goes(n), to);
    let (watch, seen) = (near(c) * ease((2.6 * (c.t * 0.19).sin() - 0.9).clamp(0.0, 1.0)), you(c));
    let idle = idle.to(Gauge { x: seen.x.clamp(-22.0, 22.0), to: seen, touch: 0.0, wide: 6.5, roll: 0.0 }, watch);
    // while she is at it, it looks at what she does, and now and then at how that is on the other
    let glance = ease((3.0 * (c.t * 0.62 + 5.0 * c.die(2)).sin() - 1.7).clamp(0.0, 1.0));
    let work = Gauge { x: 7.0, ..at(1) }.to(at(0), glance);
    match b.what {
        IDLE => idle,
        LOOK => idle.to(at(0), c.from(0.1, 0.5)),
        HUSH => at(0).to(Gauge { x: 4.0, touch: 0.0, ..at(1) }, c.over(0.1, 0.4, 0.7, 1.0)),
        GAUGE => {
            // across the temples, or from the brow to the chin; and what that was is held against the other
            let up = b.arg & HAS_COIL > 0;
            let (roll, wide, y) = if up { (90.0, 5.4 * t, 6.2) } else { (0.0, 5.7 * w, 8.0) };
            let a = Gauge { x: -15.0, to: h[0].on(0.0, y * t, -2.6 * w), touch: c.over(0.16, 0.34, 0.46, 0.60), wide: wide + 3.0 * (1.0 - c.from(0.30, 0.40)), roll };
            let z = Gauge { x: 11.0, to: h[1].on(0.0, y, -2.6), touch: c.over(0.70, 0.82, 0.92, 1.0), wide, roll };
            a.to(z, c.from(0.52, 0.76))
        }
        SWAP => Gauge { touch: 0.55 * c.over(0.0, 0.10, 0.18, 0.28), ..at(1) }.to(Gauge { touch: 0.55 * c.over(0.30, 0.40, 0.52, 0.62), ..at(0) }, c.over(0.18, 0.32, 0.58, 0.76)),
        SPOIL => at(1).to(Gauge { x: 9.0, to: LAMP + Vec3::new(9.0, -21.0, -25.0), touch: 0.0, wide: 5.0, roll: 0.0 }, c.over(0.24, 0.44, 0.64, 0.84)),
        MEET | PAIR | SHOW => {
            // from the brow of the one to the brow of the other, and it is the same
            let k = 0.5 - 0.5 * ((c.since() * 0.9).min(1e3) * PI).cos();
            let brow = |i: usize| { let t = if i == 0 { t } else { 1.0 }; h[i].on(0.0, 13.6 * t, -5.4 * t) };
            let on = if b.what == PAIR { c.over(0.0, 0.16, 0.86, 1.0) } else { 0.0 };
            Gauge { x: 0.0, to: brow(0).lerp(brow(1), ease(k)).lerp(you(c) + Vec3::Y * 12.0, if b.what == SHOW { c.from(0.0, 0.3) } else { 0.0 }), touch: if b.what == SHOW { -0.9 * c.from(0.0, 0.3) } else { on }, wide: 2.4, roll: 0.0 }
        }
        REST => work.to(idle, c.from(0.0, 0.9)),
        PRICK..=KNOW => work,
        // it reads them, one by one
        DIM..=LAST => {
            // from the side of the one to the side of the other, and drawn back, so as not to be in anybody's light
            let read = Gauge { x: -24.0 + 48.0 * c.from(0.58, 0.96) * (b.what == PLATE) as u8 as f32, to: strung(0.0) + Vec3::new(0.0, -4.8, -4.0), touch: -1.0, wide: 6.6, roll: 0.0 };
            idle.to(read, if b.what == DIM { c.from(0.0, 0.6) } else { 1.0 })
        }
        _ => work,
    }
}

/// What the lamp looks at, how far the wings of the cap are up (degrees; far down they lie before it), and how bright it is on whoever it looks at.
fn light(c: &Cue, h: &[Lie; 2]) -> (Vec3, f32, f32) {
    let b = c.beat;
    let face = |i: usize| h[i].on(0.0, 6.0, -5.0);
    let mid = Vec3::new(0.0, 56.0, -12.0);
    let voice = c.voice.min(1.0);
    let idle = {
        // she looks from one to the other, and up when somebody comes
        let k = 0.5 + 0.5 * c.sway(0.041, 0.2);
        let one = [0, 1].map(|i| if c.seats[i].here { 1.0 + 3.0 * c.seats[i].voice } else { 0.06 });
        let x = one[1] * k / (one[1] * k + one[0] * (1.0 - k)).max(0.02);
        let any = c.seats[0].here || c.seats[1].here;
        let to = face(0).lerp(face(1), x).lerp(mid, 0.35);
        let up = near(c) * if any { 0.45 + 0.3 * c.sway(0.033, 0.0) } else { 0.8 };
        let fear = c.seats[0].fear.max(c.seats[1].fear) * any as u8 as f32;
        (to.lerp(you(c) - Vec3::Y * 8.0, up.clamp(0.0, 1.0)), if any { -3.0 + 3.0 * c.sway(0.09, 0.0) - 12.0 * fear } else { -26.0 + 4.0 * c.sway(0.06, 0.0) + 14.0 * near(c) } + 15.0 * voice, if any { 0.75 - 0.25 * fear } else { 0.5 })
    };
    let from = |o: (Vec3, f32, f32), k: f32| (idle.0.lerp(o.0, k), idle.1 + (o.1 - idle.1) * k, idle.2 + (o.2 - idle.2) * k);
    // (she looks up for a moment when one of them speaks; and it is less bright for somebody who is afraid)
    let fear = c.load.map_or(0.0, |l| l.fear * l.awake as u8 as f32);
    let (up, bright) = (2.0 + 15.0 * voice - 9.0 * fear, 0.95 - 0.25 * fear);
    let at_two = (face(1).lerp(face(0), 0.12 * voice), up + 3.0 * c.sway(0.12, 0.0), bright);
    let at_one = (face(0), up, bright);
    let mix = |a: (Vec3, f32, f32), b: (Vec3, f32, f32), k: f32| (a.0.lerp(b.0, k), a.1 + (b.1 - a.1) * k, a.2 + (b.2 - a.2) * k);
    match b.what {
        IDLE => idle,
        LOOK => from(at_one, c.from(0.05, 0.45)),
        // it is turned down: she has hidden her face
        HUSH => mix(at_one, (face(0), -72.0, 0.10), c.over(0.02, 0.26, 0.72, 0.98)),
        GAUGE => mix(at_one, at_two, c.from(0.5, 0.8)),
        SPOIL => mix(at_two, (LAMP + Vec3::new(8.0, -20.0, -30.0), 12.0, 1.1), c.over(0.20, 0.42, 0.60, 0.80)),
        SHUT => mix(at_two, (face(1), -58.0, 0.12), c.from(0.10, 0.52)),
        BLOOM => mix((face(1), -58.0, 0.12), at_two, c.from(0.20, 0.90)),
        MEET | PAIR => (h[0].at.lerp(h[1].at, 0.5) + Vec3::Y * 6.0, 6.0 + 3.0 * c.sway(0.10, 0.0), 1.0),
        SHOW => mix((h[0].at.lerp(h[1].at, 0.5) + Vec3::Y * 6.0, 6.0, 1.0), (you(c) - Vec3::Y * 6.0, 13.0, 0.85), c.from(0.30, 0.66)),
        REST => mix(match b.arg & 3 { 1 => (you(c) - Vec3::Y * 6.0, 13.0, 0.85), 3 => (strung(0.0) + Vec3::new(0.0, -5.0, -2.0), -30.0, 0.4), _ => at_two }, idle, c.from(0.0, 0.9)),
        PRICK..=KNOW => { let k = if b.what == PRICK { c.from(0.0, 0.4) } else { 1.0 }; from((face(1) - Vec3::Y * 6.0, 1.0 + 3.0 * c.sway(0.12, 0.0) + 15.0 * voice, 0.95), k) }
        DIM..=LAST => {
            // bent low over the window, with the wings about it, so that nobody else sees
            let k = if b.what == DIM { c.from(0.05, 0.8) } else { 1.0 };
            let seen = match b.what { PLATE => c.over(0.60, 0.74, 0.96, 1.2), STAY => 1.0, _ => 0.2 };
            from((strung(0.0) + Vec3::new(0.0, -5.0, -2.0), -34.0 + 22.0 * seen + 15.0 * voice, 0.30 + 0.5 * seen), k)
        }
        _ => at_two,
    }
}

/// How far each of the five leaves is open: 0 shut .. 118 it lies down, and one sees who it is.
fn leaves(c: &Cue) -> [f32; 5] {
    let b = c.beat;
    let s = c.seats[1];
    let wave = |i: usize| c.sway(0.09, 0.2 * i as f32);
    // the two in front, the two at the sides, and the one behind
    let all = |front: f32, sides: f32, back: f32| [front, sides, back, sides, front];
    let idle = {
        let v = if s.here { all(118.0, 66.0 - 34.0 * s.fear, 30.0 - 16.0 * s.fear + 10.0 * s.voice.min(1.0)) } else { all(80.0 + 24.0 * near(c), 52.0, 44.0) };
        [0, 1, 2, 3, 4].map(|i| v[i] + if s.here { 2.0 } else { 9.0 } * wave(i))
    };
    let open = all(118.0, 78.0, 40.0);
    let mix = |a: [f32; 5], o: [f32; 5], k: [f32; 5]| [0, 1, 2, 3, 4].map(|i| a[i] + (o[i] - a[i]) * k[i]);
    // (one after another, and not from the same side every time)
    let late = |i: usize| if c.die(6) < 0.5 { i as f32 } else { 4.0 - i as f32 };
    let turn = |a: f32, step: f32, long: f32| [0, 1, 2, 3, 4].map(|i| c.from(a + step * late(i), a + step * late(i) + long));
    let shut = [-1.0f32; 5];
    match b.what {
        LOOK => mix(idle, all(70.0, 40.0, 30.0), [c.from(0.2, 0.9); 5]),
        HUSH | GAUGE if b.arg & HAS_CAGE == 0 => all(70.0, 40.0, 30.0),
        OPEN => mix(all(70.0, 40.0, 30.0), open, turn(0.0, 0.09, 0.42)),
        // each of the fingers in front touches it once, to see whether it holds
        PRESS => {
            let k = c.over(0.30, 0.46, 0.80, 0.98);
            let tap = |i: usize| 7.0 * (c.since() * 5.0 + 1.9 * i as f32).sin().max(0.0);
            [0, 1, 2, 3, 4].map(|i| open[i] + ([12.0, 16.0, 14.0, 16.0, 12.0][i] + tap(i) - open[i]) * k * if i == 0 || i == 4 { 0.82 } else { 1.0 })
        }
        COMB => { let k = c.over(0.72, 0.84, 0.92, 1.0); let mut v = open; for i in [1, 2, 3] { v[i] -= (30.0 + 8.0 * (c.since() * 9.0 + i as f32).sin()) * k } v }
        SHUT => mix(open, shut, turn(0.06, 0.06, 0.26)),
        BLOOM => mix(shut, all(118.0, 66.0, 34.0), turn(0.14, 0.10, 0.44)),
        WAKE => { let k = c.over(0.50, 0.56, 0.60, 0.90); mix(all(118.0, 66.0, 34.0), all(112.0, 48.0, 20.0), [k; 5]) }
        MEET | PAIR | SHOW => { let k = if b.what == MEET { c.from(0.0, 0.5) } else { 1.0 }; mix(all(118.0, 66.0, 34.0), all(122.0, 92.0, 40.0), [k; 5]) }
        // those in front hang down, like the front of a dress
        PRICK..=KNOW => { let k = if b.what == PRICK { c.from(0.0, 0.5) } else { 1.0 }; mix(idle, all(160.0, 84.0, 30.0), [k; 5]) }
        DIM..=LAST => { let k = if b.what == DIM { c.from(0.0, 0.8) } else { 1.0 }; let down = if b.what == LAST { 16.0 * c.over(0.6, 0.7, 0.8, 0.95) } else { 0.0 }; mix(idle, all(118.0, 60.0 - down, 26.0 - down), [k; 5]) }
        REST => mix(match b.arg & 3 { 1 => all(122.0, 92.0, 40.0), 2 => all(160.0, 84.0, 30.0), 3 => all(118.0, 60.0, 26.0), _ => open }, idle, [c.from(0.1, 0.95); 5]),
        IDLE => idle,
        _ => open,
    }
}

/// How bright it is inside, when it is shut.
fn within(c: &Cue) -> f32 {
    match c.beat.what { SHUT => c.from(0.44, 0.60) * (0.8 + 0.2 * (c.since() * 21.0).sin()), BLOOM => 1.0 - c.from(0.0, 0.5), _ => 0.0 }
}

/// An arm puts its hand there: shoulder, elbow and wrist as they are drawn, and which way the elbow goes. (`Joints::reach` does that too; but there a forearm turns over about itself when it
/// comes past the square, and these come past it all day, under everybody's eyes.)
fn reaches(j: &mut Joints, id: [u8; 2], [s, e, w]: [Vec3; 3], to: Vec3, elbow: Vec3) {
    let (l1, l2) = (s.distance(e), e.distance(w));
    let way = (to - s).normalize_or(Vec3::NEG_Y);
    let l = to.distance(s).clamp((l1 - l2).abs() + 0.05, l1 + l2 - 0.05);
    let out = (elbow - way * elbow.dot(way)).normalize_or(way.any_orthonormal_vector());
    // how far along the elbow is, and how far out
    let x = (l * l + l1 * l1 - l2 * l2) / (2.0 * l);
    let mid = way * x + out * (l1 * l1 - x * x).max(0.0).sqrt();
    let (drawn, flat) = ((e - s).cross(w - e), out.cross(way));
    j.face(id[0], both(e - s, drawn, mid, flat), 1.0).face(id[1], both(w - e, drawn, way * l - mid, flat), 1.0);
}

/// Which way the elbow of a small one goes. It hangs, a little outwards, for whatever is in her lap, and a little inwards for whatever is on somebody's face, or it would come through that;
/// it is up, for whatever is over somebody's head; and from the one to the other it goes round behind, and not through whoever is in front.
fn bend(q: f32, way: Vec3, to: Vec3) -> Vec3 {
    let way = way.normalize_or(Vec3::NEG_Z);
    let flat = |v: Vec3| (v - way * v.dot(way)).normalize_or(way.any_orthonormal_vector());
    let (aside, high) = (((to.x * q - 8.0) / 18.0).clamp(0.0, 1.0), ease(((to.y - 52.0) / 36.0).clamp(0.0, 1.0)));
    let (low, up) = (flat(Vec3::new(q * (0.35 - 0.8 * aside), -1.0, -0.1)), flat(Vec3::new(0.0, 1.0, 0.45)));
    let a = q * low.cross(up).dot(way).atan2(low.dot(up));
    Quat::from_axis_angle(way, q * high * if a > 1.0 { a - TAU } else { a }) * low
}

fn pose(c: &Cue, j: &mut Joints) {
    let b = c.beat;
    let h = two(c);
    let busy = b.what != IDLE;
    // ---- the great arms, and whoever is on the end of them
    for (i, q) in LR.into_iter().enumerate() {
        let turn = h[i].turn();
        let wrist = h[i].at + turn * (side(WRIST, q) - SEAT[i]);
        reaches(j, [GREAT[i][0], GREAT[i][1]], [SHOULDER, ELBOW, WRIST].map(|v| side(v, q)), wrist, Vec3::new(q, 0.25, 0.35));
        j.face(GREAT[i][2], turn, 1.0);
        // the needles
        let k = match b.what { PRICK => c.from(0.56, 0.64), RISE | TRADE | SLIP => 1.0, KNOW => 1.0 - c.from(0.62, 0.78), _ => 0.0 };
        j.slide(PROBE[i], Vec3::new(0.0, 0.0, -5.6 * k + 1.0 * (1.0 - k) * hump((k * 2.0).min(1.0))));
    }
    // two fingers at the temples: open, when there is nobody; and the more afraid somebody is the tighter
    let s = c.seats[0];
    let (fear, wide) = (c.load.map_or(s.fear, |l| if busy { l.fear * l.awake as u8 as f32 } else { s.fear }), 5.5 * big(c)[0]);
    let hold = if busy || s.here { 1.0 } else { 0.0 };
    for (id, q) in PAD.into_iter().zip(LR) {
        let shut = ((6.5 - wide) / 11.2).to_degrees() + 1.4 * fear + 0.5 * fear * (c.t * 19.0 + q).sin() - 5.0 * s.voice.min(1.0) * (1.0 - fear);
        j.turn(id, Vec3::Y, q * (-17.0 + 2.0 * c.sway(0.1, 0.2) + (shut + 17.0) * hold));
    }
    for (i, a) in leaves(c).into_iter().enumerate() {
        j.turn(LEAF + i as u8, Vec3::Y.cross(round(leaf(i as u8))), a);
    }

    // ---- the lamp, and its wings
    let (to, up, _) = light(c, &h);
    j.slide(FACE, Vec3::new(0.0, 0.7 * c.sway(0.155, 0.0), 0.0));
    j.aim(FACE, Vec3::NEG_Z, to, 0.86);
    for (id, q) in WING.into_iter().zip(LR) {
        j.turn(id, Vec3::Z, q * (up + 1.5 * c.sway(0.13, 0.3 * q)));
    }
    // ---- the callipers
    let g = gauge(c, &h);
    j.slide(CAR, Vec3::X * g.x);
    let ball = SOCKET + Vec3::X * g.x;
    let far = (g.to - ball).length();
    let dir = (g.to - ball).normalize_or(Vec3::NEG_Z);
    // (as long as it only looks, the points stay well away from whoever that is)
    let free = (far - 27.0).clamp(-7.0, 2.0).min(2.0 + 10.0 * g.touch.min(0.0));
    j.slide(STEM, dir * (free + (far - 20.0 - free) * g.touch.max(0.0)).min(24.0));
    j.aim(STEM, Vec3::NEG_Z, g.to, 1.0).turn(STEM, Vec3::Z, g.roll);
    for (id, q) in POINT.into_iter().zip(LR) {
        j.turn(id, Vec3::Y, -q * ((g.wide - 6.0) / 11.0).to_degrees());
    }
    // ---- the drum
    // (whole turns in every beat, and so one goes on where the other left off)
    let round = |k: f32| 360.0 * (0.27 * b.secs).round().max(1.0) * k;
    let far = match b.what { RISE => round(c.k * c.k), TRADE => round(c.k), KNOW => round(1.0 - (1.0 - (c.k / 0.46).min(1.0)).powi(2)), SLIP => -150.0 * c.over(0.30, 0.60, 0.76, 1.0), _ => 0.0 };
    j.turn(DRUM, Vec3::X, c.t * 4.0 + far);

    // ---- what the second is made of
    let there = still_here(c);
    let at = |n: usize| piece(c, n, &h[1]).unwrap_or((PIECES[n].lies, NEW));
    for (n, id) in [CAGE, BALL[0], BALL[1], JAW, VISAGE, HAIR].into_iter().enumerate() {
        let (p, q) = if there < 0.5 && b.what != SHUT { (PIECES[n].lies, NEW) } else { at(n) };
        // (another face comes down from the rail, and not out of the air)
        let hangs = if n == 4 && b.what != SHUT { PIECES[4].grip * (1.0 - there) } else { Vec3::ZERO };
        j.slide(id, p + hangs - PIECES[n].lies).face(id, q, 1.0).size(id, Vec3::splat(there));
    }
    if b.what == CHIN {
        j.turn(JAW, Vec3::X, -15.0 * clack(c));
    }
    // (like a cloth: it is larger until it has been pressed on; and one that is no good hangs)
    let wet = match b.what { LAY => 0.06, PRESS => 0.06 * (1.0 - c.from(0.2, 0.8)), SPOIL => 0.06, _ => 0.0 };
    j.size(VISAGE, Vec3::new(1.0 + 0.5 * wet, 1.0 + wet, 1.0 + 1.5 * wet));
    let (p, q) = at(0);
    let coil = PIECES[0].lies + Vec3::Y * 3.0;
    let much = wound(c);
    j.slide(COIL, if there < 0.5 && b.what != SHUT { Vec3::ZERO } else { p + q * Vec3::Y * 3.0 - coil }).face(COIL, q, 1.0);
    j.size(COIL, if much > 0.0 { Vec3::new(there, there * much.max(0.02), there) } else { Vec3::splat(0.001) });

    // ---- the small ones, that do it
    let hand = hands(c, &h);
    for (i, q) in LR.into_iter().enumerate() {
        let [s, e, w, fingers, thumb] = SMALL[i];
        let a = hand[i];
        let to = a.at - a.turn * pinch(q);
        reaches(j, [s, e], [BREAST, CROOK, PALM].map(|v| side(v, q)), to, bend(q, to - side(BREAST, q), to));
        j.face(w, a.turn, 1.0);
        j.turn(fingers, Vec3::NEG_X, a.bent + 1.5 * c.sway(0.4, 0.3 * i as f32));
        j.turn(thumb, Vec3::new(-0.3, q * 0.9, 0.0), a.thumb * 0.7);
    }
    // the wire, from the spool to between her fingers
    let k = if b.what == WIND { c.over(0.14, 0.18, 0.88, 0.92) } else { 0.0 };
    let from = SPOOL + Vec3::Y * 3.2;
    let to = hand[1].at;
    j.slide(WIRE, from - SPOOL).aim(WIRE, Vec3::Y, to, 1.0).size(WIRE, Vec3::new(k.max(0.001), (to - from).length() * 0.1 * k.max(0.001), k.max(0.001)));

    // ---- pictures, and a cloth
    let on = plates(c);
    for (n, id) in SLIDE.into_iter().enumerate() {
        // (in between they are put away, behind the window)
        let back = |k: f32| (kept(n) + Vec3::Z * 9.0 * k, 1.0 - 0.98 * k);
        let (at, size) = match b.what { DIM => back(c.from(0.1, 0.6)), REST if b.arg & 3 == 3 => back(1.0 - c.from(0.3, 0.8)), PLATE..=LAST => (plate(c, &h, on[n].0), on[n].1), _ => (kept(n), 1.0) };
        j.slide(id, at - kept(n)).size(id, Vec3::splat(size));
        // (there is another one on the back of each)
        if (PLATE..=LAST).contains(&b.what) && b.what != FLOOD && (b.arg >> (2 + n)) & 1 == 1 {
            j.turn(id, Vec3::Y, 180.0);
        }
    }
    let cloth = if b.what == WIPE {
        let k = c.over(0.12, 0.15, 0.91, 0.94);
        let flat = both(Vec3::NEG_Y, Vec3::NEG_Z, hand[0].turn * Vec3::new(0.5, 0.0, 0.85), hand[0].turn * Vec3::NEG_Y);
        let on = c.over(0.16, 0.32, 0.78, 0.90);
        (HUNG.lerp(hand[0].at + hand[0].turn * Vec3::new(0.0, 0.4, 2.0) * on, k), NEW.slerp(flat, on), 4.0 * (c.since() * 6.0).sin() * k * (1.0 - on))
    } else {
        (HUNG, NEW, 1.0 * c.sway(0.12, 0.0))
    };
    j.slide(CLOTH, cloth.0 - HUNG).face(CLOTH, cloth.1, 1.0).turn(CLOTH, Vec3::X, cloth.2);
}

fn hold(_: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    let i = hand as usize;
    (i < 2).then(|| { let m = j.at(GREAT[i][2]); Grip::new(place(m.transform_point3(SEAT[i]), Quat::from_mat3a(&m.matrix3).normalize())) })
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let h = two(c);
    let mut push = |what: Stuff, at: Vec3, way: Vec3, much: f32, hue: u32| out.push(Fx { what, at, way, much, hue });
    // her face
    let m = j.at(FACE);
    let (_, _, much) = light(c, &h);
    let from = m.transform_point3(LAMP + Vec3::NEG_Z * 14.0);
    push(Stuff::Glow, from, Vec3::X * 120.0, much, 0xFFE2B8);
    push(Stuff::Glow, Vec3::new(0.0, 60.0, 4.0), Vec3::X * 60.0, 0.35 + 0.08 * c.sway(0.9, 0.0), 0xFF9050);
    let two = |x: f32, y: f32, z: f32| h[1].on(x, y, z);
    match c.beat.what {
        LAY if c.k > 0.27 && c.k < 0.78 => push(Stuff::Drip, j.pivot(VISAGE) + Vec3::Y * 1.0, Vec3::NEG_Y * 26.0, 0.5, 0xE0D8C8),
        PRESS => push(Stuff::Steam, two(0.0, 8.0, -9.0), Vec3::new(4.0, 15.0, -6.0), 0.30 * c.over(0.2, 0.35, 0.8, 0.95), 0xE8E4DC),
        SHUT | BLOOM => {
            let k = within(c);
            push(Stuff::Glow, two(0.0, 7.0, 0.0), Vec3::X * 105.0, 1.6 * k, 0xBFE4FF);
            if c.beat.what == SHUT && k > 0.3 {
                for n in 0..3 {
                    let a = (c.t * 11.0).floor() * 77.0 + n as f32 * 121.0;
                    push(Stuff::Arc, two(0.0, 2.0 + 4.0 * n as f32, 0.0) + round(a) * 9.0, round(a + 150.0) * 15.0 + Vec3::Y * 4.0, 0.9 * k, 0xBFE4FF);
                }
            }
            if c.beat.what == BLOOM { push(Stuff::Steam, two(0.0, 14.0, 0.0), Vec3::new(0.0, 16.0, -5.0), 0.5 * c.over(0.10, 0.3, 0.5, 0.9), 0xE0E4E8) }
        }
        WAKE if (0.50..0.60).contains(&c.k) => {
            push(Stuff::Arc, two(-6.0, 8.6, -2.4), h[1].turn() * Vec3::X * 12.0, 1.0, 0x9AD0FF);
            push(Stuff::Glow, two(0.0, 9.0, -9.0), Vec3::X * 80.0, 1.0, 0xA8D8FF);
        }
        PRICK if (0.60..0.68).contains(&c.k) => for l in &h {
            push(Stuff::Arc, l.on(0.0, 5.0, 8.5), l.turn() * Vec3::new(0.0, 5.0, 3.0), 0.8, 0x9AD0FF);
            push(Stuff::Glow, l.on(0.0, 6.0, 9.0), Vec3::X * 60.0, 0.8, 0xA8D8FF);
        },
        TRADE => push(Stuff::Glow, Vec3::new(0.0, 46.0, -9.0), Vec3::X * 50.0, 0.4 + 0.3 * (c.since() * 15.0).sin().max(0.0), 0xFFB060),
        // whatever is in the window is lit from behind her face, and thrown on both of them
        DIM..=LAST => {
            let p = plates(c).iter().map(|p| 1.0 - (p.0 - 3.0).abs().min(1.0)).fold(0.0, f32::max);
            push(Stuff::Glow, strung(0.0) + Vec3::new(0.0, -5.0, -10.0), Vec3::X * 105.0, 0.15 + 1.0 * p, 0xFFF0D0);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------------------- what she does

/// So many seconds in all and no more: if there has been too much trouble with it, all of it goes a little quicker.
fn within_reason(mut v: Vec<Beat>, most: f32) -> Vec<Beat> {
    let all: f32 = v.iter().map(|b| b.secs).sum();
    for b in &mut v {
        b.secs *= (most / all).min(1.0);
    }
    v
}

fn build(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if l.sort != Sort::Head {
        return vec![];
    }
    let (seen, slow) = (l.soul && l.awake, if l.soul { 1.0 } else { 0.76 });
    let afraid = if seen { l.fear } else { 0.0 };
    let mut on = 0u8;
    let mut trouble = 0;
    let mut v = vec![Beat::of(LOOK, r.below(4) as u8, r.range(2.4, 3.2) * slow)];
    if r.chance(0.8 * afraid) {
        v.push(Beat::of(HUSH, on, r.range(2.6, 3.4)));
    }
    v.push(Beat::of(GAUGE, 0, r.range(3.0, 3.8) * slow));
    v.push(Beat::of(OPEN, 0, r.range(2.0, 2.6) * slow));
    v.push(Beat::of(STAND, on, r.range(3.2, 3.9) * slow));
    on |= HAS_CAGE;
    v.push(Beat::of(WIND, on, r.range(4.2, 5.4) * slow));
    on |= HAS_COIL;
    // ---- the eyes one after the other, and the jaw before, between or after them
    let chin = r.below(3);
    for n in 0..3 {
        if n == chin {
            v.push(Beat::of(CHIN, on, r.range(3.4, 4.0) * slow));
            on |= HAS_JAW;
            continue;
        }
        let ill = l.soul && trouble < 2 && r.chance(0.34);
        let flag = if ill { ILL } else { 0 };
        v.push(Beat::of(EYE, on | flag, r.range(2.3, 2.8) * slow));
        // (which of them that was is known by which there are: the second time there is only one left)
        on |= if on & (HAS_BALL[0] | HAS_BALL[1]) == 0 { SOME } else { HAS_BALL[0] | HAS_BALL[1] };
        if ill {
            trouble += 1;
            v.push(Beat::of(SWAP, on | ILL, r.range(3.6, 4.4)));
        }
    }
    if l.soul && r.chance(0.45) {
        v.push(Beat::of(GAUGE, on, r.range(2.8, 3.4)));
    }
    // ---- a face; and if that is no good, another
    if l.soul && trouble < 2 && r.chance(0.42) {
        v.push(Beat::of(LAY, on | ILL, r.range(3.0, 3.6)));
        v.push(Beat::of(SPOIL, on | HAS_FACE | ILL, r.range(4.2, 5.0)));
        trouble += 1;
    }
    v.push(Beat::of(LAY, on, r.range(3.2, 3.8) * slow));
    on |= HAS_FACE;
    v.push(Beat::of(PRESS, on, r.range(3.2, 4.0) * slow));
    if trouble == 0 && r.chance(0.7 * afraid) {
        v.push(Beat::of(HUSH, on, r.range(2.6, 3.2)));
    }
    v.push(Beat::of(COMB, on, r.range(3.2, 3.8) * slow));
    on |= HAS_HAIR;
    v.push(Beat::of(SHUT, on, r.range(3.8, 4.6) * slow).does(Does::Copies(1)).at(0.66));
    v.push(Beat::new(BLOOM, r.range(2.2, 2.7) * slow));
    if !l.soul {
        v.push(Beat::of(REST, 0, 2.2));
        return v;
    }
    v.push(Beat::new(WAKE, r.range(2.1, 2.6)).does(Does::Wakes(1)).at(0.54));
    v.push(Beat::new(MEET, r.range(4.0, 4.8)));
    v.push(Beat::new(PAIR, if seen { r.range(3.4, 4.6) } else { r.range(2.4, 3.0) }));
    v.push(Beat::new(SHOW, r.range(3.4, 4.4)));
    v.push(Beat::of(REST, 1, r.range(2.6, 3.2)));
    within_reason(v, 69.0)
}
/// The first eye that was put in, whichever that is: it is the dice of the beat that know (`eye`).
const SOME: u8 = HAS_BALL[0];

fn skills(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if l.sort != Sort::Head {
        return vec![];
    }
    let mut v = vec![Beat::new(PRICK, r.range(3.2, 4.0)), Beat::new(RISE, r.range(3.2, 4.2))];
    let mut left: Vec<u8> = (0..6).collect();
    let n = if l.soul { 3 + r.below(2) } else { 2 };
    let (mut last, mut slips) = (0, 0);
    for i in 0..n {
        last = left.remove(r.below(left.len()));
        // it does not come at once. And with one of them at least there is something that it does not get right
        v.push(Beat::of(TRADE, last | 8, r.range(5.6, 7.0)));
        if l.soul && (r.chance(0.4) || i + 1 == n && slips == 0) {
            v.push(Beat::of(SLIP, last, r.range(2.2, 3.0)));
            v.push(Beat::of(TRADE, last, r.range(3.0, 4.4)));
            slips += 1;
        }
    }
    v.push(Beat::of(KNOW, last, r.range(4.4, 5.4)).does(Does::Own(1)).at(0.34));
    v.push(Beat::of(REST, 2, r.range(2.6, 3.2)));
    within_reason(v, 68.0)
}
fn memories(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    if l.sort != Sort::Head {
        return vec![];
    }
    let mut v = vec![Beat::new(DIM, r.range(2.8, 3.6))];
    let n = if l.soul { 4 + r.below(3) } else { 2 };
    let mut one = r.below(2) as u8;
    // (what is on them: each has two sides)
    let mut sides = r.below(4) as u8;
    let (mut wiped, mut ran) = (false, false);
    for i in 0..n {
        let had = (i > 0) as u8 * 2;
        v.push(Beat::of(PLATE, one | had | sides << 2, r.range(5.0, 6.4)));
        if l.soul && r.chance(0.36) {
            v.push(Beat::of(STAY, one | sides << 2, r.range(2.8, 4.2)));
        }
        if l.soul && !wiped && i > 0 && r.chance(if l.awake { 0.6 } else { 0.35 }) || l.soul && !wiped && i + 1 == n {
            v.push(Beat::of(WIPE, one | sides << 2, r.range(4.6, 5.6)));
            wiped = true;
        }
        if !ran && i > 0 && i + 1 < n && r.chance(0.35) {
            v.push(Beat::of(FLOOD, one | (3 + r.below(3) as u8) << 2, r.range(4.6, 5.8)));
            ran = true;
        }
        if i + 1 < n {
            one = 1 - one;
            sides ^= if r.chance(0.6) { 1 << one } else { 0 };
        }
    }
    v.push(Beat::of(LAST, one | sides << 2, r.range(4.8, 5.6)).does(Does::Own(2)).at(0.72));
    v.push(Beat::of(REST, 3, r.range(2.6, 3.2)));
    within_reason(v, 69.0)
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        LOOK | SWAP => Touch::Looked,
        HUSH | PRESS | COMB => Touch::Held,
        GAUGE => Touch::Judged,
        STAND | EYE | SHUT | DIM => Touch::Waits,
        BLOOM | WAKE | MEET | PAIR | TRADE | LAST => Touch::Copied,
        SHOW => Touch::Looked,
        PRICK => Touch::Opened,
        PLATE | STAY | FLOOD => Touch::Read,
        WIPE => Touch::Washed,
        REST => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        LOOK => &[Heard(0.05, "reach", 0.25), Heard(0.30, "aperture", 0.25), Heard(0.70, "servo", 0.2)],
        HUSH => &[Heard(0.04, "cloth", 0.25), Heard(0.30, "silk", 0.2), Heard(0.74, "cloth", 0.2)],
        GAUGE => &[Heard(0.04, "trolley", 0.15), Heard(0.33, "click", 0.3), Heard(0.54, "trolley", 0.15), Heard(0.82, "tock", 0.3)],
        OPEN => &[Heard(0.05, "bone_fan", 0.3), Heard(0.50, "wipe", 0.25)],
        STAND => &[Heard(0.24, "clink", 0.25), Heard(0.79, "drop_in", 0.25), Heard(0.89, "ratchet", 0.3)],
        WIND => &[Heard(0.14, "wire_run", 0.3), Heard(0.40, "wire_run", 0.3), Heard(0.66, "wire_run", 0.3), Heard(0.90, "snip", 0.35)],
        EYE => &[Heard(0.26, "clink", 0.2), Heard(0.78, "pop", 0.25)],
        SWAP => &[Heard(0.05, "aperture", 0.3), Heard(0.33, "tock", 0.25), Heard(0.44, "pop", 0.3), Heard(0.64, "clink", 0.25), Heard(0.90, "pop", 0.25)],
        CHIN => &[Heard(0.18, "clink", 0.2), Heard(0.58, "click", 0.35), Heard(0.70, "porcelain", 0.3), Heard(0.77, "porcelain", 0.3), Heard(0.86, "porcelain", 0.3)],
        LAY => &[Heard(0.24, "cloth", 0.25), Heard(0.60, "tongue", 0.2), Heard(0.78, "wet_pull", 0.15)],
        PRESS => &[Heard(0.10, "silk", 0.2), Heard(0.30, "steam", 0.2), Heard(0.40, "drum_fingers", 0.25), Heard(0.66, "silk", 0.2)],
        SPOIL => &[Heard(0.17, "wet_pull", 0.25), Heard(0.43, "aperture", 0.25), Heard(0.82, "drop_in", 0.3)],
        COMB => &[Heard(0.24, "cloth", 0.2), Heard(0.72, "brush_stroke", 0.3), Heard(0.84, "brush_stroke", 0.3)],
        SHUT => &[Heard(0.06, "bone_fan", 0.4), Heard(0.44, "hatch", 0.2), Heard(0.60, "arc_snap", 0.4), Heard(0.66, "zap", 0.3), Heard(0.80, "arc_snap", 0.25)],
        BLOOM => &[Heard(0.14, "bone_fan", 0.4), Heard(0.30, "breath", 0.3)],
        WAKE => &[Heard(0.10, "servo", 0.2), Heard(0.52, "zap", 0.35), Heard(0.58, "gasp", 0.35)],
        MEET => &[Heard(0.04, "reach", 0.35), Heard(0.60, "reach", 0.2), Heard(0.86, "breath", 0.2)],
        PAIR => &[Heard(0.12, "tock", 0.3), Heard(0.42, "tock", 0.3), Heard(0.72, "tock", 0.3)],
        SHOW => &[Heard(0.05, "reach", 0.35), Heard(0.52, "silk", 0.2), Heard(0.64, "aperture", 0.25)],
        PRICK => &[Heard(0.05, "reach", 0.3), Heard(0.57, "needle", 0.4), Heard(0.62, "zap", 0.25)],
        RISE => &[Heard(0.06, "ratchet", 0.25), Heard(0.40, "silk", 0.2), Heard(0.66, "vertebra", 0.2)],
        TRADE => &[Heard(0.02, "pipe_note", 0.2), Heard(0.22, "bead", 0.25), Heard(0.44, "pipe_note", 0.2), Heard(0.62, "bead", 0.25), Heard(0.82, "bead", 0.25)],
        SLIP => &[Heard(0.05, "rattle", 0.25), Heard(0.44, "ratchet", 0.3)],
        KNOW => &[Heard(0.34, "bell", 0.25), Heard(0.46, "clunk", 0.25), Heard(0.64, "needle", 0.3)],
        DIM => &[Heard(0.05, "cloth", 0.25), Heard(0.40, "shutter", 0.25)],
        PLATE => &[Heard(0.16, "glass_flip", 0.3), Heard(0.42, "clink", 0.2), Heard(0.58, "wire_run", 0.15), Heard(0.72, "click", 0.35)],
        STAY => &[Heard(0.10, "breath", 0.2), Heard(0.40, "silk", 0.2)],
        FLOOD => &[Heard(0.05, "ratchet", 0.3), Heard(0.25, "glass_flip", 0.3), Heard(0.45, "ratchet", 0.3), Heard(0.65, "glass_flip", 0.3), Heard(0.85, "click", 0.3)],
        WIPE => &[Heard(0.10, "cloth", 0.25), Heard(0.34, "wipe", 0.3), Heard(0.54, "wipe", 0.3), Heard(0.74, "wipe", 0.25)],
        LAST => &[Heard(0.04, "wire_run", 0.15), Heard(0.50, "glass_flip", 0.3), Heard(0.72, "click", 0.3), Heard(0.80, "breath", 0.3)],
        REST => &[Heard(0.05, "reach", 0.25), Heard(0.80, "cloth", 0.2)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::TWINNER,
    draw: frame,
    calls: "the twinner",
    says: "One head goes in, and two come out. The first sits opposite, and sees it done.",
    ways: &[
        Way { calls: "build a second", says: "From the skull outwards, after whoever is in the other hand. It is woken when it is finished, and they are introduced.", plan: build },
        Way { calls: "copy what it can do", says: "What the one has in its hands, the other has in its hands. They are lent a pair to try it with.", plan: skills },
        Way { calls: "copy what it remembers", says: "Picture by picture, through the window. The first one keeps them as well. That is the trouble with it.", plan: memories },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("clockwork", 0.15)),
    places: 2,
    ports: &[],
    solid: &[[-56.0, 0.0, -36.0, 56.0, 34.0, 40.0], [-34.0, 34.0, -4.0, 34.0, 112.0, 46.0], [-74.0, 40.0, 8.0, -30.0, 84.0, 34.0], [30.0, 40.0, 8.0, 74.0, 84.0, 34.0]],
}];
