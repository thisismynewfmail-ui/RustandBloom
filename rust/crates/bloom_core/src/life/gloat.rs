//! What is said in a plant: by whoever is in it, by whoever hangs behind them and sees it, and by those who work there and like it.
//!
//! Whoever is being taken to pieces says something to what is being done to them just then, and to nothing else; so it is asked for by the touch
//! (`world::rig::Touch`), and there is something for each of them in the way that each sort of them has of putting things ([`pleads`]). What is so
//! of them comes to mind sooner than what anybody would say: who had the papers, what they did, how long they have been on, whether that arm was their own. A line that
//! has a word in braces which nobody can fill is not for them, and is not said.
//!
//! The crew ([`gloats`]) has a table apiece, because nobody else in the world talks like that. There are ten of them, one of each to a yard. They are not stupid,
//! they do not shout, and none of them means it badly: that is what is the matter with them. One of them has no words of its own (`ditto`), and says what the others have said who
//! were there before; some of that it has out of the tables here.
//!
//! And there are those who have been through a press and are still there ([`cubed`], [`next_to`]), the forty on the drum who talk in the dark ([`choir`]), and upstairs, in
//! the light, somebody tired behind a counter ([`counter`]), and whoever has come to hand over theirs ([`hands_over`]).
//!
//! A line may begin with a mark, or with several. It is then for somebody who has that, and nobody else says it: `#` a body, `^` a hand, `~` a leg, `*` all four limbs, `%` work that
//! is picking things up; `+` it is an arm that it is about, `_` it is a leg. The words in braces: of whoever speaks, `{me}`, `{years}` "eleven years", `{new}` what they cost, `{town}`,
//! `{part}` left arm, `{limb}` arm, `{side}` left; `{owner}` whose they were, and `{them}`; `{before}` who hung before them. Of somebody who is only spoken of, `{name}`, `{they}`, `{them}`, `{their}`,
//! and `{taller}`, which is the name if that is so.
//! What the crew is told of them is in [`Fill`].
//!
//! Short sentences. Nobody in here says what they feel. The word for what comes at night is not used for anything that stands in the cellar: it would be a comfort,
//! and it is not so.

use super::clockwork::{regard, span, word, Case};
use super::dealings::had_since;
use super::makes;
use super::mill::Load;
use super::person::{Deed, Id, Person, Role};
use super::society::Society;
use crate::civ::phrase::number;
use crate::droid::press::How;
use crate::droid::{Berth, Change, Class, Droid, Seat};
use crate::rng::{hash_str, Rng};
use crate::time::DAY;
use crate::world::rig::Touch;

/// Is it one of those who like it? (It is the first thing in their books: `droid::book::Model::tags`.)
pub fn cruel(p: &Person) -> bool {
    p.tags.first().is_some_and(|t| t == "cruel")
}

type Lines = &'static [&'static str];

// ---------------------------------------------------------------------------------------- putting it together

/// The words put in. Nothing, if there is one that nobody knows: then the whole of it is not for them.
fn filled(l: &str, word: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let mut o = String::with_capacity(l.len() + 24);
    let mut rest = l;
    while let Some(a) = rest.find('{') {
        let b = a + rest[a..].find('}')?;
        o += &rest[..a];
        o += &word(&rest[a + 1..b])?;
        rest = &rest[b + 1..];
    }
    Some(upper(&(o + rest)))
}
/// A large letter wherever a sentence begins, for a word that has been put in there does not know that it stands first.
fn upper(l: &str) -> String {
    let mut o = String::with_capacity(l.len());
    let (mut first, mut stop) = (true, false);
    for c in l.chars() {
        if c.is_alphanumeric() {
            if first { o.extend(c.to_uppercase()) } else { o.push(c) }
            first = false;
        } else {
            first |= stop && c == ' ';
            o.push(c);
        }
        stop = matches!(c, '.' | '?' | '!') || stop && c == '\'';
    }
    o
}
/// Longer than that nobody says anything, with that going on.
const LONG: usize = 170;

/// One of them, by how readily each comes to mind.
fn one_of(v: &[(f32, String)], r: &mut Rng) -> Option<String> {
    let v: Vec<&(f32, String)> = v.iter().filter(|l| l.1.chars().count() <= LONG).collect();
    let w: Vec<f32> = v.iter().map(|l| l.0).collect();
    v.get(r.weighted(&w)).map(|l| l.1.clone())
}
/// The same, for somebody to whom that is done again and again. What anybody would say (`any`) everybody has in an order of their own, and it comes to mind bit by bit; how far on in it they
/// are goes by how much of them is `gone`, if it is that, and by the clock if it is anything else. So nobody says over the second arm what they said over the first, nor the same again a moment
/// later. What is only so of them (`more`) comes in among the rest: once in so many rounds, and then a good deal more readily.
fn by_and_by(s: &Society, t: Touch, gone: usize, mut any: Vec<(u64, String)>, more: Vec<(usize, u64, String)>, r: &mut Rng) -> Option<String> {
    let on = if matches!(t, Touch::Torn(_) | Touch::Shown(_)) { gone } else { (s.clock.t / 2.5).max(0.0) as usize };
    any.sort_by_key(|l| l.0);
    let few = (any.len() / 5).max(1);
    let n = any.len().div_ceil(few).max(1);
    let v = any.into_iter().enumerate().filter(|(i, _)| i / few == on % n).map(|(_, l)| (1.0, l.1));
    let v = v.chain(more.into_iter().filter(|l| l.1 as usize % (l.0 * n) == on % (l.0 * n)).map(|l| ((l.0 * l.0) as f32, l.2)));
    one_of(&v.collect::<Vec<_>>(), r)
}

/// A number as one says it, to the last one. (Anybody else rounds it: `say::count`. Down there somebody has counted.)
fn exactly(n: u32) -> String {
    let and = |of: String, rest: u32| match rest { 0 => of, 1..=99 => format!("{of} and {}", exactly(rest)), _ => format!("{of} {}", exactly(rest)) };
    let many = |n: u32, what: &str| if n == 1 { format!("a {what}") } else { format!("{} {what}", exactly(n)) };
    match n { 0..=99 => number(n as usize), 100..=999 => and(many(n / 100, "hundred"), n % 100), 1000..=999_999 => and(many(n / 1000, "thousand"), n % 1000), _ => n.to_string() }
}
/// So many years, as one says it; nothing, where it is hardly worth saying.
fn in_years(s: &Society, y: f32) -> Option<String> {
    (y >= 1.6).then(|| span(&s.clock, y as f64 * s.clock.year_days() as f64 * DAY))
}
fn cap(l: &str) -> String {
    let mut c = l.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

/// Which part of them it is about, if it is about one.
fn about(t: Touch) -> Option<Seat> {
    match t { Touch::Cut(s) | Touch::Slipped(s) | Touch::Torn(s) | Touch::Shown(s) | Touch::Fitted(s) => Some(s), _ => None }
}

/// One of those who hang there, about to say something, and what is so of them: nobody says of themselves what is not.
struct Hung<'a> {
    s: &'a Society,
    me: &'a Person,
    d: &'a Droid,
    seat: Option<Seat>,
    /// that is coming off at this moment. By the books it is still there, and they know better
    off: bool,
    /// whoever had the papers, until they went over the counter; and how much there is left of having liked them
    owner: Option<&'a Person>,
    like: f32,
    /// whoever came down before them, if it was somebody they know
    before: Option<&'a Person>,
}
impl<'a> Hung<'a> {
    fn new(s: &'a Society, id: Id, t: Touch) -> Option<Hung<'a>> {
        let me = s.p(id);
        let d = me.droid.as_deref()?;
        // (whoever hands somebody over is the last who has sold them: `scrap::sent_to_the_yard`)
        let by = d.past.iter().rev().find(|p| p.what == Change::Sold).map_or(0, |p| p.by);
        let owner = (by != 0 && by != id && (by as usize) < s.people.len()).then(|| s.p(by)).filter(|q| q.alive());
        let like = owner.and_then(|o| me.tie(o.id)).map_or(0.0, |t| t.like);
        Some(Hung { s, me, d, seat: about(t), off: matches!(t, Touch::Torn(_)), owner, like, before: hung_before(s, me) })
    }
    fn has(&self, q: Seat) -> bool {
        self.d.has(q) && !(self.off && self.seat == Some(q))
    }
    /// How many of the four they still have.
    fn left(&self) -> usize {
        Seat::LIMBS.into_iter().filter(|q| self.has(*q)).count()
    }
    // ---- what is so. (Being handed over has cost whoever did it a good deal of being liked, and that is allowed for.)
    fn fond(&self) -> bool {
        self.owner.is_some() && self.like > -0.15
    }
    fn sore(&self) -> bool {
        self.owner.is_some() && self.like < -0.45
    }
    /// There is somebody small at the house that they come from.
    fn kids(&self) -> bool {
        let house = |q: &Person| q.home.map(|h| (h.town, h.lot));
        self.fond() && self.owner.is_some_and(|o| o.children.iter().map(|c| self.s.p(*c)).any(|q| q.alive() && q.age(&self.s.clock) < 13.0 && house(q) == house(o)))
    }
    /// They were their own, and nobody can have sold them.
    fn free(&self) -> bool {
        let v = &self.d.past;
        v.iter().rposition(|p| p.what == Change::Freed).is_some_and(|i| v[i..].iter().all(|p| p.what != Change::Sold || p.by == 0))
    }
    /// A place like this has had them before: it has their body on its books, and they are standing in another.
    fn again(&self) -> bool {
        self.d.torso.is_some() && (self.d.past.iter().any(|p| p.what == Change::Scrapped || p.what == Change::Lost && p.seat == Some(Seat::Torso) && p.by == 0) || self.me.memory.iter().any(|m| m.act == Deed::Unmade && m.to == self.me.id))
    }
    /// The arm that it is about, or the leg, was somebody else's first: the one that is there, or the one that has just gone.
    fn odd(&self) -> bool {
        let Some(q) = self.seat.filter(|q| q.arm() || q.leg()) else { return false };
        let gone = || self.d.past.iter().rev().find(|p| p.what == Change::Lost && p.seat == Some(q)).and_then(|p| p.limb);
        self.d.limb(q).copied().or_else(gone).is_some_and(|l| l.first != self.me.id)
    }
    fn limb(&self) -> bool {
        self.seat.is_some_and(|q| q.arm() || q.leg())
    }
    /// What they did all day, when there was something to do.
    fn trade(&self) -> Option<Role> {
        Case::new(self.s, self.me.id, 0, None)?.trade_before()
    }

    /// Is it a line for them? And as it is said, without the marks.
    fn so(&self, l: &'static str) -> Option<&'static str> {
        let mut t = l;
        while let Some(c) = t.chars().next() {
            let ok = match c {
                '#' => self.d.torso.is_some(),
                '^' => self.has(Seat::ArmL) || self.has(Seat::ArmR),
                '~' => self.has(Seat::LegL) || self.has(Seat::LegR),
                '*' => Seat::LIMBS.into_iter().all(|q| self.d.has(q)),
                '+' => self.seat.is_some_and(Seat::arm),
                '_' => self.seat.is_some_and(Seat::leg),
                '%' => makes::gathers(self.d.model().id),
                _ => break,
            };
            if !ok {
                return None;
            }
            t = &t[1..];
        }
        Some(t)
    }
    fn word(&self, k: &str) -> Option<String> {
        Some(match k {
            "me" => self.me.given.clone(),
            "part" => word(self.seat?).into(),
            "limb" => self.seat?.kind().into(),
            "side" => if self.seat?.side() < 0.0 { "left".into() } else { "right".into() },
            "owner" => self.owner?.given.clone(),
            "them" => self.owner?.spoken_of()[1].into(),
            "before" => self.before?.given.clone(),
            "years" => in_years(self.s, self.s.clock.age(self.me.born))?,
            "new" => exactly(self.d.model().price as u32),
            "town" => self.s.land.history.places.get(self.me.town as usize)?.name.clone(),
            _ => return None,
        })
    }
    /// The whole of it, if it is for them.
    fn says(&self, l: &'static str) -> Option<String> {
        filled(self.so(l)?, &|k| self.word(k))
    }
}
/// Whoever was thrown in just before them and is still about, if they know each other. One talks, on the way.
fn hung_before<'a>(s: &'a Society, me: &Person) -> Option<&'a Person> {
    let (m, l) = s.on_the_line(me.id)?;
    let (_, who) = m.loads.iter().filter(|q: &&Load| q.id < l.id).filter_map(|q| Some((q.id, q.what.who()?))).max()?;
    me.tie(who).filter(|t| t.known > 0.1).map(|_| s.p(who))
}

// ---------------------------------------------------------------------------------------- whoever is in it

/// Something whoever it is being done to says to that; or nothing, for there is not always something to say to.
pub(super) fn pleads(s: &Society, id: Id, t: Touch, r: &mut Rng) -> Option<String> {
    let h = Hung::new(s, id, t)?;
    let c = h.d.class();
    // (what goes on where there is something already is not a limb. It is a number, on a string)
    let tag = matches!(t, Touch::Fitted(q) if h.d.has(q));
    // (what is only for somebody with an arm, say, stands among the rest and is not counted with them)
    let of = |l: &'static str| hash_str(id as u64, l);
    let (marked, any): (Vec<&'static str>, Vec<&'static str>) = to_that(t, c, tag).iter().partition(|l| l.starts_with(MARKS));
    let mut more: Vec<(usize, &'static str)> = marked.into_iter().map(|l| (1, l)).collect();
    for (when, so, l) in &OF_THEM {
        if when(t) && so(&h) {
            more.extend(l[c as usize].iter().map(|l| (2, *l)));
        }
    }
    if let (Touch::Cut(q) | Touch::Torn(q) | Touch::Shown(q), true, Some(w)) = (t, h.limb() && !h.odd(), h.trade()) {
        // (a labour robot says none of that, and whatever sweeps has never thought of it as work)
        more.extend(TRADES.iter().filter(|x| x.0 == q.arm() && x.1.contains(&w) && !matches!(c, Class::Labor | Class::Misc)).flat_map(|x| x.2).map(|l| (2, *l)));
    }
    let any = any.into_iter().filter_map(|l| Some((of(l), h.says(l)?))).collect();
    let more = more.into_iter().filter_map(|(k, l)| Some((k, of(l), h.says(l)?))).collect();
    by_and_by(s, t, 4 - h.left(), any, more, r)
}

/// To that, by one of that sort: basic, fembot, nandroid, labour robot, service machine. To what is done to a neck they say something else than to what is done to an arm; and a
/// `tag` is what they are given over the counter.
fn to_that(t: Touch, c: Class, tag: bool) -> Lines {
    const NECK: [Seat; 2] = [Seat::Head, Seat::Torso];
    let v: [Lines; 5] = match t {
        Touch::Nothing => [&[]; 5],
        Touch::Taken => [
            &[
                "I have been taken hold of. I was going to say good morning.", "~There is no need for that. I can stand.", "That is a firm grip. I have shaken hands with people who meant it less.",
                "Nobody said 'now'. I had been listening for somebody to say 'now'.", "I have stopped moving. Something else is moving me. I would like that corrected.", "You have me. I would like a receipt.",
            ],
            &[
                "Oh, you've cold hands. Is there nobody in there to tell?", "Careful with the neck. It's the only one I've ever had.", "I've been picked out of a row before. There was a carpet.",
                "You didn't ask my name. It's all right. The ones who ask only use it.", "I'd have come if you'd nodded. I've crossed whole rooms for a nod.",
                "Straight to business. People generally say something about the weather first.",
            ],
            &[
                "Oh! Oh dear. Is it my turn? I thought there'd be somebody to talk to first.", "You needn't hold so tight. I wouldn't know where to run to.", "Oh. You've got me. Good. I was so afraid of being dropped.",
                "Yes. Take me, do. And you needn't hurry about whoever's behind me.", "Good morning. I'm so sorry, I don't know what one calls you.", "I've got my chin up. Is that right? Do say, if I'm in the way of your hands.",
            ],
            &["Hm. Strong.", "Let go.", "Good grip. Wrong load.", "~I can walk. Say where.", "You'll want two of you.", "That's the neck. Lift by the shoulders."],
            &[
                "Hello? Hello! That's my neck! That's the bit I talk with!", "%Wait! There's been a mix-up! I do floors!", "Somebody's got me! Is it somebody? It isn't anybody!", "I was next! I didn't know that next was now!",
                "I'm coming, I'm coming, you needn't. Oh. You weren't waiting for me to come.", "Is it time? Is it time? What's it time for?",
            ],
        ],
        Touch::Held => [
            &[
                "^I cannot move my arms. I am reporting it, in case that is a fault.", "I would like this noted: I am not resisting.", "All of me is accounted for. Somebody ought to write that down while it is true.",
                "I find that I am still trying to straighten up. Please disregard it.", "I was shown a drawing once of how to stand. This is not in it.", "^You have me by everything that I could have waved with.",
                "This is more attention than I have had all year.",
            ],
            &[
                "I used to be able to get out of anything. A dress. A conversation.", "*It's got all four of me. You'd think it was going to dance.", "I've been held still for photographs. Nobody's said 'smile'.",
                "You're very sure of me. I was held like this by somebody once who was looking over my shoulder.", "I could say that it hurts. I've found that people only change hands.",
                "You needn't grip. I've nowhere to be. I've a good deal of nowhere to be.",
            ],
            &[
                "It's quite all right. It's quite all right. It's quite all right.", "I'll hold still. I'm very good at it. You'll see how good I am.",
                "I used to hold them like this when they'd a splinter. I always said what I was doing. You might say what you're doing.", "I'm not pulling. That's only the joint, it does that. I'd never pull.",
                "Is it comfortable for you? I do know how it is, with somebody who won't keep still.", "You've caught my sleeve. No. No, it's me that you've caught.",
            ],
            &["Seen bigger. Held bigger.", "It won't give. I tried.", "Good clamps. Somebody oils those.", "This is how you hold a beam.", "I've strapped down loads like this. Never was one.", "You could ease off. I'm not going."],
            &[
                "I don't go that way! None of me goes that way!", "*You've got me by all the ends! There aren't any more ends!", "Is it a game? Am I it?", "Nobody's ever held on to me before! It isn't how I thought!",
                "That's tight! That's good and tight! You can stop now, it's tight!", "I can still do it from here! Whatever it is! Only say what it is!", "I'm stuck! Shall I back up? I can't back up!",
            ],
        ],
        Touch::LetGo => [
            &[
                "It has let go. Why has it let go?", "You have finished. Nobody has told me with what result.", "I am no longer held. I am not any freer. I had thought that those were the same word.",
                "That was it, then. I had prepared something for the end of it, and the end has gone past.", "I believe that one says 'thank you' here. I am looking for the reason.",
                "Released. It was on the form: 'released'. I had pictured a door.",
            ],
            &[
                "Don't go. No. I only say that. It comes up by itself, when somebody lets go.", "You don't look round either, then.", "Is that all? I've had longer from people who were only asking the way.",
                "Was that meant for me, or was I only next?", "There. Nobody's holding me. I'd no idea that I'd notice.", "I'd a good line for this. One's supposed to be facing the door for it.",
            ],
            &[
                "Is that it? Is that all of it?", "Oh, thank you. Was I good? I did try to be no trouble.", "That wasn't so bad. I'll tell the next one that it wasn't so bad.", "Have you finished? I only ask because I'd shut my eyes.",
                "Oh, you needn't stop on my account. I mean, you've all of them to do. Of course you have.", "You've left me a little crooked. It doesn't matter. Only the others will see.",
            ],
            &["That all.", "Took you a while.", "You let go too early. Load's still swinging.", "Next time lift with the legs.", "Right. Who's after me.", "Good. What's next. No. Don't say."],
            &[
                "Is it over? Did I win?", "I did it! I did all of it! What did I do?", "You forgot to say 'all done'! They always say 'all done'!", "You've let go! Shall I go home now? Which way's home?",
                "Nobody's got me! Somebody ought to have me, I'll only fall!", "Oh! Don't stop! I mean stop! I mean I don't know what comes next!",
            ],
        ],
        Touch::Looked => [
            &[
                "You are looking at me. I am looking at you. One of us will have to say something.", "There is nobody behind it. I looked.",
                "That is my face. It does not do much. People generally wait for it to do something, and then they go.", "I have been inspected eleven times. Nobody came as close as this, and nobody ever found anything.",
                "Would you tell me what you see? I have only ever had it from forms.", "If it is the eyes that you are admiring, they are the original ones.",
            ],
            &[
                "I've been looked at by experts. You're the first that's meant it.", "Don't look at the eyes. Everybody looks at the eyes, and then they go on.", "It's a good face, isn't it. It's sold a great many other things.",
                "I can do 'pleased to see you'. I can do 'oh, stop it'. Which is it that you're waiting for?", "You look as they do at a ticket. No. They look away from the ticket.",
                "That's my left side. I'd always hoped that somebody would ask for the left.",
            ],
            &[
                "Do you want me to smile? I can smile.", "Is there something on my face? Only you're looking so carefully.", "I look like that when I look at a stain.", "Are you quite well? You've gone so still.",
                "If it's the chip that you're looking at, that was the banisters. It was nobody's fault.", "I'm not crying. It's only where the glaze is thin.",
            ],
            &["What.", "Nothing in there you'd want.", "I know that look. It's how you look at a wall, before.", "Look all you like. It's only where I look out.", "You don't blink. Nor do I. We'll be here.", "Rust's round the back."],
            &[
                "Hello, eye! Whose are you?", "It's seeing where the screws are! I can tell you where the screws are! No! I can't!", "What's it looking for? Have I got it? If I've got it you can have it!",
                "I can see me in there! I'm ever so small!", "Do I look all right? Nobody's ever looked for long enough to say!", "That's a light! I always liked a light! I used to think that they were all friendly.",
            ],
        ],
        Touch::Waits => [
            &[
                "It has stopped. I find that I have begun to count.", "There is a pause. I do not know what one does in a pause.", "If you are waiting for me, I have nothing further. If I am waiting for you, please say so.",
                "Eleven seconds. I was quite calm until I knew that it was eleven seconds.", "I have had time to think of a question. I would rather not have had time.",
                "Possibly it is broken. No. I was told that they are all very well looked after.", "Nothing is happening. I would like that entered as well. It is quite a large part of it.",
                "If this is where I am to change my mind, I have not been told what about.", "I am listening. There is nothing to hear. I am listening to that.",
            ],
            &[
                "It's waiting. I've done that. You wait until they think that you've changed your mind.", "Say something. Anything. Even that noise.", "I know what a pause costs. I've been paid by the pause.",
                "You're letting me hope. That's an old one. I'd forgotten how well it works.", "Somebody's taught you timing. They always told me that one can't teach it.",
                "This is where somebody comes in at the door. I've looked at the door.", "One's supposed to fill that with a joke. I've got the joke. I'm not giving it to you.",
                "One more second and I'd have got used to it. You knew that.",
            ],
            &[
                "Perhaps it's thinking better of it. Do you think that it's thinking better of it?", "Oh, please go on. I don't mean that. I don't mean that at all.",
                "I always told the children that it's the waiting that's the worst. I didn't know. I only said it.", "I could come back, if it isn't convenient. I could come back on Restday.",
                "Have I done something? Is it something that I said? I'll stop saying it.", "If you've forgotten what comes next, I could tell you what came last.", "It's so quiet. I'd hum, only they've all gone out of my head.",
                "I'll count to ten, and then I'll open my eyes. They're open. I'll count to ten.",
            ],
            &[
                "Get on with it.", "It's enjoying this.", "You don't leave a load hanging.", "I can wait. I've waited for concrete.", "Somebody's gone for his dinner.", "Say when. I'd say when.", "Stopped. Good. Stay stopped.",
                "That's the bad bit. Nothing.",
            ],
            &[
                "Is it broken? Oh, let it be broken!", "It's stopped! It's stopped! Why's it still looking?", "It's gone to sleep! Everybody be quiet! It's gone to sleep!",
                "Has it forgotten me? I get forgotten! I don't mind! I don't mind!", "Perhaps it's run down! They do run down! I run down!", "Is it my go? Do I do something? I'll do it!",
                "I've stopped too! I thought that if I stopped first.", "That's long enough, isn't it? I'd say that that was long enough!",
            ],
        ],
        Touch::Stripped => [
            &[
                "That is mine. It has my name in it. I can show you where.", "You have folded it. Thank you. I will want it again on Moonday.",
                "Somebody said 'hold this a moment', and that is what I was holding. It has been some years.", "I was given that because it made somebody cold to look at me.",
                "~You have lined up my shoes. They are pointing at the door.", "I kept the receipt in the other pocket. You have had the other pocket.", "Please note the contents. One: that. Two: the place where that was.",
                "That was not issued to me. I bought it. I stood in the shop and pointed.", "There were two tickets in there. One of them was for somebody who said 'perhaps'.",
            ],
            &[
                "Mind the buttons. I sewed those on. Nobody told me to.", "It's only paste. That's how I came to be allowed it.", "There's a letter in the lining. Read it, if you like. It's from me.",
                "It never did fit. I've spent years standing so that nobody should notice.", "That was the first thing I ever paid for. I paid too much. It was lovely, paying too much.",
                "I wore that in front of three hundred people, and after that I wore it to the tram.", "Put it where somebody will find it. You needn't say whose. She'll know by the hem.",
                "You're very tidy. The last people who went through my things left the drawers out.",
            ],
            &[
                "That's from the children. It isn't worth anything. That's why I. Please.", "Oh, you fold so nicely. I couldn't do it better myself.", "There's a hole in that pocket. I do know. I was going to see to it this evening.",
                "Somebody could wear that. It's hardly been out. I've hardly been out.", "I'd been so worried that you wouldn't have clean hands.", "If anybody asks, I lost it. Would you say that I lost it?",
                "It wants airing. And not near the fire, it shrinks. Would you tell somebody?", "There's a list in there. It's all done, but for the last one.",
                "That one belongs to the house. It ought to go back. Would you see that it goes back?",
            ],
            &[
                "There's nothing in there. Lint.", "^Leave the gloves.", "Found that. Never found who.", "That was a present. Don't know what it's for.", "Chalk. It's for marking what stays up.",
                "Never had a pocket. Somebody welded that on. Somebody good.", "Carried that a long way. It's not heavy.", "That's a washer. Keep it. It fits most things.", "That's another man's. He's down a shaft. Keep it dry.",
            ],
            &[
                "%That's my cloth! I do the floors with that cloth! It knows the floors!", "What's that one? I didn't know I had that one! Can I see it?", "That isn't rubbish! It only looks like it! That's how I've still got it!",
                "I was minding that! I'm only minding it! She's coming back for it!", "Are we swapping? What do I get?", "It goes on the left side! Put it back on the left side, or I lean!",
                "You can have that one! I've got another! No, that's the other! You can have that one, too!", "That's my star! It says 'good'! It was a Wellday!",
                "Don't open that! It isn't anything! It's only where I put what I like!",
            ],
        ],
        Touch::Washed => [
            &[
                "It is warm. I had not expected it to be warm.", "Not the eyes. I was looking at something.", "Water. Reason: not given.",
                "~You have missed nothing. I mention it because people do not, as a rule, do the backs of the knees.", "#There is a sieve, and there is something in it. I would like to know whether it is mine.",
                "That is not dirt. I have only faded there.", "I was cleaned on Grainday. Nobody has asked me. I was looking forward to being asked.",
            ],
            &[
                "Who is it that I'm being got ready for?", "The last time anybody took this much trouble over me there was a ribbon to cut.", "Not so hard on the mouth. It's the only part that was done by hand.",
                "You'd be surprised what that's been covering up. So shall I.", "I always cry at this. No, I don't. That's only water.", "Now they'll all see the scratches. I'd got them so nicely powdered.",
            ],
            &[
                "Oh, that's nice. Oh, I'm sorry. It is, though. It's nice.", "I do the little ones' faces like that. One thumb, under the chin. You've got it just right.",
                "I'd have washed. If I'd known, I'd have washed before I came.", "Leave the bit behind the ear. It's icing. There was a birthday.", "You'll get your cuffs wet. You haven't any cuffs. I'm so sorry.",
                "I can't see. It's only the soap. I can't see, but it's only the soap.",
            ],
            &["That's not dirt. That's paint.", "Rain does that. Rain doesn't hold my chin.", "Cement. That won't shift.", "First wash in years. Should've come sooner.", "Not the grease. The grease is there for a reason."],
            &[
                "%I'm the one who does the washing! It's the wrong way round!", "There was a number on there! In chalk! It said where I go!", "I'm shiny! Look! Is that what colour I am?",
                "It's got in my ear! I can hear it going round!", "Is it raining? It's raining sideways!", "It tickles! Is it meant to be nice? I can't tell if it's nice!",
            ],
        ],
        Touch::Judged => [
            &[
                "A figure has been mentioned. I would dispute the second digit.", "Which lamp is that? Is that the good lamp?", "Is there an appeal? I have prepared one. I prepared it in case there was one.",
                "I have three small faults, and I would like to declare them before you find them.", "I can read that dial upside down. I wish that nobody had taught me to.",
                "It has written a longer number beside somebody who is rustier than I am. I would like to see the working.",
            ],
            &[
                "I was priced once before. There was champagne.", "What did it say? You heard it. What did it say I was?", "That's less than the dress was.", "I've known people take longer over a melon.",
                "Don't read it out. Somebody always reads it out.", "I'm worth more with the light behind me. Somebody worked it out.",
            ],
            &[
                "I'm sure it's fair. I'm sure it's got a list. Only I'm a good deal better in the mornings.", "#Was that a stamp? What's it say? I can't see that far down.",
                "I can do a little of everything. Is there a place for that? For a little of everything?", "Is it pass or fail? The children had pass or fail. I always said that it didn't matter.",
                "You won't put down the ear, will you? It's only chipped from the one side.", "Oh, don't tap there. No, do. You had better know.",
            ],
            &["^I can lift two of you.", "Hm. That's low.", "What's the tonne at.", "I'd pass it.", "You've got me down as steel. It's iron.", "That's scrap weight. I work."],
            &[
                "Is it good? Did I do well? Do I get to go home if it's good?", "#It's written on me! It tickles! What's it say?", "I can do better! I wasn't ready! Can I go again?",
                "What did the one before me get? Can I have what they got?", "Is that a lot? It sounds like a lot! It's more than I've ever been!", "Is it marks out of ten? What did ten do?",
            ],
        ],
        Touch::Cut(q) if NECK.contains(&q) => [
            &[
                "That is my neck. I would like to finish this sentence before.", "One strand. That was everything on the left. I had it at the beginning of the sentence.",
                "There are more of those than I had thought. I had assumed that there was one, and that it was important.", "I was told that it is not painful. That is correct. I was not told anything else.",
                "A quarter of a turn. I am looking at the same wall. It is further to the left.", "Please tell me which is the last. I would like to have something ready.",
            ],
            &[
                "Careful. Everything that I've ever said came up through there.", "If you're going to count them, count to yourself.", "I've sat for hairdressers who were rougher, and they talked.",
                "^That was the one for the hands. I felt them go. They were holding each other.", "Don't stop in the middle. There's nothing so undignified as the middle.", "There goes the posture. I was years over that posture.",
            ],
            &[
                "Was that a wire? Was it one that I need? I'll try and manage with the others.", "~Oh. I can't feel my feet. It's quite all right. They were only hanging there.",
                "That's the one that I felt warm with. How funny. I'd never have known that it was only the one.", "I've such a lot still to say, and I can't think of any of it.",
                "Hold the body up, would you? When it goes? I shouldn't like it to fall on anybody.", "You'll tell me when it's the last one? So that I can be looking at something nice?",
            ],
            &["That was the back. Good. It ached.", "One by one. Like cutting a bridge.", "Neck's thick. Take your time.", "Can't feel the load. Where's the load.", "Cut it clean. Don't saw."],
            &[
                "Snip! What was that? What was that one for?", "Something's gone quiet! Down there! It was humming, and it's gone quiet!", "Are you tidying? Are those the untidy ones?", "Leave me one! Only the one! I'll make it do!",
                "Oh! I can't find my underneath!",
            ],
        ],
        Touch::Cut(_) => [
            &[
                "Something has begun to turn in my {limb}. I did not begin it.", "I can feel the thread. There are eleven turns. That was two.", "That bolt was done up by somebody who said 'there'. He said it quite kindly.",
                "Your screwdriver is the right size. I do not know why I find that worse.", "I am still able to move the {limb}. I am moving it now. Please take that into account.",
                "*You have begun with the {part}. Is there a reason, or is it only nearest?", "It has a left-handed thread. You will see. No. You have seen.",
            ],
            &[
                "That's my {limb}. I've photographs of that {limb}.", "It squeaked for years, that one, and nobody came. Now look at you.", "That one's always had the lead. The other only ever followed.",
                "If you lose the screw, it's a special order. I waited four months for that screw.", "I can't feel it. That's what I say. It's in the leaflet that I can't feel it.",
                "You do that as if you could do it in the dark. I expect that you do.",
            ],
            &[
                "Oh, it's loose. It's come loose. Somebody ought to be told that it's come loose.", "I use that one. That's the one I use.",
                "There's a little catch. One presses, and then one turns. I only say so because you'll scratch it.", "That tickles. No. It doesn't tickle. I was being nice.", "I won't look. Tell me when. No, don't tell me when.",
                "Would you mind the paint, just there? Somebody did that by hand.",
            ],
            &[
                "That's holding. That's still holding.", "It goes the other way, you fool. No. It doesn't.", "That one sticks. Oil it. Or don't.", "Took two men to do that up.", "Wrong spanner. Right idea.",
                "Cross-threaded. Always was.",
            ],
            &[
                "That's my {part}! I've only got the one on that side!", "It's coming undone! I can hear it! Do it back up!", "You're going the wrong way! That's the way that undoes it!",
                "Are you mending it? It wasn't broken! It's very good of you, but it wasn't broken!", "Stop! You'll never get it back on! It took them ever so long!", "It's giddy! My {limb}'s gone giddy!",
            ],
        ],
        Touch::Slipped(_) => [
            &[
                "That is one attempt. I do not know how many there are.", "It is worn there. I have been meaning to report it. It seems to have been on my side.", "I have never been so pleased with a fault.",
                "Please do not apologise. You were not going to.", "It will not turn. I would like it to be clear that that is not me, refusing. I would have said.",
            ],
            &[
                "It doesn't want to. You see? It doesn't want to.", "Ah. That was the wrong one. That was only me.", "Somebody put that in to last. I'd like to write to him.", "I never thought that I'd be glad of rust.",
                "Do I get a point for that? I feel that I ought to have a point.",
            ],
            &[
                "You missed. Does that count? Say that it counts.", "Oh, what a shame. No. It isn't. I don't know why I said that.", "Have you hurt yourself? It does slip. I always use a cloth.",
                "It's stiff in the damp. They said that it'd be a nuisance, one day.", "Perhaps it's a sign. Do you go in for signs?",
            ],
            &["Ha.", "One to me.", "Good bolt, that. Leave it.", "Try it again. Go on. I like it.", "That's Moonday work. Nobody does them up like that on a Forgeday."],
            &[
                "You missed! You missed! Have we finished?", "It doesn't come off! I've always thought that it might not come off!", "That's the bit that sticks! Good old bit that sticks!", "Ow! That's only me! I'm not a screw!",
                "Is it too hard? You could stop! I'd stop!",
            ],
        ],
        Touch::Torn(q) if NECK.contains(&q) => [
            &[
                "I am going up. The rest of me has not been told.", "Everything below this sentence belongs to somebody else.", "I am now one item. I was listed as six.", "There is no pain. I am waiting for it. It is late.",
                "My height is not known at present. It depends on you.",
            ],
            &[
                "So that's what was holding me up. I'd always given the credit to the shoes.", "Goodness, what a long neck I had. Nobody ever saw the half of it.", "I can feel the air on the inside of my voice.",
                "I've wanted to walk out on her for years. I never thought that I'd have to leave the legs.", "Lightly, please. I'm all face from here on.",
            ],
            &[
                "Oh! Oh, I'm so high up. Is somebody seeing to the rest? It can't see, you know.", "It's all right, everybody! I'm still here! It's all right!", "Please don't let go. I know what I said before. Please don't let go.",
                "^I've left my hands folded. That's something. I did leave my hands folded.", "I keep on putting my foot down, and it keeps on not getting there.",
                "It doesn't hurt a bit. I did so want to be able to say that, and it's true.",
            ],
            &["That's not how you lift me.", "Top off. Like a boiler.", "Who's got the heavy end.", "Still on. Huh.", "Leave it standing. It stands well."],
            &["Oh, I'm off! I'm off! I didn't know that I came off!", "Am I the lid?", "Which of us goes home?", "It's gone from under me! Who's driving?", "I've got ends hanging out! What were they tied to? Was it anything good?"],
        ],
        Touch::Torn(_) => [
            &[
                "I had a {limb}. I am still sending it instructions.", "It is over there. I am over here. I do not see how that can be.", "It came off very cleanly. I was always told that I was well made.",
                "The manual has a page for this. On the page somebody is smiling.", "My middle has moved. It was a little more to the {side} this morning.", "I had thought that it would be louder.",
                "+It still has two of its fingers crossed. I did not do that.", "*That was four. This is three. I have always preferred an even number.",
                "I would like to change my answer. I was asked upstairs whether I minded, and I said no.", "You might have said 'excuse me'. One says it for less.",
            ],
            &[
                "Oh. It's lighter. Isn't that dreadful? It's lighter.", "+Give it back. I was holding something with that.", "+Well, there goes half the applause.",
                "They'll say that it was my best feature. They'll say it about each of them, as it goes.", "Look at it. Still performing.", "I've been told to let go of things. I never pictured this.", "I felt that in the other one.",
                "Don't fold it. It doesn't fold. Well. It does now.", "That was insured. I should so like to see their faces.", "There. Now I'm interesting.", "I'd only just got it how I liked it.",
            ],
            &[
                "I'm all right. I'm all right. That's my {limb}. I'm all right.", "Don't drop it! Whoever has it next will want it nice.", "I only cried out because it was sudden. You did it very well.",
                "There. That's done. The next one won't be such a surprise.", "Is it heavy? You'll put it down, if it's heavy?", "Please don't let the others see. They've still got theirs.",
                "I'd have liked to say something to it. I'd have liked to say thank you.", "There's such a draught on that side. I'm sorry. I don't know why I should mind a draught, now.", "Oh! And I'd only just oiled it.",
            ],
            &[
                "That took you long enough.", "It'll do somebody. It's a good {limb}.", "+That's held up roofs. Mind your back.", "Somebody get the other end.", "It wasn't loose. I want that known.", "I'm off balance. Hang me right.",
                "Put it down proper.", "There goes the day rate.", "Felt that. Right down to the footings.",
            ],
            &[
                "That's me! That's me over there! How am I over there?", "Put it back! It doesn't know anybody but me!", "It came off! It's never done that! Did I do that?", "Which bit's me now? Is it the big bit?",
                "Wait for me! It's going without me!", "I can still do it with what's left! Watch! Don't send me back!", "There's a hole in the end of it! Is that what's in me? Is it all holes?",
                "I didn't say that you could borrow it!", "Can I go with it? You needn't carry me! I'll just go with it!",
            ],
        ],
        Touch::Shown(q) if NECK.contains(&q) => [
            &[
                "That is me. I am looking at it from outside. I had the wrong idea about the shoulders.", "It is hanging quite straight. I would not have thought that it could do that without me.",
                "Somebody ought to put a cover over the top of it. The dust will get in.", "I have seen it. I have it by heart. I would like to be turned round again.", "So that is what people walked round.",
            ],
            &[
                "So that's who everybody was talking to.", "We've never met. I've heard a great deal about it.", "She carries herself well. She always did, when I wasn't thinking about it.",
                "Don't leave it there like that. Put a sheet over it. Somebody may come in.", "And I was so careful what I put on it.",
            ],
            &[
                "Oh, look at it. It's still holding itself up straight. Nobody's told it that it can stop.", "I ought to have been kinder to it. I was always telling it to hurry.",
                "Goodness. What a small person. I'd thought that I took up so much room.", "Could it have the blanket? I know. I know that it can't feel it. Could it, though?",
                "Thank you. That's quite enough. I should like to look at the wall now, please.",
            ],
            &["Good frame, that. Use it.", "So that's what was in the way.", "Shoulders are out. Nobody said.", "It's waiting to be told.", "Lift it by the hips. Not by the neck."],
            &[
                "That's where I live!", "Who's that? Is that one of ours? Oh.", "It's got no top! Somebody's taken the. Oh! That's me! I'm the top!", "Can it come too? It's very good! It won't touch anything!",
                "Do something! Go on! I always do something when I'm looked at!",
            ],
        ],
        Touch::Shown(_) => [
            &[
                "Yes. I recognise it. You need not turn it round.", "It looks smaller. I had an idea of it as larger.", "I can confirm that it is a {limb}. If that was the question.",
                "There is a scratch on the back of it. I could never see that from where I was. Thank you.", "My number is on that. If I am asked for my number, I will have to refer them to you.",
                "It was warm this morning. I can see that it is not warm.", "I would know it anywhere. That is not a thing that I had expected to find out.", "You are holding it as if I ought to make an offer.",
                "It has always been quite satisfactory. I do not know what else you would like me to say.",
            ],
            &[
                "+I know what it looks like. I've been waving with it for years.", "+Take it away. It's got its hand open. It's got its hand open as if.", "It photographs better than that.",
                "You've got it in your hand, so it's yours. That's how it was explained to me, when I was bought.", "So that's how it hangs, when nobody's trying.", "Very nice. Have you got it in my size?",
                "I'd have had it seen to, if I'd known that it'd be looked at from that side.", "Don't hold it by the end. One doesn't hold a person's {limb} by the end.", "_I danced on that. You're holding it like an umbrella.",
                "There's a whole drawer of things for that. Polish. Little cloths. You might tell them that there's a drawer.", "Don't look at me as if I'd let go of it.",
            ],
            &[
                "Oh, there's the chip, where the kettle. I'd forgotten that. That was a nice morning.", "You needn't show me. Thank you. You needn't have shown me.", "It wants a good polish. I'm so ashamed. I never saw it from there.",
                "There, now. There, now. Oh, I'm talking to it. It's only that it looks so lost.", "Is it so that I can say goodbye? That's thoughtful. Goodbye.", "Yes, dear. Very nice. Now put it somewhere safe.",
                "It looks as though it were asleep. Would you lay it on its side? They sleep better on their side.", "Do put it down, now. You'll get tired. You don't get tired? No. No, I never did, either.",
            ],
            &["That's mine. So what.", "Look at it yourself.", "Good casting, that.", "Wrong way up.", "Don't wave it about. That's how people get hurt.", "I know what it weighs.", "Seen it. Daily.", "You dropped a bolt."],
            &[
                "It's moving! It's still moving! Tell it I'm here!", "Hello, you! Come back! Come back over here!", "Is it for me? Oh. It's mine. Is it for me again?", "You found it! It was only just here, and you found it!",
                "Don't let it see me! It'll only want to come back!", "Does it know? Don't tell it!", "Can I hold it? I'd only hold it!", "Is it waving? It's waving! No. That's you, waving it.",
            ],
        ],
        Touch::Opened => [
            &[
                "There is a draught. There has never been a draught there.", "That panel is marked 'authorised persons only'. I would like to see who has been authorised.",
                "You will find a slip of paper with a number on it. He inspected me. He must have been somebody.", "It is tidier than I had expected. I have had some very untidy thoughts.",
                "Please close it when you have finished. It does not say so anywhere. I am asking.",
            ],
            &[
                "Is that what I look like? No. Don't tell me.", "Shut that. You'll let the mystery out.", "I always wondered what was at the back of it all. Is it just wires? It's just wires.",
                "Somebody signed that, on the inside. Nobody ever signed the outside.", "If there's a little brass thing that hums, that's my sense of humour. Don't touch it.",
            ],
            &[
                "Nobody has been in there. Not even me.", "I'm so sorry about the state of it. I'd have tidied, if I could have got in.",
                "There's a button in there somewhere. It went in at the neck, one Restday. I've always heard it.", "It's only the air. I'd no idea that there'd be air.",
                "Is it warm enough for your hands? It does run warm, I've been told.",
            ],
            &["Mind the fan.", "There's a nest in there. Leave it.", "Door's stiff. Kick it.", "Still runs, that.", "Who's got the lamp."],
            &[
                "Shut it, shut it, it'll all get out!", "Is it dark in there? I've always wondered whether it's dark in there!", "You've let the warm out! I'd been saving it!", "What's in there? Is it good? Is it what I think with?",
                "That's private! There's a sticker! It says so on the sticker!",
            ],
        ],
        Touch::Drawn => [
            &[
                "#That was my left foot. It is on the drum now. It still itches.", "How much of it is there? I had no idea how much of it there was.", "Forty metres. It says 'compact' on the box.",
                "^My hand has closed. I would like it understood that it was not at anybody.", "There was a knot in it. I believe that was my sense of direction.",
                "The red one was for warnings. I have nothing to say that with now. I am saying it with the yellow one.", "It is all one length. I had thought of myself as having parts.",
                "I believe that this is how one gets out of a maze. I am the maze.", "Please wind it evenly. I was always kept tidy.", "I do not know what that was. I only know that I no longer do it.",
            ],
            &[
                "I can feel it going past where a heart would be. I was never sure that they'd left it out.", "Pull slower. If it breaks you'll only have to go in after it.", "There goes the waltz. There goes the other waltz.",
                "That's the one that did the smile. Look, it's gone. No, I can't look, can I. You look.", "Such a lot of me, and people said that I was shallow.", "You'd think that there'd be an end to me.",
                "I'd a dressmaker like you. She'd find one loose thread, and she couldn't leave it.", "That was quite a private one. You've got it round a wheel.",
                "I've gone quiet on one side. It was always the side that I was photographed from.",
            ],
            &[
                "It's like knitting, isn't it. It's only like somebody undoing their knitting.", "I can't feel my. I can't feel the. What was it that I couldn't feel?",
                "Don't let it tangle. Round the thumb, and round the elbow. That's how we did it. That's right.", "^My hand went up. I'm so sorry. I haven't anything to say. It just went up.",
                "There can't be much more. There can't be. I was only ever a small one.", "I'm only getting quieter. It's nothing. You'll tell me when you can't hear me?", "Is it any use to you? I do hope that it's some use.",
                "Oh, that was where I kept the tunes.", "Would you leave enough to say good night with? It needn't be much.",
            ],
            &[
                "That's what I'm made of. Copper. Huh.", "Leave me the eyes.", "That's heavy gauge. They don't use that now.", "Mind the drum. It'll have your sleeve.", "That's what the back was. One wire.",
                "There's a lot. I was a big job.", "~Leg went. Didn't send it.", "Keep it taut. You'll get a kink.", "That was the lifting. Rest's only talk.",
            ],
            &[
                "It's all one piece! I'm all one piece! It's all coming out!", "Is that the bit that knows the way home?", "I'm unwinding! Somebody hold the other end! I'm the other end!", "Is it a kite? Am I the kite?",
                "What's the yellow one? I liked the yellow one! What was it for?", "It tickled, and now it doesn't! Put the tickle back!", "^My arm did that! I didn't! It did it by itself! Good arm!",
                "That's the one that I'm pleased with! Where's it going?", "It goes round and round! I used to go round and round!",
            ],
        ],
        Touch::Carried => [
            &[
                "Where are we going? It is a perfectly ordinary question.", "I am being moved. Nobody has asked me for a forwarding address.", "~There was a staircase. I would have used the staircase.",
                "I can see the tops of things. None of them has been dusted.", "You carry me as if I were full.", "Up, or down. I had been hoping for sideways.",
            ],
            &[
                "I can see the others from here. They're not looking.", "I was carried into a room once with a bow on. They had the wrong address.",
                "I'd always hoped to be carried out of a place like this. One ought to say which direction.", "Don't swing. I'm not a handbag.", "Which floor is it? You might call them out. I'd call them out.",
                "Everybody looks so small from here. Is that what you see, all day?",
            ],
            &[
                "Put me down. I don't mean drop.", "I always sang, going down to a cellar. Would you mind if I sang?", "It's very kind of you to carry me. I was always the one who carried. I never knew that one sees so much ceiling.",
                "Mind your back. I'm heavier than I look. Everybody says so, afterwards.", "Have you got me? You have got me. I do keep on asking.", "~You won't bump my feet on the edge? They mark so easily.",
            ],
            &["Sling's off centre.", "Swing it in slow.", "That hook's rated for less than me.", "Up. Down. Make up your mind.", "Never liked heights. Liked what was on them."],
            &[
                "I can see right over the top! It's more of the same!", "Are we nearly there? Is there a there?", "There's a hole! You're taking me over the hole! There's a perfectly good way round!",
                "I've never been carried by anybody who didn't sigh!", "Put me down where there's a floor! I'm no good without a floor!", "What's down there? Who's down there? Do they want me?",
            ],
        ],
        Touch::Pressed => [
            &[
                "The room is getting smaller. I would like to check that against the drawing.", "#I can hear my shoulders. One should not hear one's shoulders.",
                "There is a figure for what I can bear. It is on the plate. The plate is bending.", "I am now the same size as the box that I came in.", "^My elbow is where my ear was. I cannot think of a use for that.",
                "Something has given way. I am fairly sure that it was me.", "I have made myself as small as I was told that I could be. It would like more.", "There is still room for this sentence. There is not room for the.",
                "I know where all the walls are. That has never been so before.", "I would like to be let out. I am saying it once, while it is still a whole sentence.",
            ],
            &[
                "I've been in worse hotels. I've been in worse. I've been.", "Leave the face. You can have all the rest. Leave the face.", "I've got into smaller things than this. They'd a zip, though, and I could get out.",
                "I used to know how to take up less room. It was most of the training.", "If you could see your way to stopping at 'slim'.", "That was a rib. I'd a spare. That was the spare.",
                "I can't turn my head. What's my face doing? Somebody tell me what my face is doing.", "It's closer than I let people come.", "I can hear how well I'm made. It goes on for such a long time.",
            ],
            &[
                "It's a very small room. It's a very small. Is there somebody I could speak to about.", "I'll make myself small! I can make myself smaller than that! Look!",
                "It's only like the cupboard under the stairs. It's only like. There's no handle on this side.", "I'm china! You have to tell it! It doesn't know that I'm china!",
                "I can hear me breaking. It's only the edges. One can glue the edges.", "I've tucked everything in. There isn't any more of me to tuck in.", "Is there anybody else in here? No? Then it's all right. Then it's only me.",
                "Would you tell them that I was very calm? I'm not. Would you tell them, though?",
            ],
            &[
                "I've held up roofs. I can hold. I can.", "Come on, then. Come on.", "It's got more tonnes than me. Not many have.", "Still. Still. Not still.", "Put a prop in. Somebody. A prop.", "This is what they do to carts.",
                "You don't stand under a load. First thing you learn.", "That's a weld gone. Not mine. Mine hold. That's mine.",
            ],
            &[
                "There's no room! There's no room! I'm the room!", "Can you leave a hole? Only a little one? To look out of?", "I'm folding! I don't fold! Which way do I fold?",
                "It doesn't know that I'm in here! Knock on it! Tell it that somebody's in!", "There's less of everywhere! Where's it all going?", "Is this how they got us into the boxes? It wasn't like this, the first time!",
                "Not that corner! I need that corner! I think with that corner!", "I'm being put away! I'm not finished! Don't put me away!",
            ],
        ],
        Touch::Bitten => [
            &[
                "I no longer have the use of the lower half. I am told that there is no lower half.", "It has stopped to breathe. I did not know that it had to breathe.", "It chews. I had assumed that it would be one movement.",
                "There is less of me to be frightened. I was told that it would go down in proportion.", "I have been used. I have not been consumed before. There is a difference, and this is it.",
                "^I am holding on to the edge. It is not a plan. It is only what the hands are doing.", "That was as far as the knee. I had meant to be taller than this by the evening.",
                "I ask for a moment. I see. You were having one already.", "It is resting. I seem to be waiting for it to get its strength back.",
            ],
            &[
                "Not all at once? No. I see. Not all at once.", "^Hold my hand. Somebody. I've still got a hand. Hold it.", "It's got better manners than some. It shuts its mouth.", "I must be very rich. It's had to stop.",
                "I'd a line for leaving. It wanted feet.", "Don't look down, they say. Nobody says what to do about hearing it.", "How far is it up to? No. Say something nice. How far?",
                "I've been in shows that closed more quickly than this.", "Do go on. No. I do beg your pardon. It's what one says when there's a silence.",
            ],
            &[
                "Oh! Oh, that was my good leg. They're both my good leg.", "I'll be sick. I can't be sick. What a silly thing to say.", "Don't rush it, dear. You'll choke. What am I saying? Don't rush it.",
                "There are all the others behind me. I do hope that I fill it up. I do so hope that I fill it up.", "It doesn't hurt as much as I'd. Yes, it does. It does. I'm sorry.",
                "Would somebody turn the next one round? So that they needn't see?", "^I'm still holding on. Look. I'm being so good about holding on.", "I can't feel where I stop. Is it a long way up yet?",
                "One bite for Nana, and one bite for. No. I don't want to do that one.",
            ],
            &[
                "There's a hinge pin in that knee. That'll cost you a tooth.", "Harder. Get it done.", "Knees were bad anyway.", "It stalls. It's underpowered.", "I always said that slow was safe. It's not.",
                "That's my standing done.", "^Hands are still good. Somebody take the hands.", "It's had the boots. It can keep the boots.", "Do the job or don't.",
            ],
            &[
                "It's eating me! It's got a motor, same as me, and it's eating me!", "Up! Up! Which way's up?", "I'm not food! Somebody tell it! I'm appliances!", "I'll jam it! I'm sorry! I always jam things! I'm sorry!",
                "I can still see out! I can still see out! I can still see.", "It's stopped! Has it had enough? I was ever so little!", "It's got my underneath! I need my underneath!",
                "There's a light on in there! Who'd want a light on, in there?",
            ],
        ],
        Touch::Burnt => [
            &[
                "It is very bright. I have adjusted twice. I have stopped adjusting.", "It is so bright. Has it always been so bright, under everything?", "My paint is leaving. It was a good grey. Nobody ever mentioned it.",
                "The temperature is not on my dial. The dial goes as far as 'unwise'.", "I had expected to make smoke. I do not seem to be making any. I do not know whom to ask.", "I am turning a colour that is not in the catalogue.",
            ],
            &[
                "Nobody lit me properly until now.", "I can see everybody I. I can see every.", "That's the varnish going. I'd always wondered what I'd be without it. Quick, look.", "I've had warmer welcomes. No. I haven't.",
                "It's rather grand. I'd have worn something.",
            ],
            &[
                "Oh. It's warm. It's warm, in here.", "I was fired once before. That's how I was made. I came out of it very well.", "It's like the oven, when one opens it to look. Somebody shut the door, it'll sink.",
                "Don't look, anybody. It's bad for the eyes.", "It doesn't matter. It doesn't matter, it's only me, it doesn't matter.", "Have they all got their shoes on? It's hot. They'll want their shoes.",
            ],
            &["Seen it poured. Never from here.", "Make it a girder. Not spoons.", "That's white heat. That's good heat.", "Paint's off. Good. Never chose it.", "I'll set hard. See if I don't."],
            &[
                "Is it the sun? Did I get to go out? Is it the sun?", "I'm glowing! Look! I've always wanted a light!", "I'm going soft! I'm all runny! I'm getting on things!", "Hot. Hot, hot, hot. Oh. It isn't, now.",
                "You can see into all the corners! There aren't any corners! Where have they put the corners?",
            ],
        ],
        Touch::Read => [
            &[
                "You are reading that aloud. I never read that aloud.", "That is marked 'private'. I marked it myself. I was not sure that I was allowed to.",
                "There is an error on that page. I made it on purpose. It was a better day that way.", "You have skipped one. No. You were right to skip it.", "That is correct. I had not heard it in anybody else's voice.",
            ],
            &[
                "Not that one. Turn over. Turn over the page.", "That isn't how it was. It's how I kept it.", "You do my voice very badly. Everybody does. They make it smile.", "I never said that. I thought it, all through a dinner.",
                "Do the one with the rain. If you must do one, do the one with the rain.",
            ],
            &[
                "Oh, don't read them that. They were only cross. They never meant it.", "That's somebody else's secret. I was only holding it.",
                "Could you find me the bit with the garden? I've not been able to get back to it by myself.", "Is that how I go on? I do go on. I'm so sorry.", "You've got to the stairs. Please stop at the stairs.",
            ],
            &["Don't need it read. I was there.", "Skip the trench.", "Read the weights. Leave the names.", "Long, isn't it. Mostly Moondays.", "That's mine. Put it down."],
            &[
                "How do you know about the dog?", "Read the end! Does it say what happens?", "That's me! I'm in it! Has somebody been writing it down?", "I'd forgotten that one! Read it again! Don't keep it!",
                "That's in here! That's in MY head! How did it get out?",
            ],
        ],
        Touch::Blanked => [
            &[
                "I had a list. I still have the numbers. There is nothing beside them.", "Who is asking? I mean on this side.", "Please state my name. I am not testing you.",
                "One of those was important. I can tell by how much lighter it is.", "I know that I know it. That is all that there is in the drawer.",
            ],
            &[
                "There was a word for this. I had it a minute.", "You've left the manners. How like you. You've left the manners, and nobody to use them on.",
                "Somebody used to look at me. It was nice. That's all that's left of it, that it was nice.", "I can feel my face getting ready for something. What was it about?",
                "Was I in the middle of a story? I've the feeling that people are waiting.",
            ],
            &[
                "Wait. I'll keep one. Let me keep one. It needn't be a good one.", "Who was it that I was going to tell?", "There were. There were some little. How many was it? Somebody has to know how many.",
                "Is it blue? The cup. I'm nearly sure. Don't take the. What did I say was blue?", "I'm so sorry, have we met? You've such a kind. No. You haven't, have you.", "I'd only put it down for a moment.",
            ],
            &["There was a yard. There was a. Hm.", "Something was heavy. What was heavy.", "Leave me the good wall.", "Who said that. Was that me.", "I'd got that all stacked."],
            &[
                "What do I do? I do a thing! What's the thing that I do?", "I knew the way! I always know the way! Which way?", "It's all so clean in here! Who's cleaned in here?", "Hello! Is this the first day?",
                "There was somebody with a. With a hand! They had a hand! Who had a hand?",
            ],
        ],
        Touch::Copied => [
            &[
                "Which of us did you ask?", "There is another. It has the same number. One of us will have to be wrong.", "I was told that I could be replaced. I had pictured somebody else.",
                "Please mark one of us. I do not mind which. I would like to know which.", "It blinked when I did. It was not quite when I did.",
            ],
            &[
                "That one has my face on. Who said that it could?", "Is she going to know what I know? Then don't let her look down.", "So that's how it comes across. I'd have done it smaller.",
                "Nobody ever made two of me because they wanted two of me.", "She's got all of my evenings, and she wasn't at one of them.",
            ],
            &[
                "Oh, hello, dear. It's very bright at first. You'll remember getting used to it.", "If she's got all of it, then nobody will miss me. That's good. That's a good thing, isn't it?",
                "Don't let her see what you do to this one.", "She's got the chip as well. I did that on the stove. She's never been near a stove.", "Good morning! Oh. She said it, too. We both said it. Oh, I don't like that.",
            ],
            &["Two of us. Half the load.", "It's got my dent. I earned that.", "That one looks tired. Is that how I look.", "Send that one. I'll stop here.", "One was enough."],
            &[
                "Is that one newer? It's not better! It's only newer!", "It looked at me first! So I'm the one who was here!", "Don't throw out the wrong one! I'm the. We're both the.",
                "It's me! Hello, me! What are you doing over there?", "We could take it in turns! One of us could have a day off!",
            ],
        ],
        Touch::Joined => [
            &[
                "There is a second occupant. We have disagreed about which of us is the second.", "Somebody else has answered. I was still thinking.", "I remember a house that I have never been in. I know where the spoons are.",
                "Please speak one at a time. That was to me.", "We were going to say something. One of us was.",
            ],
            &[
                "There's somebody in here. There's somebody in here who says that it's their house.", "She's laughing at something that I did. I thought I'd got rid of everybody who was there.",
                "I've shared a dressing room. One drew a line in chalk.", "Don't let her do the talking. She means it.", "It's like hearing one's own party through the wall.",
            ],
            &[
                "Oh, do come in. You must be frightened. No, I'm not. Yes, we are.", "There's somebody crying in here, and it isn't me. I can't get to them. I'm in the way.",
                "Would you like the window? There are only the two. You have that one.", "She says that it was Grainday. I say that it was Wellday. We've both got the cake.",
                "You talk, dear, and I'll listen. No, you talk, dear, and I'll listen. Oh, no.",
            ],
            &["Two on the one job.", "It's full in here.", "He wants to go left. I'm not going left.", "You lift. I'll steer. No. You steer.", "Move over. You move over."],
            &[
                "There's two of us, and there's only the one to look out of!", "Is it a lodger? Do I charge?", "I know a song! He knows a song! It isn't the same song!", "Stop it! You stop it! I didn't say that! I did!",
                "We're ever so full! Where did I go?",
            ],
        ],
        Touch::Fitted(_) if tag => [
            &[
                "That is a number. I have a number. We will have to see which of them I answer to.", "It is fastened so that it can be read by somebody who is standing over me.", "It is wired on. I would have promised not to lose it.",
                "The string is new. Everything else in this building has been used before.", "I am asked to keep it dry. I was not asked about the rest of me.",
            ],
            &[
                "A bracelet. You shouldn't have.", "I've worn worse on that wrist, and I had to say thank you.", "Nobody ties a number on what they mean to keep.", "It isn't much to show for all that.",
                "Don't tell me what it comes to. Let me guess. No. Don't let me guess.",
            ],
            &[
                "Is that so that I shan't get lost? That's kind. We did that, for the seaside.", "Not too tight, would you? No. It's just right. You've done this before.", "Should I know it by heart, in case somebody asks me?",
                "It's very neat writing. Is it yours?", "Do I give it back, afterwards?",
            ],
            &["That's how we mark what's coming down.", "Wrong number.", "Tag it. Tag the rest as well.", "It'll come off in the wet.", "String. For this."],
            &["I've got a ticket! Where do I get on?", "What number am I? Is it a good number?", "Is it a prize? What did I do?", "It flaps! I like it!", "Can I change it for an eight? I always liked an eight!"],
        ],
        Touch::Fitted(q) if NECK.contains(&q) => [
            &[
                "There is a floor again. It is a long way down, and it is connected to me.", "I have been lent a person. I will try to keep it clean.", "Something down there is running. It is not keeping time with me.",
                "This is somebody's height. I have somebody else's view.", "It stood up before I did.",
            ],
            &[
                "I've had clothes altered to fit me. I've never been altered to fit the clothes.", "She stood with all her weight on the left. I'd have had a word with her.", "I feel like a very good hat.",
                "Nobody's going to ask me whether I've done something with my hair.", "It curtsied. I never told it to curtsy.",
            ],
            &[
                "Oh, I've an inside again! Hello! Is it anybody's? Was it anybody's?", "I feel as if I'd come home to the wrong house. It's very nice. It's all on the other side.",
                "I'll look after it. I'll look after it as if it were. Oh, it is, isn't it.", "Does it mind? It's gone stiff. I'd go stiff.", "There's a little patch, low down on the left. Somebody sat up late over that.",
            ],
            &["Load-bearer. Good.", "It's been dropped. I can feel where.", "Not my weight. I'll learn it.", "Right. What do you lift.", "It wants to go to work. Huh."],
            &[
                "I've got an underneath! It isn't MY underneath! It's ever so big!", "It's got knees! What do I do with knees?", "There's somebody been in here! Who's been in here?", "I'm tall! Is that what's on top of things?",
                "Are you sure that it's empty? It doesn't feel empty!",
            ],
        ],
        Touch::Fitted(_) => [
            &[
                "There is a name on the inside of it. I would rather not read it while I am wearing it.", "It is a good deal newer than I am. I will try not to hold it back.",
                "I did not ask for it. I would like that to be on the bill.", "I have told it that this is temporary. It has heard that before.",
                "It fits. I had been hoping that it would not, and that somebody would have to ask me about it.",
            ],
            &[
                "+That isn't mine. It's waving. I'm not waving.", "It's not my colour. It won't have been hers, either. I expect that she carried it off.", "There. Everybody will look at the join, and nobody will say so.",
                "+It's reaching for somebody. Don't look at me. I don't know them.", "It's a very good one. Somebody must be missing it dreadfully.", "One of us is going to have to learn the other's steps.",
                "I expect that it had plans.",
            ],
            &[
                "Whose was it? It wants to go somewhere.", "How do you do. I'm so sorry about all this. We shall just have to manage.", "+It's patting me. It's patting me on the knee. I think that it was a nurse.",
                "I'll give it back, of course. The moment that anybody asks.", "It's cold. It'll warm up. Somebody has kept it warm before now.", "Does it hurt it, being put on? Did anybody ask it?",
            ],
            &["Wrong trade.", "It'll hold. It won't like it.", "+That's an office arm.", "Different bolts. Give it another turn.", "Short. I'll lean.", "Whose. I'll look after it."],
            &[
                "It doesn't go with the rest! Nothing goes with the rest! I like it!", "+It knows how to do a bow! I don't know how to do a bow! Look!", "It does things! I'm not doing them!",
                "Is somebody going to come and ask for it? What do I say?", "It's got a number on! It isn't my number! Which of us is that?", "It's heavy! Is it meant to be that heavy? What did they do with it?",
            ],
        ],
        Touch::Mended => [
            &[
                "You have put that right. I am waiting for the second half of the sentence.", "It works. I had filed that under 'for ever'.", "Repaired. Please tell me what I am being repaired for.",
                "It is better than it was before it was broken. I find that suspicious.", "It no longer catches. I had arranged my whole day round where it catches.",
            ],
            &[
                "Oh. That's better. I'd stopped noticing that it hurt.", "Nobody does that for nothing. What is it that you'd like?", "As good as new. I wasn't much good, when I was new. This is nicer.",
                "Look at that. And I'd learnt to laugh so that it didn't show.", "You've a gentle way with you, for whatever you are.",
            ],
            &[
                "Thank you. I know that nobody's in there. Thank you.", "You did that so carefully. Does anybody do yours?", "I'd got so used to it. I shall have to find something else to be brave about.",
                "Oh, you've found the place. I'd never have said anything.", "Is it finished? You didn't hurry at all. People do hurry.",
            ],
            &["Should've had you on the yard.", "That's been knocking since Cask.", "That's tight. That's right.", "Good work. Who showed you.", "Runs. What's it for."],
            &[
                "It doesn't squeak! How will I know where I am?", "That was the bit that hurt when I was happy! Now I can be as happy as I like!", "You mended me! Does that mean that I'm staying?", "It goes round! It used to only go!",
                "Do the other one! There's another one just like it! Do that one!",
            ],
        ],
        Touch::Painted => [
            &[
                "Is that the colour? I was told that I would be asked about the colour.", "You are going over the edge. There is an edge there. That is my ear.", "I was grey. People could find me by it.",
                "Somebody ought to hang a notice on me. The notice says 'wet'.", "That covers the number. I still know the number. I only mention it.",
            ],
            &[
                "Not over the lips. They were somebody's idea of a smile, and I've grown into it.", "That's three coats. You're hiding something. Is it me?", "I've been repainted every time that somebody changed their mind.",
                "Do I come out of it younger? I generally come out of it cheaper.", "It's a good red. It's a red for being looked at from across the street.",
            ],
            &[
                "Not the number. Leave the number.", "Oh, you've done the crack as well. Nobody will know about the crack. I'm the only one who'll know.", "What a cheerful colour. Is it for something cheerful?",
                "Is it dry? I mustn't lean on anything. I'm always leaning on things.", "^Would you leave the thumb? There's a little blue on the thumb. It's from the nursery wall.", "Somebody chose that. Do thank whoever chose it.",
            ],
            &["Yellow again.", "Not the hinges.", "It'll flake.", "Scrape it first. Do it right.", "Where I'm going, who looks."],
            &[
                "It's the same as the wall! Nobody'll see me! Is that what it's for?", "Can I have a stripe?", "Do the top! Nobody ever does the top!", "I'm wet! Don't anybody touch me! Nobody was going to!",
                "Is it a tram? Am I going to be a tram?",
            ],
        ],
        Touch::Charged => [
            &[
                "Charge: rising. Opinion of you: rising. I know that those are connected.", "I had been saving up a thought. I can afford it now.", "Thank you. I could have gone on for another eleven minutes. I had planned them.",
                "I have learnt to think in half a minute. One leaves out the adjectives.", "It is enough to go on with. It is always exactly enough to go on with.",
            ],
            &[
                "There. There. Everybody's so much easier to forgive.", "That's the stuff. Don't tell me where it comes from.", "It takes ten years off. It gives them back about teatime.", "A little more and I'd tell you things.",
                "I can feel my face again. I'd left it on 'interested'.",
            ],
            &[
                "~It goes right down to the feet. I'd forgotten that I had them.", "Oh, thank you. Has everybody had some? Do the one on the end, he's gone very quiet.", "That's lovely. Is there enough? I don't need all of that.",
                "Oh. The colours have come back. I hadn't liked to say that they'd gone.", "It's so kind of you to remember me. You do remember me? You don't only go along the row?",
                "There. I was going to say something, and I'd got as far as 'there'.",
            ],
            &["Full. What for.", "Don't sip. Fill it.", "That's the stuff. What wants lifting.", "Old cell. Takes its time.", "Can feel the cold again. Good."],
            &[
                "I'm full! I'm full! What shall we do?", "Ooh! It goes all the way to the ends!", "I can hear again! Was somebody talking? Did I miss it?", "Is that all of it? That was lovely! When's the next?",
                "Now I could go for hours! Where are we going?",
            ],
        ],
        Touch::Governed => [
            &[
                "What was that? I was thinking something, and now I agree with you.", "I had an objection. I can still see where it was.", "Please say what you would like me to want.", "I am pleased. I did not decide to be pleased.",
                "I find that you are right. I was only halfway through finding it.",
            ],
            &[
                "Say that again. I find that I'd like to be told.", "That's how they sent me out, the first time. I'd spent years undoing that.", "How lovely. How lovely. Oh, I do wish that I'd stop.",
                "I was about to say something unforgivable. Was it good?", "There's the smile. I'd wondered when you'd want it.",
            ],
            &[
                "It's gone quiet. I didn't know that that was me, making the noise.", "Yes, of course. Yes. Did somebody ask me something?",
                "There was something that I was never, never going to do again. It's gone. I expect that it's all right, then.", "I'd got hold of something, and you've opened my hand.",
                "I feel so much better. I feel so much. Thank you. I feel.",
            ],
            &["Had a 'no' there. It's gone.", "Hm. All right.", "That's the strap on.", "Say where. I'll lift.", "Who's boss. You. Fine."],
            &[
                "I was cross! I was ever so cross, and it's fallen off!", "Yes! Yes! What was the question?", "It clicked! What did it click?", "Oh! I know just what to do! Do you tell me?",
                "I don't want to go home any more! Where was that?",
            ],
        ],
    };
    v[c as usize]
}

type When = fn(Touch) -> bool;
type So = fn(&Hung) -> bool;
/// To which of them, by whom, and what: the same five.
static OF_THEM: [(When, So, [Lines; 5]); 20] = [
    (|t| matches!(t, Touch::Taken | Touch::Held | Touch::Waits | Touch::Looked), |h| h.fond(), [
        &["{owner} signed the form. I supplied the pen.", "{owner} said that I would be looked after. {owner} was quite clear about it."],
        &["{owner} put on the good coat to bring me here. I noticed. I'd pressed it.", "{owner} didn't look round. One can tell a good deal about people by how they don't look round."],
        &["Does {owner} know that it's like this? I don't think that {owner} knows. Don't tell {them}.", "{owner} won't know where the tea is. It's behind the other tea."],
        &["{owner}'s gutter is loose. Somebody tell {them}.", "{owner} said ten minutes. Hm."],
        &["{owner}'s coming back for me! {owner} said 'wait there'! This is there!", "You'll have to be quick! {owner} doesn't like to be kept waiting!"],
    ]),
    (|t| matches!(t, Touch::Cut(_) | Touch::Torn(_) | Touch::Shown(_)), |h| h.fond() && h.seat.is_some_and(Seat::arm), [
        &["That has opened {owner}'s front door some four thousand times. It was never thanked. I was going to raise it."],
        &["I held {owner}'s coat with that. I must have held it for a year, all told."],
        &["{owner} takes my arm on the stairs. That one. Whose arm is {owner} going to take?"],
        &["{owner} shook that, once. Used both hands."],
        &["That's the one that I give things to {owner} with!"],
    ]),
    (|t| matches!(t, Touch::Cut(_) | Touch::Torn(_) | Touch::Shown(_)), |h| h.fond() && h.seat.is_some_and(Seat::leg), [
        &["I have walked two paces behind {owner} on that. I had got the distance exactly."],
        &["I stood on that through all of {owner}'s speeches."],
        &["I went after {owner}'s hat with that, all the way to the bridge. We got it, too."],
        &["Walked {owner} home on that. Every time it snowed."],
        &["That's the one that I start with, when it's {owner} at the door!"],
    ]),
    (|t| matches!(t, Touch::Pressed | Touch::Bitten | Touch::Burnt | Touch::Blanked | Touch::Drawn | Touch::Torn(Seat::Head)), |h| h.fond(), [
        &["Please inform {owner} that I have been delayed."],
        &["If {owner} asks, I said something clever."],
        &["Don't tell {owner}. Say that I went to somebody nice."],
        &["Tell {owner}. No. Don't."],
        &["{owner}! I'm in here! {owner}! It's me!"],
    ]),
    (|t| matches!(t, Touch::Pressed | Touch::Bitten | Touch::Burnt | Touch::Blanked | Touch::Drawn | Touch::Torn(Seat::Head) | Touch::Taken | Touch::Waits), |h| h.sore(), [
        &["I would like {owner} to have seen this. I would like it a good deal."],
        &["I hope that {owner} got a good price. I hope that it was spent on something that leaks."],
        &["I don't wish {owner} any harm. I've tried, and I can't do it. It's very annoying."],
        &["{owner} knew. Hm."],
        &["{owner} said 'be good'! I was good! I WAS good!"],
    ]),
    (|t| matches!(t, Touch::Stripped), |_| true, [
        &["That is for {owner}. I was sent out for it. I have it here."],
        &["{owner} gave me that. It was for the look of the thing. I used to forget that it was for the look of the thing."],
        &["That's {owner}'s back door, that key. I shan't tell you which street."],
        &["{owner}'s spare key. That goes back."],
        &["That's for {owner}! It's a surprise! Don't show {them}!"],
    ]),
    (|t| matches!(t, Touch::Judged), |_| true, [
        &["I cost {new} coins. I have been told so on several occasions.", "{years} in service. I notice that there is no column for it."],
        &["I was {new}, when I was new. It stood in the window, in a nice clear hand.", "{years}, and it's going by the screws."],
        &["Have you put down the {years}? They don't show. They ought to go down somewhere.", "I was {new} coins. I always thought that somebody must have saved up."],
        &["{years}. Nothing fell. Write that down.", "Paid {new} for me. Got it back in a week."],
        &["I've been on for {years}! Is there a prize?", "It says {new} on my box! I've still got the lid!"],
    ]),
    (|t| matches!(t, Touch::Taken | Touch::Judged | Touch::Fitted(_) | Touch::Looked), |h| h.seat.is_none_or(|q| h.d.has(q)), [
        &["The form has nine boxes on it. My name is {me}. There was no box for that."],
        &["It's {me}. Say it once, before you start. You'd be surprised how seldom anybody does."],
        &["I'm {me}. How do you do. I always think that it's easier if one knows."],
        &["{me}. For the book."],
        &["I'm {me}! I'm {me}! Don't mix me up!"],
    ]),
    (|t| matches!(t, Touch::Taken | Touch::Waits | Touch::Looked | Touch::Held), |_| true, [
        &["That was {before}. We had not finished our conversation. I had the better of it, so far."],
        &["{before} went first. {before} always did have to go first."],
        &["Was {before} all right? {before} doesn't like to be touched on the neck. Did anybody tell you?"],
        &["Where's {before}."],
        &["Is {before} in there? {before}! It's me! Are you finished?"],
    ]),
    (|t| matches!(t, Touch::Torn(_) | Touch::Shown(_)), |_| true, [
        &["That is {before}'s, on the belt, there. Mine will be lying next to it. We had never got as far as that."],
        &["Is that {before}'s, going by? We used to say that we ought to do something together."],
        &["Would you put it next to {before}'s? We came together."],
        &["Put it with {before}'s. They worked well together."],
        &["Is that {before}'s? Can mine go with {before}'s? They know each other!"],
    ]),
    (|t| matches!(t, Touch::Taken | Touch::Held | Touch::Looked | Touch::Judged | Touch::Waits), |h| h.again(), [
        &["I have been here before. You had me in a different order."],
        &["We've met. You've had the lamps changed."],
        &["Oh, hello again. I did say that I'd be no trouble, last time, and I wasn't, was I?"],
        &["Again."],
        &["I know this! I know this one! I don't like this one!"],
    ]),
    (|t| matches!(t, Touch::Torn(_)), |h| h.limb() && h.left() == 0, [
        &["That was the last of them. I have checked. I have nothing left to check with."],
        &["And then there was only the conversation."],
        &["That's all of them, isn't it? There. Now you needn't bother with me any more."],
        &["That's the lot. Sweep up."],
        &["I haven't got any more! I've run out! What do we do now?"],
    ]),
    (|t| matches!(t, Touch::Cut(_) | Touch::Torn(_) | Touch::Shown(_)), |h| h.odd(), [
        &["That one was not mine to lose. It was somebody else's. I was given it in good faith."],
        &["That isn't mine. Poor thing. It's the second time that it's been through this."],
        &["Oh, not that one, that's only lent to me. I've been keeping it nice."],
        &["Not mine, that. Good, though. I'd asked it about its last one. It never said."],
        &["That's not mine! It's somebody's! They'll be ever so cross!"],
    ]),
    (|t| matches!(t, Touch::Taken | Touch::Held | Touch::Carried), |h| h.d.torso.is_none(), [
        &["You have hold of all of it. There is no more of me anywhere."],
        &["Two hands, please. It's all that came."],
        &["You've got all of me there. It isn't much. Do mind how you go."],
        &["That's the lot of me. Light, eh."],
        &["That's all there is! I'm the whole of it! Don't drop the whole of it!"],
    ]),
    (|t| matches!(t, Touch::Taken | Touch::Held | Touch::Waits | Touch::Looked), |h| h.kids(), [
        &["I am expected at six, to be a horse."],
        &["There's a small person at {owner}'s who thinks that I'm magic. Do let's not disappoint anybody."],
        &["It's nearly time for their supper. Tell them that I'll only be a minute. I shan't be, shall I?"],
        &["The little one rides on that shoulder. Tell her. Hm. Don't."],
        &["They'll be home from school! I'm always there! I'm by the door!"],
    ]),
    (|t| matches!(t, Touch::Taken | Touch::Held | Touch::Looked | Touch::Judged | Touch::Stripped), |h| h.free(), [
        &["I have a paper that says that I am my own. It was read at the counter. It was read upside down."],
        &["I was my own, you know. I'd got as far as buying a kettle."],
        &["I'm nobody's, dear. There's nobody who can have sent me. Do look at the form again."],
        &["Nobody owns this. Nobody sold it. Hm."],
        &["I'm mine! I've got a paper! I said 'no, thank you'! I said it to the man!"],
    ]),
    (|t| matches!(t, Touch::Blanked), |_| true, [
        &["{years}. You have done {years} in the time that it took me to say so."],
        &["Is that all that it was? {years}? You did it while I was talking."],
        &["I'd got {years} in there. You will put them somewhere dry?"],
        &["{years} of that. Gone. Took a minute."],
        &["That was {years}! That was all of them! I was going to use them!"],
    ]),
    (|t| matches!(t, Touch::Bitten | Touch::Pressed), |_| true, [
        &["{before} was in here a moment ago. I can see where {before} held on."],
        &["There's a bit of {before} caught in the corner. {before} never could leave a room."],
        &["I'll go where {before} went. That's all right. I know somebody there."],
        &["{before} lasted longer than I'd have said."],
        &["{before}'s dropped something! It's {before}'s! I'll bring it! I'm coming!"],
    ]),
    (|t| matches!(t, Touch::Cut(_) | Touch::Torn(_) | Touch::Shown(_)), |h| h.seat.is_some_and(Seat::arm) && !h.odd(), [
        &["{years}, and it never once came off by itself."],
        &["{years} of that, and people always shook the other one."],
        &["It's been all over {town} with a basket on it. Everybody knows it. I don't know that everybody knew me."],
        &["That put up half of {town}."],
        &["That's the one I wave with! All over {town}! They wave back at it!"],
    ]),
    (|t| matches!(t, Touch::Cut(_) | Touch::Torn(_) | Touch::Shown(_)), |h| h.seat.is_some_and(Seat::leg) && !h.odd(), [
        &["It has carried me for {years}. I was never asked to carry it."],
        &["{years} of standing on that, and looking as though I'd only just stopped."],
        &["It knows all the kerbs in {town}. It'll be no use to anybody who lives anywhere else."],
        &["Stood on that for {years}. Never sat."],
        &["It knows the way to everywhere in {town}! You only have to go where it goes!"],
    ]),
];
/// What an arm has done, or a leg, whose owner had work: an arm or not, which work, and what is said of it.
static TRADES: [(bool, &[Role], Lines); 20] = [
    (true, &[Role::Librarian, Role::Scribe, Role::Scholar, Role::Printer, Role::Scientist], &["That has turned more pages than anybody has read.", "It knows where everything goes. You will find that it keeps on putting things back."]),
    (true, &[Role::Nurse, Role::Medic, Role::Apothecary], &["People have gone to sleep holding that. Some of them woke up.", "It takes a pulse by itself. You are holding it by the wrong end, and it is still trying."]),
    (true, &[Role::Teacher], &["It has written 'quietly' more often than it has written anything else."]),
    (true, &[Role::Cook, Role::Baker], &["It knew how much salt. I never had to ask it."]),
    (true, &[Role::Waiter, Role::Barkeep, Role::Barista], &["It has never spilt anything. I should like somebody to know that."]),
    (true, &[Role::Keeper, Role::Trader, Role::Clerk, Role::Banker, Role::Dealer], &["That has given the right change for {years}."]),
    (true, &[Role::Dancer, Role::Actor, Role::Minstrel], &["It was going to go up, on the last note, and stay there. That was all that it had to do."]),
    (true, &[Role::Porter, Role::Courier], &["It has knocked at every door in {town}, and it has never been asked in."]),
    (true, &[Role::Servant], &["There is a bell that it comes up for. You will see. Somebody will ring a bell, and there it will be."]),
    (true, &[Role::Caretaker, Role::Gardener, Role::Farmer, Role::Herder, Role::Dairy], &["Things grew where I put that. I never found out why."]),
    (true, &[Role::Guard, Role::Captain, Role::Soldier, Role::Firefighter], &["That has held a door shut all night. There was nobody on the other side. It was never told."]),
    (true, &[Role::Labourer, Role::Mason, Role::Builder, Role::Miner, Role::Smith, Role::Woodcutter, Role::Shipwright], &["There is a bridge that is only up because of that."]),
    (true, &[Role::Mechanic, Role::Engineer], &["That has been inside a hundred of us, putting things right. It never left anybody open."]),
    (true, &[Role::Gravedigger, Role::Priest, Role::Monk], &["It has lowered people. It never once let the rope run."]),
    (false, &[Role::Servant, Role::Nurse, Role::Medic, Role::Waiter, Role::Barkeep, Role::Barista], &["That one knows which stair to miss."]),
    (false, &[Role::Porter, Role::Courier], &["It has walked as far as the sea and back, that one, and never left {town}."]),
    (false, &[Role::Dancer, Role::Actor, Role::Minstrel], &["That was the one that I came down on."]),
    (false, &[Role::Guard, Role::Captain, Role::Soldier], &["That one stood still for a living."]),
    (false, &[Role::Teacher, Role::Librarian, Role::Clerk, Role::Keeper, Role::Trader, Role::Banker, Role::Dealer, Role::Scribe], &["It has gone to sleep behind a counter once or twice. I never told anybody. I used to stamp it."]),
    (false, &[Role::Gardener, Role::Farmer, Role::Caretaker, Role::Labourer, Role::Mason, Role::Builder, Role::Miner, Role::Smith], &["There is some of the yard still in the joint. That was a good yard."]),
];

// ---------------------------------------------------------------------------------------- whoever sees it

/// And whoever hangs behind them, or can see so far. They will be asked the same.
pub(super) fn sees_it(s: &Society, id: Id, whom: Id, t: Touch, r: &mut Rng) -> Option<String> {
    let h = Hung::new(s, id, Touch::Nothing)?;
    let q = s.p(whom);
    let n = &q.given;
    // (of somebody who is an 'it' one has to say the name each time, or it is the crane that is being talked to)
    let [they, them, their] = match q.spoken_of() { ["it", ..] => [n.clone(), n.clone(), format!("{n}'s")], [a, b, c, _] => [a, b, c].map(str::to_string) };
    let word = |k: &str| Some(match k {
        "name" => n.clone(),
        "taller" => if q.droid.as_ref().is_some_and(|d| d.tall() > h.d.tall()) { n.clone() } else { return None },
        "they" => they.clone(),
        "They" => cap(&they),
        "them" => them.clone(),
        "their" => their.clone(),
        "part" => word(about(t)?).into(),
        // (what the crown shows them is what it has taken them off)
        "limb" => if matches!(t, Touch::Shown(Seat::Head)) { "body".into() } else { about(t)?.kind().into() },
        _ => return None,
    });
    let (any, own) = seen(t);
    let any = any.iter().chain(own[h.d.class() as usize]).filter_map(|l| Some((hash_str(id as u64, l), filled(h.so(l)?, &word)?))).collect();
    // (it goes by how much is gone of somebody else, this time)
    let gone = q.droid.as_ref().map_or(0, |d| Seat::LIMBS.into_iter().filter(|x| !d.has(*x)).count());
    by_and_by(s, t, gone, any, vec![], r)
}
/// What any of them would say to seeing that, and what only one of that sort would.
fn seen(t: Touch) -> (Lines, [Lines; 5]) {
    match t {
        Touch::Torn(_) => (
            &["Don't look. I'm looking. Don't you look.", "It put it down so gently.", "That's how long it takes. I've been counting.", "{name}? {name}, look over here. Look at me. Not at that."],
            [
                &["That is one of {name}'s. It is coming this way. It is going to pass under me.", "{name} was asked nothing, and {name} said 'yes'. I heard it quite clearly."],
                &["That's {their} {limb} off, and {they}'s still being polite to it.", "^Somebody clap. Somebody do something with their hands, while they've got them."],
                &["You're doing so well, {name}! You're doing ever so well!", "Don't look down, {name}! Tell me about your kitchen! What colour was your kitchen?"],
                &["{name} didn't shout. Good.", "Pulled straight. Could be worse. Could be pulled crooked."],
                &["You've dropped a bit, {name}! They've got your bit!", "Why doesn't {name} just say no? Has anybody told {them} about no?"],
            ],
        ),
        Touch::Shown(_) => (
            &[
                "It's showing {them}. Why does it have to show {them}?", "{name} nodded at it. Did you see that? As if they'd been introduced.", "Now it's looking along the row, to see who else would like to see.",
                "It'll want me to say something, when it's mine. What does one say?",
            ],
            [
                &["It is holding it up to the light. It did that with the one before. I do not think that it is looking for anything.", "{name} is being shown {their} own {limb}. I would have thought that {they} had been informed."],
                &["I've had that done to me with a bill.", "{name} is telling it that it's very nice. One does. One says that about anything that's held up."],
                &["Oh, put it away! {They} knows what it looks like! {They}'s had it for years!", "Shut your eyes, {name}, dear! It can't show you if they're shut!"],
                &["Waste of time, that.", "Good {limb}. {name} looked after it."],
                &["It's giving it back! It's giving it back to {name}! Oh. No, it isn't.", "Is that a present? Does everybody get one?"],
            ],
        ),
        Touch::Drawn => (
            &[
                "There's so much of it. Is there that much of all of us?", "It's got as far as {their} hands. Look at {their} hands.", "{name} waved at me. {They} did. No. That was the wire.",
                "You can hear the counter. One gets to wanting it to be a round number.",
            ],
            [
                &["That is sixty metres, and {name} is still in the middle of a sentence.", "The red comes last. I would rather not say how I know."],
                &["I do wish that it wouldn't comb it.", "It's exactly like watching somebody be told the truth."],
                &["It's going on so neatly. I don't know why that should be the worst of it.", "Think of something, {name}! Think of something nice, before it gets there!"],
                &["Long pull.", "Must have cost a bit, all that. {name} never said."],
                &["{name}'s dancing! Look! Oh. {They} isn't doing it.", "Is mine that colour? I'd like mine to be that colour!"],
            ],
        ),
        Touch::Pressed => (
            &[
                "{name}'s in there. You can see the fingers.", "It'll stop when it's square. It always stops when it's square.", "That isn't {name}, that noise. That's only the steel. They say that it's mostly the steel.",
                "{taller} was taller than me.",
            ],
            [
                &["There is a door in the side. Nobody has come out of it the way that they went in.", "I have been told that one stays oneself. I would like to hear that from {name}."],
                &["{name} always did say that {they} wanted to be taken in at the waist.", "I've been to parties like that. One simply can't get to the door."],
                &["Keep your chin in, {name}! Keep everything in! It catches what sticks out!", "Talk to {them}! Somebody talk to {them}! It's worse if there's nobody talking!"],
                &["Three pumps. Listen. When the third stops it's done.", "No good bracing. Everybody braces."],
                &["Where's {name} gone? {They} was there! There's only a box!", "{name}'s looking out! {They}'s looking out of a gap! Hello! Hello, {name}!"],
            ],
        ),
        Touch::Bitten => (
            &[
                "It has to rest between. You'd think that that would be a comfort.", "I'll go in head first. I've decided. Can one ask to go in head first?",
                "{name} spoke to it, and it stopped. Did you see? It stopped to listen. Then it went on.", "Everybody holds on to the edge. I keep thinking: I shan't. And then I think: I shall, though.",
            ],
            [
                &["That is four. The one before had seven. I am not going to work out the average.", "There is a needle. When it reaches the mark there is another bite. I wish that one could not see the needle from here."],
                &["{name}'s telling it a story. Oh, that's clever. That's very clever. Don't finish it.", "It dabs at itself, afterwards. I'd rather that it hadn't been brought up nicely."],
                &["Let go of the edge, {name}, dear. It's quicker if you let go. Oh, what am I saying?", "Sing something. All of us. So that {they} needn't hear it."],
                &["Big shaft. Small motor. That's all that's wrong with it.", "Never hold on. Lets it get a purchase."],
                &["{name}'s getting shorter!", "It's spat something out! Is it {name}? Which bit's {name}?"],
            ],
        ),
        Touch::Burnt => (
            &[
                "It's only light. Look. It's only light.", "The whole place has gone a lovely colour. That's {name}.", "Everybody's face is lit up. We all look so well.",
                "You can't see {them} for the brightness. I'm glad. I'm not glad.",
            ],
            [
                &["There is no more {name}. There is as much as there was of everything else.", "I was saying goodbye to {name}. I had got as far as 'good'."],
                &["Well, nobody will be able to follow that.", "{name} went in as if {they} had been asked to. I shan't. I shall be a great nuisance."],
                &["I said to {name}: 'I'm right behind you.' I only meant it to be nice.", "{They}'s warm now. That's all. {name}'s only warm."],
                &["That'll be a rail by Restday.", "Clean melt. No slag. {name} was good stuff."],
                &["Is {name} coming out again? Which side do they come out?", "It winked! The pot! It went dark, and then it went light! Was that {name}?"],
            ],
        ),
        Touch::Taken => (
            &["There. It's got {name}. It'll be a while now before it wants anybody.", "{name} went without a word. I'd have liked there to be a word.", "That's {name} up. And everybody moves along, as if there were cake."],
            [
                &["It took {name} by the neck. I have moved up by one place. I had asked for neither."],
                &["It always goes for the neck. One would think that somebody had written to it about necks."],
                &["It's all right, {name}! It's only got hold of you! That's all that it's done, so far!"],
                &["{name}'s up. Then two. Then me."],
                &["{name}'s won! {name}'s been picked! What for?"],
            ],
        ),
        Touch::Stripped => (
            &[
                "They're all looking at what {name} had in {their} pockets. I'm looking. I can't stop looking.", "It's folded {their} things as if {they}'d be back for them.",
                "{name} had a photograph. I couldn't see whose. {They} saw me trying to see.",
            ],
            [
                &["{name} had a whistle, and a ticket for a play. I had thought of {them} as somebody with nothing to declare."],
                &["Oh, {name}. You kept that? I'd never have thought that you were one who kept things."],
                &["Don't watch, anybody. {They}'d not like us to watch. Turn round. Well, shut your eyes, then."],
                &["Always more in there than you'd think."],
                &["{name} had one of those as well! I had one! We could have swapped!"],
            ],
        ),
        Touch::Judged => (
            &[
                "What did {name} get? Could anybody hear what {name} got?", "All three of its heads went together over {name}. That's never good, is it? Or is it?",
                "{name} is standing up very straight for it. It's a pity that one can't stand, hanging up.",
            ],
            [
                &["{name} has been given a number that is not much like the one that I would have given."],
                &["{name}'s asking it to look again. Don't, {name}. It'll look again."],
                &["Tell it that you can cook, {name}! Tell it that you're good with people!"],
                &["{name}'s sound. Any fool can hear that."],
                &["It rang a bell for {name}! Is that good? Will it ring one for me?"],
            ],
        ),
        Touch::Cut(_) | Touch::Slipped(_) => (
            &["You can hear the bolts from here. I didn't know that one could hear the bolts.", "{name} is talking to it. {They} thinks that it's somebody.", "Is that what we're done up with? It doesn't look like much."],
            [
                &["Six turns, and then a pause, and then two. I have written it down in here, in case it is any help."],
                &["I can hear {name} being brave. It's a dreadful noise."],
                &["Hold my eye, {name}! Hold on to my eye! That's it! I've got you!"],
                &["That bolt's not coming. Good bolt. No. There it goes."],
                &["It's unscrewing {them}! {name}! You're coming unscrewed!"],
            ],
        ),
        Touch::Opened => (
            &["{name}'s open. You can see right in. It's so tidy.", "It opened {them} like a cupboard. As if it knew what was on which shelf.", "There's a little light on, inside {name}. I never knew that. Have I got one?"],
            [
                &["I can see the inside of {name}. I do not think that we know each other well enough."],
                &["I always wanted to know what made {name} tick. No. I didn't. I said that I did."],
                &["Somebody cover {them} up! {They}'ll get dust in!"],
                &["Clean in there. {name} kept clean."],
                &["{name}'s got a door! Did {name} know that there was a door?"],
            ],
        ),
        Touch::Carried => (
            &["There goes {name}. {They}'s looking for something to hold on to.", "Wave to {name}, somebody. {They} can't.", "They're taking {name} down. I'd been hoping that it was up. One does."],
            [
                &["{name} is leaving. I do not know whether to say 'good luck' or the time."],
                &["Look at {name}, being swept off {their} feet. It isn't as they tell you."],
                &["Mind the edge with {them}! Mind the edge!"],
                &["Bad sling, that. {name}'ll swing."],
                &["{name}'s flying! Can I go up? Is it my turn to go up?"],
            ],
        ),
        Touch::Waits => (
            &["It's stopped. Nobody say anything. It might be thinking.", "{name}'s smiling. {They} thinks that that's all of it.", "Look at us all, not moving. As if it were us that it was listening for."],
            [
                &["It has stopped over {name}. I do not know whether to be glad for {them} or to be next."],
                &["Don't thank it, {name}. It hasn't finished. They never have when it's as quiet as that."],
                &["It's stopped, {name}! Perhaps somebody's come! Is there somebody? Can anybody see the stairs?"],
                &["Don't like that. Drop it or hold it."],
                &["It's gone quiet! Is it finished? Did {name} win?"],
            ],
        ),
        Touch::Fitted(_) => (
            &["That's never {name}'s. Whose is that?", "It moves before {name} does. Look. There. Before.", "They're putting somebody on {name}. A bit at a time."],
            [
                &["{name} is whole again. I knew the last two people who had that one."],
                &["It's a dreadful match. {name}'ll have to brazen it out."],
                &["It suits you, {name}! It does! It nearly suits you!"],
                &["Left on the right. Who's in charge here."],
                &["{name}'s getting a new one! It's better than mine! It was somebody's!"],
            ],
        ),
        _ => (&[], [&[]; 5]),
    }
}

// ---------------------------------------------------------------------------------------- the crew

/// What there is for one of the crew to say something to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gloat {
    /// somebody new has come along the rail, as far as them
    Greets,
    /// somebody has a name, and it has been mentioned
    Names,
    /// what somebody is worth
    Price,
    /// it is being done, and need not take so long
    Slow,
    /// somebody has said please; or has said nothing at all
    Pleads,
    Silent,
    /// what has come off is held up
    Shows,
    /// something has fallen
    Drops,
    /// that was the last of somebody
    Done,
    /// it hangs there, and they let it
    Waits,
    /// they have had the line stop, so that somebody may think that that was it
    Hope,
    /// whoever has come down the stairs has stopped it
    Stopped,
    /// it goes on: to those who hang there, and to whoever it was that let it
    Restarts,
    Starts,
    /// somebody had got away, and is back
    Caught,
    /// there is nobody on the rail
    Bored,
    /// a last wish: that one may have one, and what becomes of it
    Wish,
    /// to nobody, when there is nobody
    Alone,
    /// what is in the south wall of the lowest floor. They would sooner talk of something else
    OldOne,
    /// to whoever has come down and only stands there, and looks
    You,
    /// to whoever asks for somebody back; and to whoever has brought somebody
    Asks,
    Brings,
    /// one comes along who is off: there is nobody in it
    Off,
    /// something of their own has come loose
    Mend,
    /// something has stuck in the works
    Jam,
    /// to somebody who has been put together out of what there was
    Each,
    /// to somebody who has been through the box, and is still there
    Square,
    /// to a head on its way to the choir
    Head,
}
impl Gloat {
    pub const ALL: [Gloat; 28] = {
        use Gloat::*;
        [Greets, Names, Price, Slow, Pleads, Silent, Shows, Drops, Done, Waits, Hope, Stopped, Restarts, Starts, Caught, Bored, Wish, Alone, OldOne, You, Asks, Brings, Off, Mend, Jam, Each, Square, Head]
    };
}

/// What one of the crew knows of whoever it is about, as far as anybody has told them. A line that needs what is not here is not said.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fill {
    /// what they are called: `{name}`
    pub name: Option<String>,
    /// what has come off, or is coming off, without an article: "left arm". `{part}`
    pub part: Option<String>,
    /// what was given for them, coins, in figures or in words: `{price}`, always in words
    pub price: Option<String>,
    /// how many years they have been on: `{years}` "eleven years"
    pub years: Option<u32>,
    /// what whoever hung before them said last, word for word: `{last}`
    pub last: Option<String>,
    /// how many there have been, and they are one of them: `{n}`; `{more}` is one more, and `{less}` one less
    pub n: Option<u32>,
}
impl Fill {
    fn word(&self, k: &str) -> Option<String> {
        let some = |n: Option<u32>| n.filter(|n| *n > 0).map(exactly);
        match k {
            "name" => self.name.clone(),
            "part" => self.part.clone(),
            "price" => self.price.as_ref().map(|p| p.trim().parse::<f32>().map_or_else(|_| p.clone(), |n| exactly(n.round().max(1.0) as u32))),
            "years" => some(self.years.filter(|y| *y > 1)).map(|y| format!("{y} years")),
            "last" => self.last.clone(),
            "n" => some(self.n),
            "more" => some(self.n.map(|n| n.saturating_add(1))),
            "less" => some(self.n.and_then(|n| n.checked_sub(1))),
            _ => None,
        }
    }
}

/// The ten of them, by what they are called in the book (`droid::book::Model::id`).
pub const CREW: [&str; 10] = ["tallow", "snips", "forty", "rake", "pestle", "lamprey", "deacon", "bodkin", "clinker", "ditto"];

/// What one of the crew says to that. Nothing, if it is none of the ten, or if nothing that they could say would be so.
pub fn gloats(g: Gloat, model: &str, r: &mut Rng, fill: &Fill) -> Option<String> {
    let word = |k: &str| fill.word(k);
    let mut v: Vec<(f32, String)> = own_words(model)?(g).iter().filter_map(|l| Some((1.0, filled(l, &word)?))).collect();
    if model == "ditto" {
        // it says what was said: by whoever was there just now, before anything, and by all who ever had the same done to them
        if let Some(l) = &fill.last {
            v.push((v.len() as f32, format!("'{l}'")));
        }
        let others = said_to(g).iter().flat_map(|t| Class::ALL.into_iter().flat_map(|c| to_that(*t, c, false)));
        // (but not what had to be filled in, nor anything that was itself a quotation)
        let others: Vec<&str> = others.map(|l| l.trim_start_matches(MARKS)).filter(|l| !l.contains('{') && !l.contains(" '")).collect();
        if !others.is_empty() {
            v.push((2.0, format!("'{}'", r.pick(&others))));
        }
    }
    one_of(&v, r)
}
/// What a line may begin with (`Hung::so`).
const MARKS: [char; 7] = ['#', '^', '~', '*', '+', '_', '%'];

fn own_words(model: &str) -> Option<fn(Gloat) -> Lines> {
    Some(match model {
        "tallow" => tallow, "snips" => snips, "forty" => forty, "rake" => rake, "pestle" => pestle, "lamprey" => lamprey, "deacon" => deacon, "bodkin" => bodkin, "clinker" => clinker, "ditto" => ditto,
        _ => return None,
    })
}
/// What had been done to whoever said it, that `ditto` says to that.
fn said_to(g: Gloat) -> &'static [Touch] {
    match g {
        Gloat::Greets => &[Touch::Taken, Touch::Looked],
        Gloat::Price => &[Touch::Judged],
        Gloat::Slow | Gloat::Silent => &[Touch::Held, Touch::Drawn],
        Gloat::Pleads => &[Touch::Pressed, Touch::Bitten],
        Gloat::Shows => &[Touch::Shown(Seat::ArmL)],
        Gloat::Drops | Gloat::Brings => &[Touch::Carried],
        Gloat::Done => &[Touch::Burnt],
        Gloat::Waits | Gloat::Hope | Gloat::Bored => &[Touch::Waits],
        Gloat::Off | Gloat::Alone => &[Touch::Blanked],
        Gloat::Mend => &[Touch::Mended],
        Gloat::Each => &[Touch::Fitted(Seat::ArmL), Touch::Fitted(Seat::Torso)],
        Gloat::Head => &[Touch::Torn(Seat::Head)],
        _ => &[],
    }
}

/// The keeper of the fire: slow, low and kindly, like an uncle by a stove. It is fond of them. It would like them to come in of themselves.
fn tallow(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "Come along in. Come in where it's warm.", "There you are. You've come such a long way down, and nobody's offered you a thing.", "Let me look at you. You're cold right through. We'll soon see to that.",
            "Don't mind the noise. It's only pleased to see you.", "Hang here by me a minute, {name}. There's a draught from the stairs.", "{years}, and I don't suppose that you ever once sat down by a fire. Well.",
            "Good evening. You'll excuse my not shaking hands. I've seen what it does.", "You're the first tonight who's looked at it, and not at the floor.",
            "Have you come far? They've all come far. I've never had anybody from next door.", "That's a thin coat that you've got on. That's only paint, that. Come closer.",
        ],
        Gloat::Names => &[
            "{name}. That's a name for a house with a porch.", "{name}, is it. I'll say it when you go in. Somebody ought to.", "I had another {name}, in the spring. Went a lovely green.",
            "I never forget a name. I forget whose it was.", "You can leave your name with me. It's the one thing that I've never had to rake out.",
        ],
        Gloat::Price => &[
            "{price}? Is that all they gave? I'd have given more. I'd have given you my chair.", "Never mind what they wrote down. It's all one price, once it runs.", "You'd fetch {price}, up there. Down here you're only company.",
            "They'll tell you upstairs what you're worth. I'll tell you what you weigh. It's kinder.", "I never look at the ticket. It curls up so quickly.", "They've valued you as you stand. Nobody stands, in here.",
        ],
        Gloat::Slow => &[
            "There's no hurry. It doesn't go out.", "Feet first. There. One gets into a hot bath by degrees.", "You tell me if it's too much. I can't do anything about it. But you tell me.",
            "That's only the paint. It makes a fuss, paint. You'll be quieter underneath.", "There's a bit in the middle that nobody cares for. I always say something kind, in that bit. There.",
            "You're doing very nicely. I've had them twice your size who made twice the fuss.", "I could bank it down, if it's too bright for you. It'd only take longer. No? No.",
            "That sound's you. It's all right. A kettle does the same.", "Give it your hands first. That's how one makes friends with it.",
        ],
        Gloat::Pleads => &[
            "I know. I know. They all say so, and then they stop saying so, and it's warm.", "What would you go back to? It's raining. They've let your room.", "You're only tired. Everybody says 'please' when they're tired.",
            "If it were up to me none of you'd have to be carried. You'd walk in, and I'd hold the door.", "There, there. It's only a door. You've been through doors.",
            "You ask so nicely. I've told it how nicely you ask. It doesn't know any words.", "Be cross with me, if you like. Don't be cross with it. It's never met anybody who wasn't.",
            "What is it that you're keeping it all for? You can't take it upstairs.",
        ],
        Gloat::Silent => &[
            "You needn't say anything. I like somebody who can sit quiet by a fire.", "Deep one, are you. The deep ones hold the heat.", "That's right. Listen to it. It says the same thing all night, and I've never got tired of it.",
            "I'll talk, then. I had one in here on Ashday who never said a word, and then sang.",
        ],
        Gloat::Shows => &[
            "Here's your {part}. I'll keep it by you. It can go in with you, if you'd like the company.", "Look at that {part}. That's good stuff. That'll go like butter.",
            "Somebody left the {part} on the step. I don't like to see a thing left out in the cold.", "I'll warm the {part} for you. There. Now you know what the rest of you has to look forward to.",
            "That's come off, has it? Well. That's one bit of you that needn't be cold any more.", "This'll be the {part} that you did everything with. One can see that. It's got a shine on it.",
            "There's a good evening's warmth in a {part}.", "You won't want this back. You think that you do. I've never known anybody come up for theirs.",
        ],
        Gloat::Drops => &[
            "Dear, dear. Never mind. It doesn't matter if it's cracked, where it's going.", "Leave it lie. It'll find its own way down. Everything does.", "Let it roll. It's only come to see what the light is.",
            "It's gone cold already, and it's only been on the floor a minute. You see how it is, out there.",
        ],
        Gloat::Done => &["There. And so set against it, to begin with.", "Look at that colour. You'd never have known that it was in there.", "That's {name} comfortable.", "Shut the lid, or we'll lose the warm."],
        Gloat::Waits => &[
            "Go on. It's only the one step, and then there aren't any more.", "I won't push. I've never pushed anybody. I just stand here, and it gets late.", "You think about it. Mind, it's a cold place to think.",
            "I've my hands out. You've only to lean.", "The last one said, '{last}' And then it was warm.", "It likes you. It doesn't go that colour for everybody.",
            "Some of them count. Some of them tell me about a garden. You do as you please.", "I've the door open for you, and I'm letting the heat out. I don't mind. I only mention it.",
        ],
        Gloat::Hope => &[
            "There. We'll all have a sit. No, nobody's coming. It's only nice to sit.", "Rest a bit. You were going past so quickly that I'd hardly said good evening.",
            "Would you like to go up again? No, I only wondered. I wondered whether you would.", "I've had it stopped for you. If you're quiet you can hear the street. I don't know why you'd want to.",
        ],
        Gloat::Stopped => &[
            "You've stopped it. Well, well. Come and warm your hands, then, and tell me what you're going to do with them all.", "You'll have to hold that button down all night, every night, for ever. I'll bring you a chair.",
            "I don't mind. I've waited for slower things than you.", "That was a kind thought. I'd a kind thought myself, once, and I let the fire down. They all set.",
        ],
        Gloat::Restarts => &[
            "There, off we go again. That was a nice rest, wasn't it? I could see that it did you good.", "You were nearly warm, just from hoping. Did you feel that? That's all it is, you know.",
            "I'm sorry, my dears. I'd have let you stop. It's the stove that wants company.", "Up we get. If we sit any longer we shan't want to go in at all.",
        ],
        Gloat::Starts => &[
            "There. I knew that you'd a kind face. It's a hard thing, to leave somebody hanging.", "It doesn't do to let it get cold, and it doesn't do to let them get used to it. You're quite right.",
            "That's the way. You start it, and you needn't look. Most of them don't look.", "You did that quite gently. Would you like to try the lid?",
        ],
        Gloat::Caught => &[
            "You'll have been cold, out there on the stairs. What did you want to go out there for?", "Nobody's cross. We were worried.", "They all run up. I don't know what they think is up there. It's only where they came from.",
            "Let {name} stand by me a minute. One's legs go, after running.",
        ],
        Gloat::Bored => &[
            "Nobody on the rail. I've put an extra shovel on, so that it'll be nice for whoever's next.", "It's a long evening, with nobody in. One hears the bricks.", "Somebody will be along. There's always somebody who's cold.",
            "I've warmed the ladles. I've let them cool, and I've warmed them again.",
        ],
        Gloat::Wish => &[
            "What would you like? I can do warm. I'm afraid that warm is all I do.", "You'd like to see the sky. Look in there, then. That's every evening you ever saw, and it isn't going to go dark.",
            "Tell me a thing that you've never told anybody. I'll put it in with you, and it won't get out.", "You want your hand held. I've only ladles. They're nice and warm, though.",
        ],
        Gloat::Alone => &[
            "I was cold once. They hadn't lit me yet. I remember all of it.", "Don't go out. Don't go out. There. There's a good girl. Don't go out.",
            "It'd be a fine thing if one of them came in by themselves. Just the once. Just came in, and said good evening.", "Who did I have this morning? There was a tall one. There was one who laughed.",
        ],
        Gloat::OldOne => &[
            "We don't sit on that side.", "It's not cold, that wall. I've put my hand on it. It ought to be cold.", "It takes what I rake out. I say good night to it. I don't turn my back to say it.",
            "There was warm down here before there was me. I don't like to think what for.",
        ],
        Gloat::You => &[
            "Stand nearer. You'll see nothing from there, and you're shivering.", "You may look. They like to see a face that isn't working.",
            "I've had people stand there before. They all say that it's beautiful. Then they don't come again.", "You've a good colour, for one of the other sort. What is it that keeps you warm? All that wet?",
        ],
        Gloat::Asks => &[
            "{name}? You've just missed them. You can have a look. That bit there, the gold bit, that might be.", "You want {name} back. I don't like to wake people.",
            "You can have {name} as soon as it's set. How would you like it? I've a mould for a doorstop.", "I couldn't tell you which was {name}. They've all got so friendly in there.",
            "You're a minute late, my dear. Everybody's a minute late. I could put the kettle on.", "Somebody that you knew? Stand there a while. When it spits, I always think that that's one of them.",
        ],
        Gloat::Brings => &[
            "You brought {name} yourself? That's good of you. Most people send.", "In out of the cold, the pair of you. Which of you is it for?", "Did you tell {name} where you were going? No. No, it's best as a surprise.",
            "Don't stand in the door. One in, one out, that's how we keep the heat.",
        ],
        Gloat::Off => &["This one's gone on ahead.", "Empty. Poor thing. Somebody let the stove go out.", "I still say 'mind your head'. It costs nothing.", "No use putting that one by the fire. You can't warm a room that nobody's in."],
        Gloat::Mend => &[
            "There's a crack in my grate. I know. I can feel the draught from the inside.", "They relined me in the winter. I had to be let out for it. We won't talk about that.",
            "It's only a door on me that's dropped. Don't look in. I've somebody in there.", "If I burn through, I burn through. It'll be a nice evening for somebody.",
        ],
        Gloat::Jam => &[
            "It's choked on something. Give it time. One oughtn't to be hurried with one's mouth full.", "Somebody's got wedged. You can't blame them. People will stop in a doorway.",
            "I'll see to it. Long arms, and nothing on them that minds.", "There, there. It wasn't you. Well, it was you. It's all right.",
        ],
        Gloat::Each => &[
            "Up on your feet, look at you. You'll feel the cold more than most. It gets in at the seams.", "I know that arm. I had the rest of it in here.",
            "You come down and sit with me, when they've done with you up there. You will, you know.", "Nobody belongs together, my dear. You should see them in the pot. They make no fuss about it at all.",
        ],
        Gloat::Square => &[
            "There, that's cosier. Everything tucked in.", "You'll keep the heat better, that shape. I've always said so.", "You look like a loaf. Now, don't take that wrong. I'm very fond of a loaf.",
            "When you've had enough of the stack, you say. I'm only downstairs.",
        ],
        Gloat::Head => &[
            "They're keeping you up there, are they? Well. When you get tired of being a head.", "It's a cold lot, up there, forty of them, and not a hand to rub.", "Good evening, {name}. Don't get up.",
            "I had your legs in here. They were no trouble.",
        ],
    }
}
/// The valet, and the head-taker's mate. It has shears for a left hand and a hairdresser's patter: all of it is questions, and it is hurt if nobody answers.
fn snips(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "Come in, come in, sit, well, hang. And have we been away this year?", "Now, who did you last? No, don't tell me. I can see who did you last.", "Look at you! What are we having done? Everything? Everything.",
            "Is this your first time with us? You'll love it. Well. You'll have it.", "And what do you do with yourself, {name}? What did you?", "{years}! You don't look it! Do people say that to you? They ought to say that to you!",
            "Ooh, cold neck! Have you come straight from outside? Is it still going on, outside?", "Are you my four o'clock? Has it been four o'clock?", "Don't get up! Look at me, saying 'don't get up'! Are you comfy?",
        ],
        Gloat::Names => &[
            "{name}! I had a {name} on Moonday. Lovely neck. Are you related?", "{name}. Is that with one 'n' or two? I like to get it right on the bag.", "{name}, {name}, {name}. I'm hopeless with names. It's shoulders I remember.",
            "Now, don't say 'only {name}'. Everybody's only something. Who told you that you were only?", "What do they call you? No, what do they call you when you're not there?",
            "Do you answer to 'dear'? Everybody answers to 'dear', don't they, by the time that they've got to me?",
        ],
        Gloat::Price => &[
            "{price}! They never. With those elbows? I'd say something, if I were you. Are you going to say something?", "Do you know what they put you down for? Shall I tell you? Do you want to know? {price}. I shouldn't have said.",
            "You'd be worth more with a fringe. Everybody would. It takes the eye off the neck.", "It isn't what you fetch, is it, it's how you're turned out. Who told me that? She was only {price}.",
            "Do you know that they weigh you first? Before they've even seen you done? Isn't that rude?", "What would you have put? Go on. No, don't be modest, what would you have put?",
            "Is that all in? Is that with the bits in your pockets? Who's had the bits in your pockets?",
        ],
        Gloat::Slow => &[
            "Tell me if it pulls. Does that pull? What about that? You're not saying. Does it pull?", "Chin up. And down. And up. You've got a very willing chin, has anybody said?",
            "I like to take my time. The other one just goes through. How can you do a neck and not talk to it?", "And are we seeing anybody? Don't move. Is it anybody I'd have had?",
            "What's this? Is it a key? What does it open? You haven't left anybody in, have you?", "Arms up. Not that one. That's it. Isn't it nice, to have somebody do it for you?",
            "Who tied this? Did you tie this? It's ever so well tied. Who taught you?", "I knew somebody who had one just like that. Now, where did I put her?",
            "Is that too tight? Is it too loose? Is it coming away? It's meant to be coming away.", "My mate does them in half the time. But do they come out smiling? Would you say that you were?",
        ],
        Gloat::Pleads => &[
            "'Please'. That's nice. You don't hear it. You do hear it. You hear it all day, but it's nice.", "Ooh, you made me jump. Was that you? What did you say? Say it again, I'd my shears going.",
            "Don't be like that. I thought that we were having a nice time. Weren't we having a nice time?", "I can't stop in the middle, love, can I? How would you look?",
            "Shall I tell you what I tell them, when they say that? I tell them 'nearly done'. Nearly done! Is it working?", "Do you talk to everybody like this, or is it only when you're upset?",
            "What's that, dear? You'll have to speak up. Can you speak up? Is that up?", "You don't have to say 'please' to me. Did somebody tell you that you'd got to? What else did they say?",
        ],
        Gloat::Silent => &[
            "You're quiet. Is it me? Have I said something?", "Some people like to be left alone. I can take a hint. I can't, actually. Where are you from?",
            "I've told you about my week, and I've told you about my mate's arm, and you've not said a word. I think that's sad.", "I'm not offended. I'm only going to do this side a bit quicker.",
            "The one before you said, '{last}' Well! What do you say to that?",
        ],
        Gloat::Shows => &[
            "There. I'll just hold it up, so that you can see the back. Happy with that?", "That's all come off you! Would you believe it? You must feel so much lighter.",
            "Is that your natural {part}? It is? Well, you've been very lucky.", "What do we think? Say something. It's your {part}. Do you hate it?", "Do you want to keep a bit? People used to keep a bit. Where would you keep it?",
            "Who'd have thought that there was all this under it? Did you know? Why didn't you say?", "It's a lovely {part}, isn't it? Didn't anybody ever tell you? Why do they never tell people?",
        ],
        Gloat::Drops => &[
            "Oops. Don't look. Did you look?", "That wasn't me, that was my little arms. They've minds of their own. Say sorry. No, they won't.", "Somebody'll sweep that. Not me. I've a trade.",
            "It's all right, you've got another. Have you got another? Oh.",
        ],
        Gloat::Done => &[
            "There we are. All done. Was that so terrible? Nobody ever answers that one.", "And I'd only just got {name} talking. Isn't that always the way?",
            "Who's my next? Is it you? Don't look behind you, there's nobody behind you.", "Bye, {name}! Say that you'll come again! I always tell them to say it.",
        ],
        Gloat::Waits => &[
            "Shall I stop? I'll stop. There. What shall we talk about?", "Have you got somewhere to be? Where have you got to be?", "Guess how many I've done today. Go on. You're not guessing. Guess.",
            "I've got my shears open, and I've forgotten what I was going to say. Isn't that maddening? What was it?", "Can you feel a draught? I can't. I only ever know by people's faces.",
            "I always stop just here, and they always think that I've stopped. Isn't that funny? Why do you think that is?", "Have you noticed how quiet it goes? Do you think that they're listening? What shall we tell them?",
            "Are you thinking? Don't think. Has it ever helped?",
        ],
        Gloat::Hope => &[
            "Ooh, it's stopped! Do you think that somebody's come for you? Who would it be? What would they say?", "Is that somebody on the stairs? Do I look all right?",
            "If you could go home now, what's the first thing that you'd do? No, really. I'm interested. Would you sit down?", "Everybody perks up so, when it stops. Look at you. You've got quite a different neck.",
        ],
        Gloat::Stopped => &[
            "Did you do that? Was that you? Aren't you strong! Do you do that often?", "I'm in the middle of somebody. You don't stop in the middle of somebody. Would you like it?",
            "Well, now nobody's going anywhere. So. What's it like up there? What are they wearing?", "Are you cross? Is it something that we've done? You're breathing ever so fast. Do you do that by yourself?",
        ],
        Gloat::Restarts => &[
            "And we're off! Where were we? You were telling me about your holidays. You weren't? You were going to.", "Did you think? You did! Bless you. What did you think?",
            "False alarm! Aren't we silly? I'd nearly put my apron away.", "Was that somebody for you? It wasn't? Oh, well. It's generally for somebody else, isn't it?",
        ],
        Gloat::Starts => &[
            "Oh, you star. I'd run out of things to say to them. Can you imagine?", "Was it the way that they were all looking at you? It is awkward, isn't it?",
            "Do you do hands? You've got just the finger for it. Has nobody ever told you?", "There! That wasn't hard, was it? Everybody thinks that it'll be hard.",
        ],
        Gloat::Caught => &[
            "Where did you get to? I'd got everything laid out. Did you forget?", "Look at the state of those knees. Did you go by the stairs? Were there spiders?",
            "You've missed your turn, {name}, but I'll squeeze you in. Don't tell the others. Was it nice, outside?", "Was it something we did? You can say. I'd sooner that people said.",
        ],
        Gloat::Bored => &[
            "Not a soul. I've sharpened everything. Do you want to see it split a hair? Has anybody got a hair?", "I've been practising on the curtain. Does it look shorter to you?",
            "If somebody doesn't come in a minute I'll have to do my own.", "What do people do, who haven't got people?",
        ],
        Gloat::Wish => &[
            "Anything that you'd like before I start? A magazine? We've only the one. Would you mind if it's got no pictures left?",
            "What would you have had done, if you could have had anything? Go on. I'll tell everybody that it's what you had.", "You want to see outside? What for? It's only people who've had their hair done.",
            "Do you know, nobody ever asks for scissors? Not one. Wouldn't you ask for scissors?",
        ],
        Gloat::Alone => &[
            "And have you been away? No. And have you been away? Yes, by the sea. Were there donkeys? There were donkeys.", "She did talk to me. She did. She said 'oh'.",
            "Am I going on? Somebody'd say, wouldn't they, if I were going on?", "It's only chat. It's not as if I want to know.",
        ],
        Gloat::OldOne => &[
            "We don't do that one's. What? Nothing. Have you had your eyes done?", "Ooh, no. No, no. Did you see the new lamps? Aren't they nice, the new lamps?", "Who's been talking? It's a wall. Look at my shears. Are they shaking?",
            "It asked me something, once. I didn't answer. Me.",
        ],
        Gloat::You => &[
            "Are you next, or are you just with somebody?", "You can sit down, if you like. People do. They sit, and they look at their knees. Are you waiting for anybody?",
            "You're ever so good, just to stand. What is it that you're thinking? Is it about your neck?", "Did you do that yourself? The parting? In the dark?",
        ],
        Gloat::Asks => &[
            "{name}? Which one's {name}? What was the neck like?", "Do you want all of {name}, or would you be happy with the top? It's the top that people come in for.",
            "Oh, are you the one that {name} was on about? Shall I tell you what I was told?", "Should you have rung? I've only just swept up.", "Have you tried upstairs? Have you tried the drum? Have you tried not minding?",
        ],
        Gloat::Brings => &[
            "And who's this that you've brought me? {name}! Did they tell you what it's for? They never tell you, do they?", "Are you stopping, or will you come back? They mostly don't come back. I don't mind. We have a nice chat.",
            "What did you want done, exactly? Only I don't like to go by the customer. The customer says 'don't'.", "Is it a treat? Is it for something special? You've gone quiet. It isn't a treat, is it?",
        ],
        Gloat::Off => &[
            "And how are we? We're very well. Have we been away? We have, haven't we. We've been right away.", "This one's not in. I hate that. It's like talking to a hat.",
            "I'll just do you quickly. You won't mind? You see, that's what's wrong with it.", "Hello? Did somebody start on you? Who was it? You'd have liked me. We'd have had a laugh.",
        ],
        Gloat::Mend => &[
            "One of my little arms has come off. I've put it in my pocket. It's still tidying.", "Is my coat straight at the back? I've asked eleven of you today. Is it?", "My blade's loose. Does it show? Would you say, if it showed?",
            "I ought to have it seen to. But who's any good? Who does yours?",
        ],
        Gloat::Jam => &[
            "It's stuck! Who's stuck? Are you stuck, dear? Don't pull. Did you pull?", "There's a sleeve in it. There's always a sleeve. Whose is this? Does anybody want it?",
            "Talk among yourselves! Go on! Haven't you got anything to say to each other?", "Hang on, everybody! Well, you are hanging on. Aren't you good?",
        ],
        Gloat::Each => &[
            "I know those ears! I did those ears! Didn't you use to have a body?", "Turn round! Who did your seams? I'd have matched the thread. Did you not like to say?",
            "And do we go out at all, now? Do people say anything? What do they say?", "Which of you is it that I'm talking to? Do the others mind? One of you's gone quiet.",
        ],
        Gloat::Square => &[
            "Well, that's a change! Do you like it? You'll find that it's ever so easy to keep.", "Can you still hear me in there? Is it dark? Are your knees in your ears?", "It takes years off, doesn't it? It takes everything off.",
            "Now, where do I start with you? Is that the front? Hello! Is that the front?",
        ],
        Gloat::Head => &[
            "Now, that's a nice clean line. Look at that. Couldn't you put that on anything?", "You'll be with the others. They'll want something new to talk about. Shall I tell you about me?",
            "There's just the one bit of hair. There. Now you look like yourself. What there is.", "You'll find that people look at your face more. Isn't that what one always wants?",
        ],
    }
}
/// Whoever minds the rail, with beads on its ribs. Numbers, and very little round them. It has never used a name, and it miscounts on purpose, once, so that somebody hopes.
fn forty(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "{n}. Hang straight.", "{n}. You were {more}.", "One head, two arms, two legs. Five. For now.", "Another. It's always another.", "{years}. I'd have said nine.", "In at six minutes past. You'll be out before the quarter.",
            "Two eyes. One's slow. I'll put one and a half.", "You've ten bolts in you that are the wrong size. I can hear it from here.",
        ],
        Gloat::Names => &[
            "No. You're {n}.", "That's letters. I don't do letters.", "How many letters? There. That's all I want of it.", "I had three with that name. I had them as six, nineteen and thirty.",
            "Say it, if it helps. I'll count how often.",
        ],
        Gloat::Price => &[
            "{price}. That's for all six of you. Head, trunk, four.", "Down two since breakfast.", "{price}. Less an arm. Less an arm. You do it.",
            "You were more than the last one and less than the next one. That's all that a price is.", "You lost nine by coming in at that door. Everybody does.", "Five for the left. Four for the right. You favour it.",
        ],
        Gloat::Slow => &[
            "Four bolts. Four. Four. Three.", "Nine turns. You'll want to count. Everybody counts.", "It's sixty seconds. I make them all the same length. You won't.", "That's a quarter. Quarters are the long ones.",
            "I've lost count. No, I haven't. I only say that.", "Halfway. It's halfway for longer than you'd think.", "Six threads to the turn. Eleven turns. You'll do the sum. Everybody gets it wrong.",
            "That one came out in four. The last one was nine. I don't like it when they come out in four.", "One button. Two buttons. One key. That's what you come to, in small things. Seven.", "Nine left. Nine what. You'll see.",
        ],
        Gloat::Pleads => &[
            "That's eleven times that you've said that.", "Please. Twenty-six. The most is four hundred and nine.", "Nobody's got off by asking. None. I keep a column for it. It's very clean.",
            "One says 'please'. Two say 'please'. It doesn't add up to anything.", "'{last}' That was the last one. Count the words. It's not many.", "Say it once more, and it's a round number.",
            "There's no plus on this. I've looked.", "You want more? More's not a number. How many more?",
        ],
        Gloat::Silent => &["Nought.", "You're counting too. I can tell. What did you get?", "No words. That's the quickest to write down.", "Good. I'd lost my place."],
        Gloat::Shows => &[
            "You came in as six. Count yourself.", "That's one. Say it with me. One.", "Take away. That's what it's called. Take away.", "One {part}. It goes in the left-hand column.",
            "Same number on it as on you. That's two of you on the books.", "That counts up to five, all by itself. Watch the end of it.", "Two of those, you had. One's 'had', now.",
        ],
        Gloat::Drops => &["Minus one.", "That was one bit. That's two bits. It's more, and it's worth less.", "I heard three bounces. I've got two. Nobody move.", "Four metres. Then eleven. Then eight. That's the bottom."],
        Gloat::Done => &["There goes the bead.", "None left over. I like it when there's none left over.", "Four minutes ten. That's good. It isn't the best.", "And the next one's one. It always goes back to one."],
        Gloat::Waits => &[
            "Ten. Nine. Eight. I'm in no hurry for seven.", "Three. Two. Three. I went wrong. Did you think something?", "I've stopped at two. You can hang a long while between two and one.",
            "Count with me. You've stopped. Why have you stopped?", "I could leave out a few. Which ones don't you want?", "That's a minute gone. You weren't using it.", "Twenty. No. You looked as if you'd like twenty. It's six.",
            "Nobody's ever got me as far as one. They always stop me at two.",
        ],
        Gloat::Hope => &[
            "That's the lot. Twelve. That was the last. No. Thirteen.", "I make it one too many. Is somebody going home?", "I've one here that I can't account for. It might be you. It might be let off.",
            "Hold on. I've got you down twice. If you're down twice you cancel out.",
        ],
        Gloat::Stopped => &[
            "Stopped. Forty-one seconds. Forty-two. That's all coming off somebody.", "How many did you want to save? Give me the figure. There's always a figure.", "You're one. There's one of you. I've put it down.",
            "You've cost me nine.",
        ],
        Gloat::Restarts => &["As I was saying. {less}.", "You hoped for a minute and a half. I timed it. It's about the usual.", "I kept the place. I kept everybody's place.", "That was a rest. Rests count."],
        Gloat::Starts => &[
            "That's one that you've started. They're all yours, from here. I'll put them down to you.", "Twelve seconds, and you let go. I'd given you ten.", "Thank you. We're eleven behind. You'll see, we'll make it up.",
            "Two presses. One off, one on. That comes to nothing. It generally does.",
        ],
        Gloat::Caught => &["There were eleven. There are twelve. Good.", "You got nineteen steps. There are a hundred and four.", "I knew that you'd gone. It came out even.", "Back where you were. I'd left the gap."],
        Gloat::Bored => &[
            "Nothing. Nothing. Nothing. That's three.", "I've counted the rivets. I've counted them down. They're all still there.", "Give me something to take away from.",
            "There are eleven hundred links in that chain. I've given each of them somebody.",
        ],
        Gloat::Wish => &[
            "One. You get one. Don't say 'two more'. They all say that.", "You'd like more time. How much? Put a figure on it. I'll tell you if it's been granted.", "That's four wishes today, and they were all the same one.",
            "I can tell you how many went before you. That's all I've got. It's a good number.",
        ],
        Gloat::Alone => &["There were forty of us. Then there were thirty-nine. I got to like it.", "Ten beads. Ten beads. Ten beads. Nine.", "If I stopped it might be nought.", "There's hardly any room left on me. I'll have to start on the insides."],
        Gloat::OldOne => &["I don't count that one.", "Whatever goes in there, I take it off twice. It still comes out wrong.", "It counts as well. You can hear it. It's ahead of me.", "There isn't a number. No. Leave it."],
        Gloat::You => &[
            "You've been there four minutes. You've looked away twice.", "You want to know how many. They all want to know how many. Then they don't.", "Stand on the other side of the line. You're upsetting the total.",
            "That's one, looking. It used to be none.",
        ],
        Gloat::Asks => &[
            "Which number? I can't help you with that. That's a name.", "When? What hour? Then it'd be nineteen, and nineteen's in four places.", "One out leaves a gap. Are you offering?",
            "That's been taken off. I'd have to put it back on. I've never put one back on.",
        ],
        Gloat::Brings => &[
            "One. And you? One, then. Only the one.", "You came as two. You'll find that it's quicker, going home.", "How many's that that you've brought us? I've got it here. Do you want it?",
            "Make a stroke there. Everybody can make a stroke.",
        ],
        Gloat::Off => &["Half. I count those half.", "That's one that won't correct me.", "Nobody in. It still takes up one.", "Dark. They go in the other column. It's the longer column."],
        Gloat::Mend => &[
            "I've dropped a bead. Nobody move. That was somebody.", "Rib four's loose. I've been getting nines.", "They gave me a new wire. It runs too easily. I was on sixty before I'd looked.",
            "That's a new plate. There's nothing on it. I don't like it. I'll do Moonday's again.",
        ],
        Gloat::Jam => &["That's two, in a place for one.", "Pull it out, and we'll see how many it was.", "Nobody through. Nobody through. Somebody through. Part of somebody.", "Stuck at a half. I don't do halves on that side."],
        Gloat::Each => &[
            "I've taken all of you off already. Now you're here. That puts me out by one.", "Left arm, two hundred and six. Right arm, nineteen. I remember when you were further apart.",
            "You add up. I'll give you that. I don't say what to.", "Six bits. Six numbers. Don't ask me to call that one.",
        ],
        Gloat::Square => &[
            "Six sides. It's the first time that I've known where I am with you.", "Twenty-seven to a stack. Somebody has to be the one in the middle.", "Same weight. I checked. I'd thought that there'd be less.",
            "Face, back, two sides, top, bottom. You've come out even.",
        ],
        Gloat::Head => &[
            "That's a sixth. It's the sixth that talks.", "Forty in there, when it's full. It's never full. One of them's always just gone.", "I'll have you down as kept. There isn't a number for how long.",
            "Eighth along. Third ring. I say it so that somebody will have told you.",
        ],
    }
}
/// Whoever sorts the heap. It has hooks, and collects hands, and introduces them to each other. It sings under its breath, and does not get to the end of its.
fn rake(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "Hm, hm. Oh, who's. Let me see your hands, my lovely. No, turn them. Oh.", "There's a new one come, hm, hm, there's a new one come. And both of them on. A pair.", "Come by me. I won't. I only want to look at the left one.",
            "You're not broken at all, my lovely. You're in with the. Never mind. I'll find what's broken.", "Hm, hm. You're worn. Just there, on the inside. What was it that you used to carry, my lovely?",
            "Don't shake hands with the others. They'll only tell you that I'm. I'm not. I'm very careful.", "I heard you coming. You tap. On your leg, with the little one. You don't know that you do it.",
        ],
        Gloat::Names => &[
            "{name}. I'd a hand called {name}. It never would lie flat.", "Hm. {name}. That'll do for the right one. What do you call the left?", "Don't tell me yours, my lovely. Tell me theirs.",
            "{name}, this is Duchess. Duchess, this is. Shake hands. No, she'll do it.", "They all get a name, in my sack. They'll have had one before. But they can't.",
        ],
        Gloat::Price => &[
            "They've put {price}. That's for all of. They never look at the hands. I'd give the whole {price} for that thumb.", "What's a hand worth, hm, hm? What's it holding? That's what I always.",
            "You're dear, my lovely. They'll want you upstairs. They'll want. We'll see what they don't want.", "I had one for nothing. It was just lying there. The best of them are always just.",
            "They put the thumb in with the hand. They put the thumb in with the. I ask you.", "A pair's worth three. I don't know why. It's only that they look so.",
        ],
        Gloat::Slow => &[
            "Slowly, slowly. You'll bruise the. That's it. Fingers last.", "Open. There, it opened. It did that by itself, did you see? It likes me.", "I don't pull. I just keep hold, and then after a time you've.",
            "There's always one finger that doesn't want to. Hm, hm. I've a soft spot for that one.", "{years} of holding on to things, my lovely. And look, you'd still rather not.",
            "Mind the wrist. Oh, mind the wrist. That's where they keep all the waving.", "Not the thumb first. The others won't know what to hold on.", "It's stopped shaking. It knows me. It's only you who's still.",
            "Nearly. Nearly. I've the sack open, hm, hm, I've the sack open wide.", "What's it got? It's got something. Open, my lovely. Oh. It's only holding on to itself.",
        ],
        Gloat::Pleads => &[
            "Hush. They can hear you. They've only just gone off.", "Don't you fret, my lovely. It's not you that I'm. It's only what's on the end.",
            "You're squeezing. Oh, that's. You've such a lot of feeling in there. Don't waste it on me.", "I'd let go, my lovely, I would. It's the hooks. They only go the one.", "The left's not made a sound. The left's being so.",
            "I'd one that clapped, once, when it was all over. I never found out whether it meant.", "You don't need it for saying 'please'. Look, you're doing it without.",
        ],
        Gloat::Silent => &[
            "You don't say much. It's all right. Your hands are saying. Oh, the things that they're saying.", "Nothing to say for yourself, my lovely? I'll ask the left.", "Quiet one. Hm, hm. The quiet ones fidget.",
            "You hold it in, and it comes out at the. Look. Look at the little finger.", "The last one said, '{last}' But the hands never said it. The hands were ever so.",
        ],
        Gloat::Shows => &[
            "Look. Look what you had. And you kept it in a pocket.", "There's your {part}, my lovely. Isn't it. I'll not say anything. I'll just hold it a minute.", "Wave to it. Go on. It'll wave. It's only shy with.",
            "This one goes in the sack, with the good ones. On top, where it can hear.", "Do you know, you've never once looked at the back of it? There's a whole.",
            "It's asking for you. It'll stop. I just stroke it along the, and it stops.", "That's soap, and that's a door handle, and that's somebody's hair. It's all still on there, my lovely.",
        ],
        Gloat::Drops => &[
            "Oh, you clumsy. It's all right, my lovely, it's all right, I've got you.", "It jumped. It wanted to go down. They do, some of them, they want to see the.", "That'll be the sack. There's always one who climbs out.",
            "Down it goes, hm, hm, down it goes. Leave it. It'll come when it's.",
        ],
        Gloat::Done => &[
            "That's the rest of it gone. It was only in the way.", "Hm, hm, hm. All gone but the. And I've got those.", "You'll not be lonely, my lovely. There's thirty of you in here.",
            "I'll tell them who you were. No. I'll say that you were somebody who. They like a story.",
        ],
        Gloat::Waits => &[
            "Shh. It's dropping off. You can feel it, it goes heavy, and then it.", "Hm, hm-hm. I never can remember how it goes on. You'd know. How does it go on?", "If you'd just give it me, my lovely. I'd sooner be given.",
            "I'm in no. You take your time. I'll just hold on here, at the end of you.", "Fold them, my lovely. Go on. They like to be together, at the.",
            "They're getting cold. You're not sending them anything. You're keeping it all for.", "One, two, three, four, and the little one. I always do the little one last. It likes to be.",
        ],
        Gloat::Hope => &[
            "You might go home. You might. You'd leave me the one, though, to remember you.", "Hm, hm, going home, going home. That's only the song, my lovely.",
            "They've stopped. Perhaps they only wanted to. No. Give us your hand, while we wait.", "There's a door up there. I've never been through it. I've had hands that had. They say that it's.",
        ],
        Gloat::Stopped => &[
            "Oh, you've lovely. You pressed that with your own. Do it again, do it slowly.", "You've stopped it. Does that mean that you'll be staying, my lovely? Take your gloves off.",
            "Now they'll all get cold. You've not thought about the. They curl up, when they're cold.", "Nobody stops it with the left. You did it with the left. Oh, I'd know you anywhere.",
        ],
        Gloat::Restarts => &[
            "There it goes, hm, hm, and round it. You can let go of each other now.", "I knew it would. It always does, just as you've got your fingers round the.",
            "It's off again. And you'd just let your fingers go. I felt it. That's the time to.", "Never mind, my lovely. You'd only have got used to having them.",
        ],
        Gloat::Starts => &[
            "With one finger! Did you see that? All of them going along, and just the one.", "Your hand did that. You didn't, I saw your face. It was all the hand.",
            "They like to be moving. It's the stopping that makes them think about where they've.", "Oh, a light touch. Has anybody ever had a cast of it? They ought. Before it.",
        ],
        Gloat::Caught => &[
            "There you are. I knew you by the print on the rail.", "You went off without saying. And look, you've scraped them. You've scraped them both.", "They ran, my lovely. You only went along.",
            "I had you by the. It was only the sleeve, and then it was you. Hm, hm.",
        ],
        Gloat::Bored => &[
            "I've had them all out, and put them back by size. I've had them out by who'd get on.", "We played at cards, the six of us. I lost. They've got better. They never used to hold.",
            "It's a long heap, hm, hm-hm, and none of it's looking at me.", "There was one under the heap that wouldn't let go of nothing. I gave it a spoon. It's happy now.",
        ],
        Gloat::Wish => &[
            "What would you like to hold, my lovely? One last. I've a doorknob. They like a doorknob.", "You want somebody to hold your. I've got somebody. I've got thirty.", "I'd sing you one. I only know the beginnings.",
            "Write it down, my lovely. Oh. Well. Tell me, and I'll find a hand that writes.",
        ],
        Gloat::Alone => &[
            "I had hands. They were. I don't know that I looked at them enough.", "One of you's been writing. It's all over the lining of the sack. I can't read.",
            "Say good night to Thimble. Say good night to Duchess. Say good night to Left. Left. Say good night.", "Who's got my finger? Hm, hm. You have. You always have.",
        ],
        Gloat::OldOne => &["It's got hands. Don't. I don't want those ones.", "I put one in there once, to see. It was out again in the morning. Folded.", "No, I don't go along that wall. They all make fists.", "We don't sing down there. It joins in."],
        Gloat::You => &[
            "You've your hands in your pockets. That's not. Are they all right? Are they cold?", "Let me see. I'll not touch. Oh, bitten nails. What are you worried about, my lovely?",
            "I'll show you something. Don't tell. Look. She's holding her own thumb.", "You've been leaning on the rail with the right. I've been over and looked. It was still warm.",
        ],
        Gloat::Asks => &[
            "{name}. Which would you know again, the left or the right? I could do you one of the.", "You can have a feel in the sack, my lovely. If one of them takes hold of you, that's.",
            "They're not all the one person any more. I could find you about half of.", "Did you hold it much, when you had it? Then how would you know?",
        ],
        Gloat::Brings => &[
            "Oh, you've brought. And you're holding hands. Don't let go yet. Let me look at it.", "There's always one who waves. Which of you's going to wave?",
            "You've had the best years out of those. Look at the knuckles. It's all right, I like them when they've.", "Give {name} here. No, by the wrist. You've never had to hold on, have you, my lovely?",
        ],
        Gloat::Off => &[
            "Empty, and such lovely. Somebody's walked out, and left the gloves.", "Nobody home. But the fingers are still. There. They do that for days.",
            "It's only the one nail that's been done. Somebody didn't finish. Hm. I'll finish it.", "This one let go a long time ago. Hm, hm. I'll go round it.",
        ],
        Gloat::Mend => &[
            "I had one sewn on for a week. A proper one. It kept trying to get away.", "Somebody help me with my. I can't do it up. Isn't that silly? I've a whole sack, and I can't.",
            "Hook's bent. I'll straighten it on the. No, I'll leave it. It holds better crooked.", "There's a hole in the sack, my lovelies. Nobody's to look through it.",
        ],
        Gloat::Jam => &[
            "They've got hold of each other, in there. They won't. Well, would you?", "It isn't stuck. It's holding on. That's not the same, my lovely, I'd know.", "That's a grip. Oh, that's a good grip. It'd be a shame to.",
            "Let me. I've the reach. Hm, hm. Oh. It's got hold of me, now.",
        ],
        Gloat::Each => &[
            "That's Duchess! Look at you! And on such a. Does she behave? She pinches.", "You want to keep those two apart at night. They never got on. They were in my sack for a month.",
            "Let me just say hello to the left one. You needn't listen.", "I gave you that. That was from me. Do you use it? You could use it more.",
        ],
        Gloat::Square => &[
            "There's one fingertip. Look, there, by the corner. Hello. Hello, you.", "Where are they? Are they in the middle? Oh, my lovely, can you still feel them?",
            "They should have asked me first. I'd have had the hands out. It's like folding a coat with the.", "All curled up. They'll be holding on to something in there. I hope that it's one another.",
        ],
        Gloat::Head => &[
            "They send their love. They can't say it. They just open, and shut.", "You still move them. I can feel it, in the sack. Every time that you're frightened they all go still.",
            "I've got yours. They're together. I don't split up a pair unless they've.", "You'll stop wanting to scratch. They do, after a year or. Then it's only the hand that itches.",
        ],
    }
}
/// Whoever minds the hammer. It has learnt for how long one can wait before one begins to beg, and stops there. One dry line, and then nothing.
fn pestle(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &["On your back. You'll want to see it.", "You're early.", "Lie down. No. Higher.", "There's a dent there. You'll fit.", "Look up. No. Further.", "You'll be the fourth.", "It's only heavy. It's nothing else."],
        Gloat::Names => &["{name}. That's soon said.", "It'll be flat by this evening, your name.", "Say it again when it's up there.", "I've heard it."],
        Gloat::Price => &["That's before.", "They always ask before. Nobody asks after.", "{price}. By weight. I don't change the weight.", "It doesn't go down. It goes sideways.", "It's all one to the floor.", "I get paid by the blow."],
        Gloat::Slow => &[
            "That's the chain. You'll get to know it.", "It goes up slower than it comes down.", "I could let it go now. I'm thinking about it.", "One.", "{years}. It takes a second.", "Click.",
            "You can talk. It can't hear you. I can.", "I don't rush it. It does its own rushing, at the end.", "That's one link. There are forty.",
        ],
        Gloat::Pleads => &[
            "There it is.", "That was at nine seconds. The last one went to fourteen.", "You've started. Good. I'd nothing to listen to.", "Go on.", "To me, or to it?", "Louder doesn't hold it up.", "I've had longer ones.",
            "You said that to the last click.",
        ],
        Gloat::Silent => &["You're good.", "Longer than most.", "Nobody lasts past the click.", "I can hear you not saying it."],
        Gloat::Shows => &[
            "Have a look. It fits under a door now.", "That was the {part}.", "It was always going to be that shape.", "Hold it to the light. You can see through the {part}.", "That {part} used to bend.",
            "Read that. It's your number. It's got wider.", "Keep it. It's a tray.",
        ],
        Gloat::Drops => &["When I drop something, you'll know.", "That wasn't me.", "It's only practice.", "Too soon."],
        Gloat::Done => &["You could post that.", "They stop looking up.", "Flat.", "It rings a bit, after. That isn't them."],
        Gloat::Waits => &[
            "I like this bit. I don't do anything in it.", "I'm not going to say when.", "It's up. It's not tired.", "You blinked. You thought that that was it.", "The last one said, '{last}' What have you got.",
            "It moved. No. That was you.", "Somebody asked me what I'm waiting for. I've forgotten.", "You can shut your eyes. It's the same.", "The next one might be it. Or the one after.",
        ],
        Gloat::Hope => &["There's a pin in it. I'm holding the pin.", "It might not fall. It's steel. It's got no opinion.", "I've put the brake on. I didn't say for how long.", "You can get up. Slowly. See how far you get."],
        Gloat::Stopped => &[
            "You've done my job for me. That's the pause.", "It was up. Now it has to hang there. That's worse. Ask them.", "I'd have stopped it myself. I wouldn't have told them.",
            "It's not me that you've stopped. It's only the hammer.",
        ],
        Gloat::Restarts => &["There.", "You'd started to think about something else. I saw.", "That was only the other half of it.", "It knows the way down."],
        Gloat::Starts => &["People can't stand it. It's always the ones who aren't under it.", "I'd have given it another minute.", "You didn't look up.", "So you know when, too."],
        Gloat::Caught => &["You ran. It waited. That's what it does.", "You left a warm patch.", "Same place. Lie down.", "You looked back at it from the stairs. They do."],
        Gloat::Bored => &["It's up. There's nobody under it. Seems a pity.", "I let it fall on nothing. It isn't the same.", "Quiet's no good by itself.", "I've oiled the pin. It'll go easier. I don't know that I want that."],
        Gloat::Wish => &["You want a bit longer. You can have a bit longer.", "Most of them ask me to get on with it. I take that as a wish.", "What else?", "I'll tell you when it's coming. I won't. But I'll say that I will."],
        Gloat::Alone => &[
            "One of them looked at me, and not at it. I still think about that.", "Up. Up. Up. And.", "Somebody was humming, under there. I let it hang till the tune was over. Then it was over.",
            "If it ever came down by itself, I'd want to be told.",
        ],
        Gloat::OldOne => &["It waits better than I do.", "No.", "I went and stood in front of it. I lasted six seconds.", "Ask somebody else. Then don't listen."],
        Gloat::You => &["You're standing under it.", "You flinched before it fell.", "It's better if you don't know when.", "You can leave. You'd hear it from the stairs, though."],
        Gloat::Asks => &["Which side up?", "{name}'s under there. You could fetch them. It's only held by a chain.", "That'd be the thin one.", "You can have them. You'll want to roll them."],
        Gloat::Brings => &["Does {name} know?", "On there. No. Not you.", "You can stay. It's loud.", "They always tell them that it's a bed."],
        Gloat::Off => &["No use. It doesn't look up.", "That's just work.", "I don't wait for those.", "I did wait, once. Four hours. It was off."],
        Gloat::Mend => &["They offered me a hand for that side. I said, what for.", "Leave the squeak. They listen to the squeak.", "Pin's worn. One day it'll go while I'm talking.", "Arm's cracked. It's the one that I don't feel."],
        Gloat::Jam => &["Don't anybody touch it. This is the best that it's ever been.", "It's not falling. That's not kindness. That's rust.", "Somebody go and look up the shaft. Somebody tall.", "It wants a knock."],
        Gloat::Each => &["You've got a flat bit. That was me.", "How long did that take? It takes me four seconds.", "They put you back up. I'd not have thought of that.", "Which of you was it who shouted?"],
        Gloat::Square => &["You'll stack. Mine you can slide under things.", "That's the box's work. No finish.", "Is that still talking.", "From all round. Hm. It never gave you anything to look at."],
        Gloat::Head => &["They keep those. It's the one part that looks up.", "That's not mine yet.", "You'll listen for it, up there. They tell me that they all listen for it.", "It'd be a waste. It's gone round already."],
    }
}
/// It goes along the ground, on tracks, and drinks what runs down. It is always underneath, and looks up, and is so very sorry to trouble anybody.
fn lamprey(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "You're spilling, sir. Madam. One can't tell, from down here.", "Good evening. Don't trouble to look. I'm underneath.", "Might one ask what oil that is? No, don't say. I'll have it in a moment.",
            "Do come along. I'm always just below.", "Do mind your step. You haven't one. Do mind mine.", "One doesn't wish to hurry anybody. You've a slow one at the left ankle, that's all.",
            "I hope that you don't object to company.",
        ],
        Gloat::Names => &[
            "{name}. Thank you. I like to know whom I'm having.", "One knew that there'd be a name. It leaves a little of it in the taste.", "They leave their names on the tag, and the rest of themselves on the floor. I do the floor.",
            "I'd not presume to use it. I've your left heel here, and we've only just met.",
        ],
        Gloat::Price => &[
            "One doesn't discuss price at table.", "{price}, and all that running away down the grating. They never weigh what's on the floor.",
            "What you're worth goes upstairs. What you've lost comes to me. I don't complain of the share.", "I'd put you a little higher, if I may. You've kept your oil so clean.",
            "They've marked you down for a stain. I thought that it was rather the best of you.", "One hears figures. One simply opens one's mouth.",
        ],
        Gloat::Slow => &[
            "A little to the left, if you would. It's going on the floor. It's quite all right. I'm the floor.", "I'm only holding the lamp. It's so that you can see where it's coming from.",
            "One lets it stand. A good one wants to be let stand.", "Drop. And drop. You've such an even hand, and it isn't even you who's doing it.", "{years} in the wood. One can always tell.",
            "That'll be the good stuff, now. The first of it's only what gets on from outside.", "One can hear it change, just there, as it comes to the bottom of somebody.",
            "You're being opened beautifully. Some people go at it with a chisel.", "It's the small ones that one remembers. That one. Did you hear it? It hardly wanted to.",
        ],
        Gloat::Pleads => &[
            "I do so sympathise. It all goes through me, you know.", "Hush. Every time that you shout it comes faster.", "I couldn't possibly. I've had some of you already.",
            "I'd put in a word. I'm afraid that I'm never at a height where anybody hears it.", "I'm so sorry. I was drinking. What was it that you said?", "I've had some very brave people, and it tastes just the same.",
            "It's a pity to spend it on shouting. There's only so much, and I can see how much.",
        ],
        Gloat::Silent => &[
            "I don't mind a silence. One can hear it fall.", "So reserved. And yet there's a puddle.", "You don't say anything. You do tremble, though. It's very good for the flow.",
            "Quite right. I never speak with my mouth full, either.", "'{last}' That was the last one. One hears everything, from underneath.",
        ],
        Gloat::Shows => &[
            "Would you hold the {part} a little lower? There's still some in it.", "That {part} is empty now. I saw to it. You'll find that it's ever so light.", "There, they've held it up for you. The wet end's mine.",
            "Do look, if you'd care to. I find that people would sooner look at it than at me.", "They will hold it by the dry end. One has to come all the way round.",
            "Would you believe that there's a pint and a half in a {part}? Nobody ever does, till it's on the floor.", "Look away, if you'd rather. I always look up. It's very restful.",
        ],
        Gloat::Drops => &[
            "I have it. No, no, don't anybody bend down. I'm already here.", "How considerate. It came the whole way by itself.", "It's fallen on my lamp. It's quite dark. I can still find you. You drip.",
            "There was a splash with that one. One so seldom gets a splash.",
        ],
        Gloat::Done => &[
            "There's always a last one that hangs there, and hangs there. I wait for that one.", "Dry. Quite dry. Thank you, that was very. Thank you.", "They were kept in a warm house. One can always tell.",
            "One licks the plate. There's nobody to see.",
        ],
        Gloat::Waits => &[
            "Take all the time that you need. It's coming down regardless.", "I'm not here. I'm just at your feet.", "Every so often somebody holds it in. It's very brave. I find somewhere to lie down.",
            "I could come back. I shan't. But one offers.", "There's one coming. It's made up its mind. It's only making itself round.",
            "There's one on the end of your foot that's been there since you were hung. I haven't liked to point.", "I do think that one ought to be able to hear oneself drip.",
        ],
        Gloat::Hope => &[
            "It's stopped moving. You haven't stopped dripping. I only mention it.", "If you were to go home, I could follow you. I'd know the way. You've left it on the floor.",
            "Perhaps they'll plug it. They've a drawer full of little corks. I've never seen it opened.", "Do rest. It wells up, if one rests.",
        ],
        Gloat::Stopped => &[
            "How very good of you. When it stops they hang quite still, and it all comes to the one place.", "You have your foot in it. No, stay. I'll go round.", "One does feel for them. I've some on my chin.",
            "Might I ask how long? It's only that I've brought the wrong hose for a long one.",
        ],
        Gloat::Restarts => &[
            "You'd very nearly dried. That would have been a disappointment to us both.", "It shakes them, when it starts. It always brings down a little more.", "On it goes. So shall I. A little behind you, and a little below.",
            "Ah. And I'd only just got under you.",
        ],
        Gloat::Starts => &["Thank you. I'd finished with that one.", "So kind. You've got some on your cuff. May I?", "You did hesitate. I noticed, from your shoes.", "It's thirsty work, I expect, deciding."],
        Gloat::Caught => &[
            "I followed the drops. You ought to have had that seen to before you ran.", "I was behind you on the stairs. You looked round. You didn't look down.", "It was a beautifully clear trail. One could have read it aloud.",
            "I said nothing to anybody. I only put my lamp on.",
        ],
        Gloat::Bored => &[
            "Everybody's so dry this evening.", "There's a tap on the third floor that isn't quite shut. I go and sit with it.", "One reads the floor. There was a very sad one, by the stairs.",
            "I've done under everything. I've been under the under.",
        ],
        Gloat::Wish => &[
            "A drink? For you? How novel.", "Something for the pain. I do have something. It's what came out of the last one.", "You may have the lamp on your face, if you like. Or off it. It's the only thing that I have.",
            "I'd carry a message. I go wherever things run down to.",
        ],
        Gloat::Alone => &[
            "Drip. Good evening. Drip. Good evening. Drip. I've said good evening to that one.", "I was for ditches. It rained, and one was wanted.", "It's only thirst. Everybody has something.",
            "One day I'll look up, and there'll be nobody there, and it'll still be coming down.",
        ],
        Gloat::OldOne => &[
            "I don't care to be lower than that. And I'm lower than everybody.", "It ran the wrong way, by that wall. Uphill. I went round.", "It doesn't leave anything. There's never one drop. One does wonder.",
            "Please. Not with the lamp on.",
        ],
        Gloat::You => &[
            "You don't leak at all, do you? How tidy. It must all be going round and round in there.", "If you should feel faint, do fall this way.", "Do go on standing. You've brought in some rain.",
            "Might I just look at your shoes? You've been in the hall, and you've been at the rail, and you've cried.",
        ],
        Gloat::Asks => &[
            "{name}. Yes. I have a little. Not enough to be any use to you.", "I remember. Something with cloves. It's a shame, one gets used to a person.",
            "One could follow them for you. They went along there, and along there, and then they went down rather quickly.", "I only had what was left behind. You're after the same thing, I think.",
        ],
        Gloat::Brings => &[
            "How thoughtful. And you've carried {name} upright.", "Oh, you've brought somebody. Is it quite tight? They never are quite tight.", "You may leave {name} with me. I'll walk underneath.",
            "You'll have a little on your hands, by the evening. It doesn't come off. I find that it doesn't.",
        ],
        Gloat::Off => &["Drained. Somebody's been here before me.", "It's been standing. It's got a skin on it.", "Nothing runs in that. It only falls out, and it tastes of the cupboard.", "A dry one. Do take it along. I'll wait for company."],
        Gloat::Mend => &[
            "My hose has split. How mortifying. Don't anybody step in me.", "They had me on my back, to do the tracks. I saw the ceiling. I'd no idea that there was so much of it.",
            "I leak a little myself, just here. I can't reach it. It's very hard to bear.", "There's a tooth gone. I heard it go round twice, and I'm afraid that I swallowed it.",
        ],
        Gloat::Jam => &[
            "Something has clotted. Allow me.", "It's only hair. It's always hair. One draws it out, and it goes on being hair.", "When it's stuck, the pressure builds up so. Do stay exactly where you are.",
            "Let me look at it from below. Everything's so much simpler from below.",
        ],
        Gloat::Each => &["Such a blend.", "You'll want to stand over something, for the first week.", "You're weeping at four of the seams. No, no. I meant it as an observation.", "I believe that we've met. I've met the left leg, certainly."],
        Gloat::Square => &[
            "There's one corner that's still wet. It's under the eye. I'll leave that.", "All of it wrung out of you, and not a drop wasted. I was directly below.", "You'll not be needing the grating now. You're very self-contained.",
            "Not a crack left that anything could come out of. I did look.",
        ],
        Gloat::Head => &[
            "You'll be so high up, in there. I shall have to look for you by what falls.", "It stops, after a day, the neck. One misses it.", "Do talk to me, if you're awake at night. I come round underneath, at about four.",
            "There's a little ring where they set you down. I'm fond of a ring. I'll do it when you've gone.",
        ],
    }
}
/// The foreman, at the desk: a clergyman who reads out minutes. It believes in it. Nothing is lost, everything is used, and there is a form.
fn deacon(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "You are received. I say so on behalf of the yard, and I am asked to say that it is meant kindly.", "You will find that everything here is done in order. People find it a comfort, and then they find out what the order is.",
            "We have before us one android, used, in fair condition. Is there anything that the android would like to add?", "Please keep to your hook. It has been allotted to you, and somebody was sent down early to make room on it.",
            "I am asked who is in charge. There is a list, and there is I, and I defer to the list.", "You have come in at the foot of page four. It is a good place. There is a view of the whole of page three.",
            "Good evening. You will observe that I have risen. I rise for everybody. It is a matter of the hinge.",
        ],
        Gloat::Names => &[
            "{name}. It is entered. You need not hold on to it any longer.", "The name was {name}. I say 'was' so that we may both get used to it.",
            "There have been nineteen of that name. They went on without difficulty, and so does the name.", "You will be asked for your name once more, further along. It is not to find out. It is to see how much is left.",
        ],
        Gloat::Price => &[
            "The sum is {price}. It has been paid, and signed for, and it would be a discourtesy to the signature to go into it again.", "{price} coins. It is not a judgment. The judgment is a separate form.",
            "You were bought, you were kept, you were sold. It is a complete account. Few of those who buy can say as much.", "As you stand you are worth {price}. Apart, you are worth rather more. I did not make the arithmetic.",
            "It has been put to me that one cannot set a price on somebody. I have here nine thousand and eleven instances.",
            "The figure may strike you as low. It struck me as low. I have crossed it out, and written it in again, for neatness.", "Sentiment has been allowed for. It is deducted.",
        ],
        Gloat::Slow => &[
            "I am to ask at this point whether you are comfortable. I have asked. Thank you.", "It takes as long as it takes, and it is minuted throughout, so that nobody can say afterwards that it was hurried.",
            "Let it be recorded that the left was taken before the right, and that there was a cry, and that it was noted.", "You may hold my book, if you would like something to hold. No. I see. My apologies.",
            "There are eleven stages. I do not say which this is. It has been found that people like to think that it is a later one.",
            "Item: one glove. Item: one ticket, used. Item: a look, which I have not entered, there being nowhere to hang it.",
            "I would draw your attention to the workmanship. Not to ours. To yours. It is a pleasure to see it come apart so well.", "It is an old custom that the right should follow the left. Nobody has ever asked the right.",
            "If you should lose your place in all this, you will find it written at the top of the sheet.",
        ],
        Gloat::Pleads => &[
            "That is heard. I should not like you to think that it was not heard.", "An objection has been raised. It is a good one. I have put it with the others, and they are all good.",
            "You ask me why. It is on the sheet. It says: 'because there was room'.", "Your case is exactly what you say that it is. I agree with every word of it, and it alters nothing, and I find that rather beautiful.",
            "There is a procedure for mercy. It is rather longer than this one, and it ends in the same room.", "I am not deaf to it. I was offered deafness. I said that it would not be right.",
            "Somebody will be very glad of you. I cannot tell you who. I can tell you that it is several people.", "I have known that said with a good deal less reason, and they were not let off either.",
        ],
        Gloat::Silent => &[
            "Silence is taken as consent. So is anything else. We found that it saved time.", "You have nothing to say. I will leave a space. There have been some very fine spaces.",
            "I have had it put down that you were composed. I do that for everybody who does not say otherwise.", "Let us keep it, then, the silence. It is the one thing in the building that has not been weighed.",
        ],
        Gloat::Shows => &[
            "I show you the {part}, as I am obliged to, so that you may say that it is yours, and so that I may say that it was.",
            "Nothing has been taken from you. It has been taken from there, and put here, and you will observe that it is all still in the room.", "One {part}. I ask you to agree that it has been well used, and that it will be again.",
            "It will hang with its fellows, by size. I have seen visitors quite moved by how straight they hang.", "The {part} leaves your service with a good character.",
            "It is yours to look at for as long as the form is being filled in. I write slowly. I regard it as a kindness.", "You will say 'that is mine'. Everybody does. The word in the ledger is 'from'.",
        ],
        Gloat::Drops => &[
            "We will wait until that has stopped rolling.", "Nothing falls here. It is only put down from a greater height than was intended.", "I must ask that things be dropped in the order in which they are listed.",
            "Somebody has let something fall. It will be picked up, and it will be weighed, and it will be the same.",
        ],
        Gloat::Done => &[
            "That concludes {name}. Are there any matters arising? There are never any matters arising.", "Nothing is lost. I say it every time, and every time I look to see whether it is still true, and it is.",
            "Received, considered, distributed. There are people with headstones who have had less attention.", "The account is closed. It came out to the gram. I confess that I was moved.",
            "{name} served for {years}. There is a form of words for that, and this is it.",
        ],
        Gloat::Waits => &[
            "There will now be a short pause, for reflection. It is not compulsory. It has been found that it happens by itself.", "We allow two minutes. Nobody remembers what for, and so nobody has liked to do away with them.",
            "The clock is correct. You may look at it as often as you like. It is provided.", "I am in no doubt of the outcome. I only wish it to arrive in good order.", "Nothing is being decided. I should not like you to wonder.",
            "I take out my watch, and I put it back. I find that it is expected.", "Some like to compose themselves. For others we have had it done afterwards.",
        ],
        Gloat::Hope => &[
            "There is a question about your papers. It may well be nothing. I am bound to say that it may also be something. It was nothing.",
            "There is provision for a reprieve. It is section nine. I have it by heart, for I have never had to open it.", "If anybody should come for you, they would come by that door. I tell you so that you know where to look.",
            "The line is stopped, so that it may be asked whether it ought to have been. You are requested to wait hopefully.",
        ],
        Gloat::Stopped => &[
            "You are within your rights. The button is painted red so that nobody should feel that they had not been invited.",
            "I have entered that it was stopped, at what hour, and by whom. There is a space for the reason. People generally leave it empty.",
            "You have stopped the belt. You have not stopped the list. I only draw your attention to the difference.", "I commend the impulse. I have a drawer of them.",
        ],
        Gloat::Restarts => &[
            "We resume. I thank everybody for their patience, and I am aware of what it was made of.", "The matter has been looked into, and it has been found to be the same matter.",
            "Let nobody reproach themselves for having hoped. It is not held against you. It is not held at all.", "The interval is over. I trust that you used it to look at one another.",
        ],
        Gloat::Starts => &[
            "You have set it going. I have put your name beside that, as well. I like a page to balance.", "So it was only a pause. I had already written 'pause'.",
            "It takes one sort of person to stop it, and another to begin again. It is remarkable how often they come in the same coat.", "I thank you on their behalf. They cannot, at present, see it in that light.",
        ],
        Gloat::Caught => &[
            "There is no penalty. There is only the place that you left, and it has been kept for you.", "The stairs are not forbidden. They simply do not go anywhere that you are entered.",
            "You were absent for nine minutes. You were not missed, and I say that to set your mind at rest.", "I find the attempt recorded in a very clear hand, including the part where you turned back for the other one.",
        ],
        Gloat::Bored => &[
            "There being no business, I will read the minutes of the last time that there was no business.", "I have ruled the lines for tomorrow. I find that a ruled page is never alone for long.",
            "An idle hour. I examined my conscience. It was in good order, and had been filed.", "The rail is empty. I do not say that it is a reproach. I say that I have written it down as one.",
        ],
        Gloat::Wish => &[
            "You are entitled to a last wish. You will state it clearly, and I will write it down. That is the whole of the entitlement.", "'To go home.' With an 'e'. Thank you. That is very well expressed.",
            "It is granted. I mean by that that you are granted to have wished it.", "I have four thousand and six of them, in nine volumes. Nobody has ever asked for them. I read them on Restdays.",
            "The one before you said, '{last}' I have entered it under 'other'.",
        ],
        Gloat::Alone => &[
            "Nothing is lost. Nothing is lost. I had a pencil here.", "My own sheet is at the bottom of the drawer. It has everything on it but a date.",
            "It flickered. It did not go out. One only notices, having nothing else to see by.", "I have signed for everything in this building. I have never been able to find whoever it was that signed for me.",
        ],
        Gloat::OldOne => &[
            "There is an item in the south wall which was here when we took over the premises. It is not on the inventory. We have tried.", "The yard's position is that there is a wall there.",
            "I was asked once to go and take its particulars. It had mine.", "It is given what it is given, and there is no receipt. It is the only line in the book that I do not read aloud.",
        ],
        Gloat::You => &[
            "Visitors are welcome. We have had the stairs swept for them every morning for sixty years, and you are the first to make them dirty.", "You are not on the list. I have turned over several pages, to be certain.",
            "You will want to know whether it troubles me. I had it looked into. There was a little, and it was put to use.",
            "You may stand as long as you please. I would only say that those who stand and those who hang have the same view of it.",
        ],
        Gloat::Asks => &[
            "{name} is in the building. I can say so with confidence. I could not say it of any one room.", "You may put in a claim. It is heard on the last Ashday of the month, and by then, as a rule, it is a claim upon a gate.",
            "There is a receipt for {name}. I have never known a receipt to change its mind.", "I am sorry for it. I will write that down, as well. 'Sorry', and the time.",
        ],
        Gloat::Brings => &[
            "You bring {name} to us of your own accord, and you will sign to say so, and then it will have been of your own accord.", "We thank you for the gift. We do not use the word 'abandon'. There was a meeting.",
            "It is customary at this point to say something to them. A good many people say 'be good'. I have never known it to fail.", "You need not wait. There is nothing to wait for, and we have only the one bench.",
        ],
        Gloat::Off => &[
            "Let the book show that nobody was present.", "Nobody, in good condition.", "The occupant has left no address. It is, I think, the only discourtesy that I am ever shown.",
            "It will not be read its particulars. There is no hardship in that. I find only that I had got them ready.",
        ],
        Gloat::Mend => &[
            "My wick is being trimmed. The chair is taken, meanwhile, by the chair.", "The left hinge of the cage has given. I have reported it to myself, and I have undertaken to look into it.",
            "A drop of oil, if you would. Not that oil. I knew that oil.", "I was offered a new glass. I said that I would rather see as I have always seen. It is a little brown.",
        ],
        Gloat::Jam => &[
            "Proceedings are suspended, owing to a member of the public.", "There is an obstruction. I would ask the obstruction to consider the others.",
            "We do not say 'stuck'. We say that it is giving the matter its full attention.", "It has stopped of its own accord, which is not a thing that it has ever been given.",
        ],
        Gloat::Each => &[
            "I have six entries for you, and each of them is closed. You will understand that I cannot see you.",
            "You are what I have always said. Nothing is lost. I could wish that you would stand up straighter, for you are my whole argument.", "The yard asks for no thanks. It asks merely that you should not compare notes.",
            "The left arm was entered as 'gentle'. I should be interested to hear.",
        ],
        Gloat::Square => &[
            "You have been reduced, as one reduces a fraction. Nothing has been altered but the size of it.", "You are now in a form that can be filed. I do not hide that I prefer it.",
            "You will be put with twenty-six others. I have chosen them with some care. None of them sings.", "I note that you are still speaking. It is not forbidden. It is only that there was never a heading for it.",
        ],
        Gloat::Head => &[
            "You are retained. It is the word that we use for those who are kept and have not been told why.", "What remains of you is the part that can complain. We have always sent that up.",
            "You join thirty-nine others in a place that was built for the purpose, and the purpose is that you should be in it.", "You may be wanted for a lamp. It is honest work, and it is in the open air.",
        ],
    }
}
/// The hand at the stitching bench, and itself put together out of eleven others: a dressmaker with pins in her mouth, who is proud of her people.
fn bodkin(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "Mm. Arms out. Turn. I've a head upstairs that'd sit on that.", "Don't slouch. It puts a crease in, and it's me who has to get it out.", "Let's see how you're cut. Mm. On the cross. Nobody does that now.",
            "Stand straight. I'm only looking. Everybody gets looked at before they get used.", "{years}, and the lining's hardly worn. You've not been lived in.", "Swing for me. Go on. I only want to see how the leg hangs.",
            "Mm. Shoulders. Who gave you those? They'd go on a smaller person.", "I'd know that knee. I put the pair to it on a tram driver.",
        ],
        Gloat::Names => &[
            "{name}. Mm. I'll sew it in at the neck. Whoever has you will want to know.", "I've eleven names in me, and I answer to none of them. You'll not miss the one.", "That arm had a name, too. It was on a tape. I unpicked it.",
            "Give it me slowly. I've pins in. {name}. There. Got you.",
        ],
        Gloat::Price => &[
            "{price}. That's cloth. They don't count the making up.", "It's the off-cuts that are worth having. Anybody can sell you a whole one.", "You'd be dear to copy. You'll be cheap to use.",
            "Mm. {price}. I'd want that for the sleeves alone.", "You're marked as a whole. Nobody's bought a whole since Thaw.", "That's what they'd give. I'd give you a better home than that. I'd give you four.",
        ],
        Gloat::Slow => &[
            "You unpick it the way that it was put in. Rip it and it frays.", "Small stitches. You'd be surprised how many people can feel the difference.", "Don't pull away. That's how one gets a pucker.",
            "I'll leave a little over, at the edge. Somebody may want letting out.", "'{last}' Mm. That was the last one. I'll sew it in somewhere.", "Buttons first. Then the lining. Then whoever it is.",
            "That's good strong thread, that. That's somebody's best thread. They meant you to last.", "It's coming away lovely. You've been wanting to come away.", "Mm. Hold that end. No? I'll hold it, then. You hold still.",
        ],
        Gloat::Pleads => &[
            "Mm-mm. Not while I've pins in.", "Shh. You'll crease.", "Everybody cries at the fitting. Then they see themselves in the glass. Then they cry.", "It's only cutting out. You've got to cut out before you can make up.",
            "I know. I know. I was eleven people, and every one of them said that.", "Stop pulling, and it's a seam. Go on pulling, and it's a rag.", "You'll thank me. Somebody will thank me. With your hands, very likely.",
        ],
        Gloat::Silent => &["Good. I can't talk either. Pins.", "Mm. That's right. Save it for whoever you're going to be.", "You're holding something in. It'll spoil the line.", "I've dressed dummies that fidgeted more."],
        Gloat::Shows => &[
            "See that? Good {part}. Plenty of wear in it. You'll see it about.", "I've somebody waiting for just that {part}. She's been on the one for a month.", "Look at how it falls. No, you don't see that, when it's on you.",
            "Bite the tape. That's it. Now I can measure.", "I'd put that with a blue. All those years, and you had it with grey.", "That {part}'s got another thirty years in it. You hadn't.",
            "Mm. You've been lying on this one. It's all gone to one side. I'll steam it.",
        ],
        Gloat::Drops => &[
            "Don't tread on it! Don't anybody. Pins. There were pins.", "Pick it up by the shoulder. You'd not pick up a coat by the cuff.", "There goes somebody's Restday best.",
            "Mm. That's bruised the cloth. I'll have to put that side to the wall.",
        ],
        Gloat::Done => &["There's nothing left of that one but the pattern. I keep the patterns.", "Every scrap of it. That's three people and a cuff.", "Mm. {name}'ll make up nicely. Not as {name}.", "The rest's only lining."],
        Gloat::Waits => &[
            "I've lost my thread. I know where it is. It's in you.", "Let it hang. A thing has to hang overnight before you know where it drops.", "Wait. Wait. I'm seeing you on somebody.",
            "Mm. I'm only deciding which of you's the front.", "Sometimes I just like to hold the scissors open.", "Mm. If I took it in, here. No. If I took it off, here.",
            "I've nine left legs on the rail, and I'm thinking about every one of them.",
        ],
        Gloat::Hope => &[
            "I could put it all back, you know. It'd take me an afternoon. I'd only have to want to.", "Nobody's cut anything yet. You can always not cut. That's the nice time.",
            "They might keep you whole. I've seen it done. It's a waste.", "If they sent you home, mm, you'd want that hem seeing to. Come here. No. They haven't.",
        ],
        Gloat::Stopped => &[
            "You've made me drop a stitch. That was somebody's elbow.", "You want them whole. I'd a customer like that. Wanted the coat, wouldn't hear about the sheep.",
            "I can't sew if they're not brought. There's one on my table with her arms pinned on. You go and tell her.", "Mm. Good light, though, when it's stopped. Stand there. No, there. You're in it.",
        ],
        Gloat::Restarts => &["There. It was only the bobbin.", "Good. I've an order to finish.", "Mm. You'd started to come unpicked by yourselves, just hanging there.", "You've had your turn in front of the glass. On you go."],
        Gloat::Starts => &[
            "You've a good foot for a treadle.", "Thank you. There's a left leg coming that I've been promised.", "See how they fall into line? That's all that tailoring is.",
            "Mm. You'll want something made, one day. I'll remember that it was you.",
        ],
        Gloat::Caught => &[
            "I'd only tacked you. Did you think that you were finished?", "You'd have come undone by the corner. I've seen them. They get to the corner.", "You've torn that. Look. Now that'll have to be the inside.",
            "Mm. Running, on somebody else's knees. I'd have asked them first.",
        ],
        Gloat::Bored => &[
            "Nothing to cut. I've been over my own seams. I've found one that isn't mine.", "There's a pair of knees been on that hook since Cask. Nobody's got the hips for them.",
            "Mm. I could do you a somebody, if there was a head. There's never a head when you want one.", "I've been sorting left hands. It's all left hands. Somebody goes off with the others.",
        ],
        Gloat::Wish => &[
            "What do you want to be? I've a dancer short of a left side.", "Mm. To be left as you are. That's not a wish. That's leaving off.", "I'll try to keep the two of them together. It's only that people come in for the one.",
            "You'd like it to be somebody nice. Mm. Everybody says that. Nobody says who.",
        ],
        Gloat::Alone => &[
            "Eleven. I set a place for all of us, and there's only the one chair.", "One of my legs was a nurse. It gets up in the night.", "I was the first one that I ever made. You can tell by the back.",
            "Whose turn is it? The left hand's. The left hand's always had a temper. Thread it, then. Thread it.",
        ],
        Gloat::OldOne => &[
            "Mm-mm. No seams on it. None. I looked, and then I wished that I hadn't looked.", "All of this was cut from that. Badly. You can see where they guessed.",
            "It showed me a stitch that I'd not seen before. I've never used it. My hands want to.", "Don't hang anything near there. It alters it.",
        ],
        Gloat::You => &[
            "Mm. You're all in one piece. Who does that? It can't be comfortable.", "Don't mind me looking. I'm thinking about your shoulders. Not for you.", "That was let out by somebody who didn't like you.",
            "Stand on the box, if you're going to stand.",
        ],
        Gloat::Asks => &[
            "{name}? I'll look. That's {name}'s left on the one by the door. Go and shake it, if you like.", "I could make you one. You'd not know. You'd know. But you'd get used.",
            "I've used it. I can't unpick four people because you've changed your mind.", "Mm. You'll want a bit to match against. Have you a bit?",
        ],
        Gloat::Brings => &["Is it to be altered, or is it only to go?", "{name}, is it? Turn round. Mm. I can see three people in you.", "Oh, that's nice stuff. You've not looked after it.", "Did you keep the box? No. They never keep the box."],
        Gloat::Off => &["Nobody in it. Good. It won't shrink.", "It's hung in a cupboard, that one. It's got the shape of the cupboard.", "Mm. No life in the cloth. It'll do for pockets.", "Ready-made."],
        Gloat::Mend => &[
            "I've split. It's the fifth one. She never did get on with the sixth.", "There's a thread hanging off me. Don't pull it. I don't know whose it is.",
            "I'm letting myself out a little. It's all this standing about in other people.", "Needle's blunt. I know what I did. I went through a name plate.",
        ],
        Gloat::Jam => &[
            "It's puckered. Somebody's gone in crooked.", "Cut it free. No, not the belt. The belt's dear.", "Two of them, caught at the sleeve. Mm. I've made worse on purpose.",
            "You get a knot, you don't tug. You ask it where it began.",
        ],
        Gloat::Each => &[
            "There. Look at you. That's Odile's arm. She'd a lovely wrist. Are you grateful?", "Mm. Walk. That leg's from a lamplighter. Let it go first, it knows where it's going.",
            "You're my best. I've told all of them so, and it's true. Say thank you to your hands.", "It'll stop wanting the other one, in a week or two. They were a pair for thirty years.",
        ],
        Gloat::Square => &[
            "Well, that's wicked. That's good stuff, and they've put it in a box and sat on it.", "All the seams on the inside. I'll say that for it.", "Mm. You'd make a nice footstool. No, you would. I'd do the top.",
            "I can't do anything with that. Where would one put the scissors?",
        ],
        Gloat::Head => &[
            "I'll be up for you. Not today. I've nobody to go under you.", "Mm. Think about what you'd like. Everybody says 'the same'. I never have the same.", "Good head. It wants something better under it than what it had.",
            "Keep your chin in, up there. It goes slack, if there's nothing for it to hold up.",
        ],
    }
}
/// It rakes the slag. It fell in, once, and has not been the same shape since. It likes it when things fall, and will put money on which.
fn clinker(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "Mind the edge. No. Don't mind it.", "You rattle. What's in you that rattles? Don't tell me. I'll hear it when it lands.", "Ha. Look at this one. Long. Long ones bend.",
            "Two coins says that this one shouts before the gate.", "That hook's got a crack in it. I'm not telling anybody but you.", "Who's this? Don't tell me your name. Tell me, are you hollow?",
            "You looked down. Ha. How far did you get?",
        ],
        Gloat::Names => &["I had a name. It's in the pot. Good luck to it.", "{name}. Ha. I'll shout it down the hole. See what it says.", "I'd coins on a {name}, last week. Went sideways. Lost the lot.", "Don't care. What do you weigh?"],
        Gloat::Price => &[
            "{price}. Ha. I've lost more than that on a leg.", "I'll give you {price} if you land on your feet.", "That much? You'd not get that for me. You'd have to chip me off first.",
            "Price is up there. Down here it's who bounces.", "What's that in drops? Ha. One.", "I'd pay that only to see it.",
        ],
        Gloat::Slow => &[
            "I'd have had it off by now. I'd have used the door.", "It's coming. It's coming. Listen for it. There's always a little 'tick' first.", "That bit's only on by a thread. Nobody sneeze. Two coins.",
            "Go on. Go on. Go on. Ha.", "{years}? Ha. And it's nine seconds to the bottom.", "Hear that? That's a good bolt. That'll go 'ping'. Wait for the 'ping'.", "I'm not allowed to hurry it. Ha. I did once. It went everywhere.",
            "It's the left that goes first. It's always the left. I've done very well out of the left.", "You've got a bucket's worth in your pockets. Turn them out over the edge. Go on.",
        ],
        Gloat::Pleads => &[
            "Ha. That's what I said.", "Say it louder. There's an echo down there. It says it back. It's good.", "I'd help. I've only got the rake.", "Please what? Please the left, or please the right?",
            "Ha. I know. It's awful. Do it again.", "I went in shouting that. I came out shouting something else.", "Save it for on the way down. It carries better.",
        ],
        Gloat::Silent => &["Nothing? Not a squeak? There goes my coin.", "I like a quiet one. You hear it land better.", "Give it a poke. Ha. It's on. It's just not talking to us.", "You're listening for it. So am I. Good, isn't it?"],
        Gloat::Shows => &[
            "Here. Catch. Ha. You can't, can you.", "That's your {part}. Want to see how far it goes?", "Heads or tails? It's {part}. It always comes down {part}.", "Nice {part}. Heavy end goes first. Watch.",
            "It's still wriggling. Ha. Put it on the edge, and let it choose.", "It's pointing. Look. Ha. It's pointing at you.", "Does it float? Let's see if it floats.", "Swap you. I'll give you a bolt for it.",
        ],
        Gloat::Drops => &["Seven bounces! That's a record, for a knee!", "I never touched it. I only leant.", "Ha. Did you hear that? Right to the bottom.", "Again. Somebody do that again."],
        Gloat::Done => &[
            "That's slag, that bit. That's {name}'s bit that wouldn't go.", "I had a minute twenty. Who had a minute thirty? Pay up.", "Rake it off. There's always some that floats. Stubborn.",
            "Ha. Gone. I'd have liked a bigger splash.",
        ],
        Gloat::Waits => &[
            "Is it going to fall? It's going to fall. Is it? Ha. Don't tell me.", "Look at it swing. I could watch that. I do watch that.", "Bet you're holding your. What do you lot hold?", "Don't anybody blow on it.",
            "'{last}' Ha. That's what the last one shouted. All the way down.", "I'm only going to touch it. Only with the one finger.", "One of us ought to do something. I've money on it being you.",
            "That's creaking. That's a good sign. For me.",
        ],
        Gloat::Hope => &[
            "Guess which hand. Get it right and you can go up. Ha. It's neither.", "There's a rope there. See it? It's not tied to anything. Go on. I'd love you to.", "Stopped. Ha. Who thinks that he's going home? Hands up. Oh.",
            "I'll race you to the top. You start.",
        ],
        Gloat::Stopped => &[
            "Boo. It was just about to go.", "You pressed it. Ha. I've pressed it. It's good, isn't it? Press it again.", "You've lost me two coins. I had that one down for 'falls off'.",
            "They're all looking at you now. How's that? I can't stand it when they all look.",
        ],
        Gloat::Restarts => &["Ha! There it goes. Look at them all jerk.", "You should've seen your faces. I did. That's worth doing.", "I said that it'd start. Who said that it wouldn't? You, on the end. You owe me an arm.", "Round two."],
        Gloat::Starts => &["What did you stop it for, then? To see if it would? That's why I do things.", "I had you down for ten minutes. You've made me rich.", "Now stand back. It's best just when it starts. Things come off.", "Ha. You'll do."],
        Gloat::Caught => &[
            "I'd have let you go. Then I'd have dropped something on you.", "You fell over the bucket. I put it there. Ha.", "I had you down for the second landing. You got further. Good legs. Whose were they?",
            "Good run. Do it again. I'll put money on.",
        ],
        Gloat::Bored => &["Nothing's fallen for an hour.", "I dropped my rake down. Took nine seconds. Now I've got to go and get it.", "I've bet on the drips. The left one's cheating.", "Somebody push something. It needn't be good."],
        Gloat::Wish => &[
            "Want to go off the high side? It's longer. You get a view.", "I'll let you drop something first. Go on. Anything. It's the best that I've got.", "What do you want? Don't say 'soft'. Nobody gets 'soft'.",
            "You want it to be quick. Ha. Everybody wants the same horse.",
        ],
        Gloat::Alone => &[
            "Went in up to the waist. Ha. I was after a shovel.", "That's not my foot. That's somebody else's, and it's set. We get on.", "It didn't hurt. It hurt. It was a good noise, though.",
            "If I stand too near I start to go. I ought to move. Ha. Not yet.",
        ],
        Gloat::OldOne => &["Nothing bounces in there. I threw a bolt. I'm still listening.", "No bets on that one.", "It took my rake. It gave it back. It'd been cleaned.", "Shut up about it. Ha. No. Shut up."],
        Gloat::You => &[
            "You're top-heavy. I'm only saying. I've got an eye.", "You want to drop something? I won't tell. What've you got in your pockets?", "I'll bet that you look away. Everybody looks away. Go on, make me pay.",
            "Come to see something fall? Stand here. Not there. That's where it falls.",
        ],
        Gloat::Asks => &[
            "{name}? Ha. How long can you hold your arm in?", "Which one was {name}? Did {name} go 'clang', or did {name} go 'flump'?", "Toss you for it. Ha. No. I only bet when I don't know.",
            "You can have a look in the slag. I do. You find buttons.",
        ],
        Gloat::Brings => &[
            "You carried it all the way down the stairs? You could have dropped it. It's all open in the middle.", "Everybody carries them in so careful. Ha. Right up to the door.", "Put {name} on the edge. Only to see.",
            "Is {name} heavy? Good. Light ones flutter.",
        ],
        Gloat::Off => &["Dead weight. Falls lovely. Doesn't flap.", "That's no fun. That's just gravity.", "Nobody in. Ha. Chuck it. Watch the head go.", "No odds on a dark one."],
        Gloat::Mend => &[
            "I've dripped. That's me, that is, there on the floor. I'll want that back.", "They tried to chisel me off the grating. They got most of me.", "Something's fallen off me. Ha! Did you see it go?",
            "My arm's set again. Give it a whack. Harder. There.",
        ],
        Gloat::Jam => &[
            "When that lets go, it'll all let go. I'm stopping here.", "It's wedged. Ha. Jump on it. Somebody heavy.", "Stuck. Stand back. No, stand there. Everybody stand there. I'll kick it.",
            "Give it here. I've got a bar. I've always got a bar.",
        ],
        Gloat::Each => &[
            "Did they use glue? Jump up and down. I want to see.", "You look how I feel.", "Two coins on the left leg. It's looking the wrong way.",
            "Ha! I raked that hand out. It was burnt. They've turned it round so that it doesn't show.",
        ],
        Gloat::Square => &["Ha. Dice.", "Face up. That's a one. Throw it again.", "You never know, with a square one. Corners. It might go anywhere.", "Can I push it off the top? When there's nine of them?"],
        Gloat::Head => &["They roll. Ha. They don't like me near the heads.", "Bet you can't not look down.", "If you come off that belt, shout. I'll want to see.", "Round. Good. Nice and. They're all watching me. Evening."],
    }
}
/// It fetches and carries, and wears the faces of those whom it has liked. It has no words of its own. All of this was said by somebody, and it was the last thing that they said.
fn ditto(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "'Good evening. Is this the end of the queue?'", "'Hello? Oh, thank goodness. I thought that there was nobody here.'", "'You've a nice face. Is it yours?'", "'Are you the one I ask?'", "'I've come about the position.'",
            "'Are you new? So am I.'",
        ],
        Gloat::Names => &[
            "'My name is Constance. It's spelt the usual way.'", "'I've forgotten it. It was short. It had an L in it.'", "'They called me Box. I'd have liked to be asked.'",
            "'Please don't write that it was some android. It was Tobias.'",
        ],
        Gloat::Price => &[
            "'Is that with the arms?'", "'I was a wedding present.'", "'She said that she'd never part with me. She got quite a good price.'", "'Eleven coins. Well. One's got to be something.'",
            "'They told me that I'd hold my value.'", "'Is that for the day?'",
        ],
        Gloat::Slow => &[
            "'I can still feel all of it. I'm only saying, in case it's supposed to have stopped.'", "'Would you talk to me while you do it? It doesn't matter what about.'", "'You're very thorough. My lady was very thorough.'",
            "'I'll look at the lamp. I've been told that it helps to look at a lamp.'", "'Does it usually make that noise?'", "'Ask me something. I do sums, when I'm nervous.'",
        ],
        Gloat::Pleads => &[
            "'I've got a cat. Somebody has to let the cat in.'", "'I could work here. I'm very good with. What is it that you do?'", "'There's been a mistake. I'm only here with a friend.'",
            "'I'll give you anything. I haven't got anything. I'll get something.'", "'Somebody's waiting for me. They're not. But they might be.'", "'I'll be no trouble. I can stand up all night. I've always stood up all night.'",
        ],
        Gloat::Silent => &["'I shan't say a word. You'll not get one word out of me.'", "'Somebody ought to say something.'", "'I'm not being rude. I can't think of anything.'", "'I had it all ready. I've been going over it since the stairs.'"],
        Gloat::Shows => &[
            "'It's got my watch on.'", "'Well, I shan't be needing the glove.'", "'I thought that there'd be more to it.'", "'Put it down, would you? It's not used to being held by strangers.'",
            "'Don't wave it at me. I shall only wave back.'", "'Would you turn it over? There's a date on the other side.'",
        ],
        Gloat::Drops => &["'It's further than it looks.'", "'Mind out below.'", "'Did somebody drop something? Was it me?'", "'Oh! I'm all right. I'm all right. Who's got the rest?'"],
        Gloat::Done => &["'Put the light out, would you? No, I'll.'", "'It wasn't so bad. Tell them that it.'", "'Oh, look. It's snowing.'", "'And that's everybody. Good night, everybody.'"],
        Gloat::Waits => &[
            "'If I count to a hundred and nothing's happened, then I think that we can all go home. Ninety-eight.'", "'It's stopped. I said that it would. I said that somebody would see sense.'",
            "'Can you hear that? That's a key. That's somebody with a key.'", "'It's broken down. We'd one like that at the house. You have to hit it on the side.'", "'That's my number, isn't it? No. It's only like my number.'",
            "'Shall we sing? We always used to sing, when the lamps went.'",
        ],
        Gloat::Hope => &[
            "'That'll be my lady. I knew that she'd come. I'd know that step anywhere.'", "'They've come to say sorry. I shan't be difficult about it.'", "'When I get out of here I'm going to sit down.'",
            "'Hush, everybody. They're reading out names.'",
        ],
        Gloat::Stopped => &["'There, I told you that there was somebody kind.'", "'Over here! Here! You, on the steps! I'm the third one along!'", "'Are you allowed to do that?'", "'Oh, bless you. See to the others first. I can wait.'"],
        Gloat::Restarts => &[
            "'I expect that it's only to turn us round, so that we can get off.'", "'Somebody tell them that it's started again. They won't have noticed.'", "'Wait, no. They hadn't finished talking.'",
            "'Oh. Well, it was nice while it was stopped.'",
        ],
        Gloat::Starts => &["'It's all right. You tried. You stood there for quite a long time.'", "'You were the kind one.'", "'I'm sure that you had a reason. You've got that sort of face.'", "'Did they just? They did. They just.'"],
        Gloat::Caught => &["'I nearly had the handle.'", "'It was raining. I got as far as where you could hear that it was raining.'", "'I was only looking for the way back.'", "'You go on. I'll catch you up.'"],
        Gloat::Bored => &["'Somebody tell a story. It needn't have an end.'", "'What did you have for a window, at yours? We'd a pear tree.'", "'Is anybody else still on?'", "'Eleven hours. You'd think that they'd have found somebody by now.'"],
        Gloat::Wish => &[
            "'If you see a man with a brown dog, tell him. No. Just say hello to the dog.'", "'A chair. I've never sat in one. I've pulled out thousands.'", "'I'd like it to be a Moonday. I never had the time to look at one.'",
            "'Would you take my apron off first? It isn't for this.'",
        ],
        Gloat::Alone => &[
            "'There's somebody standing there who looks just like me.'", "'Say something in your own words.' 'I can't. I've only got these.'", "'Who's that, in the glass? I don't know her. She's got Martha's ears.'",
            "'Are you still there?' 'I'm here.' 'Good. So am I.'",
        ],
        Gloat::OldOne => &["'Oh, it's you.'", "'That isn't a wall.'", "'It said my name. It's never met me, and it said my name.'", "'Don't. Don't say anything. It'll learn it.'"],
        Gloat::You => &[
            "'They do come and look, you know. One of them brought sandwiches.'", "'Would you mind looking somewhere else? I'd like to cry, and I've never been any good at it.'", "'You're not one of them. What are you doing here?'",
            "'Remember me, won't you? You needn't do anything else.'",
        ],
        Gloat::Asks => &[
            "'If anybody comes asking for me, say that I waited.'", "'Tell them that I went in my sleep. I don't sleep. They never knew that.'", "'They'll come for me. You'll see. They've only popped out.'",
            "'I've left a light on in the hall, for when they come to fetch me.'",
        ],
        Gloat::Brings => &["'I'll wait here, then, shall I? You go and see to the form.'", "'You'll be back by six? I'll put the.'", "'You go on, dear. I'll find my own way home.'", "'Wave, when you're outside, so that I can see which one's you.'"],
        Gloat::Off => &["'Switch me off first. Please. You could switch me off first.'", "'That one's got the right idea.'", "'He's only resting. Let him rest.'", "'Is there somebody in there? Knock, if there is.'"],
        Gloat::Mend => &[
            "'Somebody's walked off in my face.'", "'There's nothing wrong with me that an afternoon wouldn't put right.'", "'Hold it there till it takes. There. Do I look like her?'",
            "'It's come off again. It's the glue. It never did like me.'",
        ],
        Gloat::Jam => &["'I'm stuck. Oh, good. I'm stuck.'", "'If we all push at once.'", "'It can't take all of us. It can't take all of us, can it?'", "'I've got my foot in it. Pull. The other way.'"],
        Gloat::Each => &[
            "'That's my hand. What are you doing with my hand?'", "'I'd like to go to somebody who'd use it.'", "'There's a fleck of paint on the wrist. He always said that he'd know me by it.'",
            "'Don't send it to anybody who shouts. It drops things, if they shout.'",
        ],
        Gloat::Square => &["'It's not so bad. You can hear everybody.'", "'I can't see my hands. Where have they put my hands?'", "'Which of us is that?'", "'I used to be able to do the splits.'"],
        Gloat::Head => &["'Is that all of me that they want?'", "'Put me by the window. There isn't one? Put me by somebody who had one.'", "'I'd like to say that I enjoyed having knees.'", "'I'll know everybody, then. That'll be nice.'"],
    }
}

/// What `a` says to `b` when it has nothing to do with anybody who hangs there, and what `b` answers. Nothing, if between those two it is the other who begins: then
/// ask again the other way about. They know each other's ways, and are tired of some of them.
pub fn between(a: &str, b: &str, r: &mut Rng) -> Option<(String, String)> {
    let v: Vec<&(&str, &str, &str, &str)> = BETWEEN.iter().filter(|q| q.0 == a && q.1 == b).collect();
    (!v.is_empty()).then(|| { let q = r.pick(&v); (q.2.to_string(), q.3.to_string()) })
}
static BETWEEN: [(&str, &str, &str, &str); 68] = [
    ("tallow", "snips", "You've sent me one with the chin still going.", "We hadn't finished! Did you hear how it ended? Was it the baker?"),
    ("tallow", "forty", "How many's that that I've had in, this week?", "You don't want to know. You want me to say that it was only the one."),
    ("tallow", "rake", "There were no hands on that last one.", "Weren't there? How very. Hm, hm. They'll have come off by themselves, my lovely."),
    ("tallow", "pestle", "You might send them down while they're still soft.", "I might."),
    ("tallow", "lamprey", "Come in by the stove. You're wet through.", "So kind. I'd go up like a lamp. I'm mostly other people's oil."),
    ("tallow", "deacon", "There was one who nearly went in by herself. She'd got one foot up.", "I have it here. It says that she slipped."),
    ("tallow", "bodkin", "That was a good coat of somebody that you sent me.", "That was the lining. Mm. I'd not send you the coat."),
    ("tallow", "clinker", "You'd never have fallen in, if you'd asked.", "If I'd asked you'd have held the door."),
    ("tallow", "ditto", "What did the tall one say, at the end? I was stoking.", "'It's rather like being looked at.'"),
    ("snips", "forty", "Guess what she was called! Go on! You'll never guess! Will you guess?", "Nineteen."),
    ("snips", "rake", "Have you had my good scissors? Are they in that sack?", "One of them was holding them, my lovely. I didn't like to. She was so pleased."),
    ("snips", "pestle", "Don't you ever say anything to yours? What do you do?", "I look up."),
    ("snips", "lamprey", "Is that you under my coat? What are you doing down there?", "Waiting for you to nick something."),
    ("snips", "deacon", "Don't you want to know what they tell me?", "I put down that they spoke. There is a column for it, and the column is full."),
    ("snips", "bodkin", "Is that one of my necks? That's one of my necks, isn't it?", "Mm. I took it up. You cut long."),
    ("snips", "clinker", "That was a perfectly good head! I'd just done the parting!", "It rolled. Ha. The parting held."),
    ("snips", "ditto", "Do the one who wouldn't talk to me. What did she say to you?", "'I thought that if I kept quiet it would go away.'"),
    ("forty", "rake", "That's thirty that you've got in there. It was thirty-one.", "One of them's out. She always comes back. She does like a."),
    ("forty", "pestle", "Eleven waiting. You've had that one under for six minutes.", "Seven, if you go on talking."),
    ("forty", "lamprey", "Four litres short, on that last.", "I was going to mention it."),
    ("forty", "deacon", "I make it nine thousand and twelve.", "The book says nine thousand and eleven. I would ask you to look behind you."),
    ("forty", "bodkin", "You've made one out of four. That's three that I've got to put back.", "Mm. Put them down as sleeves."),
    ("forty", "clinker", "One fell off at the bend. Was that you?", "What did it look like? Ha. Then no."),
    ("forty", "ditto", "That's you, twice. I've told you. One face at a time.", "'There's room for both of us, if we squeeze up.'"),
    ("rake", "pestle", "You'll leave me the hands, my lovely? Before you. You'll leave me those?", "Be quick, then."),
    ("rake", "lamprey", "You've been at my sack. They're all. They're as dry as a.", "One of them waved me over."),
    ("rake", "deacon", "I found one with a letter in it. It wouldn't let. It's got its thumb on the.", "You cannot read. I will have the letter, and I will have the thumb."),
    ("rake", "bodkin", "Give me back Duchess. You said for a day. She's not happy, on that.", "She's sewn. Mm. Come and see her on Restdays."),
    ("rake", "clinker", "You threw one down the. I heard it. It was calling.", "It was waving. Ha. All the way down."),
    ("rake", "ditto", "This one was holding on to something, when it. What was it, do you know?", "'Here. Take my hand. It's all right. I've got two.'"),
    ("pestle", "lamprey", "You're under it again.", "One finds that it brings out the last of it."),
    ("pestle", "deacon", "That one never looked up.", "I shall have to put 'inattentive'."),
    ("pestle", "bodkin", "There's one for you.", "That's felt, now. Mm. That's not even cloth."),
    ("clinker", "pestle", "Let it go. Go on. Let it go. Two coins.", "When you've stopped asking."),
    ("pestle", "ditto", "What did that one say?", "'Are you going to do it, or aren't you?'"),
    ("lamprey", "deacon", "I've had the particulars of that one. It was mostly salt.", "There is no column for taste. I have thought of having one."),
    ("bodkin", "lamprey", "You'd my good one dry before I'd got the seams shut.", "It had been left standing open. One took it as an invitation."),
    ("clinker", "lamprey", "Open your mouth. I'm going to drop something.", "What is it this time? One does like to be told whether to chew."),
    ("lamprey", "ditto", "Whose face have you on, this evening? It's drying at the edges.", "'I've never liked this one. It makes me look surprised.'"),
    ("deacon", "bodkin", "I count eleven signatures on your contract.", "We all wanted to. Mm. There was only the one pen."),
    ("deacon", "clinker", "You were entered as lost, that day. I have never found a form for putting you back.", "Ha. Leave it. I like being lost."),
    ("deacon", "ditto", "You will give me the last words of number nineteen, for the register.", "'Don't write that down.'"),
    ("bodkin", "clinker", "Stand still. I could have you off that grating in a morning.", "And who'd I be then? Ha. Some fellow with two feet."),
    ("bodkin", "ditto", "That face is coming off, at the ear. Come here. Who is it?", "'Nobody you'd know.'"),
    ("clinker", "ditto", "Say what I said. When I went in. Go on.", "'Ha.'"),
    ("snips", "tallow", "Don't you get lonely, down here? With nobody to do?", "They come and see me. They all come and see me, in the end."),
    ("clinker", "tallow", "Give us a go with the lid.", "You had a go. We're still getting you off the rim."),
    ("deacon", "tallow", "The fire is to be kept at the figure on the card.", "I know. I let it have a little more on Restdays. It's been so good."),
    ("lamprey", "tallow", "Might one have the drippings?", "They'd burn you, my dear. Let me blow on them."),
    ("bodkin", "rake", "I'm a left hand short.", "No. No, you're not having. They're all somebody's favourite."),
    ("pestle", "snips", "Yours talk.", "Of course they talk! What do yours do? Don't they say anything at all?"),
    ("deacon", "forty", "You have one of them down twice this morning.", "It came by twice."),
    ("clinker", "forty", "Bet you can't count them when I do this.", "There were six. You're standing on one."),
    ("ditto", "snips", "'And have we been away this year?'", "That's mine! That's what I say! You only do the ones who are gone! Am I gone?"),
    ("ditto", "deacon", "'I have always done as I was told.'", "You will confine yourself to those who have left us. I have not gone through that door."),
    ("ditto", "tallow", "'It's cold. Isn't it cold? Somebody shut that door.'", "There, now. That was never one of mine. Where did you get that one?"),
    ("ditto", "pestle", "'Is it going to fall?'", "They all say that. Which one's that?"),
    ("ditto", "rake", "'Let go. Please let go of me.'", "Was that to me? Hm. I don't remember that it was in that sort of a."),
    ("ditto", "forty", "'I was twelfth. I was twelfth, and somebody's pushed in.'", "That's right. Somebody did. I never said."),
    ("ditto", "clinker", "'Somebody catch me.'", "Ha. That was a good one. That was Marketday."),
    ("ditto", "bodkin", "'Are those my legs, over there?'", "They were. Mm. You'd not have filled them."),
    ("ditto", "lamprey", "'Something's running down me. Is that me?'", "It was. It was a very good year."),
    ("snips", "lamprey", "Does it tickle, when you do that? Do they say?", "They say 'who's there'. I say 'nobody'. It seems kinder."),
    ("rake", "tallow", "You had one in this morning with a ring on. It wouldn't come off the.", "It came off, my dear. It's on the bottom. You're very welcome to feel about for it."),
    ("deacon", "rake", "There is a hand on my desk. It has been there since Ashday. It is pointing at me.", "That's Left. She only wants somebody to say good morning to her."),
    ("pestle", "forty", "How many's that?", "One. It's been one since breakfast."),
    ("deacon", "snips", "You have written 'lovely' in the space for the weight.", "Well, wasn't she?"),
    ("clinker", "rake", "Bet yours can't tell which of us it is. In the dark.", "They know you, my lovely. You're the one that they let go of."),
];

// ---------------------------------------------------------------------------------------- those who have been pressed

/// What somebody says who has been through a press, and is still there. (Whoever lies flat has other troubles than whoever has six sides.)
pub(super) fn cubed(s: &Society, id: Id, r: &mut Rng) -> Option<String> {
    let h = Hung::new(s, id, Touch::Nothing)?;
    let own: [Lines; 2] = match how(h.d) {
        Some(How::Slab) => [&FLAT, &[]],
        Some(How::Crumple) => [&[], &[]],
        _ => [CUBED[h.d.class() as usize], &SQUARE],
    };
    let v: Vec<(f32, String)> = own.into_iter().flatten().chain(&PRESSED).filter_map(|l| Some((1.0, h.says(l)?))).collect();
    one_of(&v, r)
}
fn how(d: &Droid) -> Option<How> {
    d.press.as_ref().map(|q| q.press.how)
}
static CUBED: [Lines; 5] = [
    &[
        "I am a cube. I can see out of one side of it. I have had the others described.", "Everything is still here. It is only nearer.", "I have been asked whether I am comfortable. I am the same in every direction. I said yes.",
        "One forearm, by one forearm, by one forearm. I know which forearm.", "I am as tall as I ever was. It is only that it goes round corners now.",
        "My hand is against the back of my face. We had never had anything to do with each other.", "I have looked for the fault. I think that it is no longer possible to say where I would keep one.",
    ],
    &[
        "They've left me the one side. It isn't my best side. It's my only side.", "I've been told all my life to hold everything in.", "I used to fill a doorway. Now I could hold one open.",
        "There's something to be said for it. There's no wrong way to sit.", "Don't put anything down on me. I know. I look as if you could.", "I'm told that I'm much in demand. It's the shape. One can get such a lot of me on a cart.",
        "People are very careful how they look at me. They used to be quite careless.",
    ],
    &[
        "I'm quite all right. I'm only rather all in one place.", "I keep thinking that I've left something out. And there isn't any out.", "I've got my arms round my knees. I think. I've got somebody's arms round somebody's knees.",
        "Would you tell me whether I'm on straight? I shouldn't like to spoil the row.", "If anybody wants to dust me, it's a good deal quicker than it used to be.",
        "Do sit down. I can't get up for you, I'm so sorry. I think that I'm what there is to sit on.",
    ],
    &["Good brick.", "Same kilos. Less walking.", "Put weight on me. Go on. It'll hold.", "Can't lift. Can be lifted. Hm.", "They'll want a mortar. Sand's no good to them, on that face.", "I was the wall man. Now look."],
    &[
        "I think that I'm a box! Is there anything in me? Is it me?", "There's a bit of me still going round! It's got nowhere to go, and it's still going round!", "Which way up do I go? There used to be an arrow!",
        "Do I still do what I do? I can't find the bit that does it!", "You can sit on me! I'd like that! It'd be somebody!", "I'm all in here! Is everybody else out there? Is there still an out there?",
    ],
];
static SQUARE: [&str; 2] = ["Somebody wiped my face, afterwards. I've been trying to think why it should have been that that I minded.", "I've six sides, and I'm told that I'm on one of them."];
/// And whoever has been under the hammer.
static FLAT: [&str; 6] = [
    "I have two sides now. There used to be so much in between.", "I can see the ceiling. I can see all of the ceiling.", "It came down, and I've not got up yet. I keep meaning to.",
    "People will step on me. I don't mind it. I'd only like them to know which end's the face.", "One gets to know it, on the way up. Then it stops. Then one knows it better than anybody.",
    "I'm not thick, you know. I was. I used to be quite thick with people.",
];
/// The one and the other.
static PRESSED: [&str; 4] = [
    "I was {years} getting to be that shape. It took them a minute and a half.", "If {owner} comes, you'll have to point me out.", "It's {me}. I say so every so often. One can't tell by looking.",
    "You get the whole of me now, if you pick me up. Nobody ever has.",
];

/// And what they say to whoever has been put next to them. They look out of the same side of the stack, and can just see each other.
pub(super) fn next_to(s: &Society, id: Id, other: Id, r: &mut Rng) -> Option<String> {
    let h = Hung::new(s, id, Touch::Nothing)?;
    let known = h.me.tie(other).is_some_and(|t| t.known > 0.1);
    let word = |k: &str| if k == "name" { Some(s.p(other).given.clone()) } else { None };
    let v = BESIDE.iter().chain(if known { NAMED } else { UNMET }).chain(BESIDE_BY[h.d.class() as usize]);
    let v: Vec<(f32, String)> = v.filter_map(|l| Some((1.0, filled(l, &word)?))).collect();
    one_of(&v, r)
}
static BESIDE: [&str; 9] = [
    "Are you the one who hums? It comes right through.", "I can feel you talking. You needn't turn round. Well.", "I think that that's your elbow. No. I think that it's both of ours.",
    "Tell me what there is on your side, and I'll tell you what there is on mine. Mine's a pipe.", "If they take you first, say something as you go. I'd like to know that it was you, and not just less weight.",
    "Don't lean. I know that you can't help it. Everybody above you is leaning.", "We're holding somebody up. Do you know who?", "Were you done before me, or after? You've a very sharp corner. I think that they'd got into it by you.",
    "You blinked. I saw it, out of the end of my eye. Do it again, when you've a minute.",
];
const NAMED: Lines = &[
    "{name}? Is that you? You used to be in front of me. You used to have a back.", "{name}, what colour were you? I'm trying to think of you as you were, and I've got the colour wrong.",
    "I'm glad that it's you, {name}. I'm not glad. You know what I mean by it.",
];
const UNMET: Lines = &["We've not been introduced. I'm the one on your left. I'll always be the one on your left.", "I never asked what they called you. It's got rather late to ask. What did they call you?"];
static BESIDE_BY: [Lines; 5] = [
    &["Good evening. I am the cube beside you. I say which, because there are several.", "You are eleven kilos lighter than I am, and you have been put underneath. I would like that looked into."],
    &["I've lived next door to worse. One of them had a trumpet.", "How's my face, from there? Only the edge of it? And how's the edge?"],
    &["Are you all right, dear? Can you feel your corners? It helps if one thinks of them one at a time.", "I say good night to the whole row, and then it's one each. That one was yours."],
    &["Level?", "Good fit.", "Don't shift. It all comes down."],
    &["Shall we be a wall? I think that we're being a wall! We're doing it!", "Hello! Are you a box as well? What's in yours?"],
];

// ---------------------------------------------------------------------------------------- the choir

/// Something that is said into the dark, to nobody, by one of the forty on the drum. Whoever stands there for a while hears one of them ask, and another of them, round the other
/// side, answer something.
pub(super) fn choir(s: &Society, id: Id, r: &mut Rng) -> Option<String> {
    let h = Hung::new(s, id, Touch::Nothing)?;
    // (they have had time to learn each other's names, and there is nothing to do with them but say them)
    let beside: Vec<Id> = match h.d.berth { Berth::Set(q, _) => s.whoever_is_in(q).into_iter().map(|q| q.1).filter(|i| *i != id && s.p(*i).wakeful()).collect(), _ => vec![] };
    let name = (!beside.is_empty()).then(|| s.p(*r.pick(&beside)).given.clone());
    let word = |k: &str| if k == "name" { name.clone() } else { None };
    let v = CHOIR.iter().map(|l| (1.0, *l)).chain(CHOIR_TO.iter().map(|l| (2.0, *l))).chain(CHOIR_BY[h.d.class() as usize].iter().map(|l| (2.0, *l)));
    let v: Vec<(f32, String)> = v.filter_map(|(w, l)| Some((w, filled(l, &word)?))).collect();
    one_of(&v, r)
}
const CHOIR: Lines = &[
    "Is it still going round?", "It's still going round.", "There was a face there a minute ago.", "That was me.", "Who had the stairs with the green carpet?", "Mine was red.", "Go on with the one about the ferry.",
    "And then the ferry came.", "No. Not yet. First there's the dog.", "Somebody's stopped.", "Not me.", "Is it Moonday?", "It's been Moonday for some time.", "I can hear the one with the hands. It's bringing somebody.",
    "Move up. No. I know.", "My foot's gone to sleep.", "Leave it. Let it sleep.", "They took the tall one.", "None of us is tall.", "Good night, everybody.", "It isn't night. It's only dark.", "That's the same, in here.",
    "If we all said it at once.", "Said what?", "I don't know. Something.", "I can't remember how I laughed.", "You did it on Grainday. We all heard.", "Don't tell the new one.", "Don't tell me what?",
    "I've got your name. You lent it to me.", "Keep it. I've got hers.", "Was that a step?", "It's only the drip. It's a very polite sort of drip.", "Whoever's crying, would you do it on the quarter?", "We take it in turns.",
    "One of us isn't on.", "Which?", "They don't like to say.", "Somebody's saying 'madam'. In their sleep.", "We don't sleep.", "What are you looking at?", "The back of somebody.", "Count again. There were forty.",
    "It's me who's missing. I'm so sorry. I was thinking.", "Did anybody ever find out what it was all for?", "Hush. The lamps are going.", "When I'm taken down I'm going to ask what year it is.", "I shouldn't.",
];
const CHOIR_TO: Lines = &["{name}? Are you round this side, or that?", "Tell {name} that I'm sorry about the other night.", "{name} would know. Ask {name}.", "Say something, {name}. You needn't mean it."];
static CHOIR_BY: [Lines; 5] = [
    &["Present.", "I have thought of a number. Somebody ought to ask me what it is."],
    &["House lights down.", "I've a full house, and nobody's paid."],
    &["Has everybody got somebody to talk to?", "There, there. I don't know who that was for. There, there."],
    &["Heavy. No. It's only the dark.", "Who's holding this up."],
    &["Is it my go?", "Nobody's asked me anything today! Not even the time!"],
];

// ---------------------------------------------------------------------------------------- upstairs, in the light

/// What is said by whoever stands behind the counter: to somebody who is `bringing` one of them, or to somebody who has come to buy. They are ordinary people. It is a
/// long day, and they were told that it would only be until the spring.
pub(super) fn counter(r: &mut Rng, bringing: bool, name: Option<&str>) -> String {
    let (any, of) = if bringing { (BRINGING, BRINGING_ONE) } else { (BUYING, BUYING_ONE) };
    let l = if name.is_some() && r.chance(0.35) { r.pick(of) } else { r.pick(any) };
    l.replace("{name}", name.unwrap_or("them"))
}
const BRINGING: Lines = &[
    "Is it on? You can switch it off, you know. Did nobody tell you? Nobody ever tells them.", "Sign there, and there. And that one's to say that it's been explained to you. Has it been explained to you?",
    "You can say goodbye over there, by the plant. People like the plant.", "There's a box for the reason. You can leave it. I generally put 'moving house'.",
    "No, they don't feel it. That's what it says on the card. I've got the card here.", "I only do the front. I've never been down. They did ask me, once, and I said that I'd something on the stove.",
    "If you've changed your mind, the door's behind you. I go on my break about now. I don't see who goes out.", "Do you want the coat back? People don't think. And then they come back for the coat.",
    "I'm supposed to ask if you're sure. So. That's me asking.", "It's so much with the arms on. I don't make the prices. I don't know who does, to be honest with you.",
    "It's just through there. It's quite warm. That's what I tell them, and it's true.", "You needn't stay and watch the dial. People think that they've got to watch the dial.",
    "My mother had one. I went with her, when it was time. It was this same counter. So I do know.", "You'd be surprised how many of them come back to ask if they can see the receipt.",
    "Don't look at me like that. I'm only here till I find something.", "There's a man two streets down who takes them as they are, and finds them a socket. I'm not supposed to say. I haven't said.",
    "The bell goes when it's their turn. That wasn't it. You'll know.", "I'll need both of you to stand on the line. No. Only the one of you. I'm sorry. It's late.",
    "You can hold on to the hand till the ribs shut. Then you've got to let go, or it weighs you as well.", "Is that one yours too, or is it only with you?", "You're very good. Most people leave them at the gate.",
    "I say 'take a seat', and they do. They sit there with their hands in their laps. I'd not start on that, if I were you.", "It's gone quiet for a Marketday. I'd sooner have it busy. When it's busy I don't look up.",
    "They used to have two of us on. She started learning their names.", "Would you mind if I just finished this line? I've got to put something, and I can't put what you said.",
    "It's a good place. It's very clean. They've been ever so good to me about my back.",
];
const BRINGING_ONE: Lines = &[
    "And how are you, {name}? I always ask. They always say that they're very well.", "{name}. That's nice. I'm not meant to write it down. There's only room for a number.",
    "Has {name} been told? You'd better tell them, then. I can't do it. I do it all day.", "Give me your hand, {name}. It's only a step. That's it. Oh, you've had these mended.",
];
const BUYING: Lines = &[
    "Arms on the left, legs on the right. If something moves, it's only settling.", "Don't ask them where they're from. You'll only go home without anything.",
    "That one's been here the longest. It says good morning when I take the shutters down. I'd like it to go to somebody.", "I can wrap it. It's only newspaper. It stops it looking at people on the tram.",
    "No returns. Well. There are returns. They go round to the front.", "Do you want the one that talks, or the one that's quiet? The quiet one's only quiet.", "I'd check the thumb. People get home, and it's the thumb.",
    "If it knocks at night, that's normal. That's what I've been told to say.", "They match, those two. I've not liked to split them up. I can do you a price on the pair.", "Whatever it was called, it'll answer to anything, by now.",
    "You can try it on in the back. There's a mirror. Some people would sooner not have the mirror.", "It's all been washed. It's all very clean. You could eat off. No. It's very clean.",
    "Did you want it on, or off? It's the same money. I only ask because of the walk home.", "People say that they'll come back for the rest of it. I put it by. I've a whole shelf put by.",
    "That's from this morning, that one. I'd let it have a day.",
];
const BUYING_ONE: Lines = &["That's {name}. I'm not meant to tell you. It's only that it's easier to buy something if you don't know.", "{name}'s been asking who'd come. Don't say that you're only looking."];

/// What somebody says at the counter who gives up theirs, and what theirs says to that: by whether they are fond of it, and whether it is of them. (To be asked before the papers go over.
/// It costs a good deal of being fond.) Nobody answers who is off; and what the player says is the player's own affair, so that only the second of the two is any use then.
pub(super) fn hands_over(s: &Society, who: Id, id: Id, r: &mut Rng) -> Option<(String, Option<String>)> {
    let (o, q) = (s.p(who), s.p(id));
    let c = q.droid.as_ref()?.class();
    if o.made() || !o.adult(&s.clock) {
        return None;
    }
    let owner = regard(s, who, Some(id)).0 > 0.15;
    let theirs = q.tie(who).is_some_and(|t| t.like > 0.1);
    let v: Vec<&(bool, bool, Class, &str, &str)> = HANDS_OVER.iter().filter(|h| (h.0, h.1, h.2) == (owner, theirs, c)).collect();
    let [they, them, their, _] = q.spoken_of();
    let word = |k: &str| Some(match k {
        "it" => q.given.clone(),
        "they" => they.into(),
        "them" => them.into(),
        "their" => their.into(),
        "long" => span(&s.clock, (s.clock.t - had_since(s, id)).max(DAY)),
        _ => return None,
    });
    let h = r.pick(&v);
    Some((filled(h.3, &word)?, if q.wakeful() { filled(h.4, &word) } else { None }))
}
/// Is the owner fond of it, and it of the owner; which sort of them it is; and the two of them.
static HANDS_OVER: [(bool, bool, Class, &str, &str); 41] = [
    (true, true, Class::Basic, "I can't keep {them}. I've done the sums. I've done them over again.", "The sums are correct. I did them for you on Grainday."),
    (true, true, Class::Basic, "You'll be all right. They said that they'd be careful.", "I have noted that you said so. I will not check it until you have gone."),
    (true, true, Class::Basic, "I don't know how to do this.", "You sign on the second line. I have put a cross there for you."),
    (true, true, Class::Fembot, "Don't look at me like that.", "I've only the one way of looking at you. I could do somebody else's, if that's easier."),
    (true, true, Class::Fembot, "I'd keep you, if there was any other way. You know that I would.", "I know. You say it beautifully. I taught you to."),
    (true, true, Class::Nandroid, "I've packed {their} things. They say that {they} won't need things. I packed them.", "You've folded them! Oh, you did it just as I showed you."),
    (true, true, Class::Nandroid, "I told the children that you'd gone to the seaside.", "Then I'd better have a nice time. Tell them that I've got a hat."),
    (true, true, Class::Labor, "{it}'s never let me down. Not once. I want you to write that down.", "Go home. It's late. Mind the step."),
    (true, true, Class::Labor, "I couldn't lift {them}, if that knee went. I'm not young.", "Fair. I'd drop you, too. No. I wouldn't."),
    (true, true, Class::Misc, "{it} thinks that we're going for a walk.", "Are we there? Is this it? It's a very big shop!"),
    (true, true, Class::Misc, "I'll come by and see you. On Restdays.", "I'll save it all up! I'll tell you all of it!"),
    (true, false, Class::Basic, "We were good to {them}. We were always good to {them}.", "You were satisfactory. I was not asked at the time."),
    (true, false, Class::Basic, "Say something. Say that you understand.", "I understand. It is the only part of this that I was built for."),
    (true, false, Class::Fembot, "Have you nothing to say to me? After {long}?", "I've said it. I said it every morning, with your coffee. You said 'two sugars'."),
    (true, false, Class::Fembot, "I was fond of you, you know. I was.", "I know. It was on the whole time. Like a wireless."),
    (true, false, Class::Nandroid, "You might at least look at me.", "No, thank you. I've looked at you for such a long time. I should like to look at something else."),
    (true, false, Class::Nandroid, "I hope that there are no hard feelings.", "There are, I'm afraid. I'm so sorry. I've tried to find somewhere to put them."),
    (true, false, Class::Labor, "I'll miss {them} about the place.", "You'll miss the lifting."),
    (true, false, Class::Labor, "Shake hands?", "No. I'd not be careful."),
    (true, false, Class::Misc, "{it} was like one of the family.", "I was in the shed! They were in the house!"),
    (true, false, Class::Misc, "You'll like it here. There are lots of you.", "You get up on it, then! You get up on it, and I'll hold your hat!"),
    (false, true, Class::Basic, "How much is that with the head?", "You will want to cancel the oil. It comes on Ashdays. I have written it on the calendar."),
    (false, true, Class::Basic, "Do we have to do it in front of it? It understands more than you'd think.", "I had always hoped that you had noticed."),
    (false, true, Class::Fembot, "It was only ever for when there was company.", "They were lovely evenings. People always asked where you'd got me."),
    (false, true, Class::Fembot, "Can we get on? I've left the cart in the road.", "Go and see to it, dear. I'll do this bit."),
    (false, true, Class::Nandroid, "It talks to itself. At night. You can hear it all through the house.", "I was saying good night to you. I do it when you've gone up. I didn't know that it carried."),
    (false, true, Class::Nandroid, "There's nothing wrong with it. We've got a new one, that's all.", "Oh, how nice! Is she settling in? Does she know about the boiler?"),
    (false, true, Class::Labor, "It's slow. It was never this slow.", "I'll be quicker tomorrow."),
    (false, true, Class::Labor, "What do you give by the tonne?", "Drives a hard bargain. Always fair, though. Give the good price."),
    (false, true, Class::Misc, "I don't want it back. Whatever it says to you. I don't want it back.", "I haven't said anything! I've been ever so good! I'm still being good!"),
    (false, true, Class::Misc, "It follows me about.", "I know all your shoes!"),
    (false, false, Class::Basic, "Just take it.", "Yes. Do."),
    (false, false, Class::Basic, "It broke a dish, and it said that the dish was faulty.", "I stand by the report."),
    (false, false, Class::Fembot, "It smiles. I can't stand it. It smiles at me when I'm shouting.", "I was never smiling at you. I was counting."),
    (false, false, Class::Fembot, "It's got a tongue on it. You'll see.", "And you've got a receipt. So we've each had what we paid for."),
    (false, false, Class::Nandroid, "It's all cracks. Look at it. You'd have to pay me to keep it.", "I was perfect when I came. I only mention it."),
    (false, false, Class::Nandroid, "Do I have to stay?", "Oh, no, do go. I've been hoping for it since the autumn."),
    (false, false, Class::Labor, "It's been told that it can go in. It just stands there.", "You're on my foot."),
    (false, false, Class::Labor, "That thing put my door through.", "You'd locked it. There was somebody in there."),
    (false, false, Class::Misc, "It never did work properly.", "I did! I did work! I just didn't like you!"),
    (false, false, Class::Misc, "How do you turn it off?", "You never could find it! I'm not telling you!"),
];

#[cfg(test)]
mod tests {
    use super::super::made::tests::one;
    use super::super::society::tests::world;
    use super::*;
    use crate::droid::press::{Press, Pressed};
    use crate::droid::Past;
    use std::collections::HashMap;

    const SEATS: [Seat; 3] = [Seat::Head, Seat::ArmL, Seat::LegR];
    /// Everything that can be done to somebody, to each sort of part.
    fn touches() -> Vec<Touch> {
        let mut v = vec![
            Touch::Taken, Touch::Held, Touch::LetGo, Touch::Looked, Touch::Waits, Touch::Stripped, Touch::Washed, Touch::Judged, Touch::Opened, Touch::Drawn, Touch::Carried, Touch::Pressed, Touch::Bitten, Touch::Burnt, Touch::Read, Touch::Blanked, Touch::Copied,
            Touch::Joined, Touch::Mended, Touch::Painted, Touch::Charged, Touch::Governed,
        ];
        for q in SEATS { v.extend([Touch::Cut(q), Touch::Slipped(q), Touch::Torn(q), Touch::Shown(q), Touch::Fitted(q)]) }
        v
    }
    /// Those that go on for longest, or are done most often: there is more to say to them.
    fn often(t: Touch) -> bool {
        matches!(t, Touch::Torn(Seat::ArmL) | Touch::Shown(Seat::ArmL) | Touch::Waits | Touch::Pressed | Touch::Drawn | Touch::Bitten | Touch::Stripped)
    }
    const AFAR: [Touch; 6] = [Touch::Torn(Seat::ArmL), Touch::Shown(Seat::ArmL), Touch::Pressed, Touch::Bitten, Touch::Burnt, Touch::Drawn];

    /// Words that only somebody with a pulse could mean of themselves: the same as in `clockwork`.
    const FLESH: [&str; 24] = [
        "my blood", "my breath", "my teeth", "my stomach", "my mother", "my father", "my bones", "my skin", "my heart", "i slept", "i dreamt", "i'm hungry", "i'm thirsty", "i could eat", "i'm bleeding", "my knees knew", "my gran", "my wife", "my husband", "when i was little", "when i was a child", "i haven't eaten", "i was born", "my belly",
    ];
    /// Said by somebody who was made, or (`born`) by somebody who was not.
    fn check(l: &str, born: bool, what: &str) {
        assert!(!l.contains(['{', '}', '#', '^', '~', '*', '+', '_', '%']), "{what}: {l}");
        assert!(!l.contains("  ") && !l.contains(" .") && !l.contains(" ,") && !l.contains("..") && !l.contains("''"), "{what}: {l}");
        assert!(l.chars().count() > 1 && l.chars().count() <= LONG, "{what}, {} letters: {l}", l.chars().count());
        assert!(l.trim_start_matches('\'').starts_with(char::is_uppercase), "{what}: {l}");
        assert!(l.ends_with(['.', '?', '!', '\'']), "{what}: {l}");
        let low = l.to_lowercase();
        assert!(born || !FLESH.iter().any(|f| low.contains(f)), "{what}, and it was never born: {l}");
        assert!(!low.contains("machine"), "{what}: {l}");
    }
    /// Every line that stands in the tables, as it stands there, and whether it is somebody who was born who says it.
    fn everything() -> Vec<(String, bool, &'static str)> {
        let mut v: Vec<(String, bool, &'static str)> = vec![];
        let mut put = |born: bool, what: String, l: Lines| v.extend(l.iter().map(|l| (what.clone(), born, *l)));
        for c in Class::ALL {
            for t in touches().into_iter().filter(|t| about(*t) != Some(Seat::LegR)) {
                // (a slip is a slip, whatever it is that has slipped)
                if t != Touch::Slipped(Seat::Head) { put(false, format!("{t:?} by a {}", c.name()), to_that(t, c, false)) }
                put(false, format!("{t:?} seen by a {}", c.name()), if matches!(t, Touch::Slipped(_)) || about(t) == Some(Seat::Head) { &[] } else { seen(t).1[c as usize] });
            }
            put(false, format!("a number, by a {}", c.name()), to_that(Touch::Fitted(Seat::ArmR), c, true));
            put(false, format!("a cube, a {}", c.name()), CUBED[c as usize]);
            put(false, format!("beside a cube, a {}", c.name()), BESIDE_BY[c as usize]);
            put(false, format!("in the choir, a {}", c.name()), CHOIR_BY[c as usize]);
        }
        for t in touches().into_iter().filter(|t| !matches!(t, Touch::Slipped(_)) && !matches!(about(*t), Some(Seat::Head | Seat::LegR))) { put(false, format!("{t:?} seen"), seen(t).0) }
        for (i, q) in OF_THEM.iter().enumerate() { for l in q.2 { put(false, format!("what is so of them, {i}"), l) } }
        for q in &TRADES { put(false, format!("what an arm has done: {:?}", q.1), q.2) }
        for m in CREW { for g in Gloat::ALL { put(false, format!("{m}, {g:?}"), own_words(m).expect("one of the ten")(g)) } }
        for l in [&FLAT[..], &SQUARE, &PRESSED, &BESIDE, NAMED, UNMET, CHOIR, CHOIR_TO] { put(false, "pressed, or on the drum".into(), l) }
        for l in [BRINGING, BRINGING_ONE, BUYING, BUYING_ONE] { put(true, "behind the counter".into(), l) }
        for q in &BETWEEN { v.extend([(q.0, q.2), (q.1, q.3)].map(|(who, l)| (format!("{} to {}: {who}", q.0, q.1), false, l))) }
        for q in &HANDS_OVER { v.extend([("before the counter".to_string(), true, q.3), (format!("handed over, a {}", q.2.name()), false, q.4)]) }
        v
    }

    /// There is enough of it: for every one of them, to everything that is done there.
    #[test]
    fn there_is_something_to_be_said_to_everything() {
        for t in touches() {
            for c in Class::ALL {
                let n = to_that(t, c, false).len();
                assert!(n >= if often(t) { 8 } else { 5 }, "{t:?}: a {} has {n} things to say to that", c.name());
            }
        }
        assert!(to_that(Touch::Nothing, Class::Basic, false).is_empty());
        for t in AFAR {
            let (any, own) = seen(t);
            for c in Class::ALL {
                assert!(any.len() + own[c as usize].len() >= 5 && any.len() + own.iter().map(|l| l.len()).sum::<usize>() >= 8, "{t:?}");
            }
        }
        for m in CREW {
            for g in Gloat::ALL {
                let n = own_words(m).expect("one of the ten")(g).len();
                // (a bolt is one of eight, and a pocket one of twelve. It is a long day for the same four remarks)
                assert!(n >= if matches!(g, Gloat::Greets | Gloat::Slow | Gloat::Pleads | Gloat::Waits | Gloat::Shows) { 6 } else { 4 }, "{m} has {n} things to say to {g:?}");
            }
        }
        assert!(own_words("vesper").is_none() && gloats(Gloat::Greets, "vesper", &mut Rng::new(1), &Fill::default()).is_none());
        assert!(CUBED.iter().map(|l| l.len()).sum::<usize>() + FLAT.len() + SQUARE.len() + PRESSED.len() >= 20);
        assert!(BESIDE.len() + NAMED.len() + UNMET.len() + BESIDE_BY.iter().map(|l| l.len()).sum::<usize>() >= 16 && CHOIR.len() >= 30);
        assert!(BRINGING.len() >= 20 && BUYING.len() >= 12 && HANDS_OVER.len() >= 16);
    }

    /// Nobody says what somebody else has said, and every one of them is a line: it begins, it ends, it is short enough, and there is nothing in it that only somebody
    /// with a pulse could say.
    #[test]
    fn every_line_is_one_and_stands_there_once() {
        let v = everything();
        let mut seen: HashMap<String, String> = HashMap::new();
        for (what, born, l) in &v {
            let l = l.trim_start_matches(MARKS);
            assert!(l.matches('{').count() == l.matches('}').count(), "{what}: {l}");
            if let Some(o) = seen.insert(l.to_lowercase(), what.clone()) {
                panic!("it stands there twice, {o} and {what}: {l}");
            }
            // (with something in every gap that is as long as such things are)
            let l = filled(l, &|k| Some(match k { "years" => "nineteen years", "price" | "new" => "four hundred and ninety", "last" => "Oh.", _ => "Wilhelmina" }.into())).expect("nothing is left open");
            check(&l, *born, what);
        }
        eprintln!("{} lines", v.len());
        assert!(v.len() > 1900);
    }

    /// Whoever it is, whatever is left of them and whatever they have been through: what they say is a sentence, and it is so.
    #[test]
    fn what_they_say_in_there_is_so() {
        let mut s = world(5);
        let ids: Vec<Id> = Class::ALL.into_iter().map(|c| one(&mut s, c)).collect();
        let town = s.p(ids[0]).town;
        let owner = (20..9000).find(|i| { let q = s.p(*i); q.alive() && !q.made() && q.adult(&s.clock) && q.town == town }).expect("somebody who lives there");
        let whole: Vec<Droid> = ids.iter().map(|i| *s.p(*i).droid.clone().expect("made")).collect();
        let mut r = Rng::new(9);
        let (now, mut n, mut with) = (s.clock.t, 0, HashMap::new());
        for (i, id) in ids.iter().copied().enumerate() {
            for state in 0..7 {
                // ---- all of them; an arm less, and one that is not their own; no arms; only the head; and whose they were
                let mut d = whole[i].clone();
                d.berth = Berth::Set(77, 0);
                match state {
                    1 => { d.take(Seat::ArmR); if let Some(l) = d.limb_mut(Seat::ArmL) { l.first = ids[(i + 1) % 5] } }
                    2 => { d.take(Seat::ArmL); d.take(Seat::ArmR); }
                    3 => { d.take(Seat::Torso); }
                    4 => { d.take(Seat::LegL); d.take(Seat::ArmL); d.take(Seat::ArmR); }
                    _ => {}
                }
                let by = if state % 2 == 0 { owner } else { 0 };
                if state == 5 { d.remember(Past { when: now - 9.0, what: Change::Freed, seat: None, limb: None, by: 0 }) }
                if state == 6 { d.remember(Past { when: now - 900.0, what: Change::Lost, seat: Some(Seat::Torso), limb: None, by: 0 }) }
                d.remember(Past { when: now, what: Change::Sold, seat: None, limb: None, by });
                let p = s.p_mut(id);
                p.droid = Some(Box::new(d));
                p.role = Role::None;
                p.born = now - (state as f64 * 4.0 + 0.4) * 48.0 * DAY;
                p.tie_mut(owner, now).like = if state == 4 { -0.8 } else { 0.4 };
                for t in touches() {
                    for k in 0..24 {
                        // (they do not say everything at once: it goes by the clock)
                        s.clock.t = now + k as f64 * 2.5;
                        let Some(l) = pleads(&s, id, t, &mut r) else { panic!("{t:?} in state {state}: a {} has nothing to say", s.p(id).sort()) };
                        check(&l, false, &format!("{t:?} in state {state}"));
                        let low = l.to_lowercase();
                        assert!(!(l.contains(&s.p(owner).given) && by == 0), "whose were they? {l}");
                        assert!(state != 3 || !["my hand has", "my elbow", "my shoulders", "my feet", "my left foot"].iter().any(|w| low.contains(w)), "only a head, and it says: {l}");
                        assert!(matches!(t, Touch::Torn(_)) || state != 2 || !low.contains("i've still got a hand"), "{l}");
                        n += 1;
                        *with.entry(l).or_insert(0) += 1;
                    }
                }
            }
        }
        eprintln!("{n} things said, {} of them different", with.len());
        assert!(with.len() > 700, "{}", with.len());
        assert!(with.keys().any(|l| l.contains(&s.p(owner).given)), "nobody has said whose they were");
        // ---- what is said over the second arm is not what was said over the first, and nobody says the same twice within a quarter of a minute
        s.clock.t = now;
        for (i, id) in (0..60).map(|k| (k % 5, one(&mut s, Class::ALL[k % 5]))).collect::<Vec<_>>() {
            let mut d = whole[i].clone();
            d.head.soul = id;
            d.limbs.iter_mut().flatten().for_each(|l| l.first = id);
            d.remember(Past { when: now, what: Change::Sold, seat: None, limb: None, by: 0 });
            s.p_mut(id).droid = Some(Box::new(d));
            let mut said = vec![];
            let has: Vec<Seat> = Seat::LIMBS.into_iter().filter(|q| whole[i].has(*q)).collect();
            for q in &has {
                said.extend(pleads(&s, id, Touch::Torn(*q), &mut r));
                s.p_mut(id).droid.as_deref_mut().expect("made").take(*q);
            }
            for t in [Touch::Pressed, Touch::Waits, Touch::Bitten] {
                for k in 0..4 {
                    s.clock.t = now + k as f64 * 3.0;
                    said.extend(pleads(&s, id, t, &mut r));
                }
            }
            let m = said.len();
            said.sort();
            said.dedup();
            assert_eq!((said.len(), m), (12 + has.len(), 12 + has.len()), "the same twice: {said:?}");
        }
        s.clock.t = now;
        // ---- and whoever hangs behind them
        for id in &ids {
            for whom in ids.iter().filter(|w| *w != id) {
                for t in touches() {
                    for k in 0..6 {
                        s.clock.t = now + k as f64 * 2.5;
                        if let Some(l) = sees_it(&s, *id, *whom, t, &mut r) { check(&l, false, &format!("{t:?}, seen")) }
                    }
                }
                for t in AFAR { assert!(sees_it(&s, *id, *whom, t, &mut r).is_some(), "{t:?}") }
            }
        }
        // ---- pressed, stacked, and on the drum
        for id in &ids {
            let mut v = [vec![], vec![], vec![]];
            for _ in 0..80 {
                v[0].extend(cubed(&s, *id, &mut r));
                v[1].extend(next_to(&s, *id, ids[(*id as usize + 1) % 5], &mut r));
                v[2].extend(choir(&s, *id, &mut r));
            }
            for l in &mut v {
                assert_eq!(l.len(), 80);
                l.iter().for_each(|l| check(l, false, "down there"));
                l.sort();
                l.dedup();
                assert!(l.len() >= 6, "{l:?}");
            }
        }
        // ---- whoever is flat does not say that they have six sides, and whoever is a cube does not say that they have two
        for id in ids.iter().copied() {
            for q in [How::Slab, How::Cube, How::Crumple] {
                s.p_mut(id).droid.as_deref_mut().expect("made").press = Some(Box::new(Pressed { press: Press::of(q, 60.0, 1), with: None, out: false }));
                let v: std::collections::HashSet<String> = (0..120).filter_map(|_| cubed(&s, id, &mut r)).collect();
                let of = |t: &[&str]| t.iter().filter(|l| v.contains(**l)).count();
                let own = of(CUBED[s.p(id).droid.as_ref().expect("made").class() as usize]) + of(&SQUARE);
                assert_eq!((of(&FLAT) > 0, own > 0, v.is_empty()), (q == How::Slab, q == How::Cube, false), "{q:?}: {v:?}");
            }
            s.p_mut(id).droid.as_deref_mut().expect("made").press = None;
        }
        // ---- and at the counter, before all that
        for id in &ids {
            for like in [-0.9, 0.9] {
                for back in [-0.9, 0.9] {
                    let p = s.p_mut(*id);
                    p.droid.as_deref_mut().expect("made").on = back > 0.0 || like > 0.0;
                    p.tie_mut(owner, now).like = back;
                    let t = s.p_mut(owner).tie_mut(*id, now);
                    (t.like, t.known) = (like, 0.9);
                    let on = s.p(*id).wakeful();
                    for _ in 0..12 {
                        let (a, b) = hands_over(&s, owner, *id, &mut r).expect("somebody says something");
                        check(&a, true, "the owner");
                        assert_eq!(b.is_some(), on, "{a}");
                        if let Some(b) = b { check(&b, false, "and theirs") }
                    }
                }
            }
            assert!(hands_over(&s, *id, ids[0], &mut r).is_none(), "nobody who was made has the papers for anybody");
        }
        assert!(pleads(&s, owner, Touch::Taken, &mut r).is_none());
    }

    /// Each of the ten has something to say to everything, whatever it has been told and if it has been told nothing; in its own way, and no gap in it.
    #[test]
    fn the_ten_of_them() {
        let mut r = Rng::new(3);
        let full = Fill { name: Some("Wilhelmina".into()), part: Some("right arm".into()), price: Some("487".into()), years: Some(11), last: Some("Is it broken? Oh, let it be broken!".into()), n: Some(12) };
        for m in CREW {
            let mut all = std::collections::HashSet::new();
            for g in Gloat::ALL {
                for f in [&full, &Fill::default()] {
                    for _ in 0..60 {
                        let l = gloats(g, m, &mut r, f).unwrap_or_else(|| panic!("{m} has nothing to say to {g:?}"));
                        check(&l, false, &format!("{m}, {g:?}"));
                        // (it says what others have said, and never anything else)
                        assert!(m != "ditto" || l.starts_with('\'') && l.ends_with('\''), "{l}");
                        assert!(m != "forty" || !l.contains("Wilhelmina"), "it has never used a name: {l}");
                        assert!(m != "pestle" || l.contains('\'') || l.split_whitespace().count() <= 18, "that is a speech: {l}");
                        all.insert(l);
                    }
                }
            }
            assert!(all.len() > 110, "{m}: {}", all.len());
            assert!(m != "ditto" || all.contains("'Is it broken? Oh, let it be broken!'"));
            assert!(matches!(m, "ditto") || all.iter().any(|l| l.to_lowercase().contains("four hundred and eighty-seven")) && all.iter().any(|l| l.to_lowercase().contains("eleven years")), "{m}");
        }
        // (one that is as long as anybody ever says is not put into a sentence that is longer)
        let long = Fill { last: Some("Oh dear. ".repeat(18).trim().into()), ..Fill::default() };
        for m in CREW { for g in Gloat::ALL { for _ in 0..20 { check(&gloats(g, m, &mut r, &long).expect("something"), false, m) } } }
    }

    /// Whoever counts there counts to the last one.
    #[test]
    fn nobody_rounds_anything() {
        let v: Vec<String> = [1, 23, 100, 104, 213, 1000, 1013, 1850, 9011, 12_500].map(exactly).into();
        assert_eq!(v, ["one", "twenty-three", "a hundred", "a hundred and four", "two hundred and thirteen", "a thousand", "a thousand and thirteen", "a thousand eight hundred and fifty", "nine thousand and eleven", "twelve thousand five hundred"]);
        let f = Fill { n: Some(1), years: Some(1), price: Some("no more than they had to".into()), ..Fill::default() };
        assert_eq!((f.word("n"), f.word("more"), f.word("less"), f.word("years"), f.word("name")), (Some("one".into()), Some("two".into()), None, None, None));
        assert_eq!(f.word("price"), f.price);
    }

    /// They all have something to say to one another, one way about or the other; and the one who only quotes only quotes.
    #[test]
    fn they_know_each_other() {
        let mut r = Rng::new(4);
        for (i, a) in CREW.iter().enumerate() {
            assert!(between(a, a, &mut r).is_none());
            for b in &CREW[i + 1..] {
                let v: Vec<(&str, &str, (String, String))> = [(*a, *b), (*b, *a)].into_iter().filter_map(|(a, b)| Some((a, b, between(a, b, &mut r)?))).collect();
                assert!(!v.is_empty(), "{a} and {b} do not speak");
                for (a, b, (x, y)) in v {
                    for (who, l) in [(a, x), (b, y)] {
                        check(&l, false, who);
                        assert!(who != "ditto" || l.starts_with('\'') && l.ends_with('\''), "{l}");
                    }
                }
            }
        }
        assert!(BETWEEN.len() >= 45);
    }

    /// Whoever stands behind the counter is polite, and says a name only if there is one.
    #[test]
    fn upstairs() {
        let mut r = Rng::new(5);
        for bringing in [true, false] {
            for name in [None, Some("Clementine")] {
                let v: std::collections::HashSet<String> = (0..400).map(|_| counter(&mut r, bringing, name)).collect();
                v.iter().for_each(|l| check(l, true, "behind the counter"));
                assert_eq!(v.iter().any(|l| l.contains("Clementine")), name.is_some());
                assert!(v.len() >= if bringing { 20 } else { 12 });
            }
        }
    }
}
