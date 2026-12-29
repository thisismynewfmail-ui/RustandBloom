//! A stick, in place of somebody else's station.
#![allow(dead_code, unused)]
use super::*;
pub const MAKE: Make = Make {
    id: "vault",
    name: "the ossuary",
    sort: Sort::Station,
    room: [6.8, 5.0, 5.8],
    options: &[],
    build: stick,
    habit: rests,
    score: nothing,
    view: [2.3, -22.0, 5.0, 7.8],
};
pub const LINES: &[Line] = &[];
fn stick(k: &mut Bench, _: &Spec) { k.stand([0.0; 3], [0.3, 1.0, 0.3], crate::stuff::IRON); }
fn rests(_: &Rig, _: &Spec, _: &mut Pose, _: &Now) {}
fn nothing(rig: &Rig, _: &Spec, j: &Job) -> Score { let mut s = Score::new(rig, j.seed); s.end(3.0); s.done() }
pub fn place(_: &Spec, _: u16) -> glam::Affine3A { glam::Affine3A::IDENTITY }
pub fn racks(_: &Spec) -> Vec<Vec3> { vec![] }
pub const BY_THE_RING: u8 = 255;
