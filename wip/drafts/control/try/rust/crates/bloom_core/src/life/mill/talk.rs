//! Who says what in the works, and to whom.
//!
//! The lines are the stations' own (`bloom_mill::station::lines`), and those that are said between stations, across the counter and afterwards ([`super::words`]). Out of all
//! that are written for a moment one comes to somebody that goes with how they are ([`pick`]). In a line there may be places to fill in ([`Known`]); whoever does not know what
//! belongs there does not say that line: nobody says anything that they could not know.
//!
//! What they talk about is not decided here. A score has come to a place where something may be said, or somebody on the Line has done what they do (`victims.rs`), or somebody who
//! works there has (`crew.rs`): that is written on a list ([`Said`]), and whoever is meant says it, if there is anybody near enough to hear, one after the other on each floor.

use super::victims::{called, is_flat, manner, About, Does, Word};
use super::words::{AFTER, CREW, HANGING, KEEPERS, OWNERS, PRESSED, RIDING, ROW, SHELVED};
use super::{Id, It, Place, Said, Step};
use crate::life::clockwork::voice;
use crate::life::person::{Deed, PLAYER};
use crate::life::society::Society;
use crate::life::live::Live;
use crate::life::stage::{Event, Msg, Stage};
use crate::rng::{hash, Rng};
use bloom_mill::flow::{Graph, Ms, St, Where, NO};
use bloom_mill::plan;
use bloom_mill::score::Voice;
use bloom_mill::station::{self, Line, Temper};
use bloom_mill::works::{Errand, Letter};
use glam::Vec3;
use std::collections::VecDeque;

/// What there is to fill in, as far as whoever speaks knows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Known {
    v: Vec<(&'static str, String)>,
}
impl Known {
    pub fn new() -> Known {
        Known::default()
    }
    /// They know that. (What is empty is not known.)
    pub fn with(mut self, slot: &'static str, what: impl Into<String>) -> Known {
        self.set(slot, what);
        self
    }
    pub fn maybe(mut self, slot: &'static str, what: Option<String>) -> Known {
        if let Some(w) = what { self.set(slot, w); }
        self
    }
    pub fn set(&mut self, slot: &'static str, what: impl Into<String>) {
        let what = what.into();
        self.v.retain(|q| q.0 != slot);
        if !what.is_empty() { self.v.push((slot, what)); }
    }
    pub fn get(&self, slot: &str) -> Option<&str> {
        self.v.iter().find(|q| q.0 == slot).map(|q| q.1.as_str())
    }
}

/// The line with everything in its place; nothing, if there is something in it that they do not know.
pub fn fill(line: &str, k: &Known) -> Option<String> {
    let mut out = String::with_capacity(line.len() + 16);
    let mut rest = line;
    while let Some(i) = rest.find('{') {
        let j = i + rest[i..].find('}')?;
        out.push_str(&rest[..i]);
        let what = k.get(&rest[i + 1..j])?;
        // (at the beginning of a sentence it begins as sentences do)
        let first = out.is_empty() || out.ends_with(". ") || out.ends_with("? ") || out.ends_with("! ");
        let mut c = what.chars();
        match c.next() {
            Some(a) if first => { out.extend(a.to_uppercase()); out.push_str(c.as_str()); }
            _ => out.push_str(what),
        }
        // (a sentence that is said within a sentence has brought its own full stop)
        rest = &rest[j + 1..];
        if out.ends_with(['.', '!', '?']) && rest.starts_with('.') { rest = &rest[1..]; }
    }
    out.push_str(rest);
    Some(out)
}

/// How readily somebody who is like that says something that was written for somebody who is like this.
fn near(is: Temper, said: Temper) -> f32 {
    use Temper::*;
    if is == said { return 3.0; }
    match (is, said) {
        (_, Any) => 1.0,
        // whoever talks so as not to hear also warns, and whoever is too proud to beg does not do it; whoever has given up says least of all
        (Pleads, Talks) | (Talks, Pleads) | (Pleads, Bargains) | (Bargains, Pleads) => 0.35,
        (Talks, Warns) | (Warns, Talks) | (Proud, Warns) | (Fights, Warns) => 0.3,
        (Fond, Keen) | (Keen, Fond) => 0.2,
        (Sour, Exact) | (Exact, Sour) => 0.15,
        _ => 0.0,
    }
}

/// One of them, about that, by somebody who is like that; and not one of those they have said just now.
pub fn pick(from: &[&[Line]], who: Voice, about: &str, temper: Temper, k: &Known, said: &dyn Fn(&str) -> bool, r: &mut Rng) -> Option<String> {
    let all = || from.iter().flat_map(|v| v.iter()).filter(|l| l.who == who && l.about == about);
    let good = |odd: f32| -> Vec<(f32, String)> {
        all().filter_map(|l| {
            let w = near(temper, l.temper).max(odd);
            if w <= 0.0 { return None; }
            let t = fill(l.text, k)?;
            Some((w, t))
        }).collect()
    };
    // (a number, a word that has to be said to everybody: whatever begins with `=` is said as often as it comes)
    let over = about.starts_with('=');
    let new = |v: &Vec<(f32, String)>| v.iter().any(|q| over || !said(&q.1));
    let mut v = good(0.0);
    // (somebody has to say something, and nobody has written anything for the like of them; or it has all been said)
    if !new(&v) { v = good(0.1); }
    // (then they say nothing. One does not hear the same thing twice in five minutes)
    if !new(&v) { return None; }
    v.retain(|q| over || !said(&q.1));
    let w: Vec<f32> = v.iter().map(|q| q.0).collect();
    Some(v.swap_remove(r.weighted(&w)).1)
}
/// Is there anything to be said about it at all, by that sort of voice?
pub fn has(from: &[&[Line]], who: Voice, about: &str) -> bool {
    from.iter().flat_map(|v| v.iter()).any(|l| l.who == who && l.about == about)
}
/// How many times, in words.
pub fn times(n: u32) -> String {
    const N: [&str; 21] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty"];
    N.get(n as usize).map_or_else(|| n.to_string(), |s| s.to_string())
}


/// Two or three things in a row, as one says them: a, b and c.
pub fn listed(v: &[&str]) -> String {
    match v { [] => String::new(), [a] => a.to_string(), [rest @ .., last] => format!("{} and {last}", rest.join(", ")) }
}

// ---------------------------------------------------------------------------------------- who is to say something

/// What has been said there just now, and from when on somebody may speak again on each floor. It is in nobody's books.
#[derive(Clone, Debug, Default)]
pub struct Ear {
    said: VecDeque<String>,
    next: Vec<(i8, f32)>,
    /// on which floor the player is, if they are in there
    pub floor: Option<i8>,
    /// who has said something on the way there, in which quarter of a minute; and who stands at the scales, until when
    pub way: Vec<(Id, i64)>,
    pub scales: Vec<(Id, f32)>,
    /// where one of those who work there can stand to look at somebody who hangs over there
    pub walks: Vec<(Id, [i32; 2], Option<Vec3>)>,
    /// whoever has been let down, or has let themselves down, and is not out yet; and whoever is about to
    pub loose: Vec<super::loose::Loose>,
    pub drops: Vec<Id>,
    /// what somebody who stands in the row behind the Intake has just thrown over the edge
    pub thrown: Vec<(Id, crate::life::item::Stack)>,
    /// the bell has rung, and the Line goes faster
    pub rung: bool,
}
impl Ear {
    pub(super) fn had(&self, t: &str) -> bool {
        self.said.iter().any(|s| s == t)
    }
    pub(super) fn keep(&mut self, t: &str) {
        self.said.push_back(t.to_string());
        if self.said.len() > 90 { self.said.pop_front(); }
    }
}
/// Somebody says something: who, to whom, what, and how loud.
#[derive(Clone, Debug, PartialEq)]
pub struct Spoken {
    pub who: Id,
    pub to: Id,
    pub text: String,
    pub loud: f32,
}
/// What they talk about who do such a thing.
pub(in crate::life) fn topic(k: Does, a: &About, i: &super::victims::Inside, rounds: u16, r: &mut Rng) -> Option<&'static str> {
    if a.fires && r.chance(0.5) { return Some("fires"); }
    if rounds >= 2 && r.chance(0.18) { return Some("round"); }
    Some(match k {
        Does::Pulls if i.cuff >= 1.0 => "cuff",
        Does::Pulls => return if r.chance(0.4) { Some("ahead") } else { None },
        Does::Pleads => if a.guest != 0 { "begs" } else { "ahead" },
        Does::Bargains => if r.chance(0.6) { "offer" } else { "begs" },
        Does::Talks => if i.friend != 0 && r.chance(0.5) { "friend" } else { "hung" },
        Does::Warns => "next",
        Does::Names => "names",
        Does::Sings => "sing",
        Does::Counts => "count",
        Does::Befriends => "next",
        Does::Sends => "word",
        Does::Limp => return if r.chance(0.35) { Some("hung") } else { None },
    })
}

impl Society {
    /// Somebody may say something about that, so many milliseconds from now. Nobody writes it down where nobody is to hear it.
    pub(in crate::life) fn may_say(&mut self, l: Place, who: Voice, about: &'static str, victim: Id, hands: Id, after: Ms) {
        if self.works.mills.watched != Some(l) { return; }
        let Some(now) = self.works.mills.at(l).map(|m| m.works.flow.now) else { return };
        if self.works.mills.said.len() < 60 { self.works.mills.said.push(Said { lot: l, st: NO, who, about, victim, hands, when: now + after, thing: None }); }
    }
    /// The same, about such a thing: whoever says it says what it is called.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::life) fn may_say_of(&mut self, l: Place, who: Voice, about: &'static str, victim: Id, hands: Id, after: Ms, thing: Option<String>) {
        let n = self.works.mills.said.len();
        self.may_say(l, who, about, victim, hands, after);
        if let Some(s) = self.works.mills.said.get_mut(n) { s.thing = thing; }
    }
    /// What somebody has seen once that somebody else would rather they had not: a sentence without a full stop.
    pub(in crate::life) fn what_they_know(&self, id: Id) -> Option<String> {
        let q = self.p(id);
        let bad = |d: Deed| matches!(d, Deed::Stole | Deed::Cheated | Deed::Killed | Deed::Hit | Deed::Broke | Deed::Lied | Deed::Robbed | Deed::Posed | Deed::Trespass | Deed::Wrecked | Deed::Unlimbed | Deed::Shot);
        q.memory.iter().filter(|m| bad(m.act) && m.by > PLAYER && m.by != id && m.sure > 0.4).filter(|m| self.people.get(m.by as usize).is_some_and(|b| !b.made())).max_by(|a, b| (a.act.weigh().1 * a.sure).total_cmp(&(b.act.weigh().1 * b.sure))).map(|m| {
            let to = if m.to == id { "me".to_string() } else if m.to == 0 { "somebody".into() } else { self.name(m.to) };
            format!("{} {} {to}", self.name(m.by), m.act.verb())
        })
    }
    /// All that somebody knows who hangs there, as far as it may come into what they say.
    fn known_there(&self, l: Place, id: Id, a: &About, hands: Id) -> Known {
        let q = self.p(id);
        let given = |i: Id| self.people.get(i as usize).filter(|_| i != 0).map(|q| q.given.clone());
        let mut k = Known::new().with("name", q.given.clone()).with("day", part_of_day(self.clock.hour())).with("today", crate::time::DAYS[self.clock.weekday()]);
        let knows = |i: Id| i != 0 && q.tie(i).is_some_and(|t| t.known > 0.12);
        if let Some(m) = self.works.mills.at(l) {
            if let Some(t) = m.lots.iter().rev().find(|t| t.who == id) { k.set("no", t.no.to_string()); }
            if let Some(i) = m.inside(id) {
                if let Some(n) = i.next() { k.set("bay", n); }
                let other = if i.friend != 0 { i.friend } else { a.near.into_iter().find(|n| knows(*n)).unwrap_or(i.names.last().copied().unwrap_or(0)) };
                if let Some(n) = given(other) { k.set("other", n); }
                if let Some(n) = given(i.dear) { k.set("dear", n); }
            }
            if a.rounds >= 2 { k.set("n", times(a.rounds as u32)); }
        }
        if knows(hands) { if let Some(n) = given(hands) { k.set("you", n); } }
        if knows(a.near[1]) { if let Some(n) = given(a.near[1]) { k.set("next", n); } }
        k.maybe("know", self.what_they_know(id))
    }
    /// And whoever works there. They have the docket before them.
    fn known_at_work(&self, l: Place, hand: Id, victim: Id) -> Known {
        let given = |i: Id| self.people.get(i as usize).filter(|_| i != 0).map(|q| q.given.clone());
        let mut k = Known::new().with("day", part_of_day(self.clock.hour())).with("today", crate::time::DAYS[self.clock.weekday()]).maybe("you", given(hand)).maybe("name", given(victim));
        if victim != 0 { for (w, p) in ["they", "them", "their"].into_iter().zip(super::desk::pronouns(self.p(victim))) { k.set(w, p); } }
        let Some(m) = self.works.mills.at(l) else { return k };
        if let Some(t) = m.lots.iter().rev().find(|t| t.who == victim && victim != 0) { k.set("no", t.no.to_string()); }
        if let Some(tok) = m.token_of(victim) {
            k.set("hook", times(tok % 40 + 1));
            let next = m.works.flow.get(tok).and_then(|t| t.to).and_then(|s| self.works.mills.plans.get(&l).and_then(|g| g.posts.get(s as usize))).and_then(|p| super::victims::clip(p.make)).and_then(called);
            if let Some(n) = next.or_else(|| m.inside(victim).and_then(|i| i.next())) { k.set("bay", n); }
        }
        if let Some(g) = m.guests.iter().find(|g| g.there) { k.set("n", times(g.days as u32)); }
        k
    }
    /// Somebody has a line on the list: who says it, to whom, and what. Nothing, if it is nobody's, or nobody is in to say it.
    pub(in crate::life) fn words_for(&mut self, g: &Graph, s: &Said) -> Option<Spoken> {
        let l = s.lot;
        let make = g.posts.get(s.st as usize).filter(|_| s.st != NO).map_or("", |p| p.make);
        let own = station::lines(make);
        // (whoever sits in the cradle, and the other one, have words of their own, off her own wire: `double`)
        if make == "copyist" {
            if let Some((who, text)) = self.copy_of(l, s.victim).and_then(|no| self.double_has_a_word(no, s.who, s.about)) { return Some(Spoken { who, to: if who == s.victim { 0 } else { s.victim }, text, loud: 0.5 }); }
        }
        // (whoever hangs over the master desk, and she who types there and says only what stands on the paper)
        if make == "control" { return self.the_desk_speaks(l, s.st, s.who, s.about).map(|(who, text)| Spoken { who, to: 0, text, loud: 0.5 }); }
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, s.when as i64, s.victim as i64, s.hands as i64, s.about.len() as i64, 0x5A1D]));
        let up = |i: Id| i > PLAYER && self.p(i).alive() && self.p(i).wakeful();
        let a = self.works.mills.at(l).and_then(|m| m.token_of(s.victim)).map_or(About::default(), |t| self.about_them(l, g, t));
        let inside = self.works.mills.at(l).and_then(|m| m.inside(s.victim)).cloned();
        let flat = self.p(s.victim).droid.as_deref().is_some_and(is_flat);
        // (whoever is only a head has no feet to look for, and no wrists)
        let head = !flat && self.p(s.victim).droid.as_deref().is_some_and(|d| d.torso.is_none());
        let mut about = s.about;
        if s.who == Voice::Victim && s.st == NO && flat && !matches!(about, "cube" | "plate" | "wall") {
            // (nobody who is half a metre each way talks about the hook)
            let plate = self.p(s.victim).droid.as_deref().and_then(|d| d.pressed.as_deref()).is_some_and(|p| p.how == crate::droid::pressed::How::Plate);
            let kept = self.works.mills.at(l).and_then(|m| m.token_of(s.victim).and_then(|t| m.works.flow.get(t))).is_some_and(|t| matches!(t.at, Where::Kept(..)));
            about = if kept && r.chance(0.45) { "wall" } else if plate { "plate" } else { "cube" };
        }
        // (what is said at a machine of the row that nobody works is said by whoever stands next door)
        let hands = if s.hands == 0 && s.who == Voice::Staff && s.st != NO { self.stands_next_door(l, g.posts[s.st as usize].id) } else { s.hands };
        let (who, temper, sets, k, to, loud): (Id, Temper, Vec<&[Line]>, Known, Id, f32) = match s.who {
            Voice::Victim if up(s.victim) => {
                let to = match s.about { "begs" | "word" | "offer" => if a.guest != 0 { a.guest } else { a.hand }, "next" => a.near[1].max(if a.near[1] == 0 { a.near[0] } else { 0 }), "friend" | "names" => inside.as_ref().map_or(0, |i| i.friend), _ => 0 };
                let gone = inside.as_ref().map_or(0.0, |i| i.gone);
                (s.victim, manner(self.p(s.victim), inside.as_ref()), if flat { vec![own, PRESSED] } else if head { vec![own, RIDING, SHELVED] } else { vec![own, HANGING, ROW] }, self.known_there(l, s.victim, &a, s.hands).maybe("whose", if s.thing.is_some() { self.dearest_thing(l, s.victim).map(|h| self.whose_that_was(s.victim, &h.0.it)).filter(|i| *i != 0).map(|i| self.p(i).given.clone()) } else { None }), to, (0.52 - 0.22 * gone) * if flat { 0.6 } else { 1.0 })
            }
            Voice::Staff if up(hands) => {
                let m = self.works.mills.at(l)?;
                // (whoever is built into the thing and runs it has a way of their own as well)
                let t = m.hand(hands).map_or_else(|| super::crew::takes_to_it(self.p(hands)).0.temper(), |h| h.ways.bent.temper());
                let to = match s.about { "mates" | "bet" | "won" => m.hand(hands).map_or(0, |h| h.ways.mate), "you" | "regular" | "thief" | "freer" => a.guest.max(m.guests.iter().find(|g| g.there).map_or(0, |g| g.who)), _ => s.victim };
                let soft = matches!(s.about, "gills" | "loosens") || t == Temper::Soft;
                (hands, t, vec![own, CREW], self.at_the_gate(l, g, s.st, self.known_at_work(l, hands, s.victim)), to, if soft { 0.22 } else if t == Temper::Keen { 0.62 } else { 0.48 })
            }
            // (in the great works there is not somebody built into everything: there it is said by whoever works it, or stands next door)
            Voice::Head if bloom_mill::pulse::GREAT.contains(&make) && !self.works.mills.at(l)?.built.iter().any(|b| b.0 == s.st) => {
                let id = Some(s.hands).filter(|i| up(*i)).unwrap_or_else(|| self.stands_next_door(l, make));
                if !up(id) { return None; }
                let t = self.works.mills.at(l)?.hand(id).map_or_else(|| super::crew::takes_to_it(self.p(id)).0.temper(), |h| h.ways.bent.temper());
                (id, t, vec![own], self.at_the_gate(l, g, s.st, self.known_at_work(l, id, s.victim)), s.victim, 0.48)
            }
            Voice::Head => {
                let id = self.works.mills.at(l)?.built.iter().filter(|b| b.0 == s.st).map(|b| b.2).find(|i| up(*i))?;
                let (bent, _) = super::crew::takes_to_it(self.p(id));
                (id, bent.temper(), vec![own], self.at_the_gate(l, g, s.st, self.known_at_work(l, id, s.victim)), s.victim, 0.55)
            }
            // (whoever has signed for the one who sits there, if they have come and stand there. It is their name at the foot of the page)
            Voice::Owner => {
                let by = self.works.mills.at(l)?.lots.iter().rev().find(|t| t.who == s.victim).map_or(0, |t| t.by);
                let id = Some(a.guest).filter(|i| up(*i) && (by == 0 || by == *i))?;
                (id, Temper::Any, vec![own], self.known_at_work(l, id, s.victim), s.victim, 0.45)
            }
            // (at the lamp where somebody goes over a bead at a time it is she herself, out of the thing on the cloth: as small as that)
            Voice::Second if make == "crossing" && up(s.victim) => (s.victim, manner(self.p(s.victim), inside.as_ref()), vec![own], self.known_there(l, s.victim, &a, s.hands), 0, 0.20),
            Voice::Second => {
                let m = self.works.mills.at(l)?;
                let id = m.works.flow.posts.get(s.st as usize)?.run.as_ref()?.toks.iter().filter_map(|t| m.works.flow.get(*t)?.c.who()).find(|i| *i != s.victim && up(*i))?;
                (id, manner(self.p(id), m.inside(id)), vec![own, HANGING], self.known_there(l, id, &a, s.hands), s.victim, 0.45)
            }
            Voice::Watcher => {
                // (whoever hangs at the gate, and looks in; if there is nobody it is not said. And when a thing is held up before all of them it is a matter for whoever it was taken from)
                let id = if s.st != NO && g.posts[s.st as usize].id == "broker" { self.whoever_has_to_say(l, g, s.victim, &up)? } else { self.whoever_is_next(l, g, s.st).filter(|i| up(*i) && *i != s.victim)? };
                let m = self.works.mills.at(l)?;
                (id, manner(self.p(id), m.inside(id)), vec![own], self.known_there(l, id, &a, s.hands), 0, 0.40)
            }
            _ => return None,
        };
        // (whoever speaks of a thing knows what it is called)
        let k = k.maybe("thing", s.thing.clone());
        let ear = &self.works.mills.ear;
        let t = pick(&sets, if matches!(s.who, Voice::Second | Voice::Watcher) && !has(&sets, s.who, about) { Voice::Victim } else { s.who }, about, temper, &k, &|t| ear.had(t), &mut r)?;
        self.works.mills.ear.keep(&t);
        // (whoever wrote that down for them did not know at which hour they would say it)
        let good = format!("Good {}", part_of_day(self.clock.hour()));
        let t = t.replace("Good evening", &good).replace("Good morning", &good);
        let text = voice(t, self.p(who), &mut r);
        Some(Spoken { who, to: if to == who { 0 } else { to }, text, loud })
    }
    /// What whoever works a station knows besides: who stands at the gate; and which part it is about, by what is written on the page.
    fn at_the_gate(&self, l: Place, g: &Graph, st: St, k: Known) -> Known {
        if st == NO { return k; }
        let k = k.maybe("next", self.whoever_is_next(l, g, st).map(|i| self.p(i).given.clone()));
        let Some(m) = self.works.mills.at(l) else { return k };
        let Some(d) = m.works.flow.posts.get(st as usize).and_then(|p| p.run.as_ref()).and_then(|r| r.toks.first()).and_then(|t| m.works.docket(*t)) else { return k };
        let page = m.page(d.lot);
        if g.posts[st as usize].make == "quiet" {
            // (how long they have been off)
            let off = page.and_then(|t| t.steps.iter().rev().find(|s| matches!(s.1, Step::Quiet))).map(|s| ((self.clock.t - s.0) / 60.0).max(0.0) as f32);
            return k.maybe("part", off.map(super::victims::spell));
        }
        let wanted = m.orders.iter().find(|o| o.no == d.order && d.order != 0).and_then(|o| o.part).map(|p| p.0);
        let off = page.and_then(|t| t.steps.iter().rev().find_map(|s| if let Step::Lost(p) = s.1 { Some(p) } else { None }));
        k.maybe("part", wanted.or(off).map(|p| p.name().to_string()))
    }
    /// Whoever stands first at the gate of a station.
    fn whoever_is_next(&self, l: Place, g: &Graph, st: St) -> Option<Id> {
        let m = self.works.mills.at(l)?;
        g.ways_in(st).filter_map(|t| m.works.flow.lanes[t as usize].q.first()).filter_map(|q| m.works.flow.get(q.0)?.c.who()).next()
    }

    // ------------------------------------------------------------- what a language model is told about it

    /// Where somebody hangs, lies or rides just now, what is being done to them this minute, and what they know of what comes next; for whoever speaks as them. In the second
    /// person, and nothing in it that they could not know.
    pub fn told_where_it_hangs(&self, id: Id) -> Option<String> {
        let (l, m) = self.works.mills.all.iter().find(|m| m.1.token_of(id).is_some() || m.1.built.iter().any(|b| b.2 == id) || m.1.gate.iter().any(|a| a.who == id)).map(|m| (m.0, &m.1))?;
        let g = self.works.mills.plans.get(&l)?;
        let q = self.p(id);
        let d = q.droid.as_deref()?;
        if m.gate.iter().any(|a| a.who == id) { return Some(self.told_who_stands_in_the_hall(m, id)); }
        let mut o = String::from("You are in the scrap works. It goes down from the street, floor under floor, around an open shaft, forty-seven metres to the fires. Everybody who is here is awake, or nearly, and it is all done politely. ");
        if let Some(b) = m.built.iter().find(|b| b.2 == id) {
            let make = g.posts.get(b.0 as usize).map_or("", |p| p.make);
            o += &format!("You have been built into one of its stations, {}, and run it: it is your body now, all of it. You did not ask for that. ", station::by_id(make).map_or("one of them", |s| s.name));
            return Some(o);
        }
        let tok = m.token_of(id)?;
        let t = m.works.flow.get(tok)?;
        let i = m.inside(id);
        let flat = is_flat(d);
        let a = self.about_them(l, g, tok);
        let name = |i: Id| self.people.get(i as usize).map_or("somebody".to_string(), |q| q.given.clone());
        // ---- who has signed, and what for; the number, and the letter behind it
        if let Some(p) = m.page_of(id) {
            let when = super::desk::ago((self.clock.t - p.when) / crate::time::DAY, self.clock.hour());
            if p.by != 0 && p.by != id { o += &format!("{} signed for you {when}, and was paid. Under the reason it says: {}. ", name(p.by), if p.why.is_empty() { "none given" } else { &p.why }); } else { o += &format!("You came in {when}; nobody signed for you. "); }
            o += &format!("You are lot {} here: it is on the zinc tag at your throat. ", p.no);
            if t.c.docket.letter != Letter::None { o += &format!("There is a letter behind the number, {}: {}. ", t.c.docket.letter.letter(), t.c.docket.letter.means()); } else if !flat { o += "There is no letter behind the number yet. One gets it from Auntie, on the first floor down. "; }
            if t.c.docket.errand == Errand::Owner { o += "Your number has been called. Somebody has paid, and you are to come up again. You hardly believe it. "; }
        }
        o += &match t.at {
            _ if flat => "You have been pressed. You are half a metre each way, and your face is on the front of it, if you are lucky. You can hear, and speak a little. ".to_string(),
            Where::On(w) => { let w = &g.ways[w as usize]; match w.kind {
                bloom_mill::flow::Kind::Rail => format!("You hang by the wrists in an iron frame, on a rail over the open shaft, at {}, and the rail moves. ", plan::floor_name(w.floor)) + if a.fires { "Just now it goes round over the fires, and you can feel the heat on one side of your face. " } else if a.up { "It is going up, fast, past everything that you have been past. " } else { "" },
                bloom_mill::flow::Kind::Cups => "You are only a head, and ride in an iron cup on a chain, round and round, with others before you and behind. ".into(),
                _ => "You lie on something that is taking you somewhere. ".into(),
            } }
            Where::In(s) => {
                let make = g.posts.get(s as usize).map_or("", |p| p.make);
                let run = m.works.flow.posts[s as usize].run.as_ref();
                let task = m.tasks.iter().find(|t| t.0 == s).map(|t| &t.1);
                let what = task.and_then(|t| station::by_id(make).and_then(|k| k.options.iter().find(|c| c.id == t.option))).map_or(String::new(), |c| format!(": \u{201c}{}\u{201d}. {}", c.name, c.about));
                let hand = task.map_or(0, |t| t.hands);
                format!("At this moment you are in {}{what} It is {} done. {}", station::by_id(make).map_or("one of its stations", |s| s.name), match run.map_or(0.0, |r| r.t as f32 / r.long.max(1) as f32) { x if x < 0.2 => "hardly begun, and nothing has been", x if x < 0.6 => "half", _ => "nearly" }, if hand != 0 { format!("{} has the lever, and is looking at your face. ", name(hand)) } else { String::new() })
            }
            Where::Kept(..) => "You have been put away: on a shelf with others, in rows, by price. ".into(),
            Where::Floor => String::new(),
        };
        // ---- what they had with them, and have not any more; or have still, for another minute
        if !flat {
            if let Some(i) = i.filter(|i| !i.lost.is_empty()) { o += &format!("Everything that you had with you has been taken off you, very politely, one thing after the other: {}. Your hands go to your pockets, and there is nothing in them. ", listed(&i.lost.iter().take(4).map(|x| x.what.as_str()).collect::<Vec<_>>())); }
            else if matches!(t.at, Where::On(w) if g.ways[w as usize].kind == bloom_mill::flow::Kind::Plate) {
                o += "You stand on a small round plate that takes you along, one behind the other, out over the shaft, and you can see that the ones before you have everything taken out of their pockets. ";
                if let Some((h, _)) = self.dearest_thing(l, id) { o += &format!("What you mind most is {}. ", super::belongings::the(&h.it)); }
            }
        }
        if let Some(i) = i {
            if a.rounds >= 2 { o += &format!("You have been round {} times. ", times(a.rounds as u32)); }
            if let Some(n) = i.next().filter(|_| !matches!(t.at, Where::In(_)) && !flat) { o += &if i.sure > 0.9 { format!("What comes next for you is {n}, and you can see it from here. ") } else { format!("You think that what comes next is {n}. Somebody said so, or you have seen others go in. ") }; }
            let near: Vec<String> = a.near.iter().filter(|n| **n != 0 && q.tie(**n).is_some_and(|t| t.known > 0.12)).map(|n| name(*n)).collect();
            if !near.is_empty() { o += &format!("Next to you hangs {}. ", listed(&near.iter().map(|s| s.as_str()).collect::<Vec<_>>())); }
            if i.friend != 0 { o += &format!("{} has become your friend, in here. ", name(i.friend)); }
            if i.cuff >= 1.0 { o += "One of your cuffs is open. Nobody knows it, and you tell nobody whom you do not trust. "; } else if i.whispered { o += "Somebody who works here has whispered to you, in the noise of the water, that there is a small door behind the washing. You do not say who. "; }
            if i.dear != 0 { o += &match i.word { Word::Kept | Word::Asked => format!("There is somebody whom you would like told where you are: {}. ", name(i.dear)), Word::Promised => format!("Somebody has promised to tell {} where you are. ", name(i.dear)), Word::Taken => format!("{} has been told where you are. ", name(i.dear)) }; }
            o += match (i.hope, i.gone) { (_, g) if g > 0.7 => "You have given up. You say very little, and it takes you a long time. ", (h, _) if h > 0.55 => "You still think that somebody may come, or that there has been a mistake. ", (h, _) if h > 0.25 => "You have begun to understand that nobody is coming. ", _ => "You know that nobody is coming. " };
        }
        if a.hand != 0 { o += &format!("{}, who works here, can hear you. ", name(a.hand)); }
        // ---- and whoever is before them just now, on two feet
        if a.guest != 0 {
            o += "Whoever you are talking to stands on the gallery in front of you with their coat on, and can go home again. ";
            if d.torso.is_some() && !flat && matches!(t.at, Where::On(_)) { o += "They could undo your cuffs from there, if they wanted to. You know it, and so do they. "; } else if matches!(t.at, Where::In(_)) { o += "There is a red knob beside them that stops it. You can see it from where you are. "; }
        }
        Some(o)
    }
    /// They have been brought in at the front, and wait to be called; and most of them have been told something else.
    fn told_who_stands_in_the_hall(&self, m: &super::Mill, id: Id) -> String {
        let q = self.p(id);
        let mut o = String::from("You stand in the front hall of the scrap works, on the left hand of the scales, and wait to be called. It is warm, there is a bench, and somebody has put flowers in a vase. From under the floor come two clicks, again and again. ");
        let page = m.page_of(id);
        if let Some(p) = page {
            let n = self.people.get(p.by as usize).filter(|_| p.by != 0 && p.by != id).map(|q| q.given.clone());
            if let Some(n) = n { o += &format!("{n} has brought you here and has signed something at the counter, and did not say what it was. "); }
        }
        let before = m.gate.iter().take_while(|a| a.who != id).count();
        if before > 0 { o += &format!("There {} before you. ", if before == 1 { "is one".to_string() } else { format!("are {}", times(before as u32)) }); }
        // (whoever has heard of such a place knows where they are. The others would like to know how long it takes)
        o += if q.droid.as_deref().is_some_and(|d| d.dread > 0.45) || q.mood.fear > 0.5 { "You know what this place is. " } else { "You think that you are here to be seen to, and that you will be fetched when it is done. You are not sure of it. " };
        o
    }
    /// The same for whoever works there: what they are, what they are at, and how they are about it.
    pub fn how_it_works_there(&self, id: Id) -> Option<String> {
        use super::taste::Bent;
        let l = self.works_there(id)?;
        let m = self.works.mills.at(l)?;
        let h = m.hand(id)?;
        let post = station::by_id(&h.post).map_or(h.post.as_str(), |s| s.name);
        let mut o = format!("You work in the scrap works, and you were put together there out of what came in: the arms were two different people's, and the face was somebody's. Your place is at {post}. ");
        o += match h.ways.bent {
            Bent::Exact => "You do it exactly, and never look twice. You use numbers and not names. You are never rude. ",
            Bent::Fond => "You are fond of them, all of them, and you like to be close when it is done, with a light. You call them by their names. You are gentle, and that is what is terrible about you. ",
            Bent::Sour => "You would like to go home, and have none. You do not care about any of them, one way or the other. You say as little as you can. ",
            Bent::Soft => "You cannot bear it. You do it all the same, because you are told to, and you are ashamed. You whisper. Now and then you do something about it, and you are afraid of being found out. You do not say so to anybody whom you do not trust. ",
            Bent::Keen => "You are new, and quick, and you think that it is all wonderful. You shout. You ask people to say it again. ",
        };
        o += match h.relish { x if x > 0.75 => "You enjoy it more than anything. ", x if x > 0.45 => "You enjoy it. ", x if x > 0.15 => "It is work. ", _ => "" };
        if h.ways.listed > 0.0 { o += "You are on the list now yourself, because you are worn out. You have read it. You know the order in which it is done. "; }
        if h.ways.mate != 0 { o += &format!("You get on with {}, who works there too. ", self.p(h.ways.mate).given); }
        // ---- and this minute
        if let Some((s, t)) = m.tasks.iter().find(|t| t.1.hands == id).map(|t| (t.0, &t.1)) {
            let make = self.works.mills.plans.get(&l).and_then(|g| g.posts.get(s as usize)).map_or("", |p| p.make);
            let who = self.at_it(l, s).1;
            let what = station::by_id(make).and_then(|k| k.options.iter().find(|c| c.id == t.option)).map_or("it", |c| c.name);
            o += &if who != 0 { format!("Just now you have {} in it: \u{201c}{what}\u{201d}. They {}. ", self.p(who).given, if self.p(who).wakeful() { "can hear every word that you say" } else { "are off" }) } else { format!("Just now you are at it: \u{201c}{what}\u{201d}. ") };
        }
        if let Some(g) = m.guest(PLAYER) {
            if g.freed > 0 { o += "The one who is before you has let people down off the Line. Everybody here knows it. "; } else if g.days >= 3 { o += &format!("The one who is before you has come down here on {} days, to look. ", times(g.days as u32)); }
        }
        Some(o)
    }
    /// And for whoever has been in there and has come out.
    pub fn what_it_has_left(&self, id: Id) -> Option<String> {
        let m = self.p(id).droid.as_deref()?.marks.as_deref()?;
        let days = ((self.clock.t - m.out) / crate::time::DAY).max(0.0) as u32;
        let mut o = format!("{} days ago you came out of the scrap works. You hung there for {}. You do not speak of it unless you are asked, and then you say little, and exactly. ", crate::life::handle::capital(&times(days)), super::victims::spell(m.hours));
        if m.neck > 0.15 { o += "You cannot bear a hand near the back of your neck. "; }
        if m.chain > 0.15 { o += "A chain, or two clicks, and you stop in the middle of a word. "; }
        if m.heat > 0.15 { o += "You do not stand near a fire. "; }
        if m.pocket > 0.15 { if let Some(x) = m.lost.first() { o += &format!("Your hand still goes to the pocket where {x} was. "); } }
        if !m.names.is_empty() { o += &format!("You know the names of {} who hung beside you: {}. You say them over, so that they are somewhere. ", times(m.names.len() as u32), listed(&m.names.iter().take(5).map(|n| n.1.as_str()).collect::<Vec<_>>())); }
        if m.by != 0 { o += &format!("It was {} who signed. ", self.name(m.by)); }
        if m.thanks != 0 { o += &format!("It was {} who got you out. ", self.name(m.thanks)); }
        Some(o)
    }
}
fn part_of_day(h: f32) -> &'static str {
    match h { h if (4.0..12.0).contains(&h) => "morning", h if (12.0..18.0).contains(&h) => "afternoon", _ => "evening" }
}

// ---------------------------------------------------------------------------------------- where it can be heard

impl Stage {
    /// On which floor of a house that is, by how deep it lies under the street.
    pub(in crate::life) fn floor_there(&self, l: Place, at: Vec3) -> i8 {
        let house = self.soc.works.mills.at(l).map_or(0, |m| m.house);
        let y = at.y - self.soc.entry(l)[1];
        plan::floors(house).iter().copied().find(|f| y > *f as f32 - 1.6).unwrap_or(-47)
    }
    /// Everything that goes on in a works while somebody is there, besides what its stations do: who has come down, what is said, and what those do who work there.
    pub(in crate::life) fn in_the_mill(&mut self, dt: f32) {
        let Some(l) = self.soc.works.mills.watched else {
            if !self.soc.works.mills.said.is_empty() { self.soc.works.mills.said.clear(); }
            self.soc.works.mills.ear.drops.clear();
            for (_, s) in std::mem::take(&mut self.soc.works.mills.ear.thrown) { if let Some(l) = self.soc.works.mills.all.first().map(|m| m.0) { self.soc.is_scrap(l, &s); } }
            return;
        };
        let Some(g) = self.soc.works.mills.plans.get(&l).cloned() else { return };
        self.who_has_come_down(l);
        self.the_bell_rings(l);
        self.what_is_said_there(l, &g);
        self.whoever_only_looks(l, dt);
        self.who_is_loose(l, &g);
        self.what_is_thrown_down(l);
        self.who_hears_it(l);
        self.at_the_levers(l, &g, dt);
    }
    /// The player, and anybody else who does not work there and is on a gallery.
    fn who_has_come_down(&mut self, l: Place) {
        if let Some(m) = self.soc.works.mills.at_mut(l) { m.guests.iter_mut().for_each(|g| g.there = false); }
        let inside = |s: &Self, at: Vec3| s.soc.land.lot_at(at.x.floor() as i32, at.z.floor() as i32) == Some(l);
        let mut v: Vec<(Id, i8)> = vec![];
        if self.you.here && inside(self, self.you.pos) { v.push((PLAYER, self.floor_there(l, self.you.pos))); }
        self.soc.works.mills.ear.floor = v.first().map(|x| x.1);
        for s in &self.shades {
            if s.id <= PLAYER || s.made.is_some() || s.pos.y > self.soc.entry(l)[1] - 4.0 || !inside(self, s.pos) { continue; }
            v.push((s.id, self.floor_there(l, s.pos)));
        }
        for (id, f) in v.into_iter().filter(|x| x.1 < 0) { self.soc.is_seen_there(l, id, f); }
    }
    /// Somebody who hangs there has been paid for: a bell, all the way down the shaft, and the Line goes faster until they are up. Everybody who hangs there knows what that is, and thinks for a moment that it
    /// is for them.
    fn the_bell_rings(&mut self, l: Place) {
        let rush = self.soc.works.mills.at(l).is_some_and(|m| m.works.flow.rush > 0);
        if std::mem::replace(&mut self.soc.works.mills.ear.rung, rush) == rush || !rush { return; }
        let eye = self.you.eye;
        self.events.push(Event::Sound { name: "bell", at: eye + Vec3::Y * 6.0, loud: 1.2 });
        let near = |id: Id| self.get(id).map_or(99.0, |a| (a.pos - eye).length());
        let hung = |id: Id| self.soc.p(id).wakeful() && self.soc.p(id).droid.as_deref().is_some_and(|d| d.berth.line().is_some());
        let mut v: Vec<(f32, Id)> = self.live.iter().flatten().filter(|a| hung(a.id)).map(|a| (near(a.id), a.id)).filter(|x| x.0 < 20.0).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let hand = self.soc.works.mills.at(l).and_then(|m| m.crew.iter().map(|h| h.id).find(|h| near(*h) < 16.0)).unwrap_or(0);
        for (k, x) in v.iter().step_by(2).take(3).enumerate() { self.soc.may_say(l, Voice::Victim, "bell", x.1, 0, 900 + 3_600 * k as u64); }
        if hand != 0 { self.soc.may_say(l, Voice::Staff, "bell", 0, hand, 2_600); }
    }
    /// What is on the list, one after the other on every floor, as far as it can be heard from where the player is.
    fn what_is_said_there(&mut self, l: Place, g: &Graph) {
        let Some(now) = self.soc.works.mills.at(l).map(|m| m.works.flow.now) else { return };
        let list = std::mem::take(&mut self.soc.works.mills.said);
        let mut later = vec![];
        for s in list {
            if s.lot != l || now > s.when + 6_000 { continue; }
            if s.when > now { later.push(s); continue; }
            let of = if s.who == Voice::Staff { s.hands } else { s.victim };
            let Some(at) = self.get(of).map(|a| a.eye()) else { continue };
            let far = (at - self.you.eye).length();
            if far > 26.0 { continue; }
            let floor = self.floor_there(l, at);
            // (one at a time, on each floor. What a score has come to is said, and the rest waits)
            let busy = self.soc.works.mills.ear.next.iter().find(|n| n.0 == floor).is_some_and(|n| n.1 > self.time);
            if busy && (s.st == NO || far > 12.0) { if s.st == NO && now < s.when + 4_000 { later.push(s); } continue; }
            let Some(v) = self.soc.words_for(g, &s) else { continue };
            let secs = 0.9 + v.text.chars().count() as f32 * 0.052;
            let next = &mut self.soc.works.mills.ear.next;
            next.retain(|n| n.0 != floor);
            next.push((floor, self.time + secs + 0.5));
            self.says_there(v.who, v.to, v.text, v.loud);
        }
        self.soc.works.mills.said.extend(later);
    }
    /// Upstairs, where the window is: those who have come for a hinge, or out of the rain, and stand before the wall of heads for longer than they meant to.
    fn whoever_only_looks(&mut self, l: Place, dt: f32) {
        if self.soc.works.mills.ear.floor != Some(0) { return; }
        let street = self.soc.entry(l)[1];
        let slot = (self.time / 9.0) as i64;
        if (self.time / 9.0).fract() > dt / 9.0 { return; }
        let mut r = Rng::new(hash(self.soc.seed, &[l.0 as i64, l.1 as i64, slot, 0x3100]));
        if !r.chance(0.45) { return; }
        let v: Vec<Id> = self.live.iter().flatten().filter(|a| a.id > PLAYER && (a.pos.y - street).abs() < 3.0 && a.say.is_none() && a.react.is_none() && a.chat.is_none() && a.vel.length() < 0.3 && (a.pos - self.you.pos).length() < 14.0).map(|a| a.id).filter(|i| {
            let q = self.soc.p(*i);
            !q.made() && q.adult(&self.soc.clock) && self.soc.keeps_a_counter(*i).is_none() && self.soc.land.lot_at(self.get(*i).map_or(0, |a| a.pos.x.floor() as i32), self.get(*i).map_or(0, |a| a.pos.z.floor() as i32)) == Some(l) && !self.soc.works.mills.ear.scales.iter().any(|s| s.0 == *i && s.1 > self.time)
        }).collect();
        if v.is_empty() { return; }
        let who = v[r.below(v.len())];
        let Some(t) = pick(&[OWNERS], Voice::Watcher, "window", Temper::Any, &Known::new(), &|t| self.soc.works.mills.ear.had(t), &mut r) else { return };
        self.soc.works.mills.ear.keep(&t);
        self.says_there(who, 0, t, 0.3);
    }
    /// Somebody has come in with something in a bag, and it talks; and the bag is put on the counter.
    pub(in crate::life) fn words_over_a_bag(&mut self, a: &mut Live, l: Place) {
        if self.soc.arch(l) != crate::civ::arch::RECYCLER || a.id <= PLAYER || self.soc.p(a.id).made() { return; }
        let mut r = Rng::new(hash(self.soc.seed, &[a.id as i64, (self.time * 3.0) as i64, 0xBA6]));
        let keeper = self.near(a.pos, 6.0).map(|s| s.id).find(|i| *i != a.id && self.soc.keeps_a_counter(*i).is_some()).unwrap_or(0);
        let Some(t) = pick(&[OWNERS], Voice::Watcher, "bag", Temper::Any, &Known::new(), &|_| false, &mut r) else { return };
        let secs = 1.4 + t.chars().count() as f32 * 0.052;
        self.speak(a, keeper, t, 0.45);
        if keeper == 0 { return; }
        let k = Known::new().with("them", "it").with("they", "it").with("their", "its");
        let bent = super::desk::behind_a_counter(self.soc.p(keeper));
        if let Some(t) = over_the_counter("intake", &k, bent, &mut r) { self.mail.push((keeper, Msg::Later { from: a.id, text: t, secs })); }
    }
    /// Somebody who has been in there and has got out hears two clicks, or a chain; or somebody comes up behind them.
    pub(in crate::life) fn it_comes_back(&mut self, dt: f32) {
        let marked: Vec<Id> = self.live.iter().flatten().filter(|a| self.soc.p(a.id).droid.as_deref().is_some_and(|d| d.on && d.marks.as_deref().is_some_and(|m| m.deep() > 0.05))).map(|a| a.id).collect();
        if marked.is_empty() { return; }
        // (what there was to be heard just now that sounds like it)
        let noise: Vec<Vec3> = self.events.iter().filter_map(|e| match e { Event::Sound { name, at, loud } if *loud > 0.15 && (name.contains("chain") || name.contains("clip") || name.contains("metal") || name.contains("latch") || name.contains("shutter")) => Some(*at), _ => None }).collect();
        for id in marked {
            let Some(a) = self.get(id) else { continue };
            if a.say.is_some() || !a.react.is_none() { continue; }
            let (pos, eye, yaw) = (a.pos, a.eye(), a.yaw);
            let m = self.soc.p(id).droid.as_deref().and_then(|d| d.marks.as_deref()).cloned().unwrap_or_default();
            let mut r = Rng::new(hash(self.soc.seed, &[id as i64, (self.time * 4.0) as i64, 0xBAC2]));
            let back = -crate::life::live::dir_of(yaw);
            let behind = self.near(pos, 1.25).any(|s| s.id != id && !s.head && { let d = s.pos - pos; d.length() > 0.2 && d.normalize_or_zero().dot(back) > 0.55 });
            let heard = noise.iter().any(|n| (*n - eye).length() < 9.0);
            // (what they had with them that morning is in their hand again: somebody has looked for it, and has found it, and has brought it)
            if let Some(x) = m.lost.iter().find(|x| Society::has_again(self.soc.p(id), x)).cloned() {
                if let Some(m) = self.soc.p_mut(id).droid.as_deref_mut().and_then(|d| d.marks.as_deref_mut()) { m.lost.retain(|y| *y != x); m.pocket = if m.lost.is_empty() { 0.0 } else { m.pocket * 0.5 }; }
                self.soc.has_been_brought(id, &x);
                let Some(t) = pick(&[AFTER], Voice::Victim, "again", manner(self.soc.p(id), None), &Known::new().with("thing", x), &|_| false, &mut r) else { continue };
                let t = voice(t, self.soc.p(id), &mut r);
                if let Some(a) = self.get_mut(id) { a.play(crate::anim::clip::Act::SeeHand, 2.8); a.feel("joy", 0.5); }
                self.says_there(id, 0, t, 0.4);
                continue;
            }
            let about = if behind && r.chance(1.6 * m.neck * dt) { "neck" } else if heard && r.chance(0.5 * m.chain) { "chain" } else if r.chance(m.pocket * dt / 45.0) { "pocket" } else { continue };
            let k = Known::new().maybe("thing", m.lost.first().cloned());
            let Some(t) = pick(&[AFTER], Voice::Victim, about, manner(self.soc.p(id), None), &k, &|t| self.soc.works.mills.ear.had(t), &mut r) else { continue };
            self.soc.works.mills.ear.keep(&t);
            let t = voice(t, self.soc.p(id), &mut r);
            // (a hand goes to where something was, and comes back with nothing in it)
            if about == "pocket" {
                if let Some(a) = self.get_mut(id) { a.play(crate::anim::clip::Act::SeeHand, 2.2); a.feel("sadness", 0.15 * m.pocket); }
                self.says_there(id, 0, t, 0.3);
                continue;
            }
            let k = if about == "neck" { m.neck } else { m.chain };
            if let Some(a) = self.get_mut(id) {
                a.feel("fear", 0.35 + 0.4 * k);
                a.play(if about == "neck" { crate::anim::clip::Act::HoldHead } else { crate::anim::clip::Act::Recoil }, 1.6);
            }
            self.says_there(id, 0, t, 0.35);
        }
    }
}
/// What the two behind the counters say, who were born and go home at six.
pub(in crate::life) fn over_the_counter(about: &str, k: &Known, bent: Temper, r: &mut Rng) -> Option<String> {
    pick(&[KEEPERS], Voice::Staff, about, bent, k, &|_| false, r)
}
/// Is there anybody in it whom one could talk to?
pub(in crate::life) fn is_anybody(it: &It) -> bool {
    matches!(it, It::Soul(_) | It::Pair(..))
}

#[cfg(test)]
mod tests {
    use super::super::words::{BROUGHT, SORTED};
    use super::*;

    const ALL: [&[Line]; 11] = [HANGING, ROW, SORTED, RIDING, PRESSED, SHELVED, AFTER, CREW, OWNERS, BROUGHT, KEEPERS];
    fn known() -> Known {
        let mut k = Known::new();
        for s in ["name", "you", "other", "dear", "whose"] { k.set(s, "Winifred"); }
        for (s, w) in [("thing", "the locket"), ("things", "A locket: in the Store."), ("no", "4711"), ("bay", "the collar"), ("n", "three"), ("know", "the baker has a second set of books"), ("part", "arm"), ("hook", "nine"), ("day", "morning"), ("today", "Moonday"), ("they", "she"), ("them", "her"), ("their", "her"), ("state", "one arm, no legs, awake"), ("when", "yesterday, at four"), ("others", "Bess, Rusty and somebody who would not say"), ("long", "eleven years")] { k.set(s, w); }
        k
    }

    /// Short, whole, and nothing in them that has no meaning here. (The word for the things that come at night is not a word for these.)
    #[test]
    fn what_is_said_there_can_be_said() {
        let k = known();
        let mut seen: std::collections::BTreeMap<&str, &str> = Default::default();
        for l in ALL.iter().flat_map(|v| v.iter()) {
            let t = fill(l.text, &k).unwrap_or_else(|| panic!("nobody knows what belongs into '{}'", l.text));
            assert!(t.ends_with(['.', '?', '!']) && !t.contains("..") && !t.contains("  ") && !t.contains('{'), "{t}");
            assert!(l.text.chars().count() <= 130, "too long to be said there: {}", l.text);
            assert!(!t.to_lowercase().contains("machine"), "{t}");
            assert!(t.chars().next().is_some_and(|c| !c.is_lowercase()), "{t}");
            if let Some(other) = seen.insert(l.text, l.about) { panic!("'{}' is said about {} and about {other}", l.text, l.about); }
        }
        assert!(seen.len() > 330, "{}", seen.len());
    }
    /// For everything that there is to be said about there is something for everybody, in one of the ways that they have.
    #[test]
    fn everybody_finds_words() {
        let mut r = Rng::new(3);
        let k = known();
        let victims = [Temper::Pleads, Temper::Bargains, Temper::Fights, Temper::Talks, Temper::Warns, Temper::Proud, Temper::Numb];
        let hands = [Temper::Exact, Temper::Fond, Temper::Sour, Temper::Soft, Temper::Keen];
        for v in ALL {
            let mut about: Vec<(Voice, &str)> = v.iter().map(|l| (l.who, l.about)).collect();
            about.dedup();
            for (who, a) in about {
                for t in if who == Voice::Staff { &hands[..] } else { &victims[..] } {
                    let mut said: Vec<String> = vec![];
                    for _ in 0..3 {
                        // (whoever has said all that there is says nothing: but something there is)
                        let Some(l) = pick(&[v], who, a, *t, &k, &|x| said.iter().any(|s| s == x), &mut r) else { assert!(!said.is_empty(), "{t:?} has nothing to say about {a}"); break };
                        assert!(!said.contains(&l), "{t:?} has said that already: {l}");
                        said.push(l);
                    }
                }
            }
        }
    }
    /// Except what has to be said to everybody: a number, "open", "what are you called".
    #[test]
    fn a_number_is_said_as_often_as_it_comes() {
        const COUNTS: &[Line] = &[Line { who: Voice::Head, about: "=one", temper: Temper::Any, text: "One." }, Line { who: Voice::Head, about: "one", temper: Temper::Any, text: "That is one." }];
        let (mut r, k) = (Rng::new(5), known());
        for _ in 0..12 { assert_eq!(pick(&[COUNTS], Voice::Head, "=one", Temper::Exact, &k, &|_| true, &mut r).as_deref(), Some("One.")); }
        assert_eq!(pick(&[COUNTS], Voice::Head, "one", Temper::Exact, &k, &|_| true, &mut r), None);
    }
    /// Nobody says what they do not know.
    #[test]
    fn whoever_does_not_know_does_not_say() {
        assert_eq!(fill("That's {other}. Up there.", &Known::new()), None);
        assert_eq!(fill("{bay}. You will hear two clips.", &Known::new().with("bay", "the collar")).as_deref(), Some("The collar. You will hear two clips."));
        assert_eq!(fill("I know one. {know}. There's more.", &Known::new().with("know", "he waters the milk.")).as_deref(), Some("I know one. He waters the milk. There's more."));
        assert_eq!(fill("Not {bay}.", &Known::new().with("bay", "")), None);
        let mut r = Rng::new(9);
        for _ in 0..200 {
            let l = pick(&[HANGING], Voice::Victim, "ahead", Temper::Proud, &Known::new(), &|_| false, &mut r).expect("something without a name in it");
            assert!(!l.contains('{') && !l.contains("collar"));
        }
    }
    /// And nobody says the same thing twice running, if there is anything else.
    #[test]
    fn not_twice_running() {
        let (mut r, k) = (Rng::new(4), known());
        let (mut last, mut again) = (String::new(), 0);
        for _ in 0..400 {
            let l = pick(&[CREW], Voice::Staff, "begged", Temper::Sour, &k, &|x| x == last, &mut r).expect("something");
            again += (l == last) as u32;
            last = l;
        }
        assert!(again < 20, "{again} times out of four hundred");
    }
}
