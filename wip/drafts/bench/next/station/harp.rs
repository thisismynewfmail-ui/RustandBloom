//! The harp: a post of vertebrae, a neck with a hundred pegs, and in the crook of its arm whatever it is stringing.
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
    id: "harp",
    name: "the harp",
    sort: Sort::Station,
    room: [5.4, 4.4, 5.8],
    options: &[
        Choice { id: "wheel", name: "Two wheels", about: "Seventy-two spokes of her own wire, each at its pitch.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "lash", name: "Fourteen on a cord", about: "Bone after bone, and drawn up until they click.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "true", name: "Tuned again", about: "For one that has been ridden for long.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
    ],
    build,
    habit,
    score,
    view: [1.6, 12.0, 6.0, 5.2],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Victim, about: "sits there", temper: Temper::Any, text: "There. No. There." },
];

fn build(k: &mut Bench, s: &Spec) {
    idle::build(k);
    k.stand([0.0, 0.0, 0.05], [5.2, 0.02, 4.0], S::PLATE_DARK);
    k.stand([0.0, 0.02, 1.7], [3.3, 0.70, 0.70], S::BLACK_IRON).band(F::Sides, 0.04, 0.10, S::HAZARD);
    k.stand([0.0, 0.72, 1.8], [1.8, 1.90, 0.40], S::PLATE_DARK).panel(F::Front, 0.08);
    k.block([0.0, 0.0, 1.7], [3.3, 2.6, 0.9]);
    let _ = &s;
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
    let stop = if q.stop > 0 { q.stop } else { 3 };
    if q.she && j.awake { s.say(t0 + 1.0, Voice::Victim, "sits there"); }
    let mut t = t0 + beats(1.0);
    let has = |p: Part| j.has & p.bit() != 0 && j.has & Part::Torso.bit() != 0;
    let _ = (&has, work);
    if j.option == 0 && has(Part::Torso) { s.deed(t, Deed::Unwind(0.4)); t += beats(1.0); }
    s.deed(t, Deed::Serve(stop));
    s.lay(work, t, 0.1, Spot::On(q.root, cradle::lies(j.kind).at.into()), cradle::lies(j.kind).turn, Ease::Line, [0.0; 3]);
    q.goes(&mut s, rig, t + beats(2.0));
    s.done()
}
