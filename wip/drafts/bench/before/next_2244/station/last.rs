//! The cobbler. A broad back bent over a plate that turns, and on the plate stand six lasts; one of them is of wood, and has the shape of whoever has ordered. Under its breast hang two rows of eleven
//! small hammers, like two players at one piano. One hammer is a soup spoon. Beside it a tray of coals with a lid, a trough, a shelf of plain ones, and a basket for what has split.
//!
//! What was somebody's back comes to it from the heron ([`super::husk`]), goes over the coals, and is beaten over a last, row by row and field by field: three by eight of them ([`ROWS`], [`COLUMNS`]),
//! each with a hinge to the next ([`field`]). So a back becomes a breastplate, a flank, a little roof, a helm while one looks, and nobody draws a new shape. Until the fourth round one sees a back in it;
//! and then one does not.
//!
//! At two of its four boxes somebody sits where the spectacles would be, and hums, and stops when somebody else hums. At the others the spectacles do it alone. What it does with somebody is in
//! `last_score.rs`, what is said there in `last_lines.rs`.

use super::cradle;
use super::*;
use crate::arm::{Make as Manner, Size, Tool};
use crate::dice::stir;
use crate::kit::{Hers, Id, F, P3};
use crate::paint::{Ramp, Stuff, Weave};
use crate::rig::{Spot, Way};
use crate::score::{Dof, Ease, Fx};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "last",
    name: "the cobbler",
    sort: Sort::Station,
    room: [6.2, 4.6, 4.8],
    options: &[
        Choice { id: "suit", name: "Back, shins, cuffs", about: "Beaten over the shape of whoever has ordered. She is asked where it has been mended.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "flank", name: "A flank", about: "Until the fourth round one sees a back in it.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "blank", name: "On to the new one", about: "Eight rivets. It flinches at the first, and there is nobody in it.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "arc", name: "A little roof", about: "Two shoulders, and in the end no seam.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "helm", name: "A shoulder over either ear", about: "Over a head of wood as large as that of whoever has ordered it.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "spare", name: "A plain one", about: "Off the shelf, because hers has split.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
    ],
    build,
    habit,
    score: super::last_score::score,
    view: [1.95, 22.0, 4.0, 6.2],
};
pub use super::last_lines::LINES;

// ------------------------------------------------------------------------------------------------ where everything is

/// The middle of the plate that turns, how far out on it the lasts stand, and how high the top of every one of them is over it.
pub const WHEEL: P3 = [0.0, 0.98, 0.74];
const OUT: f32 = 0.46;
const TALL: f32 = 0.45;
/// Where the work lies: on top of whichever last stands in front.
pub const WORK: P3 = [WHEEL[0], WHEEL[1] + TALL, WHEEL[2] - OUT];
/// The lasts, going round.
pub const PLAIN: usize = 0;
pub const BARREL: usize = 1;
pub const ARCH: usize = 2;
pub const SKULL: usize = 3;
pub const HORN: usize = 4;
pub const WOOD: usize = 5;
/// Two rows of hammers, so many in each, so far apart: where the bar is on which they turn, and where they strike, measured from the work.
pub const ROW: usize = 11;
pub const STEP: f32 = 0.047;
const BARS: [[f32; 2]; 2] = [[2.06, 0.86], [2.30, 0.64]];
const FALLS: [f32; 2] = [0.050, -0.055];
/// How far they are lifted while they wait, in degrees.
pub const LIFTED: [f32; 2] = [37.0, 31.0];
/// Of which one is a soup spoon.
pub const SPOON: (usize, usize) = (0, 7);
/// The fields of a plate: so many from the neck down, and so many across.
pub const ROWS: usize = 3;
pub const COLUMNS: usize = 8;
/// The coals: the middle of the grid over them; where the hinge of the lid is.
pub const COALS: P3 = [1.66, 0.985, 0.50];
/// The trough: the middle of the water.
pub const TROUGH: P3 = [-1.46, 0.62, 0.56];
/// The shelf, and where the first of the plain ones stands on it; the basket.
pub const SHELF: P3 = [-1.90, 1.86, 1.96];
pub const BASKET: P3 = [-2.56, 0.0, 1.60];
/// Where whoever is new comes in, on a plate; and where that plate stops, beside the table. She sees it from there, and so does the hall.
pub const GATE: P3 = [2.70, 0.075, 2.10];
pub const STANDS: P3 = [1.80, 0.075, -0.62];
/// Two arms: a glove, and tongs.
const SIZE: Size = Size { upper: 1.50, fore: 1.46, heft: 0.115 };
pub const GLOVE: f32 = 0.30;
pub const TONGS: f32 = 0.30;
const SHOULDER: P3 = [0.80, 2.92, 1.02];
/// Where they are when there is nothing to do: at the rim of the plate, as a potter's are.
fn at_rest(x: f32) -> (Vec3, Vec3) {
    (Vec3::new(WHEEL[0] + x * 0.72, 1.10, 0.62), Vec3::new(-x * 0.30, -0.90, -0.30).normalize())
}
/// So many rings of brass there are for holes, at the most.
pub const EYES: usize = 6;

const WOODEN: Ramp = [0x3A2616, 0x553A22, 0x735132, 0x8F6A44, 0xAA8659, 0xC6A578];
const LEATHER: Ramp = [0x1C120C, 0x2C1C12, 0x3F291A, 0x553924, 0x6E4C31, 0x8C6643];
fn wood() -> Stuff {
    Stuff::new(WOODEN, Weave::Brushed).run(0.2).polish(0.25).grain(0.7)
}
fn leather(black: bool) -> Stuff {
    if black { Stuff::new([0x0E0E10, 0x17171A, 0x222226, 0x2F2F34, 0x404046, 0x5A5A62], Weave::Cast).run(0.2).polish(0.3) } else { Stuff::new(LEATHER, Weave::Cast).run(0.35).polish(0.22).edge(0.8) }
}

// ------------------------------------------------------------------------------------------------ the shapes a plate can have

/// What a plate of three fields by eight can be: as it came from somebody's back; beaten over the shape of somebody else; the side of an animal; two caps, one beside the other; one roof; one helm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form { Back, Breast, Flank, Caps, Roof, Helm }
/// Where a field lies in such a plate: `r` from the neck down, `c` across. Its middle, and what is outside looks up its y. Measured from the middle of the whole, on top; -z is where the hall is.
/// `gap`: how far the two halves of it stand apart, in metres.
pub fn field(f: Form, r: usize, c: usize, gap: f32) -> Affine3A {
    let u = (c as f32 - 3.5) / 4.0;
    let w = r as f32 - 1.0;
    let side = if c < COLUMNS / 2 { -1.0f32 } else { 1.0 };
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    // (every second one a hair higher: they lie over one another, as slates do)
    let slate = 0.0022 * ((c + r) % 2) as f32 + 0.0015 * w;
    let (p, n) = match f {
        Form::Back => {
            let g = 1.0 - 0.09 * (w + 1.0);
            (v(u * 0.172 * g, -0.056 * u * u - 0.010 * w * w, w * 0.112), v(0.64 * u, 1.0, 0.16 * w))
        }
        Form::Breast => {
            // two planes and a ridge between them; broad above, and drawn in below
            let g = [1.16f32, 1.0, 0.80][r];
            (v(u * 0.196 * g, -0.066 * u.abs() - 0.034 * (w - 0.25).max(0.0), w * 0.116), v(0.36 * side, 1.0, 0.34 * (w - 0.1).max(0.0)))
        }
        Form::Flank => {
            // round like a quarter of a barrel, deep at the breast, and drawn up towards the loin. Each lies over the edge of the next, so that one sees that there are ribs in it
            let a = w * 0.72;
            let deep = 0.158 - 0.016 * (u + 0.875);
            (v(u * 0.232, deep * (a.cos() - 1.0) - 0.014 * u * u, deep * a.sin() + 0.020 * (u + 0.875)), v(0.14, a.cos(), a.sin()))
        }
        Form::Caps => {
            let q = ((c % 4) as f32 - 1.5) / 2.0;
            (v(side * 0.128 + q * 0.078, -0.050 * q * q - 0.028 * w * w, w * 0.074), v(0.80 * q, 1.0, 0.62 * w))
        }
        Form::Roof => {
            let a = u * 1.44;
            (v(0.150 * a.sin(), 0.150 * (a.cos() - 1.0), w * 0.112), v(a.sin(), a.cos(), 0.0))
        }
        Form::Helm => {
            let (a, b) = (u * 1.52, w * 0.74);
            let n = v(a.sin() * b.cos(), a.cos() * b.cos(), b.sin());
            // (and a ridge over the middle, from the brow to the nape)
            let ridge = if (3..5).contains(&c) { 0.012 } else { 0.0 };
            (v(n.x * 0.128, n.y * (0.132 + ridge) - 0.132, n.z * 0.150), n)
        }
    };
    let n = n.normalize();
    Affine3A::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, n), p + n * slate + Vec3::X * side * gap * 0.5)
}
/// Half way from one to the other.
pub fn between(a: Affine3A, b: Affine3A, u: f32) -> Affine3A {
    let ((_, qa, pa), (_, qb, pb)) = (a.to_scale_rotation_translation(), b.to_scale_rotation_translation());
    Affine3A::from_rotation_translation(qa.slerp(qb, u), pa.lerp(pb, u))
}
/// How far below the top the surface of what lies there is, `x` to the side.
pub fn dips(f: Form, x: f32) -> f32 {
    let x = x.abs();
    match f {
        Form::Back => 0.056 * (x / 0.172).min(1.3).powi(2),
        Form::Breast => 0.066 * (x / 0.196).min(1.2),
        Form::Flank => 0.014 * (x / 0.232).min(1.0).powi(2),
        Form::Caps => 0.050 * ((x - 0.128) / 0.078).clamp(-1.0, 1.0).powi(2),
        Form::Roof => { let s = (x / 0.150).min(0.97); 0.150 * (1.0 - (1.0 - s * s).sqrt()) }
        Form::Helm => { let s = (x / 0.128).min(0.97); 0.132 * (1.0 - (1.0 - s * s).sqrt()) }
    }
}

// ------------------------------------------------------------------------------------------------ what it looks like

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.rust(0.05, 5.0) } else { S::BONE.rust(0.06, 6.0) };
    let brass = if black { S::STEEL.rust(0.03, 4.0) } else { S::BRASS.rust(0.05, 4.0) };
    let iron = S::BLACK_IRON.rust(0.07, 6.0).run(0.35);
    idle::build(k);
    cradle::build(k, s);
    // ---- a floor of iron, and worn boards where it stands
    k.stand([0.0, 0.0, 0.02], [6.06, 0.022, 4.44], S::PLATE_DARK.rust(0.10, 9.0));
    k.stand([0.0, 0.0, -0.90], [2.36, 0.030, 1.62], S::TREAD.lit(0.75));
    for i in 0..5 { k.cube([-0.80 + 0.40 * i as f32, 0.026, 1.10], [0.385, 0.020, 1.90], if i % 2 == 0 { wood().lit(0.62) } else { wood().lit(0.52) }); }
    for (x, z) in [(-2.92f32, -2.08f32), (2.92, -2.08), (-2.92, 2.10), (2.92, 2.10)] { k.bolt([x, 0.026, z], [0.0, 1.0, 0.0], 0.030, S::STEEL); }
    wheel(k, bone, iron, brass, black);
    hearth(k, bone, iron, brass, black);
    // (what a hand carries has to be made after the hand; what it reaches for, before it)
    back(k, bone, iron, brass, s);
    trough(k, iron, black);
    shelf(k, iron, s.variant);
    work(k, brass, black);
    way_in(k, iron, brass);
    k.socket("in.2", GATE, [0.0, 0.0, -1.0]);
}

/// A groove in the floor from the flap in the wall to beside the table, and a plate that runs in it, for whoever is new; paper for their feet; eight rivets.
fn way_in(k: &mut Bench, iron: Stuff, brass: Stuff) {
    let ([x, _, z], [a, _, c]) = (GATE, STANDS);
    for d in [-0.09f32, 0.09] { k.beam([x + d, 0.026, z + 0.10], [x + d, 0.026, c + 0.62], 0.020, 0.014, S::STEEL); k.beam([x + d, 0.026, c + 0.62], [a + d, 0.026, c], 0.020, 0.014, S::STEEL); }
    for (dx, w) in [(-0.34f32, 0.05f32), (0.34, 0.05)] { k.beam([x + dx, 0.0, z + 0.10], [x + dx, 1.62, z + 0.10], w, 0.08, iron); }
    k.beam([x - 0.37, 1.65, z + 0.10], [x + 0.37, 1.65, z + 0.10], 0.10, 0.08, iron);
    for i in 0..4 { k.part(&format!("strip{i}"), [x - 0.255 + 0.17 * i as f32, 1.60, z + 0.08], |k| { k.cube([0.0, -0.76, 0.0], [0.162, 1.52, 0.010], S::RUBBER); }); }
    k.part("cart", GATE, |k| {
        k.lathe([0.0, -0.030, 0.0], [0.0, 1.0, 0.0], &[[0.20, 0.0], [0.50, 0.006], [0.52, 0.020], [0.51, 0.030]], 18, S::PLATE_DARK);
        k.lathe([0.0, -0.016, 0.0], [0.0, 1.0, 0.0], &[[0.518, 0.0], [0.528, 0.004], [0.528, 0.012], [0.512, 0.016]], 18, brass);
        for (x, z) in [(-0.16f32, -0.16f32), (0.16, -0.16), (-0.16, 0.16), (0.16, 0.16)] { k.tube([x, -0.038, z - 0.02], [x, -0.038, z + 0.02], 0.022, 7, S::STEEL); }
    });
    let tissue = Stuff::new([0x5A5448, 0x7A7362, 0x9A927E, 0xB6AE98, 0xCEC6B0, 0xE2DCCA], Weave::Cast).run(0.0).polish(0.0).grain(0.9).edge(0.2);
    for i in 0..4 { k.part(&format!("paper{i}"), [GATE[0], GATE[1] + 0.04, GATE[2]], |k| { k.loft(&[([0.0, -0.055, 0.0], [0.120, 0.130], 2.6), ([0.006, 0.000, 0.004], [0.088, 0.096], 2.2), ([-0.004, 0.050, 0.0], [0.104, 0.098], 3.0)], [0.0, 1.0, 0.0], 7, tissue); }); }
    for i in 0..8 { k.part(&format!("stud{i}"), [TROUGH[0] - 0.40 + 0.035 * i as f32, 0.721, TROUGH[2] - 0.29], |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.013, 0.0], [0.012, 0.006], [0.005, 0.011]], 7, brass); }); }
}

/// The plate that turns, and on it the six.
fn wheel(k: &mut Bench, bone: Stuff, iron: Stuff, brass: Stuff, black: bool) {
    let [x, _, z] = WHEEL;
    let v = |a: f32, b: f32, c: f32| Vec3::new(x + a, b, z + c);
    // ---- a stem of bone out of three claws, and the crown wheel that drives it
    k.gut(&[(v(0.0, 0.02, 0.0), 0.150), (v(0.0, 0.16, 0.0), 0.092), (v(0.0, 0.52, 0.0), 0.070), (v(0.0, 0.84, 0.0), 0.120)], 9, bone);
    for a in [0.4f32, 2.5, 4.6] { let d = Vec3::new(a.sin(), 0.0, a.cos()); k.gut(&[(v(0.0, 0.17, 0.0), 0.050), (v(0.0, 0.13, 0.0) + d * 0.24, 0.044), (v(0.0, 0.045, 0.0) + d * 0.42, 0.030), (v(0.0, 0.030, 0.0) + d * 0.52, 0.008)], 6, iron); }
    k.block([x, 0.0, z], [0.9, 1.0, 0.9]);
    k.tube(v(-0.52, 0.80, 0.50).into(), v(-0.20, 0.80, 0.19).into(), 0.028, 7, S::ROD);
    k.gear(v(-0.215, 0.80, 0.205).into(), [0.71, 0.0, -0.70], 0.075, 9, 0.020, 0.040, iron);
    let w = k.part("wheel", WHEEL, |k| {
        k.lathe([0.0, -0.060, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.30, 0.012], [0.655, 0.030], [0.672, 0.045], [0.660, 0.060]], 24, S::PLATE_DARK);
        k.lathe([0.0, -0.022, 0.0], [0.0, 1.0, 0.0], &[[0.668, 0.0], [0.684, 0.006], [0.684, 0.020], [0.662, 0.026]], 24, brass);
        k.gear([0.0, -0.090, 0.0], [0.0, 1.0, 0.0], 0.30, 30, 0.022, 0.040, iron);
        k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.120, 0.0], [0.105, 0.035], [0.045, 0.055], [0.030, 0.090]], 10, S::STEEL);
    });
    k.on(w, |k| for i in 0..6 {
        k.turned([0.0; 3], [0.0, 60.0 * i as f32, 0.0], |k| k.moved([0.0, 0.0, -OUT], |k| {
            let v = |a: f32, b: f32, c: f32| Vec3::new(a, b, c);
            // (every one of them stands on the same foot: a bone, turned)
            let m = if i == WOOD || i == SKULL { wood() } else { iron };
            k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.090, 0.0], [0.082, 0.020], [0.036, 0.045], [0.030, 0.150], [0.044, 0.205], [0.060, 0.225]], 9, if i == WOOD || i == SKULL { brass } else { bone });
            // (the top of them just under what lies there)
            let top = TALL - 0.008;
            match i {
                PLAIN => { k.loft(&[([0.0, 0.215, 0.0], [0.14, 0.12], 3.0), ([0.0, 0.300, 0.0], [0.30, 0.26], 3.4), ([0.0, top - 0.050, 0.0], [0.325, 0.29], 3.4), ([0.0, top - 0.012, 0.0], [0.200, 0.27], 3.0), ([0.0, top, 0.0], [0.060, 0.24], 2.6)], [0.0, 1.0, 0.0], 12, m); }
                BARREL => {
                    // a cask on its side, with hoops
                    let r = |a: f32| 0.150 - 0.030 * (a / 0.26).powi(2);
                    k.gut(&[-0.27f32, -0.14, 0.0, 0.14, 0.27].map(|a| (v(a, top - 0.150 + 0.0, 0.0), r(a))), 14, m);
                    for a in [-0.20f32, 0.20] { k.tube([a - 0.012, top - 0.150, 0.0], [a + 0.012, top - 0.150, 0.0], r(a) + 0.003, 14, S::STEEL); }
                }
                ARCH => { k.gut(&[(v(0.0, top - 0.140, -0.19), 0.110), (v(0.0, top - 0.140, -0.16), 0.140), (v(0.0, top - 0.140, 0.16), 0.140), (v(0.0, top - 0.140, 0.19), 0.110)], 14, m); }
                SKULL => {
                    // a head of wood, as hatters have them: no face, only a line round it where the hat sits
                    k.loft(&[([0.0, 0.215, 0.010], [0.13, 0.15], 2.2), ([0.0, 0.265, 0.0], [0.205, 0.245], 2.2), ([0.0, top - 0.070, 0.0], [0.235, 0.280], 2.1), ([0.0, top - 0.022, 0.0], [0.165, 0.200], 2.0), ([0.0, top, 0.0], [0.050, 0.070], 2.0)], [0.0, 1.0, 0.0], 14, m);
                    k.loft(&[([0.0, 0.305, 0.0], [0.243, 0.288], 2.1), ([0.0, 0.315, 0.0], [0.243, 0.288], 2.1)], [0.0, 1.0, 0.0], 14, S::HIDE);
                }
                HORN => {
                    // what a smith has shins on: a horn that lies, and a second, smaller, for wrists
                    k.gut(&[(v(-0.085, 0.24, 0.02), 0.036), (v(-0.085, top - 0.062, 0.03), 0.046), (v(-0.085, top - 0.046, -0.06), 0.045), (v(-0.085, top - 0.040, -0.19), 0.038), (v(-0.085, top - 0.030, -0.25), 0.012)], 9, m);
                    k.gut(&[(v(0.090, 0.24, 0.02), 0.030), (v(0.090, top - 0.050, 0.03), 0.036), (v(0.090, top - 0.036, -0.06), 0.034), (v(0.090, top - 0.030, -0.15), 0.028), (v(0.090, top - 0.022, -0.20), 0.010)], 9, m);
                    k.beam([-0.10, 0.235, 0.02], [0.11, 0.235, 0.02], 0.070, 0.045, m);
                }
                _ => {
                    // the shape of whoever has ordered: broad above, drawn in below, and a number burnt into it
                    k.loft(&[([0.0, top - 0.060, -0.200], [0.150, 0.110], 3.0), ([0.0, top - 0.075, -0.150], [0.390, 0.150], 3.4), ([0.0, top - 0.070, -0.030], [0.375, 0.150], 3.4), ([0.0, top - 0.080, 0.100], [0.300, 0.130], 3.2), ([0.0, top - 0.085, 0.190], [0.260, 0.110], 3.0)], [0.0, 0.0, 1.0], 12, m);
                    k.beam([0.0, top - 0.004, -0.17], [0.0, top - 0.020, 0.16], 0.014, 0.014, m);
                    k.cube([0.0, top - 0.105, -0.206], [0.100, 0.044, 0.006], brass).sign(F::Front, if black { "17" } else { "41" }, 1, 0x1A1410);
                }
            }
        }));
    });
}

/// A tray of coals on three legs, long enough for a whole back; a grid over it, a lid that shuts over what lies there, a hood, and a bellows.
fn hearth(k: &mut Bench, bone: Stuff, iron: Stuff, brass: Stuff, black: bool) {
    let [x, y, z] = COALS;
    let v = |a: f32, b: f32, c: f32| Vec3::new(x + a, b, z + c);
    // (it is longer than it is broad, by so much)
    const LONG: f32 = 1.42;
    for (a, c) in [(-0.34f32, -0.32f32), (0.34, -0.32), (0.0, 0.42)] { k.gut(&[(v(a, 0.80, c), 0.040), (v(a * 1.22, 0.46, c * 1.2), 0.028), (v(a * 1.12, 0.12, c * 1.15), 0.032), (v(a * 1.34, 0.022, c * 1.36), 0.014)], 6, iron); }
    k.block([x, 0.0, z], [0.95, 1.05, 1.20]);
    let oval = |k: &mut Bench, at: Vec3, rings: &[[f32; 2]], n: usize, m: Stuff| { let r: Vec<(P3, [f32; 2], f32)> = rings.iter().map(|q| ((at + Vec3::Y * q[1]).into(), [q[0] * 2.0, q[0] * 2.0 * LONG], 2.1)).collect(); k.loft(&r, [0.0, 1.0, 0.0], n, m); };
    oval(k, v(0.0, 0.775, 0.0), &[[0.28, 0.0], [0.43, 0.045], [0.462, 0.130], [0.462, 0.165], [0.430, 0.165], [0.415, 0.075]], 18, iron);
    // ---- what glows, and what does not any more
    let mut d = crate::dice::Dice::new(41);
    k.part("embers", [x, 0.850, z], |k| {
        for i in 0..22 { let (a, r) = (i as f32 * 2.4, 0.05 + 0.33 * ((i as f32 + 0.5) / 22.0).sqrt()); k.cube_r([a.cos() * r, d.range(-0.008, 0.020), a.sin() * r * LONG], [d.range(0.060, 0.095), 0.060, d.range(0.055, 0.090)], [d.range(-24.0, 24.0), d.range(0.0, 90.0), d.range(-20.0, 20.0)], S::EMBER.lit(d.range(0.55, 0.95))); }
        k.lamp([0.0, 0.32, -0.10], [1.0, 0.50, 0.18], 3.0);
    });
    for i in 0..18 { let (a, r) = (i as f32 * 2.4 + 1.1, 0.06 + 0.33 * ((i as f32 + 0.3) / 18.0).sqrt()); k.cube_r([x + a.cos() * r, 0.862 + d.range(-0.004, 0.014), z + a.sin() * r * LONG], [d.range(0.045, 0.080), 0.050, d.range(0.045, 0.080)], [d.range(-24.0, 24.0), d.range(0.0, 90.0), d.range(-20.0, 20.0)], S::SOOTED.lit(0.55)); }
    for i in 0..8 { let c = -0.49 + 0.14 * i as f32; let w = 0.435 * (1.0 - (c / (0.445 * LONG)).powi(2)).max(0.0).sqrt() + 0.02; k.tube([x - w, y - 0.030, z + c], [x + w, y - 0.030, z + c], 0.008, 5, S::RUSTED); }
    // ---- the lid: half a boiler, with a row of holes round its edge; it turns up at the back
    let back = 0.40 * LONG;
    k.part("lid", [x, y - 0.015, z + back], |k| {
        oval(k, Vec3::new(0.0, 0.0, -back), &[[0.400, 0.0], [0.420, 0.004], [0.405, 0.090], [0.330, 0.205], [0.190, 0.265], [0.060, 0.285]], 18, S::PLATE_RUST);
        k.lathe([0.0, 0.275, -back], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.020, 0.030], [0.046, 0.052], [0.030, 0.082]], 8, brass);
        for c in [-0.26f32, 0.26] { k.gut(&[(Vec3::new(-0.415, 0.030, -back + c), 0.013), (Vec3::new(-0.31, 0.200, -back + c), 0.013), (Vec3::new(0.0, 0.262, -back + c * 0.86), 0.014), (Vec3::new(0.31, 0.200, -back + c), 0.013), (Vec3::new(0.415, 0.030, -back + c), 0.013)], 5, iron); }
        k.beam([-0.14, 0.010, -0.02], [0.14, 0.010, -0.02], 0.030, 0.030, iron);
        for i in 0..14 { let a = i as f32 / 14.0 * TAU; let (s, c) = a.sin_cos(); k.cube_r([s * 0.409, 0.055, -back + c * 0.409 * LONG], [0.030, 0.020, 0.012], [0.0, (s * LONG).atan2(c).to_degrees(), 0.0], S::EMBER.lit(0.8)); }
    });
    k.tube([x - 0.20, y - 0.015, z + back], [x + 0.20, y - 0.015, z + back], 0.018, 7, S::STEEL);
    // ---- the smoke goes up, some of it. The hood hangs on one iron behind, for on the other side somebody has to come past
    k.funnel([x, 2.98, z + 0.46], [0.20, 0.20], [x, 2.44, z + 0.20], [0.98, 1.16], S::PLATE_DARK, S::SOOTED);
    k.main_pipe(&[[x, 2.90, z + 0.46], [x, 3.70, z + 0.46], [x, 4.10, z + 0.92], [x, 4.10, 2.20]], 0.115, S::PLATE_DARK);
    k.beam([x - 0.50, 0.0, z + 0.80], [x - 0.50, 2.52, z + 0.80], 0.050, 0.050, iron);
    k.cube([x - 0.50, 0.034, z + 0.80], [0.20, 0.030, 0.20], iron);
    k.beam([x - 0.52, 2.46, z + 0.80], [x + 0.44, 2.46, z + 0.78], 0.040, 0.050, iron);
    k.beam([x - 0.50, 1.96, z + 0.80], [x - 0.02, 2.45, z + 0.80], 0.030, 0.030, iron);
    // ---- a bellows, out of an accordion; the keys have been left on it
    k.stand([x + 0.20, 0.0, z + 1.10], [0.36, 0.44, 0.30], iron);
    k.part("bellows", [x + 0.20, 0.46, z + 1.10], |k| {
        for i in 0..6 { k.cube([0.0, 0.026 + 0.052 * i as f32, 0.0], [if i % 2 == 0 { 0.34 } else { 0.29 }, 0.050, if i % 2 == 0 { 0.28 } else { 0.23 }], leather(black)); }
    });
    k.part("bellows.top", [x + 0.20, 0.795, z + 1.10], |k| {
        k.cube([0.0, 0.0, 0.0], [0.38, 0.045, 0.31], if black { S::PLATE_DARK } else { S::ENAMEL_RED });
        for i in 0..7 { k.cube([-0.12 + 0.04 * i as f32, 0.027, -0.090], [0.034, 0.012, 0.100], S::ENAMEL); }
        for i in [0, 1, 3, 4, 5] { k.cube([-0.10 + 0.04 * i as f32, 0.036, -0.066], [0.018, 0.012, 0.052], S::RUBBER); }
        k.cube([0.0, 0.050, 0.10], [0.16, 0.060, 0.060], S::IRON);
    });
    k.gut(&[(v(0.10, 0.50, 0.96), 0.032), (v(0.06, 0.50, 0.72), 0.034), (v(0.02, 0.62, 0.40), 0.030), (v(0.0, 0.80, 0.16), 0.026)], 7, S::HOSE);
    k.gut(&[(v(0.42, 0.30, 1.12), 0.018), (v(0.48, 0.62, 1.20), 0.024), (v(0.36, 0.96, 1.18), 0.016)], 6, bone);
}

/// A trough of stone-coloured iron: horses drank out of it.
fn trough(k: &mut Bench, iron: Stuff, black: bool) {
    let [x, y, z] = TROUGH;
    for a in [-0.36f32, 0.36] { k.stand([x + a, 0.0, z], [0.10, 0.26, 0.40], iron); }
    let m = if black { S::PLATE_DARK } else { S::ENAMEL.rust(0.12, 6.0) };
    for (c, s) in [([x, 0.28, z], [1.06, 0.05, 0.60]), ([x - 0.51, 0.49, z], [0.05, 0.42, 0.60]), ([x + 0.51, 0.49, z], [0.05, 0.42, 0.60]), ([x, 0.49, z - 0.28], [1.06, 0.42, 0.05]), ([x, 0.49, z + 0.28], [1.06, 0.42, 0.05])] { k.cube(c, s, m); }
    for c in [z - 0.29, z + 0.29] { k.cube([x, 0.705, c], [1.12, 0.030, 0.080], iron); }
    for a in [x - 0.52, x + 0.52] { k.cube([a, 0.705, z], [0.080, 0.030, 0.62], iron); }
    k.part("water", [x, y, z], |k| { k.cube([0.0, -0.02, 0.0], [0.97, 0.04, 0.51], S::OIL.dyed(0x2A3A3C, 0.6).lit(1.3)); });
    k.block([x, 0.0, z], [1.12, 0.74, 0.70]);
    // (on its rim a chisel, for whatever wants a slot)
    k.part("chisel", [x + 0.34, 0.735, z - 0.29], |k| {
        k.tube([0.0, 0.075, 0.0], [0.0, 0.205, 0.0], 0.0125, 7, S::STEEL);
        k.tube([0.0, 0.200, 0.0], [0.0, 0.216, 0.0], 0.0165, 7, S::RUSTED);
        k.taper([0.0, 0.0, 0.0], [0.058, 0.004], [0.0, 0.080, 0.0], [0.026, 0.020], S::BLADE);
    });
    // a tap that drips, and has a rag round it
    k.pipe(&[[x - 0.30, 0.0, z + 0.44], [x - 0.30, 1.04, z + 0.44], [x - 0.30, 1.10, z + 0.36], [x - 0.30, 1.10, z + 0.16], [x - 0.30, 1.02, z + 0.12]], 0.022, 6, S::COPPER_PIPE);
    k.tube([x - 0.30, 0.995, z + 0.12], [x - 0.30, 1.045, z + 0.12], 0.030, 7, S::HIDE);
}

/// A shelf on the wall with plain ones on it. The third is a baking tin. And a basket for what has split.
fn shelf(k: &mut Bench, iron: Stuff, variant: u8) {
    let [x, y, z] = SHELF;
    for a in [-0.52f32, 0.52] { k.beam([x + a, 0.0, z + 0.19], [x + a, y - 0.18, z + 0.19], 0.040, 0.040, iron); k.cube([x + a, 0.036, z + 0.19], [0.12, 0.030, 0.16], iron); }
    k.cube([x, y - 0.21, z + 0.04], [1.30, 0.035, 0.34], wood().lit(0.7));
    for a in [-0.52f32, 0.52] { k.gut(&[(Vec3::new(x + a, y - 0.23, z - 0.08), 0.014), (Vec3::new(x + a, y - 0.40, z + 0.02), 0.020), (Vec3::new(x + a, y - 0.52, z + 0.20), 0.024)], 5, iron); }
    let plain = |k: &mut Bench, m: Stuff| {
        // (stamped out by the thousand: it has a back on neither side)
        k.loft(&[([0.0, -0.175, 0.0], [0.270, 0.030], 3.6), ([0.0, -0.060, -0.018], [0.300, 0.050], 3.4), ([0.0, 0.080, -0.022], [0.335, 0.055], 3.4), ([0.0, 0.175, 0.0], [0.300, 0.030], 3.6)], [0.0, 1.0, 0.0], 10, m);
        k.beam([-0.10, -0.12, -0.044], [-0.10, 0.13, -0.050], 0.016, 0.010, m);
        k.beam([0.10, -0.12, -0.044], [0.10, 0.13, -0.050], 0.016, 0.010, m);
    };
    k.part("plain", [x + 0.42, y, z], |k| plain(k, S::PLATE_DARK.lit(1.25)));
    k.moved([x + 0.04, y, z + 0.03], |k| plain(k, S::PLATE_DARK));
    k.moved([x - 0.34, y - 0.030, z + 0.03], |k| {
        let m = if variant == 1 { S::ENAMEL_GREEN } else { S::STEEL };
        k.cube([0.0, 0.0, 0.010], [0.27, 0.33, 0.010], m);
        for (c, s) in [([0.0, 0.165, -0.012], [0.29, 0.010, 0.050]), ([0.0, -0.165, -0.012], [0.29, 0.010, 0.050]), ([-0.140, 0.0, -0.012], [0.010, 0.33, 0.050]), ([0.140, 0.0, -0.012], [0.010, 0.33, 0.050])] { k.cube(c, s, m); }
    });
    // ---- the basket
    let [x, _, z] = BASKET;
    let o = |a: f32, r: f32, y: f32| Vec3::new(x + a.cos() * r, y, z + a.sin() * r);
    for i in 0..9 { let a = i as f32 / 9.0 * TAU; k.pipe(&[o(a, 0.22, 0.02).into(), o(a, 0.30, 0.62).into()], 0.007, 4, S::RUSTED); }
    for (y, r) in [(0.03f32, 0.225f32), (0.32, 0.262), (0.62, 0.300)] { let p: Vec<P3> = (0..=10).map(|i| o(i as f32 / 10.0 * TAU, r, y).into()).collect(); k.pipe(&p, 0.010, 5, S::RUSTED); }
    k.block([x, 0.0, z], [0.62, 0.70, 0.62]);
    // (they are in two halves, all of them, and nobody has turned them so that one does not see whose they were)
    for (i, (a, b, y, c)) in [(-0.06f32, 0.05f32, 0.30f32, 0xB48C5Cu32), (0.08, -0.04, 0.44, 0x7E8E96), (-0.02, -0.10, 0.52, 0x8A3C34)].into_iter().enumerate() {
        k.within(Affine3A::from_rotation_translation(Quat::from_rotation_y(i as f32 * 1.9) * Quat::from_rotation_x(1.1 + 0.2 * i as f32), Vec3::new(x + a, y, z + b)), |k| { k.loft(&[([0.0, -0.17, 0.0], [0.13, 0.020], 3.4), ([0.02, 0.0, -0.022], [0.16, 0.026], 3.2), ([0.0, 0.17, 0.0], [0.12, 0.020], 3.4)], [0.0, 1.0, 0.0], 7, S::SHELL.dyed(c, 0.75).lit(0.8)); });
    }
}

/// What is beaten: a plate of twenty-four fields, two shins, two cuffs, rings of brass; and what is laid over a rim.
fn work(k: &mut Bench, brass: Stuff, black: bool) {
    let piece = k.bone("piece", WORK);
    let one = k.cast(|k| {
        let (a, b, h) = (0.034f32, 0.063f32, 0.0055f32);
        k.hull([[-a, -h, -b], [a, -h, -b], [a, -h, b], [-a, -h, b], [-a + 0.006, h, -b + 0.006], [a - 0.006, h, -b + 0.006], [a - 0.006, h, b - 0.006], [-a + 0.006, h, b - 0.006]], S::SHELL);
        for (x, z) in [(-0.020f32, 0.048f32), (0.020, 0.048)] { k.cube([x, h + 0.001, z], [0.008, 0.005, 0.008], S::SHELL.lit(0.72)); }
    });
    k.on(piece, |k| {
        for r in 0..ROWS { for c in 0..COLUMNS {
            let (_, q, p) = field(Form::Back, r, c, 0.0).to_scale_rotation_translation();
            let f = k.within(Affine3A::from_rotation_translation(q, p), |k| k.bone(&format!("f{r}.{c}"), [0.0; 3]));
            k.on(f, |k| k.put(&one, Affine3A::IDENTITY));
            k.hers(f, Hers::Shell);
        } }
        for i in 0..EYES { k.part(&format!("eye{i}"), [0.0, 0.02, 0.0], |k| { k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.017, 0.0], [0.019, 0.004], [0.012, 0.007], [0.009, 0.002]], 9, brass); k.tube([0.0, 0.0, 0.0], [0.0, 0.0035, 0.0], 0.0088, 7, S::RUBBER.lit(0.5)); }); }
        // (what is cut at the nape of a helm, and the two rivets beside it)
        k.part("slot", [0.0, -0.060, 0.128], |k| { k.cube([0.0, 0.0, 0.010], [0.060, 0.013, 0.030], S::RUBBER.lit(0.5)); });
        for (i, x) in [-0.046f32, 0.046].into_iter().enumerate() { k.part(&format!("rivet{i}"), [x, -0.060, 0.134], |k| { k.lathe([0.0, 0.0, 0.0], [0.0, 0.30, 1.0], &[[0.010, 0.0], [0.009, 0.006], [0.004, 0.010]], 7, brass); }); }
    });
    // ---- shins and cuffs, by twos; and the brass that goes round their ends
    for (n, x, l, w, d) in [("shins", 0.085f32, 0.115f32, 0.056f32, 0.026f32), ("cuffs", 0.090, 0.070, 0.046, 0.020)] {
        let p = k.bone(n, [COALS[0], COALS[1], COALS[2]]);
        k.on(p, |k| for (j, x) in [-x, x].into_iter().enumerate() {
            let half = |k: &mut Bench, m: Stuff, z0: f32, z1: f32, r: f32| {
                // half a pipe, lying, its hollow side down
                let ring = |z: f32, r: f32| -> Vec<Vec3> { (0..=6).map(|i| { let a = (i as f32 / 6.0 - 0.5) * 2.5; Vec3::new(x + a.sin() * w * r, (a.cos() - 1.0) * d * 1.7 * r, z) }).collect() };
                for q in 0..6 { let (a, b) = (ring(z0, r), ring(z1, r)); k.quad([a[q], a[q + 1], b[q + 1], b[q]], Some(Vec3::Y), m); k.quad([a[q], a[q + 1], b[q + 1], b[q]].map(|p| p - Vec3::Y * 0.006), Some(Vec3::NEG_Y), m.lit(0.4)); }
            };
            let q = k.bone(&format!("{n}.{j}"), [0.0; 3]);
            k.on(q, |k| half(k, S::SHELL, -l, l, 1.0));
            k.hers(q, Hers::Shell);
            k.part(&format!("{n}.rim{j}"), [0.0; 3], |k| { half(k, brass, -l - 0.004, -l + 0.014, 1.06); half(k, brass, l - 0.014, l + 0.004, 1.06); });
        });
    }
    let _ = black;
}

/// The broad back: from a stool at the wall up, over, and down again; two shoulders, a neck, and under the breast the hammers.
fn back(k: &mut Bench, bone: Stuff, iron: Stuff, brass: Stuff, s: &Spec) {
    let black = s.house == 1;
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let hide = leather(black);
    // ---- a stool with three legs, and it sits on that
    for a in [0.5f32, 2.6, 4.7] { k.gut(&[(v(a.sin() * 0.16, 0.60, 1.86 + a.cos() * 0.12), 0.045), (v(a.sin() * 0.27, 0.30, 1.86 + a.cos() * 0.20), 0.034), (v(a.sin() * 0.36, 0.022, 1.86 + a.cos() * 0.26), 0.026)], 6, wood()); }
    k.lathe([0.0, 0.58, 1.86], [0.0, 1.0, 0.0], &[[0.26, 0.0], [0.33, 0.020], [0.33, 0.065], [0.28, 0.085]], 14, wood());
    k.block([0.0, 0.0, 1.90], [1.0, 2.4, 0.60]);
    // the path it goes, and how wide and how deep it is there
    let path = [(v(0.0, 0.66, 1.86), 0.34f32, 0.27f32), (v(0.0, 0.92, 1.93), 0.50, 0.33), (v(0.0, 1.42, 1.98), 0.50, 0.31), (v(0.0, 1.95, 1.93), 0.63, 0.35), (v(0.0, 2.50, 1.77), 0.82, 0.42), (v(0.0, 2.95, 1.44), 0.95, 0.46), (v(0.0, 3.14, 1.04), 0.90, 0.43), (v(0.0, 3.03, 0.70), 0.60, 0.34), (v(0.0, 2.86, 0.50), 0.31, 0.24), (v(0.0, 2.74, 0.40), 0.20, 0.18)];
    let ring = |i: usize, g: f32| -> Vec<Vec3> {
        let (p, w, d) = path[i];
        let along = (path[(i + 1).min(path.len() - 1)].0 - path[i.max(1) - 1].0).normalize();
        let out = Vec3::X.cross(along).normalize();
        (0..14).map(|j| { let a = j as f32 / 14.0 * TAU; let (s, c) = a.sin_cos(); let q = |x: f32| x.abs().powf(0.80) * x.signum(); p + Vec3::X * q(c) * w * g + out * q(s) * d * g }).collect()
    };
    // ---- up to the waist it does not move
    k.skin(&(0..4).map(|i| ring(i, 1.0)).collect::<Vec<_>>(), [true, true], S::PLATE_DARK.rust(0.12, 8.0));
    k.skin(&[ring(2, 1.05), ring(3, 1.03)], [true, true], hide);
    let b = k.bone("back", path[3].0.into());
    k.on(b, |k| {
        let here = Affine3A::from_translation(-path[3].0);
        k.within(here, |k| {
            k.skin(&(3..path.len()).map(|i| ring(i, if i == 3 { 0.94 } else { 1.0 })).collect::<Vec<_>>(), [true, true], S::PLATE_DARK.rust(0.12, 8.0));
            // the spine along the top of it, ribs that go round and do not meet
            let crest = |i: usize, h: f32| -> P3 { let (p, _, d) = path[i]; let along = (path[(i + 1).min(path.len() - 1)].0 - path[i - 1].0).normalize(); (p + Vec3::X.cross(along).normalize() * -(d + h)).into() };
            let top = if Vec3::X.cross((path[5].0 - path[4].0).normalize()).z > 0.0 { -1.0f32 } else { 1.0 };
            let crest = |i: usize, h: f32| -> P3 { let c = Vec3::from(crest(i, h)); if top < 0.0 { let (p, _, _) = path[i]; (p * 2.0 - c).into() } else { c.into() } };
            k.spine(&[crest(3, 0.0), crest(4, 0.02), crest(5, 0.03), crest(6, 0.02), crest(7, 0.01), crest(8, 0.0)], [0.0, 1.0, 0.6], 0.20, 0.13, bone);
            for i in 4..8 { for x in [-1.0f32, 1.0] {
                let (p, w, d) = path[i];
                let along = (path[i + 1].0 - path[i - 1].0).normalize();
                let out = Vec3::from(crest(i, 0.0)) - p;
                let out = out.normalize();
                let at = |a: f32| p + along * 0.02 + Vec3::X * x * a.sin() * (w + 0.015) + out * a.cos() * (d + 0.015);
                k.gut(&(0..7).map(|j| { let u = j as f32 / 6.0; (at(0.16 + u * [2.1f32, 2.3, 2.2, 1.9][i - 4]), 0.040 * (1.0 - 0.45 * u)) }).collect::<Vec<_>>(), 6, bone);
            } }
            // ---- braces over both shoulders, that cross; somebody has sewn a pocket on
            for x in [-1.0f32, 1.0] { k.gut(&[(v(x * 0.34, 1.98, 1.58), 0.030), (v(x * 0.42, 2.44, 1.36), 0.030), (v(x * 0.44, 2.70, 0.98), 0.030), (v(x * 0.40, 2.74, 0.66), 0.026)], 5, hide); }
            // ---- two shoulders of iron with a collar of brass
            for x in [-1.0f32, 1.0] { let p = Vec3::from(SHOULDER) * v(x, 1.0, 1.0); k.gut(&[(p + v(-x * 0.16, 0.06, 0.0), 0.200), (p + v(x * 0.02, 0.02, 0.0), 0.185), (p + v(x * 0.06, -0.10, 0.0), 0.130)], 10, iron); k.lathe((p + v(x * 0.02, -0.13, 0.0)).into(), [x * 0.2, -1.0, 0.0], &[[0.118, 0.0], [0.130, 0.012], [0.130, 0.040], [0.105, 0.050]], 12, brass); }
        });
        // ---- the hammers: two bars, and eleven on each
        k.within(here, |k| {
            for (row, [y, z]) in BARS.into_iter().enumerate() {
                let far = STEP * 5.0 + 0.10;
                k.tube([-far, y, z], [far, y, z], 0.014, 7, S::STEEL);
                for x in [-far, far] { k.gut(&[(v(x, y, z), 0.026), (v(x * 1.10, y + 0.22, z + 0.12), 0.024), (v(x * 0.90, y + 0.46, z + 0.24), 0.040)], 6, iron); }
                let to = Vec3::new(0.0, WORK[1] - y, WORK[2] + FALLS[row] - z);
                for i in 0..ROW {
                    let x = (i as f32 - 5.0) * STEP + if row == 1 { STEP * 0.5 } else { 0.0 };
                    k.part_r(&format!("ham{row}.{i}"), [x, y, z], [LIFTED[row], 0.0, 0.0], |k| {
                        let n = to.normalize();
                        let up = Vec3::X.cross(n);
                        let end = to + v(0.0, 0.0, 0.0);
                        k.tube([-0.017, 0.0, 0.0], [0.017, 0.0, 0.0], 0.024, 7, brass);
                        k.gut(&[(-n * 0.085, 0.010), (Vec3::ZERO, 0.011), (n * (to.length() - 0.055), 0.0072)], 5, if (row, i) == SPOON { S::STEEL } else { S::IRON });
                        if (row, i) == SPOON {
                            // (what one eats soup with)
                            k.loft(&[((end - n * 0.075).into(), [0.010, 0.006], 2.2), ((end - n * 0.050).into(), [0.036, 0.010], 2.2), ((end - n * 0.018).into(), [0.042, 0.012], 2.2), ((end + n * 0.012).into(), [0.020, 0.007], 2.2)], n.into(), 9, S::STEEL);
                        } else {
                            // (what strikes stands across the handle, and looks down when it is down)
                            let down = Vec3::NEG_Y;
                            let c = end + Vec3::Y * 0.022;
                            k.tube((c - down * 0.020).into(), (c + down * 0.022).into(), [0.0165, 0.0145][row], 8, S::STEEL);
                            k.tube((c - down * 0.040).into(), (c - down * 0.020).into(), 0.010, 6, S::IRON);
                        }
                        let _ = up;
                    });
                }
            }
        });
        // ---- the neck, and what is where a head would be
        k.within(here, |k| {
            k.gut(&[(v(0.0, 2.78, 0.46), 0.150), (v(0.0, 2.66, 0.34), 0.105), (v(0.0, 2.60, 0.26), 0.085)], 9, S::GULLET);
            let q = k.bone_r("nod", [0.0, 2.60, 0.22], [-30.0, 0.0, 0.0]);
            k.on(q, |k| {
                throat::made(k, 0, [0.0, 0.10, 0.0], s.house, false, [false, false]);
                k.gut(&[(v(0.0, -0.06, 0.06), 0.070), (v(0.0, 0.00, 0.01), 0.062)], 8, S::GULLET);
            });
            // ---- the spectacles: two lenses and a lamp between them on a bent wire. Over a brow, if there is one; and before what is to be seen, if there is not
            k.part("specs", [0.0, 2.86, 0.30], |k| {
                k.gut(&[(v(0.0, 0.06, 0.10), 0.012), (v(0.0, 0.10, -0.06), 0.011), (v(0.0, 0.06, -0.22), 0.010)], 5, S::STEEL);
                for x in [-0.082f32, 0.082] {
                    k.lathe([x, 0.0, -0.225], [0.0, -0.42, -0.90], &[[0.064, 0.0], [0.072, 0.008], [0.072, 0.020], [0.062, 0.028]], 14, brass);
                    k.lathe([x, -0.003, -0.231], [0.0, -0.42, -0.90], &[[0.062, 0.0], [0.044, 0.010], [0.012, 0.014]], 12, S::GLASS);
                }
                k.beam([-0.020, 0.010, -0.235], [0.020, 0.010, -0.235], 0.012, 0.012, brass);
                k.gut(&[(v(0.0, 0.06, -0.22), 0.010), (v(0.0, 0.035, -0.250), 0.022), (v(0.0, 0.010, -0.268), 0.024)], 7, S::IRON);
                k.lathe([0.0, 0.010, -0.268], [0.0, -0.62, -0.78], &[[0.022, 0.0], [0.014, 0.012]], 8, if black { S::LAMP_COLD } else { S::LAMP_AMBER });
                k.lamp([0.0, -0.05, -0.32], if black { [0.62, 0.82, 1.0] } else { [1.0, 0.78, 0.50] }, 2.9);
            });
        });
    });
    // ---- two long arms: a glove, and tongs
    k.bare = true;
    for (n, x, tool) in [("l", -1.0f32, Tool::Hand(GLOVE)), ("r", 1.0, Tool::Tongs(TONGS))] {
        let foot = Vec3::from(SHOULDER) * v(x, 1.0, 1.0) + v(x * 0.03, -0.17, 0.0);
        let a = k.on(b, |k| k.arm(n, (foot - path[3].0).into(), [180.0, 0.0, 0.0], SIZE, Manner::Bone, tool));
        let (at, way) = at_rest(x);
        let inv = k.rest_of(k.arms[a].foot).inverse();
        k.at_home(a, inv.transform_point3(at).into(), inv.transform_vector3(way).into());
        if n == "l" { glove(k, a, hide); }
    }
    k.bare = false;
}
/// Leather on the inside of a hand, and a cuff that is scorched.
fn glove(k: &mut Bench, a: usize, hide: Stuff) {
    let tool = k.arms[a].tool;
    let h = GLOVE;
    k.on(tool, |k| {
        k.loft(&[([0.0, -h * 0.36, 0.030], [h * 0.46, 0.034], 2.6), ([0.0, -h * 0.58, 0.036], [h * 0.56, 0.048], 2.6), ([0.0, -h * 0.80, 0.030], [h * 0.48, 0.032], 2.6)], [0.0, -1.0, 0.0], 8, hide);
        k.lathe([0.0, 0.060, 0.0], [0.0, -1.0, 0.0], &[[0.086, 0.0], [0.096, 0.020], [0.074, 0.120]], 9, hide.lit(0.7));
    });
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// How far its hands may go after whoever stands there.
const REACHES: [P3; 2] = [[-2.2, 0.35, -2.0], [2.2, 3.2, 0.6]];
/// How long it is about something before it takes up something else.
const ACT: f32 = 24.2;
/// The parts that are there only while somebody is being made.
pub fn hidden(rig: &Rig) -> Vec<Id> {
    let mut v = vec![rig.bone("piece"), rig.bone("shins"), rig.bone("cuffs"), rig.bone("slot"), rig.bone("rivet0"), rig.bone("rivet1")];
    v.extend((0..EYES).map(|i| rig.bone(&format!("eye{i}"))));
    v.push(rig.bone("cart"));
    v.extend((0..4).map(|i| rig.bone(&format!("paper{i}"))));
    v.extend((0..8).map(|i| rig.bone(&format!("stud{i}"))));
    for n in ["shins", "cuffs"] { v.extend((0..2).map(|j| rig.bone(&format!("{n}.rim{j}")))); }
    v
}

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, REACHES);
    throat::alive(rig, p, n, 0);
    let b = |x: &str| rig.bone(x);
    let s = n.seed as u64;
    let (c, own) = (n.clock, idle(n));
    let there = n.heads[0].there;
    // ---- it breathes, from the waist; and holds its breath while it works
    let breath = (n.run * TAU / 6.4).sin();
    p.turn(b("back"), Vec3::X, own * (0.55 * breath + 0.35 * stir(c * 0.13, s ^ 2)));
    p.turn(b("nod"), Vec3::X, 1.6 * breath * own + 2.0 * stir(c * 0.21, s ^ 3));
    p.turn(b("nod"), Vec3::Z, 2.0 * stir(c * 0.17, s ^ 4));
    // (over a brow, or before what is to be seen)
    p.slide(b("specs"), if there { Vec3::new(0.0, 0.21, 0.0) } else { Vec3::new(0.0, -0.10, -0.06) });
    p.turn(b("specs"), Vec3::X, if there { 8.0 } else { 3.0 * stir(c * 0.3, s ^ 5) });
    for i in hidden(rig) { p.grow[i as usize] = Vec3::splat(GONE); }
    // ---- the coals breathe with the bellows, and the lid stands open
    let pumps = (c * TAU / 5.2 + s as f32).sin();
    let glow = 0.40 + 0.16 * (pumps * 0.5 + 0.5) + 0.05 * stir(c * 2.6, s ^ 6);
    p.heat(b("embers"), glow);
    if let Some(l) = rig.lamps.iter().position(|l| l.bone == b("embers")) { p.lamp[l] *= 0.72 + 0.28 * pumps + 0.08 * stir(c * 4.0, s ^ 7); }
    p.turn(b("lid"), Vec3::X, 96.0 + 0.8 * stir(c * 0.4, s ^ 8));
    let squeezed = 0.18 * (1.0 - pumps);
    p.grow[b("bellows") as usize] *= Vec3::new(1.0, 1.0 - squeezed, 1.0);
    p.slide(b("bellows.top"), Vec3::NEG_Y * squeezed * 0.31);
    p.slide(b("water"), Vec3::Y * 0.002 * stir(c * 0.7, s ^ 9));
    // ---- the hammers are never all at the same height; and now and then one of them twitches, as a finger does that knows its part
    for row in 0..2 { for i in 0..ROW {
        let q = b(&format!("ham{row}.{i}"));
        let k = s ^ (row as u64 * 16 + i as u64 + 31);
        let twitch = { let u = (c * 0.31 + (k % 97) as f32 * 0.21).rem_euclid(9.0); if u < 0.5 { (u * TAU).sin().max(0.0) } else { 0.0 } };
        p.turn(q, Vec3::X, (1.2 * stir(c * 0.11, k) + 0.6 * breath - 9.0 * twitch) * own);
    } }
    super::porter_idle::plays(rig, spec, p, n, "last", ACT, &|q, i| practises(rig, q, i), &|q| notices(rig, q));
    cradle::habit(rig, p, n);
}

/// One stroke of one hammer: down on to what lies so far under the top at `t`, and up again.
pub(super) fn stroke(s: &mut Score, rig: &Rig, (row, i): (usize, usize), t: f32, deep: f32, loud: f32) {
    let q = rig.bone(&format!("ham{row}.{i}"));
    let arm = [BARS[0][1] - WORK[2] - FALLS[0], BARS[1][1] - WORK[2] - FALLS[1]][row];
    let down = -LIFTED[row] - (deep / arm).atan().to_degrees();
    s.go(q, Dof::RX, t - 0.075, 0.075, down, Ease::In);
    s.go(q, Dof::RX, t + 0.02, 0.17, -LIFTED[row] * 0.30, Ease::Out);
    s.go(q, Dof::RX, t + 0.22, 0.5, 0.0, Ease::Soft);
    if loud > 0.0 {
        let at = Spot::At(Vec3::new((i as f32 - 5.0) * STEP, WORK[1], WORK[2]));
        // (as on a piano: high on the one side and low on the other; and one of them is a spoon)
        let pitch = if (row, i) == SPOON { 1.9 } else { [1.0f32, 0.80][row] * 2f32.powf((i as f32 - 5.0) * 0.075) };
        s.sound(t, "arm.mill.tack", at, loud, pitch);
    }
}

/// What it does to pass the time: it plays something on the bare last; turns the plate and lays its palm on each of them; stirs the coals; takes a plain one off the shelf and thinks better of it.
fn practises(rig: &Rig, s: &mut Score, i: u64) {
    let (mut l, mut r) = (s.hand(rig.arm("l")), s.hand(rig.arm("r")));
    let beat = crate::score::BEAT;
    match (s.dice.below(97) as u64 + i) % 4 {
        0 => {
            // ---- a tune for two players. They do not agree about how it ends
            let t = beat * 2.0;
            let start = s.dice.int(1, 5) as usize;
            let steps = [0i32, 2, 4, 2, 5, 4, 2, 0, 1, 3, 5, 3, 6, 5, 3, 1];
            for (n, d) in steps.iter().enumerate() {
                let u = t + beat * 0.5 * n as f32;
                stroke(s, rig, (0, (start as i32 + d).clamp(0, 10) as usize), u, 0.004, 0.20);
                if n % 2 == 0 { stroke(s, rig, (1, (start as i32 - 1 + d / 2).clamp(0, 10) as usize), u, 0.004, 0.16); }
            }
            let e = t + beat * 9.0;
            stroke(s, rig, SPOON, e, 0.004, 0.26);
            stroke(s, rig, (1, 0), e + beat * 2.0, 0.004, 0.18);
            s.go(rig.bone("nod"), Dof::RZ, e, 0.5, 9.0, Ease::Soft);
            s.go(rig.bone("nod"), Dof::RZ, e + beat * 2.4, 0.8, 0.0, Ease::Soft);
        }
        1 => {
            // ---- the plate goes round by one, and by one more; at each of them the glove says whether it is still there
            for n in 0..3 {
                let t = 1.2 + 6.0 * n as f32;
                turns_the_wheel(s, rig, t, 1.3, 60.0 * (n + 1) as f32);
                let over = Vec3::from(WORK) + Vec3::new(-0.02, 0.10, 0.02);
                s.point(&l, Way::Dir(Vec3::new(0.30, -0.93, -0.10).normalize()), 1.0);
                s.by(&mut l, t + 2.4, 1.3, Spot::At(over), Ease::Soft, [0.0, 0.25, 0.0]);
                s.by(&mut l, t + 3.0, 0.4, Spot::At(over - Vec3::Y * 0.075), Ease::Soft, [0.0; 3]);
                s.open(&l, 0.35, 0.3, Ease::Soft);
                s.sound(t + 3.0, "arm.mill.glove", Spot::At(WORK.into()), 0.22, 0.9);
                s.by(&mut l, t + 4.2, 0.5, Spot::At(over + Vec3::Y * 0.12), Ease::Out, [0.0; 3]);
                s.open(&l, 0.7, 0.3, Ease::Soft);
            }
            s.home(&mut l, 1.8);
            turns_the_wheel(s, rig, 19.4, 2.6, 0.0);
        }
        2 => {
            // ---- the coals want turning over
            let grid = Vec3::from(COALS);
            s.point(&r, Way::Dir(Vec3::new(0.26, -0.92, -0.26).normalize()), 1.6);
            s.by(&mut r, 2.6, 2.2, Spot::At(grid + Vec3::new(-0.16, 0.12, 0.04)), Ease::Soft, [0.1, 0.4, 0.0]);
            for n in 0..4 {
                let t = 3.4 + 1.5 * n as f32;
                let o = Vec3::new(s.dice.range(-0.22, 0.20), -0.045, s.dice.range(-0.12, 0.14));
                s.by(&mut r, t, 0.6, Spot::At(grid + o), Ease::Oil, [0.0, 0.03, 0.0]);
                s.sound(t, "arm.mill.poise", Spot::At(grid + o), 0.22, 0.7);
                s.fx(t, 0.9, Fx::Embers, Spot::At(grid + o), [0.0, 1.0, 0.0], 0.5);
                s.go(rig.bone("embers"), Dof::Heat, t, 0.3, 0.26, Ease::Out);
                s.go(rig.bone("embers"), Dof::Heat, t + 0.4, 1.0, 0.0, Ease::Soft);
            }
            s.home(&mut r, 2.4);
        }
        _ => {
            // ---- a plain one off the shelf; it is held to the lamp, knocked on, and put back
            let q = rig.bone("plain");
            let was = crate::phrases::made_at(rig, q);
            let lies = crate::phrases::lies_in(GLOVE * 0.86, Vec3::new(0.0, 0.10, 0.012), Vec3::new(0.20, -0.55, 0.80), Vec3::X);
            s.fetches(rig, &mut l, q, lies, was, 3.0, 2.4, "arm.mill.plate");
            let looks = Affine3A::from_rotation_translation(Quat::from_rotation_y(0.4) * Quat::from_rotation_x(-0.35), Vec3::new(-0.40, 2.10, 0.02));
            s.carries(rig, &mut l, lies, looks, 5.8, 2.2, Ease::Soft, [0.0, 0.1, -0.2]);
            for n in 0..3 { stroke(s, rig, (1, 1 + n), 7.2 + 0.45 * n as f32, -0.16, 0.0); s.sound(7.2 + 0.45 * n as f32, "arm.mill.tap", Spot::At(Vec3::new(-0.3, 2.0, 0.05)), 0.25, 1.3); }
            let turned = Affine3A::from_rotation_translation(Quat::from_rotation_y(2.7) * Quat::from_rotation_x(0.2), Vec3::new(-0.42, 2.08, 0.0));
            s.carries(rig, &mut l, lies, turned, 10.6, 1.4, Ease::Soft, [0.0; 3]);
            s.puts_back(rig, &mut l, q, lies, was, 14.6, 2.6, "arm.mill.plate");
            s.home(&mut l, 2.2);
        }
    }
}
pub(super) fn turns_the_wheel(s: &mut Score, rig: &Rig, t: f32, long: f32, deg: f32) -> f32 {
    let hub = Spot::At(Vec3::new(WHEEL[0], WHEEL[1] - 0.1, WHEEL[2]));
    s.hum_to(t, long, "arm.on.mill.ringgear", hub, [0.22, 0.16], [0.9, 0.7]);
    s.sound(t + long, "arm.mill.pawl", hub, 0.34, 0.8);
    s.go(rig.bone("wheel"), Dof::RY, t, long, deg, Ease::Soft)
}
/// Somebody comes: the hammers stop where they are, and it looks at them; first at their feet.
fn notices(rig: &Rig, s: &mut Score) {
    let you = Spot::On(rig.bone("you"), Vec3::ZERO);
    let feet = Spot::On(rig.bone("you.near"), Vec3::ZERO);
    let mut l = s.hand(rig.arm("l"));
    s.leaves(l.arm, 0.4);
    for row in 0..2 { for i in 0..ROW { s.go(rig.bone(&format!("ham{row}.{i}")), Dof::RX, 0.15 + 0.012 * i as f32, 0.35, 5.0, Ease::Snap); } }
    s.sound(0.2, "arm.mill.ratchet", Spot::At(WORK.into()), 0.16, 1.4);
    s.heeds(rig.bone("specs"), 0.3, 0.7, Some(feet.off([0.0, -1.3, 0.0])), 34.0, 26.0);
    s.heeds(rig.bone("specs"), 2.6, 0.8, Some(you), 34.0, 26.0);
    // ---- it holds out the glove, as for a shoe
    s.point(&l, Way::Dir(Vec3::new(-0.15, -0.55, -0.82).normalize()), 1.2);
    s.by(&mut l, 2.4, 1.6, feet.off([-0.45, -0.55, 0.70]), Ease::Soft, [-0.2, 0.2, 0.0]);
    s.open(&l, 0.9, 0.6, Ease::Soft);
    s.roll(&l, 170.0, 1.0, Ease::Soft);
    s.wait(&mut l, 2.2);
    s.open(&l, 0.45, 0.8, Ease::Soft);
    s.by(&mut l, 7.0, 1.0, feet.off([-0.45, -0.45, 0.85]), Ease::Soft, [0.0; 3]);
    s.end(12.0);
}
