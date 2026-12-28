//! A laundry mangle for a giant: two rolls, a hand wheel, and a table on either side. (-40, the breaking deck; runs it: staff)
//!
//! `out.0`: the rail: the empty frame; `out.1`: the rack: a plate.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "mangle",
    name: "the mangle",
    sort: Sort::Station,
    room: [6.4, 5.0, 5.0],
    options: &[
        Choice { id: "once", name: "Once", about: "Stiff, but it bends.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "thrice", name: "Three times", about: "Between them she turns the wheel, and looks.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "sheet", name: "A sheet", about: "A glowing bar in, a plate out.", takes: takes::LOAD },
        Choice { id: "limbs", name: "What is loose", about: "Side by side, for a screen or a gate.", takes: takes::LIMB },
    ],
    build,
    habit,
    score,
    view: [2.0, 24.0, 8.0, 8.0],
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
        0 => (28.0, &[Owed::Do(0.80, Deed::Crush(0.40))]),
        1 => (54.0, &[Owed::Do(0.45, Deed::Crush(0.40)), Owed::Do(0.65, Deed::Crush(0.70)), Owed::Do(0.85, Deed::Crush(1.00))]),
        2 => (18.0, &[Owed::Do(0.85, Deed::Serve(0))]),
        3 => (24.0, &[Owed::Do(0.85, Deed::Crush(1.00))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Dock, owed.0, owed.1)
}
