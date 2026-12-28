//! Where the rail divides.
//!
//! A back that comes along under the ceiling and becomes two: so whoever cast it cast a pelvis, because that is what holds a thing like that together.
//! Under it are two tongues of rail, one straight and one bent, tied to each other by a rod, so that there is only ever one of them in its place. The rod
//! goes to a lever, and on the lever there is a weight, that has to be got up on its end before it will fall over to the other side. Now and then it
//! falls back.
//!
//! Beside that hangs a hand. It points the way that the next one goes. It cannot be seen from the rail who has decided that; the hand is all there is
//! of it, and it is quite sure. When nothing comes it is let hang, and then it sometimes points at whoever is standing there.

use super::shapes::{Skin, OILED, RUB};
use crate::color::Rgb;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec3};

// ---- the beats
const WARN: u8 = 1;
const HEAVE: u8 = 2;
const SLIP: u8 = 3;
const OVER: u8 = 4;
const BOLT: u8 = 5;

// ---- the joints
const TONGUE: [u8; 2] = [1, 2];
const ROD: u8 = 3;
const LEVER: u8 = 4;
const RAM: [u8; 2] = [5, 6];
const PIN: u8 = 7;
const WRIST: u8 = 8;
const POINT: [u8; 2] = [9, 10];
const CLAPPER: u8 = 11;
const DRUM: [u8; 3] = [12, 13, 14];

/// What the wheels run on; and the middle of the bend, that is as wide as a yoke will go round.
const RAIL: f32 = 12.0;
const BEND: f32 = 30.0;
/// So far round the bend the tongue ends that belongs to it, degrees; and there the straight one begins and ends.
const JOIN: f32 = 57.0;
const HEEL: f32 = -1.0;
const TOE: f32 = -27.0;
/// Where the lever turns, how far from there the rod is fixed to it, and how far over it lies on either side.
const AXIS: Vec3 = Vec3::new(-24.0, 26.0, 18.5);
const LOW: f32 = 5.7;
const LEAN: f32 = 52.0;
/// Where the hand hangs: so far to the side that nobody is touched by it who goes past.
const HAND: Vec3 = Vec3::new(9.0, 9.0, 25.0);

fn bend(deg: f32) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    Vec3::new(-BEND + BEND * s, RAIL, -BEND + BEND * c)
}
/// Something square between two places of the same height, so wide and so high, and flat whichever way it goes.
#[allow(clippy::too_many_arguments)]
fn beam(m: &mut M, a: Vec3, b: Vec3, up: f32, wide: f32, high: f32, t: &str, c: Rgb) {
    let d = b - a;
    m.raw((a + b) * 0.5 + Vec3::Y * up, Vec3::new(wide, high, d.length() + 0.1), both(Vec3::Z, Vec3::Y, d, Vec3::Y), [t; 3], c);
}
/// A length of rail through those places: what the wheels run on, what holds that up, the chain between them, and the back of it.
fn rail(m: &mut M, k: &Skin, v: &[Vec3], back: bool) {
    for w in v.windows(2) {
        beam(m, w[0], w[1], 0.0, 4.9, 1.8, "brushed", W);
        beam(m, w[0], w[1], 3.6, 1.7, 5.6, k.joint, W);
        beam(m, w[0], w[1], 6.9, 5.9, 1.9, k.plate, k.coat);
        beam(m, w[0], w[1], 1.9, 2.9, 1.3, "chain", W);
        if back {
            let (p, d) = ((w[0] + w[1]) * 0.5 + Vec3::Y * 9.4, (w[1] - w[0]).normalize());
            let side = d.cross(Vec3::Y);
            m.taper((p - d * 4.6).into(), (p + d * 4.2).into(), [5.6, 5.6], [4.4, 4.4], 0.0, k.bone, k.tint);
            for q in LR {
                m.taper((p + side * q * 2.0).into(), (p + side * q * 6.0 - Vec3::Y * 3.6 + d * 2.0).into(), [2.4, 2.4], [0.9, 0.9], 0.0, k.bone, k.tint.scale(0.92));
            }
        }
    }
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    // ---- what stays where it is: the end one comes in by, and the two one may go out by
    rail(m, &k, &[Vec3::new(-35.0, RAIL, 0.0), Vec3::new(TOE - 0.3, RAIL, 0.0)], true);
    rail(m, &k, &[Vec3::new(HEEL + 0.3, RAIL, 0.0), Vec3::new(11.0, RAIL, 0.0), Vec3::new(23.0, RAIL, 0.0), Vec3::new(35.0, RAIL, 0.0)], true);
    rail(m, &k, &[bend(JOIN + 1.0), bend(74.0), bend(90.0)], true);
    // ---- the tongues
    m.joint(TONGUE[0], [HEEL, RAIL, 0.0], |m| {
        rail(m, &k, &[Vec3::new(TOE, RAIL, 0.0), Vec3::new(HEEL, RAIL, 0.0)], false);
        m.round([HEEL - 0.4, RAIL + 7.0, 0.0], [HEEL - 0.4, RAIL + 10.4, 0.0], 2.6, 2.2, 8, "brass", OILED);
        m.b(TOE + 3.0, RAIL + 7.6, 0.0, 3.0, 2.0, 4.0, "brushed");
    });
    m.joint(TONGUE[1], bend(JOIN).into(), |m| {
        rail(m, &k, &[bend(5.6), bend(18.0), bend(31.0), bend(44.0), bend(JOIN)], false);
        let o = bend(JOIN - 0.6);
        m.round([o.x, RAIL + 7.0, o.z], [o.x, RAIL + 10.4, o.z], 2.6, 2.2, 8, "brass", OILED);
        let o = bend(9.0);
        m.b(o.x, RAIL + 7.6, o.z, 3.0, 2.0, 4.0, "brushed");
    });
    // ---- the rod that ties the one to the other, and goes on to the lever
    let (x, y) = (TOE + 3.0, RAIL + 9.4);
    m.joint(ROD, [x, y, 0.0], |m| {
        m.round([x, y, -10.6], [x, y, AXIS.z - 4.0], 1.0, 1.0, 6, "brushed", W);
        for z in [0.0, -9.0] {
            m.round([x, y - 1.0, z], [x, y + 1.6, z], 1.7, 1.4, 6, "steel_dark", W);
        }
        m.b(x, y - 1.2, AXIS.z - 4.5, 2.6, 2.4, 2.8, "steel_dark");
        // (with a notch in it for each side, for the pin)
        m.b(x, y + 0.7, 5.2, 3.0, 1.0, 12.4, k.joint);
        for z in [0.6, 9.6] {
            m.b(x, y + 1.6, z, 3.2, 0.7, 2.0, "brass");
        }
    });
    // ---- the pelvis: from the middle of it to every end of the rail, and up to whatever it all hangs from
    let hub = Vec3::new(-9.0, 27.0, -3.0);
    let bone = |m: &mut M, a: Vec3, mid: Vec3, b: Vec3, r: f32| {
        let at = |k: f32| (a * (1.0 - k) * (1.0 - k) + mid * 2.0 * k * (1.0 - k) + b * k * k).to_array();
        m.horn(&[at(0.0), at(0.18), at(0.4), at(0.62), at(0.84), at(1.0)], &[r * 1.35, r * 1.0, r * 0.74, r * 0.78, r * 1.05, r * 1.5], 7, k.bone, k.tint);
    };
    bone(m, hub, Vec3::new(-24.0, 33.0, -3.0), Vec3::new(-32.0, RAIL + 8.6, 0.0), 2.9);
    bone(m, hub, Vec3::new(8.0, 35.0, 0.0), Vec3::new(17.0, RAIL + 9.0, 0.0), 2.9);
    bone(m, hub, Vec3::new(-2.0, 34.0, -14.0), bend(72.0) + Vec3::Y * 8.8, 2.7);
    bone(m, hub, Vec3::new(-14.0, 34.0, 12.0), AXIS + Vec3::new(8.6, 1.0, 1.0), 2.6);
    m.horn(&[(hub + Vec3::new(-3.6, -2.0, 0.0)).into(), (hub + Vec3::new(0.0, 0.4, 0.0)).into(), (hub + Vec3::new(4.4, -1.6, 0.0)).into()], &[3.6, 6.0, 3.8], 8, k.bone, k.tint.scale(0.96));
    // (and to each side of that a blade, thin enough to see a lamp through, with a rim to it)
    for rim in [[[-30.0, 22.4, 1.0], [-29.0, 27.0, -5.0], [-24.6, 30.4, -11.4], [-18.0, 31.0, -17.0], [-10.4, 28.6, -20.6], [-3.6, 23.6, -20.6]], [[19.4, 22.6, 1.0], [18.0, 27.6, 6.0], [13.0, 31.0, 11.0], [5.0, 32.0, 15.4], [-4.6, 30.4, 18.4], [-13.4, 27.0, 19.4]]] {
        m.horn(&rim, &[1.1, 1.7, 2.1, 2.2, 1.8, 1.2], 5, k.bone, k.tint.scale(0.9));
        for w in rim.windows(2) {
            let near = |v: [f32; 3]| (hub + (Vec3::from(v) - hub) * Vec3::new(0.24, 0.1, 0.24)).to_array();
            m.film([w[0], near(w[0]), near(w[1]), w[1]], k.bone, k.tint.scale(0.8));
        }
    }
    for (a, b) in [([-30.0, 27.4, -2.0], [-31.0, 36.0, -4.0]), ([19.0, 26.0, 0.0], [21.0, 36.0, 2.0]), ([-1.6, 29.0, -21.0], [0.0, 36.0, -25.0]), ([-9.0, 31.0, -3.0], [-9.0, 36.0, -3.0])] {
        m.horn(&[a, b], &[1.7, 2.4], 6, k.bone, k.tint);
        m.round([b[0], b[1] - 1.4, b[2]], b, 4.2, 4.6, 8, k.plate, k.coat);
    }
    m.taper([-30.0, 21.6, 0.0], [-30.4, 29.0, -2.0], [4.4, 4.0], [3.4, 3.0], 0.0, k.bone, k.tint);
    m.taper([18.0, 21.6, 0.0], [19.0, 27.6, 0.0], [4.4, 4.0], [3.2, 3.0], 0.0, k.bone, k.tint);
    m.taper([-3.0, 21.0, -18.6], [-1.8, 30.0, -21.0], [4.2, 3.6], [3.0, 2.8], 0.0, k.bone, k.tint);
    // ---- the lever, between two cheeks, with a weight on the top of it
    for q in LR {
        m.taper((AXIS + Vec3::new(q * 3.4, -3.0, 0.0)).into(), (AXIS + Vec3::new(q * 3.4, 3.6, 0.0)).into(), [1.4, 9.0], [1.2, 5.0], 0.0, k.plate, k.coat);
    }
    m.b(AXIS.x, AXIS.y - 4.0, AXIS.z + 4.8, 8.2, 3.0, 2.0, k.joint);
    m.taper((AXIS + Vec3::new(3.0, -1.0, 1.0)).into(), (AXIS + Vec3::new(9.6, 1.6, 1.4)).into(), [5.0, 4.0], [3.4, 3.0], 0.0, k.joint, W);
    m.round((AXIS - Vec3::X * 4.8).into(), (AXIS + Vec3::X * 4.8).into(), 1.4, 1.4, 6, "brass", OILED);
    m.joint(LEVER, AXIS.into(), |m| {
        m.round((AXIS - Vec3::X * 1.8).into(), (AXIS + Vec3::X * 1.8).into(), 2.6, 2.6, 8, "steel_dark", W);
        m.taper((AXIS - Vec3::Y * (LOW + 1.6)).into(), AXIS.into(), [1.8, 1.5], [2.6, 2.2], 0.0, "brushed", OILED);
        m.taper(AXIS.into(), (AXIS + Vec3::Y * 7.0).into(), [2.6, 2.2], [1.8, 1.5], 0.0, "brushed", OILED);
        m.lathe((AXIS + Vec3::Y * 8.6).into(), [0.0, 1.0, 0.0], &[[0.0, -3.2], [2.6, -2.8], [4.2, -0.8], [4.2, 1.0], [2.4, 3.0], [0.0, 3.4]], 9, k.plate, k.coat);
    });
    let (a, b) = (Vec3::new(AXIS.x - 6.4, 20.5, 28.0), AXIS + Vec3::new(-2.6, 4.6, 0.0));
    m.ram(RAM[0], RAM[1], a.into(), b.into(), 1.5, k.joint, W);
    m.taper((a + Vec3::new(0.0, -1.0, 0.0)).into(), (AXIS + Vec3::new(-3.4, -2.0, 3.0)).into(), [2.6, 2.2], [2.6, 2.2], 0.0, k.joint, W);
    m.hose(a.into(), [-33.0, 30.0, -3.0], 7.0, 0.8, k.hose, RUB);
    // the pin that keeps it as it is, in its guide
    let o = Vec3::new(x, y + 1.4, 9.6);
    m.horn(&[(o + Vec3::Y * 4.0).into(), (o + Vec3::Y * 7.0).into()], &[1.9], 7, k.joint, W);
    m.taper((o + Vec3::new(1.0, 5.6, 0.4)).into(), (o + Vec3::new(9.8, 6.6, 6.0)).into(), [2.0, 2.0], [2.6, 2.6], 0.0, k.joint, W);
    m.joint(PIN, o.into(), |m| {
        m.round(o.into(), (o + Vec3::Y * 9.0).into(), 0.9, 0.9, 6, "brushed", W);
        m.round((o + Vec3::Y * 8.6).into(), (o + Vec3::Y * 9.8).into(), 1.8, 1.6, 6, "brass", W);
    });
    // ---- the hand. It hangs from a wrist, on a rod of its own, with the lamp where the wrist is
    let h = HAND;
    m.horn(&[[4.0, 29.4, 14.6], [7.6, 28.4, 20.0], [h.x, 25.0, h.z - 0.6], [h.x, 19.6, h.z], [h.x, h.y + 5.0, h.z]], &[1.7, 1.3, 1.5, 1.0, 1.5], 6, k.bone, k.tint);
    m.joint(WRIST, h.into(), |m| {
        // amber, for whoever comes along the rail, when they go on; and red when they do not
        m.b(h.x, h.y + 0.4, h.z, 5.4, 1.0, 5.4, k.joint);
        m.b(h.x, h.y + 5.2, h.z, 5.4, 1.0, 5.4, k.joint);
        for (dx, dz, c) in [(-1.0f32, 0.0f32, hx(0xFFC860)), (0.0, -1.0, hx(0xFF3020)), (1.0, 0.0, hx(0xFFC860)), (0.0, 1.0, hx(0xFF3020))] {
            let (w, d) = if dx != 0.0 { (0.7, 4.0) } else { (4.0, 0.7) };
            if on { m.glow(h.x + dx * 1.9, h.y + 1.4, h.z + dz * 1.9, w, 3.8, d, "lamp_white", c) } else { m.t(h.x + dx * 1.9, h.y + 1.4, h.z + dz * 1.9, w, 3.8, d, "glass_dark", c.scale(0.5)) }
        }
        // a palm, three fingers that are shut, a thumb over them, and one that is not
        let at = |x: f32, y: f32, z: f32| [h.x + x, h.y + y, h.z + z];
        m.horn(&[at(0.0, 0.8, 0.0), at(0.3, -1.0, 0.0), at(2.2, -2.7, -0.2)], &[1.5, 1.6, 1.5], 6, k.bone, k.tint);
        m.taper(at(1.4, -2.2, -0.4), at(7.0, -3.0, -0.4), [2.6, 3.4], [2.4, 6.6], 0.0, k.bone, k.tint);
        for i in 0..3 {
            let (z, y) = (-0.2 - 1.75 * i as f32, -3.4 - 0.25 * i as f32);
            m.horn(&[at(6.4, y, z), at(8.9, y - 0.5, z), at(9.2, y - 2.7, z), at(7.0, y - 3.6, z), at(5.2, y - 2.5, z)], &[0.95, 1.0, 0.85, 0.72, 0.42], 5, k.bone, k.tint.scale(1.0 - 0.05 * i as f32));
        }
        m.horn(&[at(2.4, -3.6, 1.6), at(5.0, -5.6, 1.5), at(8.0, -6.0, 0.0)], &[1.0, 0.95, 0.55], 5, k.bone, k.tint);
        m.joint(POINT[0], at(6.8, -2.6, 2.0), |m| {
            m.horn(&[at(5.6, -2.6, 2.0), at(7.0, -2.5, 2.0), at(8.6, -2.6, 2.0), at(11.4, -2.7, 2.0), at(13.0, -2.6, 2.0)], &[0.9, 1.25, 0.8, 0.72, 1.0], 6, k.bone, k.tint.scale(1.04));
            m.joint(POINT[1], at(13.0, -2.6, 2.0), |m| m.horn(&[at(12.4, -2.6, 2.0), at(13.6, -2.6, 2.0), at(16.0, -2.7, 2.0), at(18.6, -2.6, 2.0)], &[0.8, 0.86, 0.56, 0.24], 6, k.bone, k.tint.scale(1.08)));
        });
        m.horn(&[at(-1.0, 6.0, 1.6), at(1.4, 0.0, 2.8), at(4.6, -1.6, 2.6)], &[0.5], 4, "copper", W);
    });
    // ---- a bell, for whoever is under it
    let o = Vec3::new(25.0, 17.4, 11.0);
    m.bar([24.0, 21.6, 2.4], [o.x, 23.4, o.z], 1.4, k.joint, W);
    m.bar([o.x, 23.6, o.z], [o.x, 20.6, o.z], 1.0, k.joint, W);
    m.lathe(o.into(), [0.0, 1.0, 0.0], &[[4.8, -0.6], [4.4, 1.0], [2.8, 3.2], [0.0, 3.8]], 10, "brass", OILED);
    m.lathe(o.into(), [0.0, 1.0, 0.0], &[[0.0, 3.2], [2.4, 2.6], [4.4, -0.6]], 10, "brass", OILED.scale(0.5));
    m.joint(CLAPPER, (o + Vec3::Y * 2.8).into(), |m| {
        m.horn(&[(o + Vec3::Y * 2.8).into(), (o - Vec3::Y * 1.4).into(), (o - Vec3::Y * 3.0).into()], &[0.4, 0.4, 1.3], 6, "steel_dark", W);
    });
    // ---- and a counter. It does not say what
    let o = Vec3::new(19.6, 15.6, 9.4);
    m.taper((o + Vec3::new(0.0, 1.0, 1.2)).into(), (o + Vec3::new(0.0, 6.4, -5.6)).into(), [3.0, 1.6], [3.0, 1.6], 0.0, k.joint, W);
    m.r(o.x, o.y + 0.9, o.z + 1.5, 10.0, 4.6, 1.8, [32.0, 0.0, 0.0], k.plate, k.coat);
    for q in LR {
        m.r(o.x + q * 4.7, o.y, o.z - 0.2, 1.0, 5.0, 4.2, [32.0, 0.0, 0.0], k.joint, W);
        m.r(o.x, o.y + q * 2.0 + 0.4, o.z - 0.5 - q * 1.6, 8.6, 0.9, 1.4, [32.0, 0.0, 0.0], k.joint, W);
    }
    for (i, id) in DRUM.into_iter().enumerate() {
        let x = o.x + 2.8 - 2.8 * i as f32;
        m.joint(id, [x, o.y, o.z - 0.2], |m| m.round([x - 1.2, o.y, o.z - 0.2], [x + 1.2, o.y, o.z - 0.2], 2.0, 2.0, 10, "label", hx(0xE8E0D0)));
    }
    // what has run out of the bearing, and gone hard
    m.weep(-24.0, 22.4, 23.6, 6.0, 5.0, 3);
}

fn throw(r: &mut Rng, hard: f32) -> Vec<Beat> {
    let mut v = vec![Beat::of(WARN, r.below(3) as u8, r.range(0.65, 0.85)), Beat::of(HEAVE, r.below(3) as u8, r.range(0.95, 1.2))];
    if r.chance(hard) {
        // not quite over the top, and back
        v.push(Beat::of(SLIP, r.below(2) as u8, r.range(0.34, 0.46)));
        v.push(Beat::of(HEAVE, 3 + r.below(3) as u8, r.range(0.7, 0.9)));
    }
    v.push(Beat::of(OVER, r.below(3) as u8, r.range(0.62, 0.76)));
    v.push(Beat::of(BOLT, r.below(4) as u8, r.range(0.9, 1.15)));
    v
}
fn straight(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
    throw(r, 0.30)
}
fn turned_off(_: &Cargo, r: &mut Rng) -> Vec<Beat> {
    throw(r, 0.38)
}

/// Which way it stands when it is left alone: 0 straight on, 1 turned. (Whoever runs it may say so in the beat, one more than the way: at the moment it is told
/// to turn, `way` is already where it is to go to, and not where it stands.)
fn stands(c: &Cue) -> f32 {
    if c.beat.arg > 0 { (c.beat.arg - 1).min(1) as f32 } else { c.way.min(1) as f32 }
}
/// How far over the lever is, -1 straight on .. 1 turned; and the tongues, that have a little room before they are taken along, 0..1.
fn lies(c: &Cue) -> (f32, f32) {
    let to = c.way.min(1) as f32 * 2.0 - 1.0;
    // up, and slower the higher it is
    let top = 0.95;
    let k = match c.beat.what {
        IDLE => return (stands(c) * 2.0 - 1.0, stands(c)),
        WARN => -1.0 + 0.02 * (c.since() * 40.0).sin() * c.over(0.5, 0.7, 0.8, 1.0),
        HEAVE => -1.0 + top * (1.0 - (1.0 - c.k).powi(2)) + 0.03 * (c.since() * 26.0).sin() * c.from(0.5, 0.9),
        SLIP => -1.0 + top * (1.0 - thud((c.k * c.k * 1.5).min(1.0))),
        OVER => (-1.0 + top) + (2.0 - top) * thud((c.k * c.k * 1.6).min(1.0)),
        _ => 1.0,
    };
    let goes = ((k * 1.35 + 1.0) * 0.5).clamp(0.0, 1.0);
    (k * to, if to > 0.0 { goes } else { 1.0 - goes })
}

/// Which way it says that one goes: it waits until the pin is in.
fn shows(c: &Cue) -> f32 {
    let was = if c.way == 0 { 1.0 } else { 0.0 };
    match c.beat.what {
        IDLE => stands(c),
        BOLT => was + (1.0 - 2.0 * was) * thud(((c.k - 0.30) / 0.55).clamp(0.0, 1.0)),
        _ => was,
    }
}

fn pose(c: &Cue, j: &mut Joints) {
    let (k, t) = lies(c);
    j.turn(TONGUE[0], Vec3::Y, 20.0 * t);
    j.turn(TONGUE[1], Vec3::Y, -21.0 * (1.0 - t));
    j.slide(ROD, Vec3::Z * 9.0 * t);
    // (its foot goes with the rod, so the weight goes the other way)
    j.turn(LEVER, Vec3::X, -LEAN * k + 0.35 * c.sway(0.9, 0.0) * c.sway(0.13, 0.2));
    let (a, b) = (Vec3::new(AXIS.x - 6.4, 20.5, 28.0), j.at(LEVER).transform_point3(AXIS + Vec3::new(-2.6, 4.6, 0.0)));
    j.ram(RAM[0], RAM[1], b_from(a), a, b);
    // the pin is out as long as anything moves
    let up = match c.beat.what { IDLE => 0.0, WARN => c.from(0.4, 0.8), BOLT => 1.0 - thud(((c.k - 0.12) / 0.3).clamp(0.0, 1.0)), _ => 1.0 };
    j.slide(PIN, Vec3::Y * 3.4 * up);

    // ---- the hand
    let shiver = 1.2 * c.sway(2.3, 0.0) * c.sway(0.31, 0.2);
    let point = shows(c);
    // when there is nothing to do it has another way of passing the time
    let bored = ((c.t * 0.053 + 0.3).fract() - 0.72).max(0.0) / 0.28;
    let bored = if c.is(IDLE) { ease((hump(bored) * 2.2).min(1.0)) } else { 0.0 };
    let yaw = 90.0 * point + shiver;
    let own = Quat::from_rotation_y(yaw.to_radians());
    let at = c.eye.map_or(own, |e| {
        let d = (e - (HAND - Vec3::Y * 2.4)).normalize_or(Vec3::X);
        both(Vec3::X, Vec3::Y, d, Vec3::Y)
    });
    j.face(WRIST, own.slerp(at, bored), 1.0);
    // (the finger is let hang, and is put out again)
    let limp = match c.beat.what { IDLE => 26.0 * (1.0 - bored) * (0.7 + 0.3 * c.sway(0.09, 0.1)), WARN => 26.0 * (1.0 - c.from(0.0, 0.3)), BOLT => 14.0 * (1.0 - c.from(0.4, 0.8)), _ => 14.0 };
    j.turn(POINT[0], Vec3::Z, -limp * 0.7).turn(POINT[1], Vec3::Z, -limp);

    // ---- the bell, and what it counts
    let ring = match c.beat.what { WARN => 1.0 - c.from(0.6, 1.0), BOLT if c.beat.arg != 0 => c.over(0.1, 0.16, 0.5, 0.9), _ => 0.0 };
    j.turn(CLAPPER, Vec3::Z, 2.0 * c.sway(0.7, 0.0) + 24.0 * ring * (c.since() * 34.0).sin());
    // one whole turn of the last of them, tooth by tooth, and nobody can say afterwards what it stood at
    let n = if c.is(BOLT) { (c.k * 10.0).floor() + ease(((c.k * 10.0).fract() * 2.0).min(1.0)) } else { 0.0 };
    j.turn(DRUM[2], Vec3::X, 36.0 * n);
    j.turn(DRUM[1], Vec3::X, 4.0 * c.sway(0.05, 0.0));
    j.turn(DRUM[0], Vec3::X, 3.0 * c.sway(0.04, 0.4));
}
/// Which way the sleeve looks as it is drawn.
fn b_from(a: Vec3) -> Vec3 {
    (AXIS + Vec3::new(-2.6, 4.6, 0.0) - a).normalize()
}

/// Whoever is on the rail goes through by themselves; as long as it is at it they wait where it begins.
fn hold(_: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
    (hand == 0).then(|| Grip::new(place(Vec3::from(PORTS[0].at), Quat::IDENTITY)))
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    // (the light that falls on whoever comes along the rail)
    out.push(Fx { what: Stuff::Glow, at: HAND + Vec3::new(-4.0, 3.0, 0.0), way: Vec3::X * 60.0, much: 0.45, hue: if shows(c) > 0.5 { 0xFF4030 } else { 0xFFC060 } });
    match c.beat.what {
        OVER if c.k > 0.74 && c.k < 0.92 => {
            for id in TONGUE {
                let o = if id == TONGUE[0] { Vec3::new(TOE, RAIL, 0.0) } else { bend(6.0) };
                out.push(Fx { what: Stuff::Sparks, at: j.at(id).transform_point3(o), way: Vec3::new(-20.0, -14.0, 0.0), much: 0.35 * (1.0 - (c.k - 0.74) / 0.18), hue: 0xFFD080 });
            }
            out.push(Fx { what: Stuff::Dust, at: AXIS + Vec3::Y * 4.0, way: Vec3::new(0.0, -14.0, 6.0), much: 0.5, hue: 0x6A5A50 });
        }
        HEAVE => out.push(Fx { what: Stuff::Steam, at: Vec3::new(AXIS.x - 6.4, 20.5, 28.0), way: Vec3::new(-10.0, -6.0, 8.0), much: 0.3 * hump(c.k), hue: 0xD0D0D0 }),
        _ => {}
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        WARN => &[Heard(0.04, "bell", 0.6), Heard(0.40, "bell", 0.5), Heard(0.64, "unscrew", 0.4)],
        HEAVE => &[Heard(0.02, "hydraulic", 0.5), Heard(0.20, "strain", 0.5), Heard(0.40, "ratchet", 0.4)],
        SLIP => &[Heard(0.70, "thud", 0.6), Heard(0.72, "metal", 0.4)],
        OVER => &[Heard(0.10, "groan", 0.3), Heard(0.74, "clash", 0.8), Heard(0.80, "thud", 0.6)],
        BOLT => &[Heard(0.14, "clamp", 0.6), Heard(0.34, "vertebra", 0.4), Heard(0.52, "ratchet", 0.3), Heard(0.16, "bell", 0.4)],
        _ => &[],
    }
}

const PORTS: [Port; 3] = [Port { at: [-35.0, RAIL, 0.0], way: [1.0, 0.0, 0.0] }, Port { at: [35.0, RAIL, 0.0], way: [1.0, 0.0, 0.0] }, Port { at: [0.0, RAIL, -30.0], way: [0.0, 0.0, -1.0] }];

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::RAIL_FORK,
    draw: frame,
    calls: "the points",
    says: "The rail divides here. A hand shows the way, and one goes that way.",
    ways: &[
        Way { calls: "straight on", says: "The next one goes on, with the others.", plan: straight },
        Way { calls: "turned", says: "The next one is turned off, and the others go on without them.", plan: turned_off },
    ],
    pose,
    hold,
    fx,
    feels: unfelt,
    heard,
    hum: None,
    places: 0,
    ports: &PORTS,
    solid: &[],
}];
