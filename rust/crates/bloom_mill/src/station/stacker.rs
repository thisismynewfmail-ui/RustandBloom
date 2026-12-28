//! A wall going up out of cubes, with faces in it, and before it something tall on wheels with the next one in its hands. (-47, the foundry; runs it: staff)
//!
//! `out.0`: the hoist: yard and Store; `out.1`: the furnace.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "stacker",
    name: "the mason",
    sort: Sort::Station,
    room: [9.0, 5.6, 6.4],
    options: &[
        Choice { id: "wall", name: "Lay", about: "In bond, faces outward: he likes company.", takes: takes::CUBE },
        Choice { id: "blind", name: "Face inward", about: "For complaints.", takes: takes::CUBE },
        Choice { id: "fetch", name: "Fetch a lot", about: "Those above it are taken down and stood about, talking.", takes: takes::NOTHING },
        Choice { id: "yard", name: "To the front", about: "Up on the hoist, where the street sees it.", takes: takes::NOTHING },
        Choice { id: "fire", name: "The oldest", about: "To the furnace.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 11.2],
};
pub const LINES: &[Line] = &[];
/// Where the n-th of its 90 places is.
pub fn place(_: &Spec, n: u16) -> glam::Affine3A {
    glam::Affine3A::from_translation(Vec3::new((n % 8) as f32 * 0.6 - 2.1, 1.2 + (n / 8) as f32 * 0.6, 1.4))
}

fn build(k: &mut Bench, s: &Spec) {
    plain::build(k, s, MAKE.name, MAKE.room, Door::Own);
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    plain::habit(rig, p, n, Door::Own);
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let owed: (f32, &[Owed]) = match j.option {
        0 => (24.0, &[Owed::Do(0.90, Deed::Keep)]),
        1 => (24.0, &[Owed::Do(0.90, Deed::Keep)]),
        2 => (44.0, &[Owed::Do(0.85, Deed::Serve(0))]),
        3 => (36.0, &[Owed::Do(0.85, Deed::Serve(1))]),
        4 => (22.0, &[Owed::Do(0.85, Deed::Serve(2))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Own, owed.0, owed.1)
}
