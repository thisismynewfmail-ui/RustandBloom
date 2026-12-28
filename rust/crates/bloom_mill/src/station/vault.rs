//! A wall of faces from floor to ceiling, most of them with their eyes alight, and a mast with a lamp that goes along them. (-21; runs it: head)
//!
//! `out.0`: the ring of cups; `out.1`: the hatch: to the Store.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "vault",
    name: "the ossuary",
    sort: Sort::Station,
    room: [6.8, 5.0, 5.8],
    options: &[
        Choice { id: "put", name: "Put away", about: "By price. A quarter turn, a click, a label.", takes: takes::HEAD },
        Choice { id: "fetch", name: "Fetch", about: "By number, by name, or by face.", takes: takes::NOTHING },
        Choice { id: "call", name: "Call the row", about: "Each says its number.", takes: takes::NOTHING },
        Choice { id: "part", name: "Put them apart", about: "Two who have begun to talk go to opposite ends.", takes: takes::NOTHING },
        Choice { id: "wall", name: "Face to the wall", about: "", takes: takes::NOTHING },
        Choice { id: "dark", name: "Put out a row", about: "", takes: takes::NOTHING },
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
    let owed: (f32, &[Owed]) = match j.option {
        0 => (20.0, &[Owed::Do(0.90, Deed::Keep)]),
        1 => (20.0, &[Owed::Do(0.85, Deed::Serve(0))]),
        2 => (40.0, &[Owed::Do(0.90, Deed::Serve(1))]),
        3 => (34.0, &[Owed::Do(0.85, Deed::Serve(2))]),
        4 => (16.0, &[Owed::Do(0.80, Deed::Serve(3))]),
        5 => (20.0, &[Owed::Do(0.85, Deed::Serve(4))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Own, owed.0, owed.1)
}
