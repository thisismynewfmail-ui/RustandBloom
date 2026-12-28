//! Two crooked legs nine metres high, a black block hanging between them, and under it a bar that is the only red thing for a long way. (-47, the foundry; runs it: head)
//!
//! `out.0`: frames and hooks for the Line; `out.1`: plates and blades for the Store; `out.2`: `stacker`.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "forge",
    name: "old Tom",
    sort: Sort::Station,
    room: [8.0, 6.0, 10.5],
    options: &[
        Choice { id: "hook", name: "Hooks", about: "Blows on the beat; the numbers go on the inside of the bend.", takes: takes::LOAD },
        Choice { id: "hoop", name: "Hoop a cube", about: "Red over it, black on it: so that it does not open again.", takes: takes::CUBE },
        Choice { id: "plate", name: "Plate", about: "Flat, for the mangle; thinner, for a blade.", takes: takes::LOAD },
        Choice { id: "true", name: "Straighten", about: "A bent limb, warm, small blows.", takes: takes::LIMB },
        Choice { id: "egg", name: "The egg", about: "A head on the anvil, facing up. Full strokes, that stop at a hand, a finger, a hair.", takes: takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 13.1],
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
        0 => (46.0, &[Owed::Do(0.88, Deed::Serve(0))]),
        1 => (38.0, &[Owed::Do(0.60, Deed::Crush(1.00)), Owed::Do(0.88, Deed::Serve(1))]),
        2 => (36.0, &[Owed::Do(0.88, Deed::Serve(2))]),
        3 => (26.0, &[Owed::Do(0.85, Deed::Better), Owed::Do(0.88, Deed::Serve(3))]),
        4 => (34.0, &[Owed::Do(0.92, Deed::Serve(4))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Own, owed.0, owed.1)
}
