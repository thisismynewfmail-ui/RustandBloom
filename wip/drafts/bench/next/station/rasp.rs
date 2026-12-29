//! The cricket: it sits up on its bench, and what sings when its hind legs rub are two files.
//!
//! (So far it is a plinth of the right size that does what is owed, one thing after another. What it is going to be stands in the contract of the works.)

use super::cradle::{self, beats, Table};
use super::*;
use crate::body::Part;
use crate::kit::F;
use crate::rig::Spot;
use crate::score::{Deed, Ease, Voice};
use crate::stuff as S;

pub const MAKE: Make = Make {
    id: "rasp",
    name: "the cricket",
    sort: Sort::Station,
    room: [4.4, 4.0, 4.2],
    options: &[
        Choice { id: "bit", name: "Which door was that?", about: "A key into the end of every finger. She says which.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "trigger", name: "A kilo and a half", about: "Eleven strokes, and after every one of them she tries it.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "governor", name: "It holds, or it is out", about: "A lead seal through it. Or out with it, where that is allowed.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "edge", name: "An edge", about: "Forty strokes, and a hair.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "point", name: "A point", about: "A needle, filed in the hand that is going to hold it.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "foot", name: "A foot", about: "Iron under it, filed round. It knocks twice.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "gloss", name: "For the window", about: "Felt in the place of files. The holes stay.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
    ],
    build,
    habit,
    score,
    view: [1.35, 12.0, 6.0, 4.4],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Victim, about: "sits there", temper: Temper::Any, text: "I can feel that. I can feel that from here." },
];

fn build(k: &mut Bench, s: &Spec) {
    idle::build(k);
    k.stand([0.0, 0.0, 0.05], [4.2, 0.02, 3.6], S::PLATE_DARK);
    k.stand([0.0, 0.02, 1.4], [2.7, 0.70, 0.70], S::BLACK_IRON).band(F::Sides, 0.04, 0.10, S::HAZARD);
    k.stand([0.0, 0.72, 1.6], [1.5, 1.90, 0.40], S::PLATE_DARK).panel(F::Front, 0.08);
    k.block([0.0, 0.0, 1.4], [2.7, 2.6, 0.9]);
    k.socket("out.1", [1.60, 0.40, 1.80], [0.0, 0.0, 1.0]);
    cradle::build(k, s);
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, [[-2.0, 0.6, -1.9], [2.0, 2.6, 0.6]]);
    cradle::habit(rig, p, n);
}
/// The table comes, what is owed is done, and it goes.
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Table::of(rig, j);
    let t0 = q.comes(&mut s, rig, j);
    let work = s.making(q.on(cradle::lies(j.kind).at), cradle::lies(j.kind).turn);
    let stop = if q.stop > 0 { q.stop } else { 2 };
    if q.she && j.awake { s.say(t0 + 1.0, Voice::Victim, "sits there"); }
    let mut t = t0 + beats(1.0);
    let has = |p: Part| j.has & p.bit() != 0 && j.has & Part::Torso.bit() != 0;
    let _ = (&has, work);

    s.deed(t, Deed::Serve(stop));
    s.lay(work, t, 0.1, Spot::On(q.root, cradle::lies(j.kind).at.into()), cradle::lies(j.kind).turn, Ease::Line, [0.0; 3]);
    q.goes(&mut s, rig, t + beats(2.0));
    s.done()
}
