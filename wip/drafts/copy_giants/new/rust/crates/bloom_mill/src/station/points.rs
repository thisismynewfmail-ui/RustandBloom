//! The cab on the mast, under the two wheels.

use super::plain::{self, Door, Owed};
use super::*;
use crate::score::{Deed, Voice};

pub const MAKE: Make = Make {
    id: "points",
    name: "the Pointsman",
    sort: Sort::Station,
    room: [4.0, 4.0, 4.6],
    options: &[
        Choice { id: "call", name: "Call one", about: "A lever goes over, and somebody gets off.", takes: takes::NOTHING },
        Choice { id: "all", name: "All at once", about: "Eight levers, on one beat.", takes: takes::NOTHING },
        Choice { id: "ask", name: "You, or the other one?", about: "He stops the wheel, and asks two who hang side by side.", takes: takes::NOTHING },
        Choice { id: "bell", name: "Something has been sold", about: "He rings the bell under the roof. Everybody who hangs there looks up.", takes: takes::NOTHING },
        Choice { id: "dial", name: "Set the dial", about: "So many are to hang there.", takes: takes::NOTHING },
    ],
    build: |k: &mut Bench, s: &Spec| plain::build(k, s, "the Pointsman", [4.0, 4.0, 4.6], Door::Own),
    habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, Door::Own),
    score,
    view: [1.2, 0.0, 8.0, 7.0],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Head, about: "call", temper: Temper::Any, text: "You, please." },
];
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let owed: &[Owed] = match j.option { 0 => &[Owed::Do(0.5, Deed::Serve(0))], 1 => &[Owed::Do(0.5, Deed::Serve(1))], 2 => &[Owed::Do(0.8, Deed::Ask)], 3 => &[Owed::Do(0.4, Deed::Serve(2))], _ => &[Owed::Do(0.6, Deed::Serve(3))], };
    plain::score(rig, j, Door::Own, [8.0, 8.0, 8.0, 8.0, 8.0][j.option as usize], owed)
}
