//! An iron book higher than a man, open, and in each of its pages the glowing hollow of somebody. (-40, the breaking deck; runs it: staff)
//!
//! `out.0`: the rail; `out.1`: the figure, to the Store.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "book",
    name: "the book",
    sort: Sort::Station,
    room: [6.9, 5.4, 5.8],
    options: &[
        Choice { id: "likeness", name: "A likeness", about: "Stood between the pages. \"Eyes shut, please.\"", takes: takes::BODY },
        Choice { id: "bust", name: "A bust", about: "The same, from the ribs up.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "iron", name: "Railings", about: "Hooks, ribs, railings: the patterns cost nothing.", takes: takes::LOAD },
        Choice { id: "zincs", name: "Dockets", about: "Plates with nothing on them yet.", takes: takes::LOAD },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 8.6],
};
pub const LINES: &[Line] = &[];

fn build(k: &mut Bench, s: &Spec) {
    plain::build(k, s, MAKE.name, MAKE.room, Door::Dock);
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    plain::habit(rig, p, n, Door::Dock);
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let owed: (f32, &[Owed]) = match j.option {
        0 => (80.0, &[Owed::Do(0.10, Deed::Ask), Owed::Do(0.30, Deed::Serve(0)), Owed::Do(0.90, Deed::Serve(1))]),
        1 => (56.0, &[Owed::Do(0.10, Deed::Ask), Owed::Do(0.30, Deed::Serve(0)), Owed::Do(0.90, Deed::Serve(2))]),
        2 => (36.0, &[Owed::Do(0.85, Deed::Serve(3))]),
        3 => (26.0, &[Owed::Do(0.85, Deed::Serve(4))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Dock, owed.0, owed.1)
}
