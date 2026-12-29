//! A stick, in place of somebody else's station.
use super::*;
pub const MAKE: Make = Make {
    id: "undoer",
    name: "the careful bay",
    sort: Sort::Station,
    room: [6.6, 4.6, 5.4],
    options: &[],
    build: stick,
    habit: rests,
    score: nothing,
    view: [1.75, 24.0, 7.0, 6.6],
};
pub const LINES: &[Line] = &[];
fn stick(k: &mut Bench, _: &Spec) { k.stand([0.0; 3], [0.3, 1.0, 0.3], crate::stuff::IRON); }
fn rests(_: &Rig, _: &Spec, _: &mut Pose, _: &Now) {}
fn nothing(rig: &Rig, _: &Spec, j: &Job) -> Score { let mut s = Score::new(rig, j.seed); s.end(3.0); s.done() }
