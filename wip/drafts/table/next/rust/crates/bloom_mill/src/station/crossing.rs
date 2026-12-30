//! The crossing. Somebody very large under a hood bends over the table from behind, as one bends over a game of chess. Under the hood there is no face, only a lamp. It has two hands of bone with
//! fingers like pencils, eleven of them; one never finds out which is the one too many. On the one side of the table stands a lens in a hoop, a yard across, in which her iris stands with all there
//! is in it; on the other a sheet between two poles.
//!
//! What was in a head goes over into something here, eleven memories, one after another: each comes out at the nape on a thread, stands before the sheet as large as a door, and runs on along the
//! wire to a ring of brass as large as a watch, with a lid, eleven notches and nine sockets ([`Deed::Bead`]). For a while she is half here and half there, and both answer when somebody asks what
//! she is called. Whoever says the numbers sits beside it: a head on a stand, with eleven balls on a rod.
//!
//! Nothing touches her face. She is asked to look at the light and to shut one eye, and does.

use super::cradle::{self, beats, fine, kind_of, lies, strand, ware, Table};
use super::cradle_asks::{asks, bides_between, goes_wrong, Gap};
use super::*;
use crate::arm::{Make as Manner, Size, Tool};
use crate::body::Part;
use crate::dice::stir;
use crate::kit::{Id, P3};
use crate::paint::{Ramp, Rgba, Stuff, Weave, HOLE};
use crate::phrases::{made_at, stood};
use crate::rig::{Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, Voice::*, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{PI, TAU};
use Temper::*;

pub const MAKE: Make = Make {
    id: "crossing",
    name: "the crossing",
    sort: Sort::Station,
    room: [6.4, 5.4, 5.2],
    options: &[
        Choice { id: "one", name: "One eye", about: "Eleven beads, one every four beats. From the sixth on it is the other one that answers.", takes: takes::BODY | takes::HEAD },
        Choice { id: "both", name: "Two eyes", about: "The same, and then the other eye as well. After that nobody looks out of that face.", takes: takes::BODY | takes::HEAD },
        Choice { id: "oil", name: "In oil", about: "Into oil, for a needle that points at somebody.", takes: takes::BODY | takes::HEAD },
        Choice { id: "but", name: "But one", about: "The hood keeps a bead back, and the lamp under it burns a little brighter. Nobody is told which day it was.", takes: takes::BODY | takes::HEAD },
        Choice { id: "dark", name: "While she sleeps", about: "Eleven beads and not a question. It costs a grade.", takes: takes::BODY | takes::HEAD },
        Choice { id: "home", name: "Back again", about: "The beads go the other way, into an empty head. At the sixth she knows what she is called.", takes: takes::HEAD | takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [1.6, 10.0, 5.0, 5.0],
};

// ------------------------------------------------------------------------------------------------ where everything is

const SIZE: Size = Size { upper: 1.42, fore: 1.40, heft: 0.115 };
/// From the wrist to where its finger ends meet.
const HAND: f32 = 0.40;
/// Its hips, about which it bends; its shoulders; and the lamp under the hood.
const HIP: P3 = [0.0, 2.25, 1.62];
const SHOULDER: P3 = [0.74, 3.30, 1.02];
const LAMP: P3 = [0.0, 3.72, 0.10];
/// The lens, and the sheet: the middle of each, and how far each is turned to the table, degrees.
pub const LENS: P3 = [1.86, 1.72, -0.42];
const LENS_TURN: f32 = -24.0;
pub const SHEET: P3 = [-2.28, 1.72, 0.10];
const SHEET_TURN: f32 = 20.0;
/// Whoever says the numbers.
const ELEVEN: P3 = [1.30, 1.72, 0.66];
/// The hatch behind, through which an empty head leaves.
pub const HATCH: P3 = [-1.46, 1.00, 2.42];
/// Where the brass waits, on its stand, and what comes to it from elsewhere.
const STAND: P3 = [1.22, 1.06, -0.30];

const CLOTH: Ramp = [0x0C0D10, 0x14161A, 0x1E2126, 0x2A2E34, 0x3A3F46, 0x525861];
const LINEN: Ramp = [0x6E695C, 0x8C8676, 0xABA491, 0xC5BEAB, 0xDAD4C3, 0xECE8DC];
const PENCIL: Ramp = [0x7A5410, 0x9C6E18, 0xBE8A22, 0xD8A432, 0xEABF54, 0xF6DC8C];
const COLOURS: [u32; 11] = [0xF2C14E, 0xE8743B, 0xC8453A, 0x8E3B63, 0x5B4B8A, 0x3E78B2, 0x3FA7A0, 0x5FB65E, 0xB8C95A, 0xE9E1C2, 0xF7F3E8];

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.rust(0.05, 5.0) } else { S::BONE.rust(0.05, 6.0) };
    let brass = if black { S::STEEL.rust(0.03, 4.0) } else { S::BRASS.rust(0.04, 4.0) };
    let iron = S::BLACK_IRON.rust(0.07, 6.0).run(0.3);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    idle::build(k);
    // (the table before every arm: what a hand goes to has to be there when it is the hand's turn)
    cradle::build(k, s);
    k.stand([0.0, 0.0, 0.05], [6.24, 0.018, 5.10], S::PLATE_DARK.rust(0.06, 7.0));
    k.stand([0.0, 0.0, -0.90], [2.40, 0.024, 1.80], Stuff::new(CLOTH, Weave::Cast).polish(0.02).grain(0.7));
    cloak(k, bone, black);
    // ---- its arms, out of its sleeves
    let bend = k.bones.iter().rposition(|b| b.name == "bend").expect("it has been made") as Id;
    let at = k.rest_of(bend).inverse();
    let (l, r) = k.on(bend, |k| {
        let f = |x: f32| -> P3 { at.transform_point3(v(x * SHOULDER[0], SHOULDER[1], SHOULDER[2])).into() };
        (k.long_arm("draws", f(-1.0), [0.0, 0.0, 90.0], SIZE, Manner::Bone, Tool::Bare(HAND)), k.long_arm("lands", f(1.0), [0.0, 0.0, -90.0], SIZE, Manner::Bone, Tool::Bare(HAND)))
    });
    for (a, x) in [(l, -1.0f32), (r, 1.0)] {
        let foot = k.rest_of(k.arms[a].foot).inverse();
        let (tip, way) = home(x);
        k.at_home(a, foot.transform_point3(tip).into(), foot.transform_vector3(way).into());
        sleeve(k, a, black);
    }
    // (five on the one hand, and on the other six; and one of the six is a pencil)
    fingers(k, l, 5, bone);
    fingers(k, r, 6, bone);
    lens(k, brass, iron, black);
    sheet(k, bone, iron);
    eleven(k, bone, brass, s.house);
    // ---- the brass: a ring as large as a watch, on a stand with a cushion
    k.gut(&[(v(STAND[0], 0.0, STAND[2]), 0.085), (v(STAND[0], 0.08, STAND[2]), 0.040), (v(STAND[0] + 0.02, 0.55, STAND[2]), 0.028), (v(STAND[0], 0.98, STAND[2]), 0.050)], 7, bone);
    k.loft(&[([STAND[0], 0.985, STAND[2]], [0.20, 0.20], 2.6), ([STAND[0], 1.005, STAND[2]], [0.23, 0.23], 2.6), ([STAND[0], 1.030, STAND[2]], [0.22, 0.22], 2.6), ([STAND[0], 1.045, STAND[2]], [0.16, 0.16], 2.4)], [0.0, 1.0, 0.0], 12, S::HIDE.dyed(0x4A1420, 0.6));
    k.block([STAND[0], 0.0, STAND[2]], [0.3, 1.1, 0.3]);
    let ring = k.part("brass", STAND, |k| {
        k.lathe([0.0, -0.012, 0.0], [0.0, 1.0, 0.0], &[[0.046, 0.0], [0.050, 0.004], [0.050, 0.018], [0.044, 0.024], [0.034, 0.024], [0.033, 0.012]], 16, brass);
        k.lathe([0.0, -0.010, 0.0], [0.0, 1.0, 0.0], &[[0.034, 0.0], [0.033, 0.003], [0.0, 0.0035]], 14, S::PLATE_DARK);
        // nine sockets round its edge
        for i in 0..9 { let a = i as f32 / 9.0 * TAU + 0.2; k.tube([a.cos() * 0.048, 0.0, a.sin() * 0.048], [a.cos() * 0.056, 0.0, a.sin() * 0.056], 0.0045, 5, S::STEEL); }
        k.tube([-0.012, 0.006, 0.052], [0.012, 0.006, 0.052], 0.0055, 6, S::STEEL);
    });
    k.on(ring, |k| {
        // (an eye, when there is one in it: whoever draws the game paints it as hers is)
        k.part("brass.eye", [0.0, 0.006, 0.0], |k| {
            let c = |x: f32, z: f32| v(x * 0.028, 0.0, z * 0.028);
            fine(k, [c(1.0, 1.0), c(1.0, -1.0), c(-1.0, -1.0), c(-1.0, 1.0)], Vec3::Y, 18, 18, S::GLASS.lit(1.3), |t| paint_iris(t, black));
            k.lathe([0.0, 0.001, 0.0], [0.0, 1.0, 0.0], &[[0.027, 0.0], [0.020, 0.007], [0.010, 0.010], [0.0, 0.011]], 10, S::GLASS);
        });
        k.part("brass.lid", [0.0, 0.012, 0.052], |k| {
            k.moved([0.0, 0.0, -0.052], |k| { k.lathe([0.0, -0.002, 0.0], [0.0, 1.0, 0.0], &[[0.047, 0.0], [0.048, 0.004], [0.036, 0.010], [0.0, 0.012]], 14, brass); k.tube([-0.008, 0.002, -0.050], [0.008, 0.002, -0.050], 0.004, 5, S::STEEL); });
        });
        k.part("brass.light", [0.0, 0.03, 0.0], |k| { k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.004, 0.0], [0.006, 0.004], [0.002, 0.008]], 5, if black { S::LAMP_COLD } else { S::LAMP_AMBER }); k.lamp([0.0, 0.05, 0.0], if black { [0.62, 0.82, 1.0] } else { [1.0, 0.80, 0.52] }, 3.2); });
    });
    // ---- eleven beads, each in the colour of what it felt like; and what one sees when one of them stands before the sheet
    for i in 0..11 {
        k.part(&format!("bead{i}"), [-2.0 + 0.05 * i as f32, 0.4, 1.6], |k| {
            k.lathe([0.0, -0.026, 0.0], [0.0, 1.0, 0.0], &[[0.006, 0.0], [0.020, 0.008], [0.027, 0.026], [0.020, 0.044], [0.006, 0.052]], 9, S::LAMP_AMBER.dyed(COLOURS[i], 0.85).lit(1.2));
            k.tube([0.0, -0.032, 0.0], [0.0, 0.032, 0.0], 0.0035, 4, S::STEEL);
        });
    }
    // ---- the wire it all runs along: from her nape past the sheet, up under the hood, and down to the table
    let nod = k.bone("nape", [-1.02, 1.42, -0.90]);
    k.on(nod, |k| { k.lathe([0.0, 0.0, 0.0], [-1.0, 0.2, 0.0], &[[0.014, 0.0], [0.020, 0.006], [0.010, 0.016], [0.006, 0.030]], 7, brass); });
    let down = k.bone("lands.at", [-0.17, 1.02, -0.90]);
    for (n, a, b) in [("wire0", (nod, [0.0; 3]), (0, WIRE[0])), ("wire1", (0, WIRE[0]), (0, WIRE[1])), ("wire2", (0, WIRE[1]), (down, [0.0; 3]))] { k.cable(n, a, b, 1.6, 0.0036, S::STEEL); }
    for p in WIRE { k.lathe([p[0], p[1], p[2] + 0.012], [0.0, 0.0, -1.0], &[[0.010, 0.0], [0.030, 0.004], [0.024, 0.012], [0.030, 0.020], [0.010, 0.024]], 9, brass); }
    k.gut(&[(v(SHEET[0] + 0.56, 2.72, -0.10), 0.012), (v(WIRE[0][0], 2.70, -0.24), 0.011), (v(WIRE[0][0], WIRE[0][1], WIRE[0][2] + 0.02), 0.010)], 5, S::STEEL);
    // ---- a likeness on a stick, to be carried round somebody; a can of oil; a tag for whoever is empty
    k.part("likeness", [1.60, 1.34, 0.92], |k| {
        let c = |x: f32, y: f32| v(x * 0.115, 0.02 + y * 0.15, -0.012);
        k.loft(&[([0.0, 0.02, 0.0], [0.25, 0.32], 2.0), ([0.0, 0.02, 0.012], [0.25, 0.32], 2.0)], [0.0, 0.0, 1.0], 14, brass);
        fine(k, [c(1.0, 1.0), c(1.0, -1.0), c(-1.0, -1.0), c(-1.0, 1.0)], Vec3::NEG_Z, 24, 32, S::SHELL, cameo);
        k.tube([0.0, -0.14, 0.0], [0.0, -0.44, 0.0], 0.010, 6, bone);
        k.socket("likeness", [0.0, 0.02, -0.014], [0.0, 0.0, -1.0]);
    });
    k.gut(&[(v(1.60, 0.0, 0.92), 0.050), (v(1.60, 0.06, 0.92), 0.020), (v(1.60, 0.86, 0.92), 0.018), (v(1.60, 0.96, 0.92), 0.026)], 6, bone);
    k.part("can", [STAND[0] + 0.02, 1.02, STAND[2] + 0.34], |k| {
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.042, 0.0], [0.050, 0.008], [0.030, 0.070], [0.012, 0.090], [0.012, 0.110]], 9, S::COPPER_PIPE);
        k.gut(&[(v(0.0, 0.105, 0.0), 0.009), (v(-0.020, 0.150, 0.0), 0.007), (v(-0.080, 0.165, 0.0), 0.005), (v(-0.115, 0.145, 0.0), 0.003)], 5, S::COPPER);
        k.tube([0.060, 0.030, -0.045], [0.060, 0.030, 0.045], 0.008, 6, iron);
        for z in [-0.040f32, 0.040] { k.beam([0.040, 0.020, z * 0.6], [0.060, 0.030, z], 0.008, 0.006, iron); }
    });
    k.gut(&[(v(STAND[0] + 0.02, 0.0, STAND[2] + 0.34), 0.060), (v(STAND[0] + 0.02, 0.07, STAND[2] + 0.34), 0.026), (v(STAND[0] + 0.02, 0.98, STAND[2] + 0.34), 0.030), (v(STAND[0] + 0.02, 1.01, STAND[2] + 0.34), 0.060)], 7, bone);
    k.part("tag", [-1.2, 0.5, 1.8], |k| {
        k.cube([0.0, -0.050, 0.0], [0.070, 0.048, 0.004], S::STEEL).draw(crate::kit::F::Sides, |t, _| { t.write(1, 1, "1", 1, [30, 26, 24, 255]); });
        k.gut(&[(v(0.0, -0.028, 0.0), 0.0022), (v(0.012, -0.010, 0.0), 0.0022), (v(0.0, 0.004, 0.0), 0.0022), (v(-0.012, -0.010, 0.0), 0.0022), (v(0.0, -0.028, 0.0), 0.0022)], 4, S::STEEL);
    });
    // ---- the hatch behind, for whoever has nobody in it any more
    let (w, h) = (0.52f32, 0.56f32);
    for (x, y, a, b) in [(-1.0f32, 0.0f32, 0.05f32, h + 0.10), (1.0, 0.0, 0.05, h + 0.10), (0.0, 1.0, w + 0.10, 0.05), (0.0, -1.0, w + 0.10, 0.05)] { k.cube([HATCH[0] + x * (w * 0.5 + 0.025), HATCH[1] + y * (h * 0.5 + 0.025), HATCH[2] + 0.05], [a, b, 0.10], iron); }
    k.cube([HATCH[0], HATCH[1], HATCH[2] + 0.10], [w, h, 0.02], S::PLATE_DARK);
    k.part("hatch", [HATCH[0] - w * 0.5, HATCH[1], HATCH[2] + 0.01], |k| { k.cube([w * 0.5, 0.0, 0.0], [w - 0.02, h - 0.02, 0.018], if black { S::PLATE_DARK } else { S::ENAMEL.rust(0.10, 6.0) }); k.lathe([w * 0.86, 0.0, -0.010], [0.0, 0.0, -1.0], &[[0.012, 0.0], [0.012, 0.02], [0.024, 0.028], [0.022, 0.042], [0.0, 0.046]], 8, brass); });
    k.socket("out.2", HATCH, [0.0, 0.0, 1.0]);
    // ---- nine leads from under the cup to the brass, three by three: they are there from when they have been plugged over
    let cup = k.bones.iter().rposition(|b| b.name == "cradle.nod").expect("it has been made") as Id;
    let from = k.rest_of(cup).inverse().transform_point3(v(-0.66, 1.06, -0.90));
    for i in 0..3 {
        let a = (i as f32 - 1.0) * 1.2;
        strand(k, &format!("over{i}"), (cup, from + v(0.0, 0.0, 0.03 * (i as f32 - 1.0)), v(0.6, -0.2, 0.3 * (i as f32 - 1.0))), (ring, v(a.sin() * 0.055, 0.0, -a.cos() * 0.055), v(a.sin(), 0.35, -a.cos())), 0.78 + 0.05 * i as f32, 5, 0.0085, std::array::from_fn(|j| cradle::lead(i * 3 + j)), 90 + i as u64);
    }
}
/// The wire goes over these: before the sheet, and under the hood.
const WIRE: [P3; 2] = [[-2.06, 2.42, -0.36], [-0.34, 2.62, -0.52]];

/// A mantle that stands of itself, a stoop, and a hood, and nothing in it but a lamp.
fn cloak(k: &mut Bench, bone: Stuff, black: bool) {
    let m = Stuff::new(CLOTH, Weave::Cast).run(0.25).polish(0.10).grain(0.6).edge(0.6);
    let folds = |c: Vec3, a: f32, b: f32, much: f32, up: Vec3, seed: u64| -> Vec<Vec3> {
        // (ring by ring, across `up`; the folds go down all of it)
        let x = Vec3::X;
        let z = x.cross(up).normalize_or(Vec3::Z);
        (0..22).map(|i| { let t = i as f32 / 22.0 * TAU; let f = 1.0 + much * if i % 2 == 0 { 1.0 } else { -1.0 } + much * 0.8 * stir(i as f32 * 0.7, seed); c + x * t.cos() * a * f + z * t.sin() * b * f }).collect()
    };
    let up = Vec3::Y;
    // ---- to the floor behind the table
    k.skin(&[folds(Vec3::new(0.0, 0.015, 1.62), 1.50, 0.72, 0.085, up, 3), folds(Vec3::new(0.0, 0.50, 1.62), 1.36, 0.66, 0.075, up, 3), folds(Vec3::new(0.0, 1.30, 1.64), 1.10, 0.56, 0.060, up, 4), folds(Vec3::new(0.0, 2.05, 1.66), 0.92, 0.50, 0.045, up, 5), folds(Vec3::new(0.0, 2.45, 1.62), 0.86, 0.48, 0.035, up, 5)], [false, false], m);
    k.block([0.0, 0.0, 1.62], [2.6, 2.4, 1.3]);
    // (two feet, or the ends of two poles: one does not find out)
    for x in [-0.42f32, 0.30] { k.loft(&[([x, 0.016, 0.86], [0.16, 0.30], 2.6), ([x, 0.07, 0.90], [0.15, 0.26], 2.4), ([x, 0.10, 0.96], [0.11, 0.16], 2.2)], [0.0, 1.0, 0.0], 9, S::BLACK_IRON.rust(0.05, 5.0)); }
    let bend = k.bone("bend", HIP);
    let hip = Vec3::from(HIP);
    k.on(bend, |k| k.moved((-hip).into(), |k| {
        // ---- the back, bent over; the shoulders
        let way = |a: f32| { let (s, c) = a.to_radians().sin_cos(); Vec3::new(0.0, c, -s) };
        k.skin(&[folds(Vec3::new(0.0, 2.30, 1.64), 0.90, 0.50, 0.035, up, 5), folds(Vec3::new(0.0, 2.85, 1.52), 0.98, 0.50, 0.030, way(18.0), 6), folds(Vec3::new(0.0, 3.28, 1.26), 1.00, 0.44, 0.022, way(34.0), 6), folds(Vec3::new(0.0, 3.58, 1.00), 0.78, 0.40, 0.020, way(46.0), 7), folds(Vec3::new(0.0, 3.76, 0.80), 0.50, 0.40, 0.020, way(56.0), 7)], [false, false], m);
        // ---- the hood
        let hood: Vec<Vec<Vec3>> = [(3.66f32, 0.92f32, 0.44f32, 0.42f32, 40.0f32), (3.98, 0.74, 0.50, 0.50, 58.0), (4.16, 0.44, 0.53, 0.54, 84.0), (4.10, 0.12, 0.52, 0.54, 112.0), (3.92, -0.08, 0.49, 0.50, 128.0)].into_iter().map(|(y, z, a, b, d)| folds(Vec3::new(0.0, y, z), a, b, 0.012, way(d), 8)).collect();
        k.skin(&hood, [true, false], m);
        // (its lining, which one sees from below: as black as can be)
        let at = k.faces.len();
        let inner: Vec<Vec<Vec3>> = hood.iter().map(|r| { let c = r.iter().sum::<Vec3>() / r.len() as f32; r.iter().map(|p| c + (*p - c) * 0.94).collect() }).collect();
        k.skin(&inner, [false, false], S::PLATE_DARK.rust(0.0, 1.0).run(0.0));
        if !k.dry { for f in &mut k.faces[at..] { f.n = -f.n; } }
        // a hem of bone round the opening, as if it were a mouth
        let rim: Vec<P3> = (0..=22).map(|i| hood[4][i % 22].into()).collect();
        k.pipe(&rim, 0.022, 6, bone);
        // ---- what is under it
        let lamp = k.bone("lamp", LAMP);
        k.on(lamp, |k| {
            k.tube([0.0, 0.10, 0.04], [0.0, 0.34, 0.12], 0.010, 5, S::HOSE);
            k.lathe([0.0, 0.10, 0.02], [0.0, -1.0, 0.0], &[[0.022, 0.0], [0.040, 0.020], [0.040, 0.050], [0.030, 0.060]], 9, S::BLACK_IRON.rust(0.03, 4.0));
            k.lathe([0.0, 0.040, 0.02], [0.0, -1.0, 0.0], &[[0.026, 0.0], [0.050, 0.030], [0.058, 0.066], [0.046, 0.104], [0.016, 0.124]], 11, if black { S::LAMP_COLD } else { S::LAMP_AMBER.dyed(0xFFE8C0, 0.8).lit(1.5) });
            k.lamp([0.0, -0.12, 0.0], if black { [0.62, 0.82, 1.0] } else { [1.0, 0.78, 0.48] }, 4.4);
        });
    }));
}
/// A wide sleeve, from the shoulder to beyond the elbow.
fn sleeve(k: &mut Bench, arm: usize, _black: bool) {
    let m = Stuff::new(CLOTH, Weave::Cast).run(0.25).polish(0.10).grain(0.6).edge(0.6);
    let (upper, fore, h) = (k.arms[arm].upper, k.arms[arm].fore, SIZE.heft);
    let ring = |y: f32, r: f32, f: f32| -> Vec<Vec3> { (0..12).map(|i| { let a = i as f32 / 12.0 * TAU; let q = r * (1.0 + f * if i % 2 == 0 { 1.0 } else { -1.0 }); Vec3::new(a.cos() * q, y, a.sin() * q) }).collect() };
    k.on(upper, |k| { k.skin(&[ring(-0.02, h * 1.9, 0.02), ring(0.30, h * 1.75, 0.03), ring(0.80, h * 1.7, 0.05), ring(1.20, h * 1.9, 0.06), ring(1.45, h * 2.0, 0.07)], [false, false], m); });
    k.on(fore, |k| { k.skin(&[ring(-0.10, h * 1.95, 0.05), ring(0.20, h * 2.0, 0.07), ring(0.52, h * 2.3, 0.09), ring(0.78, h * 2.7, 0.12)], [false, false], m); });
}
/// A small palm, and fingers as long and thin as pencils: two joints each. They meet at the end of the tool.
fn fingers(k: &mut Bench, arm: usize, n: usize, bone: Stuff) {
    let (tool, name) = (k.arms[arm].tool, k.arms[arm].name.clone());
    let palm = 0.12f32;
    k.on(tool, |k| { k.loft(&[([0.0, 0.02, 0.0], [0.070, 0.070], 2.2), ([0.0, -0.05, 0.0], [0.105, 0.070], 2.4), ([0.0, -palm, 0.0], [0.130, 0.080], 2.8)], [0.0, -1.0, 0.0], 8, bone); });
    let mut made = vec![];
    for i in 0..n {
        // (all but the last stand in a row; the last is across from them)
        let thumb = i + 1 == n;
        let m = (n - 1) as f32;
        let x = if thumb { 0.0 } else { (i as f32 - (m - 1.0) * 0.5) * 0.032 };
        let odd = name == "lands" && i == 2;
        let (a, b) = (HAND * 0.40, HAND * 0.40);
        let side = if thumb { 180.0 } else { 0.0 };
        let root = k.on(tool, |k| k.bone_r(&format!("{name}.f{i}"), [x, -palm + 0.004, if thumb { 0.030 } else { -0.030 }], [0.0, side + if thumb { 0.0 } else { -x * 160.0 }, 0.0]));
        let six = |k: &mut Bench, p: Vec3, q: Vec3, r: f32, m: Stuff| { k.tube(p.into(), q.into(), r, 6, m); };
        let far = k.on(root, |k| {
            k.tube([-0.011, 0.0, 0.0], [0.011, 0.0, 0.0], 0.0125, 6, S::STEEL);
            six(k, Vec3::ZERO, Vec3::new(0.0, -a, -a * 0.36), 0.0088, bone);
            k.bone(&format!("{name}.f{i}a"), [0.0, -a, -a * 0.36])
        });
        k.on(far, |k| {
            k.tube([-0.010, 0.0, 0.0], [0.010, 0.0, 0.0], 0.0115, 6, S::STEEL);
            let tip = Vec3::new(0.0, -b, b * 0.52);
            let m = if odd { Stuff::new(PENCIL, Weave::Enamel).run(0.0).polish(0.4) } else { bone };
            six(k, Vec3::ZERO, tip * 0.86, 0.0082, m);
            // a point, and lead in it; and the one that really is a pencil has been bitten at its other end
            k.cone((tip * 0.86).into(), (tip * 0.985).into(), 0.0082, 0.0024, 6, if odd { S::SHELL } else { bone });
            k.cone((tip * 0.97).into(), (tip * 1.03).into(), 0.0030, 0.0004, 5, S::PLATE_DARK);
            if odd { for y in [0.05f32, 0.09, 0.12] { k.cube((tip * y + Vec3::Z * 0.006).into(), [0.011, 0.004, 0.005], S::SHELL); } }
        });
        made.push((root, if thumb { 26.0 } else { 30.0 }, 0.0));
        made.push((far, 18.0, 0.0));
    }
    k.arms[arm].fingers = made;
}
/// The lens in its hoop; and the iris that is to be seen in it.
fn lens(k: &mut Bench, brass: Stuff, iron: Stuff, black: bool) {
    let r = 0.455f32;
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    k.gut(&[(v(LENS[0], 0.0, LENS[2] + 0.10), 0.20), (v(LENS[0], 0.05, LENS[2] + 0.10), 0.08), (v(LENS[0] + 0.03, 0.50, LENS[2] + 0.12), 0.034), (v(LENS[0], 1.06, LENS[2] + 0.06), 0.040), (v(LENS[0], 1.22, LENS[2] + 0.02), 0.030)], 7, iron);
    k.block([LENS[0], 0.0, LENS[2]], [0.95, 2.2, 0.35]);
    let hoop = k.bone_r("lens", LENS, [0.0, LENS_TURN, 0.0]);
    k.on(hoop, |k| {
        let ring = |r: f32, z: f32| -> Vec<P3> { (0..=24).map(|i| { let a = i as f32 / 24.0 * TAU; [a.cos() * r, a.sin() * r, z] }).collect() };
        k.pipe(&ring(r + 0.022, 0.0), 0.030, 8, brass);
        k.pipe(&ring(r - 0.004, -0.024), 0.010, 6, S::STEEL);
        for i in 0..8 { let a = i as f32 / 8.0 * TAU + 0.2; k.bolt([a.cos() * (r + 0.022), a.sin() * (r + 0.022), -0.030], [0.0, 0.0, -1.0], 0.010, S::STEEL); }
        k.tube([0.0, -r - 0.10, 0.0], [0.0, -r - 0.02, 0.0], 0.026, 8, brass);
        // the glass: it bulges
        k.lathe([0.0, 0.0, 0.010], [0.0, 0.0, 1.0], &[[r, 0.0], [r * 0.8, 0.030], [r * 0.45, 0.052], [0.0, 0.060]], 20, S::GLASS);
        k.socket("lens", [0.0, 0.0, -0.030], [0.0, 0.0, -1.0]);
        k.part("iris", [0.0, 0.0, -0.012], |k| {
            let c = |x: f32, y: f32| v(x * r * 0.97, y * r * 0.97, 0.0);
            fine(k, [c(1.0, 1.0), c(1.0, -1.0), c(-1.0, -1.0), c(-1.0, 1.0)], Vec3::NEG_Z, 72, 72, S::GLASS.lit(1.4), |t| paint_iris(t, black));
        });
        k.part("pupil", [0.0, 0.0, -0.018], |k| { k.lathe([0.0, 0.0, 0.002], [0.0, 0.0, -1.0], &[[0.150, 0.0], [0.148, 0.002], [0.0, 0.0025]], 20, S::PLATE_DARK.rust(0.0, 1.0)); k.cube([0.052, 0.058, -0.0035], [0.040, 0.050, 0.002], S::LAMP_COLD.dyed(0xF4F0E4, 0.9)); });
        // two lids of brass, like those of an old camera
        for (n, y) in [("lid.up", 1.0f32), ("lid.down", -1.0)] {
            k.part(n, [0.0, 0.0, -0.040], |k| {
                let arc: Vec<[f32; 2]> = (0..=12).map(|i| { let a = PI * i as f32 / 12.0; [a.cos() * (r + 0.006), a.sin() * (r + 0.006) * y] }).collect();
                let arc = if y > 0.0 { arc } else { arc.into_iter().rev().collect() };
                k.within(Affine3A::from_rotation_x(-PI * 0.5), |k| { let ring: Vec<[f32; 2]> = arc.iter().map(|p| [p[0], -p[1]]).collect(); k.plate([0.0, 0.0, 0.0], &ring, 0.006, brass); });
            });
        }
    });
}
/// An iris, large enough to walk into: rays, a ring, flecks. (Whoever knows whose it is paints hers over it: socket `lens`.)
fn paint_iris(t: &mut crate::paint::Tile, black: bool) {
    let (w, c) = (t.w as f32, (t.w as f32 - 1.0) * 0.5);
    for y in 0..t.h { for x in 0..t.w {
        let (dx, dy) = (x as f32 - c, y as f32 - c);
        let r = dx.hypot(dy) / (w * 0.5);
        if r > 1.0 { t.put(x, y, HOLE); continue; }
        let a = dy.atan2(dx);
        let ray = 0.5 + 0.5 * (a * 23.0 + stir(r * 6.0, 5) * 2.0).sin() * (0.6 + 0.4 * (a * 7.0).cos());
        let k = (0.35 + 0.65 * ray) * (1.0 - ((r - 0.62) / 0.55).powi(2)).max(0.15);
        let (lo, hi) = if black { ([22.0, 34.0, 52.0], [150.0, 190.0, 224.0]) } else { ([24.0, 40.0, 60.0], [128.0, 170.0, 214.0]) };
        let mut q = [0u8; 4];
        for i in 0..3 { q[i] = (lo[i] + (hi[i] - lo[i]) * k) as u8; }
        if r > 0.90 { q = [14, 20, 30, 255]; }
        if r > 0.36 && r < 0.46 { q = [196, 150, 82, 255]; }
        if (x * 13 + y * 29) % 97 == 0 && r > 0.45 && r < 0.88 { q = [206, 160, 92, 255]; }
        q[3] = 232;
        t.put(x, y, q);
    } }
}
/// A face in profile, black on white, as they were cut out of paper at fairs: whoever signed. (Whoever knows who it was paints them over it: socket `likeness`.)
fn cameo(t: &mut crate::paint::Tile) {
    let (paper, ink): (Rgba, Rgba) = ([222, 214, 196, 255], [30, 26, 26, 255]);
    let (cx, cy) = ((t.w - 1) as f32 * 0.5, (t.h - 1) as f32 * 0.5);
    for y in 0..t.h { for x in 0..t.w {
        let (u, w) = ((x as f32 - cx) / cx, (y as f32 - cy) / cy);
        if u * u + w * w > 1.0 { t.put(x, y, HOLE); continue; }
        // the brow, the nose, the chin; the hair behind; the shoulders
        let front = match w { w if w < -0.62 => 9.0, w if w < -0.30 => -0.20 - (w + 0.62) * 0.4, w if w < 0.0 => -0.33 - (w + 0.30) * 0.75, w if w < 0.06 => -0.42, w if w < 0.34 => -0.30 + (w - 0.06) * 0.15, w if w < 0.46 => -0.10, _ => -0.10 - (w - 0.46) * 1.4 };
        let back = if w < 0.30 { 0.42 - ((w + 0.16) * 1.5).powi(2) * 0.42 } else { 0.16 + (w - 0.30) * 1.1 };
        t.put(x, y, if u > front && u < back { ink } else { paper });
    } }
}
/// A sheet between two poles, and a few of the things that are to be seen on it.
fn sheet(k: &mut Bench, bone: Stuff, iron: Stuff) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let m = Stuff::new(LINEN, Weave::Cast).run(0.35).polish(0.02).grain(0.5).edge(0.2);
    let q = k.bone_r("sheet", SHEET, [0.0, SHEET_TURN, 0.0]);
    k.on(q, |k| {
        for x in [-0.60f32, 0.60] {
            k.gut(&[(v(x, -SHEET[1] + 0.0, 0.0), 0.060), (v(x, -SHEET[1] + 0.07, 0.0), 0.026), (v(x * 1.01, -0.6, 0.0), 0.022), (v(x, 0.55, 0.0), 0.024), (v(x, 1.02, 0.0), 0.034)], 7, bone);
            k.lathe([x, 1.02, 0.0], [0.0, 1.0, 0.0], &[[0.026, 0.0], [0.034, 0.02], [0.020, 0.05], [0.0, 0.06]], 8, S::BRASS.rust(0.04, 4.0));
            for y in [-0.88f32, -0.30, 0.30, 0.88] { k.tube([x * 0.955, y, 0.0], [x, y, 0.0], 0.008, 5, iron); }
        }
        k.tube([-0.60, 0.96, 0.0], [0.60, 0.96, 0.0], 0.014, 6, iron);
        // (it hangs a little, between its rings)
        let n = 9;
        let top: Vec<Vec3> = (0..=n).map(|i| { let u = i as f32 / n as f32 * 2.0 - 1.0; v(-u * 0.565, 0.90 - 0.03 * (1.0 - u * u), 0.012 * (u * 7.0).sin()) }).collect();
        for w in top.windows(2) { let f = |p: Vec3| v(p.x, -0.92 + 0.02 * (p.x * 9.0).cos(), p.z * 1.6 + 0.02); k.quad([w[0], f(w[0]), f(w[1]), w[1]], None, m); }
        k.socket("sheet", [0.0, 0.0, -0.03], [0.0, 0.0, -1.0]);
        // ---- what stands on it: a door ajar, a window with a boat, a stair, a table laid, and somebody. One of them at a time. (Whoever knows which day it was paints that.)
        for i in 0..5 {
            k.part(&format!("day{i}"), [0.0, 0.0, -0.030], |k| {
                let c = |x: f32, y: f32| v(x * 0.50, y * 0.84, 0.0);
                fine(k, [c(1.0, 1.0), c(1.0, -1.0), c(-1.0, -1.0), c(-1.0, 1.0)], Vec3::NEG_Z, 64, 108, S::SCREEN_AMBER.lit(0.9), |t| day(t, i));
            });
        }
    });
    k.block([SHEET[0], 0.0, SHEET[2]], [1.3, 2.7, 0.5]);
}
/// Somebody grown, in a long coat and a hat, so tall altogether: whether that spot is on them, `r` to the side of where they stand and `q` over it, both as parts of their height.
fn in_a_coat(r: f32, q: f32) -> bool {
    let r = r.abs();
    match q {
        q if !(0.0..1.0).contains(&q) => false,
        q if q > 0.935 => r < 0.048,
        q if q > 0.912 => r < 0.088,
        q if q > 0.835 => (r / 0.040).powi(2) + ((q - 0.885) / 0.055).powi(2) < 1.0 || q < 0.850 && r < 0.030,
        // (the collar, the shoulders, the waist, and down to the hem)
        q if q > 0.780 => r < 0.040 + (0.835 - q) * 1.60,
        q if q > 0.560 => r < 0.128 - (0.780 - q) * 0.14,
        q if q > 0.170 => r < 0.097 + (0.560 - q) * 0.14,
        _ => (r - 0.050).abs() < 0.027,
    }
}
/// One of the days, as a lantern throws it: light on dark, soft at its edges.
fn day(t: &mut crate::paint::Tile, which: usize) {
    let (w, h) = (t.w, t.h);
    let tone = |k: f32, a: u8| -> Rgba { let k = k.clamp(0.0, 1.0); [(60.0 + 190.0 * k) as u8, (40.0 + 170.0 * k) as u8, (26.0 + 120.0 * k) as u8, a] };
    for y in 0..h { for x in 0..w {
        let (u, v) = (x as f32 / (w - 1) as f32 * 2.0 - 1.0, y as f32 / (h - 1) as f32 * 2.0 - 1.0);
        let edge = (1.0 - u.abs().powi(6)) * (1.0 - v.abs().powi(8));
        if edge < 0.35 { t.put(x, y, HOLE); continue; }
        // (the same in metres on the sheet, up: somebody has to be as broad as they are)
        let (a, b) = (u * 0.50, -v * 0.84);
        let there = |x0: f32, foot: f32, tall: f32| in_a_coat((a - x0) / tall, (b - foot) / tall);
        let k = match which {
            // a door that stands open, light behind it, and somebody in it who fills it nearly to the lintel
            0 => {
                let door = u > -0.60 && u < 0.52 && v > -0.78 && v < 0.86;
                let lit = door && u > -0.26 - 0.05 * v;
                let knob = (u + 0.33).powi(2) + ((v - 0.12) * 1.7).powi(2) < 0.0016;
                if there(0.065, -0.72, 1.22) { 0.08 } else if lit { 0.95 } else if knob { 0.80 } else if door { 0.38 } else { 0.22 }
            }
            // a window, water, a boat
            1 => {
                let frame = u.abs() < 0.04 || (v + 0.25).abs() < 0.02 || u.abs() > 0.72 || v.abs() > 0.72;
                let sea = v > 0.10;
                let boat = (v - 0.20).abs() < 0.05 && (u + 0.25).abs() < 0.22 || (u + 0.22).abs() < 0.02 && v > -0.25 && v < 0.2 || u > -0.20 && u < -0.20 + (v + 0.22) * 0.5 && v > -0.22 && v < 0.12;
                if frame { 0.12 } else if boat { 0.18 } else if sea { 0.55 + 0.25 * ((v * 60.0 + u * 7.0).sin() > 0.4) as u8 as f32 } else { 0.92 }
            }
            // a stair, a rail beside it, and somebody at the top who has their coat on already
            2 => {
                let step = ((v + 1.0) * 7.0).floor() / 7.0 - 1.0;
                let on = u > -0.75 + 0.25 * (1.0 - v) && v > -0.28;
                let rail = (u + 0.80 - 0.25 * (1.0 - v)).abs() < 0.035 && v > -0.62;
                if there(0.10, 0.235, 0.50) { 0.95 } else if rail { 0.62 } else if on { 0.30 + 0.38 * ((v - step) < 0.035) as u8 as f32 } else { 0.16 }
            }
            // a table laid for four, and a wide shade over it on its cord
            3 => {
                let cord = u.abs() < 0.018 && v < -0.66;
                let shade = v > -0.70 && v < -0.50 && u.abs() < 0.16 + (v + 0.70) * 1.70;
                let cone = v > -0.50 && v < 0.29 && u.abs() < 0.52 + (v + 0.50) * 0.42;
                let top = (v - 0.32).abs() < 0.035 && u.abs() < 0.86;
                let legs = v > 0.32 && v < 0.86 && (u.abs() - 0.70).abs() < 0.03;
                let cups = [-0.60f32, -0.22, 0.20, 0.58].iter().any(|c| (u - c).abs() < 0.055 && v > 0.21 && v < 0.29);
                let backs = [-0.42f32, 0.40].iter().any(|c| (u - c).abs() < 0.12 && v > 0.02 && v < 0.20 && ((u - c).abs() > 0.085 || v < 0.06));
                if shade { 1.0 } else if cups { 0.92 } else if top { 0.80 } else if legs || cord || backs { 0.10 } else if cone { 0.46 } else { 0.20 }
            }
            // the scales with their dial, and whoever stands beside them with their hat on; one sees nothing of the face but the eyes
            _ => {
                let round = ((a + 0.27).powi(2) + (b - 0.36).powi(2)).sqrt();
                let hand = round < 0.115 && ((a + 0.27) * 0.55 + (b - 0.36) * 0.83).abs() < 0.012 && a > -0.30;
                let post = (a + 0.27).abs() < 0.022 && b > -0.72 && b < 0.26;
                let plate = b > -0.74 && b < -0.69 && a > -0.47 && a < -0.02;
                let who = there(0.155, -0.74, 1.40);
                let eye = who && (b - 0.497).abs() < 0.013 && ((a - 0.155).abs() - 0.024).abs() < 0.013;
                if eye { 1.0 } else if who { 0.08 } else if hand { 0.10 } else if round < 0.125 { 0.98 } else if round < 0.145 || post || plate { 0.14 } else { 0.72 - 0.30 * v.abs() }
            }
        };
        t.put(x, y, tone(k, (150.0 + 90.0 * edge) as u8));
    } }
}
/// Whoever says the numbers: a head on a stand, and eleven balls on a rod before it.
fn eleven(k: &mut Bench, bone: Stuff, brass: Stuff, house: u8) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    k.gut(&[(v(ELEVEN[0], 0.0, ELEVEN[2]), 0.16), (v(ELEVEN[0], 0.06, ELEVEN[2]), 0.060), (v(ELEVEN[0] + 0.02, 0.70, ELEVEN[2]), 0.036), (v(ELEVEN[0], 1.30, ELEVEN[2]), 0.044), (v(ELEVEN[0], ELEVEN[1] - 0.17, ELEVEN[2]), 0.052)], 8, bone);
    k.block([ELEVEN[0], 0.0, ELEVEN[2]], [0.45, 2.1, 0.45]);
    let q = k.bone_r("teller", ELEVEN, [0.0, 34.0, 0.0]);
    k.on(q, |k| { throat::made(k, 0, [0.0; 3], house, false, [false, false]); });
    // ---- the rod: what has gone over is at the one end, what has not at the other
    let (a, b) = (v(ELEVEN[0] - 0.42, 1.36, ELEVEN[2] - 0.24), v(ELEVEN[0] + 0.42, 1.36, ELEVEN[2] - 0.24));
    k.tube((a - Vec3::X * 0.03).into(), (b + Vec3::X * 0.03).into(), 0.0075, 6, S::STEEL);
    for p in [a, b] { k.gut(&[(p, 0.016), (p.lerp(v(ELEVEN[0], 1.24, ELEVEN[2] - 0.04), 0.6), 0.014), (v(ELEVEN[0], 1.22, ELEVEN[2] - 0.02), 0.020)], 5, brass); }
    for i in 0..11 { k.part(&format!("ball{i}"), [b.x - 0.030 - 0.0365 * i as f32, 1.36, b.z], |k| { k.lathe([-0.0165, 0.0, 0.0], [1.0, 0.0, 0.0], &[[0.012, 0.0], [0.030, 0.008], [0.033, 0.0165], [0.030, 0.025], [0.012, 0.033]], 9, if i == 5 { S::ENAMEL_RED.rust(0.02, 3.0) } else { S::BONE.rust(0.02, 3.0) }); }); }
}
/// So far a ball goes along the rod when it is counted.
const COUNTED: f32 = -0.377;

/// How a hand hangs that has nothing to do: over the edge of the table, the fingers a little apart, as a player's do.
fn home(x: f32) -> (Vec3, Vec3) {
    let way = Vec3::new(-x * 0.30, -0.86, -0.36).normalize();
    (Vec3::new(x * 0.62, 1.72, 0.30), way)
}

// ------------------------------------------------------------------------------------------------ what it does by itself

const REHEARSAL: f32 = beats(32.0);

fn hidden(rig: &Rig) -> impl Iterator<Item = Id> + '_ {
    (0..11).map(|i| format!("bead{i}")).chain((0..5).map(|i| format!("day{i}"))).chain(["nape", "lands.at", "tag", "iris", "pupil", "brass.eye", "brass.light"].into_iter().map(String::from)).chain((0..3).flat_map(|i| (0..5).map(move |l| format!("over{i}.{l}")))).chain((0..3).flat_map(|i| (0..8).map(move |l| format!("wire{i}.{l}")))).filter_map(|n| rig.has(&n))
}
fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, [[-1.6, 1.0, -2.2], [1.6, 2.4, 0.2]]);
    throat::alive(rig, p, n, 0);
    cradle::habit(rig, p, n);
    let (c, sd) = (n.clock, n.seed as u64);
    let free = idle(n);
    let b = |x: &str| rig.bone(x);
    for h in hidden(rig) { p.grow[h as usize] = Vec3::splat(GONE); }
    let breath = (c * 0.55).sin();
    // ---- it stands up a little while there is no table; and stoops to look when somebody stops before it
    let near = since(n.clocks.near, 1.4, 2.0) * free;
    p.turn(b("bend"), Vec3::X, 7.0 + 0.9 * breath + stir(c * 0.12, sd ^ 1) * 0.8 - 17.0 * near);
    p.turn(b("bend"), Vec3::Z, stir(c * 0.09, sd ^ 2) * 1.2);
    let l = b("lamp");
    p.turn(l, Vec3::X, stir(c * 0.6, sd ^ 3) * 5.0);
    p.turn(l, Vec3::Z, stir(c * 0.5, sd ^ 4) * 6.0);
    if let Some(i) = rig.lamps.iter().position(|q| q.bone == l) { p.lamp[i] *= 0.85 + 0.10 * breath + 0.05 * stir(c * 6.0, sd ^ 5); }
    // ---- the lens blinks: nobody is in it, and it blinks
    let u = (c / 6.7 + sd as f32 * 0.31).fract() * 6.7;
    let shut = if u < 0.5 { 1.0 - (u / 0.25 - 1.0).abs() } else { 0.0 };
    let lids = 0.30 + 0.70 * shut.clamp(0.0, 1.0);
    for (n, y) in [("lid.up", 1.0f32), ("lid.down", -1.0)] { p.slide(b(n), Vec3::Y * y * 0.44 * (1.0 - lids)); }
    p.turn(b("lens"), Vec3::Y, stir(c * 0.13, sd ^ 6) * 3.0);
    p.turn(b("sheet"), Vec3::Y, stir(c * 0.21, sd ^ 7) * 0.8);
    p.turn(b("brass.lid"), Vec3::X, 0.0);
    p.turn(b("hatch"), Vec3::Y, 0.8 + stir(c * 0.3, sd ^ 8) * 0.8);
    // ---- whoever tells the numbers looks at whoever comes, and nods to the beat
    let you = n.eyes.unwrap_or(Vec3::new(0.3, 1.6, -4.4));
    let t = b("teller");
    let d = you - Vec3::from(ELEVEN);
    let yaw = ((-d.x).atan2(-d.z).to_degrees() - 34.0).clamp(-50.0, 40.0);
    p.turn(t, Vec3::Y, yaw * near + stir(c * 0.17, sd ^ 9) * 7.0 * (1.0 - near));
    // ---- its hands, over the edge of a table that is not there; now one finger goes, now another
    for (a, x) in [(rig.arm("draws"), -1.0f32), (rig.arm("lands"), 1.0)] {
        let (tip, way) = home(x);
        let s = sd ^ if x < 0.0 { 40 } else { 50 };
        let o = Vec3::new(stir(c * 0.33, s) * 0.03, 0.02 * breath + stir(c * 0.27, s ^ 1) * 0.02, stir(c * 0.3, s ^ 2) * 0.03);
        let (at, w) = (Spot::At(tip + o), Way::Dir(way));
        p.reach[a] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll: 0.0, open: 0.55, shake: Vec3::ZERO });
        let name = if x < 0.0 { "draws" } else { "lands" };
        for i in 0..if x < 0.0 { 5 } else { 6 } { let f = b(&format!("{name}.f{i}")); p.turn(f, Vec3::X, stir(c * 0.9 + i as f32 * 0.6, s ^ (60 + i as u64)) * 6.0); }
    }
    cradle::practises(rig, sp, p, n, MAKE.id, REHEARSAL, &[], &|s, i| rehearses(s, rig, i));
}
/// What it practises: it counts what is not there, ball by ball; it plays a move, and takes it back.
fn rehearses(s: &mut Score, rig: &Rig, i: u64) {
    let (mut l, mut r) = (s.hand(rig.arm("draws")), s.hand(rig.arm("lands")));
    match (i + s.dice.below(2) as u64) % 3 {
        // ---- eleven, one on every beat, along the rod; and back with all of them at once
        0 => {
            s.point(&r, Way::Dir(Vec3::new(0.35, -0.55, -0.20).normalize()), 1.2);
            s.open(&r, 0.25, 0.5, Ease::Soft);
            for j in 0..11 {
                let t = beats(3.0 + 2.0 * j as f32);
                let b = rig.bone(&format!("ball{j}"));
                let at = Vec3::new(ELEVEN[0] + 0.39 - 0.0365 * j as f32, 1.41, ELEVEN[2] - 0.24);
                s.by(&mut r, t, if j == 0 { 2.0 } else { 0.9 }, Spot::At(at), Ease::Soft, [0.0, 0.02, 0.0]);
                s.by(&mut r, t + 0.42, 0.40, Spot::At(at + Vec3::X * COUNTED), Ease::Snap, [0.0; 3]);
                s.go(b, Dof::X, t, 0.42, COUNTED, Ease::Snap);
                s.sound(t + 0.40, "arm.mill.tick", Spot::On(b, Vec3::ZERO), 0.35, 0.9 + 0.02 * j as f32);
                s.go(b, Dof::X, beats(26.0), 0.5, 0.0, Ease::Hit);
            }
            s.sound(beats(26.0) + 0.45, "arm.mill.ratchet", Spot::At(ELEVEN.into()), 0.4, 1.0);
            s.home(&mut r, 2.0);
        }
        // ---- a move, thought over for eight beats, made, and taken back
        1 => {
            let at = Vec3::new(-0.20, 0.95, -0.85);
            s.point(&l, Way::Dir(Vec3::new(0.14, -0.94, -0.30).normalize()), 1.4);
            s.open(&l, 0.45, 0.5, Ease::Soft);
            s.by(&mut l, beats(3.0), 2.2, Spot::At(at + Vec3::Y * 0.22), Ease::Soft, [0.0; 3]);
            s.shake(&l, beats(7.0), 0.004, 2.0);
            s.by(&mut l, beats(11.0), 0.6, Spot::At(at), Ease::Oil, [0.0; 3]);
            s.open(&l, 0.0, 0.2, Ease::Hit);
            s.by(&mut l, beats(13.0), 1.2, Spot::At(at + Vec3::new(0.24, 0.10, -0.24)), Ease::Soft, [0.0, 0.1, 0.0]);
            s.by(&mut l, beats(14.0), 0.4, Spot::At(at + Vec3::new(0.24, 0.0, -0.24)), Ease::Hit, [0.0; 3]);
            s.sound(beats(14.0), "arm.mill.set", Spot::At(at), 0.35, 1.2);
            l.t = beats(18.0);
            s.by(&mut l, beats(20.0), 1.2, Spot::At(at), Ease::Soft, [0.0, 0.1, 0.0]);
            s.open(&l, 0.5, 0.3, Ease::Soft);
            s.home(&mut l, 2.0);
        }
        // ---- it holds one hand up before the lamp, and counts its fingers with the other. It does not come out right
        _ => {
            s.point(&r, Way::Dir(Vec3::new(-0.35, 0.90, -0.20).normalize()), 1.6);
            s.open(&r, 0.8, 0.8, Ease::Soft);
            s.by(&mut r, beats(3.0), 2.4, Spot::At(Vec3::new(0.20, 2.90, -0.20)), Ease::Soft, [0.2, 0.0, 0.0]);
            s.point(&l, Way::Dir(Vec3::new(0.75, 0.50, -0.20).normalize()), 1.6);
            s.open(&l, 0.1, 0.5, Ease::Soft);
            for j in 0..7 { let t = beats(5.0 + 2.0 * j as f32); let q = if j == 6 { 2 } else { j }; s.by(&mut l, t, if j == 0 { 2.0 } else { 0.8 }, Spot::At(Vec3::new(0.10 + 0.032 * q as f32, 2.84 + 0.01 * q as f32, -0.24)), Ease::Stalk, [0.0, -0.05, 0.0]); s.go(rig.bone(&format!("lands.f{q}")), Dof::RX, t, 0.15, -16.0, Ease::Hit); s.go(rig.bone(&format!("lands.f{q}")), Dof::RX, t + 0.3, 0.3, 0.0, Ease::Soft); s.sound(t, "arm.mill.finger", Spot::On(rig.bone(&format!("lands.f{q}")), Vec3::ZERO), 0.25, 1.0 + 0.04 * j as f32); }
            l.t = beats(21.0);
            r.t = beats(21.0);
            s.home(&mut l, 2.4);
            s.home(&mut r, 2.4);
        }
    }
}

// ------------------------------------------------------------------------------------------------ what it does

/// How it is done.
#[derive(Clone, Copy, PartialEq)]
enum How { One, Both, Oil, But, Dark }

struct Work<'a> {
    rig: &'a Rig,
    j: &'a Job,
    house: u8,
    q: Table,
    t0: f32,
    /// the hand that draws at the nape, and the one that lands
    l: Hand,
    r: Hand,
    /// which eye goes first: 0 her left
    eye: usize,
    /// how large they are to an ordinary one; and where the brass is let into what lies on the cloth, as the table is measured: y looks at her
    k: f32,
    seat: Affine3A,
    kind: u8,
    /// what each of the eleven was, of what stands on the sheet; and the one that sticks on its way
    days: [usize; 11],
    sticks: usize,
}

/// Where the brass goes in each of the six things there is somebody in, by how that lies on the cloth ([`lies`]): it looks up, and to whoever is in the cup.
fn seat(kind: u8) -> Affine3A {
    let l = Vec3::from(lies(kind).at);
    let at = match ware(kind) {
        // (where others have a watch; in the tube over a forearm; between two hands; in the nape of a cap)
        "sidearm" => Vec3::new(-0.225, l.y + 0.045, -0.005),
        "longeye" => Vec3::new(-0.12, l.y + 0.060, 0.0),
        "lantern" => Vec3::new(l.x, l.y + 0.085, 0.0),
        "hindsight" => Vec3::new(-0.10, l.y + 0.10, 0.0),
        _ => Vec3::new(-0.17, l.y + 0.012, 0.0),
    };
    stood(at, Vec3::new(-0.50, 0.866, 0.0), Vec3::Z)
}
fn parts(x: Affine3A) -> (Vec3, Quat) {
    let (_, q, p) = x.to_scale_rotation_translation();
    (p, q)
}

fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let own = ["sidearm", "lantern", "lodestar", "valuer", "sidearm", "sidearm"][(j.option as usize).min(5)];
    let kind = if j.kind == 0 { kind_of(own) } else { j.kind };
    let q = Table::of(rig, j);
    let eye = if s.dice.chance(0.72) { 0 } else { 1 };
    // (never twice the same, one after the other; and the last is always the scales)
    let mut days = [4usize; 11];
    for i in 0..10 { let mut d = s.dice.below(4); while i > 0 && d == days[i - 1] { d = s.dice.below(4); } days[i] = d; }
    let sticks = if s.dice.chance(0.65) { 1 + s.dice.below(9) } else { 99 };
    let mut w = Work { days, sticks, rig, j, house: sp.house, q, t0: 0.0, l: s.hand(rig.arm("draws")), r: s.hand(rig.arm("lands")), eye, k: j.tall / 1.65, seat: seat(kind), kind };
    w.all_mine(&mut s);
    w.t0 = q.comes(&mut s, rig, j);
    let l = lies(kind);
    s.work = Some(s.making(Spot::On(q.root, l.at.into()), l.turn));
    match j.option {
        0 => w.crosses(&mut s, How::One),
        1 => w.crosses(&mut s, How::Both),
        2 => w.crosses(&mut s, How::Oil),
        3 => w.crosses(&mut s, How::But),
        4 => w.crosses(&mut s, How::Dark),
        5 => w.home_again(&mut s),
        _ => w.looks_on(&mut s),
    }
    s.done()
}

impl Work<'_> {
    fn b(&self, n: f32) -> f32 { self.t0 + beats(n) }
    fn id(&self, n: &str) -> Id { self.rig.bone(n) }
    fn awake(&self) -> bool { self.q.she && self.j.awake }
    fn on(&self, p: Vec3) -> Vec3 { self.q.at + p }
    /// The brass where it belongs in the thing, and so far before it.
    fn brass(&self, d: f32) -> Affine3A {
        Affine3A::from_translation(self.q.at) * self.seat * Affine3A::from_translation(Vec3::Y * d)
    }
    /// The nape of whoever is in the cup.
    fn nape(&self) -> Spot { self.q.cup(self.rig).off([-0.205 * self.k, 0.17 * self.k, 0.0]) }
    fn nape_at(&self) -> Vec3 { self.on(Vec3::from(cradle::CUP) + Vec3::new(-0.205 * self.k, 0.17 * self.k, 0.0)) }

    fn all_mine(&self, s: &mut Score) {
        for h in hidden(self.rig) { s.mine(h); s.set(h, Dof::Size, GONE - 1.0); }
        for n in ["bend", "lid.up", "lid.down", "brass.lid", "hatch", "teller"] { s.mine(self.id(n)); }
        for i in 0..11 { s.mine(self.id(&format!("ball{i}"))); }
        s.set(self.id("bend"), Dof::RX, 7.0);
        for (n, y) in [("lid.up", 1.0f32), ("lid.down", -1.0)] { s.set(self.id(n), Dof::Y, y * 0.31); }
        // ---- it stoops, as soon as the table stands under it
        s.go(self.id("bend"), Dof::RX, beats(6.4), beats(3.2), -9.0, Ease::Soft);
        s.go(self.id("teller"), Dof::RY, beats(6.8), 1.0, 26.0, Ease::Soft);
    }
    /// Whoever reads by such a lamp does not sit still: it stoops deeper, sits up a little, leans over to the one of the two and to the other. (From one beat to another; nobody could say at which.)
    fn stoops(&self, s: &mut Score, from: f32, to: f32) {
        let b = self.id("bend");
        let mut n = from + s.dice.range(0.0, 3.0);
        while n < to - 3.5 {
            let long = s.dice.range(1.6, 3.2);
            let (deep, over) = (-s.dice.range(8.0, 17.5), s.dice.range(-3.6, 3.6));
            s.go(b, Dof::RX, self.b(n), beats(long), deep, Ease::Soft);
            s.go(b, Dof::RZ, self.b(n) + 0.1, beats(long), over, Ease::Soft);
            n += long + s.dice.range(1.5, 6.5);
        }
        s.go(b, Dof::RX, self.b(to - 1.8), beats(1.7), -13.0, Ease::Soft);
        s.go(b, Dof::RZ, self.b(to - 1.8), beats(1.7), 0.0, Ease::Soft);
    }
    /// The lids of the lens: 0 shut .. 1 wide.
    fn lids(&self, s: &mut Score, t: f32, long: f32, open: f32) {
        for (n, y) in [("lid.up", 1.0f32), ("lid.down", -1.0)] { s.go(self.id(n), Dof::Y, t, long, y * 0.44 * open, Ease::Soft); }
        s.sound(t, "arm.mill.lens", Spot::at(LENS), 0.4, 0.9 + 0.3 * open);
    }
    fn lamp(&self) -> Option<usize> { let b = self.id("lamp"); self.rig.lamps.iter().position(|l| l.bone == b) }
    fn light(&self) -> Option<usize> { let b = self.id("brass.light"); self.rig.lamps.iter().position(|l| l.bone == b) }
    /// A ball is counted.
    fn counts(&self, s: &mut Score, n: usize, t: f32) {
        let b = self.id(&format!("ball{n}"));
        s.go(b, Dof::X, t - 0.05, 0.35, COUNTED, Ease::Hit);
        s.sound(t + 0.28, "arm.mill.tick", Spot::On(b, Vec3::ZERO), 0.45, 0.95);
    }
    /// All balls back at once, for the next one.
    fn uncounts(&self, s: &mut Score, t: f32) {
        for i in 0..11 { s.go(self.id(&format!("ball{i}")), Dof::X, t, 0.5, 0.0, Ease::Hit); }
        s.sound(t + 0.45, "arm.mill.ratchet", Spot::At(ELEVEN.into()), 0.4, 1.0);
    }
    /// The wire is stretched from her nape to the brass; or is gone again.
    fn wire(&self, s: &mut Score, t: f32, there: bool) {
        let (nape, down) = (self.id("nape"), self.id("lands.at"));
        if there {
            s.rides(self.rig, nape, 0.0, 0.0, self.nape(), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            let (p, _) = parts(self.brass(0.05));
            s.rides(self.rig, down, 0.0, 0.0, Spot::On(self.q.root, p - self.q.at), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.sound(t, "arm.mill.taut", self.nape(), 0.4, 1.3);
        }
        for b in [nape, down] {
            s.shown(b, t, 0.12, there);
            // (and is where it was made, once nobody sees it)
            if !there { self.back(s, b, t + 0.6); }
        }
        for i in 0..3 { for l in 0..8 { if let Some(b) = self.rig.has(&format!("wire{i}.{l}")) { s.shown(b, t + 0.05 * i as f32, 0.15, there); } } }
    }
    /// One of the days goes over. `t`: when it lands in its notch; `secs`: how long it has for the way. `back`: from the brass into the nape.
    fn goes_over(&mut self, s: &mut Score, n: usize, t: f32, secs: f32, back: bool) {
        let rig = self.rig;
        let bead = self.id(&format!("bead{n}"));
        let day = self.id(&format!("day{}", self.days[n]));
        let from = t - secs;
        let nape = self.nape_at();
        let (land, _) = parts(self.brass(0.012));
        let screen = Vec3::from(SHEET) + Vec3::new(0.10, 0.32, -0.30);
        let (w0, w1) = (Vec3::from(WIRE[0]) - Vec3::Y * 0.04, Vec3::from(WIRE[1]) - Vec3::Y * 0.04);
        // (where its notch is: the eleven go round)
        let a = n as f32 / 11.0 * TAU;
        let notch = parts(self.brass(0.010) * Affine3A::from_translation(Vec3::new(a.cos() * 0.041, 0.0, a.sin() * 0.041))).0;
        let at = |p: Vec3| Spot::At(p);
        let u = |k: f32| from + secs * k;
        // (one of them stops on its way, as if it had thought of something; and somebody has to tap the wire)
        let stuck = !back && n == self.sticks && secs > beats(3.0);
        let out = nape + Vec3::new(-0.20, 0.16, 0.06);
        // (every day takes its own time: to one of them she clings, another she lets go at once)
        let (d, e) = (s.dice.range(-0.045, 0.045), s.dice.range(-0.05, 0.05));
        let mut path = if stuck { let m = out.lerp(w0, 0.16); vec![(nape + Vec3::new(-0.02, 0.0, 0.0), 0.0f32), (out, 0.13), (m, 0.18), (m, 0.40), (w0, 0.48), (screen, 0.52), (screen, 0.76), (w0, 0.80), (w1, 0.90), (land, 0.97), (notch, 1.0)] } else {
            vec![(nape + Vec3::new(-0.02, 0.0, 0.0), 0.0f32), (out, 0.16), (w0, 0.30 + d), (screen, 0.36 + d), (screen, 0.68 + e), (w0, 0.74 + e), (w1, 0.88), (land, 0.97), (notch, 1.0)]
        };
        if back { let l = path.len() - 1; path = path.into_iter().rev().enumerate().map(|(i, (p, _))| (p, [0.0f32, 0.04, 0.16, 0.30 + d, 0.36 + d, 0.64 + e, 0.72 + e, 0.88, 1.0][i.min(l)])).collect(); }
        s.rides(rig, bead, 0.0, 0.0, at(path[0].0), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.go(bead, Dof::Size, u(0.0), 0.12, if back { -0.72 } else { 0.0 }, Ease::Soft);
        for w in path.windows(2) {
            let (a, b) = (w[0], w[1]);
            s.rides(rig, bead, u(a.1), secs * (b.1 - a.1), at(b.0), Quat::IDENTITY, if a.0 == b.0 { Ease::Line } else { Ease::Soft }, [0.0; 3]);
        }
        // (it is as large as a pea there; and so it swells on the way)
        let (big, small) = if back { (0.10, 0.92) } else { (0.0, 0.90) };
        s.go(bead, Dof::Size, u(if back { 0.04 } else { 0.86 }), secs * 0.12, if back { big } else { -0.72 }, Ease::Soft);
        if back { s.go(bead, Dof::Size, u(small), secs * 0.08, GONE - 1.0, Ease::In); }
        s.sound(u(if back { 0.02 } else { 0.10 }), "arm.mill.bead", at(path[0].0), 0.5, 0.9 + 0.03 * n as f32);
        s.hum_to(u(0.16), secs * (0.16 + d), "arm.on.mill.wires", Spot::On(bead, Vec3::ZERO), [0.10, 0.25], [1.2, 1.5]);
        s.hum_to(u(0.70), secs * 0.26, "arm.on.mill.wires", Spot::On(bead, Vec3::ZERO), [0.25, 0.12], [1.5, 1.1]);
        s.sound(t, "arm.mill.across", at(land), 0.8, 0.92 + 0.02 * n as f32);
        // ---- what it was, as large as a door, for a second and a half
        let (a, b) = if back { (0.30 + d, 0.64 + e) } else if stuck { (0.52, 0.76) } else { (0.36 + d, 0.68 + e) };
        s.mine(day);
        s.go(day, Dof::Size, u(a), 0.22, 0.0, Ease::Out);
        s.go(day, Dof::Size, u(b), 0.30, GONE - 1.0, Ease::In);
        s.sound(u(a), "arm.mill.copy.eye", at(SHEET.into()), 0.35, 0.8);
        s.deed(t + 0.02, Deed::Bead(n as u8));
    }
    /// The hand at the nape draws one out: it takes hold behind her, a hand's breadth from her hair, and draws, and lets it run.
    fn draws(&mut self, s: &mut Score, from: f32, secs: f32, stuck: bool) {
        let n = self.nape_at();
        s.point(&Hand { arm: self.l.arm, t: self.l.t.max(from - secs * 0.22) }, Way::Dir(Vec3::new(0.42, -0.84, -0.34).normalize()), 0.5);
        s.open(&Hand { arm: self.l.arm, t: self.l.t.max(from - secs * 0.22) }, 0.55, 0.2, Ease::Soft);
        s.by(&mut self.l, from, (secs * 0.30).min(1.0), Spot::At(n + Vec3::new(-0.05, 0.03, 0.02)), Ease::Stalk, [0.0; 3]);
        s.open(&self.l, 0.02, 0.10, Ease::Hit);
        let e = *s.dice.pick(&[Ease::Soft, Ease::Oil, Ease::Snap]);
        s.by(&mut self.l, from + secs * 0.16, secs * 0.16, Spot::At(n + Vec3::new(-0.21, 0.19, 0.08)), e, [0.0; 3]);
        s.open(&self.l, 0.7, 0.14, Ease::Out);
        let wait = Vec3::new(s.dice.range(-0.44, -0.30), s.dice.range(0.24, 0.42), s.dice.range(0.10, 0.26));
        if stuck {
            let m = (n + Vec3::new(-0.20, 0.16, 0.06)).lerp(Vec3::from(WIRE[0]) - Vec3::Y * 0.04, 0.16);
            s.by(&mut self.l, from + secs * 0.34, 0.25, Spot::At(m + Vec3::new(0.0, 0.10, 0.03)), Ease::Soft, [0.0; 3]);
            s.open(&self.l, 0.10, 0.12, Ease::Soft);
            s.by(&mut self.l, from + secs * 0.40, 0.10, Spot::At(m + Vec3::new(0.0, 0.035, 0.01)), Ease::Hit, [0.0; 3]);
            s.sound(from + secs * 0.40, "arm.mill.twang", Spot::At(m), 0.40, 1.5);
            s.by(&mut self.l, from + secs * 0.40 + 0.22, 0.18, Spot::At(m + Vec3::new(0.0, 0.12, 0.03)), Ease::Out, [0.0; 3]);
            s.by(&mut self.l, from + secs * 0.62, secs * 0.16, Spot::At(n + wait), Ease::Soft, [0.0; 3]);
            return;
        }
        s.by(&mut self.l, from + secs * 0.36, secs * 0.20, Spot::At(n + wait), Ease::Soft, [0.0; 3]);
    }
    /// The other one receives it at the brass: hovers, and pats it into its notch as it lands; and turns the brass on by one.
    fn lands(&mut self, s: &mut Score, n: usize, t: f32, secs: f32) {
        let (p, _) = parts(self.brass(0.0));
        let way = Vec3::new(-0.30, -0.80, -0.52).normalize();
        let o = Vec3::new(s.dice.range(0.02, 0.07), s.dice.range(0.10, 0.18), s.dice.range(0.02, 0.08));
        s.point(&Hand { arm: self.r.arm, t: self.r.t.max(t - secs * 0.5) }, Way::Dir(way), 0.5);
        s.by(&mut self.r, t - 0.45, (secs * 0.4).min(1.1), Spot::At(p + o), Ease::Soft, [0.0, 0.03, 0.0]);
        s.open(&self.r, 0.30, 0.3, Ease::Soft);
        s.by(&mut self.r, t + 0.04, 0.16, Spot::At(p - way * 0.012), Ease::Hit, [0.0; 3]);
        s.by(&mut self.r, t + 0.30, 0.22, Spot::At(p + o * 0.8), Ease::Out, [0.0; 3]);
        let f = self.id(&format!("lands.f{}", n % 6));
        s.go(f, Dof::RX, t - 0.12, 0.12, -14.0, Ease::Hit);
        s.go(f, Dof::RX, t + 0.08, 0.3, 0.0, Ease::Soft);
    }
    /// One word for each of them: what has a number is said again and again.
    fn says_number(&self, s: &mut Score, n: usize, t: f32) {
        s.say(t, Voice::Head, ["=one", "=two", "=three", "=four", "=five", "=six", "=seven", "=eight", "=nine", "=ten", "=eleven"][n]);
    }
    /// And what are you called? Until the fifth it is the head that says it; from the sixth on it comes from the cloth, and the lips of the head go on as if it were they.
    fn called(&self, s: &mut Score, n: usize, t: f32, back: bool) {
        if !self.awake() && !back { return; }
        s.say(t + 0.75, Voice::Head, "=what are you called");
        // (and the fewer of them she has the longer it takes her)
        let a = t + 1.70 + if back { 0.1 } else { s.dice.range(0.0, 0.20 + 0.06 * n.min(5) as f32) };
        let there = (n >= 5) != back;
        let about = if back { if n < 5 { "called, there" } else if n == 5 { "called, home" } else { "called, again" } } else if n < 3 { "called" } else if n < 5 { "called, less" } else if n == 5 { "called, first there" } else { "called, there" };
        s.say(a, if there { Voice::Second } else { Voice::Victim }, about);
        s.lips(0, a, 0.12, Some(0.45));
        s.lips(0, a + 0.7, 0.3, Some(0.0));
        if there { s.go(self.id("brass.eye"), Dof::Size, a, 0.12, 0.10, Ease::Out); s.go(self.id("brass.eye"), Dof::Size, a + 0.7, 0.4, 0.0, Ease::Soft); }
    }
    /// The brass is set into the thing before her, and opened.
    fn sets_brass(&mut self, s: &mut Score, oil: bool) {
        let rig = self.rig;
        let brass = self.id("brass");
        let g = crate::phrases::lies_in(HAND, Vec3::new(0.0, 0.004, 0.0), Vec3::NEG_Y, Vec3::X);
        s.fetches(rig, &mut self.r, brass, g, made_at(rig, brass), beats(7.4), 1.5, "arm.mill.take");
        let to = self.brass(0.0);
        { let mut h = self.r; s.carries(rig, &mut h, g, self.brass(0.20), self.b(1.4), 1.6, Ease::Soft, [0.0, 0.12, 0.0]); self.r = h; }
        { let mut h = self.r; s.carries(rig, &mut h, g, to, self.b(2.6), 1.1, Ease::Oil, [0.0; 3]); self.r = h; }
        let (p, q) = parts(to);
        s.rides(rig, brass, self.b(2.62), 0.03, Spot::On(self.q.root, p - self.q.at), q, Ease::Line, [0.0; 3]);
        s.sound(self.b(2.6), "arm.mill.hook_home", Spot::At(p), 0.45, 1.4);
        s.open(&self.r, 0.6, 0.2, Ease::Out);
        s.go(self.id("brass.lid"), Dof::RX, self.b(3.6), 0.4, 112.0, Ease::Snap);
        s.sound(self.b(3.6), "arm.mill.lid", Spot::At(p), 0.5, 1.2);
        s.wait(&mut self.r, 0.2);
        { let mut h = self.r; s.by(&mut h, self.b(4.0), 0.5, Spot::At(p + Vec3::new(0.06, 0.20, 0.10)), Ease::Out, [0.0; 3]); self.r = h; }
        if oil {
            let can = self.id("can");
            let cg = crate::phrases::lies_in(HAND, Vec3::new(0.060, 0.030, 0.0), Vec3::new(-0.30, -0.95, 0.0), Vec3::Z);
            { let mut h = self.r; s.fetches(rig, &mut h, can, cg, made_at(rig, can), self.b(5.4), 1.3, "arm.mill.take"); self.r = h; }
            let pour = Affine3A::from_rotation_translation(Quat::from_rotation_z(0.95), p + Vec3::new(0.13, 0.16, 0.0));
            { let mut h = self.r; s.carries(rig, &mut h, cg, pour, self.b(6.8), 1.3, Ease::Soft, [0.0, 0.08, 0.0]); self.r = h; }
            s.fx(self.b(6.8), 1.5, Fx::Oil, Spot::At(p + Vec3::Y * 0.10), [0.0, -1.0, 0.0], 0.35);
            s.sound(self.b(6.8), "arm.mill.gush", Spot::At(p), 0.35, 1.5);
            { let mut h = self.r; s.puts_back(rig, &mut h, can, cg, made_at(rig, can), self.b(9.4), 1.3, "arm.mill.set"); self.r = h; }
        }
    }
    /// An eye goes over: she shuts it, and it opens in the brass.
    fn eye_goes(&mut self, s: &mut Score, eye: usize, shut: f32, opens: f32) {
        s.lid(0, eye, shut, 0.30, Some(0.0));
        // (the lens has it for a moment, large, and it grows small there)
        let (iris, pupil, be) = (self.id("iris"), self.id("pupil"), self.id("brass.eye"));
        s.go(pupil, Dof::Size, shut + 0.1, 0.5, 0.55, Ease::Out);
        for b in [iris, pupil] { s.go(b, Dof::Size, opens - 0.55, 0.50, -0.92, Ease::In); s.shown(b, opens, 0.05, false); }
        s.sound(opens - 0.5, "arm.mill.hush", Spot::at(LENS), 0.45, 1.2);
        s.shown(be, opens, 0.25, true);
        s.sound(opens, "arm.mill.copy.eye", Spot::On(be, Vec3::ZERO), 0.7, 1.0);
        if let Some(l) = self.light() { s.lamp(l, opens, 0.4, 0.35); }
        s.shown(self.id("brass.light"), opens, 0.1, true);
        self.lids(s, opens + 0.1, 0.5, 0.22);
        s.cue(opens, What::Dread(0.4));
    }

    // ------------------------------------------------------------- the options

    fn crosses(&mut self, s: &mut Score, how: How) {
        let q = self.q;
        let rig = self.rig;
        let dark = how == How::Dark;
        let awake = self.awake() && !dark;
        self.sets_brass(s, how == How::Oil);
        // ---- the lamp under the hood goes up, and somebody very large looks at her
        let (iris, pupil) = (self.id("iris"), self.id("pupil"));
        let lamp = Spot::On(self.id("lamp"), Vec3::ZERO);
        if let Some(l) = self.lamp() { s.lamp(l, self.b(3.0), 1.2, if dark { 0.45 } else { 1.0 }); }
        s.go(self.id("bend"), Dof::RX, self.b(3.6), beats(2.0), -13.0, Ease::Soft);
        let first = self.eye;
        if dark {
            if self.awake() {
                // she is put to sleep: the lamp goes down before her, and she with it
                s.sees(0, self.b(2.0), Some(lamp));
                s.say(self.b(3.4), Voice::Head, "to sleep");
                for e in 0..2 { s.lid(0, e, self.b(4.6) + 0.15 * e as f32, 1.6, Some(0.0)); }
                s.power(0, self.b(5.0), 1.4, Some(0.0));
                s.fight(0, self.b(5.0), 1.2, 0.0);
                s.deed(self.b(6.2), Deed::Quiet);
                for p in [Part::Torso, Part::ArmL, Part::ArmR, Part::LegL, Part::LegR] { s.numbs(0, p, self.b(6.2), true); }
            }
            s.shown(iris, self.b(6.0), 0.4, true); s.shown(pupil, self.b(6.0), 0.4, true);
            self.lids(s, self.b(6.0), 0.8, 0.55);
            self.eye_goes(s, first, self.b(7.0), self.b(10.0));
        } else {
            s.shown(iris, self.b(4.4), 0.5, true); s.shown(pupil, self.b(4.4), 0.5, true);
            self.lids(s, self.b(4.4), 0.7, 0.96);
            if awake { s.sees(0, self.b(4.6), Some(lamp)); s.sees(0, self.b(0.4), Some(Spot::On(q.root, parts(self.seat).0))); }
            let t0 = self.t0;
            let a = asks(s, rig, &q, self.j, self.house, q.temper, t0, 5.0, 9.2, ["the light", "the light, again", "the light, last"]);
            // (whoever does not do it loses the one she is looking with)
            let shut = if a.helped { self.b(9.4) } else { a.t };
            if a.helped { s.say(shut + 0.6, Voice::Head, "then that one"); s.power(0, shut, 0.2, Some(1.8)); s.power(0, shut + 0.3, 0.5, Some(1.0)); }
            // the pupil draws together as she looks into the light
            s.go(pupil, Dof::Size, self.b(5.4), 0.6, -0.45, Ease::Out);
            self.eye_goes(s, first, shut, self.b(10.4).max(shut + 1.2));
            if awake { s.say(self.b(11.0).max(shut + 2.0), Voice::Victim, "both at once"); s.sees(0, self.b(10.8).max(shut + 1.6), Some(Spot::On(self.id("brass"), Vec3::ZERO))); }
        }
        // ---- the wire; and eleven days along it
        let every = if dark { 2.0 } else { 4.0 };
        self.wire(s, self.b(7.4), true);
        let cut = if how == How::But { Some(2 + s.dice.below(7)) } else { None };
        let mut slot = 0;
        for n in 0..11usize {
            if Some(n) == cut {
                self.keeps(s, n, self.b(12.0 + every * slot as f32 - 1.9));
                continue;
            }
            let t = self.b(12.0 + every * slot as f32);
            // (after the one that was kept back it goes a little faster: nobody is to ask)
            let hurried = cut == Some(n.wrapping_sub(1)) && n > 0;
            let secs = beats(if dark { 1.86 } else if hurried { 1.6 } else { 3.4 });
            if !hurried { self.draws(s, t - secs, secs, n == self.sticks && secs > beats(3.0)); }
            self.goes_over(s, n, t, secs, false);
            self.lands(s, n, t, secs);
            self.counts(s, slot, t);
            if !dark { self.says_number(s, slot, t + 0.12); self.called(s, slot, t, false); }
            // ---- the light behind her face goes down a storey
            let left = 1.0 - (slot as f32 + 1.0) / 11.0;
            s.through(0, t, 0.35, Some(0.80 * left + 0.02));
            if awake { s.power(0, t, 0.4, Some(0.12 + 0.88 * left)); s.fight(0, t, 0.5, (0.12 + 0.5 * self.j.fight) * left + 0.02); }
            s.sound(t + 0.25, "arm.mill.lampdown", q.cup(rig), 0.45, 1.1 - 0.05 * slot as f32);
            if let Some(l) = self.light() { s.lamp(l, t, 0.3, 0.35 + 0.65 * (1.0 - left)); }
            slot += 1;
        }
        let through = 12.0 + every * (slot - 1) as f32;
        self.stoops(s, 13.0, through);
        if awake {
            // (at what she was, at the brass, at whoever stands there; and at the sheet, where her own days go by)
            let sheet = Spot::At(Vec3::from(SHEET) + Vec3::Y * 0.3);
            let mut looks = [q.over_there(), Spot::On(self.id("brass"), Vec3::ZERO), Spot::At(self.on(Vec3::new(0.4, 0.4, -1.4))), sheet, Spot::At(self.on(Vec3::new(-0.5, 0.6, -3.0)))];
            s.dice.shuffle(&mut looks);
            for (n, at) in [16.0f32, 21.0, 26.0, 33.0, 41.0].into_iter().zip(looks) { let n = n + s.dice.range(-1.0, 1.0); s.sees(0, self.b(n), Some(at)); }
            s.lid(0, 1 - first, self.b(34.0), 3.0, Some(0.62));
            s.lid(0, 1 - first, self.b(46.0), 3.0, Some(0.40));
            s.cue(self.b(12.0 + every * 5.0), What::Dread(0.7));
            s.say(self.b(12.0 + every * 5.0) + 3.2, Voice::Victim, "who said that");
        }
        if !dark { s.say(self.b(through) + 3.6, Voice::Head, "eleven"); }
        // (their hands lie on the cloth all this time, and she can do with them what she likes. At the nape there is a hand)
        let lamp_ = if dark || how == How::But { None } else { self.lamp() };
        goes_wrong(s, rig, &q.with(q.she && !dark, q.trunk), self.j, q.temper, &[Gap { cup: false, lamp: lamp_, ..Gap::new(self.b(13.0), self.b(through)) }], 3);
        // ---- what is left
        let mut t = through + if dark { 1.0 } else { 1.6 };
        if how == How::Both {
            // the other eye as well; and nobody looks out of that face any more
            s.shown(iris, self.b(t - 0.6), 0.3, true); s.shown(pupil, self.b(t - 0.6), 0.3, true);
            s.go(iris, Dof::Size, self.b(t - 0.5), 0.3, 0.0, Ease::Out); s.go(pupil, Dof::Size, self.b(t - 0.5), 0.3, 0.0, Ease::Out);
            self.lids(s, self.b(t - 0.6), 0.4, 0.96);
            s.say(self.b(t - 0.4), Voice::Head, "and the other");
            self.eye_goes(s, 1 - first, self.b(t + 0.8), self.b(t + 2.0));
            t += 2.4;
        }
        s.power(0, self.b(t), 0.8, Some(0.0));
        s.lid(0, 1 - first, self.b(t + 0.5), 1.4, Some(if how == How::Both { 0.0 } else { 0.30 }));
        s.sees(0, self.b(t), None);
        self.wire(s, self.b(t), false);
        // ---- nine leads out from under the cup, and into the brass
        let leads = self.b(t + 0.6);
        let step = beats(if dark { 2.2 } else { 2.0 });
        for i in 0..3 {
            let u = leads + step * i as f32;
            let foot = self.on(Vec3::new(-0.60, 0.98, 0.03 * (i as f32 - 1.0)));
            s.point(&self.l, Way::Dir(Vec3::new(0.30, -0.90, -0.32).normalize()), 0.5);
            s.by(&mut self.l, u, 0.7, Spot::At(foot), Ease::Soft, [0.0, 0.08, 0.0]);
            s.open(&self.l, 0.02, 0.12, Ease::Hit);
            s.sound(u + 0.05, "arm.mill.unplug", Spot::At(foot), 0.5, 1.1);
            for l in 0..3 { s.shown(self.id(&format!("cradle.lead.a{i}.{l}")), u + 0.10, 0.10, false); }
            let (p, _) = parts(self.brass(0.01));
            s.by(&mut self.l, u + step * 0.46, step * 0.36, Spot::At(p + Vec3::new(-0.05, 0.04, 0.04 * (i as f32 - 1.0))), Ease::Soft, [0.0, 0.16, 0.0]);
            for l in 0..5 { s.shown(self.id(&format!("over{i}.{l}")), u + step * 0.30, 0.18, true); }
            for j in 0..3 { s.sound(u + step * 0.46 + 0.10 * j as f32, "arm.mill.plug", Spot::At(p), 0.55, 1.0 + 0.06 * (i * 3 + j) as f32); }
            s.open(&self.l, 0.5, 0.15, Ease::Out);
        }
        let mut end = t + 0.6 + (if dark { 2.2 } else { 2.0 }) * 3.0 + 0.4;
        if !dark { s.say(self.b(end - 1.2), Voice::Second, "moves it"); }
        // (and it looks round, from in there: at the one, at the other)
        let be = self.id("brass.eye");
        for (n, (x, z)) in [(14.0f32, -10.0f32), (-12.0, 12.0), (0.0, 0.0)].into_iter().enumerate() { let u = self.b(end - 1.4) + 0.7 * n as f32; s.go(be, Dof::RX, u, 0.2, x, Ease::Snap); s.go(be, Dof::RZ, u, 0.2, z, Ease::Snap); }
        if how == How::Oil { end = self.likeness(s, self.b(end - 2.0)); }
        if how == How::Both {
            // ---- the lamp over the table is turned off; and it does not get dark
            let off = self.b(end + 0.4);
            if let Some(l) = self.lamp() { s.lamp(l, off, 0.12, 0.02); }
            s.sound(off, "arm.mill.switch", lamp, 0.6, 1.0);
            if let Some(l) = self.light() { s.lamp(l, off + 0.1, 0.8, 1.5); }
            s.say(off + 1.0, Voice::Second, "not dark");
            if let Some(l) = self.lamp() { s.lamp(l, off + beats(5.0), 1.6, 1.0); }
            end += 4.6;
        }
        // ---- a tag for the head, and out with it: a thing like another
        let out = self.empties(s, self.b(end));
        s.go(self.id("brass.lid"), Dof::RX, out + 0.6, 0.35, 0.0, Ease::Snap);
        s.sound(out + 0.9, "arm.mill.lid", Spot::On(self.id("brass"), Vec3::ZERO), 0.5, 1.0);
        let done = crate::pulse::on_beat(out + 1.4);
        s.deed(done, Deed::Serve(if q.stop > 0 { q.stop } else { match ware(self.kind) { "lantern" | "lodestar" | "valuer" => 2, "hindsight" => 4, _ => 3 } }));
        if dark { s.deed(done + 0.05, Deed::Wrong(1)); }
        self.brass_is_given(s, done);
        self.leaves(s, done);
    }
    /// One is not landed. It is drawn out like the others; the sheet stays dark; and it goes up under the hood, and the lamp there burns a little brighter from then on.
    fn keeps(&mut self, s: &mut Score, n: usize, t: f32) {
        let rig = self.rig;
        let bead = self.id(&format!("bead{n}"));
        let secs = beats(1.5);
        self.draws(s, t - secs * 0.6, secs, false);
        let nape = self.nape_at();
        s.rides(rig, bead, 0.0, 0.0, Spot::At(nape), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(bead, t - secs * 0.6, 0.12, true);
        s.rides(rig, bead, t - secs * 0.5, secs * 0.3, Spot::At(nape + Vec3::new(-0.21, 0.19, 0.08)), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        let lamp = Spot::On(self.id("lamp"), Vec3::new(0.0, -0.10, 0.0));
        s.rides(rig, bead, t, secs * 0.6, lamp, Quat::IDENTITY, Ease::Oil, [0.0, 0.3, 0.0]);
        s.shown(bead, t + secs * 0.6, 0.15, false);
        s.sound(t, "arm.mill.hush", Spot::At(nape), 0.4, 1.4);
        s.deed(t + secs * 0.6, Deed::Cut(n as u8));
        if let Some(l) = self.lamp() { s.lamp(l, t + secs * 0.6, 0.5, 1.32); }
        s.cue(t + 0.3, What::Dread(0.3));
    }
    /// A likeness of whoever signed is carried round her, and the iris follows it. Says in which beat it is back.
    fn likeness(&mut self, s: &mut Score, t: f32) -> f32 {
        let rig = self.rig;
        let b = self.id("likeness");
        let g = crate::phrases::lies_in(HAND, Vec3::new(0.0, -0.32, 0.0), Vec3::new(-0.45, -0.60, -0.65), Vec3::X);
        s.fetches(rig, &mut self.r, b, g, made_at(rig, b), t, 1.5, "arm.mill.take");
        let c = self.on(Vec3::new(-0.45, 1.42, 0.0));
        let be = self.id("brass.eye");
        let from = t + beats(1.6);
        const N: usize = 8;
        for i in 0..=N {
            let u = i as f32 / N as f32;
            // (from the wall, past the front of her, to the hall, and half way back)
            let a = if u < 0.7 { 1.15 - 2.3 * u / 0.7 } else { -1.15 + 1.15 * (u - 0.7) / 0.3 };
            let p = c + Vec3::new(0.52 * a.cos(), 0.05, 0.62 * a.sin());
            let look = (c - p).normalize_or(Vec3::NEG_X);
            let at = stood(p, Vec3::Y, Vec3::Y.cross(-look));
            let when = from + beats(5.0) * u;
            s.carries(rig, &mut self.r, g, at, when, if i == 0 { 1.4 } else { beats(5.0) / N as f32 }, if i == 0 { Ease::Soft } else { Ease::Line }, [0.0; 3]);
            s.go(be, Dof::RX, when - 0.1, 0.35, -22.0 * a.sin(), Ease::Soft);
            s.go(be, Dof::RZ, when - 0.1, 0.35, -18.0 * a.cos() + 8.0, Ease::Soft);
        }
        s.say(from + 0.6, Voice::Head, "follows");
        s.say(from + beats(3.4), Voice::Second, "her");
        s.puts_back(rig, &mut self.r, b, g, made_at(rig, b), from + beats(6.8), 1.4, "arm.mill.set");
        (from + beats(5.6) - self.t0) / beats(1.0)
    }
    /// A tag about the neck of the head, *blank, 1, good*; it is lifted out of the cup, and leaves by the hatch behind. Says when it is out.
    fn empties(&mut self, s: &mut Score, t: f32) -> f32 {
        let (rig, q) = (self.rig, self.q);
        if !q.she { return t; }
        let n = s.thing(q.cup(rig), cradle::faces_fire());
        let tag = self.id("tag");
        let behind = Vec3::new(-0.10 * self.k, 0.02, 0.05);
        s.rides(rig, tag, 0.0, 0.0, Spot::On(rig.arms[self.l.arm].tool, Vec3::new(0.0, -HAND - 0.01, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(tag, t - 0.9, 0.2, true);
        s.point(&self.l, Way::Dir(Vec3::new(0.40, -0.86, -0.32).normalize()), 0.5);
        s.by(&mut self.l, t, 0.9, q.cup(rig).off((behind + Vec3::new(0.0, 0.05, 0.0)).into()), Ease::Soft, [0.0, 0.10, 0.0]);
        s.rides(rig, tag, t, 0.10, Spot::Thing(n, Vec3::new(0.0, -0.010, 0.105 * self.k)), Quat::from_rotation_y(PI), Ease::Soft, [0.0; 3]);
        s.sound(t, "arm.mill.tag", q.cup(rig), 0.6, 1.0);
        s.say(t + 0.4, Voice::Head, "blank");
        // ---- the lock turns back; four fingers behind her and one before, under the jaw, and up
        s.go(q.lock, Dof::RY, t + 0.5, 0.35, -90.0, Ease::Hit);
        s.sound(t + 0.62, "arm.mill.keyturn", q.cup(rig), 0.5, 1.1);
        let up = crate::pulse::on_beat(t + 1.2);
        s.by(&mut self.l, up, 0.5, q.cup(rig).off([-0.02, 0.015, 0.0]), Ease::Oil, [0.0; 3]);
        s.deed(up, Deed::Off(Part::Head, n));
        s.parted(0, up, 0.0, Spot::thing(n), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.sound(up, "arm.mill.unlatch", q.cup(rig), 0.6, 1.0);
        let cup = q.there(cradle::CUP);
        let mut at = up + 0.05;
        for (p, long, deg) in [(cup + Vec3::new(-0.05, 0.42, 0.10), 0.7f32, -70.0f32), (Vec3::new(-1.46, 1.55, 0.55), 0.9, 0.0), (Vec3::new(HATCH[0], HATCH[1] - 0.10, HATCH[2] - 0.30), 1.0, 180.0), (Vec3::new(HATCH[0], HATCH[1] - 0.14, HATCH[2] + 0.35), 0.5, 180.0)] {
            s.lay(n, at, long, Spot::At(p), Quat::from_rotation_y(f32::to_radians(deg)), Ease::Soft, [0.0; 3]);
            at += long;
            s.by(&mut self.l, at, long, Spot::Thing(n, Vec3::new(0.0, 0.015, 0.02)), Ease::Line, [0.0; 3]);
        }
        let hatch = self.id("hatch");
        s.go(hatch, Dof::RY, at - 1.2, 0.5, 88.0, Ease::Soft);
        s.go(hatch, Dof::RY, at + 0.4, 0.6, 0.0, Ease::Drop);
        s.sound(at + 0.95, "arm.mill.flapdown", Spot::at(HATCH), 0.5, 1.1);
        s.deed(at, Deed::Out(n, 2));
        s.consists(0, at, self.j.has & !Part::Head.bit());
        s.size(n, at, 0.05, GONE, Ease::Line);
        s.shown(tag, at - 0.02, 0.05, false);
        self.back(s, tag, at + 0.1);
        s.open(&self.l, 0.8, 0.2, Ease::Out);
        at
    }
    fn back(&self, s: &mut Score, b: Id, t: f32) {
        let q = &self.rig.bones[b as usize];
        let (_, turn, at) = q.rest.to_scale_rotation_translation();
        s.rides(self.rig, b, t, 0.0, Spot::On(q.on, at), turn, Ease::Line, [0.0; 3]);
    }
    /// From now on the brass is drawn with the thing it is in; and a new one lies on the cushion once the table has gone.
    fn brass_is_given(&self, s: &mut Score, t: f32) {
        let b = self.id("brass");
        s.shown(b, t + 0.03, 0.04, false);
        for i in 0..11 { s.shown(self.id(&format!("bead{i}")), t + 0.03, 0.04, false); }
        self.back(s, b, t + 0.15);
        for n in ["brass.eye", "brass.light"] { s.shown(self.id(n), t + 0.2, 0.05, false); }
        for (i, l) in (0..3).flat_map(|i| (0..5).map(move |l| (i, l))) { s.shown(self.id(&format!("over{i}.{l}")), t + 0.03, 0.05, false); }
        if let Some(l) = self.light() { s.lamp(l, t + 0.1, 0.1, 0.0); }
        s.shown(b, t + beats(5.0), 0.35, true);
    }
    fn leaves(&mut self, s: &mut Score, t: f32) {
        for h in [&mut self.l, &mut self.r] { h.t = h.t.max(t - 0.3); s.home(h, 1.4); s.open(h, 0.55, 0.8, Ease::Soft); }
        s.go(self.id("bend"), Dof::RX, t + 0.4, beats(2.6), 7.0, Ease::Soft);
        self.lids(s, t + 0.6, 0.8, 0.70);
        self.uncounts(s, t + beats(2.0));
        if let Some(l) = self.lamp() { s.lamp(l, t + 0.5, 1.5, 1.0); }
        s.go(self.id("teller"), Dof::RY, t + 1.0, 1.2, 0.0, Ease::Soft);
        s.say(t + 0.8, Voice::Head, "next");
        if s.dice.chance(0.5) { s.say(t + 1.8, Voice::Watcher, "saw that"); }
        if s.dice.chance(0.4) { s.say(t + 2.2, Voice::Staff, "eleven of them"); }
        self.q.goes(s, self.rig, t + beats(1.5));
    }

    /// *Back again.* What was in the thing goes home: the leads first, then eleven days, two beats each, into an empty head. At the sixth she knows what she is called.
    fn home_again(&mut self, s: &mut Score) {
        let (rig, q) = (self.rig, self.q);
        let brass = self.id("brass");
        // ---- the brass is in the thing on the table, and open; and the leads run into it
        let (p, tq) = parts(self.brass(0.0));
        // (the thing has it in it as it comes; and until somebody lays a hand on that, the next one lies on its cushion)
        s.shown(brass, 0.30, 0.30, false);
        s.rides(rig, brass, 0.70, 0.0, Spot::On(q.root, p - q.at), tq, Ease::Line, [0.0; 3]);
        s.shown(brass, 0.90, 0.30, true);
        s.set(self.id("brass.lid"), Dof::RX, 0.0);
        s.go(self.id("brass.lid"), Dof::RX, self.b(1.0), 0.4, 112.0, Ease::Snap);
        s.sound(self.b(1.0), "arm.mill.lid", Spot::At(p), 0.5, 1.2);
        for b in ["brass.eye", "brass.light"] { s.set(self.id(b), Dof::Size, 0.0); }
        if let Some(l) = self.light() { s.lamp(l, 0.0, 0.01, 1.0); }
        for i in 0..3 { for l in 0..5 { s.set(self.id(&format!("over{i}.{l}")), Dof::Size, 0.0); } for l in 0..3 { s.set(self.id(&format!("cradle.lead.a{i}.{l}")), Dof::Size, GONE - 1.0); } }
        // (nobody is in the head: it hangs in the cup with its eyes shut)
        for e in 0..2 { s.lid(0, e, 0.0, 0.0, Some(0.0)); }
        s.power(0, 0.0, 0.0, Some(0.0));
        s.fight(0, 0.0, 0.0, 0.0);
        s.say(self.b(0.6), Voice::Head, "back again");
        s.say(self.b(2.2), Voice::Second, "back again");
        // ---- the leads
        for i in 0..3 {
            let u = self.b(4.0 + 2.6 * i as f32);
            s.point(&self.l, Way::Dir(Vec3::new(0.30, -0.90, -0.32).normalize()), 0.5);
            let at = Spot::At(p + Vec3::new(-0.05, 0.05, 0.04 * (i as f32 - 1.0)));
            s.by(&mut self.l, u, 0.9, at, Ease::Soft, [0.0, 0.10, 0.0]);
            s.open(&self.l, 0.02, 0.12, Ease::Hit);
            s.sound(u + 0.05, "arm.mill.unplug", Spot::At(p), 0.5, 1.1);
            for l in 0..5 { s.shown(self.id(&format!("over{i}.{l}")), u + 0.15, 0.15, false); }
            let foot = self.on(Vec3::new(-0.60, 0.98, 0.03 * (i as f32 - 1.0)));
            s.by(&mut self.l, u + 1.0, 0.8, Spot::At(foot), Ease::Soft, [0.0, 0.14, 0.0]);
            for l in 0..3 { s.shown(self.id(&format!("cradle.lead.a{i}.{l}")), u + 0.85, 0.15, true); }
            for j in 0..3 { s.sound(u + 1.0 + 0.10 * j as f32, "arm.mill.plug", Spot::At(foot), 0.55, 1.0 + 0.06 * (i * 3 + j) as f32); }
            s.open(&self.l, 0.5, 0.15, Ease::Out);
        }
        self.wire(s, self.b(13.4), true);
        s.go(self.id("bend"), Dof::RX, self.b(13.0), beats(2.0), -13.0, Ease::Soft);
        // ---- eleven days, the last one first
        for i in 0..11usize {
            let t = self.b(17.0 + 2.0 * i as f32);
            let secs = beats(1.86);
            let n = 10 - i;
            self.goes_over(s, n, t, secs, true);
            // the one hand picks it out of its notch; the other pats it in at the nape
            let w = Vec3::new(-0.30, -0.80, -0.52).normalize();
            s.point(&self.r, Way::Dir(w), 0.5);
            s.by(&mut self.r, t - secs - 0.02, 0.5, Spot::At(p - w * 0.012), Ease::Stalk, [0.0; 3]);
            s.open(&self.r, 0.02, 0.08, Ease::Hit);
            s.by(&mut self.r, t - secs + 0.35, 0.3, Spot::At(p + Vec3::new(0.05, 0.17, 0.05)), Ease::Out, [0.0; 3]);
            s.open(&self.r, 0.5, 0.15, Ease::Out);
            let nape = self.nape_at();
            s.point(&self.l, Way::Dir(Vec3::new(0.62, -0.66, -0.42).normalize()), 0.4);
            s.by(&mut self.l, t - 0.35, 0.7, Spot::At(nape + Vec3::new(-0.16, 0.14, 0.05)), Ease::Soft, [0.0; 3]);
            s.by(&mut self.l, t, 0.22, Spot::At(nape + Vec3::new(-0.035, 0.02, 0.01)), Ease::Hit, [0.0; 3]);
            s.by(&mut self.l, t + 0.3, 0.25, Spot::At(nape + Vec3::new(-0.20, 0.18, 0.06)), Ease::Out, [0.0; 3]);
            self.counts(s, i, t);
            self.says_number(s, i, t + 0.10);
            let is = (i as f32 + 1.0) / 11.0;
            s.through(0, t, 0.35, Some(0.82 * is));
            s.power(0, t, 0.4, Some(is));
            if let Some(l) = self.light() { s.lamp(l, t, 0.3, 1.0 - 0.95 * is); }
            // (asked every second time: two beats are not enough for more)
            if i % 2 == 1 || i == 10 { self.called(s, i, t - 0.35, true); }
            if i == 5 {
                // ---- at the sixth she knows it
                s.deed(t, Deed::Wake);
                s.fight(0, t, 0.6, 0.35);
                for e in 0..2 { s.lid(0, e, t + 0.10 + 0.25 * e as f32, 0.5, Some(1.15)); s.lid(0, e, t + 4.0, 0.6, None); }
                s.sees(0, t + 0.3, Some(Spot::On(brass, Vec3::ZERO)));
                s.sees(0, t + 3.0, Some(q.over_there()));
                s.cue(t, What::Dread(0.2));
                s.shown(self.id("brass.eye"), t + 0.1, 0.3, false);
            }
        }
        goes_wrong(s, rig, &q, self.j, q.temper, &[Gap { cup: false, ..Gap::new(self.b(28.4), self.b(39.0)) }], 2);
        s.through(0, self.b(39.0), 1.0, None);
        s.power(0, self.b(39.0), 1.0, None);
        self.wire(s, self.b(38.4), false);
        s.say(self.b(38.6), Voice::Victim, "home");
        // ---- the lid shuts, and there is nobody under it
        let shut = self.b(40.0);
        s.by(&mut self.r, shut - 0.1, 0.6, Spot::At(p + Vec3::new(0.02, 0.10, 0.05)), Ease::Soft, [0.0; 3]);
        s.go(self.id("brass.lid"), Dof::RX, shut - 0.05, 0.3, 0.0, Ease::Hit);
        s.sound(shut + 0.2, "arm.mill.lid", Spot::At(p), 0.7, 0.9);
        s.say(shut + 0.8, Voice::Head, "nobody in it");
        for i in 0..3 { for l in 0..5 { s.shown(self.id(&format!("over{i}.{l}")), shut, 0.05, false); } }
        let done = self.b(43.0);
        s.deed(done, Deed::Serve(if q.stop > 0 { q.stop } else { 1 }));
        self.brass_is_given(s, done);
        self.leaves(s, self.b(45.0));
    }
    /// The table stands here for the stroke, and nothing here is wanted of it. It is looked at as a player looks at somebody else's game.
    fn looks_on(&mut self, s: &mut Score) {
        let long = if self.j.much > 4.0 { self.j.much.min(100.0) } else { 20.0 };
        s.go(self.id("bend"), Dof::RX, self.b(1.0), beats(2.6), -15.0, Ease::Soft);
        s.say(self.b(2.0), Voice::Head, "not here");
        let mut t = self.b(4.0);
        s.point(&self.l, Way::Dir(Vec3::new(0.10, -0.92, -0.36).normalize()), 1.0);
        while t < self.b(long - 3.0) {
            let p = Vec3::new(s.dice.range(-0.34, 0.02), 0.90, s.dice.range(-0.16, 0.16));
            { let mut h = self.l; s.by(&mut h, t, 1.2, Spot::At(self.on(p + Vec3::Y * 0.16)), Ease::Soft, [0.0; 3]); self.l = h; }
            if s.dice.chance(0.6) { { let mut h = self.l; s.by(&mut h, t + 0.6, 0.4, Spot::At(self.on(p)), Ease::Stalk, [0.0; 3]); self.l = h; } s.sound(t + 0.6, "arm.mill.tap", self.q.on([p.x, 0.8, p.z]), 0.2, 1.1); }
            t += beats(s.dice.int(2, 5) as f32);
        }
        let lamp = Spot::On(self.id("lamp"), Vec3::ZERO);
        let wrong = goes_wrong(s, self.rig, &self.q, self.j, self.q.temper, &[Gap::new(self.b(1.0), self.b(long - 2.0))], 2);
        bides_between(s, &self.q, self.j, self.q.temper, self.b(0.5), self.b(long - 1.0), Spot::On(self.q.sheet, Vec3::ZERO), lamp, [true, true], &wrong);
        self.leaves(s, self.b(long - 1.5));
    }
}

// ------------------------------------------------------------------------------------------------ what is said there

const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
/// (What begins with `=` is said as often as it comes, by whoever says it: a number, a question that is always the same.)
pub const LINES: &[Line] = &[
    // ---- whoever says the numbers
    l(Head, "=one", Any, "One."), l(Head, "=two", Any, "Two."), l(Head, "=three", Any, "Three."), l(Head, "=four", Any, "Four."), l(Head, "=five", Any, "Five."), l(Head, "=six", Any, "Six."),
    l(Head, "=seven", Any, "Seven."), l(Head, "=eight", Any, "Eight."), l(Head, "=nine", Any, "Nine."), l(Head, "=ten", Any, "Ten."), l(Head, "=eleven", Any, "Eleven."),
    l(Head, "=what are you called", Any, "And what are you called?"),
    l(Head, "the light", Any, "Look at the light. And shut one eye, please."),
    l(Head, "the light", Fond, "Look at the light. And shut one eye, please. Whichever you like less."),
    l(Head, "the light", Exact, "At the light, please. And one eye shut. One, of the two."),
    l(Head, "the light", Soft, "Look at the light. It does you no harm, it is only a light. And shut one eye, please."),
    l(Head, "the light, again", Any, "At the light, please. And shut one eye. You may choose which."),
    l(Head, "the light, again", Sour, "Light. Eye. Please."),
    l(Head, "the light, last", Any, "Shut one eye, please. Otherwise it is the one that you are looking with."),
    l(Head, "the light, last", Soft, "Please, {name}. Choose one. It is worse if one has not chosen."),
    l(Head, "then that one", Any, "Then that one."),
    l(Head, "then that one", Exact, "Not chosen. Then it is the one she looks with. Noted."),
    l(Head, "to sleep", Any, "To sleep, then. Eleven, without a question."),
    l(Head, "to sleep", Soft, "Sleep. I'll count quietly."),
    l(Head, "eleven", Any, "Eleven. That was today, then."),
    l(Head, "eleven", Fond, "Eleven. And the last is always the scales. I'd so like it to be something else, for once."),
    l(Head, "eleven", Exact, "Eleven of eleven. None dropped."),
    l(Head, "and the other", Any, "And now the other one, please."),
    l(Head, "and the other", Soft, "And the other. Then you need not look any more."),
    l(Head, "blank", Any, "Blank. One. Good."),
    l(Head, "blank", Exact, "Blank, first quality. Eleven coins at the Store."),
    l(Head, "blank", Fond, "Blank. And not a scratch on it. One does take a pride in that."),
    l(Head, "blank", Soft, "Blank. Good. Shut its eyes, somebody."),
    l(Head, "follows", Any, "Look, it follows."),
    l(Head, "follows", Exact, "Somebody she knows. Yes. It follows. Six degrees out."),
    l(Head, "back again", Any, "Back again. The other way round, please."),
    l(Head, "back again", Fond, "So there you are again. Let us see whether they are all still there."),
    l(Head, "nobody in it", Any, "And nobody in it."),
    l(Head, "nobody in it", Sour, "Empty. Who is to have the lid?"),
    l(Head, "next", Any, "Next, please."),
    l(Head, "next", Fond, "The next one. Eleven more. I never tire of them."),
    l(Head, "next", Soft, "Is there one more? There is always one more."),
    l(Head, "not here", Any, "Not here. Only a stop."),
    l(Head, "not here", Exact, "Nothing goes over here. A hundred and four beats. You may look."),
    l(Head, "helped", Any, "Like this, then."), l(Head, "helped", Soft, "I did ask three times."),
    l(Head, "here for you", Any, "Somebody is standing there who would like to ask you themselves."),
    l(Head, "did not come", Any, "They were going to come. We'll do it without them."),
    l(Owner, "asks her", Any, "Shut one eye, {name}. Go on. I'm here."),
    l(Owner, "asks her", Any, "Would you do that for me, {name}? You'll still see me."),
    l(Owner, "asks her", Any, "It's only one eye, {name}. I have asked them."),
    // ---- the one who is in the cup: from her fifth on there is less of her at every answer
    l(Victim, "for you", Any, "For you. Which one do you want?"),
    l(Victim, "for you", Proud, "Since it is you who asks."),
    l(Victim, "for you", Fights, "Look at me while I shut it, then."),
    l(Victim, "will not", Any, "I'd rather keep them both open."),
    l(Victim, "will not", Fights, "I am not shutting anything! I want to see what you do!"),
    l(Victim, "does it", Any, "Like this? The left one?"),
    l(Victim, "does it", Pleads, "I have shut it. Is that right? Please say when I may open it again."),
    l(Victim, "does it", Bargains, "One eye. That is one. You don't need the other one too, then."),
    l(Victim, "does it", Talks, "One winks, doesn't one. One winks at the baker. I never knew that it was good for anything."),
    l(Victim, "does it", Warns, "Don't choose! If you choose, they say that you wanted it!"),
    l(Victim, "does it", Proud, "Very well. The left. I never cared for it."),
    l(Victim, "does it", Fights, "There! And now what?"),
    l(Victim, "both at once", Any, "I can see myself. I am looking at.. that is me, with one eye shut."),
    l(Victim, "both at once", Talks, "Now I see the lamp twice. And her over there twice. And in the middle there is me, and I look dreadful."),
    l(Victim, "both at once", Pleads, "I'm looking out of that brass. Please, it is so narrow in there, one can hardly turn one's eyes."),
    l(Victim, "both at once", Numb, "There is one of me here, and one of me there."),
    l(Victim, "called", Any, "{name}."),
    l(Victim, "called", Pleads, "{name}. I am called {name}. Write it down, please."),
    l(Victim, "called", Proud, "{name}. It is on the zinc, if you can read."),
    l(Victim, "called", Talks, "{name}. After an aunt. After somebody's aunt."),
    l(Victim, "called", Bargains, "{name}. And if I say it every time, do I keep it?"),
    l(Victim, "called", Fights, "{name}! And you are not getting that one!"),
    l(Victim, "called", Warns, "{name}. Remember it for me, one of you! {name}!"),
    l(Victim, "called", Numb, "{name}, I think."),
    l(Victim, "called", Any, "You have asked me that. {name}."),
    l(Victim, "called", Any, "Still {name}."),
    l(Victim, "called, less", Any, "It is.. {name}. Isn't it?"),
    l(Victim, "called, less", Any, "I had it just now."),
    l(Victim, "called, less", Pleads, "Don't tell me. It begins with.. please don't tell me."),
    l(Victim, "called, less", Proud, "One does not forget that. It will come."),
    l(Victim, "called, less", Talks, "Something with an a in it. There was a bicycle. No. The bicycle has gone as well."),
    l(Victim, "who said that", Any, "Who said that?"),
    l(Victim, "who said that", Any, "That was my name. Somebody has my name."),
    l(Victim, "who said that", Numb, "Oh. She knows it."),
    // ---- from the cloth
    l(Second, "called, first there", Any, "{name}."),
    l(Second, "called, first there", Pleads, "{name}. I'm down here. I'm down here!"),
    l(Second, "called, first there", Proud, "{name}. And would you kindly stop asking her. She does not know any more."),
    l(Second, "called, there", Any, "{name}."),
    l(Second, "called, there", Any, "Here. {name}. Here."),
    l(Second, "called, there", Pleads, "{name}. Don't leave the others up there. Please, bring me the others."),
    l(Second, "called, there", Talks, "{name}. Now the kitchen is here. It is quite warm, with the kitchen."),
    l(Second, "called, there", Bargains, "{name}. All of them, please. I'd like to have all of them, or none."),
    l(Second, "called, there", Fights, "{name}! Still! In here as well!"),
    l(Second, "called, there", Warns, "{name}. It goes on in here! Tell them that it goes on!"),
    l(Second, "called, there", Numb, "{name}. It is small in here."),
    l(Second, "called, there", Proud, "I have told you four times."),
    l(Second, "moves it", Any, "I can turn it. I can look where I like."),
    l(Second, "moves it", Pleads, "I can move it. Is that all there is that I can move?"),
    l(Second, "moves it", Talks, "How large they all are. How large a table is, from down here."),
    l(Second, "not dark", Any, "It does not get dark. It's me that it comes from."),
    l(Second, "not dark", Talks, "Those are my hands. From the inside. One has never seen that."),
    l(Second, "her", Any, "That is her. I'd know her anywhere. I do know her anywhere."),
    l(Second, "her", Proud, "I would rather not look at her. It looks by itself."),
    l(Second, "her", Pleads, "Take her away. It hurts to look, and it won't stop looking."),
    l(Second, "back again", Any, "Am I going home?"),
    l(Second, "back again", Proud, "I was just beginning to see what it was good for."),
    l(Second, "back again", Pleads, "Not dropped. You won't drop one, will you?"),
    // ---- and home again
    l(Victim, "called, home", Any, "{name}. I am.. {name}! {name}!"),
    l(Victim, "called, home", Pleads, "{name}. That's me. Isn't it? It is me."),
    l(Victim, "called, home", Proud, "{name}. As I have been telling you."),
    l(Victim, "called, home", Numb, "{name}. So that is where it was."),
    l(Victim, "called, again", Any, "{name}."),
    l(Victim, "called, again", Talks, "{name}. And now there is the street again. And the boat. Was there always a boat?"),
    l(Victim, "home", Any, "How large it is in here."),
    l(Victim, "home", Talks, "One could walk about in here. Shall I ever fill all that?"),
    l(Victim, "home", Numb, "It echoes."),
    // ---- whoever is next, or works there
    l(Watcher, "saw that", Any, "She is still moving her lips. Do you see? There is nobody in there, and she's moving her lips."),
    l(Watcher, "saw that", Warns, "Think of something else! When it draws, think of something that isn't yours!"),
    l(Watcher, "saw that", Talks, "Eleven. I'm trying to find eleven of my own. I keep getting nine."),
    l(Watcher, "saw that", Bargains, "Could one be left out? The third one? Nobody needs to know about the third one."),
    l(Watcher, "saw that", Pleads, "I don't want to be as small as that."),
    l(Watcher, "saw that", Numb, "Eleven beads. One could put them round one's neck."),
    l(Staff, "eleven of them", Any, "Count its fingers. Go on. And then count them again."),
    l(Staff, "eleven of them", Sour, "It keeps one back. Not every time. I have told them, and they say, does the lamp burn?"),
    l(Staff, "eleven of them", Soft, "I look at the sheet too long. I know somebody's garden now that I've never been in."),
    l(Staff, "eleven of them", Fond, "They all have a kitchen. Eleven days, and there is always a kitchen among them."),
    l(Staff, "eleven of them", Exact, "Four beats to a bead. It has not been late since I came here."),
    l(Staff, "eleven of them", Keen, "You can put your hand in between. Then it is your day that's on the sheet. I've done it."),
];
