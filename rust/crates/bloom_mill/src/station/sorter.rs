//! Somebody hangs spread in a ring of vertebrae five metres across that turns round them like the hand of a clock, and six figures fall for them. (-7; runs it: head)
//!
//! `out.0`: the rail.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "sorter",
    name: "Auntie",
    sort: Sort::Station,
    room: [6.9, 5.5, 5.8],
    options: &[
        Choice { id: "full", name: "By every part", about: "Limb by limb, bent, tapped, listened to. Six figures and a letter.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "glance", name: "At a glance", about: "One turn of the ring. Wrong once in eight.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "wanted", name: "For an order", about: "Limb by limb against one that somebody has asked for.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "plead", name: "Tell Auntie why", about: "Twenty seconds. The lamp moves as they speak.", takes: takes::BODY },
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
        0 => (60.0, &[Owed::Do(0.88, Deed::Serve(0)), Owed::Do(0.93, Deed::Stamp)]),
        1 => (12.0, &[Owed::Do(0.75, Deed::Serve(0)), Owed::Do(0.85, Deed::Stamp)]),
        2 => (30.0, &[Owed::Do(0.85, Deed::Serve(1)), Owed::Do(0.90, Deed::Stamp)]),
        3 => (44.0, &[Owed::Do(0.12, Deed::Ask), Owed::Do(0.90, Deed::Serve(2))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Dock, owed.0, owed.1)
}
