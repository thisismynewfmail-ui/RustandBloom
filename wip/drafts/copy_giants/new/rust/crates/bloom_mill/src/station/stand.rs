//! Five of them in a row.

use super::plain::{self, Door, Owed};
use super::*;
use crate::score::{Deed, Voice};

pub const MAKE: Make = Make {
    id: "stand",
    name: "the rolls",
    sort: Sort::Station,
    room: [6.4, 5.6, 5.8],
    options: &[
        Choice { id: "roll", name: "Once through", about: "From box to box, flatter each time.", takes: takes::CUBE | takes::LOAD },
        Choice { id: "twice", name: "There and back", about: "And once more. For whoever would not lie flat.", takes: takes::CUBE | takes::LOAD },
        Choice { id: "iron", name: "A hot one", about: "A bar of nobody.", takes: takes::LOAD },
    ],
    build: |k: &mut Bench, s: &Spec| plain::build(k, s, "the rolls", [6.4, 5.6, 5.8], Door::Own),
    habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, Door::Own),
    score,
    view: [1.2, 0.0, 8.0, 7.0],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Victim, about: "here", temper: Temper::Any, text: "It goes on." },
];
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let owed: &[Owed] = match j.option { 0 => &[Owed::Do(0.9, Deed::Pass(0))], 1 => &[Owed::Do(0.9, Deed::Pass(0))], _ => &[Owed::Do(0.9, Deed::Pass(0))], };
    plain::score(rig, j, Door::Own, [26.0, 40.0, 20.0][j.option as usize], owed)
}
