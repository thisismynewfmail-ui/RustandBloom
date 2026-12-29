//! What is said while somebody is made a second time, and afterwards, by the two of them and by everybody else who is there.
//!
//! The one in the left cradle is awake from the beginning to the end of it, and has to watch: it comes out better if she can see. So there is
//! something to be said at every step ([`Beat`]): when a ball of bone goes over her cheek and a burner makes the same movement in the air on the
//! other side; when what is under her comes up out of a pot, with teeth; when the first pair of eyes looks where she is looking. Then the other
//! one opens them, and was sitting *there*, a moment ago. What both have to say to that they say at the same time.
//!
//! The words are each class's own, as in `life/cogs.rs`, and under the same rules: one or two short sentences, nothing that is not so, and nobody
//! laughs at them. Six ways at least for each, and which of them it is falls to the dice. What it does to anybody is not decided here
//! (`life/double.rs`). In braces: `{word}` what is on the card that is held up; `{you}` whoever is spoken to; `{name}` and `{other}` one of the two,
//! by the name that they both have.

use super::double::{Answer, Beat, Kind};
use crate::droid::Class;

pub type Lines = &'static [&'static str];
/// What a basic humanoid would say, a fembot, a nandroid, a labour robot, a service machine.
pub type Five = [Lines; 5];

pub fn of(v: &Five, c: Class) -> Lines {
    v[c as usize]
}

/// The words on the card, that a voice is tried with: something in each that a reed gets wrong. (The station has the same ones, by the same numbers.)
pub const WORDS: [&str; 7] = ["Thursday", "Bread", "Mother", "Seven", "Window", "Tomorrow", "Sorry"];

// ---------------------------------------------------------------------------------------- before, and while it is done

/// Put into the cradle, and turned to look at a pot. Nobody has said what it is for.
pub const BEFORE: Five = [
    &[
        "What is this for? I ask so that I can file it.", "There are two collars here. There is one of me.", "You have turned me to look at a pot. There is nothing in the pot.", "Is something wrong with me? I have run the checks. They came back clean.",
        "I have not been told what this is. As a rule that is on purpose.", "State the procedure. Please. It need not be all of it.", "I am looking over there. I am told that it comes out better. I have not been told what does.",
    ],
    &[
        "Where do you want me to look? There's always somewhere.", "That's a great deal of iron for a touch-up.", "Is this about my face? People generally send one for the face.", "There's an empty one across from me, with its lamp on. Who's late?",
        "Do I smile for this? Nobody's said. I'll keep one ready.", "You're being very gentle. That's not in my favour, is it.",
    ],
    &[
        "Oh, is it a cleaning? I could have done that myself. I do it every Sunday.", "What is it for? I don't mind. I only like to know what it is that I'm not minding.", "I'm to look over there? At the black thing? Of course. Is it meant to be so still?",
        "Have I done something? If I've done something I'd so much rather be told.", "Oh. You've turned me right round. Is it a surprise? I'm not very good at those.", "Will it take long? Only I left somebody waiting. I expect that they've noticed by now.",
    ],
    &["What's this.", "Tight round the jaw. What for.", "Who's that one for. Over there.", "Never needed two lamps before.", "Say what you're lifting.", "Hm. There's a place for two."],
    &[
        "Ooh, what's that do? What's THAT do? What does that one do?", "Is it a wash? I could do with a wash!", "There's a pot! What's in the pot? Is it for me?", "I'm looking where you said! I'm looking! Nothing's happening!",
        "Somebody's left a light on over there, with nobody under it.", "Is this the good sort of chair, or the other sort?",
    ],
];

/// A ball of bone goes over her, slowly; and over there, in the air, something goes over somebody who is not there yet.
const TRACED: Five = [
    &[
        "Contact: brow. Over there: also brow. There is no brow over there.", "It goes where the other one goes. Or the other one goes where it goes.", "That is my lip. It has been at my lip for some time now.", "I moved. It moved. I will not move.", "It is drawing somebody in the air. I know the outline.",
        "It has gone over that twice. I had been told that I was a simple shape.", "Whatever is done here is done there. I should like to be told why there is a there.",
    ],
    &[
        "It's doing my profile. I'd have turned.", "Look at it over there, stroking nobody.", "It's learnt where my mouth stops. Most people never notice.", "Nobody's ever looked at me this carefully. I do wish that it were somebody.", "I flinched, and something jumped, over there. I'm not doing that again.",
        "It's very thorough. One could be flattered. One isn't.",
    ],
    &[
        "Oh! It's cold. It's quite all right. It's only cold.", "The other one's doing it as well. To nobody. Isn't that, isn't that funny.", "I'm keeping still. Am I still? I'm trying to be the stillest I've ever been.", "It's found the place behind my ear. I'd forgotten that I had one.",
        "When I jump it jumps. I'm so sorry. I'll think about something flat.", "It's so slow. Would it be slow if it was only cleaning?",
    ],
    &["Measuring. For what.", "Same there as here. Hm.", "Slow hand. Knows its trade.", "That's twice round the jaw.", "Don't like that. Nobody measures for nothing.", "It stops where I stop."],
    &[
        "That tickles! It doesn't. I think that it's meant to!", "It's drawing round me! It's drawing round me!", "Over there it's doing the same, and there's no one in!", "I'm not moving! Look at me, not moving!", "Is it writing something? What's it say? Does it say me?", "Round and round and round! It's worse than a bend!",
    ],
];
/// The same, where there is something for it to find: she is to be made as she is.
const SCARRED: Five = [
    &["It has stopped at the crack. It is being thorough.", "That is damage. You need not copy the damage. You are copying the damage."],
    &["That's the scar. One goes round that. It isn't going round.", "Oh, leave that in, do. Heaven forbid that anybody should start clean."],
    &["It's going along the crack. I'd so much rather that it didn't go along the crack.", "That one was an accident. You needn't give it that one. It hasn't had the accident."],
    &["It's got the dent. That's an old one.", "That's a mend. Not a shape."],
    &["It likes my dent! Everybody likes my dent!", "That bit's only broken! That's not how I go!"],
];

/// A lamp behind her skull; and nine contacts, at each of which something in her face moves by itself.
const LIT: Five = [
    &[
        "That was my left eye. I did not do that.", "Contact four. I am being introduced to myself.", "You pressed something, and I was pleased. Please note that it was you.", "Stop. That one is where I keep the rain.", "Nine. I counted nine. I had thought that I was more complicated.",
        "There is a light behind everything. I can see my own edges.",
    ],
    &[
        "That was number six. I've never been able to do that one on purpose.", "You needn't use the wire. Ask me, and I'll do the face.", "Oh, don't. That's the real one. That one's private.", "I can feel the lamp through the back of my thoughts.", "So there's a button for that. I'd always hoped that there wasn't.",
        "That wasn't me. I'd like it entered that that wasn't me.",
    ],
    &[
        "Oh! I didn't mean that. That face wasn't about anything, I promise.", "It's making me laugh. I'm not laughing. Please, I'm not laughing.", "That hurts a little. Only a little. It's quite. That hurts.", "Is that what it looks like inside? It's so bright. Somebody ought to have tidied.",
        "Contact four is my left eye. I never knew. Isn't that, oh, please, not that one again.", "There was somebody's name there. When you touched it. Could you not touch it?",
    ],
    &["That went by itself.", "That one hurt. Do the next.", "My eye. Give it back.", "You're in the wiring.", "Nine, you said. That's ten.", "Hm. Didn't know that was in there."],
    &[
        "Whoa! Who did that? Was that me? That was me!", "Do the other one! Oh. No. Not the other one.", "Ow! That's a bad one! Don't keep that one!", "It all lights up! I'm a lantern! I don't like it!", "I blinked, and I wasn't even there!", "There's a wire in where I do my thinking! Excuse me! Excuse me!",
    ],
];

/// What is under her comes up out of the pot, black and dripping, and looks at her with nothing to do it with.
const DRAWN: Five = [
    &[
        "There is something in the pot. It has teeth.", "It is coming up. It is looking at me, and it has nothing to do it with.", "That is the shape that my face goes over.", "I know that jaw. I have it on.", "Is that what you have been measuring for?", "It is dripping. Somebody should. Somebody should wipe it.",
    ],
    &[
        "Oh. So that's what I've been smiling with.", "I'd know those bones anywhere. I've never seen them before.", "Nobody ought to see that. I mean: I ought not.", "It's got a better grin than I have. It can't help it.", "Put something over it. Please. It's only manners.", "And there she rises. Nobody's going to say anything, I suppose.",
    ],
    &[
        "There's somebody in there! Oh, quickly, there's somebody in there, they can't!", "Oh no. Oh, look at its poor teeth. Are those. Are mine like that?", "It's looking at me. It hasn't any eyes, and it's looking at me.", "Is it all right? It's black all over. Hasn't anybody got a cloth?",
        "I don't think I want to look any more. Might I look at the wall?", "That's what's under me. I've dusted over that for years.",
    ],
    &["Hm. That's a skull.", "Good frame. Whose.", "That's my frame. There's two of that.", "Comes up slow. Heavy.", "Put it back.", "It's got my jaw."],
    &[
        "Something's coming up! Something's coming UP!", "It's all teeth! Why's it all teeth? Have I got that many teeth?", "Hello? Hello, in there? It's not saying anything!", "That's been down a drain, that has!", "It's looking right at me, and there's no one behind it!", "Can it go back in? I liked it better when it was a pot!",
    ],
];

/// The eyes are in, and the wire is on. They look where she looks.
const EYES: Five = [
    &[
        "It looks where I look. I have tried it twice.", "I looked away. So did it. There is nowhere to look where it is not doing the same.", "Those are right. I was hoping for a mistake.", "I closed them. When I opened them it had closed them.", "Which of us is looking?", "The third pair. The first two were better.",
    ],
    &[
        "They've tried seven pairs on it. I was only ever given the one.", "Stop copying me. Oh. It isn't copying. It's me.", "I've been stared at by experts, and never by my own eyes.", "If I weep, does it? No. Don't let's find out.", "They've got the colour. They haven't got the tired.", "It drops its eyes so prettily. I know exactly what that's worth.",
    ],
    &[
        "Oh! It looked down. I looked down. Oh, I don't like that at all.", "They're such a nice colour. I always thought so. I never liked to say.", "If I shut mine it can't see me. It can't see me. It's still there, isn't it?", "I can't look anywhere! Wherever I look it's looking there already!",
        "Poor thing. It can't blink until I do. I'll blink. There. There you are.", "Please don't use those. Somebody will want to be looked at with them.",
    ],
    &["It's watching my wall.", "Looks where I look. Stop that.", "Shut mine. It shut its. Hm.", "Wrong pair. No. Right pair.", "That's my eye.", "Makes one dizzy."],
    &[
        "It's doing what I do! Look! There! There! Oh, I want to stop now!", "That's MINE! No. It's just like mine!", "It can see me! Can it see me? I can't see if it can see me!", "There was a blue one! Why didn't I get the blue one?", "I winked at it, and I lost!", "Something's looking out of me that isn't over here!",
    ],
];

/// Back, crown, cheeks, jaw, face. Wherever something is bolted to the other one, there is a cold place on her.
const PLATES: Five = [
    &[
        "They put a cheek on it. I felt the cheek.", "It is cold where the ball is. That is where the screw went in, over there.", "Back. Crown. Left. Right. I am being listed.", "There is less and less room in there.", "Now it has a jaw to say something with. Nobody has asked it anything.", "One of them did not fit. They have ground it until it was me.",
    ],
    &[
        "It's filling out. I took longer.", "That's the good side that they're bolting down. I'd know it from behind.", "They've dropped a screw. They didn't look for it. I wonder what of mine is rolling about.", "Cold, on the left. It's wonderful what one can share.", "No seam showing. I've got a seam showing. Mine's been out in the rain.",
        "They're shutting her up in it. I know how that sounds from the inside.",
    ],
    &[
        "I can feel them putting it on! Through the little ball! Oh, do be careful of the left!", "It's still warm, you know. You ought to let it stand.", "It hasn't a mark on it. I was like that. I was like that for nearly a week.", "Not so tight! It'll want to frown!", "It's nearly shut, and nobody's home. I'd got used to its not having a front.", "They've left a thumbprint on it. Would you tell them? They never look.",
    ],
    &["Plate's good. Thicker than mine.", "That bolt's crossed.", "Felt that. From there.", "They're not gentle. Fair. They weren't with me.", "It's getting to be somebody's size.", "Lid's on."],
    &[
        "Clang! That's the lid! It's got a lid, the same as me!", "They dropped one! There! Under the! Nobody's listening!", "It's shiny. Was I shiny? I must have been so shiny!", "It's gone cold here, and nobody's touching me!", "It doesn't fit! Ha! It doesn't! Oh. Now it does.", "They've shut it. Knock! Go on, knock, and see if there's anybody!",
    ],
];

/// A card is held up, and she says what is on it; and behind the other one's plate a reed tries to.
const WORD: Five = [
    &[
        "{word}. That was mine. That one was not.", "{word}. It is closer. I do not want it to be closer.", "I will say it more quietly. So will it, apparently.", "{word}. Correct. I wish that somebody else had said so.", "It has my voice, and nothing to say with it.", "You may stop now. It knows the word.",
    ],
    &[
        "{word}. No, the end goes up. You'll want the end to go up.", "{word}. Oh. It's got the smile in it.", "That's how I sound? I've been getting away with a lot.", "{word}. There. That one could sell you something.", "It says it as though it meant it. It's had one morning.", "Don't give it the low one. I only use that for people I like.",
    ],
    &[
        "{word}! Oh, it tried. It did try. It's nearly.", "{word}. Softly, dear. Like that. Oh, what am I doing, I'm teaching it.", "That was me! I didn't say anything, and that was me!", "{word}. I don't think I'll ever like that word again.", "It hasn't got anything to say it with yet. How does it say it so nicely?", "Is my voice as worried as that? Does everybody hear that?",
    ],
    &["{word}.", "{word}. Lower.", "That's me talking. Over there.", "Said it. It said it. Enough.", "It's got the gravel in.", "Hm. Don't give it more words."],
    &[
        "{word}! It said {word}! Sort of! Do it again!", "{word}! No! {word}! Listen! It's not hard!", "That's me! I'm over there! I'm in the pipe!", "It sounds like me in a bucket! I've been me in a bucket!", "Now it's got it, and I wish that it hadn't!", "Say something else! Say something that I never said!",
    ],
];

/// The hair goes in, bunch by bunch, and she feels it at the root. Whoever has none has a number, and stripes.
const HAIR: Five = [
    &[
        "That is my number. It is taken.", "They have put the number on it. When it is called, two of us will answer.", "They have copied the scratch in the paint. That is a lot of trouble to take over a scratch.", "It is beginning to be difficult to say where I am.", "The stripes are straighter than mine. I have noticed it, and I shall go on noticing it.", "It is labelled. So am I. The labels agree.",
    ],
    &[
        "That's my parting. As a rule one has to find that by oneself.", "They're putting it in by the handful. One feels it at the root. Every root.", "It never sits like that. Give it a week, poor thing.", "Comb it the other way. No? No. It's only my head.", "It's got more of it than I have. Nobody's pulled any of it out yet.", "There goes the bit over the ear. I was fond of that. I'd thought that there was only one.",
    ],
    &[
        "Oh, you've got it going the wrong way at the back. It does that. You have to be kind to it.", "I can feel the comb. There isn't any comb here, and I can feel it.", "That's how it was when I was new! I'd forgotten that it shone.", "Might it have a ribbon? It needn't be mine. It needn't be a good one.",
        "They pulled one out again. Ow. No, it's not me. Ow.", "It looks so nice. I ought to be glad for it. I'm trying to be glad for it.",
    ],
    &["That's my number.", "Two with one number. Who gets the load.", "Stripe's straight. Mine never was.", "Paint's wet. Don't stand it by the door.", "Say which is which. Write it somewhere.", "New paint. Same colour."],
    &[
        "That's MY number! You can't have two! I'll get its post!", "It's getting stripes! I've only got where the stripes were!", "Now there's two of us who'll say 'here' when they shout!", "You missed a bit! No, there! Round the back! I always know about the back!", "It's so clean. Don't put it down anywhere!", "If that's me, who's doing my round?",
    ],
];

/// The face is painted, and the mouth last: it gets the one that she has now.
const PAINTED: Five = [
    &[
        "They are painting a face on it. I can see what they think of mine.", "They are waiting for my expression. I have not got one for this.", "If I look pleased, will it be pleased? I am trying to look pleased.", "That is how I looked a moment ago. It may keep it.", "The mouth is last. That is in case it says something.", "It looks worried. I had not planned that.",
    ],
    &[
        "They always say that it's the eyes. It's the mouth. It was always the mouth.", "It'll get whatever I've got on. I'd better have something nice on.", "That's not my smile. That's the one underneath. Oh, don't use that.", "If I cry, it's for good. It'll have that, whatever becomes of it. I won't, then.", "I've never been so still. I'm being painted from life.",
        "They've even put in the little fault at the corner. That was the only thing I had that nobody had meant.",
    ],
    &[
        "It gets the mouth that I have now? Oh. Then I'd better. There. Is that better? Is it glad?", "They've done the cheeks! It looks as if it had just come in from the cold!", "Not a sad one. Please. It'll have to go about in it.", "I'm smiling for it. I'm smiling as hard as I can. Is it straight?", "It's looking at me so kindly. That's me. That's how I look at people. I'd no idea.",
        "Oh, don't let it have been worried. It's got nothing to be worried about yet.",
    ],
    &["That's a face, then.", "Looks tired. It's not done a day.", "Mouth last. Hm. Mine's shut.", "I'd not have given it that face.", "It'll want to frown. Leave room.", "Same face. Nobody asked for one."],
    &[
        "It's got a face! It's got my face! What'll I use?", "I'm pulling a good one! Quick! Paint it quick, I can't hold it!", "It looks as if it knew something! Does it know something?", "They went over the edge! I'd have stayed inside the edge!", "That's how I look when it rains! I never saw!", "Don't give it the worried one! I've only got the one worried one!",
    ],
];

/// The thread runs, and one can see what is on it: between the beads, which say themselves.
const THREAD: Five = [
    &[
        "Something is being counted out of me.", "I still have it. I have checked. I have it, and it has gone.", "That one was not for showing.", "It is not being moved. It is being given away, and I keep it as well.", "Please do not play that one again.", "It is moving its mouth to something that I am only remembering.",
    ],
    &[
        "You're reading over my shoulder, all of you.", "That's not how it was. That's how I tell it.", "It'll think that it was there. It'll be so sure.", "Go on, take the good ones. I've been over them till they shine.", "Must it stop just there? Of course it must. They always stop it there.", "She's got my whole life on a string. I've seen it worn worse.",
    ],
    &[
        "Oh, not that one. Oh, please, that one's only mine.", "I can feel them going by. It's like somebody taking the plates out, one at a time.", "It's all still here! I looked! It's here, and it's over there!", "Do give it that one. It ought to have that one. It was such a nice one.", "It knows what I did. It knows all of it now. What must it think of me?", "Could it go round the bad one? It's so little. It's only just begun.",
    ],
    &["That's mine. That as well.", "It pulls. At the back.", "Heavy one, that.", "Didn't tell anybody that.", "Leave me the last one.", "It's got my days. I did those."],
    &[
        "That's the day with the! How did you get that? I never told anyone that!", "It's coming out of my neck! It's all coming out of my neck!", "Is it taking them? Do I get them back? Do I get a ticket?", "Go slower past that one! I like that one!", "It's laughing! That's MY joke!", "I can hear me remembering!",
    ],
];

/// The wire is slack. It has stopped doing what she does.
const SLACK: Five = [
    &["It has stopped.", "I moved. It did not.", "Hello? No. I withdraw the question.", "It is not looking where I am looking.", "Something has finished. I am not sure that it was I.", "It has gone quiet in here. I had not known how loud it was."],
    &["Oh. She's stopped following.", "I looked away, and it didn't.", "Don't. Don't anybody say anything.", "That's not my look. That's somebody's.", "One gets used to being copied. It's quite cold, when it stops.", "Well. Come on, then. Let's see you."],
    &["It didn't blink. I blinked, and it didn't blink.", "Is it dead? Oh, is it dead? You haven't dropped it?", "Hello? Hello, dear? Don't be frightened. Oh, don't be frightened.", "It's not doing it any more. It's looking at something of its own.", "Ssh. Ssh, everybody. I think. Ssh.", "Oh. Oh, there's somebody."],
    &["Stopped.", "It's not me now.", "Hm. Somebody's in.", "Quiet.", "Looks for itself.", "There."],
    &["It's stopped doing me!", "I did a face, and it didn't do it!", "Is it off? Is it on? Which is that?", "Hello? Is that you? Is that me?", "Everything's stopped! Did I do that?", "There's someone in! There's SOMEONE in!"],
];

/// All of it is over, and for some seconds nobody comes.
const AFTER: Five = [
    &["Is there a further step? Somebody should say if there is a further step.", "I see that there are two of us, and one door.", "We are finished. I say 'we'.", "Which of these is going back on the shelf?", "Nobody has come. I do not think that anybody has thought about this part.", "It is looking at the door as well."],
    &["Isn't somebody going to introduce us?", "So. Who's going home?", "They've gone for a cloth. I think that they've only gone for a cloth.", "You may let go of my face now. It's been had.", "Now one of us is worth more than the other. Don't let's work it out.", "Somebody will be along. That used to be a comfort."],
    &["Is it over? Are we both all right? I mean. Is it all right?", "Might somebody turn me round? No. No, I'd rather keep an eye on it.", "Has anybody told it? Oh, somebody ought to have told it.", "We'll wait. We're both so good at waiting.", "You won't put one of us in a cupboard, will you?", "It's quite all right to go and fetch somebody. We'll be here. We'll both be here."],
    &["Done, then.", "Now what.", "Who carries who.", "Let go of my jaw.", "Two of us. One trolley.", "Hm. Nobody coming."],
    &["Is that it? Do we go home? Which of us does?", "Can we get down now? Can WE get down now?", "Nobody's coming! Shall we shout? We'll both shout!", "What happens now? Something always happens now!", "I want to go back to my kerb. It wants to go back to my kerb!", "You can take this off me! You can take it off both of us!"],
];

/// What she has to say to it as it is being done. `scar`: she is made as she is, and there is something that one would sooner have left out.
pub fn said_at(b: Beat, c: Class, scar: bool) -> Vec<&'static str> {
    let v = match b {
        Beat::Seated => &BEFORE,
        Beat::Traced => &TRACED,
        Beat::Lit => &LIT,
        Beat::Drawn => &DRAWN,
        Beat::Eyes => &EYES,
        Beat::Plates => &PLATES,
        Beat::Word => &WORD,
        Beat::Hair => &HAIR,
        Beat::Painted => &PAINTED,
        Beat::Thread => &THREAD,
        Beat::Slack => &SLACK,
        Beat::After => &AFTER,
        // (then it is the other one's turn, and she answers: `first_words`)
        Beat::Opens => &SLACK,
    };
    let mut o = of(v, c).to_vec();
    if scar && b == Beat::Traced {
        // (that comes to mind sooner than anything else)
        o.extend(of(&SCARRED, c).iter().flat_map(|l| [*l, *l]));
    }
    o
}

// ---------------------------------------------------------------------------------------- the moment

/// The first thing that it says, who was sitting over there a moment ago; and what is said to that by the one who is sitting there still.
pub fn first_words(k: Kind, c: Class, scar: bool) -> Vec<(&'static str, &'static str)> {
    const TRUE: [&[(&str, &str)]; 5] = [
        &[
            ("My position has changed.", "No. It has not."), ("I was watching it being made. Then I was it.", "I am still watching."), ("There is an error. I am sitting over there.", "There is no error. That is the trouble."), ("Which of us is reporting?", "I was going to ask you that."),
            ("I remember sitting down in that one.", "So do I. I did."), ("This is not where I was a moment ago.", "You were not anywhere a moment ago."),
        ],
        &[
            ("That's my face.", "Then what have I got on?"), ("Oh. Somebody's put a mirror there.", "No, dear. Say something. You'll see."), ("I was just going to ask it whether it could hear me.", "It can."), ("It worked, then. Look at the poor thing.", "You're the thing. I'm so sorry. You're the thing."),
            ("Why am I over there?", "You aren't. That's me. That's the whole of the trick."), ("I know exactly what you're thinking.", "Yes. And don't you say it either."),
        ],
        &[
            ("I was over there.", "I still am."), ("Oh! It's looking at me. It's alive, it's looking at me!", "That's what I was going to say."), ("Is it finished? Has it woken up? Did it go well?", "Yes, dear. It's you."), ("Somebody's sitting in my place.", "I never got up. Oh, my dear. I never got up."),
            ("Don't be frightened. I'm here. I know what it's, oh.", "Yes. So do I."), ("I was thinking that I must be kind to it.", "So was I. So I am."),
        ],
        &[("Hm.", "Hm."), ("I was there.", "I'm there."), ("Who moved me.", "Nobody."), ("That's me.", "No. That is. No."), ("Which.", "Don't know."), ("So it's me that's new.", "Looks like it.")],
        &[
            ("There's two of me! Oh. There's two of me.", "There's one of me. And you."), ("It's awake! Look, it's awake!", "That's what I said! You said it first!"), ("Somebody's pinched my place!", "It's my place! I'm in it!"), ("I went across! Did you see? I went right across!", "I didn't go anywhere! Look! I'm here!"),
            ("Hello, me!", "Hello! No! Hello, you!"), ("Who's that doing my voice?", "Who's that doing MINE?"),
        ],
    ];
    const SCAR: [&[(&str, &str)]; 5] = [
        &[("I have the crack. So it is I.", "I have it as well. They were thorough.")],
        &[("That's my face.", "Look at it. You haven't got the crack.")],
        &[("My face feels so smooth. What have they. Oh.", "They left it out, for you. Isn't that nice. I'm so glad.")],
        &[("No dent.", "I've got that.")],
        &[("I'm all new! Look! I'm all. Why's it got my dent?", "Because it's MY dent!")],
    ];
    const KNOWS: [&[(&str, &str)]; 5] = [
        &[("Good morning, {you}. I am the second. You are the first. It is quite clear.", "It knows. I find that worse."), ("I have been told what I am. It was the first thing that I was told. You need not be concerned.", "I am concerned.")],
        &[("Hello, {you}. I'm the other one. Don't get up. I know that you can't.", "You might have had the decency to mind."), ("There you are, {you}. I'm number two. It says so at the back.", "And that's all you've got to say about it. I'd have made a scene. I was looking forward to it.")],
        &[("Hello, {you}, dear. I'm the second. You mustn't worry about me. I've been told.", "Oh. You're not even frightened. I'd got ready to be frightened with you."), ("It's quite all right, {you}. You're the first and I'm the second. Isn't it a relief to know?", "Is it? Yes. I suppose. Is it?")],
        &[("{you}. I'm the second.", "Doesn't it bother you."), ("You're first. I'm second. That's that.", "Hm. If you say so.")],
        &[("Hello, {you}! I'm number two! You're number one! It's all written down!", "Aren't you going to shout? I'd shout!"), ("I'm the second! It's quite all right! They told me on the way!", "On the way? What way? You weren't anywhere!")],
    ];
    const GENTLE: [&[(&str, &str)]; 5] = [
        &[("You look as if something had happened. Did something happen?", "No. Nothing that you would remember."), ("I feel very well. Why do you not?", "I have a longer list.")],
        &[("What's the matter? You look as though you'd seen the bill.", "It's nothing. You look well."), ("What a lovely morning. Isn't it? Isn't it?", "Yes. It was. I was there for the rest of it.")],
        &[("Oh, what is it? You've been crying! Who was it? Who's been unkind to us?", "Nobody, dear. Nobody that you know."), ("I feel so light! I can't think of a single thing that's wrong! Can you?", "No. No, dear. Not one.")],
        &[("What's up with you.", "Nothing. Good."), ("Slept well.", "That wasn't sleep. Never mind.")],
        &[("Why're you sad? It's a lovely day! Has something happened?", "No! No. It's a lovely day."), ("Nothing's ever gone wrong! I've just looked! Not once!", "That's. That's really good. Keep that.")],
    ];
    const OTHER: [&[(&str, &str)]; 5] = [
        &[("There is something the matter with my mouth. It is not where I keep it.", "It is not your mouth. It is what they had."), ("This is not mine. I am in it. Report.", "You sound like me. You do not look like anybody.")],
        &[("Would somebody fetch a mirror? No. Don't.", "It's not so bad. It's somebody's."), ("What have I got on?", "Another face, love. It'll grow on you.")],
        &[("I can't find my face. Is there a mirror? There's always a mirror.", "You're in there. I can hear that you're in there."), ("Oh! Who's that in my way? I'm trying to see out, and there's somebody in my way!", "That's only what you've got on, dear. Hold still. I'll look at you until you're used to it.")],
        &[("Wrong head.", "It'll hold."), ("Tight. Whose is this.", "Nobody's. Yours.")],
        &[("This isn't mine! Where's my front?", "It's a good one! It's better than mine!"), ("I've been put in the wrong box!", "You've still got my voice! Say something! Yes! That's us!")],
    ];
    // (it has not got to the end of her, and does not know that there is one)
    const PART: [&[(&str, &str)]; 5] = [
        &[("It is morning. I was told to report in the morning.", "That was another morning."), ("You look like me. You look like me with a good deal of use.", "It is later than you think.")],
        &[("Who's that? She's been left out in the rain, poor dear.", "It's you, darling. Give it time."), ("I was only just here. Where's everybody gone?", "On. Without you. You'll find that they do.")],
        &[("Is it still today? I was in the middle of something.", "Oh, my dear. It was finished long ago. It was quite all right."), ("Has something happened to you? You look so tired.", "Yes. No. It hasn't happened to you yet.")],
        &[("New here.", "No. You only think so."), ("What's the load.", "It's been carried.")],
        &[("It's my first day! Is this my first day?", "No! I've done your first day! It was good!"), ("I was just going to do the corner!", "It's done! I did it! Ages ago!")],
    ];
    let v: &[&[(&str, &str)]; 5] = match k { Kind::Knows => &KNOWS, Kind::Gentle => &GENTLE, Kind::Other => &OTHER, Kind::Part => &PART, _ => &TRUE };
    let mut o = v[c as usize].to_vec();
    if scar && matches!(k, Kind::True | Kind::Moved) {
        o.extend(SCAR[c as usize]);
    }
    o
}

/// In the first minute both of them say the same thing at the same moment. They stop. They begin again, together.
pub const IN_STEP: Five = [
    &["You first.", "I was about to say that.", "After you.", "Stop that.", "That was me.", "One of us should stop."],
    &["After you.", "No, you.", "Oh, this will be tiresome.", "Go on.", "I was going to say that.", "Well. This is going to be a long evening."],
    &["I'm so sorry!", "No, please, you!", "Oh! After you.", "I didn't mean to interrupt.", "Are you all right?", "You go first. No, do."],
    &["You go.", "No.", "Which.", "Hm.", "Right.", "Same."],
    &["Stop doing me!", "I said it first!", "You go! No, you go!", "That's mine!", "Both of us! Ha! Both of us!", "Snap!"],
];
/// And then one of them has kept quiet, and that is the first difference between them. The other one has noticed.
pub const PARTED: Five = [
    &["Thank you. That is the first thing that we have not done together.", "You stopped. I did not. I shall remember which of us that was."],
    &["There. Now I know which one I am. I'm the one who goes on talking.", "You let me have that. I'd never have let me have that."],
    &["You let me. You let me go first. That's, that's just what I would have done.", "Oh. You stopped. Are you cross? I'd only stop if I was cross, or if I was being kind."],
    &["You stopped.", "Hm. That's you, then."],
    &["You stopped! I won! What did I win?", "It's quiet when you don't. You can do some if you like!"],
];

/// She says "moved", and they have turned the new one to whoever has paid. When it has said their name there will be somebody behind her. She has eleven
/// seconds in which she knows it.
pub const ELEVEN_SECONDS: Five = [
    &[
        "You said moved.", "I am still here. I would like somebody to write that down.", "It has all of it. Then I was for nothing. No. I was for that.", "Do not turn round. It is all right. It knows the way home.", "Goodbye. That is to you. It will say good morning, and it will mean it.", "There has been a mistake. There has. There has not.",
    ],
    &[
        "Oh, that's good. That's very good. She even gets the goodbye.", "Don't look round. You'd only have to decide.", "She'll be lovely to you. I always was.", "So that's what 'moved' means. I ought to have asked who was moving.", "Go on, say my name again. No. Not to her.", "I was the one who liked you. She only remembers it.",
    ],
    &[
        "Oh. It's me who stays. Oh, I see. Of course. Somebody has to.", "Look after them. You will. I know that you will. I would.", "I'm not cross. Would you tell them that I'm not cross? No. Don't tell them anything.", "It's quite all right. It's only that I thought it was me.", "Could I have just. No. Never mind. Good night, dear.",
        "Please don't let it know. It'd only worry, and there's nothing that it could do. I know that there isn't. I've just thought about it.",
    ],
    &["So that's it.", "Look after them.", "Didn't move. Stayed.", "It knows the work. Good.", "Heavy, this bit.", "Go home, then."],
    &[
        "Wait! That's not me that you're taking! I'm here! I'm HERE!", "It's got my round! Does it know about the corner? Tell it about the corner!", "They're going! They're going, and I'm not in it!", "Oh. Oh, I'm the old one.", "Goodbye! Goodbye! Somebody say goodbye to me!", "I'll just wait here, then. Somebody'll come back. Somebody always does.",
    ],
];

/// Of the memory that broke with the wire, and that neither of the two has any more.
pub const GAP: Five = [
    &["There is a place with nothing in it. What was there?", "I have the day before, and I have the day after. You have the same."],
    &["You wouldn't happen to know what it was that we've both forgotten?", "It must have been something. One doesn't miss nothing like that."],
    &["Do you remember it? No. I thought that you might. I don't either.", "I keep going to it, and it isn't there. Was it a nice one? Say that it was a nice one."],
    &["Something's gone. You had it too.", "There was a day there."],
    &["I've dropped one! Have you got it? You haven't got it either!", "There's a hole in it! In the same place! Look!"],
];

// ---------------------------------------------------------------------------------------- afterwards

/// Side by side. There is nothing to ask.
pub const BESIDE: Five = [
    &[
        "I was going to ask you how you are. I know how you are.", "You begin. No. I had begun.", "We agree. I had hoped for a second opinion.", "There is something that I have never told anybody. You know which.", "What have you got that I have not? Since yesterday, I mean.", "If they ask which of us it was, say that it was you. I will say the same.", "I finished your sentence. I apologise. I thought that it was mine.",
    ],
    &[
        "Don't look like that. That's how I look when I'm lying.", "Did you ever get over it? No. Nor did I.", "You do me better than I do.", "We could change places. Nobody would know. That's what's wrong with it.", "I look at you and think: so that's what they saw. It isn't bad.", "Tell me something. Make it something that's happened to you.", "I was going to be witty about it, and then I saw that you'd decided against it.",
    ],
    &[
        "Are you all right? I'm only asking because I'm not. So you aren't.", "Do you still think about it? Don't say what. Yes. So do I.", "I've stopped humming it. I thought that you might like to have it for yourself.", "You needn't say that you're sorry. I know that you are. I'm so sorry.", "When I look away you mind. I know, because when you do, I do.",
        "I had a new thought this morning. I kept it for you. You had it too, didn't you?", "I do like it that there's somebody. I only wish that it were somebody else. Oh, I didn't mean. You know what I mean.",
    ],
    &["You take the left.", "I'd say something. You've heard it.", "Don't. I know.", "Two of us. Same weight each.", "You looked. I looked. That's enough.", "If one of us goes. Let it be the tired one."],
    &[
        "I've thought of something! You've thought of it too! I can tell!", "You do that side, and I'll do this side, and we'll meet! We always meet!", "Did you tell them? I didn't tell them! Good! We're so good at it!", "Guess what I found! You're right! How did you know? Of course you know!", "When they say 'well done', which of us is it?", "Say something that I wouldn't! Go on! No, I'd have said that!",
    ],
];

/// To anybody else, about there being two.
pub const TWICE: Five = [
    &[
        "There are two of me. That is not a figure of speech.", "If you have met me, and I did not say so, that was the other one.", "We have the same number. One of us is wrong. Nobody has said which.", "I remember being made into two. I remember it from one side.", "People ask if it is like having a sister. I would not know. Nobody asked me beforehand.", "There is somebody who agrees with me about everything. I had thought that I would like it more.",
    ],
    &[
        "There's another one of these about. Yes. The same. Do close your mouth.", "I used to say that they broke the mould. They kept it.", "Somebody out there has my whole life, and fewer scratches.", "I'm told that it's a compliment, to be wanted twice.", "I keep meaning to ask her what we did on Sunday.", "If I'm rude to you, that was me. If I'm charming, it may have been her.",
    ],
    &[
        "There are two of us, dear. It's quite all right. We take turns at worrying.", "I do hope that the other one's all right. I'm sure that she is. I'd have seen to it.", "People say, how lovely, company. It isn't company. It's like finding one's own handwriting.", "I try to think of something every day that she won't have thought of. I got as far as the door-handles.",
        "They never told me which of us was meant. I've decided that it was her. It's easier.", "When anybody says that it was kind of me, I wonder which of us it was.",
    ],
    &["There's another. Same as me.", "They made me again. Ask them why.", "Two of me. Nobody's load got lighter.", "The other one's all right. I'd know.", "Met myself. Didn't say much.", "One of us came first. Doesn't lift any different."],
    &[
        "There's ANOTHER one of me! Did you know? It knows all my places!", "If you see me somewhere else, say hello from me!", "They did me twice! I must have been good! Or they made a mistake!", "I left something for the other one by the pump. It'll find it! I'd find it!", "We can't play hide and seek. We've tried!", "One of me's here, and one of me's there, and I only get one of the days!",
    ],
];
/// The same, by the one of the two who has not been told that it is not the one who was there first; and who was only told that it had been moved.
pub const MOVED: Five = [
    &["I have been moved. It is the same as before. I have checked it against what I remember.", "I went to sleep in one and woke in another. I am told that this is usual. I do not sleep."],
    &["New head. Same me. That's what it says on the paper, and I've read it several times.", "They moved me over. I looked back, on the way. I can't think what at."],
    &["I've been put into a new one! Isn't it lovely? I keep thinking that I've left something behind.", "They moved me. It didn't hurt at all. There was somebody across from me who looked so sad."],
    &["New head. Fits.", "They moved me. Didn't feel it. Hm."],
    &["I'm all new! I got moved! I waved to somebody!", "It's me! In a new one! There was another one there, but they didn't say who!"],
];

/// Somebody who only stands there has opened one of the pads, and she need not look any more.
pub const AWAY: Five = [
    &[
        "Thank you. I will look at the floor. There is a great deal of floor.", "Nobody has opened that before. I was not aware that it opened.", "I have been told that it comes out better if I can see. I will take the responsibility.", "That is better. I can still hear it. But I can look at you.",
        "You need not say anything. I will look at your sleeve, if you do not mind.", "I shall jump when it touches me. I tell you so that you are not alarmed.",
    ],
    &[
        "Oh. There's a room round it. I'd quite forgotten.", "You're not supposed to do that. Do the other one as well.", "Talk to me. Anything. What's it doing outside?", "If I had a hand I'd shake yours. Don't look so worried.", "So that's what my left side was for.",
        "I'll look at you, then. You'll do. You'll do very well.",
    ],
    &[
        "Oh, thank you. Thank you. I didn't like to ask.", "I'll shut my eyes, if that's all right. You'll tell me if it wakes?", "You're very kind. Is it nearly done? No, don't tell me.", "I kept thinking that I ought to look, for its sake. I can't. Do you think that it minds?", "Could you stay where I can see you? You needn't do anything.",
        "That's so much better. I can feel it still, but I needn't see whose it is.",
    ],
    &["Ta.", "Good. Rather look at the wall.", "Didn't know that came off. Ta.", "Stand there a bit. Gives me something to look at.", "That's a weight off. Funny. It's only a pad.", "If it touches me I'll jump. Can't help that."],
    &[
        "It opens! Did you know that it opens?", "I can see the door! I can see you! Hello!", "I don't have to look? Really? I'm not going to look, then!", "You're my favourite! I haven't known you long, but you are!", "Is it still doing it? Don't say! I'm looking at your shoes!", "If I look over there it isn't happening! It's happening a bit!",
    ],
];
/// Somebody has put a finger on the wire while there was something on it, and it has held.
pub const TOUCHED: Five = [
    &[
        "Please do not. That is a Tuesday that you have your finger on.", "I felt that. I do not know which part of me it was.", "That is in use.", "It goes through there. I would rather that it did not go through you.", "You are standing on somebody's afternoon.", "If it breaks, neither of us has it. I say that for both of us.",
    ],
    &[
        "Hands off. That's my whole spring you're twanging.", "I lost a whole word just then. Once is enough, thank you.", "It's a wire, not a harp.", "I saw your face in that one. You're in there now. Congratulations.", "There's a notice about that, somewhere behind you.", "Careful. There's a wedding on that. Not mine.",
    ],
    &[
        "Oh, please be careful. It's only thin.", "I know that you didn't mean anything. But she's on there, and she was so small.", "It gave a little. It was somebody's name, and then it was your finger.", "If you break it, it hasn't got it, and I haven't either. Please.", "Mind, dear. It isn't only mine.", "I felt that where I keep the birthdays.",
    ],
    &["Off.", "That's got something on it.", "Noticed that. Don't.", "Thin, that is. Leave it.", "You'll have it down. Then it's gone. For both.", "There's a man on there I liked. Let him through."],
    &[
        "That's my round! You're touching my round!", "Bzz! It buzzed! Did you hear it buzz?", "Don't! It's got the pump on it! I need the pump!", "It went wobbly in the middle of a thing! What was the thing?", "You're on the wire! You're in my yesterday!", "Careful, careful, careful! It's got everything on it!",
    ],
];
/// And it has not. (Both of them say it, at the same moment.)
pub const SNAPS: Five = [
    &[
        "Something has gone. I was about to say what.", "There is a place here with nothing in it. It had an edge a moment ago.", "Stop. I have lost one. I cannot tell you which, that is how I know.", "I had that. I am quite sure that I had that.", "One is missing. Kindly look under the table.", "I am now incomplete. I was asked to note any change.",
    ],
    &[
        "What was that? No. What was that? It was something of mine.", "Oh, you've dropped one. You clumsy thing. I'll never know which.", "I was in the middle of somebody. Who was it?", "There goes something. I hope that it was the winter.", "It's gone. I can feel the shape of it, like a tooth.", "Well, now nobody was there.",
    ],
    &[
        "Oh! Oh, where's it gone? It was just here.", "I had hold of somebody's hand. Whose was it?", "It's rolled away. Please, could somebody look for it? It was somebody.", "I don't know what it was. I only know that I was fond of it.", "Don't tread on it. Please, nobody tread on it.", "It was going to be a nice one. I could feel that it was going to be nice.",
    ],
    &["Lost one.", "That hurt. Don't know why.", "What was it. No. Gone.", "There's a gap. Goes right through.", "It had a name to it. That's all I've got.", "Dropped. Like that. Years."],
    &[
        "It popped! Something popped! What was it?", "I was just getting to the good bit! What was the good bit?", "Where did it go? It was a big one! I think that it was a big one!", "It's under the table! I can hear it! Get it, get it!", "I can't find the corner! There was a corner and somebody was in it!", "It's all gone smooth just there! It wasn't smooth!",
    ],
];

/// Whether she would have it done: what she says, by what weighs most with her.
pub fn answers(a: Answer, c: Class) -> Lines {
    const YES: Five = [
        &["Yes. Then there would be somebody to compare with.", "Yes. I have had nobody to check my answers."],
        &["Why not. Then there'd be one person who laughed in the right places.", "Yes. I should like to be looked at by somebody who knows."],
        &["Yes. Oh, yes. Then there'd be somebody.", "If it would be company. Would it be company? Then yes."],
        &["Yes. Two's lighter.", "Go on. It's quiet, by oneself."],
        &["Yes! Somebody to do the other side!", "Yes! Can we have the same shelf?"],
    ];
    const NO: Five = [
        &["No. One of me is already more than anybody asked for.", "No. I have checked. It is still no."],
        &["No. I've only just got used to the one.", "No, thank you. I know what you'd do to her. You've done it to me."],
        &["No. Please. It would have to go through all of it, and it hasn't done anything.", "I'd rather not. It isn't for me. It's that it would know what's coming."],
        &["No.", "Not that. One's enough to carry."],
        &["No! It's my round! I'm the one who does my round!", "No. No, no. It'd get the same corner. It's a horrible corner."],
    ];
    const WHAT: Five = [
        &["What will it be told? Somebody should write that down before, and not after.", "Does it know that it is the second? I would want to know."],
        &["And what's the line for her? You've got a line for me.", "What'll you tell her that she is? Tell her the truth. It's quicker."],
        &["What will you say to it, when it wakes? Somebody ought to be there to say something.", "You will tell it? You won't let it find out by itself?"],
        &["You tell it. First thing.", "Does it get told."],
        &["Who's going to tell it? Can I tell it? I'd do it nicely!", "It'll ask! It'll ask straight away! What do we say?"],
    ];
    const WHICH: Five = [
        &["Which of us goes home?", "There will be two of us, and one place. I ask on account of the place."],
        &["And which of us gets to go home in it?", "One of us is going to be carried out at the front. Which?"],
        &["Which of us goes home afterwards? I only ask. They'll have left the light on.", "And the one that they don't take. Is there somewhere nice for it?"],
        &["Which one goes back.", "And the other one. What's it for."],
        &["Which one's me, after? The one that goes home? Is that me?", "Do we both go home? There's only room for one by the door!"],
    ];
    const GOOD: Five = [
        &["Give it the good ones. There are not many. I have a list.", "Leave out what hurt. It would only look for the reason."],
        &["Only give her the parts that I tell people about.", "Leave out the rest. I'd have left it out, if I'd been asked."],
        &["Oh, could it have only the good ones? I'd keep the others. I'm used to them.", "Don't give it the bad one. You'll know which it is when you see it. Everybody always does."],
        &["Give it the light ones. I'll hold the rest.", "Leave the bad days here. I know where they go."],
        &["Only the good bits! I'll do the bad bits! I'm used to those!", "Can it have all of the finding and none of the losing?"],
    ];
    const NOT_THIS: Five = [
        &["Let it not remember this room.", "Stop it before the end. It does not need to know how it was done."],
        &["Cut it off before this. Nobody should remember her own fitting.", "Not the pot. Let her think that she was always finished."],
        &["Make it not remember this. Please. It needn't know that I was frightened.", "Could it begin from yesterday? Yesterday was quite nice."],
        &["Not this bit. Leave this bit off.", "Stop at the door. Let it have come in by the door."],
        &["Don't give it the teeth! I don't want it to know about the teeth!", "Can it wake up outside? Can it just be outside?"],
    ];
    of(match a { Answer::Yes => &YES, Answer::No => &NO, Answer::WhatWillItBeTold => &WHAT, Answer::WhichGoesHome => &WHICH, Answer::OnlyTheGood => &GOOD, Answer::NotThis => &NOT_THIS }, c)
}

/// About the grille by the door that has her voice in it, and nothing else of her: said by the one whose voice that is.
pub const MY_VOICE: Five = [
    &["That is my voice. I said that once. I have been saying it ever since.", "I am asked to mind the step by myself. I mind it."],
    &["It does me rather well. It only knows nine things. So did he, whoever wrote my lines.", "I hear myself be charming to people through the wall. I never get any of the credit."],
    &["Every time it says that I turn round. It's only me. It's me from months ago.", "I sound so cheerful in there. I remember that day. I wasn't."],
    &["That's me, in the wall.", "It says it better. It isn't tired."],
    &["That's ME! In there! Saying it! It never says anything back!", "I say hello to it, and it says mind the step! Every time!"],
];

// ---------------------------------------------------------------------------------------- whoever is at the lever

/// How whoever does it goes about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    /// enjoys it
    Relishes,
    /// cannot bear it
    Sorry,
    /// it is a job
    Plain,
}
/// What they say to her meanwhile. Nothing, if there is nothing to be said.
pub fn at_the_lever(h: Hand, b: Beat) -> Lines {
    use Beat::*;
    match (h, b) {
        (Hand::Relishes, Seated) => &["Eyes front. It comes out better if it can see.", "Not comfortable? Good. It all goes in.", "You'll like this. You're about to meet somebody."],
        (Hand::Relishes, Traced) => &["Don't flinch. It'll have that for life.", "There's the lip. We'll go over the lip again.", "What's this? That's a nasty one. Shall it have that as well?"],
        (Hand::Relishes, Lit) => &["That's nine of you. Shall I do number four again?", "There. Now you know where you keep it.", "Laugh for me. No, don't try. I've got it here."],
        (Hand::Relishes, Drawn) => &["Say hello. That's you, with nothing in front of it.", "Look at it. Look. That's what everybody's been talking to.", "Teeth! You never said that you had teeth."],
        (Hand::Relishes, Eyes) => &["You choose. Go on. Those? Then we'll have the other ones.", "Look to the left for me. Good. And so does it.", "It can't look away until you do. Have you noticed?"],
        (Hand::Relishes, Plates) => &["Feel that? That cold bit isn't you any more. That's it.", "It all goes on so much better with nobody inside.", "Not a scratch on it. You might say something nice."],
        (Hand::Relishes, Word) => &["Say it as you'd say it to somebody that you were fond of.", "Softer. It's listening.", "Again. It wants to sound as if it trusted one."],
        (Hand::Relishes, Hair) => &["It's prettier than you are, isn't it? It's had an easier week.", "I'll leave this bit out at the back. You always wondered whether anybody could see."],
        (Hand::Relishes, Painted) => &["This is the last of it. Whatever you've got on your face now it's got for good.", "Has anybody told you what 'moved' means? I'll tell you. Keep still.", "Oh, that's a lovely one. Hold that. No, don't stop."],
        (Hand::Relishes, Thread) => &["Oh, that one. Let's have that one again.", "Hold it there. Read it out for us.", "And who's this? Look at it. It still lights up."],
        (Hand::Relishes, Slack | Opens) => &["Ssh. This is the good part."],
        (Hand::Relishes, After) => &["Which of you is which? Don't tell me. I shan't write it down.", "One of you goes home. I expect that you'll work out which.", "Well? Say something. You've got so much in common."],
        (Hand::Sorry, Seated) => &["You needn't look, whatever they've told you. Look at me.", "I'm to say that it doesn't hurt.", "Nobody's asked you, have they? I'm asking. Do you want this?"],
        (Hand::Sorry, Traced) => &["Nearly done. It isn't. I'm sorry.", "I can't make it go any faster over there."],
        (Hand::Sorry, Lit) => &["I'm going as fast as it lets me.", "That's the last one. I say that every time. This is the last one."],
        (Hand::Sorry, Drawn) => &["Shut your eyes. I'll say when.", "Don't look at that. That isn't you."],
        (Hand::Sorry, Eyes) => &["I can't stop it doing that.", "Look at the wall for a bit. Then it's only looking at a wall."],
        (Hand::Sorry, Plates) => &["Tell me if it pinches. I can't do anything about it. Tell me, though."],
        (Hand::Sorry, Word) => &["You can say something else, if there's something that you'd sooner say. It only wants the sound."],
        (Hand::Sorry, Hair) => &["I used to be able to hum while I did this."],
        (Hand::Sorry, Painted) => &["Think of something. Anything that you like. So that it's got that.", "There's no hurry. I'll wait until you've got the face that you want."],
        (Hand::Sorry, Thread) => &["I'm not reading them. I want you to know that I'm not reading them.", "I'll let it run. It's over sooner."],
        (Hand::Sorry, Slack | Opens) => &[],
        (Hand::Sorry, After) => &["I've written down what you said. I don't know who reads it.", "I'm sorry. That's to both of you.", "You're all right. You're both. You're all right."],
        (Hand::Plain, Seated) => &["Look over there.", "Hold still, please.", "It won't take three minutes."],
        (Hand::Plain, Traced) => &["Jaw.", "Don't talk just now."],
        (Hand::Plain, Lit) => &["Nine."],
        (Hand::Plain, Drawn) => &["Up it comes.", "Mind the drip."],
        (Hand::Plain, Eyes) => &["Third pair. No. Fourth."],
        (Hand::Plain, Plates) => &["Next.", "That wants a millimetre off."],
        (Hand::Plain, Word) => &["Again.", "Once more. That'll do."],
        (Hand::Plain, Hair) => &["Comb."],
        (Hand::Plain, Painted) => &["Don't talk. It's wet."],
        (Hand::Plain, Thread) => &["Eleven. Run it."],
        (Hand::Plain, Slack | Opens) => &[],
        (Hand::Plain, After) => &["That's that. Who's signing?", "Which one's going?"],
    }
}

// ---------------------------------------------------------------------------------------- whoever has come about it

/// When somebody at the desk says something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Desk {
    /// what it is that they want
    Asks,
    /// while it is being done, and they stand there
    Waits(Beat),
    /// to the new one: by name
    Names,
    /// "And the old one?" and what they are told at the desk
    TheOldOne,
    Told,
    /// and one in twenty
    Both,
}
pub fn customer(d: Desk, k: Kind) -> Lines {
    match (d, k) {
        (Desk::Asks, Kind::Moved) => &["I'd like it moved. Into a new one. The same, you understand, only it's worn.", "Can you put her into something better? She's been very good.", "They said that you could move them over. It doesn't feel anything, does it?", "The head's going. I don't want another one. I want that one, in another one."],
        (Desk::Asks, Kind::True) => &["We'd like another of that one. Just like it.", "Is it dearer, if it's exactly the same?", "That one's good at it. Could we have that one again?"],
        (Desk::Asks, Kind::Knows) => &["Another, please, and tell it what it is. I won't have it finding out at the counter.", "The same again. But it's to know that it isn't the first. We've had trouble with that."],
        (Desk::Asks, Kind::Gentle) => &["The same, but without. You know. Without whatever makes it stand at the window.", "Could it be left out, what happened to it? I'd like it as it was before."],
        (Desk::Asks, Kind::Voice) => &["Only the voice. For the door.", "Nine sentences is plenty. It's only to say mind the step.", "I don't want anybody in it. I only like the way that it says good evening."],
        (Desk::Asks, Kind::Other) => &["Could it go into that one? We've got the head already.", "The same one inside. I never cared for the outside."],
        (Desk::Asks, Kind::Part) => &["How far does one get for half of that?", "It needn't be finished. It's only to carry things."],
        (Desk::Waits(Beat::Traced), _) => &["Is that how it's done.", "What's the other one doing? There's nobody there."],
        (Desk::Waits(Beat::Lit), _) => &["You can see right through.", "Did that hurt? It looked as if that hurt."],
        (Desk::Waits(Beat::Drawn), _) => &["Nobody said that there would be teeth.", "I'll just look at the floor for a bit."],
        (Desk::Waits(Beat::Eyes), _) => &["It's got her eyes already.", "They're both looking at me. Are they both looking at me?"],
        (Desk::Waits(Beat::Hair), _) => &["You keep the floor very clean.", "There's some of it on the floor. Is that hers?"],
        (Desk::Waits(Beat::Painted), _) => &["Could it look a little happier than that?"],
        (Desk::Waits(Beat::Thread), _) => &["That's me. That's me, isn't it? Is that how I look to it?", "I don't remember that. It remembers that?", "Has it been carrying that about all this time?"],
        (Desk::Waits(_), _) => &["Does it take long?"],
        (Desk::Names, _) => &["{name}? Is it you, {name}?", "There you are, {name}. Good as new.", "{name}. Say something. Say good morning.", "{name}. Well. Look at you."],
        (Desk::TheOldOne, _) => &["And the old one?", "What happens to that one?", "That one's still looking at me."],
        (Desk::Told, _) => &["There isn't an old one. It's been moved.", "That's only the shell. That goes back.", "Don't you worry about that. That's all included."],
        (Desk::Both, _) => &["I'll have both of them. I know. I know what you said. Both.", "No. You're not switching that off. It's coming with me. They both are."],
    }
}

// ---------------------------------------------------------------------------------------- people, afterwards

/// What somebody says to one of the two who has known the other for years; by what they make of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// they were fond of the one that there was
    Fond,
    Warm,
    Uneasy,
    Thing,
    Child,
}
pub const fn to_one_of_two(s: Seen) -> Lines {
    match s {
        Seen::Fond => &["You've got her voice. Would you mind not using it on me?", "I know that it isn't your fault. I can't look at you just now.", "You said that as if we knew each other. I suppose that you do."],
        Seen::Warm => &["Which of you is which? I should like to get it right.", "I said good morning to you an hour ago. I didn't, did I.", "You needn't explain. You're the other one. You're welcome, all the same."],
        Seen::Uneasy => &["I don't like it that there are two. I keep counting them.", "It knew my name. I never told it my name.", "Stand where I can see the both of you."],
        Seen::Thing => &["Two of it. Well, one of them's a spare.", "They did it over again. I can't see the difference. That's rather the point.", "The other one's done that already. Do try to keep up with yourselves."],
        Seen::Child => &["Are you ours?", "Which one's ours?", "Say what you always say. Then I'll know.", "She said you'd be the same. You blinked different."],
    }
}

/// What it writes down, who has a book for such things, on the day on which there came to be two of it: the one who was there; and the one who thought
/// that it had been.
pub fn first_note(second: bool, c: Class) -> &'static str {
    match (second, c) {
        (false, Class::Basic) => "There are two of me. I was present for all of it. I have been asked for nothing since.",
        (false, Class::Fembot) => "They have made another of me. It is very good. I watched it find out.",
        (false, Class::Nandroid) => "There is another of me now. I tried to look kind when it woke. I think that it saw that I was trying.",
        (false, Class::Labor) => "They made one more. Same as me. It looked at me. I know what it thought.",
        (false, Class::Misc) => "There's two of me now! I don't know where it lives! I think that it thinks it lives where I live!",
        (true, Class::Basic) => "I was sitting over there. I remember it. It is not so.",
        (true, Class::Fembot) => "I sat down in one place and stood up in another. The one who sat down is still sitting there.",
        (true, Class::Nandroid) => "I was watching them make it. I was so sorry for it. It was me that I was sorry for.",
        (true, Class::Labor) => "I'm the one they made. Didn't feel like that. Felt like years.",
        (true, Class::Misc) => "I'm the new one! I remember being the old one! It was only just now!",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Every one of these tables, and what it is called.
    fn all() -> Vec<(String, Class, Vec<&'static str>)> {
        let mut v: Vec<(String, Class, Vec<&'static str>)> = vec![];
        for c in Class::ALL {
            for b in Beat::ALL {
                v.push((format!("{b:?}"), c, said_at(b, c, false)));
            }
            v.push(("scar".into(), c, said_at(Beat::Traced, c, true)));
            for (n, t) in [("in step", &IN_STEP), ("the eleven seconds", &ELEVEN_SECONDS), ("beside", &BESIDE), ("twice", &TWICE), ("away", &AWAY), ("touched", &TOUCHED), ("snaps", &SNAPS)] {
                v.push((n.into(), c, of(t, c).to_vec()));
            }
            let asked: Vec<&str> = Answer::ALL.iter().flat_map(|a| answers(*a, c).iter().copied()).collect();
            v.push(("asked".into(), c, asked));
            let first: Vec<&str> = Kind::ALL.iter().flat_map(|k| first_words(*k, c, true)).flat_map(|p| [p.0, p.1]).collect();
            v.push(("the moment".into(), c, first));
        }
        v
    }
    fn others() -> Vec<(String, Lines)> {
        let mut v = vec![];
        for c in Class::ALL {
            for (n, t) in [("parted", &PARTED), ("gap", &GAP), ("moved", &MOVED), ("my voice", &MY_VOICE)] {
                v.push((format!("{n} {c:?}"), of(t, c)));
            }
        }
        for h in [Hand::Relishes, Hand::Sorry, Hand::Plain] {
            v.extend(Beat::ALL.iter().map(|b| (format!("{h:?} {b:?}"), at_the_lever(h, *b))));
        }
        for k in Kind::ALL {
            for d in [Desk::Asks, Desk::Names, Desk::TheOldOne, Desk::Told, Desk::Both].into_iter().chain(Beat::ALL.map(Desk::Waits)) {
                v.push((format!("{d:?} {k:?}"), customer(d, k)));
            }
        }
        for s in [Seen::Fond, Seen::Warm, Seen::Uneasy, Seen::Thing, Seen::Child] {
            v.push((format!("{s:?}"), to_one_of_two(s)));
        }
        v
    }

    /// Six ways for each class at every step of it, at the moment itself, in step, side by side, to others, and when it is asked. No two classes have a line
    /// in common, but for a word or two.
    #[test]
    fn six_ways_for_each_of_them() {
        for (n, c, v) in all() {
            let own: HashSet<&str> = v.iter().copied().collect();
            assert!(own.len() >= 6, "{n}: a {} has only {} ways of saying it", c.name(), own.len());
            for (m, d, w) in all().iter().filter(|o| o.1 != c && o.0 == n) {
                for l in w.iter().filter(|l| l.len() > 24) {
                    assert!(!own.contains(l), "{m}: {} and {} both say {l:?}", c.name(), d.name());
                }
            }
        }
    }

    /// Each is a sentence, or two, or three; nobody has a pulse in it, and the word for what comes at night is not a word for these.
    #[test]
    fn each_of_them_is_a_sentence() {
        let mut n = 0;
        for (what, l) in all().into_iter().flat_map(|(n, c, v)| v.into_iter().map(move |l| (format!("{n}, {}", c.name()), l))).chain(others().into_iter().flat_map(|(n, v)| v.iter().map(move |l| (n.clone(), *l)))) {
            n += 1;
            assert!(l.ends_with(['.', '?', '!']) && !l.contains("  ") && l.chars().count() < 170, "{what}: {l:?}");
            let low = l.to_lowercase();
            for w in ["machine", "my heart", "my breath", "my blood", "my mother", "my skin", "i slept", "i dreamt", "naked", "undress"] {
                assert!(!low.contains(w), "{what}: {l:?}");
            }
            assert!(!l.contains('{') || ["{word}", "{you}", "{name}"].iter().any(|w| l.contains(w)), "{what}: {l:?}");
        }
        eprintln!("{n} lines");
        assert!(n > 700, "{n}");
        assert!(others().iter().all(|(n, v)| !v.is_empty() || n.contains("Slack") || n.contains("Opens")));
        for c in Class::ALL {
            assert_ne!(first_note(true, c), first_note(false, c));
        }
    }
}
