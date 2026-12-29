//! The four that go home with people: the one beside the door, the one on a post in the garden, the one at the back of a bench, the one on a shelf. One skeleton in four dresses: what holds a head, a hood over it
//! that was beaten out of two shoulders, and brackets for an arm or two, which are nobody's but theirs. The machine only says how such an arm moves (`hand.0`, `hand.1`); what one sees there is the real one.
//!
//! Their foot is where they stand or hang; they look to -z. What can happen to whoever is in one of them is what can happen in all machines that run on a head ([`super::throat`]).

use super::throat::{alive, awake, shared, throat_in, with_shared, Limb};
use super::*;
use crate::rig::Spot;
use crate::score::{Deed, Dof, Ease};
use crate::stuff as S;

const fn one(id: &'static str, name: &'static str, about: &'static str) -> Choice {
    Choice { id, name, about, takes: takes::HEAD }
}
/// Which of the four.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind { Door, Garden, Bench, Shelf }

pub const DOORWARD: Make = Make {
    id: "doorward",
    name: "the doorward",
    sort: Sort::Head,
    room: [0.60, 0.35, 0.90],
    options: with_shared![
        one("answer", "Ring", "The flap goes up, and she looks at you."),
        one("nobody", "Ring, and nobody comes", "She listens for longer than she need."),
        one("refuse", "Not to you", "The flap comes down, and she says it through that."),
        one("lie", "Nobody, she has been told to say", "Three small things are not as they are otherwise."),
        one("friend", "Somebody she knows", "It is open before one has rung."),
        one("night", "At night", "A hand's breadth, and one eye."),
        Choice { id: "empty", name: "Ring, and it is empty", about: "It rings somewhere.", takes: takes::NOTHING },
        one("bolt", "She draws the bolt", "The hand turns, and the door gives."),
        one("holds", "She has him by the wrist", "The hand shuts on another. The flap goes up, and she calls."),
    ],
    build: |k, s| build(k, s, Kind::Door),
    habit: |r, s, p, n| habit(r, s, p, n, Kind::Door),
    score: |r, s, j| score(r, s, j, Kind::Door),
    view: [0.45, 20.0, 3.0, 2.2],
};
pub const NIGHTWATCH: Make = Make {
    id: "nightwatch",
    name: "the night watch",
    sort: Sort::Head,
    room: [0.50, 0.50, 2.00],
    options: with_shared![
        one("sees", "There is something", "The head stops in its round, and the hood tips back."),
        one("rings", "She rings", "Five pulls, and the last too hard."),
        one("still", "Another one has taken it up", "Two houses on. She listens."),
        one("dawn", "It is morning", "She goes on looking for a while."),
    ],
    build: |k, s| build(k, s, Kind::Garden),
    habit: |r, s, p, n| habit(r, s, p, n, Kind::Garden),
    score: |r, s, j| score(r, s, j, Kind::Garden),
    view: [1.2, 20.0, 4.0, 3.6],
};
pub const JOURNEYMAN: Make = Make {
    id: "journeyman",
    name: "the journeyman",
    sort: Sort::Head,
    room: [1.60, 0.75, 1.50],
    options: with_shared![
        one("takes", "Give it here", "Both hands come over the bench for it."),
        one("turns", "She looks at it", "Held to the light, this way and that."),
        one("refuses", "Not with that", "Back over the edge."),
        one("keeps", "She works alone", "The vice, a file, a breath."),
    ],
    build: |k, s| build(k, s, Kind::Bench),
    habit: |r, s, p, n| habit(r, s, p, n, Kind::Bench),
    score: |r, s, j| score(r, s, j, Kind::Bench),
    view: [0.8, 24.0, 8.0, 3.2],
};
pub const WIRELESS: Make = Make {
    id: "wireless",
    name: "the wireless",
    sort: Sort::Head,
    room: [0.62, 0.36, 0.48],
    options: with_shared![
        one("news", "The news", "At seven, at seven, and when one asks her."),
        one("hums", "She hums", "It is a little less quiet in the room."),
        one("knob", "Louder", "Her own hand comes round and turns it."),
        one("day", "One of her days", "The dial goes to one of eleven marks."),
        one("names", "Five past nine", "The lamp goes low, and she reads out who hangs there."),
    ],
    build: |k, s| build(k, s, Kind::Shelf),
    habit: |r, s, p, n| habit(r, s, p, n, Kind::Shelf),
    score: |r, s, j| score(r, s, j, Kind::Shelf),
    view: [0.25, 20.0, 6.0, 1.8],
};
pub const LINES: &[Line] = &[
    Line { who: crate::score::Voice::Head, about: "answer", temper: Temper::Any, text: "Who is it, and does anybody expect you?" },
];

fn neck(w: Kind) -> f32 {
    match w { Kind::Door => 0.42, Kind::Garden => 1.50, Kind::Bench => 1.00, Kind::Shelf => 0.13 }
}
fn build(k: &mut Bench, s: &Spec, w: Kind) {
    let y = neck(w);
    k.stand([0.0, 0.0, 0.12], [0.30, y - 0.10, 0.06], S::PLATE_DARK);
    k.cube([0.0, y - 0.13, 0.05], [0.24, 0.05, 0.20], S::BLACK_IRON);
    throat_in(k, 0, [0.0, y, 0.0], false, s.house);
    for i in 0..2 {
        let x = if i == 0 { 0.17 } else { -0.17 };
        k.part(&format!("hand.{i}"), [x, y - 0.12, 0.05], |k| { k.gut(&[(Vec3::ZERO, 0.025), (Vec3::new(0.0, -0.10, -0.06), 0.020)], 6, S::IRON); });
    }
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now, _: Kind) {
    alive(rig, p, n, 0);
}
/// What it does with the arm it has.
struct Arm(crate::kit::Id);
impl Limb for Arm {
    fn lies(&self, s: &mut Score, _: &Rig, life: f32, t: f32, long: f32) -> f32 {
        let v = -12.0 * life;
        if t <= 0.0 && long <= 0.0 { s.mine(self.0); s.set(self.0, Dof::RX, v); return t; }
        s.go(self.0, Dof::RX, t, long, v, Ease::Soft)
    }
    fn tries(&self, s: &mut Score, _: &Rig, t: f32, _: usize) -> f32 {
        let e = s.go(self.0, Dof::RX, t, 0.3, -40.0, Ease::Snap);
        s.go(self.0, Dof::RX, e, 0.4, 0.0, Ease::Soft)
    }
    fn at(&self, _: &Rig) -> Spot { Spot::On(self.0, Vec3::new(0.0, -0.1, -0.06)) }
}
fn score(rig: &Rig, sp: &Spec, j: &Job, _: Kind) -> Score {
    let mut s = Score::new(rig, j.seed);
    let a = Arm(rig.bone("hand.1"));
    if shared(&mut s, rig, sp, j, &a) { return s.done(); }
    let t = if awake(j) { a.tries(&mut s, rig, 0.6, 0) } else { 1.0 };
    s.deed(t, Deed::Serve(0));
    s.end(t + 1.0);
    s.done()
}
