//! Two shafts of hooks turning towards one another under a tray, and in front of them two heads side by side: the same face twice. (-40, the breaking deck; runs it: heads 2)
//!
//! `out.0`: the rail: the empty frame; `out.1`: the belt below: strips; `out.2`: the chain of cups: a head that was wanted.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "shredder",
    name: "the twins",
    sort: Sort::Station,
    room: [5.4, 5.2, 5.8],
    options: &[
        Choice { id: "feet", name: "Feet first", about: "Eight centimetres a second. Stopped, and gone on with.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "head", name: "Head first", about: "The condition of one of the two for doing it at all.", takes: takes::BODY | takes::TRUNK | takes::HEAD },
        Choice { id: "knees", name: "To the knees", about: "And out again, and back on the Line.", takes: takes::BODY },
        Choice { id: "spare", name: "To the collar", about: "And there a claw takes the head.", takes: takes::BODY },
        Choice { id: "load", name: "Load", about: "What the belt brings.", takes: takes::LIMB | takes::CUBE | takes::LOAD },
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
        0 => (34.0, &[Owed::Do(0.35, Deed::Shred(0.25)), Owed::Do(0.60, Deed::Shred(0.60)), Owed::Do(0.90, Deed::Shred(1.00))]),
        1 => (14.0, &[Owed::Do(0.75, Deed::Shred(1.00))]),
        2 => (26.0, &[Owed::Do(0.50, Deed::Shred(0.25)), Owed::Do(0.80, Deed::Serve(0))]),
        3 => (36.0, &[Owed::Do(0.60, Deed::Shred(0.60)), Owed::Head(0.85, 2)]),
        4 => (14.0, &[Owed::Do(0.85, Deed::Shred(1.00))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Dock, owed.0, owed.1)
}
