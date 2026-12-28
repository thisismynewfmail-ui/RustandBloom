//! A loom, and in place of cloth somebody, with bright threads going from them to eight turning reels. (-14; runs it: staff)
//!
//! The wire is drawn out of them alive, over the hooks of two combs that go up and down by turns, and wound up below. A limb goes with its thread as long as there is any of it in it:
//! so they dance for the loom, in time to somebody else's tune, and tread it with their own feet; and what has run out hangs. One spoke of the wheel is an arm. Its finger
//! beckons whenever it comes over the top.
//!
//! `out.0`: the rail. Staff stands before it at -x. `Job.at`: whom they are made to wave to, by those who like that sort of thing.

use super::drain::aside;
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Feeling, Part, J};
use crate::dice::{mix, stir};
use crate::kit::{F, Id, P3};
use crate::phrases::Hands;
use crate::rig::{Cord, Join, Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{PI, TAU};
use Temper::*;
use Voice::{Staff as St, Victim as V, Watcher as W};

pub const MAKE: Make = Make {
    id: "unwind",
    name: "the bobbins",
    sort: Sort::Station,
    room: [6.6, 4.8, 5.8],
    options: &[
        Choice { id: "hands", name: "The hands", about: "Thread by thread. As each runs out a finger closes.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "all", name: "All of it", about: "Hands, elbows, shoulders, hips. They tread the loom themselves.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "still", name: "Only what moves", about: "They feel all of it and lift nothing.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "numb", name: "Only what feels", about: "It does not hurt any more. It is not on the list.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "rewind", name: "Wound back", about: "For our own, and for yours.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.3, 14.0, 4.0, 8.4],
};

const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    // ---- whoever hangs there
    l(V, "here", Any, "Is that for cloth? There is no cloth on it."),
    l(V, "here", Talks, "My first people had one of these. A smaller one. It stood by the window."),
    l(V, "here", Pleads, "I still have work for my hands. You can ask them. They will say so."),
    l(V, "here", Proud, "Do not pull. I can hold them out by myself."),
    l(V, "here", Warns, "{next}, make a fist and keep it. It takes her longer to find the ends."),
    l(V, "here", Fights, "Those stay where they are. Those are what I hit with."),
    l(V, "end", Any, "It is so thin. I had thought there would be more to it."),
    l(V, "end", Talks, "What does that one do? No, do not tell me. I shall find out."),
    l(V, "end", Pleads, "Not the right one. I write with the right one."),
    l(V, "end", Bargains, "Leave me the thumbs. One can do nearly everything with thumbs."),
    l(V, "end", Numb, "It tickles. How odd that it tickles."),
    l(V, "dance", Any, "I am not doing this."),
    l(V, "dance", Any, "That was not me. That was not me either."),
    l(V, "dance", Talks, "I never learnt it. I was always asked to stand by the wall and hold the coats."),
    l(V, "dance", Pleads, "Not so high. Please. It does not go so high."),
    l(V, "dance", Fights, "Stop my feet. Somebody stop my feet!"),
    l(V, "dance", Proud, "If I have to, then in time."),
    l(V, "gone", Any, "I have told it to open. It does not open."),
    l(V, "gone", Talks, "That one was for the piano. I only ever played it with that one."),
    l(V, "gone", Pleads, "Could you lift it up for me? I should like to see it."),
    l(V, "gone", Numb, "There it goes. It was a good hand."),
    l(V, "feels", Any, "I feel that. I feel all of that. Why can I not take it away?"),
    l(V, "feels", Pleads, "Ask me first. I cannot move it, but I am still there. Ask me first."),
    l(V, "feels", Proud, "Yes. That hurt. You may write it down and go on."),
    l(V, "calm", Any, "Oh. It has stopped. I had not known how loud it was."),
    l(V, "calm", Soft, "Thank you. You had no call to do that."),
    l(V, "calm", Talks, "Is this how it is for other people? All the time?"),
    l(V, "again", Any, "Look at that. It does what I tell it."),
    l(V, "again", Talks, "They have put the little finger where the ring finger was. I do not mind."),
    l(V, "again", Pleads, "A little more. I cannot feel the left foot yet. A little more."),
    // ---- whoever works it
    l(St, "finds", Exact, "The end is always under the thumb. One has only to know."),
    l(St, "finds", Fond, "There you are. You are always so shy, the first ones."),
    l(St, "finds", Sour, "Whoever wound this one was in a hurry."),
    l(St, "finds", Soft, "I shall go slowly. It wants to come by itself, really."),
    l(St, "metres", Exact, "There are two hundred and twelve metres in one of you. People are always surprised."),
    l(St, "metres", Fond, "Good wire. Somebody has been careful with you. It runs like honey."),
    l(St, "metres", Sour, "Knots. Nothing but knots. You have been worrying."),
    l(St, "metres", Soft, "It goes into the bells, most of it. And a few of the doors. You will be opening doors."),
    l(St, "finger", Exact, "That one is the little finger."),
    l(St, "finger", Fond, "And that was the one you point with. You have pointed a great deal."),
    l(St, "finger", Soft, "That was the ring finger. Was there ever a ring?"),
    l(St, "finger", Sour, "Four. Next hand."),
    l(St, "tune", Any, "One, two, three. Mind the turn."),
    l(St, "tune", Fond, "You are light on your feet, {name}. Some of them only stamp."),
    l(St, "tune", Exact, "Left with right. It balances the wheel."),
    l(St, "tune", Sour, "Do not think. When they think, it tears."),
    l(St, "wave", Any, "Somebody has come to see you. Wave."),
    l(St, "wave", Fond, "And a curtsey. There. Now that was a nice one."),
    l(St, "break", Any, "It has gone. Hold still, I have the end between my fingers."),
    l(St, "break", Sour, "That is what comes of pulling."),
    l(St, "tests", Exact, "Lift, please. No. Good."),
    l(St, "tests", Fond, "I pinch, and you tell me. You need not be brave."),
    l(St, "tests", Soft, "I have to try it. I am sorry. That is the last time."),
    l(St, "quietly", Soft, "This is not on the list. If anybody asks, I took the wrong bobbin."),
    l(St, "quietly", Any, "You said good evening to me. Nobody does. Hold still."),
    l(St, "back", Exact, "Wound back. It will be stiff until Thursday."),
    l(St, "back", Fond, "In again, in again. I do so seldom get to do it this way."),
    l(St, "back", Sour, "It never goes in as it came out. Do not complain to me."),
    // ---- whoever looks on
    l(W, "dancing", Any, "Who is that dancing?"),
    l(W, "dancing", Soft, "Do not wave back. It only encourages her."),
];

// ------------------------------------------------------------------------------------------------ how it is made

const N: usize = 8;
/// Where the hooks are, thread by thread: the even ones on the comb in front, the others on the one behind. And the reels below them.
fn hook_x(i: usize) -> f32 {
    -2.10 + 0.60 * i as f32
}
const COMB: [P3; 2] = [[0.0, 3.06, 0.04], [0.0, 3.10, 0.24]];
const REEL: [f32; 2] = [0.96, 1.16];
/// The bar their ends hang over when there is nobody.
const CARD: P3 = [0.0, 2.30, -0.06];
fn card(i: usize) -> Vec3 {
    Vec3::new(hook_x(i) * 0.86, CARD[1] - 0.12 - 0.05 * ((i * 3) % 4) as f32, CARD[2] - 0.05)
}
/// The wheel: its middle, and how large.
const WHEEL: P3 = [2.30, 1.38, -0.10];
const WR: f32 = 0.94;
/// So many links to a thread, on this side of the hook and on that.
const NEAR: usize = 9;
const FAR: usize = 5;

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let brass = if black { S::STEEL } else { S::BRASS };
    let wire = S::COPPER.glow(0.34).lit(1.30).rust(0.0, 5.0);
    // ---- a floor of boards, worn where whoever works it stands
    k.stand([0.0, 0.0, 0.45], [6.1, 0.09, 3.6], S::PLATE_DARK).clad(F::Top, S::SLATS.lit(0.8));
    k.beam([-3.0, 0.06, -1.36], [3.0, 0.06, -1.36], 0.07, 0.10, brass);
    // ---- two sides like harps, that have grown a backbone
    k.both(|k| {
        k.gut(&[(Vec3::new(2.86, 0.05, 0.10), 0.17), (Vec3::new(2.88, 0.9, 0.02), 0.13), (Vec3::new(2.90, 2.1, 0.06), 0.11), (Vec3::new(2.88, 3.2, 0.30), 0.12), (Vec3::new(2.84, 3.86, 0.72), 0.15), (Vec3::new(2.84, 3.98, 1.20), 0.14), (Vec3::new(2.86, 3.5, 1.70), 0.12), (Vec3::new(2.88, 2.0, 1.92), 0.12), (Vec3::new(2.88, 0.05, 1.96), 0.18)], 8, S::BLACK_IRON);
        k.spine(&[[3.04, 0.4, 0.00], [3.08, 1.6, -0.05], [3.08, 2.8, 0.10], [3.02, 3.8, 0.55]], [1.0, 0.0, -0.4], 0.26, 0.18, bone);
        k.beam([2.88, 1.10, 0.06], [2.88, 1.10, 1.92], 0.10, 0.14, S::IRON);
        k.tendons([2.86, 3.86, 0.80], [2.88, 1.14, 0.30], [2.88, 1.14, 1.70], 5, 0.026, S::SINEW_DARK);
        k.stand([2.88, 0.05, 1.02], [0.36, 0.16, 2.3], S::BLACK_IRON);
        k.block([2.92, 0.0, 1.0], [0.5, 4.0, 2.2]);
    });
    k.ibeam([-2.90, 3.92, 0.80], [2.90, 3.92, 0.80], 0.20, 0.28, S::BLACK_IRON);
    k.beam([-2.88, 0.74, 1.16], [2.88, 0.74, 1.16], 0.34, 0.12, S::BLACK_IRON);
    k.beam([-2.88, 3.44, 0.30], [2.88, 3.44, 0.30], 0.07, 0.10, S::IRON);
    // (a lamp under the beam: the copper shines by it)
    k.part("lamp", [0.0, 3.78, -0.14], |k| { k.lathe([0.0, 0.04, 0.0], [0.0, -1.0, 0.0], &[[0.05, 0.0], [0.10, 0.05], [0.26, 0.14], [0.27, 0.19]], 12, if black { S::PLATE_DARK } else { S::ENAMEL_GREEN }); k.lathe([0.0, -0.10, 0.0], [0.0, -1.0, 0.0], &[[0.10, 0.0], [0.12, 0.05], [0.05, 0.12]], 9, if black { S::LAMP_COLD } else { S::LAMP_AMBER.lit(1.1) }); k.lamp([0.0, -0.45, -0.25], if black { [0.45, 0.72, 0.95] } else { [1.0, 0.72, 0.38] }, 5.6); });
    k.gut(&[(Vec3::new(0.0, 3.82, -0.14), 0.026), (Vec3::new(0.0, 3.96, 0.10), 0.026), (Vec3::new(0.0, 4.00, 0.70), 0.030)], 5, S::IRON);
    // ---- the two combs, and the rods they go up and down on
    for (c, (n, at)) in ["comb.a", "comb.b"].into_iter().zip(COMB).enumerate() {
        k.part(n, at, |k| {
            k.beam([-2.62, 0.0, 0.0], [2.62, 0.0, 0.0], 0.07, 0.085, brass);
            for i in 0..27 {
                let x = -2.50 + 0.1925 * i as f32;
                k.gut(&[(Vec3::new(x, 0.03, 0.0), 0.020), (Vec3::new(x, -0.12, -0.05), 0.017), (Vec3::new(x, -0.20, -0.11), 0.010), (Vec3::new(x, -0.17, -0.16), 0.004)], 4, bone);
            }
            for i in (c..N).step_by(2) { let x = hook_x(i); k.gut(&[(Vec3::new(x, 0.02, -0.01), 0.030), (Vec3::new(x, -0.14, -0.06), 0.026), (Vec3::new(x, -0.21, -0.13), 0.018), (Vec3::new(x, -0.15, -0.19), 0.006)], 5, S::STEEL); }
            for x in [-2.30f32, 2.30] { k.tube([x, 0.0, 0.0], [x, 1.05, 0.0], 0.026, 6, S::ROD); }
        });
    }
    for x in [-2.30f32, 2.30] { for z in [COMB[0][2], COMB[1][2]] { k.tube([x, 3.40, z], [x, 3.56, z], 0.045, 7, S::IRON); } k.beam([x, 3.48, 0.0], [x, 3.62, 0.80], 0.07, 0.07, S::IRON); }
    // ---- what beats up the cloth: a grid of long teeth, that swings forward to their back
    k.part("reed", [0.0, 3.72, 0.66], |k| {
        k.tube([-1.62, 0.0, 0.0], [1.62, 0.0, 0.0], 0.050, 7, S::STEEL);
        for x in [-1.50f32, 1.50] { k.beam([x, 0.0, 0.0], [x, -1.98, 0.0], 0.07, 0.10, S::BLACK_IRON); }
        k.beam([-1.55, -0.56, 0.0], [1.55, -0.56, 0.0], 0.06, 0.08, S::BLACK_IRON);
        for i in 0..27 { let x = -1.36 + 0.1046 * i as f32; let q = 0.10 * (i as f32 / 26.0 * PI).sin(); k.gut(&[(Vec3::new(x, -0.55, 0.0), 0.021), (Vec3::new(x, -1.20, -0.03), 0.019), (Vec3::new(x, -1.78 - q, -0.02), 0.012), (Vec3::new(x, -1.96 - q, 0.02), 0.003)], 4, bone); }
    });
    for x in [-1.62f32, 1.62] { k.beam([x, 3.72, 0.66], [x, 3.80, 0.80], 0.10, 0.10, S::IRON); }
    // ---- the reels on their spindles, each with somebody's name on it
    for i in 0..N {
        let x = hook_x(i);
        k.tube([x, 0.78, REEL[1]], [x, REEL[0] + 0.78, REEL[1]], 0.024, 6, S::STEEL);
        k.stand([x, 0.80, REEL[1]], [0.16, 0.10, 0.16], S::IRON);
        k.cube([x, 0.74, REEL[1] - 0.182], [0.24, 0.10, 0.012], S::ENAMEL).draw(F::Front, |t, d| { for u in 1..t.w - 1 { if d.chance(0.6) { t.lift(u, 1, -8.0); } } });
        k.part(&format!("reel{i}"), [x, REEL[0], REEL[1]], |k| {
            for y in [0.0f32, 0.62] { k.lathe([0.0, y - 0.02, 0.0], [0.0, 1.0, 0.0], &[[0.23, 0.0], [0.262, 0.012], [0.262, 0.030], [0.23, 0.042]], 12, S::HIDE); }
            k.tube([0.0, 0.0, 0.0], [0.0, 0.62, 0.0], 0.055, 7, bone);
            // (three pins, so that one sees it turn; and an end that ticks round when it has run out)
            for q in 0..3 { let a = q as f32 / 3.0 * TAU; k.tube([a.cos() * 0.17, 0.62, a.sin() * 0.17], [a.cos() * 0.17, 0.68, a.sin() * 0.17], 0.018, 5, brass); }
        });
        let on = k.bones.len() as Id - 1;
        k.on(on, |k| { k.part(&format!("wound{i}"), [0.0, 0.03, 0.0], |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.150, 0.0], [0.200, 0.10], [0.200, 0.46], [0.150, 0.56]], 12, S::COIL.lit(1.15)); }); });
    }
    // ---- the wheel. Eight spokes are bone; the ninth is an arm that somebody could spare
    for z in [-0.12f32, 0.14] { k.taper([WHEEL[0], 0.05, WHEEL[2] + z * 2.6], [0.34, 0.16], [WHEEL[0], WHEEL[1] + 0.08, WHEEL[2] + z * 1.5], [0.14, 0.07], S::BLACK_IRON); }
    let wheel = k.part("wheel", WHEEL, |k| {
        k.tube([0.0, 0.0, -0.24], [0.0, 0.0, 0.26], 0.050, 8, S::STEEL);
        k.lathe([0.0, 0.0, -0.075], [0.0, 0.0, 1.0], &[[0.10, 0.0], [0.15, 0.03], [0.15, 0.12], [0.10, 0.15]], 9, S::IRON);
        let n = 20;
        for i in 0..n { let (a, b) = (i as f32 / n as f32 * TAU, (i as f32 + 1.0) / n as f32 * TAU); k.beam([a.cos() * WR, a.sin() * WR, 0.0], [b.cos() * WR, b.sin() * WR, 0.0], 0.085, 0.095, if i % 5 == 0 { S::IRON } else { bone }); }
        for i in 1..9 { let a = i as f32 / 9.0 * TAU + PI * 0.5; let d = Vec3::new(a.cos(), a.sin(), 0.0); k.gut(&[(d * 0.11, 0.040), (d * 0.30, 0.026), (d * 0.62, 0.024), (d * (WR - 0.02), 0.040)], 6, bone); }
        // (it holds on to the hub, and is bolted to the rim by the shoulder)
        let shell = S::SHELL.rust(0.12, 4.0);
        k.gut(&[(Vec3::new(0.0, WR - 0.01, 0.0), 0.058), (Vec3::new(0.0, 0.66, 0.02), 0.050), (Vec3::new(0.0, 0.55, 0.03), 0.040)], 7, shell);
        k.tube([-0.05, 0.53, 0.03], [0.05, 0.53, 0.03], 0.042, 7, S::IRON);
        k.gut(&[(Vec3::new(0.0, 0.52, 0.03), 0.040), (Vec3::new(0.0, 0.38, 0.02), 0.044), (Vec3::new(0.0, 0.24, 0.0), 0.034)], 7, shell);
        k.cube([0.0, 0.19, -0.02], [0.075, 0.10, 0.05], shell);
        k.bolt([0.0, WR - 0.03, -0.05], [0.0, 0.0, -1.0], 0.022, S::STEEL);
    });
    // its finger, out over the spokes, at the wrist of it
    k.on(wheel, |k| {
        let f = k.part("finger", [0.03, 0.235, -0.050], |k| { k.tube([-0.012, 0.0, 0.0], [0.012, 0.0, 0.0], 0.013, 5, S::IRON); k.gut(&[(Vec3::ZERO, 0.013), (Vec3::new(0.0, 0.03, -0.045), 0.012)], 5, S::SHELL); });
        k.on(f, |k| { k.part("finger.a", [0.0, 0.032, -0.048], |k| { k.gut(&[(Vec3::ZERO, 0.012), (Vec3::new(0.0, 0.020, -0.030), 0.011), (Vec3::new(0.0, 0.032, -0.056), 0.007)], 5, S::SHELL); }); });
        k.tube([0.34, 0.0, -0.05], [0.34, 0.0, -0.17], 0.026, 6, S::STEEL);
    });
    // ---- the box the treadles come out of, and a rod to it from the wheel
    k.stand([0.0, 0.05, -0.74], [0.86, 0.30, 0.62], S::BLACK_IRON).band(F::Sides, 0.0, 0.07, S::HAZARD);
    let rock = k.part("rock", [0.72, 0.24, -0.62], |k| { k.tube([0.0, 0.0, -0.08], [0.0, 0.0, 0.08], 0.05, 7, S::STEEL); k.beam([-0.30, 0.0, 0.0], [0.62, 0.02, 0.0], 0.05, 0.08, S::IRON); });
    k.stand([0.72, 0.05, -0.62], [0.16, 0.20, 0.10], S::IRON);
    k.ram_between("pitman", rock, [0.58, 0.02, -0.02], wheel, [0.34, 0.0, -0.14], 0.030, 0.78);
    for (n, x) in [("pedal.l", -0.17f32), ("pedal.r", 0.17)] {
        k.part(n, [x, 0.72, -0.72], |k| {
            k.tube([0.0, -0.66, 0.0], [0.0, -0.02, 0.0], 0.026, 6, S::ROD);
            k.cube([0.0, 0.0, -0.03], [0.13, 0.030, 0.30], S::TREAD);
            k.gut(&[(Vec3::new(-0.066, 0.0, -0.02), 0.012), (Vec3::new(-0.070, 0.09, -0.03), 0.012), (Vec3::new(0.0, 0.125, -0.03), 0.013), (Vec3::new(0.070, 0.09, -0.03), 0.012), (Vec3::new(0.066, 0.0, -0.02), 0.012)], 5, S::HIDE);
        });
    }
    // ---- what has been woven of it hangs at the side: rows of people hand in hand
    k.beam([-2.92, 3.42, -0.10], [-2.12, 3.42, -0.10], 0.05, 0.05, brass);
    k.beam([-2.90, 3.42, -0.10], [-2.88, 3.30, 0.28], 0.05, 0.05, S::IRON);
    k.sheet([-2.88, 3.42, -0.135], [0.72, 0.0, 0.0], [0.0, -2.35, -0.05], S::NEST.lit(0.62)).draw(F::Skin, people);
    // ---- the bar, and the ends of the threads that hang over it
    let bar = k.part("card", CARD, |k| { k.beam([-2.05, 0.0, 0.0], [2.05, 0.0, 0.0], 0.045, 0.045, bone); for x in [-2.05f32, 2.05] { k.beam([x, 0.0, 0.0], [x * 1.36, 0.10, 0.18], 0.04, 0.04, S::IRON); } });
    let _ = bar;
    // (before the threads and the hands: they have to know where the cuffs are)
    dock::build(k, s);
    let combs = [bone_of(k, "comb.a"), bone_of(k, "comb.b")];
    for i in 0..N {
        let end = k.part(&format!("end{i}"), card(i).into(), |k| { k.gut(&[(Vec3::new(0.0, 0.03, 0.0), 0.012), (Vec3::new(0.0, 0.0, 0.0), 0.020), (Vec3::new(0.0, -0.035, -0.005), 0.010), (Vec3::new(0.0, -0.050, -0.030), 0.003)], 5, brass); });
        let hook = [hook_x(i), -0.20, -0.13];
        thread(k, &format!("near{i}"), (combs[i % 2], hook), (end, [0.0, 0.02, 0.0]), NEAR, 2.45, wire);
        thread(k, &format!("far{i}"), (0, [hook_x(i) + 0.13, REEL[0] + 0.36, REEL[1] - 0.12]), (combs[i % 2], hook), FAR, 2.30, wire);
    }
    // ---- the hands: one that finds ends, and one that bites them off
    k.bare = true;
    k.beam([0.60, 3.92, 0.80], [0.60, 3.92, 0.42], 0.14, 0.16, S::IRON);
    k.beam([-0.98, 3.92, 0.80], [-0.98, 3.92, 0.42], 0.14, 0.16, S::IRON);
    k.arm("pick", [0.60, 3.86, 0.42], [180.0, 0.0, 0.0], Size { upper: 1.42, fore: 1.36, heft: 0.115 }, if black { Look::Insect } else { Look::Bone }, Tool::Hand(0.21));
    k.arm("cut", [-0.98, 3.86, 0.42], [180.0, 0.0, 0.0], Size { upper: 1.20, fore: 1.12, heft: 0.105 }, Look::Insect, Tool::Shears(0.20));
    k.bare = false;
    k.block([0.0, 0.0, 1.16], [5.2, 1.7, 0.6]);
    k.block([0.0, 0.0, -0.74], [0.9, 0.4, 0.7]);
    k.block([WHEEL[0], 0.0, WHEEL[2]], [1.9, 2.3, 0.5]);
}
fn bone_of(k: &Bench, name: &str) -> Id {
    k.bones.iter().position(|b| b.name == name).expect("it has just been made") as Id
}
/// A wire that is always tight: links so long that they still touch when it is `far` long.
fn thread(k: &mut Bench, name: &str, a: (Id, P3), b: (Id, P3), n: usize, far: f32, m: crate::paint::Stuff) {
    let l = far / n as f32;
    let one = k.cast(|k| { let ring = |y: f32| Bench::round(Vec3::Y * y, Vec3::Y, 0.0115, 4); k.skin(&[ring(-l * 0.51), ring(l * 0.51)], [false, false], m); });
    let links: Vec<Id> = (0..n).map(|i| k.free_bone(format!("{name}.{i}"))).collect();
    for q in &links { k.on(*q, |k| k.put(&one, Affine3A::IDENTITY)); }
    k.joins.push(Join::Cord(Cord { links, a: (a.0, a.1.into(), Vec3::NEG_Y), b: (b.0, b.1.into(), Vec3::Y), long: 0.0, stiff: 0.0, hang: 0.0, chain: false, live: 0.0 }));
}
/// Little people, row under row, hand in hand. The last row is not finished.
fn people(t: &mut crate::paint::Tile, d: &mut crate::dice::Dice) {
    for v in 0..t.h { for u in 0..t.w { if v % 2 == 0 { t.lift(u, v, -0.8); } } }
    let mut y = 3;
    while y + 9 < t.h {
        for i in 0..t.w / 6 {
            let x = 6 * i + 1;
            if y + 20 > t.h && i > t.w / 9 { break; }
            // a head, a body with its arms out, two legs
            for (u, v) in [(2, 0), (2, 2), (0, 3), (1, 3), (2, 3), (3, 3), (4, 3), (2, 4), (2, 5), (1, 6), (3, 6), (1, 7), (3, 7)] { if d.chance(0.94) { t.lift(x + u, y + v, 6.5); } }
        }
        y += 11;
    }
}

// ------------------------------------------------------------------------------------------------ what it does by itself

fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let s = mix(n.seed as u64 ^ 0x1007);
    let c = n.clock;
    let e = n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -5.0));
    let near = n.clocks.near;
    let there = since(near, 0.55, 1.6);
    let idle = n.t.is_none() as u8 as f32;
    // ---- the wheel runs on, slower, and is trodden up again; the arm in it beckons whenever it comes over the top
    let turns = n.run * 0.085 + 0.055 * (n.run * 0.31).sin();
    p.turn(rig.bone("wheel"), Vec3::Z, -turns * 360.0 * (1.0 - there) - there * (turns * 360.0).div_euclid(360.0) * 360.0);
    let top = (turns.rem_euclid(1.0) - 0.5).abs() * 2.0;
    let beck = (soft((top - 0.80) / 0.08) * (0.5 - 0.5 * (c * 5.2).cos())).max(there * (0.5 - 0.5 * (c * 4.2).cos()));
    p.turn(rig.bone("finger"), Vec3::X, -10.0 - 34.0 * beck);
    p.turn(rig.bone("finger.a"), Vec3::X, -8.0 - 62.0 * beck);
    // ---- the combs go with it by a hair, and the grid trembles
    let u = (turns * TAU).sin() * 0.035 * (1.0 - there) * idle;
    p.slide(rig.bone("comb.a"), Vec3::Y * u);
    p.slide(rig.bone("comb.b"), Vec3::Y * -u);
    p.turn(rig.bone("rock"), Vec3::Z, 0.0);
    p.turn(rig.bone("reed"), Vec3::X, stir(c * 0.8, s) * 0.8 + 7.0 * there);
    p.turn(rig.bone("lamp"), Vec3::X, stir(c * 0.3, s ^ 1) * 2.0);
    for i in 0..N {
        // one reel is always a little restless
        let one = soft((stir(c * 0.17 + i as f32 * 3.1, s ^ 2) - 0.35) * 3.0);
        p.turn(rig.bone(&format!("reel{i}")), Vec3::Y, (stir(c * 0.23, s ^ (10 + i as u64)) * 160.0) + 20.0 * one * (c * 7.0).sin());
        let w = rig.bone(&format!("wound{i}"));
        let much = 0.62 + 0.30 * crate::dice::at(i as i32, 3, s);
        p.grow[w as usize] *= Vec3::new(much, 1.0, much);
        // ---- the ends hang and sway like weed. When somebody comes near they rise, one after another, and point at them; and they go on pointing wherever that one walks
        let k = soft((near - 0.06 * ((i * 5) % N) as f32) / 0.8) * (near >= 0.0) as u8 as f32 + since(near, 0.1, 1.8) * (near < 0.0) as u8 as f32;
        let from = card(i);
        let d = (e + Vec3::new(0.0, -0.25, 0.0) - from).normalize_or(Vec3::NEG_Z);
        let far = 1.02 + 0.10 * stir(c * 0.6, s ^ (20 + i as u64));
        let sway = Vec3::new(stir(c * 0.42, s ^ (30 + i as u64)) * 0.10, stir(c * 0.35, s ^ (40 + i as u64)) * 0.04, stir(c * 0.39, s ^ (50 + i as u64)) * 0.07);
        let live = Vec3::new(stir(c * 1.7, s ^ (60 + i as u64)), stir(c * 1.5, s ^ (70 + i as u64)), 0.0) * 0.07;
        let b = rig.bone(&format!("end{i}"));
        p.slide(b, sway * (1.0 - k) + (d * far + live + Vec3::Y * 0.10) * k);
        p.turn[b as usize] = Quat::IDENTITY.slerp(Quat::from_rotation_arc(Vec3::NEG_Y, d), k) * p.turn[b as usize];
    }
    // ---- the hand winds a loose end round two fingers, and undoes it again; it holds one out to whoever is there. The shears try themselves
    let round = c * 2.6;
    let winds = soft((stir(c * 0.12, s ^ 80) + 0.2) * 3.0) * (1.0 - there);
    let home = Vec3::new(0.72, 2.40, -0.02);
    let at = home + Vec3::new(stir(c * 0.2, s ^ 81) * 0.08, stir(c * 0.17, s ^ 82) * 0.08, 0.0) + Vec3::new(round.cos(), round.sin(), 0.0) * 0.035 * winds;
    let gives = Vec3::new(0.52, 1.96, -0.62);
    let gives = gives + (e - gives).normalize_or(Vec3::NEG_Z) * 0.34;
    let at = at.lerp(gives, there);
    p.reach[rig.arm("pick")] = Some(Reach { from: Spot::At(at), to: Spot::At(at), mix: 1.0, arc: Vec3::ZERO, way: (Way::dir([-0.25, -1.0, -0.45]), Way::dir([-0.1, -0.05, -1.0]), there), roll: 60.0 * winds * round.sin() + 175.0 * there, open: 0.30 + 0.12 * stir(c * 0.9, s ^ 83) + 0.10 * there, shake: Vec3::ZERO });
    let home = Vec3::new(-0.86, 2.62, 0.04);
    let at = home + Vec3::new(stir(c * 0.23, s ^ 84) * 0.07, stir(c * 0.19, s ^ 85) * 0.07, 0.0) + (e - home).normalize_or(Vec3::NEG_Z) * 0.22 * there;
    let snip = soft((stir(c * 0.21, s ^ 86) - 0.35) * 5.0).max(there * soft((stir(c * 0.6, s ^ 87) - 0.1) * 4.0));
    p.reach[rig.arm("cut")] = Some(Reach { from: Spot::At(at), to: Spot::At(at), mix: 1.0, arc: Vec3::ZERO, way: (Way::dir([0.1, -1.0, -0.3]), Way::To(Spot::At(e)), there), roll: 90.0 + 30.0 * stir(c * 0.3, s ^ 88), open: 0.12 + 0.55 * snip * (0.5 + 0.5 * (c * 9.0).sin()), shake: Vec3::ZERO });
    dock::habit(rig, p, n);
}

// ------------------------------------------------------------------------------------------------ what it does with somebody

struct Play<'a> {
    rig: &'a Rig,
    j: &'a Job,
    s: Score,
    d: dock::Dock,
    m: Hands,
    pick: Hand,
    cut: Hand,
    combs: [Id; 2],
    pedals: [Id; 2],
    ends: [Id; N],
    /// how far the wheel has come, in half turns; which comb is up
    turns: f32,
    up: f32,
    /// until when the loom has something to do
    busy: f32,
    /// how far their arms go up and down with it
    high: f32,
    /// which threads are out of whoever it is and on the hooks, and how much is on each reel
    on: [bool; N],
    wound: [f32; N],
    /// what they still have the use of
    lives: [bool; 4],
}

impl Play<'_> {
    fn has(&self, p: Part) -> bool {
        self.j.has & p.bit() != 0
    }
    fn awake(&self) -> bool {
        self.j.awake && self.has(Part::Head)
    }
    fn kind(&self) -> bool {
        self.j.cruel < 0.34
    }
    fn hard(&self) -> bool {
        self.j.cruel > 0.62
    }
    fn say(&mut self, t: f32, who: Voice, about: &'static str) {
        if self.j.awake || who != Voice::Victim { self.s.say(t, who, about); }
    }
    fn alive(&mut self, t: f32, secs: f32, fight: f32) {
        self.s.fight(0, t, secs, if self.j.awake { fight } else { 0.0 });
    }
    fn lids(&mut self, t: f32, secs: f32, to: f32) {
        if self.awake() { for e in 0..2 { self.s.lid(0, e, t + 0.05 * e as f32, secs, Some(to)); } }
    }
    /// The place on a comb their wrist hangs from: it goes where that goes.
    fn wrist(&self, i: usize, out: f32) -> Spot {
        let x = [-1.0f32, 1.0][i];
        let k = self.j.tall / 1.65;
        let c = COMB[i];
        Spot::On(self.combs[i], Vec3::new(x * (0.40 + out), 1.42 + 0.47 * k, -0.90) - Vec3::from(c))
    }
    fn pedal(&self, i: usize) -> Spot {
        Spot::On(self.pedals[i], Vec3::new(0.0, 0.095, 0.02))
    }
    /// The frame lets go of whatever the loom is going to have: wrists, and feet.
    fn hands_over(&mut self, t: f32, arms: bool, legs: bool) -> f32 {
        let mut end = t;
        if arms { for (i, w) in [J::WristL, J::WristR].into_iter().enumerate() {
            let t0 = t + 0.35 * i as f32;
            self.d.lets_go(&mut self.s, w, t0);
            let at = self.wrist(i, 0.0);
            self.s.pin(0, w, t0 + 0.05, 0.7, at, 1.0, Ease::Soft);
            end = end.max(t0 + 0.75);
        } }
        if legs { for (i, a) in [J::AnkleL, J::AnkleR].into_iter().enumerate() {
            let t0 = t + 0.2 + 0.3 * i as f32;
            self.d.lets_go(&mut self.s, a, t0);
            let at = self.pedal(i);
            self.s.pin(0, a, t0 + 0.05, 0.6, at, 1.0, Ease::Soft);
            self.s.sound(t0 + 0.6, "arm.mill.latch", at, 0.4, 0.9);
            end = end.max(t0 + 0.65);
        } }
        end
    }
    /// The end of a thread goes from the bar to a place on them. By itself: it knows the way.
    fn finds(&mut self, i: usize, t: f32, secs: f32, at: Spot) -> f32 {
        let b = self.ends[i];
        let o = [self.s.dice.range(-0.25, 0.25), self.s.dice.range(0.05, 0.25), self.s.dice.range(-0.35, -0.10)];
        // (it stops short, and looks)
        let t1 = self.s.rides(self.rig, b, t, secs * 0.7, at.off([0.02, 0.05, -0.10]), Quat::IDENTITY, Ease::Soft, o);
        let t1 = self.s.rides(self.rig, b, t1 + 0.10, secs * 0.3, at, Quat::IDENTITY, Ease::Hit, [0.0; 3]);
        self.s.sound(t1, "arm.mill.thread", at, 0.30, 0.8 + 0.06 * i as f32);
        self.s.cue(t1, What::Hurt(0.08));
        self.on[i] = true;
        t1
    }
    /// A reel turns so fast from then on, and what is on it grows.
    fn winds(&mut self, i: usize, t: f32, secs: f32, fast: f32, to: f32) {
        let (r, w) = (self.rig.bone(&format!("reel{i}")), self.rig.bone(&format!("wound{i}")));
        self.s.spin(r, Vec3::Y, t, 0.5, fast);
        self.s.go(w, Dof::Wide, t, secs, to - 1.0, Ease::Line);
        self.wound[i] = to;
        if fast.abs() > 0.05 { self.s.hum(t, secs, "arm.on.mill.reel", Spot::On(r, Vec3::Y * 0.3), 0.16, 0.7 + 0.08 * i as f32); }
    }
    fn stops(&mut self, i: usize, t: f32) {
        self.s.spin(self.rig.bone(&format!("reel{i}")), Vec3::Y, t, 1.6, 0.0);
    }
    /// It has run out: the end leaves them, goes through the comb like a whip and is on the reel; and the reel ticks round for a while.
    fn whips(&mut self, i: usize, t: f32) -> f32 {
        let b = self.ends[i];
        let hook = Spot::On(self.combs[i % 2], Vec3::new(hook_x(i), -0.20, -0.14));
        let reel = Spot::at([hook_x(i) + 0.13, REEL[0] + 0.36, REEL[1] - 0.14]);
        let side = self.s.dice.sign() * 0.25;
        let t1 = self.s.rides(self.rig, b, t, 0.17, hook, Quat::from_rotation_z(2.0), Ease::In, [side, 0.12, -0.20]);
        self.s.sound(t + 0.05, "arm.mill.whip", hook, 0.6, 0.9 + 0.06 * i as f32);
        self.show(i, t1, false);
        let t2 = self.s.rides(self.rig, b, t1, 0.16, reel, Quat::from_rotation_z(3.0), Ease::Line, [-side, 0.0, -0.15]);
        self.s.shown(b, t2, 0.02, false);
        for k in 0..4 { self.s.sound(t2 + 0.10 + 0.13 * k as f32 * (1.0 + 0.25 * k as f32), "arm.mill.tick", reel, 0.35 - 0.06 * k as f32, 1.2); }
        self.stops(i, t2 + 0.1);
        self.on[i] = false;
        t2
    }
    /// The wire of a thread is seen, or not.
    fn show(&mut self, i: usize, t: f32, yes: bool) {
        for (n, k) in [(format!("near{i}.0"), NEAR), (format!("far{i}.0"), FAR)] { let b = self.rig.bone(&n); for q in 0..k { self.s.shown(b + q as Id, t, 0.03, yes); } }
    }
    /// Something thicker goes along it: a knot, up to the hook, or back.
    fn knot(&mut self, i: usize, t: f32, secs: f32, back: bool) {
        let b = self.rig.bone(&format!("near{i}.0"));
        throat::swells(&mut self.s, b, NEAR, t, secs, 2.2, !back);
    }
    /// One stroke of the loom: one comb up and the other down, their arms with them; one foot down and the other up; half a turn of the wheel; and the grid comes, and goes. Says when it is over.
    fn stroke(&mut self, t: f32, secs: f32, much: f32, beats: bool) -> f32 {
        let t = t.max(self.busy);
        self.up = -self.up;
        self.turns += 1.0;
        let (up, high, foot) = (self.up, self.high * much, self.pedal((-self.up > 0.0) as usize));
        let s = &mut self.s;
        for (b, d) in self.combs.into_iter().zip([1.0f32, -1.0]) { s.go(b, Dof::Y, t, secs * 0.72, up * d * high, Ease::Soft); }
        // (whoever lifts the left arm lifts the right foot)
        for (b, d) in self.pedals.into_iter().zip([-1.0f32, 1.0]) { s.go(b, Dof::Y, t, secs * 0.72, 0.14 + up * d * 0.125 * much.min(1.2), Ease::Soft); }
        s.go(self.rig.bone("rock"), Dof::RZ, t, secs * 0.72, up * 11.0 * much.min(1.2), Ease::Soft);
        s.go(self.rig.bone("wheel"), Dof::RZ, t, secs, -180.0 * self.turns, Ease::Line);
        s.sound(t + 0.05, "arm.mill.treadle", foot, 0.40 + 0.15 * much, if up > 0.0 { 1.0 } else { 0.92 });
        if beats {
            let r = self.rig.bone("reed");
            let far = 23.0 + 4.0 * much.min(1.5);
            let q = s.go(r, Dof::RX, t + secs * 0.30, secs * 0.42, far, Ease::Hit);
            s.sound(q - 0.03, "arm.mill.reed", Spot::On(r, Vec3::new(0.0, -1.6, 0.0)), 0.55, 1.0);
            s.cue(q, What::Jolt(0.03));
            s.go(r, Dof::RX, q + 0.03, (secs * 0.55).min(0.8), 4.0, Ease::Soft);
        }
        self.busy = t + secs;
        self.busy
    }
    /// A wrist hangs from its comb further out, or further in, from now on: what makes a stroke into a wave.
    fn out(&mut self, i: usize, t: f32, secs: f32, by: [f32; 3]) {
        let w = [J::WristL, J::WristR][i];
        let at = self.wrist(i, 0.0).off(by);
        self.s.pin(0, w, t, secs, at, 1.0, Ease::Soft);
    }
    /// Nothing holds it any more, and nothing is in it: it falls, and hangs.
    fn falls(&mut self, p: Part, t: f32) {
        let k = match p { Part::ArmL => 0, Part::ArmR => 1, Part::LegL => 2, _ => 3 };
        self.lives[k] = false;
        self.s.numbs(0, p, t, true);
        let j = p.end();
        if let Some(at) = self.s.pinned(0, j) { self.s.pin(0, j, t, 0.10, at, 0.0, Ease::Line); }
        self.s.sound(t + 0.35, "arm.mill.drop", Spot::Limb(j, Vec3::ZERO), 0.25, 1.4);
    }
    /// The bar the ends hung over goes down out of the way; or comes up again.
    fn bar(&mut self, t: f32, away: bool) {
        self.s.go(self.rig.bone("card"), Dof::Y, t, 1.1, if away { -1.05 } else { 0.0 }, Ease::Soft);
    }
    /// An end is found under the skin of a wrist, by hand, and drawn out: a pull, a pull; and held to the light.
    fn searches(&mut self, side: usize, i: usize, t: f32) -> f32 {
        let (m, x) = (self.m, [-1.0f32, 1.0][side]);
        let hand = [J::WristL, J::WristR][side];
        let at = Spot::limb(hand, [0.0, 0.02, -0.030]);
        let way = Vec3::new(-x * 0.2, 0.25, -1.0);
        self.pick.t = self.pick.t.max(t);
        let s = &mut self.s;
        s.point(&self.pick, Way::To(at), 0.5);
        s.comes_near(&mut self.pick, &m, at, way, 0.24);
        s.makes_sure(&mut self.pick, &m, at, way);
        let begin = self.pick.t;
        s.sees(0, begin - 1.0, Some(aside([x * 0.9, 2.3, -1.4])));
        // (the end comes along between the fingers)
        let tip = Spot::on(self.rig.arms[self.pick.arm].tool, [0.0, -self.rig.arms[self.pick.arm].l3 - 0.01, 0.0]);
        s.rides(self.rig, self.ends[i], begin - 0.9, 0.8, at, Quat::IDENTITY, Ease::Soft, [0.0, 0.2, -0.3]);
        s.rides(self.rig, self.ends[i], begin + 0.05, 0.06, tip, Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.draws_out(&mut self.pick, &m, at, way, if self.j.cruel > 0.62 { 4 } else { 2 }, 0.26);
        let far = at.off((way.normalize() * 0.42 + Vec3::Y * 0.12).into());
        s.to(&mut self.pick, far, m.secsish(0.5), Ease::Soft);
        let w = 0.3 + 0.5 * m.cruel;
        s.wait(&mut self.pick, w);
        let t = self.pick.t;
        let on = Spot::limb([J::HandL, J::HandR][side], [0.0, -0.02, -0.02]);
        s.rides(self.rig, self.ends[i], t, 0.22, on, Quat::IDENTITY, Ease::Hit, [0.0; 3]);
        s.sound(t + 0.2, "arm.mill.thread", on, 0.4, 0.9);
        s.open(&self.pick, 0.8, 0.12, Ease::Out);
        self.on[i] = true;
        t
    }
    /// A limb is taken by its end, lifted, and let go: does it stay? And put back in its cuff, after all.
    fn tries(&mut self, side: usize, t: f32, times: i32) -> f32 {
        let (m, x) = (self.m, [-1.0f32, 1.0][side]);
        let w = [J::WristL, J::WristR][side];
        let tip = Spot::on(self.rig.arms[self.pick.arm].tool, [0.0, -self.rig.arms[self.pick.arm].l3, 0.0]);
        let hangs = Spot::limb(J::Chest, [x * 0.25, -0.31, -0.06]);
        self.pick.t = self.pick.t.max(t);
        let s = &mut self.s;
        s.point(&self.pick, Way::dir([0.0, -0.75, 0.65]), 0.5);
        s.open(&self.pick, 0.8, 0.3, Ease::Soft);
        s.to(&mut self.pick, hangs.off([0.0, 0.16, -0.20]), m.secsish(0.8), Ease::Soft);
        for k in 0..times {
            s.to(&mut self.pick, hangs, m.secsish(0.4), Ease::Soft);
            s.open(&self.pick, 0.10, 0.16, Ease::Snap);
            s.wait(&mut self.pick, 0.16);
            s.pin(0, w, self.pick.t, 0.12, tip, 1.0, Ease::Soft);
            self.pick.t += 0.12;
            let up = Spot::at([x * 0.40, 1.90, -1.06]);
            s.to(&mut self.pick, up, m.secsish(0.8), Ease::Soft);
            s.wait(&mut self.pick, 0.5 + 0.6 * m.cruel);
            if k + 1 == times && times > 0 && self.j.cruel < 0.34 { break; }
            let t = self.pick.t;
            s.open(&self.pick, 0.9, 0.10, Ease::Snap);
            s.pin(0, w, t + 0.02, 0.08, up, 0.0, Ease::Line);
            s.sound(t + 0.42, "arm.mill.drop", hangs, 0.35, 1.3);
            s.wait(&mut self.pick, 1.0 + 0.5 * m.cruel);
        }
        self.pick.t
    }
    /// Wrists back into the cuffs and feet into their loops, whoever has to lift them; new ends are laid over the bar; and off they go.
    fn ends(mut self, t: f32) -> Score {
        let m = self.m;
        let tip = Spot::on(self.rig.arms[self.pick.arm].tool, [0.0, -self.rig.arms[self.pick.arm].l3, 0.0]);
        let mut t = t;
        for (i, w) in [J::WristL, J::WristR].into_iter().enumerate() {
            let x = [-1.0f32, 1.0][i];
            let cuff = Spot::On(self.d.cuffs[i], Vec3::ZERO);
            if self.s.pinned(0, w) == Some(cuff) { continue; }
            if self.lives[i] || !self.has(Part::of(w)) {
                self.s.pin(0, w, t, 0.7, cuff, 1.0, Ease::Soft);
                self.s.sound(t + 0.7, "arm.mill.latch", cuff, 0.4, 1.1);
                t += 0.4;
                continue;
            }
            // (it has to be brought)
            let hangs = Spot::limb(J::Chest, [x * 0.25, -0.31, -0.06]);
            self.pick.t = self.pick.t.max(t);
            let s = &mut self.s;
            s.point(&self.pick, Way::dir([0.0, -0.75, 0.65]), 0.4);
            s.open(&self.pick, 0.8, 0.3, Ease::Soft);
            s.to(&mut self.pick, hangs.off([0.0, 0.10, -0.18]), m.secsish(0.6), Ease::Snap);
            s.to(&mut self.pick, hangs, m.secsish(0.25), Ease::Soft);
            s.open(&self.pick, 0.10, 0.14, Ease::Snap);
            s.wait(&mut self.pick, 0.14);
            s.pin(0, w, self.pick.t, 0.12, tip, 1.0, Ease::Soft);
            self.pick.t += 0.12;
            s.point(&self.pick, Way::dir([0.0, 0.2, 1.0]), 0.5);
            s.to(&mut self.pick, cuff.off([0.0, -0.02, -0.02]), m.secsish(0.7), Ease::Oil);
            s.pin(0, w, self.pick.t, 0.10, cuff, 1.0, Ease::Soft);
            s.sound(self.pick.t + 0.1, "arm.mill.latch", cuff, 0.4, 1.1);
            s.open(&self.pick, 0.9, 0.15, Ease::Out);
            s.wait(&mut self.pick, 0.15);
            t = self.pick.t;
        }
        for (i, a) in [J::AnkleL, J::AnkleR].into_iter().enumerate() {
            let at = Spot::On(self.d.loops[i], Vec3::ZERO);
            if self.s.pinned(0, a) == Some(at) { continue; }
            self.s.pin(0, a, t - 0.3 + 0.2 * i as f32, 0.5, at, 0.7, Ease::Soft);
        }
        for h in [&mut self.pick, &mut self.cut] { if h.t > 0.0 { self.s.home(h, 0.8); } }
        // ---- the loom comes to rest, and is threaded anew
        let still = self.busy.max(t);
        for b in self.combs { self.s.go(b, Dof::Y, still, 0.9, 0.0, Ease::Soft); }
        for b in self.pedals { self.s.go(b, Dof::Y, still + 0.2, 0.9, 0.0, Ease::Soft); }
        self.s.go(self.rig.bone("rock"), Dof::RZ, still, 0.8, 0.0, Ease::Soft);
        self.s.go(self.rig.bone("reed"), Dof::RX, still, 0.9, 0.0, Ease::Soft);
        self.bar(t + 0.2, false);
        let end = self.d.goes(&mut self.s, t + 0.2);
        for i in 0..N {
            let q = end - 1.9 + 0.08 * ((i * 3) % N) as f32;
            if !self.on[i] { self.show(i, q, true); self.s.shown(self.ends[i], q, 0.03, true); }
            self.s.returns(self.rig, self.ends[i], q, 0.9, Ease::Soft, [0.0, 0.15, -0.15]);
        }
        self.s.sound(end - 0.45, "arm.mill.clip", Spot::On(self.d.frame, Vec3::ZERO), 0.7, 1.0);
        self.s.long = self.s.long.max(end);
        self.s.done()
    }
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = dock::Dock::of(rig);
    let worn = s.dice.range(0.1, 0.6);
    let m = Hands::new(j.cruel, worn, 1.12 - 0.32 * j.cruel);
    let (pick, cut) = (s.hand(rig.arm("pick")), s.hand(rig.arm("cut")));
    let b = |n: &str| rig.bone(n);
    let ends: [Id; N] = std::array::from_fn(|i| b(&format!("end{i}")));
    // ---- all of this is moved from here now
    for q in ["wheel", "comb.a", "comb.b", "rock", "reed", "card", "finger", "finger.a"] { s.mine(b(q)); }
    let wound: [f32; N] = std::array::from_fn(|_| if j.option == 4 { 1.0 } else { 0.40 + s.dice.f() * 0.25 });
    for i in 0..N { s.mine(ends[i]); s.mine(b(&format!("reel{i}"))); let w = b(&format!("wound{i}")); s.mine(w); s.set(w, Dof::Wide, wound[i] - 1.0); }
    let t = d.comes(&mut s, rig, j);
    let t = d.lowers(&mut s, t + 0.2, 2.2, dock::DROP);
    let mut p = Play { rig, j, s, d, m, pick, cut, combs: [b("comb.a"), b("comb.b")], pedals: [b("pedal.l"), b("pedal.r")], ends, turns: 0.0, up: -1.0, busy: 0.0, high: 0.10 + 0.07 * j.cruel, on: [false; N], wound, lives: [true; 4] };
    p.s.sees(0, 0.0, Some(Spot::at([0.0, 2.2, 0.2])));
    p.s.sees(0, t - 2.4, None);
    // (the wheel is trodden up while they are still on their way)
    let mut q = 0.6;
    while q < t - 0.6 { q = p.stroke(q, 0.95, 0.35, false); }
    p.say(t - 1.6, Voice::Victim, "here");
    for (n, a) in [("finger", -14.0f32), ("finger.a", -10.0)] { p.s.set(rig.bone(n), Dof::RX, a); }
    match j.option {
        0 => hands(p, t),
        1 => all(p, t),
        2 => still(p, t),
        3 => numb(p, t),
        _ => rewind(p, t),
    }
}

/// Which side of them somebody begins with, and which threads are nearest to it.
fn sides(p: &mut Play) -> [usize; 2] {
    let a = p.s.dice.below(2);
    [a, 1 - a]
}

/// Thread by thread, four to a hand; and as each runs out a finger closes.
fn hands(mut p: Play, t: f32) -> Score {
    let order = sides(&mut p);
    let t0 = p.hands_over(t, true, false);
    p.bar(t0 + 0.6, true);
    p.say(t0 + 0.4, Voice::Staff, "finds");
    // ---- the first end is found by hand; the others have seen how it is done
    let four = |side: usize| -> [usize; 4] { if side == 0 { [0, 1, 2, 3] } else { [4, 5, 6, 7] } };
    let tip = |side: usize, k: usize| Spot::limb([J::HandL, J::HandR][side], [-0.030 + 0.020 * k as f32, -0.045, -0.006]);
    let first = four(order[0])[0];
    let q = p.searches(order[0], first, t0 - 0.4);
    p.say(q - 0.6, Voice::Victim, "end");
    p.s.home(&mut p.pick, 1.0);
    let mut q0 = q + 0.2;
    for (n, side) in order.into_iter().enumerate() { for (k, i) in four(side).into_iter().enumerate() { if i == first { continue; } let e = p.finds(i, q0 + 0.16 * (n * 4 + k) as f32, 0.8, tip(side, k)); q0 = q0.max(e - 0.9); } }
    let run = q + 2.4;
    let f = p.j.fight;
    p.alive(run - 0.5, 1.0, (f * 0.7).max(0.12));
    // ---- it goes: their hands go with it, up and down, as if they were playing something
    let one = p.s.dice.range(1.35, 1.75) * (1.0 + 0.15 * p.m.cruel);
    let mut out: Vec<(usize, usize, usize)> = vec![];
    for side in order { let mut v: Vec<usize> = (0..4).collect(); if p.s.dice.chance(0.5) { v.reverse(); } else { p.s.dice.shuffle(&mut v); } for k in v { out.push((side, k, four(side)[k])); } }
    if p.s.dice.chance(0.4) { out.sort_by_key(|o| o.1); }
    let last = run + 1.8 + one * 8.0;
    for (n, (_, _, i)) in out.iter().enumerate() { let secs = 1.8 + one * n as f32; let fast = p.s.dice.range(1.4, 2.2); let to = (p.wound[*i] + 0.12 + 0.05 * n as f32).min(1.05); p.winds(*i, run, secs, fast, to); }
    let mut q = run;
    let tempo = p.s.dice.range(0.62, 0.82);
    let beats = !p.kind();
    let mut n = 0;
    while q < last { let much = 0.7 + 0.5 * p.s.dice.f(); q = p.stroke(q, tempo, much, beats && n % 2 == 1); n += 1; }
    p.say(run + 0.8, Voice::Staff, "metres");
    p.s.sees(0, run + 0.5, Some(aside([-0.8, 2.4, -1.5])));
    p.s.sees(0, run + one * 4.0, Some(aside([0.8, 2.4, -1.5])));
    let trouble = p.s.dice.int(1, 5) as usize;
    let what = p.s.dice.below(3);
    let mut shut = [0u8; 2];
    for (n, (side, _, i)) in out.into_iter().enumerate() {
        let e = run + 1.8 + one * n as f32;
        if n == trouble && what == 0 {
            // a knot: three times to and fro at the hook before it is through
            for k in 0..3 { p.knot(i, e - 1.5 + 0.42 * k as f32, 0.40, k % 2 == 1); }
            p.out(side, e - 1.4, 0.2, [0.0, 0.10, 0.0]);
            p.out(side, e - 1.0, 0.2, [0.0, -0.05, 0.0]);
            p.out(side, e - 0.5, 0.3, [0.0; 3]);
            p.s.cue(e - 1.3, What::Hurt(0.25));
        }
        if n == trouble && what == 1 {
            // two of them are crossed: this is drawn, and the other hand moves
            let o = 1 - side;
            for k in 0..3 { let q = e - 1.2 + 0.34 * k as f32; p.out(o, q, 0.12, [0.0, 0.13, -0.06]); p.out(o, q + 0.14, 0.18, [0.0; 3]); }
        }
        p.whips(i, e);
        shut[side] += 1;
        p.s.fist(0, side, e + 0.02, 0.28, Some(0.10 + 0.23 * shut[side] as f32));
        p.s.cue(e, What::Hurt(0.18));
        // (the hand jumps, and sinks a little lower than it was)
        p.out(side, e, 0.07, [0.0, 0.08, 0.0]);
        p.out(side, e + 0.09, 0.45, [0.02 * [-1.0f32, 1.0][side], -0.07 * shut[side] as f32, 0.02 * shut[side] as f32]);
        if n == 0 { p.say(e + 0.4, Voice::Staff, "finger"); }
        if shut[side] == 4 {
            // a fist, and nobody can open it
            p.say(e + 1.0, Voice::Victim, "gone");
            p.alive(e + 0.3, 0.3, (f + 0.2).min(1.0));
            p.alive(e + 1.6, 1.0, f * 0.5 + 0.08);
        }
    }
    p.s.deed(last - one, Deed::Unwind(0.30));
    for w in [J::WristL, J::WristR] { p.s.sees(0, last + 0.2, Some(aside([if w == J::WristL { -0.7 } else { 0.7 }, 1.9, -1.6]))); }
    // ---- it is tried: a finger is lifted, and shuts again
    let side = order[0];
    let at = Spot::limb([J::HandL, J::HandR][side], [0.0, -0.05, -0.045]);
    p.pick.t = p.pick.t.max(last - 0.6);
    p.say(last + 0.2, Voice::Staff, "tests");
    p.s.point(&p.pick, Way::To(at), 0.4);
    p.s.open(&p.pick, 0.25, 0.3, Ease::Soft);
    let m = p.m;
    p.s.comes_near(&mut p.pick, &m, at, Vec3::new(0.0, -0.1, -1.0), 0.20);
    for _ in 0..if p.hard() { 3 } else { 1 } {
        p.s.to(&mut p.pick, at, 0.25, Ease::Soft);
        let e = p.pick.t;
        p.s.fist(0, side, e, 0.4, Some(0.55));
        p.s.to(&mut p.pick, at.off([0.0, 0.05, -0.05]), 0.4, Ease::Soft);
        p.s.wait(&mut p.pick, 0.35);
        let e = p.pick.t;
        p.s.fist(0, side, e, 0.12, Some(1.0));
        p.s.sound(e + 0.1, "arm.mill.tap", at, 0.3, 1.3);
        p.s.to(&mut p.pick, at.off([0.0, 0.0, -0.12]), 0.25, Ease::Out);
        p.s.wait(&mut p.pick, 0.3);
    }
    let e = p.pick.t;
    p.s.home(&mut p.pick, 0.9);
    p.ends(e)
}

/// Hands, elbows, shoulders, hips. They tread the loom themselves, and dance to it; and one limb after another is let off.
fn all(mut p: Play, t: f32) -> Score {
    let f = p.j.fight;
    let hard = p.hard();
    p.say(t + 0.3, Voice::Staff, "finds");
    let t0 = p.hands_over(t + 0.4, true, true);
    p.bar(t0 + 0.2, true);
    // ---- all the ends rise at once and find their places: wrists, elbows, shoulders; knees and feet
    let at = [Spot::limb(J::WristL, [0.0, 0.01, -0.03]), Spot::limb(J::ElbowL, [0.0, 0.0, 0.035]), Spot::limb(J::AnkleL, [0.0, 0.03, -0.04]), Spot::limb(J::ShoulderL, [0.0, 0.03, 0.05]), Spot::limb(J::ShoulderR, [0.0, 0.03, 0.05]), Spot::limb(J::AnkleR, [0.0, 0.03, -0.04]), Spot::limb(J::ElbowR, [0.0, 0.0, 0.035]), Spot::limb(J::WristR, [0.0, 0.01, -0.03])];
    let mut order: Vec<usize> = (0..N).collect();
    p.s.dice.shuffle(&mut order);
    let mut run = t0;
    for (n, i) in order.iter().enumerate() { let secs = p.s.dice.range(0.8, 1.3); run = p.finds(*i, t0 - 0.3 + 0.22 * n as f32, secs, at[*i]).max(run); }
    p.say(run - 0.6, Voice::Victim, "end");
    let run = run + 0.4;
    let secs = p.s.dice.range(27.0, 32.0);
    // ---- which limb goes when
    let mut limbs = [(Part::ArmL, [0usize, 1, 3]), (Part::ArmR, [7, 6, 4]), (Part::LegL, [2, 2, 2]), (Part::LegR, [5, 5, 5])];
    p.s.dice.shuffle(&mut limbs);
    let when: Vec<f32> = (0..4).map(|i| run + secs * (0.46 + 0.17 * i as f32) + p.s.dice.range(-0.6, 0.6)).collect();
    for (k, (_, v)) in limbs.iter().enumerate() { for i in v { let to = (p.wound[*i] + 0.5).min(1.12); if p.wound[*i] < 0.80 { p.winds(*i, run, when[k] - run, 1.8, to); } } }
    // ---- the dance: slowly, faster, as fast as it goes; and slower again, the less there is to dance with
    p.alive(run - 0.5, 1.0, (f * 0.6).max(0.18));
    p.say(run + 2.0, Voice::Staff, "tune");
    p.say(run + 5.0, Voice::Victim, "dance");
    p.say(run + 9.0, Voice::Watcher, "dancing");
    p.s.sees(0, run + 0.5, None);
    let quick = if p.kind() { 0.86 } else { 0.50 + 0.14 * p.s.dice.f() };
    let slow = 1.15;
    let mut q = run;
    let mut n = 0i32;
    // (steps of its own: a march; a waltz, that leans to one side on every third; both arms up)
    let step = p.s.dice.below(3);
    let shows = hard && p.awake();
    let wave = run + secs * p.s.dice.range(0.26, 0.36);
    let mut waved = !shows;
    while q < run + secs {
        let u = (q - run) / secs;
        let k = soft(u / 0.30) * (1.0 - soft((u - 0.50) / 0.5));
        let long = slow + (quick - slow) * k;
        if !waved && q >= wave {
            // ---- somebody has come to look: it stops in the middle of a step, turns one hand over, and waves with it
            waved = true;
            p.say(q + 0.3, Voice::Staff, "wave");
            let side = 1usize;
            let to = if p.j.at != Vec3::ZERO { p.j.at } else { Vec3::new(1.0, 1.6, -4.0) };
            p.s.sees(0, q + 0.4, Some(aside(to.into())));
            p.out(1 - side, q, 0.4, [0.0, -0.36, 0.08]);
            p.out(side, q, 0.5, [0.06, 0.06, -0.06]);
            for i in 0..5 { p.out(side, q + 0.7 + 0.34 * i as f32, 0.30, [if i % 2 == 0 { 0.14 } else { -0.06 }, 0.07, -0.08]); p.s.sound(q + 0.7 + 0.34 * i as f32, "arm.mill.thread", at[7], 0.3, 1.0 + 0.1 * (i % 2) as f32); }
            p.s.cue(q + 1.2, What::Dread(0.35));
            // and a curtsey
            let low = p.d.seat(p.rig, p.j);
            p.s.seat(0, q + 2.6, 0.6, low.off([0.0, -0.06, -0.02]), Quat::from_rotation_x(-0.22), Ease::Soft);
            p.s.seat(0, q + 3.5, 0.6, low, Quat::IDENTITY, Ease::Soft);
            p.out(0, q + 2.5, 0.5, [-0.10, -0.20, 0.02]);
            p.out(1, q + 2.5, 0.5, [0.10, -0.20, 0.02]);
            q += 4.3;
            p.busy = p.busy.max(q);
            for i in 0..2 { p.out(i, q - 0.3, 0.3, [0.0; 3]); }
            continue;
        }
        let much = 0.55 + 0.75 * k;
        // what is left to go with it?
        let gone: Vec<bool> = (0..4).map(|i| q > when[i]).collect();
        let e = p.stroke(q, long, much, n % 2 == 1 && !p.kind());
        for (i, side) in [Part::ArmL, Part::ArmR].into_iter().enumerate() {
            let k0 = limbs.iter().position(|l| l.0 == side).unwrap_or(0);
            if gone[k0] || e > when[k0] - 0.1 { continue; }
            let x = [-1.0f32, 1.0][i];
            let by = match (step, n.rem_euclid(3)) { (0, _) => [0.0, 0.0, 0.0], (1, 2) => [0.13, 0.04, -0.03], (1, _) => [-0.05, 0.0, 0.0], (_, 1) => [x * 0.08, if (p.up > 0.0) == (i == 0) { 0.0 } else { 0.20 * much }, 0.0], _ => [0.0, -0.05, -0.05 * much] };
            p.out(i, q + 0.04, long * 0.6, by);
        }
        // (a little of it goes through all of them)
        let seat = p.d.seat(p.rig, p.j);
        let lean = if step == 1 && n.rem_euclid(3) == 2 { 0.05 } else { 0.0 };
        p.s.seat(0, q, long * 0.45, seat.off([lean, 0.018 * much, 0.0]), Quat::from_rotation_z(-lean * 1.2), Ease::Soft);
        p.s.seat(0, q + long * 0.45, long * 0.5, seat, Quat::IDENTITY, Ease::Soft);
        n += 1;
        q = e;
    }
    // ---- one after another they are let off
    for (k, (part, v)) in limbs.into_iter().enumerate() {
        let e = when[k];
        let mut v = v.to_vec();
        v.dedup();
        v.sort();
        v.dedup();
        for (n, i) in v.into_iter().enumerate() { if p.on[i] { p.whips(i, e + 0.13 * n as f32); } }
        p.falls(part, e + 0.05);
        if part.arm() { p.s.fist(0, (part == Part::ArmR) as usize, e, 0.4, Some(0.35)); }
        p.s.cue(e, What::Hurt(0.30));
        p.alive(e, 0.1, (f + 0.3).min(1.0));
        p.alive(e + 0.5, 1.0, f * 0.4 * (1.0 - 0.2 * k as f32) + 0.12);
        if k == 0 { p.say(e + 0.8, Voice::Victim, "gone"); }
        if k == 1 { p.say(e + 0.9, Voice::Staff, "metres"); }
    }
    p.s.deed(when[1], Deed::Unwind(0.40));
    p.s.deed(when[3] + 0.4, Deed::Unwind(1.0));
    // ---- the loom runs down. Nothing goes with it any more but the head
    let e = p.busy.max(when[3] + 0.5);
    p.alive(e, 1.0, if p.awake() { 0.12 } else { 0.0 });
    p.lids(e + 0.5, 2.0, 0.70);
    p.s.sees(0, e, Some(aside([0.3, 1.2, -1.6])));
    let mut q = e;
    for k in 0..3 { q = p.stroke(q, 1.0 + 0.35 * k as f32, 0.45 - 0.13 * k as f32, false); }
    let e = if hard { p.say(q - 1.6, Voice::Staff, "tests"); p.tries(0, q - 1.8, 1) } else { q - 0.6 };
    p.ends(e)
}

/// Only what moves: four thick ones, from the shoulders and the hips. They feel all of it; and it is tried whether they do.
fn still(mut p: Play, t: f32) -> Score {
    let (f, m) = (p.j.fight, p.m);
    p.say(t + 0.4, Voice::Staff, "finds");
    p.bar(t + 1.2, true);
    let mut limbs = [(Part::ArmL, 1usize, J::ShoulderL, J::ElbowL), (Part::ArmR, 6, J::ShoulderR, J::ElbowR), (Part::LegL, 2, J::HipL, J::KneeL), (Part::LegR, 5, J::HipR, J::KneeR)];
    if p.s.dice.chance(0.5) { limbs.swap(0, 1); limbs.swap(2, 3); }
    if p.s.dice.chance(0.4) { limbs.reverse(); }
    let mut q = t + 0.6;
    p.pick.t = q - 0.5;
    for (n, (part, i, root, mid)) in limbs.into_iter().enumerate() {
        if !p.has(part) { p.lives[match part { Part::ArmL => 0, Part::ArmR => 1, Part::LegL => 2, _ => 3 }] = false; continue; }
        // ---- it goes in at the joint; one long steady pull, and the limb goes with it, slowly, to its full length; and stays there, and is let go
        let x = part.side();
        let on = Spot::limb(root, [x * 0.02, 0.0, 0.055]);
        let e = p.finds(i, q, 1.1, on);
        let secs = p.s.dice.range(2.6, 3.4) * (1.0 + 0.3 * m.cruel);
        let to = (p.wound[i] + 0.55).min(1.15);
        p.winds(i, e, secs, 2.6, to);
        for k in 0..4 { p.knot(i, e + 0.3 + secs / 4.5 * k as f32, 0.7, false); }
        for k in 0..2 { let s0 = p.busy.max(e + secs * 0.5 * k as f32); p.stroke(s0, secs * 0.42, 0.5, false); }
        p.s.sees(0, e, Some(aside([x * 0.8, if part.arm() { 2.2 } else { 1.0 }, -1.4])));
        p.s.cue(e + 0.3, What::Hurt(0.35));
        p.alive(e, 0.3, (f + 0.35).min(1.0));
        if part.arm() {
            let side = (part == Part::ArmR) as usize;
            let w = part.end();
            p.d.lets_go(&mut p.s, w, e + 0.2);
            p.s.pin(0, w, e + 0.2, secs * 0.8, Spot::at([x * 0.60, 1.42 + 0.52 * p.j.tall / 1.65, -0.94]), 1.0, Ease::Soft);
            p.s.fist(0, side, e + 0.4, 0.5, Some(0.0));
            p.s.fist(0, side, e + secs, 0.6, Some(0.25));
        } else {
            let w = part.end();
            p.d.lets_go(&mut p.s, w, e + 0.2);
            p.s.pin(0, w, e + 0.2, secs * 0.8, Spot::at([x * 0.24, 1.42 - 0.50 * p.j.tall / 1.65, -1.05]), 1.0, Ease::Soft);
        }
        let e = e + secs;
        p.whips(i, e);
        p.falls(part, e + 0.12);
        p.alive(e + 0.2, 0.8, f * 0.6 + 0.12);
        if n == 0 { p.say(e + 0.7, Voice::Victim, "gone"); }
        if n == 1 { p.say(e - 1.2, Voice::Staff, "metres"); }
        // ---- a pinch, half way along: do they feel it? They do. And it does not move
        if n == 0 || p.hard() || (n == 2 && !p.kind()) {
            let at = Spot::limb(mid, [x * 0.02, 0.06, -0.035]);
            p.pick.t = p.pick.t.max(e - 0.4);
            p.s.point(&p.pick, Way::To(at), 0.4);
            p.s.open(&p.pick, 0.5, 0.3, Ease::Soft);
            p.s.comes_near(&mut p.pick, &m, at, Vec3::new(x * 0.4, 0.1, -1.0), 0.20);
            if n == 0 { p.say(p.pick.t - 0.5, Voice::Staff, "tests"); }
            p.s.to(&mut p.pick, at, 0.25, Ease::Soft);
            p.s.open(&p.pick, 0.04, 0.14, Ease::Hit);
            let h = p.pick.t + 0.14;
            p.s.cue(h, What::Hurt(0.5));
            p.s.shows(0, h, 0.9, Feeling::Pain, 0.9);
            p.lids(h, 0.08, 1.15);
            p.alive(h, 0.06, 1.0);
            p.alive(h + 0.6, 0.8, f * 0.5 + 0.15);
            p.s.wait(&mut p.pick, 0.8 + 0.7 * m.cruel);
            p.s.open(&p.pick, 0.7, 0.2, Ease::Out);
            p.s.to(&mut p.pick, at.off([x * 0.05, 0.05, -0.24]), 0.4, Ease::Soft);
            if n == 0 || n == 2 { p.say(h + 1.2, Voice::Victim, "feels"); }
            q = p.pick.t - 0.4;
        } else { q = e + 0.5; }
    }
    p.s.deed(q, Deed::Unwind(0.50));
    p.s.sees(0, q, if p.j.at != Vec3::ZERO { Some(aside(p.j.at.into())) } else { None });
    p.lids(q, 0.6, 1.0);
    // ---- all of them hangs, and the eyes go from one hand to the other
    let w = 1.2 + 1.6 * m.cruel;
    p.s.home(&mut p.pick, 0.8);
    p.ends(q + w)
}

/// Only what feels: thin ones, and no noise. It is not on the list; she does it for whoever has been civil. Afterwards nothing hurts any more.
fn numb(mut p: Play, t: f32) -> Score {
    let (f, m) = (p.j.fight, Hands::new(0.0, p.m.worn, 0.92));
    p.m = m;
    // ---- a hand on their cheek first, and a look over the shoulder at the door
    let cheek = Spot::limb(J::Neck, [0.135, 0.17, -0.06]);
    p.pick.t = t - 0.4;
    p.s.open(&p.pick, 0.45, 0.4, Ease::Soft);
    p.s.point(&p.pick, Way::dir([-0.95, -0.2, 0.1]), 0.6);
    p.s.to(&mut p.pick, cheek.off([0.22, 0.10, -0.12]), 1.2, Ease::Soft);
    p.s.to(&mut p.pick, cheek, 0.6, Ease::Soft);
    p.say(p.pick.t, Voice::Staff, "quietly");
    p.s.sees(0, p.pick.t - 0.6, Some(aside([0.8, 2.3, -1.6])));
    p.alive(p.pick.t, 2.0, f * 0.5 + 0.10);
    p.s.wait(&mut p.pick, 1.6);
    let t = p.pick.t;
    p.bar(t, true);
    p.s.point(&p.pick, Way::dir([0.0, 0.1, -1.0]), 0.5);
    p.s.to(&mut p.pick, cheek.off([0.30, 0.14, -0.30]), 0.7, Ease::Soft);
    p.s.wait(&mut p.pick, 0.9);
    // ---- no treadles, no grid: the wheel is turned by hand, and the thin ones come as if they wanted to
    let at = [Spot::limb(J::HandL, [0.0, -0.04, 0.0]), Spot::limb(J::ElbowL, [0.0, 0.0, 0.03]), Spot::limb(J::ShoulderL, [0.0, 0.02, 0.05]), Spot::limb(J::Neck, [-0.02, 0.03, 0.06]), Spot::limb(J::Neck, [0.02, 0.03, 0.06]), Spot::limb(J::ShoulderR, [0.0, 0.02, 0.05]), Spot::limb(J::ElbowR, [0.0, 0.0, 0.03]), Spot::limb(J::HandR, [0.0, -0.04, 0.0])];
    let mut order: Vec<usize> = (0..N).collect();
    if p.s.dice.chance(0.5) { order.reverse(); } else { order.sort_by_key(|i| (*i as i32 * 2 - 7).abs()); }
    let mut last = t;
    let secs = p.s.dice.range(9.0, 12.0);
    for (n, i) in order.iter().enumerate() {
        let e = p.finds(*i, t + 0.5 + 0.35 * n as f32, 1.4, at[*i]);
        let long = secs + 0.7 * n as f32;
        let to = p.wound[*i] + 0.08;
        p.winds(*i, e, long, 0.7, to);
        last = last.max(e + long);
    }
    let mut q = t + 1.0;
    while q < last { q = p.stroke(q, 2.4, 0.12, false); }
    // the face comes undone, very slowly; a breath that has been held since the gate
    p.lids(t + 2.5, 6.0, 0.62);
    p.alive(t + 3.0, 6.0, 0.09);
    p.s.sees(0, t + 3.0, None);
    p.say(t + 4.0 + secs * 0.4, Voice::Victim, "calm");
    // (the hand comes back, and stays with them)
    p.s.open(&p.pick, 0.35, 0.4, Ease::Soft);
    p.s.point(&p.pick, Way::dir([-0.95, -0.2, 0.1]), 0.6);
    p.s.to(&mut p.pick, cheek, 1.1, Ease::Soft);
    p.pick.t = p.pick.t.max(last - 1.2);
    for i in order { let e = last + 0.25 * ((i * 3) % N) as f32; p.whips(i, e); }
    p.s.deed(last + 0.4, Deed::Unwind(0.30));
    let e = last + 2.2;
    // ---- a pinch: and nothing. That is how one knows
    let arm = Spot::limb(J::ShoulderR, [0.02, -0.10, -0.040]);
    p.pick.t = p.pick.t.max(e);
    p.s.point(&p.pick, Way::To(arm), 0.4);
    p.s.comes_near(&mut p.pick, &m, arm, Vec3::new(0.3, 0.0, -1.0), 0.16);
    p.s.to(&mut p.pick, arm, 0.3, Ease::Soft);
    p.s.open(&p.pick, 0.05, 0.2, Ease::Soft);
    p.s.wait(&mut p.pick, 0.9);
    p.s.open(&p.pick, 0.5, 0.3, Ease::Soft);
    p.s.wipes_up(&mut p.pick, &m, Spot::limb(J::ShoulderR, [0.0, -0.05, -0.04]), Vec3::new(0.2, 0.0, -1.0));
    let e = p.pick.t;
    p.s.home(&mut p.pick, 1.0);
    p.ends(e)
}

/// Wound back: the reels run the other way, and whatever hangs there finds out what it still has.
fn rewind(mut p: Play, t: f32) -> Score {
    let m = p.m;
    // ---- nothing in them moves but the head
    for l in Part::LIMBS { p.s.numbs(0, l, 0.0, true); }
    for side in 0..2 { p.s.fist(0, side, 0.0, 0.0, Some(0.5)); }
    p.alive(0.0, 0.1, 0.25);
    p.say(t + 0.2, Voice::Staff, "back");
    let t0 = p.hands_over(t + 0.3, true, true);
    p.bar(t0, true);
    let at = [Spot::limb(J::WristL, [0.0, 0.01, -0.03]), Spot::limb(J::ElbowL, [0.0, 0.0, 0.035]), Spot::limb(J::AnkleL, [0.0, 0.03, -0.04]), Spot::limb(J::ShoulderL, [0.0, 0.03, 0.05]), Spot::limb(J::ShoulderR, [0.0, 0.03, 0.05]), Spot::limb(J::AnkleR, [0.0, 0.03, -0.04]), Spot::limb(J::ElbowR, [0.0, 0.0, 0.035]), Spot::limb(J::WristR, [0.0, 0.01, -0.03])];
    let mut run = t0;
    for n in 0..N { let i = (n * 3) % N; run = p.finds(i, t0 + 0.24 * n as f32, 1.0, at[i]).max(run); }
    let secs = p.s.dice.range(18.0, 22.0);
    let mut limbs = [(Part::ArmL, 0usize, vec![0usize, 1, 3]), (Part::ArmR, 1, vec![7, 6, 4]), (Part::LegL, 0, vec![2]), (Part::LegR, 1, vec![5])];
    p.s.dice.shuffle(&mut limbs);
    let when: Vec<f32> = (0..4).map(|i| run + secs * (0.34 + 0.20 * i as f32)).collect();
    for (k, (_, _, v)) in limbs.iter().enumerate() { for i in v { p.winds(*i, run + 0.3, when[k] - run, -2.0, 0.42); for q in 0..((when[k] - run) / 2.2) as i32 { p.knot(*i, run + 0.8 + 2.2 * q as f32 + 0.3 * *i as f32, 0.8, true); } } }
    // ---- at first the loom moves them; and then, limb by limb, it is they who move
    let mut q = run + 0.3;
    let mut n = 0;
    while q < run + secs { let u = (q - run) / secs; q = p.stroke(q, 1.25 - 0.35 * u, 0.55 + 0.35 * u, false); n += 1; }
    let _ = n;
    for (k, (part, side, v)) in limbs.into_iter().enumerate() {
        let e = when[k];
        p.s.numbs(0, part, e, false);
        p.alive(e - 0.05, 0.08, 1.0);
        p.alive(e + 0.5, 0.9, 0.22 + 0.08 * k as f32);
        p.s.fx(e, 0.12, Fx::Crackle, Spot::Limb(part.root(), Vec3::ZERO), [0.0, 1.0, 0.0], 0.8);
        for (n, i) in v.into_iter().enumerate() {
            // (its end goes in after it, and that is all there is to see)
            let b = p.ends[i];
            let to = Spot::Limb(part.root(), Vec3::ZERO);
            p.show(i, e + 0.10 * n as f32, false);
            p.s.rides(p.rig, b, e + 0.10 * n as f32, 0.25, to, Quat::IDENTITY, Ease::Soft, [0.0; 3]);
            p.s.shown(b, e + 0.36 + 0.10 * n as f32, 0.03, false);
            p.stops(i, e);
            p.on[i] = false;
        }
        if part.arm() {
            // the hand opens, is brought before the face, and turned over
            let x = [-1.0f32, 1.0][side];
            p.s.fist(0, side, e + 0.2, 0.5, Some(0.0));
            p.s.fist(0, side, e + 1.2, 0.4, Some(0.9));
            p.s.fist(0, side, e + 1.9, 0.5, None);
            let see = Spot::limb(J::Chest, [x * 0.15, 0.25, -0.31]);
            p.s.pin(0, part.end(), e + 0.3, 0.9, see, 1.0, Ease::Soft);
            p.s.sees(0, e + 0.4, Some(aside([x * 0.4, 1.9, -1.5])));
            p.s.pin(0, part.end(), e + 1.7, 0.5, see.off([x * 0.05, 0.05, 0.0]), 1.0, Ease::Soft);
            let back = p.wrist(side, 0.10);
            p.s.pin(0, part.end(), e + 2.8, 0.9, back, 1.0, Ease::Soft);
        }
        if k == 1 { p.say(e + 0.8, Voice::Victim, "again"); }
    }
    p.s.deed(when[3] + 0.3, Deed::Unwind(-1.0));
    // ---- they tread it once or twice by themselves, because they can
    let mut q = p.busy.max(when[3] + 0.6);
    for _ in 0..p.s.dice.int(2, 4) { q = p.stroke(q, 0.62, 1.1, false); }
    p.lids(when[3], 0.8, 1.0);
    let at = Spot::limb(J::ShoulderL, [0.0, 0.02, -0.05]);
    p.pick.t = p.pick.t.max(q - 0.8);
    if p.kind() { p.s.wipes_up(&mut p.pick, &m, at, Vec3::new(0.0, 0.2, -1.0)); p.s.home(&mut p.pick, 0.9); }
    // (the bite: what stands out is cut off)
    p.cut.t = p.cut.t.max(when[3] - 0.3);
    let end = Spot::limb(J::ShoulderL, [-0.03, 0.03, 0.06]);
    p.s.point(&p.cut, Way::To(end), 0.4);
    p.s.comes_near(&mut p.cut, &m, end, Vec3::new(-0.5, 0.8, 0.5), 0.16);
    p.s.open(&p.cut, 0.7, 0.2, Ease::Soft);
    p.s.to(&mut p.cut, end.off([-0.01, 0.02, 0.02]), 0.3, Ease::Soft);
    p.s.open(&p.cut, 0.0, 0.08, Ease::Hit);
    p.s.sound(p.cut.t + 0.06, "arm.mill.snip", end, 0.5, 1.1);
    p.s.wait(&mut p.cut, 0.25);
    p.s.home(&mut p.cut, 0.9);
    p.ends(q + 0.2)
}
