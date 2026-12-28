//! The cube: three rams and a lid. What goes in at the top comes out at the side, half a metre each way.

use crate::body::{Part, J};
use crate::dice::stir;
use crate::kit::{Bench, F};
use crate::rig::{Pose, Rig, Spot, Way};
use crate::station::{takes, Choice, Job, Make as Kind, Now, Sort, Spec};
use crate::score::{Deed, Dof, Ease, Fx, Score, Voice, What};
use crate::stuff as S;
use crate::arm::{Make, Size, Tool};
use glam::{Quat, Vec3};

pub const MAKE: Kind = Kind {
    id: "cuber",
    name: "the cube",
    sort: Sort::Station,
    room: [5.2, 4.2, 6.4],
    options: &[Choice { id: "press", name: "Press", about: "Everything that is in it, half a metre each way.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::LOAD }],
    build,
    habit,
    score,
    view: [2.4, 28.0, 10.0, 8.5],
};

fn build(k: &mut Bench, _: &Spec) {
    // ---- the frame: four columns like shin bones, a crown, a bed
    k.stand([0.0, 0.0, 0.0], [3.6, 0.42, 3.0], S::PLATE_DARK).band(F::Sides, 0.05, 0.16, S::HAZARD);
    k.both(|k| {
        for z in [-1.15, 1.15] {
            k.taper([1.45, 0.42, z], [0.55, 0.55], [1.40, 1.5, z], [0.40, 0.44], S::PLATE_RUST);
            k.taper([1.40, 1.5, z], [0.40, 0.44], [1.45, 4.3, z], [0.52, 0.56], S::PLATE_RUST);
            k.tube([1.42, 1.5, z - 0.26], [1.42, 1.5, z + 0.26], 0.19, 8, S::IRON);
            k.spine(&[[1.72, 0.5, z], [1.78, 1.9, z], [1.74, 4.2, z]], [1.0, 0.0, 0.0], 0.24, 0.17, S::BONE);
        }
        k.ribs([1.30, 1.7, 0.0], [1.35, 4.1, 0.0], [1.0, 0.0, 0.0], 5, 2.0, 0.55, 0.055, S::BONE);
    });
    k.stand([0.0, 4.3, 0.0], [3.6, 0.9, 2.9], S::PLATE_RUST).panel(F::Sides, 0.12).stencil(F::Front, [0.55, 0.22], "3 MIND YOUR HANDS", 2, 0xC9A227);
    k.taper([0.0, 5.2, 0.0], [2.6, 2.2], [0.0, 5.9, 0.0], [1.5, 1.4], S::PLATE_DARK);
    k.main_pipe(&[[0.9, 5.4, 0.6], [1.5, 5.8, 1.0], [2.1, 5.0, 1.4], [2.1, 0.5, 1.4]], 0.16, S::RUSTED);
    k.main_pipe(&[[-0.9, 5.4, 0.6], [-1.5, 6.0, 1.0], [-2.15, 5.2, 1.35], [-2.15, 0.4, 1.35]], 0.21, S::COPPER_PIPE);
    // ---- the box it happens in, open in front so that one can see
    k.stand([0.0, 0.42, 0.0], [1.7, 0.18, 1.7], S::STEEL);
    k.stand([0.0, 0.6, 0.98], [2.0, 1.5, 0.16], S::PLATE);
    // ---- three rams
    let top = k.part("top", [0.0, 3.55, 0.0], |k| {
        k.stand([0.0, -0.16, 0.0], [1.52, 0.46, 1.52], S::IRON).band(F::Sides, 0.0, 0.1, S::STEEL);
        for (x, z) in [(-0.45, -0.45), (0.0, -0.45), (0.45, -0.45), (-0.45, 0.0), (0.0, 0.0), (0.45, 0.0), (-0.45, 0.45), (0.0, 0.45), (0.45, 0.45)] { k.cone([x, -0.14, z], [x, -0.24, z], 0.13, 0.05, 6, S::STEEL); }
        k.tube([0.0, 0.3, 0.0], [0.0, 2.2, 0.0], 0.34, 12, S::ROD);
        k.both(|k| { k.tube([0.52, 0.3, 0.0], [0.52, 2.2, 0.0], 0.13, 8, S::ROD); });
    });
    let _ = top;
    k.both(|k| { let _ = k; });
    for (n, s) in [("left", 1.0f32), ("right", -1.0)] {
        k.part(n, [s * 1.0, 1.15, 0.0], |k| {
            k.cube([s * 0.05, 0.0, 0.0], [0.20, 0.98, 1.50], S::STEEL);
            k.tube([s * 0.12, 0.0, 0.0], [s * 1.5, 0.0, 0.0], 0.24, 10, S::ROD);
        });
        k.tube([s * 1.75, 1.15, 0.0], [s * 2.5, 1.15, 0.0], 0.40, 12, S::PLATE_RUST);
        k.flange([s * 1.78, 1.15, 0.0], [1.0, 0.0, 0.0], 0.36, 10, S::IRON);
        k.stand([s * 2.1, 0.0, 0.0], [0.7, 0.85, 0.7], S::PLATE_DARK);
    }
    // ---- what feeds them
    k.hose("feed.l", (0, [1.0, 5.3, -0.9], [0.4, 0.6, -0.8]), (0, [2.3, 1.55, -0.2], [0.2, 1.0, -0.5]), 4.9, 0.075, S::HOSE);
    k.hose("feed.r", (0, [-1.0, 5.3, -0.9], [-0.4, 0.6, -0.8]), (0, [-2.3, 1.55, -0.2], [-0.2, 1.0, -0.5]), 5.2, 0.075, S::HOSE);
    k.hose("feed.t", (0, [0.5, 5.9, -0.3], [0.2, 1.0, -0.6]), (0, [1.3, 5.2, -1.4], [0.2, 0.3, -1.0]), 1.9, 0.06, S::SINEW);
    let _ = k.dial("dial", [-1.0, 4.95, -1.5], [0.0, 0.2, -1.0], 0.20);
    k.cage_lamp([1.2, 4.3, -1.3], [0.0, -1.0, -0.2], 0.14, S::LAMP_AMBER, [1.0, 0.6, 0.2], 6.0);
    // ---- an arm on the crown that puts in what sticks out
    k.arm("picker", [0.0, 4.35, -1.35], [180.0, 0.0, 0.0], Size { upper: 1.35, fore: 1.25, heft: 0.24 }, Make::Bone, Tool::Tongs(0.42));
    k.arm("feeler", [-1.9, 0.0, -1.6], [0.0, -20.0, 0.0], Size { upper: 1.1, fore: 1.0, heft: 0.17 }, Make::Insect, Tool::Eye(0.26));
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let (top, l, r) = (rig.bone("top"), rig.bone("left"), rig.bone("right"));
    s.seat(0, 0.0, 0.0, Spot::at([0.0, 0.85, 0.15]), Quat::IDENTITY, Ease::Line);
    s.fight(0, 0.0, 0.3, 0.9);
    let mut eye = s.hand(rig.arm("feeler"));
    s.sees(0, 0.0, Some(Spot::On(rig.arms[eye.arm].tool, Vec3::ZERO)));
    s.point(&eye, Way::To(Spot::Limb(J::Head, Vec3::ZERO)), 0.5);
    s.to(&mut eye, Spot::limb(J::Face, [0.25, 0.05, -0.75]), 1.6, Ease::Stalk);
    let mut p = s.hand(rig.arm("picker"));
    s.open(&p, 1.0, 0.4, Ease::Out);
    s.point(&p, Way::To(Spot::Limb(J::WristL, Vec3::ZERO)), 0.8);
    s.to(&mut p, Spot::limb(J::WristL, [0.0, 0.1, -0.45]), 1.3, Ease::Snap);
    s.to(&mut p, Spot::limb(J::WristL, [0.0, 0.0, 0.0]), 0.5, Ease::Oil);
    s.open(&p, 0.0, 0.25, Ease::Hit);
    s.wait(&mut p, 0.6);
    s.home(&mut p, 1.0);
    let t = p.t;
    s.sees(0, t, Some(Spot::On(top, Vec3::ZERO)));
    s.go(top, Dof::Y, t, 2.6, -1.35, Ease::Oil);
    s.go(l, Dof::X, t + 2.0, 2.2, -0.45, Ease::Oil);
    s.go(r, Dof::X, t + 2.2, 2.2, 0.45, Ease::Oil);
    s.fx(t + 2.4, 2.0, Fx::Steam, Spot::at([0.0, 3.4, -0.8]), [0.0, 0.2, -1.0], 1.0);
    s.fx(t + 3.0, 1.4, Fx::Oil, Spot::at([0.0, 0.9, -0.8]), [0.0, 0.0, -1.0], 1.0);
    s.cue(t + 4.2, What::Jolt(0.6));
    s.deed(t + 4.2, Deed::Crush(1.0));
    s.say(t, Voice::Victim, "press");
    let _ = Part::Head;
    s.end(t + 6.0);
    s.done()
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let now = n.clock;
    let d = rig.bone("dial");
    p.turn(d, Vec3::Z, 100.0 - 30.0 * (0.5 + 0.5 * stir(now * 0.8, 3)));
}
