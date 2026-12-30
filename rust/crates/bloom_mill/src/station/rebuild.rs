//! A puppet theatre whose curtain has been torn down. Footlights; a painted garden, with a house in it, and a light in the window; and in the flies, on wires, arms and legs, no two of them
//! related. Over the arch hangs a face of plaster as large as a door, and between its teeth it has an arm of bone, as a dog has a stick; and at the end of that a hand one could lie down in.
//! From its five fingers hang five wires, and on those ruffs and ribbons, as if there were somebody in them. When nobody is looking they practise. When somebody comes, they bow; and then the
//! hand would like to see how much *you* weigh. (-28; runs it: staff)
//!
//! * `own`, `odd`: who 0 is a head, by the robin. Things 0 .. 3 are the limbs (arm left, arm right, leg left, leg right), 4 is the trunk; `Job::many`: which of these five there are, a bit each
//!   (0: all of them). `Fit(4)` first, for a head is set on a trunk and then sees the rest come; `Fit(0..3)`; `Wake`; `Serve(0)` or `Serve(1)`; and out they go on their feet: `Pass(1)`.
//! * `limb`: who 0 is whole, by the rail. Thing 0 is the new limb, `Job::kind` says which (0 .. 3 as above; if they have that one and another is missing, the missing one). If the old one is
//!   still on it comes off first, as thing 1: `Off`, `Out(1, 1)`; `Fit(0)`; back on the Line: `Pass(2)`.
//! * `offer`: who 0 is whole, by the rail. `Ask`; `Job::much` from .5 on they say yes: `Serve(2)`, `Pass(1)`; below, no: `Pass(2)`.
//!
//! In: `in` the robin, `in.1` the rail, `in.2` the belt with parts from next door. Out: `out.0` the ring of cups; `out.1` on their own feet, at -x; `out.2` the rail.

use super::vault::{cord, hand, idles, lamp_of, left_alone, limb, soft, toss, turn_of};
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Feeling, Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::phrases::Hands;
use crate::rig::{Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::Quat;
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "rebuild",
    name: "new hands",
    sort: Sort::Station,
    room: [6.8, 5.4, 5.8],
    options: &[
        Choice { id: "own", name: "All that was theirs", about: "By the numbers in the ledger. A hook comes down empty for what has been sold.", takes: takes::HEAD },
        Choice { id: "odd", name: "Whatever there is", about: "For our own staff. One leg longer: a heel is put under.", takes: takes::HEAD },
        Choice { id: "limb", name: "One limb", about: "An owner has brought theirs, for a new hand.", takes: takes::BODY },
        Choice { id: "offer", name: "An offer", about: "\"You are strong. Do you want to work, or do you want to go on?\"", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [2.0, 18.0, 6.0, 7.6],
};

/// How high the boards are, and where the dummy stands on them.
const BOARDS: f32 = 0.30;
const DUMMY: P3 = [0.0, BOARDS, 0.92];
/// The robin's middle, and where a neck ends there.
const ROBIN: P3 = [1.98, 0.95, -1.30];
const CUP: P3 = [ROBIN[0], ROBIN[1] + robin::NECK, ROBIN[2] - robin::R];
/// The hooks in the flies: the limbs in the order of `Part::LIMBS`, and the trunk; and the drums they are let down from.
const HOOKS: [P3; 5] = [[-1.72, 2.92, 1.92], [0.92, 3.06, 1.82], [-0.94, 3.12, 1.82], [1.70, 2.98, 1.92], [0.0, 3.36, 1.76]];
const FLIES: f32 = 4.78;
const DRUMS: f32 = 1.76;
/// The palm of the great hand; where its wrist is on it, and how the arm comes to that; which way each finger goes (degrees to the right of straight on); and where the last of a finger is, measured from
/// the palm, of the one that goes straight on.
const CROSS: P3 = [0.0, 3.62, 0.52];
const WRIST: P3 = [0.0, 0.07, 0.17];
const COMES: P3 = [0.0, -0.75, -0.66];
const FAN: [f32; 5] = [-78.0, 78.0, -36.0, 36.0, 0.0];
const LAST: P3 = [0.0, -0.17, -0.71];
/// The face over the arch, and where the arm begins.
const MASK: P3 = [0.0, 4.98, 0.30];
const SHOULDER: P3 = [-0.31, 4.67, -0.02];
/// Where the apron hangs that is offered to people.
const NAIL: P3 = [-1.42, 3.66, 0.20];
/// What hangs from its fingers, as somebody would stand there: wrists, knees, neck.
const CUFFS: [P3; 5] = [[-0.46, 1.26, 0.02], [0.46, 1.26, 0.02], [-0.14, 0.76, 0.0], [0.14, 0.76, 0.0], [0.0, 1.62, 0.06]];
/// The brass line at the end of the plank.
const LINE: f32 = -1.88;

// ------------------------------------------------------------------------------------------------ building it

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let wood = S::HIDE.weave(crate::paint::Weave::Ribs(7)).lit(0.85);
    let velvet = S::ENAMEL_RED.weave(crate::paint::Weave::Ribs(4)).lit(if black { 0.55 } else { 0.8 }).run(0.6);
    let mut d = k.dice.fork("stage");
    // ---- the boards, and the plank that comes out from them, with a brass line where one has learned to walk
    k.stand([0.0, 0.0, 1.45], [5.7, BOARDS - 0.03, 2.5], S::PLATE_DARK);
    for i in 0..13 { let z = 0.24 + 0.19 * i as f32; k.stand([0.0, BOARDS - 0.03, z + 0.09], [5.66, 0.03, 0.182], wood); }
    k.stand([0.0, 0.0, -0.86], [0.92, BOARDS - 0.03, 2.12], S::PLATE_DARK).band(F::Sides, 0.02, 0.05, S::HAZARD);
    k.stand([0.0, BOARDS - 0.03, -0.86], [0.90, 0.03, 2.10], S::HAZARD.lit(0.7));
    for i in 0..4 { k.cube([0.0, BOARDS + 0.002, 0.02 - 0.46 * i as f32], [0.90, 0.012, 0.02], S::STEEL); }
    k.cube([0.0, BOARDS + 0.006, LINE], [0.94, 0.018, 0.05], S::BRASS);
    k.stand([-0.66, 0.0, LINE], [0.40, 0.15, 0.44], S::TREAD);
    k.block([0.0, 0.0, 1.45], [5.7, 0.6, 2.5]);
    // ---- the arch: two long bones that lean together over it, with what is left of the plaster on them; a mask at the top that has kept half its face
    k.both(|k| {
        k.gut(&[(Vec3::new(3.02, 0.0, 0.42), 0.20), (Vec3::new(2.98, 0.5, 0.40), 0.13), (Vec3::new(3.04, 1.8, 0.36), 0.105), (Vec3::new(3.02, 3.0, 0.38), 0.12), (Vec3::new(2.86, 4.0, 0.42), 0.15), (Vec3::new(2.36, 4.74, 0.44), 0.13), (Vec3::new(1.40, 5.12, 0.44), 0.105), (Vec3::new(0.36, 5.26, 0.42), 0.12)], 8, bone);
        k.gut(&[(Vec3::new(3.16, 0.2, 0.52), 0.05), (Vec3::new(3.20, 1.9, 0.48), 0.075), (Vec3::new(3.12, 3.4, 0.50), 0.05), (Vec3::new(2.70, 4.6, 0.52), 0.03)], 6, S::SINEW_DARK);
        for (y, r) in [(0.42f32, 0.19f32), (2.94, 0.17)] { k.lathe([3.0, y, 0.40], [0.0, 1.0, 0.0], &[[r * 0.8, 0.0], [r, 0.03], [r, 0.10], [r * 0.8, 0.13]], 10, S::BRASS); }
        k.block([3.05, 0.0, 0.42], [0.4, 2.2, 0.4]);
        // rags of a curtain
        for (i, (x, w, long)) in [(2.72f32, 0.30f32, 2.9f32), (2.44, 0.26, 3.5), (2.16, 0.22, 1.7), (1.92, 0.20, 0.9)].into_iter().enumerate() {
            let top = 4.62 + 0.14 * i as f32;
            let hem = d.range(-0.10, 0.10);
            k.quad([Vec3::new(x - w * 0.5, top, 0.46), Vec3::new(x - w * 0.42, top - long, 0.40 + hem), Vec3::new(x + w * 0.36, top - long + 0.16, 0.50 - hem), Vec3::new(x + w * 0.5, top, 0.46)], None, velvet);
        }
    });
    k.gut(&[(Vec3::new(-1.0, 5.18, 0.40), 0.05), (Vec3::new(0.0, 5.30, 0.42), 0.09), (Vec3::new(1.0, 5.18, 0.40), 0.05)], 7, bone);
    // (a finger of bone out of the arch: there is an apron on it, that has been worn)
    k.gut(&[(Vec3::new(-2.92, 3.86, 0.42), 0.062), (Vec3::new(-2.36, 4.04, 0.36), 0.044), (Vec3::new(-2.30, 4.05, 0.35), 0.054), (Vec3::new(-1.82, 4.00, 0.28), 0.032), (Vec3::new(-1.76, 3.98, 0.27), 0.042), (Vec3::new(-1.50, 3.86, 0.21), 0.024), (Vec3::new(NAIL[0], NAIL[1] + 0.085, NAIL[2] - 0.02), 0.009)], 6, bone);
    // ---- the garden
    k.cube([0.0, 1.92, 2.62], [4.7, 3.0, 0.04], S::ENAMEL).draw(F::Front, |t, _| garden(t, black));
    k.beam([-2.5, 3.46, 2.60], [2.5, 3.46, 2.60], 0.07, 0.07, wood);
    for x in [-2.4f32, 2.4] { k.beam([x, BOARDS, 2.62], [x, 4.80, 2.62], 0.07, 0.07, S::BLACK_IRON); }
    // ---- a rail with what has not been given out: legs like trousers, arms like sleeves
    k.beam([-2.66, 3.02, 2.30], [2.66, 3.02, 2.30], 0.05, 0.05, S::STEEL);
    for x in [-2.6f32, 2.6] { k.beam([x, 3.02, 2.30], [x, 3.30, 2.62], 0.05, 0.05, S::BLACK_IRON); }
    for i in 0..9 {
        let x = -2.38 + 0.36 * i as f32 + if i > 3 { 1.88 } else { 0.0 };
        if i > 7 { break; }
        k.gut(&[(Vec3::new(x, 3.06, 2.30), 0.012), (Vec3::new(x, 2.94, 2.26), 0.014), (Vec3::new(x + 0.02, 2.86, 2.30), 0.010)], 5, S::STEEL);
        k.moved([x + 0.02, 2.86, 2.30], |k| super::hopper::lost(k, 0x90 + i as u64 * 5 + s.variant as u64));
        k.cube([x + 0.05, 2.90, 2.25], [0.06, 0.09, 0.006], S::ENAMEL);
    }
    // ---- aprons, and a glass to look at oneself in
    k.moved([-2.34, BOARDS, 1.30], |k| {
        k.beam([-0.26, 0.0, 0.0], [-0.26, 1.62, 0.0], 0.05, 0.05, bone);
        k.beam([0.26, 0.0, 0.0], [0.26, 1.62, 0.0], 0.05, 0.05, bone);
        k.beam([-0.34, 1.60, 0.0], [0.34, 1.60, 0.0], 0.05, 0.05, bone);
        for (i, x) in [-0.14f32, 0.05, 0.20].into_iter().enumerate() { k.quad([Vec3::new(x - 0.07, 1.56, -0.04), Vec3::new(x - 0.13, 0.62 + 0.07 * i as f32, -0.09), Vec3::new(x + 0.12, 0.66, -0.06), Vec3::new(x + 0.07, 1.56, -0.04)], None, S::HIDE.lit(0.7 + 0.15 * i as f32)); }
    });
    k.moved([-1.30, 0.0, -1.98], |k| {
        k.gut(&[(Vec3::new(0.0, 0.03, 0.0), 0.11), (Vec3::new(0.0, 0.10, 0.0), 0.05), (Vec3::new(0.0, 0.86, 0.0), 0.028)], 7, S::BRASS);
        k.turned([0.0, 1.32, 0.0], [0.0, -52.0, 0.0], |k| { let ring: Vec<[f32; 2]> = (0..12).map(|i| { let a = i as f32 / 12.0 * TAU; [a.cos() * 0.27, a.sin() * 0.46] }).collect(); let rim: Vec<[f32; 2]> = ring.iter().map(|q| [q[0] * 1.14, q[1] * 1.09]).collect(); k.plate([0.0, 1.32, 0.01], &rim, 0.03, S::BRASS); k.plate([0.0, 1.32, -0.012], &ring, 0.02, S::GLASS.lit(1.5)); });
    });
    // ---- footlights: shells of bone, and what light there is comes from below
    for i in 0..6 {
        let x = [-2.2f32, -1.45, -0.72, 0.72, 1.45, 2.2][i];
        k.lathe([x, BOARDS - 0.02, 0.20], [0.0, 0.55, 0.85], &[[0.05, -0.02], [0.13, 0.05], [0.15, 0.13]], 8, bone);
        k.lathe([x, BOARDS + 0.03, 0.27], [0.0, 1.0, 0.25], &[[0.030, 0.0], [0.050, 0.045], [0.030, 0.10]], 7, if black { S::LAMP_RED } else { S::LAMP_AMBER });
    }
    k.pipe(&[[-2.72, 0.13, 0.165], [0.0, 0.10, 0.165], [2.72, 0.13, 0.165]], 0.022, 6, S::BRASS);
    for x in [-2.2f32, -1.45, -0.72, 0.72, 1.45, 2.2] { k.tube([x, 0.11, 0.165], [x, BOARDS + 0.02, 0.20], 0.012, 5, S::BRASS); }
    let foot = if black { [1.0, 0.30, 0.16] } else { [1.0, 0.68, 0.34] };
    for (n, x) in [("foot.l", -1.05f32), ("foot.r", 1.05)] { k.part(n, [x, BOARDS + 0.10, 0.30], |k| { k.cube([0.0, -0.09, 0.0], [0.10, 0.04, 0.06], S::IRON); k.lamp([0.0, 0.03, -0.10], foot, 4.6); }); }
    k.lamp([0.0, 3.7, 2.2], if black { [0.30, 0.42, 0.70] } else { [0.36, 0.34, 0.26] }, 4.2);
    // ---- the flies: a beam, and on it five drums, each with its crank
    k.beam([-2.62, FLIES + 0.16, DRUMS + 0.06], [2.62, FLIES + 0.16, DRUMS + 0.06], 0.20, 0.22, wood);
    for x in [-2.5f32, 2.5] { k.gut(&[(Vec3::new(x, FLIES + 0.2, DRUMS + 0.06), 0.07), (Vec3::new(x * 1.06, 4.0, 1.1), 0.06), (Vec3::new(x * 1.18, 3.3, 0.5), 0.05)], 6, bone); }
    for (i, h) in HOOKS.into_iter().enumerate() {
        k.beam([h[0] - 0.17, FLIES, DRUMS], [h[0] - 0.17, FLIES + 0.14, DRUMS + 0.06], 0.03, 0.09, S::BLACK_IRON);
        k.part(DRUM[i], [h[0], FLIES, DRUMS], |k| {
            k.lathe([-0.18, 0.0, 0.0], [1.0, 0.0, 0.0], &[[0.045, 0.0], [0.045, 0.05], [0.115, 0.05], [0.115, 0.07], [0.082, 0.075], [0.082, 0.285], [0.115, 0.29], [0.115, 0.31]], 9, S::IRON);
            k.beam([0.145, 0.0, 0.0], [0.145, 0.17, 0.0], 0.022, 0.035, S::STEEL);
            k.tube([0.145, 0.16, 0.0], [0.235, 0.16, 0.0], 0.016, 5, S::BRASS);
        });
        let q = k.part(HOOK[i], h, |k| {
            k.tube([0.0, 0.02, 0.0], [0.0, 0.10, 0.0], 0.018, 6, S::IRON);
            k.gut(&[(Vec3::new(0.0, 0.03, 0.0), 0.011), (Vec3::new(0.0, -0.01, 0.05), 0.012), (Vec3::new(0.0, -0.06, 0.055), 0.012), (Vec3::new(0.0, -0.095, 0.015), 0.011), (Vec3::new(0.0, -0.08, -0.03), 0.005)], 5, S::STEEL);
            k.cube([0.05, -0.02, -0.02], [0.09, 0.055, 0.008], S::ENAMEL);
        });
        cord(k, &format!("{}.wire", HOOK[i]), (0, [h[0], FLIES - 0.02, DRUMS - 0.082], [0.0, -1.0, 0.0]), (q, [0.0, 0.10, 0.0], [0.0, 1.0, 0.0]), 4.6, [0.008, 0.008], 4, 0.05, S::STEEL);
    }
    // ---- the dummy: a spine on a round foot, and ribs that take hold of whoever is put on it
    let dummy = k.part("dummy", DUMMY, |k| {
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.36, 0.0], [0.36, 0.05], [0.14, 0.09], [0.07, 0.14]], 12, S::IRON);
        k.gut(&[(Vec3::new(0.0, 0.08, 0.02), 0.055), (Vec3::new(0.0, 0.45, 0.10), 0.045), (Vec3::new(0.0, 0.66, 0.20), 0.050)], 7, S::ROD);
        k.spine(&[[0.0, 0.62, 0.24], [0.0, 0.95, 0.24], [0.0, 1.34, 0.21]], [0.0, 0.0, 1.0], 0.20, 0.15, bone);
        k.gut(&[(Vec3::new(-0.13, 0.735, -0.02), 0.022), (Vec3::new(0.0, 0.70, 0.12), 0.030), (Vec3::new(0.13, 0.735, -0.02), 0.022)], 6, S::HIDE);
    });
    for (n, x) in [("ribs.l", -1.0f32), ("ribs.r", 1.0)] {
        k.on(dummy, |k| k.part(n, [x * 0.05, 0.0, 0.20], |k| {
            for (y, r) in [(0.90f32, 0.185f32), (1.02, 0.20), (1.14, 0.205)] { k.gut(&[(Vec3::new(0.0, y, 0.0), 0.022), (Vec3::new(x * r * 0.78, y - 0.01, -0.06), 0.020), (Vec3::new(x * r, y - 0.03, -0.20), 0.016), (Vec3::new(x * r * 0.62, y - 0.045, -0.335), 0.010), (Vec3::new(x * 0.03, y - 0.05, -0.365), 0.004)], 6, bone); }
            k.tube([0.0, 0.86, 0.0], [0.0, 1.18, 0.0], 0.022, 6, S::STEEL);
        }));
    }
    // ---- the great hand. Its fingers are as long as an arm, and each of them ends in a ring with a wire
    let cross = k.part("cross", CROSS, |k| {
        k.lathe([0.0, 0.045, 0.145], [0.0, 0.75, 0.66], &[[0.070, -0.05], [0.112, 0.0], [0.094, 0.05], [0.120, 0.075], [0.070, 0.13]], 8, bone);
        for deg in FAN {
            let d = Vec3::new(deg.to_radians().sin(), 0.0, -deg.to_radians().cos());
            k.gut(&[(Vec3::new(d.x * 0.045, 0.035, 0.125 + d.z * 0.02), 0.030), (d * 0.10 + Vec3::Y * 0.050, 0.026), (d * 0.19 + Vec3::Y * 0.005, 0.046)], 6, bone);
            k.gut(&[(Vec3::new(d.x * 0.030, 0.115, 0.17), 0.012), (d * 0.10 + Vec3::Y * 0.098, 0.014), (d * 0.20 + Vec3::Y * 0.052, 0.008)], 4, S::SINEW_DARK);
        }
        k.gut(&[(Vec3::new(-0.13, -0.004, -0.03), 0.030), (Vec3::new(0.0, -0.030, 0.02), 0.052), (Vec3::new(0.13, -0.004, -0.03), 0.030)], 6, S::SINEW_DARK);
        k.lathe([0.0, 0.020, 0.105], [0.0, 0.75, 0.66], &[[0.118, 0.0], [0.128, 0.008], [0.128, 0.030], [0.118, 0.038]], 9, S::BRASS);
    });
    for (i, deg) in FAN.into_iter().enumerate() {
        let d = Vec3::new(deg.to_radians().sin(), 0.0, -deg.to_radians().cos());
        let f = k.on(cross, |k| k.part_r(FINGER[i], (d * 0.19).into(), [0.0, -deg, 0.0], |k| {
            k.gut(&[(Vec3::new(0.0, 0.004, 0.02), 0.047), (Vec3::new(0.0, 0.060, -0.10), 0.031), (Vec3::new(0.0, 0.105, -0.20), 0.030), (Vec3::new(0.0, 0.130, -0.275), 0.046)], 7, bone);
            k.gut(&[(Vec3::new(0.0, 0.050, 0.01), 0.011), (Vec3::new(0.0, 0.118, -0.12), 0.012), (Vec3::new(0.0, 0.182, -0.265), 0.009)], 4, S::SINEW_DARK);
        }));
        k.on(f, |k| k.part(LASTS[i], [0.0, 0.13, -0.28], |k| {
            k.gut(&[(Vec3::new(0.0, 0.010, 0.01), 0.043), (Vec3::new(0.0, -0.035, -0.10), 0.027), (Vec3::new(0.0, -0.105, -0.185), 0.026), (Vec3::new(0.0, -0.160, -0.222), 0.035)], 7, bone);
            k.gut(&[(Vec3::new(0.0, -0.150, -0.218), 0.031), (Vec3::new(0.0, -0.235, -0.255), 0.020), (Vec3::new(0.0, -0.310, -0.240), 0.004)], 5, S::STEEL);
            k.lathe([0.0, -0.205, -0.240], [0.0, -1.0, -0.35], &[[0.030, 0.0], [0.038, 0.008], [0.038, 0.026], [0.030, 0.034]], 7, S::BRASS);
        }));
    }
    // ---- what hangs from it: ruffs for the wrists and the neck, a ribbon for each knee
    for (i, c) in CUFFS.into_iter().enumerate() {
        let r = [0.050f32, 0.050, 0.068, 0.068, 0.088][i];
        let q = k.part(CUFF[i], [c[0], BOARDS + c[1], c[2]], |k| {
            if i == 2 || i == 3 {
                k.lathe([0.0, -0.025, 0.0], [0.0, 1.0, 0.0], &[[r * 0.92, 0.0], [r, 0.010], [r, 0.040], [r * 0.92, 0.050]], 9, velvet);
                for x in [-1.0f32, 1.0] { k.quad([Vec3::new(0.0, 0.012, -r - 0.004), Vec3::new(x * 0.085, 0.045, -r - 0.030), Vec3::new(x * 0.090, -0.020, -r - 0.022), Vec3::new(0.0, -0.012, -r - 0.004)], None, velvet); k.quad([Vec3::new(x * 0.008, 0.0, -r - 0.006), Vec3::new(x * 0.050, -0.150, -r - 0.020), Vec3::new(x * 0.018, -0.170, -r - 0.018), Vec3::new(-x * 0.006, 0.0, -r - 0.006)], None, velvet); }
            } else {
                let h = r * 0.75;
                k.lathe([0.0, -h, 0.0], [0.0, 1.0, 0.0], &[[r * 0.95, 0.0], [r * 1.85, h * 0.16], [r * 1.02, h * 0.52], [r * 1.95, h * 0.90], [r * 1.02, h * 1.26], [r * 1.75, h * 1.70], [r * 0.95, h * 1.84]], if i == 4 { 14 } else { 10 }, S::SHELL.lit(1.05));
                if i == 4 { for a in 0..3 { let a = (a as f32 - 1.0) * 0.8; k.lathe([a.sin() * r * 1.75, -h * 0.2, -a.cos() * r * 1.75], [0.0, -1.0, 0.0], &[[0.008, 0.0], [0.020, 0.012], [0.016, 0.034]], 6, S::BRASS); } }
            }
        });
        let on = k.bones.iter().position(|b| b.name == LASTS[i]).expect("there is that finger") as Id;
        cord(k, &format!("{}.wire", CUFF[i]), (on, [0.0, -0.205, -0.240], [0.0, -1.0, 0.0]), (q, [0.0, 0.025, 0.0], [0.0, 1.0, 0.0]), 3.4, [0.0075, 0.0075], 4, 0.05, S::STEEL);
    }
    // ---- a face of plaster over the arch. One eye is a hole, and one is not. It has its own arm between its teeth
    let face = S::SHELL.lit(0.82).rust(0.10, 2.0);
    let mask = k.part("mask", MASK, |k| {
        k.loft(&[([0.0, 0.44, 0.16], [0.24, 0.14], 2.2), ([0.0, 0.35, 0.03], [0.42, 0.25], 2.4), ([0.0, 0.15, -0.05], [0.49, 0.30], 2.6), ([0.0, 0.03, -0.01], [0.45, 0.26], 2.4), ([0.0, -0.10, -0.06], [0.44, 0.27], 2.3), ([0.0, -0.21, -0.03], [0.37, 0.25], 2.2), ([0.0, -0.27, 0.02], [0.31, 0.19], 2.2)], [0.0, -1.0, 0.0], 12, face);
        for x in [-0.20f32, 0.20] {
            k.lathe([x, 0.0, -0.16], [0.0, -0.05, -1.0], &[[0.02, 0.02], [0.095, 0.06], [0.120, 0.115], [0.128, 0.135], [0.104, 0.128], [0.085, 0.07]], 10, S::SOOTED);
            k.gut(&[(Vec3::new(x - 0.15, 0.085, -0.20), 0.020), (Vec3::new(x, 0.145, -0.335), 0.036), (Vec3::new(x + 0.15, 0.085, -0.20), 0.020)], 6, face);
        }
        k.gut(&[(Vec3::new(0.0, 0.07, -0.29), 0.030), (Vec3::new(0.0, -0.06, -0.355), 0.040), (Vec3::new(0.0, -0.12, -0.375), 0.050), (Vec3::new(0.0, -0.155, -0.31), 0.025)], 6, face);
        // (what has fallen off it, one sees through to the laths)
        k.cube([0.36, 0.24, -0.115], [0.17, 0.15, 0.16], S::SOOTED);
        for i in 0..4 { k.beam([0.28 + 0.05 * i as f32, 0.31, -0.20 + 0.035 * i as f32], [0.29 + 0.05 * i as f32, 0.17, -0.22 + 0.035 * i as f32], 0.012, 0.012, S::ROD); }
        k.gut(&[(Vec3::new(0.27, 0.26, -0.225), 0.006), (Vec3::new(0.12, 0.20, -0.335), 0.008), (Vec3::new(0.10, 0.03, -0.285), 0.006), (Vec3::new(0.02, -0.02, -0.33), 0.003)], 4, S::SOOTED);
        for i in 0..8 { let a = (i as f32 - 3.5) * 0.24; k.gut(&[(Vec3::new(a.sin() * 0.30, -0.24, -a.cos() * 0.235 + 0.02), 0.030), (Vec3::new(a.sin() * 0.29, -0.325 - 0.02 * (i % 3) as f32, -a.cos() * 0.235 + 0.01), 0.014)], 5, bone); }
        for x in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(x * 0.40, 0.20, 0.02), 0.035), (Vec3::new(x * 0.44, 0.05, 0.10), 0.030), (Vec3::new(x * 0.40, -0.12, 0.16), 0.035)], 6, S::SINEW_DARK); }
    });
    k.on(mask, |k| k.part("jaw", [0.0, -0.20, 0.10], |k| {
        k.gut(&[(Vec3::new(-0.36, 0.05, 0.02), 0.045), (Vec3::new(-0.33, -0.12, -0.06), 0.055), (Vec3::new(-0.19, -0.235, -0.27), 0.062), (Vec3::new(0.0, -0.265, -0.35), 0.075), (Vec3::new(0.19, -0.235, -0.27), 0.062), (Vec3::new(0.33, -0.12, -0.06), 0.055), (Vec3::new(0.36, 0.05, 0.02), 0.045)], 7, face);
        for i in 0..7 { let a = (i as f32 - 3.0) * 0.25; k.gut(&[(Vec3::new(a.sin() * 0.25, -0.215, -a.cos() * 0.33 + 0.01), 0.027), (Vec3::new(a.sin() * 0.25, -0.135 + 0.018 * (i % 2) as f32, -a.cos() * 0.325 + 0.01), 0.012)], 5, bone); }
        for x in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(x * 0.34, 0.10, 0.06), 0.016), (Vec3::new(x * 0.30, -0.04, 0.02), 0.020), (Vec3::new(x * 0.28, -0.16, -0.10), 0.014)], 5, S::SINEW_DARK); }
    }));
    k.on(mask, |k| k.part("eye", [0.20, 0.0, -0.205], |k| {
        k.lathe([0.0, 0.0, 0.055], [0.0, 0.0, -1.0], &[[0.030, 0.0], [0.062, 0.030], [0.066, 0.055], [0.052, 0.090], [0.022, 0.110]], 9, S::BONE.lit(1.2));
        k.lathe([0.0, 0.0, -0.048], [0.0, 0.0, -1.0], &[[0.034, 0.0], [0.028, 0.012], [0.006, 0.018]], 8, if black { S::LAMP_RED } else { S::LAMP_AMBER });
        k.lathe([0.0, 0.0, -0.064], [0.0, 0.0, -1.0], &[[0.012, 0.0], [0.010, 0.008]], 6, S::SOOTED);
    }));
    k.bone("carry", CROSS);
    // ---- an apron that is held out to people; and a heel, for a leg that is too short
    k.part("apron", NAIL, |k| {
        // (rubber, that has been white; somebody has wiped a hand on it, going down)
        let white = S::ENAMEL.rust(0.03, 2.0).lit(1.05);
        k.quad([Vec3::new(-0.10, 0.0, 0.0), Vec3::new(-0.13, -0.26, -0.02), Vec3::new(0.13, -0.26, -0.02), Vec3::new(0.10, 0.0, 0.0)], None, white);
        k.quad([Vec3::new(-0.16, -0.25, -0.02), Vec3::new(-0.24, -0.80, -0.06), Vec3::new(0.24, -0.80, -0.06), Vec3::new(0.16, -0.25, -0.02)], None, white);
        for i in 0..4 { let x = -0.075 + 0.030 * i as f32; let l = [0.24f32, 0.34, 0.30, 0.20][i]; k.quad([Vec3::new(x, -0.38 + 0.02 * (i % 2) as f32, -0.036), Vec3::new(x + 0.012, -0.38 - l, -0.036 - l * 0.075), Vec3::new(x + 0.026, -0.38 - l * 0.9, -0.035 - l * 0.075), Vec3::new(x + 0.022, -0.38, -0.036)], None, S::SOOTED); }
        k.quad([Vec3::new(-0.080, -0.34, -0.033), Vec3::new(-0.078, -0.41, -0.038), Vec3::new(0.040, -0.41, -0.038), Vec3::new(0.034, -0.34, -0.033)], None, S::SOOTED);
        k.gut(&[(Vec3::new(-0.09, -0.01, 0.0), 0.008), (Vec3::new(-0.09, 0.10, 0.10), 0.007), (Vec3::new(0.0, 0.13, 0.15), 0.007), (Vec3::new(0.09, 0.10, 0.10), 0.007), (Vec3::new(0.09, -0.01, 0.0), 0.008)], 4, S::WEBBING);
        k.cube([0.0, -0.13, -0.022], [0.09, 0.06, 0.008], S::BRASS);
    });
    k.part("heel", [0.62, BOARDS + 0.03, 0.62], |k| { k.cube([0.0, 0.0, 0.0], [0.10, 0.055, 0.15], wood); });
    // ---- the hands: one with a key, and one that is a hand
    k.bare = true;
    limb(k, "rivet", [-2.02, BOARDS, 0.62], [0.0; 3], Size { upper: 1.30, fore: 1.25, heft: 0.165 }, Look::Mill, Tool::Key(0.27), [-1.36, 1.95, 0.10], [0.45, -0.85, 0.30]);
    k.bare = false;
    limb(k, "hand", [2.02, BOARDS, 0.52], [0.0; 3], Size { upper: 1.50, fore: 1.46, heft: 0.170 }, Look::Bone, Tool::Hand(0.31), [1.40, 1.92, -0.10], [-0.42, -0.85, 0.12]);
    // (and the arm of the great one, out of its mouth, with the elbow to the side)
    limb(k, "master", SHOULDER, [0.0, 0.0, -90.0], Size { upper: 1.36, fore: 1.30, heft: 0.205 }, Look::Bone, Tool::Bare(0.10), (Vec3::from(CROSS) + Vec3::from(WRIST)).into(), COMES);
    // ---- ways in and out
    let n = k.sockets.len();
    robin::build(k, s, ROBIN);
    let m = k.sockets.len();
    dock::build(k, s);
    for q in &mut k.sockets[m..] { match q.name.as_str() { "in" => q.name = "in.1".into(), "out.0" => q.name = "out.2".into(), _ => {} } }
    let _ = n;
    k.socket("in.2", [2.72, 1.10, 1.62], [-1.0, 0.0, 0.0]);
    k.socket("out.1", [-2.92, 0.02, -1.70], [-1.0, 0.0, 0.0]);
    k.stand([2.72, BOARDS, 1.62], [0.40, 0.74, 0.52], S::PLATE_DARK).panel(F::Sides, 0.03);
    k.stand([2.72, BOARDS + 0.74, 1.62], [0.44, 0.04, 0.56], S::STEEL);
}
/// A garden, as somebody remembers one who has never been in one: a sky, a hill, a house with a light in its window and somebody behind that, a path up to a blue door. Two people had been
/// painted on the path, hand in hand; somebody has cut them out. It has been damp in here since.
fn garden(t: &mut crate::paint::Tile, black: bool) {
    use crate::dice::{mix, soft as cloud};
    let (w, h) = (t.w, t.h);
    let was = t.clone();
    let paint = |c: [u8; 3]| [c[0], c[1], c[2], 255];
    for y in 0..h { for x in 0..w {
        let u = (y as f32 / h as f32 * 6.0) as usize;
        let hill = h as f32 * (0.60 - 0.13 * ((x as f32 / w as f32) * 3.4 + 0.6).sin());
        let near = h as f32 * (0.80 + 0.05 * ((x as f32 / w as f32) * 7.0).sin());
        t.put(x, y, paint(if (y as f32) > near { [70, 84, 44] } else if (y as f32) > hill { [104, 120, 62] } else { [[126, 158, 178], [142, 170, 182], [164, 184, 182], [188, 196, 176], [208, 202, 166], [216, 196, 150]][u.min(5)] }));
    } }
    let mut r = |x: i32, y: i32, a: i32, b: i32, c: [u8; 3]| t.rect(x, y, a, b, paint(c));
    let (hx, hy) = (w * 62 / 100, h * 38 / 100);
    r(hx, hy, 30, 24, [206, 190, 156]);
    for i in 0..9 { r(hx - 3 + i * 2, hy - 1 - i, 36 - i * 4, 1, [122, 58, 44]); }
    r(hx + 22, hy - 12, 4, 8, [112, 60, 48]);
    r(hx + 5, hy + 6, 7, 7, [255, 214, 120]);
    r(hx + 8, hy + 8, 2, 2, [40, 28, 22]);
    r(hx + 7, hy + 10, 4, 3, [40, 28, 22]);
    r(hx + 18, hy + 10, 7, 14, [54, 92, 150]);
    r(hx + 23, hy + 17, 1, 1, [230, 200, 110]);
    for i in 0..14 { r(hx + 19 - i * 2, hy + 24 + i * 2, 6 + i, 2, [196, 176, 132]); }
    for (x, y, s) in [(18, 44, 11), (30, 40, 14), (118, 50, 10)] { r(x + s / 2 - 1, y + s, 3, 13, [84, 62, 44]); r(x, y, s, s, [66, 98, 52]); r(x + 2, y - 3, s - 4, 3, [78, 112, 58]); }
    r(20, 10, 9, 9, [240, 214, 130]);
    for i in 0..8 { r(w * 8 / 100 + i * 9, h * 78 / 100, 2, 9, [216, 212, 196]); }
    r(w * 8 / 100 - 2, h * 80 / 100, 70, 2, [216, 212, 196]);
    // ---- soot from above, damp from above as well, mould from below; and what has peeled off has peeled off
    let k0 = if black { 0.34 } else { 0.66 };
    for y in 0..h { for x in 0..w {
        let (fx, fy, u) = (x as f32, y as f32, y as f32 / h as f32);
        let c = t.get(x, y);
        let mut k = k0 * (1.0 - 0.60 * (1.0 - u) * (1.0 - u)) * (0.90 + 0.10 * cloud(fx / 1.3, fy / 1.3, 4));
        let (run, far) = (cloud(fx / 2.6, 0.5, 5), cloud(fx / 5.0, 3.5, 6));
        if run > 0.60 && u < 0.25 + far * 0.8 { k *= 0.70; }
        let edge = (0.5 - (fx / w as f32 - 0.5).abs()) * 2.0;
        let mould = cloud(fx / 7.0, fy / 7.0, 31) + 0.35 * cloud(fx / 2.2, fy / 2.2, 12) + 0.55 * (u - 0.62).max(0.0) + 0.40 * (0.22 - edge).max(0.0);
        let worn = cloud(fx / 9.0, fy / 9.0, 71) + 0.35 * cloud(fx / 3.0, fy / 3.0, 9);
        if worn > 1.00 { t.put(x, y, was.get(x, y)); continue; }
        let m = ((mould - 0.86) * 5.0).clamp(0.0, 0.86);
        let v = [0, 1, 2].map(|i| { let q = c[i] as f32 * k * if black && i == 2 { 1.25 } else { 1.0 }; (q + ([17.0, 21.0, 15.0][i] - q) * m) as u8 });
        t.put(x, y, paint(v));
    } }
    // ---- those two: a rim of torn paper, and nothing in it
    for (x, y, s) in [(w * 41 / 100, h * 60 / 100, 0), (w * 41 / 100 + 13, h * 62 / 100, 1)] {
        for (o, c) in [(1, [120u8, 108, 88]), (0, [9, 7, 6])] {
            for (a, b, p, q) in [(2, 0, 5, 5), (1, 5, 7, 11 - s), (1, 15 - s, 3, 9), (5, 15 - s, 3, 9)] { t.rect(x + a - o, y + b - o, p + 2 * o, q + 2 * o, paint(c)); }
        }
    }
    t.rect(w * 41 / 100 + 7, h * 60 / 100 + 9, 8, 2, paint([9, 7, 6]));
    // ---- a crack from top to bottom, and what has come through it
    let mut x = w * 33 / 100;
    for y in 0..h {
        let n = mix(y as u64 * 77 + 5);
        x += [-1, 0, 0, 1, 1, 0, -1, 0][(n >> 9 & 7) as usize];
        t.put(x, y, paint([14, 11, 10]));
        if n & 3 == 0 { t.put(x + 1, y, paint([14, 11, 10])); }
        if n >> 20 & 15 == 0 { let d = if n >> 30 & 1 == 0 { 1 } else { -1 }; for i in 1..(4 + (n >> 40 & 7) as i32) { t.put(x + d * i, y + i * 2 / 3, paint([18, 14, 12])); } }
    }
}
const DRUM: [&str; 5] = ["drum0", "drum1", "drum2", "drum3", "drum4"];
const FINGER: [&str; 5] = ["finger0", "finger1", "finger2", "finger3", "finger4"];
const LASTS: [&str; 5] = ["last0", "last1", "last2", "last3", "last4"];
const HOOK: [&str; 5] = ["hook0", "hook1", "hook2", "hook3", "hook4"];
const CUFF: [&str; 5] = ["cuff0", "cuff1", "cuff2", "cuff3", "cuff4"];

// ------------------------------------------------------------------------------------------------ what it does by itself

/// What the cuffs do, as if there were somebody in them, `u` seconds into it: wrists, knees, neck, each from where it hangs.
fn dances(what: i32, u: f32, c: f32) -> [Vec3; 5] {
    let mut v = [Vec3::ZERO; 5];
    let env = |a: f32, b: f32| soft((u - a) / 0.8) * soft((b - u) / 0.8);
    match what {
        // on the spot, one knee and then the other, the arms going with them
        1 => { let k = env(0.6, 8.6); let s = (u * 2.6).sin(); v[2] = Vec3::new(0.0, 0.22, -0.16) * s.max(0.0) * k; v[3] = Vec3::new(0.0, 0.22, -0.16) * (-s).max(0.0) * k; v[0] = Vec3::new(0.02, 0.06, 0.18 * s) * k; v[1] = Vec3::new(-0.02, 0.06, -0.18 * s) * k; v[4] = Vec3::Y * 0.025 * (u * 5.2).sin() * k; }
        // it looks at its hand, turns it over, and looks at the other one
        2 => { let (a, b) = (env(0.5, 4.4), env(4.2, 8.4)); v[1] = Vec3::new(-0.26, 0.22 + 0.02 * (u * 7.0).sin(), -0.24) * a; v[0] = Vec3::new(0.26, 0.22 + 0.02 * (u * 7.0).sin(), -0.24) * b; v[4] = Vec3::new(0.05 * a - 0.05 * b, -0.05 * (a + b), -0.06 * (a + b)); }
        // somebody it knows has come in at the back: it waves
        3 => { let k = env(0.6, 7.0); v[1] = Vec3::new(0.02 + 0.10 * (u * 6.0).sin(), 0.62, -0.10) * k; v[4] = Vec3::new(0.03, 0.02, -0.03) * k; }
        // and all at once nobody holds it up any more
        4 => { let k = soft((u - 1.2) / 0.35) * soft((8.6 - u) / 1.6); v = [Vec3::new(0.16, -1.02, -0.10), Vec3::new(-0.10, -1.06, -0.22), Vec3::new(-0.10, -0.40, -0.26), Vec3::new(0.16, -0.52, -0.20), Vec3::new(0.05, -1.02, -0.16)].map(|q| q * k); }
        // it folds its hands, and waits
        _ => { let k = env(0.5, 8.5); v[0] = Vec3::new(0.38, -0.16, -0.14) * k; v[1] = Vec3::new(-0.38, -0.16, -0.14) * k; v[4] = Vec3::new(0.02 * (c * 0.8).sin(), 0.0, 0.0) * k; }
    }
    v
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let b = |x: &str| rig.bone(x);
    let (c, seed) = (n.clock, n.seed as u64 ^ 0x7E);
    let alone = left_alone(n);
    let up = 1.0 - alone;
    let near = since(n.clocks.near, 0.7, 1.4) * alone;
    let t = n.clocks.near.max(0.0);
    let eyes = n.eyes.unwrap_or(Vec3::new(0.3, 1.6, -4.4));
    // (for a quarter of a minute it is all about them. Then it plays on; but now it has somebody to play for)
    let all = near * (1.0 - soft((t - 16.4) / 1.6));
    // ---- whoever is not there practises
    let (j, u) = turn_of(c, 9.4);
    let what = if near > 0.5 && toss(j, seed ^ 3) < 0.4 { 3 } else { (toss(j, seed) * 5.0) as i32 };
    let mut v = dances(what, u, c);
    // what the palm does, and each finger: at the root of it, and at its last joint
    let (mut root, mut last) = ([0.0f32; 5], [0.0f32; 5]);
    let (mut reach, mut lean) = (Vec3::ZERO, 0.0f32);
    if all > 0.0 {
        // ---- to whoever comes in, a bow: one arm out to the side, one across the front, and down. It stays down until it has been seen; then up again; and then it waits, with its hands folded
        let (bow, wait) = (soft((t - 0.3) / 0.9) * soft((4.2 - t) / 1.1), soft((t - 4.4) / 1.0));
        let to = [Vec3::new(-0.30, 0.22, 0.10) * bow + Vec3::new(0.38, -0.16, -0.14) * wait, Vec3::new(-0.42, -0.10, -0.18) * bow + Vec3::new(-0.38, -0.16, -0.14) * wait, Vec3::new(0.0, 0.0, 0.16) * bow, Vec3::ZERO, Vec3::new(0.0, -0.44, -0.44) * bow + Vec3::new(0.0, 0.02, -0.02) * wait];
        for i in 0..5 { v[i] = v[i] * (1.0 - all) + to[i] * all; }
        // ---- one finger, that says: come here
        let call = soft((t - 5.2) / 0.5) * soft((9.0 - t) / 0.5) * all;
        let k = soft((((t - 5.2) * 4.3).sin() + 1.0) * 0.5);
        for i in 0..4 { root[i] -= 20.0 * call; last[i] -= 30.0 * call; }
        root[4] += (26.0 - 34.0 * k) * call;
        last[4] += (12.0 - 74.0 * k) * call;
        // ---- and when nobody comes, it comes itself: out over the lights, with all its fingers spread, as one reaches for something on a shelf. It stops short. It has been told
        let wants = soft((t - 9.7) / 2.6) * soft((16.0 - t) / 1.6) * all;
        reach = Vec3::new((eyes.x * 0.28).clamp(-0.65, 0.65) + 0.02 * stir(c * 7.0, seed ^ 21), -1.30, -1.60 + 0.03 * stir(c * 6.0, seed ^ 22)) * wants;
        lean = 16.0 * wants;
        for i in 0..5 { let feels = 9.0 * stir(c * 3.1, seed ^ (24 + i as u64)); root[i] += (24.0 + feels) * wants; last[i] += (18.0 + feels) * wants; v[i] += Vec3::new(reach.x, -0.52 * wants, reach.z); }
    }
    // (while there is work it hangs higher, folded up, with its elbow out, and drums with its fingers)
    let drums = soft(stir(c * 0.31, seed ^ 33) * 3.0) * up;
    for i in 0..5 {
        let s = seed ^ i as u64;
        let side = [0usize, 4, 1, 3, 2][i] as f32;
        root[i] += (v[i].y * 46.0 * (1.0 - reach.y.abs())).clamp(-16.0, 34.0) * alone + 3.0 * stir(c * 0.8, s ^ 50) - 26.0 * drums * (c * 5.4 - side * 0.8).sin().max(0.0).powi(3) + 6.0 * up;
        last[i] += 4.0 * stir(c * 0.9, s ^ 60) - 10.0 * up;
        p.turn(b(FINGER[i]), Vec3::X, root[i]);
        p.turn(b(LASTS[i]), Vec3::X, last[i]);
        p.slide(b(CUFF[i]), v[i] * alone + Vec3::new(stir(c * 0.5, s), stir(c * 0.4, s ^ 8) * 0.5, stir(c * 0.45, s ^ 9)) * 0.018 + Vec3::Y * 1.50 * up + Vec3::Z * 0.10 * up);
        p.turn(b(CUFF[i]), Vec3::X, 6.0 * stir(c * 0.7, s ^ 10));
    }
    let (l, r) = (v[0].y + v[2].y, v[1].y + v[3].y);
    let calm = 1.0 - (reach.y / 1.3).abs().min(1.0);
    p.slide(b("cross"), Vec3::new((v[0].x + v[1].x) * 0.2, v[4].y * 0.55, v[4].z * 0.5) * alone * calm + reach + Vec3::new(0.0, 0.03 * stir(c * 0.4, seed ^ 32), 0.0) + Vec3::Y * 0.86 * up);
    p.turn(b("cross"), Vec3::X, lean + ((-v[4].z * 60.0 + (v[3].z - v[2].z) * 30.0).clamp(-30.0, 34.0) * calm) * alone + 1.5 * stir(c * 0.5, seed ^ 31));
    p.turn(b("cross"), Vec3::Z, ((r - l) * 26.0).clamp(-24.0, 24.0) * alone * calm + 1.5 * stir(c * 0.6, seed ^ 30));
    let wrist = Spot::On(b("cross"), WRIST.into());
    let comes = Way::With(b("cross"), COMES.into());
    p.reach[rig.arm("master")] = Some(Reach { from: wrist, to: wrist, mix: 1.0, arc: Vec3::ZERO, way: (comes, comes, 1.0), roll: 0.0, open: 0.0, shake: Vec3::ZERO });
    // ---- the face looks down at what its hand does; and then it has seen somebody. The one eye is there first
    let turned = |to: Vec3| { let q = to - Vec3::from(MASK); [(-q.x).atan2(-q.z).to_degrees(), (q.y / q.x.hypot(q.z).max(0.4)).atan().to_degrees()] };
    let (own, you) = (turned(Vec3::from(CROSS) + Vec3::new(v[4].x + 0.5 * (v[1].y - v[0].y), -1.7, -0.6)), turned(eyes));
    let sees = |k: f32| [own[0] + (you[0] - own[0]) * k, own[1] + (you[1] - own[1]) * k];
    let (slow, quick) = (sees(since(n.clocks.near, 1.5, 2.0) * alone), sees(since(n.clocks.near, 0.25, 1.0) * alone));
    let (yaw, pitch) = (slow[0].clamp(-30.0, 30.0) + 2.0 * stir(c * 0.3, seed ^ 90), slow[1].clamp(-26.0, 2.0) + 2.0 * stir(c * 0.37, seed ^ 91));
    p.turn(b("mask"), Vec3::X, pitch);
    p.turn(b("mask"), Vec3::Y, yaw);
    let dart = if stir(c * 1.7, seed ^ 92) > 0.55 { 9.0 } else { 0.0 } * (1.0 - near);
    p.turn(b("eye"), Vec3::X, (quick[1] - pitch).clamp(-24.0, 20.0));
    p.turn(b("eye"), Vec3::Y, (quick[0] - yaw + dart).clamp(-26.0, 26.0));
    // (and it gnaws at what it has in its mouth)
    let gnaws = soft(stir(c * 0.23, seed ^ 93) * 3.0) * (c * 7.0).sin().max(0.0);
    p.turn(b("jaw"), Vec3::X, -3.0 - 7.0 * gnaws - 12.0 * near * soft((t - 0.6) / 0.8) * (1.0 - soft((t - 3.0) / 1.0)) - 1.5 * stir(c * 0.9, seed ^ 94));
    // ---- the hooks sway, with nothing on them; now and then one is wound up a little, and let down
    for i in 0..5 {
        let s = seed ^ (40 + i as u64);
        let (j, u) = turn_of(c + i as f32 * 2.9, 14.0);
        let wound = 0.24 * if toss(j, s) < 0.35 { soft(u / 2.2) * soft((9.0 - u) / 2.6) } else { 0.0 } * alone;
        p.slide(b(HOOK[i]), Vec3::new(0.03 * stir(c * 0.5, s ^ 1), wound, 0.03 * stir(c * 0.45, s ^ 2)));
        p.turn(b(HOOK[i]), Vec3::Y, 40.0 * stir(c * 0.2, s ^ 3) * alone);
        p.turn(b(DRUM[i]), Vec3::X, wound * WINDS);
        p.cords[rig.cord(HOOKWIRE[i])].long = Some(0.0);
        p.cords[rig.cord(CUFFWIRE[i])].long = Some(0.0);
    }
    // ---- footlights: gas, that has never burnt evenly
    let show = 0.50 + 0.55 * near + 0.45 * up;
    for (i, q) in ["foot.l", "foot.r"].into_iter().enumerate() { p.lamp[lamp_of(rig, q)] = show * (0.90 + 0.10 * stir(c * 4.0, seed ^ (60 + i as u64))) * if stir(c * 6.5, seed ^ (62 + i as u64)) > 0.93 { 0.6 } else { 1.0 }; }
    // ---- the dummy looks round to see its own back; its ribs breathe
    let (j, u) = turn_of(c, 12.0);
    p.turn(b("dummy"), Vec3::Y, (toss(j, seed ^ 70) - 0.5) * 120.0 * soft(u / 2.0) * soft((9.0 - u) / 2.0) * alone * (1.0 - near));
    for (q, x) in [("ribs.l", -1.0f32), ("ribs.r", 1.0)] { p.turn(b(q), Vec3::Y, -x * (34.0 + 5.0 * (c * 0.9).sin()) * alone); }
    // ---- the hand holds up one of the arms off the rail, and has it shut its fingers; or measures the air, shoulder to shoulder. When somebody comes, it asks to see theirs
    let (j, u) = turn_of(c, 10.0);
    let there = soft((u - 0.5) / 1.6) * soft((9.0 - u) / 1.6) * alone * (1.0 - near);
    let home = Vec3::new(1.40, 1.92, -0.10);
    let to = if toss(j, seed ^ 80) < 0.5 { Vec3::new(1.55, 2.42, 1.85) } else { Vec3::new(0.30 + 0.40 * (u * 0.9).sin(), 1.55, 0.55) };
    let give = Vec3::new((eyes.x * 0.5 + 0.9).clamp(0.5, 2.0), 1.25, -1.45);
    idles(rig, p, "hand", (to - home) * there + (give - home) * near + Vec3::Y * 0.02 * stir(c * 0.6, seed ^ 81), [-20.0 * there + 52.0 * near, 0.0], 0.35 + 0.35 * soft(stir(c * 0.9, seed ^ 82) * 2.0) + 0.4 * near);
    let (j, u) = turn_of(c + 4.0, 11.0);
    let on = soft((u - 0.5) / 1.4) * soft((8.0 - u) / 1.4) * alone * (1.0 - near) * (toss(j, seed ^ 84) < 0.6) as u8 as f32;
    idles(rig, p, "rivet", (Vec3::new(-0.42, 1.52, 0.92) - Vec3::new(-1.36, 1.95, 0.10)) * on + Vec3::new(0.0, 0.02 * stir(c * 0.5, seed ^ 85), 0.0), [0.0, 18.0 * on], 0.4);
    if on > 0.9 && (3.0..4.4).contains(&u) { p.turn(b("rivet.turns"), Vec3::Y, (u * 900.0).rem_euclid(360.0)); }
    robin::habit(rig, p, n);
    dock::habit(rig, p, n);
}
/// Degrees that a drum turns for a metre of wire.
const WINDS: f32 = 690.0;
const HOOKWIRE: [&str; 5] = ["hook0.wire", "hook1.wire", "hook2.wire", "hook3.wire", "hook4.wire"];
const CUFFWIRE: [&str; 5] = ["cuff0.wire", "cuff1.wire", "cuff2.wire", "cuff3.wire", "cuff4.wire"];

// ------------------------------------------------------------------------------------------------ what it does with somebody

struct Stage { hook: [Id; 5], drum: [Id; 5], cuff: [Id; 5], finger: [Id; 5], last: [Id; 5], cross: Id, carry: Id, mask: Id, jaw: Id, dummy: Id, ribs: [Id; 2], apron: Id, heel: Id, feet: [usize; 2] }
impl Stage {
    fn of(rig: &Rig) -> Stage {
        let b = |n: &str| rig.bone(n);
        Stage {
            hook: HOOK.map(b), drum: DRUM.map(b), cuff: CUFF.map(b), finger: FINGER.map(b), last: LASTS.map(b), cross: b("cross"), carry: b("carry"), mask: b("mask"), jaw: b("jaw"),
            dummy: b("dummy"), ribs: [b("ribs.l"), b("ribs.r")], apron: b("apron"), heel: b("heel"), feet: ["foot.l", "foot.r"].map(|q| lamp_of(rig, q)),
        }
    }
    /// A hook is let down, or wound up, or swings across: to such a place in the room.
    fn hook(&self, s: &mut Score, i: usize, t: f32, secs: f32, p: Vec3, e: Ease) -> f32 {
        let d = p - Vec3::from(HOOKS[i]);
        let was = s.now(self.hook[i], Dof::Y, t);
        s.hum_to(t, secs, "arm.on.mill.hoistmotor", Spot::At(Vec3::new(HOOKS[i][0], FLIES, DRUMS)), [0.4, 0.4], if d.y < was { [1.1, 0.9] } else { [0.9, 1.15] });
        for (a, v) in [(Dof::X, d.x), (Dof::Y, d.y), (Dof::Z, d.z)] { s.go(self.hook[i], a, t, secs, v, e); }
        s.go(self.drum[i], Dof::RX, t, secs, d.y * WINDS, e);
        t + secs
    }
    fn ribs(&self, s: &mut Score, t: f32, secs: f32, open: f32, e: Ease) -> f32 {
        for (b, x) in self.ribs.into_iter().zip([-1.0f32, 1.0]) { if t <= 0.0 && secs <= 0.0 { s.set(b, Dof::RY, -x * open); } else { s.go(b, Dof::RY, t, secs, -x * open, e); } }
        t + secs
    }
    /// Footlights: so bright.
    fn lights(&self, s: &mut Score, t: f32, secs: f32, k: f32) {
        for l in self.feet { s.lamp(l, t, secs, k); }
    }
    /// From then on the great hand does what is written for it.
    fn takes(&self, s: &mut Score, t: f32, secs: f32) {
        for b in [self.cross].into_iter().chain(self.finger).chain(self.last).chain(self.cuff) { s.over_from(b, t, secs); }
    }
    /// The great hand goes there: its palm, turned by so much about x, z and y. What it carries goes along.
    fn palm(&self, s: &mut Score, t: f32, secs: f32, p: Vec3, tilt: [f32; 3], e: Ease) -> f32 {
        // (no farther than the arm goes that it is on)
        let wrist = p + Quat::from_rotation_y(tilt[2].to_radians()) * Quat::from_rotation_x(tilt[0].to_radians()) * Vec3::from(WRIST) - Vec3::from(SHOULDER);
        let p = p - wrist * (1.0 - 2.66 / wrist.length().max(2.66));
        let d = p - Vec3::from(CROSS);
        for b in [self.cross, self.carry] { for (a, v) in [(Dof::X, d.x), (Dof::Y, d.y), (Dof::Z, d.z)] { s.go(b, a, t, secs, v, e); } }
        for (a, v) in [(Dof::RX, tilt[0]), (Dof::RZ, tilt[1]), (Dof::RY, tilt[2])] { s.go(self.cross, a, t, secs, v, e); }
        t + secs
    }
    /// The same, so that the end of its middle finger is there: `rx` how far that points down (minus) or up, `ry` which way.
    fn touch(&self, s: &mut Score, t: f32, secs: f32, at: Vec3, rx: f32, ry: f32, e: Ease) -> f32 {
        self.palm(s, t, secs, at - Quat::from_rotation_y(ry.to_radians()) * Quat::from_rotation_x(rx.to_radians()) * Vec3::from(LAST), [rx, 0.0, ry], e)
    }
    /// One of its fingers, at the root and at the last joint: up, or down (minus).
    fn finger(&self, s: &mut Score, i: usize, t: f32, secs: f32, to: [f32; 2], e: Ease) {
        s.go(self.finger[i], Dof::RX, t, secs, to[0], e);
        s.go(self.last[i], Dof::RX, t, secs, to[1], e);
    }
    /// All of them.
    fn fingers(&self, s: &mut Score, t: f32, secs: f32, to: [f32; 2], e: Ease) {
        for i in 0..5 { self.finger(s, i, t + 0.03 * i as f32, secs, to, e); }
    }
    /// Its wires are drawn up, and what is on them hangs under its fingers, whichever way it is turned.
    fn draws_up(&self, s: &mut Score, rig: &Rig, t: f32, secs: f32, long: f32, rx: f32, ry: f32) {
        for i in 0..5 {
            let tip = Quat::from_rotation_y(ry.to_radians()) * Quat::from_rotation_x(rx.to_radians()) * Quat::from_rotation_y(-FAN[i].to_radians()) * Vec3::from(LAST);
            s.rides(rig, self.cuff[i], t + 0.05 * i as f32, secs, Spot::On(self.carry, tip - Vec3::Y * (long + 0.06 * (i % 3) as f32)), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        }
    }
    /// How the apron hangs from its middle finger, measured from what goes along with the palm.
    fn pinched(&self, rx: f32, ry: f32) -> Spot {
        Spot::On(self.carry, Quat::from_rotation_y(ry.to_radians()) * Quat::from_rotation_x(rx.to_radians()) * Vec3::from(LAST) - Vec3::new(0.0, 0.15, 0.02))
    }
    /// It goes round, not straight through: over there first, and then down and forward (or, the other way, up and back first).
    fn round(&self, s: &mut Score, t: f32, secs: f32, at: Vec3, ry: f32, out: bool) -> f32 {
        let p = at - Quat::from_rotation_y(ry.to_radians()) * Quat::from_rotation_x(PINCH.to_radians()) * Vec3::from(LAST) - Vec3::from(CROSS);
        let (first, then) = ((t, secs * 0.62), (t + secs * 0.34, secs * 0.66));
        let (across, down) = if out { (first, then) } else { (then, first) };
        for b in [self.cross, self.carry] { s.go(b, Dof::X, across.0, across.1, p.x, Ease::Soft); s.go(b, Dof::Y, down.0, down.1, p.y, Ease::Soft); s.go(b, Dof::Z, down.0, down.1, p.z, Ease::Soft); }
        s.go(self.cross, Dof::RX, t, secs * 0.5, PINCH, Ease::Soft);
        s.go(self.cross, Dof::RZ, t, secs * 0.5, 0.0, Ease::Soft);
        s.go(self.cross, Dof::RY, down.0, down.1, ry, Ease::Soft);
        t + secs
    }
    /// It takes the apron off its nail, and brings it round to them: it hangs from two of its fingers, its upper edge there. Says when.
    fn brings(&self, s: &mut Score, rig: &Rig, m: &Hands, t: f32, at: Vec3, ry: f32) -> f32 {
        let nail = Vec3::from(NAIL) + Vec3::new(0.0, 0.15, 0.02);
        self.draws_up(s, rig, t, 0.8, 0.34, PINCH, 0.0);
        self.fingers(s, t, 0.8, [8.0, 0.0], Ease::Soft);
        let q = self.touch(s, t, m.secsish(1.4), nail, PINCH, 0.0, Ease::Soft);
        for i in [2, 3] { self.finger(s, i, q - 0.1, 0.35, [-14.0, -26.0], Ease::Soft); }
        s.sound(q + 0.2, "arm.mill.unhook", Spot::At(nail), 0.5, 1.1);
        s.rides(rig, self.apron, q, 0.05, self.pinched(PINCH, 0.0), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        let secs = m.secsish(2.5);
        let e = self.round(s, q + 0.35, secs, at + Vec3::new(0.0, 0.15, 0.02), ry, true);
        s.rides(rig, self.apron, q + 0.35 + secs * 0.34, secs * 0.66, self.pinched(PINCH, ry), Quat::from_rotation_y((ry * 0.55).to_radians()), Ease::Soft, [0.0; 3]);
        self.draws_up(s, rig, q + 0.35 + secs * 0.34, secs * 0.6, 0.34, PINCH, ry);
        s.sound(e - 0.2, "arm.mill.rustle", Spot::On(self.apron, Vec3::ZERO), 0.5, 1.0);
        e
    }
    /// And hangs it up there again. Says when.
    fn puts_back(&self, s: &mut Score, rig: &Rig, m: &Hands, t: f32) -> f32 {
        let secs = m.secsish(2.6);
        let e = self.round(s, t, secs, Vec3::from(NAIL) + Vec3::new(0.0, 0.15, 0.02), 0.0, false);
        s.rides(rig, self.apron, t, secs * 0.66, self.pinched(PINCH, 0.0), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        self.draws_up(s, rig, t, secs * 0.6, 0.34, PINCH, 0.0);
        s.returns(rig, self.apron, e, 0.05, Ease::Line, [0.0; 3]);
        s.sound(e, "arm.mill.hook", Spot::At(NAIL.into()), 0.5, 1.1);
        for i in [2, 3] { self.finger(s, i, e, 0.3, [10.0, 4.0], Ease::Out); }
        self.palm(s, e + 0.3, 1.4, Vec3::from(CROSS) + Vec3::Y * 0.8, [0.0; 3], Ease::Soft);
        e
    }
    /// It is put on whoever stands there (their chest is at `chest`): over the head, with two fingers, and drawn straight with a third. Says when.
    fn dresses(&self, s: &mut Score, rig: &Rig, m: &Hands, t: f32, chest: Vec3, k: f32) -> f32 {
        let bib = Spot::limb(J::Chest, [0.0, 0.10 * k, -0.135 * k]);
        let top = chest + Vec3::new(0.0, 0.10 * k, -0.135 * k);
        let by = |s: &mut Score, t: f32, secs: f32, at: Vec3| self.touch(s, t, secs, at + Vec3::new(0.0, 0.15, -0.02), PINCH, 80.0, Ease::Soft);
        let (one, two) = (m.secsish(1.1), m.secsish(0.55));
        by(s, t, one, top + Vec3::new(0.0, 0.42, -0.10));
        let q = s.rides(rig, self.apron, t, one, bib.off([0.0, 0.42, -0.10]), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        s.sees(0, t + 0.3, Some(Spot::On(self.apron, Vec3::NEG_Y * 0.3)));
        by(s, q, two, top);
        let q = s.rides(rig, self.apron, q, two, bib, Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        s.sound(q, "arm.mill.rustle", bib, 0.6, 1.0);
        // (and one finger goes down it, to see that it is straight)
        for i in [2, 3] { self.finger(s, i, q, 0.25, [12.0, 4.0], Ease::Out); }
        let q = self.touch(s, q + 0.1, 0.35, top + Vec3::new(0.10, 0.02, -0.10), PINCH, 80.0, Ease::Soft);
        let q = self.touch(s, q, m.secsish(0.7), top + Vec3::new(0.08, -0.52, -0.16), PINCH, 80.0, Ease::Oil);
        self.palm(s, q + 0.1, 1.9, Vec3::from(CROSS) + Vec3::Y * 0.8, [0.0; 3], Ease::Soft);
        self.draws_up(s, rig, q + 0.1, 1.9, 0.34, 0.0, 0.0);
        q
    }
}
/// How steeply its fingers point down when it holds something between them.
const PINCH: f32 = -58.0;
/// Whoever hangs on its wires: which of the five have somebody's joint in them, and how tall they are.
struct Puppet<'a> { g: &'a Stage, is: [bool; 5], k: f32 }
impl Puppet<'_> {
    /// One wrist (0 their left, 1 their right) is drawn there, measured from their chest, outwards; and one sees which finger does it.
    fn arm(&self, s: &mut Score, i: usize, t: f32, p: [f32; 3], secs: f32, e: Ease) -> f32 {
        self.g.finger(s, i, t, secs, [(p[1] * 60.0).clamp(-14.0, 32.0), (p[1] * 26.0).clamp(-12.0, 14.0)], e);
        if !self.is[i] { return t + secs; }
        let x = if i == 0 { -1.0 } else { 1.0 };
        s.pin(0, if i == 0 { J::WristL } else { J::WristR }, t, secs, Spot::limb(J::Chest, [x * p[0] * self.k, p[1] * self.k, p[2] * self.k]), 0.93, e)
    }
    /// To their face, or their hair.
    fn face(&self, s: &mut Score, i: usize, t: f32, p: [f32; 3], secs: f32, e: Ease) -> f32 {
        self.g.finger(s, i, t, secs, [30.0, 12.0], e);
        if !self.is[i] { return t + secs; }
        let x = if i == 0 { -1.0 } else { 1.0 };
        s.pin(0, if i == 0 { J::WristL } else { J::WristR }, t, secs, Spot::limb(J::Head, [x * p[0] * self.k, p[1] * self.k, p[2] * self.k]), 0.93, e)
    }
    fn down(&self, s: &mut Score, t: f32, secs: f32) {
        for i in 0..2 { self.arm(s, i, t, [0.31, -0.33, -0.05], secs, Ease::Soft); }
    }
    /// What one can do with somebody on wires. They look on. Says when it is over.
    fn trick(&self, s: &mut Score, what: usize, t: f32, m: &Hands, at: Spot, over: Vec3) -> f32 {
        let wire = |s: &mut Score, t: f32, high: f32| s.sound(t, "arm.mill.cord", Spot::On(self.g.cross, Vec3::ZERO), 0.45, high);
        wire(s, t, 1.0);
        let free = if self.is[1] { 1 } else { 0 };
        let end = match what {
            // it waves with them
            0 => { let mut t = self.arm(s, free, t, [0.38, 0.46, -0.10], m.secsish(0.35), Ease::Snap); for i in 0..5 { t = self.arm(s, free, t, if i % 2 == 0 { [0.24, 0.50, -0.12] } else { [0.44, 0.42, -0.12] }, 0.24, Ease::Soft); wire(s, t, 1.1); } t }
            // it has them salute
            1 => { let t = self.face(s, free, t, [0.17, 0.15, -0.17], 0.28, Ease::Snap); s.sound(t, "arm.mill.tap", Spot::limb(J::Head, [0.1, 0.15, -0.15]), 0.4, 1.0); t + m.secsish(0.9) }
            // a curtsey
            2 => {
                for i in 0..2 { self.arm(s, i, t, [0.44, -0.16, -0.10], m.secsish(0.5), Ease::Soft); }
                let q = s.stands(0, t + 0.1, m.secsish(0.6), 1.65 * self.k, at, 0.0, 0.15, Ease::Soft);
                self.g.palm(s, t + 0.1, m.secsish(0.6), over - Vec3::Y * 0.15, [-10.0, 0.0, 0.0], Ease::Soft);
                let q = q + m.secsish(0.4);
                self.g.palm(s, q, m.secsish(0.5), over, [0.0; 3], Ease::Soft);
                s.stands(0, q, m.secsish(0.5), 1.65 * self.k, at, 0.0, 0.0, Ease::Soft)
            }
            // it has them slap their own face
            3 => {
                let mut t = self.arm(s, free, t, [0.52, 0.16, -0.16], 0.4, Ease::Soft);
                for i in 0..2 {
                    t = self.face(s, free, t + 0.12, [0.19, 0.06, -0.15], 0.14, Ease::Hit);
                    s.sound(t, "arm.mill.unstick", Spot::limb(J::Face, [0.0; 3]), 0.8, 0.9 + 0.1 * i as f32);
                    s.cue(t, What::Hurt(0.18));
                    s.shows(0, t, 0.5, Feeling::Pain, 0.9);
                    t = self.arm(s, free, t + 0.05, [0.50, 0.14, -0.20], 0.3, Ease::Out);
                }
                t
            }
            // it has them clap
            4 if self.is[0] && self.is[1] => { let mut t = t; for i in 0..4 { for a in 0..2 { self.arm(s, a, t, [0.20, 0.02, -0.34], 0.20, Ease::Soft); } for a in 0..2 { self.arm(s, a, t + 0.20, [0.035, 0.0, -0.36], 0.10, Ease::Hit); } t += 0.30; s.sound(t, "arm.mill.tap", Spot::limb(J::Chest, [0.0, 0.0, -0.36]), 0.5, 1.1 + 0.05 * i as f32); } t }
            // it has them hide their face; and there they are again
            _ => { let mut t = t; for _ in 0..2 { for a in 0..2 { self.face(s, a, t, [0.075, 0.075, -0.25], 0.32, Ease::Soft); } t += 0.32 + m.secsish(0.5); wire(s, t, 1.2); for a in 0..2 { self.arm(s, a, t, [0.44, 0.20, -0.24], 0.22, Ease::Snap); } t += 0.22 + m.secsish(0.45); } t }
        };
        self.down(s, end + 0.1, 0.45);
        end + 0.6
    }
}
/// The bottom of the spine of whoever stands on the dummy; and where a joint of theirs is there.
fn seat_of(k: f32) -> Vec3 { Vec3::new(DUMMY[0], BOARDS + 0.785 * k, DUMMY[2] - 0.02) }
fn joint_of(j: J, k: f32) -> Vec3 { seat_of(k) + match j { J::ShoulderL => Vec3::new(-0.206, 0.381, 0.0), J::ShoulderR => Vec3::new(0.206, 0.381, 0.0), J::HipL => Vec3::new(-0.106, -0.037, 0.0), J::HipR => Vec3::new(0.106, -0.037, 0.0), J::Chest => Vec3::new(0.0, 0.262, 0.0), _ => Vec3::new(0.0, 0.436, 0.0) } * k }

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let g = Stage::of(rig);
    let worn = s.dice.range(0.1, 0.45);
    let m = Hands::new(j.cruel, worn, 1.2 - 0.35 * j.cruel);
    let mut h = [hand(&mut s, rig, "hand"), hand(&mut s, rig, "rivet")];
    g.ribs(&mut s, 0.0, 0.0, 34.0, Ease::Line);
    match j.option { 2 => one_limb(&mut s, rig, j, &g, &m, &mut h), 3 => offers(&mut s, rig, j, &g, &m, &mut h), _ => builds(&mut s, rig, j, &g, &m, &mut h) }
    s.done()
}
/// Bolts at a joint of who 0, with the key; `backwards`: they go in.
#[allow(clippy::too_many_arguments)]
fn bolts(s: &mut Score, rig: &Rig, m: &Hands, q: &mut Hand, at: J, way: Vec3, n: i32, sparks: bool) {
    let joint = Spot::limb(at, [0.0; 3]);
    s.point(q, Way::To(joint), 0.35);
    s.comes_near(q, m, joint, way, 0.30);
    let turns = rig.bone("rivet.turns");
    let a0 = s.dice.range(0.0, TAU);
    for i in 0..n {
        let a = a0 + i as f32 * TAU / n as f32;
        let p = joint.off([a.cos() * 0.05, a.sin() * 0.06, 0.0]);
        let d = way.normalize_or(Vec3::NEG_Z);
        s.to(q, p.off((d * 0.06).into()), m.secsish(0.22), Ease::Soft);
        s.to(q, p.off((d * 0.01).into()), 0.10, Ease::Hit);
        let secs = m.secsish(s.dice.range(0.25, 0.55));
        let e = s.spin(turns, Vec3::Y, q.t, 0.10, 9.0);
        s.spin(turns, Vec3::Y, e + secs, 0.12, 0.0);
        s.hum(q.t, secs, "arm.on.mill.key", p, 0.5, 1.1);
        s.shake(q, secs, 0.004, 26.0);
        s.wait(q, secs);
        s.sound(q.t, "arm.mill.bolt", p, 0.5, 0.9 + 0.08 * i as f32);
        s.cue(q.t, What::Hurt(0.08));
        if sparks { s.fx(q.t - 0.08, 0.14, Fx::Arc, p, (d + Vec3::Y * 0.3).into(), 0.35); }
        s.to(q, p.off((d * 0.10).into()), 0.14, Ease::Out);
    }
    s.to(q, joint.off((way.normalize_or(Vec3::NEG_Z) * 0.30).into()), m.secsish(0.4), Ease::Soft);
}
/// A limb that has been somebody else's has just been given to who 0, and does what it has always done, before anybody has asked it to do anything.
fn remembers(s: &mut Score, p: Part, t: f32, k: f32, m: &Hands) -> f32 {
    let x = p.side();
    let end = p.end();
    let at = |q: [f32; 3]| if p.arm() { Spot::limb(J::Chest, [x * q[0] * k, q[1] * k, q[2] * k]) } else { Spot::limb(J::Seat, [x * q[0] * k, q[1] * k, q[2] * k]) };
    let first = at(if p.arm() { [0.30, -0.24, -0.10] } else { [0.11, -0.69, -0.02] });
    s.pin(0, end, t, 0.35, first, 0.93, Ease::Snap);
    let one = m.secsish(0.30);
    let what = s.dice.below(5);
    let (way, times): (&[[f32; 3]], i32) = if p.arm() {
        match what {
            // it kneads
            0 => (&[[0.12, -0.20, -0.36], [0.12, -0.24, -0.24]], 3),
            // it waves goodbye
            1 => (&[[0.42, 0.28, -0.12], [0.30, 0.30, -0.12]], 3),
            // it drives in a nail
            2 => (&[[0.20, 0.16, -0.24], [0.16, -0.12, -0.34]], 3),
            // it strokes a head that comes up to its waist
            3 => (&[[0.20, -0.10, -0.38], [0.24, -0.18, -0.26]], 2),
            // it counts out money
            _ => (&[[0.08, -0.04, -0.34], [0.20, -0.06, -0.34]], 4),
        }
    } else {
        // (it pedals; or it kicks a ball; or it takes a dance step)
        match what { 0 | 1 => (&[[0.11, -0.52, -0.16], [0.11, -0.66, -0.06]], 4), 2 => (&[[0.12, -0.50, 0.22], [0.10, -0.46, -0.40]], 1), _ => (&[[0.26, -0.62, -0.10], [0.05, -0.62, -0.12]], 2) }
    };
    let mut t = t + 0.4;
    for i in 0..times as usize * way.len() { t = s.pin(0, end, t, one * if what == 2 && i % 2 == 1 { 0.5 } else { 1.0 }, at(way[i % way.len()]), 0.93, if what == 2 && i % 2 == 1 { Ease::Hit } else { Ease::Soft }); if what == 2 && i % 2 == 1 { s.sound(t, "arm.mill.tap", at(way[1]), 0.3, 1.0); } }
    if p.arm() { let side = (x > 0.0) as usize; for i in 0..3 { s.fist(0, side, t - 0.9 + 0.3 * i as f32, 0.2, Some(if i % 2 == 0 { 0.9 } else { 0.1 })); } s.fist(0, side, t + 0.3, 0.3, None); }
    t = s.pin(0, end, t + 0.2, 0.5, first, 0.93, Ease::Soft);
    t
}

/// Out of what there is: a trunk, a head, four limbs; and it gets up and walks.
fn builds(s: &mut Score, rig: &Rig, j: &Job, g: &Stage, m: &Hands, h: &mut [Hand; 2]) {
    let r = robin::Robin::of(rig);
    let d = dock::Dock::of(rig);
    s.shown(d.frame, 0.0, 0.0, false);
    let k = (j.tall / 1.65).clamp(0.8, 1.2);
    let own = j.option == 0;
    let there = |i: usize| j.many & 31 == 0 || j.many >> i & 1 == 1;
    let up = |v: f32| Quat::from_rotation_y(v);
    // ---- they hang in the flies, each on its hook, and turn
    for (i, p) in Part::LIMBS.into_iter().enumerate() { let v = s.dice.range(-1.2, 1.2); if there(i) { s.limb(p, Spot::On(g.hook[i], Vec3::new(0.0, -0.10, 0.0)), up(v)); } else { s.thing(Spot::On(g.hook[i], Vec3::ZERO), Quat::IDENTITY); } }
    let trunk = s.limb(Part::Torso, Spot::On(g.hook[4], Vec3::new(0.0, -0.10 - 0.174 * k, -0.02)), up(0.3));
    let t0 = r.comes(s, rig, j);
    s.sees(0, 0.0, Some(Spot::at([-1.3, 1.4, -2.2])));
    s.say(t0 + 0.2, Voice::Staff, if own { "own" } else { "odd" });
    if j.awake { s.say(t0 + 1.3, Voice::Victim, "here"); }
    g.lights(s, 0.4, 1.5, 1.1);
    // ---- first act: a trunk comes down, and is taken round the waist
    let seat = seat_of(k);
    let chest = joint_of(J::Chest, k);
    let t = g.hook(s, 4, 0.8, m.secsish(2.0), joint_of(J::Neck, k) + Vec3::new(0.0, 0.42, 0.02), Ease::Oil);
    let t = g.hook(s, 4, t, m.secsish(0.8), joint_of(J::Neck, k) + Vec3::new(0.0, 0.10, 0.02), *s.dice.clone().pick(&[Ease::Soft, Ease::Oil, Ease::Notch(2)]));
    s.lay(trunk, t - 0.4, 0.4, Spot::At(chest), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
    let t = s.closes_like_ribs(&[(g.ribs[0], Dof::RY, 0.0), (g.ribs[1], Dof::RY, 0.0)], t - 0.1, m.secsish(0.5));
    s.cue(t, What::Jolt(0.05));
    g.hook(s, 4, t + 0.1, 1.4, Vec3::from(HOOKS[4]), Ease::Soft);
    // ---- the hand takes them by the crown out of their cup, and turns them about: that is what there is
    let hd = &mut h[0];
    hd.t = (t0 + 0.2).max(t - 2.2);
    let crown = |at: Spot| match at { Spot::At(p) => Spot::At(p + Vec3::new(0.0, 0.44, 0.02)), o => o.off([0.0, 0.44, 0.02]) };
    let cup = Vec3::from(CUP);
    s.point(hd, Way::DOWN, 0.6);
    s.open(hd, 0.9, 0.4, Ease::Soft);
    s.to(hd, crown(Spot::At(cup)).off([0.0, 0.26, 0.05]), m.secsish(1.0), Ease::Soft);
    s.to(hd, Spot::limb(J::Head, [0.0, 0.20, 0.0]), m.secsish(0.5), Ease::Stalk);
    s.open(hd, 0.30, 0.3, Ease::Oil);
    s.wait(hd, 0.3);
    let t = r.opens(s, hd.t, true).max(t - 0.6);
    s.power(0, t, 0.06, Some(0.3));
    s.power(0, t + 0.3, 0.4, None);
    s.sound(t, "arm.mill.unplug", rig.at("robin.place"), 0.5, 1.0);
    let t = s.perch(0, t, m.secsish(0.7), Spot::At(cup + Vec3::new(0.0, 0.34, 0.12)), Quat::IDENTITY, Ease::Oil);
    s.go(r.table, Dof::RY, t + 0.2, 1.2, 120.0, Ease::Soft);
    let neck = joint_of(J::Neck, k);
    let show = Vec3::new(0.62, neck.y + 0.10, -0.30);
    let e = s.perch(0, t, m.secsish(1.3), Spot::At(show), up(2.7), Ease::Soft);
    s.sees(0, t + 0.5, Some(Spot::At(chest)));
    if j.awake { s.say(e - 0.1, Voice::Victim, if own { "mine" } else { "whose" }); }
    let t = e + m.secsish(0.9 + 1.2 * j.cruel);
    s.cue(t - 0.5, What::Dread(0.2));
    // ---- and there it goes, and is screwed on
    let t = s.perch(0, t, m.secsish(1.1), Spot::At(neck + Vec3::new(0.0, 0.24, 0.0)), up(TAU), Ease::Soft);
    let t = s.perch(0, t, m.secsish(0.4), Spot::At(neck), up(TAU), Ease::Hit);
    s.sound(t, "arm.mill.socket_turn", Spot::At(neck), 0.8, 0.9);
    s.cue(t, What::Hurt(0.25));
    let turn = 0.5 * s.dice.sign();
    let q = s.perch(0, t, 0.3, Spot::At(neck), up(TAU + turn), Ease::Soft);
    let t = s.perch(0, q, 0.35, Spot::At(neck), up(TAU), Ease::Oil);
    let hk = &mut h[1];
    hk.t = t - 1.1;
    bolts(s, rig, m, hk, J::Neck, Vec3::new(-0.8, 0.25, -0.35), 2, true);
    let fit = hk.t - 0.4;
    s.deed(fit, Deed::Fit(trunk));
    s.whole(0, fit + 0.012);
    s.seat(0, fit, 0.0, Spot::At(seat), Quat::IDENTITY, Ease::Line);
    s.pin(0, J::Chest, fit, 0.02, Spot::At(chest), 1.0, Ease::Line);
    s.fight(0, fit, 0.2, 0.2);
    s.shows(0, fit + 0.1, 1.0, Feeling::Surprise, 0.9);
    s.fx(fit, 0.35, Fx::Crackle, Spot::At(neck), [0.0, 1.0, 0.0], 0.7);
    s.sees(0, fit + 0.2, Some(Spot::At(chest + Vec3::new(0.0, -0.1, -0.35))));
    if j.awake { s.say(fit + 0.8, Voice::Victim, "breath"); }
    let hd = &mut h[0];
    hd.t = fit + 0.3;
    s.open(hd, 0.9, 0.4, Ease::Out);
    s.wait(hd, 0.3);
    s.to(hd, Spot::At(neck + Vec3::new(0.45, 0.55, -0.30)), 0.8, Ease::Soft);
    // ---- second act: the limbs. They see each of them come
    let mut order: Vec<usize> = vec![0, 1, 2, 3];
    s.dice.shuffle(&mut order);
    if s.dice.chance(0.7) { order.sort_by_key(|i| i / 2); }
    let held = s.dice.below(4);
    let mut t = fit + m.secsish(0.9);
    for (c, i) in order.iter().copied().enumerate() {
        let p = Part::LIMBS[i];
        let root = joint_of(p.root(), k);
        let x = p.side();
        // (the feet of the hooks: a hand's breadth outside the joint, so that one sees them go together)
        let before = root + Vec3::new(x * 0.24, 0.16, -0.10);
        s.sees(0, t, Some(Spot::On(g.hook[i], Vec3::NEG_Y * 0.3)));
        let q = g.hook(s, i, t, m.secsish(1.5), before + Vec3::Y * 0.10, *s.dice.clone().pick(&[Ease::Oil, Ease::Soft, Ease::Notch(3)]));
        if !there(i) {
            // ---- the hook comes down, and there is nothing on it
            s.say(q, Voice::Staff, "sold");
            s.sound(q, "arm.mill.chain", Spot::At(before), 0.4, 1.3);
            if j.awake { s.say(q + 1.4, Voice::Victim, "sold"); }
            t = g.hook(s, i, q + m.secsish(1.2 + j.cruel), 1.3, Vec3::from(HOOKS[i]), Ease::Soft) - 0.8;
            continue;
        }
        let turned = s.lay(i as u8, q - 0.6, 0.6, Spot::On(g.hook[i], Vec3::new(0.0, -0.10, 0.0)), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        // the hand takes it by the middle
        let hd = &mut h[0];
        hd.t = hd.t.max(q - 1.0);
        let mid = Spot::Thing(i as u8, Vec3::new(0.0, if p.arm() { -0.24 } else { -0.36 } * k, 0.0));
        s.point(hd, Way::Dir(Vec3::new(-0.70, -0.25, 0.66).normalize()), 0.5);
        s.open(hd, 0.8, 0.2, Ease::Out);
        s.to(hd, mid, m.secsish(0.7), Ease::Soft);
        s.open(hd, 0.12, 0.2, Ease::Hit);
        s.wait(hd, 0.2);
        s.say(turned, Voice::Staff, if own { "yours" } else { "was" });
        // (held against them, and off again: does it go with the hair?)
        let mut q = hd.t.max(q + 0.1);
        if c == held && !own { q = g.hook(s, i, q, 0.5, root + Vec3::new(x * 0.05, 0.10, -0.06), Ease::Soft); q = g.hook(s, i, q + m.secsish(0.6), 0.6, before + Vec3::new(x * 0.14, 0.04, -0.12), Ease::Soft) + m.secsish(0.3); s.say(q - 0.4, Voice::Staff, "colour"); }
        // on it goes
        let q = g.hook(s, i, q, m.secsish(0.6), root + Vec3::Y * 0.10, *s.dice.clone().pick(&[Ease::Soft, Ease::Hit, Ease::Oil]));
        s.sound(q, "arm.mill.clamp", Spot::At(root), 0.6, 1.0);
        s.cue(q, What::Hurt(0.2));
        s.lay(i as u8, q - 0.25, 0.25, Spot::At(root), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        let hk = &mut h[1];
        hk.t = hk.t.max(q - 0.7);
        let from = Vec3::new(if x < 0.0 { -0.55 } else { 0.05 }, 0.35, -0.85);
        let n = s.dice.int(2, 4);
        bolts(s, rig, m, hk, p.root(), from, n, true);
        let fit = hk.t - 0.35;
        s.deed(fit, Deed::Fit(i as u8));
        s.fx(fit, 0.25, Fx::Crackle, Spot::At(root), [0.0, 0.0, -1.0], 0.7);
        s.shows(0, fit, 0.5, *s.dice.clone().pick(&[Feeling::Pain, Feeling::Surprise]), 0.8);
        s.cue(fit, What::Hurt(0.25));
        // (the hook is not wanted any more)
        g.hook(s, i, fit + 0.1, 1.2, Vec3::from(HOOKS[i]) + Vec3::Y * 0.4, Ease::Soft);
        let hd = &mut h[0];
        hd.t = fit;
        s.open(hd, 0.8, 0.2, Ease::Out);
        s.wait(hd, 0.15);
        s.to(hd, Spot::At(Vec3::new(1.05, 1.75, -0.15)), 0.7, Ease::Soft);
        // ---- it is somebody's: it goes on with what it was at
        s.sees(0, fit + 0.2, Some(Spot::limb(p.end(), [0.0, -0.05, 0.0])));
        if own { let v = s.pin(0, p.end(), fit + 0.2, 0.4, Spot::limb(if p.arm() { J::Chest } else { J::Seat }, [x * if p.arm() { 0.34 } else { 0.12 } * k, if p.arm() { -0.10 } else { -0.60 } * k, -0.16 * k]), 1.0, Ease::Soft); if p.arm() { let f = (x > 0.0) as usize; s.fist(0, f, v, 0.3, Some(1.0)); s.fist(0, f, v + 0.6, 0.3, Some(0.0)); s.fist(0, f, v + 1.1, 0.2, None); } t = s.pin(0, p.end(), v + 0.8, 0.5, Spot::limb(if p.arm() { J::Chest } else { J::Seat }, [x * if p.arm() { 0.30 } else { 0.11 } * k, if p.arm() { -0.28 } else { -0.69 } * k, 0.0]), 1.0, Ease::Soft); if c == 0 && j.awake { s.say(v, Voice::Victim, "again_mine"); } }
        else { t = remembers(s, p, fit + 0.2, k, m); if j.awake { s.say(fit + 0.9, Voice::Victim, if p.arm() { "hand" } else { "leg" }); } s.say(t - 0.3, Voice::Staff, "remembers"); }
        t -= m.secsish(0.3);
    }
    // ---- one leg is longer: something is put under the other
    let legs = there(2) && there(3);
    let short = if s.dice.chance(0.5) { J::AnkleL } else { J::AnkleR };
    if !own && legs {
        let hd = &mut h[0];
        hd.t = hd.t.max(t - 0.4);
        let heel = Spot::On(g.heel, Vec3::new(0.0, 0.05, 0.0));
        s.say(hd.t + 0.5, Voice::Staff, "heel");
        s.point(hd, Way::DOWN, 0.5);
        s.to(hd, heel.off([0.0, 0.03, 0.0]), m.secsish(0.9), Ease::Soft);
        s.open(hd, 0.10, 0.2, Ease::Hit);
        s.wait(hd, 0.2);
        let q = s.rides(rig, g.heel, hd.t, m.secsish(0.9), Spot::limb(short, [0.0, -0.105 * k, -0.02]), Quat::IDENTITY, Ease::Soft, [0.0, 0.12, -0.15]);
        for _ in 0..2 { s.sound(q, "arm.mill.tap", Spot::On(g.heel, Vec3::ZERO), 0.5, 0.8); }
        hd.t = q;
        s.open(hd, 0.8, 0.2, Ease::Out);
        s.wait(hd, 0.2);
        s.home(hd, 0.9);
        t = q + 0.2;
    }
    let hk = &mut h[1];
    s.home(hk, 1.0);
    let hd = &mut h[0];
    hd.t = hd.t.max(t - 0.2);
    s.home(hd, 1.0);
    // ---- third act. All of it is there. It is switched on
    let mut t = t + 0.4;
    // (whoever has both their hands again has to see whether they know each other)
    if own && there(0) && there(1) {
        for (w, x) in [(J::WristL, -1.0f32), (J::WristR, 1.0)] { s.pin(0, w, t, 0.6, Spot::limb(J::Chest, [x * 0.060 * k, -0.06 * k, -0.27 * k]), 0.93, Ease::Soft); }
        s.sees(0, t + 0.2, Some(Spot::limb(J::Chest, [0.0, -0.06, -0.27])));
        s.shows(0, t + 0.5, 1.2, Feeling::Joy, 0.8);
        t += m.secsish(1.5);
        for (w, x) in [(J::WristL, -1.0f32), (J::WristR, 1.0)] { s.pin(0, w, t, 0.5, Spot::limb(J::Chest, [x * 0.31 * k, -0.33 * k, -0.04]), 0.93, Ease::Soft); }
        t += 0.4;
    }
    g.palm(s, 0.0, 0.02, over(k, DUMMY[2], 4.36), [0.0; 3], Ease::Line);
    g.takes(s, t - 1.6, 1.3);
    s.heeds(g.mask, t - 1.4, 1.0, Some(Spot::limb(J::Head, [0.0; 3])), 26.0, 0.0);
    // (it takes a breath, and spreads its fingers)
    g.fingers(s, t - 0.6, 0.4, [22.0, 16.0], Ease::Soft);
    g.fingers(s, t, 0.07, [-24.0, -30.0], Ease::Snap);
    g.palm(s, t, 0.10, over(k, DUMMY[2], 4.28), [-8.0, 0.0, 0.0], Ease::Hit);
    s.go(g.jaw, Dof::RX, t - 0.5, 0.4, -14.0, Ease::Soft);
    s.go(g.jaw, Dof::RX, t, 0.08, 0.0, Ease::Hit);
    s.sees(0, t - 0.2, Some(audience(j)));
    s.fx(t, 0.5, Fx::Crackle, Spot::At(chest), [0.0, 0.0, -1.0], 1.4);
    s.sound(t, "arm.mill.relay", Spot::At(chest), 0.9, 0.8);
    s.power(0, t, 0.05, Some(2.0));
    s.power(0, t + 0.25, 0.5, Some(1.0));
    s.power(0, t + 1.0, 0.1, None);
    s.fight(0, t, 0.05, 1.0);
    s.fight(0, t + 0.8, 0.8, 0.3);
    s.cue(t, What::Hurt(0.6));
    s.deed(t + 0.1, Deed::Wake);
    g.lights(s, t, 0.3, 1.7);
    g.lights(s, t + 0.8, 1.0, 1.35);
    let t = walks_on_wires(s, rig, j, g, m, &mut h[0], k, [there(0), there(1), legs, legs, true], t + m.secsish(1.0), !own);
    // ---- at the brass line: a hand goes up that has never been here, and lays a lock straight on a head that it has never touched
    let which = if there(1) { Some((J::WristR, 1.0f32)) } else if there(0) { Some((J::WristL, -1.0)) } else { None };
    let mut t = t;
    s.sees(0, t, Some(Spot::at([-1.30, 1.32, -1.98])));
    // (whoever is taken on has something held out to them meanwhile)
    let comes = if own { t } else { g.brings(s, rig, m, t - 0.6, Vec3::new(0.70, BOARDS + 1.62 * k, -1.50), 58.0) };
    if let Some((w, x)) = which {
        t += m.secsish(0.5);
        let hair = |o: [f32; 3]| Spot::limb(J::Head, [x * o[0] * k, o[1] * k, o[2] * k]);
        let q = s.pin(0, w, t, 0.8, hair([0.24, 0.06, -0.16]), 0.93, Ease::Soft);
        let q = s.pin(0, w, q, 0.5, hair([0.17, 0.15, -0.13]), 0.93, Ease::Soft);
        let q = s.pin(0, w, q, 0.6, hair([0.22, 0.02, -0.06]), 0.93, Ease::Soft);
        if j.awake { s.say(q - 0.6, Voice::Victim, if own { "back" } else { "hair" }); }
        s.shows(0, q - 0.3, 0.9, if own { Feeling::Joy } else { Feeling::Surprise }, 0.8);
        // (whose hand it is can be seen from where it goes on to: to somebody shorter, who is not there)
        let q = if own { q } else { let v = s.pin(0, w, q + 0.2, 0.6, Spot::limb(J::Chest, [x * 0.16 * k, -0.16 * k, -0.38 * k]), 0.93, Ease::Soft); s.sees(0, q + 0.4, Some(Spot::limb(w, [0.0; 3]))); let v = s.pin(0, w, v, 0.4, Spot::limb(J::Chest, [x * 0.20 * k, -0.24 * k, -0.30 * k]), 0.93, Ease::Soft); s.pin(0, w, v, 0.4, Spot::limb(J::Chest, [x * 0.16 * k, -0.16 * k, -0.38 * k]), 0.93, Ease::Soft) };
        t = s.pin(0, w, q + 0.3, 0.7, Spot::limb(J::Chest, [x * 0.32 * k, -0.34 * k, 0.0]), 0.93, Ease::Soft);
    }
    s.say(t, Voice::Staff, if own { "fetched" } else { "hired" });
    if !own { t = g.dresses(s, rig, m, comes.max(t - 0.3), Vec3::new(0.0, BOARDS + (0.766 + 0.262) * k, LINE + 0.02), k); }
    s.deed(t, Deed::Serve(own as u8 ^ 1));
    s.sound(t + 0.2, "arm.mill.clip", Spot::At(Vec3::new(0.0, 1.0, LINE)), 0.8, 1.0);
    s.heeds(g.mask, t, 1.0, None, 26.0, 0.0);
    leaves(s, j, g, m, k, legs, t + 0.4, if own { "home" } else { "works" }, !own);
}

/// Where the palm is when what hangs from it stands so far along the boards.
fn over(k: f32, z: f32, y: f32) -> Vec3 { Vec3::new(0.0, y + (k - 1.0) * 0.5, z + 0.42) }
/// Where whoever stands at the desk has their eyes; or whoever would, if there were somebody.
fn audience(j: &Job) -> Spot { Spot::At(if j.at.z < -1.2 { j.at } else { Vec3::new(0.3, 1.55, -4.4) }) }

/// The ruffs are put round wrists, knees and neck; the ribs let go; and for the first steps it is the great hand that walks. Then the wires go slack, and it has to be done by whoever it is.
#[allow(clippy::too_many_arguments)]
fn walks_on_wires(s: &mut Score, rig: &Rig, j: &Job, g: &Stage, m: &Hands, hd: &mut Hand, k: f32, is: [bool; 5], t: f32, limps: bool) -> f32 {
    let on = [Spot::limb(J::WristL, [0.0; 3]), Spot::limb(J::WristR, [0.0; 3]), Spot::limb(J::KneeL, [0.0, 0.03, -0.02]), Spot::limb(J::KneeR, [0.0, 0.03, -0.02]), Spot::limb(J::Neck, [0.0, 0.015, 0.0])];
    let legs = is[2];
    let p = Puppet { g, is, k };
    let you = audience(j);
    // ---- down it comes, over them; and whatever hangs from it finds its place
    g.palm(s, t, m.secsish(1.3), over(k, DUMMY[2], 3.75), [0.0; 3], Ease::Oil);
    g.fingers(s, t, 0.7, [4.0, 0.0], Ease::Soft);
    s.sees(0, t, Some(Spot::On(g.cross, Vec3::ZERO)));
    s.shows(0, t + 0.3, 1.6, Feeling::Fear, 0.8);
    s.say(t + 0.4, Voice::Staff, "wires");
    for (i, c) in g.cuff.into_iter().enumerate() {
        let at = t + 0.5 + 0.22 * ((i * 3) % 5) as f32;
        if is[i] { s.rides(rig, c, at, 0.5, on[i], Quat::IDENTITY, Ease::Snap, [0.0, 0.05, -0.08]); s.sound(at + 0.5, "arm.mill.cuff", on[i], 0.4, 1.0 + 0.06 * i as f32); }
        else { s.rides(rig, c, at, 0.5, Spot::On(g.last[i], Vec3::new(0.0, -0.55, -0.24)), Quat::IDENTITY, Ease::Soft, [0.0; 3]); }
    }
    let mut t = t + m.secsish(2.1);
    g.ribs(s, t, 0.7, 62.0, Ease::Soft);
    s.sound(t + 0.1, "arm.mill.unlatch", Spot::On(g.dummy, Vec3::Y), 0.6, 0.9);
    s.pin(0, J::Chest, t, 0.4, Spot::At(joint_of(J::Chest, k)), 0.0, Ease::Soft);
    if legs { s.stands(0, t, 0.5, 1.65 * k, Spot::At(Vec3::new(0.0, BOARDS, DUMMY[2] - 0.02)), 0.0, 0.0, Ease::Soft); }
    // ---- one arm, the other arm: it is tried whether everything is on
    let first = s.dice.below(2);
    for (c, i) in [first, 1 - first].into_iter().enumerate() {
        let x = if i == 0 { 1.0f32 } else { -1.0 };
        g.palm(s, t, 0.35, over(k, DUMMY[2], 3.80), [0.0, x * -14.0, 0.0], Ease::Snap);
        p.arm(s, i, t, [0.38, 0.28, -0.12], 0.38, Ease::Snap);
        s.sound(t + 0.2, "arm.mill.cord", Spot::On(g.cross, Vec3::ZERO), 0.5, 1.0 + 0.1 * c as f32);
        s.sees(0, t + 0.1, Some(Spot::limb(if i == 0 { J::WristL } else { J::WristR }, [0.0; 3])));
        t += m.secsish(0.70);
        p.arm(s, i, t, [0.31, -0.32, -0.05], 0.35, Ease::Drop);
        t += 0.30;
    }
    g.palm(s, t, 0.4, over(k, DUMMY[2], 3.75), [0.0; 3], Ease::Soft);
    if j.awake { s.say(t, Voice::Victim, "wires"); }
    s.sees(0, t + 0.2, Some(you));
    t += 0.4;
    if !legs {
        // ---- there is nothing to walk with: it is carried out over the plank, and its arms do the walking
        let z = LINE + 0.02;
        let secs = m.secsish(4.2);
        let y = seat_of(k).y + 0.10;
        s.seat(0, t, 0.6, Spot::At(Vec3::new(0.0, y, DUMMY[2] - 0.1)), Quat::IDENTITY, Ease::Soft);
        s.seat(0, t + 0.6, secs, Spot::At(Vec3::new(0.0, y, z)), Quat::IDENTITY, Ease::Soft);
        g.palm(s, t + 0.6, secs, over(k, z, 3.80), [4.0, 0.0, 0.0], Ease::Soft);
        for i in 0..6 { let u = t + 0.6 + secs * i as f32 / 6.0; p.arm(s, i % 2, u, [0.22, -0.10, -0.34], 0.35, Ease::Soft); p.arm(s, 1 - i % 2, u, [0.30, -0.24, 0.06], 0.35, Ease::Soft); }
        t += 0.6 + secs + 0.3;
        if j.cruel > 0.4 { let what = [0, 1, 5][s.dice.below(3)]; s.say(t, Voice::Staff, "show"); t = p.trick(s, what, t, m, you, over(k, z, 3.80)); }
        return t;
    }
    // ---- step; step; that is the hand, and one sees it. The knees are drawn up far too high, and the arms, now the one and now the other
    let zs = [DUMMY[2] - 0.02, 0.56, 0.18, -0.22, -0.64, -1.06, -1.48, LINE + 0.02];
    let at = |i: usize| (Spot::At(Vec3::new(0.0, BOARDS, zs[i])), 0.0f32);
    let puppet = s.dice.int(3, 4) as usize;
    let one = m.secsish(0.95);
    s.fight(0, t, 0.3, 0.12);
    for i in 1..=puppet {
        let x = if i % 2 == 0 { 1.0f32 } else { -1.0 };
        g.palm(s, t, one * 0.45, over(k, zs[i] + 0.08, 3.81), [6.0, x * 9.0, 0.0], Ease::Snap);
        g.palm(s, t + one * 0.45, one * 0.5, over(k, zs[i], 3.74), [0.0; 3], Ease::Soft);
        let hi = (i % 2 == 0) as usize;
        p.arm(s, hi, t, [0.24, 0.10, -0.34], one * 0.4, Ease::Snap);
        p.arm(s, 1 - hi, t, [0.33, -0.26, 0.10], one * 0.4, Ease::Soft);
        for n in 0..2 { g.finger(s, 2 + n, t, one * 0.4, [if n == hi { 30.0 } else { -8.0 }, 0.0], Ease::Snap); g.finger(s, 2 + n, t + one * 0.45, one * 0.4, [4.0, 0.0], Ease::Soft); }
        s.sound(t, "arm.mill.cord", Spot::On(g.cross, Vec3::ZERO), 0.5, 0.95 + 0.05 * i as f32);
        t = s.walks(0, t, 1.65 * k, &[at(i - 1), at(i)], one) + 0.05;
        s.sound(t - 0.25, "arm.mill.sole", at(i).0, 0.5, if limps && i % 2 == 0 { 0.8 } else { 1.0 });
        // ---- and here, where the light is best, it plays with them for a while: who works it is not in a hurry, or is not that sort of person
        if i == puppet - 1 && j.cruel > 0.38 {
            let mut all = vec![0usize, 1, 2, 3, 4, 5];
            s.dice.shuffle(&mut all);
            all.truncate(1 + (j.cruel * 2.2) as usize);
            s.say(t - 0.2, Voice::Staff, "show");
            p.down(s, t, 0.3);
            t += 0.35;
            for (c, w) in all.into_iter().enumerate() {
                t = p.trick(s, w, t, m, at(i).0, over(k, zs[i], 3.74));
                if c == 0 && j.awake { s.say(t - 0.9, Voice::Victim, "shown"); }
            }
        }
    }
    // ---- and now nobody holds them. The wires go slack
    s.say(t + 0.1, Voice::Staff, if j.cruel < 0.35 { "holds" } else { "alone" });
    p.down(s, t, 0.5);
    for (i, c) in g.cuff.into_iter().enumerate() { if is[i] {
        let t0 = t + 0.15 + 0.12 * i as f32;
        s.rides(rig, c, t0, 0.35, on[i].off([0.0, -0.03, -0.12]), Quat::from_rotation_x(0.5), Ease::Out, [0.0; 3]);
        s.rides(rig, c, t0 + 0.35, 0.8, Spot::On(g.carry, Quat::from_rotation_y(-FAN[i].to_radians()) * Vec3::new(0.0, -1.0 - 0.05 * (i % 3) as f32, -0.66)), Quat::IDENTITY, Ease::Soft, [0.0, 0.0, -0.10]);
        s.sound(t0, "arm.mill.unclip", on[i], 0.4, 1.2);
    } }
    g.palm(s, t + 0.9, 1.7, over(k, zs[puppet] + 0.10, 4.40), [0.0; 3], Ease::Soft);
    g.fingers(s, t + 0.9, 1.0, [10.0, -8.0], Ease::Soft);
    s.fight(0, t + 0.3, 0.3, 0.6);
    s.sees(0, t + 0.2, Some(Spot::At(Vec3::new(0.0, BOARDS, zs[puppet] - 0.5))));
    s.sees(0, t + 1.4, Some(you));
    // (they sway)
    for i in 0..2 { let e = s.seat(0, t + 0.4 + 0.5 * i as f32, 0.45, Spot::At(Vec3::new(if i == 0 { 0.05 } else { -0.03 }, BOARDS + (0.766 - 0.02) * k, zs[puppet])), Quat::from_rotation_z(if i == 0 { -0.05 } else { 0.04 }), Ease::Soft); let _ = e; }
    t += m.secsish(1.5 + 0.7 * j.cruel);
    let slow = m.secsish(0.80);
    let kind = j.cruel < 0.35 && is[1];
    let swings = |s: &mut Score, i: usize, t: f32, one: f32| { let hi = (i % 2 == 0) as usize; p.arm(s, hi, t, [0.32, -0.26, -0.14], one * 0.6, Ease::Soft); if !(kind && hi == 0) { p.arm(s, 1 - hi, t, [0.32, -0.30, 0.08], one * 0.6, Ease::Soft); } };
    // ---- whoever runs it goes along beside them, and has them by the hand
    if kind {
        hd.t = hd.t.max(t - 1.4);
        let palm = Spot::limb(J::WristR, [0.03, -0.07, 0.0]);
        s.point(hd, Way::Dir(Vec3::new(-0.75, 0.10, -0.65).normalize()), 0.6);
        s.open(hd, 0.75, 0.3, Ease::Soft);
        s.to(hd, palm.off([0.14, 0.0, 0.08]), m.secsish(0.8), Ease::Soft);
        s.to(hd, palm, m.secsish(0.35), Ease::Stalk);
        s.open(hd, 0.35, 0.3, Ease::Soft);
        s.fight(0, t, 0.5, 0.2);
    }
    // (and one in three of the others goes down on a knee, and is picked up like a kitten, and has to do it again)
    let falls = !kind && s.dice.chance(0.35 + 0.15 * limps as u8 as f32 + 0.2 * j.cruel);
    for i in puppet + 1..zs.len() {
        if falls && i == puppet + 2 {
            let ground = at(i - 1).0;
            let down = Vec3::new(0.0, BOARDS, zs[i - 1]);
            s.cue(t, What::Jolt(0.08));
            let q = s.seat(0, t, 0.35, Spot::At(down + Vec3::new(0.05, 0.40 * k, 0.06)), Quat::from_rotation_x(-0.30), Ease::Drop);
            for (n, x) in [(J::AnkleL, -1.0f32), (J::AnkleR, 1.0)] { s.pin(0, n, t, 0.35, Spot::At(down + Vec3::new(x * 0.12, 0.07, 0.30 - 0.22 * x)), 0.9, Ease::Drop); }
            for (n, i, x) in [(J::WristL, 0, -1.0f32), (J::WristR, 1, 1.0)] { if is[i] { s.pin(0, n, t, 0.35, Spot::At(down + Vec3::new(x * 0.24, 0.14, -0.34)), 0.9, Ease::Drop); } }
            s.sound(q, "arm.mill.tumble", ground, 0.7, 1.2);
            s.fight(0, q, 0.3, 1.0);
            s.sees(0, q + 0.4, Some(you));
            if j.awake { s.say(q + 0.3, Voice::Victim, "fall"); }
            s.say(q + 1.2, Voice::Staff, "up");
            // out of the flies come two fingers
            let w = q + m.secsish(0.9 + 0.9 * j.cruel);
            let nape = down + Vec3::new(0.03, 0.84 * k, 0.10);
            g.fingers(s, w - 1.0, 0.5, [16.0, 14.0], Ease::Soft);
            let e = g.touch(s, w - 1.0, 1.2, nape + Vec3::new(0.0, 0.05, 0.05), -52.0, 0.0, Ease::Soft);
            g.finger(s, 4, e, 0.3, [-4.0, -26.0], Ease::Soft);
            g.finger(s, 2, e, 0.3, [-20.0, -30.0], Ease::Soft);
            g.finger(s, 3, e, 0.3, [-20.0, -30.0], Ease::Soft);
            s.sound(e + 0.3, "arm.mill.finger", Spot::At(nape), 0.7, 0.8);
            s.shows(0, e + 0.2, 1.0, Feeling::Fear, 1.0);
            let secs = m.secsish(0.9);
            let high = g.touch(s, e + 0.35, secs * 0.7, down + Vec3::new(0.03, (0.766 + 0.50) * k + 0.10, 0.10), -52.0, 0.0, Ease::Oil);
            // (their feet leave the ground for a moment)
            s.seat(0, e + 0.35, secs * 0.7, Spot::At(down + Vec3::Y * (0.766 + 0.10) * k), Quat::from_rotation_z(0.05), Ease::Oil);
            for (n, x) in [(J::AnkleL, -1.0f32), (J::AnkleR, 1.0)] { s.pin(0, n, e + 0.35, 0.25, Spot::At(down + Vec3::new(x * 0.10, 0.12, 0.05)), 0.4, Ease::Soft); }
            p.down(s, e + 0.4, 0.5);
            g.touch(s, high + 0.15, 0.35, down + Vec3::new(0.03, (0.766 + 0.42) * k + 0.05, 0.11), -52.0, 0.0, Ease::Soft);
            let e = s.stands(0, high + 0.15, 0.35, 1.65 * k, ground, 0.0, 0.0, Ease::Soft);
            g.fingers(s, e + 0.1, 0.4, [14.0, 6.0], Ease::Out);
            g.palm(s, e + 0.35, 1.6, over(k, zs[i] + 0.2, 4.40), [0.0; 3], Ease::Soft);
            t = e + 0.8;
        }
        swings(s, i, t, slow);
        // (whoever has one leg longer goes like this)
        let one = slow * if limps { [0.72, 1.35][i % 2] } else { 1.0 };
        t = s.walks(0, t, 1.65 * k, &[at(i - 1), at(i)], one) + s.dice.range(0.0, 0.20);
        s.sound(t - 0.2, "arm.mill.sole", at(i).0, 0.5, if limps && i % 2 == 0 { 0.75 } else { 1.0 });
        if kind && i == zs.len() - 2 {
            // (the last of it they do by themselves)
            hd.t = t - 0.3;
            s.open(hd, 0.9, 0.2, Ease::Out);
            s.wait(hd, 0.15);
            s.to(hd, Spot::At(Vec3::new(0.95, 1.55, -0.95)), 0.6, Ease::Soft);
            p.arm(s, 1, t - 0.2, [0.32, -0.30, -0.05], 0.5, Ease::Soft);
        }
    }
    s.sound(t, "arm.mill.bell_one", Spot::At(Vec3::new(0.0, BOARDS, LINE)), 0.5, 1.4);
    s.say(t + 0.1, Voice::Staff, "line");
    s.fight(0, t, 0.5, 0.25);
    t + 0.3
}

/// Down the step and away, on whatever feet they have.
#[allow(clippy::too_many_arguments)]
fn leaves(s: &mut Score, j: &Job, g: &Stage, m: &Hands, k: f32, legs: bool, t: f32, say: &'static str, limps: bool) {
    if j.awake { s.say(t + 0.6, Voice::Victim, say); }
    s.sees(0, t, None);
    g.lights(s, t, 2.0, 0.9);
    let e = if legs {
        let way = [(0.0f32, BOARDS, LINE, 0.0f32), (-0.10, BOARDS, LINE + 0.02, 58.0), (-0.54, 0.15, LINE + 0.02, 90.0), (-1.02, 0.0, LINE + 0.10, 90.0), (-1.55, 0.0, -1.76, 90.0), (-2.02, 0.0, -1.72, 90.0), (-2.48, 0.0, -1.70, 90.0), (-2.92, 0.0, -1.70, 90.0)].map(|(x, y, z, d)| (Spot::At(Vec3::new(x, y, z)), d));
        let mut t = t;
        for i in 1..way.len() {
            for (w, x) in [(J::WristL, -1.0f32), (J::WristR, 1.0)] { if s.pinned(0, w).is_some() { let f = if (i % 2 == 0) == (x > 0.0) { -0.16 } else { 0.06 }; s.pin(0, w, t, 0.4, Spot::limb(J::Chest, [x * 0.30 * k, -0.34 * k, f * k]), 1.0, Ease::Soft); } }
            t = s.walks(0, t, 1.65 * k, &way[i - 1..=i], m.secsish(0.62) * if limps { [0.75, 1.3][i % 2] } else { 1.0 });
            s.sound(t - 0.2, "arm.mill.sole", way[i].0, 0.45, if limps && i % 2 == 0 { 0.75 } else { 1.0 });
        }
        t
    } else {
        // (on the hook, by the collar)
        let y = seat_of(k).y + 0.10;
        let q = g.hook(s, 4, t - 0.8, 1.2, Vec3::new(0.0, y + 0.56 * k, LINE), Ease::Soft);
        let e = s.seat(0, q + 0.1, m.secsish(2.6), Spot::At(Vec3::new(-2.92, y - 0.1, -1.70)), Quat::from_rotation_y(1.57), Ease::Soft);
        g.hook(s, 4, q + 0.1, m.secsish(2.6), Vec3::new(-2.92, y + 0.46 * k, -1.70), Ease::Soft);
        e
    };
    s.deed(e, Deed::Pass(1));
    s.end(e + 0.05);
    if !legs { g.hook(s, 4, e + 0.1, 1.5, Vec3::from(HOOKS[4]), Ease::Soft); }
}

/// Somebody has come for a new hand.
fn one_limb(s: &mut Score, rig: &Rig, j: &Job, g: &Stage, m: &Hands, h: &mut [Hand; 2]) {
    let d = dock::Dock::of(rig);
    s.shown(rig.bone("robin.cup"), 0.0, 0.0, false);
    let asked = Part::LIMBS[j.kind as usize & 3];
    let p = if j.has & asked.bit() == 0 { asked } else { Part::LIMBS.into_iter().find(|p| j.has & p.bit() == 0).unwrap_or(asked) };
    let has = j.has & p.bit() != 0;
    let k = j.tall / 1.65;
    let x = p.side();
    let i = Part::LIMBS.iter().position(|q| *q == p).unwrap_or(0);
    let new = s.limb(p, Spot::On(g.hook[i], Vec3::new(0.0, -0.10, 0.0)), Quat::from_rotation_y(0.7));
    let t = d.comes(s, rig, j);
    g.lights(s, 0.5, 1.5, 1.2);
    let t = d.lowers(s, t + 0.2, 2.2, dock::DROP);
    s.say(t - 0.8, Voice::Staff, "limb");
    if j.awake && has { s.say(t + 0.4, Voice::Victim, "limb"); }
    let (one, two) = h.split_at_mut(1);
    let (hd, hk) = (&mut one[0], &mut two[0]);
    let root = p.root();
    let mut t = t + 0.3;
    let from = Vec3::new(if x < 0.0 { -0.6 } else { 0.1 }, 0.35, -0.85);
    if has {
        // ---- the old one: undone, held, and shown them once more
        let old = s.thing(Spot::Limb(root, Vec3::ZERO), Quat::IDENTITY);
        let mid = Spot::limb(p.mid(), [0.0; 3]);
        hd.t = t - 0.6;
        s.sees(0, hd.t, Some(Spot::On(rig.arms[hd.arm].tool, Vec3::ZERO)));
        s.point(hd, Way::To(mid), 0.4);
        s.comes_near(hd, m, mid, Vec3::new(x.max(0.1), -0.1, -0.7), 0.34);
        s.grips(hd, m, mid);
        hk.t = hd.t - 1.0;
        let n = s.dice.int(3, 4) as usize;
        s.undoes(rig, hk, m, Spot::limb(root, [0.0; 3]), from, n, 0.06);
        s.meet(&mut [hd, hk]);
        s.home(hk, 0.8);
        if j.awake { s.say(hd.t, Voice::Victim, "old"); }
        s.tears(rig, hd, m, p, old, Vec3::new(x, -0.4, -0.3));
        s.point(hd, Way::Dir(Vec3::new(0.2, -0.9, 0.3).normalize()), 0.7);
        s.to(hd, Spot::At(Vec3::new(1.7, 1.55, 0.5)), m.secsish(1.0), Ease::Soft);
        let basket = Vec3::new(2.70, 1.14, 1.60);
        s.to(hd, Spot::At(basket + Vec3::Y * 0.16), m.secsish(0.7), Ease::Soft);
        s.open(hd, 0.9, 0.2, Ease::Out);
        let e = s.drop(old, hd.t, Spot::At(basket), Quat::from_rotation_z(1.57), 0.14);
        s.sound(e, "arm.mill.drop", Spot::At(basket), 0.6, 1.0);
        s.deed(e + 0.2, Deed::Out(old, 1));
        s.wait(hd, 0.3);
        t = hd.t;
    } else if j.awake { s.say(t + 1.0, Voice::Victim, "gone"); t += 1.2; }
    // ---- the new one comes down to them out of the flies
    let at = Vec3::from(dock::HUNG) + Vec3::new(0.0, -(k - 1.0) * 0.26, 0.0) + match root { J::ShoulderL => Vec3::new(-0.206, 0.381, 0.0), J::ShoulderR => Vec3::new(0.206, 0.381, 0.0), J::HipL => Vec3::new(-0.106, -0.037, 0.0), _ => Vec3::new(0.106, -0.037, 0.0) } * k;
    let before = at + Vec3::new(x * 0.42, 0.20, -0.16);
    s.sees(0, t - 0.6, Some(Spot::Thing(new, Vec3::NEG_Y * 0.2)));
    let q = g.hook(s, i, t - 0.6, m.secsish(1.9), before, Ease::Oil);
    s.say(q - 0.4, Voice::Staff, "was");
    s.lay(new, q - 0.7, 0.6, Spot::On(g.hook[i], Vec3::new(0.0, -0.10, 0.0)), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
    let mid = Spot::Thing(new, Vec3::new(0.0, if p.arm() { -0.24 } else { -0.36 } * k, 0.0));
    hd.t = hd.t.max(q - 0.9);
    s.point(hd, Way::Dir(Vec3::new(-0.60, -0.35, -0.70).normalize()), 0.5);
    s.open(hd, 0.8, 0.2, Ease::Out);
    s.to(hd, mid, m.secsish(0.8), Ease::Soft);
    s.open(hd, 0.12, 0.2, Ease::Hit);
    s.wait(hd, 0.3);
    if s.dice.chance(0.5) { s.say(hd.t, Voice::Staff, "colour"); s.wait(hd, m.secsish(0.8)); }
    let q = g.hook(s, i, hd.t, m.secsish(0.7), at + Vec3::Y * 0.10, Ease::Soft);
    let q = s.lay(new, q - 0.2, 0.25, Spot::limb(root, [0.0; 3]), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
    s.sound(q, "arm.mill.clamp", Spot::At(at), 0.6, 1.0);
    s.cue(q, What::Hurt(0.25));
    hk.t = hk.t.max(q - 0.6);
    let n = s.dice.int(3, 4);
    bolts(s, rig, m, hk, root, from, n, true);
    let fit = hk.t - 0.35;
    s.deed(fit, Deed::Fit(new));
    s.fx(fit, 0.3, Fx::Crackle, Spot::At(at), [0.0, 0.0, -1.0], 0.9);
    s.cue(fit, What::Hurt(0.3));
    s.shows(0, fit, 0.7, Feeling::Surprise, 0.9);
    g.hook(s, i, fit + 0.1, 1.8, Vec3::from(HOOKS[i]), Ease::Soft);
    hd.t = fit;
    s.open(hd, 0.8, 0.2, Ease::Out);
    s.wait(hd, 0.2);
    s.home(hd, 1.0);
    s.home(hk, 1.0);
    // ---- what can it do? What it has always done
    s.sees(0, fit + 0.2, Some(Spot::limb(p.end(), [0.0, -0.05, 0.0])));
    let end = p.end();
    let was = s.pinned(0, end);
    let q = remembers(s, p, fit + 0.3, k, m);
    if j.awake { s.say(fit + 1.4, Voice::Victim, if p.arm() { "hand" } else { "leg" }); }
    s.say(q - 0.4, Voice::Staff, "remembers");
    let _ = was;
    if s.dice.chance(0.3) { s.say(q + 0.8, Voice::Staff, "will_do"); }
    s.sound(q + 0.6, "arm.mill.clip", Spot::At(at), 0.8, 1.0);
    let t = d.takes_back(s, rig, j, q + 0.6, 0.5);
    goes_by_rail(s, &d, t + 0.3);
}
/// Up, and back on the rail: here that is the way out number two.
fn goes_by_rail(s: &mut Score, d: &dock::Dock, t: f32) {
    d.goes(s, t);
    if let Some(c) = s.cues.iter_mut().rev().find(|c| c.what == What::Deed(Deed::Pass(0))) { c.what = What::Deed(Deed::Pass(2)); }
}

/// "You are strong. Do you want to work, or do you want to go on?"
fn offers(s: &mut Score, rig: &Rig, j: &Job, g: &Stage, m: &Hands, h: &mut [Hand; 2]) {
    let d = dock::Dock::of(rig);
    s.shown(rig.bone("robin.cup"), 0.0, 0.0, false);
    let k = (j.tall / 1.65).clamp(0.8, 1.45);
    let yes = j.much >= 0.5;
    let legs = j.has & 48 == 48;
    let t = d.comes(s, rig, j);
    g.lights(s, 0.5, 2.0, 1.5);
    g.palm(s, 0.0, 0.02, Vec3::from(CROSS) + Vec3::Y * 0.8, [0.0; 3], Ease::Line);
    g.takes(s, 0.2, 1.2);
    let t = d.lowers(s, t + 0.2, 2.2, dock::DROP);
    s.heeds(g.mask, t - 2.0, 1.2, Some(Spot::limb(J::Head, [0.0; 3])), 26.0, 0.0);
    let hd = &mut h[0];
    // ---- a hand that asks to see theirs: how strong are you?
    if j.has & 12 != 0 {
        let w = if j.has & 8 != 0 { J::WristR } else { J::WristL };
        hd.t = t - 1.2;
        let at = Spot::limb(w, [0.0; 3]);
        s.point(hd, Way::Dir(Vec3::new(-0.75, 0.10, 0.60).normalize()), 0.5);
        s.to(hd, at.off([0.0, 0.0, -0.30]), m.secsish(0.9), Ease::Soft);
        s.open(hd, 0.7, 0.2, Ease::Out);
        s.to(hd, at, m.secsish(0.5), Ease::Stalk);
        s.open(hd, 0.12, 0.3, Ease::Oil);
        s.wait(hd, m.secsish(0.6));
        s.say(hd.t - 0.4, Voice::Staff, "strong");
        let f = (w == J::WristR) as usize;
        s.fist(0, f, hd.t - 0.3, 0.3, Some(1.0));
        s.fist(0, f, hd.t + 0.5, 0.3, None);
        s.wait(hd, m.secsish(0.5));
        s.open(hd, 0.7, 0.2, Ease::Out);
        s.wait(hd, 0.2);
        s.to(hd, at.off([0.10, 0.10, -0.35]), 0.5, Ease::Soft);
        s.home(hd, 1.0);
    } else { s.say(t, Voice::Staff, "strong"); }
    // ---- and out of the flies comes the other one. It has an apron between two of its fingers, and holds it out, and nobody says anything
    let shown = Vec3::new(0.80, 1.98, -1.36);
    let q = g.brings(s, rig, m, t - 0.4, shown, 58.0);
    s.sees(0, q - 1.6, Some(Spot::On(g.apron, Vec3::NEG_Y * 0.3)));
    s.shows(0, q - 1.4, 1.4, Feeling::Fear, 0.8);
    s.say(q, Voice::Staff, "offer");
    s.deed(q + 0.4, Deed::Ask);
    s.cue(q + 0.5, What::Dread(0.3));
    // (the face over the arch moves its mouth to it)
    for i in 0..5 { let t = q + 0.05 + 0.34 * i as f32; s.go(g.jaw, Dof::RX, t, 0.15, -9.0 - 2.0 * (i % 2) as f32, Ease::Soft); s.go(g.jaw, Dof::RX, t + 0.16, 0.14, 0.0, Ease::Soft); }
    // ---- they think. They look at it; at where they came from; at where they were going; at it
    let think = m.secsish(5.5 + 2.5 * j.cruel);
    s.sees(0, q + think * 0.22, Some(Spot::At(Vec3::new(2.6, 3.0, -2.9))));
    s.sees(0, q + think * 0.42, Some(Spot::At(Vec3::new(-2.6, 3.0, -2.6))));
    s.sees(0, q + think * 0.64, Some(Spot::On(g.apron, Vec3::NEG_Y * 0.3)));
    s.go(d.swing, Dof::RY, q + think * 0.3, 1.0, 8.0, Ease::Soft);
    s.go(d.swing, Dof::RY, q + think * 0.6, 1.0, 0.0, Ease::Soft);
    if j.cruel > 0.55 {
        // (it is drawn back a little, and held out again: as one does with a dog)
        let up = Vec3::new(0.0, 0.15, 0.02);
        for i in 0..s.dice.int(1, 2) { let t = q + think * (0.30 + 0.34 * i as f32); g.touch(s, t, 0.35, shown + up + Vec3::new(0.24, 0.16, -0.10), PINCH, 58.0, Ease::Snap); g.touch(s, t + 0.75, 0.6, shown + up, PINCH, 58.0, Ease::Soft); }
    } else {
        // (it comes lower, and nearer, and is quite still)
        g.touch(s, q + think * 0.3, 1.6, shown + Vec3::new(-0.12, 0.08, 0.10), PINCH, 58.0, Ease::Soft);
    }
    if j.awake { s.say(q + think * 0.5, Voice::Victim, "thinks"); s.say(q + think, Voice::Victim, if yes { "yes" } else { "no" }); }
    let t = q + think + 0.8;
    if !yes || !legs {
        // ---- no hard feelings
        s.say(t + 0.3, Voice::Staff, "pity");
        s.sees(0, t + 0.6, Some(Spot::On(g.apron, Vec3::NEG_Y * 0.3)));
        g.puts_back(s, rig, m, t + 0.5 + 0.8 * j.cruel);
        s.heeds(g.mask, t + 0.8, 1.2, None, 26.0, 0.0);
        g.lights(s, t + 0.6, 1.8, 0.35);
        s.sound(t + 1.9, "arm.mill.clip", Spot::On(d.piece, Vec3::ZERO), 0.8, 1.0);
        return goes_by_rail(s, &d, t + 1.9);
    }
    // ---- then they are let down on to their own feet: ankles, floor, wrists
    let on = |w: J| Spot::On(match w { J::WristL => d.cuffs[0], J::WristR => d.cuffs[1], J::AnkleL => d.loops[0], _ => d.loops[1] }, Vec3::ZERO);
    let mut e = t;
    for w in [J::AnkleL, J::AnkleR] { d.lets_go(s, w, e); s.pin(0, w, e, 0.12, on(w), 0.0, Ease::Out); e += 0.25; }
    let more = (1.38 - 1.026 * k).max(0.0);
    let e = d.lowers(s, e, 0.5 + 1.2 * more, dock::DROP + more);
    let ground = Spot::At(Vec3::new(0.0, BOARDS, dock::DOCK[2] - 0.02));
    let e = s.stands(0, e, 0.35, 1.65 * k, ground, 0.0, 0.0, Ease::Oil);
    s.sound(e, "arm.mill.sole", ground, 0.5, 0.9);
    let mut e = e + 0.2;
    for (w, b, x) in [(J::WristL, 4u8, -1.0f32), (J::WristR, 8, 1.0)] { if j.has & b == 0 { continue; } d.lets_go(s, w, e); s.pin(0, w, e, 0.10, on(w), 0.0, Ease::Out); s.pin(0, w, e + 0.12, 0.8, Spot::limb(J::Chest, [x * 0.31 * k, -0.33 * k, -0.04]), 0.93, Ease::Drop); e += 0.45; }
    let gone = d.sends_off(s, e + 0.2);
    s.say(e, Voice::Staff, "good");
    // ---- over the head with it, and drawn straight
    let q = g.dresses(s, rig, m, gone - 1.4, Vec3::new(0.0, BOARDS + (0.766 + 0.262) * k, dock::DOCK[2] - 0.02), k);
    s.sees(0, q + 0.2, Some(Spot::at([-1.30, 1.32, -1.98])));
    s.deed(q + 0.4, Deed::Serve(2));
    s.sound(q + 0.3, "arm.mill.clip", Spot::limb(J::Chest, [0.0; 3]), 0.8, 1.0);
    if j.awake { s.say(q + 0.8, Voice::Victim, "apron"); }
    s.heeds(g.mask, q, 1.0, None, 26.0, 0.0);
    let at = |z: f32| (Spot::At(Vec3::new(0.0, BOARDS, z)), 0.0f32);
    let t = s.walks(0, q + m.secsish(0.9), 1.65 * k, &[at(dock::DOCK[2] - 0.02), at(-1.12), at(-1.50), at(LINE)], m.secsish(0.62));
    leaves(s, j, g, m, k, true, t, "works", false);
}

use Temper::*;
const fn says(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    // ---- the wardrobe
    says(Voice::Staff, "own", Any, "All of it, by the ledger. Somebody has paid for you to be you again."),
    says(Voice::Staff, "own", Exact, "Left arm, nine. Right arm, ten. Trunk, eleven. Let us see how far we get."),
    says(Voice::Staff, "own", Soft, "I have kept them together as well as I could. I could not keep all of them."),
    says(Voice::Staff, "own", Sour, "Do you know what it costs, finding one's own feet in a heap like that?"),
    says(Voice::Staff, "odd", Any, "We are short of hands upstairs. Let us see what there is on the rail."),
    says(Voice::Staff, "odd", Fond, "I shall make you a better one than you had. Taller, for a start."),
    says(Voice::Staff, "odd", Keen, "Nothing in here matches! There will be nobody else like you!"),
    says(Voice::Staff, "odd", Sour, "Whatever is left. It has to carry a bucket, that is all."),
    says(Voice::Staff, "yours", Any, "This one is yours. Look, there is your scald on it."),
    says(Voice::Staff, "yours", Exact, "By the number, yours. It had got as far as the furnace door."),
    says(Voice::Staff, "yours", Fond, "There you are, the two of you. Say how do you do."),
    says(Voice::Staff, "was", Any, "Somebody cooked with this one. Mind, it will want to stir."),
    says(Voice::Staff, "was", Fond, "Such a good one. It still dances, you know. At night, on the hook."),
    says(Voice::Staff, "was", Exact, "Came in on Tuesday. The rest of her is spoons by now."),
    says(Voice::Staff, "was", Soft, "I will not tell you whose it was. You may hear it from the thing itself."),
    says(Voice::Staff, "was", Sour, "It bends, and it ends in the right place. What more do you want?"),
    says(Voice::Staff, "colour", Any, "No. Not with that hair."),
    says(Voice::Staff, "colour", Exact, "Two fingers longer than the other. That is within the rule."),
    says(Voice::Staff, "colour", Fond, "Hold it against you. Ah. That does bring out the eyes."),
    says(Voice::Staff, "sold", Any, "And that one is sold. It turns a mangle now, and they are very pleased with it."),
    says(Voice::Staff, "sold", Exact, "Sold on Friday, eleven and six. I have the slip here, if you would like to see it."),
    says(Voice::Staff, "sold", Soft, "I looked for it. I did look for it. Somebody is wearing it."),
    says(Voice::Staff, "remembers", Any, "Let it. It stops after a week or two, when it has found out that nobody is there."),
    says(Voice::Staff, "remembers", Fond, "Oh, look at it go! She must have done that all day long."),
    says(Voice::Staff, "remembers", Exact, "It is not you who is doing that. You need not say sorry."),
    says(Voice::Staff, "remembers", Sour, "Yes, yes. They all do something. Keep it away from the lamps."),
    says(Voice::Staff, "heel", Any, "One of you is longer than the other. Foot up, please."),
    says(Voice::Staff, "heel", Exact, "Four centimetres. Stand still, or it will be six."),
    says(Voice::Staff, "wires", Any, "Now we shall all hold you up for a moment. You need not do anything."),
    says(Voice::Staff, "wires", Keen, "And now, ladies and gentlemen!"),
    says(Voice::Staff, "wires", Soft, "It is easier if you let go altogether. Let it walk you."),
    says(Voice::Staff, "alone", Any, "And now nobody is holding you."),
    says(Voice::Staff, "alone", Fond, "All by yourself! Go on. One foot. The other one is yours as well."),
    says(Voice::Staff, "alone", Sour, "If it falls over, let it fall over here, and not in front of a customer."),
    says(Voice::Staff, "holds", Any, "I have got you. Do not look at your feet, look at me."),
    says(Voice::Staff, "holds", Fond, "There now. One, and one. We have all the time in the world."),
    says(Voice::Staff, "show", Any, "Let us see what one can do with this one."),
    says(Voice::Staff, "show", Keen, "Wave! Everybody wave! Oh, they do love it."),
    says(Voice::Staff, "show", Sour, "Again. Lower. It is a curtsey and not a landslide."),
    says(Voice::Staff, "up", Any, "Up. Again. From the last line."),
    says(Voice::Staff, "up", Soft, "That was very good. That was nearly walking."),
    says(Voice::Staff, "up", Sour, "Everybody does that there. I ought to put down a mat."),
    says(Voice::Staff, "line", Any, "Over the brass. That counts as walking."),
    says(Voice::Staff, "line", Exact, "Four paces. It is a person if it does four paces."),
    says(Voice::Staff, "fetched", Any, "There is somebody at the counter for you. Do not limp."),
    says(Voice::Staff, "fetched", Fond, "Go along, they have been sitting there since eight. Smile with your own mouth."),
    says(Voice::Staff, "hired", Any, "You begin tonight. Somebody will show you the furnace."),
    says(Voice::Staff, "hired", Exact, "Name, {name}. Everything else, various. Sign with whichever hand you like."),
    says(Voice::Staff, "hired", Sour, "Do not thank me. You have seen where they go who are no use."),
    says(Voice::Staff, "limb", Any, "A new one for {name}. The owner is waiting, so we will not make a meal of it."),
    says(Voice::Staff, "limb", Fond, "Let us see. Oh dear. Who has done that to you?"),
    says(Voice::Staff, "limb", Exact, "One limb, with fitting. It says here that you are to be spoken to nicely."),
    says(Voice::Staff, "will_do", Any, "That will do. Nobody looks at the second one."),
    says(Voice::Staff, "will_do", Sour, "It is on, and it bends. Next."),
    says(Voice::Staff, "strong", Any, "How strong are you? No, properly. Press."),
    says(Voice::Staff, "strong", Exact, "Forty-four kilos. We had one with fifty, but she cried."),
    says(Voice::Staff, "strong", Fond, "Oh, you are a strong one. It would be such a pity."),
    says(Voice::Staff, "offer", Any, "Do you want to work? Or do you want to go on?"),
    says(Voice::Staff, "offer", Soft, "Take it. I am not supposed to say that. Take it."),
    says(Voice::Staff, "offer", Sour, "There is an apron, and there is the rail. I have not got all night."),
    says(Voice::Staff, "offer", Exact, "Twelve hours, a hook of your own to sleep on, and nobody takes anything off you."),
    says(Voice::Staff, "good", Any, "There we are. And put your heels together."),
    says(Voice::Staff, "good", Fond, "I knew it. I said so when I saw your shoulders."),
    says(Voice::Staff, "pity", Any, "No hard feelings. Somebody else will be glad of those shoulders."),
    says(Voice::Staff, "pity", Exact, "As you like. I have to write down that I asked."),
    says(Voice::Staff, "pity", Soft, "I shall leave it hanging a little longer. In case."),
    // ---- whoever is made
    says(Voice::Victim, "here", Talks, "Is there a play? I have always wanted to go to a play."),
    says(Voice::Victim, "here", Pleads, "Anything. A crate with wheels. I do not mind what it is, only put me on something."),
    says(Voice::Victim, "here", Proud, "I was five foot six. I should like that written down somewhere."),
    says(Voice::Victim, "here", Numb, "Which of them is it today?"),
    says(Voice::Victim, "mine", Any, "That is mine. That is me, hanging there. I know the button."),
    says(Voice::Victim, "mine", Fights, "Be careful with her! With me. Be careful with me!"),
    says(Voice::Victim, "whose", Any, "Whose is that? Does she know that you have got it?"),
    says(Voice::Victim, "whose", Talks, "It is a very nice one. I only wonder where she is."),
    says(Voice::Victim, "whose", Proud, "I could not possibly wear that."),
    says(Voice::Victim, "breath", Any, "Oh. Oh, there is a down again. There is something under me."),
    says(Voice::Victim, "breath", Numb, "It is cold. It has been off for a long time."),
    says(Voice::Victim, "breath", Talks, "I can breathe! Listen! Is that me?"),
    says(Voice::Victim, "sold", Any, "Can I buy it back? I could earn it. What with?"),
    says(Voice::Victim, "sold", Fights, "That was mine! You cannot sell what is mine!"),
    says(Voice::Victim, "sold", Proud, "I was keeping that one for best."),
    says(Voice::Victim, "again_mine", Any, "It knows me. Look, it knows me."),
    says(Voice::Victim, "again_mine", Talks, "Hello. Hello, you. Where have you been?"),
    says(Voice::Victim, "hand", Any, "I am not doing that. Make it stop doing that."),
    says(Voice::Victim, "hand", Talks, "It is making something. What is it making? I have never made anything like that."),
    says(Voice::Victim, "hand", Warns, "It is looking for somebody. It is feeling about for somebody."),
    says(Voice::Victim, "leg", Any, "It wants to go somewhere. Where does it want to go?"),
    says(Voice::Victim, "leg", Fights, "Keep still! Keep still, you are mine now!"),
    says(Voice::Victim, "wires", Any, "Who is doing that? Is that me? I did not say left."),
    says(Voice::Victim, "wires", Numb, "Do go on. It is quite nice, not having to."),
    says(Voice::Victim, "shown", Any, "I am not doing this. You can see that I am not doing this?"),
    says(Voice::Victim, "shown", Proud, "Do not clap. Nobody is to clap."),
    says(Voice::Victim, "shown", Numb, "I used to do that by myself."),
    says(Voice::Victim, "fall", Any, "I am sorry. I put down the wrong one. I am sorry."),
    says(Voice::Victim, "fall", Proud, "I meant to do that."),
    says(Voice::Victim, "back", Any, "There. That always did come down over that eye."),
    says(Voice::Victim, "back", Talks, "It is still here, this curl. After everything. It is still here."),
    says(Voice::Victim, "hair", Any, "Why did it do that? I never did that. That is somebody else being nice to me."),
    says(Voice::Victim, "hair", Numb, "She must have had long hair. It goes on further than I do."),
    says(Voice::Victim, "hair", Talks, "Thank you. Oh. One does not thank it, does one?"),
    says(Voice::Victim, "home", Any, "I am going home. One, two. I am going home. One, two."),
    says(Voice::Victim, "home", Warns, "I can hear the other ones swinging. I am not going to turn round."),
    says(Voice::Victim, "works", Any, "What do I say, if one of them knows me?"),
    says(Voice::Victim, "works", Numb, "It is only carrying. One does not have to look at what."),
    says(Voice::Victim, "works", Proud, "At least I shall be good at it."),
    says(Voice::Victim, "limb", Any, "Can it not be mended? I would so much rather it was mended."),
    says(Voice::Victim, "limb", Talks, "It is only stiff. It is quite good in the mornings."),
    says(Voice::Victim, "old", Any, "May I hold it? Only to say goodbye. It was a good one."),
    says(Voice::Victim, "old", Pleads, "Do not throw it where I can hear."),
    says(Voice::Victim, "gone", Any, "I have got used to it. One does everything on the other side."),
    says(Voice::Victim, "gone", Talks, "It itches, you know. The one that is not there. Will that stop?"),
    says(Voice::Victim, "thinks", Any, "What would I have to do? Would I have to do it to them?"),
    says(Voice::Victim, "thinks", Bargains, "May I think about it? May I think about it till tomorrow?"),
    says(Voice::Victim, "thinks", Proud, "I know what that is. I have seen who wears that."),
    says(Voice::Victim, "yes", Any, "Yes. Quick, before I think about it. Yes."),
    says(Voice::Victim, "yes", Numb, "Is it warm there?"),
    says(Voice::Victim, "no", Any, "No. Thank you. No, I will go on."),
    says(Voice::Victim, "no", Fights, "I would rather be spoons."),
    says(Voice::Victim, "apron", Any, "There is somebody's handkerchief in the pocket."),
    says(Voice::Victim, "apron", Talks, "It fits. I wish it did not fit."),
];
