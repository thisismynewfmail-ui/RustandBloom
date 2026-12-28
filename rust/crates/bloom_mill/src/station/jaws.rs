//! A skull from the side, six metres high, with a flywheel for an eye, chewing. (-40, the breaking deck; runs it: nobody)
//!
//! `out.0`: the rail: the empty frame; `out.1`: the belt below: lumps for the furnace; `out.2`: the chain of cups: a head that was wanted.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "jaws",
    name: "grandfather",
    sort: Sort::Station,
    room: [6.0, 5.2, 5.8],
    options: &[
        Choice { id: "chew", name: "Feet first", about: "A stroke a beat, nine centimetres deeper each.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "first", name: "Head first", about: "Three strokes. It has to be asked for.", takes: takes::BODY | takes::TRUNK | takes::HEAD },
        Choice { id: "crack", name: "Crack", about: "Three strokes on chest or hip and no more: whoever is too large is opened here, to be picked by hand.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "gum", name: "Shims in", about: "It closes until it touches and no further, every beat, until somebody takes the shims out.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "feed", name: "Feed", about: "By the shovel.", takes: takes::LIMB | takes::CUBE | takes::LOAD },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 7.5],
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
        0 => (28.0, &[Owed::Do(0.40, Deed::Crush(0.30)), Owed::Do(0.60, Deed::Crush(0.60)), Owed::Do(0.90, Deed::Crush(1.00))]),
        1 => (12.0, &[Owed::Do(0.80, Deed::Crush(1.00))]),
        2 => (18.0, &[Owed::Do(0.60, Deed::Crush(0.30)), Owed::Do(0.80, Deed::Serve(0))]),
        3 => (44.0, &[Owed::Do(0.90, Deed::Serve(1))]),
        4 => (24.0, &[Owed::Do(0.85, Deed::Crush(1.00))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Dock, owed.0, owed.1)
}
