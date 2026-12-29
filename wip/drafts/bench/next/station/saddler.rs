//! The saddler: a mantis over a wooden horse, with two awls that are folded as long as there is nothing there.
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
    id: "saddler",
    name: "the saddler",
    sort: Sort::Station,
    room: [4.8, 4.0, 4.4],
    options: &[
        Choice { id: "saddle", name: "A plain saddle", about: "Saddle, tyres, leather round the grips; and she looks ahead, over the wheel.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "canopy", name: "The same coat", about: "Eight cuts, eight gores. One pocket is left.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "straps", name: "Straps and felt", about: "Four buckles, a cell, and it is tried on.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "cap", name: "Under the helm", about: "Leather over a block, seventeen stitches, two rivets.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "baskets", name: "Two baskets", about: "Wire, lids, and two hands for clasps. One of them stays shut.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "net", name: "Tied down", about: "Nine knots, so that nothing gets into the rotors.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "bag", name: "Six dressings", about: "Cut, sewn and filled, and a chart on its hook.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "grip", name: "Something to hold", about: "Leather, bound with cord. Nineteen turns.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
    ],
    build,
    habit,
    score,
    view: [1.4, 12.0, 6.0, 4.6],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Victim, about: "sits there", temper: Temper::Any, text: "That is my coat." },
];

fn build(k: &mut Bench, s: &Spec) {
    idle::build(k);
    k.stand([0.0, 0.0, 0.05], [4.6, 0.02, 3.6], S::PLATE_DARK);
    k.stand([0.0, 0.02, 1.4], [3.0, 0.70, 0.70], S::BLACK_IRON).band(F::Sides, 0.04, 0.10, S::HAZARD);
    k.stand([0.0, 0.72, 1.6], [1.6, 1.90, 0.40], S::PLATE_DARK).panel(F::Front, 0.08);
    k.block([0.0, 0.0, 1.4], [3.0, 2.6, 0.9]);
    k.socket("in.1", [-1.60, 1.10, 1.90], [0.0, 0.0, -1.0]);
    k.socket("out.1", [1.60, 0.40, 1.90], [0.0, 0.0, 1.0]);
    k.socket("out.2", [0.50, 1.80, -3.00], [1.0, 0.0, 0.0]);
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
    let stop = if q.stop > 0 { q.stop } else { 4 };
    if q.she && j.awake { s.say(t0 + 1.0, Voice::Victim, "sits there"); }
    let mut t = t0 + beats(1.0);
    let has = |p: Part| j.has & p.bit() != 0 && j.has & Part::Torso.bit() != 0;
    let _ = (&has, work);
    if j.option == 0 && q.she {
        // (she has a neck of her own again: the stem of what she is going to be)
        let h = s.thing(q.cup(rig), cradle::faces_fire());
        s.deed(t, Deed::Off(Part::Head, h));
        s.deed(t + 0.05, Deed::Fit(h));
        t += beats(1.0);
    }
    s.deed(t, Deed::Serve(stop));
    s.lay(work, t, 0.1, Spot::On(q.root, cradle::lies(j.kind).at.into()), cradle::lies(j.kind).turn, Ease::Line, [0.0; 3]);
    q.goes(&mut s, rig, t + beats(2.0));
    s.done()
}
