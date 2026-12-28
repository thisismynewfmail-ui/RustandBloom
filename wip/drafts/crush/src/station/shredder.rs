//! The Twins. A chest of ribs that stands open on four legs; in its belly two shafts of hooks that turn towards one another; and at its hips two heads, side by side, the same face twice.
//! (-40, the breaking deck; run by two heads, `neck.0` and `neck.1`: one of them enjoys it, and one of them cannot bear it. They were sold as a pair.)
//!
//! Whoever hangs at the dock is carried in between the ribs, and the ribs close. Whoever of the two is stronger that day is seen in the shafts: how fast they go, whether they stop, and
//! whether they go back.
//!
//! `out.0`: the rail: the empty frame, or whoever was only let down to the knees; `out.1`: the belt below, to the back: strips; `out.2`: a cup for a head that was wanted.
//! `in.1`: the chute from the hopper, over the ribs at +x.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::phrases::Hands;
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What, BEAT};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use over::Over;
use throat::Throat;

pub const MAKE: Make = Make {
    id: "shredder",
    name: "the twins",
    sort: Sort::Station,
    room: [5.4, 5.2, 5.8],
    options: &[
        Choice { id: "feet", name: "Feet first", about: "Eight centimetres a second. Stopped, and gone on with.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "head", name: "Head first", about: "The condition of one of the two for doing it at all.", takes: takes::BODY | takes::TRUNK | takes::HEAD },
        Choice { id: "knees", name: "To the knees", about: "And out again, and back on the Line.", takes: takes::BODY },
        Choice { id: "spare", name: "To the collar", about: "And there a claw takes the head.", takes: takes::BODY },
        Choice { id: "load", name: "Load", about: "What the belt brings.", takes: takes::LIMB | takes::CUBE | takes::LOAD },
    ],
    build,
    habit,
    score,
    view: [2.25, 0.0, 6.0, 8.2],
};
use Temper::*;
use Voice::{Head, Victim};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
/// Whatever begins with `glad.` is said by the one who enjoys it, with `sore.` by the other; the rest by whichever of them speaks first.
pub const LINES: &[Line] = &[
    l(Victim, "here", Any, "There's somebody in it. There's two. Good evening. Excuse me. Good evening!"),
    l(Victim, "here", Talks, "Are you sisters? You look like sisters. I worked for two sisters once."),
    l(Victim, "here", Pleads, "You on the right. You've got a kind face. Haven't you? You've both got it."),
    l(Victim, "here", Numb, "It's the same face. One gets the one or one gets the other."),
    l(Head, "pair", Fond, "Look what's come. Look, she's got all her buttons."),
    l(Head, "pair", Soft, "I'm not looking. Tell me when it's gone."),
    l(Head, "pair", Any, "We were talking. We'll just finish."),
    l(Victim, "over", Any, "They go inwards. I can see where they go inwards."),
    l(Victim, "over", Proud, "I'd be obliged if one of you would close her eyes."),
    l(Victim, "over", Fights, "I'm not going down there. I'll hold on. You'll have to come up and get me."),
    l(Head, "glad.begin", Fond, "Slowly, today. It's been all chairs since Tuesday."),
    l(Head, "glad.begin", Keen, "Toes, toes, toes."),
    l(Head, "sore.begin", Soft, "I'll be quick. It's all I can do for you, so I'll do that."),
    l(Head, "sore.begin", Soft, "Don't look down. Look at me. No, don't look at me either."),
    l(Victim, "taken", Any, "It's got, it's got my, oh it's warm"),
    l(Victim, "taken", Talks, "That was the left shoe. I'd just had that heeled."),
    l(Victim, "taken", Fights, "Let go! Let go, let go, one of you let go!"),
    l(Head, "sore.sorry", Soft, "Sorry. Sorry about her. I can hold it for a moment. Only for a moment."),
    l(Head, "sore.sorry", Soft, "I've got you. I've got you back as far as there. That's as far as it goes."),
    l(Head, "glad.look", Fond, "Up a bit. I want to see how far we are. Oh, that's pretty."),
    l(Head, "glad.look", Fond, "Look at me. At me. Not at her, she isn't doing anything."),
    l(Victim, "back", Any, "Thank you. Thank you. Up, yes. A bit more. Please, a bit more."),
    l(Victim, "back", Bargains, "If you both stop at once I could climb. Just both at once. Could you agree on that?"),
    l(Victim, "back", Numb, "You can go on. It's worse when you're nice."),
    l(Head, "glad.on", Fond, "You've had your turn. Forwards."),
    l(Head, "sore.on", Soft, "That's enough. Let her get it over. Please let her get it over."),
    l(Head, "wound", Any, "It's round my side. Back. No, both. One, two, back. And again."),
    l(Head, "glad.talk", Fond, "They always count. Listen, she's counting. What have you got to, dear?"),
    l(Head, "sore.talk", Soft, "Tell me something else. Tell me what you had in your kitchen."),
    l(Head, "pair.talk", Any, "As I was saying. The blue one. No, before the blue one."),
    l(Victim, "plead", Any, "You don't like this. I can see you don't. You could stop. You've got a whole side."),
    l(Victim, "plead", Pleads, "Not both of you. It can't be both of you. Which of you do I ask?"),
    l(Victim, "see", Any, "It comes out at the bottom. I can see me coming out at the bottom."),
    l(Victim, "see", Warns, "You, up there, the next one. Talk to the sad one. She stops. She does stop."),
    l(Victim, "last", Any, "Say something. One of you. You were talking all this time, say something."),
    l(Victim, "last", Proud, "You needn't be quiet on my account."),
    l(Head, "after", Fond, "Where was I? Yes. And then he said it wasn't even his umbrella."),
    l(Head, "after", Soft, "I didn't look. Did she say anything? I didn't look."),
    l(Victim, "held", Any, "What's that on my head? Why is it holding my head?"),
    l(Head, "collar", Fond, "Stop! That's the collar. That bit's wanted."),
    l(Head, "collar", Soft, "There. This is where we stop. I like it when we stop."),
    l(Victim, "saved", Any, "Is that me? That's my apron. That's my. That's all of my"),
    l(Victim, "saved", Numb, "So that's how long I was."),
    l(Head, "sore.condition", Soft, "Head first. Or I don't turn. She knows that. It's in writing."),
    l(Head, "sore.quick", Soft, "Breathe out. It's loud, and then it isn't."),
    l(Victim, "upside", Any, "You're both the right way up, now. No. No, I'm not. Quick, then. Quick."),
    l(Victim, "knees", Any, "How far? He said not all. He said only as far as. How far did he say?"),
    l(Victim, "knees", Bargains, "I can work sitting down. I've always said so. Leave me the thighs."),
    l(Victim, "less", Any, "I'm lighter. Can you feel it? I swing more."),
    l(Victim, "less", Numb, "Don't tell me. I'll look when I've got to something to look at."),
    l(Head, "told", Fond, "Now you go round once and tell them all about it. You will, won't you?"),
    l(Head, "told", Soft, "I had her stopped at the shin. I did. It was the other one who."),
    l(Victim, "head", Any, "Oh, there's two of you as well. Only heads. How do you do it? Is it hard?"),
    l(Victim, "cube", Any, "Again? I'm quite small enough. I'm quite small enough as it is."),
    l(Head, "cube", Any, "Somebody's wrapped this one. Never mind. One edge at a time."),
    l(Head, "load", Any, "Arm, arm, leg, bedstead. Nobody. It's restful, when it's nobody."),
    l(Head, "much", Any, "That's you. That's your side that's stuck. It's always your side."),
];

/// How high the two shafts lie, and how far each is from the middle; how far their hooks reach.
const AXIS: f32 = 1.55;
const APART: f32 = 0.42;
const REACH: f32 = 0.53;
/// Where the hooks of the one go in between those of the other: from there down there is no way back; so wide it is there, and so much wider for every metre up.
const NIP: f32 = 1.86;
const FOOT: f32 = 0.035;
const LEAN: f32 = 1.15;
/// How far in whoever is in it hangs, and the middle of the chamber they are pressed in.
const IN: f32 = 0.72;
const ROOM: f32 = 3.0;
/// The ribs: how high each pair sits on the spine, how wide it is, how deep.
const RIBS: [[f32; 3]; 6] = [[2.24, 0.62, 1.72], [2.60, 0.70, 1.82], [2.97, 0.75, 1.86], [3.35, 0.76, 1.86], [3.74, 0.72, 1.80], [4.12, 0.62, 1.66]];
const RIB: [[&str; 6]; 2] = [["rib0l", "rib1l", "rib2l", "rib3l", "rib4l", "rib5l"], ["rib0r", "rib1r", "rib2r", "rib3r", "rib4r", "rib5r"]];
const BACK: f32 = 2.02;
/// A point of a rib, 0 at the spine .. 1 its tip in front, from its joint. `side` 1 at +x.
fn rib(i: usize, side: f32, u: f32) -> Vec3 {
    let [_, wide, deep] = RIBS[i];
    let w = (u * 166.0f32).to_radians();
    Vec3::new(side * (w.sin().max(0.0).powf(0.8) * (wide - 0.10)), -0.24 * u * u + 0.07 * (u * std::f32::consts::PI).sin(), -(1.0 - w.cos()) * 0.5 * deep)
}
const STRIP: [&str; 9] = ["strip0", "strip1", "strip2", "strip3", "strip4", "strip5", "strip6", "strip7", "strip8"];
const BIT: [&str; 4] = ["bit0", "bit1", "bit2", "bit3"];

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let gum = if black { S::SINEW_DARK } else { S::SINEW };
    let cage = if black { S::STEEL } else { S::BRASS };
    // ---- the light first: from below, and a small one over the opening
    k.lamp([0.0, 0.95, 0.10], [1.0, 0.24, 0.07], 3.8);
    k.lamp([0.0, 1.16, 1.10], [1.0, 0.22, 0.05], 3.0);
    // ---- what it stands on, and the belt between
    over::belt(k);
    for x in [1.0f32, -1.0] {
        k.beam([x * 1.30, 0.11, -0.46], [x * 1.30, 0.11, 2.46], 0.34, 0.22, S::PLATE_DARK).band(F::Sides, 0.05, 0.10, S::HAZARD);
        for z in [0.60f32, 1.70] { k.beam([x * 0.42, 0.08, z], [x * 1.20, 0.08, z], 0.16, 0.14, S::IRON); }
        // legs behind, knees outwards
        k.gut(&[(Vec3::new(x * 1.42, 0.16, 2.24), 0.16), (Vec3::new(x * 1.58, 0.75, 2.16), 0.11), (Vec3::new(x * 1.36, 1.35, 1.98), 0.15), (Vec3::new(x * 0.98, 1.72, 1.86), 0.13)], 8, bone);
        k.gut(&[(Vec3::new(x * 1.46, 0.18, -0.26), 0.13), (Vec3::new(x * 1.64, 0.62, -0.12), 0.09), (Vec3::new(x * 1.60, 1.10, 0.10), 0.115), (Vec3::new(x * 1.36, 1.44, 0.36), 0.10)], 8, bone);
    }
    // ---- the box round the shafts
    for x in [1.0f32, -1.0] {
        k.cube([x * 1.0, 1.52, 1.12], [0.08, 1.14, 1.54], S::PLATE_DARK).panel(F::Sides, 0.06);
        k.beam([x * 1.0, 2.10, 0.36], [x * 1.0, 2.10, 1.90], 0.14, 0.10, if x > 0.0 { S::RUSTED } else { S::IRON });
        k.quad([Vec3::new(x * 0.98, 2.13, 0.38), Vec3::new(x * 0.90, 1.92, 0.38), Vec3::new(x * 0.90, 1.92, 1.86), Vec3::new(x * 0.98, 2.13, 1.86)], None, S::STEEL);
    }
    k.cube([0.0, 1.50, 1.93], [2.06, 1.18, 0.08], S::PLATE_DARK).panel(F::Sides, 0.08);
    // a comb in front, whose teeth stand up between the hooks; under it a shirt-front of plate, open below
    k.cube([0.0, 1.10, 0.055], [1.24, 0.24, 0.07], S::PLATE_DARK).band(F::Front, 0.0, 0.07, S::HAZARD);
    for i in 0..5 { let x = -0.44 + 0.22 * i as f32; k.taper([x, 1.20, 0.055], [0.11, 0.05], [x + 0.02 * (i as f32 - 2.0), 1.40 + 0.05 * ((i % 2) as f32), 0.055], [0.03, 0.03], S::STEEL); }
    for x in [1.0f32, -1.0] {
        for i in 0..4 { let z = 0.36 + 0.41 * i as f32; k.beam([x * 0.98, 1.20, z], [x * 0.24, 1.30, z], 0.035, 0.09, S::STEEL); }
        k.quad([Vec3::new(x * 0.60, 1.02, 0.10), Vec3::new(x * 0.38, 0.24, 0.02), Vec3::new(x * 0.38, 0.24, 1.7), Vec3::new(x * 0.60, 1.02, 1.8)], None, S::PLATE_RUST);
        k.beam([x * 0.60, 1.02, 0.08], [x * 0.38, 0.22, 0.02], 0.07, 0.06, S::IRON);
    }
    // ---- the shafts: eight discs of three hooks each, the one set between the other
    for (n, x) in [("shaft0", 1.0f32), ("shaft1", -1.0)] {
        k.part(n, [x * APART, AXIS, 0.0], |k| {
            let hook = k.cast(|k| {
                let one: [[f32; 2]; 8] = [[3.0, 0.23], [30.0, 0.235], [58.0, 0.265], [80.0, 0.33], [96.0, 0.42], [107.0, 0.50], [113.0, REACH], [117.0, 0.36]];
                let ring: Vec<[f32; 2]> = (0..3).flat_map(|t| one.into_iter().map(move |[a, r]| { let a = (a + t as f32 * 120.0).to_radians() * x; [a.cos() * r, a.sin() * r] })).collect();
                k.plate([0.0; 3], &ring, 0.075, S::BLADE);
            });
            k.tube([0.0, 0.0, 0.02], [0.0, 0.0, 1.88], 0.115, 6, S::IRON);
            for i in 0..6 {
                let z = 0.165 + 0.275 * i as f32 + if x < 0.0 { 0.1375 } else { 0.0 };
                k.put_at(&hook, [0.0, 0.0, z], [0.0, 0.0, i as f32 * -11.0 * x + if x < 0.0 { 55.0 } else { 0.0 }]);
                k.tube([0.0, 0.0, z + 0.03], [0.0, 0.0, z + 0.245], 0.19, 8, S::BLACK_IRON);
            }
            k.gear([0.0, 0.0, 1.80], [0.0, 0.0, 1.0], 0.34, 16, 0.05, 0.07, S::STEEL);
        });
        // its bearing in front, held out from the gear-box like a knuckle; its motor behind
        k.tube([x * APART, AXIS, -0.10], [x * APART, AXIS, 0.06], 0.155, 10, S::BLACK_IRON);
        k.tube([x * APART, AXIS, -0.13], [x * APART, AXIS, 0.02], 0.075, 6, S::STEEL);
        k.gut(&[(Vec3::new(x * 1.02, 1.30, -0.06), 0.105), (Vec3::new(x * 0.78, 1.36, -0.09), 0.070), (Vec3::new(x * 0.56, 1.48, -0.06), 0.085), (Vec3::new(x * APART, AXIS, -0.03), 0.10)], 8, bone);
        k.tube([x * 0.44, AXIS, 1.94], [x * 0.44, AXIS, 2.50], 0.32, 12, if x > 0.0 { S::PLATE_RUST } else { S::ENAMEL_GREEN });
        k.flange([x * 0.44, AXIS, 2.02], [0.0, 0.0, 1.0], 0.27, 8, S::IRON);
        k.tube([x * 0.44, AXIS, 2.46], [x * 0.44, AXIS, 2.56], 0.20, 8, S::BLACK_IRON);
        k.stand([x * 0.60, 0.0, 2.24], [0.34, 1.26, 0.40], S::BLACK_IRON);
    }
    // ---- two gear-boxes, off two different things; and on each a head, looking out
    for (i, x) in [1.0f32, -1.0].into_iter().enumerate() {
        let m = if i == 0 { S::ENAMEL_GREEN } else { S::PLATE_RUST };
        k.taper([x * 1.24, 0.22, 0.02], [0.62, 0.66], [x * 1.23, 1.30, 0.03], [0.50, 0.58], m).panel(F::Sides, 0.05).vents(F::Front, [0.14, 0.66], [0.28, 0.03], [0.0, 0.07], [1, 5], [8, 7, 7, 255]);
        k.taper([x * 1.23, 1.30, 0.03], [0.54, 0.62], [x * 1.23, 1.38, 0.03], [0.36, 0.40], S::BLACK_IRON);
        k.rivets([x * 1.23 - 0.22, 1.27, -0.27], [x * 1.23 + 0.22, 1.27, -0.27], [0.0, 0.0, -1.0], 5, 0.018, S::STEEL);
        k.part(["twin0", "twin1"][i], [x * 1.23, 1.38, -0.02], |k| {
            k.lathe([0.0, -0.02, 0.0], [0.0, 1.0, 0.0], &[[0.20, 0.0], [0.20, 0.035], [0.13, 0.06], [0.10, 0.10]], 10, S::BLACK_IRON);
            throat::throat_in(k, i, [0.0, 0.245, 0.0], true, s.house);
            // half a cage behind it: nobody is to say that they were not safe
            for a in [-62.0f32, 0.0, 62.0] {
                let (sn, c) = a.to_radians().sin_cos();
                k.gut(&[(Vec3::new(sn * 0.16, 0.04, c * 0.16), 0.014), (Vec3::new(sn * 0.31, 0.26, c * 0.31), 0.013), (Vec3::new(sn * 0.32, 0.54, c * 0.30), 0.012), (Vec3::new(sn * 0.20, 0.74, c * 0.16), 0.011), (Vec3::new(0.0, 0.79, 0.0), 0.011)], 5, cage);
            }
            k.lathe([0.0, 0.775, 0.0], [0.0, 1.0, 0.0], &[[0.035, 0.0], [0.045, 0.02], [0.015, 0.05]], 7, cage);
        });
    }
    // ---- the spine
    k.stand([0.0, 0.0, 2.36], [0.62, 0.50, 0.42], S::PLATE_DARK);
    k.spine(&[[0.0, 0.46, 2.36], [0.0, 1.5, 2.30], [0.0, 2.6, 2.20], [0.0, 3.7, 2.16], [0.0, 4.6, 2.02], [0.0, 5.10, 1.66], [0.0, 5.34, 1.20]], [0.0, 0.2, 1.0], 0.42, 0.25, bone);
    for x in [1.0f32, -1.0] {
        k.hose_still(&[[x * 0.24, 0.5, 2.42], [x * 0.30, 1.6, 2.52], [x * 0.22, 2.8, 2.42], [x * 0.24, 3.9, 2.34], [x * 0.10, 4.7, 2.14]], 0.055, S::HOSE);
        // two horns, that hold the girders
        k.gut(&[(Vec3::new(x * 0.06, 4.72, 1.96), 0.15), (Vec3::new(x * 0.46, 5.14, 1.70), 0.12), (Vec3::new(x * 0.86, 5.42, 1.34), 0.10), (Vec3::new(x * over::SIDE, 5.56, 1.00), 0.09)], 8, bone);
        k.tendons([x * 0.05, 4.2, 2.06], [x * 0.40, 5.02, 1.72], [x * 0.84, 5.36, 1.32], 3, 0.022, gum);
    }
    k.cage_lamp([0.34, 5.02, 1.40], [0.0, -1.0, -0.2], 0.10, S::LAMP_AMBER, [1.0, 0.62, 0.24], 3.2);
    // ---- hips: two wings of bone, from the spine round to the gear-boxes, and what is slung between them
    for x in [1.0f32, -1.0] {
        let wing = [(Vec3::new(x * 0.10, 1.96, 2.14), 0.17), (Vec3::new(x * 0.58, 2.24, 2.02), 0.145), (Vec3::new(x * 1.16, 2.36, 1.68), 0.130), (Vec3::new(x * 1.52, 2.16, 1.16), 0.125), (Vec3::new(x * 1.52, 1.76, 0.70), 0.130), (Vec3::new(x * 1.38, 1.46, 0.34), 0.115)];
        k.gut(&wing, 8, bone);
        let edge = [Vec3::new(x * 0.10, 1.86, 1.98), Vec3::new(x * 0.60, 2.02, 1.90), Vec3::new(x * 1.02, 2.06, 1.60), Vec3::new(x * 1.04, 2.06, 1.06), Vec3::new(x * 1.04, 1.70, 0.62)];
        for i in 0..4 { k.quad([wing[i].0, edge[i], edge[i + 1], wing[i + 1].0], None, if i == 2 && s.variant == 1 { S::PLATE_RUST } else { bone }); }
        k.hose_still(&[[x * 1.34, 1.60, 0.90], [x * 1.30, 1.02, 0.50], [x * 1.00, 0.62, 0.30], [x * 0.76, 0.80, 0.18], [x * 0.70, 1.06, 0.30]], 0.062, S::HOSE);
        k.hose_still(&[[x * 1.04, 1.30, 1.20], [x * 0.92, 0.80, 0.80], [x * 0.64, 0.52, 0.60], [x * 0.52, 0.70, 0.90]], 0.050, if black { S::HOSE } else { S::GULLET });
    }
    // in the black house there is a red light behind the breastbone
    if black { for x in [0.42f32, -0.42] { k.tube([x, 2.45, 2.52], [x, 4.10, 2.44], 0.028, 6, S::LAMP_RED); for y in [2.40f32, 4.14] { k.beam([x, y, 2.50 - (y - 2.4) * 0.045], [x * 0.3, y, 2.24], 0.05, 0.05, S::IRON); } } k.lamp([0.0, 3.30, 2.60], [1.0, 0.16, 0.08], 4.6); }
    // ---- the ribs
    for (h, x) in [1.0f32, -1.0].into_iter().enumerate() {
        for i in 0..6 {
            k.part(RIB[1 - h][i], [x * 0.10, RIBS[i][0], BACK], |k| {
                k.tube([0.0, -0.10, 0.0], [0.0, 0.10, 0.0], 0.060, 7, S::STEEL);
                let line: Vec<(Vec3, f32)> = (0..9).map(|n| { let u = n as f32 / 8.0; (rib(i, x, u), 0.086 * (1.0 - 0.42 * u) * if n == 8 { 0.30 } else { 1.0 }) }).collect();
                k.gut(&line, 7, bone);
                // a string along the inside, that draws it shut
                let line: Vec<(Vec3, f32)> = (1..7).map(|n| { let u = n as f32 / 8.0; let p = rib(i, x, u); (p + Vec3::new(-x * 0.070, -0.04, 0.02), if n == 1 || n == 6 { 0.010 } else { 0.024 }) }).collect();
                k.gut(&line, 5, gum);
                // (these have been held on to: they are bright there)
                if i == 2 || i == 3 { let (a, b) = (rib(i, x, 0.66), rib(i, x, 0.80)); k.tube(a.into(), b.into(), 0.066, 7, S::ROD); }
            });
        }
    }
    // ---- what comes out between the teeth below
    for (i, n) in STRIP.into_iter().enumerate() {
        let m = [S::SHELL, S::SINEW, S::SHELL, S::STEEL, S::HIDE, S::SHELL, S::NEST, S::RUBBER, S::SHELL][i];
        let (x, z) = (-0.36 + 0.09 * i as f32, if i % 2 == 0 { 0.16 } else { 0.26 });
        k.beam([x, 1.03, 0.07], [x, 1.03, z + 0.02], 0.022, 0.022, S::IRON);
        k.part(n, [x, 1.02, z], |k| {
            let w = 0.028 + 0.010 * (i % 4) as f32;
            let mut p = Vec3::ZERO;
            for q in 0..5 {
                let b = p + Vec3::new(k.dice.range(-0.035, 0.035), -0.155, k.dice.range(-0.05, 0.05));
                let (v, u) = (w * (1.0 - 0.12 * q as f32), w * (1.0 - 0.12 * (q + 1) as f32));
                k.quad([p + Vec3::new(-v, 0.0, 0.0), b + Vec3::new(-u, 0.0, 0.0), b + Vec3::new(u, 0.0, 0.0), p + Vec3::new(v, 0.0, 0.0)], None, m);
                p = b;
            }
        });
    }
    // ---- loads, as they come: something of a chair, something of somebody nobody knew
    for (i, n) in BIT.into_iter().enumerate() {
        k.part(n, [0.0, 0.40, 2.30], |k| {
            let d: [f32; 3] = [k.dice.range(-30.0, 30.0), k.dice.range(0.0, 180.0), k.dice.range(-30.0, 30.0)];
            k.cube_r([0.0; 3], [0.34, 0.16, 0.24], d, [S::IRON, S::SHELL, S::PLATE_RUST, S::WARNING][i]);
            k.cube_r([0.08, 0.06, 0.05], [0.22, 0.09, 0.30], [20.0, 40.0, 0.0], [S::SHELL, S::RUBBER, S::SHELL, S::IRON][i]);
            k.gut(&[(Vec3::new(-0.10, 0.0, 0.0), 0.040), (Vec3::new(-0.24, 0.10, 0.06), 0.032), (Vec3::new(-0.40, 0.04, 0.02), 0.036), (Vec3::new(-0.48, -0.06, 0.0), 0.016)], 6, [S::SHELL, S::SHELL, S::HOSE, S::SHELL][i]);
            k.gut(&[(Vec3::new(0.10, 0.02, -0.05), 0.016), (Vec3::new(0.26, 0.10, -0.12), 0.013), (Vec3::new(0.30, -0.08, -0.16), 0.008)], 4, S::NEST);
        });
    }
    // ---- the chute from the hopper, and the post that holds it
    let (t, f) = (Vec3::new(2.40, 4.72, 1.02), Vec3::new(0.98, 4.22, 0.98));
    k.quad([t + Vec3::new(0.0, 0.0, 0.42), t - Vec3::new(0.0, 0.0, 0.42), f - Vec3::new(0.0, 0.0, 0.36), f + Vec3::new(0.0, 0.0, 0.36)], None, S::STEEL);
    for z in [-1.0f32, 1.0] { k.quad([t + Vec3::new(0.0, 0.32, 0.42 * z), t + Vec3::new(0.0, 0.0, 0.42 * z), f + Vec3::new(0.0, 0.0, 0.36 * z), f + Vec3::new(0.0, 0.24, 0.36 * z)], None, S::PLATE_RUST); k.beam((t + Vec3::new(0.0, 0.32, 0.42 * z)).into(), (f + Vec3::new(0.0, 0.24, 0.36 * z)).into(), 0.05, 0.05, S::IRON); }
    k.gut(&[(Vec3::new(1.46, 2.20, 1.26), 0.14), (Vec3::new(1.94, 2.70, 1.40), 0.115), (Vec3::new(2.22, 3.50, 1.36), 0.10), (Vec3::new(2.10, 4.20, 1.16), 0.09), (Vec3::new(1.80, 4.48, 1.02), 0.08)], 7, bone);
    k.tendons([1.56, 2.30, 1.30], [2.18, 3.4, 1.34], [2.04, 4.2, 1.16], 2, 0.026, gum);
    // ---- a cup at the side, for a head that somebody has asked for
    k.gut(&[(Vec3::new(-1.12, 1.70, 1.90), 0.09), (Vec3::new(-1.46, 1.94, 1.86), 0.07), (Vec3::new(-1.55, 2.36, 1.62), 0.055)], 7, bone);
    k.lathe([-1.55, 2.32, 1.60], [0.0, 1.0, 0.0], &[[0.05, 0.0], [0.09, 0.06], [0.13, 0.16], [0.10, 0.20]], 10, cage);
    k.socket("out.2", [-1.55, 2.53, 1.60], [0.0, 0.0, 1.0]);
    // ---- the claw: it turns people over, and takes what is wanted
    k.bare = true;
    let a = k.arm("claw", [-0.30, 4.86, 1.66], [180.0, 0.0, 0.0], Size { upper: 1.40, fore: 1.34, heft: 0.17 }, Look::Bone, Tool::Claw(4, 0.34));
    k.at_home(a, [-0.95, 1.30, -0.05], [0.12, 1.0, 0.1]);
    k.bare = false;
    k.stand([-0.30, 4.80, 1.66], [0.40, 0.30, 0.36], S::BLACK_IRON);
    match s.variant {
        1 => { k.beam([1.62, 0.22, -0.30], [1.30, 1.28, -0.31], 0.10, 0.05, S::WARNING); k.cube_r([-0.62, 2.12, 0.34], [0.34, 0.16, 0.05], [0.0, 0.0, 8.0], S::STEEL); }
        2 => { k.cube_r([-1.20, 0.80, -0.32], [0.40, 0.26, 0.03], [0.0, 0.0, -5.0], S::BRASS).sign(F::Front, "2 FOR 1", 1, 0x2A1A0A); }
        _ => { k.cube_r([1.22, 0.86, -0.315], [0.36, 0.20, 0.03], [0.0, 0.0, 3.0], S::ENAMEL).sign(F::Front, "PAIR", 1, 0x8A1C14); }
    }
    k.block([1.30, 0.0, 0.95], [0.72, 2.1, 2.9]);
    k.block([-1.30, 0.0, 0.95], [0.72, 2.1, 2.9]);
    k.block([0.0, 0.0, 1.0], [1.9, 2.0, 2.2]);
    k.socket("in.1", [2.40, 4.76, 1.02], [-0.94, -0.33, 0.0]);
    over::build(k, IN - dock::DOCK[2]);
    dock::build(k, s);
}

fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// Which way to turn about the upright, to look there from here, in degrees.
fn towards(from: Vec3, to: Vec3) -> f32 {
    (-(to.x - from.x)).atan2(-(to.z - from.z)).to_degrees()
}
const TWIN: [P3; 2] = [[1.23, 1.9, -0.02], [-1.23, 1.9, -0.02]];

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    let c = n.t.unwrap_or(n.run);
    for i in 0..2 { throat::alive(rig, p, n, i); }
    // who of the two is glad of it today
    let glad = (n.heads[1].glad > n.heads[0].glad) as usize;
    let near = since(n.clocks.near, 0.30, 1.4);
    // ---- one shaft turns alone, and the other holds it; then the other; and then both a little backwards, to clear their teeth
    let every = BEAT * 12.0;
    let u = (c / every).rem_euclid(1.0);
    let bite = |a: f32| { let x = (u - a) / 0.07; if (0.0..1.0).contains(&x) { (x * std::f32::consts::PI).sin() } else { 0.0 } };
    let a = [360.0 * soft((u - 0.02) / 0.40) - 26.0 * bite(0.90), 240.0 * soft((u - 0.46) / 0.36) - 26.0 * bite(0.915)];
    // for you: hers comes round to you, and stops with a hook held out; the other's goes back
    for i in 0..2 {
        let own = [1.0f32, -1.0][i];
        let you = if i == glad { 118.0 } else { -74.0 } * near;
        p.turn(rig.bone(["shaft0", "shaft1"][i]), Vec3::Z, own * (a[i] + you));
    }
    // ---- the ribs breathe, a third open; for you they open altogether
    for (h, x) in [(1usize, 1.0f32), (0, -1.0)] {
        for i in 0..6 {
            let f = i as f32;
            let air = (c * std::f32::consts::TAU / (BEAT * 4.0) - f * 0.45).sin();
            let deg = 24.0 + 7.0 * air + 4.0 * stir(c * 0.3, s ^ (i as u64 + 40 * h as u64)) + near * (40.0 - 5.0 * (f - 2.5).abs());
            p.turn(rig.bone(RIB[h][i]), Vec3::Y, -x * deg);
        }
    }
    // ---- they talk without looking at one another; now and then one does look. When you come near both do, at you
    for i in 0..2 {
        let b = rig.bone(["twin0", "twin1"][i]);
        let away = [1.0f32, -1.0][i];
        let glance = soft((stir(c * 0.21 + i as f32 * 3.0, s ^ (70 + i as u64)) - 0.45) * 5.0);
        let idle = away * -7.0 + stir(c * 0.17, s ^ (80 + i as u64)) * 12.0 + away * 62.0 * glance;
        let you = n.eyes.map_or(0.0, |e| towards(TWIN[i].into(), e)).clamp(-80.0, 80.0);
        let no = if i != glad && n.clocks.near > 0.4 { (n.clocks.near * 6.4).sin() * 17.0 * (-(n.clocks.near - 0.4) * 0.8).exp() } else { 0.0 };
        p.turn(b, Vec3::X, near * if i == glad { -17.0 } else { 9.0 });
        p.turn(b, Vec3::Y, idle * (1.0 - near) + (you + no) * near);
    }
    p.lamp[0] *= 0.80 + 0.20 * stir(n.clock * 2.1, s ^ 3);
    p.lamp[1] *= 0.75 + 0.25 * stir(n.clock * 1.4, s ^ 4);
    p.lamp[2] *= if stir(n.clock * 5.0, s ^ 5) > 0.88 { 0.4 } else { 1.0 };
    if n.t.is_none() { for b in STRIP.into_iter().chain(BIT) { p.grow[rig.bone(b) as usize] = Vec3::splat(GONE); } }
    over::belt_runs(rig, p, c);
    dock::habit(rig, p, n);
}

/// The two of them while somebody is in it: which is the one who likes it, and who has the upper hand today.
struct Twins {
    shaft: [Id; 2],
    seat: [Id; 2],
    glad: usize,
    /// what each shaft does just now, turns a second
    v: [f32; 2],
}
impl Twins {
    fn of(s: &mut Score, rig: &Rig, j: &Job) -> Twins {
        let b = |n: &str| rig.bone(n);
        let t = Twins { shaft: [b("shaft0"), b("shaft1")], seat: [b("twin0"), b("twin1")], glad: if j.mind.there { (j.place & 1) as usize } else { (j.seed >> 7 & 1) as usize }, v: [0.0; 2] };
        for i in 0..2 { s.mine(t.shaft[i]); s.mine(t.seat[i]); }
        t
    }
    fn sore(&self) -> usize {
        1 - self.glad
    }
    /// So fast from then on, hers and hers: forwards is inwards.
    fn turns(&mut self, s: &mut Score, t: f32, long: f32, v: [f32; 2]) {
        for i in 0..2 {
            if (self.v[i] - v[i]).abs() < 1e-3 { continue; }
            s.spin(self.shaft[i], Vec3::Z, t, long, v[i] * [1.0, -1.0][i]);
            self.v[i] = v[i];
        }
    }
    /// The one looks at whatever that is; the other looks out, where there is nobody.
    fn looks(&self, s: &mut Score, who: usize, t: f32, to: Option<Spot>) {
        s.heeds(self.seat[who], t, 0.9, to, 156.0, 6.0);
    }
}
/// Whoever is in it: how high, how they are turned, and what they hold on to.
struct Prey {
    k: f32,
    has: u8,
    y: f32,
    yaw: f32,
    down: bool,
    t: f32,
    hands: [Option<f32>; 2],
    /// ribs that have closed, by how many degrees they are off
    shut: f32,
    n: i32,
}
impl Prey {
    fn turn(&self, tilt: f32) -> Quat {
        Quat::from_rotation_y(self.yaw.to_radians()) * Quat::from_rotation_z(tilt.to_radians()) * if self.down { Quat::from_rotation_x(-std::f32::consts::PI) } else { Quat::IDENTITY }
    }
    fn low(&self) -> f32 {
        if self.down { self.y - 0.88 * self.k } else { self.y - if self.has & (Part::LegL.bit() | Part::LegR.bit()) != 0 { 0.772 } else { 0.10 } * self.k }
    }
    fn top(&self) -> f32 {
        if self.down { self.y + 0.79 * self.k } else { self.y + if self.has & Part::Head.bit() != 0 { 0.88 } else { 0.46 } * self.k }
    }
    fn shoulder(&self) -> f32 {
        self.y + if self.down { -0.38 } else { 0.38 } * self.k
    }
    fn between(&self, s: &mut Score, t: f32) {
        s.chamber(0, t, Spot::at([0.0, ROOM, IN]), Quat::IDENTITY, [0.27 * self.k, 3.6, 1.4]);
        s.wall(0, 0, t, 0.01, FOOT, Ease::Line);
        // (what is through hangs down in ribbons, and lies on the belt)
        s.wall(0, 1, t, 0.01, ROOM - 0.24, Ease::Line);
        s.rolls(0, NIP - ROOM, LEAN, 0.062);
    }
    /// They go down by so much at such a pace, a hook at a time; or up again, and what has been taken stays taken.
    #[allow(clippy::too_many_arguments)]
    fn goes(&mut self, s: &mut Score, rig: &Rig, j: &Job, out: &mut Strips, by: f32, pace: f32, held: bool) {
        let mut left = by.abs();
        while left > 0.002 {
            let one = s.dice.range(0.07, 0.15).min(left);
            left -= one;
            let secs = one / pace * s.dice.range(0.8, 1.25);
            self.y -= one * by.signum();
            self.n += 1;
            let tilt = s.dice.range(-6.0, 6.0) * if by > 0.0 { 1.0 } else { 0.4 };
            if !held {
                let e = if by > 0.0 { *s.dice.pick(&[Ease::Line, Ease::In, Ease::Notch(2), Ease::Oil]) } else { Ease::Oil };
                let x = s.dice.range(-0.025, 0.025);
                s.seat(0, self.t, secs, Spot::at([x, self.y, IN]), self.turn(tilt), e);
                if self.n % 3 == 1 { self.climbs(s, rig, self.t, j); }
            }
            let at = Spot::at([s.dice.range(-0.14, 0.14), 1.98, IN - 0.30]);
            if by > 0.0 && self.low() < 2.0 {
                s.fx(self.t + secs * 0.2, secs * 0.7, Fx::Shards, at, [0.0, 0.9, -0.8], 1.1);
                if s.dice.chance(0.45) { s.fx(self.t + secs * 0.4, 0.3, Fx::Sparks, at, [s.dice.clone().range(-0.6, 0.6), 0.9, -0.6], 0.6); }
                if s.dice.chance(0.55) { s.fx(self.t + secs * 0.5, 0.8, Fx::Oil, at.off([0.0, -0.2, -0.2]), [0.0, -0.6, -0.5], 1.1); }
                s.cue(self.t + secs * 0.5, What::Hurt(0.22));
                if s.dice.chance(0.5) { s.sound(self.t + secs * 0.5, "arm.mill.take", at, 0.6, s.dice.clone().range(0.8, 1.2)); }
                out.fed(s, rig, self.t + secs * 0.6, one);
            }
            self.t += secs;
        }
    }
    /// Their hands go to the ribs: the ones that are bright from it. When that is too high up they let go, and take the next.
    fn climbs(&mut self, s: &mut Score, rig: &Rig, t: f32, j: &Job) {
        if !j.awake { return; }
        let y = self.shoulder();
        for (i, (w, p)) in [(J::WristL, Part::ArmL), (J::WristR, Part::ArmR)].into_iter().enumerate() {
            if self.has & p.bit() == 0 { continue; }
            if self.hands[i].is_some_and(|h| (h - y).abs() < 0.41 * self.k) && y > 2.2 { continue; }
            if let Some(at) = s.pinned(0, w).filter(|_| self.hands[i].is_some()) { s.pin(0, w, t, 0.10, at, 0.0, Ease::Out); s.sound(t, "arm.mill.slip", at, 0.25, 1.5); }
            self.hands[i] = None;
            if y < 2.0 || !s.dice.chance(0.5 + 0.5 * j.fight) { continue; }
            let left = (i == 0) == (self.yaw.to_radians().cos() >= 0.0);
            // the rib that is a little above their shoulder
            let want = y + s.dice.range(0.08, 0.34) * self.k;
            let q = (0..6).min_by(|a, b| (RIBS[*a][0] - 0.08 - want).abs().total_cmp(&(RIBS[*b][0] - 0.08 - want).abs())).unwrap_or(2);
            let x = if left { -1.0 } else { 1.0 };
            let u = s.dice.range(0.70, 0.80);
            let at = Spot::On(rig.bone(RIB[if left { 0 } else { 1 }][q]), rib(q, x, u) + Vec3::new(-x * 0.03, 0.03, 0.0));
            let secs = s.dice.range(0.18, 0.42);
            s.pin(0, w, t + 0.12 + 0.1 * i as f32, secs, at, 0.88, *s.dice.clone().pick(&[Ease::Snap, Ease::Out, Ease::Soft]));
            s.sound(t + 0.12 + secs, "arm.mill.tap", at, 0.3, 1.3);
            self.hands[i] = Some(RIBS[q][0]);
        }
    }
    fn lets_all_go(&mut self, s: &mut Score, t: f32) {
        for w in [J::WristL, J::WristR] { if let Some(at) = s.pinned(0, w) { s.pin(0, w, t, 0.3, at, 0.0, Ease::Out); } }
        self.hands = [None; 2];
    }
}
/// What comes out below: strips that grow out of the comb, hang, and fall; in one curtain, or by handfuls.
struct Strips {
    b: [Id; 9],
    free: [f32; 9],
    owed: f32,
    curtain: bool,
}
impl Strips {
    fn of(s: &mut Score, rig: &Rig) -> Strips {
        let b = STRIP.map(|n| rig.bone(n));
        for q in b { s.set(q, Dof::Size, -1.0); }
        for n in BIT { s.set(rig.bone(n), Dof::Size, -1.0); }
        Strips { b, free: [0.0; 9], owed: 0.0, curtain: s.dice.chance(0.5) }
    }
    /// So much has gone in.
    fn fed(&mut self, s: &mut Score, rig: &Rig, t: f32, by: f32) {
        self.owed += by * 15.0;
        if !self.curtain && self.owed < 3.0 { return; }
        while self.owed >= 1.0 {
            self.owed -= 1.0;
            let i = s.dice.below(9) as usize;
            let Some(i) = (0..9).map(|n| (i + n) % 9).find(|n| self.free[*n] <= t) else { return };
            let q = t + s.dice.range(0.0, 0.5);
            let hangs = s.dice.range(0.7, 1.9);
            let grow = s.dice.range(-0.15, 0.45);
            let b = self.b[i];
            for (d, v) in [(Dof::Y, 0.0), (Dof::Z, 0.0), (Dof::RX, 0.0), (Dof::Long, -0.96)] { s.go(b, d, q - 0.03, 0.01, v, Ease::Line); }
            s.go(b, Dof::Size, q - 0.01, 0.01, 0.0, Ease::Line);
            s.go(b, Dof::Long, q, hangs, grow, Ease::Out);
            let turn = s.dice.range(-50.0, 50.0);
            s.go(b, Dof::RY, q - 0.02, hangs, turn, Ease::Line);
            let e = q + hangs;
            s.go(b, Dof::Y, e, 0.40, -0.80, Ease::Drop);
            s.go(b, Dof::RX, e + 0.15, 0.30, 78.0, Ease::In);
            s.go(b, Dof::Z, e + 0.45, 2.2, 2.2 * over::BELT, Ease::Line);
            s.go(b, Dof::Size, e + 2.6, 0.05, -1.0, Ease::Line);
            if i % 3 == 0 { s.sound(e + 0.4, "arm.mill.stripfall", Spot::On(b, Vec3::ZERO), 0.35, s.dice.clone().range(0.8, 1.3)); }
            self.free[i] = e + 2.8;
            let _ = rig;
        }
    }
}
/// The ribs go to so many degrees open, one after another; `t` is when the first begins. Says when the last is there.
fn ribs_to(s: &mut Score, rig: &Rig, t: f32, deg: f32, one: f32, quick: bool) -> f32 {
    let mut order: Vec<(usize, usize)> = (0..6).flat_map(|i| [(0, i), (1, i)]).collect();
    match s.dice.below(3) { 0 => {} 1 => order.reverse(), _ => order.sort_by_key(|q| (q.1 as i32 - 2).abs()) }
    let mut t = t;
    let mut end = t;
    for (n, (h, i)) in order.into_iter().enumerate() {
        let x = [-1.0f32, 1.0][h];
        let v = deg + s.dice.range(-4.0, 4.0);
        let e = if quick { Ease::Hit } else { *s.dice.pick(&[Ease::Soft, Ease::Oil, Ease::Snap]) };
        end = s.go(rig.bone(RIB[h][i]), Dof::RY, t, one * 2.6, -x * v, e);
        if n % 3 == 0 { s.sound(end, "arm.mill.clamp", Spot::On(rig.bone(RIB[h][i]), Vec3::ZERO), 0.35, 0.8 + 0.06 * n as f32); }
        t += one * s.dice.range(0.35, 0.8);
    }
    end
}
fn no_frame(s: &mut Score, d: &dock::Dock) {
    s.set(d.frame, Dof::Size, -1.0);
}
fn frame_leaves(s: &mut Score, d: &dock::Dock, o: &Over, t: f32) -> f32 {
    let t = d.lowers(s, t, 1.2, 0.0);
    let t = o.carries(s, t + 0.1, 1.8, 0.0, Ease::Oil);
    d.sends_off(s, t + 0.1)
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = dock::Dock::of(rig);
    let o = Over::of(rig);
    let mut w = Twins::of(&mut s, rig, j);
    let mut out = Strips::of(&mut s, rig);
    for r in RIB.into_iter().flatten() { s.mine(rig.bone(r)); }
    for (h, x) in [(0usize, -1.0f32), (1, 1.0)] { for r in RIB[h] { s.set(rig.bone(r), Dof::RY, -x * 24.0); } }
    let torso = j.has & Part::Torso.bit() != 0;
    if j.option == 4 || !torso && j.has & Part::Head.bit() == 0 { no_frame(&mut s, &d); loads(&mut s, rig, j, &mut w, &mut out); return s.done(); }
    if !torso { no_frame(&mut s, &d); only_a_head(&mut s, rig, j, &mut w, &mut out); return s.done(); }
    let k = j.tall / 1.65;
    // ---- they come; it opens for them; and both of them stop talking for a moment
    let t = d.comes(&mut s, rig, j);
    let (g, r) = (w.glad, w.sore());
    let q = t * s.dice.range(0.15, 0.40);
    ribs_to(&mut s, rig, q, 62.0, 0.20, false);
    let face = Spot::limb(J::Face, [0.0; 3]);
    w.looks(&mut s, g, q, Some(face));
    w.looks(&mut s, r, q + 0.4, Some(face));
    let q2 = t + s.dice.range(0.2, 1.4);
    w.looks(&mut s, r, q2, None);
    s.sees(0, 0.5, Some(Spot::On(w.seat[g], Vec3::new(0.0, 0.5, 0.0))));
    if j.awake { let q = s.dice.range(0.4, 0.8); s.say(t * q, Voice::Victim, "here"); }
    w.turns(&mut s, t * 0.5, 1.2, [0.10, 0.10]);
    s.hum(t * 0.5, s.long.max(t), "arm.on.mill.shafts", Spot::at([0.0, AXIS, 0.6]), 0.35, 0.8);
    s.say(t + 0.1, Voice::Head, "pair");
    let wait = 0.2 + j.cruel * s.dice.range(0.3, 1.8);
    let secs = s.dice.range(1.6, 2.2) + 0.6 * j.cruel;
    let e = *s.dice.pick(&[Ease::Oil, Ease::Soft, Ease::Notch(2)]);
    let t = o.carries(&mut s, t + wait, secs, IN - dock::DOCK[2], e);
    let deg = s.dice.range(3.0, 6.0);
    d.sways(&mut s, t, deg);
    // ---- and it closes round them, rib by rib
    let one = 0.20 - 0.07 * (1.0 - j.cruel);
    let shut = s.dice.range(2.0, 7.0);
    let t = ribs_to(&mut s, rig, t - 0.1, shut, one, j.cruel < 0.4);
    s.cue(t, What::Dread(0.5));
    let mut p = Prey { k, has: j.has, y: dock::RAIL - super::hanger::SEAT - (k - 1.0) * 0.26, yaw: 0.0, down: false, t, hands: [None; 2], shut, n: 0 };
    let _ = p.shut;
    let base = [0.17 - 0.115 * j.cruel, 1.0][(j.option == 1) as usize];
    match j.option {
        1 => head(&mut s, rig, j, &d, &o, &mut w, &mut out, &mut p),
        2 => knees(&mut s, rig, j, &d, &o, &mut w, &mut out, &mut p),
        n => feet(&mut s, rig, j, &d, &o, &mut w, &mut out, &mut p, base, n == 3),
    }
    s.done()
}

/// They hang over it, the soles of their feet a hand's breadth over the hooks; and the two talk it over.
fn over_it(s: &mut Score, j: &Job, d: &dock::Dock, w: &mut Twins, p: &mut Prey, gap: f32) -> f32 {
    let by = (p.low() - (NIP + 0.24 + gap)).max(0.0);
    let secs = 0.9 + 0.7 * j.cruel;
    if by > 0.02 { p.t = d.lowers(s, p.t + 0.1, secs, by); p.y -= by; }
    if j.awake { s.say(p.t - 0.3, Voice::Victim, "over"); }
    s.sees(0, p.t - 0.2, Some(Spot::at([0.0, AXIS, IN - 0.3])));
    let (g, r) = (w.glad, w.sore());
    // (whoever is stronger today: so fast they go)
    let v = 0.14 + 0.16 * (1.0 - j.cruel);
    let mut one = [v; 2];
    one[r] *= 0.75;
    w.turns(s, p.t, 1.5, one);
    s.say(p.t + 0.7, Voice::Head, if j.cruel > 0.5 { "glad.begin" } else { "sore.begin" });
    let wait = 0.6 + s.dice.range(0.8, 2.4) * j.cruel;
    p.t += wait;
    w.looks(s, g, p.t, Some(Spot::limb(J::Face, [0.0; 3])));
    by
}

/// Feet first, all of them; or as far as the collar.
#[allow(clippy::too_many_arguments)]
fn feet(s: &mut Score, rig: &Rig, j: &Job, d: &dock::Dock, o: &Over, w: &mut Twins, out: &mut Strips, p: &mut Prey, pace: f32, spare: bool) {
    let (g, r) = (w.glad, w.sore());
    over_it(s, j, d, w, p, 0.06);
    let m = Hands::new(j.cruel, 0.3, 0.9);
    // ---- if the head is wanted, the claw has it already: from above, by the crown, as one holds a hat
    let mut claw = s.hand_at(rig.arm("claw"), (p.t - 3.0).max(0.5));
    let has_head = j.has & Part::Head.bit() != 0;
    let crown = Spot::limb(J::Head, [0.0, 0.15 * p.k, 0.02]);
    let g_head = (spare && has_head).then(|| s.thing(Spot::Limb(J::Neck, Vec3::ZERO), Quat::IDENTITY));
    if spare && has_head {
        s.point(&claw, Way::DOWN, 0.6);
        s.open(&claw, 1.0, 0.4, Ease::Out);
        s.comes_near(&mut claw, &m, crown, Vec3::Y, 0.26);
        s.grips(&mut claw, &m, crown);
        p.t = p.t.max(claw.t + 0.2);
        if j.awake { s.say(claw.t + 0.1, Voice::Victim, "held"); }
    }
    // ---- the frame lets go: feet, and then hands; for a moment they stand on nothing and hold on to the ribs
    let t = p.t;
    p.between(s, t - 0.3);
    s.seat(0, t - 0.05, 0.05, Spot::at([0.0, p.y, IN]), p.turn(0.0), Ease::Line);
    let first = s.dice.below(2);
    for (n, i) in [first, 1 - first].into_iter().enumerate() {
        let (a, h) = ([J::AnkleL, J::AnkleR][i], [J::WristL, J::WristR][i]);
        let q = t + n as f32 * 0.25;
        d.lets_go(s, a, q);
        s.pin(0, a, q, 0.2, Spot::On(d.loops[i], Vec3::ZERO), 0.0, Ease::Out);
        let q = t + 0.55 + n as f32 * (0.3 + 0.6 * j.cruel);
        d.lets_go(s, h, q);
        s.pin(0, h, q, 0.15, Spot::On(d.cuffs[i], Vec3::ZERO), 0.0, Ease::Out);
    }
    p.t = t + 1.0 + 0.6 * j.cruel;
    p.climbs(s, rig, p.t - 0.2, j);
    let drop = 0.08;
    p.y -= drop;
    s.seat(0, p.t - 0.05, 0.25, Spot::at([0.0, p.y, IN]), p.turn(4.0), Ease::Hit);
    s.cue(p.t + 0.2, What::Hurt(0.2));
    p.t += 0.35;
    let gone = frame_leaves(s, d, o, p.t);
    let _ = gone;
    // ---- and down it goes. How often they are stopped, and who does it
    let from = p.y;
    let to = if spare && has_head { NIP + 0.02 - 0.44 * p.k } else { 1.90 - (p.top() - p.y) };
    let all = from - to;
    let soft_heart = j.cruel < 0.45;
    let mut stops: Vec<f32> = vec![];
    let n = if soft_heart { 1 } else { s.dice.int(1, 3) };
    for i in 0..n { let q = if soft_heart { s.dice.range(0.10, 0.22) } else { (i as f32 + s.dice.range(0.35, 0.85)) / n as f32 * 0.72 + 0.06 }; stops.push(q); }
    let wound = if s.dice.chance(0.20) { s.dice.range(0.35, 0.6) } else { 9.0 };
    let turned = if s.dice.chance(0.4) { s.dice.range(0.25, 0.6) } else { 9.0 };
    let (mut winds, mut turns, mut said, mut deeds, mut quiet) = (false, false, 0, 0, false);
    let took = p.t;
    s.sound(took, "arm.mill.take", Spot::at([0.0, 2.0, IN]), 1.0, 0.9);
    s.cue(took, What::Hurt(0.6));
    s.fight(0, took, 0.2, if j.awake { 1.0 } else { 0.0 });
    if j.awake { s.say(took + 0.3, Voice::Victim, "taken"); }
    let mut last = 0.0;
    while p.y > to + 0.004 {
        let done = (from - p.y) / all;
        if let Some(i) = stops.iter().position(|q| done > *q) {
            // ---- backwards: they come up again, a hand's breadth or three, shorter than they were
            stops.remove(i);
            let back = if soft_heart { s.dice.range(0.10, 0.20) } else { s.dice.range(0.16, 0.42) }.min(from - p.y);
            let t = p.t;
            let who = if soft_heart || s.dice.chance(0.6) { r } else { g };
            // (first only the one shaft stops, and the other pulls)
            let v = w.v;
            let mut one = v;
            one[who] = 0.0;
            w.turns(s, t, 0.25, one);
            s.hum_to(t, 0.8, "arm.on.mill.strain", Spot::at([0.0, AXIS, 0.4]), [0.3, 0.9], [0.9, 0.55]);
            s.cue(t + 0.4, What::Hurt(0.4));
            w.turns(s, t + 0.8, 0.5, [-0.14, -0.14]);
            s.sound(t + 0.8, "arm.mill.back", Spot::at([0.0, AXIS, 0.4]), 0.8, 1.0);
            p.t = t + 0.9;
            s.nip(0, p.t, back / 0.13 * 1.02, NIP - ROOM + back, Ease::Oil);
            let was = p.t;
            p.goes(s, rig, j, out, -back, 0.13, false);
            let took = p.t - was;
            s.nip(0, was, took, NIP - ROOM + back, Ease::Line);
            w.turns(s, p.t, 0.3, [0.0, 0.0]);
            w.looks(s, who, was, Some(Spot::limb(J::Face, [0.0; 3])));
            s.sees(0, was, Some(Spot::On(w.seat[who], Vec3::new(0.0, 0.5, 0.0))));
            s.say(was + 0.2, Voice::Head, if who == r { "sore.sorry" } else { "glad.look" });
            if j.awake { s.say(p.t + 0.3, Voice::Victim, "back"); }
            s.fight(0, p.t, 0.6, if j.awake { 0.15 } else { 0.0 });
            // for so long nobody does anything
            let long = if who == r { s.dice.range(1.2, 2.4) } else { s.dice.range(1.4, 1.8 + 2.4 * j.cruel) };
            p.t += long;
            if who == r { w.looks(s, r, p.t - 0.6, None); }
            s.say(p.t - 0.3, Voice::Head, if who == r { "glad.on" } else { "sore.on" });
            w.turns(s, p.t, 0.5, v);
            let was = p.t + 0.3;
            p.t = was;
            p.goes(s, rig, j, out, back, pace * 1.5, false);
            s.nip(0, was, p.t - was, NIP - ROOM, Ease::Line);
            s.fight(0, was, 0.3, if j.awake { 0.6 + 0.4 * j.fight } else { 0.0 });
            continue;
        }
        if done > wound && !winds {
            // ---- something of theirs has gone round a shaft: both together, backwards, for once of one mind
            winds = true;
            let t = p.t;
            w.turns(s, t, 0.15, [0.0, 0.0]);
            s.sound(t, "arm.mill.slip", Spot::at([0.0, AXIS, 0.3]), 0.9, 0.6);
            for i in 0..3 {
                let q = t + 0.6 + i as f32 * 0.7;
                w.turns(s, q, 0.12, [-0.35, -0.35]);
                w.turns(s, q + 0.3, 0.12, [0.0, 0.0]);
                s.sound(q, "arm.mill.back", Spot::at([0.0, AXIS, 0.3]), 0.7, 1.1 + 0.1 * i as f32);
                s.cue(q, What::Jolt(0.12));
                s.cue(q, What::Hurt(0.3));
            }
            s.say(t + 0.5, Voice::Head, "wound");
            p.t = t + 2.9;
            w.turns(s, p.t - 0.2, 0.5, [0.16, 0.16]);
            continue;
        }
        if done > turned && !turns { turns = true; p.yaw += s.dice.sign() * s.dice.range(35.0, 80.0); }
        // ---- before the face goes between them they stop talking
        let head_at = p.y + 0.55 * p.k;
        if !quiet && !spare && head_at < 2.5 {
            quiet = true;
            w.looks(s, g, p.t, Some(Spot::limb(J::Face, [0.0; 3])));
            w.looks(s, r, p.t + 0.3, Some(Spot::limb(J::Face, [0.0; 3])));
            s.sees(0, p.t, Some(Spot::On(w.seat[r], Vec3::new(0.0, 0.5, 0.0))));
            if j.awake { s.say(p.t + 0.2, Voice::Victim, "last"); }
            if j.cruel > 0.5 { w.turns(s, p.t, 0.6, [0.09, 0.09]); }
        } else if !quiet && done - last > 0.17 {
            last = done;
            let look = match s.dice.weighted(&[1.2, 1.2, 0.5, if j.at != Vec3::ZERO { 1.2 } else { 0.0 }]) { 0 => Spot::On(w.seat[g], Vec3::new(0.0, 0.5, 0.0)), 1 => Spot::On(w.seat[r], Vec3::new(0.0, 0.5, 0.0)), 2 => Spot::at([0.0, 1.9, IN - 0.3]), _ => Spot::At(j.at) };
            s.sees(0, p.t, Some(look));
            // (and whoever stands there is looked at too: is that the next one?)
            if j.at != Vec3::ZERO && s.dice.chance(0.2 + 0.4 * j.cruel) { w.looks(s, g, p.t + 0.4, Some(Spot::At(j.at))); w.looks(s, g, p.t + 2.4, Some(Spot::limb(J::Face, [0.0; 3]))); }
            if said < 3 {
                if j.awake && said != 1 { s.say(p.t + 0.3, Voice::Victim, ["plead", "", "see"][said]); }
                s.say(p.t + if said == 1 { 0.3 } else { 1.6 }, Voice::Head, ["glad.talk", "sore.talk", "pair.talk"][said]);
                said += 1;
            }
        }
        let slow = if quiet && j.cruel > 0.5 { 0.6 } else if quiet { 1.5 } else { 1.0 };
        let one = (to - p.y).abs().min(0.13);
        p.goes(s, rig, j, out, one, pace * slow * s.dice.clone().range(0.85, 1.15), false);
        if deeds == 0 && done > 0.24 { deeds = 1; s.deed(p.t, Deed::Shred(0.25)); }
        if deeds == 1 && done > 0.55 { deeds = 2; s.deed(p.t, Deed::Shred(0.60)); }
    }
    s.hum(took, p.t - took, "arm.on.mill.growl", Spot::at([0.0, AXIS, 0.6]), 0.8, 0.8 + 0.3 * (1.0 - j.cruel));
    // ---- at the collar it stops for her, or it does not stop
    if let Some(g_head) = g_head {
        w.turns(s, p.t, 0.4, [0.0, 0.0]);
        s.sound(p.t, "arm.mill.back", Spot::at([0.0, AXIS, 0.4]), 0.6, 0.8);
        s.say(p.t + 0.3, Voice::Head, "collar");
        let look = 0.8 + j.cruel * s.dice.range(0.8, 2.6);
        claw.t = p.t + look;
        s.tears(rig, &mut claw, &m, Part::Head, g_head, Vec3::Y);
        p.lets_all_go(s, claw.t - 0.4);
        // (held over it, face down, so that they see the rest go)
        s.to(&mut claw, Spot::at([-0.05, 2.95, IN - 0.05]), 0.8, Ease::Soft);
        if j.awake { s.say(claw.t + 0.4, Voice::Victim, "saved"); }
        p.t = claw.t - 0.6;
        w.turns(s, p.t, 0.8, [0.26, 0.26]);
        s.deed(p.t, Deed::Shred(0.80));
        p.has &= !Part::Head.bit();
        let rest = p.y - (1.90 - 0.46 * p.k);
        p.goes(s, rig, j, out, rest.max(0.1), 0.24, false);
        s.wait(&mut claw, 0.9 + 1.4 * j.cruel);
        let cup = rig.at("out.2");
        s.point(&claw, Way::DOWN, 0.8);
        s.over(&mut claw, cup.off([0.0, 0.42, 0.0]), 1.1, Ease::Soft, [-0.2, 0.25, -0.25]);
        s.sets_down(&mut claw, &m, g_head, cup, Quat::IDENTITY, 0.10);
        s.sound(claw.t - 0.2, "arm.mill.clip", cup, 0.8, 1.0);
        s.deed(claw.t, Deed::Out(g_head, 2));
        s.home(&mut claw, 1.0);
    } else {
        // ---- the face goes between them. Then they go on where they had left off
        let t = p.t;
        s.deed(t, Deed::Shred(0.90));
        if has_head {
            let f = Spot::at([0.0, 2.0, IN - 0.25]);
            s.power(0, t - 0.5, 0.15, Some(1.9));
            s.power(0, t - 0.2, 0.25, Some(0.0));
            s.fx(t - 0.3, 0.5, Fx::Crackle, f, [0.0, 1.0, 0.0], 1.8);
            s.fx(t - 0.3, 0.6, Fx::Shards, f, [0.0, 1.0, -0.8], 1.8);
            s.sound(t - 0.3, "arm.mill.crack", f, 1.0, 1.1);
            s.cue(t - 0.3, What::Hurt(1.0));
        }
        s.fight(0, t - 0.2, 0.2, 0.0);
        w.looks(s, r, t + 0.4, None);
        w.looks(s, g, t + 1.4, None);
        s.say(t + 1.2, Voice::Head, "after");
    }
    let t = p.t.max(claw.t - 1.0);
    s.deed(t, Deed::Shred(1.0));
    over_with(s, rig, w, t);
}
/// The last of it falls; the ribs open; the shafts clear their teeth.
fn over_with(s: &mut Score, rig: &Rig, w: &mut Twins, t: f32) {
    w.turns(s, t + 0.5, 0.6, [0.0, 0.0]);
    w.turns(s, t + 1.2, 0.2, [-0.2, -0.2]);
    w.turns(s, t + 1.7, 0.2, [0.0, 0.0]);
    s.sound(t + 1.2, "arm.mill.back", Spot::at([0.0, AXIS, 0.4]), 0.5, 1.2);
    let e = ribs_to(s, rig, t + 0.7, 26.0, 0.13, false);
    for q in w.seat { s.heeds(q, t + 1.6, 0.9, None, 156.0, 6.0); }
    s.sound(e - 0.2, "arm.mill.clip", Spot::at([0.0, 0.6, 0.2]), 0.8, 1.0);
    s.deed(e + 0.2, Deed::Pass(1));
    s.end(e + 0.3);
}

/// Head first: the claw has them by the feet, turns them over, and lets them down as fast as it goes. It is her condition for doing it at all.
#[allow(clippy::too_many_arguments)]
fn head(s: &mut Score, rig: &Rig, j: &Job, d: &dock::Dock, o: &Over, w: &mut Twins, out: &mut Strips, p: &mut Prey) {
    let (g, r) = (w.glad, w.sore());
    let k = p.k;
    let m = Hands::new(j.cruel * 0.6, 0.3, 1.1);
    let feet = [Part::LegL, Part::LegR].map(|q| j.has & q.bit() != 0);
    s.say(p.t + 0.2, Voice::Head, "sore.condition");
    if j.awake { s.say(p.t + 1.6, Voice::Victim, "over"); }
    w.looks(s, r, p.t, Some(Spot::limb(J::Face, [0.0; 3])));
    // ---- by one foot, or by both, or, if there are none, by the belt
    let one = s.dice.below(2);
    let by = if feet[one] { [J::AnkleL, J::AnkleR][one] } else if feet[1 - one] { [J::AnkleL, J::AnkleR][1 - one] } else { J::Seat };
    let mut claw = s.hand_at(rig.arm("claw"), (p.t - 0.6).max(0.2));
    let hold = Spot::limb(by, [0.0, 0.0, 0.0]);
    s.point(&claw, Way::To(hold), 0.6);
    s.open(&claw, 1.0, 0.4, Ease::Out);
    s.comes_near(&mut claw, &m, hold, Vec3::new(0.25, 0.35, -0.8), 0.30);
    s.grips(&mut claw, &m, hold);
    let t = claw.t + 0.05;
    for (i, a) in [J::AnkleL, J::AnkleR].into_iter().enumerate() { d.lets_go(s, a, t - 0.1); s.pin(0, a, t - 0.1, 0.2, Spot::On(d.loops[i], Vec3::ZERO), 0.0, Ease::Out); }
    for (i, a) in [J::WristL, J::WristR].into_iter().enumerate() { let q = t + 0.45 + 0.2 * i as f32; d.lets_go(s, a, q); s.pin(0, a, q, 0.15, Spot::On(d.cuffs[i], Vec3::ZERO), 0.0, Ease::Out); }
    // ---- up with the feet, and over
    let high = NIP + 0.42 + 0.88 * k;
    let (y0, at) = (p.y, t + 0.2);
    let long = 1.7;
    const N: usize = 8;
    let mut last = at;
    for i in 1..=N {
        let u = i as f32 / N as f32;
        let e = at + long * u.powf(0.8);
        let y = y0 + (high - y0) * u + 0.10 * (u * std::f32::consts::PI).sin();
        let z = IN - 0.10 * (u * std::f32::consts::PI).sin();
        s.seat(0, last, e - last, Spot::at([0.0, y, z]), Quat::from_rotation_x(-(u * std::f32::consts::PI)), Ease::Line);
        // (the foot that it has: straight up from the hip in the end)
        if by != J::Seat {
            let x = if by == J::AnkleL { -0.10 } else { 0.10 } * k;
            let a = u * std::f32::consts::PI;
            let far = 0.60 * k;
            s.pin(0, by, last, e - last, Spot::at([x, y - a.cos() * far, z + a.sin() * far * -0.7]), 0.94, Ease::Line);
        }
        last = e;
    }
    s.cue(last, What::Hurt(0.3));
    frame_leaves(s, d, o, last - 0.3);
    p.down = true;
    p.y = high;
    p.t = last;
    // ---- they turn once in its hand, until one sees who it is
    let round = s.dice.sign();
    for i in 1..=2 { p.yaw = round * 90.0 * i as f32; s.seat(0, p.t, 0.55, Spot::at([0.0, p.y, IN]), p.turn(0.0), if i == 1 { Ease::In } else { Ease::Out }); p.t += 0.55; }
    if by != J::Seat { let x = if by == J::AnkleL { 0.10 } else { -0.10 } * k; s.pin(0, by, last, 1.1, Spot::at([x, p.y + 0.60 * k, IN]), 0.94, Ease::Soft); }
    if j.awake { s.say(p.t, Voice::Victim, "upside"); }
    s.sees(0, p.t - 0.4, Some(Spot::On(w.seat[r], Vec3::new(0.0, 0.5, 0.0))));
    w.turns(s, p.t - 1.0, 1.0, [0.34, 0.34]);
    p.t += 0.4 + j.cruel * s.dice.range(0.2, 1.6);
    s.say(p.t - 0.3, Voice::Head, "sore.quick");
    p.between(s, p.t - 0.2);
    // ---- and down, thirty-five centimetres a second
    let from = p.y;
    let caught = s.dice.chance(0.25);
    let end = 1.92 - 0.79 * k;
    let (t0, mut out_, mut held) = (p.t, false, true);
    while p.y > end + 0.004 {
        let gone = from - p.y;
        let was = p.t;
        if gone > 0.50 * k && !out_ {
            out_ = true;
            if j.has & Part::Head.bit() != 0 {
                let f = Spot::at([0.0, 2.05, IN - 0.25]);
                s.power(0, was - 0.35, 0.10, Some(1.9));
                s.power(0, was - 0.15, 0.15, Some(0.0));
                s.fx(was - 0.3, 0.5, Fx::Shards, f, [0.0, 1.0, -0.8], 1.8);
                s.fx(was - 0.3, 0.4, Fx::Crackle, f, [0.0, 1.0, 0.0], 1.8);
                s.sound(was - 0.2, "arm.mill.crack", f, 1.0, 1.1);
                s.cue(was - 0.2, What::Hurt(1.0));
            }
            s.fight(0, was - 0.1, 0.2, 0.0);
            s.deed(was, Deed::Shred(0.5));
            p.lets_all_go(s, was);
            w.looks(s, r, was + 0.3, None);
            if caught { w.turns(s, was, 0.2, [0.0, 0.30]); w.turns(s, was + 0.9, 0.3, [0.30, 0.30]); s.sound(was, "arm.mill.slip", Spot::at([0.0, AXIS, 0.4]), 0.8, 0.7); p.t += 1.0; }
        }
        // (when the hips are at the hooks it lets go)
        if held && gone > 0.66 * k { held = false; s.open(&{ let mut h = claw; h.t = p.t; h }, 1.0, 0.2, Ease::Out); claw.t = p.t + 0.15; s.home(&mut claw, 1.2); if by != J::Seat { if let Some(at) = s.pinned(0, by) { s.pin(0, by, p.t, 0.2, at, 0.0, Ease::Out); } } }
        let one = 0.14f32.min(p.y - end);
        p.goes(s, rig, j, out, one, 0.35, false);
        if held && by != J::Seat { let x = if by == J::AnkleL { 0.10 } else { -0.10 } * k; s.pin(0, by, was, p.t - was, Spot::at([x, p.y + 0.60 * k, IN]), 0.94, Ease::Line); }
    }
    s.hum(t0, p.t - t0, "arm.on.mill.growl", Spot::at([0.0, AXIS, 0.6]), 0.9, 1.2);
    let t = p.t;
    s.deed(t, Deed::Shred(1.0));
    w.looks(s, g, t + 0.8, None);
    s.say(t + 1.0, Voice::Head, "after");
    over_with(s, rig, w, t);
}

/// Down to the knees, and out again; they hang in the frame all the while. It is meant to be told on the Line.
#[allow(clippy::too_many_arguments)]
fn knees(s: &mut Score, rig: &Rig, j: &Job, d: &dock::Dock, o: &Over, w: &mut Twins, out: &mut Strips, p: &mut Prey) {
    let (g, r) = (w.glad, w.sore());
    let by0 = over_it(s, j, d, w, p, 0.08);
    p.between(s, p.t - 0.2);
    for (i, a) in [J::AnkleL, J::AnkleR].into_iter().enumerate() { let q = p.t + 0.1 + 0.2 * i as f32; d.lets_go(s, a, q); s.pin(0, a, q, 0.2, Spot::On(d.loops[i], Vec3::ZERO), 0.0, Ease::Out); }
    if j.awake { s.say(p.t + 0.3, Voice::Victim, "knees"); s.deed(p.t + 0.3, Deed::Ask); }
    p.t += 0.8;
    let deep = (p.low() - NIP + 0.36 * p.k).max(0.3);
    let start = p.t;
    // ---- let down on the ram, a notch at a time; between them she looks how far it is
    let notches = if j.cruel > 0.5 { s.dice.int(3, 5) } else { 2 } as usize;
    let pace = 0.20 - 0.11 * j.cruel;
    let mut by = by0;
    s.sound(p.t, "arm.mill.take", Spot::at([0.0, 2.0, IN]), 1.0, 1.0);
    if j.awake { s.say(p.t + 0.5, Voice::Victim, "taken"); s.fight(0, p.t, 0.2, 1.0); }
    for n in 0..notches {
        let one = deep / notches as f32;
        by += one;
        let t = p.t;
        d.lowers(s, t, one / pace, by);
        p.goes(s, rig, j, out, one, pace, true);
        p.t = t + one / pace;
        if n + 1 < notches {
            let v = w.v;
            w.turns(s, p.t, 0.2, [0.0, 0.0]);
            w.looks(s, if n % 2 == 0 { g } else { r }, p.t, Some(Spot::limb(J::Face, [0.0; 3])));
            s.sees(0, p.t, Some(Spot::On(w.seat[if n % 2 == 0 { g } else { r }], Vec3::new(0.0, 0.5, 0.0))));
            s.say(p.t + 0.3, Voice::Head, if n % 2 == 0 { "glad.look" } else { "sore.sorry" });
            p.t += 0.7 + s.dice.range(0.4, 1.8) * j.cruel;
            w.turns(s, p.t, 0.3, v);
            p.t += 0.2;
        }
    }
    s.hum(start, p.t - start, "arm.on.mill.growl", Spot::at([0.0, AXIS, 0.6]), 0.7, 1.0);
    s.deed(p.t, Deed::Shred(0.25));
    // ---- the wrong way round now, and up they come
    w.turns(s, p.t, 0.4, [0.0, 0.0]);
    s.sound(p.t, "arm.mill.back", Spot::at([0.0, AXIS, 0.4]), 0.8, 0.9);
    let hangs = Spot::On(d.swing, Vec3::new(0.0, ROOM - (dock::RAIL - by - 0.32), 0.0));
    let t = s.moves_room(0, p.t + 0.1, 0.25, hangs, Quat::IDENTITY, Ease::Soft);
    w.turns(s, t, 0.4, [-0.16, -0.16]);
    if j.awake { s.say(t + 0.8, Voice::Victim, "less"); s.fight(0, t, 0.6, 0.25 + 0.5 * j.fight); }
    let t = d.lowers(s, t + 0.2, 2.2, 0.0);
    w.turns(s, t - 0.4, 0.6, [0.0, 0.0]);
    s.sees(0, t - 1.4, Some(Spot::limb(J::Seat, [0.0, -0.5, -0.4])));
    s.fx(t - 1.6, 9.0, Fx::Oil, Spot::limb(J::Seat, [-0.08, -0.40, 0.0]), [0.0, -1.0, 0.0], 0.7);
    s.fx(t - 1.4, 9.0, Fx::Oil, Spot::limb(J::Seat, [0.09, -0.42, 0.0]), [0.0, -1.0, 0.0], 0.5);
    s.fx(t - 1.2, 0.9, Fx::Crackle, Spot::limb(J::Seat, [0.0, -0.42, 0.0]), [0.0, -1.0, 0.0], 0.8);
    s.say(t, Voice::Head, "told");
    s.deed(t + 0.2, Deed::Serve(0));
    let e = ribs_to(s, rig, t - 0.3, 62.0, 0.13, false);
    s.sees(0, e, None);
    let e = o.carries(s, e, 1.8, 0.0, Ease::Oil);
    ribs_to(s, rig, e, 26.0, 0.13, false);
    for q in w.seat { s.heeds(q, e, 0.9, None, 156.0, 6.0); }
    s.sound(e + 0.6, "arm.mill.clip", Spot::On(d.swing, Vec3::ZERO), 0.8, 1.0);
    d.goes(s, e);
}

/// Things and people of whom not much is left come down the chute, and dance on the hooks until one of them has hold.
fn dances(s: &mut Score, t: f32, r: f32) -> Vec<(f32, Vec3, f32)> {
    let mut out = vec![];
    let mut t = t;
    let mut x = 0.10f32;
    let n = s.dice.int(2, 5);
    for i in 0..n {
        let to = if i + 1 == n { 0.0 } else { -x.signum() * s.dice.range(0.08, 0.22) };
        let up = if i + 1 == n { 0.0 } else { s.dice.range(0.06, 0.20) };
        t += s.dice.range(0.22, 0.42);
        // (on top of the hooks: higher the further out it is)
        out.push((t, Vec3::new(to, NIP + 0.16 + r + up + to.abs() * 0.5, IN - s.dice.range(-0.10, 0.15)), s.dice.range(60.0, 170.0) * -to.signum()));
        x = to;
    }
    out
}
fn only_a_head(s: &mut Score, rig: &Rig, j: &Job, w: &mut Twins, out: &mut Strips) {
    let k = j.tall / 1.65;
    let (g, r) = (w.glad, w.sore());
    let top = rig.socket("in.1").at;
    let lip = Vec3::new(0.95, 4.26, 0.98);
    let size = 0.17 * k;
    let neck = |mid: Vec3, q: Quat| Spot::At(mid - q * Vec3::Y * 0.24 * k);
    let turn = |z: f32, y: f32| Quat::from_rotation_y(y.to_radians()) * Quat::from_rotation_z(z.to_radians());
    ribs_to(s, rig, 0.0, 40.0, 0.08, false);
    let mut a = 520.0;
    let at = top + Vec3::Y * size;
    s.perch(0, 0.0, 0.0, neck(at, turn(a, 30.0)), turn(a, 30.0), Ease::Line);
    s.fight(0, 0.0, 0.1, if j.awake { 0.4 } else { 0.0 });
    w.turns(s, 0.2, 1.0, [0.22, 0.22]);
    let mut t = 0.4;
    for i in 1..=5 { let u = i as f32 / 5.0; a = 520.0 - 330.0 * u; let q = turn(a, 30.0 - 12.0 * u); let m = at.lerp(lip + Vec3::Y * size, u); let e = 0.4 + 1.2 * u.powf(0.75); s.perch(0, t, e - t, neck(m, q), q, Ease::Line); t = e; }
    s.hum(0.4, 1.2, "arm.on.mill.slide", Spot::At(lip), 0.5, 1.2);
    let first = Vec3::new(0.10, NIP + 0.20 + size, IN);
    for i in 1..=4 { let u = i as f32 / 4.0; a = 190.0 - 130.0 * u; let q = turn(a, 18.0); let m = (lip + Vec3::Y * size).lerp(first, u); let y = lip.y + size + (first.y - lip.y - size) * u * u; s.perch(0, t, 0.14, neck(Vec3::new(m.x, y, m.z), q), q, Ease::Line); t += 0.14; }
    s.sound(t, "arm.mill.drop", Spot::At(first), 0.8, 1.3);
    let shut = ribs_to(s, rig, t - 0.3, 5.0, 0.06, true);
    // ---- on the hooks it rolls to and fro, and each time it comes round there is somebody looking
    let steps = dances(s, t, size);
    let mut spin = a;
    let n = steps.len();
    for (i, (e, p, d)) in steps.into_iter().enumerate() {
        spin = if i + 1 == n { 0.0 } else { spin + d };
        let q = turn(spin, if i + 1 == n { 0.0 } else { 15.0 });
        s.perch(0, t, e - t, neck(p, q), q, Ease::Soft);
        s.sound(e, "arm.mill.tap", Spot::At(p), 0.5, 1.1);
        t = e;
    }
    s.say(t, Voice::Head, "pair");
    for i in [g, r] { w.looks(s, i, t - 0.8, Some(Spot::limb(J::Face, [0.0; 3]))); }
    s.sees(0, t, Some(Spot::On(w.seat[r], Vec3::new(0.0, 0.5, 0.0))));
    if j.awake { s.say(t + 0.7, Voice::Victim, "head"); }
    let t = t.max(shut) + 1.0 + 2.2 * j.cruel;
    s.chamber(0, t - 0.2, Spot::at([0.0, ROOM, IN]), Quat::IDENTITY, [0.20 * k, 3.6, 1.4]);
    s.wall(0, 0, t - 0.2, 0.01, FOOT, Ease::Line);
    s.wall(0, 1, t - 0.2, 0.01, ROOM - 0.24, Ease::Line);
    s.rolls(0, NIP - ROOM, LEAN, 0.062);
    let (mut y, mut t) = (NIP + 0.16 + size, t);
    let pace = 0.16 - 0.08 * j.cruel;
    let t0 = t;
    while y > 1.90 - size - 0.05 {
        let one = 0.07;
        y -= one;
        let secs = one / pace;
        let q = Quat::from_rotation_z(s.dice.range(-0.14, 0.14));
        s.perch(0, t, secs, neck(Vec3::new(0.0, y, IN), q), q, Ease::Notch(1));
        s.fx(t, secs * 0.7, Fx::Shards, Spot::at([0.0, 2.02, IN - 0.24]), [0.0, 1.0, -0.8], 1.0);
        out.fed(s, rig, t + secs * 0.6, one * 1.6);
        t += secs;
    }
    s.power(0, t - 0.5, 0.15, Some(1.9));
    s.power(0, t - 0.25, 0.2, Some(0.0));
    s.fx(t - 0.4, 0.4, Fx::Crackle, Spot::at([0.0, 2.0, IN - 0.2]), [0.0, 1.0, 0.0], 1.6);
    s.sound(t - 0.4, "arm.mill.crack", Spot::at([0.0, 2.0, IN]), 1.0, 1.2);
    s.hum(t0, t - t0, "arm.on.mill.growl", Spot::at([0.0, AXIS, 0.6]), 0.7, 1.1);
    s.deed(t, Deed::Shred(1.0));
    s.say(t + 1.0, Voice::Head, "after");
    over_with(s, rig, w, t);
}

fn loads(s: &mut Score, rig: &Rig, j: &Job, w: &mut Twins, out: &mut Strips) {
    let top = rig.socket("in.1").at;
    let lip = Vec3::new(0.95, 4.26, 0.98);
    ribs_to(s, rig, 0.0, 40.0, 0.08, false);
    w.turns(s, 0.2, 1.0, [0.24, 0.24]);
    let limbs: Vec<Part> = Part::LIMBS.into_iter().filter(|p| j.has & p.bit() != 0).collect();
    let cube = j.has & (Part::Torso.bit() | Part::Head.bit()) != 0;
    let mut t = s.dice.range(0.5, 1.0);
    if cube {
        // ---- somebody who has been pressed. The hooks go round under them, and round, and take off a little each time
        let half = (j.tall * 0.5).clamp(0.2, 0.5);
        let q = |z: f32, y: f32| Quat::from_rotation_y(y) * Quat::from_rotation_z(z);
        let yaw = s.dice.range(-0.3, 0.3);
        s.block(0, half);
        s.seat(0, 0.0, 0.0, Spot::At(top + Vec3::Y * half), q(0.34, yaw), Ease::Line);
        s.fight(0, 0.0, 0.1, if j.awake { 0.3 } else { 0.0 });
        let e = s.seat(0, t, 1.4, Spot::At(lip + Vec3::Y * half), q(0.34, yaw), Ease::In);
        s.hum(t, 1.4, "arm.on.mill.slide", Spot::At(lip), 0.6, 0.6);
        let rest = AXIS + REACH + half * 0.86;
        let e = s.seat(0, e, 0.40, Spot::at([0.0, rest, IN + 0.1]), q(0.0, yaw * 0.4), Ease::Drop);
        s.sound(e, "arm.mill.drop", Spot::at([0.0, rest, IN]), 1.0, 0.6);
        s.cue(e, What::Jolt(0.4));
        ribs_to(s, rig, e - 0.3, 6.0, 0.06, true);
        for i in 0..2 { w.looks(s, i, e, Some(Spot::limb(J::Face, [0.0; 3]))); }
        if j.awake { s.say(e + 0.5, Voice::Victim, "cube"); }
        s.say(e + 1.6, Voice::Head, "cube");
        let (mut y, mut q_, mut t_) = (rest, 0.0f32, e + 0.6);
        let floor = 1.72 - half;
        let pace = 0.13 - 0.05 * j.cruel;
        while y > floor {
            // it rides on them, tips, is thrown up a hand's breadth and comes down on another edge
            let one = s.dice.range(0.05, 0.12);
            let secs = (one / pace).max(0.25);
            y -= one;
            q_ = (q_ + s.dice.range(-0.22, 0.22)).clamp(-0.35, 0.35);
            let hop = s.dice.range(0.02, 0.09);
            s.seat(0, t_, secs * 0.4, Spot::at([q_ * 0.12, y + one + hop, IN + 0.1]), q(q_ * 0.6, yaw * 0.4), Ease::Out);
            s.seat(0, t_ + secs * 0.4, secs * 0.6, Spot::at([q_ * 0.10, y, IN + 0.1]), q(q_, yaw * 0.4), Ease::In);
            let at = Spot::at([s.dice.range(-0.2, 0.2), 2.06, IN - half]);
            s.fx(t_ + secs * 0.5, secs * 0.5, Fx::Shards, at, [0.0, 1.0, -0.8], 1.4);
            if s.dice.chance(0.5) { s.fx(t_ + secs * 0.5, 0.3, Fx::Sparks, at, [0.3, 1.0, -0.6], 1.0); }
            s.cue(t_ + secs, What::Hurt(0.3));
            out.fed(s, rig, t_ + secs * 0.7, one * 2.0);
            t_ += secs;
        }
        s.hum(e, t_ - e, "arm.on.mill.growl", Spot::at([0.0, AXIS, 0.6]), 0.9, 0.7);
        t = t_;
    } else if !limbs.is_empty() {
        let mut order = limbs.clone();
        s.dice.shuffle(&mut order);
        let mut last = t;
        for (i, part) in order.into_iter().enumerate() {
            let long = if part.arm() { 0.5 } else { 0.68 };
            let lies = Quat::from_rotation_z(-(std::f32::consts::FRAC_PI_2 + 0.34));
            let g = s.limb(part, Spot::At(top + Vec3::new(0.25 + 0.0 * i as f32, 0.10, s.dice.clone().range(-0.2, 0.2))), lies);
            let e = s.lay(g, t, 1.1, Spot::At(lip + Vec3::Y * 0.10), lies, Ease::In, [0.0; 3]);
            let mut at = Spot::at([0.12, NIP + 0.30, IN]);
            let mut e = s.lay(g, e, 0.38, at, Quat::from_rotation_z(-1.2), Ease::Drop, [0.0; 3]);
            s.sound(e, "arm.mill.drop", at, 0.7, 1.2);
            // it lies across them, is turned, and goes in with one end
            let head = s.dice.chance(0.5);
            let stand = if head { 0.0 } else { std::f32::consts::PI };
            for (when, p, d) in dances(s, e, 0.06) { at = Spot::At(p); e = s.lay(g, e, when - e, at, Quat::from_rotation_z(stand + d * 0.008), Ease::Soft, [0.0; 3]); }
            let (hi, lo) = (NIP + if head { long } else { 0.10 }, NIP - 0.55 + if head { 0.0 } else { 0.2 } - if head { 0.0 } else { long * 0.4 });
            e = s.lay(g, e, 0.3, Spot::at([0.0, hi, IN]), Quat::from_rotation_z(stand), Ease::In, [0.0; 3]);
            let secs = (long + 0.3) / (0.30 - 0.10 * j.cruel);
            let q = s.lay(g, e, secs, Spot::at([0.0, lo.max(1.30), IN]), Quat::from_rotation_z(stand + s.dice.clone().range(-0.2, 0.2)), Ease::Notch(3), [0.0; 3]);
            s.size(g, q - 0.35, 0.30, 0.0, Ease::Line);
            for n in 0..4 { let a = e + secs * n as f32 / 4.0; s.fx(a, secs * 0.2, Fx::Shards, Spot::at([0.0, 2.0, IN - 0.25]), [0.0, 1.0, -0.8], 1.0); out.fed(s, rig, a, 0.10); }
            s.hum(e, secs, "arm.on.mill.growl", Spot::at([0.0, AXIS, 0.6]), 0.7, 1.1);
            last = q;
            t = e + secs * s.dice.range(0.35, 0.9);
        }
        t = last;
        s.say(t - 0.8, Voice::Head, "load");
    } else {
        // ---- by weight. Too much at once: it heaps up, and they fall out over whose fault that is
        let n = 2 + (j.much.clamp(0.0, 1.0) * 2.4).round() as usize;
        let much = s.dice.chance(0.3);
        let mut last = t;
        for i in 0..n.min(4) {
            let b = rig.bone(BIT[i]);
            let home = Vec3::new(0.0, 0.40, 2.30);
            let go = |s: &mut Score, t: f32, long: f32, p: Vec3, e: Ease| { let v = p - home; for (d, v) in [(Dof::X, v.x), (Dof::Y, v.y), (Dof::Z, v.z)] { s.go(b, d, t, long, v, e); } t + long };
            let z = s.dice.range(-0.16, 0.16);
            go(s, t - 0.05, 0.01, top + Vec3::new(0.0, 0.14, z), Ease::Line);
            let big = s.dice.range(-0.1, 0.35);
            s.go(b, Dof::Size, t, 0.05, big, Ease::Line);
            s.go(b, Dof::RZ, t, 1.4, 140.0, Ease::In);
            let e = go(s, t + 0.05, 1.0, lip + Vec3::new(0.0, 0.14, z), Ease::In);
            let e = go(s, e, 0.40, Vec3::new(0.12, NIP + 0.36, IN + z), Ease::Drop);
            s.sound(e, "arm.mill.drop", Spot::at([0.0, 2.2, IN]), 0.9, s.dice.clone().range(0.6, 1.0));
            s.fx(e, 0.4, Fx::Dust, Spot::at([0.0, 2.2, IN]), [0.0, 1.0, -0.4], 1.2);
            let mut e = e;
            for (when, p, _) in dances(s, e, 0.12) { go(s, e, when - e, p + Vec3::Z * z, Ease::Soft); let a = s.dice.range(80.0, 300.0); s.go(b, Dof::RZ, e, when - e, a, Ease::Soft); e = when; }
            if much && i == 1 { s.say(e + 0.2, Voice::Head, "much"); let v = w.v; w.turns(s, e, 0.2, [0.0, 0.2]); w.turns(s, e + 1.0, 0.2, [-0.2, 0.0]); w.turns(s, e + 1.8, 0.3, v); e += 2.0; }
            let secs = 1.6;
            go(s, e, secs, Vec3::new(0.0, 1.45, IN + z), Ease::Notch(3));
            s.go(b, Dof::Size, e + secs * 0.35, secs * 0.6, -0.75, Ease::Line);
            s.go(b, Dof::Size, e + secs, 0.05, -1.0, Ease::Line);
            for n in 0..4 { let a = e + secs * n as f32 / 4.0; s.fx(a, secs * 0.22, if n % 2 == 0 { Fx::Shards } else { Fx::Sparks }, Spot::at([0.0, 2.0, IN - 0.25]), [0.0, 1.0, -0.8], 1.2); out.fed(s, rig, a, 0.12); }
            s.hum(e, secs, "arm.on.mill.growl", Spot::at([0.0, AXIS, 0.6]), 0.8, 0.8);
            last = e + secs;
            t = e + secs * s.dice.range(0.2, 0.8);
        }
        t = last;
        s.say(t - 0.8, Voice::Head, "load");
    }
    s.deed(t, Deed::Shred(1.0));
    let long = s.long;
    over_with(s, rig, w, t);
    if j.has == 0 { let _ = long; s.cues.retain(|c| c.what != What::Deed(Deed::Pass(1))); }
}
#[allow(dead_code)]
fn _unused(_: &mut Hand, _: Throat, _: Affine3A) {}
