//! The tremble. A snail of bone as large as a cartwheel stands behind whoever is brought to it, and grows out over their head into a horn, with its mouth down; five trumpets on necks like
//! windpipes listen at pocket, cuff and nape. On the one side goes a wheel with a lump of lead in its rim, on the other hangs a weight in a tower. What has them has no hands: a horseshoe takes
//! the plate they stand on by its rim and lifts it, four padded ribs shut about their upper arms and their shins, a fan of blades opens round their feet; and then it begins to shake, up and
//! down, no further than a finger is thick, and looks for the note at which something about them answers. Whatever lets go falls on the fan and dances there, round and round them, until the fan
//! shuts and sweeps it all together. Afterwards it is quiet, and it listens; and then the last thing falls.
//!
//! Nobody runs it. It has been heard to stop by itself when somebody held their breath.
//!
//! `in`, `out.0`: the plate they stand on (`rattle_plate.rs`). `out.1`: the belt along the wall. `Job::place`: which thing it wants (`note`); if there is none of that number, the heaviest.
//! `Now::state`: how many things it has had out of people, for the lead in its rim is hung with what nobody has fetched.

use super::rattle_plate::{self as plate, Plate};
use super::*;
use crate::body::J;
use crate::dice::{mix, stir, Dice};
use crate::kit::{Id, F, P3};
use crate::paint::Stuff;
use crate::rig::{Arm, Cord, Join, Reach, Spot, Way};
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

/// So far up the horseshoe takes them, plate and all.
const LIFT: f32 = 0.34;
/// The middle of the snail, and how far out its outermost turn runs.
const SNAIL: P3 = [0.0, 2.18, 1.20];
const TURN: f32 = 0.98;
/// Where the horn is hinged on it.
const NAPE: P3 = [0.0, 3.52, 0.62];
/// How long the horn is from there, and how wide its mouth.
const HORN: [f32; 2] = [0.98, 0.43];
/// The wheel: its middle, how large; how many knuckles the cam on its shaft has, so many shakes to a turn.
const WHEEL: P3 = [-1.50, 1.04, 0.74];
const RIM: f32 = 0.74;
const KNUCKLES: usize = 7;
/// The two posts the ribs are hinged on; how high the pads are for whoever is 1.65 m, and how far a pad is from its hinge, across and forward, when it touches them.
const POST: [f32; 2] = [0.66, 0.16];
const RIBS: [&str; 4] = ["rib.ul", "rib.ur", "rib.ll", "rib.lr"];
const PADS: [f32; 2] = [1.50, 0.70];
const REACH: [[f32; 2]; 2] = [[0.375, 0.71], [0.525, 0.71]];
/// So many degrees they stand open.
const OPEN: f32 = 122.0;
/// The horseshoe waits so far behind the place where the plate stops.
const BACK: f32 = 0.90;
/// The fan round their feet: so many blades, and how far in and out they go from the middle of the plate.
const BLADES: usize = 12;
const BLADE: [&str; BLADES] = ["blade0", "blade1", "blade2", "blade3", "blade4", "blade5", "blade6", "blade7", "blade8", "blade9", "blade10", "blade11"];
const RING: [f32; 2] = [0.485, 0.90];
/// How high the blades lie under the soles; the fan lies a hand lower than the plate.
const FLOOR: f32 = -0.075;
/// What it sweeps everything into, behind them; and the way it takes from there to the belt.
const MOUTH: P3 = [0.0, 0.47, 0.52];
const SPOUT: P3 = [-2.02, 1.02, 1.93];
/// The tower with the weight: where, and how high the weight hangs when nobody wants it.
const TOWER: P3 = [1.62, 0.0, 0.86];
const BOB: f32 = 1.35;
/// The comb: from where to where its reeds stand; and how many.
const COMB: [P3; 2] = [[-2.12, 0.98, -1.44], [-1.02, 0.98, -1.86]];
const REEDS: usize = 15;
const REED: [&str; REEDS] = ["reed0", "reed1", "reed2", "reed3", "reed4", "reed5", "reed6", "reed7", "reed8", "reed9", "reed10", "reed11", "reed12", "reed13", "reed14"];
/// Where it writes down what it hears.
const PEN: P3 = [1.60, 0.0, -1.66];

/// The trumpets: what they are called; where their necks are rooted, and which way they leave there; how long the neck is; how long the trumpet and how wide its mouth; where it is when it
/// has nothing to do, and which way it listens then.
struct Trumpet { name: &'static str, perch: &'static str, foot: P3, out: P3, long: f32, bell: [f32; 2], home: P3, way: P3 }
const TRUMPETS: [Trumpet; 5] = [
    Trumpet { name: "t0", perch: "perch0", foot: [-0.92, 2.42, 0.36], out: [-0.5, 0.45, -0.75], long: 1.75, bell: [0.36, 0.135], home: [-1.30, 2.86, 0.04], way: [-0.35, 0.10, -1.0] },
    Trumpet { name: "t1", perch: "perch1", foot: [0.92, 2.42, 0.36], out: [0.5, 0.45, -0.75], long: 1.75, bell: [0.42, 0.165], home: [1.26, 2.70, 0.02], way: [0.30, -0.05, -1.0] },
    Trumpet { name: "t2", perch: "perch2", foot: [-0.92, 1.12, 0.32], out: [-0.7, 0.30, -0.65], long: 1.45, bell: [0.30, 0.110], home: [-1.22, 1.62, 0.06], way: [-0.55, 0.05, -1.0] },
    Trumpet { name: "t3", perch: "perch3", foot: [0.92, 1.12, 0.32], out: [0.7, 0.30, -0.65], long: 1.45, bell: [0.26, 0.095], home: [1.24, 1.40, 0.05], way: [0.45, 0.12, -1.0] },
    Trumpet { name: "t4", perch: "perch4", foot: [0.46, 2.98, 0.66], out: [0.6, 0.6, -0.5], long: 1.55, bell: [0.24, 0.085], home: [0.78, 3.38, 0.10], way: [0.20, -0.25, -1.0] },
];
/// Pieces to a neck.
const LINKS: usize = 11;
/// The hose by which everything goes to the belt.
const GULPS: usize = 16;

// ------------------------------------------------------------------------------------------------ how it is made

struct Dress { bone: Stuff, dark: Stuff, brass: Stuff, horn: Stuff, throat: Stuff, plate: Stuff, hide: Stuff, gut: Stuff, lamp: Stuff, light: [f32; 3] }
fn dress(s: &Spec) -> Dress {
    let black = s.house == 1;
    let (horn, throat) = match (black, s.variant % 3) {
        (false, 0) => (S::ENAMEL.rust(0.06, 5.0), S::ENAMEL_RED.lit(0.9)),
        (false, 1) => (S::ENAMEL_GREEN.rust(0.05, 5.0), S::ENAMEL.lit(0.85)),
        (false, _) => (S::BONE, S::HIDE.lit(0.9)),
        (true, 0) => (S::BLACK_IRON.polish(0.6), S::STEEL.lit(0.6)),
        (true, 1) => (S::PLATE_DARK, S::ENAMEL_RED.lit(0.55)),
        (true, _) => (S::OIL, S::BLACK_IRON),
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
    }
}

fn build(k: &mut Bench, s: &Spec) {
    idle::build(k);
    let z = dress(s);
    plate::build(k, s);
    snail(k, s, &z);
    horseshoe(k, s, &z);
    wheel(k, s, &z);
    tower(k, s, &z);
    posts(k, &z);
    trumpets(k, &z);
    comb(k, s, &z);
    pen(k, s, &z);
    k.socket("out.1", plate::BELT, [-1.0, 0.0, 0.0]);
    // what nobody walks through
    k.block([0.0, 0.0, 1.10], [2.2, 3.2, 1.0]);
    k.block([-1.50, 0.0, 0.70], [1.6, 1.9, 0.5]);
    k.block([TOWER[0], 0.0, TOWER[2]], [0.7, 3.4, 0.6]);
    k.block([-1.57, 0.0, -1.65], [1.35, 1.2, 0.55]);
    k.block([PEN[0], 0.0, PEN[2]], [0.70, 1.1, 0.55]);
}

/// A pipe that flares, open at its end: from `foot` along `way`, so long; how wide at its throat and at its mouth. (As ears have it that are held to an ear.)
fn flare(k: &mut Bench, foot: P3, way: P3, long: f32, r: [f32; 2], sides: usize, out: Stuff, inside: Stuff, rim: Stuff) {
    let x = crate::shapes::seat(foot.into(), way.into());
    k.within(x, |k| {
        let w = |u: f32| r[0] + (r[1] - r[0]) * (0.10 * u + 0.12 * u * u + 0.78 * u.powf(5.0));
        let line: Vec<[f32; 2]> = [0.0f32, 0.30, 0.55, 0.74, 0.88, 0.96, 1.0].iter().map(|u| [w(*u), long * u]).collect();
        k.vessel([0.0; 3], &line, (r[1] * 0.06).clamp(0.005, 0.016), sides, out, inside);
        // the edge is rolled
        let ring: Vec<(Vec3, f32)> = (0..=sides).map(|i| { let a = (i as f32 + 0.5) / sides as f32 * TAU; (Vec3::new(a.cos() * r[1], long, a.sin() * r[1]), r[1] * 0.045 + 0.003) }).collect();
        k.gut(&ring, 4, rim);
    });
}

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
        k.gut(&[(Vec3::new(x * 0.72, 0.0, 1.46), 0.085), (Vec3::new(x * 0.76, 0.10, 1.46), 0.060), (Vec3::new(x * 0.84, 0.62, 1.42), 0.046), (Vec3::new(x * 0.80, 1.12, 1.34), 0.066), (Vec3::new(x * 0.62, 1.52, 1.24), 0.050)], 7, z.bone);
        k.stand([x * 0.72, 0.0, 1.46], [0.30, 0.05, 0.30], S::IRON);
    }
    k.gut(&[(Vec3::new(0.0, 0.0, 1.62), 0.10), (Vec3::new(0.0, 0.40, 1.58), 0.055), (Vec3::new(0.0, 0.96, 1.36), 0.075)], 7, z.bone);
    // the neck of it, up over the top and forward; tendons beside it, for what hangs there is heavy
    let up: Vec<(Vec3, f32)> = curve(&[coil(0.0) + Vec3::X * 0.02, Vec3::new(0.06, 3.46, 1.10), Vec3::new(0.02, 3.60, 0.86), NAPE.into()], 4).into_iter().enumerate().map(|(i, p)| (p, 0.285 - 0.0125 * i as f32)).collect();
    k.gut(&up, 10, z.dark);
    for x in [-0.20f32, 0.20] { k.gut(&[(Vec3::new(x * 1.6, 2.98, 1.02), 0.018), (Vec3::new(x * 1.5, 3.58, 0.84), 0.030), (Vec3::new(x * 0.9, 3.62, 0.62), 0.014)], 5, S::SINEW_DARK); }
    k.tube([-0.21, NAPE[1], NAPE[2]], [0.21, NAPE[1], NAPE[2]], 0.052, 8, S::STEEL);
    // ---- the horn over their head. It is made looking along -z, and hangs as it does because that is how it is hinged
    k.part_r("horn", NAPE, [-34.0, 0.0, 0.0], |k| {
        k.lathe([0.0, 0.0, 0.16], [0.0, 0.0, -1.0], &[[0.155, 0.0], [0.172, 0.05], [0.150, 0.11], [0.168, 0.16], [0.140, 0.22], [0.120, 0.30]], 10, z.gut);
        flare(k, [0.0, 0.0, -0.10], [0.0, 0.0, -1.0], HORN[0] - 0.10, [0.105, HORN[1]], 16, z.horn, z.throat, z.brass);
        // eight ribs along the outside of it, as such a flower has
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU + 0.2;
            let p = |r: f32, y: f32| Vec3::new(a.cos() * r, a.sin() * r, -y);
            k.gut(&[(p(0.112, 0.14), 0.010), (p(0.150, 0.50), 0.012), (p(0.205, 0.74), 0.012), (p(0.320, 0.92), 0.009), (p(0.425, 0.975), 0.004)], 4, z.bone);
        }
        // what hears: a skin stretched in its throat, and a light behind that
        k.part("skin", [0.0, 0.0, -0.30], |k| { k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.118, 0.0], [0.060, 0.012], [0.0, 0.020]], 9, z.hide.lit(1.25)); });
        k.lamp([0.0, 0.0, -0.52], z.light, 3.4);
        k.tube([0.0, 0.0, -0.18], [0.0, 0.0, -0.24], 0.085, 8, z.lamp);
    });
    // ---- how it goes on from there: everything that has fallen goes in at a mouth in its heel, and along the wall
    k.lathe([MOUTH[0], MOUTH[1], MOUTH[2] + 0.16], [0.0, 0.0, -1.0], &[[0.090, 0.0], [0.100, 0.07], [0.135, 0.13], [0.175, 0.165]], 9, z.dark);
    k.lathe([MOUTH[0], MOUTH[1], MOUTH[2] - 0.012], [0.0, 0.0, -1.0], &[[0.125, -0.06], [0.120, 0.0]], 9, S::OIL);
    k.teeth([-0.13, MOUTH[1] - 0.085, MOUTH[2] - 0.01], [0.13, MOUTH[1] - 0.085, MOUTH[2] - 0.01], [0.0, 0.35, -0.9], 7, 0.045, z.bone);
    k.gut(&[(Vec3::new(0.0, 0.40, 0.78), 0.05), (Vec3::new(0.0, 0.0, 0.82), 0.06)], 6, S::IRON);
    // (its lip lies on a stalk of its own, so that nothing is before it when the horseshoe goes under)
    throat::gut(k, "gulp", (crate::kit::BASE, [MOUTH[0], MOUTH[1], MOUTH[2] + 0.14], [0.0, 0.0, 1.0]), (crate::kit::BASE, [SPOUT[0] + 0.10, SPOUT[1], SPOUT[2]], [1.0, 0.10, 0.0]), 3.05, 0.078, GULPS, 0.6, z.gut);
    // the spout over the belt, on a crutch
    flare(k, [SPOUT[0] + 0.12, SPOUT[1], SPOUT[2]], [-1.0, -0.12, 0.0], 0.20, [0.072, 0.125], 10, z.horn, S::OIL, z.brass);
    k.beam([SPOUT[0] + 0.06, 0.0, SPOUT[2]], [SPOUT[0] + 0.06, SPOUT[1] - 0.06, SPOUT[2]], 0.045, 0.045, S::IRON);
    k.stand([SPOUT[0] + 0.06, 0.0, SPOUT[2]], [0.20, 0.04, 0.20], S::IRON);
}
