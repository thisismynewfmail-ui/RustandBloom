//! The tremble: whoever stands in it is shaken until nothing about them rattles any more.

use super::rattle_plate as plate;
use super::*;
use crate::kit::F;
use crate::rig::Spot;
use crate::score::{Deed, Ease, Voice};
use crate::stuff as S;
use glam::Quat;

pub const MAKE: Make = Make {
    id: "rattle",
    name: "the tremble",
    sort: Sort::Station,
    room: [4.6, 4.4, 4.4],
    options: &[
        Choice { id: "softly", name: "Softly", about: "So low that one has it in the teeth before one hears it. What lets go, lets go.", takes: takes::BODY },
        Choice { id: "quiet", name: "Until it is quiet", about: "It looks for the note at which something answers, and stays there. The ears say when that will do.", takes: takes::BODY },
        Choice { id: "blow", name: "In one blow", about: "The wheel is wound up, and let go of. Once.", takes: takes::BODY },
        Choice { id: "note", name: "One note", about: "It has heard one thing, and wants that and nothing else.", takes: takes::BODY },
        Choice { id: "listen", name: "Only listen", about: "Nobody is shaken. It says what they have about them, and where.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [1.9, 18.0, 5.0, 6.6],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Victim, about: "here", temper: Temper::Any, text: "What are the ears for?" },
];

fn build(k: &mut Bench, s: &Spec) {
    plate::build(k, s);
    k.stand([0.0, 0.0, 1.40], [2.4, 2.6, 0.7], if s.house == 1 { S::PLATE_DARK } else { S::ENAMEL }).panel(F::Front, 0.10);
    k.stand([-1.0, 0.0, 1.95], [2.6, 0.74, 0.40], S::PLATE_DARK).clad(F::Top, S::BELT);
    k.block([0.0, 0.0, 1.5], [2.6, 2.6, 1.3]);
    k.socket("out.1", plate::BELT, [-1.0, 0.0, 0.0]);
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    plate::habit(rig, p, n);
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    first(rig, j, j.option == 4)
}
/// They come, whatever they have for this machine leaves them one after another and goes to the belt, and they go on to the next.
pub(super) fn first(rig: &Rig, j: &Job, keeps: bool) -> Score {
    let mut s = Score::new(rig, j.seed);
    let p = plate::Plate::of(rig);
    let n = j.things.iter().rposition(|t| t.sort != 0).map_or(0, |i| i + 1);
    let on = Spot::on(p.plate, [0.0, 0.95, 0.10]);
    for _ in 0..n { s.thing(on, Quat::IDENTITY); }
    for i in 0..n { s.size(i as u8, 0.0, 0.0, 0.0, Ease::Line); }
    let mut t = p.comes(&mut s, rig, j) + 1.0;
    if j.awake { s.say(t, Voice::Victim, "here"); }
    let mut end = t + 1.0;
    for i in (0..n).filter(|i| !keeps && j.things[*i].sort != 0) {
        let i = i as u8;
        s.deed(t, Deed::Take(i));
        s.size(i, t, 0.2, 1.0, Ease::Soft);
        let q = s.lay(i, t, 1.0, rig.at("out.1"), Quat::IDENTITY, Ease::Soft, [0.0, 0.4, 0.0]);
        s.deed(q, Deed::Out(i, 1));
        s.size(i, q, 0.05, 0.0, Ease::Line);
        end = q;
        t += 0.8;
    }
    p.goes(&mut s, rig, j, end + 0.3);
    s.done()
}
