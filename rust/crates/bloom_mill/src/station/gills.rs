//! Five black arches one behind the other, hung with wet straps; steam between them, and shapes that come out cleaner than they went in. (-7; runs it: nobody)
//!
//! `out.0`: the rail.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "gills",
    name: "the gills",
    sort: Sort::Station,
    room: [6.9, 3.4, 5.8],
    options: &[
        Choice { id: "rinse", name: "Rinse", about: "Soil off.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "lye", name: "Lye", about: "Tar and paint come off. The number does not.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "polish", name: "Polish", about: "For whoever is sold whole: brushes, wax, hot air.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 8.6],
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
        0 => (16.0, &[Owed::Do(0.85, Deed::Clean)]),
        1 => (28.0, &[Owed::Do(0.85, Deed::Clean)]),
        2 => (44.0, &[Owed::Do(0.85, Deed::Better)]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Own, owed.0, owed.1)
}
