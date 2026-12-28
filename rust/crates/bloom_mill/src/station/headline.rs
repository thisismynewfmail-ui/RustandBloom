//! A fairground roundabout with heads where the horses were, going round one place at a time. (-21; runs it: nobody)
//!
//! `out.0`: the ring of cups.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "headline",
    name: "the roundabout",
    sort: Sort::Station,
    room: [6.0, 5.0, 5.2],
    options: &[
        Choice { id: "round", name: "Round", about: "Rinsed, brushed, dried, a lamp and a chart, a tighter ring, a price.", takes: takes::HEAD },
        Choice { id: "rinse", name: "Water", about: "Only the rose.", takes: takes::HEAD },
        Choice { id: "express", name: "Two at a time", about: "The tools take what comes.", takes: takes::HEAD },
        Choice { id: "again", name: "Again", about: "No tools. Only the organ.", takes: takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [2.1, 24.0, 8.0, 7.5],
};
pub const LINES: &[Line] = &[];
/// Where the n-th of its 8 places is.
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
        0 => (4.4, &[Owed::Do(0.70, Deed::Stamp)]),
        1 => (4.4, &[]),
        2 => (4.4, &[Owed::Do(0.70, Deed::Stamp)]),
        3 => (4.4, &[]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Own, owed.0, owed.1)
}
