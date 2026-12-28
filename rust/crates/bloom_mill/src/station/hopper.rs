//! A crop, as birds have one: a bag as wide as a room, let into the floor, on six long legs with their knees above its rim. In front it is open but for its ribs, and one sees who is in it. Under it
//! hangs its gullet, ten rings of bone, down through the floor and into the next hall, and at the end of that six talons that let go when it has made up its mind. Whoever runs it has a head
//! of their own, beside the rim, and one hand, as long as a man, and eats with their fingers. (-28, its foot six metres lower; runs it: head, `neck.0`)
//!
//! **Who is in it.** `Job::many`: a bit for each of its 24 places ([`place`]) in which there is *somebody*. (What is nobody's lies among them, and the picture may put it where it likes.)
//! Who goes down is who 0: whoever is in `Job::place`, if its bit is set; if it is not, they are new, come in by the rail (or by `in.1`, `in.2`, if `Job::at` is near one of them, or if they have
//! no trunk) and go down at once. The others are who 1, 2 .. in the order of their places (from 0 on in `cough` and `hold`, where nobody goes down). When somebody has gone down out of a place, everybody
//! above sinks by one: whoever was in the n-th place is in [`sinks`]`(place, n)` from then on.
//!
//! * `gulp`: one swallow; `Pass(kind)`. * `bolt`: the gate stands open: who 0 .. 3, one after another; `Pass(kind)` each. * `pick`: who 0 is had out again, by hand: `Serve(0)`, `Pass(4)`.
//! * `cough`: it all comes up, and goes down again: `Serve(1)`. * `hold`: the gate is shut, a lamp is let down, every face is looked at: `Serve(2)` when it has stopped at `place`.
//!
//! In: `in` the rail; `in.1` the gullet from the yard, at +x; `in.2` the chute from above, at the back. Out, under the talons: `out.0` jaws, `out.1` shredder, `out.2` cuber, `out.3` furnace;
//! `out.4`: on the rim, at -x: what has been picked out.

use super::vault::{cord, hand, idles, lamp_of, left_alone, limb, soft, toss, turn_of};
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Part, J};
use crate::dice::{mix, stir, Dice};
use crate::kit::{Id, F};
use crate::phrases::Hands;
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{PI, TAU};

pub const MAKE: Make = Make {
    id: "hopper",
    name: "the crop",
    sort: Sort::Station,
    room: [5.8, 5.8, 5.6],
    options: &[
        Choice { id: "gulp", name: "Swallow", about: "Feet, knees, shoulders, hands.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::LOAD },
        Choice { id: "bolt", name: "Bolt", about: "The gate stands open: all of it.", takes: takes::LIMB | takes::LOAD },
        Choice { id: "pick", name: "Pick over", about: "What is still good is taken out. It has to be let go of first.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "cough", name: "Cough", about: "The rings run upwards: what was stuck lies on the rim.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::LOAD },
        Choice { id: "hold", name: "Hold", about: "The gate is shut and a lamp is let down: somebody is looked for.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [1.5, 16.0, 17.0, 6.8],
};

// ------------------------------------------------------------------------------------------------ the shape of it, and where they lie

/// How wide the bag is at which height, from the rim down to the gullet.
const BAG: [[f32; 2]; 10] = [[2.36, 2.26], [2.42, 1.90], [2.28, 1.50], [2.02, 1.10], [1.68, 0.72], [1.34, 0.36], [1.06, 0.02], [0.84, -0.34], [0.70, -0.70], [0.63, -1.00]];
fn wide(y: f32) -> f32 {
    BAG.windows(2).find(|w| y <= w[0][1] && y >= w[1][1]).map_or(if y > 0.0 { BAG[0][0] } else { BAG[9][0] }, |w| { let u = (w[0][1] - y) / (w[0][1] - w[1][1]); w[0][0] + (w[1][0] - w[0][0]) * u })
}
/// The rings: how many, where the first is, how far from one to the next; and the talons under them.
const RINGS: usize = 10;
const FIRST: f32 = -1.16;
const STEP: f32 = 0.335;
const GATE: f32 = FIRST - STEP * RINGS as f32 - 0.02;
/// Where a thing lies on the spout.
const SPOUT: f32 = -5.42;

/// So many places, layer by layer: how many in a layer, how high, how far from the middle. The first is the next.
const LAYERS: [(u16, f32, f32); 5] = [(1, -0.02, 0.0), (3, 0.40, 0.46), (5, 0.80, 0.86), (7, 1.16, 1.20), (8, 1.50, 1.50)];
/// The middle of whoever is in the n-th place, and how they lie there: leaning on the slope, their faces as nearly to the front as it lets them.
fn lies(n: u16) -> (Vec3, Quat) {
    let mut d = Dice::new(mix(n as u64 ^ 0xC0B));
    let mut i = n.min(23);
    let (mut l, mut c) = (0usize, 1u16);
    for (k, q) in LAYERS.into_iter().enumerate() { (l, c) = (k, q.0); if i < q.0 { break; } i -= q.0; }
    let (_, y, r) = LAYERS[l];
    // (the first of each layer is at the back, where it is seen best; before the middle nobody lies, so that one sees who goes down)
    let side = if i % 2 == 0 { -1.0 } else { 1.0 };
    let a = PI + side * ((i + 1) / 2) as f32 * 4.35 / c as f32 + d.range(-0.10, 0.10) + if l % 2 == 0 { 0.0 } else { 0.14 };
    let at = Vec3::new(a.sin() * r, y + d.range(-0.05, 0.05), -a.cos() * r);
    // how far round to the front they are: there they lie on their backs, and look up
    let front = (0.5 - at.z / (r.max(0.4) * 2.0)).clamp(0.0, 1.0) * if l == 0 { 0.2 } else { 1.0 };
    let yaw = (-at.x * 0.30 * (1.0 - front) + d.range(-0.35, 0.35)) + front * side * 0.6;
    let back = 0.16 + 0.30 * (l > 0) as u8 as f32 + 0.80 * front + d.range(-0.08, 0.10);
    (at, Quat::from_rotation_y(yaw) * Quat::from_rotation_z(-at.x * 0.14 + d.range(-0.10, 0.10)) * Quat::from_rotation_x(back))
}
/// Where the n-th of its 24 places is: the bottom of the spine of whoever sits in it, in the station's own room. The game has them here between jobs.
pub fn place(_: &Spec, n: u16) -> Affine3A {
    let (at, q) = lies(n);
    Affine3A::from_rotation_translation(q, at - q * middle(crate::body::WHOLE))
}
/// Whoever was in the n-th place when somebody has gone down out of `place`: where they are from then on.
pub fn sinks(place: u16, n: u16) -> u16 {
    if n > place { n - 1 } else { n }
}
/// The middle of whatever there is of somebody, from the bottom of their spine (they are 1.65 m tall).
fn middle(has: u8) -> Vec3 {
    if has & Part::Torso.bit() != 0 || has == 0 { return Vec3::new(0.0, 0.15, 0.0); }
    let on = |p: Part| has & p.bit() != 0;
    if on(Part::Head) { Vec3::new(0.0, 0.65, 0.0) } else if on(Part::ArmL) { Vec3::new(-0.21, 0.12, 0.0) } else if on(Part::ArmR) { Vec3::new(0.21, 0.12, 0.0) } else if on(Part::LegL) { Vec3::new(-0.11, -0.36, 0.0) } else { Vec3::new(0.11, -0.36, 0.0) }
}

// ------------------------------------------------------------------------------------------------ building it

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let gut = if black { S::HOSE } else { S::GULLET };
    let mut d = k.dice.fork("crop");
    let at = |a: f32, r: f32, y: f32| Vec3::new(a.sin() * r, y, -a.cos() * r);
    // ---- the edge of the hole in the floor
    for (a, b) in [([-1.72f32, 0.02, -1.66], [1.72f32, 0.02, -1.66]), ([1.72, 0.02, 1.66], [-1.72, 0.02, 1.66]), ([-1.66, 0.02, -1.72], [-1.66, 0.02, 1.72]), ([1.66, 0.02, -1.72], [1.66, 0.02, 1.72])] { k.beam(a, b, 0.14, 0.05, S::HAZARD); }
    // ---- the bag: rusted without, and bright within from all that has slid down it. In front there is nothing but ribs, from the knees up
    const N: usize = 22;
    k.part("bag", [0.0; 3], |k| {
        for i in 0..N {
            let (a0, a1) = ((i as f32 + 0.5) / N as f32 * TAU, (i as f32 + 1.5) / N as f32 * TAU);
            let mid = (a0 + a1) * 0.5;
            let front = mid.cos() > 0.56;
            for (j, w) in BAG.windows(2).enumerate() {
                if front && w[1][1] > 0.20 { continue; }
                let dent = 0.0;
                let q = |a: f32, r: f32, y: f32| at(a, r + dent, y);
                let out = at(mid, 1.0, 0.0) - Vec3::Y * 0.5;
                k.quad([q(a0, w[0][0], w[0][1]), q(a0, w[1][0], w[1][1]), q(a1, w[1][0], w[1][1]), q(a1, w[0][0], w[0][1])], Some(out), if (i * 7 + j * 3) % 13 == 4 + s.variant as usize { S::PLATE_DARK } else if black { S::PLATE_DARK.rust(0.4, 9.0) } else { S::PLATE_RUST });
                let r = |v: f32| v - 0.035;
                k.quad([q(a0, r(w[0][0]), w[0][1]), q(a0, r(w[1][0]), w[1][1]), q(a1, r(w[1][0]), w[1][1]), q(a1, r(w[0][0]), w[0][1])], Some(-out), if j < 2 { S::PLATE.lit(0.8) } else { S::STEEL.rust(0.22, 6.0).lit(0.80) });
            }
        }
        // the rim, as thick as a thigh, worn where it is held on to
        let rim: Vec<(Vec3, f32)> = (0..=24).map(|i| (at(i as f32 / 24.0 * TAU, BAG[0][0], BAG[0][1]), 0.075 + d.range(-0.008, 0.012))).collect();
        k.gut(&rim, 6, S::HIDE);
        // ribs, that hold it as fingers hold a cup
        for i in 0..14 {
            let a = (i as f32 + 0.5) / 14.0 * TAU;
            let front = a.cos() > 0.56;
            let path: Vec<(Vec3, f32)> = BAG.iter().rev().map(|q| (at(a + 0.03 * (q[1] * 3.0 + i as f32).sin(), q[0] + 0.03, q[1]), 0.030 + 0.030 * ((q[1] + 1.0) / 3.3).clamp(0.0, 1.0).sqrt() + d.range(-0.004, 0.006))).collect();
            k.gut(&path, 6, if i == 5 + s.variant as usize { S::STEEL } else { bone });
            if front { k.tube((path[5].0 + at(a, 0.05, 0.0)).into(), (path[8].0 + at(a, 0.05, 0.0)).into(), 0.018, 5, S::STEEL); }
        }
        // the skin between them, in front, below: straps
        for y in [0.62f32, 1.28] { let r = wide(y) + 0.045; for i in 0..6 { let (a, b) = (-0.92 + 0.307 * i as f32, -0.92 + 0.307 * (i + 1) as f32); if y > 1.0 && (i == 2 || i == 3) { continue; } k.beam(at(a, r, y).into(), at(b, r, y).into(), 0.012, 0.09, S::HIDE); } }
        // veins
        for i in 0..5 { let a = PI + (i as f32 - 2.0) * 0.52; let w: Vec<(Vec3, f32)> = [1.7f32, 1.1, 0.5, 0.0, -0.5, -0.95].into_iter().enumerate().map(|(j, y)| (at(a + 0.10 * ((j * 2 + i) as f32).sin(), wide(y) + 0.05, y), 0.040 - 0.004 * j as f32)).collect(); k.gut(&w, 5, S::SINEW_DARK); }
        k.lathe([0.0, -1.06, 0.0], [0.0, 1.0, 0.0], &[[0.66, 0.0], [0.72, 0.03], [0.72, 0.10], [0.66, 0.12]], 14, S::IRON);
    });
    // ---- six legs, their knees higher than its back: whoever stands before it stands between the first two
    let foot = k.cast(|k| { for q in [-0.7f32, 0.0, 0.7] { k.talon([0.0, 0.06, 0.0], [q.sin(), -0.10, -q.cos()], [0.0, -1.0, 0.0], 0.26, 0.036, S::STEEL); } k.lathe([0.0, 0.03, 0.0], [0.0, 1.0, 0.0], &[[0.05, 0.0], [0.085, 0.05], [0.05, 0.14]], 7, S::IRON); });
    for (i, (deg, knee)) in [(29.0f32, 2.92f32), (-29.0, 3.05), (101.0, 3.20), (-101.0, 3.02), (152.0, 3.42), (-152.0, 3.30)].into_iter().enumerate() {
        let a = deg.to_radians();
        let g = |r: f32, y: f32, w: f32| (at(a, r, y), w);
        k.gut(&[g(1.72, 0.74, 0.060), g(2.10, 1.05, 0.125), g(2.44, 1.90, 0.105), g(2.62, knee - 0.28, 0.085), g(2.70, knee, 0.120), g(2.76, knee - 0.30, 0.088), g(2.72, 1.55, 0.066), g(2.70, 0.60, 0.060), g(2.70, 0.08, 0.075)], 7, bone);
        k.gut(&[g(2.02, 1.35, 0.022), g(2.40, 2.30, 0.034), g(2.64, knee + 0.10, 0.020), g(2.82, knee - 0.45, 0.032), g(2.80, 0.9, 0.022), g(2.73, 0.2, 0.012)], 5, S::SINEW);
        k.talon(at(a, 2.72, knee + 0.02).into(), at(a, 0.6, 0.8).into(), [0.0, 1.0, 0.0], 0.30, 0.045, bone);
        let p = at(a, 2.70, 0.0);
        k.put_at(&foot, p.into(), [0.0, -deg, 0.0]);
        if i < 4 { k.block(p.into(), [0.34, 2.0, 0.34]); }
    }
    k.block([0.0, 0.0, 0.0], [3.6, 1.2, 3.6]);
    // ---- its gullet: rings, and what keeps them together. One sees between them
    for i in 0..RINGS {
        let y = FIRST - STEP * i as f32;
        k.part(RING[i], [0.0, y, 0.0], |k| {
            let r = 0.66 - 0.006 * i as f32;
            let w: Vec<(Vec3, f32)> = (0..=14).map(|j| { let a = j as f32 / 14.0 * TAU; (at(a, r, 0.0), 0.072 + 0.014 * (a * 3.0 + i as f32).sin()) }).collect();
            k.gut(&w, 6, gut);
            for j in 0..3 { let a = (j as f32 / 3.0 + 0.09 * i as f32) * TAU; k.talon(at(a, r + 0.05, 0.0).into(), at(a, 1.0, 0.0).into(), [0.0, -1.0, 0.0], 0.16, 0.030, bone); }
        });
    }
    for i in 0..7 { let a = (i as f32 + 0.3) / 7.0 * TAU; let w: Vec<(Vec3, f32)> = (0..=6).map(|j| { let u = j as f32 / 6.0; (at(a + 0.25 * (u * 4.0 + i as f32).sin(), 0.69, -0.96 + (GATE + 0.96) * u), 0.020 + 0.012 * (u * 9.0 + i as f32).sin().abs()) }).collect(); k.gut(&w, 5, if i % 2 == 0 { S::SINEW } else { S::SINEW_DARK }); }
    k.lathe([0.0, GATE - 0.06, 0.0], [0.0, 1.0, 0.0], &[[0.60, 0.0], [0.74, 0.02], [0.74, 0.14], [0.62, 0.17]], 14, S::BLACK_IRON);
    k.lamp([0.0, -2.0, 0.0], [1.0, 0.24, 0.08], 3.6);
    k.lamp([0.0, GATE - 0.7, 0.0], [1.0, 0.34, 0.10], 4.2);
    // ---- six talons that shut under it, and a spout that is turned to where it is wanted
    for i in 0..6 {
        let deg = i as f32 * 60.0 + 30.0;
        let a = deg.to_radians();
        k.part_r(TALON[i], at(a, 0.60, GATE - 0.08).into(), [0.0, -deg, 0.0], |k| {
            k.tube([-0.09, 0.0, 0.0], [0.09, 0.0, 0.0], 0.055, 7, S::STEEL);
            k.gut(&[(Vec3::ZERO, 0.066), (Vec3::new(0.0, -0.26, -0.10), 0.074), (Vec3::new(0.0, -0.52, 0.04), 0.060), (Vec3::new(0.0, -0.72, 0.30), 0.038), (Vec3::new(0.0, -0.80, 0.54), 0.010)], 6, bone);
            k.gut(&[(Vec3::new(0.0, 0.02, -0.06), 0.016), (Vec3::new(0.0, -0.26, -0.20), 0.026), (Vec3::new(0.0, -0.50, -0.05), 0.012)], 5, S::SINEW);
        });
    }
    k.beam([-0.9, GATE + 0.02, 0.78], [-0.9, SPOUT - 0.4, 0.78], 0.10, 0.10, S::PLATE_DARK);
    k.beam([-0.9, GATE + 0.06, 0.78], [0.0, GATE + 0.06, 0.66], 0.08, 0.08, S::PLATE_DARK);
    k.beam([-0.9, SPOUT - 0.34, 0.78], [0.0, SPOUT - 0.34, 0.0], 0.10, 0.10, S::PLATE_DARK);
    k.part("spout", [0.0, SPOUT - 0.24, 0.0], |k| {
        k.lathe([0.0, -0.12, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.30, 0.04], [0.30, 0.10], [0.12, 0.12]], 10, S::IRON);
        for (x, w, m) in [(0.0f32, 0.62f32, S::STEEL), (-0.36, 0.30, S::PLATE_RUST), (0.36, 0.30, S::PLATE_RUST)] {
            let lift = if x == 0.0 { 0.0 } else { 0.10 };
            let (a, b) = (Vec3::new(x, 0.12 + lift, 0.50), Vec3::new(x, -0.24 + lift, -1.16));
            k.beam(a.into(), b.into(), if x == 0.0 { w } else { 0.05 }, if x == 0.0 { 0.04 } else { w }, m);
        }
    });
    for (i, (x, z)) in [(-1.0f32, 0.0f32), (0.0, -1.0), (1.0, 0.0), (0.0, 1.0)].into_iter().enumerate() { k.socket(&format!("out.{i}"), [x * 1.22, SPOUT - 0.44, z * 1.22], [x, 0.0, z]); }
    // ---- what is nobody's: arms, legs, that have been in it for so long that it does not count them
    for g in 0..4 {
        let deg = g as f32 * 90.0 + 35.0;
        k.part(HEAP[g], [0.0, 0.55, 0.0], |k| {
            for i in 0..5 {
                let a = (deg + d.range(-46.0, 46.0)).to_radians();
                let (r, y) = (d.range(0.35, 1.35), d.range(-0.55, 0.45));
                let y = y.max(r * 0.62 - 0.72);
                let q = Quat::from_rotation_y(d.range(0.0, TAU)) * Quat::from_rotation_x(d.range(-1.35, -0.55));
                k.within(Affine3A::from_rotation_translation(q, at(a, r, y)), |k| lost(k, (g * 5 + i) as u64 ^ (s.variant as u64) << 8));
                // (by a wire of its own, that has caught on a rivet)
                let w = wide(y + 0.55) - 0.02;
                k.gut(&[(at(a, r, y), 0.010), (at(a + 0.05, (r + w) * 0.5, y - 0.06), 0.008), (at(a, w, y + 0.10), 0.006)], 4, if i % 2 == 0 { S::SINEW_DARK } else { S::COPPER });
            }
        });
    }
    // ---- where things come from: out of the yard, by a hose as thick as a barrel; from the floors above, by a chute
    k.hose_still(&[[2.86, 3.72, 1.40], [2.60, 3.62, 1.30], [2.28, 3.36, 1.14], [2.04, 3.04, 1.02]], 0.40, S::HOSE);
    k.gut(&[(Vec3::new(2.10, 3.10, 1.05), 0.45), (Vec3::new(2.02, 3.01, 1.01), 0.47), (Vec3::new(1.96, 2.94, 0.98), 0.43)], 12, S::IRON);
    k.beam([2.62, 3.30, 1.34], [2.62, 3.05, 0.52], 0.09, 0.09, S::BLACK_IRON);
    k.beam([2.62, 3.30, 1.34], [2.62, 0.0, 1.60], 0.09, 0.09, S::BLACK_IRON);
    k.socket("in.1", [2.04, 3.02, 1.02], [-0.66, -0.72, -0.20]);
    for (x, w, h) in [(0.0f32, 0.78f32, 0.05f32), (-0.40, 0.05, 0.36), (0.40, 0.05, 0.36)] { k.beam([-0.55 + x, 3.94 + h * 0.4, 2.70], [-0.55 + x, 3.16 + h * 0.4, 1.86], w, h, if w > 0.5 { S::STEEL.lit(0.8) } else { S::PLATE_RUST }); }
    k.both(|k| { k.beam([1.02, 3.60, 2.66], [0.10, 3.60, 2.42], 0.08, 0.08, S::BLACK_IRON); });
    for x in [-1.02f32, 1.02] { k.beam([x, 0.0, 2.66], [x, 3.70, 2.66], 0.09, 0.09, S::BLACK_IRON); }
    k.socket("in.2", [-0.55, 3.30, 1.90], [0.0, -0.68, -0.73]);
    // ---- a tray on the rim, for what has been taken out again
    k.part("tray", [-2.16, 2.40, 1.30], |k| {
        k.cube([0.0, 0.0, 0.0], [0.86, 0.04, 0.50], S::GRATE.lit(1.2));
        for z in [-0.25f32, 0.25] { k.beam([-0.43, 0.05, z], [0.43, 0.05, z], 0.03, 0.10, S::BRASS); }
        k.beam([-0.43, 0.05, -0.25], [-0.43, 0.05, 0.25], 0.03, 0.10, S::BRASS);
    });
    for z in [1.10f32, 1.50] { k.beam([-2.95, 2.355, z], [-1.80, 2.355, z], 0.045, 0.05, S::IRON); }
    k.beam([-2.84, 2.34, 1.30], [-2.70, 1.2, 1.0], 0.07, 0.07, S::IRON);
    k.beam([-2.70, 1.2, 1.0], [-2.62, 1.0, 0.62], 0.07, 0.07, S::IRON);
    k.socket("out.4", [-2.86, 2.46, 1.30], [-1.0, 0.0, 0.0]);
    // ---- a lamp on a wire, that is let down into it when somebody is looked for
    let lamp = k.part("lamp", [0.55, 4.52, 0.62], |k| {
        k.cage_lamp([0.0, 0.0, 0.0], [0.0, -1.0, 0.0], 0.13, if black { S::LAMP_COLD } else { S::LAMP_AMBER }, if black { [0.50, 0.64, 0.80] } else { [0.80, 0.62, 0.38] }, 6.0);
        k.tube([0.0, 0.0, 0.0], [0.0, 0.10, 0.0], 0.03, 6, S::IRON);
        k.lathe([0.0, 0.02, 0.0], [0.0, -1.0, 0.0], &[[0.05, 0.0], [0.24, 0.10], [0.25, 0.12]], 10, S::PLATE_DARK);
    });
    k.beam([0.55, 5.62, 0.62], [0.55, 5.62, 2.72], 0.08, 0.10, S::BLACK_IRON);
    k.lathe([0.55, 5.56, 0.56], [0.0, 0.0, 1.0], &[[0.04, 0.0], [0.13, 0.01], [0.13, 0.11], [0.04, 0.12]], 10, S::IRON);
    k.cable("lamp.wire", (0, [0.55, 5.50, 0.62]), (lamp, [0.0, 0.10, 0.0]), 4.4, 0.012, S::STEEL);
    // ---- whoever runs it: beside the rim, on a neck that has been lengthened, so that it can look in
    let mut on = 0;
    for (i, (p, long)) in [([1.92, 1.02, -1.62], 0.24f32), ([0.0, 0.24, 0.0], 0.20), ([0.0, 0.20, 0.0], 0.16)].into_iter().enumerate() {
        on = k.on(on, |k| k.part(NK[i], p, |k| {
            let one = k.vertebra(bone);
            let w = 0.25 - 0.045 * i as f32;
            for j in 0..2 { k.put(&one, Affine3A::from_scale_rotation_translation(Vec3::new(w, long * 0.55, w), Quat::IDENTITY, Vec3::Y * long * (0.25 + 0.5 * j as f32))); }
            k.tube([0.0, -0.03, 0.0], [0.0, long + 0.02, 0.0], w * 0.34, 6, S::SINEW_DARK);
        }));
    }
    k.gut(&[(Vec3::new(1.55, 0.66, -0.86), 0.10), (Vec3::new(1.84, 0.70, -1.22), 0.12), (Vec3::new(1.96, 0.84, -1.52), 0.13), (Vec3::new(1.92, 1.04, -1.62), 0.10)], 7, bone);
    k.on(on, |k| { throat::throat_in(k, 0, [0.0, 0.30, -0.02], true, s.house); });
    // ---- and one hand. It stands on the rim at the back
    k.stand([1.12, 2.20, 1.94], [0.62, 0.20, 0.50], S::IRON).panel(F::Sides, 0.03);
    for x in [0.86f32, 1.36] { k.beam([x, 2.22, 2.10], [x + 0.1, 2.0, 2.64], 0.09, 0.12, S::BLACK_IRON); }
    limb(k, "hand", [1.12, 2.40, 1.90], [0.0; 3], Size { upper: 2.12, fore: 2.02, heft: 0.215 }, Look::Bone, Tool::Hand(0.52), [1.30, 2.62, 0.25], [-0.10, -0.72, -0.60]);
    cord(k, "vein", (0, [1.02, 3.66, 2.66], [0.0, 0.6, -1.0]), (k.arms[0].upper, [0.0, 1.1, 0.16], [0.0, -0.3, 1.0]), 3.2, [0.050, 0.040], 18, 0.3, S::HOSE);
    dock::build(k, s);
}
/// An arm or a leg that was somebody's, from its root down.
pub(super) fn lost(k: &mut Bench, seed: u64) {
    let mut d = Dice::new(mix(seed ^ 0x1057));
    let leg = d.chance(0.45);
    let (m, j) = (*d.pick(&[S::SHELL, S::SHELL.lit(0.7), S::WARNING, S::ENAMEL, S::SHELL.dyed(0x3B4C7C, 0.8).lit(0.5), S::PLATE_DARK]), S::BLACK_IRON);
    let (a, b, w) = if leg { (0.36, 0.28, 0.052) } else { (0.24, 0.21, 0.037) };
    let bend = d.range(0.2, 1.3);
    let e = Vec3::new(0.0, -a, 0.0);
    let dir = Quat::from_rotation_x(if leg { bend } else { -bend }) * Vec3::NEG_Y;
    k.gut(&[(Vec3::ZERO, w * 0.8), (e * 0.2, w), (e * 0.9, w * 0.82)], 6, m);
    k.gut(&[(e * 0.86, w * 0.62), (e, w * 0.74), (e + dir * 0.06, w * 0.6)], 6, j);
    k.gut(&[(e + dir * 0.05, w * 0.84), (e + dir * b * 0.9, w * 0.66)], 6, m);
    let h = e + dir * b;
    if leg { let toe = Quat::from_rotation_x(-1.35) * dir; k.gut(&[(h - dir * 0.03, w * 0.62), (h + dir * 0.03, w * 0.8), (h + dir * 0.03 + toe * 0.15, w * 0.6)], 6, j); }
    else { k.gut(&[(h - dir * 0.02, w * 0.5), (h + dir * 0.045, w * 0.86)], 5, j); for i in 0..4 { let x = -0.027 + 0.018 * i as f32; let q = Quat::from_rotation_x(d.range(-1.0, 0.2)) * dir; k.gut(&[(h + dir * 0.045 + Vec3::X * x, 0.010), (h + dir * 0.045 + Vec3::X * x * 1.4 + q * 0.06, 0.009)], 4, j); } }
    // (what still hangs out of it)
    k.gut(&[(Vec3::ZERO, 0.012), (Vec3::new(0.03, 0.05, 0.02), 0.009), (Vec3::new(0.08, 0.05, 0.05), 0.004)], 4, S::COPPER);
}
const RING: [&str; RINGS] = ["ring0", "ring1", "ring2", "ring3", "ring4", "ring5", "ring6", "ring7", "ring8", "ring9"];
const TALON: [&str; 6] = ["talon0", "talon1", "talon2", "talon3", "talon4", "talon5"];
const HEAP: [&str; 4] = ["heap0", "heap1", "heap2", "heap3"];
const NK: [&str; 3] = ["nk0", "nk1", "nk2"];

// ------------------------------------------------------------------------------------------------ what it does by itself

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    throat::alive(rig, p, n, 0);
    let b = |x: &str| rig.bone(x);
    let (c, seed) = (n.clock, n.seed as u64 ^ 0xC0);
    let alone = left_alone(n);
    let near = since(n.clocks.near, 1.0, 1.8);
    let eyes = n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -4.0));
    // ---- it breathes, and now and then it swallows, though there is nothing to swallow; if somebody leans in to look, it does so slowly, and wider
    let breath = (c * 0.72).sin();
    p.grow[b("bag") as usize] = Vec3::new(1.0 + 0.006 * breath, 1.0, 1.0 + 0.006 * breath);
    let (j, u) = turn_of(c, 10.5);
    let mut wave = |k: usize, at: f32, much: f32| { let x = (at - k as f32 * 0.17) / 0.42; if (0.0..1.0).contains(&x) { p.grow[b(RING[k]) as usize] *= 1.0 + much * (x * PI).sin() * (1.0 - 0.6 * x); } };
    for k in 0..RINGS {
        if toss(j, seed) < 0.6 { wave(k, u, 0.10 * alone); }
        if n.clocks.near >= 0.0 { let (_, v) = turn_of(n.clocks.near, 5.4); wave(k, v * 0.62 - 0.3, 0.24 * alone); }
        wave(k, (c * 0.35).rem_euclid(3.0), 0.02);
    }
    // ---- the talons lick one another
    for i in 0..6 { p.turn(b(TALON[i]), Vec3::X, (3.0 * stir(c * 0.6, seed ^ i as u64) + 5.0 * soft(stir(c * 0.33 + i as f32 * 0.4, seed ^ 9) * 1.5)) * alone); }
    p.turn(b("spout"), Vec3::Y, 1.5 * stir(c * 0.2, seed ^ 10));
    // ---- what lies in it settles, and settles
    for i in 0..4 { let q = b(HEAP[i]); p.slide(q, Vec3::Y * 0.018 * stir(c * 0.21, seed ^ (20 + i as u64))); p.turn(q, Vec3::Y, 1.6 * stir(c * 0.17, seed ^ (24 + i as u64))); p.turn(q, Vec3::X, 1.2 * stir(c * 0.19, seed ^ (28 + i as u64))); }
    // ---- its face: into the bag; then out, along the gallery; then in again. If there is somebody, to them, and closer
    let (j, u) = turn_of(c, 7.0);
    let look = |j: i32| if toss(j, seed ^ 40) < 0.62 { 118.0 + 34.0 * toss(j, seed ^ 41) } else { -20.0 + 60.0 * toss(j, seed ^ 42) };
    let own = look(j - 1) + (look(j) - look(j - 1)) * soft(u / 1.3);
    let you = -(eyes.x - 1.92).atan2(-(eyes.z + 1.62)).to_degrees();
    let yaw = own * alone * (1.0 - near) + you * near * alone;
    p.turn(b("nk0"), Vec3::Y, yaw * 0.34);
    p.turn(b("nk1"), Vec3::Y, yaw * 0.33);
    p.turn(b("nk2"), Vec3::Y, yaw * 0.33);
    let into = (yaw / 118.0).clamp(0.0, 1.0);
    p.turn(b("nk0"), Vec3::X, -9.0 * into - 16.0 * near * alone + 2.0 * stir(c * 0.5, seed ^ 43));
    p.turn(b("nk1"), Vec3::X, -10.0 * into - 8.0 * near * alone + 2.0 * stir(c * 0.44, seed ^ 44));
    p.turn(b("nk2"), Vec3::X, -6.0 * into + 14.0 * near * alone + 2.0 * stir(c * 0.6, seed ^ 45));
    // ---- the lamp hangs still, high up
    p.turn(b("lamp"), Vec3::X, 2.0 * stir(c * 0.4, seed ^ 50));
    p.lamp[lamp_of(rig, "lamp")] = 0.92 + 0.06 * stir(c * 3.0, seed ^ 51);
    // ---- the hand lies on the rim and drums with its fingers; or reaches in, takes something by two of them, turns it over and lays it straight. When somebody comes it is held before them: so far
    let (j, u) = turn_of(c, 9.0);
    let in_ = soft((u - 0.8) / 1.8) * soft((8.2 - u) / 1.5) * alone * (1.0 - near) * (toss(j, seed ^ 60) < 0.7) as u8 as f32;
    let a = PI + (toss(j, seed ^ 61) - 0.5) * 3.6;
    let r = 0.5 + 0.8 * toss(j, seed ^ 62);
    let to = Vec3::new(a.sin() * r, 1.02 + 0.45 * r, -a.cos() * r);
    let home = Vec3::new(1.30, 2.62, 0.25);
    let stirs = Vec3::new(0.12 * (c * 1.1).sin(), 0.05 * (c * 1.7).sin(), 0.10 * (c * 0.9).cos()) * in_;
    let bar = (Vec3::new((eyes.x * 0.3).clamp(-0.7, 0.7), 2.44, -1.95) - home) * near * alone;
    let drum = soft(stir(c * 2.3, seed ^ 63) * 2.0) * (1.0 - in_);
    idles(rig, p, "hand", (to - home) * in_ + stirs + bar + Vec3::Y * 0.02 * breath, [-26.0 * in_ + 34.0 * near * alone, 0.0], 0.30 + 0.25 * stir(c * 0.9, seed ^ 64) + 0.25 * drum * alone + 0.35 * near);
    dock::habit(rig, p, n);
}

// ------------------------------------------------------------------------------------------------ what it does with somebody

struct Crop { bag: Id, rings: [Id; RINGS], tal: [Id; 6], spout: Id, heap: [Id; 4], nk: [Id; 3], lamp: Id, light: usize, tray: Id }
impl Crop {
    fn of(rig: &Rig) -> Crop {
        let b = |n: &str| rig.bone(n);
        Crop { bag: b("bag"), rings: RING.map(b), tal: TALON.map(b), spout: b("spout"), heap: HEAP.map(b), nk: NK.map(b), lamp: b("lamp"), light: lamp_of(rig, "lamp"), tray: b("tray") }
    }
    /// Something goes down past the rings from the `a`-th to before the `b`-th, `one` second from each to the next: they swell as it comes and shut behind it.
    #[allow(clippy::too_many_arguments)]
    fn wave(&self, s: &mut Score, t: f32, a: usize, b: usize, one: f32, deep: f32) {
        for i in a..b.min(RINGS) {
            let t = (t + one * (i - a) as f32 - 0.16).max(0.0);
            let q = s.go(self.rings[i], Dof::Size, t, 0.20, deep, Ease::Soft);
            let q = s.go(self.rings[i], Dof::Size, q, 0.22, -deep * 0.45, Ease::Soft);
            s.go(self.rings[i], Dof::Size, q, 0.40, 0.0, Ease::Soft);
        }
        s.sound(t, "arm.mill.swallow", Spot::On(self.rings[a.min(RINGS - 1)], Vec3::ZERO), 0.7, s.dice.clone().range(0.85, 1.05));
    }
    /// The other way.
    fn wave_up(&self, s: &mut Score, t: f32, one: f32, deep: f32) -> f32 {
        for i in 0..RINGS {
            let t = t + one * (RINGS - 1 - i) as f32;
            let q = s.go(self.rings[i], Dof::Size, t, 0.16, deep, Ease::Soft);
            let q = s.go(self.rings[i], Dof::Size, q, 0.18, -deep * 0.5, Ease::Soft);
            s.go(self.rings[i], Dof::Size, q, 0.3, 0.0, Ease::Soft);
        }
        t + one * RINGS as f32
    }
    /// The talons open, one after another, or shut.
    fn gate(&self, s: &mut Score, t: f32, open: bool, one: f32) -> f32 {
        let from = s.dice.below(6);
        for i in 0..6 { let b = self.tal[(from + i) % 6]; let q = s.go(b, Dof::RX, t + 0.05 * i as f32, one, if open { 58.0 } else { 0.0 }, if open { Ease::Snap } else { Ease::Hit }); if i % 2 == 0 { s.sound(q, "arm.mill.talon", Spot::On(b, Vec3::ZERO), 0.45, 0.9 + 0.05 * i as f32); } }
        t + 0.25 + one
    }
    /// The spout is turned to one of the four ways.
    fn points(&self, s: &mut Score, t: f32, kind: u8) -> f32 {
        let deg = [90.0f32, 0.0, -90.0, 180.0][kind as usize & 3];
        let secs = 0.5 + deg.abs() / 130.0;
        s.hum(t, secs, "arm.on.mill.belt", Spot::On(self.spout, Vec3::ZERO), 0.35, 0.8);
        s.go(self.spout, Dof::RY, t, secs, deg, Ease::Oil)
    }
    /// All that lies in it goes down so far, and comes up again slowly, as what has been held under does.
    fn heaves(&self, s: &mut Score, t: f32, deep: f32, secs: f32) {
        for (i, b) in self.heap.into_iter().enumerate() {
            let t = t + 0.05 * i as f32;
            let k = s.dice.range(0.7, 1.2);
            let q = s.go(b, Dof::Y, t, secs * 0.3, -deep * k, Ease::In);
            let (rx, rz) = (s.dice.range(-7.0, 7.0), s.dice.range(-7.0, 7.0));
            s.go(b, Dof::RX, t, secs * 0.4, rx, Ease::Soft);
            s.go(b, Dof::RZ, t, secs * 0.4, rz, Ease::Soft);
            s.go(b, Dof::Y, q + 0.2, secs, -deep * 0.15 * k, Ease::Soft);
            s.go(b, Dof::RX, q + 0.3, secs, rx * 0.2, Ease::Soft);
            s.go(b, Dof::RZ, q + 0.3, secs, rz * 0.2, Ease::Soft);
        }
        let q = s.go(self.bag, Dof::Wide, t, 0.25, -0.030 * (deep * 3.0).min(1.0), Ease::Soft);
        s.go(self.bag, Dof::Wide, q, 0.6, 0.0, Ease::Soft);
    }
    /// Whoever runs it looks there: 0 along the gallery, 130 into the bag; and up, or down.
    fn looks(&self, s: &mut Score, t: f32, secs: f32, yaw: f32, up: f32) {
        for (i, b) in self.nk.into_iter().enumerate() { s.go(b, Dof::RY, t + 0.05 * i as f32, secs, yaw / 3.0, Ease::Soft); s.go(b, Dof::RX, t, secs, [-9.0, -10.0, -4.0][i] * (yaw / 118.0).clamp(0.0, 1.0) + up * [0.2, 0.3, 0.5][i], Ease::Soft); }
    }
}
/// Whoever it is, or whatever there is of them: its middle goes there.
#[allow(clippy::too_many_arguments)]
fn puts(s: &mut Score, who: u8, has: u8, tall: f32, t: f32, secs: f32, at: Vec3, turn: Quat, e: Ease) -> f32 {
    if has & 63 == Part::Head.bit() { s.perch(who, t, secs, Spot::At(at - turn * Vec3::Y * 0.2), turn, e) }
    else { s.seat(who, t, secs, Spot::At(at - turn * middle(has) * (tall / 1.65)), turn, e) }
}
const ARMS: [(J, u8, f32); 2] = [(J::WristL, 4, -1.0), (J::WristR, 8, 1.0)];
/// Somebody else who is in it: which of the score's people, where, and where to in the end.
#[derive(Clone, Copy)]
struct Other { who: u8, from: u16, to: u16 }

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let g = Crop::of(rig);
    let worn = s.dice.range(0.1, 0.5);
    let m = Hands::new(j.cruel, worn, 1.15 - 0.30 * j.cruel);
    let mut h = hand(&mut s, rig, "hand");
    let bit = |n: u16| j.many >> n & 1 == 1;
    let from = (j.place as u16).min(23);
    // ---- who else is there, and what will become of them
    let goes = j.option <= 2;
    let new = !bit(from);
    let sink = goes && !new;
    let mut others: Vec<Other> = (0..24u16).filter(|n| bit(*n) && !(goes && *n == from)).enumerate().map(|(i, n)| Other { who: i as u8 + goes as u8, from: n, to: if sink { sinks(from, n) } else { n } }).collect();
    // (whoever asks and says nobody means the one at the desk's place)
    if !goes && others.is_empty() && j.has != 0 { others.push(Other { who: 0, from, to: from }); }
    for o in &others {
        let (at, q) = lies(o.from);
        puts(&mut s, o.who, 63, 1.65, 0.0, 0.0, at, q, Ease::Line);
        s.fight(o.who, 0.0, 0.1, 0.25 + 0.4 * s.dice.clone().f());
    }
    match j.option {
        1 => bolts(&mut s, j, &g, &m, &mut h, &others),
        2 => picks(&mut s, rig, j, &g, &m, &mut h, &others, from),
        3 => coughs(&mut s, j, &g, &m, &mut h, &others),
        4 => looks_for(&mut s, rig, j, &g, &m, &mut h, &others, from),
        _ => gulps(&mut s, rig, j, &g, &m, &mut h, &others, new.then_some(()).map_or(Some(from), |_| None)),
    }
    s.done()
}
/// The others when somebody goes down among them: what they lay on is gone. They slide after it; they climb; and are lower than they were, or where they were.
fn slides_after(s: &mut Score, m: &Hands, others: &[Other], t: f32) {
    for o in others {
        let ((a, qa), (b, qb)) = (lies(o.from), lies(o.to));
        let t = t + 0.10 * (o.from as f32).sqrt() + s.dice.range(0.0, 0.25);
        let down = Vec3::new(b.x * 0.72, b.y - s.dice.range(0.22, 0.40), b.z * 0.72);
        let _ = a;
        s.fight(o.who, t - 0.4, 0.3, 1.0);
        let q = puts(s, o.who, 63, 1.65, t, m.secsish(0.7), down, qa.slerp(qb, 0.5) * Quat::from_rotation_x(-0.22), Ease::In);
        // (one hand goes up, for whatever there is)
        if s.dice.chance(0.65) {
            let (w, x) = *s.dice.pick(&[(J::WristL, -1.0f32), (J::WristR, 1.0)]);
            let up = Spot::At(down + qb * Vec3::new(x * 0.24, 0.52, -0.16));
            s.pin(o.who, w, t + 0.1, 0.35, up, 0.85, Ease::Snap);
            s.pin(o.who, w, q + 1.0, 0.5, up, 0.0, Ease::Soft);
        }
        // ---- up again, in two goes, as far as it lets them
        let q = puts(s, o.who, 63, 1.65, q + s.dice.clone().range(0.2, 0.8), m.secsish(0.8), down.lerp(b, 0.7), qa.slerp(qb, 0.8), Ease::Notch(2));
        let q = puts(s, o.who, 63, 1.65, q + 0.25, m.secsish(0.9), b, qb, Ease::Soft);
        s.fight(o.who, q, 0.6, 0.35);
    }
}

/// One swallow. `from`: out of which place, or `None`: they are only just coming.
#[allow(clippy::too_many_arguments)]
fn gulps(s: &mut Score, rig: &Rig, j: &Job, g: &Crop, m: &Hands, h: &mut Hand, others: &[Other], from: Option<u16>) {
    let (has, tall) = (j.has, j.tall.clamp(1.2, 2.5));
    let trunk = has & 2 != 0;
    let alive = j.awake && has & 1 != 0;
    let arms: Vec<(J, f32)> = ARMS.into_iter().filter(|a| has & a.1 != 0 && trunk).map(|a| (a.0, a.2)).collect();
    g.points(s, 0.3, j.kind);
    let mut t;
    let mut lands = Vec3::new(s.dice.range(-0.35, 0.35), 1.22, s.dice.range(-0.55, -0.20));
    match from {
        Some(n) => {
            // ---- they have been in it for so long, and it is their turn
            let (at, q) = lies(n);
            if has != 0 { puts(s, 0, has, tall, 0.0, 0.0, at, q, Ease::Line); s.fight(0, 0.0, 0.1, j.fight * 0.7); }
            t = m.secsish(0.7);
            g.looks(s, 0.1, 0.7, 128.0, 0.0);
            if alive { s.say(0.3, Voice::Head, "turn"); }
            // (a finger comes down, and it is this one)
            h.t = 0.2;
            let touch = if has & 1 != 0 { Spot::limb(J::Head, [0.05, 0.23, 0.0]) } else { Spot::At(at + Vec3::Y * 0.2) };
            s.point(h, Way::Dir(Vec3::new(-0.15, -1.0, -0.25).normalize()), 0.6);
            s.open(h, 0.05, 0.5, Ease::Soft);
            s.to(h, touch.off([0.0, 0.45, 0.10]), m.secsish(0.9), Ease::Soft);
            s.to(h, touch, m.secsish(0.4), Ease::Stalk);
            s.sound(h.t, "arm.mill.tap", touch, 0.4, 0.6);
            s.cue(h.t, What::Dread(0.4));
            s.sees(0, h.t - 0.6, Some(Spot::On(rig.arms[0].tool, Vec3::NEG_Y * 0.4)));
            s.wait(h, m.secsish(0.2 + 0.7 * j.cruel));
            if alive { s.say(h.t, Voice::Victim, "turn"); }
            t = t.max(h.t);
            lands = at;
        }
        None => {
            t = comes_in(s, rig, j, g, m, h, others, has, tall, &mut lands, alive);
        }
    }
    s.home(h, 1.1);
    // ---- up the ribs in front, hand over hand, to where there is somebody; and down again
    if trunk && !arms.is_empty() && alive && (from.is_none() || s.dice.chance(0.5)) {
        for go in 0..s.dice.int(1, 2) {
            let x = s.dice.range(-0.30, 0.30);
            let y = 1.18 + 0.12 * go as f32;
            let front = Vec3::new(x, y, -wide(y) * 0.70);
            let t0 = t;
            t = puts(s, 0, has, tall, t, m.secsish(0.9), front, Quat::from_rotation_y(-x * 0.4) * Quat::from_rotation_x(-0.10), Ease::Notch(2));
            for (i, (w, side)) in arms.iter().enumerate() {
                let hold = |y: f32| Spot::At(Vec3::new(x + side * 0.27, y, -wide(y) + 0.07));
                s.pin(0, *w, t0 + 0.2 + 0.18 * i as f32, 0.35, hold(y + 0.42), 0.9, Ease::Snap);
                s.sound(t0 + 0.55 + 0.18 * i as f32, "arm.mill.finger", hold(y + 0.4), 0.4, 1.1);
            }
            s.fight(0, t0, 0.3, 1.0);
            // (their face between two ribs, and yours)
            let you = if j.at.length() > 0.1 && j.at.z < -1.0 { j.at } else { Vec3::new(0.3, 1.6, -4.2) };
            s.sees(0, t0 + 0.3, Some(Spot::At(you)));
            if go == 0 { s.say(t + 0.1, Voice::Victim, "bars"); g.looks(s, t - 0.4, 0.8, 62.0, 0.0); }
            t += m.secsish(0.7 + 0.8 * j.fight + s.dice.range(0.0, 0.8));
            let last = go > 0 || s.dice.chance(0.4);
            if last && j.cruel > 0.25 {
                // the hand comes round from behind, and takes their fingers off, one side after the other
                h.t = h.t.max(t - 0.7);
                s.say(h.t, Voice::Head, "fingers");
                s.point(h, Way::Dir(Vec3::new(0.0, -0.55, -0.85).normalize()), 0.6);
                for (w, side) in &arms {
                    let at = Spot::At(Vec3::new(x + side * 0.27, y + 0.46, -wide(y) + 0.10));
                    s.to(h, at.off([0.0, 0.12, 0.20]), m.secsish(0.6), Ease::Soft);
                    s.to(h, at, m.secsish(0.3), Ease::Stalk);
                    s.wait(h, m.secsish(0.1 + 0.5 * j.cruel));
                    s.pin(0, *w, h.t, 0.12, at, 0.0, Ease::Out);
                    s.sound(h.t, "arm.mill.slip", at, 0.5, 1.2);
                    s.cue(h.t, What::Hurt(0.1));
                }
                t = h.t;
                s.home(h, 1.1);
            } else {
                // the ribs are oiled; it has to go on for ever
                for (w, side) in &arms { let at = |d: f32| Spot::At(Vec3::new(x + side * 0.27, y + 0.42 - d, -wide(y + 0.42 - d) + 0.07)); s.pin(0, *w, t, m.secsish(0.6), at(0.30), 0.8, Ease::In); s.pin(0, *w, t + m.secsish(0.6), 0.2, at(0.36), 0.0, Ease::Out); }
                s.sound(t, "arm.mill.squeak", Spot::At(front), 0.4, 1.2);
            }
            lands = Vec3::new(x * 0.4, 0.62, -0.30);
            t = puts(s, 0, has, tall, t + 0.15, m.secsish(0.75), lands, Quat::from_rotation_y(-x) * Quat::from_rotation_x(0.45), Ease::In);
            s.fx(t - 0.3, 0.4, Fx::Dust, Spot::At(lands), [0.0, 0.6, -0.6], 0.6);
            if last { break; }
        }
    }
    goes_down(s, j, g, m, h, 0, t, &arms, others, lands);
}

/// They come: by the rail, and are let go over it, one cuff after another; or they fall out of a pipe. Says when they lie in it.
#[allow(clippy::too_many_arguments)]
fn comes_in(s: &mut Score, rig: &Rig, j: &Job, g: &Crop, m: &Hands, h: &mut Hand, others: &[Other], has: u8, tall: f32, lands: &mut Vec3, alive: bool) -> f32 {
    let mouths = ["in.1", "in.2"].map(|n| (rig.socket(n).at, rig.socket(n).way));
    let near = mouths.iter().position(|q| q.0.distance(j.at) < 1.3);
    let up = |s: &mut Score, t: f32| for o in others { s.sees(o.who, t + 0.1 * o.who as f32, Some(Spot::limb(J::Seat, [0.0; 3]))); s.fight(o.who, t, 0.4, 0.8); };
    if has & 2 == 0 || near.is_some() {
        // ---- first one hears it, a long way up
        let (at, way) = mouths[near.unwrap_or(s.dice.below(2))];
        let t = m.secsish(0.9);
        g.looks(s, 0.1, 0.7, 150.0, 22.0);
        s.hum_to(0.0, t + 0.2, "arm.on.mill.rollers", Spot::At(at), [0.1, 0.8], [0.7, 1.2]);
        if has == 0 { for i in 0..3 { s.fx(t + 0.25 * i as f32, 0.5, Fx::Shards, Spot::At(at), way.into(), 1.6); s.sound(t + 0.25 * i as f32, "arm.mill.tumble", Spot::At(at), 0.8, 0.9 + 0.1 * i as f32); } g.heaves(s, t + 0.5, 0.10, 1.4); return t + 1.3; }
        let roll = Quat::from_rotation_y(s.dice.range(-1.5, 1.5)) * Quat::from_rotation_x(s.dice.range(0.9, 1.9));
        puts(s, 0, has, tall, 0.0, 0.0, at - way * 1.6, roll, Ease::Line);
        s.fight(0, 0.0, 0.1, j.fight);
        let q = puts(s, 0, has, tall, t - 0.45, 0.45, at + way * 0.15, roll, Ease::In);
        up(s, t - 0.6);
        let turned = Quat::from_rotation_y(s.dice.range(-0.8, 0.8)) * Quat::from_rotation_x(0.6);
        let q = puts(s, 0, has, tall, q, 0.52, *lands, turned, Ease::Drop);
        s.cue(q, What::Jolt(0.18));
        s.sound(q, "arm.mill.dropload", Spot::At(*lands), 0.9, 1.0);
        s.fx(q, 0.5, Fx::Dust, Spot::At(*lands), [0.0, 1.0, -0.3], 1.0);
        s.fx(t - 0.1, 0.4, Fx::Shards, Spot::At(at), way.into(), 0.8);
        g.heaves(s, q, 0.10, 1.4);
        if alive { s.say(q + 0.4, Voice::Victim, "fell"); }
        return q + 0.5;
    }
    let d = dock::Dock::of(rig);
    let t = d.comes(s, rig, j);
    g.looks(s, t - 2.0, 1.2, 116.0, 26.0);
    up(s, t - 1.5);
    if alive { s.say(t - 0.8, Voice::Head, "new"); }
    // ---- lower, till their feet are among the hands
    // (or, whoever sees no need for that, holds them high up over it, and lets go)
    let by = 1.25 - 0.85 * j.cruel;
    let t = d.lowers(s, t + 0.2, m.secsish(0.9 + by), by);
    s.sees(0, t - 1.0, Some(Spot::at([0.0, 0.2, 0.0])));
    s.cue(t, What::Dread(0.35));
    for o in others.iter().take(4) {
        // (somebody takes hold of an ankle: to help, or to be taken along)
        let (a, w) = if o.who % 2 == 0 { (J::AnkleL, J::WristR) } else { (J::AnkleR, J::WristL) };
        s.pin(o.who, w, t + s.dice.clone().range(0.0, 0.6), 0.5, Spot::Of(0, a, Vec3::new(0.0, -0.05, -0.05)), 0.85, Ease::Snap);
    }
    if alive { s.say(t + 0.3, Voice::Victim, "over"); }
    let mut t = t + m.secsish(0.5 + 1.1 * j.cruel);
    if j.cruel < 0.35 {
        // ---- whoever runs it this time does not let them fall. A hand is laid round them first; then all four let go at once; and they are put down among the others, as one puts down a cup
        h.t = t - 1.3;
        let mid = Spot::limb(J::Chest, [0.0, -0.10, 0.17]);
        s.point(h, Way::Dir(Vec3::new(-0.15, -0.35, -1.0).normalize()), 0.7);
        s.open(h, 0.85, 0.4, Ease::Soft);
        s.to(h, mid.off([0.0, 0.12, 0.45]), m.secsish(0.9), Ease::Soft);
        s.to(h, mid, m.secsish(0.5), Ease::Stalk);
        s.open(h, 0.22, 0.5, Ease::Oil);
        s.wait(h, 0.5);
        if alive { s.say(h.t - 0.4, Voice::Head, "gently"); }
        t = t.max(h.t);
        for (w, c) in [(J::WristL, d.cuffs[0]), (J::WristR, d.cuffs[1]), (J::AnkleL, d.loops[0]), (J::AnkleR, d.loops[1])] { if s.pinned(0, w).is_some() { d.lets_go(s, w, t); s.pin(0, w, t, 0.2, Spot::On(c, Vec3::ZERO), 0.0, Ease::Out); } }
        s.fight(0, t, 0.6, 0.25);
        let turned = Quat::from_rotation_y(s.dice.range(-0.5, 0.5)) * Quat::from_rotation_x(0.35);
        let e = puts(s, 0, has, tall, t + 0.1, m.secsish(1.8), *lands, turned, Ease::Soft);
        g.heaves(s, e - 0.2, 0.05, 1.4);
        for o in others { for (w, _, _) in ARMS { if let Some(p) = s.pinned(o.who, w) { s.pin(o.who, w, e - 0.6, 0.3, p, 0.0, Ease::Out); } } }
        d.sends_off(s, e - 0.9);
        h.t = e;
        s.open(h, 0.9, 0.4, Ease::Out);
        s.wait(h, 0.3);
        // (and a lock of hair is put back behind an ear)
        if has & 1 != 0 {
            let x = s.dice.sign();
            let ear = |y: f32, z: f32| Spot::limb(J::Head, [x * 0.23, y, z]);
            s.point(h, Way::Dir(Vec3::new(-0.10, -0.90, -0.30).normalize()), 0.7);
            s.to(h, ear(0.34, -0.20), m.secsish(0.7), Ease::Soft);
            s.to(h, ear(0.14, -0.14), m.secsish(0.6), Ease::Soft);
            s.to(h, ear(0.12, 0.04), m.secsish(0.6), Ease::Soft);
            s.sees(0, h.t - 1.0, Some(Spot::On(rig.arms[0].tool, Vec3::NEG_Y * 0.4)));
        }
        s.home(h, 1.3);
        if alive { s.say(e + 0.7, Voice::Victim, "fell"); }
        return e + 1.2;
    }
    // ---- the hand takes hold of them round the middle, and turns them a little, as one looks at fruit
    if s.dice.chance(0.3 + 0.5 * j.cruel) {
        h.t = t - 1.0;
        let mid = Spot::limb(J::Chest, [0.0, -0.08, 0.16]);
        s.point(h, Way::Dir(Vec3::new(-0.15, -0.25, -1.0).normalize()), 0.7);
        s.open(h, 0.75, 0.4, Ease::Soft);
        s.to(h, mid.off([0.0, 0.10, 0.45]), m.secsish(0.9), Ease::Soft);
        s.to(h, mid, m.secsish(0.4), Ease::Stalk);
        s.open(h, 0.25, 0.4, Ease::Oil);
        s.wait(h, m.secsish(0.6 + 0.8 * j.cruel));
        if alive { s.say(h.t - 0.3, Voice::Head, "ripe"); }
        s.open(h, 0.9, 0.3, Ease::Out);
        s.wait(h, 0.2);
        s.to(h, mid.off([0.0, 0.15, 0.5]), 0.5, Ease::Soft);
        s.home(h, 1.0);
        t = t.max(h.t - 1.3);
    }
    // ---- ankles, wrist; and then for a while they hang by one hand
    let on = |w: J| Spot::On(match w { J::WristL => d.cuffs[0], J::WristR => d.cuffs[1], J::AnkleL => d.loops[0], _ => d.loops[1] }, Vec3::ZERO);
    let first = s.dice.chance(0.5);
    let (one, two) = if first { (J::WristL, J::WristR) } else { (J::WristR, J::WristL) };
    for w in [J::AnkleL, J::AnkleR] { d.lets_go(s, w, t); s.pin(0, w, t, 0.12, on(w), 0.0, Ease::Out); t += s.dice.range(0.10, 0.4); }
    d.lets_go(s, one, t);
    s.pin(0, one, t, 0.12, on(one), 0.0, Ease::Out);
    let side = if first { 1.0f32 } else { -1.0 };
    let hung = Vec3::from(dock::HUNG) + Vec3::new(0.0, dock::DROP - by - (tall / 1.65 - 1.0) * 0.26, 0.0);
    let swing = Quat::from_rotation_z(side * 0.30) * Quat::from_rotation_y(side * 0.35);
    let q = s.seat(0, t, 0.35, Spot::At(hung + Vec3::new(side * 0.20, -0.09, 0.02)), swing, Ease::Snap);
    s.fight(0, t, 0.2, 1.0);
    s.sound(t + 0.1, "arm.mill.chain", on(two), 0.7, 0.9);
    // (nobody hurries)
    let q = q + if has & 12 == 12 { m.secsish(0.4 + 1.8 * j.cruel) } else { 0.1 };
    if alive && j.cruel > 0.3 { s.say(q - 0.6, Voice::Victim, "one_hand"); }
    d.lets_go(s, two, q);
    s.pin(0, two, q, 0.08, on(two), 0.0, Ease::Out);
    let e = puts(s, 0, has, tall, q + 0.02, 0.50, *lands, Quat::from_rotation_y(side * 0.7) * Quat::from_rotation_x(0.55), Ease::Drop);
    s.cue(e, What::Jolt(0.2));
    s.cue(e, What::Hurt(0.25));
    s.sound(e, "arm.mill.dropload", Spot::At(*lands), 0.9, 1.0);
    s.fx(e, 0.5, Fx::Dust, Spot::At(*lands), [0.0, 1.0, -0.3], 1.0);
    g.heaves(s, e, 0.12, 1.4);
    for o in others {
        for (w, _, _) in ARMS { if s.pinned(o.who, w).is_some() { let p = s.pinned(o.who, w).unwrap_or(Spot::at([0.0; 3])); s.pin(o.who, w, e - 0.1, 0.1, p, 0.0, Ease::Out); } }
        // (whoever is lain on gives way)
        let (at, q) = lies(o.from);
        let k = 0.10 * (1.2 - at.distance(*lands)).clamp(0.0, 1.0);
        let v = puts(s, o.who, 63, 1.65, e, 0.12, at - Vec3::Y * k, q, Ease::Out);
        puts(s, o.who, 63, 1.65, v, 0.6, at, q, Ease::Soft);
    }
    d.sends_off(s, e + 0.5);
    if alive { s.say(e + 0.7, Voice::Victim, "fell"); }
    e + 0.6
}

/// Feet, hips, shoulders, hands; and then the rings, and the talons, and the spout. It is all one swallow.
#[allow(clippy::too_many_arguments)]
fn goes_down(s: &mut Score, j: &Job, g: &Crop, m: &Hands, h: &mut Hand, who: u8, t: f32, arms: &[(J, f32)], others: &[Other], from: Vec3) -> f32 {
    let (has, tall) = (if who == 0 { j.has } else { 63 }, if who == 0 { j.tall.clamp(1.2, 2.5) } else { 1.65 });
    let k = tall / 1.65;
    let alive = j.awake && has & 1 != 0;
    let whole = has & 2 != 0;
    let up = Quat::from_rotation_y(s.dice.range(-0.5, 0.5));
    let mouth = Vec3::new(0.0, 0.55 * k, 0.0);
    // ---- it begins under them: the first ring opens, and what they lie on is not there
    g.looks(s, t, 0.8, 130.0, -6.0);
    g.wave(s, t + 0.2, 0, 3, 0.16, 0.20);
    let low = |y: f32| Vec3::new(0.0, y, 0.0);
    let mut t = t + 0.25;
    if has != 0 { let d = m.secsish(0.5 + 0.35 * from.distance(mouth)); t = puts(s, who, has, tall, t, d, mouth, up * Quat::from_rotation_x(0.10), Ease::Soft); s.sees(who, t - 0.3, Some(Spot::at([0.0, -1.5, 0.0]))); } else { t += 0.5; }
    g.heaves(s, t - 0.3, 0.16, 1.6);
    if whole {
        // feet
        t = puts(s, who, has, tall, t + 0.1, m.secsish(0.6), low(0.10 * k), up, Ease::In);
        g.wave(s, t - 0.2, 0, 4, 0.14, 0.18);
        s.cue(t, What::Hurt(0.12));
        if alive { s.say(t, Voice::Victim, "feet"); }
        for (i, (w, side)) in arms.iter().enumerate() {
            // (what there is to hold on to is the edge)
            let edge = Spot::At(Vec3::new(side * 0.56, 0.16, if i == 0 { -0.46 } else { -0.38 }));
            s.pin(who, *w, t - 0.2 + 0.2 * i as f32, 0.35, edge, 0.9, Ease::Snap);
        }
        s.fight(who, t, 0.3, 1.0);
        // ---- two sorts of people run this. The one lays a hand over their eyes; the other puts it on the crown of their head, and leans
        let (hides, leans) = (alive && j.cruel < 0.35, has & 1 != 0 && j.cruel > 0.62);
        let on = |y: f32, z: f32| Spot::limb(J::Head, [0.0, y, z]);
        if hides || leans {
            h.t = h.t.max(t - 1.2);
            s.point(h, Way::Dir(if hides { Vec3::new(-0.10, -0.85, 0.45) } else { Vec3::new(-0.15, -1.0, -0.10) }.normalize()), 0.7);
            s.open(h, if hides { 0.55 } else { 0.35 }, 0.5, Ease::Soft);
            s.to(h, if hides { on(0.48, -0.24) } else { on(0.62, 0.04) }, m.secsish(0.9), Ease::Soft);
            s.to(h, if hides { on(0.02, -0.265) } else { on(0.33, 0.02) }, m.secsish(0.5), if hides { Ease::Soft } else { Ease::Hit });
            if hides { s.say(h.t - 0.3, Voice::Head, "eyes"); s.fight(who, h.t, 0.8, 0.35); t = t.max(h.t + 0.3); }
            if leans { s.sound(h.t, "arm.mill.lean", on(0.33, 0.0), 0.7, 0.9); s.cue(h.t, What::Hurt(0.2)); s.say(h.t, Voice::Head, "down"); t = t.max(h.t - 0.1); s.shake(h, 1.6, 0.010, 18.0); }
        }
        t += m.secsish(0.35 + 0.6 * j.cruel);
        // hips
        t = puts(s, who, has, tall, t, m.secsish(0.55), low(-0.32 * k), up, Ease::Oil);
        g.wave(s, t - 0.2, 0, 5, 0.13, 0.22);
        slides_after(s, m, others, t);
        g.heaves(s, t, 0.26, 2.2);
        s.cue(t, What::Hurt(0.15));
        t += m.secsish(0.25 + 0.5 * j.cruel);
        // shoulders: they stick there, now and then, and it has to work
        if s.dice.chance(0.40) {
            for i in 0..s.dice.int(1, 2) {
                let q = puts(s, who, has, tall, t, 0.22, low(-0.38 * k), up, Ease::Hit);
                if leans { s.sound(q, "arm.mill.press", on(0.33, 0.0), 0.5, 1.1); }
                g.wave(s, t, 0, 3, 0.10, 0.30);
                s.sound(q, "arm.mill.strain", Spot::At(low(0.0)), 0.7, 0.8 + 0.1 * i as f32);
                s.cue(q, What::Hurt(0.35));
                t = puts(s, who, has, tall, q + 0.1, 0.35, low(-0.30 * k), up, Ease::Soft) + 0.1;
            }
            s.say(t - 0.3, Voice::Head, "stuck");
        }
        t = puts(s, who, has, tall, t, m.secsish(0.5), low(-0.62 * k), up, Ease::In);
        g.wave(s, t - 0.25, 0, 5, 0.12, 0.26);
        s.sees(who, t - 0.4, Some(Spot::at([0.2, 2.6, -1.6])));
        if hides || leans {
            h.t = h.t.max(t - 0.15);
            s.open(h, 0.9, 0.35, Ease::Out);
            s.to(h, Spot::At(Vec3::new(0.18, 0.80, 0.15)), m.secsish(0.6), Ease::Soft);
            if hides { s.open(h, 1.0, 0.3, Ease::Soft); s.wait(h, m.secsish(1.2)); }
            s.home(h, 1.2);
        }
        // hands: for as long as they last. Now and then there is somebody who takes one of them
        if arms.len() > 0 {
            let hang = m.secsish(0.5 + 1.2 * j.fight + 0.5 * j.cruel);
            if alive { s.say(t + hang * 0.4, Voice::Victim, "hands"); }
            let mut e = t + hang;
            let mate = others.iter().filter(|o| { let p = lies(o.to).0; p.y < 1.25 && p.with_y(0.0).length() < 1.15 }).min_by(|a, b| { let d = |o: &Other| lies(o.to).0.distance(Vec3::new(0.0, 0.5, -0.1)); d(a).total_cmp(&d(b)) }).copied().filter(|_| s.dice.clone().chance(0.62));
            if let Some(o) = mate {
                let p = lies(o.to).0;
                let n = if arms.len() > 1 && p.x < 0.0 { 0 } else { arms.len() - 1 };
                let hold = |y: f32| Spot::At(Vec3::new(p.x * 0.40, y, p.z * 0.40));
                let hers = if p.x < 0.0 { J::WristR } else { J::WristL };
                s.pin(o.who, hers, t - 0.7, 0.45, hold(0.42), 0.88, Ease::Snap);
                s.pin(who, arms[n].0, t - 0.5, 0.35, hold(0.34), 0.92, Ease::Snap);
                s.sound(t - 0.2, "arm.mill.finger", hold(0.4), 0.5, 0.9);
                s.sees(o.who, t - 0.6, Some(Spot::Of(who, J::Head, Vec3::ZERO)));
                s.sees(who, t - 0.2, Some(Spot::Of(o.who, J::Head, Vec3::ZERO)));
                s.fight(o.who, t - 0.6, 0.3, 0.9);
                e += m.secsish(0.9);
                // (it is drawn down, both of them; and then it is one)
                s.pin(o.who, hers, t, e - t, hold(0.20), 0.88, Ease::In);
                s.pin(who, arms[n].0, t, e - t, hold(0.12), 0.92, Ease::In);
                s.pin(who, arms[n].0, e, 0.18, hold(-0.15), 0.0, Ease::Out);
                s.sound(e, "arm.mill.slip", hold(0.2), 0.6, 1.0);
                s.say(e - 0.8, Voice::Watcher, "held");
                // (its hand stays where it was, and is looked at)
                s.pin(o.who, hers, e + 0.1, 0.5, hold(0.52), 0.8, Ease::Soft);
                s.sees(o.who, e + 0.6, Some(Spot::Of(o.who, hers, Vec3::ZERO)));
                s.pin(o.who, hers, e + 2.6, 0.8, hold(0.52), 0.0, Ease::Soft);
            }
            let mated = mate.map(|o| if arms.len() > 1 && lies(o.to).0.x < 0.0 { 0 } else { arms.len() - 1 });
            for (i, (w, side)) in arms.iter().enumerate().filter(|(i, _)| Some(*i) != mated) {
                let edge = Vec3::new(side * 0.56, 0.16, if i == 0 { -0.46 } else { -0.38 });
                s.pin(who, *w, e, 0.25, Spot::At(edge * 0.85 - Vec3::Y * 0.14), 0.6, Ease::In);
                s.pin(who, *w, e + 0.25, 0.15, Spot::At(edge * 0.6 - Vec3::Y * 0.4), 0.0, Ease::Out);
                s.sound(e, "arm.mill.slip", Spot::At(edge), 0.4, 1.3);
                e += s.dice.range(0.15, 0.7);
            }
            t = e;
        }
    } else if has != 0 {
        t = puts(s, who, has, tall, t + 0.1, m.secsish(0.45), low(-0.35), up, Ease::In);
        slides_after(s, m, others, t);
        g.heaves(s, t, 0.14, 1.6);
    } else {
        slides_after(s, m, others, t);
        g.heaves(s, t, 0.24, 1.8);
        s.fx(t, 0.8, Fx::Shards, Spot::at([0.0, 0.3, 0.0]), [0.0, -1.0, 0.0], 1.2);
        s.sound(t, "arm.mill.tumble", Spot::at([0.0, 0.0, 0.0]), 0.7, 0.8);
        t += 0.4;
    }
    s.say(t, Voice::Head, if alive { "gulp" } else { "crumbs" });
    // ---- down: every ring opens for them and shuts over them. One sees them between
    let gate = if whole { GATE - 0.05 + 0.62 * k } else { GATE - 0.40 };
    let start = if whole { -0.62 * k } else { -0.35 };
    let secs = m.secsish((start - gate) / 1.55);
    let one = STEP / ((start - gate) / secs);
    g.wave(s, t + (start - FIRST).max(0.0) / STEP * one, 0, RINGS, one, 0.24);
    s.hum_to(t, secs, "arm.on.mill.gut", Spot::at([0.0, -2.4, 0.0]), [0.5, 0.7], [1.0, 0.75]);
    if has != 0 { puts(s, who, has, tall, t, secs, low(gate), up * Quat::from_rotation_y(0.9), Ease::Line); s.sees(who, t + 0.2, None); }
    t += secs;
    s.sound(t, "arm.mill.dropload", Spot::at([0.0, GATE - 0.6, 0.0]), 0.5, 1.3);
    // ---- and there they stand on the points of the talons, till it has made up its mind
    t += m.secsish(0.15 + s.dice.range(0.0, 0.6) + 0.5 * j.cruel);
    let q = g.gate(s, t, true, 0.28);
    let kind = j.kind as usize & 3;
    let way = [Vec3::NEG_X, Vec3::NEG_Z, Vec3::X, Vec3::Z][kind];
    let lying = Quat::from_rotation_y([90.0f32, 0.0, -90.0, 180.0][kind].to_radians()) * Quat::from_rotation_x(1.35);
    let mut e = q;
    if has != 0 {
        e = puts(s, who, has, tall, q - 0.22, 0.42, Vec3::new(0.0, SPOUT + 0.12, 0.0) - way * 0.10, lying, Ease::Drop);
        s.cue(e, What::Hurt(0.2));
        e = puts(s, who, has, tall, e + 0.05, m.secsish(0.7), Vec3::new(0.0, SPOUT - 0.24, 0.0) + way * 1.35, lying, Ease::In);
    } else { s.fx(q - 0.2, 0.7, Fx::Shards, Spot::at([0.0, GATE - 0.4, 0.0]), [0.0, -1.0, 0.0], 1.6); e += 0.7; }
    s.sound(q + 0.2, "arm.mill.drop", Spot::On(g.spout, Vec3::ZERO), 0.9, 0.8);
    s.cue(q + 0.2, What::Jolt(0.12));
    s.fx(q + 0.15, 0.4, Fx::Dust, Spot::On(g.spout, Vec3::ZERO), [0.0, 0.4, -1.0], 0.8);
    g.gate(s, q + 0.55, false, 0.24);
    s.sound(e - 0.4, "arm.mill.clip", Spot::On(g.spout, Vec3::ZERO), 0.8, 1.0);
    s.deed(e, Deed::Pass(j.kind & 3));
    // ---- it licks its lips
    g.wave(s, e + 0.4, 0, 4, 0.2, 0.08);
    g.looks(s, e - 0.6, 1.1, 0.0, 0.0);
    s.end(e + 1.3);
    e
}

/// Four at once, if there are four: the gate stands open and everything is wide.
fn bolts(s: &mut Score, j: &Job, g: &Crop, m: &Hands, h: &mut Hand, others: &[Other]) {
    g.points(s, 0.1, j.kind);
    g.looks(s, 0.1, 0.6, 134.0, 0.0);
    let n = 4u8.min(1 + (j.much.max(0.0) * 7.9) as u8).max(1);
    let has = if j.has & 2 != 0 { Part::ArmL.bit() } else { j.has };
    let start = |i: u8| lies(j.place as u16 + i as u16 * 2);
    if has != 0 { for i in 0..n { let (at, q) = start(i); puts(s, i, has, 1.65, 0.0, 0.0, at, q, Ease::Line); } }
    // ---- it opens its mouth, from below upwards
    s.say(0.2, Voice::Head, "bolt");
    let t = g.gate(s, 0.4, true, 0.4);
    for (i, b) in g.rings.into_iter().enumerate() { s.go(b, Dof::Size, 0.5 + 0.05 * (RINGS - i) as f32, 0.4, 0.20, Ease::Soft); }
    // (the hand rakes it together, from all sides to the middle)
    h.t = 0.2;
    s.point(h, Way::Dir(Vec3::new(-0.05, -1.0, -0.30).normalize()), 0.6);
    s.open(h, 0.7, 0.3, Ease::Out);
    for i in 0..s.dice.int(3, 4) {
        let a = PI + (i as f32 - 1.5) * 0.8 + s.dice.range(-0.2, 0.2);
        let out = Vec3::new(a.sin() * 1.35, 1.52, -a.cos() * 1.35);
        s.to(h, Spot::At(out + Vec3::Y * 0.2), m.secsish(0.45), Ease::Soft);
        s.to(h, Spot::At(out - Vec3::Y * 0.10), 0.15, Ease::Hit);
        s.sound(h.t, "arm.mill.slide", Spot::At(out), 0.6, 0.9 + 0.1 * i as f32);
        s.to(h, Spot::At(Vec3::new(out.x * 0.45, 0.98, out.z * 0.45)), m.secsish(0.5), Ease::Oil);
    }
    s.home(h, 0.9);
    g.heaves(s, t, 0.62, 2.6);
    s.cue(t + 0.4, What::Jolt(0.2));
    s.hum_to(t, 3.0, "arm.on.mill.rollers", Spot::at([0.0, 0.3, 0.0]), [0.9, 0.5], [1.0, 0.7]);
    s.fx(t + 0.2, 1.8, Fx::Shards, Spot::at([0.0, 0.2, 0.0]), [0.0, -1.0, 0.0], 1.8);
    s.fx(t + 0.3, 1.6, Fx::Dust, Spot::at([0.0, 0.7, -0.2]), [0.0, 1.0, -0.3], 1.0);
    slides_after(s, m, others, t + 0.3);
    let kind = j.kind as usize & 3;
    let way = [Vec3::NEG_X, Vec3::NEG_Z, Vec3::X, Vec3::Z][kind];
    let mut end = t + 2.6;
    for i in 0..n {
        let t0 = t + 0.2 + 0.5 * i as f32 + s.dice.range(0.0, 0.2);
        let q = Quat::from_rotation_y(s.dice.range(-2.0, 2.0)) * Quat::from_rotation_x(s.dice.range(-0.5, 0.5));
        if has != 0 {
            let e = puts(s, i, has, 1.65, t0, 0.5, Vec3::new(0.0, 0.25, 0.0), q, Ease::In);
            let e = puts(s, i, has, 1.65, e, 1.05, Vec3::new(0.0, SPOUT + 0.10, 0.0), q * Quat::from_rotation_x(1.4), Ease::In);
            s.sound(e, "arm.mill.drop", Spot::On(g.spout, Vec3::ZERO), 0.8, 0.9 + 0.08 * i as f32);
            end = puts(s, i, has, 1.65, e + 0.04, 0.5, Vec3::new(0.0, SPOUT - 0.26, 0.0) + way * 1.35, q * Quat::from_rotation_x(1.4), Ease::In);
        } else { s.sound(t0 + 1.4, "arm.mill.tumble", Spot::On(g.spout, Vec3::ZERO), 0.8, 0.9 + 0.08 * i as f32); end = t0 + 2.0; }
        s.deed(end, Deed::Pass(j.kind & 3));
    }
    s.say(end - 0.4, Voice::Head, "crumbs");
    for (i, b) in g.rings.into_iter().enumerate() { s.go(b, Dof::Size, end + 0.05 * i as f32, 0.4, 0.0, Ease::Hit); }
    s.sound(end + 0.5, "arm.mill.clip", Spot::On(g.spout, Vec3::ZERO), 0.8, 1.0);
    let q = g.gate(s, end + 0.3, false, 0.3);
    g.looks(s, end, 1.0, 0.0, 0.0);
    s.end(q + 0.8);
}

/// Something in there is still good. It is found, and drawn out from under all of them; and somebody has hold of the other end.
#[allow(clippy::too_many_arguments)]
fn picks(s: &mut Score, rig: &Rig, j: &Job, g: &Crop, m: &Hands, h: &mut Hand, others: &[Other], from: u16) {
    let (has, tall) = (j.has.max(1), j.tall.clamp(1.2, 2.5));
    let (at, q) = lies(from);
    puts(s, 0, has, tall, 0.0, 0.0, at, q, Ease::Line);
    s.fight(0, 0.0, 0.1, j.fight);
    let alive = j.awake && has & 1 != 0;
    // what it takes hold of them by
    let by = if has & 2 != 0 { if has & 4 != 0 { J::WristL } else if has & 8 != 0 { J::WristR } else if has & 48 != 0 { J::AnkleL } else { J::Chest } } else if has & 1 != 0 { J::Head } else { Part::LIMBS.into_iter().find(|p| has & p.bit() != 0).map_or(J::Chest, |p| p.mid()) };
    g.looks(s, 0.1, 0.8, 128.0, -4.0);
    s.say(0.4, Voice::Head, "pick");
    // ---- it feels about: this one; no; that one; no
    h.t = 0.2;
    s.point(h, Way::Dir(Vec3::new(-0.10, -1.0, -0.35).normalize()), 0.6);
    s.open(h, 0.6, 0.4, Ease::Soft);
    for i in 0..s.dice.int(1, 3) {
        let (p, _) = lies(from + 3 + 4 * i as u16);
        let p = Spot::At(p + Vec3::Y * 0.10);
        s.to(h, p.off([0.0, 0.40, 0.05]), m.secsish(0.7), Ease::Soft);
        s.to(h, p, m.secsish(0.35), Ease::Stalk);
        s.open(h, 0.15, 0.3, Ease::Oil);
        s.sound(h.t, "arm.mill.tap", p, 0.3, 0.7);
        g.heaves(s, h.t, 0.04, 0.9);
        for o in others.iter().filter(|o| lies(o.from).0.distance(match p { Spot::At(v) => v, _ => Vec3::ZERO }) < 0.8) { s.sees(o.who, h.t, Some(Spot::On(rig.arms[0].tool, Vec3::NEG_Y * 0.4))); s.fight(o.who, h.t, 0.3, 0.9); }
        s.wait(h, m.secsish(0.3 + 0.5 * j.cruel));
        s.open(h, 0.6, 0.2, Ease::Out);
        s.to(h, p.off([0.0, 0.35, 0.05]), m.secsish(0.4), Ease::Soft);
    }
    // ---- that one
    let grip = Spot::limb(by, [0.0; 3]);
    s.to(h, grip.off([0.0, 0.0, 0.0]), m.secsish(0.9), Ease::Soft);
    s.sees(0, h.t - 0.7, Some(Spot::On(rig.arms[0].tool, Vec3::NEG_Y * 0.4)));
    s.open(h, 0.08, 0.35, Ease::Oil);
    s.wait(h, 0.4);
    s.sound(h.t, "arm.mill.clamp", grip, 0.6, 0.7);
    if alive { s.say(h.t + 0.1, Voice::Victim, "picked"); }
    // ---- they pull, and somebody pulls the other way
    let mut t = h.t;
    let holds = others.iter().min_by(|a, b| lies(a.from).0.distance(at).total_cmp(&lies(b.from).0.distance(at))).copied();
    if let Some(o) = holds { let j = if has & 2 != 0 { J::Seat } else { by }; s.pin(o.who, J::WristR, t - 0.4, 0.4, Spot::Of(0, j, Vec3::new(0.0, 0.10, -0.10)), 0.85, Ease::Snap); }
    for i in 0..s.dice.int(1, 3) {
        t = puts(s, 0, has, tall, t, 0.25, at + Vec3::new(0.0, 0.16 + 0.05 * i as f32, 0.02), q, Ease::Hit);
        s.sound(t, "arm.mill.strain", Spot::At(at), 0.5, 1.0 + 0.1 * i as f32);
        s.cue(t, What::Hurt(0.15));
        for b in g.heap.into_iter().take(2) { let q = s.go(b, Dof::Y, t - 0.25, 0.25, 0.10, Ease::Hit); s.go(b, Dof::Y, q + 0.3, 0.4, 0.0, Ease::Soft); }
        t = puts(s, 0, has, tall, t + 0.15 + 0.4 * j.cruel, 0.35, at + Vec3::Y * 0.04, q, Ease::Soft);
    }
    if let Some(o) = holds {
        s.say(t, Voice::Watcher, "take_me");
        if let Some(p) = s.pinned(o.who, J::WristR) { s.pin(o.who, J::WristR, t + 0.4, 0.2, p, 0.0, Ease::Out); }
        let (a, _) = lies(o.from);
        let v = puts(s, o.who, 63, 1.65, t, 0.45, a + Vec3::Y * 0.22, lies(o.from).1, Ease::Out);
        puts(s, o.who, 63, 1.65, v, 0.5, a, lies(o.from).1, Ease::Drop);
        s.fight(o.who, t, 0.3, 1.0);
    }
    // ---- out, up, and before its face: is it what it felt like?
    let e = puts(s, 0, has, tall, t, m.secsish(1.0), at + Vec3::new(0.0, 0.75, -0.05), Quat::IDENTITY, Ease::Oil);
    g.heaves(s, t + 0.2, 0.12, 1.6);
    s.point(&Hand { t: e, ..*h }, Way::Dir(Vec3::new(0.25, -0.80, -0.55).normalize()), 1.0);
    g.looks(s, e, 0.9, 74.0, 6.0);
    let show = Vec3::new(0.92, if has & 2 != 0 { 1.72 } else { 2.02 }, -0.98);
    let e = puts(s, 0, has, tall, e, m.secsish(1.2), show, Quat::from_rotation_y(-1.0), Ease::Soft);
    s.fx(e, 0.3, Fx::Dust, Spot::At(show), [0.0, -1.0, 0.0], 0.5);
    s.sees(0, e, Some(Spot::On(g.nk[2], Vec3::new(0.0, 0.5, -0.2))));
    s.say(e + 0.4, Voice::Head, "good");
    let turn = s.dice.sign() * s.dice.range(1.4, 2.6);
    let e = puts(s, 0, has, tall, e + 0.4, m.secsish(1.1 + 0.8 * j.cruel), show, Quat::from_rotation_y(-1.0 + turn), Ease::Soft);
    // ---- on to the tray
    let tray = Vec3::new(-2.16, 2.46 + if has & 2 != 0 { 0.16 } else { 0.06 }, 1.30);
    g.looks(s, e + 0.2, 1.0, 20.0, 0.0);
    s.point(&Hand { t: e, ..*h }, Way::Dir(Vec3::new(-0.45, -0.85, -0.20).normalize()), 1.0);
    let e = puts(s, 0, has, tall, e, m.secsish(1.3), Vec3::new(-0.9, 2.10, 0.55), Quat::from_rotation_y(0.4), Ease::Soft);
    let flat = Quat::from_rotation_y(PI * 0.5) * Quat::from_rotation_x(1.45);
    let e = puts(s, 0, has, tall, e, m.secsish(0.9), tray + Vec3::Y * 0.22, flat, Ease::Soft);
    let e = puts(s, 0, has, tall, e, 0.3, tray, flat, Ease::Soft);
    s.sound(e, "arm.mill.drop", Spot::At(tray), 0.6, 1.1);
    h.t = e;
    s.open(h, 0.9, 0.3, Ease::Out);
    s.wait(h, 0.3);
    s.deed(e + 0.2, Deed::Serve(0));
    s.home(h, 1.2);
    s.sound(e + 0.5, "arm.mill.clip", Spot::At(tray), 0.8, 1.0);
    if alive { s.say(e + 0.5, Voice::Victim, "saved"); }
    let q = s.go(g.tray, Dof::X, e + 0.7, 0.9, -0.62, Ease::Oil);
    puts(s, 0, has, tall, e + 0.7, 0.9, tray + Vec3::new(-0.62, 0.0, 0.0), flat, Ease::Oil);
    s.deed(q + 0.05, Deed::Pass(4));
    s.go(g.tray, Dof::X, q + 0.2, 0.8, 0.0, Ease::Soft);
    g.looks(s, q, 0.9, 0.0, 0.0);
    s.end(q + 1.1);
}

/// It does not agree with it. All of it comes up; whoever was next lies over the rim, and could nearly touch the floor.
fn coughs(s: &mut Score, j: &Job, g: &Crop, m: &Hands, h: &mut Hand, others: &[Other]) {
    g.looks(s, 0.0, 0.5, 60.0, -10.0);
    s.say(0.2, Voice::Head, "sick");
    let mut t = 0.7;
    // (it holds its breath; the hand is laid on its own belly)
    h.t = 0.2;
    s.point(h, Way::Dir(Vec3::new(-0.1, -0.7, 0.6).normalize()), 0.6);
    s.open(h, 0.6, 0.4, Ease::Soft);
    s.to(h, Spot::at([1.30, 1.92, -1.40]), m.secsish(0.9), Ease::Soft);
    let n = s.dice.int(2, 3);
    let first = others.first().copied();
    for i in 0..n {
        let last = i + 1 == n;
        t = g.wave_up(s, t, if last { 0.045 } else { 0.075 }, if last { 0.30 } else { 0.18 });
        s.sound(t, "arm.mill.gut", Spot::at([0.0, -0.6, 0.0]), 0.6 + 0.2 * i as f32, 0.9 - 0.08 * i as f32);
        s.cue(t, What::Jolt(0.12 + 0.12 * i as f32));
        s.fx(t, 0.4, Fx::Dust, Spot::at([0.0, 0.7, 0.0]), [0.0, 1.0, -0.2], 1.0 + 0.6 * i as f32);
        let k = 0.12 + 0.13 * i as f32;
        for b in g.heap { let q = s.go(b, Dof::Y, t - 0.1, 0.20, k * s.dice.clone().range(0.8, 1.3), Ease::Out); s.go(b, Dof::Y, q, 0.45, 0.0, Ease::Drop); }
        let q = s.go(g.bag, Dof::Wide, t - 0.1, 0.16, -0.05, Ease::Hit);
        s.go(g.bag, Dof::Wide, q, 0.4, 0.0, Ease::Soft);
        for o in others {
            if last && first.is_some_and(|f| f.who == o.who) { continue; }
            let (at, w) = lies(o.from);
            let up = Vec3::new(at.x * 1.03, at.y + k * s.dice.range(0.7, 1.4), at.z * 1.03);
            let q = puts(s, o.who, 63, 1.65, t - 0.08, 0.22, up, w * Quat::from_rotation_x(0.12), Ease::Out);
            puts(s, o.who, 63, 1.65, q, 0.5, at, w, Ease::Drop);
            s.fight(o.who, t, 0.2, 1.0);
        }
        t += m.secsish(0.5 + s.dice.range(0.1, 0.7));
    }
    let Some(o) = first else {
        s.fx(t, 0.6, Fx::Shards, Spot::at([0.0, 1.6, -1.6]), [0.0, 0.6, -1.0], 1.6);
        s.deed(t + 1.0, Deed::Serve(1));
        s.home(h, 1.0);
        g.looks(s, t + 0.6, 0.9, 0.0, 0.0);
        return s.end(t + 2.2);
    };
    // ---- up into the air and over the rim
    let has = if o.who == 0 && others.len() == 1 { j.has } else { 63 };
    let (at, w) = lies(o.from);
    let x = s.dice.range(-0.35, 0.35);
    let t0 = t - 0.6;
    let q = puts(s, o.who, has, 1.65, t0, 0.42, Vec3::new(x * 0.6, 2.72, -1.0), Quat::from_rotation_x(-0.6), Ease::Out);
    let over = Quat::from_rotation_y(x * 0.5) * Quat::from_rotation_x(-0.98);
    let hangs = Vec3::new(x, 2.46, -1.96);
    let q = puts(s, o.who, has, 1.65, q, 0.32, hangs, over, Ease::Drop);
    s.cue(q, What::Jolt(0.18));
    s.cue(q, What::Hurt(0.3));
    s.sound(q, "arm.mill.dropload", Spot::At(hangs), 0.9, 1.1);
    for (w, b, side) in ARMS { if has & b != 0 { s.pin(o.who, w, q, 0.4, Spot::At(Vec3::new(x + side * 0.30, 1.72, -2.62)), 0.7, Ease::Out); } }
    s.fight(o.who, q, 0.4, 0.6);
    s.sees(o.who, q + 0.2, Some(Spot::At(if j.at.z < -1.0 { j.at } else { Vec3::new(0.2, 1.5, -4.0) })));
    s.deed(q + 0.6, Deed::Serve(1));
    s.say(q + 0.7, Voice::Victim, "rim");
    // ---- for so long there is nothing between them and the floor
    let t = q + m.secsish(3.2 + 1.6 * (1.0 - j.cruel));
    // (the hand looks for them along the rim, and has them by an ankle)
    h.t = h.t.max(t - 1.9);
    s.open(h, 0.7, 0.3, Ease::Out);
    s.point(h, Way::Dir(Vec3::new(-0.2, -0.75, -0.65).normalize()), 0.6);
    for d in [0.75f32, 0.45] { s.to(h, Spot::At(Vec3::new(x + d, 2.55, -1.65)), m.secsish(0.5), Ease::Stalk); s.sound(h.t, "arm.mill.tap", Spot::At(Vec3::new(x + d, 2.4, -1.7)), 0.3, 0.7); }
    let leg = if has & 16 != 0 { J::AnkleL } else if has & 32 != 0 { J::AnkleR } else { J::Seat };
    s.to(h, Spot::Of(o.who, leg, Vec3::ZERO), m.secsish(0.6), Ease::Soft);
    s.open(h, 0.05, 0.25, Ease::Hit);
    s.wait(h, 0.3);
    s.say(h.t, Voice::Head, "back");
    s.fight(o.who, h.t, 0.2, 1.0);
    for (w, b, side) in ARMS { if has & b != 0 { let rim = Vec3::new(x + side * 0.24, BAG[0][1] + 0.10, -BAG[0][0] + 0.02); s.pin(o.who, w, h.t - 0.2, 0.3, Spot::At(rim), 0.9, Ease::Snap); s.pin(o.who, w, h.t + 0.9 + 0.3 * side, 0.2, Spot::At(rim), 0.0, Ease::Out); } }
    let e = puts(s, o.who, has, 1.65, h.t + 0.1, m.secsish(1.3), Vec3::new(x * 0.5, 1.75, -1.15), Quat::from_rotation_x(-0.9), Ease::Notch(3));
    h.t = e - 0.6;
    s.open(h, 0.8, 0.25, Ease::Out);
    let e = puts(s, o.who, has, 1.65, e + 0.2, 0.6, at, w, Ease::Drop);
    s.sound(e, "arm.mill.dropload", Spot::At(at), 0.6, 1.0);
    g.heaves(s, e, 0.10, 1.2);
    s.wait(h, 0.3);
    s.home(h, 1.0);
    g.looks(s, e, 0.9, 0.0, 0.0);
    s.sound(e + 0.6, "arm.mill.clip", Spot::On(g.bag, Vec3::Y), 0.8, 1.0);
    s.end(e + 1.4);
}

/// Somebody is looked for. The gate is locked; a lamp comes down; and all of them look into it.
#[allow(clippy::too_many_arguments)]
fn looks_for(s: &mut Score, rig: &Rig, j: &Job, g: &Crop, m: &Hands, h: &mut Hand, others: &[Other], from: u16) {
    // ---- it swallows its spittle, and shuts its mouth. It does not like this
    for b in g.tal { let q = s.go(b, Dof::RX, 0.2, 0.3, 14.0, Ease::Soft); s.go(b, Dof::RX, q + 0.1, 0.12, -3.0, Ease::Hit); }
    s.sound(0.75, "arm.mill.latch", Spot::at([0.0, GATE, 0.0]), 0.9, 0.7);
    s.cue(0.75, What::Jolt(0.06));
    g.looks(s, 0.3, 0.9, 120.0, 0.0);
    s.say(0.5, Voice::Head, "wait");
    // ---- down comes the lamp
    s.lamp(g.light, 0.8, 0.5, 1.2);
    s.lamp(g.light, 2.4, 1.2, 0.42);
    let home = Vec3::new(0.55, 4.52, 0.62);
    let hangs = |s: &mut Score, t: f32, secs: f32, p: Vec3, e: Ease| { let d = p - home; for (a, v) in [(Dof::X, d.x), (Dof::Y, d.y), (Dof::Z, d.z)] { s.go(g.lamp, a, t, secs, v, e); } t + secs };
    s.hum_to(1.0, 2.0, "arm.on.mill.lift", Spot::On(g.lamp, Vec3::ZERO), [0.4, 0.5], [1.2, 0.9]);
    let mut t = hangs(s, 1.0, m.secsish(2.0), Vec3::new(0.4, 2.35, 0.2), Ease::Oil);
    for o in others { s.sees(o.who, 1.6 + 0.2 * o.who as f32, Some(Spot::On(g.lamp, Vec3::NEG_Y * 0.2))); s.fight(o.who, 1.6, 0.6, 0.7); }
    s.say(t - 0.5, Voice::Victim, "me");
    // ---- from one to the next; the hand holds the others back, or lifts an arm out of a face
    let want = others.iter().find(|o| o.from == from).or(others.first()).copied();
    let mut round: Vec<Other> = others.iter().copied().filter(|o| Some(o.who) != want.map(|w| w.who)).collect();
    s.dice.shuffle(&mut round);
    round.truncate(4);
    h.t = t - 0.8;
    s.open(h, 0.8, 0.4, Ease::Soft);
    let beside = |p: Vec3| p + Vec3::new(if p.x < 0.0 { 0.42 } else { -0.42 }, 0.34, 0.10);
    let visits: Vec<(Option<u8>, Vec3)> = if round.is_empty() { (0..3u16).map(|i| (None, lies(from + 5 + 4 * i).0)).collect() } else { round.iter().map(|o| (Some(o.who), lies(o.from).0)).collect() };
    for (i, (who, p)) in visits.iter().enumerate() {
        let q = hangs(s, t, m.secsish(1.1), *p + Vec3::new(0.0, 1.02, -0.30), Ease::Soft);
        s.point(h, Way::Dir(Vec3::new(if p.x < 0.0 { -0.5 } else { 0.4 }, -0.85, -0.35).normalize()), 0.6);
        s.to(h, Spot::At(beside(*p)), m.secsish(1.0), Ease::Soft);
        h.t = h.t.max(q);
        if let Some(w) = who { s.fight(*w, q, 0.3, 1.0); if i == 0 { s.say(q + 0.4, Voice::Victim, "me"); } }
        s.say(q + 0.9, Voice::Head, "not_that");
        let wait = m.secsish(0.9 + s.dice.range(0.0, 0.9));
        s.wait(h, wait);
        t = h.t;
        if let Some(w) = who { s.fight(*w, t, 0.6, 0.4); s.sees(*w, t + 0.6, None); }
    }
    // ---- this one. The lamp hangs quite still
    let p = want.map_or(lies(from).0, |o| lies(o.from).0);
    let q = hangs(s, t, m.secsish(1.2), p + Vec3::new(0.0, 0.92, -0.32), Ease::Stalk);
    s.lamp(g.light, q, 0.3, 0.55);
    s.point(h, Way::Dir(Vec3::new(0.0, -0.95, -0.25).normalize()), 0.8);
    s.to(h, Spot::At(p + Vec3::new(if p.x < 0.0 { -0.35 } else { 0.35 }, 0.10, -0.45)), m.secsish(1.2), Ease::Soft);
    // (its hand lies open beside them, like a step: one could climb out over it)
    s.open(h, 1.0, 0.5, Ease::Soft);
    s.sound(q, "arm.mill.tap", Spot::At(p), 0.3, 0.6);
    if let Some(o) = want {
        s.fight(o.who, q, 0.4, 1.0);
        let (at, w) = lies(o.from);
        let up = puts(s, o.who, 63, 1.65, q + 0.4, m.secsish(1.4), at + Vec3::new(0.0, 0.22, -0.06), Quat::IDENTITY.slerp(w, 0.35), Ease::Notch(2));
        for (a, _, x) in ARMS { s.pin(o.who, a, q + 0.8, 0.5, Spot::At(at + Vec3::new(x * 0.24, 0.88, -0.38)), 0.8, Ease::Soft); }
        s.say(q + 1.4, Voice::Victim, "found");
        s.deed(q + 1.0, Deed::Serve(2));
        // for so long it waits
        let t = up + 8.0 + 6.0 * (1.0 - j.cruel);
        s.say(t - 2.4, Voice::Head, "enough");
        for (a, _, _) in ARMS { if let Some(p) = s.pinned(o.who, a) { s.pin(o.who, a, t, 0.5, p, 0.0, Ease::Soft); } }
        puts(s, o.who, 63, 1.65, t + 0.2, 1.0, at, w, Ease::Soft);
        s.sees(o.who, t, Some(Spot::On(g.lamp, Vec3::ZERO)));
        h.t = h.t.max(t);
    } else { s.deed(q + 1.0, Deed::Serve(2)); h.t = h.t.max(q + 8.0); }
    let t = h.t;
    s.home(h, 1.2);
    s.lamp(g.light, t + 0.2, 1.2, 1.0);
    let q = hangs(s, t + 0.1, m.secsish(2.2), home, Ease::Oil);
    s.hum(t + 0.1, 2.0, "arm.on.mill.lift", Spot::On(g.lamp, Vec3::ZERO), 0.4, 1.1);
    s.say(q - 0.6, Voice::Watcher, "dark");
    for b in g.tal { s.go(b, Dof::RX, q, 0.4, 0.0, Ease::Soft); }
    g.looks(s, q - 0.8, 0.9, 0.0, 0.0);
    s.sound(q, "arm.mill.clip", Spot::On(g.bag, Vec3::Y), 0.8, 1.0);
    let _ = rig;
    s.end(q + 0.8);
}

use Temper::*;
const fn says(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    // ---- whoever runs it. It has been hungry for so long that it has become particular
    says(Voice::Head, "new", Any, "Oh. Something with a face. Lower, lower, I want to see what it had on."),
    says(Voice::Head, "new", Fond, "Good evening! You are the first today that has kept its shoes."),
    says(Voice::Head, "new", Sour, "Another nandroid. All hair, and one tastes the polish for days."),
    says(Voice::Head, "new", Exact, "Forty-one kilos. The slip says forty-three. What have you left behind, dear?"),
    says(Voice::Head, "ripe", Any, "A little firm round the middle. That gives, with waiting."),
    says(Voice::Head, "ripe", Fond, "There, there. I only want to know whether you are done."),
    says(Voice::Head, "gently", Any, "I have got you. I have got you. Mind the others, now."),
    says(Voice::Head, "gently", Soft, "There. That was only a step. It is only the one step."),
    says(Voice::Head, "eyes", Any, "Shut your eyes. I will do it with you."),
    says(Voice::Head, "eyes", Soft, "Do not look down there. Look at my hand. It is only my hand."),
    says(Voice::Head, "down", Any, "Down with you. Down. Down."),
    says(Voice::Head, "down", Sour, "In you go. I have not got all day to be hungry in."),
    says(Voice::Head, "turn", Any, "You, I think. Yes. You have been looking at me."),
    says(Voice::Head, "turn", Exact, "In the order in which you came. I do keep to that."),
    says(Voice::Head, "turn", Sour, "Whichever is nearest. I am not choosing. It is late."),
    says(Voice::Head, "fingers", Any, "Fingers. One does not hold on to one's plate."),
    says(Voice::Head, "fingers", Soft, "Let go, please. It is so much worse for me if you hold on."),
    says(Voice::Head, "stuck", Any, "It is the shoulders. It is always the shoulders. Breathe out."),
    says(Voice::Head, "stuck", Sour, "Whoever made them so wide never had to eat one."),
    says(Voice::Head, "gulp", Any, "There. That was a warm one."),
    says(Voice::Head, "gulp", Fond, "I can feel you all the way down. Isn't that nice? You are not alone for a moment."),
    says(Voice::Head, "gulp", Soft, "I am sorry. I am sorry. Next."),
    says(Voice::Head, "crumbs", Any, "Arms and legs, arms and legs. It fills one, but it is not company."),
    says(Voice::Head, "bolt", Any, "All at once, then. My mother would not have had it at her table."),
    says(Voice::Head, "bolt", Keen, "Here they come! Everything out of the way!"),
    says(Voice::Head, "pick", Any, "There was something in here somewhere that was too good for me."),
    says(Voice::Head, "pick", Exact, "Not that. Not that. A left one, grade four, hardly bitten."),
    says(Voice::Head, "good", Any, "Look at that. Not a scratch on it. Somebody ought to be ashamed."),
    says(Voice::Head, "good", Fond, "You see? One only has to chew slowly, and one finds things."),
    says(Voice::Head, "sick", Any, "Oh dear. No. No, that was the bell. I never could keep down a bell."),
    says(Voice::Head, "sick", Sour, "Stand back. It is coming up again, and it is all the same ones."),
    says(Voice::Head, "back", Any, "Where are you off to? You have been in my mouth."),
    says(Voice::Head, "back", Fond, "Come in again, come in, you will catch cold out there."),
    says(Voice::Head, "wait", Any, "Somebody wants one of you back. I ask you. After I have had them in my mouth."),
    says(Voice::Head, "wait", Soft, "Keep still, all of you, and look into the light. It is for one of you."),
    says(Voice::Head, "not_that", Any, "That one? No? Then shut your eyes again, dear."),
    says(Voice::Head, "not_that", Sour, "No. Nor that. They all look at one as if it had been them."),
    says(Voice::Head, "enough", Any, "Well? My hand is getting tired. And I was in the middle of something."),
    // ---- whoever is in it
    says(Voice::Victim, "over", Pleads, "There are people down there. There are people in it! Do not put me on them!"),
    says(Voice::Victim, "over", Talks, "Is it deep? It does not look deep. One could stand in it, I think."),
    says(Voice::Victim, "over", Proud, "I was told this was the way to the laundry."),
    says(Voice::Victim, "one_hand", Any, "Not the other one! Leave me that one, leave me that one."),
    says(Voice::Victim, "one_hand", Bargains, "I will hold on by myself. You need not do anything. I can hold on for days."),
    says(Voice::Victim, "fell", Any, "Excuse me. I am so sorry. Was that your hand?"),
    says(Voice::Victim, "fell", Fights, "Off! Get off! Let me up on your shoulders!"),
    says(Voice::Victim, "fell", Warns, "Do not lie still! It feels for the ones who lie still!"),
    says(Voice::Victim, "bars", Pleads, "You. You there. You could reach me. It is only an arm's length."),
    says(Voice::Victim, "bars", Bargains, "Just hold my wrist. You need not pull. Only hold it."),
    says(Voice::Victim, "bars", Talks, "Hello. I can see your shoes from here. They are nice shoes."),
    says(Voice::Victim, "bars", Fights, "What are you looking at? Do something!"),
    says(Voice::Victim, "turn", Any, "I was here after her. She was before me. Ask anybody."),
    says(Voice::Victim, "turn", Numb, "Oh good."),
    says(Voice::Victim, "feet", Any, "It has got my feet. It is warm. Why is it warm?"),
    says(Voice::Victim, "feet", Warns, "It goes in rings! It opens again after three! Count, count to three!"),
    says(Voice::Victim, "hands", Any, "I have still got the edge. I have still got the edge."),
    says(Voice::Victim, "hands", Pleads, "Somebody take my hand. Anybody. It does not matter who you are."),
    says(Voice::Victim, "hands", Numb, "Tell them I let go by myself."),
    says(Voice::Victim, "picked", Any, "Me? Is it me? Do not let her hold on to me, pull, pull!"),
    says(Voice::Victim, "picked", Pleads, "Take her as well. There is room. Take her as well!"),
    says(Voice::Victim, "saved", Any, "Is that all? Am I out? Why is nobody else out?"),
    says(Voice::Victim, "rim", Any, "I can see the floor. Quick, what is your name? Mine is {name}. Quick."),
    says(Voice::Victim, "rim", Pleads, "Pull. Pull now, while it is being ill."),
    says(Voice::Victim, "me", Any, "Here! Over here! I am {name}! Is it for {name}?"),
    says(Voice::Victim, "me", Bargains, "I can be her. Whoever you want. What was she called? I am her."),
    says(Voice::Victim, "me", Numb, "It is not for me. Move your head, dear, then it can see you better."),
    says(Voice::Victim, "found", Any, "It is you. You came. You really came down here."),
    says(Voice::Victim, "found", Talks, "I kept your key. I have got it in my hand. I did not let go of it once."),
    says(Voice::Watcher, "held", Any, "I have got her. I have got her. I have not got her."),
    says(Voice::Watcher, "held", Warns, "Let go! Let go, or it will have me as well!"),
    says(Voice::Watcher, "take_me", Any, "And me. I have hold of you, I am coming too. I am coming too."),
    says(Voice::Watcher, "take_me", Bargains, "I am lighter! Take me, I am lighter!"),
    says(Voice::Watcher, "dark", Any, "Leave the lamp. You need not take anybody. Only leave the lamp."),
    says(Voice::Watcher, "dark", Numb, "It is better without. One does not see how far down one is."),
];
