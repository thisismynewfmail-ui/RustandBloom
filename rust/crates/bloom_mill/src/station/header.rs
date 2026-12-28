//! The collar: a gallows of two shin bones, and from its beam, at the end of a spine, an open hand with seven fingers. Under it a collar that stands open; beside it a blade like a moon, and
//! a pole with a red and a white stripe that goes round as long as somebody is being seen to. (-14; runs it: a head, the Barber, who talks)
//!
//! Whoever comes is hung up by the neck, which is not meant unkindly: there is nothing in it that could be throttled. What is undone here is what a head is on by: six bolts, and five cords, one
//! for each hand, one for each leg, one for the breath. Afterwards one is shown the back of it.
//!
//! `out.0`: the rail; `out.1`: the chain of cups, high up behind: the head (and `in.1` the same place, for one that is to be put back).

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Body, Figure, Held, Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::phrases::{tool_at, Hands};
use crate::rig::{Rests, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{PI, TAU};

pub const MAKE: Make = Make {
    id: "header",
    name: "the collar",
    sort: Sort::Station,
    room: [6.2, 5.0, 5.8],
    options: &[
        Choice { id: "clean", name: "Unscrewed", about: "Six bolts, five cords, a quarter turn to the left.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "ring", name: "Cut round", about: "The inner teeth go round once. A grade less.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "blade", name: "The blade", about: "Three clicks. The hand has it before it falls.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "draw", name: "Drawn", about: "Nothing is undone.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "rejoin", name: "Put back", about: "A head on a trunk: somebody has thought better of it.", takes: takes::TRUNK | takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [2.45, 16.0, 3.0, 7.6],
};
/// Where the end of their neck is while the collar has them, and how far it comes forward to fetch them.
const NECK: P3 = [0.0, 2.02, 0.26];
const BACK: f32 = 1.01;
/// The seven fingers of the hand: at how many degrees round a head, 0 behind it. Before the face there is none.
const FINGERS: [f32; 7] = [0.0, 48.0, -48.0, 96.0, -96.0, 141.0, -141.0];
/// From its wrist to the middle of the head that it has hold of.
const GRIP: f32 = 0.42;
/// The shaft of the blade; how far from it a neck is; and how it has to be turned for its tip to be there.
const SHAFT: P3 = [-1.25, 2.052, 0.92];
/// The five cords: left hand, right hand, left leg, right leg, breath. Which part goes with which.
const CORDS: [Option<Part>; 5] = [Some(Part::ArmL), Some(Part::ArmR), Some(Part::LegL), Some(Part::LegR), None];
/// Where the cups of the chain come by, and where such a cup has a neck.
const CUP: P3 = [1.18, 2.62, 1.36];
const CUP_NECK: P3 = [CUP[0], CUP[1] + super::cup::NECK, CUP[2]];

// ------------------------------------------------------------------------------------------------ what it looks like

/// A hand for heads: seven fingers of two joints round a palm. One of them is not the right one.
fn crown(k: &mut Bench, arm: usize, black: bool) {
    let bone = if black { S::STEEL } else { S::BONE };
    let hand = k.arms[arm].tool;
    let mut fingers = vec![];
    k.on(hand, |k| {
        k.loft(&[([0.0, 0.10, 0.0], [0.13, 0.13], 2.2), ([0.0, 0.00, 0.0], [0.24, 0.24], 2.4), ([0.0, -0.09, 0.0], [0.38, 0.38], 2.4), ([0.0, -0.15, 0.0], [0.30, 0.30], 2.2)], [0.0, -1.0, 0.0], 9, S::BLACK_IRON);
        k.tube([0.0, -0.13, 0.0], [0.0, -0.185, 0.0], 0.10, 8, S::RUBBER);
        for (i, deg) in FINGERS.into_iter().enumerate() {
            let odd = i == 3;
            let (m, r) = if odd { (S::COPPER_PIPE, 0.024) } else { (bone, 0.026 - 0.002 * (i / 3) as f32) };
            let (sn, c) = deg.to_radians().sin_cos();
            k.gut(&[(Vec3::new(sn * 0.05, 0.08, c * 0.05), 0.012), (Vec3::new(sn * 0.155, -0.01, c * 0.155), 0.022), (Vec3::new(sn * 0.185, -0.085, c * 0.185), 0.012)], 4, S::SINEW_DARK);
            // (made looking along -z, and turned: -z is outwards there)
            let b = k.bone_r(&format!("crown.f{i}"), [sn * 0.175, -0.095, c * 0.175], [0.0, deg + 180.0, 0.0]);
            let j = Vec3::new(0.0, -0.215, -0.125);
            let far = k.on(b, |k| {
                k.tube([-r * 1.1, 0.0, 0.0], [r * 1.1, 0.0, 0.0], r * 1.15, 6, S::IRON);
                k.gut(&[(Vec3::ZERO, r), (Vec3::new(0.0, -0.09, -0.085), r * 0.86), (j, r * 0.98)], 5, m);
                k.bone(&format!("crown.f{i}a"), j.into())
            });
            k.on(far, |k| {
                k.tube([-r, 0.0, 0.0], [r, 0.0, 0.0], r * 1.0, 6, S::IRON);
                k.gut(&[(Vec3::ZERO, r * 0.86), (Vec3::new(0.0, -0.13, 0.016), r * 0.80), (Vec3::new(0.0, -0.235, 0.070), r * 0.60), (Vec3::new(0.0, -0.275, 0.115), r * 0.18)], 5, m);
                k.cube_r([0.0, -0.175, 0.052], [r * 1.4, 0.10, r * 0.6], [-24.0, 0.0, 0.0], S::RUBBER);
            });
            fingers.push((b, 38.0, 0.0));
            fingers.push((far, 26.0, 0.0));
        }
    });
    k.arms[arm].fingers = fingers;
    k.arms[arm].l3 = GRIP;
}

fn build(k: &mut Bench, s: &Spec) {
    idle::build(k);
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let pale = if black { S::STEEL } else { S::BONE };
    let post = if black { S::PLATE_DARK } else { S::PLATE_RUST };
    let brass = if black { S::STEEL } else { S::BRASS };
    // ---- a floor of tiles, once white, with a drain in the middle that somebody keeps clean
    k.stand([0.0, 0.0, 0.10], [4.9, 0.08, 3.5], S::PLATE_DARK).band(F::Front, 0.0, 0.10, S::HAZARD);
    k.stand([0.0, 0.08, 0.05], [3.1, 0.035, 2.7], if black { S::PLATE_DARK } else { S::ENAMEL }).draw(F::Top, |t, d| {
        let (w, h) = (t.w, t.h);
        for v in 0..h { for u in 0..w { if u % 8 == 0 || v % 8 == 0 { t.lift(u, v, -3.2); } } }
        for i in 0..(w / 8 + 1) { for j in 0..(h / 8 + 1) { if (i + j) % 2 == 0 { for v in 1..8 { for u in 1..8 { t.lift(i * 8 + u, j * 8 + v, -5.5); } } } else if d.chance(0.12) { for v in 2..8 { for u in 1..7 { if d.chance(0.6) { t.lift(i * 8 + u, j * 8 + v, -4.0); } } } } } }
    });
    k.lathe([0.0, 0.11, 0.26], [0.0, 1.0, 0.0], &[[0.26, 0.0], [0.26, 0.02], [0.20, 0.026], [0.19, 0.008], [0.0, 0.004]], 12, S::GRILLE);
    // ---- the gallows: two shin bones, a spine down the one, tendons down the other, and a beam across them
    k.both(|k| {
        k.taper([1.92, 0.08, 0.86], [0.60, 0.70], [1.86, 0.50, 0.86], [0.36, 0.44], post);
        k.taper([1.86, 0.50, 0.86], [0.36, 0.44], [1.80, 2.5, 0.86], [0.26, 0.34], post);
        k.taper([1.80, 2.5, 0.86], [0.26, 0.34], [1.84, 4.95, 0.72], [0.50, 0.56], post).panel(F::Sides, 0.06);
        k.tube([1.80, 2.5, 0.62], [1.80, 2.5, 1.10], 0.155, 8, S::IRON);
        k.block([1.88, 0.0, 0.86], [0.6, 2.2, 0.7]);
    });
    k.spine(&[[2.08, 0.55, 0.98], [2.05, 2.6, 1.02], [2.10, 4.9, 0.86]], [1.0, 0.0, 0.35], 0.30, 0.22, bone);
    for z in [0.66f32, 0.86, 1.06] { k.gut(&[(Vec3::new(-1.98, 0.6, z), 0.020), (Vec3::new(-2.10, 2.5, z), 0.045), (Vec3::new(-2.00, 4.8, z - 0.1), 0.020)], 5, S::SINEW_DARK); }
    k.stand([0.0, 4.92, 0.66], [4.30, 0.46, 0.86], post).panel(F::Sides, 0.10).band(F::Sides, 0.0, 0.05, S::IRON);
    k.taper([0.0, 5.38, 0.66], [1.5, 0.62], [0.0, 5.72, 0.66], [0.8, 0.40], S::BLACK_IRON);
    k.gut(&[(Vec3::new(-0.5, 5.5, 0.9), 0.10), (Vec3::new(-1.3, 5.62, 1.0), 0.09), (Vec3::new(-1.9, 5.3, 1.05), 0.10), (Vec3::new(-1.95, 4.7, 1.12), 0.08)], 7, S::GULLET);
    k.lathe([0.0, 4.94, 0.42], [0.0, -1.0, 0.0], &[[0.42, 0.0], [0.42, 0.05], [0.30, 0.10], [0.27, 0.16]], 10, bone);
    // ---- the pole: a red stripe and a white one, that never get to the end of it
    for y in [2.52f32, 3.86] { k.beam([2.02, y, 0.74], [2.36, y, 0.08], 0.05, 0.05, S::IRON); }
    for (y, d) in [(2.46f32, -1.0f32), (3.92, 1.0)] { k.lathe([2.36, y, 0.08], [0.0, d, 0.0], &[[0.125, -0.02], [0.135, 0.03], [0.090, 0.09], [0.040, 0.12], [0.050, 0.16], [0.0, 0.20]], 9, brass); }
    k.part("pole", [2.36, 3.19, 0.08], |k| {
        k.lathe([0.0, -0.72, 0.0], [0.0, 1.0, 0.0], &[[0.098, 0.0], [0.098, 1.44]], 12, S::ENAMEL.lit(1.12).rust(0.06, 4.0)).draw(F::Skin, |t, _| {
            let (w, h) = (t.w as f32, t.h);
            let red = if black { [150, 200, 216, 255] } else { [150, 32, 24, 255] };
            for v in 0..h { for u in 0..t.w { let q = (u as f32 / w + v as f32 / h as f32 * 3.0).rem_euclid(1.0); if q < 0.44 { t.put(u, v, red); } else if (0.60..0.72).contains(&q) && !black { t.put(u, v, [38, 52, 92, 255]); } } }
        });
    });
    k.lamp([2.36, 3.2, -0.12], if black { [0.7, 0.9, 1.0] } else { [1.0, 0.86, 0.70] }, 2.6);
    // ---- a globe on either side, as they used to have them
    k.both(|k| { k.beam([1.80, 3.30, 0.72], [1.42, 3.42, -0.02], 0.04, 0.04, S::IRON); });
    for x in [-1.0f32, 1.0] { k.lathe([x * 1.42, 3.40, -0.04], [0.0, 1.0, 0.0], &[[0.06, 0.0], [0.13, 0.05], [0.165, 0.15], [0.13, 0.26], [0.05, 0.31]], 10, if black { S::LAMP_COLD.lit(0.9) } else { S::LAMP_AMBER.dyed(0xFFEBCC, 0.85).lit(1.15) }); k.lathe([x * 1.42, 3.36, -0.04], [0.0, 1.0, 0.0], &[[0.05, 0.0], [0.085, 0.04], [0.06, 0.06]], 8, brass); k.lamp([x * 1.42, 3.50, -0.24], if black { [0.62, 0.84, 1.0] } else { [1.0, 0.86, 0.66] }, 4.8); }
    // ---- the column behind, and what goes up and down it with the collar; the lamp that shines from behind a neck
    k.stand([0.0, 0.10, 1.42], [0.62, 3.2, 0.50], S::BLACK_IRON).panel(F::Sides, 0.07);
    k.ribs([0.0, 0.9, 1.30], [0.0, 1.7, 1.30], [0.0, 0.0, 1.0], 3, 0.95, 0.62, 0.032, bone);
    k.lathe([0.0, 2.76, 1.16], [0.0, -0.25, -1.0], &[[0.05, -0.05], [0.11, 0.02], [0.17, 0.10]], 9, S::IRON);
    k.tube([0.0, 2.745, 1.09], [0.0, 2.735, 1.05], 0.135, 9, S::LAMP_COLD);
    k.lamp([0.0, 2.70, 0.92], [0.62, 0.86, 1.0], 2.6);
    let collar = k.part("collar", NECK, |k| {
        k.cube([0.0, 0.0, 0.66], [0.30, 0.22, 0.34], S::IRON).panel(F::Sides, 0.04);
        k.both(|k| { k.beam([0.10, 0.0, 0.52], [0.10, 0.0, 0.34], 0.06, 0.10, S::STEEL); });
        k.gut(&[(Vec3::new(0.0, -0.10, 0.60), 0.045), (Vec3::new(0.0, -0.05, 0.42), 0.055), (Vec3::new(0.0, 0.00, 0.335), 0.04)], 6, S::SINEW);
        k.socket("neck", [0.0; 3], [0.0, 1.0, 0.0]);
    });
    k.ram_between("collar.ram", 0, [0.0, 2.04, 1.62], collar, [0.0, 0.0, 0.78], 0.075, 0.90);
    // ---- the collar itself: two halves with their hinge behind the neck, three keys in each; and inside them a thin ring that has teeth
    k.on(collar, |k| for (n, x) in [("half.l", -1.0f32), ("half.r", 1.0)] {
        let i0 = if x < 0.0 { 0 } else { 3 };
        k.part(n, [x * 0.02, -0.062, 0.335], |k| {
            // (from here everything is measured from the hinge: the middle of the neck is a third of a metre before it)
            let c = |a: f32, r: f32| [x * a.sin() * r - x * 0.02, 0.0, a.cos() * r - 0.335];
            for q in 0..6 { let (a, b) = (q as f32 / 6.0 * PI, (q + 1) as f32 / 6.0 * PI); k.beam(c(a, 0.315), c(b, 0.315), 0.085, 0.105, S::STEEL); k.beam(c(a + 0.02, 0.372), c(b - 0.02, 0.372), 0.034, 0.060, S::BLACK_IRON); }
            for q in 0..9 { let a = (q as f32 + 0.5) / 9.0 * PI; let (p, r) = (c(a, 0.375), c(a, 0.415)); k.beam(p, r, 0.040, 0.050, S::STEEL); }
            k.tube([0.0, -0.075, 0.0], [0.0, 0.075, 0.0], 0.045, 7, S::IRON);
            for v in 0..3 {
                let a = (0.17 + 0.33 * v as f32) * PI;
                let deg = (x * a.sin()).atan2(a.cos()).to_degrees();
                k.part_r(&format!("key{}", i0 + v), [-x * 0.02, 0.0, -0.335], [0.0, deg, 0.0], |k| {
                    // (its own z goes outwards)
                    k.tube([0.0, 0.0, 0.215], [0.0, 0.0, 0.47], 0.024, 6, brass);
                    k.tube([0.0, 0.0, 0.180], [0.0, 0.0, 0.235], 0.036, 6, S::STEEL);
                    k.cube([0.0, 0.0, 0.485], [0.105, 0.028, 0.020], brass);
                    k.tube([0.0, 0.0, 0.40], [0.0, 0.0, 0.44], 0.040, 6, brass);
                });
            }
            k.part(if x < 0.0 { "run.l" } else { "run.r" }, [-x * 0.02, 0.0, -0.335], |k| {
                let c = |a: f32, r: f32| [x * a.sin() * r, 0.052, a.cos() * r];
                for q in 0..6 { k.beam(c(q as f32 / 6.0 * PI, 0.255), c((q + 1) as f32 / 6.0 * PI, 0.255), 0.022, 0.026, S::BLADE); }
                for q in 0..2 { let a = (0.25 + 0.5 * q as f32) * PI; let deg = (x * a.sin()).atan2(a.cos()).to_degrees(); k.part_r(&format!("fang{}", i0 / 3 * 2 + q), [0.0, 0.052, 0.0], [0.0, deg, 0.0], |k| { k.hull([[-0.030, -0.006, 0.175], [0.030, -0.006, 0.175], [0.036, -0.006, 0.262], [-0.036, -0.006, 0.262], [-0.030, 0.006, 0.175], [0.030, 0.006, 0.175], [0.036, 0.006, 0.262], [-0.036, 0.006, 0.262]], S::BLADE); for t in 0..3 { let u = -0.02 + 0.02 * t as f32; k.cone([u, 0.0, 0.178], [u + 0.004, 0.0, 0.140], 0.010, 0.001, 4, S::BLADE); } }); }
            });
        });
    });
    // ---- the blade, on a shaft of its own: a moon, that stands upright as long as nobody wants it
    k.tube([SHAFT[0], 0.10, SHAFT[2]], [SHAFT[0], SHAFT[1] - 0.16, SHAFT[2]], 0.055, 8, S::STEEL);
    k.lathe([SHAFT[0], 0.10, SHAFT[2]], [0.0, 1.0, 0.0], &[[0.24, 0.0], [0.22, 0.08], [0.10, 0.22], [0.07, 0.40]], 9, S::BLACK_IRON);
    k.gear([SHAFT[0], SHAFT[1] - 0.24, SHAFT[2]], [0.0, 1.0, 0.0], 0.20, 16, 0.035, 0.04, S::IRON);
    k.beam([SHAFT[0], SHAFT[1] - 0.45, SHAFT[2]], [-1.80, SHAFT[1] - 0.45, 0.88], 0.07, 0.07, S::IRON);
    let shaft = k.part("shaft", SHAFT, |k| { k.lathe([0.0, -0.17, 0.0], [0.0, 1.0, 0.0], &[[0.075, 0.0], [0.105, 0.04], [0.105, 0.12], [0.070, 0.20]], 8, S::IRON); k.tube([-0.12, 0.0, 0.0], [0.12, 0.0, 0.0], 0.040, 6, S::STEEL); });
    k.on(shaft, |k| k.part("moon", [0.0; 3], |k| {
        // (its arm goes up here; laid down, it goes forward)
        k.beam([0.0, 0.02, 0.0], [0.0, 1.16, 0.0], 0.055, 0.050, S::BLACK_IRON);
        k.beam([0.0, 0.10, 0.0], [0.30, 1.06, 0.0], 0.030, 0.030, S::IRON);
        // half a ring about the shaft, as wide as a hand is long in its middle, and a point at either end
        let at = |deg: f32, r: f32| { let a = deg.to_radians(); [a.sin() * r, a.cos() * r] };
        let (n, from, to) = (12, -44.0f32, 52.0f32);
        let mut ring = vec![];
        for i in 0..=n { let u = i as f32 / n as f32; let w = (u * PI).sin().powf(0.6) * 0.235; ring.push(at(from + (to - from) * u, 1.40 + w)); }
        for i in (1..n).rev() { let u = i as f32 / n as f32; let w = (u * PI).sin().powf(0.6) * 0.235; ring.push(at(from + (to - from) * u, 1.40 - w)); }
        // (in pieces, so that every piece is hollow nowhere)
        let m = ring.len();
        for i in 0..n { let q = [ring[i], ring[i + 1], if i + 1 == n { ring[n] } else { ring[m - i - 1] }, if i == 0 { ring[0] } else { ring[m - i] }]; k.plate([0.0, 0.0, 0.0], &q, 0.014, S::BLADE); }
        for i in 1..n { let u = i as f32 / n as f32; if i % 3 == 0 { let p = at(from + (to - from) * u, 1.33); k.tube([p[0], p[1], -0.014], [p[0], p[1], 0.014], 0.020, 6, S::IRON); } }
    }));
    // ---- the mirror: a plate of steel on a stalk
    let mirror = k.part_r("mirror", [1.30, 2.30, -0.28], [0.0, 24.0, 0.0], |k| {
        k.lathe([0.0, 0.0, 0.022], [0.0, 0.0, -1.0], &[[0.20, 0.0], [0.265, 0.004], [0.280, 0.020], [0.262, 0.036]], 16, brass);
        k.tube([0.0, 0.0, -0.004], [0.0, 0.0, -0.020], 0.252, 16, S::STEEL.lit(1.35).rust(0.0, 4.0).grain(0.15).polish(1.0));
        k.tube([0.0, -0.27, 0.0], [0.0, -0.40, 0.0], 0.020, 6, brass);
        k.lathe([0.0, -0.40, 0.0], [0.0, -1.0, 0.0], &[[0.030, 0.0], [0.034, 0.03], [0.020, 0.06]], 7, S::IRON);
    });
    k.strand("mirror.stalk", (0, [1.70, 1.30, 0.62], [-0.3, 0.6, -0.8]), (mirror, [0.0, -0.45, 0.0], [0.0, -1.0, 0.25]), 1.75, 11, 0.024, 6, true, [1.0, 0.15, 0.003], S::HOSE);
    // ---- whoever runs it, in an alcove of ribs on the right shin, and what they look at when nobody is there: a lock of hair on a nail
    let him = k.part("barber", [1.88, 1.42, -0.02], |k| {
        k.lathe([0.0, -0.30, 0.0], [0.0, 1.0, 0.0], &[[0.05, 0.0], [0.13, 0.05], [0.16, 0.12], [0.12, 0.17]], 9, bone);
        for x in [-1.0f32, 1.0] { for i in 0..3 { let y = -0.06 + 0.17 * i as f32; k.gut(&[(Vec3::new(x * 0.05, y - 0.05, 0.27), 0.022), (Vec3::new(x * 0.22, y, 0.20), 0.020), (Vec3::new(x * 0.285, y + 0.03, 0.02), 0.016), (Vec3::new(x * 0.265, y + 0.04, -0.12), 0.007)], 5, pale); } }
        k.gut(&[(Vec3::new(0.0, -0.20, 0.10), 0.040), (Vec3::new(0.0, 0.05, 0.285), 0.034), (Vec3::new(0.0, 0.36, 0.29), 0.026)], 6, S::BLACK_IRON);
    });
    k.on(him, |k| { super::throat::throat_in(k, 0, [0.0; 3], true, s.house); });
    k.beam([1.86, 1.14, 0.70], [1.88, 1.14, 0.0], 0.12, 0.10, S::BLACK_IRON);
    k.beam([1.52, 2.92, 0.72], [1.52, 2.92, 0.40], 0.03, 0.03, S::IRON);
    k.part("lock", [1.52, 2.90, 0.42], |k| { k.gut(&[(Vec3::ZERO, 0.008), (Vec3::new(0.0, -0.10, -0.01), 0.030), (Vec3::new(0.03, -0.26, 0.0), 0.034), (Vec3::new(-0.01, -0.42, 0.01), 0.024), (Vec3::new(0.02, -0.52, 0.0), 0.006)], 6, S::HIDE.dyed(0xB8641E, 0.8).lit(1.2)); });
    // ---- the hands: the crown, and one with shears
    k.bare = true;
    let a = k.arm("crown", [0.0, 4.86, 0.42], [180.0, 0.0, 0.0], Size { upper: 1.45, fore: 1.35, heft: 0.27 }, Look::Spine, Tool::Bare(0.10));
    crown(k, a, black);
    k.sideways.push(a);
    k.at_home(a, [0.0, 1.62, -0.02], [0.0, 1.0, 0.0]);
    let a = k.arm("snip", [-1.70, 2.98, 0.60], [0.0, 0.0, -90.0], Size { upper: 0.98, fore: 0.90, heft: 0.13 }, Look::Bone, Tool::Shears(0.26));
    k.sideways.push(a);
    let q = crate::kit::turn([0.0, 0.0, -90.0]).inverse();
    k.at_home(a, (q * Vec3::new(0.62, -0.92, -0.42)).into(), (q * Vec3::new(0.35, -0.9, -0.3)).into());
    k.bare = false;
    k.strand("snip.vein", (0, [-1.72, 3.40, 0.80], [0.2, 0.5, -0.4]), (k.arms[a].fore, [0.0, 0.30, 0.07], [0.1, 0.4, 0.9]), 1.55, 8, 0.026, 5, true, [0.6, 0.9, 0.006], S::HOSE);
    k.strand("crown.vein", (0, [0.34, 4.94, 0.72], [0.3, -0.9, 0.2]), (k.arms[0].tool, [0.0, 0.08, 0.10], [0.0, 0.8, 0.6]), 2.7, 12, 0.034, 6, true, [0.8, 0.8, 0.006], S::SINEW);
    // ---- a joint that has been opened: a ring on this side, a ring on that, and five cords
    let ring = |k: &mut Bench| { k.lathe([0.0, -0.012, 0.0], [0.0, 1.0, 0.0], &[[0.020, 0.0], [0.060, 0.0], [0.066, 0.008], [0.066, 0.020], [0.056, 0.028], [0.020, 0.024]], 9, S::STEEL); for a in 0..5 { let a = a as f32 / 5.0 * TAU; k.tube([a.sin() * 0.038, -0.020, a.cos() * 0.038], [a.sin() * 0.038, 0.020, a.cos() * 0.038], 0.008, 4, brass); } };
    let stump = k.part("stump", [0.0, 2.6, 1.30], ring);
    k.part("plug", [0.0, 2.6, 1.30], ring);
    let kinds = [S::SINEW, S::SINEW, S::COPPER_PIPE, S::COPPER_PIPE, if black { S::LAMP_COLD.lit(0.6) } else { S::GULLET }];
    for i in 0..5 {
        let tie = k.part(&format!("tie{i}"), [0.0, 2.6, 1.30], |k| { k.cube([0.0; 3], [0.014, 0.030, 0.014], brass); });
        let a = i as f32 / 5.0 * TAU;
        k.strand(&format!("cord{i}"), (stump, [a.sin() * 0.038, 0.014, a.cos() * 0.038], [0.0, 1.0, 0.0]), (tie, [0.0, -0.010, 0.0], [0.0, -1.0, 0.0]), 0.60, 4, if i == 4 { 0.017 } else { 0.0115 }, 5, false, [0.7, 0.9, 0.003], kinds[i]);
    }
    // ---- the chain of cups passes behind, high up; one of them stops here
    k.beam([-1.6, 2.56, 1.62], [2.3, 2.56, 1.62], 0.05, 0.12, S::IRON);
    k.beam([CUP[0], 2.56, 1.62], [CUP[0], 2.60, CUP[2]], 0.08, 0.05, S::IRON);
    k.part("rest", CUP, |k| super::cup::cup(k, s, "rest."));
    k.block([0.0, 0.0, 1.42], [0.7, 2.2, 0.6]);
    k.block([SHAFT[0], 0.0, SHAFT[2]], [0.5, 2.0, 0.5]);
    for n in ["out.1", "in.1"] { k.socket(n, CUP, [0.0, 0.0, 1.0]); }
    dock::build(k, s);
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// How far the two halves of the collar stand open when nobody is in it, degrees; and how the blade has to be turned for its middle to be where a neck is.
const OPEN: f32 = 64.0;
const NECK_AT: f32 = -62.2;

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    idle::knows(rig, p, n, [[-1.1, 1.1, -1.50], [1.1, 2.15, -0.9]]);
    super::throat::alive(rig, p, n, 0);
    // what is only there when a neck is open
    for q in ["stump", "plug"] { p.grow[rig.bone(q) as usize] = Vec3::splat(GONE); }
    for i in 0..5 { p.grow[rig.bone(&format!("tie{i}")) as usize] = Vec3::splat(GONE); for l in 0..4 { p.grow[rig.bone(&format!("cord{i}.{l}")) as usize] = Vec3::splat(GONE); } }
    // the collar stands open, and gives a little
    let b = (n.run * 0.7 + (s % 7) as f32).sin();
    p.turn(rig.bone("half.l"), Vec3::Y, OPEN + 2.0 * b);
    p.turn(rig.bone("half.r"), Vec3::Y, -OPEN + 1.6 * b);
    // the stripe goes up the pole; quicker when he is glad
    let mind = n.heads[0];
    p.turn(rig.bone("pole"), Vec3::Y, (n.run * (34.0 + 16.0 * mind.glad)).rem_euclid(360.0));
    p.lamp[2] *= if stir(n.clock * 5.0, s ^ 4) > 0.86 { 0.5 } else { 1.0 };
    // he turns to whatever he is talking about: to the chair, to whoever stands there
    let near = since(n.clocks.near.max(n.clocks.stare), 0.35, 0.9);
    let you = n.eyes.unwrap_or(Vec3::new(0.3, 1.6, -4.4)) - Vec3::new(1.88, 1.66, -0.02);
    let to_you = (-you.x).atan2(-you.z).to_degrees().clamp(-40.0, 62.0);
    let at_work = if n.t.is_some() { 46.0 } else { 16.0 + 14.0 * stir(n.run * 0.16, s ^ 9) };
    p.turn(rig.bone("barber"), Vec3::Y, at_work + (to_you - at_work) * near + 4.0 * stir(n.run * 0.5, s ^ 3));
    p.turn(rig.bone("lock"), Vec3::X, 3.0 * stir(n.clock * 0.6, s ^ 12));
    p.turn(rig.bone("mirror"), Vec3::Z, 1.5 * stir(n.run * 0.4, s ^ 13));
    idle::acts(rig, spec, p, n, "header", 24.0, &|s, i| act(s, rig, i));
    idle::notices(rig, spec, p, n, "header", &|s| notice(s, rig));
    dock::habit(rig, p, n);
}
/// The mirror stands there, and shows whoever is there themselves.
fn shows(s: &mut Score, rig: &Rig, t: f32, long: f32, at: Vec3, to: Vec3, e: Ease, arc: P3) -> f32 {
    let z = -(to - at).normalize_or(Vec3::NEG_Z);
    let x = Vec3::Y.cross(z).normalize_or(Vec3::X);
    s.rides(rig, rig.bone("mirror"), t, long, Spot::At(at), Quat::from_mat3(&glam::Mat3::from_cols(x, z.cross(x), z)), e, arc)
}
/// A finger of the crown bends, at both joints: more is outwards.
fn finger(s: &mut Score, rig: &Rig, i: usize, t: f32, long: f32, deg: f32, e: Ease) {
    s.go(rig.bone(&format!("crown.f{i}")), Dof::RX, t, long, deg, e);
    s.go(rig.bone(&format!("crown.f{i}a")), Dof::RX, t, long, deg * 0.7, e);
}
/// What he does with his hands when the chair is empty.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let (mut c, mut q) = (s.hand(rig.arm("crown")), s.hand(rig.arm("snip")));
    let halves = [(rig.bone("half.l"), OPEN), (rig.bone("half.r"), -OPEN)];
    match (i * 5 + s.dice.below(2) as u64 * 3) % 6 {
        0 => {
            // ---- the lock on the nail is combed
            let lock = rig.bone("lock");
            c.t = 0.8;
            s.point(&c, Way::dir([0.55, -0.80, 0.0]), 1.0);
            s.open(&c, 0.35, 0.6, Ease::Soft);
            s.to(&mut c, Spot::at([1.40, 3.00, 0.36]), 2.0, Ease::Soft);
            for r in 0..s.dice.int(4, 6) {
                s.open(&c, 0.05, 0.3, Ease::Soft);
                s.to(&mut c, Spot::at([1.50, 2.90, 0.40]), 0.4, Ease::Soft);
                s.go(lock, Dof::RZ, c.t, 0.7, 5.0, Ease::Soft);
                s.sound(c.t, "arm.mill.comb", Spot::On(lock, Vec3::ZERO), 0.25, 1.0 + 0.05 * r as f32);
                s.to(&mut c, Spot::at([1.54, 2.40, 0.40]), 1.1, Ease::Oil);
                s.open(&c, 0.5, 0.25, Ease::Soft);
                s.go(lock, Dof::RZ, c.t, 0.8, 0.0, Ease::Soft);
                s.over(&mut c, Spot::at([1.40, 2.98, 0.34]), 0.7, Ease::Soft, [-0.18, 0.0, 0.0]);
                if r == 2 { s.wait(&mut c, 1.0); }
            }
            s.home(&mut c, 2.0);
        }
        1 => {
            // ---- it practises on nobody: down over it, one finger after another, a quarter turn to the left, up
            c.t = 0.6;
            s.point(&c, Way::DOWN, 0.6);
            s.open(&c, 1.0, 0.6, Ease::Soft);
            s.to(&mut c, Spot::at([0.0, 2.28, 0.26]), 2.0, Ease::Stalk);
            s.wait(&mut c, 0.5);
            let t = c.t;
            for i in 0..7 { finger(s, rig, i, t + 0.28 * i as f32, 0.3, -36.0, Ease::Snap); }
            s.wait(&mut c, 2.6);
            s.roll(&c, -38.0, 1.2, Ease::Oil);
            s.wait(&mut c, 1.3);
            s.sound(c.t, "arm.mill.tap", Spot::at([0.0, 2.3, 0.26]), 0.3, 0.7);
            s.to(&mut c, Spot::at([0.0, 2.86, 0.10]), 1.5, Ease::Oil);
            // (and looks for a while at what is not there)
            s.roll(&c, 120.0, 2.2, Ease::Soft);
            s.wait(&mut c, 3.0);
            for i in 0..7 { finger(s, rig, i, c.t + 0.10 * i as f32, 0.35, 0.0, Ease::Soft); }
            s.wait(&mut c, 1.2);
            s.home(&mut c, 1.8);
        }
        2 => {
            // ---- the collar shuts, and every key is turned once, in and out
            for (b, a) in halves { s.go(b, Dof::RY, 1.0, 0.9, -a, Ease::Oil); }
            s.sound(1.9, "arm.mill.collar", Spot::On(halves[0].0, Vec3::ZERO), 0.5, 1.0);
            for i in 0..6 { let k = rig.bone(&format!("key{}", [0, 3, 1, 4, 2, 5][i])); let t = 2.6 + 1.7 * i as f32; s.go(k, Dof::Z, t, 0.3, -0.10, Ease::Snap); s.go(k, Dof::RZ, t + 0.3, 0.6, 270.0, Ease::Oil); s.sound(t + 0.3, "arm.mill.keyturn", Spot::On(k, Vec3::ZERO), 0.3, 1.0 + 0.05 * i as f32); s.go(k, Dof::RZ, t + 1.0, 0.4, 0.0, Ease::Soft); s.go(k, Dof::Z, t + 1.3, 0.3, 0.0, Ease::Soft); }
            for (b, _) in halves { s.go(b, Dof::RY, 13.6, 1.2, 0.0, Ease::Soft); }
            q.t = 3.0;
            s.point(&q, Way::dir([0.8, -0.5, -0.2]), 0.6);
            s.to(&mut q, Spot::at([-0.42, 2.25, 0.10]), 1.2, Ease::Soft);
            for _ in 0..4 { s.open(&q, 1.0, 0.14, Ease::Snap); s.wait(&mut q, 0.18); s.open(&q, 0.0, 0.08, Ease::Hit); s.sound(q.t + 0.08, "arm.mill.snip", Spot::at([-0.42, 2.2, 0.1]), 0.25, 1.2); s.wait(&mut q, 0.5); }
            s.home(&mut q, 1.4);
        }
        3 => {
            // ---- the moon is laid down, wound one click, and let up again
            let (shaft, moon) = (rig.bone("shaft"), rig.bone("moon"));
            s.go(moon, Dof::RX, 1.0, 1.6, -90.0, Ease::Oil);
            s.go(shaft, Dof::RY, 1.0, 1.6, 25.0, Ease::Oil);
            s.go(shaft, Dof::RY, 4.0, 0.35, 40.0, Ease::Hit);
            s.sound(4.3, "arm.mill.ratchet", Spot::On(shaft, Vec3::ZERO), 0.5, 1.0);
            c.t = 5.0;
            s.point(&c, Way::dir([-0.5, -0.8, 0.0]), 0.8);
            s.open(&c, 0.2, 0.5, Ease::Soft);
            // (a finger along the edge of it)
            s.to(&mut c, Spot::at([-1.10, 2.42, -0.30]), 2.0, Ease::Soft);
            s.to(&mut c, Spot::at([-1.45, 2.40, -0.32]), 2.4, Ease::Stalk);
            s.wait(&mut c, 0.8);
            s.home(&mut c, 2.0);
            s.go(shaft, Dof::RY, 13.0, 1.0, 0.0, Ease::Oil);
            s.go(moon, Dof::RX, 13.8, 1.8, 0.0, Ease::Oil);
        }
        4 => {
            // ---- the mirror is held up to himself, from the one side and from the other
            let face = Vec3::new(1.88, 1.70, -0.10);
            shows(s, rig, 1.0, 1.4, Vec3::new(1.55, 1.78, -0.92), face, Ease::Soft, [-0.2, 0.1, -0.2]);
            shows(s, rig, 4.4, 1.0, Vec3::new(1.98, 1.72, -0.98), face, Ease::Soft, [0.0; 3]);
            shows(s, rig, 8.0, 0.9, Vec3::new(2.30, 1.76, -0.80), face, Ease::Soft, [0.0; 3]);
            s.returns(rig, rig.bone("mirror"), 12.0, 1.6, Ease::Soft, [-0.2, 0.2, -0.3]);
        }
        _ => {
            // ---- the shears are cleaned on a finger, and one of the seven is taken by the tip and set straight
            c.t = 0.8;
            s.point(&c, Way::dir([-0.55, -0.80, -0.1]), 1.0);
            s.open(&c, 0.6, 0.5, Ease::Soft);
            s.to(&mut c, Spot::at([-0.42, 2.62, -0.02]), 2.0, Ease::Soft);
            q.t = 2.2;
            s.point(&q, Way::dir([0.75, 0.25, -0.1]), 0.8);
            for n in 0..4 { s.to(&mut q, Spot::at([-0.56, 2.42 + 0.03 * n as f32, 0.0]), 0.5, Ease::Soft); s.open(&q, 0.35, 0.2, Ease::Soft); s.to(&mut q, Spot::at([-0.66, 2.62, 0.04]), 0.7, Ease::Soft); s.open(&q, 0.0, 0.2, Ease::Soft); }
            finger(s, rig, 3, q.t, 0.4, -18.0, Ease::Soft);
            finger(s, rig, 3, q.t + 0.8, 0.12, 6.0, Ease::Hit);
            s.sound(q.t + 0.9, "arm.mill.tap", Spot::at([-0.5, 2.5, 0.0]), 0.4, 1.4);
            for i in 0..7 { finger(s, rig, i, q.t + 1.6 + 0.16 * i as f32, 0.2, -30.0, Ease::Snap); finger(s, rig, i, q.t + 3.2 + 0.05 * i as f32, 0.5, 0.0, Ease::Soft); }
            s.home(&mut q, 1.6);
            c.t = q.t + 2.4;
            s.home(&mut c, 1.8);
        }
    }
}
/// Somebody has come near. The hand is let down to the height of their head, open, and goes where it goes; the mirror comes round until they see their own neck in it; the collar shuts
/// once, on nothing. Then the fingers close until there would just be room for a head, and turn a little to the left.
fn notice(s: &mut Score, rig: &Rig) {
    let (you, near) = (rig.bone("you"), rig.bone("you.near"));
    let mut c = s.hand(rig.arm("crown"));
    s.point(&c, Way::To(Spot::On(you, Vec3::ZERO)), 0.30);
    s.open(&c, 1.0, 0.30, Ease::Snap);
    s.to(&mut c, Spot::On(near, Vec3::new(0.0, 0.05, 0.30)), 0.70, Ease::Snap);
    // the mirror: their throat, and then all of them
    let m = rig.bone("mirror");
    let tilt = |x: f32, y: f32| Quat::from_rotation_y(y.to_radians()) * Quat::from_rotation_x(x.to_radians());
    s.rides(rig, m, 0.35, 0.80, Spot::On(near, Vec3::new(0.62, -0.10, 0.42)), tilt(4.0, 14.0), Ease::Snap, [0.0, 0.1, -0.2]);
    s.rides(rig, m, 2.6, 0.5, Spot::On(near, Vec3::new(0.52, -0.16, 0.40)), tilt(11.0, 17.0), Ease::Soft, [0.0; 3]);
    s.rides(rig, m, 5.0, 0.6, Spot::On(near, Vec3::new(0.62, -0.02, 0.44)), tilt(-3.0, 12.0), Ease::Soft, [0.0; 3]);
    for (n, a) in [("half.l", OPEN), ("half.r", -OPEN)] { let b = rig.bone(n); s.go(b, Dof::RY, 0.15, 0.22, -a, Ease::Hit); s.go(b, Dof::RY, 1.5, 0.9, 0.0, Ease::Soft); }
    s.sound(0.36, "arm.mill.collar", Spot::On(rig.bone("half.l"), Vec3::ZERO), 0.7, 1.0);
    // as wide as a head: finger by finger
    for i in 0..7 { finger(s, rig, [3, 0, 5, 1, 6, 2, 4][i], 1.9 + 0.16 * i as f32, 0.22, -26.0, Ease::Snap); }
    c.t = 3.4;
    let mut q = c.t;
    while q < 24.0 {
        let b = Hand { arm: c.arm, t: q };
        s.roll(&b, -26.0, 0.9, Ease::Oil);
        s.roll(&Hand { t: q + 1.5, ..b }, 0.0, 1.1, Ease::Soft);
        let k = Vec3::new(s.dice.range(-0.06, 0.06), 0.05 + s.dice.range(-0.03, 0.05), 0.30 + s.dice.range(-0.12, 0.06));
        s.to(&mut Hand { t: q + 0.2, ..b }, Spot::On(near, k), 1.6, Ease::Soft);
        let i = s.dice.below(7);
        finger(s, rig, i, q + 2.2, 0.3, -2.0, Ease::Snap);
        finger(s, rig, i, q + 2.7, 0.4, -26.0, Ease::Soft);
        q += s.dice.range(3.2, 4.4);
    }
    let mut h = s.hand(rig.arm("snip"));
    h.t = 0.5;
    s.point(&h, Way::To(Spot::On(you, Vec3::new(0.0, -0.2, 0.0))), 0.4);
    s.to(&mut h, Spot::at([-0.95, 2.02, -0.30]), 0.8, Ease::Snap);
    for _ in 0..2 { s.open(&h, 1.0, 0.12, Ease::Snap); s.wait(&mut h, 0.3); s.open(&h, 0.0, 0.07, Ease::Hit); s.sound(h.t + 0.07, "arm.mill.snip", Spot::at([-0.95, 2.0, -0.3]), 0.5, 1.1); s.wait(&mut h, 0.45); }
    s.end(26.0);
}

pub const LINES: &[Line] = {
    use crate::score::Voice::*;
    use Temper::*;
    const fn line(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line { Line { who, about, temper, text } }
    &[
        line(Head, "greets", Any, "Come in, come in. Mind the step. There isn't one, it's only a thing I say."),
        line(Head, "greets", Fond, "Come in, my dear. What a neck. Who's been looking after that neck?"),
        line(Head, "greets", Fond, "Hello, {name}. I always think one should begin with the name."),
        line(Head, "greets", Exact, "Next, please. Shoulders down. Chin level."),
        line(Head, "greets", Sour, "Another one. I was just going to have a minute."),
        line(Head, "greets", Soft, "Come in. Don't look up yet. It's only my hand."),
        line(Head, "greets", Keen, "Come in! I've been wanting to do one like you all morning."),
        line(Head, "chin up", Any, "Chin up."),
        line(Head, "chin up", Fond, "Chin up. That's it. Lovely. You've done this before? No. Nobody has."),
        line(Head, "chin up", Exact, "Chin up. Eyes front. Nothing else is asked of you."),
        line(Head, "chin up", Sour, "Chin up. Up. That's up."),
        line(Head, "chin up", Soft, "Chin up. That's only my fingers. There are seven, you'll get used to it."),
        line(Head, "chin up", Keen, "Chin up! Oh, that's a good head. That's a good one to hold."),
        line(Head, "six", Any, "Six."),
        line(Head, "six", Fond, "Six. I always count out loud, people like to know where they are."),
        line(Head, "six", Exact, "Six. Left, in front."),
        line(Head, "six", Sour, "Six of the things."),
        line(Head, "six", Soft, "Six. Breathe out."),
        line(Head, "six", Keen, "Six! Here we go."),
        line(Head, "five", Any, "Five."),
        line(Head, "five", Fond, "Five. Is that your natural colour?"),
        line(Head, "five", Exact, "Five. The opposite one."),
        line(Head, "five", Sour, "Five. Rust."),
        line(Head, "five", Soft, "Five. You're doing very well."),
        line(Head, "five", Keen, "Five! It always squeaks on five."),
        line(Head, "four", Any, "Four."),
        line(Head, "four", Fond, "Four. We've had a lot of rain. Well, they've had a lot of rain, upstairs."),
        line(Head, "four", Exact, "Four."),
        line(Head, "four", Sour, "Four. Stop humming."),
        line(Head, "four", Soft, "Four. Don't look down."),
        line(Head, "four", Keen, "Four. Feel that? That's loose now."),
        line(Head, "three", Any, "Three."),
        line(Head, "three", Fond, "Three. I had a gentleman in this morning with a neck like a swan."),
        line(Head, "three", Exact, "Three. That is half."),
        line(Head, "three", Sour, "Three. Nobody ever oils them."),
        line(Head, "three", Soft, "Three. You may hold on to something."),
        line(Head, "three", Keen, "Three. Don't nod!"),
        line(Head, "two", Any, "Two."),
        line(Head, "two", Fond, "Two. Going anywhere nice?"),
        line(Head, "two", Exact, "Two. Quite still, from here."),
        line(Head, "two", Sour, "Two. Don't sneeze."),
        line(Head, "two", Soft, "Two. I'm sorry. Two."),
        line(Head, "two", Keen, "Two! Now you could very nearly do it yourself."),
        line(Head, "one", Any, "And one."),
        line(Head, "one", Fond, "And one. There. Now it's only resting on you."),
        line(Head, "one", Exact, "One. It is no longer attached."),
        line(Head, "one", Sour, "One. That's that."),
        line(Head, "one", Soft, "One. Don't turn round. Please don't turn round."),
        line(Head, "one", Keen, "One! Don't move. Don't move, don't move."),
        line(Head, "sorry", Any, "Sorry. That wasn't you. That was us."),
        line(Head, "sorry", Fond, "Oh, that's never happened. It has happened, but never to anybody so nice."),
        line(Head, "sorry", Exact, "Sheared. One moment."),
        line(Head, "sorry", Sour, "There. I told them about that. I told them twice."),
        line(Head, "sorry", Soft, "Sorry. Sorry. I'm sorry."),
        line(Head, "sorry", Keen, "It's stuck! Hold on. I like it when it's stuck."),
        line(Head, "quarter turn", Any, "A quarter turn to the left."),
        line(Head, "quarter turn", Fond, "And turn to the left, for me. No, no. I'll do it."),
        line(Head, "quarter turn", Exact, "A quarter turn. There will be a sigh. That is only the seal."),
        line(Head, "quarter turn", Sour, "Left. The other left. Give it here."),
        line(Head, "quarter turn", Soft, "This is the part that sounds worse than it is."),
        line(Head, "quarter turn", Keen, "And now listen to this!"),
        line(Head, "left hand", Any, "Left hand."),
        line(Head, "left hand", Fond, "This one is your left hand. Give it a wave. There."),
        line(Head, "left hand", Exact, "Left hand."),
        line(Head, "left hand", Sour, "Left hand. Let go of my collar."),
        line(Head, "left hand", Soft, "This is for the left hand. Squeeze it, once. I'm sorry."),
        line(Head, "left hand", Keen, "Left hand! Make a fist. No? Too late."),
        line(Head, "right hand", Any, "Right hand."),
        line(Head, "right hand", Fond, "And your right. You write with that? You did."),
        line(Head, "right hand", Exact, "Right hand."),
        line(Head, "right hand", Sour, "Right hand. It's no good holding on, you know."),
        line(Head, "right hand", Soft, "And that's the right. Let go. It'll let go."),
        line(Head, "right hand", Keen, "And the right one! Look at it. Look at it, it knows!"),
        line(Head, "leg", Any, "A leg."),
        line(Head, "leg", Fond, "That's a leg. That'll be a weight off."),
        line(Head, "leg", Exact, "Leg. It will drop."),
        line(Head, "leg", Sour, "Leg. Stop kicking. There: it's stopped."),
        line(Head, "leg", Soft, "That was only a leg."),
        line(Head, "leg", Keen, "Pluck that and see what jumps!"),
        line(Head, "breath", Any, "And the breath."),
        line(Head, "breath", Fond, "And that one's your breath. You never needed it, you know. It's only a habit."),
        line(Head, "breath", Exact, "Breath. You will go on wanting it."),
        line(Head, "breath", Sour, "Breath. That'll save us some noise."),
        line(Head, "breath", Soft, "Breathe in. Once more. That's enough."),
        line(Head, "breath", Keen, "Big breath in! And that's all."),
        line(Head, "back", Any, "And how is that at the back?"),
        line(Head, "back", Fond, "And how is that at the back?"),
        line(Head, "back", Fond, "There. And how's that at the back? You never see it, do you? All that, and you never see it."),
        line(Head, "back", Exact, "The back. Look, please. I need you to say that you have seen it."),
        line(Head, "back", Sour, "That's how it is at the back. Everybody pulls the same face."),
        line(Head, "back", Soft, "That's you. It's all right. That was always you, back there."),
        line(Head, "back", Keen, "Look! Look at the hands! Nobody's told them!"),
        line(Head, "cup", Any, "In you go."),
        line(Head, "cup", Fond, "Up you go, with the others. Don't let them tell you I was rough."),
        line(Head, "cup", Exact, "Cup. Next."),
        line(Head, "cup", Sour, "And off. You're in my light."),
        line(Head, "cup", Soft, "It's warm in there. The last one left it warm."),
        line(Head, "cup", Keen, "Come and see me again! Well. No."),
        line(Head, "round", Any, "Once round. It takes eight seconds."),
        line(Head, "round", Fond, "Just a trim at the neck. You'll feel a tickle, all the way round."),
        line(Head, "round", Exact, "The ring. Once. Three hundred and sixty degrees."),
        line(Head, "round", Sour, "The quick way. Keep your chin out of it."),
        line(Head, "round", Soft, "This way I don't have to count."),
        line(Head, "round", Keen, "Round we go!"),
        line(Head, "blade", Any, "Three clicks. On the third one you keep still."),
        line(Head, "blade", Fond, "The razor, then. I do like a razor. People have gone off it."),
        line(Head, "blade", Exact, "That is one. There are three."),
        line(Head, "blade", Sour, "The blade. We're behind."),
        line(Head, "blade", Soft, "It's quicker. I asked them if it could be the quick one."),
        line(Head, "blade", Keen, "Oh, the blade! I so seldom get the blade."),
        line(Head, "after the blade", Any, "You can open your eyes. It's been."),
        line(Head, "after the blade", Fond, "There. Try and nod."),
        line(Head, "after the blade", Exact, "That was it. Do not nod."),
        line(Head, "after the blade", Sour, "That was it. Yes. That."),
        line(Head, "after the blade", Soft, "It's over. It was over before I said it."),
        line(Head, "after the blade", Keen, "Did you feel that? Nobody ever feels that!"),
        line(Head, "draw", Any, "No keys today. We'll simply ask it."),
        line(Head, "draw", Fond, "No keys. We'll just see which of you lets go first."),
        line(Head, "draw", Exact, "Drawn. It says so on the sheet. I did not write the sheet."),
        line(Head, "draw", Sour, "They want it drawn. There goes my afternoon."),
        line(Head, "draw", Soft, "I'd sooner use the keys. I did ask. I'd sooner use the keys."),
        line(Head, "draw", Keen, "No keys! I love it when it's no keys."),
        line(Head, "weather", Any, "They say it's raining up there."),
        line(Head, "weather", Fond, "Have you come far? You'll find it's a good deal further going back."),
        line(Head, "weather", Exact, "Two of six. It is holding well. They are not often made like that."),
        line(Head, "weather", Sour, "It's always the good ones that hold."),
        line(Head, "weather", Soft, "You could let go. You could just let it go, you know. It'd be quicker."),
        line(Head, "weather", Keen, "Hear that? That's the thread. That's like a violin."),
        line(Head, "there", Any, "There. That's how you look."),
        line(Head, "there", Fond, "There. You'd never know. Would you know?"),
        line(Head, "there", Exact, "Six of six. Do not turn it for an hour."),
        line(Head, "there", Sour, "There. Don't come back."),
        line(Head, "there", Soft, "There. Nobody'd ever know. Go on, quickly."),
        line(Head, "there", Keen, "It's on! Turn it! Not that far!"),
        line(Head, "this one", Any, "Is it this one?"),
        line(Head, "this one", Fond, "Now, is this you? Have a good look. Most people don't know their own backs."),
        line(Head, "this one", Exact, "Compare, please. Is that yours?"),
        line(Head, "this one", Sour, "This one? It's this one or none."),
        line(Head, "this one", Soft, "I think that's yours. I do hope it's yours."),
        line(Head, "this one", Keen, "Look what I've kept for you!"),
        line(Head, "wrong way", Any, "Ah. The other way about."),
        line(Head, "wrong way", Fond, "Wait, wait. You'd be looking out behind. Some people like that."),
        line(Head, "wrong way", Exact, "Reversed. Half a turn."),
        line(Head, "wrong way", Sour, "Who's hung that back to front?"),
        line(Head, "wrong way", Soft, "Oh. No. I'm so sorry. Round you go."),
        line(Head, "wrong way", Keen, "We could leave it like that! No? No."),
        line(Head, "only a trim", Any, "It's staying on. I shall only tighten it."),
        line(Head, "only a trim", Fond, "Nothing off? Not even a little? As you like."),
        line(Head, "only a trim", Exact, "It is on. One turn and a quarter each."),
        line(Head, "only a trim", Sour, "This one's got its head on. What do they send me that for?"),
        line(Head, "only a trim", Soft, "You're keeping it. You're keeping it! Hold still, I'll do it up nice and tight."),
        line(Head, "only a trim", Keen, "Oh. Are you sure? It'd only take a minute."),
        line(Head, "nobody", Any, "There's nobody on this one."),
        line(Head, "nobody", Fond, "Hello? No. Somebody's been before us."),
        line(Head, "nobody", Exact, "Nothing to remove. I shall write: none."),
        line(Head, "nobody", Sour, "That's been done. Does nobody read the ticket?"),
        line(Head, "nobody", Soft, "Oh, thank goodness. It's been done already."),
        line(Head, "nobody", Keen, "Where is it? Who's got it?"),
        line(Victim, "sees who comes", Any, "That's a hand. Why is there a hand?"),
        line(Victim, "sees who comes", Pleads, "No. No, not my head. Anything else. Not my head."),
        line(Victim, "sees who comes", Bargains, "Do somebody else first. I can wait. I'm good at waiting."),
        line(Victim, "sees who comes", Fights, "You touch my neck and you'll lose that finger."),
        line(Victim, "sees who comes", Talks, "Good morning. I only wanted a little off the top."),
        line(Victim, "sees who comes", Warns, "Don't let it get over you. {next}, don't let it get over you!"),
        line(Victim, "sees who comes", Proud, "I know what I look like, thank you. Put that mirror down."),
        line(Victim, "sees who comes", Numb, "That's me in there. I look as if I knew."),
        line(Victim, "hung", Any, "It's got my neck. I can't turn. It's got my neck."),
        line(Victim, "hung", Pleads, "Loosen it. Please. Just by one hole."),
        line(Victim, "hung", Bargains, "If I let go of it, will you let go of me?"),
        line(Victim, "hung", Fights, "Let go! Let go of my neck!"),
        line(Victim, "hung", Talks, "It's a bit tight, this collar. Do you have a fifteen and a half?"),
        line(Victim, "hung", Warns, "If you've still got hands, keep them up. Hold on to it. Hold on to it!"),
        line(Victim, "hung", Proud, "I've worn worse."),
        line(Victim, "hung", Numb, "There's nothing under my feet. That's all right."),
        line(Victim, "counting", Any, "What happens when you get to nothing?"),
        line(Victim, "counting", Pleads, "Stop counting. Please. It's worse when you count."),
        line(Victim, "counting", Bargains, "Leave one in. Only one. I'd keep it on myself, I'd hold it."),
        line(Victim, "counting", Fights, "Count that again and I'll bite!"),
        line(Victim, "counting", Talks, "I had eight. I'm sure I had eight."),
        line(Victim, "counting", Warns, "It's six. Remember that. There are only six."),
        line(Victim, "counting", Proud, "You've missed a bit."),
        line(Victim, "counting", Numb, "Somebody's unscrewing something. Is it me?"),
        line(Victim, "cord", Any, "Where's it gone? I was holding on with that."),
        line(Victim, "cord", Pleads, "Not that one. I hold things with that one."),
        line(Victim, "cord", Bargains, "Have the legs. Take both the legs and leave me the rest."),
        line(Victim, "cord", Fights, "I'm still holding on! You hear me? I'm still holding on!"),
        line(Victim, "cord", Talks, "Oh. Somebody's turned me off, down there."),
        line(Victim, "cord", Warns, "You don't feel it go. You only find it's gone."),
        line(Victim, "cord", Proud, "I wasn't using it."),
        line(Victim, "cord", Numb, "It's getting quieter down there."),
        line(Victim, "off", Any, "I'm up here. Why am I up here?"),
        line(Victim, "off", Pleads, "Put me back. I was on there. You saw me, I was on there."),
        line(Victim, "off", Bargains, "I didn't feel anything. So we can stop. So it needn't count."),
        line(Victim, "off", Fights, "That's mine! That's mine, get me back on it!"),
        line(Victim, "off", Talks, "Well, that's a weight off my shoulders. Off my. Oh."),
        line(Victim, "off", Warns, "It still hurts. It's off, and it still hurts!"),
        line(Victim, "off", Proud, "Careful. I'm the part that knows how it all works."),
        line(Victim, "off", Numb, "How light."),
        line(Victim, "at the back", Any, "Whose hands are those? They're doing what mine do."),
        line(Victim, "at the back", Any, "That's my back. I've never seen my back."),
        line(Victim, "at the back", Pleads, "Make it stop looking for me. Please. It's looking for me."),
        line(Victim, "at the back", Bargains, "It's in good order. You can see it is. Somebody could put me back on that."),
        line(Victim, "at the back", Fights, "Here! I'm here! Up here, you stupid thing!"),
        line(Victim, "at the back", Talks, "It's a little long at the back. It's a little. It's."),
        line(Victim, "at the back", Warns, "When it brings the mirror, shut your eyes. {next}! Shut your eyes!"),
        line(Victim, "at the back", Proud, "I was always told I had good shoulders. Yes."),
        line(Victim, "at the back", Numb, "It's waving. Should I wave?"),
        line(Victim, "blade", Any, "That was two. I heard two."),
        line(Victim, "blade", Pleads, "Wait. Wait, I haven't. Wait."),
        line(Victim, "blade", Bargains, "Not that. I'll be quiet for the other thing, only not that."),
        line(Victim, "blade", Fights, "Come on, then! Do it! Do it!"),
        line(Victim, "blade", Talks, "Is it raining up there? Somebody said it was raining."),
        line(Victim, "blade", Warns, "There are three clicks. {next}, do you hear? Three."),
        line(Victim, "blade", Proud, "You needn't wait for me."),
        line(Victim, "blade", Numb, "How pretty it is."),
        line(Victim, "drawn", Any, "It's coming. It's coming out. I can feel it coming out."),
        line(Victim, "drawn", Pleads, "There are keys! You've got keys! Use the keys!"),
        line(Victim, "drawn", Bargains, "Undo it. I'll show you which way they turn. Undo it!"),
        line(Victim, "drawn", Fights, "Pull, then. Pull! I'm not letting go."),
        line(Victim, "drawn", Talks, "I was always tall. I was never this. I was always tall."),
        line(Victim, "drawn", Warns, "It's not when it pulls. It's when it stops."),
        line(Victim, "drawn", Proud, "You'll have to do better than that."),
        line(Victim, "drawn", Numb, "It's rather nice to be stretched."),
        line(Victim, "mine", Any, "That's mine. I know that back. No. Yes. That's mine."),
        line(Victim, "mine", Pleads, "Anything. Anything with hands. I'll take it."),
        line(Victim, "mine", Bargains, "I'll have it as it is. I'll never ask what was wrong with it."),
        line(Victim, "mine", Fights, "Give it here! That's got my number on it!"),
        line(Victim, "mine", Talks, "I've lost weight."),
        line(Victim, "mine", Warns, "Look down the neck first. Somebody look that there's nobody in it."),
        line(Victim, "mine", Proud, "It will do. I had a better one."),
        line(Victim, "mine", Numb, "Must I? It was so light up here."),
        line(Victim, "back together", Any, "I can feel my feet. I've got feet!"),
        line(Victim, "back together", Pleads, "Thank you. Don't do that again. Thank you. Don't do that again."),
        line(Victim, "back together", Bargains, "And I can keep it? It's mine, now? I can keep it?"),
        line(Victim, "back together", Fights, "Right. Now come down here."),
        line(Victim, "back together", Talks, "It's a little tight, but I shan't say anything."),
        line(Victim, "back together", Warns, "Don't turn it. Whatever you do, don't turn your head."),
        line(Victim, "back together", Proud, "A quarter of an inch to the left. Never mind."),
        line(Victim, "back together", Numb, "It's heavy again."),
        line(Watcher, "watching", Any, "It went on holding. Did you see? It went on holding."),
        line(Watcher, "watching", Pleads, "I've changed my mind. Somebody tell them I've changed my mind."),
        line(Watcher, "watching", Bargains, "You needn't do that to me. You could just ask me."),
        line(Watcher, "watching", Fights, "Put it back! Put it back on!"),
        line(Watcher, "watching", Talks, "I've only come to be weighed, you know."),
        line(Watcher, "watching", Warns, "Don't look. Don't anybody look."),
        line(Watcher, "watching", Proud, "Mine will keep still. When it's me, mine will keep still."),
        line(Watcher, "watching", Numb, "So that's how one looks from outside."),
        line(Staff, "swept up", Exact, "Head off, fourteen minutes past. Sign here. No. I'll do it."),
        line(Staff, "swept up", Fond, "You've a lovely touch, you know. Everybody says so."),
        line(Staff, "swept up", Sour, "Save your breath. They can't tip you."),
        line(Staff, "swept up", Soft, "Do you have to show it to them? Every time?"),
        line(Staff, "swept up", Keen, "Do the mirror again! Go on. Do the mirror!"),
    ]
};

// ------------------------------------------------------------------------------------------------ what it does with them

struct Chair<'a> {
    rig: &'a Rig,
    j: &'a Job,
    d: dock::Dock,
    m: Hands,
    crown: Hand,
    snip: Hand,
    roll: f32,
    k: f32,
    /// where, while they hang there, the end of their neck is, the middle of their head, their face
    neck: Vec3,
    head: Vec3,
    face: Vec3,
    body: Body,
    has: u8,
    awake: bool,
    you: Spot,
    collar: Id,
    halves: [(Id, f32); 2],
    /// the head, as soon as it is a thing; and how it lies in the hand
    g: u8,
    lies: Affine3A,
}
const FACE: Spot = Spot::Limb(J::Face, Vec3::ZERO);
/// The words for the bolts that are left.
const COUNT: [&str; 6] = ["six", "five", "four", "three", "two", "one"];

// ---- in and out
impl<'a> Chair<'a> {
    fn new(s: &mut Score, rig: &'a Rig, j: &'a Job) -> Chair<'a> {
        let k = j.tall / 1.65;
        let neck = Vec3::from(NECK);
        let body = Figure::new(j.tall).pose(&Held { seat: Affine3A::from_translation(neck - Vec3::Y * 0.436 * k), fight: 0.06, ..Default::default() }, 0.0);
        let worn = s.dice.range(0.1, 0.6);
        let crown = s.hand(rig.arm("crown"));
        let head = neck + Vec3::Y * 0.242 * k;
        let lies = tool_at(rig, crown.arm, head, Vec3::NEG_Y, 0.0).inverse() * Affine3A::from_translation(neck);
        let b = |n: &str| rig.bone(n);
        let c = Chair { rig, j, d: dock::Dock::of(rig), m: Hands::new(j.cruel, worn, 1.15 - 0.3 * j.cruel), crown, snip: s.hand(rig.arm("snip")), roll: 0.0, k, neck, head, face: head - Vec3::Z * 0.17 * k, body, has: j.has, awake: j.awake && j.has & Part::Head.bit() != 0, you: Spot::On(b("you"), Vec3::ZERO), collar: b("collar"), halves: [(b("half.l"), OPEN), (b("half.r"), -OPEN)], g: 0, lies };
        // (what he does with these by himself has nothing to do with this)
        for (h, a) in c.halves { s.mine(h); s.set(h, Dof::RY, a); }
        for n in ["shaft", "moon"] { s.mine(b(n)); }
        for i in 0..6 { s.mine(b(&format!("key{i}"))); }
        for i in 0..7 { s.mine(b(&format!("crown.f{i}"))); s.mine(b(&format!("crown.f{i}a"))); }
        c
    }
    fn at_neck(&self, p: P3) -> Spot { Spot::On(self.collar, p.into()) }
    fn turns(&mut self, s: &mut Score, deg: f32, long: f32, e: Ease) {
        let deg = self.roll + (deg - self.roll + 180.0).rem_euclid(360.0) - 180.0;
        self.roll = deg;
        s.roll(&self.crown, deg, long, e);
    }
    /// They come in, and are talked to. The hand stretches its fingers, one after another; the mirror goes to meet them, so that they see who is coming.
    fn arrives(&mut self, s: &mut Score) -> f32 {
        let t = self.d.comes(s, self.rig, self.j);
        s.say(t * 0.35, Voice::Head, "greets");
        self.crown.t = s.dice.range(0.2, 0.7);
        s.point(&self.crown, Way::To(FACE), 0.6);
        s.open(&self.crown, 0.55, 0.5, Ease::Soft);
        let mut c = self.crown;
        s.to(&mut c, Spot::at([0.0, 3.05, 0.34]), 1.4, Ease::Stalk);
        for i in 0..7 { let q = 1.0 + 0.24 * i as f32; finger(s, self.rig, [0, 1, 3, 5, 6, 4, 2][i], q, 0.18, -30.0, Ease::Snap); finger(s, self.rig, [0, 1, 3, 5, 6, 4, 2][i], q + 0.34, 0.25, 0.0, Ease::Soft); }
        self.crown = c;
        let x = s.dice.range(-0.75, -0.45);
        shows(s, self.rig, 0.6, 1.6, Vec3::new(x, 2.16, -1.62), Vec3::new(1.2, 3.6, -0.9), Ease::Soft, [0.1, -0.2, -0.3]);
        shows(s, self.rig, t - 0.6, 0.8, Vec3::new(x - 0.1, 2.10, -1.66), Vec3::new(0.0, 3.4, -0.75), Ease::Soft, [0.0; 3]);
        s.sees(0, 0.0, Some(Spot::On(self.rig.arms[c.arm].tool, Vec3::NEG_Y * 0.3)));
        s.sees(0, t - 0.5, Some(Spot::On(self.rig.bone("mirror"), Vec3::ZERO)));
        if self.awake { s.say(t + 0.3, Voice::Victim, "sees who comes"); }
        let down = self.d.lowers(s, t + 0.2, 2.2, dock::DROP);
        shows(s, self.rig, down - 1.6, 1.4, Vec3::new(x - 0.1, 1.98, -1.60), Vec3::new(0.0, 2.05, -0.75), Ease::Soft, [0.0; 3]);
        down
    }
    /// The collar has them by the neck, and everything else lets go. They are drawn back under the beam, and hang there. Their hands are free, and know at once where to go.
    fn by_the_neck(&mut self, s: &mut Score, t: f32) -> f32 {
        let (rig, k) = (self.rig, self.k);
        let hung = dock::HUNG[1] - (k - 1.0) * 0.26 + 0.436 * k;
        let c = self.collar;
        let t1 = (t - 1.5).max(0.0);
        s.go(c, Dof::Z, t1, 1.5, -BACK, *s.dice.clone().pick(&[Ease::Stalk, Ease::Oil]));
        s.go(c, Dof::Y, t1, 1.2, hung - self.neck.y, Ease::Soft);
        s.hum(t1, 1.5, "arm.on.mill.ram", Spot::On(c, Vec3::ZERO), 0.5, 1.0);
        if self.awake { s.sees(0, t - 0.4, Some(self.you)); }
        // ---- one half, then the other
        let first = s.dice.below(2);
        let mut u = t + 0.15;
        for i in [first, 1 - first] {
            let long = s.dice.range(0.35, 0.7);
            s.go(self.halves[i].0, Dof::RY, u, long, 0.0, *s.dice.clone().pick(&[Ease::Hit, Ease::Oil, Ease::Snap]));
            u += long * 0.8;
        }
        s.sound(u + 0.1, "arm.mill.collar", self.at_neck([0.0; 3]), 0.9, 1.0);
        s.cue(u + 0.1, What::Dread(0.35));
        let t = s.seat(0, u, 0.18, self.at_neck([0.0, -0.436 * k, 0.0]), Quat::IDENTITY, Ease::Hit);
        let mut order = [J::WristL, J::WristR, J::AnkleL, J::AnkleR];
        s.dice.shuffle(&mut order);
        let mut free = t;
        for w in order {
            let was = Spot::On(match w { J::WristL => self.d.cuffs[0], J::WristR => self.d.cuffs[1], J::AnkleL => self.d.loops[0], _ => self.d.loops[1] }, Vec3::ZERO);
            self.d.lets_go(s, w, free);
            s.pin(0, w, free, 0.15, was, 0.0, Ease::Out);
            if let (Some(i), true) = ([J::WristL, J::WristR].iter().position(|q| *q == w), self.awake) { self.clutches(s, i, free + 0.25); }
            free += s.dice.range(0.12, 0.32);
        }
        s.fight(0, t, 0.3, if self.awake { (self.j.fight + 0.3).min(1.0) } else { 0.0 });
        let up = self.d.lowers(s, free + 0.15, 1.4, 0.0);
        s.go(self.d.frame, Dof::X, up - 0.1, 0.9, -1.72, Ease::Soft);
        s.hum(up - 0.1, 0.9, "arm.on.mill.rail", Spot::On(self.d.frame, Vec3::ZERO), 0.3, 1.1);
        let back = s.dice.range(1.2, 1.8);
        let e = *s.dice.pick(&[Ease::Oil, Ease::Oil, Ease::Notch(3)]);
        s.go(c, Dof::Z, free + 0.2, back, 0.0, e);
        s.go(c, Dof::Y, free + 0.2, back, 0.0, Ease::Oil);
        s.hum(free + 0.2, back, "arm.on.mill.ram", Spot::On(c, Vec3::ZERO), 0.5, 0.8);
        let t = free + 0.2 + back;
        self.sways(s, t - 0.15, 11.0);
        if self.awake { s.say(t, Voice::Victim, "hung"); }
        t
    }
    /// They swing by the neck, less and less.
    fn sways(&self, s: &mut Score, t: f32, deg: f32) {
        let mut u = t;
        for (i, f) in [1.0f32, -0.62, 0.36, -0.18, 0.0].into_iter().enumerate() {
            let q = Quat::from_rotation_x((deg * f).to_radians());
            u = s.seat(0, u, if i == 0 { 0.34 } else { 0.55 }, self.at_neck((q * Vec3::new(0.0, -0.436 * self.k, 0.0)).into()), q, Ease::Soft);
        }
    }
    /// A hand of theirs takes hold of the collar, and pulls.
    fn clutches(&self, s: &mut Score, i: usize, t: f32) {
        let (w, x) = ([J::WristL, J::WristR][i], [-1.0f32, 1.0][i]);
        if self.has & Part::of(w).bit() == 0 { return; }
        let at = [x * s.dice.range(0.17, 0.25), -0.10, -0.29];
        s.pin(0, w, t, 0.30, self.at_neck(at), 0.92, Ease::Snap);
        s.fist(0, i, t + 0.25, 0.12, Some(1.0));
        let mut u = t + 0.7;
        for _ in 0..s.dice.int(2, 4) {
            let d = [at[0] * s.dice.range(1.0, 1.25), at[1] - s.dice.range(0.02, 0.06), at[2] - s.dice.range(0.0, 0.05)];
            u = s.pin(0, w, u, 0.14, self.at_neck(d), 0.92, Ease::Out);
            u = s.pin(0, w, u + 0.12, 0.30, self.at_neck(at), 0.92, Ease::Soft) + s.dice.range(0.2, 1.1);
        }
    }
    /// The hand comes down over their head, and its fingers settle round the skull, one after another.
    fn crowned(&mut self, s: &mut Score, t: f32) -> f32 {
        let (rig, m) = (self.rig, self.m);
        let mut c = self.crown;
        c.t = c.t.max(t - 1.1);
        s.point(&c, Way::DOWN, 0.7);
        s.open(&c, 1.0, 0.5, Ease::Soft);
        s.to(&mut c, Spot::At(self.head + Vec3::Y * 0.52), m.secsish(0.9), Ease::Stalk);
        if self.awake { s.sees(0, c.t - 0.7, Some(Spot::At(self.head + Vec3::new(0.0, 0.75, -0.5)))); }
        let w = m.secsish(0.25 + 0.9 * m.cruel);
        s.wait(&mut c, w);
        s.say(c.t - 0.3, Voice::Head, "chin up");
        if m.cruel < 0.35 && self.awake {
            // (over the hair first, twice, as one does with somebody who is afraid)
            s.open(&c, 0.45, 0.4, Ease::Soft);
            for _ in 0..2 { s.to(&mut c, Spot::At(self.head + Vec3::new(0.0, 0.17, 0.02)), 0.6, Ease::Soft); s.to(&mut c, Spot::At(self.head + Vec3::new(0.0, 0.15, 0.17)), 0.6, Ease::Soft); s.to(&mut c, Spot::At(self.head + Vec3::new(0.0, 0.30, -0.02)), 0.4, Ease::Soft); }
            s.open(&c, 1.0, 0.3, Ease::Soft);
        }
        s.to(&mut c, Spot::At(self.head), m.secsish(0.75), Ease::Oil);
        // ---- they are held back each for itself, and let go one after another
        let mut order: Vec<usize> = (0..7).collect();
        match s.dice.below(3) { 0 => order.sort_by_key(|i| FINGERS[*i] as i32), 1 => order.sort_by_key(|i| -(FINGERS[*i].abs() as i32)), _ => s.dice.shuffle(&mut order) }
        let one = m.secsish(s.dice.range(0.12, 0.22));
        for (n, i) in order.iter().enumerate() {
            for (q, deg) in [(format!("crown.f{i}"), 38.0f32), (format!("crown.f{i}a"), 26.0)] { let b = rig.bone(&q); s.go(b, Dof::RX, c.t, 0.02, deg, Ease::Line); s.go(b, Dof::RX, c.t + 0.06 + n as f32 * one, one * 1.6, 0.0, Ease::Snap); }
            s.sound(c.t + 0.06 + (n as f32 + 1.4) * one, "arm.mill.tap", HEAD, 0.25, 1.2 - 0.06 * n as f32);
        }
        s.open(&c, 0.0, 0.02, Ease::Line);
        s.wait(&mut c, 0.1 + 8.4 * one);
        if s.dice.chance(0.35) {
            // one of them lies on an ear, and is set better
            let i = order[s.dice.below(7)];
            finger(s, rig, i, c.t, 0.25, 26.0, Ease::Soft);
            finger(s, rig, i, c.t + 0.5, 0.3, 0.0, Ease::Soft);
            s.wait(&mut c, 0.7);
        }
        s.cue(c.t - 0.3, What::Dread(0.4));
        // (from here on they look where it has them look)
        if self.awake { s.sees(0, c.t - 0.2, Some(self.you)); }
        s.fight(0, c.t - 0.3, 0.5, if self.awake { self.j.fight * 0.8 + 0.1 } else { 0.0 });
        self.crown = c;
        c.t
    }
    /// What is left of them goes back into the frame. (`whole`: all of them.)
    fn ends(&mut self, s: &mut Score, t: f32, whole: bool) {
        let (rig, k) = (self.rig, self.k);
        s.go(self.d.frame, Dof::X, (t - 0.8).max(0.0), 0.9, 0.0, Ease::Soft);
        for w in [J::WristL, J::WristR, J::AnkleL, J::AnkleR] { if let Some(at) = s.pinned(0, w) { s.pin(0, w, t, 0.2, at, 0.0, Ease::Out); } }
        let hung = dock::HUNG[1] - (k - 1.0) * 0.26 + 0.436 * k;
        let c = self.collar;
        s.go(c, Dof::Z, t + 0.2, 1.4, -BACK, Ease::Oil);
        s.go(c, Dof::Y, t + 0.2, 1.4, hung - self.neck.y, Ease::Oil);
        let t = self.d.lowers(s, t + 0.3, 1.7, dock::DROP);
        let t = self.d.takes_back(s, rig, self.j, t + 0.15, 0.4);
        for (i, (b, a)) in self.halves.into_iter().enumerate() { s.go(b, Dof::RY, t - 0.2 + 0.2 * i as f32, 0.5, a, Ease::Snap); }
        s.sound(t - 0.1, "arm.mill.unlatch", self.at_neck([0.0; 3]), 0.6, 0.9);
        s.go(c, Dof::Z, t + 0.5, 1.1, 0.0, Ease::Oil);
        s.go(c, Dof::Y, t + 0.5, 1.1, 0.0, Ease::Oil);
        let m = rig.bone("mirror");
        s.returns(rig, m, (t - 1.6).max(0.0), 1.4, Ease::Soft, [0.0, 0.2, -0.3]);
        for mut h in [self.crown, self.snip] { h.t = h.t.max(0.1); s.home(&mut h, 1.4); }
        if whole && self.awake { s.say(t + 0.4, Voice::Victim, "back together"); } else if whole { s.say(t + 0.4, Voice::Second, "back together"); }
        let end = self.d.goes(s, t + 0.9);
        s.sound(end - 0.45, "arm.mill.clip", Spot::On(self.d.swing, Vec3::ZERO), 0.9, 1.0);
    }
}
const HEAD: Spot = Spot::Limb(J::Head, Vec3::ZERO);

// ---- what a head is on by
impl Chair<'_> {
    /// One key: in, round, and out again with what it has. Says when it is out.
    fn key(&self, s: &mut Score, i: usize, t: f32, turns: f32, out: bool) -> f32 {
        let (b, m) = (self.rig.bone(&format!("key{i}")), self.m);
        let at = Spot::On(b, Vec3::new(0.0, 0.0, 0.18));
        let t1 = s.go(b, Dof::Z, t, m.secsish(0.28), -0.108, *s.dice.clone().pick(&[Ease::Snap, Ease::Hit, Ease::Oil]));
        s.sound(t1, "arm.mill.tap", at, 0.45, 0.8);
        s.cue(t1, What::Hurt(0.08));
        let stuck = s.dice.chance(0.12 + 0.2 * m.worn);
        let mut u = t1 + 0.05;
        let was = s.now(b, Dof::RZ, u);
        if stuck {
            for _ in 0..2 { u = s.go(b, Dof::RZ, u, 0.12, was + turns.signum() * 14.0, Ease::Hit); s.sound(u, "arm.mill.groan", at, 0.5, 1.3); u = s.go(b, Dof::RZ, u + 0.06, 0.14, was, Ease::Out) + 0.10; s.cue(u, What::Hurt(0.12)); }
        }
        let long = m.secsish(0.24) * turns.abs();
        s.hum(u, long, "arm.on.mill.key", at, 0.5, if stuck { 0.8 } else { 1.0 });
        s.sound(u, "arm.mill.keyturn", at, 0.6, 1.0);
        let u = s.go(b, Dof::RZ, u, long, was + 360.0 * turns, Ease::Oil);
        if out { s.fx(u + 0.05, 0.10, Fx::Shards, at, [0.0, -0.4, 0.0], 0.35); s.sound(u + 0.45, "arm.mill.bolt", Spot::At(self.neck - Vec3::Y * 1.7), 0.5, 1.0 + 0.1 * (i % 3) as f32); }
        s.go(b, Dof::Z, u + 0.05, m.secsish(0.26), 0.0, Ease::Snap)
    }
    /// All six, across and across; and he counts. Says when the last is out.
    fn unscrews(&mut self, s: &mut Score, t: f32) -> f32 {
        let mut order = [0usize, 3, 1, 4, 2, 5];
        match s.dice.below(3) { 0 => order.rotate_left(2), 1 => order.reverse(), _ => {} }
        let mut t = t;
        let shears = if s.dice.chance(0.22) { s.dice.below(5) as i32 + 1 } else { -1 };
        for (n, i) in order.into_iter().enumerate() {
            s.say(t, Voice::Head, COUNT[n]);
            if self.awake && n == 0 { s.say(t + 0.9, Voice::Victim, "counting"); }
            let turns = s.dice.range(2.5, 4.0);
            t = self.key(s, i, t, -turns, true);
            if shears == n as i32 {
                // it has sheared off: that is what the shears are for, and an apology
                let mut h = self.snip;
                h.t = h.t.max(t - 0.4);
                s.say(t + 0.1, Voice::Head, "sorry");
                let at = self.neck + Vec3::new(-0.10, -0.01, -0.05);
                s.point(&h, Way::dir([0.95, -0.10, 0.10]), 0.5);
                s.to(&mut h, Spot::At(at - Vec3::X * 0.24), 0.8, Ease::Snap);
                s.open(&h, 0.6, 0.15, Ease::Snap);
                s.to(&mut h, Spot::At(at), 0.3, Ease::Soft);
                for _ in 0..3 { s.open(&h, 0.05, 0.10, Ease::Hit); s.fx(h.t + 0.08, 0.15, Fx::Sparks, Spot::At(at), [-0.4, 0.4, -0.8], 0.5); s.sound(h.t + 0.08, "arm.mill.snip", Spot::At(at), 0.8, 0.8); s.cue(h.t + 0.08, What::Hurt(0.25)); s.wait(&mut h, 0.22); s.open(&h, 0.5, 0.12, Ease::Snap); s.wait(&mut h, 0.18); }
                s.to(&mut h, Spot::At(at - Vec3::X * 0.42 + Vec3::Y * 0.10), 0.4, Ease::Out);
                self.snip = h;
                t = h.t;
            }
            // (he waits between two and one, if he is in the mood for it)
            t += if n == 4 { 0.2 + 1.6 * self.j.cruel } else { s.dice.range(0.02, 0.30) };
        }
        t
    }
    /// Everything stops for as long as the heart of the house takes for one beat. Nobody knows why it does that just there.
    fn misses_a_beat(&self, s: &mut Score, t: f32) -> f32 {
        for i in 0..4 { let to = if i == 3 { 0.9 } else { 0.35 }; s.lamp(i, t, 0.05, to); s.lamp(i, t + 0.95, 0.08, 1.0); }
        s.sound(t, "arm.mill.beat_missed", self.at_neck([0.0; 3]), 0.7, 1.0);
        s.fight(0, t, 0.05, 0.05);
        s.fight(0, t + 1.0, 0.2, if self.awake { self.j.fight * 0.8 + 0.15 } else { 0.0 });
        s.cue(t + 0.5, What::Dread(0.5));
        t + 1.1
    }
    /// The head comes up by so much in the hand, and there is a gap, with five cords in it. It is still theirs.
    fn loosens(&mut self, s: &mut Score, t: f32) {
        let rig = self.rig;
        let g = s.thing(Spot::Limb(J::Neck, Vec3::ZERO), Quat::IDENTITY);
        self.g = g;
        let mut all = vec![rig.bone("stump"), rig.bone("plug")];
        for i in 0..5 { all.push(rig.bone(&format!("tie{i}"))); for l in 0..4 { all.push(rig.bone(&format!("cord{i}.{l}"))); } }
        for b in &all { s.mine(*b); s.set(*b, Dof::Size, -1.0); s.go(*b, Dof::Size, t, 0.06, 0.0, Ease::Out); }
        s.rides(rig, all[0], 0.0, 0.0, Spot::Limb(J::Neck, Vec3::Y * -0.004), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.rides(rig, all[1], 0.0, 0.0, Spot::Thing(g, Vec3::Y * 0.010), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        for i in 0..5 {
            s.rides(rig, rig.bone(&format!("tie{i}")), 0.0, 0.0, Spot::Thing(g, Self::hole(i)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.pays(rig, rig.cord(&format!("cord{i}")), 0.0, 0.0, 0.0, Ease::Line);
        }
        s.deed(t, Deed::Loose(Part::Head, g));
        let mut c = self.crown;
        c.t = c.t.max(t);
        let lies = self.lies;
        s.takes_as_it_is(rig, &mut c, g, lies);
        self.crown = c;
    }
    /// Where a cord goes into the ring that goes with the head.
    fn hole(i: usize) -> Vec3 { let a = i as f32 / 5.0 * TAU; Vec3::new(a.sin() * 0.038, 0.004, a.cos() * 0.038) }
    /// The hand has the head, and goes with it until the end of the neck is there and the face looks that way. (0 as it always did: to the gallery; more: to their left.)
    fn carries(&mut self, s: &mut Score, neck: Vec3, yaw: f32, nods: f32, long: f32, e: Ease, arc: P3) {
        let q = Quat::from_rotation_y(yaw.to_radians()) * Quat::from_rotation_x(nods.to_radians());
        let tool = Affine3A::from_rotation_translation(q, neck) * self.lies.inverse();
        let way = tool.transform_vector3(Vec3::NEG_Y).normalize_or(Vec3::NEG_Y);
        let tip = Vec3::from(tool.translation) + way * GRIP;
        let (a, b) = (tool_at(self.rig, self.crown.arm, tip, way, 0.0).transform_vector3(Vec3::X), tool.transform_vector3(Vec3::X));
        let deg = a.cross(b).dot(way).atan2(a.dot(b)).to_degrees();
        s.point(&self.crown, Way::Dir(way), long * 0.9);
        self.turns(s, deg, long, e);
        let mut c = self.crown;
        s.over(&mut c, Spot::At(tip), long, e, arc);
        self.crown = c;
    }
    /// A cord springs back to where it came from, and whatever it was for hangs. `torn`: it was pulled out, and nobody had shears.
    fn severs(&mut self, s: &mut Score, i: usize, t: f32, torn: bool) {
        let rig = self.rig;
        let (tie, cord) = (rig.bone(&format!("tie{i}")), rig.cord(&format!("cord{i}")));
        let a = i as f32 / 5.0 * TAU;
        let hangs = Vec3::new(a.sin() * 0.10, if torn { 0.10 } else { 0.035 }, a.cos() * 0.10 - 0.02);
        s.rides(rig, tie, t, 0.30, Spot::Limb(J::Neck, hangs), Quat::IDENTITY, Ease::Snap, [a.sin() * 0.06, 0.05, a.cos() * 0.06]);
        s.pays(rig, cord, t, 0.28, if torn { 0.24 } else { 0.13 }, Ease::Soft);
        s.whips(cord, t, 0.3, 0.05, true);
        s.sound(t, "arm.mill.cord", Spot::Limb(J::Neck, Vec3::ZERO), 0.8, [1.0, 1.06, 0.84, 0.88, 0.62][i]);
        s.fx(t, 0.25, Fx::Crackle, Spot::Limb(J::Neck, Vec3::Y * 0.06), [0.0, 1.0, 0.0], 0.9);
        s.cue(t, What::Hurt(if torn { 0.5 } else { 0.30 }));
        match CORDS[i] {
            Some(p) if self.has & p.bit() != 0 => {
                let w = p.end();
                // it knows it before they do
                if let Some(at) = s.pinned(0, w) { s.pin(0, w, t + 0.05, 0.12, at, 0.0, Ease::In); }
                if p.arm() { s.fist(0, (p.side() > 0.0) as usize, t + 0.02, 0.25, Some(0.0)); }
                s.numbs(0, p, t + 0.05, true);
            }
            Some(_) => {}
            None => { s.fx(t, 0.9, Fx::Steam, Spot::Limb(J::Neck, Vec3::Y * 0.03), [0.0, 0.8, -0.7], 0.45); s.sound(t + 0.05, "arm.mill.breath", Spot::Limb(J::Neck, Vec3::ZERO), 0.7, 1.0); }
        }
    }
    /// The shears go in, wait, and shut. Says when.
    fn snips(&mut self, s: &mut Score, i: usize, t: f32, slow: bool) -> f32 {
        let m = self.m;
        let mut h = self.snip;
        h.t = h.t.max(t);
        let at = self.neck + Self::hole(i) + Vec3::Y * 0.075;
        s.point(&h, Way::dir([0.94, -0.16, 0.04]), 0.4);
        s.open(&h, 0.8, 0.25, Ease::Snap);
        s.to(&mut h, Spot::At(at - Vec3::X * 0.20 + Vec3::Y * 0.03), m.secsish(0.5), Ease::Soft);
        s.to(&mut h, Spot::At(at - Vec3::X * 0.02), m.secsish(0.3), if slow { Ease::Stalk } else { Ease::Soft });
        s.open(&h, 0.35, 0.2, Ease::Soft);
        // (it is plucked, so that they know which one it is)
        if slow { for _ in 0..2 { s.to(&mut h, Spot::At(at + Vec3::new(-0.02, 0.0, -0.02)), 0.10, Ease::Hit); s.sound(h.t, "arm.mill.pluck", Spot::At(at), 0.35, [1.0, 1.06, 0.84, 0.88, 0.62][i]); if let Some(p) = CORDS[i].filter(|p| p.arm()) { s.fist(0, (p.side() > 0.0) as usize, h.t + 0.03, 0.08, Some(0.3)); s.fist(0, (p.side() > 0.0) as usize, h.t + 0.18, 0.12, Some(1.0)); } s.to(&mut h, Spot::At(at - Vec3::X * 0.02), 0.16, Ease::Soft); } }
        let w = m.secsish(0.12 + 0.8 * m.cruel * s.dice.f());
        s.wait(&mut h, w);
        s.open(&h, 0.0, 0.07, Ease::Hit);
        let cut = h.t + 0.06;
        s.sound(cut, "arm.mill.snip", Spot::At(at), 0.8, 1.0);
        s.wait(&mut h, 0.14);
        s.to(&mut h, Spot::At(at - Vec3::X * 0.26 + Vec3::Y * 0.04), m.secsish(0.3), Ease::Out);
        self.snip = h;
        cut
    }
    /// The hands go on. Nobody has told them. They are at the collar still, and then they go where the head was, and there is none; and they feel for the end of the neck, and find that; and
    /// then it is as if they had been told after all. Says when the last of them hangs.
    fn hands_go_on(&mut self, s: &mut Score, t: f32, which: &[usize]) -> f32 {
        let mut end = t;
        let k = self.k;
        for i in which.iter().copied() {
            let (w, x) = ([J::WristL, J::WristR][i], [-1.0f32, 1.0][i]);
            let p = Part::of(w);
            if self.has & p.bit() == 0 { continue; }
            let mut u = t + s.dice.range(0.3, 0.9);
            let places: &[(P3, f32, f32)] = &[([x * 0.13, 0.02, -0.26], 1.0, 0.3), ([x * 0.10, 0.17 * k, -0.17], 0.2, 0.5), ([x * 0.12, 0.33 * k, -0.04], 0.1, 0.6), ([x * 0.05, 0.36 * k, 0.05], 0.9, 0.3), ([x * 0.06, 0.05, -0.08], 0.3, 0.5), ([x * 0.05, 0.02, -0.05], 0.4, 0.25), ([x * 0.06, 0.06, -0.09], 0.3, 0.25), ([x * 0.05, 0.02, -0.05], 0.4, 0.25)];
            for (at, shut, rest) in places { u = s.pin(0, w, u, s.dice.clone().range(0.45, 0.75), self.at_neck(*at), 0.93, Ease::Soft); s.fist(0, i, u - 0.25, 0.25, Some(*shut)); u += rest * s.dice.range(0.7, 1.3); }
            // (one of them is not sure, and waves)
            if s.dice.chance(0.35) { for q in 0..3 { u = s.pin(0, w, u, 0.30, self.at_neck([x * (0.30 + 0.10 * (q % 2) as f32), 0.12, -0.28]), 0.93, Ease::Soft); } s.fist(0, i, u - 0.9, 0.2, Some(0.0)); }
            s.pin(0, w, u, 0.35, self.at_neck([x * 0.22, -0.2, -0.2]), 0.0, Ease::In);
            s.numbs(0, p, u, true);
            s.fist(0, i, u, 0.4, Some(0.0));
            end = end.max(u + 0.4);
        }
        for p in [Part::LegL, Part::LegR] { let u = t + s.dice.range(0.8, 2.6); s.numbs(0, p, u, true); end = end.max(u); }
        end
    }
    /// It is off them.
    fn off(&mut self, s: &mut Score, t: f32, hard: bool) {
        let joint = Spot::Limb(J::Neck, Vec3::ZERO);
        s.deed(t, Deed::Off(Part::Head, self.g));
        self.has &= !Part::Head.bit();
        s.sound(t, if hard { "arm.mill.tear" } else { "arm.mill.off" }, joint, if hard { 1.0 } else { 0.7 }, 1.0);
        s.cue(t, What::Hurt(if hard { 1.0 } else { 0.7 }));
        if hard { s.fx(t, 0.4, Fx::Gush, joint, [0.0, 1.0, -0.2], 0.7); s.cue(t, What::Jolt(0.15)); }
        s.fx(t + 0.2, 5.0, Fx::Oil, joint, [0.0, -1.0, 0.0], 0.35);
        if self.awake { s.say(t + 0.5, Voice::Victim, "off"); }
    }
    /// "And how is that at the back?" They are carried out before themselves and turned round, and the mirror goes behind the one who hangs there, so that nothing is hidden from them.
    fn shows_the_back(&mut self, s: &mut Score, t: f32) -> f32 {
        let (rig, m) = (self.rig, self.m);
        let mut t0 = t.max(self.crown.t);
        self.crown.t = t0;
        // ---- up and out, over the collar
        self.carries(s, self.neck + Vec3::new(0.10, 0.30, -0.30), 0.0, -4.0, m.secsish(1.0), Ease::Oil, [0.0; 3]);
        // ---- round
        let x = 0.80;
        self.carries(s, Vec3::new(x, self.neck.y + 0.10, -0.20), 104.0, 8.0, m.secsish(1.9), *s.dice.clone().pick(&[Ease::Soft, Ease::Oil, Ease::Stalk]), [0.10, 0.12, -0.35]);
        t0 = self.crown.t;
        let chest = Spot::Limb(J::Chest, Vec3::ZERO);
        s.sees(0, t0 - 0.9, Some(chest));
        s.eyes(0, t0 - 0.9, Some(chest));
        // ---- and the mirror behind it
        let back = Vec3::new(-0.62, self.neck.y - 0.02, 0.86);
        shows(s, rig, t0 - 1.7, m.secsish(1.3), back, Vec3::new(x, self.neck.y + 0.30, -0.10), Ease::Soft, [-0.3, 0.1, 0.3]);
        s.say(t0 + 0.1, Voice::Head, "back");
        s.cue(t0 + 0.6, What::Dread(0.7));
        // he moves it a little, as one does, so that one can see the other side as well
        let u = t0 + m.secsish(1.3);
        shows(s, rig, u, 0.7, back + Vec3::new(0.14, 0.06, 0.04), Vec3::new(x, self.neck.y + 0.22, -0.10), Ease::Soft, [0.0; 3]);
        shows(s, rig, u + 1.1, 0.7, back + Vec3::new(-0.08, -0.12, 0.0), Vec3::new(x, self.neck.y + 0.30, -0.10), Ease::Soft, [0.0; 3]);
        s.say(u + 1.6, Voice::Watcher, "watching");
        if self.awake { s.say(u + 0.4, Voice::Victim, "at the back"); s.eyes(0, u + 0.2, Some(Spot::On(rig.bone("mirror"), Vec3::ZERO))); s.eyes(0, u + 1.6, Some(Spot::Limb(J::HandL, Vec3::ZERO))); }
        let mut c = self.crown;
        s.wait(&mut c, m.secsish(2.4) + 1.6 * m.cruel);
        self.crown = c;
        if m.cruel > 0.5 && self.awake { self.carries(s, Vec3::new(x - 0.26, self.neck.y - 0.02, -0.16), 96.0, 14.0, m.secsish(1.0), Ease::Stalk, [0.0; 3]); let mut c = self.crown; s.wait(&mut c, 0.6 + m.cruel); self.crown = c; }
        self.crown.t
    }
    /// Up behind, into the cup; its three fingers shut; the hand lets go, comes back once, and puts a lock of hair straight.
    fn into_the_cup(&mut self, s: &mut Score, t: f32) -> f32 {
        let (rig, m) = (self.rig, self.m);
        self.crown.t = self.crown.t.max(t);
        let g = self.g;
        for i in 0..3 { let f = rig.bone(&format!("rest.f{i}")); s.go(f, Dof::RX, (self.crown.t - 0.5).max(0.0), 0.3, 34.0, Ease::Snap); }
        s.eyes(0, self.crown.t, None);
        self.carries(s, Vec3::from(CUP_NECK) + Vec3::new(-0.10, 0.46, -0.30), 0.0, 0.0, m.secsish(1.9), Ease::Soft, [0.25, 0.30, 0.0]);
        s.sees(0, self.crown.t - 0.7, Some(chair()));
        self.carries(s, Vec3::from(CUP_NECK) + Vec3::Y * 0.14, 0.0, 0.0, m.secsish(0.6), Ease::Soft, [0.0; 3]);
        self.carries(s, Vec3::from(CUP_NECK), 0.0, 0.0, m.secsish(0.4), Ease::Oil, [0.0; 3]);
        let mut c = self.crown;
        s.lay(g, c.t, 0.10, rig.at("rest.neck"), Quat::IDENTITY, Ease::Out, [0.0; 3]);
        for i in 0..3 { let f = rig.bone(&format!("rest.f{i}")); s.go(f, Dof::RX, c.t + 0.08 * i as f32, 0.22, 0.0, Ease::Snap); }
        s.sound(c.t + 0.2, "arm.mill.latch", Spot::at(CUP), 0.6, 1.1);
        s.open(&c, 0.9, m.secsish(0.4), Ease::Soft);
        s.wait(&mut c, m.secsish(0.3));
        s.to(&mut c, Spot::At(Vec3::from(CUP_NECK) + Vec3::new(0.0, 0.66, -0.04)), m.secsish(0.6), Ease::Soft);
        s.say(c.t - 0.2, Voice::Head, "cup");
        s.say(c.t + 1.4, Voice::Staff, "swept up");
        if s.dice.chance(0.55) {
            s.open(&c, 0.35, 0.25, Ease::Soft);
            s.to(&mut c, Spot::At(Vec3::from(CUP_NECK) + Vec3::new(0.12, 0.40, -0.16)), 0.5, Ease::Soft);
            s.to(&mut c, Spot::At(Vec3::from(CUP_NECK) + Vec3::new(0.16, 0.30, 0.02)), 0.5, Ease::Soft);
            s.to(&mut c, Spot::At(Vec3::from(CUP_NECK) + Vec3::new(0.05, 0.70, 0.0)), 0.4, Ease::Out);
        }
        s.deed(c.t + 0.3, Deed::Out(g, 1));
        s.size(g, c.t + 0.3, 0.02, 0.001, Ease::Line);
        self.crown = c;
        c.t
    }
}
/// Where they were a moment ago.
fn chair() -> Spot { Spot::at([0.0, 1.7, 0.2]) }

// ---- what can be asked of it
impl Chair<'_> {
    /// By the book: the bolts, a quarter turn, and the cords, each by its name.
    fn clean(&mut self, s: &mut Score, t: f32) -> f32 {
        let m = self.m;
        let t = self.unscrews(s, t);
        let t = self.misses_a_beat(s, t + 0.15);
        // ---- a quarter turn to the left, and the seal sighs; then it comes up
        self.crown.t = self.crown.t.max(t);
        self.loosens(s, t);
        s.say(t, Voice::Head, "quarter turn");
        self.carries(s, self.neck, 34.0, 0.0, m.secsish(1.3), Ease::Oil, [0.0; 3]);
        s.sound(self.crown.t - 0.2, "arm.mill.seal", HEAD, 0.8, 0.9);
        s.fx(self.crown.t - 0.2, 0.6, Fx::Steam, Spot::Limb(J::Neck, Vec3::ZERO), [0.0, 0.3, -1.0], 0.3);
        s.cue(self.crown.t - 0.2, What::Hurt(0.3));
        self.carries(s, self.neck + Vec3::Y * 0.05, 34.0, 0.0, m.secsish(0.5), Ease::Hit, [0.0; 3]);
        self.carries(s, self.neck + Vec3::Y * 0.19, 6.0, -3.0, m.secsish(1.3), Ease::Oil, [0.0; 3]);
        for i in 0..5 { s.pays(self.rig, self.rig.cord(&format!("cord{i}")), self.crown.t - 1.2, 1.2, 0.235 + 0.02 * (i % 3) as f32, Ease::Soft); }
        if self.awake { s.sees(0, self.crown.t - 0.4, Some(self.you)); }
        // ---- five cords
        let mut order: Vec<usize> = (0..5).filter(|i| CORDS[*i].is_none_or(|p| self.has & p.bit() != 0)).collect();
        s.dice.shuffle(&mut order);
        // (one of them holds: a hand, if there is one. It goes on when the head has gone)
        let holds = if s.dice.chance(0.6) { order.iter().rposition(|i| *i < 2) } else { None };
        if let Some(q) = holds { let i = order.remove(q); order.push(i); }
        let mut t = self.crown.t + 0.2;
        let n = order.len();
        for (q, i) in order.iter().copied().enumerate() {
            if q + 1 == n && holds.is_some() { break; }
            s.say(t + 0.2, Voice::Head, ["left hand", "right hand", "leg", "leg", "breath"][i]);
            let cut = self.snips(s, i, t, m.cruel > 0.3 && q < 3);
            self.severs(s, i, cut, false);
            if self.awake && (q == 0 || q == 2) { s.say(cut + 0.4, Voice::Victim, "cord"); }
            t = cut + m.secsish(0.35) + if q + 2 == n { 1.8 * m.cruel * s.dice.f() } else { 0.0 };
        }
        let goes: Vec<usize> = if let (Some(_), Some(i)) = (holds, order.last().copied()) {
            // it stretches, and stretches; and what is on the other end of it does not know which way to go
            self.crown.t = self.crown.t.max(t);
            self.carries(s, self.neck + Vec3::Y * 0.30, 0.0, -4.0, m.secsish(1.2), Ease::Notch(3), [0.0; 3]);
            s.pays(self.rig, self.rig.cord(&format!("cord{i}")), t, 0.4, 0.0, Ease::Soft);
            s.rattles(self.rig.cord(&format!("cord{i}")), t + 0.3, 1.6, 0.006);
            for r in 0..3 { s.fist(0, i, t + 0.3 + 0.4 * r as f32, 0.1, Some(0.1)); s.fist(0, i, t + 0.5 + 0.4 * r as f32, 0.1, Some(1.0)); }
            t = self.crown.t + 0.25;
            let (tie, cord) = (self.rig.bone(&format!("tie{i}")), self.rig.cord(&format!("cord{i}")));
            s.rides(self.rig, tie, t, 0.25, Spot::Limb(J::Neck, Vec3::new(0.05, 0.16, -0.05)), Quat::IDENTITY, Ease::Snap, [0.0, 0.06, -0.05]);
            s.pays(self.rig, cord, t, 0.25, 0.24, Ease::Soft);
            s.sound(t, "arm.mill.cord", HEAD, 1.0, 1.3);
            vec![i]
        } else { vec![] };
        self.off(s, t, false);
        self.has_gone(s, t, &goes)
    }
    /// It is off: they are shown it, and what is left of them goes on as long as it likes. Says when both are done.
    fn has_gone(&mut self, s: &mut Score, t: f32, hands: &[usize]) -> f32 {
        let end = if hands.is_empty() { t } else { self.hands_go_on(s, t, hands) };
        s.fight(0, t, 0.3, if hands.is_empty() { 0.0 } else { 0.35 });
        s.fight(0, end - 0.3, 0.4, 0.0);
        let u = self.shows_the_back(s, t + 0.2);
        let u = self.into_the_cup(s, u);
        end.max(u - 0.6)
    }
    /// The thin ring with the teeth goes round, once, and takes its time.
    fn ring(&mut self, s: &mut Score, t: f32) -> f32 {
        let (rig, m) = (self.rig, self.m);
        s.say(t, Voice::Head, "round");
        let fangs: Vec<Id> = (0..4).map(|i| rig.bone(&format!("fang{i}"))).collect();
        let runs = [rig.bone("run.l"), rig.bone("run.r")];
        for (i, f) in fangs.iter().enumerate() { s.go(*f, Dof::Z, t + 0.3 + 0.12 * i as f32, 0.35, -0.070, Ease::Snap); }
        s.hum_to(t + 0.2, 0.9, "arm.on.mill.ringgear", self.at_neck([0.0; 3]), [0.1, 0.6], [0.5, 1.0]);
        let mut u = t + 1.0;
        let from = u;
        let binds = s.dice.chance(0.25 + 0.3 * m.worn);
        let legs: Vec<(f32, f32)> = if binds { let a = s.dice.range(110.0, 230.0); vec![(a, 0.42), (a - 36.0, 0.10), (370.0, 0.60)] } else { vec![(s.dice.range(140.0, 220.0), 0.45), (370.0, 0.55)] };
        let mut at = 0.0;
        for (n, (to, share)) in legs.into_iter().enumerate() {
            let long = m.secsish(7.4) * share;
            for r in runs { s.go(r, Dof::RY, u, long, to, Ease::Oil); }
            if to > at {
                for f in [fangs[0], fangs[2]] { s.fx(u + 0.05, long - 0.1, Fx::Sparks, Spot::On(f, Vec3::new(0.0, 0.0, 0.15)), [0.6, 0.4, 0.3], 0.75); }
                s.hum(u, long, "arm.on.mill.bite", self.at_neck([0.0; 3]), 0.8, s.dice.clone().range(0.85, 1.1));
                for q in 0..(long / 0.8) as i32 { s.cue(u + 0.8 * q as f32, What::Hurt(0.22)); }
                // (the hand trembles with it, and so does what it holds)
                s.shake(&Hand { t: u, ..self.crown }, long, 0.005, 24.0);
            } else { s.sound(u, "arm.mill.groan", self.at_neck([0.0; 3]), 0.8, 0.8); s.say(u + 0.2, Voice::Head, "sorry"); }
            at = to;
            u += long + if n == 0 { 0.25 + 0.6 * m.cruel } else { 0.1 };
        }
        s.hum(from, u - from, "arm.on.mill.ringgear", self.at_neck([0.0; 3]), 0.6, 1.0);
        for f in &fangs { s.go(*f, Dof::Z, u - 0.1, 0.25, 0.0, Ease::Snap); }
        for r in runs { s.go(r, Dof::RY, u + 6.0, 0.01, 0.0, Ease::Line); }
        s.cue(u - 0.2, What::Dread(0.6));
        // ---- through, cords and all
        self.crown.t = self.crown.t.max(u);
        self.loosens(s, u);
        for i in 0..5 { self.severs_only(s, i, u); }
        self.off(s, u + 0.02, true);
        self.carries(s, self.neck + Vec3::Y * 0.10, 0.0, 0.0, 0.30, Ease::Out, [0.0; 3]);
        self.has_gone(s, u, &[0, 1])
    }
    /// A cord that has been gone through with all the others: whatever it was for has not heard of it yet.
    fn severs_only(&self, s: &mut Score, i: usize, t: f32) {
        let rig = self.rig;
        let a = i as f32 / 5.0 * TAU;
        s.rides(rig, rig.bone(&format!("tie{i}")), t, 0.2, Spot::Limb(J::Neck, Vec3::new(a.sin() * 0.055, 0.045 + 0.02 * (i % 2) as f32, a.cos() * 0.055)), Quat::IDENTITY, Ease::Snap, [0.0; 3]);
        s.pays(rig, rig.cord(&format!("cord{i}")), t, 0.2, 0.08, Ease::Soft);
        if i == 4 { s.fx(t + 0.1, 1.2, Fx::Steam, Spot::Limb(J::Neck, Vec3::Y * 0.03), [0.0, 0.8, -0.7], 0.4); s.sound(t + 0.1, "arm.mill.breath", Spot::Limb(J::Neck, Vec3::ZERO), 0.7, 1.0); }
    }
    /// Three clicks; and then one is told not to move.
    fn blade(&mut self, s: &mut Score, t: f32) -> f32 {
        let (rig, m) = (self.rig, self.m);
        let (shaft, moon) = (rig.bone("shaft"), rig.bone("moon"));
        let on = Spot::On(shaft, Vec3::ZERO);
        s.say(t - 0.2, Voice::Head, "blade");
        // ---- the first: it lies down. The second and the third: it is drawn back
        s.go(moon, Dof::RX, t, 0.8, -90.0, Ease::Oil);
        s.go(shaft, Dof::RY, t, 0.8, 26.0, Ease::Oil);
        s.sound(t + 0.75, "arm.mill.ratchet", on, 0.9, 0.9);
        if self.awake { s.sees(0, t + 0.2, Some(Spot::On(moon, Vec3::new(0.0, 1.4, 0.0)))); }
        let beat = crate::score::BEAT;
        let mut u = t + beat;
        for (n, a) in [41.0f32, 56.0].into_iter().enumerate() {
            s.go(shaft, Dof::RY, u, 0.26, a, Ease::Hit);
            s.sound(u + 0.2, "arm.mill.ratchet", on, 0.9, 1.0 + 0.12 * n as f32);
            s.cue(u + 0.2, What::Dread(0.35 + 0.2 * n as f32));
            u += beat;
        }
        // (once in a while the spring has broken, and it has to be done by hand)
        let broken = s.dice.chance(0.14);
        u += m.cruel * s.dice.range(0.3, 2.4);
        if self.awake { s.say(u - 0.5, Voice::Victim, "blade"); s.sees(0, u - 0.6, Some(self.you)); }
        let through = if broken {
            s.go(shaft, Dof::RY, u, 0.22, NECK_AT + 44.0, Ease::Drop);
            s.sound(u + 0.05, "arm.mill.slip", on, 0.9, 0.7);
            s.say(u + 0.6, Voice::Head, "sorry");
            let mut v = u + 1.3;
            for n in 0..5 { let a = NECK_AT + 44.0 - 11.0 * (n + 1) as f32; s.go(shaft, Dof::RY, v, 0.42, a, Ease::Hit); s.go(shaft, Dof::RY, v + 0.46, 0.2, a + 4.0, Ease::Soft); s.sound(v + 0.35, "arm.mill.strain", self.at_neck([0.0; 3]), 0.8, 0.8 + 0.08 * n as f32); s.cue(v + 0.4, What::Hurt(0.6)); s.fx(v + 0.35, 0.15, Fx::Sparks, self.at_neck([-0.05, 0.03, -0.05]), [0.4, 0.4, -0.8], 0.5); v += 0.85; }
            s.go(shaft, Dof::RY, v, 0.3, NECK_AT - 4.0, Ease::Oil) - 0.05
        } else {
            s.go(shaft, Dof::RY, u, 0.17, NECK_AT - 4.0, Ease::In);
            s.sound(u, "arm.mill.blade", on, 1.0, 1.0);
            s.go(shaft, Dof::RY, u + 0.18, 0.10, NECK_AT + 1.0, Ease::Out);
            u + 0.12
        };
        self.crown.t = self.crown.t.max(through);
        self.loosens(s, through);
        for i in 0..5 { self.severs_only(s, i, through); }
        self.off(s, through + 0.02, true);
        s.fx(through, 0.25, Fx::Sparks, self.at_neck([0.0, 0.04, -0.05]), [0.8, 0.3, -0.5], 1.2);
        s.cue(through, What::Jolt(0.10));
        // ---- it stands on the steel, as on a tray, and has not heard of it yet
        self.carries(s, self.neck + Vec3::Y * 0.045, 0.0, 0.0, 0.10, Ease::Hit, [0.0; 3]);
        if self.awake { s.lid(0, 0, through + 0.35, 0.08, Some(0.0)); s.lid(0, 1, through + 0.35, 0.08, Some(0.0)); s.lid(0, 0, through + 0.55, 0.12, Some(1.15)); s.lid(0, 1, through + 0.55, 0.12, Some(1.15)); s.lid(0, 0, through + 2.6, 0.4, None); s.lid(0, 1, through + 2.6, 0.4, None); s.sees(0, through + 0.6, Some(self.you)); }
        let mut c = self.crown;
        s.wait(&mut c, 0.9 + 1.2 * m.cruel);
        s.say(c.t - 0.5, Voice::Head, "after the blade");
        self.crown = c;
        self.carries(s, self.neck + Vec3::Y * 0.20, 0.0, 0.0, 0.7, Ease::Oil, [0.0; 3]);
        let t1 = self.crown.t;
        s.go(shaft, Dof::RY, t1, 1.0, 26.0, Ease::Oil);
        s.go(shaft, Dof::RY, t1 + 1.6, 1.2, 0.0, Ease::Soft);
        s.go(moon, Dof::RX, t1 + 1.4, 1.6, 0.0, Ease::Oil);
        self.has_gone(s, through, &[0, 1])
    }
    /// Nothing is undone. The hand only leans upwards, and does not stop.
    fn draw(&mut self, s: &mut Score, t: f32) -> f32 {
        let (rig, m) = (self.rig, self.m);
        s.say(t, Voice::Head, "draw");
        // (the mirror stays with them, so that they do not miss any of it)
        let mir = self.face + Vec3::new(s.dice.sign() * 0.55, -0.12, -0.85);
        shows(s, rig, t - 0.6, 1.4, mir, self.face, Ease::Soft, [0.0, -0.2, -0.2]);
        if self.awake { s.sees(0, t + 0.6, Some(Spot::On(rig.bone("mirror"), Vec3::ZERO))); }
        // (the collar takes a firmer hold: a click, on both sides)
        s.sound(t, "arm.mill.latch", self.at_neck([0.0; 3]), 0.7, 0.8);
        self.crown.t = self.crown.t.max(t);
        self.loosens(s, t + 0.05);
        let mut up = 0.0f32;
        let mut t = t + 0.2;
        // ---- six bolts: it leans, more, more; one of them gives; it sinks back a hair's breadth, and leans again
        for n in 0..6 {
            let more = [0.004f32, 0.004, 0.006, 0.010, 0.014, 0.022][n];
            for q in 0..s.dice.int(2, 3) {
                self.carries(s, self.neck + Vec3::Y * (up + more * 0.5 * (q + 1) as f32), 0.0, -1.0 - 0.6 * n as f32, m.secsish(0.55), Ease::Oil, [0.0; 3]);
                s.sound(self.crown.t, "arm.mill.strain", HEAD, 0.4 + 0.08 * n as f32, 0.8 + 0.06 * (n + q as usize) as f32);
                s.cue(self.crown.t, What::Hurt(0.14 + 0.05 * n as f32));
                let mut c = self.crown;
                s.shake(&c, 0.4, 0.003 + 0.001 * n as f32, 15.0);
                let w = m.secsish(0.25) + m.cruel * s.dice.range(0.0, 0.5);
                s.wait(&mut c, w);
                self.crown = c;
            }
            let at = self.crown.t;
            up += more;
            let a = (n as f32 * 2.0 + 0.5) / 6.0 * TAU;
            s.sound(at, "arm.mill.gives", self.at_neck([0.0; 3]), 0.9, 0.8 + 0.09 * n as f32);
            s.fx(at, 0.12, Fx::Shards, self.at_neck([a.sin() * 0.07, -0.02, a.cos() * 0.07]), [a.sin(), 0.5, a.cos()], 0.9);
            s.fx(at, 0.15, Fx::Sparks, self.at_neck([a.sin() * 0.07, 0.0, a.cos() * 0.07]), [a.sin(), 0.6, a.cos()], 0.4);
            s.cue(at, What::Hurt(0.45));
            s.cue(at, What::Jolt(0.05));
            self.carries(s, self.neck + Vec3::Y * (up + 0.012), 0.0, 0.0, 0.07, Ease::Hit, [0.0; 3]);
            self.carries(s, self.neck + Vec3::Y * up, 0.0, 0.0, 0.25, Ease::Soft, [0.0; 3]);
            if n == 1 { s.say(self.crown.t, Voice::Head, "weather"); }
            if n == 2 && self.awake { s.say(self.crown.t, Voice::Victim, "drawn"); }
            t = self.crown.t;
        }
        // ---- and now the cords, that have not been cut: each comes out as far as it is long
        self.carries(s, self.neck + Vec3::Y * 0.16, 0.0, 0.0, m.secsish(1.0), Ease::Oil, [0.0; 3]);
        let mut order: Vec<usize> = (0..5).filter(|i| CORDS[*i].is_none_or(|p| self.has & p.bit() != 0)).collect();
        s.dice.shuffle(&mut order);
        for (n, i) in order.iter().copied().enumerate() {
            let h = 0.20 + 0.055 * n as f32;
            self.carries(s, self.neck + Vec3::Y * h, 0.0, -2.0, m.secsish(0.9), Ease::Notch(2), [0.0; 3]);
            let at = self.crown.t;
            // whatever is at the other end of it is drawn up
            if let Some(p) = CORDS[i] { if !p.arm() && self.awake { s.pin(0, p.end(), at - 0.8, 0.6, self.at_neck([p.side() * 0.12, -0.72 * self.k, -0.30]), 0.9, Ease::Oil); } else if p.arm() { s.pin(0, p.end(), at - 0.7, 0.5, self.at_neck([p.side() * 0.30, 0.16, -0.20]), 0.9, Ease::Oil); } }
            self.severs(s, i, at, true);
            if n == 1 && self.awake { s.say(at + 0.2, Voice::Victim, "cord"); }
            t = at + 0.15 + 0.5 * m.cruel * s.dice.f();
            self.crown.t = self.crown.t.max(t);
        }
        self.off(s, t, true);
        self.has_gone(s, t, &[])
    }
    /// Somebody has thought better of it: the head comes out of the cup and is put back where it was. He begins with the wrong side to the front, now and then.
    fn rejoin(&mut self, s: &mut Score, t: f32) -> f32 {
        let (rig, m, k) = (self.rig, self.m, self.k);
        let tool = rig.arms[self.crown.arm].tool;
        let (_, q, at) = self.lies.to_scale_rotation_translation();
        // ---- out of the cup
        let mut c = self.crown;
        c.t = c.t.max(t - 1.4);
        let over = Vec3::from(CUP_NECK) + Vec3::Y * 0.242 * k;
        s.open(&c, 1.0, 0.5, Ease::Soft);
        s.point(&c, Way::DOWN, 0.6);
        s.over(&mut c, Spot::At(over + Vec3::Y * 0.50), m.secsish(1.6), Ease::Soft, [0.2, 0.2, 0.1]);
        s.sees(1, c.t - 1.0, Some(Spot::On(tool, Vec3::NEG_Y * 0.3)));
        s.to(&mut c, Spot::At(over), m.secsish(0.6), Ease::Oil);
        s.open(&c, 0.0, m.secsish(0.6), Ease::Soft);
        s.wait(&mut c, m.secsish(0.7));
        for i in 0..3 { let f = rig.bone(&format!("rest.f{i}")); s.go(f, Dof::RX, c.t - 0.2 + 0.07 * i as f32, 0.2, 34.0, Ease::Snap); s.go(f, Dof::RX, c.t + 2.0, 0.6, 0.0, Ease::Soft); }
        s.sound(c.t, "arm.mill.unlatch", Spot::at(CUP), 0.6, 1.1);
        s.perch(1, c.t, 0.08, Spot::On(tool, at), q, Ease::Line);
        self.crown = c;
        self.carries(s, Vec3::from(CUP_NECK) + Vec3::new(-0.10, 0.40, -0.45), 0.0, 0.0, m.secsish(0.9), Ease::Soft, [0.0; 3]);
        // ---- is it this one?
        self.carries(s, Vec3::new(0.80, self.neck.y + 0.10, -0.20), 104.0, 8.0, m.secsish(1.6), Ease::Soft, [0.2, 0.2, -0.3]);
        s.sees(1, self.crown.t - 0.8, Some(Spot::Limb(J::Chest, Vec3::ZERO)));
        s.say(self.crown.t, Voice::Head, "this one");
        s.say(self.crown.t + 1.0, Voice::Second, "mine");
        let mut c = self.crown;
        s.wait(&mut c, m.secsish(1.3) + m.cruel);
        self.crown = c;
        let wrong = s.dice.chance(0.35);
        let above = self.neck + Vec3::Y * 0.21;
        if wrong {
            self.carries(s, above, 180.0, 0.0, m.secsish(1.4), Ease::Soft, [0.0, 0.2, -0.2]);
            s.say(self.crown.t + 0.2, Voice::Head, "wrong way");
            let mut c = self.crown;
            s.wait(&mut c, 1.2 + m.cruel);
            self.crown = c;
            self.carries(s, above + Vec3::Y * 0.05, 90.0, 0.0, m.secsish(0.7), Ease::Soft, [0.0; 3]);
        }
        self.carries(s, above, 0.0, 0.0, m.secsish(1.0), Ease::Soft, [0.0; 3]);
        s.sees(1, self.crown.t - 0.4, Some(self.you));
        // ---- cord by cord: and each time there is something in it again
        let plug = rig.bone("plug");
        let mut all = vec![rig.bone("stump"), plug];
        for i in 0..5 { all.push(rig.bone(&format!("tie{i}"))); for l in 0..4 { all.push(rig.bone(&format!("cord{i}.{l}"))); } }
        for b in &all { s.mine(*b); }
        s.rides(rig, all[0], 0.0, 0.0, Spot::Limb(J::Neck, Vec3::Y * -0.004), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.rides(rig, plug, 0.0, 0.0, Spot::Of(1, J::Neck, Vec3::Y * 0.010), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        for i in 0..5 { let a = i as f32 / 5.0 * TAU; s.rides(rig, rig.bone(&format!("tie{i}")), 0.0, 0.0, Spot::Limb(J::Neck, Vec3::new(a.sin() * 0.10, 0.03, a.cos() * 0.10 - 0.02)), Quat::IDENTITY, Ease::Line, [0.0; 3]); s.pays(rig, rig.cord(&format!("cord{i}")), 0.0, 0.0, 0.13, Ease::Line); }
        let mut order = [0usize, 1, 2, 3, 4];
        s.dice.shuffle(&mut order);
        let mut h = self.snip;
        h.t = h.t.max(self.crown.t - 0.6);
        for i in order {
            let at = self.neck + Self::hole(i) + Vec3::Y * 0.06;
            s.point(&h, Way::dir([0.94, -0.16, 0.04]), 0.4);
            s.open(&h, 0.4, 0.2, Ease::Soft);
            s.to(&mut h, Spot::At(at - Vec3::new(0.05, 0.02, 0.0)), m.secsish(0.42), Ease::Soft);
            s.open(&h, 0.08, 0.12, Ease::Snap);
            let tie = rig.bone(&format!("tie{i}"));
            s.rides(rig, tie, h.t + 0.1, m.secsish(0.4), Spot::Of(1, J::Neck, Self::hole(i)), Quat::IDENTITY, Ease::Soft, [0.0, 0.0, -0.04]);
            s.pays(rig, rig.cord(&format!("cord{i}")), h.t + 0.1, 0.4, 0.23, Ease::Soft);
            s.to(&mut h, Spot::At(at + Vec3::new(-0.05, 0.12, 0.0)), m.secsish(0.45), Ease::Soft);
            let on = h.t + 0.05;
            s.sound(on, "arm.mill.clip_on", Spot::Limb(J::Neck, Vec3::ZERO), 0.6, [1.0, 1.06, 0.84, 0.88, 0.62][i]);
            s.fx(on, 0.18, Fx::Crackle, Spot::Limb(J::Neck, Vec3::Y * 0.1), [0.0, 1.0, 0.0], 0.8);
            if let Some(p) = CORDS[i].filter(|p| self.has & p.bit() != 0) {
                s.numbs(0, p, on, false);
                s.fight(0, on, 0.1, 0.9);
                s.fight(0, on + 0.4, 0.5, 0.12);
                if p.arm() { let i = (p.side() > 0.0) as usize; s.fist(0, i, on + 0.02, 0.07, Some(1.0)); s.fist(0, i, on + 0.35, 0.3, Some(0.1)); s.pin(0, p.end(), on, 0.14, self.at_neck([p.side() * 0.42, -0.02, -0.20]), 0.9, Ease::Snap); s.pin(0, p.end(), on + 0.3, 0.5, self.at_neck([p.side() * 0.3, -0.3, -0.15]), 0.0, Ease::Soft); }
            } else if i == 4 { s.sound(on + 0.1, "arm.mill.breath", Spot::Limb(J::Neck, Vec3::ZERO), 0.6, 1.3); }
            s.open(&h, 0.4, 0.12, Ease::Snap);
        }
        self.snip = h;
        // ---- down, a quarter turn to the right, and six bolts
        self.crown.t = self.crown.t.max(h.t);
        for i in 0..5 { s.pays(rig, rig.cord(&format!("cord{i}")), self.crown.t, 0.9, 0.0, Ease::Soft); }
        self.carries(s, self.neck + Vec3::Y * 0.03, 30.0, 0.0, m.secsish(1.1), Ease::Oil, [0.0; 3]);
        self.carries(s, self.neck, 30.0, 0.0, 0.14, Ease::Hit, [0.0; 3]);
        s.sound(self.crown.t, "arm.mill.collar", self.at_neck([0.0; 3]), 0.8, 1.1);
        s.cue(self.crown.t, What::Jolt(0.05));
        self.carries(s, self.neck, 0.0, 0.0, m.secsish(0.9), Ease::Oil, [0.0; 3]);
        let on = self.crown.t;
        for b in &all { s.shown(*b, on, 0.05, false); }
        s.deed(on, Deed::Fit(0));
        s.perch(1, on, 0.05, Spot::Limb(J::Neck, Vec3::ZERO), Quat::IDENTITY, Ease::Line);
        s.fight(0, on, 0.4, 0.35);
        self.has |= Part::Head.bit();
        let mut t = on + 0.2;
        let mut order = [0usize, 3, 1, 4, 2, 5];
        if s.dice.chance(0.5) { order.reverse(); }
        for i in order { let turns = s.dice.range(2.0, 3.2); t = self.key(s, i, t, turns, false) - 0.10; }
        self.lets_go_of_it(s, t)
    }
    /// The hand lets go, and is still there for a moment; then the mirror: this is how one looks.
    fn lets_go_of_it(&mut self, s: &mut Score, t: f32) -> f32 {
        let m = self.m;
        let mut c = self.crown;
        c.t = c.t.max(t);
        s.open(&c, 0.9, m.secsish(0.6), Ease::Soft);
        s.wait(&mut c, 0.5);
        s.to(&mut c, Spot::At(self.head + Vec3::Y * 0.55), m.secsish(0.8), Ease::Soft);
        // a lock of hair that is not straight
        s.open(&c, 0.30, 0.3, Ease::Soft);
        s.to(&mut c, Spot::At(self.head + Vec3::new(0.16, 0.10, -0.10)), 0.6, Ease::Soft);
        s.to(&mut c, Spot::At(self.head + Vec3::new(0.20, -0.02, 0.06)), 0.6, Ease::Soft);
        s.to(&mut c, Spot::At(self.head + Vec3::Y * 0.60), 0.6, Ease::Out);
        self.crown = c;
        let who = if self.j.option == 4 && self.j.has & Part::Head.bit() == 0 { 1 } else { 0 };
        let at = self.face + Vec3::new(0.22, -0.06, -0.80);
        shows(s, self.rig, c.t - 1.4, 1.2, at, self.face, Ease::Soft, [0.2, -0.1, -0.2]);
        s.sees(who, c.t - 0.4, Some(Spot::On(self.rig.bone("mirror"), Vec3::ZERO)));
        s.say(c.t - 0.2, Voice::Head, "there");
        c.t + 1.5 + m.cruel
    }
    /// Their own head is on, and stays on: it is only tightened. He is a little disappointed.
    fn trim(&mut self, s: &mut Score, t: f32) -> f32 {
        s.say(t, Voice::Head, "only a trim");
        let mut t = t + 0.4;
        let mut order = [0usize, 3, 1, 4, 2, 5];
        if s.dice.chance(0.5) { order.reverse(); }
        for i in order { t = self.key(s, i, t, 1.25, false); t += s.dice.range(0.0, 0.25); }
        self.lets_go_of_it(s, t)
    }
    /// There is no head on this one. The hand comes down over it all the same, and shuts, and has nothing.
    fn nobody(&mut self, s: &mut Score, t: f32) -> f32 {
        let m = self.m;
        let mut c = self.crown;
        c.t = c.t.max(t - 0.6);
        s.point(&c, Way::DOWN, 0.6);
        s.open(&c, 1.0, 0.5, Ease::Soft);
        s.to(&mut c, Spot::At(self.head + Vec3::Y * 0.45), m.secsish(1.0), Ease::Stalk);
        s.to(&mut c, Spot::At(self.head), m.secsish(0.7), Ease::Oil);
        for i in 0..7 { finger(s, self.rig, i, c.t + 0.13 * i as f32, 0.25, -46.0, Ease::Snap); }
        s.wait(&mut c, 1.3);
        s.say(c.t, Voice::Head, "nobody");
        for i in 0..7 { finger(s, self.rig, i, c.t + 0.5 + 0.03 * i as f32, 0.3, 0.0, Ease::Soft); }
        s.wait(&mut c, 0.6);
        // (it feels round the rim, to be sure)
        s.open(&c, 0.2, 0.3, Ease::Soft);
        for q in 0..6 { let a = q as f32 / 5.0 * TAU; s.to(&mut c, Spot::At(self.neck + Vec3::new(a.sin() * 0.05, 0.10, a.cos() * 0.05)), 0.30, Ease::Soft); }
        s.to(&mut c, Spot::At(self.head + Vec3::Y * 0.6), 0.8, Ease::Soft);
        self.crown = c;
        c.t
    }
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let mut c = Chair::new(&mut s, rig, j);
    let on = j.has & Part::Head.bit() != 0;
    if j.option == 4 && !on {
        // (whoever it was hangs there without hearing anything; whoever it is waits in the cup)
        s.perch(1, 0.0, 0.0, rig.at("rest.neck"), Quat::IDENTITY, Ease::Line);
        s.fight(1, 0.0, 0.1, j.fight);
        s.sees(1, 0.0, Some(Spot::at([0.0, 2.6, -0.75])));
    }
    let t = c.arrives(&mut s);
    if j.option == 4 && !on { for p in Part::LIMBS { s.numbs(0, p, 0.0, true); } s.fight(0, 0.0, 0.1, 0.0); }
    let t = c.by_the_neck(&mut s, t);
    let t = if !on && j.option == 4 { c.rejoin(&mut s, t) } else if !on { c.nobody(&mut s, t) } else {
        let t = c.crowned(&mut s, t);
        match j.option { 1 => c.ring(&mut s, t + 0.3), 2 => c.blade(&mut s, t + 0.2), 3 => c.draw(&mut s, t + 0.3), 4 => c.trim(&mut s, t + 0.3), _ => c.clean(&mut s, t + 0.4) }
    };
    c.ends(&mut s, t, c.has & Part::Head.bit() != 0);
    s.done()
}
