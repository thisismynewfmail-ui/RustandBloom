//! A wall of green drawers, a desk with nobody at it, two small lights in a dark pane, and somebody who hangs with their back to you. (-7 or -28; runs it: head)
//!
//! `out.0`: the rail; `out.1`: the third copy, into the slot.
//! STANDS IN: plinth and deeds only (`plain.rs`), until somebody has built it.

use super::*;
#[allow(unused_imports)]
use crate::score::Deed;
#[allow(unused_imports)]
use plain::{Door, Owed};

pub const MAKE: Make = Make {
    id: "interview",
    name: "the interview",
    sort: Sort::Station,
    room: [6.4, 5.0, 5.8],
    options: &[
        Choice { id: "particulars", name: "Particulars", about: "Name, number, last address, as fast as they speak.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "else", name: "Who else", about: "Who else is at home, who ran, where to.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "skills", name: "What can it do", about: "A sum, seven figures backwards, a song.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "sane", name: "The same question", about: "One question, nine times, until the answer is another.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "statement", name: "A statement", about: "All they have to say, in triplicate, read back to them.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.2, 24.0, 8.0, 8.0],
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
        0 => (28.0, &[Owed::Do(0.20, Deed::Ask), Owed::Do(0.50, Deed::Ask), Owed::Do(0.90, Deed::Serve(0))]),
        1 => (40.0, &[Owed::Do(0.20, Deed::Ask), Owed::Do(0.60, Deed::Ask), Owed::Do(0.90, Deed::Serve(1))]),
        2 => (36.0, &[Owed::Do(0.20, Deed::Ask), Owed::Do(0.45, Deed::Ask), Owed::Do(0.70, Deed::Ask), Owed::Do(0.90, Deed::Serve(2))]),
        3 => (44.0, &[Owed::Do(0.10, Deed::Ask), Owed::Do(0.30, Deed::Ask), Owed::Do(0.50, Deed::Ask), Owed::Do(0.70, Deed::Ask), Owed::Do(0.92, Deed::Serve(3))]),
        4 => (50.0, &[Owed::Do(0.10, Deed::Ask), Owed::Do(0.40, Deed::Ask), Owed::Do(0.90, Deed::Serve(4))]),
        _ => (10.0, &[]),
    };
    plain::score(rig, j, Door::Dock, owed.0, owed.1)
}
