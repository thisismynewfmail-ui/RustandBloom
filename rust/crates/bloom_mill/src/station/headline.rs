//! A fairground roundabout with heads where the horses were, going round one place at a time; behind it, like a fan of ribs, the pipes of an organ. (-21; runs it: nobody)
//!
//! It goes when there is steam to spare. **Every job is one step**: whoever has come round is lifted off, whoever waits is set on, the pin shoves the table on by an eighth, and the tools come
//! down on whoever is under them now. So it keeps several at once:
//!
//! * `Job.many`: which of the eight places are taken as it begins, a bit each; `who` 0, 1 .. are those, in order of place. Place 0 is the end of the chain (`in`), where they wait for the arm;
//!   1 to 6 are on the table; from 7 they are lifted off to `out.0`. When a job is over everybody is a place further ([`place`]).
//! * `Job.kind`: the number of the step, for the tune and the weather of the water.
//! * What is said and done in a step is said by and done to different ones: [`whom`].

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::phrases::Hands;
use crate::rig::{Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Voice, What, BEAT};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{PI, TAU};

pub const MAKE: Make = Make {
    id: "headline",
    name: "the roundabout",
    sort: Sort::Station,
    room: [6.0, 5.0, 5.2],
    options: &[
        Choice { id: "round", name: "Round", about: "Rinsed, brushed, dried, a lamp and a chart, a tighter ring, a price.", takes: takes::HEAD },
        Choice { id: "rinse", name: "Water", about: "Only the rose.", takes: takes::HEAD },
        Choice { id: "express", name: "Two at a time", about: "The tools take what comes.", takes: takes::HEAD },
        Choice { id: "again", name: "Again", about: "No tools. Only the organ.", takes: takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [2.35, 20.0, 5.0, 8.2],
};
pub const LINES: &[Line] = &[
    // ---- whoever has just been set on asks whoever is a place further. They tell each other what they know; nobody else does
    Line { who: Voice::Victim, about: "asks", temper: Temper::Any, text: "What is the first?" },
    Line { who: Voice::Victim, about: "asks", temper: Temper::Any, text: "You, in front. What do they do at the third?" },
    Line { who: Voice::Victim, about: "asks", temper: Temper::Pleads, text: "Has anybody come round twice? Has anybody ever come round twice?" },
    Line { who: Voice::Victim, about: "asks", temper: Temper::Talks, text: "There were horses on these. I know the tune, I took them every Sunday." },
    Line { who: Voice::Victim, about: "tells", temper: Temper::Any, text: "Water. It is only water. Shut your eyes when it creaks." },
    Line { who: Voice::Victim, about: "tells", temper: Temper::Warns, text: "Not the third, the fifth. Breathe in before the fifth, if you still do." },
    Line { who: Voice::Victim, about: "tells", temper: Temper::Fights, text: "Do not say please to it. There is nobody there." },
    Line { who: Voice::Victim, about: "tells", temper: Temper::Numb, text: "It goes round. That is all that I can tell you." },
    Line { who: Voice::Victim, about: "set", temper: Temper::Any, text: "Careful, that is my" },
    Line { who: Voice::Victim, about: "set", temper: Temper::Proud, text: "Not by the hair, if you please." },
    Line { who: Voice::Victim, about: "set", temper: Temper::Pleads, text: "Is this the right way? Am I the right way round?" },
    // ---- place by place
    Line { who: Voice::Victim, about: "water", temper: Temper::Any, text: "It runs in. It runs in at the" },
    Line { who: Voice::Victim, about: "water", temper: Temper::Fights, text: "Turn it OFF" },
    Line { who: Voice::Victim, about: "water", temper: Temper::Numb, text: "Warm. I had forgotten that." },
    Line { who: Voice::Victim, about: "brush", temper: Temper::Any, text: "Only brushes. It is only brushes." },
    Line { who: Voice::Victim, about: "brush", temper: Temper::Proud, text: "It was set on Tuesday. That is a set." },
    Line { who: Voice::Victim, about: "brush", temper: Temper::Talks, text: "She used to count to a hundred. A hundred strokes, and then good night." },
    Line { who: Voice::Victim, about: "air", temper: Temper::Any, text: "I cannot see, is it over, I cannot" },
    Line { who: Voice::Victim, about: "air", temper: Temper::Talks, text: "It smells of dust burning. Like the first fire in autumn." },
    Line { who: Voice::Victim, about: "chart", temper: Temper::Any, text: "E. And under it, F, P, T, O, Z." },
    Line { who: Voice::Victim, about: "chart", temper: Temper::Bargains, text: "All of it. I can read all of it. Is that good? Does that count?" },
    Line { who: Voice::Victim, about: "chart", temper: Temper::Fights, text: "Ask me something that you do not know." },
    Line { who: Voice::Victim, about: "chart", temper: Temper::Warns, text: "{next}, there is a hook for the lid. Do not blink, it does not like it." },
    Line { who: Voice::Victim, about: "ring", temper: Temper::Any, text: "It is tight. It is tight enough. It is" },
    Line { who: Voice::Victim, about: "ring", temper: Temper::Pleads, text: "One less. Please, could it be one less." },
    Line { who: Voice::Victim, about: "ring", temper: Temper::Numb, text: "Three. It is three clicks. There." },
    Line { who: Voice::Victim, about: "price", temper: Temper::Any, text: "What does it say? Can anybody see what it says?" },
    Line { who: Voice::Victim, about: "price", temper: Temper::Proud, text: "I shall want that taken off again." },
    Line { who: Voice::Victim, about: "price", temper: Temper::Bargains, text: "That cannot be right. Look me up. Somebody look me up." },
    Line { who: Voice::Victim, about: "waits", temper: Temper::Any, text: "Where did that one go?" },
    Line { who: Voice::Victim, about: "waits", temper: Temper::Talks, text: "I counted. There were eight of us, and there are always eight of us." },
    Line { who: Voice::Victim, about: "waits", temper: Temper::Pleads, text: "Could I go round again? I would not mind. I would go round again." },
    Line { who: Voice::Victim, about: "off", temper: Temper::Any, text: "Tell them that I" },
    Line { who: Voice::Victim, about: "off", temper: Temper::Fights, text: "Let go. No. Do not let go." },
    Line { who: Voice::Victim, about: "off", temper: Temper::Proud, text: "Thank you, I had got used to it." },
    // ---- face to face, until somebody notices; or going round for nothing
    Line { who: Voice::Victim, about: "face", temper: Temper::Any, text: "Oh. There is somebody." },
    Line { who: Voice::Victim, about: "face", temper: Temper::Talks, text: "What are you called? Quick, what are you called?" },
    Line { who: Voice::Victim, about: "face", temper: Temper::Pleads, text: "Stay like that. Look at me, and stay like that." },
    Line { who: Voice::Victim, about: "face", temper: Temper::Numb, text: "You are looking well." },
    Line { who: Voice::Victim, about: "back", temper: Temper::Any, text: "I have been looking at the back of your head all this time." },
    Line { who: Voice::Victim, about: "back", temper: Temper::Talks, text: "Say something else. Say anything, before it turns." },
    Line { who: Voice::Victim, about: "back", temper: Temper::Proud, text: "We have not met. How do you do." },
    // ---- those who stand by
    Line { who: Voice::Staff, about: "near", temper: Temper::Sour, text: "It is in a mood today. Mind your sleeves." },
    Line { who: Voice::Staff, about: "near", temper: Temper::Fond, text: "Listen to it. It thinks that you have a ticket." },
    Line { who: Voice::Staff, about: "near", temper: Temper::Soft, text: "I let them go round twice, when nobody counts." },
    Line { who: Voice::Watcher, about: "near", temper: Temper::Any, text: "Look at the third one. No, now it is the fourth." },
];

/// Its middle, how far from it the cups stand, and how high a neck ends there.
const MID: P3 = [0.0, 0.0, -0.35];
const R: f32 = 1.22;
const NECK: f32 = 1.30;
/// The top of the table, and how high in a cup a neck ends.
const TABLE: f32 = 0.99;
/// Where the chain brings them, and takes them away: the end of the neck.
const IN: P3 = [2.30, 1.35, 0.55];
const OUT: P3 = [-2.30, 1.35, 0.55];
/// The mast of the crane that lifts them off, how far out its claw hangs, and how far it turns from the one place to the other.
const MAST: P3 = [-1.58, 0.0, 1.495];
const JIB: f32 = 1.205;
const OVER: [f32; 2] = [-36.1, 37.2];
/// How high the tools hang from the crown.
const HANG: f32 = 3.30;

/// Which way whoever is at the n-th place of the table looks, in degrees about the upright: 4 is in front, 0 behind.
fn way(n: usize) -> f32 {
    n as f32 * 45.0 - 180.0
}
/// Where the n-th of its 8 places is: the end of the neck of whoever is there. They look outwards; whoever waits at the chain looks at what is coming.
pub fn place(_: &Spec, n: u16) -> Affine3A {
    let n = (n % 8) as usize;
    if n == 0 { return Affine3A::from_rotation_translation(Quat::from_rotation_y(62f32.to_radians()), Vec3::from(IN)); }
    let q = Quat::from_rotation_y(way(n).to_radians());
    Affine3A::from_rotation_translation(q, Vec3::new(MID[0], NECK, MID[2]) + q * Vec3::new(0.0, 0.0, -R))
}
/// Whoever something is done to, or whoever says it: the place they had when the step began. (`Voice::Watcher` is anybody who stands there.)
pub fn whom(w: &What) -> Option<u8> {
    match w {
        What::Deed(Deed::Pass(_)) => Some(7),
        What::Deed(Deed::Stamp) => Some(5),
        What::Deed(Deed::Clean) => Some(1),
        What::Deed(Deed::Ask) => Some(3),
        What::Say(Voice::Victim, about) => Some(match *about { "set" | "water" | "asks" => 0, "tells" | "brush" => 1, "air" | "face" => 2, "chart" | "back" => 3, "ring" => 4, "price" => 5, "waits" => 6, _ => 7 }),
        _ => None,
    }
}

/// What is made inside stands under the n-th place, looking outwards.
fn spoke(n: usize) -> Affine3A {
    Affine3A::from_rotation_y(way(n).to_radians()) * Affine3A::from_translation(Vec3::new(0.0, 0.0, -R))
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let brass = if black { S::STEEL } else { S::BRASS };
    k.bone("you", [0.0, 1.55, -4.0]);
    k.bone("at.setter", [IN[0] - 0.06, IN[1] + 0.68, IN[2] + 0.02]);
    // ---- a wet floor with a gutter round it, and a foot that has taken root
    k.lathe([0.0, 0.0, MID[2]], [0.0, 1.0, 0.0], &[[2.22, 0.0], [2.22, 0.07], [2.10, 0.09]], 20, S::PLATE_DARK).clad(F::Top, S::TREAD);
    for (x, z, r) in [(0.9f32, -1.0f32, 0.34f32), (-0.5, -1.35, 0.26), (1.35, 0.1, 0.22), (-1.2, -0.7, 0.30)] { k.tube([x, 0.05, z], [x, 0.096, z], r, 9, S::OIL); }
    k.lathe([0.0, 0.08, MID[2]], [0.0, 1.0, 0.0], &[[0.74, 0.0], [0.56, 0.16], [0.40, 0.30], [0.36, 0.56], [0.52, 0.72], [0.54, 0.80]], 12, S::BLACK_IRON);
    k.moved(MID, |k| {
        for i in 0..5 {
            let a = (i as f32 * 72.0 + 20.0).to_radians();
            let p = |r: f32, y: f32, t: f32| Vec3::new((a + t).sin() * r, y, (a + t).cos() * r);
            k.gut(&[(p(0.34, 0.66, 0.0), 0.075), (p(0.58, 0.40, 0.1), 0.085), (p(0.92, 0.16, 0.25), 0.070), (p(1.40, 0.09, 0.32), 0.045), (p(1.82, 0.08, 0.30), 0.016)], 6, bone);
        }
        // ---- the spine it all turns about
        k.spine(&[[0.0, 0.86, 0.0], [0.0, 3.56, 0.0]], [0.0, 0.0, 1.0], 0.42, 0.34, bone);
        for (x, z) in [(0.26f32, 0.10f32), (-0.24, 0.14), (0.05, 0.28)] { k.hose_still(&[[x, 0.7, z], [x * 1.2, 1.5, z * 1.25], [x * 0.9, 2.5, z * 1.1], [x * 1.1, 3.4, z]], 0.045, if z > 0.2 { S::COPPER_PIPE } else { S::HOSE }); }
    });
    table(k, s, bone, brass);
    let crown = crown(k, s, bone, brass);
    k.on(crown, |k| tools(k, s, bone, brass));
    // ---- water and steam come up through the middle, and hang over to the tools that want them
    let (rose, horn) = (find(k, "tool1"), find(k, "tool3"));
    k.hose("pipe.rose", (crown, [0.16, 3.36, 0.16], [0.6, -0.5, 0.6]), (rose, [0.0, -0.30, 0.05], [0.0, 0.4, 1.0]), 1.35, 0.036, S::HOSE);
    k.hose("pipe.horn", (crown, [0.18, 3.36, -0.16], [0.6, -0.5, -0.6]), (horn, [0.0, -0.26, 0.05], [0.0, 0.4, 1.0]), 1.30, 0.044, if black { S::HOSE } else { S::GULLET });
    drive(k, bone);
    crane(k, bone);
    organ(k, s, bone, brass);
    // ---- the arm that sets them on
    k.taper([1.52, 0.0, 1.42], [0.62, 0.62], [1.52, 0.30, 1.42], [0.44, 0.44], S::BLACK_IRON);
    k.bare = true;
    let a = k.arm("setter", [1.52, 0.28, 1.42], [0.0, 0.0, 0.0], Size { upper: 1.22, fore: 1.20, heft: 0.150 }, Look::Bone, Tool::Claw(3, 0.34));
    k.bare = false;
    k.at_home(a, [0.72, 1.75, -0.85], [0.0, -1.0, 0.0]);
    k.block([MID[0], 0.0, MID[2]], [3.0, 1.1, 3.0]);
    k.block([0.0, 0.0, 2.0], [2.6, 2.2, 0.9]);
    k.block([1.52, 0.0, 1.42], [0.6, 1.6, 0.6]);
    k.block([MAST[0], 0.0, MAST[2]], [0.4, 2.2, 0.4]);
    k.socket("in", [IN[0], IN[1] - super::cup::NECK, IN[2]], [0.0, 0.0, 1.0]);
    k.socket("out.0", [OUT[0], OUT[1] - super::cup::NECK, OUT[2]], [0.0, 0.0, -1.0]);
}
fn find(k: &Bench, name: &str) -> Id {
    k.bones.iter().position(|b| b.name == name).expect("it has been made") as Id
}

/// Eight pieces that are all alike, so that nobody can tell how far it has gone; in each a pole with a cup on it.
fn table(k: &mut Bench, s: &Spec, bone: crate::paint::Stuff, brass: crate::paint::Stuff) {
    let black = s.house == 1;
    let top = if black { S::PLATE_DARK } else { S::ENAMEL_GREEN };
    let b = k.bone("table", MID);
    k.on(b, |k| {
        let slice = k.cast(|k| {
            let (i, o) = (0.36f32, 1.55f32);
            let t = 22.5f32.to_radians().tan();
            let q = |r: f32, x: f32, y: f32| [x * r * t, y, -r];
            k.hull([q(o, -1.0, TABLE - 0.09), q(o, 1.0, TABLE - 0.09), q(i, 1.0, TABLE - 0.09), q(i, -1.0, TABLE - 0.09), q(o, -1.0, TABLE), q(o, 1.0, TABLE), q(i, 1.0, TABLE), q(i, -1.0, TABLE)], S::IRON).clad(F::Top, top).draw(F::Top, |t, _| { for u in 0..t.w { t.lift(u, 1, 1.6); t.lift(u, 2, -1.2); } });
            k.beam([-o * t, TABLE - 0.045, -o - 0.015], [o * t, TABLE - 0.045, -o - 0.015], 0.03, 0.13, brass);
            // a little mirror in the rim, long blind; and under it the tooth that the pin catches
            k.cube([0.0, TABLE - 0.045, -o - 0.034], [0.30, 0.075, 0.012], if black { S::LAMP_RED.lit(0.5) } else { S::GLASS });
            k.talon([0.0, TABLE - 0.08, -o + 0.10], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0], 0.13, 0.035, S::STEEL);
            k.gut(&[(Vec3::new(0.0, TABLE - 0.10, -0.40), 0.05), (Vec3::new(0.0, TABLE - 0.17, -0.90), 0.035), (Vec3::new(0.0, TABLE - 0.10, -1.42), 0.020)], 5, bone);
        });
        for n in 0..8 { k.put(&slice, Affine3A::from_rotation_y(way(n).to_radians())); }
        k.gear([0.0, TABLE - 0.16, 0.0], [0.0, 1.0, 0.0], 0.66, 32, 0.06, 0.07, S::IRON);
        let cup = k.cast(|k| {
            // (the pole that a horse was on goes down through the table)
            k.tube([0.0, -0.44, 0.0], [0.0, 0.05, 0.0], 0.023, 8, brass);
            k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.085, 0.0], [0.045, 0.035], [0.040, 0.075], [0.085, 0.120], [0.112, 0.170], [0.104, 0.205]], 10, brass);
            for deg in [122.0f32, -122.0] { let (sn, c) = deg.to_radians().sin_cos(); let p = |r: f32, y: f32| Vec3::new(sn * r, y, c * r); k.gut(&[(p(0.095, 0.17), 0.016), (p(0.165, 0.21), 0.016), (p(0.205, 0.33), 0.013), (p(0.195, 0.43), 0.004)], 5, bone); }
            k.lathe([0.0, 0.26, 0.0], [0.0, 1.0, 0.0], &[[0.070, 0.0], [0.082, 0.02], [0.060, 0.05]], 8, S::RUBBER);
        });
        let ring = k.cast(|k| { k.lathe([0.0, -0.022, 0.0], [0.0, 1.0, 0.0], &[[0.090, 0.0], [0.122, 0.008], [0.122, 0.036], [0.090, 0.044]], 16, S::STEEL); k.ring([0.0; 3], 8, 0.130, |k, _| { k.cube([0.0, 0.0, 0.0], [0.030, 0.030, 0.026], S::IRON); }); });
        for n in 0..8 {
            k.within(spoke(n), |k| { let c = k.part(CUP[n], [0.0, TABLE, 0.0], |k| k.put_at(&cup, [0.0; 3], [0.0; 3])); k.on(c, |k| { k.part(COLLAR[n], [0.0, 0.226, 0.0], |k| k.put_at(&ring, [0.0; 3], [0.0; 3])); }); });
        }
    });
}
const CUP: [&str; 8] = ["cup0", "cup1", "cup2", "cup3", "cup4", "cup5", "cup6", "cup7"];
const COLLAR: [&str; 8] = ["collar0", "collar1", "collar2", "collar3", "collar4", "collar5", "collar6", "collar7"];
const TOOL: [&str; 6] = ["tool1", "tool2", "tool3", "tool4", "tool5", "tool6"];

/// Ribs from the spine to a hoop, a tin roof over them whose stripes have come off, bulbs along the rim; and on top the last of the horses.
fn crown(k: &mut Bench, s: &Spec, bone: crate::paint::Stuff, brass: crate::paint::Stuff) -> Id {
    let black = s.house == 1;
    let b = k.bone("crown", MID);
    k.on(b, |k| {
        k.lathe([0.0, 3.44, 0.0], [0.0, 1.0, 0.0], &[[0.24, 0.0], [0.34, 0.04], [0.30, 0.16], [0.14, 0.24]], 10, S::IRON);
        let rib = k.cast(|k| {
            k.gut(&[(Vec3::new(0.0, 3.52, -0.20), 0.060), (Vec3::new(0.0, 3.62, -0.70), 0.040), (Vec3::new(0.0, 3.56, -1.24), 0.036), (Vec3::new(0.0, 3.42, -1.70), 0.044)], 6, bone);
            k.gut(&[(Vec3::new(0.0, 3.46, -0.28), 0.012), (Vec3::new(0.0, 3.46, -0.90), 0.022), (Vec3::new(0.0, 3.40, -1.62), 0.010)], 5, S::SINEW);
        });
        let t = 22.5f32.to_radians().tan();
        let hoop = k.cast(|k| { k.beam([-1.72 * t, 3.42, -1.72], [1.72 * t, 3.42, -1.72], 0.09, 0.12, S::IRON); k.beam([-1.76 * t, 3.50, -1.775], [1.76 * t, 3.50, -1.775], 0.03, 0.05, brass); });
        for n in 0..8 { let x = Affine3A::from_rotation_y(way(n).to_radians()); k.put(&rib, x); k.put(&hoop, x); }
        // ---- sixteen strips of tin, every other one red; one is gone, and one has been mended with what there was
        let (cream, red) = if black { (S::BLACK_IRON, S::PLATE_DARK) } else { (S::ENAMEL.rust(0.30, 5.0), S::ENAMEL_RED.rust(0.26, 5.0)) };
        let gone = [6usize, 11, 3][s.variant.min(2) as usize];
        for i in 0..16 {
            let a = |q: f32| ((i as f32 + q) * 22.5 - 11.25f32).to_radians();
            let p = |q: f32, r: f32, y: f32| Vec3::new(a(q).sin() * r, y, a(q).cos() * r);
            if i == gone { k.gut(&[(p(0.5, 1.80, 3.54), 0.014), (p(0.5, 0.95, 4.02), 0.012), (p(0.5, 0.14, 4.62), 0.010)], 4, S::IRON); continue; }
            let m = if i == (gone + 5) % 16 { S::SLATS } else if i % 2 == 0 { cream } else { red };
            k.quad([p(0.0, 0.95, 4.02), p(0.0, 1.86, 3.52), p(1.0, 1.86, 3.52), p(1.0, 0.95, 4.02)], None, m);
            k.quad([p(0.0, 0.13, 4.62), p(0.0, 0.95, 4.02), p(1.0, 0.95, 4.02), p(1.0, 0.13, 4.62)], None, m);
            // (a hem of points; some of them hang by a nail)
            let low = if (i * 5) % 7 == 3 { 3.24 } else { 3.32 };
            k.quad([p(0.0, 1.87, 3.53), p(0.0, 1.88, 3.42), p(0.5, 1.89, low), p(0.5, 1.87, 3.53)], None, if i % 2 == 0 { red } else { cream });
            k.quad([p(0.5, 1.87, 3.53), p(0.5, 1.89, low), p(1.0, 1.88, 3.42), p(1.0, 1.87, 3.53)], None, if i % 2 == 0 { red } else { cream });
        }
        k.lathe([0.0, 4.56, 0.0], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.20, 0.05], [0.08, 0.12], [0.05, 0.20]], 9, brass);
        // ---- the horse: a neck, a mane, a head with its mouth open
        let wood = if black { S::BLACK_IRON } else { S::BONE.weave(crate::paint::Weave::Enamel).into(S::HIDE.ramp, 0.34, 5.0) };
        k.loft(&[([0.0, 4.72, 0.06], [0.10, 0.17], 2.4), ([0.0, 4.86, 0.03], [0.09, 0.15], 2.4), ([0.0, 4.99, -0.05], [0.09, 0.13], 2.4)], [0.0, 1.0, -0.3], 7, wood);
        k.loft(&[([0.0, 5.01, 0.01], [0.09, 0.12], 2.4), ([0.0, 4.98, -0.12], [0.085, 0.10], 2.4), ([0.0, 4.92, -0.24], [0.060, 0.065], 2.4), ([0.0, 4.89, -0.29], [0.055, 0.05], 2.4)], [0.0, -0.35, -1.0], 7, wood);
        k.gut(&[(Vec3::new(0.0, 4.91, -0.10), 0.022), (Vec3::new(0.0, 4.86, -0.18), 0.018), (Vec3::new(0.0, 4.84, -0.24), 0.010)], 5, wood);
        for x in [-0.03f32, 0.03] { k.cone([x, 5.05, 0.03], [x * 1.4, 5.14, 0.05], 0.018, 0.003, 4, wood); }
        for i in 0..5 { let u = i as f32 / 4.0; k.talon([0.0, 4.76 + 0.27 * u, 0.13 - 0.08 * u], [0.0, 0.3, 1.0], [0.0, -1.0, 0.0], 0.09, 0.016, S::HIDE); }
        // ---- bulbs, in four sets that burn by turns
        for g in 0..4 {
            k.part(BULB[g], [0.0; 3], |k| {
                for i in 0..4 { let a = ((i * 4 + g) as f32 * 22.5 + 11.25f32).to_radians(); let p = [a.sin() * 1.80, 3.40, a.cos() * 1.80]; k.tube([p[0], 3.44, p[2]], [p[0], 3.40, p[2]], 0.020, 5, S::IRON); k.lathe(p, [0.0, -1.0, 0.0], &[[0.018, 0.0], [0.034, 0.03], [0.026, 0.06], [0.006, 0.075]], 6, if black { S::LAMP_RED } else { S::LAMP_AMBER }); }
                let a = (g as f32 * 22.5 + 11.25 + 135.0f32).to_radians();
                k.lamp([a.sin() * 1.80, 3.28, a.cos() * 1.80], if black { [0.80, 0.14, 0.07] } else { [0.95, 0.62, 0.26] }, 3.2);
            });
        }
        // (and one lamp in the middle, for whoever has to see to it)
        k.part("inner", [0.0, 3.30, -0.52], |k| { k.tube([0.0, 0.18, 0.0], [0.0, 0.02, 0.0], 0.012, 5, S::IRON); k.lathe([0.0, 0.03, 0.0], [0.0, -1.0, 0.0], &[[0.02, 0.0], [0.12, 0.07], [0.125, 0.09]], 8, S::ENAMEL_GREEN); k.tube([0.0, -0.03, 0.0], [0.0, -0.07, 0.0], 0.07, 7, S::LAMP_COLD); k.lamp([0.0, -0.20, 0.0], if black { [0.42, 0.56, 0.74] } else { [0.62, 0.70, 0.76] }, 4.2); });
    });
    b
}
const BULB: [&str; 4] = ["bulbs0", "bulbs1", "bulbs2", "bulbs3"];

/// Six tools, each over its place, on rods that go up through the roof.
fn tools(k: &mut Bench, s: &Spec, bone: crate::paint::Stuff, brass: crate::paint::Stuff) {
    let black = s.house == 1;
    let rod = |k: &mut Bench, low: f32| { k.tube([0.0, low, 0.0], [0.0, 0.66, 0.0], 0.028, 7, S::ROD); k.tube([0.0, 0.62, 0.0], [0.0, 0.70, 0.0], 0.050, 7, S::IRON); };
    for n in 1..7 { k.within(spoke(n), |k| { k.lathe([0.0, HANG + 0.02, 0.0], [0.0, 1.0, 0.0], &[[0.055, 0.0], [0.075, 0.03], [0.075, 0.24], [0.045, 0.28]], 8, S::IRON); }); }
    // ---- 1: a copper rose, and a red cock that sticks
    k.within(spoke(1), |k| {
        let t = k.part("tool1", [0.0, HANG, 0.0], |k| {
            rod(k, -0.32);
            k.gut(&[(Vec3::new(0.0, -0.28, 0.0), 0.034), (Vec3::new(0.0, -0.56, -0.12), 0.030), (Vec3::new(0.0, -0.76, -0.28), 0.034)], 7, S::COPPER_PIPE);
            k.lathe([0.0, -0.74, -0.27], [0.0, -0.84, 0.54], &[[0.036, 0.0], [0.055, 0.05], [0.150, 0.13], [0.156, 0.16]], 11, S::COPPER);
        });
        k.on(t, |k| { k.part("cock", [0.0, -0.40, -0.10], |k| { k.tube([0.0; 3], [0.0, 0.0, -0.07], 0.012, 5, S::STEEL); k.gear([0.0, 0.0, -0.08], [0.0, 0.0, 1.0], 0.062, 6, 0.02, 0.018, S::ENAMEL_RED); }); });
    });
    // ---- 2: two brushes that close from both sides
    k.within(spoke(2), |k| {
        let t = k.part("tool2", [0.0, HANG, 0.0], |k| { rod(k, -0.56); k.beam([-0.42, -0.56, 0.0], [0.42, -0.56, 0.0], 0.06, 0.07, S::IRON); k.gut(&[(Vec3::new(-0.40, -0.54, 0.0), 0.02), (Vec3::new(0.0, -0.34, 0.0), 0.03), (Vec3::new(0.40, -0.54, 0.0), 0.02)], 5, bone); });
        for (i, x) in [1.0f32, -1.0].into_iter().enumerate() {
            let a = k.on(t, |k| k.part(["brush.a", "brush.b"][i], [x * 0.37, -0.58, -0.02], |k| { k.tube([0.0; 3], [0.0, -0.24, 0.0], 0.020, 6, S::STEEL); k.cube([0.0, -0.03, 0.0], [0.09, 0.07, 0.10], S::BLACK_IRON); }));
            k.on(a, |k| k.part(["hair.a", "hair.b"][i], [0.0, -0.24, 0.0], |k| {
                k.tube([0.0, 0.02, 0.0], [0.0, -0.40, 0.0], 0.034, 7, S::BLACK_IRON);
                k.ring([0.0, -0.19, 0.0], 9, 0.062, |k, i| { k.cube([0.0, 0.0, 0.0], [0.020, 0.36, 0.075], if i % 3 == 1 { S::NEST } else { S::HIDE.lit(1.2) }); });
            }));
        }
    });
    // ---- 3: a horn that blows
    k.within(spoke(3), |k| {
        let t = k.part("tool3", [0.0, HANG, 0.0], |k| {
            rod(k, -0.24);
            k.gut(&[(Vec3::new(0.0, -0.20, 0.0), 0.040), (Vec3::new(0.0, -0.42, -0.14), 0.045), (Vec3::new(0.0, -0.58, -0.34), 0.055)], 8, if black { S::HOSE } else { S::GULLET });
            k.vessel_way([0.0, -0.55, -0.31], [0.0, -0.74, 0.67], brass);
        });
        k.on(t, |k| { k.part("coil", [0.0, -0.66, -0.21], |k| { for i in 0..3 { let r = 0.045 + 0.028 * i as f32; let y = -0.03 * i as f32; let p: Vec<(Vec3, f32)> = (0..=8).map(|j| { let a = j as f32 / 8.0 * TAU; (Quat::from_rotation_arc(Vec3::Y, Vec3::new(0.0, 0.74, -0.67)) * Vec3::new(a.cos() * r, y, a.sin() * r), 0.008) }).collect(); k.gut(&p, 4, S::COIL); } }); });
    });
    // ---- 4: a lamp for the eye, a hook for the lid, and a chart
    k.within(spoke(4), |k| {
        k.part("tool4", [0.0, HANG, 0.0], |k| {
            rod(k, -0.80);
            k.beam([-0.17, -0.80, -0.03], [0.17, -0.80, -0.03], 0.035, 0.045, brass);
            k.gut(&[(Vec3::new(0.16, -0.80, -0.03), 0.014), (Vec3::new(0.24, -0.96, -0.22), 0.012), (Vec3::new(0.20, -1.06, -0.40), 0.014)], 5, brass);
            k.lathe([0.20, -1.04, -0.40], [-0.22, -0.60, 0.42], &[[0.02, 0.0], [0.045, 0.03], [0.070, 0.09]], 8, S::ENAMEL_GREEN);
            k.gut(&[(Vec3::new(-0.16, -0.80, -0.03), 0.012), (Vec3::new(-0.23, -1.02, -0.22), 0.010), (Vec3::new(-0.15, -1.22, -0.31), 0.008), (Vec3::new(-0.088, -1.27, -0.215), 0.005), (Vec3::new(-0.088, -1.245, -0.200), 0.003)], 5, S::STEEL);
        });
        let t = find(k, "tool4");
        k.on(t, |k| { k.part("spot", [0.20, -1.04, -0.40], |k| { k.lathe([-0.022, -0.055, 0.038], [-0.22, -0.60, 0.42], &[[0.050, 0.0], [0.040, 0.02], [0.01, 0.03]], 7, S::LAMP_COLD); k.lamp([-0.05, -0.14, 0.09], [0.30, 0.38, 0.46], 1.4); }); });
        k.part("chart", [0.0, HANG, -0.46], |k| {
            for x in [-0.30f32, 0.30] { k.tube([x, -0.30, 0.0], [x, 0.80, 0.0], 0.010, 5, S::STEEL); }
            k.cube([0.0, -0.32, 0.0], [0.72, 0.46, 0.022], S::SHELL.into(S::BONE.ramp, 0.26, 7.0).run(0.4)).draw(F::All, |t, _| {
                if t.h < 8 { return; }
                t.frame(0, -1.4);
                let ink = [28, 24, 26, 255];
                t.write((t.w - 3) / 2, 1, "E", 1, ink);
                t.write((t.w - 19) / 2, 8, "FPTOZ", 1, ink);
            });
        });
    });
    // ---- 5: a hoop that comes down over the head, and two jaws that turn the ring
    k.within(spoke(5), |k| {
        let t = k.part("tool5", [0.0, HANG, 0.0], |k| {
            rod(k, -0.30);
            k.lathe([0.0, -0.26, 0.0], [0.0, -1.0, 0.0], &[[0.05, 0.0], [0.13, 0.03], [0.13, 0.09], [0.05, 0.12]], 9, S::IRON);
            for i in 0..3 { let a = (i as f32 * 120.0 + 60.0f32).to_radians(); let p = |r: f32, y: f32| Vec3::new(a.sin() * r, y, a.cos() * r); k.gut(&[(p(0.10, -0.32), 0.026), (p(0.33, -0.44), 0.022), (p(0.39, -0.80), 0.018), (p(0.325, -1.19), 0.022)], 6, bone); }
            let hoop: Vec<(Vec3, f32)> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; (Vec3::new(a.cos() * 0.325, -1.20, a.sin() * 0.325), 0.021) }).collect();
            k.gut(&hoop, 6, S::STEEL);
        });
        k.on(t, |k| for (i, x) in [1.0f32, -1.0].into_iter().enumerate() { k.part(["jaw.a", "jaw.b"][i], [x * 0.30, -1.20, 0.0], |k| { k.cube([-x * 0.01, 0.0, 0.0], [0.10, 0.045, 0.10], S::IRON); for z in [-0.05f32, 0.05] { k.gut(&[(Vec3::new(-x * 0.04, 0.0, z), 0.020), (Vec3::new(-x * 0.10, 0.0, z * 1.5), 0.016), (Vec3::new(-x * 0.145, 0.0, z * 1.2), 0.008)], 5, S::BLADE); } }); });
    });
    // ---- 6: a stamp, and the figure that it stamps
    k.within(spoke(6), |k| {
        let t = k.part("tool6", [0.0, HANG, 0.0], |k| {
            rod(k, -0.52);
            k.cube([0.0, -0.66, -0.16], [0.36, 0.30, 0.24], if black { S::PLATE_DARK } else { S::ENAMEL_GREEN }).panel(F::Sides, 0.03);
            k.cube([0.0, -0.56, 0.0], [0.12, 0.12, 0.12], S::IRON);
            k.tube([-0.10, -0.80, -0.32], [0.10, -0.80, -0.32], 0.020, 6, S::STEEL);
            k.beam([0.0, -0.80, -0.32], [0.0, -0.76, -0.20], 0.06, 0.05, S::IRON);
        });
        k.on(t, |k| {
            k.part("stamp", [0.0, -0.80, -0.32], |k| { k.gut(&[(Vec3::ZERO, 0.024), (Vec3::new(0.0, -0.24, -0.05), 0.020), (Vec3::new(0.0, -0.44, -0.01), 0.026)], 6, bone); k.cube([0.0, -0.45, 0.045], [0.17, 0.11, 0.10], S::STEEL).clad(F::Back, S::ENAMEL_RED); });
            for (i, w) in ["--", "14", "90", "7"].into_iter().enumerate() { k.part(FIGURE[i], [0.0, -0.545, -0.290], |k| { k.cube([0.0, -0.10, 0.0], [0.27, 0.205, 0.012], S::OIL.polish(0.2)).draw(F::Front, |t, _| { let wide = w.chars().count() as i32 * 4 - 1; t.write((t.w - wide) / 2, (t.h - 5) / 2, w, 1, [222, 212, 184, 255]); }); }); }
        });
    });
}
const FIGURE: [&str; 4] = ["figure0", "figure1", "figure2", "figure3"];

impl Bench {
    /// The bell of a horn, open, that looks along a direction.
    fn vessel_way(&mut self, at: P3, way: P3, m: crate::paint::Stuff) {
        let line = [[0.052f32, 0.0f32], [0.070, 0.09], [0.115, 0.17], [0.185, 0.24]];
        let (c, d) = (Vec3::from(at), Vec3::from(way).normalize());
        let rings: Vec<Vec<Vec3>> = line.iter().map(|q| Bench::round(c + d * q[1], d, q[0], 10)).collect();
        for w in rings.windows(2) { for i in 0..10 { let j = (i + 1) % 10; self.quad([w[0][i], w[1][i], w[1][j], w[0][j]], None, m); } }
    }
}

/// A wheel on the left turns once for every place; its rod draws a long bone round the table, and the claw at the end of that shoves it.
fn drive(k: &mut Bench, bone: crate::paint::Stuff) {
    for z in [-0.16f32, 0.16] { k.taper([2.12, 0.0, -1.42 + z], [0.36, 0.10], [2.12, 0.60, -1.42 + z], [0.14, 0.08], S::BLACK_IRON); }
    k.tube([2.12, 0.58, -1.62], [2.12, 0.58, -1.22], 0.040, 7, S::STEEL);
    let wheel = k.part("wheel", [2.12, 0.58, -1.42], |k| {
        let rim: Vec<(Vec3, f32)> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; (Vec3::new(a.cos() * 0.44, a.sin() * 0.44, 0.0), 0.042) }).collect();
        k.gut(&rim, 5, S::BLACK_IRON);
        for i in 0..5 { let a = i as f32 / 5.0 * TAU; k.gut(&[(Vec3::new(a.cos() * 0.05, a.sin() * 0.05, 0.0), 0.030), (Vec3::new((a + 0.25).cos() * 0.25, (a + 0.25).sin() * 0.25, 0.0), 0.020), (Vec3::new(a.cos() * 0.43, a.sin() * 0.43, 0.0), 0.028)], 5, bone); }
        k.tube([0.0, 0.0, -0.09], [0.0, 0.0, 0.09], 0.075, 8, S::STEEL);
        k.tube([0.0, 0.26, -0.10], [0.0, 0.26, 0.02], 0.028, 6, S::STEEL);
    });
    // (made as it lies when it is about to shove: behind the tooth that is in front. It goes with the table, and comes back alone)
    let at = |deg: f32, r: f32, y: f32| { let a = deg.to_radians(); Vec3::new(-a.sin() * r, y, -a.cos() * r) };
    let pawl = k.part("pawl", MID, |k| {
        k.gut(&[(at(-13.0, 1.80, 0.72), 0.026), (at(-9.0, 1.81, 0.74), 0.044), (at(-4.0, 1.79, 0.76), 0.034), (at(-1.0, 1.76, 0.79), 0.046)], 6, bone);
        k.gut(&[(at(-1.5, 1.77, 0.77), 0.042), (at(0.5, 1.69, 0.84), 0.034), (at(-0.5, 1.56, 0.87), 0.022), (at(-3.0, 1.50, 0.87), 0.007)], 6, S::STEEL);
        k.gut(&[(at(-12.0, 1.80, 0.76), 0.008), (at(-7.0, 1.82, 0.80), 0.018), (at(-1.0, 1.77, 0.84), 0.008)], 5, S::SINEW);
        k.tube((at(-9.0, 1.80, 0.64)).into(), (at(-9.0, 1.80, 0.72)).into(), 0.045, 6, S::IRON);
        k.tube((at(-6.0, 1.80, 0.62)).into(), (at(-6.0, 1.80, 0.79)).into(), 0.028, 6, S::STEEL);
    });
    // (a rail it runs on)
    k.moved(MID, |k| for i in 0..6 { let (a, b) = (at(-16.0 + 11.0 * i as f32, 1.80, 0.63), at(-5.0 + 11.0 * i as f32, 1.80, 0.63)); k.beam(a.into(), b.into(), 0.07, 0.035, S::STEEL); if i % 2 == 0 { k.beam([a.x, 0.06, a.z], [a.x, 0.63, a.z], 0.05, 0.05, S::IRON); } });
    k.ram_between("rod", wheel, [0.0, 0.26, -0.07], pawl, at(-6.0, 1.80, 0.67).into(), 0.030, 1.72);
}

/// What lifts them off: a crane like the neck of a heron, and three talons.
fn crane(k: &mut Bench, bone: crate::paint::Stuff) {
    let m = MAST;
    k.lathe([m[0], 0.0, m[2]], [0.0, 1.0, 0.0], &[[0.24, 0.0], [0.20, 0.10], [0.09, 0.22], [0.075, 0.40]], 9, S::BLACK_IRON);
    k.gut(&[(Vec3::new(m[0], 0.35, m[2]), 0.075), (Vec3::new(m[0], 1.4, m[2] + 0.07), 0.062), (Vec3::new(m[0], 2.4, m[2] + 0.03), 0.066), (Vec3::new(m[0], 2.86, m[2]), 0.080)], 8, bone);
    k.hose_still(&[[m[0] + 0.08, 0.3, m[2] + 0.06], [m[0] + 0.12, 1.4, m[2] + 0.13], [m[0] + 0.09, 2.7, m[2] + 0.08]], 0.030, S::HOSE);
    let jib = k.part("jib", [m[0], 2.90, m[2]], |k| {
        k.lathe([0.0, -0.05, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.12, 0.03], [0.12, 0.09], [0.07, 0.13]], 9, S::IRON);
        k.gut(&[(Vec3::new(0.0, 0.04, 0.0), 0.080), (Vec3::new(0.0, 0.30, -0.26), 0.058), (Vec3::new(0.0, 0.36, -0.70), 0.045), (Vec3::new(0.0, 0.22, -1.08), 0.038), (Vec3::new(0.0, 0.12, -JIB), 0.046)], 7, bone);
        k.gut(&[(Vec3::new(0.0, 0.12, 0.10), 0.012), (Vec3::new(0.0, 0.46, -0.40), 0.022), (Vec3::new(0.0, 0.24, -1.12), 0.010)], 5, S::SINEW);
        k.tube([-0.05, 0.08, -JIB], [0.05, 0.08, -JIB], 0.055, 9, S::STEEL);
    });
    let claw = k.on(jib, |k| k.part("claw", [0.0, -0.35, -JIB], |k| {
        k.lathe([0.0, 0.10, 0.0], [0.0, -1.0, 0.0], &[[0.02, 0.0], [0.06, 0.03], [0.13, 0.08], [0.15, 0.13], [0.09, 0.17]], 9, S::IRON);
        k.tube([0.0, 0.08, 0.0], [0.0, 0.16, 0.0], 0.018, 5, S::STEEL);
        k.tube([0.0, -0.06, 0.0], [0.0, -0.10, 0.0], 0.07, 7, S::RUBBER);
    }));
    k.on(claw, |k| for i in 0..3 {
        let deg = i as f32 * 120.0 + 60.0;
        let (sn, c) = deg.to_radians().sin_cos();
        k.part_r(TALON[i], [-sn * 0.13, -0.01, -c * 0.13], [0.0, deg, 0.0], |k| {
            k.tube([-0.03, 0.0, 0.0], [0.03, 0.0, 0.0], 0.024, 6, S::STEEL);
            k.gut(&[(Vec3::ZERO, 0.022), (Vec3::new(0.0, -0.06, -0.13), 0.022), (Vec3::new(0.0, -0.28, -0.14), 0.018), (Vec3::new(0.0, -0.42, -0.04), 0.012), (Vec3::new(0.0, -0.46, 0.03), 0.004)], 6, bone);
        });
    });
    k.chain("rope", (jib, [0.0, 0.03, -JIB]), (claw, [0.0, 0.15, 0.0]), 0.92, 0.026, S::STEEL);
}
const TALON: [&str; 3] = ["talon0", "talon1", "talon2"];

/// A lung, a chest with stops, and nine pipes that stand out from it like ribs from a breastbone. Three of them are no longer what they were.
fn organ(k: &mut Bench, s: &Spec, bone: crate::paint::Stuff, brass: crate::paint::Stuff) {
    let black = s.house == 1;
    let hide = S::HIDE.weave(crate::paint::Weave::Rings(5)).lit(if black { 0.55 } else { 0.9 });
    k.stand([0.0, 0.0, 2.05], [2.3, 0.16, 0.8], S::PLATE_DARK);
    k.part("lung", [0.0, 0.16, 2.05], |k| {
        for x in [-0.55f32, 0.55] { k.loft(&[([x, 0.0, 0.0], [0.80, 0.56], 2.6), ([x, 0.20, 0.0], [0.98, 0.66], 2.4), ([x, 0.48, 0.0], [0.90, 0.60], 2.4), ([x, 0.72, 0.0], [0.52, 0.42], 2.4)], [0.0, 1.0, 0.0], 10, hide); }
        k.both(|k| { k.gut(&[(Vec3::new(0.18, 0.70, -0.16), 0.05), (Vec3::new(0.60, 0.66, -0.34), 0.030), (Vec3::new(1.00, 0.34, -0.26), 0.026), (Vec3::new(0.94, 0.06, -0.10), 0.010)], 5, bone); });
    });
    k.loft(&[([0.0, 0.86, 2.05], [0.62, 0.44], 3.0), ([0.0, 1.02, 2.05], [1.30, 0.50], 3.0), ([0.0, 1.28, 2.05], [1.24, 0.46], 3.0), ([0.0, 1.42, 2.05], [0.60, 0.34], 2.6)], [0.0, 1.0, 0.0], 12, if black { S::PLATE_DARK } else { S::ENAMEL_RED });
    k.tube([0.0, 0.70, 2.05], [0.0, 0.92, 2.05], 0.14, 8, S::IRON);
    for i in 0..6 { let x = -0.40 + 0.16 * i as f32; k.tube([x, 1.14, 1.82], [x, 1.14, 1.74 + 0.03 * (i % 3) as f32], 0.022, 6, if i == 4 { S::RUBBER } else { S::SHELL }); }
    let pipe = if black { S::PLATE_DARK } else { S::COPPER_PIPE };
    for i in 0..9 {
        let a = (i as f32 - 4.0) * 12.6;
        let l = [2.75f32, 3.05, 3.30, 3.42, 3.36, 3.46, 3.10, 2.62, 2.80][i];
        let (sn, c) = a.to_radians().sin_cos();
        let at = |r: f32, out: f32| Vec3::new(sn * r + c * out, 1.26 + c * r - sn * out, 2.05 + 0.10 * (r / 3.4) + 0.05 * ((i % 2) as f32));
        // (one is bent, one has been tied up with a strap, one is somebody else's)
        let bent = if i == 1 { 0.22 } else { 0.0 };
        let m = if i == 6 { S::GULLET } else if i % 3 == 0 { brass } else { pipe };
        let r = 0.052 + 0.004 * (4.0 - (i as f32 - 4.0).abs());
        k.gut(&[(at(0.10, 0.0), r * 0.9), (at(0.60, 0.0), r * 1.15), (at(l * 0.55, bent * 0.4), r * 1.05), (at(l * 0.80, bent), r * 1.15), (at(l * 0.94, bent * 0.7), r * 1.3), (at(l, bent * 0.6), r * 1.75)], 8, m);
        for q in [0.32f32, 0.62] { let (p, d) = (at(l * q, bent * q), (at(l * q + 0.05, bent * q) - at(l * q, bent * q)).normalize()); k.tube((p - d * 0.03).into(), (p + d * 0.03).into(), r * 1.45, 8, if i == 7 && q > 0.5 { S::HIDE } else { bone }); }
        let (p, d) = (at(l + 0.005, bent * 0.6), Vec3::new(sn, c, 0.0));
        // the lid: it lies on the mouth, and lifts when that one sounds; its hinge is behind
        k.within(Affine3A::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, d), p), |k| { k.part(FLAP[i], [0.0, 0.0, r * 1.7], |k| { k.tube([0.0, 0.0, -r * 1.7], [0.0, 0.022, -r * 1.7], r * 1.85, 8, S::IRON); k.tube([-0.03, 0.01, 0.0], [0.03, 0.01, 0.0], 0.016, 5, S::STEEL); }); });
    }
}
const FLAP: [&str; 9] = ["flap0", "flap1", "flap2", "flap3", "flap4", "flap5", "flap6", "flap7", "flap8"];
/// How high each pipe is, in half notes. Those with something wrong are not quite where they ought to be.
const NOTE: [f32; 9] = [0.0, 1.7, 4.0, 5.0, 7.0, 9.0, 10.6, 12.0, 14.0];
/// What it plays: a waltz, a pipe to a beat, eight bars of it. (9: it takes breath.)
const TUNE: [u8; 24] = [0, 4, 4, 2, 5, 5, 4, 7, 7, 2, 4, 9, 1, 5, 5, 3, 6, 6, 4, 2, 1, 0, 0, 9];

/// Its parts, by number.
struct Round { table: Id, cup: [Id; 8], collar: [Id; 8], crown: Id, tool: [Id; 6], cock: Id, brush: [Id; 2], hair: [Id; 2], coil: Id, chart: Id, spot: usize, jaw: [Id; 2], stamp: Id, figure: [Id; 4], wheel: Id, pawl: Id, jib: Id, claw: Id, talon: [Id; 3], lung: Id, flap: [Id; 9], bulb: [usize; 4], setter: usize, at: Id, you: Id }
impl Round {
    fn of(rig: &Rig) -> Round {
        let b = |n: &str| rig.bone(n);
        let l = |n: &str| { let b = rig.bone(n); rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0) };
        Round {
            table: b("table"), cup: CUP.map(b), collar: COLLAR.map(b), crown: b("crown"), tool: TOOL.map(b), cock: b("cock"), brush: [b("brush.a"), b("brush.b")], hair: [b("hair.a"), b("hair.b")], coil: b("coil"), chart: b("chart"), spot: l("spot"),
            jaw: [b("jaw.a"), b("jaw.b")], stamp: b("stamp"), figure: FIGURE.map(b), wheel: b("wheel"), pawl: b("pawl"), jib: b("jib"), claw: b("claw"), talon: TALON.map(b), lung: b("lung"), flap: FLAP.map(b), bulb: BULB.map(l),
            setter: rig.arm("setter"), at: b("at.setter"), you: b("you"),
        }
    }
}
fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let r = Round::of(rig);
    let (c, sd) = (n.clock, n.seed as u64);
    let rest = |b: Id| Vec3::from(rig.bones[b as usize].rest.translation);
    p.slide(r.you, n.eyes.unwrap_or(Vec3::new(0.0, 1.55, -4.0)) - rest(r.you));
    let free = n.t.is_none();
    // ---- somebody is there: it takes them for a customer. It has no other way of knowing people. The bulbs run round, and the organ draws breath and begins
    let near = n.clocks.near;
    let u = if near >= 0.0 { near } else { (3.0 + near * 1.2).max(0.0) };
    let lit = soft(u / 0.30) * n.rate;
    let runs = (c * 3.4).floor() as i32;
    for (g, l) in r.bulb.into_iter().enumerate() {
        let low = 0.26 - if stir(c * 7.0, sd ^ (g as u64 + 3)) > 0.74 { 0.20 } else { 0.0 };
        let v = if (runs - g as i32).rem_euclid(4) == 0 { 1.0 } else { 0.16 };
        p.lamp[l] = low + (v - low) * lit;
    }
    // (the pressure rises by itself, and every so often one pipe has to say so)
    let w = (c / 8.3 + sd as f32 * 0.29).fract() * 8.3;
    let one = (crate::dice::mix((c / 8.3 + sd as f32 * 0.29).floor() as i64 as u64 ^ 71) % 9) as usize;
    let mut blown = 0.0f32;
    for (i, f) in r.flap.into_iter().enumerate() {
        let bump = |x: f32, long: f32| if x > 0.0 && x < long { soft(x / 0.07).min(soft((long - x) / 0.16)) } else { 0.0 };
        // (for whoever has come: all nine one after another, and then three of them together; and again after a while, if they stay)
        let v = if u < 2.6 { u } else { (u - 2.6).rem_euclid(7.0) - 4.2 };
        let run = bump(v - 0.22 - 0.095 * i as f32, 0.30).max(if matches!(i, 2 | 4 | 7) { bump(v - 1.25, 1.10) } else { 0.0 }) * lit;
        let sigh = if i == one { bump(w - 0.6, 0.55) } else { 0.0 };
        let open = run.max(sigh * (1.0 - lit)) * n.rate;
        blown = blown.max(open);
        p.turn(f, Vec3::X, 1.2 + 1.2 * stir(c * 5.0, sd ^ (i as u64 + 21)) + 52.0 * open);
    }
    let breath = (c * 1.15 + sd as f32).sin();
    p.grow[r.lung as usize] *= Vec3::new(1.0 + 0.020 * breath, 1.0 + 0.060 * breath - 0.16 * blown, 1.0 + 0.030 * breath - 0.03 * blown);
    // ---- everything that hangs, hangs loosely; one brush has never quite stopped
    for (i, b) in r.tool.into_iter().enumerate() { p.turn(b, Vec3::X, stir(c * 0.6, sd ^ (i as u64 + 41)) * 0.9); p.turn(b, Vec3::Z, stir(c * 0.5, sd ^ (i as u64 + 51)) * 0.9); }
    p.turn(r.hair[0], Vec3::Y, (n.run * 70.0).rem_euclid(360.0));
    p.turn(r.hair[1], Vec3::Y, -(n.run * 23.0).rem_euclid(360.0));
    p.turn(r.crown, Vec3::Z, stir(c * 0.4, sd ^ 61) * 0.35);
    p.turn(r.wheel, Vec3::Z, stir(c * 0.5, sd ^ 62) * 1.5 + 9.0 * lit * (c * 2.6).sin() * if free { 1.0 } else { 0.0 });
    if free {
        for b in &r.figure[1..] { p.grow[*b as usize] = Vec3::splat(GONE); }
        p.lamp[r.spot] = 0.05;
        p.turn(r.stamp, Vec3::X, 66.0);
    }
    // ---- the crane hangs over the way out, and its talons open and shut on nothing
    p.turn(r.jib, Vec3::Y, 8.0 + stir(c * 0.22, sd ^ 63) * 7.0);
    p.slide(r.claw, Vec3::Y * stir(c * 0.3, sd ^ 64) * 0.04);
    let snatch = soft((stir(c * 0.42, sd ^ 65) - 0.35) * 5.0);
    for (i, t) in r.talon.into_iter().enumerate() { p.turn(t, Vec3::X, 25.0 - 27.0 * snatch + stir(c * 0.9, sd ^ (i as u64 + 66)) * 5.0); }
    // ---- and the arm waits for the next one
    p.slide(r.at, Vec3::new(stir(c * 0.35, sd ^ 71) * 0.06, stir(c * 0.3, sd ^ 72) * 0.05, stir(c * 0.4, sd ^ 73) * 0.06));
    let (at, way) = (Spot::On(r.at, Vec3::ZERO), Way::DOWN);
    p.reach[r.setter] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: stir(c * 0.3, sd ^ 74) * 30.0, open: 0.62 + 0.28 * stir(c * 0.8, sd ^ 75), shake: Vec3::ZERO });
}

// ------------------------------------------------------------------------------------------------ a step

/// Who is where: at each place, which of those who are in it.
type Seats = [Option<u8>; 8];

/// Both lids of somebody.
fn lids(s: &mut Score, w: u8, t: f32, secs: f32, v: Option<f32>) {
    for e in 0..2 { s.lid(w, e, t, secs, v); }
}
fn speaks(s: &mut Score, w: u8, t: f32, secs: f32, loud: f32) {
    let mut q = t;
    while q < t + secs { let v = loud * s.dice.range(0.3, 1.0); s.lips(w, q, 0.08, Some(v)); q += s.dice.range(0.10, 0.19); }
    s.lips(w, t + secs, 0.1, Some(0.0));
    s.lips(w, t + secs + 0.12, 0.0, None);
}

impl Round {
    fn seat(&self, n: usize) -> Spot {
        Spot::On(self.cup[n], Vec3::new(0.0, NECK - TABLE, 0.0))
    }
    fn begins(&self, s: &mut Score, at: &Seats, j: &Job) {
        for b in [self.jib, self.claw, self.stamp] { s.mine(b); }
        for b in self.talon { s.mine(b); s.set(b, Dof::RX, 25.0); }
        s.set(self.jib, Dof::RY, 8.0);
        s.set(self.stamp, Dof::RX, 66.0);
        for b in &self.figure[1..] { s.set(*b, Dof::Size, -1.0); }
        s.lamp(self.spot, 0.0, 0.01, 0.05);
        s.rests(self.setter, Spot::On(self.at, Vec3::ZERO), Way::DOWN);
        for (n, w) in at.iter().enumerate() {
            let Some(w) = *w else { continue };
            if n == 0 { s.perch(w, 0.0, 0.0, Spot::at(IN), Quat::from_rotation_y(62f32.to_radians()), Ease::Line); } else { s.perch(w, 0.0, 0.0, self.seat(n), Quat::IDENTITY, Ease::Line); }
            s.fight(w, 0.0, 0.0, 0.40 + 0.5 * j.fight);
            s.sees(w, 0.0, self.eyes(at, n));
        }
    }
    /// What somebody at that place looks at who has nothing else to look at: whoever stands before it, as long as one can see them from there; or whoever is on before them.
    fn eyes(&self, at: &Seats, n: usize) -> Option<Spot> {
        match n { 0 => Some(Spot::at([0.4, 1.7, -0.6])), 3..=5 => Some(Spot::On(self.you, Vec3::ZERO)), 7 => Some(Spot::On(self.claw, Vec3::NEG_Y * 0.1)), _ => at.get(n + 1).copied().flatten().map(|w| Spot::Of(w, crate::body::J::Neck, Vec3::new(0.0, 0.2, 0.0))).or(Some(Spot::On(self.you, Vec3::ZERO))) }
    }
    /// The crane takes whoever has come round, lifts them over the rim and lets them down at the end of the chain. Says from when on the table may go.
    fn lifts_off(&self, s: &mut Score, at: &Seats, w: u8, m: &Hands, slips: bool) -> f32 {
        let q = |x: f32| m.secsish(x);
        let on = |y: f32| Spot::On(self.claw, Vec3::new(0.0, y, 0.0));
        let turn = Quat::from_rotation_y((way(7) - OVER[0]).to_radians());
        s.sees(w, 0.0, Some(Spot::On(self.claw, Vec3::NEG_Y * 0.1)));
        let t = s.go(self.jib, Dof::RY, 0.0, q(0.42), OVER[0], Ease::Snap);
        s.hum(0.0, q(0.42), "arm.on.mill.crane", Spot::On(self.jib, Vec3::ZERO), 0.35, 1.1);
        let mut t = s.go(self.claw, Dof::Y, t - 0.12, q(0.34), -0.75, Ease::Oil);
        let shuts = |s: &mut Score, t: f32, v: f32| { let mut e = t; for (i, b) in self.talon.into_iter().enumerate() { e = s.go(b, Dof::RX, t + 0.035 * i as f32, 0.14, v, if v < 10.0 { Ease::Hit } else { Ease::Out }); } e };
        if slips {
            // ---- it has them, and has them not: they fall back into the cup, from a hand's breadth
            t = shuts(s, t, 2.0);
            s.sound(t, "arm.mill.skull", on(-0.3), 0.6, 1.0);
            s.go(self.claw, Dof::Y, t, 0.30, -0.56, Ease::Oil);
            s.perch(w, t, 0.30, self.seat(7).off([0.0, 0.17, 0.0]), Quat::from_rotation_z(0.10), Ease::Oil);
            t += 0.34;
            shuts(s, t - 0.05, 20.0);
            s.sound(t, "arm.mill.slip", on(-0.3), 0.6, 0.9);
            s.perch(w, t, 0.18, self.seat(7), Quat::IDENTITY, Ease::Drop);
            s.sound(t + 0.18, "arm.mill.drop", self.seat(7), 0.6, 1.1);
            s.cue(t + 0.18, What::Hurt(0.25));
            lids(s, w, t + 0.16, 0.05, Some(0.1));
            lids(s, w, t + 0.5, 0.2, Some(1.15));
            t = s.go(self.claw, Dof::Y, t + 0.35, 0.22, -0.75, Ease::Hit);
        }
        t = shuts(s, t, -1.0);
        s.sound(t, "arm.mill.skull", on(-0.3), 0.7, 0.9);
        s.cue(t, What::Dread(0.4));
        s.perch(w, t, 0.10, on(-0.50), turn, Ease::Line);
        s.say(t - 0.1, Voice::Victim, "off");
        speaks(s, w, t - 0.1, 0.8, 0.5);
        // (whoever is behind them in the round sees it, and so does whoever is still to come)
        for n in [6usize, 5, 1] { if let Some(o) = at[n] { if s.dice.chance(0.75) { s.sees(o, t + 0.1, Some(Spot::Of(w, crate::body::J::Head, Vec3::ZERO))); } } }
        let up = s.go(self.claw, Dof::Y, t + 0.10, q(0.36), -0.22, Ease::Oil);
        let free = t + 0.10 + q(0.36) * 0.75;
        let over = s.go(self.jib, Dof::RY, up - 0.10, q(0.62), OVER[1], *s.dice.clone().pick(&[Ease::Soft, Ease::Snap, Ease::Oil]));
        s.sees(w, up, Some(Spot::On(self.you, Vec3::ZERO)));
        let down = s.go(self.claw, Dof::Y, over - 0.05, q(0.34), -0.70, Ease::Oil);
        // ---- in the chain's cup; and gone
        s.perch(w, down, 0.12, Spot::at(OUT), Quat::IDENTITY, Ease::Soft);
        s.sound(down + 0.05, "arm.mill.hook_home", Spot::at(OUT), 0.5, 1.1);
        shuts(s, down + 0.08, 32.0);
        s.sound(down - 0.25, "arm.mill.clip", Spot::at(OUT), 0.8, 1.0);
        s.deed(down + 0.20, Deed::Pass(0));
        let e = s.go(self.claw, Dof::Y, down + 0.20, 0.5, 0.0, Ease::Soft);
        shuts(s, e, 25.0);
        s.go(self.jib, Dof::RY, e - 0.2, 0.7, 8.0, Ease::Soft);
        free
    }
    /// The arm fetches whoever waits, and sets them on; sometimes the wrong way round, and then they are turned by the crown of their head. Says from when on the table may go.
    fn sets_on(&self, s: &mut Score, rig: &Rig, w: u8, m: &Hands, wrong: bool) -> f32 {
        let q = |x: f32| m.secsish(x);
        let mut h = s.hand(self.setter);
        let l3 = rig.arms[self.setter].l3;
        let top = 0.36;
        let held = |k: f32| Spot::On(rig.arms[self.setter].tool, Vec3::new(0.0, -l3 - top + k, 0.0));
        let crown = |p: P3, up: f32| Spot::at([p[0], p[1] + top + up, p[2]]);
        let there = [MID[0], NECK, MID[2] + R];
        s.sees(w, 0.0, Some(Spot::On(rig.arms[self.setter].tool, Vec3::ZERO)));
        s.open(&h, 1.0, 0.18, Ease::Out);
        s.to(&mut h, crown(IN, 0.0), q(0.34), *s.dice.clone().pick(&[Ease::Oil, Ease::Snap, Ease::Hit]));
        s.open(&h, 0.10, 0.12, Ease::Hit);
        s.sound(h.t + 0.08, "arm.mill.skull", crown(IN, 0.0), 0.6, 1.05);
        s.wait(&mut h, 0.13);
        let turn = Quat::from_rotation_y((110.0 + if wrong { 180.0 } else { 0.0f32 }).to_radians());
        s.perch(w, h.t, 0.10, held(0.0), turn, Ease::Line);
        s.over(&mut h, crown(there, 0.10), q(0.86), *s.dice.clone().pick(&[Ease::Soft, Ease::Oil, Ease::Snap]), [0.0, 0.42, 0.0]);
        s.say(h.t - 0.5, Voice::Victim, "set");
        s.to(&mut h, crown(there, 0.0), q(0.18), Ease::Hit);
        s.sound(h.t, "arm.mill.set", self.seat(0), 0.6, 1.1);
        let back = if wrong { Quat::from_rotation_y(PI) } else { Quat::IDENTITY };
        s.perch(w, h.t, 0.06, self.seat(0), back, Ease::Line);
        s.cue(h.t, What::Hurt(0.05));
        if wrong {
            // (it has a look; it does not say anything; and round they go)
            s.wait(&mut h, 0.30);
            s.roll(&h, 180.0, 0.42, Ease::Snap);
            s.perch(w, h.t, 0.42, self.seat(0), Quat::IDENTITY, Ease::Snap);
            s.sound(h.t + 0.1, "arm.mill.ratchet", self.seat(0), 0.4, 1.3);
            s.wait(&mut h, 0.44);
        }
        s.open(&h, 1.0, 0.12, Ease::Out);
        s.wait(&mut h, 0.06);
        s.to(&mut h, crown(there, 0.34), q(0.24), Ease::Out);
        let free = h.t - 0.02;
        // (a pat on the head; nobody has asked it to)
        if m.cruel > 0.45 && s.dice.chance(0.5) { s.open(&h, 0.0, 0.12, Ease::Snap); s.to(&mut h, crown(there, 0.44), 0.10, Ease::Soft); }
        s.roll(&h, 0.0, 0.5, Ease::Soft);
        s.over(&mut h, Spot::On(self.at, Vec3::ZERO), 0.9, Ease::Soft, [0.0, 0.35, 0.0]);
        s.open(&h, 0.62, 0.3, Ease::Soft);
        free
    }
    /// The pin catches a tooth and shoves the table on, by an eighth; or it slips off half way. Everybody's head is left behind a little, and comes after. Says when it stands.
    fn shoves(&self, s: &mut Score, at: &Seats, t: f32, secs: f32, e: Ease, j: &Job, note: bool) -> f32 {
        let q = s.go(self.table, Dof::RY, t, secs, 45.0, e);
        s.go(self.pawl, Dof::RY, t, secs, 45.0, e);
        s.go(self.pawl, Dof::Y, q + 0.05, 0.12, -0.05, Ease::Soft);
        s.go(self.pawl, Dof::RY, q + 0.2, 1.0, 0.0, Ease::Oil);
        s.go(self.pawl, Dof::Y, q + 1.2, 0.12, 0.0, Ease::Soft);
        s.go(self.wheel, Dof::RZ, (t - 0.35).max(0.0), secs + 0.9, -360.0, Ease::Oil);
        s.sound(t, "arm.mill.pin", Spot::On(self.pawl, Vec3::new(0.0, 0.8, -1.7)), 0.6, 1.0);
        s.sound(q - 0.04, "arm.mill.index", Spot::On(self.table, Vec3::Y), 0.8, s.dice.clone().range(0.96, 1.04));
        s.fx(t, 0.5, Fx::Steam, Spot::at([1.75, 0.45, -1.2]), [0.5, 0.6, -0.7], 0.6);
        s.cue(q, What::Jolt(0.05));
        s.go(self.lung, Dof::Size, t - 0.1, 0.25, -0.10, Ease::Out);
        s.go(self.lung, Dof::Size, t + 0.3, 1.2, 0.0, Ease::Soft);
        if note { let i = TUNE[(j.kind as usize * 3) % 24] as usize; if i < 9 { self.blows(s, i, t + 0.1, 0.45, 0.5); } }
        // (a finger's breadth too far, and back)
        s.go(self.table, Dof::RY, q, 0.10, 44.1, Ease::Out);
        s.go(self.table, Dof::RY, q + 0.10, 0.20, 45.0, Ease::Soft);
        for (n, w) in at.iter().enumerate() {
            let Some(w) = *w else { continue };
            if n == 7 { continue; }
            let k = s.dice.range(0.7, 1.4);
            let z = |deg: f32, up: f32| Quat::from_rotation_y((deg * k).to_radians()) * Quat::from_rotation_z((up * k).to_radians());
            s.perch(w, t, secs * 0.35, self.seat(n), z(-7.0, -3.0), Ease::Soft);
            s.perch(w, t + secs * 0.7, secs * 0.35, self.seat(n), z(5.0, 3.0), Ease::Soft);
            s.perch(w, q + 0.02, 0.30, self.seat(n), Quat::IDENTITY, Ease::Snap);
            // whoever comes past looks at whoever stands there, for exactly as long as it takes
            if (2..=4).contains(&n) { s.sees(w, t, Some(Spot::On(self.you, Vec3::ZERO))); }
        }
        q + 0.12
    }
    /// A pipe sounds.
    fn blows(&self, s: &mut Score, i: usize, t: f32, long: f32, loud: f32) {
        let f = self.flap[i];
        s.go(f, Dof::RX, t, 0.07, 54.0, Ease::Out);
        s.go(f, Dof::RX, t + long, 0.16, 0.0, Ease::Hit);
        s.sound(t, "arm.mill.reed", Spot::On(f, Vec3::ZERO), loud, 2f32.powf((NOTE[i] - 7.0) / 12.0));
        s.fx(t, long, Fx::Steam, Spot::On(f, Vec3::NEG_Z * 0.1), [0.0, 1.0, -0.3], 0.35 * loud);
    }
    /// A tool goes down so far, or up again.
    fn sinks(&self, s: &mut Score, n: usize, t: f32, secs: f32, by: f32) -> f32 {
        let e = *s.dice.pick(&[Ease::Oil, Ease::Oil, Ease::Snap, Ease::Hit]);
        if by > 0.0 { s.sound(t + secs, "arm.mill.stroke", Spot::On(self.tool[n - 1], Vec3::ZERO), 0.35, 0.95 + 0.05 * n as f32); }
        s.go(self.tool[n - 1], Dof::Y, t, secs, -by, if by > 0.0 { e } else { Ease::Oil })
    }

    // ---- the first: water. Hot or cold as it comes; and now and then the cock sticks, and it goes on running in somebody's eyes
    fn water(&self, s: &mut Score, t: f32, long: f32, w: Option<u8>, hot: f32, stuck: Option<f32>) -> f32 {
        let q = self.sinks(s, 1, t, 0.32, 0.38);
        let rose = Spot::On(self.tool[0], Vec3::new(0.0, -0.93, -0.18));
        s.go(self.cock, Dof::RZ, q - 0.1, 0.2, 140.0, Ease::Snap);
        s.sound(q - 0.05, "arm.mill.rose", rose, 0.6, 1.0);
        let end = q + long;
        let runs = end + stuck.unwrap_or(0.0);
        s.fx(q, runs - q, Fx::Water, rose, [0.0, -0.9, 0.42], 2.6);
        s.fx(q, runs - q, Fx::Water, rose.off([-0.06, 0.0, 0.02]), [-0.12, -0.95, 0.34], 2.0);
        s.fx(q + 0.05, runs - q, Fx::Water, rose.off([0.06, 0.0, 0.02]), [0.12, -0.95, 0.30], 2.0);
        if hot > 0.1 { s.fx(q + 0.1, runs - q, Fx::Steam, rose.off([0.0, -0.3, 0.1]), [0.0, 0.7, -0.5], 0.5 + hot); }
        if let Some(w) = w {
            s.sees(w, t, Some(rose));
            lids(s, w, q + 0.02, 0.10, Some(0.06));
            s.perch(w, q, 0.18, self.seat(0), Quat::from_rotation_x(-0.16) * Quat::from_rotation_z(0.05), Ease::Out);
            // (it does what one does when water runs into one's mouth)
            s.lips(w, q + 0.15, 0.08, Some(0.5));
            s.lips(w, q + 0.5, 0.10, Some(0.0));
            s.lips(w, q + 0.62, 0.0, None);
            if s.dice.chance(0.6) { s.say(q + 0.5, Voice::Victim, "water"); }
            s.cue(q + 0.1, What::Hurt(if hot > 0.1 { 0.20 } else { 0.08 }));
            let mut u = q + 0.4;
            while u < runs - 0.3 { let a = s.dice.range(-0.10, 0.10); s.perch(w, u, 0.22, self.seat(0), Quat::from_rotation_x(-0.10) * Quat::from_rotation_y(a), Ease::Soft); if s.dice.chance(0.3) { lids(s, w, u, 0.08, Some(0.35)); lids(s, w, u + 0.14, 0.05, Some(0.05)); } u += s.dice.range(0.25, 0.45); }
            s.perch(w, runs, 0.35, self.seat(0), Quat::IDENTITY, Ease::Soft);
            // it runs out of the hair for a while
            s.fx(runs + 0.1, 1.2, Fx::Water, Spot::Of(w, crate::body::J::Face, Vec3::new(0.05, -0.12, 0.0)), [0.0, -1.0, 0.0], 0.12);
            lids(s, w, runs + 0.25, 0.12, Some(0.5));
            lids(s, w, runs + 0.45, 0.06, Some(0.1));
            lids(s, w, runs + 0.60, 0.18, Some(1.0));
            lids(s, w, runs + 0.85, 0.0, None);
        }
        if s.dice.chance(0.6) { let one = (runs - q) / 4.0; for i in 0..4 { s.go(self.tool[0], Dof::RY, q + one * i as f32, one, [16.0, -16.0, 12.0, 0.0][i], Ease::Soft); } }
        if stuck.is_none() { s.go(self.cock, Dof::RZ, end - 0.12, 0.15, 0.0, Ease::Hit); }
        self.sinks(s, 1, end, 0.34, 0.0);
        runs + 0.4
    }
    // ---- the second: two brushes. There is always one hair too long for them
    fn brushes(&self, s: &mut Score, t: f32, long: f32, w: Option<u8>, caught: bool) -> f32 {
        let q = self.sinks(s, 2, t, 0.34, 0.75);
        for (i, h) in self.hair.into_iter().enumerate() { let d = if i == 0 { 1.0 } else { -1.0 }; s.spin(h, Vec3::Y, t + 0.1, 0.3, 2.4 * d); }
        for (i, b) in self.brush.into_iter().enumerate() { s.go(b, Dof::X, q, 0.16, if i == 0 { -0.115 } else { 0.115 }, Ease::Hit); }
        let strokes = s.dice.int(0, 3);
        if strokes > 0 && !caught { let one = long / (strokes * 2) as f32; for i in 0..strokes * 2 { s.go(self.tool[1], Dof::Y, q + one * i as f32, one, -0.75 + if i % 2 == 0 { 0.13 } else { 0.0 }, Ease::Soft); } }
        let spot = Spot::On(self.tool[1], Vec3::new(0.0, -1.0, -0.05));
        s.sound(q, "arm.mill.brush", spot, 0.6, 1.0);
        s.hum(q, long, "arm.on.mill.rollers", spot, 0.35, 1.2);
        let end = q + long;
        if let Some(w) = w {
            s.sees(w, t, Some(Spot::On(self.brush[0], Vec3::NEG_Y * 0.4)));
            lids(s, w, q, 0.10, Some(0.30));
            s.lips(w, q, 0.1, Some(0.22));
            s.fx(q + 0.05, long, Fx::Water, spot, [0.4, 0.2, -1.0], 0.25);
            if s.dice.chance(0.6) { s.say(q + 0.3, Voice::Victim, "brush"); }
            let mut u = q;
            let mut d = 1.0;
            while u < end - 0.12 { let a = s.dice.range(0.04, 0.09) * d; s.perch(w, u, 0.10, self.seat(1).off([a * 0.10, 0.0, 0.0]), Quat::from_rotation_z(a), Ease::Soft); d = -d; u += s.dice.range(0.09, 0.14); }
            if caught {
                // ---- it has wound itself into the hair: up they go with it, on one side; it groans; it thinks better of it, and lets go with a jerk
                for h in self.hair { s.spin(h, Vec3::Y, end - 0.1, 0.05, 0.0); }
                s.sound(end - 0.08, "arm.mill.groan", spot, 0.5, 1.3);
                s.perch(w, end - 0.10, 0.12, self.seat(1).off([0.03, 0.045, 0.0]), Quat::from_rotation_z(-0.26), Ease::Out);
                lids(s, w, end - 0.1, 0.08, Some(1.2));
                s.cue(end, What::Hurt(0.35));
                s.lips(w, end, 0.08, Some(0.7));
                for h in self.hair { s.spin(h, Vec3::Y, end + 0.55, 0.12, -0.8); }
                s.sound(end + 0.75, "arm.mill.tear", spot, 0.35, 1.6);
                s.fx(end + 0.75, 0.15, Fx::Dust, spot, [0.0, 0.3, -1.0], 0.5);
                s.perch(w, end + 0.75, 0.28, self.seat(1), Quat::IDENTITY, Ease::Hit);
            } else { s.perch(w, end, 0.18, self.seat(1), Quat::IDENTITY, Ease::Soft); }
            let e = end + if caught { 0.9 } else { 0.05 };
            s.lips(w, e, 0.15, Some(0.0));
            s.lips(w, e + 0.2, 0.0, None);
            lids(s, w, e, 0.15, Some(1.0));
            lids(s, w, e + 0.25, 0.0, None);
        }
        let end = end + if caught { 0.85 } else { 0.0 };
        for b in self.brush { s.go(b, Dof::X, end, 0.18, 0.0, Ease::Out); }
        for h in self.hair { s.spin(h, Vec3::Y, end + 0.1, 0.8, 0.0); }
        self.sinks(s, 2, end + 0.12, 0.40, 0.0)
    }
    // ---- the third: hot air, out of a horn that once played
    fn air(&self, s: &mut Score, t: f32, long: f32, w: Option<u8>) -> f32 {
        let q = self.sinks(s, 3, t, 0.30, 0.44);
        if s.dice.chance(0.6) { let x = s.dice.sign() * s.dice.range(14.0, 26.0); s.go(self.tool[2], Dof::RY, q - 0.2, 0.3, x, Ease::Soft); s.go(self.tool[2], Dof::RY, q + long * 0.3, long * 0.5, -x, Ease::Soft); s.go(self.tool[2], Dof::RY, q + long, 0.3, 0.0, Ease::Soft); }
        s.go(self.coil, Dof::Heat, t, 0.5, 0.85, Ease::Soft);
        s.go(self.coil, Dof::Heat, q + long, 1.6, 0.0, Ease::Soft);
        let mouth = Spot::On(self.tool[2], Vec3::new(0.0, -0.76, -0.12));
        s.hum_to(q, long, "arm.on.mill.fan", mouth, [0.5, 0.35], [0.9, 1.15]);
        s.fx(q, long, Fx::Steam, mouth, [0.0, -0.8, 0.55], 0.55);
        if s.dice.chance(0.4) { s.fx(q + 0.1, long * 0.6, Fx::Embers, mouth, [0.0, -0.8, 0.6], 0.5); }
        if let Some(w) = w {
            s.sees(w, t, Some(mouth));
            lids(s, w, q, 0.12, Some(0.22));
            s.perch(w, q, 0.22, self.seat(2), Quat::from_rotation_x(0.12), Ease::Out);
            let mut u = q + 0.2;
            while u < q + long - 0.15 { let (a, b) = (s.dice.range(-0.035, 0.035), s.dice.range(0.08, 0.15)); s.perch(w, u, 0.12, self.seat(2), Quat::from_rotation_x(b) * Quat::from_rotation_z(a), Ease::Soft); u += 0.13; }
            s.perch(w, q + long, 0.30, self.seat(2), Quat::IDENTITY, Ease::Soft);
            s.fx(q + 0.2, long, Fx::Dust, Spot::Of(w, crate::body::J::Head, Vec3::new(0.0, 0.1, 0.12)), [0.0, 0.3, 1.0], 0.25);
            if s.dice.chance(0.5) { s.say(q + 0.4, Voice::Victim, "air"); }
            s.cue(q + 0.2, What::Hurt(0.12));
            lids(s, w, q + long, 0.15, Some(0.7));
            lids(s, w, q + long + 0.2, 0.07, Some(0.1));
            lids(s, w, q + long + 0.32, 0.12, Some(1.0));
            lids(s, w, q + long + 0.5, 0.0, None);
        }
        self.sinks(s, 3, q + long, 0.36, 0.0)
    }
    // ---- the fourth: a chart comes down, a hook lifts one lid, a lamp looks in
    fn chart(&self, s: &mut Score, t: f32, long: f32, w: Option<u8>, twice: bool) -> f32 {
        let e = *s.dice.pick(&[Ease::Drop, Ease::Oil, Ease::Snap]);
        s.go(self.chart, Dof::Y, t, 0.40, -0.72, e);
        s.sound(t + 0.38, "arm.mill.flapdown", Spot::On(self.chart, Vec3::NEG_Y * 0.3), 0.5, 1.0);
        let q = self.sinks(s, 4, t + 0.25, 0.34, 0.46);
        s.lamp(self.spot, q - 0.1, 0.05, 1.0);
        let board = Spot::On(self.chart, Vec3::new(0.0, -0.30, 0.0));
        let mut end = q + long;
        if let Some(w) = w {
            s.sees(w, t + 0.2, Some(board));
            s.sound(q, "arm.mill.eye", Spot::Of(w, crate::body::J::Face, Vec3::ZERO), 0.4, 1.0);
            s.lid(w, 0, q, 0.18, Some(1.2));
            s.lid(w, 1, q, 0.18, Some(0.62));
            s.cue(q, What::Hurt(0.08));
            s.deed(q + 0.15, Deed::Ask);
            s.say(q + 0.35, Voice::Victim, "chart");
            speaks(s, w, q + 0.35, 0.7, 0.5);
            if twice { s.sound(q + 1.2, "arm.mill.tap", board, 0.4, 1.2); speaks(s, w, q + 1.5, 0.5, 0.35); end += 0.9; }
            s.lid(w, 0, end, 0.08, Some(0.05));
            s.lid(w, 1, end, 0.08, Some(0.05));
            lids(s, w, end + 0.2, 0.15, Some(1.0));
            lids(s, w, end + 0.45, 0.0, None);
        }
        s.lamp(self.spot, end, 0.05, 0.05);
        self.sinks(s, 4, end, 0.32, 0.0);
        s.go(self.chart, Dof::Y, end + 0.15, 0.45, 0.0, Ease::Oil)
    }
    // ---- the fifth: a hoop over the head, down to the neck; three teeth of a ratchet, or one more
    fn ring(&self, s: &mut Score, t: f32, long: f32, w: Option<u8>, more: bool) -> f32 {
        let q = self.sinks(s, 5, t, 0.52, 0.89);
        let hoop = Spot::On(self.tool[4], Vec3::NEG_Y * 1.2);
        if let Some(w) = w {
            // (they watch it come down past their eyes)
            s.sees(w, t, Some(Spot::On(self.tool[4], Vec3::new(0.0, -1.2, -0.33))));
            lids(s, w, t + 0.2, 0.15, Some(1.1));
            s.cue(t + 0.3, What::Dread(0.2));
        }
        for (i, b) in self.jaw.into_iter().enumerate() { s.go(b, Dof::X, q, 0.12, if i == 0 { -0.125 } else { 0.125 }, Ease::Hit); }
        s.sound(q + 0.1, "arm.mill.clamp", hoop, 0.6, 1.1);
        let teeth = if more { 4 } else { 3 };
        let one = (long / teeth as f32).max(0.26);
        let mut u = q + 0.18;
        for i in 0..teeth {
            let deg = if i == 3 { 52.0 } else { 15.0 * (i + 1) as f32 };
            s.go(self.tool[4], Dof::RY, u, 0.10, deg, Ease::Hit);
            s.go(self.collar[4], Dof::RY, u, 0.10, deg, Ease::Hit);
            s.sound(u + 0.08, "arm.mill.ratchet", hoop, 0.55 + 0.1 * i as f32, 1.0 - 0.06 * i as f32);
            if let Some(w) = w {
                s.perch(w, u, 0.10, self.seat(4).off([0.0, -0.004 * i as f32, 0.0]), Quat::from_rotation_y(0.09), Ease::Hit);
                s.perch(w, u + 0.12, 0.12, self.seat(4), Quat::IDENTITY, Ease::Soft);
                s.cue(u + 0.08, What::Hurt(0.08 + 0.09 * i as f32));
                if i == 1 { s.say(u, Voice::Victim, "ring"); }
                if i + 1 == teeth { lids(s, w, u, 0.08, Some(0.12)); s.lips(w, u, 0.08, Some(0.45)); s.lips(w, u + 0.5, 0.2, Some(0.0)); s.lips(w, u + 0.75, 0.0, None); lids(s, w, u + 0.45, 0.2, Some(1.0)); lids(s, w, u + 0.8, 0.0, None); }
            }
            u += one * s.dice.range(0.8, 1.25);
        }
        // (one too many is let back)
        if more { s.go(self.collar[4], Dof::RY, u + 0.1, 0.2, 45.0, Ease::Soft); s.go(self.tool[4], Dof::RY, u + 0.1, 0.2, 45.0, Ease::Soft); u += 0.3; }
        for b in self.jaw { s.go(b, Dof::X, u, 0.14, 0.0, Ease::Out); }
        let e = self.sinks(s, 5, u + 0.12, 0.50, 0.0);
        s.go(self.tool[4], Dof::RY, e - 0.2, 0.5, 0.0, Ease::Soft);
        e
    }
    // ---- the sixth: what they come to, on the forehead
    fn price(&self, s: &mut Score, t: f32, long: f32, w: Option<u8>, again: bool) -> f32 {
        let q = self.sinks(s, 6, t, 0.32, 0.42);
        let i = 1 + s.dice.below(3);
        let shows = |s: &mut Score, t: f32, off: Id, on: Id| { s.go(off, Dof::Size, t, 0.02, -1.0, Ease::Line); s.go(on, Dof::Size, t, 0.02, 0.0, Ease::Line); s.set(on, Dof::RX, 80.0); s.go(on, Dof::RX, t, 0.18, 0.0, Ease::Hit); s.sound(t, "arm.mill.points", Spot::On(on, Vec3::ZERO), 0.45, 1.1); };
        shows(s, q - 0.15, self.figure[0], self.figure[i]);
        let brow = Spot::On(self.stamp, Vec3::new(0.0, -0.45, 0.10));
        if let Some(w) = w { s.sees(w, t, Some(Spot::On(self.stamp, Vec3::NEG_Y * 0.4))); s.cue(q, What::Dread(0.15)); }
        let mut u = q + (long * 0.45).max(0.25);
        let mut last = i;
        for g in 0..if again { 2 } else { 1 } {
            if g == 1 { let o = 1 + (i % 3); shows(s, u - 0.2, self.figure[last], self.figure[o]); last = o; }
            // (it draws back first)
            s.go(self.stamp, Dof::RX, u - 0.2, 0.18, 78.0, Ease::Soft);
            let e = s.go(self.stamp, Dof::RX, u, 0.13, 0.0, Ease::Hit);
            s.sound(e - 0.02, "arm.mill.stampdown", brow, 0.75, 1.1 - 0.1 * g as f32);
            s.cue(e, What::Jolt(0.05));
            if let Some(w) = w {
                s.perch(w, e - 0.03, 0.06, self.seat(5).off([0.0, 0.0, 0.012]), Quat::from_rotation_x(0.13), Ease::Out);
                s.perch(w, e + 0.05, 0.40, self.seat(5), Quat::IDENTITY, Ease::Soft);
                lids(s, w, e - 0.05, 0.03, Some(0.0));
                lids(s, w, e + 0.30, 0.16, Some(1.0));
                s.cue(e, What::Hurt(0.18));
                if g == 0 { s.deed(e, Deed::Stamp); s.say(e + 0.4, Voice::Victim, "price"); speaks(s, w, e + 0.4, 0.5, 0.4); }
            }
            s.go(self.stamp, Dof::RX, e + 0.08, 0.30, 66.0, Ease::Soft);
            u = e + 0.9;
        }
        let end = u - 0.5;
        if let Some(w) = w { lids(s, w, end + 0.3, 0.0, None); }
        shows(s, end + 0.1, self.figure[last], self.figure[0]);
        self.sinks(s, 6, end, 0.34, 0.0)
    }
}

/// Something that goes otherwise than it ought to; at most one of them in a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Odd { No, Misses, Sticks, Hair, Faces, Twice, Slips, Wrong, Again, Bursts, More }

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let r = Round::of(rig);
    // (whoever only asks what it does with one gets to see how one is set on)
    let many = if j.many == 0 && j.has != 0 { 1u32 << (j.place % 8) } else { j.many };
    let mut at: Seats = [None; 8];
    let mut n = 0;
    for (p, q) in at.iter_mut().enumerate() { if many >> p & 1 == 1 { *q = Some(n); n += 1; } }
    r.begins(&mut s, &at, j);
    // hot or cold: as the boiler is just now, and that changes slowly
    let hot = stir(j.kind as f32 * 0.23, 4099);
    match j.option { 1 => rinses(&mut s, rig, &r, j, &at, hot), 3 => again(&mut s, rig, &r, j, &at), _ => goes_on(&mut s, rig, &r, j, &at, hot) }
    // it ends on a beat
    let e = (s.long / BEAT).ceil() * BEAT;
    s.end(e);
    s.done()
}

/// One step of the whole of it; or (`express`) one in which everybody gets the next tool as well, for the crown turns round after them.
fn goes_on(s: &mut Score, rig: &Rig, r: &Round, j: &Job, at: &Seats, hot: f32) {
    let c = j.cruel;
    let express = j.option == 2;
    let m = Hands::new(c, 0.3, if express { 1.8 } else { 1.55 - 0.45 * c });
    let odd = {
        let is = |n: usize| at[n].is_some();
        let w = |ok: bool, v: f32| if ok { v } else { 0.0 };
        const ODD: [Odd; 11] = [Odd::No, Odd::Misses, Odd::Sticks, Odd::Hair, Odd::Faces, Odd::Twice, Odd::Slips, Odd::Wrong, Odd::Again, Odd::Bursts, Odd::More];
        let one = [if express { 1.0 } else { 2.2 - 1.4 * c }, 1.0, w(is(0), 0.9), w(is(1), 1.0), w(is(2) && is(3) && !express, 2.0), w(is(3), 0.6), w(is(7), 1.2), w(is(0), 0.9), w(is(5), 0.7), 0.5, w(is(4), 0.3 + c)];
        ODD[s.dice.weighted(&one)]
    };
    // ---- one is lifted off, one is set on
    let mut t = 0.30;
    if let Some(w) = at[7] { t = f32::max(t, r.lifts_off(s, at, w, &m, odd == Odd::Slips)); }
    if let Some(w) = at[0] { t = f32::max(t, r.sets_on(s, rig, w, &m, odd == Odd::Wrong)); }
    // they ask each other meanwhile what the next one is
    if let (Some(a), Some(b)) = (at[0], at[1]) { if s.dice.chance(0.4) { s.say(0.2, Voice::Victim, "asks"); s.sees(b, 0.3, Some(Spot::Of(a, crate::body::J::Head, Vec3::ZERO))); s.say(1.1, Voice::Victim, "tells"); speaks(s, b, 1.1, 0.7, 0.4); } }
    // ---- the table goes: the shove ends on a beat
    let secs = if express { 0.48 } else { s.dice.range(0.60, 0.80) };
    let mut stands = (((t + secs) / BEAT).ceil() * BEAT).max(if express { t + secs } else { 0.0 });
    if express { stands = t + secs; }
    let e = *s.dice.pick(&[Ease::Snap, Ease::Snap, Ease::Hit, Ease::Oil, Ease::Notch(2), Ease::Notch(4)]);
    let work = if express { 0.42 } else { s.dice.range(0.95, 1.35) + 1.0 * c };
    if odd == Odd::Misses {
        // ---- the pin slips off half way. The tools do not know that, and come down between two of them
        let t = stands - secs;
        s.go(r.table, Dof::RY, t, secs * 0.6, 23.0, Ease::Out);
        s.go(r.pawl, Dof::RY, t, secs * 0.6, 24.0, Ease::Out);
        s.go(r.pawl, Dof::RY, t + secs * 0.6, 0.2, 45.0, Ease::Drop);
        s.sound(t, "arm.mill.pin", Spot::On(r.pawl, Vec3::new(0.0, 0.8, -1.7)), 0.6, 1.0);
        s.sound(t + secs * 0.6, "arm.mill.slip", Spot::On(r.pawl, Vec3::new(0.0, 0.8, -1.7)), 0.8, 0.7);
        s.go(r.table, Dof::RY, t + secs * 0.6, 0.5, 21.0, Ease::Snap);
        let d = t + secs * 0.6 + 0.35;
        for (n, by) in [(1usize, 0.30f32), (2, 0.60), (3, 0.36), (4, 0.36), (5, 0.62), (6, 0.34)] { let late = 0.03 * n as f32; r.sinks(s, n, d + late, 0.26, by); r.sinks(s, n, d + late + 0.7, 0.34, 0.0); }
        s.sound(d + 0.3, "arm.mill.clang", Spot::at([0.0, 2.2, -1.5]), 0.6, 1.0);
        s.cue(d + 0.3, What::Jolt(0.10));
        for n in 1..7 { if let Some(w) = at[n - 1] { let x = if n % 2 == 0 { 0.10 } else { -0.10 }; lids(s, w, d + 0.25, 0.05, Some(0.0)); lids(s, w, d + 0.6, 0.2, Some(1.2)); lids(s, w, d + 1.3, 0.0, None); s.perch(w, d + 0.22, 0.12, r.seat(n - 1), Quat::from_rotation_z(x), Ease::Snap); s.perch(w, d + 0.8, 0.4, r.seat(n - 1), Quat::IDENTITY, Ease::Soft); s.sees(w, d + 0.6, Some(Spot::On(r.tool[n - 1], Vec3::NEG_Y * 0.8))); } }
        s.go(r.pawl, Dof::RY, d + 0.2, 0.7, 20.0, Ease::Oil);
        stands = ((d + 1.4) / BEAT).ceil() * BEAT;
        stands = r.shoves(s, at, stands - 0.4, 0.4, Ease::Hit, j, false);
    } else { stands = r.shoves(s, at, stands - secs, secs, e, j, !express || s.dice.clone().chance(0.4)); }
    // ---- and down they come, on whoever is under them now: all of them at once; or one after another, the way it goes round or against it; or every other one first
    let mut late = [0.0f32; 7];
    let wave = if express { 0 } else { s.dice.weighted(&[1.0, 1.0, 0.8, 1.0]) };
    let step = s.dice.range(0.16, 0.30);
    for (n, l) in late.iter_mut().enumerate().skip(1) { *l = s.dice.range(0.0, 0.14) + match wave { 1 => step * (n - 1) as f32, 2 => step * (6 - n) as f32, 3 => step * 3.0 * (n % 2) as f32, _ => 0.0 }; }
    // (the jolt has left most of them looking somewhere else; a spring in the cup, or the tool, puts that right)
    let mut askew = [0.0f32; 7];
    for n in 1..7 { if at[n - 1].is_some() && !express && s.dice.chance(0.7) { askew[n] = s.dice.sign() * s.dice.range(12.0, 38.0); } }
    if odd == Odd::Faces {
        // ---- two cups have swung round with the jolt, and there they are, face to face, for as long as nobody notices
        let (a, b) = (at[2].unwrap_or(0), at[3].unwrap_or(0));
        for (n, deg) in [(2usize, 112.5f32), (3, -112.5)] { s.go(r.cup[n], Dof::RY, stands - 0.15, 0.7, deg, Ease::Snap); }
        s.sees(a, stands, Some(Spot::Of(b, crate::body::J::Head, Vec3::ZERO)));
        s.sees(b, stands, Some(Spot::Of(a, crate::body::J::Head, Vec3::ZERO)));
        s.say(stands + 0.6, Voice::Victim, "face");
        speaks(s, a, stands + 0.6, 0.8, 0.4);
        s.say(stands + 1.6, Voice::Victim, "back");
        speaks(s, b, stands + 1.6, 0.7, 0.4);
        let long = 2.3 + 0.8 * c;
        for n in [2usize, 3] { let l = s.dice.range(0.0, 0.25); s.go(r.cup[n], Dof::RY, stands + long + l, 0.32, 0.0, Ease::Hit); s.sound(stands + long + l + 0.28, "arm.mill.latch", r.seat(n), 0.5, 1.2); }
        late[3] = long + 0.35;
        late[4] = long + 0.45;
        (askew[3], askew[4]) = (0.0, 0.0);
    }
    for n in 1..7 { if askew[n] != 0.0 { s.go(r.cup[n - 1], Dof::RY, stands - 0.22, 0.45, askew[n], Ease::Snap); s.go(r.cup[n - 1], Dof::RY, stands + late[n] + 0.10, 0.18, 0.0, Ease::Hit); } }
    let w = |n: usize| at[n - 1];
    let stuck = (odd == Odd::Sticks).then_some(1.5 + c);
    let e1 = r.water(s, stands + late[1], work, w(1), hot, stuck);
    r.brushes(s, stands + late[2], work, w(2), odd == Odd::Hair);
    r.air(s, stands + late[3], work, w(3));
    r.chart(s, stands + late[4], work * 0.9, w(4), odd == Odd::Twice);
    r.ring(s, stands + late[5], work * 0.8, w(5), odd == Odd::More);
    r.price(s, stands + late[6], work, w(6), odd == Odd::Again);
    if at[1].is_some() { s.deed(stands + late[2] + 0.4 + work, Deed::Clean); }
    if let Some(x) = stuck {
        // ---- the arm goes over and raps on the cock until it shuts
        let mut h = s.hand_at(r.setter, (e1 - x * 0.75).max(s.long.min(e1 - x * 0.75)));
        h.t = (e1 - 0.4 - x * 0.6).max(t + 1.0);
        let cock = Spot::On(r.cock, Vec3::new(0.0, 0.0, -0.08));
        s.open(&h, 0.0, 0.2, Ease::Snap);
        s.point(&h, Way::To(cock), 0.4);
        s.to(&mut h, cock.off([0.0, 0.05, -0.16]), 0.55, Ease::Soft);
        for i in 0..2 { s.to(&mut h, cock.off([0.0, 0.0, -0.02]), 0.09, Ease::Hit); s.sound(h.t, "arm.mill.knock", cock, 0.6, 1.2 + 0.1 * i as f32); s.to(&mut h, cock.off([0.0, 0.04, -0.12]), 0.14, Ease::Out); }
        s.go(r.cock, Dof::RZ, h.t - 0.2, 0.12, 0.0, Ease::Hit);
        s.home(&mut h, 0.9);
    }
    if odd == Odd::Bursts {
        // (one of the pipes has had enough)
        let i = s.dice.below(9);
        s.go(r.flap[i], Dof::RX, stands + 0.4, 0.05, 118.0, Ease::Out);
        s.go(r.flap[i], Dof::RX, stands + 2.0, 0.4, 0.0, Ease::Hit);
        s.sound(stands + 0.4, "arm.mill.vent", Spot::On(r.flap[i], Vec3::ZERO), 0.8, 1.2);
        s.fx(stands + 0.4, 1.5, Fx::Steam, Spot::On(r.flap[i], Vec3::NEG_Z * 0.1), [0.0, 1.0, -0.2], 2.2);
        for n in at.iter().flatten() { if s.dice.chance(0.6) { s.sees(*n, stands + 0.5, Some(Spot::On(r.flap[i], Vec3::ZERO))); } }
    }
    // ---- whoever is next hangs their eyes on the claw
    if let Some(w) = at[6] { s.sees(w, stands, Some(Spot::On(r.claw, Vec3::NEG_Y * 0.1))); s.cue(stands + 0.5, What::Dread(0.3)); if s.dice.chance(0.5) { s.say(stands + 0.8, Voice::Victim, "waits"); speaks(s, w, stands + 0.8, 0.6, 0.35); } }
    let up = stands + work + 0.9;
    // (and when a tool has gone up again one looks to see whether anybody is there)
    for n in 1..7 { if let Some(w) = w(n) { s.sees(w, up + 0.05 * n as f32, r.eyes(at, n)); } }
    if express {
        // ---- the crown turns on after them, and down come the same six on their neighbours
        let t = stands + 0.40 + work;
        s.go(r.crown, Dof::RY, t, 0.30, 45.0, Ease::Snap);
        s.sound(t + 0.28, "arm.mill.index", Spot::On(r.crown, Vec3::Y * 3.4), 0.6, 1.3);
        let d = t + 0.34;
        for (n, by) in [(1usize, 0.38f32), (2, 0.75), (3, 0.44), (4, 0.46), (5, 0.89), (6, 0.42)] {
            let l = s.dice.range(0.0, 0.10);
            r.sinks(s, n, d + l, 0.22, by);
            r.sinks(s, n, d + l + 0.55, 0.26, 0.0);
            // (each has one behind the place it was at)
            if let Some(w) = at[n] { lids(s, w, d + l + 0.18, 0.05, Some(0.05)); lids(s, w, d + l + 0.6, 0.15, Some(1.0)); lids(s, w, d + l + 0.9, 0.0, None); let a = s.dice.range(0.04, 0.10) * s.dice.sign(); if n < 7 { s.perch(w, d + l + 0.18, 0.08, r.seat(n), Quat::from_rotation_z(a), Ease::Hit); s.perch(w, d + l + 0.5, 0.3, r.seat(n), Quat::IDENTITY, Ease::Soft); } s.cue(d + l + 0.2, What::Hurt(0.12)); }
        }
        s.fx(d + 0.2, 0.5, Fx::Water, Spot::On(r.tool[0], Vec3::new(0.0, -0.93, -0.18)), [0.0, -0.9, 0.42], 1.6);
        s.go(r.stamp, Dof::RX, d + 0.24, 0.12, 0.0, Ease::Hit);
        s.go(r.stamp, Dof::RX, d + 0.45, 0.25, 66.0, Ease::Soft);
        s.sound(d + 0.36, "arm.mill.stampdown", Spot::On(r.stamp, Vec3::NEG_Y * 0.4), 0.7, 1.2);
        s.go(r.crown, Dof::RY, d + 0.85, 0.45, 0.0, Ease::Oil);
    }
}

/// Only the rose: it stays down, and they are drawn through under it.
fn rinses(s: &mut Score, rig: &Rig, r: &Round, j: &Job, at: &Seats, hot: f32) {
    let c = j.cruel;
    let m = Hands::new(c, 0.3, 1.5);
    r.sinks(s, 1, 0.0, 0.25, 0.44);
    s.go(r.cock, Dof::RZ, 0.05, 0.2, 140.0, Ease::Snap);
    let mut t = 0.30;
    let slips = s.dice.chance(0.08);
    if let Some(w) = at[7] { t = f32::max(t, r.lifts_off(s, at, w, &m, slips)); }
    if let Some(w) = at[0] { t = f32::max(t, r.sets_on(s, rig, w, &m, false)); }
    let secs = 1.7 + 0.8 * c;
    let e = r.shoves(s, at, t, secs, Ease::Oil, j, true);
    let end = e + 0.5 + 0.9 * c;
    let rose = Spot::On(r.tool[0], Vec3::new(0.0, -0.93, -0.18));
    s.sound(0.15, "arm.mill.rose", rose, 0.6, 0.9);
    for (x, z) in [(0.0f32, 0.42f32), (0.10, 0.36), (-0.10, 0.36), (0.0, 0.10)] { s.fx(0.2, end - 0.2, Fx::Water, rose.off([x, 0.0, 0.0]), [x * 1.4, -0.95, z], 2.0); }
    if hot > 0.1 { s.fx(0.4, end, Fx::Steam, rose.off([0.0, -0.5, 0.1]), [0.0, 0.7, -0.5], 0.5 + 1.2 * hot); }
    // who comes under it, and who goes out from under it
    if let Some(w) = at[0] {
        s.sees(w, t, Some(rose));
        let a = t + secs * 0.62;
        lids(s, w, a, 0.10, Some(0.05));
        s.lips(w, a + 0.1, 0.08, Some(0.5));
        s.lips(w, a + 0.5, 0.1, Some(0.0));
        s.say(a + 0.4, Voice::Victim, "water");
        s.cue(a, What::Hurt(if hot > 0.1 { 0.2 } else { 0.08 }));
        s.perch(w, e + 0.4, 0.2, r.seat(0), Quat::from_rotation_x(-0.18), Ease::Out);
        s.perch(w, end - 0.2, 0.2, r.seat(0), Quat::IDENTITY, Ease::Soft);
        s.lips(w, end, 0.0, None);
        lids(s, w, end, 0.12, Some(0.6));
        lids(s, w, end + 0.15, 0.0, None);
    }
    if let Some(w) = at[1] {
        lids(s, w, 0.0, 0.0, Some(0.06));
        s.perch(w, 0.2, 0.2, r.seat(1), Quat::from_rotation_x(-0.16), Ease::Out);
        let a = t + secs * 0.45;
        s.fx(a, 1.6, Fx::Water, Spot::Of(w, crate::body::J::Face, Vec3::new(0.05, -0.12, 0.0)), [0.0, -1.0, 0.0], 0.14);
        lids(s, w, a + 0.1, 0.12, Some(0.5));
        lids(s, w, a + 0.3, 0.06, Some(0.1));
        lids(s, w, a + 0.5, 0.2, Some(1.0));
        lids(s, w, a + 0.8, 0.0, None);
        s.deed(a, Deed::Clean);
    }
    s.go(r.cock, Dof::RZ, end - 0.15, 0.15, 0.0, Ease::Hit);
    r.sinks(s, 1, end, 0.4, 0.0);
}

/// No tools. The bulbs, the organ, and everybody going up and down as horses do.
fn again(s: &mut Score, rig: &Rig, r: &Round, j: &Job, at: &Seats) {
    let c = j.cruel;
    let m = Hands::new(c, 0.3, 0.95);
    // the tools draw in their feet
    for n in 1..7 { s.go(r.tool[n - 1], Dof::Y, 0.0, 0.7, 0.22, Ease::Soft); }
    let mut t = 0.0f32;
    if let Some(w) = at[7] { t = f32::max(t, r.lifts_off(s, at, w, &m, false)); }
    if let Some(w) = at[0] { t = f32::max(t, r.sets_on(s, rig, w, &m, false)); }
    let t = (t / BEAT).ceil() * BEAT;
    let bars = 4.0 * BEAT;
    let e = r.shoves(s, at, t, bars, Ease::Line, j, false);
    // ---- up and down, every other one the other way; whoever has a cup keeps their side
    for n in 0..8 {
        let side = if (n + 8 * 32 - (j.kind as usize % 8)) % 2 == 0 { 1.0 } else { -1.0 };
        const K: usize = 16;
        for i in 0..K { let u = (i + 1) as f32 / K as f32; s.go(r.cup[n], Dof::Y, t + bars * i as f32 / K as f32, bars / K as f32, 0.15 * side * (u * TAU).sin(), Ease::Line); }
    }
    // ---- the tune: a pipe to every third of a beat and a half, and the bulbs with it
    let one = bars / 6.0;
    let k = j.kind as usize * 6;
    for i in 0..6 { let p = TUNE[(k + i) % 24] as usize; if p < 9 { r.blows(s, p, t + one * i as f32, one * 0.62, if i % 3 == 0 { 0.8 } else { 0.45 }); if i % 3 == 0 && p > 1 { r.blows(s, p - 2, t + one * i as f32 + 0.02, one * 0.5, 0.35); } } }
    for (g, l) in r.bulb.into_iter().enumerate() {
        s.mine_lamp(l);
        s.lamp(l, 0.0, 0.01, 0.15);
        let mut u = 0.0;
        while u < e { let i = (u / (one * 0.5)).floor() as usize; s.lamp(l, u, 0.03, if i % 4 == g { 1.0 } else { 0.22 }); u += one * 0.5; }
    }
    for i in 0..6 { s.go(r.lung, Dof::Size, t + one * i as f32, one * 0.4, if i % 3 == 0 { -0.13 } else { -0.06 }, Ease::Out); s.go(r.lung, Dof::Size, t + one * (i as f32 + 0.45), one * 0.5, 0.0, Ease::Soft); }
    s.hum(t, bars, "arm.on.mill.organ", Spot::at([0.0, 3.0, 2.0]), 0.5, 1.0);
    // ---- what does one look at on a roundabout? At whoever stands there, each time one comes round; and at whoever is on before
    for n in 0..7 {
        let Some(w) = at[n] else { continue };
        let to = r.eyes(at, n + 1);
        let u = t + bars * s.dice.range(0.3, 0.6);
        s.sees(w, u, to);
        if s.dice.chance(0.3 + 0.2 * c) { let u = t + bars * s.dice.range(0.1, 0.8); s.sees(w, u, at[(n + 1) % 8].map(|o| Spot::Of(o, crate::body::J::Head, Vec3::ZERO)).or(to)); }
    }
    if at[3].is_some() && s.dice.chance(0.4) { s.say(t + bars * 0.5, Voice::Victim, "back"); }
    if at[2].is_some() && s.dice.chance(0.5) { s.say(t + bars * 0.2, Voice::Victim, "face"); }
    for n in 1..7 { s.go(r.tool[n - 1], Dof::Y, e, 0.6, 0.0, Ease::Soft); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rig::Rig;

    /// Whoever is kept between two steps is drawn where the cup is that they sit in, and looks the same way: at the end of a step everybody is a place further.
    #[test]
    fn everybody_is_a_place_further() {
        let spec = Spec::default();
        let rig: Rig = MAKE.bones(&spec);
        for (option, seed) in [(0u8, 1u64), (0, 2), (0, 5), (1, 3), (2, 4), (3, 6)] {
            let s = (MAKE.score)(&rig, &spec, &Job { option, seed, many: 0b1111_1111, has: 1, tall: 1.65, awake: true, cruel: 0.5, kind: seed as u8, ..Default::default() });
            let fig = crate::body::Figure::new(1.65);
            let (_, _, a) = crate::check::moment(&MAKE, &spec, &rig, Some(&s), &fig, 0.0);
            let (_, _, b) = crate::check::moment(&MAKE, &spec, &rig, Some(&s), &fig, s.long);
            for n in 0..8u16 {
                let near = |at: &crate::body::Body, n: u16| (at.pos(crate::body::J::Neck) - Vec3::from(place(&spec, n).translation)).length();
                assert!(near(&a[n as usize], n) < 0.02, "{option} {seed}: as it begins, {n} is {:.3} off", near(&a[n as usize], n));
                if n < 7 { assert!(near(&b[n as usize], n + 1) < 0.02, "{option} {seed}: as it ends, {n} is {:.3} off", near(&b[n as usize], n + 1)); }
            }
        }
    }
}
