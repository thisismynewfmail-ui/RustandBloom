//! A gallows with an open hand of seven fingers hanging from it at the end of a spine, and a collar, open. (-14; runs it: head)
//!
//! `out.0`: the rail; `out.1`: the chain of cups: the head.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "header",
    name: "the collar",
    sort: Sort::Station,
    room: [5.4, 5.0, 5.8],
    options: &[
        Choice { id: "clean", name: "Unscrewed", about: "Six bolts, five cords, a quarter turn to the left.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "ring", name: "Cut round", about: "The inner teeth go round once. A grade less.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "blade", name: "The blade", about: "Three clicks. The hand has it before it falls.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "draw", name: "Drawn", about: "Nothing is undone.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "rejoin", name: "Put back", about: "A head on a trunk: somebody has thought better of it.", takes: takes::TRUNK | takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 7.2],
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
        0 => (46.0, &[Owed::Head(0.68, 1)]),
        1 => (22.0, &[Owed::Head(0.60, 1)]),
        2 => (10.0, &[Owed::Head(0.45, 1)]),
        3 => (62.0, &[Owed::Head(0.82, 1)]),
        4 => (30.0, &[Owed::Do(0.80, Deed::Fit(0))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Dock, owed.0, owed.1)
}
