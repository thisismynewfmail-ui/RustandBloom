//! Where they are all given a face.
//!
//! A table that turns like the works of a clock, an eighth at a time, with eight moulds in it. In the middle of it, up to the hips, there sits something
//! with five arms. Two of them hold a bowl, and in the bowl is what the ladle has brought; one takes the wheel by its pegs and draws it on; one has a
//! brush, and goes over the empty moulds with it, along the nose and under the eyes, and that one has all the time in the world; and one has a hammer.
//!
//! The moulds are hollow faces, all from one pattern. The metal goes in flat. Nobody has ever been able to say why, but as it sets the face comes up
//! in it by itself, white, yellow, red and black, and it is always the same one. The one in the middle has it too. Its eyes are shut. It turns to
//! whoever comes in.
//!
//! Beside the wheel there is a crate with those that have come out otherwise.

use super::shapes::{Skin, OILED, RUB};
use crate::color::Rgb;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// ---- the beats
const FILL: u8 = 1;
const POUR: u8 = 2;
const STEP: u8 = 3;
const KNOCK: u8 = 4;
const OUT: u8 = 5;
const LOOK: u8 = 6;
const SPIN: u8 = 7;
const REST: u8 = 8;
// and what it does with somebody
const CUP: u8 = 9;
const GAZE: u8 = 10;
const STROKE: u8 = 11;
const NEAR: u8 = 12;
const GIVE: u8 = 13;

// ---- the joints
const WHEEL: u8 = 1;
const ROLLER: u8 = 2;
const HEAD: u8 = 6;
const NECK: u8 = 7;
const CHEST: u8 = 8;
const BOWL: u8 = 9;
/// the two that hold it; the one with the brush; the one that turns; the one with the hammer
const ARM: [[u8; 3]; 5] = [[10, 11, 12], [13, 14, 15], [16, 17, 18], [19, 20, 21], [22, 23, 24]];
const POOL: u8 = 25;
const INGOT: u8 = 26;
const LIFT: [u8; 2] = [27, 28];
const FINGERS: u8 = 29;
const TAP: u8 = 30;
const HEART: u8 = 31;
const MOULD: u8 = 40;
const HOLLOW: u8 = 50;
/// the metal in each of them, four times over: white, yellow, red, black
const METAL: [u8; 4] = [60, 70, 80, 90];

/// How far from the middle the moulds are, and how high what is in them stands; and what they go over by when they are emptied.
const OUTER: f32 = 60.0;
const BRIM: f32 = 42.0;
const HINGE: Vec3 = Vec3::new(0.0, 40.0, 78.0);
const BIG: f32 = 26.0;
/// Where the metal comes from above, and where what is finished goes.
const IN: Vec3 = Vec3::new(0.0, 84.0, -60.0);
const DONE: Vec3 = Vec3::new(0.0, 30.0, 96.0);
/// The bowl, as it is held; and the shoulders, the elbows and the wrists of all of them as they are drawn.
const HELD: Vec3 = Vec3::new(0.0, 69.0, -55.0);
const LIMBS: [[[f32; 3]; 3]; 5] = [
    [[-14.0, 75.0, -1.0], [-31.0, 62.0, -25.0], [-13.0, 66.0, -50.0]],
    [[14.0, 75.0, -1.0], [31.0, 62.0, -25.0], [13.0, 66.0, -50.0]],
    [[-12.0, 63.0, 3.0], [-32.0, 80.0, 6.0], [-54.0, 66.0, 0.0]],
    [[12.0, 61.0, -3.0], [34.0, 72.0, -36.0], [30.0, 52.0, -72.0]],
    [[5.0, 68.0, 10.0], [16.0, 60.0, 28.0], [9.0, 76.0, 40.0]],
];
/// The pegs of the wheel, by which it is taken: how far out, and how high.
const PEG: f32 = 81.0;
const PEGS: f32 = 50.0;

/// The face. There is one, and everything here has it. From the brow to the chin: how high, half as wide as it is there, and how far it comes forward at
/// the edge, over the eye, and in the middle.
const FACE: [(f32, f32, [f32; 3]); 9] = [
    (0.76, 0.13, [-0.05, 0.00, 0.01]),
    (0.62, 0.32, [0.00, 0.10, 0.12]),
    (0.36, 0.44, [0.05, 0.19, 0.22]),
    (0.15, 0.47, [0.06, 0.23, 0.21]),
    (0.03, 0.46, [0.05, 0.12, 0.21]),
    (-0.15, 0.43, [0.04, 0.17, 0.36]),
    (-0.27, 0.39, [0.03, 0.15, 0.20]),
    (-0.39, 0.32, [0.01, 0.13, 0.20]),
    (-0.58, 0.16, [-0.05, 0.05, 0.09]),
];
/// Draws it, looking to -z and turned by `q`, so large. `deep` is how far it stands out, against how it should: under nought it is hollow. `odd` is what is wrong
/// with it: how far its mouth is drawn down or up, how far open that is, and its eyes.
#[allow(clippy::too_many_arguments)]
fn visage(m: &mut M, o: Vec3, q: Quat, big: f32, deep: f32, t: &str, c: Rgb, line: Rgb, odd: [f32; 3]) {
    let at = |x: f32, y: f32, z: f32| o + q * (Vec3::new(x, y, -z * deep) * big);
    let p = |r: usize, n: usize| {
        let (y, w, h) = FACE[r];
        let (u, z) = [(-1.0, h[0]), (-0.46, h[1]), (0.0, h[2]), (0.46, h[1]), (1.0, h[0])][n];
        // (the corners of its mouth, and its brow)
        let pull = if n % 2 == 1 { match r { 6 | 7 => odd[0] * 0.09, 3 => -odd[0] * 0.05, _ => 0.0 } } else { 0.0 };
        let gape = match r { 7 => -odd[1] * 0.10, 8 => -odd[1] * 0.12, _ => 0.0 };
        at(u * w, y + pull + gape, z)
    };
    let mut v = vec![];
    for r in 0..8 {
        for n in 0..4 {
            v.push(([p(r, n + 1), p(r + 1, n + 1), p(r + 1, n), p(r, n)], 0.0));
        }
    }
    let from = m.q.len();
    m.faces(o, Vec3::new(0.44, 0.62, 0.14) * big, q, t, c, v);
    for (i, f) in m.q[from..].iter_mut().enumerate() {
        f.uv = f.p.map(|v| { let l = q.inverse() * (v - o); Vec2::new(l.x, l.y) / 32.0 });
        // (whatever is thick stays hot longest, and whatever stands out is worn: so one sees the nose and the lips, and round the eyes it is dark)
        let (r, n) = (i / 4, i % 4);
        let h = |r: usize, n: usize| FACE[r].2[[0, 1, 2, 1, 0][n]];
        let high = (h(r, n) + h(r, n + 1) + h(r + 1, n) + h(r + 1, n + 1)) * 0.25;
        let k = if deep < 0.0 { (1.3 - 3.0 * high).max(0.36) } else { (0.52 + 2.6 * high).min(1.2) * if r == 3 || r == 4 && (n == 1 || n == 2) { 0.84 } else { 1.0 } };
        f.tint = f.tint.map(|v| (v as f32 * k).min(255.0) as u8);
    }
    // two lids, shut; and a mouth that has nothing to say
    let t = if line.0 > 128 { "wax" } else { "cast_black" };
    let mut slit = |x: f32, y: f32, w: f32, h: f32, z: f32, lean: f32| {
        let z = z + if deep < 0.0 { -0.036 } else { 0.012 / deep.max(0.05) };
        m.decal([at(x + w, y + h + lean, z), at(x + w, y - h + lean, z), at(x - w, y - h - lean, z), at(x - w, y + h - lean, z)].map(|v| v.to_array()), t, line);
    };
    for s in LR {
        let h = 0.017 + 0.05 * odd[2];
        slit(s * 0.155, 0.032, 0.055, h, 0.150, -0.016 * s - 0.03 * odd[0] * s);
        slit(s * 0.265, 0.034, 0.055, h, 0.125, 0.020 * s - 0.03 * odd[0] * s);
    }
    slit(0.0, -0.335 - 0.05 * odd[1], 0.12, 0.012 + 0.06 * odd[1], 0.215, 0.0);
}
/// The same, before there is anything to be seen in it: as metal stands that has just been poured.
fn blank(m: &mut M, o: Vec3, q: Quat, big: f32, t: &str, c: Rgb) {
    let p = |r: usize, s: f32| o + q * (Vec3::new(s * FACE[r].1, FACE[r].0, 0.0) * big);
    let from = m.q.len();
    m.faces(o, Vec3::new(0.44, 0.62, 0.02) * big, q, t, c, (0..8).map(|r| ([p(r, 1.0), p(r + 1, 1.0), p(r + 1, -1.0), p(r, -1.0)], 0.0)));
    for f in &mut m.q[from..] {
        f.uv = f.p.map(|v| Vec2::new(v.x, v.z) / 32.0);
    }
}

/// Which way a mould lies from the middle, and which way is along the rim: the first in front, and on to the right of whoever sits there.
fn outward(deg: f32) -> (Vec3, Vec3) {
    let (s, c) = deg.to_radians().sin_cos();
    (Vec3::new(s, 0.0, -c), Vec3::new(c, 0.0, s))
}
/// On its back, with the crown to the middle: whoever stands outside sees it the right way up.
fn lying(o: Vec3) -> Quat {
    both(Vec3::Y, Vec3::NEG_Z, -o, Vec3::Y)
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    ground(m, &k, on);
    wheel(m, &k, on);
    sitter(m, &k);
    bowl(m, &k, on);
    limbs(m, &k);
    crate_of_them(m);
}

/// What it turns on, and what stands round it: water, a slide, a drain.
fn ground(m: &mut M, k: &Skin, on: bool) {
    let from = m.q.len();
    m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[87.0, 0.0], [85.0, 2.0], [0.0, 2.2]], 16, "scorched", W);
    for q in &mut m.q[from..] {
        q.uv = q.p.map(|v| Vec2::new(v.x, v.z) / 32.0);
    }
    m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[36.0, 2.0], [33.0, 20.0], [35.0, 21.0], [35.0, 25.0], [0.0, 26.0]], 12, "soot_brick", W);
    m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[28.0, 25.0], [26.0, 31.0], [20.0, 32.0]], 12, k.plate, k.coat);
    // four stands with a roller each, that the rim runs on; every one has a foot
    for i in 0..4 {
        let (o, t) = outward(i as f32 * 90.0 + 45.0);
        let at = |r: f32, y: f32, w: f32| (o * r + t * w + Vec3::Y * y).to_array();
        for w in LR {
            m.horn(&[at(70.0, 2.0, w * 11.0), at(72.0, 12.0, w * 8.0), at(73.0, 24.0, w * 6.4), at(73.0, 31.0, w * 6.4)], &[4.0, 2.8, 2.6, 3.2], 6, k.bone, k.tint);
        }
        m.taper(at(72.0, 2.0, 0.0), at(72.0, 6.0, 0.0), [26.0, 13.0], [20.0, 9.0], -(i as f32 * 90.0 + 45.0), k.plate, k.coat);
        m.joint(ROLLER + i, at(73.0, 30.6, 0.0), |m| {
            m.horn(&[at(68.0, 30.6, 0.0), at(78.0, 30.6, 0.0)], &[4.4, 5.0], 8, "steel", W);
            m.taper(at(78.4, 27.0, 0.0), at(78.4, 34.2, 0.0), [1.6, 0.8], [1.6, 0.8], 0.0, "brass", W);
        });
        m.horn(&[at(66.0, 30.6, 0.0), at(80.0, 30.6, 0.0)], &[1.5], 6, "brushed", W);
    }
    // ---- the water: a neck that comes up out of the floor on the far side, and bends over the rim, and has a rose for a mouth
    let at = |r: f32, y: f32| { let o = outward(135.0).0; (o * r + Vec3::Y * y).to_array() };
    m.gut(&[at(92.0, 2.0), at(95.0, 24.0), at(93.0, 52.0), at(80.0, 70.0), at(64.0, 69.0), at(60.0, 64.0)], 2.8, k.hose, hx(0x7A8488));
    m.lathe(at(60.0, 58.0), [0.0, 1.0, 0.0], &[[10.0, 0.0], [10.6, 1.6], [3.0, 6.6], [2.0, 8.0]], 9, "copper", OILED);
    m.lathe(at(60.0, 58.0), [0.0, 1.0, 0.0], &[[0.0, 0.4], [10.0, 0.0]], 9, "verdigris", W);
    m.taper(at(90.0, 0.8), at(91.0, 10.0), [14.0, 14.0], [8.0, 8.0], 45.0, k.plate, k.coat);
    m.horn(&[at(96.5, 34.0), at(100.0, 36.0)], &[1.0], 5, "brass", W);
    let o = outward(135.0).0;
    m.joint(TAP, at(100.0, 36.0), |m| {
        let c = o * 100.0 + Vec3::Y * 36.0;
        m.lathe(c.to_array(), o.to_array(), &[[3.2, 0.0], [4.6, 0.0], [4.6, 1.2], [3.2, 1.2]], 8, "red_lacquer", W);
        for a in 0..2 {
            let d = Quat::from_axis_angle(o, a as f32 * PI * 0.5) * Vec3::Y;
            m.taper((c - d * 3.6 + o * 0.6).into(), (c + d * 3.6 + o * 0.6).into(), [1.0, 1.0], [1.0, 1.0], 0.0, "red_lacquer", W);
        }
    });
    // what it runs into: a tray under that part of the rim
    m.lathe(at(60.0, 2.0), [0.0, 1.0, 0.0], &[[16.0, 0.0], [20.0, 8.0], [18.4, 8.0], [15.0, 1.6], [0.0, 1.4]], 10, "rust_plate", W);
    m.lathe(at(60.0, 7.4), [0.0, 1.0, 0.0], &[[18.0, 0.0], [0.0, 0.1]], 10, "water", hx(0x3A4448));
    // ---- the slide at the back, with rails to it, worn bright down the middle
    for q in LR {
        m.horn(&[[q * 14.0, 2.0, 76.0], [q * 14.6, 14.0, 80.0], [q * 14.6, 30.0, 84.0]], &[3.0, 2.0, 2.4], 6, k.bone, k.tint);
        m.taper([q * 14.6, 38.0, 80.4], [q * 14.6, 28.0, 88.0], [2.2, 7.0], [2.2, 5.0], 0.0, k.plate, k.coat);
    }
    m.taper([0.0, 36.0, 80.4], [0.0, 25.6, 88.0], [28.0, 2.0], [28.0, 2.0], 0.0, "brushed", OILED);
    m.taper([0.0, 24.0, 76.0], [0.0, 24.0, 88.0], [26.0, 2.4], [26.0, 2.4], 0.0, k.joint, W);
    // what lifts a mould there
    m.b(0.0, 2.0, 56.0, 14.0, 5.0, 12.0, k.plate);
    // ---- in front on the right: what drives it. It is in a cage, and it beats
    let (x, z) = (72.0, -68.0);
    m.lathe([x, 0.0, z], [0.0, 1.0, 0.0], &[[13.0, 0.0], [12.0, 4.0], [8.0, 5.4], [0.0, 5.6]], 10, k.plate, k.coat);
    m.joint(HEART, [x, 14.0, z], |m| {
        m.horn(&[[x, 5.6, z], [x + 0.6, 9.0, z], [x + 1.0, 14.0, z - 0.4], [x, 19.0, z], [x - 1.4, 22.0, z]], &[2.6, 6.4, 8.0, 6.2, 2.6], 8, "leather", hx(0x8A5A50));
        m.horn(&[[x - 5.0, 12.0, z - 2.0], [x - 6.4, 16.0, z - 2.4], [x - 4.0, 20.4, z - 1.0]], &[2.4, 3.6, 1.8], 6, "leather", hx(0x7A4C44));
    });
    for i in 0..6 {
        let (o, _) = outward(i as f32 * 60.0 + 20.0);
        let at = |r: f32, y: f32| [x + o.x * r, y, z + o.z * r];
        m.horn(&[at(10.6, 4.0), at(12.0, 12.0), at(10.4, 21.0), at(4.0, 26.0)], &[1.4, 1.5, 1.3, 0.9], 5, k.bone, k.tint);
    }
    m.round([x, 24.6, z], [x, 28.6, z], 4.6, 3.4, 8, k.joint, W);
    m.gut(&[[x, 27.0, z], [x + 1.0, 35.0, z + 5.0], [x - 6.0, 34.0, z + 18.0], [x - 18.0, 20.0, z + 28.0], [36.0, 14.0, -24.0]], 2.4, k.hose, RUB);
    m.gut(&[[x - 9.0, 6.0, z + 6.0], [x - 16.0, 4.4, z + 18.0], [x - 28.0, 4.2, z + 30.0], [30.0, 6.0, -18.0]], 1.5, "cable_red", W);
    if on { m.glow(x - 6.0, 4.4, z - 9.4, 1.8, 1.8, 1.2, "lamp_white", k.eye) } else { m.b(x - 6.0, 4.4, z - 9.4, 1.8, 1.8, 1.2, "glass_dark") }
    // drops of it, that have gone wide, and set
    for i in 0..9 {
        let (o, _) = outward(-50.0 + 14.0 * i as f32 + 8.0 * m.s.h(i));
        let r = 80.0 - 14.0 * m.s.h(i + 20);
        let big = 1.4 + 2.4 * m.s.h(i + 40);
        m.lathe([o.x * r, 2.0, o.z * r], [0.0, 1.0, 0.0], &[[big, 0.0], [big * 0.6, 0.7], [0.0, 0.7]], 6, if on && i % 3 == 0 { "slag" } else { "clinker" }, W);
    }
}

/// The wheel: a rim, eight ribs, and a mould between every two.
fn wheel(m: &mut M, k: &Skin, on: bool) {
    m.joint(WHEEL, [0.0, 38.0, 0.0], |m| {
        m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[78.0, 35.0], [84.0, 36.0], [85.0, 40.0], [83.0, 45.0], [79.0, 45.6], [78.0, 35.0]], 24, k.plate, k.coat);
        m.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[20.0, 33.0], [30.0, 34.0], [31.0, 40.0], [27.0, 45.0], [20.0, 45.0]], 16, k.plate, k.coat);
        for i in 0..8 {
            let (o, t) = outward(i as f32 * 45.0 + 22.5);
            let at = |r: f32, y: f32| (o * r + Vec3::Y * y).to_array();
            m.horn(&[at(26.0, 40.0), at(34.0, 41.6), at(50.0, 39.4), at(68.0, 40.0), at(80.0, 41.0)], &[4.4, 3.4, 2.5, 2.9, 4.2], 6, k.bone, k.tint);
            // a peg on the end of it, polished by being taken hold of
            m.horn(&[at(PEG, 43.0), at(PEG, 46.4), at(PEG, PEGS + 2.0), at(PEG, PEGS + 5.0)], &[3.2, 1.5, 1.5, 2.6], 7, "brushed", OILED);
            for q in LR {
                m.taper((o * 72.0 + t * q * 2.0 + Vec3::Y * 41.0).into(), (o * 78.0 + t * q * 11.0 + Vec3::Y * 41.0).into(), [3.4, 2.4], [3.4, 2.0], 0.0, k.joint, W);
            }
        }
        for i in 0..8u8 {
            mould(m, k, i, on);
        }
    });
    // what has been knocked out, until it is somebody else's
    let o = Vec3::new(0.0, BRIM, OUTER);
    m.joint(INGOT, o.to_array(), |m| {
        let q = lying(Vec3::Z);
        visage(m, o + Vec3::Y * 0.6, q, BIG * 0.98, 1.0, "concrete_dark", hx(0xD0C8C8), hx(0x382C30), [0.0; 3]);
        let side = |r: usize, s: f32, y: f32| { let (h, w, d) = FACE[r]; o + Vec3::Y * 0.6 + q * (Vec3::new(s * w, h, -d[0]) * BIG * 0.98) + Vec3::Y * y };
        for s in LR {
            for r in 0..8 {
                let v = [side(r, s, 0.0), side(r, s, -4.0), side(r + 1, s, -4.0), side(r + 1, s, 0.0)].map(|v| v.to_array());
                m.film(v, "concrete_dark", hx(0x8A8080));
            }
        }
        for r in [0, 8] {
            m.film([side(r, -1.0, 0.0), side(r, -1.0, -4.0), side(r, 1.0, -4.0), side(r, 1.0, 0.0)].map(|v| v.to_array()), "concrete_dark", hx(0x8A8080));
        }
        for (r, e) in [(0usize, 2usize), (2, 5), (5, 8)] {
            m.film([side(r, -1.0, -4.0), side(e, -1.0, -4.0), side(e, 1.0, -4.0), side(r, 1.0, -4.0)].map(|v| v.to_array()), "clinker", W);
        }
    });
}
/// One of the eight: a trough of black iron, the hollow in it, and four times over the metal that will be in that.
fn mould(m: &mut M, k: &Skin, i: u8, on: bool) {
    let (o, t) = outward(i as f32 * 45.0);
    let q = lying(o);
    let c = o * OUTER + Vec3::Y * BRIM;
    let hinge = o * HINGE.z + Vec3::Y * HINGE.y;
    m.joint(MOULD + i, hinge.to_array(), |m| {
        // its walls go round the face as a coffin goes round somebody
        let edge = |r: usize, s: f32, wide: f32| { let (h, w, _) = FACE[r]; c - o * h * (BIG + wide * 0.9) + t * s * (w * BIG + wide) };
        for s in LR {
            for (a, b) in [(0usize, 2usize), (2, 6), (6, 8)] {
                let (p, r) = (edge(a, s, 1.8) - Vec3::Y * 2.4, edge(b, s, 1.8) - Vec3::Y * 2.4);
                m.taper(p.into(), r.into(), [3.4, 9.0], [3.4, 9.0], along(r - p), k.plate, k.coat.scale(0.92));
            }
        }
        for r in [0, 8] {
            let (p, r) = (edge(r, -1.0, 2.6) - Vec3::Y * 2.4, edge(r, 1.0, 2.6) - Vec3::Y * 2.4);
            m.taper(p.into(), r.into(), [3.4, 9.0], [3.4, 9.0], along(r - p), k.plate, k.coat.scale(0.92));
        }
        let p = c - Vec3::Y * 8.0;
        m.taper((p - o * 15.0).into(), (p + o * 16.0).into(), [24.0, 1.6], [16.0, 1.6], along(o * 31.0), k.joint, W);
        m.horn(&[(hinge - t * 9.0).to_array(), (hinge + t * 9.0).to_array()], &[1.9], 6, "brushed", W);
        // the hollow. They follow one with their eyes, as hollow faces do; and these a little more than that
        m.joint(HOLLOW + i, (c - Vec3::Y * 1.0).to_array(), |m| {
            visage(m, c - Vec3::Y * 0.6, q, BIG, -0.62, "concrete", hx(0xA09498), hx(0x181214), [0.0; 3]);
        });
        for (n, id) in METAL.into_iter().enumerate() {
            m.joint(id + i, c.to_array(), |m| {
                m.glow = on && n < 3;
                let (t, tint, line) = [("melt", W, hx(0xF0A040)), ("melt", hx(0xF0A050), hx(0xA84818)), ("red_hot", hx(0xE09080), hx(0x481810)), ("concrete_dark", hx(0xD0C8C8), hx(0x382C30))][n];
                let big = BIG * [0.985, 0.98, 0.975, 0.97][n];
                let t = if on || n == 3 { t } else { "clinker" };
                if n == 0 { blank(m, c, q, big, t, tint) } else { visage(m, c, q, big, 1.0, t, tint, line, [0.0; 3]) }
                m.glow = false;
            });
        }
    });
}
/// How a bar that runs that way has to be turned about itself to stand upright: `M::taper` begins from wherever the shortest turn takes it.
fn along(way: Vec3) -> f32 {
    let w = way.normalize_or(Vec3::X);
    let x = Quat::from_rotation_arc(Vec3::Y, w) * Vec3::X;
    let z = Quat::from_rotation_arc(Vec3::Y, w) * Vec3::Z;
    // (its first width is to lie level)
    let level = w.cross(Vec3::Y).normalize_or(Vec3::X);
    (-level.dot(z)).atan2(level.dot(x)).to_degrees()
}

/// Whoever sits in the middle of it: hips, a back, ribs, and a face on a neck. There is nothing behind the face.
fn sitter(m: &mut M, k: &Skin) {
    // the hips, that grow out of what the wheel turns on
    for q in LR {
        m.horn(&[[q * 6.0, 30.0, 2.0], [q * 15.0, 38.0, 1.0], [q * 19.0, 47.0, -3.0], [q * 15.0, 52.0, -8.0], [q * 8.0, 49.0, -10.0]], &[5.0, 5.4, 4.0, 3.2, 2.0], 7, k.bone, k.tint);
        m.horn(&[[q * 18.0, 47.0, -2.0], [q * 14.0, 52.0, 6.0], [q * 5.0, 50.0, 11.0]], &[3.6, 3.4, 3.0], 6, k.bone, k.tint);
        m.film([[q * 18.0, 47.0, -3.0], [q * 9.0, 34.0, 1.0], [q * 5.0, 38.0, 9.0], [q * 8.0, 51.0, 9.0]], k.plate, k.coat);
    }
    m.taper([0.0, 28.0, 3.0], [0.0, 47.0, 6.0], [24.0, 20.0], [13.0, 10.0], 0.0, k.plate, k.coat);
    m.joint(CHEST, [0.0, 46.0, 5.0], |m| {
        m.spine([0.0, 44.0, 6.0], [0.0, 80.0, 3.0], 7, 5.4, [0.0, 0.0, 1.0], 2.6, k.bone, k.tint);
        for i in 0..3 {
            let y = 58.0 + i as f32 * 7.0;
            m.rib([0.0, y + 2.0, 7.0], [10.0, 12.6, 11.6][i], [14.0, 16.4, 13.6][i], 4.4 - i as f32 * 0.8, 1.3, 27.0, k.bone, k.tint.scale(0.95));
        }
        m.taper([0.0, 54.0, -7.4], [0.0, 74.0, -7.0], [8.0, 2.6], [11.0, 2.6], 0.0, k.plate, k.coat);
        // collar bones, and what the arms turn in: two above, and three where nobody has any
        for (i, [a, ..]) in LIMBS.into_iter().enumerate() {
            let a = Vec3::from(a);
            let from = if i < 2 { Vec3::new(a.x.signum() * 1.6, 77.0, -5.0) } else { Vec3::new(0.0, a.y - 2.0, 5.0) };
            m.horn(&[from.to_array(), (from.lerp(a, 0.55) + Vec3::Y * 1.8).to_array(), a.to_array()], &[1.5, 1.8, 3.2], 6, k.bone, k.tint);
            m.round((a - Vec3::Y * 2.6).into(), (a + Vec3::Y * 2.6).into(), 3.6, 3.2, 7, k.joint, W);
        }
        // what runs down its back
        for (x, t) in [(-3.0, k.hose), (0.6, "bio_conduit"), (3.4, k.hose)] {
            m.gut(&[[x, 78.0, 8.0], [x * 1.6, 68.0, 13.0], [x * 1.9, 56.0, 12.0], [x * 2.6, 44.0, 12.0], [x * 3.6, 33.0, 10.0]], 1.1, t, if t == "bio_conduit" { W } else { RUB });
        }
        m.joint(NECK, [0.0, 80.0, 2.0], |m| {
            m.spine([0.0, 79.0, 2.6], [0.0, 88.0, 0.0], 3, 3.2, [0.0, 0.0, 1.0], 0.6, k.bone, k.tint);
            m.joint(HEAD, [0.0, 88.0, 0.0], |m| {
                let o = Vec3::new(0.0, 90.0, -2.4);
                visage(m, o, Quat::IDENTITY, 15.0, 1.0, "plaster_white", hx(0xF0E4D0), hx(0x483C38), [0.0; 3]);
                // from behind one sees the inside of it, and what it hangs by
                visage(m, o + Vec3::Z * 0.7, Quat::from_rotation_y(PI), 15.0, -0.9, "concrete_dark", hx(0x8A7A70), hx(0x000000), [0.0; 3]);
                m.horn(&[[0.0, 87.0, 0.6], [0.0, 91.0, 0.0], [0.0, 95.0, -3.0]], &[1.5, 1.1, 0.7], 5, k.joint, W);
                for q in LR {
                    m.horn(&[[0.0, 91.0, 0.0], [q * 3.6, 91.6, -0.4], [q * 6.4, 91.0, -2.6]], &[0.7, 0.6, 0.7], 4, "brushed", W);
                    m.gut(&[[q * 1.0, 86.0, 2.6], [q * 3.4, 90.0, 3.6], [q * 3.0, 95.0, 1.4], [q * 1.0, 96.6, -2.0]], 0.45, "cable_red", W);
                }
            });
        });
    });
}

/// What it holds in two of its hands.
fn bowl(m: &mut M, k: &Skin, on: bool) {
    let o = HELD;
    m.joint(BOWL, o.to_array(), |m| {
        m.lathe(o.to_array(), [0.0, 1.0, 0.0], &[[0.0, -8.6], [6.0, -8.0], [11.4, -3.0], [13.6, 5.0], [14.4, 7.4], [12.6, 7.8]], 12, "scorched", W);
        m.glow = on;
        let from = m.q.len();
        m.lathe(o.to_array(), [0.0, 1.0, 0.0], &[[12.6, 7.8], [11.8, 3.0], [9.6, -2.4], [0.0, -6.0]], 12, "fire_brick", if on { hx(0xE8782C) } else { hx(0x8A7060) });
        for q in &mut m.q[from + 24..] {
            q.uv = q.p.map(|v| Vec2::new(v.x, v.z) / 32.0);
        }
        m.glow = false;
        // a lip, on the side away from whoever holds it
        for q in LR {
            m.horn(&[[q * 6.4, o.y + 5.6, o.z - 12.0], [q * 4.0, o.y + 7.0, o.z - 16.0], [q * 1.8, o.y + 7.0, o.z - 18.4]], &[1.6, 1.4, 0.7], 5, k.plate, k.coat);
        }
        m.taper([0.0, o.y + 4.0, o.z - 12.0], [0.0, o.y + 6.2, o.z - 18.4], [9.0, 1.6], [3.4, 1.2], 0.0, "scorched", W);
        for i in 0..7 {
            let (d, t) = outward(i as f32 * 51.4 + 26.0);
            m.taper((o + d * 13.4 + Vec3::Y * 7.0 - t * 2.6).into(), (o + d * 13.4 + Vec3::Y * 7.6 + t * 2.6).into(), [2.8, 2.2], [2.2, 1.4], 0.0, if i % 2 == 0 { "slag" } else { "clinker" }, W);
        }
        m.joint(POOL, (o + Vec3::Y * 4.4).to_array(), |m| {
            m.glow = on;
            let from = m.q.len();
            m.lathe((o + Vec3::Y * 4.4).to_array(), [0.0, 1.0, 0.0], &[[12.2, 0.0], [6.0, 0.2], [0.0, 0.0]], 10, if on { "melt" } else { "slag" }, W);
            for q in &mut m.q[from..] {
                q.uv = q.p.map(|v| Vec2::new(v.x, v.z) / 28.0);
            }
            m.glow = false;
        });
    });
}

/// One of its arms, on three joints: a bone, an elbow with a pin in it, two thin bones, and a wrist. `hand` is built where the wrist is.
fn arm(m: &mut M, ids: [u8; 3], [a, b, c]: [Vec3; 3], big: f32, k: &Skin, hand: impl FnOnce(&mut M)) {
    let side = (b - a).cross(c - b).normalize_or(Vec3::Z);
    let pin = |m: &mut M, p: Vec3, r: f32, w: f32, t: &str| m.round((p - side * w).into(), (p + side * w).into(), r, r, 7, t, W);
    m.joint(ids[0], a.into(), |m| {
        pin(m, a, big * 0.9, big * 0.8, k.joint);
        let at = |k: f32| a.lerp(b, k).to_array();
        m.horn(&[at(0.0), at(0.18), at(0.5), at(0.86), at(1.0)], &[big * 0.7, big * 0.86, big * 0.54, big * 0.56, big * 0.7], 6, k.bone, k.tint);
        m.hose((a + side * big * 0.8).into(), (b + side * big * 0.7).into(), big * 0.9, big * 0.24, k.hose, RUB);
        m.joint(ids[1], b.into(), |m| {
            pin(m, b, big * 0.74, big * 0.8, k.joint);
            pin(m, b, big * 0.32, big, "brass");
            for q in LR {
                let at = |k: f32| (b.lerp(c, k) + side * q * big * (0.40 - 0.16 * k)).to_array();
                m.horn(&[at(0.0), at(0.2), at(0.8), at(1.0)], &[big * 0.40, big * 0.44, big * 0.28, big * 0.38], 5, k.bone, k.tint.scale(1.03));
            }
            m.horn(&[b.lerp(c, 0.12).to_array(), b.lerp(c, 0.8).to_array()], &[big * 0.16], 4, "copper", W);
            m.joint(ids[2], c.into(), |m| {
                pin(m, c, big * 0.5, big * 0.6, k.joint);
                hand(m);
            });
        });
    });
}
/// Four fingers and a thumb, spread from `c` along `way` with the palm to `palm`: so long, and so far bent.
fn digits(m: &mut M, c: Vec3, way: Vec3, palm: Vec3, big: f32, bent: f32, k: &Skin) {
    let (w, p) = (way.normalize_or(Vec3::Y), palm.normalize_or(Vec3::Z));
    let s = w.cross(p).normalize_or(Vec3::X);
    m.taper(c.into(), (c + w * big * 0.9).into(), [big * 0.7, big * 0.34], [big * 0.9, big * 0.3], along(w) + 90.0 * (s.y.abs() > 0.7) as i32 as f32, k.bone, k.tint);
    for i in 0..5 {
        let (u, long) = if i == 4 { (-0.58, 0.66) } else { (i as f32 * 0.32 - 0.48, [0.9, 1.05, 1.0, 0.82][i]) };
        let root = c + (s * u * 0.75 + w * if i == 4 { 0.25 } else { 0.85 }) * big;
        let q = Quat::from_axis_angle(s, -bent * 0.5);
        let d = (w + s * u * 0.35).normalize();
        let (a, b) = (root + q * d * big * long * 0.55, root + q * d * big * long * 0.55 + q * q * d * big * long * 0.5);
        m.horn(&[root.to_array(), a.to_array(), b.to_array()], &[big * 0.13, big * 0.115, big * 0.05], 4, k.bone, k.tint);
    }
}
fn limbs(m: &mut M, k: &Skin) {
    let v = LIMBS.map(|l| l.map(Vec3::from));
    // ---- the two under the bowl, with the palms up
    for (i, q) in LR.into_iter().enumerate() {
        arm(m, ARM[i], v[i], 3.6, k, |m| {
            let c = v[i][2];
            digits(m, c, Vec3::new(-q * 0.8, -0.55, -0.5), Vec3::new(-q * 0.4, 0.9, 0.2), 7.0, 0.9, k);
        });
    }
    // ---- the one with the brush: the hand holds it as one holds a pen
    let c = v[2][2];
    arm(m, ARM[2], v[2], 3.2, k, |m| {
        digits(m, c, Vec3::new(-0.2, -1.0, 0.0), Vec3::X, 5.4, 1.5, k);
        m.horn(&[(c + Vec3::new(4.0, 6.0, 0.6)).to_array(), (c + Vec3::new(2.0, -6.0, 0.3)).to_array(), (c + Vec3::new(0.0, -15.0, 0.0)).to_array()], &[0.5, 0.8, 0.7], 5, "red_lacquer", W);
        m.horn(&[(c - Vec3::Y * 14.6).to_array(), (c - Vec3::Y * 17.0).to_array(), (c - Vec3::Y * 21.0).to_array()], &[1.0, 1.7, 0.3], 6, "sackcloth", hx(0x4A4240));
        m.round((c - Vec3::Y * 13.4).into(), (c - Vec3::Y * 15.6).into(), 1.1, 1.2, 6, "brass", W);
    });
    // ---- the one that takes the wheel by a peg
    let c = v[3][2];
    arm(m, ARM[3], v[3], 3.6, k, |m| {
        m.joint(FINGERS, c.to_array(), |m| digits(m, c, Vec3::new(0.0, -0.9, -0.5), Vec3::new(-0.6, 0.0, 0.8), 6.4, 2.2, k));
    });
    // ---- and the one with the hammer
    let c = v[4][2];
    arm(m, ARM[4], v[4], 3.4, k, |m| {
        digits(m, c, Vec3::new(-1.0, 0.0, 0.0), Vec3::new(0.0, -1.0, 0.0), 5.4, 2.6, k);
        let at = |x: f32, y: f32, z: f32| (c + Vec3::new(x - 3.0, y, z)).to_array();
        m.horn(&[at(0.0, -8.0, 0.0), at(0.0, 6.0, 0.0), at(0.0, 19.0, 0.0)], &[1.0, 0.9, 1.1], 6, "dark_planks", W);
        m.round(at(0.0, 19.0, -6.0), at(0.0, 19.0, 6.4), 3.4, 3.4, 8, "steel", W);
        m.round(at(0.0, 19.0, 6.4), at(0.0, 19.0, 9.0), 4.4, 4.0, 8, "brushed", W);
        m.round(at(0.0, 19.0, -6.0), at(0.0, 19.0, -9.0), 3.6, 1.2, 8, "steel", W);
    });
    // what lifts a mould on the far side, so that what is in it slides out
    let (a, b) = (Vec3::new(0.0, 6.0, 56.0), Vec3::new(0.0, 30.0, 53.0));
    m.joint(LIFT[0], a.into(), |m| m.horn(&[a.lerp(b, -0.04).to_array(), a.lerp(b, 0.62).to_array()], &[3.6], 8, k.joint, W));
    m.joint(LIFT[1], b.into(), |m| {
        m.horn(&[a.lerp(b, 0.16).to_array(), b.to_array()], &[1.9], 6, "brushed", W);
        m.round((b - Vec3::X * 4.0).into(), (b + Vec3::X * 4.0).into(), 2.2, 2.2, 7, "rubber", RUB);
    });
    // a pot of black wash, on a hook on its hip, with what has run down it
    m.lathe([-23.0, 45.6, 12.0], [0.0, 1.0, 0.0], &[[0.0, 0.0], [4.0, 0.0], [4.6, 7.0], [4.0, 7.0], [3.6, 5.6], [0.0, 5.6]], 8, "rust_plate", W);
    m.horn(&[[-16.0, 50.0, 8.0], [-20.0, 57.0, 11.0], [-23.0, 57.0, 12.0], [-27.0, 52.4, 13.0]], &[0.5], 4, "brushed", W);
}

/// In front, on the left: a crate. They ought all to be the same, and these are not. Each has come out with something of its own in its face.
fn crate_of_them(m: &mut M) {
    let (x, z) = (-70.0, -66.0);
    let round = 43.0f32;
    let turn = Quat::from_rotation_y(round.to_radians());
    let at = |a: f32, y: f32, b: f32| (Vec3::new(x, y, z) + turn * Vec3::new(a, 0.0, b)).to_array();
    for (a, b, w) in [(0.0, -10.0, 1.0), (0.0, 10.0, 1.0), (-14.0, 0.0, 0.0), (14.0, 0.0, 0.0f32)] {
        for i in 0..3 {
            let y = 3.6 + i as f32 * 5.4;
            let (p, q) = if w > 0.5 { (at(a - 15.0, y, b), at(a + 15.0, y, b)) } else { (at(a, y, b - 10.0), at(a, y, b + 10.0)) };
            m.taper(p, q, [1.2, 4.4], [1.2, 4.4], along(Vec3::from(q) - Vec3::from(p)), "grey_planks", hx(0x8A7A6A));
        }
    }
    m.taper(at(0.0, 0.6, 0.0), at(0.0, 2.6, 0.0), [28.0, 20.0], [28.0, 20.0], round, "grey_planks", hx(0x5A5048));
    m.taper(at(0.0, 2.6, 0.0), at(0.0, 8.0, 0.0), [26.4, 18.4], [24.0, 16.0], round, "clinker", W);
    let iron = hx(0x9A9294);
    // one that has begun to cry; one that smiles; one that has its mouth open; and one on end, that looks
    for (a, y, b, e, odd) in [(-3.0, 11.0, -2.4, [86.0, 90.0, 5.0], [-1.2, 0.1, 0.0]), (-1.0, 13.4, 3.0, [80.0, -90.0, -8.0], [1.0, 0.0, 0.0]), (-3.4, 18.0, 3.4, [58.0, 14.0, -6.0], [-0.8, 1.0, 0.6]), (9.4, 15.0, 0.0, [12.0, 28.0, 4.0], [0.2, 0.0, 1.0])] {
        let q = turn * turned(e[0], e[1], e[2]);
        let o = Vec3::from(at(a, y, b));
        visage(m, o, q, 14.0, 1.0, "concrete", iron, hx(0x181418), odd);
        visage(m, o + q * Vec3::Z * 0.8, q * Quat::from_rotation_y(PI), 14.0, -0.8, "clinker", W, hx(0x000000), [0.0; 3]);
    }
    // and one that somebody has stood up against the outside of it, looking into the room
    let q = turn * turned(13.0, 0.0, 5.0);
    let o = Vec3::from(at(-3.0, 10.6, -13.8));
    visage(m, o, q, 14.0, 1.0, "concrete", iron, hx(0x181418), [0.5, 0.25, 0.8]);
}

// ---------------------------------------------------------------------------------------- what it does

/// Which step it is, how many are to be cast, and which way it goes about this one: all in the byte a beat has.
fn told(step: usize, n: usize, kind: usize) -> u8 {
    step as u8 | ((n - 4) as u8) << 4 | (kind as u8) << 6
}
fn step_of(b: &Beat) -> i32 {
    (b.arg & 15) as i32
}
fn number(b: &Beat) -> i32 {
    4 + (b.arg >> 4 & 3) as i32
}
fn casting(l: &Cargo, r: &mut Rng, slow: f32) -> Vec<Beat> {
    match l.sort {
        Sort::Metal => {}
        // nobody can be cast who is not metal yet
        Sort::Body | Sort::Head => return holding(l, r, slow),
        _ => return vec![],
    }
    let k = 1.0 + 0.7 * slow;
    let n = 4 + r.below(3);
    let mut v = vec![Beat::of(FILL, told(0, n, r.below(2)), r.range(2.0, 2.8) * k)];
    for s in 0..n + 4 {
        if s < n {
            v.push(Beat::of(POUR, told(s, n, r.below(2)), r.range(2.2, 3.0) * k).does(Does::Pours).at(0.72));
        }
        if s >= 4 {
            // (some of them do not want to come out)
            let blows = if r.chance(0.35) { 1 + r.below(2) } else { 0 };
            v.push(Beat::of(KNOCK, told(s, n, blows), (1.7 + 0.55 * blows as f32) * r.range(0.95, 1.2)).does(Does::Copies(1)).at(0.72));
            v.push(Beat::of(OUT, told(s, n, 0), r.range(1.2, 1.7)).does(Does::Gives(1, 1)).at(0.9));
        }
        if s > 1 && s < n + 2 && r.chance(0.16 + 0.24 * slow) {
            v.push(Beat::of(LOOK, told(s, n, r.below(3)), r.range(1.8, 3.0) * k));
        }
        let b = Beat::of(STEP, told(s, n, 0), r.range(1.0, 1.4) * (1.0 + 0.3 * slow));
        v.push(if (1..=n).contains(&s) { b.does(Does::Sets).at(0.7) } else { b });
    }
    v.push(Beat::of(SPIN, told(n + 4, n, 0), r.range(3.6, 4.4)));
    v.push(Beat::of(REST, told(0, n, r.below(2)), r.range(1.6, 2.2)).does(Does::Gives(0, 2)).at(0.95));
    v
}
/// Somebody in the bowl. It holds them, and looks, though its eyes are shut; and goes over their face with the brush, as it does with the others; and
/// gives them back.
fn holding(l: &Cargo, r: &mut Rng, slow: f32) -> Vec<Beat> {
    let k = 1.0 + 0.6 * slow;
    let mut v = vec![Beat::of(CUP, r.below(2) as u8, r.range(2.4, 3.2))];
    if !l.soul {
        v.push(Beat::of(GAZE, r.below(4) as u8, r.range(1.0, 1.6)));
    } else {
        v.push(Beat::of(GAZE, r.below(4) as u8, r.range(2.4, 4.0) * k));
        for _ in 0..1 + r.below(2) {
            v.push(Beat::of(STROKE, r.below(3) as u8, r.range(3.0, 4.6) * k));
        }
        if r.chance(0.7) {
            v.push(Beat::of(NEAR, r.below(2) as u8, r.range(3.0, 4.4) * k));
        }
        if r.chance(0.4) {
            v.push(Beat::of(GAZE, r.below(4) as u8, r.range(1.8, 3.0) * k));
        }
    }
    v.push(Beat::of(GIVE, r.below(2) as u8, r.range(2.0, 2.8)).does(Does::Gives(0, 2)).at(0.9));
    v
}
fn cast(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    casting(l, r, 0.0)
}
fn slowly(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    casting(l, r, 1.0)
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        CUP => Touch::Taken,
        GAZE | NEAR => Touch::Looked,
        STROKE => Touch::Painted,
        GIVE => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

/// So far through an eighth: it is drawn tight, and goes all at once, and stands, and one hears it stand.
fn tick(t: f32) -> f32 {
    if t < 0.28 { 0.05 * ease(t / 0.28) } else if t < 0.62 { 0.05 + 0.95 * ease((t - 0.28) / 0.34) } else { let u = t - 0.62; 1.0 + 0.016 * (-9.0 * u).exp() * (u * 46.0).sin() }
}
/// How many eighths it has gone round.
fn gone(c: &Cue) -> f32 {
    let s = step_of(&c.beat) as f32;
    match c.beat.what {
        FILL | POUR | KNOCK | OUT | LOOK => s,
        STEP => s + tick(c.since()),
        // it is let run, twice round from where it began, and somebody puts a hand on it
        SPIN => s + (16.0 - s) * ease(((c.k - 0.12) / 0.80).clamp(0.0, 1.0)),
        _ => 0.0,
    }
}
fn casts(c: &Cue) -> bool {
    matches!(c.beat.what, FILL | POUR | STEP | KNOCK | OUT | LOOK | SPIN)
}
/// How long ago, in eighths, a mould was poured, if it has been and has not been emptied; how full it is.
fn within(c: &Cue, i: usize) -> Option<(f32, f32)> {
    if !casts(c) || c.is(SPIN) || c.is(FILL) {
        return None;
    }
    let turn = ((8 - i) % 8) as i32;
    let (s, n) = (step_of(&c.beat), number(&c.beat));
    if turn >= n || s < turn || s > turn + 4 {
        return None;
    }
    let age = gone(c) - turn as f32;
    if s == turn && c.is(POUR) {
        let k = c.from(0.24, 0.72);
        return (k > 0.0).then_some((0.0, k));
    }
    if s == turn + 4 && (c.is(KNOCK) && c.done() || matches!(c.beat.what, OUT | LOOK | STEP)) {
        return None;
    }
    // (it goes on cooling while the wheel stands)
    Some((age + if s < turn + 4 && !c.is(STEP) { 0.10 * c.k } else { 0.0 }, 1.0))
}
/// How far a mould has been tipped up at the back, degrees.
fn tipped(c: &Cue) -> f32 {
    let most = 52.0;
    match c.beat.what {
        KNOCK => most * c.from(0.0, 0.34) - 3.0 * knocks(c).1,
        OUT => most * (1.0 - c.from(0.45, 0.95)),
        _ => 0.0,
    }
}
/// The hammer: how far it is drawn back, 0..1, and how hard it has just struck.
fn knocks(c: &Cue) -> (f32, f32) {
    if !c.is(KNOCK) {
        return (0.0, 0.0);
    }
    // so many blows between here and there, and with the last of them it comes out
    let n = 1.0 + (c.beat.arg >> 6) as f32;
    let (from, to) = (0.22, c.beat.when);
    let u = (c.k - from) / (to - from) * n;
    if u < 0.0 { return (ease((c.k / from).min(1.0)) * 0.4, 0.0) }
    let (whole, part) = (u.floor(), u.fract());
    let back = if u >= n { 0.0 } else if part < 0.6 { 0.4 * (whole == 0.0) as i32 as f32 * (1.0 - part / 0.6) + ease(part / 0.6) } else { 1.0 - ((part - 0.6) / 0.4).powi(2) };
    let since = if u >= n { (u - n) / n } else if whole > 0.0 { part / n } else { 9.0 };
    (back, (1.0 - since * 5.0).clamp(0.0, 1.0))
}
/// What is left in the bowl, 0..1.
fn left(c: &Cue) -> f32 {
    let (s, n) = (step_of(&c.beat) as f32, number(&c.beat) as f32);
    match c.beat.what {
        FILL => 0.12 + 0.88 * c.from(0.1, 0.7),
        POUR => 1.0 - 0.88 * (s + c.from(0.24, 0.76)) / n,
        STEP | KNOCK | OUT | LOOK => 1.0 - 0.88 * ((s + if s < n && !c.is(STEP) { 1.0 } else { 0.0 }).min(n) + if c.is(STEP) { (s < n) as i32 as f32 } else { 0.0 }).min(n) / n,
        CUP | GAZE | STROKE | NEAR | GIVE => 0.0,
        _ => 0.12,
    }
}
/// Where the middle of the bowl is, and how far it is tipped away from whoever holds it.
fn bowl_at(c: &Cue) -> (Vec3, f32) {
    let breath = Vec3::Y * 0.5 * c.sway(0.13, 0.0);
    // (low before it, for the ladle comes over it with its bottom first; unless there is somebody in it)
    let calm = HELD + breath - Vec3::Y * if matches!(c.beat.what, CUP | GAZE | STROKE | NEAR | GIVE) { 0.0 } else { 5.4 };
    let under = Vec3::new(0.0, 70.0, -60.0);
    match c.beat.what {
        // out to where it comes down, and it gives a little with the weight
        FILL => (calm.lerp(under, c.over(0.0, 0.2, 0.75, 1.0)) - Vec3::Y * 2.4 * c.over(0.2, 0.6, 0.8, 1.0), 0.0),
        POUR => { let k = c.over(0.02, 0.24, 0.72, 0.98); let low = 26.0 + 34.0 * (1.0 - left(c)); (calm.lerp(Vec3::new(0.0, 66.0, -44.0), k), low * c.over(0.10, 0.34, 0.68, 0.92)) }
        CUP => (calm.lerp(under - Vec3::Y * 1.0, 1.0 - c.from(0.5, 1.0)) - Vec3::Y * 3.0 * c.over(0.22, 0.4, 0.45, 0.8), 0.0),
        GAZE => (calm + Vec3::new(2.4 * c.sway(0.2, 0.0), 1.0, 5.0) * hump(c.k), 3.0 * hump(c.k)),
        STROKE => (calm + Vec3::new(-6.0, 0.0, 4.0) * hump(c.k).min(0.7) / 0.7, 4.0 * hump(c.k)),
        // up to its own face, as one looks at a likeness beside whoever it is of
        NEAR => (calm + Vec3::new(0.0, 5.0, 24.0) * c.over(0.0, 0.35, 0.7, 1.0), -4.0 * c.over(0.2, 0.4, 0.6, 0.8)),
        GIVE => (calm.lerp(under, c.from(0.0, 0.5)), 0.0),
        _ => (calm, 0.0),
    }
}
/// Where whoever is in the bowl has the end of their neck, against the middle of that: they sit in it, or it is a head, and stands.
fn sits(l: &Cargo) -> Vec3 {
    if l.sort == Sort::Body { Vec3::new(0.0, 14.0, 2.0) } else { Vec3::new(0.0, -2.0, 0.0) }
}

fn pose(c: &Cue, j: &mut Joints) {
    let b = c.beat;
    let round = gone(c) + 0.006 * c.jam * (c.now * 27.0).sin();
    let busy = !c.is(IDLE);
    // ---- the wheel, and what runs under it
    j.turn(WHEEL, Vec3::Y, -45.0 * round);
    for i in 0..4 {
        j.turn(ROLLER + i, outward(i as f32 * 90.0 + 45.0).0, 45.0 * round * 84.0 / 4.7);
    }
    let up = tipped(c);
    for i in 0..8usize {
        let (o, t) = outward(i as f32 * 45.0);
        // the one that is at the back is lifted by its inner end
        let here = (i as i32 + step_of(&b)).rem_euclid(8);
        if casts(c) && here == 4 && up > 0.01 {
            j.turn(MOULD + i as u8, t, -up);
        }
        // hollow faces turn to whoever goes by. These do it a little more than others
        let at = Quat::from_rotation_y((-45.0 * round).to_radians());
        if let Some(e) = c.eye {
            let d = at.inverse() * e;
            let near = (1.0 - (d.x.hypot(d.z) - 90.0) / 130.0).clamp(0.0, 1.0);
            let side = (d - o * OUTER).normalize_or(Vec3::Y);
            j.turn(HOLLOW + i as u8, t, -11.0 * near * side.dot(o)).turn(HOLLOW + i as u8, o, 11.0 * near * side.dot(t));
        }
        // ---- and what is in it: flat as it comes in, and then the face comes up; and one colour through another
        let (age, full) = within(c, i).unwrap_or((0.0, 0.0));
        let deep = 0.04 + 0.96 * ease(((age - 0.35) / 1.7).clamp(0.0, 1.0));
        for (n, id) in METAL.into_iter().enumerate() {
            let shows = match n { 0 => age < 1.2, 1 => (0.55..2.4).contains(&age), 2 => (1.5..3.6).contains(&age), _ => age > 2.75 };
            if full <= 0.0 || !shows {
                j.size(id + i as u8, Vec3::splat(0.01)).slide(id + i as u8, Vec3::Y * -5.0);
                continue;
            }
            // (each of them pushes up through the one before it)
            let from = [-1.0, 0.55, 1.5, 2.75][n];
            let rise = ((age - from) / 0.6).clamp(0.0, 1.0);
            j.size(id + i as u8, Vec3::new(0.4 + 0.6 * full.powf(0.5), deep, 0.4 + 0.6 * full.powf(0.5)));
            j.slide(id + i as u8, Vec3::Y * (-5.4 * (1.0 - full) - 0.9 * (1.0 - rise)));
        }
    }
    // (two beats and a rest)
    let x = (c.t * if busy { 1.15 } else { 0.7 }).fract();
    let bump = |at: f32| (1.0 - ((x - at) / 0.10).abs()).max(0.0);
    j.size(HEART, Vec3::splat(0.94 + 0.11 * bump(0.12) + 0.07 * bump(0.36)));
    // ---- what has come out
    let release = slid(0.0);
    let (at, turn) = match b.what { KNOCK if c.done() => slid(0.18 * c.from(b.when, 1.0)), OUT => slid(0.18 + 0.82 * c.from(0.0, 0.86)), _ => release };
    let out = c.is(KNOCK) && c.done() || c.is(OUT) && !c.done();
    j.slide(INGOT, at - Vec3::new(0.0, BRIM, OUTER)).turn(INGOT, Vec3::X, turn).size(INGOT, Vec3::splat(if out { 1.0 } else { 0.01 }));
    let push = if up > 0.5 { let i = (4 - step_of(&b)).rem_euclid(8) as usize; let (o, _) = outward(i as f32 * 45.0); j.point(MOULD + i as u8, (o * 53.0 + Vec3::Y * 31.6).to_array()) } else { Vec3::new(0.0, 28.0, 53.0) };
    j.ram(LIFT[0], LIFT[1], Vec3::new(0.0, 24.0, -3.0), Vec3::new(0.0, 6.0, 56.0), push);
    let wet = (0..8).any(|i| within(c, i).is_some_and(|w| (2.2..3.9).contains(&w.0)));
    j.turn(TAP, outward(135.0).0, if wet { 140.0 } else { 0.0 } + 3.0 * c.sway(0.07, 0.0));

    // ---- whoever sits there. It breathes, though there is nothing in its ribs to do that with
    let breath = c.sway(0.13, 0.0);
    let lean = match b.what { POUR => 7.0 * c.over(0.0, 0.3, 0.7, 1.0), GAZE => 9.0 * hump(c.k), NEAR => 6.0 * c.over(0.2, 0.5, 0.7, 1.0), STROKE => 5.0 * hump(c.k), STEP => 3.0 * hump((c.since() / 0.9).min(1.0)), _ => 0.0 };
    let twist = match b.what { KNOCK => 10.0 * (1.0 - knocks(c).0) * c.from(0.1, 0.3), STEP => -9.0 * ease((c.since() / 0.62).min(1.0)) * (1.0 - c.from(0.75, 1.0)), _ => 0.0 } + 1.6 * c.sway(0.05, 0.2);
    j.turn(CHEST, Vec3::X, -lean + 1.0 * breath).turn(CHEST, Vec3::Y, twist);
    // ---- the bowl
    let (at, tip) = bowl_at(c);
    j.slide(BOWL, at - HELD).turn(BOWL, Vec3::X, -tip).turn(BOWL, Vec3::Z, 1.6 * c.sway(0.11, 0.3));
    let much = left(c);
    let low = -8.0 * (1.0 - much);
    j.slide(POOL, Vec3::new(0.0, low, -0.09 * tip)).turn(POOL, Vec3::X, tip).turn(POOL, Vec3::Y, c.t * 9.0);
    j.size(POOL, Vec3::splat(if much < 0.02 { 0.02 } else { 0.55 + 0.45 * much.powf(0.6) }));
    for (i, q) in LR.into_iter().enumerate() {
        let w = j.point(BOWL, (HELD + Vec3::new(q * 13.4, -3.0, 6.0)).into());
        j.reach(ARM[i], w, Vec3::new(q * 1.0, -0.35, 0.3));
        j.face(ARM[i][2], Quat::from_mat3a(&j.at(BOWL).matrix3).normalize(), 1.0);
    }

    // ---- the brush. On the left, where they are empty again, or have not been full: down the nose, along under one eye and then the other, and round the lips
    let place = outward(-90.0).0 * OUTER + Vec3::Y * BRIM;
    let face_of = |x: f32, y: f32, z: f32| place + lying(outward(-90.0).0) * Vec3::new(x, y, -z) * BIG;
    let u = (c.t * if busy { 0.16 } else { 0.07 }).fract();
    let path = [(0.0, 0.40), (0.0, -0.10), (0.24, -0.04), (0.26, 0.06), (0.10, 0.06), (-0.10, 0.06), (-0.26, 0.06), (-0.24, -0.04), (-0.12, -0.33), (0.12, -0.33), (0.0, -0.50), (0.30, 0.10)];
    let s = u * path.len() as f32;
    let (a, z) = (path[s as usize % path.len()], path[(s as usize + 1) % path.len()]);
    let f = ease(s.fract());
    let (x, y) = (a.0 + (z.0 - a.0) * f, a.1 + (z.1 - a.1) * f);
    let lifted = match b.what { STEP => c.over(0.0, 0.16, 0.7, 1.0), SPIN => 1.0 - c.from(0.95, 1.0) * 0.4, STROKE | NEAR | CUP | GIVE => 1.0, _ => 0.0 };
    let dab = face_of(x, y, -0.10) + Vec3::Y * (1.6 + 1.2 * (s * TAU).sin().max(0.0) + 15.0 * lifted);
    let slant = Vec3::new(0.35, 1.0, 0.30).normalize();
    let mut brush = (dab, slant);
    if c.is(STROKE) {
        // down their nose, and under their eyes. It is quite cold
        let n = b.arg.min(2) as f32;
        let k = c.over(0.0, 0.32, 0.68, 1.0);
        let w = j.point(BOWL, (HELD + c.load.map_or(Vec3::ZERO, |l| sits(&l)) + Vec3::Y * 6.5).into());
        let v = ((c.k - 0.32) / 0.36).clamp(0.0, 1.0) * (1.0 + n * 0.5);
        // (they have been turned round to it: so it is on this side that their face is)
        let near = if c.load.is_some_and(|l| l.sort == Sort::Body) { 1.2 } else { 6.4 };
        let t = w + Vec3::new(3.0 * (v * TAU).sin(), 3.0 * (v * PI * 1.5).cos(), near);
        brush = (dab.lerp(t, k), slant.lerp(Vec3::new(-0.80, 0.42, 0.34), k).normalize());
    }
    let (tip, d) = brush;
    j.reach(ARM[2], tip + d * 21.0, Vec3::new(-0.2, 1.0, 0.3));
    j.face(ARM[2][2], both(Vec3::NEG_Y, Vec3::X, -d, Vec3::X), 1.0);

    // ---- the hand that draws the wheel on. It goes with the peg; and lets go, and goes back over the next one, and waits with its fingers round it
    let peg = |deg: f32, high: f32, r: f32| outward(deg).0 * r + Vec3::Y * high;
    let (hand, shut, deg) = match b.what {
        STEP => { let a = 22.5 + 45.0 * tick(c.since()); (peg(a, PEGS + 1.0, PEG), 1.0, a) }
        SPIN => { let k = ease(((c.k - 0.02) / 0.2).clamp(0.0, 1.0)); let back = c.from(0.55, 0.9); let a = 67.5 - 45.0 * c.from(0.0, 0.10) + 30.0 * k * (1.0 - back); (peg(a, PEGS + 1.0 + 16.0 * c.over(0.14, 0.3, 0.8, 0.96), PEG - 10.0 * c.over(0.14, 0.3, 0.8, 0.96)), 1.0 - c.over(0.12, 0.2, 0.88, 0.98), a) }
        _ => {
            // (after a step it is at the far end, and has to go back for the next)
            let k = if c.was.what == STEP { c.from(0.05, 0.55) } else { 1.0 };
            let a = 67.5 - 45.0 * k;
            let drum = if k >= 1.0 { 1.4 * (c.t * 5.0).sin().max(0.0) * ((c.t * 0.23).sin() > 0.4) as i32 as f32 } else { 0.0 };
            (peg(a, PEGS + 1.0 + 11.0 * hump(k) + drum, PEG - 4.0 * hump(k)), 1.0 - hump(k), a)
        }
    };
    let (o, t) = outward(deg);
    j.reach(ARM[3], hand - o * 4.0 + Vec3::Y * 3.0, Vec3::new(0.0, 1.0, 0.0));
    j.face(ARM[3][2], both(Vec3::new(0.0, -0.9, -0.5), Vec3::new(-0.6, 0.0, 0.8), o * 0.8 - Vec3::Y * 0.6, t), 1.0);
    j.turn(FINGERS, Vec3::X, 26.0 * (1.0 - shut));

    // ---- the hammer: drawn back over its shoulder, and against the bottom of the mould
    let (back, hit) = knocks(c);
    let rest = (Vec3::new(11.0, 63.0, 32.0), Vec3::new(0.12, 0.95, -0.25).normalize());
    let high = (Vec3::new(9.0, 82.0, 26.0), Vec3::new(0.0, 0.62, -0.80).normalize());
    let down = (Vec3::new(3.0, 60.0, 40.0), Vec3::new(0.0, -0.30, 0.95).normalize());
    let (w, up) = if c.is(KNOCK) {
        let ready = c.from(0.0, 0.2) * (1.0 - c.from(0.84, 1.0));
        let v = (down.0.lerp(high.0, back), down.1.lerp(high.1, back).normalize());
        (rest.0.lerp(v.0, ready), rest.1.lerp(v.1, ready).normalize())
    } else { (rest.0 + Vec3::Y * 0.8 * breath, rest.1) };
    j.reach(ARM[4], w - Vec3::Y * 1.6 * hit, Vec3::new(0.9, 0.3, -0.2));
    let head = Vec3::X.cross(up).normalize_or(Vec3::Z);
    j.face(ARM[4][2], both(Vec3::Y, Vec3::Z, up, -head), 1.0);

    // ---- the face. It has its eyes shut, and knows
    let from = j.pivot(HEAD);
    let work = match b.what {
        FILL => Some(at + Vec3::Y * 4.0),
        POUR => Some(outward(0.0).0 * OUTER + Vec3::Y * BRIM),
        // (right round, for there is nothing that keeps it from that)
        KNOCK | OUT => Some(Vec3::new(0.0, 50.0, 70.0)),
        LOOK => Some(outward([45.0, 90.0, -90.0][(b.arg >> 6) as usize % 3]).0 * OUTER + Vec3::Y * BRIM),
        CUP | GAZE | STROKE | NEAR => c.load.map(|l| j.point(BOWL, (HELD + sits(&l) + Vec3::Y * 6.0).into())),
        _ => None,
    };
    let idle = outward(50.0 * c.sway(0.023, 0.0)).0 * 150.0 + Vec3::Y * 60.0;
    let seen = c.eye.unwrap_or(idle);
    // (now and then, in the middle of it, up at whoever stands there)
    let glance = if matches!(b.what, POUR | FILL) { 1.0 } else { 0.0 } * ease((((c.t * 0.21 + c.die(4)).fract() - 0.80) * 12.0).clamp(0.0, 1.0)) * ease(((1.0 - (c.t * 0.21 + c.die(4)).fract()) * 16.0).clamp(0.0, 1.0));
    let onto = work.map_or(seen, |w| w.lerp(seen, glance));
    let d = onto - from;
    let yaw = d.x.atan2(-d.z).to_degrees();
    let pitch = d.y.atan2(d.x.hypot(d.z).max(4.0)).to_degrees().clamp(-62.0, 25.0);
    // round with the neck, as far as it likes, and up and down with the head; and on one side, when somebody speaks
    j.turn(NECK, Vec3::Y, -yaw - twist).turn(NECK, Vec3::X, 0.25 * pitch);
    j.turn(HEAD, Vec3::X, 0.75 * pitch).turn(HEAD, Vec3::Z, 14.0 * c.voice + if c.is(GAZE) { [-16.0, 16.0, 8.0, 0.0][b.arg as usize % 4] * hump(c.k) } else { 4.0 * c.sway(0.04, 0.1) });
}
/// Out of the mould at the back, over its edge, down the slide: where the middle of it is, and how far it leans.
fn slid(k: f32) -> (Vec3, f32) {
    let way = [(HINGE + Quat::from_rotation_x(52.0f32.to_radians()) * Vec3::new(0.0, BRIM - HINGE.y, OUTER - HINGE.z), 52.0), (Vec3::new(0.0, 50.0, 74.0), 52.0), (Vec3::new(0.0, 38.0, 84.0), 48.0), (Vec3::new(0.0, 31.6, 92.0), 20.0), (DONE, 0.0)];
    let s = k.clamp(0.0, 1.0) * 4.0;
    let i = (s as usize).min(3);
    let f = s - i as f32;
    (way[i].0.lerp(way[i + 1].0, f), way[i].1 + (way[i + 1].1 - way[i].1) * f)
}

fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load?;
    let b = &c.beat;
    let small = |at: Vec3, by: f32| Some(Grip { held: Held { size: Vec3::splat(by), ..Held::hung() }, ..Grip::new(place(at, Quat::IDENTITY)) });
    match hand {
        0 if matches!(l.sort, Sort::Body | Sort::Head) => {
            // somebody: down into two hands, and there they sit with their knees drawn up, and at the end they are held out again
            let q = Quat::from_mat3a(&j.at(BOWL).matrix3).normalize();
            let in_it = j.point(BOWL, (HELD + sits(&l)).into());
            let (at, curl) = match b.what {
                CUP => { let k = c.from(0.08, 0.42); (IN.lerp(in_it, k), c.from(0.0, 0.34)) }
                GIVE => { let k = c.from(0.45, 0.88); (in_it.lerp(IN, k), 1.0 - 0.6 * c.from(0.6, 1.0)) }
                IDLE => (IN, 0.0),
                _ => (in_it, 1.0),
            };
            let turn = if matches!(b.what, CUP | GIVE | IDLE) { Quat::IDENTITY } else { q };
            // (and they look at whoever holds them: they are turned round to it, in the palms of its hands)
            let round = match b.what { CUP => c.from(0.5, 1.0), GAZE | STROKE | NEAR => 1.0, GIVE => 1.0 - c.from(0.0, 0.4), _ => 0.0 };
            let turn = turn * Quat::from_rotation_y(PI * round);
            Some(Grip { at: place(at, turn), held: Held { curl, slack: if l.awake { 0.3 } else { 1.0 }, ..Held::hung() } })
        }
        0 => {
            // what the ladle brought is in the bowl, and then in eight pieces. At the end there is as much of it here as in an empty ladle
            let pool = j.point(BOWL, (HELD + Vec3::Y * (4.4 - 8.0 * (1.0 - left(c)))).into());
            match b.what {
                FILL => { let k = c.from(0.02, 0.5); small(IN.lerp(pool, k), 0.8 * (1.0 - k) + 0.02) }
                REST => small(pool.lerp(IN, c.from(0.1, 0.9)), 0.02),
                IDLE => small(IN, 0.02),
                _ => small(pool, 0.02),
            }
        }
        1 if c.is(KNOCK) && c.done() || c.is(OUT) => {
            let m = j.grip(INGOT);
            Some(Grip { at: m, held: Held { size: Vec3::splat(0.2), ..Held::hung() } })
        }
        _ => None,
    }
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let b = &c.beat;
    let flick = 0.92 + 0.05 * (c.now * 11.0).sin() + 0.03 * (c.now * 27.0).sin();
    let much = left(c);
    let pool = j.point(BOWL, (HELD + Vec3::Y * 6.0).into());
    if much > 0.02 {
        out.push(Fx { what: Stuff::Glow, at: pool + Vec3::Y * 4.0, way: Vec3::X * (50.0 + 60.0 * much), much: (0.3 + 0.7 * much) * flick, hue: 0xFFB860 });
        out.push(Fx { what: Stuff::Embers, at: pool, way: Vec3::Y * 34.0, much: 0.04 + 0.25 * much, hue: 0xFFB050 });
    }
    // ---- light out of every one that is still hot; and it goes from one to the other as the wheel does
    let wheel = |deg: f32, r: f32, y: f32| outward(deg).0 * r + Vec3::Y * y;
    let mut steams = 0.0f32;
    for i in 0..8 {
        let Some((age, full)) = within(c, i) else { continue };
        let at = wheel(45.0 * (i as f32 + gone(c)), OUTER, BRIM + 5.0);
        let hot = (1.0 - age / 3.2).clamp(0.0, 1.0) * full;
        if hot > 0.03 {
            let hue = if age < 0.8 { 0xFFD890 } else if age < 1.8 { 0xFFA040 } else { 0xE85020 };
            out.push(Fx { what: Stuff::Glow, at: at + Vec3::Y * 4.0, way: Vec3::X * (30.0 + 50.0 * hot), much: 0.9 * hot, hue });
            out.push(Fx { what: Stuff::Smoke, at, way: Vec3::Y * 30.0, much: 0.16 * hot, hue: 0x6A5A50 });
        }
        steams = steams.max((1.0 - (age - 3.0).abs() * 1.5).clamp(0.0, 1.0));
    }
    let rose = wheel(135.0, OUTER, 57.0);
    if steams > 0.02 {
        // the water, and what becomes of it
        for d in [-5.0f32, 0.0, 5.0] {
            out.push(Fx { what: Stuff::Jet, at: rose + outward(135.0).1 * d, way: Vec3::NEG_Y * 13.0, much: 0.5 * steams, hue: 0x9AB8C8 });
        }
        out.push(Fx { what: Stuff::Steam, at: rose - Vec3::Y * 9.0, way: Vec3::new(8.0, 74.0, 8.0), much: 1.5 * steams, hue: 0xE8E4E0 });
    } else {
        out.push(Fx { what: Stuff::Drip, at: rose, way: Vec3::NEG_Y * 48.0, much: 0.1, hue: 0x7A98A8 });
    }
    match b.what {
        FILL => {
            let k = c.over(0.02, 0.1, 0.62, 0.74);
            if k > 0.02 {
                out.push(Fx { what: Stuff::Sparks, at: pool + Vec3::Y * 3.0, way: Vec3::new(0.0, 32.0, -8.0), much: 1.2 * k, hue: 0xFFC870 });
            }
        }
        POUR => {
            let k = c.over(0.22, 0.30, 0.66, 0.76);
            if k > 0.02 {
                let lip = j.point(BOWL, (HELD + Vec3::new(0.0, 7.0, -18.0)).into());
                let end = wheel(0.0, OUTER, BRIM - 3.0 * (1.0 - c.from(0.24, 0.72)));
                out.push(Fx { what: Stuff::Molten, at: lip, way: end - lip, much: 0.42 * k, hue: 0xFFC060 });
                out.push(Fx { what: Stuff::Sparks, at: end, way: Vec3::new(0.0, 20.0, -10.0), much: 0.8 * k, hue: 0xFFD080 });
            }
        }
        STEP if (0.6..0.95).contains(&c.since()) => {
            for i in 0..4 {
                let o = outward(i as f32 * 90.0 + 45.0).0;
                out.push(Fx { what: Stuff::Sparks, at: o * 78.0 + Vec3::Y * 34.0, way: outward(i as f32 * 90.0 + 45.0).1 * 20.0 + Vec3::Y * 4.0, much: 0.5 * (0.95 - c.since()) / 0.35, hue: 0xFFC070 });
            }
        }
        KNOCK => {
            let hit = knocks(c).1;
            if hit > 0.1 {
                out.push(Fx { what: Stuff::Sparks, at: Vec3::new(0.0, 48.0, 58.0), way: Vec3::new(0.0, 18.0, -14.0), much: 0.9 * hit, hue: 0xFFD8A0 });
                out.push(Fx { what: Stuff::Dust, at: Vec3::new(0.0, 48.0, 72.0), way: Vec3::new(0.0, -10.0, 14.0), much: 0.8 * hit, hue: 0x4A4440 });
            }
        }
        SPIN if c.k > 0.1 && c.k < 0.7 => {
            for i in 0..4 {
                let o = outward(i as f32 * 90.0 + c.t * 200.0);
                out.push(Fx { what: Stuff::Drip, at: o.0 * 84.0 + Vec3::Y * 40.0, way: o.1 * 20.0 - Vec3::Y * 14.0, much: 0.4, hue: 0x6A8088 });
            }
        }
        _ => {}
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        FILL => &[Heard(0.05, "metal_pour", 0.9), Heard(0.7, "bubbles", 0.4)],
        POUR => &[Heard(0.05, "servo", 0.3), Heard(0.24, "metal_pour", 0.6), Heard(0.74, "tick", 0.3)],
        STEP => &[Heard(0.02, "ratchet", 0.4), Heard(0.24, "tock", 0.9), Heard(0.55, "clamp", 0.4)],
        KNOCK if b.arg >> 6 == 0 => &[Heard(0.05, "hydraulic", 0.4), Heard(0.72, "hammer", 0.9), Heard(0.80, "metal", 0.6)],
        KNOCK => &[Heard(0.05, "hydraulic", 0.4), Heard(0.47, "hammer", 0.7), Heard(0.72, "hammer", 0.9), Heard(0.80, "metal", 0.6)],
        OUT => &[Heard(0.10, "metal", 0.4), Heard(0.86, "clash", 0.5)],
        LOOK => &[Heard(0.05, "vertebra", 0.4)],
        SPIN => &[Heard(0.08, "groan", 0.5), Heard(0.2, "trolley", 0.6), Heard(0.90, "tock", 0.8)],
        CUP => &[Heard(0.10, "chain", 0.3), Heard(0.42, "bump", 0.4)],
        GAZE => &[Heard(0.05, "vertebra", 0.5)],
        STROKE => &[Heard(0.22, "scribble", 0.25), Heard(0.5, "scribble", 0.25)],
        NEAR => &[Heard(0.05, "servo", 0.3), Heard(0.4, "breath", 0.3)],
        GIVE => &[Heard(0.05, "servo", 0.3)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::CASTER,
    draw: frame,
    calls: "the wheel",
    says: "Whatever is poured into it comes out with a face, and it is always the same one.",
    ways: &[
        Way { calls: "cast", says: "Four to six of them, from white to black, while it goes round.", plan: cast },
        Way { calls: "cast slowly", says: "The same. They are a little finer, and it looks at them longer.", plan: slowly },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("machine", 0.35)),
    places: 0,
    ports: &[Port { at: [0.0, 84.0, -60.0], way: [0.0, -0.8, 0.6] }, Port { at: [0.0, 30.0, 96.0], way: [0.0, 0.0, 1.0] }, Port { at: [0.0, 84.0, -60.0], way: [0.0, 0.8, -0.6] }],
    solid: &[[-62.0, 0.0, -62.0, 62.0, 46.0, 62.0], [-84.0, 0.0, -36.0, 84.0, 46.0, 36.0], [-36.0, 0.0, -84.0, 36.0, 46.0, 84.0], [-86.0, 0.0, -82.0, -54.0, 18.0, -50.0], [58.0, 0.0, -82.0, 86.0, 26.0, -54.0], [54.0, 0.0, 54.0, 80.0, 60.0, 80.0]],
}];
