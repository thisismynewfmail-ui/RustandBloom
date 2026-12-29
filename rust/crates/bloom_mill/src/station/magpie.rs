//! The magpie: a bird of vertebrae and brass, that has whatever shines.

use super::porter_score::first;
use super::rattle_plate as plate;
use super::*;
use crate::kit::F;
use crate::score::Voice;
use crate::stuff as S;
use glam::Vec3;

pub const MAKE: Make = Make {
    id: "magpie",
    name: "the magpie",
    sort: Sort::Station,
    room: [4.6, 4.4, 4.4],
    options: &[
        Choice { id: "eye", name: "By the eye", about: "It puts its head on one side, and sees what shines. It is never wrong, and it is never in a hurry.", takes: takes::BODY },
        Choice { id: "magnet", name: "By the magnet", about: "The crown comes down over them, and the current goes on. One keeps one's hands off one's pockets.", takes: takes::BODY },
        Choice { id: "last", name: "To the last one", about: "Whatever it has found, it looks once more. There has always been one more so far.", takes: takes::BODY },
        Choice { id: "dear", name: "What is it to you?", about: "It holds up one thing after another, and watches their face. The one they look at goes into the nest first.", takes: takes::BODY },
        Choice { id: "nest", name: "Turn the nest over", about: "What is theirs is picked out of what is everybody's, and given back.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [1.9, 18.0, 5.0, 6.6],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Victim, about: "here", temper: Temper::Any, text: "It's looking at my pocket." },
];

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    plate::build(k, s);
    // the nest, on its post; and what is to be the bird
    k.stand([0.7, 0.0, 1.35], [0.5, 1.5, 0.5], if black { S::BLACK_IRON } else { S::BONE });
    k.vessel([0.7, 1.5, 1.35], &[[0.30, 0.0], [0.62, 0.16], [0.78, 0.40]], 0.05, 12, S::NEST, S::OIL);
    let b = k.bone("bird", [-0.6, 2.2, 1.0]);
    k.on(b, |k| { k.gut(&[(Vec3::ZERO, 0.20), (Vec3::new(0.0, 0.30, -0.30), 0.12), (Vec3::new(0.0, 0.42, -0.70), 0.09)], 8, S::BONE); k.cone([0.0, 0.42, -0.70], [0.0, 0.30, -1.00], 0.07, 0.01, 6, S::BRASS); });
    k.tube([-0.6, 0.0, 1.2], [-0.6, 2.25, 1.0], 0.08, 8, S::IRON);
    k.stand([-1.0, 0.0, 1.95], [2.6, 0.74, 0.40], S::PLATE_DARK).clad(F::Top, S::BELT);
    k.block([0.0, 0.0, 1.55], [2.6, 2.4, 1.2]);
    k.socket("out.1", plate::BELT, [-1.0, 0.0, 0.0]);
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    plate::habit(rig, p, n);
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    first(rig, j, j.option == 4)
}
