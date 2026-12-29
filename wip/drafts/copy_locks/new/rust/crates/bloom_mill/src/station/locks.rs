//! The locksmith: finds the seam where there is none, and has what is behind it.

use super::rattle_plate as plate;
use super::*;
use crate::kit::F;
use crate::score::Voice;
use crate::stuff as S;

pub const MAKE: Make = Make {
    id: "locks",
    name: "the locksmith",
    sort: Sort::Station,
    room: [4.6, 4.4, 4.4],
    options: &[
        Choice { id: "keys", name: "Key after key", about: "Three hundred of them, and time. One of them always fits.", takes: takes::BODY },
        Choice { id: "ear", name: "By ear", about: "No key. A bone at the seam, two fingers, and quiet in the hall, please.", takes: takes::BODY },
        Choice { id: "bar", name: "With the bar", about: "There is a queue.", takes: takes::BODY },
        Choice { id: "looked", name: "The one they looked at", about: "One asks where it is. Nobody can help looking.", takes: takes::BODY },
        Choice { id: "shut", name: "Shut again", about: "Every drawer out, written down, and in again as it was. It is still theirs.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [1.9, 18.0, 5.0, 6.6],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Victim, about: "here", temper: Temper::Any, text: "There's no seam there. I'd know." },
];

fn build(k: &mut Bench, s: &Spec) {
    plate::build(k, s);
    k.stand([0.0, 0.0, 1.40], [2.4, 2.9, 0.7], if s.house == 1 { S::PLATE_DARK } else { S::ENAMEL_GREEN }).panel(F::Front, 0.10);
    k.stand([-1.0, 0.0, 1.95], [2.6, 0.74, 0.40], S::PLATE_DARK).clad(F::Top, S::BELT);
    k.block([0.0, 0.0, 1.5], [2.6, 2.6, 1.3]);
    k.socket("out.1", plate::BELT, [-1.0, 0.0, 0.0]);
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    plate::habit(rig, p, n);
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    super::rattle::first(rig, j, j.option == 4)
}
