//! A cup: what a head rides in on the chain. Three fingers round the jaw and the back of the skull, a socket for the neck with its cables in it, so
//! that whoever it is stays awake on the way. Its origin is the chain; it looks where the head looks.

use super::*;
use crate::dice::stir;
use crate::rig::Spot;
use crate::score::{Dof, Ease};
use crate::stuff as S;
use glam::Quat;

pub const MAKE: Make = Make {
    id: "cup",
    name: "a cup on the chain",
    sort: Sort::Carrier,
    room: [0.6, 0.6, 0.9],
    options: &[
        Choice { id: "hold", name: "Hold", about: "A head, upright, on its cables.", takes: takes::HEAD },
        Choice { id: "empty", name: "Empty", about: "Nobody in it.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [0.45, 30.0, 8.0, 2.0],
};
/// How high over the chain the neck ends.
pub const NECK: f32 = 0.30;

fn build(k: &mut Bench, s: &Spec) {
    cup(k, s, "");
}
/// The cup itself, on the chain at the origin. A station that takes heads has one of its own (`robin.rs`), with other names.
pub fn cup(k: &mut Bench, s: &Spec, pre: &str) {
    let cast = if s.house == 1 { S::BLACK_IRON } else { S::GULLET };
    k.cube([0.0, 0.03, 0.0], [0.16, 0.07, 0.26], S::IRON);
    k.tube([-0.12, 0.03, -0.08], [0.12, 0.03, -0.08], 0.022, 6, S::STEEL);
    k.tube([-0.12, 0.03, 0.08], [0.12, 0.03, 0.08], 0.022, 6, S::STEEL);
    let nod = k.bone(&format!("{pre}nod"), [0.0, 0.08, 0.0]);
    k.on(nod, |k| {
        k.gut(&[(Vec3::new(0.0, -0.03, 0.0), 0.075), (Vec3::new(0.0, 0.05, 0.02), 0.060), (Vec3::new(0.0, 0.12, 0.0), 0.080), (Vec3::new(0.0, 0.19, 0.0), 0.095)], 8, cast);
        k.lathe([0.0, 0.17, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.115, 0.02], [0.10, 0.045]], 10, S::STEEL);
        for (x, z) in [(0.09, 0.05), (-0.08, 0.07), (0.02, 0.11)] { k.hose_still(&[[x * 0.7, 0.0, z * 0.9 + 0.03], [x * 1.4, 0.10, z * 1.3 + 0.03], [x * 0.5, 0.21, z * 0.5]], 0.013, S::HOSE); }
        k.socket(&format!("{pre}neck"), [0.0, NECK - 0.08, 0.0], [0.0, 1.0, 0.0]);
        k.cube([0.075, 0.10, -0.045], [0.02, 0.03, 0.02], S::LAMP_AMBER);
        k.lamp([0.08, 0.10, -0.05], [1.0, 0.6, 0.2], 0.9);
    });
    // three fingers: two at the jaw, one behind
    for (i, deg) in [118.0f32, -118.0, 0.0].into_iter().enumerate() {
        let (sn, c) = deg.to_radians().sin_cos();
        k.on(nod, |k| k.part_r(&format!("{pre}f{i}"), [sn * 0.10, 0.14, c * 0.10], [0.0, deg, 0.0], |k| {
            k.tube([-0.022, 0.0, 0.0], [0.022, 0.0, 0.0], 0.018, 6, S::STEEL);
            k.gut(&[(Vec3::ZERO, 0.017), (Vec3::new(0.0, 0.05, 0.10), 0.017), (Vec3::new(0.0, 0.14, 0.155), 0.014), (Vec3::new(0.0, 0.25, 0.150), 0.010), (Vec3::new(0.0, 0.30, 0.125), 0.004)], 5, S::BONE);
        }));
    }
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    lives(rig, "", p, n);
}
/// What a cup does by itself, whoever's it is.
pub fn lives(rig: &Rig, pre: &str, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    let w = rig.bone(&format!("{pre}nod"));
    p.turn(w, Vec3::X, n.lean[0] * 0.6 + stir(n.clock * 0.5, s) * 1.2);
    p.turn(w, Vec3::Z, n.lean[1] * 0.6 + stir(n.clock * 0.4, s ^ 3) * 1.2);
    if let Some(l) = rig.lamps.iter().position(|l| l.bone == w) { p.lamp[l] = if n.awake > 0.1 { 1.0 } else { 0.15 }; }
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let shut = j.option == 0;
    for i in 0..3 {
        let b = rig.bone(["f0", "f1", "f2"][i]);
        s.set(b, Dof::RX, if shut { 0.0 } else { 34.0 });
    }
    if shut {
        // (a head is somebody of whom nothing else is there)
        let n = rig.socket("neck");
        s.perch(0, 0.0, 0.0, Spot::On(n.bone, n.at), Quat::IDENTITY, Ease::Line);
        s.fight(0, 0.0, 0.1, j.fight);
    }
    s.end(60.0);
    s.done()
}

