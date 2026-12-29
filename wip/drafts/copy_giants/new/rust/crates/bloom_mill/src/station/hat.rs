//! What sits on the throat of the old lady, over the roofs.

use super::plain::{self, Door, Owed};
use super::*;
use crate::score::{Deed, Voice};

pub const MAKE: Make = Make {
    id: "hat",
    name: "the hat",
    sort: Sort::Station,
    room: [6.0, 6.0, 5.0],
    options: &[
        Choice { id: "lid", name: "Shut one, open the other", about: "Never both. Or she would blow out.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "turn", name: "Not today", about: "Up, and down again. It has happened.", takes: takes::BODY },
    ],
    build: |k: &mut Bench, s: &Spec| plain::build(k, s, "the hat", [6.0, 6.0, 5.0], Door::Own),
    habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, Door::Own),
    score,
    view: [1.2, 0.0, 8.0, 7.0],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Victim, about: "here", temper: Temper::Any, text: "One can see the whole town." },
];
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let owed: &[Owed] = match j.option { 0 => &[Owed::Do(0.6, Deed::Melt(1.0))], _ => &[], };
    plain::score(rig, j, Door::Own, [30.0, 20.0][j.option as usize], owed)
}
