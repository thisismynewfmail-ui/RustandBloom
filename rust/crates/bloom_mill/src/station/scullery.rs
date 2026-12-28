//! A washing line of arms and legs that climbs out of a steaming copper, up the shaft and out of sight. (-28; runs it: nobody)
//!
//! `out.0`: the washing line, up to the Store; `out.1`: the pegs next door.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "scullery",
    name: "the scullery",
    sort: Sort::Station,
    room: [6.8, 5.0, 5.8],
    options: &[
        Choice { id: "wash", name: "Wash", about: "Pegged by the wrist, under for eight, brushes, up.", takes: takes::LIMB | takes::TRUNK },
        Choice { id: "boil", name: "Boil", about: "Old soil.", takes: takes::LIMB | takes::TRUNK },
        Choice { id: "gloss", name: "For the window", about: "A grade better to look at.", takes: takes::LIMB | takes::TRUNK },
        Choice { id: "paint", name: "Another colour", about: "The old off, one colour on.", takes: takes::LIMB | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 8.5],
};
pub const LINES: &[Line] = &[];

fn build(k: &mut Bench, s: &Spec) {
    plain::build(k, s, MAKE.name, MAKE.room, Door::Own);
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    plain::habit(rig, p, n, Door::Own);
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let out = Deed::Pass(j.kind);
    let owed: (f32, Vec<Owed>) = match j.option {
        0 => (28.0, vec![Owed::Do(0.85, Deed::Clean), Owed::Do(1.00, out)]),
        1 => (40.0, vec![Owed::Do(0.85, Deed::Clean), Owed::Do(1.00, out)]),
        2 => (32.0, vec![Owed::Do(0.85, Deed::Better), Owed::Do(1.00, out)]),
        3 => (34.0, vec![Owed::Do(0.85, Deed::Clean), Owed::Do(1.00, out)]),
        _ => (10.0, vec![]),
    };
    plain::score(rig, j, Door::Own, owed.0, &owed.1)
}
