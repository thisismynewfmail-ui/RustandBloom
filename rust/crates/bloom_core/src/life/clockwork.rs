//! Those who were made, in conversation: what they say of themselves and of what has been done to them, and what people say to
//! them and about them.
//!
//! The words are in `life/cogs.rs`, and what is peculiar to each model in `life/makes.rs`. Here is worked out whose words they
//! are and what is so ([`Case`]): which arm is missing and whose this one was, how much there is left in the cell, what it has
//! been set into, by whom and how long ago, and what it has seen from there; so that a line can say *since the spring* and
//! mean it. And how a voice box sounds that is no longer what it was ([`voice`]).
//!
//! What one of them has in mind about itself, and nobody else would have written down, is its [`Gist`]: where it was when it
//! last gave that a thought, and who put it there; and what it has been promised. A promise is kept when what was promised
//! is so, and broken when the day has gone by and it is not. Either is remembered, and trusted or not trusted for.
//!
//! Nothing here happens because something else has ([`Stage::notions`]). Once a second each of them takes a look at itself;
//! whatever is not as it was is on its mind until it has said so, or there was nobody to say it to. So it does not matter
//! who took the arm off, or by what door they came in.
//!
//! What the player can ask of one, and what comes of it, is in `life/coax.rs`.

use super::cogs::{self, Pool};
use super::dealings::{self, Dealing};
use super::item::How;
use super::live::*;
use super::makes::{self, Manner};
use super::mind::Goal;
use super::person::{Id, *};
use super::say::{art, count, whom};
use super::society::Society;
use super::stage::*;
use super::talk::{cap, Say, Topic};
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::civ::own::machina;
use crate::civ::style::*;
use crate::droid::{book, names, Berth, Change, Class, Droid, Go, Limb, Past, Seat};
use crate::genome::Pheno;
use crate::rng::{hash, Rng};
use crate::time::{Clock, DAY, HOUR};
use crate::world::berths::{self, Trade};
use crate::world::props::p as prop;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

macro_rules! cogs {
    ($($(#[$doc:meta])* $id:ident),* $(,)?) => {
        /// What is meant, when it has to do with being one of them, or with one of them.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Cog { $($(#[$doc])* $id),* }
        impl Cog {
            pub const ALL: &'static [Cog] = &[$(Cog::$id),*];
        }
    };
}
cogs! {
    // ---- what anybody says, each of them in its own way
    Hello, Bye, Work, Small, Weather, Mood, Dream, Thanks, Yes, No, Sorry, Laugh, Joke, Praise, Comfort, Insult, Town,
    /// whom it is with, and what they are like
    House,
    /// a hand on the shoulder: glad of it, or not
    Touched, Shrunk,
    Fear, Pain, Yield, Threat, Beg, Pray, Lonely, Mutter, Held, Plead, Collared, Adrift,
    /// made fast to something out in the open
    Tied,
    // ---- what is the matter with it just now
    /// there is not much left in the cell; or it is being filled
    Low,
    /// a part that will not answer
    Limp, Burning,
    /// it is over, and it is not over
    Haunted,
    /// with a weapon pointed at it
    Covered,
    // ---- what has just been done to it
    Woken,
    /// about to be switched off
    Dark,
    /// a part has come off
    Shed, Fitted, Mended,
    /// picked up; let out of the bag; put down; put into something; thrown, or kicked
    Lifted, Aired, Dropped, PutIn, Rolled,
    Sold, Freed,
    /// a promise, one way or the other
    Kept, Broken,
    // ---- what it is like to be it
    /// a part that is not its own; one that is not there; and all of it not what it was
    Strange, Missing, Worn,
    /// from wherever it has been set
    Placed, InHand, InBag,
    /// would you take me down
    Down,
    /// it ought to be somewhere else; and it is back
    Torn, Back,
    /// with a price on it
    Ticket,
    /// it would not take much, and it has noticed; it has gone along, and is where it has never been; and that is the yard, over there
    Door, Abroad, Yard,
    /// its own arm, on somebody else, or in somebody's hand; and somebody's, that would do
    Mine, Spies,
    /// on top of somebody else's body
    Astride,
    /// it has been promised something, and nothing has come of it yet
    Owed,
    // ---- asked (`coax`)
    Who, Make, Whose,
    /// whose arm is that; and what became of the other one
    Story,
    Before, Hurts, Want, Come, Stay, Quiet,
    /// told that something will be done for it
    Vowed,
    /// what it makes of the Husbandry's
    Machines,
    /// a kind word that went in, and one that did not; an unkind one
    Praised, Shrugged, Stung,
    /// threatened: it does as it is told, or does not
    Cowed, Defied,
    /// given a reason
    Sway,
    /// told something that it can make nothing of
    Puzzled,
    // ---- over a counter: what there is; hold still; a bed; and something that is for it
    Serve, Tend, Lodge, Gift,
    /// somebody would pay it, and not whoever has its papers, for there is nobody who has them
    Hired,
    // ---- to one another, when nobody is by who was born
    Aside, Kindred,
    // ---- what people say: to a thing, and to somebody
    Order, Civil,
    /// caught sight of one; and of one that is only a head, in a lamp
    Eyed, Head,
    /// about them all; about one's own; from whoever had its place before it
    Of, OfOurs, Envy, Pity,
    /// a child, to the one in the house
    Child,
    /// would you sell it: so much; or no
    Seller, Selling,
    /// to one that has done something for them; and to one that they have done something to
    Owing, Amends,
    /// there are two of it (`double`); and what people say to one of two
    Twin, Which,
    /// it has hung in the scrap works, and has come out; and what one of theirs is told that has said no: that there is such a place (`mill`)
    Been, Warned,
}
impl Cog {
    /// Is it something that people say, and not they?
    pub fn folks(self) -> bool {
        matches!(self, Cog::Order | Cog::Civil | Cog::Eyed | Cog::Head | Cog::Of | Cog::OfOurs | Cog::Envy | Cog::Pity | Cog::Child | Cog::Seller | Cog::Selling | Cog::Owing | Cog::Amends | Cog::Which | Cog::Warned)
    }
    /// Is it only talk, to pass the time? A labour robot does that once in an hour.
    fn chat(self) -> bool {
        matches!(self, Cog::Hello | Cog::Bye | Cog::Work | Cog::Small | Cog::Weather | Cog::Mood | Cog::Dream | Cog::Joke | Cog::Praise | Cog::Town | Cog::House | Cog::Strange | Cog::Missing | Cog::Worn | Cog::Placed | Cog::InHand | Cog::Astride | Cog::Aside | Cog::Kindred | Cog::Ticket | Cog::Twin | Cog::Been)
    }
}

/// Where it is, as it would say itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perch {
    /// about, on whatever it goes on
    About,
    /// where somebody left it: it goes nowhere from there
    Left,
    /// on a shelf with others; or on a heap
    Shelf, Heap,
    /// in something that has a use for a head
    In(Trade),
    Hand(Id),
    Bag(Id),
    /// on something that drives
    Rig,
    /// made into something: the number on it (`wrought`)
    Wrought(u32),
}
/// Whom it is talking to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Talk { Nobody, Grown, Small, Made }

/// Something that somebody has said they would do for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Vowed {
    /// have it seen to at a works
    Mend,
    /// find it a part that it has not got
    Part(Seat),
    /// switch it on again
    Wake,
    /// bring it back to where it belongs
    Return,
    /// take it out of whatever it is in
    Down,
    /// see that it gets to a socket
    Fill,
}
impl Vowed {
    /// "You said you'd have me mended", "about having me mended", "Would you have me mended?"
    fn words(self) -> [String; 3] {
        let of = |a: &str, b: &str, c: &str| [a, b, c].map(str::to_string);
        match self {
            Vowed::Mend => of("you'd have me mended", "having me mended", "have me mended"),
            Vowed::Part(s) => { let p = a_part(s); [format!("you'd find me {p}"), format!("finding me {p}"), format!("find me {p}")] }
            Vowed::Wake => of("you'd switch me on again", "switching me on again", "switch me on again"),
            Vowed::Return => of("you'd bring me back", "bringing me back", "bring me back"),
            Vowed::Down => of("you'd take me down", "taking me down", "take me down"),
            Vowed::Fill => of("you'd find me a socket", "finding me a socket", "find me a socket"),
        }
    }
    /// The same of somebody else, for whoever is only told of it.
    pub fn told(self) -> String {
        match self {
            Vowed::Mend => "have you mended".into(),
            Vowed::Part(s) => format!("find you {}", a_part(s)),
            Vowed::Wake => "switch you on again".into(),
            Vowed::Return => "bring you back".into(),
            Vowed::Down => "take you down from where you are".into(),
            Vowed::Fill => "find you a socket".into(),
        }
    }
    /// For how many days it waits before it is sure that nothing will come of it.
    pub fn patience(self) -> f64 {
        match self { Vowed::Mend => 5.0, Vowed::Part(_) => 9.0, Vowed::Wake => 2.0, Vowed::Return => 3.0, Vowed::Down => 1.0, Vowed::Fill => 0.8 }
    }
}
fn a_part(s: Seat) -> String {
    if s == Seat::Torso { "a body".into() } else { format!("a {}", s.name()) }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vow {
    pub what: Vowed,
    pub by: Id,
    pub when: f64,
    pub till: f64,
}

/// What one of them has in mind about itself.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Gist {
    /// where it was when it last looked, and in what sort of thing; and what it was in before that
    pub berth: Berth,
    pub kind: u16,
    pub was: u16,
    /// since when, and whose doing it was: of whoever is carried about. (Where one has been put is written down by whoever does it:
    /// `berth::Perch`, [`put_there`])
    pub since: f64,
    pub by: Id,
    /// the last of what has been done to it that it has taken in, and when it was last awake
    pub upto: f64,
    pub awake: f64,
    /// how many have gone by since it was put there, and how many of them had a word for it; how many of them today, and which day
    /// that is
    pub passed: u16,
    pub nods: u16,
    pub today: u16,
    pub day: i64,
    /// and how long it was where it was before this, minutes
    pub spent: f64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub vows: Vec<Vow>,
    /// how many have been kept, how many have not, and which was the last of either
    pub kept: u8,
    pub broken: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<Vow>,
    /// what it has asked the player for, and has had no answer to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asked: Option<Vowed>,
    /// it has been told to be quiet, until then
    pub hush: f64,
    /// and to put its feet down slowly after dark, for the sake of whoever sleeps there (`tread`)
    #[serde(skip_serializing_if = "never")]
    pub soft: f64,
    /// when it last said more than two words together
    pub spoke: f64,
    // ---- what it sees and hears just now, and need not remember
    /// how many are by who were born; and how many of its own sort who are on
    #[serde(skip)]
    pub about: u8,
    #[serde(skip)]
    pub kin: u8,
    #[serde(skip)]
    pub ring: [Id; 6],
    /// what it has still to get off its chest, until when it matters, and to whom
    #[serde(skip)]
    pub queue: Vec<(Cog, Option<Seat>, f64, Id)>,
    /// it has already said so
    #[serde(skip)]
    pub low: bool,
    /// the part that it has seen in the player's hand, and has said something about
    #[serde(skip)]
    pub spied: u32,
}

fn never(t: &f64) -> bool {
    *t == 0.0
}

impl Person {
    /// He, him, his, himself; and so on: what one says of somebody, whether they were born or made.
    pub fn spoken_of(&self) -> [&'static str; 4] {
        names::pronoun(self.droid.as_ref().map_or(if self.male { book::Voice::He } else { book::Voice::She }, |d| d.model().voice))
    }
    /// What they are, for whoever has to put it in a word: "man", "woman", "nandroid".
    pub fn sort(&self) -> &'static str {
        self.droid.as_ref().map_or(if self.male { "man" } else { "woman" }, |d| super::made::stranger(d))
    }
    pub fn gist(&self) -> Option<&Gist> {
        self.gist.as_deref()
    }
    pub(crate) fn gist_mut(&mut self) -> &mut Gist {
        self.gist.get_or_insert_with(Default::default)
    }
}
impl Gist {
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        re(&mut self.by);
        self.vows.iter_mut().chain(&mut self.last).for_each(|v| re(&mut v.by));
        if let Berth::Held(w) | Berth::Bagged(w) = &mut self.berth {
            re(w);
        }
        (self.ring, self.queue) = Default::default();
    }
}

/// So long, as one would say it: "a few minutes", "eleven days", "two years".
pub fn span(c: &Clock, minutes: f64) -> String {
    let n = |v: f64, one: &str, many: &str| { let k = v.round().max(1.0) as f32; if k < 1.5 { one.to_string() } else { format!("{} {many}", count(k)) } };
    let (d, month, year) = (minutes / DAY, c.month as f64, c.year_days() as f64);
    match () {
        _ if minutes < 40.0 => "a few minutes".into(),
        _ if minutes < 22.0 * HOUR => n(minutes / HOUR, "an hour", "hours"),
        _ if d < (2.0 * month).max(6.5) => n(d, "a day", "days"),
        _ if d < year * 0.92 => n(d / month, "a month", "months"),
        _ => n(d / year, "a year", "years"),
    }
}
fn clock_words(h: f32) -> String {
    let h = (h.round() as i32).rem_euclid(24);
    let w = count(((h + 11) % 12 + 1) as f32);
    match h { 0 => "midnight".into(), 12 => "noon".into(), 1..=11 => format!("{w} in the morning"), 13..=17 => format!("{w} in the afternoon"), _ => format!("{w} in the evening") }
}
/// The name of a house in the middle of a sentence.
fn the(n: &str) -> String {
    let n = n.trim_start_matches("The ").trim_start_matches("the ");
    if n.is_empty() { "the place".into() } else if n.contains("'s ") || n.contains("s' ") { n.into() } else { format!("the {n}") }
}
/// A part, as they would say it themselves.
pub fn word(s: Seat) -> &'static str {
    if s == Seat::Torso { "body" } else { s.name() }
}
/// What it has been set into, in one word.
pub fn thing(kind: u16) -> &'static str {
    match kind {
        prop::HEAD_LAMP => "lamp", prop::HEAD_SIGNAL => "signal", prop::HEAD_CRADLE => "terminal", prop::HEAD_KIOSK => "signpost", prop::HEAD_TILL => "till", prop::DOOR_NICHE => "doorbell", prop::FORTUNE_BOX => "fortune box",
        prop::HEAD_BELL => "ornament", prop::HEAD_SHELF => "shelf", prop::WAKING_FRAME => "frame", prop::HEAD_HEAP => "heap",
        _ => "fixture",
    }
}
/// What sort of thing it has been set into; nought, if it is in nothing.
pub fn set_in(p: &Person) -> u16 {
    if !matches!(p.droid.as_ref().map(|d| d.berth), Some(Berth::Set(..))) {
        return 0;
    }
    p.perch.as_ref().and_then(|k| k.kind).or(p.gist().map(|g| g.kind).filter(|k| *k != 0)).unwrap_or(0)
}
/// Since when it has been where it is, as far as anybody knows, and whose doing that was. Whoever puts one somewhere writes it down
/// (`berth::Perch`); of being carried about there is only what it has noticed itself.
pub fn put_there(p: &Person) -> (f64, Id) {
    let Some(d) = &p.droid else { return (0.0, 0) };
    let own = p.gist().map_or((0.0, 0), |g| (g.since, g.by));
    if let Some(w) = d.berth.bearer() {
        return (own.0, w);
    }
    let k = p.perch.as_ref().filter(|k| k.since > 0.0).map_or((0.0, 0), |k| (k.since, k.by));
    (if k.0 > 0.0 { k.0 } else { own.0 }, if k.1 != 0 { k.1 } else { own.1 })
}
/// Which model, by a name that has an article: "a Clementine".
fn a_model(l: &Limb) -> String {
    art(l.model().name)
}
/// The works that drew it, where it is known.
fn maker(l: &Limb) -> String {
    match l.model().maker { "Nobody" | "no maker given" | "Nobody in particular" => "nobody who'd own to it".into(), m => m.into() }
}

// ----------------------------------------------------------------------- what is so

/// One of them, about to say something, and everything that bears on it.
pub struct Case<'a> {
    pub s: &'a Society,
    pub me: &'a Person,
    pub d: &'a Droid,
    pub you: &'a Person,
    /// the other one's number; 0 is nobody in particular
    pub b: Id,
    pub class: Class,
    pub talk: Talk,
    pub perch: Perch,
    /// the part that is meant
    pub seat: Seat,
    pub like: f32,
    pub trust: f32,
    pub known: f32,
    pub fear: f32,
    /// how many hours it was off, the last time, and the longest there has been
    pub dark_h: f64,
    longest: f64,
    /// hours since it last did what it is for
    pub away: f32,
    /// the part itself, or the one that was there; and how it went, or how this one came
    limb: Option<Limb>,
    how: Option<Past>,
    why: &'static str,
    lean: u8,
    /// somebody has put it as a question, and is waiting
    asked: bool,
    nature: Arc<Pheno>,
    now: f64,
}

/// Which part it would be talking about, if nobody has said.
pub fn notable(d: &Droid, me: Id) -> Seat {
    let order = [Seat::Torso, Seat::ArmR, Seat::ArmL, Seat::LegR, Seat::LegL];
    if let Some(s) = order.into_iter().find(|s| d.lacks().any(|l| l == *s)) {
        return s;
    }
    let odd = order.into_iter().filter(|s| d.limb(*s).is_some_and(|l| l.first != me)).min_by(|a, b| d.own[*a as usize - 1].total_cmp(&d.own[*b as usize - 1]));
    odd.or_else(|| order.into_iter().filter(|s| d.has(*s)).min_by(|a, b| { let v = |s: &Seat| d.limb(*s).map_or(1.0, |l| l.sound()); v(a).total_cmp(&v(b)) })).unwrap_or(Seat::Head)
}
/// How long it has been dark: the last time, and at the longest, in hours.
fn darks(d: &Droid, g: Option<&Gist>) -> (f64, f64) {
    let (mut off, mut last, mut most) = (None, 0.0f64, 0.0f64);
    for (i, p) in d.past.iter().enumerate() {
        match p.what {
            Change::Switched => off = Some(p.when),
            Change::Woken if i > 0 => {
                // (whoever only ran down never got a line in the book for it)
                let from = off.take().or(g.map(|g| g.awake).filter(|t| *t > 0.0 && *t < p.when)).unwrap_or(p.when - 9.0 * HOUR);
                last = ((p.when - from) / HOUR).max(0.0);
                most = most.max(last);
            }
            _ => {}
        }
    }
    (last, most)
}

/// Where it is, going by the books and by what it has made out for itself.
pub fn perch(p: &Person) -> Perch {
    let Some(d) = &p.droid else { return Perch::About };
    match d.berth {
        Berth::Held(w) => Perch::Hand(w),
        Berth::Bagged(w) => Perch::Bag(w),
        Berth::Rig(..) | Berth::Line(..) => Perch::Rig,
        Berth::Wrought(n) => Perch::Wrought(n),
        Berth::Set(..) => match set_in(p) {
            prop::HEAD_SHELF => Perch::Shelf,
            prop::HEAD_HEAP => Perch::Heap,
            k => Perch::In(berths::trade_of(k).unwrap_or(Trade::Wait)),
        },
        Berth::Free if d.go() == Go::Not => Perch::Left,
        Berth::Free => Perch::About,
    }
}

impl<'a> Case<'a> {
    pub fn new(s: &'a Society, a: Id, b: Id, seat: Option<Seat>) -> Option<Case<'a>> {
        let (me, you, now) = (s.p(a), s.p(b), s.clock.t);
        let d = me.droid.as_deref()?;
        let t = me.tie(b).copied().unwrap_or(Tie::new(b, now));
        let talk = if b == 0 { Talk::Nobody } else if you.made() { Talk::Made } else if you.age(&s.clock) < 13.0 { Talk::Small } else { Talk::Grown };
        let seat = seat.unwrap_or_else(|| notable(d, a));
        let there = d.limb(seat).copied();
        let of = |w: &[Change]| d.past.iter().rev().find(|p| p.seat == Some(seat) && w.contains(&p.what)).copied();
        let how = if there.is_some() { of(&[Change::Fitted]) } else { of(&[Change::Lost, Change::Shot, Change::Broke]) };
        let (dark_h, longest) = darks(d, me.gist());
        Some(Case {
            s, me, d, you, b, class: d.class(), talk, perch: perch(me), seat, like: t.like, trust: t.trust, known: if b == PLAYER { t.known.max(0.0) } else { t.known }, fear: t.fear,
            dark_h, longest, away: d.away, limb: there.or(how.and_then(|p| p.limb)), how, why: "", lean: 0, asked: false, nature: me.nature(), now,
        })
    }
    /// The same, for somebody who has just been asked.
    pub(super) fn asked(mut self) -> Case<'a> {
        self.asked = true;
        self
    }
    /// The same, for somebody who has just been given a reason (`coax`): what weighs most, and whether it is coming round.
    pub(super) fn because(mut self, why: &'static str, lean: u8) -> Case<'a> {
        (self.why, self.lean) = (why, lean);
        self
    }

    /// Would anybody use this word of it?
    pub fn is(&self, t: &str) -> bool {
        self.me.has_tag(t)
    }
    pub fn temper(&self) -> &crate::genome::Temper {
        &self.nature.temper
    }
    fn gist(&self) -> Option<&Gist> {
        self.me.gist()
    }
    pub fn does(&self, v: &[Role]) -> bool {
        v.contains(&self.me.role)
    }
    // ---- who is before it
    pub fn boss_here(&self) -> bool {
        self.b != 0 && self.d.owner == self.b
    }
    pub fn held_by_you(&self) -> bool {
        self.b != 0 && self.perch == Perch::Hand(self.b)
    }
    pub fn same_model(&self) -> bool {
        self.you.droid.as_ref().is_some_and(|o| o.head.same_make(&self.d.head))
    }
    pub fn you_portable(&self) -> bool {
        self.you.droid.as_ref().is_some_and(|o| o.go() == Go::Not)
    }
    pub fn you_hands(&self) -> bool {
        self.you.droid.as_ref().map_or(self.b != 0, |o| o.able().hands > 0)
    }
    fn theirs(&self) -> Option<(Seat, bool)> {
        let o = self.you.droid.as_deref()?;
        let gone = o.lacks().find(|s| *s != Seat::Torso);
        gone.map(|s| (s, true)).or_else(|| Seat::LIMBS.into_iter().find(|s| o.limb(*s).is_some_and(|l| l.first != self.b)).map(|s| (s, false)))
    }
    pub fn their_part_gone(&self) -> bool {
        self.theirs().is_some_and(|t| t.1)
    }
    pub fn their_part_odd(&self) -> bool {
        self.theirs().is_some_and(|t| !t.1)
    }
    // ---- its body
    pub fn hands(&self) -> u8 {
        self.d.able().hands
    }
    pub fn legs(&self) -> u8 {
        [Seat::LegL, Seat::LegR].into_iter().filter(|s| self.d.limb(*s).is_some_and(|l| !l.broken())).count() as u8
    }
    /// It gets about by itself, in whatever way, and nobody has hold of it.
    pub fn goes(&self) -> bool {
        self.d.go() != Go::Not && self.d.berth == Berth::Free
    }
    pub fn portable(&self) -> bool {
        self.d.go() == Go::Not
    }
    /// There is a block round it, and that was its body.
    pub fn pressed(&self) -> bool {
        self.d.pressed.is_some()
    }
    /// Only the head is left.
    pub fn bodiless(&self) -> bool {
        self.d.torso.is_none()
    }
    pub fn fixed(&self) -> bool {
        self.d.berth.fixed()
    }
    pub fn arm(&self) -> bool {
        self.seat.arm()
    }
    pub fn leg(&self) -> bool {
        self.seat.leg()
    }
    /// The part that is meant is not there.
    pub fn lacking(&self) -> bool {
        self.seat != Seat::Head && !self.d.has(self.seat) && self.d.lacks().any(|s| s == self.seat || self.bodiless())
    }
    pub fn one_arm(&self) -> bool {
        self.d.lacks().filter(|s| s.arm()).count() == 1
    }
    pub fn grade(&self) -> u8 {
        self.d.head.grade
    }
    pub fn dread(&self) -> f32 {
        self.d.dread
    }
    /// How good the worst of it is, 0..1.
    pub fn worst(&self) -> f32 {
        self.d.all().map(|(_, l)| l.sound()).fold(1.0, f32::min)
    }
    pub fn low(&self) -> bool {
        self.d.charge < super::made::LOW
    }
    pub fn plugged(&self) -> bool {
        self.goes() && self.s.errands.get(self.me.id as usize).and_then(|e| e.as_ref()).is_some_and(|e| e.goal == Goal::Charge && e.arrive <= self.now)
    }
    // ---- the part that is meant, when there is one
    fn part_other(&self) -> bool {
        self.limb.is_some_and(|l| l.first != self.me.id)
    }
    pub fn part_mine(&self) -> bool {
        self.d.has(self.seat) && !self.part_other()
    }
    pub fn strange(&self) -> bool {
        self.seat != Seat::Head && self.d.has(self.seat) && self.part_other()
    }
    pub fn part_class(&self, c: Class) -> bool {
        self.limb.is_some_and(|l| l.class == c)
    }
    pub fn part_grade(&self) -> u8 {
        self.limb.map_or(3, |l| l.grade)
    }
    pub fn part_above(&self) -> bool {
        self.limb.is_some_and(|l| l.model().price > self.d.model().price * 1.25 || l.grade > self.d.head.grade + 1)
    }
    pub fn part_wrong_side(&self) -> bool {
        self.d.has(self.seat) && self.limb.is_some_and(|l| l.seat != self.seat && l.seat.side() != 0.0)
    }
    pub fn own_by_now(&self) -> f32 {
        (self.seat as usize).checked_sub(1).map_or(1.0, |i| self.d.own[i])
    }
    fn donor(&self) -> Option<&'a Person> {
        let i = self.limb.filter(|_| self.part_other()).map_or(0, |l| l.first);
        let q = (i != 0 && (i as usize) < self.s.people.len()).then(|| self.s.p(i))?;
        (self.me.tie(i).is_some() || q.town == self.me.town).then_some(q)
    }
    pub fn donor_known(&self) -> bool {
        self.donor().is_some()
    }
    pub fn donor_dead(&self) -> bool {
        self.donor().is_some_and(|q| !q.alive())
    }
    /// It is going about in the same streets, without it.
    pub fn donor_alive(&self) -> bool {
        self.donor().is_some_and(|q| q.alive() && q.town == self.me.town && q.droid.as_ref().is_some_and(|d| d.lacks().next().is_some()))
    }
    fn did(&self) -> Id {
        self.how.map_or(0, |p| p.by)
    }
    pub fn given_by_you(&self) -> bool {
        self.b != 0 && self.d.has(self.seat) && self.did() == self.b
    }
    pub fn taken_by_you(&self) -> bool {
        self.b != 0 && !self.d.has(self.seat) && self.did() == self.b
    }
    pub fn taken_by_someone(&self) -> bool {
        !self.d.has(self.seat) && !matches!(self.did(), 0) && self.did() != self.b && self.did() != self.me.id
    }
    /// Days since it went, or this one came.
    pub fn days_gone(&self) -> f64 {
        self.how.map_or(0.0, |p| ((self.now - p.when) / DAY).max(0.0))
    }
    // ---- where it is
    pub fn days_there(&self) -> f64 {
        let since = Some(put_there(self.me).0).filter(|t| *t > 0.0).or_else(|| self.d.past.iter().rev().find(|p| p.what == Change::Lost && p.seat == Some(Seat::Torso)).map(|p| p.when));
        since.map_or(0.0, |t| ((self.now - t) / DAY).max(0.0))
    }
    /// How many days it was where it was before.
    pub fn days_spent(&self) -> f64 {
        self.gist().map_or(0.0, |g| g.spent / DAY)
    }
    pub fn put_by_you(&self) -> bool {
        self.b != 0 && put_there(self.me).1 == self.b
    }
    pub fn put_by_someone(&self) -> bool {
        !matches!(put_there(self.me).1, 0) && !self.put_by_you()
    }
    pub fn was_in(&self) -> bool {
        self.gist().is_some_and(|g| berths::trade_of(g.was).is_some_and(|t| t.work()))
    }
    pub fn others(&self) -> u8 {
        self.gist().map_or(0, |g| g.kin)
    }
    pub fn nods(&self) -> u16 {
        self.gist().map_or(0, |g| g.nods)
    }
    /// How many have gone by today.
    pub fn gone_by(&self) -> u16 {
        self.gist().filter(|g| g.day == self.s.clock.day()).map_or(0, |g| g.today)
    }
    /// The one thing it has seen from there that it would tell.
    fn sight(&self) -> Option<&'a Memory> {
        let from = if self.perch == Perch::About { self.now - 4.0 * DAY } else { Some(put_there(self.me).0).filter(|t| *t > 0.0).unwrap_or(self.now - DAY) };
        self.me.memory.iter().filter(|m| m.when >= from && m.from == 0 && m.sure > 0.85 && m.by > 0 && m.to > 0 && ![m.by, m.to].contains(&self.b) && ![m.by, m.to].contains(&self.me.id) && m.act.weigh().1 >= 0.4 && !matches!(m.act, Deed::Nightmare | Deed::Wonder)).max_by(|a, b| a.vivid(self.now).total_cmp(&b.vivid(self.now)))
    }
    pub fn saw(&self) -> bool {
        self.sight().is_some()
    }
    pub fn night(&self) -> bool {
        self.s.clock.is_night()
    }
    /// The streets it is in at this moment, by the number of their town; nothing, where there are none.
    fn streets(&self) -> Option<u16> {
        let at = self.s.whereabouts(self.me.id);
        self.s.land.town_at(at[0].floor() as i32, at[2].floor() as i32).map(|t| t.place)
    }
    /// It is going along with somebody, or is being carried, out of the streets that it knows.
    pub fn abroad(&self) -> bool {
        (self.me.follows != 0 || self.d.berth.bearer().is_some()) && self.streets() != Some(self.me.town)
    }
    /// And there are no streets.
    pub fn wild(&self) -> bool {
        self.streets().is_none()
    }
    /// The nearest window that there is to be looked in at: a shop, or anywhere where people sit. By its name.
    pub fn window(&self) -> Option<String> {
        let at = self.s.whereabouts(self.me.id);
        let t = self.streets()?;
        let far = |l: &crate::civ::town::Lot| (l.entry[0] as f32 - at[0]).hypot(l.entry[2] as f32 - at[2]);
        let (i, _) = self.s.land.towns[t as usize].lots.iter().enumerate().filter(|(i, l)| super::folk::sells(l.order.arch) && !machina::unmakes(l.order.arch) && far(l) < 15.0 && self.s.land.stands((t, *i as u16))).min_by(|a, b| far(a.1).total_cmp(&far(b.1)))?;
        self.s.lots.get(&(t, i as u16)).map(|f| the(&f.name))
    }
    /// Somebody is taking it past the place where they are taken to pieces.
    pub fn yard_near(&self) -> bool {
        if self.me.follows == 0 && self.d.berth.bearer().is_none() {
            return false;
        }
        let at = self.s.whereabouts(self.me.id);
        let Some(t) = self.streets() else { return false };
        self.s.land.towns[t as usize].lots.iter().enumerate().any(|(i, l)| machina::unmakes(l.order.arch) && (l.entry[0] as f32 - at[0]).hypot(l.entry[2] as f32 - at[2]) < 34.0 && self.s.land.stands((t, i as u16)))
    }
    // ---- whose it is
    pub fn owned(&self) -> bool {
        self.d.owned()
    }
    /// Somebody has the papers, and it is not whoever it is talking to.
    pub fn owner_known(&self) -> bool {
        self.d.owner != 0 && self.d.owner != self.b
    }
    pub fn owner_is_you(&self) -> bool {
        self.boss_here()
    }
    pub fn by_place(&self) -> bool {
        self.d.owner == 0 && self.d.firm.is_some()
    }
    pub fn ticket(&self) -> bool {
        self.s.asked_for_them(self.me.id).is_some()
    }
    /// Its own, and knows it.
    pub fn free(&self) -> bool {
        !self.owned() && !self.ticket() && self.d.past.iter().any(|p| p.what == Change::Freed)
    }
    /// Nobody's, because nobody has come back for it.
    pub fn loose(&self) -> bool {
        !self.owned() && !self.ticket() && !self.free()
    }
    pub fn had_others(&self) -> bool {
        self.d.past.iter().any(|p| p.what == Change::Sold)
    }
    /// How hard the governor has hold of it.
    pub fn governed(&self) -> bool {
        self.d.govern > 0.5
    }
    pub fn ungoverned(&self) -> bool {
        self.d.govern < 0.28
    }
    pub fn kids(&self) -> bool {
        let o = self.d.owner;
        o != 0 && (o as usize) < self.s.people.len() && self.s.p(o).children.iter().any(|c| { let q = self.s.p(*c); q.alive() && q.age(&self.s.clock) < 13.0 && q.home.map(|h| (h.town, h.lot)) == self.s.p(o).home.map(|h| (h.town, h.lot)) })
    }
    /// What whoever has the papers has done to it of late.
    pub fn owner_has(&self, w: &[Deed]) -> bool {
        let o = self.d.owner;
        o != 0 && self.me.memory.iter().any(|m| m.by == o && m.to == self.me.id && w.contains(&m.act) && self.now - m.when < 12.0 * DAY)
    }
    /// And how they are, for somebody who has their face before it every day: which feeling is in it, and are they ill?
    pub fn owner_feels(&self, f: &str) -> bool {
        self.owner().is_some_and(|q| q.mood.get(f) > 0.4)
    }
    pub fn owner_ill(&self) -> bool {
        self.owner().is_some_and(|q| q.body.ill > 0.12)
    }
    fn owner(&self) -> Option<&'a Person> {
        let o = self.d.owner;
        (o != 0 && (o as usize) < self.s.people.len()).then(|| self.s.p(o)).filter(|q| q.alive())
    }
    /// Whoever had its place before it, and was let go for it, as far as anybody has told it.
    pub fn instead_of(&self) -> Option<&'a Person> {
        let let_go = |q: &Person| !q.made() && q.alive() && q.memory.iter().any(|m| m.act == Deed::Fired && m.to == q.id);
        self.me.ties.iter().filter(|t| t.known >= 0.3).map(|t| self.s.p(t.who)).find(|q| let_go(q) && dealings::with(self.s, q.id, Some(self.me.id)).iter().any(|d| d.what == dealings::What::Replaced))
    }
    pub fn yard_town(&self) -> bool {
        let t = self.me.town as usize;
        self.s.land.towns.get(t).is_some_and(|w| w.lots.iter().enumerate().any(|(i, l)| machina::unmakes(l.order.arch) && self.s.land.stands((t as u16, i as u16))))
    }
    pub fn seen_elsewhere(&self) -> bool {
        self.s.land.towns.get(self.me.town as usize).is_some_and(|t| !book::MAKERS.contains(&t.culture))
    }
    pub fn price_known(&self) -> bool {
        self.ticket()
    }
    pub fn years(&self) -> f32 {
        self.s.clock.age(self.me.born)
    }
    pub fn fell_long(&self) -> bool {
        self.longest > 24.0 * 30.0
    }
    pub fn woken_by_you(&self) -> bool {
        self.b != 0 && self.d.past.iter().rev().find(|p| p.what == Change::Woken).is_some_and(|p| p.by == self.b)
    }
    // ---- what was done to it with a weapon
    pub fn dreads(&self, how: How) -> bool {
        self.me.lore.dread.iter().any(|d| d.how == how && d.now(self.now) > 0.1)
    }
    pub fn hit_with(&self, how: How) -> bool {
        match how { How::Shock if self.me.body.shock > 0.2 => return true, How::Fire if self.me.body.alight > 0.1 => return true, _ => {} }
        self.me.lore.dread.iter().max_by(|a, b| a.when.total_cmp(&b.when)).is_some_and(|d| d.how == how && self.now - d.when < 2.0)
    }
    // ---- what it has been promised
    pub fn vows_kept(&self) -> u8 {
        self.gist().map_or(0, |g| g.kept)
    }
    pub fn vows_broken(&self) -> u8 {
        self.gist().map_or(0, |g| g.broken)
    }
    fn vow(&self, k: Cog) -> Option<Vow> {
        let g = self.gist()?;
        match k { Cog::Kept | Cog::Broken => g.last, Cog::Vowed => g.vows.last().copied(), _ => g.vows.iter().find(|v| v.by == self.b).or(g.vows.first()).copied() }
    }
    // ---- why it will or will not (`coax`)
    pub fn why(&self) -> &'static str {
        self.why
    }
    /// It would not take much more.
    pub fn leaning(&self) -> bool {
        self.lean > 0
    }
    pub fn warming(&self) -> bool {
        self.lean > 1
    }

    /// Is that a thing this one can say? Nobody without a hand says what their hands do; and the line as it is said.
    fn so(&self, l: &'static str) -> Option<&'static str> {
        let mut t = l;
        while let Some(c) = t.chars().next().filter(|c| matches!(c, '^' | '~' | '#' | '%')) {
            let ok = match c { '^' => self.hands() > 0, '~' => self.goes(), '%' => makes::gathers(self.d.model().id), _ => !self.bodiless() };
            if !ok {
                return None;
            }
            t = &t[1..];
        }
        // (one does not call to nobody by name)
        if self.b == 0 && t.contains("{you}") { None } else { Some(t) }
    }

    /// What it did before it was put where it is. That is written down nowhere; but of the things that it was drawn for there is one
    /// that it can still do better than the rest.
    pub fn trade_before(&self) -> Option<Role> {
        if !self.fixed() && !self.portable() {
            return None;
        }
        let can = |r: &Role| self.me.skill(r.skill());
        self.d.model().jobs.iter().copied().filter(|r| *r != self.me.role).max_by(|a, b| can(a).total_cmp(&can(b)))
    }
    /// What there is still to do, wherever it ought to be: the more of it, the longer it has been away.
    fn waiting(&self) -> String {
        use Role::*;
        let n = count((3.0 + 2.0 * self.away).min(200.0).round());
        match self.me.role {
            Librarian => format!("there are {n} books to go back"),
            Scribe | Printer | Scholar => format!("there are {n} pages to copy"),
            Clerk | Judge => format!("there are {n} forms with nobody's stamp on them"),
            Banker => format!("there are {n} columns that don't come out yet"),
            Nurse | Medic | Apothecary => format!("there are {n} beds, and somebody in every one of them"),
            Teacher => "there's a board that nobody's wiped".into(),
            Keeper | Trader => format!("there are {n} things to go back on the shelf"),
            Waiter | Barista | Barkeep => format!("there are {n} cups"),
            Cook | Baker => "there's something on the stove".into(),
            Servant => format!("there's the grate, and the stairs, and {n} spoons"),
            Caretaker => format!("there are {n} yards of floor"),
            Gardener | Farmer => format!("there are {n} rows to do before it rains"),
            Porter | Courier => format!("there are {n} boxes, and it says 'today' on them"),
            Labourer | Mason | Builder | Miner | Smith | Woodcutter | Shipwright => format!("there are {n} tonnes to shift"),
            Guard | Captain | Soldier => "there's a door with nobody at it".into(),
            Firefighter => "there's a bell that I might not hear".into(),
            Mechanic | Engineer => format!("there are {n} things on the bench with their backs off"),
            Dealer => "there's a table with nobody to deal".into(),
            Actor | Dancer | Minstrel => "there's a house in, and the lights are going down".into(),
            Gravedigger | Priest | Monk => "there's a candle that wants seeing to".into(),
            _ => "there's all of it still to do".into(),
        }
    }
    /// What it would like, as it would put it: the books have that in the third person.
    fn dream(&self) -> String {
        let [it, him, its, itself] = self.me.spoken_of();
        let t = self.me.dream.trim().trim_end_matches('.');
        if t.is_empty() {
            return "to be left on".into();
        }
        for w in super::made::DREAMS {
            if w.replace("{itself}", itself).replace("{its}", its).replace("{it}", it) == t {
                return w.replace("{itself}", "myself").replace("{its}", "my").replace("{it} thinks", "I think").replace("{it}", "I");
            }
        }
        // somebody else has thought of it
        if it == "it" {
            return t.into();
        }
        t.split(' ').map(|w| if w == it { "I" } else if w == itself { "myself" } else if w == its { "my" } else if w == him { "me" } else { w }).collect::<Vec<_>>().join(" ")
    }

    /// The word for what stands in braces.
    fn word(&self, k: &str, of: Cog, r: &mut Rng) -> String {
        let (s, d, me) = (self.s, self.d, self.me);
        let name = |i: Id| if i == 0 { "somebody".to_string() } else if i == self.b { "you".into() } else { whom(s, me.id, i) };
        let lot = |l: Option<(u16, u16)>| l.and_then(|l| s.lots.get(&l)).map(|f| the(&f.name));
        let theirs = self.theirs().map_or(Seat::ArmL, |t| t.0);
        let since = |days: f64| span(&s.clock, days * DAY);
        match k {
            "you" => if self.known > 0.08 || self.b == PLAYER && self.known > 0.0 || self.talk == Talk::Made { self.you.given.clone() } else { ["visitor", "friend", "my dear", "boss", "friend"][self.class as usize].into() },
            "me" => me.given.clone(),
            "model" => d.model().name.into(),
            "a_model" => a_model(&d.head),
            "maker" => maker(&d.head),
            "part" => word(self.seat).into(),
            "limb" => if self.seat == Seat::Torso { "body" } else { self.seat.kind() }.into(),
            "a_limb" => match self.seat { Seat::Torso => "a body", s if s.arm() => "an arm", _ => "a leg" }.into(),
            "side" => if self.seat.side() < 0.0 { "left" } else if self.seat.side() > 0.0 { "right" } else { "one" }.into(),
            // (a left arm in the right shoulder is called after the arm)
            "other" => if self.limb.map_or(self.seat, |l| l.seat).side() < 0.0 { "left" } else { "right" }.into(),
            "their_part" => word(theirs).into(),
            "donor" => self.donor().map_or("somebody".into(), |q| q.given.clone()),
            "a_make" => match (of, self.limb.filter(|_| self.d.has(self.seat))) {
                (Cog::Astride, _) => d.torso.as_ref().map_or("something".into(), a_model),
                (_, Some(l)) => a_model(&l),
                _ => { let c = [Class::Basic, Class::Labor, Class::Fembot, Class::Nandroid][r.below(4)]; art(book::sold(c).nth(r.below(book::sold(c).count())).map_or("android", |m| m.1.name)) }
            },
            "sort" => self.limb.map_or("android", |l| if l.class == Class::Misc { Class::Misc.name() } else { l.class.stranger() }).into(),
            "owner" => if d.owner != 0 { name(d.owner) } else { lot(d.firm).unwrap_or("nobody".into()) },
            "place" => lot(d.firm).or_else(|| lot(me.post.map(|p| (p.town, p.lot)))).or_else(|| lot(me.home.map(|p| (p.town, p.lot)))).unwrap_or("the place".into()),
            "town" => s.land.history.places[me.town as usize].name.clone(),
            "envied" => self.instead_of().map_or("somebody".into(), |q| q.given.clone()),
            "window" => self.window().unwrap_or("the shop".into()),
            "souls" => count(s.souls(me.town as usize) as f32),
            "thing" => thing(set_in(me)).into(),
            "was" => thing(self.gist().map_or(0, |g| g.was)).into(),
            "by" => name(put_there(me).1),
            "taker" => name(self.did()),
            "long" => since(self.days_there()),
            "since" => if self.how.is_some() { since(self.days_gone()) } else { "a good while".into() },
            "hour" => clock_words(Some(put_there(me).0).filter(|t| *t > 0.0 && self.now - t < DAY).map_or(s.clock.hour() - 3.0, |t| ((t / HOUR) % 24.0) as f32)),
            "dark" => span(&s.clock, HOUR * if matches!(of, Cog::Woken | Cog::Hello) { self.dark_h } else { self.longest }),
            "years" => { let y = self.years(); if y < 0.95 { "less than a year".into() } else { span(&s.clock, y as f64 * s.clock.year_days() as f64 * DAY) } }
            "price" => count(s.asked_for_them(me.id).unwrap_or_else(|| d.worth()).max(1.0)),
            "charge" => count((d.charge * 100.0).max(1.0)),
            "away" => count(self.away.max(2.0)),
            "grade" => d.head.grade_name().into(),
            "waiting" => self.waiting(),
            "gone_by" => match self.gone_by() { 0 => "nobody".into(), 1 => "one person".into(), n => format!("{} people", count(n as f32)) },
            "nods" => count(self.nods() as f32),
            "seen" => self.sight().map_or("nothing at all".into(), |m| s.tell_as(m, me.id).trim_end_matches('.').to_string()),
            "find" => cogs::FINDS[r.below(cogs::FINDS.len())].into(),
            "dream" => self.dream(),
            "day" => match s.clock.hour() { h if (4.0..12.0).contains(&h) => "morning", h if (12.0..18.0).contains(&h) => "afternoon", _ => "evening" }.into(),
            "sky" => { let v = cogs::sky(s); v[r.below(v.len())].into() }
            "today" => crate::time::DAYS[s.clock.weekday()].into(),
            "spent" => span(&s.clock, self.gist().map_or(0.0, |g| g.spent)),
            "hung" => d.marks.as_deref().map_or("a night".into(), |m| super::mill::victims::spell(m.hours)),
            "those" => d.marks.as_deref().map_or(String::new(), |m| super::mill::talk::listed(&m.names.iter().rev().take(3).map(|n| n.1.as_str()).collect::<Vec<_>>())),
            "vow" | "vowed" | "do" => { let [a, b, c] = self.vow(of).map_or(Vowed::Mend, |v| v.what).words(); match k { "vow" => a, "vowed" => b, _ => c } }
            _ => String::new(),
        }
    }
    fn fill(&self, t: &str, of: Cog, r: &mut Rng) -> String {
        braces(t, |k| self.word(k, of, r))
    }
    /// The same on paper, where nothing sticks and nothing is said twice (`scrawl`).
    pub(super) fn written(&self, t: &str, r: &mut Rng) -> String {
        upper(&self.fill(t, Cog::Owed, r))
    }
}

/// Every word in braces, put by whoever knows it.
fn braces(t: &str, mut word: impl FnMut(&str) -> String) -> String {
    let mut o = String::with_capacity(t.len() + 24);
    let mut rest = t;
    while let Some(a) = rest.find('{') {
        o += &rest[..a];
        let Some(b) = rest[a..].find('}') else { break };
        o += &word(&rest[a + 1..a + b]);
        rest = &rest[a + b + 1..];
    }
    o + rest
}

// ----------------------------------------------------------------------- how people look at them

/// What somebody makes of one of them: how far it is somebody to them, below nought a thing; and how far it makes the hair
/// stand up on their neck. That is a matter of heart before anything, then of where they grew up, and of what they have seen of
/// them and been told of them since (`regard.rs`, `outlook.rs`); and it wears off with every one that one gets to know. Whoever wants
/// to know what somebody thinks of an android asks here, and has no sum of their own.
pub fn regard(s: &Society, who: Id, it: Option<Id>) -> (f32, f32) {
    let q = s.p(who);
    let ph = q.nature();
    let t = &ph.temper;
    let has = |w: &str| q.has_tag(w) as u8 as f32;
    let tie = it.and_then(|i| q.tie(i).copied());
    let (like, known, fear) = tie.map_or((0.0, 0.0, 0.0), |t| (t.like, t.known, t.fear));
    let small = it.and_then(|i| s.p(i).droid.as_ref()).map_or(0.0, |d| [0.0, 0.06, 0.14, -0.05, -0.04][d.class() as usize]);
    let warm = 1.1 * (t.empathy - 0.5) + 0.5 * (t.agree - 0.5) + 0.35 * (t.open - 0.5) - 0.5 * (t.aggro - 0.5) + 0.1 * (has("kind") + has("gentle") + has("caring")) - 0.15 * (has("cold") + has("greedy")) - 0.05 * has("blunt") + small + 0.6 * like + 0.25 * known + 0.55 * q.stand;
    // those who build them have got used to it; nobody else has
    let far = match q.culture { METRO => 0.05, KURO => 0.0, DEEP | SALT => 0.25, YUKI => 0.32, CROWN => 0.40, HEARTH => 0.50, OSSU => 0.52, GRAU => 0.60, _ => 0.30 };
    let uneasy = far + 0.3 * (t.neuro - 0.5) + 0.2 * has("superstitious") + 0.08 * has("devout") - 0.2 * (t.open - 0.5) - 0.6 * known - 0.35 * q.stand + 0.5 * fear + q.outlook.as_ref().map_or(0.0, |o| o.uneasy);
    (warm.clamp(-1.0, 1.0), uneasy.clamp(0.0, 1.0))
}

/// Somebody who was born, about to say something to one of them, or about one.
pub struct View<'a> {
    s: &'a Society,
    pub me: &'a Person,
    you: &'a Person,
    b: Id,
    /// the one in question, if it is one in particular
    it: Option<&'a Person>,
    pub warm: f32,
    pub uneasy: f32,
    /// it is theirs
    pub mine: bool,
    /// where it is; or on its feet, and so for all of them
    pub perch: Perch,
    /// what they have come to think of all of them, and what it was that did that
    pub stand: f32,
    why: Option<&'a Memory>,
    /// only a head, or put into something
    pub head: bool,
    pub lack: bool,
    pub odd: bool,
    /// is there a yard in this town, and a works
    pub yard: bool,
    pub works: bool,
    pub kids: bool,
    /// how many years they have had theirs; and how sore they are that it, or one of them, has work (`dealings::sore`)
    pub years: f32,
    pub sore: f32,
    /// what they have been through with them: what weighs most comes first
    with: Vec<Dealing>,
    seat: Seat,
}
impl<'a> View<'a> {
    /// Is that one theirs, or about the house where they live?
    pub fn is_theirs(&self, it: Id) -> bool {
        self.with.iter().any(|d| d.it == it && matches!(d.what, dealings::What::Own | dealings::What::Roof))
    }
    /// What one says to one of two whom one has known as one.
    pub fn to_one_of_two(&self) -> cogs::Lines {
        super::twins::to_one_of_two(super::double::to_one_of_two(self.s, self.me.id, self.b))
    }
    /// Are they still small?
    pub fn small(&self) -> bool {
        self.me.age(&self.s.clock) < 13.0
    }
    /// There is something that they have seen of them, or been told, and have not forgotten.
    pub fn has_seen(&self) -> bool {
        self.why.is_some()
    }
    fn new(s: &'a Society, a: Id, b: Id, k: Cog, seat: Option<Seat>) -> View<'a> {
        let (me, you) = (s.p(a), s.p(b));
        // whom it is about: the one before them, or theirs, or one that they know
        let theirs = |i: Id, own: bool| i != 0 && (i as usize) < s.people.len() && s.p(i).alive() && s.p(i).droid.as_ref().is_some_and(|d| !own || d.owner == a);
        let own = || me.ties.iter().map(|t| t.who).find(|i| theirs(*i, true));
        let it = if you.made() { Some(b) } else if matches!(k, Cog::OfOurs | Cog::Seller | Cog::Selling) { own() } else { None };
        let (warm, uneasy) = regard(s, a, it);
        let d = it.and_then(|i| s.p(i).droid.as_deref());
        let t = &s.land.towns.get(me.town as usize);
        let has = |f: fn(u16) -> bool| t.is_some_and(|t| t.lots.iter().enumerate().any(|(i, l)| f(l.order.arch) && s.land.stands((me.town, i as u16))));
        let seat = seat.or_else(|| Some(notable(d?, it?))).unwrap_or(Seat::ArmL);
        View {
            s, me, you, b, warm, uneasy, perch: it.map_or(Perch::About, |i| perch(s.p(i))), stand: me.stand, why: if me.stand.abs() > 0.12 { super::regard::because(s, a) } else { None }, it: it.map(|i| s.p(i)), mine: d.is_some_and(|d| d.owner == a), head: d.is_some_and(|d| d.torso.is_none() || d.berth.fixed()), lack: d.is_some_and(|d| d.torso.is_some() && d.lacks().next().is_some()),
            odd: d.is_some_and(|d| d.limb(seat).is_some_and(|l| Some(l.first) != it)), yard: matches!(k, Cog::Of | Cog::Child) && has(machina::unmakes), works: matches!(k, Cog::Of) && has(machina::makes),
            kids: me.children.iter().any(|c| s.p(*c).alive() && s.p(*c).age(&s.clock) < 13.0),
            years: it.map_or(1.0, |i| ((s.clock.t - dealings::had_since(s, i)) / (s.clock.year_days() as f64 * DAY)) as f32), sore: if k == Cog::Envy { dealings::sore(s, a, it) } else { 0.0 }, with: dealings::with(s, a, None), seat,
        }
    }
    /// What they have been through with them comes to mind before what anybody might say, and as often as it weighs. Nobody who has never
    /// had to do with one throws dice for it.
    fn recalls(&self, k: Cog, r: &mut Rng) -> Option<String> {
        use dealings::What::*;
        let fit: Vec<(f32, &Dealing, cogs::Lines)> = self.with.iter().filter_map(|d| {
            // (to its face one says other things than behind its back)
            let to = d.it == self.b;
            let ok = match k {
                Cog::Owing => to && matches!(d.what, Nursed | Saved | Kind),
                Cog::Amends => to && d.what == Did,
                Cog::Civil | Cog::Pity => to && matches!(d.what, Raised | Beside | Seen | Fond) && !(d.what == Seen && d.weight < 0.0),
                Cog::Order => to && matches!(d.what, Hurt | Sour),
                Cog::Envy => d.what == Replaced && (to || self.it.is_none_or(|q| q.id == d.it)),
                Cog::OfOurs => !to && matches!(d.what, Gone | Dead | Missed | Raised | Nursed | Saved | Kind | Did) && (matches!(d.what, Dead | Missed) || self.it.is_some_and(|q| q.id == d.it)),
                // (whose it is comes up when they are asked about theirs; and nobody owns up to somebody whom they do not trust)
                Cog::Of | Cog::Eyed => !to && (d.what != Did || self.warm < -0.12 || self.me.tie(self.b).is_some_and(|t| t.trust > 0.25)),
                _ => false,
            } && (d.other != self.b || d.what == Replaced || d.other == 0);
            let l: cogs::Lines = if !ok { &[] } else if to { cogs::to_it(d, self) } else { cogs::because(d, self) };
            (!l.is_empty()).then(|| (d.weight.abs() + 0.06, d, l))
        }).collect();
        if fit.is_empty() {
            return None;
        }
        let rest = match k { Cog::Owing | Cog::Amends => 0.0, Cog::Of | Cog::Eyed => 0.5, _ => 0.7 };
        let w: Vec<f32> = fit.iter().map(|x| x.0).chain([rest]).collect();
        let (_, d, l) = fit.get(r.weighted(&w))?;
        let t = *r.pick(l);
        Some(upper(&braces(t, |k| self.word_of(k, d))))
    }
    /// The words in braces that are about that and nothing else.
    fn word_of(&self, k: &str, d: &Dealing) -> String {
        let (s, a) = (self.s, self.me.id);
        let [they, them, their, _] = if self.warm < -0.12 { ["it", "it", "its", "itself"] } else { s.p(d.it).spoken_of() };
        match k {
            "it" => { let n = dealings::named(s, a, d.it); if n.starts_with("some ") { "one of them".into() } else { n } }
            "they" => they.into(),
            "them" => them.into(),
            "their" => their.into(),
            "They" => cap(they),
            "ago" => super::say::ago(((s.clock.t - d.when) / DAY).max(0.0)),
            "long" => span(&s.clock, (s.clock.t - d.when).max(DAY)),
            "other" => if d.other == 0 { "somebody".into() } else if d.other == self.b { "you".into() } else { whom(s, a, d.other) },
            "did" => dealings::did(d.act).into(),
            "job" => dealings::trade_of(s, a, d.it).into(),
            "place" => dealings::place_of(s, d.it),
            _ => self.word(k),
        }
    }
    fn word(&self, k: &str) -> String {
        let it = self.it;
        let [they, them, their, _] = it.map_or(["it", "it", "its", "itself"], |q| q.spoken_of());
        // one who thinks of it as a thing says so
        let [they, them, their] = if self.warm < -0.12 { ["it", "it", "its"] } else { [they, them, their] };
        match k {
            "it" => it.map_or("ours".into(), |q| if self.mine || self.me.tie(q.id).is_some_and(|t| t.known > 0.08) { q.given.clone() } else if self.you.id == q.id { "you".into() } else { "that one".into() }),
            "they" => they.into(),
            "them" => them.into(),
            "their" => their.into(),
            "They" => cap(they),
            "are" => "is".into(),
            "s" => "'s".into(),
            "long" => span(&self.s.clock, (self.years.max(0.0) as f64 * self.s.clock.year_days() as f64 * DAY).max(DAY)),
            "part" => word(self.seat).into(),
            "limb" => if self.seat == Seat::Torso { "body" } else { self.seat.kind() }.into(),
            "price" => count(it.map_or(400.0, |q| self.s.asking(self.me.id, q.id))),
            "pet" => it.map_or("you".into(), |q| pet_name(self.me.id, q)),
            "seen" => self.why.map_or("I've seen one".into(), |m| self.s.tell_as(m, self.me.id).trim_end_matches('.').to_string()),
            "day" => match self.s.clock.hour() { h if (4.0..12.0).contains(&h) => "morning", h if (12.0..18.0).contains(&h) => "afternoon", _ => "evening" }.into(),
            "built" => self.s.land.history.lore.people(self.me.culture).map(|p| p.built.clone()).filter(|t| !t.is_empty()).unwrap_or("They say that the first of them walked in by itself.".into()),
            "you" => if self.b == 0 { "you".into() } else { self.you.given.clone() },
            _ => String::new(),
        }
    }
}

/// What a child of the house calls the one that is there: the same word every day, and nobody else's word for it.
pub fn pet_name(kid: Id, it: &Person) -> String {
    let Some(d) = &it.droid else { return it.given.clone() };
    let v = cogs::pets(d.class());
    let k = hash(it.id as u64, &[kid as i64, 0xBE7]) as usize;
    // now and then it is only the front half of its name, for want of the teeth to say the rest
    if k % 5 == 0 && it.given.chars().count() > 5 && it.given.chars().all(|c| c.is_alphabetic()) {
        let short: String = it.given.chars().take(3).collect();
        return if short.ends_with(['a', 'e', 'i', 'o', 'u']) { short } else { format!("{short}ie") };
    }
    v[(k / 5) % v.len()].to_string()
}

// ----------------------------------------------------------------------- saying it

/// Put into words by `a`, for `b`: by one of them, or by somebody who was born. Which part it is about, if it is about one.
pub fn said(s: &Society, a: Id, b: Id, k: Cog, seat: Option<Seat>, r: &mut Rng) -> String {
    match Case::new(s, a, b, seat) {
        Some(m) => said_by(&m, k, r),
        None => {
            // (whoever is not one of them has nothing to say about being one)
            let k = if k.folks() { k } else if s.p(b).made() { Cog::Civil } else { Cog::Of };
            let q = View::new(s, a, b, k, seat);
            let k = match k {
                Cog::Order | Cog::Civil | Cog::Child | Cog::Eyed | Cog::Which if q.it.is_none() => Cog::Of,
                Cog::OfOurs | Cog::Seller | Cog::Selling if q.it.is_none() && !q.with.iter().any(|d| matches!(d.what, dealings::What::Dead | dealings::What::Missed)) => Cog::Of,
                k => k,
            };
            if let Some(l) = q.recalls(k, r) {
                return l;
            }
            let k = if k == Cog::OfOurs && q.it.is_none() { Cog::Of } else { k };
            let o = pick(&cogs::folk(k, &q), |l| Some(l), r).unwrap_or("Hm.");
            braces(o, |k| q.word(k))
        }
    }
}
/// What somebody says first to whoever has done something to one of them, or for one, before their eyes or so that they have been told, as long as
/// it is fresh. Nobody throws dice for it who has nothing of the kind to say.
pub(super) fn of_your_doing(s: &Society, who: Id, r: &mut Rng) -> Option<String> {
    use dealings::What::*;
    if s.p(who).made() {
        return None;
    }
    let q = View::new(s, who, PLAYER, Cog::Of, None);
    let days = |d: &Dealing| (s.clock.t - d.when) / DAY;
    let d = q.with.iter().find(|d| d.other == PLAYER && matches!(d.what, Seen | Dead | Cared) && d.weight.abs() > 0.05 && days(d) < 4.0)?;
    let l = cogs::of_you(d, &q);
    (!l.is_empty() && r.chance((0.35 + 1.5 * d.weight.abs()).min(0.9) * 0.6f32.powf(days(d) as f32))).then(|| super::talk::tone(upper(&braces(r.pick(l), |k| q.word_of(k, d))), s.p(who), r))
}
/// What somebody says who has been asked what they make of them all: what it is that has made them think so, if they know that themselves; and
/// then what anybody of their mind would say.
pub(super) fn asked_of_them(s: &Society, who: Id, r: &mut Rng) -> String {
    use dealings::What::*;
    let q = View::new(s, who, PLAYER, Cog::Of, None);
    let open = q.warm < -0.12 || q.me.tie(PLAYER).is_some_and(|t| t.trust > 0.25);
    let why = q.with.iter().filter(|d| !matches!(d.what, Own | Roof | Beside) && (open || d.what != Did)).map(|d| (d, if d.other == PLAYER && d.what != Replaced { cogs::of_you(d, &q) } else { cogs::because(d, &q) })).find(|x| !x.1.is_empty());
    let o = upper(&braces(pick(&cogs::folk(Cog::Of, &q), Some, r).unwrap_or("Hm."), |k| q.word(k)));
    match why { Some((d, l)) => format!("{} {o}", upper(&braces(r.pick(l), |k| q.word_of(k, d)))), None => o }
}
/// The same for a case that has been looked into already.
fn said_by(m: &Case, k: Cog, r: &mut Rng) -> String {
    said_but(m, k, &mut vec![], r)
}
/// The same, and nothing that it has said already since they began to talk, as long as there is anything else. (What has been said is
/// kept as it stands in the table: a voice that sticks does not say the same thing twice in the same way.)
pub(super) fn said_but(m: &Case, k: Cog, heard: &mut Vec<u32>, r: &mut Rng) -> String {
    let k = apt(m, k);
    let mut p = cogs::lines(k, m);
    // what only this model would say, as readily as the rest of its class together
    if matches!(k, Cog::Small | Cog::Aside) {
        if let Some(t) = makes::tint(m.d.model().id) {
            let whole = m.d.torso.is_some_and(|l| l.same_make(&m.d.head));
            let v: Vec<&'static str> = t.says.iter().chain(t.whole.iter().filter(|_| whole)).copied().collect();
            let w = if k == Cog::Small { p.v.iter().map(|l| l.0).sum::<f32>() * 0.9 } else { 4.0 } / v.len().max(1) as f32;
            p.v.extend(v.into_iter().map(|l| (w, l)));
        }
    }
    if m.class == Class::Labor && k.chat() && m.gist().is_some_and(|g| m.now - g.spoke < HOUR) && !(m.asked && r.chance(0.5)) {
        // it has said its piece for this hour: a word will do, and to a question it is mostly the right one
        p = Pool { v: cogs::grunts(k).iter().map(|l| (1.0, *l)).collect() };
    }
    let key = |l: &str| l.bytes().fold(0x811C_9DC5u32, |h, c| (h ^ c as u32).wrapping_mul(0x0100_0193));
    let l = pick(&p, |l| m.so(l).filter(|l| !heard.contains(&key(l))), r).or_else(|| pick(&p, |l| m.so(l), r)).unwrap_or_else(|| *r.pick(cogs::LAST[m.class as usize]));
    // ("yes" may be said as often as anybody likes)
    if l.len() > 14 {
        heard.push(key(l));
    }
    voice(m.fill(l, k, r), m.me, r)
}
fn pick(p: &Pool, ok: impl Fn(&'static str) -> Option<&'static str>, r: &mut Rng) -> Option<&'static str> {
    let v: Vec<(f32, &'static str)> = p.v.iter().filter_map(|(w, l)| Some((*w, ok(l)?))).collect();
    let w: Vec<f32> = v.iter().map(|l| l.0).collect();
    if v.is_empty() { None } else { Some(v[r.weighted(&w)].1) }
}

/// Whatever somebody has thought it would say: is it so? If not, the next thing that is.
fn apt(m: &Case, k: Cog) -> Cog {
    // (whoever is in a thing has no limb to miss: what was theirs is what the thing is made of)
    if matches!(m.perch, Perch::Wrought(_)) {
        match k {
            Cog::Story => return Cog::Before,
            Cog::Missing | Cog::Strange | Cog::Limp | Cog::Mended | Cog::Shed | Cog::Fitted | Cog::Astride | Cog::Worn | Cog::Spies => return Cog::Placed,
            _ => {}
        }
    }
    let whole = !m.lacking() && !m.strange();
    let ok = match k {
        Cog::Missing | Cog::Shed => m.lacking(),
        Cog::Strange => m.strange(),
        Cog::Fitted => m.d.has(m.seat) && m.seat != Seat::Head,
        Cog::Limp | Cog::Mended => m.d.has(m.seat),
        Cog::Story => m.seat != Seat::Head,
        Cog::Placed => !matches!(m.perch, Perch::About | Perch::Hand(_) | Perch::Bag(_) | Perch::Rig),
        Cog::InHand | Cog::Lifted | Cog::Aired => matches!(m.perch, Perch::Hand(_)),
        Cog::InBag => matches!(m.perch, Perch::Bag(_)),
        Cog::PutIn => matches!(m.perch, Perch::In(_) | Perch::Shelf | Perch::Heap),
        Cog::Down => m.portable() || m.fixed(),
        Cog::Torn => m.away >= 1.0 && m.goes() && m.me.role != Role::None,
        Cog::Back => m.goes() && m.me.post.is_some(),
        Cog::Ticket => m.ticket(),
        Cog::Astride => m.d.torso.is_some_and(|t| !t.same_make(&m.d.head)),
        Cog::Owed | Cog::Vowed => m.gist().is_some_and(|g| !g.vows.is_empty()),
        Cog::Kept | Cog::Broken => m.gist().is_some_and(|g| g.last.is_some()),
        Cog::Low => m.d.charge < 0.4 || m.plugged(),
        Cog::Worn => m.grade() <= 3 || m.worst() < 0.6,
        Cog::Town | Cog::House if m.talk == Talk::Nobody => false,
        // (there is no weather in a bag)
        Cog::Weather => !matches!(m.perch, Perch::Bag(_)),
        Cog::Kindred => m.talk == Talk::Made,
        Cog::Abroad => m.abroad(),
        Cog::Yard => m.yard_near(),
        Cog::Door => m.goes() && m.me.follows == 0,
        Cog::Spies => m.lacking(),
        Cog::Twin => m.d.twin().is_some(),
        Cog::Been => m.d.marks.is_some(),
        _ => true,
    };
    if ok {
        return k;
    }
    match k {
        Cog::Missing | Cog::Strange | Cog::Worn if !whole => if m.lacking() { Cog::Missing } else { Cog::Strange },
        Cog::Lifted | Cog::Aired | Cog::InHand | Cog::InBag | Cog::Placed | Cog::PutIn | Cog::Dropped if m.portable() || m.fixed() => match m.perch { Perch::Hand(_) => Cog::InHand, Perch::Bag(_) => Cog::InBag, Perch::About | Perch::Rig => Cog::Small, _ => Cog::Placed },
        Cog::Kindred => Cog::Hello,
        Cog::Weather => Cog::InBag,
        Cog::Abroad | Cog::Yard | Cog::Door | Cog::Spies | Cog::Twin | Cog::Been => Cog::Small,
        Cog::Back => Cog::Work,
        Cog::Torn | Cog::Ticket | Cog::Owed | Cog::Astride | Cog::Low | Cog::Down | Cog::Missing | Cog::Strange | Cog::Worn => Cog::Small,
        Cog::Vowed | Cog::Kept | Cog::Mended | Cog::Fitted => Cog::Thanks,
        Cog::Story => Cog::Before,
        _ => Cog::Mutter,
    }
}

/// An ordinary matter, as it is for one of them; nothing, where anybody's words will do.
fn own_way(t: &Topic) -> Option<(Cog, Option<Seat>)> {
    let limb = |x: &str| match x { "leg" => Some(Seat::LegR), "arm" => Some(Seat::ArmR), _ => None };
    Some((match t {
        Topic::Droid(k, s) => return Some((*k, *s)),
        Topic::Greet => Cog::Hello, Topic::Bye => Cog::Bye, Topic::Weather => Cog::Weather, Topic::Work => Cog::Work, Topic::Small => Cog::Small, Topic::Feeling => Cog::Mood, Topic::Dream => Cog::Dream, Topic::Thanks => Cog::Thanks,
        Topic::Agree => Cog::Yes, Topic::Refuse | Topic::NoCoat | Topic::Flirt => Cog::No, Topic::Sorry => Cog::Sorry, Topic::Laugh => Cog::Laugh, Topic::Joke => Cog::Joke, Topic::Compliment => Cog::Praise, Topic::Comfort | Topic::Safe => Cog::Comfort,
        Topic::Insult => Cog::Insult, Topic::Town => Cog::Town, Topic::Family => Cog::House, Topic::Fear => Cog::Fear, Topic::Pain => Cog::Pain, Topic::Yield => Cog::Yield, Topic::Threat => Cog::Threat, Topic::Beg | Topic::LendMe => Cog::Beg, Topic::Pray => Cog::Pray,
        Topic::Lonely | Topic::Whoses => Cog::Lonely, Topic::Mutter | Topic::Leave | Topic::Nobody => Cog::Mutter, Topic::Touched(_, true) => Cog::Touched, Topic::Touched(_, false) => Cog::Shrunk, Topic::Held(_) | Topic::Shut => Cog::Held, Topic::Tethered(4) => Cog::Plead, Topic::Tethered(_) => Cog::Tied, Topic::Plea | Topic::Beseech => Cog::Plead,
        Topic::Sell => Cog::Serve,
        Topic::Collared(_) => Cog::Collared, Topic::Loosed(_) => Cog::Shrunk, Topic::Adrift => Cog::Adrift, Topic::Need | Topic::Hunger => Cog::Low, Topic::InLine => Cog::Small, Topic::Freed => Cog::Laugh,
        Topic::Burst(f, _) => match *f { "fear" => Cog::Fear, "pain" => Cog::Pain, _ => Cog::Mood },
        Topic::Arms(k, x) => match k {
            Say::Struck => Cog::Pain,
            Say::Covered | Say::Again | Say::Elsewhere => Cog::Covered,
            Say::Numb => return Some((Cog::Limp, limb(x))),
            Say::Burning => Cog::Burning,
            Say::Still | Say::Dreamt | Say::Asleep | Say::Flinch | Say::Away => Cog::Haunted,
            Say::Console | Say::Same => Cog::Comfort,
            Say::After => Cog::Defied,
            Say::Unrest | Say::Never => Cog::Small,
            _ => return None,
        },
        _ => return None,
    }, None))
}

/// One line from `a` to `b`, if it is one that has words of its own for it.
pub fn line(s: &Society, a: Id, b: Id, t: &Topic, r: &mut Rng) -> Option<String> {
    match t {
        Topic::Droid(k, seat) => Some(said(s, a, b, *k, *seat, r)),
        Topic::Tale(m) if s.p(a).made() && m.to == a && m.by != a && m.by != b && m.act.weigh().0 < 0.0 => Some(tells_of_itself(s, a, m, r)),
        _ if s.p(a).made() => own_way(t).map(|(k, seat)| said(s, a, b, k, seat, r)),
        // a child of the house, to theirs
        Topic::Greet | Topic::Small if s.p(b).made() && s.p(a).age(&s.clock) < 13.0 && s.p(a).age(&s.clock) >= 4.0 && lives_with(s, a, b) => Some(said(s, a, b, Cog::Child, None, r)),
        _ => None,
    }
}
/// What has been done to it, as it tells that itself. Who has made it fast, or taken it off what it stood on, is told as who has put it
/// there, for as long as it is there.
fn tells_of_itself(s: &Society, a: Id, m: &Memory, r: &mut Rng) -> String {
    let p = s.p(a);
    let d = p.droid.as_ref().expect("made");
    let held = m.act == Deed::Seized && d.berth.fixed() && p.perch.as_ref().is_some_and(|q| q.by == m.by);
    let l = *r.pick(cogs::done_to_it(d.class(), held));
    let o = braces(l, |k| match k {
        "tale" => s.tell_as(m, a),
        "since" => span(&s.clock, s.clock.t - m.when),
        "by" => if m.by == 0 { "somebody".into() } else { s.name(m.by) },
        _ => String::new(),
    });
    voice(o, p, r)
}
/// Are they under one roof, or is it the one that belongs to their people?
fn lives_with(s: &Society, a: Id, it: Id) -> bool {
    let (p, q) = (s.p(a), s.p(it));
    let o = q.droid.as_ref().map_or(0, |d| d.owner);
    o != 0 && (o == p.mother || o == p.father || o == a) || p.home.is_some() && p.home.map(|h| (h.town, h.lot)) == q.home.map(|h| (h.town, h.lot)) && q.role == Role::Servant
}

/// How far gone its voice is for good: 0 as it left the works .. 1 hardly one any more. That is a matter of the head, and of what
/// there is left to speak with. (What has just been put through it passes off: `Person::broken_up`.)
pub fn failing(p: &Person) -> f32 {
    let Some(d) = &p.droid else { return 0.0 };
    let age = (1.0 - d.head.sound() / 0.86).max(0.0).powf(1.7);
    let faint = ((0.10 - d.charge) / 0.10).clamp(0.0, 1.0) * 0.5;
    (0.95 * age + faint + if d.boot > 0.0 { 0.3 } else { 0.0 }).clamp(0.0, 1.0)
}

/// The same words out of that throat: in capitals if it was drawn so, from a long way down, or in pieces. Words stick, are said
/// twice, are lost; or one is louder than was meant. What is said is still what was meant.
pub fn voice(o: String, p: &Person, r: &mut Rng) -> String {
    let Some(d) = &p.droid else { return o };
    let manner = makes::tint(d.model().id).map_or(Manner::Plain, |t| t.manner);
    let mut o = upper(&o);
    if manner == Manner::Slow {
        o = format!("... {}", o.trim_start_matches(['.', ' ']).replace(". ", "... "));
    }
    let k = failing(p);
    if k > 0.03 {
        o = crackle(&o, k, d.class(), r);
    }
    // what current has left of it, or a blow on the head, comes last of all, and passes off
    if p.broken_up() > 0.12 {
        o = super::spark::voice(&o, p, r);
    }
    if p.mood.anger > 0.6 && o.ends_with('.') && !o.ends_with("..") {
        o.pop();
        o.push('!');
    }
    // with a bell in both ears one cannot hear how loud one is
    if manner == Manner::Caps || manner == Manner::Loud && r.chance(0.7) || p.body.ring > 0.4 && r.chance(p.body.ring) {
        o = o.to_uppercase();
    }
    o
}
/// Sentences begin with capitals, whatever was dropped into them.
fn upper(o: &str) -> String {
    let v: Vec<char> = o.chars().collect();
    let (mut out, mut start) = (String::with_capacity(o.len()), true);
    for (i, c) in v.iter().copied().enumerate() {
        if start && c.is_alphabetic() {
            out.extend(c.to_uppercase());
            start = false;
        } else {
            out.push(c);
            let next = v.get(i + 1).copied();
            let ends = matches!(c, '!' | '?') || c == '.' && next != Some('.') && (i == 0 || v[i - 1] != '.');
            start = ends && !next.is_some_and(|n| n.is_alphanumeric()) || start && !c.is_alphanumeric();
        }
    }
    out
}
/// In pieces, the more of them the further gone it is.
pub fn crackle(t: &str, k: f32, c: Class, r: &mut Rng) -> String {
    let words: Vec<&str> = t.split(' ').collect();
    let mut out: Vec<String> = Vec::with_capacity(words.len() + 4);
    let mut lost = 0;
    for (i, w) in words.iter().enumerate() {
        let letters = w.chars().filter(|c| c.is_alphabetic()).count();
        let plain = letters >= 2 && w.chars().next().is_some_and(|c| c.is_alphabetic()) && letters == w.trim_end_matches(['.', ',', '!', '?']).chars().count();
        if !plain {
            out.push(w.to_string());
            continue;
        }
        let ends = w.ends_with(['.', '!', '?']);
        let first: String = w.chars().take_while(|c| !"aeiouyAEIOUY".contains(*c)).take(2).collect();
        let x = r.f32();
        // (never two words together, and never the one that ends it: then nobody would know what had been said)
        if x < 0.26 * (k - 0.32).max(0.0) && letters > 3 && !ends && i > 0 && lost * 5 < i && !w.chars().next().is_some_and(|c| c.is_uppercase()) {
            lost += 1;
            out.push(match c { Class::Basic => "[...]", Class::Fembot => "mm,", Class::Nandroid => "the, the,", Class::Labor => "...", Class::Misc => "krrt," }.into());
        } else if x < 0.10 + 0.20 * k && x > 0.10 && !first.is_empty() && first.len() < w.len() {
            // it sticks
            let (a, b) = (first.to_lowercase(), &w[first.len()..]);
            let lead = if w.chars().next().is_some_and(|c| c.is_uppercase()) { first.clone() } else { a.clone() };
            out.push(if r.chance(0.35 * k) { format!("{lead}-{a}-{a}{b}") } else { format!("{lead}-{a}{b}") });
        } else if x < 0.34 + 0.16 * k && x > 0.34 && letters <= 4 && !ends {
            // and is said twice
            out.push(w.to_string());
            out.push(w.to_lowercase());
        } else if x > 1.0 - 0.07 * k && letters > 3 {
            out.push(w.to_uppercase());
        } else {
            out.push(w.to_string());
        }
    }
    let mut o = out.join(" ");
    // the end of it goes round again
    if words.len() > 3 && r.chance(0.38 * k) {
        let end = words[words.len() - 2..].join(" ");
        if end.chars().next().is_some_and(|c| c.is_alphabetic()) && !end[..end.len() - 1].contains(['.', '!', '?']) {
            o += " ";
            o += &cap(&end);
        }
    }
    o
}

/// A hand on its arm, or both arms round it, as it is written down. Whoever has nothing to step back on says no, and that is the
/// end of it.
pub fn touched(p: &Person, hug: bool, well: bool) -> String {
    let (n, [they, them, ..]) = (&p.given, p.spoken_of());
    let up = cap(they);
    let d = p.droid.as_deref();
    let (hands, lies) = (d.map_or(2, |d| d.able().hands), d.is_some_and(|d| d.go() == Go::Not));
    match (hug, well) {
        (true, true) if lies => format!("You hold {n} against your coat for a while. {up} says nothing, and hums."),
        (true, false) if lies => format!("You go to take {n} up and hold {them}. {up} asks you not to, and you do not."),
        (false, true) if lies => format!("You lay a hand on the side of {n}'s head. It is cool, and {they} leans into it, as far as {they} can."),
        (_, false) if lies => format!("You reach out to {n}. {up} asks you not to, and you do not."),
        (true, true) if hands == 0 => format!("You put your arms round {n}. There is nothing for {them} to do it back with, and {they} leans."),
        (true, true) => format!("You put your arms round {n}. {up} does not seem to know where the arms go. Then {they} does."),
        (true, false) => format!("You go to hug {n}. {up} takes a step back, and apologises for it."),
        (false, true) if hands > 0 => format!("You touch {n}'s arm. {up} looks at your hand, and leaves it there."),
        (false, true) => format!("You put a hand on {n}'s shoulder. {up} leaves it there."),
        (false, false) => format!("You touch {n}. {up} moves out from under it."),
    }
}

/// The same matter as one of the cues for whoever is carried about (`plaint`), for as far as it has anything to say of its own there:
/// about whose hands those are, and where it was until now. It comes to mind as often as what any of them would say.
pub(super) fn cue(s: &Society, id: Id, to: Id, c: super::plaint::Cue, r: &mut Rng) -> Option<String> {
    use super::plaint::Cue::*;
    let alone = s.p(id).gist().is_none_or(|g| g.about == 0);
    let k = match c {
        Lifted => Cog::Lifted,
        TakenOut => Cog::Lifted,
        OutOfBag => Cog::Aired,
        SetDown | Dropped => Cog::Dropped,
        Kicked | Thrown => Cog::Rolled,
        PutIn => Cog::PutIn,
        Alone => Cog::Lonely,
        Mutter => Cog::Mutter,
        Beg => Cog::Down,
        Greets => if r.chance(0.5) { Cog::Hello } else { Cog::Placed },
        Mate => if alone && r.chance(0.6) { Cog::Aside } else { Cog::Kindred },
        _ => return None,
    };
    // (a labour robot that has said its piece for this hour says it all the same if it is dropped)
    r.chance(0.5).then(|| said(s, id, to, k, None, r))
}

/// How loudly it is said, 0 .. 1.
pub fn loud(k: Cog) -> f32 {
    match k { Cog::Pain | Cog::Fear | Cog::Burning | Cog::Rolled | Cog::Lonely => 1.0, Cog::Yard | Cog::Mine => 0.6, Cog::Woken | Cog::Shed | Cog::Threat | Cog::Defied | Cog::Plead | Cog::Lifted => 0.7, Cog::Mutter | Cog::Pray | Cog::Aside | Cog::Haunted | Cog::Eyed | Cog::Head => 0.25, _ => 0.5 }
}
/// What the hands do meanwhile, of whoever has any; and what those of whoever is listening do.
pub fn gesture(k: Cog, seat: Option<Seat>, r: &mut Rng) -> Act {
    match k {
        Cog::Hello | Cog::Bye => Act::Wave,
        Cog::Strange | Cog::Story if seat.is_none_or(|s| s.arm()) => Act::SeeHand,
        Cog::Missing if seat.is_none_or(|s| s.arm()) => Act::MissArm,
        Cog::Laugh => Act::Laugh,
        Cog::Insult | Cog::Threat | Cog::Order | Cog::Eyed | Cog::Head => Act::Point,
        Cog::No | Cog::Defied | Cog::Stay | Cog::Selling => Act::ShakeHead,
        Cog::Yes | Cog::Thanks | Cog::Praised | Cog::Vowed | Cog::Cowed => Act::Nod,
        Cog::Torn | Cog::Owed | Cog::Beg | Cog::Want | Cog::Yard => Act::Wring,
        Cog::Mine => Act::Point,
        Cog::Mood | Cog::Worn | Cog::Haunted => *r.pick(&[Act::HugSelf, Act::Shrug, Act::Gesture]),
        Cog::Envy => Act::CrossArms,
        Cog::Twin | Cog::Which => Act::None,
        Cog::Been => *r.pick(&[Act::RubNeck, Act::HugSelf, Act::None]),
        Cog::Warned => *r.pick(&[Act::Point, Act::CrossArms]),
        Cog::Comfort | Cog::Civil | Cog::Owing => Act::Nod,
        Cog::Amends => *r.pick(&[Act::RubNeck, Act::HugSelf]),
        _ => *r.pick(&[Act::Gesture, Act::Explain]),
    }
}

// ----------------------------------------------------------------------- what comes up

/// What would come up between these two just now that has to do with one of them being what it is, and how readily.
pub fn on_mind(s: &Society, a: Id, b: Id) -> Vec<(f32, Topic)> {
    if s.p(a).made() { of_itself(s, a, b) } else { of_them(s, a, b) }
}

/// Of itself: whatever is most the matter, and then its work, and then nothing in particular.
fn of_itself(s: &Society, a: Id, b: Id) -> Vec<(f32, Topic)> {
    let Some(m) = Case::new(s, a, b, None) else { return vec![] };
    let d = m.d;
    let mut v: Vec<(f32, Topic)> = vec![];
    let mut add = |w: f32, k: Cog, s: Option<Seat>| if w > 0.03 { v.push((w, Topic::Droid(k, s))) };
    let near = (0.35 + 0.6 * m.trust.max(0.0) + 0.5 * m.like.max(0.0) + 0.3 * m.known).min(1.5);
    let (fret, talk) = (0.6 + 0.8 * m.temper().neuro, 0.6 + 0.8 * m.temper().extra);
    let g = m.gist();
    // ---- there are two of it. To the other one there is nothing to be asked, and to anybody else there is not much to be said of anything besides, for a week or two
    if let Some(t) = d.twin() {
        let two = s.twins_of(a);
        let days = ((s.clock.t - t.when) / DAY) as f32;
        add(if two.contains(&b) { 6.0 } else if two.is_empty() { 0.0 } else { (0.2 + 1.8 * (-days / 20.0).exp()) * talk }, Cog::Twin, None);
    }
    // ---- it has hung in the scrap works, and has come out. It does not speak of it to everybody; and there are evenings when it does
    if let Some(m) = d.marks.as_deref() {
        let days = ((s.clock.t - m.out) / DAY) as f32;
        add((0.12 + 1.5 * m.deep() * near) * (0.4 + 0.9 * (-days / 30.0).exp()), Cog::Been, None);
    }
    // ---- the parts
    for seat in &Seat::ALL[1..] {
        if d.lacks().any(|s| s == *seat) {
            add(if *seat == Seat::Torso { 1.3 } else { 0.9 } * fret * (0.4 + 0.6 * near), Cog::Missing, Some(*seat));
        } else if let Some(l) = d.limb(*seat).filter(|l| l.first != a) {
            add((1.0 - d.own[*seat as usize - 1]) * 1.1 * near + if l.seat != *seat { 0.3 } else { 0.0 }, Cog::Strange, Some(*seat));
        }
    }
    add(((0.62 - d.head.sound()).max(0.0) * 1.6 + (0.45 - m.worst()).max(0.0)) * near, Cog::Worn, None);
    add((0.24 - d.charge).max(0.0) * 22.0, Cog::Low, None);
    if m.plugged() {
        add(1.4, Cog::Low, None);
    }
    // ---- where it has got to
    match m.perch {
        Perch::In(_) | Perch::Shelf | Perch::Heap | Perch::Left => {
            add(2.4 * talk, Cog::Placed, None);
            if m.talk == Talk::Grown && !d.boot.is_sign_negative() {
                add(1.0 * (0.4 + d.dread + (1.0 - d.govern) * 0.6 + 0.3 * m.trust).max(0.1), Cog::Down, None);
            }
        }
        Perch::Hand(_) => add(1.8 * talk, Cog::InHand, None),
        Perch::Bag(_) => add(2.2 * talk, Cog::InBag, None),
        Perch::Rig => add(1.0, Cog::Astride, None),
        Perch::Wrought(_) => add(3.0 * talk, Cog::Placed, None),
        Perch::About => {}
    }
    if d.torso.is_some_and(|t| t.class != d.head.class) {
        add(1.1, Cog::Astride, None);
    }
    // ---- where it ought to be, and is not
    if m.goes() && d.away > 2.0 && m.me.role != Role::None {
        add(d.compelled(m.temper().consc, m.temper().agree) * (0.3 + 0.12 * d.away).min(1.8) * 1.3, Cog::Torn, None);
    }
    if m.ticket() {
        add(1.6, Cog::Ticket, None);
    }
    // ---- and where it is being taken; or would be, if anybody were to ask
    if m.me.follows != 0 || d.berth.bearer().is_some() {
        if m.yard_near() {
            add(3.0 * (0.4 + d.dread + 0.6 * m.temper().neuro), Cog::Yard, None);
        } else if m.abroad() {
            add(1.8 * talk, Cog::Abroad, None);
        }
    } else if b == PLAYER && m.goes() && !m.ticket() {
        let l = super::coax::lean(s, a, b).map_or(0.0, |l| l.odds);
        add(4.0 * (l - 0.60).max(0.0), Cog::Door, None);
    }
    // ---- what has been said to it
    if let Some(w) = g.and_then(|g| g.vows.iter().find(|w| w.by == b)) {
        let gone = ((s.clock.t - w.when) / (w.till - w.when).max(1.0)) as f32;
        add((0.4 + 1.2 * gone.clamp(0.0, 1.0)) * fret, Cog::Owed, None);
    }
    if m.dark_h > 0.0 && d.past.iter().rev().find(|p| p.what == Change::Woken).is_some_and(|p| s.clock.t - p.when < 0.6 * DAY) {
        add(1.0, Cog::Woken, None);
    }
    if m.talk == Talk::Made {
        // ---- to one of its own
        let alone = g.is_none_or(|g| g.about == 0);
        add(if alone { 2.8 } else { 0.0 }, Cog::Aside, None);
        add(1.3 * (1.2 - m.known), Cog::Kindred, None);
        add(if s.p(b).droid.as_ref().is_some_and(|d| d.dread > 0.4) { 1.0 } else { 0.0 }, Cog::Comfort, None);
    } else {
        add(if m.owned() { 0.45 } else { 0.25 }, Cog::House, None);
        add(0.35 * m.like.max(0.0), Cog::Praise, None);
        add(0.3, Cog::Town, None);
    }
    // ---- and what anybody talks about
    let (f, x) = m.me.mood.top();
    let _ = f;
    add(0.35 + 1.4 * x * (0.4 + m.trust.max(0.0)), Cog::Mood, None);
    add(0.8, Cog::Work, None);
    add(1.7 * talk, Cog::Small, None);
    add(0.45, Cog::Weather, None);
    add(0.22 * (1.0 + m.known), Cog::Dream, None);
    add(if m.is("joker") || m.is("playful") { 0.9 } else { 0.16 }, Cog::Joke, None);
    add(if m.like < -0.3 { 0.9 * (0.4 + m.temper().aggro) } else { 0.0 }, Cog::Insult, None);
    add(if m.me.lore.dread.iter().any(|d| d.now(s.clock.t) > 0.2 && d.by != b) { 0.9 * near } else { 0.0 }, Cog::Haunted, None);
    v
}

/// Of them, by people: to the one before them, about their own, or about all of them.
fn of_them(s: &Society, a: Id, b: Id) -> Vec<(f32, Topic)> {
    let (x, y) = (s.p(a), s.p(b));
    let mut v: Vec<(f32, Topic)> = vec![];
    let mut add = |w: f32, k: Cog| if w > 0.03 { v.push((w, Topic::Droid(k, None))) };
    let age = x.age(&s.clock);
    if b < PLAYER || age < 4.0 {
        return v;
    }
    // (whoever has had to do with them has something to say about it, and whoever has not has only heard things said)
    let been = dealings::with(s, a, None);
    // (let go for one, or out of work, and there it stands and does what they did)
    let sore = if age >= 18.0 { dealings::sore(s, a, y.made().then_some(b)) } else { 0.0 };
    if let Some(d) = &y.droid {
        // (there are two of that one, and they know it)
        if let Some(t) = d.twin().filter(|t| t.kind != super::double::Kind::Moved) {
            let two = s.twins_of(b);
            let met = |i: Id| x.tie(i).is_some_and(|t| t.known > 0.05);
            let told = x.memory.iter().any(|m| m.act == Deed::Copied && (m.to == b || two.contains(&m.to)));
            let days = ((s.clock.t - t.when) / DAY) as f32;
            if !two.is_empty() && (told || met(b) && two.iter().any(|i| met(*i))) {
                add((0.3 + 2.4 * (-days / 12.0).exp()) * if age < 13.0 { 2.0 } else { 1.0 }, Cog::Which);
            }
        }
        if age < 13.0 {
            add(if lives_with(s, a, b) { 6.0 } else { 0.4 }, Cog::Child);
            return v;
        }
        let (warm, uneasy) = regard(s, a, Some(b));
        // who thinks of it as a thing does not talk to it about the weather
        add(3.0 * (0.12 - warm).clamp(0.0, 0.7) * 3.0 + if d.owner == a { 0.7 } else { 0.0 }, Cog::Order);
        add(1.0 + 3.2 * warm.max(0.0) - 0.8 * uneasy, Cog::Civil);
        // (it has said no to them, or they cannot look at it any more; and there is somewhere in the town that takes anything)
        if d.owner == a && age >= 18.0 && s.house_in(x.town, false).is_some() {
            let balked = x.memory.iter().any(|m| m.act == Deed::Balked && m.by == b && s.clock.t - m.when < 8.0 * DAY);
            let hard = (0.55 - x.nature().temper.empathy).max(0.0) + 0.4 * (-warm).max(0.0);
            add(hard * if balked { 4.0 } else { 0.5 } * (0.4 + x.mood.anger), Cog::Warned);
        }
        add(sore * 1.2 * (d.owned() && y.role != Role::Servant) as u8 as f32, Cog::Envy);
        add(if d.dread > 0.5 || d.lacks().next().is_some() { 0.8 * warm.max(0.0) } else { 0.0 }, Cog::Pity);
        if let Some((w, k)) = dealings::has_to_say(s, a, b, &been) {
            add(w, k);
        }
        return v;
    }
    if age < 18.0 {
        return v;
    }
    // ---- to somebody like themselves
    let seen = book::seen_among(x.culture).max(s.land.towns.get(x.town as usize).map_or(0.0, |t| book::seen_among(t.culture)));
    let own = x.ties.iter().any(|t| s.p(t.who).droid.as_ref().is_some_and(|d| d.owner == a && s.p(t.who).alive()));
    let weighs = been.iter().filter(|d| !matches!(d.what, dealings::What::Own | dealings::What::Roof | dealings::What::Beside) && d.other != b).map(|d| d.weight.abs()).fold(0.0, f32::max);
    add((seen / 40.0).min(0.32) + 0.9 * weighs.min(1.2), Cog::Of);
    add((seen / 90.0).min(0.14), Cog::Head);
    add(if own { 0.5 } else { 0.0 } + if been.iter().any(|d| d.what == dealings::What::Gone) { 1.6 } else { 0.0 }, Cog::OfOurs);
    add(sore * (seen / 30.0).clamp(0.3, 0.6), Cog::Envy);
    v
}

/// What two of whom one was made would talk about just now. Nothing, if anybody's subjects will do.
pub fn topic(s: &Society, a: Id, b: Id, r: &mut Rng) -> Option<Topic> {
    let (x, y) = (s.p(a), s.p(b));
    if !x.made() && !y.made() {
        return None;
    }
    let mut v = on_mind(s, a, b);
    if x.made() {
        if y.mood.grief > 0.4 && r.chance(0.5) {
            return Some(Topic::Comfort);
        }
        // what it has seen is as good as what anybody else has: better, for nobody minds it being there
        let now = s.clock.t;
        let tale = x.memory.iter().filter(|m| m.by != b && m.by != a && !matches!(m.act, Deed::Nightmare) && m.act.weigh().1 >= 0.2 && m.vivid(now) > 0.12 && !y.memory.iter().any(|o| o.act == m.act && o.by == m.by && o.to == m.to)).max_by(|p, q| p.vivid(now).total_cmp(&q.vivid(now)));
        if let Some(m) = tale.filter(|_| r.chance(0.28)) {
            return Some(Topic::Tale(m.clone()));
        }
    } else if v.iter().all(|t| !matches!(t.1, Topic::Droid(Cog::Order, _))) || r.chance(0.35) {
        // (somebody who takes it for somebody talks to it as to anybody, most of the time)
        let (warm, _) = regard(s, a, Some(b));
        if r.chance((0.35 + 0.8 * warm).clamp(0.0, 0.75)) {
            return None;
        }
    }
    v.retain(|t| t.0 > 0.0);
    if v.is_empty() {
        return None;
    }
    let w: Vec<f32> = v.iter().map(|t| t.0).collect();
    Some(v.swap_remove(r.weighted(&w)).1)
}

/// What `a` says to what `b` has said, where one of them was made. Nothing in particular: then as anybody would answer.
pub fn reply(s: &Society, a: Id, b: Id, to: &Topic, r: &mut Rng) -> Option<Topic> {
    let (x, y) = (s.p(a), s.p(b));
    let droid = |k: Cog| Some(Topic::Droid(k, None));
    let like = x.tie(b).map_or(0.0, |t| t.like);
    if let Some(d) = &x.droid {
        let ph = x.nature();
        let t = &ph.temper;
        return match to {
            Topic::Greet | Topic::Droid(Cog::Hello, _) => droid(Cog::Hello),
            Topic::Bye | Topic::Droid(Cog::Bye, _) => droid(Cog::Bye),
            Topic::Joke | Topic::Droid(Cog::Joke, _) => droid(Cog::Laugh),
            Topic::Compliment | Topic::Droid(Cog::Praise, _) => droid(if like > -0.2 { Cog::Praised } else { Cog::Shrugged }),
            Topic::Insult | Topic::Droid(Cog::Insult | Cog::Envy, _) => droid(if t.aggro > 0.62 { Cog::Insult } else { Cog::Stung }),
            Topic::Threat => droid(if t.neuro + 0.4 * d.govern > 0.85 { Cog::Cowed } else { Cog::Defied }),
            Topic::Flirt => droid(Cog::No),
            Topic::Sorry => droid(if like < -0.4 { Cog::Stung } else { Cog::Thanks }),
            Topic::Feeling | Topic::Droid(Cog::Mood, _) if y.mood.sadness > 0.35 || y.mood.grief > 0.3 => droid(Cog::Comfort),
            // told what to do: it does it, unless there is nothing left in there that has to
            Topic::Droid(Cog::Order, _) => droid(if d.compelled(t.consc, t.agree) > 0.3 || d.owner == b { Cog::Yes } else if t.aggro > 0.55 { Cog::Defied } else { Cog::No }),
            Topic::Droid(Cog::Civil, _) => droid(*r.pick(&[Cog::Thanks, Cog::Thanks, Cog::Want, Cog::Mood, Cog::Work])),
            Topic::Droid(Cog::Pity, _) => droid(if d.lacks().next().is_some() { Cog::Missing } else { Cog::Thanks }),
            Topic::Droid(Cog::Child, _) => droid(*r.pick(&[Cog::Hello, Cog::Yes, Cog::Joke, Cog::Praise])),
            Topic::Droid(Cog::Owing, _) => droid(Cog::Praised),
            Topic::Droid(Cog::Warned, _) => droid(if t.neuro + 0.4 * d.govern > 0.62 || d.marks.is_some() { Cog::Cowed } else { Cog::Defied }),
            // (sorry is not a thing that one of them has often been told. What it says depends on who is saying it)
            Topic::Droid(Cog::Amends, _) => droid(if like < -0.45 { Cog::Shrugged } else if x.tie(b).is_some_and(|t| t.fear > 0.45) { Cog::Yes } else { Cog::Comfort }),
            Topic::Droid(Cog::Aside, _) => droid(if r.chance(0.7) { Cog::Aside } else { Cog::Laugh }),
            // (whoever has it on did not ask for it, mostly)
            Topic::Droid(Cog::Mine, _) => droid(*r.pick(&[Cog::Sorry, Cog::Strange, Cog::Strange])),
            Topic::Droid(Cog::Kindred, _) => droid(*r.pick(&[Cog::Whose, Cog::Kindred, Cog::Story, Cog::Before])),
            Topic::Droid(Cog::Missing | Cog::Strange | Cog::Torn | Cog::Low | Cog::Worn | Cog::Haunted | Cog::Placed, _) if r.chance(0.6) => droid(Cog::Comfort),
            Topic::Where(..) | Topic::Sight(..) | Topic::Avoid(_) | Topic::Arms(..) | Topic::Tale(_) => None,
            _ => topic(s, a, b, r),
        };
    }
    // ---- somebody who was born, spoken to by one of them
    let Topic::Droid(k, _) = to else { return None };
    let (warm, _) = regard(s, a, Some(b));
    if x.age(&s.clock) < 13.0 {
        return droid(Cog::Child).filter(|_| lives_with(s, a, b)).or(Some(Topic::Greet));
    }
    match k {
        Cog::Hello => if warm > -0.1 { Some(Topic::Greet) } else { droid(Cog::Order) },
        Cog::Bye => Some(Topic::Bye),
        Cog::Joke => if warm > 0.0 { Some(Topic::Laugh) } else { droid(Cog::Order) },
        Cog::Praise => Some(Topic::Thanks),
        Cog::Insult | Cog::Threat | Cog::Defied => Some(if warm < 0.1 { Topic::Insult } else { Topic::Sorry }),
        Cog::Missing | Cog::Strange | Cog::Worn | Cog::Low | Cog::Torn | Cog::Haunted | Cog::Placed | Cog::Astride | Cog::Beg | Cog::Mood | Cog::Shed | Cog::Pain => if warm > 0.1 { if r.chance(0.5) { Some(Topic::Comfort) } else { droid(Cog::Civil) } } else { droid(Cog::Order) },
        Cog::Down | Cog::Plead | Cog::Want | Cog::Owed | Cog::Door | Cog::Spies => if warm > 0.25 { Some(Topic::Sorry) } else { Some(Topic::Refuse) },
        _ => None,
    }
}

impl Society {
    /// How many will have gone past somebody who has been put somewhere, since then. Nobody has counted, and it would know: so many as
    /// go by such a place in an hour in which people are about.
    fn passers(&self, id: Id, from: f64) -> u16 {
        let (now, q) = (self.clock.t, self.p(id));
        if q.droid.as_ref().is_none_or(|d| d.berth.bearer().is_some() || d.go() != Go::Not && !d.berth.fixed()) {
            return 0;
        }
        let (x, z) = (q.at[0].floor() as i32, q.at[2].floor() as i32);
        let by_the_hour = match self.land.lot_at(x, z) {
            Some(l) => { let a = self.land.towns[l.0 as usize].lots[l.1 as usize].order.arch; if super::folk::sells(a) || super::trade::civic(a) { 2.2 } else { 0.3 } }
            None if self.land.town_at(x, z).is_some() => (self.souls(q.town as usize) as f32 / 90.0).clamp(0.5, 9.0),
            None => 0.05,
        };
        let hours = ((now - from) / HOUR).clamp(0.0, 24.0);
        let about = (0..hours.ceil() as i32).filter(|h| (7.0..22.0).contains(&(now / HOUR - *h as f64 - 0.5).rem_euclid(24.0))).count() as f64;
        let n = by_the_hour * about.min(hours) as f32;
        let mut r = Rng::new(hash(self.seed, &[id as i64, now as i64, 0x9A55]));
        (n + r.normal(0.0, 0.5) * n.sqrt()).round().clamp(0.0, 400.0) as u16
    }
    /// It has been said; and something has come of it. `a` has said this to `b`.
    pub(super) fn heed_droid(&mut self, a: Id, b: Id, t: &Topic, l: &str) {
        let now = self.clock.t;
        if self.p(a).made() && l.split_whitespace().count() > 3 {
            self.p_mut(a).gist_mut().spoke = now;
        }
        let Topic::Droid(k, _) = t else { return };
        self.came_of(a, b, *k);
    }
    /// What is different for it afterwards. It does whoever was made good to have said it to somebody who would know; and there are
    /// things that one does not say to one of them and have it be as if nothing had been said.
    fn came_of(&mut self, a: Id, b: Id, k: Cog) {
        if a < PLAYER || b < PLAYER || a == b {
            return;
        }
        let now = self.clock.t;
        let both = self.p(a).made() && self.p(b).made();
        match k {
            // people, among themselves
            _ if !self.p(a).made() && !self.p(b).made() => self.of_one_mind(a, b, 0.12),
            Cog::Aside | Cog::Kindred | Cog::Comfort | Cog::Missing | Cog::Strange if both => {
                for i in [a, b] {
                    if let Some(d) = self.p_mut(i).droid.as_deref_mut() {
                        d.dread *= 0.985;
                    }
                }
                // and whoever knew the one whose arm that was says so
                self.whose_it_was(a, b);
            }
            Cog::Order | Cog::Envy if self.p(b).made() => {
                let hurt = self.p(b).nature().temper.neuro;
                let q = self.p_mut(b);
                q.mood.sadness = (q.mood.sadness + 0.02 + 0.04 * hurt).min(1.0);
                let t = q.tie_mut(a, now);
                t.like = (t.like - 0.004 - if k == Cog::Envy { 0.01 } else { 0.0 }).max(-1.0);
            }
            Cog::Owing | Cog::Amends if self.p(b).made() => self.has_been_said(a, b, k == Cog::Amends),
            Cog::Warned if self.p(b).made() => self.is_threatened_with_it(a, b),
            Cog::Civil | Cog::Pity | Cog::Child if self.p(b).made() => {
                let q = self.p_mut(b);
                q.mood.joy = (q.mood.joy + 0.05).min(1.0);
                let t = q.tie_mut(a, now);
                (t.like, t.trust) = ((t.like + 0.015).min(1.0), (t.trust + 0.01).min(1.0));
                q.need.company = (q.need.company + 0.03).min(1.0);
            }
            _ => {}
        }
    }
    /// The same of a talk whose words somebody else has found: all that is known of it is how it left the two of them.
    pub(crate) fn talked_with(&mut self, a: Id, b: Id, warm: f32) {
        let (who, it) = match (self.p(a).made(), self.p(b).made()) { (false, true) => (a, b), (true, false) => (b, a), _ => return };
        if warm.abs() > 0.03 {
            self.came_of(who, it, if warm > 0.0 { Cog::Civil } else { Cog::Order });
        }
    }
    /// If one of these two goes about with a part of somebody whom the other has known, that is something it will be told. From
    /// then on it knows whom it is indebted to.
    fn whose_it_was(&mut self, a: Id, b: Id) {
        let now = self.clock.t;
        for (i, j) in [(a, b), (b, a)] {
            let Some(d) = self.p(i).droid.as_deref() else { continue };
            let first: Vec<Id> = Seat::ALL[1..].iter().filter_map(|s| d.limb(*s)).map(|l| l.first).filter(|f| *f != 0 && *f != i && *f != j).collect();
            for f in first {
                if self.p(i).tie(f).is_none() && self.p(j).tie(f).is_some_and(|t| t.known > 0.2) {
                    self.p_mut(i).tie_mut(f, now).known = 0.07;
                }
            }
        }
    }
    /// The same without anybody to hear it: what comes of so long together, as far as one of them being made goes. With dice of its
    /// own, so that everybody else's fall as they did.
    pub(super) fn talk_shop(&mut self, a: Id, b: Id, hours: f32) {
        if !self.p(a).made() && !self.p(b).made() {
            return;
        }
        let mut r = Rng::new(hash(self.seed, &[a as i64, b as i64, self.clock.t as i64, 0xC06]));
        for (i, j) in [(a, b), (b, a)] {
            if !r.chance((0.35 + 0.25 * hours).min(0.95)) {
                continue;
            }
            if let Some(Topic::Droid(k, _)) = topic(self, i, j, &mut r) {
                self.came_of(i, j, k);
            }
        }
    }

    // ------------------------------------------------------------- promises

    /// Somebody has said that they would do something for it.
    pub fn vow(&mut self, id: Id, by: Id, what: Vowed) {
        let now = self.clock.t;
        let g = self.p_mut(id).gist_mut();
        g.vows.retain(|v| !(v.by == by && v.what == what));
        g.vows.push(Vow { what, by, when: now, till: now + what.patience() * DAY });
        if g.vows.len() > 5 {
            g.vows.remove(0);
        }
    }
    /// It had asked the player for something, and they have said yes.
    pub fn said_yes(&mut self, id: Id) {
        if let Some(w) = self.p_mut(id).gist.as_deref_mut().and_then(|g| g.asked.take()) {
            self.vow(id, PLAYER, w);
        }
    }
    /// Is what was promised so? Not yet, and there is still time: neither.
    fn redeemed(&self, id: Id, v: &Vow) -> Option<bool> {
        let q = self.p(id);
        let d = q.droid.as_ref()?;
        let since = |w: Change| d.past.iter().any(|p| p.what == w && p.when > v.when);
        let done = match v.what {
            Vowed::Mend => since(Change::Mended),
            Vowed::Part(s) => d.has(s) || s != Seat::Torso && d.torso.is_some() && !d.lacks().any(|l| l == s),
            Vowed::Wake => since(Change::Woken),
            Vowed::Return => q.follows != v.by && q.post.or(q.home).is_some_and(|h| { let e = self.entry((h.town, h.lot)); let at = self.whereabouts(id); (e[0] - at[0]).hypot(e[2] - at[2]) < 40.0 }),
            Vowed::Down => !d.berth.fixed(),
            Vowed::Fill => d.charge > 0.6,
        };
        // (whoever is brought back a day late has been brought back)
        if done { Some(true) } else if self.clock.t > v.till && d.on { Some(false) } else { None }
    }
    /// It thinks over what it has been promised, and by whom. What has come of it, if anything has: the last of it.
    pub(super) fn settle_vows(&mut self, id: Id) -> Option<(bool, Vow)> {
        let v = self.p(id).gist()?.vows.clone();
        let mut out = None;
        for w in v {
            let Some(ok) = self.redeemed(id, &w) else { continue };
            let (now, town) = (self.clock.t, self.p(id).town);
            let name = self.p(w.by).given.clone();
            let [clause, ..] = w.what.words();
            let q = self.p_mut(id);
            let g = q.gist_mut();
            g.vows.retain(|o| *o != w);
            g.last = Some(w);
            g.asked = g.asked.filter(|a| *a != w.what);
            if ok { g.kept = g.kept.saturating_add(1) } else { g.broken = g.broken.saturating_add(1) }
            let t = q.tie_mut(w.by, now);
            // it had been counting on it, and so it is worth more to it either way than to anybody else
            let (l, tr) = if ok { (0.12, 0.20) } else { (-0.14, -0.32) };
            (t.like, t.trust, t.last) = ((t.like + l).clamp(-1.0, 1.0), (t.trust + tr).clamp(-1.0, 1.0), now);
            let clause = clause.trim_start_matches("you'd ").to_string();
            q.note(now, format!("{name} said that they would {clause}{}", if ok { ", and they did." } else { ". They did not." }), if ok { 0.55 } else { 0.7 }, vec![w.by]);
            q.mood.add(if ok { "joy" } else { "sadness" }, 0.25);
            q.remember(Memory { when: now, act: if ok { Deed::Kind } else { Deed::Lied }, by: w.by, to: id, place: town, feel: if ok { 0.5 } else { -0.45 }, sure: 1.0, from: 0, note: String::new() });
            out = Some((ok, w));
            // (and there is nothing more to be done about it, if it was put to them on paper)
            self.notices.retain(|n| n.by != id || n.to != PLAYER || n.task != super::board::Task::Favour);
        }
        out
    }

    /// What somebody would want for one that is theirs: what it is worth, more for whoever is fond of it, and more for whoever counts.
    pub fn asking(&self, owner: Id, id: Id) -> f32 {
        let (o, Some(d)) = (self.p(owner), &self.p(id).droid) else { return 0.0 };
        let like = o.tie(id).map_or(0.0, |t| t.like);
        let k = 1.10 + 0.55 * like.max(0.0) + if o.has_tag("greedy") { 0.2 } else { 0.0 } - 0.2 * (1.0 - o.coins / 60.0).clamp(0.0, 1.0);
        super::say::round((d.worth() * k).max(12.0))
    }

    // ------------------------------------------------------------- what goes through its head

    /// For whoever can hear it.
    pub(super) fn on_its_mind(&self, id: Id, r: &mut Rng) -> Vec<(f32, String)> {
        let Some(m) = Case::new(self, id, 0, None) else { return vec![] };
        let d = m.d;
        let mut v: Vec<(f32, String)> = vec![];
        let mut add = |w: f32, t: String| if w > 0.05 { v.push((w, upper(&t))) };
        let q = m.me;
        let p = word(m.seat);
        if m.lacking() {
            add(0.9, if m.bodiless() { "I am standing up. I am going over to the window. Now I am at the window. There.".into() } else { format!("Close. Close, {p}. There is nothing there. Close.") });
        } else if m.strange() {
            add(0.8 * (1.2 - m.own_by_now()), match m.donor() { Some(o) => format!("{}'s {p}. {}'s. I wonder what {} did with it. I wonder what it would do if I let it.", o.given, o.given, o.spoken_of()[0]), None => format!("Whose was it, the {p}? It knows. It has got a way of holding on.") });
        }
        if d.away > 1.0 && m.goes() && q.role != Role::None {
            add(d.compelled(m.temper().consc, m.temper().agree) * (0.4 + 0.1 * d.away).min(2.2), format!("{}. Then nothing. {}.", m.waiting(), m.waiting()));
        }
        add((0.3 - d.charge).max(0.0) * 7.0, format!("{} in the hundred. Do not look. {} in the hundred.", count(d.charge * 100.0), count(d.charge * 100.0)));
        match m.perch {
            Perch::Hand(w) => add(1.3, format!("Don't let go. Don't let go. Say something nice about {} hands.", if w == PLAYER { "their".to_string() } else { format!("{}'s", self.p(w).given) })),
            Perch::Bag(_) => add(1.5, "It is only a bag. It is only until they open it. It is only a bag.".into()),
            Perch::In(t) => add(1.0, if t.work() { "Four panes. Eleven bricks. Somebody with a dog. Four panes.".into() } else { "They are looking. Be worth looking at. No. Be somewhere else.".into() }),
            Perch::Shelf | Perch::Heap => add(1.4, "Was that the Line? That was the Line. That was only somebody's foot.".into()),
            Perch::Left => add(1.0, "There was a step. No. There will be a step. Somebody always comes.".into()),
            Perch::Wrought(_) => add(1.6, "My hand is there. It is there, and it is not where I left it. Leave it. It is holding something.".into()),
            _ => {}
        }
        add(d.dread * 1.1, "If I'm useful they won't. If I'm useful. What haven't I done yet?".into());
        if let Some(t) = q.gist().and_then(|g| g.vows.iter().find(|v| v.by == PLAYER)) {
            add(1.0, format!("They said it. They said they'd {}. I'm not to ask again. I'll ask again.", t.what.words()[0].trim_start_matches("you'd ")));
        }
        if m.ticket() {
            add(1.2, format!("{}. Stand up straight. {}. Not too straight.", count(d.price.unwrap_or(1.0)), count(d.price.unwrap_or(1.0))));
        }
        // whoever is before it
        let t = q.tie(PLAYER).copied().unwrap_or(Tie::new(PLAYER, self.clock.t));
        add(t.fear * 1.6, "Which part are they looking at?".into());
        add((-t.like - 0.2) * 1.6, "Smile. They like it when it smiles. Smile.".into());
        add((t.like - 0.3) * 1.3, "They asked. They needn't have asked, and they asked.".into());
        add(if t.known < 0.06 { 0.4 } else { 0.0 }, "A new one. Do they know that I'm on? They're talking as if they didn't know that I'm on.".into());
        let (f, x) = q.mood.top();
        add(x * 1.3, match f {
            "joy" => "Keep this. Put it where nobody cleans.",
            "sadness" => "It isn't anything. It's a loose connection. It isn't anything.",
            "grief" => "One place too many. Leave it. Leave it laid.",
            "anger" => "Down. Put it down. Gently. They're watching. Gently.",
            "fear" => "One, two, three, four. All here. One, two, three, four.",
            "boredom" => "If I count the same thing backwards, is it a different thing?",
            "shame" => "They saw. They all saw the inside.",
            "pride" => "I did that. Not the maker. I did that.",
            "love" => "I wouldn't mind being the chair. As long as it was that chair.",
            _ => "Yes. Quite. Go on.",
        }.into());
        if let Some(k) = q.memory.iter().filter(|m| m.feel < -0.4).max_by(|a, b| a.vivid(self.clock.t).total_cmp(&b.vivid(self.clock.t))) {
            add(k.vivid(self.clock.t) * 1.3, format!("It plays again. {}. I can't find where to stop it.", cap(self.tell_as(k, id).trim_end_matches('.'))));
        }
        add(0.35, format!("One day. {}.", m.dream()));
        if let Some(t) = makes::tint(d.model().id) {
            add(0.6, t.says[r.below(t.says.len())].trim_start_matches(['^', '~', '#']).replace("{day}", "day"));
        }
        v
    }
}

// ----------------------------------------------------------------------- where it can be heard

/// How long something stays on its mind that it has had nobody to say to, in minutes of the world.
const FRESH: f64 = 45.0;

impl Stage {
    /// What an onlooker would put under its name, where that is not what one would say of anybody.
    pub(super) fn state_of(&self, id: Id) -> Option<String> {
        let q = self.soc.p(id);
        let d = q.droid.as_ref()?;
        if !d.on {
            return Some(if d.charge <= 0.0 { "run down" } else { "switched off" }.into());
        }
        if d.boot > 0.0 {
            return Some("coming round".into());
        }
        if d.price.is_some() {
            return Some("for sale".into());
        }
        Some(match perch(q) {
            Perch::Hand(PLAYER) => "in your hands".into(),
            Perch::Hand(w) => format!("carried by {}", self.called(w).0),
            Perch::Bag(_) => "in a bag".into(),
            Perch::Shelf => "on a shelf, awake".into(),
            Perch::Heap => "on the heap, awake".into(),
            Perch::In(_) => format!("in the {}, awake", thing(set_in(q))),
            Perch::Wrought(n) => format!("in the {}, awake", self.soc.page(n).map_or("thing", |w| w.ware().name)),
            Perch::Left if d.pressed.is_some() => format!("{}, awake", d.block().map_or("", |q| q.how.inside())),
            Perch::Left => if d.torso.is_none() { "a head, awake" } else { "lying there, awake" }.into(),
            _ if self.goal_of(id) == Some(Goal::Charge) && self.get(id).is_some_and(|a| a.arrived) => "charging".into(),
            _ => return None,
        })
    }

    /// Once a second, those who were made look at themselves: what is not as it was, and what is still not as it ought to be. What
    /// they make of it they say, if there is somebody to say it to; and people have something to say about them.
    pub(super) fn notions(&mut self) {
        let tick = (self.time * 20.0) as u32;
        for i in 0..self.live.len() {
            if !self.live[i].as_ref().is_some_and(|a| (tick + a.id) % 20 == 0 && !a.posed && self.soc.p(a.id).made()) {
                continue;
            }
            let Some(mut a) = self.live[i].take() else { continue };
            self.notion(&mut a);
            self.live[i] = Some(a);
        }
        if tick % 60 == 7 {
            self.from_the_bag();
        }
    }

    /// The kind of a piece of furniture that somebody is in, for whoever only knows its number.
    fn what_is(&self, id: u32, near: Vec3) -> u16 {
        self.find_prop(near, 4.0, |q| q.id == id && berths::sockets(q.kind) > 0).map_or(0, |q| q.kind)
    }

    /// What is new with it since it last looked. The first look is only a look: what it woke up to this morning is no news to it.
    /// `said`: it is saying something at this moment. Whoever is picked up or put down has words for that at once (`plaint`), and
    /// does not say it twice.
    fn take_stock_of_itself(&mut self, id: Id, at: Vec3, said: bool) -> bool {
        let now = self.soc.clock.t;
        let q = self.soc.p(id);
        let Some(d) = q.droid.as_deref() else { return false };
        let (berth, on) = (d.berth, d.on);
        let old = q.gist().map(|g| (g.berth, g.kind, g.by, g.upto));
        let kind = match berth { Berth::Set(p, _) => match set_in(q) { 0 => self.what_is(p, at), k => k }, _ => 0 };
        let last = d.past.last().map_or(now, |p| p.when);
        let news: Vec<Past> = old.map_or(vec![], |o| d.past.iter().filter(|p| p.when > o.3 && now - p.when < 2.0 * DAY).copied().collect());
        // (somebody who has just run a lead to it has been thanked for that)
        let thanked = news.iter().any(|p| p.what == Change::Woken) && q.memory.iter().rev().take(4).any(|m| m.act == Deed::Kind && now - m.when < 30.0 && m.note == "put the lead in");
        let charge = d.charge;
        let first = old.is_none();
        // when it came to be where it is, going by what it remembers of losing the rest
        let long = d.past.iter().rev().find(|p| p.what == Change::Lost && p.seat == Some(Seat::Torso)).map_or(now, |p| p.when);
        // whoever has gone by since it last looked, while there was nobody here to see it
        let midnight = (now / DAY).floor() * DAY;
        let from = q.gist().map_or(0.0, |g| g.awake).max(put_there(q).0).max(midnight);
        let crowd = if on && now - from > 24.0 { self.soc.passers(id, from) } else { 0 };
        let mut say: Vec<(Cog, Option<Seat>, Id)> = vec![];
        let (was, wk, by, _) = old.unwrap_or((berth, kind, 0, last));
        let mut put = by;
        if was != berth {
            let hand = |b: Berth| b.bearer().unwrap_or(0);
            // (whoever had it in their hands until just now is who put it there)
            put = if hand(berth) != 0 { hand(berth) } else { hand(was) };
            match (was, berth) {
                _ if said => {}
                (Berth::Bagged(_), Berth::Held(w)) => say.push((Cog::Aired, None, w)),
                (_, Berth::Held(w)) => say.push((Cog::Lifted, None, w)),
                (Berth::Held(_) | Berth::Bagged(_), Berth::Free) => say.push((Cog::Dropped, None, put)),
                (_, Berth::Set(..)) => say.push((Cog::PutIn, None, put)),
                _ => {}
            }
        }
        for p in news.iter().filter(|p| !(thanked && p.what == Change::Woken)) {
            let k = match p.what { Change::Lost | Change::Shot => Cog::Shed, Change::Fitted => Cog::Fitted, Change::Mended => Cog::Mended, Change::Sold => Cog::Sold, Change::Freed => Cog::Freed, Change::Woken => Cog::Woken, _ => continue };
            say.push((k, p.seat, p.by));
        }
        let vow = self.soc.settle_vows(id);
        if let Some((ok, w)) = vow {
            say.push((if ok { Cog::Kept } else { Cog::Broken }, None, w.by));
        }
        let changed = was != berth || !news.is_empty() || vow.is_some();
        let day = self.soc.clock.day();
        let g = self.soc.p_mut(id).gist_mut();
        if first {
            (g.since, g.by) = (long, 0);
        }
        if was != berth {
            g.spent = if g.since > 0.0 { (now - g.since).max(0.0) } else { 0.0 };
            (g.since, g.by, g.passed, g.nods, g.today, g.was) = (now, put, 0, 0, 0, wk);
        }
        if g.day != day {
            (g.day, g.today) = (day, 0);
        }
        (g.today, g.passed, g.nods) = (g.today.saturating_add(crowd), g.passed.saturating_add(crowd), g.nods.saturating_add(crowd / 9));
        (g.berth, g.kind) = (berth, if kind != 0 || !matches!(berth, Berth::Set(..)) { kind } else { g.kind });
        g.upto = g.upto.max(last);
        if on {
            g.awake = now;
        }
        // (whoever is on their feet, or in anybody's sight, says that in its own time: `duty`. In a bag there is nobody else to say it)
        if charge < super::made::LOW && !g.low && matches!(berth, Berth::Bagged(_)) {
            say.push((Cog::Low, None, 0));
        }
        g.low = charge < super::made::LOW * 1.4;
        if first {
            // (nobody is told what has been so for years)
            return false;
        }
        g.queue.extend(say.into_iter().map(|(k, s, w)| (k, s, now + FRESH, w)));
        let n = g.queue.len().saturating_sub(3);
        g.queue.drain(..n);
        changed
    }

    /// What has just been done with it by agreement is no news to it: it was asked.
    pub(super) fn it_knows(&mut self, id: Id) {
        let at = Vec3::from(self.soc.whereabouts(id));
        let had = self.soc.p(id).gist().map_or(0, |g| g.queue.len());
        self.take_stock_of_itself(id, at, true);
        self.soc.p_mut(id).gist_mut().queue.truncate(had);
    }

    /// One look of one of them.
    fn notion(&mut self, a: &mut Live) {
        let (id, now) = (a.id, self.soc.clock.t);
        let q = self.soc.p(id);
        if !q.alive() {
            return;
        }
        // ---- who is by
        let me = a.pos;
        let (mut about, mut kin, mut who) = (0u8, 0u8, None::<(f32, Id)>);
        let mut mate: Option<(f32, Id)> = None;
        let mut by: Vec<Id> = vec![];
        for s in self.near(me, 11.0).filter(|s| s.id != id && !s.down && matches!(s.kind, Being::Person | Being::You)) {
            let far = (s.pos - me).length();
            match self.soc.p(s.id).droid.as_ref() {
                Some(d) => if d.on && d.boot <= 0.0 && far < 4.5 {
                    kin = kin.saturating_add(1);
                    if mate.is_none_or(|m| far < m.0) { mate = Some((far, s.id)) }
                },
                None => {
                    about = about.saturating_add(1);
                    by.push(s.id);
                    if who.is_none_or(|m| far < m.0) { who = Some((far, s.id)) }
                }
            }
        }
        let changed = self.take_stock_of_itself(id, a.lie.map_or(me, |m| m.translation.into()), a.say.is_some() || self.has_still_to_say(id));
        let dark = self.soc.p(id).droid.as_ref().is_none_or(|d| !d.on || d.boot > 0.0) || self.is_still_coming_round(id);
        {
            let put = a.put;
            let g = self.soc.p_mut(id).gist_mut();
            (g.about, g.kin) = (about, kin);
            // whoever has not gone by within the last few has gone by
            for w in by.iter().filter(|_| put && !dark) {
                if !g.ring.contains(w) {
                    g.ring.rotate_right(1);
                    g.ring[0] = *w;
                    (g.passed, g.today) = (g.passed.saturating_add(1), g.today.saturating_add(1));
                }
            }
            g.queue.retain(|q| q.2 > now);
        }
        if changed {
            self.brain.stir(id, "");
        }
        if dark || a.react.urgent() || a.say.is_some() || a.chat.is_some() || a.busy_with_you || matches!(a.react, React::Held { .. }) {
            return;
        }
        // thrown, or kicked: that is said at once, whatever else there was
        if a.put && a.vel.length() > 2.6 && self.soc.p(id).droid.as_ref().is_some_and(|d| d.berth == Berth::Free && d.torso.is_none()) {
            self.utter(a, 0, &Topic::Droid(Cog::Rolled, None));
            return;
        }
        let hush = self.soc.p(id).gist().is_some_and(|g| g.hush > now);
        // ---- something in the player's hand that is not theirs, or that nobody would miss
        if let Some(l) = self.part_in_hand().filter(|l| l.limb.soul == 0 && (self.you.pos - me).length() < 6.0).map(|l| l.limb) {
            if self.soc.p(id).gist().is_some_and(|g| g.spied != l.seed) {
                self.soc.p_mut(id).gist_mut().spied = l.seed;
                let d = self.soc.p(id).droid.as_deref().expect("made");
                let own = l.first == id || d.past.iter().any(|p| matches!(p.what, Change::Lost | Change::Shot) && p.limb.is_some_and(|x| x.seed == l.seed));
                let at = d.lacks().find(|s| l.seat.goes(*s) && !l.broken());
                if let Some((k, s)) = if own { Some((Cog::Mine, l.seat)) } else { at.filter(|_| !hush).map(|s| (Cog::Spies, s)) } {
                    // (that it has come off need not be said as well)
                    self.soc.p_mut(id).gist_mut().queue.retain(|q| !own || q.0 != Cog::Shed);
                    a.feel("surprise", if own { 0.6 } else { 0.25 });
                    self.utter(a, PLAYER, &Topic::Droid(k, Some(s)));
                    self.busy_hands(a, if own { Cog::Shed } else { Cog::Missing }, Some(s));
                    return;
                }
            }
        }
        // ---- what it has still to say
        if let Some((k, seat, _, to)) = self.soc.p(id).gist().and_then(|g| g.queue.first().copied()) {
            let near = |st: &Stage, w: Id| w != 0 && st.shade(w).is_some_and(|s| (s.pos - me).length() < 9.0);
            let to = if near(self, to) { to } else { who.map_or(0, |w| w.1) };
            // (being hurt, or picked up, one says to anybody; the rest keeps for whoever it is about)
            if to != 0 || matches!(k, Cog::Shed | Cog::Lifted | Cog::Aired | Cog::PutIn | Cog::Dropped | Cog::Low | Cog::Woken) {
                self.soc.p_mut(id).gist_mut().queue.remove(0);
                self.shows_it(a, k);
                self.utter(a, to, &Topic::Droid(k, seat));
                self.busy_hands(a, k, seat);
                return;
            }
        }
        if hush {
            return;
        }
        // ---- and what comes to mind when nothing has happened
        let q = self.soc.p(id);
        let ph = q.nature();
        let talky = 0.35 + 1.1 * ph.temper.extra + if q.need.company < 0.4 { 0.5 } else { 0.0 };
        // (forty of them on a shelf do not all talk at once; nobody has their say to an empty street, which is a matter of calling out
        // and has its own hour (`attended`); and whoever has given up asking says less of everything)
        let lies = a.lay.is_some();
        if lies && (self.time < self.heads.hush || who.is_none()) {
            return;
        }
        let share = (1.0 - q.perch.as_ref().filter(|_| lies).map_or(0.0, |k| 0.8 * k.mute)) * if q.droid.as_ref().is_some_and(|d| d.berth == Berth::Held(PLAYER)) { 2.0 } else { 1.0 } / (1.0 + kin as f32 * 0.8);
        let still = a.put || a.plan.front().is_some_and(|s| matches!(s, Step::Stay(Stay::Serve | Stay::Bench | Stay::Still | Stay::Mill | Stay::Watch))) || matches!(a.react, React::Follow { .. });
        if still && a.rng.chance(0.020 * talky * share) {
            let to = match (who, mate) { (Some((d, w)), _) if d < 7.0 => w, (_, Some((d, w))) if d < 3.6 => w, _ => 0 };
            let t = if to == 0 { Topic::Droid(if a.rng.chance(0.3) && q.need.company < 0.35 { Cog::Lonely } else { Cog::Mutter }, None) } else { topic(&self.soc, id, to, &mut a.rng).unwrap_or(Topic::Small) };
            if lies {
                self.heads.hush = self.time + a.rng.range(3.0, 8.0);
            }
            // ("would you take me down" is for whoever could)
            self.utter(a, to, &t);
            if to > PLAYER {
                if let Some(back) = reply(&self.soc, to, id, &t, &mut a.rng).filter(|_| a.rng.chance(0.6)) {
                    self.mail.push((to, Msg::Say { from: id, topic: back, secs: 2.6 }));
                }
            }
            if to == PLAYER || to != 0 && !self.soc.p(to).made() {
                self.soc.p_mut(id).need.company = (self.soc.p(id).need.company + 0.02).min(1.0);
            }
            if let Topic::Droid(k, seat) = t {
                self.busy_hands(a, k, seat);
            }
            return;
        }
        // (what people have to say about it they say themselves, in their own time: `beheld`)
    }

    /// It has seen its own arm on somebody else (`works`). It says so, to whoever has it on.
    pub(super) fn sees_its_own(&mut self, a: &mut Live, on: Id) {
        let Some((_, l)) = self.soc.mine_on(a.id, on) else { return };
        if a.say.is_some() || a.chat.is_some() || a.busy_with_you || a.react.urgent() || self.soc.p(a.id).gist().is_some_and(|g| g.hush > self.soc.clock.t) {
            return;
        }
        let t = Topic::Droid(Cog::Mine, Some(l.seat));
        self.utter(a, on, &t);
        if on != PLAYER {
            if let Some(back) = reply(&self.soc, on, a.id, &t, &mut a.rng) {
                self.mail.push((on, Msg::Say { from: a.id, topic: back, secs: 3.4 }));
            }
        }
    }

    /// Somebody who was born has noticed one of them, and has something to say: to it, or about it to whoever is beside them. It is their
    /// own remark, made in their own time and with dice that are not its own (`beheld`). False, if nothing has come to mind.
    pub(super) fn remark_on(&mut self, a: &mut Live, it: Id, r: &mut Rng) -> bool {
        let s = &self.soc;
        let (w, age) = (a.id, s.p(a.id).age(&s.clock));
        let Some(d) = s.p(it).droid.as_ref().filter(|_| age >= 4.0) else { return false };
        let (warm, uneasy) = regard(s, w, Some(it));
        let (put, hands) = self.get(it).map_or((false, 2), |l| (l.put, l.hands));
        let k = if age < 13.0 {
            if !lives_with(s, w, it) { return false }
            Cog::Child
        } else if let Some((_, k)) = dealings::has_to_say(s, w, it, &dealings::with(s, w, Some(it))) {
            // (they have been meaning to say something to that one)
            k
        } else if warm > 0.12 && r.chance(0.6) {
            Cog::Civil
        } else if d.owner == w || warm < -0.15 && r.chance(0.4) {
            Cog::Order
        } else if warm > 0.05 && hands < 2 {
            Cog::Pity
        } else if put && d.torso.is_none() {
            Cog::Head
        } else if dealings::sore(s, w, Some(it)) > 0.0 && r.chance(0.3) {
            Cog::Envy
        } else if uneasy > 0.3 || r.chance(0.3) {
            Cog::Eyed
        } else {
            return false;
        };
        self.utter(a, it, &Topic::Droid(k, None));
        a.focus = Focus { at: a.eye(), who: it, pull: 1.0, until: self.time + 2.0 };
        if matches!(k, Cog::Civil | Cog::Child) {
            let g = self.soc.p_mut(it).gist_mut();
            g.nods = g.nods.saturating_add(1);
        }
        // it has heard that
        if matches!(k, Cog::Owing | Cog::Amends) || matches!(k, Cog::Civil | Cog::Child | Cog::Order | Cog::Pity) && r.chance(0.75) {
            if let Some(t) = reply(&self.soc, it, w, &Topic::Droid(k, None), r) {
                self.mail.push((it, Msg::Say { from: w, topic: t, secs: 3.2 }));
            }
        }
        true
    }

    /// What it does to its face, whatever anybody else makes of it.
    fn shows_it(&mut self, a: &mut Live, k: Cog) {
        for (f, x) in match k {
            Cog::Shed => &[("surprise", 0.6), ("fear", 0.35)][..],
            Cog::Fitted | Cog::Kept | Cog::Mended | Cog::Freed => &[("joy", 0.5)],
            Cog::Broken => &[("sadness", 0.5)],
            Cog::PutIn | Cog::Dropped => &[("sadness", 0.2)],
            Cog::Lifted | Cog::Woken => &[("surprise", 0.5)],
            Cog::Aired => &[("surprise", 0.4), ("joy", 0.3)],
            _ => &[],
        } {
            a.feel(f, *x);
        }
    }
    /// And with its hands, if it has nothing else in them.
    fn busy_hands(&mut self, a: &mut Live, k: Cog, seat: Option<Seat>) {
        if a.put || a.hands == 0 || a.act != Act::None || a.stance != Stance::Stand || a.vel.length() > 0.4 || a.hold != [0; 2] {
            return;
        }
        let act = match k {
            Cog::Strange if seat.is_some_and(|s| s.arm()) => Act::SeeHand,
            Cog::Fitted if seat.is_some_and(|s| s.arm()) && a.hands > 1 => Act::TryArm,
            Cog::Missing | Cog::Shed if seat.is_some_and(|s| s.arm()) => Act::MissArm,
            Cog::Torn | Cog::Owed | Cog::Broken => Act::Wring,
            _ => return,
        };
        a.play(act, 3.0);
    }

    /// Whoever is in the player's bag, where it is dark. They are not to be seen, and can be heard, a little.
    fn from_the_bag(&mut self) {
        if self.host() != 0 {
            return;
        }
        let v: Vec<Id> = self.soc.p(PLAYER).bag.iter().filter_map(|s| s.lump.as_ref()).map(|l| l.limb.soul).filter(|id| *id != 0 && !self.at.contains_key(id) && (*id as usize) < self.soc.people.len()).collect();
        for id in v {
            let at = self.you.pos + Vec3::Y * 0.9;
            if self.soc.p(id).droid.as_ref().is_none_or(|d| d.berth != Berth::Bagged(PLAYER) || !d.on || d.boot > 0.0) {
                continue;
            }
            if self.take_stock_of_itself(id, at, false) {
                self.brain.stir(id, "");
            }
            let now = self.soc.clock.t;
            let (q, g) = (self.soc.p(id), self.soc.p(id).gist());
            if self.you.in_talk || g.is_some_and(|g| g.hush > now || now - g.spoke < 6.0) {
                continue;
            }
            let ph = q.nature();
            let first = g.is_some_and(|g| now - g.since < 8.0);
            let mut r = self.rng.fork("bag");
            if !r.chance(if first { 0.5 } else { 0.05 * (0.4 + ph.temper.extra + 0.5 * ph.temper.neuro) }) {
                continue;
            }
            let k = if first || r.chance(0.6) { Cog::InBag } else if q.need.company < 0.3 { Cog::Lonely } else { Cog::Small };
            let text = self.soc.small_talk(id, PLAYER, &Topic::Droid(k, None), &mut r);
            self.speak_from(id, PLAYER, at, text, 0.3);
            self.soc.p_mut(id).gist_mut().spoke = now;
        }
    }

    /// Say something aloud from wherever that is, for somebody who has no body to say it with: a bag, a box.
    pub fn speak_from(&mut self, who: Id, to: Id, at: Vec3, text: String, loud: f32) {
        let secs = 0.9 + text.chars().count() as f32 * 0.052;
        if to == PLAYER {
            let now = self.soc.clock.t;
            self.soc.p_mut(who).keep_word(now, Voice::Them, text.clone());
        }
        self.words_pass(who, to, &text, loud, Some(at), crate::llm::agent::Via::Aloud);
        self.events.push(Event::Say { who, to, text, secs, loud });
        if loud > 0.8 {
            self.noises.push(Noise { at, loud: 14.0, by: who, dire: false, plea: Plea::None });
        }
    }

    /// It hums. Whoever is near hears it, and whoever is sad and near is a little less so.
    pub fn hum(&mut self, id: Id) -> bool {
        let q = self.soc.p(id);
        if !q.alive() || !q.body.conscious() {
            return false;
        }
        let at = self.get(id).map_or(Vec3::from(self.soc.whereabouts(id)), |a| a.eye());
        let mut r = self.rng.fork("hum");
        let t = r.pick(&["Hm-hm, hm. Hm-hm-hm.", "Hm, hm, hm-hm. Hm.", "La, la. Hm-hm, la.", "Hm-hm. Hm-hm. Hmmm."]).to_string();
        let t = voice(t, self.soc.p(id), &mut r);
        self.events.push(Event::Sound { name: "phrase_wind", at, loud: 0.35 });
        match self.at.get(&id).copied() {
            Some(i) => if let Some(mut a) = self.live[i].take() {
                self.speak(&mut a, 0, t, 0.3);
                self.live[i] = Some(a);
            },
            None => self.speak_from(id, 0, at, t, 0.3),
        }
        let near: Vec<Id> = self.near(at, 9.0).filter(|s| s.id != id && !s.down && matches!(s.kind, Being::Person | Being::You)).map(|s| s.id).collect();
        for w in near.into_iter().chain([id]) {
            let q = self.soc.p_mut(w);
            q.mood.sadness *= 0.94;
            q.mood.fear *= 0.95;
            q.need.fun = (q.need.fun + 0.03).min(1.0);
        }
        true
    }
}

#[cfg(test)]
pub mod tests {
    use super::super::made::tests::one;
    use super::super::made::{android, Draft};
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::super::talk::{line as speak_line, Topic};
    use super::*;
    use std::collections::{BTreeMap, HashSet};

    /// Words that only somebody with a pulse could mean of themselves.
    const FLESH: [&str; 24] = [
        "my blood", "my breath", "my teeth", "my stomach", "my mother", "my father", "my bones", "my skin", "my heart", "i slept", "i dreamt", "i'm hungry", "i'm thirsty", "i could eat", "i'm bleeding", "my knees knew", "my gran", "my wife", "my husband", "when i was little", "when i was a child", "i haven't eaten", "i was born", "my belly",
    ];

    /// One of every kind, whole and new, in a town that has them.
    fn some(s: &mut Society) -> Vec<Id> {
        Class::ALL.into_iter().map(|c| one(s, c)).collect()
    }
    /// It is somewhere: on its feet, on the ground, in a hand, in a bag, in each thing that has a place for a head.
    fn perches() -> Vec<(Berth, u16)> {
        let mut v = vec![(Berth::Free, 0), (Berth::Held(PLAYER), 0), (Berth::Bagged(PLAYER), 0), (Berth::Held(30), 0)];
        v.extend([prop::HEAD_LAMP, prop::HEAD_SIGNAL, prop::HEAD_CRADLE, prop::HEAD_KIOSK, prop::HEAD_TILL, prop::DOOR_NICHE, prop::FORTUNE_BOX, prop::HEAD_BELL, prop::HEAD_SHELF, prop::WAKING_FRAME, prop::HEAD_HEAP].map(|k| (Berth::Set(77, 0), k)));
        v
    }
    fn put(s: &mut Society, id: Id, (b, kind): (Berth, u16)) {
        let now = s.clock.t;
        let p = s.p_mut(id);
        p.droid.as_deref_mut().expect("made").berth = b;
        let g = p.gist_mut();
        (g.berth, g.kind, g.since, g.by) = (b, kind, now - 9.0 * DAY, 30);
    }
    fn check(l: &str, what: &str) {
        assert!(!l.contains(['{', '}', '^', '~', '#', '%']), "{what}: {l}");
        assert!(!l.contains("  ") && l.chars().count() > 1 && l.chars().count() < 330, "{what}: {l}");
        assert!(l.ends_with(['.', '?', '!', '\'', ']']), "{what}: {l}");
        assert!(!l.contains(" ,") && !l.contains("..!"), "{what}: {l}");
        let low = l.to_lowercase();
        assert!(!FLESH.iter().any(|f| low.contains(f)), "{what}, and it was never born: {l}");
    }
    /// The same word twice running: "the the place". That is how a worn voice sounds, and out of a sound one it is a gap that has been
    /// filled in by somebody who did not look at what stood on either side of it.
    fn twice(l: &str) -> bool {
        let v: Vec<String> = l.split(' ').map(|w| w.to_lowercase()).collect();
        v.windows(2).any(|w| w[0] == w[1] && w[0].chars().all(|c| c.is_alphabetic())) || l.contains(" a an ") || l.contains(" the a ")
    }

    /// Everything there is to be said can be said, by every sort of them, however far gone, wherever they have been put, with
    /// whatever parts: no gap in it, nothing that only somebody with a pulse could say, and the word for what comes at night only
    /// where that is meant.
    #[test]
    fn whatever_they_say_is_a_sentence() {
        let mut s = world(5);
        let ids = some(&mut s);
        let mut r = Rng::new(21);
        let now = s.clock.t;
        let person = (20..4000).find(|i| s.p(*i).alive() && !s.p(*i).made() && s.p(*i).adult(&s.clock) && s.p(*i).town == s.p(ids[0]).town).expect("somebody who lives there");
        let child = s.people.iter().skip(2).find(|p| p.alive() && !p.made() && (5.0..12.0).contains(&p.age(&s.clock))).expect("a child").id;
        let mut n = 0;
        for id in ids.iter().copied() {
            let class = s.p(id).droid.as_ref().expect("made").class();
            for grade in 0..=5u8 {
                for (pi, berth) in perches().into_iter().enumerate() {
                    // as many states of repair as there are places to be in
                    {
                        let mut q = Rng::new((id as u64) << 8 ^ (grade as u64) << 4 ^ pi as u64);
                        let model = q.below(book::models(class).len()) as u8;
                        let mut d = Droid::new(class, model, &mut q);
                        d.head.soul = id;
                        for l in d.limbs.iter_mut().flatten().chain(d.torso.iter_mut()) {
                            l.first = id;
                        }
                        for l in d.limbs.iter_mut().flatten().chain(d.torso.iter_mut()).chain([&mut d.head]) {
                            l.grade = grade.max(1);
                        }
                        if matches!(berth.0, Berth::Set(..) | Berth::Bagged(_)) || pi % 3 == 1 {
                            let l = d.take(Seat::Torso).expect("it had one");
                            d.remember(Past { when: now - 60.0 * DAY, what: Change::Lost, seat: Some(Seat::Torso), limb: Some(l.limb), by: if pi % 2 == 0 { person } else { 0 } });
                        } else if pi % 3 == 2 || grade == 2 {
                            // somebody else's arm on it, and one leg gone
                            let mut o = Droid::new(Class::ALL[(pi + grade as usize) % 5], 0, &mut q);
                            let seat = if grade % 2 == 0 { Seat::ArmR } else { Seat::ArmL };
                            if let Some(mut l) = o.take(seat) {
                                l.limb.first = ids[(pi + 1) % 5];
                                l.limb.grade = grade.max(1);
                                d.take(seat);
                                let _ = d.fit(l, seat);
                                d.remember(Past { when: now - 90.0 * DAY, what: Change::Fitted, seat: Some(seat), limb: Some(l.limb), by: PLAYER });
                            }
                            d.take(Seat::LegL);
                        }
                        d.charge = [1.0, 0.03, 0.3][pi % 3];
                        d.away = [0.0, 5.0, 40.0][(pi + grade as usize) % 3];
                        d.dread = pi as f32 / 15.0;
                        match pi % 4 { 0 => d.owner = person, 1 => d.firm = Some((s.p(id).town, 0)), 2 => d.remember(Past { when: now - DAY, what: Change::Freed, seat: None, limb: None, by: 0 }), _ => d.price = Some(240.0) }
                        if pi % 5 == 0 {
                            d.remember(Past { when: now - 70.0 * DAY, what: Change::Switched, seat: None, limb: None, by: person });
                            d.remember(Past { when: now - 1.0, what: Change::Woken, seat: None, limb: None, by: PLAYER });
                        }
                        let p = s.p_mut(id);
                        p.droid = Some(Box::new(d));
                        p.role = [Role::Librarian, Role::None, Role::Servant, Role::Labourer, Role::Caretaker, Role::Nurse, Role::Guard][(pi + grade as usize) % 7];
                        p.gist = None;
                        p.mood = Default::default();
                        p.mood.add(crate::mood::Mood::NAMES[(pi + grade as usize) % crate::mood::Mood::NAMES.len()], 0.6);
                    }
                    put(&mut s, id, berth);
                    if pi % 2 == 0 {
                        s.vow(id, PLAYER, [Vowed::Mend, Vowed::Part(Seat::ArmL), Vowed::Return, Vowed::Fill, Vowed::Down, Vowed::Wake][pi / 2 % 6]);
                        s.p_mut(id).gist_mut().last = s.p(id).gist().and_then(|g| g.vows.first().copied());
                    }
                    let who = [PLAYER, person, 0, child, ids[(n + 1) % 5]][pi % 5];
                    let who = if who == id { PLAYER } else { who };
                    for k in Cog::ALL.iter().filter(|k| !k.folks()) {
                        for seat in [None, Some(Seat::ALL[1 + (n + *k as usize) % 5])] {
                            let l = said(&s, id, who, *k, seat, &mut r);
                            let what = format!("{k:?} by a {} ({}), grade {grade}, {:?}", class.name(), s.p(id).droid.as_ref().expect("made").model().name, perch(s.p(id)));
                            check(&l, &what);
                            assert!(failing(s.p(id)) > 0.03 || !twice(&l), "{what}: {l}");
                            let low = l.to_lowercase();
                            // (there is a works that has the word over its gate)
                            let of = |w: &str| s.p(id).droid.as_ref().expect("made").all().any(|q| q.1.model().maker.to_lowercase().contains(w));
                            assert!(*k == Cog::Machines || !low.contains("machine") || low.contains("service machine") || of("machine"), "{what}: {l}");
                            n += 1;
                        }
                    }
                }
            }
        }
        eprintln!("{n} things said");
        assert!(n > 60_000);
    }

    /// Nobody without a hand says what they are doing with it, and a head does not speak of standing about.
    #[test]
    fn a_head_does_not_wave() {
        let mut s = world(5);
        let ids = some(&mut s);
        let mut r = Rng::new(22);
        for id in ids {
            s.p_mut(id).droid.as_deref_mut().expect("made").take(Seat::Torso);
            put(&mut s, id, (Berth::Set(77, 0), prop::HEAD_LAMP));
            for k in [Cog::Work, Cog::Small, Cog::Mood, Cog::Hello, Cog::Bye, Cog::Thanks, Cog::Yes, Cog::Placed, Cog::Comfort, Cog::Joke, Cog::Insult, Cog::Threat, Cog::Fear] {
                for f in crate::mood::Mood::NAMES {
                    s.p_mut(id).mood = Default::default();
                    s.p_mut(id).mood.add(f, 0.7);
                    for _ in 0..12 {
                        let l = said(&s, id, PLAYER, k, None, &mut r).to_lowercase();
                        for w in ["i'll carry", "i put it away", "my feet", "i'll walk", "i dusted", "i polished", "i swept", "i sweep", "i'll hold", "my hands", "i went and stood"] {
                            assert!(!l.contains(w), "{k:?}: {l}");
                        }
                    }
                }
            }
        }
    }

    /// The five sorts do not sound alike, and neither do two of one sort.
    #[test]
    fn each_has_a_voice_of_its_own() {
        let mut s = world(5);
        let ids = some(&mut s);
        let mut r = Rng::new(23);
        let mut of: Vec<HashSet<String>> = vec![];
        for id in &ids {
            let mut v = HashSet::new();
            for k in [Cog::Hello, Cog::Small, Cog::Work, Cog::Thanks, Cog::No, Cog::Make, Cog::Hurts, Cog::Before] {
                for _ in 0..40 {
                    s.p_mut(*id).gist_mut().spoke = -1e9;
                    v.insert(said(&s, *id, PLAYER, k, None, &mut r));
                }
            }
            assert!(v.len() > 45, "{} has only {} things to say", s.p(*id).name(), v.len());
            of.push(v);
        }
        for i in 0..5 {
            for j in 0..i {
                let same = of[i].intersection(&of[j]).count();
                assert!(same * 6 < of[i].len(), "{} and {} say the same {same} things", Class::ALL[i].name(), Class::ALL[j].name());
            }
        }
        // a labour robot says one thing in an hour
        let big = ids[Class::Labor as usize];
        s.p_mut(big).gist_mut().spoke = s.clock.t - 5.0;
        assert!((0..30).all(|_| said(&s, big, PLAYER, Cog::Small, None, &mut r).split(' ').count() <= 2));
        s.clock.t += 70.0;
        assert!((0..30).any(|_| said(&s, big, PLAYER, Cog::Small, None, &mut r).split(' ').count() > 4));
        let l = s.small_talk(big, PLAYER, &Topic::Droid(Cog::Make, None), &mut r);
        assert!(l.split(' ').count() <= 3 || s.p(big).gist().expect("it has one").spoke == s.clock.t);
    }

    /// The worse the head, the more there is wrong with what comes out of it; a new one speaks as it was made to, and what is
    /// said can still be made out.
    #[test]
    fn a_worn_voice_breaks() {
        let mut s = world(5);
        let id = one(&mut s, Class::Nandroid);
        let t = "I say good night to the furniture. You'll think that is silly. It is silly.";
        let mut wrong = vec![];
        for g in (1..=5u8).rev() {
            s.p_mut(id).droid.as_deref_mut().expect("made").head.grade = g;
            let mut r = Rng::new(5);
            let mut n = 0;
            for _ in 0..200 {
                let l = voice(t.to_string(), s.p(id), &mut r);
                assert!(l.ends_with(['.', '!', '?']), "{l}");
                // seven words in ten are there, however bad it is
                let has = t.split(' ').filter(|w| l.to_lowercase().contains(&w.to_lowercase())).count();
                assert!(has * 10 >= t.split(' ').count() * 6, "grade {g}: {l}");
                n += (l != t) as u32;
            }
            wrong.push(n);
        }
        eprintln!("spoiled, of two hundred, from new to nearly nothing: {wrong:?}");
        assert!(wrong[0] == 0 && wrong.windows(2).all(|w| w[1] >= w[0]) && wrong[2] > 10 && wrong[4] > 150, "{wrong:?}");
    }

    /// What people say of them depends on who is saying it; and one who takes it for a thing calls it one.
    #[test]
    fn people_talk_to_a_thing_or_to_somebody() {
        let mut s = world(5);
        let it = one(&mut s, Class::Nandroid);
        let mut r = Rng::new(31);
        let c = s.clock;
        let folk: Vec<Id> = s.people.iter().skip(2).filter(|p| p.alive() && !p.made() && p.adult(&c) && p.role != Role::Stock).step_by(29).take(160).map(|p| p.id).collect();
        let mut said_: BTreeMap<String, u32> = BTreeMap::new();
        let (mut thing, mut somebody) = (0, 0);
        for a in &folk {
            let (warm, uneasy) = regard(&s, *a, Some(it));
            assert!((-1.0..=1.0).contains(&warm) && (0.0..=1.0).contains(&uneasy));
            if warm > 0.12 { somebody += 1 } else if warm < -0.05 { thing += 1 }
            for k in Cog::ALL.iter().filter(|k| k.folks()) {
                for b in [it, folk[3]] {
                    if b == *a { continue }
                    let l = said(&s, *a, b, *k, None, &mut r);
                    assert!(!l.contains(['{', '}', '^', '~', '#']) && !l.contains("  ") && l.ends_with(['.', '?', '!']), "{k:?}: {l}");
                    assert!(!l.to_lowercase().contains("machine"), "{k:?}: {l}");
                    *said_.entry(l).or_default() += 1;
                }
            }
        }
        eprintln!("{somebody} for whom it is somebody, {thing} for whom it is a thing; {} different things said", said_.len());
        assert!(somebody > 15 && thing > 15 && said_.len() > 90);
        // where they build them people have got used to it, and elsewhere not
        let of = |cu: u8| { let v: Vec<f32> = s.people.iter().skip(2).filter(|p| p.alive() && !p.made() && p.culture == cu && p.adult(&c)).take(60).map(|p| regard(&s, p.id, Some(it)).1).collect(); v.iter().sum::<f32>() / v.len().max(1) as f32 };
        assert!(of(GRAU) > of(KURO) + 0.3, "{} {}", of(GRAU), of(KURO));
    }

    /// What comes up is about what is so: whoever has lost an arm speaks of it, whoever is in a lamp of the lamp, and nobody else.
    #[test]
    fn what_comes_up_is_what_is_so() {
        let mut s = world(5);
        // (one who is still all of a piece, and has only just come from their work: what the years have done to somebody else is not what is asked about here)
        let whole = |s: &Society, id: Id| s.p(id).droid.as_deref().is_some_and(|d| d.lacks().next().is_none() && Seat::ALL[1..].iter().all(|q| d.limb(*q).is_none_or(|l| l.first == id)));
        let id = (0..60).find_map(|_| { let id = one(&mut s, Class::Nandroid); whole(&s, id).then_some(id) }).expect("one of sixty");
        s.p_mut(id).droid.as_deref_mut().expect("made").away = 0.0;
        s.p_mut(id).role = Role::Librarian;
        let has = |s: &Society, b: Id, k: Cog| on_mind(s, id, b).iter().any(|t| matches!(t.1, Topic::Droid(q, _) if q == k));
        assert!(!has(&s, PLAYER, Cog::Missing) && !has(&s, PLAYER, Cog::Strange) && !has(&s, PLAYER, Cog::Placed) && !has(&s, PLAYER, Cog::Torn) && has(&s, PLAYER, Cog::Small));
        s.p_mut(id).droid.as_deref_mut().expect("made").take(Seat::ArmL);
        assert!(has(&s, PLAYER, Cog::Missing));
        s.p_mut(id).droid.as_deref_mut().expect("made").away = 9.0;
        assert!(has(&s, PLAYER, Cog::Torn));
        let mut r = Rng::new(3);
        assert!((0..40).any(|_| said(&s, id, PLAYER, Cog::Torn, None, &mut r).contains("twenty-one books") || said(&s, id, PLAYER, Cog::Torn, None, &mut r).to_lowercase().contains("books to go back")));
        // to one of its own, when nobody is by, it says other things
        let other = one(&mut s, Class::Basic);
        assert!(has(&s, other, Cog::Aside));
        s.p_mut(id).gist_mut().about = 2;
        assert!(!has(&s, other, Cog::Aside));
        s.p_mut(id).droid.as_deref_mut().expect("made").take(Seat::Torso);
        put(&mut s, id, (Berth::Set(9, 0), prop::HEAD_LAMP));
        assert!(has(&s, PLAYER, Cog::Placed) && has(&s, PLAYER, Cog::Down) && !has(&s, PLAYER, Cog::Torn));
        // and everything goes through the one door that everybody's words go through
        for t in [Topic::Greet, Topic::Small, Topic::Feeling, Topic::Work, Topic::Family, Topic::Pain, Topic::Weather, Topic::Town, Topic::Dream, Topic::Beg, Topic::Lonely, Topic::Burst("fear", true), Topic::Touched(true, true), Topic::Arms(Say::Struck, String::new()), Topic::Arms(Say::Numb, "arm".into())] {
            for _ in 0..20 {
                check(&speak_line(&s, id, PLAYER, &t, &mut r), &format!("{t:?}"));
            }
        }
    }

    /// A promise is a promise: kept, when what was promised is so; broken, when the day has gone by; and it counts for more than a
    /// kind word, both ways.
    #[test]
    fn a_promise_is_kept_or_it_is_not() {
        let mut s = world(5);
        let id = one(&mut s, Class::Nandroid);
        let now = s.clock.t;
        let trust = |s: &Society| s.p(id).tie(PLAYER).map_or(0.0, |t| t.trust);
        s.p_mut(id).droid.as_deref_mut().expect("made").take(Seat::ArmR);
        s.vow(id, PLAYER, Vowed::Part(Seat::ArmR));
        assert!(s.settle_vows(id).is_none(), "it has only just been said");
        let arm = Droid::new(Class::Basic, 0, &mut Rng::new(4)).take(Seat::ArmR).expect("an arm");
        s.p_mut(id).droid.as_deref_mut().expect("made").fit(arm, Seat::ArmR).expect("it goes on");
        assert!(matches!(s.settle_vows(id), Some((true, _))));
        assert!(trust(&s) > 0.15 && s.p(id).gist().is_some_and(|g| g.kept == 1 && g.vows.is_empty() && g.last.is_some()));
        assert!(s.p(id).memory.iter().any(|m| m.act == Deed::Kind && m.by == PLAYER));
        s.vow(id, PLAYER, Vowed::Mend);
        s.clock.t = now + 4.0 * DAY;
        assert!(s.settle_vows(id).is_none(), "there is still a day");
        s.clock.t = now + 6.0 * DAY;
        let was = trust(&s);
        assert!(matches!(s.settle_vows(id), Some((false, _))) && trust(&s) < was - 0.25);
        assert!(s.p(id).gist().is_some_and(|g| g.broken == 1) && s.p(id).memory.iter().any(|m| m.act == Deed::Lied));
        // it is all still there after a night in a file
        s.vow(id, PLAYER, Vowed::Wake);
        let j = serde_json::to_string(s.p(id)).expect("json");
        let back: Person = serde_json::from_str(&j).expect("and back");
        assert_eq!(back.gist().map(|g| (g.kept, g.broken, g.vows.clone())), s.p(id).gist().map(|g| (g.kept, g.broken, g.vows.clone())));
        // and whoever has none is not written down as having one
        let plain = s.people.iter().skip(2).find(|p| !p.made()).expect("somebody");
        assert!(!serde_json::to_string(plain).expect("json").contains("\"gist\""));
    }

    /// Whoever is told of it is told of it once: an arm that has come off, a lamp that it has been put into. And of what was so
    /// before anybody was there to see it, nothing.
    #[test]
    fn it_notices_what_has_been_done_to_it() {
        let mut st = Stage::new(world(5), floor());
        let id = one(&mut st.soc, Class::Nandroid);
        st.put_here(id, Vec3::new(5.0, 64.0, 5.0));
        st.you = You { pos: Vec3::new(6.0, 64.0, 5.0), eye: Vec3::new(6.0, 65.6, 5.0), here: true, ..Default::default() };
        let look = |st: &mut Stage| {
            // (nothing is done to anybody at the very moment at which something else is)
            st.soc.clock.t += 0.2;
            st.glance_for_test();
            let i = st.at[&id];
            let mut a = st.live[i].take().expect("there");
            (a.say, a.react, a.chat) = (None, React::None, None);
            st.notion(&mut a);
            let l = a.say.as_ref().map(|l| l.text.clone());
            st.live[i] = Some(a);
            l
        };
        let _ = look(&mut st);
        assert!(st.soc.p(id).gist().is_some_and(|g| g.queue.is_empty()), "what it has always been is no news");
        st.strip_part(PLAYER, id, Seat::ArmL, None).expect("nobody's, and so anybody's");
        let l = look(&mut st).expect("it says something");
        eprintln!("the arm: {l}");
        assert!(st.soc.p(id).gist().is_some_and(|g| g.queue.is_empty()));
        assert!(st.soc.p(id).words.last().is_some_and(|w| w.text == l), "it was said to the player, and is on the page");
        // the rest of it
        st.strip_part(PLAYER, id, Seat::Torso, None).expect("off");
        assert!(look(&mut st).is_some() && perch(st.soc.p(id)) == Perch::Left);
        st.lift(PLAYER, id).expect("up");
        let l = look(&mut st).expect("it says something");
        eprintln!("picked up: {l}");
        assert!(perch(st.soc.p(id)) == Perch::Hand(PLAYER) && st.soc.p(id).gist().is_some_and(|g| g.by == PLAYER));
        st.set_down(PLAYER, id, Vec3::new(5.0, 64.0, 5.0), 0.0).expect("down");
        assert!(look(&mut st).is_some());
        assert_eq!(st.state_of(id).as_deref(), Some("a head, awake"));
        // off, it notices nothing, and says so to nobody
        st.soc.switch_android(id, false, PLAYER);
        assert!(look(&mut st).is_none() && st.state_of(id).as_deref() == Some("switched off"));
        st.soc.clock.t += 3.0 * DAY;
        st.soc.switch_android(id, true, PLAYER);
        let l = look(&mut st).expect("it says something");
        eprintln!("awake: {l}");
        let m = Case::new(&st.soc, id, PLAYER, None).expect("one of them");
        assert!((60.0..80.0).contains(&m.dark_h), "{}", m.dark_h);
        assert_eq!(span(&st.soc.clock, m.dark_h * HOUR), "three days");
    }

    /// In a bag it is dark, and it can be heard.
    #[test]
    fn a_voice_out_of_the_bag() {
        let mut st = Stage::new(world(5), floor());
        let id = one(&mut st.soc, Class::Nandroid);
        st.soc.p_mut(id).droid.as_deref_mut().expect("made").take(Seat::Torso);
        st.soc.people[PLAYER as usize].died = None;
        st.soc.p_mut(PLAYER).bag.slots.resize(20, None);
        st.put_here(id, Vec3::new(5.0, 64.0, 5.0));
        st.refit(id);
        st.you = You { pos: Vec3::new(6.0, 64.0, 5.0), here: true, ..Default::default() };
        st.lift(PLAYER, id).expect("up");
        st.stow(PLAYER, id).expect("in");
        assert!(st.get(id).is_none());
        // (whatever it said on being picked up was said in the open)
        st.events.clear();
        let mut heard = vec![];
        for _ in 0..200 {
            st.soc.clock.t += 7.0;
            st.from_the_bag();
            for e in std::mem::take(&mut st.events) {
                if let Event::Say { who, text, loud, .. } = e {
                    assert!(who == id && loud < 0.5);
                    heard.push(text);
                }
            }
        }
        eprintln!("{heard:#?}");
        assert!(heard.len() > 3 && st.soc.p(id).words.len() >= heard.len().min(200));
        // into the light again: it says so, whichever of the two has the word for it
        let was = st.soc.p(id).words.len();
        st.lift(PLAYER, id).expect("out");
        st.glance_for_test();
        let i = st.at[&id];
        let mut a = st.live[i].take().expect("in one's hands");
        if let Some(l) = a.say.take() {
            eprintln!("out of the bag: {}", l.text);
        } else {
            st.notion(&mut a);
            eprintln!("out of the bag: {}", a.say.as_ref().expect("one or the other").text);
        }
        st.live[i] = Some(a);
        assert!(st.soc.p(id).words.len() > was);
        st.stow(PLAYER, id).expect("and in again");
        st.events.clear();
        // told to be quiet, it is
        st.soc.p_mut(id).gist_mut().hush = st.soc.clock.t + 1e6;
        for _ in 0..100 {
            st.soc.clock.t += 7.0;
            st.from_the_bag();
        }
        assert!(st.events.iter().all(|e| !matches!(e, Event::Say { .. })));
    }

    /// Two of them, whom nobody hears: it does them good, and the one who knew whose arm that was says so.
    #[test]
    fn what_they_tell_one_another() {
        let mut s = world(5);
        let (a, b, c) = (one(&mut s, Class::Nandroid), one(&mut s, Class::Basic), one(&mut s, Class::Fembot));
        let now = s.clock.t;
        let arm = s.p_mut(c).droid.as_deref_mut().expect("made").take(Seat::ArmL).expect("hers");
        let d = s.p_mut(a).droid.as_deref_mut().expect("made");
        d.take(Seat::ArmL);
        let mut l = arm;
        l.limb.first = c;
        d.fit(l, Seat::ArmL).expect("on");
        d.dread = 0.6;
        s.p_mut(b).tie_mut(c, now).known = 0.8;
        s.p_mut(a).ties.retain(|t| t.who != c);
        for i in 0..60 {
            s.clock.t += i as f64;
            s.talk_shop(a, b, 1.0);
        }
        assert!(s.p(a).tie(c).is_some(), "it knows now whose it was");
        assert!(s.p(a).droid.as_ref().expect("made").dread < 0.55);
        let m = Case::new(&s, a, PLAYER, Some(Seat::ArmL)).expect("one of them");
        assert!(m.donor_known() && m.strange() && m.donor_alive());
    }

    /// Children have a word for theirs. It is the same one tomorrow.
    #[test]
    fn what_a_child_calls_it() {
        let clock = Clock::new(crate::civ::history::NOW, 4);
        let mut r = Rng::new(8);
        let mut seen = HashSet::new();
        for i in 0..60u32 {
            let c = Class::ALL[i as usize % 5];
            let p = android(900 + i, &Draft::new(c, Role::Servant, 0, METRO), &clock, &mut r);
            let n = pet_name(40 + i, &p);
            assert!(!n.is_empty() && n == pet_name(40 + i, &p) && n.chars().next().is_some_and(|c| c.is_uppercase()), "{n}");
            seen.insert(n);
        }
        assert!(seen.len() > 12, "{seen:?}");
    }

    #[test]
    fn a_span_of_time() {
        let c = Clock::new(100, 4);
        let v: Vec<String> = [10.0, 60.0, 3.0 * HOUR, DAY, 3.0 * DAY, 9.0 * DAY, 40.0 * DAY, 49.0 * DAY, 500.0 * DAY].iter().map(|m| span(&c, *m)).collect();
        assert_eq!(v, ["a few minutes", "an hour", "three hours", "a day", "three days", "two months", "ten months", "a year", "ten years"]);
    }

    /// He, she and it, of those who were made as of those who were born.
    #[test]
    fn he_she_and_it() {
        let mut s = world(5);
        let n = one(&mut s, Class::Nandroid);
        assert_eq!((s.p(n).spoken_of()[0], s.p(n).sort()), ("she", "nandroid"));
        let l = one(&mut s, Class::Labor);
        let v = s.p(l).droid.as_ref().expect("made").model().voice;
        assert_eq!(s.p(l).spoken_of(), names::pronoun(v));
        let man = s.people.iter().skip(2).find(|p| !p.made() && p.male).expect("a man");
        assert_eq!((man.spoken_of()[1], man.sort()), ("him", "man"));
    }
}
