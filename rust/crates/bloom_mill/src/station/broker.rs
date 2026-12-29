//! The broker: a head behind a grille, past whom every single thing comes that has been taken off somebody in the row.
//!
//! `in.1`: the belt with the things, from the left. `out.1` .. `out.6`: where each goes, by [`Thing::to`].

use super::rattle_plate as plate;
use super::*;
use crate::kit::F;
use crate::rig::Spot;
use crate::score::{Deed, Ease, Voice};
use crate::stuff as S;
use glam::Quat;

pub const MAKE: Make = Make {
    id: "broker",
    name: "the broker",
    sort: Sort::Station,
    room: [4.6, 4.4, 4.4],
    options: &[
        Choice { id: "piece", name: "Piece by piece", about: "Each is held to the light, named, weighed, and given its number.", takes: takes::LOAD },
        Choice { id: "heap", name: "In a heap", about: "All of it into the riddle, and what it comes to by the pound.", takes: takes::LOAD },
        Choice { id: "aloud", name: "Read aloud", about: "Whatever has writing on it is read out. Not always to the end.", takes: takes::LOAD },
        Choice { id: "whose", name: "Whose is this?", about: "It is held up before the whole row, and somebody has to say.", takes: takes::LOAD },
        Choice { id: "back", name: "Back upstairs", about: "The strings are cut, the numbers rubbed out, and all of it goes up again.", takes: takes::LOAD },
    ],
    build,
    habit,
    score,
    view: [2.0, 14.0, 6.0, 7.0],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Head, about: "next", temper: Temper::Any, text: "And what have we here?" },
];

/// Where each way out begins: the Store, the money box, the stove, the crate, the staff's shelf, up again.
const OUT: [[f32; 3]; 6] = [[-1.6, 2.6, 1.2], [-1.0, 1.0, 0.2], [1.1, 1.0, 0.2], [1.7, 1.6, 1.0], [-1.9, 1.5, 0.8], [0.9, 2.9, 1.3]];

fn build(k: &mut Bench, s: &Spec) {
    k.stand([0.0, 0.0, 0.9], [3.6, 1.0, 1.4], if s.house == 1 { S::PLATE_DARK } else { S::ENAMEL_GREEN }).panel(F::Sides, 0.10);
    k.stand([0.0, 1.0, 1.4], [3.0, 2.2, 0.4], S::PLATE_DARK);
    k.block([0.0, 0.0, 1.0], [3.7, 2.6, 1.7]);
    super::throat::throat_in(k, 0, [0.0, 1.62, 0.55], true, s.house);
    k.tube([0.0, 0.98, 0.55], [0.0, 1.50, 0.55], 0.07, 8, S::IRON);
    k.socket("in.1", [-plate::BELT[0], plate::BELT[1], plate::BELT[2]], [-1.0, 0.0, 0.0]);
    for (i, at) in OUT.into_iter().enumerate() { k.socket(&format!("out.{}", i + 1), at, [0.0, 1.0, 0.0]); }
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    throat::alive(rig, p, n, 0);
}
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let n = j.things.iter().rposition(|t| t.sort != 0).map_or(0, |i| i + 1);
    for i in 0..n { let x = 0.30 * i as f32; s.thing(rig.at("in.1").off([-x, 0.02, 0.0]), Quat::IDENTITY); }
    let mut t = 0.8;
    s.say(t, Voice::Head, "next");
    for i in (0..n).filter(|i| j.things[*i].sort != 0) {
        let to = if j.option == 4 { 6 } else { j.things[i].to.clamp(1, 6) };
        let q = s.lay(i as u8, t, 0.7, Spot::at([0.0, 1.45, -0.15]), Quat::IDENTITY, Ease::Soft, [0.0, 0.3, 0.0]);
        let q = s.lay(i as u8, q + 0.5, 0.7, rig.at(&format!("out.{to}")), Quat::IDENTITY, Ease::Soft, [0.0, 0.3, 0.0]);
        s.deed(q, Deed::Out(i as u8, to));
        s.size(i as u8, q, 0.05, 0.0, Ease::Line);
        t += 1.1;
        s.end(q + 0.3);
    }
    s.end(3.0);
    s.done()
}
