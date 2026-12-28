//! A black bucket with fire at its lip, high up and coming nearer, and all the shadows walking. (-47, a crane over the length of the foundry; runs it: staff)
//!
//! `out.0`: `cast`; `out.1`: `book`; `out.2`: the pit.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "ladle",
    name: "the bearer",
    sort: Sort::Station,
    room: [9.0, 4.0, 9.0],
    options: &[
        Choice { id: "pour", name: "Pour", about: "Up, across, and twelve times over the wheel.", takes: takes::LOAD },
        Choice { id: "likeness", name: "For the book", about: "A thread as thick as a finger.", takes: takes::LOAD },
        Choice { id: "dump", name: "Dump", about: "What is left, down into the pit under the netting. It lights the roof.", takes: takes::LOAD },
        Choice { id: "over", name: "Past the end of the Line", about: "Slowly, and tipped by two degrees.", takes: takes::LOAD },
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
        0 => (60.0, &[Owed::Do(0.85, Deed::Serve(0))]),
        1 => (44.0, &[Owed::Do(0.85, Deed::Serve(1))]),
        2 => (30.0, &[Owed::Do(0.70, Deed::Serve(2))]),
        3 => (36.0, &[Owed::Do(0.60, Deed::Serve(3))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Own, owed.0, owed.1)
}
