//! The heron: on the first box of four roads. It draws somebody's back out of their collar, as a letter is drawn out of an envelope.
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
    id: "husk",
    name: "the heron",
    sort: Sort::Station,
    room: [4.8, 3.6, 5.4],
    options: &[
        Choice { id: "back", name: "The back", about: "Drawn up out of the collar, whole. She has never seen it.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "all", name: "Back, shins, forearms", about: "Whatever can be worn. What sits there keeps its place.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "caps", name: "The shoulders", about: "Both at once, like two lids.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "spine", name: "What holds it up", about: "Seventeen bones, in one pull.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "show", name: "Let her see it", about: "The same as the second, and every piece is held before her.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [1.45, 12.0, 6.0, 4.8],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Victim, about: "sits there", temper: Temper::Any, text: "Is it going to hurt me over there?" },
];

fn build(k: &mut Bench, s: &Spec) {
    idle::build(k);
    k.stand([0.0, 0.0, 0.05], [4.6, 0.02, 3.2], S::PLATE_DARK);
    k.stand([0.0, 0.02, 1.2], [3.0, 0.70, 0.70], S::BLACK_IRON).band(F::Sides, 0.04, 0.10, S::HAZARD);
    k.stand([0.0, 0.72, 1.4], [1.6, 1.90, 0.40], S::PLATE_DARK).panel(F::Front, 0.08);
    k.block([0.0, 0.0, 1.2], [3.0, 2.6, 0.9]);
    k.socket("in.2", [1.60, 0.40, 1.60], [0.0, 0.0, -1.0]);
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
    let stop = if q.stop > 0 { q.stop } else { 1 };
    if q.she && j.awake { s.say(t0 + 1.0, Voice::Victim, "sits there"); }
    let mut t = t0 + beats(1.0);
    let has = |p: Part| j.has & p.bit() != 0 && j.has & Part::Torso.bit() != 0;
    let _ = (&has, work);
    let v: &[Part] = match j.option { 0 => &[Part::Torso], 1 | 4 => &[Part::Torso, Part::LegL, Part::LegR, Part::ArmL, Part::ArmR], 2 => &[Part::ArmL, Part::ArmR], _ => &[] };
    for p in v.iter().filter(|p| has(**p)) { s.deed(t, Deed::Peel(*p)); t += beats(0.5); }
    s.deed(t, Deed::Serve(stop));
    s.lay(work, t, 0.1, Spot::On(q.root, cradle::lies(j.kind).at.into()), cradle::lies(j.kind).turn, Ease::Line, [0.0; 3]);
    q.goes(&mut s, rig, t + beats(2.0));
    s.done()
}
