//! A wheel lying on the floor, glowing at noon, red at three, black at six. (-47, the foundry; runs it: nobody)
//!
//! `out.0`: the hoist: ingots for the Store; `out.1`: the forge.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "cast",
    name: "the clock",
    sort: Sort::Station,
    room: [7.6, 7.6, 3.4],
    options: &[
        Choice { id: "pigs", name: "Ingots", about: "Stamped with the numbers of all who are in it.", takes: takes::LOAD },
        Choice { id: "hooks", name: "Hooks", about: "For the Line.", takes: takes::LOAD },
        Choice { id: "blanks", name: "Blanks", about: "A face without a face: for heads that will be made.", takes: takes::LOAD },
        Choice { id: "weights", name: "Weights", about: "For clocks and nets, by the dozen.", takes: takes::LOAD },
    ],
    build,
    habit,
    score,
    view: [1.4, 24.0, 8.0, 9.5],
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
        0 => (40.0, &[Owed::Do(0.85, Deed::Serve(0))]),
        1 => (40.0, &[Owed::Do(0.85, Deed::Serve(1))]),
        2 => (44.0, &[Owed::Do(0.85, Deed::Serve(2))]),
        3 => (40.0, &[Owed::Do(0.85, Deed::Serve(3))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Own, owed.0, owed.1)
}
