//! A high chair of ribs, and over it a bud as big as a bell, closed, with a small warm lamp beside it. (-21; runs it: head)
//!
//! `out.0`: the ring of cups.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "quiet",
    name: "Nurse",
    sort: Sort::Station,
    room: [2.6, 2.8, 4.4],
    options: &[
        Choice { id: "sleep", name: "Good night", about: "She counts with them. It falls before nought, so that nobody need lie waiting for it.", takes: takes::HEAD },
        Choice { id: "key", name: "The key", about: "A quarter turn.", takes: takes::HEAD },
        Choice { id: "doze", name: "Half way", about: "Eyes shut, voice gone. Hears everything.", takes: takes::HEAD },
        Choice { id: "wake", name: "Wake", about: "\"It is Thursday.\"", takes: takes::HEAD },
        Choice { id: "tell", name: "How long it was", about: "Woken to be told, and put out again.", takes: takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [1.8, 24.0, 8.0, 5.5],
};
pub const LINES: &[Line] = &[];

fn build(k: &mut Bench, s: &Spec) {
    plain::build(k, s, MAKE.name, MAKE.room, Door::Robin);
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    plain::habit(rig, p, n, Door::Robin);
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let owed: (f32, &[Owed]) = match j.option {
        0 => (28.0, &[Owed::Do(0.30, Deed::Ask), Owed::Do(0.80, Deed::Quiet)]),
        1 => (5.0, &[Owed::Do(0.60, Deed::Quiet)]),
        2 => (14.0, &[Owed::Do(0.70, Deed::Serve(0))]),
        3 => (12.0, &[Owed::Do(0.60, Deed::Wake)]),
        4 => (18.0, &[Owed::Do(0.25, Deed::Wake), Owed::Do(0.50, Deed::Ask), Owed::Do(0.88, Deed::Quiet)]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Robin, owed.0, owed.1)
}
