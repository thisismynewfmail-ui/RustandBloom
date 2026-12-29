//! The locksmith. Three rings of keys stand upright behind whoever is brought to it, one in the other, and turn against each other like the rings of a safe; from the hall one sees them round
//! their head as one sees a halo. In the middle sits a face that is the plate of a lock: a keyhole with a light in it that looks about, and two ears of bone. It has two arms without an
//! elbow, that come round one from both sides, and for fingers it has picks. They are turned with their backs to the hall and look into the keyhole, very politely; a disc of bone is laid between their
//! shoulder blades; and there is a seam where there was none. A frame of brass goes on it, a key goes in; and out of their back come drawers, one beside the other, on little arms, as they come
//! out of a sewing box, until it looks as if they had wings. Behind all of them is one more. There is always one more, and in that one is what they said that they did not have.
//!
//! Nothing that they wear is opened: the door is in the frame. Afterwards the frame is taken off, and there is no seam.
//!
//! `in`, `out.0`: the plate they stand on (`rattle_plate.rs`). `out.1`: the belt along the wall. `Job::place`: which thing they cannot help looking at (`looked`); if there is none of that number, the last.
//! `Now::state`: how many doors it has opened, for whatever key has not fitted lies on a heap before it.

use super::rattle_plate::{self as plate, Plate};
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::Stuff;
use crate::phrases::Hands;
use crate::rig::{Arm, Cord, Join, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Mat3, Quat};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const MAKE: Make = Make {
    id: "locks",
    name: "the locksmith",
    sort: Sort::Station,
    room: [4.6, 4.4, 4.4],
    options: &[
        Choice { id: "keys", name: "Key after key", about: "Three hundred of them, and time. One of them always fits.", takes: takes::BODY },
        Choice { id: "ear", name: "By ear", about: "No key. A bone at the seam, two fingers, and quiet in the hall, please.", takes: takes::BODY },
        Choice { id: "bar", name: "With the bar", about: "There is a queue.", takes: takes::BODY },
        Choice { id: "looked", name: "The one they looked at", about: "One asks where it is. Nobody can help looking.", takes: takes::BODY },
        Choice { id: "shut", name: "Shut again", about: "Every drawer out, written down, and in again as it was. It is still theirs. It only has the key now.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [1.80, 14.0, 6.0, 6.9],
};

// ------------------------------------------------------------------------------------------------ where everything is

/// The middle of the rings; how far out each of them is, how many keys hang on it, how long those are, how far behind the first it stands.
const HUB: P3 = [0.0, 2.32, 1.00];
struct Ring { name: &'static str, r: f32, keys: usize, long: f32, back: f32 }
const RINGS: [Ring; 3] = [Ring { name: "ring0", r: 1.16, keys: 60, long: 0.250, back: 0.0 }, Ring { name: "ring1", r: 0.85, keys: 48, long: 0.200, back: 0.07 }, Ring { name: "ring2", r: 0.58, keys: 36, long: 0.155, back: 0.14 }];
/// The face, in the middle of them and a little before them.
const FACE: P3 = [0.0, 2.32, 0.78];
/// How long the neck of the face is, if all of it is out.
const NECK: f32 = 1.25;
/// The shoulder of the arm at +x; the other one is on the other side.
const SHOULDER: P3 = [1.06, 1.66, 0.86];
/// How long the arms are, and in how many pieces; from the wrist to where the picks meet.
const ARM: f32 = 2.55;
const LINKS: usize = 17;
const PICK: f32 = 0.215;
/// Where its hands are when there is nothing to do.
const REST: [P3; 2] = [[-0.92, 1.42, 0.02], [0.92, 1.36, -0.02]];
/// The frame hangs here, when it is on nobody's back.
const HOOK: P3 = [0.62, 1.18, 0.98];
/// And the small one beside it, for a sleeve.
const PEG: P3 = [0.86, 1.10, 1.00];
/// The frame: half its width, half its height; and how deep a drawer is.
const GATE: [f32; 2] = [0.122, 0.152];
/// The drawers that come out to either side: three and three; so far to the side, up, and back from them.
const WINGS: [&str; 6] = ["wing.l0", "wing.r0", "wing.l1", "wing.r1", "wing.l2", "wing.r2"];
const BOX: P3 = [0.185, 0.050, 0.110];
const SPREAD: [P3; 3] = [[0.205, -0.075, 0.070], [0.385, 0.010, 0.105], [0.555, 0.120, 0.120]];
/// What is laid before one on felt: where it stands, and how far it runs back to the belt.
const TABLE: P3 = [-1.04, 0.98, 0.24];
const RUN: f32 = 1.14;
const BELT: [f32; 2] = [0.80, 1.95];
/// Where the keys lie that did not fit.
const HEAP: P3 = [1.52, 0.0, -1.56];
/// The keys that it takes in its hand: where on the outermost ring each of them hangs, in degrees.
const TAKEN: [(&str, f32); 5] = [("key0", 9.0), ("key1", 87.0), ("key2", 153.0), ("key3", 225.0), ("key4", 303.0)];
/// The foot of the arm with the bar.
const PRISE: P3 = [1.62, 0.92, 0.34];

struct Dress { bone: Stuff, brass: Stuff, steel: Stuff, box_: Stuff, felt: Stuff, wood: Stuff, lamp: Stuff, light: [f32; 3], hood: Stuff }
fn dress(s: &Spec) -> Dress {
    let black = s.house == 1;
    let box_ = match (black, s.variant % 3) { (false, 0) => S::ENAMEL_GREEN, (false, 1) => S::ENAMEL, (false, _) => S::ENAMEL_RED, (true, 0) => S::PLATE_DARK, (true, 1) => S::OIL, (true, _) => S::PLATE_DARK };
    Dress {
        bone: if black { S::BLACK_IRON } else { S::BONE },
        brass: if black { S::STEEL } else { S::BRASS },
        steel: if black { S::STEEL.lit(1.2) } else { S::STEEL },
        box_,
        felt: S::HIDE.dyed([0x2E4A38, 0x4A2A2E, 0x2C3448][s.variant as usize % 3], 0.9).lit(if black { 0.75 } else { 0.95 }).polish(0.0),
        wood: S::HIDE.lit(if black { 0.55 } else { 0.95 }),
        lamp: if black { S::LAMP_COLD } else { S::LAMP_AMBER },
        light: if black { [0.62, 0.82, 1.0] } else { [1.0, 0.80, 0.50] },
        hood: if black { S::PLATE_DARK } else { S::ENAMEL_GREEN },
    }
}

// ------------------------------------------------------------------------------------------------ how it is made

fn build(k: &mut Bench, s: &Spec) {
    idle::build(k);
    let z = dress(s);
    plate::build(k, s);
    // (what goes on them is made before the hands that reach for it)
    gate(k, &z);
    slot(k, &z);
    table(k, &z);
    stand(k, s, &z);
    rings(k, s, &z);
    face(k, &z);
    hands(k, &z);
    prise(k, &z);
    keys(k, s, &z);
    k.socket("out.1", plate::BELT, [-1.0, 0.0, 0.0]);
    k.block([0.0, 0.0, 1.28], [2.9, 2.6, 0.60]);
    k.block([TABLE[0], 0.0, 0.80], [0.5, 1.05, 1.45]);
    k.block([PRISE[0], 0.0, PRISE[2]], [0.5, 1.3, 0.5]);
    k.block([HEAP[0], 0.0, HEAP[2]], [0.8, 0.35, 0.6]);
}
/// A ring that stands upright and looks to the front.
fn hoop(k: &mut Bench, at: P3, r: f32, thick: f32, n: usize, sides: usize, m: Stuff) {
    let ring: Vec<(Vec3, f32)> = (0..=n).map(|i| { let a = (i as f32 + 0.5) / n as f32 * TAU; (Vec3::from(at) + Vec3::new(a.cos() * r, a.sin() * r, 0.0), thick) }).collect();
    k.gut(&ring, sides, m);
}
/// A key as long as that: its bow at nought, its bit at the end of +y; `cut`: what its bit is like.
fn key(k: &mut Bench, long: f32, cut: usize, fine: bool, m: Stuff) {
    let l = long;
    if fine { hoop(k, [0.0, l * 0.115, 0.0], l * 0.115, l * 0.024, 9, 5, m); } else { hoop(k, [0.0, l * 0.115, 0.0], l * 0.110, l * 0.026, 6, 3, m); }
    k.cube([0.0, l * 0.615, 0.0], [l * 0.052, l * 0.77, l * 0.052], m);
    let x = if cut % 2 == 0 { 1.0 } else { -1.0 };
    match cut % 4 {
        0 => { k.cube([x * l * 0.095, l * 0.86, 0.0], [l * 0.14, l * 0.17, l * 0.034], m); }
        1 => { k.cube([x * l * 0.080, l * 0.91, 0.0], [l * 0.11, l * 0.055, l * 0.034], m); k.cube([x * l * 0.095, l * 0.79, 0.0], [l * 0.14, l * 0.075, l * 0.034], m); }
        2 => { k.cube([x * l * 0.085, l * 0.87, 0.0], [l * 0.12, l * 0.12, l * 0.034], m); k.cube([-x * l * 0.06, l * 0.90, 0.0], [l * 0.07, l * 0.05, l * 0.034], m); }
        _ => { for y in [0.93f32, 0.85, 0.77] { k.cube([x * l * 0.080, l * y, 0.0], [l * 0.11, l * 0.040, l * 0.034], m); } }
    }
    if fine { k.tube([0.0, l * 0.24, 0.0], [0.0, l * 0.30, 0.0], l * 0.045, 6, m); k.tube([0.0, l * 0.96, 0.0], [0.0, l * 1.03, 0.0], l * 0.022, 5, m); }
}

// ---- what goes on their back

/// The frame, its two doors, and what is behind them. It is made with its back at nought and looks to +z, as a back does.
fn gate(k: &mut Bench, z: &Dress) {
    let [w, h] = GATE;
    let g = k.bone_r("gate", HOOK, [0.0, 180.0, 0.0]);
    k.on(g, |k| {
        // ---- a frame, a little arched at the head, with a claw at every corner
        let rim: Vec<(Vec3, f32)> = [(-w, -h), (-w, h * 0.80), (-w * 0.55, h * 1.02), (0.0, h * 1.10), (w * 0.55, h * 1.02), (w, h * 0.80), (w, -h), (0.0, -h * 1.05), (-w, -h)].iter().map(|p| (Vec3::new(p.0, p.1, 0.012), 0.0145)).collect();
        k.gut(&rim, 6, z.brass);
        for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 0.80), (1.0, 0.80)] { k.gut(&[(Vec3::new(x * w, y * h, 0.016), 0.013), (Vec3::new(x * (w + 0.026), y * (h + 0.018), 0.018), 0.010), (Vec3::new(x * (w + 0.036), y * (h + 0.026), -0.012), 0.003)], 5, z.brass); }
        // ---- behind the doors it is dark, and deeper than anybody is
        k.cube([0.0, 0.004, -0.004], [w * 1.94, h * 2.0, 0.010], S::OIL);
        k.gut(&[(Vec3::new(0.0, h * 1.10, 0.012), 0.012), (Vec3::new(0.0, h * 1.10 + 0.036, 0.020), 0.013), (Vec3::new(0.0, h * 1.10 + 0.050, 0.020), 0.004)], 5, z.bone);
        // ---- the seam: a line of light where the doors meet, that is not there until it has been found
        k.part("seam", [0.0, 0.0, 0.024], |k| { k.cube([0.0; 3], [0.0045, h * 1.9, 0.004], z.lamp); k.cube([0.0, 0.0, 0.0], [w * 1.8, 0.0040, 0.004], z.lamp); k.lamp([0.0, 0.0, 0.10], z.light.map(|c| c * 0.8), 0.9); });
        // ---- two doors
        for (n, x) in [("leaf.l", -1.0f32), ("leaf.r", 1.0)] {
            k.part(n, [x * w * 0.92, 0.0, 0.018], |k| {
                k.cube([-x * w * 0.455, 0.002, 0.0], [w * 0.90, h * 1.88, 0.010], S::SHELL).draw(F::All, |t, _| { t.frame(0, -0.8); });
                for y in [-0.62f32, 0.62] { k.tube([0.0, y * h - 0.018, 0.004], [0.0, y * h + 0.018, 0.004], 0.0085, 6, z.brass); k.cube([-x * w * 0.20, y * h, 0.007], [w * 0.38, 0.018, 0.005], z.brass); }
            });
        }
        // the lock: a plate of its own on the right hand door, and a hole in it
        let leaf = k.bones.len() as Id - 1;
        k.on(leaf, |k| {
            k.lathe([-w * 0.92, 0.0, 0.004], [0.0, 0.0, 1.0], &[[0.030, 0.0], [0.030, 0.006], [0.022, 0.010]], 9, z.brass);
            k.tube([-w * 0.92, 0.006, 0.010], [-w * 0.92, 0.006, 0.0160], 0.0085, 7, S::OIL);
            k.cube([-w * 0.92, -0.008, 0.013], [0.0075, 0.022, 0.0055], S::OIL);
        });
        // ---- drawers: three to the left and three to the right, each on two little arms from the one before it
        for (i, n) in WINGS.into_iter().enumerate() {
            let (x, row) = ([-1.0f32, 1.0][i % 2], i / 2);
            k.part(n, [x * w * 0.30, 0.076 - 0.074 * row as f32, -0.060], |k| drawer(k, BOX, x, z));
        }
        for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
            for row in 0..3 {
                let me = k.bones.iter().rposition(|b| b.name == WINGS[row * 2 + i]).expect("it has just been made") as Id;
                let (from, at) = if row == 0 { (g, [x * w * 0.70, 0.030, 0.012]) } else { (k.bones.iter().rposition(|b| b.name == WINGS[row * 2 - 2 + i]).expect("the one before") as Id, [x * BOX[0] * 0.40, 0.020, 0.030]) };
                for q in [-0.032f32, 0.032] { k.strand(&format!("tongs.{i}{row}{}", (q > 0.0) as u8), (from, [at[0], at[1], at[2] + q * 0.6], [x, 0.6, 0.0]), (me, [-x * BOX[0] * 0.40, 0.010, q], [-x, 0.6, 0.0]), 0.135, 3, 0.0062, 4, false, [0.35, 0.0, 0.0], z.steel); }
            }
        }
        // ---- and one more, behind all the others: narrow, lined, and it does not end in a handle
        k.part("last", [0.0, 0.0, -0.075], |k| {
            drawer(k, [0.105, 0.052, 0.105], 1.0, z);
            // (where something has lain for so long that the felt has kept its shape)
            k.cube([0.0, -0.0175, 0.0], [0.040, 0.003, 0.060], z.felt.lit(0.45));
        });
    });
}
/// The small one, that is laid on a sleeve: no larger than a matchbox, with a lid. It looks to +z as well.
fn slot(k: &mut Bench, z: &Dress) {
    let g = k.bone_r("slot", PEG, [0.0, 180.0, 0.0]);
    k.on(g, |k| {
        k.gut(&[(-0.030f32, -0.046f32), (-0.030, 0.046), (0.030, 0.046), (0.030, -0.046), (-0.030, -0.046)].map(|p| (Vec3::new(p.0, p.1, 0.004), 0.0062)), 5, z.brass);
        k.cube([0.0, 0.0, 0.0], [0.056, 0.088, 0.005], S::OIL);
        for y in [-0.058f32, 0.058] { k.gut(&[(Vec3::new(0.0, y * 0.85, 0.006), 0.0055), (Vec3::new(0.0, y * 1.15, -0.006), 0.002)], 4, z.brass); }
        k.part("slot.lid", [0.0, 0.046, 0.009], |k| { k.cube([0.0, -0.045, 0.0], [0.054, 0.086, 0.005], S::SHELL); k.tube([-0.024, 0.0, 0.0], [0.024, 0.0, 0.0], 0.0050, 6, z.brass); k.tube([0.0, -0.074, 0.002], [0.0, -0.074, 0.009], 0.0055, 6, z.brass); });
    });
}
/// A small drawer, open above: it hangs by its middle.
fn drawer(k: &mut Bench, d: P3, x: f32, z: &Dress) {
    let t = 0.0075;
    k.cube([0.0, -d[1] * 0.5 + t * 0.5, 0.0], [d[0], t, d[2]], z.wood);
    k.cube([0.0, -d[1] * 0.5 + t * 1.2, 0.0], [d[0] - t * 2.0, t * 0.6, d[2] - t * 2.0], z.felt);
    for q in [-1.0f32, 1.0] {
        k.cube([0.0, 0.0, q * (d[2] - t) * 0.5], [d[0], d[1], t], z.wood);
        k.cube([q * (d[0] - t) * 0.5, 0.0, 0.0], [t, d[1], d[2] - t * 2.0], z.wood);
    }
    // a knob, and a card with nothing on it
    k.tube([0.0, -0.002, d[2] * 0.5], [0.0, -0.002, d[2] * 0.5 + 0.012], 0.0085, 7, z.brass);
    k.cube([x * d[0] * 0.27, 0.006, d[2] * 0.5 + 0.002], [0.040, 0.018, 0.004], S::SHELL);
}
/// A tray with felt on it, on one leg, that runs back to the belt and tips.
fn table(k: &mut Bench, z: &Dress) {
    k.cube([TABLE[0], 0.012, 0.82], [0.10, 0.024, 1.42], S::STEEL);
    k.row([TABLE[0], 0.026, 0.16], [TABLE[0], 0.026, 1.48], 9, |k, _| { k.cube([0.0; 3], [0.15, 0.010, 0.030], S::IRON); });
    k.part("table", [TABLE[0], 0.0, TABLE[2]], |k| {
        k.loft(&[([0.0, 0.045, 0.0], [0.17, 0.20], 3.0), ([0.0, 0.11, 0.0], [0.12, 0.14], 2.6)], [0.0, 1.0, 0.0], 8, S::IRON);
        k.gut(&[(Vec3::new(0.0, 0.10, 0.0), 0.046), (Vec3::new(0.012, 0.36, 0.0), 0.026), (Vec3::new(-0.008, 0.66, 0.0), 0.024), (Vec3::new(0.0, 0.93, 0.0), 0.040)], 7, z.bone);
        k.part("tray", [0.0, TABLE[1] - 0.03, 0.0], |k| {
            k.cube([0.0, 0.008, 0.0], [0.46, 0.016, 0.34], z.wood);
            k.cube([0.0, 0.0165, 0.0], [0.42, 0.010, 0.30], z.felt);
            // (it is open towards the wall: that is where it all goes)
            k.cube([0.0, 0.028, -0.163], [0.46, 0.034, 0.014], z.brass);
            for x in [-0.223f32, 0.223] { k.cube([x, 0.028, 0.0], [0.014, 0.034, 0.34], z.brass); }
            k.tube([-0.10, -0.012, 0.0], [0.10, -0.012, 0.0], 0.022, 7, S::STEEL);
        });
    });
}

// ---- what it stands on

fn stand(k: &mut Bench, s: &Spec, z: &Dress) {
    // ---- a chest of drawers no larger than a hand, with a card on each
    k.stand([0.0, 0.0, 1.30], [1.70, 0.90, 0.46], z.box_).draw(F::Front, |t, d| {
        let (pale, dark) = if s.house == 1 { ([140, 150, 156, 255], [8, 8, 10, 255]) } else { ([206, 198, 168, 255], [20, 18, 14, 255]) };
        for v in (2..t.h - 3).step_by(5) { for u in (2..t.w - 5).step_by(7) {
            for a in 0..6 { t.lift(u + a, v, 1.2); t.put(u + a, v + 4, dark); }
            for b in 0..5 { t.put(u + 6, v + b, dark); }
            t.put(u + 1, v + 1, pale); t.put(u + 2, v + 1, pale);
            if d.chance(0.75) { t.put(u + 3, v + 3, if s.house == 1 { [170, 176, 180, 255] } else { [198, 158, 84, 255] }); } else { for a in 1..6 { for b in 1..4 { t.put(u + a, v + b, dark); } } }
        } }
    });
    k.cube([0.0, 0.915, 1.29], [1.78, 0.032, 0.52], z.wood);
    // one of them stands open, always the same
    k.part("own", [0.46, 0.55, 1.10], |k| { k.cube([0.0, 0.0, 0.0], [0.20, 0.13, 0.12], z.box_); k.cube([0.0, 0.045, -0.004], [0.17, 0.06, 0.10], S::OIL); k.tube([0.0, -0.01, -0.060], [0.0, -0.01, -0.082], 0.014, 7, z.brass); });
    // ---- the spine that has the rings in the middle, and two tusks that have them by the rim
    k.spine(&[[0.0, 0.92, 1.42], [0.0, 1.40, 1.44], [0.0, 1.95, 1.34], [0.0, 2.32, 1.20]], [0.0, 0.1, 1.0], 0.24, 0.17, z.bone);
    for x in [-1.0f32, 1.0] {
        k.gut(&[(Vec3::new(x * 1.20, 0.0, 1.38), 0.110), (Vec3::new(x * 1.28, 0.24, 1.38), 0.078), (Vec3::new(x * 1.46, 0.78, 1.30), 0.066), (Vec3::new(x * 1.36, 1.24, 1.16), 0.074), (Vec3::new(x * 1.05, 1.56, 1.06), 0.062), (Vec3::new(x * 0.86, 1.60, 1.02), 0.030)], 8, z.bone);
        k.gut(&[(Vec3::new(x * 1.26, 0.20, 1.31), 0.014), (Vec3::new(x * 1.52, 0.76, 1.22), 0.026), (Vec3::new(x * 1.40, 1.26, 1.08), 0.022), (Vec3::new(x * 1.06, 1.60, 1.00), 0.010)], 5, S::SINEW_DARK);
        // (a roller under the rim)
        k.tube([x * 0.80, 1.485, 0.93], [x * 0.80, 1.485, 1.09], 0.050, 9, S::STEEL);
        // what has been hung on them, and shut: nobody has the keys for those, not even it
        for (i, (q, y)) in [(1.47f32, 0.52f32), (1.51, 0.70), (1.47, 0.95), (1.42, 1.10)].into_iter().enumerate() {
            if (i + s.variant as usize + (x > 0.0) as usize) % 3 == 2 { continue; }
            let (at, r) = (Vec3::new(x * (q + 0.02), y - 0.10, 1.22 - 0.02 * i as f32), 0.040 + 0.008 * (i % 2) as f32);
            k.cube(at.into(), [r * 2.2, r * 1.9, r * 0.9], if i % 2 == 0 { z.brass } else { z.steel });
            k.gut(&(0..=5).map(|i| { let a = i as f32 / 5.0 * PI; (at + Vec3::new(a.cos() * r * 0.72, r * 0.8 + a.sin() * r * 1.05, 0.0), r * 0.17) }).collect::<Vec<_>>(), 4, z.steel);
            k.tube([at.x, at.y, at.z - r * 0.45], [at.x, at.y, at.z - r * 0.50], r * 0.22, 6, S::OIL);
        }
    }
    // (a rail with two hooks, for what is laid on them)
    k.tube([0.50, 1.235, 1.05], [0.98, 1.235, 1.05], 0.013, 6, z.brass);
    for x in [0.62f32, 0.86] { k.gut(&[(Vec3::new(x, 1.235, 1.05), 0.010), (Vec3::new(x, if x < 0.7 { 1.35 } else { 1.165 }, 1.035), 0.009), (Vec3::new(x, if x < 0.7 { 1.35 } else { 1.155 }, 0.995), 0.006)], 5, z.brass); }
    k.gut(&[(Vec3::new(0.74, 0.93, 1.12), 0.030), (Vec3::new(0.76, 1.10, 1.08), 0.018), (Vec3::new(0.74, 1.235, 1.05), 0.020)], 6, S::IRON);
    // ---- what turns the outermost ring, tooth by tooth: a small wheel, a pawl
    k.gut(&[(Vec3::new(-0.52, 0.93, 1.16), 0.040), (Vec3::new(-0.60, 1.10, 1.10), 0.026), (Vec3::new(-0.56, 1.21, 1.03), 0.030)], 6, S::IRON);
    k.part("pinion", [-0.56, 1.215, 1.00], |k| { k.gear([0.0; 3], [0.0, 0.0, 1.0], 0.082, 10, 0.024, 0.05, z.steel); });
    k.part("pawl", [-0.36, 1.10, 1.00], |k| { k.tube([0.0, 0.0, -0.03], [0.0, 0.0, 0.03], 0.018, 6, z.brass); k.gut(&[(Vec3::ZERO, 0.014), (Vec3::new(-0.05, 0.055, 0.0), 0.011), (Vec3::new(-0.115, 0.085, 0.0), 0.004)], 5, z.steel); });
    k.gut(&[(Vec3::new(-0.36, 0.93, 1.10), 0.030), (Vec3::new(-0.36, 1.09, 1.03), 0.020)], 6, S::IRON);
}

// ---- the keys

fn rings(k: &mut Bench, s: &Spec, z: &Dress) {
    let metals = if s.house == 1 { [z.steel, S::BLACK_IRON.lit(1.3), S::STEEL, S::BONE.lit(0.7)] } else { [z.brass, S::STEEL, S::COPPER_PIPE, S::IRON.lit(1.2)] };
    for (n, r) in RINGS.iter().enumerate() {
        let shapes: Vec<_> = (0..8).map(|i| k.cast(|k| key(k, r.long, i, false, metals[(i * 3 + n) % 4]))).collect();
        let behind: Vec<_> = (0..2).map(|i| k.cast(|k| { k.cube([0.0, r.long * 0.52, 0.0], [r.long * 0.06, r.long * 0.82, r.long * 0.04], metals[(i * 2 + n + 1) % 4]); k.cube([r.long * 0.07, r.long * 0.80, 0.0], [r.long * 0.12, r.long * 0.12, r.long * 0.03], metals[(i * 2 + n + 1) % 4]); })).collect();
        k.part(r.name, [HUB[0], HUB[1], HUB[2] + r.back], |k| {
            hoop(k, [0.0; 3], r.r, 0.024, 36, 5, S::IRON);
            hoop(k, [0.0, 0.0, 0.012], r.r - 0.055, 0.012, 30, 4, z.brass);
            for i in 0..r.keys {
                let a = i as f32 / r.keys as f32 * TAU;
                // (the few that it takes in its hand are parts of their own)
                let free = n == 0 && TAKEN.iter().any(|t| ((t.1 - a.to_degrees()).rem_euclid(360.0) + 180.0).rem_euclid(360.0) - 180.0 < 2.0 && ((t.1 - a.to_degrees()).rem_euclid(360.0) + 180.0).rem_euclid(360.0) - 180.0 > -2.0);
                let hang = |k: &mut Bench, c: &crate::kit::Cast, a: f32, out: f32, tip: f32, twist: f32| k.put(c, Affine3A::from_rotation_z(a - FRAC_PI_2) * Affine3A::from_translation(Vec3::new(0.0, r.r + out, 0.0)) * Affine3A::from_rotation_z(tip) * Affine3A::from_rotation_y(twist));
                let (tip, twist, which) = (k.dice.range(-0.07, 0.07), k.dice.range(-0.9, 0.9), k.dice.below(8));
                if !free { hang(k, &shapes[which], a, -0.030, tip, twist); }
                let (tip, twist) = (k.dice.range(-0.12, 0.12), k.dice.range(-1.2, 1.2));
                hang(k, &behind[i % 2], a + 0.5 / r.keys as f32 * TAU, -0.018, tip, twist);
            }
            // three spokes, thin as they can be
            for i in 0..3 { let a = i as f32 / 3.0 * TAU + 0.4 * n as f32; k.beam([a.cos() * 0.10, a.sin() * 0.10, 0.02], [a.cos() * r.r, a.sin() * r.r, 0.0], 0.018, 0.018, S::IRON); }
            k.tube([0.0, 0.0, -0.02], [0.0, 0.0, 0.05], 0.13 - 0.015 * n as f32, 12, S::IRON);
        });
    }
}
/// The keys that it takes in its hand, and the heap of those that did not fit.
fn keys(k: &mut Bench, s: &Spec, z: &Dress) {
    let ring = k.bones.iter().position(|b| b.name == RINGS[0].name).expect("the rings are made first") as Id;
    k.on(ring, |k| for (i, (n, deg)) in TAKEN.into_iter().enumerate() {
        let a = deg.to_radians();
        k.part_r(n, [a.cos() * (RINGS[0].r - 0.03), a.sin() * (RINGS[0].r - 0.03), 0.0], [0.0, 0.0, deg - 90.0], |k| key(k, 0.235, i + s.variant as usize, true, if i % 2 == 0 { z.brass } else { z.steel }));
    });
    let metals = [z.brass, S::STEEL, S::IRON, S::COPPER_PIPE];
    let one: Vec<_> = (0..6).map(|i| k.cast(|k| key(k, 0.17 + 0.02 * (i % 3) as f32, i, false, metals[i % 4]))).collect();
    k.lathe(HEAP, [0.0, 1.0, 0.0], &[[0.34, 0.0], [0.30, 0.05], [0.17, 0.11], [0.03, 0.14]], 10, S::IRON.into(crate::paint::DARK_RUST, 0.3, 2.0));
    k.part("heap", HEAP, |k| for i in 0..46 {
        let (a, u) = (k.dice.range(0.0, TAU), k.dice.f().sqrt());
        let r = u * 0.42;
        let q = Quat::from_rotation_y(k.dice.range(0.0, TAU)) * Quat::from_rotation_x(FRAC_PI_2 + k.dice.range(-0.35, 0.15));
        k.put(&one[i % 6], Affine3A::from_rotation_translation(q, Vec3::new(a.cos() * r, 0.022 + 0.135 * (1.0 - u * 0.95).max(0.0), a.sin() * r)));
    });
}

// ---- the face

fn face(k: &mut Bench, z: &Dress) {
    k.lathe([HUB[0], HUB[1], HUB[2] + 0.26], [0.0, 0.0, -1.0], &[[0.060, 0.0], [0.105, 0.04], [0.105, 0.24], [0.075, 0.29]], 10, S::IRON);
    k.part("face", FACE, |k| {
        // ---- the plate of a lock, as they were made for the doors of town halls
        let ring: Vec<[f32; 2]> = [(0.0f32, 0.31f32), (0.075, 0.245), (0.150, 0.225), (0.165, 0.130), (0.120, 0.060), (0.150, -0.030), (0.125, -0.150), (0.060, -0.195), (0.0, -0.290), (-0.060, -0.195), (-0.125, -0.150), (-0.150, -0.030), (-0.120, 0.060), (-0.165, 0.130), (-0.150, 0.225), (-0.075, 0.245)].iter().map(|p| [p.0, p.1]).collect();
        k.plate([0.0, 0.0, 0.0], &ring, 0.030, z.brass);
        k.loft(&[([0.0, 0.03, -0.010], [0.215, 0.330], 2.4), ([0.0, 0.03, -0.034], [0.165, 0.270], 2.3)], [0.0, 0.0, -1.0], 12, z.brass.lit(1.12));
        for (x, y) in [(0.0f32, 0.245f32), (0.128, 0.175), (-0.128, 0.175), (0.105, -0.115), (-0.105, -0.115), (0.0, -0.225)] { k.bolt([x, y, -0.016], [0.0, 0.0, -1.0], 0.013, z.steel); }
        // the hole: round above, and below as wide as a key's bit
        k.tube([0.0, 0.060, -0.030], [0.0, 0.060, -0.038], 0.058, 12, S::OIL);
        k.hull([[-0.046, -0.105, -0.039], [0.046, -0.105, -0.039], [0.046, -0.105, -0.030], [-0.046, -0.105, -0.030], [-0.026, 0.050, -0.039], [0.026, 0.050, -0.039], [0.026, 0.050, -0.030], [-0.026, 0.050, -0.030]], S::OIL);
        // what is in there: a light, that goes about in it, and looks at whoever stands before it
        k.part("iris", [0.0, 0.060, -0.041], |k| { k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.026, 0.0], [0.020, 0.005], [0.0, 0.007]], 9, z.lamp); k.lamp([0.0, 0.0, -0.10], z.light, 2.4); });
        // ---- two ears, of bone, each as long as a forearm
        for (n, x) in [("ear.l", -1.0f32), ("ear.r", 1.0)] {
            k.part(n, [x * 0.150, 0.030, 0.020], |k| {
                let p = |a: f32, b: f32, c: f32| Vec3::new(x * a, b, c);
                k.gut(&[(p(0.030, -0.170, -0.006), 0.018), (p(0.085, -0.195, -0.020), 0.026), (p(0.130, -0.120, -0.030), 0.024), (p(0.185, 0.020, -0.034), 0.026), (p(0.215, 0.170, -0.030), 0.030), (p(0.165, 0.275, -0.020), 0.032), (p(0.080, 0.255, -0.006), 0.026), (p(0.040, 0.150, -0.010), 0.018), (p(0.075, 0.060, -0.030), 0.012)], 7, z.bone);
                k.gut(&[(p(0.030, -0.080, -0.010), 0.016), (p(0.080, -0.090, -0.030), 0.018), (p(0.110, 0.000, -0.036), 0.017), (p(0.135, 0.110, -0.036), 0.018), (p(0.110, 0.190, -0.030), 0.014), (p(0.060, 0.170, -0.020), 0.006)], 6, z.bone.lit(0.88));
                k.loft(&[([x * 0.030, 0.02, 0.022], [0.10, 0.22], 2.2), ([x * 0.110, 0.05, 0.010], [0.12, 0.36], 2.2), ([x * 0.170, 0.08, 0.004], [0.03, 0.30], 2.2)], [x, 0.0, -0.15], 8, z.bone.lit(0.66));
                // (the canal: where the tube goes in)
                k.tube([x * 0.040, -0.010, -0.018], [x * 0.040, -0.010, -0.034], 0.022, 7, S::OIL);
                k.tube([x * 0.040, -0.010, -0.030], [x * 0.040, -0.010, -0.052], 0.012, 6, z.brass);
            });
        }
        // ---- the yoke of the tubes, under its chin
        k.gut(&[(Vec3::new(-0.050, -0.340, -0.060), 0.010), (Vec3::new(0.0, -0.375, -0.070), 0.014), (Vec3::new(0.050, -0.340, -0.060), 0.010)], 6, z.brass);
    });
    let f = k.bones.iter().rposition(|b| b.name == "face").expect("made just now") as Id;
    // (what it hangs on, and comes nearer by: as much of it as is wanted, the rest is wound up in the hub)
    let one = throat::vertebra(k, z.bone);
    let p = NECK / 9.0;
    let ids: Vec<Id> = (0..9).map(|i| { let b = k.free_bone(format!("neck.{i}")); k.on(b, |k| { k.put(&one, Affine3A::from_scale_rotation_translation(Vec3::new(0.105, p * 1.03, 0.105), Quat::from_rotation_y(PI), Vec3::ZERO)); k.tube([0.0, -p * 0.56, 0.0], [0.0, p * 0.56, 0.0], 0.030, 6, S::SINEW_DARK); }); b }).collect();
    k.joins.push(Join::Cord(Cord { links: ids, a: (crate::kit::BASE, Vec3::new(HUB[0], HUB[1], HUB[2] - 0.02), Vec3::NEG_Z), b: (f, Vec3::new(0.0, 0.0, 0.020), Vec3::Z), long: NECK, stiff: 0.8, hang: 0.0, chain: false, live: 0.002 }));
    for (i, (n, x)) in [("ear.l", -1.0f32), ("ear.r", 1.0)].into_iter().enumerate() {
        let e = k.bones.iter().rposition(|b| b.name == n).expect("made just now") as Id;
        k.strand(&format!("tube{i}"), (e, [x * 0.040, -0.010, -0.050], [0.0, -0.5, -1.0]), (f, [x * 0.050, -0.340, -0.060], [x * 0.7, 0.7, 0.0]), 0.42, 7, 0.0095, 6, true, [0.6, 0.6, 0.002], z.bone);
    }
}

// ---- the hands

/// An arm that is a spine, from a socket to a hand that is simply where it ought to be.
#[allow(clippy::too_many_arguments)]
fn spine(k: &mut Bench, name: &str, on: Id, foot: P3, out: P3, long: f32, links: usize, thick: [f32; 2], l3: f32, home: (P3, P3), m: Stuff, core: Stuff) -> Id {
    let f = k.on(on, |k| k.bone(&format!("{name}.foot"), foot));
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
        k.on(b, |k| { k.put(&one, Affine3A::from_scale_rotation_translation(Vec3::new(w, p * 1.03, w), Quat::from_rotation_y(PI), Vec3::ZERO)); k.tube([0.0, -p * 0.56, 0.0], [0.0, p * 0.56, 0.0], w * 0.25, 5, core); });
        b
    }).collect();
    k.joins.push(Join::Cord(Cord { links: ids, a: (f, Vec3::ZERO, out.into()), b: (hand, Vec3::Y * 0.02, Vec3::Y), long, stiff: 0.9, hang: 0.06, chain: false, live: 0.003 }));
    k.arms.push(Arm { name: name.into(), foot: f, upper, fore, wrist, tool: hand, lift: 0.0, lead: 0.0, l1: long * 0.5, l2: long * 0.5, l3, bend: 1.0, fingers: vec![], home: (home.0.into(), Vec3::from(home.1).normalize_or(Vec3::NEG_Y)), free: true });
    hand
}
fn hands(k: &mut Bench, z: &Dress) {
    for (side, (n, x)) in [("l", -1.0f32), ("r", 1.0)].into_iter().enumerate() {
        let sh = [x * SHOULDER[0], SHOULDER[1], SHOULDER[2]];
        // (a shoulder, on the tusk)
        k.lathe([sh[0], sh[1], sh[2] + 0.14], [x * 0.25, 0.0, -1.0], &[[0.070, 0.0], [0.115, 0.05], [0.120, 0.11], [0.085, 0.17], [0.050, 0.19]], 9, S::IRON);
        let home = Vec3::from(REST[side]) - Vec3::from(sh);
        let hand = spine(k, n, crate::kit::BASE, sh, [x * 0.80, 0.05, -0.60], ARM, LINKS, [0.120, 0.066], PICK, (home.into(), [-x * 0.35, -0.55, -0.75]), z.bone, S::SINEW_DARK);
        // ---- a palm like the lid of a watch, and five picks round it: a hook, a diamond, a rake, a ball, and the bent one that keeps the pressure
        let arm = k.arms.len() - 1;
        k.on(hand, |k| {
            k.lathe([0.0, 0.035, 0.0], [0.0, -1.0, 0.0], &[[0.022, 0.0], [0.046, 0.014], [0.054, 0.034], [0.048, 0.052], [0.020, 0.060]], 10, z.brass);
            for i in 0..5 {
                let q = i as f32 / 5.0 * 360.0 + 18.0;
                let (sn, c) = q.to_radians().sin_cos();
                let b = k.bone_r(&format!("{n}.f{i}"), [-sn * 0.040, -0.012, -c * 0.040], [0.0, q, 0.0]);
                let tip = k.on(b, |k| {
                    k.tube([-0.011, 0.0, 0.0], [0.011, 0.0, 0.0], 0.0095, 6, z.steel);
                    k.gut(&[(Vec3::ZERO, 0.0080), (Vec3::new(0.0, -0.045, -0.026), 0.0070), (Vec3::new(0.0, -0.092, -0.030), 0.0075)], 5, z.bone);
                    k.bone(&format!("{n}.f{i}a"), [0.0, -0.092, -0.030])
                });
                k.on(tip, |k| {
                    k.tube([-0.0085, 0.0, 0.0], [0.0085, 0.0, 0.0], 0.0078, 6, z.steel);
                    let e = Vec3::new(0.0, -0.112, 0.062);
                    match i {
                        0 => { k.gut(&[(Vec3::ZERO, 0.0058), (e * 0.6, 0.0044), (e, 0.0036), (e + Vec3::new(0.0, -0.010, -0.014), 0.0016)], 5, z.steel); }
                        1 => { k.gut(&[(Vec3::ZERO, 0.0058), (e * 0.7, 0.0040), (e * 0.86, 0.0085), (e, 0.0014)], 5, z.steel); }
                        2 => { k.gut(&[(Vec3::ZERO, 0.0056), (e * 0.55, 0.0044), (e * 0.70 + Vec3::Z * 0.006, 0.0040), (e * 0.80 - Vec3::Z * 0.006, 0.0040), (e * 0.90 + Vec3::Z * 0.006, 0.0036), (e, 0.0016)], 5, z.steel); }
                        3 => { k.gut(&[(Vec3::ZERO, 0.0056), (e * 0.90, 0.0036)], 5, z.steel); k.lathe((e * 0.86).into(), e.into(), &[[0.002, 0.0], [0.0085, 0.006], [0.0085, 0.012], [0.002, 0.018]], 6, z.brass); }
                        _ => { k.gut(&[(Vec3::ZERO, 0.0062), (e * 0.92, 0.0046), (e + Vec3::new(0.014, -0.002, 0.004), 0.0040), (e + Vec3::new(0.030, -0.004, 0.006), 0.0024)], 5, z.steel); }
                    }
                });
                k.arms[arm].fingers.push((b, 34.0, 0.0));
                k.arms[arm].fingers.push((tip, 12.0, 0.0));
            }
        });
    }
    // ---- the disc that it listens with: bone, thin as a biscuit, on a neck of small rings from under its chin
    let f = k.bones.iter().rposition(|b| b.name == "face").expect("made before") as Id;
    let hand = spine(k, "disc", f, [0.0, -0.380, -0.070], [0.0, -0.8, -0.55], 2.05, 19, [0.050, 0.038], 0.060, ([0.10, -0.86, -0.22], [0.0, -1.0, -0.25]), z.bone, z.brass);
    k.on(hand, |k| {
        k.lathe([0.0, 0.030, 0.0], [0.0, -1.0, 0.0], &[[0.012, 0.0], [0.020, 0.018], [0.014, 0.034], [0.030, 0.048], [0.058, 0.066], [0.060, 0.080]], 12, z.brass);
        k.tube([0.0, -0.048, 0.0], [0.0, -0.058, 0.0], 0.054, 12, if z.bone.polish > 0.2 { S::SHELL } else { S::BONE });
    });
    // ---- and a lamp on a neck, that looks over their shoulder
    let hand = spine(k, "lamp", crate::kit::BASE, [0.44, 3.20, 1.10], [0.25, 0.9, -0.55], 2.70, 18, [0.062, 0.040], 0.16, ([0.26, -0.18, -1.05], [-0.20, -0.95, -0.25]), z.brass, S::SINEW_DARK);
    k.gut(&[(Vec3::new(0.0, 2.36, 1.24), 0.034), (Vec3::new(0.10, 2.90, 1.30), 0.026), (Vec3::new(0.30, 3.14, 1.22), 0.024), (Vec3::new(0.44, 3.21, 1.10), 0.034)], 6, S::IRON);
    k.on(hand, |k| {
        k.lathe([0.0, 0.02, 0.0], [0.0, -1.0, 0.0], &[[0.018, 0.0], [0.034, 0.02], [0.046, 0.06], [0.100, 0.13], [0.106, 0.16]], 11, z.hood);
        k.tube([0.0, -0.100, 0.0], [0.0, -0.132, 0.0], 0.066, 10, z.lamp);
        k.lamp([0.0, -0.24, 0.0], z.light.map(|c| c * 1.15), 3.0);
    });
}
/// For when there is a queue.
fn prise(k: &mut Bench, z: &Dress) {
    k.lathe([PRISE[0], 0.0, PRISE[2]], [0.0, 1.0, 0.0], &[[0.24, 0.0], [0.25, 0.04], [0.14, 0.10], [0.085, 0.34], [0.080, 0.70], [0.125, 0.86], [0.130, 0.92]], 10, S::IRON);
    k.bare = true;
    let a = k.arm("bar", PRISE, [0.0, 0.0, 0.0], Size { upper: 0.98, fore: 0.96, heft: 0.105 }, Look::Mill, Tool::Bare(0.46));
    k.bare = false;
    k.at_home(a, [0.05, 1.02, 0.42], [-0.25, 0.92, -0.20]);
    let hand = k.arms[a].tool;
    k.on(hand, |k| {
        // a bar as long as a forearm, flat at the end, and a little bent; somebody has wound a rag round it
        k.gut(&[(Vec3::new(0.0, 0.02, 0.0), 0.020), (Vec3::new(0.0, -0.20, 0.0), 0.017), (Vec3::new(0.0, -0.36, 0.0), 0.016), (Vec3::new(0.0, -0.43, -0.010), 0.013)], 6, z.steel);
        k.hull([[-0.019, -0.470, -0.030], [0.019, -0.470, -0.030], [0.019, -0.470, -0.024], [-0.019, -0.470, -0.024], [-0.013, -0.420, -0.020], [0.013, -0.420, -0.020], [0.013, -0.420, 0.004], [-0.013, -0.420, 0.004]], z.steel);
        for i in 0..4 { let y = -0.06 - 0.032 * i as f32; k.tube([0.0, y, 0.0], [0.0, y - 0.026, 0.0], 0.027 + 0.003 * (i % 2) as f32, 7, S::HIDE); }
    });
}
