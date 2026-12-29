//! The magpie: whatever shines. Behind the porter stands a dead tree of pipe and bone, and in the fork of it a nest of everything that ever shone in anybody's pocket. On a branch before the
//! nest, at the back of whoever is wheeled in, sits what built it: a bird of ribs and vertebrae, with table knives for feathers, a neck two metres long and a beak of brass. It has one eye,
//! which is a jeweller's glass. It puts its head on one side, sees, and has it; and it does not let go of a thing before it has played with it.
//!
//! From the longest limb of the tree hangs a crown of magnets, for days when there is a queue (`limb`, `crown`). The bird does not like it. It holds on when the current is on.
//!
//! What it does is in `magpie_score.rs`.

use super::rattle_plate as plate;
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::dice::stir;
use crate::kit::{Id, P3};
use crate::paint::{Ramp, Stuff, Weave};
use crate::rig::{Arm, Reach, Rests, Spot, Way};
use crate::score::Voice;
use crate::shapes::curve;
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{PI, TAU};

pub const MAKE: Make = Make {
    id: "magpie",
    name: "the magpie",
    sort: Sort::Station,
    room: [4.6, 4.4, 4.4],
    options: &[
        Choice { id: "eye", name: "By the eye", about: "It puts its head on one side, and sees what shines. It is never wrong, and it is never in a hurry.", takes: takes::BODY },
        Choice { id: "magnet", name: "By the magnet", about: "The crown comes down over them, and the current goes on. One keeps one's hands off one's pockets.", takes: takes::BODY },
        Choice { id: "last", name: "To the last one", about: "Whatever it has found, it looks once more. There has always been one more so far.", takes: takes::BODY },
        Choice { id: "dear", name: "What is it to you?", about: "It holds up one thing after another, and watches their face. The one they look at goes into the nest first.", takes: takes::BODY },
        Choice { id: "nest", name: "Turn the nest over", about: "What is theirs is picked out of what is everybody's, and given back.", takes: takes::BODY },
    ],
    build,
    habit,
    score: super::magpie_score::score,
    view: [2.0, 16.0, 4.0, 6.4],
};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Voice::Staff, "looks", Temper::Any, "Stand still. She wants to see you."),
    l(Voice::Staff, "looks", Temper::Exact, "Head up. Arms loose. She's looking."),
    l(Voice::Staff, "looks", Temper::Fond, "Look at her. Isn't she something, when she's looking?"),
    l(Voice::Staff, "looks", Temper::Sour, "Let her look. It's quicker."),
    l(Voice::Staff, "looks", Temper::Soft, "She only looks. It's only the looking, now."),
    l(Voice::Staff, "looks", Temper::Keen, "Look how quick she is! Look!"),
    l(Voice::Staff, "there", Temper::Any, "There. She's found it."),
    l(Voice::Staff, "there", Temper::Exact, "One."),
    l(Voice::Staff, "there", Temper::Fond, "Clever bird."),
    l(Voice::Staff, "there", Temper::Sour, "That took her long enough."),
    l(Voice::Staff, "there", Temper::Soft, "I'm sorry. She's seen it."),
    l(Voice::Staff, "there", Temper::Keen, "There! Did you see that? There!"),
    l(Voice::Staff, "once_more", Temper::Any, "There's one more."),
    l(Voice::Staff, "once_more", Temper::Exact, "One more. She isn't wrong."),
    l(Voice::Staff, "once_more", Temper::Fond, "Did you think she'd forgotten it?"),
    l(Voice::Staff, "once_more", Temper::Sour, "There's always one more."),
    l(Voice::Staff, "once_more", Temper::Soft, "You should have given it up at once."),
    l(Voice::Staff, "once_more", Temper::Keen, "I knew it! I knew there was one more!"),
    l(Voice::Staff, "nothing", Temper::Any, "Nothing. She'll sulk all evening."),
    l(Voice::Staff, "nothing", Temper::Exact, "Nil. Next."),
    l(Voice::Staff, "nothing", Temper::Fond, "Poor bird. Better luck with the next."),
    l(Voice::Staff, "nothing", Temper::Sour, "That's her offended, then."),
    l(Voice::Staff, "nothing", Temper::Soft, "There's nothing there. Leave it be, now."),
    l(Voice::Staff, "nothing", Temper::Keen, "Nothing? Not so much as a button?"),
    l(Voice::Staff, "ask", Temper::Any, "She'd like to know what it is to you."),
    l(Voice::Staff, "ask", Temper::Exact, "One thing at a time. Look at each."),
    l(Voice::Staff, "ask", Temper::Fond, "She doesn't look at the things, you know. She looks at your face."),
    l(Voice::Staff, "ask", Temper::Sour, "Don't pull a face. She reads them."),
    l(Voice::Staff, "ask", Temper::Soft, "Try not to look at it. Try not to mind."),
    l(Voice::Staff, "ask", Temper::Keen, "Now watch. She always knows."),
    l(Voice::Staff, "that_one", Temper::Any, "That one."),
    l(Voice::Staff, "that_one", Temper::Exact, "That one. Noted."),
    l(Voice::Staff, "that_one", Temper::Fond, "Oh, she does have an eye for it."),
    l(Voice::Staff, "that_one", Temper::Sour, "It's always the one with the story."),
    l(Voice::Staff, "that_one", Temper::Soft, "You looked at it. I saw you look."),
    l(Voice::Staff, "that_one", Temper::Keen, "That one! I'd have said that one!"),
    l(Voice::Staff, "crown", Temper::Any, "Hands away from your pockets."),
    l(Voice::Staff, "crown", Temper::Exact, "Current in three. Two. One."),
    l(Voice::Staff, "crown", Temper::Fond, "She hates this. Look at her holding on."),
    l(Voice::Staff, "crown", Temper::Sour, "Stand clear. That thing's had my keys twice this week."),
    l(Voice::Staff, "crown", Temper::Soft, "It won't hurt. It's only things it wants."),
    l(Voice::Staff, "crown", Temper::Keen, "Here they come!"),
    l(Voice::Staff, "back", Temper::Any, "Give it back, then. There's a good bird."),
    l(Voice::Staff, "back", Temper::Exact, "Property to be returned. All of it."),
    l(Voice::Staff, "back", Temper::Fond, "She knows where everything is. She always knows."),
    l(Voice::Staff, "back", Temper::Sour, "This is going to take all night."),
    l(Voice::Staff, "back", Temper::Soft, "You're getting them back. You really are."),
    l(Voice::Staff, "back", Temper::Keen, "Not that one. Not that one. That one!"),
    l(Voice::Victim, "here", Temper::Any, "It's looking at my things."),
    l(Voice::Victim, "here", Temper::Any, "That isn't an eye. That's for looking at watches."),
    l(Voice::Victim, "here", Temper::Any, "Hello, bird."),
    l(Voice::Victim, "here", Temper::Any, "It has knives. It's all knives."),
    l(Voice::Victim, "here", Temper::Pleads, "Somebody call it off. Please."),
    l(Voice::Victim, "here", Temper::Pleads, "Don't let it look at me like that. Please."),
    l(Voice::Victim, "here", Temper::Bargains, "There's a coin in there. One coin. Take that, and we're done."),
    l(Voice::Victim, "here", Temper::Bargains, "Look at the next one. The next one looks much richer than I do."),
    l(Voice::Victim, "here", Temper::Fights, "Shoo! Go on! Shoo!"),
    l(Voice::Victim, "here", Temper::Fights, "An inch nearer, and I'll have one of those knives out of you."),
    l(Voice::Victim, "here", Temper::Talks, "My neighbour fed one on the sill. It brought her buttons. It was smaller. It was very much smaller."),
    l(Voice::Victim, "here", Temper::Talks, "They can count, you know. Up to nine. I read that somewhere. Up to nine."),
    l(Voice::Victim, "here", Temper::Warns, "Keep your hands off your pockets. That's how it knows which one."),
    l(Voice::Victim, "here", Temper::Warns, "Don't look at what you've got. It watches where you look."),
    l(Voice::Victim, "here", Temper::Proud, "I have nothing that would interest you."),
    l(Voice::Victim, "here", Temper::Proud, "Stare if you must. I was brought up not to."),
    l(Voice::Victim, "here", Temper::Numb, "It's only looking. Let it look."),
    l(Voice::Victim, "here", Temper::Numb, "It knows already. It's only making sure."),
    l(Voice::Victim, "dear", Temper::Any, "Not that."),
    l(Voice::Victim, "dear", Temper::Any, "Not {thing}!"),
    l(Voice::Victim, "dear", Temper::Any, "Give that back. That isn't just anything. That's {thing}."),
    l(Voice::Victim, "dear", Temper::Pleads, "Please. Not {thing}. Anything else."),
    l(Voice::Victim, "dear", Temper::Pleads, "Don't drop it. Please don't drop it."),
    l(Voice::Victim, "dear", Temper::Bargains, "Take the rest. Take all the rest, and leave me that."),
    l(Voice::Victim, "dear", Temper::Bargains, "I'll find you something shinier. I will. I know where."),
    l(Voice::Victim, "dear", Temper::Fights, "Drop it! Drop it, you thieving scrapheap!"),
    l(Voice::Victim, "dear", Temper::Fights, "I'll wring your neck. All two metres of it!"),
    l(Voice::Victim, "dear", Temper::Talks, "It isn't worth anything. It really isn't. It really, really isn't."),
    l(Voice::Victim, "dear", Temper::Talks, "There's nothing about {thing}. There are thousands. You can see that it's ordinary."),
    l(Voice::Victim, "dear", Temper::Warns, "Don't let your face do anything. It goes by your face."),
    l(Voice::Victim, "dear", Temper::Proud, "I see. That one. Naturally."),
    l(Voice::Victim, "dear", Temper::Proud, "Have it, then. You will never know what it is."),
    l(Voice::Victim, "dear", Temper::Numb, "Yes. That's the one."),
    l(Voice::Victim, "dear", Temper::Numb, "I knew it would be that."),
    l(Voice::Victim, "mine", Temper::Any, "That's mine."),
    l(Voice::Victim, "mine", Temper::Any, "That's {thing}. That's mine."),
    l(Voice::Victim, "mine", Temper::Pleads, "That's mine. Could I have it back? Please?"),
    l(Voice::Victim, "mine", Temper::Bargains, "Half. We could say half."),
    l(Voice::Victim, "mine", Temper::Fights, "Mine! Can you say that? Mine!"),
    l(Voice::Victim, "mine", Temper::Fights, "Let go!"),
    l(Voice::Victim, "mine", Temper::Talks, "It's only {thing}. People have such things. It's perfectly usual."),
    l(Voice::Victim, "mine", Temper::Warns, "It likes it if you pull. Don't pull."),
    l(Voice::Victim, "mine", Temper::Proud, "I shall want a receipt for that."),
    l(Voice::Victim, "mine", Temper::Numb, "Take it."),
    l(Voice::Victim, "gone", Temper::Any, "That's everything. There isn't anything else."),
    l(Voice::Victim, "gone", Temper::Any, "It didn't even want them. It's looking for the next one already."),
    l(Voice::Victim, "gone", Temper::Any, "I never knew how much they weighed."),
    l(Voice::Victim, "gone", Temper::Pleads, "Could somebody write down whose they were?"),
    l(Voice::Victim, "gone", Temper::Bargains, "You've had your share. Now let me go."),
    l(Voice::Victim, "gone", Temper::Fights, "I hope you choke on it."),
    l(Voice::Victim, "gone", Temper::Talks, "Well. Less to carry. That's what one says, isn't it? Less to carry."),
    l(Voice::Victim, "gone", Temper::Warns, "It doesn't stop when you're empty. It stops when it's bored."),
    l(Voice::Victim, "gone", Temper::Proud, "I trust that will be all."),
    l(Voice::Victim, "gone", Temper::Numb, "Nothing left to look at."),
    l(Voice::Victim, "gone", Temper::Numb, "Empty. All right."),
    l(Voice::Victim, "nothing", Temper::Any, "I've nothing. I told the other one. I've nothing."),
    l(Voice::Victim, "nothing", Temper::Any, "Go on, look. There's nothing there."),
    l(Voice::Victim, "nothing", Temper::Pleads, "There's nothing there. Please believe it."),
    l(Voice::Victim, "nothing", Temper::Bargains, "If I had anything, you could have it."),
    l(Voice::Victim, "nothing", Temper::Fights, "Nothing! Nothing! Are you deaf as well?"),
    l(Voice::Victim, "nothing", Temper::Talks, "Fluff. There's some fluff. I could offer you fluff."),
    l(Voice::Victim, "nothing", Temper::Warns, "It's worse if you've nothing. It takes longer."),
    l(Voice::Victim, "nothing", Temper::Proud, "I have never owned anything it could want."),
    l(Voice::Victim, "nothing", Temper::Numb, "There was nothing before I came here, either."),
    l(Voice::Victim, "crown", Temper::Any, "What's that coming down?"),
    l(Voice::Victim, "crown", Temper::Any, "Even the bird's holding on."),
    l(Voice::Victim, "crown", Temper::Pleads, "Not that thing. Please, not that thing."),
    l(Voice::Victim, "crown", Temper::Bargains, "I'll turn them out myself! I'll turn out my own pockets!"),
    l(Voice::Victim, "crown", Temper::Fights, "Get it away from over me!"),
    l(Voice::Victim, "crown", Temper::Talks, "It's a lamp. It's a sort of lamp. They've hung it rather low, that's all."),
    l(Voice::Victim, "crown", Temper::Warns, "Hands up! Get your hands away from your pockets!"),
    l(Voice::Victim, "crown", Temper::Proud, "How very elaborate, for small change."),
    l(Voice::Victim, "crown", Temper::Numb, "Here it comes."),
    l(Voice::Victim, "pulls", Temper::Any, "My things are moving. By themselves."),
    l(Voice::Victim, "pulls", Temper::Any, "Did you see that? It moved!"),
    l(Voice::Victim, "pulls", Temper::Pleads, "Make it stop. Please, make it stop."),
    l(Voice::Victim, "pulls", Temper::Bargains, "All right! All right, take it!"),
    l(Voice::Victim, "pulls", Temper::Fights, "Oh no, you don't!"),
    l(Voice::Victim, "pulls", Temper::Talks, "That's only physics. That's perfectly ordinary physics."),
    l(Voice::Victim, "pulls", Temper::Warns, "If there's iron in you, hold on to something!"),
    l(Voice::Victim, "pulls", Temper::Proud, "My things are not in the habit of doing that."),
    l(Voice::Victim, "pulls", Temper::Numb, "There it goes."),
    l(Voice::Victim, "over", Temper::Any, "Is it finished?"),
    l(Voice::Victim, "over", Temper::Any, "It's stopped. I think it's stopped."),
    l(Voice::Victim, "over", Temper::Pleads, "Let that be all. Please, let that be all."),
    l(Voice::Victim, "over", Temper::Bargains, "That was fair. That was very fair. Can I go now?"),
    l(Voice::Victim, "over", Temper::Fights, "That's right, turn round. Go on."),
    l(Voice::Victim, "over", Temper::Talks, "There. That wasn't so bad. Was it? That wasn't so bad."),
    l(Voice::Victim, "over", Temper::Warns, "Don't breathe out yet."),
    l(Voice::Victim, "over", Temper::Proud, "Thank you. That will do."),
    l(Voice::Victim, "over", Temper::Numb, "It's never finished."),
    l(Voice::Victim, "plays", Temper::Any, "It's doing that on purpose."),
    l(Voice::Victim, "plays", Temper::Any, "It nearly dropped it!"),
    l(Voice::Victim, "plays", Temper::Pleads, "Careful! Please, careful!"),
    l(Voice::Victim, "plays", Temper::Bargains, "You can keep it, if you'll stop throwing it!"),
    l(Voice::Victim, "plays", Temper::Fights, "Stop playing with it!"),
    l(Voice::Victim, "plays", Temper::Talks, "It's only playing. Cats do that as well. Cats do that all the time."),
    l(Voice::Victim, "plays", Temper::Warns, "Don't clap. It'll only do it again."),
    l(Voice::Victim, "plays", Temper::Proud, "I am not going to look."),
    l(Voice::Victim, "plays", Temper::Numb, "Drop it, then."),
    l(Voice::Victim, "back", Temper::Any, "Is that for me?"),
    l(Voice::Victim, "back", Temper::Any, "That's it. That's mine. How did it know?"),
    l(Voice::Victim, "back", Temper::Any, "It's still warm. No. It's the lamp."),
    l(Voice::Victim, "back", Temper::Pleads, "Don't take it away again. Please."),
    l(Voice::Victim, "back", Temper::Bargains, "Keep half of it. No, I mean it. Keep half."),
    l(Voice::Victim, "back", Temper::Fights, "And the rest! There was more!"),
    l(Voice::Victim, "back", Temper::Talks, "Thank you. One says thank you, doesn't one? To a bird. Thank you."),
    l(Voice::Victim, "back", Temper::Warns, "Put it away quickly. It's looking at it again."),
    l(Voice::Victim, "back", Temper::Proud, "I should think so, too."),
    l(Voice::Victim, "back", Temper::Numb, "What would I do with it now?"),
    l(Voice::Watcher, "watches", Temper::Any, "Have you brought anything with you?"),
    l(Voice::Watcher, "watches", Temper::Any, "Look at it looking."),
    l(Voice::Watcher, "watches", Temper::Any, "It likes that one."),
    l(Voice::Watcher, "watches", Temper::Any, "They say it knows what you'd save from a fire."),
    l(Voice::Watcher, "watches", Temper::Any, "I leave my keys at home when I come here."),
    l(Voice::Watcher, "watches", Temper::Any, "It's never hurt anybody. It only takes."),
    l(Voice::Watcher, "watches", Temper::Any, "Is it alive?"),
    l(Voice::Watcher, "watches", Temper::Any, "How does it decide?"),
    l(Voice::Watcher, "watches", Temper::Any, "Somebody must have taught it. Mustn't they?"),
    l(Voice::Watcher, "watches", Temper::Any, "Don't wave. It'll think you've got something."),
    l(Voice::Watcher, "watches", Temper::Any, "All that, and it wants a button."),
];

/// So much larger than any that ever flew.
pub const BIG: f32 = 1.45;
/// The branch it sits on: how high, how far back; and where on it the bird is when nothing is going on.
pub const PERCH: [f32; 2] = [1.50, 0.38];
/// The middle of the bird, as it sits there; and where its legs begin, measured from that; and how long each is, to the heel and from there.
pub const BIRD: P3 = [-0.30, 2.36, 0.50];
/// And how far it is turned then, to where they come from: so that one sees its flank and the whole of its tail.
pub const SITS: f32 = -40.0;
pub const HIP: P3 = [0.120, -0.155, 0.035];
pub const LEG: [f32; 2] = [0.36, 0.42];
/// Where its neck begins, on the bird; and where its head is when it only sits.
pub const NAPE: P3 = [0.0, 0.25, -0.39];
pub const HEAD: P3 = [-0.22, 3.02, -0.86];
/// The end of its beak, measured from where the head sits on the neck.
pub const TIP: P3 = [0.0, -0.062 * BIG, -0.455 * BIG];
/// The middle of its glass, measured the same: it looks to its right.
pub const GLASS: P3 = [0.215 * BIG, 0.040 * BIG, -0.150 * BIG];
/// Where the light in its beak comes from, for a head of the usual size.
pub const THROAT: P3 = [0.0, -0.105, -0.500];
/// The middle of the looking glass at the end of its branch.
pub const MIRROR: P3 = [-1.50, 2.12, 0.44];
/// The nest: the middle of its rim, and how wide and deep it is.
pub const NEST: P3 = [-0.10, 1.40, 1.02];
pub const NEST_R: [f32; 2] = [1.22, 0.56];
/// Where the limb turns; its end, measured from there, when it stands over whoever is on the plate; how far round it goes until that is over the belt, and where it is left, in degrees.
pub const LIMB: P3 = [1.42, 2.45, 1.02];
pub const REACH: P3 = [-1.42, 1.62, -1.57];
pub const TO_BELT: f32 = 75.0;
pub const LEFT: f32 = -34.0;
/// How far under the end of the limb the crown hangs when it has been wound up.
pub const WOUND: f32 = 0.62;
/// How many feathers a wing has, and the tail.
pub const WING: usize = 8;
pub const TAIL: usize = 7;
pub const LAYERS: [&str; 4] = ["hoard0", "hoard1", "hoard2", "hoard3"];
/// What lies on top of the nest for playing with: nobody's any more.
pub const JUNK: [&str; 4] = ["junk0", "junk1", "junk2", "junk3"];
pub const BAUBLE: [&str; 6] = ["bauble0", "bauble1", "bauble2", "bauble3", "bauble4", "bauble5"];

/// Black, until the light falls on it: then green, then blue.
const RAVEN: Stuff = Stuff::new([0x0B0F14, 0x141E26, 0x1D343C, 0x2B565E, 0x4A8C8C, 0xB4E6DA], Weave::Brushed).run(0.0).polish(1.0).edge(1.5).grain(0.5);
/// Everything that shines, seen from so near that it is nothing in particular.
const GLITTER: Stuff = Stuff::new([0x2A1E10, 0x523C1C, 0x80602A, 0xB08A3C, 0xDCB860, 0xFFF0B4], Weave::Scale).into([0x24262A, 0x44484E, 0x6E7479, 0x9CA2A6, 0xC8CCCE, 0xF6F8F8], 0.42, 3.0).run(0.0).polish(1.0).edge(0.8).grain(1.6);
const TWIGS: Stuff = Stuff::new([0x17130F, 0x2B2419, 0x483B28, 0x695639, 0x8C7550, 0xB59C70], Weave::Nest).run(0.2).polish(0.35);
const RIBBON: Ramp = [0x3A0E12, 0x5A161B, 0x7C2226, 0x9E3232, 0xBE4A42, 0xD86C5C];
const RIBBON_BLUE: Ramp = [0x101C34, 0x182C52, 0x224074, 0x305898, 0x4A78B8, 0x74A0D4];

// ------------------------------------------------------------------------------------------------ what it is made of

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let brass = if black { S::STEEL } else { S::BRASS };
    idle::build(k);
    plate::build(k, s);
    tree(k, s, bone, brass);
    nest(k, s, bone, brass);
    limb(k, s, bone, brass);
    bird(k, s, bone, brass);
    k.block([1.42, 0.0, 1.05], [0.62, 2.4, 0.62]);
    k.block([-0.10, 0.0, 1.02], [2.4, 2.0, 1.0]);
    k.block([-1.42, 0.0, 0.40], [0.16, 1.6, 0.16]);
    k.socket("out.1", plate::BELT, [-1.0, 0.0, 0.0]);
}

/// Pipes, cables and long bones that have grown into one another, on roots that lift the floor; and the branch.
fn tree(k: &mut Bench, s: &Spec, bone: Stuff, brass: Stuff) {
    let mut d = k.dice.fork("tree");
    let line = [Vec3::new(1.42, -0.02, 1.02), Vec3::new(1.36, 0.55, 1.10), Vec3::new(1.49, 1.25, 0.98), Vec3::new(1.40, 1.90, 1.05), Vec3::new(1.42, 2.40, 1.02)];
    let mid = curve(&line, 5);
    let n = mid.len();
    // ---- six strands that go round one another on the way up
    for i in 0..6 {
        let (a0, turns) = (i as f32 / 6.0 * TAU, 0.85);
        let r = [0.062f32, 0.048, 0.070, 0.044, 0.058, 0.040][i];
        let m = [bone, S::SINEW_DARK, S::IRON, S::COPPER_PIPE, bone, S::HOSE][i];
        let path: Vec<(Vec3, f32)> = mid.iter().enumerate().map(|(j, c)| { let u = j as f32 / (n - 1) as f32; let a = a0 + u * turns * TAU; let w = 0.150 - 0.060 * u + 0.06 * (1.0 - u).powi(4); (*c + Vec3::new(a.cos() * w, 0.0, a.sin() * w), r * (1.12 - 0.25 * u)) }).collect();
        k.gut(&path, 7, m);
        // and each has a root
        let a = a0 + 0.2;
        let far = d.range(0.36, 0.54);
        let end = Vec3::new(a.cos() * far, 0.012, a.sin() * far * 0.9);
        if (1.02 + end.z) < 2.05 { k.gut(&[(Vec3::new(1.42 + a.cos() * 0.19, 0.16, 1.02 + a.sin() * 0.19), r * 1.1), (Vec3::new(1.42 + end.x * 0.72, 0.075, 1.02 + end.z * 0.72), r * 0.85), (Vec3::new(1.42 + end.x, 0.0, 1.02 + end.z), r * 0.40)], 6, m); }
    }
    k.lathe([1.42, 0.0, 1.02], [0.0, 1.0, 0.0], &[[0.34, 0.0], [0.30, 0.045], [0.20, 0.075]], 9, S::PLATE_RUST);
    // bands, where it has split; and a number on the lowest
    for (y, r) in [(0.50f32, 0.185f32), (1.62, 0.160), (2.28, 0.150)] { let (c, _) = crate::shapes::along(&mid, y + 0.02); k.lathe([c.x, y, c.z], [0.0, 1.0, 0.0], &[[r, 0.0], [r + 0.014, 0.006], [r + 0.014, 0.044], [r, 0.050]], 12, brass); }
    k.cube([1.36, 0.53, 0.900], [0.13, 0.085, 0.014], S::ENAMEL).draw(crate::kit::F::Front, |t, d| { let n = d.int(100, 999); t.write(1, 0, &n.to_string()[..2], 1, [40, 30, 24, 255]); });
    // ---- limbs that hold the nest up; and a crutch, for its other end
    let m = if s.house == 1 { S::IRON } else { bone };
    k.gut(&[(Vec3::new(1.42, 0.62, 1.04), 0.085), (Vec3::new(1.12, 0.74, 1.00), 0.070), (Vec3::new(0.66, 0.80, 1.10), 0.058), (Vec3::new(0.10, 0.84, 1.02), 0.052), (Vec3::new(-0.62, 0.92, 1.12), 0.040), (Vec3::new(-1.06, 1.18, 1.06), 0.026)], 7, m);
    k.gut(&[(Vec3::new(1.40, 0.98, 0.98), 0.066), (Vec3::new(1.10, 1.02, 0.72), 0.052), (Vec3::new(0.72, 1.00, 0.62), 0.042), (Vec3::new(0.20, 0.94, 0.66), 0.034), (Vec3::new(-0.40, 0.98, 0.64), 0.024)], 6, m);
    k.gut(&[(Vec3::new(1.45, 1.05, 1.12), 0.056), (Vec3::new(1.16, 1.20, 1.44), 0.040), (Vec3::new(0.74, 1.22, 1.50), 0.028)], 6, S::SINEW_DARK);
    k.gut(&[(Vec3::new(-0.92, 0.0, 1.08), 0.030), (Vec3::new(-0.86, 0.45, 1.05), 0.024), (Vec3::new(-0.80, 0.90, 1.08), 0.028)], 7, S::HIDE);
    k.lathe([-0.92, 0.0, 1.08], [0.0, 1.0, 0.0], &[[0.040, 0.0], [0.040, 0.030], [0.030, 0.050]], 7, S::RUBBER);
    k.gut(&[(Vec3::new(-0.98, 0.95, 1.08), 0.022), (Vec3::new(-0.80, 0.90, 1.08), 0.034), (Vec3::new(-0.62, 0.95, 1.08), 0.022)], 6, S::WEBBING.into(S::HIDE.ramp, 0.6, 5.0));
    // ---- the branch: out of the trunk, and worn as bright as a banister from where it is straight
    let (y, z) = (PERCH[0], PERCH[1]);
    k.gut(&[(Vec3::new(1.46, 1.40, 0.96), 0.062), (Vec3::new(1.44, 1.44, 0.72), 0.050), (Vec3::new(1.38, 1.485, 0.50), 0.042), (Vec3::new(1.26, y, z + 0.01), 0.036), (Vec3::new(1.12, y, z), 0.032)], 7, m);
    k.tube([1.14, y, z], [-1.36, y, z], 0.0285, 9, S::STEEL.rust(0.04, 5.0).polish(1.0));
    for i in 0..11 { let x = -1.24 + 0.228 * i as f32 + d.range(-0.04, 0.04); k.lathe([x, y, z], [1.0, 0.0, 0.0], &[[0.0292, 0.0], [0.0318, 0.004], [0.0318, 0.010], [0.0292, 0.014]], 9, if i % 3 == 0 { S::RUSTED } else { S::STEEL }); }
    k.lathe([-1.36, y, z], [-1.0, 0.0, 0.0], &[[0.030, -0.01], [0.046, 0.010], [0.050, 0.040], [0.034, 0.066], [0.012, 0.076]], 9, brass);
    // its other end lies in a forked stick
    k.gut(&[(Vec3::new(-1.44, 0.0, 0.40), 0.036), (Vec3::new(-1.41, 0.60, 0.36), 0.030), (Vec3::new(-1.43, 1.16, 0.40), 0.030), (Vec3::new(-1.42, 1.455, 0.385), 0.034)], 7, m);
    for dz in [-0.075f32, 0.075] { k.gut(&[(Vec3::new(-1.42, 1.36, 0.385), 0.026), (Vec3::new(-1.42, 1.47, 0.385 + dz * 0.9), 0.020), (Vec3::new(-1.41, 1.60, 0.385 + dz * 1.3), 0.008)], 6, m); }
    k.lathe([-1.44, 0.0, 0.40], [0.0, 1.0, 0.0], &[[0.13, 0.0], [0.12, 0.020], [0.045, 0.055]], 9, S::PLATE_RUST);
    // ---- a looking glass, that belonged to somebody
    let g = Vec3::from(MIRROR);
    k.gut(&[(Vec3::new(-1.42, 1.56, 0.44), 0.010), (Vec3::new(-1.47, 1.74, 0.45), 0.013), (g - Vec3::Y * 0.17, 0.011)], 6, brass);
    k.lathe([g.x - 0.022, g.y, g.z], [1.0, 0.10, -0.12], &[[0.150, 0.0], [0.176, 0.006], [0.176, 0.022], [0.150, 0.030]], 16, brass);
    k.lathe([g.x + 0.004, g.y + 0.002, g.z - 0.003], [1.0, 0.10, -0.12], &[[0.152, 0.0], [0.150, 0.003]], 16, S::STEEL.rust(0.0, 1.0).polish(1.0));
    for i in 0..7 { let a = i as f32 / 7.0 * TAU + 0.3; k.lathe([g.x - 0.012, g.y + a.sin() * 0.182, g.z + a.cos() * 0.182], [1.0, 0.0, 0.0], &[[0.016, -0.006], [0.020, 0.004], [0.010, 0.016]], 6, brass); }
    // the ring on which the long limb turns
    k.lathe([LIMB[0], LIMB[1] - 0.075, LIMB[2]], [0.0, 1.0, 0.0], &[[0.12, 0.0], [0.17, 0.015], [0.17, 0.045], [0.12, 0.060]], 14, brass);
    k.gear([LIMB[0], LIMB[1] - 0.012, LIMB[2]], [0.0, 1.0, 0.0], 0.165, 22, 0.018, 0.020, S::STEEL);
    // and twigs, with a few things that were too heavy to be brought any further
    for (a, b, c) in [([1.40f32, 1.92f32, 1.02f32], [1.74f32, 2.14f32, 0.86f32], [1.96f32, 2.06f32, 0.80f32]), ([1.46, 1.40, 1.06], [1.80, 1.62, 1.16], [2.02, 1.58, 1.10]), ([1.42, 2.10, 1.06], [1.30, 2.30, 1.34], [1.06, 2.34, 1.42])] {
        k.gut(&[(Vec3::from(a), 0.040), (Vec3::from(a).lerp(b.into(), 0.6) + Vec3::Y * 0.03, 0.026), (Vec3::from(b), 0.018), (Vec3::from(c), 0.006)], 6, m);
    }
    for (i, at) in [[1.90f32, 2.075f32, 0.82f32], [1.96, 1.60, 1.12], [1.14, 2.33, 1.40]].into_iter().enumerate() { bauble(k, BAUBLE[i], at, i, brass); }
}
/// Something small that shines, about the place it would hang by. Nobody's any more.
fn trinket(k: &mut Bench, n: usize, brass: Stuff) {
    let ring = |k: &mut Bench, c: Vec3, r: f32, t: f32, m: Stuff| { let v: Vec<(Vec3, f32)> = (0..=7).map(|i| { let a = i as f32 / 7.0 * TAU; (c + Vec3::new(a.cos() * r, a.sin() * r, 0.0), t) }).collect(); k.gut(&v, 4, m); };
    match n % 9 {
        0 => { ring(k, Vec3::Y * -0.020, 0.019, 0.0045, brass); k.beam([0.0, -0.038, 0.0], [0.0, -0.110, 0.0], 0.008, 0.008, brass); k.cube([0.014, -0.098, 0.0], [0.024, 0.022, 0.006], brass); }
        1 => { ring(k, Vec3::Y * -0.010, 0.009, 0.0035, S::STEEL); k.lathe([0.0, -0.050, -0.009], [0.0, 0.0, 1.0], &[[0.026, 0.0], [0.031, 0.004], [0.031, 0.014], [0.026, 0.018]], 10, if n % 2 == 0 { brass } else { S::STEEL }); k.lathe([0.0, -0.050, -0.010], [0.0, 0.0, -1.0], &[[0.025, 0.0], [0.024, 0.001]], 10, S::SHELL); }
        2 => { for x in [-0.030f32, 0.030] { ring(k, Vec3::new(x, -0.030, 0.0), 0.024, 0.0035, brass); } k.beam([-0.008, -0.026, 0.0], [0.008, -0.026, 0.0], 0.005, 0.005, brass); k.beam([-0.054, -0.026, 0.0], [-0.058, -0.030, 0.085], 0.004, 0.004, brass); }
        3 => { k.cube([0.0, -0.030, 0.0], [0.030, 0.058, 0.005], Stuff::new(if n % 2 == 0 { RIBBON } else { RIBBON_BLUE }, Weave::Strap).run(0.0)); k.lathe([0.0, -0.086, -0.004], [0.0, 0.0, 1.0], &[[0.026, 0.0], [0.027, 0.003], [0.024, 0.008]], 8, brass); }
        4 => { k.loft(&[([0.0, 0.0, 0.0], [0.010, 0.006], 2.4), ([0.0, -0.085, 0.0], [0.012, 0.005], 2.4), ([0.0, -0.110, 0.0], [0.034, 0.010], 2.0), ([0.0, -0.150, 0.004], [0.028, 0.006], 2.0)], [0.0, -1.0, 0.0], 6, S::STEEL); }
        5 => { k.lathe([0.0, -0.010, 0.0], [0.0, -1.0, 0.0], &[[0.006, 0.0], [0.011, 0.004], [0.013, 0.026]], 8, if n % 2 == 0 { S::STEEL } else { brass }); }
        6 => { ring(k, Vec3::Y * -0.016, 0.014, 0.0040, brass); k.lathe([0.0, -0.034, 0.0], [0.0, -1.0, 0.0], &[[0.004, 0.0], [0.009, 0.004], [0.002, 0.012]], 5, [S::LAMP_RED, S::GLASS, S::LAMP_COLD][n / 9 % 3]); }
        7 => { k.lathe([0.0, -0.020, -0.002], [0.1, 0.1, 1.0], &[[0.018, 0.0], [0.018, 0.005]], 8, if n % 2 == 0 { S::COPPER } else { brass }); }
        _ => { k.plate([0.0, -0.040, 0.0], &[[0.0, 0.040], [0.010, 0.012], [0.038, 0.010], [0.016, -0.008], [0.024, -0.036], [0.0, -0.018], [-0.024, -0.036], [-0.016, -0.008], [-0.038, 0.010], [-0.010, 0.012]], 0.006, brass); }
    }
}
/// A string of them, that hangs from a twig.
fn bauble(k: &mut Bench, name: &str, at: P3, n: usize, brass: Stuff) {
    let long = 0.16 + 0.05 * (n * 7 % 5) as f32;
    k.part(name, at, |k| {
        k.beam([0.0, 0.01, 0.0], [0.0, -long, 0.0], 0.004, 0.004, S::IRON);
        k.moved([0.0, -long, 0.0], |k| trinket(k, n * 5 + 1, brass));
        k.within(Affine3A::from_translation(Vec3::new(0.008, -long * 0.55, 0.0)) * Affine3A::from_rotation_y(1.1), |k| trinket(k, n * 3 + 2, brass));
    });
}

/// A place in the frame of the umbrella: at that angle, so far out, so high.
fn at_rib(a: f32, r: f32, y: f32) -> Vec3 {
    Vec3::new(a.cos() * r, y, a.sin() * r)
}
/// Of wire, umbrella ribs, spoons, spectacles; and in it, on it, over the rim of it, everything else.
fn nest(k: &mut Bench, s: &Spec, _bone: Stuff, brass: Stuff) {
    let mut d = k.dice.fork("nest");
    let c = Vec3::from(NEST);
    let [rx, rz] = NEST_R;
    k.within(Affine3A::from_scale_rotation_translation(Vec3::new(rx, 1.0, rz), Quat::IDENTITY, c - Vec3::Y * 0.52), |k| {
        k.vessel([0.0; 3], &[[0.34, 0.0], [0.72, 0.10], [0.93, 0.28], [1.0, 0.46], [0.97, 0.53]], 0.09, 18, TWIGS, S::OIL);
    });
    // ---- what it is woven of sticks out
    for i in 0..30 {
        let a = i as f32 / 30.0 * TAU + d.range(-0.08, 0.08);
        let (y, out) = (d.range(-0.40, 0.02), d.range(0.10, 0.24));
        let r = if y < -0.25 { 0.86 } else { 1.0 };
        let at = c + Vec3::new(a.cos() * rx * r * 0.95, y, a.sin() * rz * r * 0.95);
        let along = Vec3::new(-a.sin() + a.cos() * d.range(0.3, 0.9), d.range(-0.25, 0.7), a.cos() + a.sin() * d.range(0.3, 0.9)).normalize();
        // (nothing of it hangs over the belt)
        let end = at + along * out * 1.4;
        if end.z > 1.58 && end.y < 1.74 || at.z > 1.54 { continue; }
        match i % 5 {
            0 => { let q = Quat::from_rotation_arc(Vec3::NEG_Y, along); k.within(Affine3A::from_scale_rotation_translation(Vec3::splat(1.8), q, at - along * 0.05), |k| trinket(k, 4, brass)); }
            1 => { k.beam((at - along * out).into(), end.into(), 0.008, 0.008, S::STEEL); }
            2 => { k.gut(&[(at - along * out * 0.8, 0.007), (at + Vec3::Y * 0.02, 0.008), (end, 0.004)], 4, S::COPPER); }
            3 => { k.within(Affine3A::from_scale_rotation_translation(Vec3::splat(1.8), Quat::from_rotation_y(d.range(0.0, 6.0)), at + Vec3::new(a.cos(), 0.0, a.sin()) * 0.05), |k| trinket(k, d.below(9), brass)); }
            _ => { k.gut(&[(at - along * out * 1.2, 0.010), (at + Vec3::new(a.cos(), 0.0, a.sin()) * 0.03, 0.011), (end, 0.007)], 4, if s.house == 1 { S::IRON } else { TWIGS }); }
        }
    }
    // ---- what it is full of: a hill of it, that has grown over the rim (all of it stands lower as long as there is less)
    let floor = c.y - 0.20;
    let hill = |r: f32| 0.60 * (1.0 - r * r).max(0.0).powf(0.72) + 0.04;
    // (nothing in it lies smoothly: it has been thrown there)
    let lump = |a: f32, r: f32| 0.055 * ((a * 3.0 + r * 7.0).sin() + (a * 5.0 - r * 11.0 + 1.7).sin()) * (1.0 - r).max(0.0).powf(0.5);
    let m = k.part("mound", [c.x, floor, c.z], |k| k.within(Affine3A::from_scale(Vec3::new(rx, 1.0, rz)), |k| {
        let rings: Vec<Vec<Vec3>> = [0.90f32, 0.82, 0.68, 0.52, 0.36, 0.20, 0.06].iter().map(|r| (0..20).map(|i| { let a = i as f32 / 20.0 * TAU; Vec3::new(a.cos() * r, hill(*r) + lump(a, *r), a.sin() * r) }).collect()).collect();
        k.skin(&rings, [false, true], GLITTER);
    }));
    // a lantern from some front door. It was alight when it was brought, and nobody has ever put it out
    k.on(m, |k| k.within(Affine3A::from_translation(Vec3::new(-0.62, hill(0.55) - 0.05, -0.12)) * Affine3A::from_rotation_z(0.42) * Affine3A::from_rotation_x(-0.25), |k| {
        k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.075, 0.0], [0.080, 0.012], [0.060, 0.030]], 6, brass);
        k.lathe([0.0, 0.030, 0.0], [0.0, 1.0, 0.0], &[[0.052, 0.0], [0.070, 0.090], [0.064, 0.140]], 6, if s.house == 1 { S::LAMP_COLD } else { S::LAMP_AMBER });
        for i in 0..6 { let a = i as f32 / 6.0 * TAU; k.beam([a.cos() * 0.056, 0.026, a.sin() * 0.056], [a.cos() * 0.074, 0.172, a.sin() * 0.074], 0.008, 0.008, S::IRON); }
        k.lathe([0.0, 0.168, 0.0], [0.0, 1.0, 0.0], &[[0.090, 0.0], [0.050, 0.050], [0.016, 0.070], [0.020, 0.090]], 6, brass);
        k.lamp([0.05, 0.16, -0.16], if s.house == 1 { [0.60, 0.80, 1.0] } else { [1.0, 0.74, 0.36] }, 2.6);
    }));
    // ---- and the pride of it, that is another one in each of the three: a cage, in which somebody kept a bird; an umbrella, that has lost its silk; the horn of a gramophone
    k.on(m, |k| k.within(Affine3A::from_translation(Vec3::new(0.82, hill(0.70) - 0.04, 0.10)), |k| match s.variant % 3 {
        0 => k.within(Affine3A::from_rotation_z(-0.20) * Affine3A::from_rotation_x(-0.10) * Affine3A::from_scale(Vec3::splat(1.45)), |k| {
            k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.150, 0.0], [0.165, 0.010], [0.165, 0.035], [0.140, 0.045]], 12, brass);
            for i in 0..12 {
                let a = i as f32 / 12.0 * TAU;
                // (the door of it stands open, on the side from which one looks)
                if i == 9 { continue; }
                let (x, z) = (a.cos() * 0.148, a.sin() * 0.148);
                k.gut(&[(Vec3::new(x, 0.03, z), 0.0042), (Vec3::new(x, 0.30, z), 0.0042), (Vec3::new(x * 0.72, 0.405, z * 0.72), 0.0042), (Vec3::new(x * 0.10, 0.452, z * 0.10), 0.0042)], 4, brass);
            }
            k.lathe([0.0, 0.180, 0.0], [0.0, 1.0, 0.0], &[[0.146, 0.0], [0.153, 0.004], [0.146, 0.009]], 12, brass);
            k.lathe([0.0, 0.445, 0.0], [0.0, 1.0, 0.0], &[[0.020, 0.0], [0.026, 0.012], [0.010, 0.030], [0.016, 0.046], [0.006, 0.060]], 7, brass);
            k.beam([-0.140, 0.20, 0.0], [0.140, 0.20, 0.0], 0.010, 0.010, S::HIDE);
            k.cube_r([0.075, 0.13, -0.205], [0.004, 0.15, 0.075], [0.0, 24.0, 0.0], S::STEEL);
        }),
        1 => k.within(Affine3A::from_rotation_z(0.16) * Affine3A::from_rotation_x(-0.10) * Affine3A::from_scale(Vec3::splat(1.15)), |k| {
            k.tube([0.0, -0.05, 0.0], [0.0, 0.78, 0.0], 0.008, 6, S::STEEL);
            k.lathe([0.0, 0.765, 0.0], [0.0, 1.0, 0.0], &[[0.018, 0.0], [0.022, 0.014], [0.010, 0.026], [0.004, 0.075]], 7, brass);
            k.lathe([0.0, 0.400, 0.0], [0.0, 1.0, 0.0], &[[0.016, 0.0], [0.020, 0.010], [0.016, 0.050]], 7, brass);
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU + 0.2;
                let at = |r: f32, y: f32| at_rib(a, r, y);
                // (two of its ribs have turned round in some storm)
                let up = if i == 2 || i == 5 { 0.34 } else { 0.0 };
                k.gut(&[(at(0.012, 0.775), 0.0050), (at(0.21, 0.735 + up * 0.35), 0.0045), (at(0.37, 0.600 + up), 0.0040), (at(0.42, 0.505 + up * 1.4), 0.0055)], 4, S::STEEL);
                k.beam(at(0.018, 0.425).into(), at(0.21, 0.735 + up * 0.35).into(), 0.005, 0.005, S::STEEL);
            }
            // what is left of the silk
            k.quad([at_rib(0.2, 0.012, 0.770), at_rib(0.2, 0.30, 0.665), at_rib(0.985, 0.24, 0.705), at_rib(0.985, 0.012, 0.770)], None, S::HIDE.lit(0.4));
        }),
        _ => k.within(Affine3A::from_rotation_z(-0.30) * Affine3A::from_rotation_x(-0.62) * Affine3A::from_scale(Vec3::splat(1.30)), |k| {
            k.vessel([0.0; 3], &[[0.024, 0.0], [0.030, 0.12], [0.046, 0.24], [0.078, 0.35], [0.132, 0.44], [0.205, 0.500], [0.262, 0.525]], 0.010, 14, brass, S::PLATE_DARK);
        }),
    }));
    // ---- and layer upon layer: the more, the longer it has been at it
    for (j, name) in LAYERS.into_iter().enumerate() {
        k.on(m, |k| k.part(name, [0.0, 0.0, 0.0], |k| for i in 0..18 {
            let u = ((i * 13 + j * 5) as f32 * 0.618).fract();
            let (r, a) = ((0.02 + 0.86 * u).sqrt() * 0.92, (i as f32 * 2.399 + j as f32 * 1.1) % TAU);
            let q = Quat::from_rotation_y(d.range(0.0, 6.28)) * Quat::from_rotation_x(-1.35 + d.range(-0.35, 0.7)) * Quat::from_rotation_z(d.range(-0.5, 0.5));
            // (a third of it stands up out of the rest)
            let (q, up) = if i % 3 == 0 { (Quat::from_rotation_y(d.range(0.0, 6.28)) * Quat::from_rotation_z(PI + d.range(-0.5, 0.5)), -0.06) } else { (q, 0.012) };
            k.within(Affine3A::from_scale_rotation_translation(Vec3::splat(d.range(2.2, 3.4)), q, Vec3::new(a.cos() * r * rx, hill(r) + lump(a, r) + up, a.sin() * r * rz)), |k| trinket(k, i * 4 + j * 3 + d.below(3), brass));
        }));
    }
    // ---- and four that it has taken up more often than the others
    for (i, n) in JUNK.into_iter().enumerate() {
        let (x, z) = ([-0.32f32, -0.06, 0.24, 0.52][i], [-0.24f32, -0.30, -0.22, -0.26][i]);
        let r = ((x / rx).powi(2) + (z / rz).powi(2)).sqrt();
        k.on(m, |k| k.part(n, [x, hill(r) + 0.03, z], |k| k.within(Affine3A::from_rotation_x(-0.9) * Affine3A::from_scale(Vec3::splat(2.2)), |k| match i { 0 => trinket(k, 2, brass), 1 => trinket(k, 13, brass), 2 => trinket(k, 12, brass), _ => trinket(k, 0, brass) })));
    }
}

/// The limb that goes out over whoever stands there, and turns; and what hangs from it.
fn limb(k: &mut Bench, s: &Spec, bone: Stuff, brass: Stuff) {
    let black = s.house == 1;
    let e = Vec3::from(REACH);
    let b = k.part("limb", LIMB, |k| {
        k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.145, 0.0], [0.150, 0.020], [0.115, 0.060]], 12, S::IRON);
        super::porter::column(k, &[[0.0, 0.05, 0.0], [0.06, 0.46, 0.05], [-0.06, 0.96, -0.02], [-0.42, 1.40, -0.40], [-0.86, 1.62, -0.92], [-1.20, 1.70, -1.34], [e.x, e.y + 0.05, e.z]], [0.5, 1.0, 0.6], 0.230, 0.100, bone);
        k.gut(&[(Vec3::new(0.0, 0.02, 0.0), 0.060), (Vec3::new(0.06, 0.46, 0.05), 0.052), (Vec3::new(-0.06, 0.96, -0.02), 0.044), (Vec3::new(-0.42, 1.40, -0.40), 0.034), (Vec3::new(-0.86, 1.62, -0.92), 0.026), (Vec3::new(-1.20, 1.70, -1.34), 0.022), (e + Vec3::Y * 0.05, 0.020)], 6, S::SINEW_DARK);
        for (x, z, m) in [(0.08f32, 0.05f32, S::SINEW_DARK), (-0.06, 0.09, S::COPPER_PIPE), (0.03, -0.09, S::SINEW)] { k.gut(&[(Vec3::new(x, 0.03, z), 0.030), (Vec3::new(0.06 + x * 1.2, 0.48, 0.05 + z), 0.024), (Vec3::new(-0.06 + x, 1.00, -0.02 + z), 0.026), (Vec3::new(-0.44 + x * 0.6, 1.45, -0.40 + z * 0.8), 0.018), (Vec3::new(-0.88 + x * 0.4, 1.665, -0.92 + z * 0.5), 0.014)], 5, m); }
        // twigs on it, that have died
        for (a, c) in [([0.06f32, 0.62f32, 0.04f32], [0.42f32, 0.96f32, 0.20f32]), ([-0.20, 1.18, -0.18], [0.10, 1.62, -0.44]), ([-0.62, 1.52, -0.64], [-0.86, 1.86, -0.40]), ([-0.98, 1.66, -1.06], [-1.28, 1.86, -0.86])] { let (a, c) = (Vec3::from(a), Vec3::from(c)); k.gut(&[(a, 0.034), (a.lerp(c, 0.5) + Vec3::Y * 0.03, 0.020), (c, 0.005)], 5, bone); }
        // the wheel the cable runs over
        for z in [-0.030f32, 0.030] { k.cube([e.x, e.y + 0.02, e.z + z], [0.060, 0.150, 0.012], S::IRON); }
        k.lathe([0.0, 1.10, 0.06], [0.0, 0.3, 1.0], &[[0.09, -0.05], [0.09, 0.05]], 10, S::IRON);
    });
    k.on(b, |k| { k.part("sheave", e.into(), |k| { k.lathe([0.0, 0.0, -0.016], [0.0, 0.0, 1.0], &[[0.066, 0.0], [0.054, 0.010], [0.054, 0.022], [0.066, 0.032]], 12, brass); k.tube([0.0, 0.0, -0.042], [0.0, 0.0, 0.042], 0.012, 6, S::STEEL); }); });
    for (i, at) in [[0.40f32, 0.945f32, 0.19f32], [0.09, 1.60, -0.43], [-1.27, 1.85, -0.865]].into_iter().enumerate() { k.on(b, |k| bauble(k, BAUBLE[3 + i], at, 3 + i, brass)); }
    // ---- the crown, upside down
    let c = k.on(b, |k| k.part("crown", [e.x, e.y - WOUND, e.z], |k| {
        k.lathe([0.0, 0.18, 0.0], [0.0, 1.0, 0.0], &[[0.020, 0.0], [0.040, 0.016], [0.040, 0.050], [0.016, 0.072]], 8, brass);
        for i in 0..4 { let a = i as f32 / 4.0 * TAU + 0.4; k.gut(&[(Vec3::new(a.cos() * 0.30, 0.045, a.sin() * 0.30), 0.011), (Vec3::new(a.cos() * 0.20, 0.155, a.sin() * 0.20), 0.010), (Vec3::new(a.cos() * 0.02, 0.200, a.sin() * 0.02), 0.012)], 5, if black { S::BLACK_IRON } else { brass }); }
        k.lathe([0.0, -0.030, 0.0], [0.0, 1.0, 0.0], &[[0.292, 0.0], [0.322, 0.008], [0.322, 0.066], [0.292, 0.074]], 20, if black { S::BLACK_IRON } else { brass });
        k.ring([0.0, 0.008, 0.0], 16, 0.324, |k, i| k.bolt([0.0; 3], [0.0, 0.0, -1.0], 0.012, if i % 2 == 0 { S::STEEL } else { S::COPPER }));
        // eight horseshoes, their ends down
        k.ring([0.0, -0.030, 0.0], 8, 0.300, |k, _| {
            k.gut(&[(Vec3::new(-0.044, -0.115, 0.0), 0.0165), (Vec3::new(-0.046, -0.040, 0.0), 0.0170), (Vec3::new(-0.026, 0.004, 0.0), 0.0170), (Vec3::new(0.026, 0.004, 0.0), 0.0170), (Vec3::new(0.046, -0.040, 0.0), 0.0170), (Vec3::new(0.044, -0.115, 0.0), 0.0165)], 5, S::ENAMEL_RED);
            for x in [-0.044f32, 0.044] { k.tube([x, -0.142, 0.0], [x, -0.105, 0.0], 0.0175, 6, S::BLADE); }
        });
        k.lathe([0.0, -0.020, 0.0], [0.0, 1.0, 0.0], &[[0.275, 0.0], [0.285, 0.010], [0.285, 0.044], [0.275, 0.054]], 16, S::COIL);
        // it says when it is on
        k.lathe([0.0, 0.245, 0.0], [0.0, 1.0, 0.0], &[[0.018, 0.0], [0.024, 0.016], [0.010, 0.040]], 7, if black { S::LAMP_COLD } else { S::LAMP_RED });
        k.lamp([0.0, -0.06, 0.0], if black { [0.45, 0.70, 1.0] } else { [1.0, 0.42, 0.22] }, 2.6);
    }));
    k.strand("cable", (b, e.into(), [0.0, -1.0, 0.0]), (c, [0.0, 0.25, 0.0], [0.0, 1.0, 0.0]), 2.60, 16, 0.008, 5, false, [0.0, 0.0, 0.0], S::STEEL);
    k.strand("current", (b, [e.x + 0.10, e.y + 0.05, e.z + 0.10], [0.2, -1.0, 0.2]), (c, [0.0, 0.20, 0.03], [0.2, 1.0, 0.2]), 2.90, 16, 0.011, 5, false, [0.2, 0.4, 0.003], S::HOSE);
}

/// A knife out of a drawer, for a feather: it lies along +z, thin across x (`flat`: across y), its handle at nought.
fn feather(k: &mut Bench, long: f32, wide: f32, flat: bool, blade: Stuff, handle: Stuff) {
    let r = |z: f32, w: f32, t: f32| ([0.0, 0.0, z], if flat { [w, t] } else { [t, w] }, 2.6);
    k.loft(&[r(-0.010, wide * 0.42, 0.012), r(long * 0.12, wide * 0.52, 0.014), r(long * 0.27, wide * 0.44, 0.012)], [0.0, 0.0, 1.0], 6, handle);
    k.loft(&[r(long * 0.25, wide * 0.55, 0.007), r(long * 0.42, wide, 0.0065), r(long * 0.86, wide * 0.92, 0.0050), r(long, wide * 0.24, 0.0030)], [0.0, 0.0, 1.0], 6, blade);
}
/// Half a shell along the back of something, open below (or above, if `up` is -1): at so many places along z how wide and high it is, and how high its middle; so many degrees round to either side.
fn mantle(k: &mut Bench, rows: &[(f32, f32, f32, f32)], round: f32, up: f32, thick: f32, m: Stuff) {
    let n = 8usize;
    let rings: Vec<Vec<Vec3>> = rows.iter().map(|(z, w, h, y)| {
        let at = |i: usize, t: f32| { let a = (i as f32 / (n - 1) as f32 * 2.0 - 1.0) * round.to_radians(); Vec3::new(a.sin() * (w * 0.5 - t), y + up * a.cos() * (h * 0.5 - t), *z) };
        (0..n).map(|i| at(i, 0.0)).chain((0..n).rev().map(|i| at(i, thick))).collect()
    }).collect();
    k.skin(&rings, [false, false], m);
}

/// The bird.
fn bird(k: &mut Bench, s: &Spec, bone: Stuff, brass: Stuff) {
    let black = s.house == 1;
    let v = s.variant as usize % 3;
    let white = if black { S::STEEL.lit(1.2) } else { S::SHELL.run(0.3) };
    let b = k.bone("bird", BIRD);
    let big = Affine3A::from_scale(Vec3::splat(BIG));
    k.on(b, |k| k.within(big, |k| {
        // ---- a spine, and what hangs from it
        k.spine(&[[0.0, 0.17, -0.27], [0.0, 0.175, -0.05], [0.0, 0.14, 0.20], [0.0, 0.08, 0.36]], [0.0, 1.0, 0.0], 0.100, 0.066, bone);
        k.ribs([0.0, 0.13, -0.20], [0.0, 0.11, 0.18], [0.0, 1.0, 0.0], 6, 0.31, 0.33, 0.0125, bone);
        k.gut(&[(Vec3::new(0.0, -0.02, -0.29), 0.022), (Vec3::new(0.0, -0.17, -0.19), 0.026), (Vec3::new(0.0, -0.215, -0.02), 0.024), (Vec3::new(0.0, -0.16, 0.16), 0.016)], 6, bone);
        // its coat: black above, white below, and between the two one looks in
        mantle(k, &[(-0.33, 0.16, 0.17, 0.11), (-0.24, 0.30, 0.27, 0.075), (-0.08, 0.36, 0.33, 0.055), (0.12, 0.32, 0.30, 0.050), (0.28, 0.21, 0.20, 0.060), (0.38, 0.11, 0.12, 0.070)], 98.0, 1.0, 0.010, RAVEN);
        mantle(k, &[(-0.31, 0.14, 0.16, 0.02), (-0.22, 0.27, 0.34, -0.02), (-0.04, 0.33, 0.42, -0.03), (0.13, 0.27, 0.33, -0.02), (0.25, 0.15, 0.18, 0.02)], 74.0, -1.0, 0.010, white);
        for i in 0..5 { let z = -0.20 + 0.10 * i as f32; let w = [0.31f32, 0.345, 0.35, 0.33, 0.28][i]; k.both(|k| { k.lathe([w * 0.46, -0.075, z], [1.0, -0.5, 0.0], &[[0.009, -0.004], [0.010, 0.004], [0.004, 0.008]], 5, brass); }); }
        // a ruff where the neck comes out, of what is left of a set of dessert knives
        for i in 0..11 { let a = (i as f32 - 5.0) * 29.0; let q = Quat::from_rotation_x(-0.55) * Quat::from_rotation_z(a.to_radians()) * Quat::from_rotation_x(-2.45); k.within(Affine3A::from_rotation_translation(q, Vec3::new(0.0, 0.14, -0.255) + Quat::from_rotation_z(a.to_radians()) * Vec3::Y * 0.055), |k| feather(k, 0.150, 0.026, true, RAVEN, RAVEN)); }
        // the sockets of its wings, and of its legs
        k.both(|k| { k.tube([0.120, 0.095, -0.17], [0.185, 0.095, -0.17], 0.034, 8, brass); k.tube([HIP[0] / BIG - 0.02, HIP[1] / BIG + 0.06, HIP[2] / BIG], [HIP[0] / BIG + 0.01, HIP[1] / BIG - 0.01, HIP[2] / BIG], 0.030, 7, S::IRON); });
        // what it has instead of a heart: it does not remember whose they were
        k.lathe([0.0, -0.005, -0.055], [0.0, 0.0, -1.0], &[[0.052, -0.012], [0.058, 0.0], [0.058, 0.016], [0.050, 0.022]], 10, brass);
        k.lathe([0.0, -0.005, -0.078], [0.0, 0.0, -1.0], &[[0.049, 0.0], [0.048, 0.002]], 10, S::SHELL);
        k.lathe([0.050, 0.030, 0.020], [1.0, 0.2, 0.0], &[[0.032, 0.0], [0.036, 0.004], [0.034, 0.016]], 9, S::STEEL);
        k.lathe([-0.046, 0.022, 0.040], [-1.0, 0.1, 0.0], &[[0.034, 0.0], [0.038, 0.004], [0.036, 0.016]], 9, brass);
        k.tube([0.0, 0.10, -0.03], [0.0, 0.04, -0.045], 0.007, 5, S::STEEL);
        k.lamp([0.0, -0.02, 0.0], if black { [0.6, 0.8, 1.0] } else { [1.0, 0.66, 0.30] }, 1.0);
    }));
    k.on(b, |k| k.within(big, |k| { k.part("tick", [0.0, -0.005, -0.082], |k| { k.cube([0.0, 0.016, 0.0], [0.006, 0.036, 0.003], S::OIL); }); k.part("cog", [0.052, 0.028, 0.045], |k| k.gear([0.0; 3], [1.0, 0.2, 0.0], 0.036, 12, 0.007, 0.008, S::COPPER)); }));
    // ---- wings: two bones, and eight knives on the last of them
    for (name, x) in [("wing.r", 1.0f32), ("wing.l", -1.0)] {
        let w = k.on(b, |k| k.within(big, |k| k.part(name, [x * 0.180, 0.095, -0.170], |k| {
            k.gut(&[(Vec3::ZERO, 0.026), (Vec3::new(x * 0.022, -0.020, 0.09), 0.018), (Vec3::new(x * 0.020, -0.035, 0.185), 0.022)], 6, bone);
            k.gut(&[(Vec3::new(x * 0.030, -0.035, 0.185), 0.020), (Vec3::new(x * 0.040, -0.060, 0.06), 0.015), (Vec3::new(x * 0.032, -0.080, -0.055), 0.019)], 6, bone);
            k.gut(&[(Vec3::new(x * 0.012, 0.005, 0.02), 0.006), (Vec3::new(x * 0.046, -0.028, 0.05), 0.010), (Vec3::new(x * 0.040, -0.070, -0.035), 0.006)], 4, S::SINEW);
            k.lathe([x * 0.012, -0.080, -0.055], [x, 0.0, 0.0], &[[0.026, 0.0], [0.029, 0.006], [0.029, 0.034], [0.022, 0.042]], 8, brass);
        })));
        for i in 0..WING {
            k.on(w, |k| k.part(&format!("{name}{i}"), [x * (0.020 + 0.0052 * i as f32), -0.082, -0.055], |k| {
                let long = 0.50 + 0.050 * i as f32 - if i + 1 == WING { 0.05 } else { 0.0 };
                // (the inner ones are white: it is a magpie. The rest are blued; and here and there one that was not, for they are not all of one set)
                let m = if i < 3 { white } else if (i + v) % 3 == 0 { S::BLADE } else { RAVEN };
                feather(k, long, 0.062, false, m, if i % 2 == 0 { bone } else { S::HIDE.lit(0.6) });
            }));
        }
    }
    // ---- a tail as long as all the rest of it
    let t = k.on(b, |k| k.within(big, |k| k.part("tail", [0.0, 0.075, 0.355], |k| { k.lathe([0.0, 0.0, -0.030], [0.0, 0.0, 1.0], &[[0.040, 0.0], [0.050, 0.02], [0.040, 0.06]], 8, brass); })));
    for i in 0..TAIL {
        let o = i as f32 - (TAIL as f32 - 1.0) * 0.5;
        k.on(t, |k| k.part(&format!("tail{i}"), [o * 0.008, 0.012 - 0.0062 * o.abs(), 0.0], |k| feather(k, 1.06 - 0.120 * o.abs(), 0.060, true, if (i + v) % 4 == 1 { S::BLADE } else { RAVEN }, S::HIDE.lit(0.5))));
    }
    // ---- legs, that find their own way
    for (name, x) in [("leg.r", 1.0f32), ("leg.l", -1.0)] {
        let foot = k.on(b, |k| k.bone_r(&format!("{name}.foot"), [x * HIP[0], HIP[1], HIP[2]], [180.0, 0.0, 0.0]));
        let (l1, l2, lift) = (LEG[0], LEG[1], 0.02f32);
        let part = |k: &mut Bench, on: Id, what: &str, at: P3| k.on(on, |k| k.bone(&format!("{name}.{what}"), at));
        let upper = part(k, foot, "upper", [0.0, lift, 0.0]);
        let fore = part(k, upper, "fore", [0.0, l1, 0.0]);
        let wrist = part(k, fore, "wrist", [0.0, l2, 0.0]);
        let tool = part(k, wrist, "tool", [0.0; 3]);
        k.on(foot, |k| { k.lathe([0.0, -0.02, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.034, 0.02], [0.026, 0.04]], 7, S::IRON); });
        k.on(upper, |k| { k.gut(&[(Vec3::ZERO, 0.042), (Vec3::new(0.0, l1 * 0.40, 0.016), 0.056), (Vec3::new(0.0, l1 * 0.80, 0.0), 0.028), (Vec3::new(0.0, l1, 0.0), 0.028)], 6, RAVEN); k.tube([-0.034, l1, 0.0], [0.034, l1, 0.0], 0.019, 6, S::STEEL); });
        k.on(fore, |k| {
            k.gut(&[(Vec3::ZERO, 0.022), (Vec3::new(0.0, l2 * 0.30, 0.0), 0.0170), (Vec3::new(0.0, l2 * 0.75, 0.0), 0.0165), (Vec3::new(0.0, l2, 0.0), 0.022)], 6, S::IRON);
            // rings, as they put on birds; there are three, so it has been caught three times
            for i in 0..5 { let y = l2 * (0.22 + 0.13 * i as f32); k.lathe([0.0, y, 0.0], [0.0, 1.0, 0.0], &[[0.0185, 0.0], [0.0230, 0.005], [0.0185, 0.016]], 6, if i < 3 && x > 0.0 { brass } else { S::BLACK_IRON }); }
        });
        k.on(tool, |k| {
            k.lathe([0.0, 0.020, 0.0], [0.0, -1.0, 0.0], &[[0.019, 0.0], [0.030, 0.020], [0.024, 0.040]], 7, S::IRON);
            // three toes before and one behind, round the branch
            for (a, l) in [(-26.0f32, 0.100f32), (0.0, 0.118), (26.0, 0.100), (180.0, 0.086)] {
                k.turned([0.0; 3], [0.0, a, 0.0], |k| { k.gut(&[(Vec3::new(0.0, -0.016, -0.006), 0.015), (Vec3::new(0.0, -0.013, -l * 0.42), 0.0165), (Vec3::new(0.0, -0.050, -l * 0.76), 0.0135), (Vec3::new(0.0, -0.104, -l * 0.60), 0.0035)], 5, if black { S::STEEL } else { brass }); });
            }
        });
        k.arms.push(Arm { name: name.into(), foot, upper, fore, wrist, tool, lift, lead: 0.0, l1, l2, l3: 0.045, bend: 1.0, fingers: vec![], home: (Vec3::new(0.0, 0.68, 0.0), Vec3::new(0.0, 1.0, 0.0)), free: false });
        k.shortest.push(k.arms.len() - 1);
    }
    // ---- the head: it goes where it is told, and the neck has to follow
    let h = k.bone("head", HEAD);
    k.on(h, |k| k.within(big, |k| head(k, s, bone, brass)));
    k.on(b, |k| k.arm("neck", NAPE, [-14.0, 0.0, 0.0], Size { upper: 1.10, fore: 1.10, heft: 0.150 }, Look::Spine, Tool::Bare(0.01)));
    // (as it is made it goes to the head already; and it is a neck, whose joints do not turn about themselves)
    let n = k.arms.len() - 1;
    k.shortest.push(n);
    let f = k.rest_of(k.arms[n].foot).inverse();
    k.at_home(n, f.transform_point3(Vec3::from(HEAD) + Vec3::new(0.0, -0.016, 0.080)).into(), f.transform_vector3(Vec3::new(0.0, 0.60, -0.80)).into());
}
/// A skull, a beak of brass, and a glass.
fn head(k: &mut Bench, s: &Spec, bone: Stuff, brass: Stuff) {
    let black = s.house == 1;
    k.loft(&[([0.0, -0.005, 0.030], [0.085, 0.080], 2.2), ([0.0, 0.020, -0.020], [0.165, 0.160], 2.2), ([0.0, 0.034, -0.095], [0.190, 0.182], 2.3), ([0.0, 0.020, -0.165], [0.150, 0.140], 2.4), ([0.0, -0.008, -0.225], [0.092, 0.090], 2.6)], [0.0, 0.0, -1.0], 12, bone);
    // black over the crown of it, down to the eyes
    mantle(k, &[(0.034, 0.090, 0.090, 0.006), (-0.020, 0.176, 0.172, 0.022), (-0.095, 0.202, 0.196, 0.034), (-0.165, 0.160, 0.152, 0.022), (-0.222, 0.096, 0.094, -0.004)], 78.0, 1.0, 0.007, RAVEN);
    // the upper half of the beak
    k.loft(&[([0.0, -0.004, -0.205], [0.098, 0.074], 2.6), ([0.0, -0.006, -0.280], [0.068, 0.058], 2.6), ([0.0, -0.016, -0.370], [0.044, 0.040], 2.6), ([0.0, -0.040, -0.435], [0.022, 0.024], 2.4), ([0.0, -0.064, -0.462], [0.008, 0.012], 2.2)], [0.0, 0.0, -1.0], 9, brass);
    k.both(|k| { k.cube_r([0.028, 0.010, -0.262], [0.004, 0.010, 0.036], [0.0, 10.0, 0.0], S::OIL); });
    k.part("jaw", [0.0, -0.036, -0.110], |k| {
        k.both(|k| { k.tube([0.060, 0.0, 0.0], [0.086, 0.0, 0.0], 0.016, 6, S::STEEL); });
        k.loft(&[([0.0, -0.010, -0.020], [0.120, 0.034], 2.6), ([0.0, -0.018, -0.105], [0.080, 0.036], 2.6), ([0.0, -0.020, -0.200], [0.050, 0.028], 2.6), ([0.0, -0.022, -0.290], [0.026, 0.018], 2.4), ([0.0, -0.020, -0.335], [0.008, 0.008], 2.2)], [0.0, 0.0, -1.0], 8, brass);
        for x in [-0.030f32, 0.030] { k.gut(&[(Vec3::new(x * 1.6, 0.0, 0.030), 0.006), (Vec3::new(x * 1.8, -0.030, -0.030), 0.009), (Vec3::new(x, -0.034, -0.110), 0.005)], 4, S::SINEW); }
    });
    // ---- a small lamp behind its tongue. It burns when there is something in its beak: it likes to see what it has
    k.lathe([0.0, -0.030, -0.215], [0.0, 0.0, -1.0], &[[0.010, 0.0], [0.013, 0.010], [0.004, 0.022]], 6, if black { S::LAMP_COLD } else { S::LAMP_AMBER });
    k.lamp(THROAT, if black { [0.75, 0.90, 1.0] } else { [1.0, 0.86, 0.52] }, 1.5);
    // ---- its left eye, which is only a bead
    k.lathe([-0.080, 0.040, -0.140], [-1.0, 0.0, -0.10], &[[0.034, 0.0], [0.040, 0.008], [0.032, 0.018]], 9, brass);
    k.lathe([-0.092, 0.040, -0.141], [-1.0, 0.0, -0.10], &[[0.026, 0.0], [0.022, 0.012], [0.008, 0.018]], 8, S::OIL);
    // ---- and its right, which is not
    k.lathe([0.070, GLASS[1], GLASS[2]], [1.0, 0.0, 0.0], &[[0.050, 0.0], [0.056, 0.012], [0.046, 0.030], [0.046, 0.074], [0.056, 0.082], [0.056, 0.112], [0.050, 0.120]], 12, brass);
    for x in [0.108f32, 0.126] { k.lathe([x, GLASS[1], GLASS[2]], [1.0, 0.0, 0.0], &[[0.046, 0.0], [0.051, 0.003], [0.051, 0.009], [0.046, 0.012]], 12, S::STEEL); }
    k.lathe([0.183, GLASS[1], GLASS[2]], [1.0, 0.0, 0.0], &[[0.050, 0.0], [0.040, 0.012], [0.016, 0.019]], 12, if black { S::LAMP_COLD.lit(0.9) } else { S::LAMP_AMBER.lit(1.1) });
    k.lamp([GLASS[0] + 0.05, GLASS[1], GLASS[2]], if black { [0.70, 0.88, 1.0] } else { [1.0, 0.90, 0.66] }, 1.7);
    // glasses that it swings before it, each on a stalk of its own: weak, strong, and one with a crack in it
    for i in 0..3 {
        let a = [0.9f32, 2.2, 3.6][i];
        let (y, z) = (GLASS[1] + a.sin() * 0.066, GLASS[2] + a.cos() * 0.066);
        k.part(&format!("lens{i}"), [0.194 + 0.012 * i as f32, y, z], |k| {
            k.tube([-0.014, 0.0, 0.0], [0.008, 0.0, 0.0], 0.008, 6, S::STEEL);
            let ring: Vec<(Vec3, f32)> = (0..=9).map(|j| { let q = j as f32 / 9.0 * TAU; (Vec3::new(0.0, q.sin() * 0.040, 0.066 + q.cos() * 0.040), 0.0050) }).collect();
            k.beam([0.0, 0.0, 0.006], [0.0, 0.0, 0.026], 0.006, 0.008, brass);
            k.gut(&ring, 4, brass);
            k.lathe([-0.002, 0.0, 0.066], [1.0, 0.0, 0.0], &[[0.036, 0.0], [0.036, 0.004]], 9, [S::GLASS, S::GLASS.lit(1.4), S::LAMP_RED.lit(0.6)][i]);
        });
    }
    // ---- a crest that stands up when it has seen something
    for i in 0..5 { k.part(&format!("crest{i}"), [0.0, 0.112 - 0.012 * i as f32, -0.120 + 0.034 * i as f32], |k| feather(k, 0.165 - 0.012 * i as f32, 0.022, false, RAVEN, RAVEN)); }
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// What follows from what, whoever moves it: the neck goes from the bird to its head, and the claws hold the branch, unless they have been told otherwise.
pub fn follows(rig: &Rig, p: &mut Pose) {
    let (head, neck) = (rig.bone("head"), rig.arm("neck"));
    let (at, way) = (Spot::On(head, Vec3::new(0.0, -0.016, 0.080)), Way::With(head, Vec3::new(0.0, 0.60, -0.80)));
    p.reach[neck] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: 0.0, open: 0.0, shake: Vec3::ZERO });
}
/// How much of its neck is out when its head is so far from where the neck begins: it comes out of the bird a joint at a time, as a tape does out of its case.
pub fn neck(far: f32) -> f32 {
    (far * 1.12 + 0.26).clamp(0.70, 2.20)
}
/// How far off its head is when it only sits.
pub const RESTS: f32 = 0.95;
/// Which of its lamps is the one behind its tongue.
pub fn throat(rig: &Rig) -> usize {
    let h = rig.bone("head");
    rig.lamps.iter().position(|l| l.bone == h).expect("it has one in its beak")
}
/// How each of its claws has hold of the branch when the bird sits at that place on it, turned so far: a bird that turns its back does not cross its legs.
pub fn claw_at(x: f32, side: f32, round: f32) -> Spot {
    Spot::At(Vec3::new(x + side * if round.abs() > 90.0 { -0.150 } else { 0.150 }, PERCH[0] + 0.0285, PERCH[1]))
}

fn habit(rig: &Rig, s: &Spec, p: &mut Pose, n: &Now) {
    let seed = n.seed as u64;
    let c = n.clock;
    plate::habit(rig, p, n);
    idle::knows(rig, p, n, [[-1.05, 1.2, -1.95], [1.05, 2.4, -1.4]]);
    // ---- as full as it is
    let full = 0.30 + 0.70 * n.state.clamp(0.0, 1.0);
    p.grow[rig.bone("mound") as usize].y = 0.55 + 0.45 * full;
    for (i, b) in LAYERS.into_iter().enumerate() { p.grow[rig.bone(b) as usize] = Vec3::splat((full * 4.0 - i as f32).clamp(0.0, 1.0).max(GONE)); }
    for (i, b) in BAUBLE.into_iter().enumerate() { let b = rig.bone(b); let w = seed ^ (i as u64 * 77 + 5); p.turn(b, Vec3::X, 4.0 * stir(c * 0.5, w)); p.turn(b, Vec3::Z, 4.0 * stir(c * 0.43, w ^ 3)); p.turn(b, Vec3::Y, 40.0 * stir(c * 0.21, w ^ 9)); }
    p.turn(rig.bone("limb"), Vec3::Y, LEFT + 1.5 * stir(c * 0.13, seed ^ 30));
    p.turn(rig.bone("crown"), Vec3::X, 1.6 * stir(c * 0.4, seed ^ 31));
    p.turn(rig.bone("crown"), Vec3::Z, 1.6 * stir(c * 0.36, seed ^ 32));
    // (the lamp in the crown is off until the current is on)
    for (i, l) in rig.lamps.iter().enumerate() { if l.bone == rig.bone("crown") { p.lamp[i] = 0.04; } }
    p.lamp[throat(rig)] = 0.0;
    p.cords[rig.cord("cable")].long = Some(0.0);
    p.cords[rig.cord("current")].long = Some(0.0);
    p.cords[rig.cord("neck")].long = Some(neck(RESTS));
    // ---- it sits
    p.turn(rig.bone("tick"), Vec3::Z, -(c * 6.0).floor() * 6.0);
    p.turn(rig.bone("cog"), Vec3::new(1.0, 0.2, 0.0), (c * 2.5).floor() * 30.0);
    rests(rig, p);
    p.turn(rig.bone("bird"), Vec3::Y, SITS);
    for (leg, x) in [("leg.r", 1.0f32), ("leg.l", -1.0)] { let at = claw_at(BIRD[0], x, 0.0); p.reach[rig.arm(leg)] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (Way::DOWN, Way::DOWN, 1.0), roll: 180.0, open: 0.0, shake: Vec3::ZERO }); }
    let q = Quat::IDENTITY;
    p.rides.push((rig.bone("head"), Rests { from: (Spot::at(HEAD), q), to: (Spot::at(HEAD), q), mix: 1.0, arc: Vec3::ZERO, grow: 1.0 }));
    // ---- what it is about when nobody asks anything of it; and when somebody has come
    super::porter_idle::plays(rig, s, p, n, "magpie", super::magpie_score::ACT, &|q, i| super::magpie_score::act(q, rig, i), &|q| super::magpie_score::notice(q, rig));
    follows(rig, p);
}
/// How its feathers lie when it is about nothing: the wings shut, the tail nearly.
pub fn rests(rig: &Rig, p: &mut Pose) {
    for (name, x) in [("wing.r", 1.0f32), ("wing.l", -1.0)] {
        p.turn(rig.bone(name), Vec3::Z, x * 6.0);
        for i in 0..WING { p.turn(rig.bone(&format!("{name}{i}")), Vec3::X, SHUT[0] + SHUT[1] * i as f32); }
    }
    for i in 0..TAIL { let o = i as f32 - (TAIL as f32 - 1.0) * 0.5; p.turn(rig.bone(&format!("tail{i}")), Vec3::Y, o * 1.6); }
    p.turn(rig.bone("tail"), Vec3::X, 22.0);
    for i in 0..5 { p.turn(rig.bone(&format!("crest{i}")), Vec3::X, 24.0 + 3.0 * i as f32); }
    for i in 0..3 { p.turn(rig.bone(&format!("lens{i}")), Vec3::X, AWAY[i]); }
    p.turn(rig.bone("jaw"), Vec3::X, 1.0);
}
/// The first feather of a shut wing hangs so many degrees down, and each after it so many more.
pub const SHUT: [f32; 2] = [10.0, 1.5];
/// How far each glass is turned away from the eye when it is not wanted.
pub const AWAY: [f32; 3] = [40.0, -10.0, 25.0];
