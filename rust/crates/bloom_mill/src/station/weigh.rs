//! A balance as high as the hall, a pan at either end, and somebody standing on one of them. (street, Intake; runs it: head)
//!
//! `out.0`: down through the mouth in the back wall, to `receive`.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "weigh",
    name: "the scales",
    sort: Sort::Station,
    room: [5.6, 3.0, 4.9],
    options: &[
        Choice { id: "sell", name: "Give up", about: "Weighed, numbered, paid for; the paper signed.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::CUBE | takes::LOAD },
        Choice { id: "trade", name: "The old for the new", about: "The new one stands on the other pan. The difference is paid.", takes: takes::BODY },
        Choice { id: "leave", name: "Leave it here", about: "No papers, no money, no questions.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::CUBE | takes::LOAD },
        Choice { id: "keep", name: "Keep it for me", about: "A K on the docket: so much a day, for a fortnight.", takes: takes::BODY | takes::TRUNK | takes::HEAD },
        Choice { id: "back", name: "Have it back", about: "The slip is looked for, and a hanger is called up.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [2.0, 24.0, 8.0, 7.0],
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
        0 => (24.0, &[Owed::Do(0.50, Deed::Ask), Owed::Do(0.65, Deed::Stamp), Owed::Do(0.85, Deed::Serve(0))]),
        1 => (38.0, &[Owed::Do(0.40, Deed::Ask), Owed::Do(0.70, Deed::Stamp), Owed::Do(0.85, Deed::Serve(0))]),
        2 => (12.0, &[Owed::Do(0.60, Deed::Stamp)]),
        3 => (18.0, &[Owed::Do(0.60, Deed::Stamp), Owed::Do(0.80, Deed::Serve(1))]),
        4 => (26.0, &[Owed::Do(0.80, Deed::Serve(2))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Own, owed.0, owed.1)
}
