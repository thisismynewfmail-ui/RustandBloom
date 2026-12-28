//! A loom, and in place of cloth somebody, with sixteen bright threads going from them to eight turning reels. (-14; runs it: staff)
//!
//! `out.0`: the rail.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "unwind",
    name: "the bobbins",
    sort: Sort::Station,
    room: [6.6, 4.8, 5.8],
    options: &[
        Choice { id: "hands", name: "The hands", about: "Thread by thread. As each runs out a finger closes.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "all", name: "All of it", about: "Hands, elbows, shoulders, hips.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "still", name: "Only what moves", about: "They feel all of it and lift nothing.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "numb", name: "Only what feels", about: "It does not hurt any more. It is not on the list.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "rewind", name: "Wound back", about: "For our own, and for yours.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 8.2],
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
        0 => (28.0, &[Owed::Do(0.80, Deed::Unwind(0.30))]),
        1 => (54.0, &[Owed::Do(0.35, Deed::Unwind(0.40)), Owed::Do(0.90, Deed::Unwind(1.00))]),
        2 => (34.0, &[Owed::Do(0.85, Deed::Unwind(0.50))]),
        3 => (30.0, &[Owed::Do(0.85, Deed::Unwind(0.30))]),
        4 => (40.0, &[Owed::Do(0.85, Deed::Unwind(-1.00))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Dock, owed.0, owed.1)
}
