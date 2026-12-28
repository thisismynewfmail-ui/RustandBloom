//! The moon. A black disc that comes swinging out of the haze on three chains, with nine feelers of scrap iron hanging from its rim and an eye of copper in the middle of its underside; and what
//! lies on the floor stands up. When it goes away again it has a beard of arms and legs. (-47, on a bridge over the whole foundry; runs it: head, the Night Crane, in a shell under the crab,
//! high up, alone for too long: playful, bored, and a good shot.)
//!
//! Its origin is on the floor under the middle of its bridge, and there is its heap. The rails (`foundry::runway`) it brings itself; `Spec::long` is how wide the shaft is between which they lie.
//! `Job::at`: what it carries it to: the middle of the mouth of the furnace's crop, at the height of its rim. The hopper is higher up than its ropes go: for that there hangs a basket on a chain behind the
//! heap, that is drawn up through all the floors, and comes back empty.
//!
//! `in`: on to the heap, from above; `out.0`: the furnace's bell; `out.1`: the basket, for the hopper. (`Job::kind`: by which of them.) [`place`]: where the n-th of sixteen lies on the heap.
//! What it does (`Deed`): `grab`: `Serve(0)`, and `Out(0, kind)` or `Pass(kind)`; `one`: `Wipe(.01)`, `Serve(1)`, `Pass(kind)`; `sweep`: `Serve(2)`; `shake`: `Serve(3)`, `Keep`; `keep`:
//! `Wipe(.01)`, `Serve(4)`, `Keep`.

use super::foundry::*;
use super::*;
use crate::body::{Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::rig::{Cord, Join, Spot};
use crate::score::{Deed, Dof, Ease, Fx, Voice, What, BEAT};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const MAKE: Make = Make {
    id: "magnet",
    name: "the moon",
    sort: Sort::Station,
    room: [9.0, 4.0, 13.0],
    options: &[
        Choice { id: "grab", name: "Grab", about: "Heap to bell.", takes: takes::LIMB | takes::CUBE | takes::LOAD },
        Choice { id: "one", name: "One of them", about: "By the back, out of a heap.", takes: takes::BODY | takes::TRUNK | takes::CUBE },
        Choice { id: "sweep", name: "Sweep", about: "Low over the floor: nails and fingers.", takes: takes::NOTHING },
        Choice { id: "shake", name: "Shake", about: "Current on and off, ten times.", takes: takes::LIMB | takes::LOAD },
        Choice { id: "keep", name: "Keep", about: "Left up there for the shift.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [3.6, 24.0, 5.0, 13.5],
};

const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Voice::Head, "grab", Temper::Any, "Up you come. All of you. Don't push."),
    l(Voice::Head, "grab", Temper::Keen, "Watch this. No, really, watch."),
    l(Voice::Head, "grab", Temper::Sour, "Heap to bell. Bell to heap. I could do it asleep, and I do."),
    l(Voice::Head, "bell", Temper::Any, "Mind the step."),
    l(Voice::Head, "bell", Temper::Fond, "There. Straight in the middle. Nobody ever claps."),
    l(Voice::Head, "hopper", Temper::Any, "Lid up, please."),
    l(Voice::Head, "sweep", Temper::Any, "Nails and fingers. Hold on to what is yours."),
    l(Voice::Head, "sweep", Temper::Sour, "Every night the floor. Every night there is something on it."),
    l(Voice::Head, "found", Temper::Any, "A ring. There is a finger in it."),
    l(Voice::Head, "found", Temper::Fond, "Somebody's key. I have four hundred keys up here."),
    l(Voice::Head, "shake", Temper::Any, "And up. And down. And up."),
    l(Voice::Head, "shake", Temper::Exact, "What falls was loose. What does not was fastened to somebody."),
    l(Voice::Head, "dance", Temper::Any, "They do the legs all by themselves."),
    l(Voice::Head, "dance", Temper::Keen, "Again! Again!"),
    l(Voice::Head, "one", Temper::Any, "You. No, you, with the hair."),
    l(Voice::Head, "one", Temper::Fond, "I have been looking at you since Thursday."),
    l(Voice::Head, "one", Temper::Exact, "Forty-one kilos, and iron in the back. Hold still."),
    l(Voice::Head, "view", Temper::Any, "Look at that. The whole hall. People have paid to see less."),
    l(Voice::Head, "view", Temper::Fond, "Isn't it beautiful? You are the first I have shown it to today."),
    l(Voice::Head, "keep", Temper::Any, "You can stay up here with me. It is only lonely when it is quiet."),
    l(Voice::Head, "keep", Temper::Soft, "I will put you back. I always put them back. I only want to hear somebody."),
    l(Voice::Head, "talk", Temper::Any, "Say something. Anything. What was the weather like?"),
    l(Voice::Head, "back", Temper::Any, "There you are. Just as you lay."),
    l(Voice::Head, "let go", Temper::Any, "And off."),
    l(Voice::Head, "let go", Temper::Fond, "Goodbye. You were very light."),
    l(Voice::Head, "let go", Temper::Soft, "That is as low as the ropes go. I am sorry. It is the ropes."),
    l(Voice::Victim, "heap", Temper::Any, "Is somebody there? I am under the wheel."),
    l(Voice::Victim, "found", Temper::Any, "I have not moved. How did you know? I have not moved."),
    l(Voice::Victim, "found", Temper::Pleads, "There are others. There, beside me. Take the one beside me."),
    l(Voice::Victim, "found", Temper::Numb, "I thought that I had been put down for good."),
    l(Voice::Victim, "up", Temper::Any, "Something has me by the back."),
    l(Voice::Victim, "up", Temper::Talks, "Down. I mean up. What do I mean? The floor is the."),
    l(Voice::Victim, "up", Temper::Fights, "Let. Me. Off. Let. Me."),
    l(Voice::Victim, "carried", Temper::Any, "I was going to say something. It was ten seconds ago."),
    l(Voice::Victim, "carried", Temper::Talks, "There is the stove. There is the wheel. There we all are. Hello. Hello."),
    l(Voice::Victim, "carried", Temper::Pleads, "Please not off. Please not off."),
    l(Voice::Victim, "carried", Temper::Numb, "So one can fly. I had wondered."),
    l(Voice::Victim, "kept", Temper::Any, "It was raining. I think that it was raining. Ask me something else."),
    l(Voice::Victim, "kept", Temper::Talks, "My name was something with an L. I had it just now."),
    l(Voice::Victim, "over", Temper::Any, "Oh. It is that one."),
    l(Voice::Victim, "over", Temper::Pleads, "Don't switch it off. Whoever you are, don't switch it off."),
    l(Voice::Victim, "over", Temper::Proud, "Well? You have shown me. Now do it."),
    l(Voice::Victim, "over", Temper::Warns, "You down there! Keep away from the middle!"),
    l(Voice::Watcher, "hold on", Temper::Any, "Hold on to something wooden."),
    l(Voice::Watcher, "hold on", Temper::Talks, "My left hand has looked up ever since it came in."),
];

/// How far along the hall it goes, from its heap: before it hangs the breaking deck, behind it the ladle.
fn along(s: &Spec) -> [f32; 2] {
    if s.house == 1 { [-0.9, 6.7] } else { [-1.3, 8.0] }
}
/// The middle of the basket for the hopper, at its rim; and how far behind that its chain is.
fn basket(s: &Spec) -> P3 {
    if s.house == 1 { [2.0, 2.9, 3.2] } else { [2.6, 3.0, 3.5] }
}
const BEHIND: f32 = 1.62;
/// How high the ring hangs by itself from which the disc hangs, and the underside of the disc below that.
const REST: f32 = 6.30;
const FACE: f32 = -1.42;
/// How far out the disc goes; and its coil.
const R: f32 = 1.10;
/// The heap: how far out, how high.
const HEAP: [f32; 2] = [2.45, 1.05];
/// Pieces that leap; feelers, and links to each; hands that lie about in the heap.
const BITS: usize = 15;
const FEEL: usize = 9;
const LINKS: usize = 6;
const HANDS: usize = 5;

/// How high the heap is, so far from its middle.
fn heap(x: f32, z: f32) -> f32 {
    let r = (x * x + z * z).sqrt() / HEAP[0];
    HEAP[1] * (1.0 - r.min(1.0).powf(1.7)) + 0.10 * (x * 3.1).sin() * (z * 2.7).cos() * (1.0 - r).max(0.0)
}
/// Where the i-th piece lies on it, and how it is turned.
fn lies(i: usize) -> (Vec3, Quat) {
    let a = i as f32 * 2.399;
    let r = 1.45 * ((i as f32 + 0.6) / BITS as f32).sqrt();
    let (x, z) = (a.sin() * r, a.cos() * r);
    (Vec3::new(x, heap(x, z) + 0.12, z), Quat::from_rotation_y(i as f32 * 1.7) * Quat::from_rotation_x(FRAC_PI_2 + 0.35 * (i as f32 * 2.1).sin()))
}
/// Where the i-th piece hangs on the disc, from its middle, and how: along the lines, as filings do.
fn hangs(i: usize) -> (Vec3, Quat) {
    let a = i as f32 * 2.399 + 0.7;
    let r = 0.16 + 0.80 * ((i as f32 + 0.5) / BITS as f32).sqrt();
    let lean = 0.55 * (r - 0.45);
    // (as far down as it reaches up)
    let up = match i % 5 { 0 => 0.32, 1 => 0.40, 2 => 0.05, 3 => [0.23, 0.10, 0.10][i / 5 % 3], _ => [0.03, 0.15, 0.15][i / 5 % 3] };
    (Vec3::new(a.sin() * r, FACE - up, a.cos() * r), Quat::from_axis_angle(Vec3::new(a.cos(), 0.0, -a.sin()), -lean) * Quat::from_rotation_y(i as f32 * 1.1))
}
/// The n-th of its sixteen places: on the heap, in the station's own room, looking to -z. Whoever lies there lies on their back.
pub fn place(_: &Spec, n: u16) -> Affine3A {
    let a = n as f32 * 2.399 + 1.2;
    let r = 1.9 * ((n as f32 + 0.8) / 16.0).sqrt();
    let (x, z) = (a.sin() * r, a.cos() * r);
    Affine3A::from_rotation_translation(Quat::from_rotation_y(a) * on_their_back(18.0), Vec3::new(x, heap(x, z) + 0.12, z))
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let gut = if black { S::HOSE } else { S::GULLET };
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let high = rails(s);
    let rest = REST.min(high + DRUM - 1.6);
    if black { runway(k, s, -2.4, 5.0, &[-0.9, 2.1, 4.5]); } else { runway(k, s, -2.9, 5.5, &[-1.1, 3.0]); }
    // ------------------------------------------------------------------ the heap: what jaws and blades have left, and a few hands in it
    let rings: Vec<Vec<Vec3>> = (0..6).map(|i| { let q = i as f32 / 5.0; let r = HEAP[0] * (1.0 - q); (0..15).map(|j| { let a = (j as f32 + 0.5) / 15.0 * TAU; let r = (r * (1.0 + 0.10 * (a * 3.0 + q * 4.0).sin())).max(0.02); let (x, z) = (a.sin() * r, a.cos() * r); v(x, if i == 0 { 0.0 } else { heap(x, z) }, z) }).collect() }).collect();
    k.skin(&rings, [false, false], S::RUSTED.weave(crate::paint::Weave::Nest).lit(0.8));
    for i in 0..26 {
        let a = i as f32 * 2.399 + 0.4;
        let r = 0.25 + 2.15 * (i as f32 / 26.0).sqrt();
        let (x, z) = (a.sin() * r, a.cos() * r);
        k.within(Affine3A::from_rotation_translation(Quat::from_rotation_y(i as f32 * 1.3) * Quat::from_rotation_x(1.2 + 0.7 * (i as f32).sin()), v(x, heap(x, z) - 0.02, z)), |k| scrap(k, [0, 2, 5, 8, 1, 4, 2, 6, 5, 3][i % 10]));
    }
    // (hands: what they were on is somewhere under them. When there is current they lift their fingers)
    for i in 0..HANDS {
        let a = i as f32 * 2.399 + 2.0;
        let r = 1.0 + 0.24 * i as f32;
        let (x, z) = (a.sin() * r, a.cos() * r);
        k.within(Affine3A::from_rotation_translation(Quat::from_rotation_y(a + 0.6) * Quat::from_rotation_x(-0.5 - 0.15 * (i % 3) as f32), v(x, heap(x, z) + 0.02, z)), |k| {
            let m = [S::SHELL, S::WARNING, S::SHELL, S::ENAMEL_GREEN, S::SHELL][i];
            k.gut(&[(v(0.0, -0.22, 0.0), 0.046), (v(0.0, 0.02, 0.0), 0.040), (v(0.0, 0.17, 0.0), 0.030)], 6, m);
            k.cube([0.0, 0.21, 0.0], [0.080, 0.085, 0.034], S::RUBBER);
            k.part(&format!("fing{i}"), [0.0, 0.25, 0.0], |k| { for x in [-0.030f32, -0.010, 0.010, 0.030] { k.gut(&[(v(x, 0.0, 0.0), 0.0105), (v(x * 1.15, 0.045, -0.012), 0.010), (v(x * 1.2, 0.085, -0.040), 0.007)], 4, S::RUBBER); } });
        });
    }
    k.block([0.0, 0.0, 0.0], [4.2, 0.9, 4.2]);
    // ------------------------------------------------------------------ the crane; and under its crab a shell with somebody in it, and a lamp to read by
    let (crab, hoist) = crane(k, s, rest, 0.80, |k| {
        k.both(|k| { k.gut(&[(v(0.55, 1.20, -0.75), 0.09), (v(0.58, 1.40, -1.40), 0.085), (v(0.50, 0.95, -1.95), 0.075), (v(0.36, 0.42, -2.02), 0.06)], 7, bone); });
        // (half a shell, open in front and below: ribs of a small boat, that somebody has turned over)
        let ring = |z: f32, w: f32, h: f32, y: f32| -> Vec<Vec3> { (0..=8).map(|i| { let a = (i as f32 / 8.0 - 0.5) * 3.7; v(a.sin() * w, y + a.cos() * h, z) }).collect() };
        let (a, b, c) = (ring(-2.42, 0.50, 0.46, -0.16), ring(-2.02, 0.52, 0.50, -0.16), ring(-1.68, 0.34, 0.34, -0.20));
        for (p, q) in [(&a, &b), (&b, &c)] { for i in 0..8 { let m = (p[i] + q[i + 1]) * 0.5 - v(0.0, -0.18, -2.05); k.quad([p[i + 1], p[i], q[i], q[i + 1]], Some(m), S::PLATE_DARK); k.quad([q[i + 1], q[i], p[i], p[i + 1]].map(|c| c - m.normalize_or(Vec3::Y) * 0.02), Some(-m), S::BLACK_IRON); } }
        k.gut(&a.iter().map(|p| (*p, 0.045)).collect::<Vec<_>>(), 6, bone);
        k.lathe([0.0, -0.18, -1.70], [0.0, 0.0, 1.0], &[[0.36, 0.0], [0.30, 0.05], [0.0, 0.07]], 10, S::BLACK_IRON);
        k.gut(&[(v(0.0, 0.10, -1.72), 0.10), (v(0.0, -0.40, -1.80), 0.10), (v(0.0, -0.52, -2.02), 0.085)], 8, gut);
        k.part_r("driver", [0.0, -0.36, -2.10], [-30.0, 0.0, 0.0], |k| { throat::throat_in(k, 0, [0.0; 3], true, s.house); });
        k.tube([0.40, -0.10, -2.34], [0.30, -0.34, -2.62], 0.018, 5, S::BRASS);
        k.part("glow.driver", [0.30, -0.36, -2.64], |k| { k.lathe([0.0, 0.05, 0.0], [0.0, -1.0, 0.0], &[[0.03, 0.0], [0.09, 0.07], [0.09, 0.09]], 8, S::ENAMEL_GREEN); k.lamp([0.0, -0.04, 0.0], [1.0, 0.74, 0.40], 2.2); });
    }, |k| {
        // ------------------------------------------------------------------ a ring with three chains, and on them the disc
        k.lathe([0.0, 0.10, 0.0], [0.0, -1.0, 0.0], &[[0.10, 0.0], [0.17, 0.06], [0.17, 0.18], [0.10, 0.24]], 9, S::IRON);
        k.part("disc", [0.0, 0.0, 0.0], |k| {
            let y = FACE;
            k.lathe([0.0, y, 0.0], [0.0, 1.0, 0.0], &[[0.40, 0.04], [0.98, 0.04], [1.02, 0.0], [R, 0.05], [R, 0.30], [0.96, 0.42], [0.42, 0.56], [0.30, 0.62], [0.26, 0.80], [0.0, 0.84]], 20, S::PLATE_DARK.rust(0.18, 11.0));
            k.lathe([0.0, y + 0.02, 0.0], [0.0, 1.0, 0.0], &[[0.46, 0.0], [0.50, -0.05], [0.82, -0.05], [0.86, 0.0]], 18, S::COIL);
            // (nine ribs over the top of it, like the underside of something that grows in cellars)
            k.ring([0.0, y, 0.0], 9, 0.0, |k, _| { k.gut(&[(v(0.0, 0.10, -1.13), 0.045), (v(0.0, 0.38, -1.06), 0.060), (v(0.0, 0.56, -0.62), 0.052), (v(0.0, 0.72, -0.28), 0.040)], 6, bone); });
            k.ring([0.0, y, 0.0], 3, 0.0, |k, _| { k.tube([-0.06, 0.52, -0.80], [0.06, 0.52, -0.80], 0.05, 7, S::STEEL); });
            // (a lantern that somebody has hung in its chains, so that the others see where it is)
            k.part("lantern", [0.0, -0.52, -0.50], |k| {
                k.tube([0.0, 0.26, 0.0], [0.0, 0.10, 0.0], 0.012, 4, S::IRON);
                k.lathe([0.0, 0.10, 0.0], [0.0, -1.0, 0.0], &[[0.02, 0.0], [0.09, 0.05], [0.09, 0.07]], 8, S::IRON);
                k.tube([0.0, 0.03, 0.0], [0.0, -0.11, 0.0], 0.055, 8, S::LAMP_AMBER);
                k.tube([0.0, -0.11, 0.0], [0.0, -0.14, 0.0], 0.085, 8, S::IRON);
                k.lamp([0.0, -0.04, -0.07], [1.0, 0.60, 0.26], 4.6);
            });
            // lamps round the rim, that look down
            k.ring([0.0, y, 0.0], 8, 0.0, |k, _| { k.cube([0.0, -0.005, -0.95], [0.10, 0.03, 0.06], S::IRON); });
            k.part("ringlight", [0.0, y, 0.0], |k| { k.ring([0.0; 3], 8, 0.0, |k, _| { k.cube([0.0, -0.028, -0.95], [0.075, 0.018, 0.045], S::LAMP_COLD); }); k.lamp([0.0, -0.07, -0.96], [0.52, 0.72, 0.92], 6.0); });
            // ---- the eye: a boss, two lids that do not quite shut
            k.lathe([0.0, y + 0.05, 0.0], [0.0, -1.0, 0.0], &[[0.42, 0.0], [0.40, 0.06], [0.30, 0.09]], 14, bone);
            k.part("iris", [0.0, y - 0.045, 0.0], |k| { k.lathe([0.0; 3], [0.0, -1.0, 0.0], &[[0.25, 0.0], [0.20, 0.06], [0.0, 0.09]], 12, S::GLASS); k.lathe([0.0, -0.055, 0.0], [0.0, -1.0, 0.0], &[[0.10, 0.0], [0.07, 0.05], [0.0, 0.055]], 9, S::ARC); k.lamp([0.0, -0.13, 0.0], [0.50, 0.66, 0.90], 1.6); });
            for (n, x) in [("lidA", 1.0f32), ("lidB", -1.0)] {
                k.part(n, [0.0, y - 0.03, 0.0], |k| {
                    const A: usize = 6;
                    let q = |i: usize, j: usize| { let (a, b) = ((i as f32 / A as f32 - 0.5) * 2.9, j as f32 / 2.0 * 1.45); v(a.sin() * b.cos() * 0.31, -a.cos() * b.cos() * 0.22, x * b.sin() * 0.31) };
                    for j in 0..2 { for i in 0..A { let c = [q(i + 1, j + 1), q(i + 1, j), q(i, j), q(i, j + 1)]; let mid = (c[0] + c[1] + c[2] + c[3]) * 0.25; k.quad(c, Some(mid), S::BLACK_IRON); k.quad([c[3], c[2], c[1], c[0]].map(|c| c * 0.97), Some(-mid), S::BLACK_IRON); } }
                    k.gut(&(0..=A).map(|i| (q(i, 0), 0.020)).collect::<Vec<_>>(), 5, bone);
                });
            }
            // where its feelers end
            for i in 0..FEEL { let a = i as f32 / FEEL as f32 * TAU + 0.2; k.bone(&format!("tip{i}"), [a.sin() * 1.02, y - 1.10, a.cos() * 1.02]); }
            // ---- what is on it when there is current: the same pieces that lay on the heap a moment ago
            for i in 0..BITS { let (p, q) = hangs(i); let b = k.bone(&format!("held{i}"), p.into()); k.on(b, |k| k.within(Affine3A::from_quat(q), |k| bit(k, i))); }
        });
    });
    let disc = k.bones.iter().position(|b| b.name == "disc").unwrap_or(0) as Id;
    let tip = |k: &Bench, i: usize| k.bones.iter().position(|b| b.name == format!("tip{i}")).unwrap_or(0) as Id;
    // ------------------------------------------------------------------ ropes, three chains, a hose with the current in it
    for (i, x) in [-0.16f32, 0.16].into_iter().enumerate() { k.cable(&format!("rope{i}"), (crab, [x * 1.4, DRUM + 0.18, 0.0]), (hoist, [x * 0.5, 0.06, 0.0]), high + DRUM - rest, 0.034, S::BLACK_IRON); taut(k); }
    for i in 0..3 { let a = i as f32 / 3.0 * TAU; k.chain(&format!("fall{i}"), (hoist, [-a.sin() * 0.14, -0.10, -a.cos() * 0.14]), (disc, [-a.sin() * 0.80, FACE + 0.56, -a.cos() * 0.80]), 1.05, 0.085, S::IRON); taut(k); }
    slack(k, "current", (crab, [0.46, 1.05, 0.30], [0.6, -0.8, 0.2]), (disc, [0.18, FACE + 0.78, 0.0], [0.8, 0.7, 0.2]), (high + DRUM - rest) + 1.9, 0.048, 22, S::HOSE);
    let bridge = k.bones.iter().position(|b| b.name == "bridge").unwrap_or(0) as Id;
    let h = apart(s);
    slack(k, "feed", (bridge, [0.4 - h, 0.72, 1.17], [0.6, -0.8, 0.0]), (crab, [-0.70, 1.20, 0.95], [-0.6, -0.5, 0.2]), h * 1.70, 0.050, 20, S::HOSE);
    // ------------------------------------------------------------------ nine feelers: whatever was at hand, one thing hooked into the next
    for i in 0..FEEL {
        let a = i as f32 / FEEL as f32 * TAU + 0.2;
        let t = tip(k, i);
        let links: Vec<Id> = (0..LINKS).map(|j| { let b = k.free_bone(format!("feel{i}.{j}")); k.on(b, |k| link(k, i * 5 + j * 3, j)); b }).collect();
        k.joins.push(Join::Cord(Cord { links, a: (disc, v(a.sin() * 1.05, FACE + 0.06, a.cos() * 1.05), v(a.sin() * 0.5, -0.9, a.cos() * 0.5)), b: (t, Vec3::ZERO, Vec3::Y), long: 1.16, stiff: 0.7, hang: 0.3, chain: true, live: 0.010 }));
    }
    // ------------------------------------------------------------------ the basket for the hopper: somebody's ribs, set in a hoop; a bent bone holds it out from the side; and a chain, that comes out of
    // the dark and goes up into it
    let c = basket(s);
    let top = k.bone("skip.top", [c[0], c[1] + 12.6, c[2] + BEHIND]);
    let skip = k.part("skip", c, |k| {
        for (y, r) in [(0.0f32, 0.98f32), (-0.52, 0.86)] { shell(k, [0.0, y - 0.05, 0.0], &[[r - 0.03, 0.0], [r + 0.03, 0.0], [r + 0.03, 0.09], [r - 0.03, 0.09], [r - 0.03, 0.0]], 16, S::BLACK_IRON); }
        k.lathe([0.0, -1.06, 0.0], [0.0, 1.0, 0.0], &[[0.0, 0.0], [0.46, 0.0], [0.56, 0.06], [0.0, 0.05]], 12, S::PLATE_RUST);
        k.ring([0.0; 3], 11, 0.0, |k, i| { if i == 4 { return; } k.gut(&[(v(0.0, 0.10 + 0.05 * (i % 3) as f32, -0.98), 0.028), (v(0.0, -0.20, -1.00), 0.045), (v(0.0, -0.66, -0.86), 0.050), (v(0.0, -0.98, -0.52), 0.042), (v(0.0, -1.04, -0.20), 0.030)], 6, bone); });
        // (a net in it, for what is small)
        shell(k, [0.0, -1.0, 0.0], &[[0.50, 0.02], [0.80, 0.40], [0.90, 0.80]], 11, S::GRATE);
        k.gut(&[(v(0.0, 1.90, BEHIND), 0.05), (v(0.0, 1.35, BEHIND + 0.05), 0.085), (v(0.0, 0.40, BEHIND - 0.03), 0.095), (v(0.0, -0.55, 1.32), 0.10), (v(0.0, -1.16, 0.66), 0.085), (v(0.0, -1.14, 0.05), 0.065)], 8, bone);
        k.tendons([0.0, 1.10, BEHIND - 0.03], [-0.62, 0.02, 0.76], [0.62, 0.02, 0.76], 4, 0.022, S::SINEW_DARK);
        k.tube([0.0, 1.86, BEHIND], [0.0, 2.02, BEHIND], 0.065, 8, S::STEEL);
        k.cube([0.0, -0.30, -1.02], [0.30, 0.20, 0.03], S::ENAMEL_RED).sign(F::Front, "UP", 1, 0xD8D0BC);
        // what lies in it when it has been filled
        k.part("skip.load", [0.0, -0.98, 0.0], |k| {
            let rings: Vec<Vec<Vec3>> = (0..5).map(|i| { let q = i as f32 / 4.0; (0..11).map(|j| { let a = j as f32 / 11.0 * TAU; let r = (0.80 - 0.22 * (1.0 - q)) * (1.0 - q * q) * (1.0 + 0.10 * (a * 3.0 + q * 5.0).sin()) + 0.02; v(a.sin() * r, 0.10 + 0.62 * q + 0.05 * (a * 2.0).cos(), a.cos() * r) }).collect() }).collect();
            k.skin(&rings, [false, false], S::RUSTED.weave(crate::paint::Weave::Nest).lit(0.9));
            for i in 0..4 { let a = i as f32 * 1.7; k.within(Affine3A::from_rotation_translation(Quat::from_rotation_y(a) * Quat::from_rotation_x(1.1 + 0.3 * i as f32), v(a.sin() * 0.36, 0.52, a.cos() * 0.36)), |k| scrap(k, [3, 0, 7, 5][i])); }
        });
    });
    k.chain("skip.chain", (top, [0.0; 3]), (skip, [0.0, 2.0, BEHIND]), 10.8, 0.115, S::IRON);
    taut(k);
    // ------------------------------------------------------------------ and the pieces themselves, as they lie on the heap
    for i in 0..BITS { let (p, q) = lies(i); let b = k.bone(&format!("bit{i}"), p.into()); k.on(b, |k| k.within(Affine3A::from_quat(q), |k| bit(k, i))); }
    k.socket("in", [0.0, HEAP[1] + 0.4, 0.0], [0.0, -1.0, 0.0]);
    k.socket("out.0", [0.0, REST + FACE - 1.4, 0.0], [0.0, -1.0, 0.0]);
    k.socket("out.1", [c[0], c[1], c[2]], [0.0, -1.0, 0.0]);
}
/// A piece that leaps: six in fifteen were an arm or a leg of somebody. About its own middle, along y.
fn bit(k: &mut Bench, i: usize) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    match i % 5 {
        // an arm, with a hand on it
        0 => {
            let m = [S::SHELL, S::WARNING, S::ENAMEL][i / 5 % 3];
            k.gut(&[(v(0.0, 0.30, 0.0), 0.050), (v(0.0, 0.10, 0.01), 0.043)], 6, m);
            k.tube([-0.045, 0.065, 0.0], [0.045, 0.065, 0.0], 0.038, 7, S::BLACK_IRON);
            k.gut(&[(v(0.0, 0.04, 0.0), 0.040), (v(0.0, -0.16, -0.03), 0.032)], 6, m);
            k.cube([0.0, -0.21, -0.035], [0.075, 0.085, 0.034], S::RUBBER);
            for x in [-0.028f32, -0.009, 0.010, 0.029] { k.gut(&[(v(x, -0.25, -0.035), 0.010), (v(x * 1.2, -0.30, -0.055), 0.009), (v(x * 1.3, -0.33, -0.090), 0.006)], 4, S::RUBBER); }
        }
        // a leg
        1 => {
            let m = [S::SHELL, S::ENAMEL_GREEN, S::SHELL][i / 5 % 3];
            k.gut(&[(v(0.0, 0.36, 0.0), 0.070), (v(0.0, 0.08, 0.0), 0.052)], 6, m);
            k.tube([-0.055, 0.04, 0.0], [0.055, 0.04, 0.0], 0.048, 7, S::BLACK_IRON);
            k.gut(&[(v(0.0, 0.0, 0.0), 0.050), (v(0.0, -0.26, 0.02), 0.038)], 6, m);
            k.loft(&[([0.0, -0.30, 0.06], [0.075, 0.06], 2.8), ([0.0, -0.315, -0.04], [0.095, 0.075], 2.8), ([0.0, -0.325, -0.15], [0.080, 0.045], 2.6)], [0.0, 0.0, -1.0], 7, S::RUBBER);
        }
        2 => scrap(k, 5),
        3 => scrap(k, [1, 6, 8][i / 5 % 3]),
        _ => scrap(k, [0, 2, 4][i / 5 % 3]),
    }
}
/// One link of a feeler, along y, about 19 cm: a nut, a key, a wheel, a hook, a link of chain. Towards its end they are smaller, and the last is sharp.
fn link(k: &mut Bench, i: usize, j: usize) {
    let g = 1.0 - 0.09 * j as f32;
    if j + 1 == LINKS { k.gut(&[(Vec3::new(0.0, 0.12, 0.0), 0.026), (Vec3::new(0.0, 0.0, 0.012), 0.022), (Vec3::new(0.0, -0.12, 0.0), 0.004)], 5, S::STEEL); return; }
    match i % 6 {
        0 => { for x in [-0.036f32, 0.036] { k.beam([x * g, -0.10, 0.0], [x * g, 0.10, 0.0], 0.022, 0.022, S::IRON); } for y in [-0.10f32, 0.10] { k.beam([-0.045 * g, y, 0.0], [0.045 * g, y, 0.0], 0.022, 0.022, S::IRON); } }
        1 => { k.tube([0.0, 0.0, -0.018], [0.0, 0.0, 0.018], 0.062 * g, 6, S::STEEL); k.beam([0.0, -0.11, 0.0], [0.0, 0.11, 0.0], 0.016, 0.016, S::IRON); }
        2 => { k.beam([0.0, -0.10, 0.0], [0.0, 0.10, 0.0], 0.028, 0.012, S::STEEL); for y in [-0.085f32, 0.085] { k.tube([0.0, y, -0.012], [0.0, y, 0.012], 0.034 * g, 6, S::STEEL); } }
        3 => { k.gear([0.0; 3], [0.0, 0.0, 1.0], 0.075 * g, 8, 0.018, 0.020, S::RUSTED); k.beam([0.0, -0.11, 0.0], [0.0, 0.11, 0.0], 0.014, 0.014, S::IRON); }
        4 => { k.tube([0.0, -0.10, 0.0], [0.0, 0.10, 0.0], 0.030 * g, 6, S::COPPER_PIPE); }
        _ => { k.gut(&[(Vec3::new(0.0, 0.11, 0.0), 0.014), (Vec3::new(0.03 * g, 0.03, 0.0), 0.017), (Vec3::new(-0.02 * g, -0.06, 0.0), 0.015), (Vec3::new(0.02 * g, -0.11, 0.0), 0.010)], 5, S::BLACK_IRON); }
    }
}

struct Parts {
    c: Crane, disc: Id, lids: [Id; 2], tips: [Id; FEEL], held: [Id; BITS], bits: [Id; BITS], fing: [Id; HANDS], driver: Id, skip: Id, load: Id,
    eye: usize, ring: usize, read: usize, lantern: usize,
    /// how high the ring hangs when it is at rest, and how high it can be drawn
    rest: f32, most: f32,
}
impl Parts {
    fn of(rig: &Rig, s: &Spec) -> Parts {
        let b = |n: &str| rig.bone(n);
        fn row<const N: usize>(rig: &Rig, n: &str) -> [Id; N] { std::array::from_fn(|i| rig.bone(&format!("{n}{i}"))) }
        let high = rails(s);
        Parts {
            c: Crane::of(rig), disc: b("disc"), lids: [b("lidA"), b("lidB")], tips: row(rig, "tip"), held: row(rig, "held"), bits: row(rig, "bit"), fing: row(rig, "fing"), driver: b("driver"), skip: b("skip"), load: b("skip.load"),
            eye: lamp_on(rig, "iris"), ring: lamp_on(rig, "ringlight"), read: lamp_on(rig, "glow.driver"), lantern: lamp_on(rig, "lantern"), rest: REST.min(high + DRUM - 1.6), most: high + DRUM - 1.0,
        }
    }
}

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let q = Parts::of(rig, sp);
    let (s, c) = (n.seed as u64, n.clock);
    throat::alive(rig, p, n, 0);
    // (it lets go of its own business as a job begins, and takes it up again a while after)
    let own = (1.0 - n.t.map_or(0.0, |t| ease(t / 1.6))) * if n.clocks.empty >= 0.0 { ease(n.clocks.empty / 4.0) } else { 1.0 };
    let near = since(n.clocks.near, 2.6, 4.0) * own;
    let (far, [za, zb]) = (reach(sp), along(sp));
    // ---- three times in five it has a game of its own (`plays`): then it goes where that is, and everything else has to wait
    let (i, u) = turn_of(n);
    let game = game(s, i);
    let b = if game.is_some() { ease(u / 2.6) * (1.0 - ease((u - ACT + 2.8) / 2.6)) * (1.0 - near) } else { 0.0 };
    // ---- by itself it goes about over its heap, in large slow rings, and lets itself sway, to feel how long that takes
    let a = n.run * 0.13;
    let roam = Vec3::new(1.25 * a.sin() + 0.5 * stir(n.run * 0.07, s), 0.0, 1.05 * (a * 1.31).cos() + 0.4 * stir(n.run * 0.08, s ^ 1));
    // ---- and then somebody has come, and without a sound it is over them
    let you = n.eyes.map_or(Vec3::ZERO, |e| Vec3::new(e.x.clamp(-far, far), e.y, e.z.clamp(za, zb)));
    let roam = Vec3::new(roam.x, 0.0, roam.z.clamp(za, zb));
    let at = game.map_or(roam, |k| roam.lerp(over(k).with_y(0.0), b)).lerp(you, near);
    p.slide(q.c.crab, Vec3::X * at.x * own);
    p.slide(q.c.bridge, Vec3::Z * at.z * own);
    // (down to an arm's length over their heads; the feelers go on from there)
    let low = (you.y + 1.62 - FACE - q.rest).clamp(-(q.rest - 2.6), 1.0);
    let bob = 0.22 * stir(n.run * 0.11, s ^ 2) - 0.5 * hump((n.run * 0.045).rem_euclid(1.0) * 10.0, 5.0, 2.0);
    let bob = bob + (q.hoist(stoops(u)) - bob) * b;
    p.slide(q.c.hoist, Vec3::Y * (bob * (1.0 - near) + low * near) * own);
    let sway = |k: f32, s1: u64| (1.5 * (c * 1.12 + k).sin() * (0.6 + 0.4 * stir(c * 0.05, s ^ s1))) * (1.0 - 0.6 * near) * (1.0 - 0.85 * b);
    p.turn(q.c.swing, Vec3::Z, sway(0.0, 3) * own);
    p.turn(q.c.swing, Vec3::X, sway(1.9, 4) * own);
    // the ropes twist, and untwist
    p.turn(q.disc, Vec3::Y, (26.0 * (c * 0.17).sin() + 8.0 * stir(c * 0.3, s ^ 5)) * (1.0 - 0.8 * near) * (1.0 - b));
    // ---- the eye: shut, but for a crack; for you it opens
    let blink = hump((c + s as f32 % 5.0).rem_euclid(8.3), 0.4, 0.3);
    let open = (5.0 + 3.0 * stir(c * 0.3, s ^ 6)) * (1.0 - blink) + 58.0 * near * (1.0 - blink);
    p.turn(q.lids[0], Vec3::X, open);
    p.turn(q.lids[1], Vec3::X, -open);
    p.lamp[q.eye] = 0.10 + 0.9 * near * (1.0 - blink);
    p.lamp[q.ring] = 0.42 + 0.03 * stir(c * 7.0, s ^ 7) + 0.55 * near;
    p.lamp[q.read] = 0.8;
    p.lamp[q.lantern] = 0.75 + 0.06 * stir(c * 4.0, s ^ 11);
    // ---- the basket hangs and turns a little
    let sway = Vec3::new(0.05 * stir(c * 0.21, s ^ 12), 0.0, 0.04 * stir(c * 0.19, s ^ 13));
    p.slide(q.skip, sway);
    p.turn(q.skip, Vec3::Z, 1.2 * stir(c * 0.26, s ^ 14));
    p.grow[q.load as usize] = Vec3::splat(GONE);
    // ---- the feelers comb the air under it, one after the other; and all of them are for you, if you are there
    for (i, t) in q.tips.into_iter().enumerate() {
        let k = s ^ (20 + i as u64);
        let a = i as f32 / FEEL as f32 * TAU + 0.2;
        let w = c * 0.9 - i as f32 * 0.7;
        let mut o = Vec3::new(0.10 * stir(c * 0.35, k) + 0.06 * w.sin() * a.cos(), 0.05 * w.cos() + 0.05, 0.10 * stir(c * 0.33, k ^ 3) - 0.06 * w.sin() * a.sin());
        // (from the rim inwards and down, to where the hands and the pockets are)
        let to = Vec3::new(-a.sin() * (0.62 + 0.10 * stir(c * 1.1, k ^ 5)), 0.02 + 0.10 * stir(c * 1.3, k ^ 7), -a.cos() * (0.62 + 0.10 * stir(c * 1.2, k ^ 9)));
        o = o.lerp(to, near);
        p.slide(t, o);
    }
    // ---- whoever sits up there looks where it is
    if let Some(e) = n.eyes { let x = (-(e.x - at.x)).atan2(-(e.z - at.z) + 2.1).to_degrees().clamp(-40.0, 40.0); p.turn(q.driver, Vec3::Y, x * near); }
    // ---- a bolt that it picks up, and lets fall, and picks up: it stands on end when the disc comes by low, and lies down again
    let b_ = b;
    for (i, b) in q.bits.into_iter().enumerate() { let (o, _) = lies(i); let d = (o - at).with_y(0.0).length(); let h = ease(1.0 - (d - 0.6) / 0.9) * hump((n.run * 0.045).rem_euclid(1.0) * 10.0, 5.0, 2.2) * (1.0 - near) * own * (1.0 - b_); p.slide(b, Vec3::Y * 0.10 * h); p.turn(b, Vec3::X, 38.0 * h * if i % 2 == 0 { 1.0 } else { -1.0 }); }
    for (i, b) in q.fing.into_iter().enumerate() { p.turn(b, Vec3::X, 6.0 * stir(c * 0.4, s ^ (60 + i as u64))); }
    for b in q.held { p.grow[b as usize] = Vec3::splat(GONE); }
    if near < 0.02 { idle::acts(rig, sp, p, n, "magnet", ACT, &|s2, i| plays(s2, &q, crate::station::magnet::game(s, i))); }
}
/// How long one of its rounds is; which round it is in, and how far into it (by the same clock as `idle::acts`).
const ACT: f32 = 16.0;
fn turn_of(n: &Now) -> (u64, f32) {
    let t = n.run + (n.seed % 97) as f32 * 1.7;
    ((t / ACT).floor().max(0.0) as u64, t.rem_euclid(ACT))
}
/// Which piece it plays with in that round, if it plays.
fn game(seed: u64, i: u64) -> Option<usize> {
    let k = crate::dice::mix(seed ^ i.wrapping_mul(0x9E37) ^ 0x6D00);
    (k % 5 < 3).then_some((k >> 8) as usize % BITS)
}
/// Over which place that is: not quite over the piece, so that it comes at a slant.
fn over(k: usize) -> Vec3 {
    let (o, _) = lies(k);
    Vec3::new(o.x * 0.75, 0.0, (o.z * 0.75).max(-0.8))
}
/// How high the underside of the disc is, so many seconds into a game: down to the heap, and up again with what it has.
fn stoops(u: f32) -> f32 {
    HEAP[1] + 0.75 + 1.35 * ease((u - 5.4) / 1.8)
}
/// By itself: it stops over a piece, calls it up, looks at it from all sides, and lets it fall. Or it only opens its eye once, and shuts it.
fn plays(s: &mut Score, q: &Parts, k: Option<usize>) {
    let under = Spot::On(q.disc, Vec3::new(0.0, FACE, 0.0));
    let eye = |s: &mut Score, t: f32, deg: f32, lit: f32, e: Ease| { for (l, x) in [(q.lids[0], 1.0f32), (q.lids[1], -1.0)] { s.go(l, Dof::RX, t, 0.3, deg * x, e); } s.lamp(q.eye, t, 0.12, lit); };
    for l in [q.eye, q.ring] { s.lamp(l, 0.0, 0.001, 1.0); }
    let Some(k) = k else {
        // (a feeler has got caught in its neighbour, and is shaken free)
        let t = s.dice.range(3.0, 7.0);
        let i = s.dice.below(FEEL);
        let b = q.tips[i];
        for u in 0..5 { let v = if u == 4 { 0.0 } else { 0.22 * if u % 2 == 0 { 1.0 } else { -1.0 } }; s.go(b, Dof::X, t + 0.22 * u as f32, 0.2, v, Ease::Snap); }
        s.sound(t + 0.5, "arm.mill.chain", under, 0.25, 1.3);
        eye(s, t + 1.6, 22.0, 4.0, Ease::Stalk);
        eye(s, t + 4.0, 0.0, 1.0, Ease::Soft);
        return;
    };
    let at = over(k);
    let low = stoops(0.0);
    s.mine(q.held[k]);
    s.set(q.held[k], Dof::Size, -1.0);
    let t = 3.3 + s.dice.range(0.0, 0.6);
    eye(s, t - 0.7, 26.0, 5.0, Ease::Stalk);
    s.sound(t, "arm.mill.magnet_on", under, 0.35, 1.15);
    s.lamp(q.ring, t, 0.1, 1.9);
    for b in q.fing { let t0 = t + 0.05 + s.dice.range(0.0, 0.2); s.go(b, Dof::RX, t0, 0.22, 34.0, Ease::Snap); s.go(b, Dof::RX, t0 + 2.4, 0.6, 0.0, Ease::Soft); }
    let on = q.leaps(s, k, t + 0.05, at.x, at.z, low);
    // (two of the feelers go over it: what is it? whose?)
    for u in 0..2 { let b = q.tips[(k * 3 + u * 4) % FEEL]; let a = ((k * 3 + u * 4) % FEEL) as f32 / FEEL as f32 * TAU + 0.2; for (d, v) in [(Dof::X, -a.sin() * 0.66), (Dof::Z, -a.cos() * 0.66), (Dof::Y, 0.36)] { s.go(b, d, on + 0.8 + 0.7 * u as f32, 1.1, v, Ease::Stalk); s.go(b, d, on + 5.0 + 0.3 * u as f32, 0.9, 0.0, Ease::Soft); } }
    let turn = s.dice.sign() * s.dice.range(90.0, 200.0);
    s.go(q.disc, Dof::RY, on + 2.0, 2.6, turn, Ease::Oil);
    // ---- nothing. It lets go of it
    let off = (on + 6.2 + s.dice.range(0.0, 0.9)).min(ACT - 4.6);
    s.go(q.disc, Dof::RY, off - 0.9, 0.7, turn - turn.signum() * 14.0, Ease::Hit);
    eye(s, off, 0.0, 1.0, Ease::Hit);
    s.lamp(q.ring, off, 0.1, 1.0);
    s.sound(off, "arm.mill.magnet_off", under, 0.35, 1.1);
    let (o, _) = lies(k);
    let down = q.falls(s, k, off + 0.12, stoops(ACT), heap(o.x, o.z) + 0.12, false);
    s.sound(down, "arm.mill.drop", Spot::At(o), 0.45, s.dice.clone().range(1.0, 1.4));
    s.go(q.disc, Dof::RY, off + 0.6, 3.4, 0.0, Ease::Oil);
}

// ------------------------------------------------------------------------------------------------ what it does

/// Something it has picked up: a piece of its own.
#[derive(Clone, Copy)]
struct Has { i: usize }

impl Parts {
    fn begins(&self, s: &mut Score) {
        for b in self.held.into_iter().chain(self.bits).chain(self.fing).chain(self.lids).chain([self.disc, self.load]) { s.mine(b); }
        s.set(self.load, Dof::Size, -1.0);
        for l in [self.eye, self.ring] { s.mine_lamp(l); }
        for b in self.held { s.set(b, Dof::Size, -1.0); }
        s.set(self.lids[0], Dof::RX, 5.0);
        s.set(self.lids[1], Dof::RX, -5.0);
        s.lamp(self.eye, 0.0, 0.001, 0.10);
        s.lamp(self.ring, 0.0, 0.001, 0.45);
    }
    /// So high over the floor is the underside of the disc when the hoist stands at `y`; and the other way round.
    fn hoist(&self, face: f32) -> f32 {
        face - FACE - self.rest
    }
    /// Current: the eye opens, the feelers stand out stiff, every loose thing under it feels it. Or it goes, and all is limp.
    fn current(&self, s: &mut Score, t: f32, on: bool, much: f32) {
        let at = Spot::On(self.disc, Vec3::new(0.0, FACE, 0.0));
        let v = if on { 46.0 * much } else { 5.0 };
        for (l, x) in [(self.lids[0], 1.0f32), (self.lids[1], -1.0)] { s.go(l, Dof::RX, t, if on { 0.14 } else { 0.35 }, v * x, if on { Ease::Snap } else { Ease::Hit }); }
        s.lamp(self.eye, t, 0.05, if on { 1.0 * much } else { 0.08 });
        s.lamp(self.ring, t, 0.10, if on { 0.95 } else { 0.45 });
        s.sound(t, if on { "arm.mill.magnet_on" } else { "arm.mill.magnet_off" }, at, 0.9 * much.max(0.5), 1.0);
        for (i, b) in self.tips.into_iter().enumerate() {
            let a = i as f32 / FEEL as f32 * TAU + 0.2;
            let t0 = t + if on { 0.02 * i as f32 } else { 0.03 * ((i * 4) % FEEL) as f32 };
            let far = if on { 0.20 * much } else { 0.0 };
            for (d, v) in [(Dof::X, a.sin() * far), (Dof::Z, a.cos() * far), (Dof::Y, if on { -0.06 } else { 0.0 })] { s.go(b, d, t0, if on { 0.12 } else { 0.7 }, v, if on { Ease::Snap } else { Ease::Soft }); }
        }
    }
    /// Every hand in the heap lifts its fingers, while there is current and it is over them.
    fn hands(&self, s: &mut Score, t: f32, end: f32) {
        for (i, b) in self.fing.into_iter().enumerate() { let t0 = t + 0.05 + 0.07 * i as f32; s.go(b, Dof::RX, t0, 0.22, 46.0, Ease::Snap); s.go(b, Dof::RX, end + 0.05 * i as f32, 0.5, 0.0, Ease::Soft); }
    }
    /// A piece leaps from the heap to the disc, that hangs over (`x`, `z`) with its underside at `face`: first it stands on end, then it is there.
    #[allow(clippy::too_many_arguments)]
    fn leaps(&self, s: &mut Score, i: usize, t: f32, x: f32, z: f32, face: f32) -> f32 {
        let (from, q0) = lies(i);
        let (to, q1) = hangs(i);
        let (a, b) = (self.bits[i], self.held[i]);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        // (on its end, trembling)
        s.go(a, Dof::Y, t, 0.16, 0.16, Ease::Snap);
        s.go(a, Dof::RX, t, 0.16, 62.0 * side, Ease::Snap);
        let up = t + 0.20 + 0.10 * ((i * 7) % 5) as f32 / 5.0;
        s.go(a, Dof::Size, up, 0.005, -1.0, Ease::Line);
        // (where it was, seen from the disc)
        let disc = Vec3::new(x, face - FACE, z);
        let o = from + Vec3::Y * 0.16 - disc - to;
        for (d, v) in [(Dof::X, o.x), (Dof::Y, o.y), (Dof::Z, o.z)] { s.go(b, d, up - 0.02, 0.01, v, Ease::Line); }
        let turn = (q0 * q1.inverse()).to_scaled_axis();
        s.go(b, Dof::RX, up - 0.02, 0.01, turn.x.to_degrees(), Ease::Line);
        s.go(b, Dof::RZ, up - 0.02, 0.01, turn.z.to_degrees(), Ease::Line);
        s.go(b, Dof::Size, up, 0.005, 0.0, Ease::Line);
        let long = 0.05 + 0.10 * o.length();
        for d in [Dof::X, Dof::Y, Dof::Z, Dof::RX, Dof::RZ] { s.go(b, d, up, long, 0.0, Ease::In); }
        s.sound(up + long, "arm.mill.set", Spot::On(b, Vec3::ZERO), s.dice.clone().range(0.25, 0.5), s.dice.clone().range(0.9, 1.8));
        s.dice.next();
        up + long
    }
    /// It falls, from a disc whose underside is at `face`, on to something at a height of `floor`; and is gone (into a mouth), or lies on the heap again.
    fn falls(&self, s: &mut Score, i: usize, t: f32, face: f32, floor: f32, gone: bool) -> f32 {
        let (o, _) = hangs(i);
        let far = (face - FACE + o.y - floor).max(0.2);
        let long = (2.0 * far / 9.81).sqrt();
        let b = self.held[i];
        s.go(b, Dof::Y, t, long, -far, Ease::Drop);
        let d = s.dice.range(-90.0, 90.0);
        s.go(b, Dof::RX, t, long, d, Ease::In);
        s.go(b, Dof::Size, t + long, 0.01, -1.0, Ease::Line);
        if !gone {
            let a = self.bits[i];
            for d in [Dof::Y, Dof::RX] { s.go(a, d, t + long - 0.01, 0.005, 0.0, Ease::Line); }
            s.go(a, Dof::Size, t + long, 0.005, 0.0, Ease::Line);
            s.go(a, Dof::Y, t + long + 0.01, 0.09, 0.10, Ease::Out);
            s.go(a, Dof::Y, t + long + 0.10, 0.10, 0.0, Ease::In);
        }
        t + long
    }
    /// What fell into the basket goes up with it through all the floors, for the hopper; and it comes back empty. `t`: when it was let go into it. Says when it is out of sight.
    fn hauls(&self, s: &mut Score, t: f32) -> f32 {
        let at = Spot::On(self.skip, Vec3::new(0.0, 1.5, BEHIND));
        // (it sinks under the load, and swings)
        s.go(self.load, Dof::Size, t - 0.06, 0.10, 0.0, Ease::Out);
        s.go(self.skip, Dof::Y, t, 0.16, -0.16, Ease::Out);
        s.go(self.skip, Dof::Y, t + 0.16, 0.7, -0.05, Ease::Snap);
        for (i, d) in [-6.0f32, 4.0, -2.6, 1.4, 0.0].into_iter().enumerate() { s.go(self.skip, Dof::RX, t + 0.55 * i as f32, 0.55, d, Ease::Soft); }
        s.sound(t, "arm.mill.taut", at, 0.7, 0.8);
        let up = t + 2.2 + s.dice.range(0.0, 0.8);
        s.sound(up, "arm.mill.hoist", at, 0.7, 1.0);
        s.hum(up, 5.0, "arm.on.mill.chainrun", at, 0.6, 0.9);
        let e = *s.dice.pick(&[Ease::Oil, Ease::In, Ease::Notch(7)]);
        let gone = s.go(self.skip, Dof::Y, up, 5.0, 11.4, e);
        let d = s.dice.sign() * s.dice.range(40.0, 130.0);
        s.go(self.skip, Dof::RY, up + 0.4, 4.6, d, Ease::Soft);
        s.go(self.load, Dof::Size, gone + 0.2, 0.02, -1.0, Ease::Line);
        s.go(self.skip, Dof::RY, gone + 2.4, 5.0, 0.0, Ease::Soft);
        s.hum(gone + 2.2, 5.6, "arm.on.mill.chainrun", at, 0.4, 1.25);
        s.go(self.skip, Dof::Y, gone + 2.2, 5.6, 0.0, Ease::Oil);
        s.end(gone + 8.0);
        gone
    }
    /// And at the end it hangs over its heap again, as it did.
    fn home(&self, s: &mut Score, t: f32, speed: f32) -> f32 {
        let t = self.c.goes(s, t, 0.0, 0.0, speed, Ease::Oil);
        let t = self.c.hoists(s, t - 0.8, 1.6, 0.0, Ease::Soft);
        // (what went into the fire has been made good: more has come down the chute)
        for b in self.bits { if s.now(b, Dof::Size, t) < -0.5 { for d in [Dof::Y, Dof::RX] { s.go(b, d, t - 0.02, 0.01, 0.0, Ease::Line); } let e = s.dice.range(0.0, 0.8); s.go(b, Dof::Size, t + e, 0.25, 0.0, Ease::Out); } }
        t + 0.6
    }
}
/// Where it is to go with what it has, and whether that is the basket. (Whatever is higher than its ropes go is reached by that.)
fn goal(j: &Job, sp: &Spec) -> (Vec3, bool) {
    let far = Vec3::new(j.at.x, 0.0, j.at.z).length();
    if j.kind == 1 || far < 1.6 || j.at.y > rails(sp) - 2.2 { return (basket(sp).into(), true); }
    let ((x, z), y) = (within(sp, j.at.x, j.at.z), j.at.y);
    (Vec3::new(x, y, z), false)
}
/// As far as it can go.
fn within(sp: &Spec, x: f32, z: f32) -> (f32, f32) {
    let (r, [a, b]) = (reach(sp), along(sp));
    (x.clamp(-r, r), z.clamp(a, b))
}

fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Parts::of(rig, sp);
    q.begins(&mut s);
    match j.option {
        0 => grab(&mut s, sp, &q, j),
        1 => one(&mut s, sp, &q, j, false),
        2 => sweep(&mut s, sp, &q, j),
        3 => shake(&mut s, sp, &q, j),
        _ => one(&mut s, sp, &q, j, true),
    }
    s.done()
}
/// Which pieces are taken this time, and in what order they leap.
fn some(s: &mut Score, n: usize) -> Vec<Has> {
    let mut v: Vec<usize> = (0..BITS).collect();
    s.dice.shuffle(&mut v);
    v.truncate(n.clamp(1, BITS));
    v.into_iter().map(|i| Has { i }).collect()
}

/// Down on to the heap like a hand on to a table; current; and up it comes with its beard, across the hall, over the bell.
fn grab(s: &mut Score, sp: &Spec, q: &Parts, j: &Job) {
    let (to, up_there) = goal(j, sp);
    let way = j.kind.min(1);
    let mut kicks: Vec<(f32, [f32; 2])> = vec![];
    let (ox, oz) = (s.dice.range(-0.45, 0.45), s.dice.range(-0.40, 0.40));
    let limb = match comes(j) { Comes::Limb(p) => { let (x, z) = (ox + 0.3, oz - 0.45); Some(s.limb(p, Spot::at([x, heap(x, z) + 0.12, z]), Quat::from_rotation_y(0.9) * Quat::from_rotation_x(1.45))) } _ => None };
    let cube = match comes(j) { Comes::Block(h) => Some(h), _ => None };
    if let Some(h) = cube {
        s.block(0, h);
        s.seat(0, 0.0, 0.0, Spot::at([ox - 0.1, HEAP[1] + h - 0.12, oz - 0.15]), Quat::from_rotation_y(0.3) * Quat::from_rotation_x(0.22), Ease::Line);
        s.fight(0, 0.0, 0.1, j.fight * 0.5);
        if j.awake { s.say(0.8, Voice::Victim, "heap"); }
    }
    // ---- down
    s.say(0.2, Voice::Head, "grab");
    let a = q.c.goes(s, 0.1, ox, oz, 1.6, Ease::Soft);
    let low = HEAP[1] + 0.62 + cube.unwrap_or(0.0) * 1.4;
    let e = *s.dice.pick(&[Ease::Oil, Ease::In, Ease::Stalk]);
    let t = q.c.hoists(s, a + 0.1, 1.5, q.hoist(low), e);
    kicks.push((t, [0.10, 0.05]));
    // ---- a second in which nothing happens, and then everything stands on end
    let t = t + 0.25 + j.cruel * s.dice.range(0.2, 1.0);
    q.current(s, t, true, 1.0);
    q.hands(s, t, t + 2.2);
    let n = 9 + (j.much * 6.0) as usize;
    let have = some(s, n);
    let mut last = t;
    for (k, h) in have.iter().enumerate() { let t0 = t + 0.05 + 0.055 * k as f32 + s.dice.range(0.0, 0.10); last = last.max(q.leaps(s, h.i, t0, ox, oz, low)); }
    s.fx(t + 0.1, 0.9, Fx::Dust, Spot::at([ox, HEAP[1], oz]), [0.0, 1.0, 0.0], 2.2);
    s.sound(t + 0.06, "arm.mill.hop", Spot::at([ox, HEAP[1], oz]), 0.6, 1.0);
    s.sound(last - 0.12, "arm.mill.clang", Spot::On(q.disc, Vec3::Y * FACE), 0.9, 1.0);
    if let Some(i) = limb { let b = s.lay(i, t + 0.3, 0.14, Spot::On(q.disc, Vec3::new(0.34, FACE - 0.05, -0.62)), Quat::from_rotation_x(0.25), Ease::In, [0.0; 3]); s.sound(b, "arm.mill.set", Spot::thing(i), 0.7, 0.8); last = last.max(b); }
    if let Some(h) = cube { let b = s.seat(0, t + 0.35, 0.16, Spot::On(q.disc, Vec3::new(-0.05, FACE - 0.05 - h, -0.10)), Quat::from_rotation_y(0.2), Ease::In); s.sound(b, "arm.mill.clamp", Spot::On(q.disc, Vec3::Y * FACE), 1.0, 0.7); s.cue(b, What::Hurt(0.4)); s.cue(b, What::Jolt(0.15)); last = last.max(b); }
    // ---- up; and one of them has not held on properly
    let up = (to.y + 1.55 + cube.unwrap_or(0.0) * 2.0 - FACE - q.rest).max(0.2).min(q.most - q.rest);
    s.hum(t, 3.0, "arm.on.mill.magnet", Spot::On(q.disc, Vec3::Y * FACE), 0.7, 1.0);
    let t = q.c.hoists(s, last + 0.3, 1.9, up.max(0.4), Ease::Oil);
    let mut have = have;
    let drops = if s.dice.chance(0.65) { s.dice.int(1, 2) } else { 0 };
    let mut fallen = vec![];
    for _ in 0..drops { if have.len() > 4 { fallen.push(have.remove(0)); } }
    // ---- across, and it is swung out on purpose, because it is so beautiful
    let speed = 1.9 + 0.8 * j.cruel;
    let e = *s.dice.pick(&[Ease::Oil, Ease::Soft, Ease::Snap]);
    let a = q.c.goes(s, t - 0.5, to.x, to.z, speed, e);
    for (k, h) in fallen.iter().enumerate() { let t0 = t - 0.9 + k as f32 * 0.35; let f = q.rest + s.now(q.c.hoist, Dof::Y, t0) + FACE; q.falls(s, h.i, t0, f, heap(ox, oz).max(0.4), false); s.sound(t0 + 0.6, "arm.mill.drop", Spot::at([ox, 0.9, oz]), 0.6, 1.1); }
    s.hum(t, a - t + 1.0, "arm.on.mill.magnet", Spot::On(q.disc, Vec3::Y * FACE), 0.7, 1.0);
    if j.awake && cube.is_some() { s.say((t + a) * 0.5, Voice::Victim, "carried"); }
    let hang = 0.7 + s.dice.range(0.3, 1.2) + 1.2 * j.cruel;
    let t = a + hang;
    s.say(a + 0.2, Voice::Head, if up_there { "hopper" } else { "bell" });
    // ---- the current goes: a click, nothing at all for a quarter of a second, and then the lot
    q.current(s, t, false, 1.0);
    let off = t + 0.24;
    let face = q.rest + s.now(q.c.hoist, Dof::Y, t) + FACE;
    let mut end = off;
    s.sound(off, "arm.mill.let", Spot::On(q.disc, Vec3::Y * FACE), 0.8, 1.0);
    for h in &have { let t0 = off + s.dice.range(0.0, 0.10); end = end.max(q.falls(s, h.i, t0, face, to.y - 0.7, true)); }
    s.sound(end - 0.05, if up_there { "arm.mill.tumble" } else { "arm.mill.dropload" }, Spot::At(to), if up_there { 0.7 } else { 1.0 }, 1.0);
    let gone = if up_there { q.hauls(s, end - 0.03) } else { 0.0 };
    s.cue(end, What::Jolt(0.3));
    s.fx(end - 0.05, 0.8, Fx::Dust, Spot::At(to), [0.0, 1.0, 0.0], 2.4);
    s.deed(end, Deed::Serve(0));
    if let Some(i) = limb {
        // (the last one holds on for a moment longer; it is only the oil on it)
        let t0 = off + s.dice.range(0.1, 0.5);
        let far = (face + 0.05 - to.y + 0.7).max(0.3);
        let e = s.lay(i, t0, (2.0 * far / 9.81).sqrt(), Spot::At(Vec3::new(to.x + 0.2, to.y - 0.7, to.z - 0.3)), Quat::from_rotation_x(1.6), Ease::Drop, [0.0; 3]);
        if up_there { s.lay(i, e + 0.02, 0.2, Spot::On(q.skip, Vec3::new(0.2, -0.36, -0.3)), Quat::from_rotation_x(1.8), Ease::Out, [0.0; 3]); }
        s.deed(e.max(gone), Deed::Out(i, way));
        end = end.max(e);
    }
    if let Some(h) = cube {
        let far = (face - h - to.y + 0.4).max(0.3);
        let e = s.seat(0, off + 0.06, (2.0 * far / 9.81).sqrt(), Spot::At(Vec3::new(to.x - 0.05, to.y - 0.4, to.z)), Quat::from_rotation_y(0.9) * Quat::from_rotation_x(0.5), Ease::Drop);
        s.cue(e, What::Hurt(0.7));
        if up_there { s.seat(0, e + 0.02, 0.2, Spot::On(q.skip, Vec3::new(-0.05, h - 0.42, 0.0)), Quat::from_rotation_y(0.9) * Quat::from_rotation_x(0.3), Ease::Out); }
        s.deed((e + 0.1).max(gone), Deed::Pass(way));
        end = end.max(e + 0.1);
    }
    kicks.push((off, [0.12, -0.10]));
    // ---- a second go for what has stayed: a click more
    if s.dice.chance(0.4) { q.current(s, end + 0.3, true, 0.7); q.current(s, end + 0.75, false, 0.7); }
    let home = q.home(s, end + 1.2, 2.2);
    s.sound(home - 0.5, "arm.mill.clip", Spot::On(q.c.crab, Vec3::ZERO), 0.7, 1.0);
    q.c.swings(s, &kicks, home, 0.34);
    s.end(home + 0.6);
}

/// Low over the floor, to and fro, for nails and fingers. Whoever stands about holds on to something.
fn sweep(s: &mut Score, sp: &Spec, q: &Parts, j: &Job) {
    let kicks: Vec<(f32, [f32; 2])> = vec![];
    s.say(0.2, Voice::Head, "sweep");
    s.say(1.2, Voice::Watcher, "hold on");
    let reach = reach(sp);
    let face = 1.55;
    // ---- first round the foot of its heap, or straight out into the hall
    let way = s.dice.sign();
    // (before the heap, behind it, further behind it, and once more before it: whatever has rolled off)
    let lane_at = |i: i32| [along(sp)[0], 2.0, 2.9, along(sp)[0] + 0.3][i as usize % 4];
    let lanes = s.dice.int(3, 4);
    let a = q.c.goes(s, 0.3, reach * way, lane_at(0), 1.7, Ease::Oil);
    let t = q.c.hoists(s, a - 0.8, 1.6, q.hoist(face), Ease::Oil);
    q.current(s, t, true, 0.9);
    let start = t;
    // what it has found on the floor, one after another: nothing worth a word, but it adds up
    let have = some(s, 11);
    let mut t = t + 0.4;
    let mut side = way;
    let speed = 1.05 + 0.3 * j.cruel;
    let mut taken = 0;
    for lane in 0..lanes {
        side = -side;
        let z = lane_at(lane);
        let from = t;
        let e = *s.dice.pick(&[Ease::Oil, Ease::Oil, Ease::Soft]);
        t = q.c.goes(s, t, reach * side, z, speed, e);
        let n = if lane + 1 == lanes { have.len() - taken } else { (have.len() / lanes as usize).max(1) };
        for u in 0..n {
            let Some(h) = have.get(taken) else { break };
            taken += 1;
            let t0 = from + (t - from) * ((u as f32 + s.dice.range(0.3, 0.7)) / n as f32);
            // (off the floor under it, wherever that is by now)
            let (o, _) = hangs(h.i);
            let b = q.held[h.i];
            let low = -(face - FACE + o.y - 0.06);
            let (dx, dz) = (s.dice.range(-0.25, 0.25), s.dice.range(-0.25, 0.25));
            for (d, v) in [(Dof::X, dx), (Dof::Y, low), (Dof::Z, dz), (Dof::RX, 80.0)] { s.go(b, d, t0 - 0.05, 0.01, v, Ease::Line); }
            s.go(b, Dof::Size, t0 - 0.02, 0.02, 0.0, Ease::Line);
            s.go(b, Dof::RX, t0, 0.18, 25.0, Ease::Snap);
            for d in [Dof::X, Dof::Y, Dof::Z, Dof::RX] { s.go(b, d, t0 + 0.20, 0.17, 0.0, Ease::In); }
            s.go(q.bits[h.i], Dof::Size, t0, 0.01, -1.0, Ease::Line);
            s.sound(t0 + 0.37, "arm.mill.set", Spot::On(b, Vec3::ZERO), 0.4, s.dice.clone().range(1.1, 1.9));
        }
        // the feelers trail behind it
        for (i, b) in q.tips.into_iter().enumerate() { s.go(b, Dof::X, from + 0.4 + 0.03 * i as f32, 0.9, -0.34 * side, Ease::Soft); }
        if lane == 1 { s.deed(t, Deed::Serve(2)); }
        if s.dice.chance(0.35) { s.say(t, Voice::Head, "found"); t += 0.8 + j.cruel; }
    }
    s.hum(start, t - start, "arm.on.mill.magnet", Spot::On(q.disc, Vec3::Y * FACE), 0.8, 1.05);
    // ---- and all of it on the heap
    let a = q.c.hoists(s, t, 1.2, q.hoist(HEAP[1] + 1.6), Ease::Oil);
    let a = q.c.goes(s, a - 0.6, 0.0, 0.0, 1.8, Ease::Oil);
    let t = a + 0.8;
    q.current(s, t, false, 0.9);
    let face = q.rest + s.now(q.c.hoist, Dof::Y, t) + FACE;
    let mut end = t;
    for h in &have { let t0 = t + 0.24 + s.dice.range(0.0, 0.12); end = end.max(q.falls(s, h.i, t0, face, HEAP[1] * 0.7, false)); }
    s.sound(t + 0.24, "arm.mill.let", Spot::On(q.disc, Vec3::Y * FACE), 0.6, 1.2);
    s.sound(end, "arm.mill.tumble", Spot::at([0.0, 1.0, 0.0]), 0.6, 1.3);
    let home = q.home(s, end + 0.5, 1.6);
    s.sound(home - 0.5, "arm.mill.clip", Spot::On(q.c.crab, Vec3::ZERO), 0.7, 1.0);
    q.c.swings(s, &kicks, home, 0.40);
    s.end(home + 0.6);
}

/// On and off, ten times: what is loose falls away from what is not.
fn shake(s: &mut Score, sp: &Spec, q: &Parts, j: &Job) {
    let kicks: Vec<(f32, [f32; 2])> = vec![];
    let limb = match comes(j) { Comes::Limb(p) => Some(s.limb(p, Spot::at([0.25, heap(0.25, -0.4) + 0.12, -0.4]), Quat::from_rotation_y(0.7) * Quat::from_rotation_x(1.45))), _ => None };
    s.say(0.2, Voice::Head, "shake");
    let low = HEAP[1] + 0.95;
    let e = *s.dice.pick(&[Ease::Oil, Ease::Stalk]);
    let mut t = q.c.hoists(s, 0.2, 1.5, q.hoist(low), e) + 0.3;
    let have = some(s, 13);
    let hold = Spot::On(q.disc, Vec3::new(0.30, FACE - 0.05, -0.55));
    let floor = Spot::at([0.25, heap(0.25, -0.4) + 0.12, -0.4]);
    // ---- ten times. It finds a tune to it
    let tune = [[1.0f32, 1.0, 0.5, 0.5, 1.0], [0.6, 0.6, 1.2, 0.6, 1.2], [0.8, 0.8, 0.8, 0.8, 0.8]][s.dice.below(3)];
    for i in 0..10 {
        let k = tune[i % 5];
        let on = t;
        q.current(s, on, true, 1.0);
        // (fewer of them come each time)
        let n = have.len() - have.len() * i / 11;
        let mut last = on;
        for h in &have[..n] { let t0 = on + s.dice.range(0.0, 0.06); last = last.max(q.leaps(s, h.i, t0, 0.0, 0.0, low)); }
        for b in q.fing { s.go(b, Dof::RX, on + 0.04, 0.12, 46.0, Ease::Snap); }
        if let Some(l) = limb { s.lay(l, on + 0.12, 0.12, hold, Quat::from_rotation_x(0.25), Ease::In, [0.0; 3]); }
        s.sound(on + 0.35, "arm.mill.clang", Spot::On(q.disc, Vec3::Y * FACE), 0.8, 1.0 + 0.03 * i as f32);
        let off = last.max(on + BEAT * 0.45 * k);
        q.current(s, off, false, 1.0);
        let mut end = off;
        for h in &have[..n] { let t0 = off + 0.10 + s.dice.range(0.0, 0.08); end = end.max(q.falls(s, h.i, t0, low, heap(lies(h.i).0.x, lies(h.i).0.z) + 0.10, false)); }
        for b in q.fing { s.go(b, Dof::RX, off + 0.10, 0.18, 0.0, Ease::Hit); }
        if let Some(l) = limb { s.lay(l, off + 0.12, 0.32, floor, Quat::from_rotation_y(0.7) * Quat::from_rotation_x(1.45), Ease::Drop, [0.0; 3]); }
        s.sound(off + 0.10, "arm.mill.let", Spot::On(q.disc, Vec3::Y * FACE), 0.6, 1.3 - 0.04 * i as f32);
        s.fx(end - 0.1, 0.5, Fx::Dust, Spot::at([0.0, 0.9, 0.0]), [0.0, 1.0, 0.0], 1.6);
        if i == 7 { s.deed(end, Deed::Serve(3)); }
        t = end.max(off + 0.35) + 0.10 + BEAT * 0.35 * k;
        if i == 4 && j.cruel > 0.4 { s.say(t, Voice::Head, "dance"); }
    }
    if limb.is_some() { s.deed(t, Deed::Keep); }
    let home = q.home(s, t + 0.2, 1.6);
    s.sound(home - 0.5, "arm.mill.clip", Spot::On(q.c.crab, Vec3::ZERO), 0.7, 1.0);
    q.c.swings(s, &kicks, home, 0.40);
    s.end(home + 0.6);
    let _ = sp;
}

/// One of them: looked for with the light, called with the current, a little at a time; and only that one comes, by the back, face down, arms and legs after. `keeps`: it only goes for a
/// walk with them, and they are left up there for the shift; else they are let go over the bell.
fn one(s: &mut Score, sp: &Spec, q: &Parts, j: &Job, keeps: bool) {
    let (to, up_there) = goal(j, sp);
    let way = j.kind.min(1);
    let c = comes(j);
    let (cube, k) = (match c { Comes::Block(h) => Some(h), _ => None }, j.tall / 1.65);
    let mut kicks: Vec<(f32, [f32; 2])> = vec![];
    // ---- they lie on the heap, half in it
    let (x, z) = (s.dice.range(-0.5, 0.5), s.dice.range(-0.7, -0.1));
    // (their feet towards the hall, so that one sees who it is)
    let yaw = std::f32::consts::PI + s.dice.range(-0.9, 0.9);
    let bed = Vec3::new(x, heap(x, z) + 0.10, z);
    let turn = Quat::from_rotation_y(yaw) * on_their_back(24.0);
    if let Some(h) = cube { s.block(0, h); s.seat(0, 0.0, 0.0, Spot::At(bed + Vec3::Y * (h - 0.05)), Quat::from_rotation_y(yaw) * Quat::from_rotation_x(0.2), Ease::Line); } else {
        s.seat(0, 0.0, 0.0, Spot::At(bed), turn, Ease::Line);
        // (one leg is under something; the hands lie as they fell)
        let r = Quat::from_rotation_y(yaw);
        for (w, o) in [(J::WristL, Vec3::new(0.42, 0.10, -0.16)), (J::WristR, Vec3::new(-0.36, 0.16, -0.40)), (J::AnkleL, Vec3::new(0.16, -0.10, 0.55)), (J::AnkleR, Vec3::new(-0.12, -0.02, 0.58))] { s.pin(0, w, 0.0, 0.0, Spot::At(bed + r * (o * k)), 1.0, Ease::Line); }
    }
    s.fight(0, 0.0, 0.1, (j.fight * 0.6).max(0.1));
    s.sees(0, 0.0, Some(Spot::On(q.disc, Vec3::Y * FACE)));
    // ---- the light goes over the heap, and comes back
    let a = q.c.goes(s, 0.1, -x - 0.6, z + 0.9, 1.0, Ease::Soft);
    let look = q.hoist(HEAP[1] + 1.75);
    q.c.hoists(s, 0.4, 1.6, look, Ease::Oil);
    s.lamp(q.ring, 0.8, 0.5, 0.95);
    let a = q.c.goes(s, a + 0.2, x + 0.35, z - 0.2, 0.9, Ease::Stalk);
    s.say(a, Voice::Head, "one");
    if j.awake { s.say(a + 0.9, Voice::Victim, "found"); }
    // (their back, under the middle of it: that is what is iron in them)
    let t = q.c.goes(s, a + 0.3, x, z, 0.5, Ease::Soft);
    let low = bed.y + 0.72 + cube.unwrap_or(0.0) * 1.6;
    let t = q.c.hoists(s, t, 1.3, q.hoist(low), Ease::Oil);
    // ---- current, in breaths: a hand comes up, and falls; a knee; the hair stands. Then it means it
    let breaths = 2 + (j.cruel * 3.0) as i32;
    let mut t = t + 0.5;
    s.cue(t, What::Dread(0.5));
    for i in 0..breaths {
        let much = 0.35 + 0.12 * i as f32;
        q.current(s, t, true, much);
        q.hands(s, t, t + 0.55);
        if cube.is_none() {
            let w = [J::WristL, J::AnkleR, J::WristR, J::AnkleL][i as usize % 4];
            if let Some(at) = s.pinned(0, w) { let up = at.off([0.0, 0.26 + 0.05 * i as f32, 0.0]); s.pin(0, w, t + 0.05, 0.22, up, 1.0, Ease::Snap); s.pin(0, w, t + 0.62, 0.20, at, 1.0, Ease::Hit); s.sound(t + 0.8, "arm.mill.tap", at, 0.4, 0.8); }
        } else { s.seat(0, t + 0.05, 0.2, Spot::At(bed + Vec3::Y * (cube.unwrap_or(0.0) + 0.06)), Quat::from_rotation_y(yaw) * Quat::from_rotation_x(0.1), Ease::Snap); s.seat(0, t + 0.62, 0.15, Spot::At(bed + Vec3::Y * (cube.unwrap_or(0.0) - 0.05)), Quat::from_rotation_y(yaw) * Quat::from_rotation_x(0.2), Ease::Hit); }
        // what lies beside them trembles as well, and does not come
        for u in 0..3 { let b = q.bits[(i as usize * 3 + u) % BITS]; s.go(b, Dof::RX, t + 0.05, 0.14, 34.0, Ease::Snap); s.go(b, Dof::RX, t + 0.60, 0.18, 0.0, Ease::Hit); }
        q.current(s, t + 0.55, false, much);
        t += 0.95 + s.dice.range(0.0, 0.35) + 0.4 * j.cruel;
    }
    // ---- up they come: by the back, by the hip, or by the back of the head, if that is where the iron is
    q.current(s, t, true, 1.0);
    q.hands(s, t, t + 2.4);
    if !keeps || j.cruel > 0.0 { s.deed(t + 0.1, Deed::Wipe(0.01)); }
    let hang = s.dice.weighted(&[1.0, 0.5, 0.45]);
    // (face down under the disc: their back is up)
    let spin = s.dice.range(-0.9, 0.9);
    let pitch = [0.0f32, 0.50, -0.55][hang];
    let under = Quat::from_rotation_y(spin) * Quat::from_rotation_x(-FRAC_PI_2 + pitch);
    let seat = match hang { 0 => Vec3::new(0.0, FACE - 0.17 * k, 0.22), 1 => Vec3::new(0.0, FACE - 0.16 * k, 0.05), _ => Vec3::new(0.0, FACE - 0.42 * k, 0.40) };
    let seat = Quat::from_rotation_y(spin) * Vec3::new(seat.x, 0.0, seat.z) + Vec3::Y * seat.y;
    let there = if let Some(h) = cube { s.seat(0, t + 0.10, 0.18, Spot::On(q.disc, Vec3::new(0.0, FACE - 0.06 - h, 0.0)), Quat::from_rotation_y(spin) * Quat::from_rotation_x(-0.45), Ease::In) } else { s.seat(0, t + 0.10, 0.22, Spot::On(q.disc, seat), under, Ease::In) };
    s.sound(there, "arm.mill.clamp", Spot::On(q.disc, Vec3::Y * FACE), 1.0, 0.75);
    s.cue(there, What::Hurt(0.5));
    s.cue(there, What::Jolt(0.15));
    s.fx(there, 0.5, Fx::Dust, Spot::At(bed), [0.0, 1.0, 0.0], 1.4);
    s.fight(0, there, 0.2, (j.fight * 0.8 + 0.2).min(1.0));
    kicks.push((there, [0.15, 0.10]));
    if cube.is_none() {
        for w in [J::AnkleL, J::AnkleR, J::WristL, J::WristR] { if let Some(at) = s.pinned(0, w) { s.pin(0, w, t + 0.08, 0.08, at, 0.0, Ease::Line); } }
        // one wrist has iron in it, and is drawn up and out; the other hangs down, and can do what it likes
        let (w, sx) = if s.dice.chance(0.5) { (J::WristL, -1.0f32) } else { (J::WristR, 1.0) };
        if hang == 0 {
            let r = Quat::from_rotation_y(spin);
            let up = |f: f32| Spot::On(q.disc, seat + r * Vec3::new(sx * 0.52 * k, 0.04 + 0.05 * f, -0.44 * k));
            s.pin(0, w, there + 0.05, 0.16, up(1.0), 1.0, Ease::In);
            s.sound(there + 0.21, "arm.mill.set", up(1.0), 0.6, 1.2);
            if j.fight > 0.45 {
                // (it is torn loose, it waves, and it is taken again)
                let a = there + 3.0 + s.dice.range(0.0, 1.5);
                s.pin(0, w, a, 0.25, up(-3.0), 1.0, Ease::Notch(2));
                s.pin(0, w, a + 0.3, 0.12, up(-4.0), 0.0, Ease::Out);
                s.sound(a + 0.3, "arm.mill.strain", up(0.0), 0.5, 1.4);
                s.pin(0, w, a + 1.9, 0.12, up(1.0), 1.0, Ease::Hit);
                s.sound(a + 2.0, "arm.mill.set", up(1.0), 0.7, 1.2);
            }
        }
    }
    if j.awake { s.say(there + 0.9, Voice::Victim, "up"); }
    let mut have = vec![];
    // (the neighbour has come as well: it takes what it wants)
    if s.dice.chance(0.45) { for h in some(s, 3) { q.leaps(s, h.i, there + 0.3, x, z, low); have.push(h); } }
    let up = (to.y + 2.6 * k.min(1.3) - FACE - q.rest).max(0.6).min(q.most - q.rest);
    let t = q.c.hoists(s, there + 0.5, 2.2, up, Ease::Oil);
    s.sees(0, there + 0.4, Some(Spot::at([1.0, 0.0, -5.0])));
    let start = there;
    // ---- across the hall. They see it go by beneath them, and turn, slowly, first one way and then the other
    for (i, d) in [70.0f32, -45.0, 25.0, 0.0].into_iter().enumerate() { let d = d * (1.0 + 0.5 * j.cruel) * if spin > 0.0 { 1.0 } else { -1.0 }; s.go(q.disc, Dof::RY, there + 0.6 + 2.6 * i as f32, 2.6, d, Ease::Soft); }
    let speed = 1.3 - 0.4 * j.cruel;
    let pause = s.dice.chance(0.3 + 0.5 * j.cruel);
    let a = if pause {
        let a = q.c.goes(s, t - 0.3, to.x * 0.5, to.z * 0.5, speed, Ease::Oil);
        s.say(a + 0.4, Voice::Head, "view");
        if j.awake { s.say(a + 1.6, Voice::Victim, "carried"); }
        // (and lets them drop by the length of an arm, and catches them)
        if j.cruel > 0.55 { let y = s.now(q.c.hoist, Dof::Y, a + 2.2); s.go(q.c.hoist, Dof::Y, a + 2.2, 0.34, y - 0.75, Ease::Drop); s.cue(a + 2.3, What::Dread(0.9)); s.sound(a + 2.54, "arm.mill.taut", Spot::On(q.c.hoist, Vec3::ZERO), 0.8, 0.8); s.go(q.c.hoist, Dof::Y, a + 2.9, 1.0, y, Ease::Oil); }
        a + 4.2
    } else { if j.awake { s.say(t + 0.8, Voice::Victim, "carried"); } t - 0.3 };
    if keeps {
        // ---- nowhere at all: to and fro under the roof, for the shift. It has somebody to talk to
        let mut a = a;
        let mut spots = [[to.x * 0.7, to.z * 0.6], [-to.x * 0.6, to.z * 0.5], [-to.x * 0.5, -to.z * 0.4], [0.4, to.z]];
        s.dice.shuffle(&mut spots);
        for p in &mut spots { (p[0], p[1]) = within(sp, p[0], p[1]); }
        s.go(q.c.hoist, Dof::Y, a, 2.0, (q.most - q.rest).min(up + 1.2), Ease::Oil);
        for (i, p) in spots.into_iter().enumerate() {
            a = q.c.goes(s, a, p[0], p[1], 0.75, Ease::Soft) + 1.0 + s.dice.range(0.5, 2.8);
            if i == 0 { s.say(a - 1.5, Voice::Head, "keep"); }
            if i == 1 && j.awake { s.say(a - 1.0, Voice::Victim, "kept"); }
            if i == 2 { s.say(a - 1.2, Voice::Head, "talk"); }
        }
        s.deed(a, Deed::Serve(4));
        // ---- and back among the others, quite softly, as one puts back a cup
        let a = q.c.goes(s, a, x, z, 1.0, Ease::Oil);
        let t = q.c.hoists(s, a, 2.6, q.hoist(low + 0.05), Ease::Oil);
        s.go(q.disc, Dof::RY, t - 2.4, 1.6, 0.0, Ease::Soft);
        s.hum(start, t - start, "arm.on.mill.magnet", Spot::On(q.disc, Vec3::Y * FACE), 0.7, 1.0);
        s.say(t + 0.2, Voice::Head, "back");
        let t = t + 1.0;
        q.current(s, t, false, 1.0);
        let land = if let Some(h) = cube { s.seat(0, t + 0.24, 0.3, Spot::At(bed + Vec3::Y * (h - 0.05)), Quat::from_rotation_y(yaw) * Quat::from_rotation_x(0.2), Ease::Drop) } else {
            for w in [J::WristL, J::WristR] { if let Some(at) = s.pinned(0, w) { s.pin(0, w, t + 0.2, 0.05, at, 0.0, Ease::Line); } }
            // (they come down on their face, and lie as they have fallen)
            s.seat(0, t + 0.24, 0.32, Spot::At(bed + Vec3::Y * 0.08), Quat::from_rotation_y(spin) * Quat::from_rotation_x(-FRAC_PI_2 + 0.35), Ease::Drop)
        };
        s.sound(land, "arm.mill.drop", Spot::At(bed), 0.9, 0.8);
        s.cue(land, What::Hurt(0.3));
        s.fight(0, land, 0.5, 0.12);
        for h in &have { q.falls(s, h.i, t + 0.26, low, heap(x, z) + 0.1, false); }
        s.deed(land + 0.4, Deed::Keep);
        let home = q.home(s, land + 0.8, 1.4);
        s.sound(home - 0.5, "arm.mill.clip", Spot::On(q.c.crab, Vec3::ZERO), 0.7, 1.0);
        q.c.swings(s, &kicks, home, 0.36);
        return s.end(home + 0.6);
    }
    let a = q.c.goes(s, a, to.x, to.z, speed, Ease::Oil);
    s.hum(start, a - start + 2.0, "arm.on.mill.magnet", Spot::On(q.disc, Vec3::Y * FACE), 0.7, 1.0);
    // ---- it stops. Now they know what is under them
    s.sees(0, a - 0.8, Some(Spot::At(to)));
    s.cue(a, What::Dread(0.9));
    if j.awake { s.say(a + 0.5, Voice::Victim, "over"); }
    let t = a + 1.3 + j.cruel * s.dice.range(0.8, 2.8);
    s.say(t - 0.4, Voice::Head, "let go");
    let face = q.rest + s.now(q.c.hoist, Dof::Y, t) + FACE;
    // (whoever is kind goes down with them as far as it can; who is not lets go from up there)
    let (t, face) = if j.cruel < 0.35 { let y = s.now(q.c.hoist, Dof::Y, t); let d = (face - to.y - 1.9 * k).max(0.0); (s.go(q.c.hoist, Dof::Y, t, 1.6, y - d, Ease::Oil) + 0.4, face - d) } else { (t, face) };
    q.current(s, t, false, 1.0);
    let off = t + 0.24;
    if cube.is_none() { for w in [J::WristL, J::WristR] { if let Some(at) = s.pinned(0, w) { s.pin(0, w, off - 0.05, 0.04, at, 0.0, Ease::Line); } } }
    let far = (face - to.y + 0.5).max(0.4);
    let land = s.seat(0, off, (2.0 * far / 9.81).sqrt(), Spot::At(to - Vec3::Y * 0.6), Quat::from_rotation_y(spin) * Quat::from_rotation_x(-FRAC_PI_2 - 0.8), Ease::Drop);
    s.fight(0, off, 0.05, 1.0);
    for h in &have { q.falls(s, h.i, off + s.dice.clone().range(0.0, 0.3), face, to.y - 0.7, true); }
    s.sound(land, "arm.mill.drop", Spot::At(to), 1.0, 0.7);
    s.cue(land, What::Hurt(0.8));
    s.cue(land, What::Jolt(0.2));
    s.fx(land, 0.6, Fx::Dust, Spot::At(to), [0.0, 1.0, 0.0], 1.6);
    s.deed(land, Deed::Serve(1));
    // (into the basket: they lie in it as they have fallen, and it goes up with them, and they look down over its rim)
    let gone = if up_there {
        s.seat(0, land + 0.02, 0.35, Spot::On(q.skip, Vec3::new(0.0, -0.46, 0.10)), Quat::from_rotation_y(spin) * Quat::from_rotation_x(-0.55), Ease::Out);
        s.sees(0, land + 1.2, Some(Spot::at([0.5, 0.0, -4.0])));
        s.fight(0, land + 0.4, 1.0, (j.fight * 0.5 + 0.1).min(1.0));
        q.hauls(s, land)
    } else { 0.0 };
    s.deed((land + 0.1).max(gone), Deed::Pass(way));
    kicks.push((off, [-0.12, 0.10]));
    let home = q.home(s, land + 1.0, 1.9);
    s.sound(home - 0.5, "arm.mill.clip", Spot::On(q.c.crab, Vec3::ZERO), 0.7, 1.0);
    q.c.swings(s, &kicks, home, 0.34);
    s.end(home + 0.6);
    let _ = Part::Head;
}
