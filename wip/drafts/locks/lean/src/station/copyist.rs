//! A stick, in place of somebody else's station.
#![allow(dead_code, unused)]
use super::*;
pub const MAKE: Make = Make {
    id: "copyist",
    name: "the copyist",
    sort: Sort::Station,
    room: [5.8, 4.4, 4.9],
    options: &[],
    build: stick,
    habit: rests,
    score: nothing,
    view: [1.72, 0.0, 7.0, 6.0],
};
pub const LINES: &[Line] = &[];
fn stick(k: &mut Bench, _: &Spec) { k.stand([0.0; 3], [0.3, 1.0, 0.3], crate::stuff::IRON); }
fn rests(_: &Rig, _: &Spec, _: &mut Pose, _: &Now) {}
fn nothing(rig: &Rig, _: &Spec, j: &Job) -> Score { let mut s = Score::new(rig, j.seed); s.end(3.0); s.done() }
pub const COATS: usize = 0;
pub fn eye_seat(_: u8, _: Vec3, _: f32) -> Vec3 { Vec3::ZERO }
pub fn root(_: usize, _: Vec3) -> Vec3 { Vec3::ZERO }
