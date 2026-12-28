//! Where what comes by on the belt is looked at once, and put where it belongs.
//!
//! Over the belt lies a spine, and from the spine hang three rib cages, and out of each of them comes a hand on three arms as thin as a spider's. They never
//! stand still. They take a head, or an arm, off the belt as it goes by, and the belt does not stop for that; they turn it over, they hold it up to the glass
//! that another has in its palm, they give it on, or throw it, and drop it into one of three mouths behind them. None of the mouths is like the others,
//! and each has its own way of saying thank you.
//!
//! A trunk is the one thing for which it takes two of them. They have it by the shoulders and by the hips, as one carries somebody who has fainted, and roll it
//! between their fingers, and look in at the neck; and then it goes along from hand to hand.
//!
//! There are six hands. The other three one does not see at first. They lie along the edge of the belt, where anybody who stands there would put
//! theirs, and drum with their fingers. They touch whatever comes by, only touch it, and by then it is decided. When a head will not stop talking, it is
//! one of those that is laid over its mouth.
//!
//! If one stands in front of one of them for a while it stops drumming, and turns over, and lies there open.

use super::shapes::{Skin, IVORY, OILED, RUB};
use crate::color::Rgb;
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look, Motion};
use crate::world::rig::*;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{PI, TAU};

// ---- the beats
const RIDE: u8 = 1;
const TAKE: u8 = 2;
const TURN: u8 = 3;
const LOOK: u8 = 4;
const HUSH: u8 = 5;
const PASS: u8 = 6;
const TOSS: u8 = 7;
const WAVER: u8 = 8;
const DROP: u8 = 9;
const WIPE: u8 = 10;

// ---- the joints. A picker: what turns in the rib cage and what hangs from that, three times; the plate those carry; the hand; and its fingers, in two pieces
const UPPER: [[u8; 3]; 3] = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
const ROD: [[u8; 3]; 3] = [[10, 11, 12], [13, 14, 15], [16, 17, 18]];
const PLATE: [u8; 3] = [19, 20, 21];
const HAND: [u8; 3] = [22, 23, 24];
const FINGER: [[[u8; 2]; 4]; 3] = [[[30, 31], [32, 33], [34, 35], [36, 37]], [[40, 41], [42, 43], [44, 45], [46, 47]], [[50, 51], [52, 53], [54, 55], [56, 57]]];
/// The ones at the edge: shoulder, elbow, wrist; a thumb and three fingers, in two pieces.
const ARM: [[u8; 3]; 3] = [[60, 61, 62], [63, 64, 65], [66, 67, 68]];
const TIP: [[[u8; 2]; 4]; 3] = [[[70, 71], [72, 73], [74, 75], [76, 77]], [[80, 81], [82, 83], [84, 85], [86, 87]], [[90, 91], [92, 93], [94, 95], [96, 97]]];
const BELT: u8 = 100;
const ROLL: [u8; 2] = [101, 102];
/// The mouths: two lids and a cushion; a tongue and the end of it; an upper and a lower jaw.
const LID: [u8; 2] = [103, 104];
const CUSHION: u8 = 105;
const TONGUE: [u8; 2] = [106, 107];
const JAW: [u8; 2] = [108, 109];
const COUNT: [u8; 3] = [110, 111, 112];
const LOST: u8 = 113;

/// Where the three of them hang, and the mouths behind them.
const AT: [f32; 3] = [-48.0, 8.0, 64.0];
const HIGH: f32 = 94.0;
const BACK: f32 = 10.0;
/// As high as a wrist goes: over that the arms are folded up as far as they will go, and their elbows fly about.
const TOP: f32 = 67.5;
/// The upper length of an arm and the lower; how far out they begin, and end.
const LONG: [f32; 2] = [26.0, 44.0];
const WIDE: [f32; 2] = [8.0, 3.2];
/// How they stand as they are drawn: so much upward, degrees; and where that puts the plate.
const DRAWN: f32 = -10.0;
const PITCH: f32 = 6.0;
const LAMPS: [f32; 3] = [-76.0, -20.0, 36.0];
const LOST_AT: Vec3 = Vec3::new(20.0, 26.4, 0.0);
/// How far in front of its picker each of the hands at the edge has its place, and where it lies.
const EDGE: [f32; 3] = [-15.0, 34.6, -21.0];

/// Which way each of the three arms goes: one back, and two to the front.
fn spoke(n: usize) -> Vec3 {
    let (s, c) = (90.0 + 120.0 * n as f32).to_radians().sin_cos();
    Vec3::new(c, 0.0, s)
}
fn base(i: usize) -> Vec3 {
    Vec3::new(AT[i], HIGH, BACK)
}
/// Where the plate is, as it is drawn.
fn plate(i: usize) -> Vec3 {
    let a = DRAWN.to_radians();
    let out = WIDE[0] + LONG[0] * a.cos() - WIDE[1];
    base(i) - Vec3::Y * ((LONG[1] * LONG[1] - out * out).sqrt() + LONG[0] * a.sin())
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    let brass = if s.tier == 0 { ("rust_plate", W) } else { ("brass", OILED) };
    // ---- the belt: slats that lap, as the scales of a tail do; what they run on, and what stands under it
    m.joint(BELT, [0.0, 26.0, 0.0], |m| {
        for i in 0..33 {
            let x = -99.0 + i as f32 * PITCH;
            let c = k.coat.scale(0.92 - 0.16 * s.h(500 + i as i64 % 4));
            flat(m, [Vec3::new(x, 25.2, 13.6), Vec3::new(x, 25.2, -13.6), Vec3::new(x + 6.6, 26.2, -13.6), Vec3::new(x + 6.6, 26.2, 13.6)], k.plate, c);
            flat(m, [Vec3::new(x + 6.6, 26.2, 13.6), Vec3::new(x + 6.6, 26.2, -13.6), Vec3::new(x + 6.6, 24.6, -13.6), Vec3::new(x + 6.6, 24.6, 13.6)], "steel_dark", W);
        }
    });
    m.b(0.0, 21.6, 0.0, 190.0, 2.4, 26.0, "steel_dark");
    for (i, q) in LR.into_iter().enumerate() {
        m.joint(ROLL[i], [q * 94.0, 21.4, 0.0], |m| {
            m.horn(&[[q * 94.0, 21.4, -14.4], [q * 94.0, 21.4, 14.4]], &[4.2], 9, "rubber", RUB);
            m.taper([q * 94.0, 21.4, -14.8], [q * 94.0 + 3.4, 21.4, -14.8], [1.2, 0.8], [1.0, 0.8], 0.0, brass.0, brass.1);
        });
        // the edges of it. The one in front has been worn round by what lies on it
        let z = q * 16.6;
        m.horn(&[[-98.0, 27.6, z], [98.0, 27.6, z]], &[2.3], 7, if q < 0.0 { "strips" } else { k.joint }, if q < 0.0 { hx(0xC8A888) } else { W });
        m.b(0.0, 19.0, q * 16.4, 194.0, 7.4, 2.0, k.plate);
        for i in 0..7 {
            let x = -84.0 + i as f32 * 28.0;
            m.round([x, 22.6, q * 17.2], [x, 22.6, q * 18.4], 2.0, 1.6, 7, brass.0, brass.1);
        }
    }
    for x in [-82.0f32, -30.0, 26.0, 80.0] {
        for q in LR {
            m.horn(&[[x, 20.0, q * 14.0], [x + 3.0, 11.0, q * 20.0], [x, 0.0, q * 15.0]], &[2.6, 2.0, 1.2], 6, k.bone, k.tint);
            m.round([x + 3.0, 11.0, q * 18.0], [x + 3.0, 11.0, q * 22.0], 2.3, 2.0, 7, k.joint, W);
        }
    }
    // ---- what it all hangs from: an arch at each end, and a spine between them
    for q in LR {
        let x = q * 91.0;
        m.horn(&[[x, 0.0, -34.0], [x, 24.0, -37.0], [x, 60.0, -36.0], [x, 90.0, -26.0], [x, 106.0, -8.0], [x, 109.0, 12.0], [x, 103.0, 28.0], [x, 76.0, 37.0], [x, 36.0, 38.0], [x, 0.0, 36.0]], &[4.6, 3.4, 3.0, 3.0, 3.2, 4.6, 3.4, 3.0, 3.4, 4.6], 7, k.bone, k.tint);
        for z in [-34.0f32, 36.0] {
            m.taper([x, 0.0, z], [x, 9.0, z * 1.02], [12.0, 11.0], [8.6, 8.0], 0.0, k.plate, k.coat);
        }
        for (i, [y0, z0, y1, z1]) in [[14.0, -39.0, 40.0, -40.2], [37.0, -40.4, 63.0, -39.0], [60.0, -39.4, 86.0, -31.0], [83.0, -32.0, 103.0, -14.0], [98.0, 32.0, 72.0, 40.6], [75.0, 40.4, 44.0, 41.6]].into_iter().enumerate() {
            m.taper([x, y0, z0], [x, y1, z1], [7.4, 2.4], [6.0, 1.6], 0.0, k.plate, k.coat.scale(1.0 - 0.07 * (i % 2) as f32));
        }
        m.gut(&[[x, 6.0, 40.0], [x * 1.03, 40.0, 41.0], [x * 1.02, 80.0, 38.0], [x * 0.98, 104.0, 24.0], [x * 0.8, 111.0, 14.0]], 1.8, k.hose, hx(0x70727C));
    }
    m.spine([-90.0, 105.0, BACK], [90.0, 105.0, BACK], 17, 6.0, [0.0, 1.0, 0.0], 1.4, k.bone, k.tint);
    // ---- three rib cages, and in each of them what drives three arms
    for i in 0..3 {
        let b = base(i);
        m.lathe([b.x, b.y, b.z], [0.0, 1.0, 0.0], &[[0.0, -5.0], [4.4, -4.4], [6.4, -1.0], [7.0, 3.0], [4.4, 8.0], [3.6, 12.0]], 9, k.plate, k.coat);
        m.lathe([b.x, b.y, b.z], [0.0, 1.0, 0.0], &[[7.4, 0.6], [7.4, 2.2]], 9, brass.0, brass.1);
        for j in 0..4 {
            let y = [108.0, 104.0, 99.6, 95.0][j];
            m.rib([b.x, y, b.z + 12.0], [13.0, 16.0, 16.6, 13.6][j], [24.0, 27.0, 28.0, 25.0][j], [4.0, 6.0, 7.0, 8.0][j], 1.7, [30.0, 34.0, 44.0, 64.0][j], k.bone, k.tint.scale(1.04 - 0.05 * j as f32));
        }
        m.taper([b.x, 101.0, b.z + 12.6], [b.x, 88.0, b.z + 13.6], [5.0, 3.4], [3.0, 2.4], 0.0, k.bone, k.tint);
        for n in 0..3 {
            let o = b + spoke(n) * WIDE[0];
            let w = Vec3::Y.cross(spoke(n));
            m.horn(&[(o - w * 3.4).into(), (o - w * 2.2).into()], &[3.0], 7, k.joint, W);
            m.horn(&[(o + w * 2.2).into(), (o + w * 3.4).into()], &[3.0], 7, k.joint, W);
        }
        spider(m, i, &k, brass);
        edge(m, i, &k, brass);
    }
    // ---- the mouths, what stands between them, and what keeps count
    lids(m, &k);
    tongue(m, &k);
    jaws(m, &k, brass);
    for x in [-78.0f32, -20.0, 36.0, 93.0] {
        m.horn(&[[x, 0.0, 38.0], [x, 20.0, 39.6], [x, 46.0, 38.4], [x, 68.0, 37.0]], &[4.0, 2.6, 2.4, 3.4], 6, k.bone, k.tint.scale(0.95));
    }
    m.horn(&[[-90.0, 68.0, 37.0], [-60.0, 70.0, 37.6], [0.0, 67.0, 37.0], [50.0, 70.0, 37.6], [92.0, 68.0, 37.0]], &[3.0, 2.2, 2.4, 2.2, 3.0], 6, k.bone, k.tint);
    // (the wall was there first; three holes have been broken in it)
    let brick = |i: i64| hx(0xE8D8CC).scale(0.80 + 0.24 * s.h(530 + i));
    for i in 0..8 {
        m.t(-81.4 + i as f32 * 23.2, 0.0, 40.0, 23.2, 18.0, 4.6, "soot_brick", brick(i));
        m.t(-81.4 + i as f32 * 23.2, 61.0, 40.0, 23.2, 6.6, 4.6, "soot_brick", brick(i + 10));
    }
    for (x0, x1) in [(-93.0f32, -70.0f32), (-26.0, -16.0), (32.0, 41.0), (87.0, 93.0)] {
        for j in 0..2 {
            m.t((x0 + x1) * 0.5, 18.0 + j as f32 * 21.5, 40.0, x1 - x0, 21.5, 4.6, "soot_brick", brick(20 + j + x0 as i64));
        }
    }
    m.b(0.0, 17.4, 37.4, 188.0, 1.4, 2.0, k.joint);
    // (and behind each of them a throat)
    for (i, x) in AT.into_iter().enumerate() {
        let [rx, ry, y] = [[21.0, 18.0, 43.0], [23.0, 17.6, 39.0], [24.0, 21.0, 39.0]][i];
        let at = |n: usize, k: f32, z: f32| { let (s, c) = ((n as f32 + 0.5) / 10.0 * TAU).sin_cos(); Vec3::new(x + (s * rx * 1.12).clamp(-rx, rx) * k, y + (c * ry * 1.12).clamp(-ry, ry) * k, z) };
        for n in 0..10 {
            flat(m, [at(n, 1.0, 36.0), at(n, 0.92, 43.4), at(n + 1, 0.92, 43.4), at(n + 1, 1.0, 36.0)], ["leather", "leather", "cast_black"][i], [hx(0x7A3C3C), hx(0x7A3434), W][i].scale(0.7 + 0.1 * (n % 2) as f32));
        }
        // (and at the end of that something hangs down, so that one does not see where it goes)
        for n in 0..6 {
            let (w, a) = (rx * 1.76 / 6.0, x - rx * 0.88 + rx * 1.76 / 6.0 * n as f32);
            m.film([[a + w * 1.04, y + ry * 0.92, 43.8 + 0.4 * (n % 2) as f32], [a + w * 0.98, y - ry * (0.86 + 0.06 * s.h(690 + n as i64)), 43.6 + 0.4 * (n % 2) as f32], [a, y - ry * (0.86 + 0.06 * s.h(690 + n as i64)), 43.6 + 0.4 * (n % 2) as f32], [a - w * 0.04, y + ry * 0.92, 43.8 + 0.4 * (n % 2) as f32]], "cast_black", hx(0x605860).scale(1.0 - 0.18 * (n % 2) as f32));
        }
    }
    for (i, x) in AT.into_iter().enumerate() {
        m.taper([x, 66.0, 34.6], [x, 77.0, 35.6], [18.0, 3.0], [15.0, 2.6], 0.0, k.plate, k.coat);
        m.decal([[x + 6.0, 75.4, 33.2], [x + 6.4, 67.6, 32.8], [x - 3.4, 67.6, 32.8], [x - 3.2, 75.4, 33.2]], "tally", W.scale(1.0 - 0.12 * i as f32));
        m.joint(COUNT[i], [x - 5.6, 71.4, 34.4], |m| m.horn(&[[x - 7.4, 71.4, 34.4], [x - 4.0, 71.4, 34.4]], &[2.4], 10, "paper", W));
        m.pilot([x, 79.0, 34.0], 1.4, [hx(0xFFE8C0), hx(0xFFB050), hx(0xFF5040)][i], on);
        m.gut(&[[x + 11.0, 18.0, 40.0], [x + 27.0, 34.0, 41.0], [x + 27.0, 58.0, 40.0], [x + 12.0, 74.0, 39.0], [x + 4.0, 92.0, 26.0]], 1.2, if i == 1 { "cable_red" } else { k.hose }, if i == 1 { W } else { hx(0x70727C) });
    }
    // ---- three lamps on a rail in front, so that nobody can say they could not see what it was
    m.horn(&[[-91.0, 100.0, -25.0], [91.0, 100.0, -25.0]], &[1.0], 6, k.joint, W);
    for (i, x) in LAMPS.into_iter().enumerate() {
        m.horn(&[[x, 100.0, -25.0], [x, 94.0, -25.0]], &[0.6], 5, "steel_dark", W);
        m.lathe([x, 86.4, -25.0], [0.0, 1.0, 0.0], &[[8.4, 0.0], [6.6, 3.0], [2.6, 5.6], [1.6, 8.6]], 11, "plaster_teal", hx(0x7C9490).scale(1.0 - 0.1 * i as f32));
        m.lathe([x, 86.4, -25.0], [0.0, 1.0, 0.0], &[[2.0, 5.0], [6.2, 2.8], [8.4, 0.0]], 11, "plaster_white", W);
        if on {
            m.glow(x, 86.8, -25.0, 3.2, 3.4, 3.2, "lamp_white", if k.kuro { hx(0xD0F0FF) } else { hx(0xFFF4DC) });
        } else {
            m.t(x, 86.8, -25.0, 3.2, 3.4, 3.2, "glass_dark", W);
        }
    }
    // what they come in through
    m.horn(&[[-91.0, 63.0, -34.0], [-91.0, 63.0, 36.0]], &[1.4], 6, k.joint, W);
    for i in 0..9 {
        let z = -14.4 + i as f32 * 3.6;
        m.quick(Motion::Swing { axis: Vec3::Z, by: 2.0 + 1.6 * s.h(560 + i), every: 3.1 + 0.4 * (i % 4) as f32 }, [-91.0, 63.0, z], |m| {
            m.film([[-91.3 + 0.6 * (i % 2) as f32, 63.0, z - 1.9], [-91.0 + 0.6 * (i % 2) as f32, 44.0 - 2.0 * s.h(570 + i), z - 1.8], [-91.0 + 0.6 * (i % 2) as f32, 44.0 - 2.0 * s.h(570 + i), z + 1.8], [-91.3 + 0.6 * (i % 2) as f32, 63.0, z + 1.9]], "cast_black", hx(0xB0B0B8));
        });
    }
    // under it a tray, for what comes off them on the way; and in front a rack with fingers, for theirs wear out. One is missing
    for q in LR {
        m.taper([-86.0, 13.0, q * 7.0], [86.0, 12.0, q * 7.0], [1.0, 9.0], [1.0, 9.0], 0.0, "rust_plate", hx(0xC0B0A8));
        m.taper([-86.0, 14.4, q * 11.6], [86.0, 13.4, q * 11.6], [3.4, 0.8], [3.4, 0.8], 0.0, "rust_plate", W);
    }
    for i in 0..14 {
        let h = |n: i64| s.h(580 + i * 5 + n);
        let (x, z) = (-80.0 + 11.4 * i as f32 + 6.0 * h(0), -9.0 + 7.0 * h(1));
        m.r(x, 14.4, z, 0.8 + 1.8 * h(2), 0.8, 0.8 + 1.0 * h(3), [0.0, 180.0 * h(4), 0.0], ["brushed", "brass", "copper", "plaster_cream"][i as usize % 4], W);
    }
    m.b(-46.0, 9.0, -20.0, 30.0, 1.4, 5.6, "strips");
    m.b(-46.0, 10.4, -18.0, 30.0, 4.0, 1.0, "strips");
    for x in [-59.0f32, -33.0] {
        m.horn(&[[x, 20.0, -17.0], [x, 9.6, -17.4]], &[0.7], 5, "brushed", W);
    }
    for i in (0..10).filter(|i| *i != 6) {
        let x = -59.0 + i as f32 * 2.9;
        let l = 6.4 + 2.4 * s.h(660 + i as i64);
        m.horn(&[[x, 10.4, -20.6], [x, 10.4 + l * 0.55, -20.2], [x, 10.4 + l, -21.4]], &[0.9, 0.74, 0.2], 6, "plaster_cream", HORN);
        m.round([x, 10.2, -20.6], [x, 11.6, -20.6], 1.1, 1.1, 6, k.joint, W);
    }
    // ---- something got caught between two of the slats, and goes round with them. It is a glove
    m.joint(LOST, LOST_AT.to_array(), |m| {
        let [x, y, _] = LOST_AT.to_array();
        m.t(x, y, 6.0, 4.0, 0.7, 4.4, "cloth_twill", hx(0xC04048));
        for i in 0..4 {
            m.r(x - 3.0 + 0.2 * i as f32, y + 0.5, 4.4 + i as f32 * 1.1, 3.0 + 0.5 * (i % 3) as f32, 0.6, 0.9, [0.0, -6.0 + 5.0 * i as f32, 8.0], "cloth_twill", hx(0xC04048));
        }
        m.r(x + 0.4, y + 0.4, 3.4, 1.0, 0.6, 2.6, [0.0, 30.0, 0.0], "cloth_twill", hx(0xB03840));
    });
}

/// Three thin arms, and what they carry between them.
fn spider(m: &mut M, i: usize, k: &Skin, brass: (&str, Rgb)) {
    let (o, w0) = (base(i), plate(i));
    let a = DRAWN.to_radians();
    for n in 0..3 {
        let u = spoke(n);
        let side = Vec3::Y.cross(u);
        let from = o + u * WIDE[0];
        let knee = from + (u * a.cos() - Vec3::Y * a.sin()) * LONG[0];
        let to = w0 + u * WIDE[1];
        m.joint(UPPER[i][n], from.to_array(), |m| {
            m.horn(&[(from - side * 2.0).into(), (from + side * 2.0).into()], &[2.6], 8, brass.0, brass.1);
            let at = |k: f32, up: f32| (from.lerp(knee, k) + Vec3::Y * up).to_array();
            m.horn(&[at(0.0, 0.0), at(0.12, 0.5), at(0.5, 0.7), at(0.88, 0.2), at(1.0, 0.0)], &[2.0, 1.5, 1.05, 1.2, 1.6], 6, k.bone, k.tint);
            m.horn(&[at(0.04, 2.2), at(0.45, 2.0), at(0.96, 1.4)], &[0.5], 4, "cable_red", W);
            m.joint(ROD[i][n], knee.to_array(), |m| {
                m.horn(&[(knee - side * 2.7).into(), (knee + side * 2.7).into()], &[1.1], 6, brass.0, brass.1);
                // (two of them side by side: so the plate stays level, wherever it goes)
                for q in LR {
                    m.horn(&[(knee + side * q * 2.2).into(), (to + side * q * 1.5).into()], &[0.6, 0.48], 5, "cast_black", hx(0xC0C0CC));
                }
            });
        });
    }
    m.joint(PLATE[i], w0.to_array(), |m| {
        let [x, y, z] = w0.to_array();
        m.lathe([x, y, z], [0.0, 1.0, 0.0], &[[0.0, -1.4], [3.0, -1.2], [3.6, 0.0], [2.4, 1.2], [0.0, 1.6]], 9, k.plate, k.coat);
        m.horn(&[[x, y - 1.0, z], [x, y - 4.4, z]], &[1.4, 1.1], 6, "brushed", W);
        m.joint(HAND[i], [x, y - 5.0, z], |m| {
            // a palm, a glass in the middle of it, and four fingers round that
            let o = Vec3::new(x, y - 5.0, z);
            let at = |r: f32, d: f32, a: f32| { let (s, c) = a.sin_cos(); [o.x + s * r, o.y - d, o.z + c * r] };
            m.lathe(o.to_array(), [0.0, -1.0, 0.0], &[[0.0, -1.8], [2.0, -1.2], [2.3, 0.6], [4.3, 2.4], [4.6, 4.0], [3.6, 4.7]], 10, "plaster_cream", HORN);
            m.lathe(o.to_array(), [0.0, -1.0, 0.0], &[[3.7, 4.5], [3.7, 5.2], [3.0, 5.2]], 10, brass.0, brass.1);
            m.decal([[x + 2.5, y - 10.0, z + 2.5], [x + 2.5, y - 10.0, z - 2.5], [x - 2.5, y - 10.0, z - 2.5], [x - 2.5, y - 10.0, z + 2.5]], "lens", W);
            for (j, f) in FINGER[i].into_iter().enumerate() {
                let a = (45.0 + 90.0 * j as f32).to_radians();
                let l = [1.0, 0.94, 1.05, 0.98][j];
                m.joint(f[0], at(3.8, 3.0, a), |m| {
                    m.horn(&[at(3.8, 3.0, a), at(5.0, 5.4 * l, a), at(5.9, 9.0 * l, a), at(6.4, 11.6 * l, a)], &[1.2, 1.0, 0.8, 0.95], 6, "plaster_cream", HORN);
                    m.joint(f[1], at(6.4, 11.6 * l, a), |m| {
                        m.horn(&[at(6.4, 10.6 * l, a), at(6.4, 12.6 * l, a)], &[1.05], 6, k.joint, W);
                        m.horn(&[at(6.4, 12.2 * l, a), at(6.0, 15.4 * l, a), at(4.8, 18.6 * l, a), at(3.6, 20.2 * l, a)], &[0.85, 0.72, 0.62, 0.16], 6, "plaster_cream", HORN.scale(1.04));
                    });
                });
            }
        });
    });
}
/// What the hands are made of: horn, or old ivory, or what somebody took for that.
const HORN: Rgb = Rgb(0xE6, 0xDA, 0xC4);

/// One of the three at the edge. It has a thumb.
fn edge(m: &mut M, i: usize, k: &Skin, brass: (&str, Rgb)) {
    let x = AT[i] + EDGE[0];
    let (a, b, c) = (Vec3::new(x, 14.0, -27.0), Vec3::new(x - 21.0, 26.0, -30.6), Vec3::new(x, EDGE[1] + 2.0, EDGE[2] - 3.0));
    m.taper([x, 9.0, -19.0], [x, 14.0, -26.0], [7.0, 5.0], [5.0, 4.0], 0.0, k.plate, k.coat);
    m.joint(ARM[i][0], a.to_array(), |m| {
        m.horn(&[[x, 14.0, -29.4], [x, 14.0, -24.6]], &[2.4], 8, k.joint, W);
        m.horn(&[a.into(), a.lerp(b, 0.12).into(), a.lerp(b, 0.5).into(), a.lerp(b, 0.9).into(), b.into()], &[1.7, 1.5, 1.0, 1.2, 1.5], 6, k.bone, k.tint);
        m.joint(ARM[i][1], b.to_array(), |m| {
            m.horn(&[[b.x, b.y, b.z - 1.9], [b.x, b.y, b.z + 1.9]], &[1.7], 8, brass.0, brass.1);
            for q in LR {
                m.horn(&[[b.x, b.y, b.z + q * 0.9], [c.x, c.y, c.z + q * 0.7]], &[0.7, 0.6], 5, k.bone, k.tint);
            }
            m.horn(&[(b + Vec3::Y * 1.2).into(), (b.lerp(c, 0.5) + Vec3::Y * 1.7).into(), (c + Vec3::Y * 0.8).into()], &[0.4], 4, "cable_red", W);
            m.joint(ARM[i][2], c.to_array(), |m| {
                // as it is drawn it lies with the fingers towards the belt, and the back of it up
                let o = |x: f32, y: f32, z: f32| [c.x + x, c.y + y, c.z + z];
                m.round(o(0.0, 0.0, -1.0), o(0.0, 0.0, 1.0), 1.5, 1.4, 7, k.joint, W);
                m.taper(o(0.0, 0.0, 0.8), o(0.2, 0.2, 6.4), [2.2, 1.8], [4.8, 1.7], 0.0, "plaster_cream", HORN);
                for (j, f) in TIP[i].into_iter().enumerate() {
                    // the thumb, and then from beside it outward
                    let (p, d, l) = [([-1.8, -0.2, 3.0], [-0.86, -0.30, 0.42], 5.4), ([-1.7, 0.2, 6.4], [-0.12, 0.16, 0.98], 7.0), ([0.1, 0.3, 6.6], [0.02, 0.18, 0.98], 7.6), ([1.9, 0.2, 6.2], [0.16, 0.14, 0.97], 6.6)][j];
                    let (p, d) = (c + Vec3::from(p), Vec3::from(d).normalize());
                    let (q, e) = (p + d * l * 0.54, p + d * l + Vec3::NEG_Y * l * 0.30);
                    m.joint(f[0], p.to_array(), |m| {
                        m.horn(&[p.into(), q.into()], &[0.86, 0.68], 6, "plaster_cream", HORN);
                        if i == 1 && j == 3 {
                            // (it had that off somebody)
                            m.horn(&[p.lerp(q, 0.34).into(), p.lerp(q, 0.58).into()], &[1.02, 0.98], 7, "gold", W);
                        }
                        m.joint(f[1], q.to_array(), |m| m.horn(&[(q - d * 0.4).into(), q.lerp(e, 0.6).into(), e.into()], &[0.78, 0.60, 0.22], 6, "plaster_cream", HORN.scale(1.04)));
                    });
                }
            });
        });
    });
}

// ---------------------------------------------------------------------------------------- the three behind

/// For whoever is to be kept: an eye, or as good as one. There is nothing behind the lids but a cushion.
fn lids(m: &mut M, k: &Skin) {
    let o = Vec3::new(AT[0], 43.0, 41.0);
    let rim: Vec<[f32; 3]> = (0..=14).map(|i| { let (s, c) = (i as f32 / 14.0 * TAU).sin_cos(); [o.x + s * 20.6, o.y + c * 17.4 - 1.2 * (s * s), o.z - 7.6 - 1.4 * c.abs()] }).collect();
    m.horn(&rim, &[3.0, 2.6, 2.2, 2.0, 2.2, 2.6, 3.0, 3.2, 3.0, 2.6, 2.2, 2.0, 2.2, 2.6, 3.0], 7, k.bone, k.tint);
    let inner: Vec<[f32; 3]> = (0..=12).map(|i| { let (s, c) = (i as f32 / 12.0 * TAU).sin_cos(); [o.x + s * 18.0, o.y + c * 14.8, o.z - 8.4] }).collect();
    m.horn(&inner, &[1.5], 6, "leather", hx(0xC08078));
    // (each lid is a quarter of a ball, and turns about the middle of that)
    for (n, q) in LR.into_iter().enumerate() {
        m.joint(LID[n], o.to_array(), |m| {
            let at = |a: f32, e: f32, r: f32| { let ((s, c), (t, u)) = (a.to_radians().sin_cos(), e.to_radians().sin_cos()); [o.x + s * u * 17.4 * r, o.y - q * t * 14.4 * r, o.z - c * u * 15.0 * r] };
            for i in 0..7 {
                for j in 0..3 {
                    let (a, b) = (-84.0 + i as f32 * 24.0, -84.0 + (i + 1) as f32 * 24.0);
                    let (e, g) = (j as f32 * 28.0 - 1.0, (j + 1) as f32 * 28.0 - 1.0);
                    m.film([at(a, g, 1.0), at(a, e, 1.0), at(b, e, 1.0), at(b, g, 1.0)], "leather", hx([0xD89C90, 0xC48880, 0xA87068][j]).scale(if n == 0 { 1.0 } else { 0.88 }));
                }
            }
            // lashes. They are off a brush
            for i in 0..9 {
                let a = -66.0 + i as f32 * 16.5;
                let (p, d) = (Vec3::from(at(a, 0.0, 1.0)), Vec3::from(at(a, -8.0, 1.0)));
                let e = p + (p - o).normalize() * 4.4 + (p - d) * 1.1;
                m.horn(&[p.into(), p.lerp(e, 0.6).into(), (e + Vec3::Y * -q * 0.7).into()], &[0.42, 0.28, 0.06], 4, "cast_black", W);
            }
        });
    }
    m.joint(CUSHION, [o.x, 33.0, 34.0], |m| {
        m.lathe([o.x, 33.0, 34.0], [0.0, 1.0, 0.0], &[[4.0, -3.0], [8.6, -2.2], [9.6, -0.6], [8.4, 0.6], [0.05, 0.2]], 12, "velvet", hx(0x9A2838));
        m.horn(&[[o.x, 30.4, 34.0], [o.x, 29.0, 44.0]], &[1.6], 6, "brushed", W);
    });
}
/// For arms and legs: two lips, and a tongue that is a yard of belting.
fn tongue(m: &mut M, k: &Skin) {
    let x = AT[1];
    for q in LR {
        let y = 38.0;
        let line = [[-21.0, 0.0, 2.6], [-15.0, 7.4, -1.4], [-7.0, 11.6, -3.4], [0.0, 10.4, -3.8], [7.0, 11.6, -3.4], [15.0, 7.4, -1.4], [21.0, 0.0, 2.6]];
        let pts: Vec<[f32; 3]> = line.iter().map(|[a, b, c]| [x + a, y + q * if q > 0.0 { *b } else { *b * 0.94 }, 34.0 + c]).collect();
        m.horn(&pts, &[1.6, 3.2, 4.2, 3.8, 4.2, 3.2, 1.6], 8, "leather", hx(0x9C5A58));
        m.horn(&[[x + q * 22.0, 20.0, 37.0], [x + q * 25.0, 38.0, 36.0], [x + q * 21.0, 56.0, 37.0]], &[2.6, 2.2, 2.6], 6, k.bone, k.tint);
    }
    m.horn(&[[x - 21.0, 56.0, 37.0], [x, 60.0, 36.0], [x + 21.0, 56.0, 37.0]], &[2.4, 1.8, 2.4], 6, k.bone, k.tint);
    m.joint(TONGUE[0], [x, 30.0, 44.0], |m| {
        for i in 0..6 {
            let (z0, z1) = (44.0 - i as f32 * 3.2, 44.0 - (i + 1) as f32 * 3.2 - 0.5);
            let (w0, w1) = (22.0 - i as f32 * 0.5, 22.0 - (i + 1) as f32 * 0.5);
            m.taper([x, 29.4 - 0.12 * (i % 2) as f32, z0], [x, 29.4 + 0.12 * (i % 2) as f32, z1], [w0, 2.6], [w1, 2.6], 0.0, "ribbed", hx([0xE08078, 0xC86C68][i % 2]));
        }
        m.joint(TONGUE[1], [x, 29.4, 24.6], |m| {
            m.taper([x, 29.4, 25.2], [x, 29.2, 20.6], [19.0, 2.6], [16.6, 2.2], 0.0, "ribbed", hx(0xE08078));
            m.taper([x, 29.2, 20.8], [x, 28.8, 17.4], [16.6, 2.2], [9.4, 1.4], 0.0, "ribbed", hx(0xE88C80));
        });
    });
}
/// And for the rest: teeth.
fn jaws(m: &mut M, k: &Skin, brass: (&str, Rgb)) {
    let x = AT[2];
    for (n, q) in LR.into_iter().enumerate() {
        // (the upper one has its hinge high at the back, and the lower one low)
        let o = Vec3::new(x, 39.0 - q * 17.0, 40.4);
        m.horn(&[[x - 23.0, o.y, o.z], [x + 23.0, o.y, o.z]], &[2.6], 8, k.joint, W);
        for s in LR {
            m.round([x + s * 22.0, o.y, o.z], [x + s * 25.0, o.y, o.z], 4.4, 3.8, 8, brass.0, brass.1);
        }
        m.joint(JAW[n], o.to_array(), |m| {
            let y = |d: f32| 39.0 - q * d;
            m.taper([x, y(15.6), 42.0], [x, y(11.4), 25.4], [41.0, 5.6], [36.0, 6.4], 0.0, k.plate, k.coat);
            m.taper([x, y(9.4), 26.0], [x, y(4.6), 25.0], [35.0, 3.4], [33.4, 2.6], 0.0, "cast_iron", W);
            for s in LR {
                m.taper([x + s * 18.6, y(12.0), 40.0], [x + s * 17.2, y(6.2), 27.4], [2.6, 9.0], [2.4, 6.0], 0.0, "cast_iron", W);
            }
            let shift = if n == 0 { 0.0 } else { 2.2 };
            m.teeth([x - 16.0 + shift, y(5.0), 25.0], [x + 15.0 + shift, y(5.0), 25.0], 7, 8.6, 4.2, [0.0, q, -0.06], "brushed", IVORY);
            for s in LR {
                m.teeth([x + s * 16.8, y(5.6), 28.0], [x + s * 17.4, y(7.0), 38.0], 3, 6.4, 3.4, [0.0, q, 0.0], "brushed", IVORY);
            }
            m.bolts([x - 13.0, y(15.0), 30.0], [x + 13.0, y(15.0), 30.0], 4, 2.2, [0.0, -q, -0.3]);
        });
    }
    // what shuts them
    for s in LR {
        m.horn(&[[x + s * 24.0, 58.0, 39.0], [x + s * 26.6, 39.0, 35.0], [x + s * 24.0, 20.0, 39.0]], &[3.0, 2.2, 3.0], 7, k.bone, k.tint);
        m.horn(&[[x + s * 23.0, 56.0, 36.0], [x + s * 24.0, 40.0, 31.4], [x + s * 23.0, 24.0, 36.0]], &[1.0, 1.7, 1.0], 6, "cable_red", W);
    }
}
/// One face, seen from one side only.
fn flat(m: &mut M, v: [Vec3; 4], t: &str, c: Rgb) {
    let mid = (v[0] + v[1] + v[2] + v[3]) * 0.25;
    let half = v.iter().map(|q| (*q - mid).abs()).fold(Vec3::splat(0.2), Vec3::max);
    m.faces(mid, half, Quat::IDENTITY, t, c, [(v, 0.0)]);
}

// ---------------------------------------------------------------------------------------- what they do

/// What a beat is about: which of them has it, which other has to do with it, and how the first one holds it.
#[derive(Clone, Copy)]
struct About {
    by: usize,
    other: usize,
    how: usize,
    kind: u8,
}
/// Held from above; from its right side, or from its left; or by the back of the head.
const ABOVE: usize = 0;
const RIGHT: usize = 1;
const LEFT: usize = 2;
const BEHIND: usize = 3;
impl About {
    fn of(b: &Beat) -> About {
        About { by: (b.arg & 3).min(2) as usize, other: (b.arg >> 2 & 3).min(2) as usize, how: (b.arg >> 4 & 3) as usize, kind: b.arg >> 6 }
    }
}
fn beat(what: u8, by: usize, other: usize, how: usize, kind: usize, secs: f32) -> Beat {
    Beat::of(what, (by | other << 2 | how << 4 | kind << 6) as u8, secs)
}

/// Whose mouth it is for.
fn goal(l: &Cargo) -> usize {
    match l.to { 1..=3 => l.to as usize - 1, _ => match l.sort { Sort::Head => 0, Sort::Limb => 1, _ => 2 } }
}
/// How the next one takes it from one who has it so: from its own side, if that one has it from above; or from behind, if it is to go on from there, for a hand
/// must not be in the way of what it gives. (An arm has two ends, and each of them takes one of those.)
fn taken(l: &Cargo, how: usize, by: usize, next: usize) -> usize {
    if how != ABOVE || l.sort == Sort::Limb { ABOVE } else if next != goal(l) { BEHIND } else if next > by { RIGHT } else { LEFT }
}
/// A trunk, and nobody's head on it.
fn headless(l: &Cargo) -> bool {
    l.sort == Sort::Body && !l.has(Seat::Head)
}
/// Whoever still has a trunk to them goes by on the rail, and not down here.
fn theirs(l: &Cargo) -> bool {
    l.sort != Sort::Body || headless(l)
}
fn sorting(l: &Cargo, r: &mut Rng, twice: bool) -> Vec<Beat> {
    if !theirs(l) {
        return vec![];
    }
    let goal = goal(l);
    if headless(l) {
        return bearing(l, goal, r, twice);
    }
    // (there may be somebody in a cube as well)
    let (head, who) = (l.sort == Sort::Head, l.soul);
    // a heap one takes up once, and nobody throws it, and nobody throws a person; and what is as heavy as four of them is not handed about either
    let heap = matches!(l.sort, Sort::Loose | Sort::Metal);
    let heavy = l.sort == Sort::Cube && l.half.max_element() > 8.5 && l.half.y > 4.0;
    let light = !heap && !who && l.kilos < 90.0;
    let mut by = if heap || heavy { goal } else { match goal { 0 => (r.chance(0.3)) as usize, g => r.below(g + 1) } };
    let mut how = ABOVE;
    let slow = if who { 1.25 } else { 1.0 } * if twice { 1.12 } else { 1.0 };
    let take = beat(TAKE, by, 0, 0, r.below(4), r.range(1.05, 1.35) * slow);
    let mut v = vec![beat(RIDE, by, 0, 0, r.below(4), (AT[by] + met(&take) + 104.0) / PACE), take];
    let mut hushed = false;
    let near = |i: usize, r: &mut Rng| if i == 1 { if r.chance(0.5) { 0 } else { 2 } } else { 1 };
    for leg in 0..4 {
        // it is turned about; it is held up to somebody else's palm; and if it has too much to say, that is seen to
        if !heap && r.chance(if twice { 0.9 } else { 0.55 }) || heap && r.chance(0.5) {
            v.push(beat(TURN, by, 0, how, r.below(4), r.range(1.3, 2.0) * slow));
        }
        if !heap && (twice || r.chance(if who { 0.7 } else { 0.35 }) && leg == 0) {
            let by2 = near(by, r);
            v.push(beat(LOOK, by, by2, how, r.below(4), r.range(1.8, 2.7) * slow));
        }
        if head && who && l.awake && !hushed && r.chance(if l.fear > 0.3 { 0.5 } else { 0.2 }) {
            hushed = true;
            v.push(beat(HUSH, by, by, how, r.below(4), r.range(2.2, 3.4)));
        }
        if twice && r.chance(0.5) {
            v.push(beat(WAVER, by, 0, how, r.below(4), r.range(2.0, 2.8)));
        }
        if by == goal {
            break;
        }
        let next = if by < goal { by + 1 } else { by - 1 };
        if light && how == ABOVE && r.chance(0.6) {
            v.push(beat(TOSS, by, next, how, r.below(4), r.range(1.45, 1.75)));
        } else {
            v.push(beat(PASS, by, next, how, r.below(4), r.range(1.9, 2.3) * slow));
            how = taken(l, how, by, next);
        }
        by = next;
    }
    v.push(beat(DROP, by, 0, how, r.below(4), r.range(2.1, 2.6) * slow).does(Does::Gives(0, goal as u8 + 1)).at(0.82));
    v.push(beat(WIPE, by, 0, 0, r.below(4), r.range(1.4, 2.4)));
    v
}
/// A trunk is too much for one hand. Two that hang beside each other take it between them, and it goes along until it is with the one whose mouth it is for.
fn bearing(l: &Cargo, goal: usize, r: &mut Rng, twice: bool) -> Vec<Beat> {
    // which two: the first of them, or the last
    let mut two = match goal { 0 => 0, 1 => r.below(2), _ => r.chance(0.35) as usize };
    let about = |what: u8, two: usize, r: &mut Rng, secs: f32| beat(what, two + 1, two, 0, r.below(4), secs);
    let secs = r.range(1.7, 2.1);
    let take = about(TAKE, two, r, secs);
    let ride = (between(two) + long(l) * 0.5 - 5.0 + met(&take) + 104.0) / PACE;
    let mut v = vec![about(RIDE, two, r, ride), take];
    for n in 0..3 {
        if r.chance(if twice { 0.9 } else { 0.65 }) {
            let secs = r.range(3.2, 4.2);
            v.push(about(TURN, two, r, secs));
        }
        if r.chance(if twice { 0.85 } else { 0.5 }) {
            let secs = r.range(3.0, 4.0);
            v.push(about(LOOK, two, r, secs));
        }
        let there = goal == two || goal == two + 1;
        if there && !(n == 0 && goal == 1 && r.chance(if twice { 0.6 } else { 0.25 })) {
            break;
        }
        let secs = r.range(2.5, 3.1);
        v.push(about(PASS, two, r, secs));
        two = 1 - two;
    }
    let other = if goal == two { two + 1 } else { two };
    v.push(beat(DROP, goal, other, 0, r.below(4), r.range(4.4, 5.2)).does(Does::Gives(0, goal as u8 + 1)).at(0.82));
    v.push(beat(WIPE, goal, 0, 0, r.below(4), r.range(1.6, 2.4)));
    v
}
fn sort(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    sorting(l, r, false)
}
fn look_twice(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    sorting(l, r, true)
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        TAKE => Touch::Taken,
        TURN | PASS | DROP => Touch::Carried,
        LOOK => Touch::Looked,
        HUSH => Touch::Held,
        WAVER => Touch::Waits,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- where it is

/// So fast goes every belt in the place.
const PACE: f32 = 14.0;
/// How far before it has come to the hand it is, when that begins to take it: the one time further, and the other less.
fn met(take: &Beat) -> f32 {
    4.0 * (About::of(take).kind as f32 - 3.0)
}
/// So far through a TAKE it is off the belt; and through a DROP it is let go of, and has gone in.
const OFF: f32 = 0.42;
const LOOSE: f32 = 0.52;
const IN: f32 = 0.80;
/// So far through a TOSS it is in the air, and in the next hand.
const THROWN: f32 = 0.36;
const CAUGHT: f32 = 0.66;
/// So far back is the middle of it when it is put down before each of the mouths.
const MOUTH: [f32; 3] = [26.0, 21.0, 27.0];

/// Where one hand gives it to the other: half way, and low enough for the first to get off it upwards.
fn handed(here: &Affine3A, there: &Affine3A) -> Affine3A {
    Affine3A::from_translation(Vec3::NEG_Y * 11.0) * mix(here, there, 0.5)
}
/// So far forward a hand swings to throw something, degrees, and so far back the other to catch it.
const SWING: f32 = 76.0;
/// What a hand has hold of from above, when it has swung so far that way: `k` of a swing. The wrist comes down a little for it.
fn swung(l: &Cargo, home: &Affine3A, way: f32, k: f32) -> Affine3A {
    let wrist = home.transform_point3(Vec3::Y * depth(l));
    let turn = Quat::from_rotation_z((way * SWING * k).to_radians()) * Quat::from_mat3a(&home.matrix3).normalize();
    place(wrist - Vec3::Y * 7.0 * k - turn * Vec3::Y * depth(l), turn)
}
/// How a limb lies on the belt: the hand of it goes first, and the front of it is up.
fn lying() -> Quat {
    both(Vec3::NEG_Y, Vec3::NEG_Z, Vec3::X, Vec3::Y)
}
fn rests(l: &Cargo) -> Quat {
    if l.sort == Sort::Limb { lying() } else { Quat::IDENTITY }
}
fn on_belt(l: &Cargo, x: f32) -> Affine3A {
    let y = match l.sort { Sort::Head => 28.2, Sort::Limb => 26.2 + l.half.x, _ => 26.2 + l.half.y };
    place(Vec3::new(x, y, 0.0), rests(l))
}
/// How far from the ball of a wrist it is to the middle of what it holds (or to the end of its neck): straight down, if it holds it from above.
fn depth(l: &Cargo) -> f32 {
    match l.sort { Sort::Head => l.head[0] + 7.4, Sort::Limb => 14.6, Sort::Cube => l.half.y + 6.2 + 0.85 * (span(l).0 - 6.0).clamp(0.0, 7.0), Sort::Metal => l.half.y + 6.0, _ => 11.0 }
}
/// How far apart the fingers have to be for a cube, and how the hand is turned: one to a side, or, for whatever has come out longer than it is broad,
/// two and two over the long ones. (The wider they are the less far down they reach.)
fn span(l: &Cargo) -> (f32, f32) {
    let (a, b) = (l.half.x, l.half.z);
    if (a - b).abs() < 3.0 { (a.max(b), PI / 4.0) } else if a > b { (b * 1.42, 0.0) } else { (a * 1.42, PI / 2.0) }
}
/// Where it is held while they consider it.
fn home(c: &Cue, l: &Cargo, i: usize) -> Affine3A {
    let sway = Vec3::new(1.4 * c.sway(0.31, i as f32 * 0.4), 1.2 * c.sway(0.43, 0.2 + i as f32 * 0.3), 1.0 * c.sway(0.37, 0.6));
    place(Vec3::new(AT[i], 63.0 - depth(l), -2.0) + sway, Quat::from_rotation_y((5.0 * c.sway(0.19, 0.1)).to_radians()) * rests(l))
}
fn mix(a: &Affine3A, b: &Affine3A, k: f32) -> Affine3A {
    let q = |m: &Affine3A| Quat::from_mat3a(&m.matrix3).normalize();
    place(Vec3::from(a.translation).lerp(b.translation.into(), k), q(a).slerp(q(b), k).normalize())
}
/// Half of how thick it is as it lies there.
fn thick(l: &Cargo) -> f32 {
    match l.sort { Sort::Head => 0.0, Sort::Limb => l.half.x, Sort::Body => l.half.z * 0.9, _ => l.half.y }
}
/// How much higher than a head it goes in, over a lip or the lower teeth.
fn over(l: &Cargo) -> f32 {
    (thick(l) - 2.5).max(0.0)
}
/// So far back is the middle of it when it is let go of. (Whatever is large stays further out, and a hand that has it by its side does as well.)
fn brink(l: &Cargo, i: usize, how: usize) -> f32 {
    MOUTH[i] - if matches!(how, RIGHT | LEFT) { 5.0 } else { 0.0 } - if l.sort == Sort::Cube { (l.half.z - 6.0).clamp(0.0, 8.0) } else { 0.0 }
}
/// Where it goes into the wall: before the mouth, and at the end of the throat. An arm goes in with its shoulder first, so that one sees the hand last.
fn sill(l: &Cargo, i: usize, z: f32) -> Affine3A {
    place(Vec3::new(AT[i], 34.0 + over(l), z), if l.sort == Sort::Limb { both(Vec3::NEG_Y, Vec3::NEG_Z, Vec3::NEG_Z, Vec3::Y) } else { Quat::IDENTITY })
}
/// The thing itself, as long as they have it: whatever holds it goes by where it is, and not the other way about.
fn thing(c: &Cue, l: &Cargo) -> Option<Affine3A> {
    if headless(l) {
        return borne(c, l);
    }
    let b = &c.beat;
    let q = About::of(b);
    let here = home(c, l, q.by);
    let up = |m: Affine3A, y: f32| Affine3A::from_translation(Vec3::Y * y) * m;
    // turned about its own middle
    let about = |m: Affine3A, turn: Quat| { let mid = Vec3::Y * if l.sort == Sort::Head { l.head[0] * 0.5 } else { 0.0 }; let r = Quat::from_mat3a(&m.matrix3).normalize(); let o = m.transform_point3(mid); let t = turn * r; place(o - t * mid, t) };
    Some(match b.what {
        RIDE => on_belt(l, -104.0 + PACE * c.since()),
        TAKE => {
            let from = AT[q.by] + met(b);
            if c.k < OFF { return Some(on_belt(l, from + PACE * c.since())); }
            let k = c.from(OFF, 0.98);
            up(mix(&on_belt(l, from + PACE * (OFF * b.secs + 0.4 * b.secs * (1.0 - (1.0 - k).powi(2)) * (1.0 - OFF))), &here, k), 5.0 * hump(k))
        }
        TURN => {
            let k = c.from((0.3 / b.secs).min(0.2), 0.97);
            let s = if q.kind & 1 == 0 { 1.0 } else { -1.0 };
            // (a person as one turns a vase, and whatever it has only by its side; anything else as one twirls a stick. And it weighs it: up, and up)
            let (yaw, tip, roll) = if l.soul || q.how != ABOVE { (76.0 * s * (k * TAU).sin(), 34.0 * hump((k * 2.0).fract()) * if q.kind < 2 { 1.0 } else { 0.3 }, 16.0 * s * (k * TAU * 2.0).sin()) } else { (360.0 * s * k, 48.0 * (k * TAU).sin() * if q.kind < 2 { 1.0 } else { 0.4 }, 0.0) };
            let (yaw, tip) = if q.how == ABOVE { (yaw, tip) } else { (yaw * 0.35, tip * 0.6) };
            up(about(here, Quat::from_rotation_y(yaw.to_radians()) * Quat::from_rotation_x(tip.to_radians()) * Quat::from_rotation_z(roll.to_radians())), 2.6 * hump((c.k * 3.0).fract()) * c.over(0.0, 0.1, 0.62, 0.7))
        }
        LOOK => {
            let way = (q.other as f32 - q.by as f32).signum();
            let k = c.over(0.12, 0.34, 0.80, 0.99);
            let slow = 30.0 * (c.from(0.2, 0.85) * TAU).sin() - 24.0 * way * k;
            about(Affine3A::from_translation(Vec3::new(way * 26.0, -1.0, 5.0) * k) * here, Quat::from_rotation_y((slow * if q.how == ABOVE { 1.0 } else { 0.5 }).to_radians()))
        }
        HUSH => here,
        WAVER => mix(&here, &sill(l, q.by, brink(l, q.by, q.how).min(22.0)), c.over(0.16, 0.42, 0.66, 0.95) * 0.86),
        PASS => {
            let there = home(c, l, q.other);
            let mid = handed(&here, &there);
            // (down first, and under the hand that waits there)
            if c.k < 0.5 { let drop = here.translation.y - mid.translation.y; up(mix(&here, &mid, c.from(0.15, 0.36)), drop * (c.from(0.15, 0.36) - c.from(0.10, 0.27))) } else { mix(&mid, &there, c.from(0.68, 0.98)) }
        }
        TOSS if l.sort == Sort::Limb => {
            // an arm goes like a knife, straight ahead, and once round itself
            let there = home(c, l, q.other);
            let way = (AT[q.other] - AT[q.by]).signum();
            let (from, to) = (Affine3A::from_translation(Vec3::new(way * 12.0, 0.0, 0.0)) * here, Affine3A::from_translation(Vec3::new(-way * 11.0, -3.0, 0.0)) * there);
            if c.k < THROWN {
                let k = c.from(0.12, THROWN);
                up(mix(&here, &from, k), -6.0 * hump(k))
            } else if c.k < CAUGHT {
                let k = (c.k - THROWN) / (CAUGHT - THROWN);
                about(up(mix(&from, &to, k), 6.0 * 4.0 * k * (1.0 - k)), Quat::from_rotation_z((way * 14.0 * (k * PI).cos() * hump(k)).to_radians()) * Quat::from_rotation_x((if q.kind < 2 { 360.0 } else { -360.0 } * k).to_radians()))
            } else {
                up(mix(&to, &there, c.from(CAUGHT, 0.97)), -4.0 * hump(((c.k - CAUGHT) / 0.28).min(1.0)))
            }
        }
        TOSS => {
            // anything else is let off the palm that has it, and into the next: that one has it by the same end, and so it has to go head over heels between them
            let there = home(c, l, q.other);
            let way = (AT[q.other] - AT[q.by]).signum();
            let mid = Vec3::Y * if l.sort == Sort::Head { l.head[0] * 0.5 } else { 0.0 };
            if c.k < THROWN {
                swung(l, &here, way, c.from(0.12, THROWN))
            } else if c.k < CAUGHT {
                let k = (c.k - THROWN) / (CAUGHT - THROWN);
                let (from, to) = (swung(l, &here, way, 1.0), swung(l, &there, -way, 1.0));
                let turn = Quat::from_rotation_z((way * if q.kind < 2 { 2.0 * SWING - 360.0 } else { 2.0 * SWING } * -k).to_radians()) * Quat::from_mat3a(&from.matrix3).normalize();
                place(from.transform_point3(mid).lerp(to.transform_point3(mid), k) + Vec3::Y * 5.0 * 4.0 * k * (1.0 - k) - turn * mid, turn)
            } else {
                swung(l, &there, -way, 1.0 - c.from(CAUGHT, 0.97))
            }
        }
        DROP => {
            let mouth = brink(l, q.by, q.how);
            if c.k < LOOSE {
                // down first, and then in under whatever has opened there
                let to = sill(l, q.by, mouth);
                let m = mix(&here, &to, c.from(0.07, 0.40));
                let (a, b, p) = (Vec3::from(here.translation), Vec3::from(to.translation), Vec3::from(m.translation));
                place(Vec3::new(p.x, a.y + (b.y - a.y) * c.from(0.08, 0.34), a.z + (b.z - a.z) * c.from(0.22, LOOSE - 0.03)), Quat::from_mat3a(&m.matrix3).normalize())
            } else if c.k < b.when { sill(l, q.by, mouth + (46.0 - mouth) * c.from(LOOSE + 0.06, IN)) } else { return None; }
        }
        _ => return None,
    })
}
/// Half way from one of them to the next.
fn between(two: usize) -> f32 {
    (AT[two] + AT[two + 1]) * 0.5
}
/// How long a trunk is; and how far down it a hand is, as a share of that: under the arms, at the waist and on the hips.
fn long(l: &Cargo) -> f32 {
    l.hip[1] + 4.0
}
const ARMPIT: f32 = 0.27;
const WAIST: f32 = 0.52;
const HIPS: f32 = 0.80;
/// It lies on its back, and what is left of the neck goes first.
fn supine(way: Vec3) -> Quat {
    both(Vec3::Y, Vec3::NEG_Z, way, Vec3::Y)
}
/// The same for a trunk, by the end of its neck. Two of them have it, and now and then for a moment only one.
fn borne(c: &Cue, l: &Cargo) -> Option<Affine3A> {
    let b = &c.beat;
    let q = About::of(b);
    let (two, half) = (q.by.min(q.other), long(l) * 0.5);
    // by its middle, and which way it lies
    let by = |mid: Vec3, turn: Quat| place(mid + turn * Vec3::Y * half, turn);
    let home = |two: usize| {
        let sway = Vec3::new(1.2 * c.sway(0.23, two as f32 * 0.4), 1.4 * c.sway(0.31, 0.3), 0.8 * c.sway(0.27, 0.6));
        (Vec3::new(between(two), 46.0 - 0.3 * (l.half.z - 5.0).max(0.0), -3.0) + sway, Quat::from_rotation_z((2.4 * c.sway(0.19, 0.2)).to_radians()) * supine(Vec3::X))
    };
    let on_belt = |x: f32| (Vec3::new(x - half, 26.2 + l.half.z, 0.0), supine(Vec3::X));
    let (mid, lies) = home(two);
    Some(match b.what {
        RIDE => { let (m, t) = on_belt(-104.0 + PACE * c.since()); by(m, t) }
        TAKE => {
            let from = between(two) + half - 5.0 + met(b);
            if c.k < OFF { let (m, t) = on_belt(from + PACE * c.since()); return Some(by(m, t)); }
            // (the hips a little after the shoulders)
            let k = c.from(OFF, 0.98);
            let (m, t) = on_belt(from + PACE * (OFF * b.secs + 0.4 * b.secs * (1.0 - (1.0 - k).powi(2)) * (1.0 - OFF)));
            by(m.lerp(mid, k), Quat::from_rotation_z((7.0 * hump(k)).to_radians()) * t.slerp(lies, k))
        }
        TURN => {
            // rolled between their fingers, as one rolls something to find out how it was made: on its front, and there it stays for a moment, and on. If there is an
            // arm on it yet, or a leg, only from side to side
            let s = if q.kind & 1 == 0 { 1.0 } else { -1.0 };
            let turn = if l.limbs().next().is_none() { 180.0 * (c.from(0.05, 0.44) + c.from(0.56, 0.95)) } else { 34.0 * (c.from(0.04, 0.96) * TAU).sin() };
            by(mid + Vec3::Y * 2.4 * (hump(c.from(0.05, 0.44)) + hump(c.from(0.56, 0.95))), lies * Quat::from_rotation_y((s * turn).to_radians()))
        }
        LOOK => {
            // only one has it, and it hangs down a little where the other was
            let k = c.over(0.08, 0.28, 0.78, 0.95);
            let turn = Quat::from_rotation_z((-10.0 * k).to_radians()) * Quat::from_rotation_y((7.0 * k * c.sway(0.4, 0.0)).to_radians());
            let hand = lies * Vec3::Y * (half - long(l) * WAIST);
            by(mid + hand - turn * hand, turn * lies)
        }
        PASS => { let (m, t) = home(1 - two); by(mid.lerp(m, ease(c.k)) + Vec3::Y * 2.0 * hump(c.k), lies.slerp(t, ease(c.k))) }
        DROP if c.k < b.when => {
            // round with it, and down, with the neck to the wall; and then in
            let (to, turn) = laid(l, q.by, MOUTH[q.by] + (46.0 - MOUTH[q.by]) * c.from(LOOSE + 0.06, IN));
            let k = c.from(0.02, 0.35);
            let sag = Quat::from_rotation_x((-13.0 * c.over(0.13, 0.22, 0.29, 0.38)).to_radians());
            let m = mid.lerp(to, k);
            by(Vec3::new(m.x, mid.y + (to.y - mid.y) * c.from(0.14, 0.38), m.z), lies.slerp(turn, k) * sag)
        }
        _ => return None,
    })
}
/// Before a mouth, with the end of its neck so far back: its middle, and how it lies.
fn laid(l: &Cargo, i: usize, z: f32) -> (Vec3, Quat) {
    (Vec3::new(AT[i], 34.0 + over(l), z - long(l) * 0.5), supine(Vec3::Z))
}
/// Where the ball of a wrist has to be, and how the hand is turned, to hold a thing that is so held: seen from the thing. (`along`: so far up an arm from the middle.)
fn grasp(l: &Cargo, how: usize, along: f32) -> Affine3A {
    if how != ABOVE && matches!(l.sort, Sort::Head | Sort::Cube) {
        let way = match how { RIGHT => Vec3::X, LEFT => Vec3::NEG_X, _ => Vec3::Z };
        let (out, mid) = if l.sort == Sort::Head { (l.head[1] * 0.5 + 7.2, Vec3::new(0.0, l.head[0] * 0.52, 0.6)) } else { ((l.half * way).length() + 6.4 + 0.85 * (girth(l, how) - 6.4).clamp(0.0, 7.0), Vec3::ZERO) };
        return place(mid + way * out, both(Vec3::NEG_Y, Vec3::X, -way, Vec3::new(way.z.abs(), 0.0, way.x.abs())));
    }
    match l.sort {
        // (the front of an arm is up when it lies there, so that is where the hand is)
        Sort::Limb => place(Vec3::new(0.0, along, -depth(l)), both(Vec3::NEG_Y, Vec3::X, Vec3::Z, Vec3::NEG_Y)),
        Sort::Cube => place(Vec3::Y * depth(l), Quat::from_rotation_y(span(l).1)),
        _ => place(Vec3::Y * depth(l), Quat::IDENTITY),
    }
}
/// How wide the fingers are when they have it: so far out are their tips.
fn girth(l: &Cargo, how: usize) -> f32 {
    match l.sort { Sort::Head => l.head[1] * 0.5 + 1.8, Sort::Limb => l.half.x.min(l.half.z) + 1.6, Sort::Cube if how != ABOVE => l.half.y.min(if how == BEHIND { l.half.x } else { l.half.z }) * 1.42 + 0.6, Sort::Cube => span(l).0 + 0.4, Sort::Metal => l.half.z, _ => 7.0 }
}
/// When an arm goes from hand to hand it is by its ends: each of the two has let it slip through its fingers as far as that. Where on it that one is, just now.
fn slips(c: &Cue, l: &Cargo, i: usize) -> f32 {
    let q = About::of(&c.beat);
    if l.sort != Sort::Limb || c.beat.what != PASS {
        return 0.0;
    }
    // (the hand of it is to the right)
    let end = l.half.y * 0.56 * (AT[q.other] - AT[q.by]).signum();
    if i == q.by { end * c.from(0.10, 0.36) } else { -end * (1.0 - c.from(0.68, 0.97)) }
}

/// What a hand over the belt is to do: where the ball of its wrist is, how it is turned, and how far out its fingers are.
#[derive(Clone, Copy)]
struct Wants {
    at: Vec3,
    turn: Quat,
    out: f32,
}
impl Wants {
    fn to(self, o: Wants, k: f32) -> Wants {
        Wants { at: self.at.lerp(o.at, k), turn: self.turn.slerp(o.turn, k).normalize(), out: self.out + (o.out - self.out) * k }
    }
}
/// How much they mind whoever stands there and looks on: when there is nothing else to do, and a little before.
fn heeds(c: &Cue) -> f32 {
    match c.beat.what { IDLE => 1.0, WIPE => c.from(0.55, 1.0), _ => 0.0 }
}
/// With nothing to do they are never quite still: they go to and fro over the belt, and feel the air.
fn idling(c: &Cue, i: usize) -> Wants {
    let n = i as f32 * 0.37 + 0.1;
    let mut at = Vec3::new(AT[i] + 9.0 * c.sway(0.17, n) + 3.0 * c.sway(0.53, n * 2.0), 63.0 + 3.0 * c.sway(0.29, n) - 5.0 * c.sway(0.11, n * 3.0).max(0.0), 1.0 + 7.0 * c.sway(0.13, n * 1.7));
    let mut turn = Quat::from_rotation_y(0.9 * c.sway(0.09, n)) * Quat::from_rotation_x(0.22 * c.sway(0.21, n)) * Quat::from_rotation_z(0.20 * c.sway(0.27, n + 0.3));
    if let Some(e) = c.eye {
        // the nearest of them turns its palm to whoever stands there, and there is a glass in it
        let near = (1.0 - ((e - at).length() - 40.0) / 110.0).clamp(0.0, 1.0) * (1.0 - ((e.x - AT[i]).abs() / 40.0)).clamp(0.0, 1.0);
        let k = ease(near.min(0.5) * 2.0) * (0.55 + 0.45 * c.sway(0.05, n)).clamp(0.0, 1.0) * heeds(c);
        turn = turn.slerp(Quat::from_rotation_arc(Vec3::NEG_Y, (e - at).normalize_or(Vec3::NEG_Y)), k);
        at += Vec3::new(0.0, 2.0, -6.0) * k;
    }
    Wants { at, turn, out: 8.6 + 1.6 * c.sway(0.61, n) }
}
/// A hand on a trunk from above, so far down it, and so far off: the fingers go by how broad it is there just now, whichever way round it lies.
fn astride(l: &Cargo, it: &Affine3A, down: f32, off: f32, open: f32) -> Wants {
    let a = it.transform_vector3(Vec3::Y).normalize_or(Vec3::X);
    let up = (Vec3::Y - a * a.y).normalize_or(Vec3::NEG_Z);
    let flat = it.transform_vector3(Vec3::NEG_Z).dot(up).powi(2).min(1.0);
    let (chest, hips) = (l.shoulder[0] - 0.6, l.hip[0] + 3.0);
    let (x, z) = (chest + (hips - chest) * ((down - ARMPIT) / (HIPS - ARMPIT)).clamp(0.0, 1.0), l.half.z * 0.86);
    let (wide, high) = ((x * x * flat + z * z * (1.0 - flat)).sqrt(), (z * z * flat + x * x * (1.0 - flat)).sqrt());
    Wants { at: it.transform_point3(Vec3::NEG_Y * down * long(l)) + up * (high + 6.4 + off), turn: both(Vec3::NEG_Y, Vec3::X, -up, a), out: (wide * 1.42 + 0.5 + open).min(16.9) }
}
/// What each of them does about a trunk: the one on the right has the shoulders, and the one on the left the hips.
fn bears(c: &Cue, l: &Cargo, i: usize) -> Wants {
    let b = &c.beat;
    let q = About::of(b);
    let free = idling(c, i);
    let two = q.by.min(q.other);
    let has = i == two || i == two + 1;
    let mine = if i == two { HIPS } else { ARMPIT };
    let legs = l.has(Seat::LegL) || l.has(Seat::LegR);
    let Some(it) = borne(c, l) else {
        return match b.what {
            DROP if q.by == i => {
                let (m, turn) = laid(l, i, 46.0);
                let k = c.from(b.when, 0.94);
                let w = if legs { astride(l, &place(m + turn * Vec3::Y * long(l) * 0.5, turn), 0.84, 15.0 * k, 5.0) } else { let w = shoves(l, i, 1.0); Wants { at: w.at - Vec3::Z * 9.0 * k, ..w } };
                w.to(free, c.from(0.88, 1.0))
            }
            WIPE if q.by == i => wiping(c, i, free),
            _ => free,
        };
    };
    let free = if has && !matches!(b.what, RIDE | TAKE) { free } else { clear(l, &it, free) };
    match b.what {
        RIDE if has => free.to(astride(l, &it, mine, 14.0, 4.0), 0.92 * c.from((1.0 - 1.8 / b.secs).max(0.0), 1.0)),
        TAKE if has => {
            let w = astride(l, &it, mine, 14.0 * (1.0 - c.from(0.0, OFF - 0.10)), 4.0 * (1.0 - c.from(OFF - 0.14, OFF)));
            free.to(w, 0.92 + 0.08 * c.from(0.0, 0.2))
        }
        // (one finger after the other, as long as it goes round)
        TURN if has => astride(l, &it, mine, 0.4, 0.5 + 0.8 * (c.since() * 9.0 + i as f32).sin() * c.over(0.04, 0.12, 0.88, 0.96)),
        LOOK if i == two => astride(l, &it, HIPS + (WAIST - HIPS) * c.over(0.12, 0.28, 0.78, 0.92), 0.0, 0.0),
        LOOK if has => {
            // round to the end of it, and in at the neck, with a light; and all four fingers go round the edge of what was cut there
            let a = it.transform_vector3(Vec3::Y).normalize_or(Vec3::X);
            let near = c.over(0.30, 0.48, 0.60, 0.72);
            let w = Wants { at: Vec3::from(it.translation) + a * (21.0 - 5.0 * near) + Vec3::Y * 1.2 * c.sway(0.5, 0.1), turn: both(Vec3::NEG_Y, Vec3::X, -a, Vec3::Z) * Quat::from_rotation_y(0.5 * (c.since() * 1.3).sin() * near), out: 9.5 - 5.2 * near };
            let off = astride(l, &it, mine, 13.0 * c.over(0.04, 0.18, 0.84, 0.97), 5.0 * c.over(0.0, 0.06, 0.94, 1.0));
            off.to(w, c.over(0.10, 0.32, 0.74, 0.92))
        }
        PASS => {
            // the one in the middle keeps it, and lets it slip through its fingers as far as the other end; one lets go behind it, and one is there before it
            let (from, to) = if two == 0 { (ARMPIT, HIPS) } else { (HIPS, ARMPIT) };
            if i == 1 {
                astride(l, &it, from + (to - from) * c.from(0.30, 0.64), 0.0, 0.7 * c.over(0.28, 0.34, 0.60, 0.66))
            } else if has {
                astride(l, &it, to, 13.0 * c.from(0.24, 0.40), 4.0 * c.from(0.18, 0.26)).to(free, c.from(0.30, 0.74))
            } else {
                free.to(astride(l, &it, from, 12.0 * (1.0 - c.from(0.44, 0.68)), 4.0 * (1.0 - c.from(0.66, 0.74))), c.from(0.20, 0.64))
            }
        }
        DROP if q.by == i => {
            if legs {
                // by the hips, and it does not let go before all of it is in there that will go
                return astride(l, &it, mine + (0.84 - mine) * c.from(0.08, 0.30), 0.0, 5.0 * c.from(0.78, 0.82));
            }
            let hold = astride(l, &it, mine + (0.46 - mine) * c.from(0.08, 0.30), 14.0 * c.from(0.41, 0.48), 5.0 * c.from(0.38, 0.42));
            // down before the mouth, and round behind it; and with the flat of the hand
            if c.k < 0.41 { hold } else { hold.to(round(l, i), c.from(0.42, 0.50)).to(shoves(l, i, c.from(LOOSE + 0.06, IN)), c.from(0.49, 0.575)) }
        }
        // (as far as its arm is long)
        DROP if q.other == i => astride(l, &it, mine, 13.0 * c.from(0.14, 0.28), 4.0 * c.from(0.09, 0.15)).to(free, c.from(0.18, 0.56)),
        _ => free,
    }
}
/// On its way round the lower end of a trunk that lies before a mouth.
fn round(l: &Cargo, i: usize) -> Wants {
    let (m, _) = laid(l, i, MOUTH[i]);
    Wants { at: m + Vec3::new(0.0, 24.0, -long(l) * 0.5 - 12.0), turn: both(Vec3::NEG_Y, Vec3::X, Vec3::new(0.0, -0.7, 0.7), Vec3::X), out: 11.0 }
}
/// The palm against the end of it: `k` of the way in.
fn shoves(l: &Cargo, i: usize, k: f32) -> Wants {
    let (m, _) = laid(l, i, MOUTH[i] + (46.0 - MOUTH[i]) * k);
    Wants { at: m - Vec3::Z * (long(l) * 0.5 + 6.6), turn: both(Vec3::NEG_Y, Vec3::X, Vec3::Z, Vec3::X), out: (l.hip[0] + 3.0) * 1.42 + 1.0 }
}
/// One finger against the other, and that was that.
fn wiping(c: &Cue, i: usize, free: Wants) -> Wants {
    let k = c.over(0.0, 0.2, 0.8, 1.0);
    free.to(Wants { at: Vec3::new(AT[i] - 6.0, 58.0, -6.0), turn: Quat::from_rotation_x(0.35), out: 4.6 + 1.3 * (c.since() * 17.0).sin() }, k)
}
fn wants(c: &Cue, l: &Cargo, i: usize) -> Wants {
    if headless(l) {
        return bears(c, l, i);
    }
    let b = &c.beat;
    let q = About::of(b);
    let free = idling(c, i);
    let Some(it) = thing(c, l) else {
        // it has just let go, or it wipes its fingers, one against the other
        if b.what == WIPE && q.by == i {
            return wiping(c, i, free);
        }
        return if b.what == DROP && q.by == i { letting(c, l, i, q.how).to(free, c.from(LOOSE + 0.08, 1.0)) } else { free };
    };
    let along = slips(c, l, i);
    let has = |it: &Affine3A, how: usize, out: f32, off: f32| {
        let g = *it * grasp(l, how, along);
        let turn = Quat::from_mat3a(&g.matrix3).normalize();
        Wants { at: g.transform_point3(Vec3::Y * off), turn, out }
    };
    // (the one who is given it has it another way)
    let how = if b.what == PASS && q.other == i { taken(l, q.how, q.by, i) } else { q.how };
    let shut = girth(l, how);
    let open = (shut + 5.0).min(16.9);
    let free = clear(l, &it, free);
    match b.what {
        RIDE if q.by == i => {
            // it has seen it coming, and goes to meet it
            let k = c.from((1.0 - 1.5 / b.secs).max(0.0), 1.0);
            free.to(has(&it, ABOVE, open, 15.0), 0.92 * k)
        }
        TAKE if q.by == i => {
            let k = c.from(0.0, OFF - 0.08);
            let w = has(&it, ABOVE, open + (shut - open) * c.from(OFF - 0.12, OFF + 0.02), 15.0 * (1.0 - k));
            if c.k < 0.2 { free.to(w, 0.92 + 0.08 * c.from(0.0, 0.2)) } else { w }
        }
        TURN | HUSH | WAVER if q.by == i => has(&it, q.how, shut, 0.0),
        LOOK if q.by == i => has(&it, q.how, shut, 0.0),
        LOOK if q.other == i => {
            // the palm, close to it, and round it, first from one side and then from the other
            let mid = it.transform_point3(Vec3::Y * if l.sort == Sort::Head { l.head[0] * 0.55 } else { 0.0 });
            let way = (AT[i] - AT[q.by]).signum();
            let r = if l.sort == Sort::Cube { 13.0 + l.half.x.max(l.half.z) } else { 17.0 + l.half.max_element().min(8.0) * 0.4 } - 2.0 * c.voice.min(1.0);
            // (what is wide it looks at from the end of it)
            let (a, by) = if l.sort == Sort::Cube { (66.0, 16.0) } else if l.half.y > 15.0 { (30.0, 16.0) } else { (36.0, 22.0) };
            let a = (way * (a + by * (c.from(0.2, 0.85) * TAU).sin())).to_radians();
            let from = Vec3::new(a.sin(), 0.10 + if l.half.y > 15.0 { 0.05 } else { 0.22 } * (c.since() * 2.1).sin(), -a.cos()).normalize();
            let k = c.over(0.02, 0.26, 0.80, 1.0);
            // (up to it, and away from it again to its own side, before it goes anywhere)
            let off = Vec3::new(way * 12.0, 2.0, 4.0) * (1.0 - c.over(0.24, 0.38, 0.68, 0.82));
            free.to(Wants { at: mid + from * r + off, turn: both(Vec3::NEG_Y, Vec3::X, -from, Vec3::X), out: 12.6 }, k)
        }
        PASS if q.by == i => {
            if c.k < 0.60 { return has(&it, q.how, shut + (open - shut) * c.from(0.54, 0.60), 0.0); }
            let at = handed(&home(c, l, i), &home(c, l, q.other));
            away(l, &at, q.how, along, c.from(0.60, 0.73)).to(free, c.from(if q.how == BEHIND { 0.74 } else { 0.66 }, 1.0))
        }
        PASS if q.other == i => {
            // it waits for it over the place, or beside it, and shuts on it when it is there
            let at = if c.k < 0.5 { handed(&home(c, l, q.by), &home(c, l, i)) } else { it };
            let w = has(&at, how, open + (shut - open) * c.from(0.46, 0.53), 14.0 * (1.0 - c.from(0.34, 0.47)));
            // (round it, if it has to go behind it, and not over it)
            let high = if how == BEHIND { 16.0 * (1.0 - c.from(0.14, 0.32)) } else { 0.0 };
            free.to(Wants { at: w.at + Vec3::Y * high, ..w }, c.from(0.0, 0.32))
        }
        TOSS if q.by == i => {
            if c.k < THROWN { return has(&it, ABOVE, shut + (open - shut) * c.from(THROWN - 0.05, THROWN), 0.0); }
            let way = (AT[q.other] - AT[i]).signum();
            let from = if l.sort == Sort::Limb { Affine3A::from_translation(Vec3::new(way * 12.0, 0.0, 0.0)) * home(c, l, i) } else { swung(l, &home(c, l, i), way, 1.0) };
            has(&from, ABOVE, open, 5.0 * c.from(THROWN, THROWN + 0.10)).to(free, c.from(THROWN + 0.14, 0.98))
        }
        TOSS if q.other == i => {
            // its hand is there before the thing is
            let way = (AT[i] - AT[q.by]).signum();
            if c.k < CAUGHT {
                let to = if l.sort == Sort::Limb { Affine3A::from_translation(Vec3::new(-way * 11.0, -3.0, 0.0)) * home(c, l, i) } else { swung(l, &home(c, l, i), -way, 1.0) };
                let off = if l.sort == Sort::Limb { 7.0 } else { 3.0 } * (1.0 - c.from(CAUGHT - 0.10, CAUGHT));
                free.to(has(&to, ABOVE, open, off), c.from(0.04, 0.44))
            } else {
                has(&it, ABOVE, open + (shut - open) * c.from(CAUGHT, CAUGHT + 0.05), 0.0)
            }
        }
        DROP if q.by == i => if c.k < LOOSE { has(&it, q.how, shut + (open - shut) * c.from(LOOSE - 0.05, LOOSE), 0.0) } else { letting(c, l, i, q.how).to(free, c.from(LOOSE + 0.08, 1.0)) },
        _ => free,
    }
}
/// It has put it down before the mouth, and lets go.
fn letting(c: &Cue, l: &Cargo, i: usize, how: usize) -> Wants {
    away(l, &sill(l, i, brink(l, i, how)), how, 0.0, c.from(LOOSE, LOOSE + 0.18))
}
/// Off it again, backwards, the way it came.
fn away(l: &Cargo, it: &Affine3A, how: usize, along: f32, k: f32) -> Wants {
    let g = *it * grasp(l, how, along);
    Wants { at: g.transform_point3(Vec3::Y * 15.0 * k), turn: Quat::from_mat3a(&g.matrix3).normalize(), out: (girth(l, how) + 5.0).min(16.9) }
}
/// A hand that has nothing to do with it gets out of its way, if it is one of the high ones that comes by down there: nobody is brushed by accident.
fn clear(l: &Cargo, it: &Affine3A, w: Wants) -> Wants {
    let (mid, wide, high) = match l.sort {
        Sort::Body => (it.transform_point3(Vec3::NEG_Y * long(l) * 0.5), long(l) * 0.5, l.half.z),
        Sort::Head => (it.transform_point3(Vec3::Y * l.head[0] * 0.5), l.head[1] * 0.5, l.head[0] * 0.5 + 2.0),
        Sort::Limb => (it.translation.into(), l.half.y, l.half.x),
        _ => (it.translation.into(), l.half.x, l.half.y),
    };
    let near = ease((1.0 - ((mid.x - w.at.x).abs() - wide - 12.0) / 18.0).clamp(0.0, 1.0)) * (1.0 - ease(((mid.z - 6.0) / 16.0).clamp(0.0, 1.0)));
    // (and it opens, as one lifts one's fingers off a table when something is pushed past)
    let up = (mid.y + high + 23.0 - w.at.y).max(0.0);
    Wants { at: w.at + Vec3::Y * near * up.min((TOP - w.at.y).max(0.0)), out: w.out + (15.0 - w.out) * near * (up / 10.0).min(1.0), ..w }
}

/// Had that one got hold of it when the last beat was over, and has it still?
fn keeps(l: &Cargo, was: &Beat, b: &Beat, i: usize) -> bool {
    let (p, q) = (About::of(was), About::of(b));
    let two = |q: &About| { let n = q.by.min(q.other); i == n || i == n + 1 };
    let had = match was.what {
        TAKE | TURN | LOOK | HUSH | WAVER => if headless(l) { two(&p) } else { p.by == i },
        // (it is with the next two then)
        PASS if headless(l) => i == 1 || !two(&p),
        PASS | TOSS => p.other == i,
        _ => false,
    };
    had && matches!(b.what, TURN | LOOK | HUSH | WAVER | PASS | TOSS | DROP) && if headless(l) { two(&q) } else { q.by == i }
}
/// The three arms of one of them put its plate there. (Each is a crank that turns in its own plane, and a pair of rods: the knee of it is where a circle round
/// the shoulder and a ball round the plate meet, on the outer side.)
fn spin(j: &mut Joints, i: usize, to: Vec3) {
    let (o, w0) = (base(i), plate(i));
    j.slide(PLATE[i], to - w0);
    for n in 0..3 {
        let u = spoke(n);
        let end = to + u * WIDE[1];
        let d = end - (o + u * WIDE[0]);
        let (x, y) = (d.dot(u), -d.y);
        let k = (LONG[0] * LONG[0] + d.length_squared() - LONG[1] * LONG[1]) / (2.0 * LONG[0]);
        let a = y.atan2(x) - (k / x.hypot(y).max(0.1)).clamp(-1.0, 1.0).acos();
        j.turn(UPPER[i][n], Vec3::Y.cross(u), a.to_degrees() - DRAWN);
        let a0 = DRAWN.to_radians();
        let along = (w0 + u * WIDE[1]) - (o + u * (WIDE[0] + LONG[0] * a0.cos()) - Vec3::Y * LONG[0] * a0.sin());
        j.aim(ROD[i][n], along, end, 1.0);
    }
}

/// A hand at the edge: where its wrist is, which way the fingers go and which way the back of it looks; how far they are bent; and how much it drums.
#[derive(Clone, Copy)]
struct Lies {
    at: Vec3,
    way: Vec3,
    back: Vec3,
    bent: f32,
    drums: f32,
}
impl Lies {
    fn to(self, o: Lies, k: f32) -> Lies {
        Lies { at: self.at.lerp(o.at, k), way: self.way.lerp(o.way, k).normalize_or(o.way), back: self.back.lerp(o.back, k).normalize_or(o.back), bent: self.bent + (o.bent - self.bent) * k, drums: self.drums + (o.drums - self.drums) * k }
    }
}
fn at_the_edge(c: &Cue, l: Option<&Cargo>, i: usize) -> Lies {
    let x = AT[i] + EDGE[0];
    let n = i as f32 * 0.41;
    let rest = Lies { at: Vec3::new(x + 1.6 * c.sway(0.06, n), 32.4, -24.0), way: Vec3::new(0.10 * c.sway(0.08, n), -0.13, 1.0).normalize(), back: Vec3::Y, bent: 6.0, drums: 1.0 };
    let b = &c.beat;
    // whoever comes to stand there: it stops drumming, and turns over, and lies there open
    let near = c.eye.map_or(0.0, |e| (1.0 - ((e.x - x).abs() - 10.0) / 22.0).clamp(0.0, 1.0) * (1.0 - (-e.z - 70.0) / 60.0).clamp(0.0, 1.0) * ((-e.z - 30.0) / 14.0).clamp(0.0, 1.0)) * heeds(c);
    let rest = match c.eye {
        Some(e) if near > 0.0 => {
            // (over its side, not through itself)
            let half = Lies { at: Vec3::new(x + 2.0, 35.0, -28.0), way: Vec3::new(-1.0, 0.0, -0.1).normalize(), back: Vec3::new(0.0, 0.5, 1.0).normalize(), bent: 10.0, drums: 0.0 };
            let open = Lies { at: Vec3::new(x + 2.0, 33.4, -30.0), way: Vec3::new(((e.x - x) * 0.012).clamp(-0.4, 0.4), 0.10, -1.0).normalize(), back: Vec3::NEG_Y, bent: 14.0 + 5.0 * c.sway(0.22, n), drums: 0.0 };
            let k = ease(near);
            if k < 0.5 { rest.to(half, k * 2.0) } else { half.to(open, k * 2.0 - 1.0) }
        }
        _ => rest,
    };
    let Some(l) = l else { return rest };
    let q = About::of(b);
    let Some(it) = thing(c, l) else { return rest };
    let trunk = headless(l);
    let o = if trunk { it.transform_point3(Vec3::NEG_Y * long(l) * 0.5) } else { it.translation.into() };
    match b.what {
        RIDE | TAKE if (o.x - x).abs() < 26.0 => {
            // as it goes by it is touched: only with the tips, only for as long as it takes
            let low = if trunk { 26.2 + l.half.z } else { on_belt(l, 0.0).translation.y };
            let on = ease(((1.0 - (o.x - x).abs() / 26.0) * 1.6).clamp(0.0, 1.0)) * (1.0 - ease(((o.y - low - 1.0) / 10.0).clamp(0.0, 1.0)));
            let high = match l.sort { Sort::Head => 7.0, Sort::Body => 1.0, _ => l.half.x.min(l.half.y) * 0.5 };
            let to = o + Vec3::new(0.0, high, -(match l.sort { Sort::Head => l.head[1] * 0.5, Sort::Limb => l.half.x, Sort::Body => l.shoulder[0], _ => l.half.z * 1.12 + 0.9 } + 12.6));
            rest.to(Lies { at: to + Vec3::Y * 1.0, way: Vec3::new(0.12, -0.10, 1.0).normalize(), back: Vec3::Y, bent: 8.0, drums: 0.15 }, on)
        }
        HUSH if q.by == i => {
            // up from below, flat over the mouth, and the fingers close. The eyes stay free
            let k = c.over(0.04, 0.30, 0.82, 1.0);
            let m = it.transform_point3(Vec3::new(-0.6, l.head[0] * 0.24, -l.head[1] * 0.5));
            let over = Lies { at: m + Vec3::new(-1.6, -7.8, -4.2), way: Vec3::new(0.20, 0.96, 0.14).normalize(), back: Vec3::NEG_Z, bent: 4.0 + 12.0 * c.from(0.26, 0.42) - 8.0 * c.from(0.8, 0.9), drums: 0.0 };
            let half = Lies { at: Vec3::new(x + 5.0, 40.0, -26.0), way: Vec3::new(0.2, 0.7, 0.6).normalize(), back: Vec3::new(0.0, 0.6, -0.7).normalize(), bent: 4.0, drums: 0.0 };
            if k < 0.4 { rest.to(half, ease(k / 0.4)) } else { half.to(over, ease((k - 0.4) / 0.6)) }
        }
        LOOK if q.by == i && l.sort != Sort::Cube => {
            // it helps: a finger under the chin, or it lifts the hand that hangs there, or what is left of a neck
            let k = c.over(0.2, 0.44, 0.70, 0.94);
            let at = match l.sort { Sort::Head => it.transform_point3(Vec3::new(-2.0, 0.6, -l.head[1] * 0.42)), Sort::Body => it.transform_point3(Vec3::new(0.0, -5.0, 0.0)) - Vec3::Y * l.half.z * 0.8, _ => it.transform_point3(Vec3::Y * l.half.y * 0.5) };
            rest.to(Lies { at: at + Vec3::new(-2.0, -8.6, -8.4), way: Vec3::new(0.16, 0.62, 0.76).normalize(), back: Vec3::new(0.0, 0.7, -0.6).normalize(), bent: 10.0, drums: 0.0 }, k)
        }
        // (whoever says something while they are held up can see a hand come up from the edge, a little way, and wait)
        TURN | PASS | WAVER if l.sort == Sort::Head && l.awake && q.by == i => rest.to(Lies { at: Vec3::new(x + 6.0, 41.0, -25.0), way: Vec3::new(0.24, 0.80, 0.56).normalize(), back: Vec3::new(0.0, 0.5, -0.8).normalize(), bent: 6.0, drums: 0.0 }, 0.7 * c.voice.min(1.0)),
        _ => rest,
    }
}

/// How far each of the mouths is open, and what is in front of it: 0..1.
fn gapes(c: &Cue, l: Option<&Cargo>, i: usize) -> f32 {
    let q = About::of(&c.beat);
    let slow = c.sway(0.11, i as f32 * 0.4);
    let idle = [0.16 + 0.10 * slow, 0.0, 0.10 + 0.06 * slow][i];
    // (a lid blinks)
    let idle = if i == 0 { let x = (c.now * 0.19 + 0.2).fract(); idle + 0.55 * hump(((x - 0.62) / 0.1).clamp(0.0, 1.0)) } else { idle };
    if l.is_none() || q.by != i {
        return idle;
    }
    match c.beat.what {
        // (a trunk comes neck first, and all of that has to be out of the way before it is there)
        DROP => idle + (1.0 - idle) * if l.is_some_and(headless) { c.over(0.02, 0.18, 0.82, 0.92) } else { c.over(0.06, 0.30, 0.82, 0.92) },
        WAVER => idle + (0.92 - idle) * c.over(0.02, 0.24, 0.82, 1.0),
        // and afterwards: it shuts tight, twice; it licks its lips; it chews
        WIPE => match i { 0 => idle * c.from(0.6, 1.0), 2 => idle + 0.34 * (c.since() * 8.4).sin().max(0.0) * (1.0 - c.from(0.5, 0.9)), _ => idle },
        _ => idle,
    }
}

fn pose(c: &Cue, j: &mut Joints) {
    let some = c.load.filter(theirs);
    let b = c.beat;
    let q = About::of(&b);
    // ---- the belt goes, whatever anybody does
    j.slide(BELT, Vec3::X * (c.t * PACE).rem_euclid(PITCH));
    for id in ROLL {
        j.turn(id, Vec3::Z, -(c.t * PACE / 4.4).to_degrees());
    }
    // (and something that got caught in it goes round with it: over the top, down, back underneath, and up again)
    let run = 2.0 * 188.0 + 2.0 * PI * 5.0;
    let s = (c.t * PACE + 40.0).rem_euclid(run);
    let (at, turn) = if s < 188.0 { (Vec3::new(-94.0 + s, 26.4, 0.0), 0.0) } else if s < 188.0 + PI * 5.0 { let a = (s - 188.0) / 5.0; (Vec3::new(94.0 + a.sin() * 5.0, 21.4 + a.cos() * 5.0, 0.0), -a) } else if s < 376.0 + PI * 5.0 { (Vec3::new(94.0 - (s - 188.0 - PI * 5.0), 16.4, 0.0), -PI) } else { let a = (s - 376.0 - PI * 5.0) / 5.0; (Vec3::new(-94.0 - a.sin() * 5.0, 21.4 - a.cos() * 5.0, 0.0), -PI - a) };
    j.slide(LOST, at - LOST_AT).turn(LOST, Vec3::Z, turn.to_degrees());

    // ---- the three over it
    for i in 0..3 {
        let mut w = match some { Some(l) => wants(c, &l, i), None => idling(c, i) };
        // (from one thing to the next without a stop; and whatever is in it goes along with it as it is. Back to where they rest is seen to elsewhere: `Rig::posed`)
        let share = if b.what == IDLE { 1.0 } else { c.from(0.0, (0.55 / b.secs).min(0.5)) };
        if share < 1.0 && c.was != b && !some.is_some_and(|l| keeps(&l, &c.was, &b, i)) {
            let was = Cue { beat: c.was, k: 1.0, ..*c };
            let from = match some { Some(l) => wants(&was, &l, i), None => idling(&was, i) };
            if (from.at - w.at).length() > 0.5 { w = from.to(w, share); }
        }
        w.at.y = w.at.y.min(TOP);
        spin(j, i, w.at + Vec3::Y * 5.0);
        j.face(HAND[i], w.turn, 1.0);
        let lean = |out: f32| ((out - 3.6) / 15.4).clamp(-0.3, 0.86).asin().to_degrees();
        for (n, f) in FINGER[i].into_iter().enumerate() {
            let a = (45.0 + 90.0 * n as f32).to_radians();
            // outward about the edge of the palm
            let axis = Vec3::new(-a.cos(), 0.0, a.sin());
            let play = if w.out > 8.0 { 3.0 * c.sway(0.83, n as f32 * 0.29 + i as f32 * 0.11) } else { 0.0 };
            j.turn(f[0], axis, lean(w.out) + play);
            j.turn(f[1], axis, -0.22 * lean(w.out) - play * 1.3);
        }
    }
    // ---- and the three at the edge of it
    for i in 0..3 {
        let mut w = at_the_edge(c, some.as_ref(), i);
        let share = if b.what == IDLE { 1.0 } else { c.from(0.0, (0.5 / b.secs).min(0.5)) };
        if share < 1.0 && c.was != b {
            w = at_the_edge(&Cue { beat: c.was, k: 1.0, ..*c }, some.as_ref(), i).to(w, share);
        }
        j.reach(ARM[i], w.at, Vec3::new(-1.0, 0.16, -0.12));
        j.face(ARM[i][2], both(Vec3::Z, Vec3::Y, w.way, w.back), 1.0);
        for (n, f) in TIP[i].into_iter().enumerate() {
            // from the little finger to the thumb, and a rest, and again; and sometimes not
            let beat = c.t * 0.52 + i as f32 * 0.31;
            let on = if crate::rng::hash01(beat.floor() as i64 as u64, &[i as i64, 77]) > 0.24 { 1.0 } else { 0.0 };
            let x = beat.fract() * 5.2 - (3 - n) as f32 * 0.42;
            let up = if (0.0..1.0).contains(&x) { hump(x) } else if (2.2..3.2).contains(&x) { 0.7 * hump(x - 2.2) } else { 0.0 } * w.drums * on * if n == 0 { 0.5 } else { 1.0 };
            let sway = 1.4 * c.sway(0.33, n as f32 * 0.23 + i as f32 * 0.4);
            let axis = if n == 0 { Vec3::new(0.35, -0.2, 0.9).normalize() } else { Vec3::NEG_X };
            let s = if n == 0 { -1.0 } else { 1.0 };
            j.turn(f[0], axis, s * (24.0 * up - w.bent - sway));
            j.turn(f[1], axis, s * (-10.0 * up - w.bent * 1.5 + sway));
        }
    }

    // ---- the mouths
    let g: [f32; 3] = std::array::from_fn(|i| gapes(c, some.as_ref(), i));
    j.turn(LID[0], Vec3::X, 64.0 * g[0]).turn(LID[1], Vec3::X, -50.0 * g[0]);
    let dropping = some.is_some() && b.what == DROP;
    let z = some.and_then(|l| thing(c, &l)).map_or(46.0, |m| m.translation.z);
    // (the cushion comes out for them, and takes them in)
    let mine = |i: usize| dropping && q.by == i;
    let out = if mine(0) { let far = 34.0 - 8.0 * c.from(0.10, 0.42); if c.k < LOOSE + 0.06 { far } else { far.max(z.min(46.0)) - 12.0 * c.from(0.84, 1.0) } } else { 34.0 };
    // (and gives way under whatever has no neck to stand on)
    let low = some.filter(|_| mine(0)).map_or(0.0, |l| thick(&l) - over(&l)) * c.over(0.06, 0.30, 0.9, 1.0);
    j.slide(CUSHION, Vec3::new(0.0, -low, out - 34.0));
    // the tongue: out over the edge of the belt, under it, and in again; and round its lips
    let lick = if b.what == WIPE && q.by == 1 && some.is_some() { c.over(0.0, 0.2, 0.7, 0.95) } else { 0.0 };
    let taste = 0.5 + 0.5 * c.sway(0.09, 0.3);
    let far = if mine(1) { if c.k < LOOSE + 0.06 { 14.0 * c.from(0.08, 0.42) } else { 14.0 * (1.0 - c.from(LOOSE + 0.06, IN)) } } else if some.is_some() && b.what == WAVER && q.by == 1 { 11.0 * c.over(0.1, 0.36, 0.8, 1.0) } else { 3.0 * taste * taste + 7.0 * lick };
    j.slide(TONGUE[0], Vec3::new(5.0 * lick * (c.since() * 5.0).sin(), 0.0, -far));
    j.turn(TONGUE[1], Vec3::X, -9.0 * taste + 36.0 * lick * (c.since() * 5.0).cos() - if mine(1) { 12.0 * c.over(0.2, 0.5, 0.56, 0.8) } else { 0.0 });
    let grind = if some.is_none() { 0.4 * c.sway(0.7, 0.0).max(0.0) } else { 0.0 };
    j.turn(JAW[0], Vec3::X, 44.0 * g[2] - grind).turn(JAW[1], Vec3::X, -34.0 * g[2] + grind);
    for (i, id) in COUNT.into_iter().enumerate() {
        j.turn(id, Vec3::X, 36.0 * if mine(i) { thud((c.k - 0.84) / 0.12) } else { 0.0 } + 0.6 * c.sway(0.05, i as f32));
    }
}

fn hold(c: &Cue, _: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load.filter(|l| hand == 0 && theirs(l))?;
    Some(Grip::new(thing(c, &l)?))
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let run = 0.3 + 0.7 * c.run;
    for x in LAMPS {
        out.push(Fx { what: Stuff::Glow, at: Vec3::new(x, 85.0, -24.0), way: Vec3::X * 105.0, much: 0.9 * run, hue: 0xFFF4DC });
    }
    let Some(l) = c.load.filter(theirs) else { return };
    let q = About::of(&c.beat);
    if c.is(LOOK) {
        // the glass in a palm has its own light
        let palm = if headless(&l) { q.by } else { q.other };
        out.push(Fx { what: Stuff::Glow, at: j.grip(HAND[palm]).transform_point3(Vec3::NEG_Y * 9.0), way: Vec3::X * 46.0, much: 0.8 * c.over(0.1, 0.3, 0.8, 0.95), hue: 0xF4FAFF });
    }
    if c.is(DROP) && c.k > 0.8 {
        match q.by {
            0 => {}
            1 => out.push(Fx { what: Stuff::Drip, at: Vec3::new(AT[1] + 6.0, 27.0, 30.0), way: Vec3::NEG_Y * 20.0, much: 0.8, hue: 0x6A4038 }),
            _ => {
                out.push(Fx { what: Stuff::Sparks, at: Vec3::new(AT[2], 39.0, 26.0), way: Vec3::new(4.0, 10.0, -26.0), much: 0.7 * (1.0 - (c.k - 0.8) * 5.0).max(0.0), hue: 0xFFC070 });
                out.push(Fx { what: Stuff::Dust, at: Vec3::new(AT[2], 36.0, 28.0), way: Vec3::new(0.0, 8.0, -22.0), much: 0.7, hue: 0x9A9088 });
            }
        }
    }
    if c.is(WIPE) && q.by == 2 && c.k < 0.6 {
        out.push(Fx { what: if l.sort == Sort::Limb || l.sort == Sort::Head { Stuff::Shards } else { Stuff::Dust }, at: Vec3::new(AT[2], 37.0, 25.0), way: Vec3::new(2.0, -14.0, -10.0), much: 0.8 * (c.since() * 8.4).sin().max(0.0), hue: 0xA8A090 });
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        RIDE => &[Heard(0.30, "drum_fingers", 0.3), Heard(0.80, "servo", 0.4)],
        TAKE => &[Heard(0.02, "servo", 0.5), Heard(0.40, "click", 0.6), Heard(0.60, "servo", 0.4)],
        TURN => &[Heard(0.05, "servo", 0.4), Heard(0.50, "servo", 0.4)],
        LOOK => &[Heard(0.05, "servo", 0.3), Heard(0.30, "aperture", 0.5), Heard(0.62, "aperture", 0.4)],
        HUSH => &[Heard(0.10, "servo", 0.2), Heard(0.30, "cloth", 0.5)],
        PASS => &[Heard(0.08, "servo", 0.4), Heard(0.50, "click", 0.5), Heard(0.58, "click", 0.4), Heard(0.70, "servo", 0.3)],
        TOSS => &[Heard(0.14, "servo", 0.6), Heard(0.36, "swish", 0.6), Heard(0.67, "click", 0.7)],
        WAVER => &[Heard(0.10, "servo", 0.4), Heard(0.40, "creak_lid", 0.3), Heard(0.70, "servo", 0.4)],
        DROP => match b.arg & 3 {
            0 => &[Heard(0.05, "servo", 0.4), Heard(0.14, "creak_lid", 0.4), Heard(0.54, "cloth", 0.4), Heard(0.88, "creak_lid", 0.5)],
            1 => &[Heard(0.05, "servo", 0.4), Heard(0.12, "wet_pull", 0.4), Heard(0.60, "wet_pull", 0.7)],
            _ => &[Heard(0.05, "servo", 0.4), Heard(0.12, "ratchet", 0.4), Heard(0.86, "clash", 0.8)],
        },
        WIPE => match b.arg & 3 { 0 => &[Heard(0.10, "cloth", 0.3)], 1 => &[Heard(0.10, "wet_pull", 0.3), Heard(0.50, "wet_pull", 0.2)], _ => &[Heard(0.05, "crunch", 0.7), Heard(0.34, "crunch", 0.6), Heard(0.62, "gravel", 0.4)] },
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::PICKER,
    draw: frame,
    calls: "the pickers",
    says: "Six hands and three mouths. The belt does not stop for them, and they have never yet let anything go by.",
    ways: &[
        Way { calls: "sort", says: "Heads to be kept, arms and legs to be hung up, and the rest down. A touch is enough.", plan: sort },
        Way { calls: "sort, and look twice", says: "Everything is shown round and held up to the glass before it goes. It goes all the same.", plan: look_twice },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("belt_run", 0.4)),
    places: 0,
    ports: &[Port { at: [-104.0, 29.0, 0.0], way: [1.0, 0.0, 0.0] }, Port { at: [-48.0, 34.0, 46.0], way: [0.0, 0.0, 1.0] }, Port { at: [8.0, 34.0, 46.0], way: [0.0, 0.0, 1.0] }, Port { at: [64.0, 34.0, 46.0], way: [0.0, 0.0, 1.0] }],
    solid: &[[-98.0, 0.0, -21.0, 98.0, 30.0, 21.0], [-98.0, 0.0, 26.0, 98.0, 62.0, 43.0], [-97.0, 0.0, -41.0, -85.0, 100.0, -28.0], [85.0, 0.0, -41.0, 97.0, 100.0, -28.0]],
}];
