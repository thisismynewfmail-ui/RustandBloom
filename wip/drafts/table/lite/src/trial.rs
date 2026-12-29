//! Not for the tree: one new thing of the kit after another, by itself.
use bloom_mill::{kit::Bench, rig::{Pose, Rig}, score::Score};
use super::*;
use crate::body::{Gait, Part, ELBOW, FINGERS, J, THUMB, WRIST};
use crate::rig::Spot;
use crate::score::{Deed, Dof, Ease, Limb, Share, What};
use crate::stuff as S;
use glam::Quat;
use bloom_mill::station::cradle::{self, beats, Table};

pub const MAKE: Make = Make {
    id: "trial", name: "a trial", sort: Sort::Station, room: [6.0, 5.0, 5.0],
    options: &[
        Choice { id: "hand", name: "A hand that shuts", about: "", takes: takes::BODY },
        Choice { id: "gait", name: "Somebody who goes", about: "", takes: takes::BODY },
        Choice { id: "comes", name: "It comes and goes", about: "", takes: takes::BODY },
    ],
    build, habit, score, view: [1.1, 10.0, 6.0, 3.6],
};
fn build(k: &mut Bench, s: &Spec) {
    k.stand([0.0, 0.0, 0.0], [5.0, 0.02, 4.4], S::PLATE_DARK);
    k.part("iron", [-0.17, 0.80, -0.90], |k| { k.tube([0.0, -0.02, 0.0], [0.0, 0.20, 0.0], 0.022, 8, S::STEEL); k.lathe([0.0, -0.01, 0.0], [0.0, 1.0, 0.0], &[[0.06, 0.0], [0.05, 0.01], [0.026, 0.02]], 9, S::BRASS); });
    k.part("rollers", [1.4, 0.05, 0.6], |k| { for i in 0..7 { let z = -0.9 + 0.3 * i as f32; k.tube([-0.5, 0.0, z], [0.5, 0.0, z], 0.05, 8, S::IRON); } });
    cradle::build(k, s);
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) { cradle::habit(rig, p, n); }
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Table::of(rig, j);
    let t0 = q.comes(&mut s, rig, j);
    if j.option == 0 {
        // her right arm comes over the table, and takes hold of the iron: elbow, wrist, fingers, thumb
        let iron = Spot::On(rig.bone("iron"), glam::Vec3::new(0.0, 0.11, 0.0));
        let l = Limb::On(0, 1);
        q.strap(&mut s, 1, t0, 0.3, false);
        s.sees(0, t0, Some(iron));
        s.pin(0, J::Chest, t0 + 0.2, 1.2, q.on([0.36, 0.86, 0.0]), 0.8, Ease::Soft);
        s.palm(0, 1, t0 + 0.2, 0.8, None);
        s.bends(l, FINGERS, t0 + 0.4, 0.5, Some(4.0), Ease::Soft);
        s.bends(l, WRIST, t0 + 0.4, 0.5, Some(0.0), Ease::Soft);
        s.pin(0, J::WristR, t0 + 0.4, 1.4, iron.off([0.085, 0.0, -0.034]), 1.0, Ease::Soft);
        let mut t = t0 + 2.2;
        for i in 0..6 { s.shuts(l, t, 0.30, 12.0 + 12.5 * (i + 1) as f32, 6.0 + 8.5 * (i + 1) as f32, Ease::Hit); t += beats(1.0); }
        s.bends(l, WRIST, t, 0.6, Some(12.0), Ease::Hit);
        // it comes off, and goes on holding what it holds
        let a = s.thing(Spot::limb(J::ShoulderR, [0.0; 3]), Quat::IDENTITY);
        s.bends(l, ELBOW, t + 1.0, 0.3, Some(18.0), Ease::Soft);
        s.deed(t + 2.0, Deed::Off(Part::ArmR, a));
        s.lay(a, t + 2.0, 0.02, Spot::limb(J::ShoulderR, [0.0; 3]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.lay(a, t + 2.4, 1.2, q.on([0.20, 1.35, -0.05]), Quat::from_rotation_y(1.57) * Quat::from_rotation_x(-1.2), Ease::Soft, [0.0, 0.1, 0.0]);
        s.end(t + 6.0);
    } else if j.option == 1 {
        let at = Spot::On(rig.bone("rollers"), glam::Vec3::new(0.0, 0.05, 0.0));
        let g = match j.kind { 1 | 2 => Gait::Fours, 3 => Gait::Rotors, 4 => Gait::Wheels, _ => Gait::Legs };
        s.goes(1, 0.0, 0.0, g, j.tall, at, Quat::from_rotation_y(0.9), Ease::Line);
        s.fight(1, 0.0, 0.1, 0.3);
        s.paces(1, t0, 1.5, 1.3);
        s.paces(1, t0 + 5.0, 1.0, 3.0);
        s.paces(1, t0 + 9.0, 1.5, 0.0);
        s.sits_down(1, t0 + 11.0, 0.7, 1.0, Ease::Drop);
        s.sits_down(1, t0 + 13.0, 1.2, 0.0, Ease::Soft);
        s.falls(1, t0 + 15.0, 0.6, 1.0, Ease::Drop);
        s.end(t0 + 17.0);
    } else {
        q.sees_who_it_is(&mut s, t0 - 1.0, 5.0);
        q.goes(&mut s, rig, t0 + beats(6.0));
    }
    s.done()
}
