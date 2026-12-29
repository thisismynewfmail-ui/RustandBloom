//! The porter: the first thing whoever comes in meets behind the scales. It takes what they have in their hands, and the bag, and is very polite about it.

use super::rattle_plate as plate;
use super::*;
use crate::kit::F;
use crate::rig::Spot;
use crate::score::{Deed, Ease, Voice};
use crate::stuff as S;
use glam::Quat;

pub const MAKE: Make = Make {
    id: "porter",
    name: "the porter",
    sort: Sort::Station,
    room: [4.6, 4.4, 4.4],
    options: &[
        Choice { id: "one", name: "One by one", about: "\"May I?\" Each hand in its turn, and then the bag. It is all handed over; hardly anybody knows why.", takes: takes::BODY },
        Choice { id: "all", name: "All of it at once", about: "Eight arms, and a queue as far as the scales.", takes: takes::BODY },
        Choice { id: "hold", name: "Whoever holds on", about: "Finger by finger, from the smallest. It says how many there are to go.", takes: takes::BODY },
        Choice { id: "carry", name: "They carry it themselves", about: "As far as the grating. There they hold it out over it, and are asked to let go.", takes: takes::BODY },
        Choice { id: "back", name: "Give back", about: "Dusted, folded, put into the hand, and the hand closed round it.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [1.9, 18.0, 5.0, 6.6],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Staff, about: "may", temper: Temper::Any, text: "May I?" },
    Line { who: Voice::Victim, about: "here", temper: Temper::Any, text: "I can carry that myself, thank you." },
];

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    plate::build(k, s);
    // a wall of pigeonholes, and a rail in front of it
    k.stand([0.0, 0.0, 1.50], [2.6, 2.7, 0.5], if black { S::PLATE_DARK } else { S::ENAMEL }).panel(F::Front, 0.10);
    k.tube([-1.9, 2.95, 0.60], [1.9, 2.95, 0.60], 0.04, 8, if black { S::STEEL } else { S::BRASS });
    k.both(|k| { k.tube([1.8, 0.0, 0.60], [1.8, 2.95, 0.60], 0.05, 8, S::IRON); });
    let t = k.part("trolley", [0.0, 2.95, 0.60], |k| { k.stand([0.0, -0.30, 0.0], [0.7, 0.26, 0.3], S::BRASS); });
    k.on(t, |k| k.socket("hand", [0.0, -0.45, -0.3], [0.0, -1.0, 0.0]));
    k.stand([-1.0, 0.0, 1.95], [2.6, 0.74, 0.40], S::PLATE_DARK).clad(F::Top, S::BELT);
    k.block([0.0, 0.0, 1.55], [2.6, 2.7, 1.2]);
    k.socket("out.1", plate::BELT, [-1.0, 0.0, 0.0]);
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    plate::habit(rig, p, n);
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    first(rig, j, j.option == 4)
}

/// They come, whatever they have for this machine leaves them one after another and goes to the belt (or the other way round), and they go on to the next.
pub(super) fn first(rig: &Rig, j: &Job, gives: bool) -> Score {
    let mut s = Score::new(rig, j.seed);
    let p = plate::Plate::of(rig);
    let k = plate::Plate::big(j);
    let mut t = p.comes(&mut s, rig, j) + 0.6;
    if j.awake { s.say(t, Voice::Victim, "here"); }
    let n = j.things.iter().rposition(|q| q.there()).map_or(0, |i| i + 1);
    let belt = |i: usize| rig.at("out.1").off([0.0, j.things[i].size[1] * 0.5, 0.0]);
    let held = |i: usize| Spot::on(p.plate, [if i % 2 == 0 { 0.28 } else { -0.28 }, 0.86 * k, -0.06]);
    for i in 0..n { s.thing(if gives { belt(i) } else { held(i) }, Quat::IDENTITY); }
    let mut end = t;
    for i in (0..n).filter(|i| j.things[*i].there()) {
        let g = i as u8;
        if gives {
            end = s.lay(g, t, 1.2, held(i), Quat::IDENTITY, Ease::Soft, [0.0, 0.5, 0.0]);
            s.deed(end, Deed::Fit(g));
        } else {
            s.deed(t, Deed::Take(g));
            end = s.lay(g, t, 1.2, belt(i), Quat::IDENTITY, Ease::Soft, [0.0, 0.5, 0.0]);
            s.deed(end, Deed::Out(g, 1));
            s.size(g, end, 0.05, 0.0, Ease::Line);
        }
        t += 0.7;
    }
    p.goes(&mut s, rig, j, end + 0.3);
    s.done()
}
