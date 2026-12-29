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
use glam::{Affine3A, Quat};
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
const RINGS: [Ring; 3] = [Ring { name: "ring0", r: 1.15, keys: 60, long: 0.275, back: 0.0 }, Ring { name: "ring1", r: 0.83, keys: 48, long: 0.225, back: 0.07 }, Ring { name: "ring2", r: 0.56, keys: 36, long: 0.175, back: 0.14 }];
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
const BOX: P3 = [0.196, 0.058, 0.115];
const SPREAD: [P3; 3] = [[0.212, -0.078, 0.075], [0.405, 0.018, 0.110], [0.590, 0.142, 0.125]];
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
        // (what is small is all edge, and would be nothing but verdigris)
        brass: if black { throat::clean(S::STEEL, 0.02) } else { throat::clean(S::BRASS, 0.05).lit(1.12) },
        steel: if black { S::STEEL.lit(1.2) } else { throat::clean(S::STEEL, 0.03) },
        box_,
        felt: S::HIDE.dyed([0x2E4A38, 0x4A2A2E, 0x2C3448][s.variant as usize % 3], 0.9).lit(if black { 0.75 } else { 0.95 }).polish(0.0),
        wood: if black { S::BLACK_IRON.lit(1.7) } else { S::HIDE.dyed(0xB07A48, 0.45).lit(1.30) },
        lamp: if black { S::LAMP_COLD } else { S::LAMP_AMBER },
        light: if black { [0.62, 0.82, 1.0] } else { [1.0, 0.80, 0.50] },
        hood: if black { throat::clean(S::PLATE_DARK, 0.02) } else { throat::clean(S::ENAMEL_GREEN, 0.03).lit(1.15) },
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
        k.part("seam", [0.0, 0.0, 0.024], |k| { k.cube([0.0; 3], [0.0045, h * 1.9, 0.004], z.lamp); k.cube([0.0, 0.0, 0.0], [w * 1.8, 0.0040, 0.004], z.lamp); k.lamp([0.0, 0.0, 0.14], z.light.map(|c| c * 0.32), 0.7); });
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
    k.spine(&[[0.0, 0.92, 1.36], [0.0, 1.40, 1.36], [0.0, 1.95, 1.30], [0.0, 2.32, 1.20]], [0.0, 0.1, 1.0], 0.22, 0.17, z.bone);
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
    let metals = if s.house == 1 { [z.steel, S::IRON.lit(1.3), throat::clean(S::STEEL, 0.05), throat::clean(S::BONE, 0.05).lit(0.8)] } else { [z.brass, throat::clean(S::STEEL, 0.05), throat::clean(S::BRASS, 0.16), throat::clean(S::COPPER, 0.10)] };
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
        let r = u * 0.36;
        let q = Quat::from_rotation_y(k.dice.range(0.0, TAU)) * Quat::from_rotation_x(FRAC_PI_2 + k.dice.range(-0.35, 0.15));
        k.put(&one[i % 6], Affine3A::from_rotation_translation(q, Vec3::new(a.cos() * r, 0.020 + 0.125 * (1.0 - u).max(0.0), a.sin() * r)));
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
        k.lamp([0.0, -0.26, 0.0], z.light.map(|c| c * 0.70), 2.4);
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

// ------------------------------------------------------------------------------------------------ what it does by itself

/// How long it is about one thing when nobody is there.
const ACT: f32 = 22.0;
/// Which of its lamps is on that part.
fn light(rig: &Rig, part: &str) -> usize { let b = rig.bone(part); rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0) }

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, [[-1.2, 0.9, -1.9], [1.2, 2.3, -1.1]]);
    idle::acts(rig, spec, p, n, "locks", ACT, &|s, i| act(s, rig, i));
    idle::notices(rig, spec, p, n, "locks", &|s| notice(s, rig));
    plate::habit(rig, p, n);
    let b = |q: &str| rig.bone(q);
    // ---- what is behind the doors is only there while they are on somebody
    if n.t.is_none() {
        for q in WINGS.into_iter().chain(["last", "seam"]) { p.grow[b(q) as usize] = Vec3::splat(GONE); }
        p.lamp[light(rig, "seam")] = 0.0;
    }
    p.cords[rig.cord("neck")].long = Some(0.18);
    let much = 0.55 + 0.75 * (n.state / 300.0).clamp(0.0, 1.0).sqrt();
    p.grow[b("heap") as usize] *= Vec3::new(1.0, much, 1.0);
    // ---- the rings are never quite at rest against each other; the light in the hole goes about; an ear turns after every step in the hall
    let (s, own) = (n.seed as u64, idle(n));
    for (i, r) in RINGS.iter().enumerate() { p.turn(b(r.name), Vec3::Z, stir(n.run * 0.16, s ^ (i as u64 * 7 + 1)) * [1.6, 2.4, 3.2][i]); }
    p.slide(b("iris"), Vec3::new(stir(n.run * 0.7, s ^ 21) * 0.022, stir(n.run * 0.6, s ^ 23) * 0.014, 0.0) * own);
    for (i, q) in ["ear.l", "ear.r"].into_iter().enumerate() {
        let x = [-1.0f32, 1.0][i];
        let twitch = throat::soft((stir(n.run * 0.9, s ^ (31 + i as u64)) - 0.45) * 5.0);
        p.turn(b(q), Vec3::Y, x * (6.0 * stir(n.run * 0.25, s ^ (41 + i as u64)) - 16.0 * twitch));
    }
    let i = light(rig, "iris");
    p.lamp[i] *= 0.88 + 0.12 * stir(n.clock * 3.0, s ^ 5);
}

/// The fingers of one of its hands play by themselves, one after another, as somebody's do who waits.
fn plays(s: &mut Score, rig: &Rig, hand: &str, t: f32, until: f32) {
    let mut t = t;
    while t < until {
        let i = s.dice.below(5);
        let (b, a) = (rig.bone(&format!("{hand}.f{i}")), rig.bone(&format!("{hand}.f{i}a")));
        let far = s.dice.range(10.0, 30.0);
        s.go(b, Dof::RX, t, 0.12, far, Ease::Out);
        s.go(a, Dof::RX, t, 0.12, -far * 0.8, Ease::Out);
        s.go(b, Dof::RX, t + 0.16, 0.16, 0.0, Ease::Soft);
        s.go(a, Dof::RX, t + 0.16, 0.16, 0.0, Ease::Soft);
        t += s.dice.range(0.16, 0.40);
    }
}
/// One of the rings goes round to there, tooth by tooth, and is heard doing it. Says when it stands.
fn ring(s: &mut Score, rig: &Rig, i: usize, t: f32, long: f32, to: f32) -> f32 {
    let b = rig.bone(RINGS[i].name);
    let was = s.now(b, Dof::RZ, t);
    let n = ((to - was).abs() / 12.0).round().clamp(1.0, 14.0);
    for q in 0..n as i32 { s.sound(t + long * (q as f32 + 0.35) / n, "arm.mill.pawl", Spot::on(b, [0.0, -RINGS[i].r, 0.0]), 0.28, [1.0, 1.25, 1.5][i]); }
    if i == 0 {
        s.go(rig.bone("pinion"), Dof::RZ, t, long, -(to - was) * RINGS[0].r / 0.082, Ease::Notch(n as u8));
        for q in 0..n as i32 { let q = t + long * q as f32 / n; s.go(rig.bone("pawl"), Dof::RZ, q, long / n * 0.3, 14.0, Ease::Out); s.go(rig.bone("pawl"), Dof::RZ, q + long / n * 0.35, long / n * 0.2, 0.0, Ease::Hit); }
    }
    if n > 2.0 { s.hum(t, long, "arm.on.mill.keys", Spot::on(b, [0.0; 3]), 0.30 + 0.03 * n, [0.85, 1.0, 1.2][i]); }
    s.go(b, Dof::RZ, t, long, to, Ease::Notch(n as u8))
}

/// One of the things it does when there is nothing to do.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let (mut l, mut r, mut disc, mut lamp) = (s.hand(rig.arm("l")), s.hand(rig.arm("r")), s.hand(rig.arm("disc")), s.hand(rig.arm("lamp")));
    let b = |q: &str| rig.bone(q);
    let face = b("face");
    match (i * 5 + s.dice.below(2) as u64 * 3) % 6 {
        0 => {
            // ---- it plays with its own rings, as others do with a coin: each goes round to a place, and it listens whether it is the place
            let mut t = 0.8;
            for q in 0..6 {
                let i = [0usize, 2, 1, 0, 1, 2][q];
                let to = s.dice.range(24.0, 74.0) * s.dice.sign();
                t = ring(s, rig, i, t, 1.0 + 0.4 * (q % 2) as f32, to);
                for (e, x) in [("ear.l", -1.0f32), ("ear.r", 1.0)] { s.go(b(e), Dof::RY, t, 0.12, -x * 24.0, Ease::Snap); s.go(b(e), Dof::RY, t + 0.7, 0.4, 0.0, Ease::Soft); }
                s.lamp(light(rig, "iris"), t, 0.08, 1.7);
                s.lamp(light(rig, "iris"), t + 0.3, 0.5, 1.0);
                t += s.dice.range(0.7, 1.3);
            }
            for i in 0..3 { ring(s, rig, i, t + 0.2 * i as f32, 1.4, 0.0); }
            plays(s, rig, "l", 2.0, 8.0);
            plays(s, rig, "r", 6.0, 12.0);
        }
        1 => {
            // ---- a key is taken down, held to the light, breathed on, rubbed, and hung where it was
            let q = b(TAKEN[0].0);
            r.t = 0.8;
            s.point(&r, Way::dir([0.35, 0.0, 0.9]), 0.8);
            s.over(&mut r, Spot::On(q, Vec3::new(0.0, 0.03, -0.10)), 1.5, Ease::Soft, [0.25, 0.0, -0.15]);
            s.to(&mut r, Spot::On(q, Vec3::new(0.0, 0.03, 0.0)), 0.3, Ease::Soft);
            s.open(&r, 0.1, 0.2, Ease::Snap);
            let hold = Spot::On(rig.arms[r.arm].tool, Vec3::new(0.0, -PICK + 0.02, 0.0));
            s.rides(rig, q, r.t + 0.1, 0.10, hold, Quat::from_rotation_x(PI), Ease::Soft, [0.0; 3]);
            s.wait(&mut r, 0.3);
            s.sound(r.t, "arm.mill.key", hold, 0.35, 1.2);
            let c = Vec3::new(0.52, 1.95, 0.02);
            s.point(&r, Way::dir([-0.4, 0.75, -0.3]), 0.9);
            s.to(&mut r, Spot::At(c), 1.4, Ease::Soft);
            lamp.t = 2.6;
            s.point(&lamp, Way::To(Spot::At(c + Vec3::new(-0.05, 0.10, 0.0))), 0.8);
            s.to(&mut lamp, Spot::At(c + Vec3::new(0.14, 0.55, -0.12)), 1.3, Ease::Soft);
            s.go(face, Dof::RX, 3.0, 0.8, -18.0, Ease::Soft);
            s.go(face, Dof::RY, 3.0, 0.8, -30.0, Ease::Soft);
            for d in [70.0f32, -50.0, 120.0] { s.roll(&r, d, 0.8, Ease::Soft); s.wait(&mut r, 1.0); }
            // the other hand rubs it
            l.t = r.t - 2.6;
            s.point(&l, Way::dir([0.8, 0.1, 0.2]), 0.8);
            s.over(&mut l, Spot::At(c + Vec3::new(-0.10, 0.10, -0.02)), 1.2, Ease::Soft, [0.0, 0.15, -0.35]);
            for n in 0..5 { s.to(&mut l, Spot::At(c + Vec3::new(-0.06, if n % 2 == 0 { 0.17 } else { 0.05 }, -0.02)), 0.24, Ease::Soft); s.sound(l.t, "arm.mill.wipe", Spot::At(c), 0.22, 1.3); }
            s.home(&mut l, 1.6);
            s.roll(&r, 0.0, 0.6, Ease::Soft);
            let ring0 = Spot::On(q, Vec3::ZERO);
            let _ = ring0;
            let a = TAKEN[0].1.to_radians();
            let at = Vec3::new(HUB[0] + a.cos() * (RINGS[0].r - 0.03), HUB[1] + a.sin() * (RINGS[0].r - 0.03) + 0.0, HUB[2]);
            s.point(&r, Way::dir([0.35, 0.0, 0.9]), 0.8);
            s.over(&mut r, Spot::At(at + Vec3::new(0.02, 0.0, -0.05)), 1.4, Ease::Soft, [0.25, 0.0, -0.15]);
            s.returns(rig, q, r.t - 0.12, 0.16, Ease::Soft, [0.0; 3]);
            s.open(&r, 0.8, 0.2, Ease::Out);
            s.sound(r.t, "arm.mill.hook", Spot::At(at), 0.3, 1.5);
            s.wait(&mut r, 0.3);
            s.home(&mut r, 1.4);
            s.go(face, Dof::RX, r.t - 1.5, 0.9, 0.0, Ease::Soft);
            s.go(face, Dof::RY, r.t - 1.5, 0.9, 0.0, Ease::Soft);
            s.home(&mut lamp, 1.6);
        }
        2 => {
            // ---- it has never been able to leave it alone: a pick goes into its own keyhole, and is turned; and for a moment nobody is there
            l.t = 1.0;
            let hole = Spot::On(face, Vec3::new(0.0, 0.02, -0.04));
            s.point(&l, Way::With(face, Vec3::new(0.15, 0.10, 1.0)), 1.0);
            s.over(&mut l, Spot::On(face, Vec3::new(-0.05, 0.0, -0.30)), 1.8, Ease::Stalk, [-0.3, 0.1, -0.3]);
            s.open(&l, 0.12, 0.5, Ease::Soft);
            s.to(&mut l, Spot::On(face, Vec3::new(0.0, 0.02, -0.075)), 0.9, Ease::Stalk);
            for d in [12.0f32, -9.0, 16.0, 30.0] { s.roll(&l, d, 0.35, Ease::Soft); s.wait(&mut l, 0.55); s.sound(l.t, "arm.mill.points", hole, 0.3, 1.3); }
            s.roll(&l, 95.0, 0.5, Ease::Hit);
            s.wait(&mut l, 0.45);
            s.sound(l.t, "arm.mill.keyturn", hole, 0.5, 0.9);
            let i = light(rig, "iris");
            s.lamp(i, l.t, 0.08, 0.0);
            s.go(b("iris"), Dof::Size, l.t, 0.10, -1.0, Ease::Line);
            for (e, x) in [("ear.l", -1.0f32), ("ear.r", 1.0)] { s.go(b(e), Dof::RY, l.t, 0.5, x * 30.0, Ease::Soft); }
            s.go(face, Dof::RX, l.t, 0.6, -16.0, Ease::Soft);
            for q in 0..3 { ring(s, rig, q, l.t + 0.1, 1.6, [-20.0, 28.0, -36.0][q]); }
            s.wait(&mut l, 2.6);
            s.roll(&l, 0.0, 0.4, Ease::Hit);
            s.wait(&mut l, 0.4);
            s.sound(l.t, "arm.mill.keyturn", hole, 0.5, 1.1);
            s.lamp(i, l.t, 0.06, 2.0);
            s.lamp(i, l.t + 0.3, 0.6, 1.0);
            s.go(b("iris"), Dof::Size, l.t, 0.06, 0.0, Ease::Line);
            for e in ["ear.l", "ear.r"] { s.go(b(e), Dof::RY, l.t, 0.14, 0.0, Ease::Snap); }
            s.go(face, Dof::RX, l.t, 0.18, 0.0, Ease::Snap);
            for q in 0..3 { ring(s, rig, q, l.t + 0.6, 1.4, 0.0); }
            s.to(&mut l, Spot::On(face, Vec3::new(-0.10, -0.05, -0.32)), 0.25, Ease::Out);
            s.home(&mut l, 1.8);
        }
        3 => {
            // ---- it listens at its own chest of drawers. One of them is not as it was
            let own = b("own");
            disc.t = 0.8;
            let c = Vec3::new(-0.42, 0.62, 1.06);
            s.point(&disc, Way::dir([0.0, 0.0, 1.0]), 0.8);
            for (n, o) in [[0.0f32, 0.0f32], [0.22, 0.10], [0.44, -0.06], [0.80, 0.02]].into_iter().enumerate() {
                let q = c + Vec3::new(o[0], o[1], 0.0);
                s.over(&mut disc, Spot::At(q - Vec3::Z * 0.10), if n == 0 { 1.5 } else { 0.5 }, Ease::Soft, [0.0, 0.0, -0.05]);
                s.to(&mut disc, Spot::At(q - Vec3::Z * 0.005), 0.25, Ease::Soft);
                s.sound(disc.t, "arm.mill.tap", Spot::At(q), 0.2, 1.2);
                s.wait(&mut disc, 0.9);
            }
            s.go(face, Dof::RX, 1.0, 1.0, -30.0, Ease::Soft);
            s.go(face, Dof::RY, 1.0, 1.0, 18.0, Ease::Soft);
            s.go(face, Dof::RY, 5.0, 1.4, -24.0, Ease::Soft);
            let t = disc.t;
            // out it comes, all by itself; and is looked into; and is shut again with one pick
            s.go(own, Dof::Z, t, 0.10, -0.14, Ease::Snap);
            s.sound(t, "arm.mill.drawer", Spot::on(own, [0.0; 3]), 0.5, 1.1);
            s.to(&mut disc, Spot::At(c + Vec3::new(0.80, 0.25, -0.40)), 0.16, Ease::Snap);
            for (e, x) in [("ear.l", -1.0f32), ("ear.r", 1.0)] { s.go(b(e), Dof::RY, t, 0.1, -x * 26.0, Ease::Snap); s.go(b(e), Dof::RY, t + 1.6, 0.6, 0.0, Ease::Soft); }
            r.t = t + 0.6;
            s.point(&r, Way::dir([-0.2, -0.75, 0.4]), 0.6);
            s.open(&r, 0.25, 0.4, Ease::Soft);
            s.over(&mut r, Spot::on(own, [0.02, 0.22, -0.02]), 1.2, Ease::Stalk, [0.1, 0.1, -0.2]);
            s.to(&mut r, Spot::on(own, [0.0, 0.08, 0.0]), 0.5, Ease::Stalk);
            s.wait(&mut r, 0.8);
            s.to(&mut r, Spot::on(own, [0.02, 0.18, -0.12]), 0.4, Ease::Out);
            s.point(&r, Way::dir([0.0, -0.1, 1.0]), 0.3);
            s.to(&mut r, Spot::on(own, [0.0, 0.0, -0.085]), 0.35, Ease::Soft);
            s.go(own, Dof::Z, r.t, 0.30, 0.0, Ease::Hit);
            s.wait(&mut r, 0.3);
            s.sound(r.t, "arm.mill.drawer", Spot::on(own, [0.0; 3]), 0.45, 0.85);
            s.home(&mut r, 1.6);
            s.home(&mut disc, 1.6);
            s.go(face, Dof::RX, r.t - 1.2, 1.0, 0.0, Ease::Soft);
            s.go(face, Dof::RY, r.t - 1.2, 1.0, 0.0, Ease::Soft);
        }
        4 => {
            // ---- the picks are whetted, each on the one of the other hand; and then all ten are held up to see whether they are all there
            for (h, x) in [(&mut l, -1.0f32), (&mut r, 1.0)] {
                h.t = 0.7;
                s.point(h, Way::dir([-x * 0.85, 0.15, -0.25]), 0.9);
                s.open(h, 0.55, 0.6, Ease::Soft);
                s.to(h, Spot::at([x * 0.10, 1.62, -0.08]), 1.4, Ease::Soft);
            }
            s.go(face, Dof::RX, 1.0, 1.0, -26.0, Ease::Soft);
            for n in 0..9 {
                let one = s.dice.range(0.28, 0.42);
                let y = 1.62 + 0.03 * (n % 3) as f32;
                s.to(&mut l, Spot::at([-0.03, y + 0.05, -0.08]), one, Ease::Soft);
                s.to(&mut r, Spot::at([0.03, y - 0.05, -0.08]), one, Ease::Soft);
                s.sound(l.t, "arm.mill.snick", Spot::at([0.0, y, -0.08]), 0.3, 1.0 + 0.05 * n as f32);
                s.to(&mut l, Spot::at([-0.06, y - 0.05, -0.08]), one, Ease::Soft);
                s.to(&mut r, Spot::at([0.06, y + 0.05, -0.08]), one, Ease::Soft);
            }
            for (h, x) in [(&mut l, -1.0f32), (&mut r, 1.0)] { s.point(h, Way::dir([-x * 0.1, 0.9, -0.35]), 0.7); s.open(h, 1.0, 0.6, Ease::Soft); s.to(h, Spot::at([x * 0.34, 1.98, -0.05]), 0.9, Ease::Soft); }
            let t = l.t;
            for n in 0..10 {
                let (hand, i) = if n < 5 { ("l", n) } else { ("r", 9 - n) };
                let q = b(&format!("{hand}.f{i}"));
                s.go(q, Dof::RX, t + 0.42 * n as f32, 0.10, -26.0, Ease::Out);
                s.go(q, Dof::RX, t + 0.42 * n as f32 + 0.14, 0.2, 0.0, Ease::Soft);
                s.sound(t + 0.42 * n as f32 + 0.05, "arm.mill.tic", Spot::on(q, [0.0; 3]), 0.0, 1.0);
                s.sound(t + 0.42 * n as f32 + 0.05, "arm.mill.points", Spot::on(q, [0.0; 3]), 0.25, 1.0 + 0.06 * n as f32);
            }
            s.go(face, Dof::RY, t, 2.1, -14.0, Ease::Line);
            s.go(face, Dof::RY, t + 2.1, 2.1, 14.0, Ease::Line);
            for h in [&mut l, &mut r] { h.t = t + 4.6; s.open(h, 0.4, 0.6, Ease::Soft); s.home(h, 1.6); }
            s.go(face, Dof::RY, t + 4.6, 0.9, 0.0, Ease::Soft);
            s.go(face, Dof::RX, t + 4.6, 0.9, 0.0, Ease::Soft);
        }
        _ => {
            // ---- it nods off: the face sinks, the light goes small; the rings run down against each other. A key falls. It has only shut its eye for a moment
            let i = light(rig, "iris");
            s.go(face, Dof::RX, 0.8, 5.0, -34.0, Ease::Soft);
            s.go(b("iris"), Dof::Size, 1.5, 5.0, -0.65, Ease::Soft);
            s.lamp(i, 1.5, 5.0, 0.25);
            for (e, x) in [("ear.l", -1.0f32), ("ear.r", 1.0)] { s.go(b(e), Dof::RY, 2.0, 4.0, x * 26.0, Ease::Soft); }
            for q in 0..3 { s.go(b(RINGS[q].name), Dof::RZ, 2.0, 9.0, [9.0, -14.0, 18.0][q], Ease::Soft); }
            for (h, x) in [(&mut l, -1.0f32), (&mut r, 1.0)] { h.t = 1.6; s.to(h, Spot::at([x * 0.80, 1.02, 0.10]), 5.0, Ease::Soft); }
            plays(s, rig, "r", 6.0, 9.0);
            let q = b(TAKEN[4].0);
            let t = 12.6 + s.dice.range(0.0, 1.5);
            let a = TAKEN[4].1.to_radians();
            let from = Vec3::new(HUB[0] + a.cos() * RINGS[0].r, 0.94, 1.02);
            let e = s.rides(rig, q, t, 0.42, Spot::At(from), Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_z(0.6), Ease::Drop, [0.0; 3]);
            s.sound(e, "arm.mill.key", Spot::At(from), 0.7, 1.0);
            let e = s.rides(rig, q, e, 0.20, Spot::At(from + Vec3::new(0.04, 0.0, -0.05)), Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_z(1.2), Ease::Line, [0.0, 0.06, 0.0]);
            s.go(face, Dof::RX, t + 0.43, 0.12, 8.0, Ease::Snap);
            s.go(b("iris"), Dof::Size, t + 0.43, 0.05, 0.3, Ease::Snap);
            s.go(b("iris"), Dof::Size, t + 1.6, 0.6, 0.0, Ease::Soft);
            s.lamp(i, t + 0.43, 0.05, 2.0);
            s.lamp(i, t + 1.6, 0.8, 1.0);
            for (n, x) in [("ear.l", -1.0f32), ("ear.r", 1.0)] { s.go(b(n), Dof::RY, t + 0.42, 0.08, -x * 22.0, Ease::Snap); s.go(b(n), Dof::RY, t + 2.4, 0.8, 0.0, Ease::Soft); }
            r.t = t + 0.9;
            s.point(&r, Way::dir([-0.1, -0.95, 0.2]), 0.6);
            s.to(&mut r, Spot::At(from + Vec3::new(0.04, 0.20, -0.05)), 0.9, Ease::Stalk);
            s.to(&mut r, Spot::At(from + Vec3::new(0.04, 0.02, -0.05)), 0.3, Ease::Soft);
            let hold = Spot::On(rig.arms[r.arm].tool, Vec3::new(0.0, -PICK + 0.02, 0.0));
            s.rides(rig, q, r.t.max(e), 0.10, hold, Quat::from_rotation_x(PI), Ease::Soft, [0.0; 3]);
            s.wait(&mut r, 0.3);
            for n in 0..3 { s.go(b(RINGS[n].name), Dof::RZ, t + 0.8, 1.0, 0.0, Ease::Soft); }
            let at = Vec3::new(HUB[0] + a.cos() * (RINGS[0].r - 0.03), HUB[1] + a.sin() * (RINGS[0].r - 0.03), HUB[2]);
            s.point(&r, Way::dir([0.2, 0.2, 0.9]), 0.8);
            s.to(&mut r, Spot::At(at + Vec3::new(0.0, 0.0, -0.06)), 1.3, Ease::Soft);
            s.returns(rig, q, r.t - 0.10, 0.16, Ease::Soft, [0.0; 3]);
            s.wait(&mut r, 0.2);
            s.go(face, Dof::RX, r.t, 0.8, 0.0, Ease::Soft);
            s.home(&mut r, 1.3);
            l.t = l.t.max(t + 1.4);
            s.home(&mut l, 1.5);
        }
    }
}

/// Somebody has come near. The hole looks at them, and the light in it grows small, as it does when one looks into something; the disc is held out, a little to the left. The rings go round and
/// stop. It has the key to their house. It holds it up for them to see, and turns it once, in the air.
fn notice(s: &mut Score, rig: &Rig) {
    let you = rig.bone("you");
    let on = |p: P3| Spot::On(you, p.into());
    let b = |q: &str| rig.bone(q);
    let (mut l, mut r, mut disc, mut lamp) = (s.hand(rig.arm("l")), s.hand(rig.arm("r")), s.hand(rig.arm("disc")), s.hand(rig.arm("lamp")));
    s.heeds(b("face"), 0.05, 0.30, Some(on([0.0; 3])), 40.0, 14.0);
    s.go(b("iris"), Dof::Size, 0.1, 0.25, 0.45, Ease::Snap);
    s.go(b("iris"), Dof::Size, 0.9, 0.8, -0.30, Ease::Soft);
    s.pays(rig, rig.cord("neck"), 0.4, 1.0, 0.42, Ease::Soft);
    s.go(b("face"), Dof::Z, 0.4, 1.0, -0.20, Ease::Stalk);
    lamp.t = 0.3;
    s.point(&lamp, Way::To(on([0.0, -0.3, 0.0])), 0.5);
    s.to(&mut lamp, Spot::at([0.62, 2.62, -0.55]), 0.8, Ease::Stalk);
    disc.t = 0.9;
    s.point(&disc, Way::To(on([-0.05, -0.32, 0.0])), 0.6);
    s.to(&mut disc, Spot::at([-0.18, 1.62, -0.85]), 1.2, Ease::Stalk);
    s.wait(&mut disc, 1.0);
    // ---- there. The rings know
    let t = ring(s, rig, 0, 2.6, 1.1, -TAKEN[0].1 - 360.0 / RINGS[0].keys as f32 * 6.0);
    ring(s, rig, 1, 2.6, 0.9, 42.0);
    ring(s, rig, 2, 2.8, 0.9, -40.0);
    let t = ring(s, rig, 0, t + 0.2, 0.7, -TAKEN[0].1);
    let q = b(TAKEN[0].0);
    r.t = 2.2;
    s.point(&r, Way::dir([0.35, 0.0, 0.9]), 0.8);
    s.over(&mut r, Spot::at([HUB[0] + RINGS[0].r, HUB[1], HUB[2] - 0.14]), 1.5, Ease::Soft, [0.25, 0.0, -0.15]);
    r.t = r.t.max(t);
    s.to(&mut r, Spot::at([HUB[0] + RINGS[0].r, HUB[1], HUB[2] - 0.02]), 0.25, Ease::Soft);
    s.open(&r, 0.1, 0.2, Ease::Snap);
    s.rides(rig, q, r.t + 0.08, 0.12, Spot::On(rig.arms[r.arm].tool, Vec3::new(0.0, -PICK + 0.02, 0.0)), Quat::from_rotation_x(PI), Ease::Soft, [0.0; 3]);
    s.wait(&mut r, 0.3);
    s.sound(r.t, "arm.mill.key", Spot::On(q, Vec3::ZERO), 0.5, 1.1);
    s.point(&r, Way::To(on([0.0, -0.25, 0.0])), 0.9);
    s.over(&mut r, Spot::at([0.42, 1.72, -1.00]), 1.5, Ease::Stalk, [0.30, 0.0, -0.1]);
    s.wait(&mut r, 0.9);
    s.roll(&r, 180.0, 0.7, Ease::Hit);
    s.wait(&mut r, 0.7);
    s.sound(r.t, "arm.mill.keyturn", Spot::On(q, Vec3::ZERO), 0.6, 1.0);
    s.lamp(light(rig, "iris"), r.t, 0.06, 1.9);
    s.lamp(light(rig, "iris"), r.t + 0.3, 0.8, 1.0);
    // ---- the other hand waits, and drums a little on nothing
    l.t = 1.4;
    s.point(&l, Way::To(on([-0.2, -0.5, 0.0])), 0.7);
    s.to(&mut l, Spot::at([-0.66, 1.42, -0.62]), 1.1, Ease::Stalk);
    plays(s, rig, "l", 3.0, 26.0);
    let mut t = r.t + 1.5;
    while t < 25.0 {
        let d = s.dice.range(120.0, 240.0);
        s.roll(&Hand { t, ..r }, d, 0.5, Ease::Soft);
        let c = [0.42 + s.dice.range(-0.05, 0.05), 1.72 + s.dice.range(-0.05, 0.05), -1.0];
        r.t = t;
        s.to(&mut r, Spot::at(c), 0.8, Ease::Soft);
        t += s.dice.range(1.6, 3.2);
    }
    s.end(28.0);
}

// ------------------------------------------------------------------------------------------------ what it does with them

/// Where somebody has a thing that they have hidden.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Nook {
    /// in one of the drawers to either side
    Wing(usize),
    /// in the one behind all the others
    Last,
    /// under a sleeve: their left or right
    Sleeve(usize),
    /// sewn in at the collar
    Lining,
    /// in the shut hand
    Fist(usize),
    /// behind their back, where one holds what is too large to be hidden
    Behind(usize),
}
#[derive(Clone, Copy, Debug)]
struct Hid {
    i: u8,
    sort: u8,
    at: Nook,
    /// how it lies on its flattest side, how high its middle is then, how far it goes to the side
    lies: Quat,
    half: f32,
    wide: f32,
    /// how high it is as it stands
    high: f32,
    big: bool,
}

struct Smith<'a> {
    rig: &'a Rig,
    j: &'a Job,
    p: Plate,
    k: f32,
    low: f32,
    hid: Vec<Hid>,
    l: Hand,
    r: Hand,
    disc: Hand,
    lamp: Hand,
    bar: Hand,
    m: Hands,
    /// to which side their back is turned a little, and how far round they stand
    side: f32,
    deg: f32,
    gate: Id,
    tray: Id,
    /// how large the frame is on them
    size: f32,
    /// what lies on the felt already, and how high it is piled up
    laid: Vec<(Hid, Vec3)>,
    pile: f32,
    /// from when on all of it does
    down: f32,
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let mut m = Smith::new(&mut s, rig, j);
    match MAKE.options[(j.option as usize).min(MAKE.options.len() - 1)].id {
        "ear" => m.by_ear(&mut s),
        "bar" => m.with_the_bar(&mut s),
        "looked" => m.looked(&mut s),
        "shut" => m.shut_again(&mut s),
        _ => m.key_after_key(&mut s),
    }
    s.done()
}

impl<'a> Smith<'a> {
    fn new(s: &mut Score, rig: &'a Rig, j: &'a Job) -> Smith<'a> {
        let (k, low) = (Plate::big(j), Plate::low(j));
        let mut d = s.dice.fork("where they have hidden it");
        let arm = |i: usize| j.has & [Part::ArmL, Part::ArmR][i].bit() != 0;
        let (mut fist, mut lining, mut sleeve) = (false, false, [false; 2]);
        let mut hid: Vec<Hid> = vec![];
        for (i, t) in j.things.iter().enumerate() {
            let q = Vec3::from(t.size);
            let (lies, half, wide) = if q.y <= q.x.min(q.z) { (Quat::IDENTITY, q.y, q.x.max(q.z)) } else if q.x <= q.z { (Quat::from_rotation_z(FRAC_PI_2), q.x, q.y.max(q.z)) } else { (Quat::from_rotation_x(FRAC_PI_2), q.z, q.y.max(q.x)) };
            // (somebody is not laid on her side, whatever is the flattest of her)
            let (lies, half, wide) = if t.sort == sort::SOMEBODY { (Quat::IDENTITY, q.y, q.x.max(q.z)) } else { (lies, half, wide) };
            let big = q.max_element() > 0.23 || half > 0.075;
            let side = match t.from { from::HAND_L | from::POCKET_L | from::ARM_L | from::SHIN_L => 0, from::HAND_R | from::POCKET_R | from::ARM_R | from::SHIN_R => 1, _ => d.below(2) };
            let side = if arm(side) { side } else { 1 - side };
            let thin = half < 0.035 && wide < 0.17;
            let at = if big { Nook::Behind(side) }
                else if t.from == from::FIST && arm(side) && !fist && half < 0.05 { Nook::Fist(side) }
                else if t.from == from::LINING && !lining && half < 0.02 { Nook::Lining }
                else if matches!(t.from, from::ARM_L | from::ARM_R | from::SHIN_L | from::SHIN_R) && arm(side) && !sleeve[side] && thin { Nook::Sleeve(side) }
                else if t.from == from::NOWHERE && t.sort == sort::PAPER && !lining && d.chance(0.35) { Nook::Lining }
                else if t.from == from::NOWHERE && thin && wide < 0.10 && arm(side) && !fist && d.chance(0.22) { Nook::Fist(side) }
                else if t.from == from::NOWHERE && thin && wide < 0.10 && arm(side) && !sleeve[side] && d.chance(0.25) { Nook::Sleeve(side) }
                else { Nook::Wing(0) };
            match at { Nook::Fist(_) => fist |= t.there(), Nook::Lining => lining |= t.there(), Nook::Sleeve(x) => sleeve[x] |= t.there(), _ => {} }
            if t.there() { hid.push(Hid { i: i as u8, sort: t.sort, at, lies, half: half * 0.5, wide: wide * 0.5, high: q.y, big }); }
        }
        // ---- the one that they mind most is in the drawer behind all the others; the rest are dealt out, left and right
        let last = hid.iter().filter(|h| h.at == Nook::Wing(0)).max_by_key(|h| (j.things[h.i as usize].dear, h.i)).map(|h| h.i);
        let mut order = [0usize, 1, 2, 3, 4, 5];
        d.shuffle(&mut order);
        let mut n = 0;
        for h in hid.iter_mut().filter(|h| h.at == Nook::Wing(0)) { if Some(h.i) == last { h.at = Nook::Last; } else { h.at = Nook::Wing(order[n % 6]); n += 1; } }
        let side = if MAKE.options[(j.option as usize).min(4)].id == "bar" { 1.0 } else { s.dice.sign() };
        let deg = 180.0 - side * s.dice.range(24.0, 36.0);
        let hand = |s: &Score, n: &str| s.hand(rig.arm(n));
        let (l, r, disc, lamp, bar) = (hand(s, "l"), hand(s, "r"), hand(s, "disc"), hand(s, "lamp"), hand(s, "bar"));
        let e = Smith { rig, j, p: Plate::of(rig), k, low, hid, l, r, disc, lamp, bar, m: Hands::new(j.cruel, 0.15, 1.40 - 0.35 * j.cruel), side, deg, gate: rig.bone("gate"), tray: rig.bone("tray"), size: (0.90 * k).clamp(0.62, 1.30), laid: vec![], pile: 0.0, down: 0.0 };
        // ---- what is behind the doors is not there until they are opened
        for q in WINGS.into_iter().chain(["last", "seam"]) { s.set(rig.bone(q), Dof::Size, -1.0); }
        s.lamp(light(rig, "seam"), 0.0, 0.01, 0.0);
        // (the n-th thing of the score is the n-th of theirs, whether there is one or not)
        for i in 0..j.things.len() {
            let h = e.hid.iter().find(|h| h.i as usize == i);
            let q = s.thing(h.map_or(Spot::limb(J::Chest, [0.0, 0.0, 0.05]), |h| e.nook(h)), h.map_or(Quat::IDENTITY, |h| e.lies(h)));
            s.size(q, 0.0, 0.0, GONE, Ease::Line);
        }
        e
    }
    fn part(&self, n: &str) -> Id { self.rig.bone(n) }
    /// Where a place on them is in the room, once they have been turned: as on whoever is 1.65 m tall, looks to -z, and stands at nought.
    fn at(&self, p: P3) -> Vec3 { Plate::place(self.j, self.deg, p) }
    /// How a thing lies where they have it.
    fn lies(&self, h: &Hid) -> Quat { if h.big { Quat::IDENTITY } else { h.lies } }
    /// What lies in a drawer is no larger than the drawer. It is as large as it is as soon as it is out; and one wonders how they ever got it in.
    fn fit(&self, h: &Hid) -> f32 {
        if !matches!(h.at, Nook::Wing(_) | Nook::Last) { return 1.0; }
        let e = (h.lies * Vec3::from(self.j.things[h.i as usize].size)).abs().max(Vec3::splat(0.001));
        (BOX[0] * 0.92 / e.x).min(BOX[2] * 0.92 / e.z).min(BOX[1] * 1.8 / e.y).min(1.0 / self.size) * self.size
    }
    /// Where that is.
    fn nook(&self, h: &Hid) -> Spot {
        let k = self.k;
        match h.at {
            Nook::Wing(n) => { let twin = self.hid.iter().filter(|q| q.i < h.i && q.at == h.at).count() as f32; Spot::on(self.part(WINGS[n]), [0.035 * twin, -0.012 + h.half * self.fit(h) / self.size, 0.010 * twin]) }
            Nook::Last => Spot::on(self.part("last"), [0.0, -0.012 + h.half * self.fit(h) / self.size, 0.0]),
            Nook::Sleeve(x) => Spot::limb([J::ElbowL, J::ElbowR][x], [[-1.0f32, 1.0][x] * 0.030 * k, -0.125 * k, 0.010]),
            Nook::Lining => Spot::limb(J::Chest, [0.055 * self.side * k, 0.130 * k, 0.085 * k]),
            Nook::Fist(x) => Spot::limb([J::HandL, J::HandR][x], [0.0, -0.045 * k, -0.012 * k]),
            Nook::Behind(x) => Spot::limb(J::Chest, [[-1.0f32, 1.0][x] * 0.12 * k, -0.16 * k - h.high * 0.10, 0.10 * k + h.half]),
        }
    }
    /// Straight out from their back, in the room.
    fn back(&self) -> Vec3 { Quat::from_rotation_y(self.deg.to_radians()) * Vec3::Z }
    /// And across it, to their right.
    fn across(&self) -> Vec3 { Quat::from_rotation_y(self.deg.to_radians()) * Vec3::X }
    fn says(&self, s: &mut Score, t: f32, about: &'static str) { s.say(t, Voice::Staff, about); }
    fn answers(&self, s: &mut Score, t: f32, about: &'static str) { if self.j.awake { s.say(t, Voice::Victim, about); } }
    fn hand(&mut self, right: bool) -> &mut Hand { if right { &mut self.r } else { &mut self.l } }
    /// Which of its hands is on that side of the room.
    fn on_side(x: f32) -> bool { x > 0.0 }
    /// Which of them has nothing to do, for what lies in the middle; the left one, if it is all the same: the right one has the keys.
    fn free(&self) -> bool { self.r.t + 0.2 < self.l.t }

    // ---- how it goes about it

    /// A hand goes to a place behind them. It never goes through them: whoever comes from the wall goes round by the side first.
    fn reaches(&mut self, s: &mut Score, right: bool, t: f32, long: f32, to: Spot, near: Vec3, way: Way, e: Ease) -> f32 {
        let x = if right { 1.0f32 } else { -1.0 };
        let h = if right { &mut self.r } else { &mut self.l };
        h.t = h.t.max(t);
        // (where it is now, if that is anywhere in particular; and no hand goes faster than one can see)
        let from = match s.told(h) { Spot::At(p) => Some(p), Spot::On(b, c) if b == self.tray => Some(Vec3::from(TABLE) + c), _ => None };
        let far = match (s.told(h), from) { (_, Some(p)) => p.z > -0.35, (Spot::On(b, _), _) => b != self.gate, _ => false };
        let secs = |a: Vec3, b: Vec3, long: f32| long.max(a.distance(b) / 5.5);
        s.point(h, way, long * 0.8);
        if far {
            let p = Vec3::new(x * (0.80 + 0.12 * self.k), near.y.clamp(1.0, 2.2) + 0.12, -0.42);
            s.to(h, Spot::At(p), secs(from.unwrap_or(p), p, long * 0.55), Ease::Soft);
            s.to(h, to, secs(p, near, long * 0.55), e);
        } else { s.to(h, to, secs(from.unwrap_or(near), near, long), e); }
        h.t
    }
    /// The face turns there, or comes nearer by so much; the light in the hole goes before it.
    fn looks(&self, s: &mut Score, t: f32, long: f32, down: f32, round: f32, near: f32) { self.stoops(s, t, long, down, round, near, 0.0) }
    /// The same, and it comes down by so much, until it is on a level with whoever it is.
    #[allow(clippy::too_many_arguments)]
    fn stoops(&self, s: &mut Score, t: f32, long: f32, down: f32, round: f32, near: f32, low: f32) {
        let f = self.part("face");
        s.go(f, Dof::Y, t, long, -low, Ease::Soft);
        s.go(f, Dof::RX, t, long, -down, Ease::Soft);
        s.go(f, Dof::RY, t, long, round, Ease::Soft);
        s.go(f, Dof::Z, t, long, -near, Ease::Soft);
        s.pays(self.rig, self.rig.cord("neck"), t, long, ((0.20 + near).hypot(low) + 0.02 + down.abs() * 0.0008).min(NECK), Ease::Soft);
        let i = self.part("iris");
        s.go(i, Dof::Y, t, long * 0.4, -(down / 40.0).clamp(-1.0, 1.0) * 0.016, Ease::Snap);
        s.go(i, Dof::X, t, long * 0.4, (round / -40.0).clamp(-1.0, 1.0) * 0.022, Ease::Snap);
    }
    fn blinks(&self, s: &mut Score, t: f32, bright: f32) {
        let i = light(self.rig, "iris");
        s.lamp(i, t, 0.05, bright);
        s.lamp(i, t + 0.22, 0.6, 1.0);
        s.go(self.part("iris"), Dof::Size, t, 0.05, 0.35 * (bright - 1.0), Ease::Snap);
        s.go(self.part("iris"), Dof::Size, t + 0.2, 0.5, 0.0, Ease::Soft);
    }
    fn pricks(&self, s: &mut Score, t: f32, long: f32) { for (n, x) in [("ear.l", -1.0f32), ("ear.r", 1.0)] { let late = s.dice.range(0.0, 0.08); s.go(self.part(n), Dof::RY, t + late, 0.10, -x * 24.0, Ease::Snap); s.go(self.part(n), Dof::RY, t + long, 0.5, 0.0, Ease::Soft); } }
    /// The lamp is held over their shoulder, and looks at a place on them.
    fn shines(&mut self, s: &mut Score, t: f32, long: f32, at: Vec3, to: Spot) {
        let h = &mut self.lamp;
        h.t = h.t.max(t);
        s.point(h, Way::To(to), long * 0.8);
        s.over(h, Spot::At(at), long, Ease::Soft, [0.35 * at.x.signum(), 0.35, 0.0]);
    }

    /// They have come; they are turned round, by an elbow that nobody touches, until they have their back to the hall and look up into the hole. Then the cuffs. Says when it is so.
    fn begins(&mut self, s: &mut Score) -> f32 {
        let j = self.j;
        let come = self.p.comes(s, self.rig, j);
        s.sees(0, 0.6, Some(Spot::On(self.part("face"), Vec3::ZERO)));
        // ---- on the way: the face looks round at them, the rings stop, the hands are rubbed
        self.looks(s, 0.2, 0.7, 16.0, -34.0, 0.0);
        self.looks(s, 1.2, come - 1.0, 26.0, 0.0, 0.10);
        self.pricks(s, 0.25, 1.4);
        plays(s, self.rig, if s.dice.clone().chance(0.5) { "l" } else { "r" }, 0.3, 2.2);
        for i in 0..3 { let to = s.dice.range(18.0, 40.0) * s.dice.sign(); ring(s, self.rig, i, 0.3 + 0.15 * i as f32, 0.9, to); }
        self.answers(s, come * 0.45, "here");
        self.says(s, come * 0.85, "greets");
        // ---- "if you would": both hands beside them, as one turns somebody whom one does not want to touch
        let t = come + 0.05;
        for (h, x) in [(&mut self.l, -1.0f32), (&mut self.r, 1.0)] {
            h.t = t - 0.5;
            s.point(h, Way::dir([-x * 0.9, -0.1, -0.35]), 0.5);
            s.open(h, 0.85, 0.4, Ease::Soft);
            s.to(h, Spot::At(Vec3::new(x * (0.42 + 0.14 * self.k), (0.98 - self.low).max(0.3) * self.k + 0.14, -0.40)), 0.6, Ease::Soft);
        }
        let secs = 1.0 + 0.3 * j.cruel;
        self.p.turns(s, t + 0.10, secs, self.deg);
        for (h, x) in [(&mut self.l, -1.0f32), (&mut self.r, 1.0)] {
            h.t = t + 0.1;
            // (they go round with them, half of the way)
            let y = (0.98 - self.low).max(0.3) * self.k + 0.14;
            s.to(h, Spot::At(Vec3::new(x * (0.46 + 0.14 * self.k), y, -0.55 + x * 0.10 * self.side)), secs * 0.6, Ease::Soft);
            s.to(h, Spot::At(Vec3::new(x * (0.62 + 0.14 * self.k), y + 0.10, -0.46)), secs * 0.4, Ease::Soft);
        }
        s.fight(0, t, 0.6, j.fight * 0.55);
        let q = self.p.cuffs(s, j, t + secs * 0.55, None);
        s.sees(0, t + secs * 0.7, Some(Spot::On(self.part("iris"), Vec3::ZERO)));
        self.answers(s, t + secs * 0.9, "turned");
        // (the lamp comes round them, and looks at their back from the side, from no higher than their neck)
        let over = self.at([0.68 * self.side, 1.54, 0.38]);
        self.shines(s, t + 0.2, 1.2, over.max(Vec3::new(-9.0, 1.05, -9.0)), Spot::limb(J::Chest, [0.0, -0.04, 0.12]));
        q.max(t + secs) - 0.15
    }
    /// The disc goes along their back, with a knock beside it: solid, solid, solid; and then it is not. `gently`: without a knock.
    fn sounds(&mut self, s: &mut Score, t: f32, gently: bool) -> f32 {
        let (b, a) = (self.back(), self.across());
        let knocks = self.free();
        self.disc.t = self.disc.t.max(t - 0.9);
        let mut v = vec![[-0.13f32, 1.20f32], [0.13, 1.21], [0.10, 1.00], [-0.11, 1.02]];
        s.dice.shuffle(&mut v);
        v.truncate(if gently { 1 } else { s.dice.int(1, 2) as usize });
        v.push([0.0, 1.10]);
        let n = v.len();
        for (i, p) in v.into_iter().enumerate() {
            let c = self.at([p[0], p[1], 0.125]);
            let h = &mut self.disc;
            s.point(h, Way::Body(J::Chest, Vec3::NEG_Z), 0.4);
            // (from the face it comes round them, on the side of the lamp)
            if i == 0 { s.over(h, Spot::At(c + b * 0.16 + a * 0.30 * -self.side), 0.75, Ease::Soft, [0.62 * self.side, 0.15, 0.0]); }
            s.to(h, Spot::At(c + b * 0.10), 0.26, Ease::Soft);
            s.to(h, Spot::At(c + b * 0.012), 0.20, Ease::Stalk);
            let q = h.t;
            s.sound(q, "arm.mill.tap", Spot::At(c), 0.18, 1.3);
            let hollow = i + 1 == n;
            if !gently {
                let o = c + a * (0.10 * -self.side) + Vec3::Y * 0.03;
                let w = Way::Body(J::Chest, Vec3::new(self.side * 0.35, -0.10, -1.0).normalize());
                self.reaches(s, knocks, q - 0.55, 0.5, Spot::At(o + b * 0.10), o, w, Ease::Soft);
                let h = self.hand(knocks);
                s.open(h, 0.15, 0.2, Ease::Soft);
                for u in 0..if hollow { 3 } else { 2 } {
                    s.to(h, Spot::At(o + b * 0.015), 0.09, Ease::Hit);
                    if u == 0 && hollow { s.sound(h.t, "arm.mill.sounding", Spot::At(o), 0.75, 0.96); } else if !hollow { s.sound(h.t, "arm.mill.knock", Spot::At(o), 0.40, 1.05 + 0.03 * u as f32); }
                    s.to(h, Spot::At(o + b * 0.08), 0.13, Ease::Out);
                }
                let q = h.t;
                self.disc.t = self.disc.t.max(q);
            }
            s.wait(&mut self.disc, if hollow { 0.35 + 0.5 * self.j.cruel } else { 0.15 });
            if hollow { let q = self.disc.t; self.pricks(s, q - 0.35, 1.2); self.blinks(s, q - 0.30, 1.9); for i in 0..3 { let was = s.now(self.part(RINGS[i].name), Dof::RZ, q); ring(s, self.rig, i, q - 0.3, 0.25, was + [12.0, -15.0, 20.0][i]); } }
        }
        let q = self.disc.t;
        let aside = self.at([-0.42 * self.side, 1.30, 0.34]);
        s.to(&mut self.disc, Spot::At(aside), 0.5, Ease::Soft);
        self.answers(s, q - 0.2, "seam");
        q
    }
    /// The frame is fetched, laid on between their shoulder blades, and pressed: and there is a line of light in it, where the doors meet.
    fn frames(&mut self, s: &mut Score, t: f32) -> f32 {
        let g = self.gate;
        let (b, a) = (self.back(), self.across());
        let slow = 0.80 + 0.35 * self.j.cruel;
        // (the hand that has it is the one on whose side it hangs)
        self.r.t = self.r.t.max(t - 0.4);
        s.point(&self.r, Way::With(g, Vec3::new(0.2, -0.3, -1.0)), 0.5);
        s.open(&self.r, 0.45, 0.3, Ease::Soft);
        let grip = Spot::on(g, [0.0, GATE[1] * 1.25, 0.045]);
        s.over(&mut self.r, grip, 0.55, Ease::Soft, [0.30, 0.1, -0.10]);
        s.open(&self.r, 0.05, 0.15, Ease::Snap);
        s.sound(self.r.t, "arm.mill.unhook", grip, 0.45, 1.3);
        let t = self.r.t + 0.12;
        s.go(g, Dof::Size, t, 0.7, self.size - 1.0, Ease::Soft);
        let round = Quat::from_rotation_y(self.deg.to_radians());
        let c = self.at([0.0, 1.095, 0.0]);
        let w = Vec3::new(0.74 + 0.16 * self.k, c.y.max(1.0) + 0.16, -0.30);
        s.rides(self.rig, g, t, 0.50 * slow, Spot::At(w), Quat::from_rotation_y(-1.9), Ease::Soft, [0.0, 0.06, 0.0]);
        let q = s.rides(self.rig, g, t + 0.50 * slow, 0.55 * slow, Spot::At(c + b * 0.42 + a * 0.05), round, Ease::Soft, [0.10, 0.0, -0.10]);
        let on = |out: f32| Spot::limb(J::Chest, [0.0, 0.055 * self.k, (0.112 + out) * self.k]);
        let q = s.rides(self.rig, g, q, 0.28, on(0.10), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        let q = s.rides(self.rig, g, q + 0.05 + 0.4 * self.j.cruel, 0.18, on(0.0), Quat::IDENTITY, Ease::Oil, [0.0; 3]);
        s.sound(q, "arm.mill.clamp", Spot::on(g, [0.0; 3]), 0.5, 0.9);
        s.cue(q, What::Dread(0.15 + 0.10 * self.j.cruel));
        self.r.t = self.r.t.max(q);
        s.wait(&mut self.r, 0.15);
        // ---- and there it is
        s.shown(self.part("seam"), q + 0.10, 0.35, true);
        let i = light(self.rig, "seam");
        s.lamp(i, q + 0.10, 0.10, 1.6);
        s.lamp(i, q + 0.35, 0.5, 0.7);
        s.sound(q + 0.10, "arm.mill.ring3", Spot::on(g, [0.0; 3]), 0.35, 1.5);
        self.says(s, q + 0.35, "seam");
        s.open(&self.r, 0.7, 0.2, Ease::Soft);
        s.to(&mut self.r, Spot::on(g, [0.20, 0.16, 0.24]), 0.4, Ease::Soft);
        q + 0.45
    }
    /// One of the keys from the outermost ring is tried. Says when it is out again; or, if it fits, when it has been turned as far as it goes.
    fn tries(&mut self, s: &mut Score, n: usize, t: f32, fits: bool) -> f32 {
        let g = self.gate;
        let key = self.part(TAKEN[n].0);
        let hub = Vec3::from(HUB);
        // ---- the rings go round until it hangs at the side, where the hand is
        let was = s.now(self.part(RINGS[0].name), Dof::RZ, t);
        let to = -TAKEN[n].1 + ((was + TAKEN[n].1) / 360.0).round() * 360.0;
        let long = 0.32 + 0.30 * ((to - was).abs() / 180.0);
        let q = ring(s, self.rig, 0, t, long, to);
        for i in 1..3 { let was = s.now(self.part(RINGS[i].name), Dof::RZ, t); let o = s.dice.range(18.0, 50.0) * [0.0, -1.0, 1.0][i] * (to - was).signum(); ring(s, self.rig, i, t + 0.08, long * 0.8, was + o); }
        let mut hand = self.r;
        let r = &mut hand;
        r.t = r.t.max(q - 0.62);
        s.point(r, Way::dir([0.35, 0.0, 0.9]), 0.5);
        s.open(r, 0.6, 0.3, Ease::Soft);
        s.to(r, Spot::At(Vec3::new(0.98, 1.72, 0.02)), 0.28, Ease::Soft);
        s.to(r, Spot::At(hub + Vec3::new(RINGS[0].r - 0.02, 0.0, -0.09)), 0.30, Ease::Soft);
        r.t = r.t.max(q + 0.03);
        s.to(r, Spot::At(hub + Vec3::new(RINGS[0].r - 0.02, 0.0, -0.01)), 0.10, Ease::Snap);
        s.open(r, 0.06, 0.10, Ease::Snap);
        let hold = Spot::On(self.rig.arms[r.arm].tool, Vec3::new(0.0, -PICK + 0.020, 0.0));
        s.rides(self.rig, key, r.t + 0.04, 0.10, hold, Quat::from_rotation_x(PI), Ease::Soft, [0.0; 3]);
        s.wait(r, 0.14);
        s.sound(r.t, "arm.mill.key", hold, 0.45, 1.0 + 0.08 * n as f32);
        // ---- round them with it, and in
        s.to(r, Spot::At(Vec3::new(0.92 + 0.12 * self.k, self.at([0.0, 1.2, 0.0]).y.max(1.1) + 0.12, -0.34)), 0.34, Ease::Soft);
        s.point(r, Way::With(g, Vec3::NEG_Z), 0.38);
        let hole = |out: f32| Spot::on(g, [0.0, 0.004, 0.030 + 0.205 + out]);
        let e = *s.dice.pick(&[Ease::Soft, Ease::Stalk, Ease::Snap]);
        s.over(r, hole(0.10), 0.40, e, [0.12, 0.0, -0.18]);
        s.to(r, hole(0.055), 0.12, Ease::Soft);
        s.sound(r.t, if fits { "arm.mill.rightkey" } else { "arm.mill.wrongkey" }, Spot::on(g, [0.0, 0.0, 0.03]), if fits { 0.75 } else { 0.55 }, if fits { 1.0 } else { 0.94 + 0.05 * n as f32 });
        s.to(r, hole(0.0), 0.15, Ease::Oil);
        // (the lock is on the door, and so the key goes with that)
        let into = Spot::on(self.part("leaf.r"), [-GATE[0] * 0.92, 0.004, 0.012 + 0.225]);
        s.rides(self.rig, key, r.t, 0.05, into, Quat::from_rotation_x(-FRAC_PI_2), Ease::Line, [0.0; 3]);
        s.wait(r, 0.06);
        let mut deg = 0.0;
        let turn = |s: &mut Score, r: &mut Hand, to: f32, long: f32, e: Ease| { s.roll(r, to, long, e); s.go(key, Dof::RY, r.t, long, -to, e); s.wait(r, long); };
        if fits {
            // ---- a quarter, a click; a quarter, a click; and it stays there
            s.wait(r, 0.10 + 0.35 * self.j.cruel);
            for u in 0..2 {
                deg += 90.0;
                turn(s, r, deg, 0.26, Ease::Hit);
                s.sound(r.t - 0.05, "arm.mill.keyturn", into, 0.6, 0.95 + 0.12 * u as f32);
                self.blink_seam(s, r.t, 2.0);
                s.wait(r, 0.12);
            }
            self.r = hand;
            return self.r.t;
        }
        // ---- it goes so far and no further: to and fro, once harder; and that is that
        for (u, d) in [14.0f32, -8.0, 16.0, 0.0].into_iter().enumerate() { let long = s.dice.range(0.07, 0.13); turn(s, r, d, long, if u % 2 == 0 { Ease::Hit } else { Ease::Soft }); if u < 3 { s.sound(r.t, "arm.mill.snick", into, 0.35, 0.8 + 0.1 * u as f32); } }
        if s.dice.chance(0.5) { s.wait(r, 0.12 + 0.3 * self.j.cruel); }
        s.rides(self.rig, key, r.t, 0.04, hold, Quat::from_rotation_x(PI), Ease::Line, [0.0; 3]);
        s.wait(r, 0.05);
        s.to(r, hole(0.14), 0.16, Ease::Out);
        let out = r.t;
        // ---- over the shoulder with it: it lies on the heap with the others
        s.point(r, Way::dir([0.55, 0.45, -0.55]), 0.22);
        s.to(r, Spot::At(Vec3::new(0.88, 1.60, -1.02)), 0.24, Ease::Snap);
        s.open(r, 0.9, 0.06, Ease::Snap);
        let on = Vec3::from(HEAP) + Vec3::new(s.dice.range(-0.12, 0.12), 0.135, s.dice.range(-0.10, 0.10));
        let lies = Quat::from_rotation_y(s.dice.range(-3.0, 3.0)) * Quat::from_rotation_x(FRAC_PI_2);
        let e = s.rides(self.rig, key, r.t, 0.52, Spot::At(on), lies, Ease::Line, [0.0, 0.35, 0.0]);
        s.sound(e, "arm.mill.key", Spot::At(on), 0.6, 1.2);
        s.go(self.part("heap"), Dof::Long, e, 0.05, 0.08, Ease::Out);
        s.go(self.part("heap"), Dof::Long, e + 0.05, 0.2, 0.0, Ease::Soft);
        // (when all this is over it hangs on the ring again: one never throws a key away)
        s.shown(key, e + 2.2, 0.2, false);
        s.returns(self.rig, key, e + 2.5, 0.02, Ease::Line, [0.0; 3]);
        s.shown(key, e + 2.7, 0.3, true);
        self.r = hand;
        out
    }
    fn blink_seam(&self, s: &mut Score, t: f32, bright: f32) { let i = light(self.rig, "seam"); s.lamp(i, t, 0.04, bright); s.lamp(i, t + 0.12, 0.4, 0.8); }

    /// The doors go back; and out come the drawers, one beyond the other, to both sides, each with its own small bell. `hard`: all at once, and further than they are made for. Says when the last of
    /// them stands still.
    fn unfolds(&mut self, s: &mut Score, t: f32, hard: bool) -> f32 {
        let g = self.gate;
        for (n, x) in [("leaf.l", -1.0f32), ("leaf.r", 1.0)] {
            let b = self.part(n);
            if hard {
                let q = s.go(b, Dof::RY, t, 0.10, x * -168.0, Ease::Hit);
                s.go(b, Dof::RY, q, 0.5, x * -150.0, Ease::Soft);
                if x > 0.0 { s.go(b, Dof::RZ, q, 0.35, -16.0, Ease::Hit); }
            } else { let e = *s.dice.pick(&[Ease::Soft, Ease::Snap, Ease::Oil]); s.go(b, Dof::RY, t + if x > 0.0 { 0.0 } else { 0.18 }, 0.62, x * -128.0, e); }
        }
        s.sound(t, if hard { "arm.mill.crack" } else { "arm.mill.latch" }, Spot::on(g, [0.0; 3]), 0.7, 1.1);
        s.shown(self.part("seam"), t + 0.05, 0.15, false);
        let i = light(self.rig, "seam");
        s.lamp(i, t, 0.05, 2.4);
        s.lamp(i, t + 0.5, 0.8, 1.1);
        let mut end = t;
        let mut q = t + if hard { 0.05 } else { 0.32 };
        for row in 0..3 {
            for x in 0..2 {
                let n = row * 2 + x;
                let (b, sx) = (self.part(WINGS[n]), [-1.0f32, 1.0][x]);
                let from = Vec3::new(sx * GATE[0] * 0.30, 0.076 - 0.074 * row as f32, -0.060);
                let to = Vec3::new(sx * SPREAD[row][0], SPREAD[row][1], SPREAD[row][2]) - from;
                let t = q + if hard { s.dice.range(0.0, 0.05) } else { 0.10 * x as f32 };
                let long = if hard { 0.20 } else { 0.34 + 0.07 * row as f32 };
                let e = if hard { Ease::Snap } else { *s.dice.pick(&[Ease::Soft, Ease::Snap, Ease::Oil]) };
                s.shown(b, t, 0.05, true);
                s.go(b, Dof::Z, t, long * 0.5, to.z, e);
                s.go(b, Dof::X, t + long * 0.35, long, to.x, e);
                let u = s.go(b, Dof::Y, t + long * 0.45, long, to.y, Ease::Soft);
                let k = s.dice.range(3.0, 8.0);
                s.go(b, Dof::RZ, u - 0.1, 0.12, -sx * k, Ease::Out);
                s.go(b, Dof::RZ, u + 0.02, 0.4, 0.0, Ease::Soft);
                if hard { s.sound(u - 0.05, "arm.mill.drawer", Spot::on(b, [0.0; 3]), 0.45, 1.1 + 0.12 * row as f32); }
                end = end.max(u);
            }
            q += if hard { 0.05 } else { 0.30 };
        }
        if !hard { s.sound(t + 0.45, "arm.mill.unfolds", Spot::on(g, [0.0, 0.1, 0.0]), 0.75, 1.0); }
        // (what lies in them is seen now)
        for h in &self.hid { if let Nook::Wing(_) = h.at { s.size(h.i, t + 0.2, 0.05, self.fit(h), Ease::Line); } }
        end
    }
    /// They go in again, in the order in which they came; the doors shut. Says when.
    fn folds(&mut self, s: &mut Score, t: f32) -> f32 {
        let mut end = t;
        for row in (0..3).rev() {
            for x in 0..2 {
                let b = self.part(WINGS[row * 2 + x]);
                let q = t + 0.16 * (2 - row) as f32 + 0.05 * x as f32;
                for d in [Dof::Y, Dof::X] { s.go(b, d, q, 0.30, 0.0, Ease::Soft); }
                let e = s.go(b, Dof::Z, q + 0.20, 0.18, 0.0, Ease::Hit);
                s.shown(b, e, 0.04, false);
                s.sound(e, "arm.mill.drawer", Spot::on(self.gate, [0.0; 3]), 0.35, 0.9 + 0.1 * row as f32);
                end = end.max(e);
            }
        }
        for n in ["leaf.l", "leaf.r"] { let b = self.part(n); s.go(b, Dof::RZ, end - 0.25, 0.2, 0.0, Ease::Soft); s.go(b, Dof::RY, end - 0.10, 0.30, 0.0, Ease::Hit); }
        let i = light(self.rig, "seam");
        s.lamp(i, end + 0.05, 0.2, 0.0);
        s.sound(end + 0.20, "arm.mill.lid", Spot::on(self.gate, [0.0; 3]), 0.6, 1.0);
        end + 0.22
    }
    /// The frame comes off, goes back on its hook; and there is nothing to be seen where it was.
    fn unframes(&mut self, s: &mut Score, t: f32) -> f32 {
        let g = self.gate;
        let (b, a) = (self.back(), self.across());
        let grip = Spot::on(g, [0.0, GATE[1] * 1.25, 0.045]);
        self.reaches(s, true, t - 0.55, 0.5, grip, self.at([0.0, 1.1, 0.1]), Way::With(g, Vec3::new(0.2, -0.3, -1.0)), Ease::Soft);
        s.open(&self.r, 0.05, 0.15, Ease::Snap);
        let t = self.r.t.max(t);
        s.sound(t, "arm.mill.unstick", Spot::on(g, [0.0; 3]), 0.5, 1.1);
        let c = self.at([0.0, 1.095, 0.0]);
        let round = Quat::from_rotation_y(self.deg.to_radians());
        let q = s.rides(self.rig, g, t, 0.25, Spot::At(c + b * 0.36), round, Ease::Out, [0.0; 3]);
        s.shown(self.part("seam"), t, 0.1, false);
        let w = Vec3::new(0.76 + 0.16 * self.k, c.y.max(1.0) + 0.14, -0.30);
        let q = s.rides(self.rig, g, q, 0.42, Spot::At(w + a * 0.0), Quat::from_rotation_y(-1.9), Ease::Soft, [0.10, 0.0, -0.10]);
        s.go(g, Dof::Size, q, 0.5, 0.0, Ease::Soft);
        let q = s.returns(self.rig, g, q, 0.62, Ease::Soft, [0.0, 0.08, 0.0]);
        s.sound(q, "arm.mill.hook", Spot::At(HOOK.into()), 0.45, 1.2);
        self.r.t = self.r.t.max(q);
        s.open(&self.r, 0.6, 0.2, Ease::Soft);
        s.home(&mut self.r, 0.9);
        t + 0.4
    }

    // ---- what they had

    /// The hand has it, from wherever they had hidden it: from that second on it is not theirs. It is held up in the light, and before them, if they are to see it; and laid on the felt. Says when
    /// the next can be begun with, by the other hand; this one goes on until it has laid it down.
    fn has(&mut self, s: &mut Score, h: &Hid, t: f32, shows: bool) -> f32 {
        let at = self.nook(h);
        let c = self.place_of(h);
        let right = self.which(h);
        let side = if right { 1.0f32 } else { -1.0 };
        let quick = self.m.secsish(1.0);
        let (way, over) = match h.at {
            Nook::Wing(_) | Nook::Last => (Way::With(self.gate, Vec3::new(0.0, -0.85, -0.45)), Vec3::Y * 0.12 + self.back() * 0.05),
            Nook::Lining => (Way::Body(J::Chest, Vec3::new(0.0, -0.9, -0.4)), Vec3::Y * 0.14 + self.back() * 0.05),
            Nook::Sleeve(_) | Nook::Fist(_) => (Way::dir([-side.signum() * 0.8, -0.45, 0.15]), Vec3::new(side.signum() * 0.16, 0.08, 0.0)),
            Nook::Behind(_) => (Way::DOWN, Vec3::Y * (0.18 + h.high * 0.4) + self.back() * 0.06),
        };
        let top = if h.big { Vec3::Y * h.high * 0.42 } else { Vec3::ZERO };
        self.reaches(s, right, t, 0.42 * quick, Spot::At(c + top + over), c, way, Ease::Soft);
        let grip = if h.big { Spot::At(c + top) } else { at };
        let (rig, fit) = (self.rig, self.fit(h));
        let mut own = *self.hand(right);
        let hh = &mut own;
        s.open(hh, if h.big { 1.0 } else { 0.7 }, 0.18, Ease::Soft);
        s.to(hh, grip, 0.24 * quick, Ease::Soft);
        s.open(hh, if h.big { 0.55 } else { 0.10 }, 0.12, Ease::Snap);
        s.wait(hh, 0.06);
        // (it has it)
        let lies = if h.big { Quat::IDENTITY } else { Quat::from_rotation_x(0.35) * h.lies };
        let hold = Spot::On(rig.arms[hh.arm].tool, Vec3::new(0.0, -PICK - if h.big { h.high * 0.42 } else { 0.004 }, 0.0));
        if fit < 1.0 { s.size(h.i, hh.t + 0.02, 0.22, 1.0, Ease::Soft); } else { s.size(h.i, hh.t - 0.06, 0.05, 1.0, Ease::Line); }
        s.lay(h.i, hh.t, 0.12, hold, if h.big { Quat::from_rotation_x(0.0) } else { lies }, Ease::Soft, [0.0; 3]);
        s.wait(hh, 0.12);
        s.deed(hh.t, Deed::Take(h.i));
        let took = hh.t;
        let (n, loud, high) = lands(h.sort);
        s.sound(took, n, hold, loud * 0.30, high * 1.1);
        s.cue(took, What::Dread(0.12 + 0.10 * (self.j.things[h.i as usize].dear as f32 / 255.0)));
        s.to(hh, Spot::At(c + top + Vec3::Y * 0.22 + self.back() * 0.10), 0.26 * quick, Ease::Out);
        if shows {
            // ---- past their face with it, slowly enough: so that they need not ask which it was
            let f = self.at([0.0, 1.44, -0.34]);
            let f = Vec3::new(side.signum() * (0.40 + 0.08 * self.k), f.y.max(0.9), f.z);
            s.point(hh, Way::dir([-side.signum() * 0.35, -0.85, 0.1]), 0.4);
            s.over(hh, Spot::At(f), 0.62 * quick, Ease::Soft, [side.signum() * 0.18, 0.05, 0.0]);
            let q = hh.t;
            s.wait(hh, 0.45 + 0.9 * self.j.cruel);
            let d = s.dice.range(40.0, 90.0) * s.dice.sign();
            s.roll(&Hand { t: q, ..*hh }, d, 0.6, Ease::Soft);
            if self.j.awake { s.sees(0, q - 0.2, Some(Spot::thing(h.i))); }
        }
        *self.hand(right) = own;
        self.lays_down(s, h, right, quick);
        took + 0.30
    }
    /// Which hand is for that: the one on whose side it is.
    fn which(&self, h: &Hid) -> bool {
        match h.at { Nook::Wing(n) => Self::on_side((self.across() * [-1.0f32, 1.0][n % 2]).x), Nook::Behind(x) | Nook::Fist(x) | Nook::Sleeve(x) => Self::on_side((self.across() * [-1.0f32, 1.0][x]).x), _ => self.free() }
    }
    /// Where a hiding place is in the room, with whoever has it standing as they stand now.
    fn place_of(&self, h: &Hid) -> Vec3 {
        let g = self.at([0.0, 1.095, 0.112]);
        let (b, a) = (self.back(), self.across());
        match h.at {
            Nook::Wing(n) => { let (x, row) = ([-1.0f32, 1.0][n % 2], n / 2); g + (a * x * SPREAD[row][0] + Vec3::Y * SPREAD[row][1] + b * SPREAD[row][2]) * self.size }
            Nook::Last => g + b * 0.19 * self.size,
            Nook::Lining => self.at([0.055 * self.side, 1.18, 0.10]),
            Nook::Sleeve(x) => self.at([[-1.0f32, 1.0][x] * 0.25, 0.78, 0.0]),
            Nook::Fist(x) => self.at([[-1.0f32, 1.0][x] * 0.21, 0.60, 0.0]),
            Nook::Behind(x) => self.at([[-1.0f32, 1.0][x] * 0.12, 0.88, 0.12]) - Vec3::Y * h.high * 0.10,
        }
    }
    /// On to the felt with it. Each has a place of its own; what is large goes in the middle, and whatever comes after it on top.
    fn lays_down(&mut self, s: &mut Score, h: &Hid, right: bool, quick: f32) {
        let n = self.laid.iter().filter(|l| !l.0.big).count();
        let c = if h.big { Vec3::new(0.0, 0.0215 + self.pile + h.half, 0.0) } else { Vec3::new(-0.150 + 0.100 * (n % 4) as f32, 0.0215 + self.pile + h.half, if n / 4 % 2 == 0 { -0.070 } else { 0.075 }) };
        if h.big { self.pile += h.half * 2.0; }
        let turn = Quat::from_rotation_y(if h.big { if h.lies_long(self.j) { FRAC_PI_2 } else { 0.0 } } else { s.dice.range(-0.5, 0.5) }) * h.lies;
        let on = Spot::On(self.tray, c);
        self.laid.push((*h, c));
        let x = if right { 1.0f32 } else { -1.0 };
        let mut own = *self.hand(right);
        let hh = &mut own;
        s.point(hh, Way::dir([-0.25 * x, -0.95, 0.10]), 0.5 * quick);
        // (the one from the other side goes over before them, high enough, and that takes its time; the other one is there already)
        let quick = if right { quick.max(0.80) } else { quick };
        let from = TABLE;
        if right { s.over(hh, Spot::At(Vec3::new(0.10, 2.02, 0.22)), 0.55 * quick, Ease::Soft, [0.30, 0.0, -0.20]); s.to(hh, Spot::At(Vec3::new(from[0] + c.x + 0.10, from[1] + c.y + 0.30, from[2] + c.z)), 0.50 * quick, Ease::Soft); }
        else { s.over(hh, Spot::At(Vec3::new(from[0] + c.x - 0.02, from[1] + c.y + 0.24, from[2] + c.z - 0.05)), 0.62 * quick, Ease::Soft, [-0.22, 0.05, 0.0]); }
        s.to(hh, Spot::On(self.tray, c + Vec3::Y * (0.02 + if h.big { h.half } else { 0.0 })), 0.20 * quick, Ease::Soft);
        s.lay(h.i, hh.t - 0.02, 0.10, on, turn, Ease::Soft, [0.0; 3]);
        self.down = self.down.max(hh.t + 0.15);
        s.open(hh, 0.8, 0.15, Ease::Out);
        let (n, loud, high) = lands(h.sort);
        s.sound(hh.t, if h.big { n } else { "arm.mill.felt" }, on, loud * 0.45, high);
        s.wait(hh, 0.09);
        s.to(hh, Spot::On(self.tray, c + Vec3::new(0.0, 0.26, -0.05)), 0.22 * quick, Ease::Out);
        *self.hand(right) = own;
    }
    /// The tray goes back along its rail and tips: and everything slides on to the belt.
    fn sends(&mut self, s: &mut Score, t: f32) -> f32 {
        if self.laid.is_empty() { return t; }
        let (t0, tray) = (self.part("table"), self.tray);
        s.hum(t, 1.0, "arm.on.mill.rollers", Spot::on(t0, [0.0; 3]), 0.4, 1.0);
        let q = s.go(t0, Dof::Z, t, 1.0, RUN, Ease::Oil);
        let q = s.go(tray, Dof::RX, q, 0.34, 40.0, Ease::Hit);
        s.sound(q, "arm.mill.toggle", Spot::on(tray, [0.0; 3]), 0.5, 0.9);
        let mut last = q;
        let mut v = self.laid.clone();
        v.sort_by(|a, b| b.1.z.total_cmp(&a.1.z).then(b.1.y.total_cmp(&a.1.y)));
        for (n, (h, c)) in v.into_iter().enumerate() {
            let turn = Quat::from_rotation_y(if h.big { if h.lies_long(self.j) { FRAC_PI_2 } else { 0.0 } } else { s.dice.range(-0.8, 0.8) }) * h.lies;
            let at = Vec3::new(TABLE[0] + c.x * 1.15 - if h.big { 0.16 * n as f32 } else { 0.0 }, BELT[0] + h.half, BELT[1] + if h.big { 0.0 } else { s.dice.range(-0.06, 0.08) });
            let e = s.lay(h.i, q - 0.10 + 0.07 * n as f32, 0.36, Spot::At(at), turn, Ease::In, [0.0, 0.06, 0.0]);
            let (what, loud, high) = lands(h.sort);
            s.sound(e, what, Spot::At(at), loud * 0.55, high);
            s.deed(e, Deed::Out(h.i, 1));
            s.size(h.i, e + 0.03, 0.03, GONE, Ease::Line);
            last = last.max(e + 0.06);
        }
        s.go(tray, Dof::RX, last + 0.2, 0.3, 0.0, Ease::Soft);
        s.go(t0, Dof::Z, last + 0.45, 0.9, 0.0, Ease::Oil);
        last
    }
    /// They are let go of, turned on, and sent. The hands do one thing more: something at their collar, or their sleeve, is laid straight that was straight. Says when they are gone.
    fn ends(&mut self, s: &mut Score, t: f32, done: &'static str) -> f32 {
        self.says(s, t + 0.1, done);
        let b = self.back();
        let left = self.free();
        if self.j.cruel > 0.15 || s.dice.chance(0.5) {
            let c = self.at([0.10 * self.side, 1.17, 0.12]);
            self.reaches(s, left, t - 0.3, 0.55, Spot::At(c + b * 0.10), c, Way::Body(J::Chest, Vec3::new(0.0, -0.5, -0.85)), Ease::Soft);
            let h = self.hand(left);
            s.open(h, 0.35, 0.2, Ease::Soft);
            for _ in 0..2 { s.to(h, Spot::At(c + b * 0.035 + Vec3::Y * 0.02), 0.20, Ease::Soft); s.to(h, Spot::At(c + b * 0.035 - Vec3::Y * 0.10), 0.30, Ease::Soft); s.sound(h.t - 0.15, "arm.mill.brush", Spot::At(c), 0.2, 1.3); s.to(h, Spot::At(c + b * 0.12), 0.14, Ease::Out); }
        }
        let q = self.hand(left).t.max(t + 0.35);
        let to = self.sends(s, self.l.t.max(self.r.t).min(q + 1.5).max(self.down));
        for right in [true, false] { let h = self.hand(right); h.t = h.t.max(q); if h.t < q + 6.0 { s.home(h, 1.0); } }
        self.disc.t = self.disc.t.max(q - 0.5);
        s.over(&mut self.disc, Spot::At(Vec3::new(-0.70 * self.side, 1.55, -0.20)), 0.45, Ease::Soft, [0.0; 3]);
        s.home(&mut self.disc, 0.8);
        self.lamp.t = self.lamp.t.max(q);
        s.home(&mut self.lamp, 1.2);
        s.sees(0, q + 0.3, None);
        s.fight(0, q, 0.4, self.j.fight * 0.35);
        let end = self.p.goes(s, self.rig, self.j, q);
        self.looks(s, q + 0.4, 1.4, 20.0, 30.0, 0.05);
        self.looks(s, end - 1.1, 1.0, 0.0, 0.0, 0.0);
        s.pays(self.rig, self.rig.cord("neck"), end - 0.2, 0.2, 0.18, Ease::Soft);
        self.answers(s, end - 2.3, "gone");
        for i in 0..3 { ring(s, self.rig, i, end - 1.6 + 0.1 * i as f32, 1.2, 0.0); }
        s.end(end.max(to + 0.3));
        end
    }
}
impl Hid {
    /// Does it reach further forward and back than from left to right, as it lies?
    fn lies_long(&self, j: &Job) -> bool { let q = self.lies * Vec3::from(j.things[self.i as usize].size); q.z.abs() > q.x.abs() }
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

// ------------------------------------------------------------------------------------------------ what can be asked of it

impl Smith<'_> {
    /// What they have in their hand, under a sleeve, sewn in, or behind their back: one after the other. `keeps`: it is only looked at.
    fn others(&mut self, s: &mut Score, t: f32, keeps: bool) -> f32 {
        let mut v: Vec<Hid> = self.hid.iter().copied().filter(|h| !matches!(h.at, Nook::Wing(_) | Nook::Last)).collect();
        v.sort_by_key(|h| match h.at { Nook::Behind(_) => 0, Nook::Fist(_) => 1, Nook::Sleeve(_) => 2, _ => 3 });
        let mut t = t;
        for h in v { t = self.finds(s, &h, t, keeps); }
        if s.now(self.part("slot"), Dof::Size, t) > 0.01 { self.unslots(s, t); }
        t
    }
    /// One of those.
    fn finds(&mut self, s: &mut Score, h: &Hid, t: f32, keeps: bool) -> f32 {
        let shows = keeps || self.j.things[h.i as usize].dear > 150 || s.dice.chance(0.25 + 0.4 * self.j.cruel);
        let t = match h.at {
            Nook::Fist(x) => {
                // ---- the hand is shut, and has been since they came. The picks take it, one finger after the other
                s.fist(0, x, 0.4, 0.2, Some(1.0));
                let c = self.place_of(h);
                let side = (self.across() * [-1.0f32, 1.0][x]).x;
                let right = Self::on_side(side);
                self.reaches(s, right, t, 0.5, Spot::At(c + Vec3::new(side.signum() * 0.10, 0.03, 0.0)), c, Way::dir([-side.signum() * 0.9, -0.25, 0.1]), Ease::Soft);
                self.answers(s, t + 0.2, "fist");
                let mut q = self.hand(right).t;
                for u in 0..4 {
                    let slow = 0.20 + 0.15 * self.j.cruel;
                    let hh = self.hand(right);
                    let o = Vec3::new(side.signum() * 0.045, 0.012 - 0.014 * u as f32, 0.010 * (u % 2) as f32);
                    s.to(hh, Spot::At(c + o), 0.13, Ease::Soft);
                    s.open(hh, 0.05, 0.08, Ease::Snap);
                    s.to(hh, Spot::At(c + o + Vec3::new(side.signum() * 0.05, 0.03, 0.0)), slow, Ease::Notch(3));
                    q = self.hand(right).t;
                    s.fist(0, x, q - 0.22, 0.20, Some(1.0 - 0.25 * (u + 1) as f32));
                    s.sound(q - 0.05, "arm.mill.finger", Spot::At(c), 0.35, 1.0 + 0.07 * u as f32);
                    if u == 1 { s.size(h.i, q, 0.05, 1.0, Ease::Line); }
                }
                s.cue(q, What::Dread(0.2));
                q
            }
            Nook::Sleeve(x) => { let q = self.slots(s, x, t); s.size(h.i, q - 0.10, 0.05, 1.0, Ease::Line); let at = self.nook(h); s.lay(h.i, q - 0.08, 0.20, at.off([[-1.0f32, 1.0][x] * 0.035, 0.0, 0.0]), h.lies, Ease::Snap, [0.0; 3]); q + 0.15 }
            Nook::Lining => {
                // ---- three stitches at the collar; and it comes up by itself, as a letter does that has been pushed under a door
                let c = self.place_of(h);
                let b = self.back();
                let right = self.which(h);
                self.reaches(s, right, t, 0.5, Spot::At(c + b * 0.10 + Vec3::Y * 0.02), c, Way::Body(J::Chest, Vec3::new(0.0, -0.45, -0.9)), Ease::Stalk);
                self.answers(s, t + 0.3, "lining");
                let hh = self.hand(right);
                s.open(hh, 0.12, 0.15, Ease::Soft);
                for u in 0..3 { let o = self.across() * (-0.045 + 0.045 * u as f32); let hh = self.hand(right); s.to(hh, Spot::At(c + b * 0.025 + o), 0.14, Ease::Soft); s.to(hh, Spot::At(c + b * 0.05 + o + Vec3::Y * 0.02), 0.10, Ease::Hit); s.sound(hh.t, "arm.mill.snip", Spot::At(c), 0.30, 1.2); }
                let q = self.hand(right).t;
                s.size(h.i, q, 0.05, 1.0, Ease::Line);
                let up = Quat::from_rotation_x(FRAC_PI_2 - 0.25);
                let at = self.nook(h);
                s.lay(h.i, q, 0.02, at.off([0.0, -h.wide * 0.6, 0.0]), up * h.lies, Ease::Line, [0.0; 3]);
                let q = s.lay(h.i, q + 0.03, 0.42, at.off([0.0, 0.03, 0.03]), up * h.lies, Ease::Soft, [0.0; 3]);
                s.sound(q - 0.3, "arm.mill.rustle", Spot::At(c), 0.35, 1.1);
                q
            }
            Nook::Behind(x) => { let q = t; self.answers(s, q, "behind"); let _ = x; s.size(h.i, q, 0.15, 1.0, Ease::Line); q + 0.1 }
            _ => t,
        };
        if keeps { self.looks_at(s, h, t) } else { self.has(s, h, t, shows) }
    }
    /// The small frame goes on a sleeve, and its lid springs up. Says when.
    fn slots(&mut self, s: &mut Score, x: usize, t: f32) -> f32 {
        let q = self.part("slot");
        let sx = [-1.0f32, 1.0][x];
        let c = self.at([sx * 0.25, 0.78, 0.0]);
        let side = (self.across() * sx).x.signum();
        let on = Spot::limb([J::ElbowL, J::ElbowR][x], [sx * 0.052 * self.k, -0.125 * self.k, 0.0]);
        // (it looks out from the arm)
        let turn = Quat::from_rotation_y(sx * FRAC_PI_2);
        s.set(q, Dof::Size, 0.02);
        let e = s.rides(self.rig, q, t, 0.45, Spot::At(Vec3::new(0.84, 1.40, 0.10)), Quat::from_rotation_y(-1.5), Ease::Soft, [0.0; 3]);
        let e = if side < 0.0 { s.rides(self.rig, q, e, 0.55, Spot::At(Vec3::new(-0.72, 1.55, -1.10)), Quat::from_rotation_y(1.2), Ease::Soft, [0.0, 0.10, -0.55]) } else { e };
        let e = s.rides(self.rig, q, e, 0.35, on, turn, Ease::Oil, [0.0; 3]);
        let right = Self::on_side(side);
        self.reaches(s, right, e - 0.55, 0.5, Spot::At(c + Vec3::new(side * 0.10, 0.03, 0.0)), c, Way::dir([-side * 0.9, -0.3, 0.1]), Ease::Soft);
        s.sound(e, "arm.mill.clip", on, 0.45, 1.2);
        self.answers(s, e, "sleeve");
        let hh = self.hand(right);
        hh.t = hh.t.max(e);
        s.to(hh, Spot::At(c + Vec3::new(side * 0.065, -0.02, 0.0)), 0.16, Ease::Hit);
        s.to(hh, Spot::At(c + Vec3::new(side * 0.13, 0.05, 0.0)), 0.16, Ease::Out);
        let e = hh.t;
        s.go(self.part("slot.lid"), Dof::RX, e - 0.12, 0.14, -125.0, Ease::Snap);
        s.sound(e - 0.05, "arm.mill.latch", on, 0.4, 1.5);
        e
    }
    fn unslots(&mut self, s: &mut Score, t: f32) {
        let q = self.part("slot");
        s.go(self.part("slot.lid"), Dof::RX, t, 0.12, 0.0, Ease::Hit);
        let e = s.rides(self.rig, q, t + 0.15, 0.45, Spot::At(Vec3::new(0.86, 1.45, 0.05)), Quat::from_rotation_y(-1.5), Ease::Soft, [0.0, 0.2, -0.3]);
        s.returns(self.rig, q, e, 0.45, Ease::Soft, [0.0; 3]);
    }
    /// What is in it is only taken up, turned in the light, and put back where it was.
    fn looks_at(&mut self, s: &mut Score, h: &Hid, t: f32) -> f32 {
        let at = self.nook(h);
        let c = self.place_of(h);
        let right = self.which(h);
        let side = if right { 1.0f32 } else { -1.0 };
        let quick = self.m.secsish(1.0);
        let top = if h.big { Vec3::Y * h.high * 0.42 } else { Vec3::ZERO };
        let way = match h.at { Nook::Wing(_) | Nook::Last => Way::With(self.gate, Vec3::new(0.0, -0.85, -0.45)), Nook::Lining => Way::Body(J::Chest, Vec3::new(0.0, -0.9, -0.4)), Nook::Behind(_) => Way::DOWN, _ => Way::dir([-side.signum() * 0.8, -0.45, 0.15]) };
        self.reaches(s, right, t, 0.40 * quick, Spot::At(c + top + Vec3::Y * 0.13 + self.back() * 0.05), c, way, Ease::Soft);
        let (rig, fit, lies) = (self.rig, self.fit(h), self.lies(h));
        let back = self.back();
        let cruel = self.j.cruel;
        let mut own = *self.hand(right);
        let hh = &mut own;
        s.open(hh, if h.big { 1.0 } else { 0.7 }, 0.15, Ease::Soft);
        s.to(hh, if h.big { Spot::At(c + top) } else { at }, 0.20 * quick, Ease::Soft);
        s.open(hh, if h.big { 0.55 } else { 0.10 }, 0.10, Ease::Snap);
        let hold = Spot::On(rig.arms[hh.arm].tool, Vec3::new(0.0, -PICK - if h.big { h.high * 0.42 } else { 0.004 }, 0.0));
        if fit < 1.0 { s.size(h.i, hh.t + 0.02, 0.20, 1.0, Ease::Soft); } else { s.size(h.i, hh.t - 0.05, 0.05, 1.0, Ease::Line); }
        s.lay(h.i, hh.t, 0.10, hold, if h.big { Quat::IDENTITY } else { h.lies }, Ease::Soft, [0.0; 3]);
        s.wait(hh, 0.10);
        s.to(hh, Spot::At(c + top + Vec3::Y * 0.20 + back * 0.12), 0.24 * quick, Ease::Soft);
        let d = s.dice.range(60.0, 150.0) * s.dice.sign();
        s.roll(hh, d, 0.45 * quick, Ease::Soft);
        s.wait(hh, (0.45 + 0.35 * cruel) * quick);
        let q = hh.t;
        s.roll(hh, 0.0, 0.25 * quick, Ease::Soft);
        if self.j.awake { s.sees(0, q - 0.4, Some(Spot::thing(h.i))); }
        self.blinks(s, q - 0.2, 1.5);
        s.to(hh, if h.big { Spot::At(c + top) } else { at }, 0.26 * quick, Ease::Soft);
        if fit < 1.0 { s.size(h.i, hh.t - 0.16, 0.14, fit, Ease::Soft); }
        s.lay(h.i, hh.t - 0.02, 0.08, at, lies, Ease::Soft, [0.0; 3]);
        s.open(hh, 0.8, 0.12, Ease::Out);
        s.wait(hh, 0.07);
        s.to(hh, Spot::At(c + top + Vec3::Y * 0.16 + back * 0.08), 0.20 * quick, Ease::Out);
        let end = hh.t;
        *self.hand(right) = own;
        match h.at {
            Nook::Fist(x) => { s.fist(0, x, end - 0.1, 0.25, Some(1.0)); s.size(h.i, end + 0.15, 0.05, GONE, Ease::Line); }
            Nook::Lining => { let e = s.lay(h.i, end - 0.05, 0.30, at.off([0.0, -h.wide * 0.8, 0.0]), Quat::from_rotation_x(FRAC_PI_2 - 0.25) * h.lies, Ease::Soft, [0.0; 3]); s.size(h.i, e, 0.05, GONE, Ease::Line); }
            Nook::Sleeve(_) | Nook::Behind(_) => { s.size(h.i, end, 0.12, GONE, Ease::Line); }
            _ => {}
        }
        end
    }
    /// The one behind all the others. Nobody has said that there is one. The disc is laid between the wings; and it comes, slowly, by itself.
    fn last_one(&mut self, s: &mut Score, t: f32, keeps: bool) -> f32 {
        let g = self.gate;
        let b = self.part("last");
        let h = self.hid.iter().copied().find(|h| h.at == Nook::Last);
        self.disc.t = self.disc.t.max(t - 0.5);
        s.point(&self.disc, Way::With(g, Vec3::NEG_Z), 0.4);
        s.over(&mut self.disc, Spot::on(g, [0.0, 0.02, 0.22]), 0.50, Ease::Soft, [0.0, 0.12, 0.0]);
        s.to(&mut self.disc, Spot::on(g, [0.0, 0.0, 0.035]), 0.30, Ease::Stalk);
        s.wait(&mut self.disc, 0.35 + 0.6 * self.j.cruel);
        let q = self.disc.t;
        self.pricks(s, q - 0.25, 1.4);
        self.blinks(s, q - 0.2, 2.2);
        s.sound(q - 0.3, "arm.mill.beat", Spot::on(g, [0.0; 3]), 0.35, 1.2);
        s.to(&mut self.disc, Spot::on(g, [0.0, 0.17, 0.34]), 0.28, Ease::Out);
        self.says(s, q, "last");
        let long = 0.9 + 0.8 * self.j.cruel;
        s.shown(b, q, 0.05, true);
        let e = s.go(b, Dof::Z, q + 0.05, long, 0.265, Ease::Notch(3));
        for u in 0..3 { s.sound(q + 0.05 + long * (u as f32 + 0.3) / 3.0, "arm.mill.drawer", Spot::on(b, [0.0; 3]), 0.35, 1.5 - 0.15 * u as f32); }
        s.cue(e, What::Dread(0.35));
        let end = if let Some(h) = h {
            s.size(h.i, q + 0.10, 0.05, self.fit(&h), Ease::Line);
            self.answers(s, q + 0.3, "last");
            if keeps { self.looks_at(s, &h, e + 0.1) } else { self.has(s, &h, e + 0.1 + 0.3 * self.j.cruel, true) }
        } else {
            // ---- it is empty. But something has lain there, and for a long time
            let right = self.free();
            self.reaches(s, right, e - 0.3, 0.4, Spot::on(b, [0.0, 0.12, 0.05]), self.at([0.0, 1.1, 0.2]), Way::With(g, Vec3::new(0.0, -0.9, -0.35)), Ease::Soft);
            let hh = self.hand(right);
            s.open(hh, 0.12, 0.2, Ease::Soft);
            for u in 0..3 { s.to(hh, Spot::on(b, [0.0, -0.012, 0.02 - 0.02 * u as f32]), 0.16, Ease::Soft); s.to(hh, Spot::on(b, [0.0, 0.03, 0.02 - 0.02 * u as f32]), 0.16, Ease::Soft); }
            self.answers(s, e + 0.4, "empty");
            let q = self.hand(right).t;
            s.to(self.hand(right), Spot::on(b, [0.0, 0.20, 0.12]), 0.3, Ease::Out);
            q + 0.3
        };
        let q = s.go(b, Dof::Z, end - 0.1, 0.5, 0.0, Ease::Soft);
        s.shown(b, q, 0.05, false);
        end.max(q - 0.2)
    }
    /// What is in the drawers, one after another, now the one hand and now the other.
    fn empties(&mut self, s: &mut Score, t: f32, keeps: bool) -> f32 {
        let mut v: Vec<Hid> = self.hid.iter().copied().filter(|h| matches!(h.at, Nook::Wing(_))).collect();
        s.dice.shuffle(&mut v);
        // (both hands are at it at once: the second does not wait until the first has laid down what it has)
        let mut from = t;
        let mut end = t;
        for (n, h) in v.iter().enumerate() {
            let Nook::Wing(w) = h.at else { continue };
            let right = Self::on_side((self.across() * [-1.0f32, 1.0][w % 2]).x);
            from = from.max(self.hand(right).t - 0.1);
            let shows = !keeps && (self.j.things[h.i as usize].dear > 170 || n == 0 && self.j.cruel > 0.4);
            let e = if keeps { self.looks_at(s, h, from) } else { self.has(s, h, from, shows) };
            if n % 3 == 1 || v.len() == 1 { self.says(s, from + 0.5, "this"); }
            if n % 3 == 2 || v.len() < 3 && n == 0 { self.answers(s, from + 1.1, "that"); }
            if !keeps {
                // the drawer is tapped at the back, to see whether that was all
                let b = self.part(WINGS[w]);
                s.go(b, Dof::RX, from + 1.0, 0.10, 11.0, Ease::Hit);
                s.go(b, Dof::RX, from + 1.12, 0.3, 0.0, Ease::Soft);
            }
            from = e;
            end = end.max(e);
        }
        end
    }
    /// Whoever has nothing. It is solid, all of it; and then one does come upon something. It is not even locked. There is one drawer, and that is empty; but something has lain in it.
    fn nobody_has(&mut self, s: &mut Score, t: f32) {
        let t = self.sounds(s, t, true);
        let t = self.frames(s, t);
        s.open(&self.r, 0.8, 0.15, Ease::Out);
        s.to(&mut self.r, Spot::on(self.gate, [0.24, 0.12, 0.40]), 0.25, Ease::Out);
        for (n, x) in [("leaf.l", -1.0f32), ("leaf.r", 1.0)] { s.go(self.part(n), Dof::RY, t + 0.05, 0.50, x * -128.0, Ease::Soft); }
        s.shown(self.part("seam"), t + 0.1, 0.15, false);
        s.sound(t + 0.05, "arm.mill.latch", Spot::on(self.gate, [0.0; 3]), 0.5, 1.3);
        self.looks(s, t, 0.7, 34.0, 0.0, 0.30);
        self.says(s, t + 0.5, "nothing");
        let t = self.last_one(s, t + 0.35, false);
        for n in ["leaf.l", "leaf.r"] { s.go(self.part(n), Dof::RY, t - 0.05, 0.28, 0.0, Ease::Hit); }
        let i = light(self.rig, "seam");
        s.lamp(i, t + 0.2, 0.2, 0.0);
        s.sound(t + 0.22, "arm.mill.lid", Spot::on(self.gate, [0.0; 3]), 0.6, 1.0);
        let t = self.unframes(s, t + 0.26);
        self.looks(s, t - 0.5, 0.8, 22.0, 0.0, 0.05);
        self.ends(s, t - 0.2, "empty");
    }

    /// Key after key. One of them always fits.
    fn key_after_key(&mut self, s: &mut Score) {
        let t = self.begins(s);
        if self.hid.is_empty() { return self.nobody_has(s, t); }
        let t = self.others(s, t, false);
        // (whoever has nothing behind a hatch is gone over all the same: how is it to know?)
        let t = self.sounds(s, t + 0.1, false);
        let mut t = self.frames(s, t + 0.05);
        let mut order = [0usize, 1, 2, 3, 4];
        s.dice.shuffle(&mut order);
        let wrong = (s.dice.int(1, 2 + (self.j.cruel > 0.6) as i32) as usize).min(if self.hid.len() > 4 { 1 } else { 3 });
        self.says(s, t, "tries");
        for n in &order[..wrong] { t = self.tries(s, *n, t, false); }
        self.answers(s, t, "tries");
        let t = self.tries(s, order[wrong], t, true);
        self.says(s, t + 0.1, "fits");
        s.open(&self.r, 0.8, 0.15, Ease::Out);
        s.to(&mut self.r, Spot::on(self.gate, [0.30, 0.10, 0.42]), 0.35, Ease::Out);
        let t = self.unfolds(s, t + 0.15 + 0.4 * self.j.cruel, false);
        self.answers(s, t - 1.0, "opens");
        self.settles_up(s, t, order[wrong], "done");
    }
    /// All that comes after the doors have gone back: what is in them, the one behind them, shut, off, and away.
    fn settles_up(&mut self, s: &mut Score, t: f32, key: usize, done: &'static str) {
        let some = self.hid.iter().any(|h| matches!(h.at, Nook::Wing(_)));
        let t = if some { self.empties(s, t, false) } else { t };
        if s.dice.chance(0.7) { s.say(t, Voice::Watcher, "watches"); }
        let t = self.last_one(s, t, false);
        let t = self.folds(s, t);
        let t = self.unframes(s, t);
        self.hangs_back(s, key, t);
        self.ends(s, t, done);
    }
    /// The key that is still in the lock comes home by itself, when nobody looks.
    fn hangs_back(&self, s: &mut Score, key: usize, t: f32) {
        let b = self.part(TAKEN[key].0);
        s.shown(b, t + 1.0, 0.25, false);
        s.returns(self.rig, b, t + 1.4, 0.02, Ease::Line, [0.0; 3]);
        s.go(b, Dof::RY, t + 1.4, 0.02, 0.0, Ease::Line);
        s.shown(b, t + 1.7, 0.3, true);
    }

    /// By ear. The rings stand still, the lamp is turned down, the hall is asked to be quiet. A disc of bone beside the lock, and two picks; and when all three have given, the doors open by
    /// themselves, as if they had only waited to be asked properly.
    fn by_ear(&mut self, s: &mut Score) {
        let t = self.begins(s);
        if self.hid.is_empty() { return self.nobody_has(s, t); }
        let t = self.others(s, t, false);
        let t = self.sounds(s, t + 0.1, true);
        let t = self.frames(s, t + 0.05);
        self.says(s, t, "ear");
        let g = self.gate;
        let i = light(self.rig, "lamp.tool");
        s.lamp(i, t, 0.8, 0.30);
        s.sound(t + 0.2, "arm.mill.hush", Spot::On(self.part("face"), Vec3::ZERO), 0.4, 1.0);
        self.looks(s, t, 1.0, 34.0, 0.0, 0.34);
        self.disc.t = self.disc.t.max(t);
        s.point(&self.disc, Way::With(g, Vec3::NEG_Z), 0.4);
        s.over(&mut self.disc, Spot::on(g, [-0.060, 0.050, 0.14]), 0.6, Ease::Soft, [0.0, 0.12, 0.0]);
        s.to(&mut self.disc, Spot::on(g, [-0.060, 0.050, 0.030]), 0.35, Ease::Stalk);
        // ---- the left hand has the bent one in it and keeps it pressed; the right one feels about
        let c = self.at([0.0, 1.10, 0.2]);
        let hole = |x: f32, y: f32, z: f32| Spot::on(g, [x, y, 0.030 + z]);
        self.reaches(s, false, t + 0.1, 0.6, hole(-0.10, -0.10, 0.16), c, Way::With(g, Vec3::new(0.45, 0.55, -0.75)), Ease::Stalk);
        self.reaches(s, true, t + 0.3, 0.6, hole(0.12, 0.0, 0.18), c, Way::With(g, Vec3::new(-0.35, 0.10, -0.95)), Ease::Stalk);
        for h in [false, true] { let q = self.hand(h); s.open(q, 0.02, 0.3, Ease::Soft); }
        s.to(&mut self.l, hole(-0.006, -0.012, 0.004), 0.45, Ease::Stalk);
        s.to(&mut self.r, hole(0.004, 0.004, 0.006), 0.45, Ease::Stalk);
        let mut t = self.l.t.max(self.r.t).max(self.disc.t);
        s.fight(0, t - 0.5, 0.5, self.j.fight * 0.15);
        self.answers(s, t, "ear");
        // (each of the rings is one of the pins: it goes round, a tooth at a time, until something in there says yes)
        for q in 0..3 {
            let n = s.dice.int(3, 5 + (self.j.cruel * 3.0) as i32);
            let w = s.dice.sign();
            for u in 0..n {
                let was = s.now(self.part(RINGS[q].name), Dof::RZ, t);
                ring(s, self.rig, q, t, 0.12, was + w * [6.0, 7.5, 10.0][q] * if u + 1 == n { -1.0 } else { 1.0 });
                self.r.t = self.r.t.max(t);
                let o = s.dice.range(-12.0, 12.0);
                s.roll(&self.r, o, 0.10, Ease::Soft);
                let (a, b) = (s.dice.range(-0.004, 0.006), s.dice.range(0.002, 0.012));
                s.to(&mut self.r, hole(0.004 + a, 0.004 + b, 0.004), 0.11, Ease::Soft);
                s.sound(t + 0.10, "arm.mill.points", hole(0.0, 0.0, 0.0), 0.14, 1.2 + 0.05 * u as f32);
                t += s.dice.range(0.16, 0.34) * (1.0 + 0.6 * self.j.cruel);
            }
            // ---- one
            s.sound(t, "arm.mill.snick", hole(0.0, 0.0, 0.0), 0.5, 1.0 + 0.15 * q as f32);
            self.blinks(s, t, 1.9);
            self.blink_seam(s, t, 1.8);
            self.l.t = self.l.t.max(t);
            let d = -14.0 * (q + 1) as f32;
            s.roll(&self.l, d, 0.10, Ease::Hit);
            t += 0.35 + 0.35 * self.j.cruel;
        }
        // ---- the hands go away from it, open, as if they had nothing to do with it
        for (right, x) in [(false, -1.0f32), (true, 1.0)] { let h = self.hand(right); h.t = h.t.max(t); s.roll(h, 0.0, 0.4, Ease::Soft); s.open(h, 1.0, 0.5, Ease::Soft); s.to(h, hole(x * 0.42, 0.02, 0.40), 0.55, Ease::Soft); }
        self.disc.t = self.disc.t.max(t);
        s.to(&mut self.disc, hole(-0.10, 0.26, 0.30), 0.5, Ease::Soft);
        s.lamp(i, t + 0.3, 0.8, 1.0);
        let t = self.unfolds(s, t + 0.35 + 0.5 * self.j.cruel, false);
        self.answers(s, t - 1.0, "opens");
        self.settles_up(s, t, 0, "done");
    }

    /// With the bar. There is a queue.
    fn with_the_bar(&mut self, s: &mut Score) {
        self.m.tempo = 1.45;
        let t = self.begins(s);
        if self.hid.is_empty() { return self.nobody_has(s, t); }
        self.says(s, t, "bar");
        let t = self.others(s, t, false);
        let t = self.frames(s, t);
        let g = self.gate;
        // ---- it comes from its own side, and is set at the seam; three times its whole weight; the third time something gives that was not made to
        let at = Spot::on(g, [0.004, 0.035, 0.030]);
        let ways = [Vec3::new(0.42, -0.30, -0.86).normalize(), Vec3::new(0.78, -0.30, -0.55).normalize(), Vec3::new(0.94, -0.24, -0.22).normalize()];
        let b = &mut self.bar;
        b.t = b.t.max(t - 1.2);
        // (the frame is still on its way: so it comes to where that is going to be)
        let round = Quat::from_rotation_y(self.deg.to_radians());
        let near = Plate::place(self.j, self.deg, [-0.20, 1.24, 0.38]);
        s.point(b, Way::Dir(round * ways[0]), 0.7);
        s.over(b, Spot::At(near), 1.0, Ease::Soft, [0.35, 0.25, -0.25]);
        b.t = b.t.max(t - 0.2);
        s.to(b, at, 0.26, Ease::Hit);
        s.sound(b.t, "arm.mill.set", at, 0.6, 1.3);
        s.cue(b.t, What::Dread(0.4));
        let mut q = b.t;
        self.answers(s, q, "bar");
        for u in 0..3 {
            let b = &mut self.bar;
            let long = [0.30f32, 0.36, 0.42][u];
            s.point(b, Way::With(g, ways[(u + 1).min(2)]), long);
            s.shake(b, long, 0.004 + 0.002 * u as f32, 19.0);
            s.wait(b, long);
            q = b.t;
            s.sound(q - long * 0.6, "arm.mill.strain", at, 0.6 + 0.1 * u as f32, 1.0 - 0.08 * u as f32);
            for (n, x) in [("leaf.l", -1.0f32), ("leaf.r", 1.0)] { s.go(self.rig.bone(n), Dof::RY, q - long * 0.5, long * 0.5, x * -[4.0, 9.0, 15.0][u], Ease::Hit); }
            s.fx(q - 0.1, 0.25, Fx::Shards, at, [0.3, 0.2, -1.0], 0.5);
            // (they are pulled back by it, and the cuffs hold them)
            if u < 2 { s.point(&self.bar, Way::With(g, ways[0]), 0.16); s.wait(&mut self.bar, 0.18); for (n, x) in [("leaf.l", -1.0f32), ("leaf.r", 1.0)] { s.go(self.rig.bone(n), Dof::RY, q + 0.02, 0.14, x * -[1.5, 4.0, 9.0][u], Ease::Soft); } }
        }
        s.sound(q, "arm.mill.crack", at, 1.0, 1.0);
        s.cue(q, What::Jolt(0.18));
        s.cue(q, What::Hurt(0.12));
        s.fx(q, 0.4, Fx::Shards, at, [0.0, 0.5, -1.0], 1.2);
        s.fx(q, 0.5, Fx::Dust, at, [0.0, 0.3, -1.0], 0.8);
        s.to(&mut self.bar, Spot::on(g, [-0.42, 0.26, 0.40]), 0.30, Ease::Out);
        let end = self.unfolds(s, q, true);
        self.answers(s, end + 0.1, "opens");
        self.m.tempo = 1.75;
        let b = &mut self.bar;
        b.t = b.t.max(end);
        s.to(b, Spot::At(Vec3::new(1.55, 2.05, -0.10)), 0.6, Ease::Soft);
        let some = self.hid.iter().any(|h| matches!(h.at, Nook::Wing(_)));
        let t = if some { self.empties(s, end, false) } else { end };
        let t = self.last_one(s, t, false);
        let t = self.folds(s, t);
        // ---- they do not shut any more as they did. The flat of the bar, twice
        let b = &mut self.bar;
        b.t = b.t.max(t - 0.55);
        s.point(b, Way::With(g, Vec3::new(0.75, -0.10, -0.62)), 0.4);
        s.to(b, Spot::on(g, [-0.10, 0.03, 0.20]), 0.45, Ease::Soft);
        s.go(self.part("leaf.r"), Dof::RY, t - 0.05, 0.10, -11.0, Ease::Out);
        for u in 0..2 { let b = &mut self.bar; b.t = b.t.max(t + 0.08); s.to(b, Spot::on(g, [-0.03, 0.03, 0.045]), 0.10, Ease::Hit); let q = b.t; s.sound(q, "arm.mill.hammer", at, 0.7, 1.2 + 0.1 * u as f32); s.cue(q, What::Jolt(0.06)); s.go(self.part("leaf.r"), Dof::RY, q, 0.04, [-5.0, 0.0][u], Ease::Line); s.to(&mut self.bar, Spot::on(g, [-0.12, 0.05, 0.17]), 0.15, Ease::Out); }
        let q = self.bar.t;
        s.home(&mut self.bar, 1.0);
        let t = self.unframes(s, q);
        s.say(t + 0.4, Voice::Watcher, "watches");
        self.ends(s, t, "done");
    }

    /// The one they looked at. The face comes down to theirs, until the hole is an arm's length from their eyes; and one asks. Nobody can help looking.
    fn looked(&mut self, s: &mut Score) {
        let t = self.begins(s);
        let h = self.hid.iter().copied().find(|h| h.i == self.j.place).or_else(|| self.hid.iter().copied().max_by_key(|h| (self.j.things[h.i as usize].dear, h.i)));
        let eyes = self.at([0.0, 1.47, 0.0]);
        let low = (FACE[1] - eyes.y - 0.02).clamp(-0.35, 0.95);
        self.stoops(s, t - 0.3, 1.1, 0.0, 180.0 - self.deg, 0.62, low);
        s.sound(t + 0.2, "arm.mill.breath", Spot::On(self.part("face"), Vec3::ZERO), 0.3, 1.2);
        self.pricks(s, t + 0.6, 2.0);
        self.says(s, t + 0.7, "where");
        let i = light(self.rig, "iris");
        s.lamp(i, t + 0.6, 0.6, 1.7);
        s.go(self.part("iris"), Dof::Size, t + 0.6, 0.6, 0.4, Ease::Soft);
        // ---- they look straight in front of them. For as long as they can
        let hold = 1.3 + 1.0 * self.j.cruel + s.dice.range(0.0, 0.8);
        let face = Spot::On(self.part("iris"), Vec3::new(0.0, 0.0, -0.05));
        s.sees(0, t, Some(face));
        s.eyes(0, t, Some(face));
        self.answers(s, t + 0.7 + hold * 0.5, "where");
        let q = t + 0.7 + hold;
        let Some(h) = h else {
            // (and there is nothing that they could look at)
            let q = q - 0.8;
            for (u, x) in [0.3f32, -0.3, 0.0].into_iter().enumerate() { let q = q + 0.4 * u as f32; s.go(self.part("iris"), Dof::X, q, 0.12, x * 0.07, Ease::Snap); }
            self.says(s, q + 1.2, "nothing");
            self.answers(s, q + 2.2, "empty");
            s.eyes(0, q + 1.3, None);
            self.looks(s, q + 1.4, 0.8, 20.0, 0.0, 0.0);
            s.lamp(i, q + 1.4, 0.6, 1.0);
            s.go(self.part("iris"), Dof::Size, q + 1.4, 0.6, 0.0, Ease::Soft);
            let t = self.sounds(s, q + 1.7, false);
            self.ends(s, t, "empty");
            return;
        };
        // ---- there. It was no longer than a blink
        let c = self.place_of(&h);
        s.eyes(0, q, Some(Spot::At(c)));
        s.sees(0, q + 0.02, Some(Spot::At(c.lerp(eyes, 0.25))));
        s.eyes(0, q + 0.45, Some(face));
        s.sees(0, q + 0.5, Some(face));
        s.eyes(0, q + 1.6, None);
        let to = (c - eyes).normalize_or(Vec3::X);
        s.go(self.part("iris"), Dof::X, q + 0.16, 0.08, to.x * 0.026, Ease::Snap);
        s.go(self.part("iris"), Dof::Y, q + 0.16, 0.08, to.y * 0.030, Ease::Snap);
        s.sound(q + 0.17, "arm.mill.eye", Spot::On(self.part("iris"), Vec3::ZERO), 0.4, 1.0);
        s.cue(q + 0.2, What::Dread(0.45));
        self.blinks(s, q + 0.3, 2.2);
        self.says(s, q + 0.7, "there");
        self.answers(s, q + 1.6, "looked");
        s.go(self.part("iris"), Dof::Size, q + 1.1, 0.6, 0.0, Ease::Soft);
        // ---- and it gets that, and nothing else
        let t = q + 1.0;
        if matches!(h.at, Nook::Wing(_) | Nook::Last) {
            for q in &mut self.hid { if q.i == h.i { q.at = Nook::Last; } else if q.at == Nook::Last { q.at = Nook::Wing(0); } }
            let h = Hid { at: Nook::Last, ..h };
            let at = self.nook(&h);
            s.lay(h.i, 0.05, 0.02, at, self.lies(&h), Ease::Line, [0.0; 3]);
            let t = self.frames(s, t);
            let n = s.dice.below(5);
            let t = self.tries(s, n, t, true);
            s.open(&self.r, 0.8, 0.15, Ease::Out);
            s.to(&mut self.r, Spot::on(self.gate, [0.24, 0.10, 0.40]), 0.3, Ease::Out);
            for (n, x) in [("leaf.l", -1.0f32), ("leaf.r", 1.0)] { s.go(self.part(n), Dof::RY, t + 0.15, 0.55, x * -128.0, Ease::Soft); }
            s.shown(self.part("seam"), t + 0.2, 0.15, false);
            s.sound(t + 0.15, "arm.mill.latch", Spot::on(self.gate, [0.0; 3]), 0.6, 1.1);
            let t = self.last_one(s, t + 0.6, false);
            for n in ["leaf.l", "leaf.r"] { s.go(self.part(n), Dof::RY, t, 0.32, 0.0, Ease::Hit); }
            let sm = light(self.rig, "seam");
            s.lamp(sm, t + 0.2, 0.2, 0.0);
            let t = self.unframes(s, t + 0.35);
            self.hangs_back(s, n, t);
            self.looks(s, t - 1.0, 1.0, 20.0, 0.0, 0.05);
            s.lamp(i, t - 1.0, 0.6, 1.0);
            self.ends(s, t, "done");
        } else {
            self.looks(s, t, 1.0, 24.0, 0.0, 0.10);
            s.lamp(i, t, 0.8, 1.0);
            let t = self.finds(s, &h, t, false);
            if matches!(h.at, Nook::Sleeve(_)) { self.unslots(s, t); }
            self.ends(s, t, "done");
        }
    }

    /// Shut again. Every drawer out, every thing taken up and looked at, and laid in again as it lay. Nothing goes. It only has the key now.
    fn shut_again(&mut self, s: &mut Score) {
        let t = self.begins(s);
        if self.hid.is_empty() { return self.nobody_has(s, t); }
        self.says(s, t, "shut");
        let t = self.others(s, t, true);
        let t = self.sounds(s, t + 0.1, true);
        let t = self.frames(s, t + 0.05);
        let n = s.dice.below(5);
        let t = self.tries(s, n, t, true);
        self.says(s, t + 0.1, "fits");
        s.open(&self.r, 0.8, 0.15, Ease::Out);
        s.to(&mut self.r, Spot::on(self.gate, [0.30, 0.10, 0.42]), 0.35, Ease::Out);
        let t = self.unfolds(s, t + 0.2, false);
        self.answers(s, t - 1.0, "opens");
        let some = self.hid.iter().any(|h| matches!(h.at, Nook::Wing(_)));
        let t = if some { self.empties(s, t, true) } else { t };
        let t = self.last_one(s, t, true);
        s.deed(t, Deed::Ask);
        for h in self.hid.clone() { if matches!(h.at, Nook::Wing(_)) { s.size(h.i, t + 0.55, 0.05, GONE, Ease::Line); } else if h.at == Nook::Last { s.size(h.i, t + 0.25, 0.05, GONE, Ease::Line); } }
        let t = self.folds(s, t);
        s.deed(t, Deed::Serve(0));
        // ---- and now the key: back it is turned, twice; out it comes; and it is not given to them
        let key = self.part(TAKEN[n].0);
        let g = self.gate;
        let bow = Spot::on(g, [0.0, 0.004, 0.030 + 0.205]);
        self.reaches(s, true, t - 0.3, 0.45, Spot::on(g, [0.0, 0.004, 0.36]), self.at([0.0, 1.1, 0.3]), Way::With(g, Vec3::NEG_Z), Ease::Soft);
        let r = &mut self.r;
        r.t = r.t.max(t);
        s.to(r, bow, 0.2, Ease::Soft);
        s.open(r, 0.06, 0.1, Ease::Snap);
        for u in 0..2 { let to = -180.0 + 90.0 * (u + 1) as f32; s.go(key, Dof::RY, r.t, 0.28, to, Ease::Hit); s.roll(r, 90.0 * u as f32 - 90.0, 0.28, Ease::Hit); s.wait(r, 0.32); s.sound(r.t - 0.06, "arm.mill.keyturn", bow, 0.55, 1.1 - 0.12 * u as f32); }
        let hold = Spot::On(self.rig.arms[r.arm].tool, Vec3::new(0.0, -PICK + 0.020, 0.0));
        s.rides(self.rig, key, r.t, 0.04, hold, Quat::from_rotation_x(PI), Ease::Line, [0.0; 3]);
        s.wait(r, 0.06);
        s.to(r, Spot::on(g, [0.02, 0.05, 0.42]), 0.25, Ease::Out);
        // (it is shown to them: look, this one)
        let f = Vec3::new(0.42 + 0.08 * self.k, self.at([0.0, 1.44, 0.0]).y.max(0.9), -0.32);
        let r = &mut self.r;
        s.point(r, Way::dir([-0.4, 0.55, 0.25]), 0.4);
        s.over(r, Spot::At(f), 0.6, Ease::Soft, [0.20, 0.05, 0.0]);
        let q = r.t;
        s.wait(r, 0.6 + 0.8 * self.j.cruel);
        if self.j.awake { s.sees(0, q - 0.3, Some(Spot::On(key, Vec3::new(0.0, 0.1, 0.0)))); }
        self.answers(s, q + 0.4, "shut");
        let r = &mut self.r;
        let e = r.t;
        // ---- and hung on the ring
        let was = s.now(self.rig.bone(RINGS[0].name), Dof::RZ, e);
        let to = -TAKEN[n].1 + ((was + TAKEN[n].1) / 360.0).round() * 360.0;
        ring(s, self.rig, 0, e - 0.5, 0.5, to);
        let r = &mut self.r;
        s.point(r, Way::dir([0.35, 0.0, 0.9]), 0.5);
        s.over(r, Spot::At(Vec3::from(HUB) + Vec3::new(RINGS[0].r - 0.02, 0.0, -0.05)), 0.8, Ease::Soft, [0.2, 0.1, 0.0]);
        s.go(key, Dof::RY, r.t - 0.1, 0.1, 0.0, Ease::Line);
        s.returns(self.rig, key, r.t, 0.12, Ease::Soft, [0.0; 3]);
        s.open(r, 0.8, 0.15, Ease::Out);
        s.sound(r.t + 0.1, "arm.mill.hook", Spot::On(key, Vec3::ZERO), 0.45, 1.4);
        s.wait(r, 0.2);
        let t = r.t;
        let t = self.unframes(s, t);
        self.ends(s, t, "kept");
    }
}

pub const LINES: &[Line] = {
    use crate::score::Voice::*;
    use Temper::*;
    const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line { Line { who, about, temper, text } }
    &[
        // ---- whoever minds it
        l(Staff, "greets", Exact, "Good morning. If you would face the hall, please. The door is between the shoulders."),
        l(Staff, "greets", Fond, "Come along, my dear. Everybody has something. It only wants to know where."),
        l(Staff, "greets", Sour, "Face the hall. No, that's the wall. That's it."),
        l(Staff, "greets", Soft, "It doesn't take anything that isn't there. I'll be here the whole time."),
        l(Staff, "greets", Keen, "Three hundred keys! Do you know how often it's needed all three hundred? Twice!"),
        l(Staff, "greets", Any, "Good evening. No door is ever forced here. We have the keys."),
        l(Staff, "seam", Any, "There. That's always where it is, when they say that it isn't."),
        l(Staff, "seam", Exact, "One seam. Undeclared. I shall write undeclared."),
        l(Staff, "seam", Fond, "Look at that. Somebody has done that beautifully. One would never have known."),
        l(Staff, "seam", Sour, "No seam, they say. There's always a seam."),
        l(Staff, "seam", Soft, "It's all right. Nobody's cross with you. It's only that it's found it."),
        l(Staff, "seam", Keen, "Hear that? Hollow! I knew it was hollow!"),
        l(Staff, "tries", Any, "It doesn't guess. It only leaves out."),
        l(Staff, "tries", Exact, "Eighty-eight. Eighty-nine. One goes by the numbers."),
        l(Staff, "tries", Fond, "Not that one. Not to worry. It likes a lock that takes a while."),
        l(Staff, "tries", Sour, "It was the third one yesterday. It'll be the last one today."),
        l(Staff, "tries", Soft, "That click is only the brass. Brass does that."),
        l(Staff, "tries", Keen, "Bet you it's the one with the bent tooth! It's always the one with the bent tooth!"),
        l(Staff, "fits", Any, "And that's yours."),
        l(Staff, "fits", Exact, "Number one hundred and four. It has opened eleven of you."),
        l(Staff, "fits", Fond, "There we are. Did you hear? Somebody oiled that once."),
        l(Staff, "fits", Sour, "About time."),
        l(Staff, "fits", Soft, "That's it. That's the worst of it over."),
        l(Staff, "fits", Keen, "A hundred and twelve! It's a hundred and twelve! I'd said a hundred and twelve!"),
        l(Staff, "this", Any, "And one of those."),
        l(Staff, "this", Exact, "{thing}. One. Kept dry."),
        l(Staff, "this", Fond, "{thing}. Now what would you be wanting with that in there?"),
        l(Staff, "this", Sour, "They all think that they're the first."),
        l(Staff, "this", Soft, "I'll put it next to the others. So that they're together."),
        l(Staff, "this", Keen, "What's that one? Hold it up! Oh, hold it up!"),
        l(Staff, "last", Any, "There's always one more."),
        l(Staff, "last", Exact, "Behind the others. It is not on the drawing of you. It never is."),
        l(Staff, "last", Fond, "And who built you that one? You did that yourself, didn't you? With a spoon?"),
        l(Staff, "last", Sour, "Here it comes. Here's what all the fuss was about."),
        l(Staff, "last", Soft, "I'm sorry. I did hope that it wouldn't look there."),
        l(Staff, "last", Keen, "Another drawer! There's another drawer behind the drawer!"),
        l(Staff, "nothing", Any, "Nothing. We'll look once more."),
        l(Staff, "nothing", Exact, "Six of them, nothing in them. I write a nought six times."),
        l(Staff, "nothing", Fond, "All swept and tidy. Were you expecting somebody?"),
        l(Staff, "nothing", Sour, "All that for nothing."),
        l(Staff, "nothing", Soft, "Did you never keep anything? Not anything?"),
        l(Staff, "nothing", Keen, "Turn it over. Knock on it. There's got to be something!"),
        l(Staff, "ear", Any, "Quiet in the hall, please. It's listening."),
        l(Staff, "ear", Exact, "Nobody is to breathe on the third one. It is always the third one."),
        l(Staff, "ear", Fond, "No key for you. For you it puts its ear to the door."),
        l(Staff, "ear", Sour, "This is the slow way. I shall sit down."),
        l(Staff, "ear", Soft, "You can hold your breath, if you like. It hears better."),
        l(Staff, "ear", Keen, "Three clicks! Count! You can hear them from here!"),
        l(Staff, "bar", Any, "I'm afraid there's a queue."),
        l(Staff, "bar", Exact, "Eleven waiting. It is done with the bar from eight upward."),
        l(Staff, "bar", Fond, "I do beg your pardon. There's a key for this somewhere. There's always a key for it."),
        l(Staff, "bar", Sour, "Mind your head."),
        l(Staff, "bar", Soft, "It's very quick. It's loud, but it's very quick."),
        l(Staff, "bar", Keen, "Stand back, everybody. This one flies!"),
        l(Staff, "where", Any, "Where is it?"),
        l(Staff, "where", Exact, "You need not answer. Only keep your eyes open."),
        l(Staff, "where", Fond, "Now, where would I have hidden it, if I were you?"),
        l(Staff, "where", Sour, "Where is it? And don't look at it."),
        l(Staff, "where", Soft, "Look at the light. Only at the light. Don't think of anything."),
        l(Staff, "where", Keen, "They always look! Watch! They always, always look!"),
        l(Staff, "there", Any, "Thank you. That was all."),
        l(Staff, "there", Exact, "Noted."),
        l(Staff, "there", Fond, "There. You'd be no good at cards at all, would you?"),
        l(Staff, "there", Sour, "Every time."),
        l(Staff, "there", Soft, "Oh, don't. You couldn't help it. Nobody can."),
        l(Staff, "there", Keen, "Ha! Did you see that? Did you see?"),
        l(Staff, "shut", Any, "It'll all go back. That's what it says here. It'll all go back."),
        l(Staff, "shut", Exact, "Every piece out, every piece noted, every piece in. In that order."),
        l(Staff, "shut", Fond, "It's a visit. Think of it as a visit."),
        l(Staff, "shut", Soft, "You keep it. All of it. I looked at the form twice."),
        l(Staff, "kept", Any, "All there, just as it was. Only that it has the key now."),
        l(Staff, "kept", Exact, "Nothing removed. One key added. Sign for the key."),
        l(Staff, "kept", Fond, "It'll look after that for you. You'd only lose it."),
        l(Staff, "kept", Sour, "There. As if we'd never been."),
        l(Staff, "kept", Soft, "It won't use it. I don't think it'll use it."),
        l(Staff, "done", Any, "And there's no seam there. You were quite right."),
        l(Staff, "done", Exact, "Closed. Nothing to be seen. Next."),
        l(Staff, "done", Fond, "Good as new. And so much tidier."),
        l(Staff, "done", Sour, "Off you go. Next."),
        l(Staff, "done", Soft, "Go on, my dear. It's further on that you want to be careful."),
        l(Staff, "done", Keen, "Next one! Is that one hollow too?"),
        l(Staff, "empty", Any, "Well. One has to look."),
        l(Staff, "empty", Exact, "Nothing found. It is entered as nothing found, not as nothing there."),
        l(Staff, "empty", Fond, "An honest one. It doesn't know what to make of you."),
        l(Staff, "empty", Sour, "Could have told it that."),
        // ---- whoever has their back to it
        l(Victim, "here", Any, "Is that an eye? No. That's a keyhole. There's something in it."),
        l(Victim, "here", Any, "What are they all for? There can't be so many doors."),
        l(Victim, "here", Pleads, "I haven't hidden anything. Does one say that? I haven't, though."),
        l(Victim, "here", Bargains, "I can tell you which key it is. If I tell you, may I turn it myself?"),
        l(Victim, "here", Fights, "You'll find there's nothing to open."),
        l(Victim, "here", Talks, "My landlady had a bunch like that. She never found the right one either."),
        l(Victim, "here", Warns, "Whatever it asks you, look at your shoes. Only look at your shoes."),
        l(Victim, "here", Proud, "I have never needed to lock anything."),
        l(Victim, "here", Numb, "Keys. Yes. I had one, a moment ago."),
        l(Victim, "turned", Any, "What's that behind me? Is that the one with the keys?"),
        l(Victim, "turned", Pleads, "Couldn't I look? I'd be quieter if I could look."),
        l(Victim, "turned", Fights, "Come round here, where I can see you."),
        l(Victim, "turned", Talks, "It's not very polite, is it, one's back to everybody? Good evening, everybody."),
        l(Victim, "turned", Warns, "You can see it, all of you. Which key has it got? What does it say on it?"),
        l(Victim, "turned", Proud, "I should prefer to face whoever it is."),
        l(Victim, "turned", Numb, "It's warm there. Where the lamp is."),
        l(Victim, "seam", Any, "There's no seam there. I'd know."),
        l(Victim, "seam", Any, "That's always sounded like that. That's how I was made."),
        l(Victim, "seam", Pleads, "Please don't knock there. Anywhere else. Not there."),
        l(Victim, "seam", Bargains, "If you don't open it I'll tell you what's in it."),
        l(Victim, "seam", Fights, "That's welded. That's been welded for years. Try it, then."),
        l(Victim, "seam", Talks, "I dropped a spanner in there once. That'll be the spanner."),
        l(Victim, "seam", Warns, "It knows when you hold your breath, {next}. Breathe. Keep breathing."),
        l(Victim, "seam", Proud, "You are mistaken."),
        l(Victim, "seam", Numb, "Oh. There."),
        l(Victim, "tries", Any, "That isn't the key. Is it over? If there's no key for it, is it over?"),
        l(Victim, "tries", Pleads, "Not that one either. Please, not that one either."),
        l(Victim, "tries", Bargains, "It's lost. I threw it in the river. You could write that down."),
        l(Victim, "tries", Fights, "You'll be here till morning."),
        l(Victim, "tries", Talks, "They all jingle differently. I'd never have noticed, from in front."),
        l(Victim, "tries", Proud, "I can wait. I have nowhere to be."),
        l(Victim, "tries", Numb, "That one's cold. That one was colder."),
        l(Victim, "opens", Any, "There's a draught. There's a draught in my back."),
        l(Victim, "opens", Any, "How many are there? I only ever had the one."),
        l(Victim, "opens", Pleads, "Shut it again. Please. The dust gets in."),
        l(Victim, "opens", Fights, "That's not your cupboard. Get out of it."),
        l(Victim, "opens", Talks, "I must look like a sideboard."),
        l(Victim, "opens", Warns, "Don't look. All of you behind me, don't look in there."),
        l(Victim, "opens", Proud, "I hope that you are finding everything in order."),
        l(Victim, "opens", Numb, "So that's where that went."),
        l(Victim, "that", Any, "That's {thing}. That's only {thing}. There's nothing about it."),
        l(Victim, "that", Pleads, "I was keeping that for somebody."),
        l(Victim, "that", Bargains, "Take that. Take that, and look no further."),
        l(Victim, "that", Fights, "Put that down. That isn't yours to look at."),
        l(Victim, "that", Talks, "Oh, is that where it was? I looked for that all winter."),
        l(Victim, "that", Warns, "It goes from the left, {next}. Put it on the right."),
        l(Victim, "that", Proud, "I had meant to throw that away."),
        l(Victim, "that", Numb, "Yes. And that."),
        l(Victim, "last", Any, "How did it know about that one? Nobody knows about that one."),
        l(Victim, "last", Any, "I don't remember putting that there. Who put that there?"),
        l(Victim, "last", Pleads, "Not {thing}. Anything else. I'll work on Sundays. Not {thing}."),
        l(Victim, "last", Bargains, "You've had six. Six is plenty. Leave me that one, and we'll say it was six."),
        l(Victim, "last", Fights, "Don't you touch it. Don't you dare touch it."),
        l(Victim, "last", Talks, "It's nothing to look at. I just like to know that it's there."),
        l(Victim, "last", Warns, "It goes on looking when there's nothing left. {next}, let it find something. Let it find something early."),
        l(Victim, "last", Proud, "That one is mine."),
        l(Victim, "last", Numb, "I'd forgotten that. No. I hadn't."),
        l(Victim, "empty", Any, "There used to be something in there. One can still see it. Look, there, in the felt."),
        l(Victim, "empty", Pleads, "I gave it away. I'd have kept it, but I gave it away."),
        l(Victim, "empty", Fights, "I told you. I told you, and you wouldn't listen."),
        l(Victim, "empty", Talks, "I always meant to put something in there."),
        l(Victim, "empty", Proud, "You may shut it again."),
        l(Victim, "empty", Numb, "No. There's nobody in there."),
        l(Victim, "fist", Any, "It's only my hand. It's only how I hold my hand."),
        l(Victim, "fist", Pleads, "It bends them up one by one. Does it have to be one by one?"),
        l(Victim, "fist", Bargains, "I'll open it. Give me a moment, and I'll open it."),
        l(Victim, "fist", Fights, "You'll have to break them."),
        l(Victim, "fist", Talks, "It's cramp. I get cramp. It's nothing but cramp."),
        l(Victim, "fist", Proud, "I shall open my own hand, thank you."),
        l(Victim, "fist", Numb, "It won't open for me either."),
        l(Victim, "sleeve", Any, "There's nothing up my sleeve. People always say that, don't they?"),
        l(Victim, "sleeve", Fights, "That's my arm. That's not a cupboard."),
        l(Victim, "sleeve", Talks, "I used to keep a ticket in there. For the coach. One never knows."),
        l(Victim, "sleeve", Numb, "There's a slot in my arm? I never knew that there was a slot."),
        l(Victim, "lining", Any, "I sewed that up myself. In the dark. So that nobody would see."),
        l(Victim, "lining", Pleads, "Don't hold it to the light. Take it, but don't hold it to the light."),
        l(Victim, "lining", Fights, "That's sewn in. That's got nothing to do with you."),
        l(Victim, "lining", Talks, "It's only how it was mended."),
        l(Victim, "lining", Numb, "I know it by heart. You can have it."),
        l(Victim, "behind", Any, "This? I thought that one could see that."),
        l(Victim, "behind", Talks, "Well, one could hardly miss it. I was only holding it for somebody."),
        l(Victim, "behind", Fights, "That stays where it is."),
        l(Victim, "ear", Any, "It can hear that. It can hear what I'm thinking it can hear."),
        l(Victim, "ear", Pleads, "Hush. Oh, hush, all of me."),
        l(Victim, "ear", Fights, "La, la, la, la, la."),
        l(Victim, "ear", Talks, "Everybody's so quiet. One feels that one ought to cough."),
        l(Victim, "ear", Numb, "It's only listening. Nobody's done that for a long time."),
        l(Victim, "bar", Any, "That's not a key. Is that a crowbar? That's a crowbar."),
        l(Victim, "bar", Pleads, "There's a key. There must be a key, you've got three hundred!"),
        l(Victim, "bar", Fights, "That was a good door! You could have knocked!"),
        l(Victim, "bar", Talks, "It opens outward, I think. I do think that it opens outward."),
        l(Victim, "bar", Warns, "It's in a hurry. {next}, it's in a hurry, open it yourself!"),
        l(Victim, "bar", Proud, "One moment's patience would have done."),
        l(Victim, "bar", Numb, "That was the hinge."),
        l(Victim, "where", Any, "I'm not looking at anything. I'm looking at you."),
        l(Victim, "where", Pleads, "I don't know what you mean. I don't know what you mean by it."),
        l(Victim, "where", Fights, "Guess."),
        l(Victim, "where", Talks, "Lovely light. Do they do that with gas?"),
        l(Victim, "where", Warns, "Shut your eyes. {next}, when it asks you, shut your eyes."),
        l(Victim, "where", Proud, "I do not answer questions that are put through a keyhole."),
        l(Victim, "where", Numb, "Where I always put it."),
        l(Victim, "looked", Any, "I didn't. I didn't look. Did I look?"),
        l(Victim, "looked", Pleads, "That didn't count. I only blinked. That doesn't count!"),
        l(Victim, "looked", Fights, "That's cheating."),
        l(Victim, "looked", Talks, "Isn't that funny. One tells one's eyes not to, and there they go."),
        l(Victim, "looked", Proud, "I see. That will not happen again."),
        l(Victim, "looked", Numb, "Well, now it knows."),
        l(Victim, "shut", Any, "That's my key. Aren't you going to give me my key?"),
        l(Victim, "shut", Pleads, "I'd rather that you'd taken something. I'd rather that you'd taken something else."),
        l(Victim, "shut", Bargains, "You could have what's in there. For the key. I'd swap."),
        l(Victim, "shut", Fights, "Give it here."),
        l(Victim, "shut", Talks, "So now there are two of us who know how that opens."),
        l(Victim, "shut", Proud, "I trust that you will not abuse it."),
        l(Victim, "shut", Numb, "It's got a place on the ring. I saw it. Between two others."),
        l(Victim, "gone", Any, "There's a cold place between my shoulders. I can't reach it."),
        l(Victim, "gone", Pleads, "You'll put it somewhere dry?"),
        l(Victim, "gone", Fights, "I know what it looks like. I'll know it again anywhere."),
        l(Victim, "gone", Talks, "It feels as if I'd left something on. Do you know that feeling?"),
        l(Victim, "gone", Warns, "It's not the keys, {next}. It's the ears. Mind the ears."),
        l(Victim, "gone", Proud, "I hope that that was worth your trouble."),
        l(Victim, "gone", Numb, "I rattle less. Listen."),
        // ---- whoever comes next
        l(Watcher, "watches", Any, "That one said that there wasn't one. Said it to its face."),
        l(Watcher, "watches", Any, "All that, and nothing to be seen from outside. One would have said: somebody who travels light."),
        l(Watcher, "watches", Pleads, "Have I got a door like that? Would I know? How would one know?"),
        l(Watcher, "watches", Bargains, "I'll tell it where my door is. Then it needn't knock."),
        l(Watcher, "watches", Fights, "Shut it! Somebody shut that!"),
        l(Watcher, "watches", Talks, "I had a sewing box like that. Exactly like that."),
        l(Watcher, "watches", Warns, "It's the last one that it wants. All the others are only to be polite."),
        l(Watcher, "watches", Proud, "I shall look the other way. I should want them to."),
        l(Watcher, "watches", Numb, "That's what's in us, then."),
    ]
};
