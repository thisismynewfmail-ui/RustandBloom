//! A harp with nobody at it; its strings are needles, and paper runs out of it into a small fire. (-21; runs it: head)
//!
//! `out.0`: the ring of cups; `out.1`: a reel, for the Store.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "wipe",
    name: "the comb",
    sort: Sort::Station,
    room: [4.6, 4.0, 4.8],
    options: &[
        Choice { id: "days", name: "What it has seen here", about: "The last days. By rule.", takes: takes::HEAD },
        Choice { id: "name", name: "One person", about: "Cut out wherever they come.", takes: takes::HEAD },
        Choice { id: "trade", name: "All but the work", about: "", takes: takes::HEAD },
        Choice { id: "all", name: "Down to the name", about: "Backwards, from today. The last line is what they were called first.", takes: takes::HEAD },
        Choice { id: "show", name: "A showing", about: "Nothing is burnt. Tuesdays are weddings.", takes: takes::HEAD },
        Choice { id: "back", name: "Wound back", about: "A reel that somebody has kept.", takes: takes::HEAD },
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
        0 => (22.0, &[Owed::Do(0.80, Deed::Wipe(0.05))]),
        1 => (42.0, &[Owed::Do(0.10, Deed::Ask), Owed::Do(0.85, Deed::Wipe(0.15))]),
        2 => (52.0, &[Owed::Do(0.88, Deed::Wipe(0.70))]),
        3 => (74.0, &[Owed::Do(0.50, Deed::Wipe(0.50)), Owed::Do(0.93, Deed::Wipe(1.00))]),
        4 => (45.0, &[Owed::Do(0.20, Deed::Serve(0))]),
        5 => (30.0, &[Owed::Do(0.85, Deed::Wipe(-0.70))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Robin, owed.0, owed.1)
}
