//! Lost property. Coats hang in the dark on a wheel of bone, buttoned up over nobody, and go on one place at a time; behind them a wall of pigeon-holes with other people's things;
//! over a small round stage under the only honest lamp on the floor something like a crab climbs up and down a spine. It has the hands of a valet. Whoever stands there is relieved of
//! hat and bag, letter, coat and apron, shoes and spectacles, one after another, most politely, and what was theirs goes up into the light on a wire, very fast; or it is hung on an empty hanger in the
//! order in which it was worn, and moves off beside them at their own height. (-7; runs it: staff, who call the list aloud)
//!
//! `out.0`: the rail. `out.1`: the wire, up to the Store. `Job.many`: what they have, a bit each, in the order of [`THINGS`]; 0: the dice say. They are let down until they stand.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Feeling, J};
use crate::dice::{mix, stir, Dice};
use crate::kit::{Id, F, P3};
use crate::paint::{Ramp, Stuff, Weave};
use crate::phrases::Hands;
use crate::rig::{Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const MAKE: Make = Make {
    id: "strip",
    name: "lost property",
    sort: Sort::Station,
    room: [6.8, 5.0, 5.6],
    options: &[
        Choice { id: "list", name: "By the list", about: "Hat, bag, papers, coat, apron. Each thing is held up, named and weighed.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "sack", name: "All in one", about: "The coat in two with the shears, and all of it into the sack.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "search", name: "Search", about: "Hands opened finger by finger, the collar turned up, the cuffs shaken out.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "keep", name: "One thing", about: "They may keep one thing, and have to say which.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "return", name: "Give back", about: "The sheet is shown, and the sack comes down.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.2, 8.0, 3.0, 9.4],
};
pub const LINES: &[Line] = &[
    Line { who: Voice::Staff, about: "list", temper: Temper::Any, text: "Item by item, then. It doesn't take long." },
    Line { who: Voice::Staff, about: "list", temper: Temper::Exact, text: "{no}. What isn't on the list was never here." },
    Line { who: Voice::Staff, about: "list", temper: Temper::Fond, text: "Now, what have we got? Don't tell me. I like to guess." },
    Line { who: Voice::Staff, about: "list", temper: Temper::Sour, text: "Stand still. The sooner it's on the sheet, the sooner I'm at my tea." },
    Line { who: Voice::Staff, about: "list", temper: Temper::Soft, text: "I'll fold everything. I promise you that. I'll fold all of it." },
    Line { who: Voice::Staff, about: "list", temper: Temper::Keen, text: "Oh, you've put your good coat on. For this!" },
    Line { who: Voice::Staff, about: "bag", temper: Temper::Any, text: "One bag." },
    Line { who: Voice::Staff, about: "bag", temper: Temper::Exact, text: "Bag, one. Contents loose." },
    Line { who: Voice::Staff, about: "bag", temper: Temper::Fond, text: "And what does one take along? I always wonder what one takes along." },
    Line { who: Voice::Staff, about: "bag", temper: Temper::Sour, text: "They always bring a bag. As if they were going somewhere." },
    Line { who: Voice::Staff, about: "bag", temper: Temper::Soft, text: "You've packed. Oh, you've packed." },
    Line { who: Voice::Staff, about: "bag", temper: Temper::Keen, text: "Upside down. I like to hear it." },
    Line { who: Voice::Staff, about: "price.bag", temper: Temper::Any, text: "Bag, four. Contents, nothing." },
    Line { who: Voice::Staff, about: "price.bag", temper: Temper::Sour, text: "Four. It's the strap." },
    Line { who: Voice::Staff, about: "price.bag", temper: Temper::Fond, text: "There's a sandwich in it. Two halves. Who was the other half for?" },
    Line { who: Voice::Staff, about: "letter", temper: Temper::Any, text: "One letter." },
    Line { who: Voice::Staff, about: "letter", temper: Temper::Exact, text: "Letter, one. It has been opened, so it is not a letter, it is paper." },
    Line { who: Voice::Staff, about: "letter", temper: Temper::Fond, text: "It begins with My dear. They all begin with My dear." },
    Line { who: Voice::Staff, about: "letter", temper: Temper::Sour, text: "I can't read that, and nor will you." },
    Line { who: Voice::Staff, about: "letter", temper: Temper::Soft, text: "I'm not reading it. I'm only holding it up. I have to hold it up." },
    Line { who: Voice::Staff, about: "letter", temper: Temper::Keen, text: "Shall I read it out? The line is waiting. They'd like to hear it." },
    Line { who: Voice::Staff, about: "letter", temper: Temper::Proud, text: "It says the key is where it always is. Well. I should hope so." },
    Line { who: Voice::Staff, about: "letter", temper: Temper::Talks, text: "Come home by seven, it says. What's the time?" },
    Line { who: Voice::Staff, about: "price.paper", temper: Temper::Any, text: "Paper, by weight. That's nothing." },
    Line { who: Voice::Staff, about: "price.paper", temper: Temper::Sour, text: "Nothing. It hardly moves the needle." },
    Line { who: Voice::Staff, about: "price.paper", temper: Temper::Fond, text: "Nothing, on the scale. I'd have kept it too." },
    Line { who: Voice::Staff, about: "hat", temper: Temper::Any, text: "One hat." },
    Line { who: Voice::Staff, about: "hat", temper: Temper::Exact, text: "Hat, one. Brim worn on the left, where it was raised." },
    Line { who: Voice::Staff, about: "hat", temper: Temper::Fond, text: "That's a hat for being seen in. Who were you going to see?" },
    Line { who: Voice::Staff, about: "hat", temper: Temper::Sour, text: "Hat. Another one. I could stuff a road with hats." },
    Line { who: Voice::Staff, about: "hat", temper: Temper::Soft, text: "I'll mind your hair." },
    Line { who: Voice::Staff, about: "hat", temper: Temper::Keen, text: "Hats off, dear. We're indoors." },
    Line { who: Voice::Staff, about: "name", temper: Temper::Any, text: "There's a name in it. It isn't yours." },
    Line { who: Voice::Staff, about: "name", temper: Temper::Exact, text: "Name in the lining. Struck out." },
    Line { who: Voice::Staff, about: "name", temper: Temper::Fond, text: "Somebody has sewn {name} into it. With very small stitches." },
    Line { who: Voice::Staff, about: "name", temper: Temper::Sour, text: "A name. What would I do with a name?" },
    Line { who: Voice::Staff, about: "price.hat", temper: Temper::Any, text: "Hat, two." },
    Line { who: Voice::Staff, about: "price.hat", temper: Temper::Sour, text: "Two. One, if it was wet." },
    Line { who: Voice::Staff, about: "price.hat", temper: Temper::Keen, text: "Two. It'll be on somebody by the weekend." },
    Line { who: Voice::Staff, about: "coat", temper: Temper::Any, text: "One coat. Arms loose, please." },
    Line { who: Voice::Staff, about: "coat", temper: Temper::Exact, text: "Coat, one. Buttons, five. There ought to be six." },
    Line { who: Voice::Staff, about: "coat", temper: Temper::Fond, text: "Let me. That's how one ruins a sleeve, by doing it oneself." },
    Line { who: Voice::Staff, about: "coat", temper: Temper::Sour, text: "Coat. Don't help. When they help it takes twice as long." },
    Line { who: Voice::Staff, about: "coat", temper: Temper::Soft, text: "It's warm down here. You won't need a coat. It's really quite warm." },
    Line { who: Voice::Staff, about: "coat", temper: Temper::Keen, text: "That's real wool. Somebody saved up for that." },
    Line { who: Voice::Staff, about: "sleeve", temper: Temper::Any, text: "This arm." },
    Line { who: Voice::Staff, about: "sleeve", temper: Temper::Fond, text: "And out. As at home." },
    Line { who: Voice::Staff, about: "sleeve", temper: Temper::Exact, text: "Left goes where left went. Next." },
    Line { who: Voice::Staff, about: "sleeve", temper: Temper::Sour, text: "Arm." },
    Line { who: Voice::Staff, about: "sleeve", temper: Temper::Soft, text: "There. You'll have your hand back in a moment." },
    Line { who: Voice::Staff, about: "sticks", temper: Temper::Any, text: "Would you let go of the sleeve, please? Please." },
    Line { who: Voice::Staff, about: "sticks", temper: Temper::Fond, text: "It's caught on your little finger, dear. It always is the little finger." },
    Line { who: Voice::Staff, about: "sticks", temper: Temper::Sour, text: "Let go of it. It isn't holding you." },
    Line { who: Voice::Staff, about: "sticks", temper: Temper::Exact, text: "Resistance at the left cuff. Noted. Again." },
    Line { who: Voice::Staff, about: "hung", temper: Temper::Any, text: "There. As if somebody were in it." },
    Line { who: Voice::Staff, about: "hung", temper: Temper::Fond, text: "There. It keeps its shape for days, you know. It takes days to forget one." },
    Line { who: Voice::Staff, about: "hung", temper: Temper::Exact, text: "Hanger nought. Buttoned. Facing front." },
    Line { who: Voice::Staff, about: "hung", temper: Temper::Soft, text: "I've done it up. So that it isn't cold." },
    Line { who: Voice::Staff, about: "hung", temper: Temper::Keen, text: "Doesn't it look like you? From here it looks exactly like you." },
    Line { who: Voice::Staff, about: "apron", temper: Temper::Any, text: "One apron." },
    Line { who: Voice::Staff, about: "apron", temper: Temper::Exact, text: "Apron, one. Washed four hundred times, about." },
    Line { who: Voice::Staff, about: "apron", temper: Temper::Fond, text: "Now, who ironed that? Did you iron that?" },
    Line { who: Voice::Staff, about: "apron", temper: Temper::Sour, text: "Apron. We make floorcloths of them." },
    Line { who: Voice::Staff, about: "apron", temper: Temper::Soft, text: "They let you keep the apron on. I don't know why that's worse." },
    Line { who: Voice::Staff, about: "knot", temper: Temper::Any, text: "That's a knot. Scissors." },
    Line { who: Voice::Staff, about: "knot", temper: Temper::Sour, text: "Who ties a thing like that? Cut it." },
    Line { who: Voice::Staff, about: "knot", temper: Temper::Fond, text: "You did that this morning, behind your back, without looking." },
    Line { who: Voice::Staff, about: "price.apron", temper: Temper::Any, text: "Apron, one and a half." },
    Line { who: Voice::Staff, about: "price.apron", temper: Temper::Sour, text: "One. There's a stain." },
    Line { who: Voice::Staff, about: "price.apron", temper: Temper::Fond, text: "One and a half. I'd have given two for the ironing." },
    Line { who: Voice::Staff, about: "foot", temper: Temper::Any, text: "Foot." },
    Line { who: Voice::Staff, about: "foot", temper: Temper::Exact, text: "First one. Then the other. In that order." },
    Line { who: Voice::Staff, about: "foot", temper: Temper::Fond, text: "Up. Good. They all know how that goes." },
    Line { who: Voice::Staff, about: "foot", temper: Temper::Sour, text: "Other foot. The other one. That's not hard." },
    Line { who: Voice::Staff, about: "foot", temper: Temper::Soft, text: "It's only the shoes. It really is only the shoes." },
    Line { who: Voice::Staff, about: "shoes", temper: Temper::Any, text: "One pair of shoes." },
    Line { who: Voice::Staff, about: "shoes", temper: Temper::Exact, text: "Shoes, a pair. Resoled twice. Somebody wanted to keep you." },
    Line { who: Voice::Staff, about: "shoes", temper: Temper::Fond, text: "You walk on the outside. You would have needed new ones by spring." },
    Line { who: Voice::Staff, about: "shoes", temper: Temper::Sour, text: "Shoes. Not a pair, if you ask me." },
    Line { who: Voice::Staff, about: "shoes", temper: Temper::Soft, text: "The floor's cold. I'm sorry about the floor." },
    Line { who: Voice::Staff, about: "shoes", temper: Temper::Keen, text: "They're still warm. Would you believe that? Still warm." },
    Line { who: Voice::Staff, about: "price.shoes", temper: Temper::Any, text: "Shoes, five. Shoes always go." },
    Line { who: Voice::Staff, about: "price.shoes", temper: Temper::Sour, text: "Three. And I'd have to give them away." },
    Line { who: Voice::Staff, about: "price.shoes", temper: Temper::Fond, text: "Five. They'll go on walking, dear. Think of it like that." },
    Line { who: Voice::Staff, about: "specs", temper: Temper::Any, text: "And the spectacles. They go last." },
    Line { who: Voice::Staff, about: "specs", temper: Temper::Exact, text: "Spectacles, one pair. What they saw is not our concern." },
    Line { who: Voice::Staff, about: "specs", temper: Temper::Fond, text: "Those too, dear. You won't want to see the rest so sharply." },
    Line { who: Voice::Staff, about: "specs", temper: Temper::Sour, text: "Glasses." },
    Line { who: Voice::Staff, about: "specs", temper: Temper::Soft, text: "I leave them till the end. So that one can see who is doing it." },
    Line { who: Voice::Staff, about: "specs", temper: Temper::Keen, text: "Look at me once more. Properly. Now give them here." },
    Line { who: Voice::Staff, about: "price.specs", temper: Temper::Any, text: "Spectacles, three." },
    Line { who: Voice::Staff, about: "price.specs", temper: Temper::Fond, text: "Three. They'll do for somebody who is quite like you." },
    Line { who: Voice::Staff, about: "off", temper: Temper::Any, text: "And there you go." },
    Line { who: Voice::Staff, about: "off", temper: Temper::Exact, text: "Complete. One of one. Signed for." },
    Line { who: Voice::Staff, about: "off", temper: Temper::Fond, text: "Doesn't it look well? Wave to it, if you like. Oh. No." },
    Line { who: Voice::Staff, about: "off", temper: Temper::Soft, text: "Don't look. Look over here. Look at me." },
    Line { who: Voice::Staff, about: "off", temper: Temper::Keen, text: "Watch. Watch how it goes. As if it had somewhere to be." },
    Line { who: Voice::Staff, about: "sack", temper: Temper::Any, text: "Everything into one sack today." },
    Line { who: Voice::Staff, about: "sack", temper: Temper::Exact, text: "No list. One sack. Contents: one person's." },
    Line { who: Voice::Staff, about: "sack", temper: Temper::Sour, text: "There isn't time for hangers." },
    Line { who: Voice::Staff, about: "sack", temper: Temper::Soft, text: "I'd have folded it. There isn't time today. I would have folded it." },
    Line { who: Voice::Staff, about: "sack", temper: Temper::Keen, text: "No time? Then I may use the shears!" },
    Line { who: Voice::Staff, about: "good", temper: Temper::Any, text: "It was a good coat." },
    Line { who: Voice::Staff, about: "good", temper: Temper::Exact, text: "Coat, one. After this: two." },
    Line { who: Voice::Staff, about: "good", temper: Temper::Fond, text: "Look at the lining. Somebody has mended that by lamplight." },
    Line { who: Voice::Staff, about: "good", temper: Temper::Sour, text: "It'll never go in there in one piece." },
    Line { who: Voice::Staff, about: "good", temper: Temper::Soft, text: "It's a lovely coat. I'm sorry. It's a lovely coat." },
    Line { who: Voice::Staff, about: "good", temper: Temper::Keen, text: "Hold it still! Right down the middle!" },
    Line { who: Voice::Staff, about: "stuff", temper: Temper::Any, text: "Into the sack with it." },
    Line { who: Voice::Staff, about: "stuff", temper: Temper::Sour, text: "It fits, now that it's two." },
    Line { who: Voice::Staff, about: "stuff", temper: Temper::Exact, text: "Sleeves first. One loses less." },
    Line { who: Voice::Staff, about: "sacked", temper: Temper::Any, text: "One sack. Up." },
    Line { who: Voice::Staff, about: "sacked", temper: Temper::Exact, text: "Sack, one, tied. Nine pounds." },
    Line { who: Voice::Staff, about: "sacked", temper: Temper::Fond, text: "That's you, dear. That's the lot. One could carry it under one arm." },
    Line { who: Voice::Staff, about: "sacked", temper: Temper::Keen, text: "Look how small. I always tell people: look how small." },
    Line { who: Voice::Staff, about: "search", temper: Temper::Any, text: "Hands first. Then we shall see." },
    Line { who: Voice::Staff, about: "search", temper: Temper::Exact, text: "Search, by the book. Hands, collar, cuffs, hair." },
    Line { who: Voice::Staff, about: "search", temper: Temper::Fond, text: "Everybody has something. It's nearly always in the hand." },
    Line { who: Voice::Staff, about: "search", temper: Temper::Sour, text: "Empty them. They say it's empty and then it isn't." },
    Line { who: Voice::Staff, about: "search", temper: Temper::Soft, text: "If you've got something, don't tell me. Then I needn't have heard it." },
    Line { who: Voice::Staff, about: "search", temper: Temper::Keen, text: "Which hand is it in? Don't say! I want to guess!" },
    Line { who: Voice::Staff, about: "open", temper: Temper::Any, text: "Open your hand, please." },
    Line { who: Voice::Staff, about: "open", temper: Temper::Fond, text: "Let go of it, dear. One finger. And the next." },
    Line { who: Voice::Staff, about: "open", temper: Temper::Exact, text: "That fist is closed. A closed fist is a container." },
    Line { who: Voice::Staff, about: "open", temper: Temper::Sour, text: "Open your hand. I've got all day and you haven't." },
    Line { who: Voice::Staff, about: "open", temper: Temper::Keen, text: "I knew it! In the hand! They think that one can't see a fist!" },
    Line { who: Voice::Staff, about: "hand", temper: Temper::Any, text: "And this one." },
    Line { who: Voice::Staff, about: "hand", temper: Temper::Exact, text: "Hand, empty. Lines worn." },
    Line { who: Voice::Staff, about: "hand", temper: Temper::Fond, text: "Nothing. That's what they all say, and now and then it's true." },
    Line { who: Voice::Staff, about: "found", temper: Temper::Any, text: "A key." },
    Line { who: Voice::Staff, about: "found", temper: Temper::Exact, text: "Key, one. For what, does not go on the list." },
    Line { who: Voice::Staff, about: "found", temper: Temper::Fond, text: "A key! And whose door is that, dear?" },
    Line { who: Voice::Staff, about: "found", temper: Temper::Sour, text: "A key. Everybody has a key. There aren't as many doors as I've got keys." },
    Line { who: Voice::Staff, about: "found", temper: Temper::Soft, text: "Oh, why did it have to be a key. I'd have looked the other way." },
    Line { who: Voice::Staff, about: "found", temper: Temper::Keen, text: "The left hand! Everybody thinks of the left hand!" },
    Line { who: Voice::Staff, about: "collar", temper: Temper::Any, text: "Collar." },
    Line { who: Voice::Staff, about: "collar", temper: Temper::Exact, text: "Collar, both sides. A needle, usually." },
    Line { who: Voice::Staff, about: "collar", temper: Temper::Fond, text: "People sew things into collars. One wouldn't believe what." },
    Line { who: Voice::Staff, about: "hollow", temper: Temper::Any, text: "That one sounds hollow." },
    Line { who: Voice::Staff, about: "hollow", temper: Temper::Exact, text: "Third from the top sounds otherwise. Again." },
    Line { who: Voice::Staff, about: "hollow", temper: Temper::Keen, text: "Hear that? Hollow. Somebody has been clever." },
    Line { who: Voice::Staff, about: "hair", temper: Temper::Any, text: "And the hair." },
    Line { who: Voice::Staff, about: "hair", temper: Temper::Fond, text: "Pins. It's always pins. And once a bird's feather." },
    Line { who: Voice::Staff, about: "hair", temper: Temper::Sour, text: "Hairpins, one. I'm drowning in hairpins." },
    Line { who: Voice::Staff, about: "arms", temper: Temper::Any, text: "And the cuffs." },
    Line { who: Voice::Staff, about: "arms", temper: Temper::Exact, text: "Cuffs, two. Turned back, shaken out. Crumbs." },
    Line { who: Voice::Staff, about: "arms", temper: Temper::Keen, text: "Nothing up this one! And nothing up that one!" },
    Line { who: Voice::Staff, about: "clean", temper: Temper::Any, text: "That's all of it. Nothing left on them." },
    Line { who: Voice::Staff, about: "clean", temper: Temper::Exact, text: "Nothing further. Struck off." },
    Line { who: Voice::Staff, about: "clean", temper: Temper::Fond, text: "There. Now you've really got nothing. Doesn't that feel light?" },
    Line { who: Voice::Staff, about: "clean", temper: Temper::Soft, text: "That's all. I'll say it was all." },
    Line { who: Voice::Staff, about: "keep", temper: Temper::Any, text: "You may keep one thing. I hold up two." },
    Line { who: Voice::Staff, about: "keep", temper: Temper::Exact, text: "One article may remain. It is written down which." },
    Line { who: Voice::Staff, about: "keep", temper: Temper::Fond, text: "You may keep something. People don't believe me when I say that." },
    Line { who: Voice::Staff, about: "keep", temper: Temper::Soft, text: "You can have one back. I'm allowed one." },
    Line { who: Voice::Staff, about: "keep", temper: Temper::Keen, text: "We do a nice thing here. You choose. I love it when they choose." },
    Line { who: Voice::Staff, about: "one", temper: Temper::Any, text: "One." },
    Line { who: Voice::Staff, about: "one", temper: Temper::Exact, text: "One. Look at the one you mean." },
    Line { who: Voice::Staff, about: "one", temper: Temper::Fond, text: "One, dear. You needn't say it. I can see where you look." },
    Line { who: Voice::Staff, about: "one", temper: Temper::Sour, text: "One. Not both. One." },
    Line { who: Voice::Staff, about: "one", temper: Temper::Keen, text: "One. Only one. Take your time. I don't mind how long it takes." },
    Line { who: Voice::Staff, about: "this", temper: Temper::Any, text: "That one, then." },
    Line { who: Voice::Staff, about: "this", temper: Temper::Fond, text: "I knew it. I'd have put money on it." },
    Line { who: Voice::Staff, about: "this", temper: Temper::Exact, text: "Chosen. The next bay takes that first, by the way." },
    Line { who: Voice::Staff, about: "this", temper: Temper::Soft, text: "Good. I hoped you'd take that." },
    Line { who: Voice::Staff, about: "other", temper: Temper::Any, text: "No. The other one, I think." },
    Line { who: Voice::Staff, about: "other", temper: Temper::Keen, text: "Oh, that one. Then we'll take that one. And you have the other." },
    Line { who: Voice::Staff, about: "other", temper: Temper::Fond, text: "You looked at it a little too long, dear." },
    Line { who: Voice::Staff, about: "neither", temper: Temper::Any, text: "No answer. Both." },
    Line { who: Voice::Staff, about: "neither", temper: Temper::Sour, text: "Doesn't want either. Up with it." },
    Line { who: Voice::Staff, about: "gone", temper: Temper::Any, text: "And that one goes." },
    Line { who: Voice::Staff, about: "gone", temper: Temper::Exact, text: "Not chosen. Up." },
    Line { who: Voice::Staff, about: "gone", temper: Temper::Fond, text: "Wave goodbye. Well. Think it, then." },
    Line { who: Voice::Staff, about: "sheet", temper: Temper::Any, text: "Wait. There's a sheet on this one." },
    Line { who: Voice::Staff, about: "sheet", temper: Temper::Exact, text: "Correction. {no} goes back to the state it came in." },
    Line { who: Voice::Staff, about: "sheet", temper: Temper::Fond, text: "Well, would you believe it. Somebody wants you back." },
    Line { who: Voice::Staff, about: "sheet", temper: Temper::Sour, text: "Now they want it all out again. Of course they do." },
    Line { who: Voice::Staff, about: "sheet", temper: Temper::Soft, text: "Oh. Oh, wait. Wait, it's signed. It's really signed." },
    Line { who: Voice::Staff, about: "sheet", temper: Temper::Keen, text: "That's a pity. I'd got used to you." },
    Line { who: Voice::Staff, about: "right", temper: Temper::Any, text: "It's the right one. Bring it down." },
    Line { who: Voice::Staff, about: "right", temper: Temper::Exact, text: "Face agrees. Number agrees. Down with it." },
    Line { who: Voice::Staff, about: "right", temper: Temper::Soft, text: "It's you. It is you. Come on, bring it down, quick." },
    Line { who: Voice::Staff, about: "right", temper: Temper::Sour, text: "That's the one. More's the work." },
    Line { who: Voice::Staff, about: "into", temper: Temper::Any, text: "Arms back." },
    Line { who: Voice::Staff, about: "into", temper: Temper::Fond, text: "There's your coat again. It's a little cold from hanging." },
    Line { who: Voice::Staff, about: "into", temper: Temper::Exact, text: "Left sleeve. Right sleeve. As worn." },
    Line { who: Voice::Staff, about: "into", temper: Temper::Soft, text: "There. That's yours again. It's all there." },
    Line { who: Voice::Staff, about: "there", temper: Temper::Any, text: "There. As if nothing had been." },
    Line { who: Voice::Staff, about: "there", temper: Temper::Exact, text: "Returned complete. Less two pence for the hanger." },
    Line { who: Voice::Staff, about: "there", temper: Temper::Fond, text: "There. You look just as you did. Nearly just as you did." },
    Line { who: Voice::Staff, about: "there", temper: Temper::Sour, text: "There. Mind you don't lose it on the way." },
    Line { who: Voice::Staff, about: "there", temper: Temper::Soft, text: "Don't turn round. Go. Go on, before anybody asks me." },
    Line { who: Voice::Staff, about: "there", temper: Temper::Keen, text: "It suits you better than it did the hanger. A bit." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Any, text: "Is this the cloakroom? I was told there'd be a cloakroom." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Pleads, text: "I'm only here about a repair. It's written on the slip." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Bargains, text: "I can leave the coat. If it's the coat you want, take the coat." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Fights, text: "Leave my things alone! Do you hear? Those are my things!" },
    Line { who: Voice::Victim, about: "here", temper: Temper::Talks, text: "Whose are all those? Where are the people they belong to?" },
    Line { who: Voice::Victim, about: "here", temper: Temper::Warns, text: "I know that hat. That one there. I know who that belongs to." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Proud, text: "I can hang up my own coat, thank you." },
    Line { who: Voice::Victim, about: "here", temper: Temper::Numb, text: "There's an empty hanger." },
    Line { who: Voice::Victim, about: "bag", temper: Temper::Any, text: "Careful with that. There's glass in it." },
    Line { who: Voice::Victim, about: "bag", temper: Temper::Pleads, text: "There's something in there I've got to give to somebody. Today." },
    Line { who: Voice::Victim, about: "bag", temper: Temper::Bargains, text: "Take the bag. Keep it. I never saw you." },
    Line { who: Voice::Victim, about: "bag", temper: Temper::Numb, text: "I packed that for two nights." },
    Line { who: Voice::Victim, about: "bag", temper: Temper::Talks, text: "The apples aren't mine. I was only bringing them." },
    Line { who: Voice::Victim, about: "letter", temper: Temper::Any, text: "That's private." },
    Line { who: Voice::Victim, about: "letter", temper: Temper::Pleads, text: "Please don't read that. Please don't read it in front of them." },
    Line { who: Voice::Victim, about: "letter", temper: Temper::Proud, text: "It's addressed to me. You can see that it's addressed to me." },
    Line { who: Voice::Victim, about: "letter", temper: Temper::Fights, text: "Give it back! That's mine, give it back!" },
    Line { who: Voice::Victim, about: "letter", temper: Temper::Numb, text: "I haven't answered it yet." },
    Line { who: Voice::Victim, about: "letter", temper: Temper::Talks, text: "It's from my sister. She writes as she talks." },
    Line { who: Voice::Victim, about: "hat", temper: Temper::Any, text: "I had it on straight." },
    Line { who: Voice::Victim, about: "hat", temper: Temper::Proud, text: "One asks before one touches somebody's hat." },
    Line { who: Voice::Victim, about: "hat", temper: Temper::Numb, text: "It's my only one." },
    Line { who: Voice::Victim, about: "hat", temper: Temper::Talks, text: "He said it suited me. That's the only reason." },
    Line { who: Voice::Victim, about: "coat", temper: Temper::Any, text: "Will I get a ticket for that?" },
    Line { who: Voice::Victim, about: "coat", temper: Temper::Pleads, text: "It'll be cold later. I'll need it on the way home." },
    Line { who: Voice::Victim, about: "coat", temper: Temper::Bargains, text: "There's money in the lining. You can have it. Only leave me the coat." },
    Line { who: Voice::Victim, about: "coat", temper: Temper::Fights, text: "That's my coat! Give me back my coat!" },
    Line { who: Voice::Victim, about: "coat", temper: Temper::Numb, text: "You've hung it up wrong. It goes the other way." },
    Line { who: Voice::Victim, about: "coat", temper: Temper::Proud, text: "It has been in one family for thirty years. So have I." },
    Line { who: Voice::Victim, about: "apron", temper: Temper::Any, text: "I need that. I'm on at six." },
    Line { who: Voice::Victim, about: "apron", temper: Temper::Pleads, text: "I'll be told off if I come back without it." },
    Line { who: Voice::Victim, about: "apron", temper: Temper::Numb, text: "I ironed it for today." },
    Line { who: Voice::Victim, about: "apron", temper: Temper::Talks, text: "Then who's going to do the breakfast?" },
    Line { who: Voice::Victim, about: "shoes", temper: Temper::Any, text: "What am I supposed to walk in?" },
    Line { who: Voice::Victim, about: "shoes", temper: Temper::Pleads, text: "Not the shoes. One can't go anywhere without shoes." },
    Line { who: Voice::Victim, about: "shoes", temper: Temper::Numb, text: "Oh. I'm not going to walk." },
    Line { who: Voice::Victim, about: "shoes", temper: Temper::Bargains, text: "Leave me those and I'll go wherever you say. On my own. Truly." },
    Line { who: Voice::Victim, about: "specs", temper: Temper::Any, text: "I can't see your face now." },
    Line { who: Voice::Victim, about: "specs", temper: Temper::Pleads, text: "Please, I can't see without them. What are you doing? What are you doing now?" },
    Line { who: Voice::Victim, about: "specs", temper: Temper::Numb, text: "It's all gone soft." },
    Line { who: Voice::Victim, about: "specs", temper: Temper::Warns, text: "I've seen you, though. I saw you before you took them." },
    Line { who: Voice::Victim, about: "specs", temper: Temper::Talks, text: "There's somebody standing over there, isn't there? Is there somebody?" },
    Line { who: Voice::Victim, about: "off", temper: Temper::Any, text: "Where's it going? Where am I going?" },
    Line { who: Voice::Victim, about: "off", temper: Temper::Numb, text: "It's leaving without me." },
    Line { who: Voice::Victim, about: "off", temper: Temper::Pleads, text: "Couldn't I go with it? I could go in it." },
    Line { who: Voice::Victim, about: "off", temper: Temper::Talks, text: "From here one would think it was somebody." },
    Line { who: Voice::Victim, about: "off", temper: Temper::Proud, text: "It always did carry itself well." },
    Line { who: Voice::Victim, about: "back", temper: Temper::Any, text: "What have you got there? What are you doing to my coat?" },
    Line { who: Voice::Victim, about: "back", temper: Temper::Pleads, text: "Mind the lining. Please. It's the only one that I have." },
    Line { who: Voice::Victim, about: "back", temper: Temper::Fights, text: "What's that noise? What do you want with shears?" },
    Line { who: Voice::Victim, about: "back", temper: Temper::Numb, text: "I heard scissors." },
    Line { who: Voice::Victim, about: "cut", temper: Temper::Any, text: "But that was a good coat." },
    Line { who: Voice::Victim, about: "cut", temper: Temper::Proud, text: "I'd have given it to you. One only has to ask." },
    Line { who: Voice::Victim, about: "cut", temper: Temper::Numb, text: "I sewed that seam twice. So that it would hold." },
    Line { who: Voice::Victim, about: "cut", temper: Temper::Fights, text: "That was mine! That was mine, you had no right!" },
    Line { who: Voice::Victim, about: "mine", temper: Temper::Any, text: "It's only a key." },
    Line { who: Voice::Victim, about: "mine", temper: Temper::Pleads, text: "Let me keep that. It's not worth anything. It's only a key." },
    Line { who: Voice::Victim, about: "mine", temper: Temper::Fights, text: "No. No, no, not that. You can't have that!" },
    Line { who: Voice::Victim, about: "mine", temper: Temper::Bargains, text: "It's a cellar. There's a good bicycle in it. Take the bicycle." },
    Line { who: Voice::Victim, about: "mine", temper: Temper::Numb, text: "Then nobody will let the cat in." },
    Line { who: Voice::Victim, about: "hollow", temper: Temper::Any, text: "That's nothing. That's an old mend." },
    Line { who: Voice::Victim, about: "hollow", temper: Temper::Bargains, text: "Whatever's in there, I'll halve it with you." },
    Line { who: Voice::Victim, about: "hollow", temper: Temper::Warns, text: "Leave that alone. You won't like what it says." },
    Line { who: Voice::Victim, about: "which", temper: Temper::Any, text: "I can't. I can't choose. Don't make me choose." },
    Line { who: Voice::Victim, about: "which", temper: Temper::Pleads, text: "Couldn't it be both? They're small. Couldn't it be both?" },
    Line { who: Voice::Victim, about: "which", temper: Temper::Talks, text: "If I say it, you'll take that one. Won't you?" },
    Line { who: Voice::Victim, about: "which", temper: Temper::Proud, text: "I should like you to put both of them down." },
    Line { who: Voice::Victim, about: "which", temper: Temper::Numb, text: "I don't know what I'll need." },
    Line { who: Voice::Victim, about: "kept", temper: Temper::Any, text: "Thank you." },
    Line { who: Voice::Victim, about: "kept", temper: Temper::Numb, text: "Thank you. Why did I say thank you?" },
    Line { who: Voice::Victim, about: "kept", temper: Temper::Talks, text: "I can feel it there. That's good. That's something." },
    Line { who: Voice::Victim, about: "kept", temper: Temper::Pleads, text: "And nobody takes that away again? Do they?" },
    Line { who: Voice::Victim, about: "wrong", temper: Temper::Any, text: "No. No, I meant the other one. I looked at the other one!" },
    Line { who: Voice::Victim, about: "wrong", temper: Temper::Fights, text: "You saw! You saw which one I meant!" },
    Line { who: Voice::Victim, about: "wrong", temper: Temper::Numb, text: "I see. So that's how it's done." },
    Line { who: Voice::Victim, about: "back.to", temper: Temper::Any, text: "What does it say? Is it about me?" },
    Line { who: Voice::Victim, about: "back.to", temper: Temper::Pleads, text: "Say it's me. Please say it's me." },
    Line { who: Voice::Victim, about: "back.to", temper: Temper::Talks, text: "Somebody came? Who came? What did she look like?" },
    Line { who: Voice::Victim, about: "back.to", temper: Temper::Numb, text: "You're putting it back. Why are you putting it back?" },
    Line { who: Voice::Victim, about: "there", temper: Temper::Any, text: "It smells of somebody else." },
    Line { who: Voice::Victim, about: "there", temper: Temper::Proud, text: "Thank you. That will do." },
    Line { who: Voice::Victim, about: "there", temper: Temper::Pleads, text: "May I go now? May I just go?" },
    Line { who: Voice::Victim, about: "there", temper: Temper::Talks, text: "The buttons are right. How did you know about the third button?" },
    Line { who: Voice::Watcher, about: "off", temper: Temper::Any, text: "That coat just went by itself." },
    Line { who: Voice::Watcher, about: "off", temper: Temper::Any, text: "Take off what you can carry and give it to somebody. Quick." },
    Line { who: Voice::Watcher, about: "list", temper: Temper::Any, text: "They fold it. Look. They fold it very nicely." },
    Line { who: Voice::Watcher, about: "keep", temper: Temper::Any, text: "One can keep something. Think. Think now, before it's our turn." },
];

/// The stage they stand on; where the crab hangs when it has nothing to do; the wheel with the coats, how far out they hang and how high; and the end of the wire.
const STAGE: P3 = [0.0, 0.36, -0.75];
const CRAB: P3 = [0.0, 2.86, 0.74];
const WHEEL: P3 = [2.04, 0.0, 1.18];
const OUT: f32 = 1.04;
const HOOK: f32 = 2.04;
const PLACES: usize = 10;
/// The place on the wheel where an empty hanger stands ready, as degrees round it.
const FIRST: f32 = 47.0;
const TILL: P3 = [-1.92, 1.02, 0.40];
const WIRE: [P3; 2] = [[-2.10, 1.34, 0.56], [-1.98, 5.62, 1.66]];
const SPIKE: P3 = [-1.66, 1.02, 0.24];
const STARE: P3 = [1.36, 1.09, -1.86];
const PAN: P3 = [-1.34, 1.20, 0.44];
/// How far to either side of the middle wire the two are that have a basket.
const BESIDE: [f32; 2] = [-0.18, 0.18];
/// What somebody may have with them, in the order in which it is taken; and up to which share of it all has gone with each ([`Deed::Strip`]).
pub const THINGS: [&str; 7] = ["bag", "paper", "hat", "coat", "apron", "shoes", "specs"];
const SHARE: [f32; 7] = [0.15, 0.30, 0.45, 0.60, 0.75, 0.90, 1.0];
const BAG: usize = 0;
const PAPER: usize = 1;
const HAT: usize = 2;
const COAT: usize = 3;
const APRON: usize = 4;
const SHOES: usize = 5;
const SPECS: usize = 6;
/// The side of the neck, measured from the seat: there the strap of an apron is.
const STRAP: P3 = [-0.085, 0.475, -0.035];
/// Parts that are only there when they are wanted.
const ITEM: [&str; 7] = ["it.bag", "it.paper", "it.hat", "it.coat", "it.apron", "it.shoes", "it.specs"];
const MORE: [&str; 6] = ["it.fold", "it.key", "it.sack", "it.half.l", "it.half.r", "it.tag"];
const COIN: [&str; 4] = ["coin0", "coin1", "coin2", "coin3"];
const HANG: [&str; PLACES] = ["hang0", "hang1", "hang2", "hang3", "hang4", "hang5", "hang6", "hang7", "hang8", "hang9"];
const BASKET: [&str; 2] = ["basket0", "basket1"];
const PALP: [&str; 4] = ["palp0", "palp1", "palp2", "palp3"];
const STALK: [&str; 2] = ["stalk.l", "stalk.r"];

// ------------------------------------------------------------------------------------------------ how it is made

/// Cloth: it drinks the light.
const fn cloth(r: Ramp) -> Stuff {
    Stuff::new(r, Weave::Cast).run(0.0).polish(0.03).edge(0.35).grain(0.55)
}
const CHARCOAL: Ramp = [0x131316, 0x1E1E22, 0x2B2B30, 0x3A3A40, 0x4B4B51, 0x626268];
const NAVY: Ramp = [0x0E121C, 0x171E2E, 0x222C42, 0x303D58, 0x425070, 0x5A698A];
const WINE: Ramp = [0x1C0C0E, 0x2E1416, 0x441E20, 0x5C2B2C, 0x763C3B, 0x925250];
const MOSS: Ramp = [0x12160F, 0x1E2419, 0x2C3525, 0x3D4833, 0x505D44, 0x69775A];
const CAMEL: Ramp = [0x33261A, 0x4E3B28, 0x6D5439, 0x8B6D4C, 0xA98863, 0xC6A67F];
const LINEN: Ramp = [0x4A4640, 0x6C675E, 0x8E887D, 0xAEA89B, 0xC8C2B5, 0xDEDACE];
const FELT: Ramp = [0x241D18, 0x382E26, 0x504237, 0x6A594B, 0x857262, 0xA18E7C];

/// A coat over nobody, hanging from the back of its collar, its front to -z. `n` changes how it is cut.
fn coat(k: &mut Bench, m: Stuff, n: usize) {
    let long = [1.02f32, 0.86, 1.10][n % 3];
    let (w, b) = ([0.46f32, 0.44, 0.50][n % 3], [0.0f32, 0.03, 0.05][n % 3]);
    k.loft(&[([0.0, 0.00, 0.015], [0.17, 0.15], 2.2), ([0.0, -0.075, 0.010], [w * 0.84, 0.17], 2.6), ([0.0, -0.17, 0.0], [w, 0.215], 2.9), ([0.0, -0.40, 0.0], [w * 0.90, 0.235], 2.8), ([0.0, -0.58, 0.0], [w * 0.80, 0.225], 2.7), ([0.0, -long, 0.0], [w * 1.12 + b, 0.33 + b], 2.6)], [0.0, 1.0, 0.0], 10, m);
    // (it is dark in there, where a neck would come out)
    k.lathe([0.0, 0.004, 0.015], [0.0, 1.0, 0.0], &[[0.070, 0.0], [0.066, 0.004]], 8, S::OIL);
    k.both(|k| {
        k.gut(&[(Vec3::new(w * 0.40, -0.13, 0.0), 0.064), (Vec3::new(w * 0.53, -0.26, 0.004), 0.061), (Vec3::new(w * 0.57, -0.46, -0.008), 0.052), (Vec3::new(w * 0.58, -0.68, -0.050), 0.046)], 6, m);
        // the collar, turned down; and the lapels
        k.gut(&[(Vec3::new(0.0, 0.028, 0.088), 0.026), (Vec3::new(0.070, 0.022, 0.050), 0.024), (Vec3::new(0.088, -0.022, -0.036), 0.021), (Vec3::new(0.030, -0.125, -0.112), 0.010)], 5, m);
    });
    k.beam([0.012, -0.12, -0.116], [0.030, -long + 0.02, -0.170 - b * 0.5], 0.012, 0.010, S::OIL);
    for i in 0..4 { let y = -0.20 - 0.115 * i as f32; k.lathe([-0.030, y, -0.114 - 0.010 * (i as f32 - 1.5).abs() * 0.0], [0.0, 0.0, -1.0], &[[0.014, -0.012], [0.014, 0.006]], 5, if n == 2 { S::BRASS } else { S::BONE }); }
}
/// The piece of bone that a coat hangs on.
fn wishbone(k: &mut Bench, bone: Stuff, i: usize) {
    k.gut(&[(Vec3::new(0.0, 0.05, 0.0), 0.008), (Vec3::new(0.030, 0.015, 0.0), 0.009), (Vec3::new(0.022, -0.035, 0.0), 0.010), (Vec3::new(0.0, -0.075, 0.0), 0.014)], 5, S::STEEL);
    k.gut(&[(Vec3::new(-0.215, -0.170, 0.0), 0.010), (Vec3::new(-0.12, -0.115, 0.004), 0.020), (Vec3::new(0.0, -0.080, 0.008), 0.026), (Vec3::new(0.12, -0.115, 0.004), 0.020), (Vec3::new(0.215, -0.170, 0.0), 0.010)], 6, bone);
    // the number it goes by, on a string
    k.tube([0.05, -0.10, 0.0], [0.05, -0.165, -0.13], 0.004, 4, S::IRON);
    k.cube_r([0.05, -0.200, -0.135], [0.10, 0.075, 0.010], [-8.0, 0.0, 3.0 * (i % 3) as f32], S::BRASS);
}
/// What lies in the pigeon-holes: other people's things.
fn stray(k: &mut Bench, at: P3, n: usize) {
    k.within(Affine3A::from_scale_rotation_translation(Vec3::splat(1.45), Quat::from_rotation_y(((n >> 5) % 7) as f32 * 0.12 - 0.36), at.into()), |k| match n % 9 {
        0 => { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.16, 0.0], [0.165, 0.012], [0.105, 0.02], [0.10, 0.10], [0.07, 0.125]], 9, cloth(FELT)); }
        1 => { k.cube([0.0, 0.10, 0.0], [0.28, 0.20, 0.10], S::HIDE); k.cube([0.0, 0.15, -0.056], [0.20, 0.09, 0.012], S::HIDE.lit(0.7)); }
        2 => { for i in 0..3 { k.cube_r([0.0, 0.03 + 0.05 * i as f32, 0.0], [0.30 - 0.02 * i as f32, 0.045, 0.22], [0.0, 6.0 * i as f32 - 5.0, 0.0], cloth([NAVY, LINEN, WINE][i])); } }
        3 => { for x in [-0.07f32, 0.07] { k.loft(&[([x, 0.0, -0.10], [0.05, 0.03], 2.4), ([x, 0.035, -0.02], [0.085, 0.06], 2.6), ([x, 0.05, 0.08], [0.075, 0.10], 2.6), ([x, 0.05, 0.12], [0.03, 0.06], 2.4)], [0.0, 0.0, 1.0], 7, S::HIDE.lit(0.6)); } }
        4 => { k.tube([0.0, 0.012, 0.0], [0.0, 0.10, 0.0], 0.055, 8, S::COPPER); k.tube([0.13, 0.0, 0.02], [0.13, 0.20, 0.02], 0.035, 7, S::GLASS); }
        5 => { k.cube([0.0, 0.03, 0.0], [0.24, 0.05, 0.17], S::ENAMEL_RED); k.cube([0.02, 0.075, 0.0], [0.20, 0.035, 0.15], S::HIDE); k.cube_r([-0.02, 0.11, 0.0], [0.17, 0.030, 0.13], [0.0, 14.0, 0.0], S::ENAMEL_GREEN); }
        6 => { k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.07, 0.0], [0.095, 0.05], [0.075, 0.12], [0.03, 0.15], [0.035, 0.18]], 8, S::ENAMEL); }
        7 => { k.gut(&[(Vec3::new(-0.13, 0.03, 0.0), 0.030), (Vec3::new(-0.05, 0.035, -0.04), 0.034), (Vec3::new(0.06, 0.03, 0.03), 0.030), (Vec3::new(0.15, 0.03, -0.02), 0.022)], 6, cloth(WINE)); }
        _ => { k.cube([0.0, 0.11, 0.02], [0.18, 0.22, 0.02], S::BRASS).draw(F::Front, |t, _| { let (a, b) = (t.w, t.h); t.rect(1, 1, a - 2, b - 2, [70, 62, 52, 255]); t.rect(a / 2 - 1, 2, 2, 2, [190, 176, 146, 255]); }); }
    });
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let brass = if black { S::STEEL } else { S::BRASS };
    let green = if black { S::PLATE_DARK.rust(0.08, 6.0) } else { S::ENAMEL_GREEN.rust(0.0, 5.0).run(0.55) };
    // ---- the wall behind it, ten holes wide and six high, and what is in them
    let (x0, x1, y0, y1, z) = (-3.28f32, 3.28f32, 0.16f32, 5.05f32, 2.34f32);
    k.cube([0.0, (y0 + y1) * 0.5, z + 0.30], [x1 - x0, y1 - y0, 0.06], S::PLATE_DARK.rust(0.02, 9.0).lit(0.62));
    let (cols, rows) = (10usize, 7usize);
    let (dx, dy) = ((x1 - x0) / cols as f32, (y1 - y0) / rows as f32);
    for i in 0..=cols { let x = x0 + dx * i as f32; k.cube([x, (y0 + y1) * 0.5, z + 0.06], [0.055, y1 - y0 + 0.05, 0.44], green); }
    for j in 0..=rows { let y = y0 + dy * j as f32; k.cube([0.0, y, z + 0.055], [x1 - x0 + 0.05, 0.05, 0.42], green); }
    for i in 0..cols { for j in 0..rows {
        // (what the crab's back hides nobody has to see; and some are empty, which is worse)
        let n = mix((i * 31 + j * 7 + s.variant as usize * 101) as u64);
        if n % 10 < 2 || (i == 4 || i == 5) && (2..6).contains(&j) || i > 6 && j < 3 { continue; }
        stray(k, [x0 + dx * (i as f32 + 0.5) + ((n >> 8) % 9) as f32 * 0.01 - 0.04, y0 + dy * j as f32 + 0.025, z + 0.02], (n >> 16) as usize);
        // a slip with a number on every edge
        k.cube([x0 + dx * (i as f32 + 0.5), y0 + dy * j as f32, z - 0.165], [0.16, 0.045, 0.010], if (n >> 24) % 5 == 0 { S::WARNING } else { S::SHELL });
    } }
    k.stand([0.0, 0.0, 2.45], [6.7, 0.16, 0.62], S::PLATE_DARK);
    // ---- the stage, and the only honest lamp on this floor
    k.lathe([STAGE[0], 0.0, STAGE[2]], [0.0, 1.0, 0.0], &[[1.00, 0.0], [1.00, 0.10], [0.92, 0.12], [0.92, 0.22], [0.86, 0.24], [0.86, 0.30]], 20, S::PLATE_DARK);
    k.part("stage", STAGE, |k| {
        k.lathe([0.0, -0.05, 0.0], [0.0, 1.0, 0.0], &[[0.80, 0.0], [0.83, 0.02], [0.82, 0.05]], 20, S::IRON).clad(F::Top, S::TREAD);
        k.ring([0.0, 0.005, 0.0], 9, 0.77, |k, _| k.bolt([0.0; 3], [0.0, 1.0, 0.0], 0.018, brass));
        // two soles painted on it, worn away where everybody stood
        for x in [-0.10f32, 0.10] { k.cube([x, 0.004, -0.02], [0.095, 0.006, 0.25], S::WARNING.rust(0.5, 3.0)); }
    });
    k.gear([STAGE[0], 0.275, STAGE[2]], [0.0, 1.0, 0.0], 0.90, 30, 0.040, 0.035, S::STEEL);
    k.tube([0.86, 0.05, -0.15], [0.86, 0.32, -0.15], 0.075, 7, S::IRON);
    // a drain, for whatever rolls that far
    k.lathe([0.52, 0.02, -2.05], [0.0, 1.0, 0.0], &[[0.16, 0.0], [0.16, 0.02], [0.12, 0.022]], 10, S::STEEL);
    k.sheet([0.42, 0.05, -1.95], [0.2, 0.0, 0.0], [0.0, 0.0, -0.2], S::GRATE);
    k.block([0.0, 0.0, STAGE[2]], [1.7, 0.36, 1.7]);
    // ---- the spine the crab goes up and down on, and its two rods
    k.spine(&[[0.0, 0.14, 1.86], [0.0, 1.2, 1.80], [0.0, 2.6, 1.86], [0.0, 4.0, 1.78], [0.0, 5.0, 1.52]], [0.0, 0.0, 1.0], 0.34, 0.24, bone);
    for x in [-0.20f32, 0.20] { k.tube([x, 0.14, 1.52], [x, 4.72, 1.52], 0.030, 7, S::ROD); for y in [0.4f32, 1.9, 3.4, 4.7] { k.beam([x, y, 1.52], [x * 0.5, y, 1.80], 0.05, 0.05, S::IRON); } }
    k.block([0.0, 0.0, 1.8], [0.7, 2.3, 0.7]);
    k.gut(&[(Vec3::new(0.0, 4.95, 1.56), 0.12), (Vec3::new(0.0, 5.16, 0.95), 0.09), (Vec3::new(0.0, 5.10, 0.25), 0.07), (Vec3::new(0.0, 4.88, -0.02), 0.05)], 7, bone);
    k.part("hood", [0.0, 4.84, -0.04], |k| {
        k.turned([0.0; 3], [16.0, 0.0, 0.0], |k| {
            k.lathe([0.0, 0.04, 0.0], [0.0, -1.0, 0.0], &[[0.045, 0.0], [0.09, 0.08], [0.27, 0.26], [0.30, 0.34]], 12, if black { S::BLACK_IRON } else { S::ENAMEL_GREEN });
            k.tube([0.0, -0.18, 0.0], [0.0, -0.27, 0.0], 0.20, 10, S::LAMP_AMBER.lit(1.25));
        });
        k.lamp([0.0, -0.44, -0.10], if black { [0.74, 0.86, 1.0] } else { [1.0, 0.86, 0.62] }, 4.4);
    });
    // and one on a stalk at the edge of the stage, that turns its face to whoever there is to be seen
    let foot = Vec3::new(1.36, 0.0, -1.92);
    k.lathe(foot.into(), [0.0, 1.0, 0.0], &[[0.22, 0.0], [0.20, 0.05], [0.07, 0.10], [0.05, 0.18]], 8, S::IRON);
    k.spine(&[[1.36, 0.15, -1.92], [1.46, 0.55, -1.88], [1.38, 1.00, -1.86]], [-1.0, 0.0, 0.6], 0.13, 0.085, bone);
    k.gut(&[(foot + Vec3::new(0.08, 0.10, 0.06), 0.012), (Vec3::new(1.56, 0.52, -1.82), 0.014), (Vec3::new(1.42, 0.97, -1.80), 0.012)], 4, S::HOSE);
    k.part("stare", STARE, |k| {
        let shade = if black { S::BLACK_IRON } else { S::ENAMEL_GREEN.rust(0.0, 5.0) };
        // (made standing on its head: its mouth looks along -z)
        k.within(Affine3A::from_translation(Vec3::Z * 0.13) * Affine3A::from_rotation_x(-FRAC_PI_2), |k| { k.vessel([0.0; 3], &[[0.035, 0.0], [0.08, 0.05], [0.11, 0.12], [0.18, 0.24], [0.215, 0.34]], 0.014, 10, shade, S::SHELL); });
        k.tube([0.0, 0.0, 0.0], [0.0, 0.0, -0.13], 0.075, 9, if black { S::LAMP_COLD } else { S::LAMP_AMBER.lit(1.35) });
        // two lids of tin, as on an eye that has been awake too long
        for y in [-1.0f32, 1.0] { k.within(Affine3A::from_translation(Vec3::new(0.0, y * 0.20, -0.20)) * Affine3A::from_rotation_x(y * 0.85), |k| { k.plate([0.0; 3], &[[-0.13, 0.0], [0.13, 0.0], [0.07, y * 0.10], [-0.07, y * 0.10]], 0.008, shade); }); }
        k.lamp([0.0, 0.0, -0.26], if black { [0.62, 0.80, 1.0] } else { [1.0, 0.82, 0.56] }, 3.6);
    });
    till(k, s, bone, brass, green);
    // (what things are carried by: nothing one sees. A hand follows it, and a thing lies on it)
    for n in CARRY { k.bone(n, [0.0; 3]); }
    k.bone("gaze", [0.0, 1.9, -2.6]);
    wheel(k, s, bone, green);
    crab(k, s, bone, brass);
    things(k, s, brass);
    dock::build(k, s);
}
/// What a hand carries: its own one each, and one for both.
const CARRY: [&str; 2] = ["carry.a", "carry.c"];

/// The counter at the end of the wire: a scale, two baskets, a bell to pull.
fn till(k: &mut Bench, s: &Spec, bone: Stuff, brass: Stuff, green: Stuff) {
    k.stand([TILL[0], 0.0, TILL[2] + 0.06], [1.46, 0.92, 0.66], green).panel(F::Sides, 0.10);
    k.stand([TILL[0], 0.92, TILL[2] + 0.05], [1.56, 0.06, 0.76], S::HIDE);
    k.block([TILL[0], 0.0, TILL[2]], [1.5, 1.0, 0.7]);
    // the scale: a pan, and a hand on a dial that nobody reads
    k.stand([PAN[0], 0.98, PAN[2] + 0.02], [0.16, 0.20, 0.14], S::IRON);
    k.part("pan", PAN, |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.03, 0.0], [0.13, 0.012], [0.155, 0.045]], 10, brass); k.tube([0.0, -0.06, 0.0], [0.0, 0.01, 0.0], 0.018, 6, S::STEEL); });
    k.beam([PAN[0], 1.05, PAN[2] + 0.10], [PAN[0], 1.46, PAN[2] + 0.19], 0.05, 0.04, S::IRON);
    let _ = k.dial("needle", [PAN[0], 1.56, PAN[2] + 0.15], [0.0, 0.12, -1.0], 0.15);
    // three wires up into the light, two of them with a basket
    let (a, b) = (Vec3::from(WIRE[0]), Vec3::from(WIRE[1]));
    for i in 0..3 { let o = Vec3::X * (0.18 * (i as f32 - 1.0)); k.tube((a + o - Vec3::new(0.02, 0.30, 0.08)).into(), (b + o).into(), 0.007, 4, S::STEEL); k.tube((a + o - Vec3::new(0.02, 0.32, 0.08)).into(), (a + o - Vec3::new(0.02, 0.22, 0.06)).into(), 0.035, 6, brass); }
    k.beam([WIRE[0][0] - 0.36, 0.98, 0.53], [WIRE[0][0] + 0.36, 0.98, 0.53], 0.07, 0.10, S::IRON);
    k.lathe([WIRE[1][0], WIRE[1][1] - 0.06, WIRE[1][2]], [0.0, 1.0, 0.0], &[[0.42, 0.0], [0.46, 0.05], [0.46, 0.10]], 12, S::IRON);
    k.part("above", [WIRE[1][0], WIRE[1][1] - 0.01, WIRE[1][2]], |k| { k.tube([0.0, 0.0, 0.0], [0.0, 0.04, 0.0], 0.40, 12, S::LAMP_AMBER.lit(1.3)); k.lamp([0.0, -0.5, 0.0], [1.0, 0.90, 0.72], 2.6); });
    for (i, n) in BASKET.into_iter().enumerate() {
        let x = BESIDE[i];
        k.part(n, [WIRE[0][0] + x, WIRE[0][1], WIRE[0][2]], |k| {
            k.tube([-0.05, 0.03, 0.0], [0.05, 0.03, 0.0], 0.030, 7, brass);
            k.beam([0.0, 0.03, 0.0], [0.0, -0.10, -0.02], 0.018, 0.018, brass);
            let net = Stuff { ramp: brass.ramp, ..S::NETTING }.weave(Weave::Links(3)).rust(0.05, 4.0);
            for q in 0..6 { let (u, v) = (q as f32 / 6.0 * TAU, (q + 1) as f32 / 6.0 * TAU); let p = |a: f32, r: f32, y: f32| Vec3::new(a.cos() * r, y, a.sin() * r); k.quad([p(u, 0.115, -0.10), p(u, 0.085, -0.27), p(v, 0.085, -0.27), p(v, 0.115, -0.10)], None, net); k.beam(p(u, 0.115, -0.10).into(), p(v, 0.115, -0.10).into(), 0.014, 0.014, brass); }
            k.tube([0.0, -0.275, 0.0], [0.0, -0.262, 0.0], 0.087, 6, S::HIDE);
            k.beam([-0.115, -0.10, 0.0], [0.115, -0.10, 0.0], 0.010, 0.010, brass);
        });
    }
    // the bell-pull: when it is pulled, whatever is in the basket is gone
    k.beam([-2.60, 0.98, 0.40], [-2.60, 1.74, 0.46], 0.04, 0.04, S::IRON);
    k.part("pull", [-2.60, 1.72, 0.38], |k| { k.beam([0.0, 0.0, 0.08], [0.0, 0.0, -0.10], 0.02, 0.02, brass); k.tube([0.0, 0.0, -0.09], [0.0, -0.30, -0.09], 0.007, 4, S::HIDE); k.lathe([0.0, -0.29, -0.09], [0.0, -1.0, 0.0], &[[0.012, 0.0], [0.028, 0.02], [0.022, 0.07]], 7, bone); });
    k.lathe([-2.60, 1.735, 0.46], [0.0, 1.0, 0.0], &[[0.075, 0.0], [0.055, 0.05], [0.0, 0.075]], 8, brass);
    // a spike with the lists of the day on it, and a lamp that somebody has given a shade of paper
    for i in 0..5 { k.cube_r([SPIKE[0], 0.992 + 0.006 * i as f32, SPIKE[2]], [0.17, 0.004, 0.13], [0.0, 23.0 * i as f32, 0.0], S::SHELL.lit(0.95 - 0.04 * i as f32)); }
    k.tube([SPIKE[0], 0.98, SPIKE[2]], [SPIKE[0], 1.14, SPIKE[2]], 0.005, 4, S::STEEL);
    if s.variant == 1 { k.lathe([-1.30, 0.98, 0.36], [0.0, 1.0, 0.0], &[[0.05, 0.0], [0.055, 0.02], [0.02, 0.03], [0.018, 0.10], [0.045, 0.14], [0.05, 0.20]], 8, S::GLASS); }
    k.socket("out.1", [WIRE[1][0], WIRE[1][1], WIRE[1][2]], [0.0, 1.0, 0.0]);
}

/// The wheel: an umbrella of ribs on a stalk, and what hangs from it. Its first place is empty.
fn wheel(k: &mut Bench, s: &Spec, bone: Stuff, green: Stuff) {
    k.lathe([WHEEL[0], 0.0, WHEEL[2]], [0.0, 1.0, 0.0], &[[0.36, 0.0], [0.34, 0.06], [0.10, 0.12], [0.075, 0.9], [0.11, 1.0], [0.07, 1.1], [0.06, 1.95]], 9, S::IRON);
    k.block([WHEEL[0], 0.0, WHEEL[2]], [1.9, 1.9, 1.9]);
    // what they go through at the back: a cupboard with straps before it. What goes in with somebody's things on it comes out without them
    k.moved([WHEEL[0], 0.0, WHEEL[2] + OUT + 0.02], |k| {
        k.stand([0.0, 0.10, 0.20], [1.30, 0.10, 0.44], S::PLATE_DARK);
        for x in [-0.62f32, 0.62] { k.stand([x, 0.10, 0.10], [0.05, 2.05, 0.46], green); }
        k.stand([0.0, 2.12, 0.06], [1.30, 0.07, 0.56], green).sign(F::Front, "", 1, 0);
        for i in 0..9 { let x = -0.54 + 0.135 * i as f32; k.sheet([x, 2.12, -0.17 + 0.012 * (i % 3) as f32], [0.125, 0.0, 0.0], [0.0, -1.72 - 0.05 * ((i * 5) % 4) as f32, 0.02], S::RUBBER); }
    });
    let w = k.bone("wheel", [WHEEL[0], HOOK, WHEEL[2]]);
    k.on(w, |k| {
        k.lathe([0.0, -0.06, 0.0], [0.0, 1.0, 0.0], &[[0.09, 0.0], [0.17, 0.05], [0.13, 0.13], [0.05, 0.20], [0.0, 0.24]], 9, bone);
        let n = 24;
        for i in 0..n { let q = |i: usize| { let a = i as f32 / n as f32 * TAU; [a.sin() * OUT, 0.0, -a.cos() * OUT] }; k.beam(q(i), q(i + 1), 0.035, 0.05, S::STEEL); }
        for i in 0..PLACES {
            let deg = i as f32 * 360.0 / PLACES as f32 + FIRST;
            k.within(Affine3A::from_rotation_y(deg.to_radians()), |k| {
                // (made looking along -z: outwards)
                k.gut(&[(Vec3::new(0.0, 0.06, -0.10), 0.036), (Vec3::new(0.0, 0.13, -0.42), 0.026), (Vec3::new(0.0, 0.10, -0.80), 0.020), (Vec3::new(0.0, 0.02, -OUT), 0.016)], 6, bone);
                k.part(HANG[i], [0.0, -0.05, -OUT], |k| {
                    wishbone(k, bone, i);
                    if i == 0 { return; }
                    let v = s.variant as usize;
                    let m = [S::HIDE.lit(0.75), cloth(CHARCOAL), cloth(NAVY), cloth(CAMEL), cloth(CHARCOAL), cloth(MOSS), cloth(WINE), cloth(CHARCOAL), cloth(NAVY), cloth(MOSS)][(i * 7 + v * 3) % 10];
                    // (one place has only an apron on it)
                    if i == 4 + v { k.moved([0.0, -0.16, -0.02], |k| pinafore(k)); } else { k.moved([0.0, -0.13, 0.0], |k| coat(k, m, i + v)); }
                });
            });
        }
    });
}
/// An apron, by the middle of its band.
fn pinafore(k: &mut Bench) {
    let m = cloth(LINEN);
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let w = -0.34;
    k.both(|k| { k.gut(&[(p(0.0, 0.0, 0.03), 0.008), (p(0.055, -0.03, 0.01), 0.008), (p(0.085, -0.15, 0.0), 0.007)], 4, m); });
    k.quad([p(-0.095, -0.15, 0.0), p(-0.115, w, 0.0), p(0.115, w, 0.0), p(0.095, -0.15, 0.0)], None, m.lit(0.94));
    for (a, b, c, d) in [(-0.15f32, -0.05f32, -0.21f32, -0.08f32), (-0.05, 0.05, -0.08, 0.07), (0.05, 0.15, 0.07, 0.21)] { let z = -0.02 - 0.05 * (1.0 - (c + d).abs() * 2.0); k.quad([p(a, w, 0.0), p(c, w - 0.58, z), p(d, w - 0.58, z), p(b, w, 0.0)], None, m); }
    k.beam([-0.17, w, 0.0], [0.17, w, 0.0], 0.012, 0.05, m);
    k.both(|k| { k.gut(&[(p(0.17, w, 0.0), 0.010), (p(0.23, w - 0.12, 0.03), 0.008), (p(0.22, w - 0.34, 0.02), 0.007)], 4, m); });
}

/// What does the work: a shell, two eyes on stalks, something busy about the mouth, and four arms. Two of them end in hands.
fn crab(k: &mut Bench, s: &Spec, bone: Stuff, brass: Stuff) {
    let c = k.bone("crab", CRAB);
    k.on(c, |k| {
        let under = if s.house == 1 { S::HOSE } else { S::SINEW };
        // (lacquer, as deep as a piano; and its ribs are drawn on it in steel)
        let black = s.house == 1;
        let shell = if black { Stuff::new([0x0A0C11, 0x141922, 0x202935, 0x344252, 0x56697C, 0xA6BCD0], Weave::Cast).polish(1.0).run(0.0).edge(0.95).grain(0.25) } else { [S::ENAMEL_RED.rust(0.05, 4.0).lit(1.1), S::ENAMEL_RED.rust(0.05, 4.0).lit(0.8), S::BONE][s.variant as usize % 3] };
        k.turned([0.0; 3], [-30.0, 0.0, 0.0], |k| {
            k.loft(&[([0.0, -0.20, 0.06], [0.60, 0.36], 2.4), ([0.0, -0.10, 0.0], [1.50, 0.78], 2.5), ([0.0, 0.0, 0.0], [1.86, 1.00], 2.7)], [0.0, 1.0, 0.0], 16, bone);
            k.loft(&[([0.0, 0.0, 0.0], [1.90, 1.03], 2.7), ([0.0, 0.13, 0.02], [1.72, 0.90], 2.6), ([0.0, 0.29, 0.07], [1.22, 0.62], 2.4), ([0.0, 0.39, 0.10], [0.50, 0.26], 2.2)], [0.0, 1.0, 0.0], 16, shell);
            // ribs under it that show, and the marks of old repairs
            for i in 0..7 { let x = (i as f32 - 3.0) * 0.23; k.gut(&[(Vec3::new(x * 1.18, 0.05, -0.47 + x * x * 0.34), 0.026), (Vec3::new(x * 0.98, 0.21, -0.29 + x * x * 0.14), 0.034), (Vec3::new(x * 0.45, 0.385, 0.03), 0.014)], 5, if black { S::STEEL.rust(0.10, 6.0).polish(1.0) } else { shell.lit(0.70) }); }
            for (x, z) in [(-0.50f32, -0.16f32), (-0.42, -0.20), (0.33, -0.26)] { k.bolt([x, 0.24, z], [x * 0.4, 1.0, -0.6], 0.030, brass); }
            // its rim has thorns; two of them have been filed down and have buttons on them
            for i in 0..13 { let a = (i as f32 - 6.0) * 15.5; let (sn, cs) = a.to_radians().sin_cos(); let f = Vec3::new(sn * 0.90, 0.01, -cs * 0.48); let o = Vec3::new(sn, 0.16, -cs * 0.8); if i == 4 || i == 9 { k.lathe(f.into(), o.into(), &[[0.034, 0.0], [0.034, 0.05], [0.055, 0.055], [0.055, 0.075]], 6, brass); } else { k.cone(f.into(), (f + o * (0.14 + 0.05 * (i % 3) as f32)).into(), 0.055, 0.004, 5, if black { S::STEEL } else { bone }); } }
        });
        // what holds it on the rods, and four legs that have nothing to do but hold on
        let back = 1.52 - CRAB[2];
        k.cube([0.0, 0.06, back - 0.10], [0.56, 0.24, 0.20], S::BLACK_IRON);
        k.gut(&[(Vec3::new(0.0, 0.10, 0.18), 0.17), (Vec3::new(0.0, 0.16, back * 0.62), 0.12), (Vec3::new(0.0, 0.06, back - 0.06), 0.15)], 8, under);
        for x in [-0.20f32, 0.20] { k.tube([x, -0.08, back], [x, 0.20, back], 0.055, 7, S::IRON); }
        k.both(|k| for (y, z) in [(0.16f32, 0.26f32), (0.02, 0.34)] { k.gut(&[(Vec3::new(0.58, y, z), 0.044), (Vec3::new(0.86, y + 0.26, z + 0.24), 0.034), (Vec3::new(0.52, y + 0.02, back + 0.06), 0.024), (Vec3::new(0.24, y - 0.12, back + 0.10), 0.008)], 5, bone); });
        k.gut(&[(Vec3::new(-0.16, -0.20, -0.10), 0.05), (Vec3::new(0.0, -0.28, 0.06), 0.09), (Vec3::new(0.12, -0.20, 0.24), 0.05)], 6, under);
        // ---- eyes
        for (i, x) in [-0.15f32, 0.15].into_iter().enumerate() {
            k.part(STALK[i], [x * 1.5, -0.12, -0.44], |k| {
                k.gut(&[(Vec3::ZERO, 0.030), (Vec3::new(x * 0.25, 0.10, -0.05), 0.022), (Vec3::new(x * 0.4, 0.20, -0.07), 0.026)], 6, under);
                k.lathe([x * 0.4, 0.24, -0.02], [0.0, 0.0, -1.0], &[[0.02, -0.05], [0.070, -0.01], [0.078, 0.05], [0.062, 0.085]], 9, bone);
                k.tube([x * 0.4, 0.24, -0.09], [x * 0.4, 0.24, -0.125], 0.050, 8, if s.house == 1 { S::LAMP_RED } else { S::LAMP_AMBER });
                k.lamp([x * 0.4, 0.23, -0.20], if s.house == 1 { [1.0, 0.22, 0.12] } else { [1.0, 0.70, 0.30] }, 0.9);
            });
        }
        // ---- and what it has round its mouth is never still: it sorts pins
        for (i, n) in PALP.into_iter().enumerate() {
            let x = -0.12 + 0.080 * i as f32;
            k.part(n, [x, -0.32, -0.30], |k| { k.gut(&[(Vec3::ZERO, 0.017), (Vec3::new(-x * 0.2, -0.07, -0.05), 0.015), (Vec3::new(-x * 0.7, -0.14, -0.02), 0.011), (Vec3::new(-x * 0.9, -0.17, 0.02), 0.003)], 5, bone); });
        }
        for i in 0..4 { k.tube([-0.06 + 0.04 * i as f32, -0.26, -0.18], [-0.055 + 0.037 * i as f32, -0.44, -0.29], 0.004, 4, S::STEEL); }
        // where its hands are when they have nothing to do
        for (n, at, deg) in [(REST[0], [0.78f32, -0.78f32, -0.44f32], [18.0f32, 0.0f32, 16.0f32]), (REST[1], [-0.78, -0.78, -0.44], [18.0, 0.0, -16.0]), (REST[2], [0.40, 0.42, -0.66], [38.0, 0.0, 0.0]), (REST[3], [-0.40, 0.42, -0.66], [38.0, 0.0, 0.0])] { k.bone_r(n, at, deg); }
        k.bare = true;
        let size = Size { upper: 1.14, fore: 1.08, heft: 0.135 };
        k.arm("a", [0.78, -0.08, -0.04], [0.0, 0.0, -90.0], size, Look::Bone, Tool::Hand(0.25));
        k.arm("c", [-0.78, -0.08, -0.04], [0.0, 0.0, 90.0], size, Look::Bone, Tool::Hand(0.25));
        let thin = Size { upper: 1.24, fore: 1.18, heft: 0.100 };
        k.arm("b", [0.36, 0.26, 0.02], [-32.0, 0.0, 0.0], thin, Look::Insect, Tool::Brush(0.17));
        k.arm("d", [-0.36, 0.26, 0.02], [-32.0, 0.0, 0.0], thin, Look::Insect, Tool::Shears(0.22));
        k.bare = false;
    });
    // its own weight on a chain, that goes down as it goes up
    k.part("weight", [0.42, 2.4, 1.98], |k| { k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.075, 0.0], [0.10, 0.04], [0.10, 0.30], [0.04, 0.36]], 8, S::IRON); });
    let w = k.bones.iter().position(|b| b.name == "weight").expect("it has just been made") as Id;
    k.strand("chain", (0, [0.42, 4.86, 1.90], [0.0, -1.0, 0.0]), (w, [0.0, 0.36, 0.0], [0.0, 1.0, 0.0]), 2.1, 7, 0.012, 4, false, [0.0, 0.1, 0.003], S::STEEL);
    k.beam([0.0, 4.86, 1.62], [0.46, 4.86, 1.90], 0.06, 0.07, S::IRON);
}
const REST: [&str; 4] = ["rest.a", "rest.c", "rest.b", "rest.d"];
const ARM: [&str; 4] = ["a", "c", "b", "d"];

/// Where they are as long as nobody wants them (and nobody sees them there): above the floor.
const KEPT: P3 = [0.0, 1.30, 0.0];
/// Everything that may be taken from somebody, each about the place it is held by. None of it is there until it is taken.
fn things(k: &mut Bench, s: &Spec, brass: Stuff) {
    let v = s.variant as usize;
    // by its strap
    k.part(ITEM[BAG], KEPT, |k| {
        let m = S::HIDE.lit(1.05);
        k.gut(&[(Vec3::new(-0.13, -0.42, 0.0), 0.010), (Vec3::new(-0.10, -0.14, 0.0), 0.011), (Vec3::new(0.0, 0.0, 0.0), 0.012), (Vec3::new(0.10, -0.14, 0.0), 0.011), (Vec3::new(0.13, -0.42, 0.0), 0.010)], 5, m);
        k.cube([0.0, -0.51, 0.0], [0.30, 0.21, 0.10], m);
        k.cube([0.0, -0.455, -0.056], [0.31, 0.12, 0.016], m.lit(0.8));
        k.cube([0.0, -0.515, -0.066], [0.035, 0.030, 0.012], brass);
    });
    // by its upper edge
    k.part(ITEM[PAPER], KEPT, |k| {
        k.sheet([-0.085, 0.01, 0.0], [0.17, 0.0, 0.0], [0.0, -0.13, 0.012], S::SHELL).draw(F::Skin, |t, d| { for v in (1..t.h).step_by(2) { for u in 1..t.w - 1 { if d.chance(0.6) { t.put(u, v, [96, 84, 92, 255]); } } } });
        k.sheet([-0.085, -0.12, 0.012], [0.17, 0.0, 0.0], [0.0, -0.13, -0.012], S::SHELL.lit(0.93)).draw(F::Skin, |t, d| { for v in (0..t.h - 1).step_by(2) { for u in 1..t.w / 2 + 1 { if d.chance(0.6) { t.put(u, v, [96, 84, 92, 255]); } } } });
    });
    // by its crown
    k.part(ITEM[HAT], KEPT, |k| {
        let m = cloth([FELT, NAVY, MOSS][v % 3]);
        k.lathe([0.0, -0.150, 0.0], [0.0, 1.0, 0.0], &[[0.215, 0.012], [0.220, 0.0], [0.135, 0.004], [0.140, 0.020], [0.132, 0.11], [0.100, 0.145], [0.03, 0.135]], 12, m);
        k.tube([0.0, -0.137, 0.0], [0.0, -0.105, 0.0], 0.1425, 12, cloth(WINE));
    });
    // by the back of its collar
    k.part(ITEM[COAT], KEPT, |k| coat(k, cloth([CAMEL, CHARCOAL, NAVY][v % 3]), 2));
    k.part(ITEM[APRON], KEPT, pinafore);
    // by the laces, both together
    k.part(ITEM[SHOES], KEPT, |k| for x in [-0.055f32, 0.055] {
        k.gut(&[(Vec3::ZERO, 0.004), (Vec3::new(x * 0.6, -0.09, 0.0), 0.004), (Vec3::new(x, -0.17, -0.01), 0.005)], 4, S::RUBBER);
        k.moved([x, -0.285, 0.0], |k| { k.loft(&[([0.0, 0.0, -0.135], [0.05, 0.03], 2.4), ([0.0, 0.018, -0.07], [0.088, 0.065], 2.7), ([0.0, 0.045, 0.03], [0.080, 0.115], 2.7), ([0.0, 0.050, 0.085], [0.066, 0.125], 2.6)], [0.0, 0.0, 1.0], 8, S::HIDE.lit(0.55).polish(0.5)); k.cube([0.0, -0.030, -0.02], [0.080, 0.018, 0.21], S::OIL); });
    });
    // by the bridge
    k.part(ITEM[SPECS], KEPT, |k| {
        for x in [-0.047f32, 0.047] { let ring: Vec<(Vec3, f32)> = (0..=8).map(|i| { let a = i as f32 / 8.0 * TAU; (Vec3::new(x + a.cos() * 0.038, a.sin() * 0.036, 0.0), 0.0055) }).collect(); k.gut(&ring, 4, brass); k.tube([x * 1.8, 0.004, 0.0], [x * 1.95, 0.006, 0.13], 0.004, 4, brass); }
        k.tube([-0.012, 0.006, 0.0], [0.012, 0.006, 0.0], 0.005, 4, brass);
    });
    // ---- and what else may be wanted: the apron folded, something small, the sack, the coat in two halves, a number on a string
    k.part(MORE[0], KEPT, |k| { let m = cloth(LINEN); k.cube([0.0, -0.045, 0.0], [0.24, 0.045, 0.19], m); k.cube([0.004, -0.010, 0.003], [0.225, 0.028, 0.18], m.lit(0.95)); k.cube([0.0, -0.026, -0.094], [0.23, 0.006, 0.006], S::HIDE); });
    k.part(MORE[1], KEPT, |k| { let ring: Vec<(Vec3, f32)> = (0..=7).map(|i| { let a = i as f32 / 7.0 * TAU; (Vec3::new(a.cos() * 0.022, -0.02 + a.sin() * 0.022, 0.0), 0.005) }).collect(); k.gut(&ring, 4, brass); k.tube([0.0, -0.042, 0.0], [0.0, -0.115, 0.0], 0.006, 5, brass); k.cube([0.014, -0.100, 0.0], [0.024, 0.024, 0.007], brass); });
    k.part(MORE[2], KEPT, |k| { k.loft(&[([0.0, 0.03, 0.0], [0.15, 0.12], 2.2), ([0.0, -0.03, 0.0], [0.07, 0.07], 2.2), ([0.0, -0.13, 0.0], [0.30, 0.26], 2.3), ([0.0, -0.30, 0.01], [0.40, 0.34], 2.4), ([0.0, -0.46, 0.0], [0.30, 0.27], 2.6)], [0.0, 1.0, 0.0], 10, S::WEBBING.into(S::HIDE.ramp, 0.55, 8.0).weave(Weave::Cast)); k.tube([0.0, -0.045, 0.0], [0.0, -0.015, 0.0], 0.042, 7, S::HIDE); });
    // (each half as it hung on the whole one, from the back of the collar; and one sees what it was lined with)
    for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.part(MORE[3 + i], KEPT, |k| {
            let m = cloth([CAMEL, CHARCOAL, NAVY][v % 3]);
            let p = |a: f32, b: f32, c: f32| Vec3::new(x * a, b, c);
            let (q, r) = ([p(0.0, -0.02, -0.105), p(0.0, -1.08, -0.185), p(0.30, -1.08, -0.150), p(0.235, -0.34, -0.108), p(0.225, -0.09, -0.080)], [p(0.0, 0.02, 0.095), p(0.0, -1.08, 0.170), p(0.30, -1.08, 0.130), p(0.235, -0.34, 0.095), p(0.225, -0.08, 0.075)]);
            let face = |k: &mut Bench, v: [Vec3; 4], m: Stuff| k.quad(v, None, m);
            face(k, [q[0], q[1], q[2], q[3]], m);
            face(k, [q[0], q[3], q[4], q[4]], m);
            face(k, [r[0], r[1], r[2], r[3]], m.lit(0.85));
            face(k, [r[0], r[3], r[4], r[4]], m.lit(0.85));
            face(k, [q[2], r[2], r[3], q[3]], m.lit(0.9));
            face(k, [q[3], r[3], r[4], q[4]], m.lit(0.9));
            face(k, [q[0], r[0], r[4], q[4]], m.lit(1.05));
            face(k, [q[0] + p(0.012, -0.03, 0.01), q[1] + p(0.012, 0.0, 0.01), r[1] + p(0.012, 0.0, -0.01), r[0] + p(0.012, -0.03, -0.01)], cloth(WINE).lit(1.35).polish(0.4));
            k.gut(&[(p(0.200, -0.13, 0.0), 0.064), (p(0.265, -0.26, 0.004), 0.061), (p(0.285, -0.46, -0.008), 0.052), (p(0.290, -0.68, -0.050), 0.046)], 6, m);
            k.gut(&[(p(0.0, 0.028, 0.088), 0.026), (p(0.070, 0.022, 0.050), 0.024), (p(0.088, -0.022, -0.036), 0.021), (p(0.030, -0.125, -0.112), 0.010)], 5, m);
        });
    }
    k.part(MORE[5], KEPT, |k| { let ring: Vec<(Vec3, f32)> = (0..=8).map(|i| { let a = i as f32 / 8.0 * TAU; (Vec3::new(a.cos() * 0.044, 0.02, a.sin() * 0.044), 0.0045) }).collect(); k.gut(&ring, 4, S::HIDE); k.tube([0.0, 0.02, -0.044], [0.0, -0.04, -0.062], 0.004, 4, S::HIDE); k.cube_r([0.0, -0.075, -0.066], [0.095, 0.070, 0.010], [-10.0, 0.0, 0.0], brass); });
    for n in COIN { k.part(n, [0.0; 3], |k| { k.tube([0.0, -0.0035, 0.0], [0.0, 0.0035, 0.0], 0.020, 8, brass); }); }
}

// ------------------------------------------------------------------------------------------------ what it does by itself

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let seed = n.seed as u64;
    let c = n.clock;
    let own = idle(n);
    let near = since(n.clocks.near, 0.9, 1.6) * own;
    let eyes = n.eyes.unwrap_or(Vec3::new(0.4, 1.62, -4.4));
    for b in ITEM.into_iter().chain(MORE).chain(COIN) { p.grow[rig.bone(b) as usize] = Vec3::splat(GONE); }
    // ---- the wheel goes on a place, thinks better of it, goes back one
    let step = |k: f32| [0.0f32, 1.0, 1.0, 2.0, 1.0, 0.0, -1.0, 0.0][(mix(k as i64 as u64 ^ seed << 9) % 8) as usize];
    let x = c / 11.0 + seed as f32 * 0.37;
    let (k, u) = (x.floor(), x.fract());
    let turned = (step(k) + (step(k + 1.0) - step(k)) * Ease::Soft.at(((u - 0.80) / 0.20).clamp(0.0, 1.0))) * 36.0 * own * (1.0 - near) * n.rate;
    // (somebody has come: the empty hanger is turned to the front, to stand where they can see that nobody hangs on it)
    let wheel = turned + near * (-FIRST + 12.0);
    p.turn(rig.bone("wheel"), Vec3::Y, wheel);
    let sway = ((u - 0.80) / 0.20).clamp(0.0, 1.0);
    for (i, h) in HANG.into_iter().enumerate() {
        let b = rig.bone(h);
        let w = i as u64 * 17 ^ seed;
        p.turn(b, Vec3::X, 1.6 * stir(c * 0.35, w) + 7.0 * (sway * TAU).sin() * (step(k + 1.0) - step(k)).abs().min(1.0) * own);
        p.turn(b, Vec3::Z, 1.8 * stir(c * 0.3, w ^ 3));
        if i == 0 { let u = ((n.clocks.near.max(0.0) - 0.9).max(0.0) / 2.6).fract() * 2.6 - 0.25; if u > 0.0 { p.turn(b, Vec3::Z, 15.0 * near * (u * 6.0).sin() * (-1.4 * u).exp()); } }
        // and all the others turn round on their hooks, buttoned up over nobody, and look at whoever it is
        let a = (i as f32 * 36.0 + FIRST + wheel).to_radians();
        let at = Vec3::from(WHEEL) + Vec3::new(-a.sin() * OUT, HOOK, -a.cos() * OUT);
        let d = eyes - at;
        let want = (-d.x).atan2(-d.z).to_degrees() - (i as f32 * 36.0 + FIRST + wheel);
        let want = want - 360.0 * (want / 360.0).round();
        let late = (near * 1.5 - 0.05 * i as f32).clamp(0.0, 1.0);
        p.turn(b, Vec3::Y, 5.0 * stir(c * 0.22, w ^ 5) * (1.0 - late) + want * late * late * (3.0 - 2.0 * late));
    }
    // ---- the crab breathes on its rods, and goes up a little and down a little to look for something
    let y = 0.16 * stir(c * 0.10, seed ^ 21) * own - 0.42 * near + 0.012 * (c * 1.1).sin();
    p.slide(rig.bone("crab"), Vec3::Y * y);
    p.slide(rig.bone("weight"), Vec3::NEG_Y * y * 0.8);
    p.turn(rig.bone("crab"), Vec3::Z, 2.2 * stir(c * 0.17, seed ^ 22) * own);
    p.turn(rig.bone("crab"), Vec3::X, 9.0 * near + 1.0 * (c * 0.55).sin());
    for (i, b) in PALP.into_iter().enumerate() { p.turn(rig.bone(b), Vec3::X, 13.0 * (c * (5.0 + 0.7 * i as f32) + i as f32 * 1.9).sin() * n.rate * (0.45 + 0.55 * (stir(c * 0.4, seed ^ 23) * 0.5 + 0.5))); }
    let from = Vec3::from(CRAB) + Vec3::Y * (y + 0.3);
    for (i, b) in STALK.into_iter().enumerate() {
        let b = rig.bone(b);
        let d = eyes - from;
        let (yaw, nod) = ((-d.x).atan2(-d.z).to_degrees(), d.y.atan2(d.x.hypot(d.z)).to_degrees());
        let w = seed ^ (31 + i as u64);
        p.turn(b, Vec3::X, nod.clamp(-40.0, 30.0) * near + (24.0 * stir(c * 0.31, w) - 14.0) * (1.0 - near));
        p.turn(b, Vec3::Y, yaw.clamp(-70.0, 70.0) * near + 34.0 * stir(c * 0.24, w ^ 6) * (1.0 - near));
    }
    p.turn(rig.bone("hood"), Vec3::X, 2.0 * stir(c * 0.23, seed ^ 41));
    // the lamp on its stalk looks at the empty stage; at the wheel; and round, at whoever comes
    let stare = rig.bone("stare");
    let w = (stir(c * 0.09, seed ^ 43) * 1.6).clamp(-1.0, 1.0);
    let at = Vec3::new(0.0, 1.25, -0.75).lerp(if w > 0.0 { Vec3::new(1.8, 1.7, 0.4) } else { Vec3::new(-1.6, 1.3, 0.3) }, w.abs() * own * (1.0 - near));
    let look = |at: Vec3| { let d = at - Vec3::from(STARE); Quat::from_rotation_y((-d.x).atan2(-d.z)) * Quat::from_rotation_x(d.y.atan2(d.x.hypot(d.z))) };
    p.turn[stare as usize] = look(at).slerp(look(eyes), near * 0.92) * Quat::from_rotation_z((5.0 * stir(c * 0.31, seed ^ 44)).to_radians());
    p.turn(rig.bone("needle"), Vec3::Z, 104.0 + 3.0 * stir(c * 0.8, seed ^ 42));
    // ---- its hands: a button goes from the one to the other; a cloth is folded that is not there; the shears try the air
    for i in 0..4 {
        let (r, arm) = (rig.bone(REST[i]), rig.arm(ARM[i]));
        let w = |s: u64, f: f32| stir(c * f, seed ^ s ^ (i as u64) << 8);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        // (every so often the two of them come together before its mouth)
        let meet = (stir(c * 0.13, seed ^ 51) * 2.2 - 0.6).clamp(0.0, 1.0) * own * (1.0 - near);
        let small = if i < 2 { Vec3::new(-0.42 * side * meet, 0.34 * meet + 0.05 * (c * 1.7 + i as f32 * 3.1).sin() * meet, 0.14 * meet) } else { Vec3::ZERO };
        p.slide(r, (small + Vec3::new(w(1, 0.23), w(2, 0.27), w(3, 0.21)) * Vec3::new(0.10, 0.11, 0.09)) * own);
        p.turn(r, Vec3::Y, 20.0 * w(4, 0.3) * own);
        let s = Spot::On(r, Vec3::ZERO);
        let way = Way::With(r, Vec3::NEG_Y);
        let snap = if i == 3 { (stir(c * 1.1, seed ^ 61) * 5.0 - 2.6).clamp(0.0, 1.0) } else { 0.0 };
        let open = [0.45 + 0.5 * w(7, 0.6), 0.45 + 0.5 * w(7, 0.6), 0.2, 0.15 + 0.85 * snap][i];
        let mut q = Reach { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: 25.0 * w(6, 0.3) * own, open: open.clamp(0.0, 1.0), shake: Vec3::ZERO };
        if i < 2 && near > 0.0 {
            // ---- one long arm comes out over the stage, and the open hand asks for what you have on your head: give it here. The other taps the empty hanger
            let t = (n.clocks.near.max(0.0) - 0.9).max(0.0);
            let hers = i == 1;
            let a = (FIRST + wheel).to_radians();
            let peg = Vec3::from(WHEEL) + Vec3::new(-a.sin() * OUT, HOOK - 0.16, -a.cos() * OUT);
            let to = if hers { eyes + Vec3::Y * 0.16 } else { peg };
            let tap = if hers { 0.0 } else { (1.0 - ((t / 2.6).fract() * 9.0 - 1.0).abs()).clamp(0.0, 1.0) };
            let tip = if hers { Vec3::new(-0.34 + 0.10 * (c * 0.7).sin(), 1.70 + 0.05 * (c * 0.9).sin(), -1.36) } else { peg + Vec3::new(-0.20 + 0.15 * tap, 0.02, -0.22 + 0.15 * tap) };
            q.to = Spot::At(tip);
            q.mix = near;
            q.way = (way, Way::To(Spot::At(to)), near);
            // (its fingers shut one after another, and open again)
            q.open = if hers { 0.5 + 0.5 * (t * 2.4).cos() } else { 0.10 };
        }
        p.reach[arm] = Some(q);
    }
    p.lamp[1] = 0.9 + 0.1 * stir(c * 3.0, seed ^ 71);
    dock::habit(rig, p, n);
}

// ------------------------------------------------------------------------------------------------ what it does with them

/// Its four hands, in the order of [`ARM`].
const A: usize = 0;
const C: usize = 1;
const B: usize = 2;
const D: usize = 3;

/// Everything one has to know while a score is written.
struct Valet<'a> {
    rig: &'a Rig,
    j: &'a Job,
    d: dock::Dock,
    m: Hands,
    /// how large they are, 1 for 1.65 m; where their seat is while they stand there; how far they have been turned about, in degrees
    big: f32,
    seat: Vec3,
    round: f32,
    hands: [Hand; 4],
    carry: [Id; 2],
    /// how far the wheel has gone round, and which basket is down
    wheel: f32,
    basket: usize,
    down: [f32; 2],
    /// what they have with them, a bit each
    has: u32,
    /// this one is not sent up: an empty hanger is dressed in all of it, as it was worn
    dresses: bool,
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let big = (j.tall / 1.65).clamp(0.6, 1.6);
    let worn = s.dice.range(0.05, 0.4);
    let m = Hands::new(j.cruel, worn, 1.42 - 0.42 * j.cruel);
    let hands = ARM.map(|n| s.hand(rig.arm(n)));
    let seat = Vec3::new(0.0, STAGE[1] + 0.012 + 0.772 * big, STAGE[2]);
    // (of what one may have with one, most have about half)
    let mut has = j.many & 127;
    if has == 0 { let mut d = Dice::new(mix(j.seed ^ 0x0C0A7)); for (i, p) in [0.55, 0.6, 0.65, 0.85, 0.5, 0.6, 0.35].into_iter().enumerate() { if d.chance(p) { has |= 1 << i; } } if has == 0 { has = 1 << COAT; } }
    if j.has & 0b110000 != 0b110000 { has &= !(1 << SHOES); }
    if j.has & 1 == 0 { has &= !(1 << HAT | 1 << SPECS); }
    let dresses = s.dice.chance(0.35 + 0.4 * j.cruel);
    let mut v = Valet { rig, j, d: dock::Dock::of(rig), m, big, seat, round: 0.0, hands, carry: CARRY.map(|n| rig.bone(n)), wheel: 0.0, basket: 0, down: [0.0; 2], has, dresses };
    v.begins(&mut s);
    match j.option {
        1 => v.sack(&mut s),
        2 => v.search(&mut s),
        3 => v.keep(&mut s),
        4 => v.back(&mut s),
        _ => v.list(&mut s),
    }
    s.done()
}

impl Valet<'_> {
    fn begins(&mut self, s: &mut Score) {
        for i in 0..4 {
            let r = self.rig.bone(REST[i]);
            s.rests(self.rig.arm(ARM[i]), Spot::On(r, Vec3::ZERO), Way::With(r, Vec3::NEG_Y));
        }
        for n in ITEM.into_iter().chain(MORE).chain(COIN) { let b = self.rig.bone(n); s.mine(b); s.shown(b, 0.0, 0.0, false); }
        // (what is carried nods first, then leans, then turns)
        for b in self.carry { for d in [Dof::RX, Dof::RZ, Dof::RY] { s.set(b, d, 0.0); } }
        s.mine(self.rig.bone("needle"));
        s.set(self.rig.bone("needle"), Dof::RZ, 104.0);
    }

    // ---------------------------------------------------------------- what it can do

    /// A place on them, measured from their seat for somebody of 1.65 m, as they stand just now.
    fn on(&self, v: [f32; 3]) -> Vec3 {
        self.seat + Quat::from_rotation_y(self.round.to_radians()) * (Vec3::from(v) * self.big)
    }
    fn says(&self, s: &mut Score, t: f32, about: &'static str) {
        s.say(t, Voice::Staff, about);
    }
    fn answers(&self, s: &mut Score, t: f32, about: &'static str) {
        if self.j.awake && self.j.has & 1 != 0 { s.say(t, Voice::Victim, about); }
    }
    fn part(&self, n: &str) -> Id {
        self.rig.bone(n)
    }
    /// The crab goes to such a height on its rods, and its weight goes the other way.
    fn climbs(&self, s: &mut Score, t: f32, secs: f32, y: f32) {
        let (c, w) = (self.part("crab"), self.part("weight"));
        let e = *s.dice.clone().pick(&[Ease::Oil, Ease::Soft, Ease::Stalk]);
        s.go(c, Dof::Y, t, secs, y - CRAB[1], e);
        s.go(w, Dof::Y, t, secs, (CRAB[1] - y) * 0.8, e);
        s.hum(t, secs, "arm.on.mill.chainrun", Spot::On(c, Vec3::ZERO), 0.3, 1.2);
    }
    /// It leans over them, or to one side.
    fn leans_over(&self, s: &mut Score, t: f32, secs: f32, over: f32, side: f32) {
        let c = self.part("crab");
        s.go(c, Dof::RX, t, secs, over, Ease::Soft);
        s.go(c, Dof::RZ, t, secs, side, Ease::Soft);
    }
    /// Its two eyes go to something and stay on it.
    fn looks(&self, s: &mut Score, t: f32, at: Spot) {
        for (i, b) in STALK.into_iter().enumerate() { s.heeds(self.part(b), t + 0.07 * i as f32, 0.25, Some(at), 80.0, 0.0); }
    }
    /// What a hand carries is put somewhere at once, for nobody has hold of it yet.
    fn put(&self, s: &mut Score, h: usize, t: f32, at: Vec3, rot: P3) {
        for (d, v) in [(Dof::X, at.x), (Dof::Y, at.y), (Dof::Z, at.z), (Dof::RX, rot[0]), (Dof::RZ, rot[2]), (Dof::RY, rot[1])] { s.go(self.carry[h], d, t, 0.004, v, Ease::Line); }
    }
    /// It carries what it has somewhere, turned so.
    fn brings(&mut self, s: &mut Score, h: usize, secs: f32, at: Vec3, rot: P3, e: Ease) {
        let t = self.hands[h].t;
        for (d, v) in [(Dof::X, at.x), (Dof::Y, at.y), (Dof::Z, at.z), (Dof::RX, rot[0]), (Dof::RZ, rot[2]), (Dof::RY, rot[1])] { s.go(self.carry[h], d, t, secs, v, e); }
        self.hands[h].t += secs;
        s.end(self.hands[h].t);
    }
    /// They are pulled backwards for a moment, hanger and all.
    fn strains(&self, s: &mut Score, t: f32, much: f32) {
        let b = self.d.swing;
        for (dt, long, v) in [(0.0f32, 0.12f32, 5.0f32), (0.12, 0.35, -3.0), (0.47, 0.35, 1.4), (0.82, 0.4, 0.0)] { s.go(b, Dof::RX, t + dt, long, v * much, Ease::Soft); }
        s.sound(t + 0.02, "arm.mill.chain", Spot::On(b, Vec3::ZERO), 0.4, 1.0);
    }
    fn wait(&mut self, s: &mut Score, h: usize, secs: f32) {
        self.hands[h].t += secs;
        s.end(self.hands[h].t);
    }
    /// A hand goes to something that somebody has on them, takes hold, and from then on it is a thing. `at`: where on them; `lies`: how the thing lies there; `world`: where that is in the room.
    #[allow(clippy::too_many_arguments)]
    fn takes(&mut self, s: &mut Score, h: usize, item: Id, at: Spot, lies: Quat, world: Vec3, way: Vec3, rot: P3) -> f32 {
        s.rides(self.rig, item, 0.0, 0.0, at, lies, Ease::Line, [0.0; 3]);
        let mut q = self.hands[h];
        s.point(&q, Way::Dir(-way.normalize_or(Vec3::Y)), 0.45);
        let near = way.normalize_or(Vec3::Y) * 0.24;
        s.open(&q, 0.75, 0.3, Ease::Soft);
        match s.dice.below(3) {
            0 => s.to(&mut q, Spot::At(world + near), self.m.secsish(0.85), Ease::Snap),
            1 => s.over(&mut q, Spot::At(world + near), self.m.secsish(1.0), Ease::Soft, [0.0, 0.18, -0.12]),
            _ => s.to(&mut q, Spot::At(world + near), self.m.secsish(1.15), Ease::Stalk),
        }
        s.to(&mut q, Spot::At(world), self.m.secsish(0.35), Ease::Soft);
        s.open(&q, 0.10, 0.16, Ease::Snap);
        s.wait(&mut q, 0.17);
        self.put(s, h, q.t - 0.03, world, rot);
        s.to(&mut q, Spot::On(self.carry[h], Vec3::ZERO), 0.05, Ease::Line);
        s.shown(item, q.t - 0.05, 0.02, true);
        s.rides(self.rig, item, q.t - 0.05, 0.14, Spot::On(self.carry[h], Vec3::ZERO), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        self.hands[h] = q;
        q.t
    }
    /// They look at it for as long as it is before them; then before themselves again.
    fn watches(&self, s: &mut Score, from: f32, to: f32, at: Spot) {
        if !self.j.awake { return; }
        s.sees(0, from, Some(at));
        s.sees(0, to, Some(Spot::On(self.part("gaze"), Vec3::ZERO)));
    }
    /// And after something that is going up behind them, as far as a neck will go.
    fn listens_after(&self, s: &mut Score, t: f32, x: f32, y: f32) {
        let g = self.part("gaze");
        for (d, v) in [(Dof::X, x), (Dof::Y, y)] { s.go(g, d, t, 0.45, v, Ease::Soft); s.go(g, d, t + 1.5, 0.8, 0.0, Ease::Soft); }
    }
    /// They are turned round on the stage, frame and all, until they look so many degrees that way (0 to the gallery, 180 to the wall).
    fn turns_them(&mut self, s: &mut Score, t: f32, secs: f32, deg: f32) -> f32 {
        for b in [self.part("stage"), self.d.frame] { s.go(b, Dof::RY, t, secs, deg, Ease::Oil); }
        s.hum(t, secs, "arm.on.mill.ringgear", Spot::On(self.part("stage"), Vec3::ZERO), 0.5, 0.8);
        s.sound(t + secs, "arm.mill.latch", Spot::On(self.part("stage"), Vec3::ZERO), 0.5, 0.9);
        self.round = deg;
        t + secs
    }
    /// It lets go of what it has, which is somewhere else from now on; and draws back.
    fn leaves(&mut self, s: &mut Score, h: usize, item: Id, on: Spot, turn: Quat, away: Vec3) -> f32 {
        let mut q = self.hands[h];
        s.rides(self.rig, item, q.t, 0.12, on, turn, Ease::Soft, [0.0; 3]);
        s.open(&q, 0.8, 0.18, Ease::Out);
        s.wait(&mut q, 0.16);
        let at = Vec3::new(s.now(self.carry[h], Dof::X, q.t), s.now(self.carry[h], Dof::Y, q.t), s.now(self.carry[h], Dof::Z, q.t));
        s.to(&mut q, Spot::At(at + away), self.m.secsish(0.35), Ease::Soft);
        self.hands[h] = q;
        q.t
    }
    /// Into the mouth of the sack with it, pushed down with the fist, and pushed down once more. It is so and so full now.
    fn stuffs(&mut self, s: &mut Score, what: &[Id], mouth: Vec3, full: f32) {
        let sack = self.part(MORE[2]);
        self.brings(s, C, self.m.secsish(0.6), mouth + Vec3::Y * 0.42, [0.0; 3], Ease::Soft);
        self.brings(s, C, 0.22, mouth + Vec3::Y * 0.05, [0.0; 3], Ease::Hit);
        let t = self.hands[C].t;
        for id in what { s.shown(*id, t - 0.12, 0.12, false); }
        s.go(sack, Dof::Wide, t - 0.05, 0.25, -0.45 + 0.55 * full, Ease::Snap);
        s.sound(t, "arm.mill.felt", Spot::On(sack, Vec3::ZERO), 0.6, 0.7);
        s.fx(t, 0.2, Fx::Dust, Spot::At(mouth), [0.0, 1.0, 0.0], 0.4);
        for _ in 0..s.dice.int(1, 2) {
            self.brings(s, C, 0.14, mouth + Vec3::Y * 0.17, [0.0; 3], Ease::Out);
            self.brings(s, C, 0.12, mouth - Vec3::Y * 0.02, [0.0; 3], Ease::Hit);
            let t = self.hands[C].t;
            s.go(sack, Dof::RZ, t, 0.08, 7.0, Ease::Out);
            s.go(sack, Dof::RZ, t + 0.08, 0.3, 0.0, Ease::Soft);
            s.sound(t, "arm.mill.strap", Spot::On(sack, Vec3::ZERO), 0.45, 0.7);
        }
        self.brings(s, C, 0.25, mouth + Vec3::Y * 0.24, [0.0; 3], Ease::Out);
    }
    fn home(&mut self, s: &mut Score, h: usize, secs: f32) {
        let mut q = self.hands[h];
        s.home(&mut q, secs);
        self.hands[h] = q;
    }
    /// From one hand into the other, before its face.
    fn passes(&mut self, s: &mut Score, from: usize, to: usize, item: Id) {
        let mid = Vec3::new(0.05, 2.02, -0.10);
        self.brings(s, from, self.m.secsish(0.75), mid, [0.0; 3], Ease::Soft);
        let mut q = self.hands[to];
        q.t = q.t.max(self.hands[from].t - 0.8);
        s.point(&q, Way::Dir(Vec3::new(0.4, -0.8, -0.2)), 0.4);
        s.open(&q, 0.8, 0.3, Ease::Soft);
        s.to(&mut q, Spot::At(mid + Vec3::new(-0.10, 0.12, 0.0)), 0.7, Ease::Soft);
        q.t = q.t.max(self.hands[from].t);
        s.to(&mut q, Spot::At(mid), 0.2, Ease::Soft);
        s.open(&q, 0.1, 0.15, Ease::Snap);
        s.wait(&mut q, 0.15);
        self.put(s, to, q.t - 0.03, mid, [0.0; 3]);
        s.to(&mut q, Spot::On(self.carry[to], Vec3::ZERO), 0.04, Ease::Line);
        s.rides(self.rig, item, q.t - 0.04, 0.05, Spot::On(self.carry[to], Vec3::ZERO), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        self.hands[to] = q;
        self.hands[from].t = q.t;
        let mut f = self.hands[from];
        s.open(&f, 0.8, 0.15, Ease::Out);
        s.to(&mut f, Spot::At(mid + Vec3::new(0.30, 0.10, 0.05)), 0.35, Ease::Soft);
        self.hands[from] = f;
        self.home(s, from, 0.8);
    }
    /// On the scale with it: it is worth what it weighs.
    fn weighs(&mut self, s: &mut Score, item: Id, low: f32, much: f32) {
        let (pan, needle) = (self.part("pan"), self.part("needle"));
        let at = Vec3::from(PAN) + Vec3::Y * (0.03 + low);
        self.brings(s, C, self.m.secsish(0.9), at + Vec3::Y * 0.12, [0.0; 3], Ease::Soft);
        self.brings(s, C, 0.22, at, [0.0; 3], Ease::Soft);
        let t = self.hands[C].t;
        s.go(pan, Dof::Y, t - 0.05, 0.12, -0.030 * much.min(1.5), Ease::Out);
        let v = 104.0 - 190.0 * much.min(1.0);
        s.go(needle, Dof::RZ, t, 0.28, v - 26.0, Ease::Out);
        s.go(needle, Dof::RZ, t + 0.28, 0.30, v + 9.0, Ease::Soft);
        s.go(needle, Dof::RZ, t + 0.58, 0.30, v, Ease::Soft);
        s.sound(t, "arm.mill.poise", Spot::On(pan, Vec3::ZERO), 0.5, 1.2);
        s.rides(self.rig, item, t, 0.05, Spot::On(pan, Vec3::Y * low), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        let mut q = self.hands[C];
        s.open(&q, 0.6, 0.15, Ease::Out);
        s.wait(&mut q, self.m.secsish(0.75));
        s.open(&q, 0.1, 0.12, Ease::Snap);
        s.wait(&mut q, 0.12);
        self.hands[C] = q;
        s.rides(self.rig, item, q.t, 0.05, Spot::On(self.carry[C], Vec3::ZERO), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.go(pan, Dof::Y, q.t, 0.2, 0.0, Ease::Snap);
        s.go(needle, Dof::RZ, q.t, 0.5, 104.0, Ease::Snap);
    }
    /// Into a basket, a pull at the bell, and it is gone: up into the light, very fast.
    fn sends(&mut self, s: &mut Score, item: Id, low: f32, twist: P3) -> f32 {
        let i = self.basket;
        self.basket = 1 - i;
        let b = self.part(BASKET[i]);
        let at = Vec3::from(WIRE[0]) + Vec3::new(BESIDE[i], -0.20 + low, 0.0);
        let mut t = self.hands[C].t + self.m.secsish(0.8);
        // (the other one may not be down yet)
        if t < self.down[i] { let w = self.down[i] - t; self.wait(s, C, w); t = self.down[i]; }
        let _ = t;
        self.brings(s, C, self.m.secsish(0.8), at + Vec3::Y * 0.22, twist, Ease::Soft);
        self.brings(s, C, 0.20, at, twist, Ease::Soft);
        let turn = Quat::from_rotation_y(twist[1].to_radians()) * Quat::from_rotation_z(twist[2].to_radians()) * Quat::from_rotation_x(twist[0].to_radians());
        let t = self.leaves(s, C, item, Spot::On(b, Vec3::Y * (-0.20 + low)), turn, Vec3::new(0.0, 0.28, -0.06));
        self.flies(s, i, t - 0.10, Some(item))
    }
    /// The bell is pulled, and the basket goes.
    fn flies(&mut self, s: &mut Score, i: usize, t: f32, item: Option<Id>) -> f32 {
        let (b, pull) = (self.part(BASKET[i]), self.part("pull"));
        let way = Vec3::from(WIRE[1]) - Vec3::from(WIRE[0]) - Vec3::Y * 0.15;
        s.go(pull, Dof::Y, t, 0.10, -0.07, Ease::Out);
        s.go(pull, Dof::Y, t + 0.12, 0.3, 0.0, Ease::Snap);
        s.sound(t + 0.08, "arm.mill.bell_line", Spot::On(pull, Vec3::ZERO), 0.55, 1.3);
        let t = t + 0.20;
        let up = 0.80;
        for (d, v) in [(Dof::X, way.x), (Dof::Y, way.y), (Dof::Z, way.z)] { s.go(b, d, t, up, v, Ease::In); }
        s.sound(t, "arm.mill.zing", Spot::On(b, Vec3::ZERO), 0.9, 1.0);
        s.lamp(2, t + up - 0.12, 0.08, 1.8);
        s.lamp(2, t + up + 0.05, 0.5, 1.0);
        if let Some(q) = item { s.shown(q, t + up - 0.02, 0.02, false); }
        // and down again, empty
        let back = t + up + s.dice.range(1.2, 2.6);
        for d in [Dof::X, Dof::Y, Dof::Z] { s.go(b, d, back, 1.5, 0.0, Ease::Oil); }
        s.sound(back, "arm.mill.zing", Spot::On(b, Vec3::ZERO), 0.35, 0.7);
        s.sound(back + 1.5, "arm.mill.clang", Spot::On(b, Vec3::ZERO), 0.3, 1.4);
        self.down[i] = back + 1.55;
        t + up
    }
    /// The wheel goes on, one place after another, and says where it stands. The empty coats swing.
    fn runs(&mut self, s: &mut Score, t: f32, places: f32) -> f32 {
        let w = self.part("wheel");
        self.wheel -= places * 36.0;
        let n = places.round().max(1.0) as u8;
        let secs = 0.55 * places + 0.5;
        s.go(w, Dof::RY, t, secs, self.wheel, if places > 1.5 { Ease::Notch(n) } else { Ease::Soft });
        s.hum(t, secs, "arm.on.mill.chainrun", Spot::On(w, Vec3::ZERO), 0.5, 0.9);
        for i in 0..n { s.sound(t + secs * (i as f32 + 0.42) / n as f32, "arm.mill.pawl", Spot::On(w, Vec3::ZERO), 0.5, 1.0); }
        for (i, h) in HANG.into_iter().enumerate() {
            let b = self.part(h);
            let a = 5.0 + 2.5 * s.dice.f();
            s.go(b, Dof::RZ, t + 0.03 * i as f32, 0.5, a, Ease::Soft);
            for (k, v) in [(1.0, -a * 0.8), (2.0, a * 0.6), (3.0, -a * 0.45)] { if k * 0.5 < secs { s.go(b, Dof::RZ, t + 0.03 * i as f32 + 0.5 * k, 0.5, v, Ease::Soft); } }
            for (k, v) in [(0.0, -a * 0.6), (0.6, a * 0.35), (1.2, -a * 0.15), (1.8, 0.0)] { s.go(b, Dof::RZ, t + secs + k, 0.6, v, Ease::Soft); }
        }
        t + secs
    }
    /// Where the empty hanger is, in the room.
    fn hanger(&self) -> Vec3 {
        let a = (FIRST + self.wheel).to_radians();
        Vec3::from(WHEEL) + Vec3::new(-a.sin() * OUT, HOOK - 0.05, -a.cos() * OUT)
    }
    /// They are let down until they stand, and the lamp is turned on them.
    fn stands(&mut self, s: &mut Score) -> f32 {
        let (j, rig, d, b) = (self.j, self.rig, self.d, self.big);
        s.lamp(0, 0.0, 0.1, 0.45);
        let t = d.comes(s, rig, j);
        let y = dock::RAIL - super::hanger::SEAT - (b - 1.0) * 0.26 - self.seat.y;
        self.answers(s, t * 0.55, "here");
        let t = d.lowers(s, t + 0.15, 2.3, y);
        // ---- the feet come down on the two soles that are painted there
        let stage = self.part("stage");
        s.floor(0, t - 0.5, Some(Spot::At(STAGE.into())));
        for (n, (w, x)) in [(J::AnkleL, -0.106f32), (J::AnkleR, 0.106)].into_iter().enumerate() {
            if j.has & crate::body::Part::of(w).bit() == 0 { let was = Spot::On(d.loops[n], Vec3::ZERO); s.pin(0, w, t - 0.4, 0.2, was, 0.0, Ease::Out); continue; }
            let q = t - 0.35 + 0.22 * n as f32;
            d.lets_go(s, w, q);
            s.pin(0, w, q, 0.35, Spot::On(stage, Vec3::new(x * b, 0.090 * b, 0.0)), 1.0, Ease::Soft);
            s.sound(q + 0.33, "arm.mill.sole", Spot::On(stage, Vec3::ZERO), 0.5, 1.0);
        }
        s.lamp(0, t - 0.3, 0.12, 1.25);
        s.lamp(0, t + 0.1, 0.4, 1.0);
        s.sound(t - 0.3, "arm.mill.breaker_on", Spot::On(self.part("hood"), Vec3::ZERO), 0.4, 1.3);
        self.looks(s, t - 1.4, Spot::At(self.on([0.0, 0.66, 0.0])));
        if j.awake { s.sees(0, t - 0.8, Some(Spot::On(self.part("gaze"), Vec3::ZERO))); }
        for h in &mut self.hands { h.t = h.t.max(t); }
        t
    }
    /// A number on a string round their wrist, and off they go. The wheel brings the hanger back empty.
    fn dismisses(&mut self, s: &mut Score, t: f32, tag: bool) {
        self.dismisses_with(s, t, tag, 1.0);
    }
    fn dismisses_with(&mut self, s: &mut Score, t: f32, tag: bool, share: f32) {
        let (j, d) = (self.j, self.d);
        let mut t = t;
        if tag && j.has & 0b1100 != 0 {
            let left = j.has & 4 != 0 && (j.has & 8 == 0 || s.dice.chance(0.5));
            let (h, w, x) = if left { (C, J::WristL, -1.0f32) } else { (A, J::WristR, 1.0) };
            let n = self.part(MORE[5]);
            // (it has had it between its lips all the while)
            let c = self.part("crab");
            s.rides(self.rig, n, 0.0, 0.0, Spot::On(c, Vec3::new(0.0, -0.46, -0.30)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            let mouth = Vec3::from(CRAB) + Vec3::new(0.0, s.now(c, Dof::Y, t) - 0.46, -0.32);
            let mut q = self.hands[h];
            q.t = q.t.max(t - 0.5);
            s.point(&q, Way::Dir(Vec3::new(-x * 0.7, 0.2, 0.5).normalize()), 0.4);
            s.to(&mut q, Spot::At(mouth + Vec3::new(x * 0.03, 0.0, -0.03)), self.m.secsish(0.6), Ease::Soft);
            s.open(&q, 0.1, 0.12, Ease::Snap);
            s.wait(&mut q, 0.12);
            self.put(s, h, q.t - 0.02, mouth, [0.0; 3]);
            s.to(&mut q, Spot::On(self.carry[h], Vec3::ZERO), 0.03, Ease::Line);
            s.shown(n, q.t - 0.03, 0.02, true);
            s.rides(self.rig, n, q.t - 0.03, 0.04, Spot::On(self.carry[h], Vec3::ZERO), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            self.hands[h] = q;
            let wrist = self.cuff(x) + Vec3::Y * 0.03;
            s.point(&q, Way::Dir(Vec3::new(-x * 0.6, -0.1, -0.6).normalize()), 0.4);
            self.brings(s, h, self.m.secsish(0.8), wrist + Vec3::new(x * 0.10, 0.02, 0.10), [0.0; 3], Ease::Soft);
            self.brings(s, h, self.m.secsish(0.3), wrist, [0.0; 3], Ease::Soft);
            let e = self.leaves(s, h, n, Spot::limb(w, [0.0, 0.03 * self.big, 0.0]), Quat::IDENTITY, Vec3::new(x * 0.22, 0.05, 0.10));
            s.sound(e - 0.4, "arm.mill.knot", Spot::limb(w, [0.0; 3]), 0.5, 1.0);
            s.sound(e - 0.1, "arm.mill.tag", Spot::limb(w, [0.0; 3]), 0.4, 1.1);
            t = t.max(e - 0.2);
        }
        if share > 0.95 { s.deed(t, Deed::Strip(share)); }
        for h in 0..4 { self.hands[h].t = self.hands[h].t.max(t - 0.4); self.home(s, h, 0.8); }
        // ---- up again
        for w in [J::AnkleL, J::AnkleR] { if let (Some(at), true) = (s.pinned(0, w), j.has & crate::body::Part::of(w).bit() != 0) { s.pin(0, w, t + 0.1, 0.2, at, 0.0, Ease::Out); s.pin(0, w, t + 0.9, 0.5, Spot::On(if w == J::AnkleL { d.loops[0] } else { d.loops[1] }, Vec3::ZERO), 0.7, Ease::Soft); } }
        s.floor(0, t + 0.1, None);
        s.lamp(0, t + 0.6, 0.8, 0.45);
        if j.awake { s.sees(0, t + 1.6, None); }
        let e = d.goes(s, t + 0.2);
        s.sound(e - 0.45, "arm.mill.clip", Spot::On(d.swing, Vec3::ZERO), 0.9, 1.0);
        self.leans_over(s, t + 0.4, 1.0, 0.0, 0.0);
        self.climbs(s, t + 0.4, 1.4, CRAB[1]);
        // (and whatever is on the wheel goes in at the back with it, and comes out without)
        if self.wheel != 0.0 {
            let full = -360.0 * (-self.wheel / 360.0).ceil();
            if self.wheel > full + 0.5 { let n = (self.wheel - full) / 36.0; self.runs(s, t + 0.6, n); }
        }
        for h in self.hands { s.end(h.t); }
    }
    /// Where the cuff of the frame is that has their wrist, on that side.
    fn cuff(&self, x: f32) -> Vec3 {
        Vec3::new(0.38 * x, self.seat.y + (self.big - 1.0) * 0.26 + 0.74, STAGE[2] - 0.06)
    }

    // ---------------------------------------------------------------- one thing after another

    /// What becomes of a thing that has been looked at: up the wire, by way of the scale; or on the empty hanger, where it would be if somebody were in it.
    fn puts_away(&mut self, s: &mut Score, h: usize, item: usize, much: f32) {
        let id = self.part(ITEM[item]);
        let hook = self.part(HANG[0]);
        // (where it goes on somebody who is not there, from the hook)
        let there: Option<(Vec3, P3)> = match item { HAT => Some((Vec3::new(0.0, 0.23, 0.0), [0.0; 3])), SPECS => Some((Vec3::new(0.0, 0.015, -0.115), [0.0; 3])), BAG => Some((Vec3::new(0.17, -0.20, 0.02), [0.0, 90.0, 0.0])), SHOES => Some((Vec3::new(0.0, -1.12, -0.02), [0.0; 3])), _ => None };
        if let (true, Some((at, rot))) = (self.dresses && self.has & 1 << COAT != 0, there) {
            // it is A who has the wheel at its hand
            if h == C { self.passes(s, C, A, id); }
            let deg = FIRST + self.wheel;
            let q = Quat::from_rotation_y(deg.to_radians());
            let to = self.hanger() + q * at;
            self.brings(s, A, self.m.secsish(0.9), to + Vec3::new(-0.12, 0.16, -0.16), [0.0, deg + rot[1], 0.0], Ease::Soft);
            self.brings(s, A, self.m.secsish(0.35), to, [0.0, deg + rot[1], 0.0], Ease::Soft);
            let t = self.leaves(s, A, id, Spot::On(hook, at), Quat::from_rotation_y(rot[1].to_radians()), Vec3::new(-0.20, 0.10, -0.16));
            s.sound(t - 0.4, "arm.mill.hook", Spot::On(hook, Vec3::ZERO), 0.0, 1.0);
            // set straight; stepped back from; once more
            let mut h = self.hands[A];
            if s.dice.chance(0.6) { s.to(&mut h, Spot::At(to + Vec3::new(-0.05, 0.02, -0.06)), self.m.secsish(0.3), Ease::Soft); s.sound(h.t, "arm.mill.felt", Spot::At(to), 0.3, 1.1); s.to(&mut h, Spot::At(to + Vec3::new(-0.24, 0.10, -0.20)), self.m.secsish(0.35), Ease::Soft); }
            self.hands[A] = h;
            self.home(s, A, self.m.secsish(0.8));
            return;
        }
        if h == A { self.passes(s, A, C, id); }
        let (low, twist) = match item { BAG => (0.50, [0.0; 3]), HAT => (0.145, [0.0; 3]), SHOES => (0.30, [0.0; 3]), PAPER => (0.16, [-70.0, 20.0, 0.0]), _ => (0.10, [0.0; 3]) };
        if item != PAPER && item != SPECS || s.dice.chance(0.4) { self.weighs(s, id, low, much); }
        self.says(s, self.hands[C].t - 0.2, PRICE[item]);
        let t = self.sends(s, id, low, twist);
        if s.dice.chance(0.6) { self.listens_after(s, t - 0.8, -2.4, 1.3); }
        self.home(s, C, self.m.secsish(0.8));
    }
    /// The brush goes over them first: one does not want that in the drawers.
    fn brushes(&mut self, s: &mut Score, t: f32, at: &[[f32; 3]]) -> f32 {
        let mut q = self.hands[B];
        q.t = q.t.max(t);
        let turns = self.part("b.turns");
        s.spin(turns, Vec3::Y, q.t + 0.3, 0.3, 4.0);
        s.hum(q.t + 0.3, 0.6 * at.len() as f32 + 0.4, "arm.on.mill.brush", Spot::On(turns, Vec3::ZERO), 0.0, 1.0);
        s.point(&q, Way::DOWN, 0.4);
        for (i, p) in at.iter().enumerate() {
            let w = self.on(*p);
            let side = if p[0] < 0.0 { -1.0 } else { 1.0 };
            s.to(&mut q, Spot::At(w + Vec3::new(-0.10 * side, 0.06, 0.05)), self.m.secsish(if i == 0 { 0.8 } else { 0.35 }), Ease::Soft);
            for k in 0..2 { let x = if k == 0 { 0.10 } else { -0.06 }; s.to(&mut q, Spot::At(w + Vec3::new(x * side, 0.01, -0.03)), self.m.secsish(0.28), Ease::Soft); s.sound(q.t - 0.15, "arm.mill.brush", Spot::At(w), 0.4, 1.0); }
            s.fx(q.t - 0.3, 0.4, Fx::Dust, Spot::At(w), [side * 0.5, 0.2, -0.6], 0.5);
        }
        s.spin(turns, Vec3::Y, q.t, 0.5, 0.0);
        s.home(&mut q, self.m.secsish(0.7));
        self.hands[B] = q;
        q.t - 0.9
    }
    fn strips(&self, s: &mut Score, t: f32, item: usize) {
        s.deed(t, Deed::Strip(SHARE[item]));
    }
    /// Their bag, over their head; and it is held upside down until everything has come out of it, and has stopped.
    fn bag(&mut self, s: &mut Score, t: f32) -> f32 {
        let m = self.m;
        let x = s.dice.sign();
        let h = if x > 0.0 { A } else { C };
        let id = self.part(ITEM[BAG]);
        self.hands[h].t = self.hands[h].t.max(t);
        self.looks(s, t, Spot::On(self.carry[h], Vec3::ZERO));
        let turn = Quat::from_rotation_y(FRAC_PI_2);
        let e = self.takes(s, h, id, Spot::limb(J::Chest, [x * 0.20 * self.big, 0.145 * self.big, 0.0]), turn, self.on([x * 0.20, 0.407, 0.0]), Vec3::new(x * 0.5, 0.75, -0.35), [0.0, 90.0, 0.0]);
        self.strips(s, e, BAG);
        s.sound(e, "arm.mill.strap", Spot::On(self.carry[h], Vec3::ZERO), 0.5, 1.0);
        let seen = e;
        let up = self.on([x * 0.34, 0.98, -0.10]);
        self.brings(s, h, m.secsish(0.7), up, [0.0, 70.0, 0.0], Ease::Oil);
        let show = Vec3::new(x * 0.62, 2.12, -1.05);
        self.brings(s, h, m.secsish(0.7), show, [0.0, 0.0, 0.0], Ease::Soft);
        self.says(s, self.hands[h].t - 0.2, "bag");
        self.answers(s, self.hands[h].t + 1.0, "bag");
        let free = self.hands[h].t + 0.3;
        // ---- upside down
        if s.dice.chance(0.75) {
            self.brings(s, h, m.secsish(0.45), show + Vec3::new(0.0, -0.42, 0.0), [0.0, 0.0, 165.0], Ease::Snap);
            let t = self.hands[h].t;
            s.sound(t, "arm.mill.coins", Spot::At(show), 0.6, 1.0);
            self.shakes(s, h, 2, show + Vec3::new(0.0, -0.42, 0.0), [0.0, 0.0, 165.0]);
            let n = s.dice.int(2, 4) as usize;
            let rolls = self.scatters(s, t - 0.15, show, n);
            // (nobody moves until the last of them has stopped)
            let w = (rolls - self.hands[h].t).max(0.0) + 0.15;
            self.wait(s, h, w);
            self.brings(s, h, m.secsish(0.5), show, [0.0; 3], Ease::Soft);
        } else {
            self.brings(s, h, m.secsish(0.9), show, [0.0, 180.0, 0.0], Ease::Soft);
            self.brings(s, h, m.secsish(0.6), show, [0.0, 0.0, 0.0], Ease::Soft);
        }
        self.watches(s, seen, self.hands[h].t + 0.3, Spot::On(self.carry[h], Vec3::Y * -0.3));
        self.puts_away(s, h, BAG, 0.8);
        free.max(self.hands[h].t - 3.0)
    }
    /// Shaken so many times, where it is.
    fn shakes(&mut self, s: &mut Score, h: usize, times: i32, at: Vec3, rot: P3) {
        for _ in 0..times {
            self.brings(s, h, 0.13, at + Vec3::Y * 0.07, rot, Ease::Out);
            self.brings(s, h, 0.11, at - Vec3::Y * 0.05, rot, Ease::Hit);
        }
        self.brings(s, h, 0.2, at, rot, Ease::Soft);
    }
    /// So many coins fall from there. They jump, and roll, each a little farther than the last; one rolls right round and lies down slower and slower. Says when it lies.
    fn scatters(&self, s: &mut Score, t: f32, from: Vec3, n: usize) -> f32 {
        let mut end = t;
        for (i, c) in COIN.into_iter().take(n).enumerate() {
            let b = self.part(c);
            let last = i + 1 == n;
            let t0 = t + 0.07 * i as f32;
            for (d, v) in [(Dof::X, from.x + 0.03 * i as f32), (Dof::Y, from.y - 0.1), (Dof::Z, from.z)] { s.go(b, d, t0 - 0.02, 0.01, v, Ease::Line); }
            s.shown(b, t0, 0.02, true);
            let floor = if Vec3::new(from.x, 0.0, from.z - STAGE[2]).length() < 0.75 { STAGE[1] + 0.006 } else { 0.024 };
            let fall = (2.0 * (from.y - 0.1 - floor) / 9.81).max(0.05).sqrt();
            s.go(b, Dof::Y, t0, fall, floor, Ease::Drop);
            s.sound(t0 + fall, "arm.mill.coin", Spot::On(b, Vec3::ZERO), 0.5, 1.0 + 0.09 * i as f32);
            // (it stands on its edge and rolls)
            let q = t0 + fall;
            let up = s.go(b, Dof::Y, q, 0.12, floor + 0.09, Ease::Out);
            s.go(b, Dof::Y, up, 0.13, floor + if last { 0.018 } else { 0.0 }, Ease::Drop);
            s.sound(up + 0.13, "arm.mill.coin", Spot::On(b, Vec3::ZERO), 0.3, 1.1 + 0.09 * i as f32);
            let q = up + 0.13;
            if last {
                s.go(b, Dof::RZ, q - 0.2, 0.2, 90.0, Ease::Line);
                let long = s.dice.range(1.5, 2.6);
                let (r0, a0, way) = (s.dice.range(0.10, 0.22), s.dice.range(0.0, TAU), s.dice.sign());
                let mid = Vec3::new(s.now(b, Dof::X, q), 0.0, s.now(b, Dof::Z, q)) - Vec3::new(a0.cos(), 0.0, a0.sin()) * r0;
                for k in 1..=14 { let u = k as f32 / 14.0; let a = a0 + way * TAU * 1.6 * (1.0 - (1.0 - u) * (1.0 - u)); let r = r0 * (1.0 - 0.75 * u); let dt = long / 14.0; s.go(b, Dof::X, q + dt * (k - 1) as f32, dt, mid.x + a.cos() * r, Ease::Line); s.go(b, Dof::Z, q + dt * (k - 1) as f32, dt, mid.z + a.sin() * r, Ease::Line); }
                // slower and slower, faster and faster, and flat
                let e = q + long;
                for k in 0..6 { let g = [58.0f32, 30.0, 20.0, 12.0, 6.0, 0.0][k]; s.go(b, Dof::RZ, e + 0.09 * k as f32, 0.09, g, Ease::Line); }
                s.go(b, Dof::Y, e, 0.4, floor, Ease::Soft);
                s.hum_to(q, long, "arm.on.mill.wires", Spot::On(b, Vec3::ZERO), [0.0, 0.0], [1.0, 1.0]);
                s.sound(e, "arm.mill.coins", Spot::On(b, Vec3::ZERO), 0.35, 1.3);
                end = end.max(e + 0.6);
            } else {
                let (x, z) = (s.dice.range(-0.22, 0.22), s.dice.range(-0.20, 0.10));
                s.go(b, Dof::X, q, 0.4, from.x + 0.03 * i as f32 + x, Ease::Out);
                s.go(b, Dof::Z, q, 0.4, from.z + z, Ease::Out);
                end = end.max(q + 0.4);
            }
            // (somebody's brush will find them)
            s.shown(b, end + 6.0, 0.4, false);
        }
        end
    }
    /// Where somebody has a letter who does not want it to be found: in the cuff of a sleeve; or in the collar, whoever has no sleeve on that side.
    fn pocket(&self, x: f32) -> Vec3 {
        if self.j.has & if x > 0.0 { 8 } else { 4 } != 0 { self.cuff(x) + Vec3::new(-x * 0.035, -0.10, 0.03) } else { self.on([x * 0.09, 0.47, 0.03]) }
    }
    /// What was in their cuff. It is held up to the lamp.
    fn paper(&mut self, s: &mut Score, t: f32) -> f32 {
        let (m, j) = (self.m, self.j);
        let h = if s.dice.chance(0.8) { C } else { A };
        let x = if h == A { 1.0 } else { -1.0f32 };
        let id = self.part(ITEM[PAPER]);
        self.hands[h].t = self.hands[h].t.max(t);
        let at = self.pocket(x);
        let e = self.takes(s, h, id, Spot::At(at), Quat::IDENTITY, at, Vec3::new(x * 0.65, 0.60, -0.45), [0.0; 3]);
        self.strips(s, e, PAPER);
        s.sound(e, "arm.mill.leaf", Spot::On(self.carry[h], Vec3::ZERO), 0.5, 1.0);
        self.looks(s, e, Spot::On(self.carry[h], Vec3::ZERO));
        let seen = e;
        self.brings(s, h, m.secsish(0.5), self.on([x * 0.30, 0.40, -0.30]), [0.0; 3], Ease::Soft);
        // ---- (it is shown to them first; then to the light)
        if s.dice.chance(0.35 + 0.4 * j.cruel) {
            self.brings(s, h, m.secsish(0.7), self.on([0.0, 0.78, -0.62]), [0.0, 180.0, 0.0], Ease::Soft);
            self.wait(s, h, 0.4 + 0.7 * j.cruel);
        }
        let lamp = Vec3::new(if h == C { -0.30 } else { 0.30 }, 2.34, -0.42);
        self.brings(s, h, m.secsish(0.8), lamp, [-24.0, 0.0, 0.0], Ease::Soft);
        self.leans_over(s, self.hands[h].t - 0.6, 0.8, 9.0, if h == C { 5.0 } else { -5.0 });
        let t0 = self.hands[h].t;
        self.watches(s, seen, t0 - 0.5, Spot::On(self.carry[h], Vec3::ZERO));
        self.says(s, t0 + 0.2, "letter");
        s.deed(t0 + 0.6, Deed::Ask);
        self.answers(s, t0 + 1.5, "letter");
        self.wait(s, h, m.secsish(0.9));
        // over the page
        self.brings(s, h, 0.35, lamp, [-24.0, 180.0, 0.0], Ease::Soft);
        s.sound(self.hands[h].t, "arm.mill.leaf", Spot::At(lamp), 0.4, 1.1);
        self.wait(s, h, m.secsish(0.7) + 0.6 * j.cruel);
        self.leans_over(s, self.hands[h].t, 0.8, 0.0, 0.0);
        let free = self.hands[h].t;
        self.puts_away(s, h, PAPER, 0.02);
        free
    }
    /// Their hat: lifted, turned, brushed, blown into.
    fn hat(&mut self, s: &mut Score, t: f32) -> f32 {
        let (m, b) = (self.m, self.big);
        let h = if s.dice.chance(0.5) { A } else { C };
        let x = if h == A { 1.0 } else { -1.0f32 };
        let id = self.part(ITEM[HAT]);
        self.hands[h].t = self.hands[h].t.max(t);
        let e = self.takes(s, h, id, Spot::limb(J::Head, [0.0, 0.265 * b, 0.01]), Quat::IDENTITY, self.on([0.0, 0.943, 0.0]), Vec3::new(x * 0.15, 0.95, 0.20), [0.0; 3]);
        self.strips(s, e, HAT);
        self.looks(s, e, Spot::On(self.carry[h], Vec3::ZERO));
        let seen = e + 0.75;
        s.sound(e, "arm.mill.felt", Spot::On(self.carry[h], Vec3::ZERO), 0.5, 0.9);
        let up = Vec3::new(x * 0.34, self.on([0.0, 1.06, 0.0]).y.min(2.6), -0.92);
        self.brings(s, h, m.secsish(0.7), up, [0.0; 3], Ease::Oil);
        self.says(s, self.hands[h].t - 0.1, "hat");
        match s.dice.below(3) {
            // turned right round
            0 => { let e = if s.dice.chance(0.5) { Ease::Soft } else { Ease::Snap }; self.brings(s, h, m.secsish(1.1), up, [0.0, 358.0, 0.0], e); }
            // looked into: somebody has written a name in it
            1 => { self.brings(s, h, m.secsish(0.6), up + Vec3::new(-x * 0.10, 0.12, 0.25), [-140.0, 0.0, 0.0], Ease::Soft); self.leans_over(s, self.hands[h].t - 0.5, 0.6, 7.0, 0.0); self.wait(s, h, m.secsish(0.6)); self.says(s, self.hands[h].t - 0.3, "name"); self.leans_over(s, self.hands[h].t, 0.6, 0.0, 0.0); self.brings(s, h, m.secsish(0.5), up, [0.0; 3], Ease::Soft); }
            // knocked against its own shell, for the dust
            _ => { for _ in 0..2 { self.brings(s, h, 0.18, up + Vec3::new(0.0, 0.05, 0.30), [30.0, 0.0, 0.0], Ease::Hit); s.sound(self.hands[h].t, "arm.mill.felt", Spot::At(up), 0.6, 0.8); s.fx(self.hands[h].t, 0.25, Fx::Dust, Spot::At(up + Vec3::new(0.0, -0.05, 0.30)), [0.0, 0.2, -1.0], 0.7); self.brings(s, h, 0.22, up, [0.0; 3], Ease::Out); } }
        }
        let free = self.hands[h].t - 0.4;
        self.answers(s, free, "hat");
        self.watches(s, seen, free + 0.5, Spot::On(self.carry[h], Vec3::ZERO));
        self.puts_away(s, h, HAT, 0.25);
        free
    }
    /// One wrist after the other is let out of its cuff and drawn through a sleeve; and then their coat is lifted off them from behind, as one helps a lady; shaken, hung up, and buttoned.
    fn coat(&mut self, s: &mut Score, t: f32) -> f32 {
        let (m, j, rig, d) = (self.m, self.j, self.rig, self.d);
        let id = self.part(ITEM[COAT]);
        self.climbs(s, t - 0.3, 1.2, 2.72);
        self.looks(s, t, Spot::At(self.on([0.0, 0.46, 0.06])));
        // ---- first the collar is turned up, at the nape: one wants to know where it was bought
        let h = if s.dice.chance(0.5) { A } else { C };
        let x = if h == A { 1.0 } else { -1.0f32 };
        let mut q = self.hands[h];
        q.t = q.t.max(t);
        let label = Spot::At(self.on([x * 0.045, 0.485, 0.105]));
        s.point(&q, Way::Dir(Vec3::new(-x * 0.35, -0.60, -0.55).normalize()), 0.5);
        s.open(&q, 0.35, 0.3, Ease::Soft);
        s.to(&mut q, label.off([x * 0.10, 0.12, 0.12]), m.secsish(0.9), Ease::Soft);
        s.to(&mut q, label, m.secsish(0.25), Ease::Oil);
        s.open(&q, 0.10, 0.10, Ease::Snap);
        s.sound(q.t + 0.05, "arm.mill.felt", label, 0.4, 1.2);
        s.wait(&mut q, 0.15);
        s.to(&mut q, label.off([0.0, 0.035, 0.045]), m.secsish(0.30), Ease::Soft);
        self.leans_over(s, q.t - 0.3, 0.7, 9.0, 4.0 * x);
        let w = m.secsish(0.5) + 0.8 * j.cruel;
        s.wait(&mut q, w);
        s.to(&mut q, label, 0.14, Ease::Hit);
        self.leans_over(s, q.t, 0.7, 0.0, 0.0);
        s.open(&q, 0.35, 0.10, Ease::Out);
        self.says(s, q.t - 0.4, "coat");
        self.hands[h] = q;
        // ---- the sleeves
        let first = s.dice.below(2);
        for n in [first, 1 - first] {
            let (h, x, w) = if n == 0 { (A, 1.0f32, J::WristR) } else { (C, -1.0, J::WristL) };
            if j.has & crate::body::Part::of(w).bit() == 0 { continue; }
            let mut q = self.hands[h];
            q.t = q.t.max(self.hands[1 - h].t - 0.3);
            let cuff = self.cuff(x);
            s.point(&q, Way::Dir(Vec3::new(-x * 0.8, -0.35, -0.45).normalize()), 0.4);
            s.open(&q, 0.8, 0.3, Ease::Soft);
            s.to(&mut q, Spot::At(cuff + Vec3::new(x * 0.18, 0.02, 0.08)), m.secsish(0.7), Ease::Soft);
            s.to(&mut q, Spot::At(cuff + Vec3::new(x * 0.02, -0.02, 0.0)), m.secsish(0.25), Ease::Soft);
            s.open(&q, 0.1, 0.15, Ease::Snap);
            s.wait(&mut q, 0.15);
            d.lets_go(s, w, q.t - 0.05);
            // (for a second their hand is their own, but for the one that has it)
            let tool = Spot::On(rig.arms[q.arm].tool, Vec3::NEG_Y * rig.arms[q.arm].l3);
            s.pin(0, w, q.t, 0.12, tool, 1.0, Ease::Soft);
            if j.awake { s.sees(0, q.t - 0.2, Some(Spot::limb(J::Neck, [x * 0.5, 0.30, -0.35]))); }
            self.says(s, q.t + 0.1, "sleeve");
            s.to(&mut q, Spot::At(self.on([x * 0.52, 0.42, -0.14])), m.secsish(0.55), Ease::Oil);
            s.to(&mut q, Spot::At(self.on([x * 0.44, 0.08, 0.02])), m.secsish(0.6), Ease::Oil);
            if s.dice.chance(0.25) {
                // the sleeve sticks. The arm is asked for, politely
                s.shake(&q, 0.5, 0.012, 9.0);
                s.wait(&mut q, 0.5);
                self.says(s, q.t - 0.2, "sticks");
                s.to(&mut q, Spot::At(self.on([x * 0.40, 0.14, -0.02])), 0.3, Ease::Soft);
                s.to(&mut q, Spot::At(self.on([x * 0.46, 0.06, 0.06])), 0.2, Ease::Hit);
            }
            s.sound(q.t - 0.3, "arm.mill.strap", tool, 0.5, 0.8);
            s.to(&mut q, Spot::At(self.on([x * 0.50, 0.30, -0.06])), m.secsish(0.4), Ease::Soft);
            s.to(&mut q, Spot::At(cuff), m.secsish(0.5), Ease::Soft);
            s.pin(0, w, q.t, 0.15, Spot::On(d.cuffs[1 - h], Vec3::ZERO), 1.0, Ease::Soft);
            s.sound(q.t + 0.12, "arm.mill.cuff", Spot::At(cuff), 0.5, 1.0);
            s.open(&q, 0.8, 0.18, Ease::Out);
            s.wait(&mut q, 0.12);
            s.to(&mut q, Spot::At(cuff + Vec3::new(x * 0.22, 0.04, 0.12)), m.secsish(0.3), Ease::Soft);
            self.hands[h] = q;
        }
        // ---- by the collar, with two hands, from behind
        let nape = self.on([0.0, 0.455, 0.085]);
        let mut t = self.hands[A].t.max(self.hands[C].t);
        for (h, x) in [(A, 1.0f32), (C, -1.0)] {
            let mut q = self.hands[h];
            q.t = t;
            s.point(&q, Way::Dir(Vec3::new(-x * 0.25, -0.45, -0.85).normalize()), 0.4);
            s.open(&q, 0.7, 0.2, Ease::Soft);
            s.to(&mut q, Spot::At(nape + Vec3::new(x * 0.13, 0.05, 0.16)), m.secsish(0.6), Ease::Soft);
            s.to(&mut q, Spot::At(nape + Vec3::new(x * 0.12, 0.0, 0.0)), m.secsish(0.25), Ease::Soft);
            s.open(&q, 0.08, 0.15, Ease::Snap);
            s.wait(&mut q, 0.18);
            self.hands[h] = q;
        }
        t = self.hands[A].t.max(self.hands[C].t);
        self.put(s, A, t - 0.03, nape, [0.0; 3]);
        for (h, x) in [(A, 1.0f32), (C, -1.0)] { self.hands[h].t = t; let mut q = self.hands[h]; s.to(&mut q, Spot::On(self.carry[A], Vec3::new(x * 0.12, 0.0, 0.0)), 0.04, Ease::Line); self.hands[h] = q; }
        s.rides(rig, id, 0.0, 0.0, Spot::limb(J::Chest, [0.0, 0.193 * self.big, 0.075 * self.big]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(id, t, 0.02, true);
        s.rides(rig, id, t, 0.12, Spot::On(self.carry[A], Vec3::ZERO), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        self.strips(s, t + 0.02, COAT);
        if j.awake { s.sees(0, t - 0.6, Some(Spot::On(self.part("gaze"), Vec3::ZERO))); }
        self.looks(s, t, Spot::On(self.carry[A], Vec3::Y * -0.3));
        let back = Vec3::new(0.0, nape.y + 0.10, -0.12);
        self.brings(s, A, m.secsish(0.8), back, [-12.0, 0.0, 0.0], Ease::Oil);
        self.answers(s, self.hands[A].t, "coat");
        // shaken out, twice or three times; and looked at from the front
        let n = s.dice.int(2, 3);
        for _ in 0..n {
            let q = self.hands[A].t;
            s.fx(q + 0.15, 0.3, Fx::Dust, Spot::On(self.carry[A], Vec3::new(0.0, -0.6, 0.0)), [0.0, -0.2, -1.0], 0.8);
            s.sound(q + 0.24, "arm.mill.flapdown", Spot::On(self.carry[A], Vec3::ZERO), 0.4, 0.8);
            self.brings(s, A, 0.16, back + Vec3::Y * 0.10, [16.0, 0.0, 0.0], Ease::Out);
            self.brings(s, A, 0.14, back - Vec3::Y * 0.06, [-14.0, 0.0, 0.0], Ease::Hit);
        }
        self.hands[C].t = self.hands[A].t;
        let free = self.hands[A].t;
        // ---- on the empty hanger
        let hook = self.part(HANG[0]);
        let deg = FIRST + self.wheel;
        let to = self.hanger() - Vec3::Y * 0.13;
        self.brings(s, A, m.secsish(1.0), to + Vec3::new(-0.10, 0.10, -0.10), [0.0, deg, 0.0], Ease::Soft);
        self.brings(s, A, m.secsish(0.35), to, [0.0, deg, 0.0], Ease::Soft);
        let t = self.hands[A].t;
        s.rides(rig, id, t, 0.10, Spot::On(hook, Vec3::new(0.0, -0.13, 0.0)), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        s.sound(t, "arm.mill.hook", Spot::On(hook, Vec3::ZERO), 0.5, 1.1);
        self.hands[C].t = t;
        self.home(s, C, m.secsish(0.9));
        // ---- buttoned up again, over nobody
        let mut q = self.hands[A];
        s.open(&q, 0.35, 0.2, Ease::Out);
        s.point(&q, Way::With(hook, Vec3::new(-0.35, -0.35, 0.85).normalize()), 0.5);
        let n = if j.cruel < 0.2 { 1 } else { 4 };
        for i in 0..n {
            let at = Spot::On(hook, Vec3::new(0.0, -0.34 - 0.115 * i as f32, -0.165));
            s.to(&mut q, at.off([0.0, 0.0, -0.06]), m.secsish(if i == 0 { 0.6 } else { 0.24 }), Ease::Soft);
            s.to(&mut q, at, 0.12, Ease::Soft);
            s.open(&q, 0.08, 0.08, Ease::Snap);
            s.sound(q.t + 0.06, "arm.mill.button", at, 0.45, 1.05);
            s.wait(&mut q, 0.12);
            s.open(&q, 0.35, 0.08, Ease::Out);
        }
        // the collar laid straight, and a look from a little farther off
        let collar = Spot::On(hook, Vec3::new(-0.05, -0.15, -0.09));
        s.to(&mut q, collar.off([0.0, 0.03, -0.08]), m.secsish(0.4), Ease::Soft);
        s.to(&mut q, collar, m.secsish(0.25), Ease::Soft);
        s.sound(q.t, "arm.mill.felt", collar, 0.3, 1.2);
        s.to(&mut q, collar.off([-0.10, 0.10, -0.32]), m.secsish(0.4), Ease::Soft);
        self.hands[A] = q;
        self.says(s, q.t - 0.5, "hung");
        self.home(s, A, m.secsish(0.8));
        free + 0.2
    }
    /// Where the strap of an apron lies on them, by which it is held.
    fn strap(&self) -> P3 {
        STRAP.map(|v| v * self.big)
    }
    /// The bow at their nape is undone; the apron is lifted away by its strap, and folded, and patted.
    fn apron(&mut self, s: &mut Score, t: f32) -> f32 {
        let (m, rig) = (self.m, self.rig);
        let (id, fold) = (self.part(ITEM[APRON]), self.part(MORE[0]));
        self.climbs(s, t - 0.2, 0.9, 2.45);
        let bow = self.on([0.0, 0.475, 0.115]);
        for (h, x) in [(A, 1.0f32), (C, -1.0)] {
            let mut q = self.hands[h];
            q.t = q.t.max(t);
            s.point(&q, Way::Dir(Vec3::new(-x * 0.35, -0.5, -0.75).normalize()), 0.4);
            s.open(&q, 0.5, 0.3, Ease::Soft);
            s.to(&mut q, Spot::At(bow + Vec3::new(x * 0.06, 0.05, 0.14)), m.secsish(0.8), Ease::Soft);
            self.hands[h] = q;
        }
        let t0 = self.hands[A].t.max(self.hands[C].t);
        let knot = s.dice.chance(0.3);
        for (h, x) in [(A, 1.0f32), (C, -1.0)] {
            let mut q = self.hands[h];
            q.t = t0;
            s.to(&mut q, Spot::At(bow + Vec3::new(x * 0.025, 0.0, 0.0)), m.secsish(0.25), Ease::Soft);
            s.open(&q, 0.08, 0.12, Ease::Snap);
            s.wait(&mut q, 0.14);
            if knot {
                // a knot. It is picked at; and then it is not picked at any more
                for k in 0..3 { let v = if k % 2 == 0 { 0.03 } else { -0.01 }; s.to(&mut q, Spot::At(bow + Vec3::new(x * (0.03 + v), 0.02 * v * 30.0, 0.0)), 0.18, Ease::Soft); }
            }
            s.to(&mut q, Spot::At(bow + Vec3::new(x * 0.34, 0.03, 0.10)), m.secsish(0.4), Ease::Snap);
            s.open(&q, 0.6, 0.15, Ease::Out);
            self.hands[h] = q;
        }
        if knot {
            let mut q = self.hands[D];
            q.t = q.t.max(t0 - 0.3);
            s.point(&q, Way::DOWN, 0.4);
            s.open(&q, 1.0, 0.2, Ease::Snap);
            s.to(&mut q, Spot::At(bow + Vec3::Y * 0.12), m.secsish(0.7), Ease::Soft);
            q.t = q.t.max(self.hands[A].t - 0.45);
            s.to(&mut q, Spot::At(bow + Vec3::Y * 0.02), 0.12, Ease::Hit);
            s.open(&q, 0.0, 0.07, Ease::Hit);
            s.sound(q.t + 0.05, "arm.mill.snip", Spot::At(bow), 0.8, 1.0);
            self.says(s, q.t + 0.1, "knot");
            s.wait(&mut q, 0.2);
            s.home(&mut q, 0.8);
            self.hands[D] = q;
        } else { s.sound(self.hands[A].t - 0.2, "arm.mill.knot", Spot::At(bow), 0.5, 1.1); }
        self.home(s, A, m.secsish(0.7));
        // ---- off, by its strap
        let e = self.takes(s, C, id, Spot::limb(J::Seat, self.strap()), Quat::IDENTITY, self.on(STRAP), Vec3::new(-0.70, 0.45, -0.40), [0.0; 3]);
        self.strips(s, e, APRON);
        let seen = e;
        self.looks(s, e, Spot::On(self.carry[C], Vec3::Y * -0.2));
        let show = Vec3::new(-0.52, 2.16, -1.06);
        self.brings(s, C, m.secsish(0.8), show, [0.0, -12.0, 0.0], Ease::Oil);
        self.says(s, self.hands[C].t - 0.1, "apron");
        self.answers(s, self.hands[C].t + 0.8, "apron");
        self.wait(s, C, m.secsish(0.4));
        let free = self.hands[C].t;
        // ---- the other hand comes; corner to corner, and once more; and it is quite small
        let mut q = self.hands[A];
        q.t = q.t.max(self.hands[C].t - 0.7);
        s.point(&q, Way::Dir(Vec3::new(-0.8, -0.4, 0.2).normalize()), 0.4);
        s.open(&q, 0.5, 0.2, Ease::Soft);
        s.to(&mut q, Spot::At(show + Vec3::new(0.20, -0.52, 0.0)), 0.7, Ease::Soft);
        q.t = q.t.max(self.hands[C].t);
        s.open(&q, 0.05, 0.12, Ease::Snap);
        s.wait(&mut q, 0.12);
        s.to(&mut q, Spot::At(show + Vec3::new(0.12, -0.04, -0.03)), m.secsish(0.4), Ease::Soft);
        self.hands[C].t = q.t;
        s.sound(q.t, "arm.mill.fold", Spot::At(show), 0.4, 1.2);
        s.shown(id, q.t - 0.18, 0.18, false);
        s.rides(rig, fold, 0.0, 0.0, Spot::On(self.carry[C], Vec3::ZERO), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(fold, q.t - 0.14, 0.16, true);
        for _ in 0..2 { s.to(&mut q, Spot::At(show + Vec3::new(0.14, 0.08, -0.03)), 0.16, Ease::Soft); s.to(&mut q, Spot::At(show + Vec3::new(0.10, 0.02, 0.0)), 0.12, Ease::Hit); s.sound(q.t, "arm.mill.felt", Spot::At(show), 0.35, 1.2); }
        self.hands[A] = q;
        self.home(s, A, m.secsish(0.8));
        self.hands[C].t = q.t;
        self.watches(s, seen, q.t + 0.2, Spot::On(self.carry[C], Vec3::ZERO));
        self.weighs(s, fold, 0.10, 0.2);
        self.says(s, self.hands[C].t - 0.2, PRICE[APRON]);
        self.sends(s, fold, 0.12, [0.0; 3]);
        self.home(s, C, m.secsish(0.8));
        free
    }
    /// One foot, and the other. The crab has to come right down for that, and is quite near.
    fn shoes(&mut self, s: &mut Score, t: f32) -> f32 {
        let (m, rig, b) = (self.m, self.rig, self.big);
        let (id, stage) = (self.part(ITEM[SHOES]), self.part("stage"));
        self.climbs(s, t, m.secsish(1.3), 1.72);
        self.leans_over(s, t + 0.2, 1.0, 10.0, 0.0);
        self.says(s, t + 0.9, "foot");
        let first = s.dice.below(2);
        let mut t0 = t + m.secsish(0.9);
        for n in [first, 1 - first] {
            let (x, w, hold, pull) = if n == 0 { (1.0f32, J::AnkleR, A, C) } else { (-1.0, J::AnkleL, C, A) };
            let at = |up: f32, z: f32| Vec3::new(x * 0.106 * b, STAGE[1] + (0.090 + up) * b, STAGE[2] + z * b);
            let mut q = self.hands[hold];
            q.t = q.t.max(t0);
            s.point(&q, Way::Dir(Vec3::new(-x * 0.55, -0.55, -0.60).normalize()), 0.4);
            s.open(&q, 0.8, 0.3, Ease::Soft);
            s.to(&mut q, Spot::At(at(0.10, 0.0) + Vec3::new(x * 0.16, 0.06, 0.10)), m.secsish(0.7), Ease::Soft);
            s.to(&mut q, Spot::At(at(0.02, 0.0)), m.secsish(0.25), Ease::Soft);
            s.open(&q, 0.1, 0.14, Ease::Snap);
            s.wait(&mut q, 0.16);
            let tool = Spot::On(rig.arms[q.arm].tool, Vec3::NEG_Y * rig.arms[q.arm].l3);
            s.floor(0, q.t, None);
            s.pin(0, w, q.t, 0.12, tool, 1.0, Ease::Soft);
            s.to(&mut q, Spot::At(at(0.17, -0.10)), m.secsish(0.45), Ease::Oil);
            // the other hand draws it off by the heel
            let mut p = self.hands[pull];
            p.t = p.t.max(q.t - 0.6);
            s.point(&p, Way::Dir(Vec3::new(x * 0.5, -0.3, -0.6).normalize()), 0.4);
            s.open(&p, 0.7, 0.3, Ease::Soft);
            s.to(&mut p, Spot::At(at(0.10, 0.02) + Vec3::new(-x * 0.10, 0.02, 0.06)), m.secsish(0.6), Ease::Soft);
            p.t = p.t.max(q.t);
            s.open(&p, 0.1, 0.12, Ease::Snap);
            s.wait(&mut p, 0.12);
            s.to(&mut p, Spot::At(at(0.0, 0.10) + Vec3::new(-x * 0.16, -0.02, 0.02)), m.secsish(0.35), Ease::Snap);
            s.sound(p.t - 0.2, "arm.mill.slip", Spot::At(at(0.0, 0.0)), 0.5, 0.8);
            q.t = q.t.max(p.t - 0.2);
            s.to(&mut q, Spot::At(at(0.0, 0.0)), m.secsish(0.4), Ease::Soft);
            s.pin(0, w, q.t, 0.10, Spot::On(stage, Vec3::new(x * 0.106 * b, 0.090 * b, 0.0)), 1.0, Ease::Soft);
            s.floor(0, q.t, Some(Spot::At(STAGE.into())));
            s.open(&q, 0.8, 0.15, Ease::Out);
            s.to(&mut q, Spot::At(at(0.05, 0.0) + Vec3::new(x * 0.22, 0.10, 0.14)), m.secsish(0.3), Ease::Soft);
            self.hands[hold] = q;
            self.hands[pull] = p;
            t0 = q.t - 0.2;
        }
        // ---- both of them, by the laces
        let low = Vec3::new(-0.26, 0.86, -0.44);
        let mut q = self.hands[C];
        q.t = q.t.max(self.hands[A].t - 0.2);
        s.to(&mut q, Spot::At(low), m.secsish(0.3), Ease::Soft);
        self.put(s, C, q.t - 0.03, low, [0.0; 3]);
        s.to(&mut q, Spot::On(self.carry[C], Vec3::ZERO), 0.04, Ease::Line);
        self.hands[C] = q;
        s.rides(rig, id, 0.0, 0.0, Spot::On(self.carry[C], Vec3::ZERO), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(id, q.t - 0.05, 0.12, true);
        self.strips(s, q.t, SHOES);
        self.home(s, A, m.secsish(0.9));
        self.leans_over(s, q.t, 1.0, 0.0, 0.0);
        self.climbs(s, q.t, m.secsish(1.4), 2.6);
        let show = Vec3::new(-0.40, 1.72, -1.02);
        self.brings(s, C, m.secsish(1.0), show, [0.0, 0.0, 0.0], Ease::Oil);
        self.looks(s, q.t, Spot::On(self.carry[C], Vec3::Y * -0.25));
        let seen = self.hands[C].t - 0.4;
        self.says(s, self.hands[C].t, "shoes");
        self.answers(s, self.hands[C].t + 1.0, "shoes");
        for v in [22.0, -14.0, 0.0] { self.brings(s, C, 0.32, show, [0.0, 0.0, v], Ease::Soft); }
        let free = self.hands[C].t - 0.5;
        self.watches(s, seen, free + 0.6, Spot::On(self.carry[C], Vec3::Y * -0.2));
        self.puts_away(s, C, SHOES, 0.45);
        free
    }
    /// The last thing: what they see with. It is done very carefully.
    fn specs(&mut self, s: &mut Score, t: f32) -> f32 {
        let (m, j, b) = (self.m, self.j, self.big);
        let id = self.part(ITEM[SPECS]);
        let h = if s.dice.chance(0.6) { C } else { A };
        let x = if h == A { 1.0 } else { -1.0f32 };
        self.climbs(s, t - 0.2, 1.0, 2.62);
        self.leans_over(s, t, 0.9, 8.0, 0.0);
        self.hands[h].t = self.hands[h].t.max(t);
        self.looks(s, t, Spot::limb(J::Face, [0.0; 3]));
        if j.awake { s.sees(0, t, Some(Spot::On(self.part("gaze"), Vec3::ZERO))); s.fight(0, t, 0.5, 0.4); }
        let mut q = self.hands[h];
        s.point(&q, Way::Dir(Vec3::new(-x * 0.55, -0.30, 0.75).normalize()), 0.6);
        s.open(&q, 0.3, 0.4, Ease::Soft);
        s.to(&mut q, Spot::At(self.on([x * 0.10, 0.72, -0.50])), m.secsish(1.2), Ease::Stalk);
        s.wait(&mut q, 0.3 + 0.8 * j.cruel);
        s.cue(q.t, What::Dread(0.2));
        self.hands[h] = q;
        let e = self.takes(s, h, id, Spot::limb(J::Face, [0.0, 0.015 * b, -0.012]), Quat::IDENTITY, self.on([0.0, 0.690, -0.200]), Vec3::new(x * 0.45, 0.25, -0.85), [0.0; 3]);
        self.strips(s, e, SPECS);
        self.brings(s, h, m.secsish(0.8), self.on([x * 0.03, 0.72, -0.46]), [0.0; 3], Ease::Stalk);
        // everything has gone soft at the edges
        if j.awake { for k in 0..2 { for eye in 0..2 { let q = e + 0.35 + 0.45 * k as f32; s.lid(0, eye, q, 0.10, Some(0.1)); s.lid(0, eye, q + 0.14, 0.14, Some(1.0)); s.lid(0, eye, q + 0.32, 0.1, None); } } }
        self.says(s, self.hands[h].t, "specs");
        self.answers(s, self.hands[h].t + 1.0, "specs");
        self.brings(s, h, m.secsish(0.9), Vec3::new(x * 0.22, 2.36, -0.40), [-20.0, 180.0, 0.0], Ease::Soft);
        self.looks(s, self.hands[h].t - 0.5, Spot::On(self.carry[h], Vec3::ZERO));
        self.wait(s, h, m.secsish(0.7));
        self.leans_over(s, self.hands[h].t, 0.8, 0.0, 0.0);
        let free = self.hands[h].t;
        self.puts_away(s, h, SPECS, 0.02);
        free
    }

    // ---------------------------------------------------------------- what can be asked of it

    fn list(&mut self, s: &mut Score) {
        let t = self.stands(s);
        self.says(s, t + 0.1, "list");
        let t = self.brushes(s, t + 0.2, &[[-0.19, 0.44, 0.0], [0.19, 0.44, 0.0]]);
        let mut t = t.max(self.hands[A].t) + 0.1;
        for i in 0..7 {
            if self.has & 1 << i == 0 { continue; }
            t = match i { BAG => self.bag(s, t), PAPER => self.paper(s, t), HAT => self.hat(s, t), COAT => self.coat(s, t), APRON => self.apron(s, t), SHOES => self.shoes(s, t), _ => self.specs(s, t) };
            t += self.j.cruel * s.dice.range(0.0, 0.7);
        }
        // ---- and there it hangs, as if they were in it; and moves off beside them, at their own height
        let mut t = t.max(self.hands[A].t - 1.6).max(self.hands[C].t - 2.4);
        if self.has & 1 << COAT != 0 {
            let hook = self.part(HANG[0]);
            // (they are turned towards it, so that they see it go)
            let e = self.turns_them(s, t, 1.3, -84.0);
            if self.j.awake { s.sees(0, t + 0.6, Some(Spot::On(hook, Vec3::new(0.0, -0.15, -0.2)))); }
            self.looks(s, t, Spot::On(hook, Vec3::Y * -0.3));
            self.says(s, e - 0.2, "off");
            self.answers(s, e + 1.4, "off");
            s.cue(e + 0.8, What::Dread(0.35));
            let t0 = e + 0.4 + 0.8 * self.j.cruel;
            let e = self.runs(s, t0, 6.5);
            // (as it goes in at the back, it is nobody's any more)
            for i in 0..7 { s.shown(self.part(ITEM[i]), e + 0.1, 0.05, false); }
            if self.j.awake { s.sees(0, t0 + 2.6, Some(Spot::On(self.part("gaze"), Vec3::ZERO))); }
            t = self.turns_them(s, t0 + 2.4 + 0.8 * self.j.cruel, 1.2, 0.0) - 0.3;
        }
        self.dismisses(s, t, true);
    }
    /// No list. Their coat is drawn off them from behind in one pull and held up before them, by both its shoulders; and there it is cut in two, from the collar to the hem, so that it goes into
    /// the sack. The rest goes after it.
    fn sack(&mut self, s: &mut Score) {
        let (m, j, rig, d) = (self.m, self.j, self.rig, self.d);
        let t = self.stands(s);
        self.says(s, t, "sack");
        self.climbs(s, t, 1.0, 2.70);
        self.leans_over(s, t + 0.1, 0.9, 6.0, 0.0);
        self.looks(s, t, Spot::At(self.on([0.0, 0.46, 0.06])));
        let (coat, halves) = (self.part(ITEM[COAT]), [self.part(MORE[3]), self.part(MORE[4])]);
        let (sack, basket) = (self.part(MORE[2]), self.part(BASKET[0]));
        let mouth = Vec3::from(WIRE[0]) + Vec3::new(BESIDE[0], 0.10, 0.0);
        s.rides(rig, sack, 0.0, 0.0, Spot::On(basket, Vec3::Y * 0.10), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(sack, 0.2, 0.05, true);
        s.go(sack, Dof::Wide, 0.0, 0.01, -0.45, Ease::Line);
        let rest: Vec<usize> = [HAT, BAG, APRON].into_iter().filter(|i| self.has & 1 << i != 0).collect();
        let some = (rest.len() + if self.has & 1 << COAT != 0 { 2 } else { 0 }).max(1) as f32;
        let mut full = 0.0;
        if self.has & 1 << COAT != 0 {
            // ---- two hands at the collar, behind them: they only hear it
            self.answers(s, t + 0.9, "back");
            if j.awake { for (dt, x) in [(0.5f32, 0.55f32), (1.1, -0.55)] { s.sees(0, t + dt, Some(Spot::limb(J::Chest, [x, 0.28, -0.12]))); } s.sees(0, t + 1.8, Some(Spot::On(self.part("gaze"), Vec3::ZERO))); }
            let nape = self.on([0.0, 0.455, 0.085]);
            for (h, x) in [(A, 1.0f32), (C, -1.0)] {
                let mut q = self.hands[h];
                q.t = q.t.max(t + 0.2);
                s.point(&q, Way::Dir(Vec3::new(-x * 0.25, -0.45, -0.85).normalize()), 0.4);
                s.open(&q, 0.7, 0.2, Ease::Soft);
                s.to(&mut q, Spot::At(nape + Vec3::new(x * 0.13, 0.05, 0.16)), m.secsish(0.7), Ease::Soft);
                s.to(&mut q, Spot::At(nape + Vec3::new(x * 0.12, 0.0, 0.0)), m.secsish(0.25), Ease::Soft);
                s.open(&q, 0.08, 0.15, Ease::Snap);
                s.wait(&mut q, 0.20 + 0.7 * j.cruel);
                self.hands[h] = q;
            }
            let t0 = self.hands[A].t.max(self.hands[C].t);
            // ---- both wrists are let go for as long as it takes, and are fetched back
            for i in 0..2 {
                let (x, w) = if i == 0 { (-1.0f32, J::WristL) } else { (1.0, J::WristR) };
                if j.has & [4u8, 8][i] == 0 { continue; }
                d.lets_go(s, w, t0 - 0.05);
                let was = s.pinned(0, w).unwrap_or(Spot::At(self.cuff(x)));
                s.pin(0, w, t0 - 0.05, 0.05, was, 1.0, Ease::Soft);
                let q = s.pin(0, w, t0 + 0.02, 0.30, Spot::At(self.on([x * 0.40, 0.20, 0.10])), 1.0, Ease::Out);
                let q = s.pin(0, w, q + 0.12, m.secsish(0.55), Spot::On(d.cuffs[i], Vec3::ZERO), 1.0, Ease::Soft);
                s.sound(q, "arm.mill.cuff", Spot::At(self.cuff(x)), 0.5, 1.0);
            }
            self.put(s, A, t0 - 0.03, nape, [0.0; 3]);
            for (h, x) in [(A, 1.0f32), (C, -1.0)] { self.hands[h].t = t0; let mut q = self.hands[h]; s.to(&mut q, Spot::On(self.carry[A], Vec3::new(x * 0.12, 0.0, 0.0)), 0.04, Ease::Line); self.hands[h] = q; }
            s.rides(rig, coat, 0.0, 0.0, Spot::limb(J::Chest, [0.0, 0.193 * self.big, 0.075 * self.big]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.shown(coat, t0, 0.02, true);
            s.rides(rig, coat, t0, 0.12, Spot::On(self.carry[A], Vec3::ZERO), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
            s.sound(t0 + 0.05, "arm.mill.strap", Spot::On(self.carry[A], Vec3::ZERO), 0.7, 0.8);
            s.cue(t0 + 0.05, What::Hurt(0.08));
            s.deed(t0 + 0.06, Deed::Strip(SHARE[COAT]));
            self.strains(s, t0, 0.8);
            self.brings(s, A, 0.35, nape + Vec3::new(0.0, 0.42, 0.34), [-16.0, 0.0, 0.0], Ease::Snap);
            // ---- over their head with it, and down before them: a good coat. One can see that it was a good coat
            let show = Vec3::new(-0.66, 2.30, -0.98);
            self.looks(s, self.hands[A].t, Spot::On(self.carry[A], Vec3::Y * -0.3));
            self.brings(s, A, m.secsish(0.55), Vec3::new(-0.16, self.on([0.0, 1.36, 0.0]).y.min(2.86), -0.62), [-6.0, 0.0, 0.0], Ease::Soft);
            self.brings(s, A, m.secsish(0.60), show, [0.0, 0.0, 0.0], Ease::Soft);
            self.climbs(s, self.hands[A].t - 1.0, 1.1, 2.52);
            self.watches(s, self.hands[A].t - 0.9, self.hands[A].t + 1.0, Spot::On(self.carry[A], Vec3::Y * -0.25));
            self.wait(s, A, 0.25 + 1.4 * j.cruel);
            let t1 = self.hands[A].t;
            self.says(s, t1 - 0.3, "good");
            // ---- the shears try the air, once; twice; and then down the middle of it
            let mut q = self.hands[D];
            q.t = q.t.max(t1 - 0.9);
            s.point(&q, Way::DOWN, 0.5);
            s.open(&q, 0.2, 0.2, Ease::Soft);
            s.to(&mut q, Spot::At(show + Vec3::new(0.0, 0.24, -0.16)), m.secsish(0.9), Ease::Stalk);
            for v in [1.0, 0.0, 1.0] { s.open(&q, v, 0.10, Ease::Hit); s.wait(&mut q, 0.17); }
            s.sound(q.t - 0.2, "arm.mill.snick", Spot::At(show), 0.7, 1.0);
            s.cue(q.t, What::Dread(0.35));
            if j.awake { s.sees(0, q.t - 0.2, Some(Spot::On(rig.arms[q.arm].tool, Vec3::NEG_Y * 0.1))); }
            let from = q.t;
            let n = s.dice.int(6, 8);
            for i in 0..=n {
                let y = -0.03 - 0.90 * i as f32 / n as f32;
                let at = Spot::At(show + Vec3::new(0.012 * (i % 2) as f32, y, -0.165));
                s.open(&q, 0.9, 0.07, Ease::Out);
                s.to(&mut q, at.off([0.0, 0.05, 0.0]), m.secsish(if i == 0 { 0.4 } else { 0.10 }), Ease::Soft);
                s.to(&mut q, at, 0.07, Ease::Hit);
                s.open(&q, 0.0, 0.07, Ease::Hit);
                s.sound(q.t + 0.05, "arm.mill.snip", at, 0.7, 0.95 + 0.03 * i as f32);
                s.fx(q.t, 0.08, Fx::Dust, at, [0.0, -0.6, -0.4], 0.10);
                // ---- it comes apart from above: each hand has its own half from now on, and they still hang together at the hem
                if i == 0 {
                    let t = q.t + 0.06;
                    self.put(s, C, t - 0.01, show, [0.0; 3]);
                    for (k, h) in [(0usize, C), (1, A)] {
                        s.rides(rig, halves[k], 0.0, 0.0, Spot::On(self.carry[h], Vec3::ZERO), Quat::IDENTITY, Ease::Line, [0.0; 3]);
                        s.shown(halves[k], t, 0.02, true);
                    }
                    s.shown(coat, t, 0.02, false);
                    for (h, x) in [(A, 1.0f32), (C, -1.0)] { self.hands[h].t = t; let mut q = self.hands[h]; s.to(&mut q, Spot::On(self.carry[h], Vec3::new(x * 0.12, 0.0, 0.0)), 0.04, Ease::Line); self.hands[h] = q; self.hands[h].t = t; }
                } else {
                    let deg = 9.0 * i as f32 / n as f32;
                    for (h, x) in [(A, 1.0f32), (C, -1.0)] { self.hands[h].t = self.hands[h].t.max(q.t); self.brings(s, h, 0.12, show + Vec3::new(x * 0.90 * deg.to_radians().sin(), 0.0, 0.0), [0.0, 0.0, -x * deg], Ease::Out); }
                }
                s.wait(&mut q, 0.09 + 0.10 * j.cruel);
                // (something hard: a seam that somebody has sewn twice)
                if i == n / 2 && s.dice.chance(0.4) { for _ in 0..2 { s.open(&q, 0.6, 0.06, Ease::Out); s.wait(&mut q, 0.07); s.open(&q, 0.0, 0.05, Ease::Hit); s.wait(&mut q, 0.07); } s.sound(q.t, "arm.mill.snip", at, 0.9, 0.75); }
            }
            self.answers(s, from + 0.9, "cut");
            let t2 = q.t;
            s.to(&mut q, Spot::At(show + Vec3::new(0.06, -0.50, -0.30)), 0.3, Ease::Out);
            s.home(&mut q, 1.0);
            self.hands[D] = q;
            // ---- and it is two
            for h in [A, C] { self.hands[h].t = self.hands[h].t.max(t2); }
            self.brings(s, A, 0.35, show + Vec3::new(0.30, 0.02, -0.06), [0.0, 0.0, 6.0], Ease::Snap);
            self.brings(s, C, 0.35, show + Vec3::new(-0.26, 0.02, 0.06), [0.0, 0.0, -6.0], Ease::Snap);
            s.sound(t2 + 0.1, "arm.mill.tear", Spot::At(show), 0.5, 1.2);
            // (one button is left over. It rolls, and nobody looks at anything else)
            if s.dice.chance(0.7) { self.scatters(s, t2 + 0.05, show + Vec3::new(0.05, -0.3, 0.10), 1); }
            self.watches(s, t2 + 0.1, t2 + 1.0, Spot::On(self.carry[A], Vec3::Y * -0.3));
            self.says(s, t2 + 0.9, "stuff");
            self.climbs(s, t2 + 0.4, 1.0, 2.45);
            // each half by itself; and the second waits before their eyes until there is room for it
            full += 1.0;
            self.stuffs(s, &[halves[0]], mouth, full / some);
            self.passes(s, A, C, halves[1]);
            full += 1.0;
            self.stuffs(s, &[halves[1]], mouth, full / some);
        } else { self.climbs(s, t + 1.0, 1.0, 2.45); self.says(s, t + 1.2, "stuff"); }
        // ---- and whatever else there is, one after another, without a look at it
        for (n, item) in rest.into_iter().enumerate() {
            let id = self.part(ITEM[item]);
            let b = self.big;
            let (at, lies, world, way, rot): (Spot, Quat, Vec3, Vec3, P3) = match item {
                HAT => (Spot::limb(J::Head, [0.0, 0.265 * b, 0.01]), Quat::IDENTITY, self.on([0.0, 0.943, 0.0]), Vec3::new(-0.15, 0.95, 0.20), [0.0; 3]),
                BAG => (Spot::limb(J::Chest, [-0.20 * b, 0.145 * b, 0.0]), Quat::from_rotation_y(FRAC_PI_2), self.on([-0.20, 0.407, 0.0]), Vec3::new(-0.5, 0.75, -0.35), [0.0, 90.0, 0.0]),
                _ => (Spot::limb(J::Seat, self.strap()), Quat::IDENTITY, self.on(STRAP), Vec3::new(-0.70, 0.45, -0.40), [0.0; 3]),
            };
            // (an apron is tied. There is no time for that)
            if item == APRON {
                let mut q = self.hands[D];
                let bow = self.on([0.02, 0.485, 0.115]);
                q.t = q.t.max(self.hands[C].t - 0.6);
                s.point(&q, Way::DOWN, 0.4);
                s.open(&q, 1.0, 0.2, Ease::Snap);
                s.to(&mut q, Spot::At(bow + Vec3::Y * 0.14), m.secsish(0.7), Ease::Soft);
                s.to(&mut q, Spot::At(bow + Vec3::Y * 0.02), 0.12, Ease::Hit);
                s.open(&q, 0.0, 0.07, Ease::Hit);
                s.sound(q.t + 0.05, "arm.mill.snip", Spot::At(bow), 0.8, 1.0);
                s.wait(&mut q, 0.15);
                self.hands[C].t = self.hands[C].t.max(q.t - 0.9);
                s.home(&mut q, 0.8);
                self.hands[D] = q;
            }
            let e = self.takes(s, C, id, at, lies, world, way, rot);
            if n == 0 { self.watches(s, e, e + 1.4, Spot::On(self.carry[C], Vec3::Y * -0.1)); }
            self.brings(s, C, m.secsish(0.4), world + way.normalize() * 0.28, rot, Ease::Snap);
            full += 1.0;
            self.stuffs(s, &[id], mouth, full / some);
        }
        s.deed(self.hands[C].t, Deed::Strip(SHARE[SHOES]));
        // tied, and patted: one would think that somebody was in it
        let mut q = self.hands[C];
        s.to(&mut q, Spot::At(mouth + Vec3::Y * 0.03), 0.2, Ease::Soft);
        s.sound(q.t + 0.1, "arm.mill.knot", Spot::At(mouth), 0.6, 0.9);
        s.open(&q, 0.05, 0.12, Ease::Snap);
        s.wait(&mut q, 0.28);
        self.hands[C] = q;
        s.deed(q.t, Deed::Strip(1.0));
        self.says(s, self.hands[C].t - 0.2, "sacked");
        let up = self.hands[C].t;
        self.flies(s, 0, up, Some(sack));
        let mut q = self.hands[C];
        s.open(&q, 0.8, 0.15, Ease::Out);
        s.to(&mut q, Spot::At(mouth + Vec3::new(0.10, 0.30, -0.10)), 0.3, Ease::Out);
        self.hands[C] = q;
        self.home(s, C, 0.8);
        self.listens_after(s, up - 0.1, -2.4, 1.3);
        self.climbs(s, up + 0.3, 1.2, CRAB[1]);
        self.dismisses_with(s, up + 0.9, s.dice.clone().chance(0.4), 0.0);
    }

    /// A fist is opened, finger by finger; a collar is turned up, cuffs are shaken out, the shoulder blades are knocked at. Something is always found.
    fn search(&mut self, s: &mut Score) {
        let (m, j, rig, d, b) = (self.m, self.j, self.rig, self.d, self.big);
        let t = self.stands(s);
        self.says(s, t, "search");
        self.climbs(s, t, 1.0, 2.40);
        self.leans_over(s, t + 0.2, 1.0, 5.0, 0.0);
        let key = self.part(MORE[1]);
        let arms: Vec<usize> = (0..2).filter(|i| j.has & [4u8, 8][*i] != 0).collect();
        // (which of the two has something in it: nobody knows that but they)
        let has = if arms.is_empty() { 9 } else { *s.dice.pick(&arms) };
        for i in &arms { s.fist(0, *i, 0.0, 0.1, Some(1.0)); }
        let mut order = vec![0usize, 1, 2, 3, 4];
        s.dice.shuffle(&mut order);
        // (hands first, or last; and not everything is looked at every time)
        order.retain(|o| *o != 0);
        order.truncate(3);
        if s.dice.chance(0.65) { order.insert(0, 0) } else { order.push(0) }
        let mut t = t + 0.4;
        for what in order {
            match what {
                // ---- the hands
                0 => for i in arms.iter().copied() {
                    let (x, w, hand, h) = if i == 0 { (-1.0f32, J::WristL, J::HandL, C) } else { (1.0, J::WristR, J::HandR, A) };
                    let o = 1 - h;
                    let cuff = self.cuff(x);
                    let mut q = self.hands[h];
                    q.t = q.t.max(t);
                    s.point(&q, Way::Dir(Vec3::new(-x * 0.8, -0.35, -0.45).normalize()), 0.4);
                    s.open(&q, 0.8, 0.3, Ease::Soft);
                    s.to(&mut q, Spot::At(cuff + Vec3::new(x * 0.16, 0.0, 0.10)), m.secsish(0.7), Ease::Soft);
                    s.to(&mut q, Spot::At(cuff + Vec3::new(x * 0.02, -0.02, 0.0)), m.secsish(0.25), Ease::Soft);
                    s.open(&q, 0.1, 0.14, Ease::Snap);
                    s.wait(&mut q, 0.15);
                    d.lets_go(s, w, q.t - 0.04);
                    s.pin(0, w, q.t, 0.10, Spot::On(rig.arms[q.arm].tool, Vec3::NEG_Y * rig.arms[q.arm].l3), 1.0, Ease::Soft);
                    // a little higher, and before them, where the light is: they have to look up at it; and one sees their face
                    let place = self.on([x * 0.35, 0.77, -0.16]);
                    s.to(&mut q, Spot::At(place), m.secsish(0.7), Ease::Oil);
                    self.watches(s, q.t - 0.6, q.t + m.secsish(3.4), Spot::limb(hand, [0.0; 3]));
                    self.looks(s, q.t - 0.5, Spot::limb(hand, [0.0; 3]));
                    self.says(s, q.t - 0.3, if i == has { "open" } else { "hand" });
                    // ---- the other hand goes about it one finger at a time
                    let mut p = self.hands[o];
                    p.t = p.t.max(q.t - 0.7);
                    s.point(&p, Way::Dir(Vec3::new(x * 0.6, -0.55, 0.4).normalize()), 0.4);
                    s.open(&p, 0.15, 0.3, Ease::Soft);
                    let palm = |k: f32| Spot::limb(hand, [0.024 * (k - 1.5), -0.045, -0.035]);
                    s.to(&mut p, palm(0.0).off([0.0, 0.0, -0.09]), m.secsish(0.7), Ease::Soft);
                    p.t = p.t.max(q.t);
                    if i == has { s.rides(rig, key, 0.0, 0.0, Spot::limb(hand, [0.0, -0.045 * b, -0.012]), Quat::from_rotation_z(1.2), Ease::Line, [0.0; 3]); }
                    for k in 0..4 {
                        s.to(&mut p, palm(k as f32), m.secsish(0.22), Ease::Soft);
                        // (whoever has something in it does not let go of it at once)
                        if i == has && k > 0 { let w = 0.12 + 0.35 * j.fight; s.shake(&p, w, 0.004, 21.0); s.wait(&mut p, w); }
                        s.to(&mut p, palm(k as f32).off([0.0, -0.03, -0.06]), m.secsish(0.24), Ease::Oil);
                        s.fist(0, i, p.t - 0.2, 0.2, Some(0.75 - 0.25 * k as f32));
                        s.sound(p.t - 0.05, "arm.mill.finger", Spot::limb(hand, [0.0; 3]), 0.55, 0.95 + 0.06 * k as f32);
                        s.cue(p.t, What::Hurt(0.05 + 0.12 * j.cruel));
                        if i == has && k == 2 { s.shown(key, p.t - 0.1, 0.05, true); s.cue(p.t, What::Dread(0.25)); self.answers(s, p.t + 0.3, "mine"); }
                    }
                    if i == has {
                        // ---- out with it: held up, shown to them, weighed. It weighs nothing
                        s.to(&mut p, Spot::limb(hand, [0.0, -0.04, -0.02]), m.secsish(0.3), Ease::Soft);
                        s.open(&p, 0.02, 0.12, Ease::Snap);
                        s.wait(&mut p, 0.13);
                        let at = place + Vec3::new(0.0, -0.05, -0.05);
                        self.put(s, o, p.t - 0.02, at, [0.0; 3]);
                        s.to(&mut p, Spot::On(self.carry[o], Vec3::ZERO), 0.10, Ease::Line);
                        self.hands[o] = p;
                        s.rides(rig, key, p.t - 0.08, 0.12, Spot::On(self.carry[o], Vec3::ZERO), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
                        self.brings(s, o, m.secsish(0.6), self.on([-x * 0.34, 0.92, -0.40]), [0.0, 40.0, 0.0], Ease::Soft);
                        self.looks(s, p.t, Spot::On(self.carry[o], Vec3::ZERO));
                        self.watches(s, p.t, self.hands[o].t + 1.4, Spot::On(self.carry[o], Vec3::ZERO));
                        self.says(s, self.hands[o].t, "found");
                        s.deed(self.hands[o].t + 0.3, Deed::Strip(0.6));
                        for v in [130.0, 10.0] { self.brings(s, o, m.secsish(0.5), self.on([-x * 0.34, 0.92, -0.40]), [0.0, v, 0.0], Ease::Soft); }
                    } else {
                        s.to(&mut p, palm(1.5).off([0.0, 0.0, -0.13]), 0.3, Ease::Out);
                        self.hands[o] = p;
                        self.home(s, o, m.secsish(0.7));
                    }
                    q.t = q.t.max(p.t);
                    s.fist(0, i, q.t, 0.5, None);
                    s.to(&mut q, Spot::At(cuff), m.secsish(0.6), Ease::Soft);
                    s.pin(0, w, q.t, 0.12, Spot::On(d.cuffs[i], Vec3::ZERO), 1.0, Ease::Soft);
                    s.sound(q.t + 0.1, "arm.mill.cuff", Spot::At(cuff), 0.5, 1.0);
                    s.open(&q, 0.8, 0.15, Ease::Out);
                    s.to(&mut q, Spot::At(cuff + Vec3::new(x * 0.2, 0.05, 0.12)), 0.3, Ease::Soft);
                    self.hands[h] = q;
                    t = q.t - 0.1;
                    if i == has {
                        // (and the key goes where everything goes)
                        self.hands[o].t = self.hands[o].t.max(q.t - 1.2);
                        if o == A { self.passes(s, A, C, key); }
                        self.weighs(s, key, 0.12, 0.01);
                        self.sends(s, key, 0.12, [0.0; 3]);
                        self.home(s, C, 0.8);
                        t = t.max(self.hands[C].t - 2.0);
                    }
                },
                // ---- the collar, from the nape as far as the shoulders, with two fingers of each hand
                1 => {
                    for (h, x) in [(A, 1.0f32), (C, -1.0)] {
                        let mut q = self.hands[h];
                        q.t = q.t.max(t);
                        s.point(&q, Way::Dir(Vec3::new(-x * 0.55, -0.55, -0.55).normalize()), 0.4);
                        s.open(&q, 0.12, 0.3, Ease::Soft);
                        s.to(&mut q, Spot::At(self.on([x * 0.03, 0.475, 0.105])), m.secsish(0.8), Ease::Soft);
                        for p in [[0.075f32, 0.478, 0.070], [0.110, 0.468, 0.025]] { s.to(&mut q, Spot::At(self.on([x * p[0], p[1], p[2]])), m.secsish(0.42), Ease::Soft); s.sound(q.t - 0.2, "arm.mill.felt", Spot::At(self.on([0.0, 0.45, 0.0])), 0.3, 1.2); }
                        self.hands[h] = q;
                        t = t.max(q.t);
                    }
                    self.says(s, t - 0.8, "collar");
                    for h in [A, C] { self.home(s, h, m.secsish(0.7)); }
                }
                // ---- between the shoulder blades, knock by knock. One of them sounds otherwise
                2 => {
                    let mut q = self.hands[A];
                    q.t = q.t.max(t);
                    s.point(&q, Way::Dir(Vec3::new(-0.3, -0.5, -0.8).normalize()), 0.4);
                    s.open(&q, 0.05, 0.3, Ease::Soft);
                    let bad = s.dice.int(2, 4);
                    for i in 0..5 {
                        let at = Spot::At(self.on([0.09 * (i % 2) as f32 - 0.045, 0.40 - 0.036 * i as f32, 0.150]));
                        s.to(&mut q, at.off([0.0, 0.0, 0.08]), m.secsish(if i == 0 { 0.8 } else { 0.18 }), Ease::Soft);
                        s.to(&mut q, at, 0.08, Ease::Hit);
                        s.sound(q.t, if i == bad { "arm.mill.ring1" } else { "arm.mill.tap" }, at, 0.6, 1.0);
                        if i == bad {
                            // again; and again; and it holds still with its finger on it
                            s.to(&mut q, at.off([0.0, 0.0, 0.07]), 0.25, Ease::Soft);
                            s.wait(&mut q, 0.4 + 0.5 * j.cruel);
                            for _ in 0..2 { s.to(&mut q, at, 0.09, Ease::Hit); s.sound(q.t, "arm.mill.ring1", at, 0.7, 0.95); s.to(&mut q, at.off([0.0, 0.0, 0.06]), 0.16, Ease::Out); }
                            self.says(s, q.t, "hollow");
                            s.cue(q.t, What::Dread(0.3));
                            self.answers(s, q.t + 1.0, "hollow");
                            s.wait(&mut q, 0.5);
                            break;
                        }
                        s.to(&mut q, at.off([0.0, 0.0, 0.06]), 0.10, Ease::Out);
                    }
                    self.hands[A] = q;
                    t = q.t;
                    // what was in the lining is a letter, folded very small
                    if self.has & 1 << PAPER != 0 {
                        let id = self.part(ITEM[PAPER]);
                        let at = [0.02f32, 0.40 - 0.036 * bad as f32, 0.12];
                        let e = self.takes(s, C, id, Spot::limb(J::Seat, [at[0] * b, at[1] * b, at[2] * b]), Quat::IDENTITY, self.on(at), Vec3::new(-0.4, 0.4, 0.75), [0.0; 3]);
                        s.sound(e, "arm.mill.thread", Spot::At(self.on(at)), 0.6, 1.0);
                        self.has &= !(1 << PAPER);
                        self.brings(s, C, m.secsish(0.9), Vec3::new(-0.30, 2.30, -0.40), [-22.0, 0.0, 0.0], Ease::Soft);
                        self.looks(s, e, Spot::On(self.carry[C], Vec3::ZERO));
                        self.says(s, self.hands[C].t, "letter");
                        s.deed(self.hands[C].t + 0.2, Deed::Ask);
                        self.answers(s, self.hands[C].t + 1.2, "letter");
                        self.wait(s, C, m.secsish(1.0));
                        self.sends(s, id, 0.16, [-70.0, 20.0, 0.0]);
                        self.home(s, C, 0.8);
                        t = self.hands[C].t - 2.6;
                    }
                    self.home(s, A, 0.9);
                }
                // ---- through their hair with the brush: a pin falls out, or a coin
                3 => {
                    let e = self.brushes(s, t, &[[-0.13, 0.80, 0.02], [0.13, 0.82, 0.02], [0.02, 0.90, 0.10]]);
                    self.scatters(s, e - 0.6, self.on([0.10, 0.75, 0.14]), 1);
                    self.says(s, e - 0.2, "hair");
                    t = e;
                }
                // ---- both cuffs at once: turned back, and shaken out. A crumb falls; or a coin
                _ => {
                    for (h, x) in [(A, 1.0f32), (C, -1.0)] {
                        let i = if h == A { 1 } else { 0 };
                        if !arms.contains(&i) { continue; }
                        let cuff = self.cuff(x);
                        let mut q = self.hands[h];
                        q.t = q.t.max(t);
                        s.point(&q, Way::Dir(Vec3::new(-x * 0.9, -0.3, -0.25).normalize()), 0.4);
                        s.open(&q, 0.6, 0.3, Ease::Soft);
                        s.to(&mut q, Spot::At(cuff + Vec3::new(x * 0.17, 0.0, 0.08)), m.secsish(0.8), Ease::Soft);
                        s.to(&mut q, Spot::At(cuff + Vec3::new(x * 0.03, -0.08, 0.0)), m.secsish(0.25), Ease::Soft);
                        s.open(&q, 0.12, 0.12, Ease::Snap);
                        s.wait(&mut q, 0.14);
                        for _ in 0..s.dice.int(2, 3) { s.shake(&q, 0.32, 0.012, 13.0); s.sound(q.t, "arm.mill.strap", Spot::At(cuff), 0.4, 1.3); s.wait(&mut q, 0.32); s.wait(&mut q, 0.12); }
                        s.fx(q.t - 0.4, 0.4, Fx::Dust, Spot::At(cuff - Vec3::Y * 0.10), [0.0, -1.0, 0.0], 0.4);
                        s.open(&q, 0.6, 0.12, Ease::Out);
                        self.hands[h] = q;
                        t = t.max(q.t);
                    }
                    if s.dice.chance(0.5) { let x = s.dice.sign(); self.scatters(s, t - 0.5, self.cuff(x) - Vec3::Y * 0.08, 1); }
                    self.says(s, t - 0.7, "arms");
                    for h in [A, C] { self.home(s, h, m.secsish(0.7)); }
                }
            }
            t += 0.15 + 0.4 * j.cruel;
        }
        // ---- whatever else they have goes with it, in one handful
        let left: Vec<usize> = (0..7).filter(|i| self.has & 1 << i != 0 && *i != COAT && *i != SPECS).collect();
        if let Some(i) = left.first().copied() {
            let t0 = t.max(self.hands[C].t - 0.3);
            match i { BAG => { self.bag(s, t0); } HAT => { self.hat(s, t0); } APRON => { self.apron(s, t0); } SHOES => { self.shoes(s, t0); } _ => {} }
            t = self.hands[C].t.max(self.hands[A].t) - 1.4;
        }
        self.says(s, t + 0.2, "clean");
        self.dismisses(s, t.max(self.hands[C].t - 1.6).max(self.hands[A].t - 1.6) + 0.3, true);
    }

    /// Two things are held up. They may keep one, and have to say which.
    fn keep(&mut self, s: &mut Score) {
        let (m, j, rig, b) = (self.m, self.j, self.rig, self.big);
        let t = self.stands(s);
        self.says(s, t, "keep");
        // ---- the rest goes without much being said
        let mut t = self.brushes(s, t, &[[0.0, 0.46, 0.05]]);
        if self.has & 1 << COAT != 0 { self.dresses = true; t = self.coat(s, t); t = t.max(self.hands[A].t - 1.0); }
        s.deed(t, Deed::Strip(0.70));
        // ---- what the two are: whatever is smallest
        let mut two: Vec<usize> = [SPECS, PAPER, HAT, BAG].into_iter().filter(|i| self.has & 1 << i != 0).collect();
        for i in [PAPER, HAT, SPECS] { if two.len() < 2 && !two.contains(&i) { two.push(i); } }
        two.truncate(2);
        if s.dice.chance(0.5) { two.reverse(); }
        self.climbs(s, t, 1.2, 2.70);
        self.leans_over(s, t + 0.4, 1.0, 6.0, 0.0);
        let mut up = t;
        for (h, x, i) in [(A, 1.0f32, two[0]), (C, -1.0, two[1])] {
            let id = self.part(ITEM[i]);
            self.hands[h].t = self.hands[h].t.max(t);
            let (at, lies, from, way): (Spot, Quat, Vec3, Vec3) = match i {
                HAT => (Spot::limb(J::Head, [0.0, 0.265 * b, 0.01]), Quat::IDENTITY, self.on([0.0, 0.943, 0.0]), Vec3::new(x * 0.3, 0.9, 0.2)),
                SPECS => (Spot::limb(J::Face, [0.0, 0.015 * b, -0.012]), Quat::IDENTITY, self.on([0.0, 0.690, -0.200]), Vec3::new(x * 0.5, 0.3, -0.8)),
                BAG => (Spot::limb(J::Chest, [x * 0.20 * b, 0.145 * b, 0.0]), Quat::from_rotation_y(1.57), self.on([x * 0.20, 0.407, 0.0]), Vec3::new(x * 0.5, 0.75, -0.35)),
                _ => (Spot::At(self.pocket(x)), Quat::IDENTITY, self.pocket(x), Vec3::new(x * 0.65, 0.60, -0.45)),
            };
            let e = self.takes(s, h, id, at, lies, from, way, [0.0; 3]);
            let high = if i == BAG { 0.96 } else { 0.60 };
            self.brings(s, h, m.secsish(1.0), self.on([x * 0.38, high, -0.50]), [0.0; 3], Ease::Soft);
            let _ = e;
            up = up.max(self.hands[h].t);
        }
        for h in [A, C] { self.hands[h].t = up; }
        self.says(s, up + 0.1, "one");
        s.deed(up + 0.3, Deed::Ask);
        self.answers(s, up + 1.6, "which");
        // ---- they look from the one to the other. It has all the time there is; the two things tremble a little, for whoever holds them is not quite still either
        let long = 5.0 + 1.8 * j.cruel;
        let which = s.dice.below(2);
        let mut q = up + 0.6;
        let mut at = s.dice.below(2);
        let mut look = 1.3;
        while q < up + long - 1.2 {
            if j.awake { s.sees(0, q, Some(Spot::On(self.carry[at], Vec3::Y * -0.05))); }
            self.looks(s, q + 0.2, Spot::On(self.carry[at], Vec3::ZERO));
            q += look * s.dice.range(0.8, 1.2);
            look = (look * 0.72).max(0.28);
            at = 1 - at;
        }
        if j.awake { s.sees(0, up + long - 1.1, Some(Spot::On(self.carry[which], Vec3::Y * -0.05))); }
        self.looks(s, up + long - 0.9, Spot::limb(J::Face, [0.0; 3]));
        for (h, x) in [(A, 1.0f32), (C, -1.0)] {
            let i = if h == A { two[0] } else { two[1] };
            let high = if i == BAG { 0.96 } else { 0.60 };
            let base = self.on([x * 0.38, high, -0.50]);
            for k in 0..(long / 0.8) as i32 { let w = s.dice.range(-0.015, 0.015); self.brings(s, h, 0.8, base + Vec3::new(0.0, w, 0.0), [0.0, 9.0 * if k % 2 == 0 { 1.0 } else { -1.0 }, 3.0 * w * 60.0], Ease::Soft); }
        }
        // ---- and that is the one. Or the other is, for whoever enjoys it
        let spiteful = j.awake && j.cruel > 0.8;
        let gives = if spiteful { 1 - which } else { which };
        let t = self.hands[A].t.max(self.hands[C].t);
        self.says(s, t, if !j.awake { "neither" } else if spiteful { "other" } else { "this" });
        if j.awake { self.answers(s, t + 1.4, if spiteful { "wrong" } else { "kept" }); s.shows(0, t + 0.6, 2.2, if spiteful { Feeling::Grief } else { Feeling::Surprise }, 0.8); }
        let (keeps, goes) = if gives == 0 { ((A, two[0]), (C, two[1])) } else { ((C, two[1]), (A, two[0])) };
        for h in [A, C] { self.hands[h].t = t + 0.3; }
        // the one that is not: it is up in the light before they have looked round
        let id = self.part(ITEM[goes.1]);
        if goes.0 == A { self.wait(s, A, 0.2); }
        let mut tied = t + 0.3;
        if j.awake {
            // ---- tied to their wrist, with a bow
            let h = keeps.0;
            let (x, w) = if h == A { (1.0f32, J::WristR) } else { (-1.0, J::WristL) };
            let ok = j.has & crate::body::Part::of(w).bit() != 0;
            let to = if ok { self.cuff(x) + Vec3::Y * 0.02 } else { self.on([x * 0.10, 0.46, -0.12]) };
            self.brings(s, h, m.secsish(0.8), to + Vec3::new(x * 0.10, 0.04, -0.12), [0.0; 3], Ease::Soft);
            self.brings(s, h, m.secsish(0.3), to, [0.0; 3], Ease::Soft);
            let spot = if ok { Spot::limb(w, [0.0, 0.02 * b, -0.03]) } else { Spot::limb(J::Neck, [x * 0.10 * b, 0.02, -0.12 * b]) };
            tied = self.leaves(s, h, self.part(ITEM[keeps.1]), spot, Quat::IDENTITY, Vec3::new(x * 0.16, 0.04, -0.06));
            s.sound(tied - 0.3, "arm.mill.knot", spot, 0.6, 1.1);
            let mut q = self.hands[h];
            for k in 0..2 { s.to(&mut q, Spot::At(to + Vec3::new(x * 0.04, 0.03, -0.03 * k as f32)), m.secsish(0.25), Ease::Soft); s.sound(q.t, "arm.mill.finger", spot, 0.3, 1.2); }
            self.hands[h] = q;
            self.home(s, h, 0.9);
        }
        if goes.0 == A && keeps.0 == C { self.hands[A].t = self.hands[A].t.max(tied - 0.6); }
        if goes.0 == A { self.passes(s, A, C, id); }
        self.says(s, self.hands[C].t, "gone");
        let e = self.sends(s, id, 0.14, [0.0; 3]);
        self.listens_after(s, e - 0.9, -2.4, 1.3);
        if !j.awake { let k = self.part(ITEM[keeps.1]); if keeps.0 == A { self.hands[A].t = self.hands[A].t.max(self.hands[C].t - 0.4); self.passes(s, A, C, k); } else { self.wait(s, C, 0.4); } self.sends(s, k, 0.14, [0.0; 3]); }
        self.home(s, C, 0.8);
        s.deed(e, Deed::Strip(0.90));
        let t = self.hands[C].t.max(tied) - 0.8;
        if self.has & 1 << COAT != 0 { let e = self.runs(s, t - 1.6, 6.5); s.shown(self.part(ITEM[COAT]), e + 0.1, 0.05, false); }
        let _ = rig;
        self.leaves_them(s, t);
    }
    /// Away with them, with what is on their wrist.
    fn leaves_them(&mut self, s: &mut Score, t: f32) {
        let was = self.has;
        self.dismisses_with(s, t, false, 0.90);
        self.has = was;
    }

    /// The sheet is looked up. Down comes the basket; the wheel brings a coat out of the dark; and they are helped into it, as if nothing had been.
    fn back(&mut self, s: &mut Score) {
        let (m, j, rig, d, b) = (self.m, self.j, self.rig, self.d, self.big);
        let (coat, hat, paper, sack, hook) = (self.part(ITEM[COAT]), self.part(ITEM[HAT]), self.part(ITEM[PAPER]), self.part(MORE[2]), self.part(HANG[0]));
        // ---- while they are still on their way: the top sheet is taken off the spike, and read
        let mut q = self.hands[C];
        q.t = 1.2;
        let spike = Vec3::from(SPIKE) + Vec3::Y * 0.04;
        s.point(&q, Way::DOWN, 0.5);
        s.to(&mut q, Spot::At(spike + Vec3::Y * 0.22), 0.8, Ease::Soft);
        s.to(&mut q, Spot::At(spike), 0.3, Ease::Soft);
        s.open(&q, 0.08, 0.14, Ease::Snap);
        s.wait(&mut q, 0.15);
        self.put(s, C, q.t - 0.02, spike, [-88.0, 0.0, 0.0]);
        s.to(&mut q, Spot::On(self.carry[C], Vec3::ZERO), 0.03, Ease::Line);
        self.hands[C] = q;
        s.rides(rig, paper, 0.0, 0.0, Spot::On(self.carry[C], Vec3::ZERO), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(paper, q.t, 0.03, true);
        s.sound(q.t + 0.1, "arm.mill.leaf", Spot::At(spike), 0.5, 1.0);
        self.brings(s, C, 0.3, spike + Vec3::Y * 0.22, [-60.0, 0.0, 0.0], Ease::Soft);
        self.brings(s, C, 1.0, Vec3::new(-0.42, 2.30, -0.14), [-18.0, 0.0, 0.0], Ease::Soft);
        let read = self.hands[C].t;
        let t = self.stands(s);
        self.looks(s, read - 0.4, Spot::On(self.carry[C], Vec3::ZERO));
        self.looks(s, t + 0.2, Spot::limb(J::Face, [0.0; 3]));
        self.looks(s, t + 0.9, Spot::On(self.carry[C], Vec3::ZERO));
        self.looks(s, t + 1.6, Spot::limb(J::Face, [0.0; 3]));
        self.says(s, t + 0.5, "sheet");
        // (is it them? It looks from the paper to the face, and to the paper)
        let mut c = self.hands[C];
        c.t = c.t.max(t + 1.9);
        self.hands[C] = c;
        self.says(s, t + 1.8, "right");
        self.answers(s, t + 2.6, "back.to");
        self.brings(s, C, m.secsish(0.7), spike + Vec3::new(0.0, 0.20, 0.0), [-60.0, 0.0, 0.0], Ease::Soft);
        self.brings(s, C, 0.2, spike, [-88.0, 30.0, 0.0], Ease::Hit);
        s.shown(paper, self.hands[C].t + 0.1, 0.05, false);
        s.sound(self.hands[C].t, "arm.mill.pin", Spot::At(spike), 0.6, 1.0);
        // ---- a pull at the bell; and it comes down as fast as it went up
        let (pull, basket) = (self.part("pull"), self.part(BASKET[0]));
        let up = Vec3::from(WIRE[1]) - Vec3::from(WIRE[0]) - Vec3::Y * 0.15;
        let t1 = self.hands[C].t + 0.2;
        for (k, v) in [(Dof::X, up.x), (Dof::Y, up.y), (Dof::Z, up.z)] { s.go(basket, k, t - 0.8, 0.8, v, Ease::In); s.go(basket, k, t1 + 0.9, 0.75, 0.0, Ease::Hit); }
        s.go(pull, Dof::Y, t1, 0.10, -0.07, Ease::Out);
        s.go(pull, Dof::Y, t1 + 0.12, 0.3, 0.0, Ease::Snap);
        s.sound(t1 + 0.1, "arm.mill.bell_line", Spot::On(pull, Vec3::ZERO), 0.6, 1.2);
        s.sound(t1 + 0.95, "arm.mill.zing", Spot::On(basket, Vec3::ZERO), 0.8, 0.8);
        s.sound(t1 + 1.6, "arm.mill.clang", Spot::On(basket, Vec3::ZERO), 0.6, 1.0);
        s.rides(rig, sack, 0.0, 0.0, Spot::On(basket, Vec3::Y * 0.10), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(sack, t1 + 0.7, 0.05, true);
        s.go(sack, Dof::Wide, 0.0, 0.01, -0.2, Ease::Line);
        // ---- the wheel runs half round, and what comes out of the cupboard is theirs
        let e = self.runs(s, t + 0.4, 6.0);
        let on = self.has & 1 << COAT != 0 || self.has & 1 << HAT == 0;
        s.rides(rig, coat, 0.0, 0.0, Spot::On(hook, Vec3::new(0.0, -0.13, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        if on { s.shown(coat, t + 0.4 + 2.8, 0.05, true); }
        let e2 = self.runs(s, e + 0.15, 4.0);
        if j.awake { s.sees(0, t + 3.6, Some(Spot::On(self.part("gaze"), Vec3::ZERO))); }
        let mut t = e2 - 0.5;
        if on {
            // ---- off the hanger, held open behind them
            let (from, deg) = (self.hanger() - Vec3::Y * 0.13, FIRST);
            let mut q = self.hands[A];
            q.t = q.t.max(t - 0.4);
            s.point(&q, Way::Dir(Vec3::new(0.3, -0.7, -0.3).normalize()), 0.4);
            s.open(&q, 0.7, 0.3, Ease::Soft);
            s.to(&mut q, Spot::At(from + Vec3::new(-0.10, 0.20, -0.05)), 0.7, Ease::Soft);
            q.t = q.t.max(e2 + 0.1);
            s.to(&mut q, Spot::At(from), 0.25, Ease::Soft);
            s.open(&q, 0.1, 0.14, Ease::Snap);
            s.wait(&mut q, 0.15);
            self.put(s, A, q.t - 0.02, from, [0.0, deg, 0.0]);
            s.to(&mut q, Spot::On(self.carry[A], Vec3::new(0.12, 0.0, 0.0)), 0.06, Ease::Soft);
            self.hands[A] = q;
            s.rides(rig, coat, q.t - 0.02, 0.06, Spot::On(self.carry[A], Vec3::ZERO), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            let hold = self.on([0.0, 0.40, 0.30]);
            self.brings(s, A, m.secsish(1.0), hold + Vec3::Y * 0.12, [-10.0, 0.0, 0.0], Ease::Soft);
            let mut c = self.hands[C];
            c.t = c.t.max(self.hands[A].t - 0.7);
            s.point(&c, Way::Dir(Vec3::new(0.25, -0.45, -0.85).normalize()), 0.4);
            s.to(&mut c, Spot::On(self.carry[A], Vec3::new(-0.12, 0.0, 0.0)), 0.7, Ease::Soft);
            s.open(&c, 0.1, 0.15, Ease::Snap);
            self.hands[C] = c;
            self.says(s, self.hands[A].t, "into");
            self.brings(s, A, m.secsish(0.4), hold, [-14.0, 0.0, 0.0], Ease::Soft);
            // one arm is let go, and finds its way in by itself: it has done that a thousand times
            let mut t0 = self.hands[A].t;
            for i in 0..2 {
                let (x, w) = if i == 0 { (-1.0f32, J::WristL) } else { (1.0, J::WristR) };
                if j.has & [4u8, 8][i] == 0 { continue; }
                d.lets_go(s, w, t0);
                let was = s.pinned(0, w).unwrap_or(Spot::At(self.cuff(x)));
                s.pin(0, w, t0, 0.05, was, 1.0, Ease::Soft);
                let q = s.pin(0, w, t0 + 0.05, m.secsish(0.6), Spot::At(self.on([x * 0.42, 0.04, 0.16])), 1.0, Ease::Soft);
                let q = s.pin(0, w, q, m.secsish(0.5), Spot::At(self.on([x * 0.50, 0.40, 0.02])), 1.0, Ease::Soft);
                let q = s.pin(0, w, q, m.secsish(0.5), Spot::On(d.cuffs[i], Vec3::ZERO), 1.0, Ease::Soft);
                s.sound(q, "arm.mill.cuff", Spot::At(self.cuff(x)), 0.45, 1.05);
                t0 += m.secsish(1.0);
            }
            for h in [A, C] { self.hands[h].t = self.hands[h].t.max(t0 - 0.2); }
            let nape = self.on([0.0, 0.455, 0.085]);
            self.brings(s, A, m.secsish(0.5), nape, [0.0; 3], Ease::Soft);
            let t1 = self.hands[A].t;
            s.deed(t1, Deed::Strip(-1.0));
            s.rides(rig, coat, t1, 0.1, Spot::limb(J::Chest, [0.0, 0.193 * b, 0.075 * b]), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
            s.shown(coat, t1 + 0.08, 0.06, false);
            self.hands[C].t = t1;
            self.home(s, C, 0.8);
            // the collar is laid straight; and once more; and it looks whether it lies
            let mut q = self.hands[A];
            s.open(&q, 0.35, 0.2, Ease::Out);
            s.point(&q, Way::Dir(Vec3::new(-0.45, -0.60, -0.45).normalize()), 0.4);
            for k in 0..3 { let at = Spot::At(self.on([0.10 - 0.02 * k as f32, 0.485, 0.05 - 0.02 * k as f32])); s.to(&mut q, at.off([0.05, 0.07, 0.03]), m.secsish(if k == 0 { 0.7 } else { 0.25 }), Ease::Soft); s.to(&mut q, at, 0.14, Ease::Soft); s.sound(q.t, "arm.mill.felt", at, 0.35, 1.2); }
            self.hands[A] = q;
            self.home(s, A, 0.9);
            t = q.t;
        } else { s.deed(t, Deed::Strip(-1.0)); }
        // ---- what was in the sack: a hat, put on, and put straight; and once more
        let mut q = self.hands[C];
        q.t = q.t.max(t - 0.8).max(t1 + 1.9);
        let at = Vec3::from(WIRE[0]) + Vec3::new(BESIDE[0], 0.14, 0.0);
        s.point(&q, Way::DOWN, 0.4);
        s.open(&q, 0.8, 0.3, Ease::Soft);
        s.to(&mut q, Spot::At(at + Vec3::Y * 0.16), m.secsish(0.7), Ease::Soft);
        s.to(&mut q, Spot::At(at), 0.25, Ease::Soft);
        s.open(&q, 0.1, 0.12, Ease::Snap);
        s.wait(&mut q, 0.14);
        self.put(s, C, q.t - 0.02, at, [0.0; 3]);
        s.to(&mut q, Spot::On(self.carry[C], Vec3::ZERO), 0.03, Ease::Line);
        self.hands[C] = q;
        s.rides(rig, hat, 0.0, 0.0, Spot::On(self.carry[C], Vec3::ZERO), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(hat, q.t, 0.10, true);
        s.go(sack, Dof::Wide, q.t, 0.4, -0.5, Ease::Soft);
        let head = self.on([0.0, 0.943, 0.0]);
        self.brings(s, C, m.secsish(1.1), head + Vec3::new(-0.12, 0.26, -0.10), [0.0, 0.0, 12.0], Ease::Soft);
        self.brings(s, C, m.secsish(0.45), head, [0.0, 0.0, 9.0], Ease::Soft);
        s.sound(self.hands[C].t, "arm.mill.felt", Spot::At(head), 0.5, 1.0);
        self.brings(s, C, m.secsish(0.35), head, [0.0, 0.0, 0.0], Ease::Soft);
        if j.has & 1 != 0 { let e = self.leaves(s, C, hat, Spot::limb(J::Head, [0.0, 0.265 * b, 0.01]), Quat::IDENTITY, Vec3::new(-0.16, 0.16, -0.10)); s.shown(hat, e + 1.6, 0.05, false); }
        let e = self.brushes(s, self.hands[C].t - 0.6, &[[-0.19, 0.44, 0.0], [0.19, 0.44, 0.0]]);
        self.says(s, e - 0.6, "there");
        if j.awake { s.shows(0, e - 0.8, 2.0, Feeling::Surprise, 0.6); }
        self.answers(s, e + 0.6, "there");
        self.home(s, C, 0.8);
        self.flies(s, 0, self.hands[C].t - 0.6, Some(sack));
        self.dismisses_with(s, e + 0.4, false, -1.0);
    }
}
/// What whoever keeps the list says when a thing has been weighed.
const PRICE: [&str; 7] = ["price.bag", "price.paper", "price.hat", "price.coat", "price.apron", "price.shoes", "price.specs"];
