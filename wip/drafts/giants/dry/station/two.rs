//! The Two. Beside the last steps of the rail, before the fires, there has grown out of the pier something with two heads and three arms, that leans out over the rail as people do over a parapet. Whoever has been
//! taken apart comes by here in the frame, and their head comes by up there, in a cup on the river, ten minutes later than it was cut; and the Two hold on to the one until the other is over the slot. So that both are
//! there. The one on the left talks to whoever hangs there, for they have nothing left to see with. The other looks up, and says how far it is. The third arm holds a lamp, so that one can be recognised from above.
//! (-49, at the pier before the door of the furnace; two heads run it: `neck.0`, who talks, `neck.1`, who looks.)
//!
//! `in` and `out.0`: the same place, at the foot of the last fall: the frame comes down there, hangs, and goes on.
//!
//! What it does (`Deed`): `hold`, `let`: `Pass(0)`; `look`: `Serve(0)`. `Job::much`: how much of a minute it is until that is over the slot. They wait for no longer than that.

use super::foundry::lamp_on;
use super::tower_kit::*;
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::Part;
use crate::dice::stir;
use crate::kit::{F, P3};
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Hand, Voice, What, BEAT};
use crate::stuff as S;
use glam::Quat;

pub const MAKE: Make = Make {
    id: "two",
    name: "the Two",
    sort: Sort::Station,
    room: [3.6, 3.6, 5.0],
    options: &[
        Choice { id: "hold", name: "Until the head is over it", about: "They hold on until that has gone by, up there. So that both are there.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "let", name: "At once", about: "There is nobody coming for them.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "look", name: "Make the other one look", about: "By the collar. That one never looks up by itself.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [2.9, 28.0, -4.0, 8.2],
};
use Temper::*;
use Voice::{Head, Victim, Watcher};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    // ---- the one who talks, to somebody without a head
    l(Head, "come", Any, "There you are. A moment, please. You aren't all here yet."),
    l(Head, "come", Exact, "One minute, at the most. After that one goes alone."),
    l(Head, "come", Fond, "Come and stand with us. It is never more than a minute."),
    l(Head, "come", Sour, "Wait. Everybody waits here."),
    l(Head, "come", Soft, "Somebody has you by the shoe. That's only me. I say it because you can't see it."),
    l(Head, "come", Keen, "Here. From here one can be seen. That's what it's for."),
    l(Head, "talk", Any, "You're facing the right way. We've turned you. You only have to hang still."),
    l(Head, "talk", Exact, "It has been past the third fire. It knows by now what they do. Hang still."),
    l(Head, "talk", Fond, "I'd have liked to know what you laughed like. One never knows that, down here."),
    l(Head, "talk", Sour, "It can't tell which one you are, if you swing."),
    l(Head, "talk", Soft, "You were shaking. No. That's me."),
    l(Head, "talk", Keen, "We have the lamp up. We have the lamp on your coat buttons. It'll know the buttons."),
    l(Head, "talk", Fond, "It's warm here, isn't it? They all come in cold from the fall."),
    l(Head, "talk", Soft, "I won't let go before it's there. I have never let go before."),
    // ---- the one who looks up
    l(Head, "far", Any, "I don't see it yet. There are four before it."),
    l(Head, "far", Exact, "Fifth cup from the corner. Forty seconds."),
    l(Head, "far", Fond, "That one's asleep. That one's asleep. That one's singing. The next is yours."),
    l(Head, "far", Sour, "Not yet. Not yet. Not yet."),
    l(Head, "far", Soft, "It's a long way off. It's looking at its own hands. No. It's looking for them."),
    l(Head, "far", Keen, "There! No. The parting's on the wrong side."),
    l(Head, "near", Any, "There. That's yours. It's looking the wrong way."),
    l(Head, "near", Exact, "Now the corner. Now it can see us."),
    l(Head, "near", Fond, "Oh, it has seen you. It has seen you. Lift the lamp."),
    l(Head, "near", Sour, "Here it comes. It isn't pleased."),
    l(Head, "near", Soft, "It has found you. I shan't say what face it's making."),
    l(Head, "near", Keen, "It's looking straight down! It knows the coat!"),
    l(Head, "over", Any, "Now."),
    l(Head, "over", Exact, "Over it. Now."),
    l(Head, "over", Fond, "Now you're both here."),
    l(Head, "over", Soft, "Now. I'm sorry. Now."),
    l(Head, "gone", Any, "That was both of you. Now you may go."),
    l(Head, "gone", Exact, "Both. I shall put down both."),
    l(Head, "gone", Fond, "There. You were both there. Not everybody can say that."),
    l(Head, "gone", Sour, "Next."),
    l(Head, "gone", Soft, "It went in with its eyes open. I'm letting go of your shoe now."),
    l(Head, "gone", Keen, "Did you see? No. No, of course not."),
    l(Head, "let", Any, "Nobody's coming for this one. Let it go."),
    l(Head, "let", Soft, "There's nobody up there for you. I looked. I looked twice."),
    l(Head, "let", Exact, "The place next to this one stays empty. It happens."),
    l(Head, "let", Sour, "No head. No waiting."),
    // ---- to somebody who still has theirs
    l(Head, "whole", Any, "You have still got yours. Then there is nobody to wait for. We'll wait all the same."),
    l(Head, "whole", Soft, "Don't look where you're going. Look at me. I'll look for you."),
    l(Head, "whole", Fond, "Somebody with eyes! Tell me, is it a nice day up there?"),
    l(Victim, "here", Any, "What are we waiting for? Who are we waiting for?"),
    l(Victim, "here", Talks, "I know the one up there. In the third cup. I know that hat. She hasn't got the hat."),
    l(Victim, "here", Pleads, "Don't let go. I don't care who you are. Don't let go."),
    l(Victim, "here", Fights, "Take your hand off my shoe."),
    l(Victim, "here", Proud, "Have we been introduced?"),
    l(Victim, "here", Bargains, "If you hold on to me, I'll hold on to you. How's that? We hold on."),
    l(Victim, "here", Numb, "They're all looking at me. All of them, one after the other."),
    l(Victim, "here", Warns, "You up there! Shut your eyes when you come to the corner!"),
    l(Victim, "go", Any, "Oh. You've let go."),
    l(Victim, "go", Pleads, "You said you wouldn't. You said it. You said you wouldn't."),
    l(Victim, "go", Numb, "It's quite warm, now."),
    // ---- between the two of them
    l(Head, "look", Any, "Look up. You never look. I always have to tell you."),
    l(Head, "look", Fond, "There, now. That wasn't so bad. Now the next."),
    l(Head, "look", Exact, "One of us has to have seen it. Today it's you."),
    l(Head, "look", Soft, "I've seen it. I see it every day, from what you say."),
    l(Head, "look", Keen, "Look at that one! No, look! It's got your nose!"),
    l(Watcher, "over", Any, "They don't have to do that. Nobody has told them to do that."),
    l(Watcher, "over", Talks, "One comes here for that, on one's day off. One doesn't know why."),
];

/// Where the frame hangs, at the foot of the fall.
const HANGS: P3 = [2.8, super::dock::RAIL, -3.6];
/// The way of the river over there, as one sees it from here: out of the parapet, up, and past the old lady; at the end of it is the slot. How fast it runs, in metres to a second of a score.
const RIVER: [P3; 4] = [[4.4, 8.3, -6.6], [-1.3, 8.3, -6.6], [-1.3, 11.3, -9.7], [-16.0, 11.3, -9.7]];
const RUNS: f32 = 0.434;
/// How long it is, and where on it something is that has so many metres to go.
fn river(left: f32) -> Vec3 {
    let mut left = left.max(0.0);
    for w in RIVER.windows(2).rev() {
        let (a, b) = (Vec3::from(w[0]), Vec3::from(w[1]));
        let long = a.distance(b);
        if left <= long { return b.lerp(a, left / long); }
        left -= long;
    }
    RIVER[0].into()
}
fn all_of_it() -> f32 {
    RIVER.windows(2).map(|w| Vec3::from(w[0]).distance(w[1].into())).sum()
}
/// Where the ends of the two necks are: the one who talks, nearer to whoever hangs there; the one who looks.
const NECKS: [P3; 2] = [[1.52, 3.36, -1.70], [0.42, 3.82, -1.34]];
/// How far the body leans out, where the shoulders are.
const TOP: P3 = [0.92, 2.86, -0.95];

/// Which way something has to be turned at a place, about y and about x, so that its front (-z) looks there.
fn towards(from: P3, to: Vec3) -> [f32; 2] {
    let v = to - Vec3::from(from);
    [(-v.x).atan2(-v.z).to_degrees(), v.y.atan2(Vec3::new(v.x, 0.0, v.z).length()).to_degrees()]
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.lit(1.25) } else { S::BONE };
    let sinew = if black { S::SINEW_DARK } else { S::SINEW };
    let bright = if black { S::STEEL } else { S::BRASS };
    idle::build(k);
    // ------------------------------------------------------------------ the foot of it: it has come through the wall, and what it broke has been held together with iron
    k.stand([0.0, 0.0, 1.10], [2.30, 0.34, 1.50], S::BLACK_IRON).band(F::Sides, 0.03, 0.10, S::HAZARD);
    k.block([0.0, 0.0, 1.0], [2.3, 2.4, 1.6]);
    for (x, y, w, h) in [(-0.95f32, 0.90f32, 0.62f32, 0.52f32), (0.86, 1.30, 0.52, 0.44), (-0.62, 1.86, 0.44, 0.36), (0.95, 0.62, 0.40, 0.30), (0.30, 2.22, 0.50, 0.28)] { k.cube_r([x, y, 1.66], [w, h, 0.34], [4.0 * x, 5.0 * y, 9.0 * x], S::FIREBRICK); }
    for (a, b) in [([-1.35f32, 0.34f32, 1.62f32], [-0.70f32, 2.55f32, 1.70f32]), ([1.32, 0.34, 1.62], [0.95, 2.45, 1.70])] { k.beam(a, b, 0.14, 0.06, S::IRON); k.bolt([b[0], b[1] - 0.15, 1.62], [0.0, 0.0, -1.0], 0.05, S::STEEL); k.bolt([a[0], a[1] + 0.2, 1.56], [0.0, 0.0, -1.0], 0.05, S::STEEL); }
    k.beam([-1.05, 1.55, 1.58], [1.20, 1.72, 1.58], 0.05, 0.12, S::IRON);
    // (roots: out of the wall and over the iron, down to the floor)
    for (i, (x, y)) in [(-1.12f32, 1.10f32), (-0.74, 1.42), (0.62, 1.05), (1.06, 1.48), (0.10, 0.90)].into_iter().enumerate() {
        let o = x.signum();
        grown_soft(k, &[([x * 0.55, y + 0.62, 1.72], 0.10), ([x * 0.80, y + 0.18, 1.18], 0.13 - 0.012 * i as f32), ([x + 0.10 * o, 0.48, 0.52 - 0.06 * i as f32], 0.095), ([x + 0.24 * o, 0.10, 0.16 - 0.07 * i as f32], 0.055), ([x + 0.30 * o, 0.01, -0.12], 0.020)], 3, 7, bone);
    }
    // ------------------------------------------------------------------ a dial of one minute, at which only one of them looks; and a slate with strokes on it
    k.beam([-0.86, 0.34, 0.42], [-0.86, 1.16, 0.40], 0.05, 0.05, S::IRON);
    k.dial("minute", [-0.86, 1.28, 0.36], [0.0, 0.25, -1.0], 0.17);
    k.cube_r([-0.30, 0.80, 0.34], [0.52, 0.40, 0.03], [-9.0, 0.0, 4.0], S::BLACK_IRON.lit(0.35)).draw(F::Front, |t, d| {
        let _ = d.f();
        for y in 0..(t.h - 3) / 4 { for x in 0..(t.w - 3) / 2 { if y * 9 + x < 21 { for i in 0..3 { t.put(1 + x * 2, 1 + y * 4 + i, [188, 182, 166, 255]); } if x % 5 == 4 { t.put(x * 2, 2 + y * 4, [188, 182, 166, 255]); } } } }
    });
    k.beam([-0.30, 0.34, 0.50], [-0.30, 0.66, 0.36], 0.04, 0.04, S::IRON);
    // ------------------------------------------------------------------ all of it that leans out: a spine, out of the wall and over the rail; ribs; and two necks, of which one was broken and has been put right with a drain pipe
    let body = k.part("body", [0.0, 1.05, 1.45], |k| {
        let at = |p: P3| [p[0], p[1] - 1.05, p[2] - 1.45];
        k.spine(&[at([0.0, 0.62, 1.52]), at([0.02, 1.50, 1.36]), at([0.24, 2.22, 0.70]), at([0.60, 2.66, -0.14]), at(TOP)], [-0.3, 0.6, 1.0], 0.40, 0.27, bone);
        k.on(k.now(), |k| k.ribs(at([0.05, 1.46, 1.40]), at([0.66, 2.62, -0.10]), [-0.35, 0.75, 1.0], 6, 1.06, 0.74, 0.044, bone));
        // (something in there goes to and fro all the time)
        k.part("lung", at([0.42, 2.02, 0.30]), |k| { k.loft(&[([0.0, -0.36, 0.14], [0.10, 0.10], 2.0), ([0.0, -0.20, 0.06], [0.46, 0.34], 2.2), ([0.0, 0.06, -0.02], [0.54, 0.40], 2.2), ([0.0, 0.26, -0.10], [0.24, 0.20], 2.0)], [0.0, 1.0, -0.3], 9, if black { S::HOSE } else { S::HIDE }); });
        k.hose_still(&[at([0.46, 0.60, 1.62]), at([0.62, 1.50, 1.20]), at([0.78, 2.30, 0.40]), at([1.00, 2.72, -0.60])], 0.055, S::HOSE);
        k.hose_still(&[at([-0.42, 0.62, 1.62]), at([-0.36, 1.62, 1.24]), at([0.02, 2.44, 0.44]), at([0.52, 2.80, -0.52])], 0.045, S::HOSE);
        k.lathe(at([TOP[0], TOP[1] - 0.10, TOP[2]]), [0.1, 1.0, -0.35], &[[0.10, -0.12], [0.24, -0.02], [0.27, 0.10], [0.20, 0.20], [0.10, 0.24]], 10, S::BLACK_IRON);
        let n = NECKS.map(at);
        grown_soft(k, &[(at([0.98, 2.92, -1.05]), 0.105), (at([1.24, 3.00, -1.40]), 0.082), (at([1.46, 3.10, -1.66]), 0.070), ([n[0][0], n[0][1] - 0.13, n[0][2]], 0.060)], 3, 8, if black { S::HOSE } else { S::GULLET });
        k.main_pipe(&[at([0.86, 2.96, -1.02]), at([0.62, 3.30, -1.22]), [n[1][0] + 0.02, n[1][1] - 0.28, n[1][2] + 0.03], [n[1][0], n[1][1] - 0.13, n[1][2]]], 0.062, S::COPPER_PIPE);
        for (i, p) in [[1.30f32, 2.94, -1.30], [0.60, 3.18, -1.14]].into_iter().enumerate() { k.tendons(at([0.74, 2.66, -0.55]), at(p), at([p[0] - 0.10, p[1] + 0.10, p[2] - 0.12]), 2 + i, 0.017, sinew); }
        for (i, at) in n.into_iter().enumerate() {
            k.part(["neck0", "neck1"][i], at, |k| {
                super::throat::throat_in(k, i, [0.0; 3], true, s.house);
                // (what they have round their necks: the one a scarf, the other a cord with a glass on it)
                if i == 0 { k.lathe([0.0, -0.13, 0.0], [0.0, 1.0, 0.0], &[[0.082, 0.0], [0.108, 0.02], [0.100, 0.05], [0.112, 0.07], [0.094, 0.09]], 9, S::ENAMEL_RED.rust(-0.1, 4.0)); } else { k.tube([0.135, -0.10, -0.03], [0.150, -0.02, -0.13], 0.030, 8, bright); k.tube([0.150, -0.02, -0.13], [0.156, 0.01, -0.165], 0.038, 8, S::GLASS); }
            });
        }
    });
    // ------------------------------------------------------------------ three arms, all of them the other one's; and before them the frame, for they take hold of it
    k.on(crate::kit::BASE, |k| berth(k, s, HANGS, 0.45));
    let look = if black { Look::Insect } else { Look::Bone };
    let c = k.on(body, |k| {
        let at = |p: P3| [p[0], p[1] - 1.05, p[2] - 1.45];
        // (bone and string, and nothing round it: there are three of them, and each has to be one thing from the end of the street)
        k.bare = true;
        k.arm("holds", at([1.10, 2.62, -0.86]), [-20.0, -34.0, -26.0], Size { upper: 1.72, fore: 1.66, heft: 0.115 }, look, Tool::Hand(0.27));
        k.arm("shoe", at([0.72, 2.38, -0.64]), [-30.0, -30.0, -50.0], Size { upper: 1.74, fore: 1.72, heft: 0.105 }, look, Tool::Hand(0.25));
        k.arm("lamp", at([0.46, 2.74, -0.60]), [-10.0, 20.0, 22.0], Size { upper: 1.66, fore: 1.62, heft: 0.095 }, look, Tool::Hand(0.24))
    });
    k.bare = false;
    let hand = k.arms[c].tool;
    k.on(hand, |k| {
        // a railwayman's lamp, by its ring
        k.gut(&[(Vec3::new(-0.05, -0.18, -0.02), 0.008), (Vec3::new(-0.045, -0.26, -0.02), 0.008), (Vec3::new(0.0, -0.29, -0.02), 0.008), (Vec3::new(0.045, -0.26, -0.02), 0.008), (Vec3::new(0.05, -0.18, -0.02), 0.008)], 5, S::STEEL);
        k.part("glow.lamp", [0.0, -0.28, -0.02], |k| {
            k.lathe([0.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[[0.030, 0.0], [0.070, 0.03], [0.078, 0.06], [0.060, 0.08]], 9, S::BLACK_IRON);
            k.lathe([0.0, -0.08, 0.0], [0.0, -1.0, 0.0], &[[0.052, 0.0], [0.064, 0.05], [0.064, 0.11], [0.050, 0.15]], 9, if black { S::LAMP_COLD } else { S::LAMP_AMBER });
            k.lathe([0.0, -0.23, 0.0], [0.0, -1.0, 0.0], &[[0.070, 0.0], [0.078, 0.03], [0.078, 0.07], [0.040, 0.08]], 9, S::BLACK_IRON);
            for i in 0..4 { let (sn, c) = (i as f32 / 4.0 * std::f32::consts::TAU).sin_cos(); k.beam([sn * 0.072, -0.06, c * 0.072], [sn * 0.072, -0.26, c * 0.072], 0.010, 0.010, S::IRON); }
            k.lamp([0.0, -0.15, 0.0], if black { [0.72, 0.88, 1.0] } else { [1.0, 0.76, 0.42] }, 5.4);
        });
    });
    // ------------------------------------------------------------------ the parapet over which they lean
    for (x, z) in [(1.62f32, -0.40f32), (0.30, -1.62)] { k.beam([x, 0.0, z], [x, 1.12, z], 0.07, 0.07, S::IRON); k.stand([x, 0.0, z], [0.22, 0.03, 0.22], S::IRON); }
    k.beam([1.80, 1.12, -0.22], [0.12, 1.12, -1.80], 0.09, 0.07, S::STEEL);
    k.beam([1.62, 0.62, -0.40], [0.30, 0.62, -1.62], 0.05, 0.05, S::IRON);
    k.beam([1.62, 1.12, -0.40], [1.10, 0.90, 1.50], 0.05, 0.05, S::IRON);
    k.beam([0.30, 1.12, -1.62], [-1.02, 0.90, 1.00], 0.05, 0.05, S::IRON);
    k.beam([-1.02, 0.30, 1.00], [-1.02, 0.92, 1.00], 0.05, 0.05, S::IRON);
    match s.variant { 1 => { k.cube_r([1.02, 0.86, -1.02], [0.62, 0.18, 0.02], [0.0, 43.0, -2.0], if black { S::PLATE_DARK } else { S::ENAMEL }).kept(F::Front, "WAIT", 1, 0x8A2018); } 2 => { k.lathe([-0.52, 0.34, 0.80], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.13, 0.05], [0.13, 0.16], [0.10, 0.18]], 9, S::ENAMEL_GREEN); } _ => {} }
    k.socket("in", HANGS, [0.0, -1.0, 0.0]);
    k.socket("out.0", HANGS, [-0.59, 0.0, -0.81]);
}

/// Which cup they are looking after, when they are waiting for nobody: how far it has to go still.
fn some_cup(b: f32) -> f32 {
    // (they follow one for sixteen beats, and then they have found another)
    let i = (b / 16.0).floor();
    let u = b - i * 16.0;
    let far = 5.0 + 12.0 * crate::dice::at(i as i32, 3, 91) - u * RUNS * BEAT;
    let next = 5.0 + 12.0 * crate::dice::at(i as i32 + 1, 3, 91);
    far + (next - far) * ease((u - 15.0) / 1.0)
}
fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let (s, c) = (n.seed as u64, n.clock);
    idle::knows(rig, p, n, [[-0.8, 1.3, -3.2], [2.6, 3.8, -1.4]]);
    let b = beat(n);
    let body = rig.bone("body");
    // ---- it breathes, and leans a little further out, and thinks better of it
    let u = (b % 4.0) / 4.0;
    p.grow[rig.bone("lung") as usize] = Vec3::new(1.0 + 0.10 * (u * std::f32::consts::TAU).sin(), 1.0, 1.0 + 0.16 * (u * std::f32::consts::TAU).sin());
    p.turn(body, Vec3::X, -1.2 + 1.0 * stir(c * 0.17, s ^ 1));
    p.turn(body, Vec3::Z, 0.9 * stir(c * 0.13, s ^ 2));
    let near = since(n.clocks.near.max(n.clocks.stare), 0.8, 1.4);
    if n.t.is_none() {
        // ---- the one looks up, after one cup and after the next; the other at whoever has come, or at its own hands
        let cup = river(some_cup(b));
        let [y, x] = towards(NECKS[1], cup);
        p.turn[rig.bone("neck1") as usize] = Quat::from_rotation_y(y.clamp(-70.0, 80.0).to_radians()) * Quat::from_rotation_x(x.clamp(-20.0, 38.0).to_radians());
        let to = n.eyes.unwrap_or(Vec3::new(0.6, 1.6, -4.0));
        let hands = Vec3::new(0.9, 1.4, -1.9);
        let [y, x] = towards(NECKS[0], hands.lerp(to, near));
        p.turn[rig.bone("neck0") as usize] = Quat::from_rotation_y((y + 6.0 * stir(c * 0.2, s ^ 5)).clamp(-85.0, 85.0).to_radians()) * Quat::from_rotation_x(x.clamp(-34.0, 20.0).to_radians());
    }
    for i in 0..2 { super::throat::alive(rig, p, n, i); }
    p.turn(rig.bone("minute"), Vec3::NEG_Z, if n.t.is_some() { 0.0 } else { 135.0 });
    let l = lamp_on(rig, "glow.lamp");
    p.lamp[l] *= if n.t.is_some() { 1.0 } else { 0.55 } * (0.92 + 0.08 * stir(c * 3.0, s ^ 8));
    // (it hangs plumb, however the hand is turned)
    p.turn(rig.bone("glow.lamp"), Vec3::X, 5.0 * stir(c * 0.9, s ^ 9));
    berth_lives(rig, p, n);
    if n.t.is_none() {
        idle::acts(rig, sp, p, n, "two", secs(16.0), &|q, i| act(q, rig, i));
        idle::notices(rig, sp, p, n, "two", &|q| notice(q, rig));
    }
}

/// Where their hands lie on the bar of the parapet, when there is nobody to be held; and where the lamp stands then.
const BAR: [P3; 3] = [[1.34, 1.17, -0.66], [0.86, 1.17, -1.10], [0.10, 1.72, -1.50]];
fn lies(s: &mut Score, h: &mut Hand, i: usize, long: f32) {
    s.point(h, Way::Dir(Vec3::new(-0.35, -0.8, -0.45)), long * 0.8);
    s.open(h, 0.25, 0.4, Ease::Soft);
    s.to(h, Spot::at(BAR[i]), long, Ease::Soft);
}
/// They have three hands and two of them know nothing to do. The one with the lamp holds it up to the river, and lets it down again; that was nobody one knew.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let arms = ["holds", "shoe", "lamp"].map(|n| rig.arm(n));
    for (k, a) in arms.into_iter().enumerate() { s.rests(a, Spot::at(BAR[k]), if k == 2 { Way::DOWN } else { Way::Dir(Vec3::new(-0.35, -0.8, -0.45)) }); }
    let [mut a, mut b, mut c] = arms.map(|a| s.hand_at(a, 0.4));
    match i % 3 {
        0 => {
            s.point(&c, Way::DOWN, 0.5);
            s.to(&mut c, Spot::at([0.70, 4.35, -2.35]), 1.8, Ease::Soft);
            s.wait(&mut c, 2.6);
            s.to(&mut c, Spot::at([0.10, 4.45, -2.45]), 2.2, Ease::Soft);
            s.wait(&mut c, 0.8);
            s.home(&mut c, 2.0);
        }
        1 => {
            // (the one hand lies down on the other; and is let lie there)
            a.t = 1.0;
            s.point(&a, Way::Dir(Vec3::new(-0.5, -0.85, -0.2)), 0.6);
            s.to(&mut a, Spot::at([BAR[1][0] + 0.03, BAR[1][1] + 0.12, BAR[1][2] + 0.02]), 1.6, Ease::Stalk);
            s.wait(&mut a, 6.5);
            s.home(&mut a, 1.4);
        }
        _ => {
            // (one counts them, on the bar)
            for k in 0..4 { b.t = secs(1.0 + 2.0 * k as f32); s.open(&b, 0.8, 0.15, Ease::Out); s.to(&mut b, Spot::at([BAR[1][0], BAR[1][1] + 0.06, BAR[1][2]]), 0.18, Ease::Out); s.to(&mut b, Spot::at(BAR[1]), 0.10, Ease::Hit); s.sound(b.t, "arm.mill.finger", Spot::at(BAR[1]), 0.35, 0.9); }
            s.open(&b, 0.25, 0.4, Ease::Soft);
            s.wait(&mut b, 0.4);
        }
    }
    s.end(secs(16.0));
}
/// Somebody has come. The lamp is held up to them, to see whether one knows the buttons.
fn notice(s: &mut Score, rig: &Rig) {
    let arms = ["holds", "shoe", "lamp"].map(|n| rig.arm(n));
    for (k, a) in arms.into_iter().enumerate() { s.rests(a, Spot::at(BAR[k]), if k == 2 { Way::DOWN } else { Way::Dir(Vec3::new(-0.35, -0.8, -0.45)) }); }
    let mut c = s.hand(arms[2]);
    let you = rig.bone("you.near");
    s.point(&c, Way::DOWN, 0.6);
    s.to(&mut c, Spot::on(you, [0.10, 0.62, 0.55]), 2.0, Ease::Soft);
    s.wait(&mut c, 3.0);
    s.to(&mut c, Spot::on(you, [-0.15, 0.45, 0.50]), 1.4, Ease::Soft);
    s.wait(&mut c, 4.0);
    s.end(12.0);
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = Berth::of(rig);
    let arms = ["holds", "shoe", "lamp"].map(|n| rig.arm(n));
    for (k, a) in arms.into_iter().enumerate() { s.rests(a, Spot::at(BAR[k]), if k == 2 { Way::DOWN } else { Way::Dir(Vec3::new(-0.35, -0.8, -0.45)) }); }
    if j.option == 2 || j.has & Part::Torso.bit() == 0 { d.none(&mut s); has_to_look(&mut s, rig); return s.done(); }
    let hands = arms.map(|a| s.hand(a));
    if j.option == 1 { lets_them_go(&mut s, rig, j, &d, hands); } else { holds_them(&mut s, rig, j, &d, hands); }
    s.done()
}
/// The one of the two whose neck that is looks there from then on, within so long.
fn looks(s: &mut Score, rig: &Rig, i: usize, t: f32, long: f32, to: Vec3) {
    let b = rig.bone(["neck0", "neck1"][i]);
    let [y, x] = towards(NECKS[i], to);
    s.go(b, Dof::RY, t, long, y.clamp(-85.0, 95.0), Ease::Soft);
    s.go(b, Dof::RX, t, long, x.clamp(-34.0, 40.0), Ease::Soft);
}
/// Where the middle of them is, in the frame.
fn them() -> Vec3 {
    Vec3::new(HANGS[0], HANGS[1] - 1.45, HANGS[2])
}

/// A hand to the collar bone of the frame, one to the shoe; the lamp up. They are turned to where it will come from, and then after it, as a flower is, until it is over the slot.
fn holds_them(s: &mut Score, rig: &Rig, j: &Job, d: &Berth, hands: [Hand; 3]) {
    let [mut a, mut b, mut c] = hands;
    let talks = j.awake && j.has & Part::Head.bit() != 0;
    d.holds(s, rig, j, 0.0, 0.0);
    s.fight(0, 0.0, 0.1, if j.awake { 0.25 + 0.4 * j.fight } else { 0.0 });
    for b in ["neck0", "neck1", "minute"] { s.mine(rig.bone(b)); }
    // ---- when it is there: on a beat. How much of the river that is
    let there = secs((j.much.clamp(0.0, 1.0) * all_of_it() / RUNS / BEAT).round().max(6.0));
    let cup = |t: f32| river((there - t).max(0.0) * RUNS);
    let face = |t: f32| towards(HANGS, cup(t))[0];
    // ---- they have come down the fall, and swing from it
    s.sound(0.0, "arm.mill.carrier_stop", Spot::On(d.piece, Vec3::ZERO), 0.7, 0.9);
    d.sways(s, 0.15, 7.0);
    let collar = Spot::on(d.swing, [-0.30, -0.17, 0.05]);
    s.point(&a, Way::Dir(Vec3::new(0.55, 0.35, -0.75)), 0.8);
    s.open(&a, 0.9, 0.5, Ease::Soft);
    s.to(&mut a, collar.off([-0.16, -0.10, 0.22]), 1.1, Ease::Soft);
    s.to(&mut a, collar, 0.30, Ease::Oil);
    s.open(&a, 0.15, 0.2, Ease::Snap);
    s.sound(a.t, "arm.mill.finger", collar, 0.5, 0.7);
    let shoe = Spot::on(d.loops[0], [-0.05, -0.02, 0.0]);
    b.t = 0.5;
    s.point(&b, Way::Dir(Vec3::new(0.72, 0.05, -0.68)), 0.8);
    s.open(&b, 0.9, 0.5, Ease::Soft);
    s.to(&mut b, shoe.off([-0.18, 0.0, 0.16]), 1.2, Ease::Soft);
    s.to(&mut b, shoe, 0.35, Ease::Stalk);
    s.open(&b, 0.20, 0.25, Ease::Soft);
    s.sound(b.t + 0.1, "arm.mill.finger", shoe, 0.4, 0.9);
    looks(s, rig, 0, 0.1, 0.9, them() + Vec3::Y * 0.5);
    looks(s, rig, 1, 0.3, 0.9, them());
    s.say(0.8, Voice::Head, if talks { "whole" } else { "come" });
    if talks { s.say(3.2, Voice::Victim, "here"); }
    // ---- turned that way, and from then on always after it. The dial goes with it, from sixty to nought
    let t0 = b.t.max(a.t);
    let step = secs(1.0);
    let mut t = t0;
    s.go(d.swing, Dof::RY, t, secs(1.5), face(t + secs(1.5)), Ease::Soft);
    s.sound(t, "arm.mill.chain", Spot::On(d.swing, Vec3::ZERO), 0.4, 0.9);
    t += secs(1.5);
    while t < there { let long = step.min(there - t).max(0.05); s.go(d.swing, Dof::RY, t, long, face(t + long), Ease::Line); t += long; }
    let dial = rig.bone("minute");
    s.set(dial, Dof::RZ, 135.0);
    s.go(dial, Dof::RZ, 0.2, 0.8, 135.0 - 270.0 * (1.0 - (there - 1.0) / 60.0).clamp(0.0, 1.0), Ease::Snap);
    s.go(dial, Dof::RZ, 1.0, there - 1.0, -135.0, Ease::Line);
    // ---- the lamp: up, beside them, and held so that it falls on them and not in their eyes
    c.t = 0.9;
    s.point(&c, Way::DOWN, 0.6);
    let up = Spot::at([HANGS[0] - 1.10, 4.30, HANGS[2] + 0.55]);
    s.to(&mut c, up, 1.8, Ease::Soft);
    s.lamp(lamp_on(rig, "glow.lamp"), 2.0, 1.0, 1.3);
    // ---- the one looks after it, the whole way; now and then down at them, whether they can see it too
    let mut q = t0 + 0.3;
    let mut said = 0;
    let near = (there - 9.0).max(t0 + 2.0);
    while q < there - 0.6 {
        let long = secs(1.0);
        looks(s, rig, 1, q, long.min(there - q), cup(q + long));
        q += long;
        if s.dice.chance(0.10) && q < near - 3.0 { looks(s, rig, 1, q, 0.5, them() + Vec3::Y * 0.6); q += 1.4; }
    }
    looks(s, rig, 1, there - 0.6, 0.4, cup(there));
    // ---- and the other looks at them, and never up; and says something, when nothing else is being said
    let mut q = 7.5;
    while q < near - 5.0 {
        s.say(q, Voice::Head, ["far", "talk"][said % 2]);
        said += 1;
        let v = Vec3::new(s.dice.range(-0.2, 0.2), s.dice.range(-0.9, 0.6), 0.0);
        looks(s, rig, 0, q + 0.4, 0.8, them() + v);
        q += s.dice.range(7.0, 9.5);
    }
    s.say(near, Voice::Head, "near");
    // ---- the hand slips, once; and has them again before anybody has said a word
    let from = (t0 + 2.5).max(7.6);
    let mut quiet = from;
    if near - 3.0 > from && s.dice.chance(0.6) {
        let q = s.dice.range(from, near - 3.0);
        a.t = a.t.max(q);
        s.open(&a, 0.6, 0.10, Ease::Out);
        s.to(&mut a, collar.off([-0.05, -0.17, 0.10]), 0.15, Ease::In);
        s.sound(a.t - 0.08, "arm.mill.scrape", collar, 0.6, 1.1);
        s.to(&mut a, collar, 0.20, Ease::Snap);
        s.open(&a, 0.12, 0.10, Ease::Snap);
        s.sound(a.t, "arm.mill.finger", collar, 0.7, 0.75);
        for (i, v) in [3.6f32, -2.4, 1.4, -0.6, 0.0].into_iter().enumerate() { s.go(d.swing, Dof::RZ, q + 0.10 + 0.55 * i as f32, 0.55, v, Ease::Sway); }
        s.cue(q + 0.1, What::Jolt(0.05));
        if j.awake { s.fight(0, q, 0.2, 1.0); s.fight(0, q + 1.1, 1.0, 0.25 + 0.4 * j.fight); }
        quiet = q + 3.0;
    }
    // ---- and the lamp goes out; is shaken; and burns again
    if near - 4.0 > quiet && s.dice.chance(0.6) {
        let (q, light) = (s.dice.range(quiet, near - 4.0), lamp_on(rig, "glow.lamp"));
        c.t = c.t.max(q + 0.7);
        s.lamp(light, q, 0.12, 0.15);
        s.lamp(light, q + 0.12, 0.10, 0.6);
        s.lamp(light, q + 0.22, 0.10, 0.0);
        s.sound(q, "arm.mill.lampgas", Spot::On(rig.arms[c.arm].tool, Vec3::ZERO), 0.4, 0.8);
        for _ in 0..2 { s.to(&mut c, up.off([0.0, -0.13, 0.0]), 0.14, Ease::In); s.sound(c.t, "arm.mill.rattle", up, 0.4, 1.3); s.to(&mut c, up, 0.16, Ease::Out); }
        s.lamp(light, c.t - 0.1, 0.25, 1.3);
    }
    // ---- the lamp goes higher, and is swung to and fro: here. Here
    c.t = c.t.max(near + 0.8);
    for i in 0..4 { s.to(&mut c, Spot::at([HANGS[0] - 1.10 + if i % 2 == 0 { -0.35 } else { 0.35 }, 4.62, HANGS[2] + 0.40]), secs(0.5), Ease::Sway); }
    s.to(&mut c, up.off([0.0, 0.25, 0.0]), 0.5, Ease::Soft);
    // (whoever has an arm left has it lifted for them)
    s.fight(0, near, 1.0, if j.awake { 0.10 } else { 0.0 });
    s.cue(there - 2.2, What::Dread(0.9));
    s.say(there, Voice::Head, "over");
    s.sees(0, 0.3, Some(Spot::at(river((there * 0.5) * RUNS).into())));
    s.sees(0, there - 8.0, Some(Spot::at(RIVER[3])));
    s.say(there + 0.5, Voice::Watcher, "over");
    s.hum(there - 0.4, 2.4, "arm.on.mill.roar", Spot::at(RIVER[3]), 0.35, 1.1);
    // ---- for a beat nobody does anything. Then the hands open, first the one at the shoe
    looks(s, rig, 0, there + 0.2, 0.6, them() + Vec3::Y * 0.6);
    looks(s, rig, 1, there + secs(1.5), 0.9, them());
    goes_on(s, rig, j, d, [a, b, c], there + secs(2.0), "gone");
}
/// Nobody is waited for. A hand stops them for as long as it takes to look up once, and again; and they are let go.
fn lets_them_go(s: &mut Score, rig: &Rig, j: &Job, d: &Berth, hands: [Hand; 3]) {
    let [mut a, b, c] = hands;
    d.holds(s, rig, j, 0.0, 0.0);
    s.fight(0, 0.0, 0.1, if j.awake { 0.25 + 0.4 * j.fight } else { 0.0 });
    for b in ["neck0", "neck1", "minute"] { s.mine(rig.bone(b)); }
    s.set(rig.bone("minute"), Dof::RZ, 135.0);
    s.sound(0.0, "arm.mill.carrier_stop", Spot::On(d.piece, Vec3::ZERO), 0.7, 0.9);
    d.sways(s, 0.15, 7.0);
    let collar = Spot::on(d.swing, [-0.30, -0.17, 0.05]);
    s.point(&a, Way::Dir(Vec3::new(0.55, 0.35, -0.75)), 0.6);
    s.open(&a, 0.9, 0.4, Ease::Soft);
    s.to(&mut a, collar.off([-0.16, -0.10, 0.22]), 0.9, Ease::Soft);
    s.to(&mut a, collar, 0.25, Ease::Oil);
    s.open(&a, 0.15, 0.2, Ease::Snap);
    looks(s, rig, 0, 0.1, 0.8, them() + Vec3::Y * 0.5);
    looks(s, rig, 1, 0.2, 0.7, river(11.0));
    looks(s, rig, 1, 1.4, 0.8, river(2.0));
    s.say(1.6, Voice::Head, "let");
    looks(s, rig, 1, 2.6, 0.7, them());
    goes_on(s, rig, j, d, [a, b, c], secs(3.0), "");
}
/// Let go of, and on by the rail, to where the door is.
fn goes_on(s: &mut Score, rig: &Rig, j: &Job, d: &Berth, hands: [Hand; 3], t: f32, says: &'static str) {
    let [mut a, mut b, mut c] = hands;
    let talks = j.awake && j.has & Part::Head.bit() != 0;
    // (the one at the shoe first, and then the one that has them; or the other way about, and for a moment they hang by a shoe)
    let shoe = s.dice.chance(0.6);
    b.t = b.t.max(t + if shoe { 0.0 } else { 0.55 });
    s.open(&b, 1.0, if shoe { 0.5 } else { 0.3 }, Ease::Soft);
    s.wait(&mut b, if shoe { 0.4 } else { 0.25 });
    s.to(&mut b, Spot::at([HANGS[0] - 0.50, 2.72, HANGS[2] + 0.45]), 0.6, Ease::Soft);
    a.t = a.t.max(t + if shoe { 0.45 } else { 0.0 });
    if !says.is_empty() { s.say(t + 0.2, Voice::Head, says); }
    // (the other one gives them a push, so slight that it might have been none)
    s.open(&a, 0.8, 0.3, Ease::Soft);
    s.to(&mut a, Spot::at([HANGS[0] - 0.42, 4.44, HANGS[2] + 0.36]), 0.35, Ease::Soft);
    let g = a.t.max(b.t - 0.35);
    if talks { s.say(g, Voice::Victim, "go"); s.fight(0, g, 0.5, 0.3 + 0.5 * j.fight); }
    s.go(d.swing, Dof::RY, g, 1.3, 36.0, Ease::Soft);
    for (i, v) in [2.8f32, -2.2, 1.0].into_iter().enumerate() { s.go(d.swing, Dof::RX, g + 0.55 * i as f32, 0.55, v, Ease::Sway); }
    lies(s, &mut b, 1, 1.3);
    lies(s, &mut a, 0, 1.4);
    c.t = c.t.max(g + 0.2);
    s.point(&c, Way::DOWN, 0.5);
    s.to(&mut c, Spot::at([1.60, 3.90, -3.00]), 0.9, Ease::Soft);
    s.home(&mut c, 1.6);
    let e = g + 1.45;
    looks(s, rig, 0, e - 0.4, 0.8, Vec3::new(-0.8, 3.2, -8.0));
    d.takes_away(s, rig, e);
    s.end(a.t.max(b.t).max(c.t));
}
/// With nobody in it: the other one is taken by the collar and turned round, until it looks up as well.
fn has_to_look(s: &mut Score, rig: &Rig) {
    for b in ["neck0", "neck1"] { s.mine(rig.bone(b)); }
    let mut a = s.hand(rig.arm("holds"));
    let n = rig.bone("neck0");
    let collar = Spot::on(n, [0.20, -0.09, 0.10]);
    let far = |t: f32| river((9.0 - t * RUNS).max(1.0));
    looks(s, rig, 1, 0.0, 0.8, Vec3::from(NECKS[0]));
    looks(s, rig, 0, 0.0, 0.6, Vec3::new(1.0, 1.3, -2.4));
    s.point(&a, Way::Dir(Vec3::new(-0.75, -0.1, -0.65)), 0.7);
    s.open(&a, 0.9, 0.4, Ease::Soft);
    s.to(&mut a, collar.off([0.24, 0.0, 0.16]), 1.4, Ease::Soft);
    s.to(&mut a, collar, 0.4, Ease::Stalk);
    s.open(&a, 0.1, 0.25, Ease::Snap);
    s.sound(a.t, "arm.mill.collar", collar, 0.4, 0.8);
    s.say(a.t - 0.4, Voice::Head, "look");
    // ---- not at once: twice it goes back
    let t = a.t + 0.4;
    looks(s, rig, 0, t, 0.7, Vec3::new(0.4, 3.4, -6.0));
    looks(s, rig, 0, t + 0.9, 0.5, Vec3::new(1.0, 1.8, -3.2));
    looks(s, rig, 0, t + 1.7, 1.1, far(t + 2.8));
    s.sound(t + 1.7, "arm.mill.joint", collar, 0.45, 0.8);
    let mut q = t + 2.8;
    while q < t + 7.0 { looks(s, rig, 0, q, 1.0, far(q + 1.0)); looks(s, rig, 1, q, 1.0, far(q + 1.0)); q += 1.0; }
    s.deed(q - 1.0, Deed::Serve(0));
    a.t = q;
    s.open(&a, 0.9, 0.3, Ease::Out);
    s.to(&mut a, collar.off([0.20, 0.0, 0.16]), 0.5, Ease::Soft);
    s.home(&mut a, 1.4);
    looks(s, rig, 0, q + 0.6, 1.0, Vec3::new(1.0, 1.4, -2.2));
    s.end(a.t + 0.2);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// However long it is until then, they let go of nobody before both are there, on a beat; and never hold on to anybody for longer than a minute and a few breaths.
    #[test]
    fn nobody_is_let_go_before_both_of_them_are_there() {
        let spec = Spec::default();
        let rig = MAKE.bones(&spec);
        for much in [0.0f32, 0.1, 0.33, 0.5, 0.8, 1.0] {
            let s = score(&rig, &spec, &Job { seed: 4, has: 2, tall: 1.65, much, ..Default::default() });
            let over = s.cues.iter().find(|c| matches!(c.what, What::Say(Voice::Head, "over"))).expect("it is said").t;
            let goes = s.cues.iter().find(|c| matches!(c.what, What::Deed(Deed::Pass(0)))).expect("they go").t;
            assert!(goes > over + 1.0 && goes < over + 6.0, "{much}: {over} {goes}");
            assert!((over / BEAT - (over / BEAT).round()).abs() < 1e-3 && goes < 66.0, "{much}: {over} {goes}");
        }
    }
}
