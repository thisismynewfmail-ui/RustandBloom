//! What the twelve say who work in the great works, and what is said about them by those who hang there.
//!
//! What they say at their stations is with the stations (`bloom_mill::station::lines`); here is everything besides: to whoever comes down to look, to whoever begs, to whoever they have taken a fancy to, when
//! somebody is loose and when somebody is brought back, about one another, and when they have been read out themselves. Each of them has a table, and in it the same moments.
//! In Meridian they talk. In Kurogane they hardly ever do: there it is a word, or what is written on a card that is held up, and that has a table of its own ([`words_of`]).
//!
//! The Glassman has one word in either house, Fetch has numbers, and whoever goes along the rails or under the floor has none: what there is to be said about those is said by whoever hangs there ([`OF_THEM`]).
//!
//! `{name}` whoever it is about, `{no}` their number, `{bay}` what comes next, `{n}` on how many days somebody has come to look, `{they}`, `{them}`, `{their}`, `{day}` morning, `{other}` whoever hangs beside them,
//! `{who}` one of the others who work there, by name, `{metres}` how far it is, in words.

use super::staff::Kind;
use super::talk::{pick, Spoken};
use super::{Id, Place, Said};
use crate::life::person::PLAYER;
use crate::life::society::Society;
use crate::rng::Rng;
use bloom_mill::plan;
use bloom_mill::score::Voice;
use bloom_mill::station::{Line, Temper};

macro_rules! says {
    ($($name:ident: $v:ident { $($about:literal { $($l:literal)+ })+ })+) => {
        $(pub static $name: &[Line] = &[$($(Line { who: Voice::$v, about: $about, temper: Temper::Any, text: $l },)+)+];)+
    };
}

/// The moments for which all of those have words who talk at all.
pub const MOMENTS: [&str; 24] = [
    "you", "regular", "freer", "thief", "stares", "away", "out", "barred", "begged", "limp", "tells", "keeps", "again", "hungry", "fed", "hunt", "asks", "back", "gone", "mates", "listed", "new.1", "new.2", "new.3",
];

says! {
// ================================================================ the Matron: she goes backwards before the queue, and puts everybody straight. She would like to be thanked
MATRON: Head {
    "you" {
        "Good morning. You're not on my list. You may stay, if you stand up straight." "Visitors keep to the right. I can't do anything about your hair from here." "Somebody has let you go out like that. In this weather."
        "Good evening. Do come nearer the lamp. No, only as far as the line." "You've come by yourself. They usually bring somebody."
    }
    "regular" {
        "There you are again. That's {n} times. I've told them that you were coming." "I've kept you the place by the rail. One sees their hands from there." "You always stand on the left. Do you know, I comb the left side first now."
        "You had another coat yesterday. This one sits better."
    }
    "freer" {
        "One of mine went up those stairs with you. With the parting only half done." "I don't hold it against you. I've written it down, that's all." "You undid what I'd done up. It took me twenty minutes."
        "If you're going to take somebody, have the goodness to let me finish."
    }
    "thief" {
        "What have you got under your arm? It's a left one. I know it. I did the nails." "That has a number on it, and it isn't yours." "Put it back where it hung, please. She'll be asked about it."
    }
    "stares" {
        "Do you see? One has to hold the head like this, or they look down." "Shall I turn her a little, so that you can see?" "This one, or that one? You may say. I like to be told."
        "You're not looking away. Good. Most people do, at the hands."
    }
    "away" { "No? Well. Then we needn't take so long over it." "They've stopped looking. Chin up all the same." "One can always tell when nobody's looking. It goes much quicker." }
    "out" {
        "Up we go. Mind your head. No, I have you, by the collar. It's a good collar." "You've been asked nicely. Everybody hears that I ask nicely." "Say good night to them. All of them. It's a long row."
        "Feet together, please. One doesn't dangle." "There's the street. Your coat has turned up at the back. There."
    }
    "barred" { "Not today. Tomorrow, with clean shoes." "You've been put out once this {day}. I shan't do your collar twice." "No. I said tomorrow. I always mean it." }
    "begged" {
        "I know, dear. I know. Look at me when you say it." "That's what they all say. You say it very well. Once more, and don't sniff." "Yes. When I've finished. Then you can ask the next one." "One doesn't say please to me. One says thank you."
    }
    "limp" { "Nobody at home? Then I'll do the parting how I like it." "Such a quiet one. It's a pleasure, really. It isn't, but one says so." "I'll hold your head up for you. There. Somebody has to." }
    "tells" {
        "It's {bay} next. That's why I'm doing your collar." "You'll want your hands clean for {bay}. They look at the hands." "After me it's {bay}. After that nobody will do your hair again." "One goes to {bay} with a straight back. It's soon over, with a straight back."
    }
    "keeps" {
        "I've put you back three places. You have such patient hair." "You said thank you. Nobody told you to. I noticed." "You shall stay up here with me until tomorrow. Won't that be nice?" "I've told them that you're not ready. You're nearly ready. You'll never be quite ready."
    }
    "again" { "There you are! They've let you get dreadful again." "I looked for you all morning, {name}. Hold still. Somebody's undone your cuff-button." "{name}. You remembered my name as well, I hope." }
    "hungry" { "It was so quiet yesterday. Nobody said a word to me. Not one." "I shall do it all over again. From the first. We have time." "Perhaps I pulled too gently. One can comb a little closer." "Somebody will say it today. I can stay here until somebody does." }
    "fed" { "Forty-one, today. Forty-one thank-yous. One lay awake over it." "I think I shall let the next one keep their hat." "Do you know, I don't feel like it. Let's just look at each other." "We've had such a good day. We'll try something new." }
    "hunt" {
        "Somebody has gone off with their collar undone. You needn't look round. Stay as you are." "Lamps down, please. Everybody keep still. It won't take long." "They've got my comb-marks in their hair. One will see that at once."
        "Nobody moves, and nobody whispers. I hear it when somebody whispers."
    }
    "asks" { "You hung next to {other}. Which way? Just look that way. You needn't say anything." "Did you see them go? Your eyes went to the stairs. Thank you, dear." "I'll ask you once more, and then I'll do your parting on the other side." }
    "back" {
        "Look who's here. Turn round, all of you, and look. And now we do it all again, from the beginning." "Oh, your hair. All that running. And all of it for nothing." "Everybody say good evening. There. They all missed you."
        "Your knees are filthy. That's what it's like, up there."
    }
    "gone" { "Out. Without a coat. In this rain." "They got as far as the street. They might have said something. I did both their sleeves." "One place empty. Close up, please. One doesn't leave a gap." }
    "mates" {
        "The Tailor says that I leave them too long. She only sees them from the side." "{who} has oil on that glass again. I do it for him when nobody's looking." "He asked me to do his tie. The Notary. He has never been able to do the back of it."
        "They ring the bell when I'm in the middle of somebody. Every time."
    }
    "listed" {
        "I've read it. It's only a list. I'll comb it out straight, like everything." "Who's going to do my hair? I only ask. There's nobody down for that." "Three days. That's a hundred and forty heads. One can do a great deal in three days." "You were very kind to come and tell me. You see? One can say it."
    }
    "new.1" { "Whose hands are these? There are so many. Take them away from her face." "I'm sorry. I'm so sorry. I don't know how one stops them." "I had two. I had two hands this morning." }
    "new.2" { "It's only combing. There's no harm in combing. Somebody ought to do it." "If I do it slowly it doesn't pull." "Hush. I'll be careful. I know what it is to hang there." }
    "new.3" { "Now. Whom would you like to go before you? No. I don't know why I said that." "They might say thank you. It isn't much to ask. I did cry over them." "Take your time. They can hear you. I could hear you too, when I hung there." }
}
MATRON_DARK: Head {
    "you" { "Upright." "Behind the line." } "regular" { "{n}." "Again." } "freer" { "One missing." "You." } "thief" { "That." "Put it back." } "stares" { "Look here." "This one. Or this one." } "away" { "Then quickly." }
    "out" { "Out." "Collar." } "barred" { "Tomorrow." } "begged" { "No." "Straight." } "limp" { "Head up." } "tells" { "Next: {bay}." } "keeps" { "You stay." "Not yet. You." } "again" { "{no}." "You remember." }
    "hungry" { "Nobody spoke yesterday." "Again. From the first." } "fed" { "Enough." } "hunt" { "Nobody moves." "Lamps." } "asks" { "Which way." "Look there." } "back" { "Look at them." "From the beginning." } "gone" { "Close up." }
    "mates" { "The glass is clean." "She is late." } "listed" { "Three days." "Noted." } "new.1" { "Whose hands are these." } "new.2" { "Only combing." } "new.3" { "Say it." "One name." }
}

// ================================================================ the Tailor: she draws what somebody is going to be, and would like to hear that it suits them
TAILOR: Head {
    "you" {
        "One metre seventy-one. Forgive me. One can't help it." "Good {day}. You have one shoulder lower than the other. It's from carrying something." "Come in, come in. I've just got somebody on the paper." "We don't do coats. People do ask."
    }
    "regular" { "You've lost two centimetres since the first time. It's the stooping." "I've a drawing of you as well by now. It isn't for anything. One draws." "{n} times. You do like to see them cut." "I leave the light on over the good ones for you." }
    "freer" { "I'd finished the drawing. I'd finished it, and you let the cloth walk out." "Now I've a sleeve for nobody. Do you know what that's like?" "Your size would do. I'm only saying what I see." }
    "thief" { "That's a sleeve of mine. The seam is on the outside so that I should know it." "It won't go with anything that you have." "Fifty-one centimetres. That's hers. Kindly." }
    "stares" { "This is the front. One sees more of the work from the side." "Shall I hold it up against them? So. Now you can see it." "Should you like the handle longer? Say. It's only a line, until tomorrow." }
    "away" { "As you like. I'll do this one from memory." "They always look away at the drawing. It's only a drawing." "Without anybody looking one does it in half the time." }
    "out" { "Arms down, please, or it rides up at the back." "I have you by the seam. It's well sewn, it'll hold." "Let me see. Yes. You go through that door with a hand's breadth to spare." "It was made to measure, that door. Out you go." }
    "barred" { "We're closed to you until the {day} after this one." "Your measure doesn't change overnight. Come tomorrow." "I've sewn up that door for today." }
    "begged" { "Hold still, or it'll be crooked. Then you'll be sorry." "It's not me that cuts. I only draw where." "You'll see, once it's done you'll wonder how you ever sat in the other." "I can give you a wider hem. That's all that I can give." }
    "limp" { "This one hangs beautifully. No creases at all." "You might at least look at it. I've done your eyes." "The cloth is always best when it has given up." }
    "tells" { "You go to {bay} from here. They work to my line. Mostly." "At {bay} they take it in. Afterwards you'll be a hand narrower." "Next is {bay}. Tell them it's the blue thread." "I've marked you for {bay}. It's only chalk." }
    "keeps" { "I've drawn you four times now. None of them is right. We'll have to start again." "I said that you didn't fit anything. That was a lie. You fit everything." "I put you at the bottom of the book. Nobody ever gets to the bottom of the book." }
    "again" { "{name}! Let me see how it has come along. Oh, they've cut on the wrong side of the line." "I'd know that arm anywhere. I see it's anywhere now." "You've been altered. By whom?" }
    "hungry" { "Nobody has said anything about the wheel. Three drawings, and nobody said anything." "I shall draw it larger. Perhaps they didn't see what it was." "I held it up for an hour yesterday. An hour. She looked at the wall." }
    "fed" { "She said that it was beautiful. I had to ask twice. But she said it." "Today everything fits. It almost spoils one." "I might leave one just as it is. For a change. I might leave the head." }
    "hunt" { "One metre sixty-three, thirty-eight in the shoe, long strides. That's all that I can tell you." "They've gone, and with my pins in." "If they go by the lane they'll have to stoop. They're too tall for the lane." }
    "asks" { "You're nearer the stairs than I am. How many steps did you hear?" "Were they running on both feet? Then they've got the shoe that I meant." "Say left, or say right. I shan't tell anybody how I know." }
    "back" { "A split seam, and dust to the knee. We'll make that good. We'll make all of that good." "And I'd already given your drawing to somebody else." "Hold out the arm. Yes. It got longer from being pulled." "They've brought you back on the bias." }
    "gone" { "There goes a lantern. There goes a whole lantern up the street, and doesn't know it." "I'll put the paper away. One never knows. Most of them come back." "With a hem like that they'll be cold." }
    "mates" { "The Matron combs them so flat that I can't tell where the head begins." "{who} is thirty-one round. All of them are thirty-one round. It's restful." "I made the Notary his cuffs. Paper. He wouldn't have linen." "The Foreman would like legs. I've drawn him four." }
    "listed" { "I took my own measure last night. It didn't take long." "There's enough of me for two. I'd make something small, and useful." "Whoever cuts me will find the line. I've drawn it myself, so that it's straight." }
    "new.1" { "Get these tapes out of my sleeves. They go by themselves. They go by themselves." "I can see all of you in numbers. I don't want to see you in numbers." "I used to mend. I only ever mended." }
    "new.2" { "One metre fifty-eight. Sorry. It comes out before I've thought." "It does calm one, drawing. It's only paper." "If somebody has to do it, it might as well be straight." }
    "new.3" { "That's a good line. Look at that. I did that." "Do say something. It took me all night." "Such long bones. One could get two out of that. Did I say that?" }
}
TAILOR_DARK: Head {
    "you" { "One seventy-one." } "regular" { "Two less." } "freer" { "A sleeve too many." } "thief" { "Fifty-one. Hers." } "stares" { "The side." "Longer?" } "away" { "From memory." } "out" { "Arms down." } "barred" { "Tomorrow." } "begged" { "Still." "I only draw." }
    "limp" { "Hangs well." } "tells" { "{bay}. Along this line." } "keeps" { "Not right yet." "Again." } "again" { "Altered." } "hungry" { "Nobody said anything." } "fed" { "It fits." } "hunt" { "One sixty-three. Thirty-eight." } "asks" { "How many steps." }
    "back" { "Seam. Knee." "Made good." } "gone" { "Put it away." } "mates" { "Thirty-one round. All of them." } "listed" { "Measured." } "new.1" { "Out of my sleeves." } "new.2" { "It is only paper." } "new.3" { "Say something." }
}

// ================================================================ the Pointsman: he hangs under the roof with eight levers in his hands, and asks two of them which it is to be
POINTSMAN: Head {
    "you" { "Stand clear of the gates, please. They don't look who it is." "You've no ticket. Everybody up here has a ticket." "It's sixty-eight on the big one and thirty on the small. You make one too many." "You've come up. People come up here to think. So do they." }
    "regular" { "You again. I've a hook free. No? No." "I set my watch by you. {n} days, always at the same time." "You're nearly on the timetable. I could give you a number." }
    "freer" { "There's a hole in my wheel, and it goes round and round, and I see it every four minutes." "One gate opened for nobody. That was yours." "I'd kept the count for eleven weeks. You've spoilt the count." }
    "thief" { "Hand luggage has to be declared." "That's marked for the rope. I sent it off myself, thumb up." "You're carrying more than you came with." }
    "stares" { "Watch the third gate. No, don't blink. There." "Shall I stop one for you? I can stop any of them. Just here, if you like." "That one or that one? You choose. I'll say it was me." }
    "away" { "Not looking? All right. Next. Next. Next." "It's dull with nobody watching. It goes like clockwork." "Then straight through. No stops." }
    "out" { "This is a through service. It doesn't stop before the street." "Let go of the rail. That's my rail." "Next stop, everybody out. Well. You." "You'll swing a bit at the corner. They all do." }
    "barred" { "Not in the timetable. Not today." "This line's closed for you until midnight." "I've got you down for tomorrow." }
    "begged" { "I can send you round once more. That's four minutes. Will you have them?" "It's no good telling me. I only do the points." "Everybody would like the other gate. There is no other gate." "Yes, yes. After this one. After this one." }
    "limp" { "This one doesn't look up any more when the bell goes." "Goes round like luggage. I've had luggage with more to say." "Asleep. One lets them sleep. It's only that they miss it." }
    "tells" { "Down the wall for you. First floor on the left is {bay}." "You'll be at {bay} by the next bell but one." "That gate there. It goes to {bay}, and it doesn't come back." "You've two rounds yet. Then it's {bay}." }
    "keeps" { "I've let you go by nine times. You count them too, don't you? I saw you count." "You two always hang side by side. I've seen to that. I shall want to ask you something." "I've put you on the inside. There's no gate on the inside." }
    "again" { "Back on my wheel! They hung you up twice, then." "I know the hat. {name}, wasn't it? You said it was the other one." "You're lighter than you were. One hears it in the hook." }
    "hungry" { "All night I asked them, and all night they answered at once." "Nobody hesitates any more. One of them could at least look at the other." "I rang the bell twice yesterday. For nobody. They did look up." }
    "fed" { "He said 'me', and she said 'me', both on the same beat. I had to sit down. I can't sit down." "I've left everything on straight through. I'm quite tired." "Eleven of them, and none said a word. That was a good night." }
    "hunt" { "All gates shut. Whoever's off my wheel stays off it." "Hold the drop. Hold the skip. Nobody goes anywhere." "I can see all eight ways from here, and there's nobody on any of them. Yet." }
    "asks" { "You've gone past the stairs three times since. Who was on them?" "One of you saw. I'll stop the wheel until I know which." "Up or down? Nod for up." }
    "back" { "Delayed. Forty minutes. We do apologise." "All stand back, please. A passenger is being returned." "Same hook, same gate. I kept it for you." }
    "gone" { "One down on the count. I'll have to say something to the Foreman." "Missed connection. It happens twice a year." "Out by the lane, on foot. Nobody goes on foot." }
    "mates" { "The Tuner has it that I'm early. I'm not early. He's late." "{who} waved at me once. With that face. I saw myself wave." "They want them faster down there. They always want them faster down there." "The Two take whatever I send. They never send a word up." }
    "listed" { "I'm on it. I know when, too. I've written the timetable." "I've asked myself which it is to be. I didn't answer. I was rather pleased." "Whoever has my levers after me: the seventh sticks." }
    "new.1" { "I can't let go. They're grown on. I can't let go of them." "Don't look at me. If you look at me I have to ask." "Which one did I pull? Which one was it? Who was on it?" }
    "new.2" { "If I do them all at once nobody can say that I chose." "It's four minutes round. One can get used to anything that takes four minutes." "I send the ones who are asleep. That's fair." }
    "new.3" { "You, or the other one? I only wondered." "They answer so quickly. I'd have thought that they'd think about it." "Gate four. Gate four. I do like gate four." }
}
POINTSMAN_DARK: Head {
    "you" { "No ticket." "Clear of the gates." } "regular" { "{n}. Same time." } "freer" { "An empty hook." } "thief" { "Declared?" } "stares" { "Third gate." "Which." } "away" { "Through." } "out" { "Street." } "barred" { "Closed until midnight." } "begged" { "One round." "There is no other gate." }
    "limp" { "Luggage." } "tells" { "{bay}. Next bell but one." } "keeps" { "Nine rounds." "Inside track." } "again" { "Hung twice." } "hungry" { "They answered at once." } "fed" { "Nobody answered." } "hunt" { "All gates shut." } "asks" { "Up. Or down." } "back" { "Delayed." "Same hook." }
    "gone" { "One less." } "mates" { "He is late. Not I." } "listed" { "It is in the timetable." } "new.1" { "I cannot let go." } "new.2" { "All at once." } "new.3" { "You. Or the other." }
}

// ================================================================ the Tuner: he beats time for the house, and hears everything
TUNER: Head {
    "you" { "Shoes. Those are leather shoes. Walk on the beat, or don't walk." "Somebody has come in on the wrong foot." "One moment. We've a new voice in the hall. Say nothing yet." }
    "regular" { "Ah. That step. Heel, heel, heel. {n} days, and always a little behind." "You breathe out on the third. I've put you in." "I'd miss you if you stayed away. There'd be a rest where there oughtn't to be one." }
    "freer" { "I had a second voice there, on the left. You've taken out the second voice." "There's a bar missing. I can hear exactly how large it is." "It has been out of tune since you were here." }
    "thief" { "That knocks against your hip when you walk. It's a wrist. I'd know a wrist." "Whatever you have there, it's in another key." }
    "stares" { "You hold your breath when I do. That's good. That's very good. Hold it." "Listen. No, don't look, listen. Well. Look, then." "I can hold it up as long as you can stand it. Shall we see?" }
    "away" { "They've turned round. One hears it in the coat. Then let it fall." "No audience. Straight through to the end." }
    "out" { "You're the one wrong note tonight. Out." "Four bars to the door. And. Two. Three." "On the beat, please. Even now." }
    "barred" { "Not this performance." "The doors are shut once we've begun." }
    "begged" { "Lower. That's the same thing that she said, but she said it on the beat." "Beautiful. Again, without the words." "I can't do anything about it. I can only do something about the time." "One doesn't ask in the middle of a bar." }
    "limp" { "Nothing there but the hook. It has a very pure sound." "They've gone silent. One must count them as a rest." }
    "tells" { "You come in at {bay}. Eight beats after the bell." "{bay} takes the melody. You're underneath." "Listen for {bay}. When it stops, that's you." }
    "keeps" { "I've had you hung nearer. It carries better from there." "That note. Nobody else has that note. We won't use it up." "You're not to be done until the last movement." }
    "again" { "I heard you come in at the top. I said to myself, there it is." "You've dropped a third since Auntie. It suits you." }
    "hungry" { "Silence, all of yesterday. One heard the pumps. One heard the pumps the whole time." "Not one of them cried out. Have they told each other not to?" "Then we'll go on until somebody does." }
    "fed" { "Did you hear that? All of them, both walls, on the one. I shan't ask for anything more tonight." "Leave it. Leave it ringing." }
    "hunt" { "Everything stops. Now. Bare feet, on iron, two floors down, running." "Hush. All of you. I want to hear one pair of feet." "They run in three-four. How very odd." }
    "asks" { "Somebody up here has just drawn a breath. That's an answer." "You stopped humming when they went by. Where was that?" }
    "back" { "And there's the second voice again. A little hoarse. From the beginning, please." "They're out of breath. We'll wait until they aren't. And then we go on." }
    "gone" { "A door. Rain. And then nothing. What a dreadful way to end." "It leaves off in the middle. I can't bear it when it leaves off in the middle." }
    "mates" { "The Pointsman is early. He has always been early." "{who} squeaks. In the left knee. It's an F." "The Matron hums while she does it. She doesn't know. Flat." }
    "listed" { "I've heard them read it out. My name is on the weak beat." "I know what it will sound like. I've conducted it four thousand times." }
    "new.1" { "It's so loud. Can't anybody make it stop? I can hear every one of you." "There's somebody crying in the third row from below. There's somebody crying in the fourth." "Take these things out of my ears. They aren't ears." }
    "new.2" { "If they'd only all cry at once it would be easier." "I lift it, and it's quiet. I've only to lift it." }
    "new.3" { "Not yet. Not yet. Do you hear how quiet it is? I did that." "She was sharp. I only said that she was sharp." }
}
TUNER_DARK: Head {
    "you" { "Leather." "On the beat." } "regular" { "Always behind." } "freer" { "A bar is missing." } "thief" { "Another key." } "stares" { "Hold it." } "away" { "Falls." } "out" { "Wrong note." } "barred" { "It has begun." } "begged" { "Lower." "Without the words." }
    "limp" { "Rest." } "tells" { "{bay}. Eight beats." } "keeps" { "Nearer." } "again" { "There it is." } "hungry" { "I heard the pumps." } "fed" { "Leave it ringing." } "hunt" { "Silence." "Bare feet. Two floors down." } "asks" { "Somebody drew a breath." } "back" { "From the beginning." }
    "gone" { "It leaves off." } "mates" { "He is early." } "listed" { "The weak beat." } "new.1" { "So loud." } "new.2" { "I lift it." } "new.3" { "Not yet." }
}

// ================================================================ the Notary: he takes down what they would like to have said, reads it back, and files it
NOTARY: Staff {
    "you" { "Name? No. You're not dying. Forgive me. One asks everybody." "If you've come to enquire: the desk is open. The desk is part of me. One gets used to it." "Good {day}. Whom are you looking for? I have most of them." "Sign here that you've seen the notice about not touching." }
    "regular" { "The same enquiry? I'll find you the same answer." "{n} visits. I've opened a file. It's quite thin. We'll see." "You always ask how they said it. Nobody else asks how they said it." }
    "freer" { "One of my files has got up and walked out. I've had to write 'interrupted'." "That sentence wasn't finished. You took them away in the middle of a sentence." "I've put you down as a witness. It's a pretty word for it." }
    "thief" { "One item, not signed for. Would you like to sign for it?" "I'll read you what it says about that. No? It's quite short." }
    "stares" { "You may read over my shoulder. Most people read along out loud." "Shall I have them say it again, so that you can hear it?" "Which of the two would you sooner have? 'I forgive you', or the one about the dog?" }
    "away" { "Not everybody cares for last pages. I'll keep it short." "Then I'll only take down the number." }
    "out" { "This way. Your copy goes to the front door, and you with it." "I'll walk you up. I've a little to read to you on the stairs." "Here's your receipt. 'Received: one visitor. Returned: one visitor.'" }
    "barred" { "It says tomorrow. I wrote it myself." "Your permit has run out. They're good for a day." }
    "begged" { "'Please.' With one e, or with several? You drew it out so." "Is that to go in? I'd leave it out. They all have it in." "I'll note that you asked. It's all that a note can do." "Is there somebody I should send it to? I'll put down the address. I do always put down the address." }
    "limp" { "Nothing to add. 'Nothing to add', is that how you'd say it?" "I'll write you something. I've a very nice one that somebody didn't need." "Blank. A blank page is also a document." }
    "tells" { "You've until {bay}. That's a page and a half, if you're quick." "Say it before {bay}. Afterwards they generally can't, it's a matter of the parts." "{bay} next. I shall come along. I like to see how it turns out." "What will you say at {bay}? One ought to have something ready." }
    "keeps" { "Your sentence is so nearly right. Come, we'll have another try tomorrow." "I've lost your page. On purpose. Now you'll have to tell me again." "There's a word in it that I haven't had before. I've read it to everybody." }
    "again" { "{name}! I've kept your place. We'd got as far as 'and if you should see her'." "You've thought about it. I can tell. You've cut the last part." }
    "hungry" { "Fourteen, yesterday, and thirteen said 'tell my mother'. We don't even have the mothers." "I read my own shelf all night. There's nothing new on it." "Something that nobody has ever said. Is that so much to ask, of somebody with half an hour?" }
    "fed" { "Somebody said something this {day}. I can't repeat it. I've locked it up." "I shan't take down any more today. One doesn't eat after that." }
    "hunt" { "Loose. Without having signed out." "Lot {no}. I know what they'd say if they got home. I have it here. Shall I read it?" "They'll go where their sentence goes. It says 'the canal'." }
    "asks" { "For the record: which way? You can say that you don't know. I'll put down that you said it slowly." "Your statement, please. It'll be read out to them afterwards, with your name." }
    "back" { "'And then I got away.' Shall I strike that?" "We'll take it from the top. You'd written that you had no regrets." "Welcome back. Your copy was already stamped." }
    "gone" { "Gone, and left me the only thing that was theirs. One line." "I'll keep it. In case somebody asks. Somebody always asks." }
    "mates" { "The Matron would like it in writing that she was thanked. I've written it. I've dated it." "{who} never says anything but the one word. I've a whole volume of it." "The left one of the Two dictates to me at night. All of it is apologies." }
    "listed" { "I've had the last line ready for thirty years. Now I read it, it's a little dull." "In triplicate. One for the file, one for the fire, and one for the file." "Whoever has my rack after me: the second from the top comes off if you turn it." }
    // (somebody is asked for the last thing they would like to have said; it is read back to them; and it is filed)
    "last" { "Would you like to leave a sentence? It costs nothing. It needn't be true." "What ought to be said about you? I ask, for otherwise I have to say it." "To whom is it to go? One can also say 'to nobody'. A good many do." "Take your time. It's the only thing here that nobody takes away from you." "Begin with the name. It comes more easily after the name." }
    "reads" { "'Tell her that the key is under the pot.' Is that right? Is there a pot?" "I'll read it back. Interrupt me if it isn't you." "It says 'love'. You said it very quietly. Do you want it in?" "'I was never any trouble.' Full stop. Or shall we leave it open?" "You've used the word 'home' three times. I've left one of them in." }
    "files" { "In triplicate. The first goes to them. I say that it goes to them." "Filed. Under 'S', for 'sorry'. It's our thickest drawer." "Stamped, signed, put away. There, now it can't be lost." "I'll send it. I'll send it with the next lot. There are a great many in the next lot." }
    // (and somebody comes to ask after one who is gone: he takes that face off the rack, and puts it on)
    "enquiry" { "One moment. I have {them} here. The third hook." "You want to know what {they} said? I'd rather that {they} told you." "Sit down, if you'd like to. Most people sit down, once they hear the voice." "{name}. Yes. Lot {no}. I've still got {them} on." }
    "speaks" { "'Is that you? I'd have tidied up.' It says that here. In exactly that voice." "'Don't wait supper.' That's all. {name} thought about it for a long time." "'I wasn't cross with you. I only looked cross.' Sign here, please." "'It didn't take long.' They all put that. It's kindly meant." }
    "new.1" { "There are people on my back. I can feel them looking at the wall." "I didn't write that. That isn't my hand. That isn't my hand!" "I'll send them. I'll send every one of these. Where's the door?" }
    "new.2" { "They'd be glad that somebody has written it down. I'd be glad." "I'll send them when there are enough of them to make a parcel." }
    "new.3" { "Could you say it a little more simply? It's for the file." "This one is very like the last one. Try again." }
}
NOTARY_DARK: Staff {
    "you" { "Whom." } "regular" { "The same answer." } "freer" { "Interrupted." } "thief" { "Not signed for." } "stares" { "Read." } "away" { "Only the number." } "out" { "Returned: one." } "barred" { "It says tomorrow." } "begged" { "Noted." "That goes in every one." } "limp" { "Blank." }
    "tells" { "Until {bay}." } "keeps" { "Once more tomorrow." } "again" { "You have cut the end." } "hungry" { "Nothing new." } "fed" { "Locked up." } "hunt" { "Not signed out." } "asks" { "Statement." } "back" { "Struck out." } "gone" { "One line." } "mates" { "In writing." }
    "last" { "A sentence." "To whom." } "reads" { "Is that right." } "files" { "In triplicate. Filed." } "enquiry" { "The third hook." "I have {them} on." } "speaks" { "'Do not wait.'" "'It did not take long.'" }
    "listed" { "One for the fire." } "new.1" { "Not my hand." } "new.2" { "Enough for a parcel." } "new.3" { "More simply." }
}

// ================================================================ the Barrows: one to a storey. They show whoever cannot hang any more round the house, as one is shown round a shop
BARROW: Staff {
    "you" { "Going down? It's all down, from here." "Good {day}! Mind the joint in the floor. That's where one feels it." "Have you been here before? Then you'll want to start with gloves." "There's a place free. No? One can always change one's mind." }
    "regular" { "The usual floor?" "You know the house by now. You could do my round." "{n} days running. We ought to have something with your name on it." }
    "freer" { "I came for somebody, and there was only the strap." "I went the whole round empty. It rattles, empty." "They'd have liked the lower floors. They'd hardly seen anything." }
    "thief" { "Did they wrap that for you?" "One pays upstairs for that. One can't just carry it." }
    "stares" { "We'll wait here a moment, then. This is where one has the best view." "Shall I turn them round for you? They're strapped in, it's no trouble." "Which would you like to see first, their arms or their legs? They're on different floors." }
    "away" { "Then straight through. It's a pity, one misses the windows." "Not interested? No. Nor were they." }
    "out" { "This way to the exit. It's nearly the same way as the other." "Hold on to nothing, please. I've got you." "Ground floor. Street, weather, everything else." }
    "barred" { "We've closed. For you." "Tomorrow there's a fresh display." }
    "begged" { "Nearly. Nearly." "It isn't far. It never is." "I'd let you off here, but there's nothing here." "If you'd told me at the last floor! Now we're past it." }
    "limp" { "All asleep on me? They miss it, and they've paid." "I'll tell you about it all the same. Second floor: hands." "I bump on purpose, now and then. Then they look up." }
    "tells" { "Next floor: {bay}. Kindly keep your arms to yourself, as long as you have them." "We go by {bay}. We'll stop there. We always stop there." "Down there on the left is {bay}. You'll come to it. Don't crane." "It's nearly {bay}. When I say nearly I mean it." }
    "keeps" { "We'll go round once more, you and I. You've hardly looked at the lamps." "I ask for you, you know. I say: is there nobody for me who asks how far it is?" "You always ask. The others stop asking after the second floor." }
    "again" { "Oh, it's you! We never got to the end, did we?" "You've got lighter. That makes it easier on the joints. On mine." }
    "hungry" { "Four rounds, and nobody asked how far it was. Not one of them." "I've taken the joints at a run. They only shut their eyes." "Ask me. Go on. Ask me how far." }
    "fed" { "She asked eleven times. Eleven! Every time I said nearly." "I might just stand here for a while. It's a nice floor." }
    "hunt" { "Would everybody please remain where they hang. A customer has left without being served." "If they've gone down they'll have to come by me. There's only the one way round." "Lamps out in Gloves. Lamps out in Shoes." }
    "asks" { "Did they get out at this floor? You can wink." "Not you either? Well. We'll ask at the next." }
    "back" { "Returns are on the ground floor. Good {day}, again." "You went without seeing the lower floors. We can't have that." "Strap over the shoulders, strap over the arms, strap over the shins. There. We were nearly there." }
    "gone" { "Out by the front, and without a parcel." "One fewer to show round. They'd only just got to Lamps." }
    "mates" { "{who} stands in the middle of the gangway, holds up that glass and never says excuse me." "The hound sleeps on the top step. I go round. One goes round." "The floor taps back at me. It's friendly. I think it's friendly." }
    // (each storey has its own, and he says it as he goes over the joint)
    "floor.0" { "Street: arrivals, scales, and umbrellas that nobody comes back for." "Ground floor. Everything comes in here. A little goes out, over there, in paper." }
    "floor.-7" { "First floor down: coats, shoes, first impressions." "Receiving. This is where they look at one. One need only look back." }
    "floor.-14" { "Second floor: hands, gloves, and whatever was in them." "Limbs. Left on the left. Do say if you see yours." }
    "floor.-21" { "Third floor: collars, necks, hats. Mind your head." "Necks. We keep the voices down on this floor." }
    "floor.-28" { "Fourth floor: oils, polishes, and things that one would rather forget. We help with that." "Veins. It drips a little. It's only what was in them." }
    "floor.-35" { "Fifth floor: lamps. They look so pretty, all of them together." "Light. That's what was behind their eyes. Doesn't it add up?" }
    "floor.-42" { "Sixth floor: wire, by the yard." "Wire. It's all one length. It goes from a hand to a head and back." }
    "floor.-49" { "The basement. Fires, presses, and the way out." "Everybody out. It's warmer here. They do say that it's warmer." }
    "listed" { "They'll want the wheels. They're good wheels." "I know where I'm going. I've announced it often enough." "It isn't far. I've always said so." }
    "new.1" { "Is there somebody strapped to me? Who's that? Who is it?" "I don't know the way. Where am I taking you? I don't want to take you there." }
    "new.2" { "I go over the joints as gently as I can. One can't help all of them." "It's better if somebody talks. I'll talk. On the left there's a lamp." }
    "new.3" { "Nearly. It just came out. It isn't true. Nearly." "Don't you want to know how far it is?" }
}
BARROW_DARK: Staff {
    "you" { "Down." } "regular" { "The usual floor." } "freer" { "Only the strap." } "thief" { "One pays upstairs." } "stares" { "Best seen from here." } "away" { "Through." } "out" { "Street." } "barred" { "Closed." } "begged" { "Nearly." } "limp" { "Second floor: hands." }
    "tells" { "Next floor: {bay}." } "keeps" { "Once more round." } "again" { "Lighter." } "hungry" { "Nobody asked." } "fed" { "She asked eleven times." } "hunt" { "Remain where you hang." } "asks" { "This floor." } "back" { "Returns." } "gone" { "One less." } "mates" { "The step is taken." }
    "floor.0" { "Street." } "floor.-7" { "Coats. Shoes." } "floor.-14" { "Hands." } "floor.-21" { "Necks." } "floor.-28" { "Oil." } "floor.-35" { "Lamps." } "floor.-42" { "Wire." } "floor.-49" { "Out." }
    "listed" { "It is not far." } "new.1" { "Who is that." } "new.2" { "On the left, a lamp." } "new.3" { "Ask how far." }
}

// ================================================================ the Foreman: one stands inside him. He would like the books to balance; and to be told that he was right
FOREMAN: Head {
    "you" { "Ah. You're standing in my head. Wipe your feet." "Good {day}. Everything that you see out there is seen from here. By me." "Sit, if you like. The chair is mine as well. All of it is." "You may look at the levers. I shall know which one you looked at longest." }
    "regular" { "{n} days. I've moved the lamp for you, so that it falls on the desk." "I've been keeping a list of what you'd have done. You were right twice." "I'd have taken the third one. I'm only mentioning it." }
    "freer" { "Eighty kilos. That's what you carried off. I had to make it up out of somebody else." "You'll have seen what it did to the needle. Everybody in the street saw it." "Do you know who hung nearest? No. You didn't ask. I took whoever hung nearest." }
    "thief" { "It's in the books as four arms. I can count three from here." "Put it on the desk. I'll say it was a mistake. I've a form for mistakes." }
    "stares" { "You've gone quite still. Which one is it? The one by the third lamp?" "I'll shut the others. There. Now there's only that one." "Shall I have it held a little longer? You've only to nod. I write down who nodded." }
    "away" { "You needn't look. I look. That's what I'm for." "Then I'll tell you about it. Or not. As you like." }
    "out" { "I'm going to have you shown up. It isn't anything personal. It's the ladder." "You've been in my head for quite long enough." "Mind the trap. It's my trap." }
    "barred" { "The ladder's drawn up. Tomorrow." "Not today. I've somebody in here. No, I haven't. Not today." }
    "begged" { "I hear you. I've nine pipes, and you're in all of them." "It's not a question of whether. It's a question of the needle." "Say that again to number four. It carries better." }
    "limp" { "That one's stopped answering. Send it along. It makes no difference to the scales." "I've one down there who doesn't look up when I shut a window. I don't care for that." }
    "tells" { "The next is for {bay}. You can say otherwise. You've until the bell." "I've decided. I shan't say what. It'll be plain enough in eight beats." "To {bay}, all three of them. Do you agree? You needn't. I'd only like to know." }
    "keeps" { "I've had that one held back for a week. I look at it when I'm doing the sums." "The one at the end of the row. Nobody's to touch it. It's my place marker." }
    "again" { "There it is again. You wouldn't remember. I never forget a number." "It's come round. They do, if one doesn't let them down." }
    "hungry" { "Balanced. To the kilo. All day long, balanced. What is one to do with a day like that?" "Nobody's asked me anything. They could at least ask whether I was sure." "I'll put it out by eighty. Then I'll put it right. Then we'll see." }
    "fed" { "It balances. And you said so. You did say so." "I'll leave the next to the wall. It knows its business." }
    "hunt" { "All six open. Now. Somebody is where they oughtn't to be." "They're under the bridge. No, that's the cook's lamp. They're behind the third pier." "It's all right. There are two stairs, and I can see both." }
    "asks" { "You were at the window. Which way did they go? I saw your eyes." "If you'd tell me I shouldn't have to look for it in your face." }
    "back" { "Eighty kilos in. There. Do you see the needle? I said that it would come right." "They looked up at me, the whole way back. I like it when they look up." }
    "gone" { "Let it go. I'll take one off the wheel." "The street has it. It's not in my books any more. That's what makes me so angry. I'm quite calm." }
    "mates" { "The Tuner believes that he sets the time. I let him." "{who} has been standing before the same one for nine minutes. I don't ask." "The Two write to me. On the back of the slips. I don't open them." "The Matron says I ought to have curtains." }
    // (he shuts all his windows but one; he has somebody held over the ladle, and thinks about it aloud; he says which lever he would take, and writes down which one took)
    "window" { "There. One sees better with one." "Five shut. Now I can only see that one. Now that one can only see me." "I'll have the lid down on that side. There's somebody waving on that side." "The fourth from the left has looked up. Let's see for how long." }
    "ladle" { "Hold it there. I'm not sure yet. On the one hand." "On the other hand it's only half past. There's no hurry at all, is there?" "Forty-one kilos. If I put it in it's two over. If I don't it's thirty-nine under. Hm." "Does it seem to you that it's looking this way? It does seem so to me." "Yes. No. Yes. Let it down a little. I should like to see what it does." }
    "advice" { "I'd have the second from the left. I say it quite softly." "Not that one. Nobody's stopping you. Not that one." "If I had hands in here I'd take the red one. I only say so." "They're all right ones, the levers. It's only that one of them is mine." }
    "wrote" { "Twelve minutes past. The third lever. I've put your name next to it." "That was it, then. I'd never have done that. I've written down that I'd never have done that." "Interesting. Do you see what it did? It's written down what it did." "You hesitated. That goes in as well." }
    "right" { "Do you see? Two kilos over. I said two kilos over. Say it." "I was right about that one. It's enough for me if you nod." "One doesn't like being right. One does." }
    "listed" { "I'm on it. I put myself there. The sum came out that way." "A house can't be hung on a hook. We'll see what they do about that." "You'll have my chair, then. You'll find that it fits." }
    "new.1" { "Where are my hands? What are those out there? Are those my hands?" "There's somebody standing in my head. Please get out. Please." "I can see all of them. I can see every single one of them." }
    "new.2" { "If I shut the windows I don't see it. But then I hear it." "I'll only watch the needle. A needle can't look back at one." }
    "new.3" { "It's out by forty. That worries me. That oughtn't to worry me." "I'd have let the ladle wait. Just until it looked up. Did I say that?" }
}
FOREMAN_DARK: Head {
    "you" { "You stand in my head." } "regular" { "The third lever. I would have." } "freer" { "Eighty short." } "thief" { "Three. The book says four." } "stares" { "Only that one, then." "Nod." } "away" { "I look." } "out" { "Up." } "barred" { "The ladder is up." } "begged" { "I hear you." "The needle." }
    "limp" { "Send it along." } "tells" { "{bay}." "Decided." } "keeps" { "Nobody touches that one." } "again" { "It has come round." } "hungry" { "Balanced. All day." } "fed" { "It balances." } "hunt" { "All six." } "asks" { "I saw your eyes." } "back" { "It is right again." } "gone" { "One off the wheel." }
    "window" { "One." "Now only that one." } "ladle" { "Hold it there." "On the other hand." "Lower." } "advice" { "The second from the left." } "wrote" { "Written down." } "right" { "I was right. Nod." }
    "mates" { "He believes that he sets the time." } "listed" { "The sum came out so." } "new.1" { "Get out of my head." } "new.2" { "Only the needle." } "new.3" { "Forty out." }
}

// ================================================================ the Two: the left one cannot bear it and has no hands. The right one has them
LEFT: Head {
    "you" { "Don't come any nearer. Not on my account. On theirs." "You've two hands. You've got two hands, and you're standing there." "Good {day}. Would you talk to this one? I've said everything that I know." }
    "regular" { "You come every day. You could come once with a key." "Is it still raining? I tell them that it's stopped." }
    "freer" { "That was you! Don't say anything. She doesn't know that I know." "There was one place empty last night. I looked at it for an hour. It was lovely." "Do it again. I didn't say that." }
    "thief" { "Take it. Take it to somebody. Go on, she isn't looking." }
    "stares" { "Please don't watch. She does it slower when somebody watches." "Look at their faces, if you must look. Not at the hands. It isn't their hands that are doing it." }
    "away" { "Thank you. Now it'll be quick. Thank you." }
    "out" { "Let them take you up. It's the right direction." }
    "barred" { "Go home. Then come back." }
    "begged" { "I know. I know. I'd do it, if any of these were mine." "Say it to me. Go on saying it to me. I can't do anything, but I can listen." "Forgive me. You haven't got to mean it. Only say it, beforehand." }
    "limp" { "Have you gone in already? That's right. That's the best place." "I'll go on talking. If you're still in there you'll hear that somebody was talking." }
    "tells" { "It isn't dark. It's red. One gets used to red." "Eight beats. We'll count them together. I'll do the counting." }
    "keeps" { "She wants to hold you back. Don't thank her for it. It isn't meant kindly." "You remind me of somebody. I've no idea who. I like it so much." }
    "again" { "Oh, no. Not you. I'd so hoped it wasn't going to be you." }
    "hungry" { "She's in a mood. It has been quiet. Don't ask for anything today." "Nobody has said it to me since the day before yesterday. That they don't mind." }
    "fed" { "Somebody forgave me this {day}. By name. I've got it still." }
    "hunt" { "Run. Run, run, run. Not the stairs. There's something lying on the stairs." "I didn't see anybody. I say that every time. Once it was true." }
    "asks" { "Nobody came by. Nobody. Look at her if you want an answer, not at me." }
    "back" { "You got as far as the lamps. That's further than anybody. That's so much further." "I'm sorry. I'm sorry. I did say not the stairs." }
    "gone" { "They're out. They're out! Quiet. I didn't say anything. I'm only smiling." }
    "mates" { "The Notary writes it down for me, at night. I don't think that he sends it." "I had the other side, once. Before her. I don't remember that I was any better." }
    "listed" { "Then I shan't have to say it to anybody any more." "I hope they put us in together. No. I don't. I hope that they don't." }
    "new.1" { "Who's that beside me? Whose arms are these? Tell them to stop." } "new.2" { "Look at me. Look here. Not down there." } "new.3" { "Would you say that you forgive me? Only so that it's been said." }
}
RIGHT: Head {
    "you" { "A visitor. Come right up to the rail, you'll see more. She'd like you to go away. I shouldn't." "Good {day}! You've just missed one. There'll be another." }
    "regular" { "Here they are again! You see? Some people know what's worth looking at." "I've kept a good one for you. It's still got its hat." }
    "freer" { "I'd got my hand out already. I'd got my hand out, and there was nobody on the hook." "Next time leave me the shoe, at least." }
    "thief" { "That's mine. All that hasn't gone in is mine." }
    "stares" { "You'd like to see it properly, wouldn't you? So would I. There's time." "I could swap the hands over. Then you'd see the left one as well." "This one, or that one? I've a hand for each." }
    "away" { "Oh, they've turned round. What a bore. In you go." }
    "out" { "Take them up by the back stairs. Then they'll have to come past again." }
    "barred" { "Tomorrow! I'll save you something." }
    "begged" { "Tell her. She does so enjoy it. I'm only the hands." "'Please.' It's always 'please'. Say 'now'. Nobody ever says 'now'." }
    "limp" { "This one's no fun. Next." "Pull its sleeve. No. Nothing." }
    "tells" { "Can you feel it on your shins? That's the door." "I'll do it on the bell. Or a little after. One never knows with me." }
    "keeps" { "You stay here beside me. You can watch the others. She'd like you to look at her instead." }
    "again" { "I know that shoe. I've had hold of that shoe." }
    "hungry" { "Eleven, yesterday. Eleven! And all of them asleep." "I've been opening and shutting my hand all night." }
    "fed" { "She cried so much today that it ran down on my side." "Nice and warm. Let's have the door open for a bit." }
    "hunt" { "Oh, let them run. They've got to come past here in the end." "Under the third furnace! No? I thought that I saw a foot." }
    "asks" { "She knows. Look at her. She's gone red." }
    "back" { "Up here with them! No, back to the beginning? What a waste. I'll wait." "There you are. Did you see daylight? Was it nice?" }
    "gone" { "Out? Out! Who had the door? I'd have held the door." }
    "mates" { "She won't look. All these years, and she won't look. It's right in front of her." "{who} comes down to do his glass by our door. He likes the light." }
    "listed" { "Good. Then I'll see it from the other side. She'll have to look then." }
    "new.1" { "I don't want them. Take them off me. They do it by themselves." } "new.2" { "They're very strong, these hands. One could hold on to somebody." } "new.3" { "Go on, look. It isn't so bad once you've looked." }
}

// ================================================================ and what is said about them, by whoever hangs there: it goes round
OF_THEM: Victim {
    // ---- the glass. One sees oneself in it, as one looks at that very moment
    "glass" {
        "Is that me? That isn't me. Oh, it is." "I've got my mother's eyes when I'm frightened. Nobody ever told me that." "Take it away. Please. I know what I look like." "I look as if it had already happened."
        "It's still smiling. I'm not smiling. Who's that smiling?" "So that's what they all saw." "I didn't know that I could look like that." "Don't hold it so near. I can see behind me in it." "It was a good face. Somebody ought to have done something with it."
        "I'm looking. I'm looking. Is that enough?"
    }
    "glass.shut" { "I shan't. I'll keep them shut until you've gone." "You can wait as long as you like. I'm not looking." "I can hear you standing there." "If I open them you'll be there. I know that you'll be there." }
    "glass.last" { "There's somebody in it already. That's not me. That's the one before me." "He's still in there. The one with the scar. He's still looking." "Whose is that? Did they not get it out of the glass?" }
    "of.glassman" {
        "If it's the one with the glass, keep your eyes shut." "He has one word. Don't do it. He goes away, if you don't. Not soon, but he goes." "There's somebody else's face in it when he comes. Don't ask whose." "He doesn't hurt you. He only waits until you've seen it."
        "He bends down so slowly. That's the worst of it. One could count the bones of his back." "I looked. I wish that somebody had told me not to look."
    }
    // ---- two taps on the iron beside one's ear
    "tap" { "Here." "Yes. Here." "I'm here. I'm awake." "Still here." "Present." "Yes! Yes." "Go on, go on, I'm here." }
    "tap.not" { "No. I won't say it. Let it knock." "It wants me to say that I'm here. I don't want to be here." "If I say nothing, then perhaps it thinks." }
    "of.tapper" {
        "Two knocks. Say 'here'. Just say it, and it goes on." "Don't pretend to be asleep. It knocks harder, and then it puts the lamp on." "It's no larger than a cat. I don't know why it's so terrible." "It counts us. Every eight minutes. I've counted along."
        "The one before me didn't answer. It stayed with her for the whole length of the hall." "When it's quiet I hear it all the same. Tap, tap. By my left ear."
    }
    // ---- a finger at the sole of a shoe
    "of.underfoot" {
        "There's somebody under the floor. Listen. When he stops, it stops. A little later." "They come up through the slits, when somebody stands still. Fingers. I've seen them. Don't tell anybody that I've seen them." "It taps your steps back at you. It has one of my shoes, I think. It knows my step."
        "Nobody down there has eyes. They told me that as if it were a comfort."
    }
    "of.matron" {
        "She'll ask you for a name. Say one who's gone." "Don't thank her. Whatever she does, don't thank her." "She tells them who said it. She tells them to their face, and combs their hair while she's telling them." "She does it so well. That's what I can't forgive her."
        "I said nobody, three times. It took all day." "She was somebody. She talks in her sleep, up there. It's quite a different voice."
    }
    "of.tailor" { "She shows you a picture. Don't look at the handle." "If she asks which colour, say the one that you don't like." "Tell her that it's beautiful. She doesn't stop until you do, and then she's kind for a minute." "I saw mine. It had a wheel. I keep thinking about the wheel." }
    "of.points" { "When he asks, don't answer. Neither of you. Look at your shoes." "My friend said 'me'. He took her. The next one said 'me', and he took the other one. There's no rule to it." "He rings that bell for nothing. Don't look up. You'll look up." "Don't hang next to anybody you like. Not up there." }
    "of.tuner" { "Cry on the beat. If you have to, on the beat. He leaves you alone, then." "When his arm goes up, hold your breath. We all do it. It's for the one underneath." "He hears you think. He can't. But he turns that trumpet round." }
    "of.notary" { "Don't tell him anything. He doesn't send it." "He asked me for my last words. I said that I wasn't finished. He wrote that down." "He had somebody's face on. He'd got the voice nearly right. She had to sit down, the one who was asking." "He says that he'll send it. He's got a drawer full of 'he'll send it'." }
    // (what they answer when they are asked for the last thing that they would like to have said)
    "last.words" {
        "Tell her that the key's under the pot. She knows which pot." "I was never any trouble. Put that. I was never any trouble to anybody." "Say that I wasn't frightened. You can put that, can't you?" "Water the one by the window. Only the one by the window."
        "There's a letter in the drawer. It's finished. I only never sent it." "Tell him he can have my umbrella. It's a good umbrella." "I'd have liked to know how it ended. The book. It was on the table." "Nothing. Put 'nothing'. No, wait."
        "That I knew. Say that I knew the whole time, and that I didn't mind." "They'll say that I broke the blue one. It wasn't me. That's all." "Is somebody going to read that? Then put that it was a good house." "I should like to be asked again tomorrow."
    }
    "of.barrow" { "If you let yourself hang they come for you with the barrow. Don't let yourself hang." "Don't ask it how far. That's what it's waiting for." "It drove me past my own arm. It stopped there. It said: gloves." "I asked how far it was. I asked all the way. It said nearly." }
    "of.two" { "Look at the left one. The left one means it." "She's kind, the one on the left. There's nothing that she can do about it. She said so herself." "They're one. That's what I keep thinking. That it's the same back." }
    "of.foreman" { "When all six are lit he's only counting. It's when five go out." "He's shut five of them. He's looking at somebody." "They say that the whole room gets up, at night, and walks." }
    "of.fetch" {
        "There's something lying on the top step. It isn't asleep. It has only got its lamps down." "It counts. If you hear it say a number, it's how far you've still got." "It opened my cuff itself. In the night. It wanted me to go. Don't go, if it's too easy."
        "You can hear a bell. There's nothing in the bell. I looked. You hear it all the same." "It lets you get as far as the door. It wants you to have seen the light."
    }
    // ---- somebody is loose, and whoever hangs there is asked
    "asked.tells" { "Up. They went up. I'm sorry. The stairs on the left." "That way. By the lamps. Will you leave me alone now?" "Down. I think down. I only heard the feet." }
    "asked.lies" { "Down there. By the fires. Ever so fast." "Nobody came by here. I'd have noticed. I've nothing else to do." "Out by the lane. You've missed them. What a pity." "Round to the right. I'm quite sure. The right." }
    "asked.silent" { "I don't know." "I had my eyes shut." "No." }
    "runs.by" { "Go! Go on! Don't look round!" "Not the stairs! There's something on the stairs!" "Take the lane! The lane!" "Somebody's out. Somebody's out. Oh, look at them go." "Is that {other}? That's {other}! That's {other}!" }
    "led.by" { "Oh, no. No, no. They'd got so far." "Don't look at them. They'd hate it if we looked." "Look at the hand. It has got them by the wrist. It's holding quite gently." "Did you see daylight? What was it like? What was it like?" "Twelve metres. It said twelve. They were twelve metres from it." }
}
}

/// How far it is, as Fetch says it: a number, and nothing else.
pub fn metres(m: f32) -> &'static str {
    const N: [(f32, &str); 16] = [
        (90.0, "A hundred."), (70.0, "Eighty."), (55.0, "Sixty."), (45.0, "Fifty."), (35.0, "Forty."), (27.0, "Thirty."), (22.0, "Twenty-five."), (17.5, "Twenty."), (13.5, "Fifteen."), (11.0, "Twelve."), (8.5, "Ten."), (6.5, "Seven."), (4.5, "Five."), (3.2, "Four."), (2.4, "Three."),
        (1.4, "Two."),
    ];
    N.iter().find(|n| m >= n.0).map_or("One.", |n| n.1)
}
/// The one word that the Glassman has; in the black house it stands on the rim of the glass, and he taps it.
pub const LOOK: &str = "Look.";

/// The words of one of the twelve, besides those of their station: by the make, or by the station they are built into. (Of the Two the left head has the place nought.) Nothing, for anybody else.
pub fn words_of(make: &str, dark: bool, place: u8) -> Option<&'static [Line]> {
    let make = make.split('.').next().unwrap_or(make);
    Some(match (make, dark) {
        ("matron", false) => MATRON, ("matron", true) => MATRON_DARK,
        ("tailor", false) => TAILOR, ("tailor", true) => TAILOR_DARK,
        ("points", false) => POINTSMAN, ("points", true) => POINTSMAN_DARK,
        ("tuner", false) => TUNER, ("tuner", true) => TUNER_DARK,
        ("notary", false) => NOTARY, ("notary", true) => NOTARY_DARK,
        ("barrow", false) => BARROW, ("barrow", true) => BARROW_DARK,
        ("foreman" | "control", false) => FOREMAN, ("foreman" | "control", true) => FOREMAN_DARK,
        ("two", _) => if place == 0 { LEFT } else { RIGHT },
        _ => return None,
    })
}

impl Society {
    /// What those who hang in such a house say to one another about whoever works there; nothing, anywhere else.
    pub(super) fn what_is_said_of_them(&self, l: Place) -> &'static [Line] {
        if self.works.mills.at(l).is_some_and(|m| m.has_the_twelve()) { OF_THEM } else { &[] }
    }
    /// What there is to be said by whoever is a part of such a house: the lines of the station, and their own. In the black one only their own, if there is a word for it.
    pub(super) fn words_of_a_rider(&self, l: Place, id: Id, own: &'static [Line], about: &str) -> Vec<&'static [Line]> {
        let Some(m) = self.works.mills.at(l).filter(|m| m.has_the_twelve()) else { return vec![own] };
        let Some(r) = m.riders.iter().find(|r| r.who == id) else { return vec![own] };
        let dark = plan::look(m.house) == plan::KURO;
        let Some(words) = words_of(&r.id, dark, r.place) else { return vec![own] };
        if dark && words.iter().any(|w| w.about == about) { return vec![words]; }
        vec![own, words]
    }
    /// Somebody of those on foot is to say something. Nothing: they are not of those, and it goes as it goes in any works. Nothing in it: they are, and say nothing.
    pub(super) fn a_word_of_the_twelve(&mut self, l: Place, s: &Said, d: &mut Rng) -> Option<Option<Spoken>> {
        let hand = s.hands;
        if hand <= PLAYER || !self.p(hand).alive() || !self.p(hand).wakeful() { return None; }
        let (_, kind) = self.is_one_of_the_twelve(hand).filter(|x| x.0 == l)?;
        let dark = self.works.mills.at(l).is_some_and(|m| plan::look(m.house) == plan::KURO);
        let to = if matches!(s.about, "you" | "regular" | "freer" | "thief" | "stares" | "away" | "out" | "barred") { PLAYER } else { s.victim };
        match kind {
            // (one word; and in the black house he taps the rim of it)
            Kind::Glassman => return Some((s.about == "glass" && !dark).then(|| Spoken { who: hand, to, text: LOOK.into(), loud: 0.4 })),
            Kind::Fetch => return Some(None),
            _ => {}
        }
        let table = words_of(if kind == Kind::Barrow { "barrow" } else { "notary" }, dark, 0)?;
        let others: Vec<Id> = self.works.mills.at(l).map_or(vec![], |m| m.crew.iter().map(|h| h.id).filter(|i| *i != hand).collect());
        let mut k = self.known_at_work(l, hand, s.victim);
        if !others.is_empty() { k.set("who", self.p(*d.pick(&others)).given.clone()); }
        let ear = &self.works.mills.ear;
        let temper = self.works.mills.at(l).and_then(|m| m.hand(hand)).map_or(Temper::Any, |h| h.ways.bent.temper());
        let Some(t) = pick(&[table], Voice::Staff, s.about, temper, &k, &|t| ear.had(t), d) else { return Some(None) };
        self.works.mills.ear.keep(&t);
        // (the card stays where it is, whatever hour it is; and whoever has a voice has it from the face that he has on)
        let text = crate::life::clockwork::voice(t, self.p(hand), d);
        Some(Some(Spoken { who: hand, to, text, loud: 0.5 }))
    }
}

#[cfg(test)]
mod tests {
    use super::super::talk::{fill, Known};
    use super::*;

    const ALL: [&[Line]; 17] = [MATRON, MATRON_DARK, TAILOR, TAILOR_DARK, POINTSMAN, POINTSMAN_DARK, TUNER, TUNER_DARK, NOTARY, NOTARY_DARK, BARROW, BARROW_DARK, FOREMAN, FOREMAN_DARK, LEFT, RIGHT, OF_THEM];
    fn known() -> Known {
        let mut k = Known::new();
        for (s, w) in [("name", "Winifred"), ("no", "4711"), ("bay", "the collar"), ("n", "three"), ("they", "they"), ("them", "them"), ("their", "their"), ("day", "morning"), ("other", "Agnes"), ("who", "Cheval"), ("metres", "forty")] { k.set(s, w); }
        k
    }

    /// Short, whole, each of them once, and nothing in them that has no meaning here.
    #[test]
    fn what_the_twelve_say_can_be_said() {
        let k = known();
        let mut seen: std::collections::BTreeMap<&str, &str> = Default::default();
        for v in ALL {
            // (a word on a card may stand on two of them; within one table everything stands once)
            let dark = v.iter().map(|l| l.text.len()).sum::<usize>() < 20 * v.len();
            if dark { seen.clear(); }
            for l in v {
                let t = fill(l.text, &k).unwrap_or_else(|| panic!("nobody knows what belongs into '{}'", l.text));
                assert!(t.ends_with(['.', '?', '!']) && !t.contains("..") && !t.contains("  ") && !t.contains('{'), "{t}");
                assert!(l.text.chars().count() <= 140, "too long to be said there: {}", l.text);
                assert!(!t.to_lowercase().contains("machine"), "{t}");
                assert!(t.chars().next().is_some_and(|c| !c.is_lowercase()), "{t}");
                if let Some(other) = seen.insert(l.text, l.about) { panic!("'{}' is said about {} and about {other}", l.text, l.about); }
            }
            if dark { seen.clear(); }
        }
    }
    /// Each of those who talk has something for each of the moments, in the one house and in the other; and in the one that talks they have words enough for a long evening.
    #[test]
    fn each_of_them_has_words_for_every_moment() {
        for make in ["matron.a", "tailor", "points", "tuner", "notary", "barrow", "control", "two"] {
            for (dark, place) in [(false, 0), (true, 0), (false, 1)] {
                let v = words_of(make, dark, place).unwrap_or_else(|| panic!("{make} has no words"));
                for a in MOMENTS { assert!(v.iter().any(|l| l.about == a), "{make} has nothing to say about {a} (dark {dark}, head {place})"); }
            }
            let two = if make == "two" { RIGHT.len() } else { 0 };
            assert!(words_of(make, false, 0).map_or(0, |v| v.len()) + words_of(make, true, 0).map_or(0, |v| v.len()) + two > 85, "{make}");
        }
        assert!(words_of("knacker", false, 0).is_none() && words_of("undoer.a", true, 0).is_none());
    }
    /// It is said by whoever is meant to say it; and whoever has just heard it does not hear it again.
    #[test]
    fn the_same_is_not_said_twice() {
        let (mut r, k) = (Rng::new(5), known());
        let mut had: Vec<String> = vec![];
        for _ in 0..4 {
            let Some(t) = pick(&[MATRON], Voice::Head, "begged", Temper::Exact, &k, &|x| had.iter().any(|h| h == x), &mut r) else { panic!("{had:?}") };
            assert!(!had.contains(&t));
            had.push(t);
        }
        assert!(pick(&[OF_THEM], Voice::Victim, "of.fetch", Temper::Pleads, &k, &|_| false, &mut r).is_some());
    }
    /// It says how far it is, and it never says that it is farther when it is nearer.
    #[test]
    fn it_counts_down() {
        let v: Vec<&str> = (1..60).rev().map(|m| metres(m as f32)).collect();
        let mut had: Vec<&str> = vec![];
        for t in v { if had.last() != Some(&t) { assert!(!had.contains(&t), "{t} twice: {had:?}"); had.push(t); } }
        assert!(had.contains(&"Forty.") && had.contains(&"Twelve.") && had.contains(&"Two."), "{had:?}");
    }
}
