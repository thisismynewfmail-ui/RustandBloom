//! The belly. A squat black vessel that has sat down in the corner of the foundry and does not get up again: ribs round it, a windpipe with rings, two lungs of hide at its sides that
//! breathe for it; a mouth barred with teeth as long as an arm, and light behind them; over the mouth one eye with two lids, and in it, behind the lids, somebody's head. (-47; runs it: head,
//! the Stoker: old, slow, half asleep from the heat, always hungry, never cruel.)
//!
//! `in`: from the belt on to the peel, before the mouth; `in.1`: into the crop, from above: it is held out into the hall on a neck like a trunk, to where the moon can go, close under the rim of the
//! breaking deck; `in.2`: out of a chute on to that same belt; `out.0`: the middle of the ladle where that rests: a runner of brick goes there from the beak at its right flank, on legs, and ends in a tongue
//! that is let down over the ladle's rim when it is tapped; `out.1`: on foot, before the mouth: whoever has been let off (`turn`).
//!
//! Where the ladle and the moon are in the two houses is in `civ/own/mill/numbers.rs`; from here: [`ladle_at`], [`crop`].
//!
//! What it does (`Deed`): `door`: `Ask`, `Melt(.3)`, `Melt(1)`; `bell`: `Melt(1)`; `turn`: `Ask`, `Serve(0)`, `Pass(1)`; `tap`: `Serve(1)`; `bank`: `Serve(2)`.

use super::foundry::*;
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::Stuff;
use crate::phrases::Hands;
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What, BEAT};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{PI, TAU};

pub const MAKE: Make = Make {
    id: "furnace",
    name: "the belly",
    sort: Sort::Station,
    room: [9.0, 8.5, 13.0],
    options: &[
        Choice { id: "door", name: "By the door", about: "Out comes the peel. The name is read from the slip.", takes: takes::BODY | takes::TRUNK | takes::HEAD | takes::CUBE },
        Choice { id: "bell", name: "By the bell", about: "A load slides off the bell, and a flame stands up five metres.", takes: takes::LIMB | takes::CUBE | takes::LOAD },
        Choice { id: "turn", name: "Not today", about: "To the sill, and back.", takes: takes::BODY },
        Choice { id: "tap", name: "Tap", about: "The plug is burnt out with a lance. Everybody turns their back.", takes: takes::NOTHING },
        Choice { id: "bank", name: "Bank it", about: "The door open by a hand. People warm themselves.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [2.6, 28.0, 6.0, 13.5],
};

const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Voice::Head, "name", Temper::Any, "{name}. It says {name}. Is that how one says it?"),
    l(Voice::Head, "name", Temper::Exact, "Number {no}. One, on the peel. That is what it says, so that is what it is."),
    l(Voice::Head, "name", Temper::Fond, "{name}. Somebody has thought about that name. One can hear it."),
    l(Voice::Head, "name", Temper::Sour, "{no}. Don't hold on to the rail. It's hot."),
    l(Voice::Head, "name", Temper::Soft, "I am to read your name. I have read it. I am to look at you as well. I am sorry."),
    l(Voice::Head, "name", Temper::Keen, "Oh, it is somebody. It has been bars since Tuesday."),
    l(Voice::Head, "sees", Temper::Any, "Look into it. After a while one sees things. I see things."),
    l(Voice::Head, "sees", Temper::Exact, "Sixteen hundred degrees. It is always sixteen hundred degrees."),
    l(Voice::Head, "sees", Temper::Fond, "There. Have you ever seen anything so clean?"),
    l(Voice::Head, "sees", Temper::Sour, "That's it. That's all there is to see."),
    l(Voice::Head, "grip", Temper::Any, "Take your time."),
    l(Voice::Head, "grip", Temper::Exact, "The left hand, please. Thank you. And the right."),
    l(Voice::Head, "grip", Temper::Fond, "I know. I know. Everybody takes hold of that bit. It is quite worn."),
    l(Voice::Head, "grip", Temper::Sour, "It gets no cooler while you hold on."),
    l(Voice::Head, "grip", Temper::Soft, "If you let go by yourself, it is not me who does it. Please."),
    l(Voice::Head, "fire", Temper::Any, "It does not hurt for as long as one thinks."),
    l(Voice::Head, "fire", Temper::Fond, "There is no such thing as scrap. Only steel that has not been told."),
    l(Voice::Head, "fire", Temper::Exact, "The shins go first. Then one is lighter."),
    l(Voice::Head, "fire", Temper::Keen, "Look, green. That is the copper in your hands."),
    l(Voice::Head, "more", Temper::Any, "Is there more."),
    l(Voice::Head, "more", Temper::Fond, "That was a good one. Is there more?"),
    l(Voice::Head, "more", Temper::Sour, "Next. Or not. I am not going anywhere."),
    l(Voice::Head, "more", Temper::Soft, "Please say that there is no more today."),
    l(Voice::Head, "turn", Temper::Any, "Not today."),
    l(Voice::Head, "turn", Temper::Exact, "The slip says sill. It does not say in. Back."),
    l(Voice::Head, "turn", Temper::Fond, "No. Not today. I only wanted to see you with the light on you."),
    l(Voice::Head, "turn", Temper::Soft, "Not today. Go on, quickly, before somebody reads it again."),
    l(Voice::Head, "turned", Temper::Any, "Come again."),
    l(Voice::Head, "turned", Temper::Sour, "Mind the step."),
    l(Voice::Head, "turned", Temper::Fond, "You will be back. Everybody is steel in the end."),
    l(Voice::Head, "bell", Temper::Any, "What is it today?"),
    l(Voice::Head, "bell", Temper::Exact, "Eight hundred kilos. Nickel in it. Somebody was well made."),
    l(Voice::Head, "bell", Temper::Fond, "There is a face in that. One can tell. It goes down more slowly."),
    l(Voice::Head, "tap", Temper::Any, "Turn your backs, please. It takes the eyes."),
    l(Voice::Head, "tap", Temper::Exact, "Three strokes, and nobody looks at it. That is the rule for the living."),
    l(Voice::Head, "tapped", Temper::Any, "That is better."),
    l(Voice::Head, "tapped", Temper::Exact, "Eleven people and a staircase. One would never know."),
    l(Voice::Head, "bank", Temper::Any, "Low, for the night. Come closer, those who are cold."),
    l(Voice::Head, "asleep", Temper::Any, "I only shut it for a moment. I am listening."),
    l(Voice::Victim, "belt", Temper::Any, "It is getting warmer."),
    l(Voice::Victim, "belt", Temper::Talks, "Is it far? It has got warmer. I always liked it when it got warmer."),
    l(Voice::Victim, "belt", Temper::Proud, "I can walk. I have always walked."),
    l(Voice::Victim, "belt", Temper::Pleads, "Could it go slower? Only a little slower."),
    l(Voice::Victim, "belt", Temper::Warns, "You behind me: hold on to the rollers. They turn, but hold on."),
    l(Voice::Victim, "ask", Temper::Any, "Yes. That is me."),
    l(Voice::Victim, "ask", Temper::Pleads, "I am not a D. Somebody has read it wrong. Look again. Please look again."),
    l(Voice::Victim, "ask", Temper::Bargains, "I know where there is copper. A whole roof of it. I can show you."),
    l(Voice::Victim, "ask", Temper::Talks, "{name}, yes. I should like it to be written down properly. People get it wrong."),
    l(Voice::Victim, "ask", Temper::Proud, "That is my name. You may say it once more, and then I have finished with you."),
    l(Voice::Victim, "ask", Temper::Fights, "Come down here and say it."),
    l(Voice::Victim, "ask", Temper::Warns, "It says the name so that you lie still. Don't lie still."),
    l(Voice::Victim, "heat", Temper::Any, "So that is what it looks like."),
    l(Voice::Victim, "heat", Temper::Pleads, "Shut it. Please shut it, only for a moment, I can't think."),
    l(Voice::Victim, "heat", Temper::Talks, "My feet say it is summer."),
    l(Voice::Victim, "heat", Temper::Fights, "No. No. No. No."),
    l(Voice::Victim, "grip", Temper::Any, "Wait. Wait. I have not finished."),
    l(Voice::Victim, "grip", Temper::Fights, "I've got it. You will have to break them."),
    l(Voice::Victim, "grip", Temper::Pleads, "One minute, and then I will let go. I promise. I promise."),
    l(Voice::Victim, "last", Temper::Any, "Is somebody there? You, by the rail. Say something."),
    l(Voice::Victim, "last", Temper::Talks, "Tell them I was polite."),
    l(Voice::Victim, "last", Temper::Proud, "I was afraid of the belt. I am not afraid of this."),
    l(Voice::Victim, "last", Temper::Bargains, "There is a ring in my coat. Ask for the coat. You can have it, only ask."),
    l(Voice::Victim, "last", Temper::Numb, "It is quite light."),
    l(Voice::Victim, "sill", Temper::Any, "My feet. My feet are in it."),
    l(Voice::Victim, "sill", Temper::Proud, "What are you waiting for?"),
    l(Voice::Victim, "turned", Temper::Any, "Which way do I go now?"),
    l(Voice::Victim, "turned", Temper::Pleads, "Thank you. Thank you. Thank you."),
    l(Voice::Victim, "turned", Temper::Fights, "I will know your face."),
    l(Voice::Victim, "turned", Temper::Talks, "I thought of the kitchen. Of the drawer that sticks. Isn't that odd."),
    l(Voice::Victim, "bell", Temper::Any, "Will somebody tell me what is under me?"),
    l(Voice::Victim, "bell", Temper::Talks, "One can see the whole hall from up here. There must be forty of us."),
    l(Voice::Watcher, "tap", Temper::Any, "That is the whole of last week."),
    l(Voice::Watcher, "tap", Temper::Warns, "Don't look into it. You will see somebody."),
    l(Voice::Watcher, "warm", Temper::Any, "One ought not to. But it is the only warm place in the house."),
    l(Voice::Watcher, "warm", Temper::Talks, "My fingers come back when I hold them there."),
];


/// How far back its middle is.
const BACK: f32 = 1.35;
/// Its outline: how far out it is at which height.
const SKIN: [[f32; 2]; 14] = [[2.30, 0.0], [2.62, 0.45], [2.86, 0.98], [2.98, 1.9], [2.94, 2.78], [2.78, 3.7], [2.46, 4.6], [2.06, 5.5], [1.70, 6.5], [1.46, 7.6], [1.36, 8.8], [1.40, 10.1], [1.56, 11.5], [1.88, 12.6]];
/// The hall of the black house is lower: whatever is above the brow is pressed together.
fn high(s: &Spec, y: f32) -> f32 {
    if s.house == 1 && y > 4.4 { 4.4 + (y - 4.4) * 0.695 } else { y }
}
/// How far out its skin is at a height (as measured in the pale house).
fn skin(y: f32) -> f32 {
    let i = SKIN.windows(2).position(|w| y <= w[1][1]).unwrap_or(SKIN.len() - 2);
    let (a, b) = (SKIN[i], SKIN[i + 1]);
    a[0] + (b[0] - a[0]) * ((y - a[1]) / (b[1] - a[1])).clamp(0.0, 1.0)
}
/// Round its axis: so many degrees from the front (towards +x), so far out, so high.
fn round(deg: f32, r: f32, y: f32) -> P3 {
    let (s, c) = deg.to_radians().sin_cos();
    [s * r, y, BACK - c * r]
}
/// Where the peel stands, and how high its board is.
const PEEL: P3 = [0.0, 1.14, -3.25];
/// How high the metal stands in it.
const BATH: f32 = 0.92;
/// Where the eye is.
const EYE: P3 = [0.0, 3.74, -1.60];
/// The mouth of the crop, the middle of its rim: it is held out into the hall on a long neck, like the mouth of something that wants to be fed.
fn crop(s: &Spec) -> P3 {
    if s.house == 1 { [-5.4, 3.5, -5.9] } else { [-4.9, 4.4, -7.8] }
}
/// Where the middle of the ladle is that is filled from here.
fn ladle_at(s: &Spec) -> [f32; 2] {
    if s.house == 1 { [-2.1, -8.0] } else { [-1.4, -10.9] }
}
/// The runner: from under the beak it goes to a basin (it has to get round a column there), and from that towards the ladle. Where it begins; where the basin is; how low its end lies.
const RUNNER: [f32; 3] = [-4.45, 2.78, -0.10];
fn basin(s: &Spec) -> [f32; 2] {
    if s.house == 1 { [-3.0, -3.9] } else { [-2.28, -5.9] }
}
const SPILL: f32 = 2.36;
/// How long the tongue is, and how far it is drawn up when nothing runs.
const TONGUE: f32 = 1.30;
const DRAWN: f32 = 82.0;
/// Pieces of it that run red one after another: before the basin, the basin, behind it, the tongue.
const GUTTER: usize = 10;
const RINGS: usize = 8;
const PIPE: usize = 8;
const GUL: usize = 9;
const NECK: usize = 6;
const LOADS: usize = 9;

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let gut = if black { S::HOSE } else { S::GULLET };
    let skn = if black { S::SOOTED.lit(0.72).rust(0.12, 12.0) } else { S::SOOTED.rust(0.15, 13.0) };
    let hy = |y: f32| high(s, y);
    // ------------------------------------------------------------------ what it sits on: a plate, and seven toes that have hold of the floor
    shell(k, [0.0, 0.0, BACK], &[[3.05, 0.0], [3.05, 0.16], [2.4, 0.30]], 20, S::PLATE_DARK);
    for deg in [34.0f32, 68.0, 104.0, 142.0] {
        for d in [-deg, deg] {
            let v = |r: f32, y: f32| Vec3::from(round(d, r, y));
            k.gut(&[(v(2.35, 1.10), 0.34), (v(2.92, 0.74), 0.30), (v(3.22, 0.34), 0.22), (v(3.42, 0.05), 0.07)], 7, if deg < 40.0 { bone } else { S::BLACK_IRON });
        }
    }
    // ------------------------------------------------------------------ the belly itself, in one piece below the mouth and above it, with the mouth left out between
    let line = |a: usize, b: usize| SKIN[a..=b].iter().map(|q| [q[0], hy(q[1])]).collect::<Vec<_>>();
    shell(k, [0.0, 0.0, BACK], &line(0, 2), 20, skn);
    shell(k, [0.0, 0.0, BACK], &line(4, 8), 20, skn);
    shell(k, [0.0, 0.0, BACK], &line(8, 13), 20, skn);
    for i in 0..20 {
        // (the three in front are the mouth)
        if i < 2 || i == 19 { continue; }
        let (a0, a1) = ((i as f32 - 0.5) * 18.0, (i as f32 + 0.5) * 18.0);
        let q = |a: f32, r: f32, y: f32| Vec3::from(round(a, r / 9f32.to_radians().cos() * 0.988, y));
        for (lo, hi) in [(2, 3), (3, 4)] { k.quad([q(a1, SKIN[hi][0], SKIN[hi][1]), q(a1, SKIN[lo][0], SKIN[lo][1]), q(a0, SKIN[lo][0], SKIN[lo][1]), q(a0, SKIN[hi][0], SKIN[hi][1])], Some(Vec3::from(round(a0 + 9.0, 1.0, 0.0)) - Vec3::Z * BACK), skn); }
    }
    // ------------------------------------------------------------------ what is behind the teeth: a room of brick, and a lake in it
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let hot = S::EMBER.lit(0.62);
    k.quad([v(1.5, 2.95, 1.5), v(1.5, 0.6, 1.5), v(-1.5, 0.6, 1.5), v(-1.5, 2.95, 1.5)], Some(Vec3::NEG_Z), S::FIREBRICK.soot(-0.3).lit(1.25));
    k.quad([v(1.5, 1.7, 1.46), v(1.5, 0.6, 1.46), v(-1.5, 0.6, 1.46), v(-1.5, 1.7, 1.46)], Some(Vec3::NEG_Z), hot);
    for x in [-1.0f32, 1.0] {
        k.quad([v(x * 1.42, 2.95, -1.4), v(x * 1.42, 0.6, -1.4), v(x * 1.42, 0.6, 1.5), v(x * 1.42, 2.95, 1.5)], Some(Vec3::X * -x), S::FIREBRICK.soot(-0.3).lit(1.2));
        k.quad([v(x * 1.40, 1.5, -1.4), v(x * 1.40, 0.6, -1.4), v(x * 1.40, 0.6, 1.5), v(x * 1.40, 1.5, 1.5)], Some(Vec3::X * -x), hot);
    }
    k.quad([v(-1.5, 2.92, -1.5), v(-1.5, 2.92, 1.5), v(1.5, 2.92, 1.5), v(1.5, 2.92, -1.5)], Some(Vec3::NEG_Y), S::FIREBRICK);
    k.part("bath", [0.0, BATH, 0.05], |k| {
        k.lid(&Bench::round(Vec3::ZERO, Vec3::Y, 1.62, 14), Vec3::Y, S::MOLTEN);
        k.lamp([0.0, 0.14, -1.05], [1.0, 0.46, 0.13], 10.0);
    });
    for i in 0..4 {
        let (x, z) = ([-0.62, 0.50, -0.15, 0.75][i], [-0.55, -0.70, 0.35, 0.30][i]);
        k.part(&format!("crust{i}"), [x, BATH + 0.012, z], |k| { let r = [0.34, 0.26, 0.40, 0.22][i]; k.lathe([0.0, -0.03, 0.0], [0.0, 1.0, 0.0], &[[r * 0.8, 0.0], [r, 0.025], [r * 0.7, 0.05]], 7, S::BLACK_IRON.lit(0.8)); });
    }
    // ------------------------------------------------------------------ the mouth: a chin, two cheeks, a lip of brick all round, and the muscles that shut it
    k.hull([[-1.42, 0.30, -1.95], [1.42, 0.30, -1.95], [1.55, 0.30, -0.9], [-1.55, 0.30, -0.9], [-1.30, 0.96, -2.10], [1.30, 0.96, -2.10], [1.50, 0.96, -0.9], [-1.50, 0.96, -0.9]], S::PLATE_DARK).band(F::Front, 0.44, 0.12, S::HAZARD);
    k.both(|k| {
        k.hull([[0.92, 0.80, -2.04], [1.50, 0.60, -1.78], [1.72, 0.60, -0.9], [0.92, 0.80, -0.9], [0.92, 2.80, -2.04], [1.40, 2.90, -1.80], [1.66, 2.96, -0.9], [0.92, 2.80, -0.9]], S::BLACK_IRON).panel(F::Sides, 0.10).clad(F::L, S::FIREBRICK.soot(0.0).lit(1.1));
        // (they come down from the brow, round the corner of the mouth, and are fast in the chin)
        k.gut(&[(v(0.70, 3.42, -1.90), 0.05), (v(1.14, 2.86, -2.12), 0.10), (v(1.26, 2.0, -2.16), 0.13), (v(1.20, 1.2, -2.18), 0.11), (v(0.86, 0.56, -2.12), 0.05)], 7, S::SINEW_DARK);
        k.gut(&[(v(1.10, 3.70, -1.55), 0.04), (v(1.44, 2.80, -1.96), 0.09), (v(1.52, 1.9, -1.96), 0.11), (v(1.46, 1.1, -1.98), 0.09), (v(1.14, 0.46, -2.02), 0.04)], 7, if black { S::HOSE } else { S::SINEW });
    });
    k.hull([[-1.0, 2.80, -2.02], [1.0, 2.80, -2.02], [1.0, 2.80, -0.9], [-1.0, 2.80, -0.9], [-1.0, 3.06, -1.90], [1.0, 3.06, -1.90], [1.0, 3.06, -0.9], [-1.0, 3.06, -0.9]], S::BLACK_IRON);
    let lip: Vec<(Vec3, f32)> = (0..=18).map(|i| { let a = i as f32 / 18.0 * TAU; let (x, y) = (a.sin(), a.cos()); (v(x.signum() * x.abs().powf(0.55) * 1.02, 1.88 - y.signum() * y.abs().powf(0.6) * 0.93, -2.06 - 0.03 * (a * 3.0).sin()), 0.125 + 0.02 * (a * 5.0).cos()) }).collect();
    k.gut(&lip, 7, S::FIREBRICK.soot(0.0).lit(0.9));
    // the teeth of the lower jaw: they stand where the peel does not go
    k.both(|k| { for (x, l) in [(0.62f32, 0.24f32), (0.80, 0.34)] { k.cone([x, 0.96, -2.0], [x - 0.03, 0.98 + l, -2.03], 0.085, 0.012, 6, bone); } });
    // ------------------------------------------------------------------ the upper jaw: nine teeth as long as an arm on one hinge, and the light comes out between them
    let door = k.part("door", [0.0, 2.72, -1.94], |k| {
        k.tube([-0.98, 0.0, 0.0], [0.98, 0.0, 0.0], 0.13, 10, S::IRON);
        for i in 0..9 {
            let x = -0.80 + 0.20 * i as f32;
            let l = [1.52, 1.66, 1.58, 1.70, 1.62, 1.71, 1.56, 1.67, 1.50][i];
            let q = 0.004 * ((i * 7) % 5) as f32;
            k.loft(&[([x, 0.02, 0.0], [0.17, 0.17], 3.0), ([x, -0.40, -0.05 - q], [0.165, 0.16], 2.8), ([x + q, -1.0, -0.06], [0.145, 0.13], 2.6), ([x + q, -l + 0.26, -0.03], [0.10, 0.09], 2.3), ([x, -l, 0.02], [0.012, 0.012], 2.0)], [0.0, 1.0, 0.0], 7, if black { S::STEEL.lit(0.55) } else { S::BONE });
        }
        // two straps that hold them together, and a third where one has cracked
        for y in [-0.30, -0.86] { k.cube([0.0, y, -0.145], [1.84, 0.11, 0.035], S::PLATE_DARK); k.rivets([-0.80, y, -0.16], [0.80, y, -0.16], [0.0, 0.0, -1.0], 9, 0.020, S::STEEL); }
        k.cube_r([0.40, -1.06, -0.135], [0.36, 0.06, 0.03], [0.0, 0.0, 9.0], S::ENAMEL_RED);
        k.both(|k| { k.tube([0.88, -0.86, -0.18], [0.88, -0.86, -0.06], 0.045, 7, S::STEEL); });
    });
    // what draws it up: a drum on either side of the brow, and a chain that is always tight
    for (n, x) in [("drum.l", -1.0f32), ("drum.r", 1.0)] {
        k.part(n, [x * 1.02, 4.42, -1.66], |k| { k.tube([-0.12, 0.0, 0.0], [0.12, 0.0, 0.0], 0.20, 10, S::IRON); k.gear([x * 0.17, 0.0, 0.0], [1.0, 0.0, 0.0], 0.30, 16, 0.045, 0.06, S::STEEL); });
        k.cube([x * 1.02, 4.42, -1.20], [0.50, 0.30, 0.80], S::BLACK_IRON);
        k.chain(&format!("{n}.chain"), (0, [x * 1.02, 4.30, -1.86]), (door, [x * 0.88, -0.86, -0.16]), 2.5, 0.070, S::IRON);
        taut(k);
    }
    // ------------------------------------------------------------------ the eye: a socket of bone, two lids, and whoever keeps the fire behind them
    let e = Vec3::from(EYE);
    let rim: Vec<(Vec3, f32)> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; (e + v(a.sin() * 0.64, a.cos() * 0.55 + 0.03, 0.02 - 0.05 * (a * 2.0).cos()), 0.105 + 0.03 * (1.0 + a.cos()) * 0.5) }).collect();
    k.gut(&rim, 7, bone);
    k.tube([0.0, EYE[1], -1.25], [0.0, EYE[1], -1.50], 0.62, 14, S::FIREBRICK.lit(0.7));
    // (a heavy brow, and what it hangs by)
    k.gut(&[(v(-1.30, 4.02, -1.40), 0.08), (v(-0.72, 4.42, -1.94), 0.17), (v(0.0, 4.50, -2.12), 0.20), (v(0.72, 4.42, -1.94), 0.17), (v(1.30, 4.02, -1.40), 0.08)], 8, bone);
    k.tendons([0.0, hy(5.9), -0.55], [-0.80, 4.52, -1.90], [0.80, 4.52, -1.90], 5, 0.045, S::SINEW_DARK);
    for (n, up) in [("lid.up", 1.0f32), ("lid.low", -1.0)] {
        k.part(n, [0.0, EYE[1] + 0.02, EYE[2] + 0.02], |k| {
            // (a quarter of a ball, in strips)
            const A: usize = 7;
            let q = |i: usize, j: usize| { let (a, b) = ((i as f32 / A as f32 - 0.5) * 168.0f32.to_radians(), j as f32 / 3.0 * 84.0f32.to_radians()); v(a.sin() * b.cos() * 0.555, up * b.sin() * 0.50, -a.cos() * b.cos() * 0.555) };
            for j in 0..3 { for i in 0..A { let c = [q(i + 1, j + 1), q(i + 1, j), q(i, j), q(i, j + 1)]; let mid = (c[0] + c[1] + c[2] + c[3]) * 0.25; k.quad(c, Some(mid), S::PLATE_DARK.lit(1.15)); } }
            let edge: Vec<(Vec3, f32)> = (0..=A).map(|i| (q(i, 0) + v(0.0, up * 0.012, 0.0), 0.030)).collect();
            k.gut(&edge, 5, bone);
            if up > 0.0 { for i in 1..A { let p = q(i, 0); k.talon(p.into(), [p.x * 1.2, 0.25, p.z], [0.0, 1.0, -0.2], 0.13, 0.016, S::BLACK_IRON); } }
        });
    }
    k.part_r("stoker", [0.0, EYE[1] - 0.25, EYE[2] + 0.10], [-9.0, 0.0, 0.0], |k| { throat::throat_in(k, 0, [0.0; 3], true, s.house); });
    k.cube([0.0, EYE[1] - 0.46, -1.78], [0.10, 0.05, 0.08], S::LAMP_AMBER);
    k.part("glow.eye", [0.0, EYE[1] - 0.36, -1.98], |k| k.lamp([0.0; 3], [1.0, 0.62, 0.24], 2.6));
    // ------------------------------------------------------------------ ribs, from a spine nobody sees, round both sides, down towards the mouth
    for i in 0..RINGS {
        let y = 1.0 + 0.66 * i as f32;
        k.part(&format!("rib{i}"), [0.0, hy(y), BACK + skin(y)], |k| {
            let stop = if y < 3.0 { 41.0 } else if y < 4.6 { 30.0 } else { 14.0 + 3.0 * (i % 2) as f32 };
            let half = |k: &mut Bench, x: f32, stop: f32| {
                let path: Vec<(Vec3, f32)> = (0..=11).map(|j| {
                    let u = j as f32 / 11.0;
                    let (deg, yy) = (180.0 + (stop - 180.0) * u, y + 0.22 * (u * PI).sin() - 0.62 * u * u);
                    let p = Vec3::from(round(deg * x, skin(yy.max(0.3)) + 0.07 + 0.05 * (u * PI).sin(), hy(yy)));
                    (p - v(0.0, hy(y), BACK + skin(y)), 0.150 * (1.0 - 0.52 * u) + 0.018 * (u * 40.0).sin())
                }).collect();
                k.gut(&path, 7, bone);
            };
            // (two have been broken off short, one on either side)
            if i == 3 || i == 5 { half(k, 1.0, if i == 3 { 84.0 } else { stop }); half(k, -1.0, if i == 5 { 62.0 } else { stop }); } else {
                let c = k.cast(|k| half(k, 1.0, stop));
                k.put(&c, Affine3A::IDENTITY);
                k.put(&c, Affine3A::from_scale(v(-1.0, 1.0, 1.0)));
            }
        });
    }
    // a belt of boiler plate that holds a crack together, and what was hung on it since
    if s.variant != 1 {
        for i in 0..20 { let (a, b) = (i as f32 * 18.0 - 9.0, i as f32 * 18.0 + 9.0); if (60.0..300.0).contains(&a) { k.beam(round(a, 2.97, 3.42), round(b, 2.97, 3.42), 0.05, 0.16, S::PLATE_RUST); } }
        k.tube(round(66.0, 3.05, 3.30), round(66.0, 3.05, 3.56), 0.07, 8, S::BRASS);
    }
    // ------------------------------------------------------------------ the throat: rings that go up it one after another, as something is swallowed the wrong way
    let one = k.cast(|k| {
        let q: Vec<(Vec3, f32)> = (0..=16).map(|j| { let a = (200.0 - 400.0 * j as f32 / 16.0f32).clamp(-168.0, 168.0).to_radians(); (v(a.sin() * 1.45, 0.03 * (a * 3.0).cos(), -a.cos() * 1.45), 0.115 - 0.05 * (a.abs() / PI).powi(4)) }).collect();
        k.gut(&q, 6, bone);
    });
    for i in 0..RINGS {
        let y = 6.6 + 0.78 * i as f32;
        k.part(&format!("neck{i}"), [0.0, hy(y), BACK], |k| { let r = (skin(y) + 0.05) / 1.45; k.put(&one, Affine3A::from_scale_rotation_translation(v(r, 1.0, r), Quat::from_rotation_y(0.05 * (i % 3) as f32), Vec3::ZERO)); });
    }
    // what climbs up it: hoses as thick as a leg, and a wire that somebody has let hang
    for (a0, a1, r, m) in [(-34.0f32, -52.0f32, 0.13f32, S::HOSE), (26.0, 58.0, 0.10, S::SINEW_DARK), (-72.0, -20.0, 0.11, S::HOSE)] {
        let q = |a: f32, y: f32, o: f32| Vec3::from(round(a, skin(y) + o, hy(y)));
        k.gut(&crate::shapes::curve(&[q(a0, 5.0, 0.0), q(a0 + (a1 - a0) * 0.2, 6.0, 0.20), q(a0 + (a1 - a0) * 0.5, 8.0, 0.18), q(a0 + (a1 - a0) * 0.8, 10.2, 0.20), q(a1, 11.6, 0.0)], 4).into_iter().map(|p| (p, r)).collect::<Vec<_>>(), 7, m);
    }
    // ------------------------------------------------------------------ two lungs of hide, and a windpipe from each into its side
    for (n, x, foot, w, h) in [("l", 1.0f32, [3.72f32, 0.0f32, 0.35f32], 0.62f32, 2.25f32), ("r", -1.0, [-3.55, 0.0, 2.55], 0.56, 1.75)] {
        k.stand(foot, [w * 2.1, 0.22, w * 2.7], S::PLATE_DARK).band(F::Sides, 0.0, 0.08, S::HAZARD);
        k.part(&format!("lung.{n}"), [foot[0], 0.20, foot[2]], |k| {
            k.loft(&[([0.0, 0.0, 0.0], [w * 1.7, w * 2.2], 3.0), ([0.0, h * 0.20, 0.0], [w * 2.0, w * 2.6], 2.5), ([0.0, h * 0.50, 0.0], [w * 1.9, w * 2.5], 2.3), ([0.0, h * 0.78, 0.0], [w * 1.4, w * 1.8], 2.2), ([0.0, h, 0.0], [w * 0.6, w * 0.7], 2.0)], [0.0, 1.0, 0.0], 14, if black { S::RUBBER.lit(1.2) } else { S::HIDE });
            // the staves it is laced to
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU + 0.2;
                let q = |r: f32, y: f32| v(a.sin() * r * 1.0, y, a.cos() * r * 1.28);
                k.gut(&[(q(w * 0.86, 0.02), 0.032), (q(w * 1.04, h * 0.24), 0.042), (q(w * 0.98, h * 0.52), 0.036), (q(w * 0.70, h * 0.80), 0.030), (q(w * 0.30, h * 0.99), 0.022)], 5, bone);
            }
            if x < 0.0 { k.cube_r([-w * 0.98, h * 0.36, 0.10], [0.03, 0.34, 0.42], [0.0, 0.0, -4.0], S::WEBBING); }
        });
        // (rings of gristle, one on the next, that swell with every breath)
        let path = crate::shapes::curve(&if x > 0.0 { vec![v(foot[0], 0.20 + h - 0.05, foot[2]), v(3.95, 3.5, 0.40), v(3.55, 4.35, 0.62), v(2.75, 4.30, 0.95), v(2.25, 3.95, 1.10)] } else { vec![v(foot[0], 0.20 + h - 0.05, foot[2]), v(-3.85, 2.9, 2.45), v(-3.50, 3.75, 2.25), v(-2.85, 3.90, 1.95), v(-2.35, 3.60, 1.75)] }, 6);
        let long: f32 = path.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        for i in 0..PIPE {
            let one = long / PIPE as f32;
            let pts: Vec<Vec3> = (0..=4).map(|j| crate::shapes::along(&path, one * (i as f32 + j as f32 / 4.0 * 1.06)).0).collect();
            let mid = pts[2];
            k.part(&format!("pipe.{n}{i}"), mid.into(), |k| {
                let r = w * 0.56;
                let q: Vec<(Vec3, f32)> = pts.iter().enumerate().map(|(j, p)| (*p - mid, r * [0.84, 1.0, 1.02, 0.98, 0.84][j])).collect();
                k.gut(&q, 9, gut);
            });
        }
    }
    // ------------------------------------------------------------------ the crop: a funnel, a bell in it, and a gullet that comes out beside its brow like a trunk
    let c = crop(s);
    k.vessel([c[0], c[1] - 1.05, c[2]], &[[0.50, 0.0], [0.66, 0.18], [1.02, 0.72], [1.16, 1.02], [1.22, 1.05]], 0.07, 12, S::PLATE_DARK, S::SOOTED);
    k.ring([c[0], c[1] - 0.02, c[2]], 9, 1.16, |k, i| { if i != 4 { k.talon([0.0, -0.04, 0.0], [0.0, 1.0, -0.25], [0.0, 0.25, 1.0], 0.36 + 0.10 * (i % 3) as f32, 0.060, bone); } });
    let path = crate::shapes::curve(&if black {
        vec![v(c[0], c[1] - 0.98, c[2]), v(-5.45, 2.36, -5.60), v(-5.55, 2.55, -4.50), v(-5.20, 3.55, -3.20), v(-3.60, 4.30, -2.50), v(-2.05, 4.62, -2.02), v(-1.50, 4.72, -0.90), v(-1.05, 4.75, -0.10)]
    } else {
        vec![v(c[0], c[1] - 0.98, c[2]), v(-4.95, 3.12, -7.35), v(-4.90, 3.20, -6.10), v(-4.62, 4.15, -4.75), v(-3.50, 4.95, -3.40), v(-2.15, 5.22, -2.15), v(-1.55, 5.25, -0.95), v(-1.10, 5.20, -0.05)]
    }, 6);
    let long: f32 = path.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    for i in 0..GUL {
        let one = long / GUL as f32;
        let pts: Vec<Vec3> = (0..=5).map(|j| crate::shapes::along(&path, one * (i as f32 + j as f32 / 5.0 * 1.08)).0).collect();
        let mid = pts[2];
        k.part(&format!("gul{i}"), mid.into(), |k| { let q: Vec<(Vec3, f32)> = pts.iter().enumerate().map(|(j, p)| (*p - mid, (0.42 + 0.014 * i as f32) * [0.86, 1.0, 1.03, 1.03, 1.0, 0.86][j])).collect(); k.gut(&q, 10, gut); });
    }
    // (it is tired, and leans on a crutch; and it is held up from its own brow by its sinews)
    let (cx, cz) = if black { (-5.85, -2.9) } else { (-5.45, -4.75) };
    let up = crate::shapes::along(&path, long * 0.36).0;
    k.stand([cx, 0.0, cz], [0.62, 0.10, 0.62], S::BLACK_IRON);
    k.block([cx, 0.0, cz], [0.6, 1.8, 0.6]);
    k.gut(&[(v(cx, 0.05, cz), 0.17), (v(cx + 0.04, 0.50, cz - 0.02), 0.11), (v(cx + 0.02, up.y * 0.55, cz - 0.05), 0.095), (v((cx + up.x) * 0.5 - 0.10, up.y - 0.72, (cz + up.z) * 0.5), 0.115), (up - Vec3::Y * 0.40, 0.17)], 8, bone);
    k.gut(&[(v(cx + 0.02, up.y * 0.62, cz - 0.05), 0.07), (up + v(-0.62, -0.42, 0.12), 0.080), (up + v(-0.55, 0.20, 0.02), 0.045)], 6, bone);
    k.tube([cx + 0.03, 1.40, cz - 0.04], [cx + 0.03, 1.82, cz - 0.05], 0.140, 8, S::WEBBING);
    let top = Vec3::from(round(-16.0, skin(7.4) - 0.05, hy(7.4)));
    let (a, b) = (crate::shapes::along(&path, long * 0.50).0, crate::shapes::along(&path, long * 0.70).0);
    k.tendons(top.into(), (a + Vec3::Y * 0.40).into(), (b + Vec3::Y * 0.44).into(), 5, 0.045, S::SINEW_DARK);
    for (i, (x, z, l)) in [(-0.62f32, -1.02f32, 1.1f32), (0.98, -0.72, 0.8)].into_iter().enumerate() {
        let h = k.part(&format!("hook{i}"), [c[0] + x, c[1] - 0.10 - l, c[2] + z], |k| k.hook([0.0; 3], 0.30, S::IRON));
        k.chain(&format!("hook{i}.chain"), (0, [c[0] + x * 0.98, c[1] - 0.06, c[2] + z * 0.98]), (h, [0.0, 0.03, 0.0]), l + 0.06, 0.055, S::IRON);
    }
    k.part("bell", [c[0], c[1] - 0.62, c[2]], |k| {
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.80, -0.20], [0.72, -0.04], [0.40, 0.22], [0.10, 0.42], [0.06, 0.46]], 12, S::BLACK_IRON);
        k.tube([0.0, 0.40, 0.0], [0.0, 1.95, 0.0], 0.045, 7, S::ROD);
    });
    // (a beam on a trestle on the rim lets it down, with an iron pear at its other end)
    k.part("rocker", [c[0], c[1] + 1.32, c[2] + 1.22], |k| {
        k.gut(&[(v(0.0, 0.02, -1.24), 0.055), (v(0.0, 0.16, -0.60), 0.085), (v(0.0, 0.08, 0.0), 0.12), (v(0.0, 0.14, 0.60), 0.085), (v(0.0, 0.0, 1.20), 0.065)], 7, bone);
        k.tube([-0.20, 0.08, 0.0], [0.20, 0.08, 0.0], 0.075, 8, S::STEEL);
        k.lathe([0.0, 0.03, 1.18], [0.0, -1.0, 0.0], &[[0.03, 0.0], [0.05, 0.30], [0.22, 0.62], [0.26, 0.82], [0.14, 0.98]], 9, S::BLACK_IRON);
    });
    for x in [-0.17f32, 0.17] { k.beam([c[0] + x, c[1] + 1.42, c[2] + 1.22], [c[0] + x * 2.4, c[1] - 0.12, c[2] + 1.10], 0.08, 0.10, S::IRON); }
    for i in 0..LOADS {
        let a = i as f32 * 2.4;
        let r = 0.20 + 0.56 * ((i * 5) % LOADS) as f32 / LOADS as f32;
        k.part_r(&format!("load{i}"), [c[0] + a.sin() * r, c[1] + 0.08 + 0.10 * ((i * 3) % 4) as f32, c[2] + a.cos() * r], [i as f32 * 37.0, i as f32 * 71.0, i as f32 * 23.0], |k| scrap(k, i));
    }
    // ------------------------------------------------------------------ three rods through its roof: black fingers on its shoulders, three fangs behind the teeth
    for i in 0..3 {
        let (x, z) = ([-0.62, 0.0, 0.62][i], [-0.42, -0.58, -0.42][i]);
        k.part(&format!("rod{i}"), [x, 2.95, z], |k| {
            let top = hy(8.9) - 2.95;
            k.tube([0.0, 0.10, 0.0], [0.0, top, 0.0], 0.135, 9, S::BLACK_IRON.lit(0.8));
            k.cone([0.0, 0.10, 0.0], [0.0, -0.22, 0.0], 0.135, 0.050, 9, S::EMBER);
            k.tube([0.0, top - 0.62, 0.0], [0.0, top - 0.30, 0.0], 0.23, 10, S::COPPER);
            k.cube([0.0, top - 0.46, -0.24], [0.16, 0.22, 0.10], S::BRASS);
        });
        k.tube([x, hy(5.72), z], [x, hy(6.06), z], 0.24, 10, S::IRON);
    }
    let bar = hy(9.2);
    k.beam([-0.95, bar, 0.02], [0.95, bar, 0.02], 0.10, 0.26, S::COPPER);
    for i in 0..3 {
        let x = [-0.62f32, 0.0, 0.62][i];
        let r = k.bones.iter().position(|b| b.name == format!("rod{i}")).unwrap_or(0) as crate::kit::Id;
        slack(k, &format!("rod{i}.lead"), (0, [x * 1.3, bar, -0.03], [0.0, 0.3, -1.0]), (r, [0.0, hy(8.9) - 2.95 - 0.46, -0.29], [0.0, -0.3, -1.0]), 1.75, 0.050, 10, S::COPPER_PIPE);
    }
    // ------------------------------------------------------------------ the beak at its right flank: it does not run by itself, it is brought up
    let path = crate::shapes::curve(&[v(-2.42, 1.20, 0.05), v(-3.15, 1.40, 0.02), v(-3.62, 2.30, 0.0), v(-3.72, 3.30, -0.02), v(-4.02, 3.74, -0.06), v(-4.40, 3.52, -0.16)], 6);
    let long: f32 = path.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    for i in 0..NECK {
        let one = long / NECK as f32;
        let pts: Vec<Vec3> = (0..=4).map(|j| crate::shapes::along(&path, one * (i as f32 + j as f32 / 4.0 * 1.07)).0).collect();
        let (mid, fat) = (pts[2], 0.36 - 0.035 * i as f32);
        k.part(&format!("beak{i}"), mid.into(), |k| { let q: Vec<(Vec3, f32)> = pts.iter().enumerate().map(|(j, p)| (*p - mid, fat * [0.88, 1.0, 1.04, 1.0, 0.86][j])).collect(); k.gut(&q, 9, S::SOOTED.weave(crate::paint::Weave::Rings(5))); });
    }
    let (bx, by, bz) = (RUNNER[0], 3.28, -0.30);
    k.lathe([bx + 0.02, by + 0.36, bz + 0.06], [-0.05, -1.0, -0.22], &[[0.20, 0.0], [0.27, 0.10], [0.23, 0.30], [0.16, 0.44]], 9, S::FIREBRICK);
    for x in [-1.0f32, 1.0] { k.gut(&[(v(bx + x * 0.20, by + 0.42, bz + 0.05), 0.05), (v(bx + x * 0.14, by + 0.10, bz - 0.16), 0.04), (v(bx + x * 0.05, by - 0.14, bz - 0.20), 0.012)], 5, bone); }
    k.part("plug", [bx, by - 0.04, bz - 0.03], |k| { k.lathe([0.0, 0.08, 0.0], [0.0, -1.0, -0.1], &[[0.10, 0.0], [0.15, 0.06], [0.13, 0.15], [0.03, 0.21]], 8, S::HIDE.lit(1.3)); });
    k.gut(&[(v(-2.2, 0.35, -0.35), 0.13), (v(-3.0, 0.60, -0.32), 0.10), (v(-3.50, 1.95, -0.20), 0.12)], 7, bone);
    k.on(crate::kit::BASE, |k| { stream(k, "tap", [bx, by - 0.10, bz - 0.04], [0.0, -1.0, -0.35], [RUNNER[0], RUNNER[1] - 0.12, RUNNER[2] - 0.34], 4, 0.085, S::MOLTEN); });
    // ------------------------------------------------------------------ and the runner: from under the beak to a basin, from there to the ladle; and a tongue at its end
    {
        let ([kx, kz], [lx, lz]) = (basin(s), ladle_at(s));
        let on = v(lx - kx, 0.0, lz - kz).normalize();
        let from = Vec3::from(RUNNER);
        let end = v(lx, SPILL, lz) - on * (TONGUE + 0.32);
        let (la, lb) = (v(kx - from.x, 0.0, kz - from.z).length(), v(end.x - kx, 0.0, end.z - kz).length());
        let knee = v(kx, from.y + (SPILL - from.y) * la / (la + lb), kz);
        trough(k, from, knee + (from - knee).with_y(0.0).normalize() * 0.36, 0, 4, if black { &[0.9, 2.6] } else { &[1.0, 3.3] }, bone);
        k.vessel([knee.x, knee.y - 0.40, knee.z], &[[0.26, 0.0], [0.46, 0.14], [0.52, 0.47]], 0.15, 11, S::PLATE_DARK, S::FIREBRICK.soot(-0.3));
        k.part("gutter4", [knee.x, knee.y - 0.10, knee.z], |k| { k.lid(&Bench::round(Vec3::ZERO, Vec3::Y, 0.40, 11), Vec3::Y, S::MOLTEN); });
        for i in 0..3 { let a = i as f32 / 3.0 * TAU + 0.4; let q = |r: f32, y: f32| v(knee.x + a.sin() * r, y, knee.z + a.cos() * r); k.gut(&[(q(0.36, knee.y - 0.30), 0.075), (q(0.66, knee.y - 0.62), 0.080), (q(0.72, knee.y * 0.42), 0.055), (q(0.50, 0.02), 0.030)], 6, bone); }
        k.block([knee.x, 0.0, knee.z], [0.9, 1.2, 0.9]);
        trough(k, knee + on * 0.36, end, 5, 4, if black { &[1.5] } else { &[1.3, 2.9] }, bone);
        // (what has been left in it from the last time hangs from its end)
        for (i, d) in [-0.10f32, 0.02, 0.12].into_iter().enumerate() { let l = [0.22, 0.44, 0.30][i]; let p = end + v(-on.z, 0.0, on.x) * d; k.gut(&[(p + v(0.0, -0.16, 0.0), 0.05), (p + v(0.0, -0.16 - l * 0.5, 0.0) + on * 0.04, 0.036), (p + v(0.0, -0.16 - l, 0.0) + on * 0.03, 0.008)], 5, S::BLACK_IRON); }
        // the tongue: it is let down over the ladle's rim, and drawn up again, on a chain from a crooked bone
        let yaw = (-on.x).atan2(-on.z).to_degrees();
        let tongue = k.part_r("tongue", end.into(), [0.0, yaw, 0.0], |k| {
            let l = TONGUE;
            k.hull([[-0.12, -0.15, -l], [0.12, -0.15, -l], [0.24, -0.30, -0.02], [-0.24, -0.30, -0.02], [-0.20, -0.07, -l], [0.20, -0.07, -l], [0.31, -0.10, -0.02], [-0.31, -0.10, -0.02]], S::PLATE_DARK);
            for d in [-1.0f32, 1.0] { let (a, b) = (d * 0.12, d * 0.20); k.hull([[a.min(b), -0.08, -l], [a.max(b), -0.08, -l], [(a + d * 0.07).max(b + d * 0.11), -0.12, 0.0], [(a + d * 0.07).min(b + d * 0.11), -0.12, 0.0], [a.min(b), 0.02, -l], [a.max(b), 0.02, -l], [(a + d * 0.07).max(b + d * 0.11), 0.07, 0.0], [(a + d * 0.07).min(b + d * 0.11), 0.07, 0.0]], S::FIREBRICK.soot(-0.5)); }
            k.both(|k| { k.gut(&[(v(0.30, -0.14, 0.06), 0.045), (v(0.29, -0.24, -0.45), 0.055), (v(0.20, -0.22, -0.95), 0.045), (v(0.13, -0.13, -1.34), 0.012)], 6, bone); });
            k.part("gutter9", [0.0, -0.045, 0.0], |k| { k.quad([v(0.185, 0.0, 0.04), v(0.115, -0.01, -l), v(-0.115, -0.01, -l), v(-0.185, 0.0, 0.04)], Some(Vec3::Y), S::MOLTEN); });
            let foot = v(lx, 1.05, lz) + on * 0.02;
            stream(k, "fall", [0.0, -0.05, -l - 0.01], [0.0, -0.25, -1.0], foot.into(), 8, 0.085, S::MOLTEN);
        });
        let hook = end - on * 0.42 + v(-on.z, 0.0, on.x) * 0.36;
        k.gut(&[(v(hook.x, SPILL - 0.30, hook.z), 0.080), (v(hook.x, SPILL + 0.55, hook.z), 0.070), (v(hook.x, SPILL + 1.35, hook.z) + on * 0.10, 0.060), (end + v(0.0, 1.78, 0.0) + on * 0.16, 0.050), (end + v(0.0, 1.70, 0.0) + on * 0.42, 0.022)], 7, bone);
        k.chain("tongue.chain", (0, (end + v(0.0, 1.70, 0.0) + on * 0.36).into()), (tongue, [0.0, 0.05, -1.06]), 1.95, 0.060, S::IRON);
        taut(k);
        // a cinder that never goes out, at the end; and the drop that comes of it
        k.part("drip", [end.x, SPILL - 0.60, end.z], |k| { k.lathe([0.0, 0.05, 0.0], [0.0, -1.0, 0.0], &[[0.008, 0.0], [0.024, 0.05], [0.030, 0.08], [0.014, 0.11]], 6, S::MOLTEN); });
        k.part("tapglow", [lx, SPILL - 0.10, lz], |k| k.lamp([0.0; 3], [1.0, 0.50, 0.15], 9.0));
        k.part("runglow", [knee.x, knee.y + 0.10, knee.z], |k| k.lamp([0.0; 3], [1.0, 0.44, 0.12], 7.0));
        k.socket("out.0", [lx, SPILL - 0.16, lz], [0.0, -1.0, 0.0]);
    }
    // ------------------------------------------------------------------ the peel: rails, a carriage, a round table on it, and on that a board that runs out in two pieces and tips
    for x in [-0.42, 0.42] { k.beam([x, 0.07, -4.15], [x, 0.07, -2.05], 0.09, 0.12, S::STEEL); }
    for z in [-3.9, -3.2, -2.5] { k.beam([-0.62, 0.03, z], [0.62, 0.03, z], 0.16, 0.06, S::PLATE_DARK); }
    let car = k.part("car", [0.0, 0.0, PEEL[2]], |k| {
        k.cube([0.0, 0.30, 0.0], [1.02, 0.18, 0.90], S::PLATE_DARK).band(F::Sides, 0.0, 0.09, S::HAZARD);
        for (x, z) in [(-0.42, -0.30), (0.42, -0.30), (-0.42, 0.30), (0.42, 0.30)] { k.tube([x - 0.04, 0.21, z], [x + 0.04, 0.21, z], 0.085, 8, S::STEEL); }
        k.lathe([0.0, 0.36, 0.0], [0.0, 1.0, 0.0], &[[0.34, 0.0], [0.26, 0.10], [0.16, 0.22], [0.15, 0.42], [0.24, 0.52]], 10, S::IRON);
    });
    let table = k.on(car, |k| k.part("table", [0.0, 0.88, 0.0], |k| {
        k.gear([0.0, 0.03, 0.0], [0.0, 1.0, 0.0], 0.36, 22, 0.04, 0.05, S::IRON);
        k.both(|k| { k.beam([0.24, 0.12, -0.78], [0.24, 0.12, 0.78], 0.07, 0.09, S::STEEL); });
        k.cube([0.0, 0.10, 0.0], [0.52, 0.06, 0.40], S::PLATE_DARK);
    }));
    let mid = k.on(table, |k| k.part("slide", [0.0, 0.185, 0.0], |k| { k.both(|k| { k.beam([0.16, 0.0, -0.92], [0.16, 0.0, 0.92], 0.06, 0.05, S::ROD); }); for z in [-0.88, 0.0, 0.88] { k.beam([-0.18, 0.0, z], [0.18, 0.0, z], 0.05, 0.04, S::IRON); } }));
    let peel = k.on(mid, |k| k.part("peel", [0.0, PEEL[1] - 0.88 - 0.185, 0.0], |k| {
        k.hull([[-0.40, -0.05, -1.02], [0.40, -0.05, -1.02], [0.38, -0.05, 0.94], [-0.38, -0.05, 0.94], [-0.42, 0.0, -1.04], [0.42, 0.0, -1.04], [0.40, 0.0, 1.06], [-0.40, 0.0, 1.06]], S::STEEL).draw(F::Top, |t, d| { for _ in 0..22 { let (u, v) = (d.int(2, t.w - 3), d.int(2, t.h - 3)); for i in 0..d.int(4, 20) { t.lift(u, v + i, -1.4); } } });
        // (it is a trough turned over: cheeks of plate hang down on both sides, and whatever hangs of whoever lies there hangs behind them)
        k.both(|k| { k.hull([[0.385, -0.30, -1.00], [0.425, -0.30, -1.00], [0.405, -0.16, 0.50], [0.370, -0.16, 0.50], [0.385, -0.02, -1.03], [0.425, -0.02, -1.03], [0.405, -0.02, 0.92], [0.370, -0.02, 0.92]], S::PLATE_DARK); k.rivets([0.428, -0.07, -0.92], [0.408, -0.07, 0.70], [1.0, 0.0, 0.0], 11, 0.018, S::STEEL); });
        k.cube([0.0, -0.16, -1.01], [0.80, 0.27, 0.035], S::PLATE_DARK).band(F::Front, 0.03, 0.10, S::HAZARD);
        // a rail at either side, worn bright where hands have held on to it
        k.both(|k| { k.beam([0.415, 0.05, -0.95], [0.405, 0.05, 0.72], 0.035, 0.035, S::STEEL); for z in [-0.92, -0.35, 0.22, 0.70] { k.beam([0.412, -0.03, z], [0.412, 0.05, z], 0.03, 0.03, S::IRON); } });
        k.cube([0.0, 0.055, -1.03], [0.62, 0.11, 0.05], S::RUBBER);
    }));
    k.on(peel, |k| {
        // the end of it that has been in the fire too often
        k.part("peel.end", [0.0, 0.0, 0.62], |k| { k.hull([[-0.392, -0.056, 0.0], [0.392, -0.056, 0.0], [0.386, -0.056, 0.33], [-0.386, -0.056, 0.33], [-0.41, 0.006, 0.0], [0.41, 0.006, 0.0], [0.406, 0.006, 0.45], [-0.406, 0.006, 0.45]], S::SOOTED); });
        // four short ribs that shut over whoever lies there
        for (i, (x, z)) in [(-0.40f32, 0.02f32), (0.40, 0.08), (-0.40, 0.52), (0.40, 0.58)].into_iter().enumerate() {
            k.part(&format!("clasp{i}"), [x, 0.02, z], |k| { k.tube([0.0, 0.0, -0.05], [0.0, 0.0, 0.05], 0.030, 6, S::STEEL); k.gut(&[(v(0.0, 0.0, 0.0), 0.028), (v(x * 0.10, 0.17, 0.0), 0.030), (v(-x * 0.42, 0.262, 0.0), 0.024), (v(-x * 0.84, 0.236, 0.0), 0.010)], 6, bone); });
        }
    });
    // ------------------------------------------------------------------ the last of the belt: rollers, at the left
    for z in [-0.48, 0.48] { k.beam([4.35, PEEL[1] - 0.10, PEEL[2] + z], [1.30, PEEL[1] - 0.10, PEEL[2] + z], 0.07, 0.14, S::PLATE_DARK); }
    for i in 0..9 { k.part(&format!("roll{i}"), [4.20 - 0.345 * i as f32, PEEL[1] - 0.085, PEEL[2]], |k| k.roller([0.0, 0.0, -0.44], [0.0, 0.0, 0.44], 0.075, S::STEEL)); }
    for x in [4.1, 2.7, 1.45] { k.taper([x, 0.0, PEEL[2]], [0.22, 1.0], [x, PEEL[1] - 0.17, PEEL[2]], [0.12, 1.02], S::BLACK_IRON); }
    // ------------------------------------------------------------------ two feelers at the corners of its mouth, and a third limb that carries the lance
    // (where they are while nobody asks anything of them: made first, or they would not find it)
    for (n, at) in [("rest.l", [-1.30, 1.86, -2.78]), ("rest.r", [1.30, 1.86, -2.78]), ("rest.t", [-3.30, 3.95, -1.45])] { k.bone(n, at); }
    k.bare = true;
    let l = k.arm("feel.l", [-1.52, 2.10, -1.74], [-90.0, 0.0, 0.0], Size { upper: 1.38, fore: 1.32, heft: 0.160 }, Look::Bone, Tool::Tongs(0.34));
    let r = k.arm("feel.r", [1.52, 2.10, -1.74], [-90.0, 0.0, 0.0], Size { upper: 1.38, fore: 1.32, heft: 0.160 }, Look::Bone, Tool::Claw(4, 0.30));
    k.at_home(l, [-0.28, 0.92, 0.52], [0.25, 0.30, 0.9]);
    k.at_home(r, [0.28, 0.92, 0.52], [-0.25, 0.30, 0.9]);
    // (what it finds on its board now and then: the end of somebody's finger)
    let (hand, l3) = (k.arms[l].tool, Tool::Tongs(0.34).long());
    k.on(hand, |k| k.part("crumb", [0.0, -l3 - 0.01, 0.0], |k| { k.gut(&[(v(0.0, 0.05, 0.0), 0.019), (v(0.004, 0.0, 0.004), 0.021), (v(0.0, -0.045, -0.004), 0.018), (v(-0.002, -0.085, -0.018), 0.009)], 6, S::SHELL); k.tube([0.0, 0.045, 0.0], [0.0, 0.075, 0.0], 0.008, 5, S::STEEL); }));
    let t = k.arm("lance", [-2.62, 3.55, -0.42], [0.0, 0.0, 78.0], Size { upper: 1.10, fore: 1.05, heft: 0.16 }, Look::Mill, Tool::Torch(0.80));
    k.at_home(t, [-1.10, 0.95, -0.55], [-0.2, 0.0, -1.0]);
    k.bare = false;
    k.cube([-2.55, 3.52, -0.36], [0.34, 0.50, 0.50], S::PLATE_DARK);
    // ------------------------------------------------------------------ what has been hung on it: the plates of all who went in, on a wire by the mouth; a glass; a ladder to the crop
    k.part("zincs", [-1.62, 2.72, -1.98], |k| {
        k.lathe([0.0, 0.0, -0.02], [0.0, 0.0, 1.0], &[[0.05, 0.0], [0.05, 0.03]], 8, S::IRON);
        for i in 0..11 { let a = -50.0 + 10.0 * i as f32; let q = a.to_radians(); k.cube_r([q.sin() * 0.17, -q.cos() * 0.17, -0.02 - 0.009 * i as f32], [0.10, 0.17, 0.006], [0.0, 0.0, a], if i == 4 { S::HAZARD } else { S::STEEL }); }
    });
    k.dial("gauge", [1.62, 2.86, -1.92], [0.15, 0.05, -1.0], 0.17);
    k.beam([1.62, 2.86, -1.90], [1.52, 2.86, -1.2], 0.08, 0.08, S::BRASS);
    k.ladder([3.10, 0.10, 1.75], hy(5.2) - 0.1, 0.42, [1.0, 0.0, 0.3], S::IRON);
    if s.variant == 1 {
        // (a kitchen has given its oven door)
        let q = Vec3::from(round(-58.0, 2.99, 2.1));
        k.turned(q.into(), [0.0, 58.0, 0.0], |k| { k.cube(q.into(), [0.95, 0.80, 0.10], S::ENAMEL).panel(F::Front, 0.07); k.beam([q.x - 0.3, q.y + 0.25, q.z - 0.09], [q.x + 0.3, q.y + 0.25, q.z - 0.09], 0.035, 0.035, S::STEEL); });
    }
    if s.variant == 2 {
        let q = Vec3::from(round(-64.0, 2.99, 2.3));
        k.turned(q.into(), [0.0, 64.0, 0.0], |k| { k.cube(q.into(), [1.30, 0.70, 0.06], S::HAZARD); k.rivets([q.x - 0.55, q.y + 0.28, q.z - 0.03], [q.x + 0.55, q.y + 0.28, q.z - 0.03], [0.0, 0.0, -1.0], 7, 0.025, S::STEEL); });
    }
    // ------------------------------------------------------------------ light: the crop, the floor before the mouth, and the arc
    k.part("fire", [c[0], c[1] - 0.45, c[2]], |k| { k.tube([0.0, -0.12, 0.0], [0.0, -0.08, 0.0], 0.55, 10, S::MOLTEN); k.lamp([0.0, 1.0, 0.0], [1.0, 0.48, 0.14], 9.0); });
    k.part("glow.floor", [0.0, 1.04, -2.16], |k| k.lamp([0.0; 3], [1.0, 0.40, 0.10], 4.4));
    k.part("glow.mouth", [0.0, 2.64, -2.04], |k| k.lamp([0.0; 3], [1.0, 0.50, 0.15], 14.0));
    k.part("glow.arc", [0.0, 1.30, -0.62], |k| k.lamp([0.0; 3], [0.72, 0.84, 1.0], 15.0));
    k.part("glow.green", [0.0, 1.25, -1.0], |k| k.lamp([0.0; 3], [0.34, 1.0, 0.45], 7.0));
    k.block([0.0, 0.0, BACK], [5.6, 3.0, 5.6]);
    k.block([0.0, 0.0, -1.6], [3.1, 2.9, 1.0]);
    k.block([2.85, 0.0, PEEL[2]], [3.2, 1.2, 1.05]);
    k.block([3.72, 0.0, 0.35], [1.3, 2.4, 1.7]);
    k.socket("in", [4.35, PEEL[1], PEEL[2]], [-1.0, 0.0, 0.0]);
    k.socket("in.1", [c[0], c[1], c[2]], [0.0, -1.0, 0.0]);
    k.socket("in.2", [3.70, PEEL[1] + 0.55, PEEL[2]], [0.0, -1.0, 0.0]);
    k.socket("out.1", [0.0, 0.02, -5.0], [0.0, 0.0, -1.0]);
}
/// A length of the runner, from one place to another: a gutter of brick in an iron trough, on legs like those of a stag beetle (so many metres along it); and in it, piece by piece, what runs there.
fn trough(k: &mut Bench, a: Vec3, b: Vec3, first: usize, n: usize, legs: &[f32], bone: Stuff) {
    let d = b - a;
    let l = d.with_y(0.0).length();
    let fall = |u: f32| d.y * u / l;
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    k.within(Affine3A::from_rotation_translation(Quat::from_rotation_y((-d.x).atan2(-d.z)), a), |k| {
        let y = d.y;
        k.hull([[-0.24, y - 0.36, -l], [0.24, y - 0.36, -l], [0.24, -0.36, 0.0], [-0.24, -0.36, 0.0], [-0.30, y - 0.20, -l], [0.30, y - 0.20, -l], [0.30, -0.20, 0.0], [-0.30, -0.20, 0.0]], S::PLATE_DARK);
        for (p, q) in [(-0.33f32, -0.19f32), (0.19, 0.33)] { k.hull([[p, y - 0.22, -l], [q, y - 0.22, -l], [q, -0.22, 0.0], [p, -0.22, 0.0], [p, y + 0.05, -l], [q, y + 0.05, -l], [q, 0.05, 0.0], [p, 0.05, 0.0]], S::FIREBRICK.soot(-0.4)); }
        k.quad([v(0.20, -0.17, 0.0), v(0.20, y - 0.17, -l), v(-0.20, y - 0.17, -l), v(-0.20, -0.17, 0.0)], Some(Vec3::Y), S::SOOTED);
        for u in legs {
            let (y, z, floor) = (fall(*u) - 0.30, -u, -a.y);
            for x in [-1.0f32, 1.0] { k.gut(&[(v(x * 0.22, y, z), 0.070), (v(x * 0.62, y - 0.28, z + 0.05), 0.075), (v(x * 0.74, (y + floor) * 0.5, z), 0.055), (v(x * 0.56, floor + 0.02, z - 0.06), 0.030)], 6, bone); k.cube([x * 0.56, floor + 0.02, z - 0.06], [0.26, 0.04, 0.26], S::BLACK_IRON); }
        }
        for i in 0..n {
            let (p, q) = (l * i as f32 / n as f32, l * (i + 1) as f32 / n as f32);
            k.part(&format!("gutter{}", first + i), [0.0, fall(p) - 0.09, -p], |k| { let (dy, dz) = (fall(q) - fall(p), p - q); k.quad([v(0.185, 0.0, 0.02), v(0.185, dy, dz - 0.02), v(-0.185, dy, dz - 0.02), v(-0.185, 0.0, 0.02)], Some(Vec3::Y), S::MOLTEN); });
        }
    });
}
/// Its parts, by number.
struct Parts {
    door: Id, drums: [Id; 2], lids: [Id; 2], stoker: Id, bath: Id, crust: [Id; 4],
    lungs: [Id; 2], pipes: [[Id; PIPE]; 2], ribs: [Id; RINGS], neck: [Id; RINGS], gul: [Id; GUL], beak: [Id; NECK],
    bell: Id, rocker: Id, load: [Id; LOADS], rods: [Id; 3], plug: Id, drip: Id, car: Id, table: Id, slide: Id, peel: Id, hot: Id, clasp: [Id; 4], roll: [Id; 9], zincs: Id, gauge: Id,
    rest: [Id; 3], tap: Stream, fall: Stream, gutter: [Id; GUTTER], tongue: Id, crumb: Id, runs: usize,
    /// lamps: the fire, the eye, the floor before the mouth, the crop, the beak, the arc, copper
    fire: usize, eye: usize, floor: usize, crop: usize, beak_lamp: usize, arc: usize, green: usize,
    /// what falls out of the mouth into the hall
    mouth: usize,
}
impl Parts {
    fn of(rig: &Rig) -> Parts {
        let b = |n: &str| rig.bone(n);
        let l = |n: &str| lamp_on(rig, n);
        fn row<const N: usize>(rig: &Rig, n: &str) -> [Id; N] { std::array::from_fn(|i| rig.bone(&format!("{n}{i}"))) }
        Parts {
            door: b("door"), drums: [b("drum.l"), b("drum.r")], lids: [b("lid.up"), b("lid.low")], stoker: b("stoker"), bath: b("bath"), crust: row(rig, "crust"),
            lungs: [b("lung.l"), b("lung.r")], pipes: [row(rig, "pipe.l"), row(rig, "pipe.r")], ribs: row(rig, "rib"), neck: row(rig, "neck"), gul: row(rig, "gul"), beak: row(rig, "beak"),
            bell: b("bell"), rocker: b("rocker"), load: row(rig, "load"), rods: row(rig, "rod"), plug: b("plug"), drip: b("drip"), car: b("car"), table: b("table"), slide: b("slide"), peel: b("peel"), hot: b("peel.end"),
            clasp: row(rig, "clasp"), roll: row(rig, "roll"), zincs: b("zincs"), gauge: b("gauge"), rest: [b("rest.l"), b("rest.r"), b("rest.t")], tap: Stream::of(rig, "tap", 4), fall: Stream::of(rig, "fall", 8), gutter: row(rig, "gutter"), tongue: b("tongue"), crumb: b("crumb"), runs: l("runglow"),
            fire: l("bath"), eye: l("glow.eye"), floor: l("glow.floor"), crop: l("fire"), beak_lamp: l("tapglow"), arc: l("glow.arc"), green: l("glow.green"), mouth: l("glow.mouth"),
        }
    }
}
/// How far its two lids are open while it dozes, in degrees; and the teeth, between two breaths.
const DOZE: [f32; 2] = [21.0, -10.0];
const AJAR: f32 = 1.6;
/// How far a clasp stands open, and how far the teeth go up.
const CLASP: f32 = 112.0;
const WIDE: f32 = 87.0;
/// How bright the fire is behind shut teeth.
const LOW: f32 = 0.36;

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let q = Parts::of(rig);
    let (s, c) = (n.seed as u64, n.clock);
    throat::alive(rig, p, n, 0);
    // (what it wants for itself steps back as a job begins)
    let own = 1.0 - n.t.map_or(0.0, |t| ease(t / 1.2));
    let near = since(n.clocks.near, 1.3, 2.8) * own;
    // ---- it breathes: five seconds in, five out; the belly gives what the lungs take, and the fire goes with it
    let w = n.run * TAU / 10.0;
    let b = w.sin();
    for (i, l) in q.lungs.into_iter().enumerate() {
        let b = (w - 0.30 * i as f32).sin();
        p.grow[l as usize] *= Vec3::new(1.0 + 0.13 * b, 1.0 + 0.05 * b, 1.0 + 0.12 * b);
        for (j, r) in q.pipes[i].into_iter().enumerate() { let g = 1.0 + 0.15 * (w - 0.30 * i as f32 - 1.0 - 0.38 * j as f32).sin().max(0.0).powi(2); p.grow[r as usize] *= Vec3::splat(g); }
    }
    for (i, r) in q.ribs.into_iter().enumerate() {
        let a = (w + PI - 0.22 * i as f32).sin();
        p.turn(r, Vec3::X, 1.5 * a);
        p.grow[r as usize] *= Vec3::new(1.0 + 0.016 * a, 1.0, 1.0 + 0.012 * a);
    }
    // ---- something goes up its throat, ring by ring, every time it breathes out; and now and then down its gullet, though nothing has been thrown in
    for (i, r) in q.neck.into_iter().enumerate() { let h = hump((n.run / 10.0 + 0.30).rem_euclid(1.0) * 14.0 - i as f32 * 0.9, 1.2, 1.3); p.grow[r as usize] *= Vec3::new(1.0 + 0.10 * h, 1.0 + 0.5 * h, 1.0 + 0.10 * h); p.slide(r, Vec3::Y * 0.10 * h); }
    let x = (n.run + s as f32 % 9.0).rem_euclid(19.0);
    for (i, r) in q.gul.into_iter().enumerate() { let h = hump(x * 1.5 - i as f32 * 0.8, 1.2, 1.3); p.grow[r as usize] *= Vec3::splat(1.0 + 0.12 * h); }
    // ---- the bell lifts by itself a little after that, and lets out what there is
    let lift = hump(x, 4.6, 0.8);
    p.slide(q.bell, Vec3::Y * (0.10 * lift + 0.010 * stir(c * 0.8, s ^ 3)));
    p.turn(q.rocker, Vec3::X, 4.6 * lift + 0.45 * stir(c * 0.8, s ^ 3));
    for l in q.load { p.grow[l as usize] = Vec3::splat(GONE); }
    q.tap.dry(p);
    q.fall.dry(p);
    for b in q.gutter.into_iter().chain([q.crumb]) { p.grow[b as usize] = Vec3::splat(GONE); }
    p.turn(q.tongue, Vec3::X, DRAWN + 1.2 * stir(c * 0.5, s ^ 15));
    p.lamp[q.runs] = 0.0;
    for i in 0..2 { let b = rig.bone(["hook0", "hook1"][i]); let k = s ^ (30 + i as u64); p.slide(b, Vec3::new(0.10 * stir(c * 0.33, k), 0.0, 0.08 * stir(c * 0.29, k ^ 7))); p.turn(b, Vec3::Y, 30.0 * stir(c * 0.17, k ^ 9)); }
    // ---- its fingers are fed down as they burn away, each by itself
    for (i, r) in q.rods.into_iter().enumerate() { p.slide(r, Vec3::Y * 0.09 * stir(n.run * 0.21, s ^ (40 + i as u64))); }
    // ---- a skin that drifts about on the lake
    for (i, r) in q.crust.into_iter().enumerate() {
        let k = i as u64 + 50;
        p.slide(r, Vec3::new(0.16 * stir(c * 0.11, s ^ k), 0.008 * stir(c * 0.9, s ^ (k + 9)), 0.14 * stir(c * 0.10, s ^ (k + 18))));
        p.turn(r, Vec3::Y, 40.0 * stir(c * 0.05, s ^ (k + 27)));
        p.heat(r, 0.35 + 0.3 * stir(c * 0.4, s ^ (k + 36)));
    }
    p.slide(q.bath, Vec3::Y * 0.012 * b);
    // ---- a drop at the beak: it takes nine seconds over it, and falls
    let d = (c + s as f32 % 5.0).rem_euclid(9.0);
    let fall = (d - 7.2).max(0.0);
    p.grow[q.drip as usize] = Vec3::splat(if fall < 0.59 { (d / 7.0).clamp(0.05, 1.0) } else { GONE });
    p.slide(q.drip, Vec3::NEG_Y * (4.905 * fall * fall).min(1.74));
    p.heat(q.plug, 0.45 + 0.2 * b);
    // ---- light
    let flick = 0.05 * stir(c * 6.0, s ^ 5) + 0.03 * stir(c * 13.0, s ^ 6);
    let ajar = { let w = n.clocks.near; if n.t.is_none() && w > 0.0 { hump(w, 1.5, 0.9) + 0.35 * hump(w, 3.4, 0.6) } else { 0.0 } };
    p.lamp[q.fire] = LOW + 0.10 * b + flick + 0.35 * ajar;
    p.lamp[q.mouth] = 0.06 + 0.03 * b + 0.25 * ajar;
    p.lamp[q.floor] = 0.45 + 0.16 * b + flick + 0.7 * ajar;
    p.lamp[q.eye] = 0.62 + 0.06 * stir(c * 3.0, s ^ 7) + 0.45 * near;
    p.lamp[q.crop] = 0.12 + 0.5 * lift;
    p.lamp[q.beak_lamp] = 0.10;
    (p.lamp[q.arc], p.lamp[q.green]) = (0.0, 0.0);
    // ---- the teeth move a little with every breath; for whoever comes near they part by a hand's breadth, and shut again, like a lid of another kind
    p.turn(q.door, Vec3::X, AJAR + 1.2 * b + 17.0 * ajar);
    for r in q.drums { p.turn(r, Vec3::X, -2.6 * (AJAR + 1.2 * b + 17.0 * ajar)); }
    // ---- and the other: he dozes, and blinks as one does whose eyes are dry. For you he opens it, and comes to the glass
    let awake = if n.heads[0].there && !n.heads[0].on { 0.0 } else { 1.0 };
    let blink = hump((c + s as f32 % 4.0).rem_euclid(6.7), 0.35, 0.30).max(hump((c + 1.0).rem_euclid(23.0), 1.6, 1.4) * (1.0 - near));
    let doze = DOZE[0] + 9.0 * stir(c * 0.13, s ^ 8);
    let up = (doze + (66.0 - doze) * near) * (1.0 - blink) * awake;
    p.turn(q.lids[0], Vec3::X, up);
    p.turn(q.lids[1], Vec3::X, (DOZE[1] - 32.0 * near) * (1.0 - 0.7 * blink) * awake);
    p.slide(q.stoker, Vec3::NEG_Z * 0.24 * near);
    if let Some(e) = n.eyes { let d = e - Vec3::from(EYE); p.turn(q.stoker, Vec3::Y, (-d.x).atan2(-d.z).to_degrees().clamp(-40.0, 40.0) * near); }
    // ---- the peel lies across before the mouth, open
    for (i, b) in q.clasp.into_iter().enumerate() { p.turn(b, Vec3::Z, (CLASP + 6.0 * stir(c * 0.3, s ^ (60 + i as u64))) * if i % 2 == 0 { 1.0 } else { -1.0 }); }
    p.turn(q.table, Vec3::Y, 90.0 * own);
    // ---- the plates of all who went in; a needle that is never where it was
    p.turn(q.zincs, Vec3::Z, 5.0 * stir(c * 0.35, s ^ 9) + 1.5 * stir(c * 2.0, s ^ 10));
    p.turn(q.gauge, Vec3::Z, 60.0 - 40.0 * b + 6.0 * stir(c * 4.0, s ^ 11));
    // ---- two feelers go along the lips, try the rail, clean each other; and reach out for whoever stands there
    for (i, (arm, rest, x)) in [("feel.l", q.rest[0], -1.0f32), ("feel.r", q.rest[1], 1.0)].into_iter().enumerate() {
        let k = s ^ (70 + 9 * i as u64);
        let grooms = ease(stir(c * 0.09 + i as f32 * 3.0, k) * 2.2) * (1.0 - near);
        let a = c * 0.5 + i as f32 * 2.0;
        let mut o = Vec3::new(0.16 * stir(c * 0.31, k ^ 1), 0.16 * stir(c * 0.37, k ^ 2), 0.18 * stir(c * 0.29, k ^ 3));
        // (along the lip, up and down again)
        o = o.lerp(Vec3::new(-x * 0.36, 0.05 + 0.62 * a.sin(), 0.52), grooms);
        if let Some(e) = n.eyes { let d = e - Vec3::from(rig.bones[rest as usize].rest.translation); o = o * (1.0 - 0.6 * near) + d.normalize_or(Vec3::NEG_Z) * 0.62 * near + Vec3::new(0.0, 0.05 * stir(c * 2.1, k ^ 4), 0.0) * near; }
        p.slide(rest, o);
        let open = 0.35 + 0.35 * stir(c * 0.8, k ^ 5) + 0.5 * near;
        idles(rig, p, arm, rest, Vec3::new(-x * 0.35, -0.55 + 0.35 * near, 0.75 - 1.7 * near).normalize(), open.clamp(0.0, 1.0));
    }
    p.slide(q.rest[2], Vec3::new(0.05 * stir(c * 0.21, s ^ 81), 0.10 * stir(c * 0.26, s ^ 82), 0.10 * stir(c * 0.23, s ^ 83)));
    idles(rig, p, "lance", q.rest[2], Vec3::new(-0.3, -0.8, -0.4).normalize(), 0.4);
    // ---- and it has things to see to, one after another; until somebody comes
    idle::acts(rig, sp, p, n, "furnace", 15.0, &|s, i| passes_time(s, rig, &q, i));
    if n.t.is_none() { idle::notices(rig, sp, p, n, "furnace", &|s| beckons(s, rig, &q)); }
}
impl Parts {
    /// Its three arms begin where the habit has them, and go home to that.
    fn hangs(&self, s: &mut Score, rig: &Rig) {
        for (a, r, w) in [("feel.l", 0, Vec3::new(0.35, -0.55, 0.75)), ("feel.r", 1, Vec3::new(-0.35, -0.55, 0.75)), ("lance", 2, Vec3::new(-0.3, -0.8, -0.4))] { s.rests(rig.arm(a), Spot::On(self.rest[r], Vec3::ZERO), Way::With(self.rest[r], w.normalize())); }
    }
}
/// Nobody is on the peel, and it is hungry: what it does then.
fn passes_time(s: &mut Score, rig: &Rig, q: &Parts, i: u64) {
    q.hangs(s, rig);
    let m = Hands::new(0.45, 0.5, 1.15);
    let t = s.dice.range(0.6, 2.4);
    let (mut l, mut r) = (s.hand_at(rig.arm("feel.l"), t), s.hand_at(rig.arm("feel.r"), t));
    match (i + s.dice.below(2) as u64) % 6 {
        0 => {
            // something has been left on the board: it is picked up, held to the eye, and eaten
            let at = Spot::On(q.peel, Vec3::new(s.dice.range(-0.15, 0.15), 0.035, -0.55));
            s.mine(q.crumb);
            s.set(q.crumb, Dof::Size, -1.0);
            s.point(&l, Way::DOWN, 0.6);
            s.comes_near(&mut l, &m, at, Vec3::Y, 0.22);
            s.grips(&mut l, &m, at);
            s.go(q.crumb, Dof::Size, l.t - 0.04, 0.03, 0.0, Ease::Line);
            s.wait(&mut l, 0.4);
            s.point(&l, Way::dir([0.35, 0.65, 0.65]), 0.8);
            s.to(&mut l, Spot::at([-0.30, 3.42, -2.62]), 1.4, Ease::Soft);
            let seen = l.t;
            s.go(q.lids[0], Dof::RX, seen - 0.6, 0.5, 34.0, Ease::Soft);
            s.go(q.stoker, Dof::Z, seen - 0.5, 0.7, -0.14, Ease::Soft);
            for u in 0..2 { s.roll(&l, if u == 0 { 70.0 } else { -40.0 }, 0.6, Ease::Soft); s.wait(&mut l, 0.7); }
            s.go(q.lids[0], Dof::RX, l.t + 0.2, 0.7, 0.0, Ease::Oil);
            s.go(q.stoker, Dof::Z, l.t + 0.2, 0.7, 0.0, Ease::Soft);
            // (between two teeth, and pushed after with one finger)
            let gap = Spot::at([-0.10, 1.72, -2.24]);
            s.point(&l, Way::dir([0.12, -0.25, 1.0]), 0.6);
            s.to(&mut l, gap.off([0.0, 0.0, -0.25]), 1.0, Ease::Soft);
            s.go(q.door, Dof::RX, l.t - 0.2, 0.3, 4.0, Ease::Out);
            s.to(&mut l, gap.off([0.0, 0.0, 0.10]), 0.35, Ease::In);
            s.open(&l, 1.0, 0.12, Ease::Snap);
            s.go(q.crumb, Dof::Size, l.t + 0.05, 0.02, -1.0, Ease::Line);
            s.sound(l.t + 0.1, "arm.mill.in", gap, 0.25, 1.6);
            s.to(&mut l, gap.off([0.0, 0.05, -0.30]), 0.3, Ease::Out);
            s.go(q.door, Dof::RX, l.t, 0.25, 0.0, Ease::Hit);
            s.sound(l.t + 0.25, "arm.mill.tooth", Spot::On(q.door, Vec3::NEG_Y), 0.35, 0.8);
            for (k, b) in q.ribs.into_iter().enumerate() { let t0 = l.t + 0.5 + 0.07 * k as f32; s.go(b, Dof::RX, t0, 0.3, 1.6, Ease::Out); s.go(b, Dof::RX, t0 + 0.3, 0.7, 0.0, Ease::Soft); }
            s.home(&mut l, 1.1);
        }
        1 => {
            // it goes along its teeth with one claw, as one goes along a fence with a stick; and stops at the one that is loose
            s.point(&r, Way::dir([-0.1, -0.15, 1.0]), 0.6);
            s.open(&r, 0.2, 0.4, Ease::Soft);
            let y = s.dice.range(1.55, 2.05);
            s.to(&mut r, Spot::at([0.80, y, -2.42]), 0.9, Ease::Soft);
            let from = r.t;
            let one = s.dice.range(0.11, 0.17);
            for i in 0..9 { let x = 0.80 - 0.20 * i as f32; s.to(&mut r, Spot::at([x, y - 0.012 * i as f32, -2.20]), one * 0.6, Ease::Hit); s.sound(r.t, "arm.mill.tooth", Spot::at([x, y, -2.1]), 0.22, 0.85 + 0.09 * i as f32); s.to(&mut r, Spot::at([x - 0.10, y, -2.27]), one * 0.4, Ease::Out); }
            let _ = from;
            let bad = Spot::at([0.40, 1.60, -2.22]);
            s.wait(&mut r, 0.5);
            s.to(&mut r, bad.off([0.0, 0.05, -0.22]), 0.8, Ease::Stalk);
            s.open(&r, 0.7, 0.3, Ease::Soft);
            s.grips(&mut r, &m, bad);
            for _ in 0..2 { s.shake(&r, 0.7, 0.012, 13.0); s.go(q.door, Dof::RX, r.t, 0.2, 2.6, Ease::Out); s.go(q.door, Dof::RX, r.t + 0.5, 0.25, 0.0, Ease::Hit); s.sound(r.t + 0.1, "arm.mill.strain", bad, 0.35, 1.1); s.wait(&mut r, 1.0); }
            s.open(&r, 1.0, 0.15, Ease::Snap);
            s.home(&mut r, 1.2);
        }
        2 => {
            // something is in its eye
            let rim = Spot::at([-0.22, 3.98, -2.30]);
            for (b, v) in [(q.lids[0], -17.0f32), (q.lids[1], 8.0)] { s.go(b, Dof::RX, l.t + 0.2, 0.2, v, Ease::Hit); }
            s.point(&l, Way::dir([0.25, 0.35, 0.85]), 0.7);
            s.comes_near(&mut l, &m, rim, Vec3::NEG_Z, 0.20);
            s.wipes_up(&mut l, &m, rim, Vec3::NEG_Z);
            for (b, v) in [(q.lids[0], 26.0f32), (q.lids[1], -14.0)] { s.go(b, Dof::RX, l.t, 0.4, v, Ease::Soft); s.go(b, Dof::RX, l.t + 1.5, 1.6, 0.0, Ease::Oil); }
            s.home(&mut l, 1.2);
        }
        3 => {
            // a yawn. One can see right down into it
            s.go(q.lids[0], Dof::RX, t, 1.6, -17.0, Ease::Oil);
            for b in q.lungs { s.go(b, Dof::Size, t, 1.8, 0.10, Ease::Soft); s.go(b, Dof::Size, t + 2.7, 1.2, 0.0, Ease::Soft); }
            s.sound(t + 0.2, "arm.mill.draw", Spot::at([0.0, 1.8, -1.8]), 0.7, 0.55);
            let wide = s.dice.range(24.0, 38.0);
            s.go(q.door, Dof::RX, t + 0.3, 1.5, wide, Ease::Soft);
            for d in q.drums { s.go(d, Dof::RX, t + 0.3, 1.5, -2.6 * wide, Ease::Soft); s.go(d, Dof::RX, t + 2.9, 0.7, 0.0, Ease::In); }
            for (l, v) in [(q.fire, 1.9f32), (q.floor, 1.8), (q.mouth, 5.0)] { s.lamp(l, 0.0, 0.001, 1.0); s.lamp(l, t + 0.4, 1.4, v); s.lamp(l, t + 2.9, 0.7, 1.0); }
            s.go(q.door, Dof::RX, t + 2.9, 0.7, 0.0, Ease::In);
            s.sound(t + 2.7, "arm.mill.breath", Spot::at([0.0, 1.8, -1.8]), 0.8, 0.6);
            s.sound(t + 3.6, "arm.mill.tooth", Spot::On(q.door, Vec3::NEG_Y), 0.7, 0.55);
            for (b, v) in [(q.lids[0], 20.0f32), (q.lids[1], -10.0)] { s.go(b, Dof::RX, t + 3.8, 0.35, v, Ease::Snap); s.go(b, Dof::RX, t + 5.4, 2.0, 0.0, Ease::Oil); }
            // (a feeler before its mouth: it was well brought up)
            l.t = l.t.max(t + 0.7);
            s.point(&l, Way::dir([0.2, 0.0, 1.0]), 0.7);
            s.open(&l, 0.9, 0.5, Ease::Soft);
            s.to(&mut l, Spot::at([-0.30, 1.75, -2.75]), 1.0, Ease::Soft);
            s.wait(&mut l, 1.3);
            s.home(&mut l, 1.2);
        }
        4 => {
            // when does the next one come? Four fingers on the board, one after the other
            let at = |x: f32| Spot::On(q.peel, Vec3::new(0.18 + 0.05 * x, 0.05, 0.20 + 0.07 * x));
            s.point(&r, Way::dir([-0.2, -1.0, 0.1]), 0.6);
            s.open(&r, 0.5, 0.4, Ease::Soft);
            s.to(&mut r, at(0.0).off([0.0, 0.16, 0.0]), 1.1, Ease::Soft);
            for u in 0..s.dice.int(2, 4) {
                for k in 0..4 { s.to(&mut r, at(k as f32), 0.09, Ease::Hit); s.sound(r.t, "arm.mill.finger", at(k as f32), 0.45, 0.8 + 0.06 * k as f32); s.to(&mut r, at(k as f32 + 0.6).off([0.0, 0.035, 0.0]), 0.06, Ease::Out); }
                s.to(&mut r, at(0.0).off([0.0, 0.10, 0.0]), 0.3, Ease::Soft);
                let w = s.dice.range(0.2, 0.7) + 0.2 * u as f32;
                s.wait(&mut r, w);
            }
            // (and one looks up the belt)
            s.go(q.stoker, Dof::RY, t + 1.0, 0.8, -28.0, Ease::Soft);
            s.go(q.lids[0], Dof::RX, t + 1.0, 0.6, 18.0, Ease::Soft);
            s.go(q.stoker, Dof::RY, r.t, 1.4, 0.0, Ease::Soft);
            s.go(q.lids[0], Dof::RX, r.t, 1.4, 0.0, Ease::Oil);
            s.home(&mut r, 1.1);
        }
        _ => {
            // the glass is knocked at; the needle starts, and lies down again
            let at = Spot::at([1.60, 2.84, -2.10]);
            s.point(&r, Way::dir([0.1, 0.15, 1.0]), 0.6);
            s.open(&r, 0.1, 0.4, Ease::Soft);
            s.to(&mut r, at.off([0.0, 0.0, -0.20]), 1.1, Ease::Soft);
            for k in 0..s.dice.int(2, 3) {
                s.to(&mut r, at, 0.10, Ease::Hit);
                s.sound(r.t, "arm.mill.tap", at, 0.4, 1.5);
                let d = -(18.0 + 14.0 * k as f32);
                s.go(q.gauge, Dof::RZ, r.t, 0.08, d, Ease::Out);
                s.go(q.gauge, Dof::RZ, r.t + 0.1, 1.0, 0.0, Ease::Snap);
                s.to(&mut r, at.off([0.0, 0.0, -0.10]), 0.22, Ease::Out);
            }
            s.home(&mut r, 1.1);
        }
    }
}
/// Somebody stands there, and does not lie on anything. Both hands leave what they are at, and come out as far as they go; and one of them says: nearer.
fn beckons(s: &mut Score, rig: &Rig, q: &Parts) {
    q.hangs(s, rig);
    let (mut l, mut r) = (s.hand_at(rig.arm("feel.l"), 0.2), s.hand_at(rig.arm("feel.r"), 0.5));
    let on = |i: usize, d: P3| Spot::On(q.rest[i], d.into());
    for _ in 0..3 {
        for _ in 0..3 { s.to(&mut l, on(0, [0.02, 0.10, 0.10]), 0.45, Ease::Soft); s.open(&l, 0.15, 0.3, Ease::Snap); s.to(&mut l, on(0, [0.0, -0.03, -0.05]), 0.5, Ease::Soft); s.open(&l, 0.9, 0.4, Ease::Soft); }
        s.wait(&mut l, 2.4);
        s.to(&mut r, on(1, [0.0, 0.06, -0.04]), 1.6, Ease::Stalk);
        s.wait(&mut r, 1.8);
        s.to(&mut r, on(1, [0.0, -0.05, 0.03]), 1.2, Ease::Soft);
        s.wait(&mut r, 1.0);
    }
}

// ------------------------------------------------------------------------------------------------ what it does

impl Parts {
    /// All that moves both by itself and in a score belongs to the score now, and stands as it stood.
    fn begins(&self, s: &mut Score, rig: &Rig) {
        for b in [self.door, self.drums[0], self.drums[1], self.lids[0], self.lids[1], self.stoker, self.bell, self.rocker, self.table].into_iter().chain(self.clasp) { s.mine(b); }
        for l in [self.fire, self.eye, self.floor, self.crop, self.beak_lamp, self.arc, self.green, self.mouth, self.runs] { s.mine_lamp(l); }
        for b in self.gutter { s.mine(b); s.set(b, Dof::Size, -1.0); }
        s.mine(self.tongue);
        s.set(self.tongue, Dof::RX, DRAWN);
        s.set(self.door, Dof::RX, AJAR);
        s.set(self.table, Dof::RY, 90.0);
        s.set(self.lids[0], Dof::RX, DOZE[0]);
        s.set(self.lids[1], Dof::RX, DOZE[1]);
        for (i, b) in self.clasp.into_iter().enumerate() { s.set(b, Dof::RZ, CLASP * if i % 2 == 0 { 1.0 } else { -1.0 }); }
        for (l, v) in [(self.fire, LOW), (self.eye, 0.62), (self.floor, 0.45), (self.crop, 0.12), (self.beak_lamp, 0.10), (self.arc, 0.0), (self.green, 0.0), (self.mouth, 0.06), (self.runs, 0.0)] { s.lamp(l, 0.0, 0.001, v); }
        self.hangs(s, rig);
    }
    /// The eye goes open so far (0 asleep, .3 as it dozes, 1 wide), and he comes forward to the glass by as much.
    fn looks(&self, s: &mut Score, t: f32, secs: f32, much: f32, e: Ease) -> f32 {
        s.go(self.lids[1], Dof::RX, t + secs * 0.15, secs, -38.0 * much, e);
        s.lamp(self.eye, t, secs, 0.55 + 0.5 * much);
        s.go(self.stoker, Dof::Z, t, secs * 1.3, -0.26 * (much - 0.25).max(0.0), Ease::Soft);
        s.sound(t, "arm.mill.lid", Spot::at(EYE), 0.25 + 0.3 * much, 1.2 - 0.3 * much);
        s.go(self.lids[0], Dof::RX, t, secs, 66.0 * much, e)
    }
    /// The teeth go up to so many degrees, or come down; the drums turn, and the hall is as light as they are open. Says when they are there.
    fn jaw(&self, s: &mut Score, t: f32, secs: f32, deg: f32, e: Ease) -> f32 {
        let was = s.now(self.door, Dof::RX, t);
        let hinge = Spot::On(self.door, Vec3::ZERO);
        for d in self.drums { s.go(d, Dof::RX, t, secs, -2.6 * deg, e); }
        let k = deg / WIDE;
        s.lamp(self.fire, t, secs, LOW + 0.84 * k);
        s.lamp(self.floor, t, secs, 0.45 + 0.95 * k);
        s.lamp(self.mouth, t, secs, 0.06 + 1.05 * k * k);
        s.hum_to(t, secs, "arm.on.mill.chain", hinge, [0.6, 0.6], if deg > was { [0.8, 1.05] } else { [1.1, 0.8] });
        let t1 = s.go(self.door, Dof::RX, t, secs, deg, e);
        if deg < 6.0 {
            s.sound(t1, "arm.mill.door_steel", hinge, 0.9, 1.0);
            s.cue(t1, What::Jolt(0.35));
            s.fx(t1, 0.5, Fx::Embers, Spot::at([0.0, 1.0, -2.2]), [0.0, 0.4, -1.0], 2.2);
        } else if deg > was + 20.0 {
            s.sound(t, "arm.mill.door", hinge, 0.9, 1.0);
            s.sound(t + secs * 0.3, "arm.mill.roar", Spot::at([0.0, 1.6, -1.6]), 0.8, 0.9);
            s.hum_to(t + secs * 0.3, 2.5, "arm.on.mill.roar", Spot::at([0.0, 1.6, -1.6]), [0.3, 0.8], [0.7, 0.85]);
            s.fx(t + secs * 0.35, 1.6, Fx::Embers, Spot::at([0.0, 2.2, -2.2]), [0.0, 0.7, -1.0], 2.6);
            s.fx(t + secs * 0.4, 1.1, Fx::Fire, Spot::at([0.4, 2.35, -2.0]), [0.0, 0.8, -0.7], 0.9);
            s.fx(t + secs * 0.5, 1.0, Fx::Fire, Spot::at([-0.5, 2.4, -2.0]), [0.0, 0.8, -0.7], 0.7);
        }
        t1
    }
    /// The board runs in towards the fire: the carriage first, then its two pieces. 0 stands before the mouth, 1 is all the way in.
    fn runs(&self, s: &mut Score, t: f32, secs: f32, to: f32, e: Ease) -> f32 {
        for (b, far) in [(self.car, 0.72), (self.slide, 0.84), (self.peel, 0.84)] { s.go(b, Dof::Z, t, secs, far * to, e); }
        s.hum(t, secs, "arm.on.mill.ram", Spot::On(self.peel, Vec3::ZERO), 0.55, 0.9 + 0.2 * to);
        t + secs
    }
    /// Three rods go down on to the lake, one after another, and the arc strikes. White light through the teeth, unsteadily, for so long; then they come up again.
    fn arc(&self, s: &mut Score, t: f32, long: f32, hard: f32) -> f32 {
        let mut order = [0usize, 1, 2];
        s.dice.shuffle(&mut order);
        let mut strikes = t;
        for (i, r) in order.into_iter().enumerate() {
            let t0 = t + i as f32 * s.dice.range(0.25, 0.7);
            let e = *s.dice.pick(&[Ease::Oil, Ease::Stalk, Ease::Notch(3)]);
            let down = s.go(self.rods[r], Dof::Y, t0, 1.5, -1.52, e);
            let tip = Spot::On(self.rods[r], Vec3::new(0.0, -0.2, 0.0));
            // (it touches, starts back, and stands a hand's breadth off for as long as it burns)
            s.go(self.rods[r], Dof::Y, down, 0.12, -1.42, Ease::Out);
            s.sound(down, "arm.mill.arc_start", tip, 0.8, 0.9 + 0.12 * i as f32);
            s.fx(down, long * 0.9, Fx::Arc, tip, [0.0, 0.4, -1.0], 0.9 * hard);
            s.fx(down, 0.5, Fx::Slag, tip, [0.0, 0.6, -1.0], 1.4 * hard);
            let mut q = down + 0.4;
            while q < t + long { let v = -1.45 + s.dice.range(-0.05, 0.10); s.go(self.rods[r], Dof::Y, q, 0.3, v, Ease::Soft); q += s.dice.range(0.5, 1.2); }
            strikes = strikes.max(down);
            s.go(self.rods[r], Dof::Y, t + long + 0.2 * i as f32, 1.3, 0.0, Ease::Oil);
        }
        // the light of it: hard on, and never twice the same
        let mut q = strikes - 0.7;
        while q < t + long {
            let v = if s.dice.chance(0.16) { 0.05 } else { s.dice.range(0.35, 1.0) } * hard;
            let one = s.dice.range(0.05, 0.16);
            s.lamp(self.arc, q, 0.02, v);
            q += one;
        }
        s.lamp(self.arc, t + long, 0.10, 0.0);
        s.cue(strikes, What::Jolt(0.25));
        t + long
    }
    /// The lungs work, faster than it breathes by itself: so many strokes on the beat.
    fn pants(&self, s: &mut Score, t: f32, strokes: usize, deep: f32) {
        for i in 0..strokes {
            let t0 = t + i as f32 * BEAT;
            for (k, l) in self.lungs.into_iter().enumerate() { let t0 = t0 + 0.12 * k as f32; s.go(l, Dof::Size, t0, BEAT * 0.34, -deep, Ease::Out); s.go(l, Dof::Size, t0 + BEAT * 0.34, BEAT * 0.6, 0.0, Ease::Soft); }
            for p in self.pipes { for (j, r) in p.into_iter().enumerate() { let t1 = t0 + 0.05 + 0.05 * j as f32; s.go(r, Dof::Size, t1, 0.14, deep * 1.3, Ease::Out); s.go(r, Dof::Size, t1 + 0.14, 0.22, 0.0, Ease::Soft); } }
            s.sound(t0, "arm.mill.breath", Spot::On(self.lungs[0], Vec3::Y), 0.4, 1.0);
        }
    }
    /// Something goes round in it: the ribs heave one after another, the glow rises, and a flame gets out at the top.
    fn digests(&self, s: &mut Score, t: f32, secs: f32, much: f32) {
        let n = (secs / BEAT) as usize;
        for i in 0..n {
            let t0 = t + i as f32 * BEAT;
            for (k, r) in self.ribs.into_iter().enumerate() { let v = 2.4 * much * s.dice.range(0.5, 1.2); s.go(r, Dof::RX, t0 + 0.05 * k as f32, 0.30, v, Ease::Out); s.go(r, Dof::RX, t0 + 0.05 * k as f32 + 0.30, 0.55, 0.0, Ease::Soft); }
        }
        s.hum_to(t, secs, "arm.on.mill.roar", Spot::at([0.0, 2.0, 0.5]), [0.4, 0.8 * much.min(1.1)], [0.6, 0.75]);
        s.fx(t, secs, Fx::Embers, Spot::On(self.bell, Vec3::Y * 0.4), [0.0, 1.0, 0.0], 1.2 * much);
        s.fx(t + 0.5, secs - 0.5, Fx::Smoke, Spot::On(self.bell, Vec3::Y * 0.4), [0.0, 1.0, 0.0], 0.9);
    }
    /// The bell lifts by itself and lets a flame out, so high (metres, about).
    fn belches(&self, s: &mut Score, t: f32, much: f32) -> f32 {
        let at = Spot::On(self.bell, Vec3::Y * 0.5);
        s.go(self.bell, Dof::Y, t, 0.25, 0.22, Ease::Out);
        s.go(self.rocker, Dof::RX, t, 0.25, 9.0, Ease::Out);
        s.go(self.bell, Dof::Y, t + 0.9, 0.35, 0.0, Ease::Hit);
        s.go(self.rocker, Dof::RX, t + 0.9, 0.35, 0.0, Ease::Hit);
        s.sound(t, "arm.mill.roar", at, 0.5 + 0.3 * much, 1.25 - 0.25 * much);
        s.sound(t + 1.2, "arm.mill.dry", at, 0.45, 1.3);
        for i in 0..(1.0 + much * 3.0) as i32 { let a = i as f32 * 2.1; s.fx(t + 0.05 * i as f32, 0.8 + 0.4 * much, Fx::Fire, at.off([a.cos() * 0.35, 0.3 * i as f32, a.sin() * 0.35]), [0.0, 1.0, 0.0], 1.0 + 1.6 * much); }
        s.lamp(self.crop, t, 0.12, 0.6 + 0.8 * much);
        s.lamp(self.crop, t + 0.9, 0.8, 0.12);
        t + 1.3
    }
}

/// Laid on the peel, on their back, their head at its outer end, sitting up by so many degrees; a block on its foot, a head on its neck.
#[allow(clippy::too_many_arguments)]
fn lies(s: &mut Score, q: &Parts, j: &Job, c: Comes, t: f32, secs: f32, up: f32, e: Ease) -> f32 {
    let k = j.tall / 1.65;
    let on = |x: f32, y: f32, z: f32| Spot::on(q.peel, [x, y, z]);
    let z = 0.032 * j.tall;
    match c {
        Comes::Block(h) => { s.block(0, h); return s.seat(0, t, secs, on(0.0, h + 0.005, 0.05), Quat::IDENTITY, e); }
        Comes::Head => return s.perch(0, t, secs, on(0.0, 0.012, 0.20), Quat::IDENTITY, e),
        _ => {}
    }
    // (they come up from the waist, and only a little from the hips: there is a board under them)
    s.seat(0, t, secs, on(0.0, 0.115 * k, z), on_their_back(up.min(12.0)), e);
    s.fold(0, t, secs, (up - 6.0).max(0.0) / 100.0, e);
    let sit = up / 90.0;
    for (w, x) in [(J::WristL, 1.0f32), (J::WristR, -1.0)] { s.pin(0, w, t, secs, on(x * (0.36 - 0.02 * sit), 0.075, z + (0.02 - 0.17 * sit) * k), 1.0, e); }
    for (a, x) in [(J::AnkleL, 1.0f32), (J::AnkleR, -1.0)] { s.pin(0, a, t, secs, on(x * 0.115, 0.085 * k, z + 0.672 * k), 1.0, e); }
    t + secs
}

/// Off the belt and on to the peel, that stands across before the mouth. `side` 1: head first. Says when they lie there.
fn arrives(s: &mut Score, q: &Parts, j: &Job, c: Comes, side: f32) -> f32 {
    let k = j.tall / 1.65;
    let first = if side < 0.0 { let e = *s.dice.pick(&[Ease::Snap, Ease::Oil, Ease::Notch(3)]); s.hum(0.1, 1.7, "arm.on.mill.ram", Spot::On(q.table, Vec3::ZERO), 0.5, 0.8); s.go(q.table, Dof::RY, 0.1, 1.7, -90.0, e) - 0.6 } else { 0.0 };
    let rot = Quat::from_rotation_y((90.0 * side).to_radians());
    let from = Vec3::from(PEEL) + Vec3::X * 2.95;
    let at = |x: f32, y: f32, z: f32| Spot::At(from + rot * Vec3::new(x, y, z));
    let z = 0.032 * j.tall;
    match c {
        Comes::Block(h) => { s.block(0, h); s.seat(0, 0.0, 0.0, at(0.0, h + 0.005, 0.05), rot, Ease::Line); }
        Comes::Head => { s.perch(0, 0.0, 0.0, at(0.0, 0.012, 0.20), rot, Ease::Line); }
        _ => {
            s.seat(0, 0.0, 0.0, at(0.0, 0.115 * k, z), rot * on_their_back(0.0), Ease::Line);
            for (w, x) in [(J::WristL, 1.0f32), (J::WristR, -1.0)] { s.pin(0, w, 0.0, 0.0, at(x * 0.36, 0.075, z + 0.02 * k), 1.0, Ease::Line); }
            for (a, x) in [(J::AnkleL, 1.0f32), (J::AnkleR, -1.0)] { s.pin(0, a, 0.0, 0.0, at(x * 0.115, 0.085 * k, z + 0.672 * k), 1.0, Ease::Line); }
        }
    }
    s.fight(0, 0.0, 0.1, j.fight * 0.8);
    let t0 = first + s.dice.range(0.1, 0.6);
    let secs = s.dice.range(2.6, 3.6);
    let e = *s.dice.pick(&[Ease::Oil, Ease::Oil, Ease::Notch(4), Ease::Soft]);
    for r in q.roll { s.spin(r, Vec3::Z, t0, 0.3, 2.1); s.spin(r, Vec3::Z, t0 + secs - 0.3, 0.6, 0.0); }
    s.hum(t0, secs, "arm.on.mill.belt", Spot::at([2.4, 1.0, -3.2]), 0.5, 0.8);
    let t = lies(s, q, j, c, t0, secs, 0.0, e);
    s.sound(t, "arm.mill.clamp", Spot::On(q.peel, Vec3::ZERO), 0.5, 0.8);
    t
}

fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Parts::of(rig);
    q.begins(&mut s, rig);
    match j.option {
        0 => goes_in(&mut s, rig, &q, j, false),
        1 => bell(&mut s, rig, &q, j),
        2 => goes_in(&mut s, rig, &q, j, true),
        3 => tap(&mut s, rig, &q, sp, j),
        _ => bank(&mut s, rig, &q, j),
    }
    s.done()
}

/// Whoever comes by the door: out of the dark on the belt, across before the teeth, the name; the teeth go up; round they go, feet to the fire; in. Or (`spared`) to the sill, and back.
fn goes_in(s: &mut Score, rig: &Rig, q: &Parts, j: &Job, spared: bool) {
    let c = comes(j);
    let c = if c == Comes::Nobody || matches!(c, Comes::Limb(_)) || spared && !matches!(c, Comes::Body | Comes::Trunk) { Comes::Trunk } else { c };
    let body = matches!(c, Comes::Body | Comes::Trunk);
    let k = j.tall / 1.65;
    let m = Hands::new(j.cruel, 0.45, 1.20 - 0.40 * j.cruel);
    let hours = 1.12 - 0.30 * (1.0 - j.cruel);
    let side = s.dice.sign();
    let has = |p: Part| j.has & p.bit() != 0;
    let mouth = Spot::at([0.0, 1.75, -1.6]);
    let face = Spot::limb(J::Face, [0.0; 3]);
    let (mut l, mut r) = (s.hand(rig.arm("feel.l")), s.hand(rig.arm("feel.r")));
    let you = if j.at.length() > 0.5 { j.at } else { Vec3::new(1.2, 1.6, -6.5) };
    // ------------------------------------------------------------------ on the belt
    let t = arrives(s, q, j, c, side);
    s.sees(0, 0.0, Some(mouth));
    if j.awake { s.say(1.0, Voice::Victim, "belt"); }
    let e = *s.dice.pick(&[Ease::Soft, Ease::Notch(2), Ease::Oil]);
    let wake = q.looks(s, t - 0.9, 1.3 * hours, 0.72, e);
    // the short ribs shut over them
    let mut held = t;
    if body {
        let parts: Vec<(Id, Dof, f32)> = q.clasp.into_iter().map(|b| (b, Dof::RZ, 0.0)).collect();
        held = s.closes_like_ribs(&parts, t + 0.1, 0.42 * hours);
    }
    // ------------------------------------------------------------------ the feelers put them straight, each in its own way
    (l.t, r.t) = (t - 0.6, t - 0.3);
    let near = if side > 0.0 { &mut l } else { &mut r };
    // (whichever is at the end where the head is)
    match if c == Comes::Head || !body { 0 } else if has(Part::Head) && (!j.awake || j.mind.mute > 0.6) && s.dice.chance(0.7) { 5 } else if j.cruel < 0.3 { 1 + s.dice.below(2) } else if j.cruel > 0.65 { 3 + s.dice.below(2) } else { 1 + s.dice.below(4) } {
        0 => { s.point(near, Way::To(face), 0.4); s.comes_near(near, &m, face, Vec3::new(0.0, 0.6, -1.0), 0.30); s.makes_sure(near, &m, Spot::limb(J::Head, [0.0, 0.13, -0.05]), Vec3::Y); }
        1 => { let at = Spot::limb(J::Head, [0.0, 0.10, -0.12]); s.point(near, Way::To(Spot::limb(J::Head, [0.0; 3])), 0.5); s.comes_near(near, &m, at, Vec3::new(0.0, 0.4, -1.0), 0.28); s.wipes_up(near, &m, at, Vec3::new(0.0, 0.3, -1.0)); }
        2 => { let w = Spot::limb(if side > 0.0 { J::WristR } else { J::WristL }, [0.0; 3]); s.point(near, Way::To(w), 0.5); s.comes_near(near, &m, w, Vec3::new(0.0, 0.0, -1.0), 0.26); s.makes_sure(near, &m, w, Vec3::NEG_Z); }
        3 => { s.waits_to_be_seen(near, &m, j.awake); }
        5 => {
            // (nobody has said anything: is there anybody in? One finger, and a lid)
            let eye = Spot::limb(J::Face, [if side > 0.0 { 0.07 } else { -0.07 }, 0.045, -0.02]);
            s.point(near, Way::To(face), 0.4);
            s.comes_near(near, &m, eye, Vec3::NEG_Z, 0.24);
            s.open(near, 0.12, 0.3, Ease::Soft);
            s.to(near, eye, m.secsish(0.5), Ease::Stalk);
            s.lid(0, (side > 0.0) as usize, near.t, 0.35, Some(if j.awake { 1.1 } else { 0.8 }));
            s.to(near, eye.off([0.0, 0.035, 0.0]), 0.35, Ease::Soft);
            s.wait(near, m.secsish(0.9 + j.cruel));
            s.lid(0, (side > 0.0) as usize, near.t, 0.25, None);
            s.to(near, eye.off([0.0, 0.02, -0.20]), 0.4, Ease::Out);
        }
        _ => { s.point(near, Way::To(Spot::limb(J::Chest, [0.0; 3])), 0.5); s.counts_off(near, &m, &[J::ShoulderL, J::ShoulderR, J::KneeL, J::Face], Vec3::NEG_Z); }
    }
    let t = near.t.max(held).max(wake);
    // ------------------------------------------------------------------ the name, and what they say to it
    s.sees(0, t - 0.4, Some(Spot::at(EYE)));
    s.say(t, Voice::Head, "name");
    let ask = t + 1.3 * hours;
    s.deed(ask, Deed::Ask);
    if j.awake { s.say(ask + 0.1, Voice::Victim, "ask"); }
    let pause = 1.6 + j.cruel * s.dice.range(0.8, 2.6) + if spared { 0.6 } else { 0.0 };
    // (they sit up as far as the ribs let them, to see who that is)
    if body && j.awake { let up = 14.0 + 22.0 * j.fight; lies(s, q, j, c, ask + 0.2, 0.7, up, Ease::Snap); lies(s, q, j, c, ask + pause - 0.3, 0.8, 0.0, Ease::Hit); s.sound(ask + 0.5, "arm.mill.strain", Spot::On(q.peel, Vec3::ZERO), 0.4, 1.2); }
    let t = ask + pause;
    // ------------------------------------------------------------------ the teeth go up
    if s.dice.chance(0.35) { let x = s.dice.range(-0.6, 0.6); s.fx(t - 0.9, 0.7, Fx::Fire, Spot::at([x, 1.5, -2.12]), [0.0, 0.6, -1.0], 1.1); s.sound(t - 0.9, "arm.mill.stove", mouth, 0.7, 0.8); }
    s.sees(0, t, Some(mouth));
    s.fight(0, t + 0.4, 0.8, (j.fight + 0.30).min(1.0));
    let up = match s.dice.below(4) {
        0 => q.jaw(s, t, 1.9 * hours, WIDE, Ease::Oil),
        1 => q.jaw(s, t, 2.4 * hours, WIDE, Ease::Notch(5)),
        // (it sticks half way; the drums pull, let go, pull again)
        2 => { let a = q.jaw(s, t, 0.9, WIDE * 0.46, Ease::Snap); s.sound(a, "arm.mill.groan", Spot::On(q.door, Vec3::ZERO), 0.8, 0.7); let a = q.jaw(s, a + 0.5, 0.35, WIDE * 0.36, Ease::Hit); q.jaw(s, a + 0.4, 0.9, WIDE, Ease::Hit) }
        _ => { let a = q.jaw(s, t, 0.8, WIDE * 0.20, Ease::Stalk); q.jaw(s, a + 0.7 + j.cruel, 1.2 * hours, WIDE, Ease::Soft) }
    };
    s.cue(up - 0.4, What::Dread(0.5));
    q.looks(s, t + 0.3, 1.2, 1.0, Ease::Soft);
    if j.awake { s.say(up - 0.3, Voice::Victim, "heat"); }
    // ------------------------------------------------------------------ round they go, with their feet to it
    let stop = j.cruel > 0.45 && s.dice.chance(0.6);
    let half = if stop { let h = s.go(q.table, Dof::RY, up + 0.2, 0.9 * hours, 90.0 * side * 0.45, Ease::Oil); h + 0.6 + j.cruel * s.dice.range(0.3, 1.2) } else { up + 0.1 + s.dice.range(0.0, 0.5) };
    let e = *s.dice.pick(&[Ease::Soft, Ease::Oil, Ease::Snap]);
    let turned = s.go(q.table, Dof::RY, half, 1.35 * hours, 0.0, e);
    s.hum(up, turned - up, "arm.on.mill.ram", Spot::On(q.table, Vec3::ZERO), 0.4, 0.7);
    s.sound(turned, "arm.mill.latch", Spot::On(q.table, Vec3::ZERO), 0.6, 0.9);
    // (whoever takes his time over it tips them up, so that they can see where they are going)
    let mut t = turned + 0.1;
    let mut raised = 0.0;
    if body && j.cruel > 0.35 && s.dice.chance(0.35 + 0.6 * j.cruel) {
        raised = 11.0 + 8.0 * j.cruel;
        s.go(q.peel, Dof::RX, t, 1.1, raised, Ease::Oil);
        lies(s, q, j, c, t, 1.2, 26.0, Ease::Soft);
        t += 1.3 + j.cruel * s.dice.range(0.6, 2.2);
        s.say(t - 0.9, Voice::Head, "sees");
        s.cue(t - 0.6, What::Dread(0.5));
    }
    // ------------------------------------------------------------------ a hand is laid on them, or over their eyes; or they are only pushed
    let near = if side > 0.0 { &mut l } else { &mut r };
    near.t = near.t.max(up - 0.3);
    let kind = j.cruel < 0.34 && body && has(Part::Head);
    if kind {
        // (over the eyes, and it goes along with them as far as it can)
        let at = Spot::limb(J::Face, [0.0, 0.03, -0.055]);
        s.point(near, Way::To(Spot::limb(J::Head, [0.0; 3])), 0.4);
        s.comes_near(near, &m, at, Vec3::NEG_Z, 0.22);
        s.open(near, 0.22, 0.3, Ease::Soft);
        s.to(near, at, 0.5, Ease::Soft);
        t = t.max(near.t + 0.2);
    } else if body {
        let at = Spot::limb(J::ShoulderL, [0.0, 0.12, 0.0]);
        s.point(near, Way::To(Spot::limb(J::Chest, [0.0; 3])), 0.4);
        s.comes_near(near, &m, at, Vec3::Y, 0.24);
        t = t.max(near.t - 0.3);
    }
    if j.at.length() > 0.5 && s.dice.chance(0.15 + 0.45 * j.cruel) {
        // (and then everything stops, and whoever is standing there is looked at)
        l.t = l.t.max(t - 0.2);
        r.t = r.t.max(t - 0.2);
        t = t.max(s.turns_to_you(&mut [&mut l, &mut r], you));
        s.go(q.stoker, Dof::RY, t - 1.1, 0.3, (-you.x).atan2(-(you.z - EYE[2])).to_degrees().clamp(-40.0, 40.0), Ease::Snap);
        s.go(q.stoker, Dof::RY, t + 0.1, 0.8, 0.0, Ease::Soft);
    }
    if spared { return spares(s, rig, q, j, c, t, [l, r], raised); }
    // ------------------------------------------------------------------ in
    let wait = j.cruel * s.dice.range(0.0, 2.4);
    let holds_on = body && has(Part::ArmL) && has(Part::ArmR) && j.awake && s.dice.chance(0.15 + 0.75 * j.fight);
    let t0 = t + wait;
    {
        let hand = if side > 0.0 { &mut l } else { &mut r };
        if kind { hand.t = hand.t.max(t0 + 0.9); s.home(hand, 0.9); } else if body {
            // (a push, as one gives a drawer; and it is taken back)
            hand.t = hand.t.max(t0 - 0.10);
            s.to(hand, Spot::limb(J::ShoulderL, [0.0, 0.05, 0.0]), 0.16, Ease::Hit);
            s.sound(hand.t, "arm.mill.tap", Spot::limb(J::ShoulderL, [0.0; 3]), 0.4, 0.7);
            s.home(hand, 0.9);
        }
    }
    // (so far that their shoulders are at the sill, whoever it is)
    let sill = ((1.05 + 0.381 * k - 0.032 * j.tall) / 2.40).clamp(0.3, 0.75);
    let mut t = q.runs(s, t0, 1.7 * hours, sill, Ease::Oil);
    s.fx(t - 0.4, 1.2, Fx::Smoke, Spot::limb(J::AnkleL, [0.0; 3]), [0.0, 1.0, -0.3], 0.8);
    s.cue(t - 0.3, What::Hurt(0.35));
    if holds_on {
        // each hand has hold of a tooth, and it stops
        let lip = |x: f32| Spot::at([x * 0.60, 1.25, -2.08]);
        if raised > 0.0 { s.go(q.peel, Dof::RX, t - 1.2, 1.0, 0.0, Ease::Soft); }
        lies(s, q, j, c, t - 0.9, 0.5, 4.0, Ease::Snap);
        for (w, x) in [(J::WristL, 1.0f32), (J::WristR, -1.0)] { s.pin(0, w, t - 0.30 + 0.12 * x, 0.32, lip(x), 1.0, Ease::Snap); s.sound(t + 0.05, "arm.mill.tap", lip(x), 0.5, 0.7); }
        s.fight(0, t - 0.3, 0.2, 1.0);
        let a = q.runs(s, t + 0.2, 0.5, sill + 0.022, Ease::In);
        s.sound(a, "arm.mill.strain", lip(1.0), 0.8, 0.8);
        let a = q.runs(s, a + 0.1, 0.45, sill - 0.022, Ease::Out);
        s.say(a + 0.1, Voice::Head, "grip");
        s.say(a + 1.0, Voice::Victim, "grip");
        // one after the other they are taken off it: patiently, or with a rap on the knuckles
        let mut end = a + 0.8;
        for (h, w, x) in [(&mut r, J::WristL, 1.0f32), (&mut l, J::WristR, -1.0)] {
            h.t = h.t.max(end);
            let at = Spot::limb(w, [0.0; 3]);
            s.point(h, Way::To(at), 0.3);
            s.comes_near(h, &m, at, Vec3::new(0.0, 0.2, -1.0), 0.20);
            if j.cruel > 0.5 { for _ in 0..s.dice.int(1, 3) { s.to(h, at.off([0.0, 0.0, -0.05]), 0.10, Ease::Hit); s.sound(h.t, "arm.mill.clamp", at, 0.7, 1.4); s.cue(h.t, What::Hurt(0.2)); s.to(h, at.off([0.0, 0.05, -0.20]), 0.18, Ease::Out); } } else { s.grips(h, &m, at); s.wait(h, 0.4); }
            // (it lets go, and lies along them again)
            s.pin(0, w, h.t, 0.35, Spot::on(q.peel, [x * 0.33, 0.09, 0.032 * j.tall - 0.02]), 1.0, Ease::Hit);
            s.open(h, 1.0, 0.15, Ease::Snap);
            s.home(h, 0.7);
            end = h.t - 0.7;
        }
        t = end + 0.45;
        s.fight(0, t, 0.4, 0.7);
    } else if raised > 0.0 {
        lies(s, q, j, c, t, 0.6, 6.0, Ease::Soft);
    }
    s.go(q.peel, Dof::RX, t, 0.7, 0.0, Ease::Soft);
    if j.awake { s.say(t + 0.2, Voice::Victim, "last"); }
    for (i, b) in q.clasp.into_iter().enumerate() { s.go(b, Dof::RZ, t + 0.7 + 0.07 * i as f32, 0.4, CLASP * if i % 2 == 0 { 1.0 } else { -1.0 }, Ease::Snap); }
    let e = *s.dice.pick(&[Ease::Oil, Ease::Soft, Ease::In]);
    let t = q.runs(s, t, 1.7 * hours, 1.0, e);
    s.go(q.hot, Dof::Heat, t - 0.6, 1.8, 0.62, Ease::Soft);
    // ------------------------------------------------------------------ it tips, and they are off it
    s.go(q.peel, Dof::RX, t, 0.6, 30.0, Ease::In);
    s.sound(t + 0.1, "arm.mill.unlatch", Spot::On(q.peel, Vec3::ZERO), 0.6, 0.8);
    let t = t + 0.35;
    // (what is there of them down to the waist stands in it; nothing below can be seen any more)
    let sunk = match c { Comes::Block(h) => h, Comes::Head => 0.16, _ => 0.30 * k };
    let deep = match c { Comes::Block(h) => h * 2.0 + 0.1, Comes::Head => 0.48, _ => 1.15 * k };
    let lake = |y: f32, z: f32| Spot::at([0.0, BATH + y, z]);
    let yaw = |deg: f32| Quat::from_rotation_y(deg.to_radians());
    let first = match c { Comes::Head => sunk - 0.16 + 0.02, _ => sunk };
    if body { for w in [J::AnkleL, J::AnkleR, J::WristL, J::WristR] { if let Some(at) = s.pinned(0, w) { s.pin(0, w, t - 0.05, 0.10, at, 0.0, Ease::Line); } } }
    let splash = if body { s.seat(0, t, 0.75, lake(first, 0.10), yaw(180.0), Ease::In) } else { s.seat(0, t, 0.65, lake(first, 0.05), yaw(s.dice.clone().range(-25.0, 25.0)) * Quat::from_rotation_x(0.25), Ease::In) };
    s.sound(splash - 0.1, "arm.mill.in", lake(0.0, 0.0), 1.0, 1.0);
    s.cue(splash, What::Jolt(0.3));
    s.cue(splash, What::Hurt(1.0));
    s.fx(splash - 0.05, 0.9, Fx::Slag, lake(0.1, -0.2), [0.0, 1.0, -0.6], 3.0);
    s.fx(splash, 1.4, Fx::Fire, lake(0.05, 0.0), [0.0, 1.0, -0.15], 2.2);
    s.fx(splash, 2.6, Fx::Embers, Spot::at([0.0, 1.9, -2.0]), [0.0, 0.5, -1.0], 3.0);
    s.lamp(q.fire, splash, 0.15, 1.5);
    s.lamp(q.fire, splash + 1.2, 1.6, 1.15);
    s.chamber(0, splash - 0.4, Spot::at([0.0, BATH + 0.7, 0.05]), Quat::IDENTITY, [1.6, 1.6, 1.6]);
    // ------------------------------------------------------------------ the peel comes out, and somebody stands in the light and turns round
    let back = splash + 0.35;
    s.go(q.peel, Dof::RX, back, 0.7, 0.0, Ease::Out);
    let out = q.runs(s, back + 0.1, 1.5, 0.0, Ease::Oil);
    s.go(q.hot, Dof::Heat, out, 9.0, 0.0, Ease::Out);
    s.fx(back + 0.8, 3.0, Fx::Smoke, Spot::On(q.hot, Vec3::ZERO), [0.0, 1.0, 0.0], 0.7);
    let long = (4.2 + 3.4 * j.cruel) * s.dice.range(0.9, 1.15);
    s.sees(0, splash, Some(Spot::At(you)));
    s.fight(0, splash, 0.2, 1.0);
    s.melts(0, splash - 0.2, long, 1.0, -0.7, Ease::Oil);
    let turn = if j.fight > 0.2 || j.cruel > 0.3 { 0.0 } else { 120.0 };
    if body {
        let t1 = s.seat(0, splash + 0.15, 0.9, lake(sunk * 0.55, 0.0), yaw(turn), Ease::Soft);
        // their hands: one goes out to whoever stands there, one is at the edge
        let (a, b) = if s.dice.chance(0.5) { (J::WristL, J::WristR) } else { (J::WristR, J::WristL) };
        let x = if a == J::WristL { -1.0 } else { 1.0 };
        for (w, at, d) in [(a, Spot::at([x * 0.12, 1.86, -0.46]), 0.2), (b, Spot::at([-x * 0.36, 1.50, -0.40]), 0.55)] { s.pin(0, w, splash + d, 0.6, at, 0.9, Ease::Snap); }
        s.pin(0, a, t1 + long * 0.45, long * 0.5, Spot::at([x * 0.14, 0.75, -0.36]), 0.9, Ease::In);
        s.pin(0, b, t1 + long * 0.25, long * 0.5, Spot::at([-x * 0.30, 0.70, -0.30]), 0.9, Ease::In);
        // and down: to the chest, a stop, to the chin, a stop, and under
        let a = s.seat(0, t1 + 0.3, long * 0.30, lake(sunk - 0.45 * k, 0.0), yaw(turn), Ease::Soft);
        let a = s.seat(0, a + 0.2, long * 0.30, lake(sunk - 0.80 * k, 0.0), yaw(turn * 0.8), Ease::Oil);
        s.seat(0, a + 0.15, long * 0.28, lake(sunk - deep * 1.05, 0.02), yaw(turn * 0.7), Ease::In);
    } else {
        // a block, a head: it turns once in it before it goes down, and looks out as long as it can
        let d = s.dice.sign() * s.dice.range(20.0, 50.0);
        let a = s.seat(0, splash + 0.1, 0.8, lake(first - sunk * 0.4, 0.0), yaw(d * 0.4) * Quat::from_rotation_z(0.18), Ease::Soft);
        let a = s.seat(0, a, long * 0.45, lake(first - deep * 0.45, 0.02), yaw(-d * 0.3) * Quat::from_rotation_z(-0.14), Ease::Soft);
        s.seat(0, a, long * 0.45, lake(first - deep * 1.1, 0.04), yaw(d * 0.2) * Quat::from_rotation_z(0.10), Ease::In);
    }
    s.cue(splash + 0.6, What::Hurt(1.0));
    let under = splash + 0.6 + long;
    s.deed(splash + 0.6 + long * 0.35, Deed::Melt(0.3));
    // ------------------------------------------------------------------ the teeth come down: at once, or when there is nothing more to see
    let shut = if j.cruel < 0.4 { out - 0.6 } else { under - 1.2 + j.cruel * 0.9 };
    let e = *s.dice.pick(&[Ease::Hit, Ease::In, Ease::Oil]);
    let shut = q.jaw(s, shut.max(out - 0.4), 0.8 + 0.5 * j.cruel, AJAR, e);
    if j.cruel >= 0.4 { s.say(under - 1.6, Voice::Head, "fire"); }
    s.go(q.table, Dof::RY, out + 0.3, 1.6, 90.0, Ease::Oil);
    for h in [&mut l, &mut r] { h.t = h.t.max(out - 0.5); }
    // (a feeler sweeps the board clean, and finds that there is nothing on it)
    let near = if side > 0.0 { &mut l } else { &mut r };
    let board = Spot::On(q.peel, Vec3::new(0.0, 0.03, -0.35));
    near.t = near.t.max(out + 1.7);
    s.point(near, Way::DOWN, 0.5);
    s.wipes_up(near, &m, board, Vec3::Y);
    s.home(near, 1.0);
    let far = if side > 0.0 { &mut r } else { &mut l };
    s.home(far, 0.9);
    // ------------------------------------------------------------------ what is left to do is done behind them
    let t = shut.max(under - 0.8) + s.dice.range(0.2, 0.9);
    let burn = 6.0 + 3.0 * s.dice.f();
    q.arc(s, t, burn, 1.0);
    q.pants(s, t + 0.6, (burn / BEAT) as usize, 0.10);
    q.digests(s, t, burn, 1.0);
    s.lamp(q.fire, t + 0.5, 2.0, 0.95);
    if s.dice.chance(0.4) { let g = t + s.dice.range(1.5, 3.5); s.lamp(q.green, g, 0.3, 0.9); s.lamp(q.green, g + 1.4, 1.2, 0.0); }
    let done = t + burn * 0.86;
    s.deed(done, Deed::Melt(1.0));
    s.cue(done, What::Dread(0.4));
    s.lamp(q.fire, t + burn, 3.0, LOW);
    let b = q.belches(s, t + burn - 0.3, 0.7);
    // one plate more on the wire
    s.go(q.zincs, Dof::RZ, b - 0.9, 0.2, -16.0, Ease::Snap);
    s.go(q.zincs, Dof::RZ, b - 0.7, 1.6, 0.0, Ease::Soft);
    s.sound(b - 0.9, "arm.mill.clip", Spot::On(q.zincs, Vec3::ZERO), 0.9, 1.0);
    s.say(b, Voice::Head, "more");
    let t = q.looks(s, b + 0.8, 2.0, 0.30, Ease::Oil);
    s.end(t + 0.3);
}

/// They have been as far as the sill; the flames have been at their soles. Then it is not today: out again, right round, and tipped out on their own feet.
#[allow(clippy::too_many_arguments)]
fn spares(s: &mut Score, rig: &Rig, q: &Parts, j: &Job, c: Comes, t: f32, hands: [Hand; 2], raised: f32) {
    let [mut l, mut r] = hands;
    let k = j.tall / 1.65;
    let m = Hands::new(j.cruel, 0.4, 1.0);
    let legs = j.has & (Part::LegL.bit() | Part::LegR.bit());
    // ---- in to the knees; whatever had a hand on them takes it away
    for h in [&mut l, &mut r] { h.t = h.t.max(t + 0.3); s.home(h, 0.9); }
    let t = q.runs(s, t + 0.2, 1.9, 0.44, Ease::Stalk);
    s.fx(t - 0.8, 3.0, Fx::Fire, Spot::at([0.25, 1.25, -1.95]), [0.0, 1.0, -0.5], 1.0);
    s.fx(t - 0.3, 3.2, Fx::Fire, Spot::at([-0.30, 1.25, -1.95]), [0.0, 1.0, -0.4], 0.8);
    s.fx(t, 4.0, Fx::Smoke, Spot::limb(J::AnkleR, [0.0; 3]), [0.0, 1.0, -0.4], 0.9);
    s.cue(t, What::Hurt(0.4));
    s.cue(t, What::Dread(0.8));
    s.fight(0, t - 0.6, 0.4, (j.fight + 0.5).min(1.0));
    lies(s, q, j, c, t - 0.4, 0.5, 30.0, Ease::Snap);
    if j.awake { s.say(t, Voice::Victim, "sill"); }
    // ---- and there it stands. Nobody says anything; the fire does
    let hang = 1.8 + s.dice.range(0.8, 2.6) * (0.4 + j.cruel);
    s.hum_to(t, hang, "arm.on.mill.roar", Spot::at([0.0, 1.6, -1.8]), [0.9, 1.0], [1.0, 1.1]);
    if s.dice.chance(0.3 + 0.5 * j.cruel) { let a = q.runs(s, t + hang * 0.45, 0.35, 0.52, Ease::Hit); s.cue(a, What::Dread(0.9)); s.sound(a, "arm.mill.clamp", Spot::On(q.car, Vec3::ZERO), 0.7, 0.7); }
    let t = t + hang;
    s.say(t - 0.2, Voice::Head, "turn");
    // ---- out
    let e = *s.dice.pick(&[Ease::Snap, Ease::Oil, Ease::Soft]);
    let t = q.runs(s, t + 0.7, 1.3, 0.0, e);
    if raised > 0.0 { s.go(q.peel, Dof::RX, t - 1.0, 0.8, 0.0, Ease::Soft); }
    lies(s, q, j, c, t - 1.2, 0.8, 8.0, Ease::Soft);
    let e = *s.dice.pick(&[Ease::Hit, Ease::Oil]);
    let shut = q.jaw(s, t - 0.3, 1.1, AJAR, e);
    // ---- right round, until their feet are towards the hall
    let way = s.dice.sign();
    let e = *s.dice.pick(&[Ease::Snap, Ease::Oil, Ease::Notch(4)]);
    let round = s.go(q.table, Dof::RY, t + 0.3, 2.0, 180.0 * way, e);
    s.hum(t + 0.3, 2.0, "arm.on.mill.ram", Spot::On(q.table, Vec3::ZERO), 0.5, 0.8);
    s.sees(0, t + 0.6, Some(Spot::at([0.6, 1.5, -7.0])));
    s.fight(0, t + 0.5, 1.0, 0.35);
    // (a feeler dusts them off, whoever it is that works it)
    let h = if way > 0.0 { &mut l } else { &mut r };
    h.t = h.t.max(round + 0.1);
    let at = Spot::limb(J::ShoulderR, [0.0, 0.03, -0.08]);
    s.point(h, Way::To(at), 0.4);
    s.comes_near(h, &m, at, Vec3::NEG_Z, 0.22);
    s.wipes_up(h, &m, at, Vec3::NEG_Z);
    let t = h.t.max(round) + 0.1;
    s.home(h, 0.8);
    for (i, b) in q.clasp.into_iter().enumerate() { s.go(b, Dof::RZ, t + 0.08 * i as f32, 0.4, CLASP * if i % 2 == 0 { 1.0 } else { -1.0 }, Ease::Snap); }
    s.sound(t, "arm.mill.unlatch", Spot::On(q.peel, Vec3::ZERO), 0.6, 1.0);
    // ---- it tips, and lets them down before the mouth
    let t = s.go(q.peel, Dof::RX, t + 0.4, 1.0, 40.0, Ease::Oil);
    let stand = s.dice.chance(0.55) && legs == Part::LegL.bit() | Part::LegR.bit();
    let floor = |x: f32, y: f32, z: f32| Spot::at([x, y, z]);
    for (w, x) in [(J::WristL, -1.0f32), (J::WristR, 1.0)] { if let Some(at) = s.pinned(0, w) { s.pin(0, w, t - 0.3, 0.3, at, 0.0, Ease::Out); s.pin(0, w, t + 0.9, 0.5, floor(x * 0.30, if stand { 0.80 * k } else { 0.10 }, if stand { -4.72 } else { -5.02 }), if stand { 0.0 } else { 0.95 }, Ease::Soft); } }
    let (a, z) = if legs != 0 { (0.095 * k, -4.72) } else { (0.10, -4.70) };
    for (w, x) in [(J::AnkleL, -0.12f32), (J::AnkleR, 0.12)] { s.pin(0, w, t - 0.1, 0.75, floor(x, a, z), if legs != 0 { 1.0 } else { 0.0 }, Ease::Soft); }
    let facing = Quat::IDENTITY;
    let land = if legs != 0 { s.seat(0, t - 0.1, 0.8, floor(0.0, 0.70 * k, -4.60), facing, Ease::Soft) } else { s.seat(0, t - 0.1, 0.7, floor(0.0, 0.16, -4.62), facing * Quat::from_rotation_x(-0.5), Ease::In) };
    s.sound(land, "arm.mill.drop", floor(0.0, 0.0, -4.7), 0.8, 0.8);
    s.cue(land, What::Jolt(0.15));
    s.go(q.peel, Dof::RX, land + 0.5, 0.9, 0.0, Ease::Oil);
    // (their knees hold, or they do not)
    if legs != 0 {
        let a = s.seat(0, land + 0.05, 0.35, floor(0.0, 0.62 * k, -4.62), facing * Quat::from_rotation_x(-0.18), Ease::Out);
        if stand { s.seat(0, a + 0.3, 0.9, floor(0.0, 0.745 * k, -4.70), facing, Ease::Soft); } else {
            s.seat(0, a + 0.1, 0.8, floor(0.0, 0.26 * k, -4.52), facing * Quat::from_rotation_x(-0.42), Ease::In);
            s.sound(a + 0.8, "arm.mill.drop", floor(0.0, 0.0, -4.7), 0.6, 1.1);
        }
    }
    s.fight(0, land, 0.4, 0.22);
    s.say(land + 1.2, Voice::Head, "turned");
    if j.awake { s.say(land + 2.6, Voice::Victim, "turned"); }
    s.deed(land + 1.4, Deed::Serve(0));
    s.go(q.table, Dof::RY, land + 1.6, 1.8, 180.0 * way - 90.0 * way + if way < 0.0 { -180.0 } else { 0.0 }, Ease::Oil);
    for h in [&mut l, &mut r] { h.t = h.t.max(land - 0.4); s.home(h, 1.0); }
    let t = q.looks(s, land + 3.0, 2.0, 0.30, Ease::Oil).max(shut);
    s.sound(t - 0.4, "arm.mill.clip", Spot::On(q.zincs, Vec3::ZERO), 0.8, 1.0);
    s.deed(t, Deed::Pass(1));
    s.end(t + 0.2);
    let _ = rig;
}

/// What lies in the crop goes down: the bell sinks under it, it slides, the gullet swallows, and a flame stands up over it all.
fn bell(s: &mut Score, rig: &Rig, q: &Parts, j: &Job) {
    let c = comes(j);
    let mid = Vec3::from(rig.bones[q.bell as usize].rest.translation);
    let hours = 1.10 - 0.25 * (1.0 - j.cruel);
    // ---- what is in it: a load by weight, a limb, or somebody
    let n = if matches!(c, Comes::Nobody) { (4.0 + j.much * (LOADS as f32 - 3.0)) as usize } else { 4 }.min(LOADS);
    let first = s.dice.below(LOADS);
    let of: Vec<usize> = (0..n).map(|i| (first + i * 2) % LOADS).collect();
    let mut seen = vec![];
    for i in of { if !seen.contains(&i) { seen.push(i); } }
    for i in &seen { s.mine(q.load[*i]); s.set(q.load[*i], Dof::Size, 0.0); }
    let limb = match c { Comes::Limb(p) => { let a = s.dice.range(0.0, TAU); Some(s.limb(p, Spot::At(mid + Vec3::new(a.sin() * 0.35, 0.62, a.cos() * 0.35)), Quat::from_rotation_y(a) * Quat::from_rotation_x(1.2))) } _ => None };
    let whom = match c { Comes::Block(h) => Some((h, h)), Comes::Body | Comes::Trunk | Comes::Head => Some((0.25, 0.25)), _ => None };
    if let Some((h, _)) = whom {
        // (the face over the rim, for as long as it can be)
        let yaw = Quat::from_rotation_y(s.dice.range(-0.7, 0.7));
        s.block(0, h);
        s.seat(0, 0.0, 0.0, Spot::At(mid + Vec3::new(0.0, 0.66 + h, -0.42)), yaw * Quat::from_rotation_x(0.10), Ease::Line);
        s.fight(0, 0.0, 0.1, j.fight);
        s.sees(0, 0.0, Some(if j.at.length() > 0.5 { Spot::At(j.at) } else { Spot::at([1.0, 1.6, -11.0]) }));
        if j.awake { s.say(1.2, Voice::Victim, "bell"); }
    }
    // ---- he looks up, and says what he always says
    let t = q.looks(s, 0.4, 1.4 * hours, 0.8, Ease::Notch(2));
    s.say(t, Voice::Head, "bell");
    let mut t = t + 0.7 + j.cruel * s.dice.range(0.3, 1.8);
    q.pants(s, t - 0.6, 3, 0.08);
    // ---- a flame looks out first, or the bell tries whether it still goes
    if s.dice.chance(0.45) { t = q.belches(s, t, 0.25) + 0.4; } else { let a = s.go(q.bell, Dof::Y, t, 0.35, -0.10, Ease::Hit); s.go(q.rocker, Dof::RX, t, 0.35, -4.0, Ease::Hit); s.sound(a, "arm.mill.dry", Spot::On(q.bell, Vec3::ZERO), 0.5, 1.2); s.go(q.bell, Dof::Y, a, 0.4, 0.0, Ease::Out); s.go(q.rocker, Dof::RX, a, 0.4, 0.0, Ease::Out); t = a + 0.8; }
    // ---- it sinks
    let e = *s.dice.pick(&[Ease::Oil, Ease::Notch(3), Ease::In]);
    let down = 1.1 * hours;
    s.go(q.bell, Dof::Y, t, down, -0.56, e);
    s.go(q.rocker, Dof::RX, t, down, -26.0, e);
    s.hum(t, down, "arm.on.mill.chain", Spot::On(q.rocker, Vec3::ZERO), 0.5, 0.9);
    s.lamp(q.crop, t, down, 0.9);
    let open = t + down * 0.6;
    // ---- and they go, one after another; the last is slow about it
    let mut order = seen.clone();
    s.dice.shuffle(&mut order);
    let mut end = open;
    for (i, l) in order.iter().enumerate() {
        let b = q.load[*l];
        let at = Vec3::from(rig.bones[b as usize].rest.translation) - mid;
        let t0 = open + i as f32 * s.dice.range(0.10, 0.34);
        let long = s.dice.range(0.45, 0.8);
        // (it is turned about its own middle, so it is told where to go in its own directions)
        let q0 = Quat::from_mat3a(&rig.bones[b as usize].rest.matrix3).inverse();
        let go = q0 * (Vec3::new(-at.x * 0.45, -1.05 - at.y, -at.z * 0.45));
        for (d, v) in [(Dof::X, go.x), (Dof::Y, go.y), (Dof::Z, go.z)] { s.go(b, d, t0, long, v, Ease::In); }
        let spin = s.dice.sign() * s.dice.range(60.0, 200.0);
        s.go(b, Dof::RX, t0, long, spin, Ease::In);
        s.go(b, Dof::Size, t0 + long, 0.05, -1.0, Ease::Line);
        s.sound(t0 + 0.1, "arm.mill.drop", Spot::On(b, Vec3::ZERO), 0.5, s.dice.clone().range(0.8, 1.35));
        end = end.max(t0 + long);
    }
    let mut last = end;
    if let Some(i) = limb {
        let t0 = open + s.dice.range(0.3, 1.0);
        // (a hand on the rim: it is the last to go)
        let a = s.lay(i, t0, 0.7, Spot::At(mid + Vec3::new(0.10, 0.30, -0.10)), Quat::from_rotation_x(2.2), Ease::Soft, [0.0; 3]);
        let a = s.lay(i, a + 0.3, 0.6, Spot::At(mid + Vec3::new(0.0, -0.85, 0.0)), Quat::from_rotation_x(3.0), Ease::In, [0.0; 3]);
        s.size(i, a, 0.05, 0.0, Ease::Line);
        last = last.max(a);
    }
    if let Some((h, _)) = whom {
        let t0 = open + s.dice.range(0.3, 0.8);
        let stuck = s.dice.chance(0.45);
        let a = s.seat(0, t0, 0.7, Spot::At(mid + Vec3::new(0.0, 0.10 + h, -0.05)), Quat::from_rotation_x(-0.30), Ease::Oil);
        s.cue(a, What::Dread(0.7));
        // (it hangs in the throat; then it is blown)
        let a = if stuck { s.sound(a + 0.2, "arm.mill.groan", Spot::At(mid), 0.7, 0.8); q.pants(s, a + 0.5, 2, 0.16); s.seat(0, a + 0.8, 0.3, Spot::At(mid + Vec3::new(0.0, 0.18 + h, -0.05)), Quat::from_rotation_x(-0.12), Ease::Snap) + 0.3 } else { a + 0.1 };
        if j.awake { s.say(a, Voice::Victim, "last"); }
        last = last.max(s.seat(0, a, 0.65, Spot::At(mid + Vec3::new(0.0, -0.9 - h, 0.0)), Quat::from_rotation_x(-0.6), Ease::In));
    }
    // ---- down the gullet, and it is felt all the way
    let gone = s.swallows(&q.gul, last - 0.35, 1.5, 0.34);
    s.cue(gone, What::Jolt(0.6));
    s.sound(gone, "arm.mill.in", Spot::at([0.4, 1.6, 0.2]), 1.0, 0.85);
    s.cue(gone, What::Hurt(1.0));
    s.lamp(q.fire, gone, 0.15, 1.3);
    s.lamp(q.fire, gone + 0.8, 3.0, 0.7);
    // ---- the bell comes home; not quite before the flame has found the way
    let e = *s.dice.pick(&[Ease::Hit, Ease::Oil]);
    s.go(q.bell, Dof::Y, gone + 0.9, 0.6, 0.0, e);
    s.go(q.rocker, Dof::RX, gone + 0.9, 0.6, 0.0, e);
    s.sound(gone + 1.5, "arm.mill.dry", Spot::On(q.bell, Vec3::ZERO), 0.9, 0.9);
    let at = Spot::At(mid + Vec3::Y * 0.5);
    let tall = s.dice.range(0.8, 1.25);
    for i in 0..7 { let a = i as f32 * 2.4; s.fx(gone + 0.12 * i as f32, 1.6 - 0.10 * i as f32, Fx::Fire, at.off([a.cos() * 0.45 * (1.0 - i as f32 * 0.1), 0.62 * i as f32 * tall, a.sin() * 0.45 * (1.0 - i as f32 * 0.1)]), [0.0, 1.0, 0.0], 3.4 - 0.3 * i as f32); }
    s.fx(gone + 0.2, 3.0, Fx::Embers, at.off([0.0, 1.5, 0.0]), [0.0, 1.0, 0.0], 4.0);
    s.fx(gone + 1.0, 3.5, Fx::Smoke, at.off([0.0, 1.0, 0.0]), [0.0, 1.0, 0.0], 1.8);
    s.sound(gone + 0.05, "arm.mill.dropload", at, 1.0, 0.9);
    s.lamp(q.crop, gone, 0.12, 1.7);
    s.lamp(q.crop, gone + 1.5, 1.4, 0.12);
    // (and out between the teeth, for a moment)
    s.go(q.door, Dof::RX, gone + 0.05, 0.14, 12.0, Ease::Out);
    s.go(q.door, Dof::RX, gone + 0.3, 0.35, AJAR, Ease::Hit);
    s.fx(gone + 0.05, 0.6, Fx::Fire, Spot::at([0.2, 1.3, -2.1]), [0.0, 0.5, -1.0], 1.4);
    s.lamp(q.floor, gone, 0.1, 1.3);
    s.lamp(q.floor, gone + 0.6, 1.2, 0.45);
    let t = gone + 2.0;
    let burn = 4.5 + 2.0 * s.dice.f();
    q.arc(s, t, burn, 0.8);
    q.digests(s, gone + 0.4, burn + 1.6, 0.9);
    if s.dice.chance(0.5) { s.lamp(q.green, t + 1.0, 0.3, 0.8); s.lamp(q.green, t + 2.2, 1.0, 0.0); }
    s.deed(t + burn * 0.75, Deed::Melt(1.0));
    s.lamp(q.fire, t + burn, 2.0, LOW);
    s.say(t + burn, Voice::Head, "more");
    let e = q.looks(s, t + burn + 0.7, 1.8, 0.30, Ease::Oil);
    s.sound(e - 0.4, "arm.mill.clip", Spot::On(q.zincs, Vec3::ZERO), 0.7, 1.0);
    s.end(e + 0.2);
}

/// The plug is burnt out with a lance; the ribs shut, one after another, and what is in it is brought up.
fn tap(s: &mut Score, rig: &Rig, q: &Parts, _: &Spec, j: &Job) {
    let m = Hands::new(j.cruel, 0.5, 1.0);
    let beak = Spot::On(q.plug, Vec3::ZERO);
    s.mine(q.drip);
    s.set(q.drip, Dof::Size, -1.0);
    // ---- the tongue is let down over the rim of the ladle; and everybody is told
    let e = *s.dice.pick(&[Ease::Oil, Ease::Notch(4), Ease::Soft]);
    let down = s.go(q.tongue, Dof::RX, 0.5, 2.6, 0.0, e);
    s.hum(0.5, 2.6, "arm.on.mill.chainrun", Spot::On(q.tongue, Vec3::ZERO), 0.5, 1.0);
    s.sound(down, "arm.mill.set", Spot::On(q.tongue, Vec3::NEG_Z), 0.8, 0.7);
    for i in 0..3 { s.sound(0.3 + i as f32 * BEAT, "arm.mill.bell", Spot::at([-2.0, 3.6, -1.0]), 0.9, 0.7); }
    let t = q.looks(s, 0.4, 1.5, 0.9, Ease::Soft);
    s.say(t, Voice::Head, "tap");
    let t = q.arc(s, 1.2, 5.5, 0.9);
    q.pants(s, 1.2, 6, 0.10);
    s.lamp(q.fire, 2.0, 4.0, 1.0);
    // ---- the lance: it finds the clay, lights, and leans on it
    let mut h = s.hand_at(rig.arm("lance"), 2.2);
    s.point(&h, Way::To(beak), 0.6);
    s.comes_near(&mut h, &m, beak, Vec3::new(-0.35, -0.75, -0.6), 0.45);
    s.makes_sure(&mut h, &m, beak, Vec3::new(-0.35, -0.75, -0.6));
    let tip = Spot::On(rig.arms[h.arm].tool, Vec3::NEG_Y * rig.arms[h.arm].l3);
    h.t = h.t.max(t - 2.5);
    let burn = s.dice.range(3.2, 5.0);
    s.sound(h.t, "arm.mill.strike", tip, 0.8, 1.3);
    s.hum_to(h.t, burn, "arm.on.mill.roar", tip, [0.5, 0.9], [1.3, 1.6]);
    s.fx(h.t, burn, Fx::Arc, tip, [0.35, 0.75, 0.6], 0.8);
    s.fx(h.t + 0.4, burn - 0.2, Fx::Sparks, tip, [-0.6, -0.3, -0.7], 1.6);
    s.fx(h.t + 1.0, burn - 0.6, Fx::Slag, tip, [-0.4, -0.6, -0.4], 1.5);
    s.lamp(q.beak_lamp, h.t, 0.2, 0.7);
    s.shake(&h, burn, 0.014, 17.0);
    let lit = h.t;
    s.to(&mut h, beak.off([-0.03, -0.14, -0.05]), 0.5, Ease::Oil);
    s.to(&mut h, beak.off([0.0, -0.02, 0.0]), burn - 0.5, Ease::Notch(4));
    s.go(q.plug, Dof::Heat, lit, burn, 1.0, Ease::Soft);
    let runs = h.t;
    // ---- it gives: the lance is snatched away
    s.to(&mut h, beak.off([0.55, 0.40, -0.75]), 0.35, Ease::Out);
    s.go(q.plug, Dof::Size, runs - 0.1, 0.2, -0.96, Ease::In);
    s.sound(runs, "arm.mill.pour_start", beak, 1.0, 1.0);
    s.fx(runs - 0.1, 0.8, Fx::Slag, beak, [-0.5, -0.4, -0.5], 4.0);
    s.cue(runs, What::Jolt(0.2));
    // ---- the ribs shut, from below, and the belly gives it up: the beak glows from its root to its tip, and then it comes
    let long = 26.0 + 6.0 * s.dice.f();
    for (i, r) in q.ribs.into_iter().enumerate() {
        let t0 = runs - 3.4 + 0.30 * i as f32;
        s.go(r, Dof::RX, t0, 0.8, -3.2 - 1.0 * (i % 2) as f32, Ease::Oil);
        s.sound(t0 + 0.7, "arm.mill.clamp", Spot::On(r, Vec3::ZERO), 0.5, 0.7 + 0.05 * i as f32);
        let mut q0 = runs + 1.0 + 0.05 * i as f32;
        // (it bears down on every second beat)
        while q0 < runs + long - 2.0 { s.go(r, Dof::RX, q0, 0.5, -4.6, Ease::Oil); s.go(r, Dof::RX, q0 + 0.6, 1.2, -3.0, Ease::Soft); q0 += BEAT * 2.0; }
        s.go(r, Dof::RX, runs + long + 0.12 * i as f32, 1.4, 0.0, Ease::Soft);
    }
    for (i, b) in q.beak.into_iter().enumerate() {
        s.go(b, Dof::Heat, runs - 3.0 + 0.5 * i as f32, 1.2, 0.40 + 0.03 * i as f32, Ease::Soft);
        let mut q0 = runs + 0.08 * i as f32;
        while q0 < runs + long - 1.0 { s.go(b, Dof::Size, q0, 0.4, 0.09, Ease::Out); s.go(b, Dof::Size, q0 + 0.4, 0.9, 0.0, Ease::Soft); q0 += BEAT * 2.0; }
        s.go(b, Dof::Heat, runs + long + 0.6 * i as f32, 8.0, 0.0, Ease::Out);
    }
    // over its lip into the runner, and along that: the head of it feels its way like something that is alive; and at the end it falls
    q.tap.runs(s, runs, runs + long, 0.35, 1.0);
    let step = 0.30;
    for (i, b) in q.gutter.into_iter().enumerate() {
        let t0 = runs + 0.35 + step * i as f32;
        s.go(b, Dof::Size, t0, step, 0.0, Ease::Line);
        s.go(b, Dof::Size, runs + long + 0.3 + 0.55 * i as f32, 0.7, -1.0, Ease::In);
    }
    let there = runs + 0.35 + step * GUTTER as f32;
    let last = runs + long + 0.55 * GUTTER as f32;
    let high = 1.25;
    q.fall.runs(s, there, there + (last - there) * 0.80, high, 1.0);
    q.fall.runs(s, there + (last - there) * 0.80, last, high, 0.55);
    let lip = Spot::On(q.fall.top, Vec3::ZERO);
    let foot = Spot::On(q.fall.foot, Vec3::ZERO);
    s.fx(there, last - there, Fx::Pour, lip, [0.18, -0.5, -0.9], 0.8);
    s.fx(there + 0.4, last - there, Fx::Slag, foot, [0.0, 1.0, 0.0], 1.3);
    s.fx(there + 0.4, last - there, Fx::Embers, foot.off([0.0, 0.3, 0.0]), [0.0, 1.0, 0.0], 3.0);
    s.fx(there + 0.4, last - there, Fx::Smoke, foot.off([0.0, 1.1, 0.0]), [0.0, 1.0, 0.0], 0.8);
    s.sound(there, "arm.mill.lip", lip, 0.6, 0.9);
    for i in [1usize, 4, 7] { let at = Spot::On(q.gutter[i], Vec3::Y * 0.05); s.fx(runs + 0.8 + step * i as f32, long, Fx::Embers, at, [0.0, 1.0, 0.0], 1.4); s.fx(runs + 1.0 + step * i as f32, long - 1.0, Fx::Fire, at, [0.0, 1.0, 0.0], 0.35); }
    s.hum_to(runs, long, "arm.on.mill.bath", Spot::On(q.gutter[4], Vec3::ZERO), [0.9, 0.7], [1.0, 0.9]);
    s.lamp(q.runs, runs + 0.4, 2.0, 1.1);
    s.lamp(q.runs, runs + long + 1.0, 3.0, 0.0);
    s.lamp(q.beak_lamp, there, 0.25, 1.35);
    s.lamp(q.beak_lamp, there + (last - there) * 0.8, (last - there) * 0.2, 0.7);
    q.pants(s, runs + 1.0, (long / BEAT) as usize - 1, 0.07);
    s.lamp(q.fire, runs, long, 0.55);
    s.go(q.bath, Dof::Y, runs, long, -0.16, Ease::Line);
    s.deed(there + 4.0, Deed::Serve(1));
    s.say(runs + 5.0, Voice::Watcher, "tap");
    // (it coughs in the middle of it, and spits)
    if s.dice.chance(0.6) { let a = runs + long * s.dice.range(0.35, 0.6); s.fx(a, 0.7, Fx::Slag, beak, [-0.6, 0.5, -0.8], 5.0); s.sound(a, "arm.mill.spit", beak, 1.0, 0.8); s.cue(a, What::Jolt(0.15)); }
    // ---- the last of it; the tongue is drawn up; new clay
    let dry = last + 0.3;
    s.go(q.tongue, Dof::RX, dry + 1.6, 2.4, DRAWN, Ease::Oil);
    s.hum(dry + 1.6, 2.4, "arm.on.mill.chainrun", Spot::On(q.tongue, Vec3::ZERO), 0.5, 1.1);
    s.say(dry, Voice::Head, "tapped");
    h.t = h.t.max(dry + 0.5);
    s.point(&h, Way::To(beak), 0.5);
    s.to(&mut h, beak.off([-0.10, -0.30, -0.18]), 0.9, Ease::Soft);
    for _ in 0..s.dice.int(2, 4) { s.to(&mut h, beak.off([0.0, -0.10, 0.0]), 0.18, Ease::Hit); s.sound(h.t, "arm.mill.squelch", beak, 0.6, s.dice.clone().range(0.85, 1.15)); s.to(&mut h, beak.off([-0.06, -0.24, -0.10]), 0.4, Ease::Out); }
    s.go(q.plug, Dof::Heat, h.t - 1.4, 0.1, 0.0, Ease::Line);
    s.go(q.plug, Dof::Size, h.t - 1.2, 0.6, 0.0, Ease::Snap);
    s.home(&mut h, 1.2);
    s.go(q.bath, Dof::Y, dry, 6.0, 0.0, Ease::Soft);
    s.lamp(q.beak_lamp, dry, 5.0, 0.10);
    s.lamp(q.fire, dry, 3.0, LOW);
    let e = q.looks(s, h.t, 2.0, 0.30, Ease::Oil);
    s.end(e + 0.4);
}

/// Damped for the night: the fire is drawn together, the teeth stand open by a hand, and whoever is cold comes and holds out what they have.
fn bank(s: &mut Score, rig: &Rig, q: &Parts, j: &Job) {
    let m = Hands::new(j.cruel, 0.5, 0.80);
    s.say(0.8, Voice::Head, "bank");
    let up = q.jaw(s, 1.2, 1.8, WIDE * 0.62, Ease::Oil);
    // ---- the feelers rake it together: ash from both sides over the glow
    let (mut l, mut r) = (s.hand_at(rig.arm("feel.l"), 1.0), s.hand_at(rig.arm("feel.r"), 1.3));
    for (h, x) in [(&mut l, -1.0f32), (&mut r, 1.0)] {
        s.open(h, 0.45, 0.4, Ease::Soft);
        h.t = h.t.max(up - 0.6);
        for i in 0..s.dice.int(2, 4) {
            let z = -1.55 + 0.05 * i as f32;
            s.point(h, Way::dir([-x * 0.3, -0.7, 0.75]), 0.4);
            s.to(h, Spot::at([x * 0.74, 1.24, z - 0.25]), 0.7, Ease::Soft);
            s.to(h, Spot::at([x * s.dice.clone().range(0.10, 0.30), 1.10, z]), s.dice.clone().range(0.8, 1.4), Ease::Oil);
            s.sound(h.t - 0.5, "arm.mill.crumble", Spot::at([x * 0.4, 1.1, z]), 0.5, s.dice.clone().range(0.8, 1.2));
            s.fx(h.t - 0.7, 0.8, Fx::Embers, Spot::at([x * 0.4, 1.1, z]), [0.0, 1.0, -0.5], 1.4);
            s.fx(h.t - 0.4, 0.9, Fx::Dust, Spot::at([x * 0.3, 1.1, z]), [0.0, 1.0, -0.4], 0.7);
            s.to(h, Spot::at([x * 0.55, 1.40, z - 0.40]), 0.6, Ease::Soft);
        }
    }
    let t = s.meet(&mut [&mut l, &mut r]);
    for (i, c) in q.crust.into_iter().enumerate() { s.go(c, Dof::Size, 3.0 + i as f32 * 0.8, 5.0, 0.9, Ease::Soft); s.go(c, Dof::Size, t + 14.0, 3.0, 0.0, Ease::Soft); }
    // ---- down to a hand's breadth
    let e = q.jaw(s, t - 0.2, 1.6, 13.0, Ease::Oil);
    s.lamp(q.fire, e, 5.0, 0.24);
    s.lamp(q.floor, e, 3.0, 0.62);
    s.go(q.bell, Dof::Y, e, 0.8, -0.03, Ease::Hit);
    s.deed(e + 0.6, Deed::Serve(2));
    s.say(e + 1.5, Voice::Watcher, "warm");
    // (small flames walk along the sill; what is left glows up and dies down with every breath)
    for i in 0..7 { let t0 = e + 0.5 + i as f32 * s.dice.range(1.1, 2.0); let x = s.dice.range(-0.7, 0.7); s.fx(t0, s.dice.clone().range(0.9, 1.9), Fx::Fire, Spot::at([x, 1.02, -1.95]), [0.0, 1.0, -0.2], s.dice.clone().range(0.35, 0.8)); }
    s.fx(e, 14.0, Fx::Embers, Spot::at([0.0, 1.05, -2.1]), [0.0, 0.7, -0.7], 0.8);
    s.fx(e + 1.0, 12.0, Fx::Smoke, Spot::at([0.0, 2.55, -2.1]), [0.0, 1.0, -0.2], 0.5);
    for i in 0..5 { let t0 = e + 5.0 + i as f32 * BEAT * 2.0; s.lamp(q.fire, t0, BEAT, 0.42); s.lamp(q.fire, t0 + BEAT, BEAT, 0.20); }
    // ---- one feeler holds itself to the warmth, turns over, and lies down; the other goes over the lip once more
    let (a, b) = if s.dice.chance(0.5) { (&mut l, &mut r) } else { (&mut r, &mut l) };
    let x = if a.arm == rig.arm("feel.l") { -1.0f32 } else { 1.0 };
    s.point(a, Way::dir([-x * 0.2, -0.2, 1.0]), 0.8);
    s.open(a, 1.0, 0.8, Ease::Soft);
    s.to(a, Spot::at([x * 0.34, 0.98, -2.55]), 1.4, Ease::Soft);
    s.wait(a, 1.6);
    s.roll(a, 170.0, 1.2, Ease::Soft);
    s.wait(a, 3.0);
    s.roll(a, 0.0, 1.0, Ease::Soft);
    s.point(a, Way::dir([-x * 0.5, -0.9, 0.0]), 1.0);
    s.to(a, Spot::at([x * 0.95, 0.40, -2.62]), 1.6, Ease::Oil);
    s.open(a, 0.3, 1.5, Ease::Soft);
    s.wait(a, 3.0);
    let lip = Spot::at([-x * 0.5, 0.98, -2.24]);
    s.point(b, Way::dir([x * 0.2, -0.5, 0.8]), 0.6);
    s.wipes_up(b, &m, lip, Vec3::new(0.0, 0.5, -0.8));
    s.to(b, Spot::at([-x * 1.0, 0.44, -2.60]), 1.8, Ease::Oil);
    s.wait(b, 4.0);
    // ---- and he goes to sleep, a little at a time, and starts up once
    let z = q.looks(s, e + 1.0, 3.0, 0.16, Ease::Oil);
    let z = q.looks(s, z + 1.0, 0.35, 0.42, Ease::Snap);
    let z = q.looks(s, z + 1.2, 3.5, 0.03, Ease::Oil);
    s.say(z - 1.0, Voice::Head, "asleep");
    s.hum_to(e, z - e + 3.0, "arm.on.mill.roar", Spot::at([0.0, 1.2, -1.9]), [0.5, 0.3], [0.8, 0.6]);
    s.home(a, 1.6);
    s.home(b, 1.6);
    let end = a.t.max(b.t).max(z + 1.5);
    q.jaw(s, end - 1.2, 1.2, AJAR, Ease::Oil);
    q.looks(s, end - 1.0, 1.4, 0.30, Ease::Soft);
    s.go(q.bell, Dof::Y, end - 1.0, 0.5, 0.0, Ease::Soft);
    s.end(end + 0.6);
}
