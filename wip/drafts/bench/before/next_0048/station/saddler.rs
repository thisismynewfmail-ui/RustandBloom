//! The saddler. A mantis over a wooden horse, two awls folded before its breast while there is nothing there; behind its head two reels, one of waxed thread, one of whatever colour her hair is. Over its
//! back hang hides, where others have wings. The horse has one real shoe.
//!
//! Whatever is to be worn, carried, sat on or held passes through here last: straps with buckles that shut, a saddle, a net, a bag; and the roof of an umbrella out of the coat that somebody had on an hour
//! ago ([`CUTS`]). It is cut, laid over the ribs and sewn while one looks, in its two colours, and with its buttons.
//!
//! A padded hand on a third arm fetches and carries: it is the one that lifts her head out of its cup. What it does with somebody is in `saddler_score.rs`, what is said there in `saddler_lines.rs`.

use super::cradle;
use super::*;
use crate::arm::{Make as Manner, Size, Tool};
use crate::dice::stir;
use crate::kit::{Hers, Id, F, P3};
use crate::paint::{Ramp, Stuff, Weave};
use crate::rig::{Cord, Join, Reach, Spot, Way};
use crate::score::{Dof, Ease};
use crate::stuff as S;
use glam::Affine3A;
use std::f32::consts::{PI, TAU};

pub const MAKE: Make = Make {
    id: "saddler",
    name: "the saddler",
    sort: Sort::Station,
    room: [4.8, 4.0, 4.4],
    options: &[
        Choice { id: "saddle", name: "A plain saddle", about: "Leather, and a ring on the stem. She looks ahead, over the wheel.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "canopy", name: "The same coat", about: "Eight cuts, eight gores. They have only turned it.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "straps", name: "Straps and felt", about: "Four buckles, oil, a fresh cell. It is tried on.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "cap", name: "Under the helm", about: "Leather, a strap, two rivets.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "baskets", name: "Two baskets", about: "Open. Shut. Open. One of them she keeps for herself.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "net", name: "A net", about: "Her hair, so that it does not get into the rotors.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "bag", name: "Six dressings", about: "Cut, sewn, filled. A chart on its hook.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "grip", name: "A handle", about: "Leather, bound with cord. Nineteen turns.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
    ],
    build,
    habit,
    score: super::saddler_score::score,
    view: [1.90, 18.0, 3.0, 6.0],
};
pub use super::saddler_lines::LINES;
pub const SADDLE: u8 = 0;
pub const CANOPY: u8 = 1;
pub const STRAPS: u8 = 2;
pub const CAP: u8 = 3;
pub const BASKETS: u8 = 4;
pub const NET: u8 = 5;
pub const BAG: u8 = 6;
pub const GRIP: u8 = 7;

// ------------------------------------------------------------------------------------------------ where everything is

/// The back of the horse: what is at work lies there.
pub const HORSE: P3 = [0.0, 1.400, 0.46];
/// The coat on its peg, and into how many pieces it is cut; the frame that they are laid over: the top of it, and how wide it is.
pub const PEG: P3 = [1.10, 2.36, 1.62];
pub const CUTS: usize = 8;
pub const TOP: P3 = [0.0, 2.180, 0.46];
pub const WIDE: f32 = 0.56;
/// Whoever has ordered, as a dummy; the bench at its other side with what else is wanted.
pub const DUMMY: P3 = [1.62, 0.0, 0.34];
pub const BENCH: P3 = [-1.62, 0.86, 0.52];
/// The two reels behind its head.
const REELS: P3 = [0.175, 2.98, 1.06];
/// So many stitches it has ready, and so many turns of cord.
pub const STITCHES: usize = 19;
pub const TURNS: usize = 19;
/// Its forelegs, with an awl at the end of each; and the padded hand.
const FORE: Size = Size { upper: 1.16, fore: 1.12, heft: 0.064 };
pub const AWL: f32 = 0.30;
const LONG: Size = Size { upper: 1.38, fore: 1.34, heft: 0.086 };
pub const HAND: f32 = 0.34;
const BREAST: P3 = [0.24, 2.30, 0.86];
const SHOULDER: P3 = [-0.36, 2.58, 1.20];

fn at_rest(x: f32) -> (Vec3, Vec3) {
    // (folded before its breast, their points down and a little inwards)
    (Vec3::new(x * 0.10, 1.86, 0.02), Vec3::new(-x * 0.20, -0.94, -0.28).normalize())
}
fn hand_at_rest() -> (Vec3, Vec3) {
    (Vec3::new(-0.92, 1.62, 0.30), Vec3::new(0.30, -0.86, -0.40).normalize())
}

const TAN: Ramp = [0x2A170C, 0x422614, 0x5C381F, 0x784B2B, 0x96633C, 0xB88456];
const DARK: Ramp = [0x140C08, 0x20140D, 0x301E14, 0x422B1D, 0x573A28, 0x745239];
const BLACK: Ramp = [0x0C0C0D, 0x141416, 0x1E1E21, 0x2A2A2E, 0x3A3A40, 0x54545C];
const CANVAS: Ramp = [0x5E5440, 0x7C7056, 0x988A6C, 0xB0A284, 0xC6B99C, 0xDCD2B8];
/// Thick leather, waxed.
pub fn leather(black: bool, dark: bool) -> Stuff {
    Stuff::new(if black { BLACK } else if dark { DARK } else { TAN }, Weave::Cast).run(0.25).polish(0.30).edge(0.9)
}
fn canvas() -> Stuff {
    Stuff::new(CANVAS, Weave::Strap).run(0.10).polish(0.02).grain(0.7)
}
/// Cloth, for whatever has the colour of somebody's coat.
fn cloth() -> Stuff {
    Stuff::new([0x8C8C8C, 0xA6A6A6, 0xBCBCBC, 0xCECECE, 0xDEDEDE, 0xF0F0F0], Weave::Cast).run(0.0).polish(0.02).edge(0.2).grain(0.45)
}

// ------------------------------------------------------------------------------------------------ what it looks like

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.rust(0.05, 5.0) } else { S::BONE.rust(0.06, 6.0) };
    let brass = if black { S::STEEL.rust(0.03, 4.0) } else { S::BRASS.rust(0.05, 4.0) };
    let iron = S::BLACK_IRON.rust(0.07, 6.0).run(0.35);
    idle::build(k);
    cradle::build(k, s);
    // ---- the floor, and snippets
    k.stand([0.0, 0.0, 0.02], [4.68, 0.022, 3.86], S::PLATE_DARK.rust(0.10, 9.0));
    k.stand([0.0, 0.0, -0.90], [2.36, 0.030, 1.62], S::TREAD.lit(0.75));
    let mut d = crate::dice::Dice::new(17);
    for i in 0..13 { let c = [d.range(-1.5, 1.5), 0.026, d.range(0.05, 1.10)]; k.cube_r(c, [d.range(0.04, 0.13), 0.006, d.range(0.03, 0.09)], [0.0, d.range(0.0, 180.0), 0.0], if i % 3 == 0 { canvas() } else { leather(black, i % 2 == 0) }); }
    horse(k, iron, brass, black, s.variant);
    // (what a hand carries has to be made after the hand, and what it reaches for, before it: the padded hand carries, the awls point at whatever it is)
    let body = mantis(k, bone, iron, brass, black);
    bench(k, iron, brass, black);
    dummy(k, iron, brass, black);
    coat(k, iron, brass, black);
    small(k, brass, black, s.variant);
    awls(k, body, iron, brass);
    k.socket("in.1", [PEG[0], PEG[1], 2.10], [0.0, 0.0, -1.0]);
}

/// A horse of wood, as saddlers have them: a body with four legs and no head, a pad on its back; and one of its feet has a shoe on.
fn horse(k: &mut Bench, iron: Stuff, brass: Stuff, black: bool, variant: u8) {
    let [x, y, z] = HORSE;
    let v = |a: f32, b: f32, c: f32| Vec3::new(x + a, b, z + c);
    let wood = Stuff::new([0x3A2616, 0x553A22, 0x735132, 0x8F6A44, 0xAA8659, 0xC6A578], Weave::Brushed).run(0.25).polish(0.22).grain(0.7);
    k.loft(&[([x - 0.60, y - 0.20, z], [0.20, 0.24], 2.6), ([x - 0.52, y - 0.185, z], [0.34, 0.34], 2.8), ([x, y - 0.180, z], [0.37, 0.345], 3.0), ([x + 0.52, y - 0.185, z], [0.34, 0.34], 2.8), ([x + 0.60, y - 0.20, z], [0.20, 0.24], 2.6)], [1.0, 0.0, 0.0], 12, wood);
    for a in [-0.42f32, 0.0, 0.42] { k.tube([x + a - 0.018, y - 0.182, z], [x + a + 0.018, y - 0.182, z], 0.186, 14, iron); }
    k.loft(&[([x - 0.40, y - 0.020, z], [0.24, 0.030], 3.0), ([x, y - 0.012, z], [0.30, 0.040], 3.0), ([x + 0.40, y - 0.020, z], [0.24, 0.030], 3.0)], [1.0, 0.0, 0.0], 10, leather(black, true));
    for (i, (a, c)) in [(-0.42f32, -0.13f32), (0.42, -0.13), (-0.42, 0.13), (0.42, 0.13)].into_iter().enumerate() {
        let (sx, sz) = (a.signum(), c.signum());
        k.gut(&[(v(a, y - 0.26, c), 0.074), (v(a + sx * 0.03, 0.72, c + sz * 0.07), 0.050), (v(a + sx * 0.02, 0.62, c + sz * 0.075), 0.056), (v(a + sx * 0.05, 0.16, c + sz * 0.12), 0.037), (v(a + sx * 0.05, 0.10, c + sz * 0.12), 0.046), (v(a + sx * 0.05, 0.026, c + sz * 0.12), 0.050)], 8, wood);
        // (the one in front on the side of the street: the smith had one over)
        if i == 0 {
            let c0 = v(a + sx * 0.05, 0.030, c + sz * 0.12);
            let p: Vec<P3> = (0..=9).map(|j| { let t = (j as f32 / 9.0 - 0.5) * 4.6; (c0 + Vec3::new(t.sin() * 0.066, 0.0, -t.cos() * 0.074)).into() }).collect();
            k.pipe(&p, 0.013, 5, if variant == 2 { S::BRASS } else { S::STEEL });
        }
    }
    k.beam(v(-0.44, 0.46, 0.0).into(), v(0.44, 0.46, 0.0).into(), 0.045, 0.060, wood);
    for a in [-0.44f32, 0.44] { k.beam(v(a, 0.46, -0.20).into(), v(a, 0.46, 0.20).into(), 0.045, 0.050, wood); }
    // ---- a lamp on a bent neck, out of the end of it where a head would be: it looks at what lies on its back
    let steel = if black { S::STEEL } else { S::BRASS.rust(0.05, 4.0) };
    k.lathe(v(0.585, y - 0.16, 0.0).into(), [1.0, 0.0, 0.0], &[[0.075, 0.0], [0.080, 0.020], [0.040, 0.034]], 10, steel);
    let foot = v(0.60, y - 0.16, 0.0);
    let neck = k.part("lamp.neck", foot.into(), |k| { let q = |a: f32, b: f32, c: f32| v(a, b, c) - foot; k.gut(&[(q(0.60, y - 0.16, 0.0), 0.024), (q(0.78, y - 0.08, -0.04), 0.017), (q(0.82, y + 0.24, -0.10), 0.015), (q(0.72, y + 0.52, -0.16), 0.015), (q(0.50, y + 0.62, -0.20), 0.017)], 7, iron); });
    let down = Vec3::new(-0.52, -0.82, 0.24).normalize();
    k.on(neck, |k| k.part("lamp", (v(0.48, y + 0.62, -0.20) - foot).into(), |k| {
        k.lathe((down * -0.040).into(), down.into(), &[[0.022, 0.0], [0.034, 0.020], [0.092, 0.080], [0.100, 0.112]], 12, if black { S::PLATE_DARK } else { S::ENAMEL_GREEN });
        k.lathe((down * 0.030).into(), down.into(), &[[0.030, 0.0], [0.040, 0.026], [0.012, 0.052]], 8, if black { S::LAMP_COLD } else { S::LAMP_AMBER.dyed(0xFFE2B4, 0.7).lit(1.2) });
        k.lamp((down * 0.16).into(), if black { [0.62, 0.82, 1.0] } else { [1.0, 0.78, 0.48] }, 3.0);
    }));
    k.block([x, 0.0, z], [1.15, y, 0.50]);
    // ---- a clamp of brass on its back, two cheeks, for whatever has to stand
    for c in [-0.050f32, 0.050] { k.cube([x, y + 0.030, z + c], [0.110, 0.080, 0.020], brass); }
    k.tube([x, y + 0.030, z - 0.085], [x, y + 0.030, z + 0.085], 0.010, 6, S::ROD);
}

/// A bench beside it: rolls of leather, a tin of wax, an oil can, cells in a rack, dressings in paper.
fn bench(k: &mut Bench, iron: Stuff, brass: Stuff, black: bool) {
    let [x, y, z] = BENCH;
    let wood = Stuff::new([0x2A1B10, 0x3E2918, 0x553A23, 0x6D4C30, 0x866242, 0xA17E5A], Weave::Brushed).run(0.3).polish(0.18).grain(0.8);
    k.cube([x, y - 0.035, z], [0.98, 0.060, 0.66], wood);
    for (a, c) in [(-0.42f32, -0.26f32), (0.42, -0.26), (-0.42, 0.26), (0.42, 0.26)] { k.cube([x + a, (y - 0.06) * 0.5, z + c], [0.070, y - 0.06, 0.070], iron); }
    k.cube([x, 0.30, z], [0.90, 0.030, 0.58], wood.lit(0.7));
    k.block([x, 0.0, z], [1.0, y, 0.70]);
    for (i, (a, b, r)) in [(-0.20f32, 0.36f32, 0.075f32), (0.02, 0.37, 0.060), (0.20, 0.38, 0.085)].into_iter().enumerate() { k.tube([x + a - 0.02, b, z - 0.26], [x + a, b, z + 0.26], r, 11, if i == 2 { canvas() } else { leather(black, i == 0) }); }
    k.lathe([x - 0.36, y - 0.005, z + 0.20], [0.0, 1.0, 0.0], &[[0.052, 0.0], [0.052, 0.040], [0.056, 0.042], [0.056, 0.058], [0.020, 0.062]], 10, brass);
    // ---- cells, standing in a rack
    k.cube([x + 0.30, y + 0.020, z + 0.21], [0.26, 0.050, 0.100], iron);
    for i in 0..3 { k.moved([x + 0.22 + 0.080 * i as f32, y + 0.060, z + 0.21], |k| cell(k, brass, black)); }
}
fn cell(k: &mut Bench, brass: Stuff, black: bool) {
    k.tube([0.0, -0.030, 0.0], [0.0, 0.055, 0.0], 0.026, 9, if black { S::PLATE_DARK } else { S::ENAMEL_GREEN });
    k.tube([0.0, 0.055, 0.0], [0.0, 0.068, 0.0], 0.011, 7, brass);
}

/// Whoever has ordered, in canvas, on a pole; a card for a face with a number on it.
fn dummy(k: &mut Bench, iron: Stuff, brass: Stuff, black: bool) {
    let [x, _, z] = DUMMY;
    k.lathe([x, 0.0, z], [0.0, 1.0, 0.0], &[[0.24, 0.0], [0.24, 0.030], [0.09, 0.060], [0.045, 0.11]], 12, iron);
    k.tube([x, 0.08, z], [x, 0.84, z], 0.026, 8, S::ROD);
    k.block([x, 0.0, z], [0.40, 1.6, 0.40]);
    k.part("dummy", [x, 0.80, z], |k| {
        k.loft(&[([0.0, 0.0, 0.0], [0.26, 0.20], 2.4), ([0.0, 0.10, 0.0], [0.33, 0.23], 2.5), ([0.0, 0.28, 0.0], [0.30, 0.21], 2.5), ([0.0, 0.48, 0.0], [0.38, 0.24], 2.6), ([0.0, 0.60, 0.0], [0.42, 0.22], 2.6), ([0.0, 0.68, 0.0], [0.26, 0.16], 2.3), ([0.0, 0.76, 0.0], [0.12, 0.12], 2.0)], [0.0, 1.0, 0.0], 14, canvas());
        for y in [0.10f32, 0.36] { k.loft(&[([0.0, y, 0.0], [0.335, 0.236], 2.5), ([0.0, y + 0.014, 0.0], [0.335, 0.236], 2.5)], [0.0, 1.0, 0.0], 14, leather(black, true)); }
        k.lathe([0.0, 0.755, 0.0], [0.0, 1.0, 0.0], &[[0.062, 0.0], [0.066, 0.012], [0.030, 0.030], [0.016, 0.075], [0.026, 0.090], [0.010, 0.105]], 10, brass);
        k.cube([0.0, 0.905, -0.010], [0.150, 0.105, 0.006], S::ENAMEL).sign(F::Front, if black { "17" } else { "41" }, 2, 0x1A1410);
        k.cube([0.0, 0.855, 0.0], [0.012, 0.060, 0.008], brass);
    });
}

/// The coat on its peg, in the eight pieces it is going to be cut into, and what is left of it; and the eight as they lie over ribs. Each has two colours: that of the coat, and that of what is inside it.
fn coat(k: &mut Bench, iron: Stuff, brass: Stuff, black: bool) {
    let p = Vec3::from(PEG);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    k.gut(&[(p + v(0.0, 0.06, 0.44), 0.028), (p + v(0.0, 0.05, 0.12), 0.018), (p + v(0.0, 0.075, 0.02), 0.012)], 6, iron);
    k.gut(&[(p + v(-0.21, -0.050, 0.0), 0.009), (p + v(-0.10, 0.012, 0.0), 0.011), (p + v(0.0, 0.045, 0.0), 0.012), (p + v(0.10, 0.012, 0.0), 0.011), (p + v(0.21, -0.050, 0.0), 0.009)], 6, brass);
    // ---- the collar of the coat, its sleeves: what nobody cuts
    let rest = k.part("coat", PEG, |k| {
        for x in [-1.0f32, 1.0] { k.gut(&[(v(x * 0.205, -0.070, 0.0), 0.062), (v(x * 0.275, -0.26, 0.015), 0.060), (v(x * 0.300, -0.46, -0.010), 0.052), (v(x * 0.305, -0.62, -0.045), 0.046)], 8, cloth()); }
        k.gut(&[(v(-0.085, -0.030, -0.030), 0.024), (v(0.0, 0.004, 0.030), 0.030), (v(0.085, -0.030, -0.030), 0.024)], 7, cloth().lit(0.86));
        k.loft(&[([0.0, -0.10, 0.0], [0.44, 0.12], 2.8), ([0.0, -0.035, 0.0], [0.30, 0.09], 2.4), ([0.0, 0.0, 0.0], [0.13, 0.06], 2.2)], [0.0, 1.0, 0.0], 10, cloth());
    });
    k.hers(rest, Hers::Coat);
    // ---- four in front and four behind, from the shoulders down; the hem swings out
    for i in 0..CUTS {
        let front = i < 4;
        let a = -0.165 + 0.110 * (i % 4) as f32;
        let z = if front { -0.058f32 } else { 0.058 };
        let (top, low, hem) = (-0.095f32, -0.52f32, -0.92f32);
        let b = k.part(&format!("coat.{i}"), PEG, |k| {
            let (w0, w1) = (0.0555f32, 0.0680);
            let c = a * 1.22;
            let q = |x: f32, y: f32, z: f32| v(x, y, z);
            for (o, m) in [(if front { -0.004f32 } else { 0.004 }, cloth())] {
                let s = if front { Vec3::NEG_Z } else { Vec3::Z };
                k.quad([q(a - w0, top, z + o), q(a + w0, top, z + o), q(a * 1.06 + w0, low, z * 1.15 + o), q(a * 1.06 - w0, low, z * 1.15 + o)], Some(s), m);
                k.quad([q(a * 1.06 - w0, low, z * 1.15 + o), q(a * 1.06 + w0, low, z * 1.15 + o), q(c + w1, hem, z * 1.45 + o), q(c - w1, hem, z * 1.45 + o)], Some(s), m);
            }
            // (the fifth that is laid on has a pocket: it is one of those in front)
            if i == 2 { k.cube([a * 1.10, -0.60, z * 1.22 - 0.010], [0.098, 0.120, 0.010], cloth().lit(0.90)); k.cube([a * 1.10, -0.545, z * 1.22 - 0.016], [0.106, 0.026, 0.008], cloth().lit(0.80)); }
        });
        k.hers(b, Hers::Coat);
    }
    for j in 0..5 { k.part(&format!("fast{j}"), (p + v(0.006, -0.17 - 0.135 * j as f32, -0.072 - 0.004 * j as f32)).into(), |k| button(k, brass, 1.0)); }
    // ---- the same eight, laid over ribs
    let up = |r: f32| -0.235 * (r / WIDE).powi(2) * WIDE;
    // ---- the ribs, on a stick; and what goes over them
    k.part("frame", TOP, |k| {
        k.tube([0.0, 0.055, 0.0], [0.0, HORSE[1] - TOP[1] + 0.02, 0.0], 0.0085, 7, S::STEEL);
        k.lathe([0.0, -0.022, 0.0], [0.0, 1.0, 0.0], &[[0.016, 0.0], [0.024, 0.010], [0.020, 0.026]], 8, brass);
        k.lathe([0.0, -0.270, 0.0], [0.0, 1.0, 0.0], &[[0.014, 0.0], [0.021, 0.010], [0.014, 0.030]], 8, brass);
        for i in 0..CUTS {
            let a = (i as f32 + 0.5) / CUTS as f32 * TAU;
            let d = v(-a.sin(), 0.0, -a.cos());
            let at = |r: f32| d * r + Vec3::Y * (up(r) - 0.008);
            k.gut(&[(at(0.012), 0.0046), (at(0.24), 0.0042), (at(0.43), 0.0036), (at(WIDE), 0.0024)], 4, S::STEEL);
            k.tube((Vec3::Y * -0.255 + d * 0.015).into(), (at(0.27)).into(), 0.0030, 4, S::STEEL);
        }
    });
    for i in 0..CUTS {
        let face = |k: &mut Bench, m: Stuff, o: f32| {
            let half = TAU / CUTS as f32 * 0.5;
            let at = |r: f32, u: f32| { let a = half * u * 1.01; let sag = 0.018 * (1.0 - u * u) * (r / WIDE); v(-a.sin() * r, up(r) - sag + o, -a.cos() * r) };
            for (r0, r1) in [(0.012f32, 0.20f32), (0.20, 0.40), (0.40, WIDE)] {
                let edge = if r1 >= WIDE { 0.965f32 } else { 1.0 };
                for (u0, u1) in [(-1.0f32, 0.0f32), (0.0, 1.0)] { let e = |u: f32| if u.abs() < 0.5 { edge } else { 1.0 }; k.quad([at(r0, u0), at(r0, u1), at(r1 * e(u1), u1), at(r1 * e(u0), u0)], Some(if o > 0.0 { Vec3::Y } else { Vec3::NEG_Y }), m); }
            }
        };
        let g = k.part(&format!("gore{i}"), TOP, |k| {
            face(k, cloth(), 0.004);
            if i == 4 { let z = -0.36f32; k.cube_r([0.0, up(0.36) + 0.010, z], [0.120, 0.010, 0.120], [20.0, 0.0, 0.0], cloth().lit(0.90)); k.cube_r([0.0, up(0.31) + 0.017, z + 0.058], [0.128, 0.010, 0.026], [18.0, 0.0, 0.0], cloth().lit(0.80)); }
        });
        k.hers(g, Hers::Coat);
        let l = k.on(g, |k| k.part(&format!("gore{i}.in"), [0.0; 3], |k| face(k, cloth(), -0.001)));
        k.hers(l, Hers::Lining);
    }
    // ---- the ribs, on a stick
    for i in 0..CUTS { let a = (i as f32 + 0.5) / CUTS as f32 * TAU; let d = v(-a.sin(), 0.0, -a.cos()); k.part_r(&format!("button{i}"), (Vec3::from(TOP) + d * (WIDE - 0.018) + Vec3::Y * (up(WIDE - 0.018) + 0.010)).into(), [0.0, a.to_degrees(), 0.0], |k| k.turned([0.0; 3], [66.0, 0.0, 0.0], |k| button(k, brass, 1.0))); }
    let _ = black;
}
fn button(k: &mut Bench, m: Stuff, g: f32) {
    k.lathe([0.0, 0.0, 0.002], [0.0, 0.0, -1.0], &[[0.015 * g, 0.0], [0.016 * g, 0.004], [0.010 * g, 0.006]], 9, m);
}

/// Everything else it makes: straps, a saddle, a stem, a cap, baskets, a net, a bag; stitches, turns of cord.
fn small(k: &mut Bench, brass: Stuff, black: bool, variant: u8) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let (tan, dark) = (leather(black, false), leather(black, true));
    let b = Vec3::from(BENCH);
    // ---- four straps. Each is two ends: the one has a buckle with a pin, the other has holes, and goes through it
    for i in 0..4 {
        let o = b + v(-0.30 + 0.09 * i as f32, 0.010, -0.10);
        let s = k.part(&format!("strap{i}"), o.into(), |k| {
            k.cube([-0.090, 0.0, 0.0], [0.180, 0.0070, 0.036], dark);
            // the buckle: a frame round nothing
            for z in [-0.0235f32, 0.0235] { k.tube([-0.004, 0.004, z], [0.042, 0.004, z], 0.0040, 5, brass); }
            for x in [-0.004f32, 0.042] { k.tube([x, 0.004, -0.0235], [x, 0.004, 0.0235], 0.0040, 5, brass); }
        });
        k.on(s, |k| {
            k.part(&format!("pin{i}"), [0.0, 0.005, 0.0], |k| { k.tube([0.0; 3], [0.045, 0.0, 0.0], 0.0030, 5, S::STEEL); });
            k.part(&format!("tongue{i}"), [0.018, 0.001, 0.0], |k| { k.cube([0.085, 0.0, 0.0], [0.170, 0.0060, 0.032], tan); k.taper([-0.022, 0.0, 0.0], [0.004, 0.012], [-0.022, 0.0001, 0.0], [0.004, 0.012], tan); k.cube([-0.014, 0.0, 0.0], [0.030, 0.0056, 0.024], tan); for j in 0..4 { k.cube([0.004 + 0.022 * j as f32, 0.0034, 0.0], [0.005, 0.0008, 0.005], S::RUBBER.lit(0.3)); } });
        });
    }
    // ---- a saddle; a stem with a ring in two halves, that shuts; leather for two grips
    k.part("seat", (b + v(0.02, 0.060, 0.02)).into(), |k| {
        k.loft(&[([0.0, 0.0, 0.140], [0.205, 0.050], 2.6), ([0.0, 0.012, 0.070], [0.220, 0.060], 2.6), ([0.0, 0.002, -0.020], [0.120, 0.052], 2.6), ([0.0, 0.0, -0.110], [0.060, 0.042], 2.4), ([0.0, -0.008, -0.140], [0.036, 0.030], 2.2)], [0.0, 0.0, 1.0], 11, tan);
        for x in [-0.055f32, 0.055] { k.coil([x, -0.075, 0.095], [x, -0.012, 0.095], 0.016, 5); }
        k.gut(&[(v(-0.055, -0.080, 0.095), 0.006), (v(0.0, -0.086, 0.0), 0.007), (v(0.0, -0.030, -0.105), 0.006)], 5, S::STEEL);
    });
    k.part("stem", (b + v(0.24, 0.0, -0.14)).into(), |k| {
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.080, 0.0], [0.080, 0.012], [0.036, 0.030], [0.022, 0.060]], 11, S::BLACK_IRON);
        k.tube([0.0, 0.05, 0.0], [0.0, 0.232, 0.0], 0.0185, 9, S::ROD);
        k.lathe([0.0, 0.215, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.058, 0.018], [0.088, 0.030], [0.090, 0.038]], 14, brass);
        // two grips, to either side, and a small lamp ahead
        for x in [-1.0f32, 1.0] { k.gut(&[(v(0.0, 0.165, 0.0), 0.012), (v(x * 0.14, 0.180, 0.030), 0.011), (v(x * 0.27, 0.160, 0.085), 0.011)], 6, S::STEEL); k.tube([x * 0.215, 0.170, 0.066], [x * 0.285, 0.156, 0.094], 0.0165, 8, dark); }
        k.part("headlamp", [0.0, 0.120, -0.040], |k| { k.lathe([0.0, 0.0, 0.020], [0.0, 0.0, -1.0], &[[0.022, 0.0], [0.040, 0.026], [0.043, 0.056]], 11, brass); k.lathe([0.0, 0.0, -0.034], [0.0, 0.0, -1.0], &[[0.040, 0.0], [0.030, 0.008], [0.008, 0.012]], 10, if black { S::LAMP_COLD } else { S::LAMP_AMBER }); });
        for (n, x) in [("half.l", -1.0f32), ("half.r", 1.0)] {
            // (one half of a ring each, on a hinge at the back)
            k.part(n, [x * 0.010, 0.262, 0.086], |k| { let p: Vec<P3> = (0..=8).map(|i| { let a = i as f32 / 8.0 * PI; [x * (a.sin() * 0.086 - 0.010), 0.0, a.cos() * 0.086 - 0.086] }).collect(); k.pipe(&p, 0.0105, 6, S::STEEL); k.cube([x * -0.004, 0.0, -0.176], [0.012, 0.026, 0.014], brass); });
        }
    });
    for i in 0..2 { k.part(&format!("tyre{i}"), (b + v(-0.05 + 0.1 * i as f32, 0.02, 0.10)).into(), |k| { let p: Vec<P3> = (0..=20).map(|j| { let a = j as f32 / 20.0 * TAU; [a.sin() * 0.352, a.cos() * 0.352, 0.0] }).collect(); k.pipe(&p, 0.019, 6, S::RUBBER); for j in 0..3 { let a = j as f32 / 3.0 * TAU + 0.6; k.beam([0.0; 3], [a.sin() * 0.338, a.cos() * 0.338, 0.0], 0.010, 0.010, S::STEEL); } }); }
    // ---- a cap of leather, on a block as large as a head
    k.part("block", (b + v(-0.28, 0.12, 0.10)).into(), |k| { k.loft(&[([0.0, -0.13, 0.0], [0.16, 0.18], 2.2), ([0.0, -0.02, 0.0], [0.215, 0.255], 2.1), ([0.0, 0.090, 0.0], [0.180, 0.215], 2.0), ([0.0, 0.130, 0.0], [0.060, 0.070], 2.0)], [0.0, 1.0, 0.0], 13, Stuff::new([0x3A2616, 0x553A22, 0x735132, 0x8F6A44, 0xAA8659, 0xC6A578], Weave::Brushed).run(0.2).polish(0.25)); });
    k.part("cap", (b + v(-0.28, 0.12, 0.10)).into(), |k| {
        k.loft(&[([0.0, -0.030, 0.0], [0.229, 0.269], 2.1), ([0.0, 0.050, 0.0], [0.222, 0.262], 2.1), ([0.0, 0.104, 0.0], [0.176, 0.210], 2.0), ([0.0, 0.142, 0.0], [0.060, 0.070], 2.0)], [0.0, 1.0, 0.0], 13, tan);
        k.beam([0.0, 0.140, -0.02], [0.0, 0.140, 0.02], 0.010, 0.010, dark);
        k.gut(&[(v(0.0, 0.062, -0.134), 0.006), (v(0.0, 0.122, -0.080), 0.006), (v(0.0, 0.148, 0.0), 0.006), (v(0.0, 0.122, 0.080), 0.006), (v(0.0, 0.062, 0.134), 0.006)], 4, dark);
    });
    for i in 0..2 { k.part(&format!("rivet{i}"), (b + v(-0.40, 0.02, 0.0)).into(), |k| { k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.012, 0.0], [0.011, 0.006], [0.004, 0.010]], 8, brass); }); }
    // ---- two baskets of wire with a lid each
    for i in 0..2 {
        let q = k.part(&format!("basket{i}"), [BENCH[0] - 0.22 + 0.42 * i as f32, 0.62, BENCH[2]], |k| {
            let ring = |r: f32, y: f32| -> Vec<P3> { (0..=12).map(|j| { let a = j as f32 / 12.0 * TAU; [a.cos() * r, y, a.sin() * r * 0.72] }).collect() };
            for (r, y) in [(0.115f32, -0.150f32), (0.145, -0.030), (0.160, 0.100)] { k.pipe(&ring(r, y), 0.0055, 5, S::STEEL); }
            for j in 0..12 { let a = j as f32 / 12.0 * TAU; k.pipe(&[[a.cos() * 0.115, -0.150, a.sin() * 0.115 * 0.72], [a.cos() * 0.145, -0.030, a.sin() * 0.145 * 0.72], [a.cos() * 0.160, 0.100, a.sin() * 0.160 * 0.72]], 0.0030, 4, S::STEEL); }
            for j in 0..3 { let c = -0.07 + 0.07 * j as f32; k.beam([-0.105, -0.150, c], [0.105, -0.150, c], 0.005, 0.005, S::STEEL); }
            k.gut(&[(v(-0.05, 0.100, 0.115), 0.010), (v(-0.05, 0.170, 0.150), 0.010), (v(-0.05, 0.200, 0.215), 0.009)], 5, dark);
            k.gut(&[(v(0.05, 0.100, 0.115), 0.010), (v(0.05, 0.170, 0.150), 0.010), (v(0.05, 0.200, 0.215), 0.009)], 5, dark);
        });
        k.on(q, |k| k.part(&format!("cover{i}"), [0.0, 0.106, 0.116], |k| { let wicker = Stuff::new([0x4E381C, 0x6E512B, 0x8E6E3F, 0xAC8A55, 0xC6A670, 0xDCC292], Weave::Coil).run(0.15).polish(0.05); k.loft(&[([0.0, 0.0, -0.116], [0.316, 0.230], 2.0), ([0.0, 0.010, -0.116], [0.322, 0.236], 2.0), ([0.0, 0.028, -0.116], [0.190, 0.138], 2.0), ([0.0, 0.036, -0.116], [0.030, 0.022], 2.0)], [0.0, 1.0, 0.0], 14, wicker); for j in 0..6 { let a = (j as f32 + 0.5) / 6.0 * TAU; k.gut(&[(v(0.0, 0.037, -0.116), 0.0045), (v(a.sin() * 0.095, 0.030, -0.116 + a.cos() * 0.069), 0.0045), (v(a.sin() * 0.158, 0.010, -0.116 + a.cos() * 0.115), 0.0045)], 4, dark); } k.tube([-0.045, 0.0, 0.0], [0.045, 0.0, 0.0], 0.008, 6, brass); k.lathe([0.0, 0.004, -0.218], [0.0, 0.0, -1.0], &[[0.014, 0.0], [0.016, 0.006], [0.008, 0.012]], 8, brass); }));
    }
    // ---- a net, of the colour of what it is tied over; it goes over the top and the back of a head, and not a finger's breadth further
    // (it is kept on a head of wire)
    let wire = b + v(0.10, 0.0, 0.235);
    k.lathe(wire.into(), [0.0, 1.0, 0.0], &[[0.070, 0.0], [0.066, 0.010], [0.014, 0.020]], 10, S::IRON);
    k.tube(wire.into(), (wire + Vec3::Y * 0.330).into(), 0.007, 5, S::STEEL);
    { let ring: Vec<P3> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; (wire + v(a.sin() * 0.164, 0.176, a.cos() * 0.140)).into() }).collect(); k.pipe(&ring, 0.005, 5, S::STEEL); }
    for x in [-0.164f32, 0.164] { k.gut(&[(wire + v(x, 0.176, 0.0), 0.005), (wire + v(x * 0.6, 0.285, 0.0), 0.005), (wire + v(0.0, 0.322, 0.0), 0.005)], 5, S::STEEL); }
    let net = k.part("net", (b + v(0.10, 0.02, 0.22)).into(), |k| {
        let on = |a: f32, e: f32| { let r = 0.172f32; v(a.sin() * e.cos() * r, 0.150 + e.sin() * r * 0.92, 0.012 + a.cos() * e.cos() * r * 0.86) };
        for i in 0..7 { let a = (i as f32 / 6.0 - 0.5) * 3.5; k.gut(&(0..5).map(|j| (on(a, 0.05 + 1.50 * j as f32 / 4.0), 0.0034)).collect::<Vec<_>>(), 4, cloth()); }
        for e in [0.12f32, 0.55, 0.95] { k.gut(&(0..9).map(|j| (on((j as f32 / 8.0 - 0.5) * 3.5, e), 0.0034)).collect::<Vec<_>>(), 4, cloth()); }
    });
    k.hers(net, Hers::Hair);
    // ---- a bag, six dressings, a chart on a hook
    let bag = k.part("bag", (b + v(0.02, 0.10, 0.0)).into(), |k| {
        for (c, s) in [([0.0, -0.095, 0.0], [0.300, 0.014, 0.130]), ([0.0, 0.0, 0.062], [0.300, 0.190, 0.012]), ([0.0, -0.010, -0.062], [0.300, 0.170, 0.012]), ([-0.146, -0.005, 0.0], [0.012, 0.180, 0.124]), ([0.146, -0.005, 0.0], [0.012, 0.180, 0.124])] { k.cube(c, s, tan); }
        for x in [-0.09f32, 0.09] { k.cube([x, -0.020, -0.070], [0.024, 0.150, 0.006], dark); }
        k.cube([0.0, 0.010, -0.070], [0.070, 0.070, 0.005], S::ENAMEL);
        k.cube([0.0, 0.010, -0.0735], [0.046, 0.014, 0.003], S::ENAMEL_RED);
        k.cube([0.0, 0.010, -0.0735], [0.014, 0.046, 0.003], S::ENAMEL_RED);
    });
    k.on(bag, |k| { k.part("flap", [0.0, 0.092, 0.062], |k| { k.cube([0.0, 0.004, -0.066], [0.304, 0.012, 0.136], tan); k.cube([0.0, -0.036, -0.134], [0.304, 0.086, 0.010], tan); k.lathe([0.0, -0.060, -0.139], [0.0, 0.0, -1.0], &[[0.013, 0.0], [0.014, 0.006], [0.006, 0.010]], 8, brass); }); });
    for i in 0..6 { k.part(&format!("dressing{i}"), (b + v(0.12 + 0.050 * (i % 3) as f32, 0.022 + 0.040 * (i / 3) as f32, 0.10)).into(), |k| { k.lathe([0.0, 0.0, -0.040], [0.0, 0.0, 1.0], &[[0.020, 0.0], [0.022, 0.004], [0.022, 0.076], [0.020, 0.080]], 9, S::ENAMEL); k.tube([0.0, 0.0, -0.012], [0.0, 0.0, 0.012], 0.0226, 9, S::ENAMEL_RED); }); }
    k.part("chart", (b + v(0.36, 0.02, -0.12)).into(), |k| { k.cube([0.0, -0.075, 0.0], [0.105, 0.150, 0.004], S::ENAMEL).draw(F::Front, |t, _| { let ink = [30, 32, 40, 255]; let red = [170, 40, 30, 255]; for a in 1..t.w - 1 { let y = t.h / 2 - ((a as f32 * 1.1).sin() * t.h as f32 * 0.22) as i32; t.put(a, y, if a > t.w * 2 / 3 { red } else { ink }); } for a in 1..t.w - 1 { t.put(a, 1, ink); } }); k.gut(&[(v(0.0, 0.000, 0.0), 0.0035), (v(0.0, 0.020, 0.0), 0.0035), (v(0.0, 0.026, 0.012), 0.0035), (v(0.0, 0.014, 0.018), 0.0035)], 5, S::STEEL); });
    // ---- a pouch, a sleeve of leather for a grip, a cell, an oil can
    k.part("pouch", (b + v(-0.14, 0.05, 0.05)).into(), |k| { k.loft(&[([0.0, -0.045, 0.0], [0.080, 0.036], 3.0), ([0.0, 0.010, 0.0], [0.092, 0.044], 3.0), ([0.0, 0.045, 0.0], [0.086, 0.036], 3.0)], [0.0, 1.0, 0.0], 9, dark); k.cube([0.0, 0.028, -0.024], [0.088, 0.036, 0.007], tan); button_at(k, [0.0, 0.016, -0.029], brass); });
    k.part("sleeve", (b + v(0.16, 0.03, -0.06)).into(), |k| { k.tube([0.0, -0.090, 0.0], [0.0, 0.090, 0.0], 0.0290, 9, tan); });
    k.part("cell", (b + v(0.38, 0.060, 0.21)).into(), |k| cell(k, brass, black));
    k.part("can", (b + v(-0.36, 0.0, -0.05)).into(), |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.050, 0.0], [0.050, 0.050], [0.016, 0.085], [0.012, 0.100]], 11, if variant == 1 { S::ENAMEL_RED } else { S::COPPER }); k.gut(&[(v(0.0, 0.095, 0.0), 0.0075), (v(0.0, 0.150, -0.030), 0.0050), (v(0.0, 0.205, -0.085), 0.0025)], 6, S::COPPER); });
    // ---- stitches, and turns of cord in the colour of her hair
    let wax = Stuff::new([0x8A7C5C, 0xA69671, 0xBCAC86, 0xD0C29C, 0xE2D6B4, 0xF2EACE], Weave::Cast).run(0.0).polish(0.1);
    for i in 0..STITCHES { k.part(&format!("stitch{i}"), (b + v(0.0, 0.01, 0.0)).into(), |k| { k.cube([0.0, 0.0022, 0.0], [0.0120, 0.0040, 0.0036], wax); }); }
    for i in 0..TURNS { let t = k.part(&format!("turn{i}"), (b + v(0.0, 0.01, 0.0)).into(), |k| { let p: Vec<P3> = (0..=9).map(|j| { let a = j as f32 / 9.0 * TAU; [a.cos() * 0.0310, 0.004 * (a / TAU - 0.5), a.sin() * 0.0310] }).collect(); k.pipe(&p, 0.0042, 4, cloth()); }); k.hers(t, Hers::Hair); }
}
fn button_at(k: &mut Bench, at: P3, m: Stuff) {
    k.moved(at, |k| button(k, m, 0.8));
}

/// The mantis: four thin legs that stand round the horse, a body that goes up behind and comes over it, a head like a wedge with two eyes, two reels; hides on its back where others have wings.
fn mantis(k: &mut Bench, bone: Stuff, iron: Stuff, brass: Stuff, black: bool) -> Id {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let shell = if black { Stuff::new([0x181A1F, 0x262A31, 0x383E48, 0x4E5662, 0x6A7482, 0x92A0AE], Weave::Cast).rust(0.06, 6.0).run(0.3).polish(0.55) } else { Stuff::new([0x2A2A1A, 0x3E3F28, 0x545638, 0x6B6E4A, 0x858960, 0xA5A97E], Weave::Cast).rust(0.10, 6.0).run(0.4).polish(0.25) };
    // ---- it stands on four
    for (x, knee, foot) in [(-1.0f32, v(0.86, 2.02, 1.62), v(0.92, 0.02, 1.78)), (1.0, v(0.86, 2.02, 1.62), v(0.92, 0.02, 1.78)), (-1.0, v(0.98, 1.84, 0.92), v(0.88, 0.02, 0.98)), (1.0, v(0.98, 1.84, 0.92), v(0.88, 0.02, 0.98))] {
        let g = |p: Vec3| p * v(x, 1.0, 1.0);
        let hip = v(x * 0.13, 1.66, if knee.z > 1.2 { 1.46 } else { 1.28 });
        k.gut(&[(hip, 0.050), (hip.lerp(g(knee), 0.5) + v(0.0, 0.05, 0.0), 0.034), (g(knee), 0.036)], 7, bone);
        k.gut(&[(g(knee), 0.036), (g(knee).lerp(g(foot), 0.45) + v(x * 0.05, 0.0, 0.0), 0.021), (g(foot) + v(0.0, 0.10, 0.0), 0.019)], 6, iron);
        k.gut(&[(g(foot) + v(0.0, 0.10, 0.0), 0.020), (g(foot) + v(x * 0.05, 0.03, -0.05), 0.014), (g(foot) + v(x * 0.09, 0.012, -0.12), 0.005)], 5, iron);
        k.tube((g(knee) - Vec3::Z * 0.030).into(), (g(knee) + Vec3::Z * 0.030).into(), 0.040, 8, S::STEEL);
        for j in 0..5 { let u = 0.12 + 0.14 * j as f32; let p = g(knee).lerp(g(foot), u) + v(x * 0.05 * (u * 2.2).min(1.0), 0.0, 0.0); k.cone(p.into(), (p + v(x * 0.02, -0.03, -0.055)).into(), 0.0055, 0.001, 4, iron); }
        k.block([foot.x * x, 0.0, foot.z], [0.12, 1.9, 0.14]);
    }
    let b = k.bone("body", [0.0, 1.66, 1.36]);
    let here = Affine3A::from_translation(-v(0.0, 1.66, 1.36));
    k.on(b, |k| {
        k.within(here, |k| {
            // ---- behind: in rings, and its end turned up
            let path = [(v(0.0, 1.64, 1.30), 0.150f32), (v(0.0, 1.62, 1.50), 0.225), (v(0.0, 1.60, 1.72), 0.245), (v(0.0, 1.66, 1.92), 0.185), (v(0.0, 1.80, 2.05), 0.095)];
            for i in 0..4 { let ((a, ra), (c, rc)) = (path[i], path[i + 1]); k.gut(&[(a, ra * 0.92), (a.lerp(c, 0.15), ra * 1.03), (a.lerp(c, 0.88), rc * 1.02), (c, rc * 0.88)], 11, if i % 2 == 0 { shell } else { shell.lit(0.8) }); }
            // ---- hides, over that: three, of different beasts
            for (i, (x, m)) in [(-0.19f32, leather(black, false)), (0.17, leather(black, true)), (0.0, leather(black, true).lit(1.25))].into_iter().enumerate() {
                let o = 0.02 * i as f32;
                k.loft(&[([x, 1.52 + o, 1.40 + o], [0.20, 0.016], 3.0), ([x * 1.05, 1.72 + o, 1.54 + o], [0.30, 0.020], 3.0), ([x * 1.15, 1.80 + o, 1.74 + o], [0.34, 0.020], 3.0), ([x * 1.35, 1.40 + o, 2.02 + o], [0.30, 0.016], 3.0), ([x * 1.45, 1.02 + o, 2.04 + o], [0.18, 0.012], 2.6)], [0.0, -0.35, 1.0], 8, m);
            }
            // ---- in front: long and thin, from there up and over the horse
            k.gut(&[(v(0.0, 1.64, 1.34), 0.165), (v(0.0, 1.84, 1.24), 0.125), (v(0.0, 2.16, 1.06), 0.104), (v(0.0, 2.38, 0.94), 0.150), (v(0.0, 2.56, 0.85), 0.128), (v(0.0, 2.66, 0.80), 0.080)], 11, shell);
            // (two ridges down the front of it, with teeth)
            for x in [-1.0f32, 1.0] { k.gut(&[(v(x * 0.10, 1.76, 1.17), 0.010), (v(x * 0.105, 2.10, 0.99), 0.017), (v(x * 0.135, 2.36, 0.83), 0.020), (v(x * 0.09, 2.56, 0.75), 0.010)], 5, bone); for j in 0..5 { let y = 1.90 + 0.11 * j as f32; let z = 1.10 - 0.50 * (y - 1.90); k.cone([x * 0.112, y, z], [x * 0.135, y - 0.018, z - 0.050], 0.012, 0.002, 4, bone); } }
            k.spine(&[v(0.0, 1.86, 1.36).into(), v(0.0, 2.20, 1.17).into(), v(0.0, 2.50, 1.02).into()], [0.0, 0.5, 0.9], 0.18, 0.12, bone);
            for x in [-1.0f32, 1.0] { k.gut(&[(v(x * 0.05, 1.80, 1.18), 0.010), (v(x * 0.08, 2.14, 0.98), 0.018), (v(x * 0.05, 2.46, 0.82), 0.010)], 5, S::SINEW_DARK); }
            for x in [-1.0f32, 1.0] { let p = Vec3::from(BREAST) * v(x, 1.0, 1.0); k.gut(&[(v(x * 0.04, 2.36, 0.92), 0.070), (p, 0.064)], 8, iron); }
            let p = Vec3::from(SHOULDER);
            k.gut(&[(v(-0.05, 2.44, 0.98), 0.062), (v(-0.22, 2.58, 1.14), 0.050), (p + v(0.0, 0.06, 0.0), 0.080)], 8, iron);
            // ---- two reels behind its head
            k.gut(&[(v(0.0, 2.60, 0.92), 0.034), (v(0.0, 2.84, 1.06), 0.026), (v(0.0, REELS[1], REELS[2]), 0.030)], 7, iron);
            k.tube([-0.300, REELS[1], REELS[2]], [0.300, REELS[1], REELS[2]], 0.012, 7, S::ROD);
        });
        for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
            let q = k.within(here, |k| k.bone(&format!("reel{i}"), [x * REELS[0], REELS[1], REELS[2]]));
            k.on(q, |k| { for c in [-0.075f32, 0.075] { k.tube([c - 0.006, 0.0, 0.0], [c + 0.006, 0.0, 0.0], 0.150, 14, if black { S::PLATE_DARK } else { S::BRASS.rust(0.05, 4.0) }); for j in 0..5 { let a = j as f32 / 5.0 * TAU; k.tube([c - 0.008, a.cos() * 0.090, a.sin() * 0.090], [c + 0.008, a.cos() * 0.090, a.sin() * 0.090], 0.020, 6, S::RUBBER.lit(0.6)); } } });
            let w = k.on(q, |k| k.part(&format!("wound{i}"), [0.0; 3], |k| { k.tube([-0.068, 0.0, 0.0], [0.068, 0.0, 0.0], 0.108, 13, if i == 0 { S::COIL.dyed(0xCDBF98, 0.85) } else { Stuff::new([0x8C8C8C, 0xA6A6A6, 0xBCBCBC, 0xCECECE, 0xDEDEDE, 0xF0F0F0], Weave::Coil).run(0.0).polish(0.15) }); }));
            if i == 1 { k.hers(w, Hers::Hair); }
        }
        // ---- the head: a wedge, and at its upper corners two eyes as large as saucers
        let q = k.within(here, |k| k.bone("head", [0.0, 2.68, 0.76]));
        k.on(q, |k| {
            k.gut(&[(v(0.0, -0.06, 0.06), 0.060), (v(0.0, 0.01, 0.0), 0.054)], 8, S::GULLET);
            k.loft(&[([0.0, 0.215, -0.030], [0.32, 0.12], 2.2), ([0.0, 0.140, -0.070], [0.40, 0.19], 2.4), ([0.0, 0.020, -0.105], [0.27, 0.17], 2.4), ([0.0, -0.120, -0.140], [0.115, 0.105], 2.4), ([0.0, -0.195, -0.155], [0.045, 0.050], 2.0)], [0.0, 1.0, 0.0], 12, shell);
            k.gut(&[(v(0.0, 0.215, -0.080), 0.010), (v(0.0, 0.10, -0.168), 0.013), (v(0.0, -0.08, -0.192), 0.009)], 5, bone);
            for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
                k.lathe([x * 0.165, 0.150, -0.072], [x * 0.80, 0.25, -0.55], &[[0.088, -0.022], [0.112, -0.010], [0.108, 0.012]], 13, brass);
                k.part(&format!("eye{i}"), [x * 0.182, 0.155, -0.085], |k| { k.lathe([0.0; 3], [x * 0.80, 0.25, -0.55], &[[0.090, -0.030], [0.104, 0.0], [0.092, 0.040], [0.054, 0.068], [0.012, 0.080]], 13, S::GLASS.lit(1.4)); k.lathe([0.0; 3], [x * 0.62, 0.10, -0.78], &[[0.024, 0.052], [0.022, 0.086], [0.005, 0.092]], 8, if black { S::LAMP_COLD } else { S::LAMP_AMBER }); });
                k.gut(&[(v(x * 0.045, 0.205, -0.070), 0.011), (v(x * 0.115, 0.42, -0.15), 0.0075), (v(x * 0.270, 0.52, -0.40), 0.0028)], 5, iron);
            }
            // (needles, in a row, where others have a mouth)
            for i in 0..7 { let x = -0.042 + 0.014 * i as f32; k.tube([x, -0.130, -0.186], [x * 1.4, -0.250, -0.235 - 0.006 * (i % 2) as f32], 0.0028, 4, S::BLADE); }
        });
        // ---- a padded hand
        k.bare = true;
        let foot = Vec3::from(SHOULDER) - v(0.0, 1.66, 1.36);
        let a = k.arm("hand", foot.into(), [180.0, 0.0, 0.0], LONG, Manner::Bone, Tool::Hand(HAND));
        let tool = k.arms[a].tool;
        k.on(tool, |k| { let h = HAND; k.loft(&[([0.0, -h * 0.38, 0.034], [h * 0.46, 0.036], 2.6), ([0.0, -h * 0.58, 0.038], [h * 0.54, 0.048], 2.6), ([0.0, -h * 0.78, 0.032], [h * 0.46, 0.032], 2.6)], [0.0, -1.0, 0.0], 8, cradle::felt(black).rust(0.0, 1.0)); });
        let (at, way) = hand_at_rest();
        let inv = k.rest_of(k.arms[a].foot).inverse();
        k.at_home(a, inv.transform_point3(at).into(), inv.transform_vector3(way).into());
        k.bare = false;
    });
    b
}

/// Its forelegs, that are folded before its breast as long as there is nothing there: two awls, and a thread from each reel to its awl.
fn awls(k: &mut Bench, body: Id, iron: Stuff, brass: Stuff) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    k.on(body, |k| {
        k.bare = true;
        // ---- two awls
        for (n, x) in [("l", -1.0f32), ("r", 1.0)] {
            let foot = Vec3::from(BREAST) * v(x, 1.0, 1.0) - v(0.0, 1.66, 1.36);
            let a = k.arm(n, foot.into(), [180.0, 0.0, 0.0], FORE, Manner::Insect, Tool::Bare(AWL));
            let tool = k.arms[a].tool;
            k.on(tool, |k| {
                k.gut(&[(v(0.0, 0.02, 0.0), 0.024), (v(0.0, -0.05, 0.004), 0.030), (v(0.0, -0.105, 0.0), 0.022)], 8, iron);
                k.lathe([0.0, -0.100, 0.0], [0.0, -1.0, 0.0], &[[0.020, 0.0], [0.022, 0.010], [0.013, 0.024]], 8, brass);
                k.gut(&[(v(0.0, -0.115, 0.0), 0.0100), (v(0.0, -0.200, 0.010), 0.0070), (v(0.0, -0.270, 0.008), 0.0042), (v(0.0, -AWL, 0.0), 0.0008)], 6, S::BLADE);
                // spurs along its inner side, as such a leg has them
                for j in 0..3 { k.cone([0.0, -0.005 - 0.034 * j as f32, -0.022], [0.0, -0.022 - 0.034 * j as f32, -0.052], 0.006, 0.001, 4, iron); }
            });
            let (at, way) = at_rest(x);
            let inv = k.rest_of(k.arms[a].foot).inverse();
            k.at_home(a, inv.transform_point3(at).into(), inv.transform_vector3(way).into());
        }
        k.bare = false;
    });
    // ---- a thread from each reel to its awl
    for (i, (n, a)) in [("thread.l", "l"), ("thread.r", "r")].into_iter().enumerate() {
        // (it leaves the reel always at the same place, however far that has turned: so it goes by what the reel turns in)
        let (from, leaves) = { let q = k.bones.iter().rev().find(|q| q.name == format!("reel{i}")).expect("it has just been made"); (q.on, q.rest) };
        let tool = k.arms.iter().find(|q| q.name == a).expect("it has just been made").tool;
        const N: usize = 9;
        let long = 1.80f32;
        let one = long / N as f32;
        let m = if i == 0 { Stuff::new([0x8A7C5C, 0xA69671, 0xBCAC86, 0xD0C29C, 0xE2D6B4, 0xF2EACE], Weave::Cast).run(0.0).polish(0.1) } else { cloth() };
        let ids: Vec<Id> = (0..N).map(|j| { let q = k.free_bone(format!("{n}.{j}")); k.on(q, |k| { k.tube([0.0, -one * 0.54, 0.0], [0.0, one * 0.54, 0.0], 0.0020, 3, m); }); if i == 1 { k.hers(q, Hers::Hair); } q }).collect();
        k.joins.push(Join::Cord(Cord { links: ids, a: (from, leaves.transform_point3(v(0.0, 0.0, -0.110)), leaves.transform_vector3(v(0.0, 0.0, -1.0))), b: (tool, v(0.0, -0.215, 0.012), v(0.0, 1.0, 0.0)), long, stiff: 0.0, hang: 0.35, chain: false, live: 0.003 }));
    }
}

// ------------------------------------------------------------------------------------------------ what it does by itself

const REACHES: [P3; 2] = [[-1.6, 0.9, -1.7], [1.6, 3.0, 0.3]];
const ACT: f32 = 20.9;
/// The parts that are there only while something is being made.
pub fn hidden(rig: &Rig) -> Vec<Id> {
    let mut v: Vec<Id> = ["seat", "stem", "tyre0", "tyre1", "cap", "rivet0", "rivet1", "basket0", "basket1", "net", "bag", "chart", "sleeve", "frame"].iter().map(|n| rig.bone(n)).collect();
    v.extend((0..4).map(|i| rig.bone(&format!("strap{i}"))));
    v.extend((0..CUTS).flat_map(|i| [rig.bone(&format!("gore{i}")), rig.bone(&format!("button{i}"))]));
    v.extend((0..STITCHES).map(|i| rig.bone(&format!("stitch{i}"))));
    v.extend((0..TURNS).map(|i| rig.bone(&format!("turn{i}"))));
    v
}
/// The coat, whole: it hangs there only for whoever it is taken from.
pub fn coat_of(rig: &Rig) -> Vec<Id> {
    let mut v = vec![rig.bone("coat")];
    v.extend((0..CUTS).map(|i| rig.bone(&format!("coat.{i}"))));
    v.extend((0..5).map(|i| rig.bone(&format!("fast{i}"))));
    v
}

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, REACHES);
    let b = |x: &str| rig.bone(x);
    let s = n.seed as u64;
    let (c, own) = (n.clock, idle(n));
    // ---- it sways from side to side, as they do, so that one takes it for a branch
    let sway = (c * TAU / 5.7).sin();
    p.turn(b("body"), Vec3::Z, own * (0.9 * sway + 0.4 * stir(c * 0.3, s ^ 2)));
    p.turn(b("body"), Vec3::X, own * 0.5 * stir(c * 0.21, s ^ 3));
    // ---- and its head does not sway with it; now and then it is turned, all at once
    let look = { let u = c * 0.11 + s as f32 * 0.37; let (a, d) = (u.floor(), u.fract()); let of = |k: f32| crate::dice::at(k as i32, 3, 77) * 2.0 - 1.0; of(a) + (of(a + 1.0) - of(a)) * since(d - 0.90, 0.06, 1.0) };
    p.turn(b("head"), Vec3::Z, -0.9 * sway * own);
    p.turn(b("head"), Vec3::Y, 24.0 * look * own + 1.5 * stir(c * 0.4, s ^ 5));
    p.turn(b("head"), Vec3::X, 2.0 * stir(c * 0.27, s ^ 6));
    // (its lamp burns low as long as there is nothing to be sewn)
    if let Some(l) = rig.lamps.iter().position(|l| l.bone == b("lamp")) { p.lamp[l] *= 1.0 - 0.45 * own + 0.03 * stir(c * 6.0, s ^ 7); }
    for i in 0..2 { p.turn(b(&format!("reel{i}")), Vec3::X, 5.0 * stir(c * 0.23, s ^ (9 + i as u64)) * own); }
    p.turn(b("dummy"), Vec3::Y, 208.0 + 2.0 * stir(c * 0.09, s ^ 12));
    for i in hidden(rig).into_iter().chain(coat_of(rig)) { p.grow[i as usize] = Vec3::splat(GONE); }
    // ---- two awls folded before its breast
    for (a, x) in [("l", -1.0f32), ("r", 1.0)] {
        let (at, way) = at_rest(x);
        let at = at + Vec3::new(0.015 * sway * own, 0.012 * stir(c * 0.33, s ^ 21), 0.010 * stir(c * 0.29, s ^ (22 + (x > 0.0) as u64)));
        let (q, w) = (Spot::At(at), Way::Dir(way));
        p.reach[rig.arm(a)] = Some(Reach { from: q, to: q, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll: 0.0, open: 0.0, shake: Vec3::ZERO });
    }
    super::porter_idle::plays(rig, spec, p, n, "saddler", ACT, &|q, i| practises(rig, q, i), &|q| notices(rig, q));
    cradle::habit(rig, p, n);
}

/// What it does to pass the time: it cleans one awl with the other; sews a seam where there is nothing; turns the dummy, and looks whether it stands straight; cuts a thread and begins again.
fn practises(rig: &Rig, s: &mut Score, i: u64) {
    let (mut l, mut r) = (s.hand(rig.arm("l")), s.hand(rig.arm("r")));
    let beat = crate::score::BEAT;
    match (s.dice.below(97) as u64 + i) % 4 {
        0 => {
            // ---- one is drawn through the bend of the other, and held up to an eye
            let at = Vec3::new(0.04, 2.24, 0.28);
            s.point(&l, Way::Dir(Vec3::new(0.86, -0.35, -0.36).normalize()), 1.2);
            s.by(&mut l, 2.4, 1.8, Spot::At(at + Vec3::new(0.16, -0.05, 0.0)), Ease::Soft, [0.0, 0.1, -0.1]);
            s.point(&r, Way::Dir(Vec3::new(-0.30, 0.90, -0.30).normalize()), 1.2);
            for n in 0..4 {
                let t = beat * (2.5 + 2.0 * n as f32);
                s.by(&mut r, t, 0.7, Spot::At(at + Vec3::new(0.0, -0.10, 0.0)), Ease::Soft, [0.0; 3]);
                s.by(&mut r, t + 0.9, 0.8, Spot::At(at + Vec3::new(-0.03, 0.18, -0.02)), Ease::Oil, [0.0; 3]);
                s.sound(t + 0.1, "arm.mill.wipe", Spot::At(at), 0.13, 1.5);
            }
            s.home(&mut l, 1.8);
            s.home(&mut r, 1.8);
        }
        1 => {
            // ---- a seam in the air, over the back of the horse: ten stitches, and it bites the thread off
            for n in 0..10 {
                let t = beat * (2.0 + n as f32);
                let p = Vec3::from(HORSE) + Vec3::new(-0.27 + 0.06 * n as f32, 0.012, -0.03);
                let (h, x) = if n % 2 == 0 { (&mut l, -1.0f32) } else { (&mut r, 1.0) };
                s.point(h, Way::Dir(Vec3::new(-x * 0.35, -0.90, 0.24).normalize()), 0.5);
                s.by(h, t - 0.12, 0.6, Spot::At(p + Vec3::Y * 0.10), Ease::Soft, [0.0, 0.05, 0.0]);
                s.by(h, t, 0.10, Spot::At(p), Ease::Hit, [0.0; 3]);
                s.sound(t, "arm.mill.awl", Spot::At(p), 0.18, 1.0 + 0.02 * n as f32);
                s.by(h, t + 0.45, 0.40, Spot::At(p + Vec3::new(x * 0.10, 0.26, -0.05)), Ease::Out, [0.0; 3]);
                s.go(rig.bone(&format!("reel{}", n % 2)), Dof::RX, t + 0.05, 0.4, 25.0 * (n / 2 + 1) as f32, Ease::Out);
            }
            s.sound(beat * 12.5, "arm.mill.snip", Spot::At(HORSE.into()), 0.22, 1.2);
            s.home(&mut l, 1.8);
            s.home(&mut r, 1.8);
        }
        2 => {
            // ---- the dummy goes round by a quarter, is looked at, and is put straight by a finger's breadth
            let mut h = s.hand(rig.arm("hand"));
            let on = Vec3::from(DUMMY) + Vec3::new(-0.20, 1.40, 0.02);
            s.point(&h, Way::Dir(Vec3::new(0.62, -0.70, -0.34).normalize()), 1.6);
            s.by(&mut h, 3.0, 2.4, Spot::At(on), Ease::Soft, [0.1, 0.35, -0.3]);
            s.go(rig.bone("dummy"), Dof::RY, 3.2, 1.6, 52.0, Ease::Soft);
            s.sound(3.3, "arm.mill.squeak", Spot::At(on), 0.13, 0.9);
            s.by(&mut h, 4.8, 1.6, Spot::At(on + Vec3::new(0.04, 0.0, -0.16)), Ease::Soft, [0.0; 3]);
            s.go(rig.bone("head"), Dof::RY, 5.4, 0.3, -46.0, Ease::Snap);
            s.go(rig.bone("dummy"), Dof::RY, 7.2, 0.5, 46.0, Ease::Soft);
            s.by(&mut h, 7.7, 0.5, Spot::At(on + Vec3::new(0.03, 0.0, -0.13)), Ease::Soft, [0.0; 3]);
            s.go(rig.bone("head"), Dof::RY, 9.2, 0.35, 0.0, Ease::Snap);
            s.home(&mut h, 2.4);
            s.go(rig.bone("dummy"), Dof::RY, 14.0, 3.0, 0.0, Ease::Soft);
        }
        _ => {
            // ---- it pulls a yard off either reel, holds the two against one another, and winds them up again
            s.point(&l, Way::Dir(Vec3::new(-0.60, -0.60, -0.50).normalize()), 1.2);
            s.point(&r, Way::Dir(Vec3::new(0.60, -0.60, -0.50).normalize()), 1.2);
            s.by(&mut l, 3.0, 2.0, Spot::At(Vec3::new(-0.72, 2.02, 0.06)), Ease::Soft, [0.0, 0.0, -0.1]);
            s.by(&mut r, 3.2, 2.0, Spot::At(Vec3::new(0.72, 2.02, 0.06)), Ease::Soft, [0.0, 0.0, -0.1]);
            for i in 0..2 { s.go(rig.bone(&format!("reel{i}")), Dof::RX, 1.2, 1.9, 300.0, Ease::Soft); s.go(rig.bone(&format!("reel{i}")), Dof::RX, 8.4, 2.2, 0.0, Ease::Soft); }
            s.hum_to(1.2, 1.9, "arm.on.mill.reels", Spot::On(rig.bone("reel0"), Vec3::ZERO), [0.10, 0.16], [1.1, 1.4]);
            s.by(&mut l, 5.2, 1.4, Spot::At(Vec3::new(-0.10, 2.22, 0.14)), Ease::Soft, [0.0; 3]);
            s.by(&mut r, 5.2, 1.4, Spot::At(Vec3::new(0.10, 2.22, 0.14)), Ease::Soft, [0.0; 3]);
            s.go(rig.bone("head"), Dof::RX, 5.4, 0.6, 14.0, Ease::Soft);
            s.go(rig.bone("head"), Dof::RX, 7.8, 0.6, 0.0, Ease::Soft);
            l.t = l.t.max(8.2);
            r.t = r.t.max(8.2);
            s.home(&mut l, 2.0);
            s.home(&mut r, 2.0);
        }
    }
}
/// Somebody comes: it stops swaying in the middle of it, and only its head goes round, as far as a head should not.
fn notices(rig: &Rig, s: &mut Score) {
    let you = Spot::On(rig.bone("you"), Vec3::ZERO);
    for (a, x) in [("l", -1.0f32), ("r", 1.0)] {
        let mut h = s.hand(rig.arm(a));
        s.leaves(h.arm, 0.4);
        let (at, way) = at_rest(x);
        s.point(&h, Way::Dir(way), 0.4);
        s.by(&mut h, 0.6, 0.5, Spot::At(at + Vec3::new(-x * 0.02, 0.05, 0.03)), Ease::Snap, [0.0; 3]);
    }
    s.heeds(rig.bone("head"), 0.8, 0.30, Some(you), 74.0, 22.0);
    s.sound(0.9, "arm.mill.joint", Spot::On(rig.bone("head"), Vec3::ZERO), 0.18, 1.6);
    s.end(12.0);
}
