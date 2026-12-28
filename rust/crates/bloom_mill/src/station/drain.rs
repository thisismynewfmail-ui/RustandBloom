//! A heart as big as a cart, beating, and somebody small hung beside it on a hose. (-14; runs it: head)
//!
//! `out.0`: the rail.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "drain",
    name: "the heart",
    sort: Sort::Station,
    room: [6.9, 5.5, 5.8],
    options: &[
        Choice { id: "oil", name: "Oil", about: "Out at the heel. Nine tenths of it.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "low", name: "Low", about: "Awake, and too weak to lift a hand. For the peace of the Line.", takes: takes::BODY },
        Choice { id: "dry", name: "To the last", about: "Both veins, and the cold one. Wrung out at the end.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "give", name: "From one to the other", about: "The second one on the other hook gets it, warm.", takes: takes::BODY },
        Choice { id: "fill", name: "Fill up", about: "For our own. Or for yours, at a price.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 8.6],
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
        0 => (46.0, &[Owed::Do(0.35, Deed::Bleed(0.30)), Owed::Do(0.60, Deed::Bleed(0.60)), Owed::Do(0.85, Deed::Bleed(0.90))]),
        1 => (24.0, &[Owed::Do(0.80, Deed::Drain(0.90))]),
        2 => (78.0, &[Owed::Do(0.40, Deed::Bleed(0.50)), Owed::Do(0.75, Deed::Drain(1.00)), Owed::Do(0.90, Deed::Bleed(1.00))]),
        3 => (56.0, &[Owed::Do(0.70, Deed::Bleed(0.50)), Owed::Do(0.85, Deed::Serve(0))]),
        4 => (30.0, &[Owed::Do(0.80, Deed::Bleed(-1.00))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Dock, owed.0, owed.1)
}
