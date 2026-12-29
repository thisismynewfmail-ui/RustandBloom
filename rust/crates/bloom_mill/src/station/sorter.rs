//! Auntie, who says what becomes of everybody. An arch of long bones with a web of tendons behind it; in it a ring of vertebrae five metres across that turns like the
//! dial of a clock, and has teeth on the inside; in the middle of that somebody, held from behind and spread. Three arms run round on the ring. At its foot a jaw,
//! with six drums for teeth, one for each part of them; and out of the jaw, on a neck as long as three of theirs, she comes up to have a look. (-7; runs it: a head)
//!
//! `out.0`: the rail. `neck.0` is on her collar, and goes wherever she goes. `Job.kind` is the letter it comes to, in the order of [`LETTERS`]; `Job.many`, if it is not
//! nought, the six figures ([`figures`]); `Job.much` how well they speak for themselves (`plead`).

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Part, J};
use crate::dice::{mix, stir, Dice};
use crate::kit::{Id, F, P3};
use crate::paint::{Stuff, Tile, Weave};
use crate::phrases::Hands;
use crate::rig::{Cord, Join, Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Mat3, Quat};
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "sorter",
    name: "Auntie",
    sort: Sort::Station,
    room: [6.9, 5.5, 5.8],
    options: &[
        Choice { id: "full", name: "By every part", about: "Limb by limb, bent, tapped, listened to. Six figures and a letter.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "glance", name: "At a glance", about: "One turn of the ring. Wrong once in eight.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "wanted", name: "For an order", about: "Limb by limb against one that somebody has asked for.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "plead", name: "Tell Auntie why", about: "Twenty seconds. The lamp moves as they speak.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [2.45, 12.0, 2.0, 9.6],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Head, about: "next", temper: Temper::Fond, text: "Next, dears. Don't swing." },
    Line { who: Voice::Head, about: "next", temper: Temper::Exact, text: "Next. {no}." },
    Line { who: Voice::Head, about: "next", temper: Temper::Sour, text: "And another. They never stop." },
    Line { who: Voice::Head, about: "next", temper: Temper::Soft, text: "Who's next. No, don't tell me your name yet." },
    Line { who: Voice::Head, about: "next", temper: Temper::Keen, text: "Next, next. Come along." },
    Line { who: Voice::Head, about: "up", temper: Temper::Fond, text: "There you are. Let Auntie have a look at you." },
    Line { who: Voice::Head, about: "up", temper: Temper::Exact, text: "Keep still, please. It goes into the book as I find it." },
    Line { who: Voice::Head, about: "up", temper: Temper::Sour, text: "Well. Let's have it over." },
    Line { who: Voice::Head, about: "up", temper: Temper::Soft, text: "I'll be as quick as I can. It goes better if you don't look down." },
    Line { who: Voice::Head, about: "up", temper: Temper::Keen, text: "Oh, this is a nice one. Hold still. Hold still." },
    Line { who: Voice::Head, about: "nobody", temper: Temper::Any, text: "Nobody in. We shall manage." },
    Line { who: Voice::Head, about: "nobody", temper: Temper::Exact, text: "Switched off. It makes no difference to the figures." },
    Line { who: Voice::Head, about: "nobody", temper: Temper::Soft, text: "Asleep. Good. Stay there." },
    Line { who: Voice::Head, about: "arm.l", temper: Temper::Any, text: "Arm, left." },
    Line { who: Voice::Head, about: "arm.l", temper: Temper::Fond, text: "And the left one, dear. Give it here." },
    Line { who: Voice::Head, about: "arm.r", temper: Temper::Any, text: "Arm, right." },
    Line { who: Voice::Head, about: "arm.r", temper: Temper::Fond, text: "This is the one you waved with, isn't it?" },
    Line { who: Voice::Head, about: "arm.r", temper: Temper::Keen, text: "Right arm. Let it go loose. Looser." },
    Line { who: Voice::Head, about: "leg.l", temper: Temper::Any, text: "Leg, left." },
    Line { who: Voice::Head, about: "leg.l", temper: Temper::Fond, text: "Foot up, dear. There's a good horse." },
    Line { who: Voice::Head, about: "leg.r", temper: Temper::Any, text: "Leg, right." },
    Line { who: Voice::Head, about: "leg.r", temper: Temper::Soft, text: "The other foot. That's all I need of it." },
    Line { who: Voice::Head, about: "fist", temper: Temper::Any, text: "Make a fist, please. And open it." },
    Line { who: Voice::Head, about: "fist", temper: Temper::Fond, text: "How many have we got? One. Two. Three." },
    Line { who: Voice::Head, about: "fist", temper: Temper::Exact, text: "All the fingers, please. Separately." },
    Line { who: Voice::Head, about: "trunk", temper: Temper::Any, text: "Now the trunk." },
    Line { who: Voice::Head, about: "trunk", temper: Temper::Fond, text: "Breathe in. Oh, of course. Force of habit." },
    Line { who: Voice::Head, about: "trunk", temper: Temper::Keen, text: "Let's hear what's loose in there." },
    Line { who: Voice::Head, about: "listen", temper: Temper::Any, text: "Quiet now. I want to hear it." },
    Line { who: Voice::Head, about: "listen", temper: Temper::Fond, text: "Hush. There it is. Every one of you has it, and no two alike." },
    Line { who: Voice::Head, about: "listen", temper: Temper::Soft, text: "Let me listen for a moment. Nobody else is going to." },
    Line { who: Voice::Head, about: "head", temper: Temper::Any, text: "Chin up." },
    Line { who: Voice::Head, about: "head", temper: Temper::Fond, text: "Now let's see who we've got in here." },
    Line { who: Voice::Head, about: "head", temper: Temper::Exact, text: "The head. Look straight on." },
    Line { who: Voice::Head, about: "side", temper: Temper::Any, text: "And the other side." },
    Line { who: Voice::Head, about: "side", temper: Temper::Fond, text: "Who did your hair? Somebody has taken trouble with that." },
    Line { who: Voice::Head, about: "face", temper: Temper::Any, text: "Don't blink. I'm only counting." },
    Line { who: Voice::Head, about: "face", temper: Temper::Fond, text: "Look at me. No. At me, dear." },
    Line { who: Voice::Head, about: "face", temper: Temper::Exact, text: "The eyes are a pair. That's worth something." },
    Line { who: Voice::Head, about: "face", temper: Temper::Keen, text: "There's somebody in there. I can always tell." },
    Line { who: Voice::Head, about: "face", temper: Temper::Soft, text: "I'm sorry. I have to look. It's the only way I know." },
    Line { who: Voice::Head, about: "knock", temper: Temper::Any, text: "Hello? No. Nobody." },
    Line { who: Voice::Head, about: "none", temper: Temper::Any, text: "And where is that?" },
    Line { who: Voice::Head, about: "none", temper: Temper::Fond, text: "Have we lost something, dear?" },
    Line { who: Voice::Head, about: "none", temper: Temper::Exact, text: "Missing. That's a nought." },
    Line { who: Voice::Head, about: "0", temper: Temper::Any, text: "Nought." },
    Line { who: Voice::Head, about: "0", temper: Temper::Exact, text: "Nought. One can't give less." },
    Line { who: Voice::Head, about: "1", temper: Temper::Any, text: "One." },
    Line { who: Voice::Head, about: "1", temper: Temper::Fond, text: "One. Somebody hasn't been kind to that." },
    Line { who: Voice::Head, about: "1", temper: Temper::Sour, text: "One. Just look at it." },
    Line { who: Voice::Head, about: "2", temper: Temper::Any, text: "Two." },
    Line { who: Voice::Head, about: "2", temper: Temper::Fond, text: "Two. It was a four once, I can hear it." },
    Line { who: Voice::Head, about: "3", temper: Temper::Any, text: "Three." },
    Line { who: Voice::Head, about: "3", temper: Temper::Exact, text: "Three. No more, no less." },
    Line { who: Voice::Head, about: "3", temper: Temper::Fond, text: "Three, dear. That's nothing to cry about." },
    Line { who: Voice::Head, about: "4", temper: Temper::Any, text: "Four." },
    Line { who: Voice::Head, about: "4", temper: Temper::Keen, text: "Four. Somebody will want that." },
    Line { who: Voice::Head, about: "5", temper: Temper::Any, text: "Five." },
    Line { who: Voice::Head, about: "5", temper: Temper::Fond, text: "Five. Would you look at that. Five." },
    Line { who: Voice::Head, about: "5", temper: Temper::Keen, text: "Five. Don't anybody scratch it." },
    Line { who: Voice::Head, about: "less", temper: Temper::Any, text: "No. One less. I heard something." },
    Line { who: Voice::Head, about: "less", temper: Temper::Fond, text: "I was being nice. One less." },
    Line { who: Voice::Head, about: "more", temper: Temper::Any, text: "One more. I did that one an injustice." },
    Line { who: Voice::Head, about: "more", temper: Temper::Soft, text: "I'll make that one more. Nobody checks." },
    Line { who: Voice::Head, about: "sum", temper: Temper::Any, text: "Together it isn't much. Apart it comes to something." },
    Line { who: Voice::Head, about: "sum", temper: Temper::Exact, text: "As a whole, eleven. In pieces, two hundred and six." },
    Line { who: Voice::Head, about: "sum", temper: Temper::Fond, text: "You see, dear, you're worth far more when you're not all in one place." },
    Line { who: Voice::Head, about: "sum", temper: Temper::Sour, text: "As it hangs, not worth the chain. In pieces, yes." },
    Line { who: Voice::Head, about: "run", temper: Temper::Any, text: "Now we'll see." },
    Line { who: Voice::Head, about: "run", temper: Temper::Fond, text: "Now don't try to turn round. It's better if I tell you." },
    Line { who: Voice::Head, about: "run", temper: Temper::Keen, text: "I love this part. No, no. Eyes to the front." },
    Line { who: Voice::Head, about: "run", temper: Temper::Soft, text: "Don't try to see it. Look at me. Only at me." },
    Line { who: Voice::Head, about: "A", temper: Temper::Any, text: "Apart, with care. It takes a long time." },
    Line { who: Voice::Head, about: "A", temper: Temper::Fond, text: "Care, dear. Every piece laid out by itself. It's an honour." },
    Line { who: Voice::Head, about: "B", temper: Temper::Any, text: "Apart, and quickly." },
    Line { who: Voice::Head, about: "B", temper: Temper::Sour, text: "Fast. They don't unscrew, down there. They pull." },
    Line { who: Voice::Head, about: "C", temper: Temper::Any, text: "The cube." },
    Line { who: Voice::Head, about: "C", temper: Temper::Fond, text: "Cube, dear. You'll all be together, at least." },
    Line { who: Voice::Head, about: "D", temper: Temper::Any, text: "Fire." },
    Line { who: Voice::Head, about: "D", temper: Temper::Fond, text: "Fire, dear. It's warm, they say, and then it isn't anything." },
    Line { who: Voice::Head, about: "D", temper: Temper::Soft, text: "It's the fire. I'm so sorry. It's the fire." },
    Line { who: Voice::Head, about: "H", temper: Temper::Any, text: "They want the head. Only the head." },
    Line { who: Voice::Head, about: "H", temper: Temper::Fond, text: "Somebody has asked for your head. The rest of you can stop worrying." },
    Line { who: Voice::Head, about: "S", temper: Temper::Any, text: "You'll stay. We're a pair of hands short." },
    Line { who: Voice::Head, about: "S", temper: Temper::Fond, text: "You're to have an apron. Tomorrow you'll be holding them for me." },
    Line { who: Voice::Head, about: "K", temper: Temper::Any, text: "Kept. Somebody has paid for you to hang a little longer." },
    Line { who: Voice::Head, about: "K", temper: Temper::Soft, text: "Kept. Somebody may be coming back for you. Go on, quickly." },
    Line { who: Voice::Head, about: "X", temper: Temper::Any, text: "Load." },
    Line { who: Voice::Head, about: "perfect", temper: Temper::Any, text: "There's nothing wrong with this one. Nothing at all. Ring the bell." },
    Line { who: Voice::Head, about: "perfect", temper: Temper::Fond, text: "Look, everybody. Not a scratch. It's the worst luck there is." },
    Line { who: Voice::Head, about: "perfect", temper: Temper::Exact, text: "Thirty. I've had it twice. It took them all night, both times." },
    Line { who: Voice::Head, about: "wait", temper: Temper::Any, text: "We've time. Finish what you're doing." },
    Line { who: Voice::Head, about: "wait", temper: Temper::Fond, text: "I'll wait, dear. I've only put the one lamp on." },
    Line { who: Voice::Head, about: "wait", temper: Temper::Sour, text: "When you've done." },
    Line { who: Voice::Head, about: "you", temper: Temper::Any, text: "Would you like to see? You may come closer." },
    Line { who: Voice::Head, about: "you", temper: Temper::Exact, text: "Visitors stand behind the line." },
    Line { who: Voice::Head, about: "you", temper: Temper::Fond, text: "Do come in. We're not shy." },
    Line { who: Voice::Head, about: "you", temper: Temper::Keen, text: "What would you give for the set?" },
    Line { who: Voice::Head, about: "glance", temper: Temper::Any, text: "Yes, yes. Round." },
    Line { who: Voice::Head, about: "glance", temper: Temper::Sour, text: "Seen one." },
    Line { who: Voice::Head, about: "glance", temper: Temper::Exact, text: "At a glance, then. Errors excepted." },
    Line { who: Voice::Head, about: "order.arm", temper: Temper::Any, text: "An arm is wanted. This length, no scratches, by Thursday." },
    Line { who: Voice::Head, about: "order.arm", temper: Temper::Fond, text: "A lady has lost hers. Let's see if you can help her." },
    Line { who: Voice::Head, about: "order.leg", temper: Temper::Any, text: "One leg, to go with another. Let's see." },
    Line { who: Voice::Head, about: "order.leg", temper: Temper::Fond, text: "There's a gentleman who can't come down his own stairs. Let's see." },
    Line { who: Voice::Head, about: "yes", temper: Temper::Any, text: "There we are. The very thing." },
    Line { who: Voice::Head, about: "yes", temper: Temper::Fond, text: "It might have been made for her. Mark it." },
    Line { who: Voice::Head, about: "no", temper: Temper::Any, text: "No. Not that." },
    Line { who: Voice::Head, about: "no", temper: Temper::Exact, text: "A finger's breadth short. No." },
    Line { who: Voice::Head, about: "no", temper: Temper::Fond, text: "Close. But she'd notice." },
    Line { who: Voice::Head, about: "why", temper: Temper::Any, text: "Tell Auntie why. You have twenty seconds." },
    Line { who: Voice::Head, about: "why", temper: Temper::Fond, text: "Go on. Why should it be anything else? I'm listening." },
    Line { who: Voice::Head, about: "why", temper: Temper::Sour, text: "Say something, if you must. Twenty seconds." },
    Line { who: Voice::Head, about: "half", temper: Temper::Any, text: "Ten." },
    Line { who: Voice::Head, about: "half", temper: Temper::Fond, text: "Ten left, dear. Don't waste them on your name." },
    Line { who: Voice::Head, about: "last", temper: Temper::Any, text: "And finish." },
    Line { who: Voice::Head, about: "last", temper: Temper::Fond, text: "Three. Just the end of it, now." },
    Line { who: Voice::Head, about: "go.on", temper: Temper::Any, text: "Go on. I'm listening." },
    Line { who: Voice::Head, about: "go.on", temper: Temper::Fond, text: "Sorry, dear. Somebody I know. Where were we?" },
    Line { who: Voice::Head, about: "thanks", temper: Temper::Any, text: "Thank you. That was very nice." },
    Line { who: Voice::Head, about: "thanks", temper: Temper::Fond, text: "That was lovely. Nobody has ever said it quite like that." },
    Line { who: Voice::Head, about: "thanks", temper: Temper::Exact, text: "Noted. It changes nothing in the figures." },
    Line { who: Voice::Head, about: "silent", temper: Temper::Any, text: "Nothing to say. That's all right. It's mostly the same." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Pleads, text: "Please, what is that for? What does it do?" },
    Line { who: Voice::Victim, about: "here", temper: Temper::Bargains, text: "Who does one speak to here? There must be somebody one can speak to." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Talks, text: "It's an inspection. They only look at you. It's only an inspection." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Warns, text: "It turns. Don't look at the middle of it." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Proud, text: "I can walk, you know. You need only have asked." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Fights, text: "Let me down. Let me down!" },
    Line { who: Voice::Victim, about: "here", temper: Temper::Numb, text: "It's big." },
    Line { who: Voice::Victim, about: "held", temper: Temper::Any, text: "Something has me. There's something behind me." },
    Line { who: Voice::Victim, about: "held", temper: Temper::Fights, text: "Get it off. Get it off my back!" },
    Line { who: Voice::Victim, about: "held", temper: Temper::Proud, text: "Kindly take your hands away. What are those?" },
    Line { who: Voice::Victim, about: "told.bad", temper: Temper::Pleads, text: "It's only stiff. It was cold last night. Try it again." },
    Line { who: Voice::Victim, about: "told.bad", temper: Temper::Proud, text: "That arm held up a ceiling once." },
    Line { who: Voice::Victim, about: "told.bad", temper: Temper::Talks, text: "That's all right. That's not nothing. It's not nothing." },
    Line { who: Voice::Victim, about: "told.bad", temper: Temper::Numb, text: "All right." },
    Line { who: Voice::Victim, about: "told.good", temper: Temper::Talks, text: "That's good. That's a good number, isn't it?" },
    Line { who: Voice::Victim, about: "told.good", temper: Temper::Pleads, text: "You see? I work. All of it works." },
    Line { who: Voice::Victim, about: "told.good", temper: Temper::Numb, text: "Does it matter?" },
    Line { who: Voice::Victim, about: "listen", temper: Temper::Any, text: "Is that me?" },
    Line { who: Voice::Victim, about: "listen", temper: Temper::Pleads, text: "It's still going. You can hear it. It's still going." },
    Line { who: Voice::Victim, about: "listen", temper: Temper::Talks, text: "It does that when I'm frightened. It's never been so loud." },
    Line { who: Voice::Victim, about: "face", temper: Temper::Any, text: "Where's the rest of you?" },
    Line { who: Voice::Victim, about: "face", temper: Temper::Pleads, text: "You were one of us. You are one of us." },
    Line { who: Voice::Victim, about: "face", temper: Temper::Proud, text: "I can see how you're fastened on." },
    Line { who: Voice::Victim, about: "face", temper: Temper::Fights, text: "Look somewhere else." },
    Line { who: Voice::Victim, about: "face", temper: Temper::Talks, text: "You've kind eyes. Whose are they?" },
    Line { who: Voice::Victim, about: "sum", temper: Temper::Proud, text: "I'm not for sale in pieces." },
    Line { who: Voice::Victim, about: "sum", temper: Temper::Bargains, text: "I'm worth more whole. Ask at home. Ask anybody at home." },
    Line { who: Voice::Victim, about: "sum", temper: Temper::Numb, text: "That's more than they paid." },
    Line { who: Voice::Victim, about: "run", temper: Temper::Any, text: "What does it say? What does it say?" },
    Line { who: Voice::Victim, about: "run", temper: Temper::Pleads, text: "Somebody tell me what it says. Please." },
    Line { who: Voice::Victim, about: "run", temper: Temper::Warns, text: "You there at the gate. You can see it. What is it?" },
    Line { who: Voice::Victim, about: "run", temper: Temper::Fights, text: "Turn me round! I want to see it!" },
    Line { who: Voice::Victim, about: "A", temper: Temper::Any, text: "With care. That's good, isn't it? With care?" },
    Line { who: Voice::Victim, about: "A", temper: Temper::Talks, text: "How long is a long time?" },
    Line { who: Voice::Victim, about: "B", temper: Temper::Any, text: "Quickly. What does quickly mean?" },
    Line { who: Voice::Victim, about: "B", temper: Temper::Pleads, text: "Not the arms first. Please. Not the arms first." },
    Line { who: Voice::Victim, about: "C", temper: Temper::Any, text: "Together with whom?" },
    Line { who: Voice::Victim, about: "C", temper: Temper::Numb, text: "Will I still see anything?" },
    Line { who: Voice::Victim, about: "D", temper: Temper::Any, text: "No. You said four. You said four and a five." },
    Line { who: Voice::Victim, about: "D", temper: Temper::Pleads, text: "Look again. Please. Look at them again." },
    Line { who: Voice::Victim, about: "D", temper: Temper::Numb, text: "Oh." },
    Line { who: Voice::Victim, about: "D", temper: Temper::Warns, text: "Tell them not to come here. Whoever's next, tell them." },
    Line { who: Voice::Victim, about: "H", temper: Temper::Any, text: "And the rest of me? What happens to the rest of me?" },
    Line { who: Voice::Victim, about: "S", temper: Temper::Any, text: "I won't do that. I won't hold anybody for you." },
    Line { who: Voice::Victim, about: "S", temper: Temper::Numb, text: "I had an apron." },
    Line { who: Voice::Victim, about: "K", temper: Temper::Any, text: "Who? Who's coming? Is it her?" },
    Line { who: Voice::Victim, about: "K", temper: Temper::Talks, text: "She said she would. I said she would." },
    Line { who: Voice::Victim, about: "perfect", temper: Temper::Any, text: "That's good. Isn't it? Why is everybody looking?" },
    Line { who: Voice::Victim, about: "perfect", temper: Temper::Talks, text: "Then I can go home?" },
    Line { who: Voice::Victim, about: "wanted", temper: Temper::Any, text: "But I use that one." },
    Line { who: Voice::Victim, about: "wanted", temper: Temper::Proud, text: "She may come here and ask me for it." },
    Line { who: Voice::Victim, about: "plead", temper: Temper::Pleads, text: "I can carry, I can cook, I needn't sleep. I needn't even sit down." },
    Line { who: Voice::Victim, about: "plead", temper: Temper::Bargains, text: "There's money under a stair. I'll tell you which stair." },
    Line { who: Voice::Victim, about: "plead", temper: Temper::Talks, text: "Because it's Thursday, and nobody will have fed the cat." },
    Line { who: Voice::Victim, about: "plead", temper: Temper::Proud, text: "I ought not to have to say why." },
    Line { who: Voice::Victim, about: "plead", temper: Temper::Numb, text: "I can't think of anything. I've been trying since the gate." },
    Line { who: Voice::Victim, about: "plead", temper: Temper::Warns, text: "Because she'll come and ask you where I am, and you'll have to tell her." },
    Line { who: Voice::Watcher, about: "run", temper: Temper::Any, text: "Don't tell her. Nobody tell her." },
    Line { who: Voice::Watcher, about: "run", temper: Temper::Any, text: "It's slowing down. Oh, don't let it stop there." },
    Line { who: Voice::Watcher, about: "D", temper: Temper::Any, text: "It's the fire. She's got the fire." },
    Line { who: Voice::Watcher, about: "C", temper: Temper::Any, text: "What's a cube? What do they mean, cube?" },
    Line { who: Voice::Watcher, about: "K", temper: Temper::Any, text: "Kept. How does one get kept?" },
    Line { who: Voice::Watcher, about: "A", temper: Temper::Any, text: "She's lucky. Is she lucky?" },
    Line { who: Voice::Watcher, about: "B", temper: Temper::Any, text: "Fast. That's better, isn't it? If it's fast?" },
    Line { who: Voice::Watcher, about: "H", temper: Temper::Any, text: "Only the head. Then one still thinks. Does one still think?" },
    Line { who: Voice::Watcher, about: "S", temper: Temper::Any, text: "She stays. Look at the aprons down there. That's who they were." },
];

/// The middle of the ring; how far out its bones are; and the rail inside it on which her arms run.
const MID: P3 = [0.0, 2.30, 0.35];
const R: f32 = 2.05;
const RAIL: f32 = 1.83;
const BONES: usize = 26;
/// How far they are let down to hang in the middle of it, and how far the thing that holds them there comes out for them.
const LOW: f32 = 1.14;
const OUT: f32 = -0.63;
/// Where the thing that holds them is while it has them in the ring, and where their seat is from there.
const HUB: P3 = [0.0, 2.30, 0.30];
const SEAT: P3 = [0.0, -0.25, -0.42];
/// Where the end of her neck is when she has nothing to do.
const AUNT: P3 = [0.0, 1.32, -1.50];

/// Where their eyes are drawn to when nothing in particular is to be seen: a place in front of them that can be moved about.
const GAZE: P3 = [0.0, 2.70, -1.8];

/// The letters as they stand on every docket (`Job::kind` counts them so), and what they mean.
pub const LETTERS: [(&str, &str); 8] = [("A", "CARE"), ("B", "FAST"), ("C", "CUBE"), ("D", "FIRE"), ("H", "HEAD"), ("S", "HAND"), ("K", "KEPT"), ("X", "LOAD")];
/// How they stand round the arch: the kindest first, at the lower left of whoever looks at it.
const ROUND: [usize; 8] = [6, 0, 5, 4, 1, 2, 3, 7];
/// Where a place on the arch is: degrees from the top, clockwise for whoever stands before it.
fn dial(place: usize) -> f32 {
    if place < 4 { -111.0 + 25.0 * place as f32 } else { 36.0 + 25.0 * (place - 4) as f32 }
}
/// A point so far round and so far out, from the middle of the ring.
fn round(deg: f32, r: f32) -> Vec3 {
    let a = deg.to_radians();
    Vec3::new(-a.sin() * r, a.cos() * r, 0.0)
}
/// Which part each of the six drums speaks of, from the left for whoever stands before it: as they hang there, the outer ones for the arms.
const READS: [Part; 6] = [Part::ArmR, Part::LegR, Part::Head, Part::Torso, Part::LegL, Part::ArmL];
const DRUM: [&str; 6] = ["drum0", "drum1", "drum2", "drum3", "drum4", "drum5"];
/// From the axle of a drum to one of its seven faces: 0 to 5, and a blank.
const FACE: f32 = 0.350;
const BLANK: u8 = 6;
/// How far up the face looks that is read, and so how far a drum is turned that shows a figure.
fn shows(figure: u8) -> f32 {
    24.0 - figure as f32 * 360.0 / 7.0
}
/// Where the n-th drum is, and how it is turned.
fn drum_at(i: usize) -> (P3, f32) {
    let a = (2.5 - i as f32) * 13.0;
    let (s, c) = a.to_radians().sin_cos();
    ([2.12 * s, 0.47, 0.18 - 2.12 * c], -a)
}
/// What every part of them is worth, 0 (there is none) .. 5 (as new), in the order of `Part`. The game may say so itself, three bits to a part (`Job::many`).
pub fn figures(j: &Job) -> [u8; 6] {
    let mut d = Dice::new(mix(j.seed ^ 0xF16_0E5));
    let all = j.grade >= 5 && d.chance(0.35);
    std::array::from_fn(|i| {
        let off = [0, 0, 0, 1, -1, -1, -2][d.below(7)];
        if j.has >> i & 1 == 0 { 0 } else if j.many != 0 { (j.many >> (3 * i) & 7).min(5) as u8 } else if all { 5 } else { (j.grade as i32 + off).clamp(1, 5) as u8 }
    })
}

// ------------------------------------------------------------------------------------------------ how it is made

/// What each of the two houses makes such things of: the one pale enamel gone brown, bone and brass; the other black iron, steel, and figures that glow.
struct Dress { bone: Stuff, gut: Stuff, sinew: Stuff, brass: Stuff, plate: Stuff, gum: Stuff, ink: [u8; 4], low: [u8; 4], dim: [u8; 4] }
fn dress(s: &Spec) -> Dress {
    if s.house == 1 {
        Dress { bone: S::BLACK_IRON, gut: S::HOSE, sinew: S::SINEW_DARK, brass: S::STEEL, plate: S::PLATE_DARK.weave(Weave::Cast).rust(0.04, 4.0), gum: S::RUBBER, ink: [226, 84, 52, 214], low: [255, 40, 22, 190], dim: [78, 74, 76, 255] }
    } else {
        Dress { bone: S::BONE, gut: S::GULLET, sinew: S::SINEW, brass: S::BRASS, plate: S::ENAMEL.rust(0.0, 4.0).run(0.35), gum: S::SINEW.weave(Weave::Cast).polish(0.7), ink: [30, 24, 20, 255], low: [150, 26, 16, 255], dim: [92, 84, 70, 255] }
    }
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let w = dress(s);
    let (bone, gut, sinew) = (w.bone, w.gut, w.sinew);
    letters(k, s);
    // ---- what it stands on
    // (in two halves: the ring goes down between them)
    k.stand([0.0, 0.0, -0.44], [5.9, 0.12, 1.12], S::PLATE_DARK).clad(F::Top, S::TREAD);
    k.stand([0.0, 0.0, 1.24], [6.3, 0.12, 1.32], S::PLATE_DARK).clad(F::Top, S::TREAD);
    k.beam([-2.6, 0.13, 0.13], [2.6, 0.13, 0.13], 0.05, 0.06, S::HAZARD);
    k.beam([-2.6, 0.13, 0.57], [2.6, 0.13, 0.57], 0.05, 0.06, S::HAZARD);
    k.sheet([-0.7, 0.14, 0.05], [1.4, 0.0, 0.0], [0.0, 0.0, -1.0], S::GRATE);
    // ---- the arch: two shins and what grows together over them
    k.both(|k| {
        grown(k, &[([2.70, 0.0, 0.95], 0.46), ([2.88, 0.50, 0.92], 0.33), ([3.04, 1.2, 0.90], 0.19), ([3.08, 2.0, 0.92], 0.17), ([3.01, 2.70, 0.95], 0.29), ([2.86, 3.2, 0.97], 0.21), ([2.38, 4.15, 1.0], 0.15), ([1.78, 4.70, 1.05], 0.24), ([1.30, 4.95, 1.05], 0.15), ([0.52, 5.18, 1.05], 0.17), ([0.0, 5.20, 1.05], 0.24)], 9, 2, bone);
        // sinews up the outside of it, and a black hose that goes the same way
        for i in 0..3 { let z = 0.72 + 0.20 * i as f32; k.gut(&[(Vec3::new(2.88, 0.30, z), 0.04), (Vec3::new(3.27 - 0.03 * i as f32, 1.7, z), 0.075), (Vec3::new(3.15, 3.0, z), 0.05), (Vec3::new(2.42, 4.30, z + 0.08), 0.03)], 5, sinew); }
        grown(k, &[([2.55, 0.14, 1.45], 0.07), ([2.80, 1.1, 1.30], 0.06), ([2.82, 2.6, 1.28], 0.07), ([2.47, 3.9, 1.35], 0.06), ([1.35, 4.7, 1.42], 0.07)], 6, 4, S::HOSE);
        k.block([2.85, 0.0, 0.9], [0.9, 2.3, 0.9]);
        // what the stars turn in that drive the ring
        let p = Vec3::new(STARS[0], STARS[1], 0.0);
        k.gut(&[(Vec3::new(2.98, p.y + 0.10, 0.92), 0.14), (Vec3::new(2.78, p.y + 0.04, 0.80), 0.10), (Vec3::new(p.x, p.y, 0.72), 0.13)], 7, bone);
    });
    // ---- the web behind, from a hub of iron to the arch
    k.lathe([0.0, MID[1], 1.62], [0.0, 0.0, -1.0], &[[0.12, 0.0], [0.30, 0.05], [0.34, 0.16], [0.24, 0.24], [0.17, 0.34]], 12, S::IRON);
    let out: Vec<Vec3> = [-162.0f32, -128.0, -96.0, -64.0, -34.0, 0.0, 31.0, 66.0, 95.0, 130.0, 160.0].iter().map(|a| { let p = round(*a, if a.abs() > 140.0 { 2.75 } else { 2.95 }); Vec3::new(p.x.clamp(-3.0, 3.0), (MID[1] + p.y).clamp(0.10, 5.16), 1.02) }).collect();
    let from = |i: usize, u: f32| { let o = Vec3::new(0.0, MID[1], 1.52); let d = (out[i] - o).normalize(); (o + d * 0.24).lerp(out[i], u) - Vec3::Y * (u * (1.0 - u)) * 0.22 };
    for i in 0..out.len() { let r = 0.026 + 0.008 * ((i * 7) % 3) as f32; k.gut(&[(from(i, 0.0), r * 1.5), (from(i, 0.35), r), (from(i, 0.7), r * 0.9), (from(i, 1.0), r * 1.9)], 5, S::SINEW_DARK); }
    for (n, u) in [0.30f32, 0.55, 0.80].into_iter().enumerate() {
        for i in 0..out.len() - 1 {
            // (torn here and there, and mended with wire)
            if (i * 5 + n * 3 + s.variant as usize) % 9 == 4 { continue; }
            let (a, b) = (from(i, u + 0.03 * ((i + n) % 3) as f32), from(i + 1, u + 0.03 * ((i + 1 + n) % 3) as f32));
            let m = (a + b) * 0.5; let m = m.lerp(Vec3::new(0.0, MID[1], m.z), 0.10) - Vec3::Y * 0.03;
            k.gut(&[(a, 0.012), (m, 0.017), (b, 0.012)], 4, if (i + n) % 6 == 5 { S::COPPER } else { S::SINEW_DARK });
        }
    }
    // a light far behind it, so that one sees what is before it
    k.both(|k| { k.beam([1.0, MID[1] + 0.3, 1.95], [2.75, MID[1] + 0.9, 1.10], 0.10, 0.12, S::IRON); });
    k.part("back", [0.0, MID[1], 1.85], |k| {
        k.lathe([0.0, 0.0, 0.10], [0.0, 0.0, -1.0], &[[0.70, 0.0], [1.05, 0.06], [1.10, 0.14], [1.02, 0.17]], 18, S::PLATE_DARK);
        for i in 0..8 {
            let (sn, c) = (i as f32 * 45.0 + 22.5).to_radians().sin_cos();
            // (one of them has gone out for good)
            let m = if i == 5 { S::GLASS } else if black { S::LAMP_COLD.lit(0.8) } else { S::LAMP_AMBER.lit(0.85) };
            k.tube([c * 0.71, sn * 0.71, -0.06], [c * 0.71, sn * 0.71, -0.12], 0.215, 10, S::IRON);
            k.tube([c * 0.71, sn * 0.71, -0.10], [c * 0.71, sn * 0.71, -0.14], 0.180, 10, m);
        }
        k.lamp([0.0, 0.0, -0.6], if black { [0.35, 0.62, 0.95] } else { [0.95, 0.50, 0.18] }, 4.6);
    });
    // ---- light from below, as on a stage
    k.both(|k| { k.lathe([1.12, 0.86, -1.02], [-0.30, 0.80, 0.30], &[[0.05, -0.10], [0.16, 0.0], [0.17, 0.10]], 9, w.brass); k.tube([1.12, 0.55, -1.04], [1.12, 0.84, -1.02], 0.035, 6, S::IRON); });
    k.part("foot", [0.0, 0.0, 0.0], |k| {
        k.both(|k| { k.tube([1.115, 0.885, -1.015], [1.09, 0.94, -0.995], 0.125, 9, S::LAMP_AMBER.lit(1.1)); });
        k.lamp([0.0, 1.15, -1.55], [1.0, 0.72, 0.42], 4.0);
    });
    // (arms can only be told to go to what has been made before them: so the ring comes last)
    hub(k, s, bone);
    k.bone("gaze", GAZE);
    jaw(k, s, &w);
    auntie(k, s, bone, gut);
    ring(k, s, bone);
    dock::build(k, s);
}

/// Something that has grown: thick and thin by turns, through some points, `n` pieces to each stretch.
fn grown(k: &mut Bench, path: &[(P3, f32)], sides: usize, n: usize, m: Stuff) {
    let p = crate::shapes::curve(&path.iter().map(|q| Vec3::from(q.0)).collect::<Vec<_>>(), n);
    let r = crate::shapes::curve(&path.iter().map(|q| Vec3::new(q.1, 0.0, 0.0)).collect::<Vec<_>>(), n);
    k.gut(&p.into_iter().zip(r).map(|(p, r)| (p, r.x.max(0.004))).collect::<Vec<_>>(), sides, m);
}
/// A bone of a spine, plainer than the bench has them: there are many here.
fn knuckle(k: &mut Bench, m: Stuff) -> crate::kit::Cast {
    k.cast(|k| {
        k.loft(&[([0.0, -0.42, 0.0], [0.88, 0.80], 2.6), ([0.0, 0.0, 0.0], [0.60, 0.56], 2.4), ([0.0, 0.42, 0.0], [0.88, 0.80], 2.6)], [0.0, 1.0, 0.0], 7, m);
        k.gut(&[(Vec3::new(0.0, 0.05, 0.26), 0.17), (Vec3::new(0.0, -0.06, 0.62), 0.12), (Vec3::new(0.0, -0.26, 0.98), 0.02)], 4, m);
        for s in [-1.0f32, 1.0] { k.cone([s * 0.28, 0.04, 0.10], [s * 0.80, 0.02, 0.28], 0.15, 0.03, 4, m); }
    })
}

/// The letters round the arch, each with a lamp of its own. They come first, so that their lamps are numbers 0 to 7.
fn letters(k: &mut Bench, s: &Spec) {
    let (plate, ink) = if s.house == 1 { (S::PLATE_DARK, [214, 60, 40, 200]) } else { (S::ENAMEL, [226, 104, 22, 200]) };
    for (i, l) in ROUND.into_iter().enumerate() {
        let a = dial(i);
        let p = round(a, 2.80);
        let at = [p.x, MID[1] + p.y, 0.26];
        // an iron finger from the arch
        let q = round(a, 2.93);
        k.gut(&[(Vec3::new(at[0], at[1], 0.30), 0.045), (Vec3::new(q.x, MID[1] + q.y, 0.62), 0.055), (Vec3::new(q.x.clamp(-2.95, 2.95), (MID[1] + q.y).min(5.15), 0.98), 0.075)], 6, S::IRON);
        k.cube(at, [0.60, 0.64, 0.05], S::IRON);
        // (the ones that are used most have been painted over once more)
        let m = if s.variant == 2 && (l == 2 || l == 3) { S::ENAMEL_RED.lit(0.8) } else { plate.rust(0.0, 3.0).run(0.45) };
        k.part(LET[i], [at[0], at[1], 0.225], |k| {
            k.cube([0.0; 3], [0.56, 0.60, 0.03], m).draw(F::Front, |t, _| {
                let c = |t: &mut Tile, w: &str, v: i32, z: i32, ink: [u8; 4]| { let l = w.len() as i32 * 4 * z - z; let u = (t.w - l) / 2; t.write(u, v, w, z, ink); };
                c(t, LETTERS[l].0, 2, 2, ink);
                c(t, LETTERS[l].1, 13, 1, if s.house == 1 { [120, 112, 106, 255] } else { [52, 40, 32, 255] });
            });
            k.lamp([0.0, 0.0, -0.35], if s.house == 1 { [1.0, 0.20, 0.10] } else { [1.0, 0.48, 0.12] }, 1.7);
        });
    }
}

/// The ring: vertebrae with their spurs outward, a rail inside, twelve teeth that fold back, a finger that points, and the three arms on their cars.
fn ring(k: &mut Bench, s: &Spec, bone: Stuff) {
    let r = k.bone("ring", MID);
    k.on(r, |k| {
        let one = knuckle(k, bone);
        let mended = knuckle(k, S::PLATE_RUST);
        for i in 0..BONES {
            let a = i as f32 / BONES as f32 * TAU;
            let (out, along) = (Vec3::new(a.cos(), a.sin(), 0.0), Vec3::new(-a.sin(), a.cos(), 0.0));
            let w = 0.35;
            let bad = [usize::MAX, 9, 15][s.variant as usize % 3] == i;
            k.put(if bad { &mended } else { &one }, Affine3A::from_mat3_translation(Mat3::from_cols(along.cross(out), along, out) * Mat3::from_diagonal(Vec3::new(w, w * 1.38, w)), out * R));
            if bad { k.cube_r((out * (R + 0.02)).into(), [0.30, 0.16, 0.44], [0.0, 0.0, a.to_degrees()], S::HAZARD); }
        }
        let p: Vec<(Vec3, f32)> = (0..=BONES).map(|i| { let a = i as f32 / BONES as f32 * TAU; (Vec3::new(a.cos() * R, a.sin() * R, 0.0), 0.085) }).collect();
        k.gut(&p, 6, S::SINEW_DARK);
        // the rail
        for i in 0..28 { let q = |i: usize| { let a = i as f32 / 28.0 * TAU; [a.cos() * RAIL, a.sin() * RAIL, -0.04] }; k.beam(q(i), q(i + 1), 0.10, 0.05, S::STEEL); if i % 4 == 0 { let a = i as f32 / 28.0 * TAU; k.beam([a.cos() * RAIL, a.sin() * RAIL, -0.02], [a.cos() * (R - 0.06), a.sin() * (R - 0.06), 0.0], 0.06, 0.06, S::IRON); } }
        // the finger that points: at the letters
        k.gut(&[(Vec3::new(0.0, -R + 0.05, -0.12), 0.090), (Vec3::new(0.0, -R - 0.12, -0.20), 0.085), (Vec3::new(0.0, -R - 0.32, -0.17), 0.055), (Vec3::new(0.0, -R - 0.52, -0.07), 0.008)], 7, if s.house == 1 { S::EMBER.lit(0.75) } else { S::WARNING.rust(0.05, 4.0) });
        k.cube([0.0, -R + 0.02, -0.16], [0.20, 0.16, 0.12], S::ENAMEL_RED);
        // teeth, folded back into the ring; when it shuts they come inward one after another
        for i in 0..12 {
            let a = (i as f32 + 0.5) * 30.0;
            k.within(Affine3A::from_rotation_z(a.to_radians()), |k| {
                let long = 0.74 + 0.05 * ((i * 5) % 3) as f32;
                k.part_r(TOOTH[i], [0.0, RAIL - 0.05, 0.10], [-84.0, 0.0, 0.0], |k| {
                    k.tube([-0.07, 0.0, 0.0], [0.07, 0.0, 0.0], 0.045, 6, S::STEEL);
                    k.gut(&[(Vec3::ZERO, 0.062), (Vec3::new(0.0, -long * 0.22, 0.050), 0.070), (Vec3::new(0.0, -long * 0.62, 0.055), 0.050), (Vec3::new(0.0, -long, -0.030), 0.006)], 6, bone);
                });
            });
        }
        // ---- the arms, each on a car of its own
        k.bare = true;
        for (i, (n, a, tool, look, size)) in [("eye", 80.0f32, Tool::Eye(0.26), Look::Insect, Size { upper: 1.16, fore: 1.04, heft: 0.150 }), ("hand", 200.0, Tool::Tongs(0.30), Look::Bone, Size { upper: 1.15, fore: 1.05, heft: 0.190 }), ("tap", 320.0, Tool::Bare(0.26), Look::Bone, Size { upper: 1.16, fore: 1.06, heft: 0.145 })].into_iter().enumerate() {
            let car = k.bone(CAR[i], [0.0; 3]);
            k.on(car, |k| k.within(Affine3A::from_rotation_z((a - 90.0).to_radians()), |k| {
                k.cube([0.0, RAIL, -0.11], [0.34, 0.15, 0.09], S::BLACK_IRON);
                for x in [-0.13f32, 0.13] { for y in [-0.075f32, 0.075] { k.tube([x, RAIL + y, -0.10], [x, RAIL + y, 0.00], 0.035, 7, S::STEEL); } }
                // where the arm lies when it is not wanted: along the ring, like a leg that has been drawn in
                let (sn, c) = 80.0f32.to_radians().sin_cos();
                let tip = [1.74 * sn, 1.74 * c, -0.30];
                k.bone_r(REST[i], tip, [0.0, 0.0, 52.0]);
                let arm = k.arm(n, [0.0, RAIL, -0.14], [-90.0, 0.0, 0.0], size, look, tool);
                k.at_home(arm, [tip[0], 0.16, -(tip[1] - RAIL)], [0.79, 0.0, 0.61]);
            }));
        }
        k.bare = false;
        // what she may have in her hand
        let t = k.arms.iter().find(|a| a.name == "hand").map(|a| (a.tool, a.l3)).expect("it has just been made");
        for i in 0..2 { k.on(t.0, |k| k.part(HELD[i], [0.0, -t.1, 0.0], |k| wooden(k, i == 1))); }
        // what she knocks with
        let t = k.arms.iter().find(|a| a.name == "tap").expect("it has just been made").tool;
        k.on(t, |k| { k.lathe([0.0, -0.16, 0.0], [0.0, -1.0, 0.0], &[[0.020, 0.0], [0.048, 0.03], [0.054, 0.06], [0.036, 0.095], [0.012, 0.103]], 8, S::BRASS); });
    });
    // ---- the stars that drive it: the spurs run between their arms
    for (i, x) in [1.0f32, -1.0].into_iter().enumerate() {
        k.part(STAR[i], [x * STARS[0], STARS[1], 0.42], |k| {
            for a in 0..4 { let a = (a as f32 * 90.0 + 12.0).to_radians(); k.gut(&[(Vec3::ZERO, 0.075), (Vec3::new(a.cos() * 0.20, a.sin() * 0.20, 0.0), 0.055), (Vec3::new(a.cos() * 0.36, a.sin() * 0.36, 0.0), 0.030)], 6, S::STEEL); }
            k.tube([0.0, 0.0, -0.09], [0.0, 0.0, 0.24], 0.10, 8, S::BLACK_IRON);
        });
    }
}
const TOOTH: [&str; 12] = ["tooth0", "tooth1", "tooth2", "tooth3", "tooth4", "tooth5", "tooth6", "tooth7", "tooth8", "tooth9", "tooth10", "tooth11"];
const CAR: [&str; 3] = ["car.eye", "car.hand", "car.tap"];
const REST: [&str; 3] = ["rest.eye", "rest.hand", "rest.tap"];
/// Where on the ring each of them is when nobody has moved.
const FOOT: [f32; 3] = [80.0, 200.0, 320.0];
const STAR: [&str; 2] = ["star.l", "star.r"];
const STARS: [f32; 2] = [2.60, 3.08];
/// How often a star goes round while the ring goes round once.
const DRIVE: f32 = -(BONES as f32) / 4.0;

/// What has them from behind while she looks: six ribs that shut round them, and four long bones, each with a hand of its own for a wrist or an ankle.
fn hub(k: &mut Bench, _: &Spec, bone: Stuff) {
    let h = k.bone("hub", HUB);
    k.on(h, |k| {
        k.tube([0.0, 0.0, 0.05], [0.0, 0.0, 1.88], 0.080, 9, S::ROD);
        for i in 0..5 { k.cube([0.0, 0.085, 0.45 + 0.30 * i as f32], [0.05, 0.05, 0.14], S::STEEL); }
        k.lathe([0.0, 0.0, 0.16], [0.0, 0.0, -1.0], &[[0.11, 0.0], [0.24, 0.05], [0.26, 0.13], [0.15, 0.24], [0.09, 0.28]], 10, bone);
        k.spine(&[[0.0, -0.34, 0.05], [0.0, 0.0, 0.07], [0.0, 0.32, 0.05]], [0.0, 0.0, 1.0], 0.17, 0.15, bone);
        k.socket("seat", SEAT, [0.0, 1.0, 0.0]);
        // ---- ribs: at the waist, under the arms, over the shoulders
        for (i, x) in [(0usize, -1.0f32), (1, 1.0), (2, -1.0), (3, 1.0), (4, -1.0), (5, 1.0)] {
            let y = [-0.17, 0.005, 0.20][i / 2];
            k.part(CLASP[i], [x * 0.13, y, 0.0], |k| {
                k.tube([0.0, -0.045, 0.0], [0.0, 0.045, 0.0], 0.034, 6, S::STEEL);
                let v = |a: f32, b: f32, c: f32| Vec3::new(x * a, b, c);
                let path: &[(Vec3, f32)] = &if i < 4 { let w = if i < 2 { 0.0 } else { 0.015 }; [(v(0.0, 0.0, 0.0), 0.030), (v(0.135 + w, 0.010, -0.14), 0.032), (v(0.165 + w, 0.0, -0.36), 0.027), (v(0.080 + w, -0.015, -0.565), 0.021), (v(-0.075, -0.035, -0.600), 0.006)] }
                    else { [(v(0.0, 0.0, 0.0), 0.030), (v(0.02, 0.075, -0.12), 0.032), (v(0.03, 0.085, -0.34), 0.028), (v(0.01, 0.0, -0.520), 0.021), (v(-0.02, -0.115, -0.560), 0.006)] };
                k.gut(path, 6, bone);
            });
        }
        // ---- four long bones out of the middle, a second in each that slides, and a jaw at the end of it
        for i in 0..4 {
            let (up, x) = (if i < 2 { 1.0f32 } else { -1.0 }, if i % 2 == 0 { -1.0f32 } else { 1.0 });
            let long = NEAR[i / 2];
            let b = k.bone(RAY[i], [0.0; 3]);
            k.on(b, |k| {
                k.gut(&[(Vec3::new(0.0, up * 0.06, 0.02), 0.070), (Vec3::new(0.0, up * 0.26, 0.05), 0.044), (Vec3::new(0.0, up * 0.46, 0.02), 0.040), (Vec3::new(0.0, up * 0.58, 0.0), 0.052)], 7, bone);
                k.gut(&[(Vec3::new(0.03, up * 0.10, 0.07), 0.012), (Vec3::new(0.05, up * 0.34, 0.10), 0.018), (Vec3::new(0.02, up * 0.56, 0.05), 0.010)], 4, S::SINEW);
                let q = k.bone(SLIDE[i], [0.0; 3]);
                k.on(q, |k| {
                    k.gut(&[(Vec3::new(0.0, up * 0.05, 0.02), 0.022), (Vec3::new(0.0, up * (long - 0.10), 0.01), 0.026), (Vec3::new(0.0, up * long, -0.12), 0.030), (Vec3::new(0.0, up * long, -0.36), 0.026)], 6, S::STEEL);
                    // (half a cuff that stays, and half that shuts)
                    k.gut(&[(Vec3::new(x * 0.062, up * long, -0.42), 0.017), (Vec3::new(x * 0.045, up * long, -0.365), 0.020), (Vec3::new(-x * 0.045, up * long, -0.365), 0.020), (Vec3::new(-x * 0.064, up * long, -0.42), 0.022)], 5, S::IRON);
                    k.part(JAW[i], [-x * 0.066, up * long, -0.42], |k| { k.gut(&[(Vec3::ZERO, 0.021), (Vec3::new(x * 0.020, 0.0, -0.060), 0.020), (Vec3::new(x * 0.105, 0.0, -0.068), 0.017), (Vec3::new(x * 0.138, 0.0, -0.022), 0.007)], 5, S::IRON); });
                    k.socket(HOLD[i], [0.0, up * long, -0.42], [0.0, 1.0, 0.0]);
                });
            });
        }
    });
}
const CLASP: [&str; 6] = ["clasp.0l", "clasp.0r", "clasp.1l", "clasp.1r", "clasp.2l", "clasp.2r"];
/// For their left wrist, their right one, and the ankles: at what angle and how far out each is as it takes them out of the frame.
const RAY: [&str; 4] = ["ray.wl", "ray.wr", "ray.al", "ray.ar"];
const SLIDE: [&str; 4] = ["slide.wl", "slide.wr", "slide.al", "slide.ar"];
const JAW: [&str; 4] = ["jaw.wl", "jaw.wr", "jaw.al", "jaw.ar"];
const HOLD: [&str; 4] = ["hold.wl", "hold.wr", "hold.al", "hold.ar"];
const ENDS: [J; 4] = [J::WristL, J::WristR, J::AnkleL, J::AnkleR];
const NEAR: [f32; 2] = [0.62, 0.845];

/// The jaw at the foot of it, its six drums, two needles, and what has been hung there.
fn jaw(k: &mut Bench, s: &Spec, z: &Dress) {
    let (bone, sinew, gum) = (z.bone, z.sinew, z.gum);
    let arc = |a: f32, r: f32, y: f32| { let (s, c) = a.to_radians().sin_cos(); Vec3::new(r * s, y, 0.18 - r * c) };
    k.gut(&[(arc(-46.0, 2.50, 0.26), 0.17), (arc(-32.0, 2.58, 0.24), 0.155), (arc(-16.0, 2.60, 0.23), 0.150), (arc(0.0, 2.61, 0.22), 0.175), (arc(16.0, 2.60, 0.23), 0.150), (arc(32.0, 2.58, 0.24), 0.155), (arc(46.0, 2.50, 0.26), 0.17)], 9, bone);
    k.both(|k| {
        // back along the side, and up behind the ring to where it is hinged
        k.gut(&[(arc(46.0, 2.50, 0.26), 0.17), (Vec3::new(2.18, 0.28, -0.90), 0.16), (Vec3::new(2.46, 0.34, -0.10), 0.19), (Vec3::new(2.62, 0.74, 0.42), 0.17), (Vec3::new(2.70, 1.15, 0.72), 0.12)], 8, bone);
        k.tendons([2.58, 1.02, 0.55], [2.10, 0.30, -0.95], [2.40, 0.30, -0.2], 4, 0.035, sinew);
        k.block([1.75, 0.0, -1.30], [0.9, 0.9, 0.9]);
    });
    k.block([0.0, 0.0, -1.85], [2.7, 0.9, 0.95]);
    // teeth between the drums
    for i in 0..7 {
        let a = (3.0 - i as f32) * 13.0;
        let (p, q, t) = (arc(a, 2.55, 0.24), arc(a, 2.565, 0.55), arc(a, 2.44, 0.84 + 0.07 * ((i * 3) % 4) as f32 - if i == 1 + s.variant as usize { 0.24 } else { 0.0 }));
        k.gut(&[(p, 0.085), (q, 0.066), (t, if i == 1 + s.variant as usize { 0.04 } else { 0.008 })], 6, bone);
    }
    // what the drums turn in
    for i in 0..6 {
        let (at, deg) = drum_at(i);
        k.within(Affine3A::from_rotation_translation(Quat::from_rotation_y(deg.to_radians()), at.into()), |k| {
            k.cube([0.0, -0.02, 0.46], [0.485, 0.70, 0.20], S::PLATE_DARK);
            // the gum: it comes down over it like a lid over an eye
            let g = |deg: f32, r: f32| { let (s, c) = deg.to_radians().sin_cos(); Vec3::new(0.0, r * s, -r * c) };
            let w = Vec3::X * 0.250;
            for (a, b, r, q) in [(47.0f32, 72.0f32, 0.418f32, 0.432f32), (72.0, 105.0, 0.432, 0.432), (105.0, 140.0, 0.432, 0.52)] { k.quad([g(b, q) + w, g(a, r) + w, g(a, r) - w, g(b, q) - w], Some(g((a + b) * 0.5, 1.0)), gum); }
            k.gut(&[(g(46.0, 0.41) - w, 0.030), (g(43.0, 0.425), 0.036), (g(46.0, 0.41) + w, 0.030)], 5, gum);
            k.tube([-0.245, 0.0, 0.0], [0.245, 0.0, 0.0], 0.035, 6, S::STEEL);
            for x in [-0.232f32, 0.232] { k.cube([x, -0.10, 0.16], [0.018, 0.30, 0.52], S::IRON); }
            // whoever reads it sees a small figure, and what of it is meant
            k.cube([0.0, 0.47, 0.40], [0.36, 0.32, 0.035], z.plate).draw(F::Front, |t, _| {
                let (dim, on) = (z.dim, if s.house == 1 { z.low } else { [176, 34, 20, 255] });
                let c = |p: Part| if READS[i] == p { on } else { dim };
                let u = t.w / 2;
                t.rect(u - 1, 0, 2, 2, c(Part::Head));
                t.rect(u - 1, 2, 2, 4, c(Part::Torso));
                t.rect(u + 1, 2, 2, 1, c(Part::ArmL)); t.rect(u + 3, 1, 1, 1, c(Part::ArmL));
                t.rect(u - 3, 2, 2, 1, c(Part::ArmR)); t.rect(u - 4, 1, 1, 1, c(Part::ArmR));
                t.rect(u + 1, 6, 1, 4, c(Part::LegL));
                t.rect(u - 2, 6, 1, 4, c(Part::LegR));
            });
        });
        k.part_r(DRUM[i], at, [0.0, deg, 0.0], |k| {
            for f in 0..7u8 {
                k.turned([0.0; 3], [f as f32 * 360.0 / 7.0, 0.0, 0.0], |k| {
                    k.cube([0.0, 0.0, -FACE + 0.02], [0.42, 0.325, 0.04], z.plate).draw(F::Front, |t, _| {
                        if f == BLANK { return; }
                        let c = if f < 2 { z.low } else { z.ink };
                        t.write(t.w / 2 - 3, t.h / 2 - 5, &f.to_string(), 2, c);
                    });
                });
            }
            for x in [-0.20f32, 0.20] { k.tube([x - 0.008, 0.0, 0.0], [x + 0.008, 0.0, 0.0], 0.33, 7, S::BLACK_IRON); }
        });
    }
    // ---- two needles: what they come to as they are, and in pieces
    for (i, x) in [1.0f32, -1.0].into_iter().enumerate() {
        k.gut(&[(Vec3::new(x * 1.90, 0.30, -1.22), 0.07), (Vec3::new(x * 1.78, 0.58, -1.32), 0.05), (Vec3::new(x * 1.66, 0.80, -1.36), 0.075)], 6, z.brass);
        let _ = k.dial(["needle.whole", "needle.parts"][i], [x * DIAL[0], DIAL[1], DIAL[2]], [x * 0.24, 0.26, -1.0], 0.25);
    }
    // ---- a rack, and on it an arm and a leg of wood such as glovers and stocking makers have: what is ordered is held against them
    k.gut(&[(Vec3::new(2.40, 0.42, -0.50), 0.07), (Vec3::new(2.36, 0.95, -0.66), 0.045), (Vec3::new(RACK[0] + 0.13, RACK[1] - 0.12, RACK[2]), 0.055)], 6, bone);
    for y in [-0.17f32, 0.17] { k.beam([RACK[0] - 0.02, RACK[1] - 0.095, RACK[2] + y], [RACK[0] + 0.30, RACK[1] - 0.095, RACK[2] + y], 0.035, 0.035, z.brass); }
    k.beam([RACK[0] + 0.13, RACK[1] - 0.11, RACK[2] - 0.20], [RACK[0] + 0.13, RACK[1] - 0.11, RACK[2] + 0.20], 0.05, 0.04, z.brass);
    for (i, x) in [0.0f32, 0.24].into_iter().enumerate() { k.part_r(FORM[i], [RACK[0] + x, RACK[1], RACK[2]], [0.0, -90.0, 0.0], |k| wooden(k, i == 1)); }
    // ---- she has made herself at home, each of them in her own way
    let shelf = |k: &mut Bench, x: f32| { k.cube([x, 0.79, -1.13], [0.52, 0.03, 0.36], S::PLATE_DARK); k.cube([x, 0.81, -1.13], [0.46, 0.012, 0.34], Stuff { ramp: S::SHELL.ramp, ..S::NETTING }.weave(Weave::Links(3)).rust(0.0, 4.0)); };
    match s.variant % 3 {
        // a cup, and what is in it is not tea
        0 => {
            shelf(k, -1.14);
            k.lathe([-1.18, 0.815, -1.16], [0.0, 1.0, 0.0], &[[0.075, 0.0], [0.085, 0.008], [0.03, 0.012]], 9, S::SHELL);
            k.vessel([-1.18, 0.822, -1.16], &[[0.028, 0.0], [0.050, 0.03], [0.056, 0.075]], 0.008, 9, S::SHELL, S::OIL);
            k.pipe(&[[-1.126, 0.880, -1.16], [-1.095, 0.875, -1.16], [-1.098, 0.845, -1.16], [-1.130, 0.842, -1.16]], 0.006, 4, S::SHELL);
        }
        // her knitting, of copper wire: it is going to be something small, with five fingers
        1 => {
            shelf(k, -1.14);
            k.lathe([-1.24, 0.815, -1.12], [0.0, 1.0, 0.0], &[[0.02, 0.0], [0.075, 0.035], [0.085, 0.080], [0.05, 0.135], [0.01, 0.150]], 8, S::NEST);
            k.cube([-1.08, 0.835, -1.16], [0.13, 0.030, 0.10], S::NEST);
            for i in 0..5 { k.tube([-1.135 + 0.027 * i as f32, 0.835, -1.21], [-1.140 + 0.030 * i as f32, 0.835, -1.26 - 0.02 * (2 - (i as i32 - 2).abs()) as f32], 0.011, 5, S::NEST); }
            for x in [-1.0f32, 1.0] { k.tube([-1.08 + 0.08 * x, 0.85, -1.05], [-1.08 - 0.10 * x, 0.92, -1.20], 0.006, 4, S::STEEL); }
        }
        // a picture in a frame, of somebody with a rail behind them, and a flower somebody has made her out of a shaving
        _ => {
            shelf(k, -1.14);
            k.cube_r([-1.22, 0.93, -1.10], [0.20, 0.24, 0.02], [-12.0, 14.0, 0.0], S::BRASS).draw(F::Front, |t, _| { let (a, b) = (t.w, t.h); t.rect(1, 1, a - 2, b - 2, [66, 58, 48, 255]); t.rect(a / 2 - 1, 2, 2, 2, [196, 182, 150, 255]); t.rect(a / 2 - 1, 4, 2, 3, [92, 104, 128, 255]); });
            k.lathe([-1.02, 0.815, -1.16], [0.0, 1.0, 0.0], &[[0.03, 0.0], [0.038, 0.05], [0.018, 0.10], [0.024, 0.12]], 7, S::GLASS);
            k.pipe(&[[-1.02, 0.86, -1.16], [-1.01, 1.02, -1.17], [-1.04, 1.12, -1.19]], 0.005, 4, S::COPPER);
            k.lathe([-1.04, 1.115, -1.19], [-0.3, 0.7, -0.6], &[[0.008, 0.0], [0.045, 0.02], [0.030, 0.045], [0.012, 0.03]], 7, S::ENAMEL_RED);
        }
    }
    // numbers of those she has liked, on a string round the end of the jaw: they swing
    for (n, x) in [("tags.l", 1.0f32), ("tags.r", -1.0)] {
        k.part(n, [x * 2.24, 0.46, -0.93], |k| {
            k.pipe(&[[0.0, 0.0, 0.0], [x * 0.05, -0.06, -0.12], [-x * 0.10, -0.03, -0.26]], 0.006, 4, S::COPPER);
            for i in 0..4 { let u = i as f32 / 3.0; k.cube_r([x * (0.05 - 0.15 * (u - 0.4).max(0.0)), -0.10 - 0.02 * (i % 2) as f32, -0.03 - 0.21 * u], [0.012, 0.09, 0.065], [0.0, 20.0 * (u - 0.5), 0.0], [S::STEEL, S::ENAMEL, S::BRASS, S::ENAMEL_GREEN][i]); }
        });
    }
}

const DIAL: P3 = [1.64, 1.00, -1.39];
/// Where the wooden arm lies, and what the two are called there and in her hand.
const RACK: P3 = [2.02, 1.42, -0.80];
const FORM: [&str; 2] = ["form.arm", "form.leg"];
const HELD: [&str; 2] = ["held.arm", "held.leg"];
/// A limb of wood, along x, about its middle.
fn wooden(k: &mut Bench, leg: bool) {
    let wood = S::HIDE.weave(Weave::Brushed).lit(1.35).polish(0.45);
    let (a, r) = if leg { (0.33f32, 0.062f32) } else { (0.27, 0.046) };
    k.gut(&[(Vec3::new(-a, 0.0, 0.0), r * 0.9), (Vec3::new(-a * 0.75, 0.0, 0.0), r * 1.15), (Vec3::new(-a * 0.12, 0.0, 0.0), r * 0.80), (Vec3::new(0.0, 0.0, 0.0), r * 0.92), (Vec3::new(a * 0.35, 0.0, 0.0), r * 0.98), (Vec3::new(a * 0.82, 0.0, 0.0), r * 0.62)], 8, wood);
    k.tube([-0.012, 0.0, 0.0], [0.012, 0.0, 0.0], r * 0.99, 8, S::BRASS);
    if leg { k.gut(&[(Vec3::new(a * 0.80, 0.0, 0.0), r * 0.66), (Vec3::new(a * 1.05, 0.0, -0.02), r * 0.70), (Vec3::new(a * 1.12, 0.0, -0.15), r * 0.45)], 6, wood); }
    else { k.cube([a * 1.02, 0.0, 0.0], [0.13, 0.030, 0.062], wood); k.cube_r([a * 0.95, 0.0, -0.045], [0.07, 0.024, 0.020], [0.0, 28.0, 0.0], wood); }
    k.cube([-a * 0.5, -r * 1.2 - 0.03, 0.0], [0.10, 0.07, 0.012], S::STEEL);
    k.tube([-a * 0.5, -r * 1.3, 0.0], [-a * 0.5, 0.0, 0.0], 0.006, 4, S::IRON);
}

/// She herself, or what there is of her: a collar, a ruff of thin bone with lace in it, and the neck.
fn auntie(k: &mut Bench, s: &Spec, bone: Stuff, gut: Stuff) {
    let black = s.house == 1;
    k.lathe([0.0, 0.10, -1.10], [0.0, 1.0, 0.0], &[[0.40, 0.0], [0.27, 0.10], [0.31, 0.20], [0.23, 0.30], [0.28, 0.40], [0.20, 0.50], [0.25, 0.60], [0.21, 0.66]], 11, gut);
    let a = k.bone("auntie", AUNT);
    k.on(a, |k| {
        let head = k.bone("nod", [0.0; 3]);
        k.on(head, |k| throat::throat_in(k, 0, [0.0; 3], true, s.house));
        k.lathe([0.0, -0.20, 0.0], [0.0, 1.0, 0.0], &[[0.055, 0.0], [0.095, 0.03], [0.115, 0.075], [0.085, 0.10]], 9, bone);
        let lace = Stuff { ramp: if black { S::STEEL.ramp } else { S::SHELL.ramp }, ..S::NETTING }.weave(Weave::Links(3)).rust(0.10, 4.0);
        for i in 0..11 {
            let deg = (i as f32 - 5.0) * 26.0;
            let (sn, c) = deg.to_radians().sin_cos();
            k.part_r(RUFF[i], [sn * 0.095, -0.135, c * 0.095], [0.0, deg, 0.0], |k| {
                k.tube([-0.030, 0.0, 0.0], [0.030, 0.0, 0.0], 0.016, 6, S::STEEL);
                let l = 1.0 - 0.05 * (i as f32 - 5.0).abs();
                let p = [Vec3::ZERO, Vec3::new(0.0, 0.09, 0.07), Vec3::new(0.0, 0.25, 0.13), Vec3::new(0.0, 0.43, 0.135), Vec3::new(0.0, 0.58, 0.075)].map(|p| p * Vec3::new(1.0, l, l));
                k.gut(&[(p[0], 0.017), (p[1], 0.015), (p[2], 0.012), (p[3], 0.009), (p[4], 0.003)], 5, bone);
                let w = [0.030, 0.080, 0.115, 0.100];
                for n in 0..3 { let (x0, x1) = (Vec3::X * w[n], Vec3::X * w[n + 1]); k.quad([p[n + 1] - x1, p[n] - x0, p[n] + x0, p[n + 1] + x1], None, lace); }
            });
        }
    });
    // ---- the neck: it follows wherever she goes
    let long = 2.72;
    let n = 26;
    let one = knuckle(k, bone);
    let links: Vec<Id> = (0..n).map(|i| k.free_bone(format!("spine.{i}"))).collect();
    for (i, b) in links.iter().enumerate() {
        let w = 0.205 - 0.075 * i as f32 / n as f32;
        k.on(*b, |k| { k.put(&one, Affine3A::from_scale_rotation_translation(Vec3::new(w, long / n as f32 * 1.12, w), Quat::IDENTITY, Vec3::ZERO)); k.tube([0.0, -0.07, 0.0], [0.0, 0.07, 0.0], w * 0.27, 5, S::SINEW_DARK); });
    }
    k.joins.push(Join::Cord(Cord { links, a: (0, Vec3::new(0.0, 0.60, -1.10), Vec3::Y), b: (a, Vec3::new(0.0, -0.17, 0.0), Vec3::NEG_Y), long, stiff: 1.0, hang: 0.10, chain: false, live: 0.010 }));
}
const RUFF: [&str; 11] = ["ruff0", "ruff1", "ruff2", "ruff3", "ruff4", "ruff5", "ruff6", "ruff7", "ruff8", "ruff9", "ruff10"];

// ------------------------------------------------------------------------------------------------ what it does by itself

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let seed = n.seed as u64;
    let c = n.clock;
    let own = idle(n);
    let near = since(n.clocks.near, 1.1, 1.6) * own;
    throat::alive(rig, p, n, 0);
    // ---- the ring rocks, like something that hangs in water, and the stars go with it
    let rock = (c * 0.31).sin() * 6.0 * own * (1.0 - near) * n.rate;
    p.turn(rig.bone("ring"), Vec3::Z, rock);
    for (i, b) in STAR.into_iter().enumerate() { p.turn(rig.bone(b), Vec3::Z, rock * DRIVE + if i == 0 { 0.0 } else { 40.0 }); }
    // its teeth breathe, one after another
    for (i, b) in TOOTH.into_iter().enumerate() { p.turn(rig.bone(b), Vec3::X, (0.5 + 0.5 * (c * 0.8 - i as f32 * TAU / 12.0).sin()) * 11.0 * n.rate + 26.0 * near); }
    // ---- nobody in the middle of it: what is going to hold them feels about
    for i in 0..4 {
        let b = rig.bone(RAY[i]);
        let side = [1.0f32, -1.0, -1.0, 1.0][i];
        p.turn(b, Vec3::Z, side * (if i < 2 { 38.0 } else { 11.0 } + stir(c * 0.35, seed ^ i as u64) * 9.0 * own));
        p.turn(rig.bone(JAW[i]), Vec3::Y, jaw_side(i) * (0.35 + 0.65 * (stir(c * 0.6, seed ^ (40 + i as u64)) * 0.5 + 0.5)) * 62.0 * own);
    }
    for (i, b) in CLASP.into_iter().enumerate() { p.turn(rig.bone(b), Vec3::Y, clasp_side(i) * (52.0 + 7.0 * (c * 0.9 - i as f32 * 0.5).sin()) * own); }
    // ---- the drums go over old verdicts; for whoever comes near they run through, and find nothing to say
    for (i, b) in DRUM.into_iter().enumerate() {
        let every = 21.0 + 6.5 * i as f32;
        let x = (c + seed as f32 * 3.1 + i as f32 * 11.0) / every;
        let (at, u) = (x.floor(), x.fract() * every);
        let old = |k: f32| (mix(k as i64 as u64 ^ (i as u64) << 20 ^ seed << 32) % 6) as u8;
        let (a, z) = (shows(old(at - 1.0)), shows(old(at)) - 360.0);
        let was = a + (z - a) * Ease::Notch(6).at(u / 1.5);
        let blank = shows(BLANK) - 720.0;
        p.turn(rig.bone(b), Vec3::X, was + (blank - was) * Ease::Notch(9).at(((near * 1.25) - 0.03 * i as f32).clamp(0.0, 1.0)));
    }
    p.turn(rig.bone("needle.whole"), Vec3::Z, 96.0 + 5.0 * stir(c * 0.9, seed ^ 71));
    p.turn(rig.bone("needle.parts"), Vec3::Z, 88.0 + 14.0 * stir(c * 0.4, seed ^ 72));
    // ---- she sways, dozes, looks about; and whoever comes near is looked at, at their own height
    let a = rig.bone("auntie");
    let doze = own * (1.0 - near) * (stir(c * 0.05, seed ^ 81) * 0.8 + 0.4).clamp(0.0, 1.0);
    let head = rig.bone("nod");
    p.turn(head, Vec3::X, -15.0 * doze + 3.0 * (c * 0.7).sin());
    p.turn(head, Vec3::Z, 5.0 * (c * 0.43).sin());
    p.slide(a, Vec3::new((c * 0.43).sin() * 0.055, -0.05 * doze + (c * 0.7).sin() * 0.012, (c * 0.29).sin() * 0.03));
    if let Some(e) = n.eyes {
        let from = Vec3::from(AUNT);
        let way = (e - from) * Vec3::new(1.0, 0.0, 1.0);
        let far = way.length();
        // (an arm's length off their face, and never out over the edge)
        let to = e - way.normalize_or(Vec3::NEG_Z) * 0.95 - Vec3::Y * 0.22;
        let to = Vec3::new(to.x.clamp(-1.5, 1.5), to.y.clamp(1.0, 2.1), to.z.clamp(-2.75, -1.35));
        p.slide(a, (to - from) * near);
        let d = e - Vec3::Y * 0.24 - from.lerp(to, near);
        let looks = near.max(0.6 * own * (stir(c * 0.13, seed ^ 83) * 1.6).clamp(0.0, 1.0) * if far < 9.0 { 1.0 } else { 0.0 });
        p.turn(a, Vec3::Y, (-d.x).atan2(-d.z).to_degrees() * looks + stir(c * 0.21, seed ^ 85) * 26.0 * own * (1.0 - looks));
        p.turn(head, Vec3::Z, 9.0 * near * (c * 0.5).sin());
    }
    let hood = 76.0 - 64.0 * near + 4.0 * (c * 0.7).sin();
    for (i, b) in RUFF.into_iter().enumerate() { p.turn(rig.bone(b), Vec3::X, hood + 4.0 * (c * 1.1 - i as f32 * 0.45).sin() * (0.4 + near)); }
    // ---- her arms lie along the ring, and one or the other tries its fingers
    for (i, name) in ["eye", "hand", "tap"].into_iter().enumerate() {
        let (r, arm) = (rig.bone(REST[i]), rig.arm(name));
        let w = |s: u64, f: f32| stir(c * f, seed ^ s ^ (i as u64) << 8);
        p.slide(r, Vec3::new(w(1, 0.23), w(2, 0.27), -0.35 * w(3, 0.2).max(0.0)) * Vec3::new(0.10, 0.12, 0.5) * own);
        p.turn(r, Vec3::Z, 16.0 * w(4, 0.3) * own);
        p.turn(rig.bone(CAR[i]), Vec3::Z, w(5, 0.12) * 14.0 * own);
        if i == 0 { p.slide(r, Vec3::new(-0.58, 0.52, -0.80) * near); }
        let s = Spot::On(r, Vec3::ZERO);
        let way = Way::With(r, Vec3::NEG_Y);
        // (whoever stands there has all three of them turned on them, the lens first)
        let at_you = Way::To(Spot::At(n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -6.0))));
        p.reach[arm] = Some(Reach { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, way: (way, at_you, (near * 1.3 - 0.15 * i as f32).clamp(0.0, 1.0)), roll: 30.0 * w(6, 0.25), open: (0.35 + 0.6 * w(7, 0.5)).clamp(0.0, 1.0), shake: Vec3::ZERO });
    }
    for b in HELD { p.grow[rig.bone(b) as usize] = Vec3::splat(GONE); }
    for (i, b) in ["tags.l", "tags.r"].into_iter().enumerate() { p.turn(rig.bone(b), Vec3::Z, 5.0 * stir(c * 0.5, seed ^ (95 + i as u64))); }
    // ---- letters: the last one that was given still glows a little
    for i in 0..8 { p.lamp[i] = 0.05 + if i == (mix((c / 47.0) as u64 ^ seed) % 7) as usize { 0.22 + 0.06 * stir(c * 7.0, seed ^ 91) } else { 0.0 }; }
    p.lamp[8] = 0.85 + 0.10 * stir(c * 0.8, seed ^ 93);
    p.lamp[9] = if stir(c * 5.0, seed ^ 94) > 0.88 { 0.6 } else { 1.0 };
    dock::habit(rig, p, n);
}
/// Which way a jaw and a rib have to turn to open.
fn jaw_side(i: usize) -> f32 {
    if i % 2 == 0 { -1.0 } else { 1.0 }
}
fn clasp_side(i: usize) -> f32 {
    if i % 2 == 0 { 1.0 } else { -1.0 }
}

// ------------------------------------------------------------------------------------------------ what she does with them

/// Everything one has to know while a score is written: her parts, whoever is in it, and how far each hand has got.
struct Aunt<'a> {
    rig: &'a Rig,
    j: &'a Job,
    d: dock::Dock,
    m: Hands,
    fig: [u8; 6],
    /// how large they are, 1 for 1.65 m
    big: f32,
    ring: Id,
    hub: Id,
    /// her neck, and her head on it
    aunt: Id,
    nod: Id,
    gaze: Id,
    hands: [Hand; 3],
    /// which way she looks, in degrees, so that she never turns round the long way; and at which side of them she is
    yaw: f32,
    side: f32,
}
const EYE: usize = 0;
const HAND: usize = 1;
const TAP: usize = 2;

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let worn = s.dice.range(0.05, 0.45);
    let m = Hands::new(j.cruel, worn, 1.52 - 0.50 * j.cruel);
    let arms = ["eye", "hand", "tap"].map(|n| rig.arm(n));
    let mut a = Aunt { rig, j, d: dock::Dock::of(rig), m, fig: figures(j), big: (j.tall / 1.65).clamp(0.6, 1.6), ring: rig.bone("ring"), hub: rig.bone("hub"), aunt: rig.bone("auntie"), nod: rig.bone("nod"), gaze: rig.bone("gaze"), hands: arms.map(|k| s.hand(k)), yaw: 0.0, side: 1.0 };
    a.begins(&mut s);
    match j.option {
        1 => a.glance(&mut s),
        2 => a.wanted(&mut s),
        3 => a.plead(&mut s),
        _ => a.full(&mut s),
    }
    s.done()
}

impl Aunt<'_> {
    /// What belongs to the score from the first moment on, and how it stands then.
    fn begins(&mut self, s: &mut Score) {
        for (i, arm) in ["eye", "hand", "tap"].into_iter().enumerate() {
            let r = self.rig.bone(REST[i]);
            s.rests(self.rig.arm(arm), Spot::On(r, Vec3::ZERO), Way::With(r, Vec3::NEG_Y));
        }
        for i in 0..8 { s.mine_lamp(i); s.lamp(i, 0.0, 0.3, 0.04); }
        // (she nods first, and then leans to the side)
        for d in [Dof::RX, Dof::RZ] { s.set(self.nod, d, 0.0); }
        for b in DRUM.into_iter().chain(RAY).chain(JAW).chain(CLASP) { s.mine(self.rig.bone(b)); }
        for i in 0..4 { let (deg, _) = self.ray(i, 0.0); s.set(self.rig.bone(RAY[i]), Dof::RZ, deg * 0.7); s.set(self.rig.bone(JAW[i]), Dof::RY, jaw_side(i) * 30.0); }
        for (i, b) in CLASP.into_iter().enumerate() { s.set(self.rig.bone(b), Dof::RY, clasp_side(i) * 48.0); }
        for b in ["needle.whole", "needle.parts"] { s.mine(self.rig.bone(b)); s.set(self.rig.bone(b), Dof::RZ, 100.0); }
        // the verdict before this one stands until somebody is there; then the drums run home, one after another
        let mut old = Dice::new(mix(self.j.seed ^ 0x01D));
        let first = s.dice.chance(0.5);
        for i in 0..6 {
            let b = self.rig.bone(DRUM[i]);
            s.set(b, Dof::RX, shows(old.below(6) as u8));
            let t = 0.9 + 0.28 * if first { i } else { 5 - i } as f32;
            s.go(b, Dof::RX, t, 0.7, shows(BLANK) - 360.0, Ease::Notch(5));
            s.sound(t + 0.62, "arm.mill.drum", Spot::On(b, Vec3::ZERO), 0.35, 1.25);
        }
    }

    // ---------------------------------------------------------------- what she is made of, as things that can be done

    /// A place on whatever has them from behind.
    fn on(&self, p: Vec3) -> Spot {
        Spot::On(self.hub, p)
    }
    fn seat(&self) -> Vec3 {
        Vec3::from(SEAT) - Vec3::Y * (self.big - 1.0) * 0.26
    }
    /// Where their shoulder or hip is, from there.
    fn root(&self, p: Part) -> Vec3 {
        let b = self.big;
        self.seat() + if p.arm() { Vec3::new(p.side() * 0.206 * b, 0.381 * b, 0.0) } else { Vec3::new(p.side() * 0.106 * b, -0.037 * b, 0.0) }
    }
    /// Where their face is, in the room, when they are in the middle of the ring.
    fn face(&self) -> Vec3 {
        Vec3::from(HUB) + self.seat() + Vec3::new(0.0, 0.678, -0.177) * self.big
    }
    /// The angle and the length of the bone that has a wrist (0, 1) or an ankle (2, 3), when they are spread; `wide` 1 as wide as they go.
    fn ray(&self, i: usize, wide: f32) -> (f32, f32) {
        let b = self.big;
        let c = self.seat() - Vec3::Z * SEAT[2];
        let p = if i < 2 { c + Vec3::new(0.600, 0.575, 0.0) * b } else { c + Vec3::new(0.272, -0.655, 0.0) * b };
        // (as it takes them out of the frame)
        let q = if i < 2 { Vec3::new(0.38, 0.49, 0.0) } else { Vec3::new(0.16, -0.83, 0.0) };
        let v = q.lerp(p, wide);
        ([1.0f32, -1.0, -1.0, 1.0][i] * v.x.atan2(v.y.abs()).to_degrees(), v.length())
    }
    /// All four of them so wide.
    fn spreads(&self, s: &mut Score, i: usize, t: f32, secs: f32, wide: f32, e: Ease) -> f32 {
        let (deg, long) = self.ray(i, wide);
        s.go(self.rig.bone(RAY[i]), Dof::RZ, t, secs, deg, e);
        s.go(self.rig.bone(SLIDE[i]), Dof::Y, t, secs, (long - NEAR[i / 2]) * if i < 2 { 1.0 } else { -1.0 }, e)
    }
    fn hold(&self, i: usize) -> Spot {
        self.rig.at(HOLD[i])
    }
    /// The hand at the end of one of them: open or shut.
    fn jaw(&self, s: &mut Score, i: usize, t: f32, open: bool) {
        let b = self.rig.bone(JAW[i]);
        s.go(b, Dof::RY, t, if open { 0.22 } else { 0.16 }, if open { jaw_side(i) * 72.0 } else { 0.0 }, if open { Ease::Out } else { Ease::Hit });
        s.sound(t + 0.14, if open { "arm.mill.unlatch" } else { "arm.mill.clamp" }, self.hold(i), 0.5, 1.15);
    }
    /// The ring goes round to such an angle, and the stars that drive it with it.
    fn turns(&self, s: &mut Score, t: f32, secs: f32, to: f32, e: Ease) -> f32 {
        for b in STAR { s.go(self.rig.bone(b), Dof::RZ, t, secs, to * DRIVE, e); }
        let was = s.now(self.ring, Dof::RZ, t);
        s.hum(t, secs, "arm.on.mill.ring", Spot::On(self.ring, Vec3::Y * -R), (0.25 + (to - was).abs() / secs.max(0.1) / 220.0).min(0.8), 1.0);
        if let Ease::Notch(n) = e { for i in 0..n { s.sound(t + secs * (i as f32 + 0.45) / n as f32, "arm.mill.ratchet", Spot::On(self.ring, Vec3::Y * -R), 0.5, 0.95 + 0.02 * i as f32); } }
        s.go(self.ring, Dof::RZ, t, secs, to, e)
    }
    /// The same a long way: it comes up to speed, runs, and is let run down. Says when it stands.
    fn sweeps(&self, s: &mut Score, t: f32, to: f32) -> f32 {
        let was = s.now(self.ring, Dof::RZ, t);
        let (far, d) = ((to - was).abs(), (to - was).signum());
        // (so many degrees a second; the curves at both ends are made to meet it)
        let (up, down) = (1.0f32, 1.8f32);
        let v = 165.0f32.min(far / ((up + down) / 2.3 + 0.05));
        let (a, c) = (v * up / 2.3, v * down / 2.3);
        let mid = (far - a - c).max(0.0) / v;
        self.turns(s, t, up, was + d * a, Ease::In);
        if mid > 0.01 { self.turns(s, t + up, mid, to - d * c, Ease::Line); }
        self.turns(s, t + up + mid, down, to, Ease::Out)
    }
    /// Such a drum falls to such a figure, over so many flaps.
    fn falls(&self, s: &mut Score, i: usize, t: f32, figure: u8, round: i32) -> f32 {
        let b = self.rig.bone(DRUM[i]);
        let was = s.now(b, Dof::RX, t);
        let to = shows(figure);
        let to = to - 360.0 * ((to - was) / 360.0).ceil() - 360.0 * round as f32;
        let flaps = (((was - to) / 51.43).round() as i32).clamp(1, 14);
        let secs = 0.16 + 0.085 * flaps as f32;
        s.go(b, Dof::RX, t, secs, to, Ease::Notch(flaps as u8));
        s.sound(t, "arm.mill.drum", Spot::On(b, Vec3::ZERO), 0.8, 0.95 + 0.03 * figure as f32);
        s.cue(t + secs, What::Jolt(0.04));
        t + secs
    }
    fn drum_of(&self, p: Part) -> usize {
        READS.iter().position(|q| *q == p).unwrap_or(2)
    }
    /// She goes somewhere with the end of her neck, looking at something: first her face, then the rest of her.
    #[allow(clippy::too_many_arguments)]
    fn goes(&mut self, s: &mut Score, t: f32, secs: f32, to: Vec3, look: Vec3, tilt: f32, e: Ease) -> f32 {
        let from = Vec3::from(AUNT);
        for (d, v) in [(Dof::X, to.x - from.x), (Dof::Y, to.y - from.y), (Dof::Z, to.z - from.z)] { s.go(self.aunt, d, t, secs, v, e); }
        self.looks(s, t, secs * 0.75, to, look, tilt);
        t + secs
    }
    /// She turns her face to something, from where she is or is going to be.
    fn looks(&mut self, s: &mut Score, t: f32, secs: f32, at: Vec3, look: Vec3, tilt: f32) {
        let d = look - (at + Vec3::Y * 0.24);
        let yaw = (-d.x).atan2(-d.z).to_degrees();
        self.yaw = yaw + 360.0 * ((self.yaw - yaw) / 360.0).round();
        let nod = d.y.atan2(d.x.hypot(d.z)).to_degrees().clamp(-50.0, 60.0);
        for (b, dof, v) in [(self.nod, Dof::RX, nod), (self.nod, Dof::RZ, tilt), (self.aunt, Dof::RY, self.yaw)] { s.go(b, dof, t, secs, v, Ease::Soft); }
    }
    /// Where she is just then.
    fn she(&self, s: &Score, t: f32) -> Vec3 {
        Vec3::from(AUNT) + Vec3::new(s.now(self.aunt, Dof::X, t), s.now(self.aunt, Dof::Y, t), s.now(self.aunt, Dof::Z, t))
    }
    /// Her own face, for whoever has to look at it.
    fn her_face(&self) -> Spot {
        Spot::On(self.nod, Vec3::new(0.0, 0.24, -0.17))
    }
    /// The ruff: 0 it lies flat round her neck, as they were worn .. 1 it stands up behind her head, as with a snake.
    fn ruff(&self, s: &mut Score, t: f32, secs: f32, open: f32) {
        for (i, b) in RUFF.into_iter().enumerate() { s.go(self.rig.bone(b), Dof::RX, t + 0.03 * (i as f32 - 5.0).abs(), secs, -66.0 * open, Ease::Snap); }
        if open > 0.6 { s.sound(t, "arm.mill.ribs", self.her_face(), 0.4, 1.5); }
    }
    /// The teeth of the ring come in, one after another: 0 folded back .. 1 a hand's breadth from them.
    fn tooth(&self) -> f32 {
        // (whoever is large leaves them less room)
        84.0 - ((self.big - 1.0) * 95.0).clamp(0.0, 46.0)
    }

    // ---------------------------------------------------------------- getting hold of them

    /// Down into the ring in their frame; the hand behind them comes out and shuts, takes wrists and ankles out of the cuffs, and draws them back and apart.
    fn takes(&mut self, s: &mut Score, t: f32) -> f32 {
        let (rig, j, d) = (self.rig, self.j, self.d);
        for i in 0..4 { self.spreads(s, i, (t - 1.6).max(0.0), 0.8, 0.0, Ease::Soft); self.jaw(s, i, (t - 1.4).max(0.0), true); }
        for (i, b) in CLASP.into_iter().enumerate() { s.go(rig.bone(b), Dof::RY, (t - 1.6).max(0.0), 0.6, clasp_side(i) * 58.0, Ease::Soft); }
        s.hum(t - 1.1, 1.3, "arm.on.mill.ram", Spot::On(self.hub, Vec3::ZERO), 0.45, 0.9);
        let t = s.go(self.hub, Dof::Z, t - 1.1, 1.3, OUT, Ease::Stalk);
        // ---- it shuts round them from behind, rib by rib
        let shut = clasp_side(0) * (self.big - 1.0).max(0.0) * 62.0;
        let ribs: Vec<(Id, Dof, f32)> = CLASP.iter().enumerate().map(|(i, b)| (rig.bone(b), Dof::RY, if i % 2 == 0 { shut } else { -shut })).collect();
        let one = self.m.secsish(0.36);
        let e = s.closes_like_ribs(&ribs, t, one);
        s.sound(t, "arm.mill.ribs", Spot::On(self.hub, Vec3::ZERO), 0.8, 1.0);
        s.seat(0, t + 0.1, 0.4, self.on(self.seat()), Quat::IDENTITY, Ease::Soft);
        s.cue(t + 0.5, What::Dread(0.4));
        if j.awake { s.say(t + 0.7, Voice::Victim, "held"); }
        // ---- wrists and ankles, in any order; whoever fights has one of them for a moment
        let mut order = [0usize, 1, 2, 3];
        s.dice.shuffle(&mut order);
        let mut end = e;
        let mut t0 = t + (e - t) * 0.55;
        for (n, i) in order.into_iter().enumerate() {
            let has = j.has & Part::of(ENDS[i]).bit() != 0;
            if !has { self.jaw(s, i, t0 + 0.2, false); s.pin(0, ENDS[i], t0, 0.1, self.hold(i), 0.0, Ease::Out); continue; }
            d.lets_go(s, ENDS[i], t0);
            let free = if n > 0 && s.dice.chance(0.55 * j.fight) { s.dice.range(0.5, 1.1) } else { 0.0 };
            if free > 0.0 {
                // (it got away; it is fetched)
                let was = Spot::On(if i < 2 { d.cuffs[i] } else { d.loops[i - 2] }, Vec3::ZERO);
                s.pin(0, ENDS[i], t0, 0.12, was, 0.0, Ease::Out);
                s.sound(t0 + 0.1, "arm.mill.slip", self.hold(i), 0.5, 1.0);
            }
            s.pin(0, ENDS[i], t0 + free + 0.12, 0.26, self.hold(i), 1.0, Ease::Snap);
            self.jaw(s, i, t0 + free + 0.30, false);
            end = end.max(t0 + free + 0.5);
            t0 += s.dice.range(0.22, 0.42) + free * 0.6;
        }
        // ---- the frame goes up and leaves them there; back they go into the ring, and are drawn apart until nothing hangs through
        d.lowers(s, end + 0.1, 1.6, 0.0);
        // (its straps are drawn up meanwhile, so that nothing hangs before their face)
        for (i, b) in d.loops.into_iter().enumerate() { s.go(b, Dof::Y, end + 0.4, 1.2, 0.86, Ease::Oil); s.go(b, Dof::X, end + 0.4, 1.2, [-0.16, 0.16][i], Ease::Oil); s.go(b, Dof::Z, end + 0.4, 1.2, 0.10, Ease::Oil); }
        s.hum(end, 1.3, "arm.on.mill.ram", Spot::On(self.hub, Vec3::ZERO), 0.5, 0.8);
        let back = s.go(self.hub, Dof::Z, end, 1.3, 0.0, Ease::Oil);
        let mut last = back;
        for (n, i) in order.into_iter().enumerate() {
            let q = end + 0.35 + 0.15 * n as f32;
            let e = self.spreads(s, i, q, 1.0, 1.03, Ease::Oil);
            last = last.max(self.spreads(s, i, e + 0.05, 0.3, 1.0, Ease::Soft));
        }
        s.sound(last - 0.3, "arm.mill.strain", Spot::On(self.hub, Vec3::ZERO), 0.6, 1.1);
        s.cue(last - 0.3, What::Hurt(0.12));
        last
    }
    /// The same backwards: the frame comes down, and has them again.
    fn gives_back(&mut self, s: &mut Score, t: f32) -> f32 {
        let (rig, j, d) = (self.rig, self.j, self.d);
        d.lowers(s, t, 1.5, LOW);
        for b in d.loops { for q in [Dof::X, Dof::Y, Dof::Z] { s.go(b, q, t + 0.2, 1.2, 0.0, Ease::Oil); } }
        for i in 0..4 { self.spreads(s, i, t + 0.3, 1.1, 0.0, Ease::Oil); }
        let t = s.go(self.hub, Dof::Z, t + 0.5, 1.2, OUT, Ease::Oil);
        let t = t.max(s.now(self.hub, Dof::Z, t));
        for i in 0..4 { self.jaw(s, i, t + 0.12, true); }
        let e = d.takes_back(s, rig, j, t + 0.2, 0.45);
        for (i, b) in CLASP.into_iter().enumerate() { s.go(rig.bone(b), Dof::RY, t + 0.5 + 0.06 * i as f32, 0.5, clasp_side(i) * 58.0, Ease::Snap); }
        s.go(self.hub, Dof::Z, e + 0.1, 1.0, 0.0, Ease::Oil);
        e
    }

    // ---------------------------------------------------------------- looking at them

    /// The three cars run to where they are wanted: her hand to such an angle in the room, her eye so far behind it and her knocker so far before it.
    fn posts(&mut self, s: &mut Score, t: f32, secs: f32, hand: f32, eye: f32, tap: f32) -> f32 {
        let ring = |s: &Score, t: f32| s.now(self.ring, Dof::RZ, t);
        let was = s.now(self.rig.bone(CAR[HAND]), Dof::RZ, t) + FOOT[HAND] + ring(s, t);
        let to = hand - 360.0 * ((hand - was) / 360.0).round();
        // (they are quick, but they have a weight)
        let secs = secs.max(((to - was).abs() + 25.0) / 95.0);
        let then = ring(s, t + secs);
        for (i, v) in [(HAND, to), (EYE, to - eye), (TAP, to + tap)] {
            let e = *s.dice.pick(&[Ease::Oil, Ease::Soft, Ease::Stalk]);
            s.go(self.rig.bone(CAR[i]), Dof::RZ, t, secs, v - FOOT[i] - then, e);
        }
        s.hum(t, secs, "arm.on.mill.rail", Spot::On(self.rig.arms[self.hands[HAND].arm].foot, Vec3::ZERO), 0.3, 1.5);
        secs
    }
    fn says(&self, s: &mut Score, t: f32, about: &'static str) {
        s.say(t, Voice::Head, about);
    }
    fn answers(&self, s: &mut Score, t: f32, about: &'static str) {
        if self.j.awake && self.j.has & Part::Head.bit() != 0 { s.say(t, Voice::Victim, about); }
    }
    /// She knocks on a place: the note is what the thing is worth.
    fn knocks(&mut self, s: &mut Score, at: Spot, way: Vec3, times: i32, figure: u8) {
        let mut h = self.hands[TAP];
        let d = way.normalize_or(Vec3::NEG_Z);
        s.point(&h, Way::To(at), 0.35);
        for n in 0..times {
            let q = self.m.secsish(s.dice.range(0.17, 0.26));
            s.to(&mut h, at.off((d * 0.13).into()), if n == 0 { 0.30 } else { q }, Ease::Soft);
            s.to(&mut h, at.off((d * 0.012).into()), 0.10, Ease::Hit);
            s.sound(h.t, if figure < 2 { "arm.mill.ring1" } else { "arm.mill.ring3" }, at, 0.75, 0.62 + 0.115 * figure as f32 + 0.03 * (n % 2) as f32);
            s.cue(h.t, What::Hurt(0.04));
            if figure < 2 { s.fx(h.t, 0.12, Fx::Shards, at, d.into(), 0.5); }
            s.to(&mut h, at.off((d * 0.10).into()), 0.13, Ease::Out);
        }
        self.hands[TAP] = h;
    }
    /// The figure for a part: its drum falls, sticks now and then until she looks at it, and she says it. Says when.
    fn tells(&mut self, s: &mut Score, p: Part, t: f32) -> f32 {
        let (i, fig) = (self.drum_of(p), self.fig[p as usize]);
        let b = self.rig.bone(DRUM[i]);
        let at = Vec3::from(drum_at(i).0) + Vec3::Y * 0.3;
        let e = if s.dice.chance(0.13 + 0.10 * self.m.worn) {
            // (it hangs between two; she has only to look at it)
            let was = s.now(b, Dof::RX, t);
            let to = shows(fig) - 360.0 * ((shows(fig) - was) / 360.0).ceil();
            let e = s.go(b, Dof::RX, t, 0.7, to + 25.0 + if to + 25.0 > was { -51.4 } else { 0.0 }, Ease::Notch(4));
            s.sound(t, "arm.mill.drum", Spot::On(b, Vec3::ZERO), 0.7, 0.9);
            s.sound(e, "arm.mill.groan", Spot::On(b, Vec3::ZERO), 0.3, 1.6);
            let she = self.she(s, e);
            self.looks(s, e + 0.25, 0.3, she, at, 0.0);
            self.falls(s, i, e + 0.9, fig, 0)
        } else {
            let round = s.dice.int(0, 1);
            self.falls(s, i, t, fig, round)
        };
        self.says(s, e + 0.05, FIGURE[fig as usize]);
        if fig < 3 { s.cue(e + 0.3, What::Dread(0.14)); }
        if s.dice.chance(if fig < 2 { 0.8 } else { 0.25 }) { self.answers(s, e + 1.1, if fig < 3 { "told.bad" } else { "told.good" }); }
        e
    }
    /// All free arms and she herself stop, and look at whoever stands there; and then they go on.
    fn sees_you(&mut self, s: &mut Score, t: f32) -> f32 {
        if self.j.at == Vec3::ZERO { return t; }
        let eyes = self.j.at;
        let she = self.she(s, t);
        self.looks(s, t, 0.3, she, eyes, -8.0);
        for h in [EYE, TAP] {
            let mut q = Hand { t: t.max(self.hands[h].t), ..self.hands[h] };
            s.point(&q, Way::To(Spot::At(eyes)), 0.25);
            s.open(&q, 1.0, 0.2, Ease::Snap);
            q.t += 1.0;
            self.hands[h] = q;
        }
        self.says(s, t + 0.4, "you");
        t + 1.3 + 0.8 * self.j.cruel
    }

    /// One limb of theirs: the ring goes on, a hand feels it, takes it out of the one that has it, bends it as it is made to bend and a little further; it is knocked on twice,
    /// and its figure falls. Says when the next may begin.
    fn limb(&mut self, s: &mut Score, p: Part, t: f32, turn: f32) -> f32 {
        let (rig, j, m, b) = (self.rig, self.j, self.m, self.big);
        let i = [Part::ArmL, Part::ArmR, Part::LegL, Part::LegR].iter().position(|q| *q == p).unwrap_or(0);
        let (side, arm, w) = (p.side(), p.arm(), ENDS[i]);
        let root = self.root(p);
        // ---- the ring goes on, the cars run, and whoever it is is leaned over a little, so that it comes to the light
        let e = *s.dice.pick(&[Ease::Notch(4), Ease::Notch(3), Ease::Oil, Ease::Oil]);
        let long = m.secsish(1.25);
        let to = s.now(self.ring, Dof::RZ, t) + turn;
        self.turns(s, t, long, to, e);
        let lean = side * s.dice.range(3.0, 15.0) * if s.dice.chance(0.8) { 1.0 } else { -0.5 };
        s.go(self.hub, Dof::RZ, t + 0.1, long * 1.2, lean, Ease::Oil);
        let limb = if arm { 90.0 - side * 63.0 } else { 270.0 + side * 17.0 };
        let near = [s.dice.range(-10.0, 18.0) * -side, s.dice.range(64.0, 88.0), s.dice.range(64.0, 88.0)];
        let long = self.posts(s, t, long, limb + near[0], near[1], near[2]);
        // ---- she looks on from the other side
        let lift = if arm { 0.0 } else { -0.55 * b };
        let she = self.face() + Vec3::new(-side * s.dice.range(0.46, 0.62), -0.24 + lift + s.dice.range(-0.12, 0.10), -s.dice.range(0.42, 0.62) + 0.12 * j.cruel);
        let mid = Vec3::from(HUB) + root + Vec3::new(side * 0.20, if arm { 0.05 } else { -0.35 }, 0.0) * b;
        self.goes(s, t + 0.2, m.secsish(1.3), she, mid, -side * s.dice.clone().range(4.0, 14.0), *s.dice.clone().pick(&[Ease::Soft, Ease::Stalk, Ease::Oil]));
        self.says(s, t + 0.5, ["arm.l", "arm.r", "leg.l", "leg.r"][i]);
        for h in &mut self.hands { h.t = h.t.max(t + long * 0.55); }
        let (mut h, mut eye) = (self.hands[HAND], self.hands[EYE]);
        let hub = self.hub;
        let at = move |v: [f32; 3]| Spot::On(hub, root + Vec3::new(side * v[0], v[1], v[2]) * b);
        if j.has & p.bit() == 0 {
            // ---- there is none. The hand shuts on the air where it ought to be, opens, and tries again
            let gone = at(if arm { [0.36, 0.14, -0.02] } else { [0.16, -0.60, 0.0] });
            s.point(&h, Way::To(gone), 0.4);
            s.to(&mut h, gone.off([0.0, 0.05, -0.25]), m.secsish(0.7), Ease::Snap);
            for n in 0..2 { s.open(&h, 1.0, 0.2, Ease::Out); s.to(&mut h, gone, m.secsish(0.3), Ease::Oil); s.open(&h, 0.0, 0.14, Ease::Hit); s.sound(h.t + 0.1, "arm.mill.clamp", gone, 0.5, 1.3); s.wait(&mut h, 0.45); if n == 0 { s.to(&mut h, gone.off([side * 0.06, 0.10, -0.06]), 0.3, Ease::Out); } }
            s.point(&eye, Way::To(Spot::limb(p.root(), [0.0; 3])), 0.3);
            s.to(&mut eye, Spot::limb(p.root(), [side * 0.16, 0.05, -0.40]), m.secsish(0.7), Ease::Stalk);
            s.wait(&mut eye, 0.6);
            self.says(s, h.t - 0.3, "none");
            let e = self.tells(s, p, h.t + 0.1);
            s.home(&mut h, 0.8);
            (self.hands[HAND], self.hands[EYE]) = (h, eye);
            return e + 0.4;
        }
        // ---- the hand: feels, comes near, takes hold; and what had it lets go
        let wrist = Spot::limb(w, [0.0; 3]);
        let way = if arm { Vec3::new(side * 0.2, -0.55, -0.85) } else { Vec3::new(side * 0.55, -0.15, -0.85) };
        s.point(&h, Way::To(Spot::limb(p.mid(), [0.0; 3])), 0.4);
        if s.dice.chance(0.22 + 0.30 * j.cruel) { s.feels_first(&mut h, &m, p.root(), p.mid(), Vec3::new(side * 0.3, 0.0, -1.0)); }
        if j.awake {
            if arm { s.sees(0, h.t, Some(Spot::On(rig.arms[h.arm].tool, Vec3::ZERO))); } else {
                s.go(self.gaze, Dof::X, h.t, 0.5, side * 0.75, Ease::Soft);
                s.go(self.gaze, Dof::Y, h.t, 0.5, -1.0, Ease::Soft);
                s.sees(0, h.t, Some(Spot::On(self.gaze, Vec3::ZERO)));
            }
        }
        s.point(&h, Way::To(wrist), 0.35);
        s.comes_near(&mut h, &m, wrist, way, 0.26);
        s.grips(&mut h, &m, wrist);
        s.seize(rig, &mut h, 0, w);
        self.jaw(s, i, h.t - 0.05, true);
        // the eye comes to see how the joint does it
        let joint = Spot::limb(p.mid(), [0.0; 3]);
        eye.t = eye.t.max(h.t - 1.2);
        s.point(&eye, Way::To(joint), 0.35);
        // (from a place of its own, for a joint swings about: only its look goes with it)
        let post = at(if arm { [0.10, s.dice.range(0.05, 0.30), -0.52] } else { [0.22, s.dice.range(-0.30, -0.12), -0.52] });
        s.to(&mut eye, post, m.secsish(0.9), *s.dice.clone().pick(&[Ease::Stalk, Ease::Oil, Ease::Soft]));
        s.fight(0, h.t, 0.4, (j.fight * 0.9 + 0.15).min(1.0));
        // ---- and now it is bent
        let hurt = |s: &mut Score, t: f32, v: f32| { s.cue(t, What::Hurt(v)); s.sound(t, "arm.mill.strain", joint, 0.35 + v, 1.25 - 0.4 * v); };
        let times = s.dice.int(2, 3) + (j.cruel > 0.6) as i32;
        let way_of = if arm { s.dice.weighted(&[1.2, 1.0, 0.9, 0.9]) } else { s.dice.weighted(&[1.3, 0.9, 0.8, 0.9]) };
        let mut knock = [Spot::limb(p.root(), [0.0, -0.13 * b, -0.035]), Spot::limb(p.mid(), [0.0, -0.10 * b, -0.030])];
        let mut caught = true;
        match (arm, way_of) {
            // to the shoulder and out again, so many times, each time a little further
            (true, 0) => {
                for n in 0..times {
                    let q = m.secsish(s.dice.range(0.42, 0.60));
                    let k = n as f32 / times as f32;
                    s.to(&mut h, at([0.03 - 0.03 * k, 0.17 - 0.05 * k, -0.15 - 0.02 * k]), q, if n + 1 == times { Ease::Hit } else { Ease::Oil });
                    hurt(s, h.t, 0.05 + (0.10 + 0.25 * j.cruel) * k);
                    if n + 1 == times { let w = 0.3 * j.cruel; s.wait(&mut h, w); }
                    s.to(&mut h, at([0.41, 0.12, -0.06]), q * 0.9, Ease::Oil);
                }
            }
            // all the way round, like a sail of a mill: forward, or backward
            (true, 1) => {
                let d = s.dice.sign();
                let one = m.secsish(s.dice.range(0.15, 0.24));
                let c = |a: f32| { let (s, c) = (a * d).to_radians().sin_cos(); at([0.17, 0.385 * c, -0.385 * s]) };
                s.to(&mut h, c(0.0), m.secsish(0.5), Ease::Soft);
                for n in 1..=8 { s.to(&mut h, c(n as f32 * 45.0), one * if n == 5 || n == 4 { 1.7 } else { 1.0 }, Ease::Line); if n == 5 { hurt(s, h.t, 0.10 + 0.2 * j.cruel); } }
                s.to(&mut h, at([0.41, 0.12, -0.06]), m.secsish(0.5), Ease::Soft);
            }
            // drawn out as far as it goes, held there, and let fall: there is something in an arm that falls like that, or there is not
            (true, 2) => {
                s.to(&mut h, at([0.448, 0.05, -0.03]), m.secsish(0.8), Ease::Oil);
                let q = m.secsish(0.8) + 0.7 * j.cruel;
                s.shake(&h, q, 0.006, 19.0);
                s.wait(&mut h, q);
                hurt(s, h.t - q * 0.6, 0.15 + 0.2 * j.cruel);
                s.pin(0, w, h.t, 0.06, at([0.448, 0.05, -0.03]), 0.0, Ease::Out);
                s.open(&h, 1.0, 0.10, Ease::Snap);
                s.sound(h.t, "arm.mill.unlatch", wrist, 0.5, 1.2);
                s.wait(&mut h, m.secsish(0.9));
                let low = at([0.07, -0.40, -0.06]);
                s.to(&mut h, low, m.secsish(0.5), Ease::Snap);
                s.open(&h, 0.06, 0.14, Ease::Hit);
                s.pin(0, w, h.t, 0.18, Spot::On(rig.arms[h.arm].tool, Vec3::NEG_Y * rig.arms[h.arm].l3), 1.0, Ease::Snap);
                s.sound(h.t + 0.1, "arm.mill.clamp", low, 0.5, 1.1);
                s.wait(&mut h, 0.25);
                s.to(&mut h, at([0.40, 0.12, -0.08]), m.secsish(0.7), Ease::Oil);
            }
            // before the lens, and its fingers are counted
            (true, _) => {
                s.to(&mut h, at([0.25, 0.09, -0.30]), m.secsish(0.7), Ease::Oil);
                let palm = Spot::limb([J::HandL, J::HandR][i], [0.0, -0.02, 0.0]);
                eye.t = eye.t.max(h.t - 0.5);
                s.point(&eye, Way::To(palm), 0.3);
                s.to(&mut eye, at([0.20, 0.18, -0.64]), m.secsish(0.6), Ease::Stalk);
                self.hands[TAP].t = self.hands[TAP].t.max(h.t - 0.6);
                self.says(s, h.t + 0.1, "fist");
                if j.awake { s.fist(0, i, h.t + 0.5, 0.35, Some(1.0)); s.fist(0, i, h.t + 1.2, 0.4, Some(0.0)); s.fist(0, i, h.t + 3.0, 0.4, None); }
                let mut k = self.hands[TAP];
                s.point(&k, Way::To(palm), 0.3);
                for n in 0..s.dice.int(4, 5) {
                    let q = palm.off([-0.035 + 0.018 * n as f32, -0.035, -0.035]);
                    s.to(&mut k, q.off([0.0, 0.0, -0.07]), if n == 0 { m.secsish(0.6) } else { 0.16 }, Ease::Soft);
                    s.to(&mut k, q, 0.08, Ease::Hit);
                    s.sound(k.t, "arm.mill.tap", q, 0.3, 1.3 + 0.08 * n as f32);
                }
                s.to(&mut k, palm.off([0.0, 0.0, -0.25]), 0.3, Ease::Out);
                self.hands[TAP] = k;
                h.t = h.t.max(k.t - 0.2);
                s.to(&mut h, at([0.40, 0.13, -0.08]), m.secsish(0.5), Ease::Soft);
            }
            // taken up behind, as a smith takes up a horse's foot
            (false, 0) => {
                s.to(&mut h, at([0.03, -0.37, 0.265]), m.secsish(1.0), Ease::Oil);
                hurt(s, h.t, 0.10);
                let sole = Spot::limb(w, [0.0, -0.065 * b, 0.0]);
                s.point(&eye, Way::To(sole), 0.3);
                eye.t = eye.t.max(h.t - 0.6);
                s.to(&mut eye, at([-0.02, -0.72, 0.10]), m.secsish(0.7), Ease::Oil);
                knock = [sole, sole.off([0.0, 0.0, -0.05])];
                self.hands[TAP].t = self.hands[TAP].t.max(h.t - 0.5);
                let fig = self.fig[p as usize];
                self.knocks(s, knock[0], Vec3::new(0.0, -1.0, -0.2), 2, fig);
                h.t = h.t.max(self.hands[TAP].t - 0.1);
                s.to(&mut h, at([0.16, -0.60, -0.04]), m.secsish(0.7), Ease::Oil);
                caught = false;
            }
            // the knee, back and forth, and once more
            (false, 1) => for n in 0..times {
                let q = m.secsish(s.dice.range(0.40, 0.55));
                s.to(&mut h, at([0.04, -0.42, 0.235]), q, if n + 1 == times { Ease::Hit } else { Ease::Oil });
                hurt(s, h.t, 0.06 + 0.20 * j.cruel * n as f32 / times as f32);
                s.to(&mut h, at([0.17, -0.615, -0.03]), q, Ease::Oil);
            },
            // straight, and wrung like a cloth
            (false, 2) => {
                s.to(&mut h, at([0.19, -0.622, -0.01]), m.secsish(0.6), Ease::Oil);
                for n in 0..2 {
                    let a = if n == 0 { 46.0 } else { -40.0 };
                    s.roll(&h, a, m.secsish(0.5), Ease::Oil);
                    for v in [[0.13, -0.620, -0.06], [0.22, -0.605, 0.04]] { s.to(&mut h, at(v), m.secsish(0.3), Ease::Soft); }
                    hurt(s, h.t, 0.10 + 0.18 * j.cruel);
                }
                s.roll(&h, 0.0, 0.4, Ease::Snap);
                s.to(&mut h, at([0.16, -0.62, -0.02]), m.secsish(0.3), Ease::Soft);
            }
            // lifted, let go, and one looks how often it swings
            (false, _) => {
                let high = at([0.05, -0.42, 0.24]);
                s.to(&mut h, high, m.secsish(0.8), Ease::Oil);
                s.wait(&mut h, 0.2 + 0.5 * j.cruel);
                s.open(&h, 1.0, 0.1, Ease::Snap);
                s.sound(h.t, "arm.mill.unlatch", wrist, 0.5, 1.2);
                let mut q = h.t;
                for (v, long) in [([0.10f32, -0.60, -0.23f32], 0.36), ([0.08, -0.615, 0.17], 0.62), ([0.08, -0.63, -0.11], 0.58), ([0.08, -0.638, 0.06], 0.54), ([0.08, -0.64, 0.0], 0.4)] { q = s.pin(0, w, q, long, at(v), 0.9, Ease::Soft); }
                s.to(&mut h, high.off([side * 0.10, 0.02, 0.12]), 0.4, Ease::Out);
                h.t = h.t.max(q - 0.3);
                s.to(&mut h, at([0.08, -0.64, 0.0]), m.secsish(0.4), Ease::Snap);
                s.open(&h, 0.06, 0.14, Ease::Hit);
                s.pin(0, w, h.t, 0.12, Spot::On(rig.arms[h.arm].tool, Vec3::NEG_Y * rig.arms[h.arm].l3), 1.0, Ease::Snap);
                s.sound(h.t + 0.1, "arm.mill.clamp", wrist, 0.5, 1.1);
                s.wait(&mut h, 0.2);
            }
        }
        // ---- knocked on, above and below; and what is thought of it falls
        let fig = self.fig[p as usize];
        if caught {
            self.hands[TAP].t = self.hands[TAP].t.max(h.t - 0.45);
            let way = Vec3::new(side * 0.25, 0.1, -1.0);
            if s.dice.chance(0.5) { knock.reverse(); }
            for q in knock { let n = if s.dice.chance(0.2) { 2 } else { 1 }; self.knocks(s, q, way, n, fig); }
        }
        let told = self.tells(s, p, self.hands[TAP].t + s.dice.clone().range(0.1, 0.45));
        if j.awake { s.sees(0, told - 0.3, Some(self.her_face())); }
        let f = self.face();
        let now = self.she(s, told);
        self.looks(s, told - 0.2, 0.45, now, f, 6.0 * side);
        // ---- it is given back to what had it
        h.t = h.t.max(self.hands[TAP].t - 0.2);
        s.to(&mut h, self.hold(i), m.secsish(0.55), Ease::Soft);
        self.jaw(s, i, h.t - 0.06, false);
        s.pin(0, w, h.t, 0.12, self.hold(i), 1.0, Ease::Soft);
        s.wait(&mut h, 0.14);
        // (now and then a cuff is pulled straight, by whoever has not quite forgotten how that is done)
        if j.cruel < 0.35 && s.dice.chance(0.5) { s.open(&h, 0.4, 0.2, Ease::Soft); s.wipes_up(&mut h, &m, Spot::limb(p.mid(), [0.0, -0.06, -0.02]), Vec3::new(side * 0.3, 0.0, -1.0)); }
        let next = h.t;
        s.open(&h, 0.9, 0.18, Ease::Out);
        let off = Spot::limb(w, [side * 0.18, 0.05, -0.36]);
        s.to(&mut h, off, m.secsish(0.4), Ease::Soft);
        s.home(&mut h, m.secsish(0.7));
        (self.hands[HAND], self.hands[EYE]) = (h, eye);
        for n in [EYE, TAP] { let mut q = self.hands[n]; q.t = q.t.max(told - 0.2); s.home(&mut q, m.secsish(0.8)); self.hands[n] = q; }
        next.max(told - 0.3)
    }

    /// The trunk: three knocks, and then she lays her ear on it, and everything stops until she has heard enough.
    fn trunk(&mut self, s: &mut Score, t: f32, turn: f32) -> f32 {
        let (m, j, b, fig) = (self.m, self.j, self.big, self.fig[Part::Torso as usize]);
        let to = s.now(self.ring, Dof::RZ, t) + turn;
        self.turns(s, t, m.secsish(1.2), to, Ease::Notch(3));
        s.go(self.hub, Dof::RZ, t, 1.0, 0.0, Ease::Oil);
        let side = s.dice.sign();
        let post = 90.0 - side * s.dice.range(50.0, 80.0);
        let long = self.posts(s, t, m.secsish(1.2), post - 78.0, 80.0, 78.0);
        for h in &mut self.hands { h.t = h.t.max(t + long * 0.6); }
        self.says(s, t + 0.4, "trunk");
        let f = self.face();
        self.goes(s, t, 1.1, f + Vec3::new(side * 0.62, -0.42, -0.62), f - Vec3::Y * 0.4 * b, 0.0, Ease::Soft);
        let chest = |x: f32, y: f32| Spot::limb(J::Chest, [x * b, y * b, -0.125 * b]);
        let mut at = [chest(-0.07, 0.03), chest(0.07, 0.02), chest(0.0, -0.09)];
        s.dice.shuffle(&mut at);
        for q in at { self.knocks(s, q, Vec3::new(side * 0.3, 0.1, -1.0), 1, fig); let w = m.secsish(s.dice.range(0.05, 0.4)); self.hands[TAP].t += w; }
        let mut tap = self.hands[TAP];
        s.to(&mut tap, chest(0.12 * side, 0.02).off([0.0, 0.05, -0.55]), 0.6, Ease::Soft);
        self.hands[TAP] = tap;
        // ---- quiet, now. The light goes down, the ring stands, and one hears what is still going on in there
        let t = tap.t - 0.3;
        self.says(s, t, "listen");
        let heart = Vec3::from(HUB) + self.seat() + Vec3::new(0.0, 0.245, -0.105) * b;
        let ear = heart + Vec3::new(side * 0.03, -0.215, -0.215);
        let t1 = self.goes(s, t, m.secsish(1.3), ear, ear + Vec3::new(side * 3.0, 0.24, 0.0), side * 9.0, Ease::Stalk);
        self.ruff(s, t + 0.2, 0.8, 0.0);
        let long = 2.1 + 1.5 * j.cruel + s.dice.range(0.0, 0.6);
        s.lamp(8, t1 - 0.6, 0.8, 0.35);
        s.lamp(9, t1 - 0.6, 0.8, 0.45);
        s.sound(t1 - 0.3, "arm.mill.still", Spot::On(self.hub, Vec3::ZERO), 1.0, long / 4.5);
        s.hum_to(t1 - 0.2, long, "arm.on.mill.heart", Spot::limb(J::Chest, [0.0; 3]), [0.5, 1.0], [0.92 + 0.05 * fig as f32, 1.0 + 0.10 * j.fight]);
        s.fight(0, t1 - 0.4, 0.6, 0.12);
        self.answers(s, t1 + long * 0.45, "listen");
        s.fight(0, t1 + long, 0.4, (j.fight * 0.8).max(0.2));
        s.lamp(8, t1 + long, 0.5, 1.0);
        s.lamp(9, t1 + long, 0.5, 1.0);
        let t = t1 + long + 0.1;
        let f = self.face();
        self.goes(s, t, m.secsish(0.9), f + Vec3::new(side * 0.56, -0.30, -0.55), f, side * 5.0, Ease::Soft);
        s.home(&mut Hand { t, ..self.hands[TAP] }, 0.9);
        self.hands[TAP].t = t + 0.9;
        self.tells(s, Part::Torso, t + 0.4) + 0.3
    }

    /// The head, and whoever is in it: the chin is lifted, the face turned to one side and to the other, a light held before each eye; and then she looks for herself.
    fn head(&mut self, s: &mut Score, t: f32, turn: f32) -> f32 {
        let (m, j, b, rig) = (self.m, self.j, self.big, self.rig);
        let to = s.now(self.ring, Dof::RZ, t) + turn;
        self.turns(s, t, m.secsish(1.2), to, Ease::Oil);
        s.go(self.hub, Dof::RZ, t, 1.0, 0.0, Ease::Oil);
        let side = s.dice.sign();
        let long = self.posts(s, t, m.secsish(1.2), 270.0 + side * 38.0, 110.0, 80.0);
        for h in &mut self.hands { h.t = h.t.max(t + long * 0.6); }
        let f = self.face();
        self.goes(s, t, m.secsish(1.2), f + Vec3::new(-side * 0.55, -0.26, -0.52), f, -side * 8.0, Ease::Stalk);
        self.ruff(s, t + 0.4, 0.6, 0.25);
        if j.has & Part::Head.bit() == 0 {
            self.says(s, t + 0.8, "none");
            return self.tells(s, Part::Head, t + 1.4) + 0.4;
        }
        self.says(s, t + 0.5, if j.awake { "head" } else { "nobody" });
        // ---- a knuckle under the chin. Their eyes go where the hand wants them
        let gaze = Spot::On(self.gaze, Vec3::ZERO);
        let mut h = self.hands[HAND];
        let chin = Spot::limb(J::Face, [0.0, -0.150 * b, 0.055 * b]);
        s.open(&h, 0.0, 0.2, Ease::Soft);
        s.point(&h, Way::dir([0.0, 0.9, 0.35]), 0.5);
        s.to(&mut h, chin.off([side * 0.10, -0.20, -0.12]), m.secsish(0.8), Ease::Snap);
        s.to(&mut h, chin.off([0.0, -0.02, 0.0]), m.secsish(0.4), Ease::Soft);
        s.go(self.gaze, Dof::X, h.t - 0.8, 0.5, 0.0, Ease::Soft);
        s.go(self.gaze, Dof::Y, h.t - 0.8, 0.5, 0.0, Ease::Soft);
        if j.awake { s.sees(0, h.t, Some(gaze)); s.fight(0, h.t, 0.3, 0.45); }
        s.go(self.gaze, Dof::Y, h.t, m.secsish(0.5), 0.85, Ease::Oil);
        s.wait(&mut h, m.secsish(0.6));
        let mut x = side;
        for n in 0..2 {
            let q = m.secsish(s.dice.range(0.55, 0.85));
            s.go(self.gaze, Dof::X, h.t, q, x * 2.1, Ease::Oil);
            s.go(self.gaze, Dof::Y, h.t, q, 0.25, Ease::Soft);
            s.to(&mut h, chin.off([x * 0.03, -0.01, 0.0]), q, Ease::Oil);
            s.wait(&mut h, m.secsish(0.2 + 0.4 * j.cruel));
            if n == 0 { self.says(s, h.t - 0.2, "side"); }
            x = -x;
        }
        s.go(self.gaze, Dof::X, h.t, m.secsish(0.6), 0.0, Ease::Soft);
        s.go(self.gaze, Dof::Y, h.t, m.secsish(0.6), 0.0, Ease::Soft);
        s.to(&mut h, chin.off([side * 0.12, -0.24, -0.16]), m.secsish(0.5), Ease::Out);
        s.home(&mut h, 0.9);
        let t1 = h.t - 0.9;
        self.hands[HAND] = h;
        // ---- the lens, before one eye and before the other; the lids are not asked
        let mut eye = self.hands[EYE];
        eye.t = eye.t.max(t1 - 0.5);
        s.point(&eye, Way::To(Spot::limb(J::Face, [0.0; 3])), 0.4);
        let first = s.dice.below(2);
        for (n, e) in [first, 1 - first].into_iter().enumerate() {
            let x = [-0.045, 0.045][e] * b;
            let at = Spot::limb(J::Face, [x, 0.0, 0.0]);
            s.to(&mut eye, at.off([0.0, 0.03, -0.34]), m.secsish(if n == 0 { 0.7 } else { 0.35 }), Ease::Stalk);
            s.to(&mut eye, at.off([0.0, 0.0, -0.13]), m.secsish(0.35), Ease::Soft);
            s.lid(0, e, eye.t - 0.1, 0.25, Some(1.2));
            s.sound(eye.t - 0.1, "arm.mill.lens", at, 0.4, 1.0);
            if j.awake { s.power(0, eye.t, 0.2, Some(1.5)); }
            s.wait(&mut eye, m.secsish(0.45 + 0.4 * j.cruel));
            if j.awake { s.power(0, eye.t, 0.3, None); }
            s.lid(0, e, eye.t, 0.2, None);
            s.to(&mut eye, at.off([0.0, 0.03, -0.30]), m.secsish(0.25), Ease::Out);
        }
        s.home(&mut eye, 0.9);
        self.hands[EYE] = eye;
        // ---- and she herself, nose to nose, for as long as she likes
        let t = eye.t - 1.1;
        let f = self.face();
        let gap = 0.50 - 0.16 * j.cruel;
        let near = f + Vec3::new(side * 0.10, -0.25, -gap - 0.17);
        let tilt = side * s.dice.range(4.0, 16.0);
        let t2 = self.goes(s, t, m.secsish(1.0), near, f, tilt, Ease::Stalk);
        self.ruff(s, t2 - 0.4, 0.8, 0.45);
        if j.awake { s.sees(0, t + 0.2, Some(self.her_face())); s.fight(0, t2, 0.5, 0.5); }
        self.says(s, t2 + 0.2, if j.awake { "face" } else { "knock" });
        if !j.awake {
            // (is there anybody in? she knocks with her own forehead)
            for n in 0..2 { let q = t2 + 0.3 + 0.4 * n as f32; s.go(self.aunt, Dof::Z, q, 0.14, near.z - AUNT[2] + gap * 0.62, Ease::Hit); s.sound(q + 0.14, "arm.mill.tap", Spot::limb(J::Face, [0.0; 3]), 0.6, 0.9); s.go(self.aunt, Dof::Z, q + 0.14, 0.2, near.z - AUNT[2], Ease::Out); }
        }
        s.cue(t2 + 0.4, What::Dread(0.35));
        let long = m.secsish(1.3) + 1.5 * j.cruel;
        self.answers(s, t2 + long * 0.6, "face");
        let t = t2 + long;
        self.goes(s, t, 0.8, f + Vec3::new(side * 0.55, -0.26, -0.60), f, 0.0, Ease::Soft);
        self.ruff(s, t, 0.6, 0.0);
        let _ = rig;
        self.tells(s, Part::Head, t + 0.2) + 0.3
    }

    /// She comes back to one of the figures: a finger's breadth more, or less; and what they come to is added up on the two needles.
    fn adds_up(&mut self, s: &mut Score, t: f32) -> f32 {
        let (m, j) = (self.m, self.j);
        let mut t = t;
        let there: Vec<Part> = Part::ALL.into_iter().filter(|p| (2..5).contains(&self.fig[*p as usize])).collect();
        if !there.is_empty() && s.dice.chance(0.45) {
            let p = *s.dice.pick(&there);
            let i = self.drum_of(p);
            let less = s.dice.chance(0.35 + 0.5 * j.cruel);
            let at = Vec3::from(drum_at(i).0) + Vec3::Y * 0.3;
            let she = self.she(s, t);
            self.looks(s, t, 0.4, she, at, 10.0);
            self.says(s, t + 0.5, if less { "less" } else { "more" });
            let v = self.fig[p as usize] + if less { 0 } else { 1 } - less as u8;
            self.fig[p as usize] = v;
            let b = self.rig.bone(DRUM[i]);
            let was = s.now(b, Dof::RX, t);
            s.go(b, Dof::RX, t + 1.0, 0.35, was + if less { 51.43 } else { -51.43 }, Ease::Hit);
            s.sound(t + 1.3, "arm.mill.drum", Spot::On(b, Vec3::ZERO), 0.7, if less { 0.8 } else { 1.2 });
            if less { s.cue(t + 1.4, What::Dread(0.2)); }
            t += 1.7;
        }
        // ---- as a whole; and in pieces
        let sum: i32 = self.fig.iter().map(|f| *f as i32).sum();
        let whole = (100.0 - sum as f32 * 0.9 - 3.0, 100.0 - 60.0 - sum as f32 * 5.0);
        let (a, b) = (self.rig.bone("needle.whole"), self.rig.bone("needle.parts"));
        self.says(s, t + 0.1, "sum");
        let f = self.face();
        let she = self.she(s, t);
        self.looks(s, t, 0.5, she, Vec3::from(DIAL), 0.0);
        s.go(a, Dof::RZ, t + 0.3, 0.7, whole.0, Ease::Snap);
        s.sound(t + 0.4, "arm.mill.needle", Spot::On(a, Vec3::ZERO), 0.5, 0.8);
        self.looks(s, t + 1.0, 0.5, she, Vec3::from(DIAL) * Vec3::new(-1.0, 1.0, 1.0), 0.0);
        s.go(b, Dof::RZ, t + 1.3, 1.3, whole.1, Ease::Oil);
        s.hum_to(t + 1.3, 1.3, "arm.on.mill.needles", Spot::On(b, Vec3::ZERO), [0.3, 0.6], [0.8, 1.6]);
        s.sound(t + 2.6, "arm.mill.note", Spot::On(b, Vec3::ZERO), 0.7, 1.0);
        self.looks(s, t + 2.3, 0.5, she, f, 0.0);
        self.answers(s, t + 2.9, "sum");
        t + m.secsish(3.1)
    }

    /// Everything draws in; the ring runs, and what it points at lights up. All can read it but the one it is about: they have only her face to go by.
    fn verdict(&mut self, s: &mut Score, t: f32, rounds: i32) -> f32 {
        let j = self.j;
        let place = ROUND.iter().position(|l| *l == j.kind.min(7) as usize).unwrap_or(1) as i32;
        for i in 0..3 { let mut h = self.hands[i]; h.t = h.t.max(t); s.home(&mut h, 0.8); self.hands[i] = h; }
        s.go(self.hub, Dof::RZ, t, 0.8, 0.0, Ease::Oil);
        // ---- the teeth come in round them
        let to = self.tooth();
        let teeth: Vec<(Id, Dof, f32)> = TOOTH.iter().map(|b| (self.rig.bone(b), Dof::RX, to)).collect();
        let shut = s.closes_like_ribs(&teeth, t + 0.2, 0.34);
        s.sound(t + 0.2, "arm.mill.ribs", Spot::On(self.ring, Vec3::ZERO), 0.8, 0.85);
        if j.awake { s.sees(0, t + 0.5, Some(self.her_face())); }
        let f = self.face();
        let side = s.dice.sign();
        let she = f + Vec3::new(side * 0.66, -0.30, -0.95);
        self.goes(s, t + 0.2, 1.4, she, f, 0.0, Ease::Soft);
        self.ruff(s, t + 0.8, 0.6, 0.0);
        self.says(s, shut - 0.4, "run");
        s.lamp(8, shut - 0.2, 0.5, 0.40);
        s.lamp(9, shut - 0.2, 0.5, 0.55);
        // ---- the run: past every letter, so many times round; then from one to the next, slower and slower
        let t = shut + 0.1;
        let d = s.dice.sign() as i32;
        let phi = |u: i32| dial(u.rem_euclid(8) as usize) + 360.0 * u.div_euclid(8) as f32;
        let now = s.now(self.ring, Dof::RZ, t) + 180.0;
        let mut end = place;
        while (phi(end) - now) * (d as f32) < 360.0 * rounds as f32 - 60.0 { end += 8 * d; }
        while (phi(end - 8 * d) - now) * (d as f32) > 360.0 * rounds as f32 - 60.0 { end -= 8 * d; }
        let slow = s.dice.int(2, 3) + (j.cruel > 0.5) as i32;
        let first = phi(end - d * slow);
        let secs = self.sweeps(s, t, first - 180.0) - t;
        // (what it passes, lights up as it passes)
        let mut last = now;
        let mut next = t;
        for n in 1..=(secs * 60.0) as i32 {
            let q = t + n as f32 / 60.0;
            let v = s.now(self.ring, Dof::RZ, q) + 180.0;
            for i in 0..8 {
                let a = dial(i);
                if ((last - a) / 360.0).floor() != ((v - a) / 360.0).floor() {
                    s.lamp(i, q - 0.02, 0.03, 1.1);
                    s.lamp(i, q + 0.03, 0.35, 0.05);
                    s.sound(q, "arm.mill.ratchet", Spot::On(self.rig.bone(LET[i]), Vec3::ZERO), 0.45, 1.0);
                }
            }
            last = v;
            // (and her eyes go with it)
            if q >= next { let p = Vec3::from(MID) + round(v, 2.6); self.looks(s, q, 0.16, she, p, 0.0); next = q + 0.16; }
        }
        self.answers(s, t + secs * 0.55, "run");
        if s.dice.chance(0.6) { s.say(t + secs * 0.95, Voice::Watcher, "run"); }
        let mut t = t + secs;
        let on = |s: &mut Score, u: i32, t: f32, v: f32| s.lamp(u.rem_euclid(8) as usize, t, 0.05, v);
        on(s, end - d * slow, t - 0.1, 1.0);
        let goes = |s: &mut Score, me: &mut Self, t: f32, from: i32, to: f32, u: Option<i32>, long: f32, e: Ease| -> f32 {
            // (over the gaps at the top and at the foot it has farther to go)
            let far = (to - 180.0 - s.now(me.ring, Dof::RZ, t)).abs();
            let (long, e) = if far > 40.0 { (long * far / 34.0, Ease::Oil) } else { (long, e) };
            let q = me.turns(s, t, long, to - 180.0, e);
            on(s, from, t + 0.04, 0.05);
            if let Some(u) = u { on(s, u, q - 0.06, 1.0); s.sound(q - 0.04, "arm.mill.ratchet", Spot::On(me.rig.bone(LET[u.rem_euclid(8) as usize]), Vec3::ZERO), 0.7, 0.85); }
            let p = Vec3::from(MID) + round(to, 2.6);
            me.looks(s, t, 0.2, she, p, 0.0);
            q
        };
        let hangs = s.dice.weighted(&[0.7, 0.5 + 0.7 * j.cruel, 0.6 + 0.8 * j.cruel]);
        for n in 1..=slow {
            let pause = (0.16 + 0.20 * n as f32) * (0.55 + 0.9 * j.cruel) * s.dice.range(0.8, 1.2);
            let from = end - d * (slow - n + 1);
            t += pause;
            if n == slow && hangs == 2 {
                // it stands between two, and trembles, and nobody breathes
                let mid = (phi(from) + phi(end)) * 0.5;
                t = goes(s, self, t, from, mid, None, 0.4, Ease::Oil);
                for q in [1.6f32, -1.3, 0.9, -0.8] { t = self.turns(s, t, 0.22 + 0.10 * j.cruel, mid - 180.0 + q, Ease::Soft); }
                self.looks(s, t - 0.5, 0.3, she, f, 0.0);
                s.cue(t - 0.6, What::Dread(0.4));
                t = goes(s, self, t + 0.1, from, phi(end), Some(end), 0.26, Ease::Hit);
            } else {
                t = goes(s, self, t, from, phi(from + d), Some(from + d), 0.30, Ease::Hit);
            }
        }
        if hangs == 1 {
            // it has gone one too far; one sees her nod; and it slips back
            t = goes(s, self, t + 0.35, end, phi(end + d), Some(end + d), 0.32, Ease::Hit);
            self.looks(s, t + 0.25, 0.4, she, f, 0.0);
            t += 0.7 + 0.8 * j.cruel;
            t = goes(s, self, t, end + d, phi(end), Some(end), 0.34, Ease::Hit);
        }
        self.sentence(s, t, place as usize, she, side)
    }
    /// That is that: one letter burns. She looks at it, and then at them, and tells them.
    fn sentence(&mut self, s: &mut Score, t: f32, l: usize, she: Vec3, side: f32) -> f32 {
        let (m, j) = (self.m, self.j);
        let f = self.face();
        let lamp = Spot::On(self.rig.bone(LET[l]), Vec3::ZERO);
        s.cue(t, What::Jolt(0.30));
        s.sound(t, "arm.mill.points", lamp, 1.0, 1.0);
        s.sound(t + 0.15, "arm.mill.chain", Spot::On(self.ring, Vec3::Y * R), 0.5, 0.8);
        for n in 0..3 { s.lamp(l, t + 0.12 + 0.34 * n as f32, 0.05, 0.25); s.lamp(l, t + 0.28 + 0.34 * n as f32, 0.05, 1.5); }
        if j.kind == 3 { s.fx(t + 0.1, 2.4, Fx::Embers, lamp, [0.0, 1.0, -0.3], 1.0); }
        s.cue(t + 0.3, What::Dread(if matches!(j.kind, 2 | 3) { 0.9 } else { 0.4 }));
        s.deed(t + 0.6, Deed::Serve(match j.option { 2 => 1, 3 => 2, _ => 0 }));
        // she looks at it a moment longer than she need; then at them
        self.looks(s, t + 0.9 + 0.5 * j.cruel, 0.6, she, f, 0.0);
        let q = t + 1.3 + 0.5 * j.cruel;
        self.goes(s, q, m.secsish(1.0), f + Vec3::new(side * 0.42, -0.25, -0.62), f, -side * 7.0, Ease::Stalk);
        self.ruff(s, q + 0.2, 0.6, 0.9);
        self.says(s, q + 0.7, SAID[j.kind.min(7) as usize]);
        if j.kind < 7 {
            self.answers(s, q + 2.3, SAID[j.kind as usize]);
            if s.dice.chance(0.5) { s.say(t + 0.8, Voice::Watcher, SAID[j.kind as usize]); }
        }
        s.lamp(8, q, 0.8, 1.0);
        s.lamp(9, q, 0.8, 1.0);
        for (i, b) in TOOTH.into_iter().enumerate() { s.go(self.rig.bone(b), Dof::RX, q + 1.2 + 0.05 * i as f32, 0.7, 0.0, Ease::Oil); }
        q + m.secsish(1.5) + 0.9 * j.cruel
    }

    /// Back into the frame, the letter knocked into the zinc, and off they go. She sinks down again, and looks for the next one.
    fn dismisses(&mut self, s: &mut Score, t: f32) {
        let (j, d) = (self.j, self.d);
        let f = self.face();
        let to = s.now(self.ring, Dof::RZ, t);
        self.turns(s, t, 1.6, 360.0 * (to / 360.0).round(), Ease::Oil);
        self.posts(s, t, 1.2, 200.0, 120.0, 190.0);
        self.goes(s, t + 0.2, 1.4, Vec3::new(self.side * 0.75, f.y - 0.55, -1.75), f - Vec3::Z * 0.6, 0.0, Ease::Oil);
        self.ruff(s, t, 0.8, 0.0);
        let t = self.gives_back(s, t);
        // ---- two blows on the plate behind their neck
        let plate = Spot::limb(J::Neck, [0.0, 0.10 * self.big, 0.26]);
        let mut h = self.hands[TAP];
        h.t = h.t.max(t - 0.7);
        s.point(&h, Way::dir([0.0, -0.15, -1.0]), 0.4);
        s.to(&mut h, plate.off([0.0, 0.04, 0.26]), 0.6, Ease::Snap);
        for n in 0..2 { s.to(&mut h, plate, 0.12, Ease::Hit); s.sound(h.t, "arm.mill.stamp", plate, 0.8, 1.05 + 0.06 * n as f32); s.cue(h.t, What::Jolt(0.05)); s.to(&mut h, plate.off([0.0, 0.02, 0.18]), 0.18, Ease::Out); }
        s.deed(h.t - 0.2, Deed::Stamp);
        s.home(&mut h, 0.8);
        if j.awake { s.sees(0, h.t - 0.6, None); }
        let e = d.goes(s, h.t - 0.7);
        s.sound(e - 0.45, "arm.mill.clip", Spot::On(d.swing, Vec3::ZERO), 0.9, 1.0);
        // she sinks back, turned to the gate: who is that?
        self.goes(s, h.t, 1.6, Vec3::from(AUNT), Vec3::new(0.0, 1.6, -5.0), 0.0, Ease::Oil);
        self.yaw = 0.0;
        for (b, d) in [(self.nod, Dof::RX), (self.nod, Dof::RZ), (self.aunt, Dof::RY)] { s.go(b, d, h.t + 0.4, 1.2, 0.0, Ease::Soft); }
        self.says(s, h.t + 0.2, "next");
        for b in ["needle.whole", "needle.parts"] { s.go(self.rig.bone(b), Dof::RZ, h.t, 0.8, 100.0, Ease::Snap); }
        for h in self.hands { s.end(h.t); }
    }

    // ---------------------------------------------------------------- what can be asked of her

    fn full(&mut self, s: &mut Score) {
        let j = self.j;
        let t = self.d.comes(s, self.rig, j);
        self.answers(s, t * 0.5, "here");
        let t = self.d.lowers(s, t + 0.2, 1.4, LOW);
        // (she watches them come down, and gets up)
        self.looks(s, t * 0.3, 0.9, Vec3::from(AUNT), Vec3::new(0.6, 3.2, -0.9), 0.0);
        let t = self.takes(s, t);
        let f = self.face();
        self.side = s.dice.sign();
        let up = self.goes(s, t - 1.7, self.m.secsish(1.9), f + Vec3::new(self.side * 0.50, -0.25, -0.62 + 0.10 * j.cruel), f, self.side * 7.0, Ease::Stalk);
        self.ruff(s, up - 0.6, 0.4, 0.8);
        self.ruff(s, up + 0.9, 1.1, 0.0);
        if j.awake { s.sees(0, t - 0.8, Some(self.her_face())); }
        self.says(s, up, if j.awake { "up" } else { "nobody" });
        s.cue(up, What::Dread(0.3));
        let mut t = up + self.m.secsish(0.5) + 0.5 * j.cruel;
        // ---- whoever fights is waited for: nothing at all is done, but one lamp goes on
        if j.fight > 0.6 && j.awake {
            let long = 2.2 + 2.2 * j.fight * (0.5 + j.cruel);
            s.fight(0, t - 0.5, 0.3, 1.0);
            for (a, v) in [(0.2, 1.0), (0.9, 0.25), (1.3, 1.0)] { s.lamp(6, t + a, 0.08, v); }
            s.sound(t + 0.25, "arm.mill.ratchet", Spot::On(self.rig.bone(LET[6]), Vec3::ZERO), 0.7, 0.7);
            self.looks(s, t + 0.3, 0.5, self.she(s, t), Vec3::from(MID) + round(dial(6), 2.7), 0.0);
            self.looks(s, t + long * 0.5, 0.5, self.she(s, t), f, 0.0);
            self.says(s, t + long * 0.6, "wait");
            s.fight(0, t + long * 0.7, 0.8, 0.35);
            s.lamp(6, t + long, 0.4, 0.05);
            t += long + 0.3;
        }
        // ---- in what order: she has her days
        let mut limbs = vec![Part::ArmL, Part::ArmR, Part::LegL, Part::LegR];
        match s.dice.below(4) {
            0 => {}
            1 => limbs.rotate_left(2),
            2 => { limbs = vec![Part::ArmL, Part::LegL, Part::LegR, Part::ArmR]; let n = s.dice.below(4); limbs.rotate_left(n); }
            _ => s.dice.shuffle(&mut limbs),
        }
        if s.dice.chance(0.5) { limbs.swap(0, 1); }
        let mut order: Vec<Part> = limbs;
        let n = s.dice.below(5).max(2);
        order.insert(if s.dice.chance(0.3) { 0 } else { n.min(4) }, Part::Torso);
        if s.dice.chance(0.25) { order.insert(0, Part::Head) } else { order.push(Part::Head) }
        let round = s.dice.sign();
        let step = *s.dice.pick(&[45.0f32, 90.0, 60.0]) * round;
        let seen = if j.cruel > 0.45 && s.dice.chance(0.75) { s.dice.below(5) } else { 9 };
        for (n, p) in order.into_iter().enumerate() {
            t = match p { Part::Torso => self.trunk(s, t, step), Part::Head => self.head(s, t, step), p => self.limb(s, p, t, step) };
            if n == seen { t = self.sees_you(s, t); }
        }
        // ---- somebody without a fault: it is the worst luck there is
        if self.fig == [5; 6] {
            for n in 0..3 { s.sound(t + 0.55 * n as f32, "arm.mill.bell", Spot::At(Vec3::new(0.0, 5.4, 0.8)), 1.0, 1.0); }
            for i in 0..8 { for n in 0..2 { s.lamp(i, t + 0.1 + 0.07 * i as f32 + 0.8 * n as f32, 0.05, 1.2); s.lamp(i, t + 0.4 + 0.07 * i as f32 + 0.8 * n as f32, 0.3, 0.05); } }
            for h in 0..3 { let mut q = self.hands[h]; q.t = q.t.max(t + 0.12 * h as f32); s.point(&q, Way::To(Spot::limb(J::Face, [0.0; 3])), 0.25); s.open(&q, 1.0, 0.2, Ease::Snap); s.wait(&mut q, 1.6); self.hands[h] = q; }
            self.ruff(s, t, 0.3, 1.0);
            self.says(s, t + 0.7, "perfect");
            self.answers(s, t + 2.2, "perfect");
            t += 3.0;
        }
        let t = self.adds_up(s, t);
        let rounds = if self.fig == [5; 6] { 0 } else { 1 + s.dice.chance(0.25 + 0.4 * j.cruel) as i32 };
        let t = self.verdict(s, t, rounds);
        self.dismisses(s, t);
    }
    /// They are not even taken out of the frame. The ring goes round them once with the lens on them, six drums fall at one stroke, and she has not got up for it.
    fn glance(&mut self, s: &mut Score) {
        let (j, rig) = (self.j, self.rig);
        let t0 = self.d.comes(s, rig, j);
        let t = self.d.lowers(s, t0 + 0.1, 1.5, LOW);
        self.answers(s, t0 * 0.6, "here");
        // ---- the lens comes out for them before they hang still, on the one side or the other
        let d = s.dice.sign();
        let mut eye = self.hands[EYE];
        eye.t = t - 1.3;
        let car = rig.bone(CAR[EYE]);
        let start = 90.0 + 38.0 * d;
        s.go(car, Dof::RZ, t - 1.7, 1.3, start - FOOT[EYE], Ease::Soft);
        let a = (FOOT[EYE]).to_radians();
        let (r, z) = (s.dice.range(0.72, 0.90), -1.50);
        let before = Spot::On(car, Vec3::new(a.cos() * r, a.sin() * r, z));
        s.point(&eye, Way::To(Spot::limb(J::Chest, [0.0; 3])), 0.6);
        s.to(&mut eye, before, 1.2, Ease::Stalk);
        s.open(&eye, 1.0, 0.3, Ease::Snap);
        if j.awake { s.sees(0, t - 0.6, Some(Spot::On(rig.arms[eye.arm].tool, Vec3::ZERO))); }
        // she turns her head, and that is all; and whoever does not care does not do that
        let she = Vec3::from(AUNT);
        if j.cruel > 0.2 { self.looks(s, t - 1.0, 0.7, she, Vec3::new(0.0, 2.7, -0.9), 14.0 * d); }
        self.says(s, t - 0.4, "glance");
        // ---- once round: the ring to its letter, the lens by a way of its own that ends where it began
        let place = ROUND.iter().position(|l| *l == j.kind.min(7) as usize).unwrap_or(1);
        let to = dial(place) - 180.0;
        let to = if d > 0.0 { to + if to < -60.0 { 720.0 } else { 360.0 } } else { to - if to > 60.0 { 720.0 } else { 360.0 } };
        let long = s.dice.range(4.4, 5.6) * (to.abs() / 360.0).sqrt();
        let t1 = t + 0.05;
        self.turns(s, t1, long, to, Ease::Oil);
        s.go(car, Dof::RZ, t1, long, start + d * 284.0 - FOOT[EYE] - to, Ease::Oil);
        let mut last = 180.0f32;
        for n in 1..=(long * 60.0) as i32 {
            let q = t1 + n as f32 / 60.0;
            let v = s.now(self.ring, Dof::RZ, q) + 180.0;
            for i in 0..8 { let a = dial(i); if ((last - a) / 360.0).floor() != ((v - a) / 360.0).floor() { s.lamp(i, q - 0.02, 0.03, 0.9); s.lamp(i, q + 0.03, 0.3, 0.05); s.sound(q, "arm.mill.ratchet", Spot::On(rig.bone(LET[i]), Vec3::ZERO), 0.35, 1.15); } }
            last = v;
        }
        // its teeth try the air as it passes
        for (i, b) in TOOTH.into_iter().enumerate() { let q = t1 + 0.6 + 0.16 * if d > 0.0 { i } else { 11 - i } as f32; let e = s.go(rig.bone(b), Dof::RX, q, 0.45, self.tooth() * 0.55, Ease::Snap); s.go(rig.bone(b), Dof::RX, e + 0.1, 0.8, 0.0, Ease::Soft); }
        s.fx(t1 + 0.5, 1.2, Fx::Dust, Spot::On(self.ring, Vec3::new(0.0, R, 0.0)), [0.0, -1.0, 0.0], 0.5);
        // ---- all six at once, like the wheels of a machine that takes coins; and one of them may be wrong, and nobody says so
        if s.dice.chance(0.125) { let p = s.dice.below(6); if self.fig[p] > 0 { self.fig[p] = (self.fig[p] as i32 + if self.fig[p] > 3 { -2 } else { 2 }).clamp(1, 5) as u8; } }
        let fall = t1 + long * s.dice.range(0.52, 0.66);
        let late = if s.dice.chance(0.3) { s.dice.below(6) } else { 9 };
        for i in 0..6 { let q = fall + 0.07 * if d > 0.0 { i } else { 5 - i } as f32 + if i == late { 0.8 } else { 0.0 }; let fig = self.fig[READS[i] as usize]; self.falls(s, i, q, fig, 1); }
        s.cue(fall + 0.9, What::Jolt(0.12));
        // (it stops once, and goes back a little: was there something?)
        eye.t = t1 + long * 0.35;
        if s.dice.chance(0.4 + 0.3 * j.cruel) {
            s.to(&mut eye, Spot::On(car, Vec3::new(a.cos() * (r - 0.18), a.sin() * (r - 0.18), z + 0.12)), 0.5, Ease::Stalk);
            s.wait(&mut eye, 0.35);
            s.to(&mut eye, before, 0.4, Ease::Snap);
        }
        let t = t1 + long;
        let lamp = Spot::On(rig.bone(LET[place]), Vec3::ZERO);
        s.lamp(place, t - 0.05, 0.05, 1.3);
        s.lamp(place, t + 0.2, 0.08, 0.3);
        s.lamp(place, t + 0.36, 0.05, 1.5);
        s.cue(t, What::Jolt(0.22));
        s.sound(t, "arm.mill.points", lamp, 0.9, 1.15);
        s.deed(t + 0.3, Deed::Serve(0));
        s.cue(t + 0.3, What::Dread(if matches!(j.kind, 2 | 3) { 0.6 } else { 0.25 }));
        eye.t = eye.t.max(t - 0.1);
        s.home(&mut eye, 1.0);
        self.hands[EYE] = eye;
        if j.cruel > 0.2 { self.looks(s, t - 0.2, 0.4, she, Vec3::from(MID) + round(dial(place), 2.7), 0.0); }
        self.says(s, t + 0.35, SAID[j.kind.min(7) as usize]);
        if j.kind < 7 { self.answers(s, t + 1.3, SAID[j.kind as usize]); }
        // ---- one blow on the plate, and away with them; whoever knocks has to run there first
        let mut h = self.hands[TAP];
        let ring = s.now(self.ring, Dof::RZ, t + 0.2);
        let foot = 68.0 * d + 90.0 - FOOT[TAP] - ring;
        let was = s.now(rig.bone(CAR[TAP]), Dof::RZ, t);
        s.go(rig.bone(CAR[TAP]), Dof::RZ, t - 0.2, 1.3, foot - 360.0 * ((foot - was) / 360.0).round(), Ease::Oil);
        h.t = t + 0.5;
        let plate = Spot::limb(J::Neck, [0.0, 0.10 * self.big, 0.26]);
        s.point(&h, Way::dir([0.0, -0.15, -1.0]), 0.4);
        s.to(&mut h, plate.off([0.0, 0.05, 0.28]), 0.8, Ease::Soft);
        s.to(&mut h, plate, 0.12, Ease::Hit);
        s.sound(h.t, "arm.mill.stamp", plate, 0.8, 1.1);
        s.deed(h.t, Deed::Stamp);
        s.to(&mut h, plate.off([0.0, 0.03, 0.22]), 0.2, Ease::Out);
        s.home(&mut h, 0.8);
        if j.awake { s.sees(0, h.t - 0.8, None); }
        let e = self.d.goes(s, h.t - 0.8);
        s.sound(e - 0.45, "arm.mill.clip", Spot::On(self.d.swing, Vec3::ZERO), 0.9, 1.0);
        for (b, q) in [(self.nod, Dof::RX), (self.nod, Dof::RZ), (self.aunt, Dof::RY)] { s.go(b, q, h.t, 0.9, 0.0, Ease::Soft); }
        self.says(s, h.t + 0.1, "next");
        for h in self.hands { s.end(h.t); }
    }

    /// Somebody has ordered an arm, or a leg. A wooden one is taken from the rack and held against theirs, and one looks to and fro, and knocks on the one and on the other.
    fn wanted(&mut self, s: &mut Score) {
        let (j, rig, b) = (self.j, self.rig, self.big);
        let t = self.d.comes(s, rig, j);
        self.answers(s, t * 0.5, "here");
        let t = self.d.lowers(s, t + 0.2, 1.4, LOW);
        let t = self.takes(s, t);
        let m = self.m;
        let one = Part::LIMBS[((j.much * 3.99) as usize).min(3)];
        let leg = !one.arm();
        let f = self.face();
        self.side = -1.0;
        let up = self.goes(s, t - 1.6, m.secsish(1.8), f + Vec3::new(-0.52, -0.25, -0.60), f, -7.0, Ease::Stalk);
        if j.awake { s.sees(0, t - 0.8, Some(self.her_face())); }
        self.says(s, up - 0.2, if leg { "order.leg" } else { "order.arm" });
        for i in 0..2 { for (n, v) in [(FORM[i], 0.0), (HELD[i], -1.0)] { let q = rig.bone(n); s.mine(q); s.set(q, Dof::Size, v); } }
        // ---- the hand goes to the rack, behind their back as it were; and comes with something
        let rack = Spot::At(Vec3::from(RACK) + Vec3::X * if leg { 0.24 } else { 0.0 });
        let long = self.posts(s, up - 0.8, 1.2, 330.0, 95.0, 100.0);
        let mut h = self.hands[HAND];
        h.t = up - 0.8 + long * 0.8;
        s.point(&h, Way::DOWN, 0.5);
        s.to(&mut h, rack.off([0.0, 0.30, 0.0]), m.secsish(0.9), Ease::Snap);
        s.open(&h, 1.0, 0.2, Ease::Out);
        s.to(&mut h, rack, m.secsish(0.45), Ease::Oil);
        s.open(&h, 0.12, 0.16, Ease::Hit);
        s.sound(h.t + 0.1, "arm.mill.tap", rack, 0.5, 0.8);
        s.wait(&mut h, 0.18);
        s.go(rig.bone(FORM[leg as usize]), Dof::Size, h.t, 0.012, -1.0, Ease::Line);
        s.go(rig.bone(HELD[leg as usize]), Dof::Size, h.t - 0.012, 0.012, 0.0, Ease::Line);
        s.to(&mut h, rack.off([-0.10, 0.34, -0.10]), m.secsish(0.5), Ease::Soft);
        // ---- shown to them first: this is what it ought to look like
        s.point(&h, Way::dir([0.0, 0.0, 1.0]), 0.5);
        s.to(&mut h, Spot::At(f + Vec3::new(0.30, -0.12, -0.55)), m.secsish(0.8), Ease::Soft);
        if j.awake { s.sees(0, h.t - 0.4, Some(Spot::On(rig.arms[h.arm].tool, Vec3::new(0.0, -0.3, 0.0)))); }
        s.wait(&mut h, m.secsish(0.5) + 0.6 * j.cruel);
        // ---- held against the one, and against the other; the wrong one first, now and then
        let other = Part::LIMBS.into_iter().find(|p| p.arm() == one.arm() && *p != one).unwrap_or(one);
        let mut tries = vec![one];
        if s.dice.chance(0.65) { tries.insert(0, other); }
        let fits = j.kind == 0 && j.has & one.bit() != 0;
        let mut t = h.t;
        for p in tries {
            let side = p.side();
            let i = [Part::ArmL, Part::ArmR, Part::LegL, Part::LegR].iter().position(|q| *q == p).unwrap_or(0);
            let root = self.root(p);
            // the direction the limb has, from its root outwards, and how the wooden one has to be turned to lie along it
            let (deg, _) = self.ray(i, 1.0);
            let along = if p.arm() { Vec3::new(side * 0.89, 0.44, 0.0) } else { Vec3::new(side * 0.25, -0.97, 0.0) };
            let _ = deg;
            let mid = root + along * if p.arm() { 0.23 } else { 0.32 } * b;
            let limb = if p.arm() { 90.0 - side * 63.0 } else { 270.0 + side * 17.0 };
            let step = s.dice.range(20.0, 40.0) * s.dice.sign();
            let ring = s.now(self.ring, Dof::RZ, t) + step;
            self.turns(s, t, m.secsish(1.2), ring, Ease::Oil);
            let post = limb - side * 14.0;
            let long = self.posts(s, t, m.secsish(1.2), post, 78.0, 78.0);
            let foot = Vec3::new(post.to_radians().cos(), post.to_radians().sin(), 0.0) * RAIL;
            let to = mid + Vec3::new(-side * 0.02, if p.arm() { -0.13 } else { 0.0 }, 0.0) * b + Vec3::X * side * if p.arm() { 0.0 } else { 0.17 * b };
            let v = (to + Vec3::Y * (HUB[1] - MID[1]) - foot).normalize_or(Vec3::X);
            let roll = along.y.atan2(along.x).to_degrees() - (v.y.atan2(v.x).to_degrees() + 90.0);
            let roll = roll - 180.0 * (roll / 180.0).round();
            h.t = h.t.max(t + long * 0.35);
            let before = Spot::On(self.hub, to - Vec3::Z * 0.20 * b);
            s.roll(&h, roll, m.secsish(1.0), Ease::Soft);
            s.over(&mut h, before, m.secsish(1.2), Ease::Soft, [0.0, 0.0, -0.25]);
            self.says(s, h.t - 0.4, ["arm.l", "arm.r", "leg.l", "leg.r"][i]);
            let she = f + Vec3::new(-side * 0.60, -0.26 + if p.arm() { 0.0 } else { -0.5 }, -0.50);
            let place = Vec3::from(HUB) + mid;
            self.goes(s, h.t - 0.9, m.secsish(1.1), she, place, -side * 8.0, Ease::Soft);
            // ---- to and fro, to and fro: the lens, and her own two eyes a little after it
            let (wood, theirs) = (before, Spot::limb(p.mid(), [0.0; 3]));
            let mut eye = self.hands[EYE];
            eye.t = eye.t.max(h.t - 0.7);
            let hub = self.hub;
            let from = move |x: f32| Spot::On(hub, to + Vec3::new(-side * 0.12 + side * x, 0.16, -0.58) * b);
            s.point(&eye, Way::To(wood), 0.4);
            s.to(&mut eye, from(0.0), m.secsish(0.7), Ease::Stalk);
            for n in 0..s.dice.int(3, 5) {
                s.point(&eye, Way::To(if n % 2 == 0 { theirs } else { wood }), 0.16);
                s.to(&mut eye, from(if n % 2 == 0 { 0.10 } else { -0.06 }), 0.18, Ease::Snap);
                s.sound(eye.t, "arm.mill.lens", theirs, 0.35, 1.0 + 0.1 * (n % 2) as f32);
                let w = m.secsish(s.dice.range(0.10, 0.45));
                s.wait(&mut eye, w);
                self.looks(s, eye.t, 0.25, she, place + Vec3::Z * if n % 2 == 0 { -0.3 } else { 0.1 } + Vec3::X * side * if n % 2 == 0 { 0.10 } else { -0.05 }, -side * 8.0 + 6.0 * (n % 2) as f32);
            }
            // ---- wood says one thing, and they say another
            self.hands[TAP].t = self.hands[TAP].t.max(eye.t - 1.0);
            self.knocks(s, wood.off([0.0, 0.0, -0.06]), Vec3::new(side * 0.2, 0.1, -1.0), 1, 1);
            let fig = self.fig[p as usize];
            if j.has & p.bit() != 0 { self.knocks(s, Spot::limb(p.root(), [0.0, -0.13 * b, -0.035]), Vec3::new(side * 0.25, 0.1, -1.0), 2, fig); }
            let e = self.hands[TAP].t.max(eye.t);
            let i = self.drum_of(p);
            let e = self.falls(s, i, e, if j.has & p.bit() == 0 { 0 } else { fig.max(1) }, 1);
            let yes = p == one && fits;
            self.says(s, e + 0.1, if j.has & p.bit() == 0 { "none" } else if yes { "yes" } else { "no" });
            if yes {
                // (it is marked: two strokes of a brush that has red on it, and everybody will know which)
                for n in 0..2 { s.fx(e + 0.5 + 0.3 * n as f32, 0.2, Fx::Dust, Spot::limb(p.root(), [0.0, -0.15 * b, 0.0]), [0.0, 0.0, -1.0], 0.6); s.sound(e + 0.5 + 0.3 * n as f32, "arm.mill.brush", theirs, 0.5, 1.0); }
                s.cue(e + 0.6, What::Dread(0.5));
                self.answers(s, e + 1.1, "wanted");
            }
            if j.awake { s.sees(0, e, Some(self.her_face())); }
            self.looks(s, e, 0.4, she, f, 0.0);
            s.home(&mut Hand { t: e, ..self.hands[TAP] }, 0.9);
            self.hands[TAP].t = e + 0.9;
            eye.t = eye.t.max(e - 0.2);
            s.home(&mut eye, 0.8);
            self.hands[EYE] = eye;
            h.t = h.t.max(e + 0.3);
            t = h.t + if yes { 1.0 } else { 0.2 };
        }
        // ---- the wooden one goes back to where it lay
        let long = self.posts(s, h.t, 1.2, 330.0, 95.0, 100.0);
        s.roll(&h, 0.0, 0.9, Ease::Soft);
        let back = h.t + long * 0.7;
        s.over(&mut h, Spot::At(f + Vec3::new(0.55, -0.45, -0.75)), m.secsish(0.9), Ease::Soft, [0.0, 0.0, -0.2]);
        h.t = h.t.max(back);
        s.point(&h, Way::DOWN, 0.6);
        s.to(&mut h, rack.off([0.0, 0.32, 0.0]), m.secsish(0.9), Ease::Soft);
        s.to(&mut h, rack, m.secsish(0.6), Ease::Oil);
        s.go(rig.bone(FORM[leg as usize]), Dof::Size, h.t, 0.012, 0.0, Ease::Line);
        s.go(rig.bone(HELD[leg as usize]), Dof::Size, h.t + 0.012, 0.012, -1.0, Ease::Line);
        s.sound(h.t, "arm.mill.tap", rack, 0.5, 0.7);
        s.open(&h, 0.9, 0.2, Ease::Out);
        s.wait(&mut h, 0.15);
        s.to(&mut h, rack.off([0.0, 0.34, 0.0]), 0.4, Ease::Soft);
        s.home(&mut h, 0.8);
        self.hands[HAND] = h;
        let t = self.verdict(s, t.max(h.t - 2.4), 0);
        self.dismisses(s, t);
    }

    /// Twenty seconds. She comes close and listens, with her head on one side; the letter shifts to and fro as they speak; and the teeth of the ring come in, one after another, for the time.
    fn plead(&mut self, s: &mut Score) {
        let (j, rig, m) = (self.j, self.rig, self.m);
        let t = self.d.comes(s, rig, j);
        self.answers(s, t * 0.5, "here");
        let t = self.d.lowers(s, t + 0.2, 1.4, LOW);
        let t = self.takes(s, t);
        let f = self.face();
        let side = s.dice.sign();
        self.side = side;
        let near = f + Vec3::new(side * 0.50, -0.27, -0.58 + 0.10 * j.cruel);
        let up = self.goes(s, t - 1.6, m.secsish(1.9), near, f, side * 6.0, Ease::Stalk);
        self.ruff(s, up - 0.6, 0.4, 0.8);
        self.ruff(s, up + 1.2, 1.4, 0.0);
        if j.awake { s.sees(0, t - 0.8, Some(self.her_face())); }
        // ---- where it stands as they begin: it has been decided already, and may be moved by one
        let place = ROUND.iter().position(|l| *l == j.kind.min(7) as usize).unwrap_or(1) as i32;
        let from = (place + if j.much > 0.62 { 1 } else if j.much < 0.34 { -1 } else { 0 }).clamp(0, 6);
        let t0 = up + 0.3;
        let deg = |p: i32| dial(p.clamp(0, 7) as usize) - 180.0;
        let near0 = |s: &Score, me: &Self, t: f32, p: i32| { let was = s.now(me.ring, Dof::RZ, t); let v = deg(p); v - 360.0 * ((v - was) / 360.0).round() };
        let to = near0(s, self, t0 - 1.2, from);
        self.turns(s, t0 - 1.2, 1.5, to, Ease::Oil);
        s.lamp(from as usize, t0 + 0.3, 0.05, 1.0);
        s.sound(t0 + 0.3, "arm.mill.points", Spot::On(rig.bone(LET[from as usize]), Vec3::ZERO), 0.7, 1.1);
        self.says(s, t0 + 0.4, "why");
        let she = near;
        self.looks(s, t0 + 0.3, 0.4, she, Vec3::from(MID) + round(dial(from as usize), 2.7), 0.0);
        self.looks(s, t0 + 1.3, 0.6, she, f, side * 16.0);
        s.lamp(8, t0 + 0.5, 1.0, 0.55);
        s.lamp(9, t0 + 0.5, 1.0, 0.7);
        // ---- now
        let t = t0 + 2.0;
        s.deed(t, Deed::Ask);
        self.answers(s, t + 0.1, "plead");
        let teeth = self.tooth();
        let one = 20.0 / 12.0;
        let first = s.dice.below(12);
        let d = s.dice.sign() as i32;
        for n in 0..12 {
            let q = t + one * (n + 1) as f32;
            let b = rig.bone(TOOTH[(first as i32 + d * n).rem_euclid(12) as usize]);
            s.go(b, Dof::RX, q - 0.22, 0.22, teeth, Ease::Hit);
            s.sound(q, "arm.mill.ribs", Spot::On(b, Vec3::ZERO), 0.55, 0.9 + 0.03 * n as f32);
            s.cue(q, What::Dread(0.05 + 0.015 * n as f32));
        }
        s.hum(t, 20.0, "arm.on.mill.needles", Spot::On(self.ring, Vec3::ZERO), 0.25, 0.7);
        // the letter does not lie still while somebody speaks
        let mut at = from;
        let mut q = t + s.dice.range(1.6, 2.8);
        let mut nods = t + 1.0;
        let bored = if j.cruel > 0.4 { t + s.dice.range(8.0, 12.0) } else { 99.0 + t };
        let mut looked = false;
        while q < t + 18.4 {
            let goes = if at != from { from } else { from + if s.dice.chance(0.5) { 1 } else { -1 } };
            let goes = goes.clamp(0, 6);
            if goes != at {
                let v = near0(s, self, q, goes);
                self.turns(s, q, 0.55, v, *s.dice.clone().pick(&[Ease::Notch(2), Ease::Soft, Ease::Hit]));
                s.lamp(at as usize, q + 0.1, 0.10, 0.05);
                s.lamp(goes as usize, q + 0.45, 0.08, 1.0);
                s.sound(q + 0.5, "arm.mill.ratchet", Spot::On(rig.bone(LET[goes as usize]), Vec3::ZERO), 0.6, if goes > at { 0.8 } else { 1.2 });
                if q > bored && !looked {
                    // (while they are still speaking she looks at whoever stands there. Then: go on, dear, I am listening)
                    looked = true;
                    let eyes = if j.at == Vec3::ZERO { Vec3::new(0.8, 1.6, -4.0) } else { j.at };
                    self.looks(s, q + 0.2, 0.4, she, eyes, -side * 10.0);
                    self.looks(s, q + 1.9, 0.5, she, f, side * 16.0);
                    self.says(s, q + 2.4, "go.on");
                    nods = q + 3.6;
                } else if s.dice.chance(0.5) {
                    let p = Vec3::from(MID) + round(dial(goes as usize), 2.7);
                    self.looks(s, q + 0.2, 0.35, she, p, side * 6.0);
                    self.looks(s, q + 1.0, 0.45, she, f, side * s.dice.clone().range(8.0, 20.0));
                    nods = q + 1.6;
                }
                at = goes;
            }
            q += s.dice.range(1.4, 3.4);
        }
        while nods < t + 19.0 {
            let v = s.now(self.nod, Dof::RX, nods);
            let e = s.go(self.nod, Dof::RX, nods, 0.22, v - 7.0, Ease::Soft);
            s.go(self.nod, Dof::RX, e, 0.30, v, Ease::Soft);
            nods += s.dice.range(1.6, 4.4);
            // (one does not nod at somebody while looking elsewhere)
            if (s.now(self.nod, Dof::RX, nods) - v).abs() > 1.5 { nods += 1.2; }
        }
        self.says(s, t + 10.0, "half");
        self.says(s, t + 17.0, "last");
        s.fight(0, t, 0.6, 0.45 + 0.3 * j.fight);
        s.fight(0, t + 16.0, 2.0, 0.85);
        s.fight(0, t + 20.0, 0.4, 0.2);
        // ---- time. It is quite still; and then the letter is wherever it is
        let t = t + 20.0;
        let hold = 1.1 + 1.3 * j.cruel;
        self.looks(s, t + 0.2, 0.5, she, Vec3::from(MID) + round(dial(place as usize), 2.7), 0.0);
        if at != place {
            let v = near0(s, self, t + hold, place);
            self.turns(s, t + hold, 0.40, v, Ease::Hit);
            s.lamp(at as usize, t + hold + 0.1, 0.1, 0.05);
        }
        for i in 0..8 { if i != at as usize && i != place as usize { s.lamp(i, t, 0.1, 0.05); } }
        s.lamp(place as usize, t + hold + 0.36, 0.04, 1.2);
        self.says(s, t + hold * 0.4, if j.awake && j.mind.mute < 0.7 { "thanks" } else { "silent" });
        let t = self.sentence(s, t + hold + 0.42, place as usize, she, side);
        self.dismisses(s, t);
    }
}
const LET: [&str; 8] = ["let0", "let1", "let2", "let3", "let4", "let5", "let6", "let7"];
/// What she says when a figure has fallen, and when a letter has.
const FIGURE: [&str; 6] = ["0", "1", "2", "3", "4", "5"];
const SAID: [&str; 8] = ["A", "B", "C", "D", "H", "S", "K", "X"];
