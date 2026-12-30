//! The show house. A stage that turns, as theatres have them, with four rooms on it that are in no house: a doorstep with rain, a garden with a moon on a wire, a workshop, a passage with a clock and wallpaper to the
//! edge. Whoever has been put into a piece of furniture is tried in the one it is meant for; and what happens then is what she does.

use super::cradle::{self, beats, Table};
use super::*;
use crate::kit::F;
use crate::score::Deed;
use crate::stuff as S;

pub const MAKE: Make = Make {
    id: "parlour",
    name: "the show house",
    sort: Sort::Station,
    room: [6.9, 5.6, 5.4],
    options: &[
        Choice { id: "step", name: "At the door", about: "It rings nine times, with nine hats. Then it is night, and somebody is at the lock.", takes: takes::BODY },
        Choice { id: "garden", name: "In the garden", about: "Dusk, a fox, nothing, and then something with too many legs. From which side?", takes: takes::BODY },
        Choice { id: "bench", name: "At the bench", about: "Good wood, bad wood, a cup, a pair of handcuffs. What she pushes back over the edge is written down.", takes: takes::BODY },
        Choice { id: "shelf", name: "On the shelf", about: "She reads out what is laid before her; and then somebody turns her down.", takes: takes::BODY },
        Choice { id: "burglar", name: "Once more", about: "As at the door; and when she thinks that it is over it comes again.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [2.0, 0.0, 6.0, 8.0],
};
pub const LINES: &[Line] = &[
    Line { who: crate::score::Voice::Head, about: "step", temper: Temper::Any, text: "Say good evening." },
];
fn build(k: &mut Bench, s: &Spec) {
    k.stand([0.0, 0.0, 1.9], [6.4, 3.0, 0.4], S::PLATE_DARK).sign(F::Front, "SHOW HOUSE", 2, 0xC9A227);
    k.block([0.0, 0.0, 1.9], [6.4, 3.0, 0.4]);
    k.socket("out.1", [-1.4, 0.6, 2.7], [0.0, 0.0, 1.0]);
    cradle::build(k, s);
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    cradle::habit(rig, p, n);
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Table::of(rig, j);
    let t = q.comes(&mut s, rig, j);
    s.deed(t + beats(8.0), Deed::Serve(if j.place > 0 { j.place } else { 5 }));
    q.goes(&mut s, rig, t + beats(10.0));
    s.done()
}
