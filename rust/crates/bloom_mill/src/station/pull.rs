//! The pull: a black gate as high as the room, a striped drum in each of its corners, and on each drum a chain with something at its end that has jaws. Where the four chains cross there is
//! room for somebody. (-14; runs it: staff, the Lever and the Mate, who bet)
//!
//! The four are alive as dogs are that belong to the house. They hang from their drums or stand up out of their holes, look at whoever comes, and know what a wrist is. When they have hold,
//! somebody is drawn back into the gate, before a lamp as large as a cartwheel; the chains rattle, and then all four stop rattling in the same moment.
//!
//! `out.0`: the rail; `out.1`: the mouth: two flaps in the deck under the gate, down to the hopper.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Body, Figure, Held, Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::Stuff;
use crate::phrases::Hands;
use crate::rig::{Cord, Join, Rests, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Mat3, Quat};

pub const MAKE: Make = Make {
    id: "pull",
    name: "the pull",
    sort: Sort::Station,
    room: [6.9, 4.6, 5.8],
    options: &[
        Choice { id: "four", name: "All four", about: "Sixty an hour.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "turns", name: "One after another", about: "And slack between.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "stretch", name: "Taut", about: "Taken up, and left there until the next one is at the gate.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "bet", name: "A bet", about: "Both name a limb and chalk it. Then all four at once.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "bolts", name: "Undone first", about: "No grade is lost. Nobody has time for it.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.55, 14.0, 2.0, 8.2],
};
/// In which plane the gate stands, and where the bottom of their spine is in it.
const PLANE: f32 = 0.30;
const SEAT: P3 = [0.0, 2.02, PLANE];
/// They are let down before it, only so far, and drawn back into it.
const DOWN: f32 = 1.17;
const BACK: f32 = 1.05;
/// The four drums: their left hand, their right hand, their left foot, their right foot; and where each chain comes out: from the drum itself above, out of a hole in the deck below.
const DRUM: [P3; 4] = [[-2.44, 4.14, 0.32], [2.44, 4.14, 0.32], [-2.44, 0.98, 0.32], [2.44, 0.98, 0.32]];
const FROM: [P3; 4] = [[-2.10, 3.90, PLANE], [2.10, 3.90, PLANE], [-0.80, 0.44, PLANE], [0.80, 0.44, PLANE]];
/// Where each of them is when nobody wants anything.
const REST: [P3; 4] = [[-1.98, 2.18, 0.16], [2.02, 2.04, 0.18], [-0.98, 1.04, 0.10], [1.02, 1.16, 0.06]];
/// What each of them has hold of: by which joint, on by which, and which part that is.
const ENDS: [(J, J, Part); 4] = [(J::WristL, J::ShoulderL, Part::ArmL), (J::WristR, J::ShoulderR, Part::ArmR), (J::AnkleL, J::HipL, Part::LegL), (J::AnkleR, J::HipR, Part::LegR)];
/// How long the chains are, and of how many links.
const CHAIN: [(f32, usize); 4] = [(4.4, 15), (4.4, 15), (2.8, 10), (2.8, 10)];
const DRUM_R: f32 = 0.34;
const X: [f32; 4] = [-1.0, 1.0, -1.0, 1.0];
/// Jaws that are shut round something; and as wide as they go, degrees.
const WIDE: f32 = 62.0;

/// How high the deck is, so far from its middle.
fn deck(x: f32) -> f32 {
    0.30 + (x.abs() - 0.62).max(0.0) * 0.112
}
/// How such a head stands when its jaws point along `d`, and its neck goes off towards `neck`.
fn head(d: Vec3, neck: Vec3) -> Quat {
    let z = -d.normalize_or(Vec3::NEG_Z);
    let y = (neck - z * neck.dot(z)).normalize_or(if z.y.abs() > 0.9 { Vec3::Z } else { Vec3::Y });
    Quat::from_mat3(&Mat3::from_cols(y.cross(z), y, z))
}

// ------------------------------------------------------------------------------------------------ what it looks like

/// A chain on a drum: its first end is wound up there, and it comes out link by link ([`Score::pays`]).
#[allow(clippy::too_many_arguments)]
fn chain(k: &mut Bench, name: &str, a: (Id, P3, P3), b: (Id, P3, P3), long: f32, links: usize, r: f32, way: [f32; 2], m: Stuff) {
    let l = long / links as f32;
    let one = k.cast(|k| {
        let t = r * 0.40;
        for s in [-1.0f32, 1.0] {
            k.beam([s * r * 0.70, -l * 0.36, 0.0], [s * r * 0.70, l * 0.36, 0.0], t, t, m);
            for v in [-1.0f32, 1.0] { k.beam([s * r * 0.74, v * l * 0.32, 0.0], [s * r * 0.10, v * l * 0.63, 0.0], t, t, m); }
        }
    });
    let links = (0..links).map(|i| { let q = k.free_bone(format!("{name}.{i}")); k.on(q, |k| k.put(&one, Affine3A::IDENTITY)); q }).collect();
    k.joins.push(Join::Cord(Cord { links, a: (a.0, a.1.into(), a.2.into()), b: (b.0, b.1.into(), b.2.into()), long, stiff: way[0], hang: way[1], chain: true, live: 0.003 }));
}
/// What is at the end of a chain. Its neck goes off along +y, its jaws open towards -z; shut, they are a ring round a wrist that lies along y.
fn mouth(k: &mut Bench, i: usize, bone: Stuff, eye: Stuff) {
    k.loft(&[([0.0, 0.21, 0.075], [0.045, 0.045], 2.2), ([0.0, 0.13, 0.085], [0.090, 0.085], 2.6), ([0.0, 0.02, 0.105], [0.130, 0.100], 2.8), ([0.0, -0.07, 0.095], [0.085, 0.060], 2.4)], [0.0, -1.0, 0.0], 7, S::BLACK_IRON);
    // a crest of bone, and an eye on either side
    k.gut(&[(Vec3::new(0.0, 0.17, 0.115), 0.014), (Vec3::new(0.0, 0.08, 0.165), 0.026), (Vec3::new(0.0, -0.05, 0.150), 0.012)], 5, bone);
    for x in [-1.0f32, 1.0] { k.cube([x * 0.064, 0.055, 0.085], [0.022, 0.024, 0.026], eye); }
    k.tube([0.0, -0.075, 0.075], [0.0, 0.085, 0.075], 0.026, 6, S::STEEL);
    for (n, x) in [("l", -1.0f32), ("r", 1.0)] {
        k.part(&format!("jaw{i}.{n}"), [x * 0.012, 0.0, 0.075], |k| {
            for y in [-0.036f32, 0.036] { k.gut(&[(Vec3::new(x * 0.012, y, 0.0), 0.024), (Vec3::new(x * 0.074, y, -0.050), 0.024), (Vec3::new(x * 0.078, y * 1.1, -0.115), 0.019), (Vec3::new(x * 0.046, y * 0.9, -0.165), 0.013), (Vec3::new(x * 0.004, y * 0.7, -0.176), 0.004)], 5, bone); }
            k.cube([x * 0.062, 0.0, -0.078], [0.012, 0.072, 0.070], S::RUBBER);
        });
    }
}

fn build(k: &mut Bench, s: &Spec) {
    idle::build(k);
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let pale = if black { S::STEEL } else { S::BONE };
    let post = if black { S::PLATE_DARK } else { S::PLATE_RUST };
    // ---- the deck: it slopes from both sides to the mouth in its middle
    for x in [-1.0f32, 1.0] {
        let (a, b) = (x * 0.62, x * 3.32);
        let (l, r) = (f32::min(a, b), f32::max(a, b));
        let y = |v: f32| deck(v);
        k.hull([[l, 0.0, -1.30], [r, 0.0, -1.30], [r, 0.0, 1.70], [l, 0.0, 1.70], [l, y(l), -1.30], [r, y(r), -1.30], [r, y(r), 1.70], [l, y(l), 1.70]], S::TREAD).clad(F::Front, S::PLATE_DARK).band(F::Front, 0.0, 0.10, S::HAZARD);
        // where a chain comes up: a hole with a lip of bone
        let at = Vec3::new(x * 0.80, deck(0.80), PLANE);
        k.lathe([at.x, at.y - 0.02, at.z], [0.0, 1.0, 0.0], &[[0.200, 0.0], [0.190, 0.05], [0.150, 0.11], [0.110, 0.13], [0.100, 0.07], [0.100, 0.0]], 10, pale);
        k.tube([at.x, at.y + 0.02, at.z], [at.x, at.y + 0.035, at.z], 0.100, 10, S::OIL);
        k.cube([x * 1.62, deck(1.62) + 0.06, PLANE], [1.50, 0.11, 0.22], S::PLATE_DARK);
    }
    k.cube([0.0, 0.15, -0.82], [1.24, 0.30, 0.96], S::TREAD).clad(F::Front, S::PLATE_DARK).band(F::Front, 0.0, 0.10, S::HAZARD);
    k.cube([0.0, 0.15, 1.32], [1.24, 0.30, 0.76], S::TREAD);
    k.cube([0.0, 0.03, 0.30], [1.24, 0.06, 1.28], S::OIL.grain(0.2));
    for (n, x) in [("flap.l", -1.0f32), ("flap.r", 1.0)] {
        k.part(n, [x * 0.60, 0.285, 0.30], |k| {
            k.cube([-x * 0.295, 0.0, 0.0], [0.58, 0.035, 1.24], S::STEEL).draw(F::Top, |t, d| { for _ in 0..22 { let (u, v) = (d.int(1, t.w - 3), d.int(1, t.h - 3)); for i in 0..d.int(3, 10) { t.lift(u + i / 3, v + i, -1.2); } } });
            k.tube([0.0, -0.01, -0.60], [0.0, -0.01, 0.60], 0.030, 6, S::IRON);
            k.teeth([-x * 0.585, 0.0, -0.56], [-x * 0.585, 0.0, 0.56], [-x, 0.1, 0.0], 9, 0.035, S::STEEL);
        });
    }
    // ---- the gate: two posts, what they carry, and a chest that stands open: five ribs from either side, that reach in behind whoever hangs there
    k.both(|k| {
        k.taper([3.05, 0.0, 0.42], [0.62, 0.92], [2.98, 5.40, 0.42], [0.46, 0.64], post).panel(F::Sides, 0.09);
        k.spine(&[[3.02, 0.62, 0.94], [3.00, 2.6, 0.92], [2.94, 5.1, 0.80]], [0.0, 0.0, 1.0], 0.26, 0.20, bone);
        k.beam([2.86, 4.62, 0.42], [2.10, 5.40, 0.42], 0.18, 0.24, S::BLACK_IRON);
    });
    k.stand([0.0, 5.36, 0.42], [6.44, 0.42, 0.70], S::BLACK_IRON).band(F::Front, 0.0, 0.06, S::STEEL).sign(F::Front, "60 AN HOUR", 2, 0xC9A227);
    for (n, x) in [("chest.l", -1.0f32), ("chest.r", 1.0)] {
        k.part(n, [x * 2.82, 2.70, 0.86], |k| for i in 0..5 {
            let u = i as f32 / 4.0;
            let y = -1.36 + 2.72 * u;
            let long = 1.62 - 0.55 * (u - 0.5).powi(2) * 4.0;
            // (the second on the right was torn out, and somebody has put a pipe there)
            let m = if x > 0.0 && i == 1 { S::COPPER_PIPE } else { bone };
            k.gut(&[(Vec3::new(x * 0.10, y, 0.02), 0.085), (Vec3::new(-x * 0.30 * long, y + 0.05, 0.36), 0.075), (Vec3::new(-x * 0.72 * long, y + 0.02 - 0.06 * (u - 0.5), 0.42), 0.058), (Vec3::new(-x * 1.05 * long, y - 0.10 * (u - 0.5), 0.20), 0.040), (Vec3::new(-x * 1.18 * long, y - 0.22 * (u - 0.5), -0.08), 0.012)], 6, m);
        });
    }
    // ---- the drums, each with a gear, a dog that falls into it, and stripes: so that one sees it turn
    for i in 0..4 {
        let (d, x) = (DRUM[i], X[i]);
        k.part(&format!("drum{i}"), d, |k| {
            k.tube([0.0, 0.0, -0.27], [0.0, 0.0, 0.27], DRUM_R, 12, S::IRON);
            for q in 0..3 { let z = -0.17 + 0.17 * q as f32; k.lathe([0.0, 0.0, z - 0.06], [0.0, 0.0, 1.0], &[[DRUM_R, 0.0], [DRUM_R + 0.055, 0.03], [DRUM_R + 0.055, 0.09], [DRUM_R, 0.12]], 12, S::STEEL); }
            for z in [-0.31f32, 0.31] { k.tube([0.0, 0.0, z - 0.03], [0.0, 0.0, z + 0.03], 0.50, 14, S::HAZARD).draw(F::Ends, |t, _| { let (w, h) = (t.w, t.h); for v in 0..h { for u in 0..w { let a = (v as f32 - h as f32 * 0.5).atan2(u as f32 - w as f32 * 0.5); let r = (v as f32 - h as f32 * 0.5).hypot(u as f32 - w as f32 * 0.5) / w as f32; if r > 0.16 && ((a / std::f32::consts::TAU * 8.0).rem_euclid(1.0) < 0.5) { t.put(u, v, [30, 28, 28, 255]); } } } }); }
            k.gear([0.0, 0.0, 0.40], [0.0, 0.0, 1.0], 0.47, 20, 0.065, 0.07, S::STEEL);
            k.tube([0.0, 0.0, -0.40], [0.0, 0.0, 0.48], 0.070, 8, S::STEEL);
        });
        k.cube([x * 2.78, d[1], 0.72], [0.40, 0.30, 0.10], S::BLACK_IRON);
        k.beam([d[0], d[1], 0.70], [x * 2.80, d[1], 0.70], 0.14, 0.10, S::BLACK_IRON);
        k.part(&format!("dog{i}"), [x * 2.76, d[1] + 0.52, 0.72], |k| { k.tube([0.0, 0.0, -0.05], [0.0, 0.0, 0.05], 0.045, 6, S::STEEL); k.gut(&[(Vec3::ZERO, 0.040), (Vec3::new(-x * 0.10, -0.03, 0.0), 0.034), (Vec3::new(-x * 0.20, -0.13, 0.0), 0.012)], 5, pale); });
        k.beam([x * 2.76, d[1] + 0.52, 0.62], [x * 2.92, d[1] + 0.44, 0.62], 0.07, 0.07, S::IRON);
    }
    // ---- a lamp as large as a cartwheel, behind where the chains cross
    let lit = if black { S::LAMP_RED } else { S::LAMP_AMBER };
    k.lathe([0.0, 2.70, 1.50], [0.0, 0.0, -1.0], &[[0.30, 0.0], [0.54, 0.05], [0.62, 0.14], [0.62, 0.20]], 14, S::BLACK_IRON);
    k.tube([0.0, 2.70, 1.33], [0.0, 2.70, 1.27], 0.50, 14, lit.lit(1.05));
    for i in 0..6 { let a = (i as f32 + 0.5) / 6.0 * std::f32::consts::TAU; k.beam([a.cos() * 0.10, 2.70 + a.sin() * 0.10, 1.235], [a.cos() * 0.60, 2.70 + a.sin() * 0.60, 1.255], 0.038, 0.038, pale); }
    k.tube([0.0, 2.70, 1.28], [0.0, 2.70, 1.20], 0.10, 8, pale);
    k.lamp([0.0, 2.70, 1.00], if black { [1.0, 0.16, 0.07] } else { [1.0, 0.58, 0.20] }, 5.4);
    k.both(|k| { k.beam([0.42, 3.14, 1.42], [0.62, 5.40, 0.62], 0.05, 0.05, S::IRON); });
    // ---- a pelvis on a ram: it takes them from behind, by the hips and under the arms
    k.taper([0.0, 0.0, 2.36], [1.30, 0.70], [0.0, 2.34, 2.36], [0.70, 0.50], post).panel(F::Sides, 0.08);
    let pelvis = k.part("pelvis", SEAT, |k| {
        k.spine(&[[0.0, -0.06, 0.30], [0.0, 0.26, 0.26], [0.0, 0.58, 0.24]], [0.0, 0.0, 1.0], 0.17, 0.12, pale);
        k.both(|k| { k.gut(&[(Vec3::new(0.03, -0.02, 0.29), 0.055), (Vec3::new(0.17, 0.07, 0.25), 0.070), (Vec3::new(0.25, 0.04, 0.10), 0.050), (Vec3::new(0.20, -0.02, -0.06), 0.028), (Vec3::new(0.12, -0.03, -0.14), 0.010)], 6, pale); });
        k.lathe([0.0, 0.02, 0.36], [0.0, 0.0, 1.0], &[[0.14, 0.0], [0.16, 0.04], [0.11, 0.12]], 8, S::IRON);
        k.socket("seat", [0.0; 3], [0.0, 1.0, 0.0]);
    });
    k.ram_between("pelvis.ram", 0, [0.0, 2.04, 2.36], pelvis, [0.0, 0.02, 0.40], 0.080, 1.48);
    k.on(pelvis, |k| for i in 0..4 {
        let x = X[i];
        k.part(&format!("grip{i}"), [x * 0.05, [0.17, 0.19, 0.33, 0.35][i], 0.24], |k| { k.tube([0.0, -0.035, 0.0], [0.0, 0.035, 0.0], 0.030, 6, S::STEEL); k.gut(&[(Vec3::ZERO, 0.022), (Vec3::new(x * 0.125, 0.0, -0.06), 0.023), (Vec3::new(x * 0.135, 0.005, -0.20), 0.020), (Vec3::new(x * 0.095, 0.01, -0.33), 0.016), (Vec3::new(x * 0.02, 0.015, -0.385), 0.007)], 5, S::STEEL); });
    });
    // ---- the four
    let link = if black { S::STEEL } else { S::IRON };
    for i in 0..4 {
        let c = k.part_r(&format!("choke{i}"), REST[i], [0.0, 0.0, if i < 2 { 0.0 } else { 180.0 }], |k| mouth(k, i, pale, S::LAMP_RED));
        let ((long, n), f) = (CHAIN[i], FROM[i]);
        let out = if i < 2 { [-X[i] * 0.4, -0.9, 0.0] } else { [0.0, 1.0, 0.0] };
        chain(k, &format!("chain{i}"), (0, f, out), (c, [0.0, 0.215, 0.075], [0.0, 1.0, 0.1]), long, n, 0.088, if i < 2 { [0.10, 0.85] } else { [0.75, 0.55] }, link);
    }
    // ---- four levers on an arc, worn to the brass
    let l = Vec3::new(-2.36, 0.0, -1.66);
    k.taper(l.into(), [0.74, 0.40], [l.x, 0.72, l.z], [0.62, 0.26], S::BLACK_IRON).panel(F::Front, 0.06);
    k.tube([l.x - 0.34, 0.78, l.z], [l.x + 0.34, 0.78, l.z], 0.050, 7, S::STEEL);
    for i in 0..5 { let x = l.x - 0.28 + 0.14 * i as f32; let arc: Vec<[f32; 2]> = (0..8).map(|q| { let a = (30.0 + 120.0 * q as f32 / 7.0f32).to_radians(); [a.cos() * 0.24, a.sin() * 0.24] }).chain([[-0.10, 0.02], [0.10, 0.02]]).collect(); k.turned([x, 0.78, l.z], [0.0, 90.0, 0.0], |k| { k.plate([x, 0.78, l.z], &arc, 0.020, S::IRON); }); }
    for i in 0..4 { k.part(&format!("lever{i}"), [l.x - 0.21 + 0.14 * i as f32, 0.78, l.z], |k| { k.beam([0.0, 0.0, 0.0], [0.0, 0.52, 0.0], 0.030, 0.045, S::STEEL); k.tube([0.0, 0.48, 0.0], [0.0, 0.62, 0.0], 0.030, 7, if black { S::ENAMEL_RED } else { S::BRASS }); }); }
    for i in 0..4 { k.pipe(&[[l.x - 0.21 + 0.14 * i as f32, 0.40, l.z + 0.16], [l.x - 0.30 + 0.08 * i as f32, 0.05, l.z + 0.24], [l.x - 0.30 + 0.08 * i as f32, 0.05, -1.28]], 0.016, 5, S::ROD); }
    // ---- a slate, with a tally on it, and somebody drawn with five strokes; and an arm that has the chalk
    k.cube([2.62, 1.74, -0.12], [0.90, 0.72, 0.05], S::HIDE.lit(0.7)).inlay(F::Front, 0.04, S::RUBBER.grain(0.6)).draw(F::Front, |t, d| {
        let c = [200, 198, 190, 255];
        for q in 0..17 { let (x, y) = (3 + q % 9 + (q % 9) / 5, 3 + (q / 9) * 6); for v in 0..4 { t.put(x, y + v, c); } if q % 5 == 4 { for v in 0..5 { t.put(x - 4 + v, y + 3 - v / 2, c); } } }
        // (somebody, as children draw them)
        let (x, y) = (t.w - 8, 10);
        for (u, v) in [(0, -4), (-1, -3), (1, -3), (0, -2), (0, -1), (0, 0), (0, 1), (0, 2), (0, 3), (-1, 0), (-2, -1), (-3, -2), (1, 0), (2, -1), (3, -2), (-1, 4), (-2, 5), (-2, 6), (1, 4), (2, 5), (2, 6)] { t.put(x + u, y + v, c); }
        let _ = d;
    });
    k.beam([2.62, 1.74, -0.08], [2.90, 1.74, 0.10], 0.10, 0.10, S::IRON);
    for (n, m) in [("bet0", S::SHELL.lit(1.1)), ("bet1", S::WARNING)] { k.part(n, [2.42, 1.62, -0.155], |k| { for a in [45.0f32, -45.0] { k.cube_r([0.0; 3], [0.10, 0.022, 0.008], [0.0, 0.0, a], m); } }); }
    k.part("stroke", [2.60, 1.86, -0.152], |k| { k.cube([0.0, 0.0, 0.0], [0.020, 0.12, 0.006], S::SHELL.lit(1.1)); });
    k.bare = true;
    let a = k.arm("chalk", [2.94, 2.12, -0.02], [-90.0, 0.0, 0.0], Size { upper: 0.56, fore: 0.52, heft: 0.065 }, Look::Insect, Tool::Bare(0.12));
    let tool = k.arms[a].tool;
    k.on(tool, |k| { k.tube([0.0, -0.10, 0.0], [0.0, -0.155, 0.0], 0.014, 5, S::SHELL.lit(1.1)); });
    k.at_home(a, [0.16, 0.42, 0.52], [0.1, 0.4, 0.9]);
    // ---- the only careful thing in it, and nobody has time for it
    let a = k.arm("key", [1.02, 5.36, 0.66], [180.0, 0.0, 0.0], Size { upper: 1.62, fore: 1.56, heft: 0.13 }, Look::Insect, Tool::Key(0.28));
    k.at_home(a, [0.10, 1.62, 0.12], [0.2, 1.0, 0.1]);
    k.bare = false;
    k.strand("key.feed", (0, [1.30, 5.36, 0.80], [0.3, -1.0, 0.2]), (k.arms[a].fore, [0.0, 0.50, 0.08], [0.2, 0.3, 0.9]), 2.4, 10, 0.028, 5, true, [0.6, 0.9, 0.006], S::HOSE);
    // ---- where nobody walks
    k.block([0.0, 0.0, 0.20], [6.6, 0.60, 3.0]);
    k.both(|k| k.block([3.02, 0.0, 0.42], [0.64, 2.2, 0.92]));
    k.block([l.x, 0.0, l.z], [0.76, 1.1, 0.42]);
    k.socket("out.1", [0.0, 0.10, PLANE], [0.0, -1.0, 0.0]);
    dock::build(k, s);
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// Where one of the four is by itself, how it stands, how far its jaws are open, degrees. It sways, looks at one thing after another, yawns, snaps at its neighbour; and when
/// somebody comes near all four know it, and one goes and tries whether a wrist would fit.
fn lives(n: &Now, i: usize) -> (Vec3, Quat, f32) {
    let seed = crate::dice::mix(n.seed as u64 * 4 + i as u64);
    let c = n.run + i as f32 * 7.3 + (n.seed % 31) as f32;
    let up = i < 2;
    let soft = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    let wander = |r: f32, q: u64| stir(c * r, seed ^ q);
    let mut at = Vec3::from(REST[i]) + Vec3::new(wander(0.24, 1) * 0.16, wander(0.31, 2) * 0.15, wander(0.19, 3) * 0.17);
    // ---- what it looks at: a new thing every few seconds, and the head is there at once
    const LOOK: f32 = 4.7;
    let looks = |q: f32| {
        let h = crate::dice::mix(seed ^ (q as i64 as u64) << 9);
        let o = Vec3::new(crate::dice::stir(q * 1.7, seed) * 0.6, crate::dice::stir(q * 1.3, seed ^ 5) * 0.3, 0.0);
        match h % 6 { 0 => Vec3::from(REST[i ^ 1]), 1 => Vec3::from(REST[i ^ 2]), 2 => Vec3::new(2.6, 3.4, -2.9), 3 => Vec3::new(0.0, 0.3, 0.3), 4 => Vec3::new(-2.36, 1.3, -1.7), _ => Vec3::new(0.0, 1.5, -4.0) + o }
    };
    let (q, u) = ((c / LOOK).floor(), (c / LOOK).fract() * LOOK);
    let (a, b) = (looks(q - 1.0), looks(q));
    let mut to = a.lerp(b, soft(u / 0.32));
    let h = crate::dice::mix(seed ^ 0x77 ^ (q as i64 as u64) << 5) % 10;
    let mut jaws = 5.0 + 4.0 * (c * 1.9).sin();
    if h < 2 { jaws += 46.0 * soft((u - 1.5) / 0.9) * (1.0 - soft((u - 2.9) / 0.35)); }
    // (two of them cannot stand each other)
    if h == 5 { let k = soft((u - 0.8) / 0.12) * (1.0 - soft((u - 1.05) / 0.6)); let d = Vec3::from(REST[i ^ 2]) - at; at += d.normalize_or(Vec3::Y) * 0.42 * k; jaws += 50.0 * soft((u - 0.45) / 0.3) * (1.0 - soft((u - 0.92) / 0.05)); to = Vec3::from(REST[i ^ 2]); }
    // ---- somebody is there
    let near = n.clocks.near.max(n.clocks.stare);
    let k = since(if near >= 0.0 { near - 0.10 * i as f32 } else { near }, 0.42, 1.3).max(0.0);
    if k > 0.0 {
        let you = n.eyes.unwrap_or(Vec3::new(0.3, 1.62, -4.4));
        let x = X[i];
        let mut there = Vec3::new(x * if up { 1.02 } else { 0.52 }, if up { 1.98 } else { 1.22 }, if up { -1.12 } else { -1.30 }) + Vec3::new(wander(0.6, 1), wander(0.7, 2), wander(0.5, 3)) * 0.07;
        let (mut look, mut wide) = (you, 26.0 + 8.0 * (c * 2.3).sin());
        // the lower one on their side goes out to them: is it the size of theirs?
        let t = near.max(0.0);
        let round = (t / 9.0).floor();
        let one = if (you.x >= 0.0) == (round as i64 % 2 == 0) { 3 } else { 2 };
        if i == one {
            let u = t - round * 9.0;
            let go = soft((u - 0.35) / 0.55) * (1.0 - soft((u - 5.2) / 1.2));
            let wrist = (you + Vec3::new(x * 0.24, -0.76, 0.40)).clamp(Vec3::new(-1.4, 0.75, -2.30), Vec3::new(1.4, 1.5, -1.2));
            there = there.lerp(wrist, go);
            look = you + Vec3::new(x * 0.26, -0.82, 0.0);
            // wide; then as wide as a wrist; a little less; and then it looks up
            wide = 12.0 + 50.0 * soft((u - 0.7) / 0.3) - 40.0 * soft((u - 1.7) / 0.25) - 8.0 * soft((u - 2.5) / 0.12) + 44.0 * soft((u - 3.6) / 0.2) - 30.0 * soft((u - 4.4) / 0.2);
            look = look.lerp(you, soft((u - 3.7) / 0.25));
        }
        at = at.lerp(there, k);
        to = to.lerp(look, soft(k * 1.6));
        jaws += (wide - jaws) * k;
    }
    let f = Vec3::from(FROM[i]);
    (at, head(to - at, f - at), jaws)
}

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    idle::knows(rig, p, n, [[-1.4, 0.75, -2.3], [1.4, 2.1, -1.2]]);
    idle::acts(rig, spec, p, n, "pull", 22.0, &|s, i| act(s, rig, i));
    for i in 0..4 {
        let (at, q, jaws) = lives(n, i);
        let r = (Spot::At(at), q);
        p.rides.push((rig.bone(&format!("choke{i}")), Rests { from: r, to: r, mix: 1.0, arc: Vec3::ZERO, grow: 1.0 }));
        for (j, x) in [("l", 1.0f32), ("r", -1.0)] { p.turn(rig.bone(&format!("jaw{i}.{j}")), Vec3::Y, x * jaws.max(0.0)); }
        // (there is always a little more out than it needs)
        let neck = at + q * Vec3::new(0.0, 0.215, 0.075);
        let c = &mut p.cords[rig.cord(&format!("chain{i}"))];
        c.long = Some(neck.distance(Vec3::from(FROM[i])) + if i < 2 { 0.10 } else { 0.05 });
        // from time to time a link is counted
        let u = (n.run * 0.13 + i as f32 * 0.31).rem_euclid(1.0);
        if u > 0.90 { c.wave = [(u - 0.90) * 10.0, 0.05]; }
        p.turn(rig.bone(&format!("drum{i}")), Vec3::Z, X[i] * (neck.distance(Vec3::from(FROM[i])) / DRUM_R).to_degrees());
    }
    // its chest gives a little, all the time
    let b = (n.run * 0.8).sin() * 0.5 + 0.5;
    for (q, x) in [("chest.l", -1.0f32), ("chest.r", 1.0)] { p.turn(rig.bone(q), Vec3::Y, x * (1.6 - 3.4 * b) * n.rate.max(0.2)); }
    for q in ["bet0", "bet1", "stroke"] { p.grow[rig.bone(q) as usize] = Vec3::splat(GONE); }
    p.lamp[0] *= 0.90 + 0.10 * stir(n.clock * 7.0, s ^ 4);
    dock::habit(rig, p, n);
}

/// A pastime of the arm that has the chalk, and of the one that nobody has time for.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let (mut c, mut q) = (s.hand(rig.arm("chalk")), s.hand(rig.arm("key")));
    let on = |x: f32, y: f32| Spot::at([x, y, -0.158]);
    match (i + s.dice.below(2) as u64 * 2) % 4 {
        0 => {
            // the strokes are gone over, one after another; it has nothing to add
            c.t = 1.0;
            s.point(&c, Way::dir([-0.15, 0.1, 1.0]), 0.6);
            for n in 0..9 { let x = 2.97 - 0.031 * (n + n / 5) as f32 * 1.0; s.to(&mut c, on(x, 1.985), if n == 0 { 1.2 } else { 0.18 }, Ease::Soft); s.to(&mut c, on(x - 0.004, 1.88), 0.24, Ease::Soft); s.wait(&mut c, 0.12); if n % 5 == 4 { s.wait(&mut c, 0.7); } }
            s.wait(&mut c, 0.8);
            s.home(&mut c, 1.2);
        }
        1 => {
            // it draws somebody's hat on, and thinks, and rubs it out again
            c.t = 1.2;
            s.point(&c, Way::dir([-0.1, 0.1, 1.0]), 0.6);
            for r in 0..2 {
                for (n, (x, y)) in [(2.46f32, 1.92f32), (2.34, 1.92), (2.37, 1.98), (2.43, 1.98), (2.46, 1.92)].into_iter().enumerate() { s.to(&mut c, on(x, y), if n == 0 { 1.0 } else { 0.30 }, Ease::Soft); }
                s.to(&mut c, Spot::at([2.40, 1.80, -0.42]), 0.5, Ease::Out);
                s.wait(&mut c, 0.9 + r as f32 * 0.6);
            }
            for n in 0..4 { s.to(&mut c, on(2.47, 1.95 - 0.02 * n as f32), 0.22, Ease::Soft); s.to(&mut c, on(2.33, 1.95 - 0.02 * n as f32), 0.22, Ease::Soft); }
            s.home(&mut c, 1.2);
        }
        2 => {
            // the key is let down, turns a bolt that is not there, and is drawn up again
            q.t = 1.0;
            s.point(&q, Way::dir([-0.4, -0.7, -0.6]), 1.0);
            s.to(&mut q, Spot::at([0.42, 2.62, 0.16]), 2.6, Ease::Soft);
            let b = rig.bone("key.turns");
            for n in 0..4 { let a = n as f32 * 1.571; s.to(&mut q, Spot::at([0.42 + a.cos() * 0.05, 2.62 + a.sin() * 0.05, 0.16]), 0.5, Ease::Soft); s.spin(b, Vec3::Y, q.t, 0.15, -6.0); s.spin(b, Vec3::Y, q.t + 0.5, 0.15, 0.0); s.wait(&mut q, 0.9); }
            s.wait(&mut q, 0.8);
            s.home(&mut q, 2.8);
        }
        _ => {
            // a drum has crept: the chalk knocks on the slate until it stops
            let i = s.dice.below(4);
            let d = rig.bone(&format!("drum{i}"));
            for n in 0..5 { s.go(d, Dof::RZ, 2.0 + 0.7 * n as f32, 0.12, X[i] * 18.0 * (n + 1) as f32, Ease::Hit); s.sound(2.0 + 0.7 * n as f32, "arm.mill.pawl", Spot::On(d, Vec3::ZERO), 0.4, 0.8); }
            c.t = 4.2;
            s.point(&c, Way::dir([-0.1, 0.1, 1.0]), 0.4);
            s.to(&mut c, on(2.70, 1.60), 0.8, Ease::Snap);
            for _ in 0..3 { s.to(&mut c, Spot::at([2.70, 1.60, -0.24]), 0.16, Ease::Soft); s.to(&mut c, on(2.70, 1.60), 0.07, Ease::Hit); s.sound(c.t, "arm.mill.tap", on(2.70, 1.60), 0.4, 1.4); }
            s.go(d, Dof::RZ, c.t + 0.6, 1.6, 0.0, Ease::Oil);
            s.wait(&mut c, 0.8);
            s.home(&mut c, 1.2);
        }
    }
}

pub const LINES: &[Line] = {
    use crate::score::Voice::*;
    use Temper::*;
    const fn line(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line { Line { who, about, temper, text } }
    &[
        line(Staff, "next", Exact, "Next. Arms up, that's it. You needn't do anything else."),
        line(Staff, "next", Fond, "Look who's here. Don't mind them, they only want to know you."),
        line(Staff, "next", Sour, "Next. Mind the hole."),
        line(Staff, "next", Soft, "Hello. It's very quick. I always think that's something."),
        line(Staff, "next", Keen, "Here's another! That's nineteen before the bell!"),
        line(Staff, "all four", Exact, "All four."),
        line(Staff, "all four", Fond, "And now everybody together."),
        line(Staff, "all four", Sour, "Go on, then."),
        line(Staff, "all four", Soft, "Shut your eyes. I do."),
        line(Staff, "all four", Keen, "All of them! All of them at once!"),
        line(Staff, "slipped", Exact, "Slipped. That one is wearing."),
        line(Staff, "slipped", Fond, "Oh, you're quick! Did you see that? That's a quick one."),
        line(Staff, "slipped", Sour, "There goes the lamp."),
        line(Staff, "slipped", Soft, "It's come off. Do we have to put it on again?"),
        line(Staff, "slipped", Keen, "Get it! Get it! Get it!"),
        line(Staff, "guess", Exact, "And which is next? You may say."),
        line(Staff, "guess", Fond, "Now you, at the gate: which one? No, guess."),
        line(Staff, "guess", Sour, "Guess. Or don't."),
        line(Staff, "guess", Soft, "You don't have to look at which one it is."),
        line(Staff, "guess", Keen, "Left or right? Quick!"),
        line(Staff, "leave it", Exact, "Leave it on. We have forty seconds."),
        line(Staff, "leave it", Fond, "I'll be back. Don't go anywhere."),
        line(Staff, "leave it", Sour, "Leave it. I've not had my tea."),
        line(Staff, "leave it", Soft, "I have to go and ask something. I'm sorry. I'll hurry."),
        line(Staff, "leave it", Keen, "It'll hold! I'm only going to look at something!"),
        line(Staff, "next is here", Exact, "That is the bell. Where were we."),
        line(Staff, "next is here", Fond, "There. Did you miss me?"),
        line(Staff, "next is here", Sour, "Yes, yes. I can hear it."),
        line(Staff, "next is here", Soft, "Oh. You're still here."),
        line(Staff, "bet a", Exact, "Left knee. It is nearly always the left knee."),
        line(Staff, "bet a", Fond, "I like the look of that shoulder."),
        line(Staff, "bet a", Sour, "That one. Same as always."),
        line(Staff, "bet a", Keen, "That one! That one, that one!"),
        line(Staff, "bet a", Soft, "Do I have to? That one, then."),
        line(Staff, "bet b", Exact, "Then I take the other."),
        line(Staff, "bet b", Fond, "No, no. No. Yes: this one."),
        line(Staff, "bet b", Sour, "You always take that one. Here."),
        line(Staff, "bet b", Keen, "I had that one! All right. This."),
        line(Staff, "won a", Exact, "Mine. That is four this week."),
        line(Staff, "won a", Sour, "Pay up."),
        line(Staff, "won a", Fond, "I told you I liked it."),
        line(Staff, "won b", Exact, "Mine, I believe."),
        line(Staff, "won b", Sour, "And you'd have had that one."),
        line(Staff, "won b", Keen, "Ha! Ha, look at that!"),
        line(Staff, "won nobody", Exact, "Neither. It goes in the tin."),
        line(Staff, "won nobody", Sour, "Well, that's nobody's."),
        line(Staff, "won nobody", Fond, "Full of surprises, this one."),
        line(Staff, "bolts", Exact, "This one is to be undone first. Nobody has time for it, but it says so."),
        line(Staff, "bolts", Fond, "Haven't had that one down in weeks. It still turns!"),
        line(Staff, "bolts", Sour, "Bolts. As if we'd nothing else to do."),
        line(Staff, "bolts", Soft, "It's better like this. It says so on the plate. I'm glad."),
        line(Staff, "nothing there", Exact, "Nothing to take hold of. Sign it and send it on."),
        line(Staff, "nothing there", Fond, "Leave that be, there's nothing there. Down. Down, I said."),
        line(Staff, "nothing there", Sour, "What do they hang me that for?"),
        line(Staff, "nothing there", Soft, "They won't hurt you. There's nothing left for them."),
        line(Victim, "chains", Any, "What are those for? What are those at the ends?"),
        line(Victim, "chains", Pleads, "Please don't let those hooks get hold of me. Please keep them off."),
        line(Victim, "chains", Bargains, "I can take my own arm off. I know how. Let me do it."),
        line(Victim, "chains", Fights, "Call them off. Call them off or I'll have one of them."),
        line(Victim, "chains", Talks, "Do they have names? I should think they'd have names."),
        line(Victim, "chains", Warns, "They've got eyes. {next}, they've got eyes."),
        line(Victim, "chains", Proud, "I've been handled by better than that."),
        line(Victim, "chains", Numb, "They look pleased."),
        line(Victim, "quiet", Any, "Why has it gone quiet?"),
        line(Victim, "quiet", Pleads, "Don't. Don't. Please don't anybody move."),
        line(Victim, "quiet", Bargains, "If you stop now, that's as good as not having done it."),
        line(Victim, "quiet", Fights, "Well? Well?"),
        line(Victim, "quiet", Talks, "You could hear a pin drop. If I had one."),
        line(Victim, "quiet", Warns, "It's when they stop. Listen for when they stop."),
        line(Victim, "quiet", Proud, "I am quite comfortable."),
        line(Victim, "quiet", Numb, "That's better. I didn't like the rattling."),
        line(Victim, "taut", Any, "Is somebody there? It's only that I can't turn round."),
        line(Victim, "taut", Pleads, "Could you put it back one? Only one tooth. Only one."),
        line(Victim, "taut", Bargains, "You with the hands. There's a lever. The small one. I'd owe you."),
        line(Victim, "taut", Fights, "I can hold this. I can hold this all day."),
        line(Victim, "taut", Talks, "They've gone for their tea. I don't suppose you'd know how long tea is?"),
        line(Victim, "taut", Warns, "Don't touch anything. If you touch anything it's the wrong one."),
        line(Victim, "taut", Proud, "I shall wait."),
        line(Victim, "taut", Numb, "I'm longer than I was."),
        line(Victim, "bet", Any, "What does the yellow one mean?"),
        line(Victim, "bet", Pleads, "Not that one. I write with that one."),
        line(Victim, "bet", Bargains, "I'll tell you which. I know my own joints. What's it worth?"),
        line(Victim, "bet", Fights, "I hope you both lose."),
        line(Victim, "bet", Talks, "What are the odds? No, I should like to know. What are the odds?"),
        line(Victim, "bet", Warns, "They're playing. {next}, they're only playing."),
        line(Victim, "bet", Proud, "I've never come first at anything."),
        line(Victim, "bet", Numb, "It'll be the left. It was always the left."),
        line(Victim, "arm", Any, "That's my hand up there. It's still got hold of nothing."),
        line(Victim, "arm", Pleads, "I felt that. You said I wouldn't feel that."),
        line(Victim, "arm", Bargains, "That's one. You've had one. That's enough for a day."),
        line(Victim, "arm", Fights, "Next time I'll have you by the neck with it!"),
        line(Victim, "arm", Talks, "So that's what it looks like from here."),
        line(Victim, "arm", Warns, "Don't pull against it. It likes that."),
        line(Victim, "arm", Proud, "It was coming loose anyway."),
        line(Victim, "arm", Numb, "Oh. It waved."),
        line(Victim, "leg", Any, "I'm standing. I can feel that I'm standing."),
        line(Victim, "leg", Pleads, "I was going to walk home. I was going to walk."),
        line(Victim, "leg", Bargains, "Keep the shoes. The shoes are good."),
        line(Victim, "leg", Fights, "Come closer and I'll kick you with the other!"),
        line(Victim, "leg", Talks, "Nine years I've been meaning to have that knee seen to."),
        line(Victim, "leg", Warns, "It's quicker if you let it hang."),
        line(Victim, "leg", Proud, "I don't believe I shall be needing that."),
        line(Victim, "leg", Numb, "There it goes. It was always the first out of the door."),
        line(Victim, "last", Any, "All right. All right. That's all there is."),
        line(Victim, "last", Pleads, "Where are they going? Where does that go?"),
        line(Victim, "last", Bargains, "Now you've got everything. Now you can let me go."),
        line(Victim, "last", Fights, "Is that all you can do?"),
        line(Victim, "last", Talks, "Well, I shan't be clapping."),
        line(Victim, "last", Warns, "One, two, three, four. That's how long it is."),
        line(Victim, "last", Proud, "Sixty an hour. I've seen it done faster."),
        line(Victim, "last", Numb, "I'm lighter. Isn't that funny."),
        line(Victim, "free hand", Any, "I've got it! I've got a hand!"),
        line(Victim, "free hand", Pleads, "You! Take hold! Take hold of it!"),
        line(Victim, "free hand", Bargains, "Pull! I'll do anything you like, only pull!"),
        line(Victim, "free hand", Fights, "Now then. Now then!"),
        line(Victim, "free hand", Talks, "Excuse me. Excuse me, it's come undone."),
        line(Victim, "free hand", Warns, "They can slip! {next}, they can slip!"),
        line(Victim, "free hand", Proud, "I should like the other one back as well, please."),
        line(Victim, "free hand", Numb, "It's come off. It'll come back."),
        line(Victim, "what is left", Any, "Is that it? Do I go on?"),
        line(Victim, "what is left", Pleads, "Don't put me through there. I'm still in here."),
        line(Victim, "what is left", Bargains, "I'm half the weight. I should be half the trouble."),
        line(Victim, "what is left", Fights, "I'll remember you. I've nothing else to do."),
        line(Victim, "what is left", Talks, "I used to be good at stairs."),
        line(Victim, "what is left", Warns, "Hold on to the thought of it, {next}. It's the thought that hurts."),
        line(Victim, "what is left", Proud, "You may take me through now."),
        line(Victim, "what is left", Numb, "You could put me on a shelf."),
    ]
};

// ------------------------------------------------------------------------------------------------ what it does with them

/// How such a head sits on a limb: its neck goes off where the limb ends.
fn on_a_limb() -> Quat {
    Quat::from_rotation_z(std::f32::consts::PI)
}
struct Gate<'a> {
    rig: &'a Rig,
    j: &'a Job,
    d: dock::Dock,
    m: Hands,
    chalk: Hand,
    key: Hand,
    /// how tall they are against somebody of 1.65 m, and how they hang in the gate when it is taut
    k: f32,
    body: Body,
    has: u8,
    awake: bool,
    you: Spot,
    choke: [Id; 4],
    jaw: [[Id; 2]; 4],
    drum: [Id; 4],
    dog: [Id; 4],
    chain: [usize; 4],
    lever: [Id; 4],
    /// how much of each chain is out, and how far its drum has turned
    out: [f32; 4],
    turned: [f32; 4],
}
const FACE: Spot = Spot::Limb(J::Face, Vec3::ZERO);

impl<'a> Gate<'a> {
    fn new(s: &mut Score, rig: &'a Rig, j: &'a Job) -> Gate<'a> {
        let k = j.tall / 1.65;
        let pins = (0..4).map(|i| (ENDS[i].0, Vec3::from(FROM[i]), 1.0)).collect();
        let body = Figure::new(j.tall).pose(&Held { seat: Affine3A::from_translation(SEAT.into()), pins, fight: 0.06, ..Default::default() }, 0.0);
        let b = |n: &str, i: usize| rig.bone(&format!("{n}{i}"));
        let q = |n: &str| [0, 1, 2, 3].map(|i| b(n, i));
        let worn = s.dice.range(0.1, 0.6);
        Gate {
            rig, j, d: dock::Dock::of(rig), m: Hands::new(j.cruel, worn, 1.2 - 0.3 * j.cruel), chalk: s.hand(rig.arm("chalk")), key: s.hand(rig.arm("key")), k, body, has: j.has, awake: j.awake && j.has & Part::Head.bit() != 0, you: Spot::On(rig.bone("you"), Vec3::ZERO),
            choke: q("choke"), jaw: [0, 1, 2, 3].map(|i| [rig.bone(&format!("jaw{i}.l")), rig.bone(&format!("jaw{i}.r"))]), drum: q("drum"), dog: q("dog"), chain: [0, 1, 2, 3].map(|i| rig.cord(&format!("chain{i}"))), lever: q("lever"), out: [1.8, 1.8, 0.7, 0.7], turned: [0.0; 4],
        }
    }
    fn there(&self) -> Vec<usize> { (0..4).filter(|i| self.has & ENDS[*i].2.bit() != 0).collect() }
    fn jaws(&self, s: &mut Score, i: usize, t: f32, long: f32, deg: f32, e: Ease) { s.go(self.jaw[i][0], Dof::RY, t, long, deg, e); s.go(self.jaw[i][1], Dof::RY, t, long, -deg, e); }
    /// So much of a chain is out from then on; or it is tight (`tight`: `metres` is what is out then).
    #[allow(clippy::too_many_arguments)]
    fn winds(&mut self, s: &mut Score, i: usize, t: f32, long: f32, metres: f32, tight: bool, e: Ease) {
        s.pays(self.rig, self.chain[i], t, long, if tight { 0.0 } else { metres }, e);
        self.turned[i] += X[i] * ((metres - self.out[i]) / DRUM_R).to_degrees();
        self.out[i] = metres;
        s.go(self.drum[i], Dof::RZ, t, long, self.turned[i], e);
        s.hum(t, long, "arm.on.mill.winch", Spot::On(self.drum[i], Vec3::ZERO), 0.35, 0.9 + 0.08 * i as f32);
    }
    /// A head goes somewhere and looks at something.
    #[allow(clippy::too_many_arguments)]
    fn turns_to(&self, s: &mut Score, i: usize, t: f32, long: f32, at: Vec3, to: Vec3, e: Ease) -> f32 { s.rides(self.rig, self.choke[i], t, long, Spot::At(at), head(to - at, Vec3::from(FROM[i]) - at), e, [0.0; 3]) }

    /// They come along the rail, and four heads go with them. Says when they are down.
    fn arrives(&mut self, s: &mut Score) -> f32 {
        let t = self.d.comes(s, self.rig, self.j);
        // (first come, first seen)
        let way = [Vec3::new(2.6, 3.7, -2.9), Vec3::new(2.5, 3.7, -1.8), Vec3::new(1.4, 3.7, -0.8), Vec3::new(0.0, 3.6, -0.75), Vec3::new(0.0, 2.6, -0.75)];
        for i in 0..4 {
            for b in self.jaw[i] { s.mine(b); }
            let late = s.dice.range(0.0, 0.5);
            for (n, w) in way.into_iter().enumerate() {
                let u = 0.2 + late + t * n as f32 / 4.4;
                let at = Vec3::from(REST[i]) + Vec3::new(-X[i] * 0.05 * n as f32, 0.05 * n as f32, -0.05 * n as f32) + Vec3::new(s.dice.range(-0.10, 0.10), s.dice.range(-0.08, 0.12), s.dice.range(-0.1, 0.1));
                self.turns_to(s, i, u, 0.55, at, w, *s.dice.clone().pick(&[Ease::Snap, Ease::Stalk, Ease::Soft]));
            }
            let u = t - 1.4 + 0.3 * i as f32 + late;
            self.jaws(s, i, u, 0.3, 36.0, Ease::Snap);
            self.jaws(s, i, u + 0.5, 0.2, 10.0, Ease::Soft);
            s.pays(self.rig, self.chain[i], 0.0, 0.5, CHAIN[i].0 * 0.52, Ease::Soft);
            self.out[i] = CHAIN[i].0 * 0.52;
        }
        s.sees(0, 0.0, Some(Spot::On(self.choke[s.dice.clone().below(2) + 1], Vec3::ZERO)));
        if self.awake { s.say(t - 0.8, Voice::Victim, "chains"); }
        s.say(t + 0.4, Voice::Staff, "next");
        self.d.lowers(s, t + 0.2, 1.7, DOWN)
    }
    /// One of them goes for a wrist or an ankle: it comes up from behind, is still for a moment, and is there. Says when it has it.
    fn strikes(&mut self, s: &mut Score, i: usize, t: f32) -> f32 {
        let (m, rig) = (self.m, self.rig);
        let (c, (w, _, p), x) = (self.choke[i], ENDS[i], X[i]);
        let q = on_a_limb();
        let back = Vec3::new(x * 0.06, 0.02, 0.38);
        self.winds(s, i, t, 0.6, CHAIN[i].0 * if i < 2 { 0.70 } else { 0.74 }, false, Ease::Soft);
        self.jaws(s, i, t + 0.25, 0.3, WIDE, Ease::Soft);
        let arc = [x * s.dice.range(0.1, 0.35), s.dice.range(-0.1, 0.25), 0.15];
        let t1 = s.rides(rig, c, t, m.secsish(0.62), Spot::Limb(w, back), q, *s.dice.clone().pick(&[Ease::Stalk, Ease::Soft]), arc);
        // the cuff opens, with a clack; and for a moment that hand is their own
        self.d.lets_go(s, w, t1);
        let was = Spot::On(match i { 0 => self.d.cuffs[0], 1 => self.d.cuffs[1], 2 => self.d.loops[0], _ => self.d.loops[1] }, Vec3::ZERO);
        s.pin(0, w, t1, 0.12, was, 0.0, Ease::Out);
        let mut t = t1 + 0.12 + s.dice.range(0.0, 0.25);
        let misses = if s.dice.chance(0.12 + 0.5 * self.j.fight) { s.dice.int(1, 2) } else { 0 };
        let seat = rig.at("seat");
        for _ in 0..misses {
            // away with it! And jaws shut on nothing
            let away = if p.arm() { [x * s.dice.range(0.05, 0.35), s.dice.range(0.15, 0.62), -0.34] } else { [x * s.dice.range(0.05, 0.4), -0.45, -0.38] };
            s.pin(0, w, t - 0.05, 0.16, seat.off(away.map(|v| v * self.k)), 0.9, Ease::Snap);
            let o = Vec3::new(s.dice.sign() * 0.15, s.dice.range(-0.10, 0.08), -0.05);
            let t2 = s.rides(rig, c, t, 0.11, Spot::Limb(w, o), q, Ease::Hit, [0.0; 3]);
            self.jaws(s, i, t2 - 0.03, 0.05, 0.0, Ease::Hit);
            s.sound(t2, "arm.mill.snap", Spot::On(c, Vec3::ZERO), 0.7, 1.1);
            s.whips(self.chain[i], t2, 0.45, 0.22, true);
            let far = s.dice.range(0.9, 1.25);
            let t3 = s.rides(rig, c, t2 + 0.12, 0.34, Spot::Limb(w, back * far), q, Ease::Out, [0.0; 3]);
            self.jaws(s, i, t2 + 0.2, 0.22, WIDE, Ease::Snap);
            t = t3 + s.dice.range(0.10, 0.5);
        }
        let t2 = s.rides(rig, c, t, 0.10, Spot::Limb(w, Vec3::ZERO), q, Ease::Hit, [0.0; 3]);
        self.jaws(s, i, t2 - 0.02, 0.06, 0.0, Ease::Hit);
        s.sound(t2, "arm.mill.clamp", Spot::On(c, Vec3::ZERO), 0.7, 1.15);
        s.sound(t2 + 0.05, "arm.mill.chain", Spot::On(c, Vec3::ZERO), 0.5, 1.0);
        s.whips(self.chain[i], t2, 0.55, 0.30, true);
        s.cue(t2, What::Hurt(0.20));
        s.cue(t2, What::Jolt(0.03));
        // (it does not pull yet; it only does not let go)
        let to = if p.arm() { [x * 0.47, 0.60, 0.0] } else { [x * 0.24, -0.64, 0.02] };
        s.pin(0, w, t2, 0.2, seat.off(to.map(|v| v * self.k)), 0.88, Ease::Snap);
        if self.awake { s.sees(0, t2 + 0.05, Some(Spot::On(c, Vec3::ZERO))); }
        t2 + 0.2
    }
    /// The pelvis has them by the hips, the four have them by what each of them has hold of; the frame goes; and they are drawn back into the gate. The chains rattle, and then all of them stop
    /// rattling, in the same moment. Says when.
    fn has_them(&mut self, s: &mut Score, t: f32) -> f32 {
        let (rig, m, k) = (self.rig, self.m, self.k);
        let pelvis = rig.bone("pelvis");
        let t1 = (t - 1.4).max(0.0);
        let low = -(k - 1.0) * 0.26;
        s.go(pelvis, Dof::Z, t1, 1.6, -BACK, *s.dice.clone().pick(&[Ease::Stalk, Ease::Oil]));
        s.go(pelvis, Dof::Y, t1, 1.0, low, Ease::Soft);
        s.hum(t1, 1.6, "arm.on.mill.ram", Spot::On(pelvis, Vec3::ZERO), 0.5, 0.9);
        let grips: Vec<(Id, Dof, f32)> = (0..4).map(|i| (rig.bone(&format!("grip{i}")), Dof::RY, 0.0)).collect();
        for (i, g) in grips.iter().enumerate() { s.go(g.0, Dof::RY, t1 + 0.1 * i as f32, 0.4, -X[i] * 74.0, Ease::Snap); }
        let t = s.seat(0, t + 0.2, 0.35, rig.at("seat"), Quat::IDENTITY, Ease::Hit);
        s.sound(t, "arm.mill.collar", Spot::On(pelvis, Vec3::ZERO), 0.7, 0.8);
        let shut = s.closes_like_ribs(&grips, t - 0.1, m.secsish(0.20));
        // ---- one after another, or two at a time, as they please
        let mut order = self.there();
        s.dice.shuffle(&mut order);
        let mut end = shut;
        let from = t - 0.1;
        let mut next = from;
        for i in &order {
            end = f32::max(end, self.strikes(s, *i, next));
            next += if s.dice.chance(0.35) { 0.12 } else { s.dice.range(0.45, 1.1) };
        }
        // whoever has nothing to take hold of looks on, from quite near
        for i in 0..4 { if !order.contains(&i) { let at = Vec3::from(SEAT) + Vec3::new(X[i] * 0.72, if i < 2 { 0.85 } else { -0.35 }, -0.45); self.turns_to(s, i, from + 0.4, 0.9, at, self.body.pos(J::Face), Ease::Stalk); self.jaws(s, i, from + 1.0, 0.3, 30.0, Ease::Soft); self.winds(s, i, from, 1.0, CHAIN[i].0 * 0.62, false, Ease::Soft); } }
        for w in ENDS { if self.has & w.2.bit() == 0 { continue; } }
        // ---- the frame goes, and there is nothing any more but the gate
        let up = self.d.lowers(s, end + 0.1, 1.3, 0.0);
        s.go(self.d.frame, Dof::X, up - 0.1, 0.9, -1.72, Ease::Soft);
        let back = m.secsish(s.dice.range(1.3, 1.9));
        let e = *s.dice.pick(&[Ease::Oil, Ease::Notch(4), Ease::Soft]);
        s.go(pelvis, Dof::Z, end + 0.25, back, 0.0, e);
        s.go(pelvis, Dof::Y, end + 0.25, back, 0.0, Ease::Oil);
        s.hum(end + 0.25, back, "arm.on.mill.ram", Spot::On(pelvis, Vec3::ZERO), 0.5, 0.8);
        if self.awake { s.sees(0, end + 0.6, Some(self.you)); }
        let quiet = end + 0.25 + back + m.secsish(s.dice.range(1.0, 1.5));
        for i in order {
            let w = ENDS[i].0;
            let gap = self.body.pos(w).distance(FROM[i].into());
            s.rattles(self.chain[i], from + 0.3, quiet - from - 0.3, 0.030);
            s.pin(0, w, end + 0.35, back + 0.2, Spot::At(self.body.pos(w)), 1.0, Ease::Oil);
            self.winds(s, i, end + 0.3, back, gap + 0.35, false, Ease::Oil);
            self.winds(s, i, quiet - 0.75, 0.75, gap, true, Ease::Oil);
            s.hum(from + 0.3, quiet - from - 0.3, "arm.on.mill.rattle", Spot::On(self.choke[i], Vec3::ZERO), 0.45, 0.9 + 0.1 * i as f32);
        }
        s.sound(quiet, "arm.mill.taut", Spot::At(self.body.pos(J::Chest)), 1.0, 1.0);
        s.cue(quiet, What::Jolt(0.08));
        s.cue(quiet + 0.2, What::Dread(0.6));
        let pelvis = Spot::On(pelvis, Vec3::ZERO);
        s.sound(quiet, "arm.mill.strain", pelvis, 0.5, 1.2);
        quiet
    }
    /// One tooth further on so many drums; everything knows it: the dog falls, the lever nods, the ribs of the gate flinch.
    fn tooth(&mut self, s: &mut Score, who: &[usize], t: f32, n: usize) {
        for i in who {
            let (i, w) = (*i, ENDS[*i].0);
            self.turned[i] -= X[i] * 18.0;
            s.go(self.drum[i], Dof::RZ, t, 0.09, self.turned[i], Ease::Hit);
            s.go(self.dog[i], Dof::RZ, t, 0.05, -X[i] * 16.0, Ease::Out);
            s.go(self.dog[i], Dof::RZ, t + 0.06, 0.05, 0.0, Ease::Hit);
            s.sound(t + 0.09, "arm.mill.pawl", Spot::On(self.drum[i], Vec3::ZERO), 0.55, 0.9 + 0.06 * n as f32);
            let out = (Vec3::from(FROM[i]) - self.body.pos(w)).normalize_or(Vec3::Y) * 0.0045 * (n + 1) as f32;
            s.pin(0, w, t, 0.09, Spot::At(self.body.pos(w) + out), 1.0, Ease::Hit);
            s.rattles(self.chain[i], t, 0.18, 0.010);
        }
        s.cue(t + 0.05, What::Hurt(0.08 + 0.04 * n as f32));
        s.cue(t + 0.05, What::Jolt(0.02 + 0.006 * n as f32));
        for (q, x) in [("chest.l", -1.0f32), ("chest.r", 1.0)] { let b = self.rig.bone(q); s.go(b, Dof::RY, t, 0.07, x * 2.6, Ease::Out); s.go(b, Dof::RY, t + 0.08, 0.35, 0.0, Ease::Soft); }
    }
    fn lever(&self, s: &mut Score, i: usize, t: f32, down: bool) {
        s.go(self.lever[i], Dof::RX, t, if down { 0.28 } else { 0.6 }, if down { -34.0 } else { 0.0 }, if down { Ease::Hit } else { Ease::Soft });
        s.sound(t + 0.25, "arm.mill.lever", Spot::On(self.lever[i], Vec3::Y * 0.4), 0.5, if down { 0.9 } else { 1.2 });
    }
    /// It gives. What was on them a moment ago is at the drum, hanging from what has it, and swings. Says which thing it is.
    fn gives(&mut self, s: &mut Score, i: usize, t: f32, last: bool) -> u8 {
        let rig = self.rig;
        let (w, root, p) = ENDS[i];
        let (c, joint) = (self.choke[i], Spot::Limb(root, Vec3::ZERO));
        let g = s.thing(joint, Quat::IDENTITY);
        let (a, b) = (self.body.pos(root), self.body.pos(w));
        let (len, dir) = (a.distance(b), (Vec3::from(FROM[i]) - b).normalize_or(Vec3::Y));
        s.deed(t, Deed::Off(p, g));
        self.has &= !p.bit();
        s.numbs(0, p, t, true);
        s.sound(t, "arm.mill.tear", joint, 1.0, s.dice.clone().range(0.85, 1.1));
        s.fx(t, 0.45, Fx::Gush, joint, (dir * 0.8).into(), 1.0);
        s.fx(t, 0.40, Fx::Crackle, joint, [0.0, 1.0, 0.0], 1.2);
        s.fx(t, 0.35, Fx::Shards, joint, dir.into(), 0.8);
        s.fx(t + 0.3, 6.0, Fx::Oil, joint, [0.0, -1.0, 0.0], 0.55);
        s.cue(t, What::Hurt(1.0));
        s.cue(t, What::Jolt(0.30));
        if self.awake { s.say(t + 0.35, Voice::Victim, if last { "last" } else if p.arm() { "arm" } else { "leg" }); }
        // ---- it goes with what has it by the wrist
        let (_, q, _) = self.body.at(w).to_scale_rotation_translation();
        let q = q * on_a_limb();
        s.lay(g, t, 0.02, Spot::On(c, Vec3::new(0.0, -len, 0.0)), on_a_limb().inverse(), Ease::Line, [0.0; 3]);
        let from = Vec3::from(FROM[i]);
        let at = |q: Quat| from - q * Vec3::Y * 0.25;
        let long = s.dice.range(0.22, 0.30);
        let t1 = s.rides(rig, c, t, long, Spot::At(at(q)), q, Ease::In, [0.0; 3]);
        self.winds(s, i, t, t1 - t, 0.05, true, Ease::In);
        s.sound(t1, "arm.mill.drum_home", Spot::At(from), 0.9, 0.9 + 0.1 * i as f32);
        s.cue(t1, What::Jolt(0.12));
        s.whips(self.chain[i], t, 0.3, 0.2, true);
        // ---- and swings there: down, or over on to the deck
        let to = if i < 2 { Vec3::Y } else { -Vec3::new(X[i] * 0.92, -0.05, -s.dice.range(0.1, 0.45)).normalize() };
        let y = q * Vec3::Y;
        let (axis, ang) = (y.cross(to).normalize_or(Vec3::Z), y.angle_between(to));
        let mut u = t1 + 0.04;
        let swings: &[(f32, f32)] = if i < 2 { &[(0.42, 1.55), (0.62, 0.66), (0.60, 1.24), (0.55, 0.90), (0.5, 1.0)] } else { &[(0.55, 1.0), (0.16, 0.95), (0.12, 1.0)] };
        for (n, (long, f)) in swings.iter().enumerate() {
            let q = Quat::from_axis_angle(axis, ang * f) * q;
            u = s.rides(rig, c, u, *long, Spot::At(at(q) + if i < 2 { Vec3::ZERO } else { Vec3::Y * 0.12 }), q, if n == 0 { if i < 2 { Ease::Soft } else { Ease::Drop } } else { Ease::Soft }, [0.0; 3]);
            if i >= 2 && n == 0 { s.sound(u, "arm.mill.drop", Spot::On(c, Vec3::ZERO), 0.6, 0.9); }
        }
        // ---- the rest of them is thrown the other way, and comes back
        let pelvis = rig.bone("pelvis");
        let was = s.now(pelvis, Dof::RZ, t);
        let to = was + if i < 2 { X[i] * 5.0 } else { -X[i] * 4.0 };
        s.go(pelvis, Dof::RZ, t, 0.12, to * 1.5, Ease::Out);
        s.go(pelvis, Dof::RZ, t + 0.12, 0.35, to * 0.3, Ease::Soft);
        s.go(pelvis, Dof::RZ, t + 0.47, 0.5, to * 0.6, Ease::Soft);
        s.fight(0, t + 0.2, 0.8, (self.j.fight * 0.8).max(0.12));
        g
    }
    /// What hangs at the drums is let go of, comes down on the deck and slides into the mouth, that opens for it. Says when it has shut again.
    fn swallows_them(&mut self, s: &mut Score, what: &[(usize, u8)], t: f32) -> f32 {
        if what.is_empty() { return t; }
        let rig = self.rig;
        let (mut first, mut end) = (f32::MAX, t);
        for (n, (i, g)) in what.iter().enumerate() {
            let (i, g, x) = (*i, *g, X[*i]);
            let t = t + 0.30 * n as f32 + s.dice.range(0.0, 0.25);
            self.jaws(s, i, t, 0.10, WIDE, Ease::Snap);
            s.sound(t, "arm.mill.unlatch", Spot::On(self.choke[i], Vec3::ZERO), 0.5, 1.0);
            let lies = |x: f32, z: f32, deg: f32| (Spot::At(Vec3::new(x, deck(x) + 0.06, z)), Quat::from_rotation_y(deg.to_radians()) * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2));
            let (z, deg) = (0.30 + s.dice.range(-0.45, 0.45), s.dice.range(0.0, 360.0));
            let t1 = if i < 2 {
                let x1 = x * s.dice.range(1.55, 1.95);
                let (at, q) = lies(x1, z, deg);
                let t1 = s.lay(g, t + 0.05, 0.74, at, q, Ease::Drop, [0.0; 3]);
                s.sound(t1, "arm.mill.drop", at, 0.9, 0.85);
                s.cue(t1, What::Jolt(0.10));
                s.fx(t1, 0.25, Fx::Dust, at, [0.0, 1.0, 0.0], 0.5);
                let (at, q) = lies(x1 - x * 0.22, z, deg + 40.0);
                s.lay(g, t1, 0.30, at, q, Ease::Line, [0.0, 0.16, 0.0])
            } else { t + 0.12 };
            let (_, q) = lies(x * 0.8, z, deg + 75.0);
            let t2 = s.lay(g, t1, s.dice.clone().range(0.6, 0.95), Spot::At(Vec3::new(x * 0.34, 0.36, PLANE + (z - PLANE) * 0.4)), q, Ease::In, [0.0; 3]);
            s.hum(t1, t2 - t1, "arm.on.mill.slide", Spot::At(Vec3::new(x * 0.8, 0.4, PLANE)), 0.5, 1.0);
            let t3 = s.lay(g, t2, 0.42, Spot::At(Vec3::new(x * 0.12, -0.85, PLANE)), Quat::from_rotation_x(1.1) * q, Ease::Drop, [0.0; 3]);
            s.deed(t3, Deed::Out(g, 1));
            s.size(g, t3, 0.02, 0.001, Ease::Line);
            s.sound(t3 + 0.2, "arm.mill.swallow", Spot::at([0.0, 0.1, PLANE]), 0.6, 0.9 + 0.1 * n as f32);
            first = first.min(t2);
            end = end.max(t3);
            // it looks after it, and goes home
            let home = Vec3::from(REST[i]);
            self.turns_to(s, i, t + 0.9, 0.7, home + Vec3::new(0.0, -0.1, -0.1), Vec3::new(0.0, 0.2, PLANE), Ease::Soft);
            self.jaws(s, i, t + 1.2, 0.5, 8.0, Ease::Soft);
            self.winds(s, i, t + 0.9, 0.8, CHAIN[i].0 * 0.46, false, Ease::Soft);
            self.lever(s, i, t + 0.5, false);
            let _ = rig;
        }
        for (n, x) in [("flap.l", -1.0f32), ("flap.r", 1.0)] {
            let b = rig.bone(n);
            s.go(b, Dof::RZ, first - 0.45, 0.35, x * 74.0, Ease::Hit);
            s.go(b, Dof::RZ, end + 0.25, 0.5, 0.0, Ease::Hit);
        }
        s.sound(first - 0.40, "arm.mill.flaps", Spot::at([0.0, 0.3, PLANE]), 0.8, 0.9);
        s.sound(end + 0.72, "arm.mill.flaps", Spot::at([0.0, 0.3, PLANE]), 0.7, 1.1);
        s.fx(first - 0.2, end - first + 0.4, Fx::Steam, Spot::at([0.0, 0.0, PLANE]), [0.0, 1.0, 0.0], 0.4);
        if self.awake { s.sees(0, first - 0.5, Some(Spot::at([0.0, 0.3, PLANE - 1.2]))); }
        end + 0.8
    }
    /// A stroke for whoever that was.
    fn counts(&mut self, s: &mut Score, t: f32) {
        let b = self.rig.bone("stroke");
        let mut h = self.chalk;
        h.t = h.t.max(t);
        s.point(&h, Way::dir([-0.1, 0.1, 1.0]), 0.4);
        s.to(&mut h, Spot::at([2.60, 1.93, -0.22]), 0.7, Ease::Snap);
        s.to(&mut h, Spot::at([2.60, 1.92, -0.158]), 0.10, Ease::Hit);
        s.mine(b);
        s.set(b, Dof::Size, -1.0);
        s.go(b, Dof::Size, h.t, 0.22, 0.0, Ease::Line);
        s.sound(h.t, "arm.mill.chalk", Spot::at([2.60, 1.86, -0.15]), 0.6, 1.0);
        s.to(&mut h, Spot::at([2.60, 1.80, -0.158]), 0.22, Ease::Oil);
        s.home(&mut h, 0.8);
        self.chalk = h;
    }
    /// What is left goes back into the frame.
    fn ends(&mut self, s: &mut Score, t: f32) {
        let rig = self.rig;
        let pelvis = rig.bone("pelvis");
        // (whatever still has hold of something lets go of it now)
        for i in self.there() {
            let q = self.body.pos(ENDS[i].0);
            self.jaws(s, i, t, 0.12, WIDE, Ease::Snap);
            s.pin(0, ENDS[i].0, t, 0.15, Spot::At(q), 0.0, Ease::Out);
            self.winds(s, i, t, 0.6, CHAIN[i].0 * 0.46, false, Ease::Soft);
            self.lever(s, i, t, false);
            self.turns_to(s, i, t + 0.1, 0.8, REST[i].into(), q, Ease::Soft);
            self.jaws(s, i, t + 0.6, 0.4, 8.0, Ease::Soft);
        }
        for i in 0..4 { self.turns_to(s, i, t + 1.1 + 0.1 * i as f32, 0.6, REST[i].into(), Vec3::new(0.0, 2.6, -0.75), Ease::Stalk); }
        self.counts(s, t);
        s.go(self.d.frame, Dof::X, (t - 0.8).max(0.0), 0.9, 0.0, Ease::Soft);
        s.go(pelvis, Dof::Z, t + 0.3, 1.3, -BACK, Ease::Oil);
        s.go(pelvis, Dof::RZ, t + 0.3, 1.0, 0.0, Ease::Soft);
        s.go(pelvis, Dof::Y, t + 0.3, 1.3, -(self.k - 1.0) * 0.26, Ease::Oil);
        let t = self.d.lowers(s, t + 0.4, 1.5, DOWN);
        let t = self.d.takes_back(s, rig, self.j, t + 0.1, 0.5);
        for i in 0..4 { let g = rig.bone(&format!("grip{i}")); s.go(g, Dof::RY, t - 0.2 + 0.05 * i as f32, 0.3, -X[i] * 72.0, Ease::Snap); s.go(g, Dof::RY, t + 0.9, 0.5, 0.0, Ease::Soft); }
        s.go(pelvis, Dof::Z, t + 0.2, 1.1, 0.0, Ease::Oil);
        s.go(pelvis, Dof::Y, t + 0.2, 1.1, 0.0, Ease::Oil);
        if self.awake { s.say(t + 0.4, Voice::Victim, "what is left"); s.sees(0, t, Some(self.you)); }
        let end = self.d.goes(s, t + 0.7);
        s.sound(end - 0.45, "arm.mill.clip", Spot::On(self.d.swing, Vec3::ZERO), 0.9, 1.0);
    }
}

// ---- what can be asked of it
impl Gate<'_> {
    /// In which order they go.
    fn order(&self, s: &mut Score) -> Vec<usize> { let mut v = self.there(); s.dice.shuffle(&mut v); v }
    /// The pawls, slower and slower; and then everything within one breath.
    fn all_at_once(&mut self, s: &mut Score, t: f32, teeth: usize, first: Option<usize>) -> f32 {
        let who = self.there();
        for i in &who { let at = t - 0.35 + 0.05 * *i as f32; self.lever(s, *i, at, true); }
        let slips = if s.dice.chance(0.10 + 0.35 * self.j.fight) && who.len() > 2 { Some(s.dice.int(1, teeth as i32 - 2).max(1) as usize) } else { None };
        let mut t = t;
        for n in 0..teeth {
            self.tooth(s, &who, t, n);
            if slips == Some(n) { t = self.slips(s, *s.dice.clone().pick(&who), t + 0.12); }
            t += self.m.secsish(0.17 + 0.055 * (n * n) as f32 * 0.45 + 0.05 * n as f32) * (1.0 + 0.5 * self.j.cruel);
        }
        s.sound(t - 0.2, "arm.mill.groan", Spot::At(self.body.pos(J::Chest)), 0.7, 0.8);
        // ---- now
        let mut order = self.order(s);
        if let Some(f) = first { order.retain(|i| *i != f); order.insert(0, f); }
        let n = order.len();
        let mut gone = vec![];
        for (q, i) in order.into_iter().enumerate() {
            gone.push((i, self.gives(s, i, t, q + 1 == n)));
            t += if q == 0 && first.is_some() { 0.9 } else { s.dice.range(0.10, 0.46) };
        }
        // (all four hang there and swing; nobody says anything for a while)
        self.swallows_them(s, &gone, t + self.m.secsish(1.3 + 0.9 * self.j.cruel))
    }
    /// One of them has slipped off: it flies back into the lamp, and they have a hand free. It is not for long.
    fn slips(&mut self, s: &mut Score, i: usize, t: f32) -> f32 {
        let (rig, w, p) = (self.rig, ENDS[i].0, ENDS[i].2);
        let c = self.choke[i];
        self.jaws(s, i, t, 0.05, 40.0, Ease::Hit);
        s.sound(t, "arm.mill.slip", Spot::On(c, Vec3::ZERO), 1.0, 1.0);
        s.say(t + 0.4, Voice::Staff, "slipped");
        s.whips(self.chain[i], t, 0.4, 0.5, false);
        s.rattles(self.chain[i], t, 1.8, 0.05);
        let to = Vec3::new(X[i] * 0.52, 2.70, 1.05);
        let t1 = s.rides(rig, c, t, 0.26, Spot::At(to), head(Vec3::NEG_Z, Vec3::new(X[i], 0.6, 0.0)), Ease::In, [0.0, 0.3, 0.0]);
        s.sound(t1, "arm.mill.glass", Spot::At(to), 0.8, 1.0);
        s.fx(t1, 0.5, Fx::Shards, Spot::At(to), [0.0, 0.2, -1.0], 1.0);
        s.lamp(0, t1, 0.03, 0.15);
        for q in 0..4 { let a = t1 + 0.12 + 0.17 * q as f32; s.lamp(0, a, 0.03, if q % 2 == 0 { 0.8 } else { 0.25 }); }
        s.lamp(0, t1 + 0.95, 0.2, 0.62);
        self.winds(s, i, t, 0.3, CHAIN[i].0 * 0.6, false, Ease::Out);
        // what does one do with one hand?
        s.pin(0, w, t, 0.10, Spot::At(self.body.pos(w)), 0.0, Ease::Out);
        let others: Vec<usize> = self.there().into_iter().filter(|o| *o != i).collect();
        if p.arm() && self.awake {
            let o = others.iter().copied().find(|o| *o < 2).unwrap_or(others[0]);
            if self.has & ENDS[o].2.bit() != 0 && o < 2 {
                // at what has the other one (as far as it reaches)
                let at = self.body.pos(ENDS[o].1).lerp(self.body.pos(ENDS[o].0), 0.12) + Vec3::new(0.0, -0.05, -0.16);
                s.pin(0, w, t + 0.35, 0.3, Spot::At(at), 0.9, Ease::Snap);
                s.sees(0, t + 0.3, Some(Spot::On(self.choke[o], Vec3::ZERO)));
            } else { s.pin(0, w, t + 0.35, 0.4, rig.at("seat").off([X[i] * 0.16, 0.52, -0.42]), 0.9, Ease::Snap); s.sees(0, t + 0.3, Some(self.you)); }
            s.say(t + 0.7, Voice::Victim, "free hand");
            for q in 0..3 { s.fist(0, i, t + 0.7 + 0.35 * q as f32, 0.12, Some(1.0)); s.fist(0, i, t + 0.9 + 0.35 * q as f32, 0.12, Some(0.2)); }
        }
        s.fight(0, t, 0.2, 1.0);
        // ---- it shakes itself, looks where it is, and is there again
        let t2 = t1 + 0.9 + 0.8 * self.j.cruel;
        let back = Vec3::new(X[i] * 0.05, 0.0, 0.34);
        let t3 = s.rides(rig, c, t2, 0.45, Spot::Limb(w, back), on_a_limb(), Ease::Stalk, [0.0, 0.1, 0.1]);
        self.jaws(s, i, t2, 0.2, WIDE, Ease::Snap);
        let t4 = s.rides(rig, c, t3 + 0.12, 0.10, Spot::Limb(w, Vec3::ZERO), on_a_limb(), Ease::Hit, [0.0; 3]);
        self.jaws(s, i, t4 - 0.02, 0.05, 0.0, Ease::Hit);
        s.fist(0, i.min(1), t4, 0.2, None);
        s.sound(t4, "arm.mill.clamp", Spot::On(c, Vec3::ZERO), 0.9, 1.0);
        s.cue(t4, What::Hurt(0.5));
        s.pin(0, w, t4 + 0.1, 0.55, Spot::At(self.body.pos(w)), 1.0, Ease::Oil);
        let gap = self.body.pos(w).distance(FROM[i].into());
        self.winds(s, i, t4 + 0.1, 0.55, gap, true, Ease::Oil);
        s.sound(t4 + 0.65, "arm.mill.taut", Spot::On(c, Vec3::ZERO), 0.8, 1.1);
        s.fight(0, t4 + 0.4, 0.5, self.j.fight);
        t4 + 0.9
    }
    /// One capstan at a time, and the others hold. They hang by three, by two, by one.
    fn one_by_one(&mut self, s: &mut Score, t: f32) -> f32 {
        let order = self.order(s);
        let n = order.len();
        let mut t = t;
        for (q, i) in order.into_iter().enumerate() {
            self.lever(s, i, t, true);
            if self.awake { s.sees(0, t + 0.2, Some(if q == 0 { Spot::On(self.lever[i], Vec3::Y * 0.5) } else { Spot::At(self.body.pos(ENDS[i].0) + Vec3::new(0.0, 0.0, -0.7)) })); }
            if q > 0 && q + 1 < n { s.say(t + 0.1, Voice::Staff, "guess"); }
            t += 0.5;
            let teeth = s.dice.int(4, 7) as usize;
            let quick = s.dice.chance(0.4);
            for v in 0..teeth {
                self.tooth(s, &[i], t, v);
                let u = v as f32 / teeth as f32;
                t += self.m.secsish(if quick { 0.42 - 0.28 * u } else { 0.16 + 0.55 * u * u });
            }
            if q == 0 && n > 2 && s.dice.chance(0.2 + 0.4 * self.j.fight) { t = self.slips(s, i, t); for v in 0..3 { self.tooth(s, &[i], t, teeth + v); t += 0.3; } }
            let g = self.gives(s, i, t, q + 1 == n);
            // the others give a hand's breadth, and take it up again
            for o in self.there() {
                let w = ENDS[o].0;
                let gap = self.body.pos(w).distance(FROM[o].into());
                s.pin(0, w, t + 0.05, 0.18, Spot::At(self.body.pos(w) + Vec3::new(X[i] * -0.03, -0.03, 0.0)), 0.9, Ease::Out);
                self.winds(s, o, t + 0.05, 0.2, gap + 0.16, false, Ease::Out);
                s.rattles(self.chain[o], t + 0.05, 1.1, 0.025);
                s.pin(0, w, t + 0.75, 0.5, Spot::At(self.body.pos(w)), 1.0, Ease::Oil);
                self.winds(s, o, t + 0.75, 0.5, gap, true, Ease::Oil);
            }
            let end = self.swallows_them(s, &[(i, g)], t + 1.9);
            t = if q + 1 < n { t + self.m.secsish(1.7) + self.j.cruel * s.dice.range(0.3, 1.8) } else { end };
        }
        t
    }
    /// Taken up, and left there. Somebody has gone to see about something. A tooth falls by itself, every few seconds; that is all that happens, until the next one is at the gate.
    fn left_taut(&mut self, s: &mut Score, t: f32) -> f32 {
        let who = self.there();
        s.say(t + 0.8, Voice::Staff, "leave it");
        for n in 0..3 { self.tooth(s, &who, t + 0.4 + 0.22 * n as f32, n); }
        for i in &who { self.lever(s, *i, t + 1.6 + 0.12 * *i as f32, false); }
        let long = 21.0 + 6.0 * self.j.cruel;
        let from = t + 2.0;
        // ---- a tooth, by itself
        let mut u = from + s.dice.range(3.0, 5.0);
        let mut n = 3;
        while u < from + long - 2.0 {
            let i = *s.dice.pick(&who);
            self.tooth(s, &[i], u, n);
            if self.awake { s.sees(0, u + 0.3, Some(Spot::On(self.drum[i], Vec3::ZERO))); }
            n = (n + 1).min(7);
            u += s.dice.range(5.6, 7.4);
        }
        if self.awake {
            s.sees(0, from + 0.6, Some(self.you));
            s.say(from + 2.4, Voice::Victim, "taut");
            s.sees(0, from + 7.0, Some(self.you));
            s.say(from + 11.0, Voice::Victim, "taut");
            s.sees(0, from + 15.5, Some(Spot::At(Vec3::new(2.6, 3.4, -2.9))));
            s.say(from + 17.0, Voice::Victim, "quiet");
        }
        s.hum(from, long, "arm.on.mill.hum", Spot::at([0.0, 2.7, 1.2]), 0.35, 1.0);
        // (their fingers, for want of anything else)
        for side in 0..2 { if self.has & [4u8, 8][side] != 0 { for q in 0..5 { let a = from + 1.0 + 3.7 * q as f32 + 1.3 * side as f32; s.fist(0, side, a, 0.5, Some(0.8)); s.fist(0, side, a + 1.1, 0.7, Some(0.15)); } } }
        // ---- the chalk has nothing to do, and draws a house with a chimney, in the air a finger's breadth before the slate
        let mut h = self.chalk;
        h.t = from + 4.0;
        s.point(&h, Way::dir([-0.1, 0.1, 1.0]), 0.5);
        for (x, y) in [(2.90f32, 1.50f32), (2.90, 1.66), (2.82, 1.74), (2.74, 1.66), (2.74, 1.50), (2.90, 1.50), (2.86, 1.72), (2.86, 1.80)] { s.to(&mut h, Spot::at([x, y, -0.165]), 0.85, Ease::Soft); s.sound(h.t - 0.5, "arm.mill.chalk", Spot::at([x, y, -0.15]), 0.25, 1.2); }
        s.to(&mut h, Spot::at([2.80, 1.66, -0.45]), 0.6, Ease::Out);
        s.wait(&mut h, 3.0);
        s.home(&mut h, 1.4);
        self.chalk = h;
        // ---- somebody is at the gate; a bell; and hands that come back to the levers
        let t = from + long;
        s.sound(t - 1.3, "arm.mill.bell", Spot::at([-2.6, 2.4, -0.4]), 0.8, 1.0);
        s.say(t - 0.7, Voice::Staff, "next is here");
        if self.awake { s.sees(0, t - 1.0, Some(Spot::On(self.lever[1], Vec3::Y * 0.5))); }
        self.all_at_once(s, t, 4, None)
    }
    /// Both name one, and chalk it.
    fn bets(&mut self, s: &mut Score, t: f32) -> f32 {
        let who = self.there();
        if who.len() < 2 { return self.all_at_once(s, t, 6, None); }
        const AT: [P3; 4] = [[2.30, 1.84, -0.157], [2.50, 1.84, -0.157], [2.345, 1.585, -0.157], [2.455, 1.585, -0.157]];
        let mut v = who.clone();
        s.dice.shuffle(&mut v);
        let (a, b, other) = (v[0], v[1], v.get(2).copied());
        let mut h = self.chalk;
        h.t = h.t.max(t + 0.3);
        s.point(&h, Way::dir([-0.1, 0.1, 1.0]), 0.5);
        for (n, i) in [a, b].into_iter().enumerate() {
            s.say(h.t, Voice::Staff, ["bet a", "bet b"][n]);
            let mark = self.rig.bone(["bet0", "bet1"][n]);
            // (the second thinks better of it)
            if n == 1 { if let Some(o) = other { s.to(&mut h, Spot::at(AT[o]).off([0.0, 0.0, -0.05]), 0.7, Ease::Soft); s.wait(&mut h, 0.6); if self.awake { s.sees(0, h.t - 0.4, Some(Spot::At(self.body.pos(ENDS[o].0) + Vec3::new(0.0, 0.0, -0.6)))); } } }
            s.to(&mut h, Spot::at(AT[i]).off([0.0, 0.0, -0.06]), 0.7, Ease::Soft);
            s.mine(mark);
            s.rides(self.rig, mark, 0.0, 0.0, Spot::at(AT[i]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.set(mark, Dof::Size, -1.0);
            for (q, o) in [[-0.035f32, 0.035f32], [0.035, -0.035], [0.035, 0.035], [-0.035, -0.035]].into_iter().enumerate() { s.to(&mut h, Spot::at(AT[i]).off([o[0], o[1], if q == 2 { -0.03 } else { 0.0 }]), 0.16, Ease::Soft); if q % 2 == 1 { s.sound(h.t - 0.15, "arm.mill.chalk", Spot::at(AT[i]), 0.6, 0.9 + 0.2 * n as f32); } }
            s.go(mark, Dof::Size, h.t - 0.45, 0.4, 0.0, Ease::Line);
            if self.awake { s.sees(0, h.t - 0.2, Some(Spot::At(self.body.pos(ENDS[i].0) + Vec3::new(0.0, 0.0, -0.6)))); }
            s.wait(&mut h, 0.5);
        }
        s.to(&mut h, Spot::at([2.62, 1.64, -0.50]), 0.5, Ease::Out);
        if self.awake { s.say(h.t, Voice::Victim, "bet"); s.sees(0, h.t + 0.3, Some(self.you)); }
        self.chalk = h;
        // ---- which will it be? One of the two, or neither
        let first = match s.dice.weighted(&[1.0, 1.0, if other.is_some() { 0.7 } else { 0.0 }]) { 0 => a, 1 => b, _ => other.unwrap_or(a) };
        // a joint that is thought about cracks, and does not give
        let fake = if first == a { b } else { a };
        let t = h.t + 0.8;
        for i in &who { self.lever(s, *i, t - 0.3, true); }
        let mut u = t;
        for n in 0..6 {
            self.tooth(s, &who, u, n);
            if n == 3 { let r = Spot::Limb(ENDS[fake].1, Vec3::ZERO); s.sound(u + 0.2, "arm.mill.groan", r, 0.8, 1.2); s.fx(u + 0.2, 0.2, Fx::Crackle, r, [0.0, 1.0, 0.0], 0.8); s.cue(u + 0.2, What::Hurt(0.4)); if self.awake { s.sees(0, u + 0.2, Some(Spot::At(self.body.pos(ENDS[fake].1) + Vec3::new(X[fake] * 0.3, 0.0, -0.6)))); } u += 1.1; }
            u += self.m.secsish(0.25 + 0.10 * n as f32);
        }
        let won = u;
        let end = self.all_at_once(s, u + 0.2, 2, Some(first));
        // ---- the winner gets a ring round his cross
        let mut h = self.chalk;
        h.t = h.t.max(won + 2.4);
        s.say(won + 1.6, Voice::Staff, if first == a { "won a" } else if first == b { "won b" } else { "won nobody" });
        if first == a || first == b {
            for q in 0..9 { let g = q as f32 / 8.0 * std::f32::consts::TAU; s.to(&mut h, Spot::at(AT[first]).off([g.sin() * 0.075, g.cos() * 0.075, 0.0]), if q == 0 { 0.6 } else { 0.10 }, Ease::Line); }
            s.sound(h.t - 0.8, "arm.mill.chalk", Spot::at(AT[first]), 0.6, 0.8);
        }
        s.to(&mut h, Spot::at([2.62, 1.64, -0.45]), 0.4, Ease::Out);
        for (n, m) in ["bet0", "bet1"].into_iter().enumerate() { s.shown(self.rig.bone(m), end + 0.2 + 0.2 * n as f32, 0.4, false); }
        self.chalk = h;
        end
    }
    /// The key goes from joint to joint; and then each of the four carries off what it has, softly, and lays it down before the mouth, and pushes it in with its nose.
    fn undone(&mut self, s: &mut Score, t: f32) -> f32 {
        let (rig, m) = (self.rig, self.m);
        s.say(t, Voice::Staff, "bolts");
        let order = self.order(s);
        let n = order.len();
        let mut q = self.key;
        q.t = q.t.max(t - 0.6);
        let mut end = t;
        for (v, i) in order.into_iter().enumerate() {
            let (w, root, p) = ENDS[i];
            let joint = Spot::Limb(root, Vec3::ZERO);
            let front = self.body.at(root).inverse().transform_vector3(Vec3::new(X[i] * 0.35, 0.45, -1.0).normalize());
            s.point(&q, Way::To(joint), 0.5);
            s.comes_near(&mut q, &m, joint, front, 0.30);
            if self.awake { s.sees(0, q.t, Some(Spot::At(self.body.pos(J::Face) + Vec3::new(X[i] * 0.5, if p.arm() { -0.1 } else { -0.5 }, -0.8)))); }
            if s.dice.chance(0.5) { s.makes_sure(&mut q, &m, joint, front); }
            let bolts = s.dice.int(2, 4) as usize;
            s.undoes(rig, &mut q, &m, joint, front, bolts, 0.05);
            s.to(&mut q, joint.off((front * 0.35).into()), 0.4, Ease::Out);
            // ---- it does not tear: it comes
            let t = q.t;
            let g = s.thing(joint, Quat::IDENTITY);
            let (a, b) = (self.body.pos(root), self.body.pos(w));
            let (len, dir) = (a.distance(b), (Vec3::from(FROM[i]) - b).normalize_or(Vec3::Y));
            s.deed(t, Deed::Off(p, g));
            self.has &= !p.bit();
            s.numbs(0, p, t, true);
            s.sound(t, "arm.mill.off", joint, 0.7, 1.0);
            s.fx(t, 0.3, Fx::Steam, joint, [0.0, 0.5, -0.6], 0.2);
            s.cue(t, What::Hurt(0.45));
            if self.awake { s.say(t + 0.4, Voice::Victim, if v + 1 == n { "last" } else if p.arm() { "arm" } else { "leg" }); }
            let (_, r, _) = self.body.at(w).to_scale_rotation_translation();
            let r = r * on_a_limb();
            let c = self.choke[i];
            s.lay(g, t, 0.02, Spot::On(c, Vec3::new(0.0, -len, 0.0)), on_a_limb().inverse(), Ease::Line, [0.0; 3]);
            let t1 = s.rides(rig, c, t + 0.05, m.secsish(0.9), Spot::At(b + dir * 0.32), r, Ease::Oil, [0.0; 3]);
            // down with it, the shoulder first, on to the deck beside the mouth
            let turn = |y: Vec3| Quat::from_rotation_arc(r * Vec3::Y, y.normalize()) * r;
            let hang = if i < 2 { Vec3::new(X[i] * 0.15, 1.0, 0.0) } else { Vec3::new(-X[i] * 0.8, 0.6, 0.1) };
            let at = Vec3::new(X[i] * 1.28, deck(1.28) + 0.08 + if i < 2 { len + 0.05 } else { 0.30 }, PLANE + 0.05);
            let t2 = s.rides(rig, c, t1, m.secsish(1.3), Spot::At(at), turn(hang), Ease::Soft, [X[i] * 0.25, 0.1, -0.2]);
            let flat = Vec3::new(X[i] * 1.0, 0.10, 0.0);
            let at = Vec3::new(X[i] * (0.95 + len * 0.9), deck(1.4) + 0.12, PLANE + 0.05);
            let t3 = s.rides(rig, c, t2, m.secsish(0.7), Spot::At(at), turn(flat), Ease::Soft, [0.0, 0.05, 0.0]);
            self.winds(s, i, t1, t3 - t1, CHAIN[i].0 * 0.85, false, Ease::Soft);
            s.sound(t3, "arm.mill.set", Spot::At(at), 0.5, 0.8);
            self.jaws(s, i, t3 + 0.1, 0.25, WIDE, Ease::Soft);
            let lie = Quat::from_mat3(&Mat3::from_cols(Vec3::new(0.0, 0.0, -X[i]), Vec3::new(-X[i], 0.0, 0.0), Vec3::new(0.0, -1.0, 0.0)));
            let foot = Vec3::new(X[i] * 0.95, deck(0.95) + 0.07, PLANE + 0.05);
            let t4 = s.lay(g, t3 + 0.12, 0.15, Spot::At(foot), lie, Ease::Soft, [0.0; 3]);
            // ---- and in, with its nose
            let nose = |x: f32| Vec3::new(X[i] * x, deck(x) + 0.16, PLANE + 0.05);
            self.turns_to(s, i, t4 + 0.1, 0.5, nose(1.05 + len), nose(0.0), Ease::Soft);
            self.jaws(s, i, t4 + 0.3, 0.2, 6.0, Ease::Soft);
            let t5 = self.turns_to(s, i, t4 + 0.65, 0.8, nose(0.50 + len), nose(0.0), Ease::Oil);
            s.lay(g, t4 + 0.72, 0.75, Spot::At(foot - Vec3::X * X[i] * 0.56), lie, Ease::Oil, [0.0; 3]);
            for (n, x) in [("flap.l", -1.0f32), ("flap.r", 1.0)] { let b = rig.bone(n); s.go(b, Dof::RZ, t5 - 0.45, 0.3, x * 74.0, Ease::Hit); s.go(b, Dof::RZ, t5 + 0.65, 0.4, 0.0, Ease::Hit); }
            s.sound(t5 - 0.4, "arm.mill.flaps", Spot::at([0.0, 0.3, PLANE]), 0.6, 1.0);
            let t6 = s.lay(g, t5, 0.5, Spot::At(Vec3::new(0.0, -0.9, PLANE)), Quat::from_rotation_z(X[i] * -1.0) * lie, Ease::Drop, [0.0; 3]);
            s.deed(t6, Deed::Out(g, 1));
            s.size(g, t6, 0.02, 0.001, Ease::Line);
            self.turns_to(s, i, t6 + 0.3, 0.9, REST[i].into(), Vec3::new(0.0, 2.2, 0.3), Ease::Soft);
            self.winds(s, i, t6 + 0.3, 0.9, CHAIN[i].0 * 0.46, false, Ease::Soft);
            let pelvis = rig.bone("pelvis");
            let was = s.now(pelvis, Dof::RZ, t);
            s.go(pelvis, Dof::RZ, t, 1.2, was + if i < 2 { X[i] * 1.6 } else { 0.0 }, Ease::Soft);
            end = end.max(t6 + 0.6);
        }
        s.home(&mut q, 1.6);
        self.key = q;
        end
    }
    /// There is nothing on them that one could take hold of. All four come and see for themselves.
    fn nothing_there(&mut self, s: &mut Score, t: f32) -> f32 {
        let face = self.body.pos(J::Face);
        for i in 0..4 {
            let u = t + 0.35 * i as f32 + s.dice.range(0.0, 0.3);
            let at = self.body.pos(ENDS[i].1) + Vec3::new(X[i] * 0.42, if i < 2 { 0.05 } else { -0.25 }, -0.18);
            let t1 = self.turns_to(s, i, u, 0.8, at, self.body.pos(ENDS[i].1), Ease::Stalk);
            for q in 0..2 { self.jaws(s, i, t1 + 0.2 + 0.4 * q as f32, 0.16, 34.0, Ease::Snap); self.jaws(s, i, t1 + 0.42 + 0.4 * q as f32, 0.08, 4.0, Ease::Hit); s.sound(t1 + 0.5 + 0.4 * q as f32, "arm.mill.snap", Spot::At(at), 0.3, 1.4); }
            // (they look at one another)
            self.turns_to(s, i, t1 + 1.3, 0.3, at + Vec3::new(X[i] * 0.10, 0.1, 0.0), at - Vec3::X * X[i] * 1.2, Ease::Snap);
        }
        s.say(t + 2.4, Voice::Staff, "nothing there");
        let i = s.dice.below(2);
        let near = face + Vec3::new(X[i] * 0.26, 0.0, -0.10);
        let t1 = self.turns_to(s, i, t + 3.4, 0.7, near, face, Ease::Stalk);
        if self.awake { s.sees(0, t1 - 0.4, Some(Spot::On(self.choke[i], Vec3::ZERO))); s.say(t1 + 0.2, Voice::Victim, "quiet"); }
        t1 + 1.2
    }
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let mut g = Gate::new(&mut s, rig, j);
    let t = g.arrives(&mut s);
    let taut = g.has_them(&mut s, t);
    // ---- nothing moves. That is what one remembers
    if g.awake { s.sees(0, taut + 0.1, Some(g.you)); s.say(taut + 0.6, Voice::Victim, "quiet"); }
    let t = taut + 1.1 + j.cruel * s.dice.range(0.6, 2.0);
    let t = if g.there().is_empty() { g.nothing_there(&mut s, taut + 0.3) } else {
        // (whoever is very large would drag the drums along: there the key goes first, always)
        match if j.tall > 2.05 && j.option != 4 { 4 } else { j.option } {
            1 => g.one_by_one(&mut s, t),
            2 => g.left_taut(&mut s, t),
            3 => g.bets(&mut s, t),
            4 => g.undone(&mut s, t),
            _ => { s.say(t - 0.5, Voice::Staff, "all four"); let teeth = s.dice.int(6, 9) as usize; g.all_at_once(&mut s, t, teeth, None) }
        }
    };
    g.ends(&mut s, t);
    let _ = FACE;
    s.done()
}
