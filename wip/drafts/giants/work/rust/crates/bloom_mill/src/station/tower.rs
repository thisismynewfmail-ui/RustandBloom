//! Monday and Tuesday. At the street end of the floor stand two heads on four legs each, nineteen metres high, with their lower jaws hanging down to the ground; somebody is as high as their shoes. By turns
//! the one and the other opens its mouth, and what comes down then is eleven tons, chin first: once in four beats, left, right, left, right, as if something walked, whether anybody lies there or not. When it goes
//! up again the teeth meet. (-49, the floor; run by a head, `neck.0`: the Ringer, who rang the bells of a church for thirty years. It is small, and lit, and sits right behind the anvil, for whoever lies
//! there and he have eight beats from one blow to the next, and that is long enough for a word or two.)
//!
//! Monday (`Spec::long` 1) makes a brick of somebody, with the face on its long side; it goes through the floor. Tuesday (2) makes a bar, 1.2 x .3 x .3, the face at one end; it is hooped, red, and goes to the rolls.
//! Both can do both. How large it comes out is said by [`comes_out`].
//!
//! `in`, `out.0`: the rail before it: the frame; `out.1`: Monday: through the trap beside the anvil; Tuesday: over the rollers to the left, towards the fires; `in.1`: at the back, into the chute: what is left over
//! on the chairs of the other side.
//!
//! What it does (`Deed`): `brick`, `bar`, `lean`: `Ask`, `Frame(0)`, `Crush(.4)`, `Crush(.7)`, `Crush(1)`, `Pass(1)`; `rest`: `Crush(1)`, `Pass(1)`; `egg`: `Ask`, `Serve(0)`, `Pass(0)`.
//! The tank that lifts them may be empty (`Now::state`, nought: it is full .. 1: there is no oil in them any more): then they go down on their knees.

use super::foundry::{lamp_on, taut};
use super::tower_kit::*;
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::Stuff;
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What, BEAT};
use crate::stuff as S;
use glam::Quat;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const MAKE: Make = Make {
    id: "tower",
    name: "Monday and Tuesday",
    sort: Sort::Station,
    room: [13.0, 9.0, 19.0],
    options: &[
        Choice { id: "brick", name: "A brick", about: "It falls three times, eight beats apart. The face on the long side.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "bar", name: "A bar", about: "It falls three times; and then three hoops, red. The face at one end.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "rest", name: "What is left over", about: "Off the chairs on the other side. Nobody is in it any more.", takes: takes::TRUNK | takes::LIMB | takes::LOAD },
        Choice { id: "lean", name: "By its own weight", about: "It is not let fall. It is set down on them. The whole floor hears that it has missed a beat.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "egg", name: "A thumb's breadth", about: "It falls as it always does, and stops. For whoever has come to see it.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [7.4, 22.0, -3.0, 25.0],
};
use Temper::*;
use Voice::{Head, Victim, Watcher};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Victim, "here", Any, "How high is that? I can't see the top of it. Somebody tell me how high that is."),
    l(Victim, "here", Talks, "I've heard it all the way down. One doesn't think that it's a thing. One thinks it's only a noise."),
    l(Victim, "here", Pleads, "Somebody has mistaken the size. That is for girders. Look at me. That is for girders."),
    l(Victim, "here", Proud, "I see. Well. It is very well made."),
    l(Victim, "here", Fights, "Not under that. You behind me, say something! Nobody is going under that."),
    l(Victim, "here", Numb, "It has been counting since the wheels. I thought it was me."),
    l(Victim, "here", Warns, "It comes down on eight. Count, you behind me. It is always on eight."),
    l(Victim, "here", Bargains, "I can bring things to it. I'm strong. I could bring it whatever it wants."),
    l(Head, "good", Any, "Good evening. There is one to listen to, and then there are three of your own."),
    l(Head, "good", Exact, "It falls three times, eight beats apart. In between nothing is done to you."),
    l(Head, "good", Fond, "There you are. Sit quite still, and I'll tell you each one before it comes."),
    l(Head, "good", Sour, "Another. Sit."),
    l(Head, "good", Soft, "Look at me, if you can. Not up. Nobody is the better for having looked up."),
    l(Head, "good", Keen, "Somebody. It has been the bare anvil since four o'clock."),
    l(Victim, "sit", Any, "What do I do with my knees?"),
    l(Victim, "sit", Talks, "One used to sit like this on the stairs, when they were all asleep, and listen."),
    l(Victim, "sit", Pleads, "I'll make myself small. Look, I'm small already. It needn't."),
    l(Victim, "sit", Fights, "I can stand! Let me stand up to it!"),
    l(Victim, "sit", Numb, "It shakes. One feels it in one's teeth."),
    l(Head, "ask", Any, "And where were you, before?"),
    l(Head, "ask", Exact, "Where were you last? It is for the book."),
    l(Head, "ask", Fond, "Where was it that you lived? Tell me about the house."),
    l(Head, "ask", Sour, "Where from? They like to be asked."),
    l(Head, "ask", Soft, "Where would you be now, if you were at home?"),
    l(Head, "ask", Keen, "And where were you when you first heard it? One hears it a long way off."),
    l(Victim, "answer", Any, "In an hotel. The third floor. I polished the door handles."),
    l(Victim, "answer", Talks, "With two sisters, by the canal. They had a parrot. It's dead. They're not."),
    l(Victim, "answer", Pleads, "Stop it, and I'll tell you. Only stop it while I tell you."),
    l(Victim, "answer", Proud, "That is no concern of yours."),
    l(Victim, "answer", Bargains, "If I tell you a long one, does it wait?"),
    l(Victim, "answer", Fights, "Come round here and ask me."),
    l(Victim, "answer", Warns, "Don't answer him, you behind me. It's only so that one looks that way."),
    l(Victim, "answer", Numb, "I don't think that I was anywhere."),
    l(Head, "now", Any, "Six. Seven."),
    l(Head, "now", Exact, "Seven."),
    l(Head, "now", Fond, "Now I should shut your eyes."),
    l(Head, "now", Sour, "Now."),
    l(Head, "now", Soft, "At me. Look at me. Now."),
    l(Head, "now", Keen, "Wait. Wait."),
    l(Head, "one", Any, "That was the one that hurts. The other two are for the shape."),
    l(Head, "one", Exact, "One."),
    l(Head, "one", Fond, "There. That was the worst of it. I have never told anybody anything else."),
    l(Head, "one", Sour, "One. Still there? They mostly are."),
    l(Head, "one", Soft, "One. I'm still here. I'm still looking at you."),
    l(Head, "one", Keen, "One. Not all of them ring like that."),
    l(Victim, "one", Any, "I can't find my hands. Would you look where my hands are?"),
    l(Victim, "one", Talks, "It's quieter inside. One hears it come, but it's quieter."),
    l(Victim, "one", Pleads, "That's enough. That's a shape. Please, that is a shape."),
    l(Victim, "one", Proud, "I am still here, as you see."),
    l(Victim, "one", Bargains, "Leave it at one. Nobody counts them. Leave it at one."),
    l(Victim, "one", Fights, "Is that all? Is that all that it can do?"),
    l(Victim, "one", Warns, "He says that it's the worst one. He says that after each."),
    l(Victim, "one", Numb, "I was taller."),
    l(Head, "round", Any, "Let me see you. I like to know whom I have struck."),
    l(Head, "round", Fond, "Round you go. There. I thought as much."),
    l(Head, "round", Exact, "All four sides, if you please."),
    l(Head, "two", Any, "Two. And the last one is only so that it stacks."),
    l(Head, "two", Exact, "Two. Corners."),
    l(Head, "two", Fond, "Two. Nearly. Not everybody keeps so still."),
    l(Head, "two", Sour, "Two."),
    l(Head, "two", Soft, "Two. It's nearly over. That is true, this time."),
    l(Head, "three", Any, "Three. That's you."),
    l(Head, "three", Exact, "Three. Sound."),
    l(Head, "three", Fond, "Three. Oh, that's a good one. Not a crack in it."),
    l(Head, "three", Sour, "Three. Next."),
    l(Head, "three", Soft, "Three. That was the last. I'm so sorry. That was the last."),
    l(Victim, "brick", Any, "Is it over? I can see his lamp. I can see his lamp and nothing else."),
    l(Victim, "brick", Talks, "I'm all in one place. I was never all in one place before."),
    l(Victim, "brick", Pleads, "Put me where there is a door. So that one sees who comes in."),
    l(Victim, "brick", Bargains, "If it's a wall, could it be near a stove?"),
    l(Victim, "brick", Proud, "I have kept my face, I think."),
    l(Victim, "brick", Fights, "I'll be the loose one. You'll see. It'll all come down for me."),
    l(Victim, "brick", Numb, "So that is where one goes."),
    l(Head, "hoops", Any, "Three hoops. They shrink as they get cold. One holds together so much better."),
    l(Head, "hoops", Exact, "Red, on. Black, tight."),
    l(Head, "hoops", Fond, "They are hot, to begin with. And then they hold one together for good."),
    l(Victim, "bar", Any, "Where do I stop? I can't find where I stop."),
    l(Victim, "bar", Talks, "There's something round me, and it's red. It's red and it's round me."),
    l(Victim, "bar", Pleads, "Not that way. I can see where that goes. There are five of them."),
    l(Victim, "bar", Numb, "I can only see where I've come from."),
    l(Head, "lean", Any, "I shan't let it fall. I shall set it down. There will be time to get used to it."),
    l(Head, "lean", Exact, "Eleven tons, set down and not dropped. You will oblige me by not moving."),
    l(Head, "lean", Fond, "Nothing falls on you today. It comes down as slowly as a lift. You might tell me when you feel the weight."),
    l(Victim, "lean", Any, "It's standing on my head. It isn't doing anything. It's only standing there."),
    l(Victim, "lean", Talks, "It's not so. It's not so heavy as. It's."),
    l(Victim, "lean", Fights, "I can hold it. I'm holding it. Look, I am holding it."),
    l(Victim, "lean", Pleads, "Drop it. Please drop it. Let it be over."),
    l(Victim, "lean", Numb, "How quiet it is. They have all stopped."),
    l(Watcher, "lean", Any, "It has missed one. Why has it missed one?"),
    l(Watcher, "lean", Talks, "When it leaves one out they all look up. I've seen it three times."),
    l(Head, "egg", Any, "Would somebody care to see how fine it goes?"),
    l(Head, "egg", Exact, "It stops at twenty millimetres. I have never had to write down anything else."),
    l(Head, "egg", Fond, "Don't stretch, now. Don't take a breath. You'll laugh about it afterwards."),
    l(Victim, "egg", Any, "It's there. I can feel it with my hair."),
    l(Victim, "egg", Pleads, "Is it going to go on? Is it only thinking?"),
    l(Victim, "egg", Proud, "I didn't move. I'd like that noted. I did not move."),
    l(Victim, "egg", Numb, "I had said goodbye to everything. In the right order. And now it's stopped."),
    l(Head, "up", Any, "And up. There. You may go. There are not many who have seen it from below."),
    l(Head, "up", Sour, "Up. Take them away again."),
    l(Victim, "let", Any, "What was that for? What was that for, then?"),
    l(Victim, "let", Fights, "You didn't dare! Did you see that? It didn't dare!"),
    l(Victim, "let", Numb, "Which one of us is it going to be, then?"),
    l(Watcher, "egg", Any, "My husband put his watch under it once. It was still going."),
    l(Watcher, "egg", Talks, "One pays for that, as a rule. At the fair."),
    l(Head, "rest", Any, "There is nobody in that. I always look."),
    l(Head, "rest", Fond, "Somebody has sat in it, though. It's still bent."),
    l(Head, "rest", Exact, "Four chairs' worth. It goes with the next."),
];

// ------------------------------------------------------------------------------------------------ measures

/// What it strikes on: the top of the anvil, and of the bed when that lies there.
const ANVIL: f32 = 1.04;
const BED: f32 = 1.30;
/// How high the edge of the die is when the teeth are shut, and how deep the hollow in it; and where the head begins, over the legs.
const UP: f32 = 6.9;
const DEEP: f32 = 0.30;
const CROWN: f32 = 11.0;
/// Where the bed waits, at the end of its tongue, under the rail.
const OUT: f32 = -7.5;
/// The legs: where they stand, front ones first; how high the ankle is, and the hip over the edge of the head; and how long a thigh is, and a shin.
const FEET: [[f32; 2]; 4] = [[4.9, -2.9], [-4.9, -2.9], [4.9, 3.15], [-4.9, 3.15]];
const ANKLE: f32 = 1.70;
const HIP: f32 = 0.10;
const ONE: f32 = 4.77;
/// So far they go down when there is no oil in them.
const KNEELS: f32 = 1.45;
/// The blow falls on every eighth beat: Monday's on those that divide by eight, Tuesday's four after.
pub const GEAR: f32 = 8.0;
/// From the blow on, in beats: it lies there; it goes up; its teeth meet; it falls.
const LIES: f32 = 0.55;
const SHUT: f32 = 5.5;
const FALLS: f32 = 7.0;

/// Which of the two it is.
pub fn tuesday(s: &Spec) -> bool {
    s.long.round() == 2.0
}
/// So many beats after one that divides by [`GEAR`] it strikes.
pub fn strikes(s: &Spec) -> f32 {
    if tuesday(s) { 4.0 } else { 0.0 }
}
/// Which side the Ringer has: the one front shoe is his, and the leg on the other has been replaced.
fn hand(s: &Spec) -> f32 {
    if tuesday(s) { -1.0 } else { 1.0 }
}
/// Half as large as what comes out of it, of somebody so tall: across them, up, and from behind them to their face. A brick is .66 x .33 x .50, as they are laid; whoever is larger makes one
/// that is two courses high, or four. A bar is as long as they were tall, but for a quarter; and no longer than the hollow in the die, 1.4 m: whoever is larger than that makes a thicker one.
pub fn comes_out(option: u8, s: &Spec, tall: f32) -> Vec3 {
    let n = if tall > 2.3 { 4.0 } else if tall > 1.92 { 2.0 } else { 1.0 };
    if match option { 0 => false, 1 => true, _ => tuesday(s) } { Vec3::new(0.15, 0.15 * n, 0.36 * tall.clamp(0.8, 1.9)) } else { Vec3::new(0.33, 0.165 * n, 0.25) }
}
/// Where the die is, so many beats after a blow (nought: the teeth are shut): it struck so deep, and is going to strike so deep next time.
fn stands(u: f32, was: f32, will: f32) -> f32 {
    if u < 0.10 { -was + 0.05 * (u / 0.10 * PI).sin() } else if u < LIES { -was } else if u < SHUT { -was * (1.0 - Ease::Oil.at((u - LIES) / (SHUT - LIES))) } else if u < FALLS { -0.05 * ease((u - SHUT) * 0.7) } else { -0.05 - (will - 0.05) * (u - FALLS).powi(2) }
}
/// How far a leg has to lean when the head has gone down by so much.
fn leans(down: f32) -> f32 {
    knee(ONE, CROWN + HIP - ANKLE - down)
}

// ------------------------------------------------------------------------------------------------ how it is made

/// The colours of the two, in either house.
#[derive(Clone, Copy)]
struct Dress {
    bone: Stuff,
    /// what the head is plated with; what it is cast from
    plate: Stuff,
    cast: Stuff,
    bright: Stuff,
    lamp: Stuff,
    rgb: [f32; 3],
    ink: u32,
    card: Stuff,
}
fn dress(s: &Spec) -> Dress {
    let (black, tue) = (s.house == 1, tuesday(s));
    Dress {
        bone: if black { S::BLACK_IRON.lit(1.25) } else { S::BONE },
        plate: match (black, tue) { (true, _) => S::PLATE_DARK, (_, true) => S::TANK, _ => S::PLATE_RUST },
        cast: S::BLACK_IRON,
        bright: if black { S::STEEL } else { S::BRASS },
        lamp: if black { S::LAMP_RED } else if tue { S::LAMP_AMBER } else { S::LAMP_COLD },
        rgb: if black { [1.0, 0.16, 0.08] } else if tue { [1.0, 0.62, 0.26] } else { [0.62, 0.86, 0.96] },
        ink: if black { 0xB02418 } else { 0x1E1A18 },
        card: if black { S::PLATE_DARK } else { S::ENAMEL },
    }
}
/// Along the arch of a jaw: so many degrees from the chin to one side.
fn arch(deg: f32, wide: f32, deep: f32) -> [f32; 2] {
    let (s, c) = deg.to_radians().sin_cos();
    [s * wide, -0.55 - c * deep]
}
/// A tooth: from its root, up (1) or down (-1), so long.
fn tooth(k: &mut Bench, at: P3, up: f32, long: f32, r: f32, lean: [f32; 2], m: Stuff) {
    let p = |q: f32| Vec3::new(at[0] + lean[0] * q, at[1] + up * long * q, at[2] + lean[1] * q);
    k.gut(&[(p(-0.10), r * 0.82), (p(0.20), r), (p(0.55), r * 0.80), (p(0.86), r * 0.44), (p(1.0), r * 0.13)], 7, m);
}

fn build(k: &mut Bench, s: &Spec) {
    let d = dress(s);
    idle::build(k);
    around(k, s, &d);
    let crown = head(k, s, &d);
    for i in 0..4 { leg(k, s, &d, crown, i); }
    let jaw = ram(k, s, &d);
    // ---- what moves it: two rams, whose barrels are up in the head, and what a jaw is drawn shut with
    for (n, x) in [("ram.l", -1.30f32), ("ram.r", 1.30)] { k.ram_between(n, crown, [x, 5.6, 0.15], jaw, [x, 2.55, 0.15], 0.30, 7.2); }
    for (n, q) in [("l", -1.0f32), ("r", 1.0)] {
        // (they come out of the head as out of a sleeve, and are always drawn tight)
        for i in 0..3 {
            let u = i as f32 / 2.0;
            let m = if i == 2 && q > 0.0 { S::STEEL } else if s.house == 1 { S::SINEW_DARK } else { S::SINEW };
            k.strand(&format!("masseter.{n}{i}"), (crown, [q * (4.42 - 0.30 * u), 4.60, 0.85 + 0.80 * u], [0.0, -1.0, 0.0]), (jaw, [q * (3.58 - 0.10 * u), 2.10 - 0.25 * u, 0.55 + 0.75 * u], [q * 0.2, 1.0, 0.0]), 12.3, 7, if i == 2 && q > 0.0 { 0.040 } else { 0.082 - 0.016 * u }, 6, false, [0.0, 0.0, 0.030], m);
            taut(k);
        }
        k.on(crown, |k| { k.lathe([q * 4.30, 0.60, 1.25], [0.0, -1.0, 0.0], &[[0.50, 0.0], [0.62, 0.20], [0.56, 0.44], [0.44, 0.52]], 10, S::RUBBER); });
    }
    bed(k, s, &d);
    pulpit(k, s, &d, crown);
    k.on(crate::kit::BASE, |k| berth(k, s, [if tuesday(s) { 0.2 } else { -0.2 }, super::dock::RAIL, OUT], 1.2));
    // (what is listened to: the blow of the one, that of the other, and its teeth)
    for n in ["falls.1", "falls.2", "shuts"] { k.on(jaw, |k| k.bone(n, [0.0, 0.0, 0.0])); }
    k.socket("in", [if tuesday(s) { 1.4 } else { 1.0 }, super::dock::RAIL, OUT], [-0.32, 0.0, 0.95]);
    k.socket("out.0", [if tuesday(s) { -1.0 } else { -1.4 }, super::dock::RAIL, OUT], [-1.0, 0.0, 0.0]);
}

/// All that stands on the floor: the four shoes, the anvil, the tongue on which the bed runs, and the way out.
fn around(k: &mut Bench, s: &Spec, d: &Dress) {
    let (tue, q) = (tuesday(s), hand(s));
    // ------------------------------------------------------------------ four shoes, each as high as somebody
    for (i, [x, z]) in FEET.into_iter().enumerate() {
        let (f, o) = (if z < 0.0 { -1.0f32 } else { 1.0 }, x.signum());
        let wrong = i == if q > 0.0 { 1 } else { 0 };
        k.moved([x, 0.0, z], |k| {
            k.stand([0.0, 0.0, 0.0], [2.62, 0.24, 2.46], d.cast).band(F::Sides, 0.02, 0.10, S::HAZARD);
            if wrong && !tue {
                // (this one has been lost, and they have built a pier)
                k.stand([0.0, 0.24, 0.0], [1.96, 0.94, 1.86], S::FIREBRICK);
                k.stand([0.0, 1.18, 0.0], [2.12, 0.14, 2.02], S::IRON);
                for x in [-0.99f32, 0.99] { k.cube([x, 0.72, 0.0], [0.04, 0.96, 0.16], S::IRON); }
                k.cube([0.0, 0.72, -0.94], [2.06, 0.12, 0.03], S::IRON);
                k.cube([0.0, 0.72, 0.94], [2.06, 0.12, 0.03], S::IRON);
            } else {
                k.taper([0.0, 0.24, 0.0], [2.30, 2.16], [0.0, 1.30, 0.06 * f], [1.42, 1.34], if tue { d.plate } else { d.cast }).panel(F::Sides, 0.10);
                k.taper([0.0, 0.50, f * 1.00], [1.74, 0.42], [0.0, 0.98, f * 0.74], [1.24, 0.40], d.cast);
                // three toes, that have hold of the floor
                for t in [-1.0f32, 0.0, 1.0] { grown(k, &[([t * 0.42, 1.06, f * 0.62], 0.17), ([t * 0.62, 0.92, f * 1.02], 0.19), ([t * 0.76, 0.54, f * 1.34], 0.15), ([t * 0.80, 0.06, f * 1.44], 0.055)], 7, d.bone); }
                for (bx, bz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { k.tube([bx * 1.12, 0.20, bz * 1.04], [bx * 1.12, 0.36, bz * 1.04], 0.095, 6, S::STEEL); }
            }
            // ---- two cheeks, and between them the pin on which all of it stands
            for c in [-1.0f32, 1.0] { k.hull([[c * 0.62 - 0.11, 1.18, -0.56], [c * 0.62 + 0.11, 1.18, -0.56], [c * 0.62 + 0.11, 1.18, 0.56], [c * 0.62 - 0.11, 1.18, 0.56], [c * 0.62 - 0.11, 2.10, -0.26], [c * 0.62 + 0.11, 2.10, -0.26], [c * 0.62 + 0.11, 2.10, 0.26], [c * 0.62 - 0.11, 2.10, 0.26]], d.cast); }
            k.tube([-0.86, ANKLE, 0.0], [0.86, ANKLE, 0.0], 0.19, 10, S::STEEL);
            for c in [-1.0f32, 1.0] { k.tube([c * 0.74, ANKLE, 0.0], [c * 0.82, ANKLE, 0.0], 0.30, 10, S::IRON); }
            k.block([0.0, 0.0, 0.0], [2.62, 2.2, 2.46]);
        });
        // ---- in the heel of one of them there is a door; somebody goes in there with an oil can
        if i == 2 {
            k.cube([x + o * 0.98, 0.74, z - 0.05], [0.10, 1.10, 0.56], S::ENAMEL_GREEN).panel(F::Sides, 0.05).stencil(F::Sides, [0.12, 0.10], if tue { "2" } else { "1" }, 1, 0xC9A227);
            k.cube([x + o * 1.02, 1.36, z - 0.05], [0.16, 0.07, 0.70], S::IRON);
        }
    }
    // ------------------------------------------------------------------ the anvil: a block that has been struck so often that it has an edge like a mushroom
    k.stand([0.0, 0.0, 0.0], [3.10, 0.16, 2.90], d.cast).band(F::Sides, 0.02, 0.10, S::HAZARD);
    k.taper([0.0, 0.16, 0.0], [2.60, 2.40], [0.0, 0.66, 0.0], [1.96, 1.76], d.cast);
    k.taper([0.0, 0.66, 0.0], [1.96, 1.76], [0.0, ANVIL - 0.10, 0.0], [2.16, 1.96], d.cast);
    k.stand([0.0, ANVIL - 0.10, 0.0], [2.26, 0.10, 2.06], S::STEEL);
    k.block([0.0, 0.0, 0.0], [2.6, 1.3, 2.4]);
    // ------------------------------------------------------------------ the tongue: it hangs out of the mouth as far as the rail, and on it runs the bed
    for x in [-0.72f32, 0.72] {
        k.ibeam([x, ANVIL - 0.24, -8.75], [x, ANVIL - 0.24, -1.0], 0.17, 0.30, S::IRON);
        k.beam([x, ANVIL - 0.045, -8.75], [x, ANVIL - 0.045, 1.25], 0.07, 0.09, S::STEEL);
        for z in [-8.45f32, -6.55, -4.65, -2.75] {
            k.beam([x, 0.0, z], [x, ANVIL - 0.36, z], 0.13, 0.13, d.cast);
            k.stand([x, 0.0, z], [0.36, 0.05, 0.36], S::IRON);
        }
    }
    for z in [-8.45f32, -6.55, -4.65, -2.75] {
        k.beam([-0.72, ANVIL - 0.44, z], [0.72, ANVIL - 0.44, z], 0.10, 0.12, S::IRON);
        // (between the rails it is lined as a throat is)
        grown(k, &[([-0.64, ANVIL - 0.20, z + 0.5], 0.05), ([0.0, ANVIL - 0.44, z + 0.5], 0.07), ([0.64, ANVIL - 0.20, z + 0.5], 0.05)], 6, d.bone);
    }
    k.cube([0.0, ANVIL - 0.02, -8.78], [1.70, 0.26, 0.10], S::HAZARD);
    for x in [-0.52f32, 0.52] { k.tube([x, ANVIL + 0.02, -8.74], [x, ANVIL + 0.02, -8.58], 0.075, 8, S::RUBBER); }
    k.block([0.0, 0.0, -5.0], [1.7, 1.0, 7.5]);
    // ------------------------------------------------------------------ what it draws the bed in with: a chain between the rails, over a wheel at either end
    k.part("sprocket", [0.0, ANVIL - 0.16, -8.30], |k| { k.gear([0.0; 3], [1.0, 0.0, 0.0], 0.15, 10, 0.03, 0.06, S::IRON); });
    k.beam([-0.72, ANVIL - 0.16, -8.30], [0.72, ANVIL - 0.16, -8.30], 0.05, 0.05, S::STEEL);
    k.beam([0.0, ANVIL - 0.02, -8.2], [0.0, ANVIL - 0.02, -1.2], 0.055, 0.03, S::RUSTED);
    k.beam([0.0, ANVIL - 0.30, -8.2], [0.0, ANVIL - 0.30, -1.2], 0.055, 0.03, S::RUSTED);
    if tue {
        // -------------------------------------------------------------- a bar goes over the rollers to its left, between the shoes
        for z in [1.10f32, 1.92] { k.ibeam([0.06, 1.20, z], [6.55, 1.20, z], 0.10, 0.20, S::IRON); for x in [0.4f32, 2.4, 6.3] { k.beam([x, 0.0, z], [x, 1.12, z], 0.09, 0.09, d.cast); } }
        for i in 0..11 { let x = 0.22 + i as f32 * 0.615; k.part(&format!("roll.{i}"), [x, 1.280, 1.51], |k| k.roller([0.0, 0.0, -0.36], [0.0, 0.0, 0.36], 0.105, if i % 4 == 2 { S::RUSTED } else { S::STEEL })); }
        k.socket("out.1", [6.6, 1.6, 1.5], [1.0, 0.0, 0.0]);
        // (the rack in which the hoops hang, over a row of flames)
        k.beam([0.95, 0.0, 2.42], [0.95, 2.30, 2.42], 0.10, 0.10, S::IRON);
        k.beam([2.55, 0.0, 2.42], [2.55, 2.30, 2.42], 0.10, 0.10, S::IRON);
        k.beam([0.90, 2.24, 2.42], [2.60, 2.24, 2.42], 0.09, 0.09, S::IRON);
        k.pipe(&[[0.95, 1.36, 2.42], [2.55, 1.36, 2.42], [2.95, 1.10, 2.60], [2.95, 0.0, 2.60]], 0.045, 7, S::COPPER_PIPE);
        for i in 0..3 {
            let x = 1.32 + 0.43 * i as f32;
            k.tube([x, 1.38, 2.42], [x, 1.47, 2.42], 0.040, 6, S::BRASS);
            k.beam([x, 2.24, 2.42], [x, 2.24, 2.28], 0.03, 0.03, S::STEEL);
            k.part(&format!("hoop.{i}"), [x, 2.02, 2.30], |k| {
                let (a, t) = (0.185, 0.055);
                for (x, y, w, h) in [(0.0, a, a * 2.0 + t, t), (0.0, -a, a * 2.0 + t, t), (a, 0.0, t, a * 2.0 - t), (-a, 0.0, t, a * 2.0 - t)] { k.cube([x, y, 0.0], [w, h, 0.085], S::STEEL); }
            });
        }
        k.part("glow.rack", [1.75, 1.62, 2.42], |k| { for i in 0..3 { k.cone([-0.43 + 0.43 * i as f32, -0.14, 0.0], [-0.43 + 0.43 * i as f32, 0.12, 0.0], 0.055, 0.012, 6, S::EMBER); } k.lamp([0.0, 0.1, -0.2], [1.0, 0.48, 0.14], 3.6); });
    } else {
        // -------------------------------------------------------------- a brick goes down beside the anvil, into the floor
        for (c, sz) in [([-2.0f32, 0.17, 0.18f32], [1.16f32, 0.34, 0.08f32]), ([-2.0, 0.17, 1.32], [1.16, 0.34, 0.08]), ([-2.54, 0.17, 0.75], [0.08, 0.34, 1.06]), ([-1.46, 0.17, 0.75], [0.08, 0.34, 1.06])] { k.cube(c, sz, S::HAZARD); }
        for z in [0.24f32, 1.26] { k.beam([-2.48, 0.0, z], [-2.48, 2.30, z], 0.07, 0.07, S::STEEL); }
        k.beam([-2.48, 2.26, 0.20], [-2.48, 2.26, 1.30], 0.09, 0.09, S::IRON);
        k.stand([-2.0, 0.0, 0.75], [1.0, 0.03, 1.0], S::BLACK_IRON.lit(0.2));
        k.part("trap", [-2.0, BED, 0.75], |k| {
            k.cube([0.0, -0.04, 0.0], [0.92, 0.08, 0.96], S::TREAD);
            for z in [-0.51f32, 0.51] { k.cube([-0.44, 0.06, z], [0.12, 0.26, 0.05], S::IRON); k.tube([-0.48, 0.06, z - 0.04], [-0.48, 0.06, z + 0.04], 0.055, 7, S::STEEL); }
        });
        // (and a flap over the gap)
        k.part_r("sill", [-1.50, BED - 0.015, 0.42], [0.0, 0.0, 82.0], |k| { k.cube([0.25, -0.012, 0.0], [0.50, 0.024, 0.96], S::TREAD); k.tube([0.0, -0.01, -0.50], [0.0, -0.01, 0.50], 0.030, 6, S::STEEL); });
        k.socket("out.1", [-2.0, -1.7, 0.75], [0.0, -1.0, 0.0]);
    }
    // ------------------------------------------------------------------ and from behind, down a chute, whatever has been left over on the other side
    k.within(glam::Affine3A::from_translation(Vec3::new(-1.0, 0.0, 0.0)), |k| {
        for x in [-0.46f32, 0.46] { k.hull([[x - 0.03, 2.40, 4.70], [x + 0.03, 2.40, 4.70], [x + 0.03, 2.40, 4.66], [x - 0.03, 2.40, 4.66], [x - 0.03, 2.86, 4.70], [x + 0.03, 2.86, 4.70], [x + 0.03, 2.86, 4.66], [x - 0.03, 2.86, 4.66]], S::IRON); k.beam([x, 2.58, 4.68], [x + 0.9 * 0.5, 1.50, 1.30], 0.05, 0.36, S::IRON); }
        k.beam([0.0, 2.44, 4.68], [0.45, 1.36, 1.30], 0.94, 0.05, S::SLATS);
        for x in [-0.40f32, 0.40] { k.beam([x, 0.0, 4.40], [x, 2.36, 4.40], 0.09, 0.09, S::IRON); k.beam([x + 0.30, 0.0, 2.35], [x + 0.30, 1.72, 2.35], 0.09, 0.09, S::IRON); }
    });
    k.socket("in.1", [-1.0, 2.8, 4.7], [0.0, 0.0, -1.0]);
    k.part("load", [-1.0, 2.80, 4.60], |k| for i in 0..5 { let (a, r) = (i as f32 * 1.3, 0.10 + 0.045 * i as f32); k.turned([0.0; 3], [i as f32 * 37.0, i as f32 * 71.0, 0.0], |k| k.moved([a.sin() * r, 0.05 * i as f32 - 0.10, a.cos() * r], |k| super::foundry::scrap(k, [0, 2, 5, 8, 6][i]))); });
    let c = comes_out(2, s, 1.65);
    let (x, z) = if tue { (c.z, c.x) } else { (c.x, c.z) };
    k.part("cake", [0.0, ANVIL + c.y, 0.0], |k| {
        k.cube([0.0; 3], [x * 2.0, c.y * 2.0, z * 2.0], S::RUSTED).inlay(F::Front, 0.09, S::PLATE_RUST).inlay(F::Top, 0.12, S::NEST);
        for (i, p) in [[-0.7f32, 0.3f32], [0.4, -0.4], [0.75, 0.5], [-0.2, -0.1]].into_iter().enumerate() { k.cube([p[0] * x, p[1] * c.y, -z], [0.10, 0.05, 0.02], [S::COPPER, S::ENAMEL, S::STEEL, S::ENAMEL_GREEN][i]); }
    });
}

/// The head: all of it that is over the legs, from its teeth to the tanks on its skull. Its own nought is where the teeth begin.
fn head(k: &mut Bench, s: &Spec, d: &Dress) -> Id {
    let (tue, q) = (tuesday(s), hand(s));
    let black = s.house == 1;
    let crown = k.part("crown", [0.0, CROWN, 0.0], |k| {
        // -------------------------------------------------------------- a frame of girders, and on it a skull of boiler plate
        for z in [-3.35f32, 3.35] { k.ibeam([-5.9, 0.34, z], [5.9, 0.34, z], 0.42, 0.62, d.cast); }
        for x in [-5.55f32, -1.95, 1.95, 5.55] { k.ibeam([x, 0.34, -3.3], [x, 0.34, 3.3], 0.36, 0.56, d.cast); }
        k.taper([0.0, 0.62, 0.05], [11.7, 7.3], [0.0, 3.40, 0.20], [11.9, 7.4], d.plate);
        k.taper([0.0, 3.40, 0.20], [11.9, 7.4], [0.0, 5.55, 0.45], [10.3, 6.2], d.plate).band(F::Top, 0.0, 0.2, S::SOOTED);
        k.cube([0.0, 0.58, 0.0], [10.9, 0.10, 6.7], S::SOOTED);
        // (what one sees from below, when it gapes: a palate)
        for i in 0..6 { let z = -2.6 + i as f32 * 0.62; grown(k, &[([-2.9, 0.10, z], 0.10), ([-1.5, 0.34, z + 0.05], 0.13), ([0.0, 0.42, z + 0.08], 0.14), ([1.5, 0.34, z + 0.05], 0.13), ([2.9, 0.10, z], 0.10)], 6, d.bone); }
        for x in [-1.30f32, 1.30] { k.lathe([x, 0.62, 0.15], [0.0, -1.0, 0.0], &[[0.62, 0.0], [0.62, 0.16], [0.46, 0.24], [0.46, 0.42], [0.37, 0.50]], 12, S::IRON); for i in 0..6 { let a = i as f32 / 6.0 * TAU; k.bolt([x + a.cos() * 0.54, 0.46, 0.15 + a.sin() * 0.54], [0.0, -1.0, 0.0], 0.055, S::STEEL); } }
        // -------------------------------------------------------------- ribs of iron outside, as a boiler has that is afraid of bursting
        for x in [-5.75f32, -3.9, 3.9, 5.75] { k.beam([x, 0.62, 3.78], [x, 3.4, 3.96], 0.22, 0.20, d.cast); k.beam([x * 0.985, 3.4, 3.96], [x * 0.86, 5.6, 3.62], 0.20, 0.18, d.cast); }
        for (x, o) in [(-5.92f32, -1.0f32), (5.92, 1.0)] {
            for z in [-3.2f32, -0.9, 1.5, 3.4] { k.beam([x, 0.62, z], [x + o * 0.10, 3.4, z], 0.20, 0.22, d.cast); k.beam([x + o * 0.10, 3.4, z], [x - o * 0.72, 5.6, z * 0.86 + 0.25], 0.18, 0.20, d.cast); }
            k.rivets([x + o * 0.03, 2.1, -3.4], [x + o * 0.03, 2.1, 3.5], [o, 0.0, 0.0], 16, 0.045, S::STEEL);
        }
        // -------------------------------------------------------------- the ways in which the jaw goes up and down
        for x in [-3.36f32, 3.36] {
            k.tube([x, -4.72, 2.02], [x, 0.6, 2.02], 0.125, 9, S::ROD);
            k.lathe([x, -4.86, 2.02], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.24, 0.06], [0.24, 0.20], [0.14, 0.28]], 9, S::IRON);
            for (a, b) in [([x - 0.72, 0.0, 1.30], [x + 0.72, 0.0, 1.30]), ([x - 0.72, 0.0, 2.74], [x + 0.72, 0.0, 2.74]), ([x - 0.72, 0.0, 1.30], [x - 0.72, 0.0, 2.74]), ([x + 0.72, 0.0, 1.30], [x + 0.72, 0.0, 2.74])] { k.beam(a, b, 0.17, 0.26, d.cast); }
            // (and what it hangs in, when it is down: a joint like that before an ear)
            grown(k, &[([x * 1.18, 1.5, 0.6], 0.34), ([x * 1.24, 0.5, 1.4], 0.40), ([x * 1.18, -0.30, 2.1], 0.33), ([x * 1.05, -0.46, 2.75], 0.20)], 8, d.bone);
        }
        // -------------------------------------------------------------- the lip, and in it the upper teeth
        let lip: Vec<(P3, f32)> = [-84.0f32, -60.0, -34.0, -12.0, 12.0, 34.0, 60.0, 84.0].iter().map(|a| { let [x, z] = arch(*a, 3.75, 3.25); ([x, 0.10 + 0.10 * (a.to_radians().cos()), z], 0.33 + 0.09 * a.to_radians().cos()) }).collect();
        grown_soft(k, &lip, 2, 9, d.bone);
        let n = 13;
        for i in 0..n {
            let a = (i as f32 + 0.5) / n as f32 * 160.0 - 80.0;
            let [x, z] = arch(a, 3.68, 3.20);
            let eye = matches!(i, 3 | 9);
            let long = if eye { 1.42 } else { 0.92 + 0.22 * k.dice.f() };
            // (one is gone, and one has been filled)
            if i == if tue { 5 } else { 8 } { tooth(k, [x, -0.18, z], -1.0, 0.30, 0.20, [0.0, 0.0], d.bone); continue; }
            tooth(k, [x, -0.14, z], -1.0, long, if eye { 0.27 } else { 0.235 }, [-x * 0.03, 0.10], if i == if tue { 9 } else { 6 } { d.bright } else { d.bone });
        }
        // -------------------------------------------------------------- the face: a nose that is only a hole, two cheek bones, two eyes of which one has been repaired
        k.beam([-0.36, 2.55, -3.74], [-0.22, 1.35, -3.66], 0.30, 0.10, S::BLACK_IRON.lit(0.15));
        k.beam([0.36, 2.55, -3.74], [0.22, 1.35, -3.66], 0.30, 0.10, S::BLACK_IRON.lit(0.15));
        grown(k, &[([0.0, 4.75, -3.95], 0.40), ([0.0, 3.60, -4.14], 0.30), ([0.0, 2.75, -4.08], 0.20), ([0.02, 2.40, -3.86], 0.12)], 7, d.bone);
        k.both(|k| { grown(k, &[([0.92, 1.02, -3.66], 0.24), ([0.76, 1.95, -3.86], 0.17), ([0.62, 2.75, -3.90], 0.13)], 6, d.bone); });
        k.both(|k| { grown_soft(k, &[([2.72, 0.30, -3.50], 0.24), ([3.50, 1.16, -3.92], 0.34), ([4.85, 1.72, -3.72], 0.38), ([6.02, 1.90, -2.2], 0.32), ([6.24, 1.62, 0.10], 0.27), ([5.75, 0.72, 1.55], 0.36)], 2, 8, d.bone); });
        for (i, (x, y, r)) in [(2.72f32 * q, 3.42f32, 1.22f32), (-2.62 * q, 3.24, 0.96)].into_iter().enumerate() {
            k.lathe([x, y, -3.58], [0.0, 0.0, -1.0], &[[r * 1.26, 0.0], [r * 1.30, 0.22], [r * 1.18, 0.50], [r * 0.96, 0.44], [r * 0.92, 0.18]], 18, d.cast);
            for b in 0..10 { let a = b as f32 / 10.0 * TAU; k.bolt([x + a.cos() * r * 1.13, y + a.sin() * r * 1.13, -4.04], [0.0, 0.0, -1.0], 0.060, S::STEEL); }
            k.tube([x, y, -3.70], [x, y, -3.80], r * 0.95, 18, S::GLASS);
            k.part(&format!("glow.eye{i}"), [x, y, -3.80], |k| {
                // (deep behind the glass a lamp, not in the middle of it: one does not know where it looks)
                let (x, y) = (if i == 0 { -0.16 } else { 0.10 } * r * q, -0.10 * r);
                k.lathe([x, y, 0.0], [0.0, 0.0, -1.0], &[[r * 0.21, 0.0], [r * 0.21, 0.04], [r * 0.11, 0.09]], 10, d.lamp);
                for (a, b) in [([-0.86f32, 0.30f32], [0.80f32, 0.44f32]), ([-0.70, -0.56], [0.88, -0.22])] { k.beam([a[0] * r, a[1] * r, -0.05], [b[0] * r, b[1] * r, -0.05], 0.022, 0.022, S::RUSTED); }
                k.lamp([x, y, -0.34], d.rgb, if i == 0 { 8.5 } else { 5.0 });
            });
            // (a lid: half a disc of plate, that comes down behind the ring. The other has been given the grating of a drain)
            k.part(&format!("lid{i}"), [x, y + r * 0.92, -3.93], |k| {
                let ring: Vec<[f32; 2]> = (0..=12).map(|a| { let a = a as f32 / 12.0 * PI; [a.cos() * r * 1.02, a.sin() * r * 1.02] }).chain([[-r * 1.02, -r * 0.10], [r * 1.02, -r * 0.10]]).collect();
                k.plate([0.0; 3], &ring, 0.05, d.plate);
                k.cube([0.0, -r * 0.08, -0.04], [r * 2.0, 0.09, 0.07], S::IRON);
            });
            if i == 1 { for b in -2i32..=2 { let v = b as f32 * 0.36; k.beam([x + v, y - r * 0.95 * (1.0 - v * v).max(0.1).sqrt(), -4.10], [x + v, y + r * 0.95 * (1.0 - v * v).max(0.1).sqrt(), -4.10], 0.07, 0.05, S::RUSTED); } }
        }
        // -------------------------------------------------------------- brows, that do not agree; and who it is
        k.cube_r([3.05 * q, 5.02, -3.86], [6.0, 0.62, 0.86], [0.0, 0.0, 5.0 * q], d.cast);
        k.cube_r([-3.0 * q, 4.86, -3.80], [5.9, 0.56, 0.80], [0.0, 0.0, -1.5 * q], d.cast);
        k.rivets([0.6 * q, 5.0, -4.30], [5.6 * q, 5.24, -4.30], [0.0, 0.0, -1.0], 9, 0.055, S::STEEL);
        for x in [-1.5f32, 1.5] { k.beam([x - 0.3, 6.62, -3.20], [x - 0.3, 5.0, -3.70], 0.05, 0.05, S::IRON); }
        k.cube_r([-0.3, 5.98, -3.44], [4.7, 0.98, 0.06], [-14.0, 0.0, 1.4], d.card).kept(F::Front, if tue { "TUESDAY" } else { "MONDAY" }, 3, d.ink);
        // -------------------------------------------------------------- on the skull: what it keeps its strength in. No two of them are as large, and one of them is a weight that goes up and down
        let dome = |k: &mut Bench, at: P3, r: f32, h: f32, m: Stuff| {
            k.lathe(at, [0.0, 1.0, 0.0], &[[r, 0.0], [r, h * 0.12], [r * 1.05, h * 0.13], [r * 1.05, h * 0.18], [r, h * 0.19], [r, h * 0.66], [r * 1.05, h * 0.67], [r * 1.05, h * 0.72], [r * 0.94, h * 0.80], [r * 0.66, h * 0.93], [r * 0.24, h]], 16, m);
            k.lathe([at[0], at[1] + h * 0.98, at[2]], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.10, 0.14], [0.20, 0.17], [0.20, 0.25], [0.05, 0.28]], 8, S::IRON);
        };
        dome(k, [-3.75 * q, 5.45, -0.50], 1.34, 2.35, if tue { S::PLATE } else { S::TANK });
        dome(k, [-0.95 * q, 5.45, 1.20], 0.92, 2.55, d.plate);
        dome(k, [4.10 * q, 5.45, 0.95], 1.02, 1.75, S::COPPER);
        k.lathe([1.75 * q, 5.45, -0.35], [0.0, 1.0, 0.0], &[[0.62, 0.0], [0.62, 0.55], [0.50, 0.62], [0.50, 0.70], [0.30, 0.74]], 12, d.cast);
        k.part("weight", [1.75 * q, 6.15, -0.35], |k| {
            k.tube([0.0, -0.9, 0.0], [0.0, 0.55, 0.0], 0.24, 10, S::ROD);
            for (i, (r, h)) in [(1.16f32, 0.36f32), (1.16, 0.36), (1.05, 0.30)].into_iter().enumerate() { let y = 0.55 + 0.37 * i as f32; k.tube([0.0, y, 0.0], [0.0, y + h - 0.01, 0.0], r, 14, if i == 1 { S::RUSTED } else { d.cast }); }
            k.lathe([0.0, 1.57, 0.0], [0.0, 1.0, 0.0], &[[0.22, 0.0], [0.10, 0.06], [0.10, 0.12], [0.19, 0.16], [0.19, 0.22], [0.06, 0.26]], 8, S::STEEL);
        });
        // (tubes from the one to the other, and down into the head)
        k.main_pipe(&[[-2.55 * q, 6.55, 0.05], [-1.85 * q, 6.85, 0.75], [-1.45 * q, 6.85, 0.95]], 0.17, S::COPPER_PIPE);
        k.main_pipe(&[[-0.10 * q, 6.30, 1.35], [1.60 * q, 6.30, 1.95], [3.20 * q, 6.30, 1.30]], 0.13, S::IRON);
        k.main_pipe(&[[-4.85 * q, 6.70, 0.20], [-5.55 * q, 6.30, 1.00], [-6.15 * q, 4.80, 1.90], [-6.30 * q, 0.20, 2.10], [-6.10 * q, -1.10, 1.55]], 0.19, d.cast);
        if tue {
            // a chimney, a little out of true
            k.lathe([-0.2 * q, 5.45, 2.55], [-0.02 * q, 1.0, 0.02], &[[0.46, 0.0], [0.40, 0.5], [0.36, 2.30], [0.44, 2.34], [0.44, 2.50], [0.30, 2.52]], 12, S::SOOTED);
            k.socket("air.smoke", [-0.25 * q, 8.0, 2.6], [0.0, 1.0, 0.0]);
            k.socket("air.embers", [0.5 * q, 1.6, -3.9], [0.0, 1.0, -0.6]);
        } else {
            // it sweats: a gutter under the eye, and a spout, out of which it drips
            k.beam([1.4 * q, 1.96, -4.12], [4.1 * q, 1.86, -4.22], 0.16, 0.07, S::COPPER);
            k.pipe(&[[4.1 * q, 1.86, -4.22], [4.55 * q, 1.60, -4.26], [4.62 * q, 0.40, -4.20]], 0.05, 6, S::COPPER_PIPE);
            k.socket("air.water", [4.62 * q, 0.38, -4.20], [0.0, -1.0, 0.0]);
            k.socket("air.steam", [-1.3, 0.2, -0.2], [0.0, -0.4, -1.0]);
            k.socket("air.steam.2", [-0.4 * q, 1.4, -3.9], [0.0, -0.2, -1.0]);
        }
        // -------------------------------------------------------------- a gallery round one side of it, a ladder down, a door no larger than a door, and a lamp over it: for whoever climbs up there
        k.cube([6.62 * q, 0.10, 0.45], [0.92, 0.07, 6.0], S::GRATE);
        for z in [-2.2f32, 0.4, 3.0] { k.beam([5.9 * q, -0.20, z], [6.95 * q, 0.06, z], 0.07, 0.07, S::IRON); }
        k.railing([7.02 * q, 0.13, -2.5], [7.02 * q, 0.13, 3.4], 1.05, S::WARNING);
        k.railing([6.20 * q, 0.13, -2.52], [7.02 * q, 0.13, -2.52], 1.05, S::WARNING);
        k.cube([6.0 * q, 1.12, 2.1], [0.10, 1.90, 0.80], S::ENAMEL_GREEN).panel(F::Sides, 0.06);
        k.ladder([6.55 * q, -8.85, 3.66], 9.95, 0.42, [0.0, 0.0, -1.0], S::WARNING);
        for x in [-0.21f32, 0.21] { k.beam([6.55 * q + x, 0.10, 3.36], [6.55 * q + x, 0.10, 3.70], 0.05, 0.05, S::WARNING); }
        k.part("glow.door", [5.99 * q, 2.36, 2.1], |k| k.cage_lamp([0.0; 3], [q, -0.5, 0.0], 0.085, if black { S::LAMP_COLD } else { S::LAMP_AMBER }, if black { [0.6, 0.8, 1.0] } else { [1.0, 0.70, 0.36] }, 2.8));
        // -------------------------------------------------------------- and far back in its mouth a light that one sees when it gapes
        k.part("glow.throat", [0.0, -0.10, 1.35], |k| { k.lathe([0.0, 0.62, 0.0], [0.0, -1.0, 0.0], &[[0.10, 0.0], [0.26, 0.10], [0.40, 0.40], [0.30, 0.72], [0.10, 0.90]], 10, d.bone); k.lathe([0.0, -0.20, 0.0], [0.0, -1.0, 0.0], &[[0.24, 0.0], [0.26, 0.12], [0.12, 0.26]], 8, d.lamp); k.lamp([0.0, -0.75, -0.3], d.rgb, 8.0); });
        for i in 0..4 { k.socket(&format!("hip.{i}"), [FEET[i][0], HIP, FEET[i][1]], [0.0, -1.0, 0.0]); }
    });
    crown
}

/// One of the four: a thigh that hangs on the head, and a shin that stands on its shoe. The two in front bend forward, the two behind backward.
fn leg(k: &mut Bench, s: &Spec, d: &Dress, crown: Id, i: usize) {
    let (tue, q) = (tuesday(s), hand(s));
    let [x, z] = FEET[i];
    let f = if z < 0.0 { 1.0f32 } else { -1.0 };
    let wrong = i == if q > 0.0 { 1 } else { 0 };
    let a = leans(0.0);
    let o = x.signum();
    let thigh = k.on(crown, |k| k.part_r(&format!("thigh.{i}"), [x, HIP, z], [f * a, 0.0, 0.0], |k| {
        k.tube([-0.80, 0.0, 0.0], [0.80, 0.0, 0.0], 0.50, 12, d.cast);
        for c in [-1.0f32, 1.0] { k.tube([c * 0.80, 0.0, 0.0], [c * 0.92, 0.0, 0.0], 0.30, 10, S::STEEL); }
        if wrong && !tue {
            k.girder([0.0, -0.30, 0.0], [0.0, -ONE + 0.10, 0.0], 0.92, 0.15, S::RUSTED);
            k.cube([0.0, -0.55, 0.0], [1.10, 0.10, 1.10], S::IRON);
        } else if wrong {
            // (a boiler, out of something that ran on rails)
            k.lathe([0.0, -0.25, 0.0], [0.0, -1.0, 0.0], &[[0.30, 0.0], [0.62, 0.14], [0.66, 0.40], [0.66, 1.90], [0.70, 1.92], [0.70, 2.10], [0.66, 2.12], [0.62, 3.60], [0.40, 4.02], [0.30, 4.30]], 14, S::PLATE);
            k.ring([0.0, -1.40, 0.0], 12, 0.66, |k, _| k.bolt([0.0; 3], [0.0, 0.0, -1.0], 0.045, S::STEEL));
            k.lathe([o * 0.55, -2.9, 0.0], [o, 0.2, 0.0], &[[0.16, 0.0], [0.16, 0.24], [0.26, 0.26], [0.26, 0.34]], 9, S::BRASS);
        } else {
            grown_soft(k, &[([0.0, 0.10, 0.0], 0.52), ([0.06 * o, -0.70, 0.04], 0.44), ([0.05 * o, -1.90, -0.10 * f], 0.31), ([0.0, -3.30, -0.08 * f], 0.33), ([0.0, -4.30, 0.0], 0.47), ([0.0, -ONE, 0.0], 0.42)], 3, 11, d.bone);
            k.tube([0.05 * o, -1.55, -0.07 * f], [0.05 * o, -1.90, -0.09 * f], 0.40, 11, S::IRON);
            // sinews outside, and one that has been replaced by a wire rope
            k.tendons([o * 0.52, -0.35, 0.12], [o * 0.46, -4.20, 0.26], [o * 0.46, -4.20, -0.26], 3, 0.050, if s.house == 1 { S::SINEW_DARK } else { S::SINEW });
        }
    }));
    let shin = k.on(thigh, |k| k.part_r(&format!("shin.{i}"), [0.0, -ONE, 0.0], [-2.0 * f * a, 0.0, 0.0], |k| {
        // the knee, and its cap
        k.tube([-0.66, 0.0, 0.0], [0.66, 0.0, 0.0], 0.46, 12, S::IRON);
        for c in [-1.0f32, 1.0] { k.tube([c * 0.66, 0.0, 0.0], [c * 0.78, 0.0, 0.0], 0.27, 10, S::STEEL); }
        if !wrong || tue { k.loft(&[([0.0, 0.52, -0.42 * f], [0.40, 0.22], 2.2), ([0.0, 0.16, -0.62 * f], [0.84, 0.34], 2.4), ([0.0, -0.22, -0.60 * f], [0.78, 0.32], 2.4), ([0.0, -0.60, -0.40 * f], [0.30, 0.20], 2.2)], [0.0, 1.0, 0.0], 9, d.bone); }
        if wrong && !tue {
            k.girder([0.0, -0.20, 0.0], [0.0, -ONE + 0.30, 0.0], 0.80, 0.14, S::RUSTED);
            k.beam([0.0, -ONE + 0.42, 0.0], [0.0, -ONE - 0.02, 0.0], 0.66, 0.50, S::IRON);
        } else if wrong {
            for (x, r, m) in [(-0.26f32, 0.17f32, S::COPPER_PIPE), (0.10, 0.23, S::IRON), (0.40, 0.12, S::COPPER_PIPE)] { k.main_pipe(&[[x, -0.30, 0.0], [x * 1.1, -1.6, 0.06], [x * 0.9, -ONE + 0.52, 0.0]], r, m); }
            k.beam([0.0, -ONE + 0.60, 0.0], [0.0, -ONE - 0.02, 0.0], 0.70, 0.50, S::IRON);
            for y in [-1.3f32, -3.1] { k.cube([0.06, y, 0.03], [1.02, 0.12, 0.60], S::IRON); }
        } else {
            grown_soft(k, &[([0.0, 0.10, 0.0], 0.44), ([-0.05 * o, -0.80, -0.06 * f], 0.34), ([-0.04 * o, -2.20, -0.10 * f], 0.25), ([0.0, -3.60, -0.02 * f], 0.28), ([0.0, -ONE + 0.30, 0.0], 0.42), ([0.0, -ONE - 0.02, 0.0], 0.38)], 3, 10, d.bone);
            // the thin one beside it
            grown_soft(k, &[([o * 0.42, -0.20, 0.10 * f], 0.17), ([o * 0.52, -1.90, 0.16 * f], 0.10), ([o * 0.46, -3.50, 0.10 * f], 0.12), ([o * 0.42, -ONE + 0.25, 0.0], 0.19)], 3, 7, d.bone);
        }
    }));
    // ---- what takes the blow: a ram behind it, from the thigh to the shin
    k.ram_between(&format!("shock.{i}"), thigh, [-0.52 * o, -2.3, 0.50 * f], shin, [-0.52 * o, -1.9, 0.46 * f], 0.155, 2.35);
}

/// The jaw, and in the middle of it the die. Its own nought is the edge of that; the teeth stand up.
fn ram(k: &mut Bench, s: &Spec, d: &Dress) -> Id {
    let tue = tuesday(s);
    k.part("jaw", [0.0, UP, 0.0], |k| {
        // ---- the die: a block with a hollow in it, and the hollow is a brick, or a bar
        let (x, z) = if tue { (0.70f32, 0.17f32) } else { (0.345, 0.265) };
        let (w, h) = (0.90f32, 0.76f32);
        let m = S::STEEL.rust(0.10, 6.0);
        for o in [-1.0f32, 1.0] {
            let (a, b) = (o * w, o * (x + 0.07));
            let (lo, hi) = (a.min(b), a.max(b));
            let i = |v: f32| o * v;
            let (tl, th) = (i(w).min(i(x)), i(w).max(i(x)));
            k.hull([[lo, 0.0, -h], [hi, 0.0, -h], [hi, 0.0, h], [lo, 0.0, h], [tl, DEEP, -h], [th, DEEP, -h], [th, DEEP, h], [tl, DEEP, h]], m);
            let (a, b) = (o * h, o * (z + 0.07));
            let (lo, hi) = (a.min(b), a.max(b));
            let (tl, th) = (i(h).min(i(z)), i(h).max(i(z)));
            k.hull([[-x - 0.07, 0.0, lo], [x + 0.07, 0.0, lo], [x + 0.07, 0.0, hi], [-x - 0.07, 0.0, hi], [-x, DEEP, tl], [x, DEEP, tl], [x, DEEP, th], [-x, DEEP, th]], m);
        }
        k.cube([0.0, DEEP + 0.16, 0.0], [w * 2.0, 0.32, h * 2.0], S::STEEL.rust(0.16, 6.0)).stencil(F::Front, [0.10, 0.08], if tue { "II" } else { "I" }, 1, 0x2A2624);
        k.taper([0.0, 0.60, 0.0], [2.05, 1.76], [0.0, 1.02, 0.0], [2.44, 2.02], d.cast);
        for (bx, bz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { k.tube([bx * 1.02, 0.50, bz * 0.88], [bx * 1.02, 0.74, bz * 0.88], 0.10, 6, S::STEEL); }
        // ---- it hangs in a web of iron between the two halves of the jaw
        k.taper([0.0, 1.02, 0.0], [2.44, 2.02], [0.0, 1.50, 0.0], [2.90, 1.34], d.cast);
        for o in [-1.0f32, 1.0] {
            k.hull([[(o * 1.2f32).min(o * 3.25), 1.44, -0.50], [(o * 1.2f32).max(o * 3.25), 1.44, -0.50], [(o * 1.2f32).max(o * 3.25), 1.44, 0.50], [(o * 1.2f32).min(o * 3.25), 1.44, 0.50], [(o * 1.2f32).min(o * 3.25), 2.20, -0.36], [(o * 1.2f32).max(o * 3.25), 2.20, -0.36], [(o * 1.2f32).max(o * 3.25), 2.20, 0.36], [(o * 1.2f32).min(o * 3.25), 2.20, 0.36]], d.cast);
            for r in 0..3 { let x = o * (1.60 + 0.55 * r as f32); k.taper([x, 1.50, 0.0], [0.13, 1.30], [x, 2.44, 0.0], [0.11, 0.74], d.cast); }
            k.lathe([o * 1.30, 2.10, 0.15], [0.0, 1.0, 0.0], &[[0.42, 0.0], [0.42, 0.30], [0.30, 0.38]], 10, S::IRON);
        }
        k.cube([0.0, 1.86, 0.0], [2.70, 0.72, 0.92], d.cast).panel(F::Sides, 0.08);
        // ---- the jaw itself, in one piece, from the one joint round the chin to the other
        let mut v: Vec<(P3, f32)> = vec![];
        for o in [-1.0f32, 1.0] {
            let half = [([o * 3.36, 5.30, 2.02], 0.30f32), ([o * 3.44, 4.60, 1.98], 0.33), ([o * 3.60, 3.20, 1.78], 0.46), ([o * 3.52, 2.05, 1.30], 0.60), ([o * 3.28, 1.52, 0.10], 0.58), ([o * 2.62, 1.36, -1.45], 0.52), ([o * 1.45, 1.26, -2.72], 0.52)];
            if o < 0.0 { v.extend(half); v.push(([0.0, 1.18, -3.10], 0.60)); } else { v.extend(half.into_iter().rev()); }
        }
        grown_soft(k, &v, 3, 11, d.bone);
        // (the spur before the joint; and the chin, that has been broken once and is held by a clamp)
        k.both(|k| { grown(k, &[([3.56, 3.10, 1.45], 0.40), ([3.54, 4.10, 0.92], 0.27), ([3.50, 4.72, 0.62], 0.13)], 8, d.bone); });
        k.lathe([0.95, 1.20, -2.94], [1.0, 0.03, 0.36], &[[0.68, -0.16], [0.72, -0.13], [0.72, 0.13], [0.68, 0.16]], 12, S::IRON);
        for a in [40.0f32, 140.0, 220.0, 320.0] { let (sn, c) = a.to_radians().sin_cos(); k.tube([0.80, 1.20 + 0.74 * sn, -2.99 + 0.72 * c], [1.10, 1.21 + 0.74 * sn, -2.88 + 0.72 * c], 0.085, 6, S::STEEL); }
        for x in [-3.36f32, 3.36] { k.tube([x, 4.72, 2.02], [x, 5.40, 2.02], 0.38, 11, S::IRON); }
        // ---- its teeth, that stand behind the upper ones when it is shut
        let n = 12;
        for i in 0..n {
            let a = (i as f32 + 0.5) / n as f32 * 146.0 - 73.0;
            let [x, z] = arch(a, 3.10, 2.42);
            let eye = matches!(i, 3 | 8);
            let long = if eye { 1.30 } else { 0.86 + 0.24 * k.dice.f() };
            let y = 1.62 + 0.24 * a.to_radians().sin().abs();
            if i == if tue { 7 } else { 4 } { tooth(k, [x, y, z], 1.0, 0.34, 0.22, [0.0, 0.0], d.bone); continue; }
            tooth(k, [x, y, z], 1.0, long, if eye { 0.27 } else { 0.23 }, [x * 0.02, -0.08], if i == if tue { 2 } else { 9 } { S::STEEL } else { d.bone });
        }
    })
}

/// The bed on which they are struck, on its wheels at the end of the tongue; and on it two hands, that go wherever it goes, and are never under it when it matters.
fn bed(k: &mut Bench, s: &Spec, d: &Dress) {
    let tue = tuesday(s);
    let top = BED - ANVIL;
    let bed = k.part("bed", [0.0, ANVIL, OUT], |k| {
        k.cube([0.0, top - 0.09, 0.0], [1.96, 0.18, 1.80], S::STEEL.rust(0.10, 7.0)).band(F::Sides, 0.10, 0.08, S::HAZARD);
        for o in [-1.0f32, 1.0] {
            k.cube([o * 1.18, top - 0.10, 0.92], [0.64, 0.15, 0.64], d.cast);
            k.cube([o * 0.90, top - 0.11, 0.70], [0.20, 0.13, 1.00], d.cast);
            for z in [-0.62f32, 0.62] { k.tube([o * 0.68, 0.065, z], [o * 0.78, 0.065, z], 0.065, 8, S::IRON); }
        }
        k.cube([0.0, top - 0.16, 1.02], [0.70, 0.10, 0.26], S::IRON);
        // (where the hollow comes down, it has been worn as bright as a spoon)
        k.part("hearth", [0.0, top + 0.002, 0.0], |k| { k.cube([0.0; 3], if tue { [1.42, 0.010, 0.36] } else { [0.70, 0.010, 0.54] }, S::BLADE); });
    });
    k.on(bed, |k| for (n, o) in [("left", -1.0f32), ("right", 1.0)] {
        k.bare = true;
        let a = k.arm(n, [o * 1.24, top + 0.02, 0.95], [0.0; 3], Size { upper: 1.50, fore: 1.48, heft: 0.165 }, if s.house == 1 { Look::Insect } else { Look::Bone }, Tool::Hand(0.36));
        k.at_home(a, [-o * 0.44, 0.10, -1.50], [0.0, -0.85, -0.50]);
        k.bare = false;
    });
}
/// Where the Ringer has his pulpit, from the side that is his.
const PULPIT: P3 = [2.95, 2.16, -4.25];
/// The rope, where it is not being pulled; and how far he pulls it.
const ROPE: P3 = [3.55, 3.12, -4.85];
const PULL: f32 = 0.60;
const LEVER: f32 = 1.10;

/// The Ringer: a small pulpit on a stalk, out of the one front shoe, with a sounding board over it and a lamp; and the end of a bell rope, that goes up to its lip. He has been given a hand for that.
fn pulpit(k: &mut Bench, s: &Spec, d: &Dress, crown: Id) {
    let q = hand(s);
    let at = |p: P3| [p[0] * q, p[1], p[2]];
    grown_soft(k, &[(at([4.12, 0.80, -3.45]), 0.24), (at([4.02, 1.45, -3.92]), 0.17), (at([3.58, 1.90, -4.22]), 0.125), (at([2.98, 2.12, -4.25]), 0.15)], 3, 8, d.bone);
    k.tendons(at([4.10, 1.30, -3.70]), at([3.10, 2.08, -4.10]), at([3.10, 2.08, -4.36]), 2, 0.022, S::SINEW_DARK);
    k.part("pulpit", at(PULPIT), |k| {
        k.lathe([0.0, -0.08, 0.0], [0.0, 1.0, 0.0], &[[0.13, 0.0], [0.27, 0.07], [0.34, 0.16], [0.37, 0.46], [0.41, 0.48], [0.41, 0.54], [0.36, 0.56]], 12, if s.house == 1 { S::PLATE_DARK } else { S::ENAMEL_GREEN });
        for a in [40.0f32, 140.0, 220.0, 320.0] { let (sn, c) = a.to_radians().sin_cos(); k.beam([sn * 0.365, 0.02, c * 0.365], [sn * 0.385, 0.40, c * 0.385], 0.035, 0.025, d.bright); }
        for x in [-0.27f32, 0.27] { k.gut(&[(Vec3::new(x, 0.42, 0.26), 0.028), (Vec3::new(x * 1.25, 0.90, 0.34), 0.020), (Vec3::new(x * 0.9, 1.40, 0.20), 0.026)], 6, d.bone); }
        k.lathe([0.0, 1.36, 0.02], [0.0, 1.0, 0.0], &[[0.44, -0.04], [0.49, 0.0], [0.45, 0.05], [0.30, 0.15], [0.17, 0.30], [0.12, 0.42], [0.04, 0.50]], 12, d.bright);
        super::throat::throat_in(k, 0, [0.0, 0.70, 0.0], true, s.house);
        k.part("glow.desk", [0.0, 1.27, -0.30], |k| { k.cone([0.0, 0.05, 0.02], [0.0, -0.05, -0.02], 0.035, 0.085, 8, S::IRON); k.tube([0.0, 0.10, 0.04], [0.0, 0.03, 0.02], 0.018, 5, S::IRON); k.cube([0.0, -0.045, -0.018], [0.075, 0.03, 0.075], if s.house == 1 { S::LAMP_COLD } else { S::LAMP_AMBER }); k.lamp([0.0, -0.12, -0.10], if s.house == 1 { [0.70, 0.86, 1.0] } else { [1.0, 0.76, 0.44] }, 4.6); });
        k.dial("count", [0.0, 0.19, -0.365], [0.0, 0.0, -1.0], 0.115);
    });
    // ---- the end of the rope, and the hand that is laid round it (what a hand holds has to have been made before it)
    let sally = k.part("sally", at(ROPE), |k| {
        k.gut(&[(Vec3::new(0.0, 0.34, 0.0), 0.016), (Vec3::new(0.0, 0.26, 0.0), 0.038), (Vec3::new(0.0, 0.0, 0.0), 0.044), (Vec3::new(0.0, -0.26, 0.0), 0.038), (Vec3::new(0.0, -0.34, 0.0), 0.016)], 7, S::WEBBING);
        k.gut(&[(Vec3::new(0.0, -0.33, 0.0), 0.015), (Vec3::new(0.02, -0.70, 0.02), 0.014), (Vec3::new(0.0, -0.98, 0.0), 0.024), (Vec3::new(0.0, -1.06, 0.0), 0.010)], 5, S::HIDE);
    });
    k.bare = true;
    let a = k.arm("ringer", at([3.66, 1.96, -4.20]), [0.0; 3], Size { upper: 0.64, fore: 0.62, heft: 0.062 }, Look::Bone, Tool::Hand(0.17));
    k.at_home(a, [ROPE[0] * q - 3.66 * q, ROPE[1] - 1.96, ROPE[2] + 4.20], [0.0, 0.0, -1.0]);
    k.bare = false;
    let tappet = k.on(crown, |k| {
        k.cube([ROPE[0] * q, 0.02, ROPE[2] + LEVER + 0.18], [0.36, 0.34, 0.40], S::IRON);
        k.part("tappet", [ROPE[0] * q, 0.02, ROPE[2] + LEVER], |k| {
            k.tube([-0.22, 0.0, 0.0], [0.22, 0.0, 0.0], 0.10, 8, S::STEEL);
            k.beam([0.0, 0.0, 0.0], [0.0, 0.0, -LEVER], 0.09, 0.15, S::IRON);
            k.tube([-0.08, 0.0, -LEVER], [0.08, 0.0, -LEVER], 0.10, 8, d.bright);
        })
    });
    k.strand("rope", (tappet, [0.0, -0.08, -LEVER], [0.0, -1.0, 0.0]), (sally, [0.0, 0.32, 0.0], [0.0, 1.0, 0.0]), 7.5, 4, 0.016, 5, false, [0.0, 0.0, 0.006], S::HIDE);
    taut(k);
}

// ------------------------------------------------------------------------------------------------ what it does of its own accord

/// How far the rope is down, so many beats after a blow.
fn pulls(u: f32) -> f32 {
    if u < 1.8 { 1.0 - ease(u / 1.8) } else { ease((u - 6.20) / 0.75) }
}
/// How far the head gives at a blow.
fn gives(u: f32) -> f32 {
    if u < 1.6 { 0.12 * ease(u / 0.06) * (1.0 - u / 1.6).powi(2) * (0.72 + 0.28 * (u * 11.0).cos()) } else { 0.0 }
}
/// How full the weight on its skull stands: it goes down with whatever is lifted, and is pumped up again.
fn fills(u: f32) -> f32 {
    if u < SHUT { 0.30 - 0.66 * ease((u - LIES) / (SHUT - LIES)) } else { -0.36 + 0.66 * ease((u - SHUT) / (GEAR - SHUT)) }
}
/// How far the eyes are shut: they do not like to look.
fn blinks(u: f32) -> f32 {
    ease((u - 7.55) / 0.35) + (1.0 - ease((u - 0.35) / 1.2)) * (u < 3.0) as u8 as f32
}
/// Which way each of the four bends.
const BENDS: [f32; 4] = [1.0, 1.0, -1.0, -1.0];

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let (s, c) = (n.seed as u64 ^ (sp.long as u64) << 9, n.clock);
    idle::knows(rig, p, n, [[-1.4, 1.35, -9.0], [1.4, 3.3, -6.3]]);
    let q = hand(sp);
    let u = (beat(n) - strikes(sp)).rem_euclid(GEAR);
    let weak = n.state.clamp(0.0, 1.0);
    let down = KNEELS * ease(weak) + gives(u) * (1.0 - weak);
    let far = UP - ANVIL;
    // ---- it strikes whether anybody lies there or not
    let y = stands(u, far, far);
    p.slide(rig.bone("jaw"), Vec3::Y * (y + (-far - y) * ease(weak * 1.4)));
    p.slide(rig.bone("crown"), Vec3::NEG_Y * down);
    if weak < 0.5 {
        p.slide(rig.bone(if tuesday(sp) { "falls.2" } else { "falls.1" }), Vec3::NEG_Y * if u < 1.0 { 1.0 } else { ((u - 7.9) / 0.1).max(0.0) });
        p.slide(rig.bone("shuts"), Vec3::NEG_Y * ((u - SHUT + 0.05) / 0.05).clamp(0.0, 1.0));
    }
    let a = leans(down) - leans(0.0);
    for i in 0..4 { p.turn(rig.bone(&format!("thigh.{i}")), Vec3::X, BENDS[i] * a); p.turn(rig.bone(&format!("shin.{i}")), Vec3::X, -2.0 * BENDS[i] * a); }
    p.slide(rig.bone("weight"), Vec3::Y * (fills(u) * (1.0 - weak) - 0.40 * weak));
    // ---- the Ringer has the rope in his hand, and looks at his dial; or at whoever has come
    pulled(rig, p, pulls(u) * (1.0 - weak));
    let sally = rig.bone("sally");
    p.reach[rig.arm("ringer")] = Some(holds_the_rope(sally));
    p.turn(rig.bone("count"), Vec3::NEG_Z, 135.0 - 270.0 * (u / GEAR));
    let near = since(n.clocks.near.max(n.clocks.stare), 0.8, 1.4);
    let him = Vec3::new(PULPIT[0] * q, PULPIT[1], PULPIT[2]);
    let to = n.eyes.map_or(0.0, |e| { let v = e - him; (-v.x).atan2(-v.z).to_degrees().clamp(-150.0, 150.0) });
    p.turn(rig.bone("pulpit"), Vec3::Y, to * near + (1.0 - near) * (q * 30.0 + 12.0 * stir(c * 0.13, s ^ 2)));
    super::throat::alive(rig, p, n, 0);
    // ---- two eyes, that shut when it falls; the light in its throat, that one sees when it gapes
    let open = (-y / far).clamp(0.0, 1.0);
    for (i, r) in [1.22f32, 0.96].into_iter().enumerate() {
        let shut = blinks(u).max(0.30 + 0.16 * stir(c * 0.21, s ^ (4 + i as u64)) + 0.55 * weak).clamp(0.0, 1.0);
        p.slide(rig.bone(&format!("lid{i}")), Vec3::NEG_Y * r * 0.90 * shut);
        p.lamp[lamp_on(rig, &format!("glow.eye{i}"))] *= (1.0 - 0.75 * shut) * (0.9 + 0.1 * stir(c * 2.3, s ^ 8)) * (1.0 - 0.8 * weak);
    }
    p.lamp[lamp_on(rig, "glow.throat")] *= (0.12 + 0.88 * open) * (0.85 + 0.15 * stir(c * 1.1, s ^ 11)) * (1.0 - 0.7 * weak);
    if tuesday(sp) {
        p.heat(rig.bone("hearth"), 0.22 + 0.40 * after(u, 3.5));
        for i in 0..3 { p.heat(rig.bone(&format!("hoop.{i}")), 0.62 + 0.06 * stir(c * 1.7, s ^ (20 + i as u64))); p.turn(rig.bone(&format!("hoop.{i}")), Vec3::X, 3.0 * stir(c * 0.8, s ^ (30 + i as u64)) + 6.0 * after(u, 1.2)); }
        p.lamp[lamp_on(rig, "glow.rack")] *= 0.75 + 0.25 * stir(c * 5.0, s ^ 12);
    }
    if n.t.is_none() { for b in ["load", "cake"] { p.grow[rig.bone(b) as usize] = Vec3::splat(GONE); } }
    berth_lives(rig, p, n);
    if n.t.is_none() {
        idle::acts(rig, sp, p, n, "tower", secs(16.0), &|q, i| act(q, rig, i));
        idle::notices(rig, sp, p, n, "tower", &|q| notice(q, rig));
    }
}
/// The rope is down by such a share of the way.
fn pulled(rig: &Rig, p: &mut Pose, much: f32) {
    p.slide(rig.bone("sally"), Vec3::NEG_Y * PULL * much);
    p.turn(rig.bone("tappet"), Vec3::X, -(PULL * much / LEVER).asin().to_degrees());
}
fn holds_the_rope(sally: Id) -> crate::rig::Reach {
    let (at, way) = (Spot::on(sally, [0.0, 0.02, 0.03]), Way::Dir(Vec3::new(0.0, 0.0, -1.0)));
    crate::rig::Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: 90.0, open: 0.12, shake: Vec3::ZERO }
}

/// The two hands lie on the bed and wait. They wipe it; they feel for a splinter; the one strokes the other; they drum with their fingers, on the beat.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let bed = rig.bone("bed");
    let top = BED - ANVIL;
    let (mut l, mut r) = (s.hand_at(rig.arm("left"), 0.4), s.hand_at(rig.arm("right"), 0.6));
    let flat = Way::Dir(Vec3::new(0.0, -0.8, -0.6));
    match i % 4 {
        0 => {
            // (from the middle outward, twice, and what it has found is let fall over the edge)
            s.point(&r, flat, 0.5);
            s.open(&r, 0.75, 0.4, Ease::Soft);
            for k in 0..2 {
                s.over(&mut r, Spot::on(bed, [-0.55, top + 0.05, -0.30 + 0.36 * k as f32]), 0.9, Ease::Soft, [0.0, 0.30, 0.0]);
                s.sound(r.t, "arm.mill.wipe", Spot::on(bed, [0.0, top, 0.0]), 0.35, 0.7 + 0.1 * k as f32);
                s.to(&mut r, Spot::on(bed, [0.95, top + 0.04, -0.30 + 0.36 * k as f32]), 1.1, Ease::Oil);
            }
            s.over(&mut r, Spot::on(bed, [1.35, top + 0.02, -0.35]), 0.6, Ease::Soft, [0.0, 0.2, 0.0]);
            s.roll(&r, 150.0, 0.4, Ease::Snap);
            s.wait(&mut r, 0.6);
            s.home(&mut r, 1.0);
        }
        1 => {
            for (n, h) in [&mut l, &mut r].into_iter().enumerate() {
                let o = if n == 0 { -1.0 } else { 1.0 };
                s.point(h, flat, 0.4);
                for k in 0..10 { h.t = secs(1.0 + 0.5 * k as f32) + 0.05 * n as f32; s.open(h, if k % 2 == 0 { 0.95 } else { 0.35 }, 0.12, Ease::Snap); if n == 0 { s.sound(h.t + 0.1, "arm.mill.finger", Spot::on(bed, [o * 0.8, top, -0.5]), 0.3, 1.0 + 0.1 * (k % 3) as f32); } }
                s.home(h, 0.8);
            }
        }
        2 => {
            // (the left lays itself on the back of the right)
            s.point(&r, flat, 0.5);
            s.to(&mut r, Spot::on(bed, [0.10, top + 0.06, -0.35]), 1.2, Ease::Soft);
            s.point(&l, flat, 0.5);
            s.to(&mut l, Spot::on(bed, [0.02, top + 0.20, -0.30]), 1.5, Ease::Soft);
            l.t += 0.3;
            for _ in 0..3 { s.to(&mut l, Spot::on(bed, [0.10, top + 0.20, -0.10]), 0.8, Ease::Soft); s.to(&mut l, Spot::on(bed, [0.02, top + 0.20, -0.34]), 0.7, Ease::Soft); }
            r.t = l.t;
            s.home(&mut l, 1.0);
            s.home(&mut r, 1.2);
        }
        _ => {
            // (one finger along the edge)
            s.point(&l, Way::Dir(Vec3::new(0.3, -0.9, -0.2)), 0.5);
            s.open(&l, 0.1, 0.3, Ease::Soft);
            s.to(&mut l, Spot::on(bed, [-0.90, top + 0.03, -0.80]), 1.0, Ease::Soft);
            s.to(&mut l, Spot::on(bed, [0.70, top + 0.03, -0.84]), 3.2, Ease::Oil);
            s.wait(&mut l, 0.5);
            s.home(&mut l, 1.3);
        }
    }
    s.end(secs(16.0));
}
/// Somebody has come: the one hand shows them how high the seat is, and pats it twice; the other lies open beside it.
fn notice(s: &mut Score, rig: &Rig) {
    let bed = rig.bone("bed");
    let top = BED - ANVIL;
    let (mut l, mut r) = (s.hand(rig.arm("left")), s.hand(rig.arm("right")));
    s.point(&l, Way::Dir(Vec3::new(0.2, -0.3, -1.0)), 0.6);
    s.open(&l, 0.9, 0.5, Ease::Soft);
    s.to(&mut l, Spot::on(bed, [-0.62, top + 0.34, -0.95]), 1.4, Ease::Soft);
    s.roll(&l, 170.0, 0.8, Ease::Soft);
    r.t = 0.8;
    s.point(&r, Way::Dir(Vec3::new(-0.2, -0.85, -0.4)), 0.6);
    s.open(&r, 0.7, 0.4, Ease::Soft);
    s.to(&mut r, Spot::on(bed, [0.10, top + 0.30, -0.10]), 1.2, Ease::Soft);
    for _ in 0..2 { s.to(&mut r, Spot::on(bed, [0.10, top + 0.05, -0.10]), 0.3, Ease::In); s.sound(r.t, "arm.mill.tap", Spot::on(bed, [0.1, top, -0.1]), 0.5, 0.7); s.to(&mut r, Spot::on(bed, [0.10, top + 0.22, -0.10]), 0.45, Ease::Out); }
    s.wait(&mut r, 1.0);
    s.end(12.0);
}

// ------------------------------------------------------------------------------------------------ with somebody under it

/// What a score moves.
struct It {
    q: f32,
    tue: bool,
    off: f32,
    jaw: Id,
    crown: Id,
    bed: Id,
    legs: [(Id, Id); 4],
    lids: [(Id, f32); 2],
    pulpit: Id,
    sally: Id,
    tappet: Id,
}
/// The middle of the die has so much to go to the bare anvil.
const FAR: f32 = UP - ANVIL;
impl It {
    fn of(rig: &Rig, sp: &Spec) -> It {
        let b = |n: &str| rig.bone(n);
        It { q: hand(sp), tue: tuesday(sp), off: strikes(sp), jaw: b("jaw"), crown: b("crown"), bed: b("bed"), legs: std::array::from_fn(|i| (b(&format!("thigh.{i}")), b(&format!("shin.{i}")))), lids: [(b("lid0"), 1.22), (b("lid1"), 0.96)], pulpit: b("pulpit"), sally: b("sally"), tappet: b("tappet") }
    }
    /// Between `a` and `b` it goes as it always goes. `lies(t)`: so much there is on the anvil at the blow at that second.
    fn goes(&self, s: &mut Score, j: &Job, a: f32, b: f32, lies: &dyn Fn(f32) -> f32) {
        const U: [f32; 31] = [0.0, 0.03, 0.05, 0.07, 0.10, 0.55, 0.75, 0.95, 1.14, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 4.91, 5.10, 5.30, 5.5, 5.8, 6.2, 6.6, 7.0, 7.2, 7.4, 7.55, 7.70, 7.82, 7.92, 8.0];
        let mut last = next(j, a, GEAR, self.off);
        while last > a + 1e-3 { last -= secs(GEAR); }
        while last < b {
            let (was, will) = (FAR - lies(last), FAR - lies(last + secs(GEAR)));
            for w in U.windows(2) {
                let (t0, t1) = (last + secs(w[0]), last + secs(w[1]));
                if t1 <= a + 1e-3 || t0 >= b - 1e-3 { continue; }
                let (t0, t1) = (t0.max(a), t1.min(b));
                let at = |t: f32| { let u = ((t - last) / BEAT).clamp(0.0, GEAR); if u >= GEAR - 1e-4 { -will } else { stands(u, was, will) } };
                if t0 <= a + 1e-3 && a <= 0.0 { s.set(self.jaw, Dof::Y, at(0.0)); }
                s.go(self.jaw, Dof::Y, t0, t1 - t0, at(t1), Ease::Line);
            }
            last += secs(GEAR);
        }
    }
    /// A blow: how loud it is to whoever stands there, and what flies about from it.
    fn falls(&self, s: &mut Score, t: f32, loud: f32, on: f32) {
        let at = Spot::at([0.0, ANVIL + on, 0.0]);
        s.sound(t, if self.tue { "arm.mill.tuesday" } else { "arm.mill.monday" }, at, loud, 1.0);
        s.cue(t, What::Jolt(0.75 * loud));
        for o in [-1.0f32, 1.0] { s.fx(t, 0.30, Fx::Dust, Spot::at([o * 1.0, ANVIL - 0.1, -0.4]), [o, 0.25, -0.5], 1.2 * loud); }
        if self.tue { s.fx(t, 0.35, Fx::Sparks, Spot::at([0.5, ANVIL + on + 0.05, -0.6]), [0.5, 0.35, -0.8], 1.1 * loud); s.fx(t + 0.05, 1.6, Fx::Embers, Spot::at([-0.5, ANVIL + 0.3, -0.5]), [-0.2, 1.0, -0.4], 0.7); } else { s.fx(t, 0.45, Fx::Water, Spot::at([-0.7, ANVIL + 0.06, -0.7]), [-0.6, 0.3, -0.8], 1.0 * loud); s.fx(t + 0.1, 1.5, Fx::Steam, Spot::at([0.7, ANVIL + 0.3, -0.3]), [0.6, 0.5, -0.5], 0.8); }
        s.sound(t + secs(SHUT), "arm.mill.teeth", Spot::at([0.0, 10.2, -3.0]), 0.6, if self.tue { 0.92 } else { 1.0 });
        s.sound(t + secs(LIES), if self.tue { "arm.mill.vent" } else { "arm.mill.hiss" }, Spot::at([0.0, CROWN + 0.4, 0.2]), 0.5, 0.6);
        s.hum_to(t + secs(LIES), secs(SHUT - LIES), "arm.on.mill.ram", Spot::On(self.jaw, Vec3::Y * 2.0), [0.35, 0.55], [0.55, 0.75]);
    }
    /// All of that from `a` on up to `b`, as often as it comes round. `lies`: how much is on the anvil then.
    fn beats(&self, s: &mut Score, j: &Job, a: f32, b: f32, lies: &dyn Fn(f32) -> f32) {
        let mut t = next(j, a, GEAR, self.off);
        while t < b - 0.02 { let v = lies(t); self.falls(s, t, if v > 0.3 { 0.92 } else { 0.8 }, v); t += secs(GEAR); }
    }
    /// The head, the legs, the eyes and the rope do only what is written for them: for when it does not go as it always goes.
    fn alone(&self, s: &mut Score) {
        for b in [self.crown, self.sally, self.tappet, self.lids[0].0, self.lids[1].0] { s.mine(b); }
        for (a, b) in self.legs { s.mine(a); s.mine(b); }
        for (l, r) in self.lids { s.set(l, Dof::Y, -r * 0.30); }
    }
    /// What goes with a blow, when it is written: the rope before it, the lids, the knees.
    fn with_a_blow(&self, s: &mut Score, t: f32, much: f32) {
        self.rope(s, t - secs(1.80), secs(0.75), 1.0);
        self.rope(s, t, secs(1.8), 0.0);
        for (l, r) in self.lids { s.go(l, Dof::Y, t - secs(0.45), secs(0.35), -r * 0.90, Ease::Soft); s.go(l, Dof::Y, t + secs(0.35), secs(1.2), -r * 0.30, Ease::Soft); }
        self.gives(s, t, 0.12 * much);
    }
    fn rope(&self, s: &mut Score, t: f32, long: f32, to: f32) {
        s.go(self.sally, Dof::Y, t.max(0.0), long, -PULL * to, Ease::Soft);
        s.go(self.tappet, Dof::RX, t.max(0.0), long, -(PULL * to / LEVER).asin().to_degrees(), Ease::Soft);
    }
    fn gives(&self, s: &mut Score, t: f32, far: f32) {
        let a = leans(far) - leans(0.0);
        let mut t = t;
        for (long, k, e) in [(0.07f32, 1.0f32, Ease::Out), (0.45, 0.25, Ease::Soft), (0.40, 0.38, Ease::Soft), (0.80, 0.0, Ease::Soft)] {
            s.go(self.crown, Dof::Y, t, long, -far * k, e);
            for (i, (th, sh)) in self.legs.into_iter().enumerate() { s.go(th, Dof::RX, t, long, BENDS[i] * a * k, e); s.go(sh, Dof::RX, t, long, -2.0 * BENDS[i] * a * k, e); }
            t += long;
        }
    }
    /// The bed goes in, or out again. Says when it is there.
    fn bed(&self, s: &mut Score, rig: &Rig, t: f32, long: f32, home: bool) -> f32 {
        let far = if home { 0.0 } else { -OUT };
        if s.dice.chance(0.35) {
            // (one link of the chain is longer than the others: there it stands still for a moment)
            let from = s.now(self.bed, Dof::Z, t);
            let half = from + (far - from) * s.dice.range(0.35, 0.60);
            s.go(self.bed, Dof::Z, t, long * 0.5, half, Ease::Oil);
            s.sound(t + long * 0.5, "arm.mill.stall", Spot::On(self.bed, Vec3::ZERO), 0.45, 0.8);
            s.cue(t + long * 0.5, What::Jolt(0.05));
            s.go(self.bed, Dof::Z, t + long * 0.5 + 0.32, long * 0.5 - 0.32, far, Ease::Oil);
        } else {
            s.go(self.bed, Dof::Z, t, long, far, Ease::Oil);
        }
        s.spin(rig.bone("sprocket"), Vec3::X, t, 0.3, if home { -1.4 } else { 1.4 });
        s.spin(rig.bone("sprocket"), Vec3::X, t + long - 0.3, 0.3, 0.0);
        s.hum(t, long, "arm.on.mill.chainrun", Spot::On(self.bed, Vec3::ZERO), 0.45, 0.7);
        s.hum(t, long, "arm.on.mill.rollers", Spot::On(self.bed, Vec3::ZERO), 0.40, 0.6);
        s.sound(t + long, "arm.mill.set", Spot::On(self.bed, Vec3::ZERO), 0.6, 0.7);
        t + long
    }
    /// The Ringer turns to where something is.
    fn turns(&self, s: &mut Score, t: f32, long: f32, to: [f32; 2]) {
        let v = [to[0] - PULPIT[0] * self.q, to[1] - PULPIT[2]];
        s.go(self.pulpit, Dof::RY, t, long, (-v[0]).atan2(-v[1]).to_degrees(), Ease::Soft);
    }
}

fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let it = It::of(rig, sp);
    let d = Berth::of(rig);
    s.mine(it.jaw);
    s.mine(it.pulpit);
    for b in ["load", "cake"] { let b = rig.bone(b); s.mine(b); s.set(b, Dof::Size, -1.0); }
    if j.option == 2 || j.has & 2 == 0 { d.none(&mut s); left_over(&mut s, rig, sp, j, &it); } else { under_it(&mut s, rig, sp, j, &it, &d); }
    s.done()
}
/// Where the face of the Ringer is, for whoever looks at him.
fn at_him(it: &It) -> Spot {
    Spot::on(it.pulpit, [0.0, 0.92, -0.10])
}

/// They come, and see what it is, and are turned round. Two hands take them down, sit them on the bed and tuck them in. It rolls in between two blows. And then there are eight beats, three times.
fn under_it(s: &mut Score, rig: &Rig, sp: &Spec, j: &Job, it: &It, d: &Berth) {
    let k = j.tall / 1.65;
    let talks = j.awake && j.has & Part::Head.bit() != 0;
    let bar = j.option == 1 || j.option == 3 && it.tue;
    let half = comes_out(j.option, sp, j.tall);
    let top = BED - ANVIL;
    let x0 = if it.tue { -0.2 } else { 0.2 };
    if j.option >= 3 { it.alone(s); }
    // ------------------------------------------------------------------ they come; they have it before them the whole way; and at the end of it they are turned round, like somebody on a stool
    let long = secs(s.dice.range(2.7, 3.0));
    let t1 = d.comes(s, rig, j, long, &[[1.2, 0.0, 0.0], [x0, 0.0, 0.0]], [162.0, 0.0], Ease::Oil);
    d.sways(s, t1, 5.0);
    s.sees(0, 0.1, Some(Spot::on(it.jaw, [0.0, 1.4, -3.0])));
    if talks { s.say(0.7, Voice::Victim, "here"); }
    s.cue(0.6, What::Dread(0.6));
    it.turns(s, 0.3, 1.4, [0.0, OUT]);
    s.say(t1 + 0.1, Voice::Head, "good");
    s.sees(0, t1 + 0.3, Some(at_him(it)));
    // ------------------------------------------------------------------ the two hands
    let (mut l, mut r) = (s.hand_at(rig.arm("left"), t1 - 1.1), s.hand_at(rig.arm("right"), t1 - 0.9));
    let sides = [(-1.0f32, J::WristL, J::AnkleL, Part::ArmL, Part::LegL), (1.0, J::WristR, J::AnkleR, Part::ArmR, Part::LegR)];
    // (over the shoulder, and the fingers down along the arm: they are as long as a neck is wide)
    let shoulder = |o: f32| Spot::limb(J::Chest, [o * 0.30 * k, 0.09 * k, 0.02]);
    let inward = |o: f32| Way::Dir(Vec3::new(-o * 0.24, -0.95, -0.14));
    for (h, (o, ..)) in [&mut l, &mut r].into_iter().zip(sides) {
        s.point(h, inward(o), 0.7);
        s.open(h, 0.9, 0.5, Ease::Soft);
        // (round them on the outside, for they are still turning)
        s.to(h, Spot::at([x0 + o * 1.10, 3.95, OUT + 0.20]), 0.95, Ease::Soft);
        s.to(h, shoulder(o).off([o * 0.30, 0.22, 0.04]), 0.55, Ease::Soft);
        s.wait(h, 0.25 * j.cruel);
        s.to(h, shoulder(o), 0.40, Ease::Oil);
        s.open(h, 0.20, 0.25, Ease::Snap);
        s.sound(h.t + 0.1, "arm.mill.clamp", shoulder(o), 0.45, 0.8);
        s.wait(h, 0.2);
    }
    let t = s.meet(&mut [&mut l, &mut r]);
    let mut u = t;
    for (_, w, a, arm, leg) in sides { if j.has & arm.bit() != 0 { d.lets_go(s, 0, w, u); } if j.has & leg.bit() != 0 { d.lets_go(s, 0, a, u + 0.2); } u += 0.22; }
    // ---- down, and their knees are bent for them
    let low = top + 0.22 * k;
    let t2 = t + 0.5 + secs(1.9);
    s.seat(0, t + 0.4, t2 - t - 0.4, Spot::on(it.bed, [0.0, low + 0.10, 0.10]), Quat::IDENTITY, Ease::Oil);
    s.fold(0, t + 0.9, t2 - t - 0.9, 0.46, Ease::Soft);
    s.hum(t + 0.4, t2 - t - 0.4, "arm.on.mill.lift", Spot::On(it.bed, Vec3::ZERO), 0.4, 0.9);
    s.sound(t2, "arm.mill.set", Spot::on(it.bed, [0.0, top, 0.0]), 0.5, 1.0);
    if talks { s.say(t2 - 0.5, Voice::Victim, "sit"); }
    // ---- the frame is not wanted any more. (If they are to go again it waits for them)
    let goes_again = j.option == 4;
    if !goes_again {
        let e = d.rolls(s, t2 - 0.4, secs(2.3), &[[x0, 0.0, 0.0], [-1.2, 0.0, 0.0]], [0.0, 90.0], Ease::In);
        d.is_sent_off(s, e);
    }
    // ------------------------------------------------------------------ tucked in: this elbow, that elbow. With the back of a hand that is half shut and points down, from outside: nobody has anything to do at
    // their skirt or their lap, and their feet they draw in themselves
    l.t = t2 + 0.15;
    r.t = t2 + 0.30;
    let mut out: Vec<(f32, J, Part)> = [(-1.0, J::WristL, Part::ArmL), (1.0, J::WristR, Part::ArmR)].into_iter().filter(|q| j.has & q.2.bit() != 0).collect();
    if s.dice.chance(0.5) { out.reverse(); }
    // (now and then one of them has to be pressed in once more)
    if out.len() > 1 && s.dice.chance(0.4) { out.push(out[0]); }
    for (n, (o, wrist, _)) in out.into_iter().enumerate() {
        let h = if o < 0.0 { &mut l } else { &mut r };
        // (beside them, as high as an elbow is, so far from it)
        let at = |far: f32| Spot::limb(J::Chest, [o * ((0.37 * k).max(0.34) + far), -0.04 * k, -0.04]);
        s.point(h, Way::Dir(Vec3::new(-o * 0.10, -0.98, 0.12)), 0.4);
        s.open(h, 0.2, 0.3, Ease::Soft);
        s.over(h, at(0.24), 0.60, Ease::Soft, [o * 0.20, 0.02, 0.0]);
        s.to(h, at(0.0), 0.30, Ease::Soft);
        s.sound(h.t, "arm.mill.tap", at(0.0), 0.3, 0.8);
        // (and their hands come to lie on their knees)
        if n < 2 {
            let to = Spot::on(it.bed, [o * 0.10 * k, low + 0.28 * k, -0.24 * k]);
            s.pin(0, wrist, h.t - 0.2, 0.55, to, 0.9, Ease::Soft);
            s.pin(0, wrist, h.t + 0.8, 0.5, to, 0.0, Ease::Out);
        }
        s.wait(h, 0.5);
        s.to(h, at(0.24), 0.25, Ease::Out);
    }
    let t = s.meet(&mut [&mut l, &mut r]);
    s.fold(0, t - 0.9, 1.5, 0.82, Ease::Soft);
    // ---- they lie on their shoulders, for as long as it takes to go in
    for (h, (o, ..)) in [&mut l, &mut r].into_iter().zip(sides) {
        s.point(h, inward(o), 0.5);
        s.open(h, 0.55, 0.3, Ease::Soft);
        // (whoever is small has them beside her: a hand is as long as her back)
        s.over(h, shoulder(o).off([o * (0.03 + (0.32 - 0.30 * k).max(0.0)), 0.05, 0.02]), 0.7, Ease::Soft, [o * 0.34, 0.06, 0.0]);
        s.open(h, 0.25, 0.3, Ease::Soft);
    }
    // ------------------------------------------------------------------ in: as it goes up, and before it comes down again
    let blow = next(j, l.t.max(r.t) - secs(0.35), GEAR, it.off);
    let t3 = it.bed(s, rig, blow + secs(0.45), secs(5.0), false);
    it.turns(s, blow + secs(0.6), secs(5.0), [0.0, 0.0]);
    s.sees(0, blow + secs(1.3), Some(Spot::on(it.crown, [0.0, 0.2, -2.6])));
    s.sees(0, blow + secs(3.6), Some(at_him(it)));
    let first = blow + secs(GEAR);
    s.say(blow + secs(0.9), Voice::Head, match j.option { 3 => "lean", 4 => "egg", _ => "ask" });
    s.deed(blow + secs(2.6), Deed::Ask);
    if talks && j.option < 3 { s.say(blow + secs(3.6), Voice::Victim, "answer"); }
    s.lamp(lamp_on(rig, "glow.desk"), t3 - 0.5, 1.0, 1.35);
    // ---- the last of it: a hand goes once over their hair, from the front to the back, as before a photograph; and then nobody touches them
    if j.has & Part::Head.bit() != 0 {
        let h = if s.dice.chance(0.5) { &mut l } else { &mut r };
        let o = if h.arm == rig.arm("left") { -1.0f32 } else { 1.0 };
        h.t = h.t.max(t3 - secs(0.7));
        let c = Spot::limb(J::Head, [o * 0.05, 0.22, -0.06]);
        s.point(h, Way::Dir(Vec3::new(-o * 0.25, -0.90, 0.30)), 0.35);
        s.open(h, 0.35, 0.3, Ease::Soft);
        s.over(h, c.off([o * 0.10, 0.18, 0.0]), 0.55, Ease::Soft, [o * 0.25, 0.10, 0.0]);
        s.to(h, c, 0.22, Ease::Soft);
        s.to(h, c.off([0.0, 0.0, 0.15]), 0.40, Ease::Soft);
        // (away to the side first)
        s.to(h, c.off([o * 0.42, 0.14, 0.15]), 0.30, Ease::Out);
    }
    // (nobody is quite straight before the first of them)
    let turn = if bar { Quat::from_rotation_y(FRAC_PI_2) } else if j.option == 0 { Quat::from_rotation_y((s.dice.sign() * s.dice.range(5.0, 24.0)).to_radians()) } else { Quat::IDENTITY };
    s.fold(0, t3 - 0.3, secs(1.0), 1.0, Ease::Oil);
    let sits = Spot::at([0.0, BED + 0.30 * k, 0.0]).off((turn * Vec3::new(0.0, 0.0, 0.10)).into());
    s.seat(0, t3 + 0.05, secs(0.9), sits, turn, Ease::Oil);
    for (h, (o, ..)) in [&mut l, &mut r].into_iter().zip(sides) { h.t = h.t.max(first - secs(1.55) - 0.12 * (o + 1.0)); s.open(h, 1.0, 0.2, Ease::Out); aside(s, it, h, o, 0.75); }
    match j.option {
        3 => is_leant_on(s, rig, j, it, blow, half, turn, k, [l, r], bar, talks),
        4 => is_only_shown(s, rig, j, it, d, blow, k, [l, r], talks, x0),
        _ => is_struck(s, rig, j, it, first, half, turn, k, [l, r], bar, talks),
    }
}
/// Out from under it, to the side.
fn aside(s: &mut Score, it: &It, h: &mut Hand, o: f32, long: f32) {
    s.point(h, Way::Dir(Vec3::new(o * 0.55, -0.55, 0.62)), long);
    s.over(h, Spot::on(it.bed, [o * 2.25, 0.62, 1.25]), long, Ease::Out, [o * 0.10, 0.12, 0.0]);
}

/// A chamber round whoever sits there folded: half as large as they are, and a little more.
struct Room { all: Vec3, half: Vec3 }
impl Room {
    fn round(s: &mut Score, t: f32, half: Vec3, turn: Quat, k: f32) -> Room {
        let all = Vec3::new(0.27, 0.345, 0.345) * k;
        s.chamber(0, t, Spot::at([0.0, BED + all.y, 0.0]), turn, (all * 1.12).into());
        Room { all, half }
    }
    /// How large they are when so much of it is done.
    fn at(&self, u: f32) -> Vec3 {
        self.all.lerp(self.half, u)
    }
    /// Within so long all of them is as it will be when so much of it is done, and driven into the corners by so much.
    /// `on_its_side`: it has been rolled over by a quarter.
    #[allow(clippy::too_many_arguments)]
    fn shuts(&self, s: &mut Score, t: f32, long: f32, u: f32, fill: f32, turn: Quat, on_its_side: bool, e: Ease) {
        let h = self.at(u);
        s.moves_room(0, t, long, Spot::at([0.0, BED + if on_its_side { h.x } else { h.y }, 0.0]), turn, e);
        for (a, v) in h.to_array().into_iter().enumerate() { s.wall(0, a, t, long, v, e); }
        s.drives(0, t, long, fill, e);
    }
}

/// Three blows, eight beats apart, or two where that is enough; and in between they are turned, and spoken to.
#[allow(clippy::too_many_arguments)]
fn is_struck(s: &mut Score, rig: &Rig, j: &Job, it: &It, first: f32, half: Vec3, turn: Quat, k: f32, hands: [Hand; 2], bar: bool, talks: bool) {
    let [mut l, mut r] = hands;
    let many = if bar || !s.dice.chance(0.3) { 3usize } else { 2 };
    let last = many - 1;
    let blows: Vec<f32> = (0..many).map(|i| first + secs(GEAR * i as f32)).collect();
    let room = Room::round(s, first - 0.5, half, turn, k);
    let done: &[f32] = if many == 3 { &[0.52, 0.82, 1.0] } else { &[0.66, 1.0] };
    let high = |i: usize| { let h = room.at(done[i]); if bar && i == 1 { h.x * 2.0 } else { h.y * 2.0 } };
    let lies = |t: f32| (0..many).find(|i| (blows[*i] - t).abs() < 0.2).map_or(0.0, |i| BED - ANVIL + high(i) - DEEP);
    let end = blows[last] + secs(12.0);
    it.goes(s, j, 0.0, end, &lies);
    it.beats(s, j, 0.05, end, &lies);
    // ---- they see it coming, or do not want to
    s.say(first - secs(1.9), Voice::Head, "now");
    s.cue(first - secs(1.5), What::Dread(1.0));
    if talks { s.sees(0, first - secs(1.0), Some(Spot::on(it.jaw, [0.0, 0.3, 0.0]))); for e in 0..2 { s.lid(0, e, first - 0.35, 0.18, Some(0.0)); } }
    s.fight(0, first - secs(1.6), 0.5, if j.awake { (j.fight + 0.35).min(1.0) } else { 0.0 });
    let mut q = turn;
    // (which way round, and which hand is the quicker)
    let (round, late) = (s.dice.sign(), s.dice.range(-0.18, 0.18));
    // (by one quarter at a time, or by two: in the end it has gone round by whole halves)
    let quarters = if many == 3 && s.dice.chance(0.5) { 1 } else { 2 };
    // (what else may happen between two blows: it jumps from under the die by a hand's breadth, and has to be put straight; or it goes up with the die, until it is heavier than that)
    let (which, how) = (s.dice.int(0, last as i32 - 1), s.dice.f());
    let (jumps, sticks) = (if how < 0.40 { which } else { 9 }, if how > 0.60 { which } else { 9 });
    let aslant = [s.dice.sign() * s.dice.range(0.07, 0.13), s.dice.range(-0.09, 0.04), s.dice.sign() * s.dice.range(6.0, 14.0)];
    for i in 0..many {
        let t = blows[i];
        // (how far on it is, of the three)
        let on = if many == 3 { i } else { i * 2 };
        room.shuts(s, t - 0.035, 0.045, done[i], [0.45, 0.78, 1.0][on], q, bar && i == 1, Ease::Line);
        s.cue(t, What::Hurt([1.0, 0.7, 0.5][on]));
        s.deed(t + 0.02, Deed::Crush([0.4, 0.7, 1.0][on]));
        s.sound(t, "arm.mill.press_home", Spot::at([0.0, BED, 0.0]), 0.9 - 0.1 * i as f32, 0.9 + 0.12 * i as f32);
        s.fx(t, 0.5 - 0.1 * i as f32, Fx::Gush, Spot::at([0.42, BED + 0.10, -0.30]), [0.7, 0.2, -0.7], 1.2 - 0.3 * i as f32);
        s.fx(t, 0.4, Fx::Shards, Spot::at([-0.42, BED + 0.12, -0.25]), [-0.7, 0.4, -0.7], 0.9 - 0.2 * i as f32);
        s.fight(0, t, 0.3, if j.awake { [0.45, 0.28, 0.12][on] } else { 0.0 });
        // (it goes up: and they are still there, and look)
        if talks {
            for e in 0..2 { s.lid(0, e, t, 0.05, Some(0.0)); s.lid(0, e, t + secs(1.0) + 0.14 * e as f32, 0.4, Some(1.1)); s.lid(0, e, t + secs(1.9), 0.08, Some(0.0)); s.lid(0, e, t + secs(1.9) + 0.13, 0.12, Some(1.0)); s.lid(0, e, t + secs(2.6), 0.3, None); }
            s.sees(0, t + secs(1.1), Some(at_him(it)));
            if i < last { s.sees(0, t + secs(6.2), Some(Spot::on(it.jaw, [0.0, 0.3, 0.0]))); }
        }
        s.say(t + secs(1.35), Voice::Head, ["one", "two", "three"][on]);
        if talks && i == 0 { s.say(t + secs(3.9), Voice::Victim, "one"); }
        if i == last { break; }
        // ---- from both sides: a quarter, and another quarter
        let h = room.at(done[i]);
        let up = if bar && i == 1 { h.x } else { h.y };
        if i as i32 == jumps {
            s.moves_room(0, t + secs(LIES) + 0.02, 0.16, Spot::at([aslant[0], BED + up, aslant[1]]), Quat::from_rotation_y(aslant[2].to_radians()) * q, Ease::Out);
            s.sound(t + secs(LIES) + 0.16, "arm.mill.hop", Spot::at([0.0, BED, 0.0]), 0.6, 0.7);
            s.moves_room(0, t + secs(2.0), 0.35, Spot::at([0.0, BED + up, 0.0]), q, Ease::Soft);
        }
        if i as i32 == sticks {
            let was = FAR - lies(t);
            let mut v = 0.0;
            for w in [LIES, 0.75, 0.95, 1.14, 1.5].windows(2) {
                v = stands(w[1], was, was) + was;
                s.moves_room(0, t + secs(w[0]), secs(w[1] - w[0]), Spot::at([0.0, BED + up + v, 0.0]), q, Ease::Line);
            }
            let (from, long) = (t + secs(1.5), (2.0 * v.max(0.0) / 9.8).sqrt().max(0.05));
            s.sound(from, "arm.mill.unstick", Spot::at([0.0, BED + 2.0 * up + v, 0.0]), 0.7, 0.8);
            s.moves_room(0, from, long, Spot::at([0.0, BED + up, 0.0]), q, Ease::In);
            s.sound(from + long, "arm.mill.hop", Spot::at([0.0, BED, 0.0]), 0.9, 0.7);
            s.cue(from + long, What::Jolt(0.12));
            s.cue(from + long, What::Hurt(0.2));
            s.fx(from + long, 0.3, Fx::Dust, Spot::at([0.0, BED, -0.4]), [0.0, 0.3, -0.8], 0.7);
        }
        let (mut a, mut b) = (l, r);
        (a.t, b.t) = (t + secs(1.30) + late, t + secs(1.30) - late);
        let c = Vec3::new(0.0, BED + h.y * 0.9, 0.0);
        if i == 1 { s.say(t + secs(4.6), Voice::Head, "round"); }
        if bar {
            // (it is taken by its long sides, and rolled over by a quarter: and next time back)
            let to = if i == 0 { Quat::from_rotation_x(-FRAC_PI_2 * round) * turn } else { turn };
            let z = if i == 0 { round } else { -round };
            for (h_, o) in [(&mut a, -1.0f32), (&mut b, 1.0)] {
                s.point(h_, Way::Dir(Vec3::new(0.0, -0.95, -0.2)), 0.5);
                s.open(h_, 0.85, 0.3, Ease::Soft);
                s.to(h_, Spot::At(c + Vec3::new(o * 0.26, h.y + 0.16, z * 0.05)), 0.95, Ease::Soft);
                s.to(h_, Spot::At(c + Vec3::new(o * 0.26, h.y * 0.95, z * h.x)), 0.35, Ease::Oil);
                s.open(h_, 0.2, 0.2, Ease::Snap);
                s.wait(h_, 0.2);
            }
            let g = s.meet(&mut [&mut a, &mut b]);
            s.moves_room(0, g, secs(1.3), Spot::at([0.0, BED + if i == 0 { h.x } else { h.y }, 0.0]), to, Ease::Notch(3));
            s.sound(g, "arm.mill.strain", Spot::At(c), 0.5, 1.1);
            for (h_, o) in [(&mut a, -1.0f32), (&mut b, 1.0)] { s.over(h_, Spot::At(c + Vec3::new(o * 0.26, h.x * 0.5, -z * h.y * 1.02)), secs(1.3), Ease::Notch(3), [0.0, 0.10, 0.0]); }
            s.sound(a.t, "arm.mill.set", Spot::At(c), 0.7, 0.9);
            q = to;
        } else {
            for n in 0..quarters {
                for (h_, o) in [(&mut a, -1.0f32), (&mut b, 1.0)] {
                    s.point(h_, Way::Dir(Vec3::new(-o * 0.95, -0.20, if n == 0 { 0.0 } else { -o * 0.1 * round })), 0.4);
                    s.open(h_, 0.5, 0.25, Ease::Soft);
                    s.over(h_, Spot::At(c + Vec3::new(o * (h.x.max(h.z) + 0.05), 0.0, 0.0)), if n == 0 { 0.95 } else { 0.55 }, Ease::Soft, [o * 0.15, 0.10, 0.0]);
                    s.wait(h_, 0.08);
                }
                let g = s.meet(&mut [&mut a, &mut b]);
                let to = Quat::from_rotation_y((quarters * i + n + 1) as f32 * FRAC_PI_2 * round);
                s.moves_room(0, g, secs(0.75), Spot::at([0.0, BED + h.y, 0.0]), to, Ease::Soft);
                s.hum(g, secs(0.75), "arm.on.mill.brush", Spot::At(c), 0.5, 0.6);
                for (h_, o) in [(&mut a, -1.0f32), (&mut b, 1.0)] { s.over(h_, Spot::At(c + Vec3::new(o * 0.05, 0.0, -o * round * (h.x.max(h.z) + 0.05))), secs(0.75), Ease::Soft, [o * 0.10, 0.0, -o * round * 0.10]); }
                q = to;
            }
            if quarters == 1 {
                // (and with the time that is left a finger goes along the upper edge, whether it is level)
                let (h_, o) = if late > 0.0 { (&mut b, 1.0f32) } else { (&mut a, -1.0) };
                let (wide, deep) = if i % 2 == 0 { (h.z, h.x) } else { (h.x, h.z) };
                let edge = |x: f32| Spot::At(Vec3::new(o * x * wide, BED + h.y * 2.0 + 0.015, -deep * 0.92));
                s.point(h_, Way::Dir(Vec3::new(-o * 0.25, -0.85, 0.42)), 0.45);
                s.open(h_, 0.05, 0.30, Ease::Soft);
                s.over(h_, edge(0.9), 0.60, Ease::Soft, [o * 0.12, 0.24, 0.0]);
                s.sound(h_.t, "arm.mill.index", edge(0.9), 0.35, 1.0);
                s.to(h_, edge(-0.7), 0.80, Ease::Oil);
                s.wait(h_, 0.15);
            }
        }
        for (h_, o) in [(&mut a, -1.0f32), (&mut b, 1.0)] { s.open(h_, 1.0, 0.2, Ease::Out); h_.t = h_.t.max(blows[i + 1] - secs(2.2)); aside(s, it, h_, o, 0.8); }
        (l, r) = (a, b);
    }
    away(s, rig, j, it, blows[last] + secs(1.15), half, q, [l, r], bar, talks);
}
/// How high somebody reaches who sits on the anvil and has been folded so far (0.8: they still hold their head up; 1: as far as they go), with their hair, from the floor.
fn reaches(tall: f32, fold: f32) -> f32 {
    let (fig, k, seat) = (crate::body::Figure::new(tall), tall / 1.65, glam::Affine3A::IDENTITY);
    let free = fig.pose(&crate::body::Held { seat, fold, ..Default::default() }, 0.0);
    let b = crate::squash::between(&free, &crate::squash::folded(&fig.build, 63, seat), fold);
    BED + 0.30 * k + b.at[J::Head as usize].translation.y + 0.19 * k
}

/// It is not let fall. It comes down as a lift does, and is set down on them, and goes on.
#[allow(clippy::too_many_arguments)]
fn is_leant_on(s: &mut Score, rig: &Rig, j: &Job, it: &It, blow: f32, half: Vec3, turn: Quat, k: f32, hands: [Hand; 2], bar: bool, talks: bool) {
    let b = |n: f32| blow + secs(n);
    let end = b(35.0);
    let nothing = |_: f32| 0.0;
    // ---- up to there it goes as always; and at the eighth beat there is nothing
    it.goes(s, j, 0.0, b(7.0), &nothing);
    it.beats(s, j, 0.05, b(7.5), &nothing);
    let mut t = next(j, 0.05, GEAR, it.off);
    while t < b(7.5) { it.with_a_blow(s, t, 1.0); t += secs(GEAR); }
    let room = Room::round(s, b(11.0), half, turn, k);
    let (up, down) = (reaches(j.tall, 0.80), reaches(j.tall, 1.0));
    // (the die has a hollow in it: what touches their hair is its rim, and what presses them is what is up in the hollow)
    let (rim, edge) = (|y: f32| y - UP, |ceiling: f32| ceiling - DEEP - UP);
    s.cue(b(8.0), What::Dread(1.0));
    s.say(b(8.6), Voice::Watcher, "lean");
    for (l, r) in it.lids { s.go(l, Dof::Y, b(7.6), 0.5, 0.0, Ease::Soft); s.go(l, Dof::Y, b(26.0), 1.0, -r * 0.30, Ease::Soft); }
    it.rope(s, b(6.4), secs(6.0), 0.55);
    s.go(it.jaw, Dof::Y, b(7.0), secs(5.6), rim(up + 0.01), Ease::Oil);
    s.hum_to(b(7.0), secs(5.6), "arm.on.mill.ram", Spot::On(it.jaw, Vec3::ZERO), [0.4, 0.6], [0.7, 0.5]);
    s.sees(0, b(7.4), Some(Spot::on(it.jaw, [0.0, 0.3, 0.0])));
    // ---- it touches them. For a while they really hold it
    s.sound(b(12.6), "arm.mill.lean", Spot::On(it.jaw, Vec3::ZERO), 0.7, 0.7);
    s.fight(0, b(12.4), 0.4, if j.awake { 1.0 } else { 0.0 });
    s.fold(0, b(11.0), secs(1.2), 0.80, Ease::Soft);
    let weak = s.dice.sign();
    for (w, p, o) in [(J::WristL, Part::ArmL, -1.0f32), (J::WristR, Part::ArmR, 1.0)] {
        if !j.awake || j.has & p.bit() == 0 { continue; }
        let at = Spot::on(it.jaw, (turn * Vec3::new(o * 0.17 * k, DEEP - 0.05, -0.10)).into());
        s.pin(0, w, b(11.7), 0.5, at, 0.9, Ease::Snap);
        s.pin(0, w, b(16.6) + 0.35 * o * weak, 0.7, at, 0.0, Ease::Out);
    }
    if talks { s.say(b(13.2), Voice::Victim, "lean"); }
    s.hum_to(b(12.6), secs(10.4), "arm.on.mill.strain", Spot::On(it.jaw, Vec3::ZERO), [0.4, 0.8], [0.7, 1.1]);
    // (it goes down in three notches, and they with it)
    s.go(it.jaw, Dof::Y, b(13.2), secs(3.2), rim(down + 0.01), Ease::Notch(3));
    s.fold(0, b(13.2), secs(3.2), 1.0, Ease::Notch(3));
    // ---- and then it goes on, a finger's breadth at a time
    let goes: &[f32] = match s.dice.int(0, 2) { 0 => &[0.30, 0.52, 0.72, 0.88, 1.0], 1 => &[0.22, 0.58, 0.80, 1.0], _ => &[0.40, 0.54, 0.90, 1.0] };
    for (i, to) in goes.iter().copied().enumerate() {
        let t = b(17.0 + 4.8 / (goes.len() - 1) as f32 * i as f32);
        let long = secs(1.0);
        room.shuts(s, t, long, to, ((to - 0.20) * 1.25).max(0.1), turn, false, Ease::Oil);
        s.go(it.jaw, Dof::Y, t, long, edge(BED + room.at(to).y * 2.0), Ease::Oil);
        s.sound(t + 0.1, "arm.mill.strain", Spot::at([0.0, BED + 0.2, 0.0]), 0.7, 1.0 + 0.08 * i as f32);
        s.cue(t + 0.5, What::Hurt(0.6));
        s.fx(t + 0.3, 0.7, Fx::Gush, Spot::at([0.42, BED + 0.10, -0.30]), [0.7, 0.05, -0.7], 0.5);
    }
    s.deed(b(19.6), Deed::Crush(0.5));
    s.fight(0, b(18.0), secs(4.0), if j.awake { 0.15 } else { 0.0 });
    it.gives(s, b(22.0), 0.05);
    s.sound(b(23.0), "arm.mill.press_home", Spot::at([0.0, BED, 0.0]), 0.9, 0.7);
    s.cue(b(23.0), What::Jolt(0.3));
    s.deed(b(23.0) + 0.02, Deed::Crush(1.0));
    // ---- up; and from the next time on it falls as if nothing had been
    it.rope(s, b(23.4), secs(2.0), 0.0);
    s.go(it.jaw, Dof::Y, b(23.5), secs(4.8), 0.0, Ease::Oil);
    s.sound(b(23.5), "arm.mill.vent", Spot::at([0.0, CROWN, 0.2]), 0.7, 0.6);
    s.sound(b(28.3), "arm.mill.teeth", Spot::at([0.0, 10.2, -3.0]), 0.6, 1.0);
    s.go(it.jaw, Dof::Y, b(28.6), secs(1.4), -0.05, Ease::Soft);
    it.goes(s, j, b(31.0), end, &nothing);
    it.beats(s, j, b(31.5), end, &nothing);
    it.with_a_blow(s, b(32.0), 1.0);
    if talks { for e in 0..2 { s.lid(0, e, b(18.5), 0.3, Some(0.0)); s.lid(0, e, b(24.2) + 0.14 * e as f32, 0.4, Some(1.1)); s.lid(0, e, b(25.6), 0.3, None); } s.sees(0, b(24.3), Some(at_him(it))); }
    s.say(b(24.4), Voice::Head, "three");
    away(s, rig, j, it, b(24.3), half, turn, hands, bar, talks);
    s.end(end);
}
/// It falls as it always does; and a thumb's breadth over their hair it stops.
#[allow(clippy::too_many_arguments)]
fn is_only_shown(s: &mut Score, rig: &Rig, j: &Job, it: &It, d: &Berth, blow: f32, k: f32, hands: [Hand; 2], talks: bool, x0: f32) {
    let b = |n: f32| blow + secs(n);
    let [mut l, mut r] = hands;
    let nothing = |_: f32| 0.0;
    it.goes(s, j, 0.0, b(7.0), &nothing);
    it.beats(s, j, 0.05, b(7.5), &nothing);
    let mut t = next(j, 0.05, GEAR, it.off);
    while t < b(7.5) { it.with_a_blow(s, t, 1.0); t += secs(GEAR); }
    let stop = reaches(j.tall, 1.0) + s.dice.range(0.05, 0.11) - UP;
    s.say(b(6.2), Voice::Head, "now");
    s.cue(b(6.6), What::Dread(1.0));
    s.sees(0, b(7.0), Some(Spot::on(it.jaw, [0.0, 0.3, 0.0])));
    s.fight(0, b(6.6), 0.4, if j.awake { (j.fight + 0.4).min(1.0) } else { 0.0 });
    if talks { for e in 0..2 { s.lid(0, e, b(7.7), 0.15, Some(0.0)); s.lid(0, e, b(9.6) + 0.3 * e as f32, 0.7, Some(1.2)); s.lid(0, e, b(12.0), 0.3, None); } }
    it.rope(s, b(6.2), secs(0.75), 1.0);
    it.rope(s, b(7.85), 0.09, 0.45);
    for (l, r) in it.lids { s.go(l, Dof::Y, b(7.5), secs(0.35), -r * 0.90, Ease::Soft); s.go(l, Dof::Y, b(9.0), secs(1.6), 0.0, Ease::Soft); s.go(l, Dof::Y, b(13.0), 1.0, -r * 0.30, Ease::Soft); }
    s.go(it.jaw, Dof::Y, b(7.0), secs(0.96), stop - 0.02, Ease::Drop);
    s.go(it.jaw, Dof::Y, b(7.96), 0.12, stop + 0.05, Ease::Out);
    s.go(it.jaw, Dof::Y, b(7.96) + 0.12, 0.35, stop, Ease::Soft);
    it.gives(s, b(7.96), 0.19);
    // ---- everything that holds it is heard; and then nothing is
    s.sound(b(8.0), "arm.mill.taut", Spot::At(Vec3::new(1.3, 8.5, 0.2)), 1.0, 0.55);
    s.sound(b(8.0), "arm.mill.groan", Spot::At(Vec3::new(0.0, CROWN, 0.0)), 0.9, 0.7);
    s.cue(b(8.0), What::Jolt(0.45));
    s.deed(b(8.0) + 0.05, Deed::Serve(0));
    s.fx(b(8.0), 0.6, Fx::Dust, Spot::on(it.jaw, [0.0, 0.0, -0.7]), [0.0, -1.0, 0.0], 1.0);
    s.hum(b(8.3), secs(3.2), "arm.on.mill.strain", Spot::On(it.jaw, Vec3::ZERO), 0.30, 0.6);
    for i in 0..5 { let v = s.dice.range(-0.010, 0.008); s.go(it.jaw, Dof::Y, b(8.7 + 0.6 * i as f32), secs(0.55), stop + v, Ease::Soft); }
    s.fight(0, b(8.1), 0.2, 0.02);
    s.fx(b(9.4), 0.5, Fx::Oil, Spot::on(it.jaw, [0.62, 0.0, -0.62]), [0.0, -1.0, 0.0], 0.3);
    if talks { s.say(b(9.7), Voice::Victim, "egg"); }
    s.say(b(10.6), Voice::Watcher, "egg");
    // ---- up, and they are taken out again
    it.rope(s, b(11.4), secs(1.2), 0.0);
    s.go(it.jaw, Dof::Y, b(11.6), secs(2.9), 0.0, Ease::Oil);
    s.hum(b(11.6), secs(2.9), "arm.on.mill.ram", Spot::On(it.jaw, Vec3::ZERO), 0.5, 0.9);
    s.say(b(12.0), Voice::Head, "up");
    s.go(it.jaw, Dof::Y, b(14.5), secs(0.5), -0.05, Ease::Soft);
    s.sees(0, b(12.0), Some(at_him(it)));
    s.fight(0, b(12.0), 1.0, 0.25 + 0.5 * j.fight);
    for (h, o) in [(&mut l, -1.0f32), (&mut r, 1.0)] {
        h.t = h.t.max(b(11.9));
        s.point(h, Way::Dir(Vec3::new(-o * 0.92, -0.10, -0.36)), 0.6);
        s.open(h, 0.7, 0.4, Ease::Soft);
        s.over(h, Spot::limb(J::Chest, [o * 0.29 * k, 0.10 * k, 0.02]), 0.9, Ease::Soft, [o * 0.15, 0.15, 0.0]);
        s.open(h, 0.2, 0.3, Ease::Soft);
    }
    // (their seat was on the floor of the room: it is on the bed again)
    let low = BED - ANVIL + 0.22 * k;
    s.seat(0, b(11.2), 0.2, Spot::on(it.bed, [0.0, BED - ANVIL + 0.30 * k, 0.10]), Quat::IDENTITY, Ease::Line);
    let t = it.bed(s, rig, b(12.6), secs(4.4), true);
    it.turns(s, b(13.0), secs(4.0), [0.0, OUT]);
    // ---- and they are hung up in the frame they came in
    let on = Berth::longer(j);
    s.fold(0, t - 0.6, 1.2, 0.46, Ease::Soft);
    s.seat(0, t - 0.4, 0.8, Spot::on(it.bed, [0.0, low + 0.10, 0.10]), Quat::IDENTITY, Ease::Soft);
    let up = s.seat(0, t + 0.5, secs(2.2), rig.at("dock.seat").off([0.0, -on, 0.0]), Quat::IDENTITY, Ease::Oil);
    s.fold(0, t + 0.7, secs(1.8), 0.0, Ease::Soft);
    s.hum(t + 0.5, secs(2.2), "arm.on.mill.lift", Spot::On(it.bed, Vec3::ZERO), 0.4, 1.0);
    for (i, (w, p)) in [(J::WristL, Part::ArmL), (J::WristR, Part::ArmR)].into_iter().enumerate() { if j.has & p.bit() != 0 { s.pin(0, w, up - 0.5 + 0.2 * i as f32, 0.6, Spot::On(d.cuffs[i], Vec3::ZERO), 1.0, Ease::Oil); s.sound(up + 0.1 + 0.2 * i as f32, "arm.mill.cuff", Spot::On(d.cuffs[i], Vec3::ZERO), 0.6, 1.0); } }
    for (i, (w, p)) in [(J::AnkleL, Part::LegL), (J::AnkleR, Part::LegR)].into_iter().enumerate() { if j.has & p.bit() != 0 { s.pin(0, w, up - 0.3, 0.6, Spot::On(d.loops[i], Vec3::ZERO), 0.7, Ease::Oil); } }
    if talks { s.say(up + 0.2, Voice::Victim, "let"); }
    for (h, o) in [(&mut l, -1.0f32), (&mut r, 1.0)] { h.t = h.t.max(up + 0.5); s.open(h, 1.0, 0.25, Ease::Out); s.to(h, Spot::limb(J::Chest, [o * 0.62, 0.0, 0.0]), 0.4, Ease::Out); s.home(h, 1.2); }
    let e = d.rolls(s, up + 1.0, secs(2.4), &[[x0, 0.0, 0.0], [-1.2, 0.0, 0.0]], [0.0, 90.0], Ease::In);
    d.takes_away(s, rig, e);
    // ---- and it goes on striking, as before
    let mut end = (e + 0.6).max(l.t).max(r.t);
    let mut q = b(16.0);
    while q < end { it.with_a_blow(s, q, 1.0); end = end.max(q + secs(2.0)); q += secs(GEAR); }
    it.goes(s, j, b(15.0), end, &nothing);
    it.beats(s, j, b(15.5), end, &nothing);
    s.end(end);
}

/// What has become of them goes by its own way: a brick is pushed on to a table beside the anvil, and that goes down into the floor; a bar is lifted on to the rollers, and gets its hoops there.
#[allow(clippy::too_many_arguments)]
fn away(s: &mut Score, rig: &Rig, j: &Job, it: &It, t: f32, half: Vec3, lay: Quat, hands: [Hand; 2], bar: bool, talks: bool) {
    let [mut l, mut r] = hands;
    (l.t, r.t) = (l.t.max(t), r.t.max(t));
    let moved = !it_is_empty(j);
    let to = |s: &mut Score, t: f32, long: f32, p: P3, e: Ease| if moved { s.moves_room(0, t, long, Spot::at(p), lay, e) } else { let c = rig.bone("cake"); for (d, v) in [(Dof::X, p[0]), (Dof::Y, p[1] - ANVIL - half.y), (Dof::Z, p[2])] { s.go(c, d, t, long, v, e); } t + long };
    let y = BED + half.y;
    if it.tue {
        // -------------------------------------------------------------- up, over the arm, and down on the rollers
        let lies = 1.385 + if bar && moved { 0.215 } else { half.y };
        for (h, o) in [(&mut l, -1.0f32), (&mut r, 1.0)] {
            s.point(h, Way::Dir(Vec3::new(0.0, -0.95, -0.2)), 0.5);
            s.open(h, 0.85, 0.3, Ease::Soft);
            s.to(h, Spot::at([o * 0.26, y + half.y + 0.10, 0.02]), 0.85, Ease::Soft);
            s.to(h, Spot::at([o * 0.26, y + half.y - 0.02, 0.0]), 0.2, Ease::Oil);
            s.open(h, 0.15, 0.2, Ease::Snap);
            s.wait(h, 0.2);
        }
        let g = s.meet(&mut [&mut l, &mut r]);
        s.sound(g, "arm.mill.clamp", Spot::at([0.0, y, 0.0]), 0.45, 0.8);
        let mid = [0.38f32, 2.02, 0.80];
        let on = [0.76f32, lies + 0.07, 1.51];
        let e = to(s, g, secs(0.8), mid, Ease::Soft);
        let e = to(s, e, secs(0.8), on, Ease::Soft);
        for (h, o) in [(&mut l, -1.0f32), (&mut r, 1.0)] { for p in [mid, on] { s.to(h, Spot::at([p[0] + o * 0.26, p[1] + half.y - 0.02, p[2]]), secs(0.8), Ease::Soft); } }
        let mut order = [0usize, 1, 2];
        if s.dice.chance(0.5) { order.reverse(); }
        let go = if bar && moved {
            // ---- three hoops, red: from the leading end on. The other hand holds it up as long as that takes
            s.say(e + 0.1, Voice::Head, "hoops");
            s.open(&r, 1.0, 0.2, Ease::Out);
            s.to(&mut r, Spot::at([on[0] + 0.30, on[1] + 0.55, on[2] + 0.1]), 0.35, Ease::Out);
            for (n, i) in order.into_iter().enumerate() {
                let hoop = rig.bone(&format!("hoop.{i}"));
                s.mine(hoop);
                let hangs = Spot::at([1.32 + 0.43 * i as f32, 2.02, 2.30]);
                s.point(&r, Way::Dir(Vec3::new(0.0, -0.5, 0.85)), 0.3);
                s.to(&mut r, hangs.off([0.0, 0.16, -0.06]), 0.40, Ease::Soft);
                s.open(&r, 0.05, 0.12, Ease::Snap);
                let q = Quat::from_rotation_y(FRAC_PI_2);
                let ahead = on[0] + half.z + 0.24;
                // (the first one goes farthest)
                let place = on[0] + 0.40 * (n as f32 - 1.0) * half.z / 0.6;
                s.set(hoop, Dof::Heat, 0.62);
                let a = s.rides(rig, hoop, r.t + 0.05, 0.42, Spot::at([ahead, on[1], on[2]]), q, Ease::Soft, [0.0, 0.18, 0.0]);
                s.over(&mut r, Spot::at([ahead, on[1] + 0.22, on[2]]), 0.47, Ease::Soft, [0.0, 0.18, 0.0]);
                let long = 0.14 + 0.16 * (ahead - place);
                let b = s.rides(rig, hoop, a, long, Spot::at([place, on[1], on[2]]), q, Ease::Oil, [0.0; 3]);
                s.to(&mut r, Spot::at([place, on[1] + 0.22, on[2]]), long, Ease::Oil);
                s.sound(b, "arm.mill.quench", Spot::at([place, on[1], on[2]]), 0.6, 0.9 + 0.08 * n as f32);
                s.fx(b, 1.6, Fx::Smoke, Spot::at([place, on[1] + 0.2, on[2]]), [0.0, 1.0, -0.2], 0.6);
                s.go(hoop, Dof::Heat, b, 6.0, 0.40, Ease::Line);
                s.cue(b, What::Hurt(0.3));
                s.open(&r, 0.8, 0.12, Ease::Out);
            }
            s.home(&mut r, 1.0);
            r.t
        } else { s.open(&r, 1.0, 0.2, Ease::Out); s.home(&mut r, 1.1); e + 0.3 };
        let go = go - 0.9;
        // ---- let down; and it goes where the fires are, and looks back
        let e = to(s, go, 0.25, [on[0], lies, on[2]], Ease::In);
        if bar && moved { for i in 0..3 { s.go(rig.bone(&format!("hoop.{i}")), Dof::Y, go, 0.25, -0.07, Ease::In); } }
        s.open(&l, 1.0, 0.2, Ease::Out);
        l.t = l.t.max(e);
        s.home(&mut l, 1.2);
        s.sound(e, "arm.mill.set", Spot::at(on), 0.8, 0.9);
        if talks { s.say(e + 0.4, Voice::Victim, if bar { "bar" } else { "brick" }); }
        let far = 6.6 - on[0];
        let long = far / 1.25;
        for i in 0..11 { let b = rig.bone(&format!("roll.{i}")); s.spin(b, Vec3::NEG_Z, e, 0.4, 1.25 / (0.105 * TAU)); s.spin(b, Vec3::NEG_Z, e + long, 0.6, 0.0); }
        s.hum(e, long, "arm.on.mill.rollers", Spot::at([3.0, 1.3, 1.5]), 0.6, 0.8);
        let out = to(s, e, long, [6.6, lies, on[2]], Ease::In);
        if bar && moved { for (n, i) in order.into_iter().enumerate() { let h = rig.bone(&format!("hoop.{i}")); s.rides(rig, h, e, long, Spot::at([6.6 + 0.40 * (n as f32 - 1.0) * half.z / 0.6, on[1], on[2]]), Quat::from_rotation_y(FRAC_PI_2), Ease::In, [0.0; 3]); s.go(h, Dof::Size, out, 0.01, -1.0, Ease::Line); } }
        s.sees(0, e + 0.5, Some(Spot::at([-3.0, 1.6, 1.5])));
        s.deed(out, Deed::Pass(1));
        if !moved { s.go(rig.bone("cake"), Dof::Size, out, 0.01, -1.0, Ease::Line); }
        // (and the bed goes back, as soon as nobody has anything to do there)
        it.bed(s, rig, l.t.max(r.t) - 0.9, secs(3.6), true);
        s.end((out + 0.05).max(l.t.max(r.t) - 0.9 + secs(3.6)));
    } else {
        // -------------------------------------------------------------- over the flap, on to the table
        let (trap, x) = (rig.bone("trap"), half.x.max(half.z * bar as u8 as f32));
        s.point(&r, Way::Dir(Vec3::new(-0.96, -0.2, 0.1)), 0.5);
        s.open(&r, 0.55, 0.3, Ease::Soft);
        s.to(&mut r, Spot::at([x + 0.10, y, -0.02]), 0.95, Ease::Soft);
        s.to(&mut r, Spot::at([x + 0.02, y, -0.02]), 0.2, Ease::Oil);
        let g = r.t;
        s.go(rig.bone("sill"), Dof::RZ, g - 0.6, 0.45, 0.0, Ease::Hit);
        s.sound(g - 0.15, "arm.mill.flapdown", Spot::at([-1.4, BED, 0.4]), 0.6, 0.9);
        let e = to(s, g, secs(1.5), [-2.0, y, 0.75], Ease::Oil);
        s.to(&mut r, Spot::at([-2.0 + x + 0.02, y, 0.70]), secs(1.5), Ease::Oil);
        s.hum(g, secs(1.5), "arm.on.mill.brush", Spot::at([-1.0, BED, 0.4]), 0.6, 0.5);
        s.sound(e, "arm.mill.set", Spot::at([-2.0, BED, 0.75]), 0.7, 0.9);
        s.open(&r, 0.9, 0.2, Ease::Out);
        s.over(&mut r, Spot::on(it.bed, [0.9, 0.9, 0.2]), 0.6, Ease::Soft, [0.0, 0.25, 0.0]);
        s.home(&mut r, 0.9);
        l.t = l.t.max(e - 0.6);
        s.home(&mut l, 1.2);
        if talks { s.say(e + 0.1, Voice::Victim, if bar { "bar" } else { "brick" }); s.sees(0, e, Some(if j.at != Vec3::ZERO { Spot::At(j.at) } else { Spot::at([-1.0, 1.6, -6.0]) })); }
        s.go(rig.bone("sill"), Dof::RZ, e + 0.3, 0.6, 82.0, Ease::Soft);
        // ---- a moment, in which one may look at them; and down
        let g = e + 0.9 + 0.8 * j.cruel;
        s.sound(g, "arm.mill.unlatch", Spot::On(trap, Vec3::ZERO), 0.6, 0.8);
        let long = secs(2.6);
        s.go(trap, Dof::Y, g, long, -3.0 - half.y, Ease::Oil);
        let out = to(s, g, long, [-2.0, y - 3.0 - half.y, 0.75], Ease::Oil);
        s.hum(g, long, "arm.on.mill.lift", Spot::at([-2.0, 0.3, 0.75]), 0.6, 0.8);
        s.deed(out, Deed::Pass(1));
        if !moved { s.go(rig.bone("cake"), Dof::Size, out, 0.01, -1.0, Ease::Line); }
        let up = s.go(trap, Dof::Y, out + 0.2, secs(2.0), 0.0, Ease::Oil);
        s.sound(up, "arm.mill.latch", Spot::On(trap, Vec3::ZERO), 0.5, 0.9);
        let back = it.bed(s, rig, r.t - 0.9, secs(4.0), true);
        s.end(up.max(back) + 0.1);
    }
    it.turns(s, t + secs(4.0), 2.0, [it.q * 1.0, -9.0]);
}
/// There is nobody in it: a load, or a limb.
fn it_is_empty(j: &Job) -> bool {
    j.has & 2 == 0
}

/// Down the chute from the other side: what one has not finished there. One blow; it goes with the next.
fn left_over(s: &mut Score, rig: &Rig, sp: &Spec, j: &Job, it: &It) {
    let some = !it_is_empty(j);
    let half = comes_out(2, sp, if some { j.tall } else { 1.65 });
    let (load, cake) = (rig.bone("load"), rig.bone("cake"));
    let blow = next(j, 0.2, GEAR, it.off);
    let b = |n: f32| blow + secs(n);
    let lies = |t: f32| if (t - b(GEAR)).abs() < 0.2 { BED - ANVIL + half.y * 2.0 - DEEP } else { 0.0 };
    let end = b(21.5);
    it.goes(s, j, 0.0, end, &lies);
    it.beats(s, j, 0.05, end, &lies);
    s.set(cake, Dof::Y, BED - ANVIL);
    it.turns(s, 0.1, 1.5, [0.0, 0.0]);
    let there = it.bed(s, rig, b(0.45), secs(4.4), false);
    // ---- it slides, turns over once, and lies there
    let t = there - 0.5;
    let q = b(GEAR);
    let limb = Part::LIMBS.into_iter().find(|p| j.has & p.bit() != 0);
    s.sound(t - 0.3, "arm.mill.chute", Spot::at([-0.9, 2.6, 4.5]), 0.7, 0.8);
    let (from, bend, on) = (Spot::at([-1.0, 2.78, 4.60]), Spot::at([-0.52, 1.66, 1.35]), Spot::at([0.0, BED + 0.16, 0.0]));
    let turn = if it.tue { Quat::from_rotation_y(FRAC_PI_2) } else { Quat::IDENTITY };
    if some {
        // (a trunk, whoever it was: nothing in it hears anything any more)
        let k = j.tall / 1.65;
        let back = super::foundry::on_their_back(12.0);
        s.seat(0, 0.0, 0.0, from.off([0.0, 0.10, 0.0]), back, Ease::Line);
        s.fight(0, 0.0, 0.1, 0.0);
        s.seat(0, t, 0.9, bend.off([0.0, 0.10, 0.0]), back, Ease::In);
        s.seat(0, t + 0.9, 0.4, on.off([0.0, 0.02, 0.2]), super::foundry::on_their_back(0.0), Ease::Line);
        s.fold(0, there + 0.9, 0.9, 1.0, Ease::Oil);
        s.seat(0, there + 0.9, 0.9, Spot::at([0.0, BED + 0.30 * k, 0.0]).off((turn * Vec3::new(0.0, 0.0, 0.10)).into()), turn, Ease::Oil);
        let room = Room::round(s, q - 0.5, half, turn, k);
        room.shuts(s, q - 0.035, 0.045, 1.0, 1.0, turn, false, Ease::Line);
    } else if let Some(p) = limb {
        let i = s.limb(p, from, Quat::from_rotation_x(1.2));
        let e = s.lay(i, t, 0.9, bend, Quat::from_rotation_x(1.2), Ease::In, [0.0; 3]);
        s.lay(i, e, 0.35, on, Quat::from_rotation_x(1.5) * Quat::from_rotation_z(0.7), Ease::Line, [0.0, 0.10, 0.0]);
        s.size(i, q - 0.02, 0.03, 0.01, Ease::Line);
    } else {
        s.go(load, Dof::Size, t - 0.1, 0.1, 0.0, Ease::Out);
        for (d, was, v) in [(Dof::X, -1.0f32, [-0.52f32, 0.0]), (Dof::Y, 2.80, [1.76, BED + 0.24]), (Dof::Z, 4.60, [1.35, 0.0])] { s.go(load, d, t + 0.2, 0.9, v[0] - was, Ease::In); s.go(load, d, t + 1.1, 0.35, v[1] - was, Ease::Line); }
        s.go(load, Dof::RZ, t + 0.9, 0.55, 70.0, Ease::Line);
    }
    s.sound(t + 1.45, "arm.mill.tumble", on, 0.8, 0.8);
    s.say(there + 0.6, Voice::Head, "rest");
    // ---- one blow
    if !some { s.go(load, Dof::Size, q - 0.02, 0.03, -1.0, Ease::Line); s.go(cake, Dof::Size, q - 0.02, 0.03, 0.0, Ease::Line); }
    s.sound(q, "arm.mill.crunch", on, 0.9, 0.7);
    s.fx(q, 0.4, Fx::Shards, Spot::at([0.4, BED + 0.1, -0.3]), [0.7, 0.4, -0.6], 1.3);
    s.deed(q + 0.02, Deed::Crush(1.0));
    let (mut l, mut r) = (s.hand_at(rig.arm("left"), q - secs(3.0)), s.hand_at(rig.arm("right"), q - secs(3.0)));
    aside(s, it, &mut l, -1.0, 0.8);
    aside(s, it, &mut r, 1.0, 0.8);
    away(s, rig, j, it, q + secs(1.15), half, turn, [l, r], it.tue, false);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever is under it, and on whatever beat a job begins: each of the two strikes on every eighth beat of the house, Tuesday four after Monday, and whoever is to be struck three times is struck then.
    #[test]
    fn the_one_strikes_and_then_the_other_whoever_lies_there() {
        for long in [1.0f32, 2.0] {
            let sp = Spec { long, ..Default::default() };
            let rig = MAKE.bones(&sp);
            for (from, option) in [(0u32, 0u8), (3, 0), (7, 1), (12, 1), (5, 2), (4095, 4)] {
                let j = Job { option, seed: from as u64 + 1, has: 63, tall: 1.65, awake: true, beat: from, ..Default::default() };
                let s = score(&rig, &sp, &j);
                let blows: Vec<f32> = s.cues.iter().filter(|c| matches!(c.what, What::Sound("arm.mill.monday" | "arm.mill.tuesday", ..))).map(|c| c.t).collect();
                assert!(blows.len() >= 2, "{long} {option}: {}", blows.len());
                for t in blows { let n = (first(&j) + t / BEAT - strikes(&sp)).rem_euclid(GEAR); assert!(!(0.02..=7.98).contains(&n), "{long}, {option}, {from}: a blow at {n} of eight"); }
                let done: Vec<f32> = s.cues.iter().filter_map(|c| match c.what { What::Deed(Deed::Crush(_)) => Some(c.t), _ => None }).collect();
                assert_eq!(done.len(), [3, 3, 1, 0, 0][option as usize], "{long} {option}");
                assert!(s.long < secs(58.0), "{long} {option} {from}: {:.1} beats", s.long / BEAT);
            }
        }
    }
}
