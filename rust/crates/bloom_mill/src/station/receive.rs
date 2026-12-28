//! A whale's mouth without the whale: arches of bone, each smaller than the last, a tongue over the sill, and red light behind. (-7; runs it: head)
//!
//! `out.0`: the belt to `hang`; `out.1`: up again to the Intake.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "receive",
    name: "the tongue",
    sort: Sort::Station,
    room: [6.4, 5.4, 5.4],
    options: &[
        Choice { id: "lay", name: "Lay down", about: "They lie down on it. It does the rest.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "walk", name: "Walk in", about: "On their own feet, as long as they go.", takes: takes::BODY },
        Choice { id: "floor", name: "By the floor", about: "For whoever is too heavy to be asked: a chain round the ankles.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "back", name: "Back", about: "The number is crossed out. The only refund in the house.", takes: takes::BODY | takes::TRUNK },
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
        0 => (26.0, &[Owed::Do(0.20, Deed::Ask), Owed::Do(0.50, Deed::Stamp)]),
        1 => (12.0, &[Owed::Do(0.60, Deed::Stamp)]),
        2 => (34.0, &[Owed::Do(0.60, Deed::Stamp)]),
        3 => (16.0, &[Owed::Do(0.70, Deed::Serve(0))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Own, owed.0, owed.1)
}
