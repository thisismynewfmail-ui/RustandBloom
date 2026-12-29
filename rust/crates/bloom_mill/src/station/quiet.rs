//! A tall stooping figure of bone in a starched cap, and before her breast a bud as big as a bell, with a warm light in it. (-21; runs it: head)
//!
//! Whoever is brought to her is taken into her arms. The bud comes down over them and shuts, petal by petal, but for a hand's breadth in front; and she counts with them, from ten.
//! It falls before nought, so that nobody need lie waiting for it. She is quite sure that she does them good.
//!
//! `in`, `out.0`: the ring of cups, by the round table. `neck.0`: the Nurse herself, under the cap.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Feeling, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::{Stuff, Weave};
use crate::phrases::Hands;
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Voice, What, BEAT};
use crate::stuff as S;
use glam::Quat;
use std::f32::consts::PI;

pub const MAKE: Make = Make {
    id: "quiet",
    name: "Nurse",
    sort: Sort::Station,
    room: [2.6, 2.8, 4.4],
    options: &[
        Choice { id: "sleep", name: "Good night", about: "She counts with them. It falls before nought, so that nobody need lie waiting for it.", takes: takes::HEAD },
        Choice { id: "key", name: "The key", about: "A quarter turn.", takes: takes::HEAD },
        Choice { id: "doze", name: "Half way", about: "Eyes shut, voice gone. Hears everything.", takes: takes::HEAD },
        Choice { id: "wake", name: "Wake", about: "\"It is Thursday.\"", takes: takes::HEAD },
        Choice { id: "tell", name: "How long it was", about: "Woken to be told, and put out again.", takes: takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [2.15, 22.0, 5.0, 7.0],
};
pub const LINES: &[Line] = &[
    // ---- she, as they are brought
    Line { who: Voice::Head, about: "goodnight", temper: Temper::Fond, text: "There you are, {name}. Let me look at you." },
    Line { who: Voice::Head, about: "goodnight", temper: Temper::Exact, text: "{name}. Good night. This takes half a minute." },
    Line { who: Voice::Head, about: "goodnight", temper: Temper::Soft, text: "I am sorry about the light, {name}. It goes in a moment." },
    Line { who: Voice::Head, about: "goodnight", temper: Temper::Sour, text: "Good night. They tell me it is night." },
    Line { who: Voice::Head, about: "goodnight", temper: Temper::Keen, text: "Good night, good night! I have so been looking forward to you." },
    Line { who: Voice::Victim, about: "howlong", temper: Temper::Any, text: "How long for?" },
    Line { who: Voice::Victim, about: "howlong", temper: Temper::Pleads, text: "Will you wake me? Say that you will wake me." },
    Line { who: Voice::Victim, about: "howlong", temper: Temper::Bargains, text: "I could sit up and be quiet. I can be very quiet." },
    Line { who: Voice::Victim, about: "howlong", temper: Temper::Fights, text: "I am not tired." },
    Line { who: Voice::Victim, about: "howlong", temper: Temper::Talks, text: "At home I put the lights out last. I went round, and then I went round again." },
    Line { who: Voice::Victim, about: "howlong", temper: Temper::Warns, text: "{next}, do not count with her. She stops when you do." },
    Line { who: Voice::Victim, about: "howlong", temper: Temper::Proud, text: "Leave the light on, please. I should like to see it done." },
    Line { who: Voice::Victim, about: "howlong", temper: Temper::Numb, text: "Yes. All right." },
    Line { who: Voice::Head, about: "morning", temper: Temper::Fond, text: "Only till morning." },
    Line { who: Voice::Head, about: "morning", temper: Temper::Exact, text: "Until you are wanted." },
    Line { who: Voice::Head, about: "morning", temper: Temper::Soft, text: "Not long. I say that to everybody. It is not long." },
    Line { who: Voice::Head, about: "morning", temper: Temper::Sour, text: "Does it matter? You will not be there." },
    Line { who: Voice::Head, about: "tidy", temper: Temper::Fond, text: "Your hair. Nobody has seen to your hair." },
    Line { who: Voice::Head, about: "tidy", temper: Temper::Fond, text: "We take our spectacles off for the night. You have none? Then we only pretend." },
    Line { who: Voice::Head, about: "tidy", temper: Temper::Exact, text: "Chin up. So. Thank you." },
    Line { who: Voice::Head, about: "tidy", temper: Temper::Soft, text: "There. Somebody ought to have done that long ago." },
    // ---- the counting
    Line { who: Voice::Head, about: "count", temper: Temper::Fond, text: "And now count with me." },
    Line { who: Voice::Head, about: "count", temper: Temper::Exact, text: "From ten, please. Aloud." },
    Line { who: Voice::Head, about: "count", temper: Temper::Soft, text: "Shall we count? It goes better if one counts." },
    Line { who: Voice::Head, about: "count", temper: Temper::Keen, text: "Ready? I begin!" },
    Line { who: Voice::Victim, about: "count", temper: Temper::Any, text: "Ten." },
    Line { who: Voice::Victim, about: "count", temper: Temper::Pleads, text: "I would so much rather not." },
    Line { who: Voice::Victim, about: "count", temper: Temper::Fights, text: "I can count to a great deal more than ten." },
    Line { who: Voice::Victim, about: "count", temper: Temper::Talks, text: "There were ten steps down to the cellar. I know, I carried the coals." },
    Line { who: Voice::Head, about: "ten", temper: Temper::Any, text: "Ten." },
    Line { who: Voice::Head, about: "nine", temper: Temper::Any, text: "Nine." },
    Line { who: Voice::Head, about: "eight", temper: Temper::Any, text: "Eight." },
    Line { who: Voice::Head, about: "seven", temper: Temper::Any, text: "Seven." },
    Line { who: Voice::Head, about: "six", temper: Temper::Any, text: "Six." },
    Line { who: Voice::Head, about: "five", temper: Temper::Any, text: "Five." },
    Line { who: Voice::Head, about: "four", temper: Temper::Any, text: "Four." },
    Line { who: Voice::Head, about: "three", temper: Temper::Any, text: "Three." },
    Line { who: Voice::Head, about: "two", temper: Temper::Any, text: "Two." },
    Line { who: Voice::Head, about: "stops", temper: Temper::Fond, text: "Are you still there? Good." },
    Line { who: Voice::Head, about: "stops", temper: Temper::Fond, text: "What did they call you, at home?" },
    Line { who: Voice::Head, about: "stops", temper: Temper::Exact, text: "One moment. Where was I?" },
    Line { who: Voice::Head, about: "stops", temper: Temper::Soft, text: "I only wanted to hear whether you were asleep." },
    Line { who: Voice::Victim, about: "stops", temper: Temper::Any, text: "Why have you stopped?" },
    Line { who: Voice::Victim, about: "stops", temper: Temper::Pleads, text: "Is that all? May I go now?" },
    Line { who: Voice::Victim, about: "stops", temper: Temper::Proud, text: "Go on. I am waiting." },
    Line { who: Voice::Victim, about: "counting", temper: Temper::Any, text: "Three, two, one, nought. There. I am still here." },
    Line { who: Voice::Victim, about: "counting", temper: Temper::Talks, text: "Two one nought one two three, you see, it goes on, it goes on by itself" },
    Line { who: Voice::Head, about: "begin", temper: Temper::Any, text: "You were ahead of me. We shall have to begin again." },
    Line { who: Voice::Head, about: "begin", temper: Temper::Soft, text: "No, no. Together. Otherwise it is not the same." },
    Line { who: Voice::Head, about: "sorry", temper: Temper::Fond, text: "Oh, I am so sorry." },
    Line { who: Voice::Head, about: "sorry", temper: Temper::Exact, text: "It sticks. One moment." },
    Line { who: Voice::Head, about: "sorry", temper: Temper::Soft, text: "Forgive me. My hand is not what it was. It is not my hand." },
    Line { who: Voice::Head, about: "after", temper: Temper::Fond, text: "There. That did not hurt anybody." },
    Line { who: Voice::Head, about: "after", temper: Temper::Soft, text: "It is better like this. It is, is it not?" },
    Line { who: Voice::Head, about: "after", temper: Temper::Exact, text: "Asleep. No hour given." },
    Line { who: Voice::Head, about: "after", temper: Temper::Sour, text: "Next." },
    // ---- without all that
    Line { who: Voice::Head, about: "once", temper: Temper::Any, text: "Hold still." },
    Line { who: Voice::Head, about: "once", temper: Temper::Fond, text: "Not at the key. At me. Look at me." },
    Line { who: Voice::Head, about: "once", temper: Temper::Exact, text: "A quarter turn." },
    Line { who: Voice::Victim, about: "once", temper: Temper::Any, text: "Wait, I have not" },
    Line { who: Voice::Victim, about: "once", temper: Temper::Fights, text: "Do not touch the back of my" },
    Line { who: Voice::Victim, about: "once", temper: Temper::Proud, text: "You might at least have said my name." },
    Line { who: Voice::Victim, about: "shout", temper: Temper::Any, text: "NOT THAT WAY" },
    // ---- half way
    Line { who: Voice::Head, about: "hush", temper: Temper::Any, text: "Hush now." },
    Line { who: Voice::Head, about: "hush", temper: Temper::Exact, text: "Eyes and voice. The rest stays as it is." },
    Line { who: Voice::Head, about: "asleep", temper: Temper::Any, text: "That one is asleep." },
    Line { who: Voice::Head, about: "asleep", temper: Temper::Fond, text: "Fast asleep. You may say what you like, nobody hears you." },
    Line { who: Voice::Head, about: "asleep", temper: Temper::Soft, text: "They say that it is the same as sleep. Write down that it is the same." },
    // ---- morning
    Line { who: Voice::Head, about: "slap", temper: Temper::Any, text: "Come along." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Any, text: "Good morning. It is Thursday." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Sour, text: "Up. Somebody has asked for you." },
    Line { who: Voice::Head, about: "wake", temper: Temper::Soft, text: "Do not be frightened. It is only me." },
    Line { who: Voice::Victim, about: "first", temper: Temper::Any, text: "Is it morning?" },
    Line { who: Voice::Victim, about: "first", temper: Temper::Talks, text: "I was in the middle of saying something." },
    Line { who: Voice::Victim, about: "first", temper: Temper::Pleads, text: "Where have the others gone? There was somebody beside me." },
    Line { who: Voice::Victim, about: "first", temper: Temper::Proud, text: "I do not think that we have been introduced." },
    Line { who: Voice::Victim, about: "first", temper: Temper::Numb, text: "Oh. It is still here." },
    // ---- to be told ({part}: how long it was)
    Line { who: Voice::Head, about: "told", temper: Temper::Any, text: "You were off for {part}. I thought that you would like to know." },
    Line { who: Voice::Head, about: "told", temper: Temper::Exact, text: "{part}. Nobody has asked for you. That is all I have here." },
    Line { who: Voice::Victim, about: "answer", temper: Temper::Any, text: "But there was somebody who would have come for me. They would have come by" },
    Line { who: Voice::Victim, about: "answer", temper: Temper::Talks, text: "Then the tomatoes will be dead. And the cat, who has been letting in the" },
    Line { who: Voice::Victim, about: "answer", temper: Temper::Pleads, text: "Please do not tell me that and then" },
    Line { who: Voice::Victim, about: "answer", temper: Temper::Proud, text: "I see. Then I should like to write a" },
    Line { who: Voice::Head, about: "again", temper: Temper::Any, text: "Now you know. And now good night again." },
    Line { who: Voice::Head, about: "again", temper: Temper::Soft, text: "I should not have told you. I tell everybody. Good night." },
    // ---- to whoever comes, and what is said about her
    Line { who: Voice::Head, about: "near", temper: Temper::Fond, text: "You look tired." },
    Line { who: Voice::Head, about: "near", temper: Temper::Any, text: "Good evening. There would be room." },
    Line { who: Voice::Head, about: "near", temper: Temper::Exact, text: "Visitors stand on the mat. Is it for yourself?" },
    Line { who: Voice::Staff, about: "near", temper: Temper::Sour, text: "An hour, Nurse. Wake me for the second shift." },
    Line { who: Voice::Staff, about: "near", temper: Temper::Soft, text: "She does it so nicely. That is what I cannot bear." },
    Line { who: Voice::Watcher, about: "near", temper: Temper::Any, text: "She always begins at ten. Have you ever heard her say one?" },
];

/// The middle of the round table; the neck of whoever is in her arms ends half a metre before it.
const TABLE: P3 = [0.0, 0.95, 0.10];
/// Where the bud hangs, and how far it comes down.
const HOOD: P3 = [0.0, 3.0, -0.40];
const FALL: f32 = 0.88;
const PETALS: usize = 9;
/// Her shoulder, her elbow from there, her wrist from there.
const SHOULDER: P3 = [0.30, 2.95, 1.00];
const ELBOW: P3 = [0.74, -0.70, -0.50];
const WRIST: P3 = [-0.06, -0.86, -0.92];

/// Linen that has been washed a great many times, and not lately.
fn linen(s: &Spec) -> Stuff {
    if s.house == 1 { S::RUBBER.weave(Weave::Strap) } else { S::SHELL.weave(Weave::Strap).into(S::BONE.ramp, 0.26, 12.0).run(0.30).polish(0.05) }
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let cloth = linen(s);
    k.bone("you", [0.0, 1.55, -4.0]);
    // ---- the step she stands on, and a mat for whoever comes to say good night
    k.stand([0.0, 0.0, 0.30], [2.2, 0.10, 2.3], if black { S::PLATE_DARK } else { S::ENAMEL_GREEN.lit(0.7) }).clad(F::Top, S::TREAD);
    k.stand([0.0, 0.10, -0.98], [1.0, 0.025, 0.42], S::HIDE);
    // ---- her back: a spine that comes out of the floor and bows over
    k.lathe([0.0, 0.08, 1.28], [0.0, 1.0, 0.0], &[[0.46, 0.0], [0.40, 0.16], [0.22, 0.34], [0.17, 0.52]], 10, S::BLACK_IRON);
    k.spine(&[[0.0, 0.45, 1.30], [0.0, 1.5, 1.50], [0.0, 2.6, 1.38], [0.0, 3.25, 1.00], [0.0, 3.52, 0.50]], [0.0, 0.0, 1.0], 0.40, 0.25, bone);
    k.both(|k| {
        k.gut(&[(Vec3::new(0.30, 0.2, 1.30), 0.10), (Vec3::new(0.26, 1.3, 1.36), 0.075), (Vec3::new(0.30, 2.4, 1.30), 0.095), (Vec3::new(0.24, 3.1, 0.95), 0.06), (Vec3::new(0.10, 3.48, 0.55), 0.035)], 7, S::SINEW_DARK);
        k.hose_still(&[[0.16, 0.4, 1.12], [0.20, 1.4, 1.24], [0.14, 2.3, 1.16], [0.20, 3.0, 0.90]], 0.045, S::HOSE);
        // ---- a collar bone, and the blade of a shoulder
        k.gut(&[(Vec3::new(0.05, 3.05, 1.12), 0.075), (Vec3::new(0.20, 3.08, 0.98), 0.055), (Vec3::new(0.34, 2.98, 0.98), 0.085)], 7, bone);
        k.loft(&[([0.20, 2.98, 1.20], [0.16, 0.10], 2.4), ([0.26, 2.74, 1.30], [0.34, 0.08], 2.4), ([0.22, 2.42, 1.32], [0.10, 0.05], 2.2)], [0.0, 1.0, 0.0], 8, bone);
    });
    k.ribs([0.0, 2.02, 1.28], [0.0, 2.84, 1.16], [0.0, 0.0, 1.0], 4, 1.02, 0.66, 0.036, bone);
    // ---- the gown hangs from her shoulders, and is open in front: there is only her back in it
    let folds = [(0.24f32, 0.30f32, 1.18f32, 1.36f32), (0.36, 0.50, 1.06, 1.22), (0.44, 0.66, 1.16, 1.42), (0.50, 0.84, 1.02, 1.20), (0.52, 0.98, 1.10, 1.36)];
    for x in [-1.0f32, 1.0] {
        for (i, w) in folds.windows(2).enumerate() {
            let hem = 0.12 + 0.10 * ((i * 7 + if x > 0.0 { 3 } else { 0 }) % 4) as f32;
            k.quad([Vec3::new(x * w[0].0, 2.92, w[0].2), Vec3::new(x * w[0].1, hem, w[0].3), Vec3::new(x * w[1].1, hem + 0.06, w[1].3), Vec3::new(x * w[1].0, 2.90, w[1].2)], None, cloth.lit(if black { 0.9 } else { 0.62 }));
        }
    }
    // ---- in her breast a clock: a wheel, and what swings under it
    k.beam([0.0, 2.92, 1.10], [0.0, 2.92, 0.70], 0.05, 0.06, S::IRON);
    k.part("wheel", [0.0, 2.90, 0.76], |k| k.gear([0.0; 3], [0.0, 0.0, 1.0], 0.13, 15, 0.035, 0.03, S::BRASS));
    k.part("pend", [0.0, 2.90, 0.70], |k| { k.tube([0.0; 3], [0.0, -0.66, 0.0], 0.011, 5, S::BRASS); k.lathe([0.0, -0.66, 0.03], [0.0, 0.0, -1.0], &[[0.02, 0.0], [0.105, 0.02], [0.105, 0.045], [0.02, 0.065]], 12, S::BRASS); });
    // ---- a keel from her breast to where the bud hangs; three tubes to a side that draw out of each other
    k.gut(&[(Vec3::new(0.0, 3.10, 1.05), 0.09), (Vec3::new(0.0, 3.22, 0.50), 0.070), (Vec3::new(0.0, 3.42, 0.0), 0.060), (Vec3::new(0.0, 3.44, -0.36), 0.075)], 8, bone);
    k.both(|k| { k.gut(&[(Vec3::new(0.28, 3.0, 0.98), 0.020), (Vec3::new(0.20, 3.22, 0.35), 0.030), (Vec3::new(0.05, 3.42, -0.25), 0.015)], 5, S::SINEW); });
    k.cube([0.0, 3.42, HOOD[2]], [0.44, 0.10, 0.14], S::IRON);
    // (a night-light in her breast: she is lit from below, and so is the cap)
    k.part("night", [0.0, 3.02, 0.62], |k| { k.tube([0.0, 0.20, 0.0], [0.0, 0.06, 0.0], 0.03, 6, S::IRON); k.lathe([0.0, 0.08, 0.0], [0.0, -1.0, 0.0], &[[0.03, 0.0], [0.055, 0.05], [0.035, 0.12], [0.004, 0.14]], 7, if black { S::LAMP_RED } else { S::LAMP_AMBER }); k.lamp([0.0, 0.02, -0.34], if black { [1.0, 0.16, 0.08] } else { [1.0, 0.62, 0.30] }, 2.6); });
    for x in [-0.16f32, 0.16] { k.tube([x, 3.40, HOOD[2]], [x, 3.10, HOOD[2]], 0.037, 6, S::IRON); }
    for i in 0..3 {
        let r = 0.030 - 0.006 * i as f32;
        k.part(&format!("draw{i}"), [0.0, 3.40, HOOD[2]], |k| { for x in [-0.16f32, 0.16] { k.tube([x, -0.26, 0.0], [x, 0.02, 0.0], r, 6, S::ROD); k.tube([x, -0.26, 0.0], [x, -0.235, 0.0], r + 0.006, 6, S::IRON); } });
    }
    bud(k, bone);
    nurse(k, s, bone, cloth);
    for x in [-1.0f32, 1.0] { arm(k, x, bone, cloth); }
    bedside(k, s);
    // ---- two thin arms. One hangs behind the bud and has the key; the other before it, from the end of the yoke, and is for the rest: a lid, a lock of hair
    k.beam([0.0, 3.14, 0.34], [0.68, 3.14, 0.34], 0.07, 0.07, S::IRON);
    k.gut(&[(Vec3::new(0.0, 3.43, -0.40), 0.045), (Vec3::new(-0.38, 3.46, -0.42), 0.032), (Vec3::new(-0.62, 3.38, -0.38), 0.036), (Vec3::new(-0.62, 3.18, -0.36), 0.050)], 7, bone);
    k.bare = true;
    for (n, foot, home, size, look, tool) in [("key", [0.62f32, 3.12f32, 0.34f32], [0.52f32, 2.18f32, 0.32f32], [1.0, 0.96], Look::Insect, Tool::Key(0.16)), ("tip", [-0.62, 3.20, -0.36], [-0.88, 2.62, -0.78], [1.05, 1.02], Look::Bone, Tool::Bare(0.17))] {
        // (where it hangs when it is not wanted is a place that moves a little)
        k.bone(&format!("at.{n}"), home);
        let a = k.arm(n, foot, [180.0, 0.0, 0.0], Size { upper: size[0], fore: size[1], heft: 0.085 }, look, tool);
        k.at_home(a, [home[0] - foot[0], foot[1] - home[1], foot[2] - home[2]], [0.0, 1.0, -0.15]);
    }
    let t = k.arms[1].tool;
    k.on(t, |k| { k.gut(&[(Vec3::new(0.0, -0.04, 0.0), 0.018), (Vec3::new(0.0, -0.10, -0.012), 0.015), (Vec3::new(0.0, -0.145, 0.0), 0.012)], 6, bone); k.gut(&[(Vec3::new(0.0, -0.135, 0.0), 0.016), (Vec3::new(0.0, -0.160, 0.0), 0.017), (Vec3::new(0.0, -0.174, 0.0), 0.010)], 6, S::HIDE); });
    k.bare = false;
    k.block([0.0, 0.0, 1.25], [1.3, 2.2, 0.8]);
    k.block([0.0, 0.0, 0.10], [0.9, 1.0, 0.9]);
    robin::build(k, s, TABLE);
}

/// The bud: a crown of iron, a light in it, nine petals with a quilted inside.
fn bud(k: &mut Bench, bone: Stuff) {
    let hood = k.part("hood", HOOD, |k| {
        k.lathe([0.0, 0.0, 0.0], [0.0, -1.0, 0.0], &[[0.05, -0.24], [0.11, -0.20], [0.27, -0.08], [0.31, 0.02], [0.27, 0.09], [0.12, 0.12]], 12, S::IRON);
        k.ring([0.0, -0.01, 0.0], 9, 0.305, |k, _| k.bolt([0.0; 3], [0.0, 0.0, -1.0], 0.022, S::STEEL));
        for x in [-0.16f32, 0.16] { k.tube([x, 0.02, 0.0], [x, 0.42, 0.0], 0.012, 6, S::ROD); }
        k.lathe([0.0, -0.10, 0.0], [0.0, -1.0, 0.0], &[[0.06, 0.0], [0.075, 0.03], [0.05, 0.07]], 8, S::LAMP_AMBER);
        k.lamp([0.0, -0.28, 0.0], [1.0, 0.76, 0.46], 2.4);
    });
    k.on(hood, |k| {
        let one = k.cast(|k| {
            k.loft(&[([0.0, 0.03, 0.0], [0.17, 0.045], 2.4), ([0.0, -0.20, -0.10], [0.27, 0.050], 2.4), ([0.0, -0.48, -0.13], [0.285, 0.045], 2.4), ([0.0, -0.74, -0.025], [0.20, 0.035], 2.4), ([0.0, -0.93, 0.125], [0.03, 0.02], 2.2)], [0.0, -1.0, 0.0], 8, bone);
            // (a rib down its back, and quilting inside)
            k.gut(&[(Vec3::new(0.0, 0.02, -0.03), 0.020), (Vec3::new(0.0, -0.22, -0.130), 0.017), (Vec3::new(0.0, -0.50, -0.155), 0.014), (Vec3::new(0.0, -0.78, -0.030), 0.009)], 5, S::SINEW_DARK);
            k.loft(&[([0.0, -0.04, 0.012], [0.15, 0.05], 2.6), ([0.0, -0.21, -0.075], [0.23, 0.055], 2.6), ([0.0, -0.48, -0.102], [0.245, 0.055], 2.6), ([0.0, -0.72, -0.006], [0.16, 0.045], 2.6)], [0.0, -1.0, 0.0], 8, S::SINEW);
        });
        for i in 0..PETALS {
            let a = i as f32 / PETALS as f32 * 360.0;
            let (sn, c) = a.to_radians().sin_cos();
            let b = k.bone_r(&format!("petal{i}"), [-sn * 0.26, -0.07, -c * 0.26], [0.0, a, 0.0]);
            k.on(b, |k| k.put_at(&one, [0.0; 3], [0.0; 3]));
        }
    });
    // what she feeds it through
    k.hose("cord", (0, [0.0, 3.16, 0.62], [0.0, -0.4, -1.0]), (hood, [0.0, 0.20, 0.06], [0.0, 1.0, 0.4]), 1.75, 0.040, S::HOSE);
}

/// Her head, and the cap: two wings of linen starched as stiff as tin. One of them has been broken, and mended.
fn nurse(k: &mut Bench, s: &Spec, bone: Stuff, cloth: Stuff) {
    let b = k.bone("nurse", [0.0, 3.56, 0.30]);
    k.on(b, |k| {
        k.gut(&[(Vec3::new(0.0, -0.06, 0.20), 0.10), (Vec3::new(0.0, 0.0, 0.06), 0.085), (Vec3::new(0.0, 0.05, -0.02), 0.075)], 8, bone);
        k.moved([0.0, 0.18, -0.04], |k| {
            throat::throat_in(k, 0, [0.0; 3], true, s.house);
            // ---- what the cap sits on: a plate behind the head, that touches nobody
            k.gut(&[(Vec3::new(0.0, -0.10, 0.10), 0.035), (Vec3::new(0.0, 0.06, 0.27), 0.030), (Vec3::new(0.0, 0.40, 0.30), 0.022)], 6, S::IRON);
            k.taper([0.0, 0.10, 0.28], [0.40, 0.03], [0.0, 0.66, 0.24], [0.52, 0.03], cloth);
            for x in [-1.0f32, 1.0] {
                let p = |a: f32, b: f32, c: f32| Vec3::new(x * a, b, c);
                // (from below and from above, further and further out)
                let droop = if x > 0.0 { 0.0 } else { -0.13 };
                let line = [(p(0.20, 0.10, 0.28), p(0.26, 0.66, 0.24)), (p(0.33, 0.12, 0.10), p(0.36, 0.76, 0.02)), (p(0.60, 0.26, -0.06), p(0.66, 0.88, -0.14)), (p(0.90, 0.40 + droop * 0.5, 0.0), p(1.00, 0.80 + droop, -0.06)), (p(1.10, 0.44 + droop, 0.16), p(1.14, 0.58 + droop, 0.13))];
                let torn = s.variant == 1 && x < 0.0;
                for (i, w) in line.windows(2).enumerate() {
                    if torn && i > 1 { k.gut(&[(w[0].1, 0.010), (w[1].1, 0.008)], 4, S::STEEL); k.gut(&[(w[0].0, 0.010), (w[1].0, 0.008)], 4, S::STEEL); continue; }
                    k.quad([w[0].1, w[0].0, w[1].0, w[1].1], None, cloth);
                }
                for w in line.windows(2) { k.gut(&[(w[0].1, 0.012), (w[1].1, 0.012)], 4, S::IRON); }
                if x < 0.0 && !torn { let (a, b) = line[2]; k.cube_r(((a + b) * 0.5 + Vec3::new(-0.02, 0.02, 0.0)).into(), [0.16, 0.12, 0.03], [0.0, 14.0, 20.0], S::STEEL); }
            }
            // over the crown, from the one wing to the other
            k.quad([Vec3::new(-0.36, 0.76, 0.02), Vec3::new(-0.26, 0.66, 0.24), Vec3::new(0.26, 0.66, 0.24), Vec3::new(0.36, 0.76, 0.02)], None, cloth);
            k.quad([Vec3::new(-0.30, 0.68, -0.20), Vec3::new(-0.36, 0.76, 0.02), Vec3::new(0.36, 0.76, 0.02), Vec3::new(0.30, 0.68, -0.20)], None, cloth);
        });
    });
}

/// One of her arms, as it lies round somebody: three joints, and three ribs for a hand.
fn arm(k: &mut Bench, x: f32, bone: Stuff, cloth: Stuff) {
    let n = |s: &str| format!("{s}.{}", if x < 0.0 { "l" } else { "r" });
    let m = |p: P3| [x * p[0], p[1], p[2]];
    let (e, w) = (m(ELBOW), m(WRIST));
    let up = k.part(&n("arm"), m(SHOULDER), |k| {
        k.lathe([-x * 0.09, 0.0, 0.0], [x, 0.0, 0.0], &[[0.06, 0.0], [0.105, 0.03], [0.105, 0.13], [0.06, 0.16]], 8, S::IRON);
        k.gut(&[(Vec3::ZERO, 0.075), (Vec3::new(x * 0.26, -0.16, -0.10), 0.052), (Vec3::new(x * 0.54, -0.44, -0.28), 0.050), (Vec3::from(e), 0.080)], 8, bone);
        k.gut(&[(Vec3::new(x * 0.04, 0.05, 0.05), 0.014), (Vec3::new(x * 0.34, -0.10, -0.08), 0.030), (Vec3::new(x * 0.70, -0.58, -0.42), 0.012)], 5, S::SINEW);
        // a sleeve, as far as it goes
        k.quad([Vec3::new(x * 0.10, 0.05, 0.04), Vec3::new(x * 0.18, -0.52, 0.02), Vec3::new(x * 0.58, -0.98, -0.30), Vec3::new(x * 0.60, -0.46, -0.34)], None, cloth);
    });
    let fore = k.on(up, |k| k.part(&n("fore"), e, |k| {
        k.lathe([-x * 0.09, 0.0, 0.0], [x, 0.0, 0.0], &[[0.05, 0.0], [0.085, 0.03], [0.085, 0.15], [0.05, 0.18]], 8, S::IRON);
        k.gut(&[(Vec3::ZERO, 0.070), (Vec3::new(x * 0.05, -0.24, -0.20), 0.045), (Vec3::new(x * 0.04, -0.58, -0.58), 0.036), (Vec3::from(w), 0.052)], 7, bone);
        k.gut(&[(Vec3::new(0.0, 0.0, 0.07), 0.012), (Vec3::new(x * 0.02, -0.34, -0.16), 0.024), (Vec3::new(-x * 0.03, -0.80, -0.80), 0.009)], 5, S::SINEW);
        k.quad([Vec3::new(0.0, -0.02, 0.0), Vec3::new(0.0, -0.46, 0.05), Vec3::new(x * 0.03, -0.92, -0.42), Vec3::new(x * 0.03, -0.60, -0.62)], None, cloth);
    }));
    k.on(fore, |k| {
        k.part(&n("palm"), w, |k| {
            k.loft(&[([0.0, 0.05, 0.05], [0.09, 0.09], 2.4), ([-x * 0.05, -0.05, -0.08], [0.10, 0.17], 2.4), ([-x * 0.13, -0.10, -0.19], [0.07, 0.20], 2.4)], [-x * 0.4, -0.2, -0.9], 8, bone);
            for i in 0..3 {
                let y = 0.085 - 0.085 * i as f32;
                let l = 1.0 - 0.10 * (i as f32 - 1.0).abs();
                k.gut(&[(Vec3::new(-x * 0.12, -0.10 + y, -0.18), 0.026), (Vec3::new(-x * 0.30 * l, -0.16 + y * 1.3, -0.38 * l), 0.024), (Vec3::new(-x * 0.52 * l, -0.24 + y * 1.5, -0.47 * l), 0.017), (Vec3::new(-x * 0.70 * l, -0.29 + y * 1.4, -0.42 * l), 0.006)], 6, bone);
            }
        });
    });
}

/// What stands beside a bed: a cabinet, a lamp with a cloth shade, a clock with two bells; and a slate with names, and the hour at which they are to be woken. Most have none.
fn bedside(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let wood = if black { S::PLATE_DARK } else { S::ENAMEL_GREEN };
    let at = [-0.90f32, 0.10, -0.62];
    k.stand(at, [0.46, 0.80, 0.38], wood).panel(F::Front, 0.06);
    k.stand([at[0], 0.90, at[2]], [0.52, 0.035, 0.44], S::HIDE);
    k.part("drawer", [at[0], 0.72, at[2] - 0.18], |k| { k.cube([0.0, 0.0, 0.0], [0.36, 0.17, 0.05], wood); k.tube([0.0, 0.0, -0.02], [0.0, 0.0, -0.06], 0.022, 6, if black { S::STEEL } else { S::BRASS }); });
    k.lathe([at[0] - 0.06, 0.93, at[2] + 0.04], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.09, 0.02], [0.022, 0.05], [0.018, 0.20], [0.030, 0.22], [0.014, 0.25], [0.014, 0.36]], 8, if black { S::BLACK_IRON } else { S::BRASS });
    k.part("shade", [at[0] - 0.06, 1.24, at[2] + 0.04], |k| {
        k.lathe([0.0, -0.10, 0.0], [0.0, 1.0, 0.0], &[[0.185, 0.0], [0.115, 0.23]], 10, if black { S::LAMP_COLD.lit(0.55) } else { S::LAMP_AMBER.lit(0.80) });
        k.lathe([0.0, -0.115, 0.0], [0.0, 1.0, 0.0], &[[0.195, 0.0], [0.190, 0.022]], 10, S::HIDE);
        k.lathe([0.0, 0.118, 0.0], [0.0, 1.0, 0.0], &[[0.122, 0.0], [0.116, 0.022]], 10, S::HIDE);
        k.lamp([0.0, 0.02, -0.30], if black { [0.55, 0.75, 1.0] } else { [1.0, 0.72, 0.38] }, 3.2);
    });
    k.part("pull", [at[0] + 0.05, 1.12, at[2] - 0.06], |k| { k.tube([0.0; 3], [0.0, -0.10, 0.0], 0.005, 4, S::BRASS); k.lathe([0.0, -0.10, 0.0], [0.0, -1.0, 0.0], &[[0.004, 0.0], [0.013, 0.012], [0.004, 0.026]], 6, S::BRASS); });
    k.part("alarm", [at[0] + 0.14, 0.935, at[2] - 0.08], |k| {
        k.both(|k| { k.tube([0.05, 0.0, 0.0], [0.035, 0.04, 0.0], 0.010, 5, S::BRASS); k.lathe([0.045, 0.17, 0.0], [0.4, 1.0, 0.0], &[[0.045, 0.0], [0.030, 0.026], [0.004, 0.034]], 7, S::BRASS); });
        k.lathe([0.0, 0.10, 0.04], [0.0, 0.0, -1.0], &[[0.078, 0.0], [0.084, 0.02], [0.078, 0.075]], 12, S::BRASS).clad(F::Ends, S::ENAMEL.rust(0.02, 3.0));
        k.beam([0.0, 0.10, -0.040], [0.0, 0.155, -0.040], 0.010, 0.006, S::BLACK_IRON);
        k.beam([0.0, 0.10, -0.040], [0.034, 0.085, -0.040], 0.010, 0.006, S::BLACK_IRON);
    });
    // ---- the slate
    k.turned([0.86, 0.10, -0.86], [-10.0, 14.0, 0.0], |k| {
        k.cube([0.86, 0.56, -0.86], [0.80, 0.86, 0.05], S::HIDE).inlay(F::Front, 0.05, S::OIL.polish(0.2)).draw(F::Front, |t, _| {
            let chalk = [186, 184, 172, 255];
            for (i, (who, when)) in [("ANN", "6"), ("ROSE", "-"), ("M 14", "-"), ("IDA", "-")].into_iter().enumerate() {
                let y = 3 + i as i32 * 6;
                t.write(3, y, who, 1, chalk);
                t.write(20, y, when, 1, chalk);
            }
        });
        for x in [-0.34f32, 0.34] { k.beam([0.86 + x, 0.0, -0.80], [0.86 + x * 0.8, 1.02, -0.83], 0.04, 0.04, S::HIDE); }
    });
}

/// How her arms lie when they hold the bud, joint by joint (shoulder, elbow, wrist), in degrees about x, y and z; all noughts is how they were made: round somebody.
const HOLD: [P3; 3] = [[61.0, -9.0, 21.0], [-80.0, -34.0, -25.0], [43.0, -4.0, 2.0]];
const PETAL: [&str; PETALS] = ["petal0", "petal1", "petal2", "petal3", "petal4", "petal5", "petal6", "petal7", "petal8"];
/// The petal before the face, and the one behind that the key comes in by.
const FRONT: usize = 0;
const DOOR: usize = 5;
/// How far the clock in her breast swings.
const SWING: f32 = 15.0;

/// Her parts, by number.
struct Her { arms: [[Id; 3]; 2], hood: Id, draw: [Id; 3], petals: [Id; PETALS], nurse: Id, pend: Id, wheel: Id, pull: Id, alarm: Id, bulb: usize, lamp: usize, night: usize, key: usize, tip: usize, at: [Id; 2], you: Id }
impl Her {
    fn of(rig: &Rig) -> Her {
        let b = |n: &str| rig.bone(n);
        let lamp = |n: &str| { let b = rig.bone(n); rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0) };
        Her {
            arms: [[b("arm.l"), b("fore.l"), b("palm.l")], [b("arm.r"), b("fore.r"), b("palm.r")]], hood: b("hood"), draw: [b("draw0"), b("draw1"), b("draw2")], petals: PETAL.map(b),
            nurse: b("nurse"), pend: b("pend"), wheel: b("wheel"), pull: b("pull"), alarm: b("alarm"), bulb: lamp("hood"), lamp: lamp("shade"), night: lamp("night"), key: rig.arm("key"), tip: rig.arm("tip"),
            at: [b("at.key"), b("at.tip")], you: b("you"),
        }
    }
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    throat::alive(rig, p, n, 0);
    robin::habit(rig, p, n);
    let h = Her::of(rig);
    let (c, sd) = (n.clock, n.seed as u64);
    let m = &n.heads[0];
    if let Some(e) = n.eyes { p.slide(h.you, e - Vec3::from(rig.bones[h.you as usize].rest.translation)); }
    // ---- the clock in her breast: it beats as the house does
    let b = n.run / BEAT;
    p.turn(h.pend, Vec3::Z, SWING * (b * PI).cos());
    p.turn(h.wheel, Vec3::Z, -24.0 * (b.floor() + Ease::Snap.at(b.fract() * 3.0)));
    // ---- somebody has come: she looks up at once, for two seconds, and every now and then as long as they stay
    let near = n.clocks.near;
    let glance = if near < 0.0 { since(near, 1.0, 0.8) } else { let u = if near < 2.4 { near } else { (near - 2.4).rem_euclid(8.5 + (sd % 5) as f32) - 6.0 }; (u / 0.35).clamp(0.0, 1.0) * ((2.4 - u) / 0.6).clamp(0.0, 1.0) };
    let stays = since(near, 0.4, 1.2);
    let look = if n.t.is_none() { glance.max(stays * 0.85) } else { glance };
    let from = Vec3::new(0.0, 3.80, 0.24);
    let (yaw, pitch) = n.eyes.map_or((0.0, -20.0), |e| { let d = e - from; ((-d.x).atan2(-d.z).to_degrees().clamp(-52.0, 52.0), d.y.atan2(d.x.hypot(d.z)).to_degrees().clamp(-30.0, 4.0)) });
    let k = look * look * (3.0 - 2.0 * look);
    let bent = -27.0 + stir(c * 0.21, sd ^ 3) * 2.5 - 3.0 * m.mute;
    p.turn(h.nurse, Vec3::X, bent + (pitch * 0.9 - bent) * k);
    p.turn(h.nurse, Vec3::Y, (stir(c * 0.13, sd ^ 5) * 5.0 + if m.cross > 0.4 { 11.0 } else { 0.0 }) * (1.0 - k) + yaw * k);
    // (glad, she lays her head on one side)
    p.turn(h.nurse, Vec3::Z, stir(c * 0.17, sd ^ 7) * 2.0 + 7.0 * m.glad.max(0.0) * if (c / 23.0).fract() < 0.5 { 1.0 } else { -1.0 } * ((c / 23.0 * 2.0).fract() * 12.0).min(1.0));
    if m.fear > 0.5 { p.turn(h.nurse, Vec3::Z, stir(c * 11.0, sd ^ 9) * 1.3 * m.fear); }
    // ---- there would be room: the bud sinks a little and opens, and one sees how it is lined; her hands let go of it; the lamp turns itself down
    let free = if n.t.is_none() { 1.0 } else { 0.0 };
    let asks = free * since(near, 1.5, 2.6);
    let breath = (c * 0.8 + sd as f32).sin();
    let sink = -0.34 * asks + 0.012 * breath * n.rate;
    p.slide(h.hood, Vec3::Y * sink);
    for (i, d) in h.draw.into_iter().enumerate() { p.slide(d, Vec3::Y * sink.min(0.0) * (i + 1) as f32 / 4.0); }
    for (i, q) in h.petals.into_iter().enumerate() {
        let late = (asks * 1.6 - 0.6 * ((i * 4 % PETALS) as f32 / PETALS as f32)).clamp(0.0, 1.0);
        p.turn(q, Vec3::X, 2.0 + 1.6 * (c * 0.8 + sd as f32 - 0.5 + i as f32 * 0.35).sin() + 27.0 * late * late * (3.0 - 2.0 * late));
    }
    p.lamp[h.bulb] = 0.34 + 0.05 * stir(c * 3.0, sd ^ 11) + 0.75 * asks;
    p.lamp[h.lamp] = (0.92 + 0.06 * stir(c * 2.3, sd ^ 13)) * (1.0 - 0.55 * asks);
    p.slide(h.pull, Vec3::NEG_Y * 0.045 * asks * (1.0 - asks) * 4.0);
    p.turn(h.pull, Vec3::X, stir(c * 0.9, sd ^ 15) * 5.0);
    p.lamp[h.night] = 0.62 + 0.10 * (b * PI).cos().abs() + 0.05 * stir(c * 4.0, sd ^ 17);
    // ---- her arms: they hold it, and now and then a hand lays a petal straight
    for (i, a) in h.arms.into_iter().enumerate() {
        let x = if i == 0 { -1.0 } else { 1.0 };
        let u = (c / 19.0 + i as f32 * 0.5 + sd as f32 * 0.13).fract() * 19.0;
        let lays = ((u / 1.2).clamp(0.0, 1.0) * ((3.4 - u) / 1.1).clamp(0.0, 1.0)) * (1.0 - asks);
        let lets = 1.0 - 0.20 * asks;
        for (q, (b, v)) in a.into_iter().zip(HOLD).enumerate() {
            let own = [stir(c * 0.23, sd ^ (q as u64 * 7 + i as u64)) * 1.2, 0.0, 0.0];
            let more = match q { 1 => [0.0, -5.0 * lays, 0.0], 2 => [7.0 * lays * (u * 5.0).sin(), 13.0 * lays - 26.0 * asks, 0.0], _ => [0.0; 3] };
            for (ax, v, o, m) in [(Vec3::X, v[0], own[0], more[0]), (Vec3::Y, x * v[1], own[1], x * more[1]), (Vec3::Z, x * v[2], own[2], x * more[2])] { p.turn(b, ax, v * lets + o + m); }
        }
    }
    // ---- and the two thin ones cannot keep still
    for (i, (b, a)) in h.at.into_iter().zip([h.key, h.tip]).enumerate() {
        let s = sd ^ (i as u64 + 1) * 31;
        let far = 0.030 + 0.05 * (stir(c * 0.11, s) - 0.3).max(0.0);
        p.slide(b, Vec3::new(stir(c * 0.6, s ^ 1), stir(c * 0.5, s ^ 2) * 0.8, stir(c * 0.55, s ^ 3)) * far);
        p.turn(b, Vec3::X, stir(c * 0.7, s ^ 4) * 14.0);
        let (at, way) = (Spot::On(b, Vec3::ZERO), Way::With(b, Vec3::new(0.0, -1.0, -0.15)));
        p.reach[a] = Some(crate::rig::Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: stir(c * 0.4, s ^ 5) * 40.0, open: 0.4, shake: Vec3::ZERO });
    }
}

// ------------------------------------------------------------------------------------------------ what she does

/// Some of what she says is a number.
const NUMBER: [&str; 11] = ["nought", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
const FACE: Spot = Spot::Limb(J::Face, Vec3::ZERO);
/// The hole for the key, on whichever side: behind, where the skull begins.
fn nape(x: f32) -> Spot {
    Spot::limb(J::Neck, [x * 0.05, 0.125, 0.165])
}
const FROM_BEHIND: Vec3 = Vec3::new(0.10, 0.65, 0.75);

impl Her {
    /// All that moves here belongs to the score; it begins as she stands: the bud shut in her hands, a little light in it.
    fn begins(&self, s: &mut Score) {
        for (i, a) in self.arms.into_iter().enumerate() {
            let x = if i == 0 { -1.0 } else { 1.0 };
            for (b, v) in a.into_iter().zip(HOLD) { s.mine(b); for (d, v) in [(Dof::RX, v[0]), (Dof::RY, x * v[1]), (Dof::RZ, x * v[2])] { s.set(b, d, v); } }
        }
        s.mine(self.hood);
        for b in self.draw { s.mine(b); }
        for b in self.petals { s.mine(b); s.set(b, Dof::RX, 2.0); }
        for l in [self.bulb, self.lamp] { s.mine_lamp(l); }
        s.lamp(self.bulb, 0.0, 0.01, 0.34);
        for (a, b) in [(self.key, self.at[0]), (self.tip, self.at[1])] { s.rests(a, Spot::On(b, Vec3::ZERO), Way::With(b, Vec3::new(0.0, -1.0, -0.15))); }
    }
    /// One of her arms goes from the bud (1) to whoever is there (0) or back, the shoulder first and the hand last. Says when.
    fn arm(&self, s: &mut Score, i: usize, t: f32, secs: f32, k: f32, e: Ease) -> f32 {
        let x = if i == 0 { -1.0 } else { 1.0 };
        for (q, (b, v)) in self.arms[i].into_iter().zip(HOLD).enumerate() {
            let q = if k < 0.5 { q } else { 2 - q };
            for (d, v) in [(Dof::RX, v[0]), (Dof::RY, x * v[1]), (Dof::RZ, x * v[2])] { s.go(b, d, t + secs * 0.12 * q as f32, secs * 0.76, v * k, e); }
        }
        s.hum_to(t, secs, "arm.on.mill.ram", Spot::On(self.arms[i][1], Vec3::ZERO), [0.14, 0.08], [0.7, 0.6]);
        s.sound(t + secs, "arm.mill.felt", Spot::On(self.arms[i][2], Vec3::ZERO), 0.3, 0.8);
        t + secs
    }
    /// Both, one a little after the other.
    fn round(&self, s: &mut Score, t: f32, secs: f32, k: f32, e: Ease) -> f32 {
        let late = s.dice.range(0.05, 0.45);
        let first = s.dice.below(2);
        self.arm(s, first, t, secs, k, e);
        self.arm(s, 1 - first, t + late, secs, k, e)
    }
    /// The bud comes down so far, or goes up again.
    fn falls(&self, s: &mut Score, t: f32, secs: f32, by: f32, e: Ease) -> f32 {
        for (i, b) in self.draw.into_iter().enumerate() { s.go(b, Dof::Y, t, secs, -by * (i + 1) as f32 / 4.0, e); }
        s.hum_to(t, secs, "arm.on.mill.winder", Spot::On(self.hood, Vec3::Y * 0.2), [0.30, 0.25], if by > 0.3 { [1.0, 0.8] } else { [0.8, 1.05] });
        s.go(self.hood, Dof::Y, t, secs, -by, e)
    }
    fn petal(&self, s: &mut Score, i: usize, t: f32, secs: f32, deg: f32, e: Ease) -> f32 {
        let q = s.go(self.petals[i], Dof::RX, t, secs, deg, e);
        let k = 1.0 + 0.04 * (i as f32 - 4.0);
        s.sound(if deg < 10.0 { q - 0.04 } else { t }, "arm.mill.petal", Spot::On(self.petals[i], Vec3::NEG_Y * 0.4), if deg < 10.0 { 0.40 } else { 0.25 }, k);
        q
    }
    /// They open, from one side or from both.
    fn opens(&self, s: &mut Score, t: f32, deg: f32, one: f32, step: f32, e: Ease) -> f32 {
        let (from, both) = (s.dice.below(PETALS), s.dice.chance(0.5));
        let mut end = t;
        for i in 0..PETALS {
            let k = if both { (i + 1) / 2 } else { i };
            let q = if both && i % 2 == 1 { (from + PETALS - k) % PETALS } else { (from + k) % PETALS };
            let d = deg * s.dice.range(0.9, 1.12);
            end = f32::max(end, self.petal(s, q, t + step * k as f32, one * s.dice.clone().range(0.85, 1.2), d, e));
        }
        end
    }
    /// They shut one after another, each when the one before has touched: all but the one before the face, which is left so far open; and the one behind, if the key is to come in by it. Says
    /// when the last has.
    fn shuts(&self, s: &mut Score, t: f32, one: f32, ajar: f32, door: f32) -> f32 {
        let mut order: Vec<usize> = (0..PETALS).filter(|i| *i != FRONT).collect();
        match s.dice.below(4) { 0 => {} 1 => order.reverse(), 2 => order.sort_by_key(|i| (*i as i32 - 4).abs()), _ => order.sort_by_key(|i| -(*i as i32 - 4).abs()) }
        order.push(FRONT);
        let mut t = t;
        for (k, i) in order.into_iter().enumerate() {
            let to = if i == FRONT { ajar } else if i == DOOR { door } else { 0.0 };
            if k + 1 == PETALS {
                // (the last one looks for its place)
                let q = self.petal(s, i, t + one * 0.4, one * 1.1, to + 11.0, Ease::Soft);
                let q = s.go(self.petals[i], Dof::RX, q, one * 0.6, to + 17.0, Ease::Soft);
                t = self.petal(s, i, q + one * 0.3, one * 1.5, to, Ease::Stalk);
            } else {
                let e = *s.dice.pick(&[Ease::Oil, Ease::Soft, Ease::Snap]);
                self.petal(s, i, t, one, to, e);
                t += one * s.dice.range(0.35, 0.7);
            }
        }
        t
    }
    /// The clock in her breast, for as long as the score lasts: it stands still from `hush[0]` to `hush[1]`.
    fn beats(&self, s: &mut Score, hush: Option<[f32; 2]>) {
        s.mine(self.pend);
        s.set(self.pend, Dof::RZ, SWING);
        let (mut t, mut to) = (0.0f32, -SWING);
        while t < s.long {
            if let Some([a, b]) = hush { if t + BEAT * 0.5 > a && t < b { t = b.max(t + 0.01); continue; } }
            s.go(self.pend, Dof::RZ, t, BEAT, to, Ease::Soft);
            s.sound(t, "arm.mill.tick", Spot::On(self.pend, Vec3::ZERO), 0.22, if to > 0.0 { 1.0 } else { 0.88 });
            to = -to;
            t += BEAT;
        }
    }
    /// The key comes from behind, makes sure, and is in; now and then it slips on the shell first, and she is so sorry.
    fn finds(&self, s: &mut Score, key: &mut crate::score::Hand, m: &Hands, x: f32, worn: f32) {
        let at = nape(x);
        let way = Vec3::new(FROM_BEHIND.x * x, FROM_BEHIND.y, FROM_BEHIND.z);
        s.point(key, Way::To(at), 0.5);
        s.comes_near(key, m, at, way, 0.30);
        s.makes_sure(key, m, at, way);
        if s.dice.chance(0.12 + 0.3 * worn) {
            s.to(key, at.off([x * 0.030, 0.035, -0.010]), m.secsish(0.22), Ease::In);
            s.sound(key.t, "arm.mill.slip", at, 0.35, 1.5);
            s.cue(key.t, What::Hurt(0.10));
            s.say(key.t + 0.15, Voice::Head, "sorry");
            s.to(key, at.off((way * 0.09).into()), m.secsish(0.35), Ease::Out);
            s.wait(key, m.secsish(0.35));
        }
        s.to(key, at, m.secsish(0.34), Ease::Oil);
        s.sound(key.t - 0.03, "arm.mill.head.key", at, 0.55, 1.0);
        s.cue(key.t, What::Dread(0.10));
    }
    /// So many degrees of a turn, and what comes of it.
    fn turns(&self, s: &mut Score, key: &mut crate::score::Hand, x: f32, deg: f32, secs: f32) {
        s.roll(key, deg, secs, Ease::Hit);
        s.sound(key.t + secs * 0.7, "arm.mill.keyturn", nape(x), 0.6, if deg.abs() < 60.0 { 1.25 } else { 1.0 });
        s.wait(key, secs);
    }
    /// It is drawn out again and goes home.
    fn leaves(&self, s: &mut Score, key: &mut crate::score::Hand, x: f32) {
        let way = Vec3::new(FROM_BEHIND.x * x, FROM_BEHIND.y, FROM_BEHIND.z);
        s.to(key, nape(x).off((way * 0.34).into()), 0.5, Ease::Soft);
        s.home(key, 0.9);
    }
    /// A small thing that nobody had asked for: a lock of hair, spectacles that are not there, dust on a cheek, a collar.
    fn tidies(&self, s: &mut Score, tip: &mut crate::score::Hand, m: &Hands, which: usize) {
        s.point(tip, Way::To(FACE), 0.4);
        s.sees(0, tip.t + 0.3, Some(Spot::On(self.at[1], Vec3::ZERO)));
        s.comes_near(tip, m, FACE.off([-0.06, 0.05, 0.0]), Vec3::new(-0.25, 0.2, -1.0), 0.24);
        s.say(tip.t - 0.2, Voice::Head, "tidy");
        match which {
            0 => { let at = FACE.off([-0.05, 0.10, -0.03]); s.wipes_up(tip, m, at, Vec3::new(-0.2, 0.3, -1.0)); }
            1 => {
                // both sides of the spectacles, and they are lifted off, and laid by the lamp
                for x in [-0.12f32, 0.12] { s.to(tip, FACE.off([x, 0.02, -0.02]), m.secsish(0.35), Ease::Soft); s.sound(tip.t, "arm.mill.tap", FACE, 0.15, 1.6); s.wait(tip, m.secsish(0.12)); }
                s.to(tip, FACE.off([0.0, 0.04, -0.20]), m.secsish(0.5), Ease::Soft);
                s.over(tip, Spot::at([-0.86, 1.08, -0.72]), m.secsish(1.0), Ease::Soft, [0.0, 0.15, -0.1]);
                s.sound(tip.t, "arm.mill.tap", Spot::at([-0.86, 0.95, -0.72]), 0.2, 0.9);
                s.to(tip, Spot::at([-0.80, 1.35, -0.60]), m.secsish(0.4), Ease::Soft);
            }
            2 => for i in 0..s.dice.int(2, 3) { let y = -0.05 + 0.015 * i as f32; s.to(tip, FACE.off([-0.12, y, -0.015]), m.secsish(0.25), Ease::Soft); s.to(tip, FACE.off([-0.04, y - 0.02, -0.018]), m.secsish(0.40), Ease::Soft); },
            _ => { for x in [-0.07f32, 0.07] { s.to(tip, Spot::limb(J::Neck, [x, 0.05, -0.13]), m.secsish(0.4), Ease::Soft); s.to(tip, Spot::limb(J::Neck, [x, 0.02, -0.12]), 0.12, Ease::Hit); s.sound(tip.t, "arm.mill.tap", FACE, 0.12, 1.1); } }
        }
        s.to(tip, FACE.off([-0.20, 0.16, -0.26]), m.secsish(0.4), Ease::Out);
    }
    /// The rubber tip draws a lid down, and rests on it until it stays.
    fn draws_down(&self, s: &mut Score, tip: &mut crate::score::Hand, m: &Hands, eye: usize, from: f32) {
        let x = if eye == 0 { -0.075 } else { 0.075 };
        s.point(tip, Way::To(FACE.off([x, 0.0, 0.05])), 0.3);
        s.to(tip, FACE.off([x, 0.060, -0.045]), m.secsish(0.55), Ease::Soft);
        s.to(tip, FACE.off([x, 0.050, -0.008]), m.secsish(0.18), Ease::Soft);
        let long = m.secsish(0.60);
        for i in 0..4 { let k = (i + 1) as f32 / 4.0; s.lid(0, eye, tip.t + long * i as f32 / 4.0, long / 4.0, Some(from * (1.0 - k))); }
        s.to(tip, FACE.off([x, -0.030, -0.008]), long, Ease::Oil);
        s.wait(tip, m.secsish(0.12 + 0.3 * m.cruel));
        s.to(tip, FACE.off([x, -0.02, -0.09]), m.secsish(0.25), Ease::Out);
    }
}
/// The next beat of the house from then on.
fn beat(t: f32) -> f32 {
    (t / BEAT).ceil() * BEAT
}
/// Nobody is behind these eyes, from the first.
fn dark(s: &mut Score, lids: f32) {
    s.power(0, 0.0, 0.0, Some(0.0));
    for e in 0..2 { s.lid(0, e, 0.0, 0.0, Some(lids)); }
    s.fight(0, 0.0, 0.0, 0.0);
}
/// They are put out: what burns there sinks, the head with it.
fn goes_out(s: &mut Score, rig: &Rig, t: f32, lids: f32, was: f32) {
    let last = s.dice.below(2);
    s.deed(t, Deed::Quiet);
    s.power(0, t, 0.0, Some(1.0));
    s.power(0, t + 0.05, s.dice.clone().range(0.7, 1.3), Some(0.0));
    for e in 0..2 { let l = t + if e == last { s.dice.range(0.1, 0.5) } else { 0.0 }; s.lid(0, e, l, 0.0, Some(was)); s.lid(0, e, l + 0.02, 0.7, Some(lids)); }
    s.fight(0, t, 0.5, 0.0);
    s.sees(0, t + 0.3, None);
    let a = s.dice.range(-5.0, 5.0f32).to_radians();
    s.perch(0, t + 0.12, 0.9, rig.at("robin.neck"), Quat::from_rotation_z(a) * Quat::from_rotation_x(-0.13), Ease::Soft);
    s.sound(t, "arm.mill.last", FACE, 0.6, s.dice.clone().range(0.94, 1.06));
}
/// And lit again: a flicker, both eyes not together; then they look for whoever they saw last.
fn comes_on(s: &mut Score, rig: &Rig, t: f32, first: Spot) -> f32 {
    s.deed(t, Deed::Wake);
    s.power(0, t, 0.0, Some(0.0));
    let mut q = t;
    for _ in 0..s.dice.int(2, 4) { let long = s.dice.range(0.05, 0.14); let v = s.dice.range(0.5, 1.7); s.power(0, q, long * 0.3, Some(v)); s.power(0, q + long, 0.05, Some(0.1)); q += long + s.dice.range(0.06, 0.22); }
    s.power(0, q, 0.25, Some(1.0));
    let one = s.dice.below(2);
    for e in 0..2 {
        let mut l = q + if e == one { 0.0 } else { s.dice.range(0.15, 0.6) };
        for i in 0..s.dice.int(2, 4) { let v = [0.35, 0.10, 0.70, 0.30][i as usize % 4]; s.lid(0, e, l, 0.09, Some(v)); l += s.dice.range(0.10, 0.22); }
        s.lid(0, e, l, 0.20, Some(1.15));
        s.lid(0, e, l + 0.7, 0.4, Some(1.0));
        q = f32::max(q, l);
    }
    s.fight(0, q - 0.2, 0.8, 0.55);
    s.sees(0, q, Some(first));
    s.perch(0, q - 0.3, 0.7, rig.at("robin.neck"), Quat::IDENTITY, Ease::Snap);
    s.fx(t, 0.3, Fx::Crackle, nape(0.0), [0.0, 0.6, 1.0], 0.8);
    q + 0.3
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = robin::Robin::of(rig);
    let h = Her::of(rig);
    h.begins(&mut s);
    let t = d.comes(&mut s, rig, j);
    s.sees(0, 0.0, Some(Spot::On(h.hood, Vec3::NEG_Y * 0.3)));
    let (t, hush) = match j.option { 0 => good_night(&mut s, rig, &h, j, t), 1 => once(&mut s, rig, &h, j, t), 2 => half_way(&mut s, rig, &h, j, t), 3 => wakes(&mut s, rig, &h, j, t), _ => is_told(&mut s, rig, &h, j, t) };
    let e = d.goes(&mut s, t);
    s.sound(e - 0.45, "arm.mill.clip", Spot::On(d.cup, Vec3::Y * 0.1), 0.8, 1.0);
    h.beats(&mut s, hush);
    s.done()
}

/// She counts with them from ten. There are three ways of it: a petal shuts at every number; or all but one are shut, and the light goes down; or the bud only hangs over them, and a finger
/// goes down their forehead, once for each.
fn good_night(s: &mut Score, rig: &Rig, h: &Her, j: &Job, t0: f32) -> (f32, Option<[f32; 2]>) {
    let c = j.cruel;
    let worn = s.dice.range(0.1, 0.6);
    let m = Hands::new(c, worn, 1.35 - 0.60 * c);
    // (whoever only does it because it has to be done leaves out all that does not have to be)
    let fond = c > 0.33;
    let way = if fond { s.dice.weighted(&[1.0, 0.8, 0.8]) } else { s.dice.weighted(&[0.5, 1.0, 0.0]) };
    let x = s.dice.sign();
    let (mut key, mut tip) = (s.hand_at(h.key, t0 * 0.7), s.hand_at(h.tip, t0 - 0.3));
    let her = Spot::On(h.nurse, Vec3::new(0.0, 0.40, -0.25));
    let you = Spot::On(h.you, Vec3::ZERO);
    s.say(t0 - 0.2, Voice::Head, "goodnight");
    if !j.awake { dark(s, 0.45); }
    let mut t = t0;
    // ---- her arms: both come round them; or one, and the other hand stays on the bud; or she waits with it until they are gone
    let arms = if fond { s.dice.weighted(&[1.0, 0.8, 0.5]) } else { 2 };
    if fond {
        let e = *s.dice.pick(&[Ease::Oil, Ease::Stalk, Ease::Soft]);
        let mut order = [0usize, 1, 2];
        s.dice.shuffle(&mut order);
        for what in order {
            match what {
                0 if arms == 0 => { s.sees(0, t + 0.4, Some(Spot::On(h.arms[0][2], Vec3::ZERO))); t = h.round(s, t - 0.3, m.secsish(1.7), 0.0, e) - 0.5; }
                0 if arms == 1 => { let i = s.dice.below(2); s.sees(0, t + 0.4, Some(Spot::On(h.arms[i][2], Vec3::ZERO))); t = h.arm(s, i, t - 0.3, m.secsish(1.7), 0.0, e) - 0.5; }
                // the lamp is turned down first, as one does for anybody; it may go out altogether
                1 => {
                    s.go(h.pull, Dof::Y, t, 0.16, -0.05, Ease::Snap);
                    s.go(h.pull, Dof::Y, t + 0.2, 0.3, 0.0, Ease::Soft);
                    s.sound(t + 0.14, "arm.mill.tap", Spot::On(h.pull, Vec3::ZERO), 0.3, 1.8);
                    let to = *s.dice.pick(&[0.48, 0.48, 0.30, 0.04]);
                    s.lamp(h.lamp, t + 0.15, 0.9, to);
                    s.sees(0, t + 0.3, Some(Spot::at([-0.95, 1.25, -0.6])));
                    t += 0.9;
                }
                2 if s.dice.chance(0.35 + 0.6 * c) => { tip.t = tip.t.max(t - 0.3); let w = s.dice.below(4); h.tidies(s, &mut tip, &m, w); t = t.max(tip.t - 0.6); }
                _ => {}
            }
        }
        if way != 2 { s.home(&mut tip, 0.9); }
        if j.awake {
            s.say(t0 + 0.9, Voice::Victim, "howlong");
            s.say(t0 + 2.3, Voice::Head, "morning");
            s.sees(0, t0 + 2.4, Some(her));
        }
    }
    // ---- the bud opens over them, and comes down
    let by = if way == 2 { FALL * s.dice.range(0.40, 0.55) } else { FALL };
    let secs = m.secsish(s.dice.range(1.9, 2.6)) * if way == 2 { 0.7 } else { 1.0 };
    h.opens(s, t, 37.0, 0.6, 0.05, Ease::Soft);
    s.lamp(h.bulb, t, 0.8, 1.05);
    s.sees(0, t + 0.2, Some(Spot::On(h.hood, Vec3::NEG_Y * 0.1)));
    s.cue(t + 0.6, What::Dread(0.15 + 0.15 * c));
    t += 0.35;
    if s.dice.chance(0.10 + 0.25 * worn) && way != 2 {
        // (the cord catches: it hangs a hand above them, and she says that she is so sorry)
        let q = h.falls(s, t, secs * 0.7, FALL * 0.72, Ease::Hit);
        s.sound(q - 0.1, "arm.mill.strain", Spot::On(h.hood, Vec3::Y * 0.2), 0.4, 1.4);
        s.go(h.hood, Dof::RX, q - 0.1, 0.25, 5.0, Ease::Out);
        s.go(h.hood, Dof::RX, q + 0.2, 0.5, -3.0, Ease::Soft);
        s.go(h.hood, Dof::RX, q + 0.7, 0.6, 0.0, Ease::Soft);
        s.say(q + 0.3, Voice::Head, "sorry");
        t = h.falls(s, q + 1.3 + c, secs * 0.35, FALL, Ease::Drop);
        s.cue(t, What::Dread(0.2));
    } else {
        let e = *s.dice.pick(&[Ease::Oil, Ease::Oil, Ease::Stalk, Ease::Notch(3)]);
        t = h.falls(s, t, secs, by, e);
    }
    // ---- one petal is left ajar before the face, for she likes to see them
    let ajar = if fond { s.dice.range(19.0, 30.0) } else { 0.0 };
    let shut = match way {
        1 if fond => h.shuts(s, t - 0.3, m.secsish(0.46), ajar, 24.0),
        1 => { for i in 0..PETALS { h.petal(s, i, t, 0.35, if i == DOOR { 22.0 } else { 0.0 }, Ease::Snap); } t + 0.4 }
        _ => t,
    };
    if j.awake { s.sees(0, shut - 0.5, Some(if s.dice.clone().chance(0.7) { you } else { her })); }
    key.t = key.t.max(t - 0.6);
    h.finds(s, &mut key, &m, x, worn);
    if way == 1 { h.petal(s, DOOR, key.t - 0.1, 0.4, 13.0, Ease::Soft); }
    let brow = |k: f32| FACE.off([0.0, 0.13 - 0.12 * k, -0.018 - 0.012 * k]);
    if way == 2 {
        // (the finger is laid on their forehead)
        let from = Way::Body(J::Face, Vec3::new(0.35, -0.45, 1.0).normalize());
        s.point(&tip, from, 0.5);
        tip.t = tip.t.max(t - 0.8);
        s.comes_near(&mut tip, &m, brow(0.0), Vec3::new(-0.3, 0.4, -1.0), 0.18);
        s.to(&mut tip, brow(0.0), m.secsish(0.4), Ease::Soft);
    }
    let mut t = key.t.max(shut);
    // ---- "Count for me."
    let falls = if fond { *s.dice.pick(&[7usize, 5, 4, 4, 3, 2, 2]) } else { *s.dice.pick(&[8usize, 7, 7, 6]) };
    s.say(t + 0.3, Voice::Head, "count");
    if j.awake { s.deed(t + 1.0, Deed::Ask); s.say(t + 1.2, Voice::Victim, "count"); }
    t = beat(t.max(tip.t - 1.0) + if fond { 1.6 + 1.5 * c } else { 0.9 });
    // (somewhere on the way she may stop, and they think that it is over, or that she has forgotten them)
    let stops = if s.dice.chance(0.25 + 0.45 * c) { s.dice.int(falls as i32 + 1, 9) as usize } else { 99 };
    // (whoever fights counts ahead of her; and she has to begin again)
    let again = if s.dice.chance(j.fight * 0.45) && j.awake { s.dice.int(falls as i32 + 1, 8) as usize } else { 99 };
    let step = if fond { BEAT } else { BEAT * 0.5 };
    if fond && s.dice.chance(0.6) { s.sound(t - 0.2, "arm.mill.lullaby", Spot::On(h.pend, Vec3::ZERO), 0.35, 1.0); }
    // (which petals shut first: from behind, from the one side, or here and there; the one before the face is the last)
    let mut order: Vec<usize> = (0..PETALS).filter(|i| *i != FRONT).collect();
    match s.dice.below(3) { 0 => order.sort_by_key(|i| (*i as i32 * 2 - 9).abs()), 1 => {} _ => s.dice.shuffle(&mut order) }
    order.push(FRONT);
    let mut begun = false;
    let mut n = 10;
    let mut lids;
    loop {
        s.say(t, Voice::Head, NUMBER[n]);
        let k = (n - falls) as f32 / (10 - falls).max(1) as f32;
        s.lamp(h.bulb, t, 0.45, if way == 0 { 0.45 + 0.55 * k } else { 0.16 + 0.86 * k });
        if way == 1 { s.lamp(h.lamp, t, 0.45, if fond { 0.16 + 0.32 * k } else { 1.0 }); }
        let v = 0.34 + 0.66 * k;
        if j.awake { for e in 0..2 { s.lid(0, e, t + 0.1 + 0.07 * e as f32, 0.6, Some(v)); } }
        lids = v;
        if way == 0 && n < 10 { let i = order[9 - n]; h.petal(s, i, t - 0.05, 0.30, if i == DOOR { 13.0 } else { 0.0 }, *s.dice.clone().pick(&[Ease::Snap, Ease::Hit, Ease::Oil])); }
        if way == 2 {
            tip.t = tip.t.max(t);
            s.to(&mut tip, brow(1.0), step * 0.55, Ease::Soft);
            if n > falls { s.to(&mut tip, brow(0.4).off([0.0, 0.0, -0.05]), step * 0.15, Ease::Soft); s.to(&mut tip, brow(0.0), step * 0.18, Ease::Soft); }
        }
        if n == again && !begun {
            // ---- they were ahead of her
            s.say(t + 0.3, Voice::Victim, "counting");
            s.fight(0, t, 0.4, 1.0);
            for i in 0..3 { let a = [0.16f32, -0.13, 0.0][i]; s.perch(0, t + 0.3 * i as f32, 0.28, rig.at("robin.neck"), Quat::from_rotation_y(a), Ease::Snap); }
            for e in 0..2 { s.lid(0, e, t + 0.4, 0.2, Some(1.15)); }
            if way == 1 { h.petal(s, FRONT, t + 0.9, 0.5, ajar * 0.45, Ease::Hit); }
            // (all the petals stand open again: from the beginning)
            if way == 0 { for i in 0..PETALS { h.petal(s, i, t + BEAT * 1.6 + 0.04 * i as f32, 0.5, 37.0, Ease::Soft); } }
            s.say(t + BEAT * 1.7, Voice::Head, "begin");
            s.lamp(h.bulb, t + BEAT * 1.7, 0.5, 1.05);
            s.fight(0, t + BEAT * 2.0, 0.8, 0.4);
            t = beat(t + BEAT * 3.4);
            n = 10;
            begun = true;
            continue;
        }
        if n == stops {
            let w = s.dice.int(2, 3 + (c * 2.0) as i32) as f32;
            s.say(t + BEAT * 1.2, Voice::Head, "stops");
            if j.awake { for e in 0..2 { s.lid(0, e, t + BEAT * 1.1, 0.25, Some(1.0)); } s.say(t + BEAT * 2.0, Voice::Victim, "stops"); s.sees(0, t + BEAT, Some(Spot::On(h.hood, Vec3::NEG_Y * 0.1))); s.sees(0, t + BEAT * w, Some(you)); }
            t += BEAT * w;
        }
        if n == falls { break; }
        t += step;
        n -= 1;
    }
    // ---- and it falls: half a beat before the next one would have come
    let off = t + step * s.dice.range(0.45, 0.8);
    key.t = key.t.max(off - 0.16);
    h.turns(s, &mut key, x, 90.0, 0.22);
    goes_out(s, rig, off, if fond { lids.min(0.5) } else { 0.42 }, lids);
    s.lamp(h.bulb, off, 0.5, 0.0);
    let quiet = off + if fond { 1.5 + 1.8 * c } else { 0.7 };
    if way == 0 && fond {
        // (what was still open shuts all the same, one after the other: it has been begun)
        for (i, q) in order.iter().skip(10 - falls).enumerate() { h.petal(s, *q, off + 0.6 + 0.16 * i as f32, 0.4, if *q == DOOR { 13.0 } else { 0.0 }, Ease::Soft); }
    }
    // ---- the key goes, the petals open, and one sees who it was
    key.t = (quiet - 0.4).max(key.t);
    h.petal(s, DOOR, key.t, 0.3, 30.0, Ease::Soft);
    h.leaves(s, &mut key, x);
    if arms == 2 && fond { h.round(s, quiet + 0.4, m.secsish(1.8), 0.0, Ease::Oil); }
    let open = if fond { h.opens(s, quiet + if way == 0 { 0.6 } else { 0.0 }, 37.0, 0.55, m.secsish(0.10), Ease::Soft) } else { h.opens(s, quiet, 37.0, 0.3, 0.0, Ease::Snap) };
    let up = h.falls(s, open - 0.4, m.secsish(1.7), 0.0, Ease::Oil);
    h.opens(s, up - 0.7, 2.0, 0.6, 0.04, Ease::Soft);
    s.lamp(h.bulb, up - 0.4, 0.8, 0.34);
    let mut t = open + 0.3;
    if fond {
        // ---- their eyes are drawn shut for them, one after the other
        tip.t = tip.t.max(open - 0.2);
        let one = s.dice.below(2);
        for e in [one, 1 - one] { h.draws_down(s, &mut tip, &m, e, lids.min(0.5)); }
        if s.dice.chance(0.5) { s.wipes_up(&mut tip, &m, FACE.off([-0.04, 0.10, -0.03]), Vec3::new(-0.2, 0.3, -1.0)); }
        s.say(tip.t, Voice::Head, "after");
        s.home(&mut tip, 0.9);
        t = tip.t - 0.4;
        // (the lamp is left on, or it is not)
        let on = if s.dice.chance(0.6) { 1.0 } else { 0.12 };
        s.lamp(h.lamp, t - 1.0, 1.2, on);
        let a = h.round(s, t.max(up - 0.4), m.secsish(1.4), 1.0, Ease::Soft);
        t = a - 0.5;
    } else { s.lamp(h.lamp, t, 0.5, 1.0); s.say(open, Voice::Head, "after"); }
    (t.max(up - 0.3).max(key.t - 0.6), Some([off, off + 2.0 * BEAT]))
}

/// Without the name, without the lamp: a key, a quarter turn.
fn once(s: &mut Score, rig: &Rig, h: &Her, j: &Job, t0: f32) -> (f32, Option<[f32; 2]>) {
    let c = j.cruel;
    let worn = s.dice.range(0.1, 0.5);
    let m = Hands::new(c * 0.6, worn, 1.7 - 0.7 * c);
    let x = s.dice.sign();
    // it is on its way while they are still being turned to the front
    let mut key = s.hand_at(h.key, 0.1);
    s.sees(0, 0.0, Some(Spot::On(h.nurse, Vec3::new(0.0, 0.4, -0.25))));
    s.point(&key, Way::To(nape(x)), 0.4);
    s.to(&mut key, nape(x).off([x * 0.10, 0.42, 0.30]), t0 - 0.2, Ease::Oil);
    s.to(&mut key, nape(x).off([x * 0.02, 0.09, 0.09]), m.secsish(0.4), Ease::Snap);
    if s.dice.chance(0.15 + 0.3 * worn) { s.to(&mut key, nape(x).off([x * 0.03, 0.03, -0.01]), 0.14, Ease::In); s.sound(key.t, "arm.mill.slip", nape(x), 0.35, 1.5); s.to(&mut key, nape(x).off([x * 0.02, 0.07, 0.07]), 0.2, Ease::Out); }
    s.to(&mut key, nape(x), m.secsish(0.24), Ease::Hit);
    s.sound(key.t, "arm.mill.head.key", nape(x), 0.6, 1.1);
    if j.awake { s.say(key.t, Voice::Victim, "once"); } else { dark(s, 0.45); }
    if c > 0.4 {
        // ---- it is in; and there it stays for a while, and she has them look at her
        s.say(key.t + 0.2, Voice::Head, "once");
        s.sees(0, key.t + 0.6, Some(Spot::On(h.nurse, Vec3::new(0.0, 0.4, -0.25))));
        s.cue(key.t + 0.4, What::Dread(0.3));
        let w = s.dice.range(0.8, 1.2) * (0.8 + 2.2 * c);
        s.wait(&mut key, w);
    }
    if s.dice.chance(0.14) && j.awake {
        // ---- the wrong way: everything at once; and then the right way
        h.turns(s, &mut key, x, -70.0, 0.12);
        s.power(0, key.t - 0.05, 0.0, Some(2.0));
        s.shows(0, key.t - 0.05, 0.5, Feeling::Pain, 1.0);
        s.say(key.t, Voice::Victim, "shout");
        s.fx(key.t - 0.05, 0.4, Fx::Crackle, nape(x), [0.0, 0.5, 1.0], 1.2);
        s.cue(key.t, What::Hurt(0.6));
        s.wait(&mut key, 0.42);
        s.say(key.t + 0.5, Voice::Head, "sorry");
    }
    let off = key.t + 0.14;
    h.turns(s, &mut key, x, 90.0, 0.16);
    goes_out(s, rig, off, 0.62, 1.0);
    // (nobody draws these eyes shut; or somebody does one of them, in passing)
    if c > 0.55 || s.dice.chance(0.2) {
        let mut tip = s.hand_at(h.tip, off + 0.5);
        let e = s.dice.below(2);
        h.draws_down(s, &mut tip, &m, e, 0.62);
        s.home(&mut tip, 0.8);
        s.end(tip.t);
    }
    s.wait(&mut key, 0.25);
    h.leaves(s, &mut key, x);
    // the bud has opened one petal to see, and shuts it again
    let i = s.dice.below(PETALS);
    h.petal(s, i, off - 0.4, 0.4, 26.0, Ease::Stalk);
    h.petal(s, i, off + 0.9, 0.5, 2.0, Ease::Soft);
    (off + 0.9 + 0.8 * c, Some([off, off + BEAT]))
}

/// An eighth of a turn. The eyes fall shut, the voice is gone; and everything else is as it was.
fn half_way(s: &mut Score, rig: &Rig, h: &Her, j: &Job, t0: f32) -> (f32, Option<[f32; 2]>) {
    let c = j.cruel;
    let worn = s.dice.range(0.1, 0.5);
    let m = Hands::new(c, worn, 1.2 - 0.35 * c);
    let x = s.dice.sign();
    let lips = FACE.off([0.0, -0.085, -0.012]);
    let (mut key, mut tip) = (s.hand_at(h.key, t0 * 0.6), s.hand_at(h.tip, t0 - 0.5));
    h.round(s, t0 - 0.4, m.secsish(1.5), 0.0, Ease::Oil);
    s.lamp(h.lamp, t0 + 0.4, 1.0, 0.6);
    // ---- a finger on the lips
    let from = Way::Body(J::Face, Vec3::new(0.55, 0.05, 1.0).normalize());
    s.point(&tip, from, 0.5);
    s.comes_near(&mut tip, &m, lips, Vec3::new(-0.35, 0.05, -1.0), 0.22);
    s.sees(0, tip.t - 0.4, Some(Spot::On(rig.arms[h.tip].tool, Vec3::NEG_Y * 0.1)));
    s.say(tip.t - 0.1, Voice::Head, "hush");
    s.to(&mut tip, lips, m.secsish(0.5), Ease::Stalk);
    s.lips(0, tip.t, 0.1, Some(0.0));
    let there = tip.t;
    key.t = key.t.max(t0 - 0.2);
    h.finds(s, &mut key, &m, x, worn);
    let mut t = key.t.max(there + 0.4) + 0.3 + c;
    key.t = t;
    h.turns(s, &mut key, x, 45.0, 0.20);
    if s.dice.chance(0.35) {
        // ---- it hums on, behind the finger: another hair
        s.lips(0, key.t + 0.3, 0.2, Some(0.22));
        s.sound(key.t + 0.3, "arm.mill.reed", FACE, 0.3, 0.8);
        s.say(key.t + 0.7, Voice::Head, "sorry");
        s.wait(&mut key, 1.2);
        h.turns(s, &mut key, x, 58.0, 0.14);
        s.lips(0, key.t, 0.1, Some(0.0));
    }
    t = key.t;
    // the lids fall, and light still comes from under them
    for e in 0..2 { let l = t + 0.12 * e as f32; s.lid(0, e, l - 0.1, 0.0, Some(1.0)); s.lid(0, e, l, 0.45, Some(0.16)); s.lid(0, e, l + 0.8, 0.5, Some(0.05)); }
    s.power(0, t, 0.0, Some(1.0));
    s.power(0, t + 0.1, 0.8, Some(0.72));
    s.fight(0, t, 0.8, 0.12);
    s.sees(0, t + 0.2, None);
    s.perch(0, t + 0.1, 0.9, rig.at("robin.neck"), Quat::from_rotation_z(0.05 * x) * Quat::from_rotation_x(-0.07), Ease::Soft);
    s.deed(t + 0.6, Deed::Serve(0));
    tip.t = t + 0.5;
    s.to(&mut tip, lips.off([-0.05, 0.02, -0.16]), m.secsish(0.5), Ease::Soft);
    h.leaves(s, &mut key, x);
    // ---- "That one is asleep." A lid gives, a very little; the finger is laid on it until it keeps still
    s.say(tip.t + 0.3, Voice::Head, "asleep");
    let e = s.dice.below(2);
    let mut q = tip.t + 1.1;
    for _ in 0..s.dice.int(2, 3) { s.lid(0, e, q, 0.08, Some(0.20)); s.lid(0, e, q + 0.14, 0.10, Some(0.05)); q += s.dice.range(0.28, 0.5); }
    s.wait(&mut tip, 1.0);
    let at = FACE.off([if e == 0 { -0.075 } else { 0.075 }, -0.012, -0.010]);
    s.to(&mut tip, at.off([0.0, 0.03, -0.09]), m.secsish(0.4), Ease::Soft);
    s.to(&mut tip, at, m.secsish(0.35), Ease::Soft);
    s.wait(&mut tip, 0.6 + 1.6 * c);
    s.lid(0, e, tip.t - 0.4, 0.2, Some(0.0));
    s.home(&mut tip, 0.9);
    s.lamp(h.lamp, tip.t - 0.6, 0.8, 1.0);
    let a = h.round(s, tip.t - 0.7, m.secsish(1.3), 1.0, Ease::Soft);
    (a - 0.4, None)
}

/// Out of the dark with a jerk, and the lamp straight in the eyes.
fn wakes(s: &mut Score, rig: &Rig, h: &Her, j: &Job, t0: f32) -> (f32, Option<[f32; 2]>) {
    let c = j.cruel;
    let worn = s.dice.range(0.1, 0.5);
    let m = Hands::new(c * 0.5, worn, 1.25 - 0.2 * c);
    let x = s.dice.sign();
    dark(s, 0.0);
    let mut key = s.hand_at(h.key, t0 * 0.6);
    // ---- the bud first: whoever wakes is to wake in the dark
    h.opens(s, t0 - 0.9, 37.0, 0.5, 0.03, Ease::Soft);
    let e = *s.dice.pick(&[Ease::Oil, Ease::Hit]);
    let t = h.falls(s, t0 - 0.4, m.secsish(1.5), FALL, e);
    s.lamp(h.bulb, t0, 0.8, 0.0);
    let shut = h.shuts(s, t - 0.3, 0.22, 0.0, 22.0);
    key.t = key.t.max(t - 0.9);
    h.finds(s, &mut key, &m, x, worn);
    key.t = key.t.max(shut);
    // ---- a quarter of a turn; and one sees between the petals that something has caught
    let tries = 1 + s.dice.chance(0.30 + 0.2 * worn) as i32;
    let mut on = 0.0;
    for i in 0..tries {
        h.turns(s, &mut key, x, -90.0, 0.2);
        on = key.t;
        for k in 0..4 { let q = on + 0.09 * k as f32; s.lamp(h.bulb, q, 0.02, [1.6, 0.1, 1.2, 0.0][k]); }
        s.fx(on, 0.35, Fx::Crackle, Spot::limb(J::Head, [0.0, 0.0, 0.0]), [0.0, 1.0, 0.0], 1.4);
        s.sound(on, "arm.mill.spark", FACE, 0.5, 1.0);
        if i + 1 < tries {
            // ---- nothing. A slap on the housing, with the flat of the hand, and once more
            s.wait(&mut key, 1.0);
            s.say(key.t, Voice::Head, "slap");
            let i = s.dice.below(2);
            let (a, b, y) = (h.arms[i][1], h.arms[i][2], if i == 0 { -1.0f32 } else { 1.0 });
            let q = key.t + 0.3;
            h.round(s, q - 0.8, 1.0, 0.45, Ease::Soft);
            for (b, d, v) in [(a, Dof::RX, 2.0), (b, Dof::RY, y * 24.0)] { let was = s.now(b, d, q + 0.75); s.go(b, d, q + 0.75, 0.16, was - v * 3.0, Ease::Hit); s.go(b, d, q + 0.95, 0.5, was, Ease::Soft); }
            s.sound(q + 0.9, "arm.mill.felt", Spot::On(h.hood, Vec3::NEG_Y * 0.4), 0.9, 0.7);
            s.cue(q + 0.9, What::Jolt(0.05));
            s.go(h.hood, Dof::RZ, q + 0.88, 0.10, -y * 5.0, Ease::Out);
            s.go(h.hood, Dof::RZ, q + 1.0, 0.8, 0.0, Ease::Snap);
            s.roll(&key, 0.0, 0.3, Ease::Soft);
            h.round(s, q + 1.3, 1.0, 1.0, Ease::Soft);
            key.t = q + 1.5;
        }
    }
    // ---- they fly open, and there is the lamp, and a clock that rings
    let light = on + 0.55 + 0.7 * c;
    let first = Spot::On(h.nurse, Vec3::new(0.0, 0.40, -0.25));
    s.lamp(h.lamp, light - 0.1, 0.05, 2.0);
    s.lamp(h.lamp, light + 2.4, 1.2, 1.0);
    let open = h.opens(s, light, 38.0, 0.26, 0.0, Ease::Snap);
    s.sound(light, "arm.mill.threebells", Spot::On(h.alarm, Vec3::ZERO), 0.7, 1.9);
    for i in 0..22 { let q = light + 0.055 * i as f32; s.go(h.alarm, Dof::RZ, q, 0.05, if i == 21 { 0.0 } else if i % 2 == 0 { 5.0 } else { -5.0 }, Ease::Line); }
    let seen = comes_on(s, rig, on + 0.02, first);
    key.t = key.t.max(open);
    h.leaves(s, &mut key, x);
    let up = h.falls(s, open + 0.1, 1.2, 0.0, Ease::Oil);
    h.opens(s, up - 0.6, 2.0, 0.5, 0.03, Ease::Soft);
    s.lamp(h.bulb, up, 0.6, 0.34);
    s.say(light + 0.5, Voice::Head, "wake");
    // ---- their first word is waited for: they look at her, at the lamp, at the slate, at you
    let mut look = [Spot::On(h.you, Vec3::ZERO), Spot::at([-0.95, 1.25, -0.6]), Spot::at([0.86, 0.6, -0.86]), Spot::at([2.0, 1.6, -3.0])];
    s.dice.shuffle(&mut look);
    let mut t = seen.max(light + 0.6);
    for l in look { t += s.dice.range(0.35, 0.8); s.sees(0, t, Some(l)); }
    s.say(t, Voice::Victim, "first");
    s.sees(0, t + 0.6, Some(Spot::On(h.you, Vec3::ZERO)));
    (t.max(up) + 1.0 + 0.8 * c, None)
}

/// Woken, to be told how long it was; and put out again.
fn is_told(s: &mut Score, rig: &Rig, h: &Her, j: &Job, t0: f32) -> (f32, Option<[f32; 2]>) {
    let c = j.cruel;
    let worn = s.dice.range(0.1, 0.5);
    let m = Hands::new(c, worn, 1.15 - 0.25 * c);
    let x = s.dice.sign();
    dark(s, 0.0);
    let (mut key, mut tip) = (s.hand_at(h.key, t0 * 0.5), s.hand_at(h.tip, t0 - 0.4));
    let her = Spot::On(h.nurse, Vec3::new(0.0, 0.40, -0.25));
    if c > 0.3 { h.round(s, t0 - 0.3, m.secsish(1.5), 0.0, Ease::Oil); }
    // ---- a lid is lifted, to see whether it is the right one: an eye in which there is nobody
    let e = s.dice.below(2);
    let ex = if e == 0 { -0.075 } else { 0.075 };
    s.point(&tip, Way::To(FACE), 0.4);
    s.comes_near(&mut tip, &m, FACE.off([ex, -0.03, 0.0]), Vec3::new(-0.2, 0.0, -1.0), 0.16);
    s.to(&mut tip, FACE.off([ex, -0.030, -0.008]), m.secsish(0.3), Ease::Soft);
    for i in 0..3 { s.lid(0, e, tip.t + 0.12 * i as f32, 0.12, Some(0.3 * (i + 1) as f32)); }
    s.to(&mut tip, FACE.off([ex, 0.050, -0.008]), m.secsish(0.4), Ease::Oil);
    s.wait(&mut tip, 0.3 + 0.9 * c);
    h.finds(s, &mut key, &m, x, worn);
    key.t = key.t.max(tip.t);
    s.to(&mut tip, FACE.off([ex - 0.10, 0.12, -0.22]), 0.4, Ease::Out);
    h.turns(s, &mut key, x, -90.0, 0.2);
    let seen = comes_on(s, rig, key.t, her);
    // ---- "You were off for ..."; and it is chalked up
    let t = seen + 0.5;
    s.say(t, Voice::Head, "told");
    s.home(&mut tip, 1.0);
    let ask = t + 1.6 + 0.8 * c;
    s.deed(ask, Deed::Ask);
    let slate = Spot::at([0.86, 0.7, -0.90]);
    for (dt, l) in [(0.9, slate), (2.0, Spot::On(h.you, Vec3::ZERO)), (3.1, Spot::at([0.3, 0.4, -2.2])), (4.0, her)] { s.sees(0, t + dt, Some(l)); }
    s.cue(t + 0.9, What::Dread(0.3));
    s.say(ask + 0.2, Voice::Victim, "answer");
    // ---- and in the middle of it the key goes back: they are cut off at a word
    let off = ask + s.dice.range(2.4, 3.4) + 1.4 * c;
    let mut q = ask + 0.2;
    while q < off - 0.1 { let v = s.dice.range(0.15, 0.7); s.lips(0, q, 0.09, Some(v)); q += s.dice.range(0.11, 0.2); }
    s.say(off - 1.0, Voice::Head, "again");
    key.t = off - 0.16;
    h.turns(s, &mut key, x, 0.0, 0.2);
    s.lips(0, off, 0.5, Some(0.12));
    goes_out(s, rig, off, 0.40, 1.0);
    s.wait(&mut key, 0.5);
    h.leaves(s, &mut key, x);
    let mut end = off + 1.4;
    if c > 0.3 {
        tip.t = tip.t.max(off + 1.0);
        for e in [e, 1 - e] { h.draws_down(s, &mut tip, &m, e, 0.40); }
        s.home(&mut tip, 0.9);
        end = h.round(s, tip.t - 0.9, m.secsish(1.3), 1.0, Ease::Soft) - 0.4;
    }
    (end, Some([off, off + 2.0 * BEAT]))
}
