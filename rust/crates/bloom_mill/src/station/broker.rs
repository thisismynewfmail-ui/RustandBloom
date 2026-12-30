//! The broker. Everything that has been taken off somebody in the row comes past it, and is judged. A fan of ribs as wide as a barn door stands behind it, hung with the numbers of all those
//! who have been here before; under three balls of brass, behind a row of bars that go up and down, sits a head. It has six thin arms, with sleeves over the sleeves and cuffs of paper, as clerks have them; one has a lens, one a lamp, two have
//! tongs, one has a stamp and one the string. A strap of leather fetches it one thing after the other from the belt. It holds each to the light; it says what it is, and what it is worth; it
//! lays it in the pan; ties a string round it, with a number; and then each goes its way. There are seven of those, and one of them is under its chin, and has teeth.
//!
//! `in.1`: the belt with the things. `Thing::to`: 1 the Store (`out.1`: a small lift, up the wall), 2 the toad (money), 3 the stove (paper), 4 the crate (whatever is only kept), 5 the shelf of whoever works
//! there, behind a curtain, 6 upstairs again (`out.6`: a head is somebody, and is hoisted there on a cushion), 7 the mouth in the desk (`out.7`). 2 to 5 stay in here.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::Stuff;
use crate::rig::{Cord, Join, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const MAKE: Make = Make {
    id: "broker",
    name: "the broker",
    sort: Sort::Station,
    room: [4.6, 4.4, 4.4],
    options: &[
        Choice { id: "piece", name: "Piece by piece", about: "Each is held to the light, named, weighed, and given its number.", takes: takes::LOAD },
        Choice { id: "heap", name: "In a heap", about: "All of it into the riddle, and what it comes to by the pound.", takes: takes::LOAD },
        Choice { id: "aloud", name: "Read aloud", about: "Whatever has writing on it is read out. Not always to the end.", takes: takes::LOAD },
        Choice { id: "whose", name: "Whose is this?", about: "It is held up before the whole row, and somebody has to say.", takes: takes::LOAD },
        Choice { id: "back", name: "Back upstairs", about: "The strings are cut, the numbers rubbed out, and all of it goes up again.", takes: takes::LOAD },
    ],
    build,
    habit,
    score,
    view: [1.85, 14.0, 6.0, 7.0],
};

// ------------------------------------------------------------------------------------------------ where everything is

/// How high the desk is; the end of the neck of whoever runs it.
const DESK: f32 = 1.02;
const NECK: P3 = [0.0, 1.50, 0.70];
/// The belt of the works comes in here, and ends there.
const BELT: P3 = [2.30, 0.80, 1.95];
const STOP: f32 = 1.62;
/// What is large is held back here. The belt does so many metres a second, and they lie so far apart on it.
const HOLDS: f32 = 1.93;
const RUNS: f32 = 0.95;
const APART: f32 = 0.42;
/// Where the strap comes out from under the desk; and where it lays down what it has brought.
const ROOT: P3 = [0.52, 0.955, 0.86];
const LAID: P3 = [0.44, 1.030, 0.34];
/// How long the strap is, if all of it is out, and in how many pieces.
const STRAP: f32 = 2.35;
const LINKS: usize = 16;
/// Where a thing is held to the light; where it gets its string.
const HELD: P3 = [0.07, 1.50, 0.08];
const TIED: P3 = [-0.36, 1.035, 0.16];
/// The balance: where its beam turns, how long an arm of it is, how far down the pans hang.
const BEAM: P3 = [0.0, 2.56, 0.12];
const ARM: f32 = 0.66;
const PAN: f32 = 1.10;
/// The six arms: at which side, how high, how far out they are fastened.
const ARMS: [(&str, f32, f32); 6] = [("light", 1.0, 2.04), ("take", 1.0, 1.72), ("cord", 1.0, 1.40), ("glass", -1.0, 2.04), ("turn", -1.0, 1.72), ("stamp", -1.0, 1.40)];
const OUT: f32 = 0.64;
const BEHIND: f32 = 1.02;
/// The ways out. The lift, and how far it goes up; the toad; the stove, and its door; the crate; the shelf with the curtain; the cushion, and how far it goes; the mouth in the desk.
const LIFT: P3 = [-1.16, 1.12, 1.16];
const UP: f32 = 1.85;
const TOAD: P3 = [0.90, DESK, 0.26];
const STOVE: P3 = [1.66, 0.0, 0.44];
const DOOR: P3 = [1.40, 0.66, 0.30];
const CRATE: P3 = [-1.66, 0.0, 0.24];
const SHELF: P3 = [-1.78, 1.56, 1.14];
const CUSHION: P3 = [-1.28, 1.02, 0.74];
const GOES: f32 = -0.77;
const RISES: f32 = 1.60;
const MAW: P3 = [0.0, 0.52, 0.03];
/// Rows of numbers in the fan; and the three balls over it all.
const ROWS: [&str; 5] = ["row0", "row1", "row2", "row3", "row4"];
const FAN: P3 = [0.0, 1.74, 1.44];
const BALLS: [(&str, P3); 3] = [("ball0", [-0.33, 3.30, 0.10]), ("ball1", [0.33, 3.30, 0.10]), ("ball2", [0.0, 3.02, 0.10])];
/// The riddle hangs here.
const RIDDLE: P3 = [-0.80, 1.40, 0.30];
/// The strings with a number on: so many are under way at once.
const TAGS: [&str; 4] = ["tag0", "tag1", "tag2", "tag3"];

struct Dress { sleeve: Stuff, over: Stuff, bone: Stuff, brass: Stuff, steel: Stuff, desk: Stuff, felt: Stuff, wood: Stuff, paper: Stuff, lamp: Stuff, light: [f32; 3], ball: Stuff, hide: Stuff, cloth: Stuff }
fn dress(s: &Spec) -> Dress {
    let black = s.house == 1;
    let v = s.variant as usize % 3;
    Dress {
        sleeve: S::SHELL.dyed([0xC9BC98, 0xB8C4BE, 0xD0B49A][v], 0.8).lit(if black { 0.70 } else { 0.92 }).polish(0.0),
        over: S::HIDE.dyed(if black { 0x3C4650 } else { [0x28402F, 0x40242A, 0x2A3350][v] }, 0.92).lit(if black { 0.9 } else { 1.05 }).polish(0.0),
        bone: if black { S::BLACK_IRON } else { S::BONE },
        brass: if black { throat::clean(S::STEEL, 0.02) } else { throat::clean(S::BRASS, 0.05).lit(1.12) },
        steel: if black { S::STEEL.lit(1.2) } else { throat::clean(S::STEEL, 0.03) },
        desk: if black { S::PLATE_DARK } else { [S::ENAMEL_GREEN, S::ENAMEL_RED, S::ENAMEL][v] },
        felt: S::HIDE.dyed([0x2E4A38, 0x3A2430, 0x2C3448][v], 0.9).lit(if black { 0.75 } else { 0.95 }).polish(0.0),
        wood: if black { S::BLACK_IRON.lit(1.6) } else { S::HIDE.dyed(0x9A6A40, 0.5).lit(1.15) },
        paper: if black { S::SHELL.dyed(0xB8C0C4, 0.7).lit(0.86) } else { S::SHELL.dyed(0xE0D2AE, 0.8).lit(0.94) },
        lamp: if black { S::LAMP_COLD } else { S::LAMP_AMBER },
        light: if black { [0.62, 0.82, 1.0] } else { [1.0, 0.80, 0.50] },
        ball: if black { S::OIL.lit(1.6) } else { S::BRASS.rust(0.06, 6.0).lit(1.15) },
        hide: S::HIDE.lit(if black { 0.60 } else { 0.95 }),
        cloth: S::HIDE.dyed([0x5A1C1C, 0x27343C, 0x3E2A14][v], 0.95).lit(if black { 0.8 } else { 1.1 }).polish(0.0),
    }
}

// ------------------------------------------------------------------------------------------------ how it is made

fn build(k: &mut Bench, s: &Spec) {
    idle::build(k);
    let z = dress(s);
    desk(k, s, &z);
    fan(k, s, &z);
    // (what the hands go to is made before them)
    ways(k, s, &z);
    balance(k, &z);
    riddle(k, &z);
    strap(k, &z);
    booth(k, s, &z);
    arms(k, s, &z);
    strings(k, &z);
    k.socket("in.1", BELT, [-1.0, 0.0, 0.0]);
    k.socket("out.1", [LIFT[0], LIFT[1] + UP + 0.10, LIFT[2] + 0.10], [0.0, 1.0, 0.0]);
    k.socket("out.2", TOAD, [0.0, 1.0, 0.0]);
    k.socket("out.3", DOOR, [1.0, 0.0, 0.0]);
    k.socket("out.4", [CRATE[0], 0.40, CRATE[2]], [0.0, -1.0, 0.0]);
    k.socket("out.5", SHELF, [0.0, 0.0, 1.0]);
    k.socket("out.6", [CUSHION[0] + GOES, CUSHION[1] + RISES + 0.10, CUSHION[2]], [0.0, 1.0, 0.0]);
    k.socket("out.7", [0.0, 0.03, 1.30], [0.0, -1.0, 0.0]);
    k.block([0.0, 0.0, 0.55], [2.2, 2.2, 1.05]);
    k.block([STOVE[0], 0.0, STOVE[2] + 0.10], [0.80, 2.2, 0.75]);
    k.block([CRATE[0], 0.0, CRATE[2]], [0.70, 0.60, 0.54]);
    k.block([1.96, 0.0, 1.95], [0.70, 0.85, 0.50]);
    k.block([-1.5, 0.0, 1.10], [1.0, 2.2, 0.55]);
}
/// A ring round an axis along z.
fn hoop(k: &mut Bench, at: P3, r: f32, thick: f32, n: usize, sides: usize, m: Stuff) {
    let ring: Vec<(Vec3, f32)> = (0..=n).map(|i| { let a = (i as f32 + 0.5) / n as f32 * TAU; (Vec3::from(at) + Vec3::new(a.cos() * r, a.sin() * r, 0.0), thick) }).collect();
    k.gut(&ring, sides, m);
}
/// The same, lying flat.
fn rim(k: &mut Bench, at: P3, r: f32, thick: f32, n: usize, sides: usize, m: Stuff) {
    let ring: Vec<(Vec3, f32)> = (0..=n).map(|i| { let a = (i as f32 + 0.5) / n as f32 * TAU; (Vec3::from(at) + Vec3::new(a.cos() * r, 0.0, a.sin() * r), thick) }).collect();
    k.gut(&ring, sides, m);
}

// ---- the desk, and the mouth in it

fn desk(k: &mut Bench, s: &Spec, z: &Dress) {
    // ---- two pedestals and a top; between them, where others have their knees, it has teeth
    for x in [-1.0f32, 1.0] {
        k.stand([x * 0.76, 0.0, 0.42], [0.72, DESK - 0.05, 0.76], z.desk).panel(F::Front, 0.07).panel(F::Sides, 0.07);
        // a rib up each corner of it, that bears the top like a hand
        for (a, b) in [(0.37f32, 0.035f32), (1.13, 0.035)] { k.gut(&[(Vec3::new(x * a, 0.0, b), 0.050), (Vec3::new(x * (a + 0.012), 0.22, b - 0.012), 0.030), (Vec3::new(x * (a + 0.020), 0.70, b - 0.016), 0.026), (Vec3::new(x * (a - 0.020), DESK - 0.05, b - 0.004), 0.042)], 6, z.bone); }
        for y in [0.30f32, 0.56, 0.80] { k.tube([x * 0.60, y, 0.040], [x * 0.60, y, 0.012], 0.016, 7, z.brass); }
    }
    k.cube([0.0, 0.40, 0.76], [0.82, 0.80, 0.06], S::OIL);
    k.cube([0.0, DESK - 0.025, 0.40], [2.36, 0.050, 0.84], z.wood);
    k.cube([-0.10, DESK + 0.002, 0.28], [1.20, 0.010, 0.44], z.felt);
    for (a, b) in [([-1.18f32, DESK - 0.004, -0.018f32], [1.18f32, DESK - 0.004, -0.018f32])] { k.beam(a, b, 0.024, 0.040, z.brass); }
    // ---- the mouth: gums of iron, teeth of bone, and it goes down behind them into the dark
    k.cube([0.0, 0.12, 0.40], [0.80, 0.24, 0.70], S::OIL);
    k.part("maw.low", [0.0, 0.22, MAW[2]], |k| {
        k.gut(&[(Vec3::new(-0.385, 0.030, 0.040), 0.034), (Vec3::new(-0.20, 0.000, -0.010), 0.040), (Vec3::new(0.0, -0.010, -0.022), 0.044), (Vec3::new(0.20, 0.000, -0.010), 0.040), (Vec3::new(0.385, 0.030, 0.040), 0.034)], 7, S::IRON);
        k.teeth([-0.33, 0.030, 0.010], [0.33, 0.030, 0.010], [0.0, 1.0, -0.06], 9, 0.105, z.bone);
    });
    k.part("maw.top", [0.0, 0.66, MAW[2]], |k| {
        k.gut(&[(Vec3::new(-0.385, 0.10, 0.040), 0.036), (Vec3::new(-0.22, 0.045, -0.008), 0.044), (Vec3::new(0.0, 0.030, -0.020), 0.048), (Vec3::new(0.22, 0.045, -0.008), 0.044), (Vec3::new(0.385, 0.10, 0.040), 0.036)], 7, S::IRON);
        k.cube([0.0, 0.17, 0.022], [0.76, 0.22, 0.030], z.desk);
        k.teeth([-0.33, 0.004, 0.006], [0.33, 0.004, 0.006], [0.0, -1.0, -0.06], 10, 0.095, z.bone);
    });
    // ---- on the desk: a book nobody has ever closed, an ink pad, a bell
    k.cube([0.02, DESK + 0.018, 0.13], [0.42, 0.024, 0.26], z.hide);
    for x in [-1.0f32, 1.0] { k.hull([[0.02 + x * 0.004, DESK + 0.030, 0.014], [0.02 + x * 0.195, DESK + 0.030, 0.014], [0.02 + x * 0.195, DESK + 0.030, 0.246], [0.02 + x * 0.004, DESK + 0.030, 0.246], [0.02 + x * 0.004, DESK + 0.040, 0.014], [0.02 + x * 0.195, DESK + 0.052, 0.014], [0.02 + x * 0.195, DESK + 0.052, 0.246], [0.02 + x * 0.004, DESK + 0.040, 0.246]].map(|p| [p[0], p[1], p[2]]), z.paper).draw(F::Top, |t, d| for v in (1..t.h - 1).step_by(2) { let n = d.int(1, t.w - 2); for u in 1..n { t.put(u, v, [52, 42, 38, 255]); } }); }
    k.cube([-0.62, DESK + 0.014, 0.10], [0.13, 0.020, 0.10], z.steel);
    k.cube([-0.62, DESK + 0.026, 0.10], [0.11, 0.008, 0.08], S::HIDE.dyed(0x5A1020, 0.9));
    k.lathe([0.66, DESK, 0.10], [0.0, 1.0, 0.0], &[[0.050, 0.0], [0.050, 0.008], [0.042, 0.030], [0.016, 0.046]], 10, z.brass);
    k.part("bell", [0.66, DESK + 0.046, 0.10], |k| { k.tube([0.0; 3], [0.0, 0.016, 0.0], 0.008, 6, z.steel); });
    let _ = s;
}

// ---- the fan with the numbers

fn fan(k: &mut Bench, s: &Spec, z: &Dress) {
    let c = Vec3::from(FAN);
    // ---- what it grows out of: a pelvis, behind the desk
    k.gut(&[(Vec3::new(0.0, 0.0, 1.30), 0.14), (Vec3::new(0.0, 0.40, 1.34), 0.085), (Vec3::new(0.0, 1.00, 1.36), 0.080), (Vec3::new(0.0, 1.50, 1.42), 0.13), (Vec3::new(0.0, 1.80, 1.46), 0.07)], 8, z.bone);
    k.both(|k| { k.gut(&[(Vec3::new(0.02, 1.50, 1.42), 0.09), (Vec3::new(0.26, 1.46, 1.44), 0.080), (Vec3::new(0.46, 1.62, 1.46), 0.055), (Vec3::new(0.40, 1.84, 1.46), 0.040), (Vec3::new(0.16, 1.92, 1.46), 0.030)], 7, z.bone); });
    // ---- the ribs, that spread: eleven of them, and none like the next
    let n = 11;
    for i in 0..n {
        let a = (8.0 + 164.0 * i as f32 / (n - 1) as f32).to_radians();
        let long = 1.62 + 0.10 * (1.0 - (i as f32 / 5.0 - 1.0).powi(2));
        let p = |r: f32, o: f32, q: f32| c + Vec3::new(a.cos() * r - a.sin() * o, a.sin() * r + a.cos() * o, q);
        let w = k.dice.range(-0.03, 0.03);
        k.gut(&[(p(0.10, 0.0, 0.0), 0.050), (p(0.50, w * 0.6, -0.02), 0.036), (p(1.05, w, -0.035), 0.028), (p(long, 0.0, -0.02), 0.018), (p(long + 0.16, -w * 0.8, -0.055), 0.003)], 6, z.bone.lit(1.15));
    }
    // wires from rib to rib, five rows, and on them the numbers. Every one of those was tied to something
    for (r, name) in ROWS.into_iter().enumerate() {
        let rad = 0.66 + 0.225 * r as f32;
        let at = |a: f32| c + Vec3::new(a.cos() * rad, a.sin() * rad, -0.045);
        let wire: Vec<(Vec3, f32)> = (0..=22).map(|i| (at((8.0 + 164.0 * i as f32 / 22.0).to_radians()), 0.0040)).collect();
        k.gut(&wire, 4, z.steel);
        let many = 12 + 5 * r;
        k.part(name, FAN, |k| for i in 0..many {
            let a = (12.0 + 156.0 * (i as f32 + k.dice.range(0.2, 0.8)) / many as f32).to_radians();
            let q = Vec3::new(a.cos() * rad, a.sin() * rad, -0.060 - 0.006 * (i % 3) as f32);
            let (w, h) = (k.dice.range(0.076, 0.100), k.dice.range(0.112, 0.150));
            let tilt = k.dice.range(-13.0, 13.0);
            let m = if i * 7 % 23 == 3 { S::ENAMEL_RED.lit(1.1) } else if i * 5 % 17 == 2 { z.paper.lit(0.72) } else { z.paper };
            k.within(Affine3A::from_translation(q) * Affine3A::from_rotation_z(f32::to_radians(tilt)), |k| {
                k.cube([0.0, -h * 0.5 - 0.022, 0.0], [w, h, 0.004], m).draw(F::Front, |t, d| { let v = t.h / 2; for u in 0..t.w { if d.chance(0.75) { t.put(u, v, [60, 40, 36, 255]); } } });
                k.tube([0.0, -0.030, 0.0], [0.0, 0.004, 0.0], 0.0028, 4, z.hide);
            });
        });
    }
    if s.variant == 2 {
        // (in one of them somebody has hung a photograph, and nobody has taken it down)
        k.cube_r([0.52, 2.62, 1.352], [0.15, 0.19, 0.010], [0.0, 0.0, 5.0], z.wood).inlay(F::Front, 0.032, S::SHELL.lit(0.7));
    }
}

// ---- where everything goes

fn ways(k: &mut Bench, s: &Spec, z: &Dress) {
    // ---- 1: a small lift, with a cushion, up to the Store. It has a bell of its own
    for x in [-0.17f32, 0.17] { k.gut(&[(Vec3::new(LIFT[0] + x, 0.0, LIFT[2] + 0.17), 0.045), (Vec3::new(LIFT[0] + x, 0.5, LIFT[2] + 0.16), 0.024), (Vec3::new(LIFT[0] + x, 2.6, LIFT[2] + 0.16), 0.022), (Vec3::new(LIFT[0] + x * 0.8, 3.42, LIFT[2] + 0.12), 0.028)], 6, z.bone); k.tube([LIFT[0] + x * 0.8, 0.80, LIFT[2] + 0.125], [LIFT[0] + x * 0.8, 3.36, LIFT[2] + 0.125], 0.010, 5, z.steel); }
    k.tube([LIFT[0] - 0.17, 3.42, LIFT[2] + 0.10], [LIFT[0] + 0.17, 3.42, LIFT[2] + 0.10], 0.050, 9, S::IRON);
    let lift = k.part("lift", LIFT, |k| {
        k.cube([0.0, -0.030, 0.0], [0.40, 0.024, 0.32], z.wood);
        k.loft(&[([0.0, -0.018, 0.0], [0.35, 0.28], 3.2), ([0.0, 0.006, 0.0], [0.37, 0.30], 2.8), ([0.0, 0.026, 0.0], [0.31, 0.24], 2.6)], [0.0, 1.0, 0.0], 10, z.cloth);
        for x in [-0.185f32, 0.185] { for q in [-0.14f32, 0.12] { k.tube([x, -0.03, q], [x * 0.98, 0.46, q * 0.9], 0.0075, 5, z.brass); } }
        rim(k, [0.0, 0.47, 0.0], 0.19, 0.010, 12, 4, z.brass);
        for x in [-0.136f32, 0.136] { k.cube([x, 0.10, 0.130], [0.05, 0.14, 0.05], S::IRON); }
    });
    k.cable("lift.rope", (0, [LIFT[0], 3.40, LIFT[2] + 0.02]), (lift, [0.0, 0.47, 0.0]), 1.9, 0.0065, S::HIDE);
    // ---- 2: a toad of cast iron. It takes money, and nothing else, and has never given any back
    k.part("toad", TOAD, |k| {
        let iron = if s.house == 1 { S::OIL.lit(1.5) } else { S::BLACK_IRON.lit(1.35).rust(0.12, 4.0) };
        k.loft(&[([0.0, 0.055, 0.135], [0.15, 0.10], 2.4), ([0.0, 0.085, 0.070], [0.27, 0.17], 2.5), ([0.0, 0.092, -0.010], [0.29, 0.18], 2.4), ([0.0, 0.085, -0.085], [0.24, 0.13], 2.4), ([0.0, 0.068, -0.135], [0.17, 0.075], 2.4)], [0.0, 0.0, -1.0], 10, iron);
        for x in [-1.0f32, 1.0] {
            k.gut(&[(Vec3::new(x * 0.10, 0.09, 0.05), 0.045), (Vec3::new(x * 0.175, 0.06, 0.03), 0.038), (Vec3::new(x * 0.165, 0.016, -0.05), 0.022), (Vec3::new(x * 0.170, 0.010, -0.115), 0.012)], 6, iron);
            k.gut(&[(Vec3::new(x * 0.09, 0.07, -0.07), 0.030), (Vec3::new(x * 0.120, 0.020, -0.095), 0.020), (Vec3::new(x * 0.105, 0.010, -0.140), 0.010)], 5, iron);
        }
        // the head goes back on a hinge, and there is a mouth as wide as the toad
        k.part("toad.top", [0.0, 0.105, -0.035], |k| {
            k.loft(&[([0.0, 0.010, 0.030], [0.22, 0.06], 2.4), ([0.0, 0.018, -0.040], [0.25, 0.085], 2.4), ([0.0, 0.004, -0.110], [0.19, 0.050], 2.4)], [0.0, 0.0, -1.0], 9, iron);
            for x in [-0.068f32, 0.068] { k.lathe([x, 0.040, -0.040], [x * 1.2, 0.8, -0.5], &[[0.036, -0.02], [0.038, 0.012], [0.024, 0.032]], 8, iron); }
            k.part("toad.eye", [0.0, 0.066, -0.066], |k| { for x in [-0.080f32, 0.080] { k.lathe([x, 0.0, 0.0], [x * 1.2, 0.8, -0.5], &[[0.020, -0.01], [0.021, 0.006], [0.010, 0.016]], 7, if s.house == 1 { S::LAMP_COLD.lit(0.8) } else { S::LAMP_RED.lit(0.8) }); } });
        });
    });
    // ---- 3: a stove. It draws its breath before one opens it
    k.lathe([STOVE[0], 0.0, STOVE[2]], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.19, 0.04], [0.15, 0.12], [0.25, 0.30], [0.31, 0.52], [0.30, 0.72], [0.22, 0.92], [0.16, 1.00], [0.18, 1.04]], 12, S::BLACK_IRON.soot(-0.4).lit(1.2));
    for i in 0..4 { let a = i as f32 * FRAC_PI_2 + 0.78; k.gut(&[(Vec3::new(STOVE[0] + a.cos() * 0.15, 0.14, STOVE[2] + a.sin() * 0.15), 0.030), (Vec3::new(STOVE[0] + a.cos() * 0.27, 0.10, STOVE[2] + a.sin() * 0.27), 0.022), (Vec3::new(STOVE[0] + a.cos() * 0.29, 0.0, STOVE[2] + a.sin() * 0.29), 0.034)], 5, S::IRON); }
    for y in [0.36f32, 0.86] { rim(k, [STOVE[0], y, STOVE[2]], if y < 0.5 { 0.275 } else { 0.255 }, 0.012, 14, 4, z.brass); }
    k.main_pipe(&[[STOVE[0], 1.03, STOVE[2]], [STOVE[0], 2.30, STOVE[2]], [STOVE[0] + 0.12, 2.75, STOVE[2] + 0.45], [STOVE[0] + 0.12, 3.70, STOVE[2] + 0.62]], 0.085, S::IRON);
    k.part("lung", [STOVE[0], 1.62, STOVE[2]], |k| { k.loft(&[([0.0, -0.17, 0.0], [0.17, 0.17], 2.2), ([0.0, -0.08, 0.0], [0.27, 0.27], 2.3), ([0.0, 0.06, 0.0], [0.28, 0.28], 2.3), ([0.0, 0.17, 0.0], [0.17, 0.17], 2.2)], [0.0, 1.0, 0.0], 9, if s.house == 1 { S::HOSE } else { S::GULLET }); });
    // (the door: it looks to the desk, and has a pane of mica)
    k.turned(DOOR, [0.0, 50.0, 0.0], |k| {
        k.cube([DOOR[0], DOOR[1], DOOR[2] + 0.030], [0.33, 0.34, 0.10], S::BLACK_IRON.lit(1.2));
        k.cube([DOOR[0], DOOR[1], DOOR[2] - 0.022], [0.26, 0.27, 0.012], S::MOLTEN);
        k.part("door", [DOOR[0] + 0.14, DOOR[1], DOOR[2] - 0.036], |k| {
            k.cube([-0.14, 0.0, 0.0], [0.29, 0.30, 0.018], S::BLACK_IRON.lit(1.35)).draw(F::Front, |t, _| { t.frame(0, 1.0); for u in 2..t.w - 2 { for v in 3..t.h - 3 { if u % 3 != 1 { t.put(u, v, [236, 120, 34, crate::paint::shine(0.6)]); } } } });
            k.tube([-0.255, 0.0, -0.008], [-0.255, 0.0, -0.045], 0.014, 6, z.brass);
        });
    });
    k.lamp([DOOR[0] - 0.22, DOOR[1] + 0.02, DOOR[2] - 0.20], [1.0, 0.46, 0.14], 1.7);
    // ---- 4: a crate with straw, for whatever is only to be kept
    let c = CRATE;
    k.cube([c[0], 0.04, c[2]], [0.62, 0.05, 0.46], z.wood);
    for y in [0.13f32, 0.26, 0.39] { for q in [-1.0f32, 1.0] { k.cube([c[0], y, c[2] + q * 0.225], [0.64, 0.10, 0.022], z.wood); k.cube([c[0] + q * 0.31, y, c[2]], [0.022, 0.10, 0.43], z.wood); } }
    for (x, q) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { k.beam([c[0] + x * 0.285, 0.02, c[2] + q * 0.200], [c[0] + x * 0.285, 0.45, c[2] + q * 0.200], 0.035, 0.035, z.wood); }
    let straw = S::HIDE.dyed(0xC9A050, 0.9).lit(1.2).polish(0.0);
    k.cube([c[0], 0.17, c[2]], [0.58, 0.20, 0.41], straw);
    for _ in 0..26 { let (x, q, a) = (k.dice.range(-0.26, 0.26), k.dice.range(-0.18, 0.18), k.dice.range(0.0, TAU)); let o = Vec3::new(a.cos() * 0.09, k.dice.range(0.02, 0.09), a.sin() * 0.09); k.beam([c[0] + x, 0.265, c[2] + q], [c[0] + x + o.x, 0.265 + o.y, c[2] + q + o.z], 0.006, 0.006, straw); }
    k.part("lid", [c[0], 0.455, c[2] + 0.215], |k| { for q in [-0.075f32, -0.215, -0.355] { k.cube([0.0, 0.010, q], [0.66, 0.018, 0.128], z.wood); } for x in [-0.24f32, 0.24] { k.cube([x, 0.026, -0.215], [0.05, 0.016, 0.40], z.wood); } k.cube([0.0, 0.028, -0.215], [0.17, 0.006, 0.11], z.paper).draw(F::Top, |t, _| { let (w, h) = (t.w, t.h); t.write((w - 3) / 2, (h - 5).max(0) / 2, "K", 1, [120, 24, 18, 255]); }); });
    // ---- 5: a shelf with a curtain. Nobody asks what is behind that
    let c = SHELF;
    k.cube([c[0], c[1], c[2] + 0.10], [0.46, 0.44, 0.03], z.wood);
    for y in [-0.21f32, 0.21] { k.cube([c[0], c[1] + y, c[2]], [0.48, 0.026, 0.24], z.wood); }
    for x in [-0.23f32, 0.23] { k.cube([c[0] + x, c[1], c[2]], [0.026, 0.44, 0.24], z.wood); }
    k.tube([c[0] - 0.23, c[1] + 0.185, c[2] - 0.112], [c[0] + 0.23, c[1] + 0.185, c[2] - 0.112], 0.007, 5, z.brass);
    k.gut(&[(Vec3::new(c[0] + 0.05, 0.0, c[2] + 0.16), 0.050), (Vec3::new(c[0] + 0.04, 0.55, c[2] + 0.15), 0.028), (Vec3::new(c[0], 1.15, c[2] + 0.13), 0.032), (Vec3::new(c[0], c[1] - 0.20, c[2] + 0.05), 0.050)], 6, z.bone);
    for (i, n) in ["curtain.l", "curtain.r"].into_iter().enumerate() { let x = [-1.0f32, 1.0][i]; k.part(n, [c[0] + x * 0.215, c[1] + 0.17, c[2] - 0.112], |k| for f in 0..5 { k.cube([-x * (0.021 + 0.043 * f as f32), -0.17, if f % 2 == 0 { -0.006 } else { 0.008 }], [0.046, 0.35, 0.012], z.cloth.lit(if f % 2 == 0 { 1.0 } else { 0.78 })); }); }
    // (and what keeps it there: a glove, on a spring)
    k.part("glove", [c[0], c[1] - 0.04, c[2] + 0.07], |k| { let g = S::SHELL.rust(0.02, 3.0); k.loft(&[([0.0, 0.0, 0.03], [0.055, 0.045], 2.4), ([0.0, 0.0, -0.05], [0.085, 0.042], 2.6), ([0.0, 0.0, -0.09], [0.090, 0.035], 2.8)], [0.0, 0.0, -1.0], 8, g); for f in 0..4 { let x = -0.033 + 0.022 * f as f32; k.gut(&[(Vec3::new(x, 0.004, -0.085), 0.0115), (Vec3::new(x * 1.1, 0.010, -0.125), 0.0105), (Vec3::new(x * 1.1, -0.012, -0.155), 0.0085)], 5, g); } k.gut(&[(Vec3::new(0.040, -0.008, -0.045), 0.012), (Vec3::new(0.066, -0.026, -0.080), 0.010), (Vec3::new(0.050, -0.036, -0.112), 0.008)], 5, g); });
    // ---- 6: a cushion on a runner, and at the end of that a small hoist. Whoever is somebody goes on that, and is carried up like something in a church
    let c = CUSHION;
    k.beam([c[0] + 0.12, c[1] - 0.115, c[2]], [-2.24, c[1] - 0.115, c[2]], 0.050, 0.035, S::IRON);
    let up = c[0] + GOES;
    for x in [-0.115f32, 0.115] { k.gut(&[(Vec3::new(up + x, 0.0, c[2] + 0.23), 0.040), (Vec3::new(up + x, 0.6, c[2] + 0.22), 0.021), (Vec3::new(up + x, 2.5, c[2] + 0.22), 0.019), (Vec3::new(up + x * 0.4, 3.06, c[2] + 0.16), 0.026)], 6, z.bone); }
    k.tube([up - 0.07, 3.08, c[2] + 0.13], [up + 0.07, 3.08, c[2] + 0.13], 0.046, 9, S::IRON);
    for x in [-1.42f32, -2.16] { k.gut(&[(Vec3::new(x, 0.0, c[2] + 0.02), 0.050), (Vec3::new(x, 0.45, c[2] + 0.02), 0.024), (Vec3::new(x, c[1] - 0.13, c[2]), 0.032)], 6, z.bone); }
    let cushion = k.part("cushion", c, |k| {
        k.cube([0.0, -0.075, 0.0], [0.30, 0.040, 0.26], z.wood);
        k.loft(&[([0.0, -0.055, 0.0], [0.26, 0.24], 3.0), ([0.0, -0.020, 0.0], [0.35, 0.33], 2.8), ([0.0, 0.018, 0.0], [0.26, 0.24], 2.6)], [0.0, 1.0, 0.0], 12, z.cloth.lit(1.15));
        for (x, q) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { k.gut(&[(Vec3::new(x * 0.150, -0.022, q * 0.140), 0.010), (Vec3::new(x * 0.178, -0.045, q * 0.166), 0.013), (Vec3::new(x * 0.182, -0.100, q * 0.170), 0.006)], 5, z.brass); }
        for q in [-0.08f32, 0.08] { k.tube([-0.12, -0.105, q], [0.12, -0.105, q], 0.016, 6, z.steel); }
        // (and what it hangs by: a hoop over the back of it)
        for x in [-0.115f32, 0.115] { k.gut(&[(Vec3::new(x, -0.070, 0.12), 0.012), (Vec3::new(x, 0.10, 0.185), 0.010), (Vec3::new(x * 0.8, 0.40, 0.175), 0.009), (Vec3::new(0.0, 0.47, 0.10), 0.011)], 5, z.brass); }
    });
    k.cable("cushion.rope", (0, [up, 3.05, c[2] + 0.08]), (cushion, [0.0, 0.47, 0.10]), 1.78, 0.0060, S::HIDE);
    // ---- the belt, as far as it is this machine's: it ends before the strap
    k.stand([(BELT[0] + STOP) * 0.5 + 0.01, 0.0, BELT[2]], [BELT[0] - STOP - 0.02, BELT[1] - 0.012, 0.42], S::PLATE_DARK).clad(F::Top, S::BELT);
    for q in [-0.235f32, 0.235] { k.beam([STOP - 0.02, BELT[1] + 0.005, BELT[2] + q], [BELT[0], BELT[1] + 0.005, BELT[2] + q], 0.030, 0.050, z.steel); }
    // (what is large waits behind a finger of iron, until there is nothing small any more; the small goes past in front of it)
    k.tube([HOLDS, BELT[1] - 0.06, BELT[2] + 0.245], [HOLDS, BELT[1] + 0.075, BELT[2] + 0.245], 0.013, 6, z.steel);
    k.part("finger", [HOLDS, BELT[1] + 0.055, BELT[2] + 0.245], |k| { k.gut(&[(Vec3::ZERO, 0.017), (Vec3::new(0.10, 0.012, 0.0), 0.012), (Vec3::new(0.19, 0.0, 0.0), 0.014), (Vec3::new(0.225, -0.020, 0.0), 0.006)], 6, z.bone); });
    k.part("roller", [STOP, BELT[1] - 0.042, BELT[2]], |k| { k.tube([0.0, 0.0, -0.21], [0.0, 0.0, 0.21], 0.040, 9, S::RUBBER); k.tube([0.0, 0.0, -0.25], [0.0, 0.0, 0.25], 0.012, 6, z.steel); });
}

/// A riddle, as for coal: on its nail beside the booth.
fn riddle(k: &mut Bench, z: &Dress) {
    k.part_r("riddle", RIDDLE, [84.0, 0.0, 0.0], |k| {
        for (y, r) in [(0.0f32, 0.268f32), (0.055, 0.280)] { rim(k, [0.0, y, 0.0], r, 0.0085, 20, 4, z.wood); }
        k.ring([0.0, 0.028, 0.0], 14, 0.272, |k, _| { k.cube([0.0; 3], [0.126, 0.058, 0.007], z.wood); });
        k.sheet([-0.225, -0.002, 0.145], [0.45, 0.0, 0.0], [0.0, 0.0, -0.29], S::NETTING);
        for i in 0..6 { let q = -0.20 + 0.08 * i as f32; let w = (0.268f32 * 0.268 - q * q).sqrt(); k.tube([-w, -0.004, q], [w, -0.004, q], 0.0028, 4, z.steel); k.tube([q, -0.006, -w], [q, -0.006, w], 0.0028, 4, z.steel); }
    });
    k.tube([RIDDLE[0], RIDDLE[1] + 0.27, RIDDLE[2] - 0.02], [RIDDLE[0], RIDDLE[1] + 0.275, RIDDLE[2] + 0.14], 0.008, 5, z.steel);
    k.gut(&[(Vec3::new(RIDDLE[0], RIDDLE[1] + 0.275, RIDDLE[2] + 0.13), 0.012), (Vec3::new(RIDDLE[0] + 0.12, RIDDLE[1] + 0.24, RIDDLE[2] + 0.12), 0.012), (Vec3::new(-0.47, 1.62, 0.45), 0.016)], 5, z.steel);
}

// ---- what weighs

fn balance(k: &mut Bench, z: &Dress) {
    let b = BEAM;
    let beam = k.part("beam", b, |k| {
        k.lathe([0.0, 0.0, -0.05], [0.0, 0.0, 1.0], &[[0.030, 0.0], [0.050, 0.02], [0.050, 0.08], [0.030, 0.10]], 9, z.brass);
        for x in [-1.0f32, 1.0] {
            let p: Vec<(Vec3, f32)> = [(0.0f32, 0.0f32, 0.036f32), (0.20, 0.045, 0.030), (0.45, 0.040, 0.022), (ARM, 0.0, 0.017)].iter().map(|q| (Vec3::new(x * q.0, q.1, 0.0), q.2)).collect();
            k.gut(&p, 6, z.bone);
            // (vertebrae on it, as if it had been somebody's back)
            for i in 0..5 { let u = 0.12 + 0.11 * i as f32; let y = 0.045 * (u / 0.25).min(1.0); k.cone([x * u, y + 0.015, 0.0], [x * (u + 0.012), y + 0.062 - 0.006 * i as f32, 0.0], 0.016, 0.003, 5, z.bone); }
            k.tube([x * ARM, 0.0, -0.022], [x * ARM, 0.0, 0.022], 0.018, 7, z.steel);
        }
        // the needle goes down from it, over the card
        k.gut(&[(Vec3::new(0.0, -0.02, -0.055), 0.008), (Vec3::new(0.0, -0.20, -0.060), 0.005), (Vec3::new(0.0, -0.30, -0.060), 0.0015)], 5, S::ENAMEL_RED);
    });
    for (n, x) in [("pan.l", -1.0f32), ("pan.r", 1.0)] {
        let p = k.part(n, [b[0] + x * ARM, b[1] - PAN, b[2]], |k| {
            k.vessel([0.0, -0.022, 0.0], &[[0.05, 0.0], [0.13, 0.006], [0.185, 0.024], [0.205, 0.046]], 0.008, 14, z.brass, z.brass.lit(1.1));
            for i in 0..3 { let a = i as f32 / 3.0 * TAU + 0.5; k.tube([a.cos() * 0.200, 0.022, a.sin() * 0.200], [a.cos() * 0.200, 0.040, a.sin() * 0.200], 0.009, 5, z.steel); }
        });
        for i in 0..3 { let a = i as f32 / 3.0 * TAU + 0.5; k.cable(&format!("{n}.{i}"), (beam, [x * ARM, -0.01, 0.0]), (p, [a.cos() * 0.200, 0.035, a.sin() * 0.200]), PAN, 0.0055, z.steel); }
    }
}

// ---- what fetches

/// The strap: leather, as broad as a hand is long, on a drum under the desk; and the end of it, that goes where it is sent.
fn strap(k: &mut Bench, z: &Dress) {
    k.tube([ROOT[0] - 0.16, ROOT[1] - 0.04, ROOT[2] - 0.02], [ROOT[0] + 0.16, ROOT[1] - 0.04, ROOT[2] - 0.02], 0.062, 10, S::IRON);
    for x in [-0.19f32, 0.19] { k.cube([ROOT[0] + x, ROOT[1] - 0.10, ROOT[2] - 0.02], [0.036, 0.26, 0.16], S::IRON); }
    let tip = k.part("tip", LAID, |k| {
        let e: Vec<[f32; 2]> = vec![[-0.125, 0.10], [-0.125, -0.06], [-0.095, -0.125], [-0.035, -0.150], [0.035, -0.150], [0.095, -0.125], [0.125, -0.06], [0.125, 0.10]];
        k.turned([0.0; 3], [90.0, 0.0, 0.0], |k| { k.plate([0.0; 3], &e, 0.014, z.hide); });
        for (a, b) in [([-0.105f32, 0.009f32, 0.09f32], [-0.105f32, 0.009f32, -0.07f32]), ([0.105, 0.009, 0.09], [0.105, 0.009, -0.07])] { k.beam(a, b, 0.006, 0.004, z.paper); }
        k.rivets([-0.07, 0.008, -0.105], [0.07, 0.008, -0.105], [0.0, 1.0, 0.0], 5, 0.009, z.brass);
        k.tube([-0.12, -0.014, 0.085], [0.12, -0.014, 0.085], 0.014, 6, z.steel);
    });
    let p = STRAP / LINKS as f32;
    let ids: Vec<Id> = (0..LINKS).map(|i| { let b = k.free_bone(format!("strap.{i}")); k.on(b, |k| { k.cube([0.0; 3], [0.250, p * 1.06, 0.012], z.hide); k.tube([-0.128, 0.0, -0.002], [0.128, 0.0, -0.002], 0.0085, 5, z.steel); }); b }).collect();
    k.joins.push(Join::Cord(Cord { links: ids, a: (crate::kit::BASE, Vec3::new(ROOT[0], ROOT[1] + 0.022, ROOT[2] + 0.02), Vec3::new(0.10, 0.10, 1.0)), b: (tip, Vec3::new(0.0, -0.004, 0.10), Vec3::Z), long: STRAP, stiff: 0.75, hang: 0.10, chain: false, live: 0.002 }));
}

// ---- where the head sits

fn booth(k: &mut Bench, s: &Spec, z: &Dress) {
    // ---- two posts, a pediment, and the card of the balance in it
    for x in [-0.46f32, 0.46] {
        k.gut(&[(Vec3::new(x, DESK, 0.46), 0.044), (Vec3::new(x * 1.02, 1.20, 0.46), 0.024), (Vec3::new(x * 1.01, 1.86, 0.44), 0.021), (Vec3::new(x * 0.94, 2.16, 0.40), 0.036)], 7, z.bone);
        k.tube([x * 0.90, DESK, 0.42], [x * 0.90, 2.14, 0.40], 0.007, 5, z.steel);
    }
    let top: Vec<[f32; 2]> = [(-0.54f32, 0.0f32), (-0.50, 0.12), (-0.30, 0.20), (-0.16, 0.36), (0.0, 0.42), (0.16, 0.36), (0.30, 0.20), (0.50, 0.12), (0.54, 0.0)].iter().map(|p| [p.0, p.1]).collect();
    k.plate([0.0, 2.12, 0.36], &top, 0.09, z.desk);
    k.beam([-0.56, 2.115, 0.35], [0.56, 2.115, 0.35], 0.13, 0.036, z.brass);
    k.gut(&[(Vec3::new(0.0, 2.48, 0.38), 0.040), (Vec3::new(0.0, 2.62, 0.30), 0.028), (Vec3::new(0.0, 2.60, 0.18), 0.026), (Vec3::new(0.0, BEAM[1], BEAM[2] + 0.04), 0.022)], 6, z.brass);
    k.lathe([0.0, 2.285, 0.32], [0.0, 0.0, -1.0], &[[0.150, 0.0], [0.150, 0.016], [0.128, 0.022]], 14, z.brass);
    k.tube([0.0, 2.285, 0.302], [0.0, 2.285, 0.292], 0.128, 14, z.paper).draw(F::Ends, |t, _| for i in 0..5 { let a = (i as f32 / 4.0 * 120.0 + 210.0).to_radians(); let r = t.w as f32 * 0.42; t.put((t.w as f32 * 0.5 + a.cos() * r) as i32, (t.h as f32 * 0.5 - a.sin() * r) as i32, if i > 3 { [150, 26, 18, 255] } else { [112, 92, 66, 255] }); });
    // a lamp under it, for the face
    k.lathe([0.0, 2.095, 0.33], [0.0, -1.0, 0.0], &[[0.028, 0.0], [0.050, 0.012], [0.060, 0.034]], 9, z.brass);
    k.tube([0.0, 2.068, 0.33], [0.0, 2.056, 0.33], 0.045, 9, z.lamp);
    k.lamp([0.0, 1.98, 0.06], z.light.map(|c| c * 0.42), 1.7);
    // ---- the bars: they go up when there is something to be judged, and come down when somebody has a hand too near
    k.part("bars", [0.0, 1.10, 0.40], |k| {
        for i in 0..7 { let x = -0.360 + 0.120 * i as f32; k.tube([x, 0.0, 0.0], [x, 0.90, 0.0], 0.0085, 5, z.steel); k.cone([x, 0.002, 0.0], [x, -0.040, 0.0], 0.0095, 0.002, 5, z.steel); }
        for y in [0.10f32, 0.84] { k.beam([-0.385, y, 0.0], [0.385, y, 0.0], 0.012, 0.020, z.brass); }
    });
    // ---- a stool of bone under it; the poll, that turns; and the collar
    k.gut(&[(Vec3::new(0.0, DESK - 0.02, 0.76), 0.090), (Vec3::new(0.0, 1.12, 0.76), 0.055), (Vec3::new(0.0, 1.22, 0.74), 0.062)], 8, z.bone);
    k.part("poll", [0.0, 1.24, 0.73], |k| {
        k.lathe([0.0, -0.02, 0.0], [0.0, 1.0, 0.0], &[[0.055, 0.0], [0.074, 0.02], [0.062, 0.06], [0.080, 0.09], [0.066, 0.13]], 10, S::IRON);
        // (sleeve guards, though there is nothing to put them on; a stiff collar)
        k.lathe([0.0, 0.085, -0.02], [0.0, 1.0, 0.0], &[[0.110, 0.0], [0.126, 0.010], [0.132, 0.055], [0.118, 0.060], [0.090, 0.02]], 12, if s.house == 1 { S::PLATE_DARK } else { S::SHELL.rust(0.02, 3.0) });
        throat::throat_in(k, 0, [0.0, NECK[1] - 1.24, NECK[2] - 0.73], true, s.house);
    });
    // ---- the gallows over it all, and the three balls
    k.gut(&[(Vec3::new(0.0, 3.30, 1.42), 0.050), (Vec3::new(0.0, 3.78, 1.24), 0.046), (Vec3::new(0.0, 3.92, 0.70), 0.040), (Vec3::new(0.0, 3.80, 0.22), 0.042), (Vec3::new(0.0, 3.74, 0.08), 0.030)], 7, z.bone);
    k.gut(&[(Vec3::new(-0.36, 3.66, 0.10), 0.016), (Vec3::new(-0.18, 3.74, 0.10), 0.024), (Vec3::new(0.0, 3.76, 0.10), 0.030), (Vec3::new(0.18, 3.74, 0.10), 0.024), (Vec3::new(0.36, 3.66, 0.10), 0.016)], 6, z.bone);
    for (i, (n, at)) in BALLS.into_iter().enumerate() {
        let hang = if i == 2 { 3.74 } else { 3.665 };
        k.part(n, [at[0], hang, at[2]], |k| {
            let d = hang - at[1];
            k.tube([0.0, 0.0, 0.0], [0.0, -d + 0.13, 0.0], 0.0065, 5, z.steel);
            let r = 0.150;
            let line: Vec<[f32; 2]> = (0..=8).map(|i| { let a = i as f32 / 8.0 * PI; [(a.sin() * r).max(0.004), r - a.cos() * r] }).collect();
            k.lathe([0.0, -d - r, 0.0], [0.0, 1.0, 0.0], &line, 14, z.ball);
            hoop(k, [0.0, -d, 0.0], r + 0.002, 0.007, 16, 4, z.brass);
            k.lathe([0.0, -d + r - 0.012, 0.0], [0.0, 1.0, 0.0], &[[0.034, 0.0], [0.026, 0.020], [0.012, 0.034]], 8, z.brass);
        });
    }
}

// ---- six arms

fn arms(k: &mut Bench, s: &Spec, z: &Dress) {
    let look = if s.house == 1 { Look::Insect } else { Look::Bone };
    // (what they are fastened to: a shoulder blade to either side)
    k.both(|k| { k.hull([[0.20, 1.28, 1.16], [0.62, 1.30, 1.06], [0.64, 1.32, 1.12], [0.20, 1.30, 1.22], [0.16, 2.10, 1.14], [0.66, 2.16, 1.06], [0.68, 2.14, 1.12], [0.16, 2.08, 1.20]], z.bone); });
    k.bare = true;
    for (n, x, y) in ARMS {
        let tool = match n { "take" | "turn" => Tool::Tongs(0.150), "stamp" => Tool::Bare(0.150), _ => Tool::Bare(0.130) };
        let a = k.arm(n, [x * OUT, y, BEHIND], [0.0, 0.0, -x * 62.0], Size { upper: 0.88, fore: 0.86, heft: 0.054 }, look, tool);
        // (measured from its foot, that leans out)
        let q = crate::kit::turn([0.0, 0.0, -x * 62.0]).inverse();
        let home = home(n);
        k.at_home(a, (q * (Vec3::from(home.0) - Vec3::new(x * OUT, y, BEHIND))).into(), (q * Vec3::from(home.1)).into());
        // (whoever writes all day wears something over their sleeves; and a cuff of paper, that one can write on as well)
        let (up, low, l1, l2) = (k.arms[a].upper, k.arms[a].fore, k.arms[a].l1, k.arms[a].l2);
        k.on(up, |k| {
            k.gut(&[(Vec3::new(0.0, l1 * 0.05, 0.0), 0.030), (Vec3::new(0.0, l1 * 0.22, 0.004), 0.0235), (Vec3::new(0.0, l1 * 0.60, 0.004), 0.0225), (Vec3::new(0.0, l1 * 0.90, 0.0), 0.029)], 7, z.sleeve);
            for y in [0.50f32, 0.56] { k.tube([0.0, l1 * y, 0.004], [0.0, l1 * y + 0.013, 0.004], 0.0275, 8, z.brass); }
        });
        k.on(low, |k| {
            k.gut(&[(Vec3::new(0.0, l2 * 0.10, 0.0), 0.024), (Vec3::new(0.0, l2 * 0.40, 0.0), 0.0215), (Vec3::new(0.0, l2 * 0.66, 0.0), 0.028), (Vec3::new(0.0, l2 * 0.80, 0.0), 0.0245)], 7, z.over);
            for y in [0.115f32, 0.795] { k.tube([0.0, l2 * y, 0.0], [0.0, l2 * y + 0.010, 0.0], 0.0265, 8, z.brass); }
            k.lathe([0.0, l2 * 0.815, 0.0], [0.0, 1.0, 0.0], &[[0.024, 0.0], [0.032, 0.004], [0.036, 0.085], [0.030, 0.087]], 9, z.paper.lit(1.12));
            k.bolt([0.0, l2 * 0.845, -0.034], [0.0, 0.0, -1.0], 0.006, z.brass);
        });
        let hand = k.arms[a].tool;
        k.on(hand, |k| match n {
            // a lens as large as a saucer, in a ring
            "glass" => { k.within(Affine3A::from_translation(Vec3::new(0.0, -0.195, 0.0)), |k| { hoop(k, [0.0; 3], 0.066, 0.0085, 14, 5, z.brass); k.tube([0.0, 0.0, -0.004], [0.0, 0.0, 0.004], 0.062, 14, S::GLASS.lit(1.5)); k.lathe([0.0, 0.0, -0.004], [0.0, 0.0, -1.0], &[[0.052, 0.0], [0.034, 0.008], [0.0, 0.011]], 12, S::GLASS.lit(1.9)); }); }
            // a lamp no larger than an egg, in a hood
            "light" => { k.lathe([0.0, -0.105, 0.0], [0.0, -1.0, 0.0], &[[0.016, 0.0], [0.034, 0.020], [0.058, 0.062], [0.060, 0.074]], 10, if s.house == 1 { S::PLATE_DARK } else { z.desk }); k.tube([0.0, -0.150, 0.0], [0.0, -0.172, 0.0], 0.040, 9, z.lamp); k.lamp([0.0, -0.24, 0.0], z.light.map(|c| c * 0.30), 1.2); }
            // the stamp: a head of rubber under a knob
            "stamp" => { k.lathe([0.0, -0.075, 0.0], [0.0, -1.0, 0.0], &[[0.010, 0.0], [0.026, 0.012], [0.012, 0.034], [0.014, 0.056], [0.036, 0.066], [0.036, 0.075]], 9, z.wood); k.cube([0.0, -0.148, 0.0], [0.072, 0.010, 0.044], S::RUBBER); }
            // a bobbin, and a needle like a sickle beside it
            _ => { k.within(Affine3A::from_translation(Vec3::new(0.0, -0.070, 0.0)), |k| { k.tube([-0.030, 0.0, 0.0], [0.030, 0.0, 0.0], 0.026, 9, S::HIDE.dyed(0xB08C58, 0.8)); for x in [-0.034f32, 0.034] { k.tube([x - 0.004, 0.0, 0.0], [x + 0.004, 0.0, 0.0], 0.038, 10, z.brass); } }); k.gut(&[(Vec3::new(0.0, -0.090, 0.0), 0.006), (Vec3::new(0.0, -0.130, -0.022), 0.005), (Vec3::new(0.0, -0.158, -0.010), 0.004), (Vec3::new(0.0, -0.160, 0.020), 0.0014)], 5, z.steel); }
        });
    }
    k.bare = false;
}
/// Where each of the hands is when there is nothing to do, and which way it points.
fn home(n: &str) -> (P3, P3) {
    match n {
        "light" => ([0.86, 2.06, 0.06], [-0.55, -0.55, 0.20]),
        "take" => ([0.74, 1.46, 0.04], [-0.40, -0.90, 0.05]),
        "cord" => ([0.86, 1.22, 0.14], [-0.50, -0.80, 0.0]),
        "glass" => ([-0.80, 2.08, 0.06], [0.45, -0.70, 0.10]),
        "turn" => ([-0.74, 1.48, 0.04], [0.40, -0.90, 0.05]),
        _ => ([-0.72, 1.24, 0.12], [0.20, -0.96, 0.0]),
    }
}
/// The strings: a loop, a knot, and a number that hangs from it.
fn strings(k: &mut Bench, z: &Dress) {
    for (i, n) in TAGS.into_iter().enumerate() {
        k.part(n, [-0.80 - 0.004 * i as f32, DESK + 0.02, 0.34], |k| {
            // (as large as a hand; whoever ties it makes it larger or smaller)
            for q in 0..2 { k.within(Affine3A::from_quat(Quat::from_rotation_y(q as f32 * FRAC_PI_2)), |k| hoop(k, [0.0; 3], 0.050, 0.0032, 10, 4, S::HIDE.dyed(0xB08C58, 0.8))); }
            k.tube([-0.008, 0.050, 0.0], [0.008, 0.050, 0.0], 0.0075, 5, S::HIDE.dyed(0xB08C58, 0.8));
            k.cube_r([0.034, 0.030, -0.052], [0.062, 0.044, 0.003], [14.0, 0.0, -24.0], z.paper).draw(F::Front, |t, _| { for u in 0..t.w { t.put(u, t.h / 2, [140, 24, 20, 255]); } });
        });
    }
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// How long it is about one thing when nobody is there.
const ACT: f32 = 24.0;
/// How much of the strap is out when it lies on the desk.
const SHORT: f32 = 0.86;
/// Which of its lamps is on that part.
fn light(rig: &Rig, part: &str) -> usize { let b = rig.bone(part); rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0) }

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, [[-1.3, 0.9, -1.8], [1.3, 2.3, -0.9]]);
    rattle_plate::plays(rig, spec, p, n, "broker", ACT, &|s, i| act(s, rig, i), &|s| notice(s, rig));
    throat::alive(rig, p, n, 0);
    let b = |q: &str| rig.bone(q);
    let (s, own) = (n.seed as u64, idle(n));
    p.cords[rig.cord("strap")].long = Some(SHORT);
    // ---- the numbers stir, a row at a time, as if somebody had come in; the balls hang and turn; the stove breathes
    for (i, r) in ROWS.iter().enumerate() {
        let gust = throat::soft((stir(n.run * 0.35 - 0.22 * i as f32, s ^ 3) - 0.15) * 2.2);
        p.turn(b(r), Vec3::X, -(0.5 + 3.4 * gust) * (0.6 + 0.4 * stir(n.run * 5.0 + i as f32, s ^ 11)));
        p.turn(b(r), Vec3::Z, 0.5 * stir(n.run * 0.8, s ^ (17 + i as u64)));
    }
    for (i, (q, _)) in BALLS.iter().enumerate() {
        p.turn(b(q), Vec3::Z, 1.3 * stir(n.run * 0.42, s ^ (31 + i as u64)));
        p.turn(b(q), Vec3::X, 1.1 * stir(n.run * 0.37, s ^ (41 + i as u64)));
        p.turn(b(q), Vec3::Y, 30.0 * stir(n.run * 0.06, s ^ (51 + i as u64)));
    }
    let breath = (n.run * 1.05).sin();
    p.grow[b("lung") as usize] *= Vec3::new(1.0 + 0.045 * breath, 1.0 - 0.03 * breath, 1.0 + 0.045 * breath);
    let fire = rig.lamps.iter().position(|l| l.bone == crate::kit::BASE && l.rgb[2] < 0.2).unwrap_or(0);
    p.lamp[fire] *= 0.80 + 0.20 * stir(n.clock * 6.0, s ^ 7) + 0.10 * breath;
    // ---- the balance is never quite even. She looks at it now and then
    let a = 1.1 * stir(n.run * 0.31, s ^ 61) * own;
    p.turn(b("beam"), Vec3::Z, a);
    let dip = ARM * a.to_radians().sin();
    p.slide(b("pan.r"), Vec3::Y * dip);
    p.slide(b("pan.l"), Vec3::Y * -dip);
    p.turn(b("poll"), Vec3::Y, 7.0 * stir(n.run * 0.21, s ^ 71) * own);
    p.turn(b("poll"), Vec3::X, (-3.0 + 3.0 * stir(n.run * 0.27, s ^ 73)) * own);
    p.slide(b("toad.eye"), Vec3::new(0.004 * stir(n.run * 0.5, s ^ 81), 0.0, 0.003 * stir(n.run * 0.44, s ^ 83)));
}

/// The balance goes down on one side: `deg` more than nought is where a thing lies in the pan on the right. It swings, and stands still.
fn dips(s: &mut Score, rig: &Rig, t: f32, deg: f32) -> f32 {
    let b = |q: &str| rig.bone(q);
    let was = -s.now(b("beam"), Dof::RZ, t);
    let mut q = t;
    for (i, v) in [1.18f32, 0.90, 1.05, 1.0].into_iter().enumerate() {
        let to = was + (deg - was) * v;
        let long = [0.22f32, 0.20, 0.20, 0.22][i];
        s.go(b("beam"), Dof::RZ, q, long, -to, Ease::Soft);
        let low = ARM * to.to_radians().sin();
        s.go(b("pan.r"), Dof::Y, q, long, -low, Ease::Soft);
        s.go(b("pan.l"), Dof::Y, q, long, low, Ease::Soft);
        q += long;
    }
    if deg > 0.5 { s.sound(t, "arm.mill.weighed", Spot::On(b("pan.r"), Vec3::ZERO), 0.45 + 0.02 * deg, 1.15 - 0.02 * deg); } else { s.sound(t + 0.18, "arm.mill.poise", Spot::On(b("beam"), Vec3::ZERO), 0.30, 1.2); }
    q
}

/// One of the things it does when there is nothing to do.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let hand = |s: &Score, n: &str| s.hand(rig.arm(n));
    let (mut lamp, mut take, mut glass, mut turn, mut stamp) = (hand(s, "light"), hand(s, "take"), hand(s, "glass"), hand(s, "turn"), hand(s, "stamp"));
    let b = |q: &str| rig.bone(q);
    let poll = b("poll");
    match (i * 5 + s.dice.below(2) as u64 * 3) % 6 {
        0 => {
            // ---- she goes through the numbers. One of them she turns over, and holds the lamp to it
            let a = s.dice.range(100.0f32, 150.0).to_radians();
            let r = 1.10;
            let c = Vec3::from(FAN) + Vec3::new(a.cos() * r, a.sin() * r, -0.10);
            s.go(poll, Dof::RY, 0.8, 1.2, 58.0, Ease::Soft);
            s.go(poll, Dof::RX, 0.8, 1.2, 14.0, Ease::Soft);
            glass.t = 1.0;
            s.point(&glass, Way::dir([-0.1, 0.35, 0.93]), 0.8);
            for u in 0..4 { let q = c + Vec3::new(0.32 - 0.105 * u as f32, -0.18 + 0.05 * u as f32, -0.16); s.to(&mut glass, Spot::At(q), if u == 0 { 1.4 } else { 0.55 }, Ease::Soft); s.wait(&mut glass, 0.35); s.go(b(ROWS[2]), Dof::RX, glass.t - 0.3, 0.2, -5.0, Ease::Out); s.go(b(ROWS[2]), Dof::RX, glass.t - 0.1, 0.5, 0.0, Ease::Soft); s.sound(glass.t - 0.3, "arm.mill.rustle", Spot::At(q), 0.2, 1.2); }
            lamp.t = glass.t - 1.0;
            s.point(&lamp, Way::dir([-0.55, 0.15, 0.80]), 0.8);
            s.over(&mut lamp, Spot::At(c + Vec3::new(0.52, 0.18, -0.34)), 1.4, Ease::Soft, [0.0, 0.3, -0.2]);
            s.wait(&mut glass, 2.4);
            s.wait(&mut lamp, 1.6);
            s.go(poll, Dof::RY, glass.t, 1.4, 0.0, Ease::Soft);
            s.go(poll, Dof::RX, glass.t, 1.0, -12.0, Ease::Soft);
            s.go(poll, Dof::RX, glass.t + 1.6, 1.4, 0.0, Ease::Soft);
            s.home(&mut glass, 1.5);
            s.home(&mut lamp, 1.6);
        }
        1 => {
            // ---- the toad is given its supper: nothing. It snaps all the same. Then its back is rubbed
            let toad = Vec3::from(TOAD);
            let (top, eye) = (b("toad.top"), b("toad.eye"));
            take.t = 0.8;
            s.point(&take, Way::dir([-0.1, -0.85, 0.35]), 0.7);
            s.open(&take, 0.05, 0.3, Ease::Soft);
            s.to(&mut take, Spot::At(toad + Vec3::new(0.0, 0.34, -0.22)), 1.3, Ease::Soft);
            s.go(top, Dof::RX, 1.7, 0.5, 36.0, Ease::Stalk);
            s.go(eye, Dof::Z, 1.6, 0.2, -0.012, Ease::Snap);
            for u in 0..2 { s.to(&mut take, Spot::At(toad + Vec3::new(0.02, 0.27 - 0.03 * u as f32, -0.15)), 0.5, Ease::Soft); s.to(&mut take, Spot::At(toad + Vec3::new(0.0, 0.33, -0.24)), 0.45, Ease::Soft); }
            let t = take.t + 0.2;
            s.go(top, Dof::RX, t, 0.09, 0.0, Ease::Hit);
            s.sound(t + 0.08, "arm.mill.snap", Spot::on(top, [0.0; 3]), 0.5, 1.1);
            s.to(&mut take, Spot::At(toad + Vec3::new(0.02, 0.46, -0.30)), 0.16, Ease::Snap);
            s.go(poll, Dof::RY, 1.0, 0.9, -46.0, Ease::Soft);
            s.go(eye, Dof::Z, t + 0.6, 0.5, 0.0, Ease::Soft);
            s.wait(&mut take, 0.7);
            for u in 0..5 { let z = if u % 2 == 0 { 0.02 } else { 0.12 }; s.to(&mut take, Spot::At(toad + Vec3::new(0.0, 0.205, z)), if u == 0 { 0.7 } else { 0.42 }, Ease::Soft); }
            s.go(eye, Dof::Y, t + 2.0, 0.8, -0.010, Ease::Soft);
            s.go(eye, Dof::Y, t + 5.0, 0.6, 0.0, Ease::Soft);
            s.go(poll, Dof::RY, take.t, 1.2, 0.0, Ease::Soft);
            s.home(&mut take, 1.5);
        }
        2 => {
            // ---- she weighs her own breath: one pan is blown on, and goes down by as much; and she writes that in
            s.go(poll, Dof::RY, 0.8, 1.0, -34.0, Ease::Soft);
            s.go(poll, Dof::RX, 0.8, 1.0, 6.0, Ease::Soft);
            s.sound(2.2, "arm.mill.breath", Spot::On(poll, Vec3::new(0.0, 0.4, -0.2)), 0.35, 1.3);
            let t = dips(s, rig, 2.5, 3.2);
            s.go(poll, Dof::RY, t + 0.4, 0.7, 34.0, Ease::Soft);
            s.sound(t + 1.4, "arm.mill.breath", Spot::On(poll, Vec3::new(0.0, 0.4, -0.2)), 0.35, 1.4);
            let t = dips(s, rig, t + 1.7, -3.0);
            s.go(poll, Dof::RY, t + 0.4, 0.9, 0.0, Ease::Soft);
            s.go(poll, Dof::RX, t + 0.4, 0.9, 12.0, Ease::Soft);
            let t = dips(s, rig, t + 0.8, 0.0);
            s.wait(&mut stamp, t);
            // the stamp, on a line of its own: nought
            s.point(&stamp, Way::DOWN, 0.5);
            s.to(&mut stamp, Spot::at([-0.62, DESK + 0.12, 0.10]), 0.9, Ease::Soft);
            s.to(&mut stamp, Spot::at([-0.62, DESK + 0.034, 0.10]), 0.16, Ease::Hit);
            s.sound(stamp.t, "arm.mill.felt", Spot::at([-0.62, DESK, 0.10]), 0.3, 1.2);
            s.over(&mut stamp, Spot::at([-0.09, DESK + 0.16, 0.12]), 0.6, Ease::Soft, [0.0, 0.10, 0.0]);
            s.go(poll, Dof::RX, stamp.t - 0.5, 0.6, -14.0, Ease::Soft);
            s.wait(&mut stamp, 0.5);
            s.to(&mut stamp, Spot::at([-0.09, DESK + 0.060, 0.12]), 0.12, Ease::Hit);
            s.sound(stamp.t, "arm.mill.stamp", Spot::at([-0.09, DESK, 0.12]), 0.5, 1.1);
            s.to(&mut stamp, Spot::at([-0.12, DESK + 0.22, 0.12]), 0.4, Ease::Out);
            s.home(&mut stamp, 1.2);
            s.go(poll, Dof::RX, stamp.t - 0.8, 0.9, 0.0, Ease::Soft);
        }
        3 => {
            // ---- the three balls are knocked on, one after another, and she hears whether they are still hollow
            s.go(poll, Dof::RX, 0.8, 1.0, 24.0, Ease::Soft);
            turn.t = 0.8;
            s.point(&turn, Way::dir([0.25, 0.80, -0.55]), 0.9);
            s.open(&turn, 0.0, 0.3, Ease::Soft);
            for (u, n) in [0usize, 2, 1].into_iter().enumerate() {
                let (name, at) = BALLS[n];
                let c = Vec3::from(at) + Vec3::new(-0.10, -0.15, 0.06);
                s.to(&mut turn, Spot::At(c + Vec3::new(-0.08, -0.14, 0.10)), if u == 0 { 1.6 } else { 0.7 }, Ease::Soft);
                s.to(&mut turn, Spot::At(c), 0.12, Ease::Hit);
                s.sound(turn.t, "arm.mill.ring1", Spot::on(b(name), [0.0, -0.5, 0.0]), 0.5, [0.8, 1.0, 0.9][n]);
                let t = turn.t;
                for (k, v) in [5.0f32, -4.0, 3.0, -2.0, 1.0, 0.0].into_iter().enumerate() { s.go(b(name), Dof::RX, t + 0.42 * k as f32, 0.42, -v, Ease::Soft); }
                s.go(poll, Dof::RY, t, 0.5, [-14.0, 12.0, 0.0][n], Ease::Soft);
                s.to(&mut turn, Spot::At(c + Vec3::new(-0.10, -0.18, 0.12)), 0.25, Ease::Out);
                s.wait(&mut turn, 1.1);
            }
            s.home(&mut turn, 1.7);
            s.go(poll, Dof::RX, turn.t - 1.2, 1.2, 0.0, Ease::Soft);
            s.go(poll, Dof::RY, turn.t - 1.2, 1.2, 0.0, Ease::Soft);
        }
        4 => {
            // ---- the strap goes out by itself, and feels along the belt whether there is not something after all
            let tip = b("tip");
            let c = rig.cord("strap");
            let mut t = goes_out(s, rig, 0.8, 0.9, Vec3::new(1.78, BELT[1] + 0.03, BELT[2]));
            let l = Vec3::from(LAID);
            for (x, q) in [(2.02f32, 0.06f32), (1.70, -0.09), (1.96, -0.04), (1.74, 0.08)] { t = s.go(tip, Dof::X, t, 0.6, x - l.x, Ease::Soft); s.go(tip, Dof::Z, t - 0.6, 0.6, BELT[2] + q - l.z, Ease::Soft); s.sound(t - 0.4, "arm.mill.wipe", Spot::on(tip, [0.0; 3]), 0.2, 0.8); }
            s.go(poll, Dof::RY, 1.0, 1.0, -30.0, Ease::Soft);
            // (there is dust on it. That is looked at as well)
            let t = comes_back(s, rig, t + 0.3, 1.0, Vec3::new(0.10, 0.14, -0.10));
            s.go(poll, Dof::RY, t - 0.8, 0.9, -8.0, Ease::Soft);
            s.go(poll, Dof::RX, t - 0.4, 0.7, -16.0, Ease::Soft);
            glass.t = t - 0.9;
            s.point(&glass, Way::DOWN, 0.7);
            s.to(&mut glass, Spot::at([LAID[0] - 0.02, LAID[1] + 0.38, LAID[2] - 0.04]), 1.1, Ease::Soft);
            s.wait(&mut glass, 1.6);
            s.home(&mut glass, 1.4);
            s.go(tip, Dof::RX, t + 1.4, 0.08, 9.0, Ease::Out);
            s.go(tip, Dof::RX, t + 1.48, 0.10, -6.0, Ease::Out);
            s.go(tip, Dof::RX, t + 1.60, 0.2, 0.0, Ease::Soft);
            s.sound(t + 1.45, "arm.mill.strap", Spot::on(tip, [0.0; 3]), 0.4, 1.1);
            s.fx(t + 1.45, 0.4, Fx::Dust, Spot::on(tip, [0.0; 3]), [0.0, 0.8, -0.4], 0.5);
            settles_down(s, rig, t + 1.8, 0.5);
            s.go(poll, Dof::RX, t + 1.8, 1.0, 0.0, Ease::Soft);
            s.go(poll, Dof::RY, t + 1.8, 1.0, 0.0, Ease::Soft);
            let _ = c;
        }
        _ => {
            // ---- the curtain has moved. She looks; it hangs quite still. She looks away
            let (l, r) = (b("curtain.l"), b("curtain.r"));
            let t = 1.4;
            s.go(r, Dof::X, t, 0.5, 0.045, Ease::Stalk);
            s.go(b("glove"), Dof::Z, t + 0.3, 0.6, -0.115, Ease::Stalk);
            s.go(poll, Dof::RY, t + 1.5, 0.14, 62.0, Ease::Snap);
            s.go(b("glove"), Dof::Z, t + 1.5, 0.10, 0.0, Ease::Snap);
            s.go(r, Dof::X, t + 1.52, 0.10, 0.0, Ease::Snap);
            s.sound(t + 1.55, "arm.mill.rustle", Spot::At(SHELF.into()), 0.3, 1.0);
            turn.t = t + 2.4;
            s.point(&turn, Way::dir([-0.75, -0.05, 0.55]), 0.6);
            s.open(&turn, 0.3, 0.3, Ease::Soft);
            let c = Vec3::from(SHELF) + Vec3::new(0.02, -0.02, -0.16);
            s.to(&mut turn, Spot::At(c + Vec3::new(0.20, 0.05, -0.18)), 1.3, Ease::Stalk);
            s.to(&mut turn, Spot::At(c), 0.5, Ease::Stalk);
            s.open(&turn, 0.0, 0.15, Ease::Snap);
            s.wait(&mut turn, 0.3);
            for (q, x) in [(l, -1.0f32), (r, 1.0)] { s.go(q, Dof::X, turn.t, 0.16, x * 0.13, Ease::Snap); s.go(q, Dof::X, turn.t + 1.5, 0.5, 0.0, Ease::Soft); }
            s.to(&mut turn, Spot::At(c + Vec3::new(0.14, 0.03, -0.12)), 0.18, Ease::Out);
            s.wait(&mut turn, 1.4);
            s.home(&mut turn, 1.5);
            s.go(poll, Dof::RY, turn.t - 1.2, 1.4, -20.0, Ease::Soft);
            // and there it is again
            let t = turn.t + 1.2;
            s.go(r, Dof::X, t, 0.6, 0.040, Ease::Stalk);
            s.go(r, Dof::X, t + 1.4, 0.4, 0.0, Ease::Soft);
            s.go(poll, Dof::RY, t + 1.6, 1.2, 0.0, Ease::Soft);
        }
    }
}

/// Somebody has come near. The lens comes down before her eye, the lamp round to their face; one of the pans sinks a little, as if they lay in it; and the tongs are held out, open: well? What
/// have we got?
fn notice(s: &mut Score, rig: &Rig) {
    let you = rig.bone("you");
    let on = |p: P3| Spot::On(you, p.into());
    let hand = |s: &Score, n: &str| s.hand(rig.arm(n));
    let (mut lamp, mut take, mut glass, mut turn, mut stamp) = (hand(s, "light"), hand(s, "take"), hand(s, "glass"), hand(s, "turn"), hand(s, "stamp"));
    s.heeds(rig.bone("poll"), 0.05, 0.35, Some(on([0.0; 3])), 46.0, 8.0);
    glass.t = 0.35;
    s.point(&glass, Way::dir([0.10, -1.0, 0.0]), 0.5);
    s.to(&mut glass, Spot::at([-0.09, 1.66, 0.26]), 0.8, Ease::Stalk);
    lamp.t = 0.5;
    s.point(&lamp, Way::To(on([0.0, -0.05, 0.0])), 0.6);
    s.to(&mut lamp, Spot::at([0.56, 2.02, -0.42]), 0.9, Ease::Stalk);
    dips(s, rig, 1.6, 5.0);
    take.t = 2.2;
    s.point(&take, Way::To(on([0.1, -0.55, 0.0])), 0.7);
    s.open(&take, 0.9, 0.5, Ease::Soft);
    s.to(&mut take, Spot::at([0.34, 1.30, -0.52]), 1.1, Ease::Stalk);
    stamp.t = 2.8;
    s.point(&stamp, Way::DOWN, 0.4);
    s.to(&mut stamp, Spot::at([-0.62, DESK + 0.12, 0.10]), 0.8, Ease::Soft);
    // ---- they are gone over, from the hat to the shoes, with the lens; it stops where there is something
    let mut t = 3.6;
    for y in [-0.10f32, -0.75, -0.40, -0.80] { s.point(&Hand { t, ..lamp }, Way::To(on([s.dice.clone().range(-0.2, 0.2), y, 0.0])), 0.4); t += s.dice.range(0.8, 1.4); }
    s.wait(&mut take, 1.0);
    // open and shut, twice
    for _ in 0..2 { s.open(&take, 0.1, 0.12, Ease::Snap); s.wait(&mut take, 0.3); s.open(&take, 0.9, 0.2, Ease::Out); s.wait(&mut take, 0.5); }
    dips(s, rig, 7.4, 2.0);
    turn.t = 6.0;
    s.point(&turn, Way::To(on([-0.2, -0.75, 0.0])), 0.6);
    s.to(&mut turn, Spot::at([-0.52, 1.36, -0.40]), 1.0, Ease::Stalk);
    let mut q = take.t.max(turn.t) + 1.0;
    while q < 25.0 {
        let (h, x) = if s.dice.chance(0.5) { (&mut take, 0.34f32) } else { (&mut turn, -0.52) };
        h.t = h.t.max(q);
        let o = [x + s.dice.range(-0.06, 0.06), 1.33 + s.dice.range(-0.05, 0.05), -0.46 + s.dice.range(-0.06, 0.04)];
        s.to(h, Spot::at(o), 0.7, Ease::Soft);
        let v = s.dice.range(0.2, 1.0);
        s.open(h, v, 0.2, Ease::Snap);
        q += s.dice.range(1.2, 2.6);
    }
    s.end(28.0);
}

// ------------------------------------------------------------------------------------------------ what it does with what lies there

/// The strap goes from the desk to a place on the belt: round by the side, and turning as it goes, so that it always has its root behind it.
fn goes_out(s: &mut Score, rig: &Rig, t: f32, long: f32, to: Vec3) -> f32 {
    let (tip, l) = (rig.bone("tip"), Vec3::from(LAID));
    let d = to - l;
    s.go(tip, Dof::X, t, long * 0.75, d.x, Ease::Soft);
    s.go(tip, Dof::Z, t + long * 0.12, long * 0.88, d.z, Ease::Soft);
    s.go(tip, Dof::Y, t, long * 0.40, 0.13, Ease::Out);
    s.go(tip, Dof::Y, t + long * 0.45, long * 0.55, d.y, Ease::Soft);
    s.go(tip, Dof::RY, t, long * 0.9, -139.0, Ease::Soft);
    s.pays(rig, rig.cord("strap"), t, long * 0.8, STRAP * 0.93, Ease::Soft);
    s.hum(t, long, "arm.on.mill.belt", Spot::on(tip, [0.0; 3]), 0.35, 1.3);
    t + long
}
/// And back again; `to`: how far beside the place where it always lies.
fn comes_back(s: &mut Score, rig: &Rig, t: f32, long: f32, to: Vec3) -> f32 {
    let tip = rig.bone("tip");
    s.go(tip, Dof::Y, t, long * 0.35, 0.10 + to.y, Ease::Out);
    s.go(tip, Dof::Z, t + long * 0.05, long * 0.90, to.z, Ease::Soft);
    s.go(tip, Dof::X, t + long * 0.20, long * 0.80, to.x, Ease::Soft);
    s.go(tip, Dof::Y, t + long * 0.60, long * 0.40, to.y, Ease::Soft);
    s.go(tip, Dof::RY, t + long * 0.10, long * 0.90, 0.0, Ease::Soft);
    s.pays(rig, rig.cord("strap"), t + long * 0.15, long * 0.85, SHORT, Ease::Soft);
    s.hum(t, long, "arm.on.mill.belt", Spot::on(tip, [0.0; 3]), 0.35, 1.1);
    t + long
}
fn settles_down(s: &mut Score, rig: &Rig, t: f32, long: f32) { let tip = rig.bone("tip"); for d in [Dof::X, Dof::Y, Dof::Z] { s.go(tip, d, t, long, 0.0, Ease::Soft); } }

/// A hand stays where it is until then.
fn until(s: &mut Score, h: &mut Hand, t: f32) { let d = (t - h.t).max(0.0); s.wait(h, d); }

/// Something that lies there to be judged.
#[derive(Clone, Copy, Debug)]
struct Lot {
    i: u8,
    sort: u8,
    to: u8,
    mass: f32,
    /// how it lies on its flattest side; how high its middle is then, and how far it goes to the side
    lies: Quat,
    half: f32,
    wide: f32,
    /// how it stands when one wants to look at it: its broad side to her
    stands: Quat,
    high: f32,
    big: bool,
    /// where one has hold of it
    hold: Vec3,
    /// half as long as it is, along the belt; where it waits on that, and from when on
    len: f32,
    at: Vec3,
    came: f32,
}

struct Clerk<'a> {
    rig: &'a Rig,
    j: &'a Job,
    lots: Vec<Lot>,
    light: Hand,
    take: Hand,
    cord: Hand,
    glass: Hand,
    turn: Hand,
    stamp: Hand,
    /// from when on they are free: the strap, the place before her eyes, the pan, the place where strings are tied; and each of the ways out
    strap: f32,
    held: f32,
    pan: f32,
    tied: f32,
    ways: [f32; 8],
    /// which string comes next; and from when on each of them is free
    tag: usize,
    tags: [f32; 4],
    /// does everything get a number, as it should?
    tagged: bool,
    /// after how many of them has she asked already?
    asked: u8,
    /// how quickly it is all done
    quick: f32,
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let mut c = Clerk::new(&mut s, rig, j);
    match MAKE.options[(j.option as usize).min(MAKE.options.len() - 1)].id {
        "heap" => c.in_a_heap(&mut s),
        "aloud" => c.each(&mut s, How::Aloud),
        "whose" => c.each(&mut s, How::Whose),
        "back" => c.back_up(&mut s),
        _ => c.each(&mut s, How::Piece),
    }
    s.done()
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum How { Piece, Aloud, Whose }

impl<'a> Clerk<'a> {
    fn new(s: &mut Score, rig: &'a Rig, j: &'a Job) -> Clerk<'a> {
        let mut lots: Vec<Lot> = vec![];
        let mut row = 0;
        for (i, t) in j.things.iter().enumerate() {
            let q = Vec3::from(t.size);
            let (lies, half, wide) = if q.y <= q.x.min(q.z) { (Quat::IDENTITY, q.y, q.x.max(q.z)) } else if q.x <= q.z { (Quat::from_rotation_z(FRAC_PI_2), q.x, q.y.max(q.z)) } else { (Quat::from_rotation_x(FRAC_PI_2), q.z, q.y.max(q.x)) };
            let stands = if q.y <= q.x.min(q.z) { Quat::from_rotation_x(-FRAC_PI_2) } else if q.x < q.z { Quat::from_rotation_y(FRAC_PI_2) } else { Quat::IDENTITY };
            let high = if q.y <= q.x.min(q.z) { q.z } else { q.y };
            // (somebody is not laid on her side, whatever is the flattest of her; and one looks her in the face)
            let head = t.sort == sort::SOMEBODY;
            let (lies, half, wide, stands, high) = if head { (Quat::IDENTITY, q.y, q.x.max(q.z), Quat::from_rotation_y(PI), q.y) } else { (lies, half, wide, stands, high) };
            let big = q.max_element() > 0.36 || half > 0.16;
            let along = if head { Quat::from_rotation_y(-0.4) } else if big && (lies * q).z.abs() > (lies * q).x.abs() { Quat::from_rotation_y(FRAC_PI_2) } else { Quat::from_rotation_y(s.dice.range(-0.5, 0.5)) };
            let len = if big { let e = along * lies * q; e.x.abs() * 0.5 } else { wide * 0.5 };
            // (one behind the other, as the belt of the house has them)
            let at = Vec3::new(BELT[0] + APART * row as f32, BELT[1] + half * 0.5, BELT[2] + if big { 0.085 } else { -0.155 });
            let d = s.thing(Spot::At(at), along * lies);
            if !t.there() { s.size(d, 0.0, 0.0, GONE, Ease::Line); continue; }
            row += 1;
            let up = MAKE.options[(j.option as usize).min(4)].id == "back";
            let to = if up { 6 } else if t.to == 0 { [7u8, 3, 2, 1, 1, 7, 1, 1, 1, 1, 1, 6, 7, 1][t.sort.min(13) as usize] } else { t.to.min(7) };
            lots.push(Lot { i: i as u8, sort: t.sort, to, mass: t.mass, lies: if head { lies } else { along * lies }, half: half * 0.5, wide: wide * 0.5, stands, high, big, hold: if big { Vec3::Y * high * 0.30 } else { Vec3::ZERO }, len, at, came: 0.0 });
        }
        lots.sort_by_key(|l| l.big as u8);
        let hand = |s: &Score, n: &str| s.hand(rig.arm(n));
        let many = lots.len() as f32;
        let quick = 1.0 / (1.05 + 0.055 * (many - 2.0).max(0.0) - 0.25 * j.cruel);
        Clerk { rig, j, light: hand(s, "light"), take: hand(s, "take"), cord: hand(s, "cord"), glass: hand(s, "glass"), turn: hand(s, "turn"), stamp: hand(s, "stamp"), lots, strap: 0.0, held: 0.0, pan: 0.0, tied: 0.0, ways: [0.0; 8], tag: 0, tags: [0.0; 4], tagged: true, asked: 0, quick }
    }
    fn part(&self, n: &str) -> Id { self.rig.bone(n) }
    fn says(&self, s: &mut Score, t: f32, about: &'static str) { s.say(t, Voice::Head, about); }
    /// She turns to it: to the side (their right is more than nought), and up or down.
    fn faces(&self, s: &mut Score, t: f32, long: f32, round: f32, up: f32) { let p = self.part("poll"); s.go(p, Dof::RY, t, long, round, Ease::Soft); s.go(p, Dof::RX, t, long, up, Ease::Soft); }
    /// What a thing is called when she sees it.
    fn name(what: u8) -> &'static str {
        match what { sort::PAPER => "paper", sort::MONEY => "money", sort::TRINKET => "trinket", sort::TOOL => "tool", sort::FOOD => "food", sort::BOTTLE => "bottle", sort::CLOTH => "cloth", sort::BOOK => "book", sort::WEAPON => "weapon", sort::PART => "part", sort::SOMEBODY => "somebody", sort::BAG => "bag", _ => "stuff" }
    }
    /// The bars go up, and there is work.
    fn begins(&mut self, s: &mut Score) -> f32 {
        let b = self.part("bars");
        s.go(b, Dof::Y, 0.15, 0.55, 0.92, *s.dice.clone().pick(&[Ease::Snap, Ease::Oil, Ease::Notch(4)]));
        s.sound(0.15, "arm.mill.bars", Spot::on(b, [0.0, 0.4, 0.0]), 0.5, 1.0);
        self.faces(s, 0.2, 0.6, -34.0, 2.0);
        self.says(s, 0.55, "next");
        if self.lots.iter().any(|l| l.big) && self.lots.iter().any(|l| !l.big) { s.go(self.part("finger"), Dof::RY, 0.02, 0.18, 90.0, Ease::Snap); }
        self.moves_up(s, 0, 0.0);
        self.glass.t = 0.2;
        s.point(&self.glass, Way::dir([0.10, -1.0, 0.0]), 0.6);
        s.to(&mut self.glass, Spot::at([-0.16, 1.74, 0.24]), 0.9, Ease::Soft);
        self.light.t = 0.3;
        s.point(&self.light, Way::dir([-0.70, -0.45, 0.45]), 0.6);
        s.to(&mut self.light, Spot::At(Vec3::from(HELD) + Vec3::new(0.34, 0.26, -0.22)), 0.9, Ease::Soft);
        0.35
    }
    /// The belt goes on, until the next of them (from the n-th on) lies at its end: the small ones one behind the other in front of the finger, or for a heap close together; the large ones behind it
    /// until there are no others.
    fn moves_up(&mut self, s: &mut Score, n: usize, t: f32) {
        let heap = !self.tagged;
        let small = self.lots[n.min(self.lots.len())..].iter().filter(|l| !l.big).count();
        let (mut k, mut front, mut far, mut end) = (0, if small > 0 { HOLDS + 0.015 } else { STOP + 0.04 }, 0.0f32, t);
        for i in n..self.lots.len() {
            let l = self.lots[i];
            let (x, z) = if l.big { let x = front + l.len; front = x + l.len + 0.04; (x, if small > 0 { 0.085 } else { 0.02 }) } else {
                k += 1;
                if heap && k <= 4 { (STOP + 0.085 + 0.125 * ((k - 1) % 2) as f32, if k < 3 { -0.115 } else { 0.035 }) } else { (STOP + if heap { 0.34 + 0.14 * (k - 5) as f32 } else { 0.090 + 0.15 * (k - 1) as f32 }, -0.155) }
            };
            let to = Vec3::new(x, l.at.y, BELT[2] + z);
            let long = l.at.distance(to) / RUNS;
            if long < 0.02 { continue; }
            let e = s.lay(l.i, t.max(l.came), long, Spot::At(to), l.lies, Ease::Line, [0.0; 3]);
            far = far.max(l.at.distance(to));
            end = end.max(e);
            (self.lots[i].at, self.lots[i].came) = (to, e);
        }
        if far > 0.03 {
            let b = self.part("roller");
            s.go(b, Dof::RZ, t, end - t, s.now(b, Dof::RZ, t) + (far / 0.040).to_degrees(), Ease::Line);
            s.hum(t, end - t, "arm.on.mill.belt", Spot::at(BELT), 0.45, 1.1);
        }
        if small == 0 && s.now(self.part("finger"), Dof::RY, t) > 1.0 { s.go(self.part("finger"), Dof::RY, (t - 0.25).max(0.0), 0.2, 0.0, Ease::Snap); }
    }
    /// The strap fetches the n-th of them. Says when it lies on the desk.
    fn fetches(&mut self, s: &mut Score, n: usize, t: f32) -> f32 {
        let l = &self.lots[n].clone();
        let q = self.quick;
        let slow = if l.big { 1.35 } else { 1.0 };
        let tip = self.part("tip");
        let t = t.max(self.strap).max(l.came - 0.50 * q * slow);
        let e = goes_out(s, self.rig, t, 0.55 * q * slow, Vec3::new(if l.big { (l.at.x - l.len + 0.17).min(l.at.x) } else { l.at.x }.min(1.98), BELT[1] + 0.012, l.at.z));
        let on = Spot::on(tip, [0.0, 0.010 + l.half, if l.big { 0.03 } else { -0.02 }]);
        s.lay(l.i, e - 0.02, if l.big { 0.10 + l.len * 0.4 } else { 0.10 }, on, l.lies, Ease::Soft, [0.0; 3]);
        self.moves_up(s, n + 1, e + 0.10);
        s.sound(e, "arm.mill.tongue", Spot::on(tip, [0.0; 3]), 0.45, 1.0);
        let e = comes_back(s, self.rig, e + 0.05, 0.62 * q * slow, Vec3::ZERO);
        let (n, loud, high) = lands(l.sort);
        s.sound(e, n, Spot::At(LAID.into()), loud * 0.4, high);
        if l.big { s.cue(e, What::Jolt(0.05)); }
        self.strap = e;
        e
    }
    /// The hoist of the cushion, or the lift: up or down, and its rope with it.
    fn hoists(&self, s: &mut Score, n: &str, t: f32, long: f32, to: f32, all: f32, rope: f32) -> f32 {
        s.pays(self.rig, self.rig.cord(if n == "lift" { "lift.rope" } else { "cushion.rope" }), t, long, (rope - to).max(rope - all).max(0.10), Ease::Soft);
        s.go(self.part(n), Dof::Y, t, long, to, Ease::Soft)
    }
    /// One of the tongs (or both, for what is heavy) has it, and it goes there: the thing goes, and the hands with it.
    #[allow(clippy::too_many_arguments)]
    fn carries(&mut self, s: &mut Score, right: bool, l: &Lot, t: f32, long: f32, to: Spot, turn: Quat, e: Ease, arc: P3) -> f32 {
        let t = if l.big { t.max(self.take.t).max(self.turn.t) } else { t.max(if right { self.take.t } else { self.turn.t }) };
        let q = s.lay(l.i, t, long, to, turn, e, arc);
        for one in if l.big { vec![true, false] } else { vec![right] } {
            let h = if one { &mut self.take } else { &mut self.turn };
            h.t = h.t.max(t);
            s.to(h, Spot::Thing(l.i, l.hold), 0.02, Ease::Line);
            until(s, h, q);
        }
        q
    }
    /// A hand comes to it and has it.
    fn grips(&mut self, s: &mut Score, right: bool, l: &Lot, t: f32, long: f32, way: Way) -> f32 {
        let mut end = t;
        for one in if l.big { vec![right, !right] } else { vec![right] } {
            let h = if one { &mut self.take } else { &mut self.turn };
            h.t = h.t.max(t - long);
            let w = match way { Way::Dir(d) if one != right => Way::Dir(Vec3::new(-d.x, d.y, d.z)), w => w };
            s.point(h, w, long * 0.8);
            s.open(h, if l.big { 1.0 } else { 0.75 }, 0.2, Ease::Soft);
            s.to(h, Spot::Thing(l.i, l.hold + if l.big { Vec3::Y * 0.16 } else { Vec3::ZERO }), long, Ease::Soft);
            if l.big { s.to(h, Spot::Thing(l.i, l.hold), 0.12, Ease::Soft); }
            s.open(h, if l.big { 0.45 } else { 0.10 }, 0.10, Ease::Snap);
            s.wait(h, 0.08);
            end = end.max(h.t);
        }
        for one in if l.big { vec![right, !right] } else { vec![right] } { let h = if one { &mut self.take } else { &mut self.turn }; h.t = end; }
        s.sound(end - 0.04, "arm.mill.clamp", Spot::thing(l.i), 0.28, 1.4);
        end
    }
    fn frees(&mut self, s: &mut Score, right: bool, l: &Lot, t: f32) {
        for one in if l.big { vec![true, false] } else { vec![right] } {
            let home_ = home(if one { "take" } else { "turn" });
            let h = if one { &mut self.take } else { &mut self.turn };
            h.t = h.t.max(t);
            s.open(h, 0.85, 0.12, Ease::Out);
            s.wait(h, 0.05);
            s.point(h, Way::Dir(Vec3::from(home_.1).normalize()), 0.4);
            s.to(h, Spot::At(Vec3::from(home_.0) + Vec3::new(0.0, 0.06, 0.0)), 0.45 * self.quick, Ease::Soft);
        }
    }

    // ---- what is done with each

    /// It is held to the light, turned over, and named. Says when she has seen enough of it.
    fn looks_at(&mut self, s: &mut Score, l: &Lot, t: f32, how: How) -> f32 {
        let q = self.quick;
        let long = 0.42 * q * if l.big { 1.5 } else { 1.0 };
        // ---- off the strap, and up
        // (what is large is taken by both hands, and one of them comes from the far side: it waits until the thing lies there)
        let t = self.grips(s, true, l, (t + if l.big { 0.30 } else { 0.0 }).max(self.held - long), 0.32 * q, Way::dir([-0.30, -0.92, 0.10]));
        self.strap = self.strap.max(t);
        let c = Vec3::from(HELD) - Vec3::Y * if l.big { (l.high * 0.5 - 0.10).max(0.0) } else { 0.0 } - Vec3::Z * if l.big { 0.10 } else { 0.0 };
        let h = self.take;
        s.point(&h, Way::dir(if l.big { [-0.35, -0.90, 0.05] } else { [-0.92, -0.20, 0.10] }), long);
        let e = self.carries(s, true, l, t, long, Spot::At(c), l.stands, Ease::Soft, [0.05, 0.0, -0.05]);
        self.faces(s, e - 0.25, 0.35, s.dice.clone().range(-5.0, 5.0), -4.0);
        // ---- the lamp goes behind it, the lens between it and her eye
        self.light.t = self.light.t.max(e - 0.35);
        s.point(&self.light, Way::To(Spot::At(c + Vec3::new(0.0, 0.05, 0.10))), 0.3);
        s.to(&mut self.light, Spot::At(c + Vec3::new(0.30, 0.22, -0.26)), 0.35 * q, Ease::Soft);
        self.glass.t = self.glass.t.max(e - 0.30);
        s.to(&mut self.glass, Spot::At(Vec3::new(-0.075, 1.735, 0.33)), 0.35 * q, Ease::Snap);
        self.says(s, e + 0.10, Self::name(l.sort));
        // ---- the other hand takes the far end of it, and it is turned about: what is on the back?
        let mut end = e + 0.25 * q;
        let looks = if how == How::Aloud && matches!(l.sort, sort::PAPER | sort::BOOK) { self.reads(s, l, c, end) } else if l.sort == sort::SOMEBODY {
            // ---- two of them, eye to eye. One bows, as well as one can without anything to bow with; and the other is made to
            self.faces(s, end + 0.05, 0.30, 0.0, -17.0);
            self.faces(s, end + 0.55, 0.40, 0.0, 1.0);
            let e = s.lay(l.i, end + 0.45, 0.30, Spot::At(c - Vec3::Y * 0.02), Quat::from_rotation_y(PI) * Quat::from_rotation_x(-0.30), Ease::Soft, [0.0; 3]);
            let e = s.lay(l.i, e + 0.10, 0.35, Spot::At(c), l.stands, Ease::Soft, [0.0; 3]);
            for h in [&mut self.take, &mut self.turn] { until(s, h, e); }
            e + 0.35 + 0.6 * self.j.cruel
        } else {
            if !l.big { self.grips(s, false, l, end + 0.05, 0.30 * q, Way::dir([0.92, -0.15, 0.10])); }
            let back = Quat::from_rotation_y(PI * s.dice.sign()) * l.stands;
            let t0 = end;
            let turn = self.carries(s, true, l, t0, 0.50 * q * if l.big { 1.6 } else { 1.0 }, Spot::At(c + Vec3::Y * 0.02), back, Ease::Soft, [0.0, 0.02, 0.0]);
            until(s, &mut self.glass, turn);
            s.to(&mut self.glass, Spot::At(Vec3::new(-0.06 + s.dice.clone().range(-0.05, 0.05), 1.71 + s.dice.clone().range(-0.05, 0.03), 0.30)), 0.22, Ease::Snap);
            if !l.big { let t = turn + 0.05; self.frees(s, false, l, t); }
            // (there is something on nearly everything, if one has a glass: it is read as well)
            if how == How::Aloud && !matches!(l.sort, sort::STUFF | sort::MONEY | sort::FOOD) && s.dice.chance(0.75) {
                self.says(s, turn + 0.30, "label");
                self.faces(s, turn + 0.15, 0.25, -5.0, -7.0);
                self.faces(s, turn + 0.45, 0.80, 6.0, -7.0);
                s.to(&mut self.glass, Spot::At(Vec3::new(0.05, 1.70, 0.32)), 0.16, Ease::Soft);
                s.to(&mut self.glass, Spot::At(Vec3::new(-0.13, 1.70, 0.32)), 0.90, Ease::Line);
                self.glass.t
            } else { turn + (0.12 + 0.5 * self.j.cruel) * q }
        };
        end = looks;
        // (of eight she asks after half; but always after the one they would have liked to keep)
        if how == How::Whose && (l.i == self.j.place || self.asked < 3 && (self.lots.len() < 5 || s.dice.chance(0.45))) { self.asked += 1; end = self.asks(s, l, end); }
        self.held = end + 0.10;
        end
    }
    /// It is read; the lamp shines through it, the lens goes along the lines. Not always to the end.
    fn reads(&mut self, s: &mut Score, l: &Lot, c: Vec3, t: f32) -> f32 {
        let lines = 3 + (self.j.cruel * 2.0) as i32 - (self.lots.len() > 5) as i32;
        self.light.t = self.light.t.max(t - 0.2);
        s.point(&self.light, Way::To(Spot::At(c)), 0.4);
        s.to(&mut self.light, Spot::At(c + Vec3::new(0.16, 0.06, -0.30)), 0.5, Ease::Soft);
        let i = light(self.rig, "light.tool");
        s.lamp(i, t, 0.4, 1.7);
        let book = l.sort == sort::BOOK;
        self.says(s, t + 0.35, if book { "book aloud" } else { "reads" });
        let mut q = t + 0.15;
        for n in 0..lines {
            let y = 1.75 - 0.026 * n as f32;
            self.glass.t = self.glass.t.max(q);
            s.to(&mut self.glass, Spot::At(Vec3::new(0.06, y, 0.32)), 0.18, Ease::Soft);
            s.to(&mut self.glass, Spot::At(Vec3::new(-0.13, y, 0.32)), 0.62 + 0.25 * self.j.cruel, Ease::Line);
            self.faces(s, q, 0.2, -5.0, -3.0 - 1.2 * n as f32);
            self.faces(s, q + 0.2, 0.6, 6.0, -3.0 - 1.2 * n as f32);
            q = self.glass.t;
            if n == 1 { self.says(s, q, if book { "book on" } else { "reads on" }); }
        }
        s.lamp(i, q + 0.2, 0.4, 1.0);
        // (enough)
        until(s, &mut self.take, q);
        let e = s.lay(l.i, q, 0.16, Spot::At(c + Vec3::new(0.05, -0.05, 0.02)), Quat::from_rotation_z(-0.25) * l.stands, Ease::Snap, [0.0; 3]);
        self.says(s, e + 0.1, "enough");
        until(s, &mut self.take, e);
        e + 0.25
    }
    /// It is held out over the desk, as far as two arms go, before all those who stand there. Well? Somebody has to say.
    fn asks(&mut self, s: &mut Score, l: &Lot, t: f32) -> f32 {
        let q = self.quick;
        self.grips(s, false, l, t + 0.05, 0.25 * q, Way::dir([0.75, -0.45, 0.30]));
        let h = self.take;
        s.point(&h, Way::dir([-0.55, -0.50, -0.65]), 0.5);
        let c = Vec3::new(0.0, 1.43 - if l.big { (l.high * 0.35).min(0.12) } else { 0.0 }, -0.44);
        let e = self.carries(s, true, l, t + 0.10, 0.62 * q, Spot::At(c), Quat::from_rotation_y(PI) * l.stands, Ease::Soft, [0.0, 0.10, 0.0]);
        self.turn.t = self.turn.t.max(t + 0.35);
        until(s, &mut self.turn, e);
        self.light.t = self.light.t.max(e - 0.4);
        s.point(&self.light, Way::To(Spot::At(c)), 0.4);
        s.to(&mut self.light, Spot::At(c + Vec3::new(0.46, 0.34, -0.10)), 0.45, Ease::Soft);
        self.says(s, e, "whose");
        // ---- she looks along the row, from the one end to the other; the thing is turned with her
        let wait = (1.5 + 0.9 * self.j.cruel) * q.max(0.8);
        self.faces(s, e, 0.4, -38.0, 3.0);
        self.faces(s, e + 0.45, wait, 38.0, 3.0);
        let mid = s.lay(l.i, e, 0.4, Spot::At(c + Vec3::new(0.05, 0.02, 0.0)), Quat::from_rotation_y(PI - 0.5) * l.stands, Ease::Soft, [0.0; 3]);
        s.lay(l.i, mid, wait * 0.8, Spot::At(c + Vec3::new(-0.05, 0.0, 0.0)), Quat::from_rotation_y(PI + 0.5) * l.stands, Ease::Soft, [0.0; 3]);
        s.say(e + wait * 0.55, Voice::Watcher, "mine");
        s.deed(e + wait * 0.7, Deed::Ask);
        let q = e + wait + 0.1;
        for h in [&mut self.take, &mut self.turn] { until(s, h, q); }
        self.says(s, q + 0.1, "thank you");
        self.faces(s, q, 0.4, 0.0, -4.0);
        let back = Vec3::from(HELD) + Vec3::new(0.10, 0.0, -0.04);
        let e = self.carries(s, true, l, q, 0.45 * self.quick, Spot::At(back), l.stands, Ease::Soft, [0.0, 0.06, 0.0]);
        if !l.big { until(s, &mut self.turn, e); self.frees(s, false, l, e); }
        e
    }
    /// Into the pan with it. She has never needed the weights: she knows what it comes to.
    fn weighs(&mut self, s: &mut Score, l: &Lot, t: f32) -> f32 {
        let q = self.quick;
        let pan = self.part("pan.r");
        let t = t.max(self.pan - 0.3);
        let h = self.take;
        s.point(&h, Way::dir([-0.10, -0.98, 0.10]), 0.35);
        let long = 0.42 * q * if l.big { 1.4 } else { 1.0 };
        let e = self.carries(s, true, l, t, long, Spot::on(pan, [0.0, 0.006 + l.half, 0.0]), l.lies, Ease::Soft, [0.10, 0.06, -0.05]);
        let (n, loud, high) = lands(l.sort);
        s.sound(e, n, Spot::on(pan, [0.0; 3]), loud * 0.5, high * 1.15);
        // (the hand opens, and stays beside it)
        for one in if l.big { vec![true, false] } else { vec![true] } { let h = if one { &mut self.take } else { &mut self.turn }; h.t = e; s.open(h, 0.9, 0.12, Ease::Out); s.to(h, Spot::at([BEAM[0] + ARM + if one { 0.16 } else { -0.20 }, BEAM[1] - PAN + 0.30 + if l.big { l.half * 2.0 } else { 0.0 }, BEAM[2] - 0.04]), 0.20, Ease::Out); }
        let deg = (1.5 + 4.2 * (1.0 + l.mass * 8.0).ln()).min(17.0);
        dips(s, self.rig, e, deg);
        if l.mass > 8.0 { s.cue(e + 0.18, What::Jolt(0.12)); s.sound(e + 0.18, "arm.mill.dropload", Spot::on(pan, [0.0; 3]), 0.5, 0.9); }
        self.faces(s, e, 0.3, -22.0, 1.0);
        let e = e + (0.42 + 0.35 * self.j.cruel) * q.max(0.75);
        e
    }
    /// On to the felt; a string round it, a knot, a number, and a stamp on that. Says when it is done.
    fn ties(&mut self, s: &mut Score, l: &Lot, t: f32) -> f32 {
        let q = self.quick;
        let k = self.tag;
        self.tag = (self.tag + 1) % TAGS.len();
        let tag = self.part(TAGS[k]);
        let t = t.max(self.tied - 0.35).max(self.tags[k]);
        // ---- out of the pan
        let e = self.grips(s, true, l, t + 0.18, 0.18, Way::dir([-0.10, -0.98, 0.10]));
        dips(s, self.rig, e + 0.08, 0.0);
        self.pan = e + 0.30;
        let at = Vec3::from(TIED) + Vec3::Y * l.half;
        let long = 0.46 * q * if l.big { 1.4 } else { 1.0 };
        let e = self.carries(s, true, l, e, long, Spot::At(at), l.lies, Ease::Soft, [0.0, 0.22, -0.06]);
        self.faces(s, e - 0.3, 0.35, 20.0, -12.0);
        // ---- the string goes round it, once each way, and is drawn tight
        let wide = ((l.wide * 0.80 + 0.012) / 0.050).clamp(0.45, 4.4);
        let on = Spot::Thing(l.i, Vec3::ZERO);
        self.cord.t = self.cord.t.max(e - 0.35);
        s.point(&self.cord, Way::dir([-0.45, -0.88, 0.12]), 0.3);
        s.to(&mut self.cord, Spot::At(at + Vec3::new(0.10, 0.12 + l.half, -0.06)), 0.32 * q, Ease::Soft);
        let r = s.rides(self.rig, tag, e - 0.10, 0.22, on, Quat::IDENTITY, Ease::Soft, [0.0, 0.16, 0.0]);
        s.go(tag, Dof::Size, e - 0.10, 0.20, wide * 1.35 - 1.0, Ease::Soft);
        let c = &mut self.cord;
        c.t = c.t.max(r - 0.04);
        for (x, y, z) in [(-0.09f32, 0.02f32, -0.08f32), (-0.09, 0.02, 0.08), (0.08, 0.02, 0.07)] { s.to(c, Spot::At(at + Vec3::new(x, y + l.half, z)), 0.085 * q.max(0.8), Ease::Line); }
        s.to(c, Spot::At(at + Vec3::new(0.12, 0.24 + l.half, -0.04)), 0.12, Ease::Hit);
        let knot = c.t;
        s.go(tag, Dof::Size, knot - 0.06, 0.07, wide - 1.0, Ease::Hit);
        s.sound(knot - 0.35, "arm.mill.thread", on, 0.35, 1.2);
        s.sound(knot, "arm.mill.knot", on, 0.45, 1.0);
        s.to(c, Spot::At(Vec3::from(home("cord").0)), 0.35, Ease::Soft);
        // ---- and the stamp, that has been on the pad meanwhile
        let st = &mut self.stamp;
        st.t = st.t.max(knot - 0.62);
        s.point(st, Way::DOWN, 0.3);
        s.to(st, Spot::at([-0.62, DESK + 0.10, 0.10]), 0.22, Ease::Soft);
        s.to(st, Spot::at([-0.62, DESK + 0.034, 0.10]), 0.08, Ease::Hit);
        s.to(st, Spot::at([-0.58, DESK + 0.16, 0.10]), 0.12, Ease::Out);
        st.t = st.t.max(knot - 0.02);
        let hit = at + Vec3::new(0.02, l.half + 0.010, -0.02);
        s.to(st, Spot::At(hit + Vec3::Y * 0.10), 0.12, Ease::Soft);
        s.to(st, Spot::At(hit), 0.08, Ease::Hit);
        let done = st.t;
        s.sound(done, "arm.mill.stampdown", Spot::At(hit), 0.6, 1.0 + 0.04 * (k as f32));
        s.cue(done, What::Jolt(0.02));
        s.to(st, Spot::at([-0.64, DESK + 0.22, 0.10]), 0.20, Ease::Out);
        for one in if l.big { vec![true, false] } else { vec![true] } { let h = if one { &mut self.take } else { &mut self.turn }; until(s, h, done - 0.05); }
        self.tied = done;
        done + 0.02
    }
    /// Off it goes, by its own way, with its number on. Says when it is gone.
    fn sends(&mut self, s: &mut Score, l: &Lot, t: f32) -> f32 {
        let q = self.quick;
        let tag = (self.tag + TAGS.len() - 1) % TAGS.len();
        let to = l.to as usize;
        let right = matches!(l.to, 2 | 3) || l.to == 7;
        let slow = if l.big { 1.5 } else { 1.0 };
        // (what is large has been carried by both; to the sides there is only one that reaches, and so the other lets go of it)
        let both = l.big;
        let one = Lot { big: l.big && l.to == 7, ..*l };
        let l = &one;
        let alone = both && !l.big;
        if alone { self.frees(s, !right, l, t); }
        let out = |s: &mut Score, t: f32, l: &Lot, to: u8| { s.deed(t, Deed::Out(l.i, to)); s.size(l.i, t + 0.02, 0.03, GONE, Ease::Line); };
        // (it does not begin before the way is free)
        let t = t.max(self.ways[to] - 0.5);
        let hold = if alone { t.max(self.take.t.min(self.turn.t)) + 0.16 } else if right || both { t } else { let e = self.grips(s, false, l, t + 0.12, 0.26 * q, Way::dir([0.45, -0.88, 0.05])); self.frees(s, true, l, e); e };
        let gone;
        match l.to {
            2 => {
                // ---- the toad: it opens, it has it, it shuts; and it rolls its eyes at whoever's it was
                let top = self.part("toad.top");
                let h = self.take;
                s.point(&h, Way::dir([0.10, -0.95, 0.15]), 0.3);
                let over = Vec3::from(TOAD) + Vec3::new(0.0, 0.30 + l.half, -0.15);
                let e = self.carries(s, true, l, hold, 0.45 * q * slow, Spot::At(over), l.lies, Ease::Soft, [0.0, 0.14, -0.05]);
                let e = e.max(self.ways[2]);
                until(s, &mut self.take, e);
                s.go(top, Dof::RX, e - 0.30, 0.20, 40.0, Ease::Snap);
                self.frees(s, true, l, e);
                let f = s.lay(l.i, e + 0.05, 0.16, Spot::On(self.part("toad"), Vec3::new(0.0, 0.115, -0.045)), l.lies, Ease::Drop, [0.0; 3]);
                out(s, f, l, 2);
                let g = s.go(top, Dof::RX, f + 0.04, 0.08, 0.0, Ease::Hit);
                s.sound(g, "arm.mill.toad", Spot::on(top, [0.0; 3]), 0.85, 1.0);
                let eye = self.part("toad.eye");
                s.go(eye, Dof::Y, g + 0.05, 0.12, -0.014, Ease::Snap);
                s.go(eye, Dof::Y, g + 0.6, 0.4, 0.0, Ease::Soft);
                self.says(s, g + 0.2, "toad");
                gone = f;
                self.ways[2] = g + 0.1;
            }
            3 => {
                // ---- the stove draws its breath: its door springs open, and what is of paper does not need to be thrown
                let door = self.part("door");
                let lung = self.part("lung");
                let d = Vec3::from(DOOR);
                let h = self.take;
                s.point(&h, Way::dir([0.80, -0.40, 0.10]), 0.4);
                let e = self.carries(s, true, l, hold, 0.45 * q * slow, Spot::At(d + Vec3::new(-0.42, 0.14, -0.16)), Quat::from_rotation_z(-0.4) * l.stands, Ease::Soft, [0.0, 0.16, -0.10]);
                let e = e.max(self.ways[3]);
                s.go(lung, Dof::Wide, e - 0.35, 0.35, 0.30, Ease::Soft);
                s.sound(e - 0.35, "arm.mill.breath", Spot::On(lung, Vec3::ZERO), 0.5, 0.7);
                s.go(door, Dof::RY, e - 0.12, 0.16, -112.0, Ease::Snap);
                s.sound(e - 0.10, "arm.mill.stove", Spot::on(door, [0.0; 3]), 0.6, 1.0);
                until(s, &mut self.take, e);
                self.frees(s, true, l, e);
                let f = s.lay(l.i, e + 0.03, 0.20, Spot::At(d + Vec3::new(0.02, 0.0, 0.03)), Quat::from_rotation_z(-1.2) * l.stands, Ease::In, [0.0, 0.05, 0.0]);
                out(s, f, l, 3);
                s.fx(f, 0.7, Fx::Fire, Spot::At(d + Vec3::new(-0.05, 0.0, -0.05)), [-0.5, 0.7, -0.4], 0.8);
                s.fx(f, 0.9, Fx::Embers, Spot::At(d + Vec3::new(-0.05, 0.05, -0.05)), [-0.4, 1.0, -0.3], 0.8);
                let i = self.rig.lamps.iter().position(|l| l.bone == crate::kit::BASE && l.rgb[2] < 0.2).unwrap_or(0);
                s.lamp(i, f, 0.06, 2.6);
                s.lamp(i, f + 0.3, 1.0, 1.0);
                s.go(lung, Dof::Wide, f + 0.05, 0.5, 0.0, Ease::Soft);
                let g = s.go(door, Dof::RY, f + 0.45, 0.14, 0.0, Ease::Hit);
                s.sound(g, "arm.mill.lid", Spot::on(door, [0.0; 3]), 0.6, 0.8);
                self.says(s, f + 0.3, "stove");
                gone = f;
                self.ways[3] = g;
            }
            4 => {
                let lid = self.part("lid");
                let c = Vec3::from(CRATE);
                let h = self.turn;
                s.point(&h, Way::dir([-0.55, -0.82, -0.10]), 0.4);
                let e = self.carries(s, false, l, hold, 0.55 * q * slow, Spot::At(c + Vec3::new(0.06, 0.78 + l.half, -0.04)), l.lies, Ease::Soft, [0.0, 0.10, -0.04]);
                let e = e.max(self.ways[4]);
                s.go(lid, Dof::RX, e - 0.35, 0.30, 108.0, Ease::Snap);
                s.sound(e - 0.30, "arm.mill.joint", Spot::on(lid, [0.0; 3]), 0.4, 1.1);
                until(s, &mut self.turn, e);
                let f = self.carries(s, false, l, e, 0.26 * q * slow, Spot::At(c + Vec3::new(0.04, 0.60 + l.half, -0.02)), l.lies, Ease::Soft, [0.0; 3]);
                // (the hand does not reach the bottom: it lets go of it over the straw)
                self.frees(s, false, l, f);
                let f = s.lay(l.i, f + 0.06, 0.22, Spot::At(c + Vec3::new(0.0, 0.28 + l.half * 0.6, 0.0)), l.lies, Ease::Drop, [0.0; 3]);
                s.sound(f, "arm.mill.rustle", Spot::At(c + Vec3::Y * 0.3), 0.5, 0.8);
                let g = s.go(lid, Dof::RX, f + 0.35, 0.20, 0.0, Ease::Hit);
                out(s, g - 0.03, l, 4);
                s.sound(g, "arm.mill.set", Spot::on(lid, [0.0; 3]), 0.6, 0.9);
                self.says(s, f + 0.2, "crate");
                gone = g;
                self.ways[4] = g;
            }
            5 => {
                // ---- the shelf. She looks the other way; and it has not been seen by anybody
                let (a, b, glove) = (self.part("curtain.l"), self.part("curtain.r"), self.part("glove"));
                let c = Vec3::from(SHELF);
                let h = self.turn;
                s.point(&h, Way::dir([-0.70, -0.20, 0.60]), 0.4);
                let e = self.carries(s, false, l, hold, 0.55 * q * slow, Spot::At(c + Vec3::new(0.16, 0.02, -0.34)), l.stands, Ease::Soft, [0.10, 0.10, -0.10]);
                let e = e.max(self.ways[5]);
                self.faces(s, e - 0.4, 0.4, -40.0, 4.0);
                for (q, x) in [(a, -1.0f32), (b, 1.0)] { s.go(q, Dof::X, e - 0.12, 0.12, x * 0.10, Ease::Snap); }
                s.go(glove, Dof::Z, e - 0.05, 0.13, -0.28, Ease::Snap);
                s.sound(e, "arm.mill.rustle", Spot::At(c), 0.35, 1.3);
                until(s, &mut self.turn, e + 0.10);
                let f = s.lay(l.i, e + 0.10, 0.08, Spot::On(glove, Vec3::new(0.0, 0.0, -0.13)), l.stands, Ease::Snap, [0.0; 3]);
                self.frees(s, false, l, f);
                let g = s.go(glove, Dof::Z, f, 0.12, 0.0, Ease::Snap);
                for q in [a, b] { s.go(q, Dof::X, g, 0.12, 0.0, Ease::Snap); }
                out(s, g + 0.02, l, 5);
                self.says(s, g + 0.6, "shelf");
                gone = g;
                self.ways[5] = g + 0.4;
            }
            6 => {
                // ---- the cushion. It is not thrown, nor turned upside down; and if it is a head, one says good evening
                let c = self.part("cushion");
                let h = self.turn;
                s.point(&h, Way::dir([-0.30, -0.94, 0.05]), 0.4);
                let (face, up) = (l.lies, l.half);
                let e = self.carries(s, false, l, hold, 0.55 * q * slow, Spot::on(c, [0.0, 0.16 + up, 0.0]), face, Ease::Soft, [0.0, 0.16, 0.0]);
                let e = e.max(self.ways[6]);
                until(s, &mut self.turn, e);
                let f = self.carries(s, false, l, e, 0.22 * q * slow, Spot::on(c, [0.0, 0.004 + up, 0.0]), face, Ease::Soft, [0.0; 3]);
                s.go(c, Dof::Long, f, 0.08, -0.12, Ease::Out);
                s.go(c, Dof::Long, f + 0.08, 0.25, 0.0, Ease::Soft);
                self.frees(s, false, l, f);
                self.says(s, f, if l.sort == sort::SOMEBODY { "upstairs" } else { "back" });
                s.hum(f + 0.2, 0.7, "arm.on.mill.rollers", Spot::on(c, [0.0; 3]), 0.35, 1.2);
                let g = s.go(c, Dof::X, f + 0.20, 0.55 * q.max(0.7), GOES, Ease::Oil);
                s.sound(g, "arm.mill.hook", Spot::on(c, [0.0, 0.4, 0.1]), 0.35, 1.4);
                s.hum(g, 0.8 * q.max(0.7), "arm.on.mill.lift", Spot::on(c, [0.0; 3]), 0.4, 0.85);
                let g = self.hoists(s, "cushion", g + 0.04, 0.85 * q.max(0.7), RISES, RISES, 1.78);
                out(s, g, l, 6);
                gone = g;
                let e = self.hoists(s, "cushion", g + 0.08, 0.50 * q.max(0.7), 0.0, RISES, 1.78);
                self.ways[6] = s.go(c, Dof::X, e, 0.35 * q.max(0.7), 0.0, Ease::Soft) + 0.05;
            }
            7 => {
                // ---- the mouth in the desk. It opens before one has said anything
                let (low, top) = (self.part("maw.low"), self.part("maw.top"));
                let h = self.take;
                s.point(&h, Way::dir([-0.20, -0.85, 0.48]), 0.4);
                let e = self.carries(s, true, l, hold, 0.40 * q * slow, Spot::At(Vec3::new(0.02, DESK + 0.10 + l.half, -0.10)), l.stands, Ease::Soft, [0.0, 0.08, 0.0]);
                let e = e.max(self.ways[7]);
                s.go(low, Dof::Y, e - 0.25, 0.22, -0.17, Ease::Snap);
                s.go(top, Dof::Y, e - 0.25, 0.22, 0.05, Ease::Snap);
                s.sound(e - 0.2, "arm.mill.jaw", Spot::At(MAW.into()), 0.5, 1.0);
                until(s, &mut self.take, e);
                let f = self.carries(s, true, l, e, 0.22 * q * slow, Spot::At(Vec3::new(0.0, 0.66, -0.07)), l.stands, Ease::Soft, [0.0; 3]);
                self.frees(s, true, l, f);
                let f = s.lay(l.i, f, 0.16, Spot::At(Vec3::new(0.0, 0.42, 0.26)), Quat::from_rotation_x(0.8) * l.stands, Ease::In, [0.0; 3]);
                for u in 0..3 {
                    let t = f + 0.02 + 0.30 * u as f32;
                    s.go(low, Dof::Y, t, 0.09, 0.035, Ease::Hit);
                    s.go(top, Dof::Y, t, 0.09, -0.030, Ease::Hit);
                    s.sound(t + 0.08, if u == 0 { "arm.mill.bite" } else { "arm.mill.chew" }, Spot::At(MAW.into()), 0.7 - 0.12 * u as f32, 0.9 + 0.08 * u as f32);
                    if u < 2 { s.go(low, Dof::Y, t + 0.12, 0.12, -0.09, Ease::Soft); s.go(top, Dof::Y, t + 0.12, 0.12, 0.02, Ease::Soft); }
                }
                let g = f + 0.75;
                for b in [low, top] { s.go(b, Dof::Y, g, 0.25, 0.0, Ease::Soft); }
                s.sound(g + 0.1, "arm.mill.swallow", Spot::At(MAW.into()), 0.6, 0.7);
                out(s, f + 0.10, l, 7);
                self.says(s, g, "mouth");
                gone = f + 0.10;
                self.ways[7] = g;
            }
            _ => {
                // ---- the lift: it lies on velvet, a bell, and up. Somebody will want it
                let lift = self.part("lift");
                let h = self.turn;
                s.point(&h, Way::dir([-0.35, -0.75, 0.55]), 0.4);
                let e = self.carries(s, false, l, hold, 0.52 * q * slow, Spot::on(lift, [0.02, 0.18 + l.half, -0.20]), l.lies, Ease::Soft, [0.05, 0.16, -0.05]);
                let e = e.max(self.ways[1]);
                until(s, &mut self.turn, e);
                let f = self.carries(s, false, l, e, 0.24 * q * slow, Spot::on(lift, [0.0, 0.016 + l.half, 0.0]), l.lies, Ease::Soft, [0.0; 3]);
                self.frees(s, false, l, f);
                s.sound(f + 0.12, "arm.mill.bell_one", Spot::on(lift, [0.0, 0.4, 0.0]), 0.45, 1.5);
                s.hum(f + 0.18, 0.8, "arm.on.mill.lift", Spot::on(lift, [0.0; 3]), 0.45, 1.2);
                let g = self.hoists(s, "lift", f + 0.18, 0.80 * q.max(0.75), UP, UP, 1.9);
                out(s, g, l, 1);
                self.says(s, f + 0.3, "store");
                gone = g;
                self.ways[1] = self.hoists(s, "lift", g + 0.08, 0.60 * q.max(0.75), 0.0, UP, 1.9) + 0.05;
            }
        }
        if !self.tagged { return gone; }
        // (its number goes where it goes; and there is another one on the hook)
        let b = self.part(TAGS[tag]);
        s.go(b, Dof::Size, gone, 0.04, -1.0, Ease::Line);
        s.returns(self.rig, b, gone + 0.15, 0.02, Ease::Line, [0.0; 3]);
        s.go(b, Dof::Size, gone + 0.30, 0.15, 0.0, Ease::Soft);
        self.tags[tag] = gone + 0.45;
        gone
    }
    /// The bars come down, the hands go home, she reads over what she has written; and the strap wipes the desk.
    fn ends(&mut self, s: &mut Score, t: f32) {
        self.says(s, t + 0.1, "closes");
        let b = self.part("bars");
        for h in [&mut self.light, &mut self.take, &mut self.cord, &mut self.glass, &mut self.turn, &mut self.stamp] { h.t = h.t.max(t - 0.2); s.home(h, 1.0); }
        let tip = self.part("tip");
        let t0 = t.max(self.strap);
        for (n, x) in [-0.36f32, 0.05, -0.30, 0.0].into_iter().enumerate() { s.go(tip, Dof::X, t0 + 0.24 * n as f32, 0.24, x, Ease::Soft); }
        s.sound(t0, "arm.mill.wipe", Spot::on(tip, [0.0; 3]), 0.35, 0.9);
        self.faces(s, t, 0.6, 0.0, -14.0);
        self.faces(s, t + 0.9, 0.6, 0.0, 0.0);
        let e = s.go(b, Dof::Y, t + 0.8, 0.42, 0.0, Ease::Hit);
        s.sound(e, "arm.mill.bars", Spot::on(b, [0.0; 3]), 0.6, 0.9);
        dips(s, self.rig, t, 0.0);
        s.end(e + 0.35);
    }

    // ---- what can be asked of it

    /// One thing after the other; while the one gets its string, the next is held to the light.
    fn each(&mut self, s: &mut Score, how: How) {
        let mut t = self.begins(s);
        let lots = self.lots.clone();
        let mut end = t + 1.2;
        if lots.is_empty() { self.says(s, t + 0.8, "nothing"); self.faces(s, t + 0.6, 0.5, 30.0, 0.0); }
        for (n, l) in lots.iter().enumerate() {
            // (the next is fetched as soon as the hand that takes it will be free by the time it is there)
            let e = self.fetches(s, n, (self.take.t - 1.0 * self.quick).max(t));
            let e = self.looks_at(s, l, e, how);
            let e = self.weighs(s, l, e);
            if n % 3 == 0 && !matches!(l.sort, sort::SOMEBODY) { self.says(s, e - 0.1, "price"); }
            let e = self.ties(s, l, e);
            end = end.max(self.sends(s, l, e));
            t = e;
        }
        self.ends(s, end + 0.3);
    }

    /// In a heap. All of it into the riddle, and shaken; and what is in it then hangs in the pan, and has one price.
    fn in_a_heap(&mut self, s: &mut Score) {
        self.tagged = false;
        let t = self.begins(s);
        self.quick *= 0.72;
        let rid = self.part("riddle");
        let (small, large): (Vec<Lot>, Vec<Lot>) = self.lots.iter().partition(|l| !l.big);
        let mut end = t + 1.0;
        if small.is_empty() && large.is_empty() { self.says(s, t + 0.8, "nothing"); }
        if !small.is_empty() {
            // ---- it is taken off its nail, by both hands
            for (h, x) in [(&mut self.take, 1.0f32), (&mut self.turn, -1.0)] {
                h.t = h.t.max(0.1);
                s.point(h, Way::dir([-x * 0.80, -0.50, 0.10]), 0.4);
                s.open(h, 0.7, 0.2, Ease::Soft);
                s.to(h, Spot::on(rid, [x * 0.27, 0.0, 0.0]), 0.55, Ease::Soft);
                s.open(h, 0.05, 0.1, Ease::Snap);
            }
            let q = self.take.t.max(self.turn.t);
            let over = Vec3::new(0.06, 1.26, 0.10);
            let q = s.rides(self.rig, rid, q, 0.55, Spot::At(over), Quat::IDENTITY, Ease::Soft, [0.0, 0.10, -0.10]);
            self.says(s, q - 0.2, "heap");
            // ---- the strap brings all of it, in one go or in two, and throws it in
            let tip = self.part("tip");
            let mut e = q - 1.2;
            for (g, lot) in small.chunks(4).enumerate() {
                let came = self.lots[g * 4..(g * 4 + 4).min(small.len())].iter().map(|l| l.came).fold(0.0, f32::max);
                e = goes_out(s, self.rig, e.max(self.strap).max(0.2).max(came - 0.45), 0.52, Vec3::new(STOP + 0.15, BELT[1] + 0.012, BELT[2] - 0.04));
                self.moves_up(s, g * 4 + lot.len(), e + 0.12);
                for (n, l) in lot.iter().enumerate() { let on = Spot::on(tip, [-0.055 + 0.11 * (n % 2) as f32, 0.010 + l.half, -0.07 + 0.09 * (n / 2) as f32]); s.lay(l.i, e - 0.05, 0.12, on, l.lies, Ease::Soft, [0.0, 0.03, 0.0]); }
                e = comes_back(s, self.rig, e + 0.08, 0.62, Vec3::ZERO).max(q + 0.05);
                s.go(tip, Dof::RX, e, 0.10, 26.0, Ease::Snap);
                s.go(tip, Dof::RX, e + 0.14, 0.25, 0.0, Ease::Soft);
                for (n, l) in lot.iter().enumerate() {
                    let at = self.in_the_riddle(g * 4 + n, l);
                    let turn = Quat::from_rotation_y(s.dice.range(-2.0, 2.0)) * l.lies;
                    let f = s.lay(l.i, e + 0.02 + 0.03 * n as f32, 0.30, Spot::On(rid, at), turn, Ease::Line, [0.0, 0.16, 0.0]);
                    let (what, loud, high) = lands(l.sort);
                    s.sound(f, what, Spot::on(rid, [0.0; 3]), loud * 0.5, high);
                }
                self.strap = e + 0.4;
                e += 0.35;
            }
            // ---- and is shaken: to and fro, to and fro; what is in it goes round
            let shakes = 1.3 + 0.6 * self.j.cruel;
            let mut q = e;
            let mut x = 1.0f32;
            while q < e + shakes { let far = s.dice.range(0.05, 0.085); s.rides(self.rig, rid, q, 0.15, Spot::At(over + Vec3::new(far * x, 0.012 * x, 0.0)), Quat::from_rotation_z(0.10 * x), Ease::Soft, [0.0; 3]); x = -x; q += 0.15; }
            s.hum(e, shakes, "arm.on.mill.riddle", Spot::on(rid, [0.0; 3]), 0.6, 1.2);
            for (n, l) in small.iter().enumerate() {
                let mut u = e + 0.02 * n as f32;
                let mut k = n;
                while u + 0.2 < e + shakes {
                    k += 1 + s.dice.below(2);
                    let long = s.dice.range(0.13, 0.20);
                    let at = self.in_the_riddle(k, l) + Vec3::new(s.dice.range(-0.03, 0.03), 0.0, s.dice.range(-0.03, 0.03));
                    let turn = Quat::from_rotation_y(s.dice.range(-3.0, 3.0)) * l.lies;
                    let up = s.dice.range(0.02, 0.09);
                    s.lay(l.i, u, long, Spot::On(rid, at), turn, Ease::Line, [0.0, up, 0.0]);
                    if s.dice.chance(0.25) { let (what, loud, high) = lands(l.sort); s.sound(u + long, what, Spot::on(rid, [0.0; 3]), loud * 0.25, high * 1.2); }
                    u += long;
                }
                let at = self.in_the_riddle(n, l);
                s.lay(l.i, e + shakes - 0.02, 0.10, Spot::On(rid, at), l.lies, Ease::Soft, [0.0; 3]);
            }
            self.faces(s, e, 0.3, 0.0, -8.0);
            s.fx(e + 0.2, shakes, Fx::Dust, Spot::on(rid, [0.0, -0.05, 0.0]), [0.0, -1.0, 0.0], 0.5);
            // ---- riddle and all into the pan
            let pan = self.part("pan.r");
            let q = s.rides(self.rig, rid, e + shakes + 0.08, 0.45, Spot::on(pan, [0.0, 0.056, 0.0]), Quat::IDENTITY, Ease::Soft, [0.0, 0.10, -0.04]);
            let all: f32 = small.iter().map(|l| l.mass).sum();
            for h in [&mut self.take, &mut self.turn] { until(s, h, q + 0.02); s.open(h, 0.8, 0.12, Ease::Out); }
            for (h, x) in [(&mut self.take, 0.30f32), (&mut self.turn, -0.42)] { s.to(h, Spot::at([BEAM[0] + ARM + x, BEAM[1] - PAN + 0.34, BEAM[2] - 0.06]), 0.22, Ease::Out); }
            dips(s, self.rig, q, (3.0 + 4.2 * (1.0 + all * 8.0).ln()).min(17.0));
            self.faces(s, q, 0.3, -22.0, 0.0);
            self.says(s, q + 0.35, "by the pound");
            let mut t = q + 0.80 + 0.5 * self.j.cruel;
            for l in &small {
                // (each is only picked out and thrown where it belongs)
                let right = matches!(l.to, 2 | 3 | 7);
                let e = self.grips(s, right, l, t.max(if right { self.take.t } else { self.turn.t } + 0.15), 0.18, Way::dir([if right { -0.15 } else { 0.55 }, -0.95, 0.10]));
                let at = Vec3::new(if right { 0.60 } else { 0.10 }, 1.52, 0.02);
                let e = self.carries(s, right, l, e, 0.20, Spot::At(at), l.lies, Ease::Out, [0.0; 3]);
                end = end.max(self.sends(s, l, e));
                t = e - 0.05;
            }
            dips(s, self.rig, t, 0.0);
            for (h, x) in [(&mut self.take, 1.0f32), (&mut self.turn, -1.0)] { h.t = h.t.max(end - 0.3).max(t + 0.3); s.to(h, Spot::on(rid, [x * 0.27, 0.0, 0.0]), 0.35, Ease::Soft); s.open(h, 0.05, 0.1, Ease::Snap); }
            let q = self.take.t.max(self.turn.t);
            let q = s.returns(self.rig, rid, q, 0.55, Ease::Soft, [0.0, 0.12, -0.06]);
            for h in [&mut self.take, &mut self.turn] { until(s, h, q); s.open(h, 0.7, 0.1, Ease::Out); }
            end = end.max(q);
        }
        // ---- what does not go into a riddle is taken by its corners
        for (n, l) in large.iter().enumerate() {
            let e = self.fetches(s, small.len() + n, end - 0.9);
            let e = self.grips(s, true, l, e + 0.28, 0.3, Way::dir([-0.30, -0.92, 0.10]));
            self.strap = self.strap.max(e);
            let e = self.weighs(s, l, e);
            self.says(s, e - 0.2, Self::name(l.sort));
            let e = self.grips(s, true, l, e + 0.15, 0.2, Way::dir([-0.10, -0.98, 0.10]));
            dips(s, self.rig, e + 0.1, 0.0);
            let e = self.carries(s, true, l, e, 0.45, Spot::At(Vec3::new(0.0, 1.30 + l.half, -0.02)), l.lies, Ease::Soft, [0.0, 0.10, 0.0]);
            end = self.sends(s, l, e);
        }
        self.ends(s, end + 0.2);
    }
    /// The n-th place in the riddle.
    fn in_the_riddle(&self, n: usize, l: &Lot) -> Vec3 {
        let a = n as f32 * 2.4 + 0.5;
        let r = if n % 8 == 0 { 0.02 } else { 0.075 + 0.055 * (n % 3) as f32 };
        let r = r.min((0.235 - l.wide).max(0.0));
        Vec3::new(a.cos() * r, 0.010 + l.half + 0.006 * (n % 8) as f32, a.sin() * r)
    }

    /// Back upstairs. They come with their numbers on; the string is cut, the number rubbed out as if it had never been; and it all goes up on the cushion.
    fn back_up(&mut self, s: &mut Score) {
        let mut t = self.begins(s);
        let lots = self.lots.clone();
        self.says(s, t + 0.9, "back");
        let mut end = t + 1.2;
        // (as many of them as there are strings have one on from the first)
        let on = |l: &Lot| ((l.wide * 0.80 + 0.012) / 0.050).clamp(0.45, 4.4) - 1.0;
        for (n, l) in lots.iter().enumerate().take(TAGS.len()) { let b = self.part(TAGS[n]); s.rides(self.rig, b, 0.0, 0.0, Spot::Thing(l.i, Vec3::ZERO), Quat::IDENTITY, Ease::Line, [0.0; 3]); s.set(b, Dof::Size, on(l)); }
        for (n, l) in lots.iter().enumerate() {
            let q = self.quick;
            let k = n % TAGS.len();
            let tag = self.part(TAGS[k]);
            if n >= TAGS.len() { let u = self.tags[k].max(0.1); s.rides(self.rig, tag, u, 0.02, Spot::Thing(l.i, Vec3::ZERO), Quat::IDENTITY, Ease::Line, [0.0; 3]); s.go(tag, Dof::Size, u + 0.05, 0.05, on(l), Ease::Line); }
            let e = self.fetches(s, n, (self.take.t - 0.9 * q).max(t));
            let e = self.grips(s, true, l, e + if l.big { 0.28 } else { 0.0 }, 0.30 * q, Way::dir([-0.30, -0.92, 0.10]));
            self.strap = self.strap.max(e);
            let at = Vec3::from(TIED) + Vec3::Y * l.half + Vec3::X * 0.06;
            let e = self.carries(s, true, l, e.max(self.tied - 0.2), 0.42 * q * if l.big { 1.5 } else { 1.0 }, Spot::At(at), l.lies, Ease::Soft, [0.0, 0.18, -0.05]);
            self.faces(s, e - 0.3, 0.35, 16.0, -12.0);
            self.glass.t = self.glass.t.max(e - 0.3);
            s.to(&mut self.glass, Spot::At(at + Vec3::new(-0.02, 0.46, 0.10)), 0.3, Ease::Soft);
            if n % 2 == 0 { self.says(s, e, "whose was"); }
            // ---- snip
            self.cord.t = self.cord.t.max(e - 0.35);
            s.point(&self.cord, Way::dir([-0.45, -0.88, 0.12]), 0.3);
            s.to(&mut self.cord, Spot::At(at + Vec3::new(0.09, 0.09 + l.half, -0.05)), 0.32 * q, Ease::Soft);
            s.to(&mut self.cord, Spot::At(at + Vec3::new(0.02, 0.015 + l.half, 0.0)), 0.12, Ease::Hit);
            let c = self.cord.t;
            s.sound(c, "arm.mill.snip", Spot::At(at), 0.5, 1.0);
            s.to(&mut self.cord, Spot::At(at + Vec3::new(0.12, 0.20 + l.half, -0.05)), 0.18, Ease::Out);
            s.go(tag, Dof::Size, c, 0.06, on(l) + 0.35, Ease::Snap);
            // (it falls before the mouth, and that has it)
            let f = s.rides(self.rig, tag, c + 0.08, 0.16, Spot::At(Vec3::new(-0.10, DESK + 0.03, -0.06)), Quat::from_rotation_y(1.0), Ease::Soft, [0.0, 0.10, 0.0]);
            let f = s.rides(self.rig, tag, f, 0.24, Spot::At(Vec3::new(-0.05, 0.45, 0.10)), Quat::from_rotation_x(2.0), Ease::Drop, [0.0; 3]);
            let (low, top) = (self.part("maw.low"), self.part("maw.top"));
            if f > self.ways[7] + 0.3 { s.go(low, Dof::Y, f - 0.22, 0.14, -0.10, Ease::Snap); s.go(top, Dof::Y, f - 0.22, 0.14, 0.03, Ease::Snap); s.go(low, Dof::Y, f, 0.08, 0.0, Ease::Hit); s.go(top, Dof::Y, f, 0.08, 0.0, Ease::Hit); s.sound(f + 0.07, "arm.mill.tooth", Spot::At(MAW.into()), 0.4, 1.1); self.ways[7] = f + 0.1; }
            s.go(tag, Dof::Size, f, 0.05, -1.0, Ease::Line);
            s.returns(self.rig, tag, f + 0.10, 0.02, Ease::Line, [0.0; 3]);
            self.tags[k] = f + 0.2;
            if n + TAGS.len() >= lots.len() { s.go(tag, Dof::Size, f + 0.2, 0.15, 0.0, Ease::Soft); }
            // ---- rubbed out, with the back of the stamp
            let st = &mut self.stamp;
            st.t = st.t.max(c - 0.05);
            s.point(st, Way::DOWN, 0.25);
            s.to(st, Spot::At(at + Vec3::new(-0.04, 0.05 + l.half, -0.02)), 0.22 * q.max(0.7), Ease::Soft);
            for u in 0..4 { s.to(st, Spot::At(at + Vec3::new(if u % 2 == 0 { 0.045 } else { -0.045 }, 0.010 + l.half, -0.02)), 0.085, Ease::Line); }
            s.sound(st.t - 0.3, "arm.mill.wipe", Spot::At(at), 0.35, 1.4);
            s.to(st, Spot::at([-0.64, DESK + 0.24, 0.10]), 0.18, Ease::Out);
            let done = st.t - 0.12;
            for one in if l.big { vec![true, false] } else { vec![true] } { let h = if one { &mut self.take } else { &mut self.turn }; until(s, h, done - 0.1); }
            self.tied = done;
            self.tagged = false;
            end = end.max(self.sends(s, l, done));
            t = done;
        }
        if lots.is_empty() { self.says(s, t + 0.8, "nothing"); }
        self.ends(s, end + 0.3);
    }
}
/// What is heard as such a thing is laid down: what, how loud, how high.
fn lands(what: u8) -> (&'static str, f32, f32) {
    match what {
        sort::PAPER => ("arm.mill.leaf", 0.6, 1.1),
        sort::MONEY => ("arm.mill.coins", 0.8, 1.0),
        sort::TRINKET => ("arm.mill.coin", 0.8, 1.15),
        sort::TOOL | sort::WEAPON => ("arm.mill.clang", 0.7, 1.2),
        sort::FOOD | sort::CLOTH => ("arm.mill.felt", 0.8, 0.8),
        sort::BOTTLE => ("arm.mill.ring1", 0.7, 0.8),
        sort::BOOK => ("arm.mill.drop", 0.6, 1.3),
        sort::STUFF | sort::BAG => ("arm.mill.dropload", 0.7, 1.0),
        sort::SOMEBODY => ("arm.mill.felt", 0.8, 0.65),
        _ => ("arm.mill.drop", 0.7, 0.9),
    }
}

pub const LINES: &[Line] = {
    use crate::score::Voice::*;
    use Temper::*;
    const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line { Line { who, about, temper, text } }
    &[
        l(Head, "next", Any, "And what have we here?"),
        l(Head, "next", Exact, "One at a time. It has all got a time."),
        l(Head, "next", Fond, "Now then. Who have you been, I wonder?"),
        l(Head, "next", Sour, "More. There's always more. Nobody travels light any longer."),
        l(Head, "next", Soft, "I shan't be long with it. I only have to say what it is."),
        l(Head, "next", Keen, "Oh, a full bag! On the desk with it, all of it!"),
        l(Head, "nothing", Any, "Nothing. Well. It happens."),
        l(Head, "nothing", Exact, "Nought received. Nought given for it. That is in order."),
        l(Head, "nothing", Sour, "They ring the bell for that."),
        // ---- what it is
        l(Head, "paper", Any, "Paper. With something on it."),
        l(Head, "paper", Exact, "{thing}. Folded in four, then in eight, then in sixteen."),
        l(Head, "paper", Fond, "Look at the folds. It has been taken out so often that it has come apart in four."),
        l(Head, "paper", Sour, "Paper. It weighs nothing, and they carry on as if it were lead."),
        l(Head, "paper", Soft, "Oh. That's been kept. I'd hoped that it was only a bill."),
        l(Head, "paper", Keen, "There's something on the back! Shall I? I will!"),
        l(Head, "money", Any, "Money. That I don't have to describe."),
        l(Head, "money", Exact, "Coin. Counted. I shall be believed."),
        l(Head, "money", Fond, "Every one of them polished by a thumb. {they} held on to those till the last."),
        l(Head, "money", Sour, "Is that all? One would think that they'd save up for it."),
        l(Head, "money", Soft, "It isn't much. It must have felt like a good deal, in a pocket."),
        l(Head, "money", Keen, "It rings! Listen, it rings!"),
        l(Head, "trinket", Any, "One of those small things that shine."),
        l(Head, "trinket", Exact, "{thing}. One. Polished on the one side, where a thumb goes."),
        l(Head, "trinket", Fond, "Isn't that pretty. It isn't worth anything. But isn't it pretty."),
        l(Head, "trinket", Sour, "Forty of those in the drawer. Nobody has ever asked for one."),
        l(Head, "trinket", Soft, "There's a name scratched into it. I shan't say it."),
        l(Head, "trinket", Keen, "What does it do? Does it do something? What does it do?"),
        l(Head, "tool", Any, "A tool. That's a pity. That was in use this morning."),
        l(Head, "tool", Exact, "{thing}. Used every day, and wiped every evening."),
        l(Head, "tool", Fond, "Look how that's worn. One can see that {they} was left-handed."),
        l(Head, "tool", Sour, "That's good for something, at any rate."),
        l(Head, "tool", Soft, "{they}'ll have wondered whether {they}'d still need it."),
        l(Head, "food", Any, "Something to eat. That was for later."),
        l(Head, "food", Exact, "{thing}. It will not keep, and neither will {they}."),
        l(Head, "food", Fond, "{they}'d packed a dinner. {they} thought that {they}'d be home late."),
        l(Head, "food", Sour, "I don't know why I'm shown food. I haven't had a stomach for nine years."),
        l(Head, "food", Soft, "It's wrapped up twice. That was meant to last."),
        l(Head, "bottle", Any, "A bottle. One mustn't ask."),
        l(Head, "bottle", Exact, "{thing}. Two thirds full. I say two thirds."),
        l(Head, "bottle", Fond, "Hidden from everybody but the one who'd hidden it."),
        l(Head, "bottle", Sour, "Somebody will have drunk that before it's upstairs. I know this house."),
        l(Head, "cloth", Any, "Something to put on. Folded."),
        l(Head, "cloth", Exact, "Mended four times. By four different people."),
        l(Head, "cloth", Fond, "Somebody made that for {them}. One can always tell. The stitches don't match."),
        l(Head, "cloth", Sour, "Moths."),
        l(Head, "book", Any, "A book. {they}'d got as far as there."),
        l(Head, "book", Exact, "{thing}. The place is marked with a hair."),
        l(Head, "book", Fond, "Oh, I know this one. I shouldn't have told {them} how it ends."),
        l(Head, "book", Soft, "It isn't finished. {they} hadn't finished it."),
        l(Head, "weapon", Any, "Well, well. And did it help?"),
        l(Head, "weapon", Exact, "{thing}. Clean. It has never been used. It never is."),
        l(Head, "weapon", Sour, "They all bring one. It lies there next to the ones of all the others who brought one."),
        l(Head, "weapon", Keen, "Is it sharp? Try it! Try it on something!"),
        l(Head, "part", Any, "That's a part of somebody. Not of the one it was on."),
        l(Head, "part", Exact, "{thing}. A spare, or a keepsake. I write spare."),
        l(Head, "part", Fond, "{they}'s carried that about for a long time. Whose were you, then?"),
        l(Head, "part", Soft, "It moved. It hasn't been told yet."),
        l(Head, "somebody", Any, "Good evening."),
        l(Head, "somebody", Exact, "Good evening. You're not on the list. That's to your credit."),
        l(Head, "somebody", Fond, "Good evening, my dear. In a bag! What will they think of next."),
        l(Head, "somebody", Sour, "Oh, it's one of us. Good evening. Mind the string."),
        l(Head, "somebody", Soft, "Good evening. Don't look at the desk. Look at me. I'm only a head as well."),
        l(Head, "somebody", Keen, "Somebody! There's somebody in it! Good evening! What was it like, in the bag?"),
        l(Head, "stuff", Any, "I don't know what one calls that. It comes by the pound."),
        l(Head, "stuff", Exact, "Goods, loose. Gross weight. I say nothing about net."),
        l(Head, "stuff", Sour, "And they drag that all the way here on their backs. Thank you very much."),
        l(Head, "stuff", Keen, "That's heavy! Did you see the pan? Did you see the pan go?"),
        l(Head, "bag", Any, "The bag itself. One forgets that that's something too."),
        l(Head, "bag", Exact, "One bag, empty. The strap has been mended four times."),
        l(Head, "bag", Fond, "It has gone quite flat. They always look so surprised, afterwards."),
        l(Head, "bag", Soft, "There's a crumb in the corner. I'm leaving the crumb."),
        // ---- what it is worth
        l(Head, "price", Any, "I've seen worse."),
        l(Head, "price", Any, "That's what that comes to. I don't make the pounds."),
        l(Head, "price", Exact, "Two and a quarter. {they}'d have said more. They always would."),
        l(Head, "price", Fond, "It's worth nothing at all, poor thing. We'll put down four."),
        l(Head, "price", Sour, "Hardly moves it."),
        l(Head, "price", Soft, "I've put it down for more than it is. Don't tell the balance."),
        l(Head, "price", Keen, "It's right down! Look, and the other one's right up!"),
        // ---- where it goes
        l(Head, "store", Any, "Up. Somebody will want that."),
        l(Head, "store", Exact, "Store. Third shelf. With whose it was on the card, for those who care for that."),
        l(Head, "store", Fond, "Up you go, and be bought by somebody nice."),
        l(Head, "store", Sour, "Up. It'll be back. It's always back."),
        l(Head, "store", Soft, "Perhaps {they}'ll have a friend who sees it in the window."),
        l(Head, "toad", Any, "The toad has it. The toad never gives any back."),
        l(Head, "toad", Exact, "Entered as fees."),
        l(Head, "toad", Sour, "That one eats better than I do."),
        l(Head, "toad", Keen, "Snap!"),
        l(Head, "stove", Any, "One can't keep everything that's been written."),
        l(Head, "stove", Exact, "Contents known. Original not required."),
        l(Head, "stove", Fond, "I shall remember it for {them}. That's something. That's better than paper."),
        l(Head, "stove", Sour, "Warm, at any rate."),
        l(Head, "stove", Soft, "I read it first. I always read them first. Somebody ought to."),
        l(Head, "crate", Any, "That's only being kept. In case somebody comes."),
        l(Head, "crate", Exact, "K. Until called for."),
        l(Head, "crate", Soft, "That one goes in the straw. {they} may be fetched. Some are."),
        l(Head, "crate", Sour, "Straw. As if it were eggs."),
        l(Head, "shelf", Any, "I didn't see that."),
        l(Head, "shelf", Exact, "One item, missing. It is always one item."),
        l(Head, "shelf", Fond, "Well, they're badly paid. One closes an eye."),
        l(Head, "shelf", Sour, "Go on, then. I'm only a head."),
        l(Head, "upstairs", Any, "You're somebody. You go upstairs, and across the scales like everybody."),
        l(Head, "upstairs", Fond, "On the cushion with you. It's velvet. I asked for velvet."),
        l(Head, "upstairs", Soft, "Shut your eyes till you're up. It rattles a little."),
        l(Head, "upstairs", Sour, "There goes another one who'll be wanting a shelf."),
        l(Head, "mouth", Any, "Nobody would have wanted that."),
        l(Head, "mouth", Exact, "Written off."),
        l(Head, "mouth", Fond, "I'm sorry about that. It isn't me. It's the desk."),
        l(Head, "mouth", Sour, "It isn't particular."),
        l(Head, "mouth", Keen, "Crunch! Did you hear that? Crunch!"),
        // ---- in a heap
        l(Head, "heap", Any, "All together, then. It comes to the same."),
        l(Head, "heap", Exact, "Mixed lot. I shall not be asked for particulars."),
        l(Head, "heap", Fond, "I do beg {their} pardon. One ought to look at each."),
        l(Head, "heap", Sour, "In with it. I've been here since four."),
        l(Head, "heap", Soft, "They've been in one pocket all this while. They may as well stay together."),
        l(Head, "heap", Keen, "Into the riddle! That's my favourite, the riddle!"),
        l(Head, "by the pound", Any, "So that's a life. By the pound."),
        l(Head, "by the pound", Exact, "One pound eleven, including dust."),
        l(Head, "by the pound", Fond, "It never comes to as much as one would like."),
        l(Head, "by the pound", Sour, "Yesterday's was more."),
        l(Head, "by the pound", Keen, "Guess! Go on, guess! Wrong!"),
        // ---- read aloud
        l(Head, "reads", Any, "\"My dear. It begins with My dear. They nearly all begin with My dear.\""),
        l(Head, "reads", Any, "\"You ask how the arm is. It is very good. One hardly knows that it was somebody else's.\""),
        l(Head, "reads", Exact, "\"Received with thanks. The other half to follow.\" It did not follow."),
        l(Head, "reads", Fond, "\"The key is where it always is. The cat has got used to the new people.\""),
        l(Head, "reads", Sour, "\"I hope that this finds you well.\" It has found me."),
        l(Head, "reads", Soft, "\"When you have a day off, come and see the beans. They are up to the window.\" There's no date on it."),
        l(Head, "reads", Keen, "\"Burn this when you have read it.\" Oh! Oh, may I?"),
        // (what is scratched, stamped or sewn into whatever it is)
        l(Head, "label", Any, "\"Made in this house.\" So were we all."),
        l(Head, "label", Exact, "\"Not to be taken out of the canteen.\" It has been taken out of the canteen."),
        l(Head, "label", Fond, "Two letters, and a plus between them. Oh, look at that."),
        l(Head, "label", Sour, "\"For long service.\" It doesn't say how long."),
        l(Head, "label", Soft, "\"Come back soon.\" It's nearly rubbed off."),
        l(Head, "label", Keen, "\"Do not open.\" It's been opened! Somebody's opened it!"),
        // (and out of a book)
        l(Head, "book aloud", Any, "\"Chapter nine, in which nothing is found.\" I know how they feel."),
        l(Head, "book aloud", Exact, "Page one hundred and four, line six. \"She shut the door behind her.\" The page is quite worn there."),
        l(Head, "book aloud", Fond, "\"And they sat up until the lamp went out.\" Oh, that's a good place."),
        l(Head, "book aloud", Sour, "\"To be returned by the fourteenth.\" It wasn't."),
        l(Head, "book aloud", Soft, "There's something in pencil beside it. It says: so do I."),
        l(Head, "book aloud", Keen, "Who did it? It's always on the last page! Shall I look at the last page?"),
        l(Head, "book on", Any, "\"It was raining, as it always rained when he came to the bridge.\""),
        l(Head, "book on", Exact, "Here {they} has turned the corner down. And here. And here {they} has smoothed it out again."),
        l(Head, "book on", Fond, "I could go on with this for hours. They don't let me."),
        l(Head, "book on", Sour, "And so on. People walk up and down and look at the sea."),
        l(Head, "book on", Soft, "I'm leaving out the next bit. Somebody goes away in it."),
        l(Head, "book on", Keen, "It was the gardener! It says so here! It was the gardener!"),
        l(Head, "reads on", Any, "\"I have kept your place at the table. It looks odd, but I have kept it.\""),
        l(Head, "reads on", Exact, "Four words crossed out here. One can read them very well."),
        l(Head, "reads on", Fond, "\"We laughed so much that the neighbours knocked. Then they laughed as well.\""),
        l(Head, "reads on", Sour, "And so on. And the weather. And so on."),
        l(Head, "reads on", Soft, "I'll read this bit to myself, if nobody minds."),
        l(Head, "reads on", Keen, "It gets better! It says here"),
        l(Head, "enough", Any, "And that's enough of that."),
        l(Head, "enough", Exact, "There is a second page. It is of no interest to the works."),
        l(Head, "enough", Fond, "The end of it I leave to {them}."),
        l(Head, "enough", Sour, "They never say anything on the last page."),
        l(Head, "enough", Soft, "No. I'd rather not say how it goes on."),
        // ---- whose is this
        l(Head, "whose", Any, "Whose is this? Come along. It belongs to somebody."),
        l(Head, "whose", Exact, "Whose is this? I ask three times. This is the first and the third."),
        l(Head, "whose", Fond, "Does anybody know this one? Nobody's going to be cross."),
        l(Head, "whose", Sour, "Whose? I can wait. I've got nowhere to go either."),
        l(Head, "whose", Soft, "You needn't put your hand up. You could just look away."),
        l(Head, "whose", Keen, "Whose is it? Is it yours? Is it hers? It's hers!"),
        l(Head, "thank you", Any, "Thank you. That was all."),
        l(Head, "thank you", Exact, "Thank you. It's always the one who looks at the floor."),
        l(Head, "thank you", Sour, "There. That didn't hurt."),
        l(Head, "thank you", Soft, "I shouldn't have asked. I have to ask."),
        l(Watcher, "mine", Any, "That's not mine. That's nobody's. I've never seen that."),
        l(Watcher, "mine", Any, "That's mine. Oh. That's mine."),
        l(Watcher, "mine", Pleads, "It's mine. Please, it's mine, could I hold it while I wait?"),
        l(Watcher, "mine", Bargains, "It's mine if I may have it back. If I mayn't, it isn't."),
        l(Watcher, "mine", Fights, "It's mine, and you know it's mine!"),
        l(Watcher, "mine", Talks, "It does look like one I had. They made a good many of those."),
        l(Watcher, "mine", Warns, "Don't say anything. Whosever it is, don't say anything."),
        l(Watcher, "mine", Proud, "I shall not say whose it is."),
        l(Watcher, "mine", Numb, "It used to be mine."),
        // ---- and back again
        l(Head, "back", Any, "It all goes back. That's a sentence one has to practise."),
        l(Head, "back", Exact, "Form nine. Granted. I have had to look up how that's done."),
        l(Head, "back", Fond, "You're going home! All of you! There's only the string to cut."),
        l(Head, "back", Sour, "First on with the string, then off with the string."),
        l(Head, "back", Soft, "{they}'s got out. {they}'s up there, and has asked for it. All of it, by name."),
        l(Head, "back", Keen, "Snip! Snip! That's so much nicer than knots!"),
        l(Head, "whose was", Any, "There. You were never here."),
        l(Head, "whose was", Exact, "Number void. The book has a hole in it now. I don't care for that."),
        l(Head, "whose was", Fond, "Give {them} my regards. {they} won't know from whom."),
        l(Head, "whose was", Soft, "I'd got rather used to that one."),
        l(Head, "closes", Any, "Next."),
        l(Head, "closes", Exact, "Drawn, ruled off, and signed. By me. With my chin."),
        l(Head, "closes", Fond, "One knows them quite well, by the end. And one's never seen them."),
        l(Head, "closes", Sour, "That's that. Is it dark yet?"),
        l(Head, "closes", Soft, "I hope that they don't ask me what it came to."),
        l(Head, "closes", Keen, "Is that all? Is there really no more?"),
    ]
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::Figure;
    use crate::check::moment;
    use crate::score::What;

    fn job(o: u8, n: u64) -> Job {
        let v: [&[(&str, u8)]; 6] = [
            &[("letter", 3), ("coins", 2), ("key", 1)],
            &[("head", 6)],
            &[("letter", 3), ("photo", 5), ("coins", 2), ("watch", 1), ("loaf", 7), ("scarf", 4), ("needle", 1), ("book", 3)],
            &[("sack", 1), ("rifle", 4), ("bag", 1), ("arm", 1)],
            &[("bottle", 5), ("hammer", 1), ("ore", 7), ("apple", 7), ("head", 6)],
            &[("sack", 7), ("needle", 0)],
        ];
        let mut things = [Thing::default(); THINGS];
        for (q, (w, to)) in things.iter_mut().zip(v[n as usize % 6]) { *q = Thing { to: *to, ..Thing::common(w) }; }
        Job { option: o, seed: n * 577 + 3, awake: true, cruel: (n % 3) as f32 / 2.0, things, ..Default::default() }
    }
    /// Whatever lies there goes its way, once, and by the way it was meant for: up the wall, over the cushion, into the toad, the fire, the straw, behind the curtain or between the teeth; and
    /// nothing of it is left on the desk.
    #[test]
    fn everything_that_is_judged_goes_the_way_it_was_meant_for() {
        let mut bad = vec![];
        for v in 0..3u8 {
            let spec = Spec { long: 6.0, house: v % 2, variant: v };
            let rig = MAKE.bones(&spec);
            for (o, c) in MAKE.options.iter().enumerate() {
                for n in 0..6 {
                    let j = job(o as u8, n);
                    let s = score(&rig, &spec, &j);
                    let name = format!("{}, {v}, {n}", c.id);
                    for (i, t) in j.things.iter().enumerate() {
                        let outs: Vec<(f32, u8)> = s.cues.iter().filter_map(|c| match c.what { What::Deed(Deed::Out(k, to)) if k as usize == i => Some((c.t, to)), _ => None }).collect();
                        if !t.there() { if !outs.is_empty() { bad.push(format!("{name}: there is no {i}")); } continue; }
                        if outs.len() != 1 { bad.push(format!("{name}: {i} goes {outs:?}")); continue; }
                        let (at, to) = outs[0];
                        if c.id == "back" && to != 6 || c.id != "back" && t.to != 0 && to != t.to || to == 0 { bad.push(format!("{name}: {i} was meant for {}, and goes to {to}", t.to)); }
                        // (and it is there by then)
                        let (_, f, _) = moment(&MAKE, &spec, &rig, Some(&s), &Figure::new(1.65), at - 0.01);
                        let p = Vec3::from(f.things[i].translation);
                        let want = Vec3::from([[0.0; 3], [LIFT[0], LIFT[1] + UP, LIFT[2]], [TOAD[0], TOAD[1] + 0.11, TOAD[2] - 0.05], DOOR, [CRATE[0], 0.32, CRATE[2]], [SHELF[0], SHELF[1] - 0.04, SHELF[2]], [CUSHION[0] + GOES, CUSHION[1] + RISES, CUSHION[2]], [0.0, 0.42, 0.26]][to as usize]);
                        if p.distance(want) > 0.45 { bad.push(format!("{name}: {i} ought to be at {want:.2} when it goes to {to}, and is at {p:.2}")); }
                        let (p, _, _) = moment(&MAKE, &spec, &rig, Some(&s), &Figure::new(1.65), s.long - 0.01);
                        if p.things[i].grow > 0.01 { bad.push(format!("{name}: {i} is still there at the end")); }
                    }
                    if s.long > 62.0 { bad.push(format!("{name}: it takes {:.1} s", s.long)); }
                }
            }
        }
        assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
    }
    /// A needle and a sack are both within reach, in whatever order they come; and no hand is anywhere at once.
    #[test]
    fn six_arms_are_enough_for_a_needle_and_for_a_sack() {
        let mut bad = vec![];
        for v in 0..2u8 {
            let spec = Spec { long: 6.0, house: v, variant: v };
            let rig = MAKE.bones(&spec);
            for (o, c) in MAKE.options.iter().enumerate() {
                for n in v as u64..6 {
                    let j = job(o as u8, n);
                    let s = score(&rig, &spec, &j);
                    let mut last: Option<crate::rig::Frame> = None;
                    let mut said = 0;
                    let step = 1.0 / 15.0;
                    for i in 0..(s.long / step) as usize {
                        let t = i as f32 * step;
                        let (_, f, _) = moment(&MAKE, &spec, &rig, Some(&s), &Figure::new(1.65), t);
                        for (k, short) in f.short.iter().enumerate().filter(|(_, d)| **d > 0.06) { if said < 3 { let a = &rig.arms[k]; bad.push(format!("{}, {v}, {n}: at {t:.2} arm {:?} stays {:.0} cm short, at {:.2}", c.id, a.name, short * 100.0, f.bones[a.tool as usize].transform_point3(Vec3::NEG_Y * a.l3))); said += 1; } }
                        if let Some(l) = &last {
                            for (k, a) in rig.arms.iter().enumerate() { let far = (f.bones[a.tool as usize].translation - l.bones[a.tool as usize].translation).length(); if far > 1.3 && said < 3 { bad.push(format!("{}, {v}, {n}: at {t:.2} arm {:?} jumps {far:.1} m", c.id, rig.arms[k].name)); said += 1; } }
                            for (k, (a, b)) in f.things.iter().zip(&l.things).enumerate() { let far = (a.translation - b.translation).length(); if far > 1.0 && said < 3 { bad.push(format!("{}, {v}, {n}: at {t:.2} thing {k} jumps {far:.1} m", c.id)); said += 1; } }
                        }
                        last = Some(f);
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
    }
}
