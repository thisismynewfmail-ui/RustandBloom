//! Coats in a row in the dark, buttoned up over nobody, moving on one place at a time; and four thin arms like a crab over somebody who holds their hands out. (-7; runs it: staff)
//!
//! `out.0`: the rail; `out.1`: the basket on the wire, up to the Store.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "strip",
    name: "lost property",
    sort: Sort::Station,
    room: [6.8, 5.0, 5.6],
    options: &[
        Choice { id: "list", name: "By the list", about: "Hat, bag, papers, coat, apron. Each thing is held up, named and weighed.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "sack", name: "All in one", about: "Shears up the back seams, and into the sack.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "search", name: "Search", about: "Hands opened finger by finger, hems felt, seams tapped.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "keep", name: "One thing", about: "They may keep one thing, and have to say which.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "return", name: "Give back", about: "The sheet is shown, and the sack comes down.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 8.5],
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
        0 => (48.0, &[Owed::Do(0.35, Deed::Strip(0.40)), Owed::Do(0.60, Deed::Ask), Owed::Do(0.70, Deed::Strip(0.80)), Owed::Do(0.85, Deed::Strip(1.00))]),
        1 => (16.0, &[Owed::Do(0.60, Deed::Strip(1.00))]),
        2 => (32.0, &[Owed::Do(0.40, Deed::Strip(0.60)), Owed::Do(0.85, Deed::Strip(1.00))]),
        3 => (44.0, &[Owed::Do(0.40, Deed::Strip(0.70)), Owed::Do(0.50, Deed::Ask), Owed::Do(0.85, Deed::Strip(0.90))]),
        4 => (16.0, &[Owed::Do(0.70, Deed::Strip(-1.00))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Dock, owed.0, owed.1)
}
