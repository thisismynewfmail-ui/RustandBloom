//! A stand with a collar on it, to look at the collar (not handed in).
use super::throat::{self, Limb, Throat};
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::kit::F;
use crate::rig::{Spot, Way};
use crate::score::{Dof, Ease};
use crate::stuff as S;
pub const MAKE: Make = Make { id: "head_try", name: "a collar", sort: Sort::Head, room: [0.7, 0.7, 1.7], options: throat::with_shared![Choice { id: "nothing", name: "Nothing", about: "", takes: takes::HEAD }], build, habit, score, view: [1.2, 24.0, 8.0, 2.2] };
fn build(k: &mut Bench, s: &Spec) {
    k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.24, 0.0], [0.22, 0.06], [0.09, 0.14], [0.07, 0.50], [0.08, 0.82], [0.05, 0.86]], 8, S::BLACK_IRON);
    k.stand([0.22, 0.0, 0.05], [0.12, 0.5, 0.12], S::PLATE_DARK).panel(F::Sides, 0.03);
    throat::throat_in(k, 0, [0.0, 1.0, 0.0], s.variant == 0, s.house);
    let a = k.arm("limb", [0.22, 0.50, 0.05], [0.0; 3], Size { upper: 0.30, fore: 0.28, heft: 0.05 }, Look::Bone, Tool::Claw(3, 0.10));
    k.at_home(a, [0.10, 0.10, -0.30], [0.0, -1.0, 0.0]);
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) { throat::alive(rig, p, n, 0); }
struct Arm;
impl Limb for Arm {
    fn lies(&self, s: &mut Score, rig: &Rig, life: f32, t: f32, long: f32) -> f32 {
        let mut h = s.hand_at(rig.arm("limb"), t);
        let at = if life > 0.5 { Spot::at([0.30, 0.62, -0.26]) } else { Spot::at([0.30, 0.30, -0.12]) };
        s.to(&mut h, at, long.max(0.02), Ease::Soft);
        s.point(&s.hand_at(rig.arm("limb"), t), Way::DOWN, long.max(0.02));
        t + long
    }
    fn tries(&self, s: &mut Score, rig: &Rig, t: f32, i: usize) -> f32 {
        let mut h = s.hand_at(rig.arm("limb"), t);
        s.to(&mut h, Spot::at([0.24 + 0.05 * i as f32, 0.46, -0.24]), 0.16, Ease::Snap);
        s.to(&mut h, Spot::at([0.30, 0.30, -0.12]), 0.3, Ease::Soft);
        h.t
    }
    fn at(&self, rig: &Rig) -> Spot { Spot::On(rig.arms[0].tool, glam::Vec3::ZERO) }
}
fn score(rig: &Rig, spec: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    if !throat::shared(&mut s, rig, spec, j, &Arm) { let q = Throat::of(rig, 0); s.go(q.seat, Dof::RY, 0.2, 1.0, 20.0, Ease::Soft); s.end(2.0); }
    s.done()
}
