//! Two leather lungs, a row of twelve bulbs, and somebody under them by whose light one can read. (-14; runs it: staff)
//!
//! `out.0`: the rail.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "lamps",
    name: "the lamps",
    sort: Sort::Station,
    room: [5.6, 4.6, 5.8],
    options: &[
        Choice { id: "cell", name: "The charge", about: "One bulb a second. They burn on whoever hangs here, and on nothing else.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "slow", name: "Slowly", about: "To the last bulb, and somebody reads by it.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "hall", name: "For the hall", about: "Switched over to the lamps outside: it grows light there.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "fill", name: "Charge", about: "The other way about.", takes: takes::BODY | takes::TRUNK },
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
        0 => (24.0, &[Owed::Do(0.80, Deed::Drain(0.95))]),
        1 => (56.0, &[Owed::Do(0.40, Deed::Drain(0.50)), Owed::Do(0.90, Deed::Drain(1.00))]),
        2 => (26.0, &[Owed::Do(0.80, Deed::Drain(1.00)), Owed::Do(0.40, Deed::Serve(0))]),
        3 => (30.0, &[Owed::Do(0.80, Deed::Drain(-1.00))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Dock, owed.0, owed.1)
}
