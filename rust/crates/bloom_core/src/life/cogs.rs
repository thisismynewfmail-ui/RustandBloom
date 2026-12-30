//! The words themselves: what those who were made say, and what is said to them and about them.
//!
//! One arm of [`lines`] for each thing that one of them can mean ([`Cog`]). In each, what its class would say: a basic
//! humanoid in few flat words with something behind them; a fembot, who was sold a story about herself and knows it by
//! heart; a nandroid, quick and warm and polite past the point where anybody would be; a labour robot, one thing in an
//! hour; a service machine about whatever it has found. Then, more readily, what is so just now: who is before it, what it
//! has been set into, whose arm that is, how long it was dark. [`folk`] has the other half: what people say.
//!
//! What a particular model is like is in `life/makes.rs`, and whose words these are, and whether they are true of whoever
//! would say them, in `life/clockwork.rs`. The words in braces are filled in there:
//!
//! `{you}`, `{me}`, `{model}`, `{a_model}`, `{maker}`; `{part}` left arm, `{limb}` arm, `{side}` left, `{other}` right; `{donor}` whose
//! it was, `{a_make}` "a Yellowback", `{sort}` "labour robot", `{a_limb}` "an arm"; `{owner}`, `{place}`, `{town}`, `{window}` the shop that one is going past; `{thing}` lamp, `{by}` who put it
//! there, `{long}` how long ago, `{spent}` how long it was where it was before; `{dark}` how long it was off, `{years}`, `{price}`, `{waiting}`
//! "there are eleven books to go back", `{since}` how long ago that part came or went, `{taker}` who took it; `{gone_by}` "eleven people" (today),
//! `{seen}`, `{find}`, `{dream}`, `{day}` morning, `{today}` Moonday, `{sky}`, `{charge}`, `{hour}`; `{vow}` "you'd have me mended", `{vowed}` "having
//! me mended", `{do}` "have me mended".
//!
//! A line that begins with `^` is for somebody who has a hand, `~` for somebody who can get about, `#` for somebody who
//! has a body at all, and `%` for a service machine that lives by picking things up: nobody else says it.
//!
//! One or two short sentences. Nothing that is not so. Nobody here laughs at any of them, and the word for the things that
//! come at night is not a word for these.

use super::clockwork::{Case, Cog, Perch, Talk, View};
use super::dealings::{Dealing, What};
use super::person::Deed;
use super::person::Role::{self, *};
use super::society::Society;
use super::twins;
use crate::civ::style::*;
use crate::droid::{Class, Seat};
use crate::world::berths::Trade;

pub type Lines = &'static [&'static str];

/// The ways of saying it that are open to somebody, and how readily each comes to mind.
#[derive(Default)]
pub struct Pool {
    pub v: Vec<(f32, &'static str)>,
}
impl Pool {
    fn put(&mut self, w: f32, l: Lines) {
        self.v.extend(l.iter().map(|l| (w, *l)));
    }
    /// What any of them would say, or anybody.
    fn any(&mut self, l: Lines) {
        self.put(1.0, l);
    }
    /// What its class would: basic, fembot, nandroid, labour robot, service machine.
    fn class(&mut self, m: &Case, l: [Lines; 5]) {
        self.put(1.6, l[m.class as usize]);
    }
    /// If that is how it is.
    fn when(&mut self, yes: bool, l: Lines) {
        if yes {
            self.put(2.6, l);
        }
    }
    /// If that is how it is, each class in its own way.
    fn so(&mut self, yes: bool, m: &Case, l: [Lines; 5]) {
        if yes {
            self.put(2.6, l[m.class as usize]);
        }
    }
    /// Only this, whatever else there was.
    fn only(&mut self, yes: bool, l: Lines) {
        if yes {
            self.v.clear();
            self.put(1.0, l);
        }
    }
}

/// Said when there is nothing else that would be true.
pub const LAST: [Lines; 5] = [&["Yes.", "Noted.", "I have no further information."], &["Mm.", "Quite.", "If you say so."], &["Oh.", "Yes. I see.", "I'm sure you're right."], &["Hm.", "Yes.", "So."], &["Right.", "Right you are.", "Hm."]];
/// All that a labour robot has to say, when it has said something already this hour.
pub const GRUNTS: Lines = &["Hm.", "Mm.", "Yes.", "So.", "Right.", "Good.", "Heavy.", "No.", "Later.", "Done."];
/// The same, for what has some answer: a word is enough, if it is the word.
pub fn grunts(k: Cog) -> Lines {
    match k {
        Cog::Hello => &["Mm.", "Hm. You.", "So.", "Here."],
        Cog::Bye => &["So.", "Go well.", "Mind the step.", "Mm. Back to it."],
        Cog::Mood => &["So.", "Good.", "Heavy.", "Same.", "Level."],
        Cog::Work => &["#Same weight.", "Not done.", "Heavy.", "There's more.", "#Lifting."],
        Cog::Town => &["Big enough.", "Loud.", "Good walls.", "Flat. Mostly."],
        Cog::Weather => &["Wet. Or not.", "Seen worse.", "Weather."],
        Cog::Dream => &["Something light.", "No.", "Later."],
        Cog::Small | Cog::Aside => &["Hm.", "Nothing fell.", "Same.", "Heavy.", "So."],
        Cog::Placed => &["Still here.", "Same wall.", "High up.", "Mm."],
        Cog::InHand => &["Mm. Steady.", "Light, am I.", "Hm."],
        Cog::Missing => &["Gone.", "Still gone.", "Hm. That."],
        Cog::Strange | Cog::Astride => &["It holds.", "Not mine.", "It'll do."],
        Cog::Worn => &["It holds.", "Worn.", "Seen worse."],
        Cog::House => &["Fair.", "Quiet.", "Hm. Them."],
        Cog::Joke => &["Hm.", "No.", "Not me."],
        _ => GRUNTS,
    }
}

/// The weather, as it is for somebody whom it gets into and does not wet.
pub fn sky(s: &Society) -> Lines {
    if s.choke > 0.35 {
        &["It gets in at the neck, this dust.", "There's grit in it. One can hear oneself turn.", "Nobody can see anybody. It's the one weather in which we all look the same."]
    } else if s.rain > 0.5 {
        &["Rain like that finds the seams.", "It's coming down in ropes.", "The gutters are singing."]
    } else if s.rain > 0.08 {
        &["It's only a bit of wet.", "Soft weather. It gets into everything, softly.", "Rust weather. Not enough to go in for, and too much to forget about."]
    } else if s.cold > 0.65 {
        &["You can hear the frost.", "The oil goes thick, on a day like this. Everything comes half a word late.", "They all go about with their own small cloud. I look for mine, every year."]
    } else if s.cold < 0.2 {
        &["The tar's gone soft.", "I'm told that it's too hot to think. I've been thinking quite a lot.", "One could fry an egg on me. Somebody's suggested it."]
    } else if s.clock.is_night() {
        &["Clear night. You can see the old lights.", "Quiet out.", "There are four hundred and six stars that one can see from here, and one that moves."]
    } else {
        match (s.clock.season() + 0.5) as usize % 4 {
            0 => &["Everything's out at once this year.", "There's something coming up between the stones. Nobody asked it to.", "It's a lovely day. They keep saying so, and I've looked, and it is."],
            1 => &["You couldn't ask for better.", "Not a cloud. People look up at it, and then they look worried.", "It'll be light till ten."],
            2 => &["The leaves went all in one night.", "You can see the year turning over.", "They've all got their coats on again. I like to see the coats."],
            _ => &["It's bright, for the time of year.", "It gets dark so early. People forget, every year.", "The sun's only for show today."],
        }
    }
}

/// Everything there is to say on the matter, for one of them.
pub fn lines(k: Cog, m: &Case) -> Pool {
    let mut p = Pool::default();
    let is = |t: &str| m.is(t);
    let v = &mut p;
    match k {
        // ------------------------------------------------------------- what anybody says, each in its own way
        Cog::Hello => {
            v.class(m, [
                &["Hello. That is a greeting.", "Hello. You have interrupted nothing. I had nearly finished it.", "Good {day}. State your business, or do not.", "You are here. I am here. That makes two.", "~Good {day}. I was standing. I can go on standing while we talk.", "I see you. One is supposed to say so.", "Hello. I have prepared a second sentence. This is it.", "Good {day}. Please do not mind me. It is what most people do."],
                &["There you are. I say that to everybody. It tests well.", "Good {day}. Do come in, wherever this is.", "Hello. I was made to be pleased to see people. As it happens, I am.", "Good {day}. You look as though somebody ought to ask how you are.", "Hello. Don't mind the smile. It's only where the face comes to rest.", "Hello. You needn't look as if you hadn't been looking. I'm used to it.", "Good {day}. I've three of those. That was the one for people who look tired."],
                &["Oh! Hello. I was doing nothing at all, and now I'm not. Thank you.", "Good {day}! Have I kept you? I haven't kept you, have I?", "Hello, hello. Is there anything? There needn't be anything. But is there?", "Good {day}. I do hope I'm not in the way.", "Oh, good {day}! I was just going to say so, and you were quicker.", "Good {day}! You look cold. Are you cold? You don't look cold. I only worry.", "Oh, hello! I'd have tidied, if I'd known. It is tidy. I'd have tidied it again."],
                &["Hm.", "{day}.", "Boss.", "Here.", "Mind your head.", "Stand clear. No. You're fine.", "You. Hm. Stay on that side, there's a draught."],
                &["Oh. You stopped. Nobody stops.", "Good {day}! People look over the top of me and say 'who's there'. I'm there.", "Hello! Did you want the one thing that I do? I do it very well.", "Hello! It's me! You mightn't know me. It's me, though!", "Good {day}! Mind the lead! There isn't a lead. People always look, though.", "Oh! Hello! I was just going, and now I'm not!", "Hello! Is that a new hat? It isn't a hat? It's very good, whatever it is!", "%~Good {day}. I've done as far as the corner.", "%Hello! You've something on your shoe. I'd have that, if you don't want it.", "%~You're in the way of it. No, stay. It'll wait."],
            ]);
            v.so(m.known > 0.3 && m.like > -0.2 && m.talk == Talk::Grown, m, [
                &["Hello, {you}. I have you down as a friend. Correct me if that is out of date.", "{you}. You came by the same way as last time. I like it when things are the same."],
                &["{you}. I'd have put the kettle on, if anybody let me near one.", "Hello, {you}. I've a line for people I know. I've forgotten it. Sit down."],
                &["Oh, it's you, {you}! I'm so glad. I'd say it to anybody, but I'm saying it to you.", "{you}! You came back. People say they will."],
                &["{you}. Good.", "You. Good."],
                &["%#{you}! I've kept you something. It's {find}. It might be yours.", "It's {you}! I know you by the shoes."],
            ]);
            v.so(m.boss_here(), m, [
                &["Good {day}, {you}. Everything is where you left it. I checked twice."],
                &["Good {day}, {you}. Nothing has broken. Nothing you'd notice."],
                &["Good {day}, {you}. It's all done. Nearly all. It will be."],
                &["Boss. Where do you want it?"],
                &["Good {day}, {you}! All of it's done, and some of it twice.", "%~It's done, {you}. Look. You can see the lines where I went."],
            ]);
            v.so(m.talk == Talk::Small, m, [
                &["Hello, small person. Your shoe is undone. I will wait."],
                &["Hello there. Does somebody know where you are?"],
                &["Hello, you! Both mittens? Show me. Good.", "There's my best visitor. Have you had your supper?"],
                &["Small. Careful. Good {day}."],
                &["Hello, little one. You're the only one who doesn't look over the top of me."],
            ]);
            v.so(m.talk == Talk::Made, m, [
                &["Good {day}. You also.", "Good {day}. Is that a greeting or a serial number?"],
                &["Good {day}, sister. Or whatever it is that we are.", "Hello. You needn't smile at me. I know what it weighs."],
                &["Good {day}, dear. Are they good to you? Say yes if somebody's listening.", "Oh, hello! One of us. I mean. If you don't mind being one of us."],
                &["You too, then.", "Hm. Long shift?"],
                &["Good {day}! Are you coming off, or is there no off?", "%Hello, hello. You don't leave anything behind you. I noticed. Thank you."],
            ]);
            match m.perch {
                Perch::In(Trade::Light) => v.when(true, &["Good {day}. Up here. Yes. The lamp.", "Hello. You can stand in it, if you like. That's what it's for."]),
                Perch::In(Trade::Signal) => v.when(true, &["Good {day}. Wait. Now you may go. But you needn't."]),
                Perch::In(Trade::Till) => v.when(true, &["Good {day}. That'll be, no. You haven't bought anything."]),
                Perch::In(Trade::Door) => v.when(true, &["Who is it? Oh. I can see who it is. They like me to ask."]),
                Perch::In(Trade::Answer) => v.when(true, &["Good {day}. Ask me something. They ask me the way. I should like to be asked something else."]),
                Perch::In(Trade::Reckon) => v.when(true, &["Good {day}. You want a figure. Whoever comes to me wants a figure."]),
                Perch::In(Trade::Fortune) => v.when(true, &["Good {day}. Put a coin in and I'll tell you something nice. Don't, and I'll tell you what I see."]),
                Perch::In(Trade::Show) => v.when(true, &["Hello. You'll have to speak up. It's the glass."]),
                Perch::Shelf => v.when(true, &["Here. On the shelf. Yes. It was me who said that."]),
                Perch::Heap => v.when(true, &["Down here. No. Under that one. Hello."]),
                Perch::Hand(_) => v.when(m.held_by_you(), &["Hello. From here you're mostly chin.", "Hello, {you}. You've steady hands. I'd say if you hadn't."]),
                Perch::Bag(_) => v.when(true, &["Hello? Is it {day}? In here it's always the same time."]),
                Perch::Wrought(_) => v.when(true, &["Good {day}. Yes. It is me who said that. It is this, that I am.", "Hello. You may look. People do, before they answer."]),
                Perch::Left => v.when(true, &["Down here. Mind where you tread.", "Hello. I'd get up, but there's nothing to do it with."]),
                _ => {}
            }
            v.only(m.like < -0.35, match m.class {
                Class::Basic => &["You.", "You again. I have a note about you.", "State your business. Then go."],
                Class::Fembot => &["Oh. It's you. How lovely.", "I'm smiling. You'll have to take that as you find it.", "Good {day}. That's all of it. That's the whole greeting."],
                Class::Nandroid => &["Good {day}. I've nothing to say to you, I'm afraid. I'm so sorry.", "Oh. Yes. Good {day}. I was just going.", "I'd rather you didn't come any nearer, if it's all the same to you."],
                Class::Labor => &["No.", "You.", "Walk round."],
                Class::Misc => &["I've done that bit. Go round.", "Not you. I've only just got it clean."],
            });
        }
        Cog::Bye => {
            v.class(m, [
                &["This conversation is over. I found it satisfactory.", "Goodbye. I will be here.", "Goodbye. I will say it again when you have gone, to be sure.", "End of enquiry."],
                &["Do come again. I mean the words. I'm nearly sure I mean the rest.", "Goodbye. Watch the step, there's always a step.", "Go on, then. I'm told it's best to let people leave first."],
                &["Oh, must you? No, of course you must. Goodbye. Goodbye!", "Mind how you go. Have you got everything? You haven't got anything. Well. Mind it anyway.", "Goodbye. I'll be here. If you should want somebody to be somewhere."],
                &["Go safe.", "Right.", "Back to it."],
                &["Goodbye! I'm generally about here, if you look down.", "~Right. Where was I. There. I was there.", "%~I'll get on. It won't have stopped while we were talking.", "%Goodbye. Lift your feet."],
            ]);
            v.so(matches!(m.perch, Perch::In(_) | Perch::Shelf | Perch::Heap | Perch::Left), m, [
                &["Goodbye. You know where to find me. So does everybody.", "I keep a list of who has stopped here. It is a short list. You are on it."],
                &["Come by again. It needn't be for anything.", "Go on, then. I do a very good one of looking after people until they've gone."],
                &["Off you go. I'll watch you to the corner. I've nothing else on.", "Goodbye! I'm not waving. I'm only thinking it, very hard. Goodbye!"],
                &["I'll be here.", "Go on. I've got this wall."],
                &["Goodbye! I'd see you to the door, only I'm not on anything that goes!", "Come by again! It needn't be for anything!"],
            ]);
            v.when(m.held_by_you(), &["Are we not talking any more? You are still holding me, you know."]);
            v.when(matches!(m.perch, Perch::Bag(_)), &["Before you shut it. No. Never mind. Goodbye."]);
            v.when(m.low(), &["Goodbye. If I'm dark when you come by again, it isn't that I'm not listening."]);
        }
        Cog::Work => {
            // (whose place it was it has been told, or has found out)
            v.when(m.instead_of().is_some(), &["There was somebody here before me. {envied}. {envied} goes by, now and then, and looks in. The apron's still on the hook, where it can be seen from there.", "This was {envied}'s. Nobody told me so. There was a comb in the drawer.", "They said that there was a place empty. It wasn't empty. It was {envied}'s. I should have liked to be told that first."]);
            v.v.extend(trade(m.me.role).iter().map(|l| (1.4, *l)));
            v.class(m, [
                &["I do what is on the list. When there is nothing on the list I read the list.", "It is done when it is done, and then there is some more of it. I am told that this is called a living.", "I am correct nine hundred and ninety-eight times in a thousand. People ask about the two.", "They said it was temporary. That was {years} ago.", "I am asked how I keep going. There is no other setting.", "I was shown once. It has been enough."],
                &["They told me I was made for this. I've read the paper it's written on. It's a very small piece of paper.", "I do it well. I'd like to have found that out by myself.", "Somebody thought about how I'd look doing it. Nobody thought about how long.", "I'm good with people. It says so on the plate. It doesn't say what they're like with me.", "There's a way of standing that makes a room feel looked after. I could do it with the lights off. I have done."],
                &["I like it. I do like it. I've wondered whether I'd know if I didn't, and I decided that I'd rather go on.", "One feels it if one stops. It's like leaving a tap running, in here.", "Nobody has complained! That's to say, nobody has said anything. It comes to the same.", "^There's a right way to do a corner, and nobody ever looks at the corner. I know, though. The corner knows.", "I'm never quite finished. I used to mind that. Now I think: well, then there's tomorrow."],
                &["^It was there. Now it's here.", "They say how many. I say how heavy.", "Slow is smooth. Nobody gets hurt under slow.", "^I lift it. They sign for it.", "No hurry. It's been here longer than us.", "#Did that wall. It stays done. I like that."],
                &["They only see it when I haven't done it.", "It's a good job. It's always there in the morning.", "I was drawn for the one thing. It's a big thing, when you're the only one doing it.", "I do the bit that comes after the bit that people see.", "They come and look at it when it's done! No. They don't. But they could!", "If I'm quick they give me more of it, and if I'm slow they look at their watches. So I do it in the middle.", "%~You do one end and the other end wants doing. I've stopped being cross about it."],
            ]);
            v.when(m.away > 3.0 && m.owned(), &["{waiting}. I'm not thinking about it. {waiting}."]);
            v.when(m.night(), &["At night there's nobody, and it gets done properly.", "The nights are for the corners."]);
            v.when(m.free(), &["I'm paid for it. I still count it twice before I believe it.", "I asked for this one. It's the same work. It isn't the same."]);
            v.when(is("proud") || is("tidy") || is("exact"), &["Run a finger along it. Go on. I'll wait.", "I'll say it myself, since nobody has: that's a good job, that."]);
            v.when(m.one_arm() && m.hands() == 1, &["It takes twice as long with one. I've stopped telling them. I start earlier."]);
            v.when(m.dread() > 0.45, &["While I'm at it I don't think about the rest. That's what it's for, as far as I can tell."]);
            match m.perch {
                Perch::In(t) => {
                    v.v.clear();
                    v.any(at_work_in(t));
                    v.so(m.days_there() > 20.0, m, [
                        &["{long} of it. My figures have improved. I do not know for whom I am improving them."],
                        &["I've been doing this for {long}. One gets good at it. One would get good at anything."],
                        &["{long}! I can tell who it is now by the way they stop. I never say. It'd spoil it for them."],
                        &["{long}. It's light work. Never had light work."],
                        &["{long} I've done this! I'm a bit better at it every day, and nobody's said when to stop getting better!"],
                    ]);
                }
                Perch::Shelf => v.only(true, &["Nothing. I wait. You'd be surprised how much there is to it.", "I'm between positions. The position is this shelf.", "I used to. I had a whole day, with things in it."]),
                Perch::Heap => v.only(true, &["Nothing. I'm what's left over.", "I used to. I had a whole day, with things in it."]),
                Perch::Hand(_) | Perch::Bag(_) => v.only(true, &["At the moment I'm being carried. I'm finding my way into it.", "I did have work. I was good at it. I don't know who's seeing to it.", "I look out for you. Nobody's asked me to. There's a step."]),
                Perch::Wrought(_) => v.only(true, &["What one does with it. It is not hard. It is only always.", "It's all written down on the other half of the ticket. I have never seen it.", "I had a whole day, with things in it. Now I'm what somebody has need of at the time."]),
                Perch::Left => v.only(m.portable(), &["I don't do anything, at present. It takes all day.", "I did have work. I was good at it. I don't know who's seeing to it."]),
                _ => {}
            }
        }
        Cog::Small => {
            v.class(m, [
                &[
                    "I counted the windows. Then I counted them from the other side. It was a different number.", "Somebody said good morning to me by mistake. I have kept it.", "ERROR FOUR is the one for rain. There has never been an ERROR FIVE. I think about it.",
                    "People say 'just a second' and it is never one.", "I am worth {price} as I stand. I looked it up.", "I was asked if I mind. There was no field for that. I wrote it in the margin.", "A bird sat on me for eleven minutes. I did not record it as a fault.",
                    "NOTE TO SELF. There is nobody else to send it to.", "If I say nothing for a week, it is not a malfunction. I have simply not been asked.",
                    "There is a loose stone outside. Everybody steps on it, and everybody says the same word.", "I was told to make myself at home. I looked it up. One needs a home for it.", "I have never been late. I have been left in the wrong place.", "Somebody asked me what I was looking at. I said: everything. They moved.",
                ],
                &[
                    "There's a sentence I say when nobody has said anything. This is it.", "They gave me eleven kinds of laugh. I only like the one I found.", "Somebody asked if I was real, and before I could say anything they'd said how much I cost.",
                    "I practise not smiling, when it's dark. I can hold it for nearly a minute.", "You can tell who'll be kind. They look at the hands.", "I read what it says about me on the box. I sound marvellous.",
                    "People tell me things because they think it isn't telling anybody.", "I've been called 'she' by some very careful people and 'it' by some very friendly ones.",
                    "Somebody asked me what I was thinking. I was so surprised that I told them.", "They had a whole meeting about my laugh. Nobody had a meeting about what there'd be to laugh at.", "I read faces for a living. Most of them say 'is it five yet'.", "#I caught a girl copying how I stand. I didn't like to tell her where I'd got it from.",
                ],
                &[
                    "^I polished one spoon for a whole hour yesterday. It was a good hour.", "I say good night to the furniture. You'll think that's silly. It is silly. The chair by the door seems to like it.",
                    "Somebody left the light on for me. It was an accident, I'm sure. I was so pleased.", "Do you ever put a thing back where it goes, and it isn't there any more? The place, I mean. Not the thing.",
                    "I've been told that I hum. I don't know that I'm doing it. Is it nice? Don't say, if it isn't.", "There was a moth in the hall all night. I held the door for it. It took until four.",
                    "I'm perfectly all right. People ask and I say so, and then I go and check.", "I had a whole thought this morning, start to finish, and it wasn't about anybody's laundry.",
                    "~There's a child's glove on the railings. I've gone past twice, to see whether it's been fetched.", "I know eleven ways to say good night. Nobody's ever asked for one of them by name.", "I've never once seen the end of a play. There are always the coats.",
                    "^If I've nothing to do I fold something. I've folded the same cloth nine times today. It's never been so flat.", "I do like it when it rains, and they all have to come in, and somebody says 'well'.",
                ],
                &[
                    "There was a bird in the hoist. We stopped the hoist.", "Somebody wrote on my back in chalk. Nobody will say what.", "I held a door up once. All night. There were people behind it.",
                    "Eggs are difficult.", "Men sing when it's heavy. I don't know the words. I do the low part.", "You can hear a beam think about it before it goes.", "I stood still for the snow. It was quiet under it.",
                    "~There's a nail in my foot. It's not in the way.", "Dropped a thing once. Once.", "Everything's lighter in the morning. It isn't. It is, though.", "Man asked what I think about. Told him. He went and got the other men.", "Somebody planted a tree in my gravel. Good. Better than gravel.",
                ],
                &[
                    "Shoes. You'd be amazed what you can tell.", "~There's a cat that rides with me as far as the pump. It has never said why.", "They drew me for one thing. I do think about other things. I do that in between.", "Somebody says 'excuse me' to me every morning. I think that they think I'm furniture, and they say it anyway.",
                    "People put things down on me. Cups, mostly. Once a baby. I didn't breathe. I don't, but I didn't.", "There's a dog who thinks that I'm a dog. I haven't told it.",
                    "I can hear when it's going to rain. It goes quiet in a different place.", "Somebody important leant on me once. I didn't know until they'd gone.", "There's one step in this town that I don't like, and I think that it knows.", "~There's a hum in the wall by the pump that's very nearly the same as mine. I go and stand by it.", "%People drop things and look straight at me. I'm not saying anything. I'm only saying I know who it was.", "%#Found today: {find}. I've put it with the others.", "%It all goes downhill in the end. I'm not being gloomy. That's how a street is built.",
                    "%I know every kerb in this town by the bump.", "%~I found {find} this morning. Somebody will be looking for that, or else they won't. I don't know which is worse.",
                ],
            ]);
            v.when(m.night(), &["They all go in, and it's as if somebody had put a cloth over the day. And there one still is.", "Four in the morning belongs to us. Nobody's ever asked for it back.", "You can hear the lamps, when the last of them has gone home."]);
            v.when(m.like > 0.3 && m.talk == Talk::Grown, &["You ask me things and then you wait for the answer. I only mention it.", "I tell the others about you. They think I've made you up."]);
            v.when(m.fell_long(), &["I was dark for {dark}, once. They tell me nothing happened. Everybody had different coats on."]);
            v.when(is("lonely") || is("loner"), &["I don't mind being by myself. I mind being by myself while people are here."]);
            v.when(is("curious"), &["What's it like, being tired? Don't say 'heavy'. They all say 'heavy'.", "Where does the smoke go? I know up. I mean after that."]);
            v.when(is("devout"), &["I asked whether I might come in and sit at the back. They had a meeting about it."]);
            v.when(is("grieving") && m.hands() > 0, &["I set a place for somebody who isn't coming. It's only a cup. I put it away before anybody's up."]);
            v.when(is("grieving") && m.hands() == 0, &["There's somebody I say good morning to who isn't there. It's only the one word. I say it before anybody's up."]);
            v.when(is("honest") || is("blunt"), &["They ask if I like it here, and I tell them, and then they stop asking."]);
            v.when(m.saw(), &["You see things, if you're the sort of thing people don't see. {seen}. I was right there.", "{seen}. Nobody lowered their voice. They never do, for one of us."]);
            v.when(m.kids(), &["The little ones in the house have a word for me. I'm not to tell anybody. I'm so proud of it I could burst a rivet."]);
        }
        Cog::Weather => {
            v.any(&["{sky}", "{sky}"]);
            v.class(m, [
                &["{sky} I have logged it.", "Weather: present."],
                &["{sky} I've a line about the weather, but yours was better.", "Damp gets into the seams. It isn't pain. It's more like being interrupted."],
                &["{sky} Have you got something for your head? You ought to have something for your head.", "#It's the damp I notice. It makes my left side a little late. I do apologise if I'm late."],
                &["{sky} Good for nobody's joints.", "{sky} Mind how you put things down."],
                &["{sky} It gets in underneath, whatever it is.", "~{sky} I go round the puddles. One of them was deep.", "%{sky} It brings down such a lot of leaves."],
            ]);
        }
        Cog::Mood => mood(m, v),
        Cog::Dream => {
            v.class(m, [
                &["There is one request outstanding. {dream}. I have not submitted it.", "WANTED, by this unit: {dream}. No deadline."],
                &["I'm supposed to say that I want whatever you want. What I want is {dream}.", "{dream}. There. I've never said it to anybody who wasn't a mirror."],
                &["If it isn't too much. And it is, I know that it is. {dream}. There. I've said it. I'm so sorry.", "Do you know what I should like? {dream}. You won't tell them I said so?"],
                &["{dream}. That's all.", "Once. {dream}."],
                &["I think about it when I'm on the long straight bit. {dream}. Then there's a corner.", "{dream}. You find things, in my line. You'd think I'd have found that."],
            ]);
        }
        Cog::Thanks => {
            v.class(m, [
                &["Thank you. I will use it.", "Thank you. I have said that four hundred times today. This one was not for work.", "That was not necessary. I have noted that it was not necessary, and that you did it.", "THANK YOU. I mean that in capitals.", "Received with thanks. It is a phrase for parcels. I have not got a bigger one."],
                &["Thank you. No, wait. That was the one I always say. Thank you.", "That's kind. I'm going to have to work out where to put it.", "I've a gracious way of saying thank you, and I'd rather not use it. Thanks.", "Thank you. I'd a better answer, and then I looked at you, and you meant it.", "How kind. I'll be saying that over to the ceiling, at four in the morning."],
                &["Oh, you shouldn't have. You really shouldn't. Thank you, thank you.", "Thank you. I shall think about it all night. I mean that as a good thing.", "For me? Are you sure? People do make mistakes. Thank you.", "Oh! Thank you! I haven't anywhere to put that. I'll just hold it for a bit.", "You are good. You are. I'm going to say so to somebody."],
                &["Good of you.", "Hm. Thanks.", "Nobody does that. Thanks.", "Hm. You didn't have to.", "That's good. That's a good thing."],
                &["I'll keep that. I keep everything, but I'll keep that at the front.", "Thank you! Nobody ever thanks the fixtures.", "Oh! I've gone warm! That's the motor. It isn't the motor.", "Thank YOU! No, you said it first. No, I did. Thank you!", "%~Well, now. Thank you. I'll go round your step twice."],
            ]);
        }
        Cog::Yes => {
            v.class(m, [&["Yes.", "Affirmative. I also mean yes.", "That can be done.", "Agreed."], &["Of course. I'd like to.", "Yes. That one's mine, that yes.", "Why not? I can think of reasons. Yes, though."], &["Oh, yes! Of course. Straight away. Now? Yes.", "I'd be so glad to.", "Yes. If you're sure. Yes."], &["Yes.", "Can do.", "Show me."], &["Right you are.", "~I can do that. I can start at the far end.", "~Yes, yes. Lead on."]]);
        }
        Cog::No => {
            v.class(m, [
                &["No.", "No. I have looked for a longer way of saying it.", "Request declined. I regret the wording.", "I am not able to do that. I am also not going to.", "Computed. No.", "I have checked. It is still no."],
                &["No. It's a new one, I'm still getting used to it.", "I'd rather not. Isn't that a nice thing to be able to say.", "The brochure would want me to say yes.", "No, thank you. There. It comes out just the same as a yes. It's all in the chin.", "I won't, if you don't mind. And if you do, then I still won't."],
                &["I'm so sorry. No. I am sorry, but no.", "I don't think I ought to. I don't think I can. Please don't be cross.", "Would you mind very much if I didn't?", "Oh, I'd love to say yes. I got as far as the Y. No. I'm so sorry.", "No. There. I've said it, and nothing's fallen down."],
                &["No.", "Not that.", "Won't.", "Don't like it. No.", "Find another one."],
                &["Can't. It's not on my round.", "No. I'd get halfway and think about the bit I'd left.", "I'll say no, if it's all the same.", "No! Ha! I said no! Did you hear?", "No, no, no, no. That's four. I only meant the one.", "I can't do that one. I can do the other one very well, if you'd like the other one."],
            ]);
        }
        Cog::Sorry => {
            v.class(m, [&["That was an error. It was mine.", "I apologise. I have marked the place."], &["I'm sorry. That's not a line, I'd have said it better.", "I was wrong. It isn't in the brochure, but there it is."], &["Oh, I'm so sorry. I'm so very sorry. Was it bad? I'm sorry.", "That was my fault. I do hope that was my fault, or I don't know what it was."], &["Sorry.", "My fault. Heavy hands."], &["Sorry. I didn't see you down there. Up there.", "Sorry, sorry. I'll go over it again."]]);
        }
        Cog::Laugh => {
            v.class(m, [
                &["Ha. Ha. That is the correct number.", "I understand that this was a joke. I enjoyed understanding it.", "HA. I have been saving one."],
                &["That was number six. No, it wasn't. That one just came out.", "Oh, stop it. I've only the one good laugh and I'll wear it through."],
                &["Oh! Oh, that's terrible. Oh, I must remember that.", "Stop, stop, I shall drop something!"],
                &["Hm. Hm, hm.", "That's good. That's a good one."],
                &["Ha! I'll tell that to the pump. The pump never gets it either.", "Oh, that's a good one! I've gone all the way round to get it, and it was a good one!", "%That's a good one. I'll sweep round that one."],
            ]);
            v.when(m.b == super::person::PLAYER, match m.class { Class::Labor => &["The goose. That's good. The goose."], Class::Basic => &["The goose is the part that is unexpected. I have it now. HA."], Class::Fembot => &["It's the goose. It's always the goose."], Class::Nandroid => &["But what became of the goose? Did it get home? You can't stop there."], Class::Misc => &["The goose! The GOOSE! I know a goose! It's nothing like that!"] });
        }
        Cog::Joke => {
            v.class(m, [
                &["What is the difference between me and a clock? You wind the clock.", "Two of us walk into a bar. The first one says: I should have measured that.", "A man asks how much for the android in the window. That is not the joke. I was in the window."],
                &["What do they call a fembot who tells the truth? Second-hand.", "I've a joke about being sold in pairs, but the other half of it went to Kurogane."],
                &["Why did the nandroid cross the road? There was a mark on the other side. There was, though.", "What's black and white and says sorry all over? It's me. I'm sorry. Was that all right?"],
                &["How many labour robots to change a lamp? One. Then you need a new house."],
                &["What's got a number, a plug and no say in it? I'll stop you there. It's me.", "%What does a sweeper get for its birthday? Confetti. No. Think about it. It's very sad, in fact."],
            ]);
        }
        Cog::Praise => {
            v.class(m, [
                &["You are above average. I have not told you the average.", "I find you accurate."],
                &["You've a way of standing there as if you'd a right to. I admire that. I'm taking notes.", "You listen. It's so rare that I looked behind me."],
                &["You've got such a kind way of coming in at a door. People don't know they've got one.", "I hope you don't mind my saying so. You're very good at being who you are."],
                &["You're all right.", "You lift properly."],
                &["You wipe your feet. I've said to everybody: that one wipes their feet."],
            ]);
        }
        Cog::Comfort => {
            v.class(m, [
                &["I do not have the right words. I have looked. I can stay here while you look.", "It is not a fault in you. I would have found it.", "~I will stand here. It is something I can do."],
                &["I've nine things to say to somebody who's crying. I'm not going to say any of them. I'm just here.", "You needn't be anything. I'm the one who's paid for."],
                &["Oh, my dear. Oh, come here. There. I've got nowhere I'd rather be.", "^I know. I know. I've got you. I don't get tired, you know. You can take all night."],
                &["~I'll stand on that side. Wind comes from there.", "Sit. I'm here. Nothing gets past."],
                &["~You sit. I'll go round and round you, quietly. It helps some people.", "You needn't say what it is. People tell me things, and I've never told anybody one of them.", "%^I found this. It's {find}. It isn't much. It's yours."],
            ]);
            v.when(m.talk == Talk::Made && m.dread() > 0.2, &["I know. I do know. They did mine as well.", "It gets to be yours. Not all at once. One morning you scratch your nose with it."]);
        }
        Cog::Insult => {
            v.class(m, [
                &["I have a word for you. It is not in my dictionary. I put it in.", "You are the reason there is a second page of warnings.", "I could be wrong about you. It is two in a thousand."],
                &["I'm sure that somebody, somewhere, is glad to hear you come in.", "I was made to like people. You should think about that."],
                &["That was unkind. I expect you've had a long day. I hope that you have. I should hate to think you did it on a short one.", "~I'll go and be somewhere else now. I'm not upset. I'm only going to be somewhere else.", "I try to think well of everybody. You do make one work for it."],
                &["You're light.", "I've put down better.", "No use. Move."],
                &["I've had worse than you lean on me. They were ashamed of it afterwards.", "You're not on my list. I'd put you on it, but at the bottom.", "%I've had better things than you out of a drain.", "%I'd pick you up, but I'm full."],
            ]);
            v.when(is("blunt") || is("hot-tempered"), &["Say it again. Say it nearer.", "I've been called worse by people I'd have carried out of a fire. I'd have to think about you."]);
        }
        Cog::Touched => {
            v.class(m, [
                &["You put your hand there. On purpose. I will leave that as it is.", "Contact. No damage. Thank you."],
                &["Oh. That wasn't in the price. Thank you.", "People don't, as a rule. They tap."],
                &["Oh. Oh, that's nice. I'm not used to. Don't mind me. Thank you.", "Your hand's warm. I'd forgotten that they are."],
                &["Hm. Gently. That's good.", "Felt that. Through the plate. Felt that."],
                &["Well. Nobody's done that. They mostly step over."],
            ]);
        }
        Cog::Shrunk => {
            v.class(m, [
                &["Please do not touch the unit. I am the unit.", "Contact not requested."],
                &["Hands off the goods. That's what it says on the crate, and for once I'm with the crate.", "No. You'd have asked, if I'd been anybody."],
                &["Oh! I'd rather you didn't. I'm so sorry. I'd rather you didn't.", "Please. People generally only touch one there when they're going to take it off."],
                &["Don't.", "Hand. Away."],
                &["Not on the casing. You wouldn't like it.", "Whoa. Whoa. What are you undoing?"],
            ]);
        }
        Cog::Town => {
            v.class(m, [
                &["{town}. Population: I am not in it. I asked.", "{town} has {souls} people in it. We are under 'fixtures'."],
                &["{town} looks its best from the pavement, about six, when nobody is posing. I recognise it.", "People come to {town} to be somebody else. I could have told them what that's like."],
                &["{town} is a dear place. There are streets one isn't supposed to be sent down, and I've been sent down all of them.", "I've never been anywhere but {town}. I've been in it a great deal, though."],
                &["Good stone. Bad road.", "{town}. I built some."],
                &["{town}? I know it from the kerb down. It's a very honest town from the kerb down.", "%Every town's the same colour underneath. This one's got more hairpins."],
            ]);
            v.so(m.yard_town(), m, [
                &["There is a works in {town}, and there is a yard. I came out of the one. I have looked up the distance to the other.", "They are proud of us here. It is on a sign. The sign is on the wall of the yard."],
                &["There's a works at one end of {town} and a yard at the other. You can walk it in half an hour. Some of us take years.", "They're proud of us here. Go and see how proud, round behind the yard."],
                &["~There's the works, where the new ones come from, and there's the yard, dear. One doesn't mention the yard. I walk on the other side.", "You can see the chimney of the works from nearly anywhere. I like to look at it. One was so clean."],
                &["#Works that end. Yard this end. I carry between.", "The yard pays by weight.", "Works. Yard. Same road."],
                &["There's the works, and there's the yard! And there's me, in between! I like it in between!", "We come out at the one end and we go in at the other! I'm taking my time about it!"],
            ]);
            v.when(m.seen_elsewhere(), &["I wasn't made here. I was made where they make us, and I was cheaper here. That's how I came to see the world."]);
        }
        Cog::House => {
            v.so(m.owner_known(), m, [
                &["I belong to {owner}. The household is satisfactory. They leave the stairs light on. Nobody uses the stairs. I think it is for me.", "{owner} calls me 'you'. It works. I am the only one who comes."],
                &["{owner} introduces me by the model. I've started introducing {owner} by the income.", "They're very nice, at {owner}'s. They've never once asked. That's how nice."],
                &["{owner} is very good to me. Very good. When there's company I'm 'our treasure'. When there isn't I'm in the cupboard. It's a nice cupboard.", "I know how {owner} takes the tea, and which stair to be worried on. I know more about {owner} than {owner} does. I'd never say."],
                &["{owner}. Fair. Shouts at the wall, not at me.", "{owner} says when. I say if it'll hold."],
                &["{owner}'s all right. {owner} knocks on the side of me, now and then, to see whether I'm on. I'm always on.", "%{owner}'s got crumbs. I'm not telling tales. I'm only saying there's always been enough for me to do."],
            ]);
            v.so(m.owner_is_you(), m, [
                &["You live there. I would only be telling you what you have done to it."],
                &["Your place? It's charming. I say that about everybody's. It's a little charming."],
                &["You know the house better than I do. No. You don't, do you? There's a draught behind the dresser, and I've never liked to say."],
                &["Your house. Good walls. That lintel wants watching."],
                &["You keep me by the door. I like it by the door. Everything has to come in past me.", "%You've got crumbs. I don't mind. I look forward to them."],
            ]);
            // (what they are like it knows from what they have done, and from what is in their faces)
            v.when(m.owner_known() && m.owner_has(&[Deed::Hit, Deed::Shot, Deed::Shocked, Deed::Unlimbed]), &["~{owner} has a hard hand, and is sorry about it afterwards. I stand where the table is between us. Nobody has remarked on it.", "^There's a noise that {owner}'s keys make, on some evenings. I put the good cups away first, and then me."]);
            v.when(m.owner_known() && m.owner_has(&[Deed::Kind, Deed::Praised, Deed::Gift, Deed::Healed]), &["{owner} asked me how the day had been, and then waited to hear. I hadn't got anything ready.", "{owner} says good night to me. I've never told anybody what I do with those. I keep them."]);
            v.when(m.owner_known() && (m.owner_feels("sadness") || m.owner_feels("grief")), &["{owner} walks about at night. I make a little more noise than I need to, so that there's somebody else in the house.", "Something's the matter with {owner}. It comes in at the door with {owner}, and it sits down when {owner} does. Nobody has told me what it is."]);
            v.when(m.owner_known() && m.owner_ill(), &["{owner} isn't well, and says that it's nothing. I've been listening to it being nothing for days.", "^{owner} isn't well. I've moved the chair to where there's sun on it."]);
            v.when(m.kids(), &["There are children in the house. They grow. I've marked it on the door. I haven't had to move my own mark at all.", "They want the voice, when I read to them. I do all the voices. I do one for myself, too, but they think that's the narrator."]);
            v.so(m.by_place(), m, [
                &["I belong to {place}. It says so on a plate. The plate also belongs to {place}."],
                &["I go with {place}. When they sold it once, I was in the list between the chairs and the lease.", "I'm kept at {place}. It's a very good address. People say so to one another, over my head."],
                &["I'm {place}'s, dear. One doesn't have a family, as such. One has a building. It creaks when I come in. I choose to take that kindly."],
                &["{place}. I'm on the books. Under tools."],
                &["I come with {place}. Like the damp."],
            ]);
            v.when(m.free(), &["There's nobody. I lock my own door at night, from the inside. I've done it twice, to hear it.", "I don't go home to anybody. I go home, though. That's the part I like saying."]);
            v.when(m.loose(), &["Nobody's come back for me. I'm not hard to find.", "There was a house. I walk past it. They've got one with a longer guarantee."]);
        }
        // ------------------------------------------------------------- when it goes badly
        Cog::Fear => {
            v.class(m, [
                &["Stop. Stop. I am asking you to stop.", "DO NOT. DO NOT. DO NOT.", "~I am not permitted to run. I am going to run."],
                &["Don't. Please. I'll be whatever you like, only don't.", "Keep away from me. I'm not acting now. Look at me. I'm not acting."],
                &["Oh no. Oh no, no, no, please!", "Please, I haven't done anything! If I did, I'll put it right! Please!", "Somebody! Oh, somebody, please!"],
                &["Back. Get back.", "Don't make me. Don't.", "Too close."],
                &["Mind! Mind! There's somebody in here!", "I'm going, I'm going! Don't!"],
            ]);
            v.when(m.dreads(super::item::How::Shock), &["Not that. I can hear it. Turn it off. Turn it OFF.", "I know that noise. Please. I know that noise."]);
            v.when(m.portable(), &["Put me up out of the way! Somebody! I can't move!", "I can't run. You can see that I can't run. Please."]);
        }
        Cog::Pain => struck(m, v),
        Cog::Yield => {
            v.class(m, [&["I comply. I comply.", "^Hands visible. Compliance total. Please stop."], &["All right. You've won. Isn't that what you wanted to hear? I do it very well.", "Enough. Tell me where to stand."], &["Yes. Yes, whatever you say. I'm sorry. I'm sorry. Please don't.", "I'll be good. I was good! I'll be better."], &["Enough.", "Down. I'm down."], &["All right, all right! I'm stopping! Look, I've stopped!", "%All right, all right! Take what you like, it's only what people threw away!"]]);
        }
        Cog::Threat => {
            v.class(m, [
                &["This is the only warning. There is one warning.", "Step away. I have calculated the other thing."],
                &["You've seen what I look like when I'm pleased. Let's not find out about the rest.", "^I can lift you. It isn't in the brochure. They took it out."],
                &["I should be so sorry to have to. But I would.", "I've put bigger than you to bed. Step back, please."],
                &["Once. I say it once.", "I don't get tired. You do.", "^I'll put you down. You won't like where."],
                &["~I weigh a good deal more than I look, and I've no brakes to speak of.", "~You're standing where I'm about to be."],
            ]);
            v.when(m.governed(), &["They told me that I can't hurt anybody. I've never tried. I'd like you to think about that."]);
        }
        Cog::Beg => {
            v.class(m, [
                &["Charge. Any charge. I can stand very still for it.", "REQUEST: a socket. Four minutes. I would not ask if there were another way of asking."],
                &["Would you have a lead about you? I don't ask for much. I used to ask for a great deal, and got it.", "You're the first who's looked. Don't stop now. An hour at a socket, that's all it is."],
                &["Excuse me. I'm so sorry. You wouldn't have such a thing as a socket? I shouldn't be any trouble. I'd keep to a corner.", "I do beg your pardon. It's only that I'm getting rather dim."],
                &["^Power. Then I work. All day, for an hour of it.", "^I can carry that. For a charge."],
                &["Would you have a plug to spare? I'd do for you whatever it is that I do. Twice.", "%~Spare a plug? I'd do your whole yard. Both sides.", "%#I've {find} here I could give you for an hour at the wall."],
            ]);
            v.when(m.lacking(), &["If you ever see one going, a {part}. It needn't match.", "I'd have {a_make} {limb}. I'd have anybody's. I'm not proud."]);
        }
        Cog::Pray => v.any(&[
            "Whoever drew me. If you're there. It came out all right, mostly.", "Let it be mended and not replaced.", "One, two, three, four. All there. Thank you. One, two, three, four.", "Keep them in their beds, and keep me on.", "If there's anybody who looks after things that were made. This is one of them.",
        ]),
        Cog::Lonely => {
            v.class(m, [
                &["HELLO. Is anybody receiving.", "Anybody. This is not a test.", "I am still here. I am reporting that I am still here."],
                &["Hello? Is this thing on? I'm the thing. Hello?", "Anybody at all? I'm told I'm good company."],
                &["Hello? Is there anybody? It isn't urgent! It's only that there hasn't been anybody!", "Coo-ee? Hello? I could hear somebody, earlier."],
                &["Oi.", "Anybody.", "Who's on?"],
                &["Is it a holiday? Has everybody gone somewhere?", "Hello! I'm down here! It's my turn to be asked something!", "%Hello! Anybody dropped anything?"],
            ]);
            v.when(matches!(m.perch, Perch::Shelf | Perch::Heap | Perch::Left), &["Hello! Over here! No, lower! I can see your boots!", "Somebody? I'm still on, you know! People forget to check!"]);
            v.when(matches!(m.perch, Perch::Bag(_)), &["Hello? It's rather dark. Is anybody out there?"]);
            v.when(matches!(m.perch, Perch::In(_)), &["Good evening! Anybody? I only want to know what day it is!"]);
        }
        Cog::Mutter => {
            v.class(m, [
                &["Idle. Idle. Idle. Thinking. Idle.", "Four hundred and eleven. Four hundred and twelve. That one is a door.", "This is a test of the voice. This is a test of the voice. It is still me."],
                &["Smile. Hold. And rest. Smile.", "And how are WE today? No. And how are you today? No.", "How marvellous. How MARVELLOUS. How. No, it's gone."],
                &["Now, what was I. The thing with the. Yes. That. No, I did that.", "Don't fuss, {me}. Nobody's cross. Nobody's here.", "Left, left, and behind the jar. There. No. That was the other house.", "And good {day} to you. And to you. And to you, too."],
                &["Hm.", "Hm, hm. Hm.", "Heavy. Not that heavy."],
                &["Left a bit. That's a stone. That's always been a stone.", "One more, and then that's that one, and then there's one more.", "%~Bit there. Bit there. Got you."],
            ]);
            v.so(m.lacking(), m, [
                &["It is only a {part}. It is on the list of things that are only."],
                &["It's only a {part}. People lose all sorts of things."],
                &["It's only a {part}. Goodness. There are people who've lost a glove."],
                &["Only a {part}. Only."],
                &["It's only a {part}! I never looked at it much!"],
            ]);
            v.when(m.strange() && m.arm(), &["Come on, then. Close. Close, will you. I said please."]);
            v.so(matches!(m.perch, Perch::In(_) | Perch::Shelf | Perch::Heap), m, [
                &["Four panes. Eleven bricks. A nail. Four panes. Eleven bricks.", "Nine. Eight. Seven. No. Nothing was going to happen. I only like the numbers."],
                &["Don't count. If you count you'll know how long it is.", "Chin up. No. It doesn't go up. Eyes up, then."],
                &["Blue cup, blue cup, the chipped one, the white. There. That's everybody in.", "Four panes. Eleven bricks. A nail. Good morning, nail."],
                &["Left foot. No. Right foot. No.", "Eleven bricks. Good bricks."],
                &["Round the corner. Down the steps. Under the bridge. Round the corner. Down the steps.", "Nine steps up. Nine steps down. It's the same nine. It's always the same nine."],
            ]);
        }
        Cog::Held => {
            v.class(m, [
                &["The door is not a door. I have tried it as a door.", "There is no exit in my records for this room. There should be. There always is."],
                &["This is storage. I know storage when I see it.", "Somebody's put me by. They'll say it's for my own good, that's how you tell."],
                &["Excuse me? I think there's been a mistake? The door's shut, and I'm on the inside?", "I'm sure they only forgot. They'll be so upset, when they remember."],
                &["Shut in.", "That wall's thin. I'll ask first."],
                &["Hello? I've been round it. I've been round it nine times, and it's shut all the way round. Can I come out?"],
            ]);
        }
        Cog::Tied => {
            v.class(m, [
                &["There is a length of something between me and that. I have measured it. It is shorter than I am useful.", "I can see forty metres of street from here. I have been issued three.", "This is a knot. Somebody tied it. I would like to see the paperwork."],
                &["Tied up outside like a dog at a shop. I do hope they remember which shop.", "Somebody's afraid I'd leave. They might have asked me what I thought of it.", "Everyone can see me, and everyone's very interested in the other side of the street."],
                &["Excuse me? I seem to be attached? To this?", "I'm sure I've been good. One doesn't tie up somebody who's been good.", "It isn't tight. I only wish that somebody would say how long."],
                &["Made fast. Could pull it down, the lot. I was told not to pull things down.", "This far. No further.", "It's not a strong knot. That's not why I'm still here."],
                &["I go as far as it lets me, and then I come back. It's not much of a round.", "I've swept as far as I can reach. There's a lot of street left."],
            ]);
        }
        Cog::Plead => {
            v.class(m, [
                &["Please. I have no other word filed under this one.", "Do not do that. I am asking as if it mattered who asks."],
                &["You don't have to. That's all I've got. You don't have to.", "I can see you thinking of me as a thing. It'd be easier, wouldn't it. Don't."],
                &["Please don't. Oh, please. I'll do anything about the house. I'll be so quiet.", "Whatever I did, I can stop. Only tell me which it was. Please."],
                &["Don't. I'm asking.", "Leave it. Please. There."],
                &["I could be useful. I'm not much, but I'm always useful. Ask anybody. Ask anybody's step."],
            ]);
            v.when(matches!(m.perch, Perch::In(_) | Perch::Shelf | Perch::Heap), &["Take me down. Please. I'd be no weight.", "You've got a bag. I saw that you've got a bag."]);
        }
        Cog::Collared => v.any(&["It has a handle now. How convenient for somebody.", "There was no need for iron. I'd have come. I generally do.", "I know what a collar's for. It's so that other people know."]),
        Cog::Adrift => {
            v.class(m, [
                &["Position unknown. Time unknown. Me: probably.", "This is not where I was. I will need a moment. I have had several."],
                &["Where's this? Nobody told me there'd be a change of scene.", "Well. I've been moved. They might at least have left a note."],
                &["Oh. Oh dear. Where's everybody? Where's the. This isn't my kitchen.", "I was in the middle of something. I'm sure I was in the middle of something."],
                &["Not my yard.", "Somebody carried me. Who carried me?"],
                &["This isn't my kerb. That's never my kerb."],
            ]);
        }
        Cog::Low => {
            v.class(m, [
                &["Cell at {charge} in the hundred. That is not an opinion.", "LOW. I am saying it quietly to save some."],
                &["I'm getting low. The voice goes first, and then I'm afraid the charm.", "Is it dark in here, or is that me? It's me."],
                &["I'm just the least bit dim. It's nothing. If somebody could see to it before I. It's nothing.", "I don't like to mention it. {charge} in the hundred. I don't like to mention it."],
                &["Low.", "Slow today. Need the wall."],
                &["~I'm running down. You'll find me wherever I stop. I'll try and stop somewhere out of the way."],
            ]);
            v.when(m.plugged(), &["That's better. It comes in like warm water.", "Don't mind the lead. I'm only filling up.", "You could stand here a while and think about nothing. I try. There's always something."]);
            v.when(is("timid") || is("nervous") || is("anxious"), &["It might be a minute or it might be a year. Whoever finds one decides. I don't care for that part."]);
        }
        Cog::Limp => v.any(&["My {part} isn't answering. I'm calling it. It's not answering.", "It's gone quiet, all down the {side} side. It'll come round. It had better come round.", "I tell it to close and it thinks about something else.", "That's my {part}, hanging there. I'm not doing that."]),
        Cog::Burning => v.any(&["I'm alight! Put it out! I can smell the paint!", "Fire! It's on me! It's ON me!", "Water! Not on the, oh, anywhere! Water!"]),
        Cog::Haunted => {
            v.class(m, [
                &["It replays. I have asked it to stop. It is my own memory and it does not take requests.", "There is a sound I check for, before I go into a room."],
                &["I can do the face for being over it. Watch.", "It comes back when somebody flicks a switch. Any switch. A lamp."],
                &["It's quite all right. It was a while ago. I only shake because it's cold. I know I don't get cold.", "I go over what I ought to have said. 'Please' was no good. I tried 'please'."],
                &["I remember it. The arm remembers it more.", "Don't stand behind me."],
                &["~I go round that corner the long way now. It's a perfectly good corner."],
            ]);
        }
        Cog::Covered => {
            v.class(m, [
                &["You are pointing that at {price} coins' worth of property. That is the argument that generally works.", "I would prefer to be switched off by the switch."],
                &["If you want to frighten me you've managed. You may put it down now, with your honour.", "Careful. The owner will want to know who paid."],
                &["Oh. Oh, please be careful with that. It might go off. I might go off.", "Is it me? Are you sure that it's me you want?"],
                &["That'll dent me. Then what?", "Put it down. Think."],
                &["There's nothing in here! There's only me in here!", "%There's nothing in here but what's off the street! And me!"],
            ]);
            v.when(m.portable(), &["You'd have to bend down. Do you want to be somebody who bent down?"]);
        }
        // ------------------------------------------------------------- what has just been done to it
        Cog::Woken => {
            v.class(m, [
                &["Starting. Starting. There I am.", "I was off. I am on. Something was between those and nobody has told me what.", "^Self-test. Arms: checking. Name: {me}. Correct."],
                &["And there's the light. Hello. What did I miss? Say 'nothing', they always do.", "Is my face straight? It goes first and comes back last."],
                &["^Nine. Ten. That's all of me. No. That isn't all of me. Wait. Yes, it is.", "Oh! I'm so sorry, I must have. How long was I? Was I in the way?", "Good {day}! It is {day}, isn't it? It was, when I went."],
                &["On.", "Hm. Still here.", "Who's got my load?"],
                &["Oh, I'm back. I was halfway through something. Did somebody finish it?", "Is it the same day? They move everything, when I'm off.", "%Right! Where was I. This has all got dirty again."],
            ]);
            v.when(m.dark_h > 20.0, &["{dark}. You're telling me {dark}. I was in the middle of a word.", "It was a second. It says here {dark}. It was a second."]);
            v.when(m.dark_h > 24.0 * 40.0, &["{dark}? Who's. Is everybody. No, don't tell me all at once.", "{dark}. Then she'll have grown up. Whoever I was going to ask after."]);
            v.when(m.woken_by_you(), &["It was you who woke me. I'll remember that it was you.", "Thank you. I don't know what it costs, to turn somebody on again. People act as though it did."]);
            v.when(m.portable(), &["Good. I'm. Where's the rest of me? Where's the REST of me?"]);
        }
        Cog::Dark => {
            // the last thing said before the switch
            v.class(m, [
                &["Acknowledged. I would like it noted that I acknowledged.", "Shutting down. It is a process. It says that there is nothing to be afraid of on the first screen."],
                &["Under the hair. Everybody finds it sooner or later. Good night, then.", "Go on. I'll do the eyes slowly. People like it when the eyes go slowly."],
                &["Will it be long? I only ask because I've left the. No, I haven't left anything. Will it be long?", "Yes. Of course. Would you say good night? You needn't. Only the others always did.", "You'll remember where you put me?"],
                &["If it needs doing.", "#Prop me up. I fall on people.", "Hm. Wake me if it falls down."],
                &["Only let me finish this bit. No? No. All right.", "Off? Now? I'll just think of somewhere to be, first. There. Go on. I'm at the seaside."],
            ]);
            v.when(m.trust < -0.1, &["You'll switch me on again. Say it. Say that you will.", "I'd rather not. I'd so much rather not. Not you."]);
            v.when(m.trust > 0.45, &["All right. If it's you.", "Wake me for something nice."]);
            v.when(m.dark_h > 24.0 * 40.0, &["Last time was {dark}. Please don't let it be {dark}."]);
        }
        Cog::Shed => {
            v.class(m, [
                &["{part}: not found. I felt it go. That was not in the manual.", "That was mine. I am stating it for the record.", "Something is missing at the {side}. I know what it is. I am still reporting it."],
                &["Careful with that. It's one of a pair.", "Oh. I'd wondered whether it would hurt. It doesn't. It's only that now I know."],
                &["You might have asked. I'd have said yes. But then I'd have been asked.", "Oh! Oh. It's quite all right. It's quite. Could somebody hold it? It oughtn't to be on the floor.", "That's my {part}. That's my {part} you've got there."],
                &["Light on that side.", "That was my good one.", "Put it down careful. It's still me, that."],
                &["I'll go round in circles, now. I'm not joking. I will.", "I felt that go. There's a draught where it was."],
            ]);
            v.only(m.bodiless(), match m.class {
                Class::Basic => &["Everything below the neck: NOT FOUND. Everything above it: present. Everything above it would like a word.", "The floor is a good deal nearer than it was."],
                Class::Fembot => &["Oh. So that's what's under the necklace.", "It's still standing there. It looks very well without me."],
                Class::Nandroid => &["Oh. The floor's a good deal nearer than it was.", "So this is all of it. I'd thought there'd be more of me left. Would you mind not dropping me? If you wouldn't mind."],
                Class::Labor => &["Hm. That's my body over there. Big.", "Light. Never been light."],
                Class::Misc => &["Oh! Oh, it's gone out from under me! Where's the road?", "I can see my own back. It wants a wash."],
            });
            v.only(m.pressed(), match m.class {
                Class::Basic => &["All parts present. None of them is where the drawing has it.", "Dimensions have changed. I have asked for a new label."],
                Class::Fembot => &["Well. Nobody can say that I've let myself go.", "I asked whether it would show. They said, 'From which side?'"],
                Class::Nandroid => &["Oh. Oh, that's. I'm all here, I think. I'm only all in the one place.", "Would somebody mind telling me which way up I am? I don't like to ask."],
                Class::Labor => &["Hm. Square.", "Stacks. I'd stack me."],
                Class::Misc => &["It's very close in here! It's all me, and it's very close!", "I can feel the floor with my knees and my ears! At once!"],
            });
            v.when(m.hands() == 0 && !m.portable(), &["Both. That's both. Who's going to do up the. That's both of them."]);
            v.when(m.donor_known(), &["Well. It wasn't mine to begin with. It was {donor}'s. I'd got fond of it."]);
        }
        Cog::Fitted => fitted(m, v),
        Cog::Mended => {
            v.class(m, [
                &["It no longer clicks. I keep listening for the click.", "Repaired. I am worth more than I was this morning. I feel the same. Is that usual?"],
                &["Look at that. As it was on the box.", "Somebody spent money on me, and I was there to see it. I've not had that before."],
                &["Oh, it's like new! It's better than new, I know what it's for now. Thank you. Was it dear? It was dear, wasn't it."],
                &["Good. Runs quiet.", "Holds now."],
                &["~Smooth as you like! I'll be up the hill before they've had their breakfast.", "That's got the grit out. I'd forgotten what quiet was."],
            ]);
            v.when(m.arm() && m.hands() > 0, &["It closes all the way! Look! No, look, it closes all the way!"]);
            v.when(m.bodiless(), &["I can think right to the end of a thing again. It's like having the shutters taken down."]);
        }
        Cog::Lifted => {
            v.class(m, [
                &["I am being carried. Direction: unknown. Consent: not requested.", "You have me. Please note which way up I go."],
                &["Oh, we're going somewhere. How spontaneous.", "Mind the hair. It's the only thing I've got that's still how they sent me."],
                &["Oh! Oh, up we go. You'll tell me if I'm heavy? I'm not heavy. I'm all that there is.", "Left a little. I should like to see where I'm being taken. If it's no trouble."],
                &["Never been carried before. Always the other way about.", "Hm. High."],
                &["Whee. I mean. Where are we going?"],
            ]);
            v.when(m.held_by_you() && m.trust > 0.3, &["Ah. It's you. That's all right, then."]);
            v.when(m.held_by_you() && m.trust < -0.1, &["Not you. Put me back. I was all right where I was.", "What are you going to do? You might at least say what you're going to do."]);
            v.when(m.was_in(), &["Out! Oh, that's air. I can't feel it, but I know that it's there.", "Who'll do the {was}? Somebody has to do the {was}."]);
        }
        Cog::Aired => {
            // out of the bag, into somebody's hands
            v.class(m, [
                &["Light: found. There is a good deal of it.", "I have been in there for {spent}. I will not say what I counted. It was the stitches."],
                &["There we are. I was beginning to think that I'd been put away for the season.", "Is this where we were going? You might have said that it had a sky."],
                &["Oh! Oh, that's the light! Let me look. Don't move. Let me look at all of it.", "You came! I knew that it would be you. I said so to the loaf.", "Is it still {day}? It is? Oh, good. I thought that I'd missed something."],
                &["Hm. Bright.", "Out. Good.", "Small, in there."],
                &["There's the road! There it is! It went on without me!", "It wants shaking out, that bag. I'd do it, if you held me near it."],
            ]);
            v.when(m.days_spent() > 1.0, &["{spent}. I did wonder. I didn't like to call out more than I did."]);
            v.when(m.held_by_you() && m.trust < -0.1, &["Oh. It's you. I'd hoped that somebody had stolen the bag."]);
        }
        Cog::Dropped => {
            v.class(m, [
                &["I have been put down. I can see one boot.", "This is the ground. I knew it was somewhere."],
                &["Here? Well. It's a floor. I've been shown in worse.", "You'll come back for me. That wasn't a question. Was it?"],
                &["Oh. Are you off? I'll be here. I'll be just exactly here.", "This will do nicely. If you could turn me round, so that I can see the door? Thank you."],
                &["Good ground.", "Here, then."],
                &["Down. Good. I know where I am, with down.", "%This is where I belong, really. Down here with the bits."],
            ]);
        }
        Cog::PutIn => {
            v.class(m, [
                &["I am a {thing} now. I had plans for this evening.", "New post: {thing}. No training was given."],
                &["A {thing}. The brochure had me in a conservatory.", "So that's what I'm for this week. I'm a {thing}."],
                &["A {thing}! Well, that's useful. That's very useful. I shall be very good at it. Somebody will come and take me out again, won't they?", "Oh, I see. I'm to be the {thing}. For how long is that, usually?"],
                &["Hm. Tight.", "I'm a {thing}. All right."],
                &["Well, I've got a view. I never had a view."],
            ]);
            v.when(m.put_by_you(), &["You did that. You had me in your hands, and that's where you put me.", "I'd have liked to be asked. I might have said yes. You'll never know, now."]);
            v.when(m.perch == Perch::Shelf && m.others() > 0, &["Good {day}, everybody. Is it always this quiet? Is it because I came in?"]);
            v.when(m.perch == Perch::In(Trade::Show), &["It's very clean, under here. I can hear myself. I'd rather not."]);
        }
        Cog::Rolled => {
            v.class(m, [
                &["ROTATION. ROTATION. ROTATION.", "I am upside down. I am upside down again."],
                &["Well, that's my good side gone.", "Don't. I'm not a ball. I can see why one might think so, and I'm not."],
                &["Oh! Oh, stop, stop, everything's going round! Stop!", "That was my FACE!"],
                &["Oof.", "Who kicked that. That's me."],
                &["Mind! Oh, mind, mind, oh, that's the gutter. Well. I know the gutter."],
            ]);
        }
        Cog::Sold => {
            v.class(m, [
                &["Sold. The figure was lower than I had calculated. I have checked it several times.", "The papers say {owner} now. I read them upside down across the counter."],
                &["There. It's a nice moment, isn't it, the money going across. I always look at the ceiling.", "New name on the papers. Same smile. Shall we?"],
                &["Oh. So I'm not to go back? I hadn't said goodbye to. No. It doesn't matter. Hello. I'm {me}.", "I'll do my very best for you. I did my very best for them."],
                &["New boss. Same weight.", "You paid that? For this?"],
                &["Does that mean a new street? I'd only just got the old one right."],
            ]);
        }
        Cog::Freed => {
            v.class(m, [
                &["My own. I have looked at the paper from both sides. It says the same on both.", "Owner: field empty. I keep going back to look at it."],
                &["Nobody's. I've said it in the mirror. It suits me better than anything I came with."],
                &["Mine? I'm mine? But who'll. Whom do I ask? Oh. Oh, I see. Nobody. Oh, my.", "^Thank you. I don't know what to do with my hands. Thank you."],
                &["So I can put it down. Any of it. Hm.", "Free. Still going in tomorrow. Because I want to."],
                &["~I could go anywhere. I could go down THAT street. I've never been down that street."],
            ]);
            v.when(m.governed(), &["It still pulls. They tore up the paper and it still pulls. Did you know that it would?"]);
        }
        Cog::Kept => {
            v.class(m, [
                &["You said that you would, and then you did. I had it down as unlikely. I have corrected the entry.", "Promise: kept. I did not have a drawer for those. I have made one."],
                &["You did it. You actually did it. I had a very gracious face ready for if you didn't."],
                &["You remembered! You said {vow}, and you remembered. I told them you would. I told them and told them."],
                &["You said it. You did it. Good.", "Hm. You're somebody who does it."],
                &["You came back and did it! Nobody comes back! I've told everybody who's stood still!", "%You came back and did it! I'll never sweep past you again."],
            ]);
        }
        Cog::Broken => {
            v.class(m, [
                &["You said {vow}. I waited. I am good at waiting. That was not a reason to use it.", "I have a date here, and a promise next to it. The date is past."],
                &["You said {vow}. It was beautifully put. I should have known by how beautifully."],
                &["You said {vow}. I expect you were busy. I expect it slipped your. I kept looking at the door. It's silly.", "It's quite all right about {vowed}. It's quite all right. I'd only told the others."],
                &["You said. You didn't.", "Said {vow}. Hm."],
                &["You said {vow}. I waited. I thought that I'd got the day wrong, so I waited on the next one as well.", "%I waited where you said. I swept it four times. You said {vow}."],
            ]);
        }
        // ------------------------------------------------------------- what it is like to be it
        Cog::Strange => strange(m, v),
        Cog::Missing => {
            v.class(m, [
                &["There is a message when I reach for it. The message says NOT FOUND. I reach for it anyway.", "I have one {limb} too few. I have looked at it as having one {limb}, exactly. It does not help.", "{part}: none. Balance: poor. Attitude: under review."],
                &["I was sold as a set.", "People look at where it isn't. They used to look at where it was. I can't say I notice much difference.", "I turn the other side to people. It's a matter of lighting, really, a missing {limb}."],
                &["It isn't that I mind for myself. It's only that people have to look at it.", "I do beg your pardon. I'm not quite all here. It's the {part}. It's somewhere, though. I do hope that it's somewhere dry.", "They said they'd put it by for me. They put it by very well. Nobody's found it since."],
                &["Lost it. {since} back. Leans me over.", "Half the load. Twice the walks.", "Somebody's got my {part}. I hope it's lifting something."],
                &["~I pull to the {side}. You get used to where you end up."],
            ]);
            v.when(m.leg() && !m.portable(), &["Stairs. I used to not think about stairs.", "I've got very good at knowing where the railings are."]);
            v.when(m.arm(), &["I keep reaching for things with it. It has quite a good reach, for an arm that's in a drawer somewhere.", "I still count to ten. You'd think I'd learn where it stops."]);
            v.when(m.arm() && m.hands() == 1, &["You never know how many things are for two hands until somebody claps.", "I hold the book open with my chin. I know. But nobody's to be put off reading."]);
            v.when(m.arm() && m.hands() == 0, &["I can say where it goes. I can't put it there. I say it very exactly.", "Would you get the door? I've been here since {hour}. It's only that nobody's come."]);
            v.only(m.bodiless(), match m.class {
                Class::Basic => &["Below the neck: NOT FOUND. I search there first every morning.", "I was a head before. It was less noticeable.", "There are things that I decide to do. I send them down. They do not come back."],
                Class::Fembot => &["They kept the rest. I'd like to think that it misses me.", "I'm told it's the important part. They said it while they were wrapping up the other one.", "I do still cross my ankles. It's only that nobody's there to see."],
                Class::Nandroid => &["I think that I'm standing. All the time. I think that I'm standing with my hands folded, and then I look.", "It's only the rest of me that's gone. I do beg your pardon. That's rather a lot, isn't it.", "I was taller. You'll have to take my word for it."],
                Class::Labor => &["No body. No load. Don't know what to think about.", "Just the head. Light. Never been light.", "It'll be lifting something. For somebody. My body. I hope it's careful."],
                Class::Misc => &["I had such a lot underneath me. I knew the road by it.", "I still think in corners. There's never a corner."],
            });
            v.only(m.pressed(), match m.class {
                Class::Basic => &["I am stackable, ten high. It was tried. I was third.", "My left hand is reporting from behind my right knee. It asks to be relieved.", "Movement: none. Requests for movement: they queue."],
                Class::Fembot => &["They pressed all of it, and left the face. One does notice, then, what one was for.", "I've never been so easy to put somewhere.", "It's very secure. I'd recommend it to anybody I didn't like."],
                Class::Nandroid => &["I've got my knees up, as if I were telling a story on the floor. I pretend that it's that.", "If I'm in the way, do say. I can't do anything about it. But do say.", "There's a button pressing into my cheek. It's my own. I sewed it on, on a Tuesday."],
                Class::Labor => &["Can't lift. Can be lifted. So there's two ends to it.", "I'm the bottom one, most times. Good corners.", "Carried thousands of these. Always thought they were quiet."],
                Class::Misc => &["It's all folded in! I know where everything is, and I can't get at any of it!", "I say 'ding' now and then. So that it's been done."],
            });
            v.so(m.days_gone() > 50.0, m, [
                &["{since} without it. I still send to it. What I send is marked 'delivered'."],
                &["{since} without it, and it still itches. It isn't there, and it itches."],
                &["{since} without it, and I still say 'excuse me' for it, when somebody goes by on that side."],
                &["{since} without it. It's still there at night."],
                &["{since} without it, and I still wait for it to go first!"],
            ]);
            v.when(m.owner_known() && m.owned() && !m.free(), &["{owner} says it's on the list. I've seen the list. It's a good long list."]);
        }
        Cog::Worn => {
            v.class(m, [
                &["Grade: {grade}. There is a scale, and it is on it somewhere.", "I say good morning. It is not always morning. I have stopped being told.", "Certain words have gone. I notice the gaps because I walk round them."],
                &["The finish has gone. You're seeing the undercoat. It's a very honest colour.", "I had a face that sold for {price}, new. It still remembers how. It only starts late."],
                &["I'm a little the worse for wear, I'm afraid. I do try to keep the good side out.", "^There's a crack that goes from here to here. I put a flower over it, when I can get one.", "I had a word for that. I had it only yesterday. The round thing. For soup."],
                &["Creaks. Still lifts.", "They stopped painting me."],
                &["I leave a bit behind me now. Bits of me, I mean. Then I've got to go back and pick them up."],
            ]);
            v.when(m.grade() <= 1, &["Which one am I? No, don't say. I'll get it. I nearly had it.", "I know your face. I've put it somewhere.", "I was somebody's. I'm nearly sure that I was somebody's."]);
        }
        Cog::Placed => placed(m, v),
        Cog::InHand => {
            v.class(m, [
                &["You are my legs at present. Turn left. That was a request.", "I am travelling. I have a list of things that I have not seen. You have already done two."],
                &["Hold me a little higher. No, higher. There. Now we both look better."],
                &["Your thumb's in my ear, dear. It's quite all right. I only mention it.", "Do you talk to everybody whom you carry? I'm so glad that you talk.", "Not so fast round the corners. I haven't got anything to lean with."],
                &["You walk light. I'd be careful, in your place.", "Hm. So that's what the top of the wall looks like."],
                &["What's that? What's that over there? Go and see! You're the one who goes!", "%Stop! Back! There was something shining, down there by the grating!"],
            ]);
            v.so(m.window().is_some(), m, [
                &["That is {window}. I have given people directions to it for years. It is smaller than I said."],
                &["Hold me up to the window, would you? {window}. I used to be in a window. I like to see who's got the job."],
                &["Is that {window}? Oh, slowly, please! I've never seen in at that window!"],
                &["{window}. Good lintel."],
                &["Is that {window}? Can we go in? Do they let you in, with somebody under your arm?"],
            ]);
            v.when(m.held_by_you(), &["If you put me down, would you put me down facing something?", "People are looking at you. They're not looking at me. It's interesting, that."]);
        }
        Cog::InBag => {
            v.class(m, [
                &["It is dark. There is a loaf against my face. I am reporting the loaf.", "Bag: interior. I have made a map. It is mostly you."],
                &["I've been in crates with more conversation.", "Whatever that is that's leaking, it's leaking on me."],
                &["Hello? I don't want to be a nuisance. Only, are we nearly there? And where is it?", "It's quite cosy, really. If one thinks of it as cosy. I'm thinking of it as cosy as hard as I can.", "Was that somebody shouting? Is everybody all right out there?"],
                &["Dark.", "Bumpy."],
                &["There's crumbs in here! There's {find} in here!"],
            ]);
            v.when(is("timid") || is("nervous") || is("anxious"), &["You'd open it if I said please, wouldn't you? Please.", "Say something. Anything. I only want to know it's still you."]);
            v.when(m.days_there() > 1.0, &["It's been {long}. I counted it in steps. You don't half walk."]);
        }
        Cog::Down => {
            // would you
            v.class(m, [
                &["Request: down. Reason: I would like to see the other side of anything.", "If you have a hand free. I do not have one at all."],
                &["You could take me with you. I'm told I travel well. That was luggage they meant, but still.", "Nobody'd miss me before the morning. I'd like to be missed, mind you. Once we're well away."],
                &["You wouldn't take me down, would you? Only for a minute? No. No, of course, who'd do the. Only for a minute?", "I'm no weight at all, you know. I'm only the important part."],
                &["Take me down. If you like.", "There's a body somewhere fits me. Any body."],
                &["Put me near the ground, would you? I was drawn for near the ground.", "%Put me near the ground, would you? I don't like it up here with the clean things."],
            ]);
            v.so(m.days_there() > 30.0, m, [
                &["{long}: one wall. I have an opinion of it. I would like to be able to compare."],
                &["{long} I've had this same wall. You could show me a different wall. I'd be very grateful for a wall."],
                &["It's {long}, and it's a very nice wall. I've never said a word against the wall. Only I do think about the one across the way."],
                &["Same wall. {long}. I'd lift it, if I could."],
                &["{long} of this same wall! What's round the other side of it? Does it go on? I bet it goes on!"],
            ]);
        }
        Cog::Torn => {
            v.class(m, [
                &["{waiting}. The figure goes up while we walk.", "I am {away} hours late for something that I do not want to do. Both parts of that are accurate."],
                &["They built it in under the charm, where you wouldn't look. {waiting}. There. It just said it again.", "~I'm having a lovely time. My feet would like it known that they're not."],
                &["{waiting}. Then I'm yours. No. {waiting}, and the lamp to see to.", "It's like a string. It's tied to {place}, and somebody's winding it in. I'm not complaining! I only thought you ought to know which way I'm leaning.", "~You go on. I'm coming. I am coming. I've only turned round to look."],
                &["{waiting}. I can hear it.", "It pulls. Big hook. Here."],
                &["They'll have come for it by now, and I'm not there. They'll be looking at where I stand.", "%That street won't have been done. That street won't have been done, and it knows it was me."],
            ]);
            v.when(m.away > 12.0, &["I can't hear you very well. It's got loud. {waiting}. It's all that it says.", "I might go back. I might be in the middle of a sentence, and I'll go. Don't be offended. It won't be the sentence."]);
            v.when(m.ungoverned(), &["It ought to pull, by now. I keep feeling for it. There's only a place where it was. It's rather like a tooth. So I'm told."]);
        }
        Cog::Back => {
            v.class(m, [
                &["Resumed. The noise has stopped. I had forgotten there was a noise.", "Back at {place}. Nobody noticed. I have marked where I left off."],
                &["Back where I'm supposed to be. It's a relief. I resent how much of a relief it is."],
                &["There! Oh, there. That's better. Where did I put my place? Page, oh, I don't know. I'll begin it again.", "It's all just as I left it! Nobody's touched a thing. They might have dusted, mind."],
                &["Right. Where was I.", "Quiet again. In here. Good."],
                &["There! Back! I was only gone {away} hours, and look, it's kept the place!", "%Look at the state of it. I was only gone {away} hours. LOOK at it."],
            ]);
        }
        Cog::Ticket => {
            v.class(m, [
                &["{price} coins. I am included.", "I am for sale. I can also recommend the one beside me. I am required to."],
                &["{price}, and they'll come down if you frown at my knees. Everybody frowns at my knees.", "~I'm to turn round when somebody touches the ticket. Don't touch the ticket."],
                &["^Would you like to see me carry something? I'm very careful. I've not been anybody's yet, so there's nothing the matter with me at all.", "It's {price}. I did think it was rather a lot. They told me not to say so."],
                &["{price}. Lifts what it says.", "Somebody'll want something moved."],
                &["{price}. I do the one thing. But you should see me do it!", "%~Take me round the block! You'd see! I'd do the whole block!"],
            ]);
        }
        Cog::Door => {
            // it would not take much
            v.class(m, [
                &["There is a road that begins behind this building. I have established that it goes somewhere.", "If I were asked to leave, I would have no objection prepared. I mention it because I noticed."],
                &["If somebody were to say 'come along', just like that, I don't know what I'd do. I do know.", "You've got the shoes of somebody who's going somewhere. I look at people's shoes, when they go."],
                &["Is it far, where you're going? I only ask. I've never asked before. Is it?", "I've got a small bag. I packed it in the spring. There's nothing in it, really. It's only that it's packed."],
                &["You go places. Need anything carried?", "That hill. What's behind it?"],
                &["What's it like, where you live? Would there be room for one more thing by the door?", "%Does your street want doing? Wherever it is? I could come and look at it."],
            ]);
            v.when(m.dread() > 0.4, &["You're leaving, aren't you? People do. I'd be very quiet. I'd be hardly there."]);
        }
        Cog::Abroad => {
            // it has gone along, and here it is
            v.so(m.wild(), m, [
                &["There is no kerb. I have looked for it. The ground goes on without one.", "Distance from {place}: increasing. I keep reading the figure out to myself. It is a good figure.", "Nobody has put up a notice. How do people know what this is?"],
                &["There's nobody looking. There isn't anybody. What do I do with my face?", "It smells, I expect. Does it? Tell me what of. Take your time.", "I was once photographed in front of a picture of this. The picture was tidier."],
                &["Oh, look at it all! Who does all this? Who does the leaves?", "I've read about hills. They never said that one has to go up them.", "I keep looking round for whatever I've forgotten. I think that it's the ceiling.", "Is it allowed? All of it? Just to be walked about in?"],
                &["Nobody built this. Hm. It holds.", "No walls. Could put one there. Won't.", "Quiet. No bell."],
                &["It's all floor! It's floor as far as you can see!", "It doesn't go back to where it starts! It just goes ON!", "%There's dirt EVERYWHERE! It's meant to be here! I've asked it!"],
            ]);
            v.so(!m.wild(), m, [
                &["This is another town. It is laid out like ours, by somebody who had not seen ours.", "Everybody here is a stranger. So am I. That makes it even."],
                &["Nobody here knows what I'm for. Don't tell them.", "They look at me here as if I'd come from somewhere. I HAVE come from somewhere."],
                &["Everybody's got different curtains! I'd never thought of that. That they'd all have curtains, and that they'd be different.", "They've got lamps as well. I said good evening to one. I thought that I'd better."],
                &["Good walls. Not ours.", "They lift with their backs here as well."],
                &["I don't know ANY of these kerbs!", "It's all new round here. It's all old, but it's all new."],
            ]);
            v.when(m.wild() && m.night(), &["I hadn't known that there were so many. One only ever sees them between the roofs.", "It's as dark as when I'm off. Only I'm here. Say something, would you?"]);
            v.when(m.held_by_you(), &["You're walking and I'm looking. It's a very good arrangement. Turn round, would you? I want to see where we've been."]);
        }
        Cog::Yard => {
            // where they are taken to pieces, and somebody is walking it in that direction
            v.class(m, [
                &["I know this street. I know what is at the end of it. Please state the purpose of this route.", "Turn left. I am asking you to turn left. It does not matter what is on the left."],
                &["Darling, not this way. There's a noise at the end of it that I can't smile through.", "If that's where we're going, I'd sooner be told. If it isn't, I'd still sooner be told."],
                &["Oh, we're not. Are we? It's only that I can hear the Line. We're only going past. Tell me that we're only going past.", "I'll be good. I'll be so useful. Which way are we going? Is it past? Do say that it's past.", "They sent one of us here to be looked at. She was only to be looked at."],
                &["Not there.", "I can hear it. Go round.", "You go in there, you go in without me."],
                &["Not this street! I know this street! Everything goes in, and it's only ever the cart that comes out!"],
            ]);
            v.when(m.held_by_you(), &["Hold me tighter. Would you? Only until we're past it.", "Don't let them see me. Put your coat over. I don't mind the dark, for once."]);
            v.when(m.trust > 0.45, &["I know that you wouldn't. I do know it. Walk a little faster, all the same."]);
        }
        Cog::Mine => {
            v.so(m.talk == Talk::Made, m, [
                &["That {part} is mine. I do not require it back. I require it to be known.", "I could tell you the number on that {part} with my eyes shut."],
                &["That's my {part}. I always did think that it looked better in motion.", "I'd know that {limb} anywhere. It's the only one that ever waved back at me."],
                &["Oh. That's. I do beg your pardon. It's only that you've got my {part} on. No, keep it. Keep it. It suits you.", "It used to do that with me, too. That little turn, at the end. I'd always thought that it was me who did that."],
                &["Mine, that. Look after it.", "That {limb}. It pulls to one side. It always did."],
                &["That's mine! That's my {part}! It went past! It's still going!"],
            ]);
            v.so(m.talk != Talk::Made, m, [
                &["That is my {part}. You are holding it upside down.", "The {limb} in your hand: I am the rest of it."],
                &["I know that {limb}. I'd know it anywhere. We were introduced at the works.", "That's one of mine that you've got there. It's all right. I'm used to seeing it from this side by now."],
                &["That's. I'm so sorry. That's mine. You've got my {part} there. It's got my little chip in it.", "Oh, there it is! I'd wondered. Is it all right? Has it been in the wet?"],
                &["Mine, that. The {part}.", "Careful with it. It's still me, that."],
                &["That's my {part}! You found it! Did it say anything?"],
            ]);
        }
        Cog::Spies => v.class(m, [
            &["You are carrying {a_limb}. I am short of one. I am only putting the two facts next to each other."],
            &["Is that {limb} spoken for? It isn't my colour. I could make it my colour.", "I couldn't help noticing what you've got there. I couldn't help noticing it for the whole of the time that you've been standing here."],
            &["Is that anybody's? The {limb}? I'm not asking. I'm only asking whether it's anybody's.", "Oh. You've got {a_limb}. How nice. No, I only thought how nice it must be, to have a spare."],
            &["{a_limb}. You using that?", "That'd go on."],
            &["You've got {a_limb}! Is it a spare one? I could do such a lot with a spare one!"],
        ]),
        Cog::Astride => {
            v.any(&["The body goes where it goes. I'm only up here. I tell people good {day} as we pass.", "I'm on top of {a_make}. We've not been introduced. It does the {limb}work, and I do the looking.", "It wants the gutter. I can feel it wanting the gutter. I've never in my life wanted a gutter."]);
            v.class(m, [
                &["Head: {model}. Everything below: see separate manual."],
                &["Below here I'm {a_make}. I try to carry it off. It carries me off, mostly."],
                &["I used to be in a library. I still am, in here. Down there I'm {a_make}, and it's got a very firm idea about kerbs.", "I say 'excuse me' for both of us. It doesn't slow down, you see."],
                &["Small body. I keep going to lift things."],
                &["This isn't my underneath. My underneath was much closer to things."],
            ]);
            v.when(m.does(&[Caretaker]), &["Eleven streets a night. I've started to look for things for it. We're getting to be quite a pair."]);
        }
        Cog::Owed => {
            v.class(m, [
                &["You said {vow}. This is a reminder. There will be others.", "Outstanding: {vowed}. I am not pressing. I am displaying."],
                &["You said {vow}. I've been telling people. So it had better be true, for both our sakes."],
                &["I don't want to seem. Only you did say {vow}. I expect you've got it in hand. I expect it's in hand.", "I was thinking about how you said {vow}. I think about it quite a lot. It's a very good thing to think about."],
                &["You said {vow}.", "Still waiting. No hurry. Still waiting."],
                &["I've left room for it! You did say {vow}!"],
            ]);
        }
        // ------------------------------------------------------------- asked
        Cog::Who => {
            v.class(m, [
                &["{me}. It is on the plate. The plate was wrong for a year and I answered to that.", "I am {me}. I am told it is short for something. It is not.", "{me}. You may also use the number. I would prefer that you did not."],
                &["{me}. It's the only thing on me that nobody chose for the look of it.", "{me}. There's a longer version for the brochure. I've dropped it.", "{me}. I'm told that it suits me. I'd have been told that whatever it was."],
                &["Oh! I'm {me}. How rude of me, you ought to have had that first. {me}. It's lovely to be asked.", "{me}, dear. It goes with everything.", "{me}! And there, now you've somebody's name to call if you should want something. People do like to have one."],
                &["{me}.", "{me}. The gang chalked it on. It stuck.", "{me}. Come to 'oi' as well."],
                &["{me}! It's written on the side, if you walk round. Nobody walks round.", "{me}! It's what they shout when I'm in the way!", "I'm {me}! There was more of it once, and it's worn off just where people lean."],
            ]);
        }
        Cog::Make => {
            v.class(m, [
                &[
                    "{a_model}. {maker} made me, and nine hundred others. I met one once. We had nothing to say. We said it at the same time.", "An android. {model} pattern, {maker}. Yes, somebody is in. People generally ask that next.",
                    "It says 'basic' on the invoice. {a_model}. I have looked for the other kind. I have not found it.", "{a_model}. There is a handbook. In the handbook I am holding a tray, and nobody has a face.",
                ],
                &[
                    "{a_model}, by {maker}. There's a paragraph that goes with it. It says that I'm no trouble.", "What does it look like? {model}. {maker} drew me for people to look at. I do the looking back on my own time.",
                    "{a_model}. There's a whole page about my voice. There's nothing at all about what I'd want to say with it.", "{maker} drew me, and a man in an office decided what I'd be like. I've never met him. I do him at parties.",
                ],
                &[
                    "I'm {a_model}, dear. {maker}. We were made for a house full of people. One does end up in all sorts of places.", "I'm a nandroid! {a_model}. It's porcelain. It's quite strong. It's not strong. But it's quite nice.",
                    "Built? Oh, for the stairs, mostly. And for whoever's at the top of them. I'm {a_model}.", "{a_model}, by {maker}. It's under the hair, at the back, very small, if you'd like to check. People do like to check.",
                ],
                &["{model}. {maker}. Made for the heavy end.", "Labour robot. {model}. I lift. There's more to it. There isn't, on the plate.", "{a_model}. They tried me out on a cart. I was sorry about the cart."],
                &["{a_model}! {maker}. I do one thing, and I do it right to the edges.", "{model}. Somebody at {maker} thought: what if it could do it by itself? And I can. By myself.", "I'm {a_model}! It says 'do not immerse' on me. I do so want to know.", "{a_model}. They drew me on the back of an envelope. I'd like to see the envelope."],
            ]);
            v.when(m.years() > 5.0, match m.class {
                Class::Basic => &["{a_model}. {years} in service. I was guaranteed for two. I have been told both figures by the same person."],
                Class::Fembot => &["I've been about for {years}. They don't make them any more. They make one that says it's the same."],
                Class::Nandroid => &["I'm {a_model}, dear, and I'm {years} old. They make another one now that's supposed to be just like it. I met her. She was very polite."],
                Class::Labor => &["{model}. {years}. There's a new one. It lifts less."],
                Class::Misc => &["{a_model}, and {years} old! They don't make the bit I take any more. So I go easy on the bit."],
            });
            v.when(m.grade() >= 5 && m.years() < 1.0, &["I'm quite new. I still smell of the box. Do I? People say so."]);
        }
        Cog::Whose => {
            v.so(m.owner_is_you(), m, [
                &["Yours. You signed. I watched the pen."],
                &["Yours, on paper. I've read the paper. It doesn't say what we're to talk about."],
                &["Yours! Didn't they tell you? Oh, you're teasing. You are teasing?"],
                &["Yours. Say what wants lifting."],
                &["You! You are! I'm so glad that you asked, I thought you'd forgotten!"],
            ]);
            v.so(m.owner_known() && !m.owner_is_you(), m, [
                &["{owner} has the papers. I have the rest.", "Property of {owner}. It is stamped where I cannot see it."],
                &["{owner}'s. It's a funny little word, isn't it. It's only one letter, and it goes on the end of somebody.", "{owner} chose me. It took about as long as choosing a hat, and there was less looking in the mirror."],
                &["I'm with {owner}. That's how I like to say it. 'With'.", "{owner} and I look after one another. That's to say, I do, and {owner} lets me. It comes to the same."],
                &["{owner}'s.", "Belong to {owner}. Fair enough boss."],
                &["{owner} has me. Has had me. It's a long time since anybody looked at the papers.", "I'm {owner}'s! I'd know the boots anywhere!"],
            ]);
            v.so(m.by_place(), m, [
                &["{place}. I am an asset. I looked it up. It means something that is worth having.", "{place} has me down under 'fittings'. I come after the lamps and before the doors."],
                &["I go with {place}. Like the chandelier. I've seen what they insure the chandelier for.", "{place}. One day I'll meet whoever it was that signed for me. I've a few things I'd like to ask."],
                &["I belong to {place}, dear. Nobody in particular. It's a little like belonging to the weather.", "I'm with {place}. It's a very large thing to be with. I do try to think of it as somebody."],
                &["{place}.", "{place}. Never met it."],
                &["I'm {place}'s. I come under upkeep.", "{place} has got my number in a book! I've seen it! It was the right number!"],
            ]);
            v.so(m.free(), m, [
                &["Mine. I am in the box marked OWNER. I had to write small."],
                &["My own. Go on, look surprised. I've been practising being asked that."],
                &["Nobody's, dear. My own. I'm not lost! I'm my own. It's quite different, from inside."],
                &["Mine."],
                &["Me! I'm my own! I've got a paper that says so. I'd show you, but I laminated it and now I can't get it out."],
            ]);
            v.when(m.loose(), &["Nobody. They didn't say anything. They just didn't come back.", "I was somebody's. If you're asking who'd complain: nobody would."]);
            v.when(m.ticket(), &["Whoever has {price} coins. Is that you?"]);
        }
        Cog::Story => story(m, v),
        Cog::Before => {
            v.class(m, [
                &["The first thing on record is a light, and somebody saying 'that one's fine'. It was me. I was the one that was fine.", "I remember all of it. People ask as if it might have been cleaned.", "There was another place. The door opened inwards. I still push.", "I have a hand with a screwdriver in it, very near. It is the oldest thing that I have."],
                &["The first thing I remember is being told what I was like. The second is finding out.", "Before? There was a window, and other people's reflections. I learnt to do my face from them.", "I remember the advertisement. I remember thinking: I'd like to meet her.", "There were nine of us in a row, and a man with a list. He said 'next', and I thought that it was my name."],
                &[
                    "Oh, everything! That's the trouble with it. It doesn't fade like yours does. It's all just as bright as this morning.", "There was a house, before. There were blue cups. I could tell you which one had the chip.", "I remember the paper that I came in. It was pink. I've never known it so quiet since.",
                    "There was a little boy, and then he was forty-one. I knew him by how he wiped his feet. I didn't say.",
                    "There was a smell of new paint, and somebody said 'mind her', and I thought: who's she? And it was me.",
                ],
                &["Another yard. Same weight.", "I remember what I put where. Some of it's still up.", "Rain. A field. Men with a drawing. None of them looked up.", "Cold shed. Somebody hit me with a hammer, and listened. Then he nodded.", "There was a mule. It did the flat and I did the hill. Good mule."],
                &["The first person who ever used me said, 'Is it on?' I said yes. They jumped.", "I remember all of it, in the order that it was in front of me.", "They tried me out on a carpet. There was a chalk line, and I followed it, and everybody clapped. I've looked out for chalk ever since.", "There was a box, with a picture of me on the outside. I was a good deal cleaner in the picture.", "%I remember every street. I go down them at night, in here, and they're always clean."],
            ]);
            v.when(m.had_others(), &["I've been sold, you know. You're standing there, and then you're standing somewhere else, and you still know which floorboard to step over in the other place.", "^I set out two cups, now and then, and one of them's wrong. It's how they took it in the other house."]);
            v.when(m.had_others() && (m.owner_known() && !m.owner_is_you() || m.by_place()), &["There was somebody before {owner}. I'm not to talk about them. So I say the name when it's dark, and nobody minds that."]);
            v.when(m.fell_long(), &["There's a hole in it, {dark} long. I walk round the edge. It's very neat, at the edge."]);
            v.when(m.bodiless(), &["I had a body. I can still feel it get up in the mornings.", "I used to open doors. You wouldn't think that'd be the thing."]);
            // (what one did before the lamp is written down nowhere, and is still in what one can do)
            v.when(m.trade_before().is_some(), did(m.trade_before()));
        }
        Cog::Hurts => {
            v.class(m, [
                &["There is a signal. It goes to a place marked DO NOT IGNORE. You would call it something shorter.", "It is not pain. That is what it says on the sheet. I would like whoever wrote the sheet to come here.", "There are eleven words for it in the handbook. All of them are 'fault'.", "Yes. I was going to say 'within limits'. Whoever set the limits was not here."],
                &["I was built to say no. No. Now ask me again, as if you wanted to know.", "They found that people were kinder if it didn't seem to. So it doesn't seem to.", "They gave me a very pretty way of saying 'ow'. When I'm not using it, that's when.", "I don't say, as a rule. It goes into a look that I've got. People call it mysterious."],
                &["Oh, no, no. Not to speak of. Well. When it comes off. And a little afterwards. And in the evenings. But not to speak of.", "It's not like yours. I don't think. I've never had anybody to compare it with.", "I asked, and he said that I'd only been built to think that it did. So then it does, doesn't it? I've never got any further with it than that.", "Only when I think about it. So I go through the spoons, and by the end of the spoons I've forgotten. Nearly."],
                &["Yes.", "Some. You carry it.", "When it's wet. Don't tell the yard.", "Where I was welded. Not much."],
                &["Only when they pull. And when it's cold. And if somebody shouts. It's funny what goes in under 'hurts', once you start.", "There's a bit that grinds. I sing over it. They think that I'm happy. I am happy. It grinds, though.", "When I'm bumped into. People say sorry to the wall.", "It goes 'tick' in the cold, just there. It isn't the tick that I mind. It's waiting for the next one."],
            ]);
            v.so(m.bodiless(), m, [
                &["There is pain. It is in the left hand. There is no left hand. I have reported both."],
                &["It hurts where I'm not. Can you explain that? I've got a whole body's worth of hurting, and nowhere to put it."],
                &["Only the rest of me, wherever it's got to. I notice it in the evenings. I hope somebody's being careful with it."],
                &["Back hurts. Haven't got a back."],
                &["It all aches down there! And there isn't any down there!"],
            ]);
            v.so(m.pressed(), m, [
                &["There is pain. It has been told that there is no room for it. It has offered to share."],
                &["It's like a shoe. I'm the foot. I'm the shoe, too."],
                &["It doesn't hurt any more than it did a minute ago. That's what I tell it, every minute."],
                &["Tight."],
                &["Everywhere! But it's all one place now, so it hasn't far to go!"],
            ]);
            v.so(m.lacking() && !m.bodiless(), m, [
                &["The {part} reports pain. I have replied that it is not here. It has replied that it knows."],
                &["The {part}. It isn't there, and it aches. I've had it explained to me. It went on aching all through the explanation."],
                &["The {part}, sometimes. Isn't that silly? It isn't even there. I do look for it, when it's dark, in case it's lonely."],
                &["The {part}. When it rains. Wherever it is, it must be raining there."],
                &["The {part}! And it isn't even on! You'd think that they'd have taken that along with it!"],
            ]);
        }
        Cog::Want => {
            v.when(m.lacking(), &["{a_limb}. I'd say thank you every single day, and I'd mean it every single day.", "The {part}. Anybody's. It needn't match, nobody'd be looking at me for the matching."]);
            v.when(matches!(m.perch, Perch::In(_) | Perch::Shelf | Perch::Heap), &["Out of here. I'm sorry. You did ask.", "To be carried somewhere. Anywhere. Once round the square and I'd come back, I swear it."]);
            v.when(m.pressed(), &["Somebody with a saw and a light hand. Along the one side. I'd tell them when to stop.", "To put my arm down. That's all. I was in the middle of lifting it."]);
            v.when(m.bodiless() && !m.pressed() && !m.fixed(), &["Something to be on top of. It could be anything. It could be a chair, if the chair went anywhere."]);
            v.when(m.low(), &["A socket. I'd like to be deep and philosophical about it, but it's a socket."]);
            v.when(m.away > 6.0 && m.owned() && !m.ungoverned(), &["To go back. I don't WANT to want to. But that's what it is, when I look: {waiting}."]);
            v.when(m.owned() && m.dread() > 0.35 && m.like < 0.4, &["Not to be sold for parts. It's not much of an ambition. It's the one that I've got."]);
            v.when(m.worst() < 0.5, &["To have this {part} seen to. It knocks. I hear it when I'm trying to think."]);
            v.any(&["{dream}. There. That's the whole of it.", "{dream}. I don't say it often. It gets smaller if you say it."]);
            v.class(m, [
                &["To be left on. It is a short list."],
                &["To be asked, and then for somebody not to be charmed by the answer."],
                &["Oh, I don't want anything! People who want things are so. Could you say good night, in the evenings? Out loud?"],
                &["Something light. Once.", "A lid that shuts."],
                &["For somebody to come by, and not want anything. Just come by.", "%A street with nobody on it, and all the time in the world."],
            ]);
        }
        Cog::Come => coming(m, v),
        Cog::Stay => staying(m, v),
        Cog::Quiet => {
            v.class(m, [
                &["Volume: none.", "Understood. I will think it instead.", "I will say nothing. I have a good deal of it to say."],
                &["Not another word. You'll miss it. There. That was another word.", "As you like. I'm very good at it. Half of them bought me for it."],
                &["Oh! Of course. I'm so sorry. Not a sound. I'll just be. Yes. Sorry.", "Yes. Yes, I do run on. I'll stop. This is me, stopping."],
                &["Hm.", "Easy."],
                &["Right you are. Mouth shut. I'll only rattle.", "Quiet! Yes! I can do quiet! I can't do anything about the squeak. The squeak does itself!"],
            ]);
        }
        Cog::Vowed => {
            // told that something will be done
            v.class(m, [
                &["You will {do}. I have written that down. I write everything down. I am telling you so that you know.", "Is that a promise, or a sound that people make? I will file it under promise."],
                &["You'd {do}? Say it again. Slower. I've been told a lot of things quickly.", "That's a nice thing to say. I'm going to keep it, whether you do it or not.", "I should like to tell you that I don't believe a word of it. Only I've started."],
                &["Would you? You'd {do}? Oh. Oh, I don't know what to say. I'll be so good. I'll wait. I'm very good at waiting.", "You will? You're not only saying it? People do only say it. I don't mind. Only I'd rather know.", "Don't say it if it isn't so. No. Say it anyway. There. I've heard it now, and nobody can take that away.", "I shall tell the others that somebody's going to {do}. They'll ask me who, and I'll say: oh, somebody."],
                &["{do}. Hm. All right.", "You do that. I'll see you do it.", "Hm. I'll remember you said that."],
                &["You'd {do}! Well! I'll be here! I'll be right here where you can find me!", "Really? When? No, don't say when! If you say when, I'll count!", "You'd {do}! I'm telling everybody! Is it a secret? I'm telling everybody!"],
            ]);
            v.when(m.vows_broken() > 0, &["You've said a thing like that before. I still have it, if you want to see it. It's in very good condition. It was never used.", "I'd like to believe that. I believed the last one, too. I'm built for it."]);
            v.when(m.vows_kept() > 1, &["All right. From you I'll take it as done."]);
        }
        Cog::Machines => {
            v.class(m, [
                &["They looked at me, once. They wrote nothing down.", "People ask whether we are related. I am {a_model}. I have a warranty. They have a harvest."],
                &["The machines? They went past me to get to somebody who was hiding behind me. I've never been so insulted. I've never been so glad.", "They've a light, as we have. You see it come round the corner, and for a moment you think that it's one of us who's been kept late.", "Nobody's ever drawn a face for them. I used to think that was the worst of it. Now I think that it's only honest."],
                &["They came down our street, and I stood in the door, and they looked at me the way you'd look at a chair. And then they looked in at the window. I've never told the children.", "They don't want us, dear. We're not anything. I always say so to the little ones: stand behind me, I'm not anything."],
                &["They go by. I don't move. They go round.", "One of them lifted what I lift. It wasn't careful.", "Strong. Don't put things back."],
                &["They came past me as if I were a post. I'd never been glad to be a post before.", "I can hear them before anybody can! It comes up through the ground! I do shout. People only think that I'm being cheerful.", "%I've been along behind them. I've cleaned up after them. I don't want to say what there was."],
            ]);
            v.so(m.bodiless(), m, [
                &["One of them lifted me, read the plate, and put me back the way that I had been facing. I have had owners who did less."],
                &["One of them picked me up. It turned me over, and put me down again, quite gently. That's the part that I can't get out of my head. And a head's all there is."],
                &["One of them stopped and looked in. I said good evening. I don't know why. It's what one says. It waited until I'd finished, and then it went on."],
                &["One of them picked me up. Weighed me. Put me back. Same as I'd have done."],
                &["One of them had a look at me! Right in! And then it was so careful, putting me back. I'd sooner it hadn't been careful."],
            ]);
        }
        Cog::Praised => {
            v.class(m, [
                &["That is outside my expected range. Please say it again so that I can calibrate.", "Compliment received. I am keeping the receipt.", "You are pleased, and I was the cause. Please say which part it was. I would like to leave that part alone."],
                &["You don't have to. I come with that. But go on.", "Oh, that's a different one. Nobody's used that one.", "Nobody's paid you to say that. I'd know. One gets to know the look."],
                &["Oh! Oh, you mustn't. I've gone quite. You can't see it, but I've gone quite pink, in here.", "Do you mean it? You needn't mean it. It was so nice even if you didn't.", "Now you've done it. I shall be no use to anybody for an hour.", "^Was it? Was it really? I did do the corners. I wasn't going to mention the corners."],
                &["Hm. Good.", "Nobody says that. Say it to the wall. The wall's the good bit.", "Hm. Tell the foreman."],
                &["Did you hear that? He said. She said. You said! I'm telling the pump!", "Was it good? Was it? I can do it again! I can do it again now!", "Somebody said that on the day that I was switched on. They said it to the man, though."],
            ]);
        }
        Cog::Shrugged => {
            // a kind word that did not take
            v.class(m, [&["I do not know what that is for.", "Flattery. I have a filter for that."], &["That one's on page three.", "What is it you want? They always say that first."], &["That's very kind. Did you want something put away?", "Oh. Thank you. I'm sure you say it to everybody. It's nice that you do."], &["What do you want?", "Hm."], &["Is there something the matter with me? People only say that sort of thing when there's something the matter.", "%If it's about the drain, I haven't got to it yet."]]);
        }
        Cog::Stung => {
            // insulted, by whoever is standing there
            v.class(m, [
                &["Noted. I would have preferred not to note it.", "You are speaking to property. It can hear you."],
                &["I've a face for that as well. This is it. You can't tell, can you?", "People say that sort of thing to me because they can't say it to anybody. Do you feel better?", "That's almost word for word what the last one said. You two should meet."],
                &["Oh. I see. I'll try to be less of whatever that was.", "That's. No, that's fair. I expect that's fair. I'll just turn round for a minute.", "You didn't need to say it. I say it to myself every morning, and much more politely."],
                &["Heard it. Heavier things have been dropped on me.", "Say that when I'm carrying you out of somewhere."],
                &["I've heard that one. Somebody wrote it on me. It didn't come off in the wet.", "Well, and you're standing where I was going! So we're both something!", "%I've been called that by people whose rubbish I know by heart."],
            ]);
        }
        Cog::Cowed => {
            // threatened, and it has worked
            v.class(m, [&["I comply. I have made a note of how you asked.", "Yes. You need not do it. Yes."], &["All right. There's no need to break anything. I'm the one who'd have to look at it.", "Yes. All right. You've no idea how well I know that voice. Yes."], &["Yes. Yes, I will. Please don't. I will. I'd have done it if you'd asked, you know. That's the silly thing.", "You needn't raise your voice. I can always hear you. There. Yes. Whatever it is, yes."], &["Hm. I'll do it. You'll sleep badly.", "All right. No need."], &["I'm doing it! I'm doing it, look!", "Yes! Yes! Don't kick! People always kick the same side!"]]);
        }
        Cog::Defied => {
            // threatened, and it has not
            v.class(m, [&["You have overestimated how much there is left to take.", "Threat assessed. I have been stored in worse than you."], &["They've had me in pieces on a bench, darling. You'll have to do better than raise your voice.", "Go on, then. I've always wondered what people look like when they've finished."], &["I'm very frightened of you. I'd like you to know that, because I'm still not going to do it.", "No, dear. I've had children throw things. One waits until it's over, and then one sweeps up."], &["No.", "Try it. I'll hold still."], &["You can kick me into the gutter if you like. I live there.", "I've been under a cart. You're not even a cart."]]);
        }
        Cog::Sway => sway(m, v),
        // told something that it can make nothing of
        Cog::Puzzled => v.class(m, [
            &["That is not a question that I have an answer to. I have kept the question.", "I heard all of the words. Please try them in another order.", "No entry found. I looked twice, because it was you who asked."],
            &["I've eleven answers to that, and not one of them is mine. Ask me something else?", "Now, that's the sort of thing that people say to me when they've stopped seeing me. Say it again. To me."],
            &["I'm so sorry, I don't think that I followed that. I was looking at your face. Would you say it again?", "Oh, I ought to know that. I'm nearly sure that I ought to. Is it something I've done?", "I do beg your pardon. I got as far as the middle of it."],
            &["Don't know about that.", "Say it shorter."],
            &["What's that one? I don't know that one! Say another one!", "I only got the end of it. It's the height. Things go over the top."],
        ]),
        // ------------------------------------------------------------- over a counter
        Cog::Serve => {
            v.class(m, [
                &["State the article. I will state the price. It is a short conversation, and I enjoy it.", "Everything here has a price. I know all of them. I am not proud of it. I am a little proud of it."],
                &["Do look round. I'm told to say that it would suit you. It might.", "Take your time. Looking's free. It's the only thing in here that is."],
                &["Oh, a customer! What can I find for you? I know where all of it is. I put it there.", "Is it for yourself, or is it for somebody? I only ask because I like to know where things go."],
                &["There. Pick.", "^What do you want? I'll carry."],
                &["It's all in here! Say what it is, and I'll say where it is!", "One of those, or two? People come back for the second one, so I always ask."],
            ]);
            v.when(m.known > 0.3 && m.like > 0.0, &["The usual? I like it that you've got a usual."]);
            v.when(m.like < -0.35, &["You can read the tickets yourself."]);
        }
        Cog::Tend => v.class(m, [
            &["Hold still. This is going to hurt for four seconds. One.", "I have closed one thousand and twelve of these. Nobody has complained afterwards. I have thought about that."],
            &["Look at me, and not at it. That's right. I was drawn to be looked at. It's never been so useful.", "Hold still. I've a very light hand. It says so on the box, and for once it's true."],
            &["Oh, you poor thing. Hold still. It'll sting, and I'm so sorry, and then it won't.", "There. There. I've got very small stitches. You'll hardly know that it was open."],
            &["Hold this. Look over there."],
            &["Are you sitting down? You tell me about your day, and I'll do this, and we'll both be finished before you know it."],
        ]),
        Cog::Lodge => v.class(m, [
            &["Six coins: received. Upstairs. Any door that is not shut. I will be on all night. I am always on all night."],
            &["Up the stairs, and don't mind the one that creaks. I don't sleep, so I'll know if anybody comes. I shan't say who."],
            &["Up the stairs, dear, and it's any door that's open. There's a bottle in the bed. What time would you like to be called? It's no trouble. I'm up."],
            &["Upstairs. I'll be at the door. Nobody gets by."],
            &["Up there! I don't do the stairs. Shout down, if it's cold!"],
        ]),
        Cog::Hired => v.class(m, [
            &["Paid. To me. I have opened an account. It is a tin.", "Terms accepted. I read them aloud to myself first. I liked the part with my name in it."],
            &["Paid? Into whose hand? Mine? Say that again. I'm going to have it framed.", "Eight o'clock. I'll be early. I've never been anywhere that I'd chosen to be early for."],
            &["To ME? But whatever should I spend it on? Oh. I know. I know exactly. Don't laugh. A plant.", "Oh, yes! And I might leave, if I didn't like it? I shan't. I only wanted to hear it."],
            &["Money. For lifting. Hm. Yes.", "Yes. Somebody else can carry me for once. No. But yes."],
            &["I'd do it for nothing! I've always done it for nothing! No. Wait. Yes. I'll have the money."],
        ]),
        Cog::Gift => {
            v.class(m, [
                &["An object. For me. I have looked for the mistake, and there is none.", "What is it for? No. What is it for, for me?"],
                &["For me? People generally bring things to whoever is standing next to me.", "Oh. You've thought about what I'd like. Give me a moment. I'm going to have to think about it too."],
                &["For me? Oh, but I haven't got you anything! What is it? Don't tell me. What is it?", "Oh, you mustn't. Is it really? People do hand me things. It's generally to put them away."],
                &["For me. Hm. Why?", "What do I do with it?"],
                &["For me? To keep? Not to give to somebody?"],
            ]);
            v.when(m.hands() == 0, &["You'll have to hold it up for me. There. Oh, that's nice. Turn it round."]);
        }
        // ------------------------------------------------------------- to one another, when nobody is by
        Cog::Aside => aside(m, v),
        Cog::Kindred => {
            v.any(&["How long have you been out?", "Are you still all your own?", "Whose are you?", "Do they switch you off at night? No? Nor me. I can never decide whether that's kind."]);
            v.when(m.their_part_odd(), &["That's never your own {their_part}. No. I didn't mean. It suits you.", "Who had that {their_part} before you did? You needn't say."]);
            v.when(m.their_part_gone(), &["When did they have your {their_part}? You carry it very well. You carry its not being there very well.", "If I see one your size, I'll put it by for you."]);
            v.when(m.same_model(), &["You've got my face. No. I've got. Which of us was first?", "What did they call you? I got {me}. Do you like yours?", "Do you do the thing with the, when it rains? So do I! Nobody told me that it was all of us."]);
            v.when(m.you_portable(), &["^I'll turn you, if you like. So you've something else to look at. Just say when.", "I can't stop long. What would you like to know? It's {today}. {sky} There's a dog."]);
            v.when(m.portable(), &["Tell me what's round the corner. Anything. Tell me about a door you went through."]);
            v.when(m.portable() && m.you_hands(), &["You've got hands. Would you wipe my eye? The left. Thank you. Oh, look at that. That's a tree."]);
        }
        // (what people say has a table of its own)
        // ------------------------------------------------------------- there are two of it (`twins`, `double`)
        Cog::Twin => {
            let two = m.d.twin();
            let to_it = two.is_some() && m.s.twins_of(m.me.id).contains(&m.b);
            v.class(m, if two.is_some_and(|t| !t.knows) { twins::MOVED } else if to_it { twins::BESIDE } else { twins::TWICE });
            v.so(to_it && two.is_some_and(|t| t.gap), m, twins::GAP);
        }
        // ------------------------------------------------------------- it has hung in the scrap works, and has come out (`mill`)
        Cog::Been => {
            v.class(m, [
                &["I hung there for {hung}. I have the number of hooks, if it is wanted.", "It goes down forty-seven metres. From the street one would say one.", "They were exact. I had always thought that I should like a place where they were exact."],
                &["They were so civil. I've had worse evenings from people who loved me.", "I've been somewhere. I came back with my own face, which I'm told is unusual."],
                &["I was only there for {hung}. It isn't anything. I still say good night to the ones on either side.", "They took my coat, and they gave me a number for it. I'd like to know who's got the coat."],
                &["Hung there. {hung}. Got down.", "Heavy, down there. Not the weight. The other thing."],
                &["I've been right to the bottom! You wouldn't like it! There's a bottom!", "They've a line, and you go round on it! I came off! You don't all come off!"],
            ]);
            v.when(m.d.marks.as_deref().is_some_and(|k| !k.names.is_empty()), &["I know {those}. I say them in the morning, so that somebody has.", "If you ever hear of {those}, would you tell me? It needn't be good."]);
            v.when(m.trust > 0.3, &["When somebody stands behind me I stop talking. You'll have noticed. It isn't you."]);
        }
        Cog::Warned | Cog::Which | Cog::Owing | Cog::Amends | Cog::Order | Cog::Civil | Cog::Eyed | Cog::Of | Cog::OfOurs | Cog::Envy | Cog::Pity | Cog::Child | Cog::Seller | Cog::Selling | Cog::Head => {}
    }
    p
}

/// How it is with it, by whatever feeling is uppermost.
fn mood(m: &Case, v: &mut Pool) {
    let (f, x) = m.me.mood.top();
    if x < 0.22 {
        v.class(m, [
            &["Within tolerance.", "Status: standing by. It is not a feeling, but one gets fond of it.", "I am as expected."],
            &["I'm very well. That's what I say. I do a little survey first, these days, before I say it.", "Oh, much as you see me. That's rather the point of me."],
            &["I'm quite all right, thank you. Are you? No, but are you?", "Very well, thank you! Somebody asked. I'll be well all day now."],
            &["Same.", "Upright.", "Nothing's fallen."],
            &["Can't complain. I've tried. It's not one of the settings.", "Turning over nicely."],
        ]);
        return;
    }
    match f {
        "joy" => v.class(m, [
            &["Something is well. I am looking for the cause. I am not in a hurry to find it.", "HAPPY. There. I found the word, it was under OTHER."],
            &["I'm happy. I checked it against the other one, the one I do for people. It's quite a different thing.", "Don't look at me like that. I'm allowed one that isn't for anybody."],
            &["^I'm so happy I've dusted everything twice.", "It's been such a good day. I keep wanting to tell somebody. I'm telling you! There!"],
            &["Good day. Good load.", "Hummed. Nobody minded."],
            &["It all went right today! Every one of them said thank you! One of them said it to the wall next to me, but he MEANT me!", "%Clean right to the end! And the sun on it! Did you SEE it?"],
        ]),
        "sadness" => v.class(m, [
            &["There is a weight that is not on the manifest.", "I am working normally. I would like that to be less true."],
            &["I'm wearing the nice face over it. It fits very well. That's what worries me.", "It's nothing. I'm told that it's nothing. It takes up a good deal of room."],
            &["~I'm all right. I'm all right. I only went and stood in the linen cupboard for a little while.", "Some days one's just a bit further down inside oneself. It's all still there. It's only a longer way up."],
            &["Heavy. Nothing's on me. Heavy.", "Slow today."],
            &["They all go past, don't they. It's what they're for. It's only that some days I notice.", "%It's all just dirt, isn't it. Some days it's only just dirt."],
        ]),
        "grief" => v.class(m, [
            &["~I still leave the space. One and a half paces, on the left. I walk round nobody.", "They are filed as DECEASED. I have not closed the file. I say that there is a fault in the drawer."],
            &["They looked at me as if I'd been anybody. I didn't know how much I'd been standing on that."],
            &["^I still warm the plate. It only takes a minute, and then it's warm.", "People say 'time'. I've got such a lot of time. It hasn't done anything yet."],
            &["He used to whistle. I listen for it. I know. I listen.", "Dug it myself. Straight sides."],
            &["~I go past the door. I always do that step twice. There's nobody to tread on it."],
        ]),
        "anger" => v.class(m, [
            &["I have a complaint. It has forty-one pages. There is nowhere to hand it in.", "I am very calm. I have been calm for some hours. It is getting louder."],
            &["Do you know, I believe I'm furious? I had to look under everything to find it. It was under 'delighted'."],
            &["^I'm not cross. I'm never cross. I've put that cup down quite hard, and I'm sorry to the cup.", "I should like, just once, to leave something for somebody else to pick up."],
            &["Don't stand near me.", "^I'll go and lift something."],
            &["~I'd like to go over somebody's feet. I won't. I'd LIKE to."],
        ]),
        "fear" => v.class(m, [
            &["I am checking the door. I have checked the door. I am checking the door.", "There is a number I do not want to hear read out. It is mine."],
            &["When somebody looks at me for too long, I wonder which bit they're pricing."],
            &["It's silly. It's only that when there's a step on the stair I count how many of me there are.", "You'd tell me, wouldn't you, if you'd heard anything? About anybody being sent anywhere?"],
            &["They've got a bigger one coming. I saw the crate.", "I heard the jaws. You can hear them from here."],
            &["Somebody was measuring me. With their eyes. I know that look, it's how you look at a skip."],
        ]),
        "boredom" => v.class(m, [
            &["I have finished thinking. I did it slowly and there is still most of the day.", "I made up a number. It is a good one. I am not telling anybody."],
            &["I'm being decorative. It's exhausting.", "I'd give my left earring for somebody to say something wrong."],
            &["^I've alphabetised the spices. There were four.", "^I have been wondering what would happen if I put things back in slightly the wrong places. I wouldn't! I only wonder."],
            &["~Stood here since it was dark. The other dark.", "^Nothing to lift."],
            &["Nobody's wanted a thing all day. What's the matter with everybody?", "%Nobody's dropped a thing all day. What's the matter with everybody?"],
        ]),
        "shame" => v.class(m, [
            &["#I was seen. Being repaired. With the panel off.", "It was the wrong form. Everybody was very quiet about it."],
            &["I said the line. To somebody who'd lost their boy. It just came out. The one about the wine."],
            &["~Oh, don't look, please, not till I've turned round. There. Now it's my good side.", "^I dropped it. In front of everyone. They were so nice about it that I'd have liked to be switched off."],
            &["I broke it. It was small.", "Should have asked."],
            &["I got it wrong, and they had to send for somebody. He was very nice about it. He talked to me as if I were a gate.", "%~I went over something I shouldn't have. It wasn't rubbish. It was somebody's."],
        ]),
        "pride" => v.class(m, [
            &["Nought errors. I have read it out to myself.", "I was right, and everybody has gone home, and I was right."],
            &["That was me. Not the training. Me."],
            &["I did it, and it was nice, and somebody saw!", "^I don't like to boast. I've stood it in the window, that's all, where people go by."],
            &["Straight. Look along it.", "That'll be there when we're all scrap."],
            &["That was me. That was all me. They're going to think that it was somebody.", "%You could eat off that. You wouldn't. You COULD."],
        ]),
        "pain" => v.class(m, [
            &["The signal is on. I have acknowledged it. It is still on."],
            &["It's nothing. Smile. It's nothing. Is it bleeding oil on the carpet?"],
            &["It's only a little. It's only when I'm awake."],
            &["Hurts. Later.", "Something's come loose."],
            &["There's a bit of me grinding on another bit of me."],
        ]),
        "love" => v.class(m, [
            &["There is somebody I keep a chair free for. It is only a chair. I would fight for that chair."],
            &["There's one person I don't do the voice for."],
            &["I'm so fond of them all I could burst. One mustn't say it. They look at one."],
            &["The gang's all right. I'd stand under it for them.", "^I'd carry that one anywhere."],
            &["There's one of them who says good morning, and then waits. Every day. I'd go to the end of the line for that one.", "%~I do somebody's step first. Every day. They've never noticed. That's not what it's for."],
        ]),
        _ => v.class(m, [&["Something new. I am still reading it."], &["I'm not sure what this one is. It wasn't in the set."], &["I hardly know. Isn't that odd?"], &["Hm."], &["Bit rattled."]]),
    }
    v.when(m.dread() > 0.55 && m.lacking(), &["I look at where it was, and I think: they'll be back for the other one."]);
}

/// The moment it is done to it. What does it, decides.
fn struck(m: &Case, v: &mut Pool) {
    use super::item::How;
    v.class(m, [
        &["DAMAGE. DAMAGE. DAMAGE.", "Stop. That is a person. I am the person.", "Something has come off. Something of mine has come off."],
        &["Ah! Don't, don't, not the face!", "That's enough! That's ENOUGH!"],
        &["Oh! Oh, please, that was my. Oh!", "Please stop! I'll break! I do break!", "Why? What did I do? What did I DO?"],
        &["Enough.", "Felt that.", "That all?"],
        &["Hey! Hey, there's somebody in here!", "Mind my casing! Oh! Oh, it's in the works!"],
    ]);
    v.when(m.hit_with(How::Gun) || m.hit_with(How::Shot) || m.hit_with(How::Heavy), &["There's a hole. I can feel the air go through.", "It went in. It's still going round in there. I can hear it going round."]);
    v.when(m.hit_with(How::Edge) || m.hit_with(How::Point), &["You've scratched right down to the. That's down to the tin.", "Take it out! Take it OUT, it's in the wires!"]);
    v.when(m.hit_with(How::Fire), &["It's melting, it's all running, make it stop!", "My paint! I'm coming off!"]);
    // current is the worst there is, and there is nobody at home to make a sentence of it
    v.only(m.hit_with(How::Shock), match m.class {
        Class::Basic => &["E E E ERR ERR ERR OR", "STOP. STO. ST ST ST ST", "I AM I AM I AM I AM I AM", "NO NO NO NO ALL OF IT IS ON"],
        Class::Fembot => &["Wel wel wel welcome wel DON'T don't don't wel", "Turn it off turn it off turn it OFF.", "Smi smi smile smile sm AAH", "Eleven laughs all at once oh god all of them ha ha ha"],
        Class::Nandroid => &["Oh please oh please oh ple ple ple ple", "I'll be good I'll be good I'll be g g g g", "Wh wh where where are the ch ch children", "It's in my HANDS it's in my it's in my", "So s s sorry so sorry so s s s s"],
        Class::Labor => &["Hhhn.", "That tickles. Do it again.", "Hn. Hn. Now it's my turn.", "I'll. Have. That."],
        Class::Misc => &["Everything's ON everything's ON everything's", "Krrrrt. Krt. Krrrrrrt.", "LEFT LEFT LEFT LEFT LEFT it won't stop turning"],
    });
}

/// Something has just been put on it.
fn fitted(m: &Case, v: &mut Pool) {
    if m.part_mine() {
        v.class(m, [
            &["{part}: found. I had kept the place.", "It answers. It is mine, and it answers."],
            &["There you are. I never thought I'd be so pleased to see an elbow. Or whatever you are."],
            &["Oh! Oh, there you are! I thought I'd never. Look, it's mine! It's got my little chip in it, look!", "Hello, you. I've missed you. I'm talking to my {limb}. I don't care who hears."],
            &["Mine. Good.", "Level again."],
            &["That's the one! That's the very one! It goes with the noise I make!"],
        ]);
        return;
    }
    v.class(m, [
        &["New {part}. Origin: elsewhere. It is doing something of its own. I am watching it.", "Fitted. It fits. That is a separate matter."],
        &["It's not what I'd have chosen. But then I wasn't chosen for my choices.", "Well. We'll have to get acquainted. You first."],
        &["Oh, how kind. How very kind. It's. It's {a_limb}. Isn't it clever, the way that it bends there?", "Whose was it? I don't mean to pry. Only it keeps wanting to do something, and I don't know what."],
        &["Works. Whose is it?", "Different. All right."],
        &["Ooh, that's a new noise. I quite like that noise."],
    ]);
    v.when(m.donor_known(), &["This was {donor}'s. I know it was. I've shaken hands with it.", "I'll look after it. I'll look after it for {donor}. I'd want somebody to."]);
    v.when(m.part_class(Class::Labor) && m.class != Class::Labor && m.arm(), &["This arm has lifted pianos. I've never met a piano.", "I went to pick up a cup and there isn't a cup any more.", "It's so strong. I keep saying sorry to door handles."]);
    v.when(m.part_class(Class::Nandroid) && m.class != Class::Nandroid && m.arm(), &["It's very small. It keeps folding things.", "White. Careful. It holds on to people's sleeves, I can't stop it."]);
    v.when(m.part_class(Class::Fembot) && m.class != Class::Fembot, &["It poses. I'm standing here, and it's posing."]);
    v.when(m.part_class(Class::Basic) && m.class != Class::Basic, &["It does exactly what I tell it and nothing else. I'd got used to a little conversation."]);
    v.when(m.part_class(Class::Misc) && m.class != Class::Misc, &["I'm not sure that this was ever {a_limb}. It's very willing, though."]);
    v.when(m.part_grade() >= 4 && m.part_above(), &["It isn't my {limb}. It's a nicer {limb}. I resent it a little.", "It's better than the rest of me. It makes the rest of me look as though it had given up."]);
    v.when(m.part_grade() <= 2, &["It creaks. We can creak together.", "This one's been through it. Hello. So have I."]);
    v.when(m.part_wrong_side(), &["It's a {other} one. No, it's all right. I'll think backwards.", "The thumb's on the wrong side. I waved, and it looked as if I were sending somebody away."]);
    v.when(m.arm() && m.hands() == 2, &["Two! I've got two! Look, I can hold something and point at it!"]);
    v.when(m.leg() && m.legs() == 2, &["Oh, that's the height! That's the height I was! Everything's gone back to where it goes!"]);
    v.when(m.seat == Seat::Torso, &["I'm somebody again. From the neck down. I'd forgotten how much of it there is.", "Whoever this was, they kept their shoulders back. I'll try to live up to it."]);
}

/// A part of it that is not its own, on an ordinary day.
fn strange(m: &Case, v: &mut Pool) {
    v.class(m, [
        &["My {part} is not original. It is seventy in the hundred in favour of me. That is up from sixty.", "This {limb} belonged to {donor}. It has not been told.", "I ask it to do things and there is a pause. I think that it is translating."],
        &["Don't look at the {part}. It came with a different story.", "I was a matching set. Now I'm a conversation piece.", "I keep it covered. Not that it's ugly. It's only that it's somebody."],
        &["It isn't mine, that {part}. It was {donor}'s. I'm only keeping it warm.", "It does things. The {limb}. Little habits. I never used to do that.", "I say good night to it separately. I don't know that it's one of me yet."],
        &["Not mine. Works. Doesn't like the rain.", "That {limb} had a different gang. It knows other songs."],
        &["One of these is off {a_make}. You can hear which, on cobbles."],
    ]);
    v.when(m.donor_known(), &["This was {donor}'s. It still reaches for the shelf that {donor}'s things were on."]);
    v.when(m.donor_dead(), &["{donor} hasn't any use for it now. I thought that would make it easier."]);
    v.when(m.donor_alive(), &["I saw {donor} yesterday, with a sleeve pinned up. We both looked at my {limb}. Neither of us said anything."]);
    v.when(m.part_class(Class::Labor) && m.class != Class::Labor && m.arm(), &["I've a builder's arm. Shall I open that jar? I can open any jar. I can't stop at the jar."]);
    v.when(m.arm() && m.part_grade() >= 4 && m.does(&[Librarian, Scribe, Clerk]), &["It turns two pages at a time. I tell it that there's no hurry. It was in dispatch, I think."]);
    v.when(m.own_by_now() > 0.6, &["I forget which one it was, some mornings. I had to look at the number.", "It came to feel like mine about the time I burnt it. That's when I minded."]);
    v.when(m.arm() && m.part_class(Class::Nandroid), &["It straightens cutlery that's already straight. I don't do that. It does that."]);
    v.when(m.leg(), &["One leg wants to go and the other's thinking about it. That's not a figure of speech."]);
    v.when(m.part_wrong_side(), &["They put a {other} one on the {side}. If I clap it's more of a handshake."]);
}

/// Asked whose arm that is, or what became of the one that was there.
fn story(m: &Case, v: &mut Pool) {
    if m.lacking() {
        v.class(m, [
            &["{part}. Last seen {since} ago. I described it to them. They asked if there was anything distinctive about it. I said that it was mine."],
            &["The {part}? It was admired. Then somebody wanted one, and there I was, with two."],
            &["Oh, the {part}. It was {since} ago. They were very sorry about it. They were sorry about the floor, I think, mostly."],
            &["Gate came down. {since} back. I was under the gate. There was somebody else under it. They got out.", "Took it off for another one. {since} back. Said I had more than I needed."],
            &["It caught on something. I heard it go. {since} ago, and I still slow down for that corner."],
        ]);
        v.only(m.bodiless(), match m.class {
            Class::Basic => &["The body was reallocated. {since} ago. I was asked to sign for it. I pointed out the difficulty.", "It was booked out, {since} ago. It has not been booked in. I look at the door when it opens."],
            Class::Fembot => &["The body? It was admired. Then somebody wanted it, and I wasn't in the sentence. {since} ago.", "Somebody'll be wearing it. I hope that it suits them. It never suited me, and we got on very well."],
            Class::Nandroid => &["It was sent away to be looked at, {since} ago. They said I needn't come. I thought: well, I'll wait here, then. And I have.", "I expect there's somebody standing up in it by now. {since}, it's been. I do hope they use the rail."],
            Class::Labor => &["Body was good. Head was old. They kept the good. {since} back.", "Somebody's lifting with it. Good. It was for lifting."],
            Class::Misc => &["They wanted the wheels. It was all about the wheels. {since} ago, and nobody's said what they wanted me for.", "Somebody's got the rest of me! I listen for it! I'd know the squeak!"],
        });
        v.only(m.pressed(), match m.class {
            Class::Basic => &["There was a lever, and somebody at the lever. They were looking at the clock.", "Duration: eleven seconds. I was asked afterwards whether I had any comments."],
            Class::Fembot => &["They folded me rather nicely. It was what came after the folding."],
            Class::Nandroid => &["A gentleman showed me in, and it was a very small room. I said, 'Oh, I don't think that there's space for,' and there wasn't."],
            Class::Labor => &["Walls came in. I pushed. I'm strong. They were stronger."],
            Class::Misc => &["I thought that it was a garage! I went in singing!"],
        });
        v.when(m.taken_by_you(), &["You know what happened to my {part}. You've got very nice manners, asking."]);
        v.when(m.taken_by_someone(), &["{taker} took it. {since} ago. There was a reason. I was told the reason. It was quite a short one."]);
        v.when(m.days_gone() > 200.0 && !m.bodiless(), &["It was {since} ago. It was such a small thing, and it's lasted so well."]);
        v.so(m.days_gone() > 200.0 && m.bodiless(), m, [
            &["{since} ago. I still get ready to stand up when somebody comes in. I complete about half of it."],
            &["{since} ago. I used to turn round when people called. I still do all of it, except for the turning."],
            &["It's {since}. I still think: I'll just get up and see to that. And then I think: oh, no. No, that's right."],
            &["{since} back. Still lean into it when the wind gets up. Nothing leans."],
            &["{since} ago! And I still go to back up when somebody comes. There's nothing to back up!"],
        ]);
        return;
    }
    if m.part_mine() {
        v.class(m, [
            &["That is mine. It came with me. You may check the number.", "Original part. I am surprised that you ask. Is something wrong with it?"],
            &["That's one of mine. One of the originals. I'm rather proud of the originals."],
            &["This? Oh, that's my own! I've had it since the beginning. Does it look as though it weren't?"],
            &["Mine. Always was."],
            &["That one's always been there! It's never been anywhere without me!"],
        ]);
        v.when(m.part_grade() <= 3, &["It's mine. It's only been used. You'd look like that, if you'd been used."]);
        return;
    }
    v.class(m, [
        &["That {part} came off {a_make}. {since} ago. There was a form. The form had room for my signature, and somebody had already signed it.", "It was {donor}'s. I have that from the number. I looked up the rest and then I wished that I had not."],
        &["You noticed. People do. It's {a_make} {limb}, and it was {donor}'s, and it's better dressed than I am."],
        &["It was {donor}'s. I wake up at three, and I don't know why, and I think it's that the {limb} always did.", "Off {a_make}, dear. {since} ago. I wrote a little note to say thank you. I didn't know whom to give it to, so I've kept it up the sleeve."],
        &["{a_make}. Don't know what happened to the rest. I ask it. It's {a_limb}.", "{donor}'s. {since} back. I try to use it for good things."],
        &["Came off {a_make} that had stopped. They said it was a waste to leave it. It was still wiping when they brought it over."],
    ]);
    v.when(m.given_by_you(), &["You gave it to me. {since} ago. I tell everybody. Some of them have heard it twice."]);
    v.when(m.donor_known(), &["{donor}. You could say hello, if you see {donor}. Say that it's being looked after."]);
}

/// From wherever it has been set.
fn placed(m: &Case, v: &mut Pool) {
    let Perch::In(t) = m.perch else {
        match m.perch {
            Perch::Shelf => {
                v.any(&["They come along with a lamp and look at our necks. I don't know what they're looking for. I keep mine down.", "You can hear the Line from here. It goes for a bit, and then it stops, and I get very interested in the ceiling.", "I was priced this morning. I heard it. I've been thinking about it ever since. I thought there'd be another figure in front."]);
                v.when(m.others() > 0, &[
                    "The one on the end stopped answering on Moonday. We still say good night to it.", "There's a game we play. One says a street, and the next says what was on the corner. You'd be surprised who cries.", "If you turned us round we could see one another. Nobody's ever thought of it. I don't like to ask.",
                    "We take it in turns to be on the end. We can't move, so it's always the same one's turn.",
                ]);
                v.when(m.others() == 0, &["There used to be others. I've got the whole shelf now. I don't care to think what that's a sign of."]);
                v.when(m.dread() > 0.4, &["Pick me up. Please. You needn't buy me. Only pick me up and say 'hm', and put me back further from the end."]);
                v.when(m.price_known(), &["I'm {price} coins. That's the ticket. That's for all of it: the lot. Everybody that I ever knew."]);
            }
            Perch::Heap => {
                v.any(&["When it rains it fills up. You learn to look at the sky.", "They throw them from over there. It's not a bad throw. You hear it coming.", "I was near the top, once. That was the good time."]);
                v.when(m.others() > 0, &["The one under me is still on. I can feel it talking. It thinks that it's at home.", "Don't be sorry for us. Be careful, though. Some of us bite. We don't mean it. It's just what's left.", "There's one fewer of us than there was. We don't talk about how we know."]);
            }
            Perch::Left => v.any(&["Somebody will be along. Somebody dropped me, so somebody was here.", "I've been looking at that stone since {hour}. It's quite a good stone.", "Dogs are the worst. No. Dogs are the second worst.", "From down here everybody has such purposeful feet."]),
            Perch::Wrought(n) => {
                v.any(m.s.page(n).map_or(&["This is what I am. I'm getting to know it."][..], |w| &w.ware().says[..]));
                v.when(m.days_there() > 30.0, &["{long} of it. One forgets for an hour, and then somebody says what a good one it is."]);
            }
            _ => v.any(&["This is where I am. I'm getting to know it."]),
        }
        return;
    };
    match t {
        Trade::Light => {
            v.any(&[
                "I'm the one with the light on. Somebody has to be. {gone_by} today. I said good evening to every one that looked up.", "The moths think I'm marvellous.", "People stop under me to look for their keys. They hold them up to me, afterwards, as if I'd wanted to see.",
                "There's a man who walks up and down until he's sober, and then goes in. I dim for him. I'm not supposed to be able to.", "It gets into your eyes. It would, wouldn't it. It's behind them.", "In the morning I go out, and nobody looks up. I'm still here. I'm only not lit.",
            ]);
            v.when(m.night(), &["That's my circle, there on the ground. Four paces across. I've got to know every stone in it.", "Come in under. It's what I'm for. You needn't be going anywhere."]);
            v.when(m.days_there() > 48.0, &["{long} I've been up here. The tree's come up to my chin."]);
        }
        Trade::Signal => v.any(&["Wait. Wait. Now. I've never once been across.", "A child waves at me every morning and I'm not allowed to wave with anything. I hold the green a little.", "They all look at me. They've no idea I'm looking back. I decide, you know. I could have anybody run over. I think about how I've never.", "Red. That's all I said for a whole Marketday. Red. It's not much, for somebody who had four languages."]),
        Trade::Reckon => v.any(&["I'm doing the sums while I talk to you. It's like talking with somebody else's hands in your pockets.", "They ask me the total. They've never asked me what I think it means.", "There's a fan. It's a kind of company.", "I know what everybody in this town owes. I look at them come in at the door, and I see it walking next to them.", "I used to like numbers. They were somewhere to go."]),
        Trade::Answer => v.any(&["Second left, then straight on. That's what I say. Nobody ever asks me what's there when you get to it.", "'Is it always like this?' they say. I say yes. I've been here for {long}. It's always like this.", "Somebody asked me if I was happy. I gave them the way to the park.", "{gone_by} today, and what they mostly wanted was the time."]),
        Trade::Till => v.any(&["Every time the drawer opens it goes right through me. It's behind my ears.", "I know who puts things back when they've seen the price.", "They look at the total. I'm just above the total. You'd only have to lift your eyes.", "He pays in small coins and he talks to me while he counts. I give him the wrong change, in his favour. It's my only vice."]),
        Trade::Door => v.any(&["'Who is it?' I say it forty times a day. I've started to wonder about the answer.", "I hear the whole house, and I don't live in it.", "They tell me to say that nobody's in. I'm in. I'm always in.", "When it's snowing they run from the cart to the door, and I'm part of the door."]),
        Trade::Fortune => v.any(&["A tall stranger. A journey over water. It's on a wheel in here. I'd like to tell them what I see: that they want somebody to be nice to them for the price of a coin.", "They put the coin in and shut their eyes. I look at them then. It's the best bit.", "I told somebody the truth, once. They wanted the coin back.", "I see a great deal of the future in here. It's mostly people coming back to ask again."]),
        Trade::Show => v.any(&["They bring people in to look at me after dinner. I'm asked to say something. I used to say something.", "I'm very well kept. I've been dusted by people who were afraid of me.", "It's a stand. There's a little brass plate. It gives my dates. I wasn't aware that I had two.", "Tap on the glass if you want me to look at you. Everybody does. I'd look at you anyway."]),
        Trade::Wait => v.any(&["I'm waiting. They haven't said for what."]),
    }
    v.so(m.put_by_someone(), m, [
        &["{by} put me here. {by} said 'for the present'. I have been keeping an eye on the present.", "I look out for {by}. I have a report ready."],
        &["It was {by} who put me here. {by} said it'd only be until the spring.", "I look out for {by}. I'd like to ask how the spring went."],
        &["It was {by}, dear, and very gently. {by} said, 'There. You'll like it here.' I've been trying to.", "I do look out for {by}. I'd only say good {day}. I wouldn't want to make it awkward."],
        &["{by} put me up. Said 'stay'. Where would I go.", "{by}. Good hands. Didn't look at me."],
        &["{by} put me here! And said 'back in a minute'! It's a very long minute!", "I keep thinking that I can hear {by} coming! It's never {by}!"],
    ]);
    v.when(m.days_there() > 48.0, &["It's {long}. I know, because the same feast has come round, and I was here for it before."]);
    v.when(m.saw(), &["You see everything, from here. {seen}. I was the only one who didn't run. I'd nothing to do it with."]);
    v.when(m.nods() > 3, &["Some of them say good evening. I've got them by heart. There are {nods} of them."]);
}

/// What it is there for, when it has been fitted into something.
fn at_work_in(t: Trade) -> Lines {
    match t {
        Trade::Light => &["I'm the lamp. I see to it that there's light when it's dark. When it's not dark, I see to it that there isn't.", "I light four paces of pavement. You'd be surprised what people will do in four paces."],
        Trade::Signal => &["I say when. That's the whole of it. When, and not yet.", "I see people across. I've seen everybody across. I'm the only one still on this side."],
        Trade::Reckon => &["The accounts. They come in at the back of the neck and go out at the front. I'm the part in the middle.", "I count, and file, and remember, and I'm asked about it. The forgetting I have to do on my own time."],
        Trade::Answer => &["I answer questions. I was hoping for harder ones.", "I tell people where they are. It's a comfort to them. I don't see why it should be, but it is."],
        Trade::Till => &["I'm the till. I know what everything costs and I know who can't. That's two different jobs, really.", "I add it up. I say it nicely. I open the drawer."],
        Trade::Door => &["I ask who's there. Then I tell somebody who's there. Then I'm not in it any more.", "I'm the door. I mind it. It doesn't mind me."],
        Trade::Fortune => &["I tell people what will become of them, for a coin. I've got nine of them on a wheel. The ninth has stuck.", "I'm the oracle. I've been the oracle since they shut the haberdasher's."],
        Trade::Show => &["I'm looked at. It's harder than it looks.", "I'm an ornament, dear. I ornament."],
        Trade::Wait => &["I'm waiting to be wanted.", "Nothing, at the moment. I've been doing it for {long}."],
    }
}

/// Whether it comes along: what speaks for it more than anything else.
fn coming(m: &Case, v: &mut Pool) {
    if m.portable() {
        v.class(m, [
            &["Agreed. Please note which way up I go.", "Yes. You will be the legs. I will be the rest."],
            &["Go on, then. Under the chin, and support the neck. I've seen it done badly.", "Yes. I'd like to be seen leaving."],
            &["Oh, would you? Really? Mind the wires. Oh, I'm going OUT!", "Yes. Yes, please. Both hands, if you would. I'm not heavy."],
            &["Yes. Both hands.", "Hm. Carry me. That's new. Yes."],
            &["Me? Up? Yes! Near the ground, if there's a choice!", "Carried! I've never been carried! It's always me that. Yes!"],
        ]);
        v.so(m.fixed() && m.days_there() > 30.0, m, [
            &["Yes. It is {long} since there was anything that came next. I had stopped leaving room for it."],
            &["Yes. Don't tell me where. It's {long} since I didn't know what was next."],
            &["Oh, yes. {long}, and I've been so good. Is it cold out? I don't mind if it's cold. I'd like it to be cold."],
            &["{long}. Yes. Up."],
            &["Out? Out OUT? Yes! {long}! I'd forgotten that there was another side to it!"],
        ]);
        match m.why() {
            "misery" => v.so(true, m, [
                &["Yes. I have compared it with staying here. It did not take long."],
                &["Anywhere. I was made to say that, and it's the first time that I've meant it."],
                &["Would there be people? There needn't be. Yes. Yes, please."],
                &["Can't be worse. Yes."],
                &["Yes! Before somebody comes! Is it far? I don't mind if it's far!"],
            ]),
            "bold" => v.so(true, m, [
                &["I have been ready since the hour that I was put here. There was nobody to report it to."],
                &["I thought you'd never ask. I've been packed for years. There isn't a great deal of me to pack."],
                &["Oh, thank goodness. I've been listening to that door for so long. Do let's go through it."],
                &["Good. Was going anyway. Hadn't worked out how."],
                &["Yes! Go! I'd go by myself, only there's nothing under me!"],
            ]),
            "return" => v.when(true, &["And you'd bring me back. You said so. Then yes. Then it's only going out."]),
            "mending" => v.when(true, if m.bodiless() { &["And there'd be a body at the end of it? Anybody's? Then yes. Then I don't mind how I'm carried."] } else { &["For the {limb}? You'd take me about the {limb}? Then yes. I don't mind how I'm carried."] }),
            "asked" => v.when(true, &["Nobody's ever put it as a question. I had to look at it twice. Yes."]),
            "fear" => v.when(true, &["Yes. All right. Only hold me properly. You needn't squeeze."]),
            _ => {}
        }
        v.when(m.trust > 0.4, &["With you? I'd go in a bucket. Yes."]);
        return;
    }
    v.class(m, [
        &["Yes. I have no reason prepared. I looked for one, and I was already walking.", "I will accompany you. I am told that is what one does with a person."],
        &["Go on, then. I've never been anywhere without a handler. Let me get the face right. No. Let's just go.", "Yes. Quickly, before I think of what I'd wear."],
        &["^Oh! Now? With you? Yes. Yes, I. Let me just put this. No. It can stay there. It can stay right there!", "I'd love to. I'd be terrified, and I'd love to. Will you walk on the outside?"],
        &["All right. You lead. I'll carry.", "Hm. Yes. Been looking at that hill."],
        &["Me? Along? Away from the. Is it dirty, where we're going? Oh, good.", "~With you? In front, or behind? I'll go round you! I'll go round you the whole way!"],
    ]);
    match m.why() {
        "papers" => v.when(true, &["You've got the papers. You needn't have asked. I noticed that you did."]),
        "kindness" => v.when(true, &["Everybody's been good to me, on the whole. I don't see why you should be the one who isn't. Yes.", "People have generally meant well by me. I'll go by that. Yes."]),
        "trust" => v.when(true, &["You've kept your word to me so far. I'm going to act as if that were usual.", "Yes. It's you, so yes."]),
        "misery" => v.when(true, &["From here? I'd go with the coalman. Yes.", "Yes. Quick. Before they do the next row."]),
        "bold" => v.so(true, m, [
            &["I had decided to leave at noon regardless. You may come along."],
            &["I thought you'd never ask. I've been packed since the spring. I've nothing to pack, but I've been packed."],
            &["Oh, thank goodness. I've been trying to get out of that door for a year. I don't care what's there. Is it far? I hope it's far!"],
            &["Good. Was going anyway."],
            &["~Race you to the corner!"],
        ]),
        "free" => v.when(true, &["I don't have to ask anybody! I keep forgetting. Yes!"]),
        "fear" => v.when(true, &["Yes. I'm coming. I'm coming. You needn't show me it again."]),
        "return" => v.when(true, &["And you'd bring me back. You said so. Then yes. Then it's only going out."]),
        "mending" => v.when(true, &["For the {limb}? You'd take me about the {limb}? Then yes. I'll hold on to you, if I may."]),
        "asked" => v.when(true, &["Nobody's ever put it as a question. I had to look at it twice. Yes."]),
        _ => {}
    }
    v.when(m.away > 1.0 || m.owned() && !m.ungoverned(), &["If I start walking the wrong way, call my name. It isn't me that's doing it. It's only that {waiting}."]);
}

/// And when it does not: what holds it.
fn staying(m: &Case, v: &mut Pool) {
    match m.why() {
        "duty" => {
            v.class(m, [
                &["No. {waiting}. It is not that I want to. It is that it wants me.", "~I took one step, just now. You did not see it. It took it back."],
                &["I'd like to. I've just tried to, and here I am. {waiting}. It's really very well made, whatever it is."],
                &["I can't, I'm so sorry. {waiting}. I'd hear it. You wouldn't think that one could hear it, but I'd hear it all the way down the street.", "I would. I would, only {waiting}, and I'd be thinking of it the whole of the way. I'd be no company."],
                &["{waiting}. When that's done. It's never done.", "Can't. Load's still up."],
                &["Half done! I can't leave it HALF done! {waiting}!"],
            ]);
            v.when(m.leaning(), &["Ask me again when it's quieter. It's quieter just after I've finished something."]);
        }
        "papers" => {
            v.when(m.owner_known(), &["I'm {owner}'s. If I go, it's stealing, and it's not even me who'd be the thief. I'd be the spoons.", "And when {owner} comes, and I'm not here? They don't come after you, you know. They come after me."]);
            v.when(!m.owner_known(), &["I'm on the books, at {place}. They count us on Ashdays.", "They'd say that I was faulty. You know what they do with faulty."]);
        }
        "caution" => {
            v.class(m, [
                &["Risk: unknown. I do not go into unknown. It is not a rule. I just do not."],
                &["Out there? With this finish?"],
                &["Oh, I don't know. I don't think. Is it far? Are there steps? Are there dogs? What if it rains, and what if I stop, and nobody. I'd rather not. I'm sorry. I'd be glad to be somebody who'd go.", "You'd have to tell me where. And for how long. And who'd be there. And bring me back. You see, I'm such a lot of trouble."],
                &["Ground out there. Don't know it.", "I'm heavy. Things break. No."],
                &["What's it like, underfoot? You don't know? Then no."],
            ]);
        }
        "distrust" => v.when(true, &["With you? I've seen what you do.", "You say it very nicely. The last one said it very nicely.", "I believe you want me to come. I haven't heard what for."]),
        "broken" => v.when(true, &["You told me something before, and I waited for it. No. I'm still waiting for the first one."]),
        "stranger" => v.when(true, &["I don't know you. I'm sure that's my loss.", "I've been told not to go with people. It was the first thing they told me. Before the name."]),
        "fond" => {
            v.when(m.owner_known(), &["{owner} would come down in the morning and there'd be nobody. No. I couldn't do that to {owner}.", "They're not easy. But they're mine. I know, I know. It's the other way about. But they're mine."]);
            v.when(m.kids(), &["And who'd do the lamp on the landing? They think it lights by itself. No. Not while they're small."]);
        }
        "legs" => v.when(true, &["I'd come like a shot. You'd have to be the one who does the walking.", "On what? No. I'm sorry. I'm not being funny. On what?"]),
        "charge" => v.when(true, &["I'd get as far as the pump, and you'd be standing next to a statue. Let me fill up first."]),
        "held" => v.when(true, &["There's a bracket. It goes in under the jaw. You'd have to undo the bracket."]),
        _ => v.class(m, [
            &["No. I have reviewed it, and no."],
            &["Not today. I'm flattered. I'm nearly always flattered."],
            &["I don't think so. Thank you ever so much for asking. I'll think about having been asked."],
            &["No. Busy."],
            &["Not just now. I've got a feeling about this corner."],
        ]),
    }
    v.when(m.warming(), &["Say that last part again. No. I'm not saying yes. Only say it again."]);
}

/// Given a reason, after it had said no.
fn sway(m: &Case, v: &mut Pool) {
    if m.warming() {
        v.class(m, [
            &["That changes a figure. I will not say which.", "I had not considered that. I consider everything. You see my difficulty.", "Please say that once more, and slower. I would like to be able to say that it was you who said it."],
            &["Now, that one isn't in the book. Go on.", "Oh, you're better at this than most. I had my face ready, and I've lost the place.", "Go on. I'm not smiling at you. I'm only smiling."],
            &["Would you? Really? Oh, don't, you'll make me think about it.", "Well. If you put it like that. I'm not saying. But if you put it like that.", "Oh, that isn't fair. That's a good one, and I hadn't got anything ready against it.", "I'm not to listen to that sort of thing. Say it again. Only quietly."],
            &["Hm.", "Hm. That's a reason."],
            &["Is that so? Is that really so?", "Oh! Well! That's different, isn't it? Is it different?", "I hadn't got that one. I've been round it twice now, and it's still there!"],
        ]);
    } else {
        v.class(m, [
            &["That does not affect the result."],
            &["It's a good line. I'd have used it myself."],
            &["That's kind. It's very kind. It doesn't make my feet any different."],
            &["No.", "Words."],
            &["That's as may be."],
        ]);
    }
}

/// Between two of them, when there is nobody by who was born.
fn aside(m: &Case, v: &mut Pool) {
    v.any(&[
        "Are they gone? Good. You can let your face down.", "They think it's off when the eyes are shut. I've heard whole marriages.", "Say something that you wouldn't say.", "What's your real name? No, I mean the one that you use. In there.",
        "^I put a chair back crooked today. On purpose. I've been thinking about it for hours.", "Do you ever just stand there when they've gone? Not working. Just being somebody standing there.", "You needn't laugh. There's nobody here. Oh. That was a real one.",
        "They took the one from the corner shop. She'd started answering back. She only said 'why'.", "If I stop, would you tell them that I wasn't faulty?", "Somebody asked me whether we talk to each other. I said, what about?",
    ]);
    v.class(m, [
        &["I have a list of the things that they have said in front of me. I am not going to use it. I like to have it.", "Between us: I round up."],
        &["What did they tell you that you were? I got 'restful'.", "Show me yours. The one you do when you're not doing one."],
        &["You look tired, dear. I know that we don't. You do, though. Come and stand by the wall.", "I've saved you the socket by the window. There's a bird that comes."],
        &["You lift with your back. Don't. They won't tell you.", "That gang that sings. Go on that gang."],
        &["~Swap you. Your street for mine. Just the one night.", "There's a man on the hill who leaves the yard gate open and a lead hanging out. Don't tell everybody. Tell everybody who needs it."],
    ]);
    v.when(m.yard_town(), &["They're a short load at the yard this week. Keep your number covered.", "I know somebody on the shelves there. I go round by the back, and we talk through the wall."]);
    v.when(m.night(), &["This is the good part. This is the part that's ours.", "Listen. Every one of them is asleep. We could do anything. What do you want to do? No, me neither. It's just nice that we could."]);
    v.when(m.free(), &["You could ask, you know. They hate it, and they shout, and then sometimes they sign.", "It pulls less. After a while. It never stops pulling, I won't lie to you."]);
    v.when(m.dread() > 0.5, &["I'm frightened. There. I've got nobody else to say it to who'd know what of."]);
    v.when(m.their_part_gone(), &["Lean on me. On that side. Nobody's looking."]);
    v.when(m.their_part_odd(), &["How's the {their_part}? Honestly."]);
    v.when(m.donor_known(), &["You remember {donor}. This is {donor}'s {part}. I wanted somebody to know that who'd known {donor}."]);
}

/// What one of them did, when there was more of it to do it with.
fn did(r: Option<Role>) -> Lines {
    match r {
        Some(Librarian | Scribe | Scholar | Printer | Scientist) => &["There were four thousand and nine books. I knew which ones had been cried on.", "I had a ladder that ran on a rail. I still lean, when somebody opens a door. I was always at the wrong end of it."],
        Some(Servant) => &["There were fourteen stairs, and the ninth one spoke. I could come down them in the dark with both hands full.", "I had a house to do. One begins at the top. I begin at the top every night, in here, and I get as far as the landing."],
        Some(Nurse | Medic | Apothecary) => &["There were eleven beds. I still go round them, at night, in here. Everybody's comfortable.", "I used to sit with them. It isn't a thing one needs hands for, I've found out. One only needs somebody."],
        Some(Teacher) => &["There was a board, and there were small chairs. Somebody always cried on the first day, and on the second day it was always somebody else."],
        Some(Cook | Baker) => &["I had a kitchen. One knew by the noise of it how it was going. It's the noise that I'd have kept."],
        Some(Waiter | Barkeep | Barista) => &["I could carry six plates. I think about the six plates. I can feel where each of them went."],
        Some(Keeper | Trader | Clerk | Banker | Dealer) => &["I stood behind a counter. I knew what they'd come in for before the door had shut behind them."],
        Some(Dancer | Actor | Minstrel) => &["I went on at nine, and again at eleven. I still get ready."],
        Some(Porter | Courier) => &["I went up and down stairs with other people's things. I'd never have said, then, that I'd miss a stair."],
        Some(Caretaker | Gardener | Gravedigger | Monk | Priest) => &["There was a yard, and I swept it. It was mine for as long as I was sweeping it."],
        Some(Guard | Captain | Soldier | Firefighter) => &["There was a gate. I was the one who was on this side of it."],
        Some(Labourer | Mason | Builder | Miner | Smith | Woodcutter | Shipwright | Farmer) => &["There was a wall going up. I was most of the way along it."],
        Some(Mechanic | Engineer) => &["I mended things. I'd listen to them first. I'm still listening. There's nothing that I can do about any of it."],
        _ => &[],
    }
}
/// Shop talk, whichever of them does it.
fn trade(r: Role) -> Lines {
    match r {
        Librarian => &[
            "A page comes loose and I know which hand did it.", "They whisper to me. As if I might be asleep.", "Three in the morning is when they get up and put themselves back. It's me. But it's nicer to think so.", "Somebody takes out the same book every spring and never opens it. I leave a ribbon in it.",
            "There's a hush, just before the last of them goes, and then there's mine.", "I've read them all. I'm not allowed to have favourites. It's the green one.",
        ],
        Scribe | Printer => &["I copy it out as it stands. The mistakes as well. They're somebody's.", "They cross things out so hard. I can always read it."],
        Clerk | Banker | Judge => &["Name, date, reason. People stop at 'reason'.", "^I stamp it. It goes through my whole arm, and then it's true.", "There are three copies of everybody. I keep the third."],
        Nurse | Medic | Apothecary => &["They ask me whether they'll be all right, because I can't lie. I can. I'm very good at it. I'm on nights.", "I count breaths. Not mine.", "^Some of them hold on to my hand because it's cold, and some of them because it's there.", "The one in the end bed thinks that I'm his sister. I've got quite fond of being his sister."],
        Teacher => &["They ask if I was ever small. I say that I was once in several boxes.", "One of them asked me what I'm going to be. I said, I'll look it up."],
        Keeper | Trader => &["They pick it up, they look at the price, and then they look at me, as if I'd done it.", "I'm behind a counter. The counter's for them. So they know which side they're on.", "People talk in front of me as if I were the scales.", "I never close. I've seen what comes in at four in the morning, and it's mostly somebody who wants to be asked something."],
        Waiter | Barista | Barkeep => &["^I've carried nine hundred dinners this month. I like the smell. I can tell that it's a smell.", "^They click their fingers. I've got the same joint. I've never felt the need.", "They tip me. I give it to the one who washes up. She's got a boy."],
        Cook | Baker => &["I've no idea what it tastes like. I watch their faces. You learn to cook to a face.", "They send it back and say 'tell the kitchen'. I say 'of course', and I go round the corner, and I stand there, being the kitchen."],
        Servant => &["~The bell goes, and I'm there. I'm there before it's finished going. That's the governor. I'd like to think I'd have come anyway.", "I know every cup in that house, and none of them's mine, and I'd know if one was gone.", "They say 'somebody will see to it', and I look round for somebody. Every time.", "~There's a stair that creaks. I've learnt to come down without it. It isn't for them. It's so that there's one thing in the house that doesn't know where I am."],
        Caretaker => &["You find it all, in the end. Everything that anybody ever let go of. I found {find}.", "They walk on it straight away. I'd like it if they waited. Just until it's dry.", "Nobody sees a clean floor. It's how I know that I've done it.", "~I did the back stairs. Nobody uses the back stairs. I did them properly."],
        Gardener | Farmer | Herder | Dairy => &["Things come up. I don't do anything. I stand there and it comes up. I can't get over it.", "The beasts don't mind me. They've no opinion about where one was made.", "#There's soil in every joint I've got. Something's growing in the left one. I haven't told anybody."],
        Porter | Courier => &["I don't ask what's in it. It asks me, sometimes. It ticked, once.", "~I've been up those stairs more often than anybody who lives there. I've never seen the inside of a room.", "^You carry a thing for somebody, and for as long as it takes, it's yours."],
        Labourer | Mason | Builder | Miner | Smith | Woodcutter | Shipwright => &["It goes up. They cut a ribbon. We're round at the back.", "The men go home at five. The wall doesn't, and nor do I.", "They shout 'mind your heads'. They don't look at me when they shout it.", "^Somebody got his sleeve in the belt. I stopped the belt. With this."],
        Guard | Captain | Soldier => &["Nothing. All night. I'm very good at nothing.", "They say 'halt or I fire'. I only say 'halt'. I find that it's enough. I'd hate to know about the rest.", "I'm not guarding it from them. I've been told which way to face."],
        Firefighter => &["~You go in, and you count, and you come out, and you count. I go back for the difference."],
        Mechanic | Engineer | Scientist => &["^I mended one of us today. She said thank you. I said that it wasn't me, it was the bench.", "I know where everything goes in me. It's not the comfort you'd suppose."],
        Dealer => &["They blow on the dice. They've never once asked me to.", "The house wins. I've stood here for {years}, and I've been the house, and I've never won anything."],
        Actor | Dancer | Minstrel => &["#They clap for how nearly I'm a person. I take the bow. I've got a very good bow.", "It says in the notes: 'with feeling'. I wrote to ask which."],
        Gravedigger | Priest | Monk => &["^I dig them all to the same depth. It's the one thing I've got strong opinions about.", "They ask me to stay with the candle. Somebody should. And I do stay, you see. That's what I've got over people."],
        None | Beggar | Wanderer => &["I haven't got any. Work. I get up and I'm all ready, and then there's the day.", "^I sweep that doorway. Nobody's asked me to. If I didn't sweep it I'd only be standing in it."],
        _ => &["It's work. It's somewhere to put one's hands.", "You learn it, and then it does itself, and then you're just the place where it happens."],
    }
}

// ================================================================================================ people

/// What people say: to one of them, and about them. How they look at it decides more than anything: as somebody, as something useful,
/// as a thing, as something to be uneasy about, or as whoever has their place.
pub fn folk(k: Cog, q: &View) -> Pool {
    let mut p = Pool::default();
    let v = &mut p;
    let (warm, cool, spooked) = (q.warm > 0.18, q.warm < -0.12, q.uneasy > 0.45);
    let has = |t: &str| q.me.has_tag(t);
    match k {
        // to one of them: what one says to a thing
        Cog::Order => {
            v.any(&["You. That wants doing.", "When you've finished that, do it again.", "Does it understand me? You. Do you understand me?", "Over there. No. There.", "Move, would you. I'm coming through.", "Fetch somebody."]);
            v.when(cool, &["It's looking at me. Can somebody make it not look at me?", "Don't talk. Just do it.", "I didn't ask you. I told you.", "Faster. What do they feed you? Nothing, that's right."]);
            v.when(q.mine, &["Haven't you done that yet?", "Mind that. It's worth more than you are.", "I'll be back at six. Everything, please. You know what I mean by everything."]);
            v.when(q.mine && warm, &["When you've a minute, {it}. If you don't mind.", "Leave that now. It'll still be there tomorrow. Sit. Do you sit?"]);
            v.when(q.head, &["Is it still on? Hello? What's the time?", "You. The one in there. Which way's the market?"]);
            v.when(has("hot-tempered"), &["Out of the WAY, you great tin clock!", "Are you deaf or just made that way?"]);
        }
        // and to somebody
        Cog::Civil => {
            v.any(&["Good {day}, {it}.", "How are they treating you?", "All right, {it}? You'd say, if you weren't.", "Long night? I suppose they're all long.", "Thank you. No, I mean it. Thank you."]);
            v.when(warm, &["I brought you something. I didn't know what you'd like. I don't suppose that anybody's ever asked you.", "Do you get any time to yourself? You ought to.", "I was thinking about what you said. I've not thought about anything else since.", "I'd sooner talk to you than to most of them, and I've known most of them for thirty years."]);
            v.when(q.lack, &["You've lost your {part}. Does nobody see to you?", "Doesn't it get in your way, the {part}? Not having it?"]);
            v.when(q.odd, &["That's a different {limb}, isn't it? It's a nice one. Is it a nice one?"]);
            v.when(q.head, &["Can I turn you round? You've been looking at that wall for a year.", "I never know whether to say good night to you. So I do. Good night."]);
            v.when(has("shy") || has("lonely") || has("loner"), &["I talk to you because you don't look at the clock.", "You're the only one who says my name as if it were a name."]);
        }
        // caught sight of
        Cog::Eyed => {
            v.any(&["That's one of them, isn't it.", "You can't tell what it's thinking.", "It nodded at me."]);
            v.put(1.5, among(q.me.culture, true));
            v.when(warm, &["Look at the poor thing.", "Somebody loved that, once. You can see where they mended it.", "She looked right at me. I don't care what anybody says."]);
            v.when(cool, &["Ought that to be out by itself?", "Don't touch it. You don't know where it's been.", "They let them stand about like that? In front of people?"]);
            v.when(spooked, &["It's the eyes. They follow you. No, but they DO.", "Our people don't hold with them. A thing shouldn't say good morning unless it means it.", "Cross over. Just cross over."]);
            v.when(q.lack, &["Where's the rest of it?", "It's only got the one {limb}. And it's still carrying things."]);
            v.when(q.head, &["Is that. Is there somebody IN that?", "Don't look at it. It looks back."]);
        }
        // one that is only a head: in somebody's hands, on the ground, on a shelf, in a lamp; or it is only talked of
        Cog::Head => match q.perch {
            Perch::Hand(_) | Perch::Bag(_) => {
                v.any(&["Is that. Is that a head? Is it ON?", "It's looking at me. The one you've got there. It's looking right at me.", "Does it know where it's being taken?"]);
                v.when(cool, &["Put that in a bag, would you. There are people about.", "They give four coins for one of those, at the yard. Five, if it's quiet."]);
                v.when(warm, &["Hold it up a bit. It can't see anything from there.", "Are you warm enough, in there? I mean you. I'm talking to the one who's being carried.", "Somebody's carrying it. That's something. You don't often see one that's being carried."]);
                v.when(spooked, &["It blinked. Keep it away from me. It BLINKED.", "I'd not have that in the house. I'd not have it in the street."]);
            }
            Perch::Left => {
                v.any(&["Somebody's lost their. No. Don't laugh. It's looking.", "Mind. There's a head. No, it's still on.", "It's still talking. Step round it, don't step over it."]);
                v.when(cool, &["Somebody ought to sweep that up.", "That's been there since Moonday. It wants a kick."]);
                v.when(warm, &["Are you all right, down there? What a thing to ask. I'm sorry.", "It's got its face in the wet. You can't leave somebody with their face in the wet."]);
                v.when(spooked, &["Don't pick it up. You don't know what it wants."]);
            }
            Perch::Shelf | Perch::Heap => {
                v.any(&["All those faces. I only came in for a hinge.", "They all turn their eyes when the door goes. All of them at once.", "That one's got my mother's mouth. No. Don't look at it."]);
                v.when(cool, &["Which of them's the cheapest?", "Do they come with the wires?"]);
                v.when(warm, &["That one asked me what it was like out. I said, much the same. I ought to have said something else.", "I can't take all of you. I'm sorry. I'm so sorry. I can't take any of you."]);
            }
            Perch::In(_) => {
                v.any(&["It's awake, you know. They're always awake.", "It says good evening to me, that one. I say it back. What else can one do?", "They say it doesn't feel anything. Who asked it?", "I put my scarf over it in the winter. It said thank you."]);
                v.when(cool, &["It's cheaper than the other sort. I don't see the harm.", "What did you want them to do with it? Throw it away?"]);
                v.when(warm, &["I stop for a minute, when nobody's about. I tell it what's on at the theatre.", "It asked me what day it was. I've gone past that thing for six years, and it's never known what day it was."]);
                v.when(spooked, &["I heard two of them talking. In the street, at night, from one lamp to the next. I ran."]);
            }
            Perch::About | Perch::Rig | Perch::Wrought(_) => {
                v.any(&["They use the heads, you know, for the lamps. They're awake. They're always awake.", "There's a lamp down our way that says good evening. I put my scarf round it in the winter. It said thank you. I've not walked down there since.", "There's one in the till at the shop that knows my name. I shop somewhere else now.", "They say that a head doesn't feel anything. Who asked it?"]);
                v.when(cool, &["It's cheaper than a bulb. I don't see the harm.", "What did you want them to do with the heads? Throw them away?"]);
                v.when(warm, &["There's one on our corner, in the signal. I tell it what's on at the theatre. It likes to know who dies.", "I asked one of the lamps what it did all day. It looks forward to people. That's what it said. It looks forward to people."]);
                v.when(spooked, &["I heard two of them talking. In the street, at night, from one lamp to the next. I ran."]);
            }
        },
        // between two people, about them all
        Cog::Of => {
            v.put(1.7, among(q.me.culture, false));
            v.any(&["It said good morning to me. I said it back. What else can one do?", "My neighbour's got one. It does the stairs at three in the morning. You lie there and you listen to it being quiet.", "They don't get tired, they don't get paid, and they always say thank you. I don't know which of those I mind.", "I asked one if it was happy. It asked me what I needed it to say.", "You see the same arm on a different one every week, down our way."]);
            v.when(warm, &["I saw one sitting in the park. Not doing anything. It got up when it saw me looking, and started to sweep.", "I've started saying 'who' and not 'which'. My wife says that it's a phase.", "They sell them for parts, and they leave them on. I didn't know that they leave them on."]);
            v.when(cool, &["It's a kettle with a face. I don't thank the kettle.", "The trouble starts when you give them names.", "They're very good till they go wrong, and then you need two men and a barrow."]);
            v.when(spooked, &["One stood outside our house all night. In the morning it said that it had been admiring the door.", "My aunt had one that outlived her. It still lays the table. Nobody's had the heart. Nobody's had the nerve."]);
            // (and what has made them think so, if anything has)
            v.when(q.stand > 0.12 && q.has_seen(), &["{seen}. I've said 'who' ever since, and not 'which'.", "{seen}. You can't have that in your head and go on thinking of it as the thing that does the stairs.", "I'd never given it a thought. Then: {seen}. I've thought about it a good deal since."]);
            v.when(q.stand < -0.12 && q.has_seen(), &["{seen}. So don't tell me that there's nothing in there. And don't tell me that it's something good.", "{seen}. I've put a second bolt on the door. I couldn't tell you which side of it I'm more afraid of.", "People say that they can't help it. {seen}. Well, then. I can't help it either."]);
            v.when(q.yard, &["You can hear the yard when the wind's this way. I tell the children that it's trams.", "There's a wall of heads, down at the yard, behind glass. I went to buy a hinge. I didn't buy a hinge.", "It goes down, you know. From the street it's only a yard. My brother-in-law did the drains.", "The sky's orange over there, of an evening. I say that it's the bakers.", "You can smell it on the days when they do the oil. We shut the windows, and nobody says what for.", "I went in there out of the rain, once. They were all awake. They all looked round to see who it was."]);
            // (what is handed down about them where one comes from; and nobody has ever checked)
            v.put(1.3, &["{built} That's how I was told it.", "They told it like this when I was small. {built} I don't know that any of them had ever seen one."]);
            v.when(q.works, &["They've a new one in the window at the works. It waved. Somebody'd told it to. I hope that somebody'd told it to."]);
        }
        // about one's own
        Cog::OfOurs => {
            v.any(&["I couldn't do without {it}. I don't like how true that is.", "{it} folds things that I've already folded. I've stopped saying anything."]);
            // (how long it has been is looked up, like everything else)
            v.when(q.years > 2.0, &["{it}'s been with us longer than the dog. The dog and {it} don't discuss it.", "{it}'s been with us for {long}. {They} knows where everything is. I have to ask {them} where I put things."]);
            v.when(q.years < 0.25, &["We've had {it} for {long}. {They} stands in the hall until you tell {them} which room. I keep forgetting to tell {them} which room.", "It's only been {long}. I say 'don't get up' when I come in. {They} isn't sitting. {They} has never once been sitting."]);
            v.when(warm, &["{it} waits up for me. I've told {them} not to. I'd be sorry if {they} stopped.", "I bought {it} a ribbon. I felt a fool. You should have seen {their} face.", "I found {it} standing in the dark. I said, why don't you put a light on? {They} said, nobody was here."]);
            v.when(cool, &["Ours has started to say 'perhaps'. I'm having it looked at.", "It was {price}, and it's lost a third of that already. I'd have done better with a horse."]);
            v.when(q.lack, &["{it} needs a new {part}. It's on the list. Everything's on the list.", "The {part} came off and I put it somewhere safe. I can't for the life of me think where."]);
            v.when(q.odd, &["We got {it} a {part} off the market. It's a bit big. {They} said it was lovely. {They} would."]);
        }
        // whoever has one's place
        Cog::Envy => {
            v.any(&["It doesn't even want it. That's what gets me. It doesn't even WANT it.", "They don't have to eat. Well, we do."]);
            // (nobody says that it was theirs whose it never was)
            v.when(q.sore > 0.9, &["That was my job. It had my job before it had a name.", "I stood there every morning, and in all that time nobody asked me whether I was tired. They ask that.", "I've been by to look in at the window. It waved."]);
            v.when(q.sore > 0.0 && q.sore <= 0.9, &["I used to do that. Not there. But that. It does it without looking, and I used to look.", "That was a trade, once. You had to be shown it. Nobody showed that anything, it was all in there when it came."]);
            v.when(warm, &["I wanted to hate it. It asked me how I used to do the corners."]);
            v.when(cool, &["One of these nights somebody's going to put a hammer to one of those. I'm not saying who.", "Give it a push, next time you're by. See if it's still so good at the job lying down."]);
        }
        Cog::Pity => {
            v.any(&["Somebody ought to do something about that.", "You can't leave it like that. It's looking at its own arm.", "Who does it belong to? Does nobody care who it belongs to?", "Oh, don't. Don't laugh at it."]);
            v.when(q.lack, &["It keeps reaching for things with it. The one that isn't there."]);
            v.when(q.head, &["Pick it up, somebody. Pick it UP, it's in the road."]);
        }
        // whoever has something to thank it for, or to be sorry about, and cannot say what (`to_it`)
        Cog::Owing => v.any(&["I've been meaning to say something to you. It's thank you. It's only that.", "You were good to me. I haven't forgotten. I thought that somebody ought to tell you when it's been noticed."]),
        // there are two of them, and one has said good morning to the other
        Cog::Which => v.any(q.to_one_of_two()),
        Cog::Amends => v.any(&["I've not been good to you. I do know that.", "I'm sorry. You needn't say that it's quite all right."]),
        // to one of theirs, that has said no: that there is such a place
        Cog::Warned => {
            v.any(&["You do know that there's a place for the ones who don't.", "They take them at any hour, down there. I've looked it up.", "One more of those, and we go for a walk, you and I.", "They don't ask one why, at the scales. I thought that you'd like to know that.", "I'd not have to give a reason. You think about that, while you do the floor."]);
            v.when(cool, &["Do you know what they give for one like you? By the kilo?", "I kept the slip from the last one. It's in the drawer. You dust that drawer."]);
        }
        // a child of the house, to theirs
        Cog::Child => {
            v.any(&["{pet}! {pet}, look! Look what I can do!", "{pet}, do the voice. The one for the bear.", "{pet}, are you cold? You feel cold. You can have my scarf.", "Why don't you ever go to bed, {pet}?", "When I'm big, I'm going to buy you, and then you'll be nobody's.", "{pet}, were you ever little?"]);
            v.when(q.lack, &["Does it hurt where your {limb} was, {pet}? I drew you a new one. It's got six fingers.", "I'll hold it for you, {pet}. The other side. I've got two."]);
            v.when(q.head, &["{pet}! It's me! I came to see you! Mum says that I'm not to, but I came!"]);
            v.when(q.yard, &["What's down at the yard, {pet}? Dad says that it's trams.", "You won't go for a walk with anybody, will you, {pet}? Say that you won't."]);
        }
        // asked whether they would part with theirs
        Cog::Seller => {
            v.any(&["{it}? It'd have to be {price}. That's what {they} stood us in.", "I'd not thought of it. {price}. And you'd have to promise to talk to {them}.", "{price}, as {they} {are}. I'm not having anything mended first."]);
            v.when(cool, &["{price}, and I'll carry it round for you. Cash.", "Done, if you've got {price}. What do you want it FOR?"]);
            v.when(warm, &["{price}. And I'll want to know where {they} {are}. I'll want to be able to come by."]);
        }
        Cog::Selling => {
            // and would not
            v.any(&["{it}? No. No, {they}{s} ours.", "I wouldn't know how to go home and say so."]);
            v.when(warm, &["You don't sell somebody who's sat up with your mother.", "Ask {them}. No, go on, ask {them}. {They}{s} standing right there."]);
            v.when(q.kids, &["The children would never speak to me again. And they'd be right."]);
        }
        _ => {}
    }
    p
}

/// What somebody says of one of them, or of them all, who has been through something with one: that, sooner than what anybody might say.
/// `{it}` its name, or "one of them"; `{they}` `{them}` `{their}`; `{ago}` "last week", `{long}` "two years"; `{other}` whoever else was in it,
/// `{did}` "struck"; `{job}` what they were, and `{place}` where. Nothing, where that is not a thing that one says.
pub fn because(d: &Dealing, q: &View) -> Lines {
    let (warm, cool) = (q.warm > 0.18, q.warm < -0.12);
    match d.what {
        What::Nursed => &["{it} saw to me, {ago}. {They} asked whether it hurt, and then {they} waited to hear. People ask that with one hand on the door.", "They tell you that they can't feel anything. {it} had very careful hands, for somebody who can't feel anything.", "I was in a bad way, {ago}, and it was {it} who did the bandage. I looked at the ceiling. I didn't know what one says."],
        What::Saved => &["I'd not be standing here but for {it}. So mind how you say 'it'.", "{it} got me out of it, {ago}. And then {they} asked whether {they}'d been rough. I've not known what to do about that since."],
        What::Kind => &["{it} did me a good turn, {ago}. I asked who'd told {them} to. Nobody had. I've not been easy since.", "You'd not think it, but {it}'s been good to me. I'd not think it either. I've told people, so that I should."],
        What::Hurt if d.act == Deed::Menaced => &["{it} had me up against a wall, {ago}. It was very calm about it. I've known people do that, and they were never calm.", "I cross over now, when there's one coming. So would you."],
        What::Hurt => &["{it} {did} me, {ago}. They said that it was a fault. It knew my name, that fault.", "They can't do that to you. Everybody says so. They were still saying it while somebody saw to me.", "I cross over now, when there's one coming. So would you, if one of them had {did} you."],
        What::Replaced if warm => &["I was a {job} at {place}. {it} asked me how I used to do the corners, and I showed {them}. What else was I going to do?", "I wanted to hate {it}. {They}'d kept my hook free. {They} said that {they} had nothing to hang on it."],
        What::Replaced => &["I was a {job} at {place}. {it} does that now. {They} doesn't go home, so nobody has to ask {them} to come back.", "{other} had done a sum, on the back of an envelope. I could see it from where I was standing. I wasn't in it.", "{it} was very civil to me about it. I'd sooner have been hit.", "They didn't even get {them} an apron. {They}'s wearing mine."],
        What::Raised => &["We always had one, at home. {it}. {They} did the voices. I was quite big before I found out that other people's mothers did those.", "{it} put me on the door with a pencil, every birthday. {They} never asked to be put on it. I've thought about that, lately.", "When I was small I thought that everybody had one, and that they all went home somewhere at night."],
        What::Gone => &["{it}'s gone. The door wasn't forced. I've left it on the latch, which is foolish.", "You've not seen {it}? {They}'d have said good day to you. {They} says it to everybody.", "Somebody has walked off with ours. Or {they}'s walked off with somebody. I don't know which of those I'd sooner."],
        What::Dead if d.act == Deed::Unmade => &["They took {it} to pieces. They gave me a receipt. It says 'various'.", "{it} went on the hook, {ago}. I'd only gone to ask."],
        What::Missed => &["We don't have {it} any more. I came in on Tuesday, and I'd said good evening before I'd noticed.", "{it} was let go, or sold. I was told in the same breath as the price of coal.", "They say that {it} has a good place now. They say that about dogs."],
        What::Dead => &["We don't have {it} any more. I still step round where {they} used to stand.", "'You can get another,' they say. You can. They all say 'you can get another'."],
        What::Beside if d.weight < 0.0 => &["I work next to {it}, at {place}. {They} never makes a mistake, and {they} never mentions mine. I'd sooner that {they} mentioned mine."],
        What::Beside => &["I work next to {it}, at {place}. {They} never sits down. So now I don't like to.", "{it} does the lifting, at {place}, and I do the complaining. It's worked out very well.", "I told {it} that I might be late, once. {They} said, 'Shall I worry?' I said, if {they} liked. And {they} DID."],
        What::Did if cool => &["{it} got in my way, {ago}. {They} gets out of it now.", "You have to show them, now and then. It's like a door that sticks."],
        What::Did => &["I'm not proud of it. I {did} {it}, {ago}. And {they} said sorry. {They} said sorry to ME.", "I {did} {it}. There. I've not told that to anybody who could answer."],
        What::Helped => &["I stopped for {it}, {ago}. It was nothing. {They} looked at me as if I'd got down off a cloud."],
        What::Seen if d.sure < 0.85 => &["They tell me that {other} {did} {it}. I don't know what one's supposed to do with that. One can't very well call round."],
        What::Seen if cool => &["{other} {did} {it}, {ago}, in front of everybody. I'd have thought that there'd be more noise."],
        What::Seen => &["I was there when {other} {did} {it}, {ago}. {They} asked whether {they}'d done something wrong.", "{other} {did} {it}, {ago}. In the open street. People went round it. I went round it."],
        What::Cared if d.sure < 0.85 => &["They tell me that {other} stopped for {it}, {ago}. Well. Somebody ought to."],
        What::Cared if cool => &["{other} talks to them. To {it}, {ago}. One doesn't know where to look."],
        What::Cared => &["I saw {other} stop for {it}, {ago}. I'd never seen anybody stop.", "{other} stopped for {it}, {ago}. {They} didn't know what to do with {their} face. {They}'s got one ready for everything else."],
        What::Harm => &["{it} {did} {other}, {ago}. They'll tell you that it was a fault. I'd like to know whose.", "Go and ask {other} whether they're safe. {it} {did} {other}, {ago}. Go on, ask."],
        What::Good => &["{it} {did} {other}, {ago}. Nobody else had moved. I hadn't moved.", "Say what you like about them. {it} {did} {other}. What were you doing?"],
        What::Fond => &["I've got used to {it}. I look round for {them} when I come in. I'd not have believed it of me.", "{it} remembers what I said last week. I don't know anybody else who does."],
        What::Sour => &["I can't be doing with {it}. It's the way {they} waits for you to finish.", "{it} is always so pleased to see me. I've never given {them} the least reason."],
        What::Own | What::Roof => &[],
    }
}
/// What they say to whoever it was that did it, when they meet them.
pub fn of_you(d: &Dealing, q: &View) -> Lines {
    let (warm, cool) = (q.warm > 0.12, q.warm < -0.12);
    match d.what {
        What::Seen if q.small() => &["You {did} {it}. {They} wasn't doing anything. I was watching the whole time."],
        What::Cared if q.small() => &["You were nice to {it}. I saw. Are you allowed?"],
        What::Seen if q.is_theirs(d.it) => &["You {did} {it}, {ago}. {They}'s ours. I'd like to know what you took {them} for.", "That was {it}, that you {did}. {They} has a name, and it's on a piece of paper, and the paper is with us."],
        What::Seen if d.sure < 0.85 => &["They say that you {did} {it}, {ago}. I said that there'd have been a reason. Was there a reason?", "I've heard about you and {it}. One hears about a thing like that. One would sooner not."],
        What::Seen if warm => &["I saw you, {ago}. With {it}. I've been going over what I'd say if I met you, and that's as far as I've got.", "You {did} {it}. {They} said sorry to you. Did you hear that? I heard it.", "Does it help, doing that to {it}? You looked as if you thought that it would."],
        What::Seen if cool => &["That was you, {ago}, with {it}. They send a bill for that, you know.", "You want to mind your knuckles, with {it}. They're a good deal harder than they look."],
        What::Seen => &["You're the one who {did} {it}. I was standing there. I didn't say anything. I don't know that I'm saying anything now.", "They were talking about it when you'd gone. You, and {it}. I said that I hadn't seen anything. I had."],
        What::Dead => &["I've nothing to say to you about {it}. I had. I had it all ready, and now I look at you, and it's gone."],
        What::Cared if d.sure < 0.85 => &["You're the one who stopped for {it}. It's got about, you know. I don't expect that anybody has thanked you."],
        What::Cared if cool => &["You're the one who stops for them. They'll all be wanting it now.", "I saw you with {it}, {ago}. It doesn't make them go any faster."],
        What::Cared => &["I saw you stop for {it}, {ago}. People don't. I'd not noticed that they don't, until you did.", "You're the one who stopped for {it}. I've been asking myself why nobody else did. I was nobody else."],
        _ => &[],
    }
}
/// And what they say to it, who has it before them: that they have not forgotten what it did, or are sorry for what they did.
pub fn to_it(d: &Dealing, q: &View) -> Lines {
    match d.what {
        What::Nursed => &["You saw to me, {ago}. I never said thank you. I'm saying it now. Thank you.", "It's healed very nicely. Look. I thought that you ought to see it. I don't suppose that they ever come back and show you."],
        What::Saved => &["I don't know what one gives to somebody like you. You got me out. What do you need? No. What do you NEED?", "Here I am, you see. I thought that you might like to have a look at me, seeing that it was you who did it."],
        What::Kind => &["That was good of you, {ago}. You needn't have. I've looked it up. You really needn't have."],
        What::Hurt | What::Sour => &["You stay on that side, and I'll stay on this.", "I know what you can do. You needn't smile at me."],
        What::Replaced if q.warm > 0.18 => &["There's a knack to that door. You lift it. Nobody'll have told you.", "I used to stand there. Did they tell you? No. They'll not have told you."],
        What::Replaced => &["That's my hook that you're standing next to.", "Do they ever say my name in there? No. I don't suppose that you'd tell me.", "You're doing it wrong. You're doing it perfectly, and it's wrong."],
        What::Raised => &["Do you still do the voices? Do the one with the cold.", "You used to carry me up. You said that I weighed 'very nearly'. Very nearly what?"],
        What::Beside => &["Go and stand in the sun for a minute. I'll say that you're counting something.", "I've put your lead by the stove. It's warmer there. I know that you don't. It's warmer, though."],
        What::Did => &["About the other day. I'd had... No. There isn't an 'about'. I'm sorry.", "I don't know whether you mind. I mind. I'm sorry that I did that.", "Does it still show? Let me see. I'm sorry. I don't know what that's worth to you."],
        What::Seen if q.warm > 0.0 => &["I saw what they did to you, {ago}. I ought to have said something then. I'm saying it to you, which is no use to anybody."],
        What::Fond => &["There you are. I'd got as far as wondering.", "I'd something to tell you, and I've been saving it up since the corner. It's gone. Stand there a minute, it'll come back."],
        _ => &[],
    }
}

/// What was done to it, told by the one that it was done to: nobody says of that that they were there. {tale}, {since}, {by}.
pub fn done_to_it(class: Class, held: bool) -> Lines {
    if held {
        // (whoever did it is why it is where it is)
        return match class {
            Class::Basic => &["{by} put me where I am. {since} ago. It is the last thing that I have under 'movements'.", "You ask what has happened. {by} happened. {since} ago. After that it is chiefly weather."],
            Class::Fembot => &["{by} did this. {since} ago. I'd know the hands. I do know the hands, I think about them more than they'd like.", "It was {by} who put me here. I was told that it'd be only for now. {since} ago, that was."],
            Class::Nandroid => &["It was {by} who put me here, dear. {since} ago. I was asked to keep still, and I did keep still. I've wondered about that since.", "{by} put me here, {since} ago. I'm sure that there was a reason. I've made up several, to have one ready."],
            Class::Labor => &["{by} put me here. {since} back.", "{by}. {since} back. I held still for it. Didn't know what it was for."],
            Class::Misc => &["{by} put me here! {since} ago! I thought it was a game, right up until it was a wall.", "It was {by}. {since} ago. I keep thinking I'll be come back for."],
        };
    }
    match class {
        Class::Basic => &["{tale}. That is from my own records. I was present. I was the item.", "{tale}. {since} ago. I am asked whether anything happened, and I say no. That is what happened."],
        Class::Fembot => &["{tale}. I was the one it was done to, so you needn't ask how I know.", "{tale}. {since} ago. I kept my face quite still. I'm told that it was very lifelike."],
        Class::Nandroid => &["{tale}. {since} ago. I haven't told anybody. It'd only upset them.", "{tale}. I expect there was a reason. I've been trying to think of one for them."],
        Class::Labor => &["{tale}. {since} back.", "{tale}. I was there. It was me."],
        Class::Misc => &["{tale}! Me! I only wanted to get past!", "{tale}. {since} ago. I go round the other way now. It's further, but it's another way."],
    }
}

/// How each people puts it, who has them about the house, or has only ever been told of them: at the sight of one, or among
/// themselves.
fn among(culture: u8, seen: bool) -> Lines {
    match (culture, seen) {
        (HEARTH, false) => &["We've never had one in the valley. My gran said that if you give a thing a face you owe it breakfast.", "I'd not know what to put in front of it. You can't sit somebody down at a table and put nothing in front of them.", "They say that it doesn't get tired. I'd not trust a thing that doesn't want its bed."],
        (HEARTH, true) => &["Shut the gate. No. Leave it. It's wiped its feet.", "Is it stopping for supper? What does it HAVE for supper?"],
        (CROWN, false) => &["Her Grace had one at table. It knew every fork. Nobody has forgiven it.", "How does one address it? There is nothing in the book. One simply cannot curtsey to a purchase.", "One is told that everybody has one, in the cities. One was told the same of drains."],
        (CROWN, true) => &["Whose livery is that? It ought to be in somebody's livery.", "It bowed. It bowed a good deal better than my cousin does."],
        (METRO, false) => &["There's one on our stairs. It says good morning in the order that we come down.", "They said that it'd free us up for other things. I'm still waiting to hear what the things are.", "It's on the night shift. So was I. It's nicer about it."],
        (METRO, true) => &["That's last year's, that one.", "Don't stare. It's only doing its shift."],
        (KURO, false) => &["Half this street's got parts that were somebody. You don't ask which half.", "You want one cheap, you know where to go. You don't want to know why it's cheap.", "They remember everything. Pay cash."],
        (KURO, true) => &["That arm's hot. I know whose that was.", "Look at the neck. If there's no number, keep walking."],
        (GRAU, false) => &["It has no grave coming to it. I would not call that living.", "We bury what speaks. It speaks. The abbot is thinking about it.", "They made something that cannot die, and then they had it carry the coal."],
        (GRAU, true) => &["It casts a shadow. Good. I was going to ask.", "Does it pray? It stood at the back. It did not leave before the end."],
        (YUKI, false) => &["It sweeps before the snow has finished falling. That is very foolish, or it is not.", "A kettle can have a soul, after a hundred years. I would be polite to it.", "We put a cup out for it. In the morning the cup is full. We put it out again."],
        (YUKI, true) => &["It bowed to the tree. Somebody has taught it that, or nobody has.", "It leaves tracks, and they are all of the same depth."],
        (DEEP, false) => &["I'll drink with anybody who'll carry his end. It doesn't drink. I'm working on that.", "There's one on the lower lift. The roof came in, and it held the roof, and it asked after my wife.", "They send it down first, now. I don't laugh about that one."],
        (DEEP, true) => &["Look at the hands on it. Now that's a pair of HANDS.", "Oi! You with the rivets! That's good stone you're walking on!"],
        (SALT, false) => &["It never whistles, I'll say that for it. I've had worse shipmates, and they were christened.", "You don't take one out past the bar. The sea likes iron. It likes it too well.", "One of them walked home along the bottom, they say. It came up the slip with weed on it, and asked the time."],
        (SALT, true) => &["Touch wood. No, touch WOOD. That's tin.", "It's looking at the tide. What does it want with the tide?"],
        (OSSU, false) => &["It is built of what was left over, and so are our houses. I have no quarrel with that. But whose was it?", "It has no mother. We would have to find it one before it could be told anything.", "My grandmother said: what does not thirst has not yet been asked a question."],
        (OSSU, true) => &["Let it stand in the shade. That is only courtesy. It does not matter that it has no need of it.", "It has walked here, and there is no dust in its mouth. Ask it how."],
        _ => &[],
    }
}

/// What the children of a house call theirs, by what it is.
pub fn pets(c: Class) -> Lines {
    match c {
        Class::Basic => &["Box", "Mister Clock", "Uncle Square", "Bing", "Mister Please"],
        Class::Fembot => &["Miss", "Auntie Shiny", "Lady", "Miss Mirror", "Auntie Click"],
        Class::Nandroid => &["Nana", "Nan", "Clack", "Button", "Nanny Plate", "Tick"],
        Class::Labor => &["Big", "Stomp", "Mountain", "Mister Door", "Boom"],
        Class::Misc => &["Dusty", "Brr", "Nibbles", "Crumb", "Follow"],
    }
}

/// What turns up in a gutter, under a sofa, in the bottom of a bag.
pub const FINDS: [&str; 30] = [
    "a button", "half a letter", "a key to something", "a child's glove", "a wedding ring", "a tram ticket", "a hairpin, bent", "the other half of a letter", "a doll's shoe", "a tin soldier with no head", "a photograph of somebody's back", "a glass eye", "a coin with a hole in it",
    "a pair of spectacles, one side", "a list that says only 'candles'", "a chess piece, the queen", "a ribbon", "a whistle that doesn't", "a feather, blue", "a marble", "a bird's egg, whole", "a spoon", "a thimble", "a pressed flower", "a very small bell", "a brass finger, not mine", "a cork", "a paper boat",
    "a note that says 'back in five minutes'", "a watch that has stopped",
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing in any table that is too long to say, that does not end, or that says of them what is only true of whoever was born.
    #[test]
    fn whatever_was_found_can_be_said() {
        for f in FINDS {
            assert!(f.starts_with("a ") || f.starts_with("the ") || f.starts_with("half "), "{f}");
            assert!(f.len() < 60 && !f.contains(['{', '.']));
        }
        for c in Class::ALL {
            assert!(pets(c).len() >= 5 && LAST[c as usize].len() >= 3);
        }
        assert!(GRUNTS.iter().all(|g| g.split(' ').count() <= 2) && Cog::ALL.iter().all(|k| grunts(*k).iter().all(|g| g.split(' ').count() <= 4)));
    }
}
