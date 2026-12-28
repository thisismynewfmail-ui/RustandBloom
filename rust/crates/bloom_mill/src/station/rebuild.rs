//! A puppet theatre without its curtain: a trunk in a cradle, four limbs on wires over it, no two of them related. (-28; runs it: staff)
//!
//! `out.0`: the ring of cups; `out.1`: out on their own feet.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "rebuild",
    name: "new hands",
    sort: Sort::Station,
    room: [6.8, 5.4, 5.8],
    options: &[
        Choice { id: "own", name: "All that was theirs", about: "By the numbers in the ledger. A peg is left empty for what has been sold.", takes: takes::HEAD },
        Choice { id: "odd", name: "Whatever there is", about: "For our own staff. One leg longer: a heel is put under.", takes: takes::HEAD },
        Choice { id: "limb", name: "One limb", about: "An owner has brought theirs, for a new hand.", takes: takes::BODY },
        Choice { id: "offer", name: "An offer", about: "\"You are strong. Do you want to work, or do you want to go on?\"", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 8.5],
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
        0 => (80.0, &[Owed::Do(0.20, Deed::Fit(0)), Owed::Do(0.35, Deed::Fit(1)), Owed::Do(0.50, Deed::Fit(2)), Owed::Do(0.65, Deed::Fit(3)), Owed::Do(0.75, Deed::Wake), Owed::Do(0.92, Deed::Serve(0))]),
        1 => (66.0, &[Owed::Do(0.20, Deed::Fit(0)), Owed::Do(0.35, Deed::Fit(1)), Owed::Do(0.50, Deed::Fit(2)), Owed::Do(0.62, Deed::Fit(3)), Owed::Do(0.72, Deed::Wake), Owed::Do(0.92, Deed::Serve(1))]),
        2 => (28.0, &[Owed::Do(0.70, Deed::Fit(0))]),
        3 => (28.0, &[Owed::Do(0.35, Deed::Ask), Owed::Do(0.85, Deed::Serve(2))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Robin, owed.0, owed.1)
}
