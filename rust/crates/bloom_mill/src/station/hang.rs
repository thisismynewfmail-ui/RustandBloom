//! A wheel as high as the room with empty frames on it like coats of ribs, turning a little, stopping. (-7; runs it: staff)
//!
//! `out.0`: the rail.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "hang",
    name: "the cloakroom",
    sort: Sort::Station,
    room: [6.8, 5.2, 5.8],
    options: &[
        Choice { id: "upright", name: "Upright", about: "Under the arms, wrists up. One hangs as one stood.", takes: takes::BODY },
        Choice { id: "narrow", name: "Narrow", about: "Arms down, strapped to the thighs: three to a metre.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "basket", name: "In a basket", about: "For whoever has nothing left to hang by.", takes: takes::TRUNK | takes::BODY },
        Choice { id: "down", name: "Let down", about: "Out of the frame, and on their feet.", takes: takes::BODY | takes::TRUNK },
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
        0 => (24.0, &[]),
        1 => (14.0, &[]),
        2 => (14.0, &[]),
        3 => (16.0, &[Owed::Do(0.80, Deed::Serve(0))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Own, owed.0, owed.1)
}
