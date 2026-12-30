//! The fitting room. Behind the table a revolving door with four wings and brass handles, as at a good hotel, let into the wall to its axis; on the back of each wing a tall looking-glass, one of them
//! blind; in the wings stand bodies without heads, as if they had been told not to move, and shift their weight. Beside the table a floor of rollers, on a stage that turns. Over it, on a rail, a
//! padded hand. And on a stand among the hats somebody who says: that is very much you.
//!
//! Here another body comes under the same head within one score. The new one is the second in it ([`Score::goes`]): it stands there without a head, gets hers ([`Deed::Fit`] 0), and goes from the
//! moment the plug is in, by whatever gait it has in the street. What she was stays sitting at the table. If it is a body that has her own arms, they are brought over (`Fit` 1 and 2), and what stood
//! there in their place goes into the wall.
//!
//! What she tries on first, when she is to have three to choose from, is made of iron and belongs to the shop.

use super::cradle::{self, beats, fine, kind_of, ware, Table, GRIP};
use super::cradle_asks::{asks, bides_between, goes_wrong, Asked, Gap};
use super::*;
use crate::arm::{Make as Manner, Size, Tool};
use crate::body::{Gait, Part, FINGERS, J, THUMB, WRIST};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::{Ramp, Rgba, Stuff, Weave};
use crate::rig::{Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Limb, Voice, Voice::*, What};
use crate::stuff as S;
use glam::Quat;
use std::f32::consts::{FRAC_PI_2, PI};
use Temper::*;

pub const MAKE: Make = Make {
    id: "fitting",
    name: "the fitting room",
    sort: Sort::Station,
    room: [8.0, 5.6, 5.8],
    options: &[
        Choice { id: "hers", name: "On her own arms", about: "Another body, and her own two hands to stand on.", takes: takes::BODY | takes::HEAD },
        Choice { id: "ordered", name: "What has been ordered", about: "A body, a head, a plug. Take a step, please.", takes: takes::BODY | takes::HEAD },
        Choice { id: "try", name: "Three to choose from", about: "Two others first, off the hook. What has been ordered comes last. It lets a stroke go by.", takes: takes::BODY | takes::HEAD },
        Choice { id: "back", name: "Off again", about: "The head into its cup. The body goes round into the wing, and lifts one foot for a while.", takes: takes::BODY | takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [1.7, 14.0, 7.0, 6.0],
};

// ------------------------------------------------------------------------------------------------ where everything is

/// The axis of the door, in the plane of the wall behind; how wide a wing is, and how high.
const DOOR: P3 = [-0.25, 0.0, 2.72];
const WING: f32 = 2.36;
const HIGH: f32 = 3.05;
/// So far from the axis whoever stands in a wing stands.
const STANDS: f32 = 1.42;
/// Where a hand has a head, seen from its neck: from behind, its palm at the back of it, its fingers round the one side and its thumb round the other, as one has a bust; and so far is it open for that.
const BACK: Vec3 = Vec3::new(0.0, 0.22, 0.065);
const ROUND: f32 = 0.66;
/// The middle of the rollers: whoever goes on them looks to the table, and it is as far as this from there.
pub const STAGE: P3 = [2.62, 0.115, -0.86];
const ROLLERS: [f32; 2] = [2.20, 1.10];
/// The rail the padded hand runs on, and where it waits.
const RAIL: P3 = [1.10, 3.86, 0.36];
const SIZE: Size = Size { upper: 1.50, fore: 1.46, heft: 0.120 };
const HAND: f32 = 0.42;
/// Whoever says what suits one.
const WALKER: P3 = [-2.72, 1.66, 0.10];
/// What is not wanted any more goes there.
const REST: P3 = [3.55, 0.55, 2.52];

const ROSE: Ramp = [0x2A0E12, 0x43161B, 0x611F26, 0x812C34, 0xA1424A, 0xC26C70];
const PARQUET: Ramp = [0x2C1B0E, 0x452C18, 0x614024, 0x7E5633, 0x9B7046, 0xB88E60];
/// Plush, worn at the seams.
fn plush(black: bool) -> Stuff {
    Stuff::new(if black { [0x101114, 0x191B1F, 0x24272C, 0x31353B, 0x42474E, 0x5B6169] } else { ROSE }, Weave::Cast).run(0.1).polish(0.03).grain(0.7).edge(0.4)
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.rust(0.05, 5.0) } else { S::BONE.rust(0.05, 6.0) };
    let brass = if black { S::STEEL.rust(0.03, 4.0) } else { S::BRASS.rust(0.04, 4.0) };
    let iron = S::BLACK_IRON.rust(0.07, 6.0).run(0.3);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    idle::build(k);
    // (the table before every arm: what a hand goes to has to be there when it is the hand's turn)
    cradle::build(k, s);
    // ---- parquet, a runner of plush for the table to stand on
    let wood = Stuff::new(PARQUET, Weave::Brushed).polish(0.35).run(0.1);
    for i in 0..10 { k.cube([-3.6 + 0.8 * i as f32, 0.006, -0.05], [0.79, 0.020, 5.30], if i % 2 == 0 { wood } else { wood.dyed(0x5A3A20, 0.35) }); }
    k.stand([-0.05, 0.0, -0.90], [2.50, 0.026, 1.76], plush(black));
    for z in [-1.75f32, -0.05] { k.cube([-0.05, 0.022, z], [2.50, 0.014, 0.035], brass); }
    // (the rollers first: whoever is brought out of a wing is stood on them)
    stage(k, iron, brass);
    door(k, bone, brass, iron, black);
    // ---- the rail, on three brackets out of the wall; and the hand that runs on it
    let at = |x: f32| [x, RAIL[1] + 0.16, RAIL[2]];
    k.beam(at(-2.9), at(3.7), 0.055, 0.11, iron);
    k.beam([-2.9, RAIL[1] + 0.095, RAIL[2]], [3.7, RAIL[1] + 0.095, RAIL[2]], 0.12, 0.022, S::STEEL);
    for x in [-2.7f32, 3.5] { k.gut(&[(v(x, RAIL[1] + 0.20, RAIL[2]), 0.050), (v(x, RAIL[1] + 0.42, RAIL[2] + 0.70), 0.042), (v(x, RAIL[1] - 0.10, RAIL[2] + 1.80), 0.056), (v(x, RAIL[1] - 0.70, RAIL[2] + 2.20), 0.080)], 7, bone); }
    // (the lamp by which one sees how it sits: between the table and the rollers, on a hook out of the rail)
    k.gut(&[(v(1.62, RAIL[1] + 0.10, RAIL[2]), 0.030), (v(1.62, RAIL[1] + 0.34, RAIL[2] - 0.34), 0.026), (v(1.62, RAIL[1] + 0.20, -0.42), 0.020), (v(1.62, RAIL[1] + 0.02, -0.52), 0.018)], 6, brass);
    cradle::lamp(k, s, [1.62, 2.86, -0.52], RAIL[1] + 0.04 - 2.86, 5.4, true);
    let car = k.part("car", RAIL, |k| {
        k.cube([0.0, 0.0, 0.0], [0.36, 0.13, 0.20], iron).band(F::Sides, 0.0, 0.03, brass);
        for x in [-0.12f32, 0.12] { for z in [-0.075f32, 0.075] { k.tube([x, 0.115, z - 0.014], [x, 0.115, z + 0.014], 0.036, 8, S::STEEL); } }
    });
    let a = k.on(car, |k| k.long_arm("hand", [0.0, -0.06, 0.0], [180.0, 0.0, 0.0], SIZE, Manner::Bone, Tool::Hand(HAND)));
    let foot = k.rest_of(k.arms[a].foot).inverse();
    k.at_home(a, foot.transform_point3(v(1.05, 2.16, 0.02)).into(), foot.transform_vector3(v(0.0, -0.94, -0.34)).into());
    pads(k, a, black);
    // ---- a small one with a key, that does the bolts: it stands beside the stage
    k.gut(&[(v(3.62, 0.0, 0.30), 0.14), (v(3.62, 0.06, 0.30), 0.075), (v(3.62, 0.55, 0.30), 0.058), (v(3.62, 0.96, 0.30), 0.085)], 8, bone);
    k.block([3.62, 0.0, 0.30], [0.35, 1.2, 0.35]);
    let b = k.arm("key", [3.62, 0.98, 0.30], [0.0; 3], Size { upper: 0.86, fore: 0.84, heft: 0.075 }, Manner::Bone, Tool::Key(0.26));
    let foot = k.rest_of(k.arms[b].foot).inverse();
    k.at_home(b, foot.transform_point3(v(3.42, 1.72, 0.02)).into(), foot.transform_vector3(v(-0.30, -0.80, -0.50).normalize()).into());
    // ---- two forelegs of iron, and what holds up whoever has none for the moment
    for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.part(&format!("fore{i}"), [3.3 + 0.2 * i as f32, 0.545, 1.9], |k| {
            k.lathe([0.0, -0.035, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.050, 0.020], [0.050, 0.050], [0.026, 0.070]], 9, S::STEEL);
            k.gut(&[(v(0.0, -0.02, 0.0), 0.040), (v(x * 0.01, -0.14, 0.012), 0.034), (v(0.0, -0.245, 0.0), 0.030)], 7, S::PLATE_DARK);
            k.tube([-0.036, -0.25, 0.0], [0.036, -0.25, 0.0], 0.030, 8, S::STEEL);
            k.gut(&[(v(0.0, -0.25, 0.0), 0.026), (v(0.0, -0.36, -0.016), 0.022), (v(0.0, -0.455, 0.0), 0.024)], 7, S::PLATE_DARK);
            k.loft(&[([0.0, -0.455, 0.0], [0.050, 0.055], 2.6), ([0.0, -0.500, -0.012], [0.072, 0.092], 2.8), ([0.0, -0.520, -0.014], [0.076, 0.098], 2.8)], [0.0, -1.0, 0.0], 9, S::RUBBER);
        });
    }
    k.part("trestle", [STAGE[0] - 0.24, 0.02, STAGE[2]], |k| {
        k.tube([0.0, -0.40, 0.0], [0.0, 0.0, 0.0], 0.030, 8, S::ROD);
        k.gut(&[(v(0.0, 0.0, -0.12), 0.030), (v(0.0, -0.014, 0.0), 0.034), (v(0.0, 0.0, 0.12), 0.030)], 8, plush(black));
    });
    walker(k, bone, brass, s.house);
    // ---- where whatever is left over goes
    let (w, h) = (0.66f32, 0.60f32);
    for (x, y, a, b) in [(-1.0f32, 0.0f32, 0.05f32, h + 0.10), (1.0, 0.0, 0.05, h + 0.10), (0.0, 1.0, w + 0.10, 0.05), (0.0, -1.0, w + 0.10, 0.05)] { k.cube([REST[0] + x * (w * 0.5 + 0.025), REST[1] + y * (h * 0.5 + 0.025), REST[2] + 0.05], [a, b, 0.10], iron); }
    k.cube([REST[0], REST[1], REST[2] + 0.10], [w, h, 0.02], S::PLATE_DARK);
    let low = REST[1] - h * 0.5 - 0.05;
    for x in [-1.0f32, 1.0] { k.cube([REST[0] + x * (w * 0.5 + 0.025), low * 0.5 + 0.008, REST[2] + 0.05], [0.045, low, 0.06], iron); }
    k.part("flap.out", [REST[0], REST[1] + h * 0.5, REST[2]], |k| { k.cube([0.0, -h * 0.5, 0.0], [w - 0.02, h - 0.01, 0.016], if black { S::PLATE_DARK } else { S::ENAMEL.rust(0.12, 6.0) }); k.tube([-w * 0.5, 0.0, 0.0], [w * 0.5, 0.0, 0.0], 0.014, 6, S::STEEL); });
    k.socket("out.1", REST, [0.0, 0.0, 1.0]);
    k.socket("in.2", [0.9, 1.0, 2.6], [0.0, 0.0, -1.0]);
    k.socket("stage", STAGE, [-1.0, 0.0, 0.0]);
}

/// A drum of brass and plush let into the wall, and four wings that turn in it.
fn door(k: &mut Bench, bone: Stuff, brass: Stuff, iron: Stuff, black: bool) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let dark = plush(black);
    // ---- the canopy: half a ring over it, and what one reads there
    let arc = |r: f32, y: f32, n: usize| -> Vec<P3> { (0..=n).map(|i| { let a = PI * i as f32 / n as f32; [DOOR[0] + a.cos() * r, y, DOOR[2] - a.sin() * r] }).collect() };
    for (y, r) in [(HIGH + 0.10, WING + 0.10), (HIGH + 0.46, WING + 0.13)] { k.pipe(&arc(WING + 0.10, y, 16), if y > HIGH + 0.3 { 0.050 } else { 0.036 }, 6, brass); let _ = r; }
    let rim = arc(WING + 0.085, 0.0, 16);
    for w in rim.windows(2) { k.quad([v(w[1][0], HIGH + 0.44, w[1][2]), v(w[1][0], HIGH + 0.12, w[1][2]), v(w[0][0], HIGH + 0.12, w[0][2]), v(w[0][0], HIGH + 0.44, w[0][2])], Some(v((w[0][0] + w[1][0]) * 0.5 - DOOR[0], 0.0, (w[0][2] + w[1][2]) * 0.5 - DOOR[2])), dark); }
    // (its ceiling, so that one does not look up into nothing)
    for w in rim.windows(2) { k.quad([v(DOOR[0], HIGH + 0.13, DOOR[2]), v(w[0][0], HIGH + 0.13, w[0][2]), v(w[1][0], HIGH + 0.13, w[1][2]), v(DOOR[0], HIGH + 0.13, DOOR[2])], Some(Vec3::NEG_Y), S::PLATE_DARK); }
    let z = DOOR[2] - WING - 0.215;
    fine(k, [v(DOOR[0] + 0.62, HIGH + 0.40, z), v(DOOR[0] + 0.62, HIGH + 0.16, z), v(DOOR[0] - 0.62, HIGH + 0.16, z), v(DOOR[0] - 0.62, HIGH + 0.40, z)], Vec3::NEG_Z, 74, 15, if black { S::STEEL } else { S::ENAMEL_RED.rust(0.04, 4.0) }, |t| {
        let (gold, ground): (Rgba, Rgba) = if black { ([28, 28, 32, 255], [176, 180, 186, 255]) } else { ([226, 190, 110, 255], [82, 22, 24, 255]) };
        for y in 0..t.h { for x in 0..t.w { let e = x == 1 || y == 1 || x == t.w - 2 || y == t.h - 2; t.put(x, y, if e { gold } else { ground }); } }
        t.write(9, 3, if black { "ANPROBE" } else { "FITTING" }, 2, gold);
    });
    k.cube([DOOR[0], HIGH + 0.28, z + 0.05], [1.30, 0.32, 0.08], iron);
    // ---- two posts where the drum meets the wall, and the floor in it
    for x in [-1.0f32, 1.0] { k.gut(&[(v(DOOR[0] + x * (WING + 0.12), 0.0, DOOR[2] - 0.10), 0.12), (v(DOOR[0] + x * (WING + 0.12), 0.10, DOOR[2] - 0.10), 0.07), (v(DOOR[0] + x * (WING + 0.14), 1.6, DOOR[2] - 0.12), 0.060), (v(DOOR[0] + x * (WING + 0.12), HIGH + 0.10, DOOR[2] - 0.10), 0.085)], 8, bone); }
    let turn = k.bone("door", DOOR);
    k.on(turn, |k| {
        // the axle, a bone; a hub of brass above and below
        k.gut(&[(v(0.0, 0.02, 0.0), 0.16), (v(0.0, 0.14, 0.0), 0.085), (v(0.0, 1.0, 0.0), 0.062), (v(0.0, 2.1, 0.0), 0.060), (v(0.0, HIGH - 0.10, 0.0), 0.095), (v(0.0, HIGH + 0.08, 0.0), 0.13)], 9, bone);
        k.lathe([0.0, 0.014, 0.0], [0.0, 1.0, 0.0], &[[WING - 0.02, 0.0], [WING - 0.02, 0.016], [0.0, 0.017]], 28, S::PLATE_DARK.rust(0.05, 6.0));
        for i in 0..4 {
            k.turned([0.0; 3], [0.0, 45.0 + 90.0 * i as f32, 0.0], |k| {
                // ---- a wing goes out along -z: a frame of brass, plush below, glass above; on its other face the looking-glass
                let (a, b) = (0.10f32, WING - 0.03);
                let m = (a + b) * 0.5;
                k.beam([0.0, 0.06, -a], [0.0, 0.06, -b], 0.045, 0.07, brass);
                k.beam([0.0, HIGH, -a], [0.0, HIGH, -b], 0.045, 0.07, brass);
                for z in [a + 0.02, b - 0.02] { k.beam([0.0, 0.06, -z], [0.0, HIGH, -z], 0.045, 0.06, brass); }
                k.cube([0.0, 0.52, -m], [0.030, 0.86, b - a - 0.06], dark);
                k.beam([0.0, 0.97, -a], [0.0, 0.97, -b], 0.040, 0.05, brass);
                k.cube([0.0, (0.99 + HIGH) * 0.5, -m], [0.014, HIGH - 1.02, b - a - 0.06], S::PLATE_DARK);
                // a bar of brass across it, worn bright in one place
                for y in [1.06f32, 1.30] { k.tube([-0.030, y, -b + 0.10], [-0.095, y, -b + 0.10], 0.012, 6, brass); }
                k.tube([-0.095, 1.00, -b + 0.10], [-0.095, 1.36, -b + 0.10], 0.019, 8, brass);
                k.tube([-0.060, 1.18, -a - 0.30], [-0.060, 1.18, -b + 0.24], 0.017, 7, brass);
                // the looking-glass, a yard wide, in a frame like a wreath; the third is blind
                let blind = i == 2;
                let (w, h0, h1) = (0.46f32, 0.30f32, 2.62f32);
                let zc = -m - 0.12;
                let c = |z: f32, y: f32| v(0.024, y, zc + z * w);
                fine(k, [c(-1.0, h1), c(-1.0, h0), c(1.0, h0), c(1.0, h1)], Vec3::X, 30, 74, S::GLASS.rust(0.0, 1.0), |t| glass(t, blind, i as u64));
                for (p, q) in [((-1.0f32, h0), (-1.0f32, h1)), ((1.0, h0), (1.0, h1)), ((-1.0, h0), (1.0, h0)), ((-1.0, h1), (1.0, h1))] { k.beam(c(p.0, p.1).into(), c(q.0, q.1).into(), 0.050, 0.050, if blind { iron } else { brass }); }
                k.gut(&[(c(-0.6, h1 + 0.02), 0.020), (c(0.0, h1 + 0.13), 0.036), (c(0.6, h1 + 0.02), 0.020)], 6, bone);
            });
            // ---- and between two wings somebody without a head, who is to stand still
            let q = k.bone_r(&format!("wing{i}"), [0.0, 0.03, 0.0], [0.0, 90.0 * i as f32, 0.0]);
            k.on(q, |k| other(k, i, [0.0, 0.0, -STANDS], bone, brass));
            k.on(q, |k| k.socket(&format!("wing.{i}"), [0.0, 0.0, -STANDS], [0.0, 0.0, -1.0]));
        }
    });
}
/// What is to be seen in an old looking-glass that nobody stands before: a hall, brown, a lamp, and where the silver has gone.
fn glass(t: &mut crate::paint::Tile, blind: bool, seed: u64) {
    for y in 0..t.h { for x in 0..t.w {
        let (u, w) = (x as f32 / t.w as f32, y as f32 / t.h as f32);
        let gone = stir(u * 5.0 + w * 3.0, seed ^ 3) + 0.6 * stir(w * 13.0 - u * 9.0, seed ^ 5) + if u < 0.08 || u > 0.92 || w > 0.93 { 0.8 } else { 0.0 };
        let c: Rgba = if blind { let k = 0.5 + 0.5 * stir(u * 3.0 + w * 7.0, 9); [(70.0 + 26.0 * k) as u8, (66.0 + 24.0 * k) as u8, (60.0 + 22.0 * k) as u8, 255] }
        else if gone > 0.92 { [58, 46, 34, 255] }
        else { let lamp = (1.0 - ((u - 0.62) / 0.10).powi(2) - ((w - 0.20) / 0.05).powi(2)).clamp(0.0, 1.0); let sheen = (1.0 - (u + w * 0.35 - 0.55).abs() * 5.0).clamp(0.0, 1.0); let k = 0.16 + 0.10 * (1.0 - w) + 0.22 * sheen; [(150.0 * k + 200.0 * lamp + 34.0).min(255.0) as u8, (150.0 * k + 150.0 * lamp + 38.0).min(255.0) as u8, (160.0 * k + 70.0 * lamp + 42.0).min(255.0) as u8, 255] };
        t.put(x, y, c);
    } }
}
/// One of those that stand in the wings: the shop's own. On four, on wheels, on two, on one. Their legs are parts of their own, so that they can shift from the one to the other.
fn other(k: &mut Bench, which: usize, at: P3, bone: Stuff, brass: Stuff) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let shell = [S::ENAMEL.rust(0.08, 6.0), S::ENAMEL_GREEN.rust(0.08, 6.0), S::PLATE.rust(0.10, 7.0), S::SHELL.rust(0.03, 5.0)][which];
    let q = k.bone(&format!("other{which}"), at);
    let neck = |k: &mut Bench, p: Vec3, d: Vec3| { k.lathe(p.into(), d.into(), &[[0.070, -0.03], [0.082, 0.0], [0.082, 0.018], [0.060, 0.026], [0.054, 0.010], [0.0, 0.006]], 11, S::STEEL); for j in 0..3 { let a = j as f32 * 2.1; k.tube((p + v(a.cos() * 0.022, 0.0, a.sin() * 0.022)).into(), (p + v(a.cos() * 0.022, 0.0, a.sin() * 0.022) + d * 0.045).into(), 0.008, 5, cradle::lead(j * 3 + which)); } };
    k.on(q, |k| {
        match which {
            // on four: a barrel that lies, a neck in front
            0 => {
                k.loft(&[([0.0, 0.74, 0.36], [0.22, 0.20], 2.4), ([0.0, 0.78, 0.18], [0.30, 0.29], 2.4), ([0.0, 0.80, -0.14], [0.32, 0.33], 2.4), ([0.0, 0.83, -0.34], [0.24, 0.24], 2.4)], [0.0, 0.0, -1.0], 11, shell);
                neck(k, v(0.0, 0.94, -0.34), v(0.0, 0.94, -0.34).normalize());
                k.beam([0.0, 0.96, 0.28], [0.0, 0.98, -0.20], 0.05, 0.03, brass);
            }
            // on three wheels: a stand, a chest like a cash box
            1 => {
                k.tube([0.0, 0.24, 0.0], [0.0, 0.78, 0.0], 0.045, 8, S::STEEL);
                k.loft(&[([0.0, 0.70, 0.0], [0.26, 0.22], 3.2), ([0.0, 0.86, 0.0], [0.36, 0.26], 3.2), ([0.0, 1.12, 0.0], [0.40, 0.26], 3.0), ([0.0, 1.24, 0.0], [0.20, 0.17], 2.4)], [0.0, 1.0, 0.0], 11, shell);
                neck(k, v(0.0, 1.25, 0.0), Vec3::Y);
                k.cube([0.0, 0.98, -0.135], [0.22, 0.12, 0.012], brass);
            }
            // on two, and very tall
            2 => {
                k.loft(&[([0.0, 1.02, 0.0], [0.20, 0.17], 2.4), ([0.0, 1.16, 0.0], [0.26, 0.19], 2.4), ([0.0, 1.46, 0.0], [0.34, 0.21], 2.6), ([0.0, 1.60, 0.0], [0.17, 0.15], 2.3)], [0.0, 1.0, 0.0], 11, shell);
                neck(k, v(0.0, 1.61, 0.0), Vec3::Y);
                // (arms that nobody has asked for: they have been tied behind it)
                k.both(|k| { k.gut(&[(v(0.19, 1.45, 0.0), 0.040), (v(0.23, 1.20, 0.10), 0.030), (v(0.06, 1.02, 0.17), 0.026)], 6, shell); });
                k.tube([-0.07, 1.03, 0.17], [0.07, 1.03, 0.17], 0.016, 6, S::HIDE);
            }
            // a lamp post that was to have been somebody
            _ => {
                k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.20, 0.0], [0.20, 0.04], [0.08, 0.10], [0.045, 0.20], [0.040, 1.18], [0.075, 1.24], [0.060, 1.30]], 10, shell);
                neck(k, v(0.0, 1.31, 0.0), Vec3::Y);
                k.gut(&[(v(-0.22, 1.10, 0.0), 0.014), (v(0.0, 1.12, 0.0), 0.018), (v(0.22, 1.10, 0.0), 0.014)], 6, brass);
            }
        }
    });
    let legs: &[(f32, f32, f32)] = match which { 0 => &[(-0.13, 0.76, -0.24), (0.13, 0.76, -0.24), (-0.12, 0.72, 0.26), (0.12, 0.72, 0.26)], 2 => &[(-0.085, 1.02, 0.0), (0.085, 1.02, 0.0)], _ => &[] };
    for (j, (x, y, z)) in legs.iter().copied().enumerate() {
        let hip = k.on(q, |k| k.bone(&format!("leg{which}{j}"), [x, y, z]));
        let (a, b) = (y * 0.48, y * 0.50);
        k.on(hip, |k| { k.tube([-0.03, 0.0, 0.0], [0.03, 0.0, 0.0], 0.042, 8, S::STEEL); k.gut(&[(Vec3::ZERO, 0.040), (v(0.0, -a * 0.5, 0.01), 0.036), (v(0.0, -a, 0.0), 0.028)], 7, bone); });
        let knee = k.on(hip, |k| k.bone(&format!("shin{which}{j}"), [0.0, -a, 0.0]));
        k.on(knee, |k| { k.tube([-0.026, 0.0, 0.0], [0.026, 0.0, 0.0], 0.034, 8, S::STEEL); k.gut(&[(Vec3::ZERO, 0.028), (v(0.0, -b * 0.6, 0.008), 0.024), (v(0.0, -b + 0.03, 0.0), 0.022)], 7, bone); k.loft(&[([0.0, -b + 0.05, 0.0], [0.05, 0.06], 2.4), ([0.0, -b + 0.004, -0.015], [0.085, 0.13], 2.8)], [0.0, -1.0, 0.0], 9, S::RUBBER); });
    }
    if which == 1 { for j in 0..3 { let a = j as f32 / 3.0 * std::f32::consts::TAU; k.on(q, |k| { k.gut(&[(v(0.0, 0.26, 0.0), 0.030), (v(a.sin() * 0.15, 0.20, -a.cos() * 0.15), 0.022), (v(a.sin() * 0.25, 0.10, -a.cos() * 0.25), 0.018)], 6, S::STEEL); k.tube([a.sin() * 0.25 - 0.018, 0.055, -a.cos() * 0.25], [a.sin() * 0.25 + 0.018, 0.055, -a.cos() * 0.25], 0.055, 10, S::RUBBER); }); } }
}
/// How high over its floor the neck of each is that stands in a wing, and how far before its middle.
const NECKS: [P3; 4] = [[0.0, 0.965, -0.35], [0.0, 1.275, 0.0], [0.0, 1.635, 0.0], [0.0, 1.335, 0.0]];

/// Rollers in a frame, on a stage that turns.
fn stage(k: &mut Bench, iron: Stuff, brass: Stuff) {
    k.lathe([STAGE[0], 0.0, STAGE[2]], [0.0, 1.0, 0.0], &[[1.28, 0.0], [1.28, 0.022], [1.22, 0.034]], 26, iron);
    let q = k.bone("stage", [STAGE[0], 0.034, STAGE[2]]);
    k.on(q, |k| {
        k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[1.18, 0.0], [1.18, 0.018], [0.0, 0.019]], 26, S::PLATE_DARK);
        for z in [-1.0f32, 1.0] { k.beam([-ROLLERS[0] * 0.5, 0.052, z * (ROLLERS[1] * 0.5 + 0.03)], [ROLLERS[0] * 0.5, 0.052, z * (ROLLERS[1] * 0.5 + 0.03)], 0.050, 0.070, brass); }
    });
    for i in 0..15 {
        let x = -ROLLERS[0] * 0.5 + 0.075 + i as f32 * (ROLLERS[0] - 0.15) / 14.0;
        k.on(q, |k| k.part(&format!("roller{i}"), [x, 0.042, 0.0], |k| {
            k.tube([0.0, 0.0, -ROLLERS[1] * 0.5], [0.0, 0.0, ROLLERS[1] * 0.5], 0.038, 8, if i % 5 == 2 { S::RUBBER } else { S::ROD });
            // (a chalk line on each, so that one sees them turn)
            k.cube([0.0, 0.0365, 0.0], [0.012, 0.006, ROLLERS[1] * 0.92], S::SHELL);
        }));
    }
}
/// The hand has pads of leather on its palm and its fingers, like the hand of somebody who carries china.
fn pads(k: &mut Bench, arm: usize, black: bool) {
    let (tool, s) = (k.arms[arm].tool, HAND);
    let m = S::HIDE.dyed(if black { 0x2A2C30 } else { 0x7A3A2A }, 0.5);
    k.on(tool, |k| {
        k.loft(&[([0.0, -s * 0.60, 0.0], [s * 0.60, s * 0.26], 3.0), ([0.0, -s * 0.74, 0.0], [s * 0.64, s * 0.30], 2.8), ([0.0, -s * 0.80, 0.0], [s * 0.50, s * 0.22], 2.6)], [0.0, -1.0, 0.0], 11, m);
        k.lathe([0.0, -s * 0.30, 0.0], [0.0, -1.0, 0.0], &[[s * 0.20, 0.0], [s * 0.22, s * 0.04], [s * 0.20, s * 0.09]], 10, m);
    });
    for i in 0..5 {
        let (l, r) = if i == 4 { (s * 0.40, s * 0.086) } else { (s * [0.36, 0.41, 0.40, 0.33][i], s * 0.070) };
        let b = k.bones.iter().rposition(|b| b.name == format!("hand.f{i}a")).expect("two joints") as Id;
        k.on(b, |k| { k.gut(&[(Vec3::new(0.0, -l * 0.08, l * 0.02), r * 0.9), (Vec3::new(0.0, -l * 0.34, l * 0.12), r), (Vec3::new(0.0, -l * 0.60, l * 0.42), r * 0.9), (Vec3::new(0.0, -l * 0.68, l * 0.58), r * 0.5)], 7, m); });
    }
}
/// Whoever says what suits one: a head on a stand for hats, among hats.
fn walker(k: &mut Bench, bone: Stuff, brass: Stuff, house: u8) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let c = |dx: f32, y: f32, dz: f32| v(WALKER[0] + dx, y, WALKER[2] + dz);
    k.gut(&[(c(0.0, 0.0, 0.0), 0.20), (c(0.0, 0.05, 0.0), 0.075), (c(0.02, 0.60, 0.01), 0.036), (c(0.0, 1.10, 0.0), 0.050), (c(0.0, WALKER[1] - 0.16, 0.0), 0.054)], 8, bone);
    k.block([WALKER[0], 0.0, WALKER[2]], [0.5, 2.1, 0.5]);
    // (arms for hats, like the branches of a dead tree; and two hats nobody has come back for)
    for (dx, y, dz) in [(-0.42f32, 1.36f32, 0.12f32), (0.40, 1.20, 0.22), (-0.20, 0.98, 0.40)] { k.gut(&[(c(0.0, y - 0.22, 0.0), 0.024), (c(dx * 0.6, y - 0.10, dz * 0.6), 0.018), (c(dx, y, dz), 0.012), (c(dx * 1.04, y + 0.03, dz), 0.022)], 6, brass); }
    let hat = |k: &mut Bench, at: Vec3, tall: f32, m: Stuff| { k.lathe(at.into(), [0.0, 1.0, 0.0], &[[0.150, 0.0], [0.152, 0.008], [0.092, 0.014], [0.086, tall * 0.6], [0.090, tall], [0.0, tall + 0.006]], 13, m); k.lathe((at + v(0.0, 0.016, 0.0)).into(), [0.0, 1.0, 0.0], &[[0.093, 0.0], [0.092, 0.024]], 13, S::PLATE_DARK); };
    hat(k, c(-0.436, 1.385, 0.12), 0.13, S::RUBBER);
    hat(k, c(0.416, 1.225, 0.22), 0.09, S::HIDE);
    // (the hook of the third is empty: there hangs a soup spoon)
    k.gut(&[(c(-0.208, 1.00, 0.40), 0.005), (c(-0.210, 0.90, 0.405), 0.005), (c(-0.208, 0.86, 0.40), 0.018), (c(-0.208, 0.815, 0.40), 0.013)], 6, S::STEEL);
    let q = k.bone_r("walker", WALKER, [0.0, -42.0, 0.0]);
    k.on(q, |k| {
        throat::made(k, 0, [0.0; 3], house, false, [false, false]);
        // a measuring tape hangs down either side of the stand
        for (x, l) in [(-0.105f32, 0.52f32), (0.10, 0.40)] { k.gut(&[(v(x * 0.7, -0.10, 0.06), 0.006), (v(x, -0.16, -0.02), 0.007), (v(x * 1.05, -0.16 - l, -0.03), 0.007)], 4, S::WEBBING.dyed(0xE2C878, 0.7)); }
    });
}

// ------------------------------------------------------------------------------------------------ what it does by itself

const REHEARSAL: f32 = beats(32.0);

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, [[-2.0, 1.0, -2.2], [3.4, 2.6, 0.4]]);
    throat::alive(rig, p, n, 0);
    cradle::habit(rig, p, n);
    let (c, sd) = (n.clock, n.seed as u64);
    let b = |x: &str| rig.bone(x);
    for h in ["fore0", "fore1", "trestle"] { p.grow[b(h) as usize] = Vec3::splat(GONE); }
    // ---- they have been told to stand still. One after another shifts from the one foot to the other, and looks, if one may say so, as if it had not
    for (w, legs) in [(0usize, 4usize), (1, 0), (2, 2), (3, 0)] {
        let s = sd ^ (100 + w as u64 * 7);
        let u = (c / (7.3 + w as f32 * 1.7) + s as f32 * 0.21).fract() * (7.3 + w as f32 * 1.7);
        let lean = if u < 2.2 { let x = 1.0 - (u / 1.1 - 1.0).abs(); x * x * (3.0 - 2.0 * x) } else { 0.0 };
        let side = if ((c / (7.3 + w as f32 * 1.7) + s as f32 * 0.21) as i64) % 2 == 0 { 1.0 } else { -1.0 };
        let q = b(&format!("other{w}"));
        // (whoever looks at them finds that they stand still)
        let seen = 1.0 - since(n.clocks.stare, 0.2, 3.0);
        let lean = lean * seen;
        p.slide(q, Vec3::X * side * 0.030 * lean);
        p.turn(q, Vec3::Z, -side * 2.2 * lean + stir(c * 0.21, s) * 0.5);
        p.turn(q, Vec3::Y, if w == 1 { side * 9.0 * lean } else { stir(c * 0.15, s ^ 1) * 1.2 });
        for j in 0..legs {
            // (the one it takes its weight off)
            let off = (j % 2 == 0) == (side > 0.0);
            let k = if off && (legs == 2 || j < 2) { lean } else { 0.0 };
            p.turn(b(&format!("leg{w}{j}")), Vec3::X, 13.0 * k);
            p.turn(b(&format!("shin{w}{j}")), Vec3::X, -26.0 * k);
        }
    }
    p.turn(b("flap.out"), Vec3::X, stir(c * 0.2, sd ^ 3) * 0.8);
    // ---- whoever says what suits one looks one up and down, once, slowly
    let near = since(n.clocks.near, 0.8, 1.6);
    let you = n.eyes.unwrap_or(Vec3::new(0.3, 1.6, -4.4));
    let d = you - Vec3::from(WALKER);
    let yaw = ((-d.x).atan2(-d.z).to_degrees() + 42.0).clamp(-60.0, 60.0);
    let look = if n.clocks.near > 0.0 { let u = (n.clocks.near / 3.2).min(1.0); (u * PI).sin() } else { 0.0 };
    p.turn(b("walker"), Vec3::Y, yaw * near + stir(c * 0.13, sd ^ 9) * 6.0 * (1.0 - near));
    p.turn(b("walker"), Vec3::X, -16.0 * look * near);
    // ---- the hand hangs over the stage and smooths what is not there
    let h = rig.arm("hand");
    let slow = Vec3::new(stir(c * 0.23, sd ^ 31) * 0.10, stir(c * 0.31, sd ^ 32) * 0.04, stir(c * 0.27, sd ^ 33) * 0.06);
    let (at, way) = (Spot::At(Vec3::new(1.05, 2.16, 0.02) + slow), Way::Dir(Vec3::new(0.0, -0.94, -0.34)));
    p.reach[h] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: stir(c * 0.17, sd ^ 34) * 12.0, open: 0.45 + 0.08 * stir(c * 0.5, sd ^ 35), shake: Vec3::ZERO });
    cradle::practises(rig, sp, p, n, MAKE.id, REHEARSAL, &["door", "stage"], &|s, i| rehearses(s, rig, i));
}
/// The door goes round, and somebody else stands in front. `by`: how many quarters from where it stands.
fn quarter(s: &mut Score, rig: &Rig, t: f32, long: f32, by: f32) {
    let d = rig.bone("door");
    let was = s.now(d, Dof::RY, t);
    let n = (was / 45.0).round() * 0.5 + by;
    if s.dice.chance(0.35) && long > 2.0 {
        // (it brushes on something, stops, and has to be pushed)
        let half = was + (90.0 * n - was) * s.dice.range(0.40, 0.65);
        s.go(d, Dof::RY, t, long * 0.42, half, Ease::Snap);
        s.go(d, Dof::RY, t + long * 0.42 + 0.02, 0.12, half - 2.0, Ease::Out);
        s.go(d, Dof::RY, t + long * 0.62, long * 0.38, 90.0 * n, Ease::Soft);
        s.sound(t + long * 0.40, "arm.mill.squeak", Spot::On(d, Vec3::new(0.0, 0.1, 0.0)), 0.40, 0.7);
    } else { s.go(d, Dof::RY, t, long, 90.0 * n, Ease::Soft); }
    s.hum_to(t, long, "arm.on.mill.revolve", Spot::On(d, Vec3::new(0.0, 1.2, 0.0)), [0.35, 0.45], [0.9, 1.05]);
    s.sound(t + long, "arm.mill.home", Spot::On(d, Vec3::new(0.0, 0.2, 0.0)), 0.35, 0.8);
}
/// And on, until it stands as it stood before anybody came: in the end it always does. Says how many quarters that is.
fn goes_home(s: &mut Score, rig: &Rig, t: f32, long: f32, at_least: f32) -> f32 {
    let was = s.now(rig.bone("door"), Dof::RY, t) / 90.0;
    let mut by = (-was).rem_euclid(4.0);
    if by < at_least { by += 4.0; }
    quarter(s, rig, t, long, by);
    by
}
/// What it practises: the door goes round, one is brought forward, turned this way and that, and put back; and nobody has said a word.
fn rehearses(s: &mut Score, rig: &Rig, i: u64) {
    let mut h = s.hand(rig.arm("hand"));
    let (car, stage) = (rig.bone("car"), rig.bone("stage"));
    let n = i as f32;
    match (i + s.dice.below(2) as u64) % 3 {
        0 | 1 => {
            // (it goes on from where it stood: there are four of them, and it is all one which is in front)
            s.set(rig.bone("door"), Dof::RY, 90.0 * (n % 4.0));
            quarter(s, rig, beats(2.0), beats(3.0), 1.0);
            // ---- the stage goes round for somebody who is not on it, and the hand strokes their shoulder
            s.go(car, Dof::X, beats(4.0), 1.6, 1.30, Ease::Soft);
            s.by(&mut h, beats(7.0), 2.2, Spot::At(Vec3::new(2.62, 1.28, -0.70)), Ease::Soft, [0.0, 0.1, 0.0]);
            for (j, x) in [2.44f32, 2.78, 2.50].into_iter().enumerate() { s.by(&mut h, beats(8.0 + 1.5 * j as f32), 0.9, Spot::At(Vec3::new(x, 1.26, -0.74)), Ease::Soft, [0.0, -0.02, 0.0]); s.sound(beats(8.0 + 1.5 * j as f32), "arm.mill.glove", Spot::At(Vec3::new(x, 1.26, -0.74)), 0.25, 1.1); }
            s.go(stage, Dof::RY, beats(10.0), beats(4.0), 180.0, Ease::Soft);
            s.go(stage, Dof::RY, beats(16.0), beats(4.0), 360.0, Ease::Soft);
            for k in 0..15 { let r = rig.bone(&format!("roller{k}")); s.spin(r, Vec3::Z, beats(12.0), 1.0, -2.2); s.spin(r, Vec3::Z, beats(18.0), 1.4, 0.0); }
            s.hum(beats(12.0), beats(7.0), "arm.on.mill.rollers", Spot::On(stage, Vec3::ZERO), 0.25, 0.9);
            s.go(car, Dof::X, beats(21.0), 1.8, 0.0, Ease::Soft);
            h.t = beats(20.0);
            s.home(&mut h, 2.0);
        }
        // ---- it goes along the row, and lays the back of its fingers to a shoulder
        _ => {
            s.set(rig.bone("door"), Dof::RY, 90.0 * (n % 4.0));
            s.go(car, Dof::X, beats(1.0), 1.8, -1.30, Ease::Soft);
            s.point(&h, Way::Dir(Vec3::new(0.0, -0.50, 0.86).normalize()), 1.6);
            s.by(&mut h, beats(5.0), 2.6, Spot::At(Vec3::new(-0.25, 1.35, 0.92)), Ease::Stalk, [0.0; 3]);
            s.shake(&h, 1.2, 0.003, 3.0);
            s.wait(&mut h, 1.4);
            s.by(&mut h, beats(9.0), 1.2, Spot::At(Vec3::new(-0.10, 1.32, 0.92)), Ease::Soft, [0.0; 3]);
            quarter(s, rig, beats(12.0), beats(3.0), 1.0);
            s.by(&mut h, beats(12.0), 0.9, Spot::At(Vec3::new(0.2, 1.70, 0.30)), Ease::Out, [0.0; 3]);
            s.go(car, Dof::X, beats(18.0), 1.8, 0.0, Ease::Soft);
            s.home(&mut h, 2.0);
        }
    }
}

// ------------------------------------------------------------------------------------------------ what it does

struct Work<'a> {
    rig: &'a Rig,
    j: &'a Job,
    house: u8,
    q: Table,
    t0: f32,
    h: Hand,
    key: Hand,
    gait: Gait,
    /// how tall whoever that body was made for would be
    tall: f32,
    /// which thing her head is
    head: u8,
}
/// What the bodies go on that are ordered here, and how large they are.
fn goes_on(kind: u8) -> (Gait, f32) {
    match ware(kind) { "scout" => (Gait::Rotors, 1.10), "orderly" => (Gait::Wheels, 1.60), "post" => (Gait::Legs, 1.60), "burden" => (Gait::Fours, 1.75), _ => (Gait::Fours, 1.65) }
}

fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let own = ["hound", "burden", "hound", "hound"][(j.option as usize).min(3)];
    let kind = if j.kind == 0 { kind_of(own) } else { j.kind };
    let (gait, tall) = goes_on(kind);
    let q = Table::of(rig, j);
    let mut w = Work { rig, j, house: sp.house, q, t0: 0.0, h: s.hand(rig.arm("hand")), key: s.hand(rig.arm("key")), gait, tall, head: 0 };
    w.all_mine(&mut s);
    match j.option {
        0 => w.hers(&mut s),
        1 => w.ordered(&mut s),
        2 => w.tries(&mut s),
        3 => w.back(&mut s),
        _ => w.looks_on(&mut s),
    }
    s.done()
}

const ALL: u8 = Part::Torso.bit() | Part::ArmL.bit() | Part::ArmR.bit() | Part::LegL.bit() | Part::LegR.bit();

impl Work<'_> {
    fn b(&self, n: f32) -> f32 { self.t0 + beats(n) }
    fn id(&self, n: &str) -> Id { self.rig.bone(n) }
    fn awake(&self) -> bool { self.q.she && self.j.awake }
    fn all_mine(&self, s: &mut Score) {
        for h in ["fore0", "fore1", "trestle"] { s.mine(self.id(h)); s.set(self.id(h), Dof::Size, GONE - 1.0); }
        for n in ["door", "stage"] { cradle::heavy(s, self.id(n)); }
        for n in ["car", "walker", "flap.out"] { s.mine(self.id(n)); }
        for w in 0..4 { s.mine(self.id(&format!("other{w}"))); }
        for (w, l) in [(0, 4), (2, 2)] { for j in 0..l { s.mine(self.id(&format!("leg{w}{j}"))); s.mine(self.id(&format!("shin{w}{j}"))); } }
        for i in 0..15 { s.mine(self.id(&format!("roller{i}"))); }
        s.go(self.id("walker"), Dof::RY, beats(6.0), 1.4, -26.0, Ease::Soft);
    }
    /// The stage: the ground between the feet of whoever goes there, looking to the table.
    fn stage(&self) -> Spot { Spot::On(self.id("stage"), Vec3::new(0.0, 0.092, 0.0)) }
    /// Where it hangs behind the table, by its back, until it is wanted: its feet a hand's breadth over the floor.
    fn on_hook(&self) -> Spot { let y = match self.gait { Gait::Fours => 0.62, Gait::Rotors => 0.90, _ => 0.36 }; Spot::On(self.q.root, Vec3::new(-0.06, y, 0.78)) }
    /// The rail under the hand: so far along it.
    fn car(&self, s: &mut Score, t: f32, long: f32, x: f32) {
        s.go(self.id("car"), Dof::X, t - long, long, x - RAIL[0], Ease::Soft);
        s.hum_to(t - long, long, "arm.on.mill.carrier", Spot::On(self.id("car"), Vec3::ZERO), [0.20, 0.15], [1.1, 0.9]);
    }
    /// What she stands on goes round under her, so fast from then on; and she with it.
    fn paces(&self, s: &mut Score, t: f32, long: f32, speed: f32) {
        s.paces(1, t, long, speed);
        for i in 0..15 { s.spin(self.id(&format!("roller{i}")), Vec3::Z, t, long, -speed * 4.19); }
        if speed.abs() > 0.05 { s.sound(t, "arm.mill.start", self.stage(), 0.3, 1.2); }
    }
    /// Its hand has the body by the back: `t`, when it has it.
    fn has_body(&mut self, s: &mut Score, t: f32, long: f32) {
        // (between the shoulder blades, by what it hangs by, and clear of whatever head there is on it)
        let (hold, way) = if self.gait == Gait::Fours { (Spot::Of(1, J::Seat, Vec3::new(0.0, 0.10, 0.14)), Vec3::new(-0.38, -0.89, -0.25)) } else { (Spot::Of(1, J::Chest, Vec3::new(0.0, -0.05, 0.19)), Vec3::new(-0.45, -0.84, -0.30)) };
        s.point(&self.h, Way::Dir(way.normalize()), (long * 0.8).min(1.2));
        s.roll(&self.h, 0.0, 0.6, Ease::Soft);
        s.open(&self.h, 0.95, 0.4, Ease::Out);
        s.by(&mut self.h, t, long, hold, Ease::Soft, [0.0, 0.10, 0.0]);
        s.open(&self.h, 0.10, 0.2, Ease::Hit);
        s.sound(t + 0.1, "arm.mill.clamp", hold, 0.45, 0.9);
    }
    fn lets_body_go(&mut self, s: &mut Score, t: f32) {
        self.h.t = self.h.t.max(t);
        s.open(&self.h, 1.0, 0.22, Ease::Out);
        s.wait(&mut self.h, 0.15);
        let up = s.told(&self.h).off(if self.gait == Gait::Fours { [0.0, 0.0, 0.42] } else { [0.0, 0.42, 0.10] });
        s.to(&mut self.h, up, 0.55, Ease::Out);
    }
    /// The body that has come up with her is taken off its hook and stood on the rollers; it takes its own weight, without anybody.
    fn stood(&mut self, s: &mut Score, has: f32, down: f32) {
        self.car(s, has, 1.6, 0.10);
        self.has_body(s, has, 1.6);
        let turn = cradle::faces_street();
        let up = has + 0.25;
        let hook = self.on_hook();
        s.goes(1, up, beats(0.9), self.gait, self.tall, hook.off([0.0, 0.42, 0.10]), turn, Ease::Soft);
        self.car(s, down - beats(0.6), down - beats(0.6) - up - beats(0.6), 2.10);
        s.goes(1, up + beats(0.9), down - up - beats(1.8), self.gait, self.tall, self.stage().off([0.0, 0.34, 0.0]), turn, Ease::Soft);
        s.goes(1, down - beats(0.9), beats(0.9), self.gait, self.tall, self.stage(), turn, Ease::Oil);
        let mid = s.told(&self.h);
        s.by(&mut self.h, down, down - has, mid, Ease::Line, [0.0; 3]);
        s.sound(down, "arm.mill.stands", self.stage(), 0.8, 1.0);
        s.cue(down, What::Jolt(0.03));
        self.lets_body_go(s, down + 0.3);
    }
    /// The hand is turned so that it has a head from behind, and from the side of the wall, so that one sees both, the hand and the face. `there`: where that is; `x`: 1 if she looks to the fire,
    /// as in the cup, -1 to the street.
    fn from_behind(&self, s: &mut Score, t: f32, long: f32, there: Vec3, x: f32) {
        cradle::round_an_arm(s, self.rig, &Hand { arm: self.h.arm, t: self.h.t.max(t) }, long, there, Vec3::new(0.52 * x, -0.34, -0.78), Vec3::Y);
    }
    /// And away from it: back first, and only then up.
    fn leaves_head(&mut self, s: &mut Score) {
        s.wait(&mut self.h, 0.10);
        s.to(&mut self.h, Spot::Thing(self.head, BACK + Vec3::new(0.0, 0.16, 0.52)), 0.55, Ease::Out);
    }
    /// Her head is lifted out of the cup by the ring of its neck; the leads are drawn; and from then on it is a thing in a hand. `t`: when it is out.
    fn lifts_head(&mut self, s: &mut Score, t: f32) {
        let (rig, q) = (self.rig, self.q);
        let n = s.thing(q.cup(rig), cradle::faces_fire());
        self.head = n;
        self.car(s, t - 0.5, 1.5, -0.10);
        self.from_behind(s, self.h.t, 1.0, q.there(cradle::CUP), 1.0);
        s.open(&self.h, 0.95, 0.4, Ease::Out);
        s.by(&mut self.h, t - 0.4, 1.5, q.cup(rig).off([-BACK.z, BACK.y, 0.0]), Ease::Soft, [0.0, 0.15, 0.10]);
        s.open(&self.h, ROUND, 0.2, Ease::Soft);
        // (and from now on it goes with that)
        s.by(&mut self.h, t - 0.05, 0.3, Spot::Thing(n, BACK), Ease::Soft, [0.0; 3]);
        s.sound(t - 0.3, "arm.mill.glove", q.cup(rig), 0.5, 1.0);
        s.go(q.lock, Dof::RY, t - 0.45, 0.35, -90.0, Ease::Hit);
        s.sound(t - 0.33, "arm.mill.keyturn", q.cup(rig), 0.6, 1.1);
        for i in 0..3 { for l in 0..3 { s.shown(self.id(&format!("cradle.lead.a{i}.{l}")), t - 0.12 + 0.03 * i as f32, 0.10, false); } s.sound(t - 0.12 + 0.1 * i as f32, "arm.mill.unplug", q.cup(rig), 0.5, 1.0 + 0.1 * i as f32); }
        s.deed(t, Deed::Off(Part::Head, n));
        s.parted(0, t, 0.0, Spot::thing(n), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.cue(t, What::Hurt(0.3));
        // (what sits there does not hear her any more)
        for p in [Part::Torso, Part::ArmL, Part::ArmR, Part::LegL, Part::LegR] { s.numbs(0, p, t, true); }
    }
    /// It is carried over to a neck: `to` is where that is, looking as the body does; `t` when it sits.
    fn sets_head(&mut self, s: &mut Score, from: f32, t: f32, to: Spot, turn: Quat, car: f32) {
        let n = self.head;
        self.car(s, t - 0.5, t - from - 0.6, car);
        let up = self.q.there([-0.10, 2.02, 0.10]);
        let half = from + (t - from) * 0.5;
        s.lay(n, from, half - from, Spot::At(up), Quat::from_rotation_y(0.4), Ease::Soft, [0.0; 3]);
        s.lay(n, half, t - 0.35 - half, to.off([0.0, 0.16, 0.0]), turn, Ease::Soft, [0.0, 0.10, 0.0]);
        s.lay(n, t - 0.35, 0.35, to, turn, Ease::Oil, [0.0; 3]);
        self.from_behind(s, from, t - from, self.q.there([0.6, 1.2, 0.1]), -1.0);
        s.by(&mut self.h, t, t - from, Spot::Thing(n, BACK), Ease::Line, [0.0; 3]);
        s.sound(t, "arm.mill.collar", to, 0.7, 1.0);
    }
    /// Four bolts at the neck, one a beat; and the plug, from behind: from that second on the head is on that body, and the body is hers.
    fn bolted(&mut self, s: &mut Score, first: f32, every: f32, plug: f32, who: u8) {
        let ring = |a: f32| Spot::Of(who, J::Neck, Vec3::new(a.cos() * 0.085, 0.012, a.sin() * 0.085));
        self.key_does(s, first, every, plug, &ring);
    }
    fn key_does(&mut self, s: &mut Score, first: f32, every: f32, plug: f32, ring: &dyn Fn(f32) -> Spot) {
        let turns = self.rig.has("key.turns");
        // (crosswise or round, beginning anywhere; two of them may come close together; and it may slip off one of them once)
        let order = *s.dice.pick(&[[0.6f32, 3.7, 2.2, 5.3], [2.2, 5.3, 0.6, 3.7], [5.3, 0.6, 3.7, 2.2], [3.7, 2.2, 0.6, 5.3]]);
        let slow = every > 0.9;
        let by = if slow { *s.dice.pick(&[[0.0f32, 1.0, 2.0, 3.0], [0.0, 1.0, 1.7, 3.0], [0.0, 1.3, 2.0, 3.0]]) } else { [0.0, 1.0, 2.0, 3.0] };
        let slips = if slow && s.dice.chance(0.45) { 1 + s.dice.below(3) } else { 9 };
        for i in 0..4 {
            let t = first + every * by[i];
            let at = ring(order[i]);
            if i == slips && by[i] - by[i - 1] > 0.9 {
                s.by(&mut self.key, t - 0.42, 0.16, at, Ease::Hit, [0.0; 3]);
                s.by(&mut self.key, t - 0.30, 0.10, at.off([0.03, 0.075, 0.03]), Ease::Out, [0.0; 3]);
                s.sound(t - 0.40, "arm.mill.slip", at, 0.40, 1.3);
                s.cue(t - 0.40, What::Hurt(0.08));
            }
            s.point(&self.key, Way::To(ring(0.0).off([0.0, -0.05, 0.0])), 0.3);
            let way = if i > 0 { every * (by[i] - by[i - 1]) } else { every };
            s.by(&mut self.key, t - 0.06, way.min(0.9) - 0.15, at, Ease::Soft, [0.0, 0.05, 0.0]);
            if let Some(b) = turns { s.spin(b, Vec3::Y, t - 0.05, 0.08, 8.0); s.spin(b, Vec3::Y, t + 0.35, 0.1, 0.0); }
            s.sound(t, "arm.mill.bolt", at, 0.7, 0.95 + 0.04 * i as f32);
            s.hum(t, 0.38, "arm.on.mill.key", at, 0.35, 1.1);
            s.cue(t, What::Hurt(0.12));
            s.wait(&mut self.key, 0.40);
        }
        let nape = ring(FRAC_PI_2);
        s.by(&mut self.key, plug - 0.10, 0.6, nape.off([0.0, 0.06, 0.05]), Ease::Soft, [0.0; 3]);
        s.by(&mut self.key, plug, 0.12, nape, Ease::Hit, [0.0; 3]);
        s.sound(plug, "arm.mill.plug", nape, 0.9, 0.9);
        s.fx(plug, 0.5, Fx::Crackle, nape, [0.0, 1.0, 0.0], 0.8);
        s.wait(&mut self.key, 0.25);
        s.home(&mut self.key, 1.0);
    }
    /// From that second on she is the second one here.
    fn is_hers(&self, s: &mut Score, t: f32, has: u8) {
        s.deed(t, Deed::Fit(self.head));
        s.joins(0, t);
        s.consists(0, t, self.j.has & !Part::Head.bit());
        s.consists(1, t, has | Part::Head.bit());
        if self.awake() {
            s.fight(1, t, 0.2, 0.55);
            for e in 0..2 { s.lid(1, e, t, 0.08, Some(1.25)); s.lid(1, e, t + 1.8 + 0.1 * e as f32, 0.5, None); }
            s.sees(1, t, Some(self.stage().off([-0.5, 0.0, 0.0])));
        }
    }
    /// She is to take a step: and until the beat on which she does, something answers that has more legs than she had thought of. Says how it went.
    fn a_step(&mut self, s: &mut Score, from: f32, by: f32, on: f32) -> Asked {
        let t0 = self.t0;
        // (it is asked of her on the stage; so she must be reckoned there, and no longer at the table)
        let a = asks(s, self.rig, &self.q, self.j, self.house, self.q.temper, t0, from, by, ["a step", "a step, again", "a step, last"]);
        let mut t = a.t + 0.5;
        let mut side = s.dice.sign();
        while t < self.b(on) - 1.0 {
            // it sways, takes its weight off one, and on again
            s.falls(1, t, 0.35, 0.07 * side, Ease::Soft);
            s.falls(1, t + 0.45, 0.4, 0.0, Ease::Soft);
            s.sound(t + 0.2, "arm.mill.sole", self.stage(), 0.35, 1.1);
            if s.dice.chance(0.5) { s.sits_down(1, t + 0.1, 0.35, 0.16, Ease::Soft); s.sits_down(1, t + 0.5, 0.45, 0.0, Ease::Soft); }
            // (to whoever stands there; to what she was; to what moves under her; and to whoever stands there again)
            let look = s.dice.below(5);
            if self.awake() && !a.nobody { s.sees(1, t + 0.3, Some(match look { 0 | 1 => Spot::At(Vec3::new(1.0, 1.5, -4.6)), 2 => self.q.over_there(), 3 => self.stage().off([-0.55, 0.0, -0.10]), _ => Spot::At(Vec3::new(2.6, 1.6, -4.8)) })); }
            side = -side;
            t += s.dice.range(1.3, 2.3);
        }
        if !a.nobody { s.say(a.t + 1.9, Voice::Victim, if self.gait == Gait::Fours { "four of them" } else { "not mine" }); }
        a
    }
    /// It gives under her for a moment, on the one side; and has her again.
    fn stumbles(&self, s: &mut Score, t: f32) {
        let x = s.dice.sign() * s.dice.range(0.10, 0.18);
        s.falls(1, t, 0.16, x, Ease::Snap);
        s.falls(1, t + 0.18, 0.34, -x * 0.3, Ease::Soft);
        s.falls(1, t + 0.55, 0.30, 0.0, Ease::Soft);
        s.sits_down(1, t + 0.04, 0.16, 0.26, Ease::Out);
        s.sits_down(1, t + 0.26, 0.42, 0.0, Ease::Soft);
        s.sound(t + 0.08, "arm.mill.sole", self.stage(), 0.45, 0.85);
        s.cue(t + 0.08, What::Hurt(0.08));
    }
    /// What may go wrong at the table, before her head is out of it and after. (What sits there hears nothing of her then: only the light is left.)
    fn wrong(&self, s: &mut Score, whole: Option<(f32, f32)>, after: (f32, f32)) {
        if let Some((a, b)) = whole { goes_wrong(s, self.rig, &self.q, self.j, self.q.temper, &[Gap::new(a, b)], 1); }
        goes_wrong(s, self.rig, &self.q.with(false, false), self.j, self.q.temper, &[Gap { hands: [false; 2], trunk: false, cup: false, ..Gap::new(after.0, after.1) }], 1);
    }
    /// She looks, and is asked what she says to it.
    fn and_that(&mut self, s: &mut Score, t: f32) {
        s.say(t, Voice::Head, "and that?");
        if self.awake() {
            s.sees(1, t - 1.4, Some(Spot::On(self.id("door"), Vec3::new(0.0, 1.5, -1.2))));
            s.say(t + 1.5, Voice::Victim, "and that?");
            s.sees(1, t + 3.0, Some(self.q.over_there()));
            s.sees(1, t + 4.4, Some(Spot::At(Vec3::new(1.4, 1.5, -4.0))));
        }
        s.say(t + 3.4, Voice::Head, "very much you");
    }
    /// Whoever says here what suits one has an eye on it all the time: on the stage, on what is left at the table, on the wings, and on whoever stands there and is going to pay for it; and holds their
    /// head on one side, and nods, though nobody has asked.
    fn judges(&self, s: &mut Score, from: f32, to: f32) {
        let b = self.id("walker");
        let mut t = from + s.dice.range(0.0, 1.5);
        while t < to - 2.0 {
            let at = match s.dice.weighted(&[3.0, 1.4, 1.8, 1.1]) {
                0 => Vec3::from(STAGE) + Vec3::Y * 1.0,
                1 => self.q.there([0.25, 1.0, 0.0]),
                2 => Vec3::new(s.dice.range(-1.0, 1.8), 1.6, -4.6),
                _ => Vec3::from(DOOR) + Vec3::Y * 1.3,
            };
            let d = at - Vec3::from(WALKER);
            let yaw = ((-d.x).atan2(-d.z).to_degrees() + 42.0 + 180.0).rem_euclid(360.0) - 180.0;
            let nod = (d.y - 0.2).atan2(d.x.hypot(d.z)).to_degrees().clamp(-24.0, 12.0);
            let long = s.dice.range(0.6, 1.5);
            let side = if s.dice.chance(0.45) { s.dice.sign() * s.dice.range(8.0, 19.0) } else { 0.0 };
            for (dof, v) in [(Dof::RY, yaw.clamp(-78.0, 78.0)), (Dof::RX, nod), (Dof::RZ, side)] { s.go(b, dof, t, long, v, Ease::Soft); }
            if s.dice.chance(0.3) { s.go(b, Dof::RX, t + long + 0.35, 0.22, nod - 10.0, Ease::Soft); s.go(b, Dof::RX, t + long + 0.60, 0.30, nod, Ease::Soft); }
            t += long + s.dice.range(1.3, 5.2);
        }
    }
    /// And back behind the table with her, on the hooks: the cup stays empty now.
    fn hung_up(&mut self, s: &mut Score, t: f32) -> f32 {
        self.car(s, t, 1.4, 2.10);
        self.has_body(s, t, 1.4);
        let turn = cradle::faces_street();
        s.goes(1, t + 0.25, beats(1.0), self.gait, self.tall, self.stage().off([0.0, 0.62, 0.0]), turn, Ease::Soft);
        let down = t + 0.25 + beats(3.4);
        self.car(s, down - beats(0.6), beats(1.8), 0.10);
        s.goes(1, t + 0.25 + beats(1.0), beats(1.7), self.gait, self.tall, self.on_hook().off([0.0, 0.34, 0.06]), turn, Ease::Soft);
        s.goes(1, down - beats(0.7), beats(0.7), self.gait, self.tall, self.on_hook(), turn, Ease::Oil);
        let mid = s.told(&self.h);
        s.by(&mut self.h, down, down - t, mid, Ease::Line, [0.0; 3]);
        s.sound(down, "arm.mill.hook", self.on_hook().off([0.0, 0.9, 0.0]), 0.6, 0.9);
        if self.awake() { s.fight(1, t, 0.4, 0.7); s.fight(1, down + 0.6, 1.0, 0.25); s.say(t + 0.9, Voice::Victim, "up again"); }
        self.lets_body_go(s, down + 0.15);
        down + 0.9
    }
    fn serve(&self, s: &mut Score, t: f32) { s.deed(t, Deed::Serve(if self.q.stop > 0 { self.q.stop } else { 4 })); }
    fn leaves(&mut self, s: &mut Score, t: f32) {
        for h in [&mut self.h, &mut self.key] { h.t = h.t.max(t - 0.3); s.home(h, 1.5); }
        s.open(&self.h, 0.45, 0.8, Ease::Soft);
        self.car(s, t + 1.6, 1.6, RAIL[0]);
        self.judges(s, self.b(0.6), t + 0.2);
        for d in [Dof::RY, Dof::RX, Dof::RZ] { s.go(self.id("walker"), d, t + 1.0, 1.2, 0.0, Ease::Soft); }
        s.say(t + 0.7, Voice::Head, "next");
        if s.dice.chance(0.5) { s.say(t + 1.6, Voice::Watcher, "saw that"); }
        if s.dice.chance(0.45) { s.say(t + 2.0, Voice::Staff, "in the wings"); }
        self.q.goes(s, self.rig, t + beats(1.5));
    }
    /// The table with her in the cup, what she was on the chair, and on its hooks what has been ordered.
    fn arrives(&mut self, s: &mut Score) {
        self.t0 = self.q.comes(s, self.rig, self.j);
        // (it hangs there from the first moment on, and travels with the table)
        s.goes(1, 0.0, 0.0, self.gait, self.tall, self.on_hook(), cradle::faces_street(), Ease::Line);
        s.consists(1, 0.0, ALL);
    }

    // ------------------------------------------------------------- the options

    /// From the hook to the first word she is asked: the same whatever has been ordered.
    fn onto(&mut self, s: &mut Score, at: f32) {
        self.stood(s, self.b(at + 0.2), self.b(at + 3.0));
        quarter(s, self.rig, self.b(at + 0.6), beats(3.4), 1.0);
        if self.awake() { s.sees(0, self.b(at), Some(Spot::Of(1, J::Chest, Vec3::ZERO))); s.sees(0, self.b(at + 4.2), Some(Spot::Of(1, J::Neck, Vec3::ZERO))); s.say(self.b(at + 1.6), Voice::Victim, "no head on it"); }
        // (the stage goes round once with it: one is to see it from all sides)
        s.go(self.id("stage"), Dof::RY, self.b(at + 3.2), beats(2.6), 360.0, Ease::Soft);
        s.say(self.b(at + 4.0), Voice::Head, "from all sides");
        self.lifts_head(s, self.b(at + 7.0));
        self.sets_head(s, self.b(at + 7.05), self.b(at + 11.0), Spot::Of(1, J::Neck, Vec3::ZERO), Quat::IDENTITY, 2.05);
        if self.awake() { s.say(self.b(at + 8.0), Voice::Victim, "carried"); s.sees(0, self.b(at + 8.4), Some(self.q.over_there())); }
        self.bolted(s, self.b(at + 12.0), beats(1.0), self.b(at + 16.0), 1);
        s.open(&self.h, 0.9, 0.3, Ease::Out);
        self.h.t = self.h.t.max(self.b(at + 16.2));
        self.leaves_head(s);
        self.is_hers(s, self.b(at + 16.0) + 0.05, ALL);
    }
    /// *On her own arms.*
    fn hers(&mut self, s: &mut Score) {
        self.arrives(s);
        self.onto(s, 0.0);
        self.wrong(s, Some((self.b(0.4), self.b(6.2))), (self.b(17.0), self.b(54.0)));
        let a = self.a_step(s, 17.6, 25.6, 27.0);
        // ---- the first step
        let step = self.b(27.0);
        self.paces(s, step - 0.35, 0.8, 0.75);
        s.sound(step, "arm.mill.step", self.stage(), 0.7, 1.0);
        for i in 1..5 { s.sound(self.b(27.0 + 0.62 * i as f32), "arm.mill.step", self.stage(), 0.45, 1.0 + 0.04 * (i % 2) as f32); }
        s.cue(step, What::Dread(0.4));
        if !a.nobody { s.say(step + 0.5, Voice::Victim, "a step"); s.sees(1, step, Some(self.stage().off([-0.9, 0.2, 0.0]))); }
        self.paces(s, self.b(29.6), 0.7, 0.0);
        // ---- two iron legs come off in front: it is held up under the chest meanwhile
        let off = self.b(30.0);
        let trestle = self.id("trestle");
        s.shown(trestle, off - 0.9, 0.1, true);
        s.go(trestle, Dof::Y, off - 0.8, 0.6, 0.50, Ease::Oil);
        s.consists(1, off, Part::Head.bit() | Part::Torso.bit() | Part::LegL.bit() | Part::LegR.bit());
        for (i, j) in [J::ShoulderL, J::ShoulderR].into_iter().enumerate() {
            let f = self.id(&format!("fore{i}"));
            let at = self.stage().off([-0.30, 0.05, if i == 0 { 0.16 } else { -0.16 }]);
            s.rides(self.rig, f, 0.0, 0.0, Spot::Of(1, j, Vec3::ZERO), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.shown(f, off, 0.02, true);
            // (they fall, and the rollers take them away)
            s.rides(self.rig, f, off + 0.25 * i as f32, 0.32, at, Quat::from_rotation_z(-1.45), Ease::Drop, [0.0; 3]);
            s.rides(self.rig, f, off + 0.9, 1.5, self.stage().off([1.25, 0.05, if i == 0 { 0.16 } else { -0.16 }]), Quat::from_rotation_z(-1.62), Ease::In, [0.0; 3]);
            s.shown(f, off + 2.4, 0.12, false);
            s.sound(off + 0.3 + 0.25 * i as f32, "arm.mill.tumble", at, 0.6, 1.0);
            s.sound(off + 0.02, "arm.mill.joint", Spot::Of(1, j, Vec3::ZERO), 0.6, 0.95);
        }
        for i in 0..15 { let r = self.id(&format!("roller{i}")); s.spin(r, Vec3::Z, off + 0.8, 0.3, -3.4); s.spin(r, Vec3::Z, off + 2.2, 0.4, 0.0); }
        // ---- and her own are brought over from the one who sits there, one after the other
        // (whichever is nearer to hand)
        let first = s.dice.below(2);
        let sides: Vec<usize> = [first, 1 - first].into_iter().filter(|i| self.q.arms[*i]).collect();
        let mut fits = vec![];
        for (n, side) in sides.iter().copied().enumerate() {
            let (part, sh, wr) = [(Part::ArmL, J::ShoulderL, J::WristL), (Part::ArmR, J::ShoulderR, J::WristR)][side];
            let limb = Limb::On(0, side);
            let thing = s.thing(Spot::limb(sh, [0.0; 3]), Quat::IDENTITY);
            fits.push((thing, side));
            let t = self.b(32.2 + 6.0 * n as f32);
            self.q.strap(s, side, t - 1.4, 0.3, false);
            self.car(s, t - 0.3, 1.4, 0.55);
            // (from outside, whichever it is: there is a head between the two of them)
            s.point(&self.h, Way::Dir(Vec3::new(0.0, -0.78, if side == 0 { -0.62 } else { 0.62 }).normalize()), 1.0);
            s.open(&self.h, 0.95, 0.3, Ease::Out);
            s.by(&mut self.h, t - 0.25, 1.3, Spot::limb(sh, [0.0, -0.13, 0.02]), Ease::Soft, [0.0, 0.15, 0.0]);
            s.open(&self.h, GRIP, 0.18, Ease::Hit);
            s.bends(limb, 0, t - 0.03, 0.02, Some(34.0), Ease::Line);
            s.deed(t, Deed::Off(part, thing));
            s.sound(t, "arm.mill.joint", Spot::limb(sh, [0.0; 3]), 0.7, 0.9);
            s.fx(t, 0.4, Fx::Oil, Spot::limb(sh, [0.0; 3]), [0.0, -1.0, 0.0], 0.3);
            if let Some(at) = s.pinned(0, wr) { s.pin(0, wr, t, 0.1, at, 0.0, Ease::Line); }
            // (over what is left of her, and to the shoulder over there: there it goes on forward, for the moment)
            let to = Spot::Of(1, sh, Vec3::ZERO);
            let there = t + beats(2.3);
            self.car(s, there - 0.3, beats(1.8), 2.05);
            s.lay(thing, t + 0.05, beats(1.1), Spot::At(self.q.there([1.25, 1.62, 0.10])), Quat::from_rotation_y(0.6), Ease::Soft, [0.0; 3]);
            let fwd = Quat::from_rotation_x(-1.15);
            s.lay(thing, t + 0.05 + beats(1.1), beats(1.1), to, fwd, Ease::Soft, [0.0, 0.06, 0.0]);
            s.by(&mut self.h, there, there - t, Spot::Thing(thing, Vec3::new(0.0, -0.13, 0.02)), Ease::Line, [0.0; 3]);
            s.sound(there, "arm.mill.hook_home", to, 0.6, 1.1);
            // ---- lead by lead: at each of them something in the hand wakes up
            for i in 0..3 {
                let u = there + beats(0.7 + 0.7 * i as f32);
                s.sound(u, "arm.mill.plug", to, 0.6, 1.0 + 0.1 * i as f32);
                s.fx(u, 0.25, Fx::Crackle, to, [0.0, 1.0, 0.0], 0.6);
                s.bends(limb, [FINGERS, THUMB, WRIST][i], u + 0.05, 0.10, Some([62.0, 40.0, 24.0][i]), Ease::Hit);
                s.bends(limb, [FINGERS, THUMB, WRIST][i], u + 0.30, 0.45, Some([8.0, 6.0, 0.0][i]), Ease::Soft);
            }
            if n == 0 && self.awake() { s.sees(1, there + 0.4, Some(Spot::thing(thing))); s.say(there + beats(2.6), Voice::Victim, "my arm"); s.smile(1, there + beats(2.4), 0.8, Some(0.55)); }
        }
        s.open(&self.h, 1.0, 0.25, Ease::Out);
        let free = self.b(44.0);
        self.h.t = self.h.t.max(free - 0.4);
        s.by(&mut self.h, free + 0.8, 0.9, Spot::At(Vec3::new(2.4, 2.1, -0.10)), Ease::Out, [0.0; 3]);
        // ---- for a moment she has them before her; and then they are let go, and reach the floor
        for (thing, side) in &fits {
            let limb = Limb::On(0, *side);
            let to = Spot::Of(1, [J::ShoulderL, J::ShoulderR][*side], Vec3::ZERO);
            let x = if *side == 0 { -1.0f32 } else { 1.0 };
            s.lay(*thing, self.b(42.6), 0.9, to, Quat::from_rotation_x(-1.75) * Quat::from_rotation_z(-x * 0.20), Ease::Soft, [0.0; 3]);
            s.bends(limb, 0, self.b(42.6), 0.9, Some(48.0), Ease::Soft);
            for i in 0..3 { s.bends(limb, FINGERS, self.b(43.3) + 0.35 * i as f32, 0.16, Some(44.0), Ease::Soft); s.bends(limb, FINGERS, self.b(43.3) + 0.35 * i as f32 + 0.17, 0.16, Some(4.0), Ease::Soft); }
        }
        if self.awake() && !fits.is_empty() { s.say(self.b(43.2), Voice::Victim, "both of them"); s.sees(1, self.b(42.6), Some(Spot::thing(fits[0].0))); }
        let mut has = Part::Head.bit() | Part::Torso.bit() | Part::LegL.bit() | Part::LegR.bit();
        for (n, (thing, side)) in fits.iter().enumerate() {
            let limb = Limb::On(0, *side);
            let to = Spot::Of(1, [J::ShoulderL, J::ShoulderR][*side], Vec3::ZERO);
            let t = self.b(46.0 + 1.6 * n as f32);
            // (straight down, the hand flat before it)
            s.lay(*thing, t - 1.1, 1.1, to, Quat::IDENTITY, Ease::In, [0.0; 3]);
            s.bends(limb, 0, t - 1.0, 0.9, Some(6.0), Ease::Soft);
            s.bends(limb, WRIST, t - 0.7, 0.6, Some(-70.0), Ease::Soft);
            s.bends(limb, FINGERS, t - 0.7, 0.6, Some(0.0), Ease::Soft);
            has |= [Part::ArmL, Part::ArmR][*side].bit();
            s.deed(t, Deed::Fit(*thing));
            s.consists(1, t, has);
            s.sound(t, "arm.mill.sole", self.stage(), 0.8, 0.95);
            s.cue(t, What::Jolt(0.02));
        }
        // (where one of hers was missing the iron one stays: it is put back)
        for side in 0..2 { if !sides.contains(&side) { has |= [Part::ArmL, Part::ArmR][side].bit(); let t = self.b(46.4); s.consists(1, t, has); s.sound(t, "arm.mill.hook_home", Spot::Of(1, [J::ShoulderL, J::ShoulderR][side], Vec3::ZERO), 0.6, 0.9); } }
        s.go(trestle, Dof::Y, self.b(48.4), 0.7, 0.0, Ease::Oil);
        s.shown(trestle, self.b(48.4) + 0.75, 0.1, false);
        if self.awake() {
            // ---- she wants to put her hands before her face, and finds that she is standing on them
            let t = self.b(49.6);
            s.smile(1, t, 0.9, Some(-0.5));
            s.sees(1, t - 0.4, Some(Spot::Of(1, J::WristR, Vec3::ZERO)));
            s.falls(1, t, 0.30, 0.13, Ease::Snap);
            s.falls(1, t + 0.45, 0.30, 0.0, Ease::Soft);
            s.falls(1, t + 1.1, 0.30, -0.12, Ease::Snap);
            s.falls(1, t + 1.55, 0.35, 0.0, Ease::Soft);
            s.sees(1, t + 2.3, Some(Spot::At(Vec3::new(1.3, 1.5, -4.6))));
            for i in 0..2 { s.sound(t + 0.5 + 1.1 * i as f32, "arm.mill.sole", self.stage(), 0.6, 1.1); }
            s.say(t + 1.3, Voice::Victim, "standing on them");
            s.cue(t + 1.0, What::Dread(0.7));
            s.smile(1, self.b(56.0), 1.0, None);
        }
        // ---- the looking-glass
        s.go(self.id("stage"), Dof::RY, self.b(51.4), beats(2.2), 360.0 + 62.0, Ease::Soft);
        quarter(s, self.rig, self.b(51.8), beats(2.6), 0.5);
        self.and_that(s, self.b(55.2));
        self.serve(s, self.b(56.0));
        s.go(self.id("stage"), Dof::RY, self.b(58.0), beats(1.8), 360.0, Ease::Soft);
        goes_home(s, self.rig, self.b(59.0), beats(5.0), 0.5);
        let end = self.hung_up(s, self.b(60.4));
        self.leaves(s, end);
    }
    /// *What has been ordered.*
    fn ordered(&mut self, s: &mut Score) {
        self.arrives(s);
        self.onto(s, 0.0);
        self.wrong(s, Some((self.b(0.4), self.b(6.2))), (self.b(17.0), self.b(39.0)));
        self.walks_in_it(s, 0.0);
        let end = self.hung_up(s, self.b(40.4));
        self.leaves(s, end);
    }
    /// From the word she is asked to what she says to it: a step, three more, and that? (Beat 20 to 40 after `at`.)
    fn walks_in_it(&mut self, s: &mut Score, at: f32) {
        let a = self.a_step(s, at + 20.0, at + 25.6, at + 27.0);
        let step = self.b(at + 27.0);
        let speed = match self.gait { Gait::Wheels => 0.9, Gait::Rotors => 0.7, _ => 0.75 };
        self.paces(s, step - 0.35, 0.8, speed);
        s.sound(step, if self.gait == Gait::Wheels { "arm.mill.glide" } else { "arm.mill.step" }, self.stage(), 0.7, 1.0);
        s.cue(step, What::Dread(0.4));
        if !a.nobody {
            s.say(step + 0.5, Voice::Victim, "a step");
            // (at where it takes her; and at whoever sees it)
            s.sees(1, step - 0.2, Some(self.stage().off([-0.8, 0.1, 0.0])));
            s.sees(1, self.b(at + 29.4), Some(Spot::At(Vec3::new(1.2, 1.5, -4.6))));
            s.sees(1, self.b(at + 32.6), Some(self.stage().off([-0.6, 0.2, 0.0])));
        }
        for i in 0..4 { s.sound(self.b(at + 30.0 + i as f32), "arm.mill.step", self.stage(), 0.45, 1.0); }
        self.paces(s, self.b(at + 29.0), 0.9, speed * 1.5);
        // (or it does not go so well)
        if self.gait != Gait::Rotors && s.dice.chance(0.6) { let t = self.b(at + s.dice.range(28.2, 32.0)); self.stumbles(s, t); }
        self.paces(s, self.b(at + 33.0), 0.9, 0.0);
        s.go(self.id("stage"), Dof::RY, self.b(at + 33.6), beats(1.8), 360.0 + 62.0, Ease::Soft);
        quarter(s, self.rig, self.b(at + 33.8), beats(2.0), 0.5);
        self.and_that(s, self.b(at + 36.0));
        self.serve(s, self.b(at + 37.0));
        s.go(self.id("stage"), Dof::RY, self.b(at + 38.4), beats(1.6), 360.0, Ease::Soft);
        goes_home(s, self.rig, self.b(at + 39.0), beats(5.0), 0.5);
    }
    /// *Three to choose from.* First two out of the wings. They are the shop's, and nobody has ever taken one.
    fn tries(&mut self, s: &mut Score) {
        self.arrives(s);
        s.say(self.b(1.0), Voice::Head, "to choose from");
        self.wrong(s, Some((self.b(0.4), self.b(7.6))), (self.b(17.0), self.b(80.0)));
        let mut order = [0usize, 1, 2, 3];
        s.dice.shuffle(&mut order);
        for (n, w) in order.into_iter().take(2).enumerate() { self.one_of_theirs(s, w, 1.0 + 28.0 * n as f32, n); }
        // ---- and then her own
        self.t0 += beats(56.0);
        s.say(self.b(1.0), Voice::Head, "and now yours");
        self.onto_from_hand(s);
        self.walks_in_it(s, -4.0);
        let end = self.hung_up(s, self.b(36.4));
        self.leaves(s, end);
    }
    /// Her head comes from the hand it is in already, onto what has been ordered: `onto` without the beginning.
    fn onto_from_hand(&mut self, s: &mut Score) {
        // (it was set back in the cup after the last)
        self.stood(s, self.b(0.6), self.b(3.4));
        s.go(self.id("stage"), Dof::RY, self.b(3.6), beats(1.6), 720.0, Ease::Soft);
        self.again_out(s, self.b(6.0));
        self.sets_head(s, self.b(6.05), self.b(9.0), Spot::Of(1, J::Neck, Vec3::ZERO), Quat::IDENTITY, 2.05);
        self.bolted(s, self.b(9.8), beats(0.75), self.b(13.4), 1);
        s.open(&self.h, 0.9, 0.3, Ease::Out);
        self.h.t = self.h.t.max(self.b(13.6));
        let up = s.told(&self.h).off([0.0, 0.45, 0.25]);
        s.to(&mut self.h, up, 0.7, Ease::Out);
        self.is_hers(s, self.b(13.4) + 0.05, ALL);
        s.go(self.id("stage"), Dof::RY, self.b(14.0), 0.02, 360.0, Ease::Line);
    }
    /// Out of the cup once more: it is a thing already.
    fn again_out(&mut self, s: &mut Score, t: f32) {
        let q = self.q;
        self.car(s, t - 0.5, 1.5, -0.10);
        self.from_behind(s, self.h.t, 1.0, q.there(cradle::CUP), 1.0);
        s.open(&self.h, 0.95, 0.4, Ease::Out);
        s.by(&mut self.h, t - 0.3, 1.4, Spot::Thing(self.head, BACK), Ease::Soft, [0.0, 0.15, 0.10]);
        s.open(&self.h, ROUND, 0.2, Ease::Soft);
        s.sound(t - 0.2, "arm.mill.glove", q.cup(self.rig), 0.5, 1.0);
    }
    /// One of those in the wings is brought forward (`at`: from which beat on), has her head on for nine seconds, goes as it goes, and is put back.
    fn one_of_theirs(&mut self, s: &mut Score, w: usize, at: f32, n: usize) {
        let rig = self.rig;
        let o = self.id(&format!("other{w}"));
        let door = self.id("door");
        // (it stands in the wing that comes to the front: so far has the door gone then)
        let quarters = (4 - w) as f32 % 4.0;
        let turns = if n == 0 { quarters } else { let was = s.now(door, Dof::RY, self.b(at)) / 90.0; let mut q = quarters; while q < was + 0.5 { q += 4.0; } q };
        let was = s.now(door, Dof::RY, self.b(at)) / 90.0;
        quarter(s, rig, self.b(at + 0.2), beats(2.4), turns - was);
        let front = Vec3::from(DOOR) + Vec3::new(0.0, 0.03, -STANDS);
        // ---- out with it
        let (hi, stage) = (Vec3::from(NECKS[w]), self.stage());
        let has = self.b(at + 3.0);
        self.car(s, has, 1.4, -0.10);
        s.point(&self.h, Way::Dir(Vec3::new(0.0, -0.66, 0.75).normalize()), 1.2);
        s.open(&self.h, 0.95, 0.4, Ease::Out);
        let grip = Vec3::new(0.0, hi.y - 0.10, hi.z + 0.02);
        s.by(&mut self.h, has, 1.6, Spot::On(o, grip), Ease::Soft, [0.0, 0.1, 0.0]);
        s.open(&self.h, 0.12, 0.2, Ease::Hit);
        s.sound(has + 0.1, "arm.mill.clamp", Spot::At(front + Vec3::Y * hi.y), 0.4, 0.9);
        s.point(&Hand { arm: self.h.arm, t: has + 0.3 }, Way::Dir(Vec3::new(0.0, -0.94, -0.34)), beats(1.6));
        let on = self.b(at + 5.6);
        self.car(s, on - 0.3, beats(1.8), 2.10);
        s.rides(rig, o, has + 0.2, beats(1.0), Spot::At(front + Vec3::new(0.7, 0.30, -0.75)), Quat::from_rotation_y(0.5), Ease::Soft, [0.0, 0.1, 0.0]);
        s.rides(rig, o, has + 0.2 + beats(1.0), on - has - 0.2 - beats(1.0), stage, cradle::faces_street(), Ease::Soft, [0.0, 0.15, 0.0]);
        s.by(&mut self.h, on, on - has, Spot::On(o, grip), Ease::Line, [0.0; 3]);
        s.sound(on, "arm.mill.stands", stage, 0.6, 1.1);
        s.open(&self.h, 1.0, 0.2, Ease::Out);
        // ---- on with her head
        if n == 0 { self.lifts_head(s, self.b(at + 7.6)); } else { self.again_out(s, self.b(at + 7.6)); }
        let neck = Spot::On(o, hi);
        self.sets_head(s, self.b(at + 7.65), self.b(at + 10.4), neck, Quat::IDENTITY, 2.05);
        let ring = move |a: f32| Spot::On(o, hi + Vec3::new(a.cos() * 0.080, 0.012, a.sin() * 0.080));
        self.key_does(s, self.b(at + 11.0), beats(0.5), self.b(at + 13.2), &ring);
        self.h.t = self.h.t.max(self.b(at + 13.4));
        s.open(&self.h, 1.0, 0.25, Ease::Out);
        self.leaves_head(s);
        if self.awake() { s.sees(0, self.b(at + 13.2), Some(stage.off([-0.8, 0.0, 0.0]))); for e in 0..2 { s.lid(0, e, self.b(at + 13.2), 0.1, Some(1.25)); s.lid(0, e, self.b(at + 15.4), 0.4, None); } }
        s.say(self.b(at + 14.0), Voice::Head, "a step");
        // ---- nine seconds, by whatever it has to go on
        self.goes_as_it_goes(s, w, self.b(at + 15.0), beats(6.0));
        s.go(self.id("stage"), Dof::RY, self.b(at + 17.0), beats(3.0), 360.0 * (n as f32 + 1.0), Ease::Soft);
        s.say(self.b(at + 20.4), Voice::Head, "and that?");
        if self.awake() { s.say(self.b(at + 21.6), Voice::Victim, "not that"); }
        // ---- off again, and back into the wing with it
        let off = self.b(at + 23.6);
        self.from_behind(s, self.h.t, 0.8, Vec3::from(STAGE) + Vec3::Y * 1.2, -1.0);
        s.by(&mut self.h, off - 0.3, 0.9, Spot::Thing(self.head, BACK), Ease::Soft, [0.0; 3]);
        s.open(&self.h, ROUND, 0.2, Ease::Soft);
        s.sound(off, "arm.mill.unplug", neck, 0.7, 1.0);
        let cup = self.q.cup(rig);
        let back = self.b(at + 26.5);
        self.car(s, back - 0.4, beats(1.8), -0.10);
        s.lay(self.head, off + 0.05, beats(1.3), Spot::At(self.q.there([0.3, 2.05, 0.10])), Quat::from_rotation_y(-0.4), Ease::Soft, [0.0; 3]);
        s.lay(self.head, off + 0.05 + beats(1.3), back - off - 0.05 - beats(1.3), cup, cradle::faces_fire(), Ease::Soft, [0.0, 0.10, 0.0]);
        self.from_behind(s, off + 0.2, (back - off) * 0.7, self.q.there(cradle::CUP), 1.0);
        s.by(&mut self.h, back, back - off, Spot::Thing(self.head, BACK), Ease::Line, [0.0; 3]);
        s.open(&self.h, 1.0, 0.2, Ease::Out);
        self.leaves_head(s);
        s.sound(back, "arm.mill.hook_home", cup, 0.5, 1.1);
        // (the rollers have it, and the shop's own go home by themselves: it is turned, and slides back along the wall)
        let t = off + 0.8;
        let was = Spot::On(self.rig.bones[o as usize].on, Vec3::new(0.0, 0.0, -STANDS));
        s.rides(rig, o, t, beats(1.4), Spot::At(Vec3::new(2.30, 0.03, 0.55)), Quat::from_rotation_y(0.9), Ease::Soft, [0.0; 3]);
        s.rides(rig, o, t + beats(1.4), beats(1.6), Spot::At(front + Vec3::new(0.9, 0.0, -0.45)), Quat::from_rotation_y(FRAC_PI_2), Ease::Soft, [0.0; 3]);
        s.rides(rig, o, t + beats(3.0), beats(0.9), was, Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        s.hum(t, beats(3.8), "arm.on.mill.rollers", Spot::On(o, Vec3::ZERO), 0.2, 1.1);
    }
    /// One of the shop's goes, on the rollers: on four, on two; the one on wheels is drawn; the lamp post only sways.
    fn goes_as_it_goes(&self, s: &mut Score, w: usize, t: f32, long: f32) {
        let o = self.id(&format!("other{w}"));
        let speed = [0.8f32, 0.9, 0.55, 0.0][w];
        for i in 0..15 { let r = self.id(&format!("roller{i}")); s.spin(r, Vec3::Z, t, 0.6, -speed * 4.19); s.spin(r, Vec3::Z, t + long - 0.5, 0.5, 0.0); }
        let legs = [4usize, 0, 2, 0][w];
        let step = if w == 0 { 0.62 } else { 0.95 };
        let n = (long / step) as usize;
        for i in 0..n {
            let u = t + step * i as f32;
            for j in 0..legs {
                // (crosswise on four; by turns on two)
                let first = if legs == 4 { (j == 0 || j == 3) == (i % 2 == 0) } else { (j == 0) == (i % 2 == 0) };
                let (leg, shin) = (self.id(&format!("leg{w}{j}")), self.id(&format!("shin{w}{j}")));
                let far = if w == 2 { 24.0 } else { 20.0 };
                s.go(leg, Dof::RX, u, step, if first { far } else { -far * 0.8 }, Ease::Soft);
                if first { s.go(shin, Dof::RX, u, step * 0.45, -34.0, Ease::Soft); s.go(shin, Dof::RX, u + step * 0.45, step * 0.5, 0.0, Ease::Soft); }
            }
            if legs > 0 { s.sound(u + step * 0.95, "arm.mill.step", self.stage(), 0.45, if i % 2 == 0 { 1.0 } else { 0.94 }); s.go(o, Dof::Y, u, step * 0.5, 0.012, Ease::Soft); s.go(o, Dof::Y, u + step * 0.5, step * 0.5, 0.0, Ease::Soft); }
            if legs == 0 { let d = if i % 2 == 0 { 3.0 } else { -3.0 }; s.go(o, Dof::RZ, u, step, if w == 3 { d * 2.0 } else { d * 0.5 }, Ease::Soft); }
        }
        for j in 0..legs { s.go(self.id(&format!("leg{w}{j}")), Dof::RX, t + step * n as f32, 0.4, 0.0, Ease::Soft); }
        s.go(o, Dof::RZ, t + long, 0.4, 0.0, Ease::Soft);
    }
    /// *Off again.* She has come on what she was on; her head goes into the cup, and that goes round into the wing, and lifts one foot for a while.
    fn back(&mut self, s: &mut Score) {
        let (rig, q) = (self.rig, self.q);
        let none = Job { has: self.j.has & !Part::Head.bit(), ..*self.j };
        self.t0 = Table::of(rig, &none).comes(s, rig, &none);
        let turn = cradle::faces_street();
        s.goes(1, 0.0, 0.0, self.gait, self.tall, self.on_hook(), turn, Ease::Line);
        s.consists(1, 0.0, ALL | Part::Head.bit());
        s.consists(0, 0.0, self.j.has & !Part::Head.bit());
        s.fight(1, 0.0, 0.1, if self.awake() { 0.3 + 0.5 * self.j.fight } else { 0.0 });
        if self.awake() { s.sees(1, 0.2, Some(Spot::At(Vec3::new(0.2, 1.5, -4.0)))); s.sees(1, self.b(1.0), Some(q.cup(rig))); }
        s.say(self.b(1.0), Voice::Head, "off again");
        if self.awake() { s.say(self.b(2.6), Voice::Victim, "off again"); }
        // ---- the plug, and four bolts: there where it hangs
        self.has_body(s, self.b(2.0), 1.8);
        self.car(s, self.b(2.0), 1.8, 0.10);
        let nape = Spot::Of(1, J::Neck, Vec3::new(0.0, 0.03, 0.09));
        s.sound(self.b(4.0), "arm.mill.unplug", nape, 0.8, 1.0);
        s.fx(self.b(4.0), 0.5, Fx::Crackle, nape, [0.0, 1.0, 0.0], 0.8);
        s.cue(self.b(4.0), What::Hurt(0.4));
        let by = *s.dice.pick(&[[0.0f32, 1.0, 2.0, 3.0], [0.0, 0.5, 2.0, 3.0], [0.0, 1.5, 2.0, 2.5], [0.0, 1.0, 1.5, 3.0]]);
        for (i, k) in by.into_iter().enumerate() { s.sound(self.b(6.0 + k), "arm.mill.bolt", nape, 0.6, 1.0 - 0.04 * i as f32); s.cue(self.b(6.0 + k), What::Hurt(0.1)); }
        // ---- the head into its cup
        let off = self.b(9.6);
        let n = s.thing(Spot::Of(1, J::Neck, Vec3::ZERO), Quat::IDENTITY);
        self.head = n;
        self.h.t = self.h.t.max(self.b(8.0));
        s.open(&self.h, 0.95, 0.3, Ease::Out);
        self.from_behind(s, self.h.t, 0.8, q.there([-0.06, 1.3, 0.78]), -1.0);
        s.by(&mut self.h, off - 0.2, 0.9, Spot::Of(1, J::Neck, BACK), Ease::Soft, [0.0, 0.2, 0.10]);
        s.open(&self.h, ROUND, 0.2, Ease::Soft);
        s.by(&mut self.h, off + 0.02, 0.05, Spot::Thing(n, BACK), Ease::Line, [0.0; 3]);
        s.deed(off, Deed::Off(Part::Head, n));
        s.consists(1, off, ALL);
        s.consists(0, off, self.j.has);
        s.parted(0, off, 0.0, Spot::thing(n), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.fight(0, off, 0.1, if self.awake() { 0.3 } else { 0.0 });
        let cup = q.cup(rig);
        let in_ = self.b(12.0);
        s.lay(n, off + 0.05, beats(1.1), Spot::At(q.there([-0.35, 1.98, 0.35])), Quat::from_rotation_y(0.2), Ease::Soft, [0.0; 3]);
        s.lay(n, off + 0.05 + beats(1.1), in_ - off - 0.05 - beats(1.1), cup, cradle::faces_fire(), Ease::Soft, [0.0, 0.05, 0.0]);
        self.from_behind(s, off + 0.2, (in_ - off) * 0.7, q.there(cradle::CUP), 1.0);
        s.by(&mut self.h, in_, in_ - off, Spot::Thing(n, BACK), Ease::Line, [0.0; 3]);
        s.sound(in_, "arm.mill.hook_home", cup, 0.7, 1.05);
        s.go(q.lock, Dof::RY, in_ + 0.1, 0.35, 90.0, Ease::Hit);
        s.open(&self.h, 1.0, 0.2, Ease::Out);
        self.leaves_head(s);
        s.deed(in_ + 0.05, Deed::Fit(n));
        if self.awake() { s.sees(0, in_ + 0.2, Some(Spot::Of(1, J::Chest, Vec3::ZERO))); s.say(in_ + 1.6, Voice::Victim, "without me"); }
        // (what sits there has nothing to do with her any more)
        goes_wrong(s, rig, &q.with(q.she, false), self.j, q.temper, &[Gap { hands: [false; 2], trunk: false, ..Gap::new(in_ + 1.0, self.b(26.0)) }], 1);
        // ---- and what she was on goes round into the wing. One of the four has been empty all the time: it is the one that it came from
        let (w, own) = match self.gait { Gait::Fours => (0usize, true), Gait::Wheels => (1, true), Gait::Legs => (2, true), Gait::Rotors => (3, false) };
        let o = self.id(&format!("other{w}"));
        if own { s.shown(o, 0.0, 0.0, false); }
        // (that wing comes to the front on the left, where one sees into it past the table)
        quarter(s, rig, self.b(8.4), beats(5.6), 3.5 - w as f32);
        self.has_body(s, self.b(14.4), 1.6);
        // (not right over the way it takes: whatever goes by under the foot of an arm has its elbow whipped round)
        self.car(s, self.b(15.6), 1.2, 0.76);
        let far = if own { STANDS } else { STANDS + 0.40 };
        let place = |deg: f32| { let a = Quat::from_rotation_y((deg - 45.0).to_radians()); (Vec3::from(DOOR) + a * Vec3::new(0.0, 0.03, -far), a) };
        let (there, looks) = place(0.0);
        let has = self.b(14.6);
        s.goes(1, has, beats(1.2), self.gait, self.tall, self.on_hook().off([0.0, 0.50, 0.20]), turn, Ease::Soft);
        s.goes(1, has + beats(1.2), beats(1.1), self.gait, self.tall, Spot::At(there + Vec3::new(0.05, 0.30, -0.70)), looks, Ease::Soft);
        s.goes(1, has + beats(2.3), beats(0.9), self.gait, self.tall, Spot::At(there), looks, Ease::Oil);
        let mid = s.told(&self.h);
        { let mut h = self.h; s.by(&mut h, self.b(17.8), beats(3.2), mid, Ease::Line, [0.0; 3]); self.h = h; }
        self.lets_body_go(s, self.b(17.9));
        // (and out from under the hood with the hand, before the door goes round)
        s.to(&mut self.h, Spot::At(there + Vec3::new(0.05, 1.45, -1.70)), 0.45, Ease::Out);
        s.sound(self.b(17.8), "arm.mill.stands", Spot::At(there), 0.6, 0.9);
        // ---- once right round, past the table, past the glass, and behind; and there it is again, and is one of the four
        let door = self.id("door");
        let from = s.now(door, Dof::RY, self.b(18.9));
        quarter(s, rig, self.b(18.9), beats(5.6), 4.0);
        let rides = |w: &Work, s: &mut Score, a: f32, b: f32| { let (at, q) = place(s.now(door, Dof::RY, b) - from); s.goes(1, a, b - a, w.gait, w.tall, Spot::At(at), q, Ease::Line); };
        const N: usize = 40;
        for i in 0..N { let (a, dt) = (self.b(18.9) + beats(5.6) * i as f32 / N as f32, beats(5.6) / N as f32); rides(&*self, s, a, a + dt); }
        s.say(self.b(19.6), Voice::Head, "in the wing");
        // ---- there it stands; and at the moment it lifts a foot, and holds it up for a while, as if somebody had called
        let t = self.b(27.0);
        s.falls(1, t - 0.4, 0.5, 0.05, Ease::Soft);
        s.sits_down(1, t, 0.5, 0.10, Ease::Soft);
        s.sound(t, "arm.mill.sole", Spot::Of(1, J::Chest, Vec3::ZERO), 0.35, 1.2);
        // (and scrapes with it, once or twice, or not at all; for as long as it takes to be sure that nobody has called)
        let long = s.dice.range(1.9, 2.8);
        for i in 0..s.dice.below(3) { let u = t + 0.7 + 0.45 * i as f32; s.sits_down(1, u, 0.14, 0.17, Ease::Out); s.sits_down(1, u + 0.16, 0.20, 0.10, Ease::Soft); s.sound(u + 0.10, "arm.mill.felt", Spot::Of(1, J::Chest, Vec3::ZERO), 0.25, 1.4); }
        s.falls(1, t + long, 0.6, 0.0, Ease::Soft);
        s.sits_down(1, t + long, 0.6, 0.0, Ease::Soft);
        s.sound(t + long + 0.5, "arm.mill.sole", Spot::Of(1, J::Chest, Vec3::ZERO), 0.3, 1.0);
        s.cue(t, What::Dread(0.4));
        if self.awake() { s.sees(0, t - 0.5, Some(Spot::Of(1, J::Chest, Vec3::ZERO))); s.say(t + 1.4, Voice::Victim, "lifts a foot"); }
        self.serve(s, self.b(30.0));
        // ---- the door goes home with it; and behind, where nobody sees it, it is the shop's again
        let (t, long) = (self.b(30.4), beats(6.8));
        let was = s.now(door, Dof::RY, t);
        goes_home(s, rig, t, long, 2.75);
        const M: usize = 48;
        for i in 0..M {
            let (a, dt) = (t + long * i as f32 / M as f32, long / M as f32);
            if s.now(door, Dof::RY, a) - was > 225.0 { s.consists(1, a, 0); if own { s.shown(o, a, 0.02, true); } break; }
            rides(&*self, s, a, a + dt);
        }
        self.leaves(s, self.b(31.6));
    }
    /// The table stands here for the stroke, and nothing here is wanted of it.
    fn looks_on(&mut self, s: &mut Score) {
        self.t0 = self.q.comes(s, self.rig, self.j);
        let long = if self.j.much > 4.0 { self.j.much.min(100.0) } else { 20.0 };
        s.say(self.b(2.0), Voice::Head, "not here");
        quarter(s, self.rig, self.b(4.0), beats(3.4), 1.0);
        self.car(s, self.b(8.0), 1.6, 0.40);
        { let mut h = self.h; s.by(&mut h, self.b(8.6), 1.8, Spot::At(self.q.there([0.70, 1.18, 0.10])), Ease::Stalk, [0.0; 3]); self.h = h; }
        s.wait(&mut self.h, 1.0);
        goes_home(s, self.rig, self.b(long - 8.4), beats(5.0), 0.5);
        let wrong = goes_wrong(s, self.rig, &self.q, self.j, self.q.temper, &[Gap::new(self.b(1.0), self.b(long - 2.0))], 2);
        bides_between(s, &self.q, self.j, self.q.temper, self.b(0.5), self.b(long - 1.0), Spot::On(self.id("door"), Vec3::new(0.0, 1.3, -STANDS)), Spot::On(self.id("walker"), Vec3::new(0.0, 0.2, 0.0)), [true, true], &wrong);
        self.leaves(s, self.b(long - 1.5));
    }
}

// ------------------------------------------------------------------------------------------------ what is said there

const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    // ---- whoever says what suits one
    l(Head, "from all sides", Any, "Do look at it from all sides. It has them."),
    l(Head, "from all sides", Fond, "Isn't that a back? One could set a table on it."),
    l(Head, "from all sides", Exact, "Built seven years ago. Two owners, and no complaints."),
    l(Head, "from all sides", Sour, "That's what was ordered. I would have advised something in grey."),
    l(Head, "a step", Any, "Take a step, please."),
    l(Head, "a step", Fond, "And now take a step, please. Just the one. For me."),
    l(Head, "a step", Soft, "Take a step, please. You cannot fall far."),
    l(Head, "a step", Exact, "A step, please. Any of them will do."),
    l(Head, "a step, again", Any, "A step, please. Think of the one you used to begin with."),
    l(Head, "a step, again", Soft, "Please. Do not think about it. Think of the door."),
    l(Head, "a step, last", Any, "Take a step, please. The floor is going to, in a moment."),
    l(Head, "a step, last", Exact, "For the third time: a step. After that it is the rollers that take it."),
    l(Head, "helped", Any, "There. That is one way of beginning."),
    l(Head, "helped", Soft, "The floor has asked you. I am sorry."),
    l(Head, "here for you", Any, "Somebody has come to see how it sits."),
    l(Head, "did not come", Any, "They were going to come and look. We shall send them a likeness."),
    l(Head, "and that?", Any, "And that?"),
    l(Head, "and that?", Fond, "And that? Turn round. And that?"),
    l(Head, "and that?", Exact, "And that? One says something, as a rule."),
    l(Head, "and that?", Soft, "And that? You needn't look, if you would rather not."),
    l(Head, "very much you", Any, "That is very much you."),
    l(Head, "very much you", Fond, "That is so very much you. I said so when I saw your face."),
    l(Head, "very much you", Sour, "That is very much you. They are all very much them."),
    l(Head, "very much you", Exact, "Very much you. Fourteen and a half at the neck, as measured."),
    l(Head, "to choose from", Any, "Three to choose from. Two of ours first."),
    l(Head, "to choose from", Fond, "Three to choose from! One so rarely gets to show them."),
    l(Head, "and now yours", Any, "And now the one that has been ordered."),
    l(Head, "and now yours", Fond, "I think that we both know which one it is going to be."),
    l(Head, "off again", Any, "Off again, please. It is wanted in the wings."),
    l(Head, "off again", Soft, "Off again. One gets used to things too quickly, doesn't one?"),
    l(Head, "in the wing", Any, "In there with it. It knows how to stand."),
    l(Head, "in the wing", Exact, "Wing one. Feet together. It will find out by itself."),
    l(Head, "next", Any, "The next lady, please."),
    l(Head, "next", Sour, "Next. And do not touch the glass."),
    l(Head, "next", Fond, "The next one! What have we got for you?"),
    l(Head, "not here", Any, "Not here. Only looking? Do look."),
    l(Head, "not here", Exact, "Nothing for you in this department."),
    l(Owner, "asks her", Any, "Take a step, {name}. Come here to me."),
    l(Owner, "asks her", Any, "Just one, {name}. I'd like to see you walk."),
    // ---- whoever comes with a head of her own, and goes on something else
    l(Victim, "no head on it", Any, "There's no head on it."),
    l(Victim, "no head on it", Talks, "It has a nice way of standing. One might almost think that it was waiting for somebody."),
    l(Victim, "no head on it", Pleads, "Whose is that? Isn't somebody looking for that?"),
    l(Victim, "no head on it", Proud, "I do not see what that has got to do with me."),
    l(Victim, "no head on it", Warns, "That's what they do! They put you on it! Say that you don't fit!"),
    l(Victim, "no head on it", Numb, "So low."),
    l(Victim, "carried", Any, "Where am I going? I was just getting used to the cup."),
    l(Victim, "carried", Pleads, "Not over there. Back, please. Put me back over there, on the chair."),
    l(Victim, "carried", Talks, "Goodness, now I can see the top of my own collar. It wants a wash."),
    l(Victim, "carried", Fights, "Let go of me! That's not the way! I'm sitting over THERE!"),
    l(Victim, "does it", Any, "I'm trying. Which one is it?"),
    l(Victim, "does it", Pleads, "I am telling it to. I am telling all of them to."),
    l(Victim, "does it", Bargains, "If I can walk on it, may I walk home on it?"),
    l(Victim, "does it", Talks, "Left first, I always go left first, only that there are now rather more.. oh, it's going."),
    l(Victim, "does it", Proud, "I have walked to work every day of my life, thank you."),
    l(Victim, "does it", Warns, "Don't lift a foot! If you lift one, it's yours!"),
    l(Victim, "does it", Fights, "I won't take a step. It's taking one. That isn't me!"),
    l(Victim, "will not", Any, "I'd rather stand."),
    l(Victim, "will not", Fights, "I'm not taking a step on that! Never!"),
    l(Victim, "for you", Any, "To you. Yes. Look, it walks."),
    l(Victim, "for you", Proud, "Do not look at my feet."),
    l(Victim, "four of them", Any, "There are four of them. I only thought of two."),
    l(Victim, "four of them", Pleads, "Two of them go when I go, and I never asked them to. Please make them stop."),
    l(Victim, "four of them", Talks, "I think of the one, and they all put themselves forward. Like people who want to be polite."),
    l(Victim, "four of them", Numb, "Four. All right."),
    l(Victim, "not mine", Any, "Those aren't mine. They do what I say, and they aren't mine."),
    l(Victim, "not mine", Bargains, "They're too quick for me. Haven't you got something slower? An older one?"),
    l(Victim, "not mine", Talks, "It has a rhythm of its own. One would have to learn to dance with it."),
    l(Victim, "a step", Any, "Oh. It goes. I go."),
    l(Victim, "a step", Pleads, "It's going! How does one stop it? Please, how does one stop?"),
    l(Victim, "a step", Proud, "There. And now somebody can tell me where to."),
    l(Victim, "a step", Fights, "It's taking me with it! I'm not doing that!"),
    l(Victim, "a step", Numb, "It walks."),
    l(Victim, "my arm", Any, "That's my arm. I can feel it. I can feel it again!"),
    l(Victim, "my arm", Talks, "Hello, you. It's got the scratch on it from the kitchen door. Hello."),
    l(Victim, "my arm", Pleads, "My hand. Thank you. Thank you. Leave me that one. Thank you."),
    l(Victim, "my arm", Proud, "Well. That was the least one could ask."),
    l(Victim, "my arm", Numb, "It's warm. I had forgotten."),
    l(Victim, "both of them", Any, "Both of them. Look. All ten."),
    l(Victim, "both of them", Talks, "I'll never take them off again. I'll sleep in them."),
    l(Victim, "both of them", Bargains, "Then I can work. I can do everything as before. Everything!"),
    l(Victim, "standing on them", Any, "I wanted to.. I can't lift them. I'm standing on them."),
    l(Victim, "standing on them", Pleads, "I only want to put them before my face. Just for a moment. Please."),
    l(Victim, "standing on them", Proud, "I see. So that is what they were wanted for."),
    l(Victim, "standing on them", Talks, "The floor is cold. One forgets that with shoes on. It is really very.. it's so near."),
    l(Victim, "standing on them", Numb, "Oh. Those are the front ones."),
    l(Victim, "standing on them", Fights, "Up! Get up! Hands up! Why don't you.."),
    l(Victim, "and that?", Any, "Who is that behind me in the glass?"),
    l(Victim, "and that?", Pleads, "Could one cover it up? Not me. The glass. Could one cover up the glass?"),
    l(Victim, "and that?", Talks, "One holds one's head quite differently. One has to. It's all neck."),
    l(Victim, "and that?", Proud, "One gets used to a new hat."),
    l(Victim, "and that?", Bargains, "With something round the neck it might do. If one never looked down."),
    l(Victim, "and that?", Fights, "That is not me! That over there is me, on the chair! THAT is me!"),
    l(Victim, "and that?", Warns, "Don't look into it! Whoever comes after me, don't look into the glass!"),
    l(Victim, "and that?", Numb, "Yes. That's right."),
    l(Victim, "not that", Any, "No. Not that one. Please, not that one."),
    l(Victim, "not that", Talks, "It pinches at the neck. No, truly. And I'd never get through a door."),
    l(Victim, "not that", Proud, "I would not be seen in that."),
    l(Victim, "not that", Numb, "It's all the same."),
    l(Victim, "up again", Any, "Must I hang again? I can walk now!"),
    l(Victim, "up again", Numb, "Up again."),
    l(Victim, "off again", Any, "But I had only just learnt it."),
    l(Victim, "off again", Pleads, "And what do I go on then?"),
    l(Victim, "without me", Any, "It stands there quite well without me."),
    l(Victim, "without me", Talks, "It didn't even turn round. Well. With what."),
    l(Victim, "lifts a foot", Any, "It's lifting its foot. That was mine. I always did that when I was waiting."),
    l(Victim, "lifts a foot", Pleads, "It thinks I'm calling. I'm not calling. Tell it that I'm not calling."),
    // ---- whoever is next, or works there
    l(Watcher, "saw that", Any, "She was sitting there a moment ago. She's sitting there still."),
    l(Watcher, "saw that", Warns, "Leave your hands on the table! Hold on to the table!"),
    l(Watcher, "saw that", Talks, "I wonder whether they've got one with proper shoulders."),
    l(Watcher, "saw that", Pleads, "I'm not a good walker. Will you tell them? I've never been a good walker."),
    l(Watcher, "saw that", Bargains, "I'd go on wheels. If it has to be something. I shouldn't mind wheels."),
    l(Watcher, "saw that", Numb, "One of the four in there keeps looking at me. If one can call it that."),
    l(Staff, "in the wings", Any, "They're told to stand still. They do, as long as one looks."),
    l(Staff, "in the wings", Soft, "I say good evening to them when I shut up. All four. One feels foolish, and one does it."),
    l(Staff, "in the wings", Sour, "The third glass went blind in one night. Nobody was in it."),
    l(Staff, "in the wings", Fond, "The tall one always wants to go first."),
    l(Staff, "in the wings", Exact, "Two hundred and eleven this month, and not one sent back by a customer."),
    l(Staff, "in the wings", Keen, "You can push the door as fast as you like, and they don't fall over."),
];
