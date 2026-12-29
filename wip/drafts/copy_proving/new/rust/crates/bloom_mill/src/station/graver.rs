//! The hand that signs. Two thin arms that are joined at the wrist, as copyists of plates have them: the one goes along the signature on the sheet, and the other does the same in brass, eleven times
//! smaller. Over it is a lit window with a sill, and somebody in it who has put a cushion under her elbows and has one question.

use super::cradle::{self, beats, Table};
use super::*;
use crate::kit::F;
use crate::score::Deed;
use crate::stuff as S;

pub const MAKE: Make = Make {
    id: "graver",
    name: "the hand that signs",
    sort: Sort::Station,
    room: [4.6, 4.6, 4.8],
    options: &[
        Choice { id: "ask", name: "What are you?", about: "She is asked until she has said it. Meanwhile it cuts the name of whoever signed, and she reads it as it comes.", takes: takes::BODY },
        Choice { id: "once", name: "Only the plate", about: "For what has nobody in it.", takes: takes::BODY },
        Choice { id: "name", name: "She keeps hers as well", about: "A second line, under the first.", takes: takes::BODY },
        Choice { id: "number", name: "Only the number", about: "Five blows.", takes: takes::BODY },
        Choice { id: "blank", name: "Nothing engraved", about: "Then nothing knows to whom it ought to point.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [1.8, 0.0, 6.0, 6.0],
};
pub const LINES: &[Line] = &[
    Line { who: crate::score::Voice::Head, about: "ask", temper: Temper::Any, text: "What are you?" },
];
fn build(k: &mut Bench, s: &Spec) {
    k.stand([0.0, 0.0, 1.5], [4.0, 3.0, 0.4], S::PLATE_DARK).sign(F::Front, "SIGNED", 2, 0xC9A227);
    k.block([0.0, 0.0, 1.5], [4.0, 3.0, 0.4]);
    cradle::build(k, s);
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    cradle::habit(rig, p, n);
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Table::of(rig, j);
    let t = q.comes(&mut s, rig, j);
    s.deed(t + beats(5.0), Deed::Stamp);
    s.deed(t + beats(6.0), Deed::Serve(if j.place > 0 { j.place } else { 6 }));
    q.goes(&mut s, rig, t + beats(8.0));
    s.done()
}
