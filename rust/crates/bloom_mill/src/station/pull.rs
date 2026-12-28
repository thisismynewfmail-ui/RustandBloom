//! A black gate, four striped drums in its corners, four chains, and where they cross somebody small. (-14; runs it: staff)
//!
//! `out.0`: the rail; `out.1`: the mouth: down to the hopper.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "pull",
    name: "the pull",
    sort: Sort::Station,
    room: [6.9, 4.6, 5.8],
    options: &[
        Choice { id: "four", name: "All four", about: "Sixty an hour.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "turns", name: "One after another", about: "And slack between.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "stretch", name: "Taut", about: "Taken up, and left there until the next one is at the gate.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "bet", name: "A bet", about: "Both name a limb and chalk it. Then all four at once.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "bolts", name: "Undone first", about: "No grade is lost. Nobody has time for it.", takes: takes::BODY | takes::TRUNK },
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
        0 => (16.0, &[Owed::Limbs(0.60)]),
        1 => (30.0, &[Owed::Limbs(0.30)]),
        2 => (44.0, &[Owed::Limbs(0.80)]),
        3 => (36.0, &[Owed::Limbs(0.80)]),
        4 => (30.0, &[Owed::Limbs(0.70)]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Dock, owed.0, owed.1)
}
