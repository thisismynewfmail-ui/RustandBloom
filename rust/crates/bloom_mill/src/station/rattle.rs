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
    Trumpet { name: "t2", foot: [-0.90, 1.22, 0.62], out: [-0.7, 0.30, -0.65], long: 1.50, bell: [0.30, 0.110], home: [-1.10, 1.74, 0.12], way: [-0.55, 0.05, -1.0] },
    Trumpet { name: "t3", foot: [0.90, 1.22, 0.62], out: [0.7, 0.30, -0.65], long: 1.50, bell: [0.26, 0.095], home: [1.12, 1.44, 0.12], way: [0.45, 0.12, -1.0] },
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
        // (in the black house every second one is bright: or nobody could say from the other side of the hole what it is)
        let bright = i % if s.house == 1 { 2 } else { 4 } == 0;
        k.tube((c - d * thick).into(), (c + d * thick).into(), r * if bright { 1.085 } else { 1.045 }, 10, if bright { z.brass } else { z.bone.lit(0.82) });
        q += 0.040 + 0.028 * q;
        i += 1;
    }
    // and in the middle of it, deep down, a light no larger than a thumb. It goes round there as an eye does under a lid
    let mid = coil(2.45);
    k.part("pupil", [mid.x, mid.y, mid.z - 0.02], |k| {
        k.lathe([0.0, 0.0, 0.05], [0.0, 0.0, -1.0], &[[0.110, 0.0], [0.130, 0.03], [0.100, 0.07], [0.050, 0.05]], 10, z.brass);
        k.tube([0.0, 0.0, 0.0], [0.0, 0.0, -0.035], 0.045, 8, z.lamp);
        k.lamp([0.0, 0.0, -0.20], z.light.map(|c| c * if s.house == 1 { 1.0 } else { 0.7 }), 2.3);
    });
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
    k.cube([t[0], 1.60, t[2] - 0.275], [0.74, 0.26, 0.016], if s.house == 1 { S::PLATE_DARK } else { throat::clean(S::ENAMEL, 0.0).soot(-0.6) }).draw(F::Front, |p, _| { p.frame(0, -1.2); let c = if s.house == 1 { [196, 204, 208, 255] } else { [70, 20, 16, 255] }; p.write((p.w - 19) / 2 + 1, (p.h - 5) / 2, "QUIET", 1, c); });
    for x in [-0.24f32, 0.24] { k.tube([t[0] + x, 1.60, t[2] - 0.27], [t[0] + x * 1.08, 1.60, t[2] - 0.20], 0.010, 5, S::STEEL); }
}

// ---- what listens

/// A neck without an elbow: vertebrae on a string, from a socket to a hand that is simply where it ought to be. `out`: which way it leaves; `home`: where the hand is, and how it looks there.
fn neck(k: &mut Bench, name: &str, foot: P3, out: P3, long: f32, links: usize, thick: [f32; 2], l3: f32, home: (P3, P3), m: Stuff, core: Stuff) -> Id {
    let f = k.bone(&format!("{name}.foot"), foot);
    let part = |k: &mut Bench, on: Id, what: &str| k.on(on, |k| k.bone(&format!("{name}.{what}"), [0.0; 3]));
    let upper = part(k, f, "upper");
    let fore = part(k, upper, "fore");
    let wrist = part(k, fore, "wrist");
    let hand = part(k, wrist, "tool");
    let one = throat::vertebra(k, m);
    let p = long / links as f32;
    let ids: Vec<Id> = (0..links).map(|i| {
        let b = k.free_bone(format!("{name}.{i}"));
        let w = thick[0] + (thick[1] - thick[0]) * i as f32 / (links - 1).max(1) as f32;
        k.on(b, |k| { k.put(&one, Affine3A::from_scale_rotation_translation(Vec3::new(w, p * 1.02, w), Quat::from_rotation_y(PI), Vec3::ZERO)); k.tube([0.0, -p * 0.56, 0.0], [0.0, p * 0.56, 0.0], w * 0.24, 5, core); });
        b
    }).collect();
    k.joins.push(Join::Cord(Cord { links: ids, a: (f, Vec3::ZERO, out.into()), b: (hand, Vec3::Y * 0.02, Vec3::Y), long, stiff: 0.9, hang: 0.12, chain: false, live: 0.004 }));
    k.arms.push(Arm { name: name.into(), foot: f, upper, fore, wrist, tool: hand, lift: 0.0, lead: 0.0, l1: long * 0.5, l2: long * 0.5, l3, bend: 1.0, fingers: vec![], home: (Vec3::from(home.0) - Vec3::from(foot), Vec3::from(home.1).normalize_or(Vec3::NEG_Y)), free: true });
    hand
}
fn trumpets(k: &mut Bench, s: &Spec, z: &Dress) {
    for (i, t) in TRUMPETS.iter().enumerate() {
        // (what it sits in: a socket on the shell, with a lid of hide round it)
        k.lathe(t.foot, t.out, &[[0.100, -0.16], [0.115, -0.03], [0.094, 0.01], [0.060, 0.035]], 9, z.dark);
        let hand = neck(k, t.name, t.foot, t.out, t.long, LINKS, [0.100, 0.066], t.bell[0], (t.home, t.way), z.bone, S::SINEW_DARK);
        k.on(hand, |k| {
            k.lathe([0.0, 0.045, 0.0], [0.0, -1.0, 0.0], &[[0.018, 0.0], [0.036, 0.014], [0.036, 0.040], [0.026, 0.060]], 8, z.brass);
            // (one of them was lost, and is a kitchen funnel now)
            let odd = s.variant % 3 == 1 && i == 2 || s.variant % 3 == 2 && i == 3;
            flare(k, [0.0, 0.0, 0.0], [0.0, -1.0, 0.0], t.bell[0], [0.026, t.bell[1]], 11, if odd { S::STEEL } else if i % 2 == 0 { z.horn } else { z.brass }, if odd { S::IRON } else { z.throat }, if i % 2 == 0 { z.brass } else { z.horn });
            // a spur over it, by which it is turned
            k.gut(&[(Vec3::new(0.0, -0.01, 0.030), 0.012), (Vec3::new(0.0, -t.bell[0] * 0.36, 0.062), 0.011), (Vec3::new(0.0, -t.bell[0] * 0.74, 0.070), 0.004)], 5, z.bone);
        });
    }
    // (a button that has been in one of them for a long time)
    k.part("button", [PEN[0] - 0.14, 0.032, PEN[2] - 0.10], |k| { k.tube([0.0, -0.004, 0.0], [0.0, 0.004, 0.0], 0.022, 9, z.brass); k.tube([0.0, 0.0, 0.0], [0.0, 0.0065, 0.0], 0.012, 7, S::OIL); });
    // ---- a small hammer, as it is used on knees: it knocks along whoever it is, and the trumpets hear whether they are hollow
    k.bare = true;
    let a = k.arm("tap", [0.86, 1.86, 1.00], [-90.0, 0.0, 0.0], Size { upper: 0.92, fore: 0.88, heft: 0.070 }, Look::Insect, Tool::Bare(0.20));
    k.bare = false;
    // (measured from its foot, whose own up looks into the hall)
    let q = crate::kit::turn([-90.0, 0.0, 0.0]).inverse();
    k.at_home(a, (q * (Vec3::new(1.16, 2.62, 0.72) - Vec3::new(0.86, 1.86, 1.00))).into(), (q * Vec3::new(-0.35, 0.80, -0.45)).into());
    let hand = k.arms[a].tool;
    k.on(hand, |k| {
        k.gut(&[(Vec3::new(0.0, -0.10, 0.0), 0.010), (Vec3::new(0.0, -0.17, -0.004), 0.009)], 5, S::STEEL);
        // (it strikes with its front: a wedge of rubber in a brass shoe)
        k.taper([0.0, -0.225, -0.036], [0.060, 0.016], [0.0, -0.165, -0.036], [0.050, 0.036], S::RUBBER);
        k.cube([0.0, -0.195, -0.008], [0.034, 0.046, 0.030], z.brass);
        k.tube([0.0, -0.195, 0.004], [0.0, -0.195, 0.046], 0.008, 5, S::STEEL);
    });
}

// ---- how it says what it hears

/// Where the n-th tooth stands, and which way the jaw runs there.
fn tooth(i: usize) -> (Vec3, f32) {
    let u = i as f32 / (TEETH - 1) as f32;
    let (a, b) = (Vec3::from(JAW[0]), Vec3::from(JAW[1]));
    let d = (b - a).normalize();
    let out = Vec3::new(d.z, 0.0, -d.x);
    // (it bends, as a jaw does)
    (a.lerp(b, u) + out * 0.13 * (1.0 - (2.0 * u - 1.0).powi(2)), (-d.z).atan2(d.x).to_degrees())
}
fn jaw(k: &mut Bench, s: &Spec, z: &Dress) {
    let (a, b) = (tooth(0).0, tooth(TEETH - 1).0);
    let mid = tooth(TEETH / 2).0;
    // ---- a foot, a spine, and the jaw on it, open to above
    k.lathe([mid.x, 0.0, mid.z + 0.02], [0.0, 1.0, 0.0], &[[0.26, 0.0], [0.27, 0.03], [0.17, 0.07], [0.10, 0.16]], 10, S::IRON);
    k.spine(&[[mid.x, 0.12, mid.z + 0.02], [mid.x - 0.03, 0.50, mid.z + 0.06], [mid.x, 0.86, mid.z + 0.02]], [0.3, 0.0, 1.0], 0.150, 0.115, z.bone);
    let line: Vec<(Vec3, f32)> = std::iter::once((a + Vec3::new(-0.09, 0.10, 0.10), 0.020)).chain(std::iter::once((a + Vec3::new(-0.045, -0.03, 0.035), 0.046))).chain((0..TEETH).step_by(2).map(|i| (tooth(i).0 - Vec3::Y * (0.062 + 0.018 * (1.0 - (i as f32 / 7.0 - 1.0).powi(2))), 0.056))).chain([(b + Vec3::new(0.045, -0.03, 0.035), 0.046), (b + Vec3::new(0.09, 0.10, 0.10), 0.020)]).collect();
    k.gut(&line, 8, z.bone);
    // what it is lit by from behind: a slit behind each second tooth, so that one sees at once which of them stands up
    let deg = tooth(TEETH / 2).1;
    k.cube_r([mid.x + 0.02, mid.y + 0.10, mid.z + 0.125], [1.02, 0.24, 0.020], [0.0, deg, 0.0], z.plate).draw(F::Front, |t, _| {
        let c = if s.house == 1 { [110, 158, 178, crate::paint::shine(0.30)] } else { [196, 134, 64, crate::paint::shine(0.30)] };
        for u in (3..t.w - 3).step_by(3) { for v in 2..t.h - 2 { t.put(u, v, c); } }
        t.frame(1, -1.0);
    });
    k.lamp([mid.x + 0.02, mid.y + 0.16, mid.z - 0.06], z.light.map(|c| c * 0.25), 0.8);
    // ---- the teeth, a note each: the long ones are the low ones
    for (i, n) in TOOTH.into_iter().enumerate() {
        let (at, deg) = tooth(i);
        let u = i as f32 / (TEETH - 1) as f32;
        let (h, w) = (0.125 - 0.045 * u, 0.028 - 0.006 * u);
        k.part_r(n, [at.x, at.y - 0.022, at.z], [0.0, deg, 0.0], |k| {
            k.loft(&[([0.0, 0.0, 0.0], [w * 1.7, w * 1.5], 2.6), ([0.0, h * 0.55, 0.0], [w * 1.9, w * 1.4], 2.8), ([0.0, h, 0.0], [w * 1.2, w * 0.7], 2.4)], [0.0, 1.0, 0.0], 6, if s.variant % 3 == 2 && i == 9 { z.brass } else { z.tooth });
        });
        // its number
        if i % 2 == 0 { k.cube_r([at.x - 0.004, at.y - 0.085, at.z - 0.056], [0.036, 0.030, 0.008], [0.0, deg, 0.0], z.brass); }
    }
}
fn pen(k: &mut Bench, s: &Spec, z: &Dress) {
    let t = PEN;
    // ---- a small table on one leg
    k.lathe([t[0], 0.0, t[2]], [0.0, 1.0, 0.0], &[[0.21, 0.0], [0.22, 0.028], [0.13, 0.060], [0.050, 0.20], [0.040, 0.46], [0.062, 0.72], [0.110, 0.80]], 9, S::IRON);
    k.cube([t[0], 0.815, t[2]], [0.62, 0.034, 0.42], z.plate).panel(F::Top, 0.03);
    for x in [-0.27f32, 0.27] { k.gut(&[(Vec3::new(t[0] + x, 0.83, t[2] + 0.07), 0.026), (Vec3::new(t[0] + x * 1.03, 0.93, t[2] + 0.075), 0.017), (Vec3::new(t[0] + x, 1.00, t[2] + 0.07), 0.026)], 6, z.bone); }
    // ---- a drum with paper on it; and what stands on the paper: all quiet, all quiet, and then something was found
    k.part("drum", [t[0], 1.0, t[2] + 0.07], |k| {
        k.tube([-0.30, 0.0, 0.0], [0.30, 0.0, 0.0], 0.012, 6, S::STEEL);
        k.tube([-0.215, 0.0, 0.0], [0.215, 0.0, 0.0], 0.112, 14, S::SHELL.lit(0.95)).draw(F::Skin, |p, d| {
            // (its length runs down the tile; one goes round it across)
            for (row, big) in [(0.24f32, 3.0f32), (0.52, 1.2), (0.78, 2.4)] {
                let v0 = p.h as f32 * row;
                let mut last = v0;
                for u in 0..p.w {
                    let loud = if (u * 7 / p.w.max(1)) % 3 == 1 { big } else { 0.3 };
                    let v = v0 + d.range(-loud, loud);
                    let (a, b) = (last.min(v), last.max(v));
                    for q in a as i32..=b as i32 { p.put(u, q, [44, 30, 34, 255]); }
                    last = v;
                }
            }
        });
        for x in [-0.222f32, 0.222] { k.tube([x - 0.007, 0.0, 0.0], [x + 0.007, 0.0, 0.0], 0.122, 14, z.brass); }
    });
    // ---- the pen: the leg of a bird, with a nib
    k.part("nib", [t[0] - 0.02, 1.02, t[2] - 0.155], |k| {
        k.lathe([0.0, -0.20, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.018, 0.02], [0.014, 0.18], [0.024, 0.20], [0.012, 0.225]], 7, z.brass);
        k.gut(&[(Vec3::new(0.0, 0.01, 0.0), 0.011), (Vec3::new(0.0, 0.085, 0.040), 0.008), (Vec3::new(0.0, 0.110, 0.088), 0.009)], 5, z.bone);
        k.gut(&[(Vec3::new(0.0, 0.110, 0.088), 0.008), (Vec3::new(0.0, 0.070, 0.112), 0.0055), (Vec3::new(0.0, 0.030, 0.119), 0.002)], 5, S::STEEL);
    });
    // ---- the paper it has written on already, down over the edge and in folds on the floor
    let m = S::SHELL.lit(0.80);
    let (x, zb) = (t[0], t[2] + 0.195);
    k.sheet([x - 0.19, 0.985, zb - 0.012], [0.38, 0.0, 0.0], [0.0, -0.16, 0.022], m);
    k.sheet([x - 0.19, 0.825, zb + 0.020], [0.38, 0.0, 0.0], [0.012, -0.62, 0.020], m);
    for i in 0..9 { let (y, f) = (0.012 + 0.020 * i as f32, if i % 2 == 0 { 1.0f32 } else { -1.0 }); k.sheet([x - 0.19 + 0.006 * (i % 3) as f32, y, zb + 0.10 - 0.075 * f], [0.38, 0.0, 0.0], [0.0, 0.020, 0.150 * f], m); }
    // ---- a lamp on a stalk, that looks on to the paper
    k.gut(&[(Vec3::new(x + 0.24, 0.83, t[2] - 0.15), 0.014), (Vec3::new(x + 0.27, 1.10, t[2] - 0.13), 0.009), (Vec3::new(x + 0.18, 1.27, t[2] - 0.07), 0.009), (Vec3::new(x + 0.10, 1.26, t[2] - 0.03), 0.010)], 5, z.brass);
    k.cone([x + 0.10, 1.285, t[2] - 0.03], [x + 0.085, 1.215, t[2] - 0.015], 0.022, 0.060, 9, if s.house == 1 { S::PLATE_DARK } else { S::ENAMEL_GREEN });
    k.tube([x + 0.086, 1.222, t[2] - 0.016], [x + 0.083, 1.208, t[2] - 0.013], 0.034, 8, z.lamp);
    k.lamp([x + 0.07, 1.14, t[2] - 0.01], z.light.map(|c| c * 0.7), 1.3);
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// How far over the ribs stand open, at the post, at the elbow and at the cushion.
fn ajar(x: f32) -> [f32; 3] { [-x * 118.0, x * 152.0, -x * 34.0] }
/// How long it is about one thing when nobody is there.
const ACT: f32 = 24.0;

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, [[-1.4, 0.8, -2.0], [1.4, 2.4, -1.2]]);
    idle::acts(rig, spec, p, n, "rattle", ACT, &|s, i| act(s, rig, i));
    idle::notices(rig, spec, p, n, "rattle", &|s| notice(s, rig));
    plate::habit(rig, p, n);
    let b = |q: &str| rig.bone(q);
    // ---- as it stands while nobody is in it: the tines back under the shell, the ribs folded, the fan shut, the weight tight on its chain
    p.slide(b("horse"), Vec3::Z * BACK);
    for (i, r) in RIBS.iter().enumerate() { let x = [-1.0f32, 1.0][i % 2]; for (q, d) in r.iter().zip(ajar(x)) { p.turn(b(q), Vec3::Y, d); } }
    p.turn(b("horn"), Vec3::X, -34.0);
    p.cords[rig.cord("hoist")].long = Some(0.0);
    // (the lead hangs below, where lead belongs; and it grows with what nobody has fetched)
    p.turn(b("wheel"), Vec3::Z, 180.0);
    let much = 0.80 + 0.50 * (n.state / 400.0).clamp(0.0, 1.0).sqrt();
    p.grow[b("lump") as usize] = Vec3::splat(much);
    if n.t.is_some() { p.grow[b("button") as usize] = Vec3::splat(GONE); }
    // ---- it is alive: the skin in its throat goes in and out, the horn gives a little with it, the light behind the skin wavers
    let s = n.seed as u64;
    let own = idle(n);
    let breath = (n.run * 1.15 + (s % 7) as f32).sin();
    p.grow[b("skin") as usize] *= Vec3::new(1.0, 1.0, 1.0 + 0.7 * breath * own);
    p.turn(b("horn"), Vec3::X, 1.1 * breath * own);
    p.turn(b("horn"), Vec3::Z, 1.6 * stir(n.run * 0.23, s ^ 3) * own);
    p.lamp[light(rig, "horn")] *= 0.86 + 0.14 * stir(n.clock * 2.1, s ^ 9);
    p.slide(b("pupil"), Vec3::new(stir(n.run * 0.5, s ^ 11), stir(n.run * 0.43, s ^ 13), 0.0) * 0.035);
    p.turn(b("bob"), Vec3::Y, 24.0 * stir(n.run * 0.11, s ^ 5));
    p.turn(b("drum"), Vec3::X, -(n.run * 1.4).rem_euclid(360.0));
}

/// One of the things it does when there is nothing to do.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let mut t: [Hand; 5] = std::array::from_fn(|i| s.hand(rig.arm(TRUMPETS[i].name)));
    let home = |i: usize| Vec3::from(TRUMPETS[i].home);
    let b = |q: &str| rig.bone(q);
    // (none of them is ever quite still)
    fn look(s: &mut Score, h: &mut Hand, at: f32, long: f32, to: Spot, p: Vec3, e: Ease) { h.t = h.t.max(at); s.point(h, Way::To(to), long * 0.7); s.to(h, Spot::At(p), long, e); }
    let up = |s: &mut Score, i: usize, t: f32, high: f32| { let q = b(TOOTH[i]); s.go(q, Dof::Long, t, 0.09, high, Ease::Out); s.go(q, Dof::Long, t + 0.11, 0.7, 0.0, Ease::Soft); s.sound(t, "arm.mill.reed", Spot::At(tooth(i).0), 0.35, 0.55 + i as f32 / TEETH as f32); };
    let which = (i * 5 + s.dice.below(2) as u64 * 3) % 6;
    if which != 3 { s.set(b("button"), Dof::Size, -1.0); }
    match which {
        0 => {
            // ---- it goes through its notes. One of them is not as it was yesterday
            let mid = Spot::At(tooth(TEETH / 2).0);
            for i in 0..5 { let p = home(i) + Vec3::new(-0.10, -0.12, -0.10); look(s, &mut t[i], 0.6 + 0.2 * i as f32, 0.9, mid, p, Ease::Soft); }
            let bad = s.dice.int(3, 11) as usize;
            for n in 0..TEETH { up(s, n, 2.4 + 0.30 * n as f32, if n == bad { 0.5 } else { 1.1 }); }
            let q = 2.4 + 0.30 * TEETH as f32;
            for i in 0..5 { let p = home(i) + Vec3::new(-0.16, -0.20, -0.20); let to = Spot::At(tooth(bad).0); look(s, &mut t[i], q + 0.1 * i as f32, 0.25, to, p, Ease::Snap); }
            for n in 0..3 { up(s, bad, q + 0.9 + 1.5 * n as f32, 0.6 + 0.5 * n as f32); }
            up(s, bad - 1, q + 5.4, 1.1);
            up(s, bad, q + 5.7, 1.1);
            up(s, bad + 1, q + 6.0, 1.1);
            for (i, h) in t.iter_mut().enumerate() { h.t = q + 7.4 + 0.25 * i as f32; s.home(h, 1.4); }
        }
        1 => {
            // ---- it listens to the house: every ear to another wall; and then, all of them at once, to one place far down
            let far = [[-6.0f32, 3.0, 3.0], [6.0, 2.0, 1.0], [-5.0, 0.0, -3.0], [4.0, 0.5, -5.0], [1.0, 8.0, 0.0]];
            for round in 0..2 { for i in 0..5 { let f = far[(i + round * 2) % 5]; let p = home(i) + Vec3::new(f[0], f[1] - 2.0, f[2]).normalize() * 0.16; let at = 0.5 + 2.9 * round as f32 + s.dice.range(0.0, 0.9); look(s, &mut t[i], at, 0.7, Spot::at(f), p, Ease::Stalk); } }
            let down = Spot::at([s.dice.range(-1.5, 1.5), -7.0, -7.0]);
            for i in 0..5 { let at = 8.2 + s.dice.range(0.0, 0.12); let p = home(i) + Vec3::new(0.0, -0.22, -0.26); look(s, &mut t[i], at, 0.20, down, p, Ease::Snap); }
            s.go(b("horn"), Dof::RX, 8.4, 0.5, -12.0, Ease::Stalk);
            let n = b("nib");
            for i in 0..16 { let v = s.dice.range(6.0, 26.0) * if i % 2 == 0 { 1.0 } else { -1.0 } * (1.0 - i as f32 / 17.0); s.go(n, Dof::RY, 9.0 + 0.11 * i as f32, 0.10, v, Ease::Line); }
            s.go(n, Dof::RY, 10.8, 0.2, 0.0, Ease::Soft);
            s.sound(9.0, "arm.mill.pen", Spot::on(n, [0.0; 3]), 0.4, 1.0);
            let low = s.dice.int(0, 2) as usize;
            for q in 0..4 { up(s, low, 9.1 + 1.3 * q as f32, 1.5 - 0.3 * q as f32); }
            s.go(b("horn"), Dof::RX, 15.0, 2.0, 0.0, Ease::Soft);
            for (i, h) in t.iter_mut().enumerate() { h.t = 15.2 + 0.6 * ((i * 3) % 5) as f32; s.home(h, 1.8); }
        }
        2 => {
            // ---- one of them is laid on its own shell, as doctors do it; and what it hears there it does not like
            let c = Vec3::new(0.70, 2.86, 0.92);
            look(s, &mut t[1], 0.8, 1.6, Spot::At(c + Vec3::new(-0.1, -0.1, 0.3)), c + Vec3::new(0.10, 0.10, -0.30), Ease::Stalk);
            look(s, &mut t[1], 2.6, 0.7, Spot::At(c + Vec3::new(-0.1, -0.1, 0.3)), c + Vec3::new(0.03, 0.03, -0.10), Ease::Soft);
            for (i, at) in [(0usize, 3.6f32), (4, 4.0), (2, 4.5), (3, 4.7)] { let p = home(i) + Vec3::new(0.10 * -home(i).x.signum(), 0.06, 0.06); look(s, &mut t[i], at, 0.8, Spot::At(c), p, Ease::Stalk); }
            let q = 7.4 + s.dice.range(0.0, 1.0);
            look(s, &mut t[1], q, 0.16, Spot::At(c), c + Vec3::new(0.24, 0.16, -0.55), Ease::Snap);
            for (i, d) in [(0usize, 0.10f32), (4, 0.16), (2, 0.22), (3, 0.13)] { let p = home(i) + Vec3::new(0.0, 0.08, -0.14); look(s, &mut t[i], q + d, 0.18, Spot::At(c), p, Ease::Snap); }
            s.go(b("horn"), Dof::RX, q + 0.05, 0.25, 14.0, Ease::Snap);
            s.go(b("horn"), Dof::RX, q + 2.5, 1.8, 0.0, Ease::Soft);
            // once more, to be sure; and nobody says anything about it
            look(s, &mut t[1], q + 2.6, 1.3, Spot::At(c), c + Vec3::new(0.05, 0.05, -0.12), Ease::Stalk);
            for (n, i) in [1usize, 0, 4, 2, 3].into_iter().enumerate() { t[i].t = t[i].t.max(q + 6.2 + 0.5 * n as f32); s.home(&mut t[i], 1.6); }
        }
        3 => {
            // ---- one of them has something in it. It is a button; it has been in there for years
            let q = b("button");
            let p = Vec3::new(0.94, 1.36, 0.06);
            look(s, &mut t[3], 0.6, 0.9, Spot::At(p - Vec3::Y * 2.0), p, Ease::Soft);
            for n in 0..3 { let at = 1.8 + 1.3 * n as f32; s.shake(&Hand { t: at, ..t[3] }, 0.55, 0.030, 9.0); s.sound(at, "arm.mill.zing", Spot::At(p), 0.25, 1.1); }
            look(s, &mut t[3], 5.6, 0.35, Spot::At(p - Vec3::Y * 2.0), p + Vec3::Y * 0.22, Ease::Out);
            look(s, &mut t[3], 5.95, 0.12, Spot::At(p - Vec3::Y * 2.0), p - Vec3::Y * 0.02, Ease::Hit);
            // it falls, jumps, runs on its edge and lies there
            s.set(q, Dof::Size, -1.0);
            s.go(q, Dof::Size, 6.08, 0.02, 0.0, Ease::Line);
            let floor = Vec3::new(0.0, 0.050, -1.2);
            s.rides(rig, q, 0.0, 0.0, Spot::At(p - Vec3::Y * 0.1), Quat::from_rotation_z(1.2), Ease::Line, [0.0; 3]);
            let a = Vec3::new(p.x - 0.03, floor.y, p.z - 0.04);
            let e = s.rides(rig, q, 6.10, 0.50, Spot::At(a), Quat::from_rotation_x(0.4), Ease::Drop, [0.0; 3]);
            s.sound(e, "arm.mill.coin", Spot::At(a), 0.5, 1.4);
            let e = s.rides(rig, q, e, 0.32, Spot::At(a + Vec3::new(-0.10, 0.0, -0.10)), Quat::from_rotation_z(1.5), Ease::Line, [0.0, 0.12, 0.0]);
            s.sound(e, "arm.mill.coin", Spot::At(a), 0.3, 1.5);
            let end = a + Vec3::new(-0.46, 0.0, -0.36);
            let e = s.rides(rig, q, e, 1.5, Spot::At(end + Vec3::Y * 0.018), Quat::from_rotation_y(0.8) * Quat::from_rotation_z(1.45), Ease::Out, [0.0; 3]);
            let e = s.rides(rig, q, e, 0.5, Spot::At(end), Quat::from_rotation_y(2.2), Ease::Soft, [0.0; 3]);
            for (n, i) in [3usize, 2, 1, 0, 4].into_iter().enumerate() { let p = home(i) + Vec3::new(-home(i).x * 0.12, -0.25, -0.12); let long = if i == 3 { 0.4 } else { 0.35 }; look(s, &mut t[i], 6.7 + 0.12 * n as f32, long, Spot::On(q, Vec3::ZERO), p, Ease::Snap); }
            // and then it takes it up again
            look(s, &mut t[3], e + 1.4, 1.0, Spot::On(q, Vec3::ZERO), end + Vec3::new(0.12, 0.42, 0.16), Ease::Stalk);
            look(s, &mut t[3], e + 2.6, 0.4, Spot::At(end), end + Vec3::Y * 0.035, Ease::Soft);
            s.go(q, Dof::Size, e + 3.0, 0.08, -1.0, Ease::Line);
            s.sound(e + 3.0, "arm.mill.swallow", Spot::At(end), 0.35, 1.5);
            for (n, i) in [3usize, 1, 0, 2, 4].into_iter().enumerate() { t[i].t = t[i].t.max(e + 3.4 + 0.3 * n as f32); s.home(&mut t[i], 1.5); }
        }
        4 => {
            // ---- the brake is lifted, for no reason, and the lead in the wheel swings to and fro until it hangs; all heads go with it, as at a ball game
            let (w, k) = (b("wheel"), b("brake"));
            s.go(k, Dof::RZ, 0.8, 0.3, -7.0, Ease::Snap);
            s.sound(0.85, "arm.mill.toggle", Spot::on(k, [0.0; 3]), 0.4, 1.0);
            let (mut a, mut q) = (s.dice.range(80.0, 125.0) * s.dice.sign(), 1.3);
            let hub = Vec3::from(WHEEL);
            let mut n = 0;
            while a.abs() > 3.0 {
                let one = if n == 0 { 1.9 } else { 1.35 + 0.35 * (a.abs() / 120.0) };
                s.go(w, Dof::RZ, q, one, a, Ease::Soft);
                let g = (a - 90.0).to_radians();
                let c = Spot::At(hub + Vec3::new(g.cos(), g.sin(), 0.0) * RIM);
                for i in 0..5 { let p = home(i) + Vec3::new(-0.10 + g.cos() * 0.10, -0.10, -0.06); look(s, &mut t[i], q + 0.10 + 0.05 * i as f32, one * 0.8, c, p, Ease::Soft); }
                s.sound(q + one * 0.5, "arm.mill.lean", Spot::At(hub), 0.35 * (a.abs() / 120.0).min(1.0), 0.8);
                q += one;
                a *= -0.72;
                n += 1;
            }
            s.go(w, Dof::RZ, q, 1.2, 0.0, Ease::Soft);
            s.go(k, Dof::RZ, q + 1.0, 0.25, 0.0, Ease::Hit);
            for (i, h) in t.iter_mut().enumerate() { h.t = h.t.max(q + 1.2 + 0.3 * i as f32); s.home(h, 1.5); }
        }
        _ => {
            // ---- it falls asleep: one ear after another sinks, the horn hangs; and then there was something
            for (n, i) in [4usize, 1, 2, 0, 3].into_iter().enumerate() { let p = home(i) + Vec3::new(home(i).x * 0.04, -0.34 - 0.10 * (n % 2) as f32, 0.10); look(s, &mut t[i], 0.8 + 1.5 * n as f32, 3.2, Spot::At(p + Vec3::new(home(i).x * 0.1, -3.0, -0.8)), p, Ease::Soft); }
            s.go(b("horn"), Dof::RX, 2.0, 7.0, -17.0, Ease::Soft);
            s.sound(6.5, "arm.mill.breath", Spot::on(b("horn"), [0.0, 0.0, -0.8]), 0.3, 0.7);
            let q = 14.5 + s.dice.range(0.0, 2.0);
            let you = Spot::On(b("you"), Vec3::ZERO);
            up(s, s.dice.clone().below(TEETH), q - 0.15, 1.8);
            for i in 0..5 { let p = home(i) + Vec3::new(0.0, 0.14, -0.10); look(s, &mut t[i], q + 0.03 * i as f32, 0.16, you, p, Ease::Snap); }
            s.go(b("horn"), Dof::RX, q + 0.04, 0.30, 10.0, Ease::Snap);
            s.go(b("horn"), Dof::RX, q + 3.4, 1.8, 0.0, Ease::Soft);
            for (i, h) in t.iter_mut().enumerate() { h.t = q + 3.0 + 0.4 * i as f32; s.home(h, 1.6); }
        }
    }
}

/// Somebody has come near. All five are at them at once, each at another height; and then two of them have heard something, and go to where one has one's pockets.
fn notice(s: &mut Score, rig: &Rig) {
    let you = rig.bone("you");
    let on = |p: P3| Spot::On(you, p.into());
    let home = |i: usize| Vec3::from(TRUMPETS[i].home);
    let mut t: [Hand; 5] = std::array::from_fn(|i| s.hand(rig.arm(TRUMPETS[i].name)));
    let lean = |i: usize, far: f32| home(i) + Vec3::new(-home(i).x * 0.10, -0.12, -0.55 * far);
    for i in 0..5 { t[i].t = 0.05 + 0.07 * i as f32; s.point(&t[i], Way::To(on([0.0, 0.0, 0.0])), 0.15); s.to(&mut t[i], Spot::At(lean(i, 0.6)), 0.24, Ease::Snap); }
    s.heeds(rig.bone("horn"), 0.2, 0.8, Some(on([0.0; 3])), 24.0, 0.0);
    // ---- heart, breath, coat
    for (n, y) in [-0.30f32, -0.55, 0.05].into_iter().enumerate() { let i = [0usize, 3, 4][n]; t[i].t = 1.1 + 0.4 * n as f32; s.point(&t[i], Way::To(on([0.0, y, 0.0])), 0.3); s.to(&mut t[i], Spot::At(lean(i, 0.8)), 0.6, Ease::Stalk); }
    // ---- there: something small, of metal. And its tooth stands up
    let n = s.dice.int(8, 13) as usize;
    let q = rig.bone(TOOTH[n]);
    let t0 = 3.2;
    let side = s.dice.sign() * 0.22;
    for i in 0..5 { t[i].t = t[i].t.max(t0 + 0.04 * i as f32); s.point(&t[i], Way::To(on([side, -0.78, 0.0])), 0.15); let p = if i == 2 || i == 1 { lean(i, 1.0) + Vec3::new(0.0, -0.25, -0.05) } else { lean(i, 0.8) }; s.to(&mut t[i], Spot::At(p), 0.22, Ease::Snap); }
    for k in 0..3 { let at = t0 + 0.15 + 2.6 * k as f32; s.go(q, Dof::Long, at, 0.08, 1.7 - 0.4 * k as f32, Ease::Out); s.go(q, Dof::Long, at + 0.12, 1.5, 0.0, Ease::Soft); s.sound(at, "arm.mill.reed", Spot::At(tooth(n).0), 0.45, 0.55 + n as f32 / TEETH as f32); }
    let nib = rig.bone("nib");
    for k in 0..7 { s.go(nib, Dof::RY, t0 + 0.4 + 0.12 * k as f32, 0.11, 20.0 * 0.7f32.powi(k) * if k % 2 == 0 { 1.0 } else { -1.0 }, Ease::Line); }
    s.go(nib, Dof::RY, t0 + 1.3, 0.2, 0.0, Ease::Soft);
    // ---- and from then on they know where it is: one ear stays there, whatever the others do
    let mut at = 6.5;
    while at < 25.0 {
        let i = [0usize, 1, 3, 4][s.dice.below(4)];
        t[i].t = t[i].t.max(at);
        let y = *s.dice.pick(&[0.0f32, -0.30, -0.78, -1.40]);
        s.point(&t[i], Way::To(on([s.dice.clone().range(-0.2, 0.2), y, 0.0])), 0.25);
        let p = lean(i, s.dice.clone().range(0.5, 1.0)) + Vec3::Y * s.dice.range(-0.12, 0.10);
        s.to(&mut t[i], Spot::At(p), 0.35, *s.dice.clone().pick(&[Ease::Snap, Ease::Stalk]));
        at += s.dice.range(0.9, 2.2);
    }
    s.end(27.0);
}

// ------------------------------------------------------------------------------------------------ what it does with them

/// Something they have about them, as far as it has to do with it.
#[derive(Clone, Copy, Debug)]
struct Bit {
    i: u8,
    sort: u8,
    /// where they have it, on whoever is 1.65 m tall, between their soles nought; and which way it comes out there
    at: Vec3,
    out: Vec3,
    /// the note at which it answers, 0 low .. 1 high
    note: f32,
    /// too large for a throat
    big: bool,
    /// how it lies, how high its middle is then, and how far it goes to the side
    lies: Quat,
    half: f32,
    wide: f32,
}
/// Something that has fallen: when, where on the fan (degrees from behind them, over their right, and how far out).
#[derive(Clone, Copy, Debug)]
struct Fell { b: Bit, t: f32, deg: f32, r: f32 }

/// How often it shakes them in a second, for such a note.
fn hertz(note: f32) -> f32 { 4.2 + 8.0 * note }

struct Ear<'a> {
    rig: &'a Rig,
    j: &'a Job,
    p: Plate,
    /// how large they are, 1 for 1.65 m; how much lower everything on them is, if they have no legs to stand on; how far they are lifted
    k: f32,
    low: f32,
    up: f32,
    bits: Vec<Bit>,
    cage: Id,
    t: [Hand; 5],
    tap: Hand,
    fell: Vec<Fell>,
    /// from when on it shakes how often
    pace: Vec<(f32, f32)>,
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let mut e = Ear::new(&mut s, rig, j);
    match MAKE.options[(j.option as usize).min(MAKE.options.len() - 1)].id {
        "softly" => e.softly(&mut s),
        "blow" => e.blow(&mut s),
        "note" => e.note(&mut s),
        "listen" => e.listens(&mut s),
        _ => e.quiet(&mut s),
    }
    s.done()
}

impl<'a> Ear<'a> {
    fn new(s: &mut Score, rig: &'a Rig, j: &'a Job) -> Ear<'a> {
        let (k, low) = (Plate::big(j), Plate::low(j));
        // (whoever is very tall is lifted no further than there is room for under the horn)
        let up = (3.08 - plate::HIGH - 1.68 * k + low * k).clamp(0.08, LIFT);
        let mut d = s.dice.fork("where they have it");
        let mut bits = vec![];
        for (i, t) in j.things.iter().enumerate() {
            let q = Vec3::from(t.size);
            // (it lies on its flattest side)
            let (lies, half, wide) = if q.y <= q.x.min(q.z) { (Quat::IDENTITY, q.y, q.x.max(q.z)) } else if q.x <= q.z { (Quat::from_rotation_z(FRAC_PI_2), q.x, q.y.max(q.z)) } else { (Quat::from_rotation_x(FRAC_PI_2), q.z, q.y.max(q.x)) };
            // (somebody is not laid on her side, whatever is the flattest of her)
            let (lies, half, wide) = if t.sort == sort::SOMEBODY { (Quat::IDENTITY, q.y, q.x.max(q.z)) } else { (lies, half, wide) };
            let big = q.max_element() > 0.30 || half > 0.13;
            // (which side it is on, if the game says)
            let x = match t.from { from::HAND_L | from::POCKET_L | from::ARM_L | from::SHIN_L => -1.0, from::HAND_R | from::POCKET_R | from::ARM_R | from::SHIN_R => 1.0, _ => d.sign() };
            // ---- a pocket at the side, a sleeve, the collar behind, the hair, the shaft of a boot; what is large they have under their arm
            let (at, out) = if big { (Vec3::new(x * 0.31, 0.74, 0.10), Vec3::new(x, 0.0, 0.25)) } else {
                let hip = (Vec3::new(x * 0.215, 0.87, 0.0), Vec3::new(x, 0.15, 0.0));
                let sleeve = (Vec3::new(x * 0.232, 0.725, -0.02), Vec3::new(x * 0.8, -0.3, -0.4));
                let collar = (Vec3::new(x * 0.05, 1.19, 0.125), Vec3::new(x * 0.4, 0.4, 1.0));
                let hair = (Vec3::new(x * 0.13, 1.56, 0.12), Vec3::new(x * 0.9, 0.3, 0.7));
                let boot = (Vec3::new(x * 0.115, 0.17, 0.03), Vec3::new(x, 0.35, 0.3));
                let pick = match t.sort {
                    _ if matches!(t.from, from::POCKET_L | from::POCKET_R | from::HAND_L | from::HAND_R) => 0,
                    _ if matches!(t.from, from::ARM_L | from::ARM_R | from::FIST) => 1,
                    _ if matches!(t.from, from::BACK | from::LINING) => 2,
                    _ if matches!(t.from, from::SHIN_L | from::SHIN_R) => 4,
                    sort::PAPER => d.weighted(&[0.4, 1.0, 0.8, 0.0, 0.6]),
                    sort::MONEY => d.weighted(&[1.0, 0.2, 0.0, 0.0, 0.5]),
                    sort::TRINKET if t.mass < 0.006 => d.weighted(&[0.0, 0.5, 0.6, 1.0, 0.0]),
                    sort::TRINKET => d.weighted(&[1.0, 0.7, 0.3, 0.1, 0.5]),
                    _ => 0,
                };
                [hip, sleeve, collar, hair, boot][pick]
            };
            let mut at = at;
            at.y -= low.min(at.y - 0.12).max(0.0);
            let note = (1.0 - (1.0 + t.mass * 9.0).ln() / 217.0f32.ln() + d.range(-0.07, 0.07)).clamp(0.02, 0.98);
            // (the n-th thing of the score is the n-th of theirs, whether there is one or not)
            let q = s.thing(Spot::On(rig.bone("plate"), at * k), lies);
            s.size(q, 0.0, 0.0, GONE, Ease::Line);
            if t.sort != sort::NOTHING { bits.push(Bit { i: i as u8, sort: t.sort, at, out: out.normalize(), note, big, lies, half: half * 0.5, wide: wide * 0.5 }); }
        }
        let t = std::array::from_fn(|i| s.hand(rig.arm(TRUMPETS[i].name)));
        let tap = s.hand(rig.arm("tap"));
        Ear { rig, j, p: Plate::of(rig), k, low, up, bits, cage: rig.bone("shake.c"), t, tap, fell: vec![], pace: vec![(0.0, 6.0)] }
    }
    fn part(&self, n: &str) -> Id { self.rig.bone(n) }
    /// Where a place on them is in the room, once they are lifted.
    fn at(&self, p: Vec3) -> Vec3 { Vec3::from(plate::AT) + p * self.k + Vec3::Y * self.up }
    /// The same, for what is said of somebody who stands.
    fn high(&self, p: P3) -> Vec3 { self.at(Vec3::new(p[0], (p[1] - self.low).max(0.10), p[2])) }
    /// A place on the fan: how far round, how far out, how high over it.
    fn on_fan(&self, deg: f32, r: f32, high: f32) -> Spot { let a = deg.to_radians(); Spot::on(self.cage, [a.sin() * r, FLOOR + high, a.cos() * r]) }
    fn says(&self, s: &mut Score, t: f32, about: &'static str) { if self.j.awake { s.say(t, Voice::Victim, about); } }

    // ---- how it moves

    /// A trumpet goes there and listens at something.
    fn send(&mut self, s: &mut Score, i: usize, t: f32, long: f32, at: Vec3, to: Spot, e: Ease) -> f32 {
        let h = &mut self.t[i];
        h.t = h.t.max(t);
        s.point(h, Way::To(to), long * 0.7);
        s.to(h, Spot::At(at), long, e);
        h.t
    }
    /// Where each of them waits, near enough to hear and not in anybody's way.
    fn post(&self, i: usize) -> Vec3 {
        let w = (self.k - 1.0) * 0.22;
        let p = [[-0.66 - w, 1.50, -0.18], [0.68 + w, 1.56, -0.12], [-0.70 - w, 0.62, -0.20], [0.72 + w, 0.56, -0.16], [0.34 + w, 1.74, 0.34]][i];
        self.high(p)
    }
    /// All of them turn to one place; those on its own side go close.
    fn all_to(&mut self, s: &mut Score, t: f32, b: &Bit) {
        let c = self.at(b.at);
        let near = if b.at.x < 0.0 { [0, 2] } else { [1, 3] };
        let near = near[(b.at.y < 1.0 - self.low * 0.8) as usize];
        for i in 0..5 {
            let late = s.dice.range(0.0, 0.14);
            if i == near || i == 4 && b.at.y > 1.1 {
                s.sound(t + late, "arm.mill.ear", Spot::At(self.post(i)), 0.45, 1.25 - 0.09 * i as f32);
                let o = b.out * (0.17 + b.wide.min(0.12)) + Vec3::new(0.0, if b.at.y < 1.0 { -0.05 } else { 0.03 }, if i == 4 { 0.08 } else { -0.04 });
                self.send(s, i, t + late, 0.26, c + o, Spot::At(c), Ease::Snap);
            } else {
                let q = self.post(i);
                self.send(s, i, t + late, 0.32, q + (c - q) * 0.12, Spot::At(c), Ease::Snap);
            }
        }
    }
    fn all_wait(&mut self, s: &mut Score, t: f32, long: f32, look: Spot) {
        for i in 0..5 { let late = s.dice.range(0.0, 0.25); let q = self.post(i); let o = Vec3::new(s.dice.range(-0.04, 0.04), s.dice.range(-0.05, 0.05), s.dice.range(-0.04, 0.04)); self.send(s, i, t + late, long, q + o, look, Ease::Stalk); }
    }
    /// From `t` on it shakes them so often, so strongly (1: as one would think), and has got there `long` later. What goes up and down goes by three wheels, one in the other.
    fn shakes(&mut self, s: &mut Score, t: f32, long: f32, hz: f32, much: f32) -> f32 {
        let was = self.pace.last().map_or(6.0, |p| p.1);
        let loud = (s.now(self.part("shake.b"), Dof::Y, t) * was / 0.030).clamp(0.0, 2.0);
        for (n, q) in [("shake.a", 1.0f32), ("shake.b", -2.0), ("shake.c", 1.0)] { s.spin(self.part(n), Vec3::X, t, long, hz * q); }
        let a = 0.030 / hz.max(2.0) * much;
        for n in ["shake.b", "shake.c"] { s.go(self.part(n), Dof::Y, t, long, a, Ease::Soft); }
        s.spin(self.part("wheel"), Vec3::Z, t, long, -hz / KNUCKLES as f32);
        s.hum_to(t, long, "arm.on.mill.tremble", Spot::on(self.cage, [0.0, 0.1, 0.4]), [0.75 * loud.min(1.2), 0.75 * much.min(1.2)], [was / 8.0, hz / 8.0]);
        s.hum_to(t, long, "arm.on.mill.flywheel", Spot::on(self.part("wheel"), [0.0; 3]), [0.5 * loud.min(1.0), 0.5 * much.min(1.0)], [was / 8.0, hz / 8.0]);
        self.pace.push((t + long, hz));
        t + long
    }
    /// It stays as it is for so long: that is heard as well.
    fn stays(&self, s: &mut Score, t: f32, long: f32) -> f32 {
        let hz = self.pace.last().map_or(6.0, |p| p.1);
        let much = (s.now(self.part("shake.b"), Dof::Y, t) * hz / 0.030).clamp(0.0, 1.4);
        if much > 0.02 {
            s.hum(t, long, "arm.on.mill.tremble", Spot::on(self.cage, [0.0, 0.1, 0.4]), 0.75 * much, hz / 8.0);
            s.hum(t, long, "arm.on.mill.flywheel", Spot::on(self.part("wheel"), [0.0; 3]), 0.5 * much.min(1.0), hz / 8.0);
        }
        s.end(t + long);
        t + long
    }
    /// How hard whatever lies on the fan is hit just then: metres a second.
    fn hit(&self, s: &Score, t: f32) -> f32 {
        let hz = { let k = self.pace.partition_point(|p| p.0 <= t).max(1); self.pace[k - 1].1 };
        s.now(self.part("shake.b"), Dof::Y, t) * 2.0 * TAU * hz
    }
    /// The wheel is stopped: a shoe on its rim, and whoever is on it is let down gently.
    fn stops(&mut self, s: &mut Score, t: f32, long: f32) -> f32 {
        let b = self.part("brake");
        s.go(b, Dof::RZ, t, 0.16, 2.4, Ease::Hit);
        s.sound(t + 0.15, "arm.mill.squeak", Spot::on(b, [-0.5, 0.0, 0.0]), 0.6, 0.8);
        let hz = self.pace.last().map_or(6.0, |p| p.1);
        let q = self.shakes(s, t, long, hz * 0.45, 0.0);
        s.spin(self.part("wheel"), Vec3::Z, q, 0.35, 0.0);
        // (and it has not come to rest as it is made: the lead is up there somewhere, and falls to and fro until it hangs)
        s.go(b, Dof::RZ, q + 0.8, 0.4, 0.0, Ease::Soft);
        q
    }
    /// The teeth between two notes stand up one after another, as it goes past them.
    fn passes(&self, s: &mut Score, t: f32, long: f32, from: f32, to: f32) {
        let (a, b) = (from * (TEETH - 1) as f32, to * (TEETH - 1) as f32);
        if (b - a).abs() < 0.5 { return; }
        for (i, n) in TOOTH.into_iter().enumerate() {
            let u = (i as f32 - a) / (b - a);
            if !(0.0..=1.0).contains(&u) { continue; }
            let q = t + long * u;
            let high = s.dice.range(0.35, 0.8);
            s.go(self.part(n), Dof::Long, (q - 0.09).max(t - 0.05), 0.09, high, Ease::Out);
            s.go(self.part(n), Dof::Long, q, 0.16, 0.0, Ease::Soft);
        }
        s.sound(t + long * 0.4, "arm.mill.comb", Spot::At(tooth(TEETH / 2).0), 0.22, 0.7 + 0.8 * to);
    }
    /// Something has answered: its tooth stands up out of the jaw and does not come to rest, and those beside it tremble with it.
    fn answers(&self, s: &mut Score, t: f32, long: f32, note: f32) {
        let i = (note * (TEETH - 1) as f32).round() as i32;
        for (d, high) in [(0i32, 1.9f32), (-1, 0.5), (1, 0.45)] {
            let Some(n) = usize::try_from(i + d).ok().and_then(|i| TOOTH.get(i)) else { continue };
            let b = self.part(n);
            s.go(b, Dof::Long, t, 0.10, high, Ease::Out);
            let mut q = t + 0.10;
            while q < t + long - 0.12 { let v = high * s.dice.range(0.62, 1.10); s.go(b, Dof::Long, q, 0.065, v, Ease::Line); q += 0.065; }
            s.go(b, Dof::Long, q, 0.35, 0.0, Ease::Soft);
        }
        s.sound(t, "arm.mill.reed", Spot::At(tooth(i.clamp(0, TEETH as i32 - 1) as usize).0), 0.7, 0.55 + note);
    }
    /// The pen goes over the paper: so far to and fro, and less, and less.
    fn writes(&self, s: &mut Score, t: f32, much: f32) {
        let b = self.part("nib");
        let mut q = t;
        for i in 0..6 { let v = 24.0 * much * 0.66f32.powi(i) * if i % 2 == 0 { 1.0 } else { -1.0 }; s.go(b, Dof::RY, q, 0.07, v, Ease::Line); q += 0.07; }
        s.go(b, Dof::RY, q, 0.10, 0.0, Ease::Soft);
        s.sound(t, "arm.mill.pen", Spot::on(b, [0.0; 3]), 0.35 * much.min(1.2), 1.0);
    }
    /// The horn: how far down it hangs over whoever it is, without touching a hair of theirs.
    fn hangs(&self) -> f32 {
        let head = plate::HIGH + self.up + 1.70 * self.k - self.low * self.k + 0.16;
        let mut deg = -56.0f32;
        while deg < 34.0 {
            let (s, c) = deg.to_radians().sin_cos();
            let least = (0..12).map(|i| { let a = i as f32 / 12.0 * TAU; NAPE[1] + s * HORN[0] + a.cos() * HORN[1] * c }).fold(f32::MAX, f32::min);
            if least > head { break; }
            deg += 2.0;
        }
        deg.min(-10.0f32.max(deg))
    }
    /// It nods, or is raised: degrees from how it hangs by itself.
    fn nods(&self, s: &mut Score, t: f32, long: f32, deg: f32, e: Ease) -> f32 { s.go(self.part("horn"), Dof::RX, t, long, deg + 34.0, e) }

    // ---- how it has them, and lets go of them

    /// Where the ribs have to be turned to so that their cushions touch: at the post, at the elbow, at the cushion.
    fn ribs(&self, n: usize) -> ([f32; 3], f32) {
        let (x, row) = ([-1.0f32, 1.0][n % 2], n / 2);
        let there = self.j.has & if x < 0.0 { [Part::ArmL, Part::LegL][row].bit() } else { [Part::ArmR, Part::LegR][row].bit() } != 0;
        let side = if row == 0 { if there { PADS[0][1] * self.k + 0.052 } else { 0.150 * self.k } } else { PADS[1][1] * self.k.min(1.25) + 0.046 } + if row == 0 { 0.066 } else { 0.058 };
        let (dx, dz) = (x * side - x * POST[0], -POST[1]);
        let (far, turned) = (dx.hypot(dz).min(BONES * 2.0 - 0.004), (-dx).atan2(-dz));
        let a = (far / (2.0 * BONES)).clamp(-1.0, 1.0).acos();
        let first = turned - x * a;
        let high = (PADS[row][0] - if row == 0 { self.low } else { 0.0 }) * self.k;
        ([first, 2.0 * x * a, -(first + 2.0 * x * a)].map(f32::to_degrees), high.clamp(0.10, 1.26) - PADS[row][0])
    }
    /// They have come. The tines run out from under the shell and have the plate by its rim; the fan opens under them like a tail; up they go, and four ribs shut, one after another. Says when.
    fn begins(&mut self, s: &mut Score, gently: bool) -> f32 {
        let j = self.j;
        let come = self.p.comes(s, self.rig, j);
        let slow = 1.0 + 0.35 * j.cruel + if gently { 0.35 } else { 0.0 };
        // ---- on the way they are heard already: one trumpet goes to meet them, the others look round, the horn is drawn up out of the way
        let first = if s.dice.chance(0.6) { 1 } else { 3 };
        for i in 0..5 {
            let t = if i == first { 0.15 } else { s.dice.range(0.3, 1.1) };
            let to = Spot::on(self.p.plate, [0.0, (1.05 - self.low) * self.k, 0.0]);
            // (whoever is very tall would run into it)
            let q = Vec3::from(TRUMPETS[i].home) + if i == first && self.k < 1.25 { Vec3::new(0.30, -0.55, -0.12) } else { Vec3::new(0.10, -0.15, 0.10) };
            self.send(s, i, t, 0.7, q, to, Ease::Stalk);
        }
        let h = self.hangs();
        self.nods(s, 0.3, 1.2, h.max(-20.0), Ease::Soft);
        let u = s.dice.range(0.35, 0.6);
        self.says(s, come * u, "here");
        // ---- the tines
        let (horse, lift) = (self.part("horse"), self.part("lift"));
        let t = come - 0.05;
        let go = 0.62 * slow;
        s.hum(t, go, "arm.on.mill.rollers", Spot::on(horse, [0.0, 0.1, 1.0]), 0.45, 1.0);
        let e = *s.dice.pick(&[Ease::Oil, Ease::Stalk, Ease::Soft]);
        let q = s.go(horse, Dof::Z, t, go, -BACK, e);
        s.sound(q, "arm.mill.latch", Spot::on(horse, [0.0, 0.1, 0.0]), 0.6, 0.9);
        s.cue(q, What::Jolt(0.05));
        s.rides(self.rig, self.p.plate, q, 0.02, Spot::on(self.cage, [0.0, plate::HIGH, 0.0]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        let up = 0.70 * slow;
        let e = *s.dice.pick(&[Ease::Oil, Ease::Notch(5), Ease::Soft]);
        s.hum(q, up, "arm.on.mill.hoistmotor", Spot::on(lift, [0.0, 0.2, 1.0]), 0.5, 1.2);
        let high = s.go(lift, Dof::Y, q + 0.08, up, self.up, e);
        s.go(self.part("mouth"), Dof::Y, q, 0.8, self.up - LIFT, Ease::Soft);
        // ---- the fan
        for (i, n) in BLADE.into_iter().enumerate() {
            let rank = (i / 2) as f32;
            let to = [1.0f32, -1.0][i % 2] * (15.0 + 30.0 * rank);
            s.go(self.part(n), Dof::RY, q + 0.10 + 0.05 * (5.0 - rank), 0.42 + 0.075 * rank, to, Ease::Snap);
        }
        s.sound(q + 0.12, "arm.mill.petals", Spot::on(self.cage, [0.0, 0.1, 0.0]), 0.6, 1.1);
        // ---- the ribs, one after another
        let mut order = [0usize, 1, 2, 3];
        s.dice.shuffle(&mut order);
        let mut t = q + up * 0.35;
        let mut end = high;
        for n in order {
            let x = [-1.0f32, 1.0][n % 2];
            if n >= 2 && self.low > 0.0 { continue; }
            let (to, y) = self.ribs(n);
            let shut = ajar(x);
            let long = 0.42 * slow;
            let e = *s.dice.pick(&[Ease::Snap, Ease::Stalk, Ease::Oil]);
            s.go(self.part(RIBS[n][0]), Dof::Y, t, long * 0.8, y, Ease::Soft);
            for (i, b) in RIBS[n].iter().enumerate() { s.go(self.part(b), Dof::RY, t + 0.05 * i as f32, long, to[i] - shut[i], if i == 0 { e } else { Ease::Soft }); }
            let q = t + long + 0.06;
            s.sound(q, "arm.mill.felt", Spot::on(self.part(RIBS[n][2]), [0.0; 3]), 0.6, 0.9 + 0.1 * n as f32);
            end = end.max(q + 0.05);
            t += long * s.dice.range(0.35, 0.65);
        }
        s.fight(0, end - 0.4, 0.4, j.fight * 0.35);
        s.cue(end - 0.2, What::Dread(0.15 + 0.15 * j.cruel));
        // (they hold on to their own skirts, or trousers: there is nothing else)
        self.hands_at(s, end - 0.5, 0.5, 0.0);
        self.nods(s, q, 1.0 * slow, h, Ease::Stalk);
        end
    }
    /// Their hands lie flat at their sides, over the pockets; `out`: so far from them.
    fn hands_at(&self, s: &mut Score, t: f32, long: f32, out: f32) {
        for (x, w, p) in [(-1.0f32, J::WristL, Part::ArmL), (1.0, J::WristR, Part::ArmR)] {
            if self.j.has & p.bit() == 0 { continue; }
            s.pin(0, w, t, long, Spot::on(self.p.plate, [x * (0.255 + out) * self.k, (0.800 - self.low).max(0.20) * self.k, -0.015]), 1.0, Ease::Soft);
        }
    }
    /// It shuts the fan, has whatever lies on it, sets them down and lets them go. Says when they are gone.
    fn ends(&mut self, s: &mut Score, t: f32) -> f32 {
        let slow = 1.0 + 0.2 * self.j.cruel;
        let t = self.sweeps(s, t);
        // ---- the ribs open, down they come, the tines go home
        let mut end = t;
        for n in 0..4 {
            let t = t + s.dice.range(0.0, 0.25);
            for b in RIBS[n] { end = end.max(s.go(self.part(b), Dof::RY, t, 0.40, 0.0, Ease::Soft)); }
            s.go(self.part(RIBS[n][0]), Dof::Y, t + 0.2, 0.4, 0.0, Ease::Soft);
        }
        s.sound(t, "arm.mill.unlatch", Spot::on(self.cage, [0.0, 1.0, 0.6]), 0.5, 1.0);
        for (x, w) in [(-1.0f32, J::WristL), (1.0, J::WristR)] { if s.pinned(0, w).is_some() { s.pin(0, w, t + 0.3, 0.6, Spot::on(self.p.plate, [x * 0.24 * self.k, (0.70 - self.low).max(0.15) * self.k, 0.0]), 0.0, Ease::Soft); } }
        let h = self.hangs();
        self.nods(s, t, 0.9, h.max(-14.0), Ease::Soft);
        let e = *s.dice.pick(&[Ease::Oil, Ease::Soft, Ease::Out]);
        s.hum(t + 0.2, 0.6 * slow, "arm.on.mill.hoistmotor", Spot::on(self.part("lift"), [0.0, 0.2, 1.0]), 0.4, 0.95);
        let down = s.go(self.part("lift"), Dof::Y, t + 0.2, 0.6 * slow, 0.0, e);
        s.returns(self.rig, self.p.plate, down + 0.02, 0.02, Ease::Line, [0.0; 3]);
        s.go(self.part("horse"), Dof::Z, down.max(end - 0.25) + 0.06, 0.6, 0.0, Ease::Oil);
        s.go(self.part("mouth"), Dof::Y, down, 0.6, 0.0, Ease::Soft);
        s.fight(0, down, 0.5, self.j.fight * 0.5);
        let gone = down.max(end - 0.25) + 0.30;
        // (they are heard for as long as there is anything of them to be heard)
        for i in 0..5 {
            let at = Vec3::from(TRUMPETS[i].home);
            self.t[i].t = self.t[i].t.max(t + 0.1 * i as f32);
            if i == 0 || i == 2 { let h = Hand { ..self.t[i] }; s.point(&h, Way::To(Spot::limb(J::Chest, [0.0; 3])), 0.5); let q = at + Vec3::new(-0.10, -0.30, -0.05); s.to(&mut self.t[i], Spot::At(q), 0.9, Ease::Soft); self.t[i].t = self.t[i].t.max(gone + 2.0); }
            s.home(&mut self.t[i], 1.1);
        }
        self.tap.t = self.tap.t.max(t);
        s.home(&mut self.tap, 0.8);
        let end = self.p.goes(s, self.rig, self.j, gone);
        self.nods(s, end - 1.6, 1.4, -34.0, Ease::Soft);
        s.end(end);
        end
    }
    /// The blades come together behind them, from both sides, and push everything before them; there a mouth takes it in, one after another, and what is too large goes on the barrow. All that
    /// lies on the fan has been dancing until then. Says when the last of it is off the fan.
    fn sweeps(&mut self, s: &mut Score, t: f32) -> f32 {
        self.dances(s, t);
        let long = if self.fell.is_empty() { 0.50 } else { 1.05 };
        for (i, n) in BLADE.into_iter().enumerate() {
            let open = 15.0 + 30.0 * (i / 2) as f32;
            s.go(self.part(n), Dof::RY, t + long * (1.0 - open / 165.0), long * open / 165.0, 0.0, Ease::Line);
        }
        s.sound(t, "arm.mill.brush", Spot::on(self.cage, [0.0, 0.1, 0.0]), 0.5, 1.0);
        s.hum(t, long, "arm.on.mill.brush", Spot::on(self.cage, [0.0, 0.1, 0.0]), 0.5, 1.0);
        let mut order: Vec<usize> = (0..self.fell.len()).collect();
        order.sort_by(|a, b| { let f = |i: usize| (turned(self.fell[i].deg)).abs(); f(*a).total_cmp(&f(*b)) });
        let (mut small, mut large) = (vec![], vec![]);
        for n in order {
            let f = self.fell[n];
            let from = turned(f.deg);
            let side = from.signum();
            // (as far round as a blade lies over the next, no further)
            let stop = side * s.dice.range(3.0, 9.0);
            let t0 = t + long * (1.0 - from.abs() / 165.0).clamp(0.0, 1.0);
            let steps = ((from.abs() - 6.0) / 24.0).ceil().max(1.0);
            let one = (t + long - t0) / steps;
            for q in 0..steps as i32 {
                let u = (q + 1) as f32 / steps;
                let r = f.r + (0.80 - f.r) * u;
                let yaw = Quat::from_rotation_y((from * (1.0 - u) + stop * u).to_radians());
                s.lay(f.b.i, t0 + one * q as f32, one, self.on_fan(from + (stop - from) * u, r, f.b.half + 0.002), yaw * f.b.lies, Ease::Line, [0.0; 3]);
            }
            if f.b.big { large.push(f.b) } else { small.push(f.b) }
        }
        let end = t + long + 0.05;
        let mouth = self.part("mouth");
        // ---- what goes through a throat
        let mut q = end;
        let every = (0.42 - 0.02 * small.len() as f32).max(0.27);
        if !small.is_empty() { s.go(mouth, Dof::Z, end - 0.3, 0.3, -0.05, Ease::Snap); }
        for b in &small {
            s.lay(b.i, q, 0.15, Spot::on(mouth, [0.0, -0.01, -0.02]), b.lies, Ease::In, [0.0, 0.05, 0.0]);
            s.lay(b.i, q + 0.15, 0.10, Spot::on(mouth, [0.0, 0.0, 0.10]), b.lies, Ease::Line, [0.0; 3]);
            s.size(b.i, q + 0.17, 0.07, GONE, Ease::Line);
            s.go(mouth, Dof::Size, q + 0.05, 0.10, 0.16, Ease::Out);
            s.go(mouth, Dof::Size, q + 0.15, 0.10, -0.06, Ease::Out);
            s.go(mouth, Dof::Size, q + 0.25, 0.08, 0.0, Ease::Soft);
            s.sound(q + 0.20, "arm.mill.swallow", Spot::on(mouth, [0.0; 3]), 0.6, s.dice.clone().range(1.0, 1.4));
            let out = throat::swells(s, self.part("gulp.0"), GULPS, q + 0.25, 0.75, 0.42, false) - 0.08;
            s.lay(b.i, q + 0.25, out - q - 0.25, Spot::at([SPOUT[0], SPOUT[1], SPOUT[2] + 0.06]), b.lies, Ease::Line, [0.0; 3]);
            self.on_the_belt(s, b, out, Vec3::new(SPOUT[0] - s.dice.clone().range(-0.02, 0.10), 0.0, BELT[1] + s.dice.clone().range(-0.08, 0.05)));
            q += every;
        }
        if !small.is_empty() { s.go(mouth, Dof::Z, q, 0.3, 0.0, Ease::Soft); }
        // ---- and what does not
        let free = self.carts(s, end, &large);
        q.max(free)
    }
    /// Out of the spout with it, on to the belt; and there it is nobody's business in this room any more.
    fn on_the_belt(&self, s: &mut Score, b: &Bit, t: f32, at: Vec3) {
        s.size(b.i, t, 0.05, 1.0, Ease::Line);
        let turn = Quat::from_rotation_y(s.dice.range(-1.2, 1.2)) * b.lies;
        let q = s.lay(b.i, t + 0.02, 0.24, Spot::At(Vec3::new(at.x, BELT[0] + b.half, at.z)), turn, Ease::Line, [0.0, 0.07, 0.0]);
        let (n, loud, high) = lands(b.sort);
        s.sound(q, n, Spot::At(at.with_y(BELT[0])), loud * 0.6, high);
        s.deed(q, Deed::Out(b.i, 1));
        s.size(b.i, q + 0.03, 0.03, GONE, Ease::Line);
    }
    /// The barrow: three at a time, under the snail, up to the belt, and over. Says when the last of it is off the fan.
    fn carts(&self, s: &mut Score, t: f32, all: &[Bit]) -> f32 {
        let b = self.part("barrow");
        let mut t = t;
        let mut free = t;
        for lot in all.chunks(3) {
            let mut high = 0.0;
            let mut q = t;
            for g in lot {
                // (long ones lie across it)
                let turn = Quat::from_rotation_y(if long_side(self.j, g) { FRAC_PI_2 } else { 0.0 }) * g.lies;
                q = s.lay(g.i, q, 0.34, Spot::on(b, [0.0, -0.018 + high + g.half, 0.02]), turn, Ease::In, [0.0, 0.10, 0.0]);
                s.sound(q, "arm.mill.set", Spot::on(b, [0.0; 3]), 0.6, 0.9);
                s.go(b, Dof::Y, q, 0.06, -0.018, Ease::Out);
                s.go(b, Dof::Y, q + 0.06, 0.12, 0.0, Ease::Soft);
                high += g.half * 2.0;
                q += 0.05;
            }
            free = q;
            s.hum(q, 0.7, "arm.on.mill.rollers", Spot::on(b, [0.0; 3]), 0.4, 1.1);
            let q = s.go(b, Dof::Z, q + 0.1, 0.62, 0.62, Ease::Oil);
            s.hum(q, 0.8, "arm.on.mill.hoistmotor", Spot::on(b, [0.0; 3]), 0.45, 1.3);
            let q = s.go(b, Dof::Y, q, 0.75, BELT[0] - BARROW[1] + 0.07, Ease::Soft);
            let q = s.go(b, Dof::RX, q, 0.28, 34.0, Ease::Hit);
            for (n, g) in lot.iter().enumerate() {
                let turn = Quat::from_rotation_y(if long_side(self.j, g) { FRAC_PI_2 } else { 0.0 }) * g.lies;
                let at = Vec3::new(BARROW[0] - 0.10 * n as f32, BELT[0] + g.half, BELT[1]);
                let e = s.lay(g.i, q - 0.06 + 0.16 * n as f32, 0.30, Spot::At(at), turn, Ease::In, [0.0, 0.05, 0.0]);
                let (n, loud, high) = lands(g.sort);
                s.sound(e, n, Spot::At(at), loud * 0.8, high);
                s.deed(e, Deed::Out(g.i, 1));
                s.size(g.i, e + 0.03, 0.03, GONE, Ease::Line);
            }
            let q = q + 0.16 * lot.len() as f32 + 0.15;
            s.go(b, Dof::RX, q, 0.3, 0.0, Ease::Soft);
            let e = s.go(b, Dof::Y, q + 0.1, 0.5, 0.0, Ease::Soft);
            t = s.go(b, Dof::Z, e - 0.1, 0.5, 0.0, Ease::Oil);
        }
        free
    }

    // ---- what falls

    /// Something about them answers. It is heard, and then it is seen: it works its way out over the edge of wherever they had it, and they lay a hand on it, and it falls all the same. `from` it
    /// begins to be seen, at `t` it goes. Says when it lies on the fan: from then on it is not theirs.
    fn lets_go(&mut self, s: &mut Score, b: &Bit, from: f32, t: f32) -> f32 {
        let on = |p: Vec3| Spot::On(self.p.plate, p * self.k);
        // (a head is somebody: it is not thrown about, comes down slowly, and stands, with its back to whoever had it)
        let head = b.sort == sort::SOMEBODY;
        let calm = if head { 0.12 } else { 1.0 };
        s.size(b.i, from, 0.05, 1.0, Ease::Line);
        let mut q = from;
        while q + 0.09 < t {
            let u = (q - from) / (t - from).max(0.1);
            let o = b.out * (0.012 + 0.055 * u * s.dice.f()) + Vec3::Y * s.dice.range(-0.004, 0.022);
            let turn = Quat::from_rotation_z(s.dice.range(-0.35, 0.35) * calm) * b.lies;
            s.lay(b.i, q, 0.075, on(b.at + o / self.k), turn, Ease::Line, [0.0; 3]);
            q += 0.08;
        }
        // (they have felt it, and hold it fast)
        let (x, w) = if b.at.x < 0.0 { (-1.0f32, J::WristL) } else { (1.0, J::WristR) };
        let arm = self.j.has & Part::of(w).bit() != 0;
        if arm && self.j.awake && b.at.y > 0.5 && t - from > 0.45 {
            let p = b.at * self.k + b.out * 0.075 + Vec3::Y * 0.05;
            s.pin(0, w, from + 0.12, 0.20, Spot::On(self.p.plate, p.min(Vec3::new(9.0, 1.30 * self.k, 9.0))), 1.0, Ease::Snap);
            s.fist(0, (x > 0.0) as usize, from + 0.25, 0.12, Some(0.7));
            s.fist(0, (x > 0.0) as usize, t + 0.05, 0.15, None);
            s.pin(0, w, t + 0.02, 0.35, Spot::on(self.p.plate, [x * 0.33 * self.k, (0.80 - self.low).max(0.2) * self.k, -0.06]), 1.0, Ease::Out);
        }
        // ---- out, and down
        let side = b.out.x.atan2(b.out.z).to_degrees();
        let deg = { let d = side + s.dice.range(-26.0, 26.0); let d = d.abs().clamp(66.0, 176.0); if side < 0.0 { -d } else { d } };
        let r = s.dice.range(0.68, 0.88 - (b.wide * 0.6).min(0.10));
        let over = b.at * self.k + b.out * (0.14 + b.wide * 0.7);
        let tips = Quat::from_rotation_x(s.dice.range(-0.8, 0.8) * calm) * b.lies;
        let q = s.lay(b.i, t, 0.10, Spot::On(self.p.plate, over), tips, Ease::Line, [0.0, 0.03, 0.0]);
        let fall = (2.0 * (over.y + plate::HIGH - FLOOR - b.half).max(0.05) / 9.81).sqrt() * if b.sort == sort::PAPER || head { 2.4 } else { 1.0 };
        let turn = if head { outward(deg) } else { Quat::from_rotation_y(s.dice.range(-3.0, 3.0)) * b.lies };
        let arc = if b.sort == sort::PAPER { [s.dice.range(-0.14, 0.14), 0.06, s.dice.range(-0.10, 0.10)] } else { [0.0, 0.0, 0.0] };
        let e = s.lay(b.i, q, fall, self.on_fan(deg, r, b.half), turn, if b.sort == sort::PAPER || head { Ease::Soft } else { Ease::Drop }, arc);
        let (n, loud, high) = lands(b.sort);
        s.sound(e, n, self.on_fan(deg, r, 0.0), loud, high);
        s.deed(e, Deed::Take(b.i));
        s.cue(e, What::Dread(0.10 + 0.06 * (b.sort == sort::PAPER) as u8 as f32));
        if b.big { s.cue(e, What::Jolt(0.10)); }
        if self.j.awake { s.sees(0, q, Some(Spot::thing(b.i))); s.sees(0, e + s.dice.clone().range(0.35, 0.8), None); }
        self.writes(s, e, 0.6 + 0.6 * (1.0 - b.note));
        self.fell.push(Fell { b: *b, t: e, deg, r });
        e
    }
    /// Everything that has fallen dances, as long as it is shaken: to and fro before them, over and over, each as high as it is light. The great ones only shift.
    fn dances(&mut self, s: &mut Score, until: f32) {
        for n in 0..self.fell.len() {
            let mut f = self.fell[n];
            let mut d = s.dice.fork("dance").fork(TOOTH[n % TEETH]);
            let mut way = d.sign();
            let mut t = f.t;
            // (it jumps once where it fell, whether there is any shaking or not)
            let mut first = 0.30f32;
            while t < until - 0.16 {
                let v = self.hit(s, t).max(first);
                first *= 0.45;
                if v < 0.09 { t += 0.12; continue; }
                let light = if f.b.big { 0.10 } else { (0.30 + 0.70 * f.b.note).min(1.0) };
                let h = (d.range(0.012, 0.105) * light * (v / 0.36).min(1.5)).max(0.004);
                let long = (2.0 * (2.0 * h / 9.81).sqrt()).max(0.055);
                if t + long > until { break; }
                let far = if f.deg < 0.0 { f.deg + 360.0 } else { f.deg };
                if far < 72.0 && way < 0.0 || far > 288.0 && way > 0.0 || d.chance(0.05) { way = -way; }
                let to = far + way * d.range(10.0, 95.0) * long * (v / 0.36).min(1.4);
                f.deg = turned(to);
                f.r = (f.r + d.range(-0.03, 0.03)).clamp(0.66 + (f.b.wide * 0.3).min(0.08), 0.90 - (f.b.wide * 0.5).min(0.12));
                let over = !f.b.big && f.b.sort != sort::PAPER && d.chance(0.30);
                let turn = Quat::from_rotation_y(d.range(-3.0, 3.0)) * if over { Quat::from_rotation_x(PI) } else { Quat::IDENTITY } * f.b.lies;
                let turn = if f.b.sort == sort::SOMEBODY { outward(f.deg) } else { turn };
                s.lay(f.b.i, t, long, self.on_fan(f.deg, f.r, f.b.half + 0.002), turn, Ease::Line, [0.0, h, 0.0]);
                if d.chance(0.30) { let (n, loud, high) = lands(f.b.sort); s.sound(t + long, n, self.on_fan(f.deg, f.r, 0.0), loud * 0.22, high * d.range(0.95, 1.12)); }
                t += long;
            }
            self.fell[n] = f;
        }
    }
    /// Their teeth, as long as they are shaken; and they screw up their eyes.
    fn chatters(&self, s: &mut Score, from: f32, until: f32) {
        if !self.j.awake { return; }
        let mut t = from;
        while t < until - 0.1 {
            let v = (self.hit(s, t) / 0.36).min(1.3);
            if v < 0.25 { s.lips(0, t, 0.05, Some(0.0)); t += 0.3; continue; }
            s.lips(0, t, 0.045, Some(0.50 * v));
            s.lips(0, t + 0.055, 0.045, Some(0.05));
            t += 0.11 + 0.05 * s.dice.f();
        }
        s.lips(0, until, 0.2, None);
        let mut t = from + 0.2;
        while t < until - 0.6 {
            let o = s.dice.range(0.35, 0.7);
            for e in 0..2 { s.lid(0, e, t, 0.12, Some(o)); }
            t += s.dice.range(0.5, 1.3);
            for e in 0..2 { s.lid(0, e, t, 0.10, Some(1.05)); }
            t += s.dice.range(0.3, 0.7);
        }
        for e in 0..2 { s.lid(0, e, until, 0.3, None); }
    }
    /// It is quite still, and so is everything else; and they are gone over once more, very slowly. Says when it has heard enough.
    fn hears(&mut self, s: &mut Score, t: f32, long: f32) -> f32 {
        let slow = long / 1.6;
        s.go(self.part("skin"), Dof::Size, t, 0.5, 0.12, Ease::Soft);
        s.lamp(light(self.rig, "horn"), t, 0.4, 1.7);
        // the places where one has things, one after another; no two of them at the same
        let v = [Vec3::new(-0.215, 0.87, 0.0), Vec3::new(0.215, 0.87, 0.0), Vec3::new(-0.232, 0.725, -0.02), Vec3::new(0.115, 0.17, 0.03), Vec3::new(0.05, 1.24, 0.12), Vec3::new(0.232, 0.725, -0.02), Vec3::new(-0.115, 0.17, 0.03)];
        for i in 0..5 {
            let left = i == 0 || i == 2;
            let own: Vec<Vec3> = if i == 4 { vec![v[4]] } else { v.iter().copied().filter(|p| (p.x < 0.0) == left && (p.y > 0.8) == (i < 2)).collect() };
            let Some(c) = own.get(s.dice.below(own.len())).copied() else { continue };
            let c = self.high(c.into());
            let o = if i == 4 { Vec3::new(0.05, 0.12, 0.24) } else { Vec3::new(if left { -0.24 } else { 0.24 }, 0.02, -0.03) };
            let late = s.dice.range(0.0, 0.3) * slow;
            self.send(s, i, t + late, 0.55 * slow, c + o, Spot::At(c), Ease::Stalk);
            if i % 2 == 0 { s.sound(t + late, "arm.mill.ear", Spot::At(c + o), 0.35, 1.1 - 0.06 * i as f32); }
            let h = self.t[i];
            let r = s.dice.range(-20.0, 20.0);
            s.roll(&h, r, 0.4, Ease::Soft);
        }
        s.sound(t + 0.2, "arm.mill.hush", Spot::on(self.part("horn"), [0.0, 0.0, -0.9]), 0.4, 1.0);
        s.go(self.part("skin"), Dof::Size, t + long - 0.2, 0.4, 0.0, Ease::Soft);
        s.lamp(light(self.rig, "horn"), t + long, 0.4, 1.0);
        s.end(t + long);
        t + long
    }
    /// What falls in the quiet is heard for longer than all the rest of it together, if it is of metal: it goes round on its edge until it lies.
    fn rings_out(&self, s: &mut Score, b: &Bit, t: f32) { if matches!(b.sort, sort::MONEY | sort::TRINKET) { s.sound(t + 0.02, "arm.mill.lastone", Spot::thing(b.i), 0.85, 0.9 + 0.25 * b.note); } }
    /// It goes to a note, and past it, and back, and has it: each time by less.
    fn seeks(&mut self, s: &mut Score, t: f32, note: f32, much: f32, goes: usize) -> f32 {
        let mut from = ((self.pace.last().map_or(6.0, |p| p.1) - 4.2) / 8.0).clamp(0.0, 1.0);
        let mut t = t;
        let mut past = 0.22 * if from <= note { 1.0 } else { -1.0 };
        for _ in 0..goes {
            let to = (note + past * s.dice.range(0.6, 1.2)).clamp(0.0, 1.0);
            let long = 0.22 + 0.9 * (to - from).abs();
            self.passes(s, t, long, from, to);
            t = self.shakes(s, t, long, hertz(to), much);
            from = to;
            past *= -0.45;
        }
        let long = 0.16 + 0.6 * (note - from).abs();
        self.passes(s, t, long, from, note);
        self.shakes(s, t, long, hertz(note), much)
    }
}
/// Which of its lamps is on that part.
fn light(rig: &Rig, part: &str) -> usize { let b = rig.bone(part); rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0) }
/// Degrees, -180 .. 180.
/// Upright on the fan at such a place of it, and looking away from the middle.
fn outward(deg: f32) -> Quat { Quat::from_rotation_y((deg + 180.0).to_radians()) }
fn turned(deg: f32) -> f32 { (deg + 180.0).rem_euclid(360.0) - 180.0 }
/// Does it reach further forward and back than from left to right, as it lies?
fn long_side(j: &Job, b: &Bit) -> bool {
    let q = b.lies * Vec3::from(j.things[b.i as usize].size);
    q.z.abs() > q.x.abs()
}
/// What is heard as such a thing falls on iron: what, how loud, how high.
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

// ------------------------------------------------------------------------------------------------ what can be asked of it

impl Ear<'_> {
    /// Until it is quiet. It goes up through the notes; where something answers it stays; and when nothing answers any more it stops, and holds its breath, and theirs; and then the last thing
    /// falls, by itself.
    fn quiet(&mut self, s: &mut Score) {
        let t = self.begins(s, false);
        self.says(s, t - 0.6, "held");
        let long = if self.bits.is_empty() { 0.8 } else { s.dice.range(1.3, 1.9) + 0.6 * self.j.cruel };
        let t = self.hears(s, t, long);
        if self.bits.is_empty() { return self.nothing(s, t); }
        // ---- in which order: from below, from above, or as the note takes it
        let mut order = self.bits.clone();
        order.sort_by(|a, b| a.note.total_cmp(&b.note));
        match s.dice.below(3) { 0 => {} 1 => order.reverse(), _ => s.dice.shuffle(&mut order) }
        // (the last one is a small one, and it is not heard until everything is quiet)
        let last = (order.len() > 1).then(|| order.iter().enumerate().filter(|(_, b)| !b.big).max_by(|a, b| a.1.note.total_cmp(&b.1.note)).map(|(i, _)| i)).flatten().map(|i| order.remove(i));
        self.all_wait(s, t, 0.5, Spot::on(self.p.plate, [0.0, 0.9 * self.k, 0.0]));
        let start = t;
        let mut t = self.shakes(s, t, 0.5, 3.4, 0.7);
        self.says(s, t + 0.5, "shaken");
        for (n, b) in order.iter().enumerate() {
            let goes = if n == 0 { 2 } else { s.dice.int(0, 1) as usize };
            t = self.seeks(s, t, b.note, 1.0, goes);
            // ---- that is it. It stays there, and so does everybody
            let stay = (s.dice.range(0.65, 1.05) - 0.035 * order.len() as f32).max(0.45);
            self.all_to(s, t - 0.05, b);
            self.answers(s, t, stay + 0.2, b.note);
            s.sound(t + stay - 0.72, "arm.mill.pocket", Spot::On(self.p.plate, b.at * self.k), 0.55, 0.8 + 0.5 * b.note);
            self.shakes(s, t, 0.25, hertz(b.note), 1.35);
            self.stays(s, t + 0.25, stay - 0.1);
            let e = self.lets_go(s, b, t + 0.02, t + stay);
            if n % 3 == 1 || order.len() == 1 { self.says(s, e + 0.1, "falls"); }
            if n == 2 { s.say(e + 0.6, Voice::Watcher, "watches"); }
            t = t + stay + 0.15;
            if n + 1 < order.len() { self.all_wait(s, t, 0.35, Spot::on(self.p.plate, [0.0, 0.7 * self.k, 0.0])); }
        }
        // ---- once up to the top of everything, and there is nothing any more
        let q = self.shakes(s, t, 0.55, 12.6, 0.9);
        self.passes(s, t, 0.55, 0.3, 1.0);
        let q = self.stays(s, q, 0.25);
        let q = self.stops(s, q, 0.45);
        self.chatters(s, start + 0.4, q);
        s.fight(0, q, 0.4, self.j.fight * 0.2);
        // ---- quiet
        let long = s.dice.range(1.5, 2.3) + 0.8 * self.j.cruel;
        let q = self.hears(s, q + 0.1, long);
        let mut q = q;
        if let Some(b) = last {
            q = self.lets_go(s, &b, q - 0.05, q + 0.12);
            self.rings_out(s, &b, q);
            self.all_down(s, q + 0.06, &b);
            self.says(s, q + 0.7, "last");
            if order.len() < 3 { s.say(q + 1.9, Voice::Watcher, "watches"); }
            q += 1.0 + 0.6 * self.j.cruel;
        }
        self.nods(s, q - 0.4, 0.5, self.hangs() + 5.0, Ease::Soft);
        let end = self.ends(s, q);
        self.says(s, end - 2.4, "gone");
    }
    /// All of them have jerked round to something that lies on the fan.
    fn all_down(&mut self, s: &mut Score, t: f32, b: &Bit) {
        for i in 0..5 {
            let q = self.post(i);
            let late = s.dice.range(0.0, 0.10);
            self.send(s, i, t + late, 0.14, q + Vec3::new(-q.x * 0.10, -0.10, 0.0), Spot::thing(b.i), Ease::Snap);
        }
        s.sound(t, "arm.mill.eye", Spot::on(self.cage, [0.0, 0.3, 0.0]), 0.3, 1.2);
    }
    /// It has heard nothing. That happens; and it does not believe it.
    fn nothing(&mut self, s: &mut Score, t: f32) {
        let start = t;
        let t = self.shakes(s, t, 0.35, 4.0, 0.8);
        self.says(s, t, "nothing");
        let long = 0.9 + 0.7 * self.j.cruel;
        self.passes(s, t, long, 0.0, 1.0);
        let t = self.shakes(s, t, long, hertz(1.0), 1.1);
        let t = self.stops(s, t, 0.4);
        self.chatters(s, start + 0.2, t);
        // ---- the trumpets look at one another; and then the small hammer is asked for
        let look = [(0usize, 1usize), (1, 0), (2, 3), (3, 2)];
        for (a, b) in look { let q = self.post(a); let to = self.post(b); self.send(s, a, t + 0.05 * a as f32, 0.28, q + Vec3::Y * 0.10, Spot::At(to), Ease::Snap); }
        let v = [Vec3::new(0.12, 1.12, 0.11), Vec3::new(0.10, 0.98, 0.11), Vec3::new(0.05, 1.08, 0.11)];
        let n = if self.j.cruel > 0.6 { 3 } else { 1 + s.dice.below(2) };
        let q = self.knocks(s, t - 0.15, &v[..n]);
        self.writes(s, q, 0.15);
        let long = 0.4 + self.j.cruel;
        let q = self.hears(s, q - 0.1, long);
        // (it draws a long breath, all of it, and gives them up)
        let h = self.hangs();
        self.nods(s, q, 0.5, h + 12.0, Ease::Soft);
        s.sound(q, "arm.mill.breath", Spot::on(self.part("horn"), [0.0, 0.0, -0.8]), 0.7, 0.8);
        for i in 0..5 { let p = self.post(i); self.send(s, i, q + 0.1 * i as f32, 0.7, p + Vec3::new(p.x * 0.10, -0.18, 0.0), Spot::At(p + Vec3::new(p.x * 0.2, -2.0, -0.3)), Ease::Soft); }
        let end = self.ends(s, q + 0.35);
        self.says(s, end - 2.4, "gone");
    }
    /// The small hammer knocks at them: on the shoulder blade, on the back of the arm; never harder than one knocks at a door. The trumpets come and hear what it says. Places as on whoever is
    /// 1.65 m tall.
    fn knocks(&mut self, s: &mut Score, t: f32, at: &[Vec3]) -> f32 {
        self.tap.t = self.tap.t.max(t);
        let mut h = self.tap;
        for (n, p) in at.iter().enumerate() {
            let c = self.high((*p).into());
            // (it comes from behind, and strikes with its front: so it points down beside the place and swings to it)
            let way = Way::dir([-0.25, -0.86, -0.20]);
            s.point(&h, way, 0.3);
            s.to(&mut h, Spot::At(c + Vec3::new(0.03, 0.02, 0.17)), if n == 0 { 0.75 } else { 0.30 }, Ease::Soft);
            for q in 0..s.dice.int(1, 2) {
                s.to(&mut h, Spot::At(c + Vec3::new(0.01, 0.0, 0.055)), 0.09, Ease::Hit);
                s.sound(h.t, "arm.mill.knock", Spot::At(c), 0.35, 0.9 + 0.15 * n as f32 + 0.05 * q as f32);
                s.to(&mut h, Spot::At(c + Vec3::new(0.03, 0.03, 0.14)), 0.16, Ease::Out);
            }
            let i = if n % 2 == 0 { 4 } else { 1 };
            self.send(s, i, h.t - 0.3, 0.25, c + Vec3::new(if i == 4 { 0.10 } else { 0.30 }, 0.14, 0.26), Spot::At(c), Ease::Snap);
            s.wait(&mut h, 0.25 + 0.3 * self.j.cruel);
        }
        let end = h.t;
        s.home(&mut h, 0.7);
        self.tap = h;
        end
    }

    /// Softly. So low that it is no sound: the floor of the hall goes up and down with it, and they are rocked, and the horn hums something. One thing after another lets go, in its own time.
    fn softly(&mut self, s: &mut Score) {
        let t = self.begins(s, true);
        self.says(s, t - 0.8, "held");
        let start = t;
        self.all_wait(s, t - 0.3, 0.9, Spot::on(self.p.plate, [0.0, 1.0 * self.k, 0.0]));
        self.shakes(s, t, 1.6, 2.6, 0.85);
        let mut order = self.bits.clone();
        s.dice.shuffle(&mut order);
        order.sort_by_key(|b| !b.big as u8);
        let each = (2.5 - 0.15 * order.len() as f32).max(1.25) * (0.9 + 0.35 * self.j.cruel);
        let n = if order.is_empty() { 0.6 } else { order.len().max(2) as f32 };
        let all = 1.8 + each * n + 0.8;
        // ---- they are rocked: the plate to and fro, the horn over it the other way, and the trumpets keep time with it like people who listen to somebody sing
        let (mut q, mut side) = (t + 0.5, s.dice.sign());
        while q < t + all - 1.0 {
            let one = s.dice.range(1.05, 1.2);
            s.go(self.p.plate, Dof::RY, q, one, side * 7.0, Ease::Soft);
            s.go(self.part("horn"), Dof::RZ, q + 0.15, one, -side * 5.0, Ease::Soft);
            for i in 0..5 { let p = self.post(i); self.send(s, i, q, one, p + Vec3::new(-side * 0.07, 0.03 * (i % 2) as f32, 0.0), Spot::on(self.p.plate, [0.0, 0.95 * self.k, 0.0]), Ease::Soft); }
            side = -side;
            q += one;
        }
        s.go(self.p.plate, Dof::RY, q, 0.9, 0.0, Ease::Soft);
        s.go(self.part("horn"), Dof::RZ, q, 0.9, 0.0, Ease::Soft);
        s.sound(t + 0.8, "arm.mill.lullaby", Spot::on(self.part("horn"), [0.0, 0.0, -0.8]), 0.6, 0.72);
        s.hum(t + 0.8, all - 1.2, "arm.on.mill.hums", Spot::on(self.part("horn"), [0.0, 0.0, -0.8]), 0.35, 0.6);
        self.says(s, t + 1.4, if order.is_empty() { "nothing" } else { "soft" });
        let mut t = self.stays(s, t + 1.6, 0.3);
        for (n, b) in order.iter().enumerate() {
            // (one hears it first, long before)
            let hz = 2.5 + 0.5 * s.dice.f();
            let much = s.dice.range(0.95, 1.20);
            self.shakes(s, t, each * 0.45, hz, much);
            self.stays(s, t + each * 0.45, each * 0.55);
            let i = (b.note * 5.0) as usize;
            self.answers(s, t + each * 0.25, each * 0.55, i as f32 / (TEETH - 1) as f32);
            let e = self.lets_go(s, b, t + each * 0.30, t + each * 0.82);
            if n % 3 == 0 { self.says(s, e + 0.25, "falls"); }
            t += each;
        }
        if order.is_empty() { t = self.stays(s, t, each * 0.6); self.writes(s, t - 1.0, 0.12); }
        // ---- and it dies away, as a cradle does that nobody pushes any more
        let q = self.shakes(s, t, if order.is_empty() { 0.8 } else { 1.4 }, 2.2, 0.0);
        s.spin(self.part("wheel"), Vec3::Z, q, 0.6, 0.0);
        self.chatters(s, start + 1.0, q);
        s.sound(q - 0.4, "arm.mill.hush", Spot::on(self.part("horn"), [0.0, 0.0, -0.8]), 0.5, 0.9);
        self.says(s, q + 0.1, "quiet");
        let end = self.ends(s, q + 0.5 + 0.5 * self.j.cruel);
        self.says(s, end - 2.2, "gone");
    }

    /// In one blow. The weight goes up, tooth by tooth; the trumpets look away and shut themselves against their own necks; and then nothing, a little too long; and then.
    fn blow(&mut self, s: &mut Score) {
        let t = self.begins(s, false);
        self.says(s, t - 0.7, "held");
        let (bob, crank, lever) = (self.part("bob"), self.part("crank"), self.part("lever"));
        let on = Spot::on(bob, [0.0; 3]);
        // ---- first it is let down on what it is going to fall on, as one lays an axe on a log
        s.go(bob, Dof::Y, 0.8, 1.2, 0.50 - BOB, Ease::Soft);
        let pulls = s.dice.int(3, 5);
        let mut t = t - 0.5;
        let top = 1.55;
        for i in 0..pulls {
            let to = 0.50 - BOB + (top + BOB - 0.50) * (i + 1) as f32 / pulls as f32;
            let one = s.dice.range(0.26, 0.40);
            s.go(crank, Dof::RX, t, one, 360.0 * (i + 1) as f32 * 0.8, Ease::Notch(4));
            s.go(bob, Dof::Y, t, one, to, Ease::Notch(4));
            for q in 0..4 { s.sound(t + one * (q as f32 + 0.4) / 4.0, "arm.mill.pawl", Spot::on(crank, [0.0; 3]), 0.5, 1.0 + 0.03 * (i * 4 + q) as f32); }
            t += one + s.dice.range(0.06, 0.20);
        }
        // ---- the trumpets do not want to hear it
        for i in 0..5 {
            let q = Vec3::from(TRUMPETS[i].home) + Vec3::new(TRUMPETS[i].home[0] * 0.10, 0.10, 0.16);
            let away = Vec3::from(TRUMPETS[i].home) + Vec3::new(TRUMPETS[i].home[0] * 3.0, 0.6, 0.9);
            self.send(s, i, t - 0.9 + 0.12 * i as f32, 0.55, q, Spot::At(away), Ease::Snap);
        }
        let h = self.hangs();
        self.nods(s, t - 0.5, 0.5, h + 26.0, Ease::Snap);
        self.says(s, t - 0.3, "wound");
        s.sees(0, t - 0.8, Some(on));
        let wait = s.dice.range(0.9, 1.5) + 1.2 * self.j.cruel;
        s.cue(t + wait * 0.5, What::Dread(0.35));
        // (it turns a little on its chain, and shows its face)
        s.go(bob, Dof::RY, t, wait * 0.9, s.dice.clone().range(-70.0, 70.0), Ease::Soft);
        s.fight(0, t + 0.2, 0.3, self.j.fight * 0.7);
        let t = t + wait;
        // ---- and then
        s.sound(t - 0.05, "arm.mill.let", on, 0.7, 1.0);
        let high = top + BOB - 0.50;
        let fall = (2.0 * high / 9.81).sqrt();
        s.spin(crank, Vec3::X, t, 0.08, -4.0);
        s.spin(crank, Vec3::X, t + fall, 0.5, 0.0);
        let hit = s.go(bob, Dof::Y, t, fall, 0.50 - BOB, Ease::Drop);
        s.go(bob, Dof::Y, hit, 0.12, 0.62 - BOB, Ease::Out);
        s.go(bob, Dof::Y, hit + 0.12, 0.12, 0.50 - BOB, Ease::In);
        s.go(lever, Dof::RZ, hit, 0.035, -9.5, Ease::Out);
        s.go(lever, Dof::RZ, hit + 0.035, 0.28, 2.0, Ease::Soft);
        s.go(lever, Dof::RZ, hit + 0.32, 0.2, 0.0, Ease::Soft);
        s.sound(hit, "arm.mill.jolted", on, 1.0, 1.0);
        s.sound(hit + 0.01, "arm.mill.anvil", on, 0.5, 0.7);
        s.cue(hit, What::Jolt(0.8));
        s.cue(hit, What::Dread(0.6));
        s.cue(hit, What::Hurt(0.08));
        s.fx(hit, 0.5, Fx::Dust, Spot::At(Vec3::new(TOWER[0], 0.25, TOWER[2])), [0.0, 1.0, -0.4], 1.6);
        s.fx(hit + 0.04, 0.6, Fx::Dust, Spot::on(self.cage, [0.0, 0.12, -0.5]), [0.0, 0.6, -0.8], 1.2);
        // up with all of them, by a hand's breadth; down; and once more, by less
        let lift = self.part("lift");
        s.go(lift, Dof::Y, hit + 0.01, 0.075, self.up + 0.085, Ease::Out);
        s.go(lift, Dof::Y, hit + 0.085, 0.12, self.up - 0.012, Ease::Drop);
        s.go(lift, Dof::Y, hit + 0.205, 0.07, self.up + 0.022, Ease::Out);
        s.go(lift, Dof::Y, hit + 0.275, 0.10, self.up, Ease::Drop);
        for i in 0..self.rig.lamps.len() { s.lamp(i, hit, 0.03, 0.05); s.lamp(i, hit + 0.10, 0.04, 1.3); s.lamp(i, hit + 0.18, 0.04, 0.3); s.lamp(i, hit + 0.30, 0.5, 1.0); }
        for (n, q) in TOOTH.into_iter().enumerate() { let high = s.dice.range(0.9, 2.2); s.go(self.part(q), Dof::Long, hit + 0.01 + 0.004 * n as f32, 0.05, high, Ease::Out); s.go(self.part(q), Dof::Long, hit + 0.10 + 0.01 * n as f32, 0.6, 0.0, Ease::Soft); }
        self.writes(s, hit, 2.2);
        s.go(self.part("horn"), Dof::RZ, hit + 0.02, 0.08, 6.0, Ease::Out);
        s.go(self.part("horn"), Dof::RZ, hit + 0.10, 0.9, 0.0, Ease::Soft);
        // the wheel is moved by it as well, and rocks
        let w = self.part("wheel");
        for (i, v) in [22.0f32, -15.0, 10.0, -6.0, 3.0, 0.0].into_iter().enumerate() { s.go(w, Dof::RZ, hit + 0.02 + 0.55 * i as f32, 0.55, v, Ease::Soft); }
        for e in 0..2 { s.lid(0, e, hit - 0.10, 0.08, Some(0.0)); s.lid(0, e, hit + 0.45, 0.25, None); }
        s.sees(0, hit + 0.3, None);
        // ---- everything at once
        let bits = self.bits.clone();
        let last = (bits.len() > 1).then(|| bits.iter().enumerate().filter(|(_, b)| !b.big).max_by(|a, b| a.1.note.total_cmp(&b.1.note)).map(|(i, _)| i)).flatten();
        let mut q = hit + 0.5;
        for (n, b) in bits.iter().enumerate() { if Some(n) != last { q = q.max(self.is_flung(s, b, hit + 0.055 + s.dice.clone().range(0.0, 0.03) * n as f32)); } }
        let (lips, jump) = (hit + 0.5, q);
        if self.j.awake { for i in 0..9 { s.lips(0, lips + 0.09 * i as f32, 0.04, Some(if i % 2 == 0 { 0.45 } else { 0.05 })); } s.lips(0, lips + 0.9, 0.2, None); }
        self.says(s, hit + 1.0, "blow");
        s.say(hit + 2.4, Voice::Watcher, "watches");
        // ---- the trumpets come back, one after another. Is it over?
        let long = s.dice.range(1.2, 1.8);
        self.nods(s, jump, 0.9, h, Ease::Stalk);
        let mut q = self.hears(s, jump + 0.3, long);
        if let Some(b) = last.map(|i| bits[i]) {
            q = self.lets_go(s, &b, q - 0.1, q + 0.1);
            self.rings_out(s, &b, q);
            self.all_down(s, q + 0.06, &b);
            self.says(s, q + 0.6, "last");
            q += 0.9;
        } else if bits.is_empty() { self.says(s, q - 0.4, "nothing"); }
        s.go(bob, Dof::Y, q, 1.6, 0.0, Ease::Soft);
        s.spin(crank, Vec3::X, q, 0.3, 0.8);
        s.spin(crank, Vec3::X, q + 1.4, 0.3, 0.0);
        let end = self.ends(s, q);
        self.says(s, end - 2.2, "gone");
    }
    /// One of the things that the blow has out of them: up it goes, over their shoulders, and comes down.
    fn is_flung(&mut self, s: &mut Score, b: &Bit, t: f32) -> f32 {
        s.size(b.i, t, 0.03, 1.0, Ease::Line);
        let side = b.out.x.atan2(b.out.z).to_degrees();
        let deg = { let d = (side.abs() + s.dice.range(-20.0, 50.0)).clamp(68.0, 178.0); if side < 0.0 { -d } else { d } };
        let r = s.dice.range(0.70, 0.88 - (b.wide * 0.6).min(0.10));
        let high = if b.big { 0.06 } else { s.dice.range(0.30, 0.95) };
        let from = b.at.y * self.k + plate::HIGH;
        let long = (2.0 * high / 9.81).sqrt() + (2.0 * (high + from) / 9.81).sqrt();
        // (first past the skirt, and then over it and down)
        let over = b.at * self.k + b.out * (0.13 + b.wide * 0.7);
        let q = s.lay(b.i, t, 0.05, Spot::On(self.p.plate, over), b.lies, Ease::Line, [0.0; 3]);
        let turn = Quat::from_euler(glam::EulerRot::XYZ, s.dice.range(-2.5, 2.5), s.dice.range(-3.0, 3.0), 0.0) * b.lies;
        let head = b.sort == sort::SOMEBODY;
        let turn = if head { outward(deg) } else { turn };
        let half = long * 0.5;
        let mid = Vec3::new(over.x + (deg.to_radians().sin() * r - over.x) * 0.5, (over.y + high).max(FLOOR + 0.3), over.z + (deg.to_radians().cos() * r - over.z) * 0.5);
        let q = s.lay(b.i, q, half, Spot::On(self.cage, mid + Vec3::Y * plate::HIGH), turn, Ease::Out, [0.0; 3]);
        let lies = if head { outward(deg) } else { Quat::from_rotation_y(s.dice.range(-3.0, 3.0)) * b.lies };
        let e = s.lay(b.i, q, half * if b.sort == sort::PAPER || head { 2.2 } else { 1.0 }, self.on_fan(deg, r, b.half), lies, if b.sort == sort::PAPER || head { Ease::Soft } else { Ease::Drop }, if b.sort == sort::PAPER { [0.10, 0.10, -0.08] } else { [0.0; 3] });
        let (n, loud, pitch) = lands(b.sort);
        s.sound(e, n, self.on_fan(deg, r, 0.0), loud, pitch);
        s.deed(e, Deed::Take(b.i));
        self.fell.push(Fell { b: *b, t: e, deg, r });
        e
    }

    /// One note. It has heard one thing, before they were in it; it looks for its note, above it, below it, above it by less, until everything else is still and that alone sings; and when it
    /// comes out it does not fall: a trumpet has been waiting under it.
    fn note(&mut self, s: &mut Score) {
        let t = self.begins(s, false);
        let b = self.bits.iter().find(|b| b.i == self.j.place).or_else(|| self.bits.iter().max_by(|a, b| self.j.things[a.i as usize].mass.total_cmp(&self.j.things[b.i as usize].mass))).copied();
        let Some(b) = b else { let t = self.hears(s, t, 0.8); return self.nothing(s, t) };
        self.says(s, t - 0.5, "one note");
        self.all_to(s, t - 0.4, &b);
        s.lamp(light(self.rig, "horn"), t, 0.3, 1.6);
        let start = t;
        let t = self.shakes(s, t, 0.5, hertz(1.0 - b.note), 0.6);
        let goes = s.dice.int(3, 5) as usize;
        let t = self.seeks(s, t, b.note, 0.75, goes);
        // ---- there. It gets no louder, and yet it does
        let grow = s.dice.range(1.6, 2.4) + 1.0 * self.j.cruel;
        self.answers(s, t, grow + 0.6, b.note);
        self.shakes(s, t, grow, hertz(b.note), 1.5);
        s.sound(t, "arm.mill.pocket", Spot::On(self.p.plate, b.at * self.k), 0.8, 0.8 + 0.5 * b.note);
        s.hum_to(t, grow + 0.3, "arm.on.mill.song", Spot::on(self.part("horn"), [0.0, 0.0, -0.8]), [0.15, 0.7], [0.6 + 0.8 * b.note; 2]);
        self.says(s, t + grow * 0.4, "sings");
        self.writes(s, t + grow * 0.5, 1.0);
        s.go(self.part("skin"), Dof::Size, t, grow, 0.35, Ease::In);
        s.go(self.part("skin"), Dof::Size, t + grow, 0.3, 0.0, Ease::Soft);
        let out = t + grow;
        let end = if b.big { let e = self.lets_go(s, &b, t + 0.2, out); self.all_down(s, e + 0.05, &b); e } else { self.is_caught(s, &b, t + 0.2, out) };
        s.lamp(light(self.rig, "horn"), end, 0.4, 1.0);
        let q = self.stops(s, end.max(out + 0.1), 0.6);
        self.chatters(s, start + 0.3, q);
        self.says(s, q + 0.2, "falls");
        let end = self.ends(s, q + 0.5);
        self.says(s, end - 2.2, "gone");
    }
    /// It comes out, and hangs in the air before them, turning, as long as the note is held; and goes into the trumpet that has been waiting, and down its neck. Says when it has been swallowed.
    fn is_caught(&mut self, s: &mut Score, b: &Bit, from: f32, t: f32) -> f32 {
        let i = if b.at.x < 0.0 { 2 } else { 3 };
        let on = |p: Vec3| Spot::On(self.p.plate, p);
        s.size(b.i, from, 0.05, 1.0, Ease::Line);
        let mut q = from;
        while q + 0.09 < t {
            let u = (q - from) / (t - from).max(0.1);
            let o = b.out * (0.01 + 0.08 * u * (0.5 + 0.5 * s.dice.f())) + Vec3::Y * s.dice.range(-0.004, 0.02 + 0.03 * u);
            let turn = Quat::from_rotation_z(s.dice.range(-0.5, 0.5)) * b.lies;
            s.lay(b.i, q, 0.07, on(b.at * self.k + o), turn, Ease::Line, [0.0; 3]);
            q += 0.075;
        }
        // ---- in the air
        let x = b.at.x.signum();
        let over = b.at * self.k + b.out * 0.20 + Vec3::new(0.05 * x, 0.12, -0.10);
        let c = self.at(Vec3::ZERO) + over;
        let long = 0.9 + 0.7 * self.j.cruel;
        let mut q = s.lay(b.i, t, 0.16, on(over), Quat::from_rotation_y(1.0) * b.lies, Ease::Out, [0.0, 0.05, 0.0]);
        let turns = (long / 0.11) as i32;
        for n in 0..turns { let o = Vec3::new(s.dice.range(-0.012, 0.012), if n % 2 == 0 { 0.022 } else { -0.012 }, s.dice.range(-0.012, 0.012)); q = s.lay(b.i, q, 0.11, on(over + o), Quat::from_rotation_y(1.0 + 0.8 * (n + 1) as f32) * b.lies, Ease::Line, [0.0; 3]); }
        if self.j.awake { s.sees(0, t, Some(Spot::thing(b.i))); }
        // ---- the one that has it comes under it, mouth up, very slowly, and up over it
        let bell = TRUMPETS[i].bell;
        self.t[i].t = self.t[i].t.min(t - 0.2).max(from);
        self.send(s, i, t - 0.1, 0.45, c + Vec3::new(0.10 * x, -0.34, -0.06), Spot::At(c + Vec3::Y * 0.1), Ease::Soft);
        let e = self.send(s, i, q - 0.35, 0.35, c + Vec3::new(0.0, -0.05, 0.0), Spot::At(c + Vec3::Y * 0.3), Ease::Stalk);
        let hand = self.rig.arms[self.t[i].arm].tool;
        let deep = Spot::on(hand, [0.0, -bell[0] * 0.55, 0.0]);
        let e = s.lay(b.i, e, 0.14, deep, b.lies, Ease::In, [0.0; 3]);
        s.deed(e, Deed::Take(b.i));
        s.size(b.i, e - 0.02, 0.10, GONE, Ease::Line);
        s.sound(e, "arm.mill.swallow", deep, 0.6, 1.3);
        self.writes(s, e, 1.2);
        // ---- down its neck; and out of the spout like everything else
        let first = self.part(&format!("{}.0", TRUMPETS[i].name));
        let q = throat::swells(s, first, LINKS, e + 0.05, 0.75, 0.30, true);
        s.lay(b.i, e + 0.10, 0.65, Spot::on(self.part(&format!("{}.foot", TRUMPETS[i].name)), [0.0, 0.0, 0.1]), b.lies, Ease::Line, [0.0; 3]);
        s.lay(b.i, q, 0.7, Spot::at([SPOUT[0], SPOUT[1], SPOUT[2] + 0.06]), b.lies, Ease::Line, [0.0; 3]);
        let out = throat::swells(s, self.part("gulp.0"), GULPS, q + 0.1, 0.6, 0.42, false);
        self.on_the_belt(s, b, out.max(q + 0.7), Vec3::new(SPOUT[0], 0.0, BELT[1]));
        e
    }

    /// Only listen. Nobody is shaken. It knocks along them, and hears; whatever it has heard comes out by itself to be looked at, and is let go back; the pen has it down.
    fn listens(&mut self, s: &mut Score) {
        let t = self.begins(s, true);
        self.says(s, t - 0.8, "listen");
        let mut t = self.hears(s, t, 1.4);
        let bits = self.bits.clone();
        for (n, b) in bits.iter().enumerate() {
            // ---- a knock beside it; and it answers
            let side = b.at.x.signum();
            let place = if b.at.y > 1.0 { Vec3::new(0.09 * side, 1.10, 0.115) } else { Vec3::new(0.12 * side, 1.02, 0.115) };
            let q = if n % 3 == 0 || bits.len() < 4 { self.knocks(s, t, &[place]) } else { t + 0.25 };
            self.all_to(s, q - 0.15, b);
            let stay = s.dice.range(0.7, 1.0);
            self.answers(s, q, stay, b.note);
            let p = |u: f32| Spot::On(self.p.plate, b.at * self.k + b.out * u);
            s.size(b.i, q + 0.05, 0.05, 1.0, Ease::Line);
            s.lay(b.i, q + 0.05, 0.22, p(0.055 + b.wide * 0.5), b.lies, Ease::Snap, [0.0; 3]);
            let o = s.dice.range(-0.25, 0.25);
            s.lay(b.i, q + 0.30, 0.12, p(0.060 + b.wide * 0.5), Quat::from_rotation_z(o) * b.lies, Ease::Line, [0.0; 3]);
            s.lay(b.i, q + stay * 0.75, 0.20, p(0.0), b.lies, Ease::Soft, [0.0; 3]);
            s.size(b.i, q + stay * 0.75 + 0.20, 0.05, GONE, Ease::Line);
            if self.j.awake { s.sees(0, q + 0.1, Some(Spot::thing(b.i))); }
            self.writes(s, q + 0.25, 0.7 + 0.5 * (1.0 - b.note));
            if n % 3 == 1 { self.says(s, q + 0.4, "heard"); }
            t = q + stay * 0.9;
        }
        if bits.is_empty() {
            self.says(s, t - 0.4, "nothing");
            t = self.knocks(s, t - 0.3, &[Vec3::new(-0.10, 1.10, 0.115), Vec3::new(0.06, 0.98, 0.115)]);
            self.writes(s, t, 0.1);
        }
        // ---- it is all written down: the drum goes round once, and the sheet is torn off
        let drum = self.part("drum");
        let round = if bits.is_empty() { 0.6 } else { 1.1 };
        s.go(drum, Dof::RX, t, round, -300.0, Ease::Soft);
        s.sound(t, "arm.mill.tape", Spot::on(drum, [0.0; 3]), 0.6, 1.0);
        s.sound(t + round, "arm.mill.tear", Spot::on(drum, [0.0; 3]), 0.35, 1.6);
        s.deed(t + round, Deed::Ask);
        s.deed(t + round + 0.05, Deed::Serve(0));
        let end = self.ends(s, t + round * 0.7);
        self.says(s, end - 2.2, "kept");
    }
}

pub const LINES: &[Line] = {
    use crate::score::Voice::*;
    use Temper::*;
    const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line { Line { who, about, temper, text } }
    &[
        // ---- they see it
        l(Victim, "here", Any, "What are the ears for?"),
        l(Victim, "here", Any, "It turned round. It heard my shoes, and it turned round."),
        l(Victim, "here", Pleads, "I haven't anything on me. I'd say so. I would say so."),
        l(Victim, "here", Bargains, "If it's keys you're after, I can tell you what they open."),
        l(Victim, "here", Fights, "Listen all you like. I've nothing to say to you."),
        l(Victim, "here", Talks, "My grandmother had a trumpet like that. Well. Somebody's grandmother had."),
        l(Victim, "here", Warns, "Don't breathe, behind me. It's listening to breath."),
        l(Victim, "here", Proud, "I do not rattle."),
        l(Victim, "here", Numb, "It's very quiet here. I'd forgotten quiet."),
        // ---- it has them
        l(Victim, "held", Any, "Felt. It's got felt on. That's so there's no mark."),
        l(Victim, "held", Pleads, "You needn't hold on to me. I'm not going anywhere. Where would I go?"),
        l(Victim, "held", Bargains, "You could leave me the one arm free. I'd hand it over myself."),
        l(Victim, "held", Fights, "Let go of my feet."),
        l(Victim, "held", Talks, "One feels like something that is about to be posted."),
        l(Victim, "held", Warns, "It has you by the boots first. Then the arms. After that you can't turn round."),
        l(Victim, "held", Proud, "I can stand by myself, thank you."),
        l(Victim, "held", Numb, "It had my size already."),
        // ---- shaken
        l(Victim, "shaken", Any, "I-I-I c-can hear m-my own t-teeth."),
        l(Victim, "shaken", Any, "It's in m-my knees. It's in m-my n-name."),
        l(Victim, "shaken", Pleads, "St-st-stop it. P-please. I'll t-turn them out m-myself."),
        l(Victim, "shaken", Bargains, "T-ten. I'll g-give you t-ten to st-stop."),
        l(Victim, "shaken", Fights, "P-put me d-down, you t-tin b-b-bucket."),
        l(Victim, "shaken", Talks, "L-like the c-coach to Oakh-h-haven. Only w-without the v-view."),
        l(Victim, "shaken", Warns, "M-mind your t-teeth, wh-when it's you. K-keep them t-together."),
        l(Victim, "shaken", Proud, "I am p-p-perfectly c-comfortable."),
        l(Victim, "shaken", Numb, "Th-that's n-not me. Th-that's the f-floor."),
        // ---- something has gone
        l(Victim, "falls", Any, "That was {thing}. That was in my pocket for years."),
        l(Victim, "falls", Any, "Something's gone. I felt it go. What was it?"),
        l(Victim, "falls", Pleads, "Not that one. Could I have that one back? Only that one."),
        l(Victim, "falls", Bargains, "Keep the rest. If I may pick up that one, keep the rest."),
        l(Victim, "falls", Fights, "That's mine. I can see you, that's mine!"),
        l(Victim, "falls", Talks, "So that's where that was."),
        l(Victim, "falls", Warns, "It finds the small ones too. {next}, it finds the small ones too."),
        l(Victim, "falls", Proud, "You will find that I have no use for it."),
        l(Victim, "falls", Numb, "There. Lighter."),
        l(Victim, "falls", Pleads, "I promised I'd look after {thing}."),
        l(Victim, "falls", Talks, "Look at it dance. It never did that at home."),
        // ---- quiet; and then
        l(Victim, "last", Any, "I thought it had missed that one."),
        l(Victim, "last", Any, "I'd held it with my toes. The whole time, with my toes."),
        l(Victim, "last", Pleads, "Oh no. Oh, not now. It had stopped."),
        l(Victim, "last", Bargains, "You needn't have heard that. Nobody would know."),
        l(Victim, "last", Fights, "That's not fair. It had stopped!"),
        l(Victim, "last", Talks, "Always the last one. One always forgets the last one."),
        l(Victim, "last", Warns, "It waits. When it's quiet, it's waiting. Did you see?"),
        l(Victim, "last", Proud, "That was not mine. I don't know whose that was."),
        l(Victim, "last", Numb, "And that. Yes. And that."),
        // ---- off they go
        l(Victim, "gone", Any, "I don't make any noise any more. Listen. When I walk, there's nothing."),
        l(Victim, "gone", Any, "My hands won't stop. It's stopped, and they won't."),
        l(Victim, "gone", Pleads, "You'll keep it all together, won't you? Mine with mine?"),
        l(Victim, "gone", Bargains, "I'll come back for that. I'll pay for it, if I have to."),
        l(Victim, "gone", Fights, "I'll remember where you keep it."),
        l(Victim, "gone", Talks, "Well. That's one way of tidying up."),
        l(Victim, "gone", Warns, "If you've got something small, {next}, leave it in the hall. Drop it now, and kick it away."),
        l(Victim, "gone", Proud, "You might have asked."),
        l(Victim, "gone", Numb, "Who's next?"),
        // ---- there is nothing
        l(Victim, "nothing", Any, "There isn't anything. I told you there isn't anything."),
        l(Victim, "nothing", Any, "I've never had pockets. Nobody ever gave me any."),
        l(Victim, "nothing", Pleads, "Does it go on until there's something? There isn't going to be anything."),
        l(Victim, "nothing", Bargains, "Shall I bring you something next time? I could bring you something."),
        l(Victim, "nothing", Fights, "You can shake till morning. It'll still be nothing."),
        l(Victim, "nothing", Talks, "It looks quite put out. I'm sorry. I didn't know that I was coming."),
        l(Victim, "nothing", Warns, "It doesn't believe you. Bring it a button. Anything."),
        l(Victim, "nothing", Proud, "I have nothing. I have never owed anybody anything, either."),
        l(Victim, "nothing", Numb, "That's what I sound like, then."),
        // ---- softly
        l(Victim, "soft", Any, "It's humming. Do you hear? It's humming something."),
        l(Victim, "soft", Any, "There was a ferry that went like this. I was sent on it with letters. It went exactly like this."),
        l(Victim, "soft", Pleads, "Don't be nice about it. Please don't be nice about it."),
        l(Victim, "soft", Bargains, "If it stays like this I'll tell you about the lining. Only let it stay like this."),
        l(Victim, "soft", Fights, "I'm not going to sleep. You'd like that."),
        l(Victim, "soft", Talks, "It's like the boats. I was on a boat once. In a crate, but still."),
        l(Victim, "soft", Warns, "It's a trick. Don't put your head down."),
        l(Victim, "soft", Proud, "I do not need to be rocked."),
        l(Victim, "soft", Numb, "Like rain on a roof."),
        l(Victim, "quiet", Any, "It's stopped. What is it waiting for?"),
        l(Victim, "quiet", Pleads, "I'd nearly dropped off. No. No, I didn't say that."),
        l(Victim, "quiet", Fights, "I was awake. I was awake all the time."),
        l(Victim, "quiet", Talks, "I know that tune. There's a verse that they leave out."),
        l(Victim, "quiet", Numb, "I nearly told it everything."),
        // ---- in one blow
        l(Victim, "wound", Any, "It's got a face on it. Somebody's put a face on it."),
        l(Victim, "wound", Pleads, "How high does that go? Why does it have to go so high?"),
        l(Victim, "wound", Bargains, "Wait. Wait, I'll do it. I'll turn everything out. Wait."),
        l(Victim, "wound", Fights, "Drop it, then! What are you waiting for?"),
        l(Victim, "wound", Talks, "They look away. The ears. Why do they look away?"),
        l(Victim, "wound", Warns, "Bend your knees. {next}, bend your knees."),
        l(Victim, "wound", Proud, "I shall not shut my eyes."),
        l(Victim, "wound", Numb, "Somebody ought to say when."),
        l(Victim, "blow", Any, "Is that all of me? Did all of me come down again?"),
        l(Victim, "blow", Pleads, "Not again. That was everything I had. There's nothing left."),
        l(Victim, "blow", Bargains, "Once. You said once. It says once on the button."),
        l(Victim, "blow", Fights, "The canteen door shuts louder than that."),
        l(Victim, "blow", Talks, "I beg your pardon? I can't hear you. I can't hear anybody."),
        l(Victim, "blow", Warns, "Don't hold on to it. It takes your fingers with it."),
        l(Victim, "blow", Proud, "Well. That was loud."),
        l(Victim, "blow", Numb, "Oh. There's the floor."),
        // ---- one note
        l(Victim, "one note", Any, "It knows. It's only looking for how to say it."),
        l(Victim, "one note", Pleads, "Take the others. There are others. Take those."),
        l(Victim, "one note", Bargains, "It's worth nothing. It's only worth something to me. You'd get nothing for it."),
        l(Victim, "one note", Fights, "You'll not have that one."),
        l(Victim, "one note", Talks, "Higher. No. I'm not telling you. I didn't say anything."),
        l(Victim, "one note", Warns, "It gets nearer each time. Hear it? Each time it's nearer."),
        l(Victim, "one note", Proud, "I would rather that you asked for it."),
        l(Victim, "one note", Numb, "It was going to be that one. It's always that one."),
        l(Victim, "sings", Any, "It's singing. I never knew that it could sing."),
        l(Victim, "sings", Any, "I've had {thing} for so long, and I never knew what note it was."),
        l(Victim, "sings", Pleads, "Hush. Hush. If you're quiet it'll go away. Hush."),
        l(Victim, "sings", Fights, "I've got it. I've got hold of it. I've got"),
        l(Victim, "sings", Talks, "That's quite a pretty note, isn't it? I shouldn't have thought it."),
        l(Victim, "sings", Numb, "It wants to go. Let it."),
        // ---- only listen
        l(Victim, "listen", Any, "What does it want to hear?"),
        l(Victim, "listen", Pleads, "Is this the good one? Somebody said that there's a good one."),
        l(Victim, "listen", Fights, "I can keep quiet for longer than you can."),
        l(Victim, "listen", Talks, "It's knocking. Come in. Oh, dear. I shouldn't have said that."),
        l(Victim, "listen", Proud, "You will find me quite sound."),
        l(Victim, "listen", Numb, "Nobody's home."),
        l(Victim, "heard", Any, "It got up out of my pocket, had a look round, and got back in."),
        l(Victim, "heard", Pleads, "Don't write that down. Please, that's private."),
        l(Victim, "heard", Bargains, "If you leave that out I'll tell you about somebody else's."),
        l(Victim, "heard", Talks, "That one was a present. You may put that down too."),
        l(Victim, "heard", Warns, "It's writing. It's got a pen, {next}. It's writing it all down."),
        l(Victim, "heard", Numb, "Yes. That's in there."),
        l(Victim, "kept", Any, "I've still got it. I've still got everything. Why have I still got everything?"),
        l(Victim, "kept", Pleads, "So I may go? If I've still got it all, I may go?"),
        l(Victim, "kept", Fights, "Is that it? You only wanted to know?"),
        l(Victim, "kept", Talks, "Now it's down in black and white. I must say it looked more, in there."),
        l(Victim, "kept", Proud, "Thank you. I know what I have."),
        l(Victim, "kept", Numb, "It'll be back for it."),
        // ---- whoever comes next, and has seen it all
        l(Watcher, "watches", Any, "It heard that. It heard one button."),
        l(Watcher, "watches", Any, "Did you see how they all looked round? All at once?"),
        l(Watcher, "watches", Pleads, "I'll go after somebody else. Couldn't I go after somebody else?"),
        l(Watcher, "watches", Bargains, "Here, hold this for me. You've been through already. It won't look twice. Go on!"),
        l(Watcher, "watches", Fights, "Hold on to it! Don't let it have it!"),
        l(Watcher, "watches", Talks, "I've got a tin of pins. Of all things. I've got a tin of pins."),
        l(Watcher, "watches", Warns, "It's when it goes quiet. It isn't over when it goes quiet."),
        l(Watcher, "watches", Proud, "One needn't make such a noise about it."),
        l(Watcher, "watches", Numb, "That's what mine will sound like."),
    ]
};
