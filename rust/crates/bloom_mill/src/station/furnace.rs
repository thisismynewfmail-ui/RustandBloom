//! A squat black vessel with ribs, two windpipes bent into its sides, a glowing slit in front; high up in its brow a small lit window. (-47, the foundry; runs it: head)
//!
//! `out.0`: the spout: steel for the ladle.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "furnace",
    name: "the belly",
    sort: Sort::Station,
    room: [9.0, 8.5, 13.0],
    options: &[
        Choice { id: "door", name: "By the door", about: "Out comes the peel. The name is read from the slip.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::CUBE },
        Choice { id: "bell", name: "By the bell", about: "A load slides off the bell, and a flame stands up five metres.", takes: takes::LIMB | takes::CUBE | takes::LOAD },
        Choice { id: "turn", name: "Not today", about: "To the sill, and back.", takes: takes::BODY },
        Choice { id: "tap", name: "Tap", about: "The plug is burnt out with a lance. Everybody turns their back.", takes: takes::NOTHING },
        Choice { id: "bank", name: "Bank it", about: "The door open by a hand. People warm themselves.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 16.2],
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
        0 => (42.0, &[Owed::Do(0.25, Deed::Ask), Owed::Do(0.60, Deed::Melt(0.30)), Owed::Do(0.88, Deed::Melt(1.00))]),
        1 => (24.0, &[Owed::Do(0.60, Deed::Melt(1.00))]),
        2 => (34.0, &[Owed::Do(0.30, Deed::Ask), Owed::Do(0.80, Deed::Serve(0))]),
        3 => (60.0, &[Owed::Do(0.35, Deed::Serve(1))]),
        4 => (30.0, &[Owed::Do(0.50, Deed::Serve(2))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Own, owed.0, owed.1)
}
