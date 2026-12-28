//! A gardener's bench under a hanging lamp, and on it, among empty pots, somebody up to the chin. (-28; runs it: staff)
//!
//! `out.0`: the ring of cups; `out.1`: the finished thing, to the Store.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "graft",
    name: "the potting shed",
    sort: Sort::Station,
    room: [5.8, 4.8, 5.0],
    options: &[
        Choice { id: "pot", name: "Pot", about: "Into what has been ordered. With every root the thing jerks.", takes: takes::HEAD },
        Choice { id: "works", name: "For the house", about: "Into one of our own. The first turn is made on somebody.", takes: takes::HEAD },
        Choice { id: "two", name: "Two pots", about: "Two machines on the same roots: when the one is asked, the other answers.", takes: takes::HEAD },
        Choice { id: "out", name: "Take out", about: "Pitch chipped off, roots pulled. One stays behind.", takes: takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [2.0, 24.0, 8.0, 7.2],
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
        0 => (50.0, &[Owed::Do(0.60, Deed::Ask), Owed::Do(0.88, Deed::Fit(0))]),
        1 => (58.0, &[Owed::Do(0.88, Deed::Fit(1))]),
        2 => (54.0, &[Owed::Do(0.88, Deed::Fit(2))]),
        3 => (60.0, &[Owed::Do(0.85, Deed::Serve(0))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Robin, owed.0, owed.1)
}
