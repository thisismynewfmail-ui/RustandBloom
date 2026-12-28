//! A funnel on six thin legs with a throat of rings hanging from it, and every few seconds something goes down the throat. (-28, its foot six metres lower; runs it: head)
//!
//! `out.0`: `jaws`; `out.1`: `shredder`; `out.2`: `cuber`; `out.3`: `furnace`.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "hopper",
    name: "the crop",
    sort: Sort::Station,
    room: [5.8, 5.8, 5.6],
    options: &[
        Choice { id: "gulp", name: "Swallow", about: "Feet, hips, shoulders, hands.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::LOAD },
        Choice { id: "bolt", name: "Bolt", about: "The gate stands open: all of it.", takes: takes::LIMB | takes::LOAD },
        Choice { id: "pick", name: "Pick over", about: "What is still good is taken out.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "cough", name: "Cough", about: "The rings run upwards: what was stuck lies on the rim.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::LOAD },
        Choice { id: "hold", name: "Hold", about: "The gate is shut and a lamp is let down: somebody is looked for.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 7.2],
};
pub const LINES: &[Line] = &[];
/// Where the n-th of its 24 places is.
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
    let out = Deed::Pass(j.kind);
    let owed: (f32, Vec<Owed>) = match j.option {
        0 => (14.0, vec![Owed::Do(1.00, out)]),
        1 => (8.0, vec![Owed::Do(1.00, out)]),
        2 => (20.0, vec![Owed::Do(0.80, Deed::Serve(0))]),
        3 => (10.0, vec![Owed::Do(0.80, Deed::Serve(1))]),
        4 => (40.0, vec![Owed::Do(0.50, Deed::Serve(2))]),
        _ => (10.0, vec![]),
    };
    plain::score(rig, j, Door::Own, owed.0, &owed.1)
}
