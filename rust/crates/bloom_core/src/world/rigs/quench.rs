//! The bath.
//!
//! A trough of brick, and the water in it is black. Behind it something kneels, with its hands on the edge, as one kneels to wash somebody; it has a neck
//! as long as the trough, and tongs where a mouth would be, and an eye between its ribs. Whatever comes along the belt hot it takes, and holds it under
//! until it has done screaming, and holds it up, and looks, and holds it under again.
//!
//! Now and then it is given somebody. It does the same with them. It has a string of beads, and it counts.
//!
//! There is a pane in the front of the trough, low down, so that one can see how the work is coming on. There is also something that lives on the bottom.
//! Nobody has seen more of it than an arm. It does no harm: it lies there, and it stirs when nobody has touched the water; and if somebody stands at the
//! pane it comes and lays its hand against the glass. And when there is somebody down there with it, it takes theirs, and holds that, for as long as it lasts.

use super::shapes::{Skin, IVORY, OILED, RUB};
use crate::color::Rgb;
use crate::droid::Seat;
use crate::rng::Rng;
use crate::world::goods::{hx, LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// ---- the beats
const GRAB: u8 = 1;
const OVER: u8 = 2;
const DIP: u8 = 3;
const UNDER: u8 = 4;
const COUNT: u8 = 5;
const UP: u8 = 6;
const LOOK: u8 = 7;
const DRIP: u8 = 8;
const LAY: u8 = 9;
const HOME: u8 = 10;

// ---- the joints
const NECK: [u8; 3] = [1, 2, 3];
const JAW: [u8; 2] = [4, 5];
const EYE: u8 = 6;
const LID: [u8; 2] = [7, 8];
const CHEST: u8 = 9;
/// what lives down there: a shoulder that nobody has seen, an elbow, a wrist, and five fingers
const ARM: [u8; 3] = [10, 11, 12];
const FINGER: u8 = 13;
const WATER: u8 = 20;
const RING: [u8; 2] = [21, 22];
const TAP: u8 = 23;
const TENDON: [u8; 2] = [24, 25];
const ELBOW: [[u8; 3]; 2] = [[26, 27, 28], [29, 30, 31]];
const BEAD: u8 = 40;
const BEADS: u8 = 11;
const BUBBLE: u8 = 60;
const BUBBLES: u8 = 8;

/// How high the water stands, and the edge of the brick; how deep it is.
const LEVEL: f32 = 32.0;
const EDGE: f32 = 37.0;
const BED: f32 = 3.0;
/// The middle of the pane, and half of it.
const PANE: Vec3 = Vec3::new(0.0, 18.0, -30.5);
const WIDE: [f32; 2] = [18.0, 9.5];
/// Where the neck begins, its middle and its end as they are drawn; and so far under that the tongs take hold.
const FROM: [[f32; 3]; 3] = [[0.0, 100.0, 34.0], [0.0, 131.0, -10.0], [0.0, 80.0, -28.0]];
const BITE: f32 = 20.0;
/// Where the belt brings something, and where the other takes it on.
const IN: Vec3 = Vec3::new(-72.0, 30.0, 0.0);
const OUT: Vec3 = Vec3::new(72.0, 30.0, 0.0);
/// Where the arm on the bottom comes out of the wall, and its elbow and its wrist as it is drawn.
const HOLE: [[f32; 3]; 3] = [[34.0, 7.0, 14.0], [18.0, 6.0, -12.0], [-10.0, 6.0, -2.0]];
/// Where the bubbles come from, as they are drawn.
const BREATH: Vec3 = Vec3::new(20.0, 21.6, -4.0);
/// Skin that has never been out of the water.
const PALE: Rgb = Rgb(0xBC, 0xCC, 0xC8);

/// How a bar that runs that way has to be turned about itself so that its first width lies level: `M::taper` begins from wherever the shortest turn takes it.
fn along(way: Vec3) -> f32 {
    let w = way.normalize_or(Vec3::X);
    let q = Quat::from_rotation_arc(Vec3::Y, w);
    let level = w.cross(Vec3::Y).normalize_or(Vec3::X);
    (-level.dot(q * Vec3::Z)).atan2(level.dot(q * Vec3::X)).to_degrees()
}
/// One picture over everything drawn since `from`, as if it were laid on it from above.
fn flat(m: &mut M, from: usize, big: f32) {
    for q in &mut m.q[from..] {
        q.uv = q.p.map(|v| Vec2::new(v.x, v.z) / big);
    }
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    let on = f > 0.5;
    trough(m, &k);
    bottom(m, &k, on);
    kneeler(m, &k);
    neck(m, &k, on);
    left_there(m, &k);
}

/// Four walls of brick with a pane in the front one, and a board at each end for what runs off.
fn trough(m: &mut M, k: &Skin) {
    m.b(0.0, 0.0, 0.0, 134.0, 1.6, 98.0, "scorched");
    let brick = "soot_brick";
    // the front, round the pane
    let (x, w) = (PANE.x, WIDE[0]);
    m.b(x - w - (56.0 - w) * 0.5, 1.0, -30.5, 56.0 - w, 33.0, 7.0, brick);
    m.b(x + w + (56.0 - w) * 0.5, 1.0, -30.5, 56.0 - w, 33.0, 7.0, brick);
    m.b(x, 1.0, -30.5, w * 2.0, PANE.y - WIDE[1] - 1.0, 6.8, brick);
    m.b(x, PANE.y + WIDE[1], -30.5, w * 2.0, 34.0 - PANE.y - WIDE[1], 6.8, brick);
    m.b(0.0, 1.0, 20.5, 112.0, 33.0, 7.0, brick);
    for q in LR {
        m.b(q * 52.5, 1.0, -5.0, 7.0, 33.0, 44.0, brick);
    }
    // its edge: long stones, worn hollow where hands have been, and one of them gone
    for i in 0..9 {
        let a = (i as f32 - 4.0) * 12.6;
        let low = 0.7 * m.s.h(i) + if i == 6 { 1.6 } else { 0.0 };
        m.taper([a - 6.1, 35.0 - low * 0.5, -30.6], [a + 6.1, 35.0 - low * 0.5, -30.6], [9.6, 4.2 - low], [9.6, 4.2 - low * 0.6], 0.0, if i % 3 == 0 { "fire_brick" } else { brick }, hx(0xD8D0C8));
        if i != 2 {
            m.taper([a - 6.1, 35.0, 20.6], [a + 6.1, 35.0, 20.6], [9.4, 4.0], [9.4, 4.0], 0.0, if i % 4 == 1 { "fire_brick" } else { brick }, hx(0xC8C0B8));
        }
    }
    for q in LR {
        for i in 0..4 {
            let z = -5.0 + (i as f32 - 1.5) * 10.8;
            m.taper([q * 52.6, 35.0, z - 5.2], [q * 52.6, 35.0, z + 5.2], [9.4, 4.0], [9.4, 4.0], 0.0, if i == 2 { "fire_brick" } else { brick }, hx(0xD0C8C0));
        }
        // iron round it, and a corner that has been burst and strapped
        for (y, t) in [(6.0, k.joint), (28.0, k.joint)] {
            m.b(q * 56.2, y, -5.0, 1.4, 3.0, 59.0, t);
            m.b(q * 37.6, y + 0.1, -34.3, 38.6, 2.8, 1.4, t);
        }
        m.taper([q * 55.4, 2.0, -33.4], [q * 55.4, 33.0, -33.4], [5.0, 5.0], [4.4, 4.4], 0.0, k.plate, k.coat);
        m.bolts([q * 55.0, 8.0, -36.2], [q * 55.0, 28.0, -36.2], 3, 1.3, [0.0, 0.0, -1.0]);
        // ---- the boards at the ends, with rollers in them, from the belt to the edge
        for z in LR {
            m.taper([q * 57.0, 24.4, z * 15.0], [q * 68.0, 23.6, z * 15.0], [3.0, 5.0], [3.0, 5.0], 0.0, k.plate, k.coat);
            m.horn(&[[q * 66.0, 1.4, z * 14.0], [q * 65.0, 12.0, z * 15.0], [q * 65.6, 23.0, z * 15.0]], &[3.0, 1.9, 2.4], 6, k.bone, k.tint);
        }
        for i in 0..3 {
            let x = q * (58.6 + i as f32 * 4.2);
            m.horn(&[[x, 24.2, -14.0], [x, 24.2, 14.0]], &[1.7], 7, "steel", W);
        }
        m.taper([q * 57.0, 20.6, 0.0], [q * 68.0, 19.4, 0.0], [26.0, 1.0], [26.0, 1.0], 0.0, "rust_plate", W);
    }
    // ---- the pane: as thick as a fist, in a frame with a dozen bolts, and it has run at one corner
    let (x, y, z) = (PANE.x, PANE.y, -34.2);
    for q in LR {
        m.taper([x - WIDE[0] - 1.0, y + q * (WIDE[1] + 1.0), z], [x + WIDE[0] + 1.0, y + q * (WIDE[1] + 1.0), z], [3.0, 3.4], [3.0, 3.4], 0.0, "brass", hx(0x9A8870));
        m.taper([x + q * (WIDE[0] + 1.0), y - WIDE[1] - 1.0, z], [x + q * (WIDE[0] + 1.0), y + WIDE[1] + 1.0, z], [3.4, 3.0], [3.4, 3.0], 0.0, "brass", hx(0x9A8870));
        m.bolts([x - 15.0, y + q * (WIDE[1] + 1.2), z - 1.5], [x + 15.0, y + q * (WIDE[1] + 1.2), z - 1.5], 5, 1.2, [0.0, 0.0, -1.0]);
        // (the corners of it filled, for it was round once)
        for p in LR {
            m.taper([x + q * (WIDE[0] - 1.0), y + p * (WIDE[1] + 0.4), z + 0.4], [x + q * (WIDE[0] + 0.4), y + p * (WIDE[1] - 1.0), z + 0.4], [2.0, 4.6], [2.0, 4.6], 0.0, "brass", hx(0x8A7A64));
        }
    }
    m.film([[x + WIDE[0], y + WIDE[1], -32.6], [x + WIDE[0], y - WIDE[1], -32.6], [x - WIDE[0], y - WIDE[1], -32.6], [x - WIDE[0], y + WIDE[1], -32.6]], "glass", hx(0x8AA89C));
    let lined = m.q.len();
    // inside it is black with what has been let down in there, and a little way in one cannot see much
    let slime = hx(0x3A4A44);
    m.decal([[49.0, 34.0, 16.9], [49.0, BED, 16.9], [-49.0, BED, 16.9], [-49.0, 34.0, 16.9]], "soot_brick", slime);
    for q in LR {
        let (a, b) = if q > 0.0 { (-27.0, 17.0) } else { (17.0, -27.0) };
        m.decal([[q * 48.9, 34.0, a], [q * 48.9, BED, a], [q * 48.9, BED, b], [q * 48.9, 34.0, b]], "soot_brick", slime);
    }
    for q in &mut m.q[lined..] {
        let across = q.n.x.abs() > 0.5;
        q.uv = q.p.map(|v| Vec2::new(if across { v.z } else { v.x }, -v.y) / 32.0);
    }
    for (z, c) in [(-21.0, hx(0x2A4A40)), (-8.0 + 21.0, hx(0x1A3028))] {
        m.decal([[48.8, LEVEL - 0.4, z], [48.8, BED, z], [-48.8, BED, z], [-48.8, LEVEL - 0.4, z]], "water", c);
    }
    // ---- the water
    m.joint(WATER, [0.0, LEVEL, -5.0], |m| {
        // (nobody sees into it from above: there is oil on it, and light on that)
        for (y, t, c) in [(LEVEL - 0.3, "asphalt", hx(0x0E1214)), (LEVEL, "water", hx(0x263236))] {
            let from = m.q.len();
            for i in 0..4 {
                let (a, b) = (-49.0 + i as f32 * 24.5, -49.0 + (i + 1) as f32 * 24.5);
                m.decal([[a, y, 17.0], [b, y, 17.0], [b, y, -27.0], [a, y, -27.0]], t, c);
            }
            flat(m, from, 56.0);
        }
    });
    for (i, id) in RING.into_iter().enumerate() {
        m.joint(id, [0.0, LEVEL + 0.2, -5.0], |m| {
            let r = 14.0 - 3.0 * i as f32;
            m.lathe([0.0, LEVEL + 0.2, -5.0], [0.0, 1.0, 0.0], &[[r, 0.0], [r - 0.7, 0.45], [r - 1.6, 0.0]], 14, "water", hx(0x8A9A9A));
        });
    }
}

/// What is under the water: a bed of brick and what has sunk into it, a lamp that nobody can get at any more, and a hole with an arm in it.
fn bottom(m: &mut M, k: &Skin, on: bool) {
    m.t(0.0, 1.5, -5.0, 98.0, 1.5, 44.0, "black_brick", hx(0x8A9A90));
    for i in 0..9 {
        let h = |n: i64| m.s.h(60 + i * 5 + n);
        let (x, z, r) = (-42.0 + 84.0 * h(0), -24.0 + 36.0 * h(1), 3.0 + 6.0 * h(2));
        let from = m.q.len();
        m.lathe([x, BED - 0.4, z], [0.0, 1.0, 0.0], &[[r, 0.0], [r * 0.5, 1.4], [0.0, 1.6]], 7, "ash", hx(0x5A6058));
        flat(m, from, 32.0);
    }
    // a lamp in a cage, green with what grows on it
    let (x, y, z) = (-45.0, 17.0, 6.0);
    m.horn(&[[x - 4.0, y + 4.0, z], [x, y + 4.0, z], [x + 1.6, y, z]], &[1.2, 1.2, 1.6], 5, k.joint, W);
    m.caged([x + 2.0, y - 3.4, z], 2.6, if on { hx(0x9AE0B0) } else { W }, on);
    // what has been lost in here
    m.taper([-30.0, 3.2, 4.0], [-24.0, 5.0, 6.0], [4.4, 3.2], [3.0, 2.0], 30.0, "leather", hx(0x6A6458));
    m.lathe([-14.0, 3.2, 10.0], [0.3, 1.0, 0.2], &[[2.6, 0.0], [2.6, 0.7], [1.6, 0.7], [1.6, 0.0]], 8, "brass", hx(0x8A9078));
    for (x, z) in [(6.0, -20.0), (9.0, -18.0), (21.0, -9.0), (-36.0, -14.0)] {
        m.horn(&[[x, 3.1, z], [x + 0.2, 3.7, z]], &[1.1], 6, "copper", hx(0x9AA890));
    }
    // ---- the hole, and its bars, that have been bent, and not from this side
    let o = Vec3::from(HOLE[0]);
    m.lathe([o.x, o.y + 3.0, 17.4], [0.0, 0.0, -1.0], &[[8.6, 0.0], [8.6, 2.4], [6.8, 2.4], [6.8, 0.0]], 10, "rust_heavy", hx(0x7A7468));
    m.lathe([o.x, o.y + 3.0, 17.0], [0.0, 0.0, -1.0], &[[7.0, 0.0], [0.0, 0.0]], 10, "black_marble", hx(0x101210));
    for (a, l) in [(-0.9f32, 9.0f32), (-0.2, 11.0), (0.5, 7.0), (1.2, 10.0)] {
        let (s, c) = a.sin_cos();
        m.horn(&[[o.x + s * 7.4, o.y + 3.0 + c * 7.4, 15.4], [o.x + s * 6.6, o.y + 3.0 + c * 6.4, 12.0], [o.x + s * (8.0 + l * 0.3), o.y + 3.0 + c * (7.0 + l * 0.2), 14.0 - l]], &[0.9, 0.9, 0.7], 5, "rust_heavy", hx(0x8A8478));
    }
    // ---- and what lies there. It is too long, and there is one joint too many in every finger
    let [a, b, c] = HOLE.map(Vec3::from);
    m.joint(ARM[0], a.into(), |m| {
        let at = |k: f32| a.lerp(b, k).to_array();
        m.horn(&[at(-0.12), at(0.0), at(0.3), at(0.7), at(0.92), at(1.0)], &[2.6, 3.0, 2.8, 2.0, 2.3, 2.1], 7, "wax", PALE);
        m.joint(ARM[1], b.into(), |m| {
            let at = |k: f32| b.lerp(c, k).to_array();
            m.horn(&[at(0.0), at(0.1), at(0.3), at(0.7), at(0.94), at(1.0)], &[2.1, 2.4, 2.5, 1.6, 1.3, 1.4], 7, "wax", PALE);
            m.gut(&[b.lerp(c, 0.12).to_array(), (b.lerp(c, 0.4) + Vec3::Y * 2.2).to_array(), (b.lerp(c, 0.7) + Vec3::Y * 1.5).to_array(), (b.lerp(c, 0.98) + Vec3::Y * 1.1).to_array()], 0.32, "bio_vein", hx(0x6A8088));
            m.joint(ARM[2], c.into(), |m| {
                // the palm is down as it is drawn, and the fingers go on to -x
                m.taper((c + Vec3::X * 0.6).into(), (c - Vec3::X * 6.0).into(), [3.0, 2.0], [6.4, 1.7], along(Vec3::NEG_X), "wax", PALE);
                for i in 0..5u8 {
                    let thumb = i == 4;
                    let u = if thumb { 3.0 } else { (i as f32 - 1.5) * -1.75 };
                    let root = c + if thumb { Vec3::new(-1.6, -0.2, 2.8) } else { Vec3::new(-5.8, 0.0, u) };
                    let d = if thumb { Vec3::new(-0.75, 0.0, 0.8) } else { Vec3::new(-1.0, 0.0, u * 0.05) }.normalize();
                    let l = [8.2, 9.6, 9.0, 7.2, 5.6][i as usize];
                    m.joint(FINGER + i, root.into(), |m| {
                        let at = |k: f32, low: f32| (root + d * l * k - Vec3::Y * low).to_array();
                        m.horn(&[at(0.0, 0.0), at(0.30, -0.2), at(0.58, 0.0), at(0.82, 0.3), at(1.0, 0.8)], &[0.86, 0.78, 0.74, 0.62, 0.30], 5, "wax", PALE);
                        m.taper(at(0.90, 0.1), at(1.06, 0.7), [0.9, 0.3], [0.5, 0.2], along(d), "cast_black", hx(0x5A5A58));
                    });
                }
            });
        });
    });
    // what comes up out of somebody who is held under
    for i in 0..BUBBLES {
        let o = BREATH;
        m.joint(BUBBLE + i, o.into(), |m| m.round([o.x, o.y + 9.2, o.z], [o.x, o.y + 10.6, o.z], 1.0, 0.7, 5, "lamp_white", hx(0xA8C8C0)));
    }
}

/// Whoever kneels there: two knees against the brick, a back, ribs with an eye between them, and two hands on the edge.
fn kneeler(m: &mut M, k: &Skin) {
    for q in LR {
        // shins on the floor behind, thighs up to the hips; and a foot with its toes under it
        m.horn(&[[q * 31.0, 30.0, 29.0], [q * 30.0, 18.0, 33.0], [q * 27.0, 7.0, 40.0], [q * 25.0, 3.0, 46.0]], &[5.0, 4.2, 3.4, 3.8], 7, k.bone, k.tint);
        m.horn(&[[q * 10.0, 57.0, 41.0], [q * 17.0, 51.0, 38.0], [q * 26.0, 41.0, 32.0], [q * 32.0, 33.0, 28.0]], &[6.6, 6.0, 4.8, 6.2], 8, k.bone, k.tint);
        m.taper([q * 33.0, 39.0, 26.6], [q * 31.0, 24.0, 26.8], [10.0, 5.0], [7.0, 4.0], 0.0, k.plate, k.coat);
        m.taper([q * 12.0, 58.0, 36.0], [q * 26.0, 46.0, 28.6], [9.0, 3.0], [7.0, 2.6], 20.0, k.plate, k.coat);
        for i in 0..3 {
            m.horn(&[[q * 25.0, 3.0, 45.0], [q * (24.0 + 3.0 * i as f32 - 3.0), 4.0, 47.4], [q * (24.0 + 3.6 * i as f32 - 3.6), 1.8, 49.0]], &[1.8, 1.5, 0.7], 5, k.bone, k.tint);
        }
        m.gut(&[[q * 44.0, 1.6, 44.0], [q * 42.0, 20.0, 42.0], [q * 22.0, 44.0, 47.0], [q * 9.0, 66.0, 48.0], [q * 7.0, 90.0, 42.0]], 1.8, k.hose, RUB);
    }
    m.taper([0.0, 1.6, 44.0], [0.0, 50.0, 45.0], [22.0, 9.0], [13.0, 9.0], 0.0, k.plate, k.coat);
    // the hips
    m.horn(&[[-13.0, 57.0, 38.0], [-9.0, 62.0, 45.0], [0.0, 60.0, 48.0], [9.0, 62.0, 45.0], [13.0, 57.0, 38.0]], &[4.0, 5.4, 6.0, 5.4, 4.0], 7, k.bone, k.tint);
    m.joint(CHEST, [0.0, 58.0, 45.0], |m| {
        m.spine([0.0, 58.0, 43.0], [0.0, 104.0, 34.0], 8, 7.0, [0.0, 0.25, 1.0], 2.4, k.bone, k.tint);
        for i in 0..5 {
            let y = 68.0 + i as f32 * 7.0;
            m.rib([0.0, y + 2.0, 46.0 - i as f32 * 2.0], [13.0, 16.4, 18.0, 17.4, 13.4][i], [20.0, 24.0, 25.0, 23.0, 18.0][i], 6.0 - i as f32 * 0.8, 1.7, if i == 2 { 74.0 } else { 52.0 }, k.bone, k.tint.scale(0.93 + 0.02 * i as f32));
        }
        // plates down its back, one over the other
        for i in 0..4 {
            let y = 66.0 + i as f32 * 9.4;
            m.taper([0.0, y, 48.4 - i as f32 * 2.2], [0.0, y + 11.0, 46.4 - i as f32 * 2.4], [20.0 - i as f32, 2.6], [15.0, 2.0], 0.0, k.plate, k.coat);
        }
        // its shoulders, and what the neck turns in
        m.horn(&[[-17.0, 95.0, 33.0], [-9.0, 101.0, 36.0], [0.0, 100.0, 35.0], [9.0, 101.0, 36.0], [17.0, 95.0, 33.0]], &[3.6, 3.6, 5.4, 3.6, 3.6], 7, k.bone, k.tint);
        // ---- the eye, and it looks out between two of them
        let [x, y, z] = EYED;
        m.round([x, y, z + 9.0], [x, y, z + 3.0], 5.0, 7.4, 9, k.joint, W);
        for q in LR {
            m.horn(&[[q * 6.0, y, z + 5.0], [q * 13.0, y + 1.0, z + 9.0]], &[1.5, 1.8], 5, k.bone, k.tint);
        }
        m.horn(&[[x, y, z + 8.0], [x, y + 1.0, z + 18.0]], &[2.6, 3.0], 6, k.joint, W);
        m.joint(EYE, [x, y, z + 2.0], |m| {
            m.lathe([x, y, z + 2.0], [0.0, 0.0, -1.0], &[[0.0, -3.0], [5.0, -2.0], [6.6, 1.0], [6.0, 4.0], [4.8, 4.0]], 10, "brass", OILED);
            m.pic(x, y - 4.6, z - 1.7, 9.2, 9.2, [0.0; 3], "lens", W);
            for (i, q) in LR.into_iter().enumerate() {
                m.joint(LID[i], [x, y + q * 5.2, z - 1.0], |m| m.taper([x, y + q * 6.2, z - 0.4], [x, y + q * 1.2, z - 2.8], [11.6, 1.2], [9.4, 0.9], 0.0, k.plate, k.coat));
            }
        });
        // ---- a string of beads across it, under the eye. That is what it counts on
        let (y, z) = (STRING.y, STRING.z);
        for q in LR {
            m.horn(&[[q * 21.0, y - 2.6, z], [q * 21.6, y + 2.4, z], [q * 18.6, y + 5.0, z + 10.0], [q * 14.6, y + 5.4, z + 18.0]], &[1.0, 1.4, 1.2, 1.4], 5, k.bone, k.tint);
        }
        m.horn(&[[-21.0, y, z], [21.0, y, z]], &[0.4], 5, "brushed", W);
        for i in 0..BEADS {
            let o = Vec3::new(-19.0 + i as f32 * 2.3, y, z);
            m.joint(BEAD + i, o.into(), |m| m.horn(&[(o - Vec3::X * 1.05).to_array(), o.to_array(), (o + Vec3::X * 1.05).to_array()], &[0.8, 1.9, 0.8], 7, if i % 5 == 4 { "red_lacquer" } else { "wax" }, if i % 5 == 4 { W } else { IVORY }));
        }
        // ---- two arms, for leaning on the edge with
        for (i, q) in LR.into_iter().enumerate() {
            let [a, b, c] = LEANS.map(|v| Vec3::new(v.x * q, v.y, v.z));
            m.round((a - Vec3::Y * 3.0).into(), (a + Vec3::Y * 3.0).into(), 4.0, 3.6, 7, k.joint, W);
            m.joint(ELBOW[i][0], a.into(), |m| {
                m.horn(&[a.to_array(), a.lerp(b, 0.2).to_array(), a.lerp(b, 0.6).to_array(), b.to_array()], &[2.8, 3.4, 2.2, 2.8], 6, k.bone, k.tint);
                m.joint(ELBOW[i][1], b.into(), |m| {
                    m.round((b - Vec3::Z * 2.8).into(), (b + Vec3::Z * 2.8).into(), 2.6, 2.6, 7, k.joint, W);
                    m.horn(&[b.to_array(), b.lerp(c, 0.2).to_array(), b.lerp(c, 0.75).to_array(), c.to_array()], &[2.0, 2.4, 1.5, 1.9], 6, k.bone, k.tint);
                    m.joint(ELBOW[i][2], c.into(), |m| {
                        // a hand laid over the brick, with the fingers down the inside of it
                        m.taper((c + Vec3::Z * 1.0).into(), (c - Vec3::Z * 6.0).into(), [4.0, 2.4], [6.4, 1.9], along(Vec3::NEG_Z), k.bone, k.tint);
                        for n in 0..4 {
                            let r = c + Vec3::new((n as f32 - 1.5) * 1.8, 0.0, -5.6);
                            m.horn(&[r.to_array(), (r + Vec3::new(0.0, 0.8, -3.4)).to_array(), (r + Vec3::new(0.0, -2.0, -6.0)).to_array(), (r + Vec3::new(0.0, -5.0, -6.2)).to_array()], &[0.9, 0.85, 0.7, 0.3], 4, k.bone, k.tint);
                        }
                    });
                });
            });
        }
    });
}
/// Where the eye is, and the string; and a shoulder, an elbow and a wrist of what it leans with, on its left as one sees it.
const EYED: [f32; 3] = [0.0, 86.0, 24.0];
const STRING: Vec3 = Vec3::new(0.0, 71.0, 19.0);
const LEANS: [Vec3; 3] = [Vec3::new(18.0, 94.0, 33.0), Vec3::new(41.0, 72.0, 33.0), Vec3::new(38.0, 39.0, 22.0)];

/// Its neck, and the tongs on the end of that.
fn neck(m: &mut M, k: &Skin, on: bool) {
    let [a, b, c] = FROM.map(Vec3::from);
    let pin = |m: &mut M, p: Vec3, r: f32, w: f32, t: &str| m.round((p - Vec3::X * w).into(), (p + Vec3::X * w).into(), r, r, 8, t, W);
    m.joint(NECK[0], a.into(), |m| {
        pin(m, a, 6.0, 6.4, k.joint);
        pin(m, a, 2.4, 7.6, "brushed");
        // (bowed back, and then bowed forward: as anything has it that stands in water and waits)
        let out = (b - a).cross(Vec3::X).normalize_or(Vec3::Z);
        m.spine(a.into(), b.into(), 8, 5.6, (out * out.z.signum()).into(), 5.0, k.bone, k.tint);
        for q in LR {
            m.gut(&[(a + Vec3::X * q * 5.0).to_array(), (a.lerp(b, 0.35) + Vec3::X * q * 4.6 + out * out.z.signum() * 6.0).to_array(), (a.lerp(b, 0.7) + Vec3::X * q * 4.0 + out * out.z.signum() * 5.0).to_array(), (b + Vec3::X * q * 4.0).to_array()], 1.1, if q > 0.0 { k.hose } else { "cable_red" }, if q > 0.0 { RUB } else { W });
        }
        m.joint(NECK[1], b.into(), |m| {
            pin(m, b, 4.4, 5.0, k.joint);
            pin(m, b, 1.8, 6.2, "brass");
            let out = (c - b).cross(Vec3::X).normalize_or(Vec3::Z);
            let out = out * -out.z.signum();
            m.spine(b.into(), c.into(), 8, 4.6, out.into(), 4.0, k.bone, k.tint);
            m.gut(&[(b + Vec3::X * 4.0).to_array(), (b.lerp(c, 0.4) - out * 5.4 + Vec3::X * 3.0).to_array(), (b.lerp(c, 0.8) - out * 4.0 + Vec3::X * 2.0).to_array(), (c + Vec3::X * 2.6).to_array()], 1.0, k.hose, RUB);
            m.joint(NECK[2], c.into(), |m| {
                pin(m, c, 3.6, 3.6, k.joint);
                m.round((c + Vec3::Y * 2.0).into(), (c - Vec3::Y * 5.0).into(), 3.6, 4.6, 8, k.plate, k.coat);
                // a small lamp on the side of it, for the water is black
                m.round((c + Vec3::new(4.0, -1.0, -2.0)).into(), (c + Vec3::new(5.0, -5.0, -3.0)).into(), 1.6, 2.2, 7, "brass", OILED);
                if on { m.glow(c.x + 5.1, c.y - 5.8, c.z - 3.1, 2.4, 0.9, 2.4, "lamp_white", hx(0xFFF4DC)) } else { m.b(c.x + 5.1, c.y - 5.8, c.z - 3.1, 2.4, 0.9, 2.4, "glass_dark") }
                for (i, q) in LR.into_iter().enumerate() {
                    let h = c + Vec3::new(0.0, -4.0, q * 2.4);
                    m.joint(JAW[i], h.into(), |m| {
                        // a blade with a window in it, bent to go round something: such as they have for fetching those out who do not want to come
                        let at = |x: f32, z: f32, d: f32| [c.x + x, c.y - d, c.z + q * z];
                        m.horn(&[at(0.0, 2.4, 3.0), at(0.0, 4.0, 6.0), at(0.0, 5.2, 8.6)], &[2.0, 1.8, 1.4], 6, "blued", W);
                        m.horn(&[at(0.0, 5.0, 8.0), at(-3.6, 6.2, 10.0), at(-5.6, 6.8, 14.0), at(-5.2, 5.4, 18.4), at(-2.8, 3.2, 22.0), at(0.0, 2.2, 23.4), at(2.8, 3.2, 22.0), at(5.2, 5.4, 18.4), at(5.6, 6.8, 14.0), at(3.6, 6.2, 10.0), at(0.0, 5.0, 8.0)], &[1.2, 1.1, 1.1, 1.2, 1.3, 1.3, 1.3, 1.2, 1.1, 1.1, 1.2], 5, "blued", W);
                        m.horn(&[at(-3.4, 2.4, 3.4), at(3.4, 2.4, 3.4)], &[1.7], 6, "brushed", W);
                        // (and there is a sleeve on the end of it, so that it leaves no mark)
                        m.horn(&[at(-5.0, 5.2, 18.8), at(-2.8, 3.1, 22.1), at(0.0, 2.1, 23.5), at(2.8, 3.1, 22.1), at(5.0, 5.2, 18.8)], &[1.75, 1.9, 1.95, 1.9, 1.75], 6, "rubber", hx(0x6A4A42));
                    });
                }
            });
        });
    });
    // a ram from its back to the first length of the neck
    let [p, q] = PULLED;
    m.joint(TENDON[0], p.into(), |m| m.horn(&[p.lerp(q, -0.03).to_array(), p.lerp(q, 0.1).to_array(), p.lerp(q, 0.6).to_array()], &[2.4, 2.8, 2.6], 7, k.joint, W));
    m.joint(TENDON[1], q.into(), |m| m.horn(&[p.lerp(q, 0.14).to_array(), p.lerp(q, 1.02).to_array()], &[1.4], 6, "brushed", W));
}
/// The two ends of that ram, as they are drawn: between its shoulders, and on the neck.
const PULLED: [Vec3; 2] = [Vec3::new(0.0, 86.0, 46.0), Vec3::new(0.0, 113.0, 20.0)];

fn left_there(m: &mut M, k: &Skin) {
    // the tap it is filled by, at the back on the left
    m.gut(&[[-44.0, 1.6, 36.0], [-46.0, 24.0, 34.0], [-46.0, 44.0, 30.0], [-46.0, 47.0, 22.0], [-46.0, 41.0, 15.0]], 2.2, "pipes_brass", hx(0xC8B898));
    m.joint(TAP, [-46.0, 49.4, 26.0], |m| {
        m.horn(&[[-46.0, 46.0, 26.0], [-46.0, 50.0, 26.0]], &[1.0], 5, "brushed", W);
        for a in 0..2 {
            let (s, c) = (a as f32 * PI * 0.5).sin_cos();
            m.horn(&[[-46.0 - s * 4.4, 50.0, 26.0 - c * 4.4], [-46.0 + s * 4.4, 50.0, 26.0 + c * 4.4]], &[0.9], 5, "red_lacquer", W);
        }
    });
    // a stool before the pane, the height one sits at to look in; and a cup, for it is warm there and one sits a while
    m.round([31.0, 1.6, -45.0], [31.0, 16.9, -45.0], 1.5, 1.5, 6, "brushed", W);
    m.lathe([31.0, 1.2, -45.0], [0.0, 1.0, 0.0], &[[5.4, 0.0], [5.0, 1.4], [1.4, 2.2]], 8, k.joint, W);
    m.lathe([31.0, 15.0, -45.0], [0.0, 1.0, 0.0], &[[4.0, 0.0], [5.6, 0.8], [5.4, 2.4], [0.0, 2.0]], 9, "leather", hx(0xB09888));
    m.lathe([43.0, 37.0, -31.6], [0.0, 1.0, 0.0], &[[1.6, 0.0], [2.0, 3.6], [1.7, 3.6], [1.4, 0.6], [0.0, 0.6]], 7, "plaster_white", hx(0xD8CCB8));
}

// ---------------------------------------------------------------------------------------- what it does

/// In what a beat is told: which dip it is, whether there is somebody in it, whether that is a head, whether it goes down by inches, and whether they have stopped
/// when it brings them up.
const SOUL: u8 = 8;
const INCH: u8 = 16;
const STILL: u8 = 32;
const LAST: u8 = 64;
/// And at the end what sort of thing it was, for then there is nothing in the tongs any more that could be asked; with how wide that was, two texels a step, over it.
fn says(l: &Cargo) -> u8 {
    (match l.sort { Sort::Body => 1, Sort::Head => 2, Sort::Limb => 3, _ => 0 }) | ((bite(l).wide * 0.5).round() as u8).min(7) << 4
}
/// Somebody, or something, to go by, when it has been given away.
fn gone(b: &Beat) -> Cargo {
    let wide = (b.arg >> 4) as f32 * 2.0;
    let sort = [Sort::Cube, Sort::Body, Sort::Head, Sort::Limb][(b.arg & 3) as usize];
    let of = Cargo::somebody();
    Cargo { sort, half: Vec3::splat(wide - 0.6), shoulder: if sort == Sort::Body { [wide / 0.8, of.shoulder[1]] } else { of.shoulder }, soul: false, awake: false, ..of }
}

fn dipping(l: &Cargo, r: &mut Rng, slow: bool) -> Vec<Beat> {
    if l.sort == Sort::Loose {
        // (it would only fall through)
        return vec![];
    }
    let k = if slow { 1.7 } else { 1.0 };
    let soul = if l.soul { SOUL } else { 0 };
    let inch = if slow { INCH } else { 0 };
    let mut v = vec![Beat::of(GRAB, soul | r.below(2) as u8, r.range(2.2, 3.0)), Beat::of(OVER, soul, r.range(2.0, 2.8))];
    if l.soul {
        // it looks at the face first
        v.push(Beat::of(LOOK, soul | r.below(3) as u8, r.range(1.8, 3.4)));
    }
    // (somebody who is not there any more is cold already, and it is soon done with that)
    let shell = !l.soul && matches!(l.sort, Sort::Body | Sort::Head);
    let n = if l.soul { 1 + r.below(3) } else if shell { 1 + r.below(2) } else { 2 + r.below(3) };
    for i in 0..n {
        let last = if i + 1 == n { LAST } else { 0 };
        let at = i as u8 | soul | inch | last;
        v.push(Beat::of(DIP, at, r.range(1.3, 1.8) * if slow { 3.4 } else if l.soul { 1.5 } else { 1.0 }));
        if l.soul {
            // until it has counted all of them; or until there is nothing left to count for
            let still = if r.chance(0.5) { STILL } else { 0 };
            v.push(Beat::of(COUNT, at | still, r.range(5.0, 7.5) * if l.awake { 1.0 } else { 0.7 } * if slow { 1.3 } else { 1.0 }));
            v.push(Beat::of(UP, at | still, r.range(1.8, 2.6)));
        } else {
            v.push(Beat::of(UNDER, at, r.range(1.2, 2.6) * if shell { 0.6 } else { 1.0 } * k));
            v.push(Beat::of(UP, at, r.range(1.2, 1.7)));
        }
        if l.soul || i + 1 < n || r.chance(0.5) {
            v.push(Beat::of(LOOK, soul | r.below(3) as u8, r.range(1.3, 2.2) * if l.awake { 1.5 } else { 1.0 }));
        }
    }
    v.push(Beat::of(DRIP, soul | (1 + r.below(3) as u8), r.range(1.8, 3.0) * if l.soul { 1.3 } else { 1.0 }));
    v.push(Beat::of(LAY, says(l), r.range(2.6, 3.4)).does(Does::Gives(0, 1)).at(0.78));
    v.push(Beat::new(HOME, r.range(1.6, 2.2)));
    v
}
fn quench(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    dipping(l, r, false)
}
fn temper(l: &Cargo, r: &mut Rng) -> Vec<Beat> {
    dipping(l, r, true)
}
fn feels(b: &Beat) -> Touch {
    match b.what {
        GRAB => Touch::Taken,
        OVER => Touch::Carried,
        DIP | UNDER | COUNT => Touch::Washed,
        UP => Touch::Carried,
        LOOK => Touch::Looked,
        DRIP => Touch::Held,
        LAY => Touch::LetGo,
        _ => Touch::Nothing,
    }
}

// ---------------------------------------------------------------------------------------- how it stands

/// How something is held: where on it the tongs close, from its own point; how wide they have to be open for that; and which way they stand to it.
struct Bite {
    on: Vec3,
    wide: f32,
    across: bool,
}
fn bite(l: &Cargo) -> Bite {
    match l.sort {
        // round the breast
        Sort::Body => Bite { on: Vec3::new(0.0, -l.shoulder[1] - 5.0, 0.0), wide: (l.shoulder[0] * 0.8).clamp(4.0, 11.0), across: true },
        // by the ears
        Sort::Head => Bite { on: Vec3::new(0.0, l.head[0] * 0.5, 0.0), wide: l.head[1] * 0.5 + 0.6, across: false },
        Sort::Limb => Bite { on: Vec3::ZERO, wide: 3.0, across: true },
        _ => Bite { on: Vec3::ZERO, wide: l.half.z.min(13.0) + 0.6, across: true },
    }
}
/// On its back with its head to the right, or to the left (`round` is how far it has been turned from the one to the other), or upright; a limb lies along the belt.
fn lies(l: &Cargo, round: f32) -> Quat {
    let turn = Quat::from_rotation_y(PI * round);
    match l.sort {
        Sort::Body => turn * both(Vec3::Y, Vec3::NEG_Z, Vec3::X, Vec3::Y),
        Sort::Limb => turn * both(Vec3::Y, Vec3::NEG_Z, Vec3::X, Vec3::NEG_Z),
        _ => Quat::IDENTITY,
    }
}
/// So far under its own point the lowest of it is, as it is held there.
fn deep(l: &Cargo) -> f32 {
    match l.sort { Sort::Body => l.half.z.min(9.0), Sort::Head => 0.0, Sort::Limb => 3.0, _ => l.half.y.min(13.0) }
}
/// So far over its own point the highest of it.
fn high(l: &Cargo) -> f32 {
    match l.sort { Sort::Body => (l.head[1] * 0.5).max(l.half.z.min(9.0)), Sort::Head => l.head[0], Sort::Limb => 3.0, _ => l.half.y.min(13.0) }
}
/// Where it holds something over the water, and where under it. A head is held where the pane is, and looks out.
fn places(l: &Cargo) -> [Vec3; 3] {
    let x = match l.sort { Sort::Body => (l.drop() - l.head[0]) * 0.5, _ => 0.0 };
    let z = if l.sort == Sort::Head { -15.0 } else { -6.0 };
    let under = (LEVEL - high(l) - 3.0).max(BED + deep(l) + 2.0);
    let low = (under - 7.0).max(BED + deep(l) + 1.0);
    [Vec3::new(x, 66.0 + deep(l), z), Vec3::new(x, under, z), Vec3::new(x, low, z)]
}
/// Down by inches: a little, and a stop, and a little.
fn inches(k: f32) -> f32 {
    let n = 6.0;
    let s = k.clamp(0.0, 1.0) * n;
    (s.floor() + ease(((s.fract() - 0.35) / 0.65).clamp(0.0, 1.0))).min(n) / n
}
/// Where it has it: its own point, and how it lies. (Nobody softens this from one beat to the next, so each of them ends where the next begins.)
fn whom(c: &Cue, l: &Cargo) -> (Vec3, Quat) {
    let b = &c.beat;
    let [over, under, low] = places(l);
    let held = over + Vec3::Y * 0.8 * c.sway(0.24, 0.0);
    let still = lies(l, 0.0);
    match b.what {
        IDLE => (IN, still),
        GRAB => (IN, still),
        OVER => {
            let up = IN + Vec3::Y * 34.0 * c.from(0.0, 0.5);
            (up.lerp(held, c.from(0.28, 1.0)), still)
        }
        LOOK => {
            // up to its breast, and turned a little to this side and to that
            let k = hump(c.k).min(0.6) / 0.6;
            let a = 0.34 * (c.k * TAU).sin() * [1.0, -1.0, 0.5][(b.arg & 3).min(2) as usize] * k;
            (held + Vec3::new(0.0, 8.0, 7.0) * k, Quat::from_rotation_x(-0.42 * k * (l.sort != Sort::Head) as i32 as f32) * Quat::from_rotation_y(a) * still)
        }
        DIP => {
            let k = if b.arg & INCH != 0 { inches(((c.k - 0.06) / 0.90).clamp(0.0, 1.0)) } else if b.arg & SOUL != 0 { c.from(0.12, 0.90) } else { slam(((c.k - 0.22) / 0.36).clamp(0.0, 1.0)) * 0.94 + 0.06 * c.from(0.58, 0.8) };
            (held.lerp(under, k), still)
        }
        // (down before the pane with it, and to and fro there)
        UNDER => (under.lerp(low, c.from(0.0, 0.4)) + Vec3::new(10.0 * (c.since() * 2.6).sin(), 0.0, 0.0) * hump(c.k), still),
        COUNT => (under.lerp(low, c.from(0.04, 0.5)) + Vec3::Y * 0.5 * c.sway(0.4, 0.0) * hump(c.k), still),
        UP => (low.lerp(held, c.from(0.05, 0.85)), still),
        DRIP => {
            // over the water until it has run off, and a shake to it, and another
            let n = (b.arg & 3) as f32;
            let s = ((c.k - 0.3) / 0.4).clamp(0.0, 1.0);
            let shake = (s * n * TAU * 1.5).sin() * hump(s) * if b.arg & SOUL != 0 { 1.2 } else { 3.0 };
            (held + Vec3::new(0.0, -14.0 * c.over(0.0, 0.25, 0.75, 1.0) + shake.abs(), shake), still)
        }
        LAY => {
            let down = OUT + Vec3::Y * 34.0 * (1.0 - c.from(0.45, 0.76));
            (held.lerp(down, c.from(0.0, 0.62)), lies(l, c.from(0.05, 0.58)))
        }
        _ => (OUT, lies(l, 1.0)),
    }
}
/// How much steam there is to it: it was hot when it came, and less so each time.
fn screams(c: &Cue, l: &Cargo) -> f32 {
    let i = (c.beat.arg & 7) as f32;
    let hot = if l.soul { 0.45 } else { 1.0 } * 0.52f32.powf(i);
    match c.beat.what { DIP => hot * c.over(0.45, 0.56, 0.9, 1.0).max(if c.beat.arg & INCH != 0 { 0.5 * hump(c.k) } else { 0.0 }), UNDER | COUNT => hot * (1.0 - c.from(0.0, 0.5)), UP => 0.35 * hot * (1.0 - c.k), _ => 0.0 }
}
/// How far the arm on the bottom has come to whoever is held under, 0..1.
fn comes(c: &Cue) -> f32 {
    match c.beat.what { COUNT => c.from(0.06, 0.30), UP => 1.0 - c.from(0.10, 0.36), _ => 0.0 }
}
/// Their wrist, that it takes: the one on the side of the pane if they have it, a little away from them, and lower than they are.
fn wrist(l: &Cargo) -> Option<(usize, Vec3)> {
    let (i, q) = if l.has(Seat::ArmR) { (1, 1.0) } else if l.has(Seat::ArmL) { (0, -1.0) } else { return None };
    Some((i, Vec3::new(q * (l.shoulder[0] + l.arm * 0.30), -l.shoulder[1] - l.arm * 0.72, l.arm * 0.50)))
}

fn pose(c: &Cue, j: &mut Joints) {
    let b = c.beat;
    let busy = !c.is(IDLE);
    let l = c.load.or_else(|| c.is(LAY).then(|| gone(&b)));
    // ---- it breathes, and leans on the edge
    let breath = c.sway(if busy { 0.24 } else { 0.11 }, 0.0);
    let lean = match b.what { COUNT => 5.0 * c.from(0.0, 0.3), DIP => 5.0 * c.from(0.2, 0.7), UNDER => 5.0, UP => 5.0 * (1.0 - c.from(0.0, 0.6)), LOOK => -2.0 * hump(c.k), _ => 0.0 };
    j.turn(CHEST, Vec3::X, -lean + 1.1 * breath).turn(CHEST, Vec3::Y, match b.what { GRAB => 7.0 * c.from(0.0, 0.4), OVER => 7.0 * (1.0 - c.from(0.2, 1.0)), LAY => -7.0 * c.from(0.1, 0.6), HOME => -7.0 * (1.0 - c.from(0.0, 0.8)), _ => 1.0 * c.sway(0.05, 0.3) });
    for (i, q) in LR.into_iter().enumerate() {
        // (its hands stay where they are; and now and then one of them moves up a little, as one does whose knees hurt)
        let ease_off = 3.0 * ease(((c.t * 0.043 + i as f32 * 0.5).sin() - 0.8).max(0.0) * 5.0);
        let to = Vec3::new(q * (LEANS[2].x + ease_off), LEANS[2].y + 1.2 * hump(ease_off / 3.0), LEANS[2].z);
        j.reach(ELBOW[i], to, Vec3::new(q * 1.0, 0.2, 0.4));
        j.face(ELBOW[i][2], Quat::IDENTITY, 1.0);
    }

    // ---- the neck: where the tongs have to be for that, and how far open
    let rest = Vec3::new(4.0 * c.sway(0.05, 0.0), 78.0 + 2.0 * c.sway(0.08, 0.3), -14.0);
    let (at, open, turn) = match l {
        Some(l) if busy && b.what != HOME => {
            let (p, q) = whom(c, &l);
            let t = bite(&l);
            let on = p + q * t.on;
            let yaw = if t.across { 0.0 } else { 90.0 };
            match b.what {
                GRAB => {
                    // over to it, and it stops above it, and looks; and then down on both sides of it
                    let come = c.from(0.06, 0.5);
                    let down = c.from(0.62, 0.84);
                    let above = on + Vec3::Y * (high(&l) + 16.0);
                    (rest.lerp(above, come).lerp(on, down), (t.wide + 5.0) * come + 3.0 * (1.0 - come) - 5.0 * c.from(0.86, 0.96), yaw * come)
                }
                LAY => { let off = c.from(0.86, 1.0); (on + Vec3::Y * 13.0 * off, t.wide + 5.0 * c.from(0.78, 0.86), yaw) }
                _ => (on, t.wide, yaw),
            }
        }
        _ if b.what == HOME => (Vec3::new(OUT.x, 46.0, 0.0).lerp(rest, c.from(0.0, 0.9)), 3.0 + 6.0 * (1.0 - c.k), 0.0),
        _ => {
            // nothing to do: it waits over the water, and looks into it; and opens and shuts a little, as if it were trying to remember a word
            (rest, 3.0 + 1.6 * c.sway(0.17, 0.0).max(0.0), 6.0 * c.sway(0.06, 0.2))
        }
    };
    let at = at + Vec3::new(0.9, 0.5, 0.0) * c.jam * (c.now * 24.0).sin();
    // (on the far sides it leans out, and the tongs with it)
    let slant = (at.x / 72.0).clamp(-1.0, 1.0) * 14.0;
    let q = Quat::from_rotation_z(slant.to_radians()) * Quat::from_rotation_y(turn.to_radians());
    let up = Vec3::Y * BITE;
    j.reach(NECK, at + Quat::from_rotation_z(slant.to_radians()) * up, Vec3::new(0.0, 1.0, 0.15));
    j.face(NECK[2], q, 1.0);
    for (i, s) in LR.into_iter().enumerate() {
        // as it is drawn the pads are two apart from the middle
        let a = ((open - 2.0) / 19.0).clamp(-0.2, 0.75).asin().to_degrees();
        j.turn(JAW[i], Vec3::X, -s * a);
    }
    let (p, q) = (j.point(CHEST, PULLED[0].into()), j.point(NECK[0], PULLED[1].into()));
    j.ram(TENDON[0], TENDON[1], PULLED[1] - PULLED[0], p, q);

    // ---- the eye between its ribs
    let water = Vec3::new(10.0 * c.sway(0.06, 0.0), LEVEL, -8.0);
    let onto = match (l, b.what) {
        (_, IDLE | HOME) => c.eye.unwrap_or(water),
        (Some(l), _) => { let (p, q) = whom(c, &l); p + q * Vec3::Y * if l.sort == Sort::Body { 6.0 } else { 0.0 } }
        _ => water,
    };
    let d = (onto - j.pivot(EYE)).normalize_or(Vec3::NEG_Z);
    // (it cannot look behind it. Whoever goes round there it lets go, and waits for them on the other side)
    let to = d.x.atan2(-d.z).to_degrees();
    let (yaw, pitch) = (to.clamp(-58.0, 58.0) * (1.0 - ease(((to.abs() - 100.0) / 70.0).clamp(0.0, 1.0))), d.y.asin().to_degrees().clamp(-66.0, 40.0));
    j.turn(EYE, Vec3::Y, -yaw).turn(EYE, Vec3::X, pitch).turn(EYE, Vec3::Z, 12.0 * c.voice);
    let blink = (c.now * 0.23 + c.die(3)).fract() > 0.965;
    let lid = if blink { 1.0 } else if matches!(b.what, LOOK | COUNT) { 0.0 } else { 0.4 };
    for (i, s) in LR.into_iter().enumerate() {
        j.turn(LID[i], Vec3::X, s * (46.0 * (1.0 - lid) - 4.0 * lid));
    }
    // ---- the beads. One after another goes over; and all of them back again, when it has done with somebody
    for i in 0..BEADS {
        let gone = match b.what {
            COUNT => { let at = 0.08 + 0.84 * i as f32 / BEADS as f32; ease(((c.k - at) / 0.05).clamp(0.0, 1.0)) }
            UP if b.arg & SOUL != 0 => 1.0,
            LOOK if c.was.what == UP && b.arg & SOUL != 0 => 1.0 - ease((c.since() * 2.2 - i as f32 * 0.03).clamp(0.0, 1.0)),
            _ => 0.0,
        };
        // (from the left of the string to the right of it: the last goes first)
        let n = BEADS - 1 - i;
        j.slide(BEAD + n, Vec3::X * 15.0 * gone);
        j.turn(BEAD + n, Vec3::X, 160.0 * gone);
    }
    // ---- the water
    let hit = match b.what { DIP if b.arg & INCH == 0 => c.over(0.5, 0.56, 0.7, 1.0), DIP => 0.25 * hump(c.k), UP => 0.7 * c.over(0.2, 0.35, 0.6, 1.0), UNDER => 0.35, COUNT => 0.22 * (1.0 - c.k), _ => 0.0 };
    let full = match b.what { DIP => c.from(0.4, 0.9), UNDER | COUNT => 1.0, UP => 1.0 - c.from(0.1, 0.6), _ => 0.0 };
    j.slide(WATER, Vec3::Y * (0.9 * full + 0.15 * c.sway(0.3, 0.0) + 1.1 * hit * (c.now * 9.0).sin())).turn(WATER, Vec3::Z, 0.9 * hit * (c.now * 7.0).sin());
    // rings on it, from wherever something has gone in; and sometimes when nothing has
    let quiet = (c.t * 0.071).fract();
    let who = l.unwrap_or(Cargo::somebody());
    let [_, sunk, _] = places(&who);
    // (they are where whoever it is goes in; and when that is over, where they were)
    let there = match b.what { DIP => c.from(0.0, 0.5), UNDER | COUNT => 1.0, UP => 1.0 - c.from(0.3, 1.0), _ => 0.0 };
    for (i, id) in RING.into_iter().enumerate() {
        let k = if hit > 0.02 { (c.now * 0.9 + i as f32 * 0.5).fract() } else { ((quiet - 0.6) * 4.0 - i as f32 * 0.35).clamp(0.0, 1.0) };
        let shows = k > 0.0 && k < 1.0;
        j.slide(id, Vec3::X * (sunk.x - if who.sort == Sort::Body { 9.0 } else { 0.0 }) * there);
        j.size(id, if shows { Vec3::new(0.15 + 1.1 * k, 0.4 + 1.6 * (1.0 - k) * hit.max(0.3), 0.15 + 0.85 * k) } else { Vec3::splat(0.01) });
    }
    j.turn(TAP, Vec3::Y, 20.0 * c.sway(0.03, 0.0));

    // ---- and what is on the bottom
    bottomed(c, j);
    // bubbles, out of whoever it is, for as long as there are any. Each is drawn as high over its own point as it goes, and is drawn out from there
    let mouth = sunk + if who.sort == Sort::Body { Vec3::new(5.0, 3.0, 0.0) } else { Vec3::new(0.0, 4.0, -5.0) };
    let rate = match b.what { DIP if b.arg & SOUL != 0 => c.from(0.7, 0.9), COUNT => { let end = if b.arg & STILL != 0 { 0.62 } else { 0.94 }; 1.0 - c.from(end - 0.3, end) } _ => 0.0 };
    for i in 0..BUBBLES {
        let u = (c.t * 0.85 + i as f32 * 0.618).fract();
        let a = i as f32 * 2.4;
        j.slide(BUBBLE + i, (mouth - BREATH) * there + Vec3::new(a.sin() * 1.6, 0.0, a.cos() * 1.2));
        let up = (LEVEL - mouth.y).max(2.0) / 10.0;
        let shows = (i as f32) < BUBBLES as f32 * rate - 0.01 && u < 0.94;
        j.size(BUBBLE + i, if shows { Vec3::new(0.5 + 0.7 * u, up * u + 0.02, 0.5 + 0.7 * u) } else { Vec3::splat(0.01) });
    }
}
/// Where its hand is, which way the fingers point and which way the palm looks, and how far they are bent, 0..1.
fn bottomed(c: &Cue, j: &mut Joints) {
    let b = c.beat;
    let slow = |hz: f32, late: f32| c.sway(hz, late);
    // it lies there, with the palm up. When nobody is by it stirs, and draws something in what has settled there
    let write = (c.t * 0.17).fract() * TAU;
    let idle = Vec3::new(-12.0 + 7.0 * slow(0.028, 0.0) + 2.0 * write.sin(), 6.6 + 0.6 * slow(0.09, 0.2), -4.0 + 4.0 * slow(0.021, 0.3) + 1.6 * (write * 2.0).sin());
    let lazy = (idle, Vec3::new(-0.9, 0.04, -0.3), Vec3::new(0.0, 1.0, 0.1), 0.42 + 0.25 * slow(0.12, 0.0));
    // for whoever stands at the pane it comes, and lays itself against the glass where they are
    let near = c.eye.map_or(0.0, |e| {
        let front = 1.0 - ((-34.0 - e.z).max(0.0) - 46.0).clamp(0.0, 50.0) / 50.0;
        ease(front) * ease(1.0 - ((e.x - PANE.x).abs() - 26.0).clamp(0.0, 30.0) / 30.0) * (e.z < -30.0) as i32 as f32
    });
    let x = c.eye.map_or(0.0, |e| (e.x * 0.45).clamp(-7.0, 7.0));
    let tap = (c.t * 0.19).fract();
    let on_glass = (Vec3::new(x + 1.5, 13.0, -26.6), Vec3::new(-0.10, 1.0, -0.02), Vec3::NEG_Z, 0.04 + 0.05 * slow(0.2, 0.0));
    let mix = |a: (Vec3, Vec3, Vec3, f32), z: (Vec3, Vec3, Vec3, f32), k: f32| (a.0.lerp(z.0, k), a.1.lerp(z.1, k), a.2.lerp(z.2, k), a.3 + (z.3 - a.3) * k);
    let mut at = mix(lazy, on_glass, near);
    let mut taps = near;
    if let Some(l) = c.load.filter(|_| matches!(b.what, COUNT | UP | DIP | UNDER)) {
        // somebody is down here with it
        let k = comes(c);
        let (p, q) = whom(c, &l);
        let to = if l.sort == Sort::Body { wrist(&l).map(|w| p + q * w.1) } else { None }.unwrap_or(Vec3::new(p.x + 8.0, (p.y - 3.0).clamp(6.0, 20.0), p.z + 5.0));
        let to = Vec3::new(to.x, to.y.clamp(5.5, 27.0), to.z.clamp(-20.0, 12.0));
        // (a body it takes by the hand; a head it holds by the cheek)
        let hold = if l.sort == Sort::Body { (to + Vec3::new(5.4, -1.4, 0.6), Vec3::new(-1.0, 0.12, -0.10), Vec3::new(0.0, 1.0, 0.1), 0.95) } else { (to + Vec3::new(3.0, 1.0, 1.0), Vec3::new(-0.8, 0.6, -0.2), Vec3::new(-0.7, -0.2, -0.6), 0.35) };
        if l.soul {
            at = mix(at, hold, k);
            taps *= 1.0 - k;
        }
    }
    let (wrist, way, palm, bent) = at;
    let way = way.normalize_or(Vec3::NEG_X);
    j.reach(ARM, wrist - way * 0.5, Vec3::new(0.25, 0.35, -1.0));
    // (as it is drawn the fingers go to -x and the palm looks down)
    j.face(ARM[2], both(Vec3::NEG_X, Vec3::NEG_Y, way, palm), 1.0);
    for i in 0..5u8 {
        // one finger at a time against the glass, from the small one on; and then it waits
        let t = ((tap * 9.0 - i as f32 * 0.4).clamp(0.0, 1.0) * PI).sin() * taps;
        let spread = if i == 4 { 0.0 } else { (i as f32 - 1.5) * -5.0 * (1.0 - bent) };
        let own = 5.0 * slow(0.13 + 0.03 * i as f32, i as f32 * 0.31);
        j.turn(FINGER + i, Vec3::Y, spread).turn(FINGER + i, if i == 4 { Vec3::new(-0.8, 0.0, -0.75) } else { Vec3::NEG_Z }, -(74.0 * bent + own * (1.0 - taps) - 16.0 * t));
    }
}

fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load.filter(|_| hand == 0)?;
    let (at, q) = whom(c, &l);
    let b = &c.beat;
    let mut h = Held::hung();
    if l.sort == Sort::Body {
        let wet = matches!(b.what, DIP | UNDER | COUNT);
        h.laid = match b.what { IDLE | GRAB => 1.0, OVER => 1.0 - 0.6 * c.from(0.1, 0.5), LOOK | DRIP => 0.4, DIP => 0.4 + 0.6 * c.from(0.4, 0.9), UNDER | COUNT => 1.0, UP => 1.0 - 0.6 * c.from(0.3, 0.8), LAY => 0.4 + 0.6 * c.from(0.5, 0.78), _ => 1.0 };
        h.curl = ((l.drop() - 74.0) / 20.0).clamp(0.0, 0.4) * if wet { 1.0 } else { 0.5 };
        let still = b.arg & STILL != 0;
        h.shake = match b.what { DIP => 0.3 * c.from(0.6, 0.9), COUNT => 0.5 * (1.0 - c.from(0.2, if still { 0.6 } else { 0.95 })), _ => 0.0 } * if l.awake { 0.5 + 0.5 * l.fear } else { 0.0 };
        h.slack = match b.what { COUNT if still => c.from(0.3, 0.66), UP if still => 1.0 - 0.5 * c.k, COUNT => 0.3 * c.k, _ => if l.awake { 0.0 } else { 1.0 } };
        // something has them by the hand
        let k = comes(c);
        if let Some((i, w)) = wrist(&l).filter(|_| k > 0.55) {
            let palm = j.at(ARM[2]).transform_point3(Vec3::from(HOLE[2]) + Vec3::new(-5.0, -1.4, 0.0));
            let there = place(at, q).inverse().transform_point3(palm);
            h.at[i] = Some(w.lerp(there, ((k - 0.55) / 0.3).clamp(0.0, 1.0)));
        }
    }
    Some(Grip { at: place(at, q), held: h })
}

fn fx(c: &Cue, j: &Joints, out: &mut Vec<Fx>) {
    let b = &c.beat;
    // the lamp down there: green, and it is not much; and now and then it is not there
    let flick = if (c.now * 0.37).fract() > 0.94 { 0.3 } else { 1.0 } * (0.94 + 0.06 * (c.now * 21.0).sin());
    out.push(Fx { what: Stuff::Glow, at: Vec3::new(-34.0, 15.0, -4.0), way: Vec3::X * 70.0, much: 0.6 * flick, hue: 0x7AE0A0 });
    out.push(Fx { what: Stuff::Glow, at: Vec3::new(0.0, 14.0, -18.0), way: Vec3::X * 46.0, much: 0.5 * flick, hue: 0x8AD8B0 });
    // and the one on the tongs
    let tip = j.pivot(NECK[2]);
    out.push(Fx { what: Stuff::Glow, at: tip - Vec3::Y * 12.0 + Vec3::NEG_Z * 6.0, way: Vec3::X * 64.0, much: 0.5, hue: 0xFFF0D0 });
    out.push(Fx { what: Stuff::Steam, at: Vec3::new(0.0, LEVEL + 1.0, -6.0), way: Vec3::new(3.0, 26.0, 0.0), much: 0.14, hue: 0xC8D0D0 });
    let Some(l) = c.load else { return };
    let (p, q) = whom(c, &l);
    let body = l.sort == Sort::Body;
    let mid = p + if body { q * Vec3::NEG_Y * l.drop() * 0.4 } else { Vec3::ZERO };
    let loud = screams(c, &l);
    if loud > 0.02 {
        // it stands up to the ceiling
        for d in [-16.0f32, 0.0, 16.0] {
            out.push(Fx { what: Stuff::Steam, at: Vec3::new(mid.x + d, LEVEL + 2.0, mid.z), way: Vec3::new(d * 0.6, 150.0 * loud.max(0.4), -4.0), much: 1.7 * loud, hue: 0xF0F0EC });
        }
        out.push(Fx { what: Stuff::Jet, at: Vec3::new(mid.x, LEVEL, mid.z), way: Vec3::new(0.0, 26.0, -16.0), much: 0.9 * loud, hue: 0xA8B8BC });
    }
    // what is not yet cold shines, and goes on shining a while down there
    let hot = if l.soul { 0.0 } else { match b.what { GRAB | OVER => 1.0, DIP => 0.52f32.powf((b.arg & 7) as f32), UNDER => 0.52f32.powf((b.arg & 7) as f32) * (1.0 - 0.7 * c.k), LOOK | UP => 0.12, _ => 0.0 } };
    if hot > 0.05 {
        out.push(Fx { what: Stuff::Glow, at: mid + Vec3::Y * 6.0, way: Vec3::X * 90.0, much: 1.0 * hot, hue: 0xFF7A30 });
        out.push(Fx { what: Stuff::Smoke, at: mid + Vec3::Y * 4.0, way: Vec3::Y * 40.0, much: 0.4 * hot, hue: 0x6A5C54 });
    }
    if matches!(b.what, UP | LOOK | DRIP) && p.y > LEVEL + 8.0 {
        let much = match b.what { UP => 1.4, LOOK => 0.8 * (1.0 - c.k), _ => 1.0 - 0.7 * c.k };
        for d in [0.0, 0.45, 0.9] {
            let at = if body { p + q * Vec3::NEG_Y * l.drop() * d } else { p + Vec3::X * (d - 0.45) * l.half.x };
            out.push(Fx { what: Stuff::Drip, at: at - Vec3::Y * 3.0, way: Vec3::NEG_Y * (at.y - LEVEL - 3.0).max(4.0), much, hue: 0x8AA0A4 });
        }
    }
    if c.is(DIP) && b.arg & INCH == 0 && (0.5..0.8).contains(&c.k) {
        // over the edge, and down the front of it
        out.push(Fx { what: Stuff::Jet, at: Vec3::new(mid.x, EDGE, -30.0), way: Vec3::new(0.0, 4.0, -26.0), much: 1.1 * (0.8 - c.k) / 0.3, hue: 0x90A4A8 });
    }
}

fn heard(b: &Beat) -> &'static [Heard] {
    match b.what {
        GRAB => &[Heard(0.05, "vertebra", 0.5), Heard(0.40, "vertebra", 0.4), Heard(0.90, "clamp", 0.7)],
        OVER => &[Heard(0.05, "strain", 0.4), Heard(0.5, "vertebra", 0.4)],
        DIP if b.arg & INCH != 0 => &[Heard(0.10, "quench_hiss", 0.4), Heard(0.40, "quench_hiss", 0.6), Heard(0.70, "quench_hiss", 0.6)],
        DIP if b.arg & SOUL != 0 => &[Heard(0.05, "vertebra", 0.4), Heard(0.50, "splash", 0.7), Heard(0.60, "quench_hiss", 0.4)],
        DIP => &[Heard(0.05, "vertebra", 0.4), Heard(0.52, "splash", 0.9), Heard(0.54, "quench_hiss", 1.0), Heard(0.58, "steam_burst", 0.8)],
        UNDER => &[Heard(0.05, "bubbles", 0.7), Heard(0.5, "bubbles", 0.4)],
        // (one for every two of them)
        COUNT => &[Heard(0.08, "bead", 0.5), Heard(0.12, "bubbles", 0.8), Heard(0.23, "bead", 0.5), Heard(0.39, "bead", 0.5), Heard(0.45, "bubbles", 0.5), Heard(0.54, "bead", 0.5), Heard(0.69, "bead", 0.5), Heard(0.84, "bead", 0.5)],
        UP => &[Heard(0.10, "splash", 0.6), Heard(0.4, "pour", 0.6)],
        LOOK => &[Heard(0.05, "aperture", 0.4), Heard(0.3, "vertebra", 0.3)],
        DRIP => &[Heard(0.05, "pour", 0.3), Heard(0.40, "rattle", 0.4)],
        LAY => &[Heard(0.05, "vertebra", 0.4), Heard(0.76, "bump", 0.5), Heard(0.80, "clamp", 0.4)],
        HOME => &[Heard(0.1, "vertebra", 0.4)],
        _ => &[],
    }
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::QUENCH,
    draw: frame,
    calls: "the bath",
    says: "Black water, and something that kneels behind it. What comes out hot is held under here until it is quiet.",
    ways: &[
        Way { calls: "quench", says: "Under with it, and up, and under again, two to four times.", plan: quench },
        Way { calls: "temper", says: "The same, by inches. It takes longer, and holds for longer.", plan: temper },
    ],
    pose,
    hold,
    fx,
    feels,
    heard,
    hum: Some(("water", 0.4)),
    places: 0,
    ports: &[Port { at: [-72.0, 30.0, 0.0], way: [1.0, 0.0, 0.0] }, Port { at: [72.0, 30.0, 0.0], way: [1.0, 0.0, 0.0] }],
    solid: &[[-57.0, 0.0, -35.0, 57.0, 37.0, 25.0], [-46.0, 0.0, 25.0, 46.0, 104.0, 50.0], [-68.0, 0.0, -17.0, -57.0, 26.0, 17.0], [57.0, 0.0, -17.0, 68.0, 26.0, 17.0], [26.0, 0.0, -50.0, 36.0, 17.0, -40.0]],
}];
