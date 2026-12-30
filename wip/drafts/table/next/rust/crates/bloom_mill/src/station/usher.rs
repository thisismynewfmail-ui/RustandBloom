//! The usher. Somebody tall who holds a chair for one, and bows: eleven vertebrae out of an iron shoe, bent right over, two tails of plate hanging from them, and where a face would be a hooded lamp
//! as large as an orange, the only light on the Edge until one sits. On one arm it has a glove of felt, on the other a brass ring with six bolts. One of the tails was a street sign.
//!
//! Whoever is to become something comes in a frame, as everybody does ([`Dock`]), and leaves at a table for two ([`cradle`]): what they were on the chair, their head at the other end, turned round, and
//! nine leads between them. It is done with great courtesy. Nothing is taken from them but the seat they sat in alone.
//!
//! The table comes down from the deck above by a lift of its own and stands so that its chair is under the dock. The empty frame goes up by the lift beside it. The one at the end of the Edge is for
//! whoever comes back, and has somebody get up again.

use super::cradle::{self, beats, faces_fire, fine, round_an_arm, strand, Table, GRIP};
use super::cradle_asks::{goes_wrong, Gap};
use super::dock::{self, Dock};
use super::*;
use crate::dice::stir;
use crate::arm::{Make as Manner, Size, Tool};
use crate::body::{Part, FINGERS, J, THUMB, WRIST};
use crate::kit::{Id, F, P3};
use crate::paint::{Ramp, Rgba, Stuff, Weave};
use crate::phrases::{made_at, stood};
use crate::rig::{Reach, Rests, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Limb, Voice, Voice::*, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::cell::Cell;
use std::f32::consts::{PI, TAU};
use Temper::*;

pub const MAKE: Make = Make {
    id: "usher",
    name: "the usher",
    sort: Sort::Station,
    room: [6.4, 5.2, 5.8],
    options: &[
        Choice { id: "sit", name: "Take a seat", about: "A quarter turn to the left, and she sits opposite herself. Then she is asked to raise a hand.", takes: takes::BODY },
        Choice { id: "slow", name: "Let her guess", about: "The lamp stays on the empty cup, and she is asked who she thinks is coming.", takes: takes::BODY },
        Choice { id: "asleep", name: "Off first", about: "A key in the nape. She is told nothing, and a cloth goes over the cup.", takes: takes::BODY },
        Choice { id: "brisk", name: "In a hurry", about: "For whoever will not sit down. The ring has teeth. It costs a grade.", takes: takes::BODY },
        Choice { id: "back", name: "Somebody has thought better of it", about: "Before the quarter turn, and not after: up into the frame again, and off with a bell.", takes: takes::BODY },
        Choice { id: "again", name: "Would you get up, please", about: "For whoever comes back with her own head in something. She is let out of it, and it goes over the edge.", takes: takes::BODY | takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [1.7, 16.0, 5.0, 5.4],
};

// ------------------------------------------------------------------------------------------------ where everything is

/// Where the middle of the table stands: its chair is under the dock.
pub const AT: P3 = [-0.52, 0.0, -0.75];
/// The table comes in here, from above.
pub const LIFT: P3 = [0.0, dock::RAIL, -2.9];
/// The middle line of whoever it is that stands there.
const X: f32 = -0.35;
/// How high an ankle is over the floor that stands on the foot of the table.
const FOOT: f32 = 0.205;
/// How far the frame swings out before the chair, and how far back when they sit on it, in degrees; and how far it draws back along its rail before it goes up, in metres.
const AHEAD: f32 = 11.0;
const BEHIND: f32 = 1.5;
const CLEAR: f32 = 0.44;
/// They stand a little to the side of the chair, towards the table: before it stands a rib.
const ASIDE: f32 = -0.15;
const SIZE: Size = Size { upper: 1.74, fore: 1.70, heft: 0.130 };
pub const HAND: f32 = 0.42;
/// Its shoulders, as they are when it stands still; the end of its neck, where the lamp hangs from; and where the lamp is by itself.
const SHOULDER: P3 = [0.60, 4.02, 1.06];
const NAPE: P3 = [X, 3.86, 0.18];
const LAMP: P3 = [X + 0.10, 2.95, -0.10];
/// Behind it the Edge ends: whatever is tipped over here falls into the second furnace.
pub const FALL: P3 = [0.0, 1.4, 2.62];

const FELT: Ramp = [0x4A4A46, 0x66665F, 0x83837A, 0xA09F94, 0xBCBAAE, 0xD6D3C8];
const SIGN: Ramp = [0x0E1C38, 0x142A54, 0x1C3A70, 0x284C8C, 0x3E64A6, 0x6A8AC0];

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.rust(0.06, 5.0) } else { S::BONE.rust(0.07, 6.0) };
    let brass = if black { S::STEEL.rust(0.04, 4.0) } else { S::BRASS.rust(0.05, 4.0) };
    let iron = S::BLACK_IRON.rust(0.08, 6.0).run(0.3);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    idle::build(k);
    // (the table before every arm: what a hand goes to has to be there when it is the hand's turn)
    cradle::build_at(k, s, AT);
    // ---- the Edge: chequered stone, a brass line in it, and behind a parapet with a gap
    for i in 0..8 { for j in 0..6 { let odd = (i + j) % 2 == 0; k.cube([-2.8 + 0.8 * i as f32, 0.006, -2.0 + 0.8 * j as f32], [0.790, 0.020, 0.790], if odd { S::ENAMEL.rust(0.03, 5.0).dyed(if black { 0x8A8C90 } else { 0xB8B09A }, 0.6) } else { S::PLATE_DARK.rust(0.03, 5.0) }); } }
    k.cube([0.0, 0.014, -2.42], [6.36, 0.012, 0.050], brass);
    k.both(|k| { k.cube([2.02, 0.48, 2.46], [2.20, 0.92, 0.20], S::PLATE_DARK).band(F::Front, 0.0, 0.06, brass); k.cube([2.02, 0.97, 2.46], [2.24, 0.06, 0.28], iron); });
    k.block([2.02, 0.0, 2.46], [2.2, 1.0, 0.2]);
    k.block([-2.02, 0.0, 2.46], [2.2, 1.0, 0.2]);
    // ---- an iron shoe, laced; and out of it the spine
    k.loft(&[([X, 0.03, 2.26], [0.44, 0.26], 2.6), ([X, 0.03, 1.90], [0.46, 0.94], 2.4)], [0.0, 1.0, 0.0], 12, iron);
    k.loft(&[([X, 0.02, 1.86], [0.48, 1.10], 2.8), ([X, 0.10, 1.86], [0.48, 1.10], 2.8), ([X, 0.20, 1.92], [0.44, 0.96], 2.4), ([X, 0.34, 2.06], [0.38, 0.62], 2.2), ([X, 0.52, 2.12], [0.32, 0.44], 2.2), ([X, 0.62, 2.12], [0.34, 0.46], 2.2)], [0.0, 1.0, 0.0], 14, iron);
    for i in 0..4 { let (y, z) = (0.27 + 0.075 * i as f32, 1.66 + 0.085 * i as f32); k.beam([X - 0.10, y, z], [X + 0.10, y + 0.02, z + 0.015], 0.018, 0.012, S::HIDE); for x in [-0.11f32, 0.11] { k.bolt([X + x, y + 0.01, z], [0.0, 0.6, -0.8], 0.012, brass); } }
    k.block([X, 0.0, 1.95], [0.6, 2.2, 1.2]);
    let tall = k.bone("tall", [X, 0.5, 2.12]);
    let line = [v(0.0, 0.45, 2.12), v(0.02, 1.10, 2.28), v(-0.02, 1.90, 2.32), v(0.0, 2.75, 2.16), v(0.0, 3.45, 1.78), v(0.0, 3.92, 1.22), v(0.0, 4.10, 0.66), v(0.0, 3.90, 0.18)].map(|p| p + Vec3::X * X);
    let soft = crate::shapes::curve(&line, 5);
    let long: f32 = soft.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let one = throat::vertebra(k, bone);
    let at = |i: f32| crate::shapes::along(&soft, long * i / 11.0);
    let put = |k: &mut Bench, i: usize, from: Vec3| {
        let (c, d) = at(i as f32 + 0.5);
        let w = 0.40 - 0.014 * i as f32;
        // (its spurs look back and up, away from whoever it bows to)
        let back = v(0.0, 0.55, 1.0);
        let z = (back - d * d.dot(back)).normalize();
        k.put(&one, Affine3A::from_mat3_translation(glam::Mat3::from_cols(d.cross(z), d, z) * glam::Mat3::from_diagonal(v(w, long / 11.0 * 1.05, w)), c - from));
    };
    let foot = v(X, 0.5, 2.12);
    k.on(tall, |k| {
        for i in 0..7 { put(k, i, foot); }
        for z in [-1.0f32, 1.0] { let p: Vec<(Vec3, f32)> = (0..8).map(|i| { let (c, _) = at(i as f32 * 0.95 + 0.2); (c + v(z * 0.10, 0.0, -0.09) - foot, if i == 0 || i == 7 { 0.010 } else { 0.024 }) }).collect(); k.gut(&p, 5, S::SINEW_DARK); }
    });
    let (hip, _) = at(7.0);
    let bend = k.on(tall, |k| k.bone("bend", (hip - foot).into()));
    k.on(bend, |k| {
        for i in 7..11 { put(k, i, hip); }
        // the shoulders: a yoke like a coat hanger, and that is what it is
        let y = |x: f32, h: f32, z: f32| v(X + x, h, z) - hip;
        k.gut(&[(y(-SHOULDER[0], SHOULDER[1], SHOULDER[2]), 0.080), (y(-0.34, 4.20, 1.02), 0.060), (y(0.0, 4.28, 0.98), 0.075), (y(0.34, 4.20, 1.02), 0.060), (y(SHOULDER[0], SHOULDER[1], SHOULDER[2]), 0.080)], 8, bone);
        k.gut(&[(y(0.0, 4.28, 0.98), 0.024), (y(0.02, 4.44, 1.00), 0.022), (y(0.09, 4.54, 1.02), 0.020), (y(0.14, 4.46, 1.04), 0.016)], 6, S::STEEL);
        // where a head would be on: a socket for a neck, and a bow tie of tin
        let (e, d) = at(10.98);
        k.lathe((e - hip - d * 0.02).into(), d.into(), &[[0.10, 0.0], [0.13, 0.02], [0.13, 0.05], [0.07, 0.09], [0.045, 0.10]], 10, iron);
        k.gut(&[(e - hip + v(0.0, 0.10, -0.02), 0.020), (e - hip + v(0.09, 0.12, -0.04), 0.036), (e - hip + v(0.15, 0.12, -0.03), 0.040)], 6, if black { S::ENAMEL_RED } else { S::PLATE_DARK });
        k.gut(&[(e - hip + v(0.0, 0.10, -0.02), 0.020), (e - hip + v(-0.09, 0.12, -0.04), 0.036), (e - hip + v(-0.15, 0.12, -0.03), 0.040)], 6, if black { S::ENAMEL_RED } else { S::PLATE_DARK });
    });
    tails(k, bend, hip, black);
    // ---- the lamp, on a neck that is paid out as far as it is wanted
    let torch = k.part("torch", LAMP, |k| {
        k.lathe([0.0, 0.075, 0.0], [0.0, -1.0, 0.0], &[[0.018, 0.0], [0.030, 0.012], [0.058, 0.040], [0.074, 0.085], [0.080, 0.120], [0.072, 0.118], [0.050, 0.050]], 12, if black { S::PLATE_DARK } else { S::ENAMEL_GREEN.rust(0.10, 5.0) });
        k.lathe([0.0, 0.030, 0.0], [0.0, -1.0, 0.0], &[[0.020, 0.0], [0.046, 0.030], [0.050, 0.055], [0.034, 0.084], [0.010, 0.096]], 10, if black { S::LAMP_COLD } else { S::LAMP_AMBER.dyed(0xFFE2B4, 0.7).lit(1.4) });
        k.gut(&[(v(-0.066, -0.020, -0.050), 0.004), (v(-0.040, -0.072, -0.030), 0.004), (v(0.040, -0.072, -0.030), 0.004), (v(0.066, -0.020, -0.050), 0.004)], 4, S::STEEL);
        k.gut(&[(v(-0.050, -0.020, 0.066), 0.004), (v(-0.030, -0.072, 0.040), 0.004), (v(0.030, -0.072, 0.040), 0.004), (v(0.050, -0.020, 0.066), 0.004)], 4, S::STEEL);
        k.lamp([0.0, -0.09, 0.0], if black { [0.62, 0.82, 1.0] } else { [1.0, 0.76, 0.44] }, 4.2);
    });
    let (e, d) = at(10.98);
    k.strand("neck", (bend, (e - hip).into(), d.into()), (torch, [0.0, 0.075, 0.0], [0.0, 1.0, 0.0]), 2.60, 16, 0.030, 6, true, [0.75, 0.55, 0.004], S::HOSE);
    // ---- its arms: they go out sideways, like the arms of whoever holds a coat for one
    let (l, r) = k.on(bend, |k| {
        let f = |x: f32| (v(X + x * SHOULDER[0], SHOULDER[1], SHOULDER[2]) - hip).into();
        (k.long_arm("glove", f(-1.0), [0.0, 0.0, 90.0], SIZE, Manner::Bone, Tool::Hand(HAND)), k.long_arm("ringer", f(1.0), [0.0, 0.0, -90.0], SIZE, Manner::Bone, Tool::Bare(HAND)))
    });
    for (a, x) in [(l, -1.0f32), (r, 1.0)] {
        let foot = k.rest_of(k.arms[a].foot).inverse();
        let (tip, way) = home(x);
        k.at_home(a, foot.transform_point3(tip).into(), foot.transform_vector3(way).into());
    }
    glove(k, l);
    ring(k, r, bone, brass);
    // ---- a key for the nape, on its chain at the shoe; and a cloth over the wrist, as waiters have it
    k.part("key", [X + 0.30, 1.02, 1.62], |k| {
        k.lathe([0.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[[0.010, 0.0], [0.010, 0.10], [0.014, 0.105], [0.014, 0.125]], 6, brass);
        k.cube([0.0, 0.052, 0.0], [0.086, 0.052, 0.012], brass);
        k.tube([-0.070, 0.052, 0.0], [0.070, 0.052, 0.0], 0.009, 6, brass);
    });
    k.gut(&[(v(X + 0.30, 0.0, 1.62), 0.030), (v(X + 0.31, 0.50, 1.63), 0.016), (v(X + 0.30, 0.96, 1.64), 0.022)], 6, bone);
    k.gut(&[(v(X + 0.30, 0.96, 1.64), 0.012), (v(X + 0.24, 1.075, 1.62), 0.010), (v(X + 0.36, 1.075, 1.62), 0.010)], 5, S::STEEL);
    // (what waits there while nobody sits: an open book on a stand, with the names of the evening)
    k.gut(&[(v(1.95, 0.0, 0.62), 0.070), (v(1.95, 0.10, 0.62), 0.034), (v(1.95, 0.80, 0.60), 0.026), (v(1.95, 1.02, 0.58), 0.040)], 7, bone);
    k.cube_r([1.95, 1.08, 0.56], [0.50, 0.026, 0.36], [24.0, 0.0, 0.0], iron);
    k.part_r("book", [1.95, 1.105, 0.552], [24.0, 0.0, 0.0], |k| {
        let c = |x: f32, z: f32| v(x, 0.012 - (x.abs() - 0.11).abs() * 0.06, z);
        for x in [-1.0f32, 1.0] { fine(k, if x > 0.0 { [c(0.225, 0.15), c(0.225, -0.15), c(0.005, -0.15), c(0.005, 0.15)] } else { [c(-0.005, 0.15), c(-0.005, -0.15), c(-0.225, -0.15), c(-0.225, 0.15)] }, Vec3::Y, 24, 32, S::SHELL, |t| {
            let (paper, ink, red): (Rgba, Rgba, Rgba) = ([212, 204, 184, 255], [44, 38, 34, 255], [150, 40, 30, 255]);
            for y in 0..t.h { for x in 0..t.w { t.put(x, y, paper); } }
            for y in 0..12 { let n = 8 + (y * 7 + if x > 0.0 { 3 } else { 0 }) % 11; for q in 0..n { if q % 6 != 5 { t.put(3 + q, 4 + y * 2, ink); } } if y < 9 || x < 0.0 { for q in 2..t.w - 2 { if (q + y) % 3 != 0 { t.put(q, 4 + y * 2, red); } } } }
        }); }
    });
    k.block([1.95, 0.0, 0.6], [0.3, 1.1, 0.3]);
    // ---- what the leads are paid out of when a head goes over the table
    let e = k.part("payer", [0.0, 0.6, 1.4], |k| { k.lathe([0.0, -0.012, 0.0], [0.0, 1.0, 0.0], &[[0.040, 0.0], [0.074, 0.004], [0.074, 0.016], [0.050, 0.022]], 10, S::STEEL); });
    let collar = k.bones.iter().rposition(|b| b.name == "cradle.collar").expect("it has been made") as Id;
    for i in 0..3 {
        let a = (i as f32 - 1.0) * 0.9;
        strand(k, &format!("pay{i}"), (collar, v(a.sin() * 0.058, 0.040, -a.cos() * 0.058), v(a.sin() * 0.55, 0.55, -a.cos() * 0.9)), (e, v(a.sin() * 0.045, -0.010, 0.045 * a.cos()), v(0.0, -1.0, 0.25)), 1.60, 8, 0.0095, std::array::from_fn(|j| cradle::lead(i * 3 + j)), 70 + i as u64);
    }
    k.socket("in.1", LIFT, [0.0, 0.0, 1.0]);
    k.socket("out.1", [-2.6, dock::RAIL, -2.9], [0.0, 1.0, 0.0]);
    k.socket("fall", FALL, [0.0, -1.0, 1.0]);
    dock::build(k, s);
}
/// How its two hands are held when there is nothing in them: the glove as if it had a chair by the back, the ring behind.
fn home(x: f32) -> (Vec3, Vec3) {
    if x < 0.0 { let way = Vec3::new(0.30, -0.86, -0.42).normalize(); (Vec3::new(-0.62, 1.52, 0.42), way) } else { let way = Vec3::new(-0.10, -0.66, -0.74).normalize(); (Vec3::new(1.02, 1.42, 0.30), way) }
}

/// Two tails of plate, in two pieces each. The one was a street sign.
fn tails(k: &mut Bench, on: Id, hip: Vec3, black: bool) {
    for i in 0..2 {
        let x = i as f32 * 2.0 - 1.0;
        let m = if i == 0 { S::PLATE_DARK.rust(0.10, 8.0) } else { Stuff::new(SIGN, Weave::Enamel).into(S::RUSTED.ramp, 0.14, 7.0).run(0.6).polish(0.4) };
        let top = Vec3::new(X + x * 0.20, 3.42, 1.98) - hip;
        let q = k.on(on, |k| k.part_r(&format!("tail{i}"), top.into(), [4.0, 0.0, x * 2.5], |k| {
            k.tube([-0.17, 0.0, 0.0], [0.17, 0.0, 0.0], 0.030, 7, S::STEEL);
            k.hull([[-0.16, -1.15, 0.030], [0.16, -1.15, 0.030], [0.16, -1.15, 0.052], [-0.16, -1.15, 0.052], [-0.17, 0.0, -0.010], [0.17, 0.0, -0.010], [0.17, 0.0, 0.012], [-0.17, 0.0, 0.012]], m);
            if i == 1 { sign(k, 0.0, -1.15, 0.0525, "LAMP ST", black); }
            for y in [-0.10f32, -0.60] { for x in [-0.12f32, 0.12] { k.bolt([x, y, 0.016 + 0.018 * -y], [0.0, 0.0, 1.0], 0.014, S::STEEL); } }
        }));
        k.on(q, |k| k.part(&format!("tail{i}.end"), [0.0, -1.16, 0.041], |k| {
            k.tube([-0.16, 0.0, 0.0], [0.16, 0.0, 0.0], 0.022, 6, S::STEEL);
            // (cut slantwise, as tails are)
            let (a, b) = if i == 0 { (-1.28f32, -0.98f32) } else { (-0.98, -1.28) };
            k.hull([[-0.20, a, 0.045], [0.20, b, 0.045], [0.20, b, 0.065], [-0.20, a, 0.065], [-0.16, -0.01, -0.011], [0.16, -0.01, -0.011], [0.16, -0.01, 0.011], [-0.16, -0.01, 0.011]], m);
        }));
    }
}
/// White letters on blue, on end: it was at the corner of a house for a hundred years.
fn sign(k: &mut Bench, top: f32, foot: f32, z: f32, words: &str, black: bool) {
    // (what is to its left above when one lays one's head on one's shoulder)
    let c = [Vec3::new(-0.13, top - 0.06, z - 0.036), Vec3::new(0.13, top - 0.06, z - 0.036), Vec3::new(0.13, foot + 0.05, z), Vec3::new(-0.13, foot + 0.05, z)];
    fine(k, c, Vec3::Z, 66, 16, Stuff::new(SIGN, Weave::Enamel), |t| {
        let (blue, white): (Rgba, Rgba) = (if black { [26, 28, 34, 255] } else { [30, 58, 112, 255] }, [226, 226, 214, 255]);
        for y in 0..t.h { for x in 0..t.w { let e = x == 1 || y == 1 || x == t.w - 2 || y == t.h - 2; t.put(x, y, if e { white } else { blue }); } }
        t.write(5, 3, words, 2, white);
        for (x, y) in [(18, 9), (19, 9), (19, 10), (44, 4), (45, 4), (45, 5), (44, 5), (60, 12)] { t.put(x, y, [70, 40, 26, 255]); }
    });
}

/// Felt over its palm and its fingers.
fn glove(k: &mut Bench, arm: usize) {
    let m = Stuff::new(FELT, Weave::Cast).run(0.15).polish(0.02).grain(0.7).edge(0.4);
    let (tool, s) = (k.arms[arm].tool, HAND);
    k.on(tool, |k| {
        k.loft(&[([0.0, s * 0.02, 0.0], [s * 0.34, s * 0.34], 2.2), ([0.0, -s * 0.10, 0.0], [s * 0.30, s * 0.28], 2.2), ([0.0, -s * 0.26, 0.0], [s * 0.42, s * 0.30], 2.4), ([0.0, -s * 0.60, 0.0], [s * 0.62, s * 0.30], 2.8), ([0.0, -s * 0.745, 0.0], [s * 0.60, s * 0.26], 3.0)], [0.0, -1.0, 0.0], 12, m);
        k.lathe([0.0, s * 0.06, 0.0], [0.0, -1.0, 0.0], &[[s * 0.20, 0.0], [s * 0.215, s * 0.03], [s * 0.20, s * 0.07]], 12, m);
        for i in 0..3 { k.bolt([s * (-0.10 + 0.10 * i as f32), -s * 0.34, -s * 0.165], [0.0, 0.0, -1.0], s * 0.018, m); }
    });
    for i in 0..5 {
        let thumb = i == 4;
        let (l, r) = if thumb { (s * 0.40, s * 0.090) } else { (s * [0.36, 0.41, 0.40, 0.33][i], s * 0.074) };
        let (a, b) = (k.bones.iter().rposition(|b| b.name == format!("glove.f{i}")).expect("it has fingers") as Id, k.bones.iter().rposition(|b| b.name == format!("glove.f{i}a")).expect("with two joints") as Id);
        k.on(a, |k| { k.gut(&[(Vec3::new(0.0, 0.01, 0.0), r * 1.05), (Vec3::new(0.0, -l * 0.45, -l * 0.24), r * 0.95), (Vec3::new(0.0, -l * 0.94, -l * 0.30), r)], 7, m); });
        k.on(b, |k| { k.gut(&[(Vec3::ZERO, r * 0.98), (Vec3::new(0.0, -l * 0.34, l * 0.10), r * 0.92), (Vec3::new(0.0, -l * 0.62, l * 0.42), r * 0.80), (Vec3::new(0.0, -l * 0.72, l * 0.62), r * 0.45)], 7, m); });
    }
}
/// How the ring is held: its middle at the end of the tool, its axis across it, its mouth away from the arm.
fn ring_lies() -> Affine3A {
    stood(Vec3::Z * HAND, Vec3::Z, Vec3::X).inverse()
}
/// A brass ring in two halves with six bolts, that turns in a fork; and teeth, for whoever is in a hurry.
fn ring(k: &mut Bench, arm: usize, bone: Stuff, brass: Stuff) {
    let tool = k.arms[arm].tool;
    let x = ring_lies();
    k.on(tool, |k| k.within(x, |k| {
        // the fork, open in front, with rollers
        let arc = |r: f32, y: f32, from: f32, to: f32, n: usize| -> Vec<P3> { (0..=n).map(|i| { let a = (from + (to - from) * i as f32 / n as f32).to_radians(); [a.sin() * r, y, a.cos() * r] }).collect() };
        for y in [-0.030f32, 0.030] { k.pipe(&arc(0.212, y, -112.0, 112.0, 12), 0.011, 6, S::STEEL); }
        for a in [-110.0f32, -55.0, 0.0, 55.0, 110.0] { let (s, c) = a.to_radians().sin_cos(); k.tube([s * 0.212, -0.036, c * 0.212], [s * 0.212, 0.036, c * 0.212], 0.017, 7, brass); }
        k.gut(&[(Vec3::new(0.0, 0.0, 0.205), 0.040), (Vec3::new(0.0, 0.0, 0.28), 0.030), (Vec3::new(0.0, 0.0, 0.40), 0.046)], 7, bone);
        for s in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(s * 0.03, 0.0, 0.30), 0.012), (Vec3::new(s * 0.12, 0.0, 0.25), 0.012), (Vec3::new(s * 0.185, 0.0, 0.14), 0.010)], 5, S::SINEW_DARK); }
        let ring = k.bone("ring", [0.0; 3]);
        k.on(ring, |k| for (n, s) in [("ring.l", -1.0f32), ("ring.r", 1.0)] {
            // (each hangs from a pin behind)
            let q = k.bone(n, [0.0, 0.0, 0.176]);
            k.on(q, |k| k.moved([0.0, 0.0, -0.176], |k| {
                for i in 0..6 {
                    let a = (s * (15.0 + 30.0 * i as f32)).to_radians();
                    let (sn, c) = a.sin_cos();
                    k.cube_r([sn * 0.160, 0.0, c * 0.160], [0.092, 0.054, 0.034], [0.0, a.to_degrees(), 0.0], brass);
                }
                k.tube([0.0, -0.034 + 0.034 * (s + 1.0) * 0.5, 0.176], [0.0, 0.034 * (s + 1.0) * 0.5, 0.176], 0.018, 7, S::STEEL);
                k.cube([s * 0.016, 0.0, -0.178], [0.022, 0.044, 0.040], S::STEEL);
            }));
            k.on(q, |k| for i in 0..3 {
                let j = if s < 0.0 { i } else { i + 3 };
                let a = s * (30.0 + 60.0 * i as f32);
                let (sn, c) = a.to_radians().sin_cos();
                k.part_r(&format!("bolt{j}"), [sn * 0.182, 0.0, c * 0.182 - 0.176], [0.0, a, 0.0], |k| {
                    k.lathe([0.0, 0.0, 0.040], [0.0, 0.0, -1.0], &[[0.018, 0.0], [0.020, 0.010], [0.020, 0.030], [0.0095, 0.036], [0.0095, 0.080], [0.003, 0.092]], 6, S::STEEL);
                    k.tube([-0.030, 0.0, 0.026], [0.030, 0.0, 0.026], 0.006, 5, brass);
                });
                // (behind each bolt a tooth, folded away)
                k.part_r(&format!("tooth{j}"), [sn * 0.140, 0.024, c * 0.140 - 0.176], [0.0, a, 0.0], |k| { k.cone([0.0, 0.0, 0.012], [0.0, 0.0, -0.050], 0.016, 0.002, 4, S::BLADE); });
            });
        });
    }));
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// So long is what it practises while nobody is there.
const REHEARSAL: f32 = beats(32.0);
/// How far open the ring stands by itself: its two halves, degrees.
const WIDE: f32 = 62.0;

/// Where the lamp is, and what it shines on: for its place and turn.
fn shines(at: Vec3, to: Vec3) -> (Spot, Quat) {
    (Spot::At(at), Quat::from_rotation_arc(Vec3::NEG_Y, (to - at).normalize_or(Vec3::NEG_Y)))
}
fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, [[-1.6, 1.0, -2.2], [1.6, 2.6, 0.4]]);
    cradle::habit(rig, p, n);
    dock::habit(rig, p, n);
    let (c, sd) = (n.clock, n.seed as u64);
    let free = idle(n);
    let breath = (c * 0.62).sin();
    let b = |x: &str| rig.bone(x);
    p.turn(b("tall"), Vec3::X, 0.5 * breath + stir(c * 0.13, sd ^ 1) * 0.6);
    p.turn(b("tall"), Vec3::Z, stir(c * 0.11, sd ^ 2) * 0.8);
    // ---- it bows to whoever comes near; and for as long as they stay it stays down
    let near = since(n.clocks.near, 1.1, 1.8) * free;
    p.turn(b("bend"), Vec3::X, -1.5 - 1.2 * breath - 9.0 * near);
    for i in 0..2 { let s = sd ^ (10 + i as u64); p.turn(b(&format!("tail{i}")), Vec3::X, stir(c * 0.4, s) * 2.0 + 1.5 * breath + 7.0 * near); p.turn(b(&format!("tail{i}.end")), Vec3::X, stir(c * 0.5, s ^ 7) * 4.0 - 5.0 * near); }
    for (n, x) in [("ring.l", -1.0f32), ("ring.r", 1.0)] { p.turn(b(n), Vec3::Y, x * (WIDE + 2.0 * breath)); }
    for j in 0..6 { p.slide(b(&format!("bolt{j}")), Vec3::ZERO); p.grow[b(&format!("tooth{j}")) as usize] = Vec3::splat(GONE); }
    for x in ["payer", "pay0.0"] { let _ = x; }
    p.grow[b("payer") as usize] = Vec3::splat(GONE);
    // ---- the lamp goes from the chair that is not there to whoever comes along the Edge; and it is they whom it looks at if they stop
    let you = n.eyes.unwrap_or(Vec3::new(0.4, 1.6, -4.2));
    let u = c * 0.11 + sd as f32 * 0.37;
    let about = Vec3::new(X + 0.10 + 0.5 * (u * TAU).sin(), 0.5, -0.8 + 0.3 * stir(c * 0.2, sd ^ 21));
    let slow = Vec3::new(stir(c * 0.23, sd ^ 22) * 0.10, stir(c * 0.19, sd ^ 23) * 0.06, stir(c * 0.21, sd ^ 24) * 0.08);
    let at = Vec3::from(LAMP) + slow + Vec3::new(0.10, -0.75, -0.62) * near;
    let (spot, q) = shines(at, about.lerp(you - Vec3::Y * 0.1, near));
    let t = b("torch");
    p.rides.push((t, Rests { from: (spot, q), to: (spot, q), mix: 1.0, arc: Vec3::ZERO, grow: 1.0 }));
    if let Some(o) = p.cords.get_mut(rig.cord("neck")) { o.long = Some(Vec3::from(NAPE).distance(at) * 1.13 + 0.05); }
    if let Some(l) = rig.lamps.iter().position(|l| l.bone == t) { p.lamp[l] *= 0.95 + 0.05 * stir(c * 5.0, sd ^ 25); }
    // ---- a page of the book turns up at its corner whenever somebody goes by
    p.turn(b("book"), Vec3::Z, 0.4 * stir(c * 0.6, sd ^ 26));
    // ---- its hands
    for (a, x) in [(rig.arm("glove"), -1.0f32), (rig.arm("ringer"), 1.0)] {
        let (tip, way) = home(x);
        let o = Vec3::new(stir(c * 0.31, sd ^ 31) * 0.02, 0.018 * breath, stir(c * 0.27, sd ^ 33) * 0.02);
        let (s, w) = (Spot::At(tip + o), Way::Dir(way));
        p.reach[a] = Some(Reach { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll: 0.0, open: 0.30 + 0.05 * breath, shake: Vec3::ZERO });
    }
    cradle::practises(rig, sp, p, n, MAKE.id, REHEARSAL, &[], &|s, i| rehearses(s, rig, i));
}
/// What it practises: it draws up a chair that is not there; it lays a quarter turn on nobody; it bows, and waits, and is not thanked.
fn rehearses(s: &mut Score, rig: &Rig, i: u64) {
    let (mut l, mut r) = (s.hand(rig.arm("glove")), s.hand(rig.arm("ringer")));
    let bend = rig.bone("bend");
    let chair = Vec3::new(0.0, 0.92, -0.45);
    match (i + s.dice.below(2) as u64) % 4 {
        // ---- a seat is offered: the glove draws the chair up, the lamp shows where, it bows
        0 | 2 => {
            s.point(&l, Way::Dir(Vec3::new(0.42, -0.82, -0.38).normalize()), 1.2);
            s.open(&l, 0.75, 0.5, Ease::Soft);
            s.by(&mut l, beats(3.0), 1.8, Spot::At(chair + Vec3::new(0.0, 0.02, 0.22)), Ease::Soft, [0.0, 0.1, 0.0]);
            s.open(&l, 0.10, 0.25, Ease::Soft);
            s.by(&mut l, beats(5.0), 0.9, Spot::At(chair + Vec3::new(0.0, 0.0, 0.62)), Ease::Oil, [0.0; 3]);
            s.sound(beats(4.4), "arm.mill.stands", Spot::At(chair), 0.0, 1.0);
            s.go(bend, Dof::RX, beats(6.0), 1.2, -13.0, Ease::Soft);
            // (it is on its palm: this way, please)
            s.point(&l, Way::Dir(Vec3::new(0.10, -0.30, -0.95).normalize()), 1.0);
            s.open(&l, 0.9, 0.5, Ease::Soft);
            s.by(&mut l, beats(8.0), 1.4, Spot::At(chair + Vec3::new(-0.10, 0.36, -0.05)), Ease::Soft, [0.0, 0.08, 0.0]);
            l.t = beats(15.0);
            // nobody sits down. The chair is pushed in again
            s.go(bend, Dof::RX, beats(15.0), 1.6, 0.0, Ease::Soft);
            s.point(&l, Way::Dir(Vec3::new(0.42, -0.82, -0.38).normalize()), 1.0);
            s.by(&mut l, beats(17.0), 1.4, Spot::At(chair + Vec3::new(0.0, 0.0, 0.60)), Ease::Soft, [0.0; 3]);
            s.open(&l, 0.10, 0.25, Ease::Soft);
            s.by(&mut l, beats(19.0), 1.0, Spot::At(chair + Vec3::new(0.0, 0.0, 0.20)), Ease::Oil, [0.0; 3]);
            s.home(&mut l, 1.8);
        }
        // ---- six bolts, one a beat, and a quarter turn to the left, about nothing
        1 => {
            let x = ring_lies();
            let at = stood(Vec3::new(0.0, 1.10, -0.75), Vec3::Y, Vec3::NEG_Z);
            s.carries(rig, &mut r, x, Affine3A::from_translation(Vec3::X * 0.45) * at, beats(3.0), 2.0, Ease::Soft, [0.0, 0.1, 0.0]);
            s.carries(rig, &mut r, x, at, beats(5.0), 1.2, Ease::Oil, [0.0; 3]);
            for (n, _) in [("ring.l", 1.0f32), ("ring.r", -1.0)] { let b = rig.bone(n); s.mine(b); let x = if n == "ring.l" { -1.0 } else { 1.0 }; s.set(b, Dof::RY, x * WIDE); s.go(b, Dof::RY, beats(5.2), 0.3, 0.0, Ease::Hit); s.go(b, Dof::RY, beats(17.0), 0.5, x * WIDE, Ease::Soft); }
            s.sound(beats(5.2) + 0.3, "arm.mill.collar", Spot::On(rig.bone("ring"), Vec3::ZERO), 0.4, 1.1);
            for j in 0..6 { let b = rig.bone(&format!("bolt{j}")); let t = beats(7.0 + j as f32); s.go(b, Dof::RZ, t, 0.4, 360.0, Ease::Snap); s.go(b, Dof::Z, t, 0.4, -0.030, Ease::Snap); s.go(b, Dof::Z, beats(16.0), 0.4, 0.0, Ease::Soft); s.sound(t, "arm.mill.bolt", Spot::On(b, Vec3::ZERO), 0.3, 1.0 + 0.03 * j as f32); }
            let ring = rig.bone("ring");
            s.go(ring, Dof::RY, beats(13.0), 0.45, -90.0, Ease::Hit);
            s.sound(beats(13.0), "arm.mill.nine", Spot::On(ring, Vec3::ZERO), 0.25, 1.0);
            s.go(ring, Dof::RY, beats(18.0), 0.9, 0.0, Ease::Soft);
            r.t = beats(18.0);
            s.carries(rig, &mut r, x, Affine3A::from_translation(Vec3::X * 0.50) * at, beats(20.0), 1.2, Ease::Soft, [0.0; 3]);
            s.home(&mut r, 2.0);
        }
        // ---- it reads the names of the evening: the one it stops at it reads twice
        _ => {
            s.point(&r, Way::Dir(Vec3::new(0.35, -0.70, 0.30).normalize()), 1.4);
            for (j, y) in [0.12f32, 0.06, 0.0, -0.05, 0.0, -0.05].into_iter().enumerate() { s.by(&mut r, beats(3.0 + 2.0 * j as f32), if j == 0 { 2.2 } else { 0.7 }, Spot::At(Vec3::new(1.88, 1.42, 0.52 + y)), if j == 0 { Ease::Soft } else { Ease::Snap }, [0.0; 3]); s.sound(beats(3.0 + 2.0 * j as f32), "arm.mill.paper", Spot::On(rig.bone("book"), Vec3::ZERO), 0.2, 1.0); }
            s.home(&mut r, 2.2);
        }
    }
}

// ------------------------------------------------------------------------------------------------ what it does

struct Usher<'a> {
    rig: &'a Rig,
    j: &'a Job,
    house: u8,
    q: Table,
    dock: Dock,
    t0: f32,
    l: Hand,
    r: Hand,
    torch: Id,
    neck: usize,
    /// how large they are to an ordinary one; and where the end of their neck is once they sit, in the room
    k: f32,
    nape: Vec3,
    /// which of the six bolts comes first, and which after that
    order: [usize; 6],
    /// from when on the torch may wander, once somebody sits there, and when it was told to shine on something last
    about: Cell<f32>,
    shone: Cell<f32>,
}

fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Table::of(rig, j);
    let k = j.tall / 1.65;
    let nape = q.there((q.sits.seat + Vec3::Y * 0.436 * k).into());
    // (crosswise, as anybody does it who has learnt it; from the other side; or simply round)
    let order = *s.dice.pick(&[[0usize, 5, 2, 3, 1, 4], [4, 1, 3, 2, 5, 0], [0, 1, 2, 5, 4, 3], [3, 0, 4, 1, 5, 2]]);
    let mut u = Usher { rig, j, house: sp.house, order, about: Cell::new(f32::MAX), shone: Cell::new(0.0), q, dock: Dock::of(rig), t0: 0.0, l: s.hand(rig.arm("glove")), r: s.hand(rig.arm("ringer")), torch: rig.bone("torch"), neck: rig.cord("neck"), k, nape };
    u.all_mine(&mut s);
    match j.option {
        1 => u.seats(&mut s, 16.0, 0),
        2 => u.seats(&mut s, 0.0, 2),
        3 => u.brisk(&mut s),
        4 => u.back(&mut s),
        5 => u.again(&mut s),
        _ => u.seats(&mut s, 0.0, 0),
    }
    s.done()
}

impl Usher<'_> {
    fn b(&self, n: f32) -> f32 { self.t0 + beats(n) }
    fn id(&self, n: &str) -> Id { self.rig.bone(n) }
    fn awake(&self) -> bool { self.j.awake && self.j.has & Part::Head.bit() != 0 }
    fn all_mine(&self, s: &mut Score) {
        for n in ["bend", "tail0", "tail1", "ring.l", "ring.r", "ring", "payer"] { s.mine(self.id(n)); }
        for (n, x) in [("ring.l", -1.0f32), ("ring.r", 1.0)] { s.set(self.id(n), Dof::RY, x * WIDE); }
        for j in 0..6 { let (b, t) = (self.id(&format!("bolt{j}")), self.id(&format!("tooth{j}"))); s.mine(b); s.mine(t); s.set(t, Dof::Size, GONE - 1.0); }
        s.set(self.id("payer"), Dof::Size, GONE - 1.0);
        for i in 0..3 { for l in 0..8 { s.shown(self.id(&format!("pay{i}.{l}")), 0.0, 0.0, false); } }
        s.set(self.id("bend"), Dof::RX, -2.0);
    }
    /// The lamp is wanted there by then, to shine on that; and until it is, it wanders.
    fn lights(&self, s: &mut Score, t: f32, long: f32, at: Vec3, to: Vec3, e: Ease) -> f32 {
        self.wanders(s, t - long);
        // (never at the very same moment, nor to the very same place)
        let d = &mut s.dice;
        let (t, long) = (t + d.range(-0.35, 0.30), long * d.range(0.8, 1.25));
        let at = at + Vec3::new(d.range(-0.20, 0.20), d.range(-0.08, 0.22), d.range(-0.18, 0.14));
        self.shine(s, t, long, at, to, e)
    }
    /// Nobody has said where it is to shine: into her face, on her hands, on the cup that is still empty, up along the rail, or out into the hall, at whoever is looking on.
    fn wanders(&self, s: &mut Score, until: f32) {
        let mut last = 9;
        loop {
            let from = self.shone.get().max(self.about.get());
            let long = s.dice.range(0.5, 1.4);
            let t = from + s.dice.range(1.4, 4.2) + long;
            if t > until - 0.6 { break; }
            let mut i = s.dice.weighted(&[2.4, 1.8, 2.0, 0.9, 2.2]);
            if i == last { i = (i + 1) % 5; }
            last = i;
            let (at, to) = match i {
                0 => (Vec3::new(-0.42, 1.92, -0.55), self.nape + Vec3::new(-0.10, 0.25, 0.0)),
                1 => (self.q.there([-0.05, 1.68, 0.30]), self.q.there([0.08, 0.80, 0.0])),
                2 => { let c = self.q.there(cradle::CUP); (c + Vec3::new(0.30, 0.80, 0.22), c + Vec3::Y * 0.1) }
                3 => (Vec3::new(0.24, 2.60, -0.25), Vec3::new(0.0, 4.4, -0.80)),
                _ => (Vec3::new(0.30, 2.05, -0.50), Vec3::new(s.dice.range(-1.3, 1.5), 1.5, -4.2)),
            };
            let e = *s.dice.pick(&[Ease::Soft, Ease::Soft, Ease::Snap]);
            self.shine(s, t, long, at, to, e);
        }
    }
    /// The lamp goes there, and shines on that: at that second.
    fn shine(&self, s: &mut Score, t: f32, long: f32, at: Vec3, to: Vec3, e: Ease) -> f32 {
        self.shone.set(self.shone.get().max(t));
        let (spot, q) = shines(at, to);
        s.rides(self.rig, self.torch, t - long, long, spot, q, e, [0.0, 0.06, 0.0]);
        s.pays(self.rig, self.neck, t - long, long, Vec3::from(NAPE).distance(at) * 1.10 + 0.08, e);
        s.sound(t - long + 0.05, "arm.mill.torch", Spot::On(self.torch, Vec3::ZERO), 0.35, 1.0);
        t
    }
    fn bows(&self, s: &mut Score, t: f32, long: f32, deg: f32) {
        s.go(self.id("bend"), Dof::RX, t - long, long, -2.0 - deg, Ease::Soft);
        for (i, k) in [0.8f32, 0.6].into_iter().enumerate() { s.go(self.id(&format!("tail{i}")), Dof::RX, t - long + 0.1, long, deg * k, Ease::Soft); }
    }
    fn says(&self, s: &mut Score, t: f32, about: &'static str) { s.say(t, Voice::Head, about); }
    fn they_say(&self, s: &mut Score, t: f32, about: &'static str) { if self.awake() { s.say(t, Voice::Victim, about); } }

    // ------------------------------------------------------------- how they come to sit

    /// The table comes down first, and is laid; then they are drawn in over it, and see it. Beat 0 is when both are there.
    fn arrives(&mut self, s: &mut Score) {
        let empty = Job { has: 0, ..*self.j };
        let t = Table::of(self.rig, &empty);
        let at = self.q.at;
        self.t0 = t.comes_empty(s, self.rig, &[LIFT, [at.x + 0.28, LIFT[1], LIFT[2] + 0.9], [at.x + 0.28, LIFT[1], at.z]]);
        // (the chair stands with its back to the wall, for whoever comes from above and looks into the hall)
        s.set(self.q.chair, Dof::RY, -90.0);
        let there = self.dock.comes_after(s, self.rig, self.j, beats(4.8));
        if self.awake() {
            s.sees(0, 0.2, Some(Spot::At(at + Vec3::Y * 2.0)));
            s.sees(0, beats(3.6), Some(self.chair_at()));
            s.sees(0, there + 0.4, Some(self.q.cup(self.rig)));
            s.say(beats(3.0), Voice::Victim, "a table for two");
        }
        self.lights(s, beats(1.6), 1.0, Vec3::new(X + 0.25, 2.55, -0.55), Vec3::new(-0.3, 1.8, -2.4), Ease::Soft);
        self.lights(s, beats(6.6), 2.2, Vec3::new(0.12, 2.35, -0.42), Vec3::new(0.0, 0.55, -0.75), Ease::Soft);
    }
    fn chair_at(&self) -> Spot { Spot::On(self.q.stool, Vec3::Y * 0.05) }

    /// The frame sinks with them until they sit: the piece of rail comes down as far as it goes, and its telescopes are drawn out a little further than they were made for. First to their feet, a step before
    /// the chair; there they stand for half a beat, or for longer; and then back and down, as anybody sits down who has been shown a chair.
    fn sinks(&self, s: &mut Score, from: f32, to: f32) {
        let (seat, low) = (self.hangs(), self.low());
        let sooner = to - from > beats(5.0) && s.dice.chance(0.5);
        let (there, on) = (to - beats(if sooner { 3.0 } else { 2.5 }), to - beats(if s.dice.chance(0.3) { 1.5 } else { 2.0 }));
        let part = (seat - self.stands()) / (seat - low);
        self.dock.lowers(s, from, there - from, seat - self.stands());
        for i in 0..3 { s.go(self.id(&format!("dock.t{i}")), Dof::Long, from, there - from, 0.34 * part, Ease::Oil); }
        self.dock.lowers(s, on, to - on, seat - low);
        for i in 0..3 { s.go(self.id(&format!("dock.t{i}")), Dof::Long, on, to - on, 0.34, Ease::Oil); }
        // (it swings out in good time: their feet have to come down before the chair, and not through it)
        self.tilts(s, (there - 3.4).max(from), 1.9, AHEAD);
        self.tilts(s, on, to - on, BEHIND);
        s.go(self.dock.frame, Dof::X, (there - 3.0).max(from), 1.8, ASIDE, Ease::Soft);
        s.go(self.dock.frame, Dof::X, on, to - on, 0.0, Ease::Soft);
        // (one foot, and then the other)
        let (first, gap) = (s.dice.below(2), s.dice.range(0.07, 0.36));
        for (n, i) in [first, 1 - first].into_iter().enumerate() {
            let (w, t) = ([J::AnkleL, J::AnkleR][i], there + gap * n as f32);
            self.dock.lets_go(s, w, t - 0.10);
            s.pin(0, w, t - 0.10, 0.20, self.foot(i), 1.0, Ease::Soft);
            s.sound(t, "arm.mill.sole", self.foot(i), 0.45 - 0.10 * n as f32, 0.9 + 0.1 * n as f32);
        }
        s.cue(from, What::Dread(0.2));
    }
    /// How high the bottom of their spine is while they hang and the piece of rail is up; once they sit; and while they stand with both feet on the foot of the table.
    fn hangs(&self) -> f32 { dock::RAIL - super::hanger::SEAT - (self.k - 1.0) * 0.26 }
    fn low(&self) -> f32 { self.q.there(self.q.sits.seat.into()).y + 0.012 }
    fn stands(&self) -> f32 { (FOOT + 0.69 * self.k).max(self.low() + 0.05) }
    /// Where an ankle of theirs is then: before the chair.
    fn foot(&self, i: usize) -> Spot { Spot::At(Vec3::new(ASIDE + [-0.062f32, 0.062][i] * self.k.max(0.8), FOOT, AT[2] - 0.36 * self.k.min(1.2))) }
    /// The frame swings towards the hall, or towards the chair, by so many degrees, and hangs there.
    fn tilts(&self, s: &mut Score, t: f32, long: f32, deg: f32) { s.go(self.dock.swing, Dof::RX, t, long, deg, Ease::Soft); }
    /// The frame goes up out of the way again, empty: back along its rail first, out from under their arms.
    fn rises(&self, s: &mut Score, t: f32, secs: f32) {
        s.go(self.dock.frame, Dof::X, t - 0.35, 0.55, CLEAR, Ease::Soft);
        s.hum_to(t - 0.35, 0.55, "arm.on.mill.rail", Spot::On(self.dock.frame, Vec3::ZERO), [0.25, 0.2], [1.0, 0.8]);
        self.tilts(s, t + 0.2, 1.0, 0.0);
        self.dock.lowers(s, t + 0.2, secs - 0.2, 0.0);
        for i in 0..3 { s.go(self.id(&format!("dock.t{i}")), Dof::Long, t + 0.2, secs - 0.2, 0.0, Ease::Oil); }
        s.go(self.dock.frame, Dof::X, t + secs * 0.75, 0.9, 0.0, Ease::Soft);
    }
    /// It has them again where they sit, under the arms and by the wrists; their feet stay where they are. Says when.
    fn has_again(&self, s: &mut Score, t: f32, secs: f32) -> f32 {
        let mut end = s.seat(0, t, secs, self.dock.seat(self.rig, self.j), Quat::IDENTITY, Ease::Oil);
        s.sound(end, "arm.mill.hook_home", Spot::On(self.dock.swing, Vec3::ZERO), 0.6, 1.0);
        for (i, w) in [J::WristL, J::WristR].into_iter().enumerate() {
            let Some(at) = s.pinned(0, w).filter(|_| self.q.arms[i]) else { continue };
            let cuff = Spot::On(self.dock.cuffs[i], Vec3::ZERO);
            s.pin(0, w, t - 0.15, 0.15, at, 0.0, Ease::Out);
            let t0 = t + secs * 0.5 + s.dice.range(0.0, 0.45);
            s.pin(0, w, t0, 0.35, cuff, 1.0, Ease::Snap);
            s.sound(t0 + 0.35, "arm.mill.latch", cuff, 0.4, 1.1);
            end = end.max(t0 + 0.35);
        }
        end
    }
    /// They sit on it from then on, and turn with it: seat, knees, ankles are the chair's, and the back leans on it. (Still with their face to the hall.)
    fn sits_down(&self, s: &mut Score, t: f32) {
        let q = &self.q;
        s.seat(0, t, 0.25, Spot::On(q.stool, Vec3::new(0.0, q.sits.seat.y - (cradle::CHAIR[1] + 0.33 + q.sits.stool[1]), 0.0)), cradle::faces_street(), Ease::Soft);
        s.sits(0, t - 1.6, 1.6, 1.0, Ease::Soft);
        let on = |p: Vec3| Spot::On(q.chair, p - Vec3::from(cradle::CHAIR));
        for i in 0..2 {
            let z = [1.0f32, -1.0][i];
            s.pin(0, [J::KneeL, J::KneeR][i], t - 1.0, 1.0, on(q.sits.knees[i]), 0.8, Ease::Soft);
            // (their feet hang before it, side by side)
            let a = q.sits.ankles[i];
            s.pin(0, [J::AnkleL, J::AnkleR][i], t - 1.0, 1.0, on(Vec3::new(q.sits.knees[i].x + 0.03, (a.y + 0.03).max(0.20), z * 0.062 * self.k.max(0.8))), 1.0, Ease::Soft);
        }
        s.sound(t, "arm.mill.felt", self.chair_at(), 0.5, 0.8);
        s.sound(t + 0.05, "arm.mill.lean", self.chair_at(), 0.35, 1.0);
        s.deed(t + 0.1, Deed::Ask);
    }
    /// The chair is turned to the table with them, and pushed in; and their feet come to stand on the rest, with a strap over them.
    fn turned_in(&mut self, s: &mut Score, t: f32) {
        let q = self.q;
        // (and the frame with them, for their hands are still in it. It hangs over the middle of the chair)
        let way = s.now(self.dock.frame, Dof::RY, t);
        if s.dice.chance(0.4) {
            // (it sticks half way, and has to be asked twice)
            let half = s.dice.range(34.0, 56.0);
            for (b, from) in [(q.chair, -90.0f32), (self.dock.frame, way)] { s.go(b, Dof::RY, t, 0.38, from + half, Ease::Snap); s.go(b, Dof::RY, t + 0.72, 0.38, from + 90.0, Ease::Hit); }
            s.sound(t, "arm.mill.turn", Spot::On(q.chair, Vec3::Y * 0.3), 0.4, 1.0);
            s.sound(t + 0.36, "arm.mill.squeak", Spot::On(q.chair, Vec3::Y * 0.1), 0.40, 0.8);
            s.sound(t + 0.74, "arm.mill.squeak", Spot::On(q.chair, Vec3::Y * 0.1), 0.45, 0.7);
        } else {
            q.turns(s, t, 1.10, 0.0);
            s.go(self.dock.frame, Dof::RY, t, 1.10, way + 90.0, Ease::Soft);
        }
        for i in 0..2 { s.pin(0, [J::AnkleL, J::AnkleR][i], t + 0.75, 0.55, Spot::On(q.root, q.sits.ankles[i]), 1.0, Ease::Soft); }
        s.floor(0, t + 0.9, Some(q.on([0.15, 0.185, 0.0])));
        let strap = q.loops;
        if self.j.has & (Part::LegL.bit() | Part::LegR.bit()) != 0 { s.shown(strap, t + 1.25, 0.15, true); s.sound(t + 1.32, "arm.mill.strap", Spot::On(strap, Vec3::ZERO), 0.5, 1.0); }
    }
    /// The glove lays a hand of theirs on the cloth, palm down, and the strap over it. `t`: when it lies there.
    fn lays_hand(&mut self, s: &mut Score, side: usize, t: f32) {
        let q = self.q;
        if !q.arms[side] { return; }
        let w = [J::WristL, J::WristR][side];
        self.dock.lets_go(s, w, t - 1.15);
        // (it falls first, and is brought up over the cloth)
        if let Some(at) = s.pinned(0, w) { s.pin(0, w, t - 1.13, 0.30, at, 0.0, Ease::In); }
        s.pin(0, w, t - 0.82, 0.01, q.wrist(side).off([0.0, 0.10, 0.0]), 0.0, Ease::Line);
        s.pin(0, w, t - 0.80, 0.74, q.wrist(side).off([0.0, 0.10, 0.0]), 1.0, Ease::Soft);
        q.lies(s, side, t - 0.05, 0.30);
        // (from above, its fingers over the back of the hand, as one lays down the hand of somebody who sleeps)
        s.point(&self.l, Way::Dir(Vec3::new(0.38, -0.86, -0.34).normalize()), 0.5);
        s.open(&self.l, 0.85, 0.25, Ease::Out);
        let hold = Spot::limb(w, [0.0, -0.02, 0.0]);
        { let mut h = self.l; s.by(&mut h, t - 0.42, 0.8, q.wrist(side).off([-0.05, 0.24, 0.03]), Ease::Soft, [0.0, 0.05, 0.0]); self.l = h; }
        { let mut h = self.l; s.by(&mut h, t - 0.08, 0.32, hold, Ease::Soft, [0.0; 3]); self.l = h; }
        s.open(&self.l, 0.35, 0.2, Ease::Soft);
        { let mut h = self.l; s.by(&mut h, t + 0.1, 1.1, hold, Ease::Line, [0.0; 3]); self.l = h; }
        s.sound(t, "arm.mill.glove", q.wrist(side), 0.5, 1.0);
        s.open(&self.l, 0.8, 0.25, Ease::Soft);
    }

    /// Both of them, one after the other, whichever comes first.
    fn lays_hands(&mut self, s: &mut Score, first: f32, second: f32) -> usize {
        let i = if self.q.arms[0] && self.q.arms[1] { s.dice.below(2) } else { 0 };
        self.lays_hand(s, i, first);
        self.lays_hand(s, 1 - i, second);
        1 - i
    }
    /// It comes away from there again, out from under the strap (it was laid there at `t`); and is laid back, just as gently.
    fn laid_again(&mut self, s: &mut Score, side: usize, t: f32) {
        let q = self.q;
        let p = match q.temper { Fights => 0.85, Pleads | Bargains => 0.5, Numb => 0.0, _ => 0.35 };
        if !q.arms[side] || !self.awake() || !s.dice.chance(p) { return; }
        let w = [J::WristL, J::WristR][side];
        q.strap(s, side, t + 0.50, 0.10, false);
        s.pin(0, w, t + 0.52, 0.20, q.wrist(side).off([0.09, 0.10, 0.0]), 1.0, Ease::Out);
        s.bends(Limb::On(0, side), FINGERS, t + 0.52, 0.2, Some(52.0), Ease::Snap);
        s.sound(t + 0.56, "arm.mill.felt", q.wrist(side), 0.35, 1.3);
        q.lies(s, side, t + 1.10, 0.42);
        self.l.t = self.l.t.max(t + 0.55);
        let hold = Spot::limb(w, [0.0, -0.02, 0.0]);
        { let mut h = self.l; s.by(&mut h, t + 1.05, 0.35, hold, Ease::Soft, [0.0, 0.03, 0.0]); self.l = h; }
        s.open(&self.l, 0.30, 0.15, Ease::Soft);
        { let mut h = self.l; s.by(&mut h, t + 1.90, 0.8, hold, Ease::Line, [0.0; 3]); self.l = h; }
        s.sound(t + 1.50, "arm.mill.glove", q.wrist(side), 0.4, 0.9);
        s.open(&self.l, 0.8, 0.25, Ease::Soft);
    }
    /// What may go wrong at the table in between, in whichever of these times (the light is the torch's).
    fn wrong(&self, s: &mut Score, q: &Table, gaps: &[Gap], most: usize) {
        let lamp = self.rig.lamps.iter().position(|l| self.rig.bones[l.bone as usize].name.starts_with("torch"));
        let v: Vec<Gap> = gaps.iter().map(|g| Gap { lamp, ..*g }).collect();
        goes_wrong(s, self.rig, q, self.j, q.temper, &v, most);
    }

    // ------------------------------------------------------------- the ring

    /// How the ring stands about their neck, the arm coming from such a way (degrees about the upright axis: 90 from behind somebody who looks to the street), so far off it.
    fn about(&self, at: Vec3, deg: f32) -> Affine3A {
        Affine3A::from_rotation_translation(Quat::from_rotation_y(deg.to_radians()), at)
    }
    /// It comes from behind over the collar, and shuts at that second.
    fn takes_neck(&mut self, s: &mut Score, t: f32) {
        let x = ring_lies();
        // (a head that hangs is lifted by it: the chin is out of the way before it shuts)
        s.fight(0, t - 1.2, 0.8, 0.14 + 0.36 * if self.awake() { self.j.fight } else { 0.0 });
        let at = self.about(self.nape + Vec3::Y * 0.012, 90.0);
        { let mut h = self.r; s.carries(self.rig, &mut h, x, Affine3A::from_translation(Vec3::new(0.62, 0.10, 0.05)) * at, t - 1.0, 1.7, Ease::Soft, [0.1, 0.12, 0.0]); self.r = h; }
        { let mut h = self.r; s.carries(self.rig, &mut h, x, Affine3A::from_translation(Vec3::X * 0.30) * at, t - 0.55, 0.45, Ease::Stalk, [0.0; 3]); self.r = h; }
        { let mut h = self.r; s.carries(self.rig, &mut h, x, at, t - 0.05, 0.50, Ease::Oil, [0.0; 3]); self.r = h; }
        for n in ["ring.l", "ring.r"] { s.go(self.id(n), Dof::RY, t - 0.05, 0.24, 0.0, Ease::Hit); }
        let ring = Spot::On(self.id("ring"), Vec3::ZERO);
        s.sound(t + 0.18, "arm.mill.collar", ring, 0.8, 1.0);
        s.cue(t + 0.18, What::Dread(0.4));
        if self.awake() { for e in 0..2 { s.lid(0, e, t + 0.15, 0.12, Some(1.2)); s.lid(0, e, t + 3.0, 0.6, None); } }
    }
    /// One of six bolts is screwed home, a beat each.
    fn bolt(&self, s: &mut Score, n: usize, t: f32) {
        let j = self.order[n % 6];
        let b = self.id(&format!("bolt{j}"));
        s.go(b, Dof::RZ, t, 0.42, 420.0, Ease::Snap);
        s.go(b, Dof::Z, t, 0.42, -0.034, Ease::Snap);
        s.sound(t, "arm.mill.screw", Spot::On(b, Vec3::ZERO), 0.7, 0.92 + 0.03 * n as f32);
        s.sound(t + 0.36, "arm.mill.bolt", Spot::On(b, Vec3::ZERO), 0.4, 1.0);
        s.cue(t, What::Hurt(0.15));
    }
    /// So many of the six from that beat on, one to a beat. Or two of them come close together; or one sticks, and has to be taken twice.
    fn bolts(&self, s: &mut Score, from: f32, n: usize) {
        let by = *s.dice.pick(&[[0.0f32, 1.0, 2.0, 3.0, 4.0, 5.0], [0.0, 1.0, 1.5, 3.0, 4.0, 5.0], [0.0, 1.0, 2.0, 2.5, 4.0, 5.0], [0.0, 0.5, 2.0, 3.0, 4.0, 5.0]]);
        let sticks = if s.dice.chance(0.5) { 1 + s.dice.below(n - 1) } else { 9 };
        for (i, k) in by.into_iter().take(n).enumerate() {
            let t = self.b(from + k);
            if i == sticks {
                let b = self.id(&format!("bolt{}", self.order[i]));
                s.go(b, Dof::RZ, t - 0.42, 0.12, 44.0, Ease::Hit);
                s.go(b, Dof::RZ, t - 0.26, 0.10, 10.0, Ease::Snap);
                s.sound(t - 0.42, "arm.mill.stall", Spot::On(b, Vec3::ZERO), 0.35, 1.4);
            }
            self.bolt(s, i, t);
        }
    }
    /// All of them out again, and the ring opens and goes back the way it came.
    fn opens_ring(&mut self, s: &mut Score, t: f32, back: Vec3) {
        for j in 0..6 { let b = self.id(&format!("bolt{j}")); s.go(b, Dof::Z, t - 0.25, 0.22, 0.0, Ease::Out); s.go(b, Dof::RZ, t - 0.25, 0.22, 0.0, Ease::Out); }
        for (n, x) in [("ring.l", -1.0f32), ("ring.r", 1.0)] { s.go(self.id(n), Dof::RY, t, 0.30, x * 78.0, Ease::Snap); }
        s.sound(t, "arm.mill.unclip", Spot::On(self.id("ring"), Vec3::ZERO), 0.6, 1.0);
        self.r.t = self.r.t.max(t + 0.26);
        let at = s.told(&self.r);
        { let mut h = self.r; s.to(&mut h, at.off((back * 0.30).into()), 0.5, Ease::Oil); self.r = h; }
        let ring = self.id("ring");
        s.go(ring, Dof::RY, t + 1.2, 0.9, 0.0, Ease::Soft);
        for (n, x) in [("ring.l", -1.0f32), ("ring.r", 1.0)] { s.go(self.id(n), Dof::RY, t + 1.2, 0.6, x * WIDE, Ease::Soft); }
    }
    /// A quarter turn, and it is off: her head is the ring's from that second on. What is left of her sits as it sat. Says which thing it is.
    fn quarter_turn(&mut self, s: &mut Score, t: f32) -> u8 {
        let ring = self.id("ring");
        let n = s.thing(Spot::limb(J::Neck, [0.0; 3]), Quat::IDENTITY);
        // (as she looks to the street when it shuts about her)
        let is = (self.about(self.nape + Vec3::Y * 0.012, 90.0)).inverse() * Affine3A::from_rotation_translation(faces_street_(), self.nape);
        let (_, turn, o) = is.to_scale_rotation_translation();
        s.lay(n, t - 0.02, 0.01, Spot::On(ring, o), turn, Ease::Line, [0.0; 3]);
        s.parted(0, t, 0.0, Spot::thing(n), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.deed(t, Deed::Off(Part::Head, n));
        s.go(ring, Dof::RY, t, 0.40, -90.0, Ease::Hit);
        s.sound(t, "arm.mill.keyturn", Spot::On(ring, Vec3::ZERO), 1.0, 0.9);
        s.sound(t + 0.06, "arm.mill.joint", Spot::On(ring, Vec3::ZERO), 0.8, 0.9);
        s.cue(t, What::Jolt(0.10));
        s.cue(t, What::Hurt(0.9));
        s.fx(t + 0.02, 0.5, Fx::Crackle, Spot::On(ring, Vec3::ZERO), [0.0, 1.0, 0.0], 1.0);
        s.fx(t + 0.05, 0.9, Fx::Oil, Spot::On(ring, Vec3::ZERO), [0.0, -1.0, 0.0], 0.4);
        // ---- the collar on what is left; and the leads, that are paid out from there
        let q = self.q;
        s.rides(self.rig, q.collar, 0.0, 0.0, Spot::limb(J::Neck, [0.0, 0.004, 0.0]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(q.collar, t + 0.10, 0.12, true);
        s.rides(self.rig, self.id("payer"), 0.0, 0.0, Spot::On(ring, Vec3::NEG_Y * 0.040), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(self.id("payer"), t + 0.10, 0.12, true);
        for i in 0..3 { for l in 0..8 { s.shown(self.id(&format!("pay{i}.{l}")), t + 0.12, 0.10, true); } let c = self.rig.cord(&format!("pay{i}")); s.pays(self.rig, c, 0.0, 0.0, 0.16, Ease::Line); }
        if self.awake() {
            for e in 0..2 { s.lid(0, e, t, 0.08, Some(1.2)); s.lid(0, e, t + 1.6, 0.4, Some(0.6)); }
            s.lips(0, t, 0.1, Some(0.8));
            s.lips(0, t + 1.0, 0.5, Some(0.1));
            s.fight(0, t, 0.05, 1.0);
            s.fight(0, t + 1.4, 1.2, 0.25 + 0.4 * self.j.fight);
        }
        n
    }
    /// Over the table with it in an arc, the leads after it, and into the cup, where it is turned about to face the chair.
    fn goes_over(&mut self, s: &mut Score, n: u8, t: f32, long: f32) {
        let (rig, x, q) = (self.rig, ring_lies(), self.q);
        // (it comes home on a beat, or half way to the next)
        let long = crate::pulse::on(t + long, 0.5) - 0.22 - t;
        let ring = self.id("ring");
        let cup = q.there(cradle::CUP);
        let from = self.nape;
        // (where the ring is when the end of her neck is in the cup, and its arm comes from the wall)
        let (high, out) = (s.dice.range(0.30, 0.56), s.dice.range(-0.04, 0.24));
        let way = |u: f32| { let m = from.lerp(cup, u); Vec3::new(m.x, m.y + high * (PI * u).sin() + 0.05 * u, m.z + out * (PI * u).sin()) + Vec3::Y * 0.012 };
        const N: usize = 6;
        s.hum_to(t, long, "arm.on.mill.servo", Spot::On(ring, Vec3::ZERO), [0.30, 0.40], [0.9, 1.05]);
        for i in 1..=N {
            let u = i as f32 / N as f32;
            let w = Ease::Soft.at(u);
            let e = if i == N { Ease::Oil } else { Ease::Line };
            { let mut h = self.r; s.carries(rig, &mut h, x, self.about(way(w), 90.0 - 84.0 * w), t + long * u, long / N as f32, e, [0.0; 3]); self.r = h; }
        }
        // the ring goes on turning with her: a quarter more
        s.go(ring, Dof::RY, t + long * 0.15, long * 0.75, -96.0, Ease::Soft);
        for i in 0..3 { let c = rig.cord(&format!("pay{i}")); s.pays(rig, c, t, long * 0.96, 1.36 + 0.04 * i as f32, Ease::Soft); }
        s.hum_to(t, long, "arm.on.mill.reels", Spot::On(self.id("payer"), Vec3::ZERO), [0.30, 0.15], [1.2, 0.8]);
        let on = t + long;
        s.lay(n, on, 0.25, q.cup(rig), faces_fire(), Ease::Oil, [0.0; 3]);
        s.sound(on + 0.22, "arm.mill.hook_home", q.cup(rig), 0.7, 1.05);
        // a quarter turn of the lock
        s.go(q.lock, Dof::RY, on + 0.30, 0.35, 90.0, Ease::Hit);
        s.sound(on + 0.42, "arm.mill.keyturn", q.cup(rig), 0.5, 1.2);
        self.opens_ring(s, on + 0.75, Vec3::Z);
    }
    /// The glove strokes the nine leads into the groove, from the chair to the cup; and there they lie.
    fn strokes(&mut self, s: &mut Score, t: f32) {
        let (rig, q) = (self.rig, self.q);
        s.point(&self.l, Way::Dir(Vec3::new(0.20, -0.86, -0.46).normalize()), 0.6);
        s.open(&self.l, 0.30, 0.3, Ease::Soft);
        { let mut h = self.l; s.by(&mut h, t, 1.1, q.on([0.13, 0.862, 0.0]), Ease::Soft, [0.0, 0.10, 0.0]); self.l = h; }
        { let mut h = self.l; s.by(&mut h, t + 1.25, 1.2, q.on([-0.46, 0.862, 0.0]), Ease::Oil, [0.0; 3]); self.l = h; }
        s.sound(t + 0.1, "arm.mill.glove", q.on([0.0, 0.8, 0.0]), 0.6, 0.85);
        q.leads_over_there(s, rig, t + 0.05, 0.15, true);
        s.shown(q.laid, t + 0.45, 0.35, true);
        q.leads_to_her(s, rig, t + 0.95, 0.15, true);
        for i in 0..3 { for l in 0..8 { s.shown(self.id(&format!("pay{i}.{l}")), t + 0.60 + 0.06 * i as f32, 0.20, false); } }
        s.shown(self.id("payer"), t + 0.60, 0.15, false);
        s.sound(t + 1.15, "arm.mill.nine", q.on([-0.5, 0.8, 0.0]), 0.7, 1.0);
        { let mut h = self.l; s.by(&mut h, t + 1.9, 0.5, q.on([-0.30, 1.35, 0.35]), Ease::Out, [0.0; 3]); self.l = h; }
    }

    // ------------------------------------------------------------- the options

    /// *Take a seat*; *Let her guess* (everything from the ring on so many beats later); *Off first* (`how` 2).
    fn seats(&mut self, s: &mut Score, late: f32, how: u8) {
        let q = self.q;
        let asleep = how == 2;
        self.arrives(s);
        let chair = Vec3::new(0.0, 0.62, -0.75);
        // ---- the lamp: over the empty chair, over her face, back to the chair
        let first = if s.dice.chance(0.5) { chair } else { q.there(cradle::CUP) };
        self.lights(s, self.b(0.6), 0.9, first + Vec3::new(0.10, 1.13, 0.40), first, Ease::Soft);
        let up = Vec3::from(self.about(Vec3::ZERO, 0.0).translation) + Vec3::new(0.28, 3.35, -0.05);
        self.lights(s, self.b(1.8), 0.9, up, Vec3::new(0.0, 4.20 * 0.96 + 0.05, -0.92), Ease::Soft);
        self.lights(s, self.b(3.2), 1.0, Vec3::new(0.16, 1.70, -0.30), chair, Ease::Soft);
        s.go(self.id("tail1"), Dof::RX, self.b(0.4), 0.6, 4.0, Ease::Soft);
        // ---- and they sink, until they sit; the glove has the chair by its back
        s.point(&self.l, Way::Dir(Vec3::new(0.36, -0.74, -0.56).normalize()), 1.2);
        s.open(&self.l, 0.55, 0.5, Ease::Soft);
        { let mut h = self.l; s.by(&mut h, self.b(3.0), 1.8, Spot::At(Vec3::new(-0.02, 1.02, -0.46)), Ease::Soft, [0.0, 0.1, 0.0]); self.l = h; }
        s.open(&self.l, 0.12, 0.3, Ease::Soft);
        s.sound(self.b(3.0), "arm.mill.felt", Spot::At(Vec3::new(0.0, 1.0, -0.46)), 0.35, 1.1);
        self.bows(s, self.b(6.0), 2.4, 11.0);
        let sat = self.b(10.0);
        self.sinks(s, self.b(3.0), sat);
        self.says(s, self.b(8.6), "take a seat");
        if self.awake() { s.sees(0, self.b(4.0), Some(self.q.cup(self.rig))); s.sees(0, self.b(8.2), Some(Spot::At(Vec3::new(0.4, 1.6, -4.0)))); }
        self.sits_down(s, sat);
        s.open(&self.l, 0.5, 0.2, Ease::Soft);
        self.turned_in(s, sat + 0.05);
        self.about.set(sat + 1.2);
        s.sound(sat + 1.15, "arm.mill.home", self.chair_at(), 0.5, 1.0);
        self.bows(s, self.b(11.4), 1.0, 2.0);
        // (if she is to be put out it has a key to fetch before the fourteenth)
        let last = self.lays_hands(s, self.b(if asleep { 11.2 } else { 11.6 }), self.b(if asleep { 12.0 } else { 12.6 }));
        self.rises(s, self.b(12.6), beats(2.4));
        if !asleep {
            self.laid_again(s, last, self.b(12.6));
            let t = self.b(14.0).max(self.l.t + 0.9);
            let waits = Vec3::from(*s.dice.pick(&[[-0.62f32, 1.75, 0.10], [-0.98, 1.62, -0.22], [-0.34, 2.02, 0.16]]));
            { let mut h = self.l; s.by(&mut h, t, 0.9, Spot::At(waits), Ease::Soft, [0.0; 3]); self.l = h; }
            // (it may show her where she is to read, and tap on that, or on the chair of the cup)
            if s.dice.chance(0.55) {
                let u = self.b(s.dice.range(15.6, 17.0));
                let on = if s.dice.chance(0.6) { q.there([-0.24, 0.83, -0.12]) } else { q.there([-0.50, 0.84, 0.16]) };
                s.point(&self.l, Way::Dir(Vec3::new(0.24, -0.92, -0.30).normalize()), 0.6);
                s.open(&self.l, 0.12, 0.3, Ease::Soft);
                { let mut h = self.l; s.by(&mut h, u, 0.9, Spot::At(on + Vec3::Y * 0.10), Ease::Stalk, [0.0; 3]); self.l = h; }
                // (three times, as everybody does who thinks that one has not understood)
                for i in 0..3 {
                    let v = u + 0.12 + 0.25 * i as f32;
                    let mut h = self.l; s.by(&mut h, v, 0.09, Spot::At(on), Ease::Hit, [0.0; 3]); s.by(&mut h, v + 0.13, 0.12, Spot::At(on + Vec3::Y * 0.07), Ease::Out, [0.0; 3]); self.l = h;
                }
                s.sound(u + 0.12, "arm.mill.tap3", Spot::At(on), 0.30, 1.2);
                s.open(&self.l, 0.6, 0.3, Ease::Soft);
                { let mut h = self.l; s.wait(&mut h, 0.2); s.to(&mut h, Spot::At(waits), 0.9, Ease::Soft); self.l = h; }
            }
        }
        // ---- nobody touches her now. There is the sheet, the right way up for her
        s.shown(q.sheet, self.b(12.8), 0.3, true);
        s.sound(self.b(12.8), "arm.mill.paper", Spot::On(q.sheet, Vec3::ZERO), 0.4, 1.0);
        let paper = q.there([-0.27, 0.80, -0.17]);
        if self.awake() { s.sees(0, self.b(13.2), Some(Spot::On(q.sheet, Vec3::ZERO))); }
        self.lights(s, self.b(13.4), 1.0, paper + Vec3::new(0.10, 0.85, 0.30), paper, Ease::Soft);
        let mut end;
        if how == 0 && late > 0.0 {
            // ---- it stays on the empty cup, and she is asked who she thinks is coming
            let cup = q.there(cradle::CUP);
            self.lights(s, self.b(14.4), 0.9, cup + Vec3::new(0.35, 0.85, 0.25), cup, Ease::Soft);
            if self.awake() { s.sees(0, self.b(14.6), Some(q.cup(self.rig))); }
            self.says(s, self.b(15.2), "guess");
            self.they_say(s, self.b(17.4), "guesses");
            self.says(s, self.b(20.4), "warmer");
            self.they_say(s, self.b(22.6), "guesses");
            self.says(s, self.b(26.0), "guess again");
            self.they_say(s, self.b(28.6), "knows");
            if self.awake() { s.sees(0, self.b(23.0), Some(Spot::On(self.torch, Vec3::ZERO))); s.sees(0, self.b(27.4), Some(q.cup(self.rig))); s.cue(self.b(28.0), What::Dread(0.6)); }
            self.lights(s, self.b(31.0), 1.4, Vec3::new(0.34, 1.98, -0.10), self.nape + Vec3::Y * 0.25, Ease::Soft);
        } else if asleep {
            // ---- a key in the nape, a quarter turn; and she is told nothing
            self.puts_out(s, self.b(14.0));
        } else {
            self.they_say(s, self.b(14.2), "the sheet");
            self.says(s, self.b(16.6), "a likeness");
            self.lights(s, self.b(17.6), 1.2, Vec3::new(0.34, 1.98, -0.10), self.nape + Vec3::Y * 0.25, Ease::Soft);
        }
        // ---- the ring, from behind; six bolts, one a beat
        self.takes_neck(s, self.b(19.6 + late));
        if !asleep { self.they_say(s, self.b(20.2 + late), "a collar"); }
        self.bolts(s, 21.0 + late, 6);
        if self.awake() && !asleep { self.says(s, self.b(24.4 + late), "to the left"); }
        // ---- a quarter turn to the left
        let turn = self.b(27.0 + late);
        let n = self.quarter_turn(s, turn);
        self.lights(s, turn + 0.5, 0.4, Vec3::new(0.10, 2.02, -0.42), self.nape + Vec3::new(0.0, 0.25, -0.1), Ease::Snap);
        // ---- over the table, and into the cup
        let (over, long) = (self.b(28.33 + late), beats(6.4));
        self.goes_over(s, n, over, long);
        let cup = q.there(cradle::CUP);
        self.lights(s, over + long * 0.9, long * 0.8, cup + Vec3::new(0.45, 0.95, 0.34), cup + Vec3::new(0.12, 0.2, 0.0), Ease::Soft);
        if !asleep { self.they_say(s, over + 0.9, "over the table"); if self.awake() { s.sees(0, over, Some(Spot::At(Vec3::new(0.6, 0.9, -3.0)))); s.sees(0, over + long * 0.55, Some(q.over_there())); } }
        let sat_there = over + long;
        self.strokes(s, sat_there + beats(1.0));
        { let mut h = self.r; s.home(&mut h, 1.8); self.r = h; }
        // ---- she sees who is sitting there. Four beats
        if asleep {
            end = self.b(38.0);
            self.covers(s, self.b(37.0));
            self.says(s, self.b(39.4), "sleeps");
        } else {
            q.sees_who_it_is(s, sat_there + 0.5, 5.4);
            self.they_say(s, self.b(38.6 + late), "who is that");
            self.lights(s, self.b(39.4 + late), 1.2, Vec3::new(0.30, 1.95, -0.12), q.there([0.45, 0.9, 0.0]), Ease::Soft);
            self.says(s, self.b(41.0 + late), "raise a hand");
            end = self.raises(s, self.b(41.0 + late));
        }
        // (whatever there is to be looked at from there: as long as each of it lasts for her)
        if self.awake() && !asleep {
            let long = match q.temper { Numb | Proud => [2.6f32, 5.0], Fights | Pleads => [0.8, 2.2], _ => [1.2, 3.4] };
            for (a, b) in [(14.8f32, 19.0 + late), (20.9 + late, 26.2 + late)] {
                let mut t = self.b(a) + s.dice.range(0.0, 1.0);
                while t < self.b(b) {
                    let at = *s.dice.pick(&[q.cup(self.rig), Spot::At(Vec3::new(0.7, 1.5, -4.0)), Spot::At(Vec3::new(-1.4, 1.5, -3.8)), Spot::On(self.torch, Vec3::ZERO), Spot::On(self.rig.arms[self.l.arm].tool, Vec3::ZERO), q.wrist(1), Spot::On(q.sheet, Vec3::ZERO)]);
                    s.sees(0, t, Some(at));
                    t += s.dice.range(long[0], long[1]);
                }
            }
        }
        // (while she is whole, and nobody is touching her)
        self.wrong(s, &q.with(q.she && !asleep, q.trunk), &[Gap { hands: [false; 2], trunk: false, cup: false, ..Gap::new(self.b(14.4), self.b(18.8 + late)) }], 1);
        // ---- the frame goes up empty; the sheet is laid straight, and it bows
        let up = self.b(44.6 + late).max(end - 2.0);
        self.dock.sends_off_by(s, up, 1);
        { let mut h = self.l; s.by(&mut h, up + 1.2, 1.0, q.on([-0.27, 0.875, -0.15]), Ease::Soft, [0.0, 0.05, 0.0]); self.l = h; }
        { let mut h = self.l; s.by(&mut h, up + 1.7, 0.4, q.on([-0.25, 0.872, -0.165]), Ease::Soft, [0.0; 3]); self.l = h; }
        s.sound(up + 1.6, "arm.mill.paper", Spot::On(q.sheet, Vec3::ZERO), 0.35, 0.9);
        { let mut h = self.l; s.home(&mut h, 1.6); self.l = h; }
        self.bows(s, self.b(48.6 + late), 1.4, 12.0);
        self.says(s, self.b(48.4 + late), "bon voyage");
        end = self.b(if asleep { 45.4 } else { 51.0 + late });
        self.bows(s, end + 1.0, 1.6, 0.0);
        self.lights(s, end + beats(1.0), 1.8, LAMP.into(), Vec3::new(X + 0.10, 0.5, -0.8), Ease::Soft);
        if s.dice.chance(0.6) { s.say(end, Voice::Watcher, "saw that"); }
        if s.dice.chance(0.45) { s.say(end + 1.4, Voice::Staff, "the usher"); }
        q.goes(s, self.rig, end);
    }
    /// *Would you raise a hand?* A hand goes up, over there. How, goes by how she takes things. Says when it lies there again.
    fn raises(&mut self, s: &mut Score, t: f32) -> f32 {
        let q = self.q;
        let side = if q.arms[1] { 1 } else if q.arms[0] { 0 } else { self.they_say(s, t + 2.0, "no hand"); return t + 5.0; };
        let k = self.k;
        let z = if side == 1 { -1.0 } else { 1.0 };
        let l = Limb::On(0, side);
        let shoulder = q.sits.seat + Vec3::new(0.0, 0.381 * k, 0.206 * k * z);
        let up = shoulder + Vec3::new(-0.13 * k, 0.375 * k, 0.045 * k * z);
        let late = match q.temper { Numb => 0.9, Proud => 2.3, Pleads | Talks => 1.1, _ => s.dice.range(1.3, 2.0) };
        let go = t + late;
        q.strap(s, side, go - 0.25, 0.25, false);
        if q.temper == Fights {
            // it goes for the head over there: across the table, as far as an arm goes. The glove lays it back
            let to = Vec3::new(-0.10, 0.98, 0.04 * z);
            s.palm(0, side, go, 0.4, Some(Vec3::new(-0.4, -0.9, 0.0)));
            s.bends(l, FINGERS, go, 0.3, Some(2.0), Ease::Snap);
            s.bends(l, THUMB, go, 0.3, Some(0.0), Ease::Snap);
            q.reaches(s, side, go, 0.7, to, Ease::Snap);
            self.they_say(s, go + 0.5, "reaches");
            for i in 0..4 { let u = go + 0.9 + 0.35 * i as f32; s.bends(l, FINGERS, u, 0.12, Some(40.0), Ease::Hit); s.bends(l, FINGERS, u + 0.16, 0.14, Some(4.0), Ease::Out); }
            s.point(&self.l, Way::Dir(Vec3::new(0.25, -0.90, -0.36).normalize()), 0.5);
            s.open(&self.l, 0.8, 0.2, Ease::Out);
            { let mut h = self.l; s.by(&mut h, go + 2.6, 1.1, Spot::limb([J::WristL, J::WristR][side], [0.0, 0.04, 0.0]), Ease::Soft, [0.0, 0.1, 0.0]); self.l = h; }
            s.open(&self.l, 0.30, 0.2, Ease::Soft);
            let back = go + 3.0;
            q.leans_over(s, back, 0.9, 0.0);
            s.pin(0, J::Chest, back + 0.9, 0.4, q.on([0.5, 0.9, 0.0]), 0.0, Ease::Soft);
            q.lies(s, side, back, 0.9);
            { let mut h = self.l; s.by(&mut h, back + 1.2, 1.1, Spot::limb([J::WristL, J::WristR][side], [0.0, 0.04, 0.0]), Ease::Line, [0.0; 3]); self.l = h; }
            s.open(&self.l, 0.8, 0.2, Ease::Out);
            self.says(s, back + 0.6, "not that one");
            return back + 1.6;
        }
        let (long, high) = match q.temper { Numb => (1.6, 0.55), Proud => (0.9, 1.0), _ => (1.1, 1.0) };
        s.palm(0, side, go, 0.6, Some(Vec3::NEG_X));
        s.pin(0, [J::WristL, J::WristR][side], go, long, Spot::On(q.root, q.sits.wrists[side].lerp(up, high)), 1.0, Ease::Soft);
        s.bends(l, WRIST, go, 0.6, Some(-6.0), Ease::Soft);
        s.bends(l, FINGERS, go + 0.2, 0.6, Some(3.0), Ease::Soft);
        s.bends(l, THUMB, go + 0.2, 0.6, Some(2.0), Ease::Soft);
        if self.awake() { s.sees(0, go + 0.3, Some(Spot::limb([J::HandL, J::HandR][side], [0.0; 3]))); }
        self.they_say(s, go + long + 0.5, "a hand goes up");
        // ---- she tries whether it is so: one finger's breadth, and again
        let hold = go + long + 1.6;
        for i in 0..2 { let u = hold + 0.7 * i as f32; s.bends(l, FINGERS, u, 0.25, Some(38.0), Ease::Soft); s.bends(l, FINGERS, u + 0.35, 0.25, Some(3.0), Ease::Soft); }
        let down = hold + 2.0;
        self.says(s, down - 0.2, "thank you");
        q.lies(s, side, down, 1.0);
        down + 1.4
    }
    /// A key goes into the nape, a quarter turn, and she is off.
    fn puts_out(&mut self, s: &mut Score, t: f32) {
        let (rig, key) = (self.rig, self.id("key"));
        let g = stood(Vec3::new(0.0, 0.052, 0.0) + Vec3::Y * HAND, Vec3::Y, Vec3::NEG_X).inverse();
        // (in whatever time there is)
        let from = self.l.t.max(t - 3.4);
        let u = |k: f32| from + (t - 0.12 - from) * k;
        { let mut h = self.l; s.fetches(rig, &mut h, key, g, made_at(rig, key), u(0.50), u(0.50) - from, "arm.mill.take"); self.l = h; }
        // (from above and behind, slantwise into the nape)
        let nape = self.nape + Vec3::new(0.135 * self.k, 0.13, 0.0);
        let x = |d: f32| { let y = Vec3::new(0.80, 0.60, 0.0).normalize(); stood(nape + y * (0.125 + d), y, Vec3::Z) };
        { let mut h = self.l; s.carries(rig, &mut h, g, x(0.16), u(0.86), u(0.86) - u(0.50), Ease::Soft, [0.1, 0.12, 0.0]); self.l = h; }
        // (it goes in at once; or it scratches about for the hole first; or it is in, and turns half way, and springs back)
        let how = s.dice.below(3);
        if how == 1 {
            for (k, d) in [(0.90f32, 0.012f32), (0.945, 0.050)] { let mut h = self.l; s.carries(rig, &mut h, g, x(d), u(k), u(0.045) - u(0.0), Ease::Snap, [0.0; 3]); self.l = h; }
            s.sound(u(0.90), "arm.mill.scrape", Spot::At(nape), 0.30, 1.6);
        }
        { let mut h = self.l; s.carries(rig, &mut h, g, x(0.0), u(1.0), if how == 1 { u(0.055) - u(0.0) } else { u(1.0) - u(0.86) }, Ease::Oil, [0.0; 3]); self.l = h; }
        s.sound(t - 0.25, "arm.mill.key", Spot::At(nape), 0.6, 1.0);
        let roll = s.rolled_to(self.l.arm);
        let t = if how == 2 {
            s.roll(&Hand { arm: self.l.arm, t }, roll + 38.0, 0.14, Ease::Hit);
            s.roll(&Hand { arm: self.l.arm, t: t + 0.18 }, roll, 0.10, Ease::Snap);
            s.sound(t + 0.10, "arm.mill.stall", Spot::At(nape), 0.40, 1.4);
            t + 0.55
        } else { t };
        s.roll(&Hand { arm: self.l.arm, t }, roll + 90.0, 0.35, Ease::Hit);
        s.sound(t + 0.1, "arm.mill.keyturn", Spot::At(nape), 0.7, 1.1);
        s.deed(t + 0.3, Deed::Quiet);
        s.power(0, t + 0.15, 0.6, Some(0.0));
        // (one of them may take its time; and it may open once more, much later, when nobody is behind it any more)
        let slow = s.dice.below(3);
        for e in 0..2 { s.lid(0, e, t + if e == slow { 1.1 } else { 0.2 + 0.1 * e as f32 }, 0.5, Some(0.0)); }
        if s.dice.chance(0.5) {
            let (e, u) = (s.dice.below(2), self.b(s.dice.range(29.5, 36.0)));
            s.lid(0, e, u, 0.08, Some(0.55));
            s.lid(0, e, u + 0.7, 0.5, Some(0.0));
            s.sound(u, "arm.mill.felt", Spot::limb(J::Head, [0.0; 3]), 0.10, 1.9);
        }
        s.fight(0, t + 0.2, 0.6, 0.0);
        self.they_say(s, t - 1.6, "what is behind me");
        for p in [Part::Torso, Part::ArmL, Part::ArmR, Part::LegL, Part::LegR] { s.numbs(0, p, t + 0.5, true); }
        self.l.t = self.l.t.max(t + 0.6);
        { let mut h = self.l; s.carries(rig, &mut h, g, x(0.18), t + 1.2, 0.5, Ease::Oil, [0.0; 3]); self.l = h; }
        { let mut h = self.l; s.puts_back(rig, &mut h, key, g, made_at(rig, key), t + 2.8, 1.4, "arm.mill.hook"); self.l = h; }
        { let mut h = self.l; s.by(&mut h, t + 4.0, 0.8, Spot::At(Vec3::new(-0.62, 1.75, 0.10)), Ease::Soft, [0.0; 3]); self.l = h; }
    }
    /// A cloth is thrown over the cup, as over a cage at night.
    fn covers(&mut self, s: &mut Score, t: f32) {
        let q = self.q;
        let cloth = q.cup_cloth;
        s.mine(cloth);
        s.point(&self.l, Way::Dir(Vec3::new(0.10, -0.92, -0.38).normalize()), 0.8);
        s.open(&self.l, 0.2, 0.3, Ease::Soft);
        let top = |h: f32| Spot::On(q.root, Vec3::from(cradle::CUP) + Vec3::new(0.0, 0.60 + h, 0.0));
        { let mut h = self.l; s.by(&mut h, t, 1.2, top(0.42), Ease::Soft, [0.0, 0.1, 0.0]); self.l = h; }
        s.set(cloth, Dof::Size, GONE - 1.0);
        s.shown(cloth, t - 0.6, 0.5, true);
        s.go(cloth, Dof::Y, 0.0, 0.01, 0.42, Ease::Line);
        s.go(cloth, Dof::Wide, 0.0, 0.01, -0.62, Ease::Line);
        s.go(cloth, Dof::Wide, t, 0.9, 0.0, Ease::Soft);
        s.go(cloth, Dof::Y, t + 0.2, 1.0, 0.0, Ease::Oil);
        { let mut h = self.l; s.by(&mut h, t + 1.2, 1.0, top(0.02), Ease::Oil, [0.0; 3]); self.l = h; }
        s.sound(t + 0.5, "arm.mill.rustle", q.cup(self.rig), 0.6, 0.9);
        s.open(&self.l, 0.8, 0.2, Ease::Out);
        { let mut h = self.l; s.by(&mut h, t + 2.0, 0.6, top(0.40), Ease::Out, [0.0; 3]); self.l = h; }
    }

    /// *In a hurry.* For whoever will not sit down: it is done where they hang, with teeth.
    fn brisk(&mut self, s: &mut Score) {
        let q = self.q;
        let rig = self.rig;
        self.arrives(s);
        s.fight(0, self.t0 - 1.0, 0.6, (0.7 + self.j.fight * 0.3).min(1.0));
        // ---- half way down it stops: they have both feet against the chair
        let seat = self.hangs();
        let hangs = q.there(q.sits.seat.into()).y + 0.42;
        self.dock.lowers(s, self.b(0.2), beats(2.3), seat - hangs);
        for i in 0..3 { s.go(self.id(&format!("dock.t{i}")), Dof::Long, self.b(0.2), beats(2.2), 0.20, Ease::Oil); }
        self.lights(s, self.b(1.0), 0.8, Vec3::new(0.42, 2.35, -0.10), Vec3::new(0.0, 1.6, -0.8), Ease::Snap);
        self.says(s, self.b(0.8), "take a seat");
        self.they_say(s, self.b(2.2), "will not sit");
        for (i, w) in [J::AnkleL, J::AnkleR].into_iter().enumerate() { self.dock.lets_go(s, w, self.b(1.8)); s.pin(0, w, self.b(2.0), 0.35, Spot::On(q.chair, Vec3::new([-0.02, 0.05][i], 0.62, [0.09, -0.10][i])), 0.9, Ease::Snap); }
        s.go(q.chair, Dof::RY, self.b(2.4), 0.3, -70.0, Ease::Out);
        s.go(q.chair, Dof::RY, self.b(3.0), 0.5, -90.0, Ease::Soft);
        s.sound(self.b(2.4), "arm.mill.knock", self.chair_at(), 0.7, 1.0);
        // (to whoever stands there; over their shoulder; and to whoever stands there again)
        if self.awake() { for (n, at) in [(1.2f32, Spot::At(Vec3::new(0.5, 1.6, -4.2))), (4.6, Spot::At(Vec3::new(1.4, 1.9, -0.95))), (6.4, Spot::At(Vec3::new(-0.2, 1.5, -4.2))), (9.2, Spot::On(self.torch, Vec3::ZERO)), (10.4, Spot::At(Vec3::new(0.6, 1.6, -4.4)))] { s.sees(0, self.b(n), Some(at)); } }
        // ---- the ring with its teeth out, from behind: they look into the hall, and it comes from the wall
        let nape = Vec3::new(0.0, hangs + 0.436 * self.k, -0.75);
        let x = ring_lies();
        let at = self.about(nape + Vec3::Y * 0.012, 0.0);
        for j in 0..6 { s.shown(self.id(&format!("tooth{j}")), self.b(3.6), 0.2, true); }
        { let mut h = self.r; s.carries(rig, &mut h, x, Affine3A::from_translation(Vec3::new(0.10, 0.10, 0.62)) * at, self.b(4.8), 1.8, Ease::Soft, [0.0, 0.1, 0.0]); self.r = h; }
        { let mut h = self.r; s.carries(rig, &mut h, x, at, self.b(6.0), 0.9, Ease::Stalk, [0.0; 3]); self.r = h; }
        for n in ["ring.l", "ring.r"] { s.go(self.id(n), Dof::RY, self.b(6.0), 0.20, 0.0, Ease::Hit); }
        let ring = self.id("ring");
        s.sound(self.b(6.0) + 0.18, "arm.mill.collar", Spot::On(ring, Vec3::ZERO), 0.9, 1.0);
        s.cue(self.b(6.0) + 0.2, What::Dread(0.6));
        self.says(s, self.b(6.8), "in a hurry");
        // ---- the glove has them by the arm; and the teeth go round
        // (they hang by their wrists: it has one of the two arms, under the elbow, from the side)
        round_an_arm(s, rig, &self.l, 0.9, nape + Vec3::new(-0.30, 0.16, 0.0), Vec3::new(0.93, -0.30, -0.20), Vec3::Y);
        s.open(&self.l, 0.9, 0.3, Ease::Out);
        let sh = Spot::limb(J::ElbowL, [0.0, 0.07, 0.0]);
        { let mut h = self.l; s.by(&mut h, self.b(7.2), 1.2, sh, Ease::Soft, [-0.2, 0.05, 0.0]); self.l = h; }
        s.open(&self.l, GRIP, 0.15, Ease::Hit);
        { let mut h = self.l; s.by(&mut h, self.b(12.0), beats(4.6), sh, Ease::Line, [0.0; 3]); self.l = h; }
        let (saw, off) = (self.b(8.0), self.b(12.0));
        // (or it jams, and makes up for it)
        let by = *s.dice.pick(&[[0.0f32, 1.0, 2.0, 3.0], [0.0, 0.8, 2.2, 3.0], [0.0, 1.45, 2.15, 3.0]]);
        s.hum_to(saw - 0.3, off - saw + 0.4, "arm.on.mill.saw", Spot::On(ring, Vec3::ZERO), [0.5, 0.8], [0.8, 1.15]);
        for i in 0..4 {
            let t = saw + beats(by[i as usize]);
            // (to and fro, a little further each time; the teeth have to go through first)
            s.go(ring, Dof::RY, t, 0.5, -10.0 * (i + 1) as f32, Ease::Hit);
            s.go(ring, Dof::RY, t + 0.6, 0.3, -5.0 * (i + 1) as f32, Ease::Soft);
            s.fx(t + 0.05, 0.75, Fx::Sparks, Spot::On(ring, Vec3::new(0.10, 0.02, -0.06)), [0.6, 0.5, -0.8], 0.9);
            s.fx(t + 0.05, 0.75, Fx::Sparks, Spot::On(ring, Vec3::new(-0.10, 0.02, -0.06)), [-0.6, 0.5, -0.8], 0.9);
            s.cue(t, What::Hurt(0.5));
            s.shake(&self.r, 0.8, 0.006, 24.0);
        }
        self.they_say(s, self.b(9.0), "teeth");
        // ---- off
        let n = s.thing(Spot::limb(J::Neck, [0.0; 3]), Quat::IDENTITY);
        s.lay(n, off - 0.02, 0.01, Spot::On(ring, Vec3::NEG_Y * 0.012), Quat::from_rotation_y(20f32.to_radians()), Ease::Line, [0.0; 3]);
        s.parted(0, off, 0.0, Spot::thing(n), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.deed(off, Deed::Off(Part::Head, n));
        s.deed(off + 0.1, Deed::Wrong(1));
        s.go(ring, Dof::RY, off, 0.25, -40.0, Ease::Hit);
        s.sound(off, "arm.mill.tear", Spot::On(ring, Vec3::ZERO), 0.9, 1.1);
        s.sound(off, "arm.mill.joint", Spot::On(ring, Vec3::ZERO), 0.8, 0.9);
        s.cue(off, What::Jolt(0.14));
        s.cue(off, What::Hurt(1.0));
        s.fx(off, 1.0, Fx::Crackle, Spot::On(ring, Vec3::ZERO), [0.0, 1.0, 0.0], 1.0);
        s.fx(off, 1.6, Fx::Oil, Spot::limb(J::Neck, [0.0; 3]), [0.0, -1.0, 0.0], 0.6);
        s.rides(rig, q.collar, 0.0, 0.0, Spot::limb(J::Neck, [0.0, 0.004, 0.0]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(q.collar, off + 0.10, 0.12, true);
        s.rides(rig, self.id("payer"), 0.0, 0.0, Spot::On(ring, Vec3::NEG_Y * 0.040), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(self.id("payer"), off + 0.10, 0.12, true);
        for i in 0..3 { for l in 0..8 { s.shown(self.id(&format!("pay{i}.{l}")), off + 0.12, 0.10, true); } let c = rig.cord(&format!("pay{i}")); s.pays(rig, c, 0.0, 0.0, 0.16, Ease::Line); }
        s.fight(0, off, 0.05, 1.0);
        s.fight(0, off + 1.0, 1.4, 0.2);
        for j in 0..6 { s.shown(self.id(&format!("tooth{j}")), off + 0.3, 0.15, false); }
        // ---- it is put in the cup; and what is left of them is let down on the chair after all
        let cup = q.there(cradle::CUP);
        let (go, on) = (off + 0.35, self.b(17.0) - 0.2);
        const N: usize = 5;
        for i in 1..=N {
            let u = i as f32 / N as f32;
            let w = Ease::Soft.at(u);
            let m = nape.lerp(cup, w) + Vec3::Y * (0.30 * (PI * w).sin() + 0.012) + Vec3::Z * 0.12 * (PI * w).sin();
            { let mut h = self.r; s.carries(rig, &mut h, x, self.about(m, 6.0 * w), go + (on - go) * u, (on - go) / N as f32, if i == N { Ease::Oil } else { Ease::Line }, [0.0; 3]); self.r = h; }
        }
        s.go(ring, Dof::RY, go + 0.2, on - go - 0.6, -116.0, Ease::Soft);
        for i in 0..3 { let c = rig.cord(&format!("pay{i}")); s.pays(rig, c, go, on - go, 1.45 + 0.03 * i as f32, Ease::Soft); }
        s.lay(n, on, 0.22, q.cup(rig), faces_fire(), Ease::Hit, [0.0; 3]);
        s.sound(on + 0.2, "arm.mill.hook_home", q.cup(rig), 0.8, 1.0);
        s.go(q.lock, Dof::RY, on + 0.25, 0.30, 90.0, Ease::Hit);
        self.opens_ring(s, on + 0.55, Vec3::Z);
        { let mut h = self.r; s.home(&mut h, 1.6); self.r = h; }
        self.lights(s, on, 1.4, cup + Vec3::new(0.45, 0.95, 0.34), cup + Vec3::new(0.12, 0.2, 0.0), Ease::Soft);
        let sat = self.b(17.5);
        s.open(&self.l, 0.8, 0.2, Ease::Out);
        self.l.t = self.l.t.max(off + 0.4);
        { let mut h = self.l; s.by(&mut h, self.b(14.4), 1.0, Spot::At(Vec3::new(-0.50, 1.75, 0.10)), Ease::Out, [0.0; 3]); self.l = h; }
        for w in [J::AnkleL, J::AnkleR] { let at = s.pinned(0, w).unwrap_or(self.chair_at()); s.pin(0, w, off + 0.6, 0.6, at, 0.0, Ease::Drop); }
        self.sinks(s, self.b(14.2), sat);
        self.sits_down(s, sat);
        self.turned_in(s, sat + 0.1);
        self.about.set(sat + 1.2);
        self.lays_hands(s, self.b(19.2), self.b(20.1));
        self.rises(s, self.b(20.5), beats(2.0));
        self.strokes(s, self.b(21.2));
        s.shown(q.sheet, self.b(20.2), 0.3, true);
        q.sees_who_it_is(s, on + 0.6, 6.0);
        self.they_say(s, self.b(20.0), "who is that");
        self.says(s, self.b(22.8), "that was quick");
        self.dock.sends_off_by(s, self.b(23.0), 1);
        { let mut h = self.l; s.by(&mut h, self.b(24.4), 1.0, q.on([-0.25, 0.875, -0.16]), Ease::Soft, [0.0; 3]); self.l = h; }
        { let mut h = self.l; s.home(&mut h, 1.4); self.l = h; }
        self.bows(s, self.b(26.0), 1.0, 8.0);
        if s.dice.chance(0.8) { s.say(self.b(25.4), Voice::Watcher, "sits by herself"); }
        self.wrong(s, &q, &[Gap::new(self.b(22.9), self.b(28.4))], 2);
        let end = self.b(28.6);
        self.bows(s, end + 1.0, 1.2, 0.0);
        self.lights(s, end + beats(1.0), 1.6, LAMP.into(), Vec3::new(X + 0.10, 0.5, -0.8), Ease::Soft);
        q.goes(s, rig, end);
    }

    /// *Somebody has thought better of it.* The ring is about her neck, and four bolts are home, when a bell rings.
    fn back(&mut self, s: &mut Score) {
        let q = self.q;
        let rig = self.rig;
        self.arrives(s);
        let chair = Vec3::new(0.0, 0.62, -0.75);
        self.lights(s, self.b(0.6), 0.9, Vec3::new(0.10, 1.75, -0.35), chair, Ease::Soft);
        s.point(&self.l, Way::Dir(Vec3::new(0.36, -0.74, -0.56).normalize()), 1.2);
        { let mut h = self.l; s.by(&mut h, self.b(2.0), 1.6, Spot::At(Vec3::new(-0.02, 1.02, -0.46)), Ease::Soft, [0.0, 0.1, 0.0]); self.l = h; }
        s.open(&self.l, 0.12, 0.3, Ease::Soft);
        let sat = self.b(7.0);
        self.sinks(s, self.b(1.6), sat);
        self.says(s, self.b(5.6), "take a seat");
        self.sits_down(s, sat);
        s.open(&self.l, 0.5, 0.2, Ease::Soft);
        self.turned_in(s, sat + 0.05);
        self.about.set(sat + 1.2);
        self.lays_hands(s, self.b(8.6), self.b(9.6));
        self.rises(s, self.b(9.5), beats(2.0));
        s.shown(q.sheet, self.b(9.8), 0.3, true);
        self.they_say(s, self.b(11.0), "the sheet");
        { let mut h = self.l; s.by(&mut h, self.b(11.6), 0.9, Spot::At(Vec3::new(-0.62, 1.75, 0.10)), Ease::Soft, [0.0; 3]); self.l = h; }
        self.lights(s, self.b(12.0), 1.2, Vec3::new(0.34, 1.98, -0.10), self.nape + Vec3::Y * 0.25, Ease::Soft);
        self.takes_neck(s, self.b(13.6));
        self.bolts(s, 15.0, 4);
        self.they_say(s, self.b(15.6), "a collar");
        self.wrong(s, &q, &[Gap { hands: [false; 2], trunk: false, cup: false, ..Gap::new(self.b(10.3), self.b(13.0)) }], 1);
        // ---- a bell. Everything stops where it is, for as long as it rings; and two beats longer
        let bell = self.b(19.0);
        s.sound(bell, "arm.mill.bell_one", Spot::At(Vec3::new(0.0, 5.2, 1.0)), 0.9, 1.0);
        s.sound(bell + 1.2, "arm.mill.bell_one", Spot::At(Vec3::new(0.0, 5.2, 1.0)), 0.7, 1.0);
        self.lights(s, bell + 0.6, 0.5, Vec3::new(-0.10, 2.55, -0.20), Vec3::new(0.5, 4.2, -3.2), Ease::Snap);
        if self.awake() { s.sees(0, bell + 0.4, Some(Spot::At(Vec3::new(0.9, 2.2, -3.6)))); }
        self.says(s, bell + 2.4, "thought better");
        self.they_say(s, bell + 4.4, "thought better");
        // ---- the ring lets go, one bolt after the other
        let open = self.b(23.4);
        self.opens_ring(s, open, Vec3::X);
        { let mut h = self.r; s.home(&mut h, 1.8); self.r = h; }
        for e in 0..2 { s.lid(0, e, open + 0.1, 0.4, None); }
        self.lights(s, open + 1.0, 0.9, Vec3::new(0.30, 2.05, -0.20), self.nape + Vec3::Y * 0.25, Ease::Soft);
        // ---- hands and feet are let go; the frame comes down behind her, and in under her arms from there
        for i in 0..2 { q.strap(s, i, open + 0.8 + 0.3 * i as f32, 0.3, false); }
        s.shown(q.loops, open + 1.2, 0.2, false);
        s.floor(0, open + 1.4, None);
        let seat = self.hangs();
        let down = self.b(26.2);
        for (d, v) in [(Dof::RY, 90.0), (Dof::X, CLEAR)] { s.go(self.dock.frame, d, down - 1.1, 1.0, v, Ease::Soft); }
        self.dock.lowers(s, down, beats(2.3), seat - self.low());
        for i in 0..3 { s.go(self.id(&format!("dock.t{i}")), Dof::Long, down, beats(2.3), 0.34, Ease::Oil); }
        let t = self.b(29.0);
        for (i, w) in [J::WristL, J::WristR].into_iter().enumerate() { s.pin(0, w, down + 0.6, 0.8, Spot::On(q.chair, Vec3::new(-0.16, 0.44, [1.0, -1.0][i] * 0.10)), 1.0, Ease::Soft); }
        self.tilts(s, down - 1.0, 0.8, BEHIND);
        s.go(self.dock.frame, Dof::X, t - 0.55, 0.5, 0.0, Ease::Oil);
        self.tilts(s, t, 0.5, 0.0);
        s.sound(t, "arm.mill.clamp", Spot::limb(J::Chest, [0.0; 3]), 0.4, 1.0);
        s.shown(q.sheet, down + 0.4, 0.3, false);
        let has = self.has_again(s, t, 0.5);
        self.they_say(s, has + 0.6, "up again");
        // ---- the chair turns back to the hall, and the frame with it
        let round = has.max(self.b(29.9));
        for i in 0..2 {
            let z = [1.0f32, -1.0][i];
            s.pin(0, [J::AnkleL, J::AnkleR][i], round - 0.4, 0.5, Spot::On(q.chair, Vec3::new(q.sits.knees[i].x + 0.03, (q.sits.ankles[i].y + 0.03).max(0.20), z * 0.062 * self.k.max(0.8)) - Vec3::from(cradle::CHAIR)), 1.0, Ease::Soft);
        }
        q.turns(s, round, 1.2, -90.0);
        s.go(self.dock.frame, Dof::RY, round, 1.2, 0.0, Ease::Soft);
        // ---- to her feet, before the chair; for half a beat she stands by herself
        let rise = round + 1.3;
        for (i, w) in [J::AnkleL, J::AnkleR].into_iter().enumerate() { s.pin(0, w, rise - 0.05, 0.30, self.foot(i), 1.0, Ease::Soft); }
        self.dock.lowers(s, rise, beats(1.4), seat - self.stands());
        for i in 0..3 { s.go(self.id(&format!("dock.t{i}")), Dof::Long, rise, beats(1.4), 0.20, Ease::Oil); }
        self.tilts(s, rise, beats(1.3), AHEAD);
        s.go(self.dock.frame, Dof::X, rise, beats(1.3), ASIDE, Ease::Soft);
        if self.awake() { s.sees(0, rise - 0.6, Some(Spot::At(Vec3::new(0.4, 1.5, -4.0)))); }
        s.sits(0, rise, beats(1.3), 0.0, Ease::Soft);
        for w in [J::KneeL, J::KneeR] { if let Some(at) = s.pinned(0, w) { s.pin(0, w, rise, beats(0.9), at, 0.0, Ease::Soft); } }
        s.sound(rise + beats(1.4), "arm.mill.stands", self.foot(0), 0.35, 1.1);
        // ---- up with her, and off, with a bell
        let up = crate::pulse::on(rise + beats(2.0), 0.5);
        for (i, w) in [J::AnkleL, J::AnkleR].into_iter().enumerate() {
            s.pin(0, w, up + 0.10, 0.45, Spot::On(self.dock.loops[i], Vec3::ZERO), 0.7, Ease::Soft);
            s.sound(up + 0.50 + 0.12 * i as f32, "arm.mill.latch", Spot::On(self.dock.loops[i], Vec3::ZERO), 0.35, 1.1);
        }
        self.tilts(s, up + 0.2, beats(1.4), 0.0);
        s.go(self.dock.frame, Dof::X, up + 0.4, beats(1.6), 0.0, Ease::Soft);
        self.dock.lowers(s, up, beats(4.0), 0.0);
        for i in 0..3 { s.go(self.id(&format!("dock.t{i}")), Dof::Long, up, beats(4.0), 0.0, Ease::Oil); }
        self.lights(s, up + beats(4.0), beats(3.6), Vec3::new(0.30, 3.30, -0.05), Vec3::new(0.0, 4.1, -0.8), Ease::Soft);
        self.bows(s, up + beats(3.0), 1.6, 13.0);
        self.says(s, up + beats(3.2), "another time");
        let away = self.dock.turns_away(s, up + beats(4.6));
        s.sound(away, "arm.mill.bell_line", Spot::At(Vec3::new(0.0, 5.2, -0.8)), 0.8, 1.0);
        s.deed(away, Deed::Pass(1));
        s.go(self.dock.frame, Dof::Size, away, 0.01, -1.0, Ease::Line);
        s.consists(0, away, 0);
        // ---- and the table goes on without anybody
        s.go(q.chair, Dof::RY, away + 0.4, 1.0, 0.0, Ease::Soft);
        self.bows(s, away + 2.4, 1.4, 0.0);
        self.lights(s, away + 2.6, 1.6, LAMP.into(), Vec3::new(X + 0.10, 0.5, -0.8), Ease::Soft);
        { let mut h = self.l; s.home(&mut h, 1.4); self.l = h; }
        if s.dice.chance(0.7) { s.say(away + 1.0, Voice::Watcher, "had back"); }
        q.goes_empty(s, rig, away + beats(2.0));
    }

    /// *Would you get up, please.* She comes with her own head in something, on the hooks behind the table; she is let out of it and into the cup, and sees what she was until four o'clock.
    fn again(&mut self, s: &mut Score) {
        let (rig, q) = (self.rig, self.q);
        let none = Job { has: 0, ..*self.j };
        self.t0 = Table::of(rig, &none).comes_empty(s, rig, &cradle::way_in(AT));
        s.set(self.dock.frame, Dof::Size, GONE - 1.0);
        s.consists(0, 0.0, self.j.has & Part::Head.bit());
        // ---- what she is in hangs there by its shoulders; and her head is on it
        let hook = Vec3::from(cradle::HOOKS[0]);
        let on = hook + Vec3::new(0.0, -0.02, -0.05);
        let body = s.making(Spot::On(q.root, on), Quat::IDENTITY);
        let neck = on + Vec3::Y * 0.06;
        s.parted(0, 0.0, 0.0, Spot::On(q.root, neck), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.fight(0, 0.0, 0.1, if self.awake() { 0.4 + 0.5 * self.j.fight } else { 0.0 });
        self.says(s, self.b(0.4), "get up");
        self.they_say(s, self.b(2.4), "get up");
        self.lights(s, self.b(0.8), 1.4, q.there([0.35, 2.35, 0.55]), q.there((neck + Vec3::Y * 0.2).into()), Ease::Soft);
        self.bows(s, self.b(1.6), 1.6, 12.0);
        if self.awake() { s.sees(0, 0.2, Some(Spot::At(Vec3::new(1.0, 1.6, -4.0)))); s.sees(0, self.b(0.8), Some(Spot::On(self.torch, Vec3::ZERO))); s.sees(0, self.b(3.0), Some(q.cup(rig))); }
        // ---- the ring from behind, six bolts from the sixth beat on
        self.nape = q.there(neck.into());
        let x = ring_lies();
        let at = self.about(self.nape + Vec3::Y * 0.012, 0.0);
        { let mut h = self.r; s.carries(rig, &mut h, x, Affine3A::from_translation(Vec3::new(0.12, 0.16, 0.60)) * at, self.b(3.4), 1.8, Ease::Soft, [0.0, 0.1, 0.0]); self.r = h; }
        { let mut h = self.r; s.carries(rig, &mut h, x, at, self.b(5.0), 1.2, Ease::Stalk, [0.0; 3]); self.r = h; }
        for n in ["ring.l", "ring.r"] { s.go(self.id(n), Dof::RY, self.b(5.0), 0.24, 0.0, Ease::Hit); }
        let ring = self.id("ring");
        s.sound(self.b(5.0) + 0.2, "arm.mill.collar", Spot::On(ring, Vec3::ZERO), 0.8, 1.0);
        self.bolts(s, 6.0, 6);
        self.they_say(s, self.b(9.0), "a collar");
        self.says(s, self.b(13.0), "to the left");
        self.lights(s, self.b(14.0), 1.0, q.there([0.25, 2.05, 0.35]), self.nape + Vec3::Y * 0.22, Ease::Soft);
        // ---- a quarter turn; and over the table with her
        let turn = self.b(18.0);
        let n = s.thing(Spot::On(q.root, neck), Quat::IDENTITY);
        s.lay(n, turn - 0.02, 0.01, Spot::On(ring, Vec3::NEG_Y * 0.012), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.parted(0, turn - 0.02, 0.01, Spot::thing(n), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.deed(turn, Deed::Off(Part::Head, n));
        s.go(ring, Dof::RY, turn, 0.40, -90.0, Ease::Hit);
        s.sound(turn, "arm.mill.keyturn", Spot::On(ring, Vec3::ZERO), 1.0, 0.9);
        s.cue(turn, What::Jolt(0.08));
        s.cue(turn, What::Hurt(0.6));
        s.fx(turn, 0.5, Fx::Crackle, Spot::On(ring, Vec3::ZERO), [0.0, 1.0, 0.0], 0.9);
        let cup = q.there(cradle::CUP);
        let (go, in_) = (turn + 0.6, self.b(22.0) - 0.2);
        const N: usize = 5;
        for i in 1..=N {
            let u = i as f32 / N as f32;
            let w = Ease::Soft.at(u);
            let m = self.nape.lerp(cup, w) + Vec3::Y * (0.22 * (PI * w).sin() + 0.012);
            { let mut h = self.r; s.carries(rig, &mut h, x, self.about(m, 6.0 * w), go + (in_ - go) * u, (in_ - go) / N as f32, if i == N { Ease::Oil } else { Ease::Line }, [0.0; 3]); self.r = h; }
        }
        s.go(ring, Dof::RY, go + 0.1, in_ - go - 0.4, -96.0, Ease::Soft);
        s.lay(n, in_, 0.22, q.cup(rig), faces_fire(), Ease::Oil, [0.0; 3]);
        s.sound(in_ + 0.2, "arm.mill.hook_home", q.cup(rig), 0.7, 1.0);
        s.go(q.lock, Dof::RY, in_ + 0.25, 0.3, 90.0, Ease::Hit);
        self.opens_ring(s, in_ + 0.55, Vec3::Z);
        { let mut h = self.r; s.home(&mut h, 1.6); self.r = h; }
        if self.awake() { s.sees(0, in_ + 0.5, Some(Spot::thing(body))); }
        self.they_say(s, in_ + 1.4, "what one was");
        // ---- the glove has it off the hook, and it goes over the edge behind
        s.point(&self.l, Way::Dir(Vec3::new(0.30, -0.62, -0.72).normalize()), 1.2);
        s.open(&self.l, 0.8, 0.3, Ease::Out);
        let hold = Spot::Thing(body, Vec3::new(0.0, 0.04, 0.06));
        { let mut h = self.l; s.by(&mut h, self.b(21.0), 1.6, hold, Ease::Soft, [0.0, 0.1, 0.1]); self.l = h; }
        s.open(&self.l, 0.10, 0.2, Ease::Hit);
        s.sound(self.b(21.0), "arm.mill.clamp", hold, 0.6, 0.9);
        let edge = Vec3::from(FALL) + Vec3::new(0.0, 0.62, -0.12);
        let up = self.b(21.4);
        let to = |p: Vec3| Spot::At(p);
        s.lay(body, up, beats(1.0), to(q.there(on.into()) + Vec3::new(0.0, 0.42, 0.30)), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        s.point(&Hand { arm: self.l.arm, t: up + beats(0.6) }, Way::Dir(Vec3::new(0.34, -0.55, 0.76).normalize()), beats(1.4));
        s.lay(body, up + beats(1.0), beats(1.6), to(edge), Quat::from_rotation_y(0.4), Ease::Soft, [0.1, 0.10, 0.0]);
        { let mut h = self.l; s.by(&mut h, up + beats(2.6), beats(2.6), hold, Ease::Line, [0.0; 3]); self.l = h; }
        let tip = self.b(24.0);
        s.open(&self.l, 1.0, 0.2, Ease::Out);
        // (the glove stays where it lets go)
        { let mut h = self.l; s.by(&mut h, tip + 0.03, 0.03, to(edge + Quat::from_rotation_y(0.4) * Vec3::new(0.0, 0.04, 0.06)), Ease::Line, [0.0; 3]); self.l = h; }
        s.lay(body, tip, 0.95, to(edge + Vec3::new(0.0, -3.6, 0.95)), Quat::from_rotation_y(0.4) * Quat::from_rotation_x(1.2), Ease::In, [0.0, 0.25, 0.0]);
        s.size(body, tip + 0.93, 0.02, GONE, Ease::Line);
        s.sound(tip, "arm.mill.let", to(edge), 0.6, 0.9);
        s.deed(tip + 0.95, Deed::Out(body, 1));
        self.lights(s, tip - 0.2, 1.2, Vec3::new(0.35, 2.55, 0.75), edge, Ease::Soft);
        // ---- two beats, and twenty-eight metres down a flame stands up out of the furnace
        let fire = tip + beats(2.0);
        s.fx(fire, 1.6, Fx::Fire, Spot::At(Vec3::new(0.0, 0.6, 3.1)), [0.0, 1.0, 0.0], 2.6);
        s.sound(fire, "arm.mill.roar", Spot::At(Vec3::new(0.0, -4.0, 4.0)), 0.9, 0.8);
        if self.awake() { s.sees(0, fire, Some(Spot::At(Vec3::new(0.0, 1.8, 3.0)))); s.cue(fire, What::Dread(0.5)); }
        self.they_say(s, fire + 1.8, "the flame");
        { let mut h = self.l; s.by(&mut h, fire + 0.4, 0.8, Spot::At(Vec3::new(-0.40, 2.0, 1.2)), Ease::Out, [0.0; 3]); self.l = h; }
        { let mut h = self.l; s.home(&mut h, 1.4); self.l = h; }
        self.says(s, self.b(28.4), "as you were");
        // (nobody is sitting there: there is only she)
        self.wrong(s, &q.with(q.she, false), &[Gap { hands: [false; 2], trunk: false, ..Gap::new(in_ + 3.2, self.b(30.6)) }], 1);
        let end = self.b(31.0);
        self.bows(s, end, 1.4, 0.0);
        self.lights(s, end + beats(1.0), 1.6, LAMP.into(), Vec3::new(X + 0.10, 0.5, -0.8), Ease::Soft);
        q.goes(s, rig, end);
        if self.house == 1 { s.sound(self.b(0.4), "arm.mill.tap3", q.on([-0.2, 0.8, 0.0]), 0.4, 1.0); }
    }
}
/// Whoever sits at a table looks to the street.
fn faces_street_() -> Quat {
    cradle::faces_street()
}

// ------------------------------------------------------------------------------------------------ what is said there

const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    // ---- whoever stands by, and says it for the usher: it has no face
    l(Head, "take a seat", Any, "Take a seat, please."),
    l(Head, "take a seat", Fond, "Take a seat, please. You have been on your feet the whole {day}."),
    l(Head, "take a seat", Sour, "Sit down, please. It is what the chair is for."),
    l(Head, "take a seat", Soft, "Take a seat, please. It holds. I have tried it myself."),
    l(Head, "take a seat", Exact, "A seat, please. Your back against the slat, your soles on the rest."),
    l(Head, "a likeness", Any, "That is you, from the side. A likeness, for later."),
    l(Head, "a likeness", Fond, "Isn't it like you? He has never seen you, and look at the nose."),
    l(Head, "a likeness", Exact, "Dotted is what goes. The line is what stays."),
    l(Head, "a likeness", Sour, "That is what it says on the sheet. I did not draw it."),
    l(Head, "guess", Any, "Somebody is going to sit opposite you. Who do you think it is?"),
    l(Head, "guess", Fond, "You are expecting somebody. Guess who."),
    l(Head, "guess", Soft, "There is one more coming. You know her. You need not be afraid of her."),
    l(Head, "warmer", Any, "Warmer. Nearer home than that."),
    l(Head, "warmer", Fond, "Ah, no. But you are fond of her. I should think so."),
    l(Head, "warmer", Exact, "No. The same height. The same shoes."),
    l(Head, "guess again", Any, "You have known her longer than anybody."),
    l(Head, "guess again", Soft, "Who do you see when it is dark, and you walk past a shop?"),
    l(Head, "guess again", Fond, "She has never once looked you in the face. She is going to now."),
    l(Head, "to the left", Any, "A quarter turn to the left. That is all it is."),
    l(Head, "to the left", Exact, "On the seventh beat. To the left."),
    l(Head, "to the left", Soft, "To the left. Look at the lamps, while you can turn to them."),
    l(Head, "raise a hand", Any, "Would you raise a hand?"),
    l(Head, "raise a hand", Fond, "And now would you raise a hand? Either will do. See who does it."),
    l(Head, "raise a hand", Exact, "A hand, please. As if you knew the answer."),
    l(Head, "raise a hand", Sour, "Raise a hand, please, so that one sees that it goes."),
    l(Head, "thank you", Any, "Thank you. Nine out of nine."),
    l(Head, "thank you", Fond, "Thank you. They get on already."),
    l(Head, "thank you", Exact, "Thank you. I'll write that down."),
    l(Head, "not that one", Any, "No, no. A hand up, I said. Not a hand out."),
    l(Head, "not that one", Soft, "She only wanted to see whether you were real. Put it back, there."),
    l(Head, "not that one", Sour, "Back. Down. There are straps for that."),
    l(Head, "bon voyage", Any, "First floor up on your right. Mind the edge."),
    l(Head, "bon voyage", Fond, "There. The two of you will have so much to say to one another."),
    l(Head, "bon voyage", Soft, "It is a slow lift. You will have time to get used to it."),
    l(Head, "sleeps", Any, "She will wake up when it is asked for."),
    l(Head, "sleeps", Soft, "Leave her under it. It is no worse than a birdcage."),
    l(Head, "sleeps", Sour, "Off first. One coin. They could all have that, and nobody ticks it."),
    l(Head, "in a hurry", Any, "Then it is done standing."),
    l(Head, "in a hurry", Sour, "They will not sit. They never will, the ones who have been told."),
    l(Head, "in a hurry", Exact, "With teeth, then. A grade less. It says so on the sheet now."),
    l(Head, "that was quick", Any, "There. And now you are sitting after all."),
    l(Head, "that was quick", Fond, "You see? It is quite a comfortable chair."),
    l(Head, "thought better", Any, "One moment. Somebody has thought better of it."),
    l(Head, "thought better", Exact, "Stop. Four bolts of six. Somebody has thought better of it."),
    l(Head, "thought better", Sour, "The bell. Now they think. Out with them again, all four."),
    l(Head, "another time", Any, "Another time, perhaps."),
    l(Head, "another time", Fond, "Do give them my regards. It was a pleasure to have you sit here."),
    l(Head, "another time", Soft, "Go home. Do not tell them how it is here. They will only ask."),
    l(Head, "get up", Any, "Would you get up, please?"),
    l(Head, "get up", Fond, "Back so soon? Would you get up, please?"),
    l(Head, "get up", Exact, "Up, please. That is wanted no longer."),
    l(Head, "as you were", Any, "As you were."),
    l(Head, "as you were", Sour, "As you were. Next round."),
    l(Head, "as you were", Soft, "There. Now you are only yourself again. For a floor or two."),
    // ---- whoever comes in a frame, and leaves at a table
    l(Victim, "a table for two", Any, "A table for two? Who else is coming?"),
    l(Victim, "a table for two", Talks, "Green cloth. We had one at home, for cards. I never won once."),
    l(Victim, "a table for two", Pleads, "I am not hungry. Really I am not. I don't need to sit."),
    l(Victim, "a table for two", Proud, "I was not told that there would be company."),
    l(Victim, "a table for two", Bargains, "I'll sit down. If it is only sitting down, I'll do it, and then I go home."),
    l(Victim, "a table for two", Fights, "I am not sitting on that. Not on that one."),
    l(Victim, "a table for two", Numb, "A chair. That is something."),
    l(Victim, "a table for two", Warns, "Don't sit down! Whatever it says, don't sit down!"),
    l(Victim, "the sheet", Any, "That is me. Why are my arms dotted?"),
    l(Victim, "the sheet", Talks, "I always wanted to be drawn. One imagines it with a hat."),
    l(Victim, "the sheet", Pleads, "Could it be somebody else? It could be somebody else. From the side one can't tell."),
    l(Victim, "the sheet", Proud, "My back is not as round as that."),
    l(Victim, "the sheet", Bargains, "I could be drawn again. I'd hold still. I'd hold still for hours."),
    l(Victim, "the sheet", Numb, "Me. Yes. And there it is written what for."),
    l(Victim, "guesses", Any, "My sister?"),
    l(Victim, "guesses", Pleads, "Is it somebody who has come to fetch me? It is, isn't it?"),
    l(Victim, "guesses", Bargains, "If I guess right, may I go?"),
    l(Victim, "guesses", Talks, "The piano teacher. No. Then somebody from the shop. It had better not be the piano teacher."),
    l(Victim, "guesses", Proud, "I do not guess. One announces people."),
    l(Victim, "guesses", Warns, "Nobody is coming. It is a trick, there is nobody, look at the cup!"),
    l(Victim, "guesses", Numb, "Nobody."),
    l(Victim, "guesses", Any, "{dear}? Is it {dear}?"),
    l(Victim, "knows", Any, "Oh. Oh, no."),
    l(Victim, "knows", Pleads, "Not me. Please. Say that it isn't me."),
    l(Victim, "knows", Proud, "I see. Then there is nobody to be introduced to."),
    l(Victim, "knows", Numb, "Me."),
    l(Victim, "what is behind me", Any, "There is something at my neck. What is behind me?"),
    l(Victim, "what is behind me", Pleads, "Will it hurt? You might tell me whether it hurts."),
    l(Victim, "a collar", Any, "It is cold. What is that?"),
    l(Victim, "a collar", Talks, "It fits. That is what is so.. it fits very well. Who measured me?"),
    l(Victim, "a collar", Fights, "Take that collar off! Take it off my neck!"),
    l(Victim, "a collar", Proud, "I have my own collars, thank you."),
    l(Victim, "a collar", Bargains, "Not all six. Four would hold me. Four would do."),
    l(Victim, "over the table", Any, "I'm.. who has me? Who is carrying me?"),
    l(Victim, "over the table", Talks, "Now I am flying. I have always wanted to know. It is not like that at all."),
    l(Victim, "over the table", Pleads, "Don't drop me. Please don't drop me."),
    l(Victim, "over the table", Numb, "I am so light."),
    l(Victim, "who is that", Any, "She has my dress on."),
    l(Victim, "who is that", Pleads, "Is she all right? She sits so still. Is she all right?"),
    l(Victim, "who is that", Talks, "One never sees it from outside. I thought I sat straighter."),
    l(Victim, "who is that", Proud, "So that is what they saw. Coming in. All these years."),
    l(Victim, "who is that", Bargains, "Put me back. I have seen it now. That was what you wanted, wasn't it? I've seen it."),
    l(Victim, "who is that", Fights, "That is mine! That is mine, that over there! Give it back!"),
    l(Victim, "who is that", Warns, "Look at your hands! Look at them while they are still next to you!"),
    l(Victim, "who is that", Numb, "That's me, then. And who am I?"),
    l(Victim, "a hand goes up", Any, "That is not.. I did that. I did that, over there."),
    l(Victim, "a hand goes up", Pleads, "She does what I want. Tell her to get up. I am telling her to get up!"),
    l(Victim, "a hand goes up", Talks, "Hello. Hello, over there. She is waving. No. I am waving."),
    l(Victim, "a hand goes up", Proud, "Put it down again. One does not point oneself out."),
    l(Victim, "a hand goes up", Bargains, "It still works! Do you see? It all still works, you could just as well.."),
    l(Victim, "a hand goes up", Numb, "It goes up. I can feel the air on it."),
    l(Victim, "reaches", Fights, "Come here! Come here and get me out of this!"),
    l(Victim, "reaches", Any, "She wants to help me."),
    l(Victim, "no hand", Any, "With what?"),
    l(Victim, "no hand", Proud, "You have the list. You know very well that there is none."),
    l(Victim, "will not sit", Any, "I won't sit down! I am not going to sit down!"),
    l(Victim, "will not sit", Fights, "Come nearer with that and I'll kick it over the edge!"),
    l(Victim, "will not sit", Pleads, "Let me stand. I'd like to stand. What does it matter to you whether I stand?"),
    l(Victim, "teeth", Any, "It has teeth! It has got teeth!"),
    l(Victim, "thought better", Any, "Who? Who has thought better of it?"),
    l(Victim, "thought better", Pleads, "They have come. I knew they would come. I said so."),
    l(Victim, "thought better", Proud, "I should hope so."),
    l(Victim, "thought better", Numb, "Oh. Do I have to get up again?"),
    l(Victim, "up again", Any, "Up. We are going up. Please let it be up all the way."),
    l(Victim, "up again", Talks, "I'll never complain about a frame again. It is a lovely frame. It is quite a comfortable frame."),
    l(Victim, "up again", Warns, "Think of somebody! If they think of you up there, it rings! Think of somebody!"),
    l(Victim, "get up", Any, "I had just got used to it."),
    l(Victim, "get up", Proud, "I was promised that this was for good."),
    l(Victim, "get up", Pleads, "Can't I keep it? I do what it is for. I do it every day."),
    l(Victim, "get up", Numb, "Again."),
    l(Victim, "what one was", Any, "That was me until four o'clock."),
    l(Victim, "what one was", Talks, "I could go up stairs in that. Two at a time. One forgets how quickly one gets fond of something."),
    l(Victim, "what one was", Numb, "And whose is that?"),
    l(Victim, "the flame", Any, "That was it."),
    l(Victim, "the flame", Proud, "It burnt well. One may say that."),
    l(Victim, "the flame", Pleads, "It had been burning ever since I was switched on. And somebody breathes on it."),
    // ---- whoever hangs at the gate with the clock over them, and is next
    l(Watcher, "saw that", Any, "She put her hand up. Did you see? From over there."),
    l(Watcher, "saw that", Talks, "It holds the chair for one. Nobody has held a chair for me since my wedding.. since a wedding I was at."),
    l(Watcher, "saw that", Pleads, "Ten minutes. It says ten minutes. Somebody may still come in ten minutes."),
    l(Watcher, "saw that", Warns, "Shut your eyes when it turns you! Don't look across! Shut your eyes!"),
    l(Watcher, "saw that", Numb, "To the left. I'll remember that."),
    l(Watcher, "saw that", Fights, "It isn't going to get me into that chair."),
    l(Watcher, "sits by herself", Any, "I'll sit. I'm sitting down. Look, I am sitting."),
    l(Watcher, "sits by herself", Proud, "One sits down when one is asked. Then it does not come to that."),
    l(Watcher, "had back", Any, "She's going up. She is really going up!"),
    l(Watcher, "had back", Pleads, "Mine too. Ask whether there is one for me. There must be one for me."),
    l(Watcher, "had back", Numb, "It isn't for me. It wasn't the right bell."),
    // ---- whoever works there
    l(Staff, "the usher", Any, "It used to be a hoist. Nobody taught it to bow."),
    l(Staff, "the usher", Sour, "They always look at the cup. Nobody ever looks at the chair."),
    l(Staff, "the usher", Fond, "It waits four beats before it asks for the hand. It does that by itself. I call that manners."),
    l(Staff, "the usher", Soft, "I look at the floor when the lamp comes round. Then I need not see whose turn it is."),
    l(Staff, "the usher", Keen, "Sixty-four seconds. I have seen it do it in thirty-eight."),
    l(Staff, "the usher", Exact, "Left tail: Lamp Street. That one is four houses from ours."),
];
