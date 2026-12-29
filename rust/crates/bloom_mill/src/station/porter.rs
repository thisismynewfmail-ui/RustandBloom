//! The porter: the first thing whoever comes in meets behind the scales. A hotel's porter who has grown together with his trolley, so long ago that nobody can say which of the two was
//! mended with the other. He has a tunic, very well brushed, and a cap, and nothing between the two; the arms are not all his. He takes what somebody has in their hands, and the
//! bag, and he is very polite about it.
//!
//! What there is of him: a cage of brass that turns into bone where it bends, over the slot, so that whoever is wheeled in stands in it like a trunk; in it a rail that goes all the way
//! round over their head, and six arms that go round on that one behind the other (`car0` .. `car5`); behind them himself (`him`), on a spine that comes up out of the trolley, with the two arms he came
//! with. On their right, before the slot, a folding stand with a grating on it (`rack`), and over it a balance with a hook, where bags are hung up and turned out.
//!
//! His hands are in `porter_hands.rs`, what they do in `porter_score.rs`.

use super::porter_hands::{self as hands, Whose};
use super::rattle_plate as plate;
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::dice::stir;
use crate::kit::{F, Id, P3};
use crate::paint::{Ramp, Stuff, Weave};
use crate::rig::{Join, Reach, Spot, Way};
use crate::score::Voice;
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "porter",
    name: "the porter",
    sort: Sort::Station,
    room: [4.6, 4.4, 4.4],
    options: &[
        Choice { id: "one", name: "One by one", about: "\"May I?\" Each hand in its turn, and then the bag. It is all handed over; hardly anybody knows why.", takes: takes::BODY },
        Choice { id: "all", name: "All of it at once", about: "Eight arms, and a queue as far as the scales.", takes: takes::BODY },
        Choice { id: "hold", name: "Whoever holds on", about: "Finger by finger, from the smallest. It says how many there are to go.", takes: takes::BODY },
        Choice { id: "carry", name: "They carry it themselves", about: "As far as the grating. There they hold it out over it, and are asked to let go.", takes: takes::BODY },
        Choice { id: "back", name: "Give back", about: "Dusted, folded, put into the hand, and the hand closed round it.", takes: takes::BODY },
    ],
    build,
    habit,
    score: super::porter_score::score,
    view: [1.9, 18.0, 5.0, 6.6],
};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Voice::Staff, "may", Temper::Any, "May I?"),
    l(Voice::Staff, "may", Temper::Any, "Welcome. If you would let me have your things."),
    l(Voice::Staff, "may", Temper::Exact, "Good evening. I'll take that."),
    l(Voice::Staff, "may", Temper::Fond, "Allow me. You've carried it all this way."),
    l(Voice::Staff, "may", Temper::Sour, "May I. It says here that I have to ask."),
    l(Voice::Staff, "may", Temper::Soft, "May I? I'm sorry. I do have to."),
    l(Voice::Staff, "may", Temper::Keen, "May I? I may. It's only manners."),
    l(Voice::Staff, "nothing", Temper::Any, "No luggage?"),
    l(Voice::Staff, "nothing", Temper::Exact, "Nothing in the hands. Nothing on the shoulder. One moment."),
    l(Voice::Staff, "nothing", Temper::Fond, "Travelling light, are we?"),
    l(Voice::Staff, "nothing", Temper::Sour, "No luggage. They never tip, either."),
    l(Voice::Staff, "nothing", Temper::Soft, "No bag? Nothing in your hands?"),
    l(Voice::Staff, "nothing", Temper::Keen, "Nothing? There's always something. Let me see."),
    l(Voice::Staff, "poor", Temper::Any, "Quite so. Straight through, then."),
    l(Voice::Staff, "poor", Temper::Exact, "Nil. I have written down nil."),
    l(Voice::Staff, "poor", Temper::Fond, "Never mind. One travels so much better without luggage."),
    l(Voice::Staff, "poor", Temper::Sour, "All the way down here for nothing."),
    l(Voice::Staff, "poor", Temper::Soft, "There. That was quick, wasn't it. This was the quick one."),
    l(Voice::Staff, "poor", Temper::Keen, "Nothing! The bird won't believe it. She never does."),
    l(Voice::Staff, "bag", Temper::Any, "And the bag."),
    l(Voice::Staff, "bag", Temper::Exact, "One bag. The contents to be shown."),
    l(Voice::Staff, "bag", Temper::Fond, "Let me have that. Your shoulder must be so tired of it."),
    l(Voice::Staff, "bag", Temper::Sour, "Bag. Yes, that one. There is only the one."),
    l(Voice::Staff, "bag", Temper::Soft, "I'll be careful with it. I'm always careful with it."),
    l(Voice::Staff, "bag", Temper::Keen, "And what have we in here?"),
    l(Voice::Staff, "all", Temper::Any, "That would seem to be all."),
    l(Voice::Staff, "all", Temper::Exact, "Empty. Lining shown. Empty."),
    l(Voice::Staff, "all", Temper::Fond, "There. Now there's nothing left for you to worry about."),
    l(Voice::Staff, "all", Temper::Sour, "Crumbs. It's always crumbs at the end."),
    l(Voice::Staff, "all", Temper::Soft, "That's all of it. That's everything. I'm sorry."),
    l(Voice::Staff, "all", Temper::Keen, "Once more. No. Once more. No."),
    l(Voice::Staff, "all_of_it", Temper::Any, "All of it at once, please. There is a queue."),
    l(Voice::Staff, "all_of_it", Temper::Exact, "Both hands. Now, if you please."),
    l(Voice::Staff, "all_of_it", Temper::Fond, "Hands. Both of them. There we are."),
    l(Voice::Staff, "all_of_it", Temper::Sour, "No time for the manners today."),
    l(Voice::Staff, "all_of_it", Temper::Soft, "It's quicker like this. They say it's kinder."),
    l(Voice::Staff, "all_of_it", Temper::Keen, "Hup!"),
    l(Voice::Staff, "hold", Temper::Any, "One does so like to hold on."),
    l(Voice::Staff, "hold", Temper::Exact, "Five fingers. We begin with the smallest."),
    l(Voice::Staff, "hold", Temper::Fond, "What a grip. I had a grip like that, once."),
    l(Voice::Staff, "hold", Temper::Sour, "Here we go again."),
    l(Voice::Staff, "hold", Temper::Soft, "Please let go of it. It only takes longer."),
    l(Voice::Staff, "hold", Temper::Keen, "Let me guess which finger gives first."),
    l(Voice::Staff, "four", Temper::Any, "Four."),
    l(Voice::Staff, "four", Temper::Exact, "Four to go."),
    l(Voice::Staff, "four", Temper::Fond, "That's the little one. Four."),
    l(Voice::Staff, "three", Temper::Any, "Three."),
    l(Voice::Staff, "three", Temper::Exact, "Three to go."),
    l(Voice::Staff, "three", Temper::Sour, "Three. Come along."),
    l(Voice::Staff, "two", Temper::Any, "Two."),
    l(Voice::Staff, "two", Temper::Exact, "Two to go."),
    l(Voice::Staff, "two", Temper::Keen, "Two!"),
    l(Voice::Staff, "one", Temper::Any, "One."),
    l(Voice::Staff, "one", Temper::Exact, "And the thumb."),
    l(Voice::Staff, "one", Temper::Fond, "And the thumb. The thumb always goes last."),
    l(Voice::Staff, "open", Temper::Any, "There."),
    l(Voice::Staff, "open", Temper::Exact, "Open."),
    l(Voice::Staff, "open", Temper::Fond, "There. Such a small thing to hold on to."),
    l(Voice::Staff, "open", Temper::Soft, "There. It's done."),
    l(Voice::Staff, "again", Temper::Any, "Again, then."),
    l(Voice::Staff, "again", Temper::Exact, "From the beginning. Five."),
    l(Voice::Staff, "again", Temper::Fond, "And it's shut again. Then we begin again."),
    l(Voice::Staff, "again", Temper::Sour, "And shut again. Marvellous."),
    l(Voice::Staff, "again", Temper::Soft, "Please open your hand. The ones further down won't ask."),
    l(Voice::Staff, "again", Temper::Keen, "Ha! Again!"),
    l(Voice::Staff, "thanks", Temper::Any, "Thank you."),
    l(Voice::Staff, "thanks", Temper::Exact, "Received."),
    l(Voice::Staff, "thanks", Temper::Fond, "Thank you so much."),
    l(Voice::Staff, "thanks", Temper::Sour, "Thank you. It says \"thank you\" here."),
    l(Voice::Staff, "thanks", Temper::Soft, "Thank you. I'll put it with the others."),
    l(Voice::Staff, "thanks", Temper::Keen, "Thank you!"),
    l(Voice::Staff, "empty", Temper::Any, "Nothing in it."),
    l(Voice::Staff, "empty", Temper::Exact, "Empty. Held shut for no reason."),
    l(Voice::Staff, "empty", Temper::Fond, "There was nothing in it at all. What were you holding on to?"),
    l(Voice::Staff, "empty", Temper::Sour, "All that, for an empty hand."),
    l(Voice::Staff, "empty", Temper::Soft, "There's nothing there. I know. I know."),
    l(Voice::Staff, "empty", Temper::Keen, "Empty! Show me the other."),
    l(Voice::Staff, "carry", Temper::Any, "Would you be so good as to carry it yourself? As far as the grating."),
    l(Voice::Staff, "carry", Temper::Exact, "To the grating. Not on the edge."),
    l(Voice::Staff, "carry", Temper::Fond, "You carry it. You've carried it so nicely until now."),
    l(Voice::Staff, "carry", Temper::Sour, "My back's gone. You carry it."),
    l(Voice::Staff, "carry", Temper::Soft, "You may carry it yourself. It's only a step."),
    l(Voice::Staff, "carry", Temper::Keen, "Show me how you carry it."),
    l(Voice::Staff, "let_go", Temper::Any, "And let go."),
    l(Voice::Staff, "let_go", Temper::Exact, "Let go, please. Thank you. Now."),
    l(Voice::Staff, "let_go", Temper::Fond, "Just open your hand. It does the rest by itself."),
    l(Voice::Staff, "let_go", Temper::Sour, "Let go. One, two. Let go."),
    l(Voice::Staff, "let_go", Temper::Soft, "You have to let go now. It's all right. It isn't, but you have to."),
    l(Voice::Staff, "let_go", Temper::Keen, "Go on! Drop it!"),
    l(Voice::Staff, "back", Temper::Any, "There has been a mistake. It was one of ours."),
    l(Voice::Staff, "back", Temper::Exact, "Everything as it was brought in. Please count it."),
    l(Voice::Staff, "back", Temper::Fond, "Look what I've kept for you."),
    l(Voice::Staff, "back", Temper::Sour, "And now all of it out again. Of course."),
    l(Voice::Staff, "back", Temper::Soft, "It's all here. I looked after it. I did."),
    l(Voice::Staff, "back", Temper::Keen, "Things go back? That's new! Nobody told me!"),
    l(Voice::Staff, "yours", Temper::Any, "Yours, I believe."),
    l(Voice::Staff, "yours", Temper::Exact, "Returned. There is nowhere to sign."),
    l(Voice::Staff, "yours", Temper::Fond, "There. And hold on to it this time."),
    l(Voice::Staff, "yours", Temper::Sour, "There. Mind how you go."),
    l(Voice::Staff, "yours", Temper::Soft, "There. Don't lose it again."),
    l(Voice::Staff, "yours", Temper::Keen, "And shut! There."),
    l(Voice::Staff, "next", Temper::Any, "Thank you. Mind the step."),
    l(Voice::Staff, "next", Temper::Exact, "Next."),
    l(Voice::Staff, "next", Temper::Fond, "I do hope you'll have a pleasant stay."),
    l(Voice::Staff, "next", Temper::Sour, "That way. It only goes that way."),
    l(Voice::Staff, "next", Temper::Soft, "I hope they'll be kind, further down."),
    l(Voice::Staff, "next", Temper::Keen, "Next, please!"),
    l(Voice::Staff, "paper", Temper::Any, "I shan't read it."),
    l(Voice::Staff, "paper", Temper::Exact, "Paper. Written on. To be read by those who read."),
    l(Voice::Staff, "paper", Temper::Fond, "Somebody has such a lovely hand."),
    l(Voice::Staff, "paper", Temper::Sour, "Paper. They all have paper."),
    l(Voice::Staff, "paper", Temper::Soft, "It's been unfolded so often."),
    l(Voice::Staff, "money", Temper::Any, "Money. That goes in the box."),
    l(Voice::Staff, "money", Temper::Exact, "Coin. To be counted twice."),
    l(Voice::Staff, "money", Temper::Fond, "You were saving up for something."),
    l(Voice::Staff, "money", Temper::Sour, "I take it there's no tip."),
    l(Voice::Staff, "money", Temper::Soft, "You won't be needing that. That's the worst of it, isn't it."),
    l(Voice::Staff, "money", Temper::Keen, "Listen to that!"),
    l(Voice::Staff, "trinket", Temper::Any, "How pretty."),
    l(Voice::Staff, "trinket", Temper::Exact, "Small. Bright. {thing}."),
    l(Voice::Staff, "trinket", Temper::Fond, "And who gave you that?"),
    l(Voice::Staff, "trinket", Temper::Soft, "Was it a present?"),
    l(Voice::Staff, "trinket", Temper::Keen, "Look at it catch the light."),
    l(Voice::Staff, "tool", Temper::Any, "You were in work, I see."),
    l(Voice::Staff, "tool", Temper::Exact, "{thing}. Used."),
    l(Voice::Staff, "tool", Temper::Fond, "Somebody has looked after this."),
    l(Voice::Staff, "tool", Temper::Soft, "You'd have been good with that."),
    l(Voice::Staff, "tool", Temper::Keen, "Hup! And caught."),
    l(Voice::Staff, "food", Temper::Any, "No food beyond this point."),
    l(Voice::Staff, "food", Temper::Exact, "Perishable."),
    l(Voice::Staff, "food", Temper::Fond, "Who was going to eat that?"),
    l(Voice::Staff, "food", Temper::Sour, "That'll be gone by the tea break."),
    l(Voice::Staff, "food", Temper::Soft, "Who was it for?"),
    l(Voice::Staff, "bottle", Temper::Any, "That stays up here."),
    l(Voice::Staff, "bottle", Temper::Exact, "Glass. To be carried upright."),
    l(Voice::Staff, "bottle", Temper::Fond, "Medicinal, I'm sure."),
    l(Voice::Staff, "bottle", Temper::Sour, "I'll see that it's looked after."),
    l(Voice::Staff, "bottle", Temper::Keen, "Is there any left in it?"),
    l(Voice::Staff, "cloth", Temper::Any, "We'll have that seen to."),
    l(Voice::Staff, "cloth", Temper::Exact, "Cloth. Folded once."),
    l(Voice::Staff, "cloth", Temper::Fond, "Did you make it yourself?"),
    l(Voice::Staff, "cloth", Temper::Soft, "It's been mended so often."),
    l(Voice::Staff, "book", Temper::Any, "Had you finished it?"),
    l(Voice::Staff, "book", Temper::Exact, "Bound. The pages not counted."),
    l(Voice::Staff, "book", Temper::Fond, "Don't tell me how it ends."),
    l(Voice::Staff, "book", Temper::Sour, "Nobody has time to read, down there."),
    l(Voice::Staff, "book", Temper::Soft, "I'll mark the page."),
    l(Voice::Staff, "weapon", Temper::Any, "And what were we going to do with this?"),
    l(Voice::Staff, "weapon", Temper::Exact, "To be entered separately."),
    l(Voice::Staff, "weapon", Temper::Fond, "You'd never have used it."),
    l(Voice::Staff, "weapon", Temper::Sour, "There's always one who brings one. It's never any use."),
    l(Voice::Staff, "weapon", Temper::Soft, "You had that with you all the time. And you said please."),
    l(Voice::Staff, "limb", Temper::Any, "How do you do."),
    l(Voice::Staff, "limb", Temper::Exact, "One limb. Not the bearer's own."),
    l(Voice::Staff, "limb", Temper::Fond, "And whose is this, then?"),
    l(Voice::Staff, "limb", Temper::Sour, "That isn't even yours."),
    l(Voice::Staff, "limb", Temper::Soft, "Did you know them?"),
    l(Voice::Staff, "limb", Temper::Keen, "Pleased to meet you!"),
    l(Voice::Staff, "somebody", Temper::Any, "Good evening. And you are?"),
    l(Voice::Staff, "somebody", Temper::Exact, "That is a second person. That is a second form."),
    l(Voice::Staff, "somebody", Temper::Fond, "Oh. There were two of you all along."),
    l(Voice::Staff, "somebody", Temper::Sour, "Another one. In the luggage."),
    l(Voice::Staff, "somebody", Temper::Soft, "I beg your pardon. I had no idea that you were in there."),
    l(Voice::Staff, "somebody", Temper::Keen, "There's somebody in here!"),
    l(Voice::Staff, "stuff", Temper::Any, "And what does one do with that?"),
    l(Voice::Staff, "stuff", Temper::Exact, "By weight."),
    l(Voice::Staff, "stuff", Temper::Fond, "You carried all that? By yourself?"),
    l(Voice::Staff, "stuff", Temper::Sour, "It's sacks now."),
    l(Voice::Staff, "stuff", Temper::Soft, "It must have been so heavy."),
    l(Voice::Staff, "stuff", Temper::Keen, "Mind your feet!"),
    l(Voice::Victim, "here", Temper::Any, "I can carry that myself, thank you."),
    l(Voice::Victim, "here", Temper::Any, "Where is it going?"),
    l(Voice::Victim, "here", Temper::Pleads, "Please. It's only small."),
    l(Voice::Victim, "here", Temper::Bargains, "You can have the rest. Just not that."),
    l(Voice::Victim, "here", Temper::Fights, "Get your gloves off it."),
    l(Voice::Victim, "here", Temper::Talks, "It isn't worth anything, honestly, it's old, it's got a crack in it."),
    l(Voice::Victim, "here", Temper::Warns, "Hide it! Hide it now, they look in the hands first!"),
    l(Voice::Victim, "here", Temper::Proud, "I was about to put it down in any case."),
    l(Voice::Victim, "here", Temper::Numb, "Yes."),
    l(Voice::Victim, "dear", Temper::Any, "Not that one."),
    l(Voice::Victim, "dear", Temper::Any, "That was given to me."),
    l(Voice::Victim, "dear", Temper::Any, "Somebody is going to ask me for that."),
    l(Voice::Victim, "dear", Temper::Pleads, "Please, not {thing}. Anything else."),
    l(Voice::Victim, "dear", Temper::Pleads, "Please. Please, I've only got the one."),
    l(Voice::Victim, "dear", Temper::Bargains, "Take the others. Take two of the others."),
    l(Voice::Victim, "dear", Temper::Fights, "That's MINE."),
    l(Voice::Victim, "dear", Temper::Talks, "You see, I've had that since before the house, it used to be on the shelf, by the window."),
    l(Voice::Victim, "dear", Temper::Warns, "Don't let them see that you mind. Look at something else."),
    l(Voice::Victim, "dear", Temper::Proud, "You may hold it. You may not keep it."),
    l(Voice::Victim, "dear", Temper::Numb, "That was the last one."),
    l(Voice::Victim, "bag", Temper::Any, "There's hardly anything in it."),
    l(Voice::Victim, "bag", Temper::Pleads, "Could you not turn it over? Please?"),
    l(Voice::Victim, "bag", Temper::Bargains, "If I show you what's in it, will you leave it the right way up?"),
    l(Voice::Victim, "bag", Temper::Fights, "Let GO of it!"),
    l(Voice::Victim, "bag", Temper::Talks, "It's only bits and pieces, you know how it is, one never clears it out."),
    l(Voice::Victim, "bag", Temper::Warns, "They turn it over. Take it out yourself, first."),
    l(Voice::Victim, "bag", Temper::Proud, "It opens at the top. There is no need to break it."),
    l(Voice::Victim, "bag", Temper::Numb, "It's open."),
    l(Voice::Victim, "mine", Temper::Any, "No."),
    l(Voice::Victim, "mine", Temper::Pleads, "Please. Please, it's only a hand."),
    l(Voice::Victim, "mine", Temper::Bargains, "I'll open my hand. If you look the other way."),
    l(Voice::Victim, "mine", Temper::Fights, "No! NO!"),
    l(Voice::Victim, "mine", Temper::Talks, "My hand shuts by itself, I'm so sorry, it has always done that."),
    l(Voice::Victim, "mine", Temper::Warns, "Make a fist. Make them count."),
    l(Voice::Victim, "mine", Temper::Proud, "I decide when I open it."),
    l(Voice::Victim, "mine", Temper::Numb, "It does that."),
    l(Voice::Victim, "nothing", Temper::Any, "I haven't got anything."),
    l(Voice::Victim, "nothing", Temper::Any, "I didn't have time to pack."),
    l(Voice::Victim, "nothing", Temper::Pleads, "There's nothing. Look. Please look."),
    l(Voice::Victim, "nothing", Temper::Bargains, "If I'd known, I'd have brought something."),
    l(Voice::Victim, "nothing", Temper::Fights, "Go on, look. There's nothing there."),
    l(Voice::Victim, "nothing", Temper::Talks, "I did have a few things. They went. One after another, they went."),
    l(Voice::Victim, "nothing", Temper::Warns, "Come with nothing. It's quicker."),
    l(Voice::Victim, "nothing", Temper::Proud, "I have never owned anything."),
    l(Voice::Victim, "nothing", Temper::Numb, "No."),
    l(Voice::Victim, "back", Temper::Any, "Thank you. Thank you. Why?"),
    l(Voice::Victim, "back", Temper::Pleads, "Is it all right? May I really?"),
    l(Voice::Victim, "back", Temper::Bargains, "Do I have to pay for it?"),
    l(Voice::Victim, "back", Temper::Fights, "You've had your gloves all over it."),
    l(Voice::Victim, "back", Temper::Talks, "There's a scratch on it. No. No, that was there. That was there before."),
    l(Voice::Victim, "back", Temper::Warns, "Don't give up on yours. I got mine back, it does happen."),
    l(Voice::Victim, "back", Temper::Proud, "I had counted it. I know what was there."),
    l(Voice::Victim, "back", Temper::Numb, "I don't know what it's for any more."),
    l(Voice::Watcher, "watches", Temper::Any, "It said \"may I\". Did you hear? It asked."),
    l(Voice::Watcher, "watches", Temper::Pleads, "I'll give you mine now. You needn't turn it over."),
    l(Voice::Watcher, "watches", Temper::Bargains, "Which do they want? If I put that one on top?"),
    l(Voice::Watcher, "watches", Temper::Fights, "It's only gloves. There's nobody in it. It's only gloves."),
    l(Voice::Watcher, "watches", Temper::Talks, "What have I got? I've got the comb, I've got the tickets, I've got nothing, really, I've got nothing."),
    l(Voice::Watcher, "watches", Temper::Warns, "Put the key in your shoe. Go on, quickly."),
    l(Voice::Watcher, "watches", Temper::Proud, "I shall hand mine over. Nobody is going to open my hand for me."),
    l(Voice::Watcher, "watches", Temper::Numb, "Everything falls through."),
];

/// The middle of the rail that six of the arms go round on, and how far out it runs.
pub const RAIL: P3 = [0.0, 2.95, -0.10];
pub const ROUND: f32 = 1.35;
/// Where the six stand when nobody has told them anything: degrees round, 0 before whoever is in it, on towards their left. (Never where somebody is wheeled past.)
pub const STANDS: [f32; 6] = [-30.0, 30.0, 90.0, 150.0, 210.0, 270.0];
pub const CAR: [&str; 6] = ["car0", "car1", "car2", "car3", "car4", "car5"];
/// The arms: six on the rail, and his own, their right and their left.
pub const ARM: [&str; 8] = ["r0", "r1", "r2", "r3", "r4", "r5", "his.r", "his.l"];
/// Whose each of them was; and which had been somebody's right.
pub const WHOSE: [(Whose, bool); 8] = [(Whose::Maid, true), (Whose::Clerk, false), (Whose::Docker, true), (Whose::Singer, true), (Whose::Nobody, false), (Whose::Sailor, true), (Whose::His, false), (Whose::His, true)];
/// His waist, where the spine comes up into him; and his shoulders, measured from there.
pub const WAIST: P3 = [0.0, 1.98, 0.74];
pub const SHOULDER: P3 = [0.43, 0.84, -0.02];
/// The middle of the grating; and where a bag hangs by its handle.
pub const TRAY: P3 = [1.18, 0.80, -1.46];
pub const HOOK: P3 = [1.18, 2.33, -1.46];
/// The bell on its bracket, and the button of it.
pub const BELL: P3 = [-1.62, 1.12, -1.32];
/// The three bags somebody may have come with, each hanging from the middle of its strap or its handle; and the part of each that opens.
pub const BAG: [&str; 3] = ["bag.a", "bag.b", "bag.c"];
pub const MOUTH: [&str; 3] = ["bag.a.flap", "bag.b.jaw", "bag.c.lid"];
/// The lining of each, which comes out when it is turned out.
pub const LINING: [&str; 3] = ["bag.a.lining", "bag.b.lining", "bag.c.lining"];
/// So far under what it hangs by is the middle of each, and so high is it.
pub const DEEP: [[f32; 2]; 3] = [[0.56, 0.28], [0.30, 0.36], [0.27, 0.38]];

const fn cloth(r: Ramp) -> Stuff {
    Stuff::new(r, Weave::Cast).run(0.1).polish(0.03).edge(0.35).grain(0.55)
}
const CARPET: Ramp = [0x1E0A0C, 0x341214, 0x4E1C1D, 0x6A2926, 0x863A33, 0xA35246];
const TWEED: Ramp = [0x231C14, 0x382D20, 0x52432F, 0x6E5C42, 0x8B7758, 0xA99573];
const CARD: Ramp = [0x4A4233, 0x6B614C, 0x8D8168, 0xACA088, 0xC6BCA5, 0xDDD5C1];

// ------------------------------------------------------------------------------------------------ what he is made of

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let brass = if black { S::STEEL } else { S::BRASS };
    idle::build(k);
    plate::build(k, s);
    cage(k, s, bone, brass);
    trolley(k, s, brass);
    carousel(k, s, bone, brass);
    himself(k, s, bone, brass);
    rack(k, s, bone, brass);
    k.block([0.0, 0.0, 0.78], [2.7, 2.6, 1.3]);
    k.block([TRAY[0], 0.0, TRAY[2]], [1.02, 0.9, 0.70]);
    k.both(|k| { k.block([1.90, 0.0, -1.28], [0.14, 2.4, 0.14]); k.block([1.95, 0.0, 1.40], [0.14, 2.4, 0.14]); });
    for n in BAG { bag(k, s, n, brass, KEPT, true); }
    // what he has for whoever gets something back: a clothes brush. And a label, for whoever does not
    k.part("brush", [0.0, 1.2, 0.60], |k| {
        k.loft(&[([-0.085, 0.0, 0.0], [0.024, 0.030], 2.4), ([-0.03, 0.0, 0.0], [0.030, 0.052], 2.8), ([0.05, 0.0, 0.0], [0.030, 0.056], 2.8), ([0.095, 0.0, 0.0], [0.022, 0.040], 2.4)], [1.0, 0.0, 0.0], 8, S::HIDE.polish(0.6));
        k.cube([0.005, -0.028, 0.0], [0.150, 0.030, 0.044], S::OIL);
    });
    k.part("tag", [0.0, 1.2, 0.60], |k| {
        k.sheet([-0.030, -0.070, 0.0], [0.060, 0.0, 0.0], [0.0, -0.095, 0.004], Stuff::new(CARD, Weave::Cast).run(0.0)).draw(F::Skin, |t, _| { for v in (1..t.h).step_by(1) { t.put(1, v, [80, 60, 50, 255]); } });
        k.tube([0.0, 0.0, 0.0], [0.0, -0.075, 0.0], 0.003, 4, S::HIDE);
    });
    k.socket("out.1", plate::BELT, [-1.0, 0.0, 0.0]);
}

/// Four rods on castors that bend in over whoever stands in the middle, and are bone by the time they get there; and the crown where they meet.
fn cage(k: &mut Bench, s: &Spec, bone: Stuff, brass: Stuff) {
    let black = s.house == 1;
    k.both(|k| {
        for (foot, line, back) in [
            ([1.90f32, 0.0f32, -1.28f32], [[1.90f32, 1.62f32, -1.28f32], [1.88, 2.30, -1.27], [1.74, 2.95, -1.18], [1.36, 3.55, -0.94], [0.78, 3.92, -0.56], [0.34, 4.04, -0.30]], [0.8f32, 0.5f32, -0.6f32]),
            ([1.95, 0.0, 1.40], [[1.95, 1.72, 1.40], [1.93, 2.35, 1.38], [1.78, 3.00, 1.24], [1.36, 3.60, 0.90], [0.76, 3.94, 0.42], [0.32, 4.04, 0.10]], [0.8, 0.5, 0.6]),
        ] {
            let at = Vec3::from(foot);
            // a castor, a socket, a rod; rings where it has been joined; and there the bone begins
            k.lathe([at.x - 0.022, 0.062, at.z], [1.0, 0.0, 0.0], &[[0.030, -0.006], [0.062, 0.0], [0.062, 0.044], [0.030, 0.050]], 10, S::RUBBER);
            for x in [-0.036f32, 0.036] { k.beam([at.x + x, 0.055, at.z], [at.x + x * 0.8, 0.150, at.z], 0.012, 0.045, S::IRON); }
            k.lathe([at.x, 0.130, at.z], [0.0, 1.0, 0.0], &[[0.050, 0.0], [0.055, 0.012], [0.038, 0.045], [0.032, 0.070]], 8, brass);
            k.tube([at.x, 0.17, at.z], [at.x, 1.66, at.z], 0.026, 8, brass);
            for y in [0.42f32, 1.04, 1.50] { k.lathe([at.x, y, at.z], [0.0, 1.0, 0.0], &[[0.027, 0.0], [0.036, 0.010], [0.036, 0.022], [0.027, 0.032]], 8, brass); }
            column(k, &line, back, 0.172, 0.112, bone);
            for (a, b) in [(0.020f32, 0.016f32), (-0.018, 0.024)] { k.gut(&[(Vec3::new(at.x + a, 1.52, at.z + b), 0.010), (Vec3::new(at.x + a * 2.4, 1.68, at.z + b * 2.2), 0.018), (Vec3::new(line[1][0] + a, 2.02, line[1][2] + b), 0.008)], 5, S::SINEW); }
        }
    });
    // the crown
    let c = Vec3::new(0.0, 4.04, -0.10);
    let ring: Vec<(Vec3, f32)> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; (c + Vec3::new(a.cos() * 0.40, 0.0, a.sin() * 0.30), 0.030) }).collect();
    k.gut(&ring, 6, brass);
    for a in [0.4f32, 2.0, 3.5, 5.1] { k.beam((c + Vec3::new(a.cos() * 0.38, 0.0, a.sin() * 0.28)).into(), (c + Vec3::Y * 0.03).into(), 0.030, 0.026, S::IRON); }
    k.lathe([c.x, c.y - 0.02, c.z], [0.0, 1.0, 0.0], &[[0.055, 0.0], [0.075, 0.03], [0.060, 0.09], [0.028, 0.12], [0.042, 0.15], [0.050, 0.19], [0.030, 0.235], [0.006, 0.26]], 10, brass);
    // a bar along the back, from rod to rod; what hangs on it are the straps of those who were here before
    k.tube([-1.95, 1.05, 1.40], [1.95, 1.05, 1.40], 0.018, 7, brass);
    for i in 0..7 {
        let x = -1.55 + 0.52 * i as f32 + k.dice.range(-0.10, 0.10);
        let (l, w) = (k.dice.range(0.26, 0.52), k.dice.range(0.05, 0.10));
        let m = if i % 3 == 1 { S::WEBBING.into(S::HIDE.ramp, 0.7, 6.0) } else { S::HIDE.lit(k.dice.range(0.7, 1.1)) };
        k.gut(&[(Vec3::new(x - w, 1.05 - l, 1.415), 0.008), (Vec3::new(x - w * 0.7, 1.00, 1.420), 0.009), (Vec3::new(x, 1.072, 1.400), 0.010), (Vec3::new(x + w * 0.7, 1.00, 1.380), 0.009), (Vec3::new(x + w, 1.08 - l * 0.8, 1.385), 0.008)], 4, m);
    }
    // the lantern: the one the hotel had over its door
    k.part("lantern", [0.0, 3.97, 0.34], |k| {
        k.tube([0.0, 0.0, 0.0], [0.0, -0.16, 0.0], 0.008, 5, S::IRON);
        k.lathe([0.0, -0.15, 0.0], [0.0, -1.0, 0.0], &[[0.020, 0.0], [0.070, 0.030], [0.085, 0.045]], 6, brass);
        k.lathe([0.0, -0.19, 0.0], [0.0, -1.0, 0.0], &[[0.066, 0.0], [0.074, 0.06], [0.052, 0.13]], 6, if black { S::LAMP_COLD } else { S::LAMP_AMBER });
        k.ring([0.0, -0.255, 0.0], 6, 0.076, |k, _| { k.beam([0.0, 0.065, 0.0], [0.0, -0.065, 0.014], 0.008, 0.010, S::IRON); });
        k.lathe([0.0, -0.32, 0.0], [0.0, -1.0, 0.0], &[[0.056, 0.0], [0.050, 0.020], [0.010, 0.045]], 6, brass);
        k.lamp([0.0, -0.36, 0.0], if black { [0.66, 0.80, 1.0] } else { [1.0, 0.74, 0.40] }, 3.4);
    });
}

/// A row of vertebrae along a line, for where there are many of them and one stands three metres off: a body, a spur, two wings.
pub(super) fn column(k: &mut Bench, line: &[P3], back: P3, from: f32, to: f32, m: Stuff) {
    let one = k.cast(|k| {
        k.lathe([0.0, -0.42, 0.0], [0.0, 1.0, 0.0], &[[0.44, 0.0], [0.30, 0.40], [0.44, 0.84]], 6, m);
        k.cone([0.0, 0.02, 0.24], [0.0, -0.26, 1.02], 0.19, 0.004, 4, m);
        for x in [-1.0f32, 1.0] { k.cone([x * 0.24, 0.04, 0.08], [x * 0.88, 0.02, 0.32], 0.17, 0.004, 4, m); }
    });
    let pts: Vec<Vec3> = crate::shapes::curve(&line.iter().map(|p| Vec3::from(*p)).collect::<Vec<_>>(), 5);
    let long: f32 = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let mut s = 0.0;
    while s < long {
        let w = from + (to - from) * s / long;
        let (c, d) = crate::shapes::along(&pts, s + w * 0.45);
        let z = (Vec3::from(back) - d * Vec3::from(back).dot(d)).normalize_or(Vec3::Z);
        k.put(&one, Affine3A::from_mat3_translation(glam::Mat3::from_cols(d.cross(z), d, z) * glam::Mat3::from_diagonal(Vec3::new(w, w * 0.92, w)), c));
        s += w * 0.90;
    }
    let thread: Vec<P3> = pts.iter().step_by(3).chain(pts.last()).map(|p| (*p).into()).collect();
    k.pipe(&thread, to * 0.24, 5, S::SINEW_DARK);
}

/// What he has his feet in: the bed of the trolley, a carpet nailed on it, four wheels, and the luggage of others.
fn trolley(k: &mut Bench, s: &Spec, brass: Stuff) {
    let black = s.house == 1;
    let wood = if black { S::PLATE_DARK } else { S::HIDE.lit(0.8).polish(0.35) };
    k.cube([0.0, 0.225, 0.74], [2.70, 0.085, 1.24], wood);
    k.cube([0.0, 0.274, 0.74], [2.60, 0.016, 1.15], cloth(CARPET).into([0x14100E, 0x201A17, 0x2E2621, 0x3F352E, 0x52463D, 0x685A4F], 0.30, 9.0));
    let rim: Vec<(Vec3, f32)> = [[-1.36f32, 0.10f32], [-1.36, 1.38], [1.36, 1.38], [1.36, 0.10], [-1.36, 0.10]].iter().map(|p| (Vec3::new(p[0], 0.228, p[1]), 0.026)).collect();
    k.gut(&rim, 6, brass);
    k.both(|k| for z in [0.34f32, 1.14] {
        k.lathe([1.105, 0.150, z], [1.0, 0.0, 0.0], &[[0.110, 0.0], [0.150, 0.006], [0.150, 0.044], [0.110, 0.050]], 14, S::RUBBER);
        for i in 0..5 { let a = i as f32 / 5.0 * TAU; k.beam([1.130, 0.150, z], [1.130, 0.150 + a.cos() * 0.118, z + a.sin() * 0.118], 0.020, 0.014, brass); }
        k.tube([1.04, 0.150, z], [1.175, 0.150, z], 0.026, 7, S::IRON);
        k.beam([1.05, 0.150, z], [1.05, 0.20, z], 0.03, 0.07, S::IRON);
    });
    // ---- the luggage of others, as high as it will stand; and a label on every piece of it
    let mut d = k.dice.fork("luggage");
    for (x, n) in [(-0.92f32, 4usize), (0.95, 3)] {
        let mut y = 0.282f32;
        for i in 0..n {
            let (w, h, z) = (d.range(0.56, 0.78), d.range(0.16, 0.25), d.range(0.34, 0.44));
            let m = match d.below(5) { 0 => cloth(TWEED), 1 => S::HIDE.lit(1.1), 2 => S::HIDE.lit(0.6).polish(0.4), 3 => cloth([0x14202A, 0x1F303E, 0x2D4454, 0x3F5B6C, 0x557585, 0x7393A1]), _ => cloth(CARD) };
            let at = [x + d.range(-0.08, 0.08), y, 0.62 + d.range(-0.10, 0.16)];
            if i + 1 == n && d.chance(0.6) { hatbox(k, at, m, brass); break; }
            case(k, at, [w, h, z], m, d.range(-14.0, 14.0), brass, d.below(3));
            y += h + 0.006;
        }
    }
    // sticks and umbrellas that somebody leant there for a moment
    for (i, x) in [0.40f32, 0.47, 0.52].into_iter().enumerate() { k.gut(&[(Vec3::new(x, 0.285, 1.22), 0.012), (Vec3::new(x + 0.05, 0.80, 1.27), 0.013 + 0.010 * (i == 1) as u8 as f32), (Vec3::new(x + 0.09, 1.10, 1.335), 0.010), (Vec3::new(x + 0.10, 1.17, 1.32), 0.010), (Vec3::new(x + 0.09, 1.19, 1.27), 0.010)], 6, [S::HIDE, S::OIL, S::BONE][i]); }
}
/// A suitcase, lying: how wide, high and deep; and how it was tied up.
fn case(k: &mut Bench, at: P3, size: P3, m: Stuff, yaw: f32, brass: Stuff, tied: usize) {
    let [w, h, z] = size;
    k.within(Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw.to_radians()), at.into()), |k| {
        k.cube([0.0, h * 0.5, 0.0], [w, h, z], m);
        k.cube([0.0, h * 0.5, 0.0], [w + 0.006, 0.014, z + 0.006], S::OIL);
        for (x, zz) in [(-0.5f32, -0.5f32), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] { for y in [0.018, h - 0.018] { k.cube([x * (w - 0.030), y, zz * (z - 0.030)], [0.046, 0.044, 0.046], S::HIDE.lit(0.55)); } }
        k.gut(&[(Vec3::new(-0.055, h * 0.5, -z * 0.5), 0.007), (Vec3::new(-0.045, h * 0.5 - 0.01, -z * 0.5 - 0.034), 0.010), (Vec3::new(0.045, h * 0.5 - 0.01, -z * 0.5 - 0.034), 0.010), (Vec3::new(0.055, h * 0.5, -z * 0.5), 0.007)], 5, S::HIDE.lit(0.6));
        for x in [-0.30f32, 0.30] { k.cube([x * w, h * 0.5, -z * 0.5 - 0.004], [0.036, 0.040, 0.012], brass); }
        if tied == 1 { for x in [-0.22f32, 0.22] { k.cube([x * w, h * 0.5, 0.0], [0.034, h + 0.012, z + 0.012], S::HIDE.lit(0.75)); } }
        if tied == 2 { k.cube([0.02, h * 0.5, 0.0], [0.010, h + 0.010, z + 0.010], S::WEBBING); k.cube([0.0, h * 0.5, 0.03], [w + 0.010, h + 0.010, 0.010], S::WEBBING); }
        // where it has been
        k.cube([-0.16 * w, h * 0.5, -z * 0.5 - 0.002], [0.085, h * 0.42, 0.006], S::SHELL.lit(0.8));
        k.cube([0.12 * w, h * 0.62, -z * 0.5 - 0.002], [0.060, 0.050, 0.006], if tied == 0 { S::ENAMEL_RED } else { S::ENAMEL_GREEN });
    });
}
fn hatbox(k: &mut Bench, at: P3, m: Stuff, brass: Stuff) {
    k.lathe(at, [0.0, 1.0, 0.0], &[[0.185, 0.0], [0.19, 0.01], [0.19, 0.20]], 14, m);
    k.lathe([at[0], at[1] + 0.185, at[2]], [0.0, 1.0, 0.0], &[[0.200, 0.0], [0.200, 0.055], [0.190, 0.065]], 14, m.lit(0.8));
    k.gut(&[(Vec3::new(at[0] - 0.12, at[1] + 0.24, at[2]), 0.006), (Vec3::new(at[0], at[1] + 0.34, at[2] + 0.01), 0.007), (Vec3::new(at[0] + 0.12, at[1] + 0.24, at[2]), 0.006)], 4, S::HIDE);
    k.lathe([at[0], at[1] + 0.12, at[2] - 0.188], [0.0, 0.0, -1.0], &[[0.016, 0.0], [0.016, 0.008]], 6, brass);
}

/// The rail over their heads, and the six that go round on it. All of it hangs from one shaft, and is drawn up for whoever is taller than most.
fn carousel(k: &mut Bench, s: &Spec, bone: Stuff, brass: Stuff) {
    let round = |r: f32, y: f32, t: f32, n: usize| -> Vec<(Vec3, f32)> { (0..=n).map(|i| { let a = i as f32 / n as f32 * TAU; (Vec3::new(a.cos() * r, y, a.sin() * r), t) }).collect() };
    let wheel = k.part("wheel", RAIL, |k| {
        k.gut(&round(ROUND, 0.0, 0.024, 32), 6, brass);
        k.gut(&round(ROUND, 0.075, 0.012, 32), 5, S::IRON);
        k.ring([0.0; 3], 24, ROUND, |k, i| { if i % 2 == 0 { k.cube([0.0, 0.038, 0.0], [0.016, 0.062, 0.020], S::IRON); } else { k.cube([0.0, 0.092, 0.0], [0.034, 0.026, 0.022], S::STEEL); } });
        // what steadies it: four brackets, that run up and down on the rods of the cage
        k.both(|k| for (x, z) in [(1.79f32, -1.22f32), (1.85, 1.31)] {
            let to = Vec3::new(x, 0.0, z - RAIL[2]);
            let d = to.normalize();
            k.gut(&[(to + Vec3::Y * 0.02, 0.034), (d * (ROUND + 0.40) + Vec3::Y * 0.12, 0.020), (d * ROUND + Vec3::Y * 0.06, 0.028)], 6, bone);
        });
        // the hub
        k.lathe([0.0, 0.68, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.062, 0.02], [0.062, 0.20], [0.044, 0.23], [0.044, 0.36]], 9, S::IRON);
    });
    for (i, n) in CAR.into_iter().enumerate() {
        let b = k.on(wheel, |k| k.bone_r(n, [0.0; 3], [0.0, STANDS[i], 0.0]));
        k.on(b, |k| {
            // a rib, from the hub out and down to the rail
            let y = 0.710 + 0.030 * i as f32;
            k.gut(&[(Vec3::new(0.0, y, -0.04), 0.024), (Vec3::new(0.0, y - 0.005, -0.42), 0.019), (Vec3::new(0.0, y - 0.10 - 0.02 * i as f32, -0.86), 0.020), (Vec3::new(0.0, 0.40, -1.19), 0.021), (Vec3::new(0.0, 0.10, -ROUND), 0.026)], 6, bone);
            k.lathe([0.0, y - 0.013, 0.0], [0.0, 1.0, 0.0], &[[0.066, 0.0], [0.074, 0.005], [0.074, 0.021], [0.066, 0.026]], 10, brass);
            k.gut(&[(Vec3::new(0.02, y - 0.02, -0.10), 0.006), (Vec3::new(0.05, y - 0.10, -0.60), 0.011), (Vec3::new(0.04, 0.34, -1.10), 0.011), (Vec3::new(0.02, 0.06, -ROUND + 0.03), 0.007)], 5, S::SINEW_DARK);
            // the runner: two wheels on the rail, and a shoulder under it
            for x in [-0.052f32, 0.052] { k.lathe([x, 0.052, -ROUND - 0.030], [0.0, 0.0, 1.0], &[[0.030, 0.0], [0.024, 0.016], [0.024, 0.044], [0.030, 0.060]], 8, S::STEEL); }
            k.cube([0.0, 0.052, -ROUND - 0.040], [0.150, 0.030, 0.012], S::IRON);
            k.beam([0.0, 0.06, -ROUND - 0.036], [0.0, -0.06, -ROUND - 0.012], 0.060, 0.022, S::IRON);
            k.tube([0.0, -0.075, -ROUND], [0.0, -0.030, -ROUND], 0.036, 8, brass);
        });
        k.on(b, |k| hands::arm(k, s, ARM[i], [0.0, -0.090, -ROUND], [180.0, 0.0, 0.0], hands::RING, WHOSE[i].0, WHOSE[i].1));
        let last = k.arms.len() - 1;
        k.arms[last].bend = -1.0;
    }
}

/// A piece of cloth that goes round somebody who is not there, and is open behind: at so many heights how wide and deep it is, and how far forward its middle; so many degrees round to
/// either side from the front.
fn husk(k: &mut Bench, rows: &[(f32, f32, f32, f32)], round: f32, thick: f32, m: Stuff) {
    let n = 9usize;
    let rings: Vec<Vec<Vec3>> = rows.iter().map(|(y, w, d, z)| {
        let at = |i: usize, t: f32| { let a = (i as f32 / (n - 1) as f32 * 2.0 - 1.0) * round.to_radians(); Vec3::new(a.sin() * (w * 0.5 - t), *y, z - a.cos() * (d * 0.5 - t)) };
        (0..n).map(|i| at(i, 0.0)).chain((0..n).rev().map(|i| at(i, thick))).collect()
    }).collect();
    k.skin(&rings, [false, false], m);
}

/// Himself: what there is between the trolley and the cap.
fn himself(k: &mut Bench, s: &Spec, bone: Stuff, brass: Stuff) {
    let black = s.house == 1;
    let coat = hands::livery(s);
    let him = k.bone("him", WAIST);
    k.on(him, |k| {
        // ---- before: the tunic
        husk(k, &[(-0.20, 0.68, 0.50, 0.0), (-0.10, 0.59, 0.44, 0.0), (0.00, 0.52, 0.38, 0.0), (0.05, 0.52, 0.38, 0.0), (0.26, 0.64, 0.42, -0.01), (0.50, 0.77, 0.46, -0.02), (0.70, 0.84, 0.43, -0.01), (0.83, 0.82, 0.36, 0.0), (0.91, 0.66, 0.28, 0.01), (0.985, 0.30, 0.24, 0.01)], 118.0, 0.022, coat);
        // its hem, and both edges of it at the back, where it has been cut open to get at what is behind
        let edge = |x: f32| -> Vec<(Vec3, f32)> { [(-0.20f32, 0.68f32, 0.50f32), (0.0, 0.52, 0.38), (0.50, 0.77, 0.44), (0.70, 0.84, 0.42), (0.90, 0.66, 0.28)].iter().map(|(y, w, d)| { let a = 118.0f32.to_radians(); (Vec3::new(x * a.sin() * w * 0.49, *y, -a.cos() * d * 0.49), 0.010) }).collect() };
        for x in [-1.0f32, 1.0] { k.gut(&edge(x), 5, coat.lit(0.7)); }
        let hem: Vec<(Vec3, f32)> = (0..=12).map(|i| { let a = (i as f32 / 12.0 * 2.0 - 1.0) * 118.0f32.to_radians(); (Vec3::new(a.sin() * 0.340, -0.20, -a.cos() * 0.250), 0.011) }).collect();
        k.gut(&hem, 5, brass);
        // a belt, and its buckle
        let belt: Vec<(Vec3, f32)> = (0..=12).map(|i| { let a = (i as f32 / 12.0 * 2.0 - 1.0) * 118.0f32.to_radians(); (Vec3::new(a.sin() * 0.262, 0.022, -a.cos() * 0.192), 0.020) }).collect();
        k.gut(&belt, 6, S::HIDE.lit(0.5).polish(0.6));
        k.cube([0.0, 0.022, -0.212], [0.095, 0.070, 0.016], brass);
        // two rows of buttons. One is missing, and he knows
        for i in 0..5 { for x in [-1.0f32, 1.0] {
            let y = 0.14 + 0.145 * i as f32;
            let (w, d, z) = ([0.57f32, 0.66, 0.755, 0.82, 0.83][i], [0.40f32, 0.43, 0.455, 0.435, 0.38][i], [-0.005f32, -0.012, -0.018, -0.010, 0.0][i]);
            let xx = x * (0.070 + 0.017 * i as f32);
            let a = (xx / (w * 0.5)).asin();
            let at = Vec3::new(xx, y, z - a.cos() * d * 0.5);
            if i as u8 == 1 + s.variant % 3 && x > 0.0 { k.gut(&[(at, 0.003), (at + Vec3::new(0.004, -0.018, -0.010), 0.002), (at + Vec3::new(0.010, -0.034, -0.006), 0.002)], 4, S::HIDE); continue; }
            k.lathe(at.into(), [a.sin(), 0.0, -a.cos()], &[[0.019, -0.006], [0.021, 0.004], [0.016, 0.012], [0.004, 0.016]], 8, brass);
        } }
        k.gut(&[(Vec3::new(0.030, 0.045, -0.196), 0.006), (Vec3::new(0.040, 0.30, -0.222), 0.007), (Vec3::new(0.036, 0.52, -0.250), 0.007), (Vec3::new(0.022, 0.74, -0.224), 0.007), (Vec3::new(0.006, 0.96, -0.115), 0.006)], 5, coat.lit(1.45));
        // the collar: it stands, and there is nothing in it
        k.lathe([0.0, 0.965, 0.010], [0.0, 1.0, 0.0], &[[0.120, 0.0], [0.128, 0.012], [0.122, 0.105]], 12, coat.lit(0.8));
        k.lathe([0.0, 1.066, 0.010], [0.0, 1.0, 0.0], &[[0.122, 0.0], [0.129, 0.004], [0.128, 0.016], [0.110, 0.018]], 12, brass);
        k.lathe([0.0, 1.078, 0.010], [0.0, 1.0, 0.0], &[[0.104, 0.0], [0.100, 0.005]], 10, S::OIL);
        // epaulettes, and what hangs from them; and a cord, for having been polite for thirty years
        k.both(|k| {
            k.loft(&[([0.21, 0.955, 0.0], [0.10, 0.030], 2.6), ([0.30, 0.930, -0.005], [0.13, 0.034], 2.8), ([0.415, 0.895, -0.010], [0.17, 0.040], 2.8), ([0.455, 0.880, -0.010], [0.15, 0.036], 2.4)], [1.0, -0.3, 0.0], 8, brass);
            for i in 0..7 { let z = -0.075 + 0.022 * i as f32; k.tube([0.452, 0.885, z], [0.468 + 0.004 * (i % 2) as f32, 0.800 - 0.010 * (i % 3) as f32, z], 0.0085, 5, brass); }
        });
        k.gut(&[(Vec3::new(-0.33, 0.90, -0.10), 0.009), (Vec3::new(-0.30, 0.62, -0.225), 0.010), (Vec3::new(-0.20, 0.50, -0.250), 0.010), (Vec3::new(-0.105, 0.60, -0.262), 0.009)], 5, brass);
        k.gut(&[(Vec3::new(-0.35, 0.90, -0.09), 0.008), (Vec3::new(-0.345, 0.52, -0.20), 0.009), (Vec3::new(-0.22, 0.40, -0.240), 0.009), (Vec3::new(-0.105, 0.58, -0.264), 0.008)], 5, brass);
        // ---- and behind: what a coat is for
        k.spine(&[[0.0, -0.06, 0.05], [0.0, 0.30, 0.135], [0.0, 0.66, 0.130], [0.0, 0.94, 0.050]], [0.0, 0.0, 1.0], 0.175, 0.125, bone);
        k.ribs([0.0, 0.20, 0.110], [0.0, 0.80, 0.100], [0.0, 0.0, 1.0], 5, 0.66, 0.30, 0.017, bone);
        k.gut(&[(Vec3::new(-0.36, 0.84, 0.02), 0.030), (Vec3::new(-0.18, 0.89, 0.065), 0.024), (Vec3::new(0.0, 0.90, 0.075), 0.034), (Vec3::new(0.18, 0.89, 0.065), 0.024), (Vec3::new(0.36, 0.84, 0.02), 0.030)], 7, bone);
        for x in [-1.0f32, 1.0] { k.tendons([x * 0.06, 0.16, 0.13], [x * 0.30, 0.78, 0.09], [x * 0.10, 0.84, 0.13], 3, 0.013, S::SINEW); }
        // laces across it, and he has been let out twice
        for i in 0..5 { let y = 0.04 + 0.15 * i as f32; let w = [0.215f32, 0.235, 0.285, 0.315, 0.335][i]; k.beam([-w, y, 0.105], [w, y + 0.075, 0.105], 0.010, 0.006, S::HIDE); }
        // the works of a table clock, where one would expect something else
        k.lathe([0.0, 0.47, 0.030], [0.0, 0.0, 1.0], &[[0.070, 0.0], [0.075, 0.010], [0.075, 0.050], [0.066, 0.060]], 12, brass);
        k.gear([0.0, 0.47, 0.098], [0.0, 0.0, 1.0], 0.058, 14, 0.010, 0.010, S::STEEL);
        // the peg, for his cap
    });
    k.on(him, |k| { k.part("beat", [0.0, 0.47, 0.115], |k| { k.beam([-0.050, 0.0, 0.0], [0.050, 0.0, 0.0], 0.012, 0.008, S::COPPER); k.tube([0.0, 0.0, -0.012], [0.0, 0.0, 0.010], 0.012, 6, S::BRASS); }); });
    // bellows, on either side, for the voice
    for (n, x) in [("lung.l", -1.0f32), ("lung.r", 1.0)] {
        k.on(him, |k| k.part(n, [x * 0.165, 0.24, 0.02], |k| {
            let line: Vec<[f32; 2]> = (0..11).map(|i| [if i % 2 == 0 { 0.058 } else { 0.086 }, 0.036 * i as f32]).collect();
            k.lathe([0.0; 3], [0.0, 1.0, 0.0], &line, 8, S::HIDE.lit(0.8));
            k.tube([0.0, -0.012, 0.0], [0.0, 0.010, 0.0], 0.090, 8, brass);
        }));
        k.on(him, |k| { k.gut(&[(Vec3::new(x * 0.165, 0.60, 0.02), 0.020), (Vec3::new(x * 0.12, 0.80, 0.03), 0.018), (Vec3::new(x * 0.05, 0.99, 0.02), 0.016)], 6, S::COPPER_PIPE); });
    }
    // ---- the peg, the cap, and a speaking trumpet that comes up beside it
    let peg = k.on(him, |k| k.part("peg", [0.0, 1.06, 0.010], |k| {
        k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.030, 0.03], [0.014, 0.05], [0.012, 0.235]], 7, brass);
        let coil: Vec<(Vec3, f32)> = (0..=30).map(|i| { let a = i as f32 / 30.0 * TAU * 5.0; (Vec3::new(a.cos() * 0.026, 0.045 + 0.0052 * i as f32, a.sin() * 0.026), 0.0045) }).collect();
        k.gut(&coil, 4, S::STEEL);
        // (what is under the cap: a hook, and the number it goes by)
        k.gut(&[(Vec3::new(0.0, 0.230, 0.0), 0.009), (Vec3::new(0.0, 0.265, 0.0), 0.009), (Vec3::new(0.0, 0.285, -0.018), 0.008), (Vec3::new(0.0, 0.272, -0.036), 0.005)], 5, S::STEEL);
        k.cube([0.022, 0.215, -0.020], [0.040, 0.028, 0.004], S::ENAMEL);
    }));
    k.on(peg, |k| k.part("cap", [0.0, 0.235, 0.0], |k| cap(k, s, coat, brass)));
    k.on(him, |k| k.part("horn", [0.085, 1.040, -0.020], |k| {
        k.gut(&[(Vec3::ZERO, 0.014), (Vec3::new(0.030, 0.085, -0.010), 0.013), (Vec3::new(0.055, 0.130, -0.060), 0.013), (Vec3::new(0.060, 0.125, -0.120), 0.017)], 7, brass);
        k.lathe([0.060, 0.125, -0.115], [0.0, -0.10, -1.0], &[[0.017, 0.0], [0.026, 0.05], [0.046, 0.095], [0.078, 0.125]], 10, brass);
        k.lathe([0.060, 0.118, -0.205], [0.0, -0.10, -1.0], &[[0.045, 0.0], [0.030, 0.004]], 8, S::OIL);
    }));
    // ---- the two arms he came with
    for (i, x) in [(6usize, 1.0f32), (7, -1.0)] {
        k.on(him, |k| { hands::arm(k, s, ARM[i], [x * SHOULDER[0], SHOULDER[1], SHOULDER[2]], [180.0, 0.0, 0.0], hands::OWN, WHOSE[i].0, WHOSE[i].1); });
        let last = k.arms.len() - 1;
        k.arms[last].bend = -1.0;
    }
    // ---- the spine he stands on, out of the bed of the trolley
    let n = k.arm("spine", [0.0, 0.28, 0.86], [0.0, 0.0, 0.0], Size { upper: 1.02, fore: 1.02, heft: 0.205 }, Look::Spine, Tool::Bare(0.02));
    // (whose joints do not turn about themselves when he leans over; it goes up in a bow to the back, and the lower he stoops the rounder that is)
    k.shortest.push(n);
    if let Some(Join::Cord(c)) = k.joins.last_mut() { (c.a.2, c.b.2, c.long) = (Vec3::new(0.0, 0.94, 0.34), Vec3::new(0.0, 0.94, 0.34), 1.86); }
    k.lathe([0.0, 0.275, 0.86], [0.0, 1.0, 0.0], &[[0.30, 0.0], [0.30, 0.02], [0.24, 0.035]], 12, brass);
}
/// His cap: a page's in the one house, with a strap under a chin that is not there; in the other a railwayman's, with a peak.
fn cap(k: &mut Bench, s: &Spec, coat: Stuff, brass: Stuff) {
    k.turned([0.0; 3], [-7.0, 0.0, 5.0], |k| {
        if s.house == 1 {
            k.loft(&[([0.0, 0.0, 0.0], [0.300, 0.330], 2.1), ([0.0, 0.055, 0.0], [0.300, 0.330], 2.1), ([0.0, 0.100, -0.012], [0.370, 0.390], 2.1), ([0.0, 0.125, -0.006], [0.350, 0.365], 2.1), ([0.0, 0.138, 0.0], [0.140, 0.150], 2.0)], [0.0, 1.0, 0.0], 14, coat);
            k.loft(&[([0.0, 0.012, 0.0], [0.306, 0.336], 2.1), ([0.0, 0.040, 0.0], [0.306, 0.336], 2.1)], [0.0, 1.0, 0.0], 14, S::OIL);
            // the peak
            k.loft(&[([0.0, 0.014, -0.120], [0.270, 0.012], 2.4), ([0.0, 0.000, -0.180], [0.240, 0.012], 2.4), ([0.0, -0.022, -0.225], [0.130, 0.010], 2.2)], [0.0, -0.3, -1.0], 8, S::OIL);
        } else {
            k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.158, 0.0], [0.160, 0.004], [0.152, 0.108], [0.146, 0.116], [0.040, 0.121]], 14, coat);
            for y in [0.010f32, 0.086] { k.lathe([0.0, y, 0.0], [0.0, 1.0, 0.0], &[[0.158, 0.0], [0.164, 0.004], [0.163, 0.014], [0.156, 0.018]], 14, brass); }
            k.lathe([0.0, 0.116, 0.0], [0.0, 1.0, 0.0], &[[0.020, 0.0], [0.024, 0.008], [0.008, 0.020]], 7, brass);
        }
        k.lathe([0.0, 0.004, 0.0], [0.0, -1.0, 0.0], &[[0.150, 0.0], [0.146, 0.004]], 12, S::OIL);
        k.gut(&[(Vec3::new(-0.150, 0.010, -0.020), 0.007), (Vec3::new(-0.142, -0.130, -0.034), 0.008), (Vec3::new(-0.070, -0.235, -0.044), 0.009), (Vec3::new(0.070, -0.235, -0.044), 0.009), (Vec3::new(0.142, -0.130, -0.034), 0.008), (Vec3::new(0.150, 0.010, -0.020), 0.007)], 5, S::HIDE.lit(0.45).polish(0.5));
        k.cube([0.0, 0.056, if s.house == 1 { -0.168 } else { -0.158 }], [0.090, 0.050, 0.010], if s.house == 1 { S::STEEL } else { S::ENAMEL }).sign(F::Front, "1", 1, 0x201410);
    });
}

/// A folding stand for luggage, that has got a grating instead of straps; a lamp clipped to it; and over it the balance.
fn rack(k: &mut Bench, s: &Spec, bone: Stuff, brass: Stuff) {
    let black = s.house == 1;
    // (it runs on two strips of brass, let into the floor: it can be pushed right up to them)
    for z in [-0.265f32, 0.265] { k.cube([0.80, 0.008, TRAY[2] + z], [1.90, 0.016, 0.060], S::IRON); k.cube([0.80, 0.013, TRAY[2] + z], [1.86, 0.016, 0.022], brass); }
    k.part("rack", [TRAY[0], 0.0, TRAY[2]], |k| {
        for x in [-0.40f32, 0.40] {
            k.beam([x, 0.015, -0.27], [x, 0.735, 0.27], 0.030, 0.040, brass);
            k.beam([x * 0.93, 0.015, 0.27], [x * 0.93, 0.735, -0.27], 0.030, 0.040, brass);
            k.tube([x * 1.04, 0.375, 0.0], [x * 0.88, 0.375, 0.0], 0.022, 7, S::IRON);
        }
        for z in [-0.265f32, 0.265] { k.tube([-0.41, 0.030, z], [0.41, 0.030, z], 0.016, 6, S::IRON); }
        // what falls through it lies in here, among what fell through before
        k.funnel([0.0, 0.735, 0.0], [0.94, 0.58], [0.0, 0.585, 0.0], [0.50, 0.30], S::IRON, S::OIL);
        k.cube([0.0, 0.575, 0.0], [0.52, 0.020, 0.32], S::IRON);
        for i in 0..9 { let (x, z, a, b) = (k.dice.range(-0.20, 0.20), k.dice.range(-0.11, 0.11), k.dice.range(-0.3, 0.3), k.dice.range(-0.3, 0.3)); k.lathe([x, 0.584, z], [a, 1.0, b], &[[0.014, 0.0], [0.014, 0.005]], 6, if i % 3 == 0 { S::COPPER } else if i % 3 == 1 { S::BRASS } else { S::BONE }); }
        // a frame, with a rim, for whatever rolls
        for z in [-0.318f32, 0.318] { k.cube([0.0, 0.785, z], [1.00, 0.072, 0.026], brass); }
        for x in [-0.488f32, 0.488] { k.cube([x, 0.785, 0.0], [0.026, 0.072, 0.61], brass); }
        k.sheet([-0.478, 0.797, -0.306], [0.956, 0.0, 0.0], [0.0, 0.0, 0.612], S::GRATE);
        for i in 0..7 { k.tube([-0.40 + 0.1333 * i as f32, 0.788, -0.308], [-0.40 + 0.1333 * i as f32, 0.788, 0.308], 0.0065, 5, S::STEEL); }
        // the lamp on it, for looking at things by
        k.gut(&[(Vec3::new(0.47, 0.80, 0.30), 0.014), (Vec3::new(0.56, 1.05, 0.34), 0.010), (Vec3::new(0.50, 1.30, 0.22), 0.010), (Vec3::new(0.40, 1.34, 0.10), 0.012)], 6, bone);
        k.turned([0.40, 1.34, 0.10], [28.0, 0.0, 14.0], |k| {
            k.lathe([0.40, 1.37, 0.10], [0.0, -1.0, 0.0], &[[0.022, 0.0], [0.048, 0.030], [0.092, 0.085], [0.098, 0.115]], 10, if black { S::BLACK_IRON } else { S::ENAMEL_GREEN });
            k.lathe([0.40, 1.30, 0.10], [0.0, -1.0, 0.0], &[[0.030, 0.0], [0.040, 0.025], [0.020, 0.050]], 7, if black { S::LAMP_COLD } else { S::LAMP_AMBER });
            k.lamp([0.40, 1.20, 0.10], if black { [0.70, 0.84, 1.0] } else { [1.0, 0.80, 0.50] }, 1.9);
        });
    });
    // ---- the balance: a bracket from the rod of the cage, and it hangs from that
    k.gut(&[(Vec3::new(1.87, 2.52, -1.27), 0.034), (Vec3::new(1.66, 2.80, -1.42), 0.024), (Vec3::new(1.36, 2.88, -1.47), 0.020), (Vec3::new(TRAY[0], 2.84, TRAY[2]), 0.022)], 7, bone);
    k.part("balance", [TRAY[0], 2.83, TRAY[2]], |k| {
        k.tube([0.0, 0.01, 0.0], [0.0, -0.075, 0.0], 0.009, 5, S::STEEL);
        // (a card with figures round it; nobody can read them from below, and nobody is meant to)
        k.lathe([0.0, -0.185, 0.022], [0.0, 0.0, -1.0], &[[0.118, 0.0], [0.130, 0.006], [0.130, 0.036], [0.112, 0.044]], 14, brass);
        k.lathe([0.0, -0.185, -0.020], [0.0, 0.0, -1.0], &[[0.112, 0.0], [0.110, 0.003]], 14, S::ENAMEL.rust(0.04, 3.0));
        for i in 0..11 { let a = (i as f32 * 27.0 - 135.0f32).to_radians(); let r = if i % 5 == 0 { 0.084 } else { 0.092 }; k.within(Affine3A::from_translation(Vec3::new(-a.sin() * r, -0.185 + a.cos() * r, -0.0245)) * Affine3A::from_rotation_z(a), |k| { k.cube([0.0; 3], [0.008, if i % 5 == 0 { 0.030 } else { 0.015 }, 0.003], if i > 8 { S::ENAMEL_RED } else { S::OIL }); }); }
        k.part("weight", [0.0, -0.185, -0.030], |k| { k.cube([0.0, 0.034, 0.0], [0.010, 0.098, 0.005], S::ENAMEL_RED); k.lathe([0.0, 0.0, 0.004], [0.0, 0.0, -1.0], &[[0.016, 0.0], [0.016, 0.008], [0.004, 0.012]], 7, brass); });
        k.lathe([0.0, -0.265, 0.0], [0.0, -1.0, 0.0], &[[0.030, -0.02], [0.030, 0.020], [0.014, 0.040], [0.014, 0.060]], 8, brass);
    });
    let balance = k.bones.iter().position(|b| b.name == "balance").expect("it has just been made") as Id;
    k.on(balance, |k| k.part("hook", [0.0, -0.320, 0.0], |k| { k.tube([0.0, 0.05, 0.0], [0.0, -0.03, 0.0], 0.010, 6, S::ROD); k.hook([0.0, -0.02, 0.0], 0.135, S::STEEL); }));
    // ---- the bell, on the other side, where whoever works there stands
    k.gut(&[(Vec3::new(-1.90, 1.02, -1.28), 0.024), (Vec3::new(-1.78, 1.00, -1.31), 0.018), (Vec3::new(BELL[0], 1.035, BELL[2]), 0.022)], 6, bone);
    k.lathe([BELL[0], 1.030, BELL[2]], [0.0, 1.0, 0.0], &[[0.070, 0.0], [0.082, 0.008], [0.082, 0.024], [0.060, 0.030]], 10, S::HIDE.lit(0.6));
    k.lathe([BELL[0], 1.058, BELL[2]], [0.0, 1.0, 0.0], &[[0.064, 0.0], [0.066, 0.006], [0.054, 0.034], [0.026, 0.050], [0.008, 0.054]], 12, brass);
    k.part("bell", [BELL[0], 1.106, BELL[2]], |k| { k.tube([0.0, -0.012, 0.0], [0.0, 0.010, 0.0], 0.007, 6, S::STEEL); k.lathe([0.0, 0.006, 0.0], [0.0, 1.0, 0.0], &[[0.013, 0.0], [0.015, 0.005], [0.006, 0.013]], 7, brass); });
}

/// Where the three bags are as long as nobody has brought any.
const KEPT: [f32; 3] = [0.0, 1.30, 0.60];
/// One of them by itself, shut, and what it hangs from is at nought: for whoever draws people who are on their way to him ([`carried`]).
pub fn bag_alone(k: &mut Bench, s: &Spec, which: usize) {
    bag(k, s, BAG[which % BAG.len()], if s.house == 1 { S::STEEL } else { S::BRASS }, [0.0; 3], false);
}
/// What somebody has it all in. Each hangs from what one carries it by.
fn bag(k: &mut Bench, s: &Spec, name: &str, brass: Stuff, kept: [f32; 3], lining: bool) {
    let v = s.variant as usize % 3;
    let lined = cloth([[0x2A1216, 0x471E24, 0x683036, 0x89464A, 0xA96264, 0xC58684], [0x1B2430, 0x2C3A4C, 0x46586E, 0x667B93, 0x8FA2B6, 0xB9C6D2], [0x3A3014, 0x5A4B20, 0x7E6A32, 0xA08948, 0xBFA868, 0xDAC78E]][v]);
    match name {
        "bag.a" => {
            // a satchel: the strap goes over the shoulder
            let m = S::HIDE.lit([1.05, 0.62, 1.3][v]);
            let b = k.part(name, kept, |k| {
                k.gut(&[(Vec3::new(-0.150, -0.455, 0.0), 0.010), (Vec3::new(-0.110, -0.180, 0.0), 0.011), (Vec3::new(-0.050, -0.030, 0.0), 0.012), (Vec3::new(0.0, 0.0, 0.0), 0.013), (Vec3::new(0.050, -0.030, 0.0), 0.012), (Vec3::new(0.110, -0.180, 0.0), 0.011), (Vec3::new(0.150, -0.455, 0.0), 0.010)], 5, m.lit(0.85));
                k.loft(&[([0.0, -0.430, 0.0], [0.330, 0.080], 4.0), ([0.0, -0.520, 0.0], [0.345, 0.115], 3.6), ([0.0, -0.660, 0.0], [0.345, 0.125], 3.6), ([0.0, -0.700, 0.0], [0.320, 0.100], 3.4)], [0.0, -1.0, 0.0], 12, m);
                for x in [-0.155f32, 0.155] { k.cube([x, -0.450, 0.0], [0.030, 0.034, 0.050], brass); }
            });
            k.on(b, |k| { k.part("bag.a.flap", [0.0, -0.430, 0.052], |k| { k.cube([0.0, 0.004, -0.058], [0.336, 0.012, 0.118], m.lit(0.92)); k.cube([0.0, -0.085, -0.118], [0.336, 0.175, 0.012], m.lit(0.92)); for x in [-0.09f32, 0.09] { k.cube([x, -0.110, -0.126], [0.026, 0.150, 0.008], m.lit(0.7)); k.cube([x, -0.140, -0.131], [0.034, 0.030, 0.008], brass); } }); });
            if lining { k.on(b, |k| { k.part("bag.a.lining", [0.0, -0.432, 0.0], |k| { k.loft(&[([0.0, -0.01, 0.0], [0.300, 0.062], 3.4), ([0.0, 0.10, 0.004], [0.330, 0.085], 2.8), ([0.0, 0.200, 0.010], [0.290, 0.066], 2.6), ([0.0, 0.245, 0.014], [0.18, 0.030], 2.2)], [0.0, 1.0, 0.0], 10, lined); }); }); }
        }
        "bag.b" => {
            // one that opens at the top like a mouth, and shuts with a snap: as doctors have, and those who sell things at the door
            let m = if v == 1 { cloth(TWEED) } else { S::HIDE.lit([0.55, 0.0, 0.85][v]).polish(0.45) };
            let b = k.part(name, kept, |k| {
                k.gut(&[(Vec3::new(-0.070, -0.105, 0.030), 0.008), (Vec3::new(-0.055, -0.020, 0.012), 0.010), (Vec3::new(0.0, 0.0, 0.0), 0.012), (Vec3::new(0.055, -0.020, 0.012), 0.010), (Vec3::new(0.070, -0.105, 0.030), 0.008)], 5, m.lit(0.8));
                k.loft(&[([0.0, -0.110, 0.0], [0.400, 0.060], 3.6), ([0.0, -0.190, 0.0], [0.430, 0.150], 3.0), ([0.0, -0.330, 0.0], [0.455, 0.215], 3.2), ([0.0, -0.455, 0.0], [0.440, 0.205], 3.6), ([0.0, -0.480, 0.0], [0.400, 0.170], 3.6)], [0.0, -1.0, 0.0], 14, m);
                k.cube([0.0, -0.107, 0.022], [0.400, 0.028, 0.022], brass);
                for x in [-0.19f32, 0.19] { for z in [-0.075f32, 0.075] { k.lathe([x, -0.480, z], [0.0, -1.0, 0.0], &[[0.012, 0.0], [0.012, 0.010], [0.004, 0.014]], 6, brass); } }
            });
            k.on(b, |k| { k.part("bag.b.jaw", [0.0, -0.118, 0.008], |k| { k.cube([0.0, 0.011, -0.030], [0.400, 0.028, 0.022], brass); k.loft(&[([0.0, 0.0, -0.030], [0.392, 0.026], 3.6), ([0.0, -0.060, -0.052], [0.400, 0.030], 3.2)], [0.0, -1.0, 0.0], 8, m.lit(0.9)); k.lathe([0.0, 0.030, -0.030], [0.0, 1.0, 0.0], &[[0.012, 0.0], [0.014, 0.008], [0.006, 0.018]], 6, brass); }); });
            if lining { k.on(b, |k| { k.part("bag.b.lining", [0.0, -0.115, -0.006], |k| { k.loft(&[([0.0, -0.01, 0.0], [0.370, 0.044], 3.4), ([0.0, 0.10, 0.0], [0.410, 0.120], 2.8), ([0.0, 0.240, 0.010], [0.390, 0.135], 2.6), ([0.0, 0.320, 0.016], [0.28, 0.060], 2.2)], [0.0, 1.0, 0.0], 10, lined); }); }); }
        }
        _ => {
            // a suitcase, of cardboard; it has been to the sea once
            let m = [cloth(CARD), S::HIDE.lit(0.95), cloth([0x14202A, 0x1F303E, 0x2D4454, 0x3F5B6C, 0x557585, 0x7393A1])][v];
            let half = |k: &mut Bench, z: f32, m: Stuff| { k.cube([0.0, -0.240, z], [0.500, 0.360, 0.074], m); for (x, y) in [(-0.232f32, -0.078f32), (0.232, -0.078), (-0.232, -0.402), (0.232, -0.402)] { k.cube([x, y, z], [0.050, 0.050, 0.082], S::HIDE.lit(0.5)); } };
            let b = k.part(name, kept, |k| {
                half(k, 0.040, m);
                k.gut(&[(Vec3::new(-0.065, -0.060, 0.030), 0.008), (Vec3::new(-0.052, -0.010, 0.010), 0.010), (Vec3::new(0.0, 0.0, 0.0), 0.012), (Vec3::new(0.052, -0.010, 0.010), 0.010), (Vec3::new(0.065, -0.060, 0.030), 0.008)], 5, S::HIDE.lit(0.6));
                for x in [-0.15f32, 0.15] { k.cube([x, -0.056, 0.012], [0.036, 0.014, 0.040], brass); }
                k.cube([0.0, -0.240, 0.0015], [0.470, 0.330, 0.004], lined);
            });
            k.on(b, |k| { k.part("bag.c.lid", [0.0, -0.418, 0.0], |k| k.moved([0.0, 0.418, 0.0], |k| { half(k, -0.040, m); k.cube([0.0, -0.240, -0.0015], [0.470, 0.330, 0.004], lined); k.cube([-0.11, -0.20, -0.079], [0.10, 0.075, 0.006], S::SHELL.lit(0.85)); k.cube([0.10, -0.30, -0.079], [0.075, 0.075, 0.006], S::ENAMEL_RED); })); });
            if lining { k.on(b, |k| { k.part("bag.c.lining", [0.0, -0.240, 0.004], |k| { k.loft(&[([0.0, 0.0, 0.0], [0.42, 0.28], 3.0), ([0.0, 0.0, -0.05], [0.36, 0.22], 2.4), ([0.02, -0.02, -0.10], [0.16, 0.10], 2.0)], [0.0, 0.0, -1.0], 10, lined); }); }); }
        }
    }
}

// ------------------------------------------------------------------------------------------------ what he does by himself

/// How his body is held, whoever moves him: the spine comes up into it, wherever that is.
pub fn stands_on_it(rig: &Rig, p: &mut Pose) {
    let (him, spine) = (rig.bone("him"), rig.arm("spine"));
    let at = Spot::On(him, Vec3::new(0.0, -0.05, 0.05));
    let way = Way::With(him, Vec3::new(0.0, 1.0, 0.10));
    p.reach[spine] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: 180.0, open: 0.0, shake: Vec3::ZERO });
}

/// How a glove hangs when nobody has told it anything: where its wrist is and how it stands, measured from what carries it (its car, or himself), as long as the rail and he stand as they
/// were made. His own two lie one over the other before his belt, as he was taught.
pub fn rests(a: usize) -> (Vec3, Quat) {
    match a {
        6 => (Vec3::new(0.150, 0.080, -0.360), hands::stands(Vec3::new(-0.94, -0.30, -0.10), Vec3::new(-0.12, 0.05, 1.0))),
        7 => (Vec3::new(-0.150, 0.045, -0.315), hands::stands(Vec3::new(0.94, -0.30, -0.10), Vec3::new(0.12, 0.05, 1.0))),
        _ => hangs((6 - a as i32) % 6),
    }
}
/// And those on the rail, by the place they have got to: 0 at the grating, 1 at the side, 2 over the belt, 3, 4 at the other side, 5. None of them hangs before whoever stands in the
/// middle, and none where somebody is wheeled past.
pub fn hangs(place: i32) -> (Vec3, Quat) {
    let (x, y, z) = [(0.50f32, -1.48f32, -1.50f32), (0.48, -1.46, -1.56), (0.10, -1.54, -1.60), (-0.10, -1.54, -1.60), (-0.48, -1.46, -1.56), (-0.50, -1.54, -1.50)][place.rem_euclid(6) as usize];
    (Vec3::new(x, y, z), hands::stands(Vec3::new(x * 0.2, -1.0, -0.06), Vec3::new(-x * 0.8, 0.0, 1.0)))
}
/// The same as something to reach for: on which part, where, which way, and how far turned (`Rig::shortest`).
pub fn rest_of(rig: &Rig, a: usize) -> (Spot, Way, f32) {
    let on = if a < 6 { rig.bone(CAR[a]) } else { rig.bone("him") };
    let turn = if a < 6 { Quat::from_rotation_y(STANDS[a].to_radians()) } else { Quat::IDENTITY };
    let (at, q) = rests(a);
    let l3 = rig.arms[rig.arm(ARM[a])].l3;
    let (_, roll) = hands::aim(turn * q);
    (Spot::On(on, at + q * (Vec3::NEG_Y * l3)), Way::With(on, q * Vec3::NEG_Y), roll)
}

fn habit(rig: &Rig, s: &Spec, p: &mut Pose, n: &Now) {
    let seed = n.seed as u64;
    let c = n.clock;
    plate::habit(rig, p, n);
    idle::knows(rig, p, n, [[-1.9, 0.7, -2.3], [1.9, 2.2, -1.5]]);
    for b in BAG { p.grow[rig.bone(b) as usize] = Vec3::splat(GONE); }
    for b in LINING.into_iter().chain(["brush", "tag"]) { p.grow[rig.bone(b) as usize] = Vec3::splat(GONE); }
    for a in 0..8 {
        let (at, way, roll) = rest_of(rig, a);
        let i = rig.arm(ARM[a]);
        for f in 0..5 { let [q, r] = hands::finger(ARM[a], f); p.turn(rig.bone(&q), Vec3::X, hands::REST[f][0]); p.turn(rig.bone(&r), Vec3::X, hands::REST[f][1]); }
        p.reach[i] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll, open: 0.0, shake: Vec3::ZERO });
    }
    p.turn(rig.bone("weight"), Vec3::Z, -135.0 + 1.5 * stir(c * 0.8, seed ^ 17));
    // ---- what he is about, if nobody asks anything of him; and what he does when somebody has come
    super::porter_idle::plays(rig, s, p, n, "porter", super::porter_score::ACT, &|q, i| super::porter_score::act(q, rig, i), &|q| super::porter_score::notice(q, rig));
    // ---- and what never stops
    let him = rig.bone("him");
    p.turn(him, Vec3::X, 1.4 * stir(c * 0.21, seed ^ 11));
    p.turn(him, Vec3::Z, 1.6 * stir(c * 0.17, seed ^ 12));
    p.turn(rig.bone("cap"), Vec3::X, 3.0 * stir(c * 0.4, seed ^ 13));
    // he breathes in when he is about to say something, and he is nearly always about to
    let b = 0.5 + 0.5 * (c * 1.3).sin();
    for l in ["lung.l", "lung.r"] { p.grow[rig.bone(l) as usize].y *= 0.72 + 0.36 * b; }
    p.turn(rig.bone("beat"), Vec3::Z, 70.0 * (c * TAU * 1.25).sin());
    p.turn(rig.bone("lantern"), Vec3::X, 2.0 * stir(c * 0.3, seed ^ 14));
    p.turn(rig.bone("lantern"), Vec3::Z, 2.0 * stir(c * 0.27, seed ^ 15));
    p.lamp[0] *= 0.94 + 0.06 * stir(c * 2.2, seed ^ 18);
    p.turn(rig.bone("balance"), Vec3::Z, 1.6 * stir(c * 0.35, seed ^ 16));
    stands_on_it(rig, p);
}
