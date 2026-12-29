//! A heart as big as a cart, beating, and somebody small hung before it on a hose. (-14; runs it: head)
//!
//! Four chambers of staves hung from their valves like tulips, head down: when they fill, the staves part, and what burns in there is seen from the whole gallery;
//! when they shut, it is dark. Every press and jaw in the house is moved by it, so it never stops. Whoever sits beside it keeps it in time, and may not lose count.
//!
//! `out.0`: the rail. `neck.0`: whoever keeps the time. `chair`: whoever is given somebody else's oil (`give`) sits there from the beginning, on foot there and
//! away again; in the score they are who 1.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Part, J};
use crate::dice::{mix, stir};
use crate::kit::{F, Id, P3};
use crate::phrases::Hands;
use crate::rig::{Cord, Join, Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What, BEAT};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{PI, TAU};
use Temper::*;
use Voice::{Head as H, Second as N, Victim as V, Watcher as W};

pub const MAKE: Make = Make {
    id: "drain",
    name: "the heart",
    sort: Sort::Station,
    room: [6.9, 5.5, 5.8],
    options: &[
        Choice { id: "oil", name: "Oil", about: "Out at the heel. Nine tenths of it.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "low", name: "Low", about: "Awake, and too weak to lift a hand. For the peace of the Line.", takes: takes::BODY },
        Choice { id: "dry", name: "To the last", about: "Both veins, and the cold one. Wrung out at the end.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "give", name: "From one to the other", about: "Whoever sits in the chair gets it, warm.", takes: takes::BODY },
        Choice { id: "fill", name: "Fill up", about: "For our own. Or for yours, at a price.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.4, 16.0, 4.0, 9.0],
};

const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    // ---- whoever hangs there
    l(V, "sees", Any, "It is beating. Why is it beating?"),
    l(V, "sees", Talks, "I had thought of a pump. I had quite made up my mind to a pump."),
    l(V, "sees", Warns, "{next}, when you come round the corner, look at the floor first. Then slowly."),
    l(V, "sees", Pleads, "Could it stop while I am here? Only while I am here."),
    l(V, "sees", Proud, "I have heard you all the way down. So that is what you look like."),
    l(V, "sees", Fights, "Not to that. Turn me round. Turn me round!"),
    l(V, "sees", Bargains, "I am very low already. There is hardly enough left to move your needle."),
    l(V, "sees", Numb, "It is warm here. That is something."),
    l(V, "needle", Any, "That is cold."),
    l(V, "needle", Pleads, "Not so deep. Please. It does not have to be so deep."),
    l(V, "needle", Talks, "It is the sound I mind, not the rest. Does it have to be there?"),
    l(V, "needle", Fights, "Take it out. Take it out, or I kick."),
    l(V, "needle", Proud, "I felt nothing. Write that down."),
    l(V, "needle", Numb, "Oh. That is me, running."),
    l(V, "glass", Any, "Is that all mine?"),
    l(V, "glass", Talks, "I had no idea there was so much of it. One never sees it."),
    l(V, "glass", Pleads, "It is past the line. You can see that it is past the line."),
    l(V, "glass", Bargains, "Leave me the last two lines. I work very well on two lines."),
    l(V, "glass", Proud, "A clean black. You will not see a cleaner one today."),
    l(V, "glass", Numb, "It goes up so evenly."),
    l(V, "bite", Any, "I can hear my own teeth."),
    l(V, "bite", Fights, "You will have to do those straps up better than that."),
    l(V, "bite", Pleads, "I can be quiet by myself. I can. There is no need for this."),
    l(V, "bite", Talks, "Every time it does that I lose a word. There was a word just now."),
    l(V, "limp", Any, "I told it to stay up. It was told."),
    l(V, "limp", Pleads, "Is somebody holding my hand? I should like to know who."),
    l(V, "limp", Proud, "You may let go. It will fall. Now we have both seen it."),
    l(V, "limp", Numb, "That is my arm. It does not want anything."),
    l(V, "cold", Any, "I am not cold. What is it, if I am not cold?"),
    l(V, "cold", Talks, "My knee is ticking. It ticks like a kitchen at night."),
    l(V, "cold", Pleads, "There is none left. Listen to it. That is only air."),
    l(V, "cold", Fights, "The rest you will have to come and get."),
    l(V, "cold", Warns, "{next}, it begins in the fingers. Hold on to something while you can."),
    l(V, "whom", Any, "Who is that in the chair?"),
    l(V, "whom", Pleads, "They are only tired. They want a night's sleep. They do not want mine."),
    l(V, "whom", Bargains, "Take half. Then we are both half. That would be fair."),
    l(V, "whom", Proud, "Look at me while you have it."),
    l(V, "whom", Talks, "Do they know where it comes from? Somebody ought to say."),
    l(V, "warm", Any, "You have some colour now."),
    l(V, "warm", Talks, "I ran four years on that. It is good oil. Do not let it stand overnight."),
    l(V, "warm", Pleads, "Ask them if it is enough. Ask them. They can speak now."),
    l(V, "warm", Proud, "You sit up straighter than I ever did."),
    l(V, "warm", Numb, "It is going somewhere, at least."),
    l(V, "whose", Any, "It is still warm. Whose is it?"),
    l(V, "whose", Talks, "That is not my make. I can taste it. Who was it?"),
    l(V, "whose", Pleads, "I do not want it, if it was somebody's."),
    l(V, "whose", Proud, "I did not ask for this. I want that known."),
    l(V, "full", Any, "I can feel my feet. I had got used to doing without."),
    l(V, "full", Talks, "There is somebody else's morning in my knees."),
    l(V, "full", Numb, "Thank you. I think."),
    // ---- whoever keeps the time
    l(H, "prick", Exact, "Hold still. It saves you a second one."),
    l(H, "prick", Soft, "I only count. It is the others that have the needles. I only count."),
    l(H, "prick", Fond, "There is always one good vein. We shall find yours together."),
    l(H, "prick", Sour, "Hold still, or do not. It goes in either way."),
    l(H, "prick", Keen, "Ready? I ask because one asks."),
    l(H, "theirs", Exact, "There. Forty-four to the minute. From now on we keep your time."),
    l(H, "theirs", Soft, "That is you. I have it. I go with you as far as it goes."),
    l(H, "theirs", Fond, "Do you hear it? The whole house is walking in your step."),
    l(H, "theirs", Sour, "Slower than ours. Now everything upstairs will be late."),
    l(H, "theirs", Keen, "I have it. One, and. One, and."),
    l(H, "stops", Exact, "That was the last one."),
    l(H, "stops", Soft, "Not yet. Somebody say something. Not yet."),
    l(H, "stops", Fond, "Wait. Listen to that. Nothing, in all this house."),
    l(H, "stops", Sour, "Every time. One would think I had got used to it."),
    l(H, "again", Exact, "{no}. Nine tenths. Next."),
    l(H, "again", Soft, "And one. And one. I am sorry, I have to go on. And one."),
    l(H, "again", Fond, "You kept very good time, {name}. I shall miss it until supper."),
    l(H, "again", Sour, "And one. And somebody wipe that up."),
    l(H, "stays", Any, "Nobody has asked for this. It is only a hand."),
    l(H, "stays", Soft, "That is my hand. It is the only one they gave me. Have it for a little."),
    l(H, "low", Exact, "For the peace of the Line. You will hear everything. You will only not do anything about it."),
    l(H, "low", Soft, "This does not take your oil. It takes what you do with it."),
    l(H, "low", Fond, "You have been so lively. I have been asked to help you with that."),
    l(H, "low", Sour, "There has been a complaint about the noise you make."),
    l(H, "gone", Exact, "Too far. Once more, and briefly."),
    l(H, "gone", Soft, "No. Come back. That was one too many. Come back."),
    l(H, "gone", Sour, "There. Now they will say that it was me."),
    l(H, "lift", Exact, "Lift your hand, please. Thank you."),
    l(H, "lift", Fond, "Give me your hand. There. And now keep it up, if you can."),
    l(H, "lift", Soft, "I have to see whether it falls. I am sorry. It falls."),
    l(H, "lift", Sour, "Up. And down it goes."),
    l(H, "both", Exact, "Both veins, the black one and the white one. It takes a little longer."),
    l(H, "both", Soft, "Do not look at the glass. Look at me. I am only counting."),
    l(H, "both", Fond, "All of it, today. It is seldom that all of somebody is wanted."),
    l(H, "wring", Exact, "There is always a cupful in the knees."),
    l(H, "wring", Soft, "They are not here any more. I say that every time. They are not here any more."),
    l(H, "wring", Fond, "One more tooth. You would not want any of it to be wasted."),
    l(H, "wring", Sour, "Round with it. It is what one does with towels."),
    l(H, "chair", Exact, "Sleeve up, in the chair. It will be warm. That is as it should be."),
    l(H, "chair", Soft, "You in the chair, do not look, if you can help it. Most look."),
    l(H, "chair", Fond, "Two of you, and one of me. We shall manage."),
    l(H, "fill", Exact, "Full measure. It has been standing since noon."),
    l(H, "fill", Soft, "For once it goes the other way. I do like it when it goes the other way."),
    l(H, "fill", Fond, "I have kept you a good one. He had hardly used it."),
    l(H, "enough", Any, "That was one too many."),
    l(H, "enough", Sour, "Over the brim. As usual."),
    l(H, "enough", Keen, "Full! I did say when. I did not say it to you."),
    // ---- whoever sits in the chair, and whoever looks on
    l(N, "given", Any, "It does what I tell it. Look. It does what I tell it."),
    l(N, "given", Soft, "My hand is warm. It never was."),
    l(N, "given", Proud, "One gets used to it sooner than one would think."),
    l(N, "thanks", Any, "Thank you. I do not know to whom one says it."),
    l(N, "thanks", Exact, "That will do me until spring."),
    l(N, "thanks", Soft, "Is it customary to say something?"),
    l(W, "quiet", Any, "Has it stopped?"),
    l(W, "quiet", Soft, "Do not say anything. It is listening."),
];

// ------------------------------------------------------------------------------------------------ how it is made

/// A chamber: where its valve is, how it leans, how far out its skin is at which depth under the valve, how deep it is for its width, how many staves.
struct Chamber {
    name: &'static str,
    at: P3,
    deg: P3,
    line: &'static [[f32; 2]],
    deep: f32,
    n: usize,
}
const CHAMBERS: [Chamber; 4] = [
    // their left and right as anatomists have it: seen from before, the great one is on the right
    Chamber { name: "lv", at: [-0.30, 3.22, 1.45], deg: [8.0, 0.0, -13.0], line: &[[0.40, 0.0], [0.64, 0.28], [0.76, 0.74], [0.72, 1.20], [0.52, 1.68], [0.26, 2.08], [0.08, 2.30]], deep: 0.90, n: 8 },
    Chamber { name: "rv", at: [0.64, 3.12, 1.20], deg: [11.0, 0.0, -14.0], line: &[[0.34, 0.0], [0.55, 0.24], [0.63, 0.62], [0.56, 1.02], [0.37, 1.42], [0.18, 1.72], [0.05, 1.86]], deep: 0.92, n: 7 },
    Chamber { name: "la", at: [-0.46, 3.36, 1.62], deg: [186.0, 0.0, -9.0], line: &[[0.32, 0.0], [0.54, 0.16], [0.60, 0.44], [0.46, 0.74], [0.16, 0.96]], deep: 0.95, n: 6 },
    Chamber { name: "ra", at: [0.72, 3.26, 1.38], deg: [184.0, 0.0, 14.0], line: &[[0.32, 0.0], [0.58, 0.18], [0.65, 0.48], [0.50, 0.82], [0.16, 1.06]], deep: 0.92, n: 6 },
];
/// How many staves there are, chamber after chamber, and their names.
fn stave(c: usize, i: usize) -> String {
    format!("{}.{i}", CHAMBERS[c].name)
}
/// The rings of the great vessel: where it goes, up and through the ceiling.
const VESSEL: [P3; 6] = [[0.10, 3.45, 1.55], [0.04, 4.05, 1.30], [0.10, 4.62, 1.28], [0.34, 5.10, 1.62], [0.46, 5.50, 2.00], [0.48, 5.95, 2.10]];
const RINGS: usize = 9;
/// Whoever keeps the time: the end of their neck, and how they are turned.
const NECK: P3 = [1.42, 1.30, -0.92];
const NECK_DEG: f32 = 14.0;
/// The glass that is theirs, whoever hangs there: the middle of its foot. They have it before them, a little to the side.
const THEIRS: P3 = [-1.02, 1.24, -1.52];
/// How high the oil stands in it when it is full.
const FULL: f32 = 0.84;
/// The chair: whoever is given somebody else's oil sits here, and looks past them.
const CHAIR: P3 = [-1.92, 0.0, -1.42];
const CHAIR_DEG: f32 = -34.0;
/// The glasses of the house: where, and how high.
const HOUSE: [(f32, f32, f32); 6] = [(1.98, 1.05, 2.10), (2.46, 0.72, 1.78), (2.92, 0.36, 1.46), (-1.98, 1.05, 2.10), (-2.46, 0.72, 1.78), (-2.92, 0.36, 1.46)];

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let muscle = if black { S::SINEW_DARK } else { S::SINEW };
    let brass = if black { S::STEEL } else { S::BRASS };
    // (a lamp for the work, low down: hands and feet are seen by it, and no face)
    let low = |k: &mut Bench| k.lamp([0.03, -0.12, 0.05], [0.42, 0.25, 0.10], 2.4);
    // ---- a sump that it stands in, and the tray under whoever hangs there, with a gutter from the one to the other
    k.stand([0.0, 0.0, 1.35], [5.2, 0.34, 2.5], S::PLATE_DARK).panel(F::Front, 0.08);
    k.stand([0.0, 0.0, -0.75], [1.9, 0.10, 1.5], S::PLATE_DARK);
    k.cube([0.0, 0.115, -0.75], [1.66, 0.03, 1.26], S::OIL);
    k.sheet([-0.86, 0.165, -0.10], [1.72, 0.0, 0.0], [0.0, 0.0, -1.30], S::GRATE);
    k.both(|k| { k.beam([0.90, 0.14, -1.50], [0.90, 0.14, 0.0], 0.09, 0.12, S::IRON); });
    k.beam([-0.95, 0.14, -1.46], [0.95, 0.14, -1.46], 0.09, 0.12, S::HAZARD);
    k.gut(&[(Vec3::new(-0.90, 0.10, -1.40), 0.030), (Vec3::new(-0.98, 0.40, -1.36), 0.022), (Vec3::new(-0.92, 0.66, -1.28), 0.018), (Vec3::new(-0.78, 0.72, -1.18), 0.016)], 5, bone);
    // ---- the spine it is slung from, and what holds it: ribs, that give with every beat
    k.stand([0.0, 0.34, 2.42], [1.3, 0.50, 0.55], S::PLATE_RUST).panel(F::Sides, 0.08);
    k.spine(&[[0.0, 0.8, 2.46], [0.0, 2.2, 2.52], [0.0, 3.8, 2.50], [0.0, 5.3, 2.36], [0.0, 5.8, 2.20]], [0.0, 0.0, 1.0], 0.46, 0.34, bone);
    for (n, x) in [("cage.l", -1.0f32), ("cage.r", 1.0)] {
        k.part(n, [x * 0.16, 2.6, 2.34], |k| {
            for (i, (y, w, f)) in [(-1.12f32, 1.24f32, 1.62f32), (-0.34, 1.56, 1.98), (0.46, 1.66, 2.02), (1.22, 1.50, 1.74)].into_iter().enumerate() {
                // (one has been broken, and set in iron)
                let far = if x > 0.0 && i == 1 { 1.62 } else { 2.56 };
                let p = |a: f32, r: f32| (Vec3::new(x * a.sin().max(0.0).powf(0.80) * w, y - 0.30 * (a / 2.0).powi(2), -(1.0 - a.cos()) * 0.5 * f), r);
                let path: Vec<(Vec3, f32)> = (0..9).map(|j| { let u = j as f32 / 8.0; p(u * far, 0.100 * (1.0 - 0.62 * u * u) * if j == 8 && far > 2.0 { 0.35 } else { 1.0 }) }).collect();
                k.gut(&path, 6, bone);
                if far < 2.0 { let (q, _) = p(far, 0.0); k.gut(&[(q + Vec3::new(-0.02, 0.0, 0.16), 0.088), (q, 0.092), (q + Vec3::new(0.02, -0.03, -0.30), 0.070), (q + Vec3::new(-0.20, -0.08, -0.62), 0.052), (q + Vec3::new(-0.62, -0.14, -0.72), 0.020)], 6, S::IRON); }
            }
            k.tube([0.0, -1.30, 0.0], [0.0, 1.45, 0.0], 0.060, 6, S::IRON);
        });
    }
    // ---- the four chambers
    for (ci, c) in CHAMBERS.iter().enumerate() {
        let great = ci < 2;
        let b = k.bone_r(c.name, c.at, c.deg);
        k.on(b, |k| {
            // the valve: a ring with bolts through it
            let r0 = c.line[0][0];
            k.within(Affine3A::from_scale(Vec3::new(1.0, 1.0, c.deep)), |k| { k.flange([0.0; 3], [0.0, 1.0, 0.0], r0 * 0.94, 10, S::IRON); });
            for i in 0..c.n {
                let a = (i as f32 + 0.5) / c.n as f32 * TAU;
                let q = k.bone_r(&stave(ci, i), [-a.sin() * r0, 0.0, -a.cos() * r0 * c.deep], [0.0, a.to_degrees(), 0.0]);
                let back = Affine3A::from_rotation_translation(Quat::from_rotation_y(a), Vec3::new(-a.sin() * r0, 0.0, -a.cos() * r0 * c.deep)).inverse();
                k.on(q, |k| {
                    // (every other one lies a little over its neighbours, like tiles)
                    let over = if i & 1 == 0 { 1.045 } else { 0.985 };
                    let half = PI / c.n as f32 * 1.03;
                    let at = |u: f32, r: f32, h: f32| { let w = a + u * half; back.transform_point3(Vec3::new(-w.sin() * r, -h, -w.cos() * r * c.deep)) };
                    let rings: Vec<Vec<Vec3>> = c.line.iter().map(|l| {
                        let r = l[0].max(0.05) * over;
                        let swell = |u: f32| r * (1.0 + 0.075 * (1.0 - u * u));
                        [(-1.0, 0.0), (-0.5, 0.0), (0.0, 0.0), (0.5, 0.0), (1.0, 0.0), (0.7, 1.0), (0.0, 1.0), (-0.7, 1.0)].iter().map(|(u, inner)| if *inner > 0.0 { at(*u, (r - 0.075).max(0.02), l[1]) } else { at(*u, swell(*u), l[1]) }).collect()
                    }).collect();
                    k.skin(&rings, [true, true], if great { muscle } else if black { S::HIDE.lit(0.42) } else if ci == 2 { S::BONE_RIBS } else { S::HIDE.dyed(0x5A2018, 0.5) });
                    // a rib of bone down its middle, or a vein that forks
                    let up = |j: usize, out: f32| at(0.0, c.line[j][0].max(0.05) * over * 1.075 + out, c.line[j][1]);
                    let m = c.line.len();
                    if i % 2 == 0 || !great {
                        let path: Vec<(Vec3, f32)> = (0..m).map(|j| (up(j, 0.012), if great { 0.044 } else { 0.030 } * (1.0 - 0.62 * j as f32 / m as f32))).collect();
                        k.gut(&path, 5, bone);
                    } else {
                        let path: Vec<(Vec3, f32)> = (0..m - 1).map(|j| (up(j, 0.016) + Vec3::X * 0.03 * ((j * 7 + i) as f32).sin(), 0.026 * (1.0 - 0.10 * j as f32))).collect();
                        k.gut(&path, 5, if black { S::HOSE } else { S::COPPER_PIPE });
                    }
                    k.tube([-0.06, 0.01, 0.02], [0.06, 0.01, 0.02], 0.030, 6, S::STEEL);
                    // (this one has burst, and a piece of boiler plate was riveted over it)
                    if (ci, i) == (1, 4) || (ci, i) == (2, 2) {
                        let j = 2;
                        let (p, q) = (up(j, 0.02), up(j + 1, 0.02));
                        k.beam(p.into(), q.into(), 0.34, 0.035, S::PLATE).draw(F::All, |t, _| for v in (1..t.h).step_by(4) { t.lift(1, v, 2.5); t.lift(t.w - 2, v, 2.5); });
                    }
                });
            }
        });
    }
    // ---- a vessel that forks over the front of it, and staples where the two have come apart once
    k.part("crown", [0.12, 2.6, 0.62], |k| {
        let m = if black { S::STEEL } else { S::COPPER_PIPE };
        k.gut(&[(Vec3::new(0.02, 1.20, 0.60), 0.085), (Vec3::new(0.02, 0.78, 0.14), 0.080), (Vec3::new(0.02, 0.30, -0.10), 0.068), (Vec3::new(-0.08, -0.25, -0.06), 0.055), (Vec3::new(-0.24, -0.78, 0.06), 0.040), (Vec3::new(-0.38, -1.22, 0.20), 0.014)], 7, m);
        for (y, z, x, dy, dz) in [(0.42f32, -0.08f32, -0.62f32, -0.22f32, 0.02f32), (0.05, -0.12, 0.46, -0.30, -0.02), (-0.34, -0.06, -0.46, -0.42, -0.06), (0.62, 0.02, 0.62, -0.16, 0.10)] {
            k.gut(&[(Vec3::new(-0.02, y, z), 0.046), (Vec3::new(x * 0.45, y + dy * 0.22, z - 0.10), 0.038), (Vec3::new(x * 0.85, y + dy * 0.62, z - 0.06 + dz), 0.026), (Vec3::new(x * 1.12, y + dy, z + 0.10 + dz), 0.010)], 5, m);
        }
        for (i, y) in [0.16f32, -0.08, -0.52, -0.66].into_iter().enumerate() {
            let (w, c) = (0.15 + 0.02 * i as f32, -0.03 - 0.10 * i as f32);
            k.gut(&[(Vec3::new(c - w, y, 0.10), 0.018), (Vec3::new(c - w * 0.9, y + 0.02, -0.14), 0.020), (Vec3::new(c + w * 0.9, y - 0.02, -0.15), 0.020), (Vec3::new(c + w, y, 0.10), 0.018)], 5, S::STEEL);
        }
    });
    // ---- what burns in them: one for the pair above, one for the pair below. It gives the bay its light
    for (n, a, b) in [("fire.v", 0usize, 1usize), ("fire.a", 2, 3)] {
        k.part(n, [0.15, if a == 0 { 2.35 } else { 3.75 }, 1.35], |k| {
            let o = Vec3::new(0.15, if a == 0 { 2.35 } else { 3.75 }, 1.35);
            for c in [&CHAMBERS[a], &CHAMBERS[b]] {
                let x = Affine3A::from_translation(-o) * Affine3A::from_rotation_translation(crate::kit::turn(c.deg), Vec3::from(c.at));
                k.within(x, |k| {
                    let line: Vec<[f32; 2]> = c.line.iter().map(|l| [(l[0] - 0.13).max(0.02), l[1] * 0.97]).collect();
                    k.lathe([0.0; 3], [0.0, -1.0, 0.0], &line, 10, S::LAMP_RED.weave(crate::paint::Weave::Sinew));
                });
            }
            k.lamp(if a == 0 { [-0.1, -0.15, -1.38] } else { [0.0, 0.1, -1.15] }, if a == 0 { [1.0, 0.13, 0.05] } else { [0.62, 0.08, 0.03] }, if a == 0 { 7.0 } else { 4.0 });
        });
    }
    // ---- the great vessel, in rings that swell one after another, up and out through the ceiling
    let way: Vec<Vec3> = crate::shapes::curve(&VESSEL.map(Vec3::from), 6);
    let long: f32 = way.windows(2).map(|w| w[0].distance(w[1])).sum();
    k.gut(&way.iter().step_by(3).map(|p| (*p, 0.20)).collect::<Vec<_>>(), 8, S::SINEW_DARK);
    for i in 0..RINGS {
        let (p, d) = crate::shapes::along(&way, (i as f32 + 0.5) / RINGS as f32 * long);
        k.part(&format!("ring{i}"), p.into(), |k| {
            let h = long / RINGS as f32;
            k.lathe((-d * h * 0.50).into(), d.into(), &[[0.21, 0.0], [0.285, h * 0.22], [0.305, h * 0.5], [0.285, h * 0.78], [0.21, h]], 10, if black { S::HOSE } else { S::GULLET });
        });
    }
    // ---- the veins: down to the presses at one side, up out of the floor at the other
    k.main_pipe(&[[1.10, 3.95, 1.75], [1.62, 4.40, 1.95], [2.30, 4.05, 2.18], [2.42, 2.2, 2.28], [2.42, 0.0, 2.28]], 0.17, if black { S::PLATE_DARK } else { S::COPPER_PIPE });
    k.main_pipe(&[[-0.86, 4.02, 1.95], [-1.34, 4.52, 2.10], [-2.06, 4.30, 2.24], [-2.30, 3.0, 2.30], [-2.30, 0.0, 2.30]], 0.21, S::RUSTED);
    lies(k, &[[-0.84, 1.10, 1.10], [-1.05, 0.72, 0.85], [-1.45, 0.50, 0.72], [-1.98, 0.62, 1.00]], 0.085, S::HOSE);
    lies(k, &[[0.30, 1.42, 0.92], [0.55, 0.86, 0.62], [1.20, 0.55, 0.60], [1.98, 0.66, 1.00]], 0.085, S::HOSE);
    k.gut(&[(Vec3::new(-0.80, 1.05, 1.12), 0.13), (Vec3::new(-0.62, 0.74, 0.95), 0.10), (Vec3::new(-0.40, 0.40, 0.70), 0.13), (Vec3::new(-0.34, 0.20, 0.50), 0.16)], 8, S::HOSE);
    k.tendons([0.05, 1.00, 2.20], [-0.95, 1.30, 1.40], [0.45, 1.72, 1.30], 5, 0.030, S::SINEW_DARK);
    // ---- the glasses of the house
    for (i, (x, z, h)) in HOUSE.into_iter().enumerate() {
        k.stand([x, 0.0, z], [0.46, 0.62, 0.46], S::PLATE_DARK).panel(F::Sides, 0.05);
        k.lathe([x, 0.62, z], [0.0, 1.0, 0.0], &[[0.22, 0.0], [0.22, 0.10], [0.17, 0.14]], 10, brass);
        k.tube([x, 0.74, z], [x, 0.74 + h, z], 0.155, 10, S::GLASS.glow(0.16).lit(1.10));
        k.lathe([x, 0.72 + h, z], [0.0, 1.0, 0.0], &[[0.20, 0.0], [0.20, 0.08], [0.10, 0.20], [0.05, 0.24], [0.05, 0.36]], 10, brass);
        for a in 0..3 { let a = (a as f32 + 0.25) / 3.0 * TAU; k.beam([x + a.sin() * 0.19, 0.70, z - a.cos() * 0.19], [x + a.sin() * 0.19, 0.76 + h, z - a.cos() * 0.19], 0.022, 0.022, brass); }
        k.part(&format!("oil{i}"), [x, 0.74, z], |k| { k.tube([0.0; 3], [0.0, h, 0.0], 0.168, 10, S::OIL); });
        k.part(&format!("float{i}"), [x, 0.74, z], |k| { k.tube([0.0, -0.012, 0.0], [0.0, 0.022, 0.0], 0.176, 10, bone); });
    }
    // ---- the glass that is theirs: they are let see it
    let [x, y, z] = THEIRS;
    k.lathe([x, 0.0, z], [0.0, 1.0, 0.0], &[[0.22, 0.0], [0.20, 0.04], [0.05, 0.10], [0.042, 0.55], [0.06, 0.60], [0.042, 0.66], [0.05, y - 0.10], [0.17, y - 0.02]], 9, brass);
    k.tube([x, y - 0.02, z], [x, y + 0.02, z], 0.185, 12, brass);
    k.tube([x, y + 0.02, z], [x, y + FULL + 0.06, z], 0.142, 12, S::GLASS.glow(0.30).lit(1.30));
    k.lathe([x, y + FULL + 0.05, z], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.17, 0.05], [0.13, 0.12], [0.05, 0.17], [0.045, 0.26]], 12, brass);
    for i in 0..8 { k.cube([x + 0.02, y + 0.10 + i as f32 * 0.10, z - 0.150], [if i % 2 == 1 { 0.12 } else { 0.07 }, 0.010, 0.012], S::ENAMEL); }
    for a in 0..3 { let a = (a as f32 + 0.5) / 3.0 * TAU; k.beam([x + a.sin() * 0.168, y, z - a.cos() * 0.168], [x + a.sin() * 0.168, y + FULL + 0.08, z - a.cos() * 0.168], 0.016, 0.016, brass); }
    k.part("theirs", [x, y + 0.02, z], |k| { k.tube([0.0; 3], [0.0, FULL, 0.0], 0.153, 12, S::OIL); });
    k.part("theirs.top", [x, y + 0.02, z], |k| { k.tube([0.0, -0.010, 0.0], [0.0, 0.016, 0.0], 0.158, 12, S::ENAMEL_RED); k.lamp([0.16, 0.20, -0.28], [0.10, 0.27, 0.18], 2.4); });
    lies(k, &[[x, y + FULL + 0.30, z], [x - 0.02, y + FULL + 0.52, z + 0.12], [x - 0.06, y + FULL + 0.30, z + 0.40], [x - 0.10, 1.20, z + 0.80], [x - 0.12, 0.60, z + 1.40], [x - 0.02, 0.42, z + 1.75]], 0.040, S::HOSE);
    // ---- whoever keeps the time: a case like a clock's, a pendulum, a key to wind them up, and a nerve from the nape to the heart
    let [x, _, z] = NECK;
    k.turned(NECK, [0.0, NECK_DEG, 0.0], |k| {
        k.taper([x, 0.0, z + 0.06], [0.62, 0.52], [x, 0.98, z + 0.04], [0.40, 0.36], S::PLATE_DARK).inlay(F::Front, 0.07, S::OIL);
        k.taper([x, 0.98, z + 0.04], [0.48, 0.42], [x, 1.06, z + 0.04], [0.44, 0.40], bone);
        k.spine(&[[x, 1.02, z + 0.30], [x, 1.40, z + 0.36], [x, 1.78, z + 0.31]], [0.0, 0.0, 1.0], 0.16, 0.11, bone);
        k.both_at(x, |k, m| { for (y, r) in [(1.36f32, 0.022f32), (1.52, 0.020), (1.68, 0.018)] { k.gut(&[(Vec3::new(0.02 * m, y, z + 0.33), r), (Vec3::new(0.22 * m, y + 0.02, z + 0.28), r), (Vec3::new(0.33 * m, y + 0.01, z + 0.08), r * 0.9), (Vec3::new(0.32 * m, y - 0.02, z - 0.10), r * 0.4)], 5, bone); } });
        k.part("pendulum", [x, 0.90, z - 0.24], |k| { k.tube([0.0, 0.0, 0.05], [0.0, 0.0, -0.03], 0.022, 6, brass); k.beam([0.0, 0.0, 0.0], [0.0, -0.60, 0.0], 0.016, 0.010, S::STEEL); k.lathe([0.0, -0.60, 0.012], [0.0, 0.0, -1.0], &[[0.02, 0.0], [0.082, 0.010], [0.082, 0.022], [0.02, 0.034]], 10, brass); });
        k.tube([x + 0.22, 0.62, z + 0.02], [x + 0.32, 0.62, z + 0.02], 0.030, 6, S::STEEL);
        k.part("key", [x + 0.33, 0.62, z + 0.02], |k| { k.tube([0.0; 3], [0.05, 0.0, 0.0], 0.018, 6, brass); for s in [-1.0f32, 1.0] { k.lathe([0.05, s * 0.072, 0.0], [1.0, 0.0, 0.0], &[[0.066, 0.0], [0.066, 0.014]], 9, brass); } });
        crate::station::throat::throat_in(k, 0, NECK, true, s.house);
    });
    let heart = 0;
    vein(k, "nerve", (heart, [x + 0.10, 1.02, z + 0.34], [0.2, 0.5, 1.0]), (heart, [1.12, 2.86, 0.82], [0.3, 0.1, -1.0]), 2.55, 0.050, 1.0, muscle);
    k.part("work", [-0.76, 0.68, -1.16], |k| {
        k.lathe([0.0, 0.05, 0.0], [0.35, -1.0, 0.35], &[[0.02, 0.0], [0.05, 0.03], [0.085, 0.11], [0.09, 0.13]], 9, if black { S::IRON } else { S::ENAMEL_GREEN });
        k.lathe([0.02, -0.02, 0.02], [0.35, -1.0, 0.35], &[[0.06, 0.0], [0.068, 0.035], [0.03, 0.055]], 8, S::LAMP_AMBER);
        low(k);
    });
    // ---- a dial: how hard it presses
    k.beam([1.90, 0.62, 0.95], [1.80, 2.95, 0.72], 0.05, 0.05, S::IRON);
    let _ = k.dial("dial", [1.80, 3.02, 0.68], [0.05, 0.1, -1.0], 0.23);
    // (before the hands, for once: they have to know where its loops and cuffs are)
    dock::build(k, s);
    // ---- the hands: two with needles, each with a vein of its own; one that holds; and the rod
    k.bare = true;
    k.arm("one", [-1.18, 0.34, 0.32], [0.0, -24.0, 0.0], Size { upper: 1.22, fore: 1.12, heft: 0.17 }, Look::Bone, Tool::Needle(0.34));
    k.arm("two", [1.02, 0.34, 0.38], [0.0, 24.0, 0.0], Size { upper: 1.26, fore: 1.18, heft: 0.17 }, Look::Bone, Tool::Needle(0.34));
    k.arm("hold", [0.92, 0.0, -1.60], [0.0, 160.0, 0.0], Size { upper: 1.12, fore: 1.04, heft: 0.13 }, Look::Insect, Tool::Tongs(0.26));
    k.arm("rod", [-0.92, 4.22, 0.46], [168.0, 0.0, 0.0], Size { upper: 1.34, fore: 1.30, heft: 0.13 }, Look::Insect, Tool::Rod(0.34));
    k.bare = false;
    k.beam([-0.92, 4.22, 0.45], [-0.40, 4.66, 1.50], 0.12, 0.12, S::IRON);
    let (one, two) = (k.arms[0].tool, k.arms[1].tool);
    vein(k, "vein.one", (one, [0.0, -0.02, 0.07], [0.0, 0.9, 0.6]), (0, [-0.98, 1.72, 0.72], [-0.7, -0.3, -0.8]), 2.8, 0.046, 1.0, S::HOSE);
    vein(k, "vein.two", (two, [0.0, -0.02, 0.07], [0.0, 0.9, 0.6]), (0, [1.02, 2.10, 0.60], [0.7, -0.3, -0.8]), 2.8, 0.046, 1.0, if black { S::SINEW_DARK } else { S::SINEW });
    // ---- two stirrups in the tray, for whoever is to be wrung out
    for (n, x) in [("stirrup.l", -0.17f32), ("stirrup.r", 0.17)] {
        k.part(n, [x, 0.17, -0.65], |k| {
            k.tube([0.0, -0.70, 0.0], [0.0, 0.0, 0.0], 0.026, 6, S::ROD);
            k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.035, 0.0], [0.088, 0.012], [0.094, 0.05], [0.082, 0.06]], 8, S::STEEL);
        });
    }
    // ---- a chair, the only one in the house: for whoever is given it
    k.turned([CHAIR[0], 0.0, CHAIR[2]], [0.0, CHAIR_DEG, 0.0], |k| {
        let [x, _, z] = CHAIR;
        let hide = if black { S::RUBBER } else { S::HIDE };
        k.stand([x, 0.10, z + 0.02], [0.60, 0.26, 0.58], S::PLATE_DARK);
        k.stand([x, 0.36, z], [0.56, 0.13, 0.54], hide);
        k.cube_r([x, 0.86, z + 0.33], [0.60, 0.86, 0.12], [9.0, 0.0, 0.0], hide).draw(F::Front, |t, _| for v in (4..t.h).step_by(6) { for u in ((3 + v / 6 % 2 * 3)..t.w).step_by(6) { t.lift(u, v, -3.0); t.lift(u, v + 1, 1.2); } });
        k.both_at(x, |k, m| {
            k.gut(&[(Vec3::new(0.27 * m, 0.02, z - 0.27), 0.034), (Vec3::new(0.29 * m, 0.10, z - 0.25), 0.050), (Vec3::new(0.30 * m, 0.42, z - 0.24), 0.034), (Vec3::new(0.34 * m, 0.70, z - 0.26), 0.036), (Vec3::new(0.35 * m, 0.74, z - 0.10), 0.044), (Vec3::new(0.35 * m, 0.74, z + 0.18), 0.040), (Vec3::new(0.30 * m, 0.80, z + 0.36), 0.030)], 6, bone);
            k.cube([0.35 * m, 0.785, z + 0.02], [0.10, 0.035, 0.34], hide);
            k.gut(&[(Vec3::new(0.27 * m, 0.02, z + 0.27), 0.032), (Vec3::new(0.27 * m, 0.16, z + 0.27), 0.040)], 6, bone);
        });
        k.cube([x + 0.35, 0.80, z - 0.10], [0.13, 0.05, 0.07], S::WEBBING);
        k.socket("chair", [x, 0.50, z + 0.02], [0.0, 0.0, -1.0]);
    });
    k.block([CHAIR[0], 0.0, CHAIR[2]], [0.8, 1.2, 0.8]);
    k.block([0.0, 0.0, 1.35], [5.2, 2.4, 2.5]);
    k.block([NECK[0], 0.0, NECK[2]], [0.7, 1.8, 0.7]);
    k.block([THEIRS[0], 0.0, THEIRS[2]], [0.4, 2.3, 0.4]);
}

/// A hose that lies still, of few corners.
fn lies(k: &mut Bench, path: &[P3], r: f32, m: crate::paint::Stuff) {
    let pts = crate::shapes::curve(&path.iter().map(|p| Vec3::from(*p)).collect::<Vec<_>>(), 6);
    let long: f32 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
    let n = ((long / (r * 1.5)) as usize).clamp(3, 40);
    let line: Vec<(Vec3, f32)> = (0..=n).map(|i| (crate::shapes::along(&pts, long * i as f32 / n as f32).0, if i & 1 == 0 { r } else { r * 0.80 })).collect();
    k.gut(&line, 6, m);
}
/// So many links to a vein; it swells where something runs through it.
const VEIN: usize = 22;
/// A hose of few corners, that beats: which part, where on it, which way it leaves; and the same for its other end.
fn vein(k: &mut Bench, name: &str, a: (Id, P3, P3), b: (Id, P3, P3), long: f32, r: f32, hang: f32, m: crate::paint::Stuff) {
    let l = long / VEIN as f32;
    let one = k.cast(|k| {
        let ring = |y: f32, r: f32| Bench::round(Vec3::Y * y, Vec3::Y, r, 6);
        k.skin(&[ring(-l * 0.60, r * 0.70), ring(-l * 0.14, r), ring(l * 0.20, r), ring(l * 0.60, r * 0.70)], [false, false], m);
    });
    let links: Vec<Id> = (0..VEIN).map(|i| k.free_bone(format!("{name}.{i}"))).collect();
    for q in &links { k.on(*q, |k| k.put(&one, Affine3A::IDENTITY)); }
    k.joins.push(Join::Cord(Cord { links, a: (a.0, a.1.into(), a.2.into()), b: (b.0, b.1.into(), b.2.into()), long, stiff: 0.6, hang, chain: false, live: 0.005 }));
}

impl Bench {
    /// The same on both sides of an upright plane at such an x: `m` is 1, and then -1; x is measured from the plane.
    fn both_at(&mut self, x: f32, f: impl Fn(&mut Bench, f32)) {
        self.moved([x, 0.0, 0.0], |k| { f(k, 1.0); f(k, -1.0); });
    }
}

// ------------------------------------------------------------------------------------------------ what it does by itself

fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// How far a chamber is shut at such a point of a beat (0 .. 1): quickly shut, held, slowly full again. The upper pair goes first.
fn squeeze(u: f32, upper: bool) -> f32 {
    let u = u.rem_euclid(1.0);
    let (a, b, c, d) = if upper { (0.0, 0.10, 0.16, 0.52) } else { (0.11, 0.24, 0.36, 0.86) };
    if u < a { 0.0 } else if u < b { soft((u - a) / (b - a)) } else if u < c { 1.0 } else { 1.0 - soft((u - c) / (d - c)) }
}
/// How far the staves part when a chamber is full, in degrees.
const PARTS: [f32; 4] = [7.0, 8.0, 9.0, 9.0];

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let s = mix(n.seed as u64 ^ 0xD4A1);
    throat::alive(rig, p, n, 0);
    let c = n.clock;
    let x = n.run / BEAT;
    let (i, u) = (x.floor(), x.fract());
    // ---- somebody comes: it clenches, dark, for as long as it takes to look; then it opens, all at once; and then it beats as if it had run
    let near = n.clocks.near;
    let hold = if near >= 0.0 { soft(near / 0.22) * (1.0 - soft((near - 1.0) / 0.10)) } else { 0.0 };
    let burst = if near >= 1.0 { soft((near - 1.0) / 0.10) * (1.0 - soft((near - 1.35) / 0.8)) } else { 0.0 };
    let runs = if near >= 1.2 { soft((near - 1.2) / 0.6) * (1.0 - soft((near - 16.0) / 8.0)) } else { 0.0 };
    // (now and then it waits a little between two beats, as if somebody had lost count)
    let lost = crate::dice::at(i as i32, 11, s) < 0.07 + 0.10 * n.mood.max(0.0);
    let u = if lost { ((u - 0.22) / 0.78).max(0.0) } else { u };
    let hard = 0.86 + 0.14 * stir(x * 0.21, s ^ 3);
    for (k, q) in CHAMBERS.iter().enumerate() {
        let upper = k >= 2;
        let late = [0.0, 0.03, 0.0, 0.04][k];
        let shut = squeeze(u - late, upper) * hard;
        let twice = squeeze(u - late + 0.5, upper) * 0.72 * runs;
        let shut = (shut.max(twice)).max(hold) * (1.0 - burst);
        let b = rig.bone(q.name);
        p.grow[b as usize] *= 1.0 + 0.030 - 0.085 * shut + 0.05 * burst;
        for j in 0..q.n {
            let one = stir(c * 0.7 + j as f32 * 1.7, s ^ (k as u64 * 16 + j as u64)) * 0.7;
            let own = PARTS[k] * (1.0 - shut) + one + burst * 9.0;
            p.turn(rig.bone(&stave(k, j)), Vec3::X, own.max(-0.3));
        }
    }
    let fire = |upper: bool| (0.26 + 0.74 * (1.0 - squeeze(u, upper).max(squeeze(u + 0.5, upper) * 0.72 * runs))) * (1.0 - 0.9 * hold) * (1.0 + 0.9 * burst);
    p.lamp[LAMP_V] *= fire(false);
    p.lamp[LAMP_A] *= fire(true);
    p.grow[rig.bone("fire.v") as usize] *= 1.0 - 0.05 * squeeze(u, false);
    // ---- the vessel swallows
    for k in 0..RINGS {
        let v = squeeze(u - 0.16 - 0.05 * k as f32, true).max(squeeze(u + 0.34 - 0.05 * k as f32, true) * runs * 0.7) * (1.0 - hold);
        p.grow[rig.bone(&format!("ring{k}")) as usize] *= Vec3::new(1.0 + 0.16 * v, 1.0, 1.0 + 0.16 * v);
    }
    for (b, d) in [("cage.l", 1.0f32), ("cage.r", -1.0)] { p.turn(rig.bone(b), Vec3::Y, d * (2.2 * (1.0 - squeeze(u, false)) - 2.4 * hold + 3.0 * burst)); }
    p.slide(rig.bone("crown"), Vec3::NEG_Z * (0.07 * (1.0 - squeeze(u, false).max(hold)) + 0.10 * burst));
    // ---- the glasses of the house: as full as they are, and what is in them rocks
    for (k, (_, _, h)) in HOUSE.into_iter().enumerate() {
        let level = (n.state + 0.04 * stir(k as f32 * 3.3, s ^ 40)).clamp(0.04, 0.97) + 0.012 * squeeze(u - 0.2 - 0.04 * (k % 3) as f32, true);
        p.grow[rig.bone(&format!("oil{k}")) as usize].y *= level;
        p.slide(rig.bone(&format!("float{k}")), Vec3::Y * h * level);
    }
    p.grow[rig.bone("theirs") as usize].y *= 0.03;
    p.slide(rig.bone("theirs.top"), Vec3::Y * FULL * 0.03);
    // ---- the pendulum goes at half the beat; whoever keeps the time nods with it
    let swing = (x * PI).cos();
    p.turn(rig.bone("pendulum"), Vec3::Z, swing * 17.0 * (1.0 - hold));
    p.turn(rig.bone("key"), Vec3::X, -(n.run * 9.0).rem_euclid(360.0));
    p.turn(rig.bone("dial"), Vec3::Z, 100.0 - 92.0 - 10.0 * squeeze(u, false) - 30.0 * burst + 5.0 * stir(c * 0.8, s ^ 7));
    let seat = rig.bone("seat0");
    p.turn(seat, Vec3::X, -1.6 * squeeze(u, true) * n.heads[0].there as u8 as f32);
    if let Some(e) = n.eyes {
        let k = since(near, 0.8, 2.0) * n.heads[0].awake() as u8 as f32;
        let d = e - Vec3::from(NECK);
        p.turn(seat, Vec3::Y, k * ((-d.x).atan2(-d.z).to_degrees() - NECK_DEG).clamp(-24.0, 24.0));
    }
    // ---- its hands have nothing to do: they go over the staves, they test the tray; and they lift their points when somebody is there
    let look = since(near, 0.5, 2.5);
    for (a, home, k) in [("one", Vec3::new(-0.92, 1.05, -0.62), 0u64), ("two", Vec3::new(0.98, 1.30, -0.40), 1), ("hold", Vec3::new(0.62, 0.92, -1.36), 2), ("rod", Vec3::new(-0.62, 2.72, -0.10), 3)] {
        let q = s ^ (50 + k * 7);
        let o = Vec3::new(stir(c * 0.31, q) * 0.12, stir(c * 0.27, q ^ 1) * 0.16, stir(c * 0.23, q ^ 2) * 0.10);
        let e = n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -5.0));
        let to = home + o * (1.0 - look) + (e - home).normalize_or(Vec3::NEG_Z) * 0.30 * look + Vec3::Y * 0.25 * look;
        let down = Vec3::new(stir(c * 0.2, q ^ 4) * 0.3, -1.0, -0.35);
        p.reach[rig.arm(a)] = Some(Reach { from: Spot::At(to), to: Spot::At(to), mix: 1.0, arc: Vec3::ZERO, way: (Way::Dir(down), Way::To(Spot::At(e)), look), roll: stir(c * 0.17, q ^ 5) * 30.0, open: 0.35 + 0.35 * stir(c * 0.5, q ^ 6), shake: Vec3::ZERO });
    }
    dock::habit(rig, p, n);
}
// (as they were made)
const LAMP_V: usize = 0;
const LAMP_A: usize = 1;
const LAMP_T: usize = 2;

// ------------------------------------------------------------------------------------------------ the heart, as a score moves it

struct Heart {
    chamber: [Id; 4],
    staves: Vec<(usize, Id)>,
    rings: Vec<Id>,
    cage: [Id; 2],
    crown: Id,
    pendulum: Id,
    theirs: Id,
    top: Id,
    veins: [Id; 2],
    nerve: Id,
}
impl Heart {
    fn of(rig: &Rig) -> Heart {
        let b = |n: &str| rig.bone(n);
        Heart {
            chamber: [0, 1, 2, 3].map(|i| b(CHAMBERS[i].name)),
            staves: (0..4).flat_map(|c| (0..CHAMBERS[c].n).map(move |i| (c, i))).map(|(c, i)| (c, b(&stave(c, i)))).collect(),
            rings: (0..RINGS).map(|i| b(&format!("ring{i}"))).collect(),
            cage: [b("cage.l"), b("cage.r")], crown: b("crown"), pendulum: b("pendulum"), theirs: b("theirs"), top: b("theirs.top"),
            veins: [b("vein.one.0"), b("vein.two.0")], nerve: b("nerve.0"),
        }
    }
    /// From here on it beats as it is told, and not by itself.
    fn mine(&self, s: &mut Score) {
        for b in self.chamber.iter().chain(self.staves.iter().map(|q| &q.1)).chain(&self.rings).chain(&self.cage).chain([&self.crown, &self.pendulum, &self.theirs, &self.top]) { s.mine(*b); }
        for l in [LAMP_V, LAMP_A, LAMP_T] { s.mine_lamp(l); }
        for (c, b) in &self.staves { s.set(*b, Dof::RX, PARTS[*c]); }
        s.set(self.pendulum, Dof::RZ, 17.0);
        s.set(self.theirs, Dof::Long, -0.97);
        s.set(self.top, Dof::Y, FULL * 0.03);
    }
    /// All its beats, in order: when, and how strong (1 as always). Where a long time lies between two it goes slack, and what burns in it goes down.
    fn beats(&self, s: &mut Score, v: &[(f32, f32)], end: f32) {
        let mut side = -1.0f32;
        for (i, &(t, m)) in v.iter().enumerate() {
            let next = v.get(i + 1).map_or(end.max(t + BEAT), |n| n.0);
            let gap = next - t;
            let fill = (gap - 0.44).clamp(0.18, 0.62);
            let wide = 1.0 + (m - 1.0).max(0.0) * 1.1;
            for (c, b) in self.chamber.iter().enumerate() {
                let a = t + if c >= 2 { 0.0 } else { 0.12 } + [0.0, 0.03, 0.0, 0.04][c];
                s.go(*b, Dof::Size, a, 0.13, -0.055 * m, Ease::Soft);
                s.go(*b, Dof::Size, a + 0.24, fill, 0.030 * wide, Ease::Soft);
            }
            for (c, b) in &self.staves {
                let a = t + if *c >= 2 { 0.0 } else { 0.12 } + [0.0, 0.03, 0.0, 0.04][*c] + s.dice.range(0.0, 0.025);
                let own = PARTS[*c] * s.dice.range(0.80, 1.20) * wide;
                s.go(*b, Dof::RX, a, 0.12, own * (1.0 - m).max(-0.05), Ease::Soft);
                s.go(*b, Dof::RX, a + 0.24, fill, own, Ease::Soft);
                if gap > 1.9 { s.go(*b, Dof::RX, a + 0.24 + fill, gap - fill - 0.5, own * 1.45, Ease::Out); }
            }
            for (l, late) in [(LAMP_V, 0.12), (LAMP_A, 0.0)] {
                s.lamp(l, t + late, 0.12, 0.26 * (1.0 - 0.5 * (m - 1.0).max(0.0)));
                s.lamp(l, t + late + 0.24, fill * 0.8, (0.45 + 0.55 * m).min(1.0) * wide.powf(0.8));
                if gap > 1.9 { s.lamp(l, t + late + 0.30 + fill, gap - fill - 0.6, 0.10); }
            }
            for (k, b) in self.rings.iter().enumerate() {
                let a = t + 0.20 + 0.05 * k as f32;
                s.go(*b, Dof::Wide, a, 0.12, 0.17 * m, Ease::Soft);
                s.go(*b, Dof::Wide, a + 0.12, 0.30, 0.0, Ease::Soft);
            }
            for (b, d) in self.cage.iter().zip([1.0f32, -1.0]) { s.go(*b, Dof::RY, t + 0.12, 0.14, -d * 1.2 * m, Ease::Soft); s.go(*b, Dof::RY, t + 0.34, fill, d * 2.2 * wide, Ease::Soft); }
            s.go(self.crown, Dof::Z, t + 0.12, 0.13, 0.02, Ease::Soft);
            s.go(self.crown, Dof::Z, t + 0.36, fill, -0.07 * wide, Ease::Soft);
            // (the pendulum gets to its other side in the time there is; where there is none to get to, it comes to rest)
            if gap > 2.2 { s.go(self.pendulum, Dof::RZ, t, 0.9, side * 9.0, Ease::Soft); s.go(self.pendulum, Dof::RZ, t + 0.9, 0.8, -side * 3.0, Ease::Soft); s.go(self.pendulum, Dof::RZ, t + 1.7, 0.5, 0.0, Ease::Soft); }
            else { s.go(self.pendulum, Dof::RZ, t, gap.min(1.6), side * 17.0, Ease::Soft); side = -side; }
            throat::swells(s, self.nerve, VEIN, (t - 0.42).max(0.0), 0.40, 0.30 * m, false);
            s.sound(t, "arm.mill.heart", Spot::On(self.chamber[0], Vec3::ZERO), 0.42 * m, 1.0);
            s.cue(t + 0.14, What::Jolt(0.025 * m * m));
        }
    }
    /// Something runs through a vein: out of them into the heart, or out of the heart into them.
    fn pulse(&self, s: &mut Score, which: usize, t: f32, secs: f32, thick: f32, out: bool) {
        throat::swells(s, self.veins[which], VEIN, t, secs, thick, !out);
    }
    /// So high it stands in their glass. The lamp behind it is covered by what comes up.
    fn stands(&self, s: &mut Score, t: f32, secs: f32, to: f32) {
        let to = to.clamp(0.03, 0.99);
        s.go(self.theirs, Dof::Long, t, secs, to - 1.0, Ease::Soft);
        s.go(self.top, Dof::Y, t, secs, FULL * to, Ease::Soft);
        s.lamp(LAMP_T, t, secs, 1.0 - 0.78 * to);
    }
}

/// Where a needle may go in: the place, from which side it comes (in the directions of that joint), which of the two arms it is for, which bone it is felt for along, and
/// the foot it is in.
#[derive(Clone, Copy, Debug)]
struct Vein {
    at: Spot,
    way: Vec3,
    arm: usize,
    along: (J, J),
    foot: Option<J>,
}
impl Vein {
    /// The way a needle points that goes in there.
    fn into(&self) -> Way {
        match self.at { Spot::Limb(j, _) => Way::Body(j, -self.way.normalize()), _ => Way::To(self.at) }
    }
}
/// At the heel, behind the shoulder, in the bend of the arm: whatever there is of them, on their left (0) or right (1).
fn heel(j: &Job, side: usize) -> Option<Vein> {
    let x = [-1.0f32, 1.0][side];
    let (leg, knee, ankle) = [(Part::LegL, J::KneeL, J::AnkleL), (Part::LegR, J::KneeR, J::AnkleR)][side];
    (j.has & leg.bit() != 0).then_some(Vein { at: Spot::limb(ankle, [x * 0.030, 0.012, 0.030]), way: Vec3::new(x * 1.0, 0.30, 0.35), arm: side, along: (knee, ankle), foot: Some(ankle) })
}
fn back(side: usize) -> Vein {
    let x = [-1.0f32, 1.0][side];
    Vein { at: Spot::limb(J::Chest, [x * 0.115, 0.085, 0.080]), way: Vec3::new(x * 1.0, 0.45, 0.55), arm: side, along: (J::Chest, J::Neck), foot: None }
}
fn elbow(j: &Job, side: usize) -> Option<Vein> {
    let x = [-1.0f32, 1.0][side];
    let (arm, shoulder, elbow) = [(Part::ArmL, J::ShoulderL, J::ElbowL), (Part::ArmR, J::ShoulderR, J::ElbowR)][side];
    (j.has & arm.bit() != 0).then_some(Vein { at: Spot::limb(elbow, [x * 0.034, 0.02, 0.0]), way: Vec3::new(x * 1.0, 0.1, -0.25), arm: side, along: (shoulder, elbow), foot: None })
}

/// A job while it is being written: whose hands, what they have done so far, and when the heart beats.
struct Play<'a> {
    rig: &'a Rig,
    j: &'a Job,
    s: Score,
    h: Heart,
    d: dock::Dock,
    m: Hands,
    /// the two with needles
    n: [Hand; 2],
    hold: Hand,
    rod: Hand,
    /// beats that are not the house's: when, how strong
    own: Vec<(f32, f32)>,
    /// from when to when the house's own beat is not heard
    hush: Vec<(f32, f32)>,
    level: f32,
}

impl Play<'_> {
    fn has(&self, p: Part) -> bool {
        self.j.has & p.bit() != 0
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
    /// How much is left in them, as one sees it: what burns behind the eyes, how far the lids are open, how much they still pull.
    fn sinks(&mut self, t: f32, secs: f32, power: f32, lid: f32, fight: f32) {
        if self.j.awake && self.has(Part::Head) {
            self.s.power(0, t, secs, Some(power));
            for e in 0..2 { self.s.lid(0, e, t + e as f32 * 0.06, secs, Some(lid)); }
        }
        self.s.fight(0, t, secs, if self.j.awake { fight } else { 0.0 });
    }
    /// The tongs take a foot out of its loop and hold it out, as a smith does with a horse. Says when it is held.
    fn takes_foot(&mut self, t: f32, foot: J) -> f32 {
        let (rig, m) = (self.rig, self.m);
        let left = foot == J::AnkleL;
        let x = if left { -1.0f32 } else { 1.0 };
        let s = &mut self.s;
        self.hold.t = self.hold.t.max(t - 0.9);
        let at = Spot::limb(foot, [0.0, 0.075, 0.0]);
        s.point(&self.hold, Way::To(at), 0.4);
        s.comes_near(&mut self.hold, &m, at, Vec3::new(-0.25, 0.1, -1.0), 0.26);
        // (whoever kicks has to be asked twice)
        if self.j.fight > 0.6 && s.dice.chance(0.45) {
            s.grips(&mut self.hold, &m, at);
            s.fight(0, self.hold.t, 0.12, 1.0);
            s.open(&self.hold, 0.8, 0.10, Ease::Hit);
            s.sound(self.hold.t + 0.05, "arm.mill.slip", at, 0.7, 0.9);
            let o = [s.dice.range(-0.20, 0.10), 0.10, -0.30];
            s.to(&mut self.hold, at.off(o), 0.22, Ease::Out);
            s.wait(&mut self.hold, 0.25 + 0.4 * m.cruel);
            s.fight(0, self.hold.t, 0.4, self.j.fight * 0.8);
        }
        s.grips(&mut self.hold, &m, at);
        self.d.lets_go(s, foot, self.hold.t - 0.1);
        s.seize(rig, &mut self.hold, 0, foot);
        let k = self.j.tall / 1.65;
        s.to(&mut self.hold, Spot::at([x * 0.20, 1.42 - 0.54 * k, -1.00]), m.secsish(0.7), Ease::Oil);
        self.hold.t
    }
    /// And puts it back.
    fn gives_foot(&mut self, t: f32, foot: J) -> f32 {
        let i = (foot == J::AnkleR) as usize;
        self.hold.t = self.hold.t.max(t);
        let s = &mut self.s;
        let q = Spot::on(self.d.loops[i], [0.0, 0.0, -0.02]);
        s.to(&mut self.hold, q, self.m.secsish(0.6), Ease::Soft);
        let t = self.hold.t;
        s.pin(0, foot, t, 0.12, Spot::On(self.d.loops[i], Vec3::ZERO), 0.7, Ease::Soft);
        s.sound(t + 0.1, "arm.mill.latch", q, 0.4, 1.1);
        s.open(&self.hold, 0.9, 0.2, Ease::Out);
        s.wait(&mut self.hold, 0.16);
        s.to(&mut self.hold, q.off([-0.12, 0.05, -0.34]), self.m.secsish(0.4), Ease::Soft);
        self.hold.t
    }
    /// A needle finds its place and goes in, one way or another. Says when it is in.
    fn pricks(&mut self, v: &Vein, t: f32) -> f32 {
        let m = self.m;
        let awake = self.j.awake && self.has(Part::Head);
        let (kind, hard) = (self.kind(), self.hard());
        let s = &mut self.s;
        let h = &mut self.n[v.arm];
        h.t = h.t.max(t - 0.8);
        let dir = v.way.normalize();
        let near = |far: f32| v.at.off((dir * far).into());
        if kind {
            // (it is cold: it is held to the fire between two staves for a moment)
            let c = [Spot::at([-0.98, 2.05, 0.42]), Spot::at([1.02, 2.10, 0.40])][v.arm];
            s.point(h, Way::dir([-[-1.0f32, 1.0][v.arm] * 0.7, 0.1, 0.8]), 0.4);
            s.to(h, c, m.secsish(0.9), Ease::Soft);
            s.fx(h.t + 0.1, 0.8, Fx::Steam, c, [0.0, 1.0, -0.2], 0.25);
            s.wait(h, 0.8);
        }
        // (what is done behind them they only feel)
        let x = v.way.x.signum();
        s.sees(0, h.t, if v.along.0 == J::Chest { None } else { Some(aside(if v.foot.is_some() { [x * 0.5, 0.8, -1.4] } else { [x * 1.2, 2.0, -1.2] })) });
        if hard && awake { s.waits_to_be_seen(h, &m, true); }
        s.point(h, v.into(), 0.6);
        s.comes_near(h, &m, v.at, v.way, 0.34);
        if !hard { s.feels_first(h, &m, v.along.0, v.along.1, v.way); }
        // it does not find it, or does not look for it
        let misses = if hard { s.dice.int(1, 2) } else { s.dice.chance(0.15 + 0.35 * m.worn) as i32 };
        for i in 0..misses {
            let o = [s.dice.range(-0.03, 0.03), 0.05 + 0.05 * i as f32, 0.0];
            s.to(h, near(0.07).off(o), m.secsish(0.24), Ease::Soft);
            s.to(h, near(0.004).off(o), 0.11, Ease::Hit);
            s.sound(h.t, "arm.mill.needle", v.at, 0.4, 1.25);
            s.cue(h.t, What::Hurt(0.18));
            s.fight(0, h.t, 0.1, (self.j.fight + 0.25).min(1.0));
            s.fight(0, h.t + 0.5, 0.5, self.j.fight * 0.8);
            s.wait(h, 0.22 + 0.5 * m.cruel);
            s.to(h, near(0.10).off(o), m.secsish(0.26), Ease::Out);
            s.fx(h.t - 0.2, 0.25, Fx::Oil, v.at.off(o), (-dir * 0.2 + Vec3::NEG_Y).into(), 0.6);
        }
        s.to(h, near(0.09), m.secsish(0.3), if hard { Ease::Stalk } else { Ease::Soft });
        if hard { s.wait(h, 0.5 + 0.8 * m.cruel); }
        s.to(h, v.at, if hard { 0.7 } else { 0.13 }, if hard { Ease::Notch(3) } else { Ease::Hit });
        let t = h.t;
        s.sound(t - 0.02, "arm.mill.needle", v.at, 0.8, 1.0);
        s.cue(t, What::Hurt(if kind { 0.3 } else { 0.55 }));
        s.fx(t, 0.30, Fx::Gush, v.at, (dir * 0.6 + Vec3::NEG_Y * 0.4).into(), 0.45);
        s.shake(h, 0.5, 0.012, 15.0);
        s.fight(0, t, 0.10, (self.j.fight + 0.4).min(1.0));
        s.fight(0, t + 0.5, 0.8, self.j.fight * 0.85);
        t
    }
    /// It comes out again, and something is laid on the hole: a pair of shut tongs, as long as whoever holds them thinks fit. Or nothing is.
    fn draws(&mut self, v: &Vein, t: f32, shuts: bool) -> f32 {
        let m = self.m;
        let (kind, hard) = (self.kind(), self.hard());
        let s = &mut self.s;
        let h = &mut self.n[v.arm];
        h.t = h.t.max(t);
        let dir = v.way.normalize();
        s.to(h, v.at.off((dir * 0.16).into()), if hard { 0.12 } else { m.secsish(0.45) }, if hard { Ease::Hit } else { Ease::Oil });
        let t = h.t;
        s.sound(t - 0.05, "arm.mill.needle", v.at, 0.6, 0.75);
        s.fx(t - 0.05, 0.35, Fx::Gush, v.at, (dir * 0.3 + Vec3::NEG_Y).into(), 0.6);
        s.cue(t, What::Hurt(0.2));
        s.home(h, 1.0);
        if !shuts { s.fx(t + 0.3, 7.0, Fx::Oil, v.at, [0.0, -1.0, 0.0], 0.45); return t + 0.2; }
        let on = v.at.off((dir * 0.012).into());
        self.hold.t = self.hold.t.max(t - 0.6);
        s.open(&self.hold, 0.0, 0.2, Ease::Soft);
        s.point(&self.hold, Way::To(v.at), 0.3);
        s.to(&mut self.hold, v.at.off([v.way.x.signum() * 0.04, 0.03, -0.26]), 0.5, Ease::Snap);
        s.to(&mut self.hold, on, 0.22, Ease::Soft);
        let hold = if kind { s.dice.range(1.8, 2.8) } else { s.dice.range(0.7, 1.2) };
        s.wait(&mut self.hold, hold);
        s.fx(self.hold.t, 2.5, Fx::Oil, v.at, [0.0, -1.0, 0.0], 0.10);
        if kind { s.wipes_up(&mut self.hold, &m, v.at, Vec3::new(v.way.x, 0.0, -0.5)); }
        self.hold.t
    }
    /// They hang on the hose, and it is theirs that beats in it: a stroke every so often, further and further apart; with each the glass goes up a little. The heart listens. After a while
    /// it has it, and beats as they do. Says when theirs beats last.
    #[allow(clippy::too_many_arguments)]
    fn runs(&mut self, which: usize, t: f32, secs: f32, to: f32, every: [f32; 2], deeds: &[(f32, Deed)]) -> f32 {
        let from = self.level;
        let mut v = vec![];
        let mut q = t + 0.35;
        while q < t + secs {
            v.push(q);
            let u = (q - t) / secs;
            q += every[0] + (every[1] - every[0]) * u * u + self.s.dice.range(-0.05, 0.05);
        }
        let last = *v.last().unwrap_or(&t);
        // the heart stumbles over it for a few beats: the two are heard side by side until they fall together
        let joins = v[(v.len() as f32 * self.s.dice.range(0.18, 0.36)) as usize + 1];
        for q in &v {
            let u = ((q - t) / (last - t).max(0.1)).clamp(0.0, 1.0);
            self.h.pulse(&mut self.s, which, *q, 0.75, 0.62 - 0.30 * u, true);
            self.s.sound(*q, "arm.mill.vein", Spot::On(self.h.veins[which], Vec3::ZERO), 0.35 - 0.15 * u, 1.05 - 0.2 * u);
            let k = 1.0 - (1.0 - u).powf(1.35);
            self.level = from + (to - from) * k;
            self.h.stands(&mut self.s, q + 0.55, 0.5, self.level);
            if *q >= joins { self.own.push((*q + 0.10, 0.95 - 0.45 * u)); }
        }
        self.hush.push((joins - 0.45, last + 0.5));
        self.say(joins + 0.6, Voice::Head, "theirs");
        for (k, d) in deeds { self.s.deed(t + (last - t) * k + 0.2, *d); }
        last
    }
    /// Theirs has stopped, and the heart waits for it. Nothing moves in the whole house. Then it remembers itself. Says when.
    fn silence(&mut self, last: f32, long: f32) -> f32 {
        let t = last + long;
        self.hush.push((last, t + 0.6));
        self.own.push((t, 1.65));
        self.s.cue(last + long * 0.5, What::Dread(0.7));
        self.say(last + long * 0.45, Voice::Head, "stops");
        self.say(last + long * 0.80, Voice::Watcher, "quiet");
        self.s.sound(t, "arm.mill.heart", Spot::On(self.h.chamber[0], Vec3::ZERO), 1.0, 0.72);
        self.s.cue(t + 0.13, What::Jolt(0.30));
        self.s.fx(t + 0.3, 0.9, Fx::Steam, Spot::at([-0.2, 1.3, 0.7]), [-0.3, 0.2, -1.0], 0.8);
        t
    }
    /// What is in the glass goes to the others, in one draught.
    fn empties(&mut self, t: f32) -> f32 {
        let long = self.s.dice.range(0.8, 1.4);
        self.h.stands(&mut self.s, t, long, 0.03);
        self.level = 0.03;
        self.s.sound(t + 0.1, "arm.mill.swallow", Spot::at(THEIRS), 0.7, 0.9);
        self.s.hum_to(t, long, "arm.on.mill.vein", Spot::at(THEIRS), [0.5, 0.2], [0.8, 1.5]);
        t + long
    }
    /// The house's own beat wherever nothing else is heard, and off they go.
    fn ends(mut self, t: f32) -> Score {
        for h in [0usize, 1] { if self.n[h].t > 0.0 { self.s.home(&mut self.n[h], 0.8); } }
        for h in [&mut self.hold, &mut self.rod] { if h.t > 0.0 { self.s.home(h, 0.8); } }
        let end = { let mut d = self.d; let _ = &mut d; d.goes(&mut self.s, t) };
        self.s.sound(end - 0.45, "arm.mill.clip", Spot::On(self.d.frame, Vec3::ZERO), 0.7, 1.0);
        let end = self.s.long.max(end);
        let mut v = self.own.clone();
        let mut i = 0;
        while i as f32 * BEAT < end - 0.2 {
            let t = i as f32 * BEAT;
            if self.hush.iter().all(|h| t < h.0 || t > h.1) && self.own.iter().all(|o| (o.0 - t).abs() > 0.62) { v.push((t, 1.0)); }
            i += 1;
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.h.beats(&mut self.s, &v, end);
        // (the last word has been said: whatever swings on after it does not make it longer)
        self.s.long = end;
        self.s.done()
    }
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let h = Heart::of(rig);
    h.mine(&mut s);
    let d = dock::Dock::of(rig);
    let worn = s.dice.range(0.1, 0.6);
    let m = Hands::new(j.cruel, worn, 1.15 - 0.35 * j.cruel);
    let hands = [s.hand(rig.arm("one")), s.hand(rig.arm("two"))];
    let (hold, rod) = (s.hand(rig.arm("hold")), s.hand(rig.arm("rod")));
    let t = d.comes(&mut s, rig, j);
    let t = d.lowers(&mut s, t + 0.2, 2.2, dock::DROP);
    let mut p = Play { rig, j, s, h, d, m, n: hands, hold, rod, own: vec![], hush: vec![], level: 0.03 };
    p.s.sees(0, 0.0, Some(Spot::On(p.h.chamber[0], Vec3::new(0.0, -1.0, 0.0))));
    p.s.sees(0, t - 2.4, None);
    p.say(1.2, Voice::Victim, "sees");
    match j.option {
        0 => oil(p, t),
        1 => low(p, t),
        2 => dry(p, t),
        3 => give(p, t),
        _ => fill(p, t),
    }
}

/// Whoever hangs there can turn their head so far and no further: the place they look at if they want to see that one.
pub(super) fn aside(p: P3) -> Spot {
    let from = Vec3::new(0.0, 2.06, -0.85);
    let d = Vec3::from(p) - from;
    let (yaw, pitch) = ((-d.x).atan2(-d.z).clamp(-0.80, 0.80), d.y.atan2(d.x.hypot(d.z)).clamp(-0.55, 0.45));
    Spot::At(from + Vec3::new(-yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos()) * 1.4)
}
fn glass() -> Spot {
    aside([THEIRS[0], THEIRS[1] + 0.42, THEIRS[2]])
}
/// Out at the heel, nine tenths of it. For half a minute the great heart keeps time with theirs; then there is only the one.
fn oil(mut p: Play, t: f32) -> Score {
    let side = p.s.dice.below(2);
    let v = match p.s.dice.weighted(&[2.2, 0.8, 0.8]) { 0 => heel(p.j, side).or(heel(p.j, 1 - side)), 1 => elbow(p.j, side).or(elbow(p.j, 1 - side)), _ => None }.unwrap_or(back(side));
    let look = glass();
    let mut t = t;
    if let Some(f) = v.foot { t = p.takes_foot(t, f); }
    p.say(t - 0.8, Voice::Head, "prick");
    let t = p.pricks(&v, t);
    p.say(t + 0.8, Voice::Victim, "needle");
    let secs = p.s.dice.range(20.0, 25.0);
    let every = [p.s.dice.range(1.22, 1.42), p.s.dice.range(1.9, 2.5)];
    let last = p.runs(v.arm, t, secs, 0.92, every, &[(0.30, Deed::Bleed(0.30)), (0.62, Deed::Bleed(0.60)), (0.97, Deed::Bleed(0.90))]);
    // they cannot help looking at the glass; and then at whoever keeps the time; and then nowhere
    p.s.sees(0, t + 1.6, Some(look));
    let f = p.j.fight;
    p.sinks(t + 2.0, 6.0, 0.92, 0.95, f * 0.7);
    p.sinks(t + 9.0, 6.0, 0.72, 0.78, f * 0.35 + 0.05);
    p.s.sees(0, t + secs * 0.62, Some(aside([NECK[0], NECK[1] + 0.25, NECK[2]])));
    p.sinks(t + secs * 0.68, last - t - secs * 0.68, 0.40, 0.42, 0.10);
    if let Some(f) = v.foot { p.gives_foot(t + p.s.dice.clone().range(0.8, 2.2), f); }
    // ---- and in the middle of it
    let mid = t + secs * p.s.dice.range(0.34, 0.46);
    let cruel = p.m.cruel;
    match p.s.dice.weighted(&[2.2 * (cruel - 0.35).max(0.0), 0.35 + p.m.worn, 0.6, 1.8 * (0.6 - cruel).max(0.0)]) {
        0 => p.kinks(&v, mid),
        1 => p.kicks_loose(&v, mid),
        2 => p.taps(1 - v.arm, mid),
        _ => p.stays(mid, last),
    }
    p.say(t + secs * 0.55, Voice::Victim, "glass");
    // ---- one more, and one more; and then none
    let long = p.s.dice.range(2.4, 3.6);
    let again = p.silence(last, long);
    p.sinks(last + 0.4, 1.2, 0.30, 0.12, 0.02);
    p.sinks(again + 0.2, 0.2, 0.45, 0.70, 0.25);
    p.sinks(again + 0.9, 2.5, 0.34, 0.45, 0.07);
    p.s.sees(0, again + 0.3, None);
    let shuts = !(p.hard() && p.s.dice.chance(0.7));
    let t = p.draws(&v, again + p.s.dice.clone().range(0.5, 1.4), shuts);
    let e = p.empties(t.min(again + 3.0) + 0.2);
    p.say(again + 2.2, Voice::Head, "again");
    let t = t.max(e - 0.6);
    p.ends(t + 0.3)
}
/// The rod at the neck: what they run on, not what runs in them. With every beat a bite. At the end only the eyes can still go where they like.
fn low(mut p: Play, t: f32) -> Score {
    let (m, rig, awake) = (p.m, p.rig, p.j.awake && p.has(Part::Head));
    let (kind, hard) = (p.kind(), p.hard());
    let at = Spot::limb(J::Neck, [-0.062, 0.050, -0.010]);
    let way = Vec3::new(-1.0, 0.55, -0.35);
    let end = Spot::on(rig.arms[p.rod.arm].tool, [0.0, -0.34, 0.0]);
    // ---- it comes from above, and says that it is there
    p.rod.t = t - 1.3;
    p.s.point(&p.rod, Way::To(Spot::limb(J::Head, [0.0; 3])), 0.6);
    p.s.comes_near(&mut p.rod, &m, at, way, 0.46);
    for i in 0..p.s.dice.int(1, 3) {
        let q = p.rod.t + i as f32 * 0.24;
        p.s.fx(q, 0.12, Fx::Crackle, end, [0.3, -1.0, 0.0], 1.4);
        p.s.sound(q, "arm.mill.arc", end, 0.5, 1.0 + 0.1 * i as f32);
    }
    p.s.sees(0, p.rod.t - 0.4, Some(aside([-1.0, 2.6, -1.2])));
    p.s.wait(&mut p.rod, 0.5);
    p.say(p.rod.t - 0.3, Voice::Head, "low");
    if hard && awake { p.s.waits_to_be_seen(&mut p.rod, &m, true); }
    // a pair of tongs under the chin, so that it can get at them; or on their arm, so that they do not jump
    p.hold.t = p.rod.t - 1.4;
    let chin = Spot::limb(J::Neck, [0.0, 0.035, -0.150]);
    p.s.open(&p.hold, 0.3, 0.3, Ease::Soft);
    let rest = if kind { Spot::limb(J::Chest, [0.10, 0.02, -0.11]) } else { chin };
    p.s.point(&p.hold, Way::To(rest), 0.4);
    p.s.comes_near(&mut p.hold, &m, rest, Vec3::new(0.15, -0.5, -1.0), 0.24);
    p.s.to(&mut p.hold, rest, 0.4, Ease::Soft);
    p.s.point(&p.rod, Way::Body(J::Neck, -way.normalize()), 0.4);
    p.s.to(&mut p.rod, at.off((way.normalize() * 0.08).into()), m.secsish(0.5), Ease::Stalk);
    // ---- so many beats, and one lies on every one of them
    let first = ((p.rod.t.max(p.hold.t) + 0.35) / BEAT).ceil() * BEAT;
    let n = p.s.dice.int(7, 9);
    p.rod.t = first - 0.16;
    p.s.to(&mut p.rod, at, 0.14, Ease::Hit);
    p.say(first + 1.0, Voice::Victim, "bite");
    let f = p.j.fight.max(0.3);
    for i in 0..n {
        let (q, u) = (first + i as f32 * BEAT, (i + 1) as f32 / n as f32);
        p.own.push((q + 0.06, 1.0 + 0.25 * (1.0 - u)));
        p.s.fx(q, 0.20, Fx::Crackle, at, (way * -1.0).into(), 1.6 - u);
        p.s.fx(q + 0.05, 0.16, Fx::Arc, at, way.into(), 0.5);
        p.s.sound(q, "arm.mill.arc", at, 0.8 - 0.4 * u, 0.9 - 0.25 * u);
        p.s.cue(q, What::Hurt(0.22 * (1.0 - u) + 0.05));
        // (all of them jumps, a little less each time; and what burns behind the eyes jumps, and is a little lower)
        p.s.fight(0, q, 0.06, if awake { (1.0 - 0.85 * u).max(0.1) } else { 0.0 });
        p.s.fight(0, q + 0.14, 0.4, if awake { f * (1.0 - u) + 0.07 } else { 0.0 });
        if awake { p.s.power(0, q, 0.05, Some(1.9 - 0.7 * u)); p.s.power(0, q + 0.12, 0.35, Some(1.0 - 0.72 * u)); }
    }
    let t = first + (n - 1) as f32 * BEAT + 0.35;
    p.s.shake(&p.rod, 0.01, 0.0, 1.0);
    p.s.deed(t, Deed::Drain(0.90));
    p.rod.t = t;
    if !kind { p.s.home(&mut p.hold, 0.01); p.hold.t = p.hold.t.max(first + 1.0); } else { p.hold.t = t; }
    p.s.to(&mut p.rod, at.off((way.normalize() * 0.22).into()), 0.3, Ease::Out);
    let mut t = t + 0.4;
    // ---- it goes out altogether: that was not wanted
    if awake && p.s.dice.chance(0.25 + 0.4 * m.worn) {
        p.sinks(t, 0.5, 0.0, 0.05, 0.0);
        p.say(t + 1.2, Voice::Head, "gone");
        let w = p.s.dice.range(1.3, 2.4);
        p.s.wait(&mut p.rod, w);
        p.s.to(&mut p.rod, at, 0.12, Ease::Hit);
        t = p.rod.t;
        p.s.fx(t, 0.14, Fx::Crackle, at, [0.0, 1.0, 0.0], 1.4);
        p.s.sound(t, "arm.mill.arc", at, 0.7, 1.4);
        p.s.power(0, t, 0.05, Some(2.0));
        p.s.fight(0, t, 0.05, 1.0);
        p.sinks(t + 0.16, 0.5, 0.30, 1.0, 0.30);
        t += 0.6;
        p.s.to(&mut p.rod, at.off((way.normalize() * 0.30).into()), 0.3, Ease::Out);
    } else {
        p.sinks(t, 0.8, 0.30, 0.95, 0.30);
    }
    // (nothing below the neck hears them any more; the eyes go where they like)
    for l in Part::LIMBS { p.s.numbs(0, l, t, true); }
    p.s.sees(0, t, if p.j.at != Vec3::ZERO { Some(aside(p.j.at.into())) } else { None });
    p.s.home(&mut p.rod, 1.2);
    // ---- is there anything left in the arms? One is taken out of its cuff, and lifted, and let go
    if let Some((w, i)) = [(J::WristR, 1usize), (J::WristL, 0)].into_iter().find(|(w, _)| p.has(Part::of(*w))) {
        let x = [-1.0f32, 1.0][i];
        p.hold.t = p.hold.t.max(t - 0.4);
        let q = Spot::limb(w, [0.0, 0.05, 0.0]);
        let hangs = Spot::limb(J::Chest, [x * 0.24, -0.31, -0.07]);
        p.s.point(&p.hold, Way::To(q), 0.4);
        p.s.comes_near(&mut p.hold, &m, q, Vec3::new(0.2, 0.0, -1.0), 0.24);
        p.s.grips(&mut p.hold, &m, q);
        p.d.lets_go(&mut p.s, w, p.hold.t - 0.1);
        p.s.seize(rig, &mut p.hold, 0, w);
        p.say(p.hold.t, Voice::Head, "lift");
        for k in 0..if hard { 2 } else { 1 } {
            let up = Spot::at([x * 0.38, 1.98 + 0.03 * k as f32, -1.02]);
            p.s.to(&mut p.hold, up, m.secsish(0.8), Ease::Soft);
            p.s.sees(0, p.hold.t - 0.5, Some(aside([x * 0.42, 2.1, -1.4])));
            let w0 = 0.7 + 0.8 * m.cruel;
            p.s.wait(&mut p.hold, w0);
            let t = p.hold.t;
            p.s.open(&p.hold, 1.0, 0.10, Ease::Snap);
            p.s.pin(0, w, t + 0.02, 0.10, up, 0.0, Ease::Line);
            p.s.sound(t + 0.45, "arm.mill.drop", Spot::limb(J::HipR, [0.0; 3]), 0.35, 1.3);
            p.s.wait(&mut p.hold, 1.2 + 0.6 * m.cruel);
            if k == 0 && hard {
                // (it might have been chance)
                p.s.to(&mut p.hold, hangs.off([0.0, 0.02, -0.14]), 0.5, Ease::Snap);
                p.s.to(&mut p.hold, hangs, 0.2, Ease::Soft);
                p.s.open(&p.hold, 0.06, 0.12, Ease::Hit);
                p.s.wait(&mut p.hold, 0.14);
                p.s.pin(0, w, p.hold.t, 0.12, Spot::on(rig.arms[p.hold.arm].tool, [0.0, -rig.arms[p.hold.arm].l3, 0.0]), 1.0, Ease::Soft);
                p.hold.t += 0.14;
            }
        }
        // back into its cuff with it: by hand, if there is a kind one
        let t0 = p.hold.t;
        let cuff = Spot::On(p.d.cuffs[i], Vec3::ZERO);
        p.s.to(&mut p.hold, hangs, 0.4, Ease::Soft);
        p.s.open(&p.hold, 0.06, 0.15, Ease::Soft);
        p.s.wait(&mut p.hold, 0.16);
        p.s.pin(0, w, p.hold.t, 0.14, Spot::on(rig.arms[p.hold.arm].tool, [0.0, -rig.arms[p.hold.arm].l3, 0.0]), 1.0, Ease::Soft);
        p.hold.t += 0.16;
        if kind { p.s.wait(&mut p.hold, 0.9); }
        p.s.to(&mut p.hold, cuff.off([0.0, -0.02, -0.01]), m.secsish(0.7), Ease::Oil);
        p.s.pin(0, w, p.hold.t, 0.12, cuff, 1.0, Ease::Soft);
        p.s.sound(p.hold.t + 0.1, "arm.mill.latch", cuff, 0.4, 1.1);
        p.s.open(&p.hold, 0.9, 0.2, Ease::Out);
        p.s.wait(&mut p.hold, 0.2);
        t = p.hold.t;
        p.say(t0 + 0.4, Voice::Victim, "limp");
    }
    p.ends(t + 0.3)
}
/// Both veins, and the cold one; and when nothing comes any more, the hook is turned, with their feet held fast.
fn dry(mut p: Play, t: f32) -> Score {
    let rig = p.rig;
    let k = p.j.tall / 1.65;
    // ---- two stirrups come up out of the tray and have their feet
    let up = 1.42 - 0.62 * k.min(1.05) - 0.17;
    let stir = [rig.bone("stirrup.l"), rig.bone("stirrup.r")];
    let feet = [J::AnkleL, J::AnkleR];
    let first = p.s.dice.below(2);
    for (n, i) in [first, 1 - first].into_iter().enumerate() {
        let t0 = t - 0.9 + 0.35 * n as f32;
        p.s.go(stir[i], Dof::Y, t0, 0.9, up, *p.s.dice.clone().pick(&[Ease::Oil, Ease::Snap]));
        let q = Spot::on(stir[i], [0.0, 0.03, 0.0]);
        p.d.lets_go(&mut p.s, feet[i], t0 + 0.95);
        p.s.pin(0, feet[i], t0 + 1.0, 0.3, q, 1.0, Ease::Snap);
        p.s.sound(t0 + 1.3, "arm.mill.clamp", q, 0.7, 1.0);
    }
    p.say(t + 0.3, Voice::Head, "both");
    // ---- one for the oil, one for what is not oil: pale, and it steams
    let side = p.s.dice.below(2);
    let oil = heel(p.j, side).unwrap_or(back(side));
    let cold = if p.s.dice.chance(0.5) { elbow(p.j, 1 - side).unwrap_or(back(1 - side)) } else { back(1 - side) };
    let a = p.pricks(&oil, t + 0.6);
    let b = p.pricks(&cold, t + 0.2 + p.s.dice.clone().range(0.0, 1.4));
    let t = a.max(b);
    p.say(t + 0.6, Voice::Victim, "needle");
    p.s.fx(b, 26.0, Fx::Coolant, cold.at, [0.0, -1.0, 0.0], 0.18);
    let secs = p.s.dice.range(23.0, 28.0);
    let every = [p.s.dice.range(1.00, 1.15), p.s.dice.range(1.7, 2.2)];
    let last = p.runs(oil.arm, a, secs + t - a, 0.97, every, &[(0.55, Deed::Bleed(0.50))]);
    let mut q = b + 0.5;
    while q < last - 0.5 { p.h.pulse(&mut p.s, cold.arm, q, 0.9, 0.30, true); q += p.s.dice.range(1.1, 1.9); }
    p.s.sees(0, t + 1.2, Some(glass()));
    p.sinks(t + 2.0, 7.0, 0.80, 0.90, p.j.fight * 0.6);
    // the joints have nothing to run in any more: they tick, and it comes out of them white
    let mut q = t + secs * 0.35;
    while q < last {
        let jt = *p.s.dice.pick(&[J::ShoulderL, J::ShoulderR, J::ElbowL, J::ElbowR, J::HipL, J::HipR, J::KneeL, J::KneeR, J::Neck]);
        if p.has(Part::of(jt)) { p.s.fx(q, 0.8, Fx::Steam, Spot::limb(jt, [0.0; 3]), [0.0, 1.0, -0.4], 0.45); p.s.sound(q, "arm.mill.tick", Spot::limb(jt, [0.0; 3]), 0.4, p.s.dice.clone().range(0.8, 1.5)); }
        q += p.s.dice.range(0.5, 2.0);
    }
    p.s.sees(0, t + secs * 0.5, None);
    p.sinks(t + secs * 0.45, secs * 0.4, 0.35, 0.50, 0.10);
    p.say(t + secs * 0.62, Voice::Victim, "cold");
    // ---- theirs stops, and so does everything; and then they are switched off by nothing at all
    let long = p.s.dice.range(1.8, 2.8);
    let again = p.silence(last, long);
    p.sinks(last - 0.4, 1.6, 0.0, 0.18, 0.0);
    p.s.deed(again - 0.2, Deed::Drain(1.0));
    let e = p.empties(again + 0.5);
    let mut t = e + 0.4;
    // ---- an arm, worked like the handle of a pump, because there was something left in it
    let wrists = [(J::WristR, 1usize), (J::WristL, 0)];
    if let Some((w, i)) = wrists.into_iter().find(|(w, _)| p.has(Part::of(*w))).filter(|_| p.s.dice.chance(0.62)) {
        let (m, x) = (p.m, [-1.0f32, 1.0][i]);
        p.hold.t = p.hold.t.max(t - 0.9);
        let q = Spot::limb(w, [0.0, 0.05, 0.0]);
        p.s.point(&p.hold, Way::To(q), 0.4);
        p.s.comes_near(&mut p.hold, &m, q, Vec3::new(0.3, 0.0, -1.0), 0.24);
        p.s.grips(&mut p.hold, &m, q);
        p.d.lets_go(&mut p.s, w, p.hold.t - 0.1);
        p.s.seize(rig, &mut p.hold, 0, w);
        let n = p.s.dice.int(4, 6);
        for k in 0..n {
            let u = 1.0 - k as f32 / n as f32;
            p.s.to(&mut p.hold, Spot::at([x * 0.46, 2.02, -1.10]), 0.34, Ease::Out);
            p.s.to(&mut p.hold, Spot::at([x * 0.42, 1.52, -1.12]), 0.26, Ease::Hit);
            let t = p.hold.t;
            p.s.sound(t, "arm.mill.strain", q, 0.6, 1.0 + 0.1 * k as f32);
            p.h.pulse(&mut p.s, oil.arm, t, 0.5, 0.25 + 0.4 * u, true);
            p.level += 0.11 * u;
            p.h.stands(&mut p.s, t + 0.25, 0.25, p.level);
            p.s.cue(t, What::Jolt(0.05));
        }
        let cuff = Spot::On(p.d.cuffs[i], Vec3::ZERO);
        p.s.to(&mut p.hold, cuff.off([0.0, -0.02, -0.01]), 0.6, Ease::Oil);
        p.s.pin(0, w, p.hold.t, 0.12, cuff, 1.0, Ease::Soft);
        p.s.sound(p.hold.t + 0.1, "arm.mill.latch", cuff, 0.4, 1.1);
        p.s.open(&p.hold, 0.9, 0.2, Ease::Out);
        p.s.wait(&mut p.hold, 0.2);
        t = p.hold.t;
        p.s.home(&mut p.hold, 0.9);
    }
    for v in [&oil, &cold] { let q = p.draws(v, t, false); t = t.max(q - 0.6); }
    // ---- and the hook is turned: a tooth, and a tooth, and their feet stay where they are
    p.say(t, Voice::Head, "wring");
    let d = p.s.dice.sign();
    let n = p.s.dice.int(4, 5);
    let mut q = ((t + 0.7) / BEAT).ceil() * BEAT;
    let high = p.d.seat(rig, p.j);
    let far = 150.0;
    for i in 0..n {
        let u = (i + 1) as f32 / n as f32;
        p.s.go(p.d.swing, Dof::RY, q, 0.40, d * far * u, Ease::Hit);
        p.s.seat(0, q, 0.42, high.off([0.0, 0.03 * u, 0.0]), Quat::from_rotation_y((-d * far * 0.30 * u).to_radians()), Ease::Hit);
        p.s.sound(q + 0.32, "arm.mill.ratchet", Spot::On(p.d.swing, Vec3::ZERO), 0.7, 1.0 - 0.06 * i as f32);
        p.s.sound(q + 0.30, "arm.mill.strain", Spot::limb(J::Seat, [0.0; 3]), 0.4 + 0.12 * i as f32, 1.1 - 0.08 * i as f32);
        for jt in [J::HipL, J::KneeR, J::Chest, J::AnkleL] { p.s.fx(q + 0.28, 0.6 + 0.3 * u, if i % 2 == 0 { Fx::Gush } else { Fx::Oil }, Spot::limb(jt, [0.0; 3]), [0.0, -1.0, 0.0], 0.35 + 0.35 * u); }
        p.s.cue(q + 0.32, What::Jolt(0.06 + 0.05 * i as f32));
        q += if i + 1 == n { 0.6 } else { BEAT };
    }
    // held there; one last drop is waited for
    p.s.deed(q + 0.2, Deed::Bleed(1.0));
    q += 0.8 + 1.4 * p.m.cruel;
    p.s.fx(q - 0.9, 0.8, Fx::Oil, Spot::limb(J::Seat, [0.0, -0.05, 0.0]), [0.0, -1.0, 0.0], 0.12);
    let high0 = high;
    for (i, (v, long)) in [(-0.26f32, 0.55f32), (0.12, 0.55), (-0.05, 0.5), (0.0, 0.45)].into_iter().enumerate() {
        p.s.go(p.d.swing, Dof::RY, q, long, d * far * v, Ease::Soft);
        p.s.seat(0, q, long, high0, Quat::from_rotation_y((-d * far * 0.30 * v).to_radians()), Ease::Soft);
        if i == 0 { p.s.fx(q + 0.15, 0.5, Fx::Oil, Spot::limb(J::Chest, [0.0, -0.2, 0.0]), [1.0, -0.2, 0.0], 0.9); p.s.sound(q, "arm.mill.unlatch", Spot::On(p.d.swing, Vec3::ZERO), 0.8, 0.8); }
        q += long;
    }
    // ---- the feet go back to the frame
    for i in 0..2 {
        let t0 = q + 0.15 * i as f32;
        p.s.pin(0, feet[i], t0, 0.12, Spot::on(stir[i], [0.0, 0.03, 0.0]), 0.0, Ease::Out);
        p.s.sound(t0, "arm.mill.unlatch", Spot::on(stir[i], [0.0; 3]), 0.5, 1.0);
        p.s.pin(0, feet[i], t0 + 0.2, 0.35, Spot::On(p.d.loops[i], Vec3::ZERO), 0.7, Ease::Soft);
        p.s.go(stir[i], Dof::Y, t0 + 0.4, 1.2, 0.0, Ease::Oil);
    }
    if p.level > 0.05 { p.empties(q - 0.8); }
    p.ends(q + 0.5)
}
/// From one to the other. Whoever sits in the chair gets it, warm; and there is only one heart between them.
fn give(mut p: Play, t: f32) -> Score {
    let rig = p.rig;
    let m = p.m;
    // ---- they sit there already, and have rolled up a sleeve; and there is not much left in them
    let chair = rig.socket("chair");
    let sit = Spot::At(chair.at + Vec3::Y * 0.075);
    let q = Quat::from_rotation_y(CHAIR_DEG.to_radians());
    let there = |x: f32, y: f32, z: f32| Spot::At(chair.at + q * Vec3::new(x, y - chair.at.y, z));
    p.s.seat(1, 0.0, 0.0, sit, q, Ease::Line);
    p.s.fight(1, 0.0, 0.1, 0.10);
    for (w, x) in [(J::WristL, -1.0f32), (J::WristR, 1.0)] { p.s.pin(1, w, 0.0, 0.0, there(x * 0.335, 0.83, -0.16), 1.0, Ease::Line); }
    for (a, x) in [(J::AnkleL, -1.0f32), (J::AnkleR, 1.0)] { p.s.pin(1, a, 0.0, 0.0, there(x * 0.11, 0.09, -0.42), 1.0, Ease::Line); }
    p.s.power(1, 0.0, 0.0, Some(0.38));
    for e in 0..2 { p.s.lid(1, e, 0.0, 0.0, Some(0.45)); }
    p.s.sees(1, 0.0, Some(Spot::limb(J::Face, [0.0; 3])));
    p.say(1.6, Voice::Head, "chair");
    // ---- whoever hangs there first; then a long look from the one to the other; then whoever sits
    let v = if p.s.dice.chance(0.55) { heel(p.j, 1) } else { elbow(p.j, 1) }.unwrap_or(back(1));
    if let Some(f) = v.foot { p.takes_foot(t, f); }
    let from = p.hold.t.max(t);
    let a = p.pricks(&v, from);
    let whom = aside([CHAIR[0], 1.15, CHAIR[2] - 0.2]);
    p.s.sees(0, a + 0.5, Some(whom));
    p.say(a + 1.0, Voice::Victim, "whom");
    if let Some(f) = v.foot { p.gives_foot(a + 0.8, f); }
    let into = Spot::Of(1, J::ElbowR, Vec3::new(0.0, -0.02, -0.040));
    let one = &mut p.n[0];
    one.t = a - 0.6;
    p.s.point(one, Way::To(into), 0.5);
    p.s.to(one, into.off([0.10, 0.10, -0.22]), m.secsish(1.2), Ease::Soft);
    p.s.wait(one, 0.4);
    p.s.to(one, into.off([0.02, 0.02, -0.05]), m.secsish(0.6), Ease::Stalk);
    p.s.to(one, into, 0.4, Ease::Soft);
    let b = one.t;
    p.s.sound(b, "arm.mill.needle", into, 0.4, 1.1);
    p.s.fight(1, b, 0.1, 0.4);
    p.s.fight(1, b + 0.4, 0.8, 0.12);
    // ---- two beats, one after the other: the one that gives slower and slower, the one that is given to slower at first, and then not
    let secs = p.s.dice.range(23.0, 27.0);
    let every = [p.s.dice.range(1.20, 1.35), p.s.dice.range(1.8, 2.2)];
    let (t0, t1) = (a.max(b) + 0.6, a.max(b) + 0.6 + secs);
    p.level = 0.03;
    let mut v0 = vec![];
    let mut x = t0;
    while x < t1 { v0.push(x); let u = (x - t0) / secs; x += every[0] + (every[1] - every[0]) * u + p.s.dice.range(-0.04, 0.04); }
    let last = v0[v0.len() - 1];
    for (i, x) in v0.iter().enumerate() {
        let u = (x - t0) / (last - t0);
        p.h.pulse(&mut p.s, v.arm, *x, 0.6, 0.62 - 0.30 * u, true);
        // (it goes through the heart, and through the glass, where one sees it: up with the one, down with the other)
        p.own.push((*x + 0.45, 0.95));
        let high = 0.18 + 0.34 * (u * PI).sin();
        p.h.stands(&mut p.s, x + 0.35, 0.28, high + 0.16);
        p.h.stands(&mut p.s, x + 0.68, 0.40, high);
        p.level = high;
        p.h.pulse(&mut p.s, 0, x + 0.70, 0.5, 0.30 + 0.34 * u, false);
        p.s.sound(*x, "arm.mill.vein", Spot::On(p.h.veins[v.arm], Vec3::ZERO), 0.30, 1.05 - 0.2 * u);
        let lit = 0.38 + 0.82 * u;
        p.s.power(1, x + 1.0, 0.35, Some(lit));
        for e in 0..2 { p.s.lid(1, e, x + 1.0, 0.35, Some((0.45 + 0.62 * u).min(1.0))); }
        let _ = i;
    }
    p.hush.push((v0[0] - 0.5, last + 0.6));
    let f = p.j.fight;
    p.sinks(t0 + 1.0, secs * 0.35, 0.85, 0.92, f * 0.7);
    p.sinks(t0 + secs * 0.40, secs * 0.30, 0.62, 0.70, f * 0.3 + 0.08);
    p.sinks(t0 + secs * 0.72, secs * 0.26, 0.38, 0.45, 0.09);
    // ---- whoever sits there sits up. They look at whoever it comes from; then at their own hand, that does what it is told again; and turn it over
    p.s.fight(1, t0 + secs * 0.35, 3.0, 0.22);
    p.s.seat(1, t0 + secs * 0.30, 2.0, sit.off([0.0, 0.03, 0.0]), q, Ease::Soft);
    let h = t0 + secs * p.s.dice.range(0.44, 0.52);
    let before = there(-0.16, 1.16, -0.34);
    p.s.pin(1, J::WristL, h, 1.4, before, 1.0, Ease::Soft);
    p.s.sees(1, h + 0.5, Some(Spot::Of(1, J::HandL, Vec3::ZERO)));
    p.say(h + 1.0, Voice::Second, "given");
    p.s.pin(1, J::WristL, h + 2.2, 0.7, before.off([0.03, 0.06, -0.02]), 1.0, Ease::Soft);
    p.s.pin(1, J::WristL, h + 3.4, 0.7, before.off([-0.02, 0.0, 0.0]), 1.0, Ease::Soft);
    p.s.pin(1, J::WristL, h + 5.4, 1.3, there(-0.335, 0.83, -0.16), 1.0, Ease::Soft);
    // (they look up again, or they had rather not)
    let looks = p.s.dice.chance(0.55);
    p.s.sees(1, h + 5.6, if looks { Some(Spot::limb(J::Face, [0.0; 3])) } else { Some(there(0.5, 1.0, -2.4)) });
    p.s.sees(0, t0 + secs * 0.30, Some(glass()));
    p.s.sees(0, t0 + secs * 0.46, if p.hard() || looks { Some(whom) } else { None });
    if p.kind() { p.stays(t0 + 1.5, last - 1.0); } else if p.hard() {
        // their face is held, so that they see where it goes
        let chin = Spot::limb(J::Neck, [0.05, 0.035, -0.145]);
        p.hold.t = p.hold.t.max(t0 + secs * 0.30);
        p.s.open(&p.hold, 0.25, 0.3, Ease::Soft);
        p.s.point(&p.hold, Way::To(chin), 0.4);
        p.s.comes_near(&mut p.hold, &m, chin, Vec3::new(0.3, -0.4, -1.0), 0.22);
        p.s.to(&mut p.hold, chin, 0.35, Ease::Soft);
        let w = (last - 2.0 - p.hold.t).max(0.5);
        p.s.wait(&mut p.hold, w);
        p.s.home(&mut p.hold, 0.9);
    }
    p.say(t0 + secs * 0.68, Voice::Victim, "warm");
    p.s.deed(t0 + (last - t0) * 0.72, Deed::Bleed(0.50));
    p.s.deed(t0 + (last - t0) * 0.90, Deed::Serve(0));
    // ---- out with both; and a word of thanks, if anybody has been brought up to it
    let t = last + 1.6;
    let one = &mut p.n[0];
    one.t = one.t.max(t - 0.4);
    p.s.to(one, into.off([0.05, 0.05, -0.16]), m.secsish(0.5), Ease::Oil);
    p.s.pin(1, J::WristR, t + 0.4, 0.7, there(0.20, 0.98, -0.28), 1.0, Ease::Soft);
    p.say(t + 0.6, Voice::Second, "thanks");
    p.s.pin(1, J::WristR, t + 2.6, 0.9, there(0.335, 0.83, -0.16), 1.0, Ease::Soft);
    let e = p.empties(t + 0.2);
    let t = p.draws(&v, t, true);
    p.ends(t.max(e) + 0.3)
}
/// The other way about: for our own, or for yours. It is somebody's, and it is warm.
fn fill(mut p: Play, t: f32) -> Score {
    let m = p.m;
    let awake = p.j.awake && p.has(Part::Head);
    // ---- the glass is filled for them while they are still on their way down
    p.h.stands(&mut p.s, t - 2.6, 1.9, 0.96);
    p.level = 0.96;
    p.s.hum_to(t - 2.6, 1.9, "arm.on.mill.vein", glass(), [0.3, 0.6], [1.4, 0.8]);
    let f = p.j.fight.min(0.4);
    p.sinks(0.0, 0.1, 0.42, 0.50, 0.08);
    p.s.sees(0, t + 0.4, Some(glass()));
    p.say(t - 0.4, Voice::Head, "fill");
    let side = p.s.dice.below(2);
    let v = match p.s.dice.below(3) { 0 => heel(p.j, side), 1 => elbow(p.j, side), _ => None }.unwrap_or(back(side));
    let a = p.pricks(&v, t);
    // ---- the house gives, and every beat is a push
    let first = ((a + 0.6) / BEAT).ceil() * BEAT;
    let n = p.s.dice.int(10, 13);
    let much = |i: i32| 1.0 + 0.45 * ((i as f32 / n as f32) * PI).sin();
    for i in 0..n {
        let (q, u) = (first + i as f32 * BEAT, (i + 1) as f32 / n as f32);
        p.own.push((q, much(i)));
        p.h.pulse(&mut p.s, v.arm, q + 0.16, 0.50, 0.75, false);
        p.level = 0.96 * (1.0 - u) + 0.04;
        p.h.stands(&mut p.s, q + 0.12, 0.34, p.level);
        let on = q + 0.62;
        p.s.sound(on, "arm.mill.vein", v.at, 0.45, 0.8 + 0.4 * u);
        if awake {
            p.s.power(0, on, 0.10, Some(0.55 + 1.0 * u));
            p.s.power(0, on + 0.14, 0.40, Some(0.42 + 0.78 * u));
            for e in 0..2 { p.s.lid(0, e, on, 0.4, Some((0.50 + 0.62 * u).min(1.08))); }
        }
        // (first a foot, then a knee, then all of them)
        p.s.fight(0, on, 0.10, if p.j.awake { 0.25 + 0.75 * u } else { 0.0 });
        p.s.fight(0, on + 0.2, 0.5, if p.j.awake { 0.05 + (0.30 + f) * u } else { 0.0 });
        p.s.cue(on, What::Jolt(0.02));
    }
    p.say(first + 4.0 * BEAT, Voice::Victim, "whose");
    if p.s.dice.chance(0.5) { p.taps(1 - v.arm, first + 2.0); }
    let t = first + (n - 1) as f32 * BEAT;
    p.s.deed(t, Deed::Bleed(-1.0));
    // ---- one too many
    let over = p.s.dice.chance(0.30 + 0.4 * m.worn);
    let mut q = t + BEAT;
    if over {
        p.own.push((q, 1.7));
        p.h.pulse(&mut p.s, v.arm, q + 0.12, 0.40, 1.0, false);
        let o = if v.foot.is_some() { Spot::limb(J::Neck, [0.05, 0.02, -0.05]) } else { v.at };
        p.s.fx(q + 0.5, 0.9, Fx::Gush, o, [0.5, 0.5, -0.8], 1.1);
        p.s.sound(q + 0.5, "arm.mill.hose", o, 0.8, 1.2);
        p.s.fight(0, q + 0.45, 0.08, if p.j.awake { 1.0 } else { 0.0 });
        if awake { p.s.power(0, q + 0.45, 0.06, Some(2.0)); p.s.power(0, q + 1.1, 0.8, Some(1.1)); for e in 0..2 { p.s.lid(0, e, q + 0.45, 0.1, Some(1.2)); } }
        p.s.cue(q + 0.5, What::Hurt(0.5));
        p.say(q + 1.3, Voice::Head, "enough");
        q += 1.4;
        p.s.fight(0, q, 1.2, if p.j.awake { 0.35 + 0.4 * f } else { 0.0 });
    }
    p.s.sees(0, q + 0.4, None);
    let t = p.draws(&v, q + 0.2, true);
    p.h.stands(&mut p.s, q + 0.4, 0.8, 0.03);
    p.say(t - 0.6, Voice::Victim, "full");
    p.ends(t + 0.4)
}

impl Play<'_> {
    /// The hose is taken between two fingers. The glass stands still, the heart waits, something comes back into the face; and then it is let go.
    fn kinks(&mut self, v: &Vein, t: f32) {
        let m = self.m;
        let at = Spot::on(self.rig.arms[self.n[v.arm].arm].tool, [0.0, 0.10, 0.17]);
        let s = &mut self.s;
        self.hold.t = self.hold.t.max(t - 1.2);
        s.point(&self.hold, Way::To(at), 0.4);
        s.comes_near(&mut self.hold, &m, at, Vec3::new(0.0, 0.6, 0.6), 0.22);
        s.open(&self.hold, 0.5, 0.2, Ease::Soft);
        s.to(&mut self.hold, at, 0.3, Ease::Stalk);
        for _ in 0..s.dice.int(1, 2) {
            let t = self.hold.t;
            s.open(&self.hold, 0.0, 0.15, Ease::Hit);
            s.sound(t + 0.1, "arm.mill.clamp", at, 0.4, 1.3);
            let long = 1.6 + 2.2 * m.cruel * s.dice.f();
            s.power(0, t + 0.3, 0.6, Some(1.15));
            for e in 0..2 { s.lid(0, e, t + 0.3, 0.5, Some(1.1)); }
            s.fight(0, t + 0.3, 0.6, (self.j.fight + 0.3).min(1.0));
            s.sees(0, t + 0.5, Some(aside([v.way.x.signum() * 0.9, 1.6, -1.6])));
            s.cue(t + long * 0.6, What::Dread(0.3));
            self.hush.push((t - 0.2, t + long));
            self.own.retain(|b| b.0 < t - 0.2 || b.0 > t + long);
            s.wait(&mut self.hold, long);
            let t = self.hold.t;
            s.open(&self.hold, 0.7, 0.10, Ease::Snap);
            s.fx(t, 0.5, Fx::Gush, v.at, [0.0, -1.0, 0.0], 0.8);
            s.power(0, t + 0.2, 1.2, Some(0.6));
            for e in 0..2 { s.lid(0, e, t + 0.4, 1.4, Some(0.7)); }
            s.fight(0, t + 0.3, 1.5, 0.2);
            s.cue(t + 0.1, What::Hurt(0.35));
            s.wait(&mut self.hold, 1.0 + s.dice.clone().range(0.2, 0.9));
        }
        s.home(&mut self.hold, 0.9);
    }
    /// The hose has had enough: the needle jumps out and swings about, spitting, until it is caught and put back.
    fn kicks_loose(&mut self, v: &Vein, t: f32) {
        let m = self.m;
        let s = &mut self.s;
        let h = &mut self.n[v.arm];
        h.t = h.t.max(t);
        let x = v.way.x.signum();
        let end = Spot::on(self.rig.arms[h.arm].tool, [0.0, -0.34, 0.0]);
        s.to(h, v.at.off([x * 0.20, 0.12, 0.20]), 0.12, Ease::Hit);
        s.sound(h.t - 0.05, "arm.mill.hose", v.at, 0.9, 1.0);
        s.cue(h.t, What::Hurt(0.3));
        s.fx(h.t, 1.5, Fx::Gush, end, [0.0, -1.0, 0.1], 1.1);
        s.fx(h.t + 0.1, 1.6, Fx::Gush, v.at, [x * 0.4, -0.6, -0.5], 0.5);
        for _ in 0..3 { let o = [x * s.dice.range(0.10, 0.34), s.dice.range(-0.10, 0.34), s.dice.range(-0.34, 0.24)]; s.to(h, v.at.off(o), 0.22, Ease::Soft); }
        s.fight(0, t, 0.3, (self.j.fight + 0.2).min(1.0));
        s.fight(0, t + 1.4, 1.0, self.j.fight * 0.5);
        self.hold.t = self.hold.t.max(t + 0.2);
        s.open(&self.hold, 0.0, 0.2, Ease::Soft);
        s.point(&self.hold, Way::To(v.at), 0.2);
        s.to(&mut self.hold, v.at.off([-0.06, 0.05, -0.20]), 0.45, Ease::Snap);
        s.to(&mut self.hold, v.at.off([0.0, 0.0, -0.045]), 0.12, Ease::Hit);
        s.wait(&mut self.hold, 0.9);
        s.point(h, v.into(), 0.2);
        s.to(h, v.at.off((v.way.normalize() * 0.10).into()), 0.4, Ease::Snap);
        s.to(h, v.at, 0.14, Ease::Hit);
        s.sound(h.t, "arm.mill.needle", v.at, 0.9, 0.9);
        s.cue(h.t, What::Hurt(0.5));
        s.home(&mut self.hold, m.secsish(0.9));
    }
    /// Somebody stands at the glass and taps at each line as it is reached: the other needle, if it is on that side; or the tongs.
    fn taps(&mut self, arm: usize, t: f32) {
        let s = &mut self.s;
        let h = if arm == 0 { &mut self.n[0] } else { &mut self.hold };
        h.t = h.t.max(t - 0.6);
        s.open(h, 0.0, 0.3, Ease::Soft);
        let n = s.dice.int(4, 6);
        let x = if arm == 0 { 0.02 } else { 0.15 };
        for i in 0..n {
            let q = Spot::at([THEIRS[0] + x, THEIRS[1] + 0.20 + 0.10 * i as f32, THEIRS[2] - 0.17 + x * 0.6]);
            s.point(h, Way::To(q), 0.2);
            s.to(h, q.off([0.10, 0.03, -0.10]), if i == 0 { 1.1 } else { 0.5 }, Ease::Soft);
            let w = 0.5 + 0.7 * s.dice.f();
            s.wait(h, w);
            for _ in 0..s.dice.int(1, 2) { s.to(h, q, 0.09, Ease::Hit); s.sound(h.t, "arm.mill.glass", q, 0.3, 0.9 + 0.08 * i as f32); s.to(h, q.off([0.04, 0.01, -0.05]), 0.13, Ease::Out); }
        }
        s.home(h, 0.9);
    }
    /// A pair of shut tongs is laid on their knee, and stays there.
    fn stays(&mut self, t: f32, until: f32) {
        let s = &mut self.s;
        let j = if self.j.has & Part::LegL.bit() != 0 { J::KneeL } else { J::Seat };
        let at = Spot::limb(j, [-0.02, 0.03, -0.085]);
        self.hold.t = self.hold.t.max(t);
        s.open(&self.hold, 0.0, 0.3, Ease::Soft);
        s.point(&self.hold, Way::To(at), 0.5);
        s.to(&mut self.hold, at.off([-0.06, 0.05, -0.26]), 1.1, Ease::Soft);
        s.wait(&mut self.hold, 0.4);
        s.to(&mut self.hold, at, 0.6, Ease::Soft);
        // (a pat, now and then, not quite in time)
        while self.hold.t + 3.0 < until {
            let w = s.dice.range(1.2, 2.6);
            s.wait(&mut self.hold, w);
            s.to(&mut self.hold, at.off([0.0, 0.0, -0.035]), 0.25, Ease::Soft);
            s.to(&mut self.hold, at, 0.30, Ease::Soft);
        }
        self.s.say(t + 1.6, Voice::Head, "stays");
    }
}
