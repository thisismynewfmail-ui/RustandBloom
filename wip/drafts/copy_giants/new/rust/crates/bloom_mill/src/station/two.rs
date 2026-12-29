//! The last bay before the fires.

use super::plain::{self, Door, Owed};
use super::*;
use crate::score::{Deed, Voice};

pub const MAKE: Make = Make {
    id: "two",
    name: "the Two",
    sort: Sort::Station,
    room: [3.6, 3.6, 5.0],
    options: &[
        Choice { id: "hold", name: "Until her own head is over it", about: "They hold on until that has come by, up there. So that both are there.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "let", name: "At once", about: "Without a word.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "look", name: "Make him look", about: "A hand under his chin.", takes: takes::NOTHING },
    ],
    build: |k: &mut Bench, s: &Spec| plain::build(k, s, "the Two", [3.6, 3.6, 5.0], Door::Own),
    habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, Door::Own),
    score,
    view: [1.2, 0.0, 8.0, 7.0],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Victim, about: "here", temper: Temper::Any, text: "There are two of you." },
];
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let owed: &[Owed] = match j.option { 0 => &[], 1 => &[], _ => &[], };
    plain::score(rig, j, Door::Own, [8.0, 4.0, 9.0][j.option as usize], owed)
}
