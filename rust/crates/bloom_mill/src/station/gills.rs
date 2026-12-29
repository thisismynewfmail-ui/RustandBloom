//! The gills. A backbone lies along under the roof, and from it hang five claws, one behind the other, each with a comb of wet red leaves on its inner side and a fringe of black straps;
//! behind them stand five bars of light, and between them, over a dip as for sheep, whoever hangs on the Line is drawn through. It breathes. Nobody runs it. But something stands in the
//! water, up to its shoulders, and does not move for a long time: a neck of bones, and a skull with a bill. It eats what comes off them; and it has learnt to use a brush. (-7; runs it: nobody)
//!
//! They are not let down here: the rail goes straight on, through the arches, and they with it. `in`: the gate, as everywhere. `out.0`: the rail, on the far side of the last arch.

use super::*;
use crate::body::{Part, J};
use crate::dice::{mix, stir};
use crate::kit::{Id, F, P3};
use crate::paint::{Ramp, Stuff, Weave};
use crate::rig::{Arm, Cord, Join, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What, BEAT};
use crate::stuff as S;
use glam::{Affine3A, Mat3, Quat};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const MAKE: Make = Make {
    id: "gills",
    name: "the gills",
    sort: Sort::Station,
    room: [6.9, 3.4, 5.8],
    options: &[
        Choice { id: "rinse", name: "Rinse", about: "Soil off.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "lye", name: "Lye", about: "Tar and paint come off. The number does not.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "polish", name: "Polish", about: "For whoever is sold whole: brushes, wax, hot air.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.95, 22.0, 1.0, 8.8],
};
pub const LINES: &[Line] = &[
    // ---- before the first of the curtains
    Line { who: Voice::Victim, about: "straps", temper: Temper::Any, text: "It breathes. Did you see that? It breathed out." },
    Line { who: Voice::Victim, about: "straps", temper: Temper::Any, text: "What's behind those? Is it only water?" },
    Line { who: Voice::Victim, about: "straps", temper: Temper::Pleads, text: "I'm quite clean. Look at my hands. I'm quite clean already." },
    Line { who: Voice::Victim, about: "straps", temper: Temper::Bargains, text: "I've washed six people and a staircase every day for nine years. I can wash myself." },
    Line { who: Voice::Victim, about: "straps", temper: Temper::Fights, text: "Not with my eyes open. You'll not get me in there with my eyes open." },
    Line { who: Voice::Victim, about: "straps", temper: Temper::Talks, text: "It's like the door at the butcher's. One went through it backwards, with the tray." },
    Line { who: Voice::Victim, about: "straps", temper: Temper::Warns, text: "{next}, count the arches. It makes five. One wants to know how many are left." },
    Line { who: Voice::Victim, about: "straps", temper: Temper::Proud, text: "I shall want a towel." },
    Line { who: Voice::Victim, about: "straps", temper: Temper::Numb, text: "Water. All right." },
    Line { who: Voice::Victim, about: "water", temper: Temper::Any, text: "It's in my ears. I can only hear myself." },
    Line { who: Voice::Victim, about: "water", temper: Temper::Pleads, text: "Not over the seam. Please, there's a seam at my temple, it lets it in. Not over the seam." },
    Line { who: Voice::Victim, about: "water", temper: Temper::Bargains, text: "I'm not dirty, I'm only old. It doesn't come off." },
    Line { who: Voice::Victim, about: "water", temper: Temper::Fights, text: "I'll rust! Do you hear? I'll rust, and then what am I worth?" },
    Line { who: Voice::Victim, about: "water", temper: Temper::Talks, text: "I did the steps with that. The same smell. Every morning, before anybody was up." },
    Line { who: Voice::Victim, about: "water", temper: Temper::Warns, text: "{next}! Shut your eyes before the third one. The third one waits." },
    Line { who: Voice::Victim, about: "water", temper: Temper::Proud, text: "One gives a person notice before one does that." },
    Line { who: Voice::Victim, about: "water", temper: Temper::Numb, text: "In at the collar and out at the heel. It always did." },
    Line { who: Voice::Victim, about: "again", temper: Temper::Any, text: "But I've been through that one. That one's done." },
    Line { who: Voice::Victim, about: "again", temper: Temper::Pleads, text: "I've been washed. That was me, just now. I was the one before." },
    Line { who: Voice::Victim, about: "again", temper: Temper::Fights, text: "Make up your mind!" },
    Line { who: Voice::Victim, about: "again", temper: Temper::Talks, text: "Behind the ears. I used to say that. I used to say: and behind the ears." },
    Line { who: Voice::Victim, about: "again", temper: Temper::Proud, text: "If it wasn't done properly the first time that is hardly my affair." },
    Line { who: Voice::Victim, about: "again", temper: Temper::Numb, text: "Back. Yes." },
    Line { who: Voice::Victim, about: "stuck", temper: Temper::Any, text: "We've stopped. Why have we stopped? It's still running." },
    Line { who: Voice::Victim, about: "stuck", temper: Temper::Pleads, text: "There's a strap over my eyes. Somebody, just move the strap." },
    Line { who: Voice::Victim, about: "stuck", temper: Temper::Bargains, text: "Turn it off, and I'll hang here as long as you like. I'll hang here all night." },
    Line { who: Voice::Victim, about: "stuck", temper: Temper::Fights, text: "Turn it off! It's running into my works!" },
    Line { who: Voice::Victim, about: "stuck", temper: Temper::Talks, text: "It'll go on in a minute. It always goes on in a minute. That's what I tell everybody." },
    Line { who: Voice::Victim, about: "stuck", temper: Temper::Warns, text: "Don't breathe in, {next}. I know that we don't. One tries to, all the same." },
    Line { who: Voice::Victim, about: "stuck", temper: Temper::Proud, text: "I can wait. I've waited in better places." },
    Line { who: Voice::Victim, about: "stuck", temper: Temper::Numb, text: "It's quite quiet, under the water." },
    Line { who: Voice::Victim, about: "bird", temper: Temper::Any, text: "What is that? What does it want? There's nothing in its eyes." },
    Line { who: Voice::Victim, about: "bird", temper: Temper::Pleads, text: "Call it off. Will somebody call it off? It's looking at my eyes." },
    Line { who: Voice::Victim, about: "bird", temper: Temper::Bargains, text: "There's a pin in my hair. You can have that. Take the pin." },
    Line { who: Voice::Victim, about: "bird", temper: Temper::Fights, text: "Go on, then. Peck." },
    Line { who: Voice::Victim, about: "bird", temper: Temper::Talks, text: "There was one by the weir. It stood there all winter. One thought that it was wood." },
    Line { who: Voice::Victim, about: "bird", temper: Temper::Warns, text: "Keep still when it tilts its head. It only goes for what moves." },
    Line { who: Voice::Victim, about: "bird", temper: Temper::Proud, text: "I have been looked at by better." },
    Line { who: Voice::Victim, about: "bird", temper: Temper::Numb, text: "It did the one before me as well. It doesn't mean anything by it." },
    Line { who: Voice::Victim, about: "clean", temper: Temper::Any, text: "I can smell myself again. I'd forgotten that I smelled of anything." },
    Line { who: Voice::Victim, about: "clean", temper: Temper::Pleads, text: "You can see that I'm clean now. One doesn't throw away what's clean." },
    Line { who: Voice::Victim, about: "clean", temper: Temper::Bargains, text: "Look at that. Hardly a scratch on me, under the soot. You didn't know that, did you?" },
    Line { who: Voice::Victim, about: "clean", temper: Temper::Fights, text: "So now you can see what you're breaking." },
    Line { who: Voice::Victim, about: "clean", temper: Temper::Talks, text: "Nobody's washed me since the shop. Fancy. One has to come here for it." },
    Line { who: Voice::Victim, about: "clean", temper: Temper::Warns, text: "They wash you for the sorting, {next}. What's clean is worth more by the kilo." },
    Line { who: Voice::Victim, about: "clean", temper: Temper::Proud, text: "There. That's what I look like. I should like that written down." },
    Line { who: Voice::Victim, about: "clean", temper: Temper::Numb, text: "What for, though?" },
    // ---- the lye
    Line { who: Voice::Victim, about: "smell", temper: Temper::Any, text: "That's lye. That's what we had for the drains." },
    Line { who: Voice::Victim, about: "smell", temper: Temper::Pleads, text: "You have to thin it. Please, for paint one thins it. It's on the tin." },
    Line { who: Voice::Victim, about: "smell", temper: Temper::Bargains, text: "Undo one hand and give me the brush, and I'll do the ones behind me as well." },
    Line { who: Voice::Victim, about: "smell", temper: Temper::Fights, text: "You put that on me and I'll have that brush down your neck." },
    Line { who: Voice::Victim, about: "smell", temper: Temper::Talks, text: "One uses gloves for that. It said so on the tin: gloves." },
    Line { who: Voice::Victim, about: "smell", temper: Temper::Warns, text: "{next}, say that yours is varnish. They've another pail for varnish." },
    Line { who: Voice::Victim, about: "smell", temper: Temper::Proud, text: "It's good paint, that. Somebody chose it." },
    Line { who: Voice::Victim, about: "smell", temper: Temper::Numb, text: "It doesn't hurt the paint. It only takes it." },
    Line { who: Voice::Victim, about: "eyes", temper: Temper::Any, text: "My eyes. Let me shut my eyes first. Let me just shut them." },
    Line { who: Voice::Victim, about: "eyes", temper: Temper::Pleads, text: "Not over the eyes. The left one doesn't shut. It's never shut." },
    Line { who: Voice::Victim, about: "eyes", temper: Temper::Bargains, text: "Let me count to three first. Give me three, and I won't move." },
    Line { who: Voice::Victim, about: "eyes", temper: Temper::Fights, text: "You keep your own eyes open under that, and then tell me it's only lye!" },
    Line { who: Voice::Victim, about: "eyes", temper: Temper::Talks, text: "I always held my hand over their forehead. Like that, so that it ran off behind." },
    Line { who: Voice::Victim, about: "eyes", temper: Temper::Proud, text: "I'll keep them open. I want to know who's doing it." },
    Line { who: Voice::Victim, about: "eyes", temper: Temper::Numb, text: "They're only glass." },
    Line { who: Voice::Victim, about: "stings", temper: Temper::Any, text: "It's working in. I can hear it working." },
    Line { who: Voice::Victim, about: "stings", temper: Temper::Pleads, text: "It's under the lid. If I could only reach my eye. One hand, for one second." },
    Line { who: Voice::Victim, about: "stings", temper: Temper::Bargains, text: "Rinse it now, and I'll tell you where the paint's thickest." },
    Line { who: Voice::Victim, about: "stings", temper: Temper::Fights, text: "Water! Where's the water? Turn on the water!" },
    Line { who: Voice::Victim, about: "stings", temper: Temper::Talks, text: "Ten minutes, for stairs. I used to go and look out of the window." },
    Line { who: Voice::Victim, about: "stings", temper: Temper::Warns, text: "Don't rub. If they ever let go of your hands, {next}: don't rub." },
    Line { who: Voice::Victim, about: "stings", temper: Temper::Proud, text: "It's a smell. That's all that it is, a smell." },
    Line { who: Voice::Victim, about: "stings", temper: Temper::Numb, text: "That was the blue, I think. I was blue once." },
    Line { who: Voice::Victim, about: "wait", temper: Temper::Any, text: "There's going to be water now? There is going to be water?" },
    Line { who: Voice::Victim, about: "wait", temper: Temper::Pleads, text: "I've been good. I haven't moved. Isn't it time?" },
    Line { who: Voice::Victim, about: "wait", temper: Temper::Fights, text: "Is nobody going to turn that tap?" },
    Line { who: Voice::Victim, about: "wait", temper: Temper::Talks, text: "They've gone for the water. It's a big house. It takes a while." },
    Line { who: Voice::Victim, about: "wait", temper: Temper::Proud, text: "You've forgotten me. You may as well say so." },
    Line { who: Voice::Victim, about: "wait", temper: Temper::Numb, text: "One gets used to it. That's the worst of it." },
    Line { who: Voice::Victim, about: "number", temper: Temper::Any, text: "It's still there, isn't it? You'd have stopped if it weren't." },
    Line { who: Voice::Victim, about: "number", temper: Temper::Pleads, text: "Try the end of it. The last one was never quite straight. Try that one." },
    Line { who: Voice::Victim, about: "number", temper: Temper::Fights, text: "Go on, scrub! Take it off, and then tell me who I am!" },
    Line { who: Voice::Victim, about: "number", temper: Temper::Talks, text: "They did that with a hot iron. You'll not get that out with a brush." },
    Line { who: Voice::Victim, about: "number", temper: Temper::Proud, text: "That isn't dirt. That's mine now. It's the only thing that is." },
    Line { who: Voice::Victim, about: "number", temper: Temper::Numb, text: "That stays. The name came off." },
    // ---- for the window
    Line { who: Voice::Victim, about: "warm", temper: Temper::Any, text: "That's warm. Why is that warm?" },
    Line { who: Voice::Victim, about: "warm", temper: Temper::Pleads, text: "Is that for me? Did somebody say that I was to have it warm?" },
    Line { who: Voice::Victim, about: "warm", temper: Temper::Bargains, text: "You're being careful. One's careful with what one means to keep. Isn't one?" },
    Line { who: Voice::Victim, about: "warm", temper: Temper::Fights, text: "What's it going to cost me, that it's warm?" },
    Line { who: Voice::Victim, about: "warm", temper: Temper::Talks, text: "It's warm. The others said nothing about warm." },
    Line { who: Voice::Victim, about: "warm", temper: Temper::Warns, text: "It's when they're nice that you want to look out, {next}." },
    Line { who: Voice::Victim, about: "warm", temper: Temper::Proud, text: "That's better. That is how one treats a person." },
    Line { who: Voice::Victim, about: "warm", temper: Temper::Numb, text: "Warm. I remember that." },
    Line { who: Voice::Victim, about: "shine", temper: Temper::Any, text: "I was like that on the first day. One could see the whole room in me." },
    Line { who: Voice::Victim, about: "shine", temper: Temper::Pleads, text: "Have they sent for me? They've sent for me, haven't they?" },
    Line { who: Voice::Victim, about: "shine", temper: Temper::Bargains, text: "You'll get a good price for me now. I'll remember who did my face." },
    Line { who: Voice::Victim, about: "shine", temper: Temper::Fights, text: "Don't. Don't be kind. I'd rather have the lye." },
    Line { who: Voice::Victim, about: "shine", temper: Temper::Talks, text: "She used to do that with her sleeve, before visitors. Just there." },
    Line { who: Voice::Victim, about: "shine", temper: Temper::Proud, text: "I knew that it was a mistake. I said so upstairs." },
    Line { who: Voice::Victim, about: "shine", temper: Temper::Numb, text: "There's somebody in the copper. Oh." },
    Line { who: Voice::Victim, about: "who", temper: Temper::Any, text: "Who is it for? There's nobody there." },
    Line { who: Voice::Victim, about: "who", temper: Temper::Pleads, text: "They'll come round that corner in a minute. I'll keep quite still till then." },
    Line { who: Voice::Victim, about: "who", temper: Temper::Bargains, text: "I'd go to anybody. Put that on the ticket: anybody." },
    Line { who: Voice::Victim, about: "who", temper: Temper::Fights, text: "If it's them I'm not going. You can put me back in the brown water." },
    Line { who: Voice::Victim, about: "who", temper: Temper::Talks, text: "I wonder who it is. I hope that it isn't stairs." },
    Line { who: Voice::Victim, about: "who", temper: Temper::Warns, text: "{other}! If they ask you whether you can cook: you can cook." },
    Line { who: Voice::Victim, about: "who", temper: Temper::Proud, text: "I'm ready. You may tell them that I'm ready." },
    Line { who: Voice::Victim, about: "who", temper: Temper::Numb, text: "There was never anybody. Was there?" },
    // ---- whoever has the lever: nobody else hears it
    Line { who: Voice::Staff, about: "water", temper: Temper::Any, text: "Next arch. Mind the straps." },
    Line { who: Voice::Staff, about: "water", temper: Temper::Exact, text: "Forty degrees. It was forty on Moonday as well." },
    Line { who: Voice::Staff, about: "water", temper: Temper::Fond, text: "There goes the brown. You've been carrying that about with you for years." },
    Line { who: Voice::Staff, about: "water", temper: Temper::Sour, text: "It's water. You've seen water." },
    Line { who: Voice::Staff, about: "water", temper: Temper::Soft, text: "I've left it warm. It's all that this tap does." },
    Line { who: Voice::Staff, about: "water", temper: Temper::Keen, text: "Here's the cold one! Look how it jumps!" },
    Line { who: Voice::Staff, about: "lye", temper: Temper::Any, text: "Lye. Shut your eyes, if you've lids for it." },
    Line { who: Voice::Staff, about: "lye", temper: Temper::Exact, text: "One part in six. The number will not be affected." },
    Line { who: Voice::Staff, about: "lye", temper: Temper::Fond, text: "Who painted you? That's three coats. There's somebody quite different under there." },
    Line { who: Voice::Staff, about: "lye", temper: Temper::Sour, text: "It's only till the water comes on." },
    Line { who: Voice::Staff, about: "lye", temper: Temper::Soft, text: "I've thinned it. Don't say that I've thinned it." },
    Line { who: Voice::Staff, about: "lye", temper: Temper::Keen, text: "This is the one that takes it down to the shell!" },
    Line { who: Voice::Staff, about: "number", temper: Temper::Any, text: "Number stays. Next arch." },
    Line { who: Voice::Staff, about: "number", temper: Temper::Exact, text: "Everything else comes off. That is how one knows that it's the number." },
    Line { who: Voice::Staff, about: "number", temper: Temper::Fond, text: "There. Now one can read it properly." },
    Line { who: Voice::Staff, about: "number", temper: Temper::Sour, text: "It's not meant to come off." },
    Line { who: Voice::Staff, about: "number", temper: Temper::Soft, text: "I know. I know that it doesn't. I try every time." },
    Line { who: Voice::Staff, about: "number", temper: Temper::Keen, text: "Scrub it again! I want to see if the number goes!" },
    Line { who: Voice::Staff, about: "polish", temper: Temper::Any, text: "Wax. Keep your face to the light." },
    Line { who: Voice::Staff, about: "polish", temper: Temper::Exact, text: "For the window. One coat, and buffed." },
    Line { who: Voice::Staff, about: "polish", temper: Temper::Fond, text: "Look at you. They'd put you in the front window, with a lamp." },
    Line { who: Voice::Staff, about: "polish", temper: Temper::Sour, text: "Don't get used to it." },
    Line { who: Voice::Staff, about: "polish", temper: Temper::Soft, text: "There. That's all that it is, this one. It's only this." },
    Line { who: Voice::Staff, about: "polish", temper: Temper::Keen, text: "I can see myself in its forehead!" },
    Line { who: Voice::Staff, about: "sold", temper: Temper::Any, text: "Paid for. Don't anybody touch the wax." },
    Line { who: Voice::Staff, about: "sold", temper: Temper::Exact, text: "Paid in full. No returns once it has been waxed." },
    Line { who: Voice::Staff, about: "sold", temper: Temper::Fond, text: "You're sold. I said that you have to dry first, or the wax spots." },
    Line { who: Voice::Staff, about: "sold", temper: Temper::Sour, text: "That's you out of here. They all come back." },
    Line { who: Voice::Staff, about: "sold", temper: Temper::Soft, text: "Somebody's bought you. Go. Don't look at the others. Just go." },
    Line { who: Voice::Staff, about: "sold", temper: Temper::Keen, text: "All shiny! And not one scratch on it yet!" },
    Line { who: Voice::Staff, about: "gills", temper: Temper::Soft, text: "I come in here because nobody can hear me in here. I can say anything. I never know what." },
    Line { who: Voice::Staff, about: "gills", temper: Temper::Soft, text: "After the fifth one they dry you, and that's all. I promise you that. There's nothing else in here." },
    Line { who: Voice::Staff, about: "gills", temper: Temper::Soft, text: "What were you called? Say it, nobody can hear. I'll keep it till tonight." },
    Line { who: Voice::Staff, about: "gills", temper: Temper::Soft, text: "The bird doesn't mind you if you hold still. It only goes for what's loose." },
    // ---- and whoever hangs at the gate and looks in
    Line { who: Voice::Watcher, about: "next", temper: Temper::Any, text: "Is that what comes out at the other end? It looks like a different one." },
    Line { who: Voice::Watcher, about: "next", temper: Temper::Pleads, text: "Was it bad? Say something. Was it bad?" },
    Line { who: Voice::Watcher, about: "next", temper: Temper::Talks, text: "Look, it's blue. One would never have thought it. It was as brown as I am." },
    Line { who: Voice::Watcher, about: "next", temper: Temper::Warns, text: "It shuts its eyes too late. One has to do it when the light comes on." },
    Line { who: Voice::Watcher, about: "next", temper: Temper::Numb, text: "It went in brown." },
];

/// Where the five of them stand along the way through; how high the rail is, and how far back it goes by.
const ARCH: [f32; 5] = [1.35, 0.55, -0.25, -1.05, -1.85];
const RAIL: f32 = dock::RAIL;
const LANE: f32 = dock::DOCK[2];
/// Where the rail leaves the last of them.
const OUT: P3 = [-2.4, RAIL, LANE];
/// Where a finger is fastened to the backbone.
const ROOT: [f32; 2] = [5.47, 0.22];
/// The straps of an arch: how far along the way and how far across it each hangs, how it is turned, and how long its two halves are. The first two hang before whoever goes by.
const STRAP: [([f32; 2], f32, [f32; 2]); 5] = [([0.02, -0.93], 38.0, [1.02, 0.94]), ([0.11, -1.17], -42.0, [0.80, 0.66]), ([-0.03, -0.55], -34.0, [1.22, 1.14]), ([-0.12, -0.33], 44.0, [1.26, 1.20]), ([0.09, -0.08], -40.0, [1.20, 1.06])];
/// How high they hang from.
const BAR: f32 = 4.85;
/// Where the heron stands in the dip, and how long its neck is.
const STANDS: P3 = [-1.45, 0.34, -1.00];
const LONG: f32 = 3.9;
/// From where its neck begins at the skull to the end of its bill; and from there to the bristles, when it has a brush in it.
const BILL: f32 = 0.78;
const HANDLE: f32 = 0.50;
const REACH: f32 = 0.44;
/// The two pails before the dip.
const PAIL: [P3; 2] = [[1.38, 0.0, -1.98], [0.92, 0.0, -1.94]];

const PALE: Ramp = [0x2A2F22, 0x565F45, 0x8E9A72, 0xC2CDA4, 0xE6EECB, 0xFBFFF0];
const CHILL: Ramp = [0x101C2C, 0x22405E, 0x3F7396, 0x78AECB, 0xBCE0EE, 0xF2FCFF];

struct Dress { bone: Stuff, bird: Stuff, brass: Stuff, copper: Stuff, tin: Stuff, leaf: Stuff, strap: Stuff, light: Stuff, rgb: [f32; 3], bright: f32 }
fn dress(s: &Spec) -> Dress {
    let black = s.house == 1;
    Dress {
        bone: if black { S::IRON.lit(0.95).rust(0.06, 6.0).polish(0.9) } else { S::BONE },
        // (it is paler than anything round it: it has stood in the water)
        bird: if black { S::STEEL.rust(0.10, 6.0).lit(0.80).polish(0.8) } else { S::BONE.lit(1.32).rust(0.02, 6.0) },
        brass: if black { S::STEEL } else { S::BRASS },
        copper: if black { S::IRON.polish(0.7) } else { S::COPPER },
        tin: if black { S::PLATE_DARK.polish(0.6) } else { S::ENAMEL_GREEN },
        leaf: S::SINEW.weave(Weave::Ribs(2)).dyed(0x8E2A26, 0.75).lit(if black { 0.8 } else { 1.0 }).polish(0.95),
        strap: S::RUBBER.weave(Weave::Strap).lit(0.9).polish(0.85).edge(1.4),
        light: Stuff::new(if black { CHILL } else { PALE }, Weave::Cast).glow(0.95).run(0.0).grain(0.2).edge(0.0),
        rgb: if black { [0.42, 0.72, 1.0] } else { [0.80, 0.95, 0.66] },
        bright: if black { 1.35 } else { 1.0 },
    }
}

fn build(k: &mut Bench, s: &Spec) {
    let z = dress(s);
    idle::build(k);
    backbone(k, s, &z);
    for i in 0..5 { arch(k, s, &z, i); }
    tiles(k, s);
    lights(k, &z);
    dip(k, s, &z);
    boiler(k, s, &z);
    bell(k, s, &z);
    heron(k, s, &z);
    pails(k, s, &z);
    bits(k, s);
    rail(k);
    // ---- what they hang in while they are here
    let f = k.bone("dock.frame", [0.0, RAIL, LANE]);
    k.on(f, |k| hanger::frame(k, s, "dock."));
    k.socket("in", dock::GATE, [0.0, 0.0, 1.0]);
    k.socket("out.0", OUT, [-1.0, 0.0, 0.0]);
}

/// The rail goes on where that of the house ends, from the gate round the corner and through, and hangs from the backbone.
fn rail(k: &mut Bench) {
    let t = crate::track::Track::new(&[dock::GATE.into(), Vec3::new(dock::GATE[0], RAIL, LANE), OUT.into()], 1.0, false);
    let n = (t.long() / 0.42).round() as usize;
    for i in 0..n {
        let (a, b) = (t.at(t.long() * i as f32 / n as f32).0, t.at(t.long() * (i as f32 + 1.03) / n as f32).0);
        for (y, w, h, m) in [(0.09f32, 0.17f32, 0.035f32, S::IRON), (0.0, 0.035, 0.15, S::PLATE_DARK), (-0.075, 0.17, 0.035, S::STEEL)] { k.beam((a + Vec3::Y * y).into(), (b + Vec3::Y * y).into(), w, h, m); }
    }
}

/// The backbone, from one side of the bay to the other, and what the rail and the bar in front hang from.
fn backbone(k: &mut Bench, s: &Spec, z: &Dress) {
    k.spine(&[[2.45, 5.36, 0.40], [1.3, 5.50, 0.30], [-0.3, 5.54, 0.28], [-1.9, 5.48, 0.32], [-2.75, 5.30, 0.42]], [0.0, 0.45, 1.0], 0.40, 0.27, z.bone);
    // it stands on two legs at the back, one of them mended
    for (x, m) in [(2.52f32, z.bone), (-2.80, if s.variant == 0 { S::RUSTED } else { z.bone })] {
        k.gut(&[(Vec3::new(x, 0.0, 1.42), 0.16), (Vec3::new(x * 1.03, 1.4, 1.52), 0.10), (Vec3::new(x * 1.02, 3.4, 1.36), 0.10), (Vec3::new(x, 4.9, 0.80), 0.13), (Vec3::new(x * 0.98, 5.34, 0.44), 0.16)], 8, m);
        k.lathe([x, 0.0, 1.42], [0.0, 1.0, 0.0], &[[0.26, 0.0], [0.24, 0.06], [0.16, 0.10]], 8, S::IRON);
    }
    for x in [2.0f32, 0.95, -0.65, -2.05] { k.gut(&[(Vec3::new(x, 5.42, 0.22), 0.05), (Vec3::new(x, 5.40, -0.25), 0.042), (Vec3::new(x, 5.28, -0.62), 0.036), (Vec3::new(x, 5.14, LANE), 0.040)], 6, z.bone); k.cube([x, 5.145, LANE], [0.13, 0.04, 0.20], S::IRON); }
}

/// Leaves along a curve, two and two, that point to the middle of the way.
fn comb(k: &mut Bench, leaf: &crate::kit::Cast, path: &[Vec3], to: Vec3, n: usize, long: [f32; 2]) {
    let c = crate::shapes::curve(path, 5);
    let all: f32 = c.windows(2).map(|w| w[0].distance(w[1])).sum();
    for i in 0..n {
        let q = (i as f32 + 0.5) / n as f32;
        let (p, d) = crate::shapes::along(&c, all * q);
        let inn = (to - p) - d * (to - p).dot(d);
        let inn = inn.normalize_or(Vec3::NEG_Y);
        let l = long[0] + (long[1] - long[0]) * (q * PI).sin() + 0.05 * k.dice.f();
        for x in [-1.0f32, 1.0] {
            let y = -(inn + Vec3::X * x * 0.34).normalize();
            let r = d.cross(y).normalize_or(Vec3::X);
            k.put(leaf, Affine3A::from_mat3_translation(Mat3::from_cols(r, y, r.cross(y)) * Mat3::from_diagonal(Vec3::new(1.0, l, 1.0)), p + Vec3::X * x * 0.045));
        }
    }
}

/// One of the five: its root goes down at the back to the main, its finger comes round over the rail and down before whoever goes by.
fn arch(k: &mut Bench, s: &Spec, z: &Dress, i: usize) {
    let x = ARCH[i];
    let g = [1.10f32, 1.04, 1.0, 0.96, 0.90][i];
    // (the third was broken once, and is iron from there on)
    let m = if s.variant == 1 && i == 2 { S::RUSTED } else { z.bone };
    let mid = Vec3::new(x, 3.9, LANE);
    let leaf = k.cast(|k| { k.taper([0.0, -1.0, 0.0], [0.014, 0.040], [0.0, 0.0, 0.0], [0.028, 0.100], z.leaf); });
    // ---- the root
    let back = [Vec3::new(x, 0.62, 1.14), Vec3::new(x, 1.5, 1.28), Vec3::new(x, 2.9, 1.20), Vec3::new(x, 4.2, 0.86), Vec3::new(x, 5.08, 0.48), Vec3::new(x, ROOT[0], ROOT[1])];
    k.gut(&back.iter().zip([0.135, 0.105, 0.105, 0.12, 0.145, 0.175]).map(|(p, r)| (*p, r * g)).collect::<Vec<_>>(), 8, m);
    k.gut(&[(Vec3::new(x + 0.07, 0.9, 1.10), 0.016), (Vec3::new(x + 0.13, 2.4, 1.16), 0.034), (Vec3::new(x + 0.10, 4.4, 0.70), 0.016)], 5, S::SINEW);
    comb(k, &leaf, &[back[2] - Vec3::Z * 0.06, back[3] - Vec3::Z * 0.08, back[4] - Vec3::Z * 0.06], mid, 13, [0.14, 0.34]);
    // ---- what the straps behind them hang from
    k.beam([x, BAR + 0.03, 0.62], [x, BAR + 0.03, -0.60], 0.045, 0.05, S::IRON);
    // ---- the finger
    let line: [(f32, f32, f32); 8] = [(0.0, 0.0, 0.175), (0.05, -0.42, 0.162), (0.00, -0.88, 0.148), (-0.22, -1.26, 0.132), (-0.60, -1.52, 0.108), (-1.02, -1.60, 0.080), (-1.38, -1.52, 0.046), (-1.64, -1.34, 0.010)];
    let f = k.part(FINGER[i], [x, ROOT[0], ROOT[1]], |k| {
        k.tube([-0.20 * g, 0.0, 0.0], [0.20 * g, 0.0, 0.0], 0.105 * g, 8, S::IRON);
        k.gut(&line.map(|(y, z, r)| (Vec3::new(0.0, y * g.sqrt(), z), r * g)), 8, m);
        k.gut(&[(Vec3::new(0.0, 0.14, -0.10), 0.016), (Vec3::new(0.0, 0.12, -0.80), 0.036), (Vec3::new(0.0, -0.22, -1.42), 0.030), (Vec3::new(0.0, -0.95, -1.69), 0.012)], 5, S::SINEW);
        let p = |n: usize| Vec3::new(0.0, line[n].0 * g.sqrt(), line[n].1);
        comb(k, &leaf, &[p(2) + Vec3::new(0.0, -0.10, 0.0), p(3) + Vec3::new(0.0, -0.08, 0.07), p(4) + Vec3::Z * 0.08, p(5) + Vec3::Z * 0.06, p(6) + Vec3::Z * 0.03], mid - Vec3::new(x, ROOT[0], ROOT[1]), 14, [0.10, 0.27]);
        k.beam([0.0, BAR + 0.03 - ROOT[0], -1.50], [0.0, BAR + 0.03 - ROOT[0], -1.10], 0.045, 0.05, S::IRON);
        // ---- a beak of brass on either side, that spits
        for (n, dx) in [-0.13f32, 0.13].into_iter().enumerate() {
            let at = [dx, [-0.62, -0.98][n], [-1.48, -1.56][n]];
            k.tube([dx * 0.3, at[1], at[2]], at, 0.026, 6, z.brass);
            k.part_r(BEAK[i][n], at, [0.0, 180.0, 0.0], |k| { k.lathe([0.0, 0.0, 0.0], [0.0, 0.0, -1.0], &[[0.036, -0.06], [0.064, -0.015], [0.054, 0.05], [0.026, 0.13], [0.038, 0.17]], 7, z.brass); });
        }
    });
    // ---- the straps
    for (n, ([dx, at], deg, long)) in STRAP.into_iter().enumerate() {
        let wide = 0.165 + 0.03 * k.dice.f();
        let (a, b) = (long[0] * k.dice.range(0.95, 1.05), long[1] * k.dice.range(0.82, 1.12));
        let stuff = if s.variant == 2 && (i * 5 + n) % 7 == 3 { S::WEBBING } else { z.strap };
        let hang = |k: &mut Bench, at: P3| {
            k.part_r(HANGS[i][n], at, [0.0, deg, 0.0], |k| {
                k.cube([0.0, 0.0, 0.0], [0.05, 0.05, wide * 0.8], S::IRON);
                k.cube([0.0, -a * 0.5, 0.0], [0.022, a, wide], stuff);
                k.part(ENDS[i][n], [0.0, -a, 0.0], |k| { k.taper([0.0, -b, 0.0], [0.016, wide * 0.62], [0.0, 0.015, 0.0], [0.022, wide], stuff); });
            });
        };
        if n < 2 { k.on(f, |k| hang(k, [dx, BAR - ROOT[0], at - ROOT[1]])); } else { hang(k, [x + dx, BAR, at]); }
    }
}
const FINGER: [&str; 5] = ["gill0", "gill1", "gill2", "gill3", "gill4"];
const BEAK: [[&str; 2]; 5] = [["beak0a", "beak0b"], ["beak1a", "beak1b"], ["beak2a", "beak2b"], ["beak3a", "beak3b"], ["beak4a", "beak4b"]];
macro_rules! straps { ($e:literal $($i:literal)*) => { [$([concat!("strap", $i, "0", $e), concat!("strap", $i, "1", $e), concat!("strap", $i, "2", $e), concat!("strap", $i, "3", $e), concat!("strap", $i, "4", $e)]),*] } }
const HANGS: [[&str; 5]; 5] = straps!["" 0 1 2 3 4];
const ENDS: [[&str; 5]; 5] = straps!["b" 0 1 2 3 4];

/// The wall behind it is tiled, as in a wash-house. It was white. Whatever hangs in the arches is seen against it; and one sees where it runs down, day after day.
fn tiles(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let ramp: Ramp = if black { [0x0B1016, 0x17212B, 0x2A3A48, 0x445B6C, 0x6D8898, 0xB4CCD8] } else { [0x25231A, 0x4A4636, 0x736B53, 0x9C9172, 0xC2B892, 0xE8E0C0] };
    let m = Stuff::new(ramp, Weave::Cast).polish(0.85).run(0.35).grain(0.35).edge(0.2).rust(0.03, 8.0);
    let (x0, x1, y0, y1, zz) = (-2.50f32, 2.04f32, 0.50f32, 4.74f32, 1.66f32);
    let grout = if black { [9, 13, 17, 255] } else { [52, 47, 34, 255] };
    k.cube([(x0 + x1) * 0.5, (y0 + y1) * 0.5, zz], [x1 - x0, y1 - y0, 0.08], m).draw(F::Front, |t, d| {
        const N: i32 = 6;
        for v in 0..t.h { for u in 0..t.w { if v % N == N - 1 || u % N == N - 1 { t.put(u, v, grout); } else if v % N == 0 { t.lift(u, v, 0.8); } } }
        // no two of them are quite the same white; some are cracked; and some are not there
        for b in 0..t.h / N { for a in 0..t.w / N {
            let e = d.int(-10, 10) as f32 * 0.06;
            for v in 0..N - 1 { for u in 0..N - 1 { t.lift(a * N + u, b * N + v, e); } }
            if d.chance(0.045) { t.rect(a * N, b * N, N - 1, N - 1, if black { [18, 24, 30, 255] } else { [70, 60, 44, 255] }); }
            else if d.chance(0.07) { for i in 0..N - 1 { t.put(a * N + i, b * N + (i * 3 / 4 + 1).min(N - 2), grout); } }
        } }
        // ---- it runs down behind every arch, and has done for years
        for x in ARCH {
            let mid = ((x1 - x - 0.10) * 32.0) as i32;
            for _ in 0..16 { let (u, v0, long, w) = (mid + d.int(-13, 13), d.int(0, t.h / 2), d.int(t.h / 6, t.h * 2 / 3), d.int(1, 2)); for v in v0..(v0 + long).min(t.h) { for q in 0..w { t.lift(u + q, v, -0.55); } } }
        }
        // (and from the floor up it is as brown as what stands in the dip)
        for v in t.h * 3 / 4..t.h { for u in 0..t.w { let by = (v - t.h * 3 / 4) as f32 / (t.h / 4) as f32; if d.chance(by) { t.lift(u, v, -1.0 * by); } } }
    });
    for x in [x0 - 0.04, x1 + 0.04] { k.cube([x, (y0 + y1) * 0.5, zz - 0.03], [0.09, y1 - y0 + 0.08, 0.14], S::IRON); k.beam([x, 0.0, zz], [x, y0 + 0.1, zz], 0.09, 0.09, S::IRON); }
    k.cube([(x0 + x1) * 0.5, y1 + 0.03, zz - 0.02], [x1 - x0 + 0.1, 0.07, 0.13], S::IRON);
}
/// Five bars of light at the back, one to a gap, and one beyond.
const GAP: [f32; 5] = [0.95, 0.15, -0.65, -1.45, -2.28];
const BARS: [&str; 5] = ["bar0", "bar1", "bar2", "bar3", "bar4"];
fn lights(k: &mut Bench, z: &Dress) {
    for (i, x) in GAP.into_iter().enumerate() {
        let (lo, hi) = (2.10 + 0.12 * (i % 2) as f32, 4.35 - 0.10 * (i % 3) as f32);
        for y in [lo - 0.10, hi + 0.06] { k.lathe([x, y, 1.42], [0.0, 1.0, 0.0], &[[0.05, 0.0], [0.085, 0.02], [0.085, 0.07], [0.05, 0.09]], 7, S::IRON); }
        k.beam([x, 0.0, 1.52], [x, hi + 0.12, 1.52], 0.05, 0.04, S::IRON);
        k.beam([x, hi + 0.10, 1.42], [x, hi + 0.10, 1.54], 0.04, 0.03, S::IRON);
        for dx in [-0.075f32, 0.075] { k.beam([x + dx, lo, 1.345], [x + dx, hi, 1.345], 0.012, 0.012, S::IRON); }
        k.part(BARS[i], [x, lo, 1.42], |k| { k.tube([0.0, -0.02, 0.0], [0.0, hi - lo + 0.07, 0.0], 0.046, 7, z.light); k.lamp([0.0, (hi - lo) * 0.65, -0.40], z.rgb.map(|c| c * z.bright), 4.0); });
    }
}

/// The dip: a trough of riveted plate, as for sheep, with what has run off everybody in it; a grate over the half of it that is in front.
fn dip(k: &mut Bench, s: &Spec, z: &Dress) {
    let (x0, x1, z0, z1, h) = (-2.45f32, 1.95f32, -1.66f32, 0.66f32, 0.46f32);
    let (w, m) = (x1 - x0, (x0 + x1) * 0.5);
    k.stand([m, 0.0, (z0 + z1) * 0.5], [w - 0.1, 0.10, z1 - z0 - 0.1], S::PLATE_DARK);
    let front = k.stand([m, 0.0, z0], [w, h, 0.10], z.tin).band(F::Sides, 0.0, 0.05, z.brass);
    front.stencil(F::Front, [2.02, 0.09], "WASH", 2, if s.house == 1 { 0x9C1E14 } else { 0xD8CFA8 });
    // (what one is told, on a plate on a stake)
    k.beam([2.22, 0.0, -1.42], [2.22, 1.22, -1.42], 0.05, 0.03, S::IRON);
    k.cube_r([2.22, 1.06, -1.455], [0.80, 0.66, 0.025], [0.0, 0.0, if s.variant == 1 { -5.0 } else { 2.0 }], S::ENAMEL.lit(0.95).run(0.25).rust(0.05, 5.0)).draw(F::Front, |t, _| { for (i, w) in ["MIND", "THE", "STRAPS"].into_iter().enumerate() { t.write((t.w - w.len() as i32 * 4 + 1) / 2, 2 + 6 * i as i32, w, 1, [112, 20, 14, 255]); } t.frame(0, 1.2); });
    k.stand([m, 0.0, z1], [w, h, 0.10], z.tin);
    for x in [x0, x1] { k.stand([x, 0.0, (z0 + z1) * 0.5], [0.10, h, z1 - z0 + 0.1], z.tin).band(F::Sides, 0.0, 0.05, z.brass); }
    k.rivets([x0 + 0.1, 0.06, z0 - 0.05], [x1 - 0.1, 0.06, z0 - 0.05], [0.0, 0.0, -1.0], 15, 0.018, S::IRON);
    for x in [-2.0f32, 0.25, 1.75] { k.talon([x, 0.40, z0 - 0.04], [0.0, -1.0, -0.4], [0.0, 0.0, -1.0], 0.46, 0.06, z.bone); }
    k.part("water", [m, 0.27, (z0 + z1) * 0.5], |k| { k.quad([Vec3::new(-w * 0.5 + 0.05, 0.0, 1.11), Vec3::new(-w * 0.5 + 0.05, 0.0, -1.11), Vec3::new(w * 0.5 - 0.05, 0.0, -1.11), Vec3::new(w * 0.5 - 0.05, 0.0, 1.11)], Some(Vec3::Y), S::OIL.dyed(if s.house == 1 { 0x22303A } else { 0x3A3A20 }, 0.8).lit(1.5).polish(1.0).glow(0.18)); k.lamp([-0.10, 0.34, -0.10], if s.house == 1 { [0.32, 0.80, 1.20] } else { [0.66, 0.92, 0.48] }, 4.4); });
    // ---- the grate; and where that ends something lies under the water, and its neck comes up out of it
    k.sheet([-0.98, 0.385, -0.42], [x1 + 0.93, 0.0, 0.0], [0.0, 0.0, -1.18], S::GRATE);
    for zz in [-1.52f32, -0.42] { k.beam([-1.0, 0.36, zz], [x1 - 0.04, 0.36, zz], 0.05, 0.05, S::IRON); }
    k.beam([-1.0, 0.36, -1.60], [-1.0, 0.36, -0.40], 0.05, 0.05, S::IRON);
    k.ribs([-1.62, 0.20, STANDS[2]], [-2.18, 0.12, STANDS[2]], [0.0, -1.0, 0.0], 4, 0.74, 0.46, 0.034, z.bone);
    k.spine(&[[STANDS[0], 0.18, STANDS[2]], [-1.9, 0.14, STANDS[2]], [-2.3, 0.10, STANDS[2] + 0.05]], [0.0, -0.4, 0.3], 0.20, 0.12, z.bone);
    k.lathe([STANDS[0], 0.10, STANDS[2]], [0.10, 1.0, 0.0], &[[0.13, 0.0], [0.17, 0.10], [0.15, 0.20], [0.095, 0.28]], 9, z.bone);
    k.block([m, 0.0, (z0 + z1) * 0.5], [w, h + 0.05, z1 - z0]);
    k.block([m, 0.0, 1.25], [w + 0.6, 2.3, 0.6]);
    // ---- the great vessel along the back, that feeds all five
    k.strand("main", (0, [2.18, 0.62, 1.22], [-1.0, 0.0, 0.0]), (0, [-2.55, 0.62, 1.22], [1.0, 0.0, 0.0]), 4.78, 15, 0.150, 8, true, [0.2, 0.0, 0.002], if s.house == 1 { S::IRON.polish(0.6) } else { S::COPPER_PIPE });
    k.lathe([-2.50, 0.62, 1.22], [-1.0, 0.0, 0.0], &[[0.12, 0.0], [0.17, 0.03], [0.17, 0.10], [0.05, 0.16]], 9, S::IRON);
    for x in ARCH { k.beam([x, 0.05, 1.20], [x, 0.50, 1.20], 0.10, 0.10, S::IRON); }
}

/// The boiler: copper, older than the house, with a fire in its foot.
fn boiler(k: &mut Bench, s: &Spec, z: &Dress) {
    let at = [2.62f32, 0.0f32, 0.98f32];
    for a in [0.4f32, 2.5, 4.6] { k.talon([at[0] + a.cos() * 0.24, 0.50, at[2] + a.sin() * 0.24], [a.cos() * 0.4, -1.0, a.sin() * 0.4], [a.cos(), 0.0, a.sin()], 0.52, 0.055, S::IRON); }
    k.lathe([at[0], 0.40, at[2]], [0.0, 1.0, 0.0], &[[0.28, 0.0], [0.34, 0.05], [0.34, 0.34], [0.37, 0.36], [0.37, 0.42], [0.33, 0.44], [0.33, 1.62], [0.36, 1.64], [0.36, 1.70], [0.26, 1.86], [0.12, 1.96], [0.10, 2.10]], 12, z.copper);
    k.main_pipe(&[[at[0], 2.45, at[2]], [at[0], 4.2, at[2]], [at[0] + 0.12, 4.7, 1.5], [at[0] + 0.12, 5.2, 1.75]], 0.085, S::COPPER_PIPE.soot(-0.5));
    // the fire, behind a little window
    k.part("fire", [at[0] - 0.10, 0.60, at[2] - 0.315], |k| { k.cube([0.0, 0.0, 0.0], [0.30, 0.16, 0.05], S::EMBER); for i in 0..5 { k.beam([-0.12 + 0.06 * i as f32, -0.09, -0.035], [-0.12 + 0.06 * i as f32, 0.09, -0.035], 0.014, 0.014, S::IRON); } k.lamp([0.0, 0.0, -0.25], [1.0, 0.46, 0.14], 1.9); });
    k.cube([at[0] - 0.10, 0.60, at[2] - 0.29], [0.38, 0.24, 0.06], S::IRON);
    k.dial("heat", [at[0] - 0.14, 1.62, at[2] - 0.31], [-0.35, 0.0, -1.0], 0.13);
    k.cube([at[0] - 0.14, 1.24, at[2] - 0.325], [0.26, 0.12, 0.02], S::ENAMEL).sign(F::Front, "HOT", 1, 0x8A1C12);
    k.main_pipe(&[[at[0] - 0.20, 1.02, at[2] + 0.16], [at[0] - 0.42, 1.02, 1.22], [2.18, 0.80, 1.22], [2.18, 0.62, 1.22]], 0.065, S::COPPER_PIPE);
    k.block(at, [0.7, 2.4, 0.7]);
    let _ = s;
}

/// At the far end a horn on a neck of bone, with hot wire in it.
fn bell(k: &mut Bench, s: &Spec, z: &Dress) {
    k.gut(&[(Vec3::new(-2.72, 3.5, 1.36), 0.10), (Vec3::new(-2.70, 3.95, 0.95), 0.075), (Vec3::new(-2.68, 4.02, 0.60), 0.065)], 7, z.bone);
    k.part("bell", [-2.68, 4.02, 0.60], |k| {
        k.turned([0.0; 3], [0.0, 0.0, 0.0], |k| {
            k.lathe([0.0, 0.0, 0.10], [0.0, -0.10, -1.0], &[[0.07, 0.0], [0.10, 0.06], [0.11, 0.20], [0.16, 0.36], [0.27, 0.50], [0.41, 0.58], [0.43, 0.60]], 12, z.copper);
            k.lathe([0.0, -0.058, -0.48], [0.0, 0.10, 1.0], &[[0.40, 0.0], [0.25, 0.09], [0.14, 0.22], [0.02, 0.40]], 12, S::SOOTED);
        });
    });
    let b = k.bones.len() as Id - 1;
    k.on(b, |k| {
        k.part("coils", [0.0, -0.05, -0.38], |k| {
            for r in [0.095f32, 0.165, 0.235] { let n = 10; let p: Vec<P3> = (0..=n).map(|i| { let a = i as f32 / n as f32 * TAU; [a.cos() * r, a.sin() * r, 0.35 * (r - 0.235)] }).map(|p| [p[0], p[1], -p[2]]).collect(); k.pipe(&p, 0.013, 4, S::EMBER.glow(0.35)); }
            for a in [0.5f32, 2.6, 4.7] { k.beam([0.0, 0.0, 0.05], [a.cos() * 0.26, a.sin() * 0.26, 0.0], 0.014, 0.014, S::IRON); }
            k.lamp([0.0, 0.0, -0.30], [1.0, 0.34, 0.10], 2.4);
        });
    });
    let _ = s;
}

/// What stands in the dip: a neck of twenty-odd bones, a skull that has no eyes any more, a bill as long as a forearm, and under it a bag of hide in which things go down. It is an arm without
/// an elbow, and there is more of its neck under the water than one thinks.
fn heron(k: &mut Bench, s: &Spec, z: &Dress) {
    let foot = k.bone("heron.foot", STANDS);
    let part = |k: &mut Bench, on: Id, what: &str| k.on(on, |k| k.bone(what, [0.0; 3]));
    let upper = part(k, foot, "heron.upper");
    let fore = part(k, upper, "heron.fore");
    let wrist = part(k, fore, "heron.wrist");
    let tool = part(k, wrist, "heron.tool");
    // ---- the neck: thick below, thin above, with a tendon through it
    let one = throat::vertebra(k, z.bird);
    let l = LONG / NECK as f32;
    let links = (0..NECK).map(|i| {
        let b = k.free_bone(format!("heron.{i}"));
        let w = 0.265 - 0.110 * i as f32 / NECK as f32;
        k.on(b, |k| {
            k.put(&one, Affine3A::from_scale(Vec3::new(w, l * 0.94, w)));
            k.tube([0.0, -l * 0.62, 0.0], [0.0, l * 0.62, 0.0], w * 0.20, 5, S::SINEW_DARK);
        });
        b
    }).collect();
    k.joins.push(Join::Cord(Cord { links, a: (foot, Vec3::ZERO, Vec3::new(-0.30, 1.0, 0.05)), b: (tool, Vec3::new(0.0, 0.10, 0.045), Vec3::new(0.0, 0.92, 0.38)), long: LONG, stiff: 1.0, hang: 0.0, chain: false, live: 0.003 }));
    // ---- the skull. Its forehead is at -z, its bill goes along -y
    let black = s.house == 1;
    let glim = if black { (S::LAMP_COLD, [0.35, 0.65, 0.95]) } else { (S::LAMP_AMBER, [1.0, 0.58, 0.20]) };
    let jaw = k.on(tool, |k| {
        k.loft(&[([0.0, 0.165, 0.065], [0.120, 0.120], 2.2), ([0.0, 0.080, 0.014], [0.262, 0.240], 2.3), ([0.0, -0.055, -0.017], [0.290, 0.268], 2.4), ([0.0, -0.175, -0.008], [0.212, 0.212], 2.4), ([0.0, -0.285, 0.003], [0.118, 0.126], 2.2)], [0.0, -1.0, 0.0], 9, z.bird);
        k.gut(&[(Vec3::new(0.0, -0.24, -0.017), 0.062), (Vec3::new(0.0, -0.42, -0.028), 0.044), (Vec3::new(0.0, -0.62, -0.016), 0.029), (Vec3::new(0.0, -BILL, 0.022), 0.008)], 6, if s.variant == 1 { S::RUSTED } else { z.bird });
        // a seam along the bill, and a ring on it, that somebody has put there
        k.tube([0.0, -0.385, -0.026], [0.0, -0.425, -0.028], 0.056, 8, z.brass);
        for x in [-1.0f32, 1.0] {
            k.lathe([x * 0.116, -0.045, -0.026], [x, 0.0, -0.10], &[[0.076, 0.0], [0.072, 0.026], [0.050, 0.016]], 8, S::OIL.polish(0.4));
            k.lathe([x * 0.128, -0.045, -0.026], [x, 0.0, -0.10], &[[0.020, 0.0], [0.014, 0.014]], 5, glim.0);
            k.gut(&[(Vec3::new(x * 0.106, 0.04, 0.07), 0.014), (Vec3::new(x * 0.100, -0.10, 0.110), 0.022), (Vec3::new(x * 0.040, -0.28, 0.085), 0.008)], 4, S::SINEW);
        }
        // three quills on its nape: all that is left of what it wore
        for (x, l) in [(-0.05f32, 0.30f32), (0.0, 0.46), (0.05, 0.25)] { k.gut(&[(Vec3::new(x, 0.07, -0.105), 0.014), (Vec3::new(x * 1.6, 0.07 + l * 0.55, -0.165), 0.010), (Vec3::new(x * 2.4, 0.07 + l, -0.13), 0.003)], 4, z.bird); }
        k.lamp([0.0, -0.04, -0.20], glim.1.map(|c: f32| c * 0.22), 0.7);
        // the bag under its jaw
        k.part("heron.bag", [0.0, -0.14, 0.102], |k| { k.loft(&[([0.0, 0.14, -0.03], [0.07, 0.04], 2.0), ([0.0, 0.04, 0.025], [0.150, 0.105], 2.2), ([0.0, -0.11, 0.017], [0.115, 0.078], 2.2), ([0.0, -0.27, -0.021], [0.030, 0.022], 2.0)], [0.0, -1.0, 0.0], 7, S::HIDE.lit(if black { 0.7 } else { 1.1 }).polish(0.8)); });
        let jaw = k.bone("heron.jaw", [0.0, -0.160, 0.070]);
        k.on(jaw, |k| {
            k.gut(&[(Vec3::new(0.0, 0.03, 0.0), 0.042), (Vec3::new(0.0, -0.20, -0.042), 0.031), (Vec3::new(0.0, -0.44, -0.064), 0.020), (Vec3::new(0.0, -0.61, -0.048), 0.005)], 5, z.bird);
            k.tube([-0.098, 0.0, 0.0], [0.098, 0.0, 0.0], 0.028, 6, S::IRON);
        });
        jaw
    });
    k.arms.push(Arm { name: "heron".into(), foot, upper, fore, wrist, tool, lift: 0.0, lead: 0.0, l1: LONG * 0.5, l2: LONG * 0.5, l3: BILL, bend: 1.0, fingers: vec![(jaw, -30.0, 0.0)], home: (fishes() - Vec3::from(STANDS), Vec3::new(0.22, -1.0, -0.10).normalize()), free: true });
}
/// How it stands when it has nothing to do: looking down into the water, as they do.
fn fishes() -> Vec3 {
    Vec3::new(STANDS[0] + 0.95, 0.56, STANDS[2] - 0.30)
}

/// Two pails before the dip, one with lye and one with wax, and in each a brush with a long handle, for whoever has no hands.
const TOOL: [&str; 2] = ["tool.lye", "tool.wax"];
fn pails(k: &mut Bench, s: &Spec, z: &Dress) {
    for (i, at) in PAIL.into_iter().enumerate() {
        let m = if i == 0 { z.tin } else { z.brass };
        k.vessel([at[0], 0.02, at[2]], &[[0.130, 0.0], [0.165, 0.34], [0.180, 0.36]], 0.014, 10, m, if i == 0 { S::OIL.dyed(0x5A4E36, 0.8).lit(1.6).polish(0.9) } else { S::HIDE.lit(1.5).polish(0.9) });
        k.tube([at[0], 0.10, at[2]], [at[0], 0.25, at[2]], 0.140, 10, if i == 0 { S::OIL.dyed(0x5A4E36, 0.8).lit(1.8).polish(1.0) } else { S::HIDE.lit(1.7).polish(0.95) });
        k.stand([at[0] - 0.02, 0.17, at[2] - 0.158], [0.20, 0.12, 0.02], S::ENAMEL).sign(F::Front, ["LYE", "WAX"][i], 1, if i == 0 { 0x8A1C12 } else { 0x3A3428 });
        for a in [1.2f32, -1.9] { k.tube([at[0] + a.cos() * 0.17, 0.33, at[2] + a.sin() * 0.17], [at[0] + a.cos() * 0.20, 0.25, at[2] + a.sin() * 0.20], 0.012, 4, S::STEEL); }
    }
    for i in 0..2 {
        let at = PAIL[i];
        k.part(TOOL[i], [at[0], 0.12 + HANDLE, at[2]], |k| {
            k.tube([0.0, 0.02, 0.0], [0.0, -HANDLE + 0.12, 0.0], 0.020, 6, if s.house == 1 { S::IRON } else { S::HIDE.lit(1.2) });
            k.lathe([0.0, 0.05, 0.0], [0.0, -1.0, 0.0], &[[0.016, 0.0], [0.034, 0.02], [0.034, 0.05], [0.018, 0.07]], 6, z.brass);
            if i == 0 {
                k.lathe([0.0, -HANDLE + 0.14, 0.0], [0.0, -1.0, 0.0], &[[0.030, 0.0], [0.092, 0.03], [0.100, 0.05]], 9, S::HIDE);
                for (n, r) in [(10usize, 0.080f32), (6, 0.040)] { k.ring([0.0, -HANDLE + 0.095, 0.0], n, r, |k, i| { k.taper([0.0, -0.085 - 0.012 * (i % 3) as f32, -0.016], [0.036, 0.022], [0.0; 3], [0.028, 0.022], S::SHELL.lit(0.74).into(S::HIDE.ramp, 0.35, 3.0).polish(0.1)); }); }
            } else {
                // (lambswool)
                k.lathe([0.0, -HANDLE + 0.15, 0.0], [0.0, -1.0, 0.0], &[[0.030, 0.0], [0.105, 0.03], [0.118, 0.08], [0.095, 0.13], [0.0, 0.15]], 10, S::SHELL.weave(Weave::Nest).into(S::ENAMEL.ramp, 0.0, 3.0).lit(0.92).polish(0.0));
            }
        });
    }
}

/// What comes off people in there: a paper label, a ribbon, a plaster, a flake of paint; and the paint, where the lye has been at work.
const BIT: [&str; 4] = ["bit.label", "bit.ribbon", "bit.plaster", "bit.flake"];
const SCALE: [&str; 10] = ["scale0", "scale1", "scale2", "scale3", "scale4", "scale5", "scale6", "scale7", "scale8", "scale9"];
fn bits(k: &mut Bench, s: &Spec) {
    let paper = S::SHELL.into(S::BONE.ramp, 0.2, 6.0).run(0.0).polish(0.1);
    k.part(BIT[0], [-1.7, 0.40, -0.9], |k| { k.cube([0.0; 3], [0.19, 0.012, 0.125], paper).draw(F::Ends, |t, _| t.write(0, 0, "7", 1, [40, 32, 30, 255])); });
    k.part(BIT[1], [-1.4, 0.40, -0.9], |k| { k.cube_r([0.0, 0.0, 0.0], [0.26, 0.010, 0.045], [0.0, 0.0, 14.0], S::ENAMEL_RED.lit(1.5).polish(0.6).rust(0.0, 4.0)); k.cube_r([0.20, 0.0, 0.0], [0.17, 0.010, 0.045], [0.0, 0.0, -30.0], S::ENAMEL_RED.lit(1.3).polish(0.6).rust(0.0, 4.0)); });
    k.part(BIT[2], [-1.1, 0.40, -0.9], |k| { k.cube([0.0; 3], [0.24, 0.010, 0.075], S::HIDE.lit(2.1)); k.cube([0.0, 0.008, 0.0], [0.08, 0.008, 0.06], paper); });
    k.part(BIT[3], [-0.8, 0.40, -0.9], |k| { k.plate([0.0; 3], &[[-0.07, -0.05], [0.06, -0.07], [0.09, 0.02], [0.01, 0.08], [-0.09, 0.04]], 0.014, S::SHELL); });
    // ---- old paint, as it comes away when lye has been at it: like bark, and its edges curl
    let old = S::SHELL.dyed(if s.house == 1 { 0x5E676C } else { 0x74603F }, 0.9).lit(0.82).run(0.25).polish(0.15).rust(0.12, 9.0);
    for (i, f) in SCALE.into_iter().enumerate() {
        k.part(f, [0.40 + 0.11 * i as f32, 0.40, -0.9], |k| {
            let w = 1.25 + 0.18 * (i % 4) as f32;
            k.plate([0.0; 3], &[[-0.050 * w, -0.110], [0.030, -0.130], [0.055 * w, -0.015], [0.030, 0.095], [-0.045 * w, 0.070]], 0.008, old);
            k.cube_r([0.012, 0.112, -0.030], [0.070 * w, 0.080, 0.007], [-50.0, 0.0, 9.0], old.lit(1.35));
            k.cube_r([-0.018, -0.142, -0.020], [0.060 * w, 0.055, 0.007], [42.0, 0.0, -7.0], old.lit(0.75));
        });
    }
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// Its parts, by number.
#[derive(Clone, Copy)]
struct Parts { finger: [Id; 5], beak: [[Id; 2]; 5], strap: [[Id; 5]; 5], end: [[Id; 5]; 5], bar: [usize; 5], fire: usize, coil: usize, coils: Id, bell: Id, water: Id, heat: Id, bird: usize, cord: usize, glim: usize, bag: Id, tool: [Id; 2], you: Id, near: Id, bit: [Id; 4], scale: [Id; 10] }
impl Parts {
    fn of(rig: &Rig) -> Parts {
        let b = |n: &str| rig.bone(n);
        let l = |n: &str| { let b = rig.bone(n); rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0) };
        Parts {
            finger: FINGER.map(b), beak: BEAK.map(|v| v.map(b)), strap: HANGS.map(|v| v.map(b)), end: ENDS.map(|v| v.map(b)), bar: BARS.map(l), fire: l("fire"), coil: l("coils"), coils: b("coils"), bell: b("bell"), water: b("water"), heat: b("heat"),
            bird: rig.arm("heron"), cord: rig.cord("heron"), glim: l("heron.tool"), bag: b("heron.bag"), tool: TOOL.map(b), you: b("you"), near: b("you.near"), bit: BIT.map(b), scale: SCALE.map(b),
        }
    }
}
const NECK: usize = 25;
/// So much of its neck is out of the water while it has nothing to do.
const REST: f32 = 2.70;

/// Somewhere between two places, begun and ended gently.
fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// A breath, `x` of them long ago: in slowly, held, and out. -1 .. 1.
fn breath(x: f32) -> f32 {
    let x = x.rem_euclid(1.0);
    if x < 0.55 { -1.0 + 2.0 * soft(x / 0.55) } else if x < 0.64 { 1.0 } else { 1.0 - 2.0 * soft((x - 0.64) / 0.36) }
}
/// How a strap is turned about its own two axes to lean so far along the way (above nought: back to where they come from) and so far across it (above nought: out to the gallery). For it hangs
/// turned by `deg`.
fn leant(deg: f32, along: f32, across: f32) -> [f32; 2] {
    let (s, c) = deg.to_radians().sin_cos();
    [across * c - along * s, along * c + across * s]
}

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, [[-1.7, 1.0, -2.35], [1.5, 2.2, -1.85]]);
    hanger::lives(rig, "dock.", p, n);
    let q = Parts::of(rig);
    let (c, sd) = (n.clock, n.seed as u64);
    let own = idle(n);
    let near = since(n.clocks.near.max(n.clocks.stare), 0.8, 1.6) * own;
    if n.t.is_none() {
        p.grow[rig.bone("dock.frame") as usize] = Vec3::splat(GONE);
        for b in q.bit.into_iter().chain(q.scale) { p.grow[b as usize] = Vec3::splat(GONE); }
    }
    // ---- it breathes: a wave from the first finger to the last, four beats of the house to a breath; and stops when somebody comes
    let still = 1.0 - 0.85 * near;
    let quake = { let every = 23.0 + (sd % 5) as f32; let x = (c + sd as f32 * 3.7).rem_euclid(every); (mix((c / every) as u64 ^ sd) % 5, x) };
    for i in 0..5 {
        let s = sd ^ (i as u64 + 1) * 131;
        let b = breath(c / (BEAT * 4.0) - 0.11 * i as f32) * still * (0.35 + 0.65 * own);
        // (somebody has come near: one after another they open, from the side where that one stands)
        let up = since(n.clocks.near.max(n.clocks.stare) - 0.13 * n.eyes.map_or(i as f32, |e| ((ARCH[i] - e.x).abs() / 0.8).min(5.0)), 0.55, 1.2) * own;
        p.turn(q.finger[i], Vec3::X, 2.8 * b + 0.8 * stir(c * 0.6, s) + 13.0 * up);
        p.turn(q.finger[i], Vec3::Y, 1.8 * stir(c * 0.31, s ^ 2) + 5.0 * up * stir(c * 0.8, s ^ 3));
        // ---- a skin that shivers: now and then one of the curtains, from one end to the other
        let shiver = if quake.0 == i as u64 && quake.1 < 1.6 { (quake.1 * 21.0).sin() * (1.0 - quake.1 / 1.6) * 7.0 * own } else { 0.0 };
        for (k, (_, deg, _)) in STRAP.into_iter().enumerate() {
            let r = s ^ (k as u64 + 7) * 57;
            let lag = 0.16 + 0.05 * k as f32;
            let w = |back: f32| 2.4 * stir((c - back) * 0.45, r) + 2.2 * breath((c - back) / (BEAT * 4.0) - 0.11 * i as f32) * still * own;
            let v = |back: f32| 1.8 * stir((c - back) * 0.38, r ^ 5);
            let (a, e) = (leant(deg, w(0.0) + shiver, v(0.0)), leant(deg, (w(lag) - w(0.0)) * 1.6 + shiver * 1.2, (v(lag) - v(0.0)) * 1.6));
            for (b, l) in [(q.strap[i][k], a), (q.end[i][k], e)] { p.turn(b, Vec3::X, l[0]); p.turn(b, Vec3::Z, l[1]); }
        }
        // ---- the beaks look about; and then all of them look at whoever has come
        for (k, b) in q.beak[i].into_iter().enumerate() {
            let to = n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -5.0)) - Vec3::new(ARCH[i], [4.5, 4.0][k], [-1.4, -1.5][k]);
            let d = to.normalize_or(Vec3::NEG_Z);
            p.turn(b, Vec3::X, (-16.0 + 9.0 * stir(c * 0.5, s ^ (21 + k as u64))) * (1.0 - up) + d.y.asin().to_degrees() * up);
            p.turn(b, Vec3::Y, 22.0 * stir(c * 0.37, s ^ (31 + k as u64)) * (1.0 - up) + d.x.atan2(d.z).to_degrees() * up);
        }
    }
    // ---- the light behind it: something goes by back there now and then, and one bar is on its last legs
    let by = { let every = 17.0 + (sd % 7) as f32; let x = (c + sd as f32 * 2.9).rem_euclid(every); if (c / every) as u64 % 2 == 0 { x * 2.1 - 1.0 } else { 6.0 - x * 2.1 } };
    for (i, l) in q.bar.into_iter().enumerate() {
        let shade = soft(1.0 - (by - i as f32).abs() * 1.1);
        let bad = if i == 1 + (sd % 3) as usize && stir(c * 6.0, sd ^ 61) > 0.42 { 0.25 } else { 1.0 };
        p.lamp[l] = (0.50 + 0.10 * stir(c * 0.7, sd ^ (62 + i as u64)) + 0.45 * near) * (1.0 - 0.88 * shade * (1.0 - near)) * bad;
    }
    // ---- what goes round in it: a swelling runs along the vessel at the back with every breath, from the boiler on
    p.lamp[q.fire] = 0.80 + 0.16 * stir(c * 5.0, sd ^ 71) + 0.04 * stir(c * 13.0, sd ^ 72);
    p.turn(q.heat, Vec3::Z, 40.0 + 9.0 * stir(c * 0.13, sd ^ 73) + 2.0 * stir(c * 3.0, sd ^ 74));
    p.slide(q.water, Vec3::Y * 0.018 * stir(c * 0.22, sd ^ 75));
    p.turn(q.water, Vec3::Z, 0.22 * (c * 0.9).sin());
    p.turn(q.water, Vec3::X, 0.40 * (c * 0.7).sin());
    // ---- the horn hangs its head, and turns to whoever comes, though it has nothing to say to them
    p.turn(q.bell, Vec3::X, -9.0 + 4.0 * stir(c * 0.21, sd ^ 76));
    p.turn(q.bell, Vec3::Y, 9.0 * stir(c * 0.17, sd ^ 77) + n.eyes.map_or(0.0, |e| (-(e.x + 2.68)).atan2(-(e.z - 0.6)).to_degrees().clamp(-40.0, 40.0)) * near);
    p.lamp[q.coil] = 0.10 + 0.05 * stir(c * 0.9, sd ^ 78);
    p.heat(q.coils, 0.10);
    p.lamp[q.glim] = 0.55 + 0.35 * stir(c * 0.8, sd ^ 79);
    p.cords[q.cord].long = Some(REST);
    // ---- the heron has a life of its own; and the bag under its bill moves, though nothing is in it
    { let v = 1.0 + 0.05 * (c * 1.9).sin() + 0.10 * soft(stir(c * 0.5, sd ^ 80) * 2.0 - 0.6); p.grow[q.bag as usize] *= Vec3::new(v, 1.0, v); }
    idle::acts(rig, sp, p, n, "gills", 15.0, &|s, i| act(s, rig, i));
    if n.t.is_none() { idle::notices(rig, sp, p, n, "gills", &|s| notice(s, rig)); }
}

/// The end of its bill goes somewhere, and as much of the neck comes up out of the water as is wanted for that; `slack`: so much more, that it stands in a bow.
#[allow(clippy::too_many_arguments)]
fn noses(s: &mut Score, rig: &Rig, q: &Parts, h: &mut Hand, to: Vec3, way: Way, secs: f32, e: Ease, slack: f32) {
    let skull = if let Way::Dir(d) = way { to - d.normalize_or(Vec3::NEG_Y) * BILL } else { to };
    s.pays(rig, q.cord, h.t, secs, (skull.distance(STANDS.into()) * 1.04 + slack).clamp(1.2, LONG), Ease::Soft);
    s.point(h, way, secs * 0.7);
    s.to(h, Spot::At(to), secs, e);
}
/// What it has caught goes down: it throws its head back for that; the bag fills, and one hears it go down the neck, bone by bone.
fn gulps(s: &mut Score, q: &Parts, t: f32, secs: f32) {
    s.go(q.bag, Dof::Size, t, 0.18, 0.55, Ease::Snap);
    s.go(q.bag, Dof::Size, t + 0.35, 0.5, 0.0, Ease::Soft);
    s.sound(t + 0.25, "arm.mill.swallow", Spot::On(q.bag, Vec3::ZERO), 0.45, 1.15);
    s.rattles(q.cord, t + 0.3, secs, 0.014);
}
/// Its bill claps, so many times.
fn claps(s: &mut Score, h: &mut Hand, n: i32) {
    let at = s.told(h);
    for i in 0..n { s.open(h, 0.75, 0.07, Ease::Out); s.wait(h, 0.08); s.open(h, 0.0, 0.05, Ease::Hit); s.sound(h.t + 0.045, "arm.mill.tooth", at, 0.5, 0.80 + 0.04 * (i % 2) as f32); s.wait(h, 0.075); }
}

/// It takes a brush out of its pail by the end of the handle, stirs, and draws it out. Says when it has it.
fn takes_up(s: &mut Score, rig: &Rig, q: &Parts, h: &mut Hand, which: usize, quick: f32) -> f32 {
    let at = Vec3::new(PAIL[which][0], 0.12 + HANDLE, PAIL[which][2]);
    let down = Way::dir([0.10, -1.0, -0.05]);
    noses(s, rig, q, h, at + Vec3::new(-0.10, 0.34, 0.05), down, 1.0 * quick, Ease::Soft, 0.45);
    s.open(h, 0.8, 0.25, Ease::Soft);
    s.to(h, Spot::At(at + Vec3::Y * 0.01), 0.30 * quick, Ease::Oil);
    s.open(h, 0.06, 0.10, Ease::Hit);
    s.sound(h.t + 0.08, "arm.mill.take", Spot::At(at), 0.35, 1.25);
    s.wait(h, 0.14);
    s.rides(rig, q.tool[which], h.t, 0.04, Spot::On(rig.arms[q.bird].tool, Vec3::new(0.0, -BILL + 0.06, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
    let has = h.t;
    for n in 0..s.dice.int(2, 4) { let a = n as f32 * 2.1; s.to(h, Spot::At(at + Vec3::new(a.cos() * 0.045, 0.03 + 0.03 * (n % 2) as f32, a.sin() * 0.045)), 0.20 * quick, Ease::Soft); }
    s.sound(h.t, "arm.mill.slosh", Spot::At(at), 0.35, 1.3);
    let up = at + Vec3::new(-0.10, 0.62, 0.0);
    noses(s, rig, q, h, up, down, 0.50 * quick, Ease::Soft, 0.25);
    has
}
/// And puts it back.
fn puts_back(s: &mut Score, rig: &Rig, q: &Parts, h: &mut Hand, which: usize, quick: f32) -> f32 {
    let at = Vec3::new(PAIL[which][0], 0.12 + HANDLE, PAIL[which][2]);
    let down = Way::dir([0.0, -1.0, 0.0]);
    noses(s, rig, q, h, at + Vec3::Y * 0.60, down, 1.2 * quick, Ease::Soft, 0.3);
    s.to(h, Spot::At(at + Vec3::Y * 0.01), 0.36 * quick, Ease::Oil);
    s.sound(h.t, "arm.mill.tap", Spot::At(at), 0.3, 0.8);
    s.returns(rig, q.tool[which], h.t, 0.05, Ease::Line, [0.0; 3]);
    s.open(h, 0.7, 0.12, Ease::Snap);
    s.wait(h, 0.12);
    s.to(h, Spot::At(at + Vec3::new(-0.15, 0.40, 0.05)), 0.32 * quick, Ease::Soft);
    s.open(h, 0.0, 0.2, Ease::Soft);
    h.t
}

/// Fifteen seconds of its own.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let q = Parts::of(rig);
    let mut h = s.hand_at(q.bird, 0.3);
    s.pays(rig, q.cord, 0.0, 0.0, REST, Ease::Line);
    match (i + s.dice.below(2) as u64 * 2) % 5 {
        // ---- it fishes. It holds its bill over one place, and over another, and nothing moves but the water; and then it has been in, and has something
        0 | 3 => {
            let mut at = fishes();
            for _ in 0..2 {
                at = Vec3::new(s.dice.range(-0.75, 1.35), 0.60, s.dice.range(-1.42, -0.85));
                let secs = s.dice.range(1.6, 2.5);
                let way = Way::dir([0.16, -1.0, s.dice.clone().range(-0.15, 0.15)]);
                noses(s, rig, &q, &mut h, at, way, secs, Ease::Stalk, 0.55);
                // (with its head on one side)
                let r = s.dice.range(-40.0, 40.0);
                s.roll(&h, r, 0.7, Ease::Soft);
                let w = s.dice.range(1.0, 2.2);
                s.wait(&mut h, w);
            }
            let bit = q.bit[s.dice.below(4)];
            let y = s.dice.range(0.0, 6.0);
            s.over_from(bit, 0.0, 0.02);
            s.rides(rig, bit, 0.0, 0.0, Spot::At(at.with_y(0.405)), Quat::from_rotation_y(y), Ease::Line, [0.0; 3]);
            s.set(bit, Dof::Size, -1.0);
            s.go(bit, Dof::Size, h.t - 0.8, 0.5, 0.0, Ease::Soft);
            eats(s, rig, &q, &mut h, bit, at);
        }
        // ---- it draws itself up and listens to the rail: is somebody coming?
        1 => {
            let up = Vec3::new(-0.35, 2.25, -1.55);
            let to = Way::To(Spot::at([2.6, 3.4, -2.9]));
            noses(s, rig, &q, &mut h, up, to, 1.8, Ease::Oil, 0.70);
            for _ in 0..3 { let r = s.dice.range(-55.0, 55.0); s.roll(&h, r, 0.35, Ease::Snap); let d = Vec3::new(s.dice.range(-0.12, 0.12), s.dice.range(-0.10, 0.12), 0.0); s.to(&mut h, Spot::At(up + d), 0.4, Ease::Snap); let w = s.dice.range(0.9, 1.8); s.wait(&mut h, w); }
            // (nobody)
            claps(s, &mut h, 3);
        }
        // ---- it draws a strap through its bill from top to bottom, as one sees to a feather
        2 => {
            let (a, k) = (s.dice.int(1, 3) as usize, s.dice.below(2));
            let end = q.end[a][k];
            let (top, foot) = (STRAP[k].2[0], STRAP[k].2[1]);
            let at = Vec3::new(ARCH[a] + STRAP[k].0[0], BAR - top - 0.1, STRAP[k].0[1]);
            let way = Vec3::new(0.05, 0.25, 1.0).normalize();
            noses(s, rig, &q, &mut h, at - way * 0.30, Way::Dir(way), 1.9, Ease::Soft, 0.55);
            s.open(&h, 0.8, 0.3, Ease::Soft);
            s.to(&mut h, Spot::On(end, Vec3::new(0.0, -0.05, 0.0)), 0.45, Ease::Oil);
            s.open(&h, 0.05, 0.15, Ease::Soft);
            let t = h.t;
            let l = leant(STRAP[k].1, 0.0, 15.0);
            for (d, v) in [(Dof::RX, l[0]), (Dof::RZ, l[1])] { s.go(q.strap[a][k], d, t, 2.6, v, Ease::Soft); }
            s.pays(rig, q.cord, t, 3.0, 2.9, Ease::Soft);
            s.to(&mut h, Spot::On(end, Vec3::new(0.0, -foot * 0.94, 0.0)), 3.0, Ease::Oil);
            // (and lets it swing)
            let mut u = h.t;
            for (v, secs) in [(-0.45f32, 0.45f32), (0.25, 0.5), (0.0, 0.6)] { u = s.go(q.strap[a][k], Dof::RX, u, secs, l[0] * v, Ease::Soft); }
            s.go(q.strap[a][k], Dof::RZ, h.t, 0.8, 0.0, Ease::Soft);
            s.open(&h, 0.4, 0.12, Ease::Snap);
            s.wait(&mut h, 0.3);
            s.open(&h, 0.0, 0.2, Ease::Soft);
        }
        // ---- it has nobody to wash. So it takes the brush, and goes over the same place on the same bone as always; it is quite bright there
        _ => {
            takes_up(s, rig, &q, &mut h, 0, 0.9);
            let on = Vec3::new(ARCH[2], 4.62, -1.60);
            let way = Vec3::new(0.10, 0.55, 0.84).normalize();
            noses(s, rig, &q, &mut h, on - way * (REACH + 0.14), Way::Dir(way), 1.5, Ease::Soft, 0.55);
            for n in 0..s.dice.int(4, 7) { let y = if n % 2 == 0 { 0.13 } else { -0.15 }; let secs = s.dice.range(0.30, 0.50); s.to(&mut h, Spot::At(on - way * REACH + Vec3::Y * y), secs, Ease::Soft); s.sound(h.t - 0.1, "arm.mill.brush", Spot::At(on), 0.30, 0.95); }
            // (and looks at what it has done)
            s.to(&mut h, Spot::At(on - way * (REACH + 0.30)), 0.5, Ease::Soft);
            s.wait(&mut h, 0.7);
            puts_back(s, rig, &q, &mut h, 0, 0.9);
        }
    }
    s.pays(rig, q.cord, h.t, 1.6, REST, Ease::Soft);
    s.home(&mut h, 1.6);
}
/// It has seen something. It strikes, and one sees only that it has struck; then the bill goes up, and what was in it goes down.
fn eats(s: &mut Score, rig: &Rig, q: &Parts, h: &mut Hand, bit: Id, at: Vec3) -> f32 {
    let tool = rig.arms[q.bird].tool;
    let at = at.with_y(0.42);
    noses(s, rig, q, h, at + Vec3::new(-0.05, 0.30, -0.04), Way::dir([0.14, -1.0, 0.08]), 0.45, Ease::Stalk, 0.5);
    s.roll(h, 0.0, 0.3, Ease::Soft);
    s.wait(h, 0.22);
    s.open(h, 1.0, 0.09, Ease::Out);
    s.to(h, Spot::At(at + Vec3::Y * 0.01), 0.09, Ease::Hit);
    s.open(h, 0.10, 0.06, Ease::Hit);
    s.sound(h.t, "arm.mill.bite", Spot::At(at), 0.35, 1.5);
    s.fx(h.t, 0.12, Fx::Water, Spot::At(at), [0.0, 1.0, 0.0], 0.6);
    s.rides(rig, bit, h.t, 0.03, Spot::On(tool, Vec3::new(0.0, -BILL + 0.05, 0.02)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
    s.wait(h, 0.12);
    // ---- up with it, and down with it
    let up = Vec3::new(at.x * 0.6 - 0.35, 2.0, -1.45);
    noses(s, rig, q, h, up, Way::dir([0.25, 1.0, -0.25]), 0.7, Ease::Soft, 0.10);
    s.rides(rig, bit, h.t, 0.22, Spot::On(tool, Vec3::new(0.0, -0.20, 0.03)), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
    s.open(h, 0.5, 0.08, Ease::Snap);
    s.go(bit, Dof::Size, h.t + 0.14, 0.12, -1.0, Ease::Soft);
    s.wait(h, 0.10);
    s.open(h, 0.0, 0.08, Ease::Hit);
    gulps(s, q, h.t + 0.05, 1.5);
    s.wait(h, 0.7);
    h.t
}

/// Somebody has come. All of it stops; and what stood there looking into the water draws itself up, and turns its skull to them. It has no eyes in it: so it takes its time.
fn notice(s: &mut Score, rig: &Rig) {
    let q = Parts::of(rig);
    let (near, you) = (Spot::On(q.near, Vec3::ZERO), Way::To(Spot::On(q.you, Vec3::ZERO)));
    s.pays(rig, q.cord, 0.0, 0.0, REST, Ease::Line);
    let mut h = s.hand_at(q.bird, 0.10);
    s.leaves(q.bird, 0.30);
    s.pays(rig, q.cord, 0.1, 0.8, 2.95, Ease::Soft);
    s.point(&h, you, 0.40);
    s.to(&mut h, near.off([-0.10, 0.42, 0.34]), 0.75, Ease::Snap);
    s.wait(&mut h, 0.55);
    // ---- first with the one side of its head, and then with the other; each time a little nearer
    let side = s.dice.sign();
    for n in 0..4 {
        let d = [s.dice.range(-0.18, 0.18), 0.30 - 0.12 * n as f32 + s.dice.range(-0.06, 0.06), 0.30 - 0.09 * n as f32];
        s.roll(&h, side * if n % 2 == 0 { 58.0 } else { -58.0 }, 0.22, Ease::Snap);
        s.to(&mut h, near.off(d), 0.34, Ease::Snap);
        let w = s.dice.range(1.0, 2.1);
        s.wait(&mut h, w);
        if n == 1 { claps(s, &mut h, 2); }
    }
    claps(s, &mut h, 5);
    s.roll(&h, 0.0, 0.5, Ease::Soft);
    s.to(&mut h, near.off([0.0, 0.05, 0.22]), 0.9, Ease::Stalk);
    s.wait(&mut h, 1.6);
    let end = h.t + 1.2;
    s.end(end);
}

// ------------------------------------------------------------------------------------------------ what is done to them

/// Along the way from the gate: straight in, round the corner, and on through the arches.
const IN: f32 = LANE - 1.0 - dock::GATE[2];
const BEND: f32 = FRAC_PI_2;
/// Where the middle of whoever goes by is in the gap behind each of the arches; and before the first.
const REACHED: [f32; 5] = [0.95, 0.15, -0.65, -1.45, -2.24];

/// Somebody on their way through.
struct Trip<'a> {
    rig: &'a Rig,
    j: &'a Job,
    q: Parts,
    c: f32,
    /// how much larger than most they are
    k: f32,
    frame: Id,
    swing: Id,
    cuffs: [Id; 2],
    loops: [Id; 2],
    /// when they hang still again, and how many metres they have come
    t: f32,
    u: f32,
    /// so many degrees they are turned out of the way they go, now and at the end of the next pull: to the gallery, below nought; or right round, so that they do not see it coming
    round: f32,
    rounds: f32,
    /// when they were where
    went: Vec<[f32; 2]>,
    bird: Hand,
    /// is there a face; and is there anybody behind it?
    face: bool,
    wakes: bool,
    /// what they look at, from when on. (It is said in no order, and put in order at the end.)
    looks: Vec<(f32, Spot)>,
    /// a curtain that is rubbed to and fro over them: which, from when, until when
    rubs: Option<(usize, f32, f32)>,
    /// what stands on them just now: which, on which joint, where
    stands: Vec<(Id, J, Vec3)>,
}
/// How it is washed at an arch: how much water, is it warm, does it go into the face.
#[derive(Clone, Copy)]
struct Wet { much: f32, warm: bool, face: bool }
/// A place on them that the brush goes over: which part has to be there for that, on which joint, from where to where. (Arms above and below the elbow, shins, hair: nothing else is its business.)
type Place = (Part, J, P3, P3);
const FRONT: [Place; 7] = [
    (Part::ArmL, J::ShoulderL, [0.0, -0.25, -0.09], [0.0, -0.13, -0.10]),
    (Part::ArmR, J::ShoulderR, [0.0, -0.25, -0.09], [0.0, -0.13, -0.10]),
    (Part::ArmL, J::ElbowL, [0.0, -0.18, -0.08], [0.0, -0.02, -0.09]),
    (Part::ArmR, J::ElbowR, [0.0, -0.18, -0.08], [0.0, -0.02, -0.09]),
    (Part::LegL, J::KneeL, [0.0, -0.03, -0.11], [0.0, -0.24, -0.10]),
    (Part::LegR, J::KneeR, [0.0, -0.03, -0.11], [0.0, -0.24, -0.10]),
    (Part::Head, J::Neck, [0.12, 0.42, -0.13], [-0.12, 0.40, -0.15]),
];
/// Where their face is, from the end of their neck, when they look straight ahead. (Hands go by that: a face looks after the brush, and the brush would run after the face.)
const FACE: P3 = [0.0, 0.242, -0.177];
fn face(p: P3) -> P3 {
    [FACE[0] + p[0], FACE[1] + p[1], FACE[2] + p[2]]
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Parts::of(rig);
    let b = |n: &str| rig.bone(n);
    let has = |p: Part| j.has & p.bit() != 0;
    if j.has == 0 { s.end(1.0); return s.done(); }
    let mut d = Trip {
        rig, j, q, c: j.cruel.clamp(0.0, 1.0), k: (j.tall / 1.65).clamp(0.6, 2.0), frame: b("dock.frame"), swing: b("dock.swing"), cuffs: [b("dock.cuff.l"), b("dock.cuff.r")], loops: [b("dock.loop.l"), b("dock.loop.r")],
        t: 0.0, u: 0.0, round: 0.0, rounds: 0.0, went: vec![], bird: s.hand(q.bird), face: has(Part::Head), wakes: j.awake && has(Part::Head), looks: vec![], rubs: None, stands: vec![],
    };
    d.begins(&mut s);
    match j.option { 0 => d.rinse(&mut s), 1 => d.lye(&mut s), _ => d.polish(&mut s) }
    d.curtains(&mut s);
    // (their eyes, one thing after the other)
    let mut v = std::mem::take(&mut d.looks);
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (t, at) in v { s.sees(0, t.max(0.0), Some(at)); }
    // (they are gone, and what still swings a little swings by itself)
    s.long = d.t + 0.05;
    s.done()
}

impl Trip<'_> {
    // ------------------------------------------------------------- the way through

    /// So many metres from the gate: where that is, and which way one looks who looks where they go.
    fn place(u: f32) -> (Vec3, f32) {
        let g = dock::GATE;
        if u < IN { (Vec3::new(g[0], RAIL, g[2] + u), 180.0) }
        else if u < IN + BEND { let w = u - IN; (Vec3::new(g[0] - 1.0 + w.cos(), RAIL, LANE - 1.0 + w.sin()), 180.0 - w.to_degrees()) }
        else { (Vec3::new(g[0] - 1.0 - (u - IN - BEND), RAIL, LANE), 90.0) }
    }
    /// How far along the way one is who is so far through the arches.
    fn along(x: f32) -> f32 {
        IN + BEND + dock::GATE[0] - 1.0 - x
    }
    fn x(&self, t: f32) -> f32 {
        let k = self.went.partition_point(|w| w[0] <= t);
        if k == 0 { return dock::GATE[0]; }
        let a = self.went[k - 1];
        self.went.get(k).map_or(a[1], |b| a[1] + (b[1] - a[1]) * ((t - a[0]) / (b[0] - a[0]).max(1e-4)))
    }
    /// The first moment after `from` at which they are there.
    fn when(&self, x: f32, from: f32) -> f32 {
        for w in self.went.windows(2) {
            if w[1][0] < from { continue; }
            if (w[0][1] - x) * (w[1][1] - x) <= 0.0 && w[0][1] != w[1][1] { let t = w[0][0] + (x - w[0][1]) / (w[1][1] - w[0][1]) * (w[1][0] - w[0][0]); if t >= from - 1e-3 { return t; } }
        }
        self.t
    }
    /// They are drawn on along the rail to so many metres from the gate, or back.
    fn draws(&mut self, s: &mut Score, to: f32, secs: f32, e: Ease) -> f32 {
        let (t0, from) = (self.t, self.u);
        const N: usize = 14;
        let curve = from.min(to) < IN + BEND;
        for i in 1..=N {
            let u = from + (to - from) * e.at(i as f32 / N as f32);
            let (p, deg) = Trip::place(u);
            let (t, dt) = (t0 + secs * (i - 1) as f32 / N as f32, secs / N as f32);
            let round = self.round + (self.rounds - self.round) * soft(i as f32 / N as f32);
            if curve { for (d, v) in [(Dof::X, p.x), (Dof::Z, p.z - LANE), (Dof::RY, deg + round)] { s.go(self.frame, d, t, dt, v, Ease::Line); } }
            self.went.push([t + dt, p.x]);
        }
        if !curve { s.go(self.frame, Dof::X, t0, secs, Trip::place(to).0.x, e); }
        s.hum(t0, secs, "arm.on.mill.rail", Spot::On(self.frame, Vec3::ZERO), 0.42, 1.0);
        (self.t, self.u, self.round) = (t0 + secs, to, self.rounds);
        self.t
    }
    fn goes(&mut self, s: &mut Score, x: f32, secs: f32, e: Ease) -> f32 {
        self.draws(s, Trip::along(x), secs, e)
    }
    fn waits(&mut self, secs: f32) {
        self.went.push([self.t + secs, self.x(self.t + 1e-3)]);
        self.t += secs;
    }
    /// The frame is turned on its trolley until they look that way: 0 to the gallery, 90 where they go, 180 to the back.
    fn turns(&self, s: &mut Score, t: f32, secs: f32, deg: f32, e: Ease) -> f32 {
        s.go(self.frame, Dof::RY, t, secs, deg, e)
    }
    /// It pulls up short, and they swing.
    fn swings(&self, s: &mut Score, t: f32, deg: f32) {
        let d = deg * s.dice.range(0.75, 1.2);
        let mut t = t - 0.06;
        for (v, secs) in [(1.0f32, 0.34f32), (-0.6, 0.66), (0.34, 0.66), (-0.16, 0.6), (0.0, 0.5)] { t = s.go(self.swing, Dof::RX, t, secs, d * v, Ease::Soft); }
    }
    fn jolts(&self, s: &mut Score, t: f32, deg: f32) {
        self.swings(s, t, deg);
        s.sound(t, "arm.mill.carrier_stop", Spot::On(self.frame, Vec3::ZERO), 0.55, 1.05);
        s.sound(t + 0.05, "arm.mill.chain", Spot::On(self.frame, Vec3::ZERO), 0.35, 1.0);
        s.cue(t, What::Jolt(0.03));
    }

    // ------------------------------------------------------------- how they come, and go

    fn begins(&mut self, s: &mut Score) {
        let q = self.q;
        for b in q.bit.into_iter().chain(q.scale) { s.set(b, Dof::Size, -1.0); }
        for l in q.bar.into_iter().chain([q.coil]) { s.mine_lamp(l); }
        for (i, l) in q.bar.into_iter().enumerate() { s.lamp(l, 0.0, 0.01, 0.42); let v = 0.30 + 0.05 * (i % 2) as f32; s.lamp(l, 0.4, 1.2, v); }
        s.lamp(q.coil, 0.0, 0.01, 0.10);
        s.pays(self.rig, q.cord, 0.0, 0.0, REST, Ease::Line);
        let (p, deg) = Trip::place(0.0);
        for (d, v) in [(Dof::X, p.x), (Dof::Z, p.z - LANE), (Dof::RY, deg)] { s.set(self.frame, d, v); }
        self.went.push([0.0, p.x]);
        let seat = self.rig.at("dock.seat").off([0.0, -(self.j.tall / 1.65 - 1.0) * 0.26, 0.0]);
        s.seat(0, 0.0, 0.0, seat, Quat::IDENTITY, Ease::Line);
        for (i, w) in [J::WristL, J::WristR].into_iter().enumerate() { s.pin(0, w, 0.0, 0.0, Spot::On(self.cuffs[i], Vec3::ZERO), 1.0, Ease::Line); }
        for (i, w) in [J::AnkleL, J::AnkleR].into_iter().enumerate() { s.pin(0, w, 0.0, 0.0, Spot::On(self.loops[i], Vec3::ZERO), 0.7, Ease::Line); }
        s.fight(0, 0.0, 0.1, self.j.fight);
        self.looks.push((0.0, Spot::at([ARCH[0], 3.6, LANE])));
        if !self.j.awake && self.face { s.power(0, 0.0, 0.0, Some(0.0)); for e in 0..2 { s.lid(0, e, 0.0, 0.0, Some(0.25)); } }
    }
    /// From the gate as far as the corner, and there they hang for a moment, with the first of the curtains before them. It breathes upon them.
    fn comes(&mut self, s: &mut Score) {
        let c = self.c;
        let t0 = if s.dice.chance(0.5) { 0.0 } else { s.dice.range(0.2, 0.6) };
        self.went.push([t0, dock::GATE[0]]);
        self.t = t0;
        s.sound(t0, "arm.mill.switch_rail", Spot::at(dock::GATE), 0.6, 1.0);
        let secs = s.dice.range(2.7, 3.6) * (1.0 + 0.25 * c);
        let e = *s.dice.pick(&[Ease::Oil, Ease::Soft, Ease::Notch(3)]);
        // (they are turned a little, so that whoever stands at the rail has something of it)
        self.rounds = -s.dice.range(48.0, 70.0);
        self.draws(s, IN + BEND * 0.66, secs, e);
        self.jolts(s, self.t, 4.0);
        // the first finger lifts, its straps stir, and the light goes on behind it, away from them
        let t = self.t - 0.8;
        s.go(self.q.finger[0], Dof::RX, t, 1.0, 9.0, Ease::Oil);
        for (i, l) in self.q.bar.into_iter().enumerate() { s.lamp(l, t + 0.16 * i as f32, 0.10, 0.75); s.lamp(l, t + 0.5 + 0.16 * i as f32, 0.9, 0.34); }
        s.fx(t + 0.5, 1.3, Fx::Steam, Spot::at([1.55, 3.0, -0.4]), [0.8, 0.12, -0.35], 0.8);
        s.sound(t + 0.4, "arm.mill.breath", Spot::at([1.3, 4.0, -0.7]), 0.6, 0.72);
        s.cue(t + 0.6, What::Dread(0.14 + 0.10 * c));
        if self.wakes { s.say(self.t + 0.1, Voice::Victim, "straps"); }
        let w = 0.5 + s.dice.range(0.2, 0.7) + 1.0 * c;
        self.waits(w);
        s.go(self.q.finger[0], Dof::RX, self.t - 0.3, 0.6, 0.0, Ease::Soft);
    }
    /// Their docket is clipped, and the rail takes them on; not before `after`.
    fn leaves(&mut self, s: &mut Score, after: f32) {
        if self.u < Trip::along(OUT[0]) - 0.01 { let secs = (Trip::along(OUT[0]) - self.u) / 0.40; self.goes(s, OUT[0], secs.max(0.4), Ease::Soft); }
        if after > self.t + 0.5 { let w = after - self.t - 0.5; self.waits(w); }
        let t = self.t + 0.05;
        // (the way the rail goes, whichever way round they have been turned)
        let now = s.now(self.frame, Dof::RY, t);
        let to = 90.0 + ((now - 90.0) / 360.0).round() * 360.0;
        let e = self.turns(s, t, (0.5 + (now - to).abs() / 150.0).min(1.4), to, Ease::Soft).max(t + 0.5);
        s.sound(e - 0.38, "arm.mill.clip", Spot::On(self.frame, Vec3::new(0.0, -0.3, 0.0)), 0.8, 1.0);
        for l in self.q.bar { s.lamp(l, e - 0.6, 0.6, 0.45); }
        self.after(t, Spot::at([-4.4, 3.6, LANE - 0.5]));
        self.t = e;
        // (it lies down again, if there is time)
        if self.bird.t < e - 0.7 {
            let mut h = self.bird;
            let secs = (e - h.t).min(1.4);
            s.pays(self.rig, self.q.cord, h.t, secs, REST, Ease::Soft);
            s.open(&h, 0.4, 0.4, Ease::Soft);
            s.home(&mut h, secs);
        }
        s.deed(e, Deed::Pass(0));
        s.end(e + 0.05);
    }

    // ------------------------------------------------------------- straps

    /// Every curtain gives way to whoever is drawn through it, lies upon them as long as they are in it, and swings back once they are out. This is said last of all, when it is known when they
    /// were where.
    fn curtains(&self, s: &mut Score) {
        let end = self.went.last().map_or(0.0, |w| w[0]);
        for i in 0..5 {
            // which way it is pushed, -1 on, 1 back; and how far, 0 .. 1
            let mut side = 0.0f32;
            let mut was = f32::MAX;
            let mut said = 0.0f32;
            let mut t = 0.0;
            let rubbed = self.rubs.filter(|r| r.0 == i);
            while t < end + 0.05 {
                if let Some(r) = rubbed.filter(|r| t >= r.1 && t < r.2) { self.rubbed(s, i, r.1, r.2, side); t = r.2; said = 0.0; continue; }
                let e = ARCH[i] - self.x(t);
                if side == 0.0 && was != f32::MAX {
                    if was < -0.27 && e >= -0.27 { side = -1.0; } else if was > 0.27 && e <= 0.27 { side = 1.0; }
                }
                if side != 0.0 {
                    let push = soft((-side * e + 0.27) / 0.46);
                    let through = -side * e > 0.33;
                    if through || -side * e < -0.28 {
                        self.lets_fall(s, i, t, side, if through { 1.0 } else { 0.25 });
                        (side, said) = (0.0, 0.0);
                    } else if (push - said).abs() > 0.09 {
                        self.pushes(s, i, t, side * push);
                        said = push;
                    }
                }
                was = e;
                t += 0.045;
            }
        }
    }
    /// How far a strap gives, by where it hangs: along the way and across it, its upper half and its lower.
    const GIVES: [([f32; 2], [f32; 2]); 5] = [([40.0, 9.0], [-16.0, -7.0]), ([20.0, 13.0], [-6.0, -8.0]), ([37.0, -5.0], [-15.0, 4.0]), ([24.0, -8.0], [-8.0, 4.0]), ([11.0, -5.0], [-3.0, 2.0])];
    fn pushes(&self, s: &mut Score, i: usize, t: f32, much: f32) {
        for (k, (up, low)) in Trip::GIVES.into_iter().enumerate() {
            let deg = STRAP[k].1;
            let (a, b) = (leant(deg, up[0] * much, up[1] * much.abs()), leant(deg, low[0] * much, low[1] * much.abs()));
            for (p, l, lag) in [(self.q.strap[i][k], a, 0.0), (self.q.end[i][k], b, 0.07)] { s.go(p, Dof::RX, t + lag, 0.11, l[0], Ease::Line); s.go(p, Dof::RZ, t + lag, 0.11, l[1], Ease::Line); }
        }
    }
    /// To and fro over them, every strap a little after the one before it, on the beat of the house; faster towards the end.
    fn rubbed(&self, s: &mut Score, i: usize, from: f32, until: f32, side: f32) {
        for (k, (up, low)) in Trip::GIVES.into_iter().enumerate() {
            let deg = STRAP[k].1;
            let mut t = from + 0.13 * k as f32;
            let mut n = 0;
            while t < until - 0.3 {
                let secs = BEAT * 0.5 * (1.15 - 0.35 * (t - from) / (until - from));
                let v = if n % 2 == 0 { side } else { -side * 0.75 } * s.dice.range(0.85, 1.1);
                let out = if k < 2 { 1.0 } else { 0.8 };
                let (a, b) = (leant(deg, up[0] * v, up[1] * out), leant(deg, low[0] * v * 1.2, low[1] * out));
                for (d, n) in [(Dof::RX, 0usize), (Dof::RZ, 1)] { s.go(self.q.strap[i][k], d, t, secs, a[n], Ease::Soft); s.go(self.q.end[i][k], d, t + 0.10, secs, b[n], Ease::Soft); }
                if k == 0 { s.sound(t + secs * 0.5, "arm.mill.felt", Spot::at([ARCH[i], 3.7, -0.95]), 0.40, 0.8 + 0.15 * (n % 2) as f32); }
                t += secs;
                n += 1;
            }
        }
    }
    fn lets_fall(&self, s: &mut Score, i: usize, t: f32, side: f32, much: f32) {
        for (k, (up, _)) in Trip::GIVES.into_iter().enumerate() {
            let (deg, w) = (STRAP[k].1, s.dice.range(0.85, 1.2) * much);
            let (mut a, mut b) = (t + 0.02 * k as f32, t + 0.10 + 0.02 * k as f32);
            for (v, secs) in [(-0.62f32, 0.44f32), (0.40, 0.60), (-0.22, 0.62), (0.10, 0.60), (0.0, 0.55)] {
                let (l, m) = (leant(deg, side * up[0] * v * w, up[1] * v * 0.3), leant(deg, side * up[0] * v * w * 0.75, 0.0));
                for (d, n) in [(Dof::RX, 0usize), (Dof::RZ, 1)] { s.go(self.q.strap[i][k], d, a, secs, l[n], Ease::Soft); s.go(self.q.end[i][k], d, b, secs, m[n], Ease::Soft); }
                a += secs;
                b += secs;
            }
        }
        if much > 0.5 { s.sound(t + 0.40, "arm.mill.felt", Spot::at([ARCH[i], 3.4, -0.9]), 0.45, s.dice.clone().range(0.8, 1.1)); }
    }

    // ------------------------------------------------------------- water

    /// An arch does what it is there for, from the one moment to the other: something runs up to it, the finger comes down on them, the beaks find the face, and spit.
    fn wets(&mut self, s: &mut Score, i: usize, t0: f32, t1: f32, w: Wet) {
        let (q, c) = (self.q, self.c);
        let x = ARCH[i];
        let long = (t1 - t0).max(0.4);
        // (the water has to be there when it opens: the great pipe knocks)
        s.rattles(self.rig.cord("main"), (t0 - 1.0).max(0.0), 1.1, 0.012);
        s.sound((t0 - 0.9).max(0.0), "arm.mill.knock", Spot::at([x + 0.4, 0.62, 1.22]), 0.45, 0.6);
        s.lamp(q.bar[i], (t0 - 0.30).max(0.0), 0.12, 1.15);
        s.lamp(q.bar[i], t1 + 0.35, 0.8, 0.34);
        let f = q.finger[i];
        let shut = s.dice.range(-9.0, -6.0);
        let e = *s.dice.pick(&[Ease::Hit, Ease::Snap, Ease::Oil]);
        s.go(f, Dof::RX, (t0 - 0.28).max(0.0), 0.28, shut, e);
        s.go(f, Dof::RX, t1, 0.45, 5.0, Ease::Oil);
        s.go(f, Dof::RX, t1 + 0.45, 0.7, 0.0, Ease::Soft);
        s.sound((t0 - 0.22).max(0.0), "arm.mill.valve", Spot::On(f, Vec3::new(0.0, -0.9, -1.6)), 0.5, 1.0);
        s.sound(t0, "arm.mill.jet", Spot::On(f, Vec3::new(0.0, -0.9, -1.6)), 0.55 + 0.3 * w.much.min(1.2), if w.warm { 0.95 } else { 1.12 });
        for (k, b) in q.beak[i].into_iter().enumerate() {
            let at = if w.face && k == 0 { Spot::limb(J::Neck, [0.0, 0.22, -0.10]) } else { Spot::limb(J::Chest, [0.0, [0.10, -0.12][k], 0.0]) };
            s.heeds(b, (t0 - 0.35).max(0.0), 0.3, Some(at), 80.0, -[34.0, 6.0][k]);
            s.heeds(b, t1 + 0.2, 0.8, None, 80.0, -[34.0, 6.0][k]);
            // (one of the two begins late, or spits and is sorry)
            let late = if s.dice.chance(0.35) { s.dice.range(0.10, 0.45).min(long * 0.4) } else { 0.0 };
            s.fx(t0 + late, long - late, Fx::Water, Spot::On(b, Vec3::new(0.0, 0.0, -0.17)), [0.0, 0.02, -1.0], w.much * 1.25);
        }
        s.fx(t0 + 0.05, long, Fx::Water, Spot::at([x + 0.12, 4.25, 0.50]), [-0.12, -0.30, -1.0], w.much * 1.1);
        s.fx(t0 + 0.05, long, Fx::Water, Spot::at([x - 0.10, 3.30, 0.72]), [0.08, -0.05, -1.0], w.much * 0.9);
        if w.warm { s.fx(t0, long * 0.8, Fx::Steam, Spot::limb(J::Neck, [0.0, 0.38, 0.12]), [0.0, 0.5, 0.1], 0.55 * w.much); s.fx(t0 + 0.2, long, Fx::Steam, Spot::at([x, 0.75, 0.30]), [0.0, 0.5, 0.1], 0.35 * w.much); }
        // ---- it runs off them, and goes on running
        for (j, d) in [(J::AnkleL, 0.0), (J::AnkleR, 0.25), (J::ElbowL, 0.5)] { s.fx(t0 + 0.35 + d, long + 1.3, Fx::Water, Spot::limb(j, [0.0, -0.12, 0.0]), [0.0, -1.0, 0.0], 0.16); }
        s.sound(t1 + 0.12, "arm.mill.slosh", Spot::at([x, 0.4, -0.9]), 0.4, 0.9);
        if !w.warm { s.cue(t0 + 0.05, What::Hurt(0.10 + 0.10 * c)); }
        if w.face { self.flinches(s, t0 + 0.08, long); }
    }
    /// It is in their eyes. They shut them, turn their face away as far as it goes; and look about again when it is over.
    fn flinches(&mut self, s: &mut Score, t: f32, long: f32) {
        if !self.wakes { return; }
        shuts(s, t, long + 0.15, 0.02);
        let away = s.dice.sign();
        self.looks.push((t, Spot::limb(J::Neck, [0.50 * away, 0.02, -0.42])));
        s.lips(0, t, 0.05, Some(0.0));
        s.lips(0, t + long + 0.1, 0.15, Some(0.45));
        s.lips(0, t + long + 0.7, 0.3, Some(0.0));
        s.lips(0, t + long + 1.1, 0.0, None);
        for h in 0..2 { s.fist(0, h, t, 0.12, Some(1.0)); s.fist(0, h, t + long + 0.2, 0.5, Some(0.15)); s.fist(0, h, t + long + 1.2, 0.0, None); }
        s.fight(0, t, 0.1, (self.j.fight + 0.35).min(1.0));
        s.fight(0, t + long + 0.4, 0.5, self.j.fight);
        // (and shake it off: left, right, left)
        let u = t + long + 0.25;
        for n in 0..4 { let d = if n % 2 == 0 { away } else { -away }; self.looks.push((u + 0.15 * n as f32, Spot::limb(J::Neck, [0.42 * d, 0.16, -0.46]))); }
        self.looks.push((u + 0.62, Spot::limb(J::Neck, [0.0, 0.10, -0.60])));
        s.fx(u, 0.5, Fx::Water, Spot::limb(J::Head, [0.0, 0.0, 0.0]), [0.0, 0.3, -0.4], 0.5);
    }
    fn after(&mut self, t: f32, at: Spot) {
        if self.wakes { self.looks.push((t, at)); }
    }
    fn you(&self) -> Spot {
        Spot::On(self.q.you, Vec3::ZERO)
    }
    fn skull(&self) -> Spot {
        Spot::On(self.rig.arms[self.q.bird].tool, Vec3::ZERO)
    }
    fn next(&self, i: usize) -> Spot {
        Spot::at([ARCH[i.min(4)] - 0.2, 3.55, LANE - 1.15])
    }

    // ------------------------------------------------------------- the heron, and what comes off them

    /// It goes along beside them until then, a little way off, with its bill towards their face, as somebody does who walks beside a bier.
    fn follows(&mut self, s: &mut Score, until: f32) {
        while self.bird.t < until - 0.5 {
            let secs = s.dice.range(0.7, 1.2).min(until - self.bird.t).max(0.35);
            let x = self.x(self.bird.t + secs * 0.8);
            let to = Vec3::new((x + s.dice.range(0.25, 0.60)).clamp(-1.5, 1.7), s.dice.range(2.35, 2.85), s.dice.range(-1.95, -1.70));
            let mut h = self.bird;
            noses(s, self.rig, &self.q, &mut h, to, Way::To(Spot::limb(J::Neck, [0.0, 0.2, 0.0])), secs, Ease::Soft, 0.65);
            if s.dice.chance(0.5) { let r = s.dice.range(-50.0, 50.0); s.roll(&h, r, 0.25, Ease::Snap); let w = s.dice.range(0.2, 0.7).min((until - h.t).max(0.0)); s.wait(&mut h, w); }
            self.bird = h;
        }
    }
    /// Something comes off them and goes down with the water. It has been on them for a long time.
    fn comes_off(&mut self, s: &mut Score, what: usize, t: f32) {
        let b = self.q.bit[what];
        let on = [Spot::limb(J::Chest, [0.05, 0.02, -0.17]), Spot::limb(J::Neck, [0.16, 0.34, -0.02]), Spot::limb(J::Chest, [-0.13, -0.08, -0.15]), Spot::limb(J::Chest, [0.10, -0.16, -0.14])][what];
        let turn = Quat::from_rotation_x(FRAC_PI_2);
        s.rides(self.rig, b, (t - 0.55).max(0.0), 0.01, on, turn, Ease::Line, [0.0; 3]);
        s.go(b, Dof::Size, (t - 0.5).max(0.02), 0.25, 0.0, Ease::Soft);
        let x = (self.x(t + 0.9) + s.dice.range(-0.15, 0.15)).clamp(-2.2, 1.6);
        let at = Vec3::new(x, 0.405, s.dice.range(-1.35, -1.05));
        let (y, d) = (s.dice.range(0.0, 360.0f32).to_radians(), s.dice.sign());
        let e = s.rides(self.rig, b, t, 0.45, Spot::At(Vec3::new(x + 0.16 * d, 2.1, -1.1)), Quat::from_rotation_y(y) * Quat::from_rotation_x(0.5), Ease::In, [0.10 * d, 0.0, -0.1]);
        let e = s.rides(self.rig, b, e, 0.40, Spot::At(at), Quat::from_rotation_y(y + 1.4 * d), Ease::Line, [-0.14 * d, 0.0, 0.0]);
        s.sound(e, ["arm.mill.tag", "arm.mill.felt", "arm.mill.felt", "arm.mill.pin"][what], Spot::At(at), 0.4, 1.2);
        self.after(t + 0.35, Spot::limb(J::Neck, [0.06, -0.04, -0.52]));
        // ---- and is eaten
        self.bird.t = self.bird.t.max(e - 0.30);
        let mut h = self.bird;
        eats(s, self.rig, &self.q, &mut h, b, at);
        self.bird = h;
    }

    // ------------------------------------------------------------- three small things that somebody does with a lever

    /// For whoever is civil: it takes the strap that would go over their face in its bill, and holds it out of the way. From the one moment to the other.
    fn holds_aside(&mut self, s: &mut Score, i: usize, from: f32, until: f32) {
        let (a, b) = (self.q.strap[i][0], self.q.end[i][0]);
        let foot = STRAP[0].2[1] * 0.72;
        self.bird.t = self.bird.t.max(from - 1.4).max(0.2);
        let mut h = self.bird;
        let way = Vec3::new(0.10, 0.35, 0.93).normalize();
        noses(s, self.rig, &self.q, &mut h, Vec3::new(ARCH[i], BAR - STRAP[0].2[0] - foot, STRAP[0].0[1]) - way * 0.22, Way::Dir(way), 0.9, Ease::Soft, 0.45);
        s.open(&h, 0.7, 0.2, Ease::Soft);
        s.to(&mut h, Spot::On(b, Vec3::new(0.0, -foot, 0.0)), 0.22, Ease::Soft);
        s.open(&h, 0.03, 0.10, Ease::Hit);
        s.sound(h.t, "arm.mill.clamp", Spot::On(b, Vec3::ZERO), 0.25, 1.5);
        let l = leant(STRAP[0].1, 0.0, 26.0);
        for (d, v) in [(Dof::RX, l[0]), (Dof::RZ, l[1])] { s.go(a, d, h.t, 0.55, v, Ease::Soft); }
        let left = (until - h.t).max(0.5);
        s.to(&mut h, Spot::On(b, Vec3::new(0.0, -foot * 1.01, 0.0)), left, Ease::Line);
        s.open(&h, 0.6, 0.12, Ease::Snap);
        s.wait(&mut h, 0.15);
        s.open(&h, 0.0, 0.2, Ease::Soft);
        self.bird = h;
    }
    /// For whoever is not, or only because it can: it comes before their face with its skull on one side, and then on the other; and claps its bill, once.
    fn looks_into(&mut self, s: &mut Score, t: f32, secs: f32) -> f32 {
        self.bird.t = self.bird.t.max(t);
        let mut h = self.bird;
        let x = self.x(t + 0.8);
        let face = Spot::limb(J::Neck, [0.0, 0.24, -0.18]);
        noses(s, self.rig, &self.q, &mut h, Vec3::new(x + 0.30, 3.05, -1.95), Way::To(face), 0.7, Ease::Soft, 0.55);
        s.pays(self.rig, self.q.cord, h.t, 0.7, 3.8, Ease::Soft);
        let side = s.dice.sign();
        s.roll(&h, 55.0 * side, 0.3, Ease::Snap);
        s.to(&mut h, Spot::limb(J::Neck, [0.10 * side, 0.20, -0.62]), 0.7, Ease::Stalk);
        self.after(h.t - 0.5, self.skull());
        s.cue(h.t - 0.1, What::Dread(0.22 + 0.2 * self.c));
        if self.wakes { s.say(h.t - 0.2, Voice::Victim, "bird"); }
        s.wait(&mut h, secs * 0.45);
        s.roll(&h, -55.0 * side, 0.22, Ease::Snap);
        s.to(&mut h, Spot::limb(J::Neck, [-0.06 * side, 0.22, -0.40]), secs * 0.35, Ease::Stalk);
        if self.wakes { shuts(s, h.t - 0.1, secs * 0.5, 0.04); }
        s.wait(&mut h, secs * 0.45);
        claps(s, &mut h, 1);
        noses(s, self.rig, &self.q, &mut h, Vec3::new(x + 0.4, 2.5, -1.9), Way::To(face), 0.8, Ease::Soft, 0.65);
        self.bird = h;
        h.t - 0.8
    }
    /// So much of its neck it wants for that: to be beside such a joint of theirs, where they hang just then.
    fn wants(&self, j: J, t: f32) -> f32 {
        let seat = RAIL - hanger::SEAT - (self.k - 1.0) * 0.26;
        let y = seat + self.k * match j { J::KneeL | J::KneeR => -0.45, J::Neck => 0.55, _ => 0.70 };
        (Vec3::new(self.x(t) - 0.75, y - 0.1, -1.60).distance(STANDS.into()) * 1.05 + 0.30).min(LONG)
    }
    /// Which way it holds the brush for such a joint: from the side on which it stands; and to the arm on the far side it comes up from below, so that nothing is before their face.
    fn beside(&self, s: &mut Score, j: J) -> Vec3 {
        let x = s.dice.range(0.45, 0.95);
        match j { J::ShoulderR | J::ElbowR => Vec3::new(-0.35 * x, -1.1, 0.75), J::ShoulderL | J::ElbowL => Vec3::new(-x, -0.20, 1.0), _ => Vec3::new(x, 0.25, 1.0) }
    }
    /// A place on them, by how large they are.
    fn on(&self, j: J, p: P3) -> Vec3 {
        let _ = j;
        Vec3::from(p) * self.k
    }
    /// With the brush in its mouth: from one place on them to another, on the same joint, and back again, so many strokes. `way`: which way it is held, in the directions of that joint.
    #[allow(clippy::too_many_arguments)]
    fn brushes(&mut self, s: &mut Score, which: usize, j: J, a: P3, b: P3, way: Vec3, strokes: i32, one: f32) -> f32 {
        let (rig, q) = (self.rig, self.q);
        let mut h = self.bird;
        let d = way.normalize();
        let (a, b) = (self.on(j, a) - d * REACH, self.on(j, b) - d * REACH);
        let long = self.wants(j, h.t);
        s.pays(rig, q.cord, h.t, 0.6, long, Ease::Soft);
        s.point(&h, Way::Body(j, d), 0.45);
        s.to(&mut h, Spot::Limb(j, a - d * 0.20), 0.45 + 0.15 * self.c, Ease::Soft);
        s.to(&mut h, Spot::Limb(j, a), 0.14, Ease::Hit);
        let t = h.t;
        for n in 0..strokes.max(1) { let secs = one * s.dice.range(0.85, 1.2); s.to(&mut h, Spot::Limb(j, if n % 2 == 0 { b } else { a }), secs, Ease::Soft); }
        let last = if strokes % 2 == 1 { b } else { a };
        s.hum(t, h.t - t, "arm.on.mill.brush", Spot::Limb(j, a + d * REACH), 0.55, if which == 0 { 1.0 } else { 0.8 });
        s.to(&mut h, Spot::Limb(j, last - d * 0.16), 0.22, Ease::Out);
        self.bird = h;
        t
    }
    /// Where it has been the paint comes away: it lifts, and curls, and hangs on by an edge.
    fn lifts(&mut self, s: &mut Score, j: J, at: P3, t: f32, large: f32) {
        let Some(b) = self.q.scale.get(self.stands.len()).copied() else { return };
        let at = self.on(j, at) + Vec3::new(0.0, 0.0, -0.004);
        let y = s.dice.range(-0.8, 0.8);
        s.rides(self.rig, b, 0.0, 0.0, Spot::Limb(j, at), Quat::from_rotation_z(y), Ease::Line, [0.0; 3]);
        s.go(b, Dof::Size, t, 0.5, -0.35 + 0.35 * large, Ease::Out);
        s.go(b, Dof::Size, t + 0.7, 3.5, -0.15 + 0.45 * large, Ease::Soft);
        // (it has let go of them on one side)
        let low = at + Vec3::new(0.0, if raised(j) { 0.020 } else { -0.025 }, -0.030) * self.k;
        s.rides(self.rig, b, t + 0.8, 4.5, Spot::Limb(j, low), Quat::from_rotation_z(y * 0.8) * Quat::from_rotation_x(if raised(j) { 0.7 } else { -0.7 }), Ease::Soft, [0.0; 3]);
        s.sound(t + 1.0 + y.abs(), "arm.mill.rustle", Spot::Limb(j, at), 0.18, 0.8);
        self.stands.push((b, j, low));
    }
    /// The water takes it: down over them, and off.
    fn washes_off(&mut self, s: &mut Score, t: f32, secs: f32) {
        let all = std::mem::take(&mut self.stands);
        let n = all.len().max(1) as f32;
        for (i, (b, j, at)) in all.into_iter().enumerate() {
            let t = t + secs * i as f32 / n * s.dice.range(0.7, 1.1);
            let down = if raised(j) { 0.10 } else { -0.16 };
            let e = s.rides(self.rig, b, t, 0.7, Spot::Limb(j, at + Vec3::new(0.0, down, -0.03) * self.k), Quat::from_rotation_z(0.3), Ease::In, [0.0; 3]);
            let x = self.x(e) + s.dice.range(-0.2, 0.2);
            s.rides(self.rig, b, e, 0.55, Spot::At(Vec3::new(x.clamp(-2.2, 1.7), 0.42, s.dice.clone().range(-1.2, -0.5))), Quat::IDENTITY, Ease::In, [0.0; 3]);
            s.go(b, Dof::Size, t + 0.2, 0.9, -0.55, Ease::Soft);
            s.go(b, Dof::Size, e + 0.60, 1.4, -1.0, Ease::Soft);
            s.sound(e + 0.55, "arm.mill.slosh", Spot::at([x, 0.4, -0.9]), 0.2, 1.4);
        }
    }

    // ------------------------------------------------------------- soil off

    fn rinse(&mut self, s: &mut Score) {
        let c = self.c;
        let warm = s.dice.chance(0.95 - 0.85 * c);
        let way = s.dice.weighted(&[1.0, 1.0, 0.45 + 0.6 * c, 0.30 + 1.0 * c]);
        let look = s.dice.weighted(&[1.0, 0.8, 0.55, (1.4 * c - 0.5).max(0.0)]);
        let (what, where_) = (s.dice.below(4), s.dice.int(0, 2) as usize);
        let much = 0.9 + 0.5 * c;
        self.comes(s);
        if look == 3 {
            // ---- they are turned round first: so that they do not see it coming, and hear it
            let e = self.turns(s, self.t, 1.3, Trip::place(self.u).1 + 180.0, Ease::Oil);
            (self.round, self.rounds) = (180.0, 180.0);
            self.after(self.t + 0.5, Spot::at([2.6, 3.8, -2.9]));
            self.waits(e - self.t + 0.3 + 0.6 * c);
        }
        let from = self.t;
        // (kind: it keeps the water out of their face, and the first strap)
        let kind = c < 0.35 && self.wakes && s.dice.chance(0.8);
        match way {
            0 => {
                // ---- through all of it in one pull, evenly, as if somebody were thinking of something else
                let secs = (Trip::along(REACHED[4]) - self.u) / s.dice.range(0.40, 0.56);
                self.goes(s, REACHED[4], secs, Ease::Line);
                if kind { let a = self.when(ARCH[1] + 0.10, from); self.holds_aside(s, 1, a - 0.6, a + 0.9); }
                for i in 0..5 { let (a, b) = (self.when(ARCH[i] + 0.40, from), self.when(ARCH[i] - 0.26, from)); self.wets(s, i, a, b, Wet { much, warm, face: !(kind && i % 2 == 0) }); }
            }
            1 => {
                // ---- from arch to arch, with a jerk; and in every gap one has time to see the next
                for i in 0..5 {
                    let secs = s.dice.range(0.55, 0.90);
                    let e = *s.dice.pick(&[Ease::Hit, Ease::Snap, Ease::Oil]);
                    let t0 = self.t;
                    self.goes(s, REACHED[i], secs, e);
                    self.jolts(s, self.t, 3.5);
                    let hold = s.dice.range(0.35, 0.9) + 0.7 * c * s.dice.f();
                    self.wets(s, i, t0 + 0.12, self.t + hold * 0.7, Wet { much, warm, face: !kind || i == 2 });
                    self.after(self.t + hold + 0.75, if i < 4 { self.next(i + 1) } else { self.you() });
                    self.waits(hold + s.dice.clone().range(0.15, 0.5));
                    if i == 0 && self.wakes { s.say(self.t - 0.3, Voice::Victim, "water"); }
                }
            }
            2 => {
                // ---- through three of them in a rush, and it has forgotten something: back again, behind the ears
                self.goes(s, REACHED[2], s.dice.clone().range(2.0, 2.6), Ease::Oil);
                for i in 0..3 { let (a, b) = (self.when(ARCH[i] + 0.36, from), self.when(ARCH[i] - 0.30, from)); self.wets(s, i, a, b.max(a + 0.5), Wet { much, warm, face: i == 1 || !kind }); }
                self.jolts(s, self.t, 8.0);
                self.after(self.t + 1.0, self.next(3));
                self.waits(0.9 + 0.7 * c);
                if self.wakes { s.say(self.t - 0.2, Voice::Victim, "again"); }
                let (t0, at) = (self.t, self.t);
                self.goes(s, REACHED[0], s.dice.clone().range(1.5, 2.1), Ease::Hit);
                let (a, b) = (self.when(ARCH[2] - 0.25, t0), self.when(ARCH[1] - 0.10, t0));
                self.wets(s, 2, a.max(at + 0.1), a.max(at + 0.1) + 0.6, Wet { much: much * 1.2, warm, face: false });
                self.wets(s, 1, b, b + 0.7, Wet { much: much * 1.2, warm, face: true });
                self.jolts(s, self.t, 5.0);
                self.waits(0.5 + 0.5 * c);
                let from = self.t;
                let secs = (Trip::along(REACHED[4]) - self.u) / 0.80;
                self.goes(s, REACHED[4], secs, Ease::Soft);
                for i in 2..5 { let (a, b) = (self.when(ARCH[i] + 0.36, from), self.when(ARCH[i] - 0.30, from)); if i > 2 || a > self.t { self.wets(s, i, a, b.max(a + 0.5), Wet { much, warm, face: i == 3 }); } }
            }
            _ => {
                // ---- and it stops, with them in it: a strap across their face, and the water on
                let a = s.dice.int(1, 3) as usize;
                let secs = (Trip::along(ARCH[a] - 0.02) - self.u) / 0.62;
                self.goes(s, ARCH[a] - 0.02, secs, Ease::Line);
                for i in 0..a { let (x, y) = (self.when(ARCH[i] + 0.38, from), self.when(ARCH[i] - 0.28, from)); self.wets(s, i, x, y, Wet { much, warm, face: !kind }); }
                let t0 = self.when(ARCH[a] + 0.38, from);
                self.jolts(s, self.t, 6.0);
                s.sound(self.t, "arm.mill.stall", Spot::On(self.frame, Vec3::ZERO), 0.7, 1.0);
                let hold = 1.6 + 2.4 * c + s.dice.range(0.0, 1.0);
                self.goes_dark(s, self.t + 0.5, hold * 0.6);
                self.after(self.t + 0.9, self.you());
                if self.wakes { s.say(self.t + 0.6, Voice::Victim, "stuck"); }
                self.waits(hold);
                // it pulls: once, twice, and they are free
                for n in 0..s.dice.int(1, 3) { let t = self.t; s.go(self.frame, Dof::X, t, 0.12, ARCH[a] - 0.09, Ease::Hit); s.go(self.frame, Dof::X, t + 0.14, 0.2, ARCH[a] - 0.02, Ease::Out); s.sound(t + 0.1, "arm.mill.strain", Spot::On(self.frame, Vec3::ZERO), 0.7, 0.9 + 0.1 * n as f32); s.cue(t + 0.1, What::Hurt(0.12)); self.swings(s, t + 0.2, 3.0); self.waits(0.55); }
                self.wets(s, a, t0, self.t + 0.1, Wet { much: much * 1.1, warm, face: true });
                let from = self.t;
                let secs = (Trip::along(REACHED[4]) - self.u) / 0.72;
                self.goes(s, REACHED[4], secs, Ease::Out);
                for i in a + 1..5 { let (x, y) = (self.when(ARCH[i] + 0.36, from), self.when(ARCH[i] - 0.30, from)); self.wets(s, i, x, y.max(x + 0.45), Wet { much, warm, face: i == a + 1 }); }
            }
        }
        let through = self.t;
        self.jolts(s, through, 3.0);
        // ---- which way they look meanwhile: at whoever stands there; where they go; or they are turned round once, slowly, so that all of them is done
        let b = self.when(1.6, 0.0).max(from);
        match look {
            0 => { let v = s.dice.range(2.0, 30.0); self.turns(s, b, 1.8, v, Ease::Soft); }
            1 => { let v = s.dice.range(54.0, 70.0); self.turns(s, b, 1.2, v, Ease::Soft); let v = s.dice.range(-16.0, 10.0); self.turns(s, self.when(0.1, from), 1.5, v, Ease::Soft); }
            2 => { self.turns(s, b, (through - b).max(3.0), -330.0, Ease::Line); }
            _ => { let t = self.when(-1.1, from); self.turns(s, t, (through - t).max(1.4) + 0.6, 360.0 + 20.0, Ease::Oil); }
        }
        // ---- and what they see: the next one, and whoever stands there and does nothing
        for i in 0..5 { let t = self.when(ARCH[i] + 0.02, from); let at = if i == 4 || s.dice.chance(0.45) { self.you() } else { self.next(i + 1) }; self.after(t, at); }
        // ---- the soil is off them once they are through the fourth, and nobody has seen it go
        let t = self.when(ARCH[3] - 0.02, from);
        s.fx(t - 0.25, 0.9, if warm { Fx::Steam } else { Fx::Water }, Spot::limb(J::Neck, [0.0, 0.38, 0.12]), [0.0, 0.4, -0.5], 1.5);
        s.deed(t, Deed::Clean);
        // ---- what comes off them; and what has been waiting for it
        let off = self.when(ARCH[where_] - 0.10, from);
        self.follows(s, off - 0.4);
        self.comes_off(s, what, off);
        if c > 0.6 && self.bird.t < through - 1.4 && s.dice.chance(0.7) { let t = self.bird.t; self.looks_into(s, t, 1.4 + c); }
        self.follows(s, through - 0.2);
        if s.dice.chance(0.6) { s.say(t + 0.9, Voice::Watcher, "next"); }
        // (whoever is at the lever says something, while nobody can hear it)
        s.say(self.when(ARCH[1], from) + 0.4, Voice::Staff, "water");
        self.dries(s, if c > 0.75 { 0.4 } else { 1.3 });
        self.leaves(s, 0.0);
    }
    /// The light goes; for so long there is only the red in its throat.
    fn goes_dark(&self, s: &mut Score, t: f32, secs: f32) {
        for (i, l) in self.q.bar.into_iter().enumerate() {
            let d = 0.05 * i as f32;
            for (dt, v) in [(0.0, 0.15f32), (0.10, 0.9), (0.18, 0.04)] { s.lamp(l, t + d + dt, 0.03, v); }
            for (dt, v) in [(0.0, 0.8f32), (0.08, 0.05), (0.30, 0.55)] { s.lamp(l, t + d + secs + dt, 0.04, v); }
        }
        s.sound(t, "arm.mill.fuse", Spot::at([0.0, 3.2, 1.4]), 0.5, 1.0);
        s.sound(t + secs, "arm.mill.relay", Spot::at([0.0, 3.2, 1.4]), 0.5, 1.0);
        s.cue(t + 0.2, What::Dread(0.2));
    }
    /// The horn at the end lifts its head, its wires come to a glow, and it breathes on them.
    fn dries(&mut self, s: &mut Score, secs: f32) {
        let (q, t) = (self.q, self.t);
        let hot = secs > 0.8;
        s.go(q.bell, Dof::RY, (t - 0.9).max(0.0), 0.8, -10.0, Ease::Soft);
        s.go(q.bell, Dof::RX, (t - 0.9).max(0.0), 0.8, 4.0, Ease::Soft);
        s.go(q.coils, Dof::Heat, (t - 0.9).max(0.0), 1.1, if hot { 0.75 } else { 0.35 }, Ease::Soft);
        s.lamp(q.coil, (t - 0.7).max(0.0), 0.9, if hot { 1.0 } else { 0.4 });
        s.sound(t - 0.1, "arm.mill.blow", Spot::On(q.bell, Vec3::new(0.0, 0.0, -0.5)), 0.55, 0.8);
        s.hum_to(t, secs + 0.3, "arm.on.mill.fan", Spot::On(q.bell, Vec3::new(0.0, 0.0, -0.5)), [0.6, 0.2], [1.0, 0.7]);
        s.fx(t, secs, Fx::Steam, Spot::limb(J::Neck, [0.0, 0.38, 0.12]), [-0.3, 0.55, -0.55], 0.9);
        s.fx(t + 0.1, secs, Fx::Steam, Spot::limb(J::Head, [0.0, 0.10, 0.0]), [-0.2, 0.8, -0.4], 0.5);
        s.fx(t + 0.1, secs * 0.8, Fx::Water, Spot::limb(J::AnkleR, [0.0, -0.05, 0.0]), [-0.5, 0.1, -0.8], 0.4);
        self.waits(secs + 0.2);
        s.go(q.coils, Dof::Heat, self.t, 1.6, 0.0, Ease::Soft);
        s.lamp(q.coil, self.t, 1.2, 0.10);
        s.go(q.bell, Dof::RY, self.t, 1.2, 0.0, Ease::Soft);
        s.go(q.bell, Dof::RX, self.t, 1.2, 0.0, Ease::Soft);
        self.after(self.t - 0.3, self.you());
        if self.wakes { s.say(self.t - 0.2, Voice::Victim, "clean"); }
    }

    // ------------------------------------------------------------- tar and paint off

    fn lye(&mut self, s: &mut Score) {
        let c = self.c;
        self.comes(s);
        // ---- dry through the first of it. There is no water: one hears it drip somewhere, and that is all
        let g = s.dice.below(2);
        let (at, e) = (REACHED[g] + 0.02, *s.dice.pick(&[Ease::Oil, Ease::Soft, Ease::Notch(3)]));
        let secs = s.dice.range(1.5, 2.1) + 0.8 * g as f32;
        self.goes(s, at, secs, e);
        self.jolts(s, self.t, 3.5);
        for (i, l) in self.q.bar.into_iter().enumerate() { let near = i == g || i == g + 1; s.lamp(l, self.t - 0.6, 0.5, if near { 0.95 } else { 0.07 }); }
        let deg = s.dice.range(-10.0, 18.0);
        let turned = self.turns(s, self.t - 0.2, 1.2, deg, Ease::Oil);
        // ---- it has fetched the brush in the meantime
        self.bird.t = self.bird.t.max(self.t - 3.4).max(0.2);
        let mut h = self.bird;
        let brush = self.q.tool[0];
        let wet = Spot::On(brush, Vec3::new(0.0, -HANDLE, 0.0));
        takes_up(s, self.rig, &self.q, &mut h, 0, 0.95);
        s.fx(h.t - 0.3, 1.6, Fx::Oil, wet, [0.0, -1.0, 0.0], 0.10);
        self.bird = h;
        self.after(h.t - 0.6, wet);
        if self.wakes { s.say(h.t - 0.2, Voice::Victim, "smell"); }
        s.say(turned, Voice::Staff, "lye");
        // ---- from the feet up, from the crown down, or as it comes; the face is a thing by itself
        let mut v: Vec<Place> = FRONT.into_iter().filter(|p| self.j.has & p.0.bit() != 0).collect();
        match s.dice.below(3) { 0 => v.sort_by_key(|p| std::cmp::Reverse(rank(p.1))), 1 => v.sort_by_key(|p| rank(p.1)), _ => s.dice.shuffle(&mut v) }
        v.truncate(4 + (3.4 * c) as usize + s.dice.below(2));
        let first = s.dice.chance(0.6 - 0.5 * c);
        if first && self.face { self.lye_in_the_face(s, wet); }
        for (n, (_, j, a, b)) in v.into_iter().enumerate() {
            let one = (0.55 + 0.45 * c) * s.dice.range(0.85, 1.15);
            let strokes = if s.dice.chance(0.25 + 0.3 * c) { 3 } else { 1 };
            let (a, b) = if s.dice.chance(0.35) { (b, a) } else { (a, b) };
            let way = self.beside(s, j);
            let t = self.brushes(s, 0, j, a, b, way, strokes, one);
            let mid = [0, 1, 2].map(|i| a[i] * 0.45 + b[i] * 0.55);
            self.lifts(s, j, mid, t + one * 0.7, if raised(j) { s.dice.clone().range(0.1, 0.45) } else { s.dice.clone().range(0.4, 0.9) });
            s.fx(t, one * strokes as f32, Fx::Oil, wet, [0.0, -1.0, -0.2], 0.16);
            s.fx(t + one, 2.2, Fx::Steam, Spot::Limb(j, self.on(j, mid)), [0.0, 0.8, -0.4], 0.14);
            s.cue(t + 0.1, What::Hurt(0.05 + 0.05 * c));
            // (whatever is done further down they would have to look down their own front for)
            if n == 0 { let at = if rank(j) == 0 { Spot::limb(J::Neck, [0.10, -0.06, -0.60]) } else { wet }; self.after(t, at); }
            if self.wakes {
                for h in 0..2 { s.fist(0, h, t, 0.15, Some(0.9)); s.fist(0, h, t + one + 0.3, 0.4, Some(0.2)); }
                // ---- they try to get away from it: it waits until that is over, and begins there again
                if n > 0 && s.dice.chance(0.10 + 0.40 * self.j.fight) { self.wrenches(s); }
            }
        }
        if !first && self.face { self.lye_in_the_face(s, wet); }
        let done = self.bird.t;
        self.waits((done - self.t).max(0.0));
        // ---- it has to work in. It is so quiet that one hears it
        let long = 2.6 + 4.6 * c + s.dice.range(0.0, 1.4);
        let t0 = self.t;
        for (b, j, at) in self.stands.clone() { let t = t0 + s.dice.range(0.0, long * 0.6); s.fx(t, long * 0.5, Fx::Steam, Spot::Limb(j, at), [0.0, 0.7, -0.3], 0.12); let _ = b; }
        s.sound(t0 + 0.4, "arm.mill.hush", Spot::limb(J::Chest, [0.0; 3]), 0.5, 1.3);
        let mut u = t0 + 0.5;
        while u < t0 + long - 0.6 { s.cue(u, What::Hurt(0.06 + 0.06 * c)); u += s.dice.range(0.9, 1.6); }
        if self.wakes {
            s.say(t0 + 0.7, Voice::Victim, "stings");
            // (they try to wipe their eyes on their own arm, and it is too far off by the width of a hand)
            let side = s.dice.chance(0.5);
            let arm = if side { J::ShoulderL } else { J::ShoulderR };
            for n in 0..3 { let t = t0 + long * (0.15 + 0.17 * n as f32); self.after(t, Spot::limb(arm, [0.0, -0.10, 0.0])); self.after(t + 0.40, Spot::limb(J::Neck, [if side { -0.35 } else { 0.35 }, 0.25, -0.40])); }
            shuts(s, t0 + long * 0.12, long * 0.55, 0.10);
            let (you, next) = (self.you(), self.next(g + 1));
            self.after(t0 + long * 0.66, you);
            self.after(t0 + long * 0.86, next);
            s.say(t0 + long * 0.70, Voice::Victim, "wait");
        }
        // meanwhile it stands by with the brush, as one stands by with a towel; and tastes what runs off them
        let mut h = self.bird;
        let x = self.x(t0);
        let side = s.dice.sign();
        noses(s, self.rig, &self.q, &mut h, Vec3::new((x + 0.95 * side).clamp(-1.5, 1.7), 2.45, -1.85), Way::dir([-0.20 * side, 1.0, 0.10]), 1.1, Ease::Soft, 0.65);
        for _ in 0..2 { let d = [s.dice.range(-0.10, 0.10), s.dice.range(-0.10, 0.12), s.dice.range(-0.08, 0.08)]; let w = (long - 1.4).max(0.8) * 0.5; let to = s.told(&h).off(d); s.to(&mut h, to, w, Ease::Soft); }
        self.bird = h;
        self.waits(long);
        // ---- and now there is water. They have been told so; it is quite true
        let from = self.t;
        let warm = c < 0.7;
        for l in self.q.bar { s.lamp(l, from, 0.3, 0.34); }
        let secs = (Trip::along(REACHED[3]) - self.u) / s.dice.range(0.55, 0.75);
        self.goes(s, REACHED[3], secs, Ease::Soft);
        for i in g + 1..4 { let (a, b) = (self.when(ARCH[i] + 0.40, from), self.when(ARCH[i] - 0.30, from)); self.wets(s, i, a, b.max(a + 0.6), Wet { much: 1.35, warm, face: i == g + 1 || c > 0.5 }); }
        let t = self.when(ARCH[g + 1] + 0.25, from);
        let gone = self.when(ARCH[3] - 0.10, from);
        self.washes_off(s, t, (gone - t - 0.6).max(0.4));
        s.fx(gone - 0.45, 1.0, if warm { Fx::Steam } else { Fx::Water }, Spot::limb(J::Neck, [0.0, 0.38, 0.12]), [0.0, 0.4, -0.5], 1.6);
        s.deed(gone - 0.1, Deed::Clean);
        s.say(gone + 0.8, Voice::Watcher, "next");
        self.jolts(s, self.t, 3.0);
        self.the_number(s);
        // ---- the brush is put back; and they go through the last of it, and are dried a little
        let mut h = self.bird;
        let back = puts_back(s, self.rig, &self.q, &mut h, 0, 0.95);
        self.bird = h;
        let from = self.t;
        self.goes(s, REACHED[4], 1.3, Ease::Soft);
        let a = self.when(ARCH[4] + 0.30, from);
        self.wets(s, 4, a, a + 0.8, Wet { much: 1.0, warm, face: false });
        self.dries(s, 0.7);
        self.leaves(s, back);
    }
    /// The brush goes over the face. Whoever is civil has it wait until their eyes are shut; and whoever is not has it wait until they have opened them again.
    fn lye_in_the_face(&mut self, s: &mut Score, wet: Spot) {
        let c = self.c;
        let d = Vec3::new(s.dice.range(0.55, 0.85), 0.22, 0.90).normalize();
        let mut h = self.bird;
        let long = self.wants(J::Neck, h.t);
        s.pays(self.rig, self.q.cord, h.t, 0.6, long, Ease::Soft);
        s.point(&h, Way::Body(J::Neck, d), 0.5);
        s.to(&mut h, Spot::Limb(J::Neck, self.on(J::Neck, face([0.0, 0.05, -0.03])) - d * (REACH + 0.17)), 0.7, Ease::Stalk);
        self.after(h.t - 0.3, wet);
        let hold = if c < 0.35 { 0.5 } else { 0.4 + 1.5 * c };
        s.cue(h.t + 0.1, What::Dread(0.15 + 0.2 * c));
        if self.wakes { s.say(h.t + 0.1, Voice::Victim, "eyes"); }
        s.wait(&mut h, hold);
        self.bird = h;
        if self.wakes {
            if c < 0.35 { shuts(s, h.t - 0.45, 2.6, 0.02); } else { shuts(s, h.t - hold * 0.8, hold * 0.35, 0.05); shuts(s, h.t + 0.28, 2.2 + c, 0.02); }
        }
        let one = 0.42 + 0.35 * c;
        let t = self.brushes(s, 0, J::Neck, face([-0.10, 0.045, -0.03]), face([0.10, 0.045, -0.03]), d, if c > 0.5 { 3 } else { 1 }, one);
        self.after(t - 0.2, Spot::limb(J::Neck, [0.0, 0.14, -0.70]));
        s.fx(t + 0.2, 1.6, Fx::Water, Spot::limb(J::Neck, [0.0, 0.10, -0.24]), [0.0, -1.0, -0.2], 0.10);
        s.cue(t + 0.2, What::Hurt(0.12 + 0.15 * c));
        s.fight(0, t, 0.1, (self.j.fight + 0.4).min(1.0));
        s.fight(0, t + 1.8, 0.6, self.j.fight);
        if self.wakes { s.lips(0, t, 0.05, Some(0.0)); s.lips(0, t + 2.4, 0.2, Some(0.5)); s.lips(0, t + 3.2, 0.3, Some(0.0)); s.lips(0, t + 3.6, 0.0, None); }
    }
    /// They throw all of their weight into the hanger: it swings out with them, and the brush goes past. It is not cross about it. It waits until they hang still.
    fn wrenches(&mut self, s: &mut Score) {
        let t = self.bird.t;
        s.fight(0, t - 0.05, 0.10, 1.0);
        s.fight(0, t + 0.7, 0.7, self.j.fight);
        self.swings(s, t + 0.16, 13.0);
        s.sound(t + 0.10, "arm.mill.chain", Spot::On(self.frame, Vec3::ZERO), 0.8, 1.1);
        s.sound(t + 0.18, "arm.mill.strain", Spot::On(self.frame, Vec3::ZERO), 0.5, 0.9);
        let mut h = self.bird;
        h.t = t + 0.13;
        let was = s.told(&h);
        s.to(&mut h, was.off([0.34, -0.10, -0.38]), 0.18, Ease::Out);
        let w = 1.3 + 0.9 * self.c;
        s.wait(&mut h, w);
        self.bird = h;
    }
    /// The number that was put on them upstairs. It goes over that, and over it again, and harder; and looks, and it is still there.
    fn the_number(&mut self, s: &mut Score) {
        let c = self.c;
        let t0 = self.t;
        let back = 180.0 + s.dice.range(-22.0, 22.0);
        let e = self.turns(s, t0, 1.0, back, Ease::Oil);
        for (i, l) in self.q.bar.into_iter().enumerate() { s.lamp(l, t0 + 0.3, 0.3, if i >= 3 { 1.0 } else { 0.10 }); }
        self.bird.t = self.bird.t.max(e - 0.9);
        let d = Vec3::new(0.10, 0.45, -0.9);
        let (a, b) = ([-0.05, -0.06, 0.13], [0.06, -0.05, 0.13]);
        self.brushes(s, 0, J::Neck, a, b, d, 4 + (3.0 * c) as i32, 0.24);
        // (it draws back and has a look)
        let mut h = self.bird;
        s.wait(&mut h, 0.5 + 0.4 * c);
        self.bird = h;
        if c > 0.2 || s.dice.chance(0.5) { self.brushes(s, 0, J::Neck, b, a, d, 3 + (4.0 * c) as i32, 0.17); s.cue(self.bird.t - 0.6, What::Hurt(0.10 + 0.15 * c)); }
        s.say(self.bird.t - 0.4, Voice::Staff, "number");
        if self.wakes { s.say(self.bird.t + 0.5, Voice::Victim, "number"); }
        let end = self.bird.t + 0.3;
        self.waits((end - self.t).max(0.0));
        for l in self.q.bar { s.lamp(l, self.t, 0.4, 0.34); }
        let v = s.dice.range(20.0, 50.0);
        self.turns(s, self.t, 1.2, v, Ease::Soft);
        let you = self.you();
        self.after(self.t + 0.8, you);
    }

    // ------------------------------------------------------------- for whoever is sold whole

    fn polish(&mut self, s: &mut Score) {
        let c = self.c;
        self.comes(s);
        // ---- warm water, and hardly any of it; the first straps are drawn aside
        let from = self.t;
        let secs = s.dice.range(2.1, 2.8);
        self.goes(s, ARCH[2] - 0.02, secs, Ease::Oil);
        for i in 0..2 { let (a, b) = (self.when(ARCH[i] + 0.38, from), self.when(ARCH[i] - 0.28, from)); self.wets(s, i, a, b.max(a + 0.5), Wet { much: 0.75, warm: true, face: c > 0.6 && i == 1 }); }
        s.go(self.swing, Dof::RX, self.t, 0.5, 0.0, Ease::Soft);
        for (i, l) in self.q.bar.into_iter().enumerate() { s.lamp(l, self.t - 0.4 + 0.12 * i as f32, 0.4, 0.70); }
        // ---- the third curtain goes to and fro over them, and they are turned round in it, once and a little more
        let long = 5.2 + s.dice.range(0.0, 1.6) + 1.2 * c;
        let t0 = self.t;
        self.rubs = Some((2, t0 + 0.05, t0 + long));
        let d = s.dice.sign();
        let end = if d > 0.0 { 360.0 } else { 0.0 } + s.dice.range(-6.0, 14.0);
        let e = self.turns(s, t0, long * 0.92, end, *s.dice.clone().pick(&[Ease::Line, Ease::Oil]));
        s.hum(t0, long, "arm.on.mill.brush", Spot::limb(J::Chest, [0.0; 3]), 0.5, 0.75);
        for n in 0..(long / BEAT) as i32 { let t = t0 + BEAT * n as f32; s.go(self.q.finger[2], Dof::RX, t, BEAT * 0.5, -8.0, Ease::Soft); s.go(self.q.finger[2], Dof::RX, t + BEAT * 0.5, BEAT * 0.5, -3.0, Ease::Soft); }
        s.go(self.q.finger[2], Dof::RX, t0 + long, 0.8, 0.0, Ease::Soft);
        s.fx(t0, long, Fx::Steam, Spot::at([ARCH[2], 0.75, 0.30]), [0.0, 0.6, 0.1], 0.35);
        let _ = e;
        if self.wakes {
            s.say(t0 + 1.2, Voice::Victim, "warm");
            // (first they hold themselves stiffly; then no longer)
            for h in 0..2 { s.fist(0, h, t0, 0.3, Some(0.9)); s.fist(0, h, t0 + long * 0.45, 1.5, Some(0.10)); s.fist(0, h, t0 + long + 3.0, 0.5, None); }
            s.fight(0, t0 + long * 0.35, 1.5, self.j.fight * if c < 0.6 { 0.25 } else { 0.9 });
            for e in 0..2 { s.lid(0, e, t0 + 0.2, 0.0, Some(1.0)); s.lid(0, e, t0 + 0.21, 0.1, Some(0.05)); s.lid(0, e, t0 + long * 0.40, 0.8, Some(if c < 0.6 { 0.42 } else { 0.10 })); s.lid(0, e, t0 + long, 0.4, Some(1.0)); s.lid(0, e, t0 + long + 0.6, 0.0, None); }
            self.looks.push((t0 + 0.1, Spot::limb(J::Neck, [0.0, 0.05, -0.6])));
        }
        self.waits(long);
        // ---- on into the gap. It has the wool by now, with wax on it
        self.bird.t = self.bird.t.max(t0 + 0.4);
        let mut h = self.bird;
        takes_up(s, self.rig, &self.q, &mut h, 1, 1.0);
        noses(s, self.rig, &self.q, &mut h, Vec3::new(REACHED[2] + 0.75, 1.9, -1.75), Way::dir([-0.2, 1.0, 0.2]), 1.2, Ease::Soft, 0.65);
        self.bird = h;
        self.goes(s, REACHED[2], 0.9, Ease::Oil);
        self.jolts(s, self.t, 2.0);
        for (i, l) in self.q.bar.into_iter().enumerate() { s.lamp(l, self.t + 0.10 * i as f32, 0.10, 1.05); s.sound(self.t + 0.10 * i as f32, "arm.mill.relay", Spot::at([GAP[i], 3.2, 1.4]), 0.25, 1.2 + 0.05 * i as f32); }
        s.say(self.t + 0.4, Voice::Staff, "polish");
        let mut v: Vec<Place> = FRONT.into_iter().filter(|p| self.j.has & p.0.bit() != 0 && p.1 != J::Neck).collect();
        s.dice.shuffle(&mut v);
        v.truncate(3 + (1.6 * c) as usize);
        self.bird.t = self.bird.t.max(self.t - 0.3);
        let wool = Spot::On(self.q.tool[1], Vec3::new(0.0, -HANDLE, 0.0));
        self.after(self.bird.t + 0.3, wool);
        for (_, j, a, b) in v {
            let way = self.beside(s, j);
            let (m, one) = ([0, 1, 2].map(|i| (a[i] + b[i]) * 0.5), 0.26 + 0.10 * (1.0 - c));
            self.circles(s, j, [m[0], m[1], m[2] - 0.02], way, 2 + s.dice.clone().below(2) as i32, one);
        }
        // ---- the cheek. For whoever has been handled with tongs for two days that is the worst of it
        if self.face {
            let side = -1.0f32;
            let t = self.bird.t + 0.5;
            self.circles(s, J::Neck, face([0.105 * side, -0.05, -0.02]), Vec3::new(0.70, 0.20, 0.80), 3, 0.34);
            if self.wakes {
                self.looks.push((t, Spot::limb(J::Neck, [0.18 * side, 0.12, -0.60])));
                for e in 0..2 { s.lid(0, e, t, 0.0, Some(1.0)); s.lid(0, e, t + 0.05, 0.7, Some(0.30)); s.lid(0, e, self.bird.t + 0.1, 0.3, Some(1.0)); s.lid(0, e, self.bird.t + 0.5, 0.0, None); }
                s.say(self.bird.t - 0.3, Voice::Victim, "shine");
            }
            // the chin is lifted a little, so that the light falls on it; and a lock is laid straight
            let up = Vec3::new(0.35, 0.86, 0.40);
            let t = self.bird.t;
            self.brushes(s, 1, J::Neck, face([0.0, -0.21, 0.0]), face([0.0, -0.175, 0.0]), up, 1, 0.6);
            self.looks.push((t + 0.55, Spot::limb(J::Neck, [0.0, 0.50, -0.62])));
            self.brushes(s, 1, J::Neck, [0.15 * side, 0.37, -0.14], [0.13 * side, 0.27, -0.17], Vec3::new(0.7, 0.2, 0.8), 1, 0.5);
            let you = self.you();
            self.after(self.bird.t - 0.2, you);
        }
        let done = self.bird.t;
        self.waits((done - self.t).max(0.0) + 0.2);
        // ---- it is put away; and they go before the horn, that breathes on them until they shine
        let mut h = self.bird;
        let back = puts_back(s, self.rig, &self.q, &mut h, 1, 1.0);
        self.bird = h;
        let from = self.t;
        self.goes(s, REACHED[4], s.dice.clone().range(2.2, 2.8), Ease::Soft);
        let t = self.when(ARCH[4], from);
        let burnt = s.dice.chance(0.22 + 0.3 * c);
        self.turns(s, t - 0.2, 1.2, end + if c > 0.6 { 150.0 } else { 32.0 }, Ease::Oil);
        let hot = 1.6 + 0.8 * c;
        let t0 = self.t;
        self.dries(s, hot);
        s.fx(t0 + 0.2, hot, Fx::Steam, Spot::limb(J::Neck, [0.0, 0.38, 0.12]), [0.2, 0.4, -0.6], 1.5);
        s.deed(t0 + hot * 0.6, Deed::Better);
        if burnt {
            // (too long in one place. It is put out)
            let side = if s.dice.chance(0.5) { J::ShoulderL } else { J::ShoulderR };
            let t = t0 + hot * 0.75;
            s.fx(t, 1.6, Fx::Smoke, Spot::limb(side, [0.0, 0.02, 0.02]), [0.0, 1.0, 0.0], 0.7);
            s.cue(t, What::Hurt(0.25));
            s.sound(t, "arm.mill.hiss", Spot::limb(side, [0.0; 3]), 0.5, 1.2);
            self.wets(s, 4, t + 0.8, t + 1.4, Wet { much: 1.3, warm: false, face: false });
            s.sound(t + 0.85, "arm.mill.quench", Spot::limb(side, [0.0; 3]), 0.6, 1.1);
            self.waits(1.3);
        }
        // ---- they are turned to the gallery, and hang quite still, as in a window. Nobody comes
        let e = self.turns(s, self.t, 1.0, end - 4.0, Ease::Soft);
        s.fight(0, self.t, 0.6, self.j.fight * 0.3);
        let you = self.you();
        self.after(self.t + 0.3, you);
        for l in self.q.bar { s.lamp(l, self.t, 0.5, 1.1); }
        let w = 1.3 + 0.9 * c;
        self.waits(e - self.t + w);
        if self.wakes { s.say(self.t - w * 0.7, Voice::Victim, "who"); }
        s.say(self.t - 0.3, Voice::Staff, "sold");
        self.leaves(s, back);
    }
    /// The wool goes round and round in one place.
    fn circles(&mut self, s: &mut Score, j: J, at: P3, way: Vec3, rounds: i32, one: f32) {
        let mut h = self.bird;
        let d = way.normalize();
        let (x, y, _) = crate::kit::across(d);
        let m = self.on(j, at) - d * REACH;
        let long = self.wants(j, h.t);
        s.pays(self.rig, self.q.cord, h.t, 0.6, long, Ease::Soft);
        s.point(&h, Way::Body(j, d), 0.45);
        s.to(&mut h, Spot::Limb(j, m - d * 0.18), 0.5, Ease::Soft);
        let t = h.t;
        for n in 0..rounds * 3 { let a = n as f32 / 3.0 * TAU; s.to(&mut h, Spot::Limb(j, m + (x * a.cos() + y * a.sin()) * 0.045), one, Ease::Line); }
        s.hum(t, h.t - t, "arm.on.mill.brush", Spot::Limb(j, m + d * REACH), 0.4, 0.75);
        s.to(&mut h, Spot::Limb(j, m - d * 0.15), 0.25, Ease::Out);
        self.bird = h;
    }
}
/// Their arms are up: what is on them runs down towards the shoulder, that is up along the joint.
fn raised(j: J) -> bool {
    matches!(j, J::ShoulderL | J::ShoulderR | J::ElbowL | J::ElbowR)
}
/// How far up somebody that is.
fn rank(j: J) -> u8 {
    match j { J::KneeL | J::KneeR => 0, J::ShoulderL | J::ShoulderR => 1, J::ElbowL | J::ElbowR => 2, _ => 3 }
}
/// Their eyes are shut, so far; and open again after so long, with a blink.
fn shuts(s: &mut Score, t: f32, long: f32, to: f32) {
    for e in 0..2 {
        s.lid(0, e, t, 0.0, Some(1.0));
        s.lid(0, e, t + 0.01, 0.07, Some(to));
        s.lid(0, e, t + long, 0.30, Some(0.75));
        s.lid(0, e, t + long + 0.45, 0.07, Some(0.08));
        s.lid(0, e, t + long + 0.58, 0.14, Some(1.0));
        s.lid(0, e, t + long + 0.80, 0.0, None);
    }
}
