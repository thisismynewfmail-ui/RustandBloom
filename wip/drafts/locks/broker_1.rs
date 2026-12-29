//! The broker. Everything that has been taken off somebody in the row comes past it, and is judged. A fan of ribs as wide as a barn door stands behind it, hung with the numbers of all those
//! who have been here before; under three balls of brass, behind a row of bars that go up and down, sits a head. It has six arms, thinner than a finger; one has a lens, one a lamp, two have
//! tongs, one has a stamp and one the string. A strap of leather fetches it one thing after the other from the belt. It holds each to the light; it says what it is, and what it is worth; it
//! lays it in the pan; ties a string round it, with a number; and then each goes its way. There are seven of those, and one of them is under its chin, and has teeth.
//!
//! `in.1`: the belt with the things. `Thing::to`: 1 the Store (`out.1`: a small lift, up the wall), 2 the toad (money), 3 the stove (paper), 4 the crate (whatever is only kept), 5 the shelf of whoever works
//! there, behind a curtain, 6 upstairs again (`out.6`: a head is somebody, and goes on a cushion), 7 the mouth in the desk (`out.7`). 2 to 5 stay in here.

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
/// Where the strap comes out from under the desk; and where it lays down what it has brought.
const ROOT: P3 = [0.52, 0.955, 0.86];
const LAID: P3 = [0.44, 1.030, 0.34];
/// How long the strap is, if all of it is out, and in how many pieces.
const STRAP: f32 = 2.35;
const LINKS: usize = 16;
/// Where a thing is held to the light; where it gets its string.
const HELD: P3 = [0.05, 1.60, 0.10];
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
const GOES: f32 = -0.98;
const MAW: P3 = [0.0, 0.52, 0.03];
/// Rows of numbers in the fan; and the three balls over it all.
const ROWS: [&str; 5] = ["row0", "row1", "row2", "row3", "row4"];
const FAN: P3 = [0.0, 1.74, 1.44];
const BALLS: [(&str, P3); 3] = [("ball0", [-0.33, 3.30, 0.10]), ("ball1", [0.33, 3.30, 0.10]), ("ball2", [0.0, 3.02, 0.10])];
/// The riddle hangs here.
const RIDDLE: P3 = [-0.80, 1.40, 0.30];
/// The strings with a number on: so many are under way at once.
const TAGS: [&str; 4] = ["tag0", "tag1", "tag2", "tag3"];

struct Dress { bone: Stuff, brass: Stuff, steel: Stuff, desk: Stuff, felt: Stuff, wood: Stuff, paper: Stuff, lamp: Stuff, light: [f32; 3], ball: Stuff, hide: Stuff, cloth: Stuff }
fn dress(s: &Spec) -> Dress {
    let black = s.house == 1;
    let v = s.variant as usize % 3;
    Dress {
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
    riddle(k, &z);
    balance(k, &z);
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
    k.socket("out.6", [-2.30, CUSHION[1], CUSHION[2]], [-1.0, 0.0, 0.0]);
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
        k.gut(&[(p(0.10, 0.0, 0.0), 0.044), (p(0.50, w * 0.6, -0.02), 0.030), (p(1.05, w, -0.035), 0.022), (p(long, 0.0, -0.02), 0.012), (p(long + 0.12, -w * 0.8, -0.045), 0.003)], 6, z.bone);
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
            let (w, h) = (k.dice.range(0.062, 0.080), k.dice.range(0.090, 0.118));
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
    for i in 0..26 { let (x, q, a) = (k.dice.range(-0.26, 0.26), k.dice.range(-0.18, 0.18), k.dice.range(0.0, TAU)); let o = Vec3::new(a.cos() * 0.09, k.dice.range(0.02, 0.09), a.sin() * 0.09); k.beam([c[0] + x, 0.265, c[2] + q], [c[0] + x + o.x, 0.265 + o.y, c[2] + q + o.z], 0.006, 0.006, straw); }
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
    // ---- 6: a cushion on a runner. Whoever is somebody goes on that
    let c = CUSHION;
    k.beam([c[0] + 0.12, c[1] - 0.115, c[2]], [-2.24, c[1] - 0.115, c[2]], 0.050, 0.035, S::IRON);
    for x in [-1.42f32, -2.16] { k.gut(&[(Vec3::new(x, 0.0, c[2] + 0.02), 0.050), (Vec3::new(x, 0.45, c[2] + 0.02), 0.024), (Vec3::new(x, c[1] - 0.13, c[2]), 0.032)], 6, z.bone); }
    k.part("cushion", c, |k| {
        k.cube([0.0, -0.075, 0.0], [0.30, 0.040, 0.26], z.wood);
        k.loft(&[([0.0, -0.055, 0.0], [0.26, 0.24], 3.0), ([0.0, -0.020, 0.0], [0.35, 0.33], 2.8), ([0.0, 0.018, 0.0], [0.26, 0.24], 2.6)], [0.0, 1.0, 0.0], 12, z.cloth.lit(1.15));
        for (x, q) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { k.gut(&[(Vec3::new(x * 0.150, -0.022, q * 0.140), 0.010), (Vec3::new(x * 0.178, -0.045, q * 0.166), 0.013), (Vec3::new(x * 0.182, -0.100, q * 0.170), 0.006)], 5, z.brass); }
        for q in [-0.08f32, 0.08] { k.tube([-0.12, -0.105, q], [0.12, -0.105, q], 0.016, 6, z.steel); }
    });
    // ---- the belt, as far as it is this machine's: it ends before the strap
    k.stand([(BELT[0] + STOP) * 0.5 + 0.01, 0.0, BELT[2]], [BELT[0] - STOP - 0.02, BELT[1] - 0.012, 0.42], S::PLATE_DARK).clad(F::Top, S::BELT);
    for q in [-0.235f32, 0.235] { k.beam([STOP - 0.02, BELT[1] + 0.005, BELT[2] + q], [BELT[0], BELT[1] + 0.005, BELT[2] + q], 0.030, 0.050, z.steel); }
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
    k.tube([0.0, 2.285, 0.302], [0.0, 2.285, 0.292], 0.128, 14, z.paper).draw(F::Ends, |t, _| for i in 0..9 { let a = (i as f32 / 8.0 * 150.0 + 195.0).to_radians(); let r = t.w as f32 * 0.40; t.put(t.w / 2 + (a.cos() * r) as i32, t.h / 2 - (a.sin() * r) as i32, if i > 5 { [150, 26, 18, 255] } else { [40, 34, 32, 255] }); });
    // a lamp under it, for the face
    k.lathe([0.0, 2.095, 0.33], [0.0, -1.0, 0.0], &[[0.028, 0.0], [0.050, 0.012], [0.060, 0.034]], 9, z.brass);
    k.tube([0.0, 2.068, 0.33], [0.0, 2.056, 0.33], 0.045, 9, z.lamp);
    k.lamp([0.0, 1.96, 0.16], z.light.map(|c| c * 0.85), 1.9);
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
    for (i, (n, x, y)) in ARMS.into_iter().enumerate() {
        let tool = match n { "take" | "turn" => Tool::Tongs(0.150), "stamp" => Tool::Bare(0.150), _ => Tool::Bare(0.130) };
        let a = k.arm(n, [x * OUT, y, BEHIND], [0.0, 0.0, -x * 62.0], Size { upper: 0.88, fore: 0.86, heft: 0.054 }, look, tool);
        // (measured from its foot, that leans out)
        let q = crate::kit::turn([0.0, 0.0, -x * 62.0]).inverse();
        let home = home(n);
        k.at_home(a, (q * (Vec3::from(home.0) - Vec3::new(x * OUT, y, BEHIND))).into(), (q * Vec3::from(home.1)).into());
        let hand = k.arms[a].tool;
        k.on(hand, |k| match n {
            // a lens as large as a saucer, in a ring
            "glass" => { k.within(Affine3A::from_translation(Vec3::new(0.0, -0.195, 0.0)), |k| { hoop(k, [0.0; 3], 0.066, 0.0085, 14, 5, z.brass); k.tube([0.0, 0.0, -0.004], [0.0, 0.0, 0.004], 0.062, 14, S::GLASS.lit(1.5)); k.lathe([0.0, 0.0, -0.004], [0.0, 0.0, -1.0], &[[0.052, 0.0], [0.034, 0.008], [0.0, 0.011]], 12, S::GLASS.lit(1.9)); }); }
            // a lamp no larger than an egg, in a hood
            "light" => { k.lathe([0.0, -0.105, 0.0], [0.0, -1.0, 0.0], &[[0.016, 0.0], [0.034, 0.020], [0.058, 0.062], [0.060, 0.074]], 10, if s.house == 1 { S::PLATE_DARK } else { z.desk }); k.tube([0.0, -0.150, 0.0], [0.0, -0.172, 0.0], 0.040, 9, z.lamp); k.lamp([0.0, -0.26, 0.0], z.light.map(|c| c * 0.75), 1.9); }
            // the stamp: a head of rubber under a knob
            "stamp" => { k.lathe([0.0, -0.075, 0.0], [0.0, -1.0, 0.0], &[[0.010, 0.0], [0.026, 0.012], [0.012, 0.034], [0.014, 0.056], [0.036, 0.066], [0.036, 0.075]], 9, z.wood); k.cube([0.0, -0.148, 0.0], [0.072, 0.010, 0.044], S::RUBBER); }
            // a bobbin, and a needle like a sickle beside it
            _ => { k.within(Affine3A::from_translation(Vec3::new(0.0, -0.070, 0.0)), |k| { k.tube([-0.030, 0.0, 0.0], [0.030, 0.0, 0.0], 0.026, 9, S::HIDE.dyed(0xB08C58, 0.8)); for x in [-0.034f32, 0.034] { k.tube([x - 0.004, 0.0, 0.0], [x + 0.004, 0.0, 0.0], 0.038, 10, z.brass); } }); k.gut(&[(Vec3::new(0.0, -0.090, 0.0), 0.006), (Vec3::new(0.0, -0.130, -0.022), 0.005), (Vec3::new(0.0, -0.158, -0.010), 0.004), (Vec3::new(0.0, -0.160, 0.020), 0.0014)], 5, z.steel); }
        });
        let _ = i;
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
