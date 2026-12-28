//! A lit wall of number wheels, and a head on a long neck that goes along it. (-7, records; runs it: head)
//!
//! nobody leaves by it.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "tally",
    name: "the counting-house",
    sort: Sort::Station,
    room: [6.4, 3.4, 5.6],
    options: &[
        Choice { id: "find", name: "Find somebody", about: "A name or a lot: where, in what state, what next, and what it costs.", takes: takes::NOTHING },
        Choice { id: "close", name: "Close the books", about: "Kilos in against kilos out. What is missing is made up.", takes: takes::NOTHING },
        Choice { id: "quota", name: "What is due", about: "More to the shift, or less.", takes: takes::NOTHING },
        Choice { id: "appeal", name: "Form 9", about: "An objection, in triplicate. They are heard by wire from where they hang.", takes: takes::NOTHING },
        Choice { id: "hooter", name: "The hooter", about: "The shift is over, or it begins.", takes: takes::NOTHING },
        Choice { id: "stop", name: "Stop a floor", about: "One floor stands still.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 8.0],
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
        0 => (12.0, &[Owed::Do(0.80, Deed::Serve(0))]),
        1 => (20.0, &[Owed::Do(0.90, Deed::Serve(1))]),
        2 => (8.0, &[Owed::Do(0.70, Deed::Serve(2))]),
        3 => (45.0, &[Owed::Do(0.20, Deed::Ask), Owed::Do(0.90, Deed::Serve(3))]),
        4 => (10.0, &[Owed::Do(0.20, Deed::Serve(4))]),
        5 => (3.0, &[Owed::Do(0.50, Deed::Serve(5))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Own, owed.0, owed.1)
}
