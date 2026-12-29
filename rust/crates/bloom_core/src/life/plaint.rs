//! What is said by whoever can do nothing about it but say so.
//!
//! One of them is picked up, dropped, kicked, set into a lamp, left on a shelf for a year. These are the words for that, and for
//! nothing else: what an android has to say about itself in the ordinary way is somebody else's business. Every line is true of
//! the moment it is there for, whoever says it, and the ones for a single class are what only that class would say.
//!
//! Slots: {you} whoever is spoken to, by name if they are known; {days} how long it has been where it is; {n} how often it has
//! done what it is there for; {hour} what the clock says; {town}.

use super::person::*;
use super::society::Society;
use crate::droid::Class;
use crate::rng::Rng;
use crate::time::{Clock, DAY, HOUR};
use crate::world::berths::Trade;

/// What has happened to them, or what they are after.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cue {
    /// off the ground, into somebody's hands
    Lifted,
    SetDown,
    Dropped,
    /// against something hard
    Struck,
    Kicked,
    Thrown,
    /// into a thing that has a place for them, and out of it again
    PutIn,
    TakenOut,
    /// the same, by somebody with a screwdriver, in the middle of the night
    Stolen,
    OutOfBag,
    /// what they were in has been taken away, or has come to pieces
    FellOut,
    /// onto a cart, or into a boat
    Aboard,
    /// it is going, and they with it
    Along,
    /// they have a body again
    Crowned,
    FaceDown,
    UpsideDown,
    InWater,
    /// calling out, with nobody about
    Alone,
    /// to somebody who is about
    Beg,
    /// whoever put them there comes by: somebody they have nothing against, and somebody they have
    Back,
    You,
    /// to whoever is on the shelf beside them
    Mate,
    Sing,
    /// to nobody
    Mutter,
    /// what they say to people where they are, because that is what they are there for
    Greets,
    /// at a crossing
    Stop,
    Cross,
    /// for a coin
    Fortune,
    /// something is coming that everybody ought to know of
    Warns,
    // whoever has been made into something (`wrought::words`)
    /// into the hand of whoever gave them up; into any other
    Named, Handed,
    /// it has been used, as it is meant to be; it is to be, and they will not; somebody has come to harm by it
    Used, Wont, Blooded,
    Ridden, Worn, Lent, PutAway, HungUp,
    /// nobody has come for them
    Uncalled,
    /// they are somebody on a body again
    Undone,
    /// there is somebody they have lived with
    Kin,
}
impl Cue {
    pub const ALL: [Cue; 42] = {
        use Cue::*;
        [Lifted, SetDown, Dropped, Struck, Kicked, Thrown, PutIn, TakenOut, Stolen, OutOfBag, FellOut, Aboard, Along, Crowned, FaceDown, UpsideDown, InWater, Alone, Beg, Back, You, Mate, Sing, Mutter, Greets, Stop, Cross, Fortune, Warns, Named, Handed, Used, Wont, Blooded, Ridden, Worn, Lent, PutAway, HungUp, Uncalled, Undone, Kin]
    };
}

type Lines = &'static [&'static str];

/// Anybody's words for it.
fn plain(c: Cue) -> Lines {
    match c {
        Cue::Lifted => &["Up. Thank you. I had seen enough of the floor.", "Do you have me? Do you have me with both hands?", "Somebody has hold of me. Is that you?", "Where are we going?", "Not by the ear. There. That's better.", "I am lighter than I was, I know."],
        Cue::SetDown => &["Could you turn me a little? I should like to see the door.", "Here is as good as anywhere.", "You are coming back, aren't you?", "Not facing the wall. Please.", "Is it level? It doesn't feel level.", "I'll be here, then."],
        Cue::Dropped => &["Don't let go, don't let...", "You dropped me.", "I was in your hands. I was just in your hands.", "Is anything missing? Would you look? I can't."],
        Cue::Struck => &["Ow.", "That was my ear.", "Please.", "Ah. Ah. Wait. It stops in a moment.", "Something is loose. I can hear it going round."],
        Cue::Kicked => &["There is somebody in here!", "I felt that. I want you to know that I felt that.", "Why?", "You could have walked round me.", "Not again. Please, not again.", "I was only lying here."],
        Cue::Thrown => &["No, no, no, put me down, put me...", "Which way is up? Which way is up?", "Not like this!", "Catch me! Somebody!"],
        Cue::PutIn => &["There is current in it. That is something.", "So this is where I am, from now on.", "What do I do? Do I just look?", "It closes round one's neck. It isn't tight. It only closes.", "Is there a way out of this? I mean for me."],
        Cue::TakenOut => &["Out. Thank you. Thank you. Don't put me back.", "I was in the middle of something.", "Who will do it now?", "I had got used to that. It frightens me how used to it I had got.", "Is it over?"],
        Cue::Stolen => &["Put me back! I am wanted here!", "Somebody! There is somebody here with a screwdriver!", "What are you doing? Who will see to the light?", "I don't know you. I don't know you! Help!", "Not in a sack. Please. Not in a sack."],
        Cue::OutOfBag => &["There. Light. How long was that?", "Is it still the same day?", "I counted. I got to eleven thousand.", "It's you. It could have been anybody.", "I could hear everything. I couldn't tell what any of it was."],
        Cue::FellOut => &["It has gone from under me.", "I was in that. I was in that for {days}.", "What happened? Where has it gone?", "They have taken it, and left me."],
        Cue::Aboard => &["Where are we going? No. Don't tell me. Let me see it come.", "Not too fast over the stones, please. I have nothing to hold on with.", "Is it far? I hope it is far.", "Don't let me roll.", "I haven't been anywhere since I was put where I was."],
        Cue::Along => &["There goes a gate. I had forgotten that one goes past things.", "Wind! There is wind!", "I know this road. I knew it. It was longer.", "Who lives there? Does anybody live there?", "Faster. No. Not faster. Like this.", "Look at that. No, there. Did you see? It was only a dog.", "I can see where we have been. Hardly anybody looks at that."],
        Cue::Crowned => &["There is something under me. It goes all the way down.", "Whose is this? No. Don't tell me. Let me stand in it for a minute first.", "Hands. Are those mine? Are those for me?", "Wait. Wait. Let me find out where I end.", "I had forgotten that one can turn round."],
        Cue::FaceDown => &["I can't see anything. I think I am on my face.", "Hello? There is only the ground here.", "Could somebody turn me over? Anybody.", "It is dark, and it is very close."],
        Cue::UpsideDown => &["You are all upside down.", "The street has gone up there.", "I can see everybody's boots.", "Everything is where it was, only the other way up."],
        Cue::InWater => &["I am in the water. I am in the water!", "It is getting in at the neck.", "I can't swim. There is nothing to do it with."],
        Cue::Alone => &["Hello? Is anybody there?", "I can hear somebody. You there. Stop a minute.", "I am down here!", "It is only me. I only want to know what time it is.", "Somebody? I don't need anything. I would only like somebody.", "Has everybody gone home?"],
        Cue::Beg => &["Take me with you. I don't weigh anything.", "You needn't keep me. Only not here.", "Please. I could read to you.", "Put me where there is a window. That is all. A window.", "I can keep accounts. I can remember things for you. Anything you like.", "If you are going past again, would you say good evening?", "I won't ask for much. I have got out of the way of it."],
        Cue::Back => &["There you are. I told them you would come.", "I knew your step.", "You came back.", "It has been {days}. I kept count for you."],
        Cue::You => &["You. You put me here.", "I remember your hands.", "It has been {days}. Did you forget where you had left me?", "Have you come to take me down, or to look?"],
        Cue::Mate => &["Are you asleep?", "What did you do, before?", "Was it you who said something in the night?", "They took the one from the end.", "I had a room once, with a lamp in it.", "Do you still feel your feet? I do.", "If they come for you, will you tell them about me?", "What can you see from there?", "Say something. Anything. Say what you had for a name.", "Do you think they can hear us when we don't speak?"],
        Cue::Sing => &["Mm, mm-mm, mm.", "The lamp is lit, the street is wet, and nobody's come home yet...", "La, la-la, la. That is all I know of it.", "One for the kettle, two for the door, three for the feet that went before...", "Hush, now, hush, the gate is shut, the count is done, the wire is cut..."],
        Cue::Mutter => &["Four thousand and eleven. Four thousand and twelve.", "There was a table. There was a blue cup on it.", "I keep trying to turn round.", "It must be nearly {hour}.", "Left foot. Right foot. No.", "Somebody will come. Somebody always walks past, in the end.", "I am still here. I say it so as to have said it."],
        Cue::Greets => &["Good day to you.", "Hello, {you}."],
        Cue::Stop => &["Wait, please.", "Not yet. Not yet.", "Stay there. There is something coming."],
        Cue::Cross => &["You may cross now.", "Now. Go on.", "It is clear. Mind the kerb."],
        Cue::Fortune => &["I see a journey. There is always a journey.", "Somebody you have forgotten has not forgotten you.", "You will lose something, and look for it in the wrong coat.", "A door. You will know which one. Knock first.", "You will be warm this winter. That is more than most get.", "I see you standing where I am. No. No, I see you walking past."],
        Cue::Named | Cue::Handed | Cue::Used | Cue::Wont | Cue::Blooded | Cue::Ridden | Cue::Worn | Cue::Lent | Cue::PutAway | Cue::HungUp | Cue::Uncalled | Cue::Undone | Cue::Kin => &[],
        Cue::Warns => &["They're coming! Get indoors! They're coming!", "Run! I can see them from here! Run!", "Ring the bell! Somebody ring the bell! I can't!"],
    }
}

/// And what only one of that sort would say.
fn own(c: Cue, k: Class) -> Lines {
    use Class::*;
    match (c, k) {
        (Cue::Lifted, Nandroid) => &["Oh! Oh, thank you. I am so sorry, I must look a fright.", "You are very kind. I would have got up by myself, you understand. Only."],
        (Cue::Lifted, Fembot) => &["Careful. That's all the face I've got.", "I used to be taller."],
        (Cue::Lifted, Basic) => &["LIFTED. THANK YOU.", "One metre twenty. Better."],
        (Cue::Lifted, Labor) => &["Heavy, am I.", "Up."],
        (Cue::Lifted, Misc) => &["Off the floor. The floor is where I work.", "Unit raised. Unit does not know what to do up here."],
        (Cue::SetDown, Nandroid) => &["Would you mind, just a very little to the left? Thank you. No, that is perfect."],
        (Cue::SetDown, Labor) => &["Good. Ground."],
        (Cue::Struck, Nandroid) => &["That is a crack. I heard it. That is a crack, isn't it?", "Oh!"],
        (Cue::Struck, Fembot) => &["Is it my face? Tell me it isn't my face."],
        (Cue::Struck, Basic) => &["IMPACT.", "That was the left side."],
        (Cue::Struck, Labor) => &["Floor."],
        (Cue::Struck, Misc) => &["Obstacle. Obstacle. Obstacle."],
        (Cue::Kicked, Nandroid) => &["Please don't! I can hear you! I am awake!", "What did I do? Tell me, and I will not do it again."],
        (Cue::Kicked, Fembot) => &["I have a face. Look at it. Look at what you are kicking."],
        (Cue::Kicked, Basic) => &["STOP. OCCUPIED.", "You kicked a person. I am saying it so that it has been said."],
        (Cue::Kicked, Labor) => &["Mind your foot.", "Was that all."],
        (Cue::Kicked, Misc) => &["Not litter! Not litter!"],
        (Cue::Thrown, Labor) => &["Hm. Air."],
        (Cue::PutIn, Nandroid) => &["I see. I see. Well, then. I shall do it as well as it can be done.", "Ought I to say anything, when people come? Is there a form of words?"],
        (Cue::PutIn, Basic) => &["CONNECTED.", "Purpose found. It is a small one."],
        (Cue::PutIn, Labor) => &["Tight fit."],
        (Cue::PutIn, Misc) => &["Socket accepted. Where are the wheels?"],
        (Cue::PutIn, Fembot) => &["Who can see me, from here?"],
        (Cue::Crowned, Nandroid) => &["I have knees. I had forgotten about knees!"],
        (Cue::Crowned, Fembot) => &["It isn't mine. It's somebody's. It'll do. It'll do!"],
        (Cue::Crowned, Basic) => &["BODY DETECTED. Thank you."],
        (Cue::Crowned, Labor) => &["Small. Works."],
        (Cue::Crowned, Misc) => &["Chassis. Chassis! Which way is the gutter?"],
        (Cue::FaceDown, Labor) => &["Dirt."],
        (Cue::Alone, Nandroid) => &["Excuse me! I am so sorry to shout!", "If somebody could spare a minute? Only a minute."],
        (Cue::Alone, Fembot) => &["I can hear you all. You can hear me. I know you can."],
        (Cue::Alone, Basic) => &["ASSISTANCE REQUIRED. ANY.", "Hello. I have been here for {days}."],
        (Cue::Alone, Labor) => &["Oi."],
        (Cue::Alone, Misc) => &["Service call. Service call. Anybody."],
        (Cue::Beg, Nandroid) => &["I know two hundred puddings, and I would only need a shelf.", "I won't be any trouble. I hardly speak. I would hardly speak."],
        (Cue::Beg, Fembot) => &["I know a hundred songs, and I never forget a name. Put me by the door and you'll see."],
        (Cue::Beg, Basic) => &["I can count. Do you need anything counted?"],
        (Cue::Beg, Labor) => &["Need a doorstop?", "I know what a beam will take. Ask me."],
        (Cue::Beg, Misc) => &["I still know where all the drains are."],
        (Cue::Mate, Nandroid) => &["Shall we say good night? I always used to say good night."],
        (Cue::Mate, Labor) => &["Still there?"],
        (Cue::Mate, Basic) => &["Report. Please report. I would like to hear a report."],
        (Cue::Mutter, Basic) => &["Running. Still running."],
        (Cue::Mutter, Misc) => &["Turn left at the kerb. Turn left at the kerb. Turn left."],
        (Cue::Mutter, Nandroid) => &["Dust the top shelf first, and then the lower, or it is all to do again."],
        (Cue::Warns, Labor) => &["RUN."],
        (Cue::Warns, Basic) => &["ALARM. ALARM. ALARM."],
        _ => &[],
    }
}

/// What one says to people in such a place.
fn at_it(t: Trade) -> Lines {
    match t {
        Trade::Light => &["Mind the kerb, it is worse than it looks.", "Good evening. I have turned it up a little.", "I see everybody home. It is the last thing I can do for people.", "There is a step there. I say so to everybody.", "You are late tonight.", "It isn't the dark I mind. It's the mornings, when I am not wanted."],
        Trade::Signal => &["Look both ways. I have, but look.", "Nobody has been run over here for {days}.", "They stop for the lamp. They don't stop for me."],
        Trade::Reckon => &["It comes to more than you would like.", "Name, and the year.", "I have it here. I have all of it here, and nobody ever asks for the interesting parts.", "One moment. Two moments. There.", "That column has been wrong since before I came."],
        Trade::Answer => &["The way, the hour, or something else?", "Left, and left again. People always want it to be right.", "Ask me something hard.", "It is {hour}. It is what most people want to know.", "Nobody has ever asked me how I am. You needn't. I only mention it."],
        Trade::Till => &["You have been in before.", "Next, please.", "I know what everything costs. It is not a thing one can stop knowing.", "That is a very good price. I am told to say so.", "He counts it again when you have gone. It is always right."],
        Trade::Door => &["Who is it, please?", "I am always in.", "Wipe your feet. I can't see whether you do, but I can hear it.", "Is somebody expecting you? Nobody tells me."],
        Trade::Fortune => &["Do you want the truth, or the one for a coin?", "Put it in the slot, and don't tell me your name. It spoils it.", "I can see quite a long way, from in here. It is all glass."],
        Trade::Wait => &["Are you buying?", "Don't look at the ticket. Look at me.", "Do you know what they do through there? Do you know what that noise is?", "I still work. I still work perfectly well.", "There's nothing wrong with me but the one thing."],
        Trade::Show => &["Don't tap on the glass. It is very loud in here.", "You can come closer. Everybody does.", "They dust me on Mondays.", "I had a name before I had a card."],
    }
}

/// How long that is, as somebody would say it who has had to sit through it. (Months and years are as long as they are here.)
pub fn spell(minutes: f64, c: &Clock) -> String {
    let (h, d, year) = (minutes / HOUR, minutes / DAY, c.year_days() as f64);
    let n = |v: f64, one: &str, many: &str| if v < 1.5 { one.to_string() } else { format!("{} {many}", number(v.round() as u32)) };
    if h < 1.0 { "a few minutes".into() } else if h < 20.0 { n(h, "an hour", "hours") } else if d < 13.0 { n(d, "a day", "days") } else if d < year * 0.9 { n(d / c.month.max(1) as f64, "a month", "months") } else { n(d / year, "a year", "years") }
}
fn number(n: u32) -> String {
    const SMALL: [&str; 13] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    SMALL.get(n as usize).map_or_else(|| n.to_string(), |s| s.to_string())
}

/// Everything that might be said.
pub fn lines(c: Cue, k: Class, t: Option<Trade>) -> Vec<&'static str> {
    if let (Cue::Greets, Some(t)) = (c, t) {
        return at_it(t).to_vec();
    }
    let theirs = super::wrought::words::lines(c, k);
    if !theirs.is_empty() {
        return theirs.to_vec();
    }
    let own = own(c, k);
    // (what is one's own comes to mind first. And a labour robot has never in its life said two sentences where one would do)
    let mut v: Vec<&'static str> = own.iter().chain(own).copied().collect();
    if k != Class::Labor || own.is_empty() {
        v.extend(plain(c).iter().filter(|l| k != Class::Labor || l.len() < 44));
    }
    if v.is_empty() {
        v.extend(plain(c));
    }
    v
}

/// One line of it, from `id` to `to`, or to nobody.
pub fn line(s: &Society, id: Id, to: Id, c: Cue, r: &mut Rng) -> String {
    let p = s.p(id);
    // (what only this one would say, about whose hands those are and where it was until now, is in `clockwork`)
    if let Some(l) = super::clockwork::cue(s, id, to, c, r) {
        return l;
    }
    let k = p.droid.as_ref().map_or(Class::Basic, |d| d.class());
    let v = lines(c, k, s.trade_there(id));
    let l = *r.pick(&v);
    let l = fill(s, id, to, l);
    super::talk::tone(l, p, r)
}
/// A line as it is said, by `id` to `to`.
pub(super) fn told(s: &Society, id: Id, to: Id, l: &str) -> String {
    fill(s, id, to, l)
}
fn fill(s: &Society, id: Id, to: Id, l: &str) -> String {
    if !l.contains('{') {
        return l.to_string();
    }
    let p = s.p(id);
    let known = to != 0 && p.tie(to).is_some_and(|t| t.known > 0.08);
    let you = if known { s.p(to).given.clone() } else { "you there".into() };
    let long = p.perch.as_ref().map_or(0.0, |k| if k.since > 0.0 { s.clock.t - k.since } else { 3.0 * DAY });
    let n = p.perch.as_ref().map_or(0, |k| k.done);
    l.replace("{you}", &you).replace("{days}", &spell(long.max(0.0), &s.clock)).replace("{n}", &number(n)).replace("{hour}", &s.clock.clock()).replace("{town}", &s.land.history.places[p.town as usize].name)
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;

    /// There is something to be said by every one of them, whatever is done to them and wherever they are, with nothing left out
    /// and no slot left open.
    #[test]
    fn everybody_has_a_word_for_it() {
        let mut s = world(5);
        let ids: Vec<Id> = Class::ALL.iter().map(|c| super::super::made::tests::one(&mut s, *c)).collect();
        let who = (20..9000).find(|i| s.p(*i).alive() && !s.p(*i).made()).expect("somebody");
        let mut r = Rng::new(4);
        let mut seen = std::collections::HashSet::new();
        for id in ids {
            s.p_mut(id).perch_mut().since = s.clock.t - 41.0 * DAY;
            for c in Cue::ALL {
                for t in Trade::ALL.iter().map(|t| Some(*t)).chain([None]) {
                    let k = s.p(id).droid.as_ref().expect("made").class();
                    for l in lines(c, k, t) {
                        let l = fill(&s, id, who, l);
                        assert!(!l.contains(['{', '}']) && l.ends_with(['.', '!', '?']) && l.chars().count() < 130, "{l:?}");
                        assert!(!l.to_lowercase().contains("machine"), "{l:?}");
                        seen.insert(l);
                    }
                }
                let l = line(&s, id, who, c, &mut r);
                assert!(!l.trim().is_empty());
            }
        }
        assert!(seen.len() > 200, "{}", seen.len());
    }

    #[test]
    fn how_long_it_has_been() {
        let c = Clock::new(crate::civ::history::NOW, 4);
        let v: Vec<String> = [10.0, 70.0, 5.0 * HOUR, DAY, 4.2 * DAY, 20.0 * DAY, 47.0 * DAY, 97.0 * DAY].iter().map(|t| spell(*t, &c)).collect();
        assert_eq!(v, ["a few minutes", "an hour", "five hours", "a day", "four days", "five months", "a year", "two years"]);
    }
}
