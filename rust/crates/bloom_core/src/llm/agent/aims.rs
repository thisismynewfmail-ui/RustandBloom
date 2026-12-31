//! What somebody wants, and how they mean to go about it.
//!
//! An [`Aim`] is something wanted: why, how badly, since when, and out of what it came. It may have a way to it, which is a handful of
//! [`Step`]s in their own words, each of them tied to the world as far as it goes (`ground.rs`): with whom, where, at what hour, and
//! whether the body can do it by itself or the mind has to be there. A [`Promise`] is what somebody owes somebody. A [`Resolve`] leans
//! on the scale for a while: *not to the tavern this week*. And a [`Thread`] is something that has been set going and will come back
//! by itself: a notice on the board, a thing put up for sale.
//!
//! Everything here is only data and bookkeeping. Who walks where on account of it is in `errands.rs`, and who is asked about it in `cycle.rs`.

use crate::life::mind::Goal;
use crate::life::person::Id;
use crate::life::society::Society;
use crate::time::{DAY, HOUR};
use serde::{Deserialize, Serialize};

/// Out of what it came.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Whence {
    #[default]
    Own,
    /// something they lack
    Need,
    /// somebody has asked it of them
    Asked(Id),
    /// they have given their word
    Word(Id),
    /// what they have hoped for all along
    Hope,
    /// what this day is to be like; it is over when the day is
    Day,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    #[default]
    Open,
    /// not now
    Resting,
    Done,
    Dropped,
}

/// What it takes to do a step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// the body goes and does it, and that is that: eat, sleep, work
    Body,
    /// one has to be there with one's wits: ask, sell, look, decide
    #[default]
    Mind,
    /// let the time go by, until something is so
    Wait,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stand {
    #[default]
    Todo,
    /// on the way there
    Going,
    /// there, and it is being thought about or done
    There,
    Done,
    Failed,
    Skipped,
}
impl Stand {
    pub fn over(self) -> bool {
        matches!(self, Stand::Done | Stand::Failed | Stand::Skipped)
    }
}

/// One step of the way.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Step {
    /// in their own words
    pub text: String,
    pub kind: Kind,
    /// what the body is about meanwhile
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goal: Option<Goal>,
    #[serde(skip_serializing_if = "none")]
    pub who: Id,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lot: Option<(u16, u16)>,
    /// hour of the day; below nought, whenever it comes to it
    pub hour: f32,
    /// not before this moment, and (for waiting) not after that one
    pub from: f64,
    pub till: f64,
    pub stand: Stand,
    pub tries: u8,
    /// when it was set about, and what came of it
    pub since: f64,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub came: String,
}
fn none(i: &Id) -> bool {
    *i == 0
}
impl Step {
    pub fn plain(text: impl Into<String>) -> Step {
        Step { text: text.into(), hour: -1.0, ..Default::default() }
    }
    /// Where and with whom and when, as far as that is settled: `with Toma Harl, at the Crooked Kettle, 18:00`.
    pub fn grounds(&self, s: &Society, now: f64) -> String {
        let mut v = vec![];
        if self.who != 0 {
            v.push(format!("with {}", if self.who == crate::life::person::PLAYER { "the traveller".to_string() } else { s.p(self.who).name() }));
        }
        if let Some(n) = self.lot.and_then(|l| s.lots.get(&l)).map(|f| f.name.clone()).filter(|n| !n.is_empty()) {
            v.push(format!("at {n}"));
        }
        if self.from > now {
            let d = (self.from / DAY).floor() - (now / DAY).floor();
            if d >= 1.0 {
                v.push(if d < 2.0 { "tomorrow".into() } else { format!("in {d:.0} days") });
            }
        }
        if self.hour >= 0.0 {
            v.push(format!("{:02}:{:02}", self.hour as i32, (self.hour.fract() * 60.0) as i32));
        }
        v.join(", ")
    }
    /// Is this the hour for it?
    pub fn due(&self, now: f64) -> bool {
        if now < self.from {
            return false;
        }
        if self.hour < 0.0 {
            return true;
        }
        let hour = ((now / HOUR) % 24.0) as f32;
        // (up to half an hour before, for the way there; and until three hours after it is better late than never)
        !(3.0..23.4).contains(&(hour - self.hour).rem_euclid(24.0))
    }
}

/// Something wanted.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Aim {
    pub id: u32,
    pub what: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub why: String,
    /// 0 a whim .. 1 what their life is about
    pub weight: f32,
    pub from: Whence,
    pub state: State,
    pub since: f64,
    /// it is no use after that; nought, for no such hour
    pub till: f64,
    pub steps: Vec<Step>,
    /// what has come of it so far
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub log: Vec<(f64, String)>,
    /// how often the way to it has had to be thought out anew, how often they have been asked about it and nothing has come of that, and when it was last thought about
    pub anew: u8,
    #[serde(skip_serializing_if = "once")]
    pub asked: u8,
    pub seen: f64,
}
fn once(n: &u8) -> bool {
    *n == 0
}
impl Aim {
    /// The step it has come to: the first that is not over.
    pub fn at(&self) -> Option<usize> {
        self.steps.iter().position(|s| !s.stand.over())
    }
    pub fn open(&self) -> bool {
        self.state == State::Open
    }
    pub fn note(&mut self, t: f64, what: impl Into<String>) {
        self.log.push((t, what.into()));
        if self.log.len() > 24 {
            self.log.remove(1);
        }
    }
    /// How far along, 0..1.
    pub fn along(&self) -> f32 {
        if self.steps.is_empty() { 0.0 } else { self.steps.iter().filter(|s| s.stand.over()).count() as f32 / self.steps.len() as f32 }
    }
    /// As it is told to whoever wants it.
    pub fn line(&self, s: &Society, now: f64) -> String {
        let much = match self.weight { w if w > 0.75 => "above all", w if w > 0.5 => "very much", w if w > 0.25 => "", _ => "a little" };
        let mut o = format!("#{} {}", self.id, self.what.trim_end_matches('.'));
        if !much.is_empty() {
            o += &format!(" ({much})");
        }
        if !self.why.is_empty() {
            o += &format!(", because {}", self.why.trim_end_matches('.').trim_start_matches("because "));
        }
        if self.state == State::Resting {
            return o + ". You have put it off for now.";
        }
        match self.at() {
            _ if self.steps.is_empty() => o += ". You have not thought out yet how.",
            Some(k) => {
                let st = &self.steps[k];
                let g = st.grounds(s, now);
                o += &format!(". Step {} of {}: {}{}", k + 1, self.steps.len(), st.text.trim_end_matches('.'), if g.is_empty() { String::new() } else { format!(" ({g})") });
                o += match st.stand { Stand::Going => "; you are on your way to it.", Stand::There => "; you are at it now.", _ => "." };
                if let Some(p) = self.steps[..k].iter().rev().find(|p| !p.came.is_empty()) {
                    o += &format!(" Before that: {}", p.came);
                }
            }
            None => o += ". Every step of it is behind you.",
        }
        if self.anew > 2 {
            o += &format!(" You have had to think it out anew {} times.", self.anew);
        }
        o
    }
}

/// Something somebody owes somebody.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Promise {
    pub id: u32,
    pub by: Id,
    pub to: Id,
    pub what: String,
    pub made: f64,
    /// by when; nought, for no particular hour
    pub due: f64,
    /// nothing yet, kept, broken
    pub kept: Option<bool>,
}
impl Promise {
    pub fn line(&self, s: &Society, me: Id, now: f64) -> String {
        let n = |i: Id| if i == me { "you".to_string() } else if i == crate::life::person::PLAYER { "the traveller".into() } else { s.p(i).given.clone() };
        let when = if self.due <= 0.0 { String::new() } else if now > self.due { ", and that is past".into() } else { let h = (self.due - now) / HOUR; if h < 20.0 { format!(", within {h:.0} hours") } else { format!(", within {:.0} days", (h / 24.0).ceil()) } };
        format!("{} promised {}: {}{when}", n(self.by), n(self.to), self.what.trim_end_matches('.'))
    }
}

/// For a while something weighs more, or less, than it would by itself.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Resolve {
    pub goal: Goal,
    /// -1 on no account .. 1 whenever there is a chance
    pub much: f32,
    pub till: f64,
    #[serde(default)]
    pub why: String,
}

/// Something set going that will come back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Out {
    /// a notice: work that is asked for, or something for sale
    Notice(u32),
    /// a letter, and to whom
    Letter(Id),
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Thread {
    pub out: Out,
    pub what: String,
    pub since: f64,
    /// who has taken it on, as far as they know; and when they last thought about it
    #[serde(default)]
    pub taker: Id,
    #[serde(default)]
    pub seen: f64,
}

/// So much of everything is kept.
pub const AIMS: usize = 24;
pub const OPEN: usize = 7;

/// All that somebody wants, owes, and has set going.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wants {
    pub aims: Vec<Aim>,
    pub promises: Vec<Promise>,
    pub resolves: Vec<Resolve>,
    pub threads: Vec<Thread>,
    pub next: u32,
}
impl Wants {
    pub fn aim(&self, id: u32) -> Option<&Aim> {
        self.aims.iter().find(|a| a.id == id)
    }
    pub fn aim_mut(&mut self, id: u32) -> Option<&mut Aim> {
        self.aims.iter_mut().find(|a| a.id == id)
    }
    /// Whatever is still wanted, the most wanted first.
    pub fn open(&self) -> Vec<&Aim> {
        let mut v: Vec<&Aim> = self.aims.iter().filter(|a| a.open()).collect();
        v.sort_by(|a, b| b.weight.total_cmp(&a.weight).then(a.id.cmp(&b.id)));
        v
    }
    fn number(&mut self) -> u32 {
        self.next += 1;
        self.next
    }
    /// The aim that is meant by a number, or by some words of it.
    pub fn meant(&self, t: &str) -> Option<u32> {
        let t = t.trim().trim_start_matches('#');
        if let Some(a) = t.split(|c: char| !c.is_ascii_digit()).next().and_then(|n| n.parse::<u32>().ok()).and_then(|n| self.aim(n)) {
            return Some(a.id);
        }
        let want = super::past::roots(t);
        if want.is_empty() {
            // ("this", "it": whatever is on top)
            return if self.open().len() == 1 { Some(self.open()[0].id) } else { None };
        }
        let hits = |a: &&Aim| { let r = super::past::roots(&a.what); want.iter().filter(|w| r.contains(w)).count() };
        self.aims.iter().filter(|a| matches!(a.state, State::Open | State::Resting)).max_by_key(hits).filter(|a| hits(a) > 0).map(|a| a.id)
    }
    /// Want something. If it is wanted already, it is wanted more.
    pub fn want(&mut self, what: &str, why: &str, weight: f32, from: Whence, now: f64) -> u32 {
        let what = super::super::wire::one_line(what.trim().trim_matches('"'), 180);
        let r = super::past::roots(&what);
        let same = |a: &Aim| {
            let o = super::past::roots(&a.what);
            a.what.eq_ignore_ascii_case(&what) || r.len() > 1 && o.len() > 1 && r.iter().filter(|x| o.contains(x)).count() * 5 >= r.len().max(o.len()) * 4
        };
        if let Some(a) = self.aims.iter_mut().find(|a| matches!(a.state, State::Open | State::Resting) && (a.from == from || from != Whence::Day && a.from != Whence::Day) && same(a)) {
            a.weight = a.weight.max(weight);
            a.state = State::Open;
            if a.why.is_empty() {
                a.why = why.into();
            }
            return a.id;
        }
        let id = self.number();
        self.aims.push(Aim { id, what, why: super::super::wire::one_line(why, 160), weight: weight.clamp(0.05, 1.0), from, since: now, till: if from == Whence::Day { (now / DAY).floor() * DAY + DAY + 3.0 * HOUR } else { 0.0 }, ..Default::default() });
        // (nobody can want everything at once: what is wanted least waits)
        let open: Vec<u32> = self.open().iter().filter(|a| a.from != Whence::Day).skip(OPEN).map(|a| a.id).collect();
        for i in open {
            if let Some(a) = self.aim_mut(i) {
                (a.state, a.seen) = (State::Resting, now);
            }
        }
        while self.aims.len() > AIMS {
            // (what is over goes first, the oldest of it; then what has been put off longest)
            let over = |a: &Aim| match a.state { State::Done | State::Dropped => 0, State::Resting => 1, State::Open => 2 };
            let Some(i) = (0..self.aims.len()).min_by(|a, b| over(&self.aims[*a]).cmp(&over(&self.aims[*b])).then(self.aims[*a].since.total_cmp(&self.aims[*b].since))) else { break };
            self.aims.remove(i);
        }
        id
    }
    /// It has come out one way or the other.
    pub fn close(&mut self, id: u32, how: State, came: &str, now: f64) -> Option<Aim> {
        let a = self.aim_mut(id)?;
        if !matches!(a.state, State::Open | State::Resting) {
            return None;
        }
        a.state = how;
        for s in a.steps.iter_mut().filter(|s| !s.stand.over()) {
            s.stand = if how == State::Done { Stand::Skipped } else { Stand::Failed };
        }
        if !came.is_empty() {
            a.note(now, came);
        }
        Some(a.clone())
    }

    pub fn promise(&mut self, by: Id, to: Id, what: &str, due: f64, now: f64) -> u32 {
        let what = super::super::wire::one_line(what.trim().trim_matches('"'), 180);
        if let Some(p) = self.promises.iter_mut().find(|p| p.kept.is_none() && p.by == by && p.to == to && { let (a, b) = (super::past::roots(&p.what), super::past::roots(&what)); p.what == what || a.len() > 1 && a == b }) {
            p.due = due;
            return p.id;
        }
        let id = self.number();
        self.promises.push(Promise { id, by, to, what, made: now, due, kept: None });
        if self.promises.len() > 24 {
            let i = self.promises.iter().position(|p| p.kept.is_some()).unwrap_or(0);
            self.promises.remove(i);
        }
        id
    }
    pub fn owed(&self) -> impl Iterator<Item = &Promise> {
        self.promises.iter().filter(|p| p.kept.is_none())
    }
    /// The day is over, and with it whatever was only for that day.
    pub fn midnight(&mut self, now: f64) {
        for a in &mut self.aims {
            if matches!(a.state, State::Open | State::Resting) && a.till > 0.0 && now > a.till {
                a.state = if a.at().is_none() && !a.steps.is_empty() { State::Done } else { State::Dropped };
            }
        }
        self.resolves.retain(|r| r.till > now);
        self.promises.retain(|p| p.kept.is_none() || now - p.made < 20.0 * DAY);
        self.threads.retain(|t| now - t.since < 20.0 * DAY);
        self.comes_to_mind(now);
        let last = self.aims.iter().rposition(|a| a.from == Whence::Day);
        // (yesterday's list is not kept, and the day before yesterday's even less)
        let mut i = 0;
        self.aims.retain(|a| { i += 1; !(a.from == Whence::Day && !a.open() && Some(i - 1) != last) });
    }
    /// What has been put off comes to mind again after a few days, the most wanted of it first, as long as there is room beside what they are after already.
    fn comes_to_mind(&mut self, now: f64) {
        while self.aims.iter().filter(|a| a.open() && a.from != Whence::Day).count() + 2 < OPEN {
            let Some(k) = self.aims.iter().filter(|a| a.state == State::Resting && now - a.seen > 2.5 * DAY).max_by(|a, b| a.weight.total_cmp(&b.weight).then(b.id.cmp(&a.id))).map(|a| a.id) else { break };
            if let Some(a) = self.aim_mut(k) {
                (a.state, a.anew, a.asked) = (State::Open, 0, 0);
                a.note(now, "it has come to mind again");
            }
        }
    }
    /// The world has been put back to an earlier hour.
    pub fn rewind(&mut self, to: f64) {
        self.aims.retain(|a| a.since <= to + 0.5);
        for a in &mut self.aims {
            a.log.retain(|l| l.0 <= to + 0.5);
            a.seen = a.seen.min(to);
            for s in &mut a.steps {
                // (what was on its way then may not be now: it is simply set about again)
                if matches!(s.stand, Stand::Going | Stand::There) {
                    s.stand = Stand::Todo;
                }
                s.since = s.since.min(to);
            }
        }
        self.promises.retain(|p| p.made <= to + 0.5);
        self.threads.retain(|t| t.since <= to + 0.5);
        self.threads.iter_mut().for_each(|t| t.seen = t.seen.min(to));
    }
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        for a in &mut self.aims {
            match &mut a.from { Whence::Asked(w) | Whence::Word(w) => re(w), _ => {} }
            a.steps.iter_mut().for_each(|s| re(&mut s.who));
        }
        for p in &mut self.promises {
            re(&mut p.by);
            re(&mut p.to);
        }
        for t in &mut self.threads {
            re(&mut t.taker);
            if let Out::Letter(w) = &mut t.out {
                re(w);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_wish_twice_is_one_wish() {
        let mut w = Wants::default();
        let a = w.want("Get the roof mended before the rains", "it drips on the bed", 0.4, Whence::Own, 10.0);
        let b = w.want("get the roof mended before the rains.", "", 0.7, Whence::Own, 20.0);
        assert_eq!(a, b);
        assert_eq!((w.aims.len(), w.aim(a).map(|a| a.weight)), (1, Some(0.7)));
        let c = w.want("Learn to play the fiddle", "", 0.2, Whence::Own, 20.0);
        assert_ne!(a, c);
        assert_eq!(w.meant("the roof"), Some(a));
        assert_eq!(w.meant(&format!("#{c}")), Some(c));
        assert_eq!(w.meant("the moon"), None);
        // not everything at once
        for i in 0..12 {
            w.want(&format!("Wish number {i} about {}", ["bread", "ships", "gold", "rain", "books", "horses", "salt", "bells", "glass", "honey", "stone", "wool"][i]), "", 0.3, Whence::Own, 30.0 + i as f64);
        }
        assert!(w.open().len() <= OPEN && w.aim(a).is_some_and(|a| a.open()));
        // and what was put off for that comes to mind again, when there is room, and not before
        let rest: Vec<u32> = w.aims.iter().filter(|a| a.state == State::Resting).map(|a| a.id).collect();
        assert!(!rest.is_empty());
        for a in w.aims.iter_mut().filter(|a| a.open()).skip(1) { a.state = State::Done; }
        w.midnight(DAY);
        assert!(w.aims.iter().filter(|a| a.open()).count() == 1, "it was put off only yesterday");
        w.midnight(4.0 * DAY);
        assert!(w.aims.iter().any(|a| a.open() && rest.contains(&a.id)) && w.open().len() <= OPEN, "{:?}", w.aims);
    }

    #[test]
    fn steps_come_one_after_another() {
        let mut w = Wants::default();
        let id = w.want("Sell the cart", "", 0.5, Whence::Own, 0.0);
        w.aim_mut(id).expect("there").steps = vec![Step::plain("Ask Harl"), Step { hour: 18.0, ..Step::plain("Bring it round") }];
        let a = w.aim_mut(id).expect("there");
        assert_eq!(a.at(), Some(0));
        a.steps[0].stand = Stand::Done;
        assert_eq!(a.at(), Some(1));
        assert!((a.along() - 0.5).abs() < 1e-6);
        let s = &a.steps[1];
        assert!(!s.due(12.0 * HOUR) && s.due(17.7 * HOUR) && s.due(19.0 * HOUR) && !s.due(22.0 * HOUR));
        let came = w.close(id, State::Done, "sold for forty", 50.0).expect("it was open");
        assert!(came.steps[1].stand == Stand::Skipped && w.close(id, State::Done, "", 60.0).is_none());
    }

    #[test]
    fn a_day_ends_and_the_world_goes_back() {
        let mut w = Wants::default();
        let d = w.want("Today", "", 0.4, Whence::Day, 9.0 * HOUR);
        w.promise(5, 6, "to bring the ladder back", 2.0 * DAY, 10.0 * HOUR);
        w.promise(5, 6, "to bring the ladder back", 3.0 * DAY, 11.0 * HOUR);
        assert_eq!(w.owed().count(), 1);
        w.resolves.push(Resolve { goal: Goal::Drinkup, much: -1.0, till: DAY, why: String::new() });
        w.midnight(DAY + 5.0 * HOUR);
        assert!(w.aim(d).is_none_or(|a| a.state == State::Dropped) && w.resolves.is_empty());
        w.want("Something later", "", 0.4, Whence::Own, 5.0 * DAY);
        w.rewind(DAY);
        assert!(w.aims.iter().all(|a| a.since <= DAY) && w.promises.len() == 1);
        w.rename(|i| if *i == 6 { *i = 1 });
        assert_eq!(w.promises[0].to, 1);
    }
}
