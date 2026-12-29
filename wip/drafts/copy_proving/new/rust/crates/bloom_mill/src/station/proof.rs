//! The proof. What has been made of somebody is really used here, once: with the numbers it is going to have in the street, and with whatever she who is in it says to that. There are two of them; one has a lane more than
//! ten metres long (`Spec::long`), the other can be made dark.

use super::cradle::{self, beats, Table};
use super::*;
use crate::score::{Deed, Voice};
use crate::stuff as S;

pub const MAKE: Make = Make {
    id: "proof",
    name: "the proof",
    sort: Sort::Station,
    room: [6.9, 5.6, 5.8],
    options: &[
        Choice { id: "picture", name: "Whoever has ordered it", about: "Five shots into plate; and then a coat, with somebody's likeness on it. Would she?", takes: takes::BODY },
        Choice { id: "far", name: "Who is that?", about: "Over there, on fourteen, by the lamp. She says who it is, and what they are doing.", takes: takes::BODY },
        Choice { id: "plate", name: "What it holds", about: "One shot from eight paces. The dent is left in.", takes: takes::BODY },
        Choice { id: "strike", name: "Eleven strokes", about: "The last three with nobody holding on.", takes: takes::BODY },
        Choice { id: "stair", name: "Up and down", about: "Eleven steps with a stone in one shoe. On the fifth it slips.", takes: takes::BODY },
        Choice { id: "locks", name: "Five doors", about: "It opens those it knows. The fifth is the wrong one.", takes: takes::BODY },
        Choice { id: "dark", name: "It gets dark", about: "A thimble has been lost. She finds it; and behind it stands somebody.", takes: takes::BODY },
        Choice { id: "names", name: "Where is she?", about: "It is asked for somebody, and turns, slower and slower, and stands still.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [2.3, 0.0, 6.0, 7.4],
};
fn build(k: &mut Bench, s: &Spec) {
    let long = if s.long > 10.0 { 13.4 } else { 6.9 };
    k.stand([0.0, 0.0, 2.6], [long - 0.1, 4.8, 0.2], S::SOOTED);
    k.tube([0.0, 0.0, 0.9], [0.0, 2.2, 0.9], 0.05, 6, S::IRON);
    let head = k.bone("head0", [0.0, 2.3, 0.9]);
    k.on(head, |k| { k.cube([0.0, 0.0, 0.0], [0.3, 0.3, 0.3], S::BONE); });
    k.socket("neck.0", [0.0, 2.3, 0.7], [0.0, 1.0, 0.0]);
    k.socket("eyes.0", [0.0, 2.5, 0.5], [0.0, 0.0, -1.0]);
    k.socket("out.1", [0.0, 0.9, 2.7], [0.0, 0.0, 1.0]);
    cradle::build(k, s);
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    cradle::habit(rig, p, n);
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Table::of(rig, j);
    let t0 = q.comes(&mut s, rig, j);
    if j.option as usize >= MAKE.options.len() { return { q.goes(&mut s, rig, t0 + beats(20.0)); s.done() }; }
    s.say(t0 + beats(1.0), Voice::Head, "loud");
    s.deed(t0 + beats(27.0 * 0.3), Deed::Serve(if q.stop > 0 { q.stop } else { 6 }));
    q.goes(&mut s, rig, t0 + beats(9.0));
    s.done()
}
pub const LINES: &[Line] = &[Line { who: Voice::Head, about: "loud", temper: Temper::Any, text: "I do not hear it. I see it on their faces." }];
