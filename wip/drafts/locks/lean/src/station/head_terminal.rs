//! A stick, in place of somebody else's station.
#![allow(dead_code, unused)]
use super::*;
pub const MAKE: Make = Make {
    id: "terminal",
    name: "attended terminal",
    sort: Sort::Head,
    room: [1.3125, 0.875, 1.9375],
    options: &[],
    build: stick,
    habit: rests,
    score: nothing,
    view: [1.12, 24.0, 10.0, 3.1],
};
pub const LINES: &[Line] = &[];
fn stick(k: &mut Bench, _: &Spec) { k.stand([0.0; 3], [0.3, 1.0, 0.3], crate::stuff::IRON); }
fn rests(_: &Rig, _: &Spec, _: &mut Pose, _: &Now) {}
fn nothing(rig: &Rig, _: &Spec, j: &Job) -> Score { let mut s = Score::new(rig, j.seed); s.end(3.0); s.done() }
