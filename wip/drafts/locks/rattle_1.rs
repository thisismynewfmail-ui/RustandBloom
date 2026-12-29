//! The tremble. A snail of bone as large as a cartwheel stands behind whoever is brought to it, and grows out over their head into a horn, with its mouth down; five trumpets on necks like
//! herons' listen at sleeve and pocket and heel. On the one side goes a wheel with a lump of lead in its rim, on the other hangs a weight in a tower. What has them has no hands: two tines
//! take the plate they stand on by its rim and lift it, four padded ribs shut about their upper arms and their boots, a fan of blades opens round their feet; and then it begins to shake, up and
//! down, no further than a finger is thick, and looks for the note at which something about them answers. Whatever lets go falls on the fan and dances there, round and round them, until the fan
//! shuts and sweeps it all together. Afterwards it is quiet, and it listens; and then the last thing falls.
//!
//! Nobody runs it. It has been heard to stop by itself when somebody held their breath.
//!
//! `in`, `out.0`: the plate they stand on (`rattle_plate.rs`). `out.1`: the belt along the wall. `Job::place`: which thing it wants (`note`); if there is none of that number, the heaviest.
//! `Now::state`: how many things it has had out of people, for the lead in its rim is hung with what nobody has fetched.

use super::rattle_plate::{self as plate, Plate};
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::Stuff;
use crate::rig::{Arm, Cord, Join, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::shapes::curve;
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const MAKE: Make = Make {
    id: "rattle",
    name: "the tremble",
    sort: Sort::Station,
    room: [4.6, 4.4, 4.4],
    options: &[
        Choice { id: "softly", name: "Softly", about: "So low that one has it in the teeth before one hears it. What lets go, lets go.", takes: takes::BODY },
        Choice { id: "quiet", name: "Until it is quiet", about: "It looks for the note at which something answers, and stays there. The ears say when that will do.", takes: takes::BODY },
        Choice { id: "blow", name: "In one blow", about: "The weight is wound up, and let go of. Once.", takes: takes::BODY },
        Choice { id: "note", name: "One note", about: "It has heard one thing, and wants that and nothing else.", takes: takes::BODY },
        Choice { id: "listen", name: "Only listen", about: "Nobody is shaken. It writes down what they have about them, and lets them have it.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [1.75, 16.0, 6.0, 6.9],
};

// ------------------------------------------------------------------------------------------------ where everything is

/// So far up the tines take them, plate and all; less for whoever is very tall.
const LIFT: f32 = 0.34;
/// The middle of the snail, and how far out its outermost turn runs.
const SNAIL: P3 = [0.0, 2.18, 1.30];
const TURN: f32 = 0.98;
/// Where the horn is hinged on it.
const NAPE: P3 = [0.0, 3.52, 0.70];
/// How long the horn is from there, and how wide its mouth.
const HORN: [f32; 2] = [0.98, 0.43];
/// The wheel: its middle, how large; how many knuckles the cam on its shaft has, so many shakes to a turn.
const WHEEL: P3 = [-1.56, 1.02, 0.66];
const RIM: f32 = 0.66;
const KNUCKLES: usize = 7;
/// How far to either side the tines are, and the posts the ribs are hinged on: from the middle of the plate, across and behind.
const TINE: f32 = 0.60;
const POST: [f32; 2] = [0.67, 0.76];
/// The ribs: theirs left and right, above and below. How high they touch, over the soles of whoever is 1.65 m, and how far from the middle arm or boot is there; how long each of their two
/// bones is.
const RIBS: [[&str; 3]; 4] = [["rib.ul", "elbow.ul", "pad.ul"], ["rib.ur", "elbow.ur", "pad.ur"], ["rib.ll", "elbow.ll", "pad.ll"], ["rib.lr", "elbow.lr", "pad.lr"]];
const PADS: [[f32; 2]; 2] = [[1.02, 0.206], [0.215, 0.060]];
const BONES: f32 = 0.44;
/// The tines wait so far behind the place where the plate stops.
const BACK: f32 = 0.82;
/// The fan round their feet: so many blades, and how far in and out they go from the middle of the plate; how high it lies as long as nothing is lifted.
const BLADES: usize = 12;
const BLADE: [&str; BLADES] = ["blade0", "blade1", "blade2", "blade3", "blade4", "blade5", "blade6", "blade7", "blade8", "blade9", "blade10", "blade11"];
const RING: [f32; 2] = [0.605, 0.96];
const FLOOR: f32 = 0.104;
/// What it sweeps everything into, behind them, when they are lifted all the way; and where it comes out again, over the belt.
const MOUTH: P3 = [0.0, 0.50, 0.56];
const SPOUT: P3 = [-0.60, 1.10, 1.42];
/// The belt along the wall belongs to the house: how high it runs, and where.
const BELT: [f32; 2] = [0.80, 1.95];
/// What is too large for a throat goes on a barrow under the snail, and up to the belt.
const BARROW: P3 = [0.40, 0.09, 0.62];
/// The tower with the weight: where, and how high the weight hangs when nobody wants it.
const TOWER: P3 = [1.62, 0.0, 0.92];
const BOB: f32 = 1.30;
/// The jaw with the teeth: from where to where they stand; and how many.
const JAW: [P3; 2] = [[-2.14, 1.00, -1.46], [-1.06, 1.00, -1.86]];
const TEETH: usize = 15;
const TOOTH: [&str; TEETH] = ["tooth0", "tooth1", "tooth2", "tooth3", "tooth4", "tooth5", "tooth6", "tooth7", "tooth8", "tooth9", "tooth10", "tooth11", "tooth12", "tooth13", "tooth14"];
/// Where it writes down what it hears.
const PEN: P3 = [1.62, 0.0, -1.62];

/// The trumpets: what they are called; where their necks are rooted, and which way they leave there; how long the neck is; how long the trumpet and how wide its mouth; where it is when it
/// has nothing to do, and which way it listens then.
struct Trumpet { name: &'static str, foot: P3, out: P3, long: f32, bell: [f32; 2], home: P3, way: P3 }
const TRUMPETS: [Trumpet; 5] = [
    Trumpet { name: "t0", foot: [-0.92, 2.42, 0.46], out: [-0.5, 0.45, -0.75], long: 1.75, bell: [0.36, 0.135], home: [-1.30, 2.86, 0.04], way: [-0.35, 0.10, -1.0] },
    Trumpet { name: "t1", foot: [0.92, 2.42, 0.46], out: [0.5, 0.45, -0.75], long: 1.75, bell: [0.42, 0.165], home: [1.26, 2.70, 0.02], way: [0.30, -0.05, -1.0] },
    Trumpet { name: "t2", foot: [-0.90, 1.22, 0.62], out: [-0.7, 0.30, -0.65], long: 1.50, bell: [0.30, 0.110], home: [-1.10, 1.74, 0.02], way: [-0.55, 0.05, -1.0] },
    Trumpet { name: "t3", foot: [0.90, 1.22, 0.62], out: [0.7, 0.30, -0.65], long: 1.50, bell: [0.26, 0.095], home: [1.12, 1.44, 0.02], way: [0.45, 0.12, -1.0] },
    Trumpet { name: "t4", foot: [0.46, 3.02, 0.74], out: [0.6, 0.6, -0.5], long: 1.55, bell: [0.24, 0.085], home: [0.78, 3.38, 0.14], way: [0.20, -0.25, -1.0] },
];
/// Pieces to a neck.
const LINKS: usize = 11;
/// Pieces to the throat by which everything goes to the belt.
const GULPS: usize = 11;

// ------------------------------------------------------------------------------------------------ how it is made

struct Dress { bone: Stuff, dark: Stuff, brass: Stuff, horn: Stuff, throat: Stuff, plate: Stuff, hide: Stuff, gut: Stuff, lamp: Stuff, light: [f32; 3], tooth: Stuff }
fn dress(s: &Spec) -> Dress {
    let black = s.house == 1;
    let (horn, throat) = match (black, s.variant % 3) {
        (false, 0) => (S::ENAMEL.rust(0.06, 5.0), S::ENAMEL_RED.lit(0.9)),
        (false, 1) => (S::ENAMEL_GREEN.rust(0.05, 5.0), S::ENAMEL.lit(0.85)),
        (false, _) => (S::BRASS, S::HIDE.lit(0.9)),
        (true, 0) => (S::BLACK_IRON.polish(0.6), S::STEEL.lit(0.6)),
        (true, 1) => (S::PLATE_DARK, S::ENAMEL_RED.lit(0.55)),
        (true, _) => (S::OIL, S::COPPER.lit(0.6)),
    };
    Dress {
        bone: if black { S::BLACK_IRON } else { S::BONE },
        dark: if black { S::OIL } else { S::GULLET },
        brass: if black { S::STEEL } else { S::BRASS },
        horn, throat,
        plate: if black { S::PLATE_DARK } else { S::ENAMEL.rust(0.12, 7.0) },
        hide: S::HIDE.lit(if black { 0.55 } else { 1.0 }),
        gut: if black { S::HOSE } else { S::GULLET },
        lamp: if black { S::LAMP_COLD } else { S::LAMP_AMBER },
        light: if black { [0.60, 0.80, 1.0] } else { [1.0, 0.78, 0.46] },
        tooth: if black { S::STEEL.lit(1.15) } else { S::SHELL },
    }
}

fn build(k: &mut Bench, s: &Spec) {
    idle::build(k);
    let z = dress(s);
    // (the plate rides on what lifts it, so that comes first)
    cage(k, &z);
    plate::build(k, s);
    snail(k, s, &z);
    wheel(k, s, &z);
    tower(k, s, &z);
    trumpets(k, s, &z);
    jaw(k, s, &z);
    pen(k, s, &z);
    k.socket("out.1", plate::BELT, [-1.0, 0.0, 0.0]);
    // what nobody walks through
    k.block([0.0, 0.0, 1.20], [2.2, 3.2, 0.9]);
    k.block([WHEEL[0], 0.0, 0.80], [1.4, 1.8, 0.7]);
    k.block([TOWER[0], 0.0, TOWER[2]], [0.7, 3.4, 0.6]);
    k.block([-1.60, 0.0, -1.66], [1.35, 1.2, 0.55]);
    k.block([PEN[0], 0.0, PEN[2]], [0.70, 1.1, 0.55]);
}

/// A pipe that flares, open at its end: from `foot` along `way`, so long; how wide at its throat and at its mouth. (As ears have it that are held to an ear.)
#[allow(clippy::too_many_arguments)]
fn flare(k: &mut Bench, foot: P3, way: P3, long: f32, r: [f32; 2], sides: usize, out: Stuff, inside: Stuff, rim: Stuff) {
    let x = crate::shapes::seat(foot.into(), way.into());
    k.within(x, |k| {
        let w = |u: f32| r[0] + (r[1] - r[0]) * (0.10 * u + 0.12 * u * u + 0.78 * u.powf(5.0));
        let line: Vec<[f32; 2]> = [0.0f32, 0.30, 0.55, 0.74, 0.88, 0.96, 1.0].iter().map(|u| [w(*u), long * u]).collect();
        k.vessel([0.0; 3], &line, (r[1] * 0.06).clamp(0.005, 0.016), sides, out, inside);
        // the edge is rolled
        hoop(k, [0.0, long, 0.0], r[1], r[1] * 0.045 + 0.003, sides, 4, rim);
    });
}
/// A ring that lies flat.
fn hoop(k: &mut Bench, at: P3, r: f32, thick: f32, n: usize, sides: usize, m: Stuff) {
    let ring: Vec<(Vec3, f32)> = (0..=n).map(|i| { let a = (i as f32 + 0.5) / n as f32 * TAU; (Vec3::from(at) + Vec3::new(a.cos() * r, 0.0, a.sin() * r), thick) }).collect();
    k.gut(&ring, sides, m);
}

// ---- what has them

fn cage(k: &mut Bench, z: &Dress) {
    // the rails it comes along, out from under the shell
    for x in [-TINE, TINE] {
        k.cube([x, 0.013, 0.77], [0.085, 0.026, 1.86], S::STEEL);
        k.row([x, 0.008, -0.06], [x, 0.008, 1.60], 7, |k, _| { k.cube([0.0; 3], [0.22, 0.016, 0.075], S::IRON); });
    }
    let horse = k.bone("horse", [0.0, 0.0, plate::SLOT]);
    k.on(horse, |k| {
        for x in [-TINE, TINE] {
            // a foot on two wheels, as long as a forearm, and a mast in the heel of it
            k.loft(&[([x, 0.105, 0.70], [0.08, 0.07], 2.4), ([x, 0.115, 0.92], [0.15, 0.15], 2.8), ([x, 0.115, 1.10], [0.16, 0.16], 2.8), ([x, 0.105, 1.32], [0.08, 0.07], 2.4)], [0.0, 0.0, 1.0], 8, z.bone);
            for q in [0.80, 1.22] { k.tube([x - 0.055, 0.068, q], [x + 0.055, 0.068, q], 0.042, 8, S::STEEL); }
            k.tube([x, 0.10, 1.01], [x, 0.88, 1.01], 0.026, 8, S::ROD);
            k.lathe([x, 0.86, 1.01], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.046, 0.012], [0.046, 0.040], [0.018, 0.070]], 8, z.brass);
        }
        // the yoke between them, low enough to go under everything
        k.gut(&[(Vec3::new(-TINE, 0.105, 1.10), 0.048), (Vec3::new(-0.30, 0.080, 1.22), 0.040), (Vec3::new(0.0, 0.075, 1.25), 0.046), (Vec3::new(0.30, 0.080, 1.22), 0.040), (Vec3::new(TINE, 0.105, 1.10), 0.048)], 7, z.bone);
        k.part("lift", [0.0; 3], |k| {
            for x in [-TINE, TINE] {
                k.lathe([x, 0.17, 1.01], [0.0, 1.0, 0.0], &[[0.036, 0.0], [0.056, 0.015], [0.056, 0.12], [0.040, 0.14]], 8, S::IRON);
                // what it all hangs in, so that the shaking stays with them: a spring each
                k.coil([x, 0.31, 1.01], [x, 0.44, 1.01], 0.048, 7);
            }
            // three wheels in one another: whatever hangs in the last of them goes up and down, and in no other way
            k.part("shake.a", [0.0; 3], |k| { k.part("shake.b", [0.0; 3], |k| { k.part("shake.c", [0.0; 3], |k| tines(k, z)); }); });
        });
    });
}
fn tines(k: &mut Bench, z: &Dress) {
    for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        // ---- two tines, and what they have the rim by
        // (they go over the fan, high enough for whatever is swept along under them)
        k.gut(&[(Vec3::new(x * TINE, 0.26, 1.00), 0.045), (Vec3::new(x * 0.620, 0.330, 0.82), 0.044), (Vec3::new(x * 0.612, 0.325, 0.58), 0.036), (Vec3::new(x * 0.585, 0.200, 0.32), 0.031), (Vec3::new(x * 0.556, 0.108, 0.10), 0.028), (Vec3::new(x * 0.545, 0.100, -0.12), 0.025), (Vec3::new(x * 0.500, 0.100, -0.34), 0.012)], 7, z.bone);
        k.gut(&[(Vec3::new(x * 0.60, 0.33, 0.98), 0.010), (Vec3::new(x * 0.665, 0.385, 0.66), 0.018), (Vec3::new(x * 0.608, 0.190, 0.24), 0.008)], 5, S::SINEW_DARK);
        for q in [-0.16f32, 0.14] { k.cube_r([x * 0.492, 0.100, q], [0.050, 0.046, 0.090], [0.0, x * q * 100.0, 0.0], S::RUBBER); }
        // ---- a post for the ribs
        k.gut(&[(Vec3::new(x * 0.620, 0.300, 0.72), 0.040), (Vec3::new(x * 0.675, 0.36, POST[1] + 0.05), 0.034), (Vec3::new(x * 0.695, 0.86, POST[1] + 0.055), 0.027), (Vec3::new(x * 0.680, 1.36, POST[1] + 0.045), 0.032), (Vec3::new(x * 0.64, 1.50, POST[1] - 0.02), 0.010)], 7, z.bone);
        k.tube([x * POST[0], 0.22, POST[1]], [x * POST[0], 1.42, POST[1]], 0.014, 6, S::ROD);
        // ---- and two ribs on it: a bone, an elbow, a bone, a cushion
        for row in 0..2 {
            let n = RIBS[row * 2 + i];
            k.part(n[0], [x * POST[0], PADS[row][0] + plate::HIGH, POST[1]], |k| {
                k.tube([0.0, -0.045, 0.0], [0.0, 0.045, 0.0], 0.030, 8, S::IRON);
                k.gut(&[(Vec3::ZERO, 0.026), (Vec3::new(x * 0.030, 0.012, -BONES * 0.45), 0.018), (Vec3::new(0.0, 0.0, -BONES), 0.022)], 6, z.bone);
                k.gut(&[(Vec3::new(x * 0.030, 0.0, -0.03), 0.005), (Vec3::new(x * 0.052, 0.004, -BONES * 0.5), 0.010), (Vec3::new(x * 0.024, 0.0, -BONES), 0.005)], 4, S::SINEW);
                k.part(n[1], [0.0, 0.0, -BONES], |k| {
                    k.tube([0.0, -0.032, 0.0], [0.0, 0.032, 0.0], 0.026, 7, S::STEEL);
                    k.gut(&[(Vec3::ZERO, 0.021), (Vec3::new(x * 0.040, -0.010, -BONES * 0.50), 0.016), (Vec3::new(0.0, 0.0, -BONES), 0.016)], 6, z.bone);
                    k.part(n[2], [0.0, 0.0, -BONES], |k| {
                        // (it touches with the side that looks to the middle)
                        let d = if row == 0 { [0.050, 0.17, 0.110] } else { [0.044, 0.10, 0.100] };
                        k.loft(&[([-x * 0.012, 0.0, 0.0], [d[2] * 0.8, d[1] * 0.8], 2.6), ([-x * 0.026, 0.0, 0.0], [d[2], d[1]], 2.8), ([-x * (0.012 + d[0]), 0.0, 0.0], [d[2] * 0.86, d[1] * 0.9], 2.8)], [-x, 0.0, 0.0], 8, plate::felt(z.gut.polish > 0.4));
                        k.tube([-x * 0.016, 0.0, 0.0], [x * 0.018, 0.0, 0.0], 0.030, 7, z.brass);
                    });
                });
            });
        }
    }
    // ---- the fan: blades with a quill each. Shut it lies behind them like a tail
    for (i, n) in BLADE.into_iter().enumerate() {
        k.part(n, [0.0, FLOOR - 0.010 - 0.0032 * i as f32, 0.0], |k| {
            let p = |r: f32, deg: f32| { let (s, c) = deg.to_radians().sin_cos(); [s * r, c * r] };
            let mut ring: Vec<[f32; 2]> = (0..=3).map(|j| p(RING[0], -16.5 + 11.0 * j as f32)).collect();
            ring.extend((0..=4).rev().map(|j| p(RING[1] * if j == 2 { 1.0 } else if j % 2 == 1 { 0.985 } else { 0.95 }, -16.5 + 8.25 * j as f32)));
            k.turned([0.0; 3], [90.0, 0.0, 0.0], |k| { k.plate([0.0; 3], &ring, 0.006, if i % 3 == 1 { z.bone } else { z.plate }); });
            let q = |r: f32, y: f32| { let a = p(r, 0.0); Vec3::new(a[0], y, a[1]) };
            k.gut(&[(q(RING[0] - 0.02, 0.0), 0.0075), (q(0.70, -0.004), 0.0060), (q(RING[1] + 0.045, -0.002), 0.0022)], 4, S::STEEL);
        });
    }
}

// ---- what hears

/// How far out the snail runs at such an angle, in turns from its outer end, and how thick it is there.
fn whorl(q: f32) -> (f32, f32) {
    let r = 0.545f32.powf(q);
    (TURN * r, 0.295 * r)
}
/// The place on its spine at that angle: it begins above, runs to the right of whoever stands before it and down, and comes forward a little towards its middle.
fn coil(q: f32) -> Vec3 {
    let a = FRAC_PI_2 + q * TAU;
    Vec3::from(SNAIL) + Vec3::new(a.cos() * whorl(q).0, a.sin() * whorl(q).0, -0.10 * q)
}
fn snail(k: &mut Bench, s: &Spec, z: &Dress) {
    // ---- the shell: two turns and a half, and the lines of growth round it, for it was not made in one winter
    let n = 46;
    let path: Vec<(Vec3, f32)> = (0..=n).map(|i| { let q = i as f32 / n as f32 * 2.45; (coil(q), whorl(q).1.max(0.030)) }).collect();
    k.gut(&path, 10, z.bone);
    let mut q = 0.03;
    let mut i = 0;
    while q < 2.1 {
        let (c, d, r) = (coil(q), (coil(q + 0.01) - coil(q - 0.01)).normalize_or(Vec3::X), whorl(q).1);
        let thick = 0.10 * r;
        k.tube((c - d * thick).into(), (c + d * thick).into(), r * if i % 4 == 0 { 1.085 } else { 1.045 }, 10, if i % 4 == 0 { z.brass } else { z.bone.lit(0.82) });
        q += 0.040 + 0.028 * q;
        i += 1;
    }
    // where it was cracked once, and has been laced up
    let at = |q: f32, side: f32| { let c = coil(q); let o = (c - Vec3::from(SNAIL)).with_z(0.0).normalize_or(Vec3::Y); c + (o * 0.55 + Vec3::NEG_Z * 0.84) * whorl(q).1 * 1.02 + o * side };
    let where_ = [0.62f32, 0.36, 0.84][s.variant as usize % 3];
    for i in 0..6 { let q = where_ + 0.012 * i as f32; k.gut(&[(at(q, -0.055), 0.007), (at(q + 0.004, 0.0) + Vec3::NEG_Z * 0.012, 0.008), (at(q + 0.008, 0.055), 0.007)], 4, S::STEEL); }
    // what it stands on: two shins and a heel
    for x in [-1.0f32, 1.0] {
        k.gut(&[(Vec3::new(x * 0.94, 0.0, 1.50), 0.085), (Vec3::new(x * 0.96, 0.10, 1.50), 0.060), (Vec3::new(x * 0.99, 0.62, 1.48), 0.046), (Vec3::new(x * 0.90, 1.12, 1.42), 0.066), (Vec3::new(x * 0.66, 1.52, 1.32), 0.050)], 7, z.bone);
        k.stand([x * 0.94, 0.0, 1.50], [0.28, 0.05, 0.28], S::IRON);
    }
    k.gut(&[(Vec3::new(0.0, 0.0, 1.54), 0.09), (Vec3::new(0.0, 0.40, 1.54), 0.050), (Vec3::new(0.0, 0.96, 1.46), 0.070), (Vec3::new(0.0, 1.30, 1.36), 0.050)], 7, z.bone);
    // the neck of it, up over the top and forward; tendons beside it, for what hangs there is heavy
    let up: Vec<(Vec3, f32)> = curve(&[coil(0.0) + Vec3::X * 0.02, Vec3::new(0.06, 3.46, 1.18), Vec3::new(0.02, 3.62, 0.94), NAPE.into()], 4).into_iter().enumerate().map(|(i, p)| (p, 0.285 - 0.0125 * i as f32)).collect();
    k.gut(&up, 10, z.dark);
    for x in [-0.20f32, 0.20] { k.gut(&[(Vec3::new(x * 1.6, 2.98, 1.10), 0.018), (Vec3::new(x * 1.5, 3.60, 0.92), 0.030), (Vec3::new(x * 0.9, 3.64, 0.70), 0.014)], 5, S::SINEW_DARK); }
    k.tube([-0.21, NAPE[1], NAPE[2]], [0.21, NAPE[1], NAPE[2]], 0.052, 8, S::STEEL);
    // ---- the horn over their head. It is made looking along -z, and hangs as it does because that is how it is hinged
    k.part("horn", NAPE, |k| {
        k.lathe([0.0, 0.0, 0.16], [0.0, 0.0, -1.0], &[[0.155, 0.0], [0.172, 0.05], [0.150, 0.11], [0.168, 0.16], [0.140, 0.22], [0.120, 0.30]], 10, z.gut);
        flare(k, [0.0, 0.0, -0.10], [0.0, 0.0, -1.0], HORN[0] - 0.10, [0.105, HORN[1]], 16, z.horn, z.throat, z.brass);
        // eight ribs along the outside of it, as such a flower has
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU + 0.2;
            let p = |r: f32, y: f32| Vec3::new(a.cos() * r, a.sin() * r, -y);
            k.gut(&[(p(0.112, 0.14), 0.010), (p(0.150, 0.50), 0.012), (p(0.205, 0.74), 0.012), (p(0.320, 0.92), 0.009), (p(0.425, 0.975), 0.004)], 4, z.bone);
        }
        // what hears: a skin stretched in its throat, and a light behind that
        k.part("skin", [0.0, 0.0, -0.34], |k| { k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.118, 0.0], [0.060, 0.012], [0.0, 0.020]], 9, z.hide.lit(1.25)); });
        k.tube([0.0, 0.0, -0.18], [0.0, 0.0, -0.24], 0.085, 8, z.lamp);
        k.lamp([0.0, 0.0, -0.62], z.light, 3.6);
    });
    // ---- how it goes on from there: everything that has fallen goes in at a mouth that hangs from its heel, and along the wall
    k.part("mouth", MOUTH, |k| {
        k.lathe([0.0, 0.0, 0.17], [0.0, 0.0, -1.0], &[[0.088, 0.0], [0.098, 0.07], [0.130, 0.13], [0.165, 0.165]], 9, z.dark);
        k.lathe([0.0, 0.0, -0.012], [0.0, 0.0, -1.0], &[[0.120, -0.06], [0.115, 0.0]], 9, S::OIL);
        k.teeth([-0.12, -0.075, -0.004], [0.12, -0.075, -0.004], [0.0, 0.45, -0.9], 7, 0.040, z.bone);
        k.gut(&[(Vec3::new(0.0, 0.10, 0.10), 0.036), (Vec3::new(0.0, 0.32, 0.36), 0.030), (Vec3::new(0.0, 0.50, 0.78), 0.044)], 6, z.bone);
    });
    let mouth = k.bones.len() as Id - 1;
    throat::gut(k, "gulp", (mouth, [0.0, 0.0, 0.15], [-0.15, -0.45, 1.0]), (crate::kit::BASE, [SPOUT[0], SPOUT[1], SPOUT[2] - 0.10], [0.0, 0.05, -1.0]), 1.65, 0.080, GULPS, 0.8, z.gut);
    // the spout before the belt, on a crutch
    flare(k, [SPOUT[0], SPOUT[1], SPOUT[2] - 0.12], [0.0, -0.16, 1.0], 0.28, [0.074, 0.130], 10, z.horn, S::OIL, z.brass);
    k.gut(&[(Vec3::new(SPOUT[0] - 0.04, 0.0, SPOUT[2] - 0.12), 0.050), (Vec3::new(SPOUT[0] - 0.03, 0.55, SPOUT[2] - 0.10), 0.028), (Vec3::new(SPOUT[0], SPOUT[1] - 0.05, SPOUT[2] - 0.04), 0.036)], 6, z.bone);
    // ---- and the barrow for what does not go through a throat: two runners, ribs across, and a back that tips
    k.part("barrow", BARROW, |k| {
        for x in [-0.17f32, 0.17] { k.gut(&[(Vec3::new(x, -0.040, 0.26), 0.010), (Vec3::new(x, -0.050, 0.14), 0.016), (Vec3::new(x, -0.050, -0.16), 0.016), (Vec3::new(x, 0.06, -0.25), 0.012), (Vec3::new(x * 0.9, 0.20, -0.27), 0.008)], 5, z.bone); }
        k.row([0.0, -0.028, -0.14], [0.0, -0.028, 0.22], 6, |k, _| { k.gut(&[(Vec3::new(-0.25, 0.024, 0.0), 0.006), (Vec3::new(-0.10, 0.0, 0.0), 0.010), (Vec3::new(0.10, 0.0, 0.0), 0.010), (Vec3::new(0.25, 0.024, 0.0), 0.006)], 5, S::STEEL); });
        for y in [0.07f32, 0.15] { k.tube([-0.17, y, -0.258], [0.17, y, -0.258], 0.008, 5, S::STEEL); }
    });
    k.cube([BARROW[0], 0.010, 0.98], [0.06, 0.020, 1.10], S::OIL);
    for x in [-0.25f32, 0.25] { k.beam([BARROW[0] + x, 0.0, 1.57], [BARROW[0] + x, 0.92, 1.57], 0.030, 0.030, S::STEEL); k.cube([BARROW[0] + x, 0.93, 1.56], [0.05, 0.05, 0.05], z.brass); }
}

// ---- what shakes

fn wheel(k: &mut Bench, s: &Spec, z: &Dress) {
    let w = WHEEL;
    // ---- two trestles, a shaft, and on the shaft a cam with seven knuckles
    for q in [-0.17f32, 0.44] {
        for x in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(w[0] + x * 0.34, 0.0, w[2] + q), 0.055), (Vec3::new(w[0] + x * 0.27, 0.30, w[2] + q), 0.034), (Vec3::new(w[0] + x * 0.13, 0.78, w[2] + q), 0.030), (Vec3::new(w[0] + x * 0.02, w[1] - 0.03, w[2] + q), 0.050)], 6, z.bone); }
        k.lathe([w[0], w[1], w[2] + q - 0.045], [0.0, 0.0, 1.0], &[[0.050, 0.0], [0.080, 0.012], [0.080, 0.078], [0.050, 0.090]], 9, S::IRON);
    }
    k.part("wheel", w, |k| {
        k.tube([0.0, 0.0, -0.24], [0.0, 0.0, 0.56], 0.034, 8, S::ROD);
        k.within(Affine3A::from_quat(Quat::from_rotation_x(FRAC_PI_2)), |k| { hoop(k, [0.0, 0.0, 0.0], RIM, 0.046, 26, 6, S::IRON); hoop(k, [0.0, 0.0, 0.0], RIM - 0.115, 0.014, 20, 4, z.brass); });
        k.lathe([0.0, 0.0, -0.075], [0.0, 0.0, 1.0], &[[0.045, 0.0], [0.105, 0.020], [0.105, 0.130], [0.045, 0.150]], 10, S::IRON);
        // (spokes: thigh bones, or what has been cast after them)
        for i in 0..7 {
            let a = (i as f32 + 0.5) / 7.0 * TAU;
            k.within(Affine3A::from_rotation_z(a), |k| { k.gut(&[(Vec3::new(0.0, 0.08, 0.0), 0.040), (Vec3::new(0.008, 0.18, 0.0), 0.024), (Vec3::new(-0.006, 0.40, 0.0), 0.021), (Vec3::new(0.0, 0.57, 0.0), 0.036), (Vec3::new(0.0, RIM, 0.0), 0.030)], 6, z.bone); });
        }
        k.gear([0.0, 0.0, 0.29], [0.0, 0.0, 1.0], 0.165, KNUCKLES, 0.050, 0.070, S::STEEL);
        // ---- what makes it uneven: lead, in the rim, and everything that has stuck in it as it was poured. It grows
        k.part("lump", [0.0, RIM - 0.02, -0.01], |k| {
            let lead = S::BLACK_IRON.polish(0.45).rust(0.04, 4.0).lit(1.25);
            k.loft(&[([-0.24, -0.03, 0.0], [0.07, 0.08], 2.2), ([-0.13, -0.03, 0.0], [0.20, 0.19], 2.4), ([0.03, -0.035, 0.0], [0.26, 0.24], 2.5), ([0.15, -0.03, 0.0], [0.18, 0.17], 2.3), ([0.24, -0.02, 0.0], [0.06, 0.07], 2.1)], [1.0, 0.0, 0.0], 8, lead);
            for (at, deg, long) in [([-0.12f32, 0.055f32, -0.085f32], 20.0f32, 0.11f32), ([0.06, -0.10, -0.115], -64.0, 0.13), ([0.14, 0.04, -0.075], 150.0, 0.09)] {
                k.turned(at, [0.0, 14.0, deg], |k| { k.cube(at, [0.012, long, 0.008], z.brass); k.cube([at[0] + 0.014, at[1] - long * 0.42, at[2]], [0.022, 0.018, 0.007], z.brass); k.within(Affine3A::from_translation(Vec3::new(at[0], at[1] + long * 0.5 + 0.014, at[2])) * Affine3A::from_rotation_x(FRAC_PI_2), |k| hoop(k, [0.0; 3], 0.017, 0.0045, 7, 4, z.brass)); });
            }
            // a pair of spectacles, a thimble, the back of a watch
            for x in [-0.035f32, 0.035] { k.within(Affine3A::from_translation(Vec3::new(-0.02 + x, 0.075, -0.112)) * Affine3A::from_rotation_x(FRAC_PI_2 - 0.3), |k| hoop(k, [0.0; 3], 0.027, 0.004, 9, 4, S::STEEL)); }
            k.cone([0.16, -0.05, -0.080], [0.175, -0.055, -0.125], 0.017, 0.011, 7, S::STEEL);
            k.tube([-0.055, -0.07, -0.112], [-0.055, -0.075, -0.128], 0.030, 9, z.brass);
        });
    });
    // ---- the rod from the cam to what has them, and a shoe that brakes
    let c = k.bones.iter().position(|b| b.name == "shake.c").expect("it is made first") as Id;
    k.lathe([w[0] + 0.235, w[1] - 0.02, w[2] + 0.255], [0.0, 0.0, 1.0], &[[0.020, 0.0], [0.050, 0.010], [0.050, 0.060], [0.020, 0.070]], 8, z.brass);
    k.gut(&[(Vec3::new(w[0] + 0.235, w[1] - 0.02, w[2] + 0.29), 0.026), (Vec3::new(w[0] + 0.40, w[1] + 0.12, w[2] + 0.34), 0.030), (Vec3::new(w[0] + 0.36, 0.55, w[2] + 0.44), 0.026), (Vec3::new(w[0] + 0.27, 0.30, w[2] + 0.44), 0.030)], 6, S::IRON);
    k.ram_between("pitman", 0, [w[0] + 0.26, w[1] - 0.02, w[2] + 0.29], c, [-TINE - 0.02, 0.30, 0.98], 0.036, 0.66);
    k.part("brake", [w[0] + 0.62, w[1] + 0.72, w[2]], |k| {
        k.tube([0.0, 0.0, -0.05], [0.0, 0.0, 0.05], 0.028, 7, S::STEEL);
        k.gut(&[(Vec3::ZERO, 0.026), (Vec3::new(-0.26, 0.09, 0.0), 0.022), (Vec3::new(-0.56, 0.045, 0.0), 0.024)], 6, z.bone);
        k.cube_r([-0.56, 0.022, 0.0], [0.17, 0.040, 0.075], [0.0, 0.0, 4.0], S::HIDE);
    });
    k.gut(&[(Vec3::new(w[0] + 0.62, w[1] + 0.72, w[2]), 0.030), (Vec3::new(w[0] + 0.72, w[1] + 0.50, w[2] + 0.22), 0.024), (Vec3::new(w[0] + 0.50, w[1] + 0.20, w[2] + 0.42), 0.022), (Vec3::new(w[0] + 0.04, w[1] - 0.01, w[2] + 0.44), 0.030)], 6, z.bone);
    let _ = s;
}
fn tower(k: &mut Bench, s: &Spec, z: &Dress) {
    let t = TOWER;
    // ---- a cage of four ribs, that lean together at the head, with a drum there, and hoops round it
    for (x, q) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        k.gut(&[(Vec3::new(t[0] + x * 0.25, 0.0, t[2] + q * 0.22), 0.050), (Vec3::new(t[0] + x * 0.27, 0.35, t[2] + q * 0.23), 0.028), (Vec3::new(t[0] + x * 0.265, 1.9, t[2] + q * 0.225), 0.024), (Vec3::new(t[0] + x * 0.20, 2.9, t[2] + q * 0.17), 0.026), (Vec3::new(t[0] + x * 0.05, 3.42, t[2] + q * 0.10), 0.030)], 6, z.bone);
    }
    for y in [0.52f32, 1.24, 1.96, 2.64] { let r = if y > 2.5 { 0.31 } else { 0.355 }; hoop(k, [t[0], y, t[2]], r, 0.012, 14, 4, S::IRON); }
    k.tube([t[0] - 0.16, 3.38, t[2]], [t[0] + 0.16, 3.38, t[2]], 0.070, 10, S::IRON);
    k.lathe([t[0], 3.38, t[2] - 0.02], [1.0, 0.0, 0.0], &[[0.088, 0.13], [0.088, 0.16]], 10, z.brass);
    // ---- the crank it is wound up by
    k.part("crank", [t[0] + 0.24, 3.38, t[2]], |k| {
        k.tube([-0.09, 0.0, 0.0], [0.03, 0.0, 0.0], 0.026, 7, S::STEEL);
        k.gear([0.0; 3], [1.0, 0.0, 0.0], 0.115, 12, 0.026, 0.026, z.brass);
        k.gut(&[(Vec3::new(0.03, 0.0, 0.0), 0.016), (Vec3::new(0.05, 0.14, 0.0), 0.013), (Vec3::new(0.05, 0.25, 0.0), 0.015)], 5, S::STEEL);
        k.tube([0.035, 0.25, 0.0], [0.13, 0.25, 0.0], 0.020, 7, S::HIDE);
    });
    // ---- the weight: a pear of lead on a ring. Somebody has scratched a face into it
    let bob = k.part("bob", [t[0], BOB, t[2]], |k| {
        k.lathe([0.0, -0.30, 0.0], [0.0, 1.0, 0.0], &[[0.055, 0.0], [0.150, 0.045], [0.172, 0.13], [0.150, 0.24], [0.085, 0.36], [0.055, 0.44], [0.060, 0.48]], 11, S::BLACK_IRON.polish(0.5).lit(1.3).rust(0.05, 5.0)).draw(F::Skin, |p, _| {
            let (u, v) = (p.w * 3 / 4, p.h / 2);
            for (a, b) in [(-3, 0), (-2, 0), (2, 0), (3, 0), (-2, 3), (-1, 4), (0, 4), (1, 4), (2, 3)] { p.put(u + a, v + b, [150, 148, 140, 255]); }
        });
        k.within(Affine3A::from_translation(Vec3::new(0.0, 0.225, 0.0)) * Affine3A::from_rotation_x(FRAC_PI_2), |k| hoop(k, [0.0; 3], 0.046, 0.012, 9, 5, S::STEEL));
    });
    k.chain("hoist", (0, [t[0], 3.32, t[2]]), (bob, [0.0, 0.27, 0.0]), 2.2, 0.026, S::STEEL);
    // ---- what it falls on: the end of a lever, whose other end is under them
    k.part("lever", [1.03, 0.115, 0.72], |k| {
        let q = |x: f32, y: f32, d: f32| Vec3::new(x, y, d);
        k.gut(&[(q(0.62, 0.02, 0.18), 0.055), (q(0.40, 0.0, 0.12), 0.040), (q(0.0, 0.0, 0.0), 0.050), (q(-0.36, -0.035, -0.12), 0.034), (q(-0.52, -0.050, -0.16), 0.028)], 7, S::IRON);
        k.tube([0.60, 0.02, 0.20], [0.60, 0.075, 0.20], 0.145, 10, S::STEEL);
        k.tube([0.0, 0.0, -0.085], [0.0, 0.0, 0.085], 0.032, 7, S::STEEL);
    });
    for q in [-0.075f32, 0.075] { k.taper([1.03, 0.0, 0.72 + q], [0.16, 0.030], [1.03, 0.150, 0.72 + q], [0.06, 0.026], S::IRON); }
    // ---- what it asks for, on a plate of enamel
    k.cube([t[0], 1.60, t[2] - 0.275], [0.74, 0.26, 0.016], if s.house == 1 { S::PLATE_DARK } else { S::ENAMEL }).draw(F::Front, |p, _| { p.frame(0, -1.2); let c = if s.house == 1 { [196, 204, 208, 255] } else { [70, 20, 16, 255] }; p.write((p.w - 19) / 2 + 1, (p.h - 5) / 2, "QUIET", 1, c); });
    for x in [-0.24f32, 0.24] { k.tube([t[0] + x, 1.60, t[2] - 0.27], [t[0] + x * 1.08, 1.60, t[2] - 0.20], 0.010, 5, S::STEEL); }
}
