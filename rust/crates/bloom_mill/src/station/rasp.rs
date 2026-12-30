//! The cricket. It sits up on its bench; its hind legs, two files of a metre, stand over its back, and sing when they rub. Its wing cases stand open, and are three hundred and twenty locks
//! ([`LOCKS`]). One of the locks is a sardine tin.
//!
//! Whatever wants an edge, a point, a foot, a tooth comes to it: a finger that is to open doors, a trigger, the governor of whoever is in the thing ([`BIT`] and the others). The two small arms at its
//! breast hold and fetch; the legs file, by turns. Beside it, over a box of sand, stands a round pane of milk glass with a lamp behind it, as toolmakers have them to look at the teeth of a key: on
//! it the edge that is being cut stands as large as a loaf, and one sees it change notch by notch ([`TEETH`]). With every stroke the file sings a little higher, until it has the note it was after.
//!
//! What it does with somebody is in `rasp_score.rs`, what is said there in `rasp_lines.rs`. Where something is asked somebody of the house stands beside it and holds the glass, and asks.

use super::cradle;
use super::*;
use crate::arm::{Make as Manner, Size, Tool};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::{Ramp, Rgba, Stuff, Weave};
use crate::rig::{Reach, Spot, Way};
use crate::score::{Dof, Ease};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "rasp",
    name: "the cricket",
    sort: Sort::Station,
    room: [4.4, 4.0, 4.2],
    options: &[
        Choice { id: "bit", name: "Which door was that?", about: "A finger for every door that she knows. One of them stays a finger.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "trigger", name: "A kilo and a half", about: "Ten clicks. The eleventh is none.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "governor", name: "It holds, or it is out", about: "Say that you may not.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "edge", name: "An edge", about: "Forty strokes of a file, and then through a hanging hair.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "point", name: "A point", about: "The needle, held in her own hand.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "foot", name: "A foot", about: "Iron over the end. It knocks twice on the floor.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "gloss", name: "For the window", about: "Felt in place of the files. The bullet holes stay.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
    ],
    build,
    habit,
    score: super::rasp_score::score,
    view: [1.90, 20.0, 3.0, 5.8],
};
pub use super::rasp_lines::LINES;
pub const BIT: u8 = 0;
pub const TRIGGER: u8 = 1;
pub const GOVERNOR: u8 = 2;
pub const EDGE: u8 = 3;
pub const POINT: u8 = 4;
pub const FOOT: u8 = 5;
pub const GLOSS: u8 = 6;

// ------------------------------------------------------------------------------------------------ where everything is

/// Where the thing is worked at: the end of it that is wanted lies there.
pub const WORK: P3 = [0.02, 1.52, -0.06];
/// The pane, which way it looks, how large it is, and so many teeth stand on it.
pub const PANE: P3 = [1.34, 2.02, 0.02];
pub const LOOKS: P3 = [-0.74, -0.05, -0.67];
pub const ROUND: f32 = 0.31;
pub const TEETH: usize = 12;
/// How high a tooth stands on it when nothing has been cut from it.
pub const TOOTH: f32 = 0.24;
/// The mouth of the box of sand.
pub const SAND: P3 = [1.12, 1.40, -0.04];
/// The locks: so many in all, and in each case so many across and down. Where the case on the side of the street has its hinge, and how far it stands open.
pub const LOCKS: usize = 320;
const ACROSS: usize = 10;
const DOWN: usize = 16;
const CELL: f32 = 0.078;
const HINGE: P3 = [0.17, 2.52, 1.47];
const OPEN: f32 = 24.0;
/// The three that are tried: across from the hinge, and down.
const TRIED: [(usize, usize); 3] = [(5, 6), (3, 8), (6, 9)];
/// The empty one, the last of them all.
const LAST: (usize, usize) = (9, 15);
const TIN: (usize, usize) = (4, 7);
/// Its legs: what stands over its back is a file, so long.
const LEG: Size = Size { upper: 1.10, fore: 0.66, heft: 0.075 };
pub const FILE: f32 = 1.0;
const HIP: P3 = [0.38, 1.12, 1.06];
/// What it holds and fetches with.
const SMALL: Size = Size { upper: 0.96, fore: 0.92, heft: 0.052 };
pub const GRIP: f32 = 0.22;
pub const FINGERS: f32 = 0.17;
const BREAST: P3 = [0.27, 1.62, 0.78];
/// The little drawer with what it needs, open beside it on the bench; and what is in it, one beside the other.
pub const DRAWER: P3 = [0.70, 0.80, 0.42];

/// What it is cased in: old bronze, nearly black where nothing rubs it; and in the black house coal.
const BRONZE: Ramp = [0x17130F, 0x2A2219, 0x413624, 0x5E4F32, 0x826F46, 0xB09A66];
const COALS: Ramp = [0x141417, 0x1F1F24, 0x2D2D34, 0x3E3E47, 0x555560, 0x7C7C8A];
fn shine(black: bool) -> Stuff {
    Stuff::new(if black { COALS } else { BRONZE }, Weave::Cast).run(0.1).polish(0.75).edge(0.9)
}
fn at_rest(x: f32) -> (Vec3, Vec3) {
    (Vec3::new(x * 0.17, 1.60, 0.10), Vec3::new(-x * 0.36, -0.55, -0.75).normalize())
}
fn upright(x: f32) -> (Vec3, Vec3) {
    (Vec3::new(x * 0.055, 3.40, 1.18), Vec3::new(-x * 0.165, 0.98, -0.06).normalize())
}
/// Where a lock is, on the case of its side, in the case's own space: the hinge is at its upper inner corner, the case goes down and out from there.
fn cell(x: f32, (i, j): (usize, usize)) -> Vec3 {
    Vec3::new(x * (0.085 + (i as f32 + 0.5) * CELL), -0.075 - (j as f32 + 0.5) * CELL, -0.018)
}
/// How the case on that side stands when it is open.
fn case(x: f32) -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_y((x * -OPEN).to_radians()) * Quat::from_rotation_z((x * 6.0).to_radians()), Vec3::from(HINGE) * Vec3::new(x, 1.0, 1.0))
}
/// The keyhole of one of the three that are tried, in the room, and which way one looks into it.
pub fn keyhole(n: usize) -> (Vec3, Vec3) {
    let c = case(-1.0);
    (c.transform_point3(cell(-1.0, TRIED[n]) - Vec3::Z * 0.012), c.transform_vector3(Vec3::Z).normalize())
}
/// The empty place at the end of the last row, and which way one looks into it.
pub fn last_place() -> (Vec3, Vec3) {
    let c = case(1.0);
    (c.transform_point3(cell(1.0, LAST) - Vec3::Z * 0.010), c.transform_vector3(Vec3::Z).normalize())
}

// ------------------------------------------------------------------------------------------------ what it looks like

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.rust(0.05, 5.0) } else { S::BONE.rust(0.06, 6.0) };
    let brass = if black { S::STEEL.rust(0.03, 4.0) } else { S::BRASS.rust(0.05, 4.0) };
    let iron = S::BLACK_IRON.rust(0.07, 6.0).run(0.35);
    idle::build(k);
    cradle::build(k, s);
    // ---- iron underfoot, and filings where they fall
    k.stand([0.0, 0.0, 0.02], [4.28, 0.022, 3.86], S::PLATE_DARK.rust(0.10, 9.0));
    k.stand([0.0, 0.0, -0.90], [2.36, 0.030, 1.62], S::TREAD.lit(0.75));
    for (x, z) in [(-2.04f32, -1.80f32), (2.04, -1.80), (-2.04, 1.82), (2.04, 1.82)] { k.bolt([x, 0.026, z], [0.0, 1.0, 0.0], 0.030, S::STEEL); }
    let mut d = crate::dice::Dice::new(5);
    for _ in 0..9 { let (a, r) = (d.range(0.0, TAU), d.range(0.05, 0.42)); k.cube_r([a.cos() * r * 1.3, 0.028, 0.16 + a.sin() * r * 0.5], [d.range(0.05, 0.14), 0.006, d.range(0.03, 0.08)], [0.0, d.range(0.0, 180.0), 0.0], S::STEEL.lit(0.8)); }
    bench(k, iron, brass, black);
    pane(k, iron, brass, black);
    cases(k, bone, brass, black, s.variant);
    body(k, bone, iron, brass, black);
    small(k, brass, black);
}

/// The bench it sits on, with a vice at either end that is not in use, and a drawer that is open.
fn bench(k: &mut Bench, iron: Stuff, brass: Stuff, black: bool) {
    let wood = Stuff::new([0x2A1B10, 0x3E2918, 0x553A23, 0x6D4C30, 0x866242, 0xA17E5A], Weave::Brushed).run(0.3).polish(0.18).grain(0.8);
    k.cube([0.0, 0.70, 1.02], [2.04, 0.085, 0.92], wood);
    k.cube([0.0, 0.70, 0.555], [2.06, 0.10, 0.025], iron);
    for x in [-0.88f32, 0.88] { for z in [0.68f32, 1.36] { k.cube([x, 0.33, z], [0.095, 0.66, 0.095], iron); } k.beam([x, 0.16, 0.68], [x, 0.16, 1.36], 0.05, 0.05, iron); }
    k.block([0.0, 0.0, 1.02], [2.04, 0.76, 0.92]);
    // ---- the drawer: blanks, a seal, screws, a needle; each in its own hollow
    let [x, y, z] = DRAWER;
    k.cube([x, y - 0.045, z], [0.40, 0.014, 0.24], wood.lit(0.7));
    for (c, s) in [([x, y - 0.020, z - 0.118], [0.40, 0.055, 0.010]), ([x, y - 0.020, z + 0.118], [0.40, 0.055, 0.010]), ([x - 0.198, y - 0.020, z], [0.010, 0.055, 0.24]), ([x + 0.198, y - 0.020, z], [0.010, 0.055, 0.24])] { k.cube(c, s, wood); }
    k.tube([x, y - 0.018, z - 0.123], [x, y - 0.018, z - 0.145], 0.014, 7, brass);
    for a in [-0.17f32, 0.17] { k.beam([x + a, y - 0.052, z + 0.11], [x + a, y - 0.052, z - 0.10], 0.016, 0.016, iron); }
    // ---- a small vice at the street end, with something in it that nobody has asked for again
    k.lathe([-0.82, 0.742, 0.72], [0.0, 1.0, 0.0], &[[0.085, 0.0], [0.085, 0.015], [0.045, 0.030], [0.045, 0.080]], 10, iron);
    for d in [-0.035f32, 0.035] { k.cube([-0.82 + d, 0.865, 0.72], [0.034, 0.100, 0.150], iron); }
    k.tube([-0.92, 0.845, 0.72], [-0.72, 0.845, 0.72], 0.012, 6, S::ROD);
    k.cube([-0.82, 0.935, 0.72], [0.012, 0.070, 0.090], if black { S::STEEL } else { S::COPPER });
}

/// A box of sand on three legs, and over it the pane on which one sees what is being cut.
fn pane(k: &mut Bench, iron: Stuff, brass: Stuff, black: bool) {
    let [x, y, z] = SAND;
    // (it is open towards the work)
    let m = S::PLATE_DARK.rust(0.14, 7.0);
    let (cx, w, h, d) = (x + 0.27, 0.54, 0.50, 0.46);
    for (c, s) in [([cx, y - h * 0.5, z], [w, 0.025, d]), ([cx, y + h * 0.5, z], [w, 0.025, d]), ([cx, y, z - d * 0.5], [w, h, 0.025]), ([cx, y, z + d * 0.5], [w, h, 0.025]), ([cx + w * 0.5, y, z], [0.025, h, d])] { k.cube(c, s, m); }
    k.cube([x + 0.10, y - 0.05, z], [0.05, 0.36, d - 0.04], S::HIDE.lit(0.8));
    k.part("sand", [x + 0.075, y - 0.16, z], |k| { k.loft(&[([0.0, -0.075, 0.0], [0.30, 0.42], 3.0), ([0.04, 0.0, 0.0], [0.18, 0.36], 2.4), ([0.08, 0.045, 0.0], [0.05, 0.22], 2.0)], [0.0, 1.0, 0.0], 9, Stuff::new([0x5A4A32, 0x776345, 0x93805B, 0xAE9A74, 0xC6B48E, 0xDCCCA8], Weave::Cast).run(0.0).polish(0.0).grain(1.0)); });
    for (a, c) in [(-0.20f32, -0.17f32), (0.22, -0.17), (0.02, 0.19)] { k.gut(&[(Vec3::new(cx + a, y - h * 0.5, z + c), 0.034), (Vec3::new(cx + a * 1.3, 0.62, z + c * 1.25), 0.022), (Vec3::new(cx + a * 1.5, 0.022, z + c * 1.5), 0.026)], 6, iron); }
    k.block([cx, 0.0, z], [0.62, 1.68, 0.52]);
    // ---- the pane: its own space looks along its -z
    let look = Vec3::from(LOOKS).normalize();
    let q = Quat::from_rotation_arc(Vec3::NEG_Z, Vec3::new(look.x, 0.0, look.z).normalize());
    let c = Vec3::from(PANE);
    k.gut(&[(Vec3::new(cx, y + h * 0.5, z + 0.08), 0.040), (c + q * Vec3::new(0.0, -0.36, 0.14), 0.032), (c + q * Vec3::new(0.0, -0.20, 0.16), 0.036)], 7, iron);
    k.within(Affine3A::from_rotation_translation(q, c), |k| {
        k.lathe([0.0, 0.0, 0.17], [0.0, 0.0, -1.0], &[[0.09, 0.0], [0.17, 0.04], [ROUND + 0.012, 0.11], [ROUND + 0.026, 0.145], [ROUND + 0.004, 0.158]], 18, S::PLATE_DARK);
        k.lathe([0.0, 0.0, 0.022], [0.0, 0.0, -1.0], &[[ROUND + 0.022, 0.0], [ROUND + 0.032, 0.010], [ROUND + 0.032, 0.022], [ROUND, 0.032], [ROUND - 0.008, 0.020]], 18, brass);
        k.part("pane", [0.0, 0.0, 0.004], |k| {
            let milk = Stuff::new(if black { [0x5E7486, 0x7890A2, 0x94ACBC, 0xB0C6D2, 0xCCDCE4, 0xE8F2F6] } else { [0x9A8C68, 0xB4A67E, 0xCCBF98, 0xDED4B0, 0xECE4C8, 0xF8F4E4] }, Weave::Enamel).run(0.0).grain(0.15).edge(0.0).polish(0.5).glow(0.44);
            k.lathe([0.0, 0.0, 0.006], [0.0, 0.0, -1.0], &[[ROUND - 0.004, 0.0], [ROUND - 0.006, 0.010], [0.010, 0.014]], 18, milk);
            k.lamp([0.0, 0.05, -0.06], if black { [0.46, 0.62, 0.76] } else { [0.78, 0.66, 0.44] }, 2.7);
        });
        // ---- what is cut stands on it as a shadow, tooth beside tooth
        let dark = Stuff::new([0x040404, 0x070708, 0x0B0B0D, 0x101013, 0x16161A, 0x202026], Weave::Cast).run(0.0).polish(0.0).edge(0.0);
        let one = (ROUND * 2.0 - 0.130) / TEETH as f32;
        k.part("shade", [0.0, -0.150, -0.014], |k| { k.cube([0.0, 0.0, 0.0], [ROUND * 1.52, 0.058, 0.004], dark); });
        for i in 0..TEETH { k.part(&format!("tooth{i}"), [(i as f32 - (TEETH as f32 - 1.0) * 0.5) * one, -0.124, -0.014], |k| { k.cube([0.0, TOOTH * 0.5, 0.0], [one * 1.02, TOOTH, 0.004], dark); }); }
        // (a hair-line across it, by which one measures)
        k.cube([0.0, 0.040, -0.0165], [ROUND * 1.70, 0.0022, 0.0012], S::ENAMEL_RED);
        k.cube([0.0, 0.0, -0.0165], [0.0022, ROUND * 1.70, 0.0012], S::ENAMEL_RED);
    });
}

/// Two wing cases that stand open: three hundred and twenty locks, no two of one kind. Painted, most of them; so many stand out of it.
fn cases(k: &mut Bench, bone: Stuff, brass: Stuff, black: bool, variant: u8) {
    for (n, x) in [("case.l", -1.0f32), ("case.r", 1.0)] {
        let (_, q, p) = case(x).to_scale_rotation_translation();
        let b = k.within(Affine3A::from_rotation_translation(q, p), |k| k.bone(n, [0.0; 3]));
        k.on(b, |k| {
            let (w, h) = (ACROSS as f32 * CELL, DOWN as f32 * CELL);
            let (x0, x1) = (x * 0.085, x * (0.085 + w));
            let (l, r) = (x0.min(x1), x0.max(x1));
            // ---- the shell of it, a little hollow behind, and a rib all round
            k.loft(&[([(l + r) * 0.5, -0.02, 0.030], [w * 0.80, 0.05], 3.4), ([(l + r) * 0.5, -0.30, 0.050], [w * 1.08, 0.09], 3.6), ([(l + r) * 0.5, -h * 0.75, 0.050], [w * 1.08, 0.09], 3.6), ([(l + r) * 0.5, -h - 0.14, 0.030], [w * 0.72, 0.05], 3.2)], [0.0, 1.0, 0.0], 10, shine(black));
            let v = |a: f32, b: f32| Vec3::new(a, b, 0.004);
            k.gut(&[(v(x * 0.02, -0.04), 0.030), (v(x * 0.05, -h * 0.5), 0.024), (v(x * 0.14, -h - 0.13), 0.020), (v(x * (w * 0.55), -h - 0.19), 0.017), (v(x * (w + 0.06), -h - 0.10), 0.018), (v(x * (w + 0.135), -h * 0.5), 0.020), (v(x * (w + 0.08), -0.02), 0.022), (v(x * (w * 0.5), 0.045), 0.024), (v(x * 0.02, -0.04), 0.030)], 6, bone);
            // ---- a hundred and sixty of them on one plate
            let seed = if x < 0.0 { 11u64 } else { 47 };
            let mut dice = crate::dice::Dice::new(seed);
            let kinds: Vec<(usize, u8)> = (0..ACROSS * DOWN).map(|_| (dice.below(6), dice.below(3) as u8)).collect();
            let taken: Vec<(usize, usize)> = if x < 0.0 { TRIED.to_vec() } else { vec![LAST, TIN] };
            cradle::fine(k, [Vec3::new(r, -0.075, -0.018), Vec3::new(r, -0.075 - h, -0.018), Vec3::new(l, -0.075 - h, -0.018), Vec3::new(l, -0.075, -0.018)], Vec3::NEG_Z, ACROSS as i32 * 8, DOWN as i32 * 8, S::PLATE_DARK, |t| {
                let hole: Rgba = [6, 6, 7, 255];
                for y in 0..t.h { for a in 0..t.w { let g = 26 + ((a * 7 + y * 13) % 5) as u8; t.put(a, y, [g, g, g + 2, 255]); } }
                for j in 0..DOWN { for i in 0..ACROSS {
                    // (which cell that is, seen from the hall: the outer edge is on the left there for the one, and on the right for the other)
                    let a = if x > 0.0 { ACROSS - 1 - i } else { i };
                    let (px, py) = (a as i32 * 8, j as i32 * 8);
                    if taken.contains(&(i, j)) { continue; }
                    let (kind, tone) = kinds[j * ACROSS + i];
                    let m: [Rgba; 2] = match (tone, black) { (0, false) => [[150, 118, 58, 255], [190, 156, 88, 255]], (1, false) => [[112, 108, 100, 255], [150, 146, 136, 255]], (0, true) => [[120, 126, 134, 255], [168, 176, 184, 255]], (1, true) => [[84, 88, 94, 255], [124, 128, 134, 255]], _ => [[70, 56, 46, 255], [98, 78, 62, 255]] };
                    let mut p = |a: i32, b: i32, c: Rgba| t.put(px + a, py + b, c);
                    match kind {
                        0 => { for b in 1..7 { for a in 2..6 { p(a, b, m[(b == 1) as usize]); } } p(3, 3, hole); p(4, 3, hole); p(3, 4, hole); p(4, 4, hole); p(4, 5, hole); }
                        1 => { for b in 1..7 { for a in 1..7 { if !((a == 1 || a == 6) && (b == 1 || b == 6)) { p(a, b, m[(b < 3) as usize]); } } } p(3, 4, hole); p(4, 4, hole); p(5, 4, hole); }
                        2 => { for b in 2..6 { for a in 1..7 { p(a, b, m[(b == 2) as usize]); } } p(3, 3, hole); p(3, 4, hole); }
                        3 => { for b in 0..8 { for a in 3..5 { p(a, b, m[(b % 3 == 0) as usize]); } } p(3, 5, hole); p(4, 5, hole); p(3, 6, hole); }
                        4 => { for b in 2..7 { for a in 1..7 { p(a, b, m[0]); } } for a in 2..6 { p(a, 1, m[1]); } p(2, 2, m[1]); p(5, 2, m[1]); p(3, 4, hole); p(4, 4, hole); p(4, 5, hole); p(4, 6, hole); }
                        _ => { for (a, b) in [(3, 1), (4, 1), (2, 2), (5, 2), (1, 3), (6, 3), (1, 4), (6, 4), (2, 5), (5, 5), (3, 6), (4, 6)] { p(a, b, m[1]); } for b in 2..6 { for a in 2..6 { if !((a == 2 || a == 5) && (b == 2 || b == 5)) { p(a, b, m[0]); } } } p(3, 3, hole); p(4, 3, hole); p(4, 4, hole); }
                    }
                } }
            });
            // ---- some of them stand out
            let mut d = crate::dice::Dice::new(seed ^ 5);
            let mut stood: Vec<(usize, usize)> = taken.clone();
            while stood.len() < taken.len() + 13 {
                let c = (d.below(ACROSS), d.below(DOWN));
                if stood.contains(&c) { continue; }
                stood.push(c);
                let p = cell(x, c);
                let m = [brass, S::STEEL, S::RUSTED][d.below(3)];
                match d.below(3) {
                    0 => { k.lathe(p.into(), [0.0, 0.0, -1.0], &[[0.032, 0.0], [0.029, 0.012], [0.020, 0.015]], 8, m); k.cube((p - Vec3::Z * 0.016).into(), [0.006, 0.020, 0.004], S::RUBBER.lit(0.4)); }
                    1 => { k.cube((p - Vec3::Z * 0.008).into(), [0.050, 0.060, 0.016], m); k.cube((p + Vec3::new(0.0, -0.006, -0.017)).into(), [0.008, 0.022, 0.003], S::RUBBER.lit(0.4)); }
                    _ => { k.cube((p + Vec3::new(0.0, -0.012, -0.012)).into(), [0.046, 0.038, 0.022], m); k.gut(&[(p + Vec3::new(-0.014, 0.004, -0.012), 0.0045), (p + Vec3::new(-0.013, 0.026, -0.012), 0.0045), (p + Vec3::new(0.013, 0.026, -0.012), 0.0045), (p + Vec3::new(0.014, 0.004, -0.012), 0.0045)], 5, S::STEEL); }
                }
            }
            // ---- the three that are tried, each with a barrel that turns, and beside it a small lamp that nobody sees unless it fits
            if x < 0.0 {
                for (i, c) in TRIED.into_iter().enumerate() {
                    let p = cell(x, c);
                    k.lathe((p + Vec3::Z * 0.004).into(), [0.0, 0.0, -1.0], &[[0.037, 0.0], [0.037, 0.008], [0.026, 0.012]], 10, brass);
                    k.part(&format!("lock{i}"), (p - Vec3::Z * 0.010).into(), |k| { k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.023, 0.0], [0.021, 0.010], [0.004, 0.011]], 9, S::STEEL); k.cube([0.0, 0.0, -0.0115], [0.0055, 0.032, 0.003], S::RUBBER.lit(0.3)); });
                    k.part(&format!("bolt{i}"), (p + Vec3::new(0.030, 0.0, -0.006)).into(), |k| { k.cube([0.020, 0.0, 0.0], [0.040, 0.016, 0.010], S::BLADE); });
                }
            } else {
                // (what one has for one's supper)
                let p = cell(x, TIN) - Vec3::Z * 0.010;
                k.cube(p.into(), [0.092, 0.060, 0.020], if variant == 1 { S::ENAMEL_RED } else { S::STEEL });
                k.cube((p - Vec3::Z * 0.0105).into(), [0.080, 0.048, 0.003], S::RUBBER.lit(0.35));
                k.tube((p + Vec3::new(-0.024, -0.030, -0.016)).into(), (p + Vec3::new(-0.024, 0.030, -0.016)).into(), 0.0095, 7, S::STEEL);
                k.gut(&[(p + Vec3::new(-0.024, 0.034, -0.016), 0.004), (p + Vec3::new(-0.024, 0.052, -0.016), 0.004), (p + Vec3::new(-0.010, 0.058, -0.016), 0.004), (p + Vec3::new(-0.018, 0.042, -0.016), 0.004)], 5, S::STEEL);
                // the last of them has nothing in it yet
                let p = cell(x, LAST);
                k.lathe((p + Vec3::Z * 0.004).into(), [0.0, 0.0, -1.0], &[[0.037, 0.0], [0.037, 0.009], [0.024, 0.012]], 10, brass);
                k.tube((p - Vec3::Z * 0.001).into(), (p - Vec3::Z * 0.0085).into(), 0.022, 8, S::RUBBER.lit(0.3));
            }
        });
    }
}

/// Its body: rings from the bench up, a saddle over its breast, a blunt head with two eyes and two wires; and four legs, of which two are files.
fn body(k: &mut Bench, bone: Stuff, iron: Stuff, brass: Stuff, black: bool) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let b = k.bone("body", [0.0, 0.78, 1.24]);
    let here = Affine3A::from_translation(-v(0.0, 0.78, 1.24));
    k.on(b, |k| {
        k.within(here, |k| {
            // ---- eight rings, one over the other, as such a body has them
            let path = [(v(0.0, 0.74, 1.52), 0.10f32), (v(0.0, 0.84, 1.44), 0.20), (v(0.0, 1.00, 1.36), 0.262), (v(0.0, 1.18, 1.27), 0.284), (v(0.0, 1.36, 1.17), 0.282), (v(0.0, 1.54, 1.07), 0.262), (v(0.0, 1.70, 0.98), 0.238)];
            for i in 0..path.len() - 1 {
                let ((a, ra), (c, rc)) = (path[i], path[i + 1]);
                k.gut(&[(a, ra * 0.93), (a.lerp(c, 0.12), ra * 1.03), (a.lerp(c, 0.85), rc * 0.99), (c, rc * 0.86)], 12, if i % 2 == 0 { shine(black) } else { S::PLATE_DARK });
                // (what lies open between two rings)
                k.gut(&[(a.lerp(c, 0.80), rc * 0.95), (c + (c - a) * 0.12, rc * 0.95)], 12, S::GULLET);
            }
            for i in 1..6 { let (p, r) = path[i]; for x in [-1.0f32, 1.0] { k.lathe((p + v(x * r * 0.92, 0.0, -r * 0.30)).into(), [x, 0.0, -0.30], &[[0.020, 0.0], [0.024, 0.006], [0.014, 0.010]], 7, brass); } }
            // ---- the saddle over its breast, and two ridges on it
            k.loft(&[([0.0, 1.58, 1.02], [0.52, 0.46], 2.6), ([0.0, 1.76, 0.94], [0.58, 0.50], 2.8), ([0.0, 1.92, 0.88], [0.50, 0.42], 2.6), ([0.0, 2.00, 0.85], [0.34, 0.30], 2.4)], [0.0, 1.0, -0.30], 12, shine(black));
            for x in [-1.0f32, 1.0] { k.gut(&[(v(x * 0.10, 1.60, 1.245), 0.012), (v(x * 0.12, 1.78, 1.20), 0.020), (v(x * 0.08, 1.96, 1.05), 0.010)], 5, bone); }
            // ---- what the cases hang from
            for x in [-1.0f32, 1.0] { let h = Vec3::from(HINGE) * v(x, 1.0, 1.0); k.gut(&[(v(x * 0.12, 1.86, 1.02), 0.050), (v(x * 0.15, 2.18, 1.28), 0.030), (h + v(0.0, -0.02, -0.02), 0.036)], 7, iron); k.tube((h + v(0.0, -0.09, 0.0)).into(), (h + v(0.0, 0.05, 0.0)).into(), 0.030, 8, S::STEEL); }
            // ---- two middle legs, that hold on to the bench
            for x in [-1.0f32, 1.0] {
                k.gut(&[(v(x * 0.24, 1.40, 1.05), 0.060), (v(x * 0.50, 1.46, 0.96), 0.044), (v(x * 0.72, 1.34, 0.88), 0.036)], 7, iron);
                k.gut(&[(v(x * 0.72, 1.36, 0.88), 0.038), (v(x * 0.80, 1.02, 0.78), 0.022), (v(x * 0.78, 0.76, 0.66), 0.024)], 6, bone);
                k.gut(&[(v(x * 0.78, 0.76, 0.66), 0.020), (v(x * 0.77, 0.742, 0.58), 0.016), (v(x * 0.76, 0.72, 0.52), 0.013), (v(x * 0.755, 0.64, 0.525), 0.005)], 5, iron);
                for j in 0..4 { let u = j as f32 / 4.0; k.cone(v(x * (0.735 + 0.06 * u), 1.24 - 0.40 * u, 0.85 - 0.11 * u).into(), v(x * (0.79 + 0.06 * u), 1.20 - 0.40 * u, 0.80 - 0.11 * u).into(), 0.007, 0.001, 4, iron); }
            }
            // ---- sockets for the four that move
            for x in [-1.0f32, 1.0] {
                let h = Vec3::from(HIP) * v(x, 1.0, 1.0);
                k.gut(&[(h + v(-x * 0.20, 0.02, 0.10), 0.120), (h, 0.110), (h + v(x * 0.05, 0.03, 0.02), 0.075)], 9, iron);
                let p = Vec3::from(BREAST) * v(x, 1.0, 1.0);
                k.gut(&[(p + v(-x * 0.12, 0.02, 0.06), 0.085), (p, 0.070)], 8, iron);
            }
        });
        // ---- the head
        let q = k.within(here, |k| k.bone("head", [0.0, 2.04, 0.80]));
        k.on(q, |k| {
            k.gut(&[(v(0.0, -0.10, 0.06), 0.120), (v(0.0, 0.00, 0.0), 0.105)], 9, S::GULLET);
            // blunt, higher than it is wide, and the face straight down
            k.loft(&[([0.0, 0.255, -0.050], [0.10, 0.12], 2.2), ([0.0, 0.215, -0.075], [0.26, 0.24], 2.4), ([0.0, 0.100, -0.100], [0.33, 0.29], 2.6), ([0.0, -0.020, -0.120], [0.30, 0.25], 2.6), ([0.0, -0.120, -0.140], [0.19, 0.17], 2.8)], [0.0, 1.0, 0.0], 12, shine(black));
            k.beam([0.0, 0.18, -0.205], [0.0, -0.08, -0.238], 0.020, 0.012, bone);
            // (a lamp on its brow, as those have it who work under ground: it looks where its hands are)
            k.gut(&[(v(0.0, 0.225, -0.10), 0.012), (v(0.0, 0.262, -0.20), 0.011), (v(0.0, 0.200, -0.270), 0.013)], 5, iron);
            k.lathe([0.0, 0.205, -0.262], [0.0, -0.50, -0.86], &[[0.018, 0.0], [0.040, 0.014], [0.052, 0.048], [0.056, 0.052]], 11, brass);
            k.lathe([0.0, 0.190, -0.288], [0.0, -0.50, -0.86], &[[0.040, 0.0], [0.030, 0.014], [0.008, 0.020]], 9, if black { S::LAMP_COLD } else { S::LAMP_AMBER.dyed(0xFFE2B4, 0.7).lit(1.2) });
            k.lamp([0.0, -0.200, -0.600], if black { [0.56, 0.74, 0.90] } else { [0.92, 0.70, 0.44] }, 2.3);
            // two eyes: a lens in each, as large as a saucer
            for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
                k.lathe([x * 0.108, 0.108, -0.176], [x * 0.55, 0.05, -0.84], &[[0.070, 0.0], [0.078, 0.010], [0.078, 0.024], [0.066, 0.030]], 12, brass);
                k.part(&format!("eye{i}"), [x * 0.118, 0.109, -0.190], |k| { k.lathe([0.0; 3], [x * 0.55, 0.05, -0.84], &[[0.064, 0.0], [0.052, 0.018], [0.022, 0.028]], 11, S::GLASS); k.lathe([-x * 0.004, 0.0, 0.006], [x * 0.55, 0.05, -0.84], &[[0.020, 0.0], [0.016, 0.030], [0.004, 0.034]], 7, if black { S::LAMP_COLD } else { S::LAMP_AMBER }); });
            }
            // what it feels with, under the chin; it has two pins in there
            for x in [-1.0f32, 1.0] { k.part(if x < 0.0 { "palp0" } else { "palp1" }, [x * 0.050, -0.125, -0.190], |k| { k.gut(&[(v(0.0, 0.0, 0.0), 0.014), (v(x * 0.024, -0.050, -0.030), 0.011), (v(x * 0.012, -0.095, -0.020), 0.007)], 5, iron); k.tube([x * 0.012, -0.090, -0.020], [x * 0.010, -0.132, -0.050], 0.0028, 4, S::STEEL); }); }
            // and two long wires
            for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() { k.part(&format!("wire{i}"), [x * 0.055, 0.215, -0.150], |k| { k.lathe([0.0; 3], [x * 0.3, 0.7, -0.6], &[[0.020, 0.0], [0.022, 0.014], [0.012, 0.030]], 7, brass); k.gut(&[(v(0.0, 0.02, -0.02), 0.0085), (v(x * 0.13, 0.30, -0.22), 0.0070), (v(x * 0.34, 0.52, -0.52), 0.0050), (v(x * 0.62, 0.50, -0.88), 0.0024)], 5, S::STEEL); }); }
        });
        k.bare = true;
        // ---- two files of a metre
        for (n, x) in [("fl", -1.0f32), ("fr", 1.0)] {
            let foot = Vec3::from(HIP) * v(x, 1.0, 1.0) + v(x * 0.05, 0.03, 0.02) - v(0.0, 0.78, 1.24);
            let a = k.arm(n, foot.into(), [0.0, 0.0, -x * 14.0], LEG, Manner::Insect, Tool::Bare(FILE));
            let tool = k.arms[a].tool;
            k.on(tool, |k| {
                let cut = Stuff::new([0x2C2E32, 0x3E4146, 0x52565C, 0x6A6F76, 0x868C94, 0xAEB4BC], Weave::Ribs(3)).run(0.05).polish(0.55).edge(1.2);
                k.taper([0.0, -FILE * 0.985, 0.0], [0.036, 0.013], [0.0, -FILE * 0.13, 0.0], [0.062, 0.019], cut);
                k.taper([0.0, -FILE * 0.13, 0.0], [0.062, 0.019], [0.0, -0.020, 0.0], [0.026, 0.026], S::STEEL);
                // a ferrule, and spurs along its back edge, as such a leg has them
                k.lathe([0.0, -0.075, 0.0], [0.0, 1.0, 0.0], &[[0.028, 0.0], [0.034, 0.010], [0.034, 0.050], [0.024, 0.066]], 8, brass);
            });
            k.part_on_tool(&format!("felt.{}", &n[1..]), tool, black);
            let (at, way) = upright(x);
            let inv = k.rest_of(k.arms[a].foot).inverse();
            k.at_home(a, inv.transform_point3(at).into(), inv.transform_vector3(way).into());
        }
        // ---- and two small ones: the one holds, the other fetches
        for (n, x, tool) in [("l", -1.0f32, Tool::Tongs(GRIP)), ("r", 1.0, Tool::Hand(FINGERS))] {
            let foot = Vec3::from(BREAST) * v(x, 1.0, 1.0) - v(0.0, 0.78, 1.24);
            let a = k.arm(n, foot.into(), [-90.0, 0.0, 0.0], SMALL, Manner::Insect, tool);
            let (at, way) = at_rest(x);
            let inv = k.rest_of(k.arms[a].foot).inverse();
            k.at_home(a, inv.transform_point3(at).into(), inv.transform_vector3(way).into());
        }
        k.bare = false;
    });
}
impl Bench {
    /// A sleeve of felt over a file: for whatever is to shine.
    fn part_on_tool(&mut self, name: &str, tool: Id, black: bool) {
        self.on(tool, |k| { k.part(name, [0.0, -FILE * 0.56, 0.0], |k| { k.loft(&[([0.0, -0.40, 0.0], [0.058, 0.040], 3.0), ([0.0, -0.36, 0.0], [0.082, 0.054], 3.0), ([0.0, 0.30, 0.0], [0.092, 0.058], 3.0), ([0.0, 0.34, 0.0], [0.070, 0.044], 3.0)], [0.0, 1.0, 0.0], 9, cradle::felt(black).lit(1.25)); }); });
    }
}

/// What it takes out of its drawer, and what is there only while it is at work.
fn small(k: &mut Bench, brass: Stuff, black: bool) {
    let [x, y, z] = DRAWER;
    let v = |a: f32, b: f32, c: f32| Vec3::new(a, b, c);
    // ---- three bits of iron with teeth, for the ends of three fingers: a cap, and a beard with notches
    for i in 0..3 { k.part(&format!("bit{i}"), [x - 0.15 + 0.045 * i as f32, y, z - 0.03], |k| {
        k.lathe([0.0, 0.012, 0.0], [0.0, -1.0, 0.0], &[[0.0105, 0.0], [0.0115, 0.020], [0.0065, 0.030]], 7, S::STEEL);
        k.tube([0.0, -0.016, 0.0], [0.0, -0.068, 0.0], 0.0048, 6, S::BLACK_IRON.lit(1.3));
        for j in 0..4 { k.part(&format!("bit{i}.{j}"), [0.0, -0.040 - 0.0085 * j as f32, 0.0], |k| { k.cube([0.011, 0.0, 0.0], [0.016, 0.0078, 0.0040], S::BLACK_IRON.lit(1.3)); }); }
    }); }
    // ---- the ring that goes round a wrist when it is done
    k.part("ring", [x + 0.10, y - 0.022, z + 0.05], |k| { let p: Vec<P3> = (0..=12).map(|i| { let a = i as f32 / 12.0 * TAU; [a.cos() * 0.046, 0.0, a.sin() * 0.046] }).collect(); k.pipe(&p, 0.0085, 6, brass); k.lathe([0.0, 0.0, -0.046], [0.0, 0.0, -1.0], &[[0.012, 0.0], [0.014, 0.008], [0.006, 0.014]], 7, S::STEEL); });
    // ---- a plate with a number, and two screws in it
    k.part("plate", [x + 0.02, y - 0.030, z - 0.055], |k| { k.cube([0.0; 3], [0.075, 0.005, 0.038], S::BLACK_IRON).sign(F::Top, if black { "24" } else { "31" }, 1, 0xC9B98E); for a in [-0.030f32, 0.030] { k.tube([a, 0.0, 0.0], [a, 0.0045, 0.0], 0.0045, 6, brass); } });
    // ---- what somebody may not, as large as a hazelnut; and a seal of lead on its wire
    k.part("nut", [x + 0.15, y - 0.020, z - 0.05], |k| { k.lathe([0.0, -0.014, 0.0], [0.0, 1.0, 0.0], &[[0.006, 0.0], [0.013, 0.006], [0.015, 0.014], [0.012, 0.022], [0.012, 0.028]], 8, brass); k.cube([0.0, 0.0145, 0.0], [0.020, 0.003, 0.0045], S::RUBBER.lit(0.3)); });
    k.part("seal", [x + 0.09, y - 0.012, z - 0.075], |k| {
        k.lathe([0.0, 0.0, 0.0], [0.0, 0.0, -1.0], &[[0.020, 0.0], [0.026, 0.006], [0.020, 0.014]], 10, S::PLATE_DARK.lit(2.1));
        k.gut(&[(v(-0.006, 0.020, 0.004), 0.0024), (v(-0.026, 0.044, 0.008), 0.0024), (v(0.0, 0.062, 0.014), 0.0024), (v(0.024, 0.043, 0.008), 0.0024), (v(0.006, 0.020, 0.004), 0.0024)], 4, S::STEEL.lit(1.3));
        // (and its slip of paper, red, with the date: so that one sees from the hall that it has one)
        k.cube([-0.044, 0.010, -0.002], [0.030, 0.058, 0.0018], S::ENAMEL_RED);
        k.cube([-0.044, 0.004, -0.0036], [0.021, 0.026, 0.0012], S::BONE.lit(1.25));
    });
    // ---- a needle, and thread; an iron foot; a hand glass
    k.part("needle", [x - 0.06, y - 0.024, z + 0.075], |k| { k.gut(&[(v(0.0, 0.062, 0.0), 0.0034), (v(0.0, 0.0, 0.0), 0.0032), (v(0.0, -0.058, 0.0), 0.0009)], 5, S::BLADE); });
    k.part("eyelet", [x - 0.06, y - 0.020, z + 0.075], |k| { k.cube([0.0, 0.053, 0.0], [0.0022, 0.010, 0.0085], S::RUBBER.lit(0.3)); });
    k.part("thread", [x - 0.06, y, z + 0.08], |k| { k.gut(&[(v(0.10, 0.030, 0.0), 0.0016), (v(0.05, 0.010, 0.0), 0.0016), (v(0.0, 0.0, 0.0), 0.0016), (v(-0.06, -0.028, 0.0), 0.0016), (v(-0.09, -0.085, 0.004), 0.0014)], 4, S::ENAMEL_RED); });
    k.part("shoe", [x + 0.13, y, z + 0.04], |k| { k.lathe([0.0, 0.030, 0.0], [0.0, -1.0, 0.0], &[[0.021, 0.0], [0.026, 0.008], [0.025, 0.050], [0.032, 0.066], [0.030, 0.080], [0.010, 0.086]], 9, S::IRON); });
    k.part("glass", [x - 0.46, y - 0.015, z + 0.20], |k| {
        k.lathe([0.0, 0.0, 0.010], [0.0, 0.0, -1.0], &[[0.110, 0.0], [0.122, 0.006], [0.122, 0.018], [0.108, 0.024]], 14, brass);
        k.lathe([0.0, 0.0, -0.009], [0.0, 0.0, -1.0], &[[0.106, 0.0], [0.050, 0.002], [0.006, 0.0025]], 14, S::GLASS.lit(1.5));
        k.gut(&[(v(0.0, -0.118, 0.0), 0.011), (v(0.0, -0.170, 0.0), 0.014), (v(0.0, -0.255, 0.0), 0.011)], 6, S::HIDE);
    });
    // ---- a hair, on a wire that stands there bent over, and nobody knows what for, until something has become sharp. The lower half of it falls
    k.gut(&[(v(-0.86, 0.735, 0.62), 0.014), (v(-0.86, 0.98, 0.52), 0.008), (v(-0.84, 1.40, 0.30), 0.006), (v(-0.74, 1.88, 0.08), 0.005), (v(-0.56, 2.05, -0.06), 0.0045), (v(-0.42, 1.985, -0.10), 0.0035)], 5, S::STEEL);
    let grey = Stuff::new([0x8A8476, 0xA39C8C, 0xBAB3A2, 0xCFC8B8, 0xE0DACC, 0xF0ECE2], Weave::Cast).run(0.0).polish(0.6).edge(0.0).grain(0.3);
    k.part("hair", [-0.42, 1.98, -0.10], |k| { k.gut(&[(v(0.0, 0.0, 0.0), 0.0018), (v(0.004, -0.18, 0.002), 0.0018), (v(0.0, -0.36, 0.0), 0.0018)], 4, grey); });
    k.part("hair.end", [-0.42, 1.62, -0.10], |k| { k.gut(&[(v(0.0, 0.0, 0.0), 0.0018), (v(-0.006, -0.12, 0.002), 0.0018), (v(0.004, -0.27, -0.004), 0.0012)], 4, grey); });
    // ---- a small hammer that falls when a trigger lets go, on its own bracket; and a spring balance with a pointer, for how heavily it goes
    k.part("striker", [0.10, 1.70, 0.05], |k| {
        k.tube([-0.020, 0.0, 0.0], [0.020, 0.0, 0.0], 0.011, 7, S::STEEL);
        k.part("striker.arm", [0.0; 3], |k| { k.gut(&[(v(0.0, 0.0, 0.0), 0.008), (v(-0.050, 0.030, 0.0), 0.007), (v(-0.098, 0.010, 0.0), 0.006)], 5, S::IRON); k.tube([-0.098, 0.022, 0.0], [-0.098, -0.026, 0.0], 0.011, 7, S::STEEL); });
    });
    k.gut(&[(v(0.52, 0.76, 0.60), 0.022), (v(0.50, 1.20, 0.52), 0.016), (v(0.40, 1.80, 0.36), 0.014), (v(0.36, 1.98, 0.22), 0.013)], 6, S::IRON);
    k.dial("kilos", [0.36, 2.02, 0.16], [-0.25, -0.15, -0.95], 0.105);
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// How far it goes after whoever stands there.
const REACHES: [P3; 2] = [[-1.5, 0.9, -1.6], [1.5, 2.9, 0.4]];
const ACT: f32 = 19.8;
/// The parts that are there only while something is being made.
pub fn hidden(rig: &Rig) -> Vec<Id> {
    let mut v: Vec<Id> = ["ring", "plate", "nut", "seal", "needle", "eyelet", "thread", "shoe", "hair", "hair.end", "striker", "felt.l", "felt.r", "shade"].iter().map(|n| rig.bone(n)).collect();
    v.extend((0..3).map(|i| rig.bone(&format!("bit{i}"))));
    v.extend((0..TEETH).map(|i| rig.bone(&format!("tooth{i}"))));
    v
}

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, REACHES);
    let b = |x: &str| rig.bone(x);
    let s = n.seed as u64;
    let (c, own) = (n.clock, idle(n));
    // ---- it breathes with its whole length, in jerks; and its cases with it
    let breath = { let u = (n.run / 3.1).fract(); if u < 0.22 { (u / 0.22 * std::f32::consts::FRAC_PI_2).sin() } else { (1.0 - (u - 0.22) / 0.78).powi(2) } };
    p.turn(b("body"), Vec3::X, own * (0.8 * breath + 0.4 * stir(c * 0.17, s ^ 2)));
    p.grow[b("body") as usize] = Vec3::new(1.0 + 0.012 * breath * own, 1.0, 1.0 + 0.012 * breath * own);
    for (w, x) in [("case.l", -1.0f32), ("case.r", 1.0)] { p.turn(b(w), Vec3::Y, x * -(1.6 * breath + 0.8 * stir(c * 0.23, s ^ 3)) * own); }
    // ---- its head goes a little to the side, stops, and goes back; the wires feel about, each by itself
    let look = (stir(c * 0.21, s ^ 4) * 2.4).clamp(-1.0, 1.0);
    p.turn(b("head"), Vec3::Y, 9.0 * look);
    p.turn(b("head"), Vec3::X, 2.2 * stir(c * 0.29, s ^ 5) + 1.0 * breath);
    for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        let w = b(&format!("wire{i}"));
        let k = s ^ (i as u64 + 17);
        p.turn(w, Vec3::X, 9.0 * stir(c * 0.5, k) + 3.0 * stir(c * 3.1, k ^ 1));
        p.turn(w, Vec3::Y, x * 8.0 * stir(c * 0.43, k ^ 2));
        p.turn(b(["palp0", "palp1"][i]), Vec3::X, 7.0 * stir(c * 1.9, k ^ 3));
    }
    // ---- the pane is lit when there is something on it
    if let Some(l) = rig.lamps.iter().position(|l| l.bone == b("pane")) { p.lamp[l] *= 0.35 + 0.03 * stir(c * 5.0, s ^ 6); }
    for i in hidden(rig) { p.grow[i as usize] = Vec3::splat(GONE); }
    p.turn(b("kilos"), Vec3::Z, 128.0 + 1.5 * stir(c * 1.3, s ^ 7));
    // ---- the files stand over its back, and rub: four strokes, and it waits whether anybody answers
    let u = (c + (s % 13) as f32 * 0.7).rem_euclid(8.8);
    let sings = if own > 0.0 && u < 4.0 { (u * std::f32::consts::PI / 4.0).sin().max(0.0).powf(0.5) * own } else { 0.0 };
    for (n, x) in [("fl", -1.0f32), ("fr", 1.0)] {
        let (at, way) = upright(x);
        let rub = x * 0.060 * (u * TAU / 1.1 * 2.0).sin() * sings;
        let o = way * rub + Vec3::new(0.0, 0.010 * breath, 0.012 * stir(c * 0.4, s ^ (30 + (x > 0.0) as u64)));
        let (a, w) = (Spot::At(at + o), Way::Dir(way));
        p.reach[rig.arm(n)] = Some(Reach { from: a, to: a, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll: x * 20.0, open: 0.0, shake: Vec3::ZERO });
    }
    super::porter_idle::plays(rig, spec, p, n, "rasp", ACT, &|q, i| practises(rig, q, i), &|q| notices(rig, q));
    cradle::habit(rig, p, n);
}

/// What it does to pass the time: it files its own fingers; it goes through its locks to see whether they are all shut; it opens the tin; it looks at something out of the drawer.
fn practises(rig: &Rig, s: &mut Score, i: u64) {
    let (mut l, mut r) = (s.hand(rig.arm("l")), s.hand(rig.arm("r")));
    let beat = crate::score::BEAT;
    match (s.dice.below(97) as u64 + i) % 4 {
        0 => {
            // ---- one finger after another is held up before its face and drawn along a file that it has let down for it
            let at = Vec3::new(0.10, 1.96, 0.20);
            let mut f = s.hand(rig.arm("fr"));
            let way = Vec3::new(-0.62, -0.62, -0.48).normalize();
            s.point(&f, Way::Dir(way), 1.4);
            s.by(&mut f, 2.6, 2.2, Spot::At(at + way * 0.50), Ease::Soft, [0.2, 0.2, -0.2]);
            s.point(&r, Way::Dir(Vec3::new(-0.35, 0.86, -0.36).normalize()), 1.4);
            s.by(&mut r, 2.8, 2.0, Spot::At(at + Vec3::new(0.02, 0.02, -0.03)), Ease::Soft, [0.0; 3]);
            for q in 0..8 {
                let t = beat * (3.0 + q as f32);
                s.by(&mut r, t, 0.35, Spot::At(at + way * (if q % 2 == 0 { 0.10 } else { -0.10 }) + Vec3::new(0.02, 0.02, -0.03)), Ease::Soft, [0.0; 3]);
                s.sound(t - 0.3, "arm.mill.stroke1", Spot::At(at), 0.16, 1.5 + 0.05 * q as f32);
            }
            s.home(&mut r, 1.8);
            f.t = f.t.max(12.4);
            s.home(&mut f, 2.4);
        }
        1 => {
            // ---- are they all shut? It tries three of them
            for n in 0..3 {
                let (p, inward) = keyhole(n);
                let t = 2.6 + 4.4 * n as f32;
                s.point(&l, Way::Dir((inward + Vec3::new(0.3, -0.5, 0.0)).normalize()), 1.2);
                s.by(&mut l, t, 1.9, Spot::At(p - inward * 0.06), Ease::Soft, [0.0, 0.15, -0.25]);
                s.by(&mut l, t + 0.4, 0.3, Spot::At(p - inward * 0.012), Ease::Oil, [0.0; 3]);
                s.go(rig.bone(&format!("lock{n}")), Dof::RZ, t + 0.6, 0.12, 14.0, Ease::Hit);
                s.go(rig.bone(&format!("lock{n}")), Dof::RZ, t + 0.8, 0.3, 0.0, Ease::Soft);
                s.sound(t + 0.65, "arm.mill.wrongkey", Spot::At(p), 0.22, 1.1);
                s.by(&mut l, t + 1.5, 0.5, Spot::At(p - inward * 0.16), Ease::Soft, [0.0; 3]);
            }
            s.home(&mut l, 2.0);
        }
        2 => {
            // ---- the tin: it turns the key of it by a quarter, puts its head close, and shuts it again
            let c = case(1.0);
            let p = c.transform_point3(cell(1.0, TIN));
            let inward = c.transform_vector3(Vec3::Z).normalize();
            s.point(&r, Way::Dir((inward + Vec3::new(-0.3, -0.4, 0.0)).normalize()), 1.4);
            s.by(&mut r, 2.8, 2.3, Spot::At(p - inward * 0.05), Ease::Soft, [0.0, 0.1, -0.25]);
            for (t, d) in [(3.4f32, 60.0f32), (4.6, 110.0), (9.0, 0.0)] { r.t = r.t.max(t); s.roll(&r, d, 0.6, Ease::Soft); s.sound(t + 0.1, "arm.mill.squeak", Spot::At(p), 0.20, 1.4); }
            s.go(rig.bone("head"), Dof::RY, 5.2, 0.7, -42.0, Ease::Soft);
            s.go(rig.bone("head"), Dof::RX, 5.2, 0.7, 10.0, Ease::Soft);
            s.go(rig.bone("head"), Dof::RY, 8.2, 0.7, 0.0, Ease::Soft);
            s.go(rig.bone("head"), Dof::RX, 8.2, 0.7, 0.0, Ease::Soft);
            r.t = r.t.max(10.0);
            s.home(&mut r, 2.0);
        }
        _ => {
            // ---- the hand glass out of the corner, and it looks at itself. There is nothing the matter
            let g = rig.bone("glass");
            let was = crate::phrases::made_at(rig, g);
            let lies = crate::phrases::lies_in(FINGERS * 0.82, Vec3::new(0.0, -0.205, 0.0), Vec3::new(-0.75, 0.0, -0.66).normalize(), Vec3::Y);
            s.fetches(rig, &mut r, g, lies, was, 3.0, 2.2, "arm.mill.poise");
            let before = |d: f32| Affine3A::from_rotation_translation(Quat::from_rotation_y((180.0f32 + d).to_radians()) * Quat::from_rotation_x(-0.10), Vec3::new(0.02, 2.12, 0.16));
            s.carries(rig, &mut r, lies, before(0.0), 5.4, 1.9, Ease::Soft, [0.1, 0.1, -0.2]);
            for (t, d, h) in [(7.0f32, 14.0f32, 22.0f32), (9.0, -14.0, -22.0), (10.8, 0.0, 0.0)] { s.carries(rig, &mut r, lies, before(d), t, 1.0, Ease::Soft, [0.0; 3]); s.go(rig.bone("head"), Dof::RY, t - 0.9, 0.9, h, Ease::Soft); }
            s.puts_back(rig, &mut r, g, lies, was, 14.0, 2.3, "arm.mill.poise");
            s.home(&mut r, 1.8);
        }
    }
}
/// Somebody comes: it stops singing, as they do in the grass, and is not there. Then the wires come round, one after the other.
fn notices(rig: &Rig, s: &mut Score) {
    let you = Spot::On(rig.bone("you"), Vec3::ZERO);
    for (n, x) in [("fl", -1.0f32), ("fr", 1.0)] {
        let mut h = s.hand(rig.arm(n));
        s.leaves(h.arm, 0.3);
        let (at, way) = upright(x);
        s.point(&h, Way::Dir(way), 0.3);
        s.by(&mut h, 0.35, 0.3, Spot::At(at), Ease::Snap, [0.0; 3]);
        h.t = 5.5;
        s.by(&mut h, 7.0, 1.2, Spot::At(at - way * 0.05), Ease::Soft, [0.0; 3]);
    }
    s.sound(0.2, "arm.mill.hush", Spot::At(Vec3::new(0.0, 2.2, 0.8)), 0.15, 1.2);
    let first = s.dice.below(2);
    s.heeds(rig.bone(&format!("wire{first}")), 1.4, 0.8, Some(you), 38.0, 0.0);
    s.heeds(rig.bone(&format!("wire{}", 1 - first)), 2.6, 0.9, Some(you), 38.0, 0.0);
    s.heeds(rig.bone("head"), 3.4, 0.35, Some(you), 46.0, 14.0);
    s.sound(3.5, "arm.mill.joint", Spot::On(rig.bone("head"), Vec3::ZERO), 0.18, 1.5);
    s.end(12.0);
}
