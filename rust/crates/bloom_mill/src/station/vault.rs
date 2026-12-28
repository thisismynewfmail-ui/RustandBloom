//! A wall of faces from floor to ceiling, most of them with their eyes alight, under the ribs of something that must have been very large. Before it, between two
//! rails, a spine five metres high goes to and fro, and on that spine goes up and down what is left of the librarian: ribs, two arms, a neck that can be
//! long, a head, and a lamp on a stalk over its brow, by which it reads whoever it is looking at. (-21; runs it: head, `neck.0`)
//!
//! The racks themselves are furniture and the house puts them up: [`racks`] says where. [`place`] is the end of the neck in the n-th place: rack by rack from -x to +x,
//! the lower tier first, and in a rack as the furniture counts them. The desk says which place is meant by `Job::place`, and `Job::at` where that is; if `at` is nowhere
//! near the wall, the number counts.
//!
//! * `put`: who 0 comes by the robin and is put into `place`; stays there (`Keep`).
//! * `fetch`: who 0 is in `place` and leaves by the ring of cups (`kind` 0) or by the hatch to the Store (`kind` 1). `place` [`BY_THE_RING`]: they have only just come by the robin and are
//!   passing through: they are taken out of the cup, read, and sent on, and never hang there.
//! * `call`: nobody is touched. The row of `place` is called, from end to end; `many`: who of it is there, a bit each from -x on (0: all of them).
//! * `part`: who 0 is at `at` and is taken to `place` (or, if that is the same, as far off as there is).
//! * `wall`, `dark`: who 0.. are up to three who hang beside each other: `many`, bits 0..2, says which of the three in that rack and row; 0: only the one in `place`.
//!
//! `out.0`: the ring of cups; `out.1`: up the hatch: to the Store.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::J;
use crate::dice::{mix, stir};
use crate::kit::{Id, F, P3};
use crate::paint::Stuff;
use crate::phrases::Hands;
use crate::rig::{Cord, Join, Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{PI, TAU};

pub const MAKE: Make = Make {
    id: "vault",
    name: "the ossuary",
    sort: Sort::Station,
    room: [6.8, 5.0, 5.8],
    options: &[
        Choice { id: "put", name: "Put away", about: "By price. A quarter turn, a click, a label.", takes: takes::HEAD },
        Choice { id: "fetch", name: "Fetch", about: "By number, by name, or by face.", takes: takes::NOTHING },
        Choice { id: "call", name: "Call the row", about: "Each says its number. A gap is asked twice.", takes: takes::NOTHING },
        Choice { id: "part", name: "Put them apart", about: "Two who have begun to talk go to opposite ends.", takes: takes::NOTHING },
        Choice { id: "wall", name: "Face to the wall", about: "Half a turn. They can still hear.", takes: takes::NOTHING },
        Choice { id: "dark", name: "Put out a row", about: "The lids first, with one finger.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [2.3, -22.0, 5.0, 7.8],
};

// ------------------------------------------------------------------------------------------------ the wall

/// No place on the wall: whoever is to be sent on is in the robin's cup yet.
pub const BY_THE_RING: u8 = 255;
/// Where the necks end in a rack, from its middle on the floor, as the furniture has them.
const SIX: [P3; 6] = [[-0.644, 0.7875, -0.019], [0.0, 0.7875, -0.019], [0.644, 0.7875, -0.019], [-0.644, 1.519, -0.019], [0.0, 1.519, -0.019], [0.644, 1.519, -0.019]];
/// From rack to rack, from tier to tier, and how far back they stand.
const WIDE: f32 = 2.3;
const TIER: f32 = 2.15;
const BACK: f32 = 2.43;
/// The line the mast runs on.
const RAIL: f32 = 0.75;
/// How high the librarian's shoulders are in the rest pose, and how low and how high they can go.
const HIGH: f32 = 1.55;
const RUNS: [f32; 2] = [0.98, 3.86];

fn cols(s: &Spec) -> usize {
    ((s.long.max(WIDE) / WIDE).round() as usize).clamp(1, 8)
}
/// Half as long as the rails.
fn half(s: &Spec) -> f32 {
    s.long.clamp(5.6, 14.0) * 0.5
}
/// Where the racks stand, in the vault's own room: from -x to +x, the lower tier first. They look to -z.
pub fn racks(s: &Spec) -> Vec<Vec3> {
    let n = cols(s);
    (0..2).flat_map(|t| (0..n).map(move |c| Vec3::new((c as f32 - (n as f32 - 1.0) * 0.5) * WIDE, t as f32 * TIER, BACK))).collect()
}
/// The end of the neck in the n-th place.
pub fn place(s: &Spec, n: u16) -> Affine3A {
    let r = racks(s);
    Affine3A::from_translation(r[n as usize / 6 % r.len()] + Vec3::from(SIX[n as usize % 6]))
}
/// All the places of the row that one of them is in, from -x to +x.
fn row(s: &Spec, n: u16) -> Vec<Vec3> {
    let c = cols(s);
    let (tier, up) = (n as usize / 6 % (c * 2) / c, n as usize % 6 / 3);
    (0..c * 3).map(|i| place(s, ((tier * c + i / 3) * 6 + up * 3 + i % 3) as u16).translation.into()).collect()
}

// ------------------------------------------------------------------------------------------------ what my four stations share

/// An arm for somebody who has nothing but arms: where its foot is and which way up, how large, and where its hand is when nobody wants it, on whatever carries it. That place is
/// a small part of its own (`<arm>.rest`), which the habit moves; so a score finds the hand where the habit has left it. (Hands only know of parts that were made before them.)
#[allow(clippy::too_many_arguments)]
pub(super) fn limb(k: &mut Bench, name: &str, foot: P3, deg: P3, size: Size, look: Look, tool: Tool, home: P3, way: P3) -> usize {
    k.bone(&format!("{name}.rest"), home);
    let a = k.arm(name, foot, deg, size, look, tool);
    let f = k.bones[k.arms[a].foot as usize].rest;
    let on = k.bones[k.arms[a].foot as usize].on;
    let g = k.bones.iter().rfind(|b| b.on == on && b.name.ends_with(".rest")).map_or(Affine3A::IDENTITY, |b| b.rest);
    k.arms[a].home = (f.inverse().transform_point3(g.translation.into()), f.inverse().transform_vector3(Vec3::from(way)).normalize_or(Vec3::NEG_Y));
    a
}
fn at_rest(rig: &Rig, arm: &str) -> (usize, Id, Vec3) {
    let (a, g) = (rig.arm(arm), rig.bone(&format!("{arm}.rest")));
    (a, g, rig.bones[rig.arms[a].foot as usize].rest.transform_vector3(rig.arms[a].home.1))
}
/// In a habit: such a hand goes so far from where it rests, turned by so many degrees about x and z, its fingers so far open.
pub(super) fn idles(rig: &Rig, p: &mut Pose, arm: &str, by: Vec3, deg: [f32; 2], open: f32) {
    let (a, g, d) = at_rest(rig, arm);
    p.slide(g, by);
    p.turn(g, Vec3::X, deg[0]);
    p.turn(g, Vec3::Z, deg[1]);
    let (at, way) = (Spot::On(g, Vec3::ZERO), Way::With(g, d));
    p.reach[a] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: 0.0, open, shake: Vec3::ZERO });
}
/// In a score: the same hand, from there on.
pub(super) fn hand(s: &mut Score, rig: &Rig, arm: &str) -> Hand {
    let (a, g, d) = at_rest(rig, arm);
    s.rests(a, Spot::On(g, Vec3::ZERO), Way::With(g, d));
    s.hand(a)
}
/// A cord of so many links, tapering or not: roots, veins, wires that hang. Cheaper than a hose.
#[allow(clippy::too_many_arguments)]
pub(super) fn cord(k: &mut Bench, name: &str, a: (Id, P3, P3), b: (Id, P3, P3), long: f32, r: [f32; 2], n: usize, stiff: f32, m: Stuff) {
    let l = long / n as f32;
    let links: Vec<Id> = (0..n).map(|i| {
        let q = k.free_bone(format!("{name}.{i}"));
        let w = |t: f32| r[0] + (r[1] - r[0]) * (i as f32 + t) / n as f32;
        k.on(q, |k| {
            let ring = |y: f32, r: f32| Bench::round(Vec3::Y * y, Vec3::Y, r, 5);
            k.skin(&[ring(-l * 0.58, w(0.0) * 0.80), ring(-l * 0.10, w(0.4)), ring(l * 0.22, w(0.6)), ring(l * 0.58, w(1.0) * 0.80)], [false, false], m);
        });
        q
    }).collect();
    k.joins.push(Join::Cord(Cord { links, a: (a.0, a.1.into(), a.2.into()), b: (b.0, b.1.into(), b.2.into()), long, stiff, hang: 1.0, chain: false, live: 0.004 }));
}
/// A step that is taken now and then: `clock` in turns of so many seconds; says which turn it is and how far into it.
pub(super) fn turn_of(clock: f32, long: f32) -> (i32, f32) {
    let k = (clock / long).floor();
    (k as i32, clock - k * long)
}
pub(super) fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// 0 .. 1 by a number and a purpose.
pub(super) fn toss(k: i32, seed: u64) -> f32 {
    (mix(seed ^ (k as u32 as u64) << 20) >> 40) as f32 / 16_777_216.0
}
/// How much of a habit there is while a score runs: it goes home in the first seconds; and after a job it begins again gently, if the game says how long it has been empty.
pub(super) fn left_alone(n: &Now) -> f32 {
    match n.t { Some(t) => 1.0 - soft(t / 2.2), None if n.clocks.empty >= 0.0 => soft(n.clocks.empty / 3.5), None => 1.0 }
}

// ------------------------------------------------------------------------------------------------ building it

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let light = if black { (S::LAMP_COLD, [0.45, 0.72, 1.0]) } else { (S::LAMP_AMBER, [1.0, 0.70, 0.36]) };
    let (w, n) = (half(s), cols(s));
    let mut d = k.dice.fork("bones");
    // ---- a socket of bone round every face: grown, not drawn, so no two of them are quite the same
    for (i, r) in racks(s).into_iter().enumerate() {
        for (j, q) in SIX.into_iter().enumerate() {
            let c = r + Vec3::from(q) + Vec3::new(0.0, 0.215, -0.235);
            let (rx, ry, tilt) = (d.range(0.305, 0.330), d.range(0.300, 0.325), d.range(-0.10, 0.10));
            let mended = s.variant > 0 && (i * 6 + j) % 17 == 5 * s.variant as usize;
            let ring: Vec<(Vec3, f32)> = (0..=11).map(|a| {
                let t = a as f32 / 11.0 * TAU + tilt - PI * 0.5;
                // (thickest over the brow, and it stands out there)
                let brow = (t.sin() * 0.5 + 0.5).powi(2);
                let lump = d.range(-0.006, 0.010);
                (c + Vec3::new(t.cos() * rx, t.sin() * ry, 0.05 - 0.085 * brow), 0.030 + 0.034 * brow + lump)
            }).collect();
            k.gut(&ring, if n > 4 { 5 } else { 6 }, if mended { S::STEEL } else { bone });
        }
        // the ridge over a tier, and what it comes down to between the eyes
        let y = r.y + 2.06;
        k.gut(&[(Vec3::new(r.x - 1.12, y - 0.02, 2.24), 0.055), (Vec3::new(r.x - 0.62, y + 0.07, 2.12), 0.085), (Vec3::new(r.x, y + 0.02, 2.08), 0.070), (Vec3::new(r.x + 0.62, y + 0.07, 2.12), 0.085), (Vec3::new(r.x + 1.12, y - 0.02, 2.24), 0.055)], 7, bone);
        for x in [-0.322f32, 0.322] { k.gut(&[(Vec3::new(r.x + x, y + 0.04, 2.12), 0.050), (Vec3::new(r.x + x, y - 0.26, 2.13), 0.034), (Vec3::new(r.x + x, y - 0.52, 2.17), 0.014)], 5, bone); }
    }
    // ---- long bones between the racks, with a light behind each: the wall is seen by what stands before it
    for c in 0..=n {
        let end = c == 0 || c == n;
        let x = (c as f32 - n as f32 * 0.5) * WIDE;
        let x = if end { x.signum() * (n as f32 * 0.5 * WIDE - 0.11) } else { x };
        let z = if end { 2.10 } else { 2.24 };
        let g = |y: f32, dz: f32, r: f32| (Vec3::new(x, y, z + dz), r * if end { 0.82 } else { 1.0 });
        k.gut(&[g(0.0, 0.05, 0.13), g(0.12, 0.03, 0.11), g(0.5, 0.0, 0.070), g(1.5, 0.0, 0.066), g(2.0, -0.02, 0.105), g(2.14, -0.03, 0.125), g(2.30, -0.02, 0.100), g(2.8, 0.0, 0.068), g(3.8, 0.0, 0.066), g(4.35, 0.04, 0.115), g(4.62, 0.12, 0.13)], 7, bone);
        k.tube([x, 0.35, 2.64], [x, 4.30, 2.64], 0.030, 5, light.0.lit(if black { 0.9 } else { 0.55 }));
        for y in [0.42f32, 2.15, 4.24] { k.beam([x, y, z], [x, y, 2.68], 0.05, 0.05, S::IRON); }
        if c % 2 == 0 || black { k.lamp([x, if c % 2 == 0 { 1.3 } else { 3.2 }, 2.45], light.1.map(|v| v * if black { 1.1 } else { 0.55 }), if black { 3.4 } else { 2.2 }); }
    }
    // ---- and over all of it a spine lying down, with its ribs reaching forward over whoever stands here
    let v = if n > 4 { 0.54 } else { 0.42 };
    k.spine(&[[-w - 0.1, 4.70, 2.44], [w + 0.1, 4.70, 2.44]], [0.0, 0.75, -0.6], v, v, bone);
    let m = n * 2 + 1;
    for i in 0..m {
        let x = (i as f32 - n as f32) * WIDE * 0.5 * 0.985;
        let q = d.range(-0.10, 0.10);
        let broken = i == 1 + s.variant as usize;
        let mended = i == m - 2 - s.variant as usize;
        let mut path = vec![(Vec3::new(x, 4.72, 2.36), 0.080), (Vec3::new(x, 5.16, 2.10), 0.084), (Vec3::new(x, 5.52, 1.50), 0.076), (Vec3::new(x, 5.62, RAIL), 0.068)];
        if !broken { path.extend([(Vec3::new(x + q * 0.4, 5.46, -0.05), 0.056), (Vec3::new(x + q, 5.02, -0.74), 0.043), (Vec3::new(x + q * 1.6, 4.42, -1.12), 0.028), (Vec3::new(x + q * 2.0, 3.94, -1.16), 0.009)]); } else { path.push((Vec3::new(x, 5.54, 0.42), 0.050)); }
        k.gut(&path, 6, if mended { S::PLATE_RUST } else { bone });
        k.cube([x, 5.485, RAIL], [0.07, 0.14, 0.10], S::IRON);
        if mended { for j in [1usize, 2, 4] { let (p, r) = path[j]; k.tube((p - Vec3::Z * 0.05).into(), (p + Vec3::Z * 0.05).into(), r * 1.25, 6, S::HIDE); } }
        if i % 2 == 1 && !broken { k.tendons([x, 5.55, RAIL + 0.1], [x - 0.5, 4.86, 2.36], [x + 0.5, 4.86, 2.36], 4, 0.016, S::SINEW_DARK); }
    }
    // ---- two rails below, one above
    k.stand([0.0, 0.0, RAIL], [w * 2.0, 0.035, 0.66], S::PLATE_DARK).band(F::Top, 0.0, 0.07, S::HAZARD);
    for z in [-0.17f32, 0.17] { k.beam([-w, 0.065, RAIL + z], [w, 0.065, RAIL + z], 0.055, 0.075, S::STEEL); }
    k.ibeam([-w, 5.30, RAIL], [w, 5.30, RAIL], 0.20, 0.22, S::IRON);
    for x in [-w + 0.05, w - 0.05] { k.stand([x, 0.0, RAIL], [0.10, 0.30, 0.42], S::HAZARD); }

    mast(k, s, bone, light);

    // ---- where they come and go
    robin::build(k, s, [w - 1.5, 0.95, -0.42]);
    let hx = -w + 0.55;
    k.moved([hx, 0.0, -0.32], |k| {
        k.stand([0.0, 0.0, 0.0], [0.72, 0.14, 0.66], S::PLATE_DARK).band(F::Sides, 0.02, 0.05, S::HAZARD);
        for (x, z) in [(-0.31f32, 0.28f32), (0.31, 0.28)] { k.beam([x, 0.1, z], [x, 5.35, z], 0.055, 0.055, S::IRON); }
        k.both(|k| { k.gut(&[(Vec3::new(0.31, 0.12, -0.24), 0.045), (Vec3::new(0.34, 0.60, -0.27), 0.030), (Vec3::new(0.30, 0.92, -0.22), 0.040)], 6, bone); });
        k.beam([-0.34, 5.30, 0.28], [0.34, 5.30, 0.28], 0.07, 0.09, S::IRON);
        k.sheet([-0.30, 1.9, 0.29], [0.60, 0.0, 0.0], [0.0, -1.74, 0.0], S::GRILLE);
        k.cube([0.0, 2.02, 0.26], [0.66, 0.22, 0.04], S::ENAMEL).draw(F::Front, |t, _| t.write(2, 1, "STORE", 1, [44, 30, 24, 255]));
        k.block([0.0, 0.0, 0.0], [0.72, 1.6, 0.66]);
    });
    k.part("hatch", [hx, 0.20, -0.32], |k| {
        k.cube([0.0, 0.0, 0.0], [0.56, 0.05, 0.50], S::STEEL);
        for x in [-0.27f32, 0.27] { k.beam([x, 0.0, 0.22], [x, 1.62, 0.22], 0.035, 0.035, S::BRASS); }
        k.beam([-0.27, 1.60, 0.22], [0.27, 1.60, 0.22], 0.035, 0.035, S::BRASS);
        k.gut(&[(Vec3::new(0.0, 0.0, 0.0), 0.10), (Vec3::new(0.0, 0.25, 0.02), 0.06), (Vec3::new(0.0, 0.60, 0.0), 0.055), (Vec3::new(0.0, 0.90, 0.0), 0.10), (Vec3::new(0.0, 0.95, 0.0), 0.105)], 8, if black { S::BLACK_IRON } else { S::GULLET });
        k.lathe([0.0, 0.93, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.115, 0.02], [0.10, 0.045]], 10, S::BRASS);
        k.socket("hatch.neck", [0.0, 0.98, 0.0], [0.0, 1.0, 0.0]);
    });
    k.socket("out.1", [hx, 5.2, -0.32], [0.0, 1.0, 0.0]);
}

/// The spine, and the librarian on it. Its own front is at -z; at the wall it stands turned about.
fn mast(k: &mut Bench, s: &Spec, bone: Stuff, light: (Stuff, [f32; 3])) {
    let black = s.house == 1;
    let mast = k.part("mast", [0.0, 0.0, RAIL], |k| {
        k.cube([0.0, 0.245, 0.0], [0.64, 0.17, 0.44], S::PLATE_RUST).panel(F::Sides, 0.03);
        k.taper([0.0, 0.33, 0.0], [0.46, 0.40], [0.0, 0.56, 0.0], [0.24, 0.24], S::BLACK_IRON);
        k.tube([-0.18, 0.40, -0.24], [0.20, 0.40, -0.24], 0.085, 8, S::PLATE_DARK);
        k.spine(&[[0.0, 0.50, 0.0], [0.0, 2.6, 0.03], [0.0, 5.02, 0.0]], [0.0, 0.0, -1.0], 0.40, 0.30, bone);
        k.both(|k| {
            k.tube([0.185, 0.34, 0.05], [0.185, 5.08, 0.05], 0.020, 6, S::ROD);
            k.gut(&[(Vec3::new(0.10, 0.45, 0.10), 0.045), (Vec3::new(0.13, 1.6, 0.12), 0.030), (Vec3::new(0.10, 3.4, 0.11), 0.036), (Vec3::new(0.06, 5.0, 0.06), 0.018)], 6, S::SINEW_DARK);
        });
        k.cube([0.0, 5.10, 0.0], [0.56, 0.12, 0.34], S::PLATE_DARK);
        for x in [-0.20f32, 0.20] { for z in [-0.135f32, 0.135] { k.tube([x, 5.15, z], [x, 5.36, z], 0.045, 7, S::STEEL); } }
    });
    for (i, x) in [-0.21f32, 0.21].into_iter().enumerate() {
        k.on(mast, |k| { k.part(&format!("axle{i}"), [x, 0.185, 0.0], |k| { k.tube([0.0, 0.0, -0.21], [0.0, 0.0, 0.21], 0.022, 6, S::IRON); for z in [-0.17f32, 0.17] { k.tube([0.0, 0.0, z - 0.032], [0.0, 0.0, z + 0.032], 0.082, 9, S::STEEL); k.cube([0.0, 0.045, z - 0.034 * z.signum()], [0.02, 0.05, 0.01], S::HAZARD); } }); });
    }
    let car = k.on(mast, |k| k.part("car", [0.0, HIGH, 0.0], |k| {
        for y in [-0.24f32, 0.12] { k.lathe([0.0, y, 0.0], [0.0, 1.0, 0.0], &[[0.215, 0.0], [0.245, 0.02], [0.245, 0.09], [0.215, 0.11]], 10, S::IRON); }
        k.both(|k| { k.beam([0.225, -0.20, 0.05], [0.225, 0.20, 0.05], 0.05, 0.07, S::BLACK_IRON); });
    }));
    cord(k, "vein", (mast, [0.24, 4.78, -0.10], [0.2, -0.9, -0.1]), (car, [0.26, 0.10, 0.06], [0.5, -0.2, 0.2]), 4.0, [0.036, 0.030], 24, 0.12, S::HOSE);
    cord(k, "nerve", (mast, [-0.22, 4.86, 0.10], [-0.2, -0.9, 0.2]), (car, [-0.26, 0.10, 0.06], [-0.5, -0.2, 0.3]), 4.3, [0.018, 0.018], 20, 0.12, S::SINEW);
    let torso = k.on(car, |k| k.part("torso", [0.0, 0.0, 0.0], |k| {
        // ---- a chest: four pairs of ribs round the spine it runs on, a breastbone, collar bones
        k.ribs([0.0, -0.30, 0.10], [0.0, 0.20, 0.10], [0.0, 0.0, 1.0], 5, 0.78, 0.60, 0.027, bone);
        k.gut(&[(Vec3::new(0.0, 0.26, -0.40), 0.040), (Vec3::new(0.0, 0.06, -0.50), 0.030), (Vec3::new(0.0, -0.20, -0.50), 0.034), (Vec3::new(0.0, -0.36, -0.42), 0.014)], 6, bone);
        k.both(|k| {
            k.gut(&[(Vec3::new(0.0, 0.25, -0.40), 0.032), (Vec3::new(0.16, 0.30, -0.30), 0.028), (Vec3::new(0.30, 0.27, -0.10), 0.036), (Vec3::new(0.34, 0.23, 0.02), 0.050), (Vec3::new(0.24, 0.24, 0.16), 0.040), (Vec3::new(0.10, 0.20, 0.25), 0.030)], 6, bone);
            k.lathe([0.34, 0.17, -0.02], [0.0, 1.0, 0.0], &[[0.055, 0.0], [0.085, 0.03], [0.080, 0.10], [0.04, 0.14]], 8, S::IRON);
        });
        k.lathe([0.0, 0.20, 0.0], [0.0, 1.0, 0.0], &[[0.24, 0.0], [0.255, 0.02], [0.20, 0.09], [0.12, 0.13]], 10, S::BLACK_IRON);
        k.tendons([0.0, 0.28, 0.02], [-0.32, 0.24, -0.04], [0.32, 0.24, -0.04], 5, 0.020, S::SINEW);
        // ---- on its back a cabinet with everybody's cards in it
        k.cube([0.0, -0.17, 0.44], [0.50, 0.44, 0.24], S::ENAMEL_GREEN).vents(F::Back, [0.03, 0.03], [0.20, 0.11], [0.235, 0.14], [2, 3], [18, 22, 19, 255]);
        k.both(|k| { k.beam([0.20, 0.10, 0.10], [0.20, 0.06, 0.36], 0.05, 0.05, S::IRON); });
        for (i, y) in [-0.035f32, -0.175, -0.315].into_iter().enumerate() { for (j, x) in [-0.118f32, 0.118].into_iter().enumerate() {
            let b = k.bone(&format!("drawer{}", i * 2 + j), [x, y, 0.55]);
            k.on(b, |k| {
                k.cube([0.0, 0.0, 0.018], [0.205, 0.118, 0.020], S::ENAMEL);
                k.cube([0.0, 0.0, -0.09], [0.180, 0.090, 0.20], S::HIDE).clad(F::Top, S::ENAMEL.weave(crate::paint::Weave::Rings(2)));
                k.cube([0.0, -0.02, 0.036], [0.07, 0.022, 0.022], S::BRASS);
            });
        } }
    }));
    // ---- what beats in it
    k.on(torso, |k| { k.part("heart", [0.05, -0.02, -0.30], |k| { k.loft(&[([0.0, -0.10, 0.0], [0.05, 0.05], 2.0), ([0.0, -0.04, 0.0], [0.15, 0.13], 2.2), ([0.01, 0.05, 0.0], [0.16, 0.14], 2.2), ([0.0, 0.11, 0.0], [0.07, 0.06], 2.0)], [0.0, 1.0, 0.0], 7, S::SINEW); k.pipe(&[[0.0, 0.08, 0.0], [-0.03, 0.17, 0.05], [-0.05, 0.25, 0.16]], 0.022, 5, S::HOSE); }); });
    // ---- a neck of its own, in three, and whoever it is
    let mut on = torso;
    for (i, (at, long)) in [([0.0, 0.31, -0.04], 0.13f32), ([0.0, 0.13, 0.0], 0.13), ([0.0, 0.13, 0.0], 0.12)].into_iter().enumerate() {
        on = k.on(on, |k| k.part(&format!("nk{i}"), at, |k| {
            let one = k.vertebra(bone);
            let w = 0.155 - 0.015 * i as f32;
            for j in 0..2 { k.put(&one, Affine3A::from_scale_rotation_translation(Vec3::new(w, long * 0.55, w), Quat::IDENTITY, Vec3::Y * long * (0.25 + 0.5 * j as f32))); }
            k.tube([0.0, -0.02, 0.0], [0.0, long + 0.02, 0.0], w * 0.34, 6, S::SINEW_DARK);
        }));
    }
    k.on(on, |k| { throat::throat_in(k, 0, [0.0, 0.255, 0.0], true, s.house); });
    // ---- a lamp on a stalk that comes up out of its back and hangs before its brow, as deep down in the sea
    let stalk = k.on(torso, |k| k.part("stalk", [0.0, 0.25, 0.22], |k| {
        k.gut(&[(Vec3::new(0.0, -0.04, 0.0), 0.036), (Vec3::new(0.0, 0.45, 0.17), 0.026), (Vec3::new(0.0, 0.95, 0.14), 0.021), (Vec3::new(0.0, 1.30, -0.12), 0.018), (Vec3::new(0.0, 1.38, -0.52), 0.014), (Vec3::new(0.0, 1.24, -0.86), 0.010)], 6, bone);
        for i in 0..4 { let t = i as f32 / 3.0; k.talon([0.0, 0.40 + 0.72 * t, 0.17 - 0.22 * t * t], [0.0, 0.4, 1.0], [0.0, 1.0, 0.0], 0.10 - 0.04 * t, 0.012, bone); }
        k.pipe(&[[0.03, 0.0, 0.02], [0.035, 0.55, 0.17], [0.03, 1.12, 0.03], [0.02, 1.36, -0.34], [0.01, 1.24, -0.84]], 0.007, 4, S::HOSE);
    }));
    k.on(stalk, |k| {
        k.part("lure", [0.0, 1.235, -0.875], |k| {
            k.tube([0.0, 0.02, 0.0], [0.0, -0.05, 0.0], 0.016, 6, S::BRASS);
            k.lathe([0.0, -0.04, 0.0], [0.0, -1.0, 0.0], &[[0.022, 0.0], [0.040, 0.03], [0.046, 0.075], [0.026, 0.125], [0.0, 0.14]], 8, light.0.lit(1.1));
            for i in 0..4 { let a = i as f32 / 4.0 * TAU + 0.4; let (sn, c) = a.sin_cos(); k.gut(&[(Vec3::new(sn * 0.022, -0.035, c * 0.022), 0.008), (Vec3::new(sn * 0.066, -0.075, c * 0.066), 0.007), (Vec3::new(sn * 0.060, -0.135, c * 0.060), 0.005), (Vec3::new(sn * 0.030, -0.180, c * 0.030), 0.002)], 4, bone); }
            k.lamp([0.0, -0.12, -0.05], if black { [0.62, 0.84, 1.0] } else { [1.0, 0.78, 0.46] }, 4.6);
        });
    });
    // ---- two arms. One holds, by the neck: a ring with three fingers. The ring goes where it is told, always upright, and the arm goes with it
    k.bare = true;
    let hold = k.on(torso, |k| k.bone("hold", HOLD));
    let grip = k.on(hold, |k| k.bone("grip", [0.0; 3]));
    k.on(hold, |k| { k.lathe([0.0, -0.045, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.050, 0.006], [0.050, 0.016], [0.030, 0.022]], 8, S::IRON); for q in [-1.0f32, 1.0] { k.beam([q * 0.035, -0.036, 0.0], [q * 0.070, -0.036, 0.135], 0.022, 0.018, S::STEEL); } });
    k.on(grip, |k| {
        for i in 0..12 { let a = |i: f32| i / 12.0 * TAU; let q = |a: f32| [a.sin() * 0.122, -0.030, a.cos() * 0.122]; k.beam(q(a(i as f32 - 0.04)), q(a(i as f32 + 1.04)), 0.020, 0.022, S::BRASS); }
        for (i, deg) in [112.0f32, -112.0, 0.0].into_iter().enumerate() {
            let (sn, c) = deg.to_radians().sin_cos();
            k.part_r(FINGER[i], [sn * 0.120, -0.03, c * 0.120], [0.0, deg, 0.0], |k| {
                k.tube([-0.022, 0.0, 0.0], [0.022, 0.0, 0.0], 0.016, 6, S::STEEL);
                k.gut(&[(Vec3::ZERO, 0.015), (Vec3::new(0.0, 0.055, 0.070), 0.017), (Vec3::new(0.0, 0.15, 0.105), 0.014), (Vec3::new(0.0, 0.25, 0.085), 0.010), (Vec3::new(0.0, 0.31, 0.050), 0.004)], 5, bone);
            });
        }
    });
    let claw = k.on(torso, |k| limb(k, "claw", [0.34, 0.23, -0.02], [180.0, 0.0, 0.0], Size { upper: 0.84, fore: 0.80, heft: 0.125 }, if black { Look::Mill } else { Look::Bone }, Tool::Bare(0.20), [HOLD[0], HOLD[1] - 0.036, HOLD[2] + 0.13], [0.0, -TILT, -1.0]));
    let tool = k.arms[claw].tool;
    k.on(tool, |k| { k.lathe([0.0, -0.04, 0.0], [0.0, -1.0, 0.0], &[[0.028, 0.0], [0.044, 0.03], [0.040, 0.10], [0.026, 0.14]], 8, S::STEEL); });
    // ---- and one points, taps, dusts, and lays a finger on lips: a single long finger
    let quill = k.on(torso, |k| limb(k, "quill", [-0.34, 0.23, -0.02], [180.0, 0.0, 0.0], Size { upper: 0.80, fore: 0.80, heft: 0.080 }, Look::Insect, Tool::Bare(0.06), [-0.22, 0.12, -0.52], [0.25, 0.45, -1.0]));
    k.arms[quill].l3 = 0.30;
    let tool = k.arms[quill].tool;
    k.on(tool, |k| {
        k.gut(&[(Vec3::new(0.0, -0.03, 0.0), 0.024), (Vec3::new(0.0, -0.09, -0.012), 0.020), (Vec3::new(0.0, -0.105, -0.012), 0.023), (Vec3::new(0.0, -0.19, 0.0), 0.014), (Vec3::new(0.0, -0.205, 0.0), 0.017), (Vec3::new(0.0, -0.285, 0.012), 0.008), (Vec3::new(0.0, -0.30, 0.016), 0.004)], 6, bone);
        for (x, z, l) in [(0.026f32, 0.0f32, 0.10f32), (-0.024, 0.004, 0.085), (0.0, 0.028, 0.075)] { k.gut(&[(Vec3::new(x * 0.6, -0.03, z * 0.6), 0.014), (Vec3::new(x * 1.5, -0.03 - l * 0.6, z * 1.4), 0.012), (Vec3::new(x * 0.8, -0.03 - l * 0.75, z + 0.03), 0.006)], 5, bone); }
        k.cube([0.0, -0.135, -0.006], [0.044, 0.018, 0.044], S::BRASS);
    });
    k.bare = false;
}
/// Its forearm comes a little from above.
const TILT: f32 = 0.22;
/// Where what it holds is when it holds it before itself, from the middle of its chest.
const HOLD: P3 = [0.22, 0.12, -0.66];

// ------------------------------------------------------------------------------------------------ what it does by itself

/// Where it is of its own accord: from place to place, two or three seconds on the way, four before it; and what it does there.
struct Stroll { x: f32, y: f32, there: f32, what: i32, side: f32 }
fn strolls(s: &Spec, clock: f32, seed: u64) -> Stroll {
    const LONG: f32 = 7.4;
    let n = (racks(s).len() * 6) as f32;
    let at = |k: i32| {
        // (as somebody goes along a shelf: mostly to a neighbour, now and then right across)
        let far = toss(k, seed ^ 3) < 0.4;
        let j = if far { (toss(k, seed) * n) as u16 } else { (toss(k / 2, seed ^ 9) * n) as u16 / 3 * 3 + (toss(k, seed ^ 5) * 3.0) as u16 };
        Vec3::from(place(s, j.min(n as u16 - 1)).translation)
    };
    let (k, u) = turn_of(clock, LONG);
    let (a, b) = (at(k - 1), at(k));
    let go = soft(u / (1.0 + (a.x - b.x).abs() * 0.55).clamp(1.2, 3.6));
    let up = soft((u - 0.3) / 2.4);
    Stroll { x: a.x + (b.x - a.x) * go, y: a.y + (b.y - a.y) * up, there: soft((u - 2.9) / 0.7) * soft((LONG - u) / 0.6), what: (toss(k, seed ^ 21) * 5.0) as i32, side: if toss(k, seed ^ 33) < 0.5 { -1.0 } else { 1.0 } }
}
/// How high its shoulders have to be so that it looks somebody in the eyes whose neck ends there.
fn level(neck: f32) -> f32 {
    (neck - 0.52).clamp(RUNS[0], RUNS[1])
}
fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    throat::alive(rig, p, n, 0);
    let b = |x: &str| rig.bone(x);
    let (c, seed) = (n.clock, n.seed as u64);
    let w = half(sp);
    // ---- left alone it goes along its shelves; if somebody comes it is beside them, at their pace, with the lamp in their face
    let alone = left_alone(n);
    let lead = since(n.clocks.near, 0.55, 1.6) * alone;
    let near = if n.clocks.near >= 0.0 { soft((n.clocks.near - 0.7) / 1.3) } else { since(n.clocks.near, 1.0, 1.8) } * alone;
    let stare = since(n.clocks.stare, 0.8, 1.2) * near;
    let st = strolls(sp, c, seed);
    let eyes = n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -4.0));
    let clear = w - 0.42;
    let x = ((st.x + 0.42).clamp(-clear, clear) * (1.0 - near) + eyes.x.clamp(-clear, clear) * near) * alone;
    let y = (level(st.y) * (1.0 - near) + (eyes.y - 0.92).clamp(RUNS[0], RUNS[1]) * near - HIGH) * alone;
    p.slide(b("mast"), Vec3::X * x);
    p.slide(b("car"), Vec3::Y * (y + 0.004 * (c * 1.3).sin() * alone));
    for a in ["axle0", "axle1"] { p.turn(b(a), Vec3::Z, -(x / 0.082).to_degrees()); }
    // ---- to the wall, or to you; and it looks over its shoulder before it turns
    let about = 180.0 * (1.0 - near) * alone;
    p.turn(b("torso"), Vec3::Y, about + stir(c * 0.23, seed ^ 4) * 5.0 * alone);
    // (the head goes first, right round, as an owl's does; the rest of it follows)
    let owl = 176.0 * (lead - near).max(0.0);
    for q in ["nk0", "nk1", "nk2"] { p.turn(b(q), Vec3::Y, owl / 3.0); }
    let there = st.there * (1.0 - near) * alone;
    // (whoever hangs low is bent down to)
    let low = ((RUNS[0] - (st.y - 0.52)) / 0.45).clamp(0.0, 1.0) * there;
    let lean = 10.0 * there + 26.0 * low + 16.0 * near + 12.0 * stare;
    p.turn(b("nk0"), Vec3::X, -10.0 - lean + stir(c * 0.41, seed ^ 6) * 3.0);
    p.turn(b("nk1"), Vec3::X, -8.0 - lean * 0.7 + stir(c * 0.37, seed ^ 7) * 3.0);
    p.turn(b("nk2"), Vec3::X, 18.0 + lean * (1.35 - 0.75 * low) + stir(c * 0.53, seed ^ 8) * 3.0);
    p.turn(b("nk1"), Vec3::Z, stir(c * 0.31, seed ^ 10) * 6.0 + 9.0 * stare);
    p.turn(b("nk2"), Vec3::Y, there * -16.0 * st.side * (st.what % 2) as f32 + stir(c * 0.6, seed ^ 11) * 8.0 * (1.0 - near));
    // ---- the lamp sways after it
    p.turn(b("stalk"), Vec3::X, -6.0 * lean / 26.0 + stir(c * 0.6, seed ^ 12) * 2.2);
    p.turn(b("lure"), Vec3::X, stir(c * 0.9, seed ^ 13) * 9.0);
    p.turn(b("lure"), Vec3::Z, stir(c * 0.8, seed ^ 14) * 9.0);
    let l = lamp_of(rig, "lure");
    p.lamp[l] = (0.80 + 0.12 * stir(c * 3.1, seed ^ 15) + 0.35 * near) * if stir(c * 7.0, seed ^ 16) > 0.93 { 0.45 } else { 1.0 };
    // ---- what beats in it, and the drawers on its back
    let beat = |x: f32| { let x = x.rem_euclid(1.0); (1.0 - (x / 0.16)).max(0.0) + 0.6 * (1.0 - ((x - 0.24) / 0.14).abs()).max(0.0) };
    let k = 1.0 + 0.13 * beat(c * 0.9);
    p.grow[b("heart") as usize] = Vec3::splat(k);
    for i in 0..6 {
        let (j, u) = turn_of(c + i as f32 * 1.7, 9.0);
        if toss(j, seed ^ (60 + i as u64)) < 0.35 { p.slide(b(DRAWER[i]), Vec3::Z * 0.17 * soft(u / 0.5) * soft((3.4 + toss(j, seed ^ 70) * 3.0 - u) / 0.35)); }
    }
    // ---- its hands. The one is empty and keeps in practice; the other touches the label, strokes a cheek, feels in an empty place, or is laid on its own lips
    // (a hand's breadth lower, and further back, while there is nobody in it)
    let empty = if n.t.is_some() { alone } else { 1.0 };
    let swing = Vec3::new(0.04 * stir(c * 0.4, seed ^ 18), 0.03 * stir(c * 0.5, seed ^ 17) + 0.10 * near - 0.22, 0.12) * empty;
    p.slide(b("hold"), swing);
    idles(rig, p, "claw", swing, [0.0; 2], 0.4);
    let flex = soft(stir(c * 0.45, seed ^ 19) * 1.4);
    for i in 0..3 { p.turn(b(FINGER[i]), Vec3::X, (8.0 + 24.0 * soft(flex * 1.6 - 0.2 * i as f32)) * empty); }
    p.turn(b("grip"), Vec3::Y, stir(c * 0.2, seed ^ 20) * 30.0 * empty);
    let to = match st.what { 0 => Vec3::new(0.20, -0.20, -0.90), 1 => Vec3::new(0.10, 0.02, -0.84), 2 => Vec3::new(0.34, -0.10, -0.86), 3 => Vec3::new(0.30, 0.34, -0.08), _ => Vec3::new(0.0, -0.02, 0.05) };
    let tap = if st.what == 0 { 0.035 * (c * 5.0).sin().max(0.0) } else { 0.06 * stir(c * 0.8, seed ^ 22) };
    // (and to whoever comes it holds out a blank card)
    let give = Vec3::new(0.16, 0.10, -0.42);
    idles(rig, p, "quill", (to + Vec3::new(tap * 0.6, tap, tap)) * there + give * near + Vec3::Y * 0.02 * stir(c * 0.7, seed ^ 23), [-22.0 * there, 0.0], 0.4);
    robin::habit(rig, p, n);
}
const DRAWER: [&str; 6] = ["drawer0", "drawer1", "drawer2", "drawer3", "drawer4", "drawer5"];
const FINGER: [&str; 3] = ["grip.f0", "grip.f1", "grip.f2"];
pub(super) fn lamp_of(rig: &Rig, part: &str) -> usize {
    let b = rig.bone(part);
    rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0)
}

// ------------------------------------------------------------------------------------------------ what it does with somebody

/// Its parts, by number, and how it moves.
struct Keeper { mast: Id, axles: [Id; 2], car: Id, torso: Id, nk: [Id; 3], stalk: Id, light: usize, hold: Id, grip: Id, f: [Id; 3], claw: usize, clear: f32 }
impl Keeper {
    fn of(rig: &Rig, sp: &Spec) -> Keeper {
        let b = |n: &str| rig.bone(n);
        Keeper { mast: b("mast"), axles: [b("axle0"), b("axle1")], car: b("car"), torso: b("torso"), nk: [b("nk0"), b("nk1"), b("nk2")], stalk: b("stalk"), light: lamp_of(rig, "lure"), hold: b("hold"), grip: b("grip"), f: FINGER.map(b), claw: rig.arm("claw"), clear: half(sp) - 0.42 }
    }
    /// Along the rail to there. It is heavy: it leans back as it sets out, and forward as it stops. Says when it stands.
    fn along(&self, s: &mut Score, t: f32, x: f32, m: &Hands) -> f32 {
        let x = x.clamp(-self.clear, self.clear);
        let was = s.now(self.mast, Dof::X, t);
        let far = (x - was).abs();
        if far < 0.01 { return t; }
        let secs = m.secsish(0.55 + far / s.dice.range(1.25, 1.75));
        let e = if far > 1.0 { *s.dice.pick(&[Ease::Soft, Ease::Oil, Ease::Soft]) } else { *s.dice.pick(&[Ease::Soft, Ease::Snap, Ease::Notch(2)]) };
        s.go(self.mast, Dof::X, t, secs, x, e);
        for a in self.axles { s.go(a, Dof::RZ, t, secs, -(x / 0.082).to_degrees(), e); }
        let at = Spot::On(self.mast, Vec3::Y * 0.3);
        s.hum_to(t, secs, "arm.on.mill.mast", at, [0.35, 0.55], [0.85, 1.05]);
        s.sound(t + secs, "arm.mill.carrier_stop", at, 0.25 + 0.12 * far.min(3.0), 0.8);
        let k = (x - was).signum() * (0.8 + far.min(2.5)) * 1.3;
        let q = s.go(self.torso, Dof::RZ, t, 0.35, k, Ease::Soft);
        let q = s.go(self.torso, Dof::RZ, q.max(t + secs - 0.30), 0.38, -k * 0.9, Ease::Soft);
        s.go(self.torso, Dof::RZ, q, 0.45, 0.0, Ease::Soft);
        t + secs
    }
    /// Up or down its own spine, until its shoulders are so high.
    fn up(&self, s: &mut Score, t: f32, y: f32, m: &Hands) -> f32 {
        let y = y.clamp(RUNS[0], RUNS[1]) - HIGH;
        let far = (y - s.now(self.car, Dof::Y, t)).abs();
        if far < 0.01 { return t; }
        let secs = m.secsish(0.45 + far / s.dice.range(0.8, 1.1));
        let e = *s.dice.pick(&[Ease::Oil, Ease::Soft, Ease::Notch(((far / 0.30) as u8).clamp(2, 9))]);
        s.hum_to(t, secs, "arm.on.mill.lift", Spot::On(self.car, Vec3::ZERO), [0.4, 0.4], if y > s.now(self.car, Dof::Y, t) { [0.9, 1.15] } else { [1.1, 0.85] });
        s.go(self.car, Dof::Y, t, secs, y, e)
    }
    /// It turns on its spine: 0 looks out to whoever stands there, 180 at the wall.
    fn turns(&self, s: &mut Score, t: f32, deg: f32, m: &Hands) -> f32 {
        let far = (deg - s.now(self.torso, Dof::RY, t)).abs();
        if far < 1.0 { return t; }
        let secs = m.secsish(0.45 + far / 170.0);
        let e = *s.dice.pick(&[Ease::Soft, Ease::Oil, Ease::Soft]);
        // (the head goes first)
        let ahead = (deg - s.now(self.torso, Dof::RY, t)).clamp(-60.0, 60.0) * 0.5;
        s.go(self.nk[2], Dof::RY, (t - 0.25).max(0.0), 0.35, ahead, Ease::Snap);
        s.go(self.nk[2], Dof::RY, t + secs * 0.55, secs * 0.5, 0.0, Ease::Soft);
        s.go(self.torso, Dof::RY, t, secs, deg, e)
    }
    /// Its neck: so far down towards what is before it, and to one side.
    fn bows(&self, s: &mut Score, t: f32, secs: f32, deg: f32, side: f32) -> f32 {
        for (b, k) in self.nk.into_iter().zip([-0.55f32, -0.45, 0.62]) { s.go(b, Dof::RX, t, secs, deg * k, Ease::Soft); }
        s.go(self.nk[1], Dof::RZ, t, secs, side, Ease::Soft);
        s.go(self.stalk, Dof::RX, t + 0.1, secs, -deg * 0.22, Ease::Soft)
    }
    /// Its head goes right round, as an owl's does, to whoever stands behind it; and back.
    fn owl(&self, s: &mut Score, t: f32, long: f32) -> f32 {
        let d = { let d = s.dice.sign(); d * s.dice.range(50.0, 57.0) };
        for (i, b) in self.nk.into_iter().enumerate() { let q = s.go(b, Dof::RY, t + 0.06 * i as f32, 0.55, d, Ease::Snap); s.go(b, Dof::RY, q + long, 0.6, 0.0, Ease::Soft); }
        t + 1.2 + long
    }
    /// A place in the room, as its chest has it once it stands as it will stand at `t`.
    fn before(&self, s: &Score, t: f32, p: Vec3) -> Vec3 {
        let at = Vec3::new(s.now(self.mast, Dof::X, t), HIGH + s.now(self.car, Dof::Y, t), RAIL);
        Quat::from_rotation_y(-s.now(self.torso, Dof::RY, t).to_radians()) * (p - at)
    }
    /// The ring goes there, before its chest; and there, in the room.
    fn brings(&self, s: &mut Score, t: f32, secs: f32, p: Vec3, e: Ease) -> f32 {
        let d = p - Vec3::from(HOLD);
        for (a, v) in [(Dof::X, d.x), (Dof::Y, d.y), (Dof::Z, d.z)] { s.go(self.hold, a, t, secs, v, e); }
        t + secs
    }
    fn reaches(&self, s: &mut Score, t: f32, secs: f32, p: Vec3, e: Ease) -> f32 {
        let q = self.before(s, t + secs, p);
        self.brings(s, t, secs, q, e)
    }
    fn spins(&self, s: &mut Score, t: f32, secs: f32, deg: f32, e: Ease) -> f32 {
        s.go(self.grip, Dof::RY, t, secs, deg, e)
    }
    /// Three fingers, one after another.
    fn fingers(&self, s: &mut Score, t: f32, open: bool, one: f32) -> f32 {
        let mut order = [0usize, 1, 2];
        s.dice.shuffle(&mut order);
        let mut t = t;
        for (k, i) in order.into_iter().enumerate() {
            let e = if open { Ease::Out } else { *s.dice.pick(&[Ease::Oil, Ease::Snap, Ease::Stalk]) };
            let q = s.go(self.f[i], Dof::RX, t, one, if open { 34.0 } else { 0.0 }, e);
            s.sound(q, if open { "arm.mill.unlatch" } else { "arm.mill.latch" }, Spot::On(self.grip, Vec3::ZERO), 0.25, 1.1 + 0.08 * k as f32);
            t += one * if open { 0.25 } else { s.dice.range(0.45, 0.8) };
        }
        t + one * 0.5
    }
    /// What the arm does through all of it: it goes with the ring.
    fn carries(&self, s: &mut Score) -> Hand {
        let mut h = s.hand(self.claw);
        s.rests(self.claw, Spot::On(self.hold, HAND), Way::With(self.torso, Vec3::new(0.0, -TILT, -1.0)));
        s.to(&mut h, Spot::On(self.hold, HAND), 0.05, Ease::Line);
        h
    }
    /// It goes and stands before a place on the wall: along first, or up first, or both at once. Says when it is there and quiet.
    fn goes_to(&self, s: &mut Score, t: f32, p: Vec3, m: &Hands) -> f32 {
        let (x, y) = (p.x + SIDE, level(p.y));
        let far = (x.clamp(-self.clear, self.clear) - s.now(self.mast, Dof::X, t)).abs();
        // (on a long way it looks where it goes)
        let on = (x - s.now(self.mast, Dof::X, t)).signum();
        if far > 1.6 { self.turns(s, t, 180.0 + on * 70.0, m); }
        let q = match s.dice.below(3) {
            0 => { let q = self.along(s, t, x, m); let k = q - 0.25 * far.min(1.0); self.up(s, k, y, m).max(q) }
            1 => { let q = self.up(s, t, y, m); self.along(s, q - 0.2, x, m).max(q) }
            _ => { let q = self.along(s, t, x, m); self.up(s, t + 0.2, y, m).max(q) }
        };
        self.turns(s, (q - 0.5).max(t), 180.0, m).max(q) + 0.35
    }
    /// How far down it has to bow to look somebody there in the eyes.
    fn low(p: Vec3) -> f32 {
        12.0 + ((RUNS[0] + 0.52 - p.y) * 78.0).clamp(0.0, 46.0)
    }
}
/// Where the hand is on the ring; and how far to the side of what it wants the spine stands, so that one sees past it.
const HAND: Vec3 = Vec3::new(0.0, -0.036, 0.13);
const SIDE: f32 = 0.50;

/// The end of the neck in the place that is meant, and its number.
fn meant(sp: &Spec, j: &Job) -> (Vec3, u16) {
    let all = racks(sp).len() as u16 * 6;
    let near = (0..all).map(|n| (n, Vec3::from(place(sp, n).translation))).min_by(|a, b| a.1.distance_squared(j.at).total_cmp(&b.1.distance_squared(j.at)));
    match near { Some((n, p)) if p.distance(j.at) < 0.45 => (j.at, n), _ => { let n = j.place as u16 % all; (place(sp, n).translation.into(), n) } }
}

fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let k = Keeper::of(rig, sp);
    let worn = s.dice.range(0.1, 0.4);
    let m = Hands::new(j.cruel, worn, 1.18 - 0.36 * j.cruel);
    let (p, n) = meant(sp, j);
    k.carries(&mut s);
    let mut q = hand(&mut s, rig, "quill");
    match j.option {
        0 => puts(&mut s, rig, sp, j, &k, &m, &mut q, p, n),
        1 if j.place == BY_THE_RING => passes(&mut s, rig, j, &k, &m, &mut q),
        1 => fetches(&mut s, rig, sp, j, &k, &m, &mut q, p, n),
        2 => calls(&mut s, sp, j, &k, &m, &mut q, n),
        3 => parts(&mut s, sp, j, &k, &m, &mut q, p, n),
        o => goes_along(&mut s, sp, j, &k, &m, &mut q, n, o == 5),
    }
    s.done()
}
/// Back to the middle of the rail, with its arms folded. The last thing.
fn home(s: &mut Score, k: &Keeper, m: &Hands, q: &mut Hand, t: f32) {
    k.bows(s, t, 0.8, 0.0, 0.0);
    q.t = q.t.max(t);
    s.home(q, 0.9);
    let a = k.along(s, t + 0.2, 0.0, m);
    let b = k.up(s, t + 0.5, HIGH, m);
    let c = k.turns(s, t + 0.3, 0.0, m);
    s.lamp(k.light, t, 1.0, 1.0);
    s.end(a.max(b).max(c) + 0.3);
}
/// The finger on something: comes near, touches, and draws back a little.
fn touches(s: &mut Score, q: &mut Hand, m: &Hands, at: Spot, way: Vec3, times: i32) {
    s.point(q, Way::To(at), 0.3);
    s.to(q, at.off((way * 0.10).into()), m.secsish(s.dice.clone().range(0.35, 0.6)), Ease::Stalk);
    for i in 0..times {
        s.to(q, at.off((way * 0.012).into()), 0.10, Ease::Hit);
        s.sound(q.t, "arm.mill.tap", at, 0.22, 1.5 + 0.1 * i as f32);
        s.to(q, at.off((way * 0.07).into()), 0.16, Ease::Out);
    }
}
/// The finger is drawn back from what it was on, and from then on goes along with the rest.
fn along_with(s: &mut Score, k: &Keeper, q: &mut Hand, m: &Hands, from: Vec3) {
    let p = k.before(s, q.t, from + Vec3::new(0.0, 0.03, -0.16));
    s.to(q, Spot::On(k.torso, p), m.secsish(0.25), Ease::Out);
}
/// Under the chin with one finger, and it is lifted to the lamp: who is this?
fn lifts_chin(s: &mut Score, q: &mut Hand, m: &Hands, who: u8, back: impl Fn(&mut Score, f32, f32, Quat)) {
    let chin = Spot::Of(who, J::Neck, Vec3::new(0.03, 0.055, -0.17));
    s.point(q, Way::Dir(Vec3::new(0.0, 0.75, 0.65).normalize()), 0.35);
    s.to(q, chin.off([0.02, -0.09, -0.08]), m.secsish(0.6), Ease::Stalk);
    s.to(q, chin, m.secsish(0.25), Ease::Soft);
    let up = s.dice.range(9.0, 17.0);
    let side = s.dice.range(-18.0, 18.0);
    back(s, q.t, 0.45, Quat::from_rotation_y(side.to_radians()) * Quat::from_rotation_x(f32::to_radians(up)));
    let look = m.secsish(0.7 + s.dice.range(0.2, 1.0) * (0.5 + m.cruel));
    s.wait(q, look);
    s.cue(q.t - 0.3, What::Dread(0.12));
    back(s, q.t, 0.3, Quat::IDENTITY);
    s.to(q, chin.off([0.05, -0.12, -0.16]), m.secsish(0.35), Ease::Out);
}
/// A finger is laid on its own lips.
fn hushes(s: &mut Score, k: &Keeper, q: &mut Hand, long: f32) {
    let lips = Spot::On(k.nk[2], Vec3::new(-0.01, 0.42, -0.245));
    s.point(q, Way::With(k.nk[2], Vec3::new(0.12, 1.0, 0.10)), 0.4);
    s.to(q, lips.off([-0.02, -0.04, -0.08]), 0.55, Ease::Soft);
    s.to(q, lips, 0.2, Ease::Soft);
    s.sound(q.t, "arm.mill.hush", lips, 0.5, 1.0);
    s.wait(q, long);
}
/// The label under a place is hung on, or straightened, or read.
fn labels(s: &mut Score, q: &mut Hand, m: &Hands, p: Vec3, new: bool) {
    let at = Spot::At(p + Vec3::new(0.0, -0.20, -0.285));
    touches(s, q, m, at.off([0.05, 0.03, 0.0]), Vec3::NEG_Z, 1);
    if new {
        s.to(q, at.off([-0.06, 0.03, -0.012]), m.secsish(0.4), Ease::Soft);
        s.to(q, at.off([0.0, -0.04, -0.012]), m.secsish(0.3), Ease::Soft);
        s.sound(q.t, "arm.mill.label", at, 0.4, 1.0);
        touches(s, q, m, at, Vec3::NEG_Z, 1);
    }
}

/// Who 0 has come by the robin. It has them out of their cup by the neck, holds them up, eye to eye, and reads them. Says when it has. `on`: to which side it turns with them.
#[allow(clippy::too_many_arguments)]
fn takes_up(s: &mut Score, rig: &Rig, j: &Job, k: &Keeper, m: &Hands, q: &mut Hand, on: f32) -> f32 {
    let r = robin::Robin::of(rig);
    let there = r.comes(s, rig, j);
    let cup = rig.socket("robin.place").at;
    // ---- it is there already, behind them, and looks them over from above: they see the light on their own hands of brass, and nobody
    let side = 0.36;
    k.up(s, 0.3, RUNS[0] + 0.10, m);
    let a = k.along(s, 0.4, cup.x - side, m).max(there);
    let bow = 34.0 + s.dice.range(0.0, 10.0);
    k.bows(s, a - 0.7, 0.9, bow, s.dice.clone().range(-16.0, 16.0));
    s.sees(0, there, Some(Spot::On(rig.bone("lure"), Vec3::ZERO)));
    if j.awake { s.say(there + 0.4, Voice::Head, "new"); }
    q.t = a - 0.3;
    let turn = |s: &mut Score, t: f32, long: f32, w: Quat| { s.perch(0, t, long, rig.at("robin.neck"), w, Ease::Soft); };
    // (a finger under the chin; or a lock laid straight; or only a tap on the crown: is there anybody in?)
    match s.dice.below(3) {
        0 => { let chin = Spot::limb(J::Neck, [-0.10, 0.09, -0.12]); s.point(q, Way::Dir(Vec3::new(0.3, -0.35, -1.0)), 0.4); s.to(q, chin.off([-0.10, 0.06, 0.12]), m.secsish(0.7), Ease::Stalk); s.to(q, chin, m.secsish(0.3), Ease::Soft); turn(s, q.t, 0.5, Quat::from_rotation_y(-0.42) * Quat::from_rotation_x(0.16)); s.wait(q, m.secsish(0.8 + j.cruel)); turn(s, q.t, 0.4, Quat::IDENTITY); }
        1 => { let hair = Spot::limb(J::Head, [-0.12, 0.17, -0.02]); s.point(q, Way::To(hair), 0.4); s.to(q, hair.off([0.0, 0.12, 0.05]), m.secsish(0.7), Ease::Stalk); s.wipes_up(q, m, hair, Vec3::new(-0.3, 1.0, 0.2)); }
        _ => { let top = Spot::limb(J::Head, [0.02, 0.215, 0.02]); touches(s, q, m, top, Vec3::new(-0.1, 1.0, 0.35).normalize(), s.dice.clone().int(1, 3)); }
    }
    s.home(q, 0.7);
    // ---- by the neck, from behind; the cup lets go; and up
    let t = (q.t - 0.6).max(a + 0.4);
    let at = Vec3::new(cup.x, cup.y, cup.z);
    let q0 = k.fingers(s, t - 0.6, true, 0.25);
    let t = k.reaches(s, t, m.secsish(0.7), at + Vec3::new(0.0, 0.06, 0.30), Ease::Stalk).max(q0);
    let t = k.reaches(s, t, m.secsish(0.45), at, Ease::Soft);
    let t = k.fingers(s, t, false, m.secsish(0.3));
    let t = r.opens(s, t, true);
    s.perch(0, t - 0.05, 0.05, Spot::On(k.grip, Vec3::ZERO), Quat::IDENTITY, Ease::Line);
    s.sound(t, "arm.mill.unplug", rig.at("robin.place"), 0.5, 1.0);
    s.cue(t, What::Hurt(0.12));
    s.fx(t, 0.25, Fx::Crackle, rig.at("robin.place"), [0.0, -1.0, 0.0], 0.5);
    let t = k.reaches(s, t, m.secsish(0.7), at + Vec3::new(0.0, 0.26, 0.12), Ease::Oil);
    s.go(r.table, Dof::RY, t + 0.4, 1.2, 120.0, Ease::Soft);
    // ---- eye to eye, in profile to whoever watches: it reads them
    k.bows(s, t, 0.8, 10.0, 0.0);
    let u = k.turns(s, t, on * 90.0, m);
    let face = Vec3::new(0.10, 0.76, -0.68);
    k.brings(s, t + 0.1, (u - t).max(0.8), face, Ease::Soft);
    let t = k.spins(s, u - 0.35, m.secsish(0.9), 180.0, *s.dice.clone().pick(&[Ease::Soft, Ease::Oil, Ease::Snap]));
    s.sees(0, t - 0.4, Some(Spot::On(k.nk[2], Vec3::new(0.0, 0.50, -0.2))));
    if j.awake { s.say(t + 0.3, Voice::Head, "name"); }
    let read = m.secsish(1.1 + j.cruel * s.dice.range(0.6, 2.0));
    k.bows(s, t + read * 0.3, 0.5, 22.0, s.dice.clone().range(-20.0, 20.0));
    s.lamp(k.light, t, 0.4, 1.35);
    if j.awake { s.say(t + read * 0.8, Voice::Victim, "new"); }
    let t = t + read;
    k.bows(s, t, 0.6, 0.0, 0.0);
    t
}
#[allow(clippy::too_many_arguments)]
fn puts(s: &mut Score, rig: &Rig, sp: &Spec, j: &Job, k: &Keeper, m: &Hands, q: &mut Hand, p: Vec3, n: u16) {
    let cup = rig.socket("robin.place").at;
    let t = takes_up(s, rig, j, k, m, q, if place(sp, n).translation.x < cup.x - 0.36 { 1.0 } else { -1.0 });
    // ---- along the wall, held out before it like a lantern, past everybody
    k.brings(s, t, 0.9, Vec3::new(0.16, 0.44, -0.80), Ease::Soft);
    if s.dice.chance(0.5) { k.spins(s, t + 0.4, 0.8, 90.0 + s.dice.clone().range(-20.0, 20.0), Ease::Soft); }
    let mut t = t + 0.4;
    if j.awake { s.say(t + 0.9, Voice::Watcher, "passing"); }
    // (sometimes there is somebody there already: it stands and thinks, with one in its hand and one before it, face to face)
    if s.dice.chance(0.35) {
        let step = if n % 3 == 0 { n + 1 } else { n - 1 };
        let wrong: Vec3 = place(sp, step).translation.into();
        t = k.goes_to(s, t, wrong, m);
        k.bows(s, t - 0.3, 0.6, Keeper::low(wrong), 10.0);
        k.reaches(s, t, 0.9, wrong + Vec3::new(0.30, 0.04, -0.46), Ease::Stalk);
        k.spins(s, t, 0.9, 40.0, Ease::Soft);
        q.t = t + 0.5;
        labels(s, q, m, wrong, false);
        s.wait(q, m.secsish(0.5));
        s.say(q.t - 0.2, Voice::Head, "taken");
        k.brings(s, q.t, 0.8, Vec3::new(0.16, 0.44, -0.72), Ease::Soft);
        s.home(q, 0.6);
        t = q.t;
    }
    let t = k.goes_to(s, t, p, m);
    k.bows(s, t - 0.4, 0.7, Keeper::low(p), -8.0);
    s.lamp(k.light, t, 0.5, 1.15);
    // ---- its place. They are shown it first
    let out = p + Vec3::new(0.0, 0.05, -0.52);
    k.spins(s, t - 0.3, 0.7, 180.0, Ease::Soft);
    let mut t = k.reaches(s, t, m.secsish(0.9), out, Ease::Soft);
    if s.dice.chance(0.25 + 0.6 * j.cruel) {
        s.sees(0, t, Some(Spot::At(p + Vec3::new(0.0, 0.2, 0.2))));
        t = k.spins(s, t, m.secsish(0.8), 8.0, Ease::Soft);
        t += m.secsish(0.8 + 1.2 * j.cruel);
        s.cue(t - 0.4, What::Dread(0.25));
        t = k.spins(s, t, m.secsish(0.9), 180.0, Ease::Oil);
    }
    s.sees(0, t, Some(Spot::On(rig.bone("lure"), Vec3::ZERO)));
    // in, askew; a quarter turn, and a click, and for a moment everything in their eyes is white
    let q0 = { let d = s.dice.sign(); d * s.dice.range(55.0, 85.0) };
    k.spins(s, t, m.secsish(0.7), 180.0 + q0, Ease::Soft);
    let t = k.reaches(s, t, m.secsish(1.1), p + Vec3::Y * 0.035, *s.dice.clone().pick(&[Ease::Stalk, Ease::Oil, Ease::Notch(3)]));
    let t = k.reaches(s, t + 0.1, 0.18, p, Ease::Hit);
    s.sound(t, "arm.mill.latch", Spot::At(p), 0.6, 0.8);
    let e = *s.dice.pick(&[Ease::Oil, Ease::Notch(4), Ease::Soft]);
    s.hum(t, 0.7, "arm.on.mill.screw", Spot::At(p), 0.4, 1.0);
    let t = k.spins(s, t + 0.15, m.secsish(0.7), 180.0, e);
    s.sound(t, "arm.mill.socket_turn", Spot::At(p), 0.8, 1.0);
    s.cue(t, What::Hurt(0.2));
    s.fx(t, 0.2, Fx::Crackle, Spot::At(p), [0.0, 0.0, -1.0], 0.7);
    s.power(0, t, 0.05, Some(2.0));
    s.power(0, t + 0.12, 0.08, Some(0.15));
    s.power(0, t + 0.36, 0.5, Some(1.0));
    s.power(0, t + 1.0, 0.1, None);
    // ---- it lets go of them, one finger after another, and hangs a label on them
    s.perch(0, t + 0.05, 0.05, Spot::At(p), Quat::IDENTITY, Ease::Line);
    let t = k.fingers(s, t + 0.2, true, 0.3);
    k.reaches(s, t, 0.8, p + Vec3::new(0.20, -0.02, -0.62), Ease::Soft);
    k.brings(s, t + 0.8, 0.8, Vec3::from(HOLD), Ease::Soft);
    k.spins(s, t + 0.7, 0.8, 0.0, Ease::Soft);
    for f in k.f { s.go(f, Dof::RX, t + 1.0, 0.4, 0.0, Ease::Soft); }
    q.t = t - 0.4;
    labels(s, q, m, p, true);
    if j.cruel > 0.45 || s.dice.chance(0.4) { lifts_chin(s, q, m, 0, |s, t, long, w| { s.perch(0, t, long, Spot::At(p), w, Ease::Soft); }); }
    else { let hair = Spot::limb(J::Head, [0.10, 0.16, -0.13]); s.point(q, Way::To(hair), 0.3); s.wipes_up(q, m, hair, Vec3::NEG_Z); }
    // (turned to look out, or a little towards whoever hangs beside them)
    let to = s.dice.range(-13.0, 13.0);
    s.point(q, Way::To(Spot::limb(J::Head, [0.0; 3])), 0.2);
    s.to(q, Spot::limb(J::Head, [0.17 * f32::signum(to), 0.0, -0.10]), 0.4, Ease::Soft);
    s.perch(0, q.t, 0.35, Spot::At(p), Quat::from_rotation_y(f32::to_radians(to)), Ease::Soft);
    s.wait(q, 0.3);
    hushes(s, k, q, m.secsish(0.6 + 0.6 * j.cruel));
    if j.awake { s.say(q.t - 0.5, Voice::Head, "rules"); s.say(q.t + 0.8, Voice::Watcher, "welcome"); }
    // ---- the zinc is clipped, and the light goes away
    let t = q.t + 0.2;
    if j.at.length() > 0.1 && s.dice.chance(0.3 + 0.4 * j.cruel) { k.owl(s, t, 0.7); }
    s.sound(t + 0.2, "arm.mill.clip", Spot::At(p), 0.8, 1.0);
    s.deed(t + 0.6, Deed::Keep);
    s.sees(0, t + 0.4, Some(Spot::On(rig.bone("lure"), Vec3::ZERO)));
    home(s, k, m, q, t + 0.5);
}

#[allow(clippy::too_many_arguments)]
fn fetches(s: &mut Score, rig: &Rig, sp: &Spec, j: &Job, k: &Keeper, m: &Hands, q: &mut Hand, p: Vec3, n: u16) {
    let r = robin::Robin::of(rig);
    let lure = Spot::On(rig.bone("lure"), Vec3::ZERO);
    s.perch(0, 0.0, 0.0, Spot::At(p), Quat::IDENTITY, Ease::Line);
    s.fight(0, 0.0, 0.1, j.fight * 0.8);
    r.opens(s, 0.2, true);
    let all = row(sp, n);
    let i = all.iter().position(|a| a.distance(p) < 0.5).unwrap_or(0);
    // ---- along the row, a finger on every label: whom does it stop at?
    let from = if s.dice.chance(0.5) { -1i32 } else { 1 };
    let steps = s.dice.int(1, 3);
    let start = (i as i32 + from * steps).clamp(0, all.len() as i32 - 1) as usize;
    let mut t = k.goes_to(s, 0.3, all[start], m);
    q.t = t - 0.4;
    k.bows(s, t - 0.5, 0.7, Keeper::low(p), 0.0);
    let past = s.dice.chance(0.35);
    let mut stops: Vec<usize> = if start <= i { (start..=i).collect() } else { (i..=start).rev().collect() };
    if past { let o = (i as i32 - from).clamp(0, all.len() as i32 - 1) as usize; if o != i { stops.push(o); stops.push(i); } }
    for (c, a) in stops.iter().enumerate() {
        let at = all[*a];
        if c > 0 { t = k.along(s, q.t.max(t), at.x + SIDE, m); q.t = q.t.max(t - 0.55); }
        touches(s, q, m, Spot::At(at + Vec3::new(0.0, -0.19, -0.29)), Vec3::NEG_Z, 1);
        s.wait(q, m.secsish(s.dice.clone().range(0.05, 0.4 + 0.5 * j.cruel)));
        along_with(s, k, q, m, at + Vec3::new(0.0, -0.19, -0.29));
        t = q.t - 0.05;
    }
    s.sees(0, t - 1.0, Some(lure));
    if j.awake { s.say(t, Voice::Head, "that_one"); }
    // ---- light to the face, a finger under the chin: yes
    s.lamp(k.light, t, 0.3, 1.4);
    k.bows(s, t, 0.6, Keeper::low(p) + 14.0, s.dice.clone().range(-14.0, 14.0));
    q.t = t + 0.1;
    lifts_chin(s, q, m, 0, |s, t, long, w| { s.perch(0, t, long, Spot::At(p), w, Ease::Soft); });
    if j.awake { s.say(q.t, Voice::Victim, "fetched"); }
    if j.at.length() > 0.1 && s.dice.chance(0.2 + 0.4 * j.cruel) { let u = k.owl(s, q.t, 0.6 + j.cruel); q.t = u - 0.6; }
    s.home(q, 0.7);
    // ---- the ring comes, and the fingers; the eyes go out for as long as it takes
    let mut t = q.t - 0.5;
    k.fingers(s, t - 0.4, true, 0.25);
    k.spins(s, t - 0.4, 0.6, 180.0, Ease::Soft);
    t = k.reaches(s, t, m.secsish(0.8), p + Vec3::new(0.05, 0.02, -0.42), Ease::Stalk);
    t = k.reaches(s, t, m.secsish(0.6), p, Ease::Soft);
    t = k.fingers(s, t, false, m.secsish(0.36));
    s.cue(t, What::Dread(0.2));
    s.perch(0, t, 0.05, Spot::On(k.grip, Vec3::ZERO), Quat::IDENTITY, Ease::Line);
    let w = { let d = s.dice.sign(); d * s.dice.range(50.0, 80.0) };
    // (it sticks: once back, and again)
    if s.dice.chance(0.4) { let u = k.spins(s, t, 0.3, 180.0 + w * 0.3, Ease::Oil); s.sound(u, "arm.mill.strain", Spot::At(p), 0.5, 1.2); s.cue(u, What::Hurt(0.2)); t = k.spins(s, u + 0.2, 0.25, 180.0 + w * 0.1, Ease::Out); }
    t = k.spins(s, t, m.secsish(0.55), 180.0 + w, *s.dice.clone().pick(&[Ease::Oil, Ease::Notch(3), Ease::Snap]));
    s.sound(t, "arm.mill.socket_turn", Spot::At(p), 0.7, 0.85);
    s.power(0, t - 0.1, 0.10, Some(0.0));
    s.power(0, t + 0.7, 0.8, Some(1.0));
    s.power(0, t + 1.7, 0.1, None);
    s.fx(t, 0.25, Fx::Crackle, Spot::At(p), [0.0, 0.0, -1.0], 0.8);
    s.fx(t + 0.2, 2.5, Fx::Oil, Spot::At(p + Vec3::new(0.0, -0.02, -0.05)), [0.0, -1.0, 0.0], 0.3);
    s.cue(t, What::Hurt(0.25));
    t = k.reaches(s, t, 0.35, p + Vec3::Y * 0.05, Ease::Oil);
    t = k.reaches(s, t, m.secsish(0.9), p + Vec3::new(0.06, 0.06, -0.62), Ease::Soft);
    k.spins(s, t - 0.6, 0.7, 180.0, Ease::Soft);
    k.bows(s, t - 0.4, 0.8, 8.0, 0.0);
    // ---- out over the drop. They may look back at the hole they were in
    if s.dice.chance(0.3 + 0.5 * j.cruel) {
        s.sees(0, t, Some(Spot::At(p + Vec3::Y * 0.2)));
        t = k.spins(s, t, m.secsish(0.9), 10.0, Ease::Soft);
        t += m.secsish(0.6 + j.cruel);
        t = k.spins(s, t, m.secsish(0.8), 190.0, Ease::Soft);
    }
    if j.awake { s.say(t, Voice::Watcher, "goes"); }
    sends(s, rig, j, k, m, q, t);
}
/// Whoever is only passing through: the label that has been hung on them says that they are wanted somewhere else. Everybody on the wall has seen them, and they have seen the wall.
fn passes(s: &mut Score, rig: &Rig, j: &Job, k: &Keeper, m: &Hands, q: &mut Hand) {
    let cup = rig.socket("robin.place").at;
    let on = if j.kind == 1 && rig.bones[rig.bone("hatch") as usize].rest.translation.x < cup.x { 1.0 } else { -1.0 };
    let mut t = takes_up(s, rig, j, k, m, q, on);
    // ---- there would be a place for them. They are turned to it, and may look; and then they are not put into it
    if s.dice.chance(0.35 + 0.5 * j.cruel) {
        k.turns(s, t, 0.0, m);
        k.brings(s, t + 0.1, 0.9, Vec3::new(0.16, 0.44, -0.80), Ease::Soft);
        t = k.spins(s, t + 0.4, m.secsish(0.9), 6.0, Ease::Oil);
        s.cue(t, What::Dread(0.2));
        t += m.secsish(1.0 + 1.4 * j.cruel);
        t = k.spins(s, t, m.secsish(0.7), 180.0, Ease::Snap);
    }
    if j.awake { s.say(t, Voice::Watcher, "goes"); }
    sends(s, rig, j, k, m, q, t);
}
/// Who 0 is in its grip, before it, and is set down where they leave from: under the hatch, or in the robin's cup.
#[allow(clippy::too_many_arguments)]
fn sends(s: &mut Score, rig: &Rig, j: &Job, k: &Keeper, m: &Hands, q: &mut Hand, t: f32) {
    let r = robin::Robin::of(rig);
    s.lamp(k.light, t, 0.6, 1.0);
    let store = j.kind == 1;
    let to = if store { let h = rig.socket("hatch.neck"); rig.bones[h.bone as usize].rest.transform_point3(h.at) } else { rig.socket("robin.place").at };
    let on = if to.x < s.now(k.mast, Dof::X, t) { 1.0 } else { -1.0 };
    k.brings(s, t, 0.8, Vec3::new(0.16, 0.42, -0.78), Ease::Soft);
    let u = k.turns(s, t, on * 90.0, m);
    let v = k.along(s, t + 0.3, to.x - 0.36, m);
    let v = k.up(s, t + 0.8, RUNS[0] + if store { 0.10 } else { 0.05 }, m).max(v).max(u);
    k.spins(s, v - 0.6, 0.8, 0.0, Ease::Soft);
    let mut t = k.turns(s, v - 0.3, 0.0, m).max(v) + 0.35;
    k.bows(s, t - 0.5, 0.8, 30.0, 0.0);
    // ---- set down. The last thing it does for them is to lay a lock of hair straight, or it does not
    t = k.reaches(s, t, m.secsish(0.9), to + Vec3::new(0.0, 0.16, 0.05), Ease::Soft);
    t = k.reaches(s, t, m.secsish(0.45), to, *s.dice.clone().pick(&[Ease::Soft, Ease::Hit, Ease::Oil]));
    s.sound(t, "arm.mill.latch", Spot::At(to), 0.6, 0.9);
    s.power(0, t + 0.05, 0.05, Some(1.8));
    s.power(0, t + 0.2, 0.3, None);
    let seat = if store { rig.at("hatch.neck") } else { rig.at("robin.neck") };
    s.perch(0, t, 0.06, seat, Quat::IDENTITY, Ease::Line);
    if !store { r.opens(s, t + 0.05, false); }
    let t = k.fingers(s, t + 0.3, true, 0.28);
    k.reaches(s, t, 0.7, to + Vec3::new(0.0, 0.03, 0.42), Ease::Soft);
    k.brings(s, t + 0.7, 0.8, Vec3::from(HOLD), Ease::Soft);
    q.t = t - 0.2;
    if s.dice.chance(0.75 - 0.4 * j.cruel) { let hair = Spot::limb(J::Head, [-0.10, 0.17, 0.02]); s.point(q, Way::To(hair), 0.4); s.wipes_up(q, m, hair, Vec3::new(-0.2, 1.0, 0.3)); } else { let top = Spot::limb(J::Head, [0.0, 0.215, 0.02]); touches(s, q, m, top, Vec3::new(0.0, 1.0, 0.3).normalize(), 2); }
    let t = q.t.max(t + 0.7);
    s.deed(t - 0.2, Deed::Serve(0));
    if j.awake { s.say(t, Voice::Head, "sold"); s.say(t + 1.0, Voice::Victim, "leaving"); }
    s.sound(t + 0.5, "arm.mill.clip", Spot::At(to), 0.8, 1.0);
    if store {
        let h = rig.bone("hatch");
        s.sound(t + 0.8, "arm.mill.valve", Spot::On(h, Vec3::ZERO), 0.5, 1.2);
        s.hum_to(t + 0.9, 2.6, "arm.on.mill.lift", Spot::On(h, Vec3::ZERO), [0.4, 0.7], [0.9, 1.4]);
        let e = s.go(h, Dof::Y, t + 0.9, 2.6, 3.4, Ease::In);
        s.deed(e, Deed::Pass(1));
        // (the cage comes down again with nobody in it)
        s.go(h, Dof::Y, e + 0.1, 0.05, 3.4, Ease::Line);
        s.go(h, Dof::Y, e + 0.4, 1.9, 0.0, Ease::Oil);
        home(s, k, m, q, t + 0.6);
        s.end(e + 2.4);
    } else {
        home(s, k, m, q, t + 0.6);
        let e = r.goes(s, t + 0.9);
        s.end(e);
    }
}

/// The row is called. One after another each is asked; and where there is nobody it is asked twice.
#[allow(clippy::too_many_arguments)]
fn calls(s: &mut Score, sp: &Spec, j: &Job, k: &Keeper, m: &Hands, q: &mut Hand, n: u16) {
    let mut all: Vec<(usize, Vec3)> = row(sp, n).into_iter().enumerate().collect();
    if s.dice.chance(0.5) { all.reverse(); }
    let each = (27.0 / all.len() as f32).clamp(1.7, 3.4);
    let mut t = k.goes_to(s, 0.3, all[0].1, m);
    k.bows(s, t - 0.5, 0.8, Keeper::low(all[0].1), 0.0);
    s.say(t - 0.6, Voice::Head, "call");
    q.t = t - 0.4;
    // (whom it does not believe at once; and who answers for somebody else)
    let louder = s.dice.below(all.len());
    let more = s.dice.below(all.len().max(2) - 1);
    let slow = (louder + 1 + more) % all.len();
    for (c, (i, at)) in all.iter().enumerate() {
        let here = j.many == 0 || j.many >> (*i).min(31) & 1 == 1;
        if c > 0 { t = k.along(s, t, at.x + SIDE, m); q.t = q.t.max(t - 0.30); }
        let label = Spot::At(*at + Vec3::new(0.02, -0.19, -0.29));
        s.lamp(k.light, t - 0.2, 0.25, 1.35);
        if here {
            touches(s, q, m, label, Vec3::NEG_Z, if c == slow { 2 } else { 1 });
            s.say(q.t + 0.15, Voice::Victim, "present");
            s.wait(q, (each - 1.3).max(0.3));
            if c == louder {
                // the lamp goes right up to them
                k.bows(s, q.t, 0.45, Keeper::low(*at) + 20.0, 16.0);
                s.say(q.t + 0.2, Voice::Head, "louder");
                s.wait(q, m.secsish(0.9 + j.cruel));
                s.say(q.t, Voice::Victim, "present");
                s.wait(q, 0.6);
                k.bows(s, q.t, 0.5, Keeper::low(*at), 0.0);
            }
        } else {
            // a gap: the finger goes in and feels about; it looks to one side, and to the other
            let hole = Spot::At(*at + Vec3::new(0.0, 0.05, -0.05));
            s.point(q, Way::Dir(Vec3::new(0.05, -0.2, 1.0).normalize()), 0.3);
            s.to(q, hole.off([0.0, 0.05, -0.18]), 0.4, Ease::Stalk);
            for _ in 0..3 { let o = [s.dice.range(-0.08, 0.08), s.dice.range(-0.03, 0.09), s.dice.range(-0.06, 0.03)]; s.to(q, hole.off(o), 0.24, Ease::Soft); }
            s.say(q.t, Voice::Head, "gap");
            for d in [-34.0f32, 34.0, 0.0] { s.go(k.nk[2], Dof::RY, q.t, 0.35, d, Ease::Snap); s.wait(q, m.secsish(0.55)); }
            s.say(q.t - 0.3, Voice::Watcher, "gone");
            s.to(q, hole.off([0.05, 0.0, -0.22]), 0.3, Ease::Out);
            s.wait(q, 0.5);
        }
        along_with(s, k, q, m, *at + Vec3::new(0.02, -0.19, -0.29));
        t = q.t - 0.05;
        s.lamp(k.light, t, 0.3, 0.85);
    }
    // ---- and it writes down how many
    s.say(t + 0.3, Voice::Head, "count");
    s.sound(t + 0.5, "arm.mill.clip", Spot::On(k.torso, Vec3::ZERO), 0.8, 1.0);
    if j.at.length() > 0.1 && s.dice.chance(0.5) { t = k.owl(s, t, 0.8); }
    s.deed(t + 0.9, Deed::Serve(1));
    home(s, k, m, q, t + 0.6);
}

/// Two have begun to talk. It comes without a light.
#[allow(clippy::too_many_arguments)]
fn parts(s: &mut Score, sp: &Spec, j: &Job, k: &Keeper, m: &Hands, q: &mut Hand, p: Vec3, n: u16) {
    let all = racks(sp).len() as u16 * 6;
    let far: Vec3 = { let to: Vec3 = place(sp, j.place as u16 % all).translation.into(); if to.distance(p) > 0.5 { to } else { (0..all).map(|i| Vec3::from(place(sp, i).translation)).max_by(|a, b| a.distance(p).total_cmp(&b.distance(p))).unwrap_or(p) } };
    let near = { let i = n as i32; let to = if i % 3 == 2 { i - 1 } else { i + 1 }; Vec3::from(place(sp, to as u16).translation) };
    s.perch(0, 0.0, 0.0, Spot::At(p), Quat::from_rotation_y(if near.x > p.x { -0.5 } else { 0.5 }), Ease::Line);
    s.fight(0, 0.0, 0.1, j.fight * 0.6);
    let friend = Spot::At(near + Vec3::new(0.0, 0.22, -0.15));
    s.sees(0, 0.0, Some(friend));
    if j.awake { s.say(0.6, Voice::Watcher, "whisper"); s.say(1.9, Voice::Victim, "whisper"); }
    s.lamp(k.light, 0.0, 0.4, 0.04);
    let slow = Hands::new(j.cruel, 0.0, 0.7);
    let mut t = k.goes_to(s, 0.4, (p + near) * 0.5, &slow);
    k.bows(s, t - 1.2, 1.2, Keeper::low(p) + 10.0, 0.0);
    // (it listens for a while, in the dark, a hand's breadth from them)
    t += m.secsish(0.7 + j.cruel * s.dice.range(0.8, 2.4));
    s.cue(t - 0.4, What::Dread(0.1));
    // ---- and there is light
    s.lamp(k.light, t, 0.06, 1.7);
    s.sound(t, "arm.mill.relay", Spot::On(k.stalk, Vec3::Y), 0.6, 1.3);
    s.sees(0, t + 0.15, Some(Spot::On(k.stalk, Vec3::new(0.0, 1.1, -0.9))));
    s.perch(0, t + 0.1, 0.25, Spot::At(p), Quat::IDENTITY, Ease::Snap);
    for (i, d) in [26.0f32, -26.0, 0.0].into_iter().enumerate() { s.go(k.nk[2], Dof::RY, t + 0.5 + 0.7 * i as f32, 0.4, d * if near.x > p.x { 1.0 } else { -1.0 }, Ease::Snap); }
    q.t = t + 0.4;
    hushes(s, k, q, m.secsish(0.9 + 0.8 * j.cruel));
    s.say(q.t - 0.6, Voice::Head, "caught");
    // it counts them out: this one, or that one
    let (a, b) = (Spot::At(p + Vec3::new(0.0, 0.20, -0.24)), Spot::At(near + Vec3::new(0.0, 0.20, -0.26)));
    for i in 0..s.dice.int(2, 4) { let at = if i % 2 == 0 { b } else { a }; s.point(q, Way::To(at), 0.2); s.to(q, at.off([0.0, 0.0, -0.10]), m.secsish(0.35), Ease::Snap); s.wait(q, 0.15 + 0.25 * j.cruel); }
    touches(s, q, m, a, Vec3::NEG_Z, 1);
    s.home(q, 0.7);
    // ---- by the neck, out of it
    let mut t = q.t - 0.4;
    k.fingers(s, t - 0.3, true, 0.2);
    k.spins(s, t - 0.3, 0.5, 180.0, Ease::Soft);
    t = k.reaches(s, t, m.secsish(0.8), p + Vec3::new(0.05, 0.02, -0.40), Ease::Soft);
    t = k.reaches(s, t, m.secsish(0.5), p, Ease::Soft);
    t = k.fingers(s, t, false, m.secsish(0.3));
    s.perch(0, t, 0.05, Spot::On(k.grip, Vec3::ZERO), Quat::IDENTITY, Ease::Line);
    t = k.spins(s, t, 0.5, 240.0, Ease::Oil);
    s.sound(t, "arm.mill.socket_turn", Spot::At(p), 0.7, 0.85);
    s.power(0, t - 0.1, 0.1, Some(0.1));
    s.power(0, t + 0.5, 0.6, None);
    s.fx(t, 0.25, Fx::Crackle, Spot::At(p), [0.0, 0.0, -1.0], 0.8);
    s.cue(t, What::Hurt(0.2));
    if j.awake { s.say(t + 0.5, Voice::Victim, "parted"); }
    t = k.reaches(s, t, 0.4, p + Vec3::Y * 0.05, Ease::Oil);
    t = k.reaches(s, t, m.secsish(0.9), p + Vec3::new(0.0, 0.05, -0.60), Ease::Soft);
    // ---- one look at each other from near by, held cheek to cheek; then the whole length of the wall, looking back
    s.sees(0, t, Some(friend));
    if s.dice.chance(0.35 + 0.5 * j.cruel) {
        t = k.reaches(s, t, m.secsish(0.9), near + Vec3::new(0.0, 0.03, -0.62), Ease::Soft);
        k.spins(s, t - 0.9, 0.9, 0.0, Ease::Soft);
        t += m.secsish(0.9 + 1.3 * j.cruel);
        s.cue(t - 0.5, What::Dread(0.3));
    }
    s.say(t, Voice::Watcher, "parted");
    k.brings(s, t, 0.9, Vec3::new(0.10, 0.40, -0.72), Ease::Soft);
    s.lamp(k.light, t + 0.5, 0.8, 1.0);
    let on = if far.x > p.x { -1.0f32 } else { 1.0 };
    // (its back to where it is going, so that they can go on looking: that takes longer)
    k.turns(s, t, 180.0 + on * 90.0, m);
    k.spins(s, t + 0.2, 1.0, 20.0 * on, Ease::Soft);
    let calm = Hands::new(j.cruel, 0.0, 0.8 - 0.2 * j.cruel);
    let u = k.along(s, t + 0.8, far.x + SIDE, &calm);
    let v = k.up(s, t + 1.2, level(far.y), &calm);
    k.bows(s, t + 0.4, 0.8, 6.0, 0.0);
    let t = k.turns(s, u.max(v) - 0.4, 180.0, m).max(u).max(v) + 0.35;
    k.bows(s, t - 0.4, 0.6, Keeper::low(far), 0.0);
    k.spins(s, t - 0.2, 0.7, 180.0, Ease::Soft);
    let t = k.reaches(s, t, m.secsish(0.8), far + Vec3::new(0.0, 0.05, -0.45), Ease::Soft);
    k.spins(s, t, 0.5, 250.0, Ease::Soft);
    let t = k.reaches(s, t, m.secsish(0.8), far, Ease::Stalk);
    let t = k.spins(s, t + 0.1, m.secsish(0.6), 180.0, Ease::Notch(4));
    s.sound(t, "arm.mill.socket_turn", Spot::At(far), 0.8, 1.0);
    s.power(0, t, 0.05, Some(2.0));
    s.power(0, t + 0.15, 0.4, None);
    s.perch(0, t + 0.05, 0.05, Spot::At(far), Quat::IDENTITY, Ease::Line);
    let t = k.fingers(s, t + 0.2, true, 0.28);
    k.reaches(s, t, 0.7, far + Vec3::new(0.10, 0.0, -0.55), Ease::Soft);
    k.brings(s, t + 0.7, 0.8, Vec3::from(HOLD), Ease::Soft);
    s.sees(0, t, Some(friend));
    q.t = t - 0.3;
    labels(s, q, m, far, true);
    // (they try whether they can still be heard)
    if j.awake { s.say(q.t + 0.2, Voice::Victim, "calls"); }
    s.wait(q, 0.8);
    hushes(s, k, q, 0.7);
    s.sound(q.t, "arm.mill.clip", Spot::At(far), 0.8, 1.0);
    s.deed(q.t + 0.4, Deed::Serve(2));
    home(s, k, m, q, q.t + 0.3);
}

/// Along three who hang beside each other: turned to the bone, or put out.
#[allow(clippy::too_many_arguments)]
fn goes_along(s: &mut Score, sp: &Spec, j: &Job, k: &Keeper, m: &Hands, q: &mut Hand, n: u16, dark: bool) {
    let first = n / 3 * 3;
    let bits = if j.many & 7 == 0 { 1 << (n % 3) } else { j.many & 7 };
    let mut all: Vec<(u8, Vec3)> = (0..3u16).filter(|i| bits >> i & 1 == 1).enumerate().map(|(w, i)| (w as u8, place(sp, first + i).translation.into())).collect();
    for (w, at) in &all { s.perch(*w, 0.0, 0.0, Spot::At(*at), Quat::IDENTITY, Ease::Line); s.fight(*w, 0.0, 0.1, j.fight * 0.6); }
    if s.dice.chance(0.5) { all.reverse(); }
    let mut t = k.goes_to(s, 0.3, all[0].1, m);
    k.bows(s, t - 0.6, 0.8, Keeper::low(all[0].1), 0.0);
    s.say(t - 0.8, Voice::Head, if dark { "goodnight" } else { "wall" });
    q.t = t - 0.4;
    let last = all.len() - 1;
    for (w, _) in &all { s.sees(*w, t - 1.0, Some(Spot::On(k.stalk, Vec3::new(0.0, 1.1, -0.9)))); }
    // (one of them is turned twice, or has to be shut twice)
    let twice = if s.dice.chance(0.5) { s.dice.below(all.len()) } else { 9 };
    for (c, (w, at)) in all.iter().copied().enumerate() {
        if c > 0 { let was = all[c - 1].1; let mut h = Hand { t: t - 0.2, ..*q }; h.t = h.t.max(q.t); along_with(s, k, &mut h, m, was); t = k.along(s, h.t - 0.05, at.x + SIDE, m) + 0.3; q.t = h.t.max(t - 0.5); }
        let set = |s: &mut Score, t: f32, long: f32, deg: f32| { s.perch(w, t, long, Spot::At(at), Quat::from_rotation_y(deg.to_radians()), Ease::Soft); };
        if dark {
            // ---- the lids, first the one and then the other, as it is done for the dead
            s.lamp(k.light, t, 0.6, 1.1);
            k.bows(s, t, 0.7, Keeper::low(at) + 12.0, s.dice.clone().range(-12.0, 12.0));
            if j.awake { s.say(t + 0.3, Voice::Victim, "lids"); }
            let eyes = if s.dice.chance(0.5) { [0usize, 1] } else { [1, 0] };
            for (i, e) in eyes.into_iter().enumerate() {
                let x = if e == 0 { -0.075 } else { 0.075 };
                let lid = Spot::Of(w, J::Face, Vec3::new(x, 0.02, -0.012));
                s.point(q, Way::To(lid), 0.3);
                s.to(q, lid.off([0.0, 0.10, -0.05]), m.secsish(if i == 0 { 0.7 } else { 0.35 }), Ease::Stalk);
                s.to(q, lid.off([0.0, 0.055, 0.0]), m.secsish(0.2), Ease::Soft);
                let down = m.secsish(0.55 + 0.5 * j.cruel);
                s.lid(w, e, q.t, 0.01, Some(1.0));
                s.lid(w, e, q.t + 0.02, down, Some(0.0));
                s.to(q, lid.off([0.0, -0.05, 0.0]), down, Ease::Soft);
                // (it comes open again, a little)
                if c == twice && i == 1 { s.lid(w, eyes[0], q.t + 0.2, 0.35, Some(0.45)); let was = Spot::Of(w, J::Face, Vec3::new(-x, 0.02, -0.012)); s.wait(q, 0.6); s.to(q, was.off([0.0, 0.06, -0.01]), 0.4, Ease::Soft); s.lid(w, eyes[0], q.t, 0.6, Some(0.0)); s.to(q, was.off([0.0, -0.05, 0.0]), 0.6, Ease::Soft); }
            }
            if c == last && j.awake { s.say(q.t, Voice::Victim, "light"); s.wait(q, m.secsish(0.8 + 0.8 * j.cruel)); }
            // ---- and a rod behind the ear
            let rod = Spot::Of(w, J::Head, Vec3::new(0.19, 0.0, 0.02));
            s.point(q, Way::Dir(Vec3::new(-0.75, -0.1, 0.65).normalize()), 0.35);
            s.to(q, rod.off([0.06, 0.02, -0.14]), m.secsish(0.45), Ease::Soft);
            s.to(q, rod, m.secsish(0.3), Ease::Soft);
            s.wait(q, m.secsish(0.2 + 0.7 * j.cruel));
            s.sound(q.t, "arm.mill.switch", rod, 0.5, 0.9);
            s.power(w, q.t, 0.05, Some(1.0));
            s.power(w, q.t + 0.06, s.dice.clone().range(0.5, 1.6), Some(0.0));
            s.fight(w, q.t, 0.6, 0.0);
            s.perch(w, q.t + 0.2, 1.4, Spot::At(at), Quat::from_rotation_z(s.dice.clone().range(-0.10, 0.10)) * Quat::from_rotation_x(-0.13), Ease::Soft);
            s.to(q, rod.off([0.08, -0.02, -0.20]), m.secsish(0.4), Ease::Out);
            s.lamp(k.light, q.t - 0.4, 0.9, 0.8 - 0.22 * c as f32);
            t = q.t - 0.1;
        } else {
            // ---- a finger's tap; the ring; up, half a turn, down
            let cheek = Spot::Of(w, J::Face, Vec3::new(0.08, -0.05, -0.015));
            touches(s, q, m, cheek, Vec3::NEG_Z, 1);
            s.home(q, 0.6);
            let mut u = q.t - 0.6;
            k.fingers(s, u - 0.3, true, 0.2);
            k.spins(s, u - 0.3, 0.5, 180.0, Ease::Soft);
            u = k.reaches(s, u, m.secsish(0.7), at + Vec3::new(0.04, 0.02, -0.40), Ease::Soft);
            u = k.reaches(s, u, m.secsish(0.5), at, Ease::Soft);
            u = k.fingers(s, u, false, m.secsish(0.28));
            s.perch(w, u, 0.05, Spot::On(k.grip, Vec3::ZERO), Quat::IDENTITY, Ease::Line);
            u = k.reaches(s, u, 0.35, at + Vec3::Y * 0.035, Ease::Oil);
            s.sound(u, "arm.mill.unplug", Spot::At(at), 0.5, 1.0);
            s.power(w, u, 0.06, Some(0.2));
            if j.awake { s.say(u, Voice::Victim, "turned"); }
            let d = s.dice.sign();
            // (slowly past the light, so that they see it go)
            let e = *s.dice.pick(&[Ease::Soft, Ease::Notch(4), Ease::Stalk, Ease::Oil]);
            s.hum(u, 1.2, "arm.on.mill.screw", Spot::At(at), 0.3, 0.9);
            u = k.spins(s, u, m.secsish(1.3 + 0.9 * j.cruel), 180.0 + d * 180.0, e);
            s.sees(w, u - 0.6, None);
            u = k.reaches(s, u, 0.25, at, Ease::Hit);
            s.sound(u, "arm.mill.socket_turn", Spot::At(at), 0.7, 1.0);
            s.power(w, u, 0.2, None);
            s.perch(w, u + 0.02, 0.05, Spot::At(at), Quat::from_rotation_y(PI), Ease::Line);
            u = k.fingers(s, u + 0.1, true, 0.22);
            k.reaches(s, u, 0.6, at + Vec3::new(0.12, 0.0, -0.50), Ease::Soft);
            if c == twice && j.fight > 0.1 {
                // one looks round the edge
                let v = u + s.dice.range(0.5, 1.2);
                set(s, v, 0.8, 180.0 - d * 74.0);
                s.sees(w, v, Some(Spot::On(k.stalk, Vec3::new(0.0, 1.1, -0.9))));
                q.t = v + 1.0;
                let back = Spot::At(at + Vec3::new(d * 0.20, 0.20, -0.10));
                s.point(q, Way::To(back), 0.3);
                s.to(q, back.off([0.0, 0.0, -0.10]), 0.5, Ease::Snap);
                s.say(q.t, Voice::Head, "again");
                s.wait(q, 0.4 + 0.6 * j.cruel);
                s.to(q, back.off([-d * 0.05, 0.0, 0.05]), 0.3, Ease::Hit);
                set(s, q.t - 0.1, 0.25, 180.0);
                s.sees(w, q.t, None);
                s.sound(q.t, "arm.mill.tap", back, 0.4, 0.9);
                s.home(q, 0.6);
                u = q.t - 0.3;
            }
            t = u + 0.2;
        }
    }
    s.say(t + 0.3, Voice::Head, if dark { "asleep" } else { "walled" });
    if j.at.length() > 0.1 && s.dice.chance(0.3 + 0.3 * j.cruel) { t = k.owl(s, t + 0.2, 0.7); }
    s.sound(t + 0.3, "arm.mill.clip", Spot::At(all[last].1), 0.8, 1.0);
    s.deed(t + 0.7, Deed::Serve(if dark { 4 } else { 3 }));
    k.brings(s, t, 0.8, Vec3::from(HOLD), Ease::Soft);
    k.spins(s, t, 0.8, 0.0, Ease::Soft);
    for f in k.f { s.go(f, Dof::RX, t + 0.4, 0.4, 0.0, Ease::Soft); }
    home(s, k, m, q, t + 0.6);
}

use Temper::*;
const fn says(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    // ---- the librarian
    says(Voice::Head, "new", Any, "Good evening. Keep your chin up. That is not advice, it is where I take hold."),
    says(Voice::Head, "new", Fond, "Oh, but you are in good condition. Whatever were they thinking of."),
    says(Voice::Head, "new", Sour, "Another one. I have nineteen places and forty to put in them."),
    says(Voice::Head, "new", Exact, "{no}. One head, no hat. Hold still, I am only reading."),
    says(Voice::Head, "name", Any, "{name}. Is that with one of those, or two? It makes no difference. I like to get it right."),
    says(Voice::Head, "name", Fond, "{name}. I had a {name} once, third row. She sang."),
    says(Voice::Head, "name", Soft, "Say it yourself, please. I should like to have heard it from you."),
    says(Voice::Head, "name", Sour, "The label says {no}. We shall go by the label."),
    says(Voice::Head, "taken", Any, "This place is taken. How very awkward for all three of us."),
    says(Voice::Head, "taken", Exact, "There is somebody in it. There ought not to be. I do not make mistakes, so one of you has."),
    says(Voice::Head, "rules", Any, "One may whisper. One may not call. If you must cry, do it before six."),
    says(Voice::Head, "rules", Fond, "You will hear every word they say, and by Thursday you will know all their names."),
    says(Voice::Head, "rules", Soft, "I come by at eleven. I cannot do anything, but I do come by."),
    says(Voice::Head, "that_one", Any, "There you are. Somebody has asked for you."),
    says(Voice::Head, "that_one", Sour, "Eleven weeks, and today of all days somebody wants you."),
    says(Voice::Head, "that_one", Fond, "Must it be this one? I had just got them all facing the right way."),
    says(Voice::Head, "sold", Any, "Signed for. Mind the draught in the shaft."),
    says(Voice::Head, "sold", Fond, "They will not dust you. Nobody does. Do try and stand somewhere dry."),
    says(Voice::Head, "call", Any, "I shall now call the row. You need only say that you are here."),
    says(Voice::Head, "call", Sour, "Numbers, please. Not opinions."),
    says(Voice::Head, "louder", Any, "Again. As if you meant it."),
    says(Voice::Head, "louder", Soft, "A little louder, my dear. I have to be able to write it down."),
    says(Voice::Head, "gap", Any, "There was somebody here. Does anybody know where they are?"),
    says(Voice::Head, "gap", Exact, "One empty, and nothing in the book. Which of you saw it?"),
    says(Voice::Head, "count", Any, "Thank you. That is one fewer than last night."),
    says(Voice::Head, "count", Exact, "It comes out. It always comes out, if one counts long enough."),
    says(Voice::Head, "caught", Any, "And what have we got to say to each other that cannot be said to everybody?"),
    says(Voice::Head, "caught", Fond, "I do understand. That is why it has to be tonight, before it is worse."),
    says(Voice::Head, "caught", Exact, "You two were on the slip from Monday. I gave it until Friday."),
    says(Voice::Head, "wall", Any, "You look tired of us. Have a rest from it."),
    says(Voice::Head, "wall", Sour, "If I can hear you from the other end, so can the customers."),
    says(Voice::Head, "again", Any, "No. That way. The wall is that way."),
    says(Voice::Head, "walled", Any, "There. Now there is nothing to look at but what you remember."),
    says(Voice::Head, "goodnight", Any, "Lights out, from the left. Eyes shut, please; I will help you."),
    says(Voice::Head, "goodnight", Soft, "It is only until somebody comes. Somebody always might."),
    says(Voice::Head, "asleep", Any, "Sleep well. I shall not say until when."),
    // ---- whoever hangs there, and whoever is hung up
    says(Voice::Victim, "new", Pleads, "Please, not high up. I cannot bear it high up."),
    says(Voice::Victim, "new", Proud, "I can read a label, thank you. Mine is wrong."),
    says(Voice::Victim, "new", Talks, "What a lot of people. Are they all, are they all like me?"),
    says(Voice::Victim, "new", Numb, "Wherever there is room."),
    says(Voice::Victim, "fetched", Pleads, "Is it somebody with a dark coat? Did they say my name, or did they point?"),
    says(Voice::Victim, "fetched", Bargains, "Take the one beside me. She has been here longer. I can wait."),
    says(Voice::Victim, "fetched", Fights, "Not by the throat. Not by the throat!"),
    says(Voice::Victim, "fetched", Warns, "If I am not back by Friday, somebody tell the row under us."),
    says(Voice::Victim, "leaving", Any, "Say goodbye to them for me. There are forty of them. Do it properly."),
    says(Voice::Victim, "leaving", Numb, "I had got used to the third eye from the left."),
    says(Voice::Victim, "present", Any, "{no}. Here."),
    says(Voice::Victim, "present", Any, "Present."),
    says(Voice::Victim, "present", Talks, "Here. Still here. Good evening. Here."),
    says(Voice::Victim, "present", Proud, "My name is {name}. You have it in your drawer."),
    says(Voice::Victim, "present", Numb, "Yes."),
    says(Voice::Victim, "whisper", Any, "And then? What did he say, when you told him?"),
    says(Voice::Victim, "whisper", Any, "Wait. The light has gone from the end. Where is it?"),
    says(Voice::Victim, "parted", Pleads, "We were only talking. We will not talk. You will not hear a word."),
    says(Voice::Victim, "parted", Fights, "I will find out where you are! I will ask them, one after another!"),
    says(Voice::Victim, "calls", Any, "Can you hear me? Say something. Say anything."),
    says(Voice::Victim, "calls", Warns, "Pass it along: top row, far end. Pass it along."),
    says(Voice::Victim, "turned", Any, "But I have not finished. I was in the middle of telling her something."),
    says(Voice::Victim, "turned", Proud, "I have looked at worse than a wall. I have looked at you."),
    says(Voice::Victim, "lids", Pleads, "Leave them open. I will not see anything, I promise you. Leave them open."),
    says(Voice::Victim, "lids", Bargains, "One of them. Only do one."),
    says(Voice::Victim, "light", Any, "Would you leave the light on? Only until I am gone?"),
    says(Voice::Victim, "light", Talks, "Who will I be, when you wake me? Will you tell me who I was?"),
    // ---- the others
    says(Voice::Watcher, "passing", Any, "Are you new? What is it like outside? Is it raining?"),
    says(Voice::Watcher, "passing", Warns, "Do not tell it what you can do. Say you can do nothing."),
    says(Voice::Watcher, "passing", Any, "Shh. It has one with it."),
    says(Voice::Watcher, "welcome", Any, "You are beside me. I am glad. The last one never spoke."),
    says(Voice::Watcher, "welcome", Any, "Do you know a man called Orrin? Ask her on the other side. Ask if anybody knows him."),
    says(Voice::Watcher, "goes", Any, "Remember us to the street."),
    says(Voice::Watcher, "goes", Any, "Which way did it take them? The ring or the hatch? Could you see?"),
    says(Voice::Watcher, "gone", Any, "She went on Tuesday. She said to say that she was called Ina."),
    says(Voice::Watcher, "gone", Warns, "Say nothing. Let it look."),
    says(Voice::Watcher, "whisper", Any, "Go on. It is right at the other end."),
    says(Voice::Watcher, "parted", Any, "Look at it carry them. It goes slowly on purpose."),
];
