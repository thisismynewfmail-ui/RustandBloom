//! A harp with nobody at it. Its strings go over somebody's head and end in needles; beside their eyes a strip of paper runs out, with writing on it, over a table of light and into a small
//! fire. (-21; runs it: head)
//!
//! What they have seen is drawn out of them line by line, and they read it themselves as it goes past. On a lit glass behind one sees, not quite sharp, what it was. A moment later they do
//! not know what they have been reading.
//!
//! `in`, `out.0`: the ring of cups, by the round table; `out.1`: a reel, for the Store; `stool.0` .. `stool.2`: for those who come to look (on Tuesdays there are weddings). `neck.0`: the
//! Reader, at the top of the pillar, like the figure on a ship.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::Feeling;
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::{shine, Rgba, Stuff, Tile, Weave};
use crate::phrases::Hands;
use crate::rig::{Join, Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Mat3, Quat};

pub const MAKE: Make = Make {
    id: "wipe",
    name: "the comb",
    sort: Sort::Station,
    room: [4.6, 4.0, 4.8],
    options: &[
        Choice { id: "days", name: "What it has seen here", about: "The last days. By rule.", takes: takes::HEAD },
        Choice { id: "name", name: "One person", about: "Cut out wherever they come.", takes: takes::HEAD },
        Choice { id: "trade", name: "All but the work", about: "It keeps what the hands knew. There are no hands.", takes: takes::HEAD },
        Choice { id: "all", name: "Down to the name", about: "Backwards, from today. The last line is what they were called first.", takes: takes::HEAD },
        Choice { id: "show", name: "A showing", about: "Nothing is burnt. Tuesdays are weddings.", takes: takes::HEAD },
        Choice { id: "back", name: "Wound back", about: "A reel that somebody has kept.", takes: takes::HEAD },
    ],
    build,
    habit,
    score,
    view: [2.05, 14.0, 4.0, 7.6],
};
pub const LINES: &[Line] = &[
    // ---- the Reader. It has read everybody, and can no longer say which of it is its own
    Line { who: Voice::Head, about: "hello", temper: Temper::Any, text: "I know you. No. It was somebody who knew you." },
    Line { who: Voice::Head, about: "hello", temper: Temper::Any, text: "Good evening. We have met. You would not remember." },
    Line { who: Voice::Head, about: "hello", temper: Temper::Fond, text: "There you are. I have read so much about you." },
    Line { who: Voice::Head, about: "hello", temper: Temper::Exact, text: "Chin up. It goes past on your left. You need not follow it, but you will." },
    Line { who: Voice::Head, about: "hello", temper: Temper::Sour, text: "Another one. They all think that there is nothing in it." },
    Line { who: Voice::Head, about: "hello", temper: Temper::Soft, text: "It does not hurt. It is only that it is gone, afterwards." },
    Line { who: Voice::Head, about: "hello", temper: Temper::Keen, text: "Oh, a thick one! Look how much there is!" },
    Line { who: Voice::Head, about: "bends", temper: Temper::Any, text: "That one is crooked. It takes whatever lies beside it as well." },
    Line { who: Voice::Head, about: "bends", temper: Temper::Sour, text: "Bent. There goes a week that nobody asked for." },
    Line { who: Voice::Head, about: "shut", temper: Temper::Any, text: "You may shut your eyes. Nobody has to read it." },
    Line { who: Voice::Head, about: "shut", temper: Temper::Soft, text: "Shut them. I will read it for you, and I will read it once." },
    Line { who: Voice::Head, about: "reads", temper: Temper::Any, text: "\"And then we had the window open all night.\" That is a good one." },
    Line { who: Voice::Head, about: "reads", temper: Temper::Any, text: "\"Do not tell her that I said so.\" Well. I shall not." },
    Line { who: Voice::Head, about: "reads", temper: Temper::Fond, text: "This one laughed until it had to sit down. I shall miss that, for a minute." },
    Line { who: Voice::Head, about: "reads", temper: Temper::Exact, text: "Tuesday, rain, nothing. Wednesday, rain, nothing. Thursday." },
    Line { who: Voice::Head, about: "reads", temper: Temper::Sour, text: "It is always a kitchen. A whole life, and what they keep is the kitchen." },
    Line { who: Voice::Head, about: "reads", temper: Temper::Soft, text: "I would rather not read that one out." },
    Line { who: Voice::Head, about: "reads", temper: Temper::Keen, text: "A wedding! No. The other thing. They are the same from behind." },
    Line { who: Voice::Head, about: "pocket", temper: Temper::Any, text: "That one was too short to burn." },
    Line { who: Voice::Head, about: "pocket", temper: Temper::Fond, text: "I only want to know how it goes on." },
    Line { who: Voice::Head, about: "out", temper: Temper::Any, text: "It has gone out. One moment. Look at it as long as you like." },
    Line { who: Voice::Head, about: "out", temper: Temper::Exact, text: "No fire. Everything stays where it is." },
    Line { who: Voice::Head, about: "out", temper: Temper::Soft, text: "It has gone out. I am in no hurry. Are you?" },
    Line { who: Voice::Head, about: "done", temper: Temper::Any, text: "What have you just been reading? There. One can tell by that." },
    Line { who: Voice::Head, about: "done", temper: Temper::Fond, text: "All gone. You look so rested." },
    Line { who: Voice::Head, about: "done", temper: Temper::Exact, text: "Out, and burnt. Next, please." },
    Line { who: Voice::Head, about: "done", temper: Temper::Sour, text: "Do not ask me what it was. I have it now." },
    Line { who: Voice::Head, about: "done", temper: Temper::Soft, text: "I keep it for you. I cannot help it, I keep all of it." },
    Line { who: Voice::Head, about: "done", temper: Temper::Keen, text: "Clean! You could be anybody!" },
    // ---- one person
    Line { who: Voice::Head, about: "who", temper: Temper::Any, text: "Who is it that you think of?" },
    Line { who: Voice::Head, about: "who", temper: Temper::Fond, text: "Who is it? There is always somebody." },
    Line { who: Voice::Head, about: "who", temper: Temper::Exact, text: "Who? You need not say. It was written down next door." },
    Line { who: Voice::Head, about: "who", temper: Temper::Soft, text: "Try not to think of anybody. Whom did you think of?" },
    Line { who: Voice::Victim, about: "thinks", temper: Temper::Any, text: "Nobody. I was not thinking of" },
    Line { who: Voice::Victim, about: "thinks", temper: Temper::Fights, text: "The wall. The wall, the wall, the" },
    Line { who: Voice::Victim, about: "thinks", temper: Temper::Proud, text: "That is no concern of" },
    Line { who: Voice::Victim, about: "thinks", temper: Temper::Pleads, text: "Somebody else. No, wait. I have thought of the wrong one." },
    Line { who: Voice::Victim, about: "thinks", temper: Temper::Talks, text: "There is a way of coming in at a door, that only. Oh." },
    Line { who: Voice::Head, about: "there", temper: Temper::Any, text: "There. Once more." },
    Line { who: Voice::Head, about: "there", temper: Temper::Fond, text: "So that is who it is. What a good face." },
    Line { who: Voice::Head, about: "there", temper: Temper::Keen, text: "And there! And there again, at the back!" },
    Line { who: Voice::Victim, about: "nobody", temper: Temper::Any, text: "I do not know. Ought there to be somebody?" },
    Line { who: Voice::Victim, about: "nobody", temper: Temper::Numb, text: "Nobody." },
    Line { who: Voice::Victim, about: "nobody", temper: Temper::Talks, text: "There is a door, and nobody comes in. It stands open, and nobody comes in." },
    Line { who: Voice::Victim, about: "nobody", temper: Temper::Proud, text: "I have always lived alone." },
    Line { who: Voice::Victim, about: "nobody", temper: Temper::Pleads, text: "Ask me again. I had it. Ask me again." },
    // ---- what goes by, they say, because it is going
    Line { who: Voice::Victim, about: "goes", temper: Temper::Any, text: "There was a blue door. There was, there was something." },
    Line { who: Voice::Victim, about: "goes", temper: Temper::Any, text: "That is our stair. It is the third that creaks. Which one creaks?" },
    Line { who: Voice::Victim, about: "goes", temper: Temper::Talks, text: "It rained, and we stood under the, we stood." },
    Line { who: Voice::Victim, about: "goes", temper: Temper::Talks, text: "Her hands were always warm. Whose hands?" },
    Line { who: Voice::Victim, about: "goes", temper: Temper::Pleads, text: "Not so fast. I have not read it yet." },
    Line { who: Voice::Victim, about: "goes", temper: Temper::Pleads, text: "Leave me the dog. Have the rest, and leave me the dog." },
    Line { who: Voice::Victim, about: "goes", temper: Temper::Bargains, text: "Take the winter. Take both winters, and leave the summer in." },
    Line { who: Voice::Victim, about: "goes", temper: Temper::Fights, text: "I am not looking. I am not looking. I am" },
    Line { who: Voice::Victim, about: "goes", temper: Temper::Fights, text: "That is mine. Stop it. That is mine, that is, what is that?" },
    Line { who: Voice::Victim, about: "goes", temper: Temper::Numb, text: "It is very good paper." },
    Line { who: Voice::Victim, about: "goes", temper: Temper::Proud, text: "I should like it read in the right order, at least." },
    Line { who: Voice::Victim, about: "goes", temper: Temper::Warns, text: "{next}, think of something dull. Think of something dull, all the time." },
    Line { who: Voice::Victim, about: "sticks", temper: Temper::Any, text: "And she turns round. And she turns round. And she turns round. And she" },
    Line { who: Voice::Victim, about: "sticks", temper: Temper::Any, text: "I will be back by six. I will be back by six. I will be back by" },
    Line { who: Voice::Victim, about: "sticks", temper: Temper::Fights, text: "Give me that. Give me that. Give me that. Give me" },
    Line { who: Voice::Victim, about: "you", temper: Temper::Any, text: "That is you. You are on it. There, by the rail." },
    Line { who: Voice::Victim, about: "you", temper: Temper::Talks, text: "You had your hand up. Did you wave? I should like to think that you waved." },
    Line { who: Voice::Victim, about: "you", temper: Temper::Pleads, text: "Remember it for me. You were here. Remember it for me." },
    Line { who: Voice::Victim, about: "you", temper: Temper::Fights, text: "They can burn it as often as they like. You have seen it too." },
    Line { who: Voice::Victim, about: "you", temper: Temper::Numb, text: "Somebody stood there." },
    // ---- all but the work
    Line { who: Voice::Head, about: "keep", temper: Temper::Any, text: "What the hands know stays in. The rest is not needed for it." },
    Line { who: Voice::Head, about: "keep", temper: Temper::Exact, text: "Scrub, carry, fold: stays. Everything else: out." },
    Line { who: Voice::Head, about: "keep", temper: Temper::Sour, text: "It is to be able to work. Nobody has asked for it to know why." },
    Line { who: Voice::Head, about: "keep", temper: Temper::Fond, text: "You were so good at it. That you shall keep." },
    Line { who: Voice::Head, about: "hand", temper: Temper::Any, text: "That is how one folds a sheet. That stays." },
    Line { who: Voice::Head, about: "hand", temper: Temper::Exact, text: "Hands. Stays." },
    Line { who: Voice::Head, about: "hand", temper: Temper::Soft, text: "How one holds a cup, so that it does not burn. That stays, at least." },
    Line { who: Voice::Victim, about: "work", temper: Temper::Any, text: "Good morning! What may I do for you?" },
    Line { who: Voice::Victim, about: "work", temper: Temper::Any, text: "It is no trouble. It is no trouble at all." },
    Line { who: Voice::Victim, about: "work", temper: Temper::Talks, text: "Shall I begin with the floor? I can begin with the floor." },
    Line { who: Voice::Victim, about: "work", temper: Temper::Fights, text: "All done! Is there anything else?" },
    Line { who: Voice::Victim, about: "work", temper: Temper::Numb, text: "Ready." },
    // ---- down to the name
    Line { who: Voice::Head, about: "today", temper: Temper::Any, text: "From today, backwards. One does not notice so soon, that way." },
    Line { who: Voice::Head, about: "today", temper: Temper::Fond, text: "We begin with this. You will be glad to be rid of this." },
    Line { who: Voice::Head, about: "today", temper: Temper::Exact, text: "All of it. From this morning to the first." },
    Line { who: Voice::Head, about: "today", temper: Temper::Sour, text: "From the end. It is the beginning that takes so long." },
    Line { who: Voice::Head, about: "call", temper: Temper::Any, text: "And what do they call you?" },
    Line { who: Voice::Head, about: "call", temper: Temper::Exact, text: "Name?" },
    Line { who: Voice::Head, about: "call", temper: Temper::Soft, text: "And what are you called? You may say it as often as you like." },
    Line { who: Voice::Victim, about: "name", temper: Temper::Any, text: "{name}." },
    Line { who: Voice::Victim, about: "name", temper: Temper::Any, text: "{name}. It is {name}." },
    Line { who: Voice::Victim, about: "name", temper: Temper::Talks, text: "{name}. Somebody said it over and over, once, to hear how it goes." },
    Line { who: Voice::Victim, about: "name", temper: Temper::Fights, text: "{name}. {name}! Say it back to me, somebody, {name}!" },
    Line { who: Voice::Victim, about: "name", temper: Temper::Pleads, text: "{name}. May I keep it? It is not long." },
    Line { who: Voice::Victim, about: "name", temper: Temper::Numb, text: "{name}, I think." },
    Line { who: Voice::Head, about: "kept", temper: Temper::Any, text: "I have not seen that one. It got caught, if anybody asks." },
    Line { who: Voice::Head, about: "kept", temper: Temper::Soft, text: "Put it under your tongue. I have not read it." },
    Line { who: Voice::Head, about: "kept", temper: Temper::Exact, text: "One word over. Nobody will miss one word." },
    Line { who: Voice::Victim, about: "blank", temper: Temper::Any, text: "What would you like it to be?" },
    Line { who: Voice::Victim, about: "blank", temper: Temper::Any, text: "They have not said." },
    Line { who: Voice::Victim, about: "blank", temper: Temper::Proud, text: "Nobody has called me yet." },
    Line { who: Voice::Victim, about: "blank", temper: Temper::Numb, text: "I" },
    // ---- Tuesdays
    Line { who: Voice::Head, about: "tuesday", temper: Temper::Any, text: "Do sit down. Today is a wedding." },
    Line { who: Voice::Head, about: "tuesday", temper: Temper::Exact, text: "Three seats. No talking. It can hear you." },
    Line { who: Voice::Head, about: "tuesday", temper: Temper::Fond, text: "Nobody comes to any harm. We only look." },
    Line { who: Voice::Head, about: "tuesday", temper: Temper::Sour, text: "Whoever cries pays for the paper." },
    Line { who: Voice::Victim, about: "wedding", temper: Temper::Any, text: "I carried the glasses. I had never seen so many glad at once." },
    Line { who: Voice::Victim, about: "wedding", temper: Temper::Talks, text: "They asked me to stand in the picture. Look. I am standing in it." },
    Line { who: Voice::Victim, about: "wedding", temper: Temper::Talks, text: "I held the coats. One hears the dancing, from there." },
    Line { who: Voice::Victim, about: "wedding", temper: Temper::Fights, text: "Do not laugh. Do not you laugh at her." },
    Line { who: Voice::Victim, about: "wedding", temper: Temper::Proud, text: "One might ask, before one looks." },
    Line { who: Voice::Victim, about: "wedding", temper: Temper::Pleads, text: "May I see that again? Only for me?" },
    Line { who: Voice::Victim, about: "wedding", temper: Temper::Numb, text: "It rained. They did not mind." },
    Line { who: Voice::Watcher, about: "again", temper: Temper::Any, text: "Again!" },
    Line { who: Voice::Watcher, about: "again", temper: Temper::Any, text: "Go back. Where she turns round, go back." },
    Line { who: Voice::Watcher, about: "again", temper: Temper::Any, text: "Once more, the bit with the cake." },
    Line { who: Voice::Watcher, about: "again", temper: Temper::Any, text: "What became of those two?" },
    Line { who: Voice::Head, about: "shown", temper: Temper::Any, text: "That is all. It is not burnt. It goes on the shelf until Tuesday." },
    Line { who: Voice::Head, about: "shown", temper: Temper::Soft, text: "They have only looked at it. You have it still, only a little thinner." },
    // ---- wound back
    Line { who: Voice::Head, about: "wound", temper: Temper::Any, text: "Somebody has kept this for you." },
    Line { who: Voice::Head, about: "wound", temper: Temper::Exact, text: "It goes in the way it came out. Hold still." },
    Line { who: Voice::Head, about: "wound", temper: Temper::Fond, text: "Here it comes, all of it. Do not try to catch it." },
    Line { who: Voice::Head, about: "wound", temper: Temper::Soft, text: "I have looked after it. I have not lent it to anybody." },
    Line { who: Voice::Victim, about: "back", temper: Temper::Any, text: "It is blue. The door is blue." },
    Line { who: Voice::Victim, about: "back", temper: Temper::Any, text: "The dog. Oh. How could I not" },
    Line { who: Voice::Victim, about: "back", temper: Temper::Talks, text: "The third one creaks. It was the third one, all the time." },
    Line { who: Voice::Victim, about: "back", temper: Temper::Pleads, text: "Slowly. Please. It is all at once, it is" },
    Line { who: Voice::Victim, about: "back", temper: Temper::Fights, text: "How long? How long has it been on your shelf?" },
    Line { who: Voice::Victim, about: "back", temper: Temper::Numb, text: "This is somebody else's. It is very nice." },
    Line { who: Voice::Victim, about: "knows", temper: Temper::Any, text: "There you are." },
    Line { who: Voice::Victim, about: "knows", temper: Temper::Talks, text: "I had forgotten you. I had forgotten you, and I was quite happy." },
    Line { who: Voice::Victim, about: "knows", temper: Temper::Pleads, text: "Where is this now? Where is this one now?" },
    Line { who: Voice::Victim, about: "breaks", temper: Temper::Any, text: "And then she turned round and said" },
    Line { who: Voice::Victim, about: "breaks", temper: Temper::Fights, text: "And? What did she say? What did she SAY?" },
    Line { who: Voice::Head, about: "home", temper: Temper::Any, text: "There. It may be a little cold in places." },
    Line { who: Voice::Head, about: "home", temper: Temper::Fond, text: "Welcome back. I shall miss you." },
    Line { who: Voice::Head, about: "home", temper: Temper::Exact, text: "All in. Some of it will be in the wrong order." },
    Line { who: Voice::Head, about: "home", temper: Temper::Sour, text: "If there is a piece of somebody else in it, do not bring it back." },
    // ---- somebody comes: it says what only a friend could know
    Line { who: Voice::Head, about: "near", temper: Temper::Any, text: "Somebody has told me about you. Not on purpose." },
    Line { who: Voice::Head, about: "near", temper: Temper::Any, text: "You were kind to somebody once, in the rain. Or was that to me?" },
    Line { who: Voice::Head, about: "near", temper: Temper::Fond, text: "Somebody heard you laugh, and kept it. I have it here." },
    Line { who: Voice::Head, about: "near", temper: Temper::Exact, text: "You were in four of them this week. At the edge, mostly." },
    Line { who: Voice::Head, about: "near", temper: Temper::Soft, text: "Do not come so close. I read whoever comes close." },
    Line { who: Voice::Head, about: "near", temper: Temper::Sour, text: "If you have come about somebody, say who. I have most of them." },
    Line { who: Voice::Head, about: "near", temper: Temper::Keen, text: "Oh, you! You are taller than they remember!" },
    Line { who: Voice::Staff, about: "near", temper: Temper::Sour, text: "It says good evening to me by name. I have never told it any." },
    Line { who: Voice::Staff, about: "near", temper: Temper::Soft, text: "I have had a day taken out here. I do not know which." },
    Line { who: Voice::Watcher, about: "near", temper: Temper::Any, text: "It looks as if they were reading a letter." },
];

/// The middle of the round table; the neck of whoever is under the comb ends half a metre before it, their eyes are at [`EYES`].
const TABLE: P3 = [0.55, 0.95, -0.25];
const EYES: P3 = [0.55, 1.54, -0.93];
/// The comb, as it hangs over them, and how far it comes down.
const COMB: P3 = [0.55, 2.30, -0.72];
const DOWN: f32 = 0.34;
/// Where the strip runs beside their eyes; the glass; and where a reel turns.
const PAST: P3 = [0.02, 1.54, -1.23];
const VIEW: P3 = [-1.42, 2.50, 0.42];
const REEL: P3 = [-0.93, 1.34, -1.13];
/// So many slats of writing, so far from one to the next.
const N: usize = 21;
const PITCH: f32 = 0.118;

/// The way of the strip, from between the rollers to the fire: where it is, and what lies across it there. (It is wound on a reel instead, if it is to be kept: then the last two are others.)
fn way(reel: bool) -> Vec<(Vec3, Vec3)> {
    let v = Vec3::new;
    let mut w = vec![
        (v(0.27, 2.02, -0.62), v(1.0, 0.0, -0.05)), (v(0.18, 1.97, -0.90), v(0.98, 0.0, -0.18)), (v(0.07, 1.80, -1.14), v(0.92, 0.0, -0.38)), (v(PAST[0], PAST[1], PAST[2]), v(0.87, 0.0, -0.50)),
        (v(0.00, 1.24, -1.22), v(0.72, 0.0, -0.70)), (v(-0.07, 1.08, -1.17), v(0.30, 0.0, -0.95)), (v(-0.30, 1.035, -1.14), v(0.0, 0.0, -1.0)), (v(-0.62, 1.020, -1.13), v(0.0, 0.0, -1.0)),
    ];
    if reel { w.extend([(v(-0.80, 1.10, -1.13), v(0.0, 0.0, -1.0)), (v(-0.92, 1.24, -1.13), v(0.0, 0.0, -1.0))]); } else { w.extend([(v(-0.84, 0.95, -1.10), v(0.0, 0.0, -1.0)), (v(-1.04, 0.74, -1.04), v(0.0, 0.0, -1.0))]); }
    w
}
/// How a slat has to be turned there, from how it was made: between the rollers.
fn lies(w: &[(Vec3, Vec3)], i: usize) -> Quat {
    lay(w, i) * lay(w, 0).inverse()
}
/// How a slat lies there: its writing across, its upper edge where it comes from.
fn lay(w: &[(Vec3, Vec3)], i: usize) -> Quat {
    let d = (w[(i + 1).min(w.len() - 1)].0 - w[i.saturating_sub(1)].0).normalize();
    let a = (w[i].1 - d * w[i].1.dot(d)).normalize();
    Quat::from_mat3(&Mat3::from_cols(a, -d, a.cross(-d)))
}

// ------------------------------------------------------------------------------------------------ what is on the glass

/// What one sees there, and in which order they are made.
const HOOKS: usize = 0;
const DOOR: usize = 1;
const DOG: usize = 2;
const WEDDING: usize = 3;
const KITCHEN: usize = 4;
const FACE_: usize = 5;
const STAIRS: usize = 6;
const HAND: usize = 7;
const FIRST: usize = 8;
const BURNT: usize = 9;
const SEEN: [&str; 10] = ["seen0", "seen1", "seen2", "seen3", "seen4", "seen5", "seen6", "seen7", "seen8", "seen9"];

/// One picture, out of soft shapes; how light it is at a place (x to the right, y down, 0 in the middle, 1 at the upper edge).
fn picture(which: usize, x: f32, y: f32) -> f32 {
    let ell = |cx: f32, cy: f32, rx: f32, ry: f32| ((1.0 - ((x - cx) / rx).hypot((y - cy) / ry)) * (rx.min(ry) * 9.0) + 0.5).clamp(0.0, 1.0);
    let bar = |cx: f32, cy: f32, rx: f32, ry: f32| ((rx - (x - cx).abs()).min(ry - (y - cy).abs()) * 9.0 + 0.5).clamp(0.0, 1.0);
    let mix = |a: f32, b: f32, k: f32| a + (b - a) * k;
    match which {
        // what everybody has seen here: a lamp, a rail, and those who hang from it
        HOOKS => { let mut v = 0.10 + 0.45 * (1.0 - (x * 0.9).hypot(y + 0.9) * 0.62).max(0.0); v = mix(v, 0.62, bar(0.0, -0.72, 1.3, 0.05)); for i in -1..=1 { let c = i as f32 * 0.72 + 0.1; v = mix(v, 0.55, bar(c, -0.48, 0.03, 0.24)); v = mix(v, 0.03, ell(c, -0.12, 0.17, 0.20)); v = mix(v, 0.03, bar(c, 0.42, 0.20, 0.36)); } v }
        // a door that stands open a little, and light on a step
        DOOR => { let mut v = 0.20 + 0.06 * (y * 9.0).sin(); v = mix(v, 0.42, bar(-0.18, 0.02, 0.50, 0.86)); v = mix(v, 1.0, bar(0.14, 0.05, 0.13, 0.78)); if y > 0.83 { v = mix(v, 0.85, bar(0.26, 0.95, 0.42, 0.14)); } mix(v, 0.95, ell(-0.02, 0.10, 0.05, 0.05)) }
        DOG => { let mut v = 0.72 - 0.24 * (y > 0.62) as i32 as f32; for q in [ell(0.12, 0.22, 0.56, 0.26), ell(-0.56, -0.12, 0.25, 0.23), ell(-0.78, 0.0, 0.17, 0.11), ell(-0.42, -0.02, 0.10, 0.24), bar(-0.22, 0.58, 0.06, 0.28), bar(-0.05, 0.58, 0.06, 0.28), bar(0.44, 0.58, 0.06, 0.28), bar(0.60, 0.56, 0.06, 0.28), ell(0.78, -0.16, 0.08, 0.32)] { v = mix(v, 0.05, q); } v }
        // two who stand under an arch, one dark, one white
        WEDDING => { let r = (x * 0.92).hypot(y - 0.35); let mut v = 0.46; v = mix(v, 0.86, ((0.13 - (r - 1.02).abs()) * 9.0).clamp(0.0, 1.0)); for q in [ell(-0.25, -0.34, 0.15, 0.18), bar(-0.25, 0.34, 0.21, 0.52)] { v = mix(v, 0.04, q); } v = mix(v, 1.0, ell(0.24, -0.26, 0.21, 0.25)); v = mix(v, 0.45, ell(0.22, -0.24, 0.10, 0.13)); v = mix(v, 1.0, ((0.12 + (y + 0.05) * 0.42 - (x - 0.26).abs()) * 9.0).clamp(0.0, 1.0) * (y > -0.05) as i32 as f32); mix(v, 0.95, ell(0.02, 0.18, 0.12, 0.10)) }
        KITCHEN => { let mut v = 0.24; v = mix(v, 0.95, bar(0.15, -0.30, 0.52, 0.46)); v = mix(v, 0.20, bar(0.15, -0.30, 0.035, 0.46)); v = mix(v, 0.20, bar(0.15, -0.34, 0.52, 0.03)); v = mix(v, 0.55, bar(0.0, 0.62, 1.3, 0.06)); v = mix(v, 0.92, bar(-0.48, 0.44, 0.13, 0.13)); v = mix(v, 0.60, ell(-0.52, 0.12, 0.05, 0.16)); mix(v, 0.05, ell(0.52, 0.32, 0.12, 0.26)) }
        FACE_ => { let mut v = 0.26; v = mix(v, 0.06, ell(0.0, -0.10, 0.66, 0.80)); v = mix(v, 0.86, ell(0.0, 0.08, 0.48, 0.66)); v = mix(v, 0.06, ell(0.0, -0.62, 0.52, 0.24)); for s in [-1.0f32, 1.0] { v = mix(v, 0.08, ell(s * 0.19, 0.0, 0.085, 0.06)); v = mix(v, 0.62, ell(s * 0.30, 0.28, 0.12, 0.09)); } let m = y - 0.42 + x * x * 1.1; mix(v, 0.12, ((0.045 - m.abs()) * 12.0 + 0.5).clamp(0.0, 1.0) * (x.abs() < 0.24) as i32 as f32) }
        STAIRS => { let s = ((x + 1.2) * 3.0).floor(); let top = 0.95 - s * 0.27; let mut v = if y > top { 0.50 + 0.10 * (s as i32 % 2) as f32 } else { 0.18 }; if (y - top).abs() < 0.05 { v = 0.92; } let r = 0.95 - (x + 1.2) * 0.81 - 0.72; mix(v, 0.70, ((0.045 - (y - r).abs()) * 12.0).clamp(0.0, 1.0)) }
        HAND => { let mut v = 0.16; for q in [ell(0.0, 0.40, 0.36, 0.34), bar(-0.26, -0.12, 0.065, 0.36), bar(-0.09, -0.24, 0.07, 0.44), bar(0.09, -0.22, 0.07, 0.42), bar(0.25, -0.08, 0.06, 0.32), ell(-0.46, 0.22, 0.20, 0.11), bar(0.0, 0.86, 0.22, 0.24)] { v = mix(v, 0.90, q); } v }
        // the first of all: out of a box with a window, and somebody bends over it
        FIRST => { let mut v = 0.03; v = mix(v, 0.96, bar(0.0, 0.0, 0.86, 0.72)); v = mix(v, 0.34, ell(0.04, 0.02, 0.27, 0.32)); mix(v, 0.34, ell(0.04, 0.80, 0.60, 0.44)) }
        // the gallery, as one sees it from in here; whoever stands there is a piece of their own
        10 => { let mut v = 0.50 + 0.16 * (1.0 - x.hypot(y * 0.7)); v = mix(v, 0.16, bar(-0.98, 0.0, 0.14, 1.2)); v = mix(v, 0.16, bar(0.98, 0.0, 0.14, 1.2)); v = mix(v, 0.22, bar(0.0, 0.42, 1.3, 0.03)); mix(v, 0.30, bar(0.0, 0.98, 1.3, 0.12)) }
        _ => { let r = x.hypot(y); if (r - 0.55).abs() < 0.10 { 0.72 } else if r < 0.5 { 0.0 } else { 0.10 } }
    }
}
/// In four tones, square by square: as sharp as a memory is.
fn paints(t: &mut Tile, which: usize, black: bool) {
    let tones: [Rgba; 4] = if black { [[7, 9, 15, shine(0.05)], [28, 42, 64, shine(0.25)], [88, 122, 156, shine(0.45)], [206, 228, 246, shine(0.75)]] } else { [[7, 15, 11, shine(0.05)], [22, 62, 42, shine(0.25)], [70, 148, 104, shine(0.45)], [190, 244, 206, shine(0.75)]] };
    const D: [[f32; 4]; 4] = [[0.03, 0.53, 0.16, 0.66], [0.78, 0.28, 0.91, 0.41], [0.22, 0.72, 0.09, 0.59], [0.97, 0.47, 0.84, 0.34]];
    let (w, h) = (t.w, t.h);
    for v in 0..h { for u in 0..w {
        let (x, y) = (((u as f32 + 0.5) / w as f32 * 2.0 - 1.0) * w as f32 / h as f32, (v as f32 + 0.5) / h as f32 * 2.0 - 1.0);
        let k = picture(which, x, y) * 3.0;
        t.put(u, v, tones[(k.floor() as i32 + (k.fract() > D[v as usize % 4][u as usize % 4]) as i32).clamp(0, 3) as usize]);
    } }
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let brass = if black { S::STEEL } else { S::BRASS };
    let paint = if black { S::PLATE_DARK } else { S::ENAMEL_GREEN };
    k.bone("you", [0.0, 1.55, -4.0]);
    k.bone("at.cut", [-0.70, 1.42, -1.42]);
    k.stand([0.0, 0.0, 0.10], [4.2, 0.07, 2.9], if black { S::PLATE_DARK } else { S::ENAMEL.lit(0.58) }).clad(F::Top, S::TREAD);
    harp(k, s, bone, brass);
    comb(k, bone, brass);
    paper(k, s, brass, paint);
    stove(k, s, brass);
    glass(k, s, brass);
    // ---- three stools
    for i in 0..3 { let x = -0.95 - 0.52 * i as f32; let z = -1.86 + 0.06 * (i % 2) as f32; k.lathe([x, 0.0, z], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.15, 0.03], [0.045, 0.08], [0.040, 0.38], [0.10, 0.42]], 7, S::IRON); k.lathe([x, 0.42, z], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.18, 0.03], [0.17, 0.07]], 9, S::HIDE); k.socket(&format!("stool.{i}"), [x, 0.49, z], [0.35, 0.0, 1.0]); }
    // ---- what cuts
    k.bare = true;
    let a = k.arm("cut", [-0.80, 0.07, -1.58], [0.0, 0.0, 0.0], Size { upper: 0.80, fore: 0.72, heft: 0.095 }, Look::Insect, Tool::Shears(0.20));
    k.bare = false;
    k.at_home(a, [0.10, 1.35, 0.16], [0.0, -1.0, 0.3]);
    let t = k.arms[a].tool;
    k.on(t, |k| { k.part("scrap", [0.0, -0.20, 0.0], |k| { k.cube([0.0, -0.05, 0.0], [0.20, 0.115, 0.006], sheet(s)).draw(F::Sides, |t, d| writes(t, d, 1)); }); });
    k.block([1.85, 0.0, 1.1], [0.5, 2.2, 0.5]);
    k.block([TABLE[0], 0.0, TABLE[2]], [0.9, 1.0, 0.9]);
    k.block([-1.36, 0.0, -0.80], [0.95, 1.1, 0.95]);
    k.block([-0.24, 0.0, -1.14], [0.8, 1.0, 0.45]);
    k.socket("out.1", [-2.10, 1.0, -0.30], [-1.0, 0.0, 0.0]);
    robin::build(k, s, TABLE);
}
fn sheet(_: &Spec) -> Stuff {
    S::SHELL.into(S::BONE.ramp, 0.20, 7.0).run(0.1).polish(0.05)
}
/// Two lines of writing; `how` 1: some of it is red; 2: it is a name, and nothing else.
fn writes(t: &mut Tile, d: &mut crate::dice::Dice, how: u8) {
    if t.h < 3 || t.w < 5 { return; }
    let (ink, red) = ([38, 34, 44, 255], [158, 24, 18, 255]);
    if how == 2 { for u in 1..t.w - 1 { if u != t.w / 2 { t.put(u, t.h / 2, red); } } return; }
    for v in (0..t.h).step_by(2) { let mut u = d.int(0, 1); while u < t.w - 1 { let l = d.int(1, 3); let c = if how == 1 && d.chance(0.4) { red } else { ink }; for q in u..(u + l).min(t.w - 1) { t.put(q, v, c); } u += l + 1; } }
}

/// A pillar with a face, a neck that swings up and over, a belly that lies across behind them; and strings.
fn harp(k: &mut Bench, s: &Spec, bone: Stuff, brass: Stuff) {
    let z = 1.12f32;
    k.lathe([1.86, 0.05, z], [0.0, 1.0, 0.0], &[[0.40, 0.0], [0.34, 0.12], [0.17, 0.24], [0.13, 0.40]], 10, S::BLACK_IRON);
    k.gut(&[(Vec3::new(1.86, 0.35, z), 0.125), (Vec3::new(1.90, 1.0, z + 0.03), 0.105), (Vec3::new(1.88, 1.7, z), 0.110), (Vec3::new(1.80, 2.30, z - 0.10), 0.135), (Vec3::new(1.78, 2.52, z - 0.22), 0.120)], 9, if s.house == 1 { S::PLATE_DARK } else { S::BONE_RIBS });
    for y in [0.62f32, 1.25, 1.9] { k.lathe([1.885, y, z + 0.02], [0.0, 1.0, 0.0], &[[0.13, -0.05], [0.165, 0.0], [0.13, 0.05]], 9, brass); }
    // ---- the neck: it comes out from behind the head, and goes over
    let line = [(Vec3::new(1.80, 2.36, z), 0.12f32), (Vec3::new(1.86, 3.05, z + 0.14), 0.125), (Vec3::new(1.52, 3.74, z + 0.10), 0.120), (Vec3::new(0.80, 3.90, z + 0.04), 0.105), (Vec3::new(0.08, 3.66, z), 0.100), (Vec3::new(-0.55, 3.70, z), 0.115), (Vec3::new(-1.02, 3.40, z), 0.140), (Vec3::new(-1.12, 2.92, z), 0.150)];
    let pts = crate::shapes::curve(&line.map(|p| p.0), 4);
    let r: Vec<(Vec3, f32)> = pts.iter().enumerate().map(|(i, p)| { let q = i as f32 / (pts.len() - 1) as f32 * 7.0; let a = (q.floor() as usize).min(6); (*p, line[a].1 + (line[a + 1].1 - line[a].1) * (q - a as f32)) }).collect();
    k.gut(&r, 8, bone);
    // (a comb of bone along its back, as fish have)
    for i in 5..pts.len() - 4 { if i % 2 == 0 { let up = Vec3::new((pts[i].x - 0.4) * 0.35, 1.0, 0.0).normalize(); k.talon(pts[i].into(), up.into(), [-0.6, 0.0, 0.5], 0.17 + 0.05 * ((i * 3) % 4) as f32, 0.040, bone); } }
    // ---- the belly: a chest. It lies on its back across the whole of it, and the strings go in between its ribs; in there something breathes
    let under = [-0.62f32, -0.66, 0.42];
    k.spine(&[[-1.12, 2.96, z + 0.02], [-0.30, 2.14, z + 0.06], [0.70, 1.24, z + 0.07], [1.72, 0.40, z]], under, 0.15, 0.26, bone);
    k.ribs([-0.78, 2.60, z + 0.03], [1.36, 0.66, z + 0.05], under, 12, 0.98, 0.84, 0.040, bone);
    let (wet, vein) = (S::OIL.into(S::ENAMEL_RED.ramp, 0.22, 5.0), if s.house == 1 { S::LAMP_RED } else { S::LAMP_GREEN });
    k.part_r("lung", [0.42, 1.80, z - 0.16], [0.0, 0.0, 47.6], |k| {
        for x in [-1.0f32, 1.0] { k.loft(&[([x * 0.02, -0.98, 0.0], [0.05, 0.05], 2.2), ([x * 0.12, -0.62, 0.0], [0.24, 0.34], 2.3), ([x * 0.135, -0.10, -0.01], [0.27, 0.38], 2.3), ([x * 0.11, 0.42, 0.0], [0.21, 0.30], 2.3), ([x * 0.06, 0.86, 0.0], [0.11, 0.16], 2.2), ([x * 0.01, 1.06, 0.0], [0.03, 0.03], 2.2)], [0.0, 1.0, 0.0], 7, wet); }
        for i in 0..5 { let (x, z) = ([-0.24f32, -0.10, 0.10, 0.24, 0.0][i], [-0.11f32, -0.195, -0.195, -0.11, -0.15][i]); let y = [-0.55f32, -0.70, -0.35, -0.62, 0.10][i]; k.gut(&[(Vec3::new(x * 0.6, y, z * 0.92), 0.004), (Vec3::new(x + 0.02, y + 0.34, z * 1.02), 0.010), (Vec3::new(x * 0.8 - 0.02, y + 0.72, z * 0.96), 0.008), (Vec3::new(x * 0.4, y + 1.10, z * 0.62), 0.004)], 4, vein); }
        k.lamp([0.0, 0.0, -0.30], if s.house == 1 { [0.66, 0.10, 0.05] } else { [0.22, 0.56, 0.32] }, 2.6);
    });
    // ---- the strings that are only strings
    for i in 0..12 {
        let x = -0.86 + 0.215 * i as f32;
        let top = pts.windows(2).skip(6).find(|w| (w[0].x - x) * (w[1].x - x) <= 0.0).map_or(3.6, |w| w[0].y + (w[1].y - w[0].y) * ((x - w[0].x) / (w[1].x - w[0].x)).clamp(0.0, 1.0));
        let low = 3.0 - (x + 1.12) / 2.92 * 2.72;
        // (two of them have gone, and one has been mended with something that is not wire)
        if i == 4 || i == 9 && s.variant == 1 { k.gut(&[(Vec3::new(x, top - 0.06, z - 0.06), 0.006), (Vec3::new(x - 0.05, top - 0.34, z - 0.12), 0.006), (Vec3::new(x + 0.04, top - 0.52, z - 0.06), 0.005)], 4, S::COPPER); continue; }
        k.tube([x, top - 0.02, z - 0.05], [x + 0.02, low + 0.12, z - 0.02], if i == 7 { 0.011 } else { 0.0065 }, 4, if i == 7 { S::SINEW } else if i % 4 == 1 { S::ENAMEL_RED } else { S::STEEL });
    }
    // ---- the Reader
    k.part("reader", [1.78, 2.58, z - 0.30], |k| { throat::throat_in(k, 0, [0.0, 0.10, -0.06], true, s.house); });
    for x in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(1.80 + x * 0.10, 2.34, z - 0.06), 0.05), (Vec3::new(1.80 + x * 0.32, 2.56, z - 0.02), 0.045), (Vec3::new(1.80 + x * 0.36, 2.92, z + 0.02), 0.035), (Vec3::new(1.82 + x * 0.24, 3.16, z + 0.06), 0.012)], 6, bone); }
}

/// It hangs over them from a bone that reaches forward: a jaw with four sets of needles for teeth, three strings to each.
fn comb(k: &mut Bench, bone: Stuff, brass: Stuff) {
    k.gut(&[(Vec3::new(0.80, 3.86, 1.10), 0.085), (Vec3::new(0.74, 3.80, 0.50), 0.060), (Vec3::new(0.62, 3.40, -0.20), 0.050), (Vec3::new(0.55, 2.98, -0.62), 0.055), (Vec3::new(COMB[0], 2.72, COMB[2]), 0.060)], 8, bone);
    k.gut(&[(Vec3::new(0.80, 3.72, 1.04), 0.014), (Vec3::new(0.66, 3.30, 0.06), 0.028), (Vec3::new(0.55, 2.76, -0.60), 0.012)], 5, S::SINEW);
    k.lathe([COMB[0], 2.76, COMB[2]], [0.0, -1.0, 0.0], &[[0.05, 0.0], [0.07, 0.03], [0.07, 0.16], [0.05, 0.19]], 8, S::IRON);
    let c = k.part("comb", COMB, |k| {
        k.tube([0.0, 0.06, 0.0], [0.0, 0.72, 0.0], 0.026, 7, S::ROD);
        // a jaw, from ear to ear
        k.gut(&[(Vec3::new(-0.34, -0.17, 0.0), 0.018), (Vec3::new(-0.27, -0.02, 0.0), 0.040), (Vec3::new(-0.12, 0.06, 0.0), 0.046), (Vec3::new(0.12, 0.06, 0.0), 0.046), (Vec3::new(0.27, -0.02, 0.0), 0.040), (Vec3::new(0.34, -0.17, 0.0), 0.018)], 7, bone);
        for x in [-0.20f32, -0.07, 0.07, 0.20] { k.tube([x, 0.09, 0.0], [x, 0.00, 0.0], 0.030, 6, S::IRON); }
    });
    k.on(c, |k| for g in 0..4 {
        let x = [-0.215f32, -0.073, 0.073, 0.215][g];
        let lean = x * -62.0;
        k.part_r(&format!("teeth{g}"), [x, 0.0 - x.abs() * 0.22, 0.0], [0.0, 0.0, lean], |k| {
            k.cube([0.0, 0.0, 0.0], [0.115, 0.045, 0.15], brass);
            for a in -1..=1 { for b in [-0.042f32, 0.042] { let x = a as f32 * 0.036; k.cone([x, -0.02, b], [x * 0.8, -0.285, b * 0.8], 0.0075, 0.002, 4, S::BLADE); k.tube([x, 0.02, b], [x, 0.045, b], 0.010, 5, S::STEEL); } }
        });
    });
    // ---- strings from the neck to the needles: each in two pieces that slide in one another
    for g in 0..4 { let b = k.bones.iter().position(|b| b.name == format!("teeth{g}")).expect("they are made") as Id; for i in 0..3 {
        let n = g * 3 + i;
        let x = -0.36 + 0.17 * n as f32;
        let from = Vec3::new(x, 3.65 + 0.24 * (-((x - 0.85) / 0.48).powi(2)).exp(), 1.06);
        let (p, q) = (k.free_bone(format!("string{n}.a")), k.free_bone(format!("string{n}.b")));
        let r = 0.0055 + 0.0008 * (n % 4) as f32;
        let m = if n % 5 == 2 { S::SINEW } else { S::STEEL };
        k.on(p, |k| { k.tube([0.0; 3], [0.0, 1.85, 0.0], r, 4, m); });
        k.on(q, |k| { k.tube([0.0; 3], [0.0, 1.35, 0.0], r * 0.8, 4, m); });
        k.joins.push(Join::Ram { barrel: p, rod: q, a: (0, from), b: (b, Vec3::new((i as f32 - 1.0) * 0.036, 0.045, 0.0)) });
    } }
}

/// Two rollers beside the temple, the strip, a table of light that it goes over, and a reel for what is to be kept.
fn paper(k: &mut Bench, s: &Spec, brass: Stuff, paint: Stuff) {
    let black = s.house == 1;
    k.gut(&[(Vec3::new(0.44, 2.74, -0.62), 0.030), (Vec3::new(0.24, 2.46, -0.52), 0.026), (Vec3::new(0.20, 2.14, -0.56), 0.030)], 6, S::IRON);
    for z in [-0.115f32, 0.115] { k.cube([0.30 + z * 1.0, 2.05, -0.62 - z * 0.1], [0.022, 0.22, 0.16], paint); }
    k.beam([0.18, 2.15, -0.60], [0.42, 2.15, -0.62], 0.04, 0.05, S::IRON);
    for (n, y) in [("roller.a", 2.055f32), ("roller.b", 1.985)] { k.part_r(n, [0.30, y, -0.625], [0.0, 6.0, 0.0], |k| { k.tube([-0.11, 0.0, 0.0], [0.11, 0.0, 0.0], 0.030, 8, S::RUBBER); k.tube([-0.13, 0.0, 0.0], [0.13, 0.0, 0.0], 0.012, 5, S::STEEL); k.cube([0.0, 0.0, 0.029], [0.20, 0.010, 0.006], brass); }); }
    // ---- the table of light
    for (x, z) in [(-0.56f32, -1.28f32), (0.08, -1.28), (-0.56, -0.98), (0.08, -0.98)] { k.tube([x, 0.05, z], [x, 0.90, z], 0.018, 6, brass); }
    k.cube([-0.24, 0.93, -1.13], [0.76, 0.10, 0.42], paint);
    k.part("light", [-0.24, 0.985, -1.13], |k| { k.cube([0.0, 0.0, 0.0], [0.68, 0.022, 0.34], if black { S::LAMP_COLD.lit(0.9) } else { S::LAMP_COLD.lit(1.05) }); k.lamp([0.0, 0.10, 0.0], [0.24, 0.32, 0.38], 1.8); });
    k.beam([-0.62, 0.99, -1.30], [0.14, 0.99, -1.30], 0.02, 0.05, brass);
    k.tube([-0.60, 1.00, -1.29], [-0.60, 1.00, -0.97], 0.014, 6, S::STEEL);
    // ---- and what is written
    let w = way(false);
    let q = lay(&w, 0);
    for i in 0..N + 1 {
        let name = if i < N { format!("line{i}") } else { "last".to_string() };
        let b = k.bone(&name, w[0].0.into());
        k.on(b, |k| k.within(glam::Affine3A::from_quat(q), |k| { k.cube([0.0; 3], [if i < N { 0.215 } else { 0.26 }, PITCH - 0.006, 0.005], sheet(s)).draw(F::Sides, |t, d| writes(t, d, if i == N { 2 } else { (i % 5 == 3) as u8 })); }));
    }
    // ---- the reel
    k.gut(&[(Vec3::new(-0.62, 0.92, -0.93), 0.020), (Vec3::new(-0.78, 1.10, -0.94), 0.018), (Vec3::new(REEL[0], REEL[1], -0.96), 0.024)], 6, S::IRON);
    k.tube([REEL[0], REEL[1], -0.96], [REEL[0], REEL[1], -1.26], 0.012, 6, S::STEEL);
    k.part("reel", REEL, |k| {
        k.tube([0.0, 0.0, -0.10], [0.0, 0.0, 0.10], 0.085, 10, sheet(s).weave(Weave::Rings(2)));
        for z in [-0.125f32, 0.125] { for i in 0..5 { let a = i as f32 / 5.0 * std::f32::consts::TAU; k.beam([0.0, 0.0, z], [a.cos() * 0.19, a.sin() * 0.19, z], 0.026, 0.008, brass); } let rim: Vec<(Vec3, f32)> = (0..=10).map(|i| { let a = i as f32 / 10.0 * std::f32::consts::TAU; (Vec3::new(a.cos() * 0.19, a.sin() * 0.19, z), 0.010) }).collect(); k.gut(&rim, 4, brass); }
    });
}

/// A small iron stove with its door open a hand's breadth.
fn stove(k: &mut Bench, s: &Spec, brass: Stuff) {
    let c = [-1.38f32, 0.0f32, -0.80f32];
    for (x, z) in [(-0.30f32, -0.28f32), (0.30, -0.28), (-0.30, 0.28), (0.30, 0.28)] { k.gut(&[(Vec3::new(c[0] + x * 0.8, 0.26, c[2] + z * 0.8), 0.045), (Vec3::new(c[0] + x * 1.15, 0.16, c[2] + z * 1.15), 0.035), (Vec3::new(c[0] + x * 1.1, 0.05, c[2] + z * 1.1), 0.045)], 6, S::BLACK_IRON); }
    k.lathe([c[0], 0.22, c[2]], [0.0, 1.0, 0.0], &[[0.36, 0.0], [0.42, 0.05], [0.40, 0.14], [0.40, 0.52], [0.44, 0.58], [0.40, 0.66], [0.22, 0.76], [0.15, 0.80]], 12, S::SOOTED);
    for y in [0.40f32, 0.76] { k.lathe([c[0], y, c[2]], [0.0, 1.0, 0.0], &[[0.405, -0.02], [0.43, 0.0], [0.405, 0.02]], 12, brass); }
    // the pipe, with a knee
    k.main_pipe(&[[c[0], 1.00, c[2]], [c[0] - 0.02, 1.52, c[2] + 0.04], [c[0] - 0.26, 1.74, 0.70], [c[0] - 0.30, 2.05, 1.18], [c[0] - 0.30, 4.55, 1.22]], 0.095, S::SOOTED);
    // a lip where the paper goes in, and behind the door the fire
    k.taper([c[0] + 0.32, 0.66, c[2] - 0.20], [0.24, 0.30], [c[0] + 0.40, 0.84, c[2] - 0.25], [0.32, 0.34], S::BLACK_IRON).draw(F::Top, |t, _| t.rect(2, 2, t.w - 4, t.h - 4, [96, 30, 10, shine(0.8)]));
    k.part("fire", [c[0], 0.54, c[2] - 0.36], |k| { k.cube([0.0, 0.0, 0.0], [0.34, 0.27, 0.10], S::EMBER); k.lamp([0.0, 0.05, -0.30], [1.0, 0.42, 0.12], 2.4); });
    k.cube([c[0], 0.54, c[2] - 0.375], [0.42, 0.36, 0.05], S::BLACK_IRON).draw(F::Front, |t, _| t.rect(2, 2, t.w - 4, t.h - 4, [220, 96, 24, shine(0.9)]));
    k.part("hatch", [c[0] - 0.19, 0.54, c[2] - 0.415], |k| { k.cube([0.19, 0.0, 0.0], [0.37, 0.31, 0.028], S::BLACK_IRON).vents(F::Front, [0.08, 0.06], [0.03, 0.18], [0.06, 0.0], [4, 1], [236, 120, 30, shine(0.9)]); k.lathe([0.35, 0.0, -0.02], [0.0, 0.0, -1.0], &[[0.010, 0.0], [0.010, 0.03], [0.024, 0.04], [0.010, 0.07]], 6, brass); k.tube([0.0, -0.14, 0.0], [0.0, 0.14, 0.0], 0.014, 5, S::STEEL); });
    let _ = s;
}

/// The glass: what goes by, not quite sharp; and whoever stands before it, if nothing goes by.
fn glass(k: &mut Bench, s: &Spec, brass: Stuff) {
    let black = s.house == 1;
    k.tube([VIEW[0], 0.05, VIEW[2] + 0.12], [VIEW[0], VIEW[1] - 0.44, VIEW[2] + 0.12], 0.040, 8, brass);
    k.lathe([VIEW[0], 0.04, VIEW[2] + 0.12], [0.0, 1.0, 0.0], &[[0.24, 0.0], [0.20, 0.05], [0.06, 0.12]], 9, S::BLACK_IRON);
    let at = glam::Affine3A::from_rotation_translation(Quat::from_rotation_y(-0.16), Vec3::from(VIEW));
    k.within(at, |k| {
        k.cube([0.0, 0.0, 0.07], [1.26, 1.04, 0.12], if black { S::BLACK_IRON } else { S::HIDE }).inlay(F::Front, 0.10, S::OIL.polish(0.3));
        for (a, b) in [([-0.62f32, 0.50f32], [0.62f32, 0.50f32]), ([-0.62, -0.50], [0.62, -0.50])] { k.beam([a[0], a[1], -0.01], [b[0], b[1], -0.01], 0.07, 0.05, brass); }
        for x in [-0.61f32, 0.61] { k.beam([x, -0.50, -0.01], [x, 0.50, -0.01], 0.05, 0.05, brass); }
        // (a hood over it, against the light)
        k.quad([Vec3::new(-0.66, 0.54, 0.02), Vec3::new(-0.62, 0.50, -0.26), Vec3::new(0.62, 0.50, -0.26), Vec3::new(0.66, 0.54, 0.02)], None, if black { S::RUBBER } else { S::HIDE });
        k.part("glass", [0.0, 0.0, 0.0], |k| { k.cube([0.0, 0.0, 0.004], [1.10, 0.88, 0.010], S::OIL.polish(0.6)); k.lamp([0.0, 0.0, -0.42], if black { [0.26, 0.36, 0.50] } else { [0.24, 0.48, 0.34] }, 2.6); });
        for (i, n) in SEEN.iter().enumerate() { k.part(n, [0.0, 0.0, -0.006], |k| { k.cube([0.0, 0.0, 0.0], [1.06, 0.84, 0.006], S::OIL).draw(F::Front, |t, _| paints(t, i, black)); }); }
        k.part("seen.gallery", [0.0, 0.0, -0.006], |k| { k.cube([0.0, 0.0, 0.0], [1.06, 0.84, 0.006], S::OIL).draw(F::Front, |t, _| paints(t, 10, black)); });
        k.part("seen.you", [0.0, 0.06, -0.012], |k| {
            let dark = Stuff::new(if black { [0x05070C, 0x070A10, 0x090C14, 0x0C1018, 0x0F141E, 0x121824] } else { [0x040806, 0x050B08, 0x070E0A, 0x09120D, 0x0B1610, 0x0E1A14] }, Weave::Cast).run(0.0).polish(0.0).edge(0.0);
            k.tube([0.0, 0.10, 0.0], [0.0, 0.10, -0.004], 0.085, 8, dark);
            k.plate([0.0, -0.17, 0.0], &[[-0.06, 0.20], [0.06, 0.20], [0.17, 0.13], [0.19, -0.22], [-0.19, -0.22], [-0.17, 0.13]], 0.004, dark);
        });
    });
}

const LINE_: [&str; N] = ["line0", "line1", "line2", "line3", "line4", "line5", "line6", "line7", "line8", "line9", "line10", "line11", "line12", "line13", "line14", "line15", "line16", "line17", "line18", "line19", "line20"];
/// The gallery, on the glass: the number that comes after the pictures.
const GALLERY: usize = 10;

/// Its parts, by number.
struct Comb { comb: Id, teeth: [Id; 4], roller: [Id; 2], line: [Id; N], last: Id, reel: Id, fire: usize, hatch: Id, light: usize, glass: usize, seen: [Id; 11], me: Id, reader: Id, lung: Id, chest: usize, cut: usize, at: Id, scrap: Id, you: Id,
    /// how far they are turned to the glass (or, below nothing, away from it); whether they need not look; whether they are there at all
    yaw: f32, gentle: bool, awake: bool }
impl Comb {
    fn of(rig: &Rig) -> Comb {
        let b = |n: &str| rig.bone(n);
        let l = |n: &str| { let b = rig.bone(n); rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0) };
        let mut seen = [0; 11];
        for (q, n) in seen.iter_mut().zip(SEEN) { *q = b(n); }
        seen[GALLERY] = b("seen.gallery");
        Comb { comb: b("comb"), teeth: [b("teeth0"), b("teeth1"), b("teeth2"), b("teeth3")], roller: [b("roller.a"), b("roller.b")], line: LINE_.map(b), last: b("last"), reel: b("reel"), fire: l("fire"), hatch: b("hatch"), light: l("light"), glass: l("glass"), seen, me: b("seen.you"), reader: b("reader"), lung: b("lung"), chest: l("lung"), cut: rig.arm("cut"), at: b("at.cut"), scrap: b("scrap"), you: b("you"), yaw: 0.0, gentle: false, awake: true }
    }
}
fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    throat::alive(rig, p, n, 0);
    robin::habit(rig, p, n);
    let q = Comb::of(rig);
    let (c, sd) = (n.clock, n.seed as u64);
    let m = &n.heads[0];
    let rest = |b: Id| Vec3::from(rig.bones[b as usize].rest.translation);
    let you = n.eyes.unwrap_or(Vec3::new(0.0, 1.55, -4.0));
    p.slide(q.you, you - rest(q.you));
    let free = n.t.is_none();
    let near = n.clocks.near;
    let u = if near >= 0.0 { near } else { (2.4 + near * 1.5).max(0.0) };
    // ---- the strings: something goes up them now and then, and comes down again; and once, all the way and back, for whoever has come
    let w = (c / 11.5 + sd as f32 * 0.21).fract() * 11.5;
    let hump = |x: f32, at: f32, wide: f32| { let d = ((x - at) / wide).abs(); if d < 1.0 { soft(1.0 - d) } else { 0.0 } };
    for (g, b) in q.teeth.into_iter().enumerate() {
        let i = g as f32;
        let run = hump(w, 0.4 + 0.17 * i, 0.16) + hump(w, 1.7 - 0.14 * i, 0.14) * 0.7;
        let gliss = if near >= 0.0 { hump(u, 0.20 + 0.075 * i, 0.10) + hump(u, 0.78 - 0.075 * i, 0.10) } else { 0.0 };
        p.slide(b, Vec3::NEG_Y * (0.065 * run + 0.085 * gliss) * n.rate + Vec3::Y * 0.004 * stir(c * 14.0, sd ^ (g as u64 + 5)) * (0.25 + run + gliss));
    }
    p.turn(q.comb, Vec3::X, stir(c * 0.3, sd ^ 11) * 1.4);
    p.turn(q.comb, Vec3::Z, stir(c * 0.26, sd ^ 12) * 1.4);
    // ---- the chest: it breathes, and holds its breath for a moment if somebody comes
    let air = 0.5 - 0.5 * (c * 1.35 + 0.35 * stir(c * 0.4, sd ^ 26)).cos();
    let held = if near >= 0.0 { soft(u / 0.4) * soft((3.2 - u) / 1.2) } else { 0.0 };
    let air = air * (1.0 - held) + held;
    p.grow[q.lung as usize] = Vec3::new(0.90 + 0.20 * air, 0.98 + 0.03 * air, 0.88 + 0.24 * air);
    p.lamp[q.chest] = 0.30 + 0.45 * air + 0.55 * held + 0.08 * stir(c * 9.0, sd ^ 27);
    // ---- the Reader: reads what comes by; and looks up, as one looks up at somebody one knows
    let looks = soft(u / 0.35) * if free { 1.0 } else { soft((2.6 - u) / 0.7) };
    let from = Vec3::new(1.76, 2.82, 0.62);
    let aim = |to: Vec3| { let d = to - from; ((-d.x).atan2(-d.z).to_degrees().clamp(-58.0, 58.0), d.y.atan2(d.x.hypot(d.z)).to_degrees().clamp(-34.0, 6.0)) };
    let every = 4.7 + (sd % 3) as f32 * 0.4;
    let seen = |i: i32| [Vec3::from(EYES), Vec3::from(PAST), Vec3::new(-0.3, 1.0, -1.1), Vec3::from(VIEW), Vec3::new(0.0, 1.5, -4.0), Vec3::new(2.4, 1.5, -3.0)][(crate::dice::mix(i as u64 ^ sd << 9) % if free { 6 } else { 3 }) as usize];
    let g = c / every;
    let (a, b) = (aim(seen(g.floor() as i32 - 1)), aim(seen(g.floor() as i32)));
    let k = soft(g.fract() * every / 0.7);
    let y = aim(you);
    let (yaw, pitch) = ((a.0 + (b.0 - a.0) * k) * (1.0 - looks) + y.0 * looks, (a.1 + (b.1 - a.1) * k) * (1.0 - looks) + y.1 * looks);
    p.turn(q.reader, Vec3::X, pitch * 0.8 + stir(c * 0.2, sd ^ 13) * 2.0);
    p.turn(q.reader, Vec3::Y, yaw * 0.85);
    p.turn(q.reader, Vec3::Z, 6.0 * m.glad.max(0.0) * looks + if m.fear > 0.5 { stir(c * 11.0, sd ^ 14) * 1.2 } else { 0.0 });
    // ---- the glass. Left to itself it shows something for a moment, and goes dark; if somebody comes, it is they who are on it, and they move as they move
    if free {
        let v = (c / 9.0 + sd as f32 * 0.37).fract() * 9.0;
        let one = (crate::dice::mix((c / 9.0 + sd as f32 * 0.37).floor() as i64 as u64 ^ 37) % 9) as usize;
        let old = v > 1.0 && v < 2.7;
        let on = u > 0.12;
        for (i, b) in q.seen.into_iter().enumerate() { if !(if on { i == GALLERY } else { old && i == one }) { p.grow[b as usize] = Vec3::splat(GONE); } }
        let d = you - Vec3::from(VIEW);
        let far = d.length().max(0.6);
        if on { p.slide(q.me, Vec3::new((d.x / far * 0.62).clamp(-0.36, 0.36), (0.10 - 0.02 * far).clamp(-0.06, 0.06), 0.0)); p.grow[q.me as usize] = Vec3::splat((3.4 / (far + 1.2)).clamp(0.45, 1.45)); } else { p.grow[q.me as usize] = Vec3::splat(GONE); }
        p.lamp[q.glass] = if on { 0.85 + 0.15 * stir(c * 9.0, sd ^ 15) } else if old { 0.45 + 0.25 * stir(c * 13.0, sd ^ 16) } else { 0.06 };
        // (one line hangs out between the rollers, from whoever was the last)
        for b in &q.line[1..] { p.grow[*b as usize] = Vec3::splat(GONE); }
        for b in [q.last, q.scrap] { p.grow[b as usize] = Vec3::splat(GONE); }
    }
    // ---- the fire; it is looked at, to see whether it burns
    let h = (c / 13.0 + sd as f32 * 0.43).fract() * 13.0;
    let peep = soft((h - 0.5) / 0.35).min(soft((2.2 - h) / 0.45));
    p.turn(q.hatch, Vec3::Y, 7.0 + 2.0 * stir(c * 1.3, sd ^ 17) + 62.0 * peep.max(0.0));
    p.lamp[q.fire] = 0.72 + 0.22 * stir(c * 6.0, sd ^ 18) + 0.10 * stir(c * 17.0, sd ^ 19) + 0.25 * peep.max(0.0);
    p.lamp[q.light] = 0.90 + 0.06 * stir(c * 3.0, sd ^ 20);
    p.turn(q.reel, Vec3::Z, stir(c * 0.3, sd ^ 21) * 5.0);
    // ---- the shears try the air
    p.slide(q.at, Vec3::new(stir(c * 0.4, sd ^ 22) * 0.05, stir(c * 0.35, sd ^ 23) * 0.04, stir(c * 0.45, sd ^ 24) * 0.05));
    let s = (c / 6.1 + sd as f32 * 0.11).fract() * 6.1;
    let snap = if s < 0.5 { (s / 0.25 - 1.0).abs() } else { 1.0 };
    let (at, way) = (Spot::On(q.at, Vec3::ZERO), Way::With(q.at, Vec3::new(0.2, -1.0, 0.25).normalize()));
    p.reach[q.cut] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: stir(c * 0.3, sd ^ 25) * 25.0, open: 0.55 * snap, shake: Vec3::ZERO });
}

// ------------------------------------------------------------------------------------------------ what it does

/// How far the paper has run, moment by moment, in metres: it may stop, and be wound back.
struct Feed(Vec<(f32, f32)>);
impl Feed {
    fn new(t: f32) -> Feed {
        Feed(vec![(t, 0.0)])
    }
    fn t(&self) -> f32 {
        self.0[self.0.len() - 1].0
    }
    /// It runs so far within so many seconds. Says when it has.
    fn runs(&mut self, secs: f32, metres: f32) -> f32 {
        let (t, s) = self.0[self.0.len() - 1];
        self.0.push((t + secs.max(0.02), (s + metres).max(0.0)));
        t + secs.max(0.02)
    }
    fn waits(&mut self, secs: f32) -> f32 {
        self.runs(secs, 0.0)
    }
}

/// They shut their eyes for a moment, or for longer.
fn blink(s: &mut Score, t: f32, long: f32, to: f32) {
    for e in 0..2 { s.lid(0, e, t, 0.09, Some(0.05)); s.lid(0, e, t + long, 0.15, Some(to)); }
}
fn speaks(s: &mut Score, t: f32, secs: f32, loud: f32) {
    let mut q = t;
    while q < t + secs { let v = loud * s.dice.range(0.3, 1.0); s.lips(0, q, 0.08, Some(v)); q += s.dice.range(0.10, 0.20); }
    s.lips(0, t + secs, 0.12, Some(0.0));
    s.lips(0, t + secs + 0.15, 0.0, None);
}

impl Comb {
    fn begins(&self, s: &mut Score) {
        for (i, b) in self.line.into_iter().enumerate() { if i > 0 { s.set(b, Dof::Size, -1.0); } }
        for b in [self.last, self.scrap, self.me] { s.set(b, Dof::Size, -1.0); }
        for b in self.seen { s.set(b, Dof::Size, -1.0); }
        s.mine_lamp(self.glass);
        s.lamp(self.glass, 0.0, 0.01, 0.06);
        s.mine_lamp(self.fire);
        s.lamp(self.fire, 0.0, 0.01, 0.8);
        s.rests(self.cut, Spot::On(self.at, Vec3::ZERO), Way::With(self.at, Vec3::new(0.2, -1.0, 0.25).normalize()));
    }
    /// The comb comes down on them, and the needles go in: by fours, from the outside, or all at once. From then on only their eyes are their own. Says when they are in.
    fn enters(&self, s: &mut Score, rig: &Rig, j: &Job, m: &Hands, t0: f32) -> f32 {
        let e = *s.dice.pick(&[Ease::Oil, Ease::Stalk, Ease::Soft, Ease::Notch(3)]);
        s.sees(0, t0 - 0.3, Some(Spot::On(self.comb, Vec3::NEG_Y * 0.2)));
        let t = s.go(self.comb, Dof::Y, t0, m.secsish(1.6), -DOWN, e);
        s.hum_to(t0, m.secsish(1.6), "arm.on.mill.winder", Spot::On(self.comb, Vec3::ZERO), [0.30, 0.20], [1.0, 0.8]);
        s.cue(t - 0.4, What::Dread(0.25));
        let mut order = [[0usize, 1, 2, 3], [3, 2, 1, 0], [0, 3, 1, 2], [1, 2, 0, 3]][s.dice.below(4)];
        if s.dice.chance(0.2) { order.swap(0, 2); }
        let step = if m.cruel < 0.3 { 0.04 } else { m.secsish(s.dice.range(0.22, 0.5)) };
        s.sound(t, "arm.mill.comb", Spot::On(self.comb, Vec3::NEG_Y * 0.2), 0.5, 1.0);
        let mut u = t + 0.1;
        let (neck, yaw) = (rig.at("robin.neck"), Quat::from_rotation_y(self.yaw));
        s.perch(0, t0 + 0.2, m.secsish(0.7), neck, yaw, if m.cruel > 0.6 { Ease::Snap } else { Ease::Soft });
        s.go(self.comb, Dof::RY, t0 + 0.2, m.secsish(0.7), self.yaw.to_degrees(), Ease::Soft);
        for (i, g) in order.into_iter().enumerate() {
            // (one of them bends, now and then, and goes in all the same)
            let bent = s.dice.chance(0.10 + 0.2 * m.worn);
            if bent { s.go(self.teeth[g], Dof::Y, u, 0.14, -0.03, Ease::Hit); s.go(self.teeth[g], Dof::RZ, u + 0.14, 0.2, 9.0, Ease::Out); s.sound(u + 0.16, "arm.mill.squeak", Spot::On(self.teeth[g], Vec3::ZERO), 0.35, 1.3); s.say(u + 0.4, Voice::Head, "bends"); u += 0.5; }
            s.go(self.teeth[g], Dof::Y, u, 0.20, -0.095, if i == 3 { Ease::Stalk } else { Ease::Hit });
            s.sound(u + 0.16, if i == 0 { "arm.mill.ribs" } else { "arm.mill.needle" }, Spot::On(self.teeth[g], Vec3::NEG_Y * 0.25), 0.4, 0.9 + 0.08 * g as f32);
            s.sound(u + 0.18, "arm.mill.note", Spot::at([0.4, 3.6, 1.0]), 0.22, 0.7 + 0.13 * g as f32);
            s.cue(u + 0.18, What::Hurt(0.12));
            let x = [0.05f32, 0.02, -0.02, -0.05][g];
            s.perch(0, u + 0.14, 0.07, neck.off([0.0, -0.006, 0.0]), yaw * Quat::from_rotation_z(x), Ease::Hit);
            s.perch(0, u + 0.24, 0.18, neck, yaw, Ease::Soft);
            if j.awake { for e in 0..2 { s.lid(0, e, u + 0.14, 0.05, Some(if (e + g) % 2 == 0 { 0.15 } else { 0.6 })); s.lid(0, e, u + 0.30, 0.12, Some(1.05)); } s.power(0, u + 0.15, 0.03, Some(1.5)); s.power(0, u + 0.22, 0.10, Some(1.0)); }
            u += step + 0.08;
        }
        s.fight(0, u, 0.3, 0.10);
        if self.gentle { s.say(u, Voice::Head, "shut"); self.lids(s, u + 0.7, 0.7, 0.0); return u + 0.8; }
        u + 0.25
    }
    /// Out they come again, and up it goes. Whoever it was lets their head sink by a hair.
    fn leaves(&self, s: &mut Score, rig: &Rig, m: &Hands, t: f32) -> f32 {
        for (g, b) in self.teeth.into_iter().enumerate() { let l = s.dice.range(0.0, 0.25); s.go(b, Dof::Y, t + l, 0.22, 0.0, Ease::Out); s.go(b, Dof::RZ, t + l, 0.3, 0.0, Ease::Soft); s.sound(t + l, "arm.mill.note", Spot::at([0.4, 3.6, 1.0]), 0.18, 1.2 - 0.12 * g as f32); }
        let neck = rig.at("robin.neck");
        if self.gentle { for e in 0..2 { s.lid(0, e, t + 0.5, 0.6, Some(1.0)); } }
        s.go(self.comb, Dof::RY, t + 0.9, 0.7, 0.0, Ease::Soft);
        s.perch(0, t + 0.2, 0.7, neck, Quat::from_rotation_y(self.yaw * 0.5) * Quat::from_rotation_x(-0.07), Ease::Soft);
        s.perch(0, t + 1.4, 0.6, neck, Quat::IDENTITY, Ease::Soft);
        s.fight(0, t + 0.6, 0.8, 0.35);
        s.go(self.comb, Dof::Y, t + 0.35, m.secsish(1.3), 0.0, Ease::Oil)
    }
    /// Lay the paper along its way, line by line, as far as it has run. `kept`: on to the reel; `back`: out of it, and into them.
    fn strip(&self, s: &mut Score, rig: &Rig, f: &Feed, kept: bool, back: bool) {
        let w = way(kept);
        let mut at: Vec<(Vec3, Quat)> = (0..w.len()).map(|i| (w[i].0, lies(&w, i))).collect();
        if back { at.reverse(); }
        let mut sum = vec![0.0f32];
        for p in at.windows(2) { sum.push(sum[sum.len() - 1] + p[0].0.distance(p[1].0)); }
        let (long, round) = (sum[sum.len() - 1], N as f32 * PITCH);
        let place = |u: f32| { let k = sum.partition_point(|q| *q <= u).clamp(1, sum.len() - 1); let x = ((u - sum[k - 1]) / (sum[k] - sum[k - 1])).clamp(0.0, 1.0); (at[k - 1].0.lerp(at[k].0, x), at[k - 1].1.slerp(at[k].1, x)) };
        for (i, b) in self.line.into_iter().enumerate() {
            if i == 0 { s.set(b, Dof::Size, -1.0); }
            let mut out = false;
            for q in f.0.windows(2) {
                let ((t0, s0), (t1, s1)) = (q[0], q[1]);
                if (s1 - s0).abs() < 1e-4 { continue; }
                let mut laps: Vec<i32> = (0..=((s0.max(s1) / round) as i32 + 1)).collect();
                if s1 < s0 { laps.reverse(); }
                for lap in laps {
                    let from = i as f32 * PITCH + lap as f32 * round;
                    let (a, z) = (s0 - from, s1 - from);
                    if a.max(z) <= 0.0 || a.min(z) >= long { continue; }
                    let when = |u: f32| t0 + (t1 - t0) * ((u - a) / (z - a)).clamp(0.0, 1.0);
                    let (u0, u1) = (a.clamp(0.0, long), z.clamp(0.0, long));
                    let start = when(u0);
                    if !out { let p = place(u0); s.rides(rig, b, (start - 0.02).max(0.0), 0.01, Spot::At(p.0), p.1, Ease::Line, [0.0; 3]); s.go(b, Dof::Size, start, 0.02, 0.0, Ease::Line); out = true; }
                    let mut mid: Vec<f32> = sum.iter().copied().filter(|q| *q > u0.min(u1) + 1e-3 && *q < u0.max(u1) - 1e-3).collect();
                    if u1 < u0 { mid.reverse(); }
                    mid.push(u1);
                    let mut t = start;
                    for u in mid { let (p, e) = (place(u), when(u)); s.rides(rig, b, t, (e - t).max(0.01), Spot::At(p.0), p.1, Ease::Line, [0.0; 3]); t = e; }
                    if u1 <= 0.0 || u1 >= long { s.go(b, Dof::Size, t, 0.02, -1.0, Ease::Line); out = false; }
                }
            }
            if out { let t = s.long; s.go(b, Dof::Size, t - 0.35, 0.02, -1.0, Ease::Line); }
        }
        // ---- the rollers go with it, and one hears it
        for q in f.0.windows(2) {
            let v = (q[1].1 - q[0].1) / (q[1].0 - q[0].0) * if back { -1.0 } else { 1.0 };
            for (b, d) in self.roller.into_iter().zip([-1.0f32, 1.0]) { s.spin(b, Vec3::X, q[0].0, 0.10, d * v / (std::f32::consts::TAU * 0.030)); }
            if kept { s.spin(self.reel, Vec3::Z, q[0].0, 0.15, v / (std::f32::consts::TAU * 0.10)); }
            if v.abs() > 0.01 { s.hum(q[0].0, q[1].0 - q[0].0, "arm.on.mill.ticker", Spot::at(PAST), 0.35, 0.8 + v.abs()); if !kept { s.hum(q[0].0, q[1].0 - q[0].0, "arm.on.mill.paper", Spot::at([-0.8, 1.0, -1.1]), 0.25, 1.0); } }
        }
        let end = f.t();
        for b in self.roller { s.spin(b, Vec3::X, end, 0.2, 0.0); }
        if kept { s.spin(self.reel, Vec3::Z, end, 0.4, 0.0); }
    }
    /// Line by line the strings draw it out of them: one set of needles lets go by a finger's breadth, and goes in again, and then another. They read, and their lips go along.
    fn plays(&self, s: &mut Score, f: &Feed, back: bool) {
        let mut g = s.dice.below(4);
        s.lamp(self.chest, f.0[0].0, 0.6, 1.4);
        s.lamp(self.chest, f.t(), 0.8, 1.0);
        for q in f.0.windows(2) {
            let v = (q[1].1 - q[0].1).abs() / (q[1].0 - q[0].0);
            if v < 0.05 { continue; }
            let one = (PITCH * 0.55 / v).clamp(0.16, 0.42);
            let mut t = q[0].0;
            while t + one < q[1].0 {
                g = (g + [1, 3, 1, 2][s.dice.below(4)]) % 4;
                let up = s.dice.range(0.030, 0.052);
                let b = self.teeth[g];
                if back { s.go(b, Dof::Y, t, one * 0.35, -0.095 - up * 0.6, Ease::Hit); s.go(b, Dof::Y, t + one * 0.4, one * 0.6, -0.095, Ease::Soft); } else { s.go(b, Dof::Y, t, one * 0.45, -0.095 + up, Ease::Out); s.go(b, Dof::Y, t + one * 0.5, one * 0.4, -0.095, Ease::Hit); }
                if s.dice.chance(0.45) { let n = s.dice.range(0.7, 1.5); s.sound(t, "arm.mill.note", Spot::at([0.4, 3.6, 1.0]), 0.10, n); s.lamp(self.chest, t, 0.05, 2.4); s.lamp(self.chest, t + 0.06, 0.30, 1.4); }
                t += one;
            }
        }
    }
    /// How far their lids are open from then on; if they need not look, they are shut.
    fn lids(&self, s: &mut Score, t: f32, long: f32, to: f32) {
        if self.awake { for e in 0..2 { s.lid(0, e, t, long, Some(if self.gentle { 0.03 } else { to })); } }
    }
    fn feels(&self, s: &mut Score, t: f32, long: f32, what: Feeling, much: f32) {
        if self.awake { s.shows(0, t, long, what, if self.gentle { much * 0.5 } else { much }); }
    }
    /// The glass shows this from now on. `now` is what is on it.
    fn shows(&self, s: &mut Score, now: &mut Option<usize>, t: f32, what: Option<usize>, light: f32) {
        let one = |s: &mut Score, i: usize, on: bool| { s.go(self.seen[i], Dof::Size, t, 0.01, if on { 0.0 } else { -1.0 }, Ease::Line); if i == GALLERY { s.go(self.me, Dof::Size, t, 0.01, if on { 0.0 } else { -1.0 }, Ease::Line); } };
        if *now == what { return; }
        if let Some(i) = *now { one(s, i, false); }
        if let Some(i) = what {
            one(s, i, true);
            s.sound(t, "arm.mill.leaf", Spot::at(VIEW), 0.25, 1.0);
            // (one sees it on them before one has made out what it is)
            let (f, x) = match i { HOOKS | GALLERY => (Feeling::Fear, 0.6), DOG | WEDDING => (Feeling::Joy, 0.8), KITCHEN | DOOR => (Feeling::Joy, 0.45), FACE_ => (Feeling::Joy, 0.9), FIRST => (Feeling::Surprise, 0.8), HAND | STAIRS => (Feeling::Surprise, 0.4), _ => (Feeling::Grief, 0.7) };
            if light > 0.5 && i != BURNT { self.feels(s, t + 0.05, 1.6, f, x); }
        }
        let light = if self.gentle { light * 0.4 } else { light };
        s.lamp(self.glass, t, 0.03, light * 0.55);
        s.lamp(self.glass, t + 0.05, 0.25, light);
        *now = what;
    }
    /// It is gone from the glass as film burns: a hole with a bright edge, and dark. Something goes up the pipe.
    fn burns(&self, s: &mut Score, now: &mut Option<usize>, t: f32, long: f32) {
        self.shows(s, now, t, Some(BURNT), 0.9);
        self.shows(s, now, t + long, None, 0.05);
        // ---- for as long as it takes one knows that it goes; and then one does not
        self.feels(s, t, 0.35, Feeling::Grief, 0.8);
        self.feels(s, t + 0.40, 1.3, Feeling::Nothing, 1.0);
        s.lamp(self.fire, t, 0.08, 1.7);
        s.lamp(self.fire, t + 0.5, 0.9, 0.8);
        s.sound(t, "arm.mill.stove", Spot::at([-1.1, 0.8, -1.0]), 0.5, 1.0);
        s.fx(t, 0.7, Fx::Fire, Spot::at([-1.02, 0.80, -1.02]), [0.1, 1.0, 0.0], 0.45);
        s.fx(t + 0.1, 1.4, Fx::Embers, Spot::at([-1.02, 0.86, -1.02]), [0.0, 1.0, -0.1], 1.4);
    }
    /// They read: from line to line, a little ahead, and back.
    fn reads(&self, s: &mut Score, t: f32, secs: f32) {
        if self.gentle || !self.awake { return; }
        if s.dice.chance(0.6) { let l = s.dice.range(0.10, 0.20); speaks(s, t + 0.2, secs * 0.6, l); }
        let mut q = t;
        let mut i = 0;
        while q < t + secs { let d = [0.05f32, -0.04, 0.06, -0.05][i % 4]; s.sees(0, q, Some(Spot::at([PAST[0] + d, PAST[1] + 0.05 - 0.05 * (i % 3) as f32, PAST[2] - d]))); q += s.dice.range(0.22, 0.48); i += 1; }
        if s.dice.chance(0.5) { let u = t + secs * s.dice.range(0.3, 0.8); blink(s, u, 0.12, 1.0); }
    }
    /// One second sticks, and runs five times: the paper to and fro, the picture, their eyes, and what they were just saying.
    fn sticks(&self, s: &mut Score, now: &mut Option<usize>, f: &mut Feed, c: f32) -> f32 {
        let was = *now;
        s.say(f.t() + 0.05, Voice::Victim, "sticks");
        for i in 0..4 + (c > 0.5) as i32 {
            let t = f.runs(0.34, 0.12);
            if self.awake { speaks(s, t - 0.34, 0.30, 0.4); s.sees(0, t - 0.34, Some(Spot::at([PAST[0], PAST[1] + 0.06, PAST[2]]))); s.sees(0, t - 0.12, Some(Spot::at([PAST[0], PAST[1] - 0.10, PAST[2]]))); }
            self.shows(s, now, t, None, 0.25);
            s.sound(t, "arm.mill.stick", Spot::at([0.27, 2.0, -0.6]), 0.5, 1.0 + 0.03 * i as f32);
            s.power(0, t, 0.02, Some(0.55));
            s.power(0, t + 0.09, 0.06, Some(1.0));
            let t = f.runs(0.10, -0.12);
            self.shows(s, now, t, was, 0.9);
        }
        self.feels(s, f.t(), 0.6, Feeling::Fear, 0.5);
        f.runs(0.3, 0.14)
    }
    /// The fire has gone out. Until it burns again one line stands still before their eyes, and they may look at it.
    fn goes_out(&self, s: &mut Score, h: &mut Hand, f: &mut Feed, m: &Hands) -> f32 {
        let t = f.t();
        s.lamp(self.fire, t - 0.2, 0.35, 0.02);
        s.sound(t - 0.1, "arm.mill.hiss", Spot::at([-1.1, 0.8, -1.0]), 0.5, 0.8);
        s.fx(t, 2.2, Fx::Smoke, Spot::at([-1.02, 0.84, -1.02]), [0.0, 0.8, -0.1], 0.7);
        s.say(t + 0.4, Voice::Head, "out");
        if self.awake && !self.gentle { s.sees(0, t + 0.3, Some(Spot::at(PAST))); s.sees(0, t + 1.5, Some(Spot::at(VIEW))); self.lids(s, t + 0.3, 0.4, 1.15); }
        self.feels(s, t + 0.6, 2.2, Feeling::Joy, 0.7);
        // ---- it pokes about in it with the shears, once in vain
        h.t = h.t.max(t + 0.5);
        let door = Spot::at([-1.02, 0.92, -1.06]);
        s.point(h, Way::dir([-0.30, -1.0, 0.25]), 0.4);
        s.to(h, door.off([0.06, 0.24, -0.06]), m.secsish(0.6), Ease::Soft);
        for i in 0..2 {
            s.to(h, door, 0.18, Ease::Hit);
            s.sound(h.t, "arm.mill.stove", door, 0.3 + 0.3 * i as f32, 1.4);
            s.fx(h.t, 0.25, Fx::Sparks, door, [0.2, 1.0, -0.2], 0.3);
            if i == 0 { s.to(h, door.off([0.05, 0.18, -0.05]), 0.3, Ease::Out); s.wait(h, 0.35); }
        }
        let lit = h.t;
        s.lamp(self.fire, lit, 0.06, 2.0);
        s.lamp(self.fire, lit + 0.4, 0.8, 0.8);
        s.fx(lit, 0.6, Fx::Fire, door, [0.1, 1.0, 0.0], 0.6);
        s.to(h, Spot::at([-0.70, 1.42, -1.42]), 0.4, Ease::Out);
        self.lids(s, lit, 0.4, 1.0);
        f.waits(lit - t + 0.4)
    }
    /// The shears come and take a piece off, over the light.
    fn snips(&self, s: &mut Score, h: &mut Hand, m: &Hands, x: f32) {
        let at = Spot::at([x, 1.06, -1.13]);
        s.point(h, Way::dir([0.12, -1.0, 0.34]), 0.3);
        s.open(h, 1.0, 0.2, Ease::Soft);
        s.to(h, at.off([0.0, 0.14, -0.04]), m.secsish(0.34), Ease::Soft);
        s.to(h, at, m.secsish(0.16), Ease::Oil);
        s.open(h, 0.0, 0.08, Ease::Hit);
        s.sound(h.t + 0.04, "arm.mill.snip", at, 0.55, s.dice.clone().range(0.95, 1.1));
        s.wait(h, 0.10);
        s.to(h, at.off([-0.03, 0.12, -0.05]), m.secsish(0.2), Ease::Out);
    }
    /// It keeps one: holds it up, has a look at it against the light, and lets it go after the others after all.
    fn keeps_one(&self, s: &mut Score, h: &mut Hand, m: &Hands) {
        s.go(self.scrap, Dof::Size, h.t - 0.2, 0.02, 0.0, Ease::Line);
        s.over(h, Spot::at([-0.52, 1.72, -1.30]), m.secsish(0.6), Ease::Soft, [0.0, 0.0, -0.08]);
        s.roll(h, 160.0, m.secsish(0.9), Ease::Soft);
        s.say(h.t, Voice::Head, "reads");
        let w = m.secsish(0.9 + 0.9 * m.cruel);
        s.wait(h, w);
        s.sees(0, h.t - w, Some(Spot::On(self.scrap, Vec3::ZERO)));
        s.roll(h, 0.0, 0.4, Ease::Soft);
        if m.cruel < 0.75 && s.dice.chance(0.4) {
            // ---- under the seat of the first stool, quickly; there are more of them there
            let seat = Spot::at([-0.97, 0.52, -1.80]);
            s.say(h.t, Voice::Head, "pocket");
            s.point(h, Way::dir([-0.1, -1.0, -0.2]), 0.4);
            s.over(h, seat.off([0.02, 0.22, 0.10]), m.secsish(0.55), Ease::Soft, [0.0, 0.05, -0.10]);
            s.to(h, seat, 0.22, Ease::Oil);
            s.go(self.scrap, Dof::Size, h.t, 0.15, -1.0, Ease::Soft);
            s.sound(h.t, "arm.mill.rustle", seat, 0.35, 1.1);
            s.wait(h, 0.25);
            s.to(h, seat.off([0.0, 0.35, 0.12]), 0.4, Ease::Out);
            s.point(h, Way::dir([0.12, -1.0, 0.34]), 0.4);
            return;
        }
        s.to(h, Spot::at([-0.96, 1.16, -1.08]), m.secsish(0.5), Ease::Soft);
        s.go(self.scrap, Dof::Y, h.t, 0.35, -0.30, Ease::Drop);
        s.go(self.scrap, Dof::Size, h.t + 0.35, 0.02, -1.0, Ease::Line);
        s.fx(h.t + 0.35, 0.8, Fx::Embers, Spot::at([-1.02, 0.86, -1.02]), [0.0, 1.0, 0.0], 0.8);
        s.wait(h, 0.4);
    }
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = robin::Robin::of(rig);
    let c = j.cruel;
    let mut q = Comb::of(rig);
    q.awake = j.awake;
    // ---- one turns them away from it, and lets them shut their eyes; another turns them so that they have to see
    q.gentle = j.option < 4 && c < 0.35 && s.dice.chance(0.65);
    q.yaw = if j.option >= 4 { 0.22 } else if c < 0.35 { -s.dice.range(0.22, 0.42) } else if c > 0.6 { s.dice.range(0.20, 0.42) } else { s.dice.range(-0.08, 0.12) };
    q.begins(&mut s);
    let t = d.comes(&mut s, rig, j);
    s.sees(0, 0.0, Some(Spot::On(q.reader, Vec3::new(0.0, 0.35, -0.2))));
    if !j.awake { s.power(0, 0.0, 0.0, Some(0.0)); for e in 0..2 { s.lid(0, e, 0.0, 0.0, Some(0.25)); } }
    s.say(t - 0.3, Voice::Head, "hello");
    let worn = s.dice.range(0.1, 0.5);
    let m = Hands::new(c, worn, 1.35 - 0.5 * c);
    let t = q.enters(&mut s, rig, j, &m, t - 0.35 + 0.8 * (c - 0.4).max(0.0));
    let t = match j.option { 0 => days(&mut s, rig, &q, j, &m, t), 1 => one_person(&mut s, rig, &q, j, &m, t), 2 => but_the_work(&mut s, rig, &q, j, &m, t), 3 => to_the_name(&mut s, rig, &q, j, &m, t), 4 => showing(&mut s, rig, &q, j, &m, t), _ => wound_back(&mut s, rig, &q, j, &m, t) };
    let t = q.leaves(&mut s, rig, &m, t);
    for e in 0..2 { s.lid(0, e, t + 0.4, 0.0, None); }
    let e = d.goes(&mut s, t - 0.1);
    s.sound(e - 0.45, "arm.mill.clip", Spot::On(d.cup, Vec3::Y * 0.1), 0.8, 1.0);
    s.done()
}

/// By rule: what they have seen here. The hooks; the gallery; and whoever stood there.
fn days(s: &mut Score, rig: &Rig, q: &Comb, j: &Job, m: &Hands, t0: f32) -> f32 {
    let c = j.cruel;
    let mut now = None;
    let mut cut = s.hand_at(q.cut, t0);
    let mut f = Feed::new(t0);
    let v = 0.46 - 0.14 * c;
    let long = s.dice.range(2.2, 3.2);
    let t = f.runs(long, long * v);
    q.shows(s, &mut now, t0 + 0.4, Some(HOOKS), 0.9);
    q.reads(s, t0 + 0.7, long);
    s.say(t0 + 0.9, Voice::Victim, "goes");
    if j.awake { speaks(s, t0 + 0.9, 1.2, 0.35); }
    if c > 0.4 { s.say(t0 + 2.2, Voice::Head, "reads"); }
    // (one line sticks, and is smoothed with the flat of the shears; or it runs on)
    let mut t = t;
    let odd = s.dice.weighted(&[1.0, 0.8, 0.8]);
    if odd == 1 { t = q.sticks(s, &mut now, &mut f, c); }
    let long = s.dice.range(2.0, 3.0);
    q.shows(s, &mut now, t + 0.2, Some(GALLERY), 1.0);
    q.reads(s, t, long * 0.5);
    if !q.gentle { s.sees(0, t + long * 0.55, Some(Spot::On(q.you, Vec3::ZERO))); s.say(t + long * 0.6, Voice::Victim, "you"); if j.awake { speaks(s, t + long * 0.6, 1.0, 0.4); } }
    let mut e = f.runs(long, long * v);
    if odd == 2 { e = q.goes_out(s, &mut cut, &mut f, m); }
    while cut.t < e - 0.4 { q.snips(s, &mut cut, m, -0.46); let w = s.dice.range(0.3, 1.3); s.wait(&mut cut, w); }
    // ---- and they have not seen any of it
    q.burns(s, &mut now, e, 0.5);
    s.deed(e + 0.2, Deed::Wipe(0.05));
    s.sees(0, e + 0.3, None);
    if j.awake && !q.gentle { blink(s, e + 0.25, 0.35, 1.0); }
    let t = f.runs(1.6, 2.5 * v);
    s.home(&mut cut, 0.8);
    s.say(e + 1.0, Voice::Head, "done");
    if j.awake { s.sees(0, e + 1.5, Some(Spot::On(q.reader, Vec3::new(0.0, 0.35, -0.2)))); }
    s.end(t + 0.2);
    q.strip(s, rig, &f, false, false);
    q.plays(s, &f, false);
    t
}

/// "Who is it you think of?" And then that one is cut out, wherever they come.
fn one_person(s: &mut Score, rig: &Rig, q: &Comb, j: &Job, m: &Hands, t0: f32) -> f32 {
    let c = j.cruel;
    let reader = Spot::On(q.reader, Vec3::new(0.0, 0.35, -0.2));
    let mut now = None;
    let mut cut = s.hand_at(q.cut, t0 + 2.0);
    s.sees(0, t0, Some(reader));
    s.say(t0 + 0.2, Voice::Head, "who");
    s.deed(t0 + 1.2, Deed::Ask);
    s.sees(0, t0 + 1.4, Some(Spot::at([0.2, 0.8, -2.6])));
    // (they ought not to think of anybody now. One cannot do that)
    let t = t0 + 2.6 + 1.6 * c;
    s.say(t - 0.4, Voice::Victim, "thinks");
    if j.awake { speaks(s, t - 0.4, 0.6, 0.25); }
    q.shows(s, &mut now, t, Some(FACE_), 1.0);
    if !q.gentle { s.sees(0, t + 0.4, Some(Spot::at(VIEW))); }
    let mut f = Feed::new(t0);
    f.waits(t - t0 + 0.8 + c);
    // ---- it runs, and wherever that face comes it stops; a snip; and on
    let mut others = vec![DOOR, KITCHEN, STAIRS, DOG, WEDDING, HAND];
    s.dice.shuffle(&mut others);
    let times = 3 + s.dice.int(0, 1) + (c > 0.5) as i32;
    let v = 0.62 - 0.2 * c;
    let mut t = f.t();
    let odd = s.dice.weighted(&[1.2, 0.7, 0.7]) as i32;
    for i in 0..times {
        let long = s.dice.range(1.0, 2.0);
        q.shows(s, &mut now, t + 0.05, Some(others[i as usize % 6]), 0.85);
        q.reads(s, t, long);
        if i == 1 { s.say(t + 0.3, Voice::Victim, "goes"); if j.awake { speaks(s, t + 0.3, 1.0, 0.3); } }
        t = f.runs(long, long * v);
        q.shows(s, &mut now, t - 0.05, Some(FACE_), 1.0);
        if i == 1 && odd == 1 { t = q.sticks(s, &mut now, &mut f, c); }
        if i == 1 && odd == 2 { t = q.goes_out(s, &mut cut, &mut f, m); }
        // (now and then it winds back, to see it twice)
        if s.dice.chance(0.25 + 0.4 * c) { f.waits(0.5); t = f.runs(0.7, -0.22); if i == 0 { s.say(t, Voice::Head, "there"); } t = f.runs(0.6, 0.22); }
        let holds = 0.9 + 0.9 * c;
        s.sees(0, t - 0.2, Some(Spot::at(PAST)));
        if j.awake && !q.gentle && s.dice.chance(0.6) {
            // ---- they shut their eyes, so as not to have read it. It is read all the same
            blink(s, t, holds * 0.9, 1.0);
            s.cue(t, What::Dread(0.3));
        }
        cut.t = cut.t.max(t - 0.2);
        q.snips(s, &mut cut, m, -0.36);
        let e = cut.t;
        t = f.waits((e - t + 0.1).max(holds));
        q.burns(s, &mut now, t, 0.4);
        s.cue(t, What::Hurt(0.18));
        t = f.runs(0.5, 0.5 * v);
        if i == 0 && c > 0.35 { q.keeps_one(s, &mut cut, m); }
        s.sees(0, t, None);
    }
    s.deed(t, Deed::Wipe(0.15));
    s.home(&mut cut, 0.9);
    let t = f.runs(1.4, 1.4 * v);
    s.end(t + 0.2);
    q.strip(s, rig, &f, false, false);
    q.plays(s, &f, false);
    // ---- and it asks again
    s.sees(0, t + 0.3, Some(reader));
    s.say(t + 0.6, Voice::Head, "who");
    s.sees(0, t + 1.6, Some(Spot::at([0.2, 0.8, -2.6])));
    s.sees(0, t + 2.8, Some(Spot::On(q.you, Vec3::ZERO)));
    s.say(t + 3.0, Voice::Victim, "nobody");
    if j.awake { speaks(s, t + 3.0, 0.5, 0.25); }
    t + 3.8 + 0.8 * c
}

/// Everything goes but what the hands knew. There are no hands.
fn but_the_work(s: &mut Score, rig: &Rig, q: &Comb, j: &Job, m: &Hands, t0: f32) -> f32 {
    let c = j.cruel;
    let mut now = None;
    let mut cut = s.hand_at(q.cut, t0 + 1.0);
    let mut f = Feed::new(t0);
    let mut all = vec![DOOR, DOG, WEDDING, KITCHEN, FACE_, STAIRS, FIRST];
    s.dice.shuffle(&mut all);
    let keep = 2 + s.dice.below(3);
    let (odd, at_odds) = (s.dice.weighted(&[1.0, 0.8, 0.8]), 1 + s.dice.below(5));
    let v = 0.78 - 0.24 * c;
    let mut t = f.runs(0.8, 0.5 * v);
    s.say(t0 + 0.3, Voice::Head, "keep");
    for (i, w) in all.into_iter().enumerate() {
        let long = s.dice.range(1.1, 2.3) * (0.8 + 0.6 * c);
        q.shows(s, &mut now, t, Some(w), 0.9);
        q.reads(s, t, long);
        if i % 2 == 0 { s.say(t + 0.3, Voice::Victim, "goes"); if j.awake { speaks(s, t + 0.3, long * 0.6, 0.35); } }
        if s.dice.chance(0.4) { cut.t = cut.t.max(t); q.snips(s, &mut cut, m, -0.46); }
        t = f.runs(long, long * v);
        if i == at_odds { t = if odd == 1 { q.sticks(s, &mut now, &mut f, c) } else if odd == 2 { q.goes_out(s, &mut cut, &mut f, m) } else { t }; }
        if i + 1 == at_odds && c > 0.35 { cut.t = cut.t.max(t); q.keeps_one(s, &mut cut, m); }
        q.burns(s, &mut now, t, 0.30);
        t = f.runs(0.35, 0.35 * v);
        if i == keep {
            // ---- a hand. The paper stops; one set of needles is lifted out; that they may keep
            q.shows(s, &mut now, t, Some(HAND), 1.0);
            let g = s.dice.below(4);
            s.go(q.teeth[g], Dof::Y, t + 0.3, 0.3, -0.02, Ease::Soft);
            if !q.gentle { s.sees(0, t + 0.2, Some(Spot::at(VIEW))); }
            s.say(t + 0.6, Voice::Head, "hand");
            t = f.waits(2.2 + c);
            s.go(q.teeth[g], Dof::Y, t - 0.2, 0.2, -0.095, Ease::Hit);
            s.cue(t, What::Hurt(0.12));
            q.shows(s, &mut now, t, None, 0.05);
        }
        s.power(0, t, 0.6, Some(1.0 - 0.055 * i as f32));
        q.lids(s, t + 0.2, 0.5, 1.0 - 0.04 * i as f32);
    }
    s.deed(t, Deed::Wipe(0.70));
    s.home(&mut cut, 0.9);
    let t = f.runs(1.5, 1.5 * v);
    s.end(t + 0.2);
    q.strip(s, rig, &f, false, false);
    q.plays(s, &f, false);
    // ---- and what is left of them says what it always said, to whoever is there, and very nicely
    s.sees(0, t + 0.2, Some(Spot::On(q.you, Vec3::ZERO)));
    if j.awake { for e in 0..2 { s.lid(0, e, t + 0.4, 0.5, Some(1.0)); } }
    q.feels(s, t + 0.8, 3.4, Feeling::Joy, 0.9);
    s.power(0, t + 0.3, 0.5, Some(1.0));
    s.smile(0, t + 0.9, 0.5, Some(0.8));
    s.say(t + 1.3, Voice::Victim, "work");
    if j.awake { speaks(s, t + 1.3, 1.4, 0.5); }
    s.say(t + 3.4, Voice::Head, "done");
    s.smile(0, t + 4.4, 0.6, None);
    t + 3.9
}

/// Backwards, from today. The last line is what they were called first.
fn to_the_name(s: &mut Score, rig: &Rig, q: &Comb, j: &Job, m: &Hands, t0: f32) -> f32 {
    let c = j.cruel;
    let mut now = None;
    let mut cut = s.hand_at(q.cut, t0 + 1.5);
    let mut f = Feed::new(t0);
    let mut mid = vec![HAND, STAIRS, KITCHEN, DOG, WEDDING];
    s.dice.shuffle(&mut mid);
    let mut all = vec![HOOKS, GALLERY];
    all.extend(mid);
    all.extend([FACE_, DOOR, FIRST]);
    let n = all.len();
    let (odd, at_odds) = (s.dice.weighted(&[0.8, 0.8, 0.8]), 3 + s.dice.below(4));
    let mut t = f.runs(0.6, 0.3);
    s.say(t0 + 0.2, Voice::Head, "today");
    for (i, w) in all.into_iter().enumerate() {
        // (it goes more and more slowly: there was more in a day, then)
        let k = i as f32 / (n - 1) as f32;
        let long = (2.6 + 2.6 * k) * s.dice.range(0.8, 1.15) * (0.85 + 0.45 * c);
        let v = 0.52 - 0.30 * k;
        q.shows(s, &mut now, t, Some(w), 0.95);
        q.reads(s, t + 0.2, long * 0.6);
        if !q.gentle {
            if w == GALLERY { s.sees(0, t + long * 0.5, Some(Spot::On(q.you, Vec3::ZERO))); }
            if i % 3 == 2 { s.sees(0, t + long * 0.65, Some(Spot::at(VIEW))); }
        }
        match i { 1 | 3 | 5 | 7 => { s.say(t + 0.5, Voice::Victim, "goes"); if j.awake { speaks(s, t + 0.5, long * 0.4, 0.4 - 0.2 * k); } } 2 | 6 if c > 0.3 => s.say(t + 0.6, Voice::Head, "reads"), _ => {} }
        if s.dice.chance(0.45) { cut.t = cut.t.max(t + 0.2); q.snips(s, &mut cut, m, -0.42); if s.dice.chance(0.3 * c) { q.keeps_one(s, &mut cut, m); } }
        if w == FACE_ && c > 0.3 { t = f.runs(long * 0.5, long * 0.5 * v); f.runs(0.8, -0.2); t = f.runs(0.7, 0.2).max(t); s.cue(t, What::Dread(0.4)); t = f.runs(long * 0.5, long * 0.5 * v); } else { t = f.runs(long, long * v); }
        if i == at_odds { t = if odd == 1 { q.sticks(s, &mut now, &mut f, c) } else if odd == 2 { q.goes_out(s, &mut cut, &mut f, m) } else { t }; }
        q.burns(s, &mut now, t, 0.45);
        t = f.runs(0.5, 0.5 * v);
        q.lids(s, t, 0.8, 1.0 - 0.42 * k);
        s.power(0, t, 0.8, Some(1.0 - 0.45 * k));
        if i == n / 2 { s.deed(t, Deed::Wipe(0.5)); }
    }
    // ---- there is no more paper; and then there is one more line. It is red, and it stops before their eyes
    let blank = f.t() + 1.2 + c;
    s.end(blank + 0.2);
    f.runs(1.2, 1.6);
    q.strip(s, rig, &f, false, false);
    q.plays(s, &f, false);
    let w = way(false);
    let q0 = |i: usize| (Spot::At(w[i].0), lies(&w, i));
    s.go(q.last, Dof::Size, blank, 0.02, 0.0, Ease::Line);
    let mut u = blank;
    for i in 1..4 { let (p, r) = q0(i); u = s.rides(rig, q.last, u, 0.8, p, r, if i == 3 { Ease::Out } else { Ease::Line }, [0.0; 3]); }
    for b in q.roller { s.spin(b, Vec3::X, blank, 0.1, 1.6); s.spin(b, Vec3::X, u, 0.3, 0.0); }
    s.hum(blank, u - blank, "arm.on.mill.ticker", Spot::at(PAST), 0.3, 0.6);
    s.sees(0, blank + 0.8, Some(Spot::On(q.last, Vec3::ZERO)));
    if j.awake { for e in 0..2 { s.lid(0, e, u - 0.3, 0.6, Some(1.0)); } }
    q.feels(s, u - 0.2, 3.0, Feeling::Surprise, 0.5);
    s.power(0, u - 0.3, 0.6, Some(1.1));
    let ask = u + 0.8 + 0.8 * c;
    s.say(ask, Voice::Head, "call");
    let said = ask + 2.2 + 1.2 * c;
    s.say(said, Voice::Victim, "name");
    if j.awake { speaks(s, said, 0.6, 0.35); }
    s.cue(ask + 1.0, What::Dread(0.5));
    let kind = s.dice.chance(0.30 - 0.22 * c);
    let mut t = said + 1.6 + 1.2 * c;
    if kind {
        // ---- it stops at the name. It takes it back in between the rollers, and says nothing about it to anybody
        for i in [2usize, 1, 0] { let (p, r) = q0(i); t = s.rides(rig, q.last, t, 0.45, p, r, Ease::Line, [0.0; 3]); }
        s.go(q.last, Dof::Size, t, 0.02, -1.0, Ease::Line);
        s.say(t + 0.3, Voice::Head, "kept");
        s.sees(0, t + 0.2, Some(Spot::On(q.reader, Vec3::new(0.0, 0.35, -0.2))));
    } else {
        cut.t = cut.t.max(t - 0.4);
        for i in 4..w.len() { let (p, r) = q0(i); t = s.rides(rig, q.last, t, 0.34, p, r, Ease::Line, [0.0; 3]); }
        s.go(q.last, Dof::Size, t, 0.02, -1.0, Ease::Line);
        q.burns(s, &mut now, t, 0.6);
        // ---- it is a very small flame, for a name
        s.sees(0, t - 0.8, Some(Spot::at([-0.9, 0.9, -1.1])));
    }
    s.deed(t + 0.2, Deed::Wipe(1.0));
    s.power(0, t + 0.3, 0.8, Some(0.80));
    s.sees(0, t + 0.6, None);
    if j.awake { for e in 0..2 { s.lid(0, e, t + 0.4, 1.0, Some(0.80)); } }
    q.feels(s, t + 0.4, 4.6, Feeling::Nothing, 1.0);
    s.home(&mut cut, 0.9);
    s.say(t + 2.0, Voice::Head, "call");
    s.sees(0, t + 2.4, Some(Spot::On(q.reader, Vec3::new(0.0, 0.35, -0.2))));
    s.say(t + 4.2, Voice::Victim, if kind { "name" } else { "blank" });
    if j.awake { speaks(s, t + 4.2, 0.5, 0.2); }
    s.power(0, t + 5.0, 0.6, None);
    t + 5.0 + c
}

/// Tuesdays are weddings. Nothing is burnt; somebody calls out, and it is wound back a little.
fn showing(s: &mut Score, rig: &Rig, q: &Comb, j: &Job, m: &Hands, t0: f32) -> f32 {
    let c = j.cruel;
    let mut now = None;
    let glass = Spot::at(VIEW);
    let mut f = Feed::new(t0);
    let _ = m;
    s.lamp(q.fire, t0, 0.8, 0.35);
    s.lamp(q.light, t0, 0.8, 0.45);
    s.say(t0 + 0.2, Voice::Head, "tuesday");
    let v = 0.24;
    let mut t = f.runs(1.0, v);
    let mut first = vec![DOOR, STAIRS, KITCHEN, DOG];
    s.dice.shuffle(&mut first);
    for (i, w) in [first[0], WEDDING, first[1], WEDDING].into_iter().enumerate() {
        let long = if w == WEDDING { s.dice.range(4.5, 6.5) } else { s.dice.range(2.2, 3.4) };
        q.shows(s, &mut now, t, Some(w), 1.25);
        q.reads(s, t, long * 0.3);
        // (they see it as well; and they see who else is looking)
        s.sees(0, t + long * 0.35, Some(glass));
        if w == WEDDING { s.say(t + long * 0.3, Voice::Victim, "wedding"); if j.awake { speaks(s, t + long * 0.3, 1.3, 0.35); } }
        if s.dice.chance(0.6) { s.sees(0, t + long * 0.8, Some(Spot::at([-1.4 - 0.5 * (i % 2) as f32, 1.0, -1.86]))); }
        t = f.runs(long, long * v);
        if w == WEDDING {
            // ---- "Again!"
            for _ in 0..s.dice.int(1, 2) {
                s.say(t - 0.5, Voice::Watcher, "again");
                let was = now;
                q.shows(s, &mut now, t + 0.2, None, 0.35);
                let b = f.runs(0.9, -0.5);
                s.sound(t, "arm.mill.wind", Spot::On(q.reel, Vec3::ZERO), 0.4, 1.2);
                s.sees(0, t, Some(Spot::at(PAST)));
                q.shows(s, &mut now, b, was, 1.25);
                s.sees(0, b + 0.6, Some(glass));
                t = f.runs(2.0 + 0.8 * c, 0.5);
            }
        }
    }
    s.deed(t, Deed::Serve(0));
    q.shows(s, &mut now, t + 0.3, None, 0.06);
    s.lamp(q.fire, t, 0.8, 0.8);
    s.lamp(q.light, t, 0.8, 1.0);
    let t = f.runs(1.4, 1.4);
    s.say(t - 0.6, Voice::Head, "shown");
    s.sees(0, t - 0.8, Some(Spot::On(q.you, Vec3::ZERO)));
    s.end(t + 0.2);
    q.strip(s, rig, &f, true, false);
    q.plays(s, &f, false);
    t
}

/// A reel that somebody has kept is wound in again. It may break off in the middle of a sentence.
fn wound_back(s: &mut Score, rig: &Rig, q: &Comb, j: &Job, m: &Hands, t0: f32) -> f32 {
    let c = j.cruel;
    let _ = m;
    let mut now = None;
    let mut f = Feed::new(t0);
    s.say(t0 + 0.2, Voice::Head, "wound");
    s.power(0, t0, 0.5, Some(0.85));
    for e in 0..2 { s.lid(0, e, t0, 0.5, Some(0.72)); }
    let v = 0.40;
    let mut t = f.runs(2.0, 2.0 * v);
    s.sees(0, t0 + 0.8, Some(Spot::at(PAST)));
    let mut all = vec![DOG, KITCHEN, DOOR, STAIRS];
    s.dice.shuffle(&mut all);
    all.truncate(3);
    all.push(FACE_);
    for (i, w) in all.into_iter().enumerate() {
        let long = s.dice.range(2.2, 3.6);
        q.shows(s, &mut now, t, Some(w), 0.7 + 0.12 * i as f32);
        q.reads(s, t, long * 0.4);
        // ---- it comes back to them: one sees it in the eyes before it is on the glass
        s.power(0, t - 0.2, 0.25, Some(1.35));
        s.power(0, t + 0.3, 0.8, Some(0.90 + 0.04 * i as f32));
        for e in 0..2 { s.lid(0, e, t - 0.1, 0.2, Some(1.15)); s.lid(0, e, t + 0.8, 0.6, Some(0.80 + 0.06 * i as f32)); }
        s.sees(0, t + long * 0.45, Some(Spot::at(VIEW)));
        s.cue(t, What::Hurt(0.06));
        s.sound(t, "arm.mill.note", Spot::at([0.4, 3.6, 1.0]), 0.3, 0.8 + 0.1 * i as f32);
        q.feels(s, t - 0.1, 0.5, Feeling::Surprise, 0.9);
        q.feels(s, t + 0.5, long - 0.6, if i == 1 { Feeling::Grief } else { Feeling::Joy }, 0.9);
        if i != 1 { s.say(t + long * 0.5, Voice::Victim, if w == FACE_ { "knows" } else { "back" }); if j.awake { speaks(s, t + long * 0.5, long * 0.4, 0.4); } }
        t = f.runs(long, long * v);
        if i == 2 && s.dice.chance(0.25) {
            // ---- that is all there is on it. It breaks off
            s.sound(t, "arm.mill.tear", Spot::On(q.reel, Vec3::ZERO), 0.4, 1.5);
            q.shows(s, &mut now, t + 0.05, None, 0.05);
            s.say(t + 0.5, Voice::Victim, "breaks");
            s.sees(0, t + 0.3, Some(Spot::On(q.reel, Vec3::ZERO)));
            s.cue(t + 0.4, What::Dread(0.4));
            t = f.waits(1.2);
            break;
        }
    }
    s.deed(t - 0.6, Deed::Wipe(-0.70));
    q.shows(s, &mut now, t + 0.4, None, 0.06);
    s.sees(0, t + 0.3, Some(Spot::On(q.you, Vec3::ZERO)));
    for e in 0..2 { s.lid(0, e, t, 0.3, Some(1.0)); }
    let t = f.runs(1.6, 2.2);
    s.power(0, t, 0.4, None);
    s.say(t, Voice::Head, "home");
    s.end(t + 0.2);
    q.strip(s, rig, &f, true, true);
    q.plays(s, &f, true);
    t + 0.8 + 0.8 * c
}
