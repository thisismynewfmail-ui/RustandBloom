//! What the machines of a nest have in common: what they stand on, the beam that brings people to them from the rail, the cradle they are put down in, the desk, and arms that have grown.

use super::flesh::{meander, runes};
use super::score::{span, Moment, CRADLE, HAND, LIES, WORK};
use super::stuff as N;
use crate::arm::{Make, Size, Tool};
use crate::kit::{Bench, Id, F, P3};
use crate::rig::{Pose, Reach, Rig, Spot, Way};
use glam::Vec3;

/// How high the beam is that the hoist goes along, and how high the hook rests.
pub const BEAM: f32 = 8.05;
const RESTS: f32 = 6.7;

/// A round stone that something has been let into, two steps high, with their pattern round its edge.
pub fn plinth(k: &mut Bench, r: f32, high: f32) {
    k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[r * 1.12, 0.0], [r * 1.12, high * 0.45], [r * 1.02, high * 0.45], [r, high], [r * 0.72, high]], 20, N::BRONZE).draw(F::Skin, |t, d| meander(t, 7, Some(N::RUNE), d.f()));
    k.lathe([0.0, high, 0.0], [0.0, 1.0, 0.0], &[[r * 0.72, 0.0], [r * 0.66, 0.012], [0.0, 0.012]], 20, N::SCALES);
    k.ring([0.0, 0.0, 0.0], 8, r * 1.02, |k, i| if i % 2 == 0 { k.feeler(&[[0.0, 0.0, 0.0], [0.05, high * 1.2, -0.02], [0.0, high * 0.9, 0.22]], 0.07, 0.03, 5, N::BONE); });
}

/// The beam from the rail to over the machine, two arches that carry it, and the hoist on it with its hook.
pub fn hoist(k: &mut Bench) {
    k.beam([0.0, BEAM, -8.1], [0.0, BEAM, 1.0], 0.20, 0.10, N::BRONZE);
    k.beam([0.0, BEAM + 0.16, -8.1], [0.0, BEAM + 0.16, 1.0], 0.07, 0.26, N::CHITIN);
    for i in 0..6 { let z = -7.4 + i as f32 * 1.5; k.cone([0.0, BEAM + 0.10, z], [0.0, BEAM + 0.36, z + 0.30], 0.10, 0.05, 5, N::BONE_RIBS); }
    for s in [-1.0f32, 1.0] {
        k.feeler(&[[s * 2.75, 0.0, 0.75], [s * 3.05, 2.6, 0.70], [s * 2.5, 5.6, 0.55], [s * 1.0, 7.7, 0.45], [0.0, BEAM + 0.22, 0.45]], 0.26, 0.13, 8, N::CHITIN);
        k.feeler(&[[s * 2.75, 0.0, 0.40], [s * 2.80, 2.4, 0.45], [s * 2.2, 5.2, 0.42], [s * 0.7, 7.5, 0.42]], 0.09, 0.05, 5, N::TENDON);
        for (y, x) in [(1.2f32, 2.93f32), (2.6, 3.03), (4.0, 2.86), (5.4, 2.52)] { k.feeler(&[[s * x, y, 0.66], [s * (x + 0.30), y + 0.16, 0.86], [s * (x + 0.42), y + 0.52, 0.98]], 0.07, 0.012, 5, N::BONE); }
        k.slit([s * 2.80, 3.3, 0.52], [-s, 0.0, -0.6], [0.0, 1.0, 0.0], 0.7, 0.07, N::CHITIN, N::SLIT);
    }
    let hoist = k.part("hoist", [0.0, BEAM, 0.0], |k| {
        for z in [-0.20f32, 0.20] { for x in [-0.09f32, 0.09] { k.tube([x - 0.02, 0.10, z], [x + 0.02, 0.10, z], 0.07, 8, N::STEEL); } }
        k.loft(&[([0.0, 0.02, 0.0], [0.36, 0.62], 3.0), ([0.0, -0.16, 0.0], [0.42, 0.56], 3.0), ([0.0, -0.34, 0.0], [0.20, 0.30], 2.2)], [0.0, -1.0, 0.0], 8, N::CHITIN);
        k.eye([0.0, -0.12, -0.27], [0.0, -0.7, -1.0], 0.07, N::BONE, N::GLARE);
    });
    let hook = k.part("hook", [0.0, RESTS, 0.0], |k| {
        k.lathe([0.0, 0.24, 0.10], [0.0, -1.0, 0.0], &[[0.05, 0.0], [0.13, 0.06], [0.15, 0.14], [0.06, 0.24]], 8, N::BRONZE);
        k.feeler(&[[0.0, 0.02, 0.10], [0.0, -0.30, 0.22], [0.0, -0.62, 0.20]], 0.055, 0.04, 6, N::BONE_RIBS);
    });
    // (four fingers that take her under the arms and round the ribs)
    k.on(hook, |k| for (i, (y, r)) in [(-0.52f32, 0.27f32), (-0.74, 0.24)].into_iter().enumerate() { for (n, s) in [("l", -1.0f32), ("r", 1.0)] {
        k.part(&format!("finger{i}.{n}"), [s * 0.04, y, 0.20], |k| { k.feeler(&[[0.0; 3], [s * r * 0.8, 0.02, -0.02], [s * r, 0.0, -0.22], [s * r * 0.35, -0.02, -0.37]], 0.030, 0.012, 5, N::BONE); });
    } });
    for (n, x) in [("line.l", -0.05f32), ("line.r", 0.05)] { k.cable(n, (hoist, [x, -0.30, 0.0]), (hook, [x, 0.24, 0.10]), 7.4, 0.016, N::CABLE); }
}
/// The hoist where the moment has it.
pub fn pose_hoist(r: &Rig, p: &mut Pose, m: &Moment, t: f32) {
    let s = Vec3::from(m.at.translation);
    let (hook, z, shut) = if m.hoist.2 { (s.y + 1.98, s.z, 1.0) } else { let up = span(t, WORK.0, WORK.0 + 0.10); let low = m.low + 1.98; (low + (RESTS - low) * up, -7.6 * span(t, 0.40, 0.55), 1.0 - span(t, WORK.0, WORK.0 + 0.03)) };
    p.slide(r.bone("hoist"), Vec3::Z * z);
    p.slide(r.bone("hook"), Vec3::new(0.0, hook - RESTS, z));
    for i in 0..2 { for (n, s) in [("l", -1.0f32), ("r", 1.0)] { p.turn(r.bone(&format!("finger{i}.{n}")), Vec3::Y, s * 68.0 * (1.0 - shut)); } }
}

/// Where whoever is done is put down: half a shell, with a rim of ribs that lean outwards.
pub fn cradle(k: &mut Bench) {
    k.moved(CRADLE.into(), |k| {
        let y = LIES - 0.17;
        k.loft(&[([0.0, y - 0.05, -1.04], [0.34, 0.12], 2.2), ([0.0, y - 0.10, -0.62], [0.74, 0.22], 2.2), ([0.0, y - 0.10, 0.62], [0.72, 0.22], 2.2), ([0.0, y - 0.05, 1.02], [0.32, 0.12], 2.2)], [0.0, 0.0, 1.0], 10, N::HUSK);
        for i in 0..5 { let z = -0.72 + i as f32 * 0.36; for s in [-1.0f32, 1.0] { k.feeler(&[[s * 0.26, y - 0.10, z], [s * 0.46, y + 0.04, z], [s * 0.56, y + 0.26, z + 0.03]], 0.036, 0.012, 5, N::BONE); } }
        k.loft(&[([0.0, 0.0, 0.0], [0.70, 0.90], 2.2), ([0.0, 0.18, 0.0], [0.42, 0.56], 2.2), ([0.0, y - 0.32, 0.0], [0.26, 0.34], 2.2), ([0.0, y - 0.12, 0.0], [0.42, 0.72], 2.2)], [0.0, 1.0, 0.0], 9, N::CHITIN);
    });
}
/// Where one stands who works it, there is something like a lectern, with a pane of signs on it and a lever at its side.
pub fn desk(k: &mut Bench) {
    k.turned(HAND.into(), [0.0, -28.0, 0.0], |k| k.moved([HAND.x, 0.0, HAND.z + 0.62], |k| {
        k.loft(&[([0.0, 0.0, 0.10], [0.50, 0.46], 2.6), ([0.0, 0.12, 0.08], [0.28, 0.26], 2.2), ([0.0, 0.62, 0.05], [0.22, 0.20], 2.2), ([0.0, 0.92, 0.0], [0.52, 0.30], 2.6)], [0.0, 1.0, 0.0], 9, N::RIBBED);
        k.cube_r([0.0, 1.03, -0.02], [0.66, 0.06, 0.42], [-26.0, 0.0, 0.0], N::BRONZE).draw(F::Sides, |t, d| meander(t, 4, None, d.f()));
        k.part_r("pane", [0.0, 1.075, -0.035], [-26.0, 0.0, 0.0], |k| { k.cube([0.0, 0.0, 0.0], [0.54, 0.018, 0.30], N::LETTERS); });
        k.both(|k| { k.feeler(&[[0.34, 0.94, 0.12], [0.44, 1.10, 0.10], [0.40, 1.30, 0.04]], 0.030, 0.008, 5, N::BONE); });
        k.part("lever", [0.42, 0.96, -0.06], |k| { k.tube([0.0; 3], [0.0, 0.30, -0.10], 0.018, 6, N::ROD); k.lathe([0.0, 0.30, -0.10], [0.0, 0.94, -0.33], &[[0.018, 0.0], [0.040, 0.03], [0.034, 0.08], [0.010, 0.10]], 7, N::BONE); });
        k.eye([-0.24, 1.17, 0.13], [0.0, 0.3, -1.0], 0.026, N::CHITIN, N::AMBER);
    }));
}
pub fn pose_desk(r: &Rig, p: &mut Pose, on: bool, back: bool) {
    p.turn(r.bone("lever"), Vec3::X, if !on { 0.0 } else if back { -34.0 } else { 34.0 });
    p.heat(r.bone("pane"), 0.0);
}

/// An arm that has grown there: bones and tendons, and so long.
pub fn arm(k: &mut Bench, name: &str, at: P3, deg: P3, long: [f32; 2], heft: f32, tool: Tool) -> usize {
    k.arm(name, at, deg, Size { upper: long[0], fore: long[1], heft }, Make::Bone, tool)
}
/// It reaches for a place in the machine's room, pointing there from `way`; a little of its own accord as well.
#[allow(clippy::too_many_arguments)]
pub fn reach(r: &Rig, p: &mut Pose, name: &str, from: Vec3, to: Vec3, mix: f32, way: Vec3, open: f32, now: f32) {
    let k = now * 1.3 + name.len() as f32;
    let stir = Vec3::new(k.sin(), (k * 1.31).sin(), (k * 0.83).cos()) * 0.012;
    p.reach[r.arm(name)] = Some(Reach { from: Spot::At(from), to: Spot::At(to), mix, arc: Vec3::Y * 0.12, way: (Way::Dir(way), Way::Dir(way), 0.0), roll: 0.0, open, shake: stir });
}

/// A row of their signs on a plate, upright on something.
pub fn plate(k: &mut Bench, at: P3, deg: P3, n: i32, seed: u64) {
    let h = 0.075 * n as f32 + 0.04;
    k.turned(at, deg, |k| { k.cube(at, [0.12, h, 0.016], N::BRONZE).draw(F::Front, |t, _| runes(t, (1, 1), n, 1, true, N::RUNE, seed)); });
}
/// A part that turns about an axis of its own, evenly.
pub fn spins(r: &Rig, p: &mut Pose, name: &str, axis: Vec3, deg: f32) {
    if let Some(b) = r.has(name) { p.turn(b, axis, deg.rem_euclid(360.0)); }
}
pub fn part(r: &Rig, name: &str) -> Id {
    r.bone(name)
}
