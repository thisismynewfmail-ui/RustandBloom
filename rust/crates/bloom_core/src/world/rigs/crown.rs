//! Where the head comes off, with whoever is in it still in it, and still on.
//!
//! It kneels behind them. A back of vertebrae comes up from a pelvis that is bolted to the floor, bends over at the shoulders the way somebody
//! bends over a cot, and where one looks for its face there is a hand: a ring of brass with seven long fingers on it, that open like a flower,
//! come down over whoever it is, and close. One pad to each temple, one behind each ear, one at the nape, two under the chin. Below that a wheel
//! goes round the neck, with six keys in it. A quarter of a turn; and then it puts an ear trumpet to them, and listens; and then another.
//!
//! There is no pain in it. That is what everybody is told, and it is so. What comes out of the shoulders comes very slowly, bone after bone,
//! and a pair of shears goes from strand to strand, and it lets them finish what they were saying. Then it turns them round, so that they can
//! see. It has never been found out who wanted that. It is not in the drawings.

use super::shapes::{Skin, IVORY, OILED, RUB};
use crate::color::Rgb;
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Quat, Vec3};

// ---- the beats
const TAKE: u8 = 1;
const KEYS: u8 = 2;
const LOOK: u8 = 3;
const LOWER: u8 = 4;
const QUARTER: u8 = 5;
const LISTEN: u8 = 6;
const LIFT: u8 = 7;
const SNIP: u8 = 8;
const WAIT: u8 = 9;
const LAST: u8 = 10;
const SHEAR: u8 = 11;
const SHOW: u8 = 12;
const TRIM: u8 = 13;
const LAY: u8 = 14;
const HAIR: u8 = 15;
const LET: u8 = 16;
const BACK: u8 = 17;
/// What stands in `Beat::arg` besides a number: there is somebody in that head; what was under it has gone; and it has the head in its hand
/// (or, before that, the wheel is round their neck already)
const SOUL: u8 = 128;
const GONE: u8 = 64;
const HAS: u8 = 32;
/// Nobody has taken off what hangs out of that head: when it is laid down, that goes with it.
const KEPT: u8 = 16;

// ---- the joints
const BOW: [u8; 3] = [1, 2, 3];
const CROWN: u8 = BOW[2];
const FINGER: [u8; 7] = [10, 11, 12, 13, 14, 15, 16];
const TIP: [u8; 7] = [20, 21, 22, 23, 24, 25, 26];
const PAD: [u8; 2] = [27, 28];
const BOOM: u8 = 30;
const COLLAR: u8 = 31;
const GRIP: [u8; 2] = [32, 33];
const GUIDE: [u8; 2] = [34, 35];
const HALF: [u8; 2] = [36, 37];
const KEY: [u8; 6] = [40, 41, 42, 43, 44, 45];
const PINION: u8 = 46;
const EAR: [u8; 3] = [50, 51, 52];
const SHEARS: [u8; 3] = [55, 56, 57];
const BLADE: [u8; 2] = [58, 59];
const STONE: u8 = 60;
const NEEDLE: u8 = 61;
const LUNG: [u8; 2] = [62, 63];
const ROPE: [u8; 2] = [64, 65];
const DRUM: u8 = 66;
const GILLS: u8 = 67;
const RAM: [[u8; 2]; 3] = [[70, 71], [72, 73], [74, 75]];
const BONE: [u8; 8] = [80, 81, 82, 83, 84, 85, 86, 87];
const LOW: [u8; 6] = [90, 91, 92, 93, 94, 95];
const HIGH: [u8; 6] = [100, 101, 102, 103, 104, 105];

/// Hips, shoulders, and the wrist the crown hangs on.
const HIPS: Vec3 = Vec3::new(0.0, 44.0, 18.0);
const BEND: Vec3 = Vec3::new(0.0, 105.0, 36.4);
const WRIST: Vec3 = Vec3::new(0.0, 146.0, -2.0);
/// From the wrist down to the ring.
const DROP: f32 = 9.5;
/// Where the end of the neck is when they are brought, and where it has them.
const RAILED: Vec3 = Vec3::new(0.0, 90.0, -44.0);
const NECK: Vec3 = Vec3::new(0.0, 91.5, -12.0);
/// Where on the belt it puts what it has lifted off, and where the bucket is.
const BELT: Vec3 = Vec3::new(-34.0, 28.0, -44.0);
const BUCKET: Vec3 = Vec3::new(-28.0, 13.0, -13.0);
const STONED: Vec3 = Vec3::new(-44.0, 62.0, -3.0);
/// The seven fingers: which way each of them is, from the front; how far out and how far down the knuckle; and the pad.
const SEVEN: [(f32, [f32; 2], [f32; 2]); 7] = [
    (-46.0, [13.2, -7.4], [4.8, -17.0]),
    (46.0, [13.2, -7.4], [4.8, -17.0]),
    (-91.0, [12.8, -4.4], [5.9, -10.2]),
    (91.0, [12.8, -4.4], [5.9, -10.2]),
    (-136.0, [12.8, -6.2], [5.4, -13.2]),
    (136.0, [12.8, -6.2], [5.4, -13.2]),
    (180.0, [12.6, -7.4], [4.6, -15.8]),
];
fn out(deg: f32) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    Vec3::new(s, 0.0, -c)
}

/// A plate between four corners, so thick: top left, bottom left, bottom right, top right, as one sees it.
fn slab(m: &mut M, p: [[f32; 3]; 4], thick: f32, t: &str, c: Rgb) {
    let p = p.map(Vec3::from);
    let n = ((p[1] - p[0]).cross(p[2] - p[1]) + (p[2] - p[1]).cross(p[3] - p[2])).normalize_or(Vec3::Z) * thick * 0.5;
    let (f, b) = (p.map(|v| v + n), p.map(|v| v - n));
    let mut v = vec![(f, 0.0), ([b[3], b[2], b[1], b[0]], 0.0)];
    v.extend((0..4).map(|i| { let j = (i + 1) % 4; ([f[j], f[i], b[i], b[j]], 0.0) }));
    let mid = (p[0] + p[1] + p[2] + p[3]) * 0.25;
    let half = f.iter().chain(&b).map(|q| (*q - mid).abs()).fold(Vec3::splat(0.2), Vec3::max);
    m.faces(mid, half, Quat::IDENTITY, t, c, v);
}
/// One vertebra of a neck: a body, two wings and a spike.
fn vertebra(m: &mut M, at: Vec3, s: f32, t: &str, c: Rgb) {
    let q = |x: f32, y: f32, z: f32| (at + Vec3::new(x, y, z) * s).to_array();
    m.taper(q(0.0, -0.46, 0.0), q(0.0, 0.46, 0.0), [1.5 * s, 1.3 * s], [1.3 * s, 1.15 * s], 0.0, t, c);
    for w in LR {
        m.taper(q(w * 0.5, 0.05, 0.2), q(w * 1.5, -0.3, 0.5), [0.6 * s, 0.5 * s], [0.22 * s, 0.24 * s], 0.0, t, c.scale(0.92));
    }
    m.taper(q(0.0, 0.05, 0.4), q(0.0, -0.4, 1.7), [0.5 * s, 0.5 * s], [0.18 * s, 0.2 * s], 0.0, t, c.scale(0.88));
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    kneeling(m, &k, on);
    left_there(m, &k, on);

    // ---- the back of it, from the hips to the shoulders
    m.joint(BOW[0], HIPS.into(), |m| {
        m.round([-8.6, HIPS.y, HIPS.z], [8.6, HIPS.y, HIPS.z], 7.4, 7.4, 10, k.joint, W);
        for q in LR {
            m.round([q * 5.4, HIPS.y, HIPS.z], [q * 7.2, HIPS.y, HIPS.z], 8.4, 8.0, 10, k.plate, k.coat);
        }
        let up = (BEND - HIPS).normalize();
        let back = Vec3::new(0.0, -up.z, up.y);
        let at = |d: f32, b: f32, x: f32| (HIPS + up * d + back * b + Vec3::X * x).to_array();
        m.spine(at(5.0, 0.0, 0.0), at(61.0, 0.0, 0.0), 9, 7.4, back.into(), 5.0, k.bone, k.tint);
        // a few ribs, short, like those of a fish: it has nothing to keep in them
        for i in 0..5 {
            let d = 22.0 + i as f32 * 8.0;
            for q in LR {
                m.horn(&[at(d, 4.0, q * 3.0), at(d + 1.0, 3.6, q * 8.0), at(d - 2.0, -1.4, q * 11.4), at(d - 6.0, -6.0, q * 10.6)], &[1.5, 1.6, 1.2, 0.4], 4, k.bone, k.tint.scale(0.9));
            }
        }
        // what it is drawn up by
        m.round(at(62.0, 0.0, -14.4), at(62.0, 0.0, 14.4), 2.0, 2.0, 7, k.joint, W);
        for q in LR {
            m.horn(&[at(4.0, 5.0, q * 6.4), at(24.0, 9.0, q * 5.0), at(44.0, 8.4, q * 5.4), at(60.0, 3.0, q * 8.0)], &[1.7, 2.1, 1.9, 1.4], 6, "cable_black", W);
            m.round(at(37.0, 8.0, q * 6.4), at(37.0, 14.0, q * 6.4), 2.0, 1.5, 6, k.joint, W);
            // shoulder blades, one plate over the other
            m.taper(at(46.0, 7.4, q * 5.0), at(66.0, 6.0, q * 12.0), [9.0, 2.4], [6.0, 1.8], q * -18.0, k.plate, k.coat);
            m.taper(at(36.0, 9.4, q * 3.6), at(54.0, 8.8, q * 9.0), [8.0, 2.0], [5.0, 1.6], q * -14.0, k.plate, k.coat.scale(0.92));
            m.bone(at(61.0, 0.0, q * 2.0), at(63.0, -1.0, q * 14.0), 2.6, k.bone, k.tint);
            m.round([q * 14.0, 103.6, 37.0], [q * 13.4, 108.0, 37.0], 1.5, 1.2, 6, "brass", W);
        }
        // ---- and from the shoulders over, and down
        m.joint(BOW[1], BEND.into(), |m| {
            m.round([-7.0, BEND.y, BEND.z], [7.0, BEND.y, BEND.z], 5.8, 5.8, 9, k.joint, W);
            m.round([-9.6, BEND.y, BEND.z], [9.6, BEND.y, BEND.z], 2.4, 2.4, 6, "brass", W);
            let top = Vec3::new(0.0, 155.0, 3.0);
            let (d, n) = (top - BEND, 8);
            let bent = Vec3::new(0.0, -d.z, d.y).normalize();
            m.spine((BEND + d * 0.05).into(), top.into(), n, 6.2, bent.into(), 15.0, k.bone, k.tint);
            let on_it = |k: f32, b: f32, x: f32| (BEND + d * k + bent * (15.0 * (k * std::f32::consts::PI).sin() + b) + Vec3::X * x).to_array();
            for q in LR {
                m.horn(&[on_it(0.02, 4.0, q * 4.0), on_it(0.2, 5.0, q * 4.6), on_it(0.45, 4.6, q * 4.2), on_it(0.7, 3.6, q * 3.6), on_it(0.98, 1.0, q * 2.6)], &[1.6, 1.7, 1.5, 1.2, 0.9], 5, "cable_black", W);
                m.hose(on_it(0.1, -4.0, q * 3.0), on_it(0.92, -3.0, q * 2.2), 4.0, 1.1, k.hose, RUB);
            }
            m.horn(&[on_it(0.04, -3.4, 0.0), on_it(0.3, -5.6, 0.6), on_it(0.62, -5.0, -0.6), on_it(0.96, -3.0, 0.0)], &[1.3], 5, "cable_red", W);
            // the lever it is pulled back by
            m.taper((BEND + Vec3::new(0.0, 2.0, 2.0)).into(), (BEND + Vec3::new(0.0, 12.0, 6.0)).into(), [5.0, 5.0], [3.0, 3.0], 0.0, k.joint, W);
            // the end of it: a knuckle, over that some scales, one under the other, as a lobster has them, and a fork for the wrist
            m.round([-3.6, 154.4, 2.0], [3.6, 154.4, 2.0], 3.0, 3.0, 8, k.joint, W);
            m.horn(&[[0.0, 154.4, 2.0], [0.0, 151.6, -0.8], [0.0, 148.4, -2.0]], &[2.7, 2.1, 1.7], 7, k.bone, k.tint);
            for (i, (a, b)) in [([159.8, 8.0], [159.4, 1.2]), ([159.2, 3.0], [156.6, -3.4]), ([157.2, -2.0], [152.6, -6.0]), ([153.6, -5.2], [148.6, -7.0])].into_iter().enumerate() {
                let w = 7.0 - i as f32 * 0.9;
                m.taper([0.0, a[0], a[1]], [0.0, b[0], b[1]], [w, 1.0], [w * 0.72, 0.8], 0.0, k.plate, k.coat.scale(1.0 - 0.06 * i as f32));
                m.taper([0.0, a[0] + 0.5, a[1] - 0.4], [0.0, b[0] + 0.4, b[1] - 0.3], [1.0, 0.9], [0.5, 0.7], 0.0, k.bone, k.tint);
            }
            for q in LR {
                m.horn(&[[q * 1.4, 151.0, -1.2], [q * 3.8, 149.4, -2.0], [q * 4.2, WRIST.y, WRIST.z]], &[1.3, 1.1, 1.2], 5, "blued", W);
            }
            m.round([-5.2, WRIST.y, WRIST.z], [5.2, WRIST.y, WRIST.z], 1.2, 1.2, 6, "brass", W);
            m.joint(CROWN, WRIST.into(), |m| crown(m, &k, on));
        });
    });
    // ---- the muscles of it: two up the back from the floor, and one between the shoulders
    for (i, r) in RAM.into_iter().enumerate() {
        m.ram(r[0], r[1], FOOTED[i], STRAPPED[i], if i < 2 { 2.8 } else { 2.3 }, k.plate, k.coat);
    }

    gallows(m, &k);
    neck_ring(m, &k, on);

    // ---- what it listens with, and what it cuts with
    m.limbed(EAR, [[38.0, 86.0, 8.0], [46.0, 112.0, 4.0], [32.0, 94.0, -14.0]], 2.7, &k, |m| {
        let [x, y, z] = [32.0, 94.0, -14.0];
        m.lathe([x, y, z], [0.0, -1.0, 0.0], &[[1.0, 0.0], [1.1, 2.4], [1.6, 5.4], [2.6, 8.2], [4.6, 10.4], [5.0, 11.0], [4.2, 10.7], [1.4, 7.4], [0.0, 7.0]], 10, "brass", OILED);
        m.round([x, y - 2.0, z], [x, y - 3.0, z], 1.9, 1.9, 8, "blued", W);
        m.gut(&[[x + 1.0, y - 2.4, z], [x + 4.0, y - 1.0, z + 1.0], [x + 3.4, y + 3.4, z + 2.0], [x + 0.6, y + 2.0, z + 0.6]], 0.7, "rubber", RUB);
    });
    m.limbed(SHEARS, [[-38.0, 86.0, 8.0], [-46.0, 112.0, 4.0], [-32.0, 94.0, -14.0]], 2.7, &k, |m| {
        let [x, y, z] = [-32.0, 94.0, -14.0];
        m.round([x, y, z], [x, y - 3.0, z], 1.9, 1.5, 7, k.joint, W);
        m.round([x, y - 4.0, z - 1.5], [x, y - 4.0, z + 1.5], 1.4, 1.4, 7, "brass", W);
        for (i, q) in LR.into_iter().enumerate() {
            m.joint(BLADE[i], [x, y - 4.0, z], |m| {
                let d = 0.36 * q;
                m.taper([x - q * 0.2, y - 3.4, z + d], [x + q * 0.6, y - 9.0, z + d], [2.4, 0.56], [2.0, 0.5], 0.0, "brushed", W);
                m.taper([x + q * 0.6, y - 9.0, z + d], [x - q * 0.1, y - 15.0, z + d], [2.0, 0.5], [0.4, 0.3], 0.0, "brushed", W);
                m.horn(&[[x, y - 4.0, z + d], [x - q * 1.8, y - 1.6, z + d], [x - q * 2.6, y + 0.8, z + d]], &[0.7, 0.6, 0.5], 5, k.joint, W);
            });
        }
    });

    // ---- what comes out of them. As it is drawn it is all of it in the ring, and mostly it is not there at all
    for id in BONE {
        m.joint(id, NECK.into(), |m| vertebra(m, NECK, 2.3, "cast_bone", IVORY));
    }
    for (ids, t, tint) in [(LOW, "cable_red", W), (HIGH, "cable_red", hx(0xF0D8D0))] {
        for (i, id) in ids.into_iter().enumerate() {
            let o = NECK + strand(i);
            let r = if i == 5 { 0.75 } else { 0.42 };
            m.joint(id, o.into(), |m| m.horn(&[o.into(), (o + Vec3::Y * 5.0).into(), (o + Vec3::Y * 10.0).into()], &[r, r * 0.9, r * 0.55], 4, if i == 5 { "bio_sinew" } else { t }, if i % 2 == 1 && i < 5 { hx(0x9A9AA6) } else { tint }));
        }
    }
}
/// Where a strand comes out of the neck: five round about, and one in the middle of the bones.
fn strand(i: usize) -> Vec3 {
    if i == 5 { Vec3::ZERO } else { out(i as f32 * 72.0 + 20.0) * 2.1 }
}
/// Which end of which muscle is where: on the floor or on the back of it, and on what it pulls.
const FOOTED: [[f32; 3]; 3] = [[-10.0, 12.0, 40.0], [10.0, 12.0, 40.0], [0.0, 84.0, 43.0]];
const STRAPPED: [[f32; 3]; 3] = [[-6.4, 76.0, 40.0], [6.4, 76.0, 40.0], [0.0, 116.0, 42.0]];

/// What it kneels on, and with.
fn kneeling(m: &mut M, k: &Skin, on: bool) {
    m.taper([0.0, 0.0, 11.0], [0.0, 3.4, 11.0], [98.0, 70.0], [92.0, 64.0], 0.0, "steel_dark", W);
    m.b(0.0, 3.4, 11.0, 86.0, 0.8, 58.0, if k.tier == 0 { "rust_plate" } else { "scorched" });
    m.b(0.0, 1.0, -23.4, 88.0, 1.9, 0.9, "hazard");
    // under whoever hangs there: it runs down
    m.b(0.0, 4.2, -8.0, 30.0, 0.5, 20.0, "bio_grate");
    for q in LR {
        m.b(0.0, 4.2, -8.0 + q * 11.0, 34.0, 1.3, 2.2, k.joint);
        m.b(q * 16.0, 4.2, -8.0, 2.2, 1.3, 20.0, k.joint);
    }
    // ---- a pelvis: a wedge of plate, two wings, and between them the axle that all of it turns on
    m.taper([0.0, 3.8, 28.0], [0.0, 28.0, 23.0], [42.0, 26.0], [21.0, 14.0], 0.0, k.plate, k.coat);
    m.taper([0.0, 27.0, 23.0], [0.0, 37.0, 20.0], [21.0, 14.0], [16.0, 8.0], 0.0, k.plate, k.coat);
    m.bolts([-14.0, 9.0, 14.4], [14.0, 9.0, 14.4], 5, 1.5, [0.0, 0.2, -1.0]);
    m.round([-17.0, HIPS.y, HIPS.z], [17.0, HIPS.y, HIPS.z], 3.6, 3.6, 8, "brushed", W);
    for q in LR {
        m.taper([q * 12.0, 26.0, 21.0], [q * 12.0, 51.0, 17.6], [4.4, 17.0], [3.6, 10.0], 0.0, k.joint, W);
        m.round([q * 13.0, HIPS.y, HIPS.z], [q * 15.6, HIPS.y, HIPS.z], 6.0, 5.4, 9, "brass", OILED);
        // (the wings of it: a crest, and what fans out to that from the socket)
        let crest = [[q * 7.0, 39.0, 33.0], [q * 13.0, 53.0, 35.0], [q * 23.0, 60.0, 30.0], [q * 31.0, 56.0, 18.0], [q * 32.0, 45.0, 7.0]];
        let root = [[q * 8.0, 32.0, 29.0], [q * 12.0, 36.0, 27.0], [q * 15.0, 37.0, 22.0], [q * 17.0, 35.0, 16.0], [q * 17.0, 31.0, 11.0]];
        for i in 0..4 {
            let (a, b) = if q > 0.0 { (i, i + 1) } else { (i + 1, i) };
            slab(m, [crest[a], root[a], root[b], crest[b]], 1.7, k.bone, k.tint.scale(0.92 - 0.05 * i as f32));
        }
        m.horn(&crest, &[1.6, 2.4, 2.9, 2.6, 2.9], 6, k.bone, k.tint);
        m.horn(&[crest[4], [q * 28.0, 41.0, 3.6]], &[2.7, 1.4], 6, k.bone, k.tint);
        // ---- the legs: down and forward to the knee, and back along the floor
        m.bone([q * 14.0, 42.0, 17.0], [q * 41.0, 14.0, -8.0], 4.8, k.bone, k.tint);
        m.taper([q * 18.0, 43.5, 14.0], [q * 31.0, 30.0, 1.0], [8.0, 2.4], [6.4, 2.0], q * 34.0, k.plate, k.coat);
        m.taper([q * 28.0, 34.0, 4.0], [q * 40.0, 20.5, -8.0], [6.8, 2.2], [5.0, 1.8], q * 34.0, k.plate, k.coat);
        m.round([q * 35.4, 12.0, -8.0], [q * 46.6, 12.0, -8.0], 5.6, 5.6, 9, k.joint, W);
        m.round([q * 34.4, 12.0, -8.0], [q * 47.6, 12.0, -8.0], 2.4, 2.4, 6, "brass", W);
        m.bone([q * 41.0, 10.0, -5.0], [q * 40.0, 8.6, 38.0], 3.8, k.bone, k.tint);
        m.taper([q * 41.0, 3.8, -9.0], [q * 41.0, 9.0, -8.0], [14.0, 14.0], [9.0, 8.0], 0.0, k.joint, W);
        m.taper([q * 40.0, 3.8, 38.0], [q * 40.0, 8.0, 37.0], [10.0, 12.0], [7.0, 7.0], 0.0, k.joint, W);
        for z in LR {
            m.bolts([q * 35.6, 5.4, -9.0 + z * 5.0], [q * 46.4, 5.4, -9.0 + z * 5.0], 2, 1.3, [0.0, 1.0, 0.0]);
        }
        // ---- and out of each knee grows an arm
        m.bone([q * 42.0, 16.0, -6.0], [q * 45.0, 53.0, 9.0], 3.2, k.bone, k.tint);
        m.round([q * 42.6, 53.0, 9.4], [q * 47.4, 53.0, 9.4], 3.6, 3.6, 8, k.joint, W);
        m.bone([q * 45.0, 53.0, 9.0], [q * 39.0, 83.0, 8.4], 2.7, k.bone, k.tint);
        m.taper([q * 45.6, 22.0, -7.4], [q * 47.0, 46.0, 2.2], [5.0, 1.8], [3.6, 1.4], 0.0, k.plate, k.coat);
        m.gut(&[[q * 30.0, 4.0, 32.0], [q * 38.0, 20.0, 26.0], [q * 41.0, 40.0, 18.0], [q * 41.0, 62.0, 13.0], [q * 38.0, 80.0, 12.0]], 1.5, k.hose, RUB);
        m.gut(&[[q * 22.0, 4.0, 40.0], [q * 20.0, 18.0, 42.0], [q * 13.0, 30.0, 40.0], [q * 9.0, 40.0, 30.0]], 1.9, "bio_conduit", W);
        // ---- behind, what drives it: two bellows
        let (x, z) = (q * 27.0, 34.0);
        m.taper([x, 3.8, z], [x, 7.0, z], [16.0, 16.0], [14.0, 14.0], 0.0, k.joint, W);
        m.joint(LUNG[(q > 0.0) as usize], [x, 7.0, z], |m| {
            m.lathe([x, 6.6, z], [0.0, 1.0, 0.0], &[[4.8, 0.0], [6.8, 2.2], [4.8, 4.4], [6.8, 6.6], [4.8, 8.8], [6.6, 11.0], [4.6, 13.2], [5.6, 14.6], [0.0, 15.4]], 7, "leather", hx(0x6A5A50));
            m.round([x, 21.0, z], [x, 24.0, z], 2.0, 1.6, 6, "brass", W);
        });
        m.gut(&[[x, 23.0, z], [x * 0.9, 31.0, z + 1.0], [x * 0.66, 33.0, z - 3.0]], 1.4, k.hose, RUB);
    }
    // ---- the sleeve the collar runs out of: it goes past the hip on one side, and is propped on it
    m.round([15.0, 62.0, 45.0], [15.0, 62.0, 13.0], 4.2, 4.2, 9, k.plate, k.coat);
    m.round([15.0, 62.0, 15.6], [15.0, 62.0, 12.0], 5.2, 5.2, 9, k.joint, W);
    m.round([15.0, 62.0, 45.6], [15.0, 62.0, 42.0], 5.0, 5.0, 9, k.joint, W);
    m.bone([13.0, 47.0, 20.0], [15.0, 59.0, 19.0], 2.6, k.bone, k.tint);
    m.bone([13.0, 34.0, 26.0], [15.0, 59.0, 37.0], 2.6, k.bone, k.tint);
    m.gut(&[[20.0, 8.0, 40.0], [24.0, 34.0, 43.0], [20.0, 56.0, 43.0], [16.0, 61.0, 42.0]], 1.5, k.hose, RUB);
    if on {
        m.pilot([15.0, 67.6, 13.0], 1.3, hx(0xFF5030), true);
    }
}

/// Where the two ropes come off the drum, and where they are made fast to the shoulders.
const ROPED: [[f32; 3]; 2] = [[-13.0, 158.0, 36.8], [13.0, 158.0, 36.8]];
const TIED: [[f32; 3]; 2] = [[-13.4, 107.0, 37.0], [13.4, 107.0, 37.0]];
/// Behind all of it an honest piece of ironwork, that it hangs from by the shoulders: what it bows with, it is let down by.
fn gallows(m: &mut M, k: &Skin) {
    for q in LR {
        m.taper([q * 43.0, 3.4, 39.0], [q * 43.0, 9.0, 39.6], [12.0, 13.0], [8.4, 9.0], 0.0, k.joint, W);
        m.truss([q * 43.0, 8.0, 40.0], [q * 43.0, 150.0, 40.0], 7.0, 1.5, k.joint, W);
        m.taper([q * 42.0, 128.0, 40.0], [q * 24.0, 150.0, 40.0], [2.6, 2.6], [2.6, 2.6], 0.0, k.joint, W);
        m.b(q * 43.0, 149.0, 40.0, 9.4, 6.4, 9.0, k.joint);
        m.bolts([q * 40.4, 152.0, 35.4], [q * 45.6, 152.0, 35.4], 2, 1.4, [0.0, 0.0, -1.0]);
        // a rope that goes on down, to where somebody could let it all go at once
        m.horn(&[[q * 40.0, 150.0, 44.0], [q * 39.6, 80.0, 44.4], [q * 40.0, 24.0, 44.0]], &[0.5], 4, "cable_black", W);
        m.taper([q * 18.4, 151.0, 40.0], [q * 18.0, 161.0, 40.0], [2.4, 8.0], [2.0, 5.0], 0.0, k.plate, k.coat);
    }
    m.truss([-39.0, 152.0, 40.0], [39.0, 152.0, 40.0], 6.0, 1.4, k.joint, W);
    m.joint(DRUM, [0.0, 158.0, 40.0], |m| {
        m.round([-17.0, 158.0, 40.0], [17.0, 158.0, 40.0], 2.9, 2.9, 9, "ribbed", W);
        m.round([-20.0, 158.0, 40.0], [20.0, 158.0, 40.0], 1.2, 1.2, 6, "brass", W);
        for x in [-16.4f32, -9.6, 9.6, 16.4] {
            m.round([x - 0.5, 158.0, 40.0], [x + 0.5, 158.0, 40.0], 4.0, 4.0, 8, k.joint, W);
        }
        m.cog([21.6, 158.0, 40.0], [1.0, 0.0, 0.0], 4.0, 1.8, 11, "brass", OILED);
    });
    for i in 0..2 {
        m.joint(ROPE[i], TIED[i], |m| m.horn(&[TIED[i], ROPED[i]], &[0.75], 5, "cable_black", W));
    }
    // ---- and somebody has hung up a few necks on it, to dry, the way one hangs up onions
    for (i, x) in [-35.0f32, -28.2, 29.6, 36.0].into_iter().enumerate() {
        let n = 5 + (m.s.h(900 + i as i64) * 3.4) as usize;
        let lean = 3.4 * (m.s.h(910 + i as i64) - 0.5);
        let at = |v: f32| { let k = v / n as f32; [x + lean * k * k, 145.0 - v * 3.1, 36.0 - 1.6 * (k * 3.0).sin()] };
        m.horn(&[[x, 149.6, 36.4], [x, 147.4, 35.0], [x + 0.6, 146.0, 36.2]], &[0.5, 0.45, 0.3], 4, "steel_dark", W);
        m.horn(&[[x, 147.0, 36.0], at(n as f32 * 0.5), at(n as f32), at(n as f32 + 1.6)], &[0.5, 0.6, 0.6, 0.14], 4, "cable_red", W);
        for v in 0..n {
            let ([o, y, z], s) = (at(v as f32), 2.0 - 0.06 * v as f32);
            m.taper([o, y - 1.25, z], [o + 0.1, y + 1.25, z], [s * 1.3, s * 1.2], [s * 1.6, s * 1.4], 14.0 * (m.s.h(920 + (i * 9 + v) as i64) - 0.5), "cast_bone", IVORY.scale(0.86));
            m.taper([o - s * 1.6, y - 0.9, z + 0.6], [o + s * 1.6, y - 0.5, z + 0.6], [0.9, 0.8], [0.9, 0.8], 0.0, "cast_bone", IVORY.scale(0.78));
        }
    }
}

/// The hand that is where its face would be, as it is when it has hold of a head.
fn crown(m: &mut M, k: &Skin, on: bool) {
    let w = WRIST;
    let o = w - Vec3::Y * DROP;
    m.round([-3.4, w.y, w.z], [3.4, w.y, w.z], 3.1, 3.1, 8, k.joint, W);
    m.lathe([0.0, w.y - 1.0, w.z], [0.0, -1.0, 0.0], &[[0.0, -1.8], [3.2, -1.6], [5.4, 0.6], [5.4, 2.2], [4.2, 3.4], [0.0, 3.4]], 10, k.plate, k.coat);
    // what it looks with sits in the palm, between the fingers
    let l = w.y - 4.6;
    m.lathe([0.0, l, w.z], [0.0, -1.0, 0.0], &[[3.8, -0.4], [4.2, 1.0], [3.1, 1.0]], 10, "brass", W);
    m.decal([[-3.1, l - 1.1, w.z - 3.1], [-3.1, l - 1.1, w.z + 3.1], [3.1, l - 1.1, w.z + 3.1], [3.1, l - 1.1, w.z - 3.1]], "lens", W);
    m.lathe(o.into(), [0.0, 1.0, 0.0], &[[9.0, -1.6], [10.4, -0.9], [10.4, 0.9], [9.0, 1.6], [7.8, 0.9], [7.8, -0.9], [9.0, -1.6]], 16, "brass", OILED);
    for i in 0..3 {
        let d = out(i as f32 * 120.0 + 60.0);
        let p = |r: f32, y: f32| (o + d * r + Vec3::Y * y).to_array();
        m.horn(&[p(9.0, 0.8), p(10.6, 4.0), p(8.8, 7.2), p(4.2, 8.6)], &[1.5, 1.2, 1.3, 1.9], 6, k.bone, k.tint);
    }
    for (i, (a, kn, tip)) in SEVEN.into_iter().enumerate() {
        let d = out(a);
        let side = d.cross(Vec3::Y);
        let q = |r: f32, y: f32| o + d * r + Vec3::Y * y;
        // a lamp between every two of them, so that there is no shadow on what they hold
        let g = out(a + if i == 6 { 22.0 } else { 22.0 * a.signum() }) * 8.6 + o;
        if on { m.glow(g.x, g.y - 2.3, g.z, 1.5, 0.9, 1.5, "lamp_white", if k.kuro { hx(0xC8F4FF) } else { hx(0xFFE8C0) }) } else { m.b(g.x, g.y - 2.3, g.z, 1.5, 0.9, 1.5, "glass_dark") }
        let root = q(9.4, -0.8);
        m.joint(FINGER[i], root.into(), |m| {
            m.round((root - side * 2.0).into(), (root + side * 2.0).into(), 2.0, 2.0, 7, "blued", W);
            let bend = q(kn[0], kn[1]);
            m.horn(&[root.into(), q(9.4 + (kn[0] - 9.4) * 0.74, kn[1] * 0.44).into(), bend.into()], &[1.5, 1.1, 1.45], 6, k.bone, k.tint);
            m.horn(&[q(11.4, 0.6).into(), q(kn[0] + 1.7, kn[1] * 0.44).into(), q(kn[0] + 1.6, kn[1] + 0.6).into()], &[0.38], 4, "copper", W);
            m.joint(TIP[i], bend.into(), |m| {
                m.round((bend - side * 1.6).into(), (bend + side * 1.6).into(), 1.6, 1.6, 7, "blued", W);
                let pad = q(tip[0], tip[1]);
                let mid = q(kn[0] * 0.60 + tip[0] * 0.40 + 1.2, kn[1] * 0.42 + tip[1] * 0.58);
                m.horn(&[bend.into(), mid.into(), pad.into()], &[1.35, 1.0, 0.75], 6, k.bone, k.tint);
                m.horn(&[(bend + d * 1.6).into(), (mid + d * 1.4).into(), (pad + d * 1.0).into()], &[0.3], 4, "copper", W);
                // (soft, and worn dark: a great many have been here)
                let into = (Vec3::Y * 0.4 - d).normalize();
                let soft = |m: &mut M| m.round((pad - into * 0.5).into(), (pad + into * 0.8).into(), 1.6, 1.3, 7, "leather", hx(0x7A5A48));
                if i < 2 { m.joint(PAD[i], pad.into(), soft) } else { soft(m) }
            });
        });
    }
}

/// What goes round the neck: a rod out of the sleeve, a post on the end of it that goes up and down, and on that the ring and the wheel.
fn neck_ring(m: &mut M, k: &Skin, on: bool) {
    let [x, z] = [15.0, 8.0];
    let n = NECK;
    let y = n.y;
    m.joint(BOOM, [x, 62.0, z], |m| {
        m.round([x, 62.0, 44.0], [x, 62.0, z], 2.4, 2.4, 8, "brushed", W);
        m.bone([x, 44.0, z], [x, 77.0, z], 3.7, k.bone, k.tint);
        m.round([x, 76.0, z], [x, 78.6, z], 3.9, 3.6, 8, k.joint, W);
        m.round([x, 58.0, z], [x, 66.0, z], 4.2, 4.2, 9, k.joint, W);
        m.bolts([x - 2.0, 62.0, z - 4.2], [x + 2.0, 62.0, z - 4.2], 2, 1.3, [0.0, 0.0, -1.0]);
        m.gut(&[[x + 1.0, 45.0, z + 1.0], [x + 6.0, 41.0, z + 2.0], [x + 7.0, 52.0, z + 3.0], [x + 3.0, 59.0, z + 3.0]], 1.0, k.hose, RUB);
        m.taper([x + 0.4, 48.0, z - 3.6], [x + 0.2, 57.0, z - 4.2], [4.6, 1.2], [3.2, 1.0], 0.0, k.plate, k.coat);
        m.taper([x + 0.2, 67.0, z - 4.2], [x + 0.4, 75.0, z - 3.6], [3.2, 1.0], [4.4, 1.2], 0.0, k.plate, k.coat);
        m.joint(GILLS, [x, 78.2, z], |m| {
            m.lathe([x, 78.2, z], [0.0, 1.0, 0.0], &[[2.4, 0.0], [3.3, 1.2], [2.4, 2.4], [3.3, 3.6], [2.4, 4.8], [3.2, 6.0], [2.4, 7.2], [0.0, 7.2]], 7, "rubber", RUB);
        });
        m.joint(COLLAR, [x, 78.0, z], |m| {
            m.round([x, 48.0, z], [x, 87.0, z], 1.9, 1.9, 7, "brushed", W);
            m.horn(&[[x, 85.0, z], [x - 0.6, y - 0.6, z - 1.0], [x - 4.0, y + 0.4, z - 4.4], [6.0, y - 1.0, -0.4], [0.0, y - 1.6, 0.6]], &[2.8, 2.6, 2.3, 2.1, 1.8], 7, k.bone, k.tint);
            // a bar that the two halves run on
            m.round([-12.0, y - 1.6, 0.6], [13.0, y - 1.6, 0.6], 1.25, 1.25, 6, "brushed", W);
            m.round([-1.6, y - 1.6, 0.6], [1.8, y - 1.6, 0.6], 2.2, 2.2, 7, k.joint, W);
            m.joint(PINION, [0.0, y + 0.6, 0.8], |m| m.cog([0.0, y + 0.6, 0.8], [0.0, 1.0, 0.0], 2.4, 1.6, 6, "brass", OILED));
            m.round([0.0, y + 1.0, 0.8], [0.0, y + 5.4, 0.8], 1.7, 1.5, 7, k.plate, k.coat);
            for (i, q) in LR.into_iter().enumerate() {
                // what holds the shoulders: a prong on either side of the neck
                let h = [q * 3.0, y - 2.8, -1.0];
                m.joint(GRIP[i], h, |m| {
                    m.horn(&[h, [q * 5.2, y - 2.8, -5.0], [q * 5.4, y - 3.0, -10.0], [q * 4.2, y - 3.2, -15.0], [q * 1.4, y - 3.2, -17.4]], &[1.3, 1.3, 1.15, 1.0, 0.5], 6, "brushed", W);
                    m.round([h[0], y - 4.0, h[2]], [h[0], y - 0.6, h[2]], 1.5, 1.5, 6, k.joint, W);
                });
                m.joint(GUIDE[i], [q * 8.0, y - 1.2, n.z], |m| {
                    let arc = |r: f32, a: f32, y: f32| (n + out(q * a) * r + Vec3::Y * y).to_array();
                    m.horn(&(0..=5).map(|i| arc(9.4, 6.0 + i as f32 * 33.0, -1.2)).collect::<Vec<_>>(), &[0.95], 5, k.joint, W);
                    m.round([q * 5.6, y - 1.6, 0.6], [q * 9.0, y - 1.6, 0.6], 2.1, 2.1, 7, k.joint, W);
                    m.horn(&[[q * 7.2, y - 1.4, 0.2], arc(9.4, 138.0, -1.2)], &[1.2, 0.9], 5, k.joint, W);
                    if on {
                        let g = arc(10.0, 62.0, -0.6);
                        m.glow(g[0], g[1], g[2], 1.0, 0.7, 1.0, "lamp_white", hx(0xFF4030));
                    }
                    m.joint(HALF[i], n.into(), |m| {
                        m.horn(&(0..=6).map(|i| arc(7.4, 2.0 + i as f32 * 29.3, 0.0)).collect::<Vec<_>>(), &[1.05], 5, "brass", OILED);
                        for t in 0..7 {
                            let a = 12.0 + t as f32 * 26.0;
                            m.taper(arc(7.9, a, 0.0), arc(9.3, a, 0.0), [1.2, 1.4], [0.7, 0.9], 0.0, "brass", W);
                        }
                        for (n3, a) in [30.0, 90.0, 150.0].into_iter().enumerate() {
                            let id = KEY[i * 3 + n3];
                            m.joint(id, arc(6.6, a, 0.0), |m| {
                                m.horn(&[arc(8.4, a, 0.0), arc(3.6, a, 0.0)], &[0.6, 0.46], 4, "brushed", W);
                                m.taper(arc(4.8, a, -0.9), arc(3.6, a, -0.9), [0.5, 1.0], [0.5, 1.0], 0.0, "brushed", W);
                                m.round(arc(8.2, a, 0.0), arc(9.4, a, 0.0), 0.9, 0.7, 4, "steel_dark", W);
                            });
                        }
                    });
                });
            }
        });
    });
}

/// What has been left there, and what it needs besides.
fn left_there(m: &mut M, k: &Skin, on: bool) {
    // ---- a bucket, and what is in it
    let b = BUCKET;
    m.lathe([b.x, 4.0, b.z], [0.0, 1.0, 0.0], &[[0.0, 0.0], [5.6, 0.0], [7.4, 11.0], [7.9, 11.0], [7.9, 12.0], [6.9, 12.0], [6.2, 7.0], [0.0, 7.0]], 10, "corrugated", hx(0x9A948A));
    for i in 0..9 {
        let (a, r) = (i as f32 * 137.0, 1.2 + 4.0 * m.s.h(700 + i));
        let at = Vec3::new(b.x, 11.4 + 2.6 * (1.0 - r / 5.4) + 0.7 * m.s.h(720 + i), b.z) + out(a) * r;
        let turn = turned(80.0 * m.s.h(740 + i) - 30.0, a, 90.0 * m.s.h(760 + i));
        let from = m.q.len();
        vertebra(m, at, 1.9, "cast_bone", IVORY.scale(0.80 + 0.2 * m.s.h(780 + i)));
        for q in &mut m.q[from..] {
            (q.p, q.n) = (q.p.map(|v| at + turn * (v - at)), turn * q.n);
        }
    }
    vertebra(m, Vec3::new(b.x + 11.0, 5.4, b.z - 4.0), 1.9, "cast_bone", IVORY);
    m.horn(&[[b.x - 7.6, 15.6, b.z], [b.x - 6.0, 10.0, b.z - 7.4], [b.x + 6.0, 10.0, b.z - 7.4], [b.x + 7.6, 15.6, b.z]], &[0.4], 4, "steel_dark", W);
    // ---- on the one side a needle, for what it hears; on the other a stone, for the shears
    m.taper([46.0, 58.0, 5.0], [46.0, 68.0, 4.4], [6.0, 6.0], [7.6, 5.0], 0.0, k.joint, W);
    // (it looks a little to one side, at whoever stands by the ear)
    let (g, w) = (Vec3::new(46.0, 64.0, 1.6), Vec3::new(-0.24, 0.1, -1.0).normalize());
    let (up, side) = (w.cross(Vec3::X).normalize(), w.cross(Vec3::X).cross(w).normalize());
    let at = |a: f32, b: f32, d: f32| (g + side * a + up * b + w * d).to_array();
    m.round(at(0.0, 0.0, -1.2), at(0.0, 0.0, 0.4), 3.9, 3.7, 10, "brass", OILED);
    m.decal([at(-2.8, 2.8, 0.5), at(-2.8, -2.8, 0.5), at(2.8, -2.8, 0.5), at(2.8, 2.8, 0.5)], "gauges", W);
    if let Some(q) = m.q.last_mut() {
        // (there are four on the picture, and this is one of them)
        q.uv = q.uv.map(|v| (v * 13.0 + 2.0) / 32.0);
    }
    m.joint(NEEDLE, at(0.0, 0.0, 0.7), |m| m.taper(at(0.0, -0.8, 0.7), at(0.0, 2.7, 0.7), [0.5, 0.2], [0.2, 0.2], 0.0, "plaster_red", hx(0xE04030)));
    let s = STONED;
    m.joint(STONE, s.into(), |m| m.round([s.x - 1.3, s.y, s.z], [s.x + 1.3, s.y, s.z], 5.0, 5.0, 12, "board_concrete", hx(0xB0A290)));
    m.round([s.x - 3.4, s.y, s.z], [s.x + 3.4, s.y, s.z], 0.8, 0.8, 6, "brass", W);
    for q in LR {
        m.taper([s.x + q * 2.8, s.y + 0.4, s.z], [s.x + q * 1.4, 59.0, 8.6], [1.0, 2.4], [1.4, 3.4], 0.0, k.joint, W);
    }
    // ---- and a barber's shelf: a glass, a comb, pins, a mirror no larger than a hand
    m.b(46.0, 39.0, -4.0, 9.0, 1.0, 7.0, "dark_planks");
    m.taper([45.4, 32.0, 3.0], [46.0, 39.0, -3.0], [1.6, 1.6], [1.6, 1.6], 0.0, k.joint, W);
    m.drum(48.0, 40.0, -4.6, 1.3, 4.0, "glass_green", "glass_green", W);
    m.r(47.8, 44.0, -4.6, 0.5, 6.4, 1.5, [0.0, -20.0, -12.0], "bio_bone", W);
    m.r(44.0, 42.8, -3.4, 4.4, 5.6, 0.5, [12.0, -24.0, 0.0], "brass", OILED);
    m.pic(44.15, 40.4, -3.74, 3.6, 4.7, [12.0, -24.0, 0.0], "glass", hx(0xD0E0E8));
    // (whoever had one had one: they are tied on here)
    for (i, c) in [0xB03A48u32, 0x4A6A9A, 0xD8C8A0, 0x7A4A8A, 0xC87A2A, 0x3A7A6A].into_iter().enumerate() {
        let k = 0.22 + 0.105 * i as f32;
        let at = Vec3::new(-45.0, 53.0, 9.0).lerp(Vec3::new(-39.0, 83.0, 8.4), k);
        let (x, y, z) = (at.x, at.y, at.z);
        m.round([x, y, z], [x + 0.3, y + 1.5, z], 2.5, 2.4, 6, "cloth", hx(c));
        let (l, d) = (5.0 + 4.0 * m.s.h(800 + i as i64), 1.4 * (m.s.h(810 + i as i64) - 0.5));
        for q in LR {
            m.film([[x + 1.0 + q * 0.7, y + 0.8, z - 2.3], [x + 1.0 + q * 1.6 + d, y - l * if q > 0.0 { 1.0 } else { 0.7 }, z - 2.6], [x + 2.0 + q * 1.6 + d, y - l * if q > 0.0 { 1.0 } else { 0.7 } + 0.6, z - 2.7], [x + 2.0 + q * 0.7, y + 0.8, z - 2.4]], "cloth", hx(c).scale(0.88));
        }
    }
    if on {
        m.quick(Motion::Fall { by: 78.0, every: 2.9, at: 0.4 }, [1.0, 84.0, -11.0], |m| m.t(1.0, 84.0, -11.0, 0.45, 1.0, 0.45, "asphalt", hx(0x3A2A20)));
    }
    for q in LR {
        m.caged([q * 48.0, 57.6, 10.0], 2.6, hx(0xFF6030), on);
    }
}

// ---------------------------------------------------------------------------------------- what it does

/// The whole of it. `slow` is how much of it is done for its own sake, and `neck` whether that comes along.
fn lifting(l: &Cargo, r: &mut Rng, slow: f32, neck: bool) -> Vec<Beat> {
    if l.sort != Sort::Body || !l.has(Seat::Head) {
        return vec![];
    }
    let takes = Does::Takes(Seat::Head, 1);
    if !l.soul {
        // there is nobody in it, and nobody to wait for
        let mut v = vec![Beat::new(TAKE, r.range(2.1, 2.6)), Beat::new(KEYS, r.range(0.9, 1.3)), Beat::new(LOWER, r.range(1.0, 1.4))];
        if r.chance(0.5) {
            v.push(Beat::of(QUARTER, 1, r.range(0.8, 1.1)));
        }
        v.push(Beat::of(QUARTER, 4, r.range(0.8, 1.1)));
        v.push(Beat::new(LIFT, r.range(1.3, 1.8)).does(takes).at(0.05));
        v.push(Beat::new(SHEAR, r.range(1.0, 1.4)));
        let kept = if !neck && r.chance(0.5) {
            v.push(Beat::new(TRIM, r.range(1.9, 2.3)));
            0
        } else {
            KEPT
        };
        let lay = Beat::of(LAY, kept, r.range(2.0, 2.4)).does(Does::Gives(1, 1)).at(0.90);
        let away = Beat::of(LET, kept, r.range(2.6, 3.0)).does(Does::Gives(0, 2)).at(0.56);
        if r.chance(0.6) {
            v.extend([lay, away]);
        } else {
            v.extend([Beat { arg: kept | HAS, ..away }, Beat { arg: kept | GONE, ..lay }, Beat::of(BACK, GONE, r.range(1.5, 2.0))]);
        }
        return v;
    }
    let who = if l.awake { SOUL } else { 0 };
    let long = |r: &mut Rng, a: f32, b: f32| r.range(a, b) * (1.0 + 0.55 * slow);
    let mut v = vec![Beat::of(TAKE, who, r.range(2.8, 3.6))];
    let look = l.awake && r.chance(0.8 + slow);
    let first = r.chance(0.5);
    if look && first {
        v.push(Beat::of(LOOK, who | r.below(2) as u8, long(r, 2.6, 4.0)));
    }
    v.push(Beat::of(KEYS, who, r.range(1.7, 2.3)));
    if look && !first {
        v.push(Beat::of(LOOK, who | HAS | r.below(2) as u8, long(r, 2.6, 4.0)));
    }
    v.push(Beat::of(LOWER, who, long(r, 2.2, 3.0)));
    // a quarter; it listens; another. Now and then it hears something it does not like, and there is a third
    let turns = if r.chance(0.3 + 0.2 * slow) { 3 } else { 2 };
    for i in 0..turns {
        let far = if r.chance(0.3) { 8 } else { 0 };
        let last = if i + 1 == turns { 4 } else { 0 };
        v.push(Beat::of(QUARTER, who | far | if last > 0 { last } else { i }, long(r, 1.9, 2.6)));
        if last == 0 || r.chance(0.35 + 0.4 * slow) {
            v.push(Beat::of(LISTEN, who | last | r.below(2) as u8, long(r, 2.0, 3.2)));
        }
    }
    v.push(Beat::of(LIFT, who, long(r, if neck { 7.0 } else { 5.0 }, if neck { 9.0 } else { 6.6 })).does(takes).at(0.05));
    // strand after strand, and it lets them finish
    for i in 0..5u8 {
        if l.awake && r.chance(0.22 + 0.4 * slow) {
            v.push(Beat::of(WAIT, who | i, long(r, 1.4, 2.6)));
        }
        v.push(Beat::of(SNIP, who | i, long(r, 1.05, 1.6)));
    }
    if l.awake && r.chance(0.55 + 0.45 * slow) {
        v.push(Beat::of(WAIT, who | 5, long(r, 1.8, 3.0)));
    }
    v.push(Beat::of(LAST, who | 5, long(r, 2.4, 3.2)));
    if l.awake {
        v.push(Beat::of(SHOW, who | r.below(2) as u8, long(r, 5.0, 7.0)));
    }
    if !neck {
        v.push(Beat::of(TRIM, who, r.range(2.6, 3.2)));
    }
    let lay = Beat::of(LAY, who, long(r, 2.8, 3.4));
    let hair = Beat::of(HAIR, who | r.below(2) as u8, long(r, 2.8, 3.8)).does(Does::Gives(1, 1)).at(0.84);
    let away = Beat::of(LET, who, r.range(3.4, 4.2)).does(Does::Gives(0, 2)).at(0.56);
    // (sometimes it has them watch the rest of them go)
    if l.awake && r.chance(0.45) {
        v.extend([Beat { arg: who | HAS, ..away }, Beat { arg: lay.arg | GONE, ..lay }, Beat { arg: hair.arg | GONE, ..hair }, Beat::of(BACK, who | GONE, r.range(1.8, 2.4))]);
    } else {
        v.extend([lay, hair, away]);
    }
    v
}
fn lift_it(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    lifting(l, r, 0.0, false)
}
fn slowly(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    lifting(l, r, 1.0, false)
}
fn with_neck(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    lifting(l, r, 0.3, true)
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        TAKE => Touch::Taken,
        KEYS | LOWER => Touch::Held,
        LOOK => Touch::Looked,
        QUARTER | SNIP | SHEAR => Touch::Cut(Seat::Head),
        LISTEN | WAIT => Touch::Waits,
        LIFT | LAST => Touch::Torn(Seat::Head),
        SHOW => Touch::Shown(Seat::Head),
        LET if b.arg & HAS != 0 => Touch::Shown(Seat::Head),
        TRIM | LAY => Touch::Carried,
        HAIR => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

fn railed(l: &Cargo) -> Vec3 {
    RAILED + Vec3::Y * l.lift()
}
/// It works on all of them at one height, whatever is under it. (Unless their feet would be on the floor.)
fn held(l: &Cargo) -> Vec3 {
    NECK + Vec3::Y * (l.long() - 84.0).max(0.0)
}
/// So far over the end of a neck the ring is that has the head: over the crown of it, and no nearer than the fingers are long.
fn over(l: &Cargo) -> f32 {
    (l.head[0] + 3.8).max(17.2)
}
/// How far it draws them out.
fn far(c: &Cue) -> f32 {
    match c.way { 2 => 27.0, 1 => 19.0, _ => 17.0 }
}
/// Where the ring round the neck is.
fn ring(c: &Cue, l: &Cargo) -> Vec3 {
    let (a, b) = (railed(l), held(l));
    let rest = NECK + Vec3::Y * 1.2 * c.sway(0.06, 0.3);
    match c.beat.what {
        IDLE => rest,
        TAKE if c.k < 0.5 => rest.lerp(Vec3::new(rest.x, a.y, rest.z), c.from(0.02, 0.24)).lerp(a, c.from(0.12, 0.40)),
        TAKE => a.lerp(a + Vec3::Y * 1.8, c.from(0.52, 0.60)).lerp(b, c.from(0.60, 0.94)),
        LET if c.k < 0.60 => b.lerp(a + Vec3::Y * 1.8, c.from(0.04, 0.42)).lerp(a, c.from(0.42, 0.50)),
        LET => a.lerp(rest, c.from(0.64, 0.98)),
        _ if c.beat.arg & GONE != 0 => rest,
        _ => b,
    }
}
fn whom(c: &Cue, l: &Cargo) -> Vec3 {
    if c.is(TAKE) && c.k < 0.5 { railed(l) } else { ring(c, l) }
}
/// Which strand is cut as which: the one in the middle always comes last.
fn turn_of(c: &Cue, i: usize) -> usize {
    if i >= 5 { 5 } else { (0..5).filter(|k| (c.die(40 + *k as i64), *k) < (c.die(40 + i as i64), i)).count() }
}
/// How far it has come apart: 0 whole .. 1 two ends.
fn apart(c: &Cue, i: usize) -> f32 {
    let (n, at) = ((c.beat.arg & 7) as usize, turn_of(c, i));
    match c.beat.what {
        SNIP if at == n => c.from(0.60, 0.70),
        SNIP | WAIT => (at < n) as u8 as f32,
        LAST if i == 5 => c.from(0.72, 0.80),
        SHEAR => { let t = 0.40 + 0.05 * at as f32; c.from(t, t + 0.08) }
        LAST | SHOW | TRIM | LAY | HAIR | LET | BACK => 1.0,
        _ => 0.0,
    }
}
/// How far they have been drawn out by now.
fn drawn(c: &Cue) -> f32 {
    match c.beat.what {
        LIFT => {
            // one bone, and it stops; and the next
            let n = far(c) / 3.4;
            let x = ((c.k - 0.08) / 0.88).clamp(0.0, 1.0) * n;
            far(c) * ((x.floor() + ease((x.fract() * 1.35).min(1.0))) / n).min(1.0)
        }
        // (whatever it has cut does not hold it back any more)
        SNIP | WAIT | LAST | SHEAR => far(c) + 0.35 * (0..6).map(|i| apart(c, i)).sum::<f32>(),
        SHOW | TRIM | LAY | HAIR | LET | BACK => far(c) + 2.1,
        _ => 0.0,
    }
}
type Pose = (Vec3, Quat);
fn mix(a: Pose, b: Pose, k: f32) -> Pose {
    (a.0.lerp(b.0, k), a.1.slerp(b.1, k))
}
/// Looking that way, and as upright as that lets one be.
fn facing(way: Vec3) -> Quat {
    both(Vec3::NEG_Z, Vec3::Y, way, Vec3::Y)
}
/// When it has nothing in it, the hand hangs there half open; and it turns the palm to whoever stands nearest.
fn resting(c: &Cue) -> Pose {
    let at = WRIST + Vec3::new(5.0 * c.sway(0.043, 0.2), 1.0 + 2.0 * c.sway(0.071, 0.0), 2.4 + 1.2 * c.sway(0.053, 0.6));
    let to = c.eye.unwrap_or(Vec3::new(70.0 * c.sway(0.031, 0.4), 50.0, -120.0));
    let way = Vec3::NEG_Y.lerp((to - at).normalize_or(Vec3::NEG_Y), 0.62).normalize_or(Vec3::NEG_Y);
    (at, both(Vec3::NEG_Y, Vec3::NEG_Z, way, Vec3::new(0.12 * c.sway(0.09, 0.0), 0.4, -1.0)))
}
/// Beside what it was, turned to it; over the bucket; and on the belt.
const ASIDE: Vec3 = Vec3::new(-31.0, 101.0, -27.0);
const OVER: Vec3 = Vec3::new(-29.0, 99.0, -14.0);
/// The wrist of the crown, and how it is turned.
fn crown_at(c: &Cue, l: &Cargo) -> Pose {
    let n = held(l);
    let high = over(l) + DROP;
    let on = |e: Vec3, q: Quat| (e + q * Vec3::Y * high, q);
    let up = n + Vec3::Y * drawn(c);
    let rest = resting(c);
    let above = on(n + Vec3::new(2.0 * c.sway(0.11, 0.0), 23.0 + 1.2 * c.sway(0.16, 0.2), 1.0), Quat::from_rotation_z(0.05 * c.sway(0.13, 0.4)));
    // (it lays them over a little when they say something)
    let nod = Quat::from_rotation_z(0.10 * c.voice * c.sway(0.21, 0.1).signum()) * Quat::from_rotation_x(0.02 * c.sway(0.27, 0.0));
    let put = on(BELT, Quat::IDENTITY);
    let away = on(BELT + Vec3::Y * 5.0, Quat::IDENTITY);
    match c.beat.what {
        IDLE => rest,
        TAKE => mix(rest, above, c.from(0.30, 1.0)),
        KEYS => above,
        LOOK => {
            // round to the face, from one side and then from the other
            let face = n + Vec3::new(0.0, l.head[0] * 0.55, -l.head[1] * 0.4);
            let q = if c.beat.arg & 1 == 0 { 1.0 } else { -1.0 };
            let s = q * (1.0 - 2.0 * c.from(0.34, 0.66));
            let way = Vec3::new(0.62 * s, 0.66, -0.44).normalize();
            let near = 31.0 - 4.0 * hump(c.k);
            mix(above, (face + way * near, both(Vec3::NEG_Y, Vec3::NEG_Z, -way, Vec3::new(0.0, 1.0, -0.5))), c.over(0.02, 0.32, 0.70, 0.98))
        }
        LOWER => mix(above, on(n, Quat::IDENTITY), c.from(0.04, 0.50)),
        QUARTER => on(n + Vec3::new(0.10 * (c.t * 83.0).sin(), 0.0, 0.08 * (c.t * 71.0).cos()) * c.over(0.14, 0.2, 0.58, 0.64), Quat::IDENTITY),
        LISTEN => on(n, Quat::IDENTITY),
        LIFT => on(up, Quat::IDENTITY),
        SNIP | WAIT | SHEAR => on(up, nod),
        LAST => on(up + Vec3::Y * 1.4 * hump(c.from(0.70, 0.86)), nod),
        SHOW => {
            // out from over it, round, and near enough to see
            let to = n + Vec3::new(0.0, -13.0, 0.0);
            let k = c.from(0.02, 0.40);
            let near = ASIDE.lerp(Vec3::new(to.x, ASIDE.y, to.z), 0.16 * c.from(0.45, 0.8));
            let lean = Quat::from_axis_angle((to - near).normalize(), 0.13 * (c.k * 9.0).sin() * c.from(0.4, 0.55));
            let way = facing((to - near).normalize());
            let (a, b) = (on(up, Quat::IDENTITY), on(near, lean * way));
            (a.0.lerp(b.0, k) + Vec3::new(0.0, 4.0, -7.0) * hump(k), a.1.slerp(b.1, c.from(0.12, 0.46)))
        }
        TRIM => {
            let from = if c.was.what == SHOW { let to = n + Vec3::new(0.0, -13.0, 0.0); let e = ASIDE.lerp(Vec3::new(to.x, ASIDE.y, to.z), 0.16); on(e, facing((to - e).normalize())) } else { on(up, Quat::IDENTITY) };
            let to = on(OVER, facing(Vec3::new(-0.3, 0.0, -1.0)));
            let k = c.from(0.0, 0.34);
            let (p, q) = mix(from, to, k);
            (p + Vec3::new(-2.0, 3.0, -4.0) * hump(k), q)
        }
        LET if c.beat.arg & HAS != 0 => {
            // it has them look after it
            let e = OVER + Vec3::new(0.0, 3.0 * c.from(0.0, 0.3), 0.0);
            let look = facing((ring(c, l) + Vec3::NEG_Y * 16.0 - e).normalize());
            let front = facing(Vec3::new(-0.3, 0.0, -1.0));
            on(e, front.slerp(look, c.over(0.0, 0.2, 0.80, 1.0)))
        }
        LAY => {
            let from = if matches!(c.was.what, TRIM | LET) { on(OVER, facing(Vec3::new(-0.3, 0.0, -1.0))) } else if c.was.what == SHOW { let to = n + Vec3::new(0.0, -13.0, 0.0); let e = ASIDE.lerp(Vec3::new(to.x, ASIDE.y, to.z), 0.16); on(e, facing((to - e).normalize())) } else { on(up, Quat::IDENTITY) };
            let k = c.from(0.02, 0.80);
            let (p, q) = mix(from, put, k);
            let (p, q) = (p + Vec3::new(-3.0, 7.0, -7.0) * hump(k), q);
            // (whoever is only a thing is let go here)
            if c.beat.does != Does::Nothing { (p.lerp(away.0, c.from(0.90, 1.0)), q) } else { (p, q) }
        }
        HAIR => mix(put, away, c.from(0.02, 0.24) * 0.45 + c.from(0.84, 1.0) * 0.55),
        LET | BACK => {
            let k = c.from(0.0, if c.is(BACK) { 0.95 } else { 0.62 });
            let (p, q) = mix(away, rest, k);
            (p + Vec3::new(-8.0, 6.0, -4.0) * hump(k), q)
        }
        _ => rest,
    }
}
/// How far open each of the fingers is: 0 on the head, 1 as wide as they go.
fn spread(c: &Cue, i: usize) -> f32 {
    let n = i as f32;
    let ripple = 0.5 + 0.5 * c.sway(0.13, n / 7.0);
    // (from the back to the front, one after another)
    let late = [5.0, 6.0, 2.0, 3.0, 1.0, 4.0, 0.0][i] / 7.0;
    let near = c.eye.map_or(0.0, |e| 1.0 - ((e - Vec3::new(0.0, 60.0, -20.0)).length() / 150.0).min(1.0));
    let idle = 0.30 + 0.22 * ripple + 0.35 * near;
    match c.beat.what {
        IDLE => idle,
        TAKE => idle + (0.80 - idle) * c.from(0.3, 0.9),
        KEYS => 0.80 + 0.08 * ripple,
        LOOK => 0.80 + (0.42 + 0.20 * ripple - 0.80) * c.over(0.05, 0.3, 0.75, 1.0),
        LOWER => { let t = 0.44 + 0.34 * late; 0.86 * (1.0 - c.from(t, t + 0.16)) + 0.05 * c.from(0.0, 0.1) * (1.0 - c.from(0.3, 0.5)) }
        LAY if c.beat.does != Does::Nothing => 0.75 * c.from(0.82, 0.90),
        HAIR => {
            let mine = i == (c.beat.arg & 1) as usize;
            if mine { 0.75 * c.from(0.82, 0.96) } else { let t = 0.02 + 0.14 * late; 0.75 * c.from(t, t + 0.12) }
        }
        BACK | LET if c.beat.arg & HAS == 0 => 0.75 + (idle - 0.75) * c.from(0.5, 1.0),
        _ => 0.0,
    }
}
/// The trumpet: where the mouth of it is, and which way that looks.
fn ear(c: &Cue, l: &Cargo, head: Vec3) -> (Vec3, Vec3) {
    let n = held(l);
    let away = Vec3::new(41.0 + 1.5 * c.sway(0.07, 0.0), 88.0 + 2.0 * c.sway(0.09, 0.3), -15.0);
    let to = c.eye.unwrap_or(Vec3::new(60.0 * c.sway(0.04, 0.7), 48.0, -120.0));
    // (it hears whoever has come in before anything else of it has seen them)
    let rest = (away, Vec3::new(0.1, -0.5, -1.0).lerp((to - away).normalize_or(Vec3::NEG_Z), 0.7).normalize_or(Vec3::NEG_Z));
    let chest = |side: f32, down: f32| (n + Vec3::new(side, -down, -l.half.z - 0.6), Vec3::new(-0.42, 0.10, 0.9).normalize());
    let by = |d: f32| { let way = Vec3::new(-0.80, 0.06, 0.60).normalize(); (head + Vec3::new(1.6, l.head[0] * 0.14, -l.head[1] * 0.42) - way * d, way) };
    let mix = |a: (Vec3, Vec3), b: (Vec3, Vec3), k: f32| (a.0.lerp(b.0, k), a.1.lerp(b.1, k).normalize_or(Vec3::NEG_Y));
    match c.beat.what {
        LISTEN => {
            let on = chest([2.4, -2.2][(c.beat.arg & 1) as usize], 9.0);
            let off = (on.0 - on.1 * 9.0 + Vec3::X * 7.0, on.1);
            let (a, b) = (mix(rest, off, c.from(0.0, 0.26)), mix(off, on, c.from(0.26, 0.40)));
            let there = if c.k < 0.26 { a } else { b };
            // it moves a little, and is still, and goes on listening
            let there = (there.0 + Vec3::new(0.9 * (c.from(0.52, 0.60) - 0.5), 1.4 * c.from(0.52, 0.60), 0.0) * c.from(0.26, 0.4), there.1);
            mix(there, rest, c.from(0.76, 1.0))
        }
        // (whoever is not there has nothing to say)
        _ if c.beat.arg & SOUL == 0 => rest,
        LIFT => mix(rest, by(11.0), c.from(0.2, 0.6)),
        SNIP | WAIT | LAST => by(if c.is(WAIT) { 11.0 - 4.0 * hump(c.k) } else { 11.0 } - 3.0 * c.voice),
        SHOW | SHEAR => mix(by(11.0), rest, c.from(0.0, 0.5)),
        _ => rest,
    }
}
/// How long the trumpet is, from the wrist; and how far down the blades it cuts.
const HORN: f32 = 11.0;
const CUTS: f32 = 11.6;
/// The shears: where they cut, which way they point, what they lie flat on, and how far open they are, 0..1.
fn shears(c: &Cue, l: &Cargo, head: Vec3) -> (Vec3, Vec3, Vec3, f32) {
    let n = held(l);
    let rest = (Vec3::new(-47.0 + 1.4 * c.sway(0.06, 0.4), 76.0 + 1.6 * c.sway(0.08, 0.1), -14.0), Vec3::new(0.05, -1.0, -0.12), Vec3::X, 0.22 + 0.16 * c.sway(0.17, 0.0));
    type Cut = (Vec3, Vec3, Vec3, f32);
    let mix = |a: Cut, b: Cut, k: f32| (a.0.lerp(b.0, k), a.1.lerp(b.1, k).normalize_or(Vec3::NEG_Y), a.2.lerp(b.2, k).normalize_or(Vec3::X), a.3 + (b.3 - a.3) * k);
    let way = Vec3::new(0.80, -0.06, 0.60).normalize();
    let at = |i: usize| n + strand(i) * 0.9 + Vec3::Y * drawn(c) * if c.way == 2 { 0.16 } else { 0.40 };
    let near = |i: usize, back: f32, open: f32| (at(i) - way * back, way, Vec3::Y, open);
    let one = |k: usize| (0..6).find(|i| turn_of(c, *i) == k).unwrap_or(5);
    let k = (c.beat.arg & 7) as usize;
    match c.beat.what {
        IDLE => {
            // every now and then it sees to the edge
            let x = (c.t / 17.0 + c.die(5)).fract();
            let on = ease(((x - 0.62) / 0.06).clamp(0.0, 1.0)) * (1.0 - ease(((x - 0.92) / 0.06).clamp(0.0, 1.0)));
            let s = STONED;
            let stroke = 2.0 * (c.t * 5.2).sin();
            mix(rest, (s + Vec3::new(0.0, 4.4, -3.4 + stroke * 0.4) + Vec3::Y * stroke * 0.3, Vec3::new(0.0, -0.82, 0.57), Vec3::X, 0.05), on)
        }
        LIFT => mix(rest, near(one(0), 9.0, 0.7), c.from(0.55, 1.0)),
        SNIP => {
            // up to it, round it, and it thinks about it; and then it is done
            let from = near(one(k), 9.0, 0.7);
            let on = near(one(k), 2.0 * c.voice * (1.0 - c.from(0.40, 0.50)), 1.0);
            let next = near(one((k + 1).min(5)), 9.0, 0.7);
            let bite = if c.k < 0.5 { 1.0 } else { 1.0 - c.from(0.52, 0.60) };
            let a = mix(from, on, c.from(0.0, 0.34));
            let b = mix((on.0, on.1, on.2, 0.0), next, c.from(0.74, 1.0));
            if c.k < 0.34 { a } else if c.k < 0.74 { (on.0, on.1, on.2, bite) } else { b }
        }
        WAIT => { let q = near(one(k), 9.0 + 1.5 * c.sway(0.3, 0.0), 0.7 + 0.3 * c.sway(0.55, 0.0)); (q.0, q.1, q.2, q.3 * (1.0 - 0.6 * c.voice)) }
        LAST => {
            let (from, on) = (near(5, 9.0, 0.7), near(5, 0.0, 1.0));
            // it is on it, and goes back a little, and is on it again
            let k = c.from(0.0, 0.26) - 0.35 * c.over(0.34, 0.42, 0.48, 0.58);
            let q = mix(from, on, k);
            let shut = 1.0 - c.from(0.64, 0.72);
            mix((q.0, q.1, q.2, if c.k > 0.6 { shut } else { q.3 }), rest, c.from(0.84, 1.0))
        }
        SHEAR => {
            let on = (n + Vec3::Y * drawn(c) * 0.4, way, Vec3::Y, 1.0 - c.from(0.40, 0.70));
            mix(mix(near(5, 9.0, 0.7), on, c.from(0.1, 0.36)), rest, c.from(0.78, 1.0))
        }
        TRIM => {
            // round under the chin, in little bites
            let bite = (0..3).map(|i| { let t = 0.42 + 0.13 * i as f32; c.over(t - 0.06, t, t + 0.01, t + 0.05) }).sum::<f32>();
            let to = (head + Vec3::new(-1.0, -1.6, 1.0), Vec3::new(0.92, 0.12, -0.36).normalize(), Vec3::new(-0.1, 1.0, 0.0), 0.9 * (1.0 - bite));
            mix(mix(rest, to, c.from(0.06, 0.34)), rest, c.from(0.80, 1.0))
        }
        _ => rest,
    }
}

/// Something drawn as a thread ten texels long, from there to there.
fn thread(j: &mut Joints, id: u8, drawn: Vec3, a: Vec3, b: Vec3) {
    let d = b - a;
    let l = d.length();
    j.slide(id, a - drawn).size(id, Vec3::new(1.0, (l / 10.0).max(0.01), 1.0));
    j.face(id, Quat::from_rotation_arc(Vec3::Y, d.normalize_or(Vec3::Y)), 1.0);
}

fn pose(c: &Cue, j: &mut Joints) {
    let l = c.load.unwrap_or(Cargo { has: 0, awake: false, ..Cargo::somebody() });
    let what = c.beat.what;
    let busy = !c.is(IDLE);
    // ---- it breathes
    let pant = c.sway(if busy { 0.30 } else { 0.11 }, 0.0);
    for (i, q) in LR.into_iter().enumerate() {
        j.size(LUNG[i], Vec3::new(1.0 - 0.05 * q * pant, 0.86 + 0.16 * q * pant, 1.0 - 0.05 * q * pant));
    }

    // ---- the back bends, and puts the hand where it is wanted
    let (at, turn) = crown_at(c, &l);
    let low = ((112.0 - at.y) / 44.0).clamp(0.0, 1.0);
    j.reach(BOW, at, Vec3::new(-0.42 * low, 0.35 + 0.65 * low, 1.0 - 0.9 * low));
    j.face(CROWN, turn, 1.0);
    let wide = ((l.head[1] - 10.8) * 0.5).clamp(-1.0, 2.5) * 3.6;
    for (i, (a, ..)) in SEVEN.into_iter().enumerate() {
        let axis = Vec3::NEG_Y.cross(out(a));
        let s = spread(c, i);
        j.turn(FINGER[i], axis, 62.0 * s + wide * (1.0 - s));
        j.turn(TIP[i], axis, 34.0 * s - 10.0 * hump(s.min(1.0)));
    }
    if what == HAIR {
        // one of them stays. Across the forehead with it, and what has fallen there goes behind the ear
        let i = (c.beat.arg & 1) as usize;
        let q = if i == 0 { -1.0 } else { 1.0 };
        let [h, w] = [l.head[0], l.head[1] * 0.5];
        let k = c.from(0.40, 0.76);
        let path = [Vec3::new(-0.2 * q * w, 0.86 * h, -w - 1.0), Vec3::new(q * (w + 0.4), 0.80 * h, -w * 0.8), Vec3::new(q * (w + 1.6), 0.50 * h, w * 0.5)];
        let (a, b) = (path[0].lerp(path[1], k), path[1].lerp(path[2], k));
        let to = BELT + a.lerp(b, k);
        let on = c.over(0.12, 0.38, 0.80, 0.94);
        let (root, knuckle, pad) = (j.pivot(FINGER[i]), j.pivot(TIP[i]), j.pivot(PAD[i]));
        let bent = (knuckle - (root + pad) * 0.5).normalize_or(Vec3::Y);
        j.reach([FINGER[i], TIP[i], PAD[i]], pad.lerp(to, on), bent.lerp(Vec3::new(q * 0.5, 0.9, -0.9), on));
    }

    // ---- the rams, wherever that has taken what they pull at
    for (i, r) in RAM.into_iter().enumerate() {
        let a = if i == 2 { j.point(BOW[0], FOOTED[2]) } else { FOOTED[i].into() };
        let b = j.point(if i == 2 { BOW[1] } else { BOW[0] }, STRAPPED[i]);
        j.ram(r[0], r[1], (Vec3::from(STRAPPED[i]) - Vec3::from(FOOTED[i])).normalize(), a, b);
    }
    // ---- and what it is hung on: two ropes, and the drum that lets them out
    let mut long = 0.0;
    for i in 0..2 {
        let (a, b) = (Vec3::from(ROPED[i]), j.point(BOW[0], TIED[i]));
        let (was, d) = (a - Vec3::from(TIED[i]), a - b);
        j.slide(ROPE[i], b - Vec3::from(TIED[i])).size(ROPE[i], Vec3::new(1.0, d.length() / was.length(), 1.0));
        j.face(ROPE[i], Quat::from_rotation_arc(Vec3::Y, d.normalize_or(Vec3::Y)), 1.0);
        long += d.length() * 0.5;
    }
    j.turn(DRUM, Vec3::X, long / 2.9 * 57.3);

    // ---- the ring and the wheel
    let n = ring(c, &l);
    j.slide(BOOM, Vec3::Z * (n.z - NECK.z));
    j.slide(COLLAR, Vec3::Y * (n.y - NECK.y));
    j.size(GILLS, Vec3::new(1.0, ((n.y - NECK.y + 7.6) / 7.6).max(0.3), 1.0));
    let shut = match what { IDLE => 0.0, TAKE => c.from(0.40, 0.50), LET => 1.0 - c.from(0.51, 0.56), _ if c.beat.arg & GONE != 0 => 0.0, _ => 1.0 };
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(GRIP[i], Vec3::Y, q * (-48.0 * (1.0 - shut) - 1.5 * c.sway(0.4, i as f32 * 0.5) * (1.0 - shut)));
    }
    let round = match what { IDLE | TAKE => 0.0, LOOK if c.beat.arg & HAS == 0 => 0.0, KEYS => c.from(0.0, 0.42), LET => 1.0 - c.from(0.0, 0.14), _ if c.beat.arg & GONE != 0 => 0.0, _ => 1.0 };
    let mut went = 0.0;
    let mut keys = [1.0f32; 6];
    match what {
        IDLE | TAKE => keys = [0.0; 6],
        LOOK if c.beat.arg & HAS == 0 => keys = [0.0; 6],
        KEYS => keys = std::array::from_fn(|i| { let t = 0.46 + 0.08 * i as f32; c.from(t, t + 0.09) }),
        LET => keys = [1.0 - c.from(0.0, 0.05); 6],
        QUARTER => {
            // by a tooth, and a tooth, and a tooth; the keys come out, and it goes back for more
            let x = ((c.k - 0.06) / 0.52).clamp(0.0, 1.0) * 6.0;
            let on = (x.floor() + ease((x.fract() * 1.7).min(1.0))) / 6.0;
            let over = if c.beat.arg & 8 != 0 { 14.0 * (c.from(0.50, 0.56) - c.from(0.60, 0.68)) } else { 0.0 };
            went = 90.0 * on.min(1.0) + over;
            went *= 1.0 - c.from(0.76, 0.93);
            keys = [1.0 - c.over(0.69, 0.75, 0.94, 0.99); 6];
        }
        _ => {}
    }
    for (i, q) in LR.into_iter().enumerate() {
        let open = 1.0 - round;
        j.slide(GUIDE[i], Vec3::X * q * (9.0 * open + 0.3 * open * c.sway(0.3, i as f32 * 0.5)));
        j.turn(HALF[i], Vec3::Y, -went);
        for n3 in 0..3 {
            let k = keys[i * 3 + n3];
            j.slide(KEY[i * 3 + n3], out(q * [30.0, 90.0, 150.0][n3]) * (1.0 - k) * 2.6);
        }
    }
    j.turn(PINION, Vec3::Y, went * 3.1 + 4.0 * c.sway(0.2, 0.0));

    // ---- the two arms
    let head = j.at(CROWN).transform_point3(WRIST - Vec3::Y * (DROP + over(&l)));
    let (m, way) = ear(c, &l, head);
    j.reach(EAR, m - way * HORN, Vec3::new(0.5, 1.0, -0.1));
    j.face(EAR[2], both(Vec3::NEG_Y, Vec3::NEG_Z, way, Vec3::new(0.0, 1.0, 0.2)), 1.0);
    let (m, way, flat, open) = shears(c, &l, head);
    j.reach(SHEARS, m - way * CUTS, Vec3::new(-0.5, 1.0, -0.1));
    j.face(SHEARS[2], both(Vec3::NEG_Y, Vec3::Z, way, flat), 1.0);
    for (i, q) in LR.into_iter().enumerate() {
        j.turn(BLADE[i], Vec3::Z, -q * 25.0 * open.max(0.0));
    }
    j.turn(STONE, Vec3::X, c.t * if busy { 40.0 } else { 420.0 });
    // what it hears
    let hears = 0.8 * c.voice + match what { QUARTER => 0.7 * hump(((c.k - 0.06) / 0.52 * 6.0).fract()) * c.over(0.05, 0.1, 0.55, 0.6), LISTEN => c.over(0.36, 0.42, 0.74, 0.8) * (0.35 + 0.25 * c.sway(1.2, 0.0).max(0.0).powi(6)), _ => 0.04 + 0.03 * c.sway(0.6, 0.0) };
    j.turn(NEEDLE, Vec3::new(-0.24, 0.1, -1.0).normalize(), -58.0 + 104.0 * hears.min(1.0));

    out_of_them(c, j, &l, n, head);
}

/// What there is between the head and the shoulders. It is drawn all in one place, and here it is let out.
fn out_of_them(c: &Cue, j: &mut Joints, l: &Cargo, n: Vec3, head: Vec3) {
    let what = c.beat.what;
    let with_it = Quat::from_mat3a(&j.at(CROWN).matrix3).normalize();
    // so many bones stay on the head, the others go back in; and the whole of the neck if that is wanted
    let whole = c.way == 2;
    let keeps = if whole { 8 } else { 3 };
    let bare = !whole && c.beat.arg & KEPT == 0;
    let out_now = matches!(what, LIFT | SNIP | WAIT | LAST | SHEAR | SHOW | TRIM | LAY) || what == LET && c.beat.arg & HAS != 0;
    // (where they are when nobody can see them: in the bucket, until somebody new comes)
    let inside = held(l) - Vec3::Y * 2.0;
    let hidden = match what {
        IDLE | LET | BACK | HAIR | LAY => BUCKET,
        TAKE => BUCKET.lerp(inside, c.from(0.0, 1.0)),
        TRIM => inside.lerp(BUCKET, c.from(0.0, 1.0)),
        _ => inside,
    };
    let swings = |i: f32| Vec3::new(c.sway(0.61, i * 0.07), 0.0, c.sway(0.53, 0.3 + i * 0.06)) * match what { SHOW => 0.9, LAY | TRIM | LET => 0.7, _ => 0.15 };
    let cup = |y: f32| if what == LAY { ((y - 27.5) / 2.0).clamp(0.0, 1.0) } else { 1.0 };
    for (i, id) in BONE.into_iter().enumerate() {
        let down = 2.2 + 3.4 * i as f32;
        let mut p = head - Vec3::Y * down + swings(i as f32) * (down * 0.10);
        let clear = |y: f32| ((y - n.y + 1.6) / 1.8).clamp(0.0, 1.0);
        let off = match what { LAST => c.from(0.72, 0.92).powi(2), SHEAR => c.from(0.52, 0.78).powi(2), LIFT | SNIP | WAIT => 0.0, _ => 1.0 };
        let mut big = 1.0;
        if off < 1.0 || i >= keeps {
            // faster and faster, back to where it came from
            if i >= keeps { p.y -= off * (p.y - n.y + 4.0).max(0.0) }
            big = if off >= 1.0 { 0.0 } else { clear(p.y) };
            p = inside.lerp(p, big.min(0.5) * 2.0);
        } else if what == TRIM && !whole {
            // one after another into the bucket, from the last to the first
            let t = (c.k - 0.42 - 0.13 * (keeps - 1 - i) as f32) * c.beat.secs;
            p.y -= 156.0 * t.max(0.0).powi(2);
            if p.y < BUCKET.y + 1.0 { (p.y, big) = (BUCKET.y, 0.0) }
        } else if bare && matches!(what, LAY | LET) {
            big = 0.0;
        }
        big *= cup(p.y);
        if what == LAY { p.y = p.y.max(26.0) }
        if what == LAY && bare {
            (p, big) = (head.lerp(BUCKET, c.from(0.0, 0.7)), 0.0);
        } else if !out_now || big <= 0.0 && !matches!(what, TRIM | LAY) || what == TRIM && i >= keeps {
            (p, big) = (hidden, 0.0);
        }
        j.slide(id, p - NECK).size(id, Vec3::splat(big.max(0.01)));
        let lean = Quat::from_rotation_z(0.10 * swings(i as f32).x) * Quat::from_rotation_x(0.10 * swings(i as f32).z);
        j.face(id, lean * with_it.slerp(Quat::IDENTITY, i as f32 / 8.0), 1.0);
    }
    for i in 0..6 {
        let o = NECK + strand(i);
        let (a, b) = (n + strand(i), head + with_it * strand(i));
        let k = apart(c, i);
        // where it is cut: at half its length, or right down in the neck
        let mid = a.lerp(b, if whole { 0.14 } else { 0.40 + 0.06 * c.die(60 + i as i64) });
        let jerk = (c.since() * 24.0 + i as f32).sin() * (1.0 - k) * k * 3.0;
        // ---- what is left in the shoulders falls over, and slips back in before they are handed on
        let lies = a + strand(i).normalize_or(Vec3::new(0.3, 0.0, -0.9)) * 2.6 + Vec3::Y * (1.4 + jerk);
        let left = match what { LIFT => c.from(0.05, 0.12), SNIP | WAIT | LAST | SHEAR => 1.0, _ if c.beat.arg & GONE != 0 => 0.0, SHOW | TRIM | LAY | HAIR => 1.0, LET => 1.0 - c.from(0.02, 0.22), _ => 0.0 };
        let at = match what { LET => a.lerp(BUCKET, c.from(0.24, 0.95)), _ if left > 0.0 => a, _ => hidden };
        thread(j, LOW[i], o, at, at + (mid.lerp(lies, k) - a) * left + Vec3::Y * 0.02);
        // ---- and what is left of it on the head hangs
        let hang = if whole { 0.86 * far(c) * (0.72 + 0.28 * c.die(70 + i as i64)) } else { 3.0 + 3.5 * c.die(70 + i as i64) + if i == 5 { 5.0 } else { 0.0 } };
        let mut hangs = b - Vec3::Y * hang + swings(i as f32 * 1.7) * hang * 0.22 + with_it * strand(i) * 0.5;
        hangs.y = hangs.y.max(if what == LAY { 27.0 } else { 0.0 });
        let t = 0.42 + 0.13 * (i / 2) as f32;
        let left = match what { LIFT => c.from(0.05, 0.12), TRIM if !whole => 1.0 - c.from(t, t + 0.05), LAY | LET if bare => 0.0, _ if out_now => 1.0, _ => 0.0 };
        let at = match what { LAY if bare => b.lerp(BUCKET, c.from(0.0, 0.7)), HAIR => BELT.lerp(BUCKET, c.from(0.0, 1.0)), LET if bare => BUCKET, _ if out_now => b, _ => hidden };
        thread(j, HIGH[i], o, at, at + (mid.lerp(hangs, k) - b) * left - Vec3::Y * 0.02);
    }
}

fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load?;
    match hand {
        0 => {
            if c.beat.arg & GONE != 0 || c.is(LET) && c.done() {
                return None;
            }
            // whatever is still tied to it jumps when it is cut
            let t = match c.beat.what { SNIP => c.k - 0.60, LAST => c.k - 0.72, SHEAR => c.k - 0.42, _ => -1.0 } * c.beat.secs;
            let jump = if t > 0.0 { (-4.5 * t).exp() * (t * 27.0).sin() * if c.is(LAST) { 0.13 } else { 0.07 } } else { 0.0 };
            let at = place(whom(c, &l), Quat::from_rotation_z(jump) * Quat::from_rotation_x(jump * 0.7));
            let mut h = Held::hung();
            let swing = match c.beat.what {
                TAKE => 15.0 * c.over(0.60, 0.72, 0.74, 0.88) - 7.0 * c.over(0.86, 0.93, 0.94, 1.0),
                LET => -11.0 * c.over(0.08, 0.2, 0.26, 0.42) + 5.0 * c.over(0.40, 0.48, 0.5, 0.6),
                _ => 0.0,
            };
            h.sway = [swing, 0.0];
            h.shake = match c.beat.what { QUARTER => 0.30 * c.over(0.06, 0.10, 0.56, 0.62), LIFT => 0.3 * (1.0 - c.k), _ => 0.0 };
            // their hands go up to it, as anybody's would; and when the second quarter has gone round they come down again by themselves
            if l.awake && l.fear > 0.25 {
                for (i, s) in [Seat::ArmL, Seat::ArmR].into_iter().enumerate().filter(|x| l.has(x.1)) {
                    let late = 0.16 * i as f32;
                    let up = match c.beat.what {
                        KEYS => c.from(0.30 + late, 0.62 + late),
                        LOOK if c.beat.arg & HAS != 0 => 1.0,
                        QUARTER if c.beat.arg & 4 != 0 => 1.0 - c.from(0.60 + late, 0.72 + late),
                        LISTEN if c.beat.arg & 4 != 0 => 0.0,
                        LOWER | QUARTER | LISTEN => 1.0,
                        _ => 0.0,
                    };
                    if up > 0.0 {
                        let q = s.side();
                        let hang = l.socket(s) + Vec3::new(q * 0.12, -1.0, -0.06).normalize() * l.arm * 0.965;
                        let ring = Vec3::new(q * (l.shoulder[0] * 0.55 + 4.6), -2.6 + 0.5 * c.sway(1.3, 0.3 * i as f32), -6.8);
                        h.at[i] = Some(hang.lerp(ring, up) + Vec3::new(q * 4.0, 0.0, -5.0) * hump(up));
                    }
                }
            }
            Some(Grip { at, held: h })
        }
        1 if c.has(1) => {
            if c.is(HAIR) || c.is(LAY) && c.k >= 0.80 {
                return Some(Grip::new(place(BELT, Quat::IDENTITY)));
            }
            let m = j.at(CROWN);
            Some(Grip::new(place(m.transform_point3(WRIST - Vec3::Y * (DROP + over(&l))), Quat::from_mat3a(&m.matrix3).normalize())))
        }
        _ => None,
    }
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let palm = j.point(CROWN, [0.0, WRIST.y - DROP - 1.0, WRIST.z]);
    out.push(Fx { what: Stuff::Glow, at: palm, way: Vec3::X * 80.0, much: 0.5, hue: 0xFFE8C8 });
    let tip = j.point(SHEARS[2], [-32.0, 94.0 - CUTS, -14.0]);
    let Some(l) = c.load else {
        // (when nobody is there it sharpens them)
        if tip.distance(STONED + Vec3::new(0.0, 4.4, -3.4)) < 3.0 {
            out.push(Fx { what: Stuff::Sparks, at: tip, way: Vec3::new(-3.0, 9.0, -26.0), much: 0.35 + 0.25 * (c.t * 10.4).sin(), hue: 0xFFD080 });
        }
        return;
    };
    let n = ring(c, &l);
    match c.beat.what {
        TAKE if c.k > 0.50 && c.k < 0.62 => out.push(Fx { what: Stuff::Steam, at: Vec3::new(15.0, 62.0, 10.0), way: Vec3::new(14.0, 8.0, -14.0), much: 0.8 * (1.0 - (c.k - 0.5) / 0.12), hue: 0xE0E0E0 }),
        QUARTER if (0.06..0.60).contains(&c.k) => out.push(Fx { what: Stuff::Sparks, at: n + Vec3::new(0.0, 0.4, 8.6), way: Vec3::new(10.0, 12.0, 16.0), much: 0.16, hue: 0xFFC060 }),
        LIFT => {
            // it is colder outside
            out.push(Fx { what: Stuff::Steam, at: n + Vec3::Y, way: Vec3::new(3.0, 22.0, -6.0), much: 0.55 * (1.0 - 0.6 * c.k), hue: 0xD8DCE4 });
            out.push(Fx { what: Stuff::Glow, at: n + Vec3::Y * 4.0, way: Vec3::X * 60.0, much: 0.35, hue: 0xFF7050 });
        }
        SNIP | LAST | SHEAR => {
            let at = match c.beat.what { SNIP => 0.60, LAST => 0.72, _ => 0.42 };
            let t = (c.k - at) * c.beat.secs;
            if (0.0..0.34).contains(&t) {
                let k = 1.0 - t / 0.34;
                let hue = if c.is(LAST) { 0xFFB8A0 } else { 0x9AD0FF };
                out.push(Fx { what: Stuff::Arc, at: tip, way: j.pivot(HIGH[5]) - tip, much: k, hue });
                out.push(Fx { what: Stuff::Sparks, at: tip, way: Vec3::new(-8.0, 6.0, -14.0), much: 0.3 * k, hue: 0xFFE0B0 });
                out.push(Fx { what: Stuff::Glow, at: tip, way: Vec3::X * 90.0, much: if c.is(LAST) { 1.3 } else { 0.7 } * k, hue });
            }
        }
        _ => {}
    }
    if !l.has(Seat::Head) && c.beat.arg & GONE == 0 && !(c.is(LET) && c.done()) {
        out.push(Fx { what: Stuff::Drip, at: n + Vec3::new(1.4, 0.0, -2.0), way: Vec3::NEG_Y * 34.0, much: 0.3, hue: 0x1A1210 });
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        TAKE => &[Heard(0.04, "hydraulic", 0.6), Heard(0.42, "clamp", 0.7), Heard(0.60, "hydraulic", 0.5)],
        KEYS => &[Heard(0.02, "servo", 0.4), Heard(0.40, "clamp", 0.5), Heard(0.52, "click", 0.4), Heard(0.66, "click", 0.4), Heard(0.82, "click", 0.4)],
        LOOK => &[Heard(0.04, "servo", 0.3), Heard(0.50, "aperture", 0.4)],
        LOWER => &[Heard(0.05, "servo", 0.4), Heard(0.58, "tick", 0.3), Heard(0.70, "tick", 0.3), Heard(0.84, "tick", 0.3)],
        QUARTER => &[Heard(0.06, "ratchet", 0.7), Heard(0.20, "strain", 0.35), Heard(0.58, "clash", 0.4), Heard(0.78, "ratchet", 0.3)],
        LISTEN => &[Heard(0.40, "tick", 0.2), Heard(0.62, "pulse", 0.4)],
        LIFT => &[Heard(0.05, "unscrew", 0.6), Heard(0.12, "wet_pull", 0.6), Heard(0.30, "vertebra", 0.5), Heard(0.48, "vertebra", 0.5), Heard(0.66, "vertebra", 0.5), Heard(0.84, "vertebra", 0.5)],
        SNIP => &[Heard(0.05, "servo", 0.25), Heard(0.58, "snip", 0.8), Heard(0.60, "arc_snap", 0.35)],
        SHEAR => &[Heard(0.40, "snip", 0.9), Heard(0.50, "snip", 0.8), Heard(0.60, "arc_snap", 0.5)],
        WAIT => &[Heard(0.30, "snip", 0.15)],
        LAST => &[Heard(0.28, "tick", 0.3), Heard(0.70, "snip", 1.0), Heard(0.72, "arc_snap", 0.7), Heard(0.90, "vertebra", 0.5)],
        SHOW => &[Heard(0.03, "servo", 0.4), Heard(0.40, "servo", 0.2)],
        TRIM => &[Heard(0.42, "snip", 0.5), Heard(0.55, "snip", 0.5), Heard(0.68, "snip", 0.5), Heard(0.72, "rattle", 0.4), Heard(0.92, "rattle", 0.5)],
        LAY => &[Heard(0.04, "servo", 0.4), Heard(0.80, "drop_in", 0.5)],
        HAIR => &[Heard(0.05, "tick", 0.25), Heard(0.45, "cloth", 0.3)],
        LET => &[Heard(0.04, "hydraulic", 0.5), Heard(0.50, "hook_on", 0.5), Heard(0.54, "clamp", 0.6)],
        BACK => &[Heard(0.03, "servo", 0.4)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::CROWN_LIFT,
    draw: frame,
    calls: "the crown",
    says: "Seven fingers, a wheel with six keys, and a pair of shears. It takes off the head, with whoever is in it, and shows them what is left.",
    ways: &[
        Way { calls: "lift it off", says: "The head comes off, and stays on. The rest goes back on the hook.", plan: lift_it },
        Way { calls: "slowly", says: "The same, and it listens longer, and lets them finish what they were saying.", plan: slowly },
        Way { calls: "the head and the neck", says: "It takes the neck along, down to the last bone. There is somebody who asks for them like that.", plan: with_neck },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("engine_breath", 0.3)),
    places: 0,
    ports: &[Port { at: [0.0, 90.0, -44.0], way: [0.0, 0.0, 1.0] }, Port { at: [-34.0, 28.0, -44.0], way: [-1.0, 0.0, 0.0] }, Port { at: [0.0, 90.0, -44.0], way: [0.0, 0.0, -1.0] }],
    solid: &[[-49.0, 0.0, -24.0, 49.0, 4.4, 46.0], [-31.0, 0.0, 6.0, 31.0, 112.0, 46.0], [-50.0, 0.0, -15.0, -34.0, 90.0, 46.0], [34.0, 0.0, -15.0, 50.0, 90.0, 46.0]],
}];
