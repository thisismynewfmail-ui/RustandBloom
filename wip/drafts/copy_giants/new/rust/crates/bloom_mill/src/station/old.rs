//! The great furnace at the end of the hall.

use super::plain::{self, Door, Owed};
use super::*;
use crate::score::{Deed, Voice};

pub const MAKE: Make = Make {
    id: "old",
    name: "the old lady",
    sort: Sort::Station,
    room: [9.6, 9.6, 28.0],
    options: &[
        Choice { id: "slot", name: "By the slot", about: "A cup stops there, tips, and goes on empty.", takes: takes::HEAD },
        Choice { id: "tap", name: "Tap", about: "Everybody turns their back.", takes: takes::NOTHING },
        Choice { id: "blast", name: "Full wind", about: "All four eyes. One sees it from the street.", takes: takes::NOTHING },
    ],
    build: |k: &mut Bench, s: &Spec| plain::build(k, s, "the old lady", [9.6, 9.6, 28.0], Door::Own),
    habit: |r: &Rig, _: &Spec, p: &mut Pose, n: &Now| plain::habit(r, p, n, Door::Own),
    score,
    view: [1.2, 0.0, 8.0, 7.0],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Watcher, about: "tap", temper: Temper::Any, text: "Turn round." },
];
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let owed: &[Owed] = match j.option { 0 => &[Owed::Do(0.5, Deed::Melt(1.0))], 1 => &[Owed::Do(0.3, Deed::Serve(1))], _ => &[Owed::Do(0.3, Deed::Serve(2))], };
    plain::score(rig, j, Door::Own, [8.0, 44.0, 20.0][j.option as usize], owed)
}
