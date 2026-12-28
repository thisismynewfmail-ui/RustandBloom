//! A moth of glass, two wings wide open; behind it an eye as large as a head. (-21; runs it: head)
//!
//! `out.0`: the ring of cups.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "exam",
    name: "the oculist",
    sort: Sort::Station,
    room: [4.4, 4.0, 4.8],
    options: &[
        Choice { id: "sight", name: "Sight", about: "\"Better, or worse?\"", takes: takes::HEAD },
        Choice { id: "voice", name: "Voice", about: "Louder. Softer. The pen draws it, and it is kept for bells and doors.", takes: takes::HEAD },
        Choice { id: "past", name: "What do you remember best?", about: "It waits. It wants to know. The sheet goes ahead to the comb.", takes: takes::HEAD },
        Choice { id: "price", name: "What it is worth", about: "A lid, a tooth, a label, a figure.", takes: takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [1.9, 24.0, 8.0, 6.0],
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
        0 => (20.0, &[Owed::Do(0.50, Deed::Ask), Owed::Do(0.88, Deed::Serve(0))]),
        1 => (24.0, &[Owed::Do(0.30, Deed::Ask), Owed::Do(0.90, Deed::Serve(1))]),
        2 => (44.0, &[Owed::Do(0.10, Deed::Ask), Owed::Do(0.60, Deed::Ask), Owed::Do(0.92, Deed::Serve(2))]),
        3 => (12.0, &[Owed::Do(0.75, Deed::Stamp), Owed::Do(0.85, Deed::Serve(3))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Robin, owed.0, owed.1)
}
