//! The cobbler: a broad back bent over six iron lasts. What was a back becomes a flank under his hammers, a breast, a roof, a helm.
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
    id: "last",
    name: "the cobbler",
    sort: Sort::Station,
    room: [6.2, 4.6, 4.8],
    options: &[
        Choice { id: "suit", name: "Back, shins, cuffs", about: "Beaten to the shape of whoever has ordered it.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "flank", name: "A flank", about: "Until the fifth round one still sees a back in it.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "blank", name: "On to the new one", about: "Her flank, on a body that has nobody yet. Eight rivets.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "arc", name: "A little roof", about: "Two shoulders side by side, and the seam between them shut.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "helm", name: "A shoulder over either ear", about: "The same over a head of wood, with a slot at the nape.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
        Choice { id: "spare", name: "A plain one", about: "Off the shelf, because hers has split.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB },
    ],
    build,
    habit,
    score,
    view: [1.45, 12.0, 6.0, 5.2],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Victim, about: "sits there", temper: Temper::Any, text: "That was mended at the left. Mind the left." },
];

fn build(k: &mut Bench, s: &Spec) {
    idle::build(k);
    k.stand([0.0, 0.0, 0.05], [6.0, 0.02, 4.2], S::PLATE_DARK);
    k.stand([0.0, 0.02, 1.7], [3.8, 0.70, 0.70], S::BLACK_IRON).band(F::Sides, 0.04, 0.10, S::HAZARD);
    k.stand([0.0, 0.72, 1.9], [2.1, 1.90, 0.40], S::PLATE_DARK).panel(F::Front, 0.08);
    k.block([0.0, 0.0, 1.7], [3.8, 2.6, 0.9]);
    k.socket("in.2", [1.60, 0.40, 2.00], [0.0, 0.0, -1.0]);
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
