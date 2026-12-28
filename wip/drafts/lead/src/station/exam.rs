//! A moth of glass, two wings wide open, and between them on a nerve as thick as an arm an eye as large as a head. (-21; runs it: head)
//!
//! Whoever is before it looks at a card and is looked at. The wings shut before their face, five lenses to an eye, one behind the other. Nothing hurts here. It is the only one down here that
//! asks a question and wants to know.
//!
//! `in`, `out.0`: the ring of cups, by the round table. `neck.0`: the Oculist, in the hollow of the skull. `Job.kind`: which of the five lamps is lit at the end: 0 the shelves, 1 a fitting,
//! 2 the comb, 3 the Store, 4 the chute.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::J;
use crate::dice::{stir, Dice};
use crate::kit::{Id, F, P3};
use crate::paint::{Stuff, Tile, Weave, HOLE};
use crate::phrases::Hands;
use crate::rig::{Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::Quat;

pub const MAKE: Make = Make {
    id: "exam",
    name: "the oculist",
    sort: Sort::Station,
    room: [4.7, 4.0, 4.8],
    options: &[
        Choice { id: "sight", name: "Sight", about: "\"Better, or worse?\"", takes: takes::HEAD },
        Choice { id: "voice", name: "Voice", about: "Louder. Softer. The pen draws it, and it is kept for bells and doors.", takes: takes::HEAD },
        Choice { id: "past", name: "What do you remember best?", about: "It waits. It wants to know. The sheet goes ahead to the comb.", takes: takes::HEAD },
        Choice { id: "price", name: "What it is worth", about: "A lid, a tooth, a label, a figure.", takes: takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [2.15, 20.0, 4.0, 7.6],
};
pub const LINES: &[Line] = &[
    // ---- the Oculist, to whoever has just been turned to it
    Line { who: Voice::Head, about: "still", temper: Temper::Any, text: "Nothing hurts here. Keep still, please, and look at the card." },
    Line { who: Voice::Head, about: "still", temper: Temper::Fond, text: "Oh, but you have good eyes. Who has let you go?" },
    Line { who: Voice::Head, about: "still", temper: Temper::Exact, text: "Both eyes. Together. Do not follow the glass." },
    Line { who: Voice::Head, about: "still", temper: Temper::Sour, text: "Another one. Up. Look up." },
    Line { who: Voice::Head, about: "read", temper: Temper::Any, text: "The lowest line that you can read." },
    Line { who: Voice::Head, about: "read", temper: Temper::Keen, text: "Tell me what you see! Not what is there. What you see." },
    Line { who: Voice::Victim, about: "reads", temper: Temper::Any, text: "An E. I think that it is an E." },
    Line { who: Voice::Victim, about: "reads", temper: Temper::Proud, text: "T, O, Z. Printed badly." },
    Line { who: Voice::Victim, about: "reads", temper: Temper::Pleads, text: "If I read it right, may I go home?" },
    Line { who: Voice::Victim, about: "reads", temper: Temper::Fights, text: "It says that you may go to the devil." },
    Line { who: Voice::Victim, about: "reads", temper: Temper::Numb, text: "There is something black, and something behind it." },
    Line { who: Voice::Victim, about: "reads", temper: Temper::Talks, text: "I used to read to him. Every evening, the small print as well." },
    Line { who: Voice::Head, about: "better", temper: Temper::Any, text: "Better?" },
    Line { who: Voice::Head, about: "better", temper: Temper::Fond, text: "And like this? Take your time. I have all day; so have you." },
    Line { who: Voice::Victim, about: "better", temper: Temper::Any, text: "Better." },
    Line { who: Voice::Victim, about: "better", temper: Temper::Talks, text: "Better. No. I can see you now. It was better before." },
    Line { who: Voice::Victim, about: "better", temper: Temper::Bargains, text: "Better, much better. That is worth something, is it not?" },
    Line { who: Voice::Head, about: "worse", temper: Temper::Any, text: "Or worse?" },
    Line { who: Voice::Victim, about: "worse", temper: Temper::Any, text: "The same. It is exactly the same." },
    Line { who: Voice::Victim, about: "worse", temper: Temper::Warns, text: "{next}, say that you cannot see. Whoever sees well goes to the lamps." },
    Line { who: Voice::Victim, about: "upside", temper: Temper::Any, text: "But that is upside down." },
    Line { who: Voice::Victim, about: "upside", temper: Temper::Numb, text: "I cannot read that. I am sorry." },
    Line { who: Voice::Head, about: "upside", temper: Temper::Any, text: "Nor could the last." },
    Line { who: Voice::Head, about: "upside", temper: Temper::Fond, text: "You are the first today who has said so." },
    Line { who: Voice::Head, about: "other", temper: Temper::Any, text: "And the other one." },
    Line { who: Voice::Head, about: "other", temper: Temper::Fond, text: "And its neighbour. They have never seen quite the same, you know." },
    Line { who: Voice::Head, about: "done", temper: Temper::Any, text: "Thank you. There is nothing wrong with your eyes." },
    Line { who: Voice::Head, about: "done", temper: Temper::Fond, text: "A pity. One gets used to somebody." },
    // ---- the voice
    Line { who: Voice::Head, about: "fork", temper: Temper::Any, text: "Teeth together. You will feel it behind the eyes." },
    Line { who: Voice::Head, about: "say", temper: Temper::Any, text: "Say: \"Please mind the closing doors.\"" },
    Line { who: Voice::Head, about: "say", temper: Temper::Fond, text: "Say something that you have said every day." },
    Line { who: Voice::Head, about: "say", temper: Temper::Exact, text: "Say: \"Somebody is at the door.\" As if it were true." },
    Line { who: Voice::Victim, about: "says", temper: Temper::Any, text: "Please mind the closing doors." },
    Line { who: Voice::Victim, about: "says", temper: Temper::Talks, text: "Dinner is on the table. Dinner is on the table, and it is getting cold." },
    Line { who: Voice::Victim, about: "loud", temper: Temper::Any, text: "PLEASE MIND THE CLOSING DOORS" },
    Line { who: Voice::Victim, about: "loud", temper: Temper::Fights, text: "HELP ME, THIS IS WHERE WE ARE, THIS IS" },
    Line { who: Voice::Victim, about: "soft", temper: Temper::Any, text: "please mind the closing doors" },
    Line { who: Voice::Victim, about: "soft", temper: Temper::Pleads, text: "please, is there anybody" },
    Line { who: Voice::Head, about: "louder", temper: Temper::Any, text: "Louder." },
    Line { who: Voice::Head, about: "softer", temper: Temper::Any, text: "And now as if somebody were asleep." },
    Line { who: Voice::Head, about: "enough", temper: Temper::Any, text: "That will do for a door." },
    Line { who: Voice::Head, about: "enough", temper: Temper::Fond, text: "Lovely. You will hear yourself all over town. You will not, of course." },
    Line { who: Voice::Head, about: "flat", temper: Temper::Any, text: "Nothing is also an answer. It is filed under N." },
    // ---- what they remember
    Line { who: Voice::Head, about: "best", temper: Temper::Any, text: "What do you remember best?" },
    Line { who: Voice::Head, about: "best", temper: Temper::Fond, text: "I collect them, you know. What do you remember best?" },
    Line { who: Voice::Victim, about: "tells", temper: Temper::Any, text: "A blue door. It stuck in the wet, and one had to lift it a little." },
    Line { who: Voice::Victim, about: "tells", temper: Temper::Talks, text: "The noise of the third stair. That was how I knew that they were all in." },
    Line { who: Voice::Victim, about: "tells", temper: Temper::Proud, text: "That I was good at it. I was very good at it, and somebody said so." },
    Line { who: Voice::Victim, about: "tells", temper: Temper::Pleads, text: "Her hand. She held my hand across the road, though it was I who was to hold hers." },
    Line { who: Voice::Victim, about: "tells", temper: Temper::Numb, text: "The box I came in. It had a window." },
    Line { who: Voice::Victim, about: "tells", temper: Temper::Fights, text: "Nothing. I remember nothing at all, write that down." },
    Line { who: Voice::Head, about: "lies", temper: Temper::Any, text: "The needle says no." },
    Line { who: Voice::Head, about: "lies", temper: Temper::Fond, text: "That was somebody else's. I had it here on Monday. And yours?" },
    Line { who: Voice::Victim, about: "truth", temper: Temper::Any, text: "I waited at a window. That was all. I was happy." },
    Line { who: Voice::Victim, about: "truth", temper: Temper::Proud, text: "It is mine. You need not have it." },
    Line { who: Voice::Head, about: "more", temper: Temper::Any, text: "Go on. What colour was it?" },
    Line { who: Voice::Head, about: "more", temper: Temper::Fond, text: "Yes. And who else was in the room?" },
    Line { who: Voice::Victim, about: "more", temper: Temper::Any, text: "I did not know that I still had that." },
    Line { who: Voice::Victim, about: "more", temper: Temper::Talks, text: "Yellow. No, wait. It was the light that was yellow." },
    Line { who: Voice::Head, about: "who", temper: Temper::Any, text: "And is there anybody else at home who ought to be looked for?" },
    Line { who: Voice::Victim, about: "name", temper: Temper::Any, text: "There is one next door. But she would never. Why do you ask?" },
    Line { who: Voice::Victim, about: "nobody", temper: Temper::Any, text: "No. Nobody. I lived alone." },
    Line { who: Voice::Head, about: "thanks", temper: Temper::Any, text: "Thank you. That goes on ahead of you." },
    Line { who: Voice::Head, about: "thanks", temper: Temper::Soft, text: "I am sorry. I only ask. It is the next one who takes it away." },
    // ---- what they are worth
    Line { who: Voice::Head, about: "lid", temper: Temper::Any, text: "Glass. Not a scratch." },
    Line { who: Voice::Head, about: "lid", temper: Temper::Sour, text: "Somebody has been crying with these. It gets into the works." },
    Line { who: Voice::Head, about: "tooth", temper: Temper::Any, text: "Their own. Fancy." },
    Line { who: Voice::Head, about: "high", temper: Temper::Any, text: "Ninety. No. Who would give ninety?" },
    Line { who: Voice::Head, about: "figure", temper: Temper::Any, text: "Fourteen. It is not personal." },
    Line { who: Voice::Victim, about: "figure", temper: Temper::Any, text: "Fourteen what?" },
    Line { who: Voice::Victim, about: "figure", temper: Temper::Proud, text: "I cost four thousand. There was a ribbon." },
    Line { who: Voice::Victim, about: "figure", temper: Temper::Bargains, text: "I can sew. Put down that I can sew." },
    // ---- to whoever comes
    Line { who: Voice::Head, about: "near", temper: Temper::Any, text: "One moment. There. Now you are sharp." },
    Line { who: Voice::Head, about: "near", temper: Temper::Fond, text: "Do sit down. It takes no time, and I should so like to know." },
    Line { who: Voice::Staff, about: "near", temper: Temper::Sour, text: "Do not tell it anything. It keeps the good ones." },
    Line { who: Voice::Watcher, about: "near", temper: Temper::Any, text: "Ask it who came through last week. It remembers better than they do." },
];

/// The middle of the round table; the neck of whoever is looked at ends half a metre before it, their eyes are at [`EYES`].
const TABLE: P3 = [0.0, 0.95, -0.25];
const EYES: P3 = [0.0, 1.54, -0.93];
/// Where a wing is fastened.
const ROOT: P3 = [0.34, 2.42, 0.40];
/// The five lenses of a wing: how large, and how far before the face.
const LENS: [f32; 5] = [0.30, 0.26, 0.22, 0.19, 0.16];
/// How a wing stands open: about the upright, and how far each finger is lifted; its lens turns half round meanwhile, so that one sees through it from the gallery all the same.
const OPEN: f32 = -62.0;
const FAN: [f32; 5] = [94.0, 73.0, 51.0, 32.0, 14.0];
/// Where the hand waits.
const HAND: P3 = [-1.16, 1.42, -1.36];
/// The lantern with the six cards.
const DRUM: P3 = [0.0, 2.52, -1.86];

/// A lens of glass: one looks through it, and sees that there is something by a thread of light along its rim.
fn glass(t: &mut Tile, d: &mut Dice) {
    let (w, h) = (t.w as f32, t.h as f32);
    let pale = [126, 164, 172, 255];
    let from = d.range(-2.7, -2.2);
    for v in 0..t.h { for u in 0..t.w {
        let (x, y) = ((u as f32 + 0.5) / w * 2.0 - 1.0, (v as f32 + 0.5) / h * 2.0 - 1.0);
        let (r, a) = (x.hypot(y), y.atan2(x));
        let c = if (r - 0.74).abs() < 0.95 / w && (from..from + 0.75).contains(&a) { pale } else if (r - 0.70).abs() < 0.95 / w && (0.55..0.80).contains(&a) { pale } else { HOLE };
        t.put(u, v, c);
    } }
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let brass = if black { S::STEEL } else { S::BRASS };
    let paint = if black { S::PLATE_DARK } else { S::ENAMEL_GREEN };
    k.bone("you", [0.0, 1.55, -4.0]);
    k.bone("eye.at", [0.04, 2.06, -0.30]);
    k.bone("eye.to", [0.0, 1.5, -4.0]);
    k.bone("hand.at", HAND);
    // ---- the floor of a consulting room, and a line that one is not to cross
    k.stand([0.0, 0.0, 0.15], [3.3, 0.08, 3.2], if black { S::PLATE_DARK } else { S::ENAMEL.lit(0.62) }).clad(F::Top, S::TREAD);
    k.beam([-1.1, 0.10, -1.36], [1.1, 0.10, -1.36], 0.07, 0.03, S::WARNING);
    // ---- the body: a column of vertebrae, and before it a belly in rings
    k.lathe([0.0, 0.06, 1.10], [0.0, 1.0, 0.0], &[[0.52, 0.0], [0.46, 0.14], [0.24, 0.30], [0.19, 0.50]], 10, S::BLACK_IRON);
    k.spine(&[[0.0, 0.45, 1.10], [0.0, 1.4, 1.26], [0.0, 2.3, 1.10], [0.0, 2.85, 0.98]], [0.0, 0.0, 1.0], 0.42, 0.34, bone);
    k.both(|k| { k.gut(&[(Vec3::new(0.32, 0.2, 1.10), 0.10), (Vec3::new(0.26, 1.2, 1.18), 0.07), (Vec3::new(0.34, 2.0, 0.98), 0.09), (Vec3::new(0.30, 2.42, 0.62), 0.06)], 7, S::SINEW_DARK); });
    k.part("belly", [0.0, 2.10, 0.72], |k| {
        let hide = S::HIDE.weave(Weave::Rings(4)).lit(if black { 0.5 } else { 0.95 });
        k.loft(&[([0.0, 0.34, 0.02], [0.34, 0.30], 2.2), ([0.0, 0.16, -0.02], [0.56, 0.46], 2.2), ([0.0, -0.12, 0.0], [0.50, 0.42], 2.2), ([0.0, -0.46, 0.10], [0.36, 0.32], 2.2), ([0.0, -0.80, 0.20], [0.22, 0.20], 2.2), ([0.0, -1.02, 0.14], [0.07, 0.07], 2.2)], [0.0, 1.0, 0.0], 9, hide);
        for i in 0..4 { let y = 0.10 - 0.24 * i as f32; let r = [0.285, 0.265, 0.21, 0.16][i]; let z = [0.0, 0.01, 0.07, 0.15][i]; k.lathe([0.0, y, z], [0.0, 1.0, 0.0], &[[r * 0.97, -0.03], [r * 1.06, 0.0], [r * 0.97, 0.03]], 9, bone); }
    });
    skull(k, s, bone);
    // ---- the wings
    for x in [-1.0f32, 1.0] { wing(k, x, bone, brass, s); }
    lure(k, s, bone, brass);
    the_eye(k, s, bone);
    desk(k, s, brass, paint);
    doors(k, s, paint);
    k.block([0.0, 0.0, 1.10], [1.0, 2.2, 0.8]);
    k.block([0.0, 0.0, TABLE[2]], [0.9, 1.0, 0.9]);
    robin::build(k, s, TABLE);
}

/// The skull, high and hollow, with somebody's head in it; and two feelers like combs.
fn skull(k: &mut Bench, s: &Spec, bone: Stuff) {
    k.loft(&[([0.0, 2.52, 0.92], [0.46, 0.44], 2.4), ([0.0, 2.80, 0.98], [0.74, 0.40], 2.5), ([0.0, 3.14, 0.92], [0.80, 0.50], 2.5), ([0.0, 3.40, 0.80], [0.60, 0.52], 2.4), ([0.0, 3.54, 0.72], [0.22, 0.22], 2.2)], [0.0, 1.0, 0.0], 10, bone);
    // the brow stands out over her, and two cheek bones come round
    k.gut(&[(Vec3::new(-0.36, 3.16, 0.78), 0.05), (Vec3::new(-0.27, 3.30, 0.42), 0.062), (Vec3::new(0.0, 3.36, 0.28), 0.070), (Vec3::new(0.27, 3.30, 0.42), 0.062), (Vec3::new(0.36, 3.16, 0.78), 0.05)], 7, bone);
    k.both(|k| {
        k.gut(&[(Vec3::new(0.35, 2.84, 0.86), 0.055), (Vec3::new(0.34, 2.66, 0.52), 0.045), (Vec3::new(0.20, 2.52, 0.30), 0.032), (Vec3::new(0.11, 2.50, 0.26), 0.012)], 6, bone);
        k.quad([Vec3::new(0.30, 3.30, 0.46), Vec3::new(0.35, 2.92, 0.60), Vec3::new(0.38, 2.90, 0.92), Vec3::new(0.38, 3.22, 0.84)], None, S::SINEW_DARK);
    });
    k.gut(&[(Vec3::new(0.0, 2.40, 0.84), 0.12), (Vec3::new(0.0, 2.46, 0.66), 0.085), (Vec3::new(0.0, 2.52, 0.58), 0.07)], 8, bone);
    k.part("oculist", [0.0, 2.52, 0.60], |k| { throat::throat_in(k, 0, [0.0, 0.14, -0.06], true, s.house); });
    for x in [-1.0f32, 1.0] {
        k.part(if x < 0.0 { "feeler.l" } else { "feeler.r" }, [x * 0.24, 3.44, 0.62], |k| {
            let line = [(Vec3::ZERO, 0.026f32), (Vec3::new(x * 0.16, 0.30, -0.16), 0.022), (Vec3::new(x * 0.42, 0.52, -0.42), 0.017), (Vec3::new(x * 0.72, 0.56, -0.70), 0.011), (Vec3::new(x * 0.95, 0.42, -0.86), 0.005)];
            k.gut(&line, 5, bone);
            let pts: Vec<Vec3> = crate::shapes::curve(&line.map(|p| p.0), 4);
            for i in 2..pts.len() - 1 {
                let l = 0.17 * (1.0 - ((i as f32 / pts.len() as f32) - 0.45).abs() * 1.5);
                for d in [Vec3::new(x * 0.5, 0.72, 0.4), Vec3::new(-x * 0.25, -0.78, 0.45)] { k.cone(pts[i].into(), (pts[i] + d.normalize() * l).into(), 0.008, 0.002, 4, bone); }
            }
        });
    }
}

/// One wing: five fingers from one root, a lens at the end of each. They are made shut: as they stand before a face.
fn wing(k: &mut Bench, x: f32, bone: Stuff, brass: Stuff, s: &Spec) {
    let side = if x < 0.0 { "l" } else { "r" };
    let root = Vec3::new(x * ROOT[0], ROOT[1], ROOT[2]);
    k.lathe([x * 0.18, 2.42, 0.56], [x * 0.7, 0.0, -0.7], &[[0.10, 0.0], [0.13, 0.05], [0.13, 0.16], [0.09, 0.22]], 9, S::IRON);
    for (i, r) in LENS.into_iter().enumerate() {
        let c = Vec3::new(x * 0.088, EYES[1], EYES[2] - 0.17 - 0.064 * i as f32 - if x > 0.0 { 0.032 } else { 0.0 });
        let rim = c + Vec3::new(x * r, 0.03, 0.0);
        let q = |p: Vec3| p - root;
        let fin = k.part(&format!("fin.{side}{i}"), root.into(), |k| {
            let d = 0.045 * i as f32;
            let w = 0.046 - 0.004 * i as f32;
            k.gut(&[(Vec3::new(0.0, -0.05 + d * 0.5, 0.0), w * 1.2), (q(Vec3::new(x * (0.60 + d), 2.30 - d, 0.0)), w), (q(Vec3::new(x * (0.70 + d), 2.02 - d, -0.52)), w * 0.9), (q(Vec3::new(x * (0.58 + d * 0.4), 1.74 - d * 0.4, -0.98)), w * 0.75), (q(rim), w * 0.62)], 5, bone);
            for p in [Vec3::new(x * (0.60 + d), 2.30 - d, 0.0), Vec3::new(x * (0.70 + d), 2.02 - d, -0.52)] { k.tube((q(p) - Vec3::X * w * 1.1).into(), (q(p) + Vec3::X * w * 1.1).into(), w * 1.25, 6, S::IRON); }
            k.tube((q(rim) - Vec3::Z * 0.02).into(), (q(rim) + Vec3::Z * 0.02).into(), 0.020, 6, S::STEEL);
        });
        k.on(fin, |k| k.part(&format!("lens.{side}{i}"), q(rim).into(), |k| {
            let c = c - rim;
            let n = if r > 0.2 { 14 } else { 11 };
            k.lathe((c - Vec3::Z * 0.014).into(), [0.0, 0.0, 1.0], &[[r - 0.012, 0.0], [r + 0.008, 0.004], [r + 0.008, 0.024], [r - 0.012, 0.028]], n, if s.variant == 1 && i == 2 { S::RUSTED } else { brass }).draw(F::Ends, |t, _| t.px.fill(HOLE));
            k.tube((c - Vec3::Z * 0.003).into(), (c + Vec3::Z * 0.003).into(), r - 0.010, n, S::GLASS).draw(F::Ends, glass);
        }));
    }
}

/// What hangs before their eyes, as before those of a fish in the deep sea: a lantern with six sides, and on each something to read.
fn lure(k: &mut Bench, s: &Spec, bone: Stuff, brass: Stuff) {
    k.gut(&[(Vec3::new(0.0, 3.46, 0.76), 0.085), (Vec3::new(0.0, 3.86, 0.20), 0.055), (Vec3::new(0.0, 3.92, -0.62), 0.044), (Vec3::new(0.0, 3.66, -1.36), 0.036), (Vec3::new(0.0, 3.22, -1.78), 0.028), (Vec3::new(0.0, 2.92, DRUM[2]), 0.020)], 7, bone);
    k.gut(&[(Vec3::new(0.0, 3.52, 0.60), 0.012), (Vec3::new(0.0, 3.70, -0.40), 0.026), (Vec3::new(0.0, 3.40, -1.54), 0.010)], 5, S::SINEW);
    k.lathe([0.0, 2.95, DRUM[2]], [0.0, -1.0, 0.0], &[[0.02, 0.0], [0.05, 0.03], [0.05, 0.08], [0.02, 0.11]], 8, brass);
    // ---- one card is upside down, one has been rubbed out. They hang leaning, so that one reads them from below
    let card = S::SHELL.into(S::BONE.ramp, 0.20, 8.0).run(0.2).polish(0.1).glow(0.42);
    k.part("drum", DRUM, |k| {
        k.tube([0.0, 0.34, 0.0], [0.0, 0.14, 0.0], 0.016, 6, S::STEEL);
        k.lathe([0.0, 0.14, 0.0], [0.0, 1.0, 0.0], &[[0.33, 0.0], [0.30, 0.03], [0.10, 0.10], [0.02, 0.12]], 6, if s.house == 1 { S::BLACK_IRON } else { S::ENAMEL_GREEN });
        k.tube([0.0, 0.15, 0.0], [0.0, 0.05, 0.0], 0.05, 6, S::LAMP_COLD);
        for (i, w) in ["E", "TOZ", "LPD", "", "FP", "DEF"].into_iter().enumerate() {
            k.turned([0.0; 3], [0.0, i as f32 * 60.0, 0.0], |k| k.turned([0.0, 0.14, -0.31], [-16.0, 0.0, 0.0], |k| {
                k.cube([0.0, -0.01, -0.31], [0.375, 0.30, 0.016], card).draw(F::All, |t, d| {
                    if t.w < 8 || t.h < 6 { return; }
                    let ink = [30, 26, 28, 255];
                    let wide = w.chars().count() as i32 * 4 - 1;
                    if w.is_empty() { for _ in 0..44 { t.lift(d.int(1, t.w - 2), d.int(1, t.h - 2), -2.4); } } else { t.write((t.w - wide) / 2, (t.h - 5) / 2, w, 1, ink); }
                    if i == 2 { t.px.reverse(); }
                });
                for x in [-0.195f32, 0.195] { k.tube([x, 0.145, -0.31], [x, -0.17, -0.31], 0.010, 4, brass); }
            }));
        }
        k.lamp([0.0, -0.06, 0.0], if s.house == 1 { [0.20, 0.27, 0.40] } else { [0.27, 0.33, 0.39] }, 4.0);
    });
}

/// The eye itself, on its nerve. Its lids are what the arm has for fingers; its pupil grows when it likes what it sees.
fn the_eye(k: &mut Bench, s: &Spec, bone: Stuff) {
    let a = k.arm("eye", [-0.40, 3.12, 0.86], [0.0, 0.0, 34.0], Size { upper: 1.45, fore: 1.40, heft: 0.150 }, Look::Spine, Tool::Bare(0.50));
    let tool = k.arms[a].tool;
    let white = S::SHELL.weave(Weave::Bone).into(S::ENAMEL_RED.ramp, 0.24, 3.0).run(0.0).polish(0.95).edge(0.2);
    const C: f32 = -0.27;
    const R: f32 = 0.245;
    let mut lids = vec![];
    k.on(tool, |k| {
        k.lathe([0.0, C, 0.0], [0.0, -1.0, 0.0], &[[0.05, -0.30], [0.12, -0.215], [0.205, -0.135], [R, 0.0], [0.220, 0.110], [0.165, 0.182], [0.150, 0.194]], 14, white);
        for (sx, z) in [(0.12f32, 0.05f32), (-0.10, 0.09), (0.02, -0.13)] { k.gut(&[(Vec3::new(sx * 0.4, 0.06, z * 0.4), 0.020), (Vec3::new(sx * 1.2, -0.04, z * 1.3), 0.030), (Vec3::new(sx * 1.75, C + 0.10, z * 1.9), 0.012)], 5, S::SINEW); }
        // the iris: a ring of fibres that shines a little, and lies deeper
        k.lathe([0.0, C - 0.196, 0.0], [0.0, -1.0, 0.0], &[[0.150, 0.0], [0.144, 0.012], [0.06, 0.020]], 14, if s.house == 1 { S::LAMP_RED.weave(Weave::Ribs(2)).lit(0.8) } else { S::LAMP_COLD.weave(Weave::Ribs(2)).lit(0.72) });
        k.lamp([0.0, C - 0.34, 0.0], if s.house == 1 { [0.20, 0.05, 0.04] } else { [0.09, 0.14, 0.17] }, 1.6);
        k.part("pupil", [0.0, C - 0.217, 0.0], |k| {
            k.tube([0.0; 3], [0.0, -0.007, 0.0], 0.070, 12, S::OIL.polish(0.5));
            k.cube([0.034, -0.010, 0.030], [0.022, 0.006, 0.030], S::LAMP_COLD.lit(1.5));
            k.cube([-0.030, -0.010, -0.030], [0.014, 0.006, 0.014], S::LAMP_COLD.lit(1.3));
        });
        // two lids, that shut it from both sides
        for (i, z) in [1.0f32, -1.0].into_iter().enumerate() {
            let b = k.bone_r(&format!("eye.f{i}"), [0.0, C, 0.0], [0.0, if i == 0 { 180.0 } else { 0.0 }, 0.0]);
            let _ = z;
            k.on(b, |k| {
                let p = |u: f32, v: f32, r: f32| { let (su, cu) = u.to_radians().sin_cos(); let (sv, cv) = v.to_radians().sin_cos(); Vec3::new(su * r, -cu * cv * r, -cu * sv * r) };
                for u in 0..6 { for v in 0..3 {
                    let (u0, u1, v0, v1) = (-84.0 + 28.0 * u as f32, -56.0 + 28.0 * u as f32, -3.0 + 34.0 * v as f32, 31.0 + 34.0 * v as f32);
                    let q = [p(u0, v0, R + 0.018), p(u0, v1, R + 0.018), p(u1, v1, R + 0.018), p(u1, v0, R + 0.018)];
                    k.quad(q, None, S::HIDE.lit(1.15).polish(0.5));
                } }
                let rim: Vec<(Vec3, f32)> = (0..7).map(|u| (p(-84.0 + 28.0 * u as f32, -3.0, R + 0.020), 0.011)).collect();
                k.gut(&rim, 4, bone);
            });
            lids.push(b);
        }
    });
    for b in lids { k.arms[a].fingers.push((b, 86.0, 0.0)); }
}

/// On the left a needle that writes down whatever is said, on paper without an end; on the right a hand, and what it needs.
fn desk(k: &mut Bench, s: &Spec, brass: Stuff, paint: Stuff) {
    let paper = S::SHELL.into(S::BONE.ramp, 0.18, 9.0).run(0.1).polish(0.05);
    k.taper([1.30, 0.06, -1.10], [0.50, 0.40], [1.30, 0.92, -1.10], [0.40, 0.32], paint).panel(F::Sides, 0.05);
    k.stand([1.30, 0.92, -1.10], [0.62, 0.05, 0.46], if s.house == 1 { S::STEEL } else { S::HIDE });
    // (above it a board on which figures turn over: what they come to)
    for x in [1.12f32, 1.48] { k.tube([x, 0.96, -0.94], [x, 1.50, -0.94], 0.012, 5, brass); }
    k.cube([1.30, 1.62, -0.94], [0.52, 0.32, 0.06], S::BLACK_IRON).draw(F::Front, |t, _| t.frame(1, 1.4));
    for (i, w) in ["--", "90", "14"].into_iter().enumerate() { k.part(&format!("figure{i}"), [1.30, 1.72, -0.975], |k| { k.cube([0.0, -0.10, 0.0], [0.38, 0.23, 0.012], S::OIL.polish(0.2)).draw(F::Front, |t, _| t.write((t.w - 7) / 2, (t.h - 5) / 2, w, 1, [214, 204, 176, 255])); }); }
    k.part("stroke", [1.30, 1.62, -0.99], |k| { k.beam([-0.19, -0.07, 0.0], [0.19, 0.07, 0.0], 0.034, 0.012, S::ENAMEL_RED.lit(1.3)); });
    for x in [1.05f32, 1.55] { k.stand([x, 0.97, -1.06], [0.035, 0.24, 0.10], brass); }
    k.part("roll", [1.30, 1.14, -1.06], |k| { k.tube([-0.14, 0.0, 0.0], [0.14, 0.0, 0.0], 0.085, 10, paper.weave(Weave::Rings(3))); k.tube([-0.25, 0.0, 0.0], [0.25, 0.0, 0.0], 0.030, 8, S::IRON); k.tube([-0.28, 0.0, 0.0], [0.28, 0.0, 0.0], 0.018, 6, S::STEEL); for x in [-0.262f32, 0.262] { k.tube([x - 0.012, 0.0, 0.0], [x + 0.012, 0.0, 0.0], 0.095, 8, brass); } });
    // the sheet runs over the edge and lies about on the floor, with everybody on it
    let line = |t: &mut Tile, d: &mut Dice| { let mut x = t.w / 2; for v in 0..t.h { t.put(x, v, [44, 48, 66, 255]); if d.chance(0.6) { x = (x + d.int(-2, 2)).clamp(1, t.w - 2); } } };
    k.sheet([1.17, 1.20, -1.125], [0.26, 0.0, 0.0], [0.0, -0.20, -0.20], paper).draw(F::Skin, line);
    k.sheet([1.17, 1.00, -1.325], [0.26, 0.0, 0.0], [0.0, -0.86, -0.06], paper).draw(F::Skin, line);
    for (x, y, z, dx, dz) in [(1.14f32, 0.14f32, -1.39f32, 0.05f32, -0.30f32), (1.18, 0.11, -1.64, 0.10, 0.34), (1.24, 0.15, -1.34, -0.12, -0.26)] { k.sheet([x, y, z], [0.26, 0.01, dx], [0.03, -0.045, dz], paper).draw(F::Skin, line); }
    k.part("pen", [1.30, 1.27, -1.10], |k| { k.beam([0.0, 0.0, 0.0], [0.0, -0.035, -0.07], 0.012, 0.012, S::STEEL); k.lathe([0.0, 0.0, 0.0], [0.0, 0.3, 0.9], &[[0.020, -0.03], [0.026, 0.02], [0.016, 0.12]], 6, brass); k.cone([0.0, -0.032, -0.066], [0.0, -0.062, -0.082], 0.008, 0.002, 4, S::BLADE); });
    k.tube([1.04, 1.30, -1.06], [1.56, 1.30, -1.06], 0.010, 5, S::STEEL);
    // ---- the hand's things on a post: a fork on its peg, labels on a reel
    k.lathe([-1.62, 0.06, -0.42], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.14, 0.04], [0.035, 0.10], [0.030, 0.90], [0.06, 0.95]], 8, brass);
    k.stand([-1.62, 1.00, -0.42], [0.40, 0.03, 0.28], S::STEEL);
    k.tube([-1.72, 1.02, -0.42], [-1.72, 1.12, -0.42], 0.014, 5, S::IRON);
    let fork = k.cast(|k| { k.tube([0.0, -0.10, 0.0], [0.0, 0.02, 0.0], 0.010, 5, S::STEEL); k.gut(&[(Vec3::new(-0.034, 0.24, 0.0), 0.008), (Vec3::new(-0.034, 0.07, 0.0), 0.009), (Vec3::new(0.0, 0.022, 0.0), 0.010), (Vec3::new(0.034, 0.07, 0.0), 0.009), (Vec3::new(0.034, 0.24, 0.0), 0.008)], 5, S::STEEL); });
    k.part("fork", [-1.72, 1.21, -0.42], |k| k.put_at(&fork, [0.0; 3], [0.0; 3]));
    k.part("labels", [-1.54, 1.03, -0.42], |k| { k.tube([0.0, 0.0, 0.0], [0.0, 0.07, 0.0], 0.055, 8, paper); k.sheet([-0.02, 0.06, -0.055], [0.06, 0.0, -0.02], [0.0, -0.05, -0.05], paper); });
    let a = k.arm("hand", [-1.36, 0.06, -0.92], [0.0, -60.0, 0.0], Size { upper: 0.98, fore: 0.92, heft: 0.125 }, Look::Clinic, Tool::Tongs(0.20));
    let t = k.arms[a].tool;
    // (what it has taken is on it from then on, and not on its peg)
    k.on(t, |k| {
        k.part("fork.held", [0.0, -0.20, 0.0], |k| k.put_at(&fork, [0.0, -0.10, 0.0], [180.0, 0.0, 0.0]));
        k.part("label.held", [0.0, -0.17, 0.0], |k| { k.sheet([-0.03, 0.0, 0.0], [0.06, 0.0, 0.0], [0.0, -0.10, -0.01], paper); });
    });
    // and the one that has been tied to them
    k.part("label", [TABLE[0] + 0.10, TABLE[1] + 0.30, TABLE[2] - robin::R - 0.13], |k| { k.tube([0.0, 0.05, 0.03], [0.0, 0.0, 0.0], 0.004, 4, S::STEEL); k.sheet([-0.045, 0.0, -0.004], [0.09, 0.0, 0.0], [0.0, -0.13, -0.012], paper).draw(F::Skin, |t, _| { t.put(0, 1, [150, 26, 18, 255]); t.put(2, 1, [150, 26, 18, 255]); t.put(1, 3, [40, 30, 30, 255]); }); });
}

/// Where they leave, a board with five lamps, and beside each where one goes.
fn doors(k: &mut Bench, _: &Spec, paint: Stuff) {
    let at = [-1.98f32, 1.86f32, 1.24f32];
    k.cube(at, [0.98, 1.24, 0.07], paint).panel(F::Front, 0.03);
    for x in [-0.36f32, 0.36] { k.beam([at[0] + x, 0.0, at[2] + 0.06], [at[0] + x, at[1] + 0.5, at[2] + 0.06], 0.06, 0.05, S::IRON); }
    for (i, w) in ["REST", "FIT", "COMB", "SHOP", "FIRE"].into_iter().enumerate() {
        let y = at[1] + 0.46 - 0.23 * i as f32;
        k.cube([at[0] - 0.10, y, at[2] - 0.045], [0.64, 0.19, 0.03], S::OIL.polish(0.2)).sign(F::Front, w, 1, 0xC8C0A4);
        k.part(DOOR[i], [at[0] + 0.36, y, at[2] - 0.045], |k| { k.tube([0.0, 0.0, 0.02], [0.0, 0.0, -0.02], 0.060, 8, S::IRON); k.lathe([0.0, 0.0, -0.01], [0.0, 0.0, -1.0], &[[0.045, 0.0], [0.036, 0.028], [0.012, 0.042]], 8, S::LAMP_AMBER); k.lamp([0.0, 0.0, -0.16], [1.0, 0.66, 0.26], 1.1); });
    }
}
const DOOR: [&str; 5] = ["door0", "door1", "door2", "door3", "door4"];
const FIN: [[&str; 5]; 2] = [["fin.l0", "fin.l1", "fin.l2", "fin.l3", "fin.l4"], ["fin.r0", "fin.r1", "fin.r2", "fin.r3", "fin.r4"]];
const GLASS: [[&str; 5]; 2] = [["lens.l0", "lens.l1", "lens.l2", "lens.l3", "lens.l4"], ["lens.r0", "lens.r1", "lens.r2", "lens.r3", "lens.r4"]];

/// Its parts, by number.
struct Moth { fin: [[Id; 5]; 2], lens: [[Id; 5]; 2], pupil: Id, eye: usize, at: Id, to: Id, you: Id, hand: usize, drum: Id, figure: [Id; 3], stroke: Id, lamp: usize, pen: Id, roll: Id, door: [usize; 5], feeler: [Id; 2], belly: Id, oculist: Id, fork: Id, held: Id, label: [Id; 2] }
impl Moth {
    fn of(rig: &Rig) -> Moth {
        let b = |n: &str| rig.bone(n);
        let l = |b: Id| rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0);
        let eye = rig.arm("eye");
        Moth {
            fin: FIN.map(|w| w.map(b)), lens: GLASS.map(|w| w.map(b)), pupil: b("pupil"), eye, at: b("eye.at"), to: b("eye.to"), you: b("you"), hand: rig.arm("hand"), drum: b("drum"), figure: [b("figure0"), b("figure1"), b("figure2")], stroke: b("stroke"),
            lamp: l(b("drum")), pen: b("pen"), roll: b("roll"), door: DOOR.map(|d| l(b(d))), feeler: [b("feeler.l"), b("feeler.r")], belly: b("belly"), oculist: b("oculist"), fork: b("fork"), held: b("fork.held"), label: [b("label.held"), b("label")],
        }
    }
    /// How a finger of a wing and its lens stand, from open (1) to shut before a face (0); a little more or less than that is well.
    fn angles(w: usize, i: usize, k: f32) -> [f32; 3] {
        let x = if w == 0 { -1.0 } else { 1.0 };
        // (they rise first, and come round then: past the shoulders of whoever waits)
        let lift = 1.0 - (1.0 - k.clamp(0.0, 1.0)).powi(2);
        [x * OPEN * k, x * FAN[i] * if k <= 1.0 { lift } else { k }, -x * (180.0 + OPEN) * k]
    }
}

/// Somewhere between two places, begun and ended gently.
fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// Where the eye has to be for its middle to be there and its look to go to such a place: it is told where its front is.
fn front(middle: Vec3, to: Vec3) -> Vec3 {
    middle + (to - middle).normalize_or(Vec3::NEG_Z) * 0.24
}
/// The place at which the eye would be behind the lenses, if it were somebody's.
const BEHIND: P3 = [0.0, 1.56, -0.98];

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    throat::alive(rig, p, n, 0);
    robin::habit(rig, p, n);
    let q = Moth::of(rig);
    let (c, sd) = (n.clock, n.seed as u64);
    let m = &n.heads[0];
    let rest = |b: Id| Vec3::from(rig.bones[b as usize].rest.translation);
    let you = n.eyes.unwrap_or(Vec3::new(0.0, 1.55, -4.0));
    p.slide(q.you, you - rest(q.you));
    let free = n.t.is_none();
    // (how long somebody has been standing there; it runs backwards, and faster, once they have gone)
    let near = n.clocks.near;
    let u = if near >= 0.0 { near } else { (3.0 + near * 1.8).max(0.0) };
    // ---- the wings breathe, and now and then they beat, twice
    let w = (c / 16.0 + sd as f32 * 0.17).fract() * 16.0;
    let hump = |at: f32, wide: f32| { let d = ((w - at) / wide).abs(); if d < 1.0 { soft(1.0 - d) } else { 0.0 } };
    let flap = 0.055 * (c * 0.62 + sd as f32).sin() - 0.20 * hump(0.3, 0.28) - 0.13 * hump(0.86, 0.24);
    let mut fallen = 0.0;
    for (w, (fins, lenses)) in q.fin.into_iter().zip(q.lens).enumerate() {
        for i in 0..5 {
            // ---- somebody is there: it takes them for the next, and one lens after another falls before its eye until they are sharp
            let rank = i * 2 + w;
            let k = if free { soft((u - 0.55 - 0.155 * rank as f32) / 0.30) } else { 0.0 };
            fallen += k;
            let own = 1.0 + flap * (1.0 - 0.10 * i as f32) + 0.02 * stir(c * 0.5, sd ^ (rank as u64 + 3));
            let a = Moth::angles(w, i, own * (1.0 - k));
            p.turn(fins[i], Vec3::Y, a[0]);
            p.turn(fins[i], Vec3::Z, a[1]);
            p.turn(lenses[i], Vec3::Y, a[2]);
            p.turn(lenses[i], Vec3::Z, stir(c * 1.1, sd ^ (rank as u64 + 31)) * 3.0 * (1.0 - k));
        }
    }
    // ---- the eye: it hangs there and looks about; whoever comes is looked at at once, and then it goes behind the lenses for that
    let every = 3.1 + (sd % 4) as f32 * 0.3;
    let g = c / every;
    let seen = |i: i32| [Vec3::new(0.0, 1.4, -2.6), Vec3::new(1.3, 1.2, -1.1), Vec3::new(-2.4, 1.7, -3.6), Vec3::new(2.6, 2.0, -3.4), Vec3::new(0.0, 2.5, -1.86), Vec3::new(-1.2, 1.1, -0.6), Vec3::new(0.3, 0.9, -0.7)][(crate::dice::mix(i as u64 ^ sd << 8) % 7) as usize];
    let about = seen(g.floor() as i32 - 1).lerp(seen(g.floor() as i32), soft(g.fract() * every / 0.28));
    let looks = soft(u / 0.30);
    let to = about.lerp(you, looks);
    let goes = if free { soft((u - 0.30) / 0.95) } else { 0.0 };
    let hangs = rest(q.at) + Vec3::new(stir(c * 0.31, sd ^ 41) * 0.10, stir(c * 0.27, sd ^ 42) * 0.09, stir(c * 0.23, sd ^ 43) * 0.08);
    let at = front(hangs, to).lerp(Vec3::from(BEHIND) + Vec3::new(0.0, 0.0, 0.02 * stir(c * 0.8, sd ^ 44)), goes);
    p.slide(q.at, at - rest(q.at));
    p.slide(q.to, to - rest(q.to));
    // (it blinks as anybody does, only seldom; and never while it looks at you)
    let b = (c / 5.3 + sd as f32 * 0.31).fract() * 5.3;
    let blink = if b < 0.16 { (b / 0.08 - 1.0).abs() } else { 1.0 };
    let (eye, way) = (Spot::On(q.at, Vec3::ZERO), Way::To(Spot::On(q.to, Vec3::ZERO)));
    p.reach[q.eye] = Some(Reach { from: eye, to: eye, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: 0.0, open: (0.74 + 0.26 * looks) * blink.max(looks), shake: Vec3::ZERO });
    if free {
        // ---- its pupil widens for whoever is new, and draws together with every lens
        let v = 0.10 + 0.14 * stir(c * 0.6, sd ^ 45) + looks * (0.85 - 0.155 * fallen);
        p.grow[q.pupil as usize] *= Vec3::new(1.0 + v, 1.0, 1.0 + v);
        for b in [q.held, q.stroke, q.label[0], q.label[1], q.figure[1], q.figure[2]] { p.grow[b as usize] = Vec3::splat(GONE); }
        for l in q.door { p.lamp[l] = 0.03; }
        // ---- a card is turned over, and turned back
        let d = (c / 11.0 + sd as f32 * 0.23).fract() * 11.0;
        p.turn(q.drum, Vec3::Y, 60.0 * (Ease::Snap.at(((d - 1.0) / 0.5).clamp(0.0, 1.0)) - Ease::Snap.at(((d - 3.2) / 0.5).clamp(0.0, 1.0))) + stir(c * 0.3, sd ^ 46) * 3.0);
        p.slide(q.pen, Vec3::X * 0.045 * (c * 0.95).sin());
    }
    p.turn(q.roll, Vec3::X, -(n.run * 9.0).rem_euclid(360.0));
    p.lamp[q.lamp] = 0.92 + 0.08 * stir(c * 7.0, sd ^ 47);
    // ---- feelers, belly, and the head that all this belongs to
    for (i, f) in q.feeler.into_iter().enumerate() {
        let x = if i == 0 { -1.0 } else { 1.0 };
        let s = sd ^ (i as u64 + 1) * 57;
        p.turn(f, Vec3::X, stir(c * 0.7, s) * 7.0 + stir(c * 9.0, s ^ 1) * (0.7 + 1.6 * m.fear) - 10.0 * looks);
        p.turn(f, Vec3::Z, x * (stir(c * 0.5, s ^ 2) * 6.0 - 8.0 * looks) + stir(c * 8.0, s ^ 3) * 0.7);
    }
    let breath = 1.0 + 0.022 * (c * 1.7).sin();
    p.grow[q.belly as usize] *= Vec3::new(breath, 1.0 + 0.010 * (c * 1.7 + 0.8).sin(), breath);
    let d = you - rest(q.oculist);
    let (yaw, pitch) = ((-d.x).atan2(-d.z).to_degrees().clamp(-40.0, 40.0), d.y.atan2(d.x.hypot(d.z)).to_degrees().clamp(-24.0, 6.0));
    let k = looks * if free { 1.0 } else { soft((2.2 - u) / 0.6) };
    p.turn(q.oculist, Vec3::X, -13.0 + stir(c * 0.22, sd ^ 48) * 3.0 + (pitch + 13.0) * k);
    p.turn(q.oculist, Vec3::Y, stir(c * 0.16, sd ^ 49) * 9.0 * (1.0 - k) + yaw * k + if m.cross > 0.4 { 14.0 * (1.0 - k) } else { 0.0 });
    p.turn(q.oculist, Vec3::Z, 6.0 * m.glad.max(0.0) * stir(c * 0.12, sd ^ 50));
    // ---- the hand cannot keep still either
    let h = rig.bone("hand.at");
    p.slide(h, Vec3::new(stir(c * 0.45, sd ^ 51), stir(c * 0.4, sd ^ 52), stir(c * 0.5, sd ^ 53)) * 0.045);
    let (at, way) = (Spot::On(h, Vec3::ZERO), Way::With(h, Vec3::new(0.15, -1.0, -0.35).normalize()));
    p.reach[q.hand] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: stir(c * 0.3, sd ^ 54) * 60.0, open: 0.30 + 0.30 * soft(stir(c * 0.8, sd ^ 55) * 2.0), shake: Vec3::ZERO });
}

// ------------------------------------------------------------------------------------------------ what it does

const FACE: Spot = Spot::Limb(J::Face, Vec3::ZERO);
const CARD: P3 = [0.0, 2.42, -1.56];

impl Moth {
    /// All that moves here belongs to the score; it begins as it hangs there: wide open.
    fn begins(&self, s: &mut Score) {
        for w in 0..2 { for i in 0..5 {
            let a = Moth::angles(w, i, 1.0);
            s.mine(self.fin[w][i]);
            s.mine(self.lens[w][i]);
            s.set(self.fin[w][i], Dof::RY, a[0]);
            s.set(self.fin[w][i], Dof::RZ, a[1]);
            s.set(self.lens[w][i], Dof::RY, a[2]);
        } }
        for b in [self.pupil, self.drum, self.pen] { s.mine(b); }
        for b in [self.held, self.stroke, self.label[0], self.label[1], self.figure[1], self.figure[2]] { s.set(b, Dof::Size, -1.0); }
        for l in self.door { s.mine_lamp(l); s.lamp(l, 0.0, 0.01, 0.03); }
        s.rests(self.eye, Spot::On(self.at, Vec3::ZERO), Way::To(Spot::On(self.to, Vec3::ZERO)));
    }
    /// One lens comes before their eye (0) or goes back to where it hangs (1), its finger bending round them.
    fn finger(&self, s: &mut Score, w: usize, i: usize, t: f32, secs: f32, k: f32, e: Ease) -> f32 {
        let a = Moth::angles(w, i, k);
        // (coming, it swings round first and sinks then; going, the other way about)
        let (first, then) = if k < 0.5 { (0.0, 0.18) } else { (0.18, 0.0) };
        s.go(self.fin[w][i], Dof::RY, t + secs * first, secs * 0.82, a[0], e);
        s.go(self.lens[w][i], Dof::RY, t + secs * first, secs * 0.82, a[2], Ease::Soft);
        let q = s.go(self.fin[w][i], Dof::RZ, t + secs * then, secs * 0.82, a[1], if k < 0.5 { Ease::Hit } else { Ease::Soft });
        if k < 0.5 { s.sound(q - 0.03, "arm.mill.lens", Spot::On(self.lens[w][i], Vec3::ZERO), 0.45, 1.12 - 0.07 * i as f32); }
        t + secs
    }
    /// So many lenses come before each eye, one after another: from the smallest, from the largest, the one eye first or both by turns. Says when the last has.
    /// (`wings`: 0 before their left, 1 before their right, 2 before both.)
    fn shuts(&self, s: &mut Score, t: f32, one: f32, step: f32, many: usize, wings: usize) -> f32 {
        let from = if s.dice.chance(0.5) || many == 5 { 0 } else { 5 - many };
        let mut v: Vec<(usize, usize)> = (from..from + many).flat_map(|i| [(0, i), (1, i)]).filter(|q| wings == 2 || q.0 == wings).collect();
        match s.dice.below(4) { 0 => {} 1 => v.reverse(), 2 => v.sort_by_key(|q| (q.0, 9 - q.1)), _ => s.dice.shuffle(&mut v) }
        let mut t = t;
        let mut end = t;
        for (w, i) in v { let secs = one * s.dice.range(0.85, 1.2); let e = *s.dice.pick(&[Ease::Oil, Ease::Snap, Ease::Stalk]); end = f32::max(end, self.finger(s, w, i, t, secs, 0.0, e)); t += step * s.dice.range(0.6, 1.4); }
        end
    }
    /// All of them go back at once, or one after another.
    fn spreads(&self, s: &mut Score, t: f32, secs: f32, step: f32) -> f32 {
        let mut v: Vec<(usize, usize)> = (0..5).flat_map(|i| [(0, i), (1, i)]).collect();
        if s.dice.chance(0.5) { v.reverse(); }
        let mut end = t;
        for (n, (w, i)) in v.into_iter().enumerate() {
            // (whatever has swung out of the way hangs straight again)
            if s.now(self.lens[w][i], Dof::RZ, t).abs() > 1.0 { s.go(self.lens[w][i], Dof::RZ, t + step * n as f32, secs * 0.6, 0.0, Ease::Soft); }
            if s.now(self.fin[w][i], Dof::RY, t).abs() < OPEN.abs() - 1.0 { end = f32::max(end, self.finger(s, w, i, t + step * n as f32, secs, 1.0, Ease::Oil)); }
        }
        s.sound(t, "arm.mill.glide", Spot::at([0.0, 2.0, -0.6]), 0.4, 1.1);
        end
    }
    /// A lens is flicked out of the way on its pivot, or falls back before the eye.
    fn flicks(&self, s: &mut Score, w: usize, i: usize, t: f32, out: bool) -> f32 {
        let x = if w == 0 { -1.0 } else { 1.0 };
        let q = s.go(self.lens[w][i], Dof::RZ, t, if out { 0.20 } else { 0.26 }, if out { -x * 108.0 } else { 0.0 }, if out { Ease::Snap } else { Ease::Hit });
        s.sound(if out { t } else { q - 0.03 }, if out { "arm.mill.tap" } else { "arm.mill.lens" }, Spot::On(self.lens[w][i], Vec3::ZERO), 0.4, 1.0 + 0.08 * i as f32);
        q
    }
    /// The lantern shows them another card.
    fn card(&self, s: &mut Score, t: f32, n: i32) -> f32 {
        // (it is made with the first towards the gallery: whoever is in it sees the one behind)
        let to = 180.0 - 60.0 * n as f32;
        s.sound(t, "arm.mill.points", Spot::On(self.drum, Vec3::ZERO), 0.4, 1.0);
        s.go(self.drum, Dof::RY, t, 0.45, to, Ease::Snap)
    }
    /// The needle writes: so long, so wide, so fast.
    fn writes(&self, s: &mut Score, t: f32, secs: f32, wide: f32, rate: f32) {
        let mut q = t;
        let mut x = 1.0;
        while q < t + secs { let long = s.dice.range(0.6, 1.4) / rate; let to = x * wide * s.dice.range(0.3, 1.0); q = s.go(self.pen, Dof::X, q, long, to, Ease::Line); x = -x; }
        s.go(self.pen, Dof::X, q, 0.15, 0.0, Ease::Soft);
        s.hum(t, secs, "arm.on.mill.pen", Spot::On(self.pen, Vec3::ZERO), 0.25 + 3.0 * wide, 0.9 + rate * 0.02);
    }
    /// The eye goes there with its middle and looks at something.
    fn looks(&self, s: &mut Score, eye: &mut Hand, middle: P3, to: Vec3, at: Way, secs: f32, e: Ease) {
        s.point(eye, at, secs * 0.6);
        s.to(eye, Spot::At(front(middle.into(), to)), secs, e);
    }
    fn wide(&self, s: &mut Score, t: f32, secs: f32, v: f32) { s.go(self.pupil, Dof::Size, t, secs, v, Ease::Soft); }
    /// It shuts for a moment, as anybody's does.
    fn blinks(&self, s: &mut Score, eye: &Hand, t: f32, open: f32) {
        let h = Hand { t, ..*eye };
        s.open(&h, 0.0, 0.09, Ease::Line);
        let h = Hand { t: t + 0.12, ..*eye };
        s.open(&h, open, 0.13, Ease::Line);
    }
    /// One of the five lamps goes on: that is where they go. It hesitates, or a wrong one is on for a moment.
    fn tells(&self, s: &mut Score, t: f32, j: &Job) -> f32 {
        let n = (j.kind % 5) as usize;
        let mut t = t;
        if s.dice.chance(0.35) { let o = (n + s.dice.int(1, 4) as usize) % 5; s.lamp(self.door[o], t, 0.05, 0.9); s.lamp(self.door[o], t + 0.6, 0.05, 0.03); s.sound(t, "arm.mill.relay", Spot::at([-1.6, 1.9, 1.2]), 0.4, 1.0); t += 0.9; }
        for (dt, v) in [(0.0, 0.8), (0.07, 0.1), (0.13, 1.0)] { s.lamp(self.door[n], t + dt, 0.03, v); }
        s.sound(t, "arm.mill.relay", Spot::at([-1.6, 1.9, 1.2]), 0.6, 0.9);
        s.sees(0, t + 0.2, Some(Spot::at([-1.62, 1.9, 1.1])));
        t + 0.4
    }
    /// The hand takes the fork off its peg.
    fn takes_fork(&self, s: &mut Score, h: &mut Hand, m: &Hands) {
        let at = Spot::at([-1.72, 1.13, -0.42]);
        s.point(h, Way::DOWN, 0.4);
        s.open(h, 0.8, 0.3, Ease::Soft);
        s.to(h, at.off([0.0, 0.42, 0.0]), m.secsish(0.8), Ease::Soft);
        s.to(h, at.off([0.0, 0.05, 0.0]), m.secsish(0.35), Ease::Oil);
        s.open(h, 0.05, 0.15, Ease::Hit);
        s.wait(h, 0.16);
        s.sound(h.t, "arm.mill.take", at, 0.3, 1.5);
        s.go(self.fork, Dof::Size, h.t, 0.01, -1.0, Ease::Line);
        s.go(self.held, Dof::Size, h.t, 0.01, 0.0, Ease::Line);
        s.to(h, at.off([0.0, 0.40, 0.0]), m.secsish(0.4), Ease::Soft);
    }
    fn hangs_fork(&self, s: &mut Score, h: &mut Hand, m: &Hands) {
        let at = Spot::at([-1.72, 1.13, -0.42]);
        s.point(h, Way::DOWN, 0.4);
        s.to(h, at.off([0.0, 0.40, 0.0]), m.secsish(0.8), Ease::Soft);
        s.to(h, at.off([0.0, 0.05, 0.0]), m.secsish(0.35), Ease::Soft);
        s.go(self.fork, Dof::Size, h.t, 0.01, 0.0, Ease::Line);
        s.go(self.held, Dof::Size, h.t, 0.01, -1.0, Ease::Line);
        s.sound(h.t, "arm.mill.tap", at, 0.3, 1.6);
        s.open(h, 0.8, 0.15, Ease::Out);
        s.to(h, at.off([0.0, 0.36, 0.0]), m.secsish(0.3), Ease::Soft);
    }
}
/// They shut their eyes against the light, and open them again.
fn blink(s: &mut Score, t: f32, long: f32) {
    for e in 0..2 { s.lid(0, e, t, 0.0, Some(1.0)); s.lid(0, e, t + 0.01, 0.09, Some(0.05)); s.lid(0, e, t + long, 0.16, Some(1.0)); s.lid(0, e, t + long + 0.2, 0.0, None); }
}
/// They say so many words, or something says them with their lips.
fn speaks(s: &mut Score, t: f32, secs: f32, loud: f32) {
    let mut q = t;
    while q < t + secs { let v = loud * s.dice.range(0.35, 1.0); s.lips(0, q, 0.08, Some(v)); q += s.dice.range(0.10, 0.19); }
    s.lips(0, t + secs, 0.12, Some(0.0));
    s.lips(0, t + secs + 0.15, 0.0, None);
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = robin::Robin::of(rig);
    let q = Moth::of(rig);
    q.begins(&mut s);
    let t = d.comes(&mut s, rig, j);
    s.sees(0, 0.0, Some(Spot::On(rig.arms[q.eye].tool, Vec3::ZERO)));
    if !j.awake { s.power(0, 0.0, 0.0, Some(0.0)); for e in 0..2 { s.lid(0, e, 0.0, 0.0, Some(0.3)); } }
    let t = match j.option { 0 => sight(&mut s, rig, &q, j, t), 1 => voice(&mut s, rig, &q, j, t), 2 => past(&mut s, rig, &q, j, t), _ => price(&mut s, rig, &q, j, t) };
    let e = d.goes(&mut s, t);
    s.sound(e - 0.45, "arm.mill.clip", Spot::On(d.cup, Vec3::Y * 0.1), 0.8, 1.0);
    for l in q.door { s.lamp(l, e, 0.01, 0.03); }
    s.done()
}

/// "Better, or worse?"
fn sight(s: &mut Score, _: &Rig, q: &Moth, j: &Job, t0: f32) -> f32 {
    let c = j.cruel;
    let m = Hands::new(c, 0.2, 1.3 - 0.45 * c);
    let (face, card, you) = (Vec3::from(EYES), Vec3::from(CARD), Spot::On(q.you, Vec3::ZERO));
    let x = s.dice.sign();
    let mut eye = s.hand_at(q.eye, t0 * 0.4);
    s.open(&eye, 1.0, 0.4, Ease::Snap);
    // ---- it has a look at them first, from quite near; and its pupil says what it thinks of them
    q.looks(s, &mut eye, [x * 0.26, 2.10, -1.20], face, Way::To(FACE), m.secsish(0.9), Ease::Stalk);
    q.wide(s, eye.t - 0.5, 0.6, 0.75);
    let w = m.secsish(0.3 + 1.1 * c);
    s.wait(&mut eye, w);
    // ---- and the wings shut: both of them; or first the one, and then the other; or both, and the eye goes round before them and looks at them from the far end of all that glass
    let way = s.dice.weighted(&[1.0, 1.0, if c > 0.25 { 0.9 } else { 0.0 }]);
    let mut wing = if way == 1 { s.dice.below(2) } else { 2 };
    let many = if c < 0.3 { 3 } else if way == 1 { 5 } else { *s.dice.pick(&[3usize, 4, 5, 5]) };
    s.say(eye.t - 0.2, Voice::Head, "still");
    let mut n = s.dice.int(0, 1);
    q.card(s, t0 + 0.2, n);
    let shut = q.shuts(s, eye.t - 0.5, m.secsish(0.62), m.secsish(if way == 1 { 0.26 } else { 0.17 }), many, wing);
    s.sees(0, shut - 0.6, Some(Spot::at(CARD)));
    s.cue(shut - 0.4, What::Dread(0.15));
    // the eye settles over their crown, and reads the same card as they do
    let (over, there, turned) = if way == 2 { ([x * 0.40, 1.70, -1.84], face, Way::To(FACE)) } else { ([x * 0.24, 2.12, -0.86], card, Way::To(Spot::at(CARD))) };
    if way == 2 { q.looks(s, &mut eye, [x * 0.62, 2.10, -1.70], face, Way::To(FACE), m.secsish(0.6), Ease::Soft); }
    q.looks(s, &mut eye, over, there, turned, m.secsish(0.8), Ease::Oil);
    q.wide(s, eye.t - 0.4, 0.5, -0.25);
    let mut t = shut.max(eye.t) + 0.2;
    s.say(t, Voice::Head, "read");
    s.deed(t + 0.6, Deed::Ask);
    t += 1.0 + 0.4 * c;
    s.say(t, Voice::Victim, "reads");
    if j.awake { speaks(s, t, 0.8, 0.5); }
    q.writes(s, t + 0.1, 0.9, 0.05, 11.0);
    t += 1.2;
    // ---- one lens out, another in; and it is asked, and asked again
    let rounds = (1 + s.dice.int(0, 1) + (c > 0.5) as i32).max(1 + (way == 1) as i32);
    let mut last = (9usize, 9usize);
    for r in 0..rounds {
        let mut one = (if wing == 2 { s.dice.below(2) } else { wing }, s.dice.below(many.min(3)) + if many < 5 { 0 } else { 1 });
        if one == last { if wing == 2 { one.0 = 1 - one.0; } else { one.1 = (one.1 + 1) % 5; } }
        last = one;
        eye.t = eye.t.max(t - 0.2);
        // (it looks at the lens, not at them)
        if s.dice.chance(0.5) && way != 2 { q.looks(s, &mut eye, [x * 0.20, 2.14, -1.16], face, Way::To(FACE), m.secsish(0.5), Ease::Snap); q.wide(s, eye.t - 0.2, 0.3, 0.35); }
        let a = q.flicks(s, one.0, one.1, t, true);
        s.say(a + 0.25, Voice::Head, "better");
        let b = a + 0.9 + 0.6 * c;
        s.say(b, Voice::Victim, "better");
        if j.awake { speaks(s, b, 0.35, 0.5); }
        t = b + 0.6;
        if s.dice.chance(0.7) {
            t = q.flicks(s, one.0, one.1, t, false);
            s.say(t + 0.2, Voice::Head, "worse");
            if j.awake { s.say(t + 0.9 + 0.5 * c, Voice::Victim, "worse"); speaks(s, t + 0.9 + 0.5 * c, 0.4, 0.5); }
            t += 1.5 + 0.6 * c;
        }
        q.writes(s, t - 0.4, 0.4, 0.03, 9.0);
        if r + 1 < rounds {
            // the next card; one of them hangs upside down, and nobody says so
            n = if s.dice.chance(0.35) { 2 } else { n + s.dice.int(1, 3) * if s.dice.chance(0.5) { 1 } else { -1 } };
            t = q.card(s, t, n) + 0.2;
            if way == 1 {
                // ---- the other eye: this wing goes back, and that one comes round
                for i in 0..5 { q.finger(s, wing, i, t + 0.06 * i as f32, m.secsish(0.7), 1.0, Ease::Oil); }
                wing = 1 - wing;
                s.say(t + 0.2, Voice::Head, "other");
                if j.awake { blink(s, t + 0.5, 0.2); }
                t = q.shuts(s, t + 0.35, m.secsish(0.6), m.secsish(0.2), 5, wing) + 0.3;
            }
            if n == 2 { s.say(t + 0.8, Voice::Victim, "upside"); s.say(t + 2.0, Voice::Head, "upside"); s.sees(0, t + 0.5, Some(you)); s.sees(0, t + 1.3, Some(Spot::at(CARD))); t += 2.4; }
        }
        q.looks(s, &mut eye, over, there, turned, m.secsish(0.5), Ease::Soft);
    }
    // ---- it has seen enough. It looks at them once more, past all the glass, and the wings open
    eye.t = eye.t.max(t);
    q.looks(s, &mut eye, [x * 0.34, 2.02, -1.30], face, Way::To(FACE), m.secsish(0.6), Ease::Snap);
    q.blinks(s, &eye, eye.t + 0.1, 1.0);
    let w = 0.5 + 1.0 * c;
    s.wait(&mut eye, w);
    let step = if s.dice.chance(0.5) { 0.0 } else { 0.07 };
    let open = q.spreads(s, eye.t, m.secsish(0.9), step);
    if j.awake { blink(s, open - 0.4, 0.35); }
    s.sees(0, open, Some(you));
    s.say(open - 0.2, Voice::Head, "done");
    let t = q.tells(s, open + 0.2, j);
    s.deed(t, Deed::Serve(0));
    // (it goes on looking after them)
    eye.t = eye.t.max(t);
    q.wide(s, t, 0.6, 0.2);
    s.wait(&mut eye, 1.0);
    s.home(&mut eye, 1.3);
    t + 0.3 + 0.5 * c
}

/// Louder. Softer. The needle draws it; it is kept for bells and doors.
fn voice(s: &mut Score, rig: &Rig, q: &Moth, j: &Job, t0: f32) -> f32 {
    let c = j.cruel;
    let m = Hands::new(c, 0.2, 1.3 - 0.4 * c);
    let you = Spot::On(q.you, Vec3::ZERO);
    let mut hand = s.hand_at(q.hand, 0.2);
    let mut eye = s.hand_at(q.eye, t0 * 0.5);
    s.open(&eye, 1.0, 0.3, Ease::Snap);
    q.looks(s, &mut eye, [0.80, 1.66, -0.62], EYES.into(), Way::To(FACE), m.secsish(1.0), Ease::Oil);
    q.takes_fork(s, &mut hand, &m);
    hand.t = hand.t.max(t0 - 0.2);
    // ---- it is struck on the rim of the table, and set against the jaw
    let rim = Spot::at([TABLE[0] - 0.62, TABLE[1] + 0.10, TABLE[2] - 0.30]);
    let jaw = Spot::limb(J::Face, [-0.165, -0.115, 0.085]);
    let mut t = t0;
    for i in 0..if s.dice.chance(0.4 + 0.3 * c) { 2 } else { 1 } {
        s.point(&hand, Way::dir([0.3, -1.0, 0.1]), 0.3);
        s.to(&mut hand, rim.off([-0.10, 0.34, 0.0]), m.secsish(0.6), Ease::Soft);
        s.to(&mut hand, rim.off([0.0, 0.22, 0.0]), 0.12, Ease::Hit);
        s.sound(hand.t, "arm.mill.fork", rim, 0.7, 1.0);
        s.fx(hand.t, 0.10, Fx::Dust, rim, [0.0, 1.0, 0.0], 0.3);
        s.to(&mut hand, rim.off([-0.06, 0.36, -0.05]), 0.25, Ease::Out);
        s.shake(&hand, 1.4, 0.003, 30.0);
        // (all her glass sings with it)
        for w in 0..2 { for k in 0..5 { let b = q.lens[w][k]; for n in 0..8 { s.go(b, Dof::RZ, hand.t + 0.07 * n as f32, 0.07, if n == 7 { 0.0 } else if n % 2 == 0 { 3.5 } else { -3.5 }, Ease::Line); } } }
        s.point(&hand, Way::Body(J::Face, Vec3::new(1.0, 0.25, 0.15).normalize()), 0.4);
        s.to(&mut hand, jaw.off([-0.20, 0.05, 0.0]), m.secsish(0.5), Ease::Soft);
        s.to(&mut hand, jaw.off([-0.10, 0.02, 0.0]), m.secsish(0.25), Ease::Oil);
        if i == 0 { s.say(hand.t - 0.4, Voice::Head, "fork"); }
        s.cue(hand.t, What::Hurt(0.06));
        // it goes right through the head, and shakes the light in it
        let at = hand.t;
        for n in 0..9 { let a = 0.012 * (1.0 - n as f32 / 9.0) * if n % 2 == 0 { 1.0 } else { -1.0 }; s.perch(0, at + 0.06 * n as f32, 0.06, rig.at("robin.neck"), Quat::from_rotation_y(a * 3.0), Ease::Line); }
        s.perch(0, at + 0.56, 0.10, rig.at("robin.neck"), Quat::IDENTITY, Ease::Line);
        for n in 0..5 { s.power(0, at + 0.1 * n as f32, 0.05, Some(if n % 2 == 0 { 1.25 } else { 0.85 })); }
        s.power(0, at + 0.6, 0.0, None);
        s.wait(&mut hand, m.secsish(0.5));
        t = hand.t;
    }
    // ---- a sentence; louder; softer. The eye shuts, to hear better
    let refuses = j.awake && s.dice.chance(0.10 + 0.40 * j.fight);
    s.deed(t + 0.2, Deed::Ask);
    s.say(t + 0.1, Voice::Head, "say");
    let mut order = vec![("says", 0.55, 0.055, "louder"), ("loud", 1.0, 0.135, "softer"), ("soft", 0.22, 0.018, "enough")];
    if s.dice.chance(0.35) { order.swap(1, 2); order[0].3 = "softer"; order[1].3 = "louder"; order[2].3 = "enough"; }
    t += 1.3;
    for (i, (what, loud, wide, next)) in order.into_iter().enumerate() {
        let long = s.dice.range(1.4, 2.2) * (0.8 + 0.4 * c);
        if loud < 0.3 { eye.t = eye.t.max(t - 0.5); q.looks(s, &mut eye, [0.56, 1.62, -0.72], EYES.into(), Way::To(FACE), 0.5, Ease::Stalk); s.open(&eye, 0.0, 0.5, Ease::Soft); }
        if refuses {
            // ---- they press their lips together: the line stays flat, and that is filed as well
            s.lips(0, t, 0.05, Some(0.0));
            s.sees(0, t, Some(you));
            q.writes(s, t, long, 0.002, 6.0);
            if i == 0 { s.say(t + long * 0.6, Voice::Head, "flat"); }
        } else {
            s.say(t, Voice::Victim, what);
            if j.awake { speaks(s, t, long, loud); }
            q.writes(s, t + 0.05, long, wide, 13.0 + 8.0 * loud);
            if loud > 0.9 { s.cue(t + 0.2, What::Jolt(0.02)); q.wide(s, t, 0.3, -0.35); }
            s.sees(0, t, Some(if loud > 0.9 { Spot::On(rig.arms[q.eye].tool, Vec3::ZERO) } else { Spot::On(q.pen, Vec3::ZERO) }));
        }
        t += long + 0.3;
        s.say(t, Voice::Head, next);
        t += 0.9 + 0.8 * c;
    }
    eye.t = eye.t.max(t - 0.6);
    s.open(&eye, 1.0, 0.3, Ease::Snap);
    q.wide(s, eye.t, 0.4, 0.3);
    // ---- the strip is torn off, and hung up with the others
    // (the fork has stood at their jaw all the while)
    let long = (t - 0.4 - hand.t).max(0.0);
    s.shake(&hand, long, 0.0022, 24.0);
    s.wait(&mut hand, long);
    s.point(&hand, Way::dir([0.4, -0.9, 0.2]), 0.4);
    s.to(&mut hand, jaw.off([-0.30, 0.16, -0.10]), 0.4, Ease::Soft);
    s.sound(t - 0.3, "arm.mill.snip", Spot::On(q.pen, Vec3::ZERO), 0.5, 0.9);
    s.sound(t, "arm.mill.rustle", Spot::On(q.pen, Vec3::ZERO), 0.4, 1.0);
    s.deed(t, Deed::Serve(1));
    s.sees(0, t - 0.2, Some(Spot::On(q.pen, Vec3::ZERO)));
    q.hangs_fork(s, &mut hand, &m);
    s.home(&mut hand, 0.8);
    s.wait(&mut eye, 0.5 + c);
    s.home(&mut eye, 1.2);
    let e = q.tells(s, t + 0.6, j);
    e.max(hand.t - 1.6)
}

/// "What do you remember best?" And then it waits.
fn past(s: &mut Score, rig: &Rig, q: &Moth, j: &Job, t0: f32) -> f32 {
    let c = j.cruel;
    let m = Hands::new(c, 0.1, 1.05 - 0.25 * c);
    let you = Spot::On(q.you, Vec3::ZERO);
    let x = s.dice.sign();
    let mut eye = s.hand_at(q.eye, t0 * 0.5);
    // ---- the light goes down, the card is one that has been rubbed out; and the eye comes to their cheek
    s.lamp(q.lamp, t0, 1.6, 0.35);
    q.card(s, t0 + 0.3, 3);
    s.open(&eye, 0.55, 0.8, Ease::Soft);
    let near = [x * 0.74, 1.60, -0.80];
    q.looks(s, &mut eye, [x * 0.92, 1.86, -0.62], EYES.into(), Way::To(FACE), m.secsish(1.3), Ease::Oil);
    q.looks(s, &mut eye, near, EYES.into(), Way::To(FACE), m.secsish(0.9), Ease::Stalk);
    s.sees(0, eye.t - 0.6, Some(Spot::On(rig.arms[q.eye].tool, Vec3::ZERO)));
    s.cue(eye.t - 0.4, What::Dread(0.12));
    let mut t = eye.t + 0.4;
    s.say(t, Voice::Head, "best");
    s.deed(t + 1.2, Deed::Ask);
    s.sees(0, t + 1.5, Some(Spot::at([x * -0.6, 0.6, -2.6])));
    // ---- it waits. Nothing happens; only its pupil grows
    t += 1.6;
    let waits = s.dice.range(6.0, 9.0) + 4.0 * c;
    q.wide(s, t, waits * 0.9, 1.05);
    let places = [Spot::at([-0.6, 0.5, -2.6]), Spot::at([0.9, 2.9, -3.0]), you, Spot::at([0.0, 1.2, -3.4]), Spot::at([1.8, 1.4, -2.2])];
    let mut u = t + s.dice.range(0.8, 1.6);
    while u < t + waits - 1.6 { let p = *s.dice.pick(&places); s.sees(0, u, Some(p)); if s.dice.chance(0.4) { blink(s, u - 0.1, 0.12); } u += s.dice.range(1.0, 2.4); }
    let b = t + waits * s.dice.range(0.3, 0.6);
    q.blinks(s, &eye, b, 0.55);
    t += waits;
    // ---- they say it. It does not write at once: it looks; and then it writes all of it down
    let tale = s.dice.range(4.0, 6.0);
    s.say(t, Voice::Victim, "tells");
    if j.awake { speaks(s, t, tale, 0.45); }
    s.sees(0, t, Some(Spot::at([-0.5, 0.9, -3.0])));
    s.sees(0, t + tale * 0.7, Some(Spot::On(rig.arms[q.eye].tool, Vec3::ZERO)));
    let lies = j.awake && s.dice.chance(0.12 + 0.25 * j.fight);
    if lies {
        // (it is not true: the needle knows it before the eye does)
        q.writes(s, t + 0.3, 1.0, 0.03, 9.0);
        q.writes(s, t + 1.5, 1.6, 0.14, 26.0);
        q.wide(s, t + 2.6, 0.12, -0.55);
        s.open(&Hand { t: t + 2.6, ..eye }, 1.0, 0.12, Ease::Snap);
        s.say(t + 3.4, Voice::Head, "lies");
        s.sees(0, t + 3.2, Some(Spot::On(q.pen, Vec3::ZERO)));
        s.cue(t + 3.4, What::Dread(0.3));
        t += tale.max(4.6) + 1.0;
        s.say(t, Voice::Victim, "truth");
        if j.awake { speaks(s, t, 2.2, 0.3); }
        q.wide(s, t, 1.4, 0.9);
        t += 2.4;
    } else { q.writes(s, t + 0.8, tale, 0.05, 12.0); t += tale + 0.6; }
    // ---- after one word of it, it asks again
    eye.t = eye.t.max(t - 0.6);
    q.looks(s, &mut eye, [x * 0.66, 1.58, -0.90], EYES.into(), Way::To(FACE), m.secsish(0.9), Ease::Stalk);
    s.say(t + 0.4, Voice::Head, "more");
    s.say(t + 2.0, Voice::Victim, "more");
    if j.awake { speaks(s, t + 2.0, 1.6, 0.4); }
    q.writes(s, t + 2.2, 1.7, 0.05, 12.0);
    t += 4.2;
    if j.option == 2 {
        // ---- and who else ought to be looked for?
        s.say(t, Voice::Head, "who");
        s.deed(t + 0.8, Deed::Ask);
        s.sees(0, t + 0.6, Some(you));
        let w = 1.8 + 2.0 * c;
        let tells = s.dice.chance(0.6);
        s.say(t + w, Voice::Victim, if tells { "name" } else { "nobody" });
        if j.awake { speaks(s, t + w, 0.7, 0.3); }
        q.writes(s, t + w + 0.2, 0.9, 0.05, 12.0);
        if tells { s.cue(t + w + 1.0, What::Dread(0.35)); }
        t += w + 1.6;
    }
    // ---- that was all it wanted to know. The sheet goes ahead
    s.say(t, Voice::Head, "thanks");
    s.sound(t + 0.5, "arm.mill.snip", Spot::On(q.pen, Vec3::ZERO), 0.5, 0.9);
    s.sound(t + 0.9, "arm.mill.tube", Spot::at([1.3, 1.6, -0.9]), 0.6, 1.0);
    s.deed(t + 0.9, Deed::Serve(2));
    s.sees(0, t + 0.8, Some(Spot::On(q.pen, Vec3::ZERO)));
    s.lamp(q.lamp, t + 0.4, 1.0, 1.0);
    q.wide(s, t + 0.3, 0.8, 0.0);
    eye.t = eye.t.max(t + 0.4);
    s.open(&eye, 0.85, 0.4, Ease::Soft);
    s.home(&mut eye, 1.6);
    q.tells(s, t + 1.2, j) + 0.3
}

/// A lid, a tooth, a label, a figure.
fn price(s: &mut Score, rig: &Rig, q: &Moth, j: &Job, t0: f32) -> f32 {
    let c = j.cruel;
    let m = Hands::new(c, 0.3, 1.55 - 0.55 * c);
    let x = s.dice.sign();
    let mut eye = s.hand_at(q.eye, t0 * 0.5);
    let mut hand = s.hand_at(q.hand, t0 * 0.3);
    s.open(&eye, 1.0, 0.3, Ease::Snap);
    q.looks(s, &mut eye, [x * 0.30, 2.06, -1.26], EYES.into(), Way::To(FACE), m.secsish(0.8), Ease::Snap);
    let from = Vec3::new(-0.8, 0.12, -0.7);
    let way = Way::Body(J::Face, -from.normalize());
    let mut looked = [0usize, 1];
    if s.dice.chance(0.5) { looked.reverse(); }
    hand.t = hand.t.max(t0 - 0.5);
    s.sees(0, t0 - 0.2, Some(Spot::On(rig.arms[q.hand].tool, Vec3::ZERO)));
    for what in looked {
        if what == 0 {
            // ---- an eye is held open with two fingers, and the great one looks into it
            let e = s.dice.below(2);
            let ex = if e == 0 { -0.085 } else { 0.085 };
            let lid = FACE.off([ex, 0.055, -0.015]);
            s.point(&hand, way, 0.4);
            s.open(&hand, 0.5, 0.3, Ease::Soft);
            s.comes_near(&mut hand, &m, lid, from, 0.18);
            s.to(&mut hand, lid.off([0.0, -0.03, 0.0]), m.secsish(0.25), Ease::Oil);
            s.open(&hand, 0.12, 0.12, Ease::Hit);
            s.sound(hand.t, "arm.mill.lid", lid, 0.3, 1.3);
            s.lid(0, e, hand.t, 0.0, Some(1.0));
            s.lid(0, 1 - e, hand.t, 0.10, Some(0.35));
            s.lid(0, e, hand.t + 0.05, m.secsish(0.25), Some(1.2));
            s.to(&mut hand, lid.off([0.0, 0.012, 0.0]), m.secsish(0.25), Ease::Oil);
            eye.t = eye.t.max(hand.t - 0.5);
            q.looks(s, &mut eye, [ex * 2.0 + 0.10 * x, 1.86, -1.42], EYES.into(), Way::To(FACE.off([ex, 0.0, 0.0])), 0.45, Ease::Stalk);
            q.wide(s, eye.t, 0.3, -0.45);
            s.eyes(0, hand.t, Some(Spot::On(rig.arms[q.eye].tool, Vec3::NEG_Y * 0.4)));
            let w = m.secsish(0.4 + 1.0 * c);
            s.wait(&mut hand, w);
            s.cue(hand.t - w * 0.5, What::Hurt(0.08));
            s.eyes(0, hand.t, None);
            s.open(&hand, 0.6, 0.12, Ease::Out);
            for i in 0..2 { s.lid(0, i, hand.t, 0.08, Some(0.1)); s.lid(0, i, hand.t + 0.22, 0.15, Some(1.0)); s.lid(0, i, hand.t + 0.45, 0.0, None); }
            s.to(&mut hand, lid.off((from * 0.22).into()), m.secsish(0.3), Ease::Soft);
        } else {
            // ---- the lips are parted; a tooth is tapped, and one hears whether it is their own
            let lip = FACE.off([0.0, -0.115, -0.020]);
            s.point(&hand, way, 0.4);
            s.open(&hand, 0.15, 0.3, Ease::Soft);
            s.comes_near(&mut hand, &m, lip, from, 0.16);
            s.to(&mut hand, lip.off([0.0, 0.0, -0.01]), m.secsish(0.25), Ease::Oil);
            s.lips(0, hand.t, 0.15, Some(0.55));
            s.open(&hand, 0.4, 0.15, Ease::Soft);
            s.wait(&mut hand, 0.2);
            for _ in 0..s.dice.int(1, 2) { s.to(&mut hand, lip.off([0.0, 0.004, 0.012]), 0.09, Ease::Hit); s.sound(hand.t, "arm.mill.tooth", lip, 0.45, 1.2); s.to(&mut hand, lip.off([0.0, 0.0, -0.02]), 0.16, Ease::Out); }
            eye.t = eye.t.max(hand.t - 0.7);
            q.looks(s, &mut eye, [-0.10 * x, 1.90, -1.46], EYES.into(), Way::To(FACE.off([0.0, -0.10, 0.0])), 0.4, Ease::Snap);
            let w = m.secsish(0.2 + 0.7 * c);
            s.wait(&mut hand, w);
            s.lips(0, hand.t, 0.12, Some(0.0));
            s.lips(0, hand.t + 0.2, 0.0, None);
            s.to(&mut hand, lip.off((from * 0.22).into()), m.secsish(0.3), Ease::Soft);
        }
        s.say(hand.t - 0.1, Voice::Head, if what == 0 { "lid" } else { "tooth" });
    }
    // ---- a label
    let reel = Spot::at([-1.54, 1.10, -0.44]);
    s.point(&hand, Way::DOWN, 0.4);
    s.to(&mut hand, reel.off([0.0, 0.22, 0.0]), m.secsish(0.6), Ease::Soft);
    s.to(&mut hand, reel, m.secsish(0.25), Ease::Oil);
    s.open(&hand, 0.04, 0.12, Ease::Hit);
    s.sound(hand.t + 0.1, "arm.mill.tag", reel, 0.4, 1.1);
    s.go(q.label[0], Dof::Size, hand.t + 0.12, 0.05, 0.0, Ease::Line);
    s.wait(&mut hand, 0.2);
    let tie = Spot::limb(J::Neck, [-0.10, 0.02, -0.13]);
    s.point(&hand, Way::Body(J::Neck, Vec3::new(0.7, -0.2, 0.7).normalize()), 0.5);
    s.to(&mut hand, reel.off([0.1, 0.26, 0.0]), m.secsish(0.3), Ease::Soft);
    s.to(&mut hand, tie.off([-0.20, 0.06, -0.18]), m.secsish(0.6), Ease::Soft);
    s.to(&mut hand, tie, m.secsish(0.3), Ease::Oil);
    s.sees(0, hand.t - 0.3, Some(Spot::at([1.30, 1.62, -0.95])));
    // ---- and the figure turns over: too high; a stroke through it, before their eyes; and lower
    let mut t = hand.t;
    let flap = |s: &mut Score, t: f32, off: Id, on: Id| { s.go(off, Dof::Size, t, 0.02, -1.0, Ease::Line); s.go(on, Dof::Size, t, 0.02, 0.0, Ease::Line); s.set(on, Dof::RX, 70.0); s.go(on, Dof::RX, t, 0.22, 0.0, Ease::Hit); s.sound(t, "arm.mill.flapdown", Spot::On(on, Vec3::ZERO), 0.5, 1.1); };
    if s.dice.chance(0.45 + 0.35 * c) {
        flap(s, t, q.figure[0], q.figure[1]);
        s.say(t + 0.3, Voice::Head, "high");
        let w = 0.9 + 1.1 * c;
        s.go(q.stroke, Dof::Size, t + w, 0.12, 0.0, Ease::Hit);
        s.sound(t + w, "arm.mill.chalk", Spot::On(q.stroke, Vec3::ZERO), 0.6, 0.8);
        s.cue(t + w, What::Dread(0.2));
        t += w + 0.7;
        s.go(q.stroke, Dof::Size, t, 0.02, -1.0, Ease::Line);
        flap(s, t, q.figure[1], q.figure[2]);
    } else { flap(s, t, q.figure[0], q.figure[2]); }
    s.say(t + 0.35, Voice::Head, "figure");
    s.say(t + 1.3, Voice::Victim, "figure");
    s.open(&hand, 0.7, 0.15, Ease::Out);
    hand.t = hand.t.max(t - 0.2);
    s.go(q.label[0], Dof::Size, hand.t, 0.02, -1.0, Ease::Line);
    s.go(q.label[1], Dof::Size, hand.t, 0.02, 0.0, Ease::Line);
    s.go(q.label[1], Dof::RX, hand.t, 0.5, -10.0, Ease::Out);
    s.go(q.label[1], Dof::RX, hand.t + 0.5, 0.7, 0.0, Ease::Soft);
    s.to(&mut hand, tie.off([-0.22, 0.02, -0.20]), m.secsish(0.35), Ease::Out);
    // ---- the hand comes down on it once, flat: sold
    s.open(&hand, 0.0, 0.2, Ease::Snap);
    s.to(&mut hand, tie.off([-0.05, 0.02, -0.05]), 0.12, Ease::Hit);
    s.sound(hand.t, "arm.mill.stamp", tie, 0.6, 1.2);
    s.deed(hand.t, Deed::Stamp);
    s.to(&mut hand, tie.off([-0.24, 0.10, -0.22]), 0.3, Ease::Out);
    s.home(&mut hand, 0.9);
    let t = q.tells(s, t + 1.0, j);
    s.deed(t, Deed::Serve(3));
    eye.t = eye.t.max(t - 0.8);
    s.home(&mut eye, 1.1);
    // (the label goes with them; the board is wiped)
    let end = t.max(hand.t - 0.8) + 0.2;
    s.go(q.label[1], Dof::Size, end, 0.05, -1.0, Ease::Line);
    flap(s, end + 0.6, q.figure[2], q.figure[0]);
    end
}
// 
