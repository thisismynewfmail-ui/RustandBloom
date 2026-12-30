//! The heron. It stands on one leg of iron in a tray of oil; the other is drawn up, and that one was an umbrella stand once, and still is. A neck of nine vertebrae in an S, a bill of two blades as long
//! as an arm, and for wings two umbrellas without a stick, black, that open when it wants it dark. Before it does anything it puts its head on one side.
//!
//! It stands behind the table for two ([`super::cradle`]) on the first box of four roads and draws somebody's back up out of their collar, as a letter is drawn out of an envelope: whole, in its colours,
//! and what was under it is bare from then on ([`crate::peel`], [`crate::score::Deed::Peel`]). Only ever off a trunk that has no head any more, and from behind: the chair is turned round for that, so that
//! what sits there has its back to the machine and its face to the hall, if it had one; and she looks on from across the table. The cloth stays where it was.
//!
//! What it has taken it holds against a lamp, and counts the holes that light comes through; for that it opens its wings, as such a bird does over water. In the end it turns the thing round to her. She
//! has never seen it. What it does with somebody is in `husk_score.rs`, what is said there in `husk_lines.rs`.

use super::cradle;
use super::*;
use crate::arm::{Make as Manner, Size, Tool};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::{Ramp, Rgba, Stuff, Weave};
use crate::rig::{Arm, Cord, Join, Reach, Spot, Way};
use crate::score::{Dof, Ease, Fx};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "husk",
    name: "the heron",
    sort: Sort::Station,
    room: [4.8, 3.6, 5.4],
    options: &[
        Choice { id: "back", name: "The back", about: "Drawn up out of the collar, whole. She has never seen it.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "all", name: "Back, shins, forearms", about: "Whatever can be worn. What sits there keeps its place.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "caps", name: "The shoulders", about: "Both at once, like two lids.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "spine", name: "The spine", about: "Seventeen bones, one after another. What sits there does not sit up any more.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "show", name: "Let her see it", about: "The same as the second, and every piece is held before her.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score: super::husk_score::score,
    view: [1.95, 34.0, 5.0, 6.4],
};
pub use super::husk_lines::LINES;

// ------------------------------------------------------------------------------------------------ where everything is

/// The hip it stands on, and which way it faces: a little to the street, so that from the hall one sees the bow of its neck.
pub const HIP: P3 = [0.24, 2.80, 1.02];
pub const FACES: f32 = 34.8;
/// The tray of oil, and the leg in it.
pub const TRAY: P3 = [0.42, 0.0, 1.04];
pub const OIL: f32 = 0.105;
/// Where the neck grows out of the breast, in the body's own space; how long it is, and how long head and bill are from there to its tip.
const NAPE: P3 = [0.0, 0.856, -0.690];
pub const NECK: f32 = 2.62;
pub const BILL: f32 = 0.82;
/// Where its shoulders are, and how many ribs there are to a wing; how long one is.
const WING: P3 = [0.36, 0.64, -0.26];
pub const RIBS: usize = 6;
const SPAN: f32 = 1.62;
/// Two thin arms at the breast, with padded hands.
const SIZE: Size = Size { upper: 1.36, fore: 1.32, heft: 0.080 };
pub const HAND: f32 = 0.30;
/// The pane that it holds things against, and the counter under it.
pub const PANE: P3 = [-1.36, 2.30, 0.46];
/// Trunks that are nobody's come in here, sitting.
pub const GATE: P3 = [1.62, 0.40, 1.60];
/// Where the bill points when nobody wants anything of it, and where its tip is.
pub const REST: (P3, P3) = ([-0.86, 2.92, -0.80], [-0.58, -0.32, -0.75]);
/// So many bones there are in a back, and how long each of them is in somebody ordinary.
pub const BONES: usize = 17;
pub const BONE: f32 = 0.054;
/// Lights that show through a plate: so many at the most.
pub const HOLES: usize = 9;

const SILK: Ramp = [0x0B0B0D, 0x131316, 0x1D1D21, 0x29292E, 0x38383E, 0x505058];
const INKY: Ramp = [0x080A0F, 0x0E121A, 0x161C27, 0x202836, 0x2E3848, 0x45526A];
const FADED: Ramp = [0x1E0C0E, 0x2E1215, 0x431A1E, 0x5A252A, 0x73353A, 0x8E4C50];
/// Black silk, waxed; it has been out in all weathers.
fn silk(black: bool) -> Stuff {
    Stuff::new(if black { INKY } else { SILK }, Weave::Cast).run(0.25).polish(0.18).edge(0.9).grain(0.5)
}

/// Milk glass with a lamp behind it.
fn milk(black: bool) -> Stuff {
    Stuff::new(if black { [0x5E7486, 0x7890A2, 0x94ACBC, 0xB0C6D2, 0xCCDCE4, 0xE8F2F6] } else { [0x9A8C68, 0xB4A67E, 0xCCBF98, 0xDED4B0, 0xECE4C8, 0xF8F4E4] }, Weave::Enamel).run(0.0).grain(0.15).edge(0.0).polish(0.5).glow(0.62)
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.rust(0.05, 5.0) } else { S::BONE.rust(0.06, 6.0) };
    let brass = if black { S::STEEL.rust(0.03, 4.0) } else { S::BRASS.rust(0.05, 4.0) };
    let iron = S::BLACK_IRON.rust(0.07, 6.0).run(0.35);
    idle::build(k);
    cradle::build(k, s);
    // ---- wet iron underfoot, and a gutter for what runs down
    k.stand([0.0, 0.0, 0.02], [4.66, 0.022, 3.40], S::PLATE_DARK.rust(0.10, 9.0));
    k.stand([0.0, 0.0, -0.90], [2.36, 0.030, 1.62], S::TREAD.lit(0.75));
    k.cube([-1.05, 0.016, 0.62], [2.10, 0.016, 0.13], S::OIL);
    for (x, z) in [(-2.24f32, -1.60f32), (2.24, -1.60), (-2.24, 1.62), (2.24, 1.62)] { k.bolt([x, 0.026, z], [0.0, 1.0, 0.0], 0.030, S::STEEL); }
    leg(k, bone, iron, brass, s.variant);
    let body = k.bone_r("body", HIP, [0.0, FACES, 0.0]);
    k.on(body, |k| {
        trunk(k, bone, iron, brass, black);
        for (n, x) in [("wing.r", 1.0f32), ("wing.l", -1.0)] { wing(k, n, x, brass, black, s.variant); }
        drawn_up(k, bone, iron, brass, black);
        k.bare = true;
        for (n, x) in [("l", -1.0f32), ("r", 1.0)] {
            let a = k.arm(n, [x * 0.25, 0.44, -0.50], [180.0, 0.0, 0.0], SIZE, Manner::Bone, Tool::Hand(HAND));
            pads(k, a, black);
            // (laid together before its breast, as a butler has them)
            let foot = k.rest_of(k.arms[a].foot).inverse();
            let there = k.rest_of(k.now());
            k.at_home(a, foot.transform_point3(there.transform_point3(Vec3::new(x * 0.10, -0.42, -0.86))).into(), foot.transform_vector3(there.transform_vector3(Vec3::new(-x * 0.55, -0.70, -0.46).normalize())).into());
        }
        k.bare = false;
    });
    let to = neck(k, body, bone, iron, brass, black, s.variant);
    pane(k, bone, iron, brass, black);
    gate(k, iron, black);
    // ---- what shows when something is held against the pane; and what is drawn out of a back
    let lit = if black { S::LAMP_COLD } else { S::LAMP_AMBER.dyed(0xFFF0CC, 0.8) }.lit(1.4);
    for i in 0..HOLES { let r = 0.0065 + 0.0022 * (i % 3) as f32; k.part(&format!("hole{i}"), [PANE[0] - 0.12 + 0.03 * i as f32, PANE[1], PANE[2] - 0.02], |k| { k.cube([0.0; 3], [r * 2.0, r * 2.0, 0.008], lit); }); }
    let from = k.part("root", [PANE[0], PANE[1] - 0.52, PANE[2] + 0.30], |k| { k.lathe([0.0, -0.016, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.036, 0.010], [0.036, 0.024], [0.024, 0.032]], 9, S::STEEL); });
    let links = crate::peel::bones(k, "bones", BONES, BONE);
    k.joins.push(Join::Cord(Cord { links, a: (from, Vec3::ZERO, Vec3::Y), b: (to, Vec3::new(0.0, -BILL + 0.03, 0.0), Vec3::new(0.0, -1.0, 0.0)), long: BONES as f32 * BONE, stiff: 0.35, hang: 0.6, chain: false, live: 0.002 }));
    k.socket("in.2", GATE, [0.0, 0.0, -1.0]);
}

/// One leg of iron in a tray of oil: three toes and a spur, a shank with a rod in it, a hock that bends the wrong way.
fn leg(k: &mut Bench, bone: Stuff, iron: Stuff, brass: Stuff, variant: u8) {
    let [x, _, z] = TRAY;
    let v = |a: f32, y: f32, c: f32| Vec3::new(x + a, y, z + c);
    // (the tray was a hip bath)
    k.vessel(TRAY, &[[0.50, 0.0], [0.565, 0.025], [0.585, 0.125], [0.612, 0.150]], 0.030, 22, S::ENAMEL.rust(0.07, 5.0), S::PLATE_DARK);
    k.part("oil", [x, OIL, z], |k| { k.lathe([0.0, -0.05, 0.0], [0.0, 1.0, 0.0], &[[0.53, 0.0], [0.548, 0.05]], 22, S::OIL.lit(1.1)); });
    k.part("ripple", [x, OIL + 0.003, z], |k| { let r: Vec<P3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; [a.cos() * 0.50, 0.0, a.sin() * 0.50] }).collect(); k.pipe(&r, 0.006, 4, S::OIL.lit(2.6)); });
    for (a, far) in [(-0.62f32, 0.44f32), (0.10, 0.47), (0.78, 0.43), (2.9, 0.27)] {
        let d = Vec3::new(-(a + 0.5).sin(), 0.0, -(a + 0.5).cos());
        k.gut(&[(v(0.0, 0.19, 0.0), 0.040), (v(0.0, 0.16, 0.0) + d * far * 0.30, 0.034), (v(0.0, 0.098, 0.0) + d * far * 0.62, 0.030), (v(0.0, 0.070, 0.0) + d * far * 0.86, 0.024), (v(0.0, 0.052, 0.0) + d * far, 0.007)], 6, iron);
    }
    k.lathe([x, 0.15, z], [0.0, 1.0, 0.0], &[[0.045, 0.0], [0.070, 0.030], [0.070, 0.075], [0.044, 0.105]], 9, S::STEEL);
    let (hock, hip) = (v(0.20, 1.55, 0.36), Vec3::from(HIP));
    k.gut(&[(v(0.0, 0.22, 0.0), 0.048), (v(0.02, 0.42, 0.03), 0.038), (v(0.10, 1.00, 0.20), 0.036), (v(0.18, 1.40, 0.33), 0.046), (hock, 0.070)], 8, iron);
    k.tube(v(0.055, 0.46, 0.020).into(), v(0.155, 1.18, 0.220).into(), 0.015, 6, S::ROD);
    k.gut(&[(v(-0.045, 0.30, 0.05), 0.008), (v(0.02, 0.90, 0.255), 0.016), (v(0.17, 1.50, 0.43), 0.008)], 5, S::SINEW_DARK);
    k.tube((hock - Vec3::new(0.085, 0.0, -0.055)).into(), (hock + Vec3::new(0.085, 0.0, -0.055)).into(), 0.060, 9, S::STEEL);
    k.gut(&[(hock, 0.062), (hock.lerp(hip, 0.22), 0.050), (hock.lerp(hip, 0.62) + Vec3::new(0.03, 0.0, 0.05), 0.078), (hip, 0.120)], 8, bone);
    k.gut(&[(hock + Vec3::new(0.05, 0.05, 0.03), 0.010), (hock.lerp(hip, 0.5) + Vec3::new(0.10, 0.0, 0.10), 0.026), (hip + Vec3::new(0.09, -0.04, 0.08), 0.012)], 5, S::SINEW);
    // (it has stood in it for so long that somebody painted the edge where people walk past)
    k.tube(v(0.045, 0.64, 0.075).into(), v(0.070, 0.79, 0.118).into(), 0.043, 8, if variant == 1 { S::WEBBING } else { S::HAZARD });
    if variant == 0 { k.lathe(v(0.075, 0.86, 0.140).into(), [0.12, 1.0, 0.26], &[[0.042, 0.0], [0.054, 0.012], [0.054, 0.090], [0.042, 0.102]], 8, brass); }
    k.hose_still(&[v(0.0, 0.10, 0.34).into(), v(0.14, 0.34, 0.46).into(), v(0.30, 1.10, 0.54).into(), v(0.20, 1.90, 0.44).into(), (hip + Vec3::new(0.12, -0.10, 0.18)).into()], 0.026, S::HOSE);
    k.block([x, 0.0, z], [1.24, 0.5, 1.24]);
    k.block([x + 0.1, 0.5, z + 0.15], [0.35, 1.6, 0.5]);
}

/// Its trunk is a boiler that somebody has put ribs on: narrow where the tail is, and high in the breast. In its own space it looks to -z.
fn trunk(k: &mut Bench, bone: Stuff, iron: Stuff, brass: Stuff, black: bool) {
    let axis = Vec3::new(0.0, 0.545, -0.838);
    let c = |s: f32| Vec3::new(0.0, 0.42, -0.02) + axis * s;
    let ring = |s: f32, w: f32, h: f32, q: f32| -> (P3, [f32; 2], f32) { (c(s).into(), [w, h], q) };
    k.loft(&[ring(-0.80, 0.13, 0.10, 2.2), ring(-0.52, 0.44, 0.36, 2.4), ring(-0.16, 0.70, 0.62, 2.5), ring(0.18, 0.74, 0.70, 2.5), ring(0.48, 0.55, 0.54, 2.4), ring(0.70, 0.31, 0.32, 2.2), ring(0.84, 0.20, 0.20, 2.0)], axis.into(), 12, S::PLATE_DARK.rust(0.12, 8.0));
    // ---- a keel with ribs that go round to it from the back, and do not all arrive
    let up = Vec3::new(0.0, 0.838, 0.545);
    let back = |s: f32, h: f32| -> P3 { (c(s) + up * h).into() };
    k.spine(&[back(-0.66, 0.16), back(-0.30, 0.33), back(0.10, 0.40), back(0.46, 0.33), back(0.80, 0.12)], up.into(), 0.17, 0.13, bone);
    for (i, s) in [-0.42f32, -0.20, 0.02, 0.24, 0.44].into_iter().enumerate() {
        let (w, h) = ([0.28f32, 0.37, 0.41, 0.40, 0.32][i], [0.25f32, 0.33, 0.37, 0.37, 0.30][i]);
        for x in [-1.0f32, 1.0] {
            // (one ends half way, and has been spliced on with a pipe)
            let short = i == 3 && x > 0.0;
            let at = |a: f32| c(s + 0.05 * a) + up * (a.cos() * h) + Vec3::X * x * a.sin() * w;
            let far = if short { 1.55 } else { 2.55 };
            let path: Vec<(Vec3, f32)> = (0..7).map(|j| { let u = j as f32 / 6.0; (at(0.10 + u * far), 0.034 * (1.0 - 0.45 * u)) }).collect();
            k.gut(&path, 6, bone);
            if short { let p: Vec<P3> = [1.40f32, 1.80, 2.20, 2.70].iter().map(|a| at(*a).into()).collect(); k.pipe(&p, 0.020, 6, if black { S::PLATE_RUST } else { S::COPPER_PIPE }); }
        }
    }
    // ---- a tail of three long sheets
    for (i, x) in [-0.11f32, 0.0, 0.11].into_iter().enumerate() {
        let (a, b) = (c(-0.62) + up * 0.05 + Vec3::X * x * 0.4, c(-1.16 - 0.07 * (i == 1) as i32 as f32) + up * (-0.02 + 0.02 * i as f32) + Vec3::X * x * 1.5);
        k.beam(a.into(), b.into(), 0.115, 0.014, iron);
    }
    // ---- where one fills it, and a plate with its number
    k.lathe(back(-0.10, 0.36), up.into(), &[[0.065, 0.0], [0.065, 0.050], [0.082, 0.056], [0.082, 0.078], [0.030, 0.092]], 10, brass);
    k.flange((c(0.30) - up * 0.33).into(), (-up).into(), 0.085, 6, iron);
    k.gut(&[(c(0.30) - up * 0.33, 0.066), (c(0.18) - up * 0.45, 0.058), (c(-0.06) - up * 0.44, 0.060), (c(-0.16) - up * 0.30, 0.070)], 8, S::GULLET);
}

/// One wing: ribs of steel that turn about one pin, and black silk from each to the next; folded they lie along its side, and one cannot tell what it is.
fn wing(k: &mut Bench, name: &str, x: f32, brass: Stuff, black: bool, variant: u8) {
    let at = [x * WING[0], WING[1], WING[2]];
    // (folded: along the body, its tips at the tail)
    let w = k.bone_r(name, at, [-57.0, 0.0, 0.0]);
    k.on(w, |k| {
        k.lathe([0.0, 0.0, 0.075], [0.0, 0.0, -1.0], &[[0.050, 0.0], [0.064, 0.012], [0.064, 0.130], [0.050, 0.150]], 9, S::STEEL);
        for i in 0..RIBS {
            let z = 0.052 - 0.021 * i as f32;
            let far = SPAN * [0.86, 0.96, 1.0, 1.0, 0.95, 0.84][i];
            // it bends forward at its end, as a roof does over whoever stands under it
            let on = |r: f32, a: f32| { let (s, c) = a.to_radians().sin_cos(); let u = r / SPAN; Vec3::new(-x * s * r, -c * r, z - 0.46 * u * u) };
            k.part(&format!("{name}{i}"), [0.0; 3], |k| {
                k.gut(&[(on(0.02, 0.0), 0.012), (on(far * 0.35, 0.0), 0.0095), (on(far * 0.70, 0.0), 0.0080), (on(far, 0.0), 0.0055)], 5, S::STEEL);
                k.lathe(on(far - 0.004, 0.0).into(), (on(far, 0.0) - on(far * 0.9, 0.0)).into(), &[[0.004, 0.0], [0.011, 0.012], [0.004, 0.026]], 6, brass);
                // (one panel is out of another umbrella)
                let m = if variant == 2 && i == 3 { Stuff::new(FADED, Weave::Cast).run(0.3).polish(0.1).grain(0.6) } else { silk(black) };
                let r = [0.07f32, 0.36, 0.70, 1.0];
                for j in 0..3 { for (a, b, p, q) in [(0.0f32, -11.0f32, 1.0f32, 0.945f32), (-11.0, -22.0, 0.945, 1.0)] {
                    let (e, f) = (if j == 2 { (p, q) } else { (1.0, 1.0) }, if j == 0 { 1.0 } else { 1.0 });
                    k.quad([on(far * r[j] * f, a), on(far * r[j + 1] * e.0, a), on(far * r[j + 1] * e.1, b), on(far * r[j] * f, b)], None, m);
                } }
                // the stay under it, half way
                k.beam(on(far * 0.22, -1.5).into(), on(far * 0.55, -9.0).into(), 0.007, 0.007, S::STEEL);
            });
        }
    });
}
/// So far each rib of a wing stands out when it is open, in degrees from where it lies folded; and how far the whole of it comes forward.
pub fn spread(i: usize) -> f32 {
    26.0 + 24.5 * i as f32
}
pub const FORWARD: f32 = 63.0;

/// The other leg, drawn up under it: from the knee down it is an umbrella stand. There is one in it.
fn drawn_up(k: &mut Bench, bone: Stuff, iron: Stuff, brass: Stuff, black: bool) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let knee = v(-0.24, -0.34, -0.34);
    k.gut(&[(v(-0.14, 0.14, 0.02), 0.125), (v(-0.19, -0.02, -0.12), 0.092), (v(-0.23, -0.22, -0.27), 0.058), (knee, 0.066)], 8, bone);
    k.gut(&[(v(-0.08, 0.02, 0.06), 0.012), (v(-0.12, -0.16, -0.14), 0.024), (v(-0.19, -0.34, -0.31), 0.010)], 5, S::SINEW);
    k.part("stand", knee.into(), |k| {
        k.tube([-0.085, 0.0, 0.0], [0.085, 0.0, 0.0], 0.052, 9, S::STEEL);
        k.gut(&[(v(0.0, 0.0, 0.0), 0.040), (v(0.0, -0.10, 0.02), 0.030), (v(0.0, -0.19, 0.0), 0.034)], 7, iron);
        // two rings and a pan of cast iron, six bars between them
        for (y, r) in [(-0.20f32, 0.125f32), (-0.52, 0.112)] { let p: Vec<P3> = (0..=10).map(|i| { let a = i as f32 / 10.0 * TAU; [a.cos() * r, y, a.sin() * r] }).collect(); k.pipe(&p, 0.012, 5, iron); }
        for i in 0..6 { let a = i as f32 / 6.0 * TAU + 0.3; k.gut(&[(v(a.cos() * 0.125, -0.20, a.sin() * 0.125), 0.007), (v(a.cos() * 0.098, -0.36, a.sin() * 0.098), 0.009), (v(a.cos() * 0.120, -0.70, a.sin() * 0.120), 0.007)], 4, iron); }
        for i in 0..3 { let a = i as f32 / 3.0 * TAU + 0.3; k.beam([a.cos() * 0.124, -0.205, a.sin() * 0.124], [0.0, -0.185, 0.0], 0.014, 0.014, iron); }
        k.vessel([0.0, -0.765, 0.0], &[[0.070, 0.0], [0.125, 0.020], [0.140, 0.062]], 0.012, 10, S::ENAMEL_GREEN, S::PLATE_DARK);
        // an umbrella that nobody has come back for
        k.within(Affine3A::from_translation(v(0.052, -0.728, 0.020)) * Affine3A::from_quat(Quat::from_rotation_z(-0.085) * Quat::from_rotation_x(0.05)), |k| {
            k.gut(&[(v(0.0, 0.0, 0.0), 0.006), (v(0.0, 0.06, 0.0), 0.016), (v(0.0, 0.34, 0.0), 0.034), (v(0.0, 0.50, 0.0), 0.030), (v(0.0, 0.56, 0.0), 0.012)], 7, silk(black));
            k.tube([0.0, 0.40, 0.0], [0.0, 0.425, 0.0], 0.0365, 7, S::HIDE);
            k.gut(&[(v(0.0, 0.55, 0.0), 0.008), (v(0.0, 0.74, 0.0), 0.009), (v(0.018, 0.785, 0.0), 0.010), (v(0.052, 0.782, 0.0), 0.010), (v(0.066, 0.745, 0.0), 0.009)], 6, S::HIDE);
        });
        k.tube([-0.090, -0.225, 0.02], [-0.090, -0.170, 0.02], 0.012, 5, brass);
    });
}

/// Felt on the inside of a hand.
fn pads(k: &mut Bench, a: usize, black: bool) {
    let tool = k.arms[a].tool;
    let m = cradle::felt(black).rust(0.0, 1.0);
    k.on(tool, |k| { k.loft(&[([0.0, -HAND * 0.40, 0.030], [HAND * 0.44, 0.030], 2.6), ([0.0, -HAND * 0.58, 0.034], [HAND * 0.52, 0.042], 2.6), ([0.0, -HAND * 0.76, 0.028], [HAND * 0.44, 0.028], 2.6)], [0.0, -1.0, 0.0], 8, m); });
}

/// Nine vertebrae, and at the end of them a small skull, two eyes that are not alike, and the bill.
fn neck(k: &mut Bench, body: Id, bone: Stuff, iron: Stuff, brass: Stuff, black: bool, variant: u8) -> Id {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    // ---- an arm without an elbow that is made here, because its joints are longer than others have them
    let foot = k.on(body, |k| k.bone_r("neck.foot", NAPE, [-41.0, 0.0, 0.0]));
    k.on(foot, |k| { k.lathe([0.0, -0.10, 0.0], [0.0, 1.0, 0.0], &[[0.150, 0.0], [0.165, 0.045], [0.130, 0.100], [0.105, 0.150]], 10, iron); });
    let upper = k.on(foot, |k| k.bone("neck.upper", [0.0; 3]));
    let fore = k.on(upper, |k| k.bone("neck.fore", [0.0; 3]));
    let wrist = k.on(fore, |k| k.bone("neck.wrist", [0.0; 3]));
    let tool = k.on(wrist, |k| k.bone("neck.tool", [0.0; 3]));
    const N: usize = 9;
    let one = NECK / N as f32;
    let links: Vec<Id> = (0..N).map(|i| {
        let q = k.free_bone(format!("neck.{i}"));
        let g = 1.0 - 0.052 * i as f32;
        // (the fourth was broken once, and what it was mended with is not bone)
        let m = if i == 3 && variant != 2 { if black { S::PLATE_RUST } else { S::COPPER_PIPE } } else { bone };
        k.on(q, |k| {
            let r = |w: f32, d: f32| [w * g, d * g];
            k.loft(&[([0.0, -one * 0.50, 0.0], r(0.186, 0.160), 2.6), ([0.0, -one * 0.34, 0.0], r(0.158, 0.140), 2.4), ([0.0, 0.0, 0.0], r(0.110, 0.112), 2.2), ([0.0, one * 0.32, 0.0], r(0.142, 0.130), 2.4), ([0.0, one * 0.47, 0.0], r(0.172, 0.150), 2.6)], [0.0, 1.0, 0.0], 8, m);
            // a spur behind, and two wings that lie back along the next
            k.gut(&[(v(0.0, one * 0.22, 0.055 * g), 0.034 * g), (v(0.0, one * 0.02, 0.130 * g), 0.023 * g), (v(0.0, -one * 0.30, 0.172 * g), 0.007)], 5, m);
            for x in [-1.0f32, 1.0] { k.gut(&[(v(x * 0.062 * g, one * 0.30, 0.0), 0.030 * g), (v(x * 0.122 * g, one * 0.10, 0.018), 0.019 * g), (v(x * 0.136 * g, -one * 0.34, 0.030), 0.006)], 5, m); }
            k.tube([0.0, one * 0.42, 0.0], [0.0, one * 0.60, 0.0], 0.064 * g, 7, S::RUBBER);
            k.gut(&[(v(0.0, -one * 0.58, -0.080 * g), 0.015), (v(0.0, 0.0, -0.096 * g), 0.020), (v(0.0, one * 0.58, -0.078 * g), 0.015)], 5, S::HOSE);
        });
        q
    }).collect();
    k.joins.push(Join::Cord(Cord { links, a: (foot, v(0.0, 0.05, 0.0), Vec3::Y), b: (tool, v(0.0, 0.03, 0.012), v(0.0, 0.76, 0.65)), long: NECK, stiff: 1.0, hang: 0.18, chain: false, live: 0.004 }));
    let hung = k.rest_of(foot).inverse();
    let home = (hung.transform_point3(REST.0.into()), hung.transform_vector3(Vec3::from(REST.1).normalize()));
    k.on(tool, |k| {
        // ---- the skull: hardly larger than what it does with it
        k.loft(&[([0.0, 0.075, 0.010], [0.070, 0.080], 2.2), ([0.0, 0.020, -0.012], [0.128, 0.140], 2.3), ([0.0, -0.070, -0.024], [0.146, 0.158], 2.4), ([0.0, -0.150, -0.014], [0.110, 0.120], 2.4), ([0.0, -0.205, 0.0], [0.074, 0.086], 2.6)], [0.0, -1.0, 0.0], 9, bone);
        for x in [-1.0f32, 1.0] { k.gut(&[(v(x * 0.040, 0.050, 0.060), 0.010), (v(x * 0.074, -0.060, 0.058), 0.015), (v(x * 0.046, -0.200, 0.030), 0.009)], 5, S::SINEW); }
        // three long wires at the nape, laid back
        for (i, (x, l)) in [(-0.020f32, 0.44f32), (0.0, 0.56), (0.022, 0.40)].into_iter().enumerate() { k.gut(&[(v(x, 0.030, -0.072), 0.007), (v(x * 1.6, l * 0.42, -0.118 - 0.010 * i as f32), 0.0055), (v(x * 3.0, l, -0.092), 0.0025)], 5, S::STEEL); }
        // the one on its left sees: a lamp behind a lens. The other is a watchmaker's glass
        k.lathe([-0.062, -0.075, -0.036], [-1.0, 0.0, -0.12], &[[0.044, 0.0], [0.046, 0.014], [0.036, 0.020]], 10, brass);
        k.part("eye", [-0.082, -0.075, -0.038], |k| { k.lathe([0.006, 0.0, 0.0], [-1.0, 0.0, -0.12], &[[0.033, 0.0], [0.028, 0.010], [0.012, 0.016]], 9, if black { S::LAMP_COLD } else { S::LAMP_AMBER }); k.cube([-0.0125, 0.0, 0.0], [0.006, 0.010, 0.030], S::BLACK_IRON); k.lamp([-0.09, 0.0, -0.01], if black { [0.55, 0.80, 1.0] } else { [1.0, 0.70, 0.36] }, 2.7); });
        k.part("eye.lid", [-0.080, -0.075, -0.038], |k| { k.lathe([0.0, 0.0, 0.0], [-1.0, 0.0, -0.12], &[[0.040, 0.0], [0.034, 0.014], [0.014, 0.021]], 9, bone); });
        k.lathe([0.064, -0.075, -0.036], [1.0, 0.0, -0.12], &[[0.042, 0.0], [0.040, 0.050], [0.050, 0.056], [0.050, 0.066]], 10, S::BLACK_IRON);
        k.lathe([0.118, -0.075, -0.042], [1.0, 0.0, -0.12], &[[0.042, 0.0], [0.030, 0.010]], 10, S::GLASS);
        // ---- two blades as long as an arm
        for (n, z) in [("bill.u", -0.024f32), ("bill.l", 0.020)] {
            let up = z < 0.0;
            let l = BILL - 0.180;
            k.part(n, [0.0, -0.180, z], |k| {
                let w = if up { 1.0f32 } else { 0.82 };
                let y = |u: f32| -0.012 - l * u;
                let d = if up { -1.0f32 } else { 1.0 };
                k.tube([-0.042, 0.0, 0.0], [0.042, 0.0, 0.0], 0.022, 8, S::STEEL);
                k.loft(&[([0.0, 0.0, d * 0.008], [0.058 * w, 0.046], 2.4), ([0.0, y(0.16), d * 0.010], [0.048 * w, 0.036], 2.3)], [0.0, -1.0, 0.0], 7, iron);
                // a ridge outside, and inside an edge that meets the other
                let row = [(0.14f32, 0.042f32, 0.030f32), (0.42, 0.034, 0.024), (0.72, 0.024, 0.018), (0.93, 0.013, 0.011), (1.0, 0.004, 0.004)];
                for q in row.windows(2) {
                    let ((a, wa, ha), (b, wb, hb)) = (q[0], q[1]);
                    let (ia, ib) = (-z + d * 0.0015, -z + d * 0.0015);
                    let c = |u: f32, x: f32, z: f32| [x * w, y(u), z];
                    let (oa, ob) = (ia + d * ha, ib + d * hb);
                    let ring = |u: f32, wide: f32, i: f32, o: f32| if d < 0.0 { [c(u, -wide * 0.24, o), c(u, wide * 0.24, o), c(u, wide * 0.5, i), c(u, -wide * 0.5, i)] } else { [c(u, -wide * 0.5, i), c(u, wide * 0.5, i), c(u, wide * 0.24, o), c(u, -wide * 0.24, o)] };
                    let (lo, hi) = (ring(b, wb, ib, ob), ring(a, wa, ia, oa));
                    k.hull([lo[0], lo[1], lo[2], lo[3], hi[0], hi[1], hi[2], hi[3]], S::BLADE);
                }
            });
        }
    });
    k.arms.push(Arm { name: "neck".into(), foot, upper, fore, wrist, tool, lift: 0.0, lead: 0.0, l1: NECK * 0.5, l2: NECK * 0.5, l3: BILL, bend: 1.0, fingers: vec![], home, free: true });
    let n = k.arms.len() - 1;
    // (its crown is up when it looks ahead and in front when it looks down, and its joints lie by its own left and right)
    k.sideways.push(n);
    k.shortest.push(n);
    tool
}

/// A pane of milk glass with a lamp behind it, on a stalk; and under it a counter, two figures.
fn pane(k: &mut Bench, bone: Stuff, iron: Stuff, brass: Stuff, black: bool) {
    let c = Vec3::from(PANE);
    let v = |x: f32, y: f32, z: f32| c + Vec3::new(x, y, z);
    k.lathe([c.x - 0.28, 0.0, c.z + 0.72], [0.0, 1.0, 0.0], &[[0.24, 0.0], [0.24, 0.035], [0.12, 0.075], [0.075, 0.15]], 10, iron);
    k.gut(&[(v(-0.28, -c.y + 0.05, 0.72), 0.074), (v(-0.30, -c.y + 0.34, 0.74), 0.048), (v(-0.34, -1.0, 0.76), 0.040), (v(-0.22, -0.34, 0.62), 0.046), (v(0.0, -0.06, 0.30), 0.058), (v(0.0, 0.0, 0.14), 0.064)], 8, bone);
    k.block([c.x - 0.28, 0.0, c.z + 0.72], [0.46, 1.8, 0.46]);
    k.lathe(v(0.0, 0.0, 0.16).into(), [0.0, 0.0, -1.0], &[[0.10, 0.0], [0.23, 0.045], [0.405, 0.105], [0.420, 0.140], [0.392, 0.150]], 18, S::PLATE_DARK);
    k.lathe(v(0.0, 0.0, 0.020).into(), [0.0, 0.0, -1.0], &[[0.422, 0.0], [0.434, 0.010], [0.434, 0.026], [0.396, 0.034], [0.386, 0.020]], 18, brass);
    k.part("pane", v(0.0, 0.0, 0.006).into(), |k| {
        k.lathe([0.0, 0.0, 0.006], [0.0, 0.0, -1.0], &[[0.388, 0.0], [0.386, 0.012], [0.250, 0.020], [0.010, 0.022]], 18, milk(black));
        k.lamp([0.0, 0.0, -0.02], if black { [0.60, 0.82, 1.0] } else { [1.0, 0.86, 0.58] }, 2.6);
    });
    for a in [0.6f32, 2.5, 4.3] { let d = Vec3::new(a.cos(), a.sin(), 0.0); k.gut(&[(v(0.0, 0.0, 0.10) + d * 0.40, 0.014), (v(0.0, 0.0, 0.0) + d * 0.462, 0.013), (v(0.0, 0.0, -0.045) + d * 0.405, 0.005)], 5, bone); }
    // ---- two drums with ten figures each
    let at = v(0.0, -0.545, 0.030);
    k.cube((at + Vec3::new(0.0, 0.0, 0.035)).into(), [0.30, 0.165, 0.11], S::PLATE_DARK).panel(F::Sides, 0.03);
    k.gut(&[(v(0.0, -0.40, 0.09), 0.020), (at + Vec3::new(0.0, 0.07, 0.05), 0.024)], 6, iron);
    for x in [-0.118f32, 0.0, 0.118] { k.cube((at + Vec3::new(x, 0.0, -0.030)).into(), [0.022, 0.150, 0.075], brass); }
    for (n, x) in [("tally0", 0.059f32), ("tally1", -0.059)] {
        k.part(n, (at + Vec3::new(x, 0.0, -0.010)).into(), |k| {
            k.tube([-0.044, 0.0, 0.0], [0.044, 0.0, 0.0], 0.050, 10, S::BLACK_IRON);
            for i in 0..10 {
                let q = Quat::from_rotation_x(i as f32 / 10.0 * TAU);
                let c = |x: f32, y: f32| q * Vec3::new(x, y, -0.0585);
                cradle::fine(k, [c(0.044, 0.019), c(0.044, -0.019), c(-0.044, -0.019), c(-0.044, 0.019)], q * Vec3::NEG_Z, 13, 7, S::ENAMEL, |t| {
                    let (paper, ink): (Rgba, Rgba) = ([214, 206, 184, 255], [26, 22, 22, 255]);
                    for y in 0..t.h { for x in 0..t.w { t.put(x, y, paper); } }
                    t.write(5, 1, &i.to_string(), 1, ink);
                });
            }
        });
    }
}

/// The gate for trunks that are nobody's: strips of rubber, and a few rollers.
fn gate(k: &mut Bench, iron: Stuff, black: bool) {
    let [x, y, z] = GATE;
    for (dx, w) in [(-0.50f32, 0.07f32), (0.50, 0.07)] { k.beam([x + dx, 0.0, z + 0.05], [x + dx, 1.90, z + 0.05], w, 0.10, iron); }
    k.beam([x - 0.54, 1.93, z + 0.05], [x + 0.54, 1.93, z + 0.05], 0.12, 0.09, iron);
    k.cube([x, 1.93, z - 0.012], [0.92, 0.07, 0.014], S::HAZARD);
    for i in 0..5 { k.part(&format!("strip{i}"), [x - 0.36 + 0.18 * i as f32, 1.88, z], |k| { k.cube([0.0, -0.72, 0.0], [0.172, 1.46, 0.012], if black { S::HOSE } else { S::RUBBER }); }); }
    for i in 0..4 { k.tube([x - 0.40, y - 0.065, z + 0.10 - 0.11 * i as f32], [x + 0.40, y - 0.065, z + 0.10 - 0.11 * i as f32], 0.045, 8, S::STEEL); }
    for dx in [-0.42f32, 0.42] { k.beam([x + dx, y - 0.07, z + 0.16], [x + dx, y - 0.07, z - 0.30], 0.035, 0.09, iron); k.beam([x + dx, 0.0, z - 0.24], [x + dx, y - 0.08, z - 0.24], 0.05, 0.05, iron); }
    k.block([x, 0.0, z], [1.10, 1.9, 0.55]);
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// How far its hands may go after whoever stands there.
const REACHES: [P3; 2] = [[-1.7, 0.9, -1.7], [1.7, 4.2, 0.4]];

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, REACHES);
    let b = |x: &str| rig.bone(x);
    let s = n.seed as u64;
    let (c, own) = (n.clock, idle(n));
    // ---- it breathes, and gives a little on the one leg
    let breath = (n.run * TAU / 7.4).sin();
    p.turn(b("body"), Vec3::X, 0.9 * breath + 0.5 * stir(c * 0.21, s ^ 2));
    p.turn(b("body"), Vec3::Z, 0.8 * stir(c * 0.17, s ^ 3));
    p.turn(b("stand"), Vec3::X, 2.4 * stir(c * 0.37, s ^ 5) - 1.2 * breath);
    p.turn(b("stand"), Vec3::Z, 2.0 * stir(c * 0.31, s ^ 6));
    for (w, x) in [("wing.r", 1.0f32), ("wing.l", -1.0)] { for i in 0..RIBS { p.turn(b(&format!("{w}{i}")), Vec3::Z, x * (0.6 * i as f32 + 0.35 * stir(c * 0.5 + i as f32, s ^ 9))); } }
    // ---- a drop falls into the tray, and the ring it makes runs to the edge
    let u = (c + s as f32 * 1.3).rem_euclid(6.8) / 1.9;
    p.grow[b("ripple") as usize] = Vec3::splat(if u < 1.0 { (u.sqrt() * 1.02).max(0.02) } else { GONE });
    p.slide(b("oil"), Vec3::Y * 0.0015 * stir(c * 0.6, s ^ 11));
    // ---- the eye that sees blinks; and the pane is dark as long as there is nothing before it
    let blink = (c * 0.23 + s as f32).rem_euclid(1.0) < 0.022 && n.awake > 0.0;
    p.grow[b("eye.lid") as usize] = Vec3::splat(if blink { 1.0 } else { GONE });
    for i in 0..HOLES { p.grow[b(&format!("hole{i}")) as usize] = Vec3::splat(GONE); }
    p.grow[b("root") as usize] = Vec3::splat(GONE);
    if let Some(l) = rig.lamps.iter().position(|l| l.bone == b("pane")) { p.lamp[l] *= 0.05; }
    for i in 0..5 { p.turn(b(&format!("strip{i}")), Vec3::X, 1.6 * stir(c * 0.4 + 0.7 * i as f32, s ^ 21)); }
    // ---- where its head is: never quite still; and what it does when nobody wants anything
    let still = [0.05 * stir(c * 0.19, s ^ 13), 0.06 * stir(c * 0.23, s ^ 14) + 0.012 * breath, 0.05 * stir(c * 0.16, s ^ 15)];
    let (at, way) = (Vec3::from(REST.0) + Vec3::from(still), Vec3::from(REST.1).normalize());
    let rests = Reach { from: Spot::At(at), to: Spot::At(at), mix: 1.0, arc: Vec3::ZERO, way: (Way::Dir(way), Way::Dir(way), 1.0), roll: 5.0 * stir(c * 0.12, s ^ 16), open: 0.4, shake: Vec3::ZERO };
    p.reach[rig.arm("neck")] = Some(rests);
    super::porter_idle::plays(rig, spec, p, n, "husk", ACT, &|q, i| practises(rig, q, i), &|q| notices(rig, q));
    let _ = own;
    cradle::habit(rig, p, n);
}
const ACT: f32 = 21.0;

/// The bill opens so far, in degrees.
pub(super) fn bill(s: &mut Score, rig: &Rig, t: f32, long: f32, deg: f32, e: Ease) -> f32 {
    s.go(rig.bone("bill.u"), Dof::RX, t, long, deg * 0.55, e);
    s.go(rig.bone("bill.l"), Dof::RX, t, long, -deg * 0.45, e)
}
/// Its wings open so far, 0 .. 1: first they come forward, and then the ribs go out one after another.
pub(super) fn wings(s: &mut Score, rig: &Rig, t: f32, long: f32, much: [f32; 2], e: Ease) -> f32 {
    for (i, (w, x)) in [("wing.r", 1.0f32), ("wing.l", -1.0)].into_iter().enumerate() {
        s.go(rig.bone(w), Dof::RX, t, long * 0.55, FORWARD * much[i].min(1.0), Ease::Soft);
        for r in 0..RIBS {
            let late = if much[i] > 0.05 { 0.30 + 0.05 * r as f32 } else { 0.05 * (RIBS - r) as f32 };
            s.go(rig.bone(&format!("{w}{r}")), Dof::RZ, t + long * late * 0.8, long * 0.55, x * spread(r) * much[i], e);
        }
    }
    t + long
}
/// What it does to pass the time: it fishes in its own tray, and what it finds there goes into the stand; it lays its feathers; it listens at the gate; it opens its wings and shuts them.
fn practises(rig: &Rig, s: &mut Score, i: u64) {
    let mut h = s.hand(rig.arm("neck"));
    let tray = Vec3::from(TRAY);
    let what = (s.dice.below(97) as u64 + i) % 4;
    let side = s.dice.sign();
    match what {
        0 => {
            // ---- it stands over the oil without a movement, and then it has it
            let o = Vec3::new(s.dice.range(-0.28, 0.0), 0.0, s.dice.range(-0.34, -0.16));
            let over = tray + o;
            s.point(&h, Way::Dir(Vec3::new(0.10, -0.97, 0.20).normalize()), 2.2);
            s.by(&mut h, 3.0, 2.6, Spot::At(over + Vec3::Y * 0.62), Ease::Soft, [-0.1, 0.3, -0.2]);
            s.roll(&h, side * 32.0, 0.5, Ease::Snap);
            let waits = s.dice.range(3.2, 5.4);
            s.by(&mut h, 3.0 + waits, waits - 0.4, Spot::At(over + Vec3::Y * 0.44), Ease::Stalk, [0.0; 3]);
            let hit = crate::pulse::on_beat(3.4 + waits);
            bill(s, rig, hit - 0.45, 0.3, 11.0, Ease::Soft);
            s.by(&mut h, hit, 0.13, Spot::At(over + Vec3::Y * 0.055), Ease::In, [0.0; 3]);
            bill(s, rig, hit, 0.07, 0.0, Ease::Hit);
            s.sound(hit, "arm.mill.slosh", Spot::At(over), 0.45, 1.3);
            s.sound(hit + 0.02, "arm.mill.beak", Spot::At(over), 0.40, 1.15);
            s.fx(hit, 0.35, Fx::Oil, Spot::At(over + Vec3::Y * 0.1), [0.0, 1.0, 0.0], 0.9);
            s.by(&mut h, hit + 0.9, 0.7, Spot::At(over + Vec3::new(-0.15, 0.72, -0.12)), Ease::Out, [0.0; 3]);
            s.fx(hit + 0.8, 1.6, Fx::Oil, Spot::On(rig.arms[h.arm].tool, Vec3::NEG_Y * BILL), [0.0, -1.0, 0.0], 0.35);
            // (into the stand with it. One hears that it is not the first)
            let stand = Spot::On(rig.bone("stand"), Vec3::new(-0.05, -0.12, -0.02));
            s.point(&h, Way::Dir(Vec3::new(0.10, -0.94, 0.32).normalize()), 1.2);
            s.roll(&h, 0.0, 0.8, Ease::Soft);
            s.by(&mut h, hit + 3.0, 1.7, stand, Ease::Soft, [-0.2, 0.25, -0.2]);
            bill(s, rig, hit + 3.2, 0.15, 14.0, Ease::Out);
            s.sound(hit + 3.55, "arm.mill.zing", Spot::On(rig.bone("stand"), Vec3::NEG_Y * 0.74), 0.30, 1.2);
            s.go(rig.bone("stand"), Dof::RZ, hit + 3.5, 0.2, 4.0 * side, Ease::Out);
            s.go(rig.bone("stand"), Dof::RZ, hit + 3.7, 1.2, 0.0, Ease::Soft);
            bill(s, rig, hit + 4.0, 0.3, 0.0, Ease::Soft);
            h.t = h.t.max(hit + 4.2);
            s.home(&mut h, 2.2);
        }
        1 => {
            // ---- its feathers: one rib after another is lifted a little and drawn through the bill
            let w = if side > 0.0 { "wing.r" } else { "wing.l" };
            for n in 0..3usize {
                let t = 1.4 + 5.2 * n as f32;
                let r = rig.bone(&format!("{w}{}", RIBS - 1 - n));
                s.go(r, Dof::RZ, t - 0.8, 1.0, side * (15.0 + 4.0 * n as f32), Ease::Soft);
                let on = |u: f32| Spot::On(r, Vec3::new(-side * 0.02, -SPAN * u, -0.46 * u * u - 0.02));
                s.point(&h, Way::Dir(Vec3::new(0.35 * side, -0.80, 0.48).normalize()), 0.9);
                s.by(&mut h, t + 0.6, 1.5, on(0.30), Ease::Soft, [-0.25 * side, 0.2, -0.35]);
                bill(s, rig, t + 0.2, 0.3, 7.0, Ease::Soft);
                bill(s, rig, t + 0.7, 0.15, 1.2, Ease::Hit);
                s.by(&mut h, t + 2.7, 2.0, on(0.86), Ease::Oil, [0.0; 3]);
                s.hum_to(t + 0.7, 1.9, "arm.on.mill.brush", on(0.6), [0.08, 0.14], [0.9, 1.5]);
                bill(s, rig, t + 2.7, 0.2, 5.0, Ease::Out);
                s.go(r, Dof::RZ, t + 2.9, 1.1, 0.0, Ease::Soft);
                s.sound(t + 3.0, "arm.mill.snick", on(0.9), 0.20, 1.2);
            }
            bill(s, rig, 16.6, 0.3, 0.0, Ease::Soft);
            h.t = h.t.max(16.2);
            s.home(&mut h, 2.0);
        }
        2 => {
            // ---- is there anybody behind the strips? It knocks; it listens with one side, and with the other
            let at = Vec3::from(GATE) + Vec3::new(-0.06, 1.10, -0.06);
            s.point(&h, Way::Dir(Vec3::new(0.52, -0.30, 0.80).normalize()), 1.8);
            s.by(&mut h, 2.8, 2.5, Spot::At(at + Vec3::new(-0.10, 0.05, -0.26)), Ease::Soft, [0.2, 0.5, -0.5]);
            let n = s.dice.int(2, 3);
            for q in 0..n {
                let t = 3.4 + 0.42 * q as f32;
                s.by(&mut h, t, 0.10, Spot::At(at), Ease::Hit, [0.0; 3]);
                s.sound(t, "arm.mill.knock", Spot::At(at), 0.30, 1.35);
                s.go(rig.bone("strip2"), Dof::RX, t, 0.08, 5.0, Ease::Out);
                s.go(rig.bone("strip2"), Dof::RX, t + 0.1, 0.9, 0.0, Ease::Soft);
                s.by(&mut h, t + 0.26, 0.16, Spot::At(at + Vec3::new(-0.05, 0.02, -0.13)), Ease::Out, [0.0; 3]);
            }
            for (t, deg) in [(5.2f32, 52.0f32), (8.4, -46.0), (11.0, 20.0)] { h.t = h.t.max(t); s.roll(&h, side * deg, 0.45, Ease::Snap); s.sound(t, "arm.mill.joint", Spot::On(rig.arms[h.arm].tool, Vec3::ZERO), 0.14, 1.5); }
            h.t = h.t.max(12.6);
            s.home(&mut h, 2.6);
        }
        _ => {
            // ---- it opens them half way, shakes them, and folds them again: there was nothing to be seen
            let t = 2.2;
            s.point(&h, Way::Dir(Vec3::new(-0.30, -0.88, -0.36).normalize()), 1.4);
            s.by(&mut h, t + 0.4, 1.8, Spot::At(Vec3::new(-0.42, 2.10, -0.42)), Ease::Soft, [0.0, 0.1, 0.0]);
            let much = [s.dice.range(0.55, 0.85), s.dice.range(0.55, 0.85)];
            wings(s, rig, t, 2.6, much, Ease::Soft);
            s.hum_to(t + 0.3, 2.0, "arm.on.mill.brush", Spot::On(rig.bone("wing.r"), Vec3::NEG_Y * 0.8), [0.05, 0.16], [0.7, 1.1]);
            for q in 0..5 { let u = t + 3.4 + 0.22 * q as f32; let d = if q % 2 == 0 { 7.0 } else { -7.0 }; for (w, x) in [("wing.r", 1.0f32), ("wing.l", -1.0)] { s.go(rig.bone(w), Dof::RZ, u, 0.2, x * d, Ease::Soft); } }
            for w in ["wing.r", "wing.l"] { s.go(rig.bone(w), Dof::RZ, t + 4.6, 0.3, 0.0, Ease::Soft); }
            s.sound(t + 3.5, "arm.mill.umbrella", Spot::On(rig.bone("wing.r"), Vec3::NEG_Y * 0.6), 0.35, 1.0);
            s.fx(t + 3.5, 0.9, Fx::Dust, Spot::On(rig.bone("wing.r"), Vec3::NEG_Y * 1.0), [0.0, -1.0, 0.0], 0.6);
            let waits = s.dice.range(1.5, 4.0);
            wings(s, rig, t + 5.4 + waits, 2.0, [0.0; 2], Ease::Soft);
            s.sound(t + 7.2 + waits, "arm.mill.furl", Spot::On(rig.bone("body"), Vec3::Y * 0.4), 0.35, 1.0);
            h.t = h.t.max(t + 7.6 + waits);
            s.home(&mut h, 2.4);
        }
    }
}
/// Somebody comes: whatever it was about, it stops, and looks at them with the one eye, and then with the other.
fn notices(rig: &Rig, s: &mut Score) {
    let you = Spot::On(rig.bone("you"), Vec3::ZERO);
    let near = Spot::On(rig.bone("you.near"), Vec3::ZERO);
    let mut h = s.hand(rig.arm("neck"));
    s.leaves(rig.arm("neck"), 0.4);
    let o = [s.dice.range(-0.75, -0.55), s.dice.range(1.25, 1.55), s.dice.range(0.85, 1.05)];
    s.point(&h, Way::To(you), 0.5);
    s.by(&mut h, 0.9, 0.8, near.off(o), Ease::Out, [0.0; 3]);
    let first = s.dice.sign();
    s.roll(&h, first * 40.0, 0.4, Ease::Snap);
    s.sound(0.9, "arm.mill.joint", near.off(o), 0.18, 1.4);
    h.t = 3.4;
    s.roll(&h, -first * 44.0, 0.45, Ease::Snap);
    s.sound(3.4, "arm.mill.joint", near.off(o), 0.15, 1.3);
    s.by(&mut h, 5.0, 1.2, near.off([o[0] * 0.8, o[1] - 0.25, o[2] - 0.25]), Ease::Stalk, [0.0; 3]);
    h.t = 7.2;
    s.roll(&h, first * 12.0, 0.8, Ease::Soft);
    s.end(12.0);
}
