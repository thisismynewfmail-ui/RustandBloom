//! A wheel as high as the room, with empty frames on it like coats of ribs, turning a little, stopping, and a lamp like a low moon behind it. Whoever comes lies on a couch, is stood up, turned to
//! the front and measured; ribs close round them from behind; a frame comes down behind their neck, and they are helped into it as one is helped into a coat. Then the ribs let go, one by one, and
//! the last lets them down a hand's breadth into the hooks; the wheel takes them over the top and sets them on the rail. (-7; runs it: staff, an android in somebody's striped waistcoat)
//!
//! Five pins, two steps to a job. An empty frame comes in by the rail while somebody is being hung up, so that at the end everything hangs as it did at the beginning.
//!
//! `in`: the belt from the tongue: they lie on their back, feet first. `out.0`: the rail, heading -x. `in.1`: the same rail, the other way: empty frames; and whoever is to be let down (`down`).
//! `kind`, for `down`: 1 somebody has come for them: they are laid on the couch again and go back by the belt they came on, head first (`out.1`); 2 they are wanted in the Store, and go to the
//! lift on their own feet (`out.2`). `in.2`: new hooks, from the forge.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Feeling, Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::phrases::Hands;
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::Quat;
use std::f32::consts::{FRAC_PI_2, TAU};

pub const MAKE: Make = Make {
    id: "hang",
    name: "the cloakroom",
    sort: Sort::Station,
    room: [6.8, 5.2, 5.8],
    options: &[
        Choice { id: "upright", name: "Upright", about: "Under the arms, wrists up. One hangs as one stood.", takes: takes::BODY },
        Choice { id: "narrow", name: "Narrow", about: "Arms down, strapped to the thighs: three to a metre.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "basket", name: "In a basket", about: "For whoever has nothing left to hang by.", takes: takes::TRUNK | takes::BODY },
        Choice { id: "down", name: "Let down", about: "Out of the frame, and on their feet.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.6, 14.0, 4.0, 9.4],
};

/// The wheel: how large, and where its middle is. The pin that whoever stands on the plate is hung on to is then so many degrees below the height of the axle, and on the other side, two steps on,
/// it is exactly as high as the rail.
const R: f32 = 1.95;
const AXLE: P3 = [0.0, 3.4185, 0.85];
const LOW: f32 = -20.8;
const STEP: f32 = 72.0;
/// While nobody is there the wheel stands so far on, and the plate is free.
const REST: f32 = 24.0;
/// Where they stand, and how high the plate is.
const PLATE: P3 = [1.823, 0.10, 0.85];
const PINS: [&str; 5] = ["pin0", "pin1", "pin2", "pin3", "pin4"];
const WEARS: [&str; 5] = ["wear0", "wear1", "wear2", "wear3", "wear4"];
const TAILS: [&str; 5] = ["tail0", "tail1", "tail2", "tail3", "tail4"];
/// The cage of ribs on each pin: two doors, theirs left and right.
const DOORS: [[&str; 5]; 2] = [["door.l0", "door.l1", "door.l2", "door.l3", "door.l4"], ["door.r0", "door.r1", "door.r2", "door.r3", "door.r4"]];
/// An empty frame carries its tail folded up behind, or it would drag over the floor.
const FOLD: f32 = -166.0;
/// The ribs of the stand, from the hips up; and how far they stand open.
const RIBS: [[&str; 5]; 2] = [["rib.l0", "rib.l1", "rib.l2", "rib.l3", "rib.l4"], ["rib.r0", "rib.r1", "rib.r2", "rib.r3", "rib.r4"]];
const WIDE: f32 = 74.0;
/// The couch turns about this; from there its foot is half a metre off.
const COUCH: P3 = [2.231, 0.62, 0.85];
const FOOT: f32 = -0.50;
/// Its foot folds under it, about here, or it would lie down again through whoever has just been stood up.
const HINGE: f32 = -0.08;
const UNDER: f32 = 150.0;

fn pin(deg: f32) -> [f32; 2] {
    let a = deg.to_radians();
    [a.cos() * R, a.sin() * R]
}
/// What an empty frame looks like: the upper half of it, from the pin down; and its tail, from the joint in its back.
fn wears(k: &mut Bench, s: &Spec) {
    let cast = if s.house == 1 { S::BLACK_IRON } else { S::BONE };
    k.cube([0.0, -0.16, 0.0], [0.10, 0.24, 0.42], S::IRON);
    k.both(|k| { k.cube([0.10, -0.06, 0.0], [0.03, 0.26, 0.36], S::IRON); k.cube([0.075, -0.17, 0.0], [0.06, 0.05, 0.30], S::IRON); for z in [-0.12f32, 0.12] { k.tube([0.057, 0.015, z], [0.093, 0.015, z], 0.055, 5, S::STEEL); } });
    k.lathe([0.0, -0.24, 0.0], [0.0, -1.0, 0.0], &[[0.055, 0.0], [0.045, 0.06], [0.075, 0.13], [0.040, 0.25]], 7, S::IRON);
    k.gut(&[(Vec3::new(-0.52, -0.54, 0.02), 0.030), (Vec3::new(-0.40, -0.51, 0.04), 0.045), (Vec3::new(-0.16, -0.46, 0.06), 0.052), (Vec3::new(0.0, -0.45, 0.06), 0.064), (Vec3::new(0.16, -0.46, 0.06), 0.052), (Vec3::new(0.40, -0.51, 0.04), 0.045), (Vec3::new(0.52, -0.54, 0.02), 0.030)], 6, cast);
    let v: Vec<(Vec3, f32)> = (0..11).map(|i| { let u = i as f32 / 10.0; (Vec3::new(0.0, -0.48 - 0.60 * u, 0.10 + 0.10 * u), if i % 2 == 0 { 0.058 } else { 0.038 }) }).collect();
    k.gut(&v, 6, cast);
    for i in 0..3 { let y = -0.60 - 0.18 * i as f32; k.cone([0.0, y, 0.16 + 0.03 * i as f32], [0.0, y - 0.05, 0.26 + 0.03 * i as f32], 0.022, 0.004, 4, cast); }
    k.both(|k| {
        k.gut(&[(Vec3::new(0.22, -0.48, 0.06), 0.028), (Vec3::new(0.27, -0.68, 0.13), 0.026), (Vec3::new(0.26, -0.90, 0.08), 0.030), (Vec3::new(0.24, -0.94, -0.06), 0.034), (Vec3::new(0.24, -0.88, -0.15), 0.020)], 5, S::IRON);
        // the cuffs hang open
        k.beam([0.475, -0.54, 0.02], [0.42, -0.80, 0.0], 0.014, 0.014, S::STEEL);
        k.lathe([0.415, -0.79, 0.0], [-0.1, -1.0, 0.0], &[[0.030, 0.0], [0.060, 0.025], [0.060, 0.080], [0.050, 0.095]], 7, S::IRON);
    });
}
fn tail(k: &mut Bench, s: &Spec) {
    let cast = if s.house == 1 { S::BLACK_IRON } else { S::BONE };
    let v: Vec<(Vec3, f32)> = (0..13).map(|i| { let u = i as f32 / 12.0; (Vec3::new(0.0, -0.78 * u, 0.0), if i % 2 == 0 { 0.050 - 0.008 * u } else { 0.034 }) }).collect();
    k.gut(&v, 6, cast);
    for i in 0..4 { let y = -0.08 - 0.18 * i as f32; k.cone([0.0, y, 0.04], [0.0, y - 0.05, 0.13], 0.020, 0.004, 4, cast); }
    k.both(|k| { k.gut(&[(Vec3::new(0.0, -0.72, -0.04), 0.022), (Vec3::new(0.18, -0.73, -0.10), 0.020), (Vec3::new(0.21, -0.76, -0.22), 0.016), (Vec3::new(0.10, -0.80, -0.32), 0.007)], 4, S::STEEL); });
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let (bone, leg, brass) = if black { (S::BLACK_IRON, S::PLATE_DARK, S::STEEL) } else { (S::BONE, S::PLATE_RUST, S::BRASS) };
    idle::build(k);
    // ---- the floor of it, and the plate: two soles let into it say where one stands
    k.stand([0.1, 0.0, 0.80], [6.2, 0.045, 3.4], S::TREAD).band(F::Sides, 0.0, 0.03, S::STEEL);
    k.lathe([PLATE[0], 0.03, PLATE[2]], [0.0, 1.0, 0.0], &[[0.56, 0.0], [0.56, 0.03], [0.50, 0.045]], 18, S::BLACK_IRON);
    k.part("plate", [PLATE[0], 0.0, PLATE[2]], |k| {
        k.lathe([0.0, 0.06, 0.0], [0.0, 1.0, 0.0], &[[0.48, 0.0], [0.48, 0.03], [0.46, 0.038]], 18, brass).clad(F::Top, S::TREAD);
        k.both(|k| { k.loft(&[([0.106, 0.102, 0.10], [0.075, 0.012], 2.6), ([0.106, 0.102, 0.03], [0.055, 0.012], 2.6), ([0.106, 0.102, -0.09], [0.085, 0.012], 2.6), ([0.106, 0.102, -0.15], [0.050, 0.012], 2.4)], [0.0, 0.0, -1.0], 7, brass); });
    });
    k.block([PLATE[0], 0.0, PLATE[2]], [1.1, 0.12, 1.1]);
    // ---- two pairs of legs, a stub of an axle on each: between the two discs of the wheel there is nothing, for that is the way they go
    for (z, w) in [(0.12f32, 1.28f32), (1.62, 1.50)] {
        k.both(|k| {
            k.beam([w, 0.0, z], [0.10, AXLE[1] - 0.10, z], 0.20, 0.17, leg).band(F::Sides, 0.0, 0.04, S::STEEL);
            k.stand([w, 0.0, z], [0.44, 0.09, 0.36], S::BLACK_IRON);
        });
        k.beam([-w * 0.66, 1.18, z], [w * 0.66, 1.18, z], 0.10, 0.12, S::BLACK_IRON);
        k.tube([0.0, AXLE[1], z - 0.13], [0.0, AXLE[1], z + 0.13], 0.26, 12, S::BLACK_IRON);
        let q = if z < 0.8 { 0.30 } else { 1.40 };
        k.tube([0.0, AXLE[1], z], [0.0, AXLE[1], q], 0.105, 10, S::ROD);
    }
    k.tube([0.0, AXLE[1], -0.05], [0.0, AXLE[1], 0.0], 0.13, 8, brass);
    k.block([1.05, 0.0, 0.12], [0.6, 2.0, 0.3]);
    k.block([-1.05, 0.0, 0.12], [0.6, 2.0, 0.3]);
    // (a spine for a buttress, that has grown up to it)
    k.spine(&[[-0.34, 0.05, 2.42], [-0.26, 1.10, 2.36], [-0.10, 2.20, 2.14], [0.0, 3.20, 1.86]], [0.0, 0.0, 1.0], 0.44, 0.34, bone);
    k.gut(&[(Vec3::new(-0.34, 0.0, 2.42), 0.26), (Vec3::new(-0.34, 0.20, 2.42), 0.16)], 8, bone);
    // ---- the lamp behind it: it is never put out, and one sees whoever goes over the top as a cut-out of black paper
    k.tube([0.0, 4.02, 2.66], [0.0, 4.02, 2.44], 0.78, 22, if black { S::PLATE_DARK } else { S::ENAMEL_GREEN });
    k.tube([0.0, 4.02, 2.46], [0.0, 4.02, 2.40], 0.66, 22, if black { S::LAMP_RED.lit(0.85) } else { S::LAMP_AMBER.lit(0.95) });
    for i in 0..5 { let y = 3.55 + 0.235 * i as f32; let w = (0.72f32 * 0.72 - (y - 4.02) * (y - 4.02)).max(0.0).sqrt(); k.beam([-w, y, 2.37], [w, y, 2.37], 0.022, 0.022, S::BLACK_IRON); }
    k.beam([0.0, 0.0, 2.62], [0.0, 3.3, 2.62], 0.14, 0.10, S::BLACK_IRON);
    k.lamp([0.0, 4.0, 1.95], if black { [1.0, 0.16, 0.08] } else { [1.0, 0.62, 0.26] }, 5.6);
    k.cage_lamp([2.62, 2.92, -0.30], [-0.25, -1.0, 0.2], 0.11, if black { S::LAMP_COLD } else { S::LAMP_AMBER }, if black { [0.45, 0.62, 0.8] } else { [0.85, 0.60, 0.32] }, 3.4);
    k.gut(&[(Vec3::new(3.20, 0.0, 0.10), 0.07), (Vec3::new(3.26, 1.6, 0.06), 0.045), (Vec3::new(3.12, 2.75, -0.10), 0.040), (Vec3::new(2.86, 3.02, -0.24), 0.032), (Vec3::new(2.62, 2.96, -0.30), 0.03)], 6, bone);
    // ---- the wheel
    let wheel = k.part("wheel", AXLE, |k| {
        for z in [-0.50f32, 0.50] {
            let n = 25;
            let at = |i: usize, r: f32| { let a = i as f32 / n as f32 * TAU; [a.cos() * r, a.sin() * r, z] };
            for i in 0..n { k.beam(at(i, R), at(i + 1, R), 0.10, 0.10, S::BLACK_IRON); }
            for i in 0..5 {
                let a = (LOW + REST + STEP * i as f32).to_radians();
                let q = |r: f32, side: f32| Vec3::new(a.cos() * r - a.sin() * side, a.sin() * r + a.cos() * side, z);
                k.gut(&[(q(0.14, 0.0), 0.105), (q(0.34, 0.015), 0.070), (q(0.95, 0.03), 0.046), (q(1.52, 0.015), 0.055), (q(1.78, 0.0), 0.090), (q(1.90, 0.0), 0.070)], 7, bone);
                k.gut(&[(q(0.22, 0.09), 0.014), (q(0.98, 0.10), 0.030), (q(1.74, 0.05), 0.012)], 5, S::SINEW_DARK);
            }
            k.tube([0.0, 0.0, z - 0.07], [0.0, 0.0, z + 0.07], 0.24, 12, S::IRON);
        }
        // teeth, for the pawl
        for i in 0..40 { let a = (i as f32 + 0.5) / 40.0 * TAU; k.within(glam::Affine3A::from_rotation_translation(Quat::from_rotation_z(a), Vec3::ZERO), |k| { k.taper([R - 0.10, -0.045, -0.50], [0.10, 0.07], [R - 0.07, 0.035, -0.50], [0.03, 0.07], S::STEEL); }); }
        for i in 0..5 { let [x, y] = pin(LOW + REST + STEP * i as f32); k.tube([x, y, -0.52], [x, y, 0.52], 0.036, 7, S::ROD); }
        k.lamp([0.0, 0.0, -0.9], [0.10, 0.07, 0.04], 1.0);
    });
    for i in 0..5 {
        let [x, y] = pin(LOW + REST + STEP * i as f32);
        let q = k.on(wheel, |k| k.bone(PINS[i], [x, y, 0.0]));
        k.on(q, |k| {
            // two claws of the pin's own: they shut over whatever hangs there
            for z in [-0.26f32, 0.26] { k.gut(&[(Vec3::new(0.0, 0.05, z), 0.030), (Vec3::new(0.07, 0.03, z), 0.024), (Vec3::new(0.07, -0.05, z * 0.92), 0.018), (Vec3::new(0.02, -0.08, z * 0.86), 0.007)], 5, S::STEEL); }
            // and a cage: a back of its own, and four pairs of ribs in two doors, that shut round whoever is taken over the top
            k.gut(&[(Vec3::new(0.0, 0.0, 0.40), 0.050), (Vec3::new(0.0, -0.26, 0.40), 0.036), (Vec3::new(0.0, -0.44, 0.38), 0.050), (Vec3::new(0.0, -0.58, 0.40), 0.032), (Vec3::new(0.0, -0.74, 0.39), 0.048), (Vec3::new(0.0, -0.88, 0.40), 0.030), (Vec3::new(0.0, -1.04, 0.38), 0.044), (Vec3::new(0.0, -1.18, 0.37), 0.028), (Vec3::new(0.0, -1.32, 0.34), 0.040), (Vec3::new(0.0, -1.44, 0.28), 0.012)], 6, bone);
            for (side, x) in [(0usize, -1.0f32), (1, 1.0)] {
                k.part(DOORS[side][i], [x * 0.03, 0.0, 0.37], |k| for j in 0..4 {
                    let (y, w) = (-0.42 - 0.295 * j as f32, [0.36f32, 0.47, 0.50, 0.42][j]);
                    k.gut(&[(Vec3::new(0.0, y, 0.0), 0.030), (Vec3::new(x * w * 0.55, y + 0.030, -0.035), 0.031), (Vec3::new(x * w * 0.95, y + 0.010, -0.21), 0.027), (Vec3::new(x * w, y - 0.030, -0.42), 0.023), (Vec3::new(x * w * 0.78, y - 0.075, -0.61), 0.017), (Vec3::new(x * w * 0.36, y - 0.110, -0.715), 0.006)], 5, bone);
                });
            }
            let w = k.bone(WEARS[i], [0.0; 3]);
            k.on(w, |k| { wears(k, s); let t = k.bone(TAILS[i], [0.0, -1.07, 0.20]); k.on(t, |k| tail(k, s)); });
        });
    }
    // ---- what turns it: a cylinder that kicks a crank, tooth by tooth, and a pawl of bone that will not let it back
    k.part("crank", [0.0, AXLE[1], 0.0], |k| { k.gut(&[(Vec3::ZERO, 0.12), (Vec3::new(-0.30, -0.16, 0.0), 0.075), (Vec3::new(-0.62, -0.34, 0.0), 0.070)], 7, bone); k.tube([-0.62, -0.34, -0.09], [-0.62, -0.34, 0.09], 0.05, 7, S::STEEL); });
    let crank = k.bones.iter().position(|b| b.name == "crank").expect("just made") as Id;
    k.ram_between("kick", 0, [-1.86, 0.34, -0.02], crank, [-0.62, -0.34, 0.0], 0.115, 1.75);
    k.stand([-1.86, 0.0, -0.02], [0.44, 0.24, 0.40], S::BLACK_IRON);
    k.tube([-1.86, 0.34, -0.20], [-1.86, 0.34, 0.16], 0.10, 8, S::IRON);
    k.block([-1.86, 0.0, -0.02], [0.5, 0.5, 0.5]);
    k.hose_still(&[[-1.86, 0.24, 0.16], [-2.10, 0.10, 0.5], [-2.0, 0.08, 1.2], [-1.4, 0.10, 1.9]], 0.05, S::HOSE);
    k.part("pawl", [0.30, 1.30, 0.35], |k| { k.gut(&[(Vec3::ZERO, 0.060), (Vec3::new(-0.13, 0.05, 0.0), 0.050), (Vec3::new(-0.27, 0.15, 0.0), 0.034), (Vec3::new(-0.32, 0.225, 0.0), 0.012)], 6, bone); });
    k.beam([0.30, 1.18, 0.12], [0.30, 1.32, 0.34], 0.10, 0.10, S::BLACK_IRON);
    // ---- the rail, a tongue of it that comes down to the wheel, and a punch that bites the docket of whoever goes by
    let rail = |k: &mut Bench, a: f32, b: f32| { let (m, l) = ((a + b) * 0.5, (a - b).abs()); k.cube([m, 0.09, 0.0], [l, 0.035, 0.17], S::IRON); k.cube([m, 0.0, 0.0], [l, 0.15, 0.035], S::PLATE_DARK); k.cube([m, -0.075, 0.0], [l, 0.035, 0.17], S::STEEL); };
    k.moved([0.0, 5.05, AXLE[2]], |k| { rail(k, -1.66, -3.40); k.cube([-1.70, 0.15, 0.0], [0.10, 0.10, 0.24], S::HAZARD); });
    k.gut(&[(Vec3::new(-3.02, 0.0, 1.62), 0.20), (Vec3::new(-3.02, 0.24, 1.62), 0.11), (Vec3::new(-3.02, 2.4, 1.66), 0.085), (Vec3::new(-3.02, 4.6, 1.58), 0.10), (Vec3::new(-2.98, 5.24, 1.38), 0.12), (Vec3::new(-2.92, 5.34, 1.02), 0.08), (Vec3::new(-2.90, 5.16, 0.86), 0.06)], 8, bone);
    k.gut(&[(Vec3::new(-3.02, 4.7, 1.56), 0.07), (Vec3::new(-2.55, 5.30, 1.30), 0.05), (Vec3::new(-2.05, 5.36, 1.00), 0.045), (Vec3::new(-1.92, 5.15, 0.86), 0.05)], 6, bone);
    k.part("points", [-1.64, 5.05, AXLE[2]], |k| { rail(k, 0.0, 0.50); k.tube([0.0, 0.0, -0.10], [0.0, 0.0, 0.10], 0.05, 7, S::STEEL); });
    k.beam([-2.30, 5.36, 0.30], [-2.30, 5.10, 0.30], 0.07, 0.07, S::IRON);
    k.beam([-2.30, 5.34, 0.28], [-2.30, 5.34, 1.18], 0.07, 0.07, S::IRON);
    k.part("punch", [-2.30, 5.10, 0.30], |k| { k.gut(&[(Vec3::ZERO, 0.045), (Vec3::new(0.0, -0.14, 0.12), 0.034), (Vec3::new(0.0, -0.22, 0.30), 0.028), (Vec3::new(0.0, -0.20, 0.40), 0.012)], 6, S::STEEL); k.gut(&[(Vec3::new(0.0, -0.05, 0.02), 0.03), (Vec3::new(0.0, -0.30, 0.14), 0.028), (Vec3::new(0.0, -0.30, 0.34), 0.022), (Vec3::new(0.0, -0.23, 0.41), 0.010)], 6, brass); });
    // ---- the stand behind the plate: a back of bone with its ribs open, and nobody in it
    k.lathe([PLATE[0], 0.0, 1.56], [0.0, 1.0, 0.0], &[[0.30, 0.0], [0.28, 0.05], [0.12, 0.09], [0.075, 0.16], [0.060, 0.90]], 9, brass);
    k.block([PLATE[0], 0.0, 1.56], [0.5, 1.7, 0.4]);
    let stand = k.part("stand", [PLATE[0], 0.0, 0.0], |k| {
        k.tube([0.0, 0.36, 1.56], [0.0, 1.00, 1.56], 0.055, 8, S::ROD);
        k.spine(&[[0.0, 0.62, 1.52], [0.0, 1.10, 1.42], [0.0, 1.66, 1.44], [0.0, 1.98, 1.54]], [0.0, 0.0, 1.0], 0.20, 0.15, bone);
        k.both(|k| { k.gut(&[(Vec3::new(0.02, 0.70, 1.50), 0.020), (Vec3::new(0.11, 1.20, 1.50), 0.038), (Vec3::new(0.03, 1.80, 1.50), 0.014)], 5, S::SINEW_DARK); });
    });
    k.on(stand, |k| for (side, x) in [(0usize, -1.0f32), (1, 1.0)] { for i in 0..5 {
        let q = [0.94f32, 1.0, 1.06, 1.02, 0.72][i];
        k.part(RIBS[side][i], [x * 0.055, 0.80 + 0.165 * i as f32, 1.37], |k| {
            k.tube([0.0, -0.045, 0.0], [0.0, 0.045, 0.0], 0.034, 7, S::STEEL);
            k.gut(&[(Vec3::ZERO, 0.030), (Vec3::new(x * 0.13 * q, 0.012, -0.10), 0.036), (Vec3::new(x * 0.235 * q, 0.010, -0.28), 0.032), (Vec3::new(x * 0.252 * q, -0.004, -0.46), 0.026), (Vec3::new(x * 0.175 * q, -0.022, -0.64), 0.019), (Vec3::new(x * 0.040 * q, -0.034, -0.735), 0.008)], 6, bone);
            // (they are padded where they touch)
            k.gut(&[(Vec3::new(x * 0.218 * q, 0.006, -0.34), 0.012), (Vec3::new(x * 0.222 * q, 0.0, -0.46), 0.024), (Vec3::new(x * 0.150 * q, -0.018, -0.62), 0.012)], 5, S::HIDE);
        });
    } });
    // ---- a measuring rod with a slide
    k.tube([1.24, 0.0, 1.36], [1.24, 2.42, 1.36], 0.022, 6, brass);
    k.tube([1.24, 0.0, 1.36], [1.24, 0.05, 1.36], 0.10, 9, brass);
    for i in 0..15 { k.cube([1.24, 0.90 + 0.10 * i as f32, 1.335], [if i % 5 == 0 { 0.075 } else { 0.05 }, 0.010, 0.012], S::BLACK_IRON); }
    k.part("slide", [1.24, 2.26, 1.36], |k| {
        k.tube([0.0, -0.06, 0.0], [0.0, 0.06, 0.0], 0.040, 7, S::STEEL);
        k.beam([0.02, 0.0, -0.02], [0.52, 0.0, -0.46], 0.03, 0.022, brass);
        k.lathe([0.575, 0.0, -0.505], [0.0, -1.0, 0.0], &[[0.03, -0.02], [0.115, 0.0], [0.115, 0.014]], 10, brass);
    });
    // ---- the couch: hide over iron, a board for the feet, a roll for the neck. It has stood in better rooms
    let couch = k.part("couch", COUCH, |k| {
        for z in [-0.27f32, 0.27] { k.tube([HINGE, 0.20, z], [1.13, 0.20, z], 0.026, 7, S::STEEL); }
        for i in 0..4 { let x = -0.02 + 0.34 * i as f32; k.beam([x, 0.185, -0.27], [x, 0.185, 0.27], 0.05, 0.02, bone); }
        for i in 0..3 { let x = 0.12 + 0.385 * i as f32; k.loft(&[([x - 0.185, 0.235, 0.0], [0.50, 0.05], 5.0), ([x, 0.240, 0.0], [0.52, 0.082], 5.0), ([x + 0.185, 0.235, 0.0], [0.50, 0.05], 5.0)], [1.0, 0.0, 0.0], 10, S::HIDE); }
        k.tube([HINGE, 0.20, -0.29], [HINGE, 0.20, 0.29], 0.030, 7, brass);
        k.tube([1.04, 0.315, -0.22], [1.04, 0.315, 0.22], 0.062, 9, S::HIDE);
        for (x, m) in [(0.36f32, S::WEBBING), (0.86, S::HIDE)] { for z in [-1.0f32, 1.0] { k.sheet([x - 0.03, 0.20, z * 0.295], [0.06, 0.0, 0.0], [0.0, -0.26, z * 0.03], m); k.cube([x, -0.06, z * 0.325], [0.075, 0.05, 0.02], brass); } }
        k.tube([0.0, 0.0, -0.36], [0.0, 0.0, 0.36], 0.045, 8, S::STEEL);
        for z in [-0.27f32, 0.27] { k.gut(&[(Vec3::new(0.0, 0.0, z), 0.05), (Vec3::new(0.06, 0.10, z), 0.034), (Vec3::new(0.02, 0.19, z), 0.044)], 6, bone); }
    });
    k.on(couch, |k| k.part("flap", [HINGE, 0.20, 0.0], |k| {
        let l = FOOT - HINGE;
        for z in [-0.24f32, 0.24] { k.tube([0.0, 0.0, z], [l, 0.0, z], 0.022, 6, S::STEEL); }
        k.loft(&[([-0.02, 0.035, 0.0], [0.48, 0.05], 5.0), ([l * 0.5, 0.040, 0.0], [0.50, 0.080], 5.0), ([l + 0.02, 0.035, 0.0], [0.48, 0.05], 5.0)], [-1.0, 0.0, 0.0], 10, S::HIDE);
        k.cube([l - 0.012, 0.11, 0.0], [0.024, 0.26, 0.48], S::TREAD);
    }));
    for z in [-0.40f32, 0.40] { k.taper([COUCH[0] + 0.05, 0.04, COUCH[2] + z], [0.40, 0.07], [COUCH[0], COUCH[1] + 0.06, COUCH[2] + z], [0.14, 0.07], S::BLACK_IRON); }
    k.stand([3.02, 0.04, 0.85], [0.30, 0.12, 0.34], S::BLACK_IRON);
    k.ram_between("couch.ram", 0, [3.02, 0.20, 0.85], couch, [0.62, 0.17, 0.0], 0.052, 0.56);
    k.block([2.75, 0.0, 0.85], [1.2, 0.9, 0.75]);
    for x in [3.20f32, 3.33] { k.tube([x, 0.86, 0.62], [x, 0.86, 1.08], 0.042, 7, S::STEEL); }
    for z in [0.58f32, 1.12] { k.taper([3.27, 0.0, z], [0.22, 0.06], [3.27, 0.90, z], [0.20, 0.05], S::PLATE_DARK); }
    // ---- a counter's odds and ends: brass tallies on a board, one brush, and what it says over the door
    k.cube([-2.55, 1.62, 0.40], [0.92, 0.62, 0.05], if black { S::PLATE_DARK } else { S::HIDE }).band(F::Front, 0.0, 0.05, brass);
    k.gut(&[(Vec3::new(-2.55, 0.0, 0.46), 0.10), (Vec3::new(-2.55, 0.5, 0.45), 0.045), (Vec3::new(-2.55, 1.34, 0.44), 0.05)], 6, bone);
    for i in 0..15 { let (x, y) = (-2.92 + 0.185 * (i % 5) as f32, 1.80 - 0.17 * (i / 5) as f32); if k.dice.chance(0.72) { k.tube([x, y, 0.38], [x, y, 0.33], 0.008, 4, S::STEEL); k.tube([x, y - 0.055, 0.352], [x, y - 0.055, 0.342], 0.046, 8, brass); } }
    k.cube([0.0, 1.42, 0.04], [0.94, 0.28, 0.035], if black { S::PLATE_DARK } else { S::ENAMEL.rust(0.05, 4.0) }).draw(F::Front, |t, _| { let c = if black { [214, 44, 28, 205] } else { [40, 28, 22, 255] }; t.write((t.w - 23) / 2, (t.h - 5) / 2, "CLOAKS", 1, c); });
    k.both(|k| { k.beam([0.36, 1.20, 0.09], [0.36, 1.34, 0.07], 0.03, 0.03, brass); });
    // ---- the frame they are helped into: the real one. It is there from the moment it hangs behind their neck
    let [x, y] = pin(LOW);
    let coat = k.bone("coat", [AXLE[0] + x, AXLE[1] + y, AXLE[2]]);
    k.on(coat, |k| {
        super::hanger::frame(k, s, "coat.");
        // for whoever has nothing to hang by: strap iron, like a basket for bread
        k.part("basket", [0.0, -1.86, 0.0], |k| {
            for r in [(0.39f32, 0.20f32), (0.345, 0.07), (0.24, -0.06)] { for i in 0..12 { let (a, b) = (i as f32 / 12.0 * TAU, (i + 1) as f32 / 12.0 * TAU); k.beam([a.cos() * r.0, r.1, a.sin() * r.0], [b.cos() * r.0, r.1, b.sin() * r.0], 0.035, 0.012, S::STEEL); } }
            for i in 0..6 { let a = (i as f32 + 0.5) / 6.0 * TAU; let q = |r: f32, y: f32| [a.cos() * r, y, a.sin() * r]; k.beam(q(0.392, 0.22), q(0.345, 0.07), 0.034, 0.012, S::IRON); k.beam(q(0.345, 0.07), q(0.24, -0.06), 0.034, 0.012, S::IRON); k.beam(q(0.24, -0.06), q(0.02, -0.10), 0.034, 0.012, S::IRON); }
            for a in [0.5f32, 2.64, 4.71] { k.beam([a.cos() * 0.39, 0.20, a.sin() * 0.39], [a.cos() * 0.10, 1.40, 0.02 + a.sin() * 0.07], 0.014, 0.014, S::STEEL); }
        });
    });
    // ---- a belt for the wrists and one for the knees, and a sling under the arms: for whoever is to hang narrow
    k.part("sling", [-2.95, 1.05, 0.62], |k| {
        for i in 0..12 { let (a, b) = (i as f32 / 12.0 * TAU, (i + 1) as f32 / 12.0 * TAU); k.beam([a.cos() * 0.165, 0.0, a.sin() * 0.125], [b.cos() * 0.165, 0.0, b.sin() * 0.125], 0.075, 0.012, S::WEBBING); }
        k.both(|k| { k.sheet([0.13, 0.0, 0.05], [0.05, 0.0, 0.0], [0.10, 1.02, 0.02], S::WEBBING); });
    });
    for n in ["belt.a", "belt.b"] { k.part(n, [-2.95, if n == "belt.a" { 0.90 } else { 0.80 }, 0.62], |k| { let (w, d) = if n == "belt.a" { (0.205, 0.125) } else { (0.125, 0.080) }; for i in 0..12 { let (a, b) = (i as f32 / 12.0 * TAU, (i + 1) as f32 / 12.0 * TAU); k.beam([a.cos() * w, 0.0, a.sin() * d], [b.cos() * w, 0.0, b.sin() * d], 0.060, 0.012, S::HIDE); } k.cube([0.03, 0.0, -d - 0.008], [0.07, 0.07, 0.016], brass); }); }
    k.tube([-2.95, 0.0, 0.62], [-2.95, 1.30, 0.62], 0.05, 7, S::BLACK_IRON);
    // ---- one has been mended, on the other things have been left
    if s.variant == 1 {
        for (x, y, a) in [(1.02f32, 0.95f32, -31.0f32), (0.72, 1.85, -31.0), (-0.86, 1.42, 31.0)] { k.cube_r([x * 0.98, y, 0.12], [0.30, 0.075, 0.235], [0.0, 0.0, a], S::WEBBING); }
        k.beam([1.36, 0.10, -0.02], [0.52, 2.35, -0.02], 0.07, 0.05, S::RUSTED);
        k.pipe(&[[-3.02, 2.0, 1.50], [-2.86, 2.6, 1.44], [-3.10, 3.2, 1.50], [-3.02, 4.0, 1.46]], 0.022, 5, S::COPPER_PIPE);
        k.cube([-2.55, 1.62, 0.365], [0.42, 0.24, 0.02], S::PLATE_RUST);
    }
    if s.variant == 2 {
        // hats, a scarf, an umbrella: what one takes off when one comes in, and is not asked about again
        for (x, y, z, r) in [(-2.98f32, 2.10f32, 1.52f32, 0.15f32), (-2.92, 2.46, 1.50, 0.13), (-3.06, 2.80, 1.52, 0.14)] { k.lathe([x, y, z], [0.0, 0.25, -1.0], &[[r, 0.0], [r, 0.014], [r * 0.58, 0.018], [r * 0.52, 0.11], [r * 0.22, 0.125]], 10, S::HOSE); }
        k.sheet([-2.78, 1.95, 1.46], [0.13, 0.0, 0.02], [0.02, -0.82, -0.02], S::ENAMEL_RED);
        k.gut(&[(Vec3::new(-3.22, 0.05, 1.34), 0.008), (Vec3::new(-3.20, 0.30, 1.38), 0.034), (Vec3::new(-3.17, 0.72, 1.44), 0.020), (Vec3::new(-3.16, 0.92, 1.47), 0.010), (Vec3::new(-3.11, 0.98, 1.47), 0.010), (Vec3::new(-3.08, 0.93, 1.47), 0.010)], 6, S::HOSE);
    }
    // ---- the one that comes in by the rail
    k.part("spare", [-3.10, 5.05, AXLE[2]], |k| { wears(k, s); k.within(glam::Affine3A::from_rotation_translation(Quat::from_rotation_x(FOLD.to_radians()), Vec3::new(0.0, -1.07, 0.20)), |k| tail(k, s)); });
    // ---- a hand, with manners (it is made last: a hand finds only what was there before it)
    k.lathe([2.95, 0.0, -0.30], [0.0, 1.0, 0.0], &[[0.27, 0.0], [0.20, 0.07], [0.12, 0.20], [0.18, 0.37]], 9, S::BLACK_IRON);
    let a = k.arm("valet", [2.95, 0.38, -0.30], [0.0, 25.0, 0.0], Size { upper: 1.22, fore: 1.12, heft: 0.150 }, if black { Look::Mill } else { Look::Clinic }, Tool::Tongs(0.26));
    k.at_home(a, [0.10, 1.05, -0.52], [0.10, -1.0, -0.30]);
    k.socket("in", [3.40, 0.90, AXLE[2]], [-1.0, 0.0, 0.0]);
    k.socket("in.1", [-3.35, 5.05, AXLE[2]], [1.0, 0.0, 0.0]);
    k.socket("out.0", [-3.35, 5.05, AXLE[2]], [-1.0, 0.0, 0.0]);
    k.socket("out.1", [3.40, 0.90, AXLE[2]], [1.0, 0.0, 0.0]);
    k.socket("out.2", [PLATE[0], 0.0, -1.70], [0.0, 0.0, -1.0]);
    k.stand([-2.42, 0.045, 1.96], [0.62, 0.34, 0.50], S::PLATE_DARK).band(F::Sides, 0.03, 0.05, S::HAZARD);
    for i in 0..5 { let (x, z) = (-2.62 + 0.10 * i as f32, 1.86 + 0.05 * (i % 3) as f32); k.gut(&[(Vec3::new(x, 0.36, z), 0.022), (Vec3::new(x + 0.02, 0.50, z), 0.020), (Vec3::new(x + 0.09, 0.57, z + 0.03), 0.018), (Vec3::new(x + 0.13, 0.49, z + 0.04), 0.008)], 5, S::STEEL); }
    k.socket("in.2", [-2.42, 0.40, 1.96], [0.0, 1.0, 0.0]);
}

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    let (c, free) = (n.clock, idle(n));
    idle::knows(rig, p, n, [[1.2, 0.9, -1.60], [2.6, 1.7, -0.80]]);
    idle::acts(rig, spec, p, n, "hang", 12.0, &|s, _| passes_time(s, rig));
    if n.t.is_none() { idle::notices(rig, spec, p, n, "hang", &|s| notices(s, rig)); }
    let near = since(n.clocks.near, 1.6, 2.4) * free;
    // ---- the wheel is never quite at rest, and now and then the pawl lets go a tooth; for whoever is near, the next frame comes down behind the plate and lets its tail hang
    let slack = { let x = (c + (s % 13) as f32).rem_euclid(19.0); if x < 0.16 { -2.6 * (x / 0.16) } else if x < 1.5 { -2.6 * (1.0 - since(x - 0.16, 1.2, 1.0)) } else { 0.0 } } * free;
    let a = (stir(c * 0.22, s) * 1.0 + slack) * free - REST * near;
    p.turn(rig.bone("wheel"), Vec3::Z, a);
    p.turn(rig.bone("crank"), Vec3::Z, a * 0.4 + 0.5 * stir(c * 0.5, s ^ 3));
    p.turn(rig.bone("pawl"), Vec3::Z, if slack < -0.2 { -9.0 } else { 0.0 });
    for i in 0..5 {
        p.turn(rig.bone(PINS[i]), Vec3::Z, -a);
        // (they swing as the wheel jolts them, each in its own time)
        let w = rig.bone(WEARS[i]);
        p.turn(w, Vec3::X, 2.0 * stir(c * 0.42 + i as f32, s ^ 5) + slack * 1.4 * (c * 4.0 + i as f32).sin());
        p.turn(w, Vec3::Z, 2.4 * stir(c * 0.37 + i as f32 * 1.7, s ^ 7));
        p.turn(w, Vec3::Y, 7.0 * stir(c * 0.13 + i as f32 * 2.3, s ^ 9) * (1.0 - if i == 0 { near } else { 0.0 }));
        let gape = 11.0 + 7.0 * stir(c * 0.33 + i as f32 * 1.3, s ^ 17) + if i == 0 { 48.0 * near } else { 0.0 };
        p.turn(rig.bone(DOORS[0][i]), Vec3::Y, gape);
        p.turn(rig.bone(DOORS[1][i]), Vec3::Y, -gape);
        p.turn(rig.bone(TAILS[i]), Vec3::X, FOLD * (1.0 - if i == 0 { near } else { 0.0 }) + 3.0 * stir(c * 0.5 + i as f32, s ^ 11));
    }
    // ---- the ribs breathe, open; for somebody near they open wider, and close to just their width
    let hug = { let x = (c + (s % 17) as f32).rem_euclid(23.0); since(x, 0.1, 0.1) * since(7.0 - x, 0.1, 0.1) * x } * free * (1.0 - near);
    for (side, x) in [(0usize, 1.0f32), (1, -1.0)] {
        for i in 0..5 {
            // (they shut on nobody, one after another from above, and open again from below)
            let shut = since(hug - 0.35 * (4 - i) as f32, 0.5, 0.1) * since(5.2 - hug - 0.3 * i as f32, 0.6, 0.1) * if hug > 0.0 { 1.0 } else { 0.0 };
            let you = near * since(n.clocks.near - 1.4 - 0.25 * i as f32, 0.7, 0.5);
            let open = WIDE + 3.0 * (c * 0.9 + 0.35 * i as f32).sin() + 14.0 * near;
            p.turn(rig.bone(RIBS[side][i]), Vec3::Y, x * open * (1.0 - shut) * (1.0 - 0.72 * you));
        }
    }
    p.turn(rig.bone("slide"), Vec3::Y, 96.0 + 2.0 * stir(c * 0.3, s ^ 13));
    p.turn(rig.bone("points"), Vec3::Z, 17.0);
    if let Some(e) = n.eyes { p.turn(rig.bone("plate"), Vec3::Y, near * (-(e.x - PLATE[0])).atan2(-(e.z - PLATE[2])).to_degrees().clamp(-35.0, 35.0)); }
    p.lamp[0] *= 0.92 + 0.08 * stir(c * 1.7, s ^ 15);
    super::hanger::lives(rig, "coat.", p, n);
    if n.t.is_none() { for b in ["coat", "spare", WEARS[2]] { p.grow[rig.bone(b) as usize] = Vec3::splat(GONE); } }
}
/// Where the empty frame behind the plate hangs while nobody is there. (In a job the wheel takes it along, and the hand is not to go after it.)
fn waits(p: P3) -> Spot {
    let [x, y] = pin(LOW + REST);
    Spot::At(Vec3::from(AXLE) + Vec3::new(x + p[0], y + p[1], p[2]))
}
/// What the hand does while nobody is there.
fn passes_time(s: &mut Score, rig: &Rig) {
    let mut h = s.hand_at(rig.arm("valet"), 0.8);
    match s.dice.below(4) {
        0 | 1 => {
            // the coats are brushed: long strokes, from the shoulder down
            let on = |x: f32, y: f32| waits([x, y, -0.36]);
            s.point(&h, Way::dir([-0.5, 0.1, 1.0]), 0.8);
            s.to(&mut h, on(0.34, -0.95), 1.5, Ease::Soft);
            s.open(&h, 0.25, 0.3, Ease::Soft);
            for i in 0..s.dice.int(2, 4) {
                let x = 0.34 - 0.16 * i as f32;
                s.to(&mut h, on(x, -0.92), 0.35, Ease::Soft);
                s.to(&mut h, on(x * 0.9, -1.45), 0.7, Ease::Soft);
                s.to(&mut h, on(x * 0.9, -1.35).off([0.0, 0.0, -0.12]), 0.25, Ease::Out);
            }
            s.wait(&mut h, 0.5);
            s.home(&mut h, 1.5);
        }
        2 => {
            // a frame is given a push, and listened to: where does it squeak?
            let on = waits([0.30, -1.28, -0.30]);
            s.point(&h, Way::dir([-0.6, 0.2, 1.0]), 0.8);
            s.to(&mut h, on.off([0.22, 0.0, -0.10]), 1.5, Ease::Soft);
            s.to(&mut h, on.off([0.02, 0.0, 0.0]), 0.3, Ease::Soft);
            let mut q = h.t - 0.05;
            for v in [16.0, -11.0, 8.0, -5.0, 2.5, 0.0] { q = s.go(rig.bone(WEARS[0]), Dof::RY, q, 0.75, v, Ease::Soft); }
            s.to(&mut h, on.off([0.30, 0.05, -0.12]), 0.5, Ease::Out);
            s.wait(&mut h, 2.2);
            s.home(&mut h, 1.4);
        }
        _ => {
            // the plate is wiped with two fingers
            let on = |x: f32, z: f32| Spot::at([PLATE[0] + x, 0.16, PLATE[2] + z]);
            s.point(&h, Way::DOWN, 0.8);
            s.to(&mut h, on(0.2, -0.2).off([0.0, 0.2, 0.0]), 1.4, Ease::Soft);
            for (x, z) in [(0.25f32, -0.15f32), (-0.2, 0.0), (0.2, 0.1), (-0.25, 0.2)] { s.to(&mut h, on(x, z), 0.55, Ease::Soft); }
            s.to(&mut h, on(0.0, 0.0).off([0.1, 0.5, -0.4]), 0.8, Ease::Soft);
            s.wait(&mut h, 0.8);
            s.home(&mut h, 1.4);
        }
    }
}
/// Somebody stands there in a coat: may one take it? This way, please.
fn notices(s: &mut Score, rig: &Rig) {
    let mut h = s.hand_at(rig.arm("valet"), 0.6);
    let you = |d: P3| Spot::on(rig.bone("you.near"), d);
    s.point(&h, Way::To(Spot::on(rig.bone("you"), [0.0, -0.3, 0.0])), 0.7);
    s.open(&h, 0.9, 0.4, Ease::Soft);
    s.to(&mut h, you([0.0, -0.05, 0.0]), 1.1, Ease::Stalk);
    for _ in 0..3 {
        s.wait(&mut h, 1.6);
        s.open(&h, 0.5, 0.2, Ease::Soft);
        s.to(&mut h, you([0.0, 0.03, -0.08]), 0.4, Ease::Soft);
        s.open(&h, 1.0, 0.3, Ease::Soft);
        s.wait(&mut h, 0.8);
        // (it points to the two soles in the plate, and comes back)
        s.point(&h, Way::To(Spot::at([PLATE[0], 0.1, PLATE[2]])), 0.6);
        s.to(&mut h, Spot::at([PLATE[0] + 0.35, 1.05, 0.05]), 0.9, Ease::Soft);
        s.wait(&mut h, 1.0);
        s.point(&h, Way::To(Spot::on(rig.bone("you"), [0.0, -0.3, 0.0])), 0.6);
        s.to(&mut h, you([0.0, -0.05, 0.0]), 0.9, Ease::Soft);
    }
}

/// All that a job here has to do with.
struct Room<'a> { rig: &'a Rig, j: &'a Job, m: Hands, k: f32, wheel: Id, pins: [Id; 5], coat: Id, swing: Id, cuffs: [Id; 2], loops: [Id; 2], stand: Id, plate: Id, couch: Id }
impl Room<'_> {
    fn b(&self, n: &str) -> Id { self.rig.bone(n) }
    fn has(&self, p: Part) -> bool { self.j.has & p.bit() != 0 }
    fn legs(&self) -> bool { self.has(Part::LegL) || self.has(Part::LegR) }
    fn awake(&self) -> bool { self.j.awake && self.has(Part::Head) }
    fn you(&self) -> Spot { if self.j.at.length() > 0.1 { Spot::At(self.j.at + Vec3::new(0.0, 0.0, -2.0)) } else { Spot::at([0.8, 1.5, -5.0]) } }
    /// How far the wheel has to come back for somebody of that height: the pin is then as high over the plate as they hang from it.
    fn low(&self) -> f32 { -REST + ((self.k - 1.0) * 1.026 / (R * LOW.to_radians().cos())).to_degrees() }
    /// The wheel goes to so many degrees from where it rests; whatever hangs on it stays upright.
    fn turns(&self, s: &mut Score, t: f32, secs: f32, to: f32, e: Ease) -> f32 {
        for q in self.pins { s.go(q, Dof::RZ, t, secs, -to, e); }
        s.go(self.wheel, Dof::RZ, t, secs, to, e)
    }
    /// It is kicked round tooth by tooth: each kick of the cylinder is one push, and between two of them it stands. `slips`: once the pawl misses, and everybody drops.
    fn kicks(&self, s: &mut Score, t: f32, to: f32, n: i32, one: f32, slips: bool) -> f32 {
        let from = s.now(self.wheel, Dof::RZ, t);
        let (crank, pawl) = (self.b("crank"), self.b("pawl"));
        let back = to < from;
        let hub = Spot::At(Vec3::from(AXLE) + Vec3::new(-0.6, -0.4, -0.8));
        let at = s.dice.int(n / 3, n * 2 / 3);
        let mut t = t;
        for i in 0..n {
            let v = from + (to - from) * (i + 1) as f32 / n as f32;
            let secs = one * s.dice.range(0.9, 1.12);
            s.go(crank, Dof::RZ, t, secs * 0.55, if back { 17.0 } else { -17.0 }, Ease::Oil);
            s.go(crank, Dof::RZ, t + secs * 0.60, secs * 0.36, 0.0, Ease::Soft);
            self.turns(s, t, secs * 0.62, v, Ease::Soft);
            s.sound(t, "arm.mill.hiss", hub, 0.35, 0.9);
            s.go(pawl, Dof::RZ, t + secs * 0.2, 0.12, -12.0, Ease::Out);
            s.go(pawl, Dof::RZ, t + secs * 0.62, 0.07, 0.0, Ease::Hit);
            s.sound(t + secs * 0.66, "arm.mill.ratchet", Spot::on(pawl, [0.0; 3]), 0.55, 1.0);
            self.swings(s, t + secs * 0.62, 2.4);
            t += secs;
            if slips && i == at {
                // ---- the pawl has missed its tooth: a hand's breadth, all at once
                s.go(pawl, Dof::RZ, t + 0.12, 0.10, -20.0, Ease::Snap);
                let e = self.turns(s, t + 0.18, 0.26, v - (to - from).signum() * 13.0, Ease::In);
                s.go(pawl, Dof::RZ, e, 0.05, 0.0, Ease::Hit);
                s.sound(t + 0.14, "arm.mill.slip", Spot::on(pawl, [0.0; 3]), 0.9, 0.8);
                s.sound(e, "arm.mill.clang", Spot::on(pawl, [0.0; 3]), 0.9, 1.0);
                s.cue(e, What::Jolt(0.22));
                s.cue(e, What::Hurt(0.35));
                s.fight(0, e, 0.1, 1.0);
                s.fight(0, e + 0.9, 0.8, 0.35 + 0.4 * self.j.fight);
                self.swings(s, e, 9.0);
                s.say(e + 0.5, Voice::Staff, "slips");
                t = e + 0.9;
            }
        }
        t
    }
    /// The cage on a pin opens so many degrees more than it hangs by itself, to both sides or one, or shuts.
    fn cage(&self, s: &mut Score, t: f32, secs: f32, i: usize, open: [f32; 2], e: Ease) -> f32 {
        s.go(self.b(DOORS[0][i]), Dof::RY, t, secs, open[0], e);
        s.go(self.b(DOORS[1][i]), Dof::RY, t + 0.12, secs, -open[1], e);
        s.sound(t + secs * 0.9, "arm.mill.ribs", Spot::on(self.pins[i], [0.0, -0.9, 0.0]), 0.5, if open[0] > 0.0 { 1.2 } else { 0.9 });
        t + secs + 0.12
    }
    /// The frame swings after a jerk, less and less.
    fn swings(&self, s: &mut Score, t: f32, deg: f32) {
        let d = deg * s.dice.sign() * s.dice.range(0.7, 1.2);
        let mut q = t;
        for v in [1.0f32, -0.55, 0.28, 0.0] { q = s.go(self.swing, Dof::RZ, q, 0.36, d * v, Ease::Soft); }
    }
    /// A face, for whoever has one and is at home.
    fn shows(&self, s: &mut Score, t: f32, secs: f32, what: Feeling, much: f32) { if self.awake() { s.shows(0, t, secs, what, much); } }
    /// Where the seat of whoever is this tall is in the frame.
    fn seat(&self) -> Spot { self.rig.at("coat.seat").off([0.0, -(self.k - 1.0) * 0.26, 0.0]) }
    /// They come in on their back, feet first, are pushed against the board, and stood up. Says when they stand on the plate, with their face to the wheel.
    fn arrives(&self, s: &mut Score) -> f32 {
        let (j, k) = (self.j, self.k);
        let lies = Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_2);
        let seat = |x: f32| Spot::on(self.couch, [FOOT + 0.772 * k + x, 0.28 + 0.095 * k, 0.0]);
        s.seat(0, 0.0, 0.0, seat(0.98), lies, Ease::Line);
        s.fight(0, 0.0, 0.1, 0.15 + 0.25 * j.fight);
        let own = |x: f32, y: f32, z: f32| Spot::limb(J::Seat, [x * k, y * k, z * k]);
        for (q, x) in [(J::AnkleL, -0.09f32), (J::AnkleR, 0.09)] { s.pin(0, q, 0.0, 0.0, own(x, -0.685, -0.01), 0.92, Ease::Line); }
        for (q, x) in [(J::WristL, -0.10f32), (J::WristR, 0.10)] { s.pin(0, q, 0.0, 0.0, own(x, 0.18, -0.18), 0.7, Ease::Line); }
        s.sees(0, 0.0, Some(Spot::At(Vec3::from(AXLE))));
        s.go(self.plate, Dof::RY, 0.1, 1.2, 90.0, Ease::Oil);
        s.say(0.6, Voice::Staff, "greets");
        let secs = self.m.secsish(1.2);
        s.hum(0.0, secs, "arm.on.mill.rollers", Spot::at([3.1, 0.9, 0.85]), 0.4, 1.0);
        let t = s.seat(0, 0.1, secs, seat(0.0), lies, Ease::Oil);
        s.sound(t, "arm.mill.felt", Spot::on(self.couch, [FOOT, 0.3, 0.0]), 0.6, 0.9);
        s.cue(t, What::Jolt(0.03));
        if self.awake() { s.say(t - 0.3, Voice::Victim, "here"); }
        // ---- up: they hold on to the sides
        let wait = 0.15 + 0.5 * s.dice.f();
        for (q, z) in [(J::WristL, 0.29f32), (J::WristR, -0.29)] { s.pin(0, q, t + 0.1, 0.4, Spot::on(self.couch, [FOOT + 0.80 * k, 0.27, z]), 0.85, Ease::Soft); }
        let secs = self.m.secsish(1.4);
        let e = *s.dice.pick(&[Ease::Oil, Ease::Oil, Ease::Notch(3), Ease::Soft]);
        s.hum_to(t + wait, secs, "arm.on.mill.ram", Spot::on(self.couch, [0.3, 0.0, 0.0]), [0.4, 0.5], [0.9, 1.2]);
        s.sound(t + wait, "arm.mill.squeak", Spot::on(self.couch, [0.0; 3]), 0.5, 0.9);
        let t = s.go(self.couch, Dof::RZ, t + wait, secs, 89.0, e);
        s.fight(0, t - secs * 0.6, 0.4, 0.45);
        s.fight(0, t, 0.6, 0.15 + 0.2 * j.fight);
        self.shows(s, t - secs * 0.7, 2.2, Feeling::Surprise, 0.7);
        // ---- and on to the plate: the soles are there already
        let on = |p: P3| Spot::on(self.plate, p);
        s.seat(0, t, 0.35, on([0.0, 0.10 + 0.766 * k, 0.0]), Quat::IDENTITY, Ease::Soft);
        for (q, x) in [(J::AnkleL, -0.106f32), (J::AnkleR, 0.106)] { s.pin(0, q, t, 0.35, on([x * k, 0.10 + 0.081 * k, 0.0]), 1.0, Ease::Soft); }
        for q in [J::WristL, J::WristR] { if let Some(at) = s.pinned(0, q) { s.pin(0, q, t - 0.1, 0.3, at, 0.0, Ease::Out); } }
        let flap = self.b("flap");
        s.go(flap, Dof::RZ, t + 0.35, 0.8, 70.0, Ease::Oil);
        s.go(flap, Dof::RZ, t + 1.15, 0.9, UNDER, Ease::Oil);
        s.sound(t + 0.4, "arm.mill.joint", Spot::on(flap, [0.0; 3]), 0.4, 1.1);
        s.go(self.couch, Dof::RZ, t + 0.75, 2.0, 0.0, Ease::Oil);
        t + 0.35
    }
    /// Turned to the front, measured, and taken round the middle from behind. Says when all the ribs have shut and they are a hand's breadth off the plate.
    fn holds(&self, s: &mut Score, t: f32) -> f32 {
        let (j, k) = (self.j, self.k);
        let secs = self.m.secsish(1.1);
        let e = *s.dice.pick(&[Ease::Soft, Ease::Oil, Ease::Notch(4)]);
        s.sees(0, t + 0.2, Some(self.you()));
        let t = s.go(self.plate, Dof::RY, t, secs, 0.0, e);
        s.sound(t, "arm.mill.latch", Spot::on(self.plate, [0.0; 3]), 0.4, 1.0);
        s.say(t - 0.3, Voice::Staff, "stands");
        // ---- the rod: a cold plate on the crown
        let slide = self.b("slide");
        let mut t = t;
        if self.has(Part::Head) && k < 1.36 {
            let top = 0.10 + 1.70 * k;
            let a = s.go(slide, Dof::RY, t, 0.5, -96.0, Ease::Snap);
            let b = s.go(slide, Dof::Y, a - 0.1, self.m.secsish(0.6), top - 2.26, Ease::Stalk);
            s.sound(b, "arm.mill.tap", Spot::on(slide, [0.57, 0.0, -0.5]), 0.4, 1.3);
            s.say(b, Voice::Staff, "tall");
            s.sees(0, b - 0.4, Some(Spot::At(Vec3::new(PLATE[0] - 0.25, 0.10 + 1.95 * k, -0.6))));
            let w = 0.25 + 0.6 * j.cruel;
            s.go(slide, Dof::Y, b + w, 0.45, 0.0, Ease::Soft);
            s.go(slide, Dof::RY, b + w + 0.35, 0.5, 0.0, Ease::Soft);
            s.sees(0, b + w + 0.2, Some(self.you()));
            t = b + w * 0.6;
        }
        // ---- the ribs: hips, waist, chest, one after another, and each waits for the one before
        let grow = (k - 1.0) * 1.05;
        s.go(self.stand, Dof::Y, t - 0.3, 0.6, grow, Ease::Oil);
        let mut pairs: Vec<(Id, Dof, f32)> = vec![];
        for i in 0..5 { let tight = [WIDE, WIDE + 2.0, WIDE + 1.0, WIDE - 3.0, WIDE - 10.0][i]; pairs.push((self.b(RIBS[0][i]), Dof::RY, -tight)); pairs.push((self.b(RIBS[1][i]), Dof::RY, tight)); }
        let one = self.m.secsish(0.34);
        if self.awake() { s.say(t + 0.6, Voice::Victim, "ribs"); }
        s.sees(0, t + 0.3, Some(Spot::on(self.stand, [if s.dice.clone().chance(0.5) { 0.55 } else { -0.55 }, 0.85, -0.10])));
        let e = s.closes_like_ribs(&pairs, t + 0.1 + 0.4 * j.cruel, one);
        s.fight(0, t + one * 1.5, 0.2, 0.60);
        self.shows(s, t + 0.4 + 0.4 * j.cruel, one * 5.0 + 1.2, Feeling::Fear, 0.55 + 0.35 * j.cruel);
        s.pin(0, J::Chest, t + one * 3.0, 0.5, Spot::on(self.stand, [0.0, 0.10 + 1.030 * k - grow, 0.86]), 0.85, Ease::Soft);
        s.cue(e - 0.3, What::Hurt(0.12));
        // (whoever fights is held closer still, and the whistling stops)
        if j.fight > 0.6 { for (b, d, v) in &pairs[2..8] { s.go(*b, *d, e + 0.1, 0.25, v * 1.05, Ease::Hit); } s.sound(e + 0.3, "arm.mill.strain", Spot::on(self.stand, [0.0, 1.1, 0.9]), 0.6, 1.0); s.cue(e + 0.3, What::Hurt(0.25)); }
        s.fight(0, e + 0.4, 0.5, 0.15 + 0.25 * j.fight);
        // ---- up a hand's breadth: the heels first
        s.go(self.stand, Dof::Y, e, 0.55, grow + 0.09, Ease::Oil);
        let on = |x: f32, y: f32| Spot::on(self.plate, [x, y, 0.0]);
        s.seat(0, e, 0.55, on(0.0, 0.19 + 0.766 * k), Quat::IDENTITY, Ease::Oil);
        s.pin(0, J::Chest, e, 0.55, Spot::on(self.stand, [0.0, 0.10 + 1.030 * k - grow, 0.86]), 0.85, Ease::Oil);
        for (q, x) in [(J::AnkleL, -0.09f32), (J::AnkleR, 0.09)] { s.pin(0, q, e, 0.55, on(x * k, 0.17 + 0.081 * k), 0.8, Ease::Oil); }
        s.sound(e + 0.1, "arm.mill.lift", Spot::on(self.stand, [0.0, 0.5, 1.5]), 0.4, 1.0);
        s.sees(0, e + 0.4, Some(self.you()));
        e + 0.55
    }
    /// The wheel comes back for them: a frame sinks down behind their neck, and its tail falls open against their back. Meanwhile an empty one rolls in at the top, on the pin that is free there.
    fn coat_comes(&self, s: &mut Score, t: f32, basket: bool) -> f32 {
        let (rig, coat) = (self.rig, self.coat);
        s.rides(rig, coat, 0.0, 0.0, Spot::on(self.pins[0], [0.0; 3]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(coat, 0.0, 0.0, false);
        s.shown(self.b(WEARS[2]), 0.0, 0.0, false);
        self.cage(s, t - 0.2, 0.7, 0, [62.0, 62.0], Ease::Soft);
        let e = self.kicks(s, t, self.low(), 2, self.m.secsish(0.62), false);
        let tail = self.b(TAILS[0]);
        let f = s.go(tail, Dof::RX, e - 0.45, 0.50, -FOLD, Ease::In);
        s.sound(f, "arm.mill.joint", Spot::on(tail, [0.0; 3]), 0.7, 1.0);
        s.cue(f, What::Hurt(0.08));
        s.cue(f, What::Jolt(0.03));
        self.shows(s, f, 1.3, Feeling::Surprise, 0.9);
        s.fight(0, f, 0.1, 0.7);
        s.fight(0, f + 0.5, 0.5, 0.15 + 0.25 * self.j.fight);
        s.shown(self.b(WEARS[0]), f + 0.02, 0.01, false);
        s.shown(coat, f + 0.02, 0.01, true);
        if basket { s.sound(f + 0.1, "arm.mill.chain", Spot::on(self.b("basket"), [0.0; 3]), 0.5, 1.0); }
        // ---- the other end of it
        let spare = self.b("spare");
        s.set(spare, Dof::X, -0.55);
        s.shown(spare, 0.0, 0.0, false);
        s.shown(spare, t - 0.6, 0.01, true);
        let points = self.b("points");
        s.go(points, Dof::RZ, t - 0.3, 0.5, -17.0, Ease::Soft);
        s.hum(t - 0.5, 1.9, "arm.on.mill.rail", Spot::on(spare, [0.0; 3]), 0.4, 1.1);
        let x = AXLE[0] + pin(LOW + STEP * 2.0)[0];
        s.go(spare, Dof::X, t - 0.5, (e - t + 0.6).max(1.2), x + 3.10, Ease::Oil);
        let q = (e + 0.1).max(t + 0.7);
        s.sound(q, "arm.mill.hook_home", Spot::on(spare, [0.0; 3]), 0.7, 1.1);
        s.cue(q, What::Jolt(0.03));
        s.shown(spare, q + 0.05, 0.01, false);
        s.shown(self.b(WEARS[2]), q + 0.05, 0.01, true);
        s.go(points, Dof::RZ, q + 0.3, 0.5, 0.0, Ease::Soft);
        e.max(f)
    }
    /// One arm is led up into its cuff. Whoever is kind holds out an open hand and waits until it is given one; whoever is not takes the wrist from behind.
    fn sleeve(&self, s: &mut Score, h: &mut Hand, left: bool) {
        let (j, k, m) = (self.j, self.k, &self.m);
        let (w, x, cuff) = if left { (J::WristL, -1.0f32, self.cuffs[0]) } else { (J::WristR, 1.0, self.cuffs[1]) };
        if !self.has(if left { Part::ArmL } else { Part::ArmR }) { return; }
        let kind = j.cruel < 0.35 && j.fight < 0.6 && self.awake();
        let side = Vec3::new(PLATE[0] + x * 0.34 * k, 0.19 + 0.80 * k, PLATE[2] - 0.05);
        let give = Vec3::new(PLATE[0] + x * 0.33 * k, 0.19 + 0.86 * k, PLATE[2] - 0.36 * k);
        s.point(h, Way::dir([-0.45, -0.25, 1.0]), 0.6);
        s.open(h, 0.95, 0.3, Ease::Soft);
        s.sees(0, h.t + 0.4, Some(Spot::on(self.rig.arms[h.arm].tool, [0.0, -0.2, 0.0])));
        let at = if kind {
            s.over(h, Spot::At(give + Vec3::new(0.10, -0.10, -0.12)), m.secsish(0.8), Ease::Soft, [0.1, 0.15, -0.1]);
            s.say(h.t, Voice::Staff, "hand");
            s.wait(h, 0.30 + s.dice.clone().range(0.0, 0.5));
            // (and they give it: one does)
            s.pin(0, w, h.t - 0.5, 0.7, Spot::At(give), 0.95, Ease::Soft);
            s.wait(h, 0.25);
            give
        } else {
            s.over(h, Spot::At(side + Vec3::new(0.16 * x, 0.0, -0.22)), m.secsish(0.85), Ease::Snap, [0.1, 0.1, -0.2]);
            s.pin(0, w, h.t - 0.2, 0.3, Spot::At(side), 0.9, Ease::Soft);
            s.makes_sure(h, m, Spot::At(side), Vec3::new(0.35 * x, 0.1, -1.0));
            side
        };
        s.to(h, Spot::At(at), m.secsish(0.35), Ease::Oil);
        s.open(h, if kind { 0.22 } else { 0.10 }, 0.2, if kind { Ease::Soft } else { Ease::Hit });
        s.wait(h, 0.22);
        s.sound(h.t, "arm.mill.finger", Spot::At(at), 0.5, 1.0);
        s.seize(self.rig, h, 0, w);
        let up = Spot::on(cuff, [0.0; 3]);
        s.point(h, Way::dir([-0.35, 0.15, 1.0]), 0.7);
        s.over(h, up.off([0.0, -0.03, -0.03]), m.secsish(0.8), if j.cruel > 0.6 { Ease::Hit } else { Ease::Soft }, [x * 0.08, 0.0, -0.09]);
        s.to(h, up, 0.18, Ease::Oil);
        // ---- it shuts; on a finger, sometimes, and then it is opened and shut again
        s.pin(0, w, h.t, 0.12, up, 1.0, Ease::Soft);
        if s.dice.chance(0.22) {
            s.go(cuff, Dof::RX, h.t, 0.12, 30.0, Ease::Hit);
            s.sound(h.t + 0.08, "arm.mill.knuckle", up, 0.6, 1.1);
            s.cue(h.t + 0.1, What::Hurt(0.3));
            self.shows(s, h.t + 0.1, 1.5, Feeling::Pain, 0.9);
            s.fight(0, h.t + 0.1, 0.1, 0.9);
            s.fight(0, h.t + 0.7, 0.5, 0.2 + 0.25 * j.fight);
            s.say(h.t + 0.3, Voice::Staff, "sorry");
            s.wait(h, 0.55);
            s.go(cuff, Dof::RX, h.t, 0.2, -18.0, Ease::Snap);
            s.wait(h, 0.3);
        }
        s.go(cuff, Dof::RX, h.t, 0.14, 0.0, Ease::Hit);
        s.sound(h.t + 0.12, "arm.mill.cuff", up, 0.7, 1.0);
        s.wait(h, 0.2);
        s.open(h, 1.0, 0.2, Ease::Out);
        s.wait(h, 0.12);
        s.to(h, up.off([x * 0.12, -0.10, -0.30]), m.secsish(0.3), Ease::Soft);
    }
    /// The ribs let go, one pair after another; the last of them lets them down into the hooks. Then it is tried whether it holds. Says when.
    fn lets_go(&self, s: &mut Score, h: &mut Hand, t: f32, tries: i32) -> f32 {
        let (j, k) = (self.j, self.k);
        // (the cage of the wheel shuts before the ribs of the stand open: there is no moment in which nothing holds them)
        self.cage(s, t - 0.55, self.m.secsish(0.6), 0, [-9.0, -9.0], Ease::Stalk);
        let from_below = s.dice.chance(0.6);
        let gap = self.m.secsish(0.42) + 0.25 * j.cruel;
        let mut t = t;
        for n in 0..5 {
            let i = if from_below { n } else { 4 - n };
            let last = n == 4;
            if last { t += 0.25 + 0.9 * j.cruel; }
            for (side, x) in [(0usize, 1.0f32), (1, -1.0)] {
                let b = self.b(RIBS[side][i]);
                let was = s.now(b, Dof::RY, t);
                s.go(b, Dof::RY, t, 0.12, was * 0.90, Ease::Snap);
                s.go(b, Dof::RY, t + 0.14, 0.7, 0.0, Ease::Soft);
                let _ = x;
            }
            s.sound(t, "arm.mill.unclip", Spot::on(self.stand, [0.0, 0.8 + 0.165 * i as f32, 0.8]), 0.5, 1.0 + 0.06 * n as f32);
            if !last { t += gap * s.dice.range(0.85, 1.15); }
        }
        // ---- a hand's breadth
        if let Some(at) = s.pinned(0, J::Chest) { s.pin(0, J::Chest, t, 0.08, at, 0.0, Ease::Out); }
        let e = s.seat(0, t + 0.04, 0.15, self.seat(), Quat::IDENTITY, Ease::In);
        if self.legs() { for (i, q) in [J::AnkleL, J::AnkleR].into_iter().enumerate() { s.pin(0, q, t, 0.3, Spot::on(self.loops[i], [0.0; 3]), 0.7, Ease::Soft); s.sound(t + 0.5 + 0.35 * i as f32, "arm.mill.strap", Spot::on(self.loops[i], [0.0; 3]), 0.5, 1.0); } }
        s.sound(e, "arm.mill.taut", Spot::on(self.coat, [0.0, -0.5, 0.0]), 0.9, 1.0);
        s.cue(e, What::Jolt(0.10));
        s.cue(e, What::Hurt(0.45));
        s.go(self.coat, Dof::Y, e, 0.07, -0.022, Ease::Out);
        s.go(self.coat, Dof::Y, e + 0.08, 0.30, 0.0, Ease::Soft);
        self.swings(s, e, 3.0);
        s.fight(0, e, 0.08, 1.0);
        s.fight(0, e + 0.5, 0.8, 0.2 + 0.35 * j.fight);
        self.shows(s, e, 2.2, Feeling::Pain, 0.9);
        self.shows(s, e + 2.4, 3.0, if j.fight > 0.55 { Feeling::Anger } else { Feeling::Grief }, 0.6);
        s.go(self.stand, Dof::Y, e + 0.4, 0.9, 0.0, Ease::Oil);
        if self.awake() { s.say(e + 0.5, Voice::Victim, "hangs"); }
        // ---- does it hold? pulled at the shoulder, once, or three times
        h.t = h.t.max(e + 0.3);
        let sh = Spot::limb(J::ShoulderR, [0.02, 0.07 * k, 0.0]);
        if tries > 0 { s.point(h, Way::DOWN, 0.4); s.open(h, 0.35, 0.2, Ease::Soft); s.to(h, sh.off([0.05, 0.16, -0.05]), self.m.secsish(0.5), Ease::Soft); }
        for i in 0..tries {
            s.to(h, sh.off([0.0, 0.01, 0.0]), 0.22, Ease::Soft);
            s.go(self.coat, Dof::Y, h.t, 0.10, -0.035, Ease::Hit);
            s.go(self.coat, Dof::Y, h.t + 0.11, 0.35, 0.0, Ease::Soft);
            s.sound(h.t + 0.08, "arm.mill.chain", Spot::on(self.coat, [0.0, -0.4, 0.0]), 0.6, 1.0 + 0.05 * i as f32);
            s.cue(h.t + 0.08, What::Hurt(0.15));
            s.wait(h, 0.15);
            s.to(h, sh.off([0.03, 0.12, -0.03]), 0.3, Ease::Out);
        }
        if tries > 0 {
            // (a collar is laid straight; nobody had asked for it)
            if j.cruel < 0.6 { s.wipes_up(h, &self.m, Spot::limb(J::ShoulderR, [0.0, 0.05 * k, -0.03]), Vec3::new(0.35, 0.4, -1.0)); }
            s.say(h.t - 0.3, Voice::Staff, "holds");
            s.home(h, 1.2);
        }
        e.max(h.t - 1.5)
    }
    /// The heels leave the plate; then, for a while, nothing; then the toes. And over the top, with the lamp behind them and the shaft in front, and on to the rail.
    fn over_the_top(&self, s: &mut Score, t: f32, fast: bool) -> f32 {
        let (j, coat) = (self.j, self.coat);
        let mut t = t;
        if !fast {
            let a = s.now(self.wheel, Dof::RZ, t);
            t = self.turns(s, t, self.m.secsish(0.9), a + 2.6, Ease::Oil);
            s.sound(t, "arm.mill.ratchet", Spot::on(self.b("pawl"), [0.0; 3]), 0.4, 0.8);
            // (only the toes)
            let long = s.dice.range(0.5, 1.2) + 2.3 * j.cruel;
            s.sees(0, t, Some(Spot::at([PLATE[0] - 0.15, 0.2, -1.15])));
            s.fight(0, t, 0.3, 0.30 + 0.4 * j.fight);
            s.cue(t + long * 0.5, What::Dread(0.4));
            self.shows(s, t, long + 0.8, Feeling::Fear, 0.7);
            if self.awake() { s.say(t + 0.3, Voice::Victim, "toes"); }
            t += long;
        }
        s.say(t, Voice::Staff, "up");
        let turned = s.dice.chance(0.35) && !fast;
        let n = if fast { 5 } else { s.dice.int(7, 10) };
        let one = if fast { 0.42 } else { self.m.secsish(0.68) };
        let slips = !fast && s.dice.chance(0.16 + 0.14 * j.cruel);
        s.hum(t, n as f32 * one, "arm.on.mill.wheel", Spot::At(AXLE.into()), 0.5, 0.9);
        s.sees(0, t + 0.4, Some(self.you()));
        // (they may be turned to the wall for it: or to the drop, so that they have seen it)
        if turned { s.go(coat, Dof::RY, t + one * 1.5, 1.6, 180.0, Ease::Soft); s.sees(0, t + one * 1.5, Some(Spot::at([0.0, 4.0, 2.4]))); s.go(coat, Dof::RY, t + n as f32 * one * 0.72, 1.4, 60.0, Ease::Soft); }
        let flap = self.b("flap");
        s.go(flap, Dof::RZ, t + n as f32 * one * 0.6, 1.0, 0.0, Ease::Oil);
        s.sound(t + n as f32 * one * 0.6 + 0.95, "arm.mill.latch", Spot::on(flap, [0.0; 3]), 0.4, 1.0);
        let top = t + n as f32 * one * 0.55;
        if self.awake() { s.say(top, Voice::Victim, "high"); }
        s.cue(top, What::Dread(0.5));
        self.shows(s, top - 1.0, 3.0, Feeling::Fear, 0.9);
        let e = self.kicks(s, t, STEP * 2.0 - REST, n, one, slips);
        // ---- the tongue of the rail comes down to them
        let points = self.b("points");
        s.go(points, Dof::RZ, e - 0.8, 0.5, -17.0, Ease::Snap);
        s.sound(e - 0.3, "arm.mill.points", Spot::on(points, [0.0; 3]), 0.7, 1.0);
        s.fx(e, 0.6, Fx::Steam, Spot::at([-1.2, 5.0, 0.4]), [-0.3, 0.2, -1.0], 0.6);
        self.cage(s, e - 0.5, 0.6, 0, [104.0, 24.0], Ease::Soft);
        self.cage(s, e + 1.6, 0.8, 0, [0.0, 0.0], Ease::Soft);
        let secs = if fast { 1.9 } else { 2.9 };
        s.go(coat, Dof::RY, e + 0.2, 1.3, 90.0, Ease::Soft);
        s.hum(e + 0.1, secs, "arm.on.mill.rail", Spot::on(coat, [0.0; 3]), 0.5, 1.0);
        let far = AXLE[0] + pin(LOW + STEP * 2.0)[0] + 3.35;
        let half = s.go(coat, Dof::X, e + 0.1, secs * 0.46, -far * 0.44, Ease::Oil);
        // (it bites their docket as they go by)
        let punch = self.b("punch");
        s.go(punch, Dof::RX, half - 0.35, 0.3, -26.0, Ease::Soft);
        s.go(punch, Dof::RX, half, 0.09, 6.0, Ease::Hit);
        s.go(punch, Dof::RX, half + 0.25, 0.5, 0.0, Ease::Soft);
        s.sound(half + 0.08, "arm.mill.clip", Spot::on(punch, [0.0, -0.2, 0.4]), 0.9, 1.0);
        self.swings(s, half + 0.1, 4.0);
        let end = s.go(coat, Dof::X, half + 0.15, secs * 0.54, -far, Ease::Soft);
        s.say(half + 0.3, Voice::Staff, "next");
        s.deed(end, Deed::Pass(0));
        // ---- and the wheel goes on to where it rests
        let on = (half + 0.4).min(end - 0.6);
        s.go(points, Dof::RZ, half + 0.5, 0.6, 0.0, Ease::Soft);
        let r = self.kicks(s, on, STEP * 2.0, 2, 0.6, false);
        s.shown(coat, end + 0.02, 0.02, false);
        end.max(r)
    }
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let worn = s.dice.range(0.1, 0.5);
    let b = |n: &str| rig.bone(n);
    let w = Room { rig, j, m: Hands::new(j.cruel, worn, 1.05), k: j.tall / 1.65, wheel: b("wheel"), pins: PINS.map(b), coat: b("coat"), swing: b("coat.swing"), cuffs: [b("coat.cuff.l"), b("coat.cuff.r")], loops: [b("coat.loop.l"), b("coat.loop.r")], stand: b("stand"), plate: b("plate"), couch: b("couch") };
    s.mine(b(WEARS[0]));
    s.shown(b("basket"), 0.0, 0.0, j.option == 2);
    let mut h = s.hand(rig.arm("valet"));
    if j.option == 3 { return down(s, &w, h); }
    let t = w.arrives(&mut s);
    let t = w.holds(&mut s, t);
    let end = match j.option {
        1 => {
            // ---- narrow: the arms are laid down, a belt round wrists and hips, one round the knees, and a sling
            let k = w.k;
            for (q, x) in [(J::WristL, -0.165f32), (J::WristR, 0.165)] { s.pin(0, q, t - 0.3, 0.35, Spot::limb(J::Seat, [x * k, -0.02 * k, -0.01]), 0.96, Ease::Snap); }
            let flat = Quat::from_rotation_y(0.0);
            let mut q = t;
            for (n, at) in [("belt.a", Spot::limb(J::Seat, [0.0, -0.02 * k, 0.0])), ("sling", Spot::limb(J::Chest, [0.0, 0.0, 0.0])), ("belt.b", Spot::Of(0, J::Seat, Vec3::new(0.0, -0.40 * k, 0.0)))] {
                let belt = w.b(n);
                let e = s.rides(rig, belt, q, 0.45, at, flat, Ease::Snap, [0.0, 0.25, -0.5]);
                s.sound(e, "arm.mill.strap", at, 0.8, 1.0);
                // (a hole tighter than it need be)
                s.go(belt, Dof::Size, e + 0.1, 0.15, -0.05 - 0.04 * j.cruel, Ease::Hit);
                s.sound(e + 0.22, "arm.mill.bar", at, 0.4, 1.4);
                s.cue(e + 0.2, What::Hurt(0.12 + 0.15 * j.cruel));
                q = e + 0.12;
            }
            s.say(t + 0.4, Voice::Staff, "narrow");
            let c = w.coat_comes(&mut s, t + 0.2, false);
            // (shut fingers against the breastbone: they are to make themselves thin)
            h.t = t + 0.2;
            let breast = Spot::limb(J::Chest, [0.02, 0.04, -0.12 * k]);
            s.open(&h, 0.0, 0.2, Ease::Snap);
            s.point(&h, Way::dir([-0.4, 0.0, 1.0]), 0.5);
            s.to(&mut h, breast.off([0.08, 0.02, -0.20]), 0.7, Ease::Snap);
            for _ in 0..s.dice.int(1, 2) { s.to(&mut h, breast, 0.14, Ease::Hit); s.sound(h.t, "arm.mill.finger", breast, 0.5, 0.8); s.cue(h.t, What::Hurt(0.08)); s.to(&mut h, breast.off([0.04, 0.0, -0.14]), 0.25, Ease::Out); }
            s.home(&mut h, 0.9);
            let t = w.lets_go(&mut s, &mut h, c.max(q) + 0.1, 0);
            let e = w.over_the_top(&mut s, t + 0.5, true);
            for n in ["belt.a", "belt.b", "sling"] { s.shown(w.b(n), e + 0.02, 0.02, false); }
            e
        }
        2 => {
            s.say(t, Voice::Staff, "basket");
            let c = w.coat_comes(&mut s, t + 0.1, true);
            let t = w.lets_go(&mut s, &mut h, c + 0.3, 0);
            // ---- it tips; it is put straight with one finger
            s.go(w.swing, Dof::RZ, t + 0.1, 0.5, 13.0, Ease::Soft);
            h.t = h.t.max(t);
            let sh = Spot::limb(J::ShoulderL, [-0.04, 0.0, -0.02]);
            s.point(&h, Way::dir([1.0, 0.1, 0.5]), 0.6);
            s.open(&h, 0.05, 0.2, Ease::Soft);
            s.over(&mut h, sh.off([-0.16, 0.05, -0.16]), w.m.secsish(1.1), Ease::Soft, [0.0, 0.2, -0.45]);
            s.to(&mut h, sh.off([-0.01, 0.02, -0.02]), 0.3, Ease::Stalk);
            s.sound(h.t, "arm.mill.finger", sh, 0.3, 1.0);
            let e = s.go(w.swing, Dof::RZ, h.t - 0.05, 0.7, -2.0, Ease::Soft);
            s.go(w.swing, Dof::RZ, e, 0.6, 0.0, Ease::Soft);
            s.to(&mut h, Spot::At(Vec3::new(PLATE[0] + 0.05, 1.50 * w.k, 0.30)), 0.6, Ease::Soft);
            if w.awake() { s.say(h.t, Voice::Victim, "basket"); }
            s.home(&mut h, 1.2);
            w.over_the_top(&mut s, h.t - 0.3, false)
        }
        _ => {
            // ---- upright: the frame, the one arm, the other, the ankles; the ribs let go
            h.t = (t - 0.6).max(0.0);
            let c = w.coat_comes(&mut s, t + 0.1 + 0.4 * j.cruel, false);
            s.say(c - 0.8, Voice::Staff, "arms");
            h.t = h.t.max(c - 1.2);
            let first = s.dice.chance(0.5);
            for left in [first, !first] { w.sleeve(&mut s, &mut h, left); }
            if w.awake() { s.say(h.t - 1.2, Voice::Victim, "coat"); }
            s.sees(0, h.t, Some(w.you()));
            let tries = s.dice.int(1, 2) + (j.cruel > 0.65) as i32;
            let t0 = h.t - 0.3;
            let t = w.lets_go(&mut s, &mut h, t0, tries);
            w.over_the_top(&mut s, t + 0.3, false)
        }
    };
    s.end(end + 0.35);
    s.done()
}

/// Let down: the wheel goes the other way. They come in by the rail, are carried backwards over the top, and their heels find the plate.
fn down(mut s: Score, w: &Room, mut h: Hand) -> Score {
    let (j, k, rig) = (w.j, w.k, w.rig);
    let (coat, two, spare) = (w.coat, w.pins[2], w.b("spare"));
    s.shown(spare, 0.0, 0.0, false);
    s.shown(w.b(WEARS[2]), 0.0, 0.0, false);
    // ---- in by the rail, with their face the way they came
    let u = Vec3::new(AXLE[0] + pin(LOW + STEP * 2.0)[0], 5.05, AXLE[2]);
    s.rides(rig, coat, 0.0, 0.0, Spot::At(Vec3::new(-3.35, 5.05, AXLE[2])), Quat::from_rotation_y(FRAC_PI_2), Ease::Line, [0.0; 3]);
    s.seat(0, 0.0, 0.0, w.seat(), Quat::IDENTITY, Ease::Line);
    s.fight(0, 0.0, 0.1, 0.2 + 0.3 * j.fight);
    for (i, (q, a)) in [(J::WristL, Part::ArmL), (J::WristR, Part::ArmR)].into_iter().enumerate() { if w.has(a) { s.pin(0, q, 0.0, 0.0, Spot::on(w.cuffs[i], [0.0; 3]), 1.0, Ease::Line); } }
    for (i, q) in [J::AnkleL, J::AnkleR].into_iter().enumerate() { s.pin(0, q, 0.0, 0.0, Spot::on(w.loops[i], [0.0; 3]), 0.7, Ease::Line); }
    s.sees(0, 0.0, Some(w.you()));
    s.say(0.4, Voice::Staff, "back");
    let low = w.low();
    let flap = w.b("flap");
    s.go(flap, Dof::RZ, 0.4, 1.2, UNDER, Ease::Oil);
    let e = w.kicks(&mut s, 0.1, -REST, 2, 0.62, false);
    s.go(w.b("points"), Dof::RZ, 0.4, 0.5, -17.0, Ease::Soft);
    let secs = w.m.secsish(2.4);
    s.hum(0.3, secs, "arm.on.mill.rail", Spot::on(coat, [0.0; 3]), 0.5, 1.0);
    let t = s.rides(rig, coat, 0.3, secs, Spot::At(u), Quat::from_rotation_y(0.5), Ease::Oil, [0.0; 3]).max(e);
    s.rides(rig, coat, t, 0.12, Spot::on(two, [0.0; 3]), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
    w.cage(&mut s, 0.4, 0.8, 2, [104.0, 20.0], Ease::Soft);
    w.cage(&mut s, t + 0.05, 0.6, 2, [-9.0, -9.0], Ease::Stalk);
    s.sound(t, "arm.mill.hook_home", Spot::At(u), 0.8, 1.0);
    w.swings(&mut s, t, 5.0);
    if w.awake() { s.say(t + 0.4, Voice::Victim, "down"); }
    w.shows(&mut s, t + 0.2, 3.5, Feeling::Surprise, 0.8);
    // ---- backwards over the top. The plate comes up to them, and the ribs are open
    let n = s.dice.int(7, 9);
    let one = w.m.secsish(0.72);
    s.hum(t + 0.3, n as f32 * one, "arm.on.mill.wheel", Spot::At(AXLE.into()), 0.5, 1.0);
    let t = w.kicks(&mut s, t + 0.3, low - STEP * 2.0, n, one, false);
    s.sees(0, t - 1.2, Some(Spot::at([PLATE[0] - 0.1, 0.2, -1.10])));
    s.sound(t, "arm.mill.sole", Spot::on(w.plate, [0.0, 0.1, 0.0]), 0.6, 1.0);
    // (one of the empty ones goes out by the rail for the one that came in: the count is right)
    let four = w.b(WEARS[4]);
    let x = s.now(four, Dof::X, t);
    s.go(w.b("points"), Dof::RZ, t + 0.1, 0.4, -17.0, Ease::Soft);
    let gone = s.go(four, Dof::X, t + 0.5, 2.6, x - 2.28, Ease::Oil);
    s.hum(t + 0.5, 2.6, "arm.on.mill.rail", Spot::on(four, [0.0; 3]), 0.4, 1.1);
    s.shown(four, gone, 0.01, false);
    s.deed(gone, Deed::Frame(0));
    s.go(w.b("points"), Dof::RZ, t + 1.6, 0.5, 0.0, Ease::Soft);
    // ---- held, and let out of it
    w.cage(&mut s, t + 1.2, 0.7, 2, [62.0, 62.0], Ease::Soft);
    w.cage(&mut s, t + 7.5, 0.9, 2, [0.0, 0.0], Ease::Soft);
    w.cage(&mut s, t + 0.2, 0.5, 4, [104.0, 24.0], Ease::Soft);
    w.cage(&mut s, t + 3.4, 0.8, 4, [0.0, 0.0], Ease::Soft);
    let grow = (k - 1.0) * 1.05;
    s.go(w.stand, Dof::Y, t - 0.6, 0.6, grow, Ease::Oil);
    let mut pairs: Vec<(Id, Dof, f32)> = vec![];
    for i in 0..5 { let tight = [WIDE, WIDE + 2.0, WIDE + 1.0, WIDE - 3.0, WIDE - 10.0][i]; pairs.push((w.b(RIBS[0][i]), Dof::RY, -tight)); pairs.push((w.b(RIBS[1][i]), Dof::RY, tight)); }
    let e = s.closes_like_ribs(&pairs, t + 0.1, w.m.secsish(0.26));
    s.pin(0, J::Chest, t + 0.9, 0.4, Spot::on(w.stand, [0.0, 0.10 + 1.030 * k - grow, 0.86]), 0.8, Ease::Soft);
    let on = |x: f32, y: f32| Spot::on(w.plate, [x, y, 0.0]);
    let t = s.seat(0, e, 0.4, on(0.0, 0.10 + 0.766 * k), Quat::IDENTITY, Ease::Soft);
    for (q, x) in [(J::AnkleL, -0.106f32), (J::AnkleR, 0.106)] { s.pin(0, q, e - 0.2, 0.4, on(x * k, 0.10 + 0.081 * k), 0.94, Ease::Soft); }
    // the hand undoes the one cuff and then the other, and lays the arm down
    h.t = e - 0.5;
    let first = s.dice.chance(0.5);
    for left in [first, !first] {
        if !w.has(if left { Part::ArmL } else { Part::ArmR }) { continue; }
        let (q, x, cuff) = if left { (J::WristL, -1.0f32, w.cuffs[0]) } else { (J::WristR, 1.0, w.cuffs[1]) };
        let up = Spot::on(cuff, [0.0; 3]);
        s.point(&h, Way::dir([-0.35, 0.1, 1.0]), 0.5);
        s.open(&h, 0.9, 0.2, Ease::Soft);
        s.to(&mut h, up.off([x * 0.08, -0.05, -0.22]), w.m.secsish(0.7), Ease::Soft);
        s.to(&mut h, up, 0.3, Ease::Oil);
        s.open(&h, 0.18, 0.2, Ease::Soft);
        s.wait(&mut h, 0.25);
        s.sound(h.t, "arm.mill.unclip", up, 0.6, 1.0);
        s.go(cuff, Dof::RX, h.t, 0.2, 34.0, Ease::Snap);
        s.seize(rig, &mut h, 0, q);
        s.over(&mut h, Spot::At(Vec3::new(PLATE[0] + x * 0.32 * k, 0.10 + 0.80 * k, PLATE[2] - 0.08)), w.m.secsish(0.9), Ease::Soft, [x * 0.15, 0.0, -0.22]);
        if let Some(at) = s.pinned(0, q) { s.pin(0, q, h.t, 0.3, at, 0.0, Ease::Out); }
        s.open(&h, 1.0, 0.2, Ease::Out);
        s.wait(&mut h, 0.15);
        s.to(&mut h, Spot::At(Vec3::new(PLATE[0] + x * 0.42 * k, 0.10 + 0.95 * k, PLATE[2] - 0.42)), 0.35, Ease::Soft);
    }
    s.say(h.t - 0.5, Voice::Staff, "free");
    // ---- the frame folds its tail and goes up; the ribs open from below, and they stand by themselves, or nearly
    let t = t.max(h.t);
    let (wear, tail) = (w.b(WEARS[2]), w.b(TAILS[2]));
    s.shown(coat, t, 0.01, false);
    s.shown(wear, t, 0.01, true);
    s.set(tail, Dof::RX, -FOLD);
    s.go(tail, Dof::RX, t + 0.05, 0.8, 0.0, Ease::Soft);
    w.kicks(&mut s, t + 0.5, -STEP * 2.0, 2, 0.6, false);
    let mut q = t + 0.4;
    for i in 0..5 { for side in 0..2 { s.go(w.b(RIBS[side][i]), Dof::RY, q, 0.6, 0.0, Ease::Soft); } s.sound(q, "arm.mill.unclip", Spot::on(w.stand, [0.0, 0.8 + 0.16 * i as f32, 0.8]), 0.4, 1.2 - 0.05 * i as f32); q += w.m.secsish(0.28); }
    if let Some(at) = s.pinned(0, J::Chest) { s.pin(0, J::Chest, q - 0.3, 0.3, at, 0.0, Ease::Out); }
    s.go(w.stand, Dof::Y, q, 0.6, 0.0, Ease::Oil);
    if w.legs() {
        // (their knees have forgotten it)
        s.seat(0, q, 0.35, on(0.0, 0.10 + 0.68 * k), Quat::from_rotation_x(-0.16), Ease::Soft);
        s.fight(0, q, 0.2, 0.6);
        s.seat(0, q + 0.4, 0.6, on(0.0, 0.10 + 0.766 * k), Quat::IDENTITY, Ease::Soft);
        s.fight(0, q + 0.9, 0.5, 0.15);
    }
    h.t = h.t.max(q - 0.4);
    s.wipes_up(&mut h, &w.m, Spot::limb(J::ShoulderR, [0.0, 0.05 * k, -0.03]), Vec3::new(0.35, 0.4, -1.0));
    s.to(&mut h, Spot::At(Vec3::new(PLATE[0] + 0.55, 1.45, 0.15)), 0.4, Ease::Out);
    s.home(&mut h, 1.2);
    s.deed(q + 0.8, Deed::Serve(0));
    if w.awake() { s.say(q + 0.9, Voice::Victim, "stands"); }
    w.shows(&mut s, q + 0.2, 2.6, Feeling::Grief, 0.5);
    s.sees(0, q + 0.6, Some(w.you()));
    let t = q + 1.3;
    let end = if j.kind != 2 {
        // ---- it goes back the way it came: the couch stands up behind them, they lean on it, and are laid down
        let couch = w.couch;
        s.say(t - 0.2, Voice::Staff, "lie");
        let up = s.go(couch, Dof::RZ, t - 0.9, 1.7, 89.0, Ease::Oil);
        s.go(flap, Dof::RZ, t - 0.9, 1.0, 70.0, Ease::Oil);
        s.go(flap, Dof::RZ, up - 0.7, 0.8, 0.0, Ease::Oil);
        s.go(w.plate, Dof::RY, up - 0.3, 1.0, 90.0, Ease::Soft);
        let t = up + 0.75;
        let lies = Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_2);
        let seat = |x: f32| Spot::on(couch, [FOOT + 0.772 * k + x, 0.28 + 0.095 * k, 0.0]);
        s.seat(0, t, 0.4, seat(0.0), lies, Ease::Soft);
        let own = |x: f32, y: f32, z: f32| Spot::limb(J::Seat, [x * k, y * k, z * k]);
        for (h, x) in [(J::AnkleL, -0.09f32), (J::AnkleR, 0.09)] { s.pin(0, h, t, 0.4, own(x, -0.685, -0.01), 0.92, Ease::Soft); }
        s.sound(t + 0.35, "arm.mill.felt", Spot::on(couch, [0.3, 0.3, 0.0]), 0.6, 1.0);
        s.go(w.plate, Dof::RY, t + 1.0, 1.4, 0.0, Ease::Soft);
        let e = s.go(couch, Dof::RZ, t + 0.5, 1.7, 0.0, Ease::Oil);
        s.floor(0, t, None);
        s.sees(0, e - 0.8, Some(Spot::At(Vec3::from(AXLE))));
        for (h, x) in [(J::WristL, -0.10f32), (J::WristR, 0.10)] { s.pin(0, h, e - 1.0, 0.6, own(x, 0.18, -0.18), 0.7, Ease::Soft); }
        s.say(e - 0.4, Voice::Staff, "goodbye");
        s.hum(e + 0.1, 1.6, "arm.on.mill.rollers", Spot::at([3.1, 0.9, 0.85]), 0.4, 1.0);
        s.seat(0, e + 0.1, 1.6, seat(1.0), lies, Ease::Oil)
    } else if w.legs() {
        let at = |z: f32, y: f32| Spot::at([PLATE[0], y, z]);
        let e = s.walks(0, t, j.tall, &[(on(0.0, 0.10), 0.0), (at(0.42, 0.045), 0.0), (at(0.02, 0.045), 0.0), (at(-0.42, 0.045), 0.0), (at(-0.86, 0.0), 0.0), (at(-1.28, 0.0), 0.0), (at(-1.70, 0.0), 0.0)], 0.62);
        s.say(t + 1.0, Voice::Staff, "goodbye");
        s.go(flap, Dof::RZ, e - 1.4, 1.2, 0.0, Ease::Oil);
        e
    } else { t };
    if j.kind == 2 && !w.legs() { s.go(flap, Dof::RZ, end, 0.3, 0.0, Ease::Oil); }
    s.sound(end - 0.4, "arm.mill.clip", Spot::at([-2.3, 4.9, 0.7]), 0.8, 1.0);
    s.deed(end, Deed::Pass(if j.kind == 2 { 2 } else { 1 }));
    s.end(end.max(gone) + 0.35);
    s.done()
}

/// What is said there. The attendant has the manners of a good hotel. They are the last ones that anybody in the house has.
pub const LINES: &[Line] = &[
    Line { who: Voice::Staff, about: "greets", temper: Temper::Any, text: "Good evening. If you would leave everything to me." },
    Line { who: Voice::Staff, about: "greets", temper: Temper::Exact, text: "Feet to the board, please. Hands by the sides. We are up directly." },
    Line { who: Voice::Staff, about: "greets", temper: Temper::Fond, text: "Did you have a good journey? It is damp in there. You'll dry off." },
    Line { who: Voice::Staff, about: "greets", temper: Temper::Sour, text: "Next. Feet to the board." },
    Line { who: Voice::Staff, about: "stands", temper: Temper::Any, text: "On the two soles, thank you. They fit everybody." },
    Line { who: Voice::Staff, about: "stands", temper: Temper::Fond, text: "There. Doesn't one feel more oneself, standing?" },
    Line { who: Voice::Staff, about: "tall", temper: Temper::Any, text: "One metre sixty-five. We have exactly your size." },
    Line { who: Voice::Staff, about: "tall", temper: Temper::Exact, text: "Shoes on. I deduct two for the shoes." },
    Line { who: Voice::Staff, about: "arms", temper: Temper::Any, text: "Arms back, please. The left goes in first, as a rule." },
    Line { who: Voice::Staff, about: "arms", temper: Temper::Fond, text: "Arms back. That's it. Like when somebody helps you into your coat." },
    Line { who: Voice::Staff, about: "arms", temper: Temper::Exact, text: "Arms. Back. Up. Thank you." },
    Line { who: Voice::Staff, about: "hand", temper: Temper::Any, text: "May I have your hand? No hurry. I'll wait for it." },
    Line { who: Voice::Staff, about: "hand", temper: Temper::Soft, text: "Would you give me your hand yourself? I'd rather that than take it." },
    Line { who: Voice::Staff, about: "sorry", temper: Temper::Any, text: "I do beg your pardon. That was your finger. Once more." },
    Line { who: Voice::Staff, about: "narrow", temper: Temper::Any, text: "Arms down, for you. It is only that there are a great many this evening." },
    Line { who: Voice::Staff, about: "basket", temper: Temper::Any, text: "Something to sit in, for you. Nobody hangs crooked in my cloakroom." },
    Line { who: Voice::Staff, about: "holds", temper: Temper::Any, text: "Does it pinch? It should pinch a little. Then it is on properly." },
    Line { who: Voice::Staff, about: "holds", temper: Temper::Fond, text: "It suits you. I say that to everybody, and I have always meant it." },
    Line { who: Voice::Staff, about: "holds", temper: Temper::Exact, text: "It holds four hundred kilos. You need not worry about it." },
    Line { who: Voice::Staff, about: "up", temper: Temper::Any, text: "And up we go. Do look out to the front. People pay for a view like that." },
    Line { who: Voice::Staff, about: "up", temper: Temper::Sour, text: "Up. Don't kick, it swings." },
    Line { who: Voice::Staff, about: "slips", temper: Temper::Any, text: "It is only a tooth. It has always held on the next one." },
    Line { who: Voice::Staff, about: "next", temper: Temper::Any, text: "Thank you. No ticket. You will be called by your number." },
    Line { who: Voice::Staff, about: "next", temper: Temper::Fond, text: "Mind how you go. Give my regards to Auntie." },
    Line { who: Voice::Staff, about: "back", temper: Temper::Any, text: "Oh, somebody is to come down again. How very nice. I so seldom get to do it backwards." },
    Line { who: Voice::Staff, about: "free", temper: Temper::Any, text: "There. Shake your hands a little. The feeling comes back, and then it goes away." },
    Line { who: Voice::Staff, about: "lie", temper: Temper::Any, text: "Somebody has come for you. Lean back once more; it goes home the way it came." },
    Line { who: Voice::Staff, about: "lie", temper: Temper::Fond, text: "One last time. You've done this so well. Lean back for me." },
    Line { who: Voice::Staff, about: "goodbye", temper: Temper::Any, text: "Good evening. You have left nothing behind? One always asks." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Any, text: "Thank you. Who are you? What is this place? It's very high." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Proud, text: "I can get up by myself. I have got up by myself for eleven years." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Pleads, text: "Would you ring somebody for me? I know the number by heart." },
    Line { who: Voice::Victim, about: "ribs", temper: Temper::Any, text: "What's behind me? There's something behind me that breathes." },
    Line { who: Voice::Victim, about: "ribs", temper: Temper::Fights, text: "Take that off. Take it off, I can't bear to be held from behind!" },
    Line { who: Voice::Victim, about: "coat", temper: Temper::Any, text: "You're very kind. Is it cold where we're going, that I need a coat?" },
    Line { who: Voice::Victim, about: "coat", temper: Temper::Bargains, text: "I could help you with the others. I'm good with coats. I've done coats all my life." },
    Line { who: Voice::Victim, about: "hangs", temper: Temper::Any, text: "Oh. Oh, that's my whole weight. That's all of me on it." },
    Line { who: Voice::Victim, about: "hangs", temper: Temper::Numb, text: "I see. So this is what they had, all the ones on the wheel." },
    Line { who: Voice::Victim, about: "toes", temper: Temper::Any, text: "I can still reach. Just. Please leave it like that. I can still reach." },
    Line { who: Voice::Victim, about: "toes", temper: Temper::Talks, text: "If I stretch I'm standing. Look. If I stretch, this counts as standing." },
    Line { who: Voice::Victim, about: "high", temper: Temper::Any, text: "There's no floor. There's fire down there. It goes all the way down and there's fire." },
    Line { who: Voice::Victim, about: "high", temper: Temper::Warns, text: "Don't look down when it's your turn. Look at the lamp. Tell the next one that." },
    Line { who: Voice::Victim, about: "high", temper: Temper::Proud, text: "From up here one sees that there are more of us than of them." },
    Line { who: Voice::Victim, about: "basket", temper: Temper::Any, text: "I used to carry one of these. With the bread in it." },
    Line { who: Voice::Victim, about: "down", temper: Temper::Any, text: "Down? Did you say down? You're letting me down? Me?" },
    Line { who: Voice::Victim, about: "stands", temper: Temper::Any, text: "It's hard, the floor. I'd forgotten. How lovely and hard it is." },
];
