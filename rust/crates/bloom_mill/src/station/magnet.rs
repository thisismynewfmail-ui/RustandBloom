//! A black disc comes swinging out of the haze, and what lies on the floor stands up. (-47, over the whole foundry; runs it: head)
//!
//! `out.0`: the furnace's bell; `out.1`: the hopper.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "magnet",
    name: "the moon",
    sort: Sort::Station,
    room: [9.0, 4.0, 9.0],
    options: &[
        Choice { id: "grab", name: "Grab", about: "Heap to bell.", takes: takes::LIMB | takes::CUBE | takes::LOAD },
        Choice { id: "one", name: "One of them", about: "By the back, out of a heap.", takes: takes::BODY | takes::TRUNK | takes::CUBE },
        Choice { id: "sweep", name: "Sweep", about: "Low over the floor: nails and fingers.", takes: takes::NOTHING },
        Choice { id: "shake", name: "Shake", about: "Current on and off, ten times.", takes: takes::LIMB | takes::LOAD },
        Choice { id: "keep", name: "Keep", about: "Left up there for the shift.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 11.2],
};
pub const LINES: &[Line] = &[];

fn build(k: &mut Bench, s: &Spec) {
    plain::build(k, s, MAKE.name, MAKE.room, Door::Own);
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    plain::habit(rig, p, n, Door::Own);
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let owed: (f32, &[Owed]) = match j.option {
        0 => (24.0, &[Owed::Do(0.80, Deed::Serve(0))]),
        1 => (28.0, &[Owed::Do(0.80, Deed::Serve(1))]),
        2 => (30.0, &[Owed::Do(0.80, Deed::Serve(2))]),
        3 => (14.0, &[Owed::Do(0.80, Deed::Serve(3))]),
        4 => (60.0, &[Owed::Do(0.90, Deed::Serve(4))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Own, owed.0, owed.1)
}
