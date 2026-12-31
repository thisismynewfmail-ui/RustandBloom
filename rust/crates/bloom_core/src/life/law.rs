//! Wrongdoing, and the long way round it takes to reach anybody who can do something.
//!
//! A deed is known to whoever did it, whoever it was done to and whoever saw. Nobody else.
//! For the watch to come, somebody has to decide that it is worth the bother and the risk,
//! and then tell them: to their face, over a handset, or by ringing a bell the whole town
//! can hear. One of the watch knows what they have seen, what they have been told, and what
//! was in the book when they last read it. They come from wherever they were, on foot.

use super::item::HANDSET;
use super::mind::{Errand, Goal};
use super::person::*;
use super::recall::About;
use super::society::{serves, News, Society};
use crate::civ::arch::{ARCHES, CATHEDRAL, PAGODA, TEMPLE};
use crate::time::{DAY, HOUR};
use serde::{Deserialize, Serialize};

type Place = (u16, u16);

/// Something seen that somebody ought to be told about, in the head of whoever is going to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Word {
    pub m: Memory,
    /// where it happened
    pub at: [f32; 3],
    /// not a matter for the watch but for everybody: make for a bell
    #[serde(default)]
    pub ring: bool,
    /// how often they have looked for somebody to tell and found nobody
    #[serde(default)]
    pub tried: u8,
}

/// A line in the watch's book.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Charge {
    pub who: Id,
    pub act: Deed,
    pub to: Id,
    pub when: f64,
    pub at: [f32; 3],
    /// who came and said so
    pub by: Id,
    pub filed: f64,
    pub price: f32,
    #[serde(default)]
    pub done: bool,
}

/// What a deed costs whoever did it, in coins, once the watch believes it. How badly it was
/// felt decides the smaller ones: a loaf is not a cash box.
pub fn price(m: &Memory) -> f32 {
    m.sure
        * match m.act {
            Deed::Killed => 40.0,
            Deed::Seized | Deed::Snatched => 30.0,
            Deed::Unmasked => 24.0,
            Deed::Shot => 22.0,
            Deed::Robbed => 18.0,
            Deed::Wrecked => 9.0,
            Deed::Broke => 30.0 * m.feel.abs(),
            Deed::Menaced => 7.0,
            Deed::Stole => 30.0 * m.feel.abs(),
            Deed::Hit | Deed::Shocked => 10.0,
            Deed::Trespass => 5.0,
            Deed::Cheated => 4.0,
            Deed::Posed => 9.0,
            Deed::Unlimbed => 16.0 * m.feel.abs(),
            Deed::Crowded => 9.0 * m.feel.abs(),
            _ => 0.0,
        }
}
/// Below this they say "move along" and leave it there.
pub const MINOR: f32 = 5.0;

/// Buildings with a bell in them that anybody may ring.
pub fn has_bell(a: u16) -> bool {
    matches!(crate::civ::arch::kin(a), CATHEDRAL | TEMPLE | PAGODA) || ARCHES[a as usize].feat.split(',').any(|f| f == "bell")
}

impl Society {
    fn law_in(&self, town: u16) -> impl Iterator<Item = Id> + '_ {
        self.towns[town as usize].folk.iter().copied().filter(|i| self.p(*i).role.law() && self.p(*i).alive())
    }

    /// Would they go to the trouble, and take the risk? Above nought they would.
    pub fn duty(&self, id: Id, m: &Memory, others: usize) -> f32 {
        let q = self.p(id);
        let cost = self.costs(id, m);
        if cost <= 0.0 || m.by == id || !q.alive() || self.p(m.by).role.law() && m.by != 0 {
            return -1.0;
        }
        let zero = Tie::new(0, 0.0);
        let v = if m.to == id { Tie { like: 1.0, ..zero } } else { q.tie(m.to).copied().unwrap_or(zero) };
        let c = if m.by == 0 { zero } else { q.tie(m.by).copied().unwrap_or(zero) };
        let kin = |t: &Tie| matches!(t.kin, Kin::Parent | Kin::Child | Kin::Sibling | Kin::Spouse | Kin::Sweetheart) as u8 as f32;
        let t = q.pheno.as_ref().map(|p| p.temper.clone());
        let (consc, empathy, neuro) = t.as_ref().map_or((0.0, 0.0, 0.0), |t| (t.consc, t.empathy, t.neuro));
        let has = |s: &str| q.has_tag(s) as u8 as f32;
        // how much it matters
        (cost / 40.0).min(1.0) * 1.1 + v.like.max(0.0) * 0.45 + v.love * 0.3 + kin(&v) * 0.5
            // what sort of person they are
            + 0.12 * consc + 0.12 * empathy + 0.15 * has("honest") + 0.10 * has("gossip") + 0.14 * has("brave") + 0.08 * has("disciplined") - 0.25 * has("sly") - 0.10 * has("careless")
            // who would be made an enemy of, and who would be given away
            - c.like * 0.35 - c.love * 0.6 - kin(&c) * 0.7 - (c.fear * 0.5 + 0.10) * (1.0 + 0.5 * neuro).max(0.2)
            // somebody else will have gone; and one's own affairs do not bear looking into
            - 0.05 * others.min(6) as f32 - (q.wanted > 0.0) as u8 as f32 * 0.5
            // the bother
            - 0.26
            // and there are those in whom something is screwed down that will not have them speak of whoever has their papers (`whose`)
            - self.holds_its_tongue(id, m.by)
    }

    /// Something was done that ought not to have been. The one it was done to knows it, and
    /// so does whoever saw; each makes up their own mind what to do about it. `feel` is how
    /// bad it was. Says how many know.
    pub fn wrong(&mut self, act: Deed, by: Id, to: Id, feel: f32, at: [f32; 3], seen: &[Id]) -> usize {
        let now = self.clock.t;
        let place = self.p(if to != 0 { to } else { by }).town;
        // with what: whoever it was done to has only just found out, and whoever did it knows
        let with = [to, by].into_iter().filter(|i| *i != 0).flat_map(|i| self.p(i).memory.iter().rev()).find(|m| m.by == by && m.to == to && now - m.when < 1.5 && !m.note.is_empty());
        let m = Memory { when: now, act, by, to, place, feel, sure: 1.0, from: 0, note: with.map_or(String::new(), |m| m.note.clone()) };
        let mut know: Vec<Id> = seen.iter().copied().filter(|w| *w != by && *w != to && *w > 1 && self.p(*w).alive()).collect();
        // (people have a face each. Those who were made have one to a model, and whoever does not know them may name another of them: `whose`)
        let same = self.alike(by);
        for w in &know {
            let m = self.as_seen_by(*w, &m, &same);
            self.hear(*w, &m, by);
            if m.by != by {
                self.was_elsewhere(m.by, at);
            }
        }
        if to > 1 && self.p(to).alive() && self.p(to).body.conscious() {
            self.p_mut(to).remember(m.clone());
            know.push(to);
        }
        let n = know.len();
        // (and who goes to the watch about one of them is thrown for with their dice)
        self.other_dice(by);
        for w in know {
            let m = self.as_seen_by(w, &m, &same);
            self.take_up(w, &m, at, n);
        }
        self.other_dice(by);
        if !same.is_empty() && self.knows_whose(to, by) {
            self.held_against_its_people(by, to, feel);
        }
        n
    }
    /// Having seen or heard of it, do they mean to do anything? Then it is on their mind
    /// until it is done or has stopped mattering.
    pub fn take_up(&mut self, id: Id, m: &Memory, at: [f32; 3], others: usize) {
        if self.p(id).role.law() || self.p(id).role == Role::Stock || self.p(id).word.as_ref().is_some_and(|w| w.ring || self.costs(id, &w.m) >= self.costs(id, m)) {
            return;
        }
        let whim = self.rng.gauss() * 0.14;
        // somebody small does not walk up to a guard: they fetch a grown-up
        if self.duty(id, m, others) + whim > 0.0 {
            self.p_mut(id).word = Some(Word { m: m.clone(), at, ring: false, tried: 0 });
        }
    }
    /// There is something out there and everybody ought to know.
    pub fn cry_danger(&mut self, id: Id, m: &Memory, at: [f32; 3]) {
        if self.p(id).word.as_ref().is_none_or(|w| !w.ring) && self.p(id).role != Role::Stock {
            self.p_mut(id).word = Some(Word { m: m.clone(), at, ring: true, tried: 0 });
        }
    }

    /// How sure somebody small is of the grown-up they would run to.
    fn guardian(&self, id: Id) -> Option<Id> {
        let q = self.p(id);
        let fit = |i: Id| i > 1 && self.p(i).alive() && self.p(i).adult(&self.clock) && self.p(i).town == q.town;
        [q.mother, q.father].into_iter().find(|i| fit(*i)).or_else(|| q.ties.iter().filter(|t| t.trust > 0.1 && fit(t.who)).max_by(|a, b| a.trust.total_cmp(&b.trust)).map(|t| t.who))
    }

    /// Where they would go with it: to whichever of the watch they last saw, or know; to the
    /// watch house, if they know where that is; to the nearest bell. Not where the watch
    /// *is*: where they believe they will find it.
    pub fn find_help(&self, id: Id) -> Option<(Option<Place>, [f32; 3], Id)> {
        let q = self.p(id);
        let w = q.word.as_ref()?;
        let now = self.clock.t;
        let far = |at: [f32; 3]| (at[0] - q.at[0]).hypot(at[2] - q.at[2]);
        let place = |ok: &dyn Fn(u16) -> bool| q.haunts.iter().filter(|h| h.what == About::Place && h.firm(now) > 0.08).filter_map(|h| h.lot.map(|l| (h, l))).filter(|(_, l)| l.0 == q.town && ok(self.arch(*l))).map(|(h, l)| (far(h.at) - h.worth * 20.0, l)).min_by(|a, b| a.0.total_cmp(&b.0));
        if w.ring {
            return place(&has_bell).map(|(_, l)| (Some(l), self.entry(l), 0));
        }
        if q.age(&self.clock) < 11.0 {
            let g = self.guardian(id)?;
            return self.would_look(id, g).map(|(l, at)| (l, at, g));
        }
        let skip = w.tried as usize;
        // seen in the last quarter of an hour, and not far off
        let seen = q.haunts.iter().filter_map(|h| if let About::Soul(g) = h.what { Some((h, g)) } else { None }).filter(|(h, g)| self.p(*g).role.law() && now - h.when < 0.3 * HOUR && far(h.at) < 90.0).min_by(|a, b| far(a.0.at).total_cmp(&far(b.0.at)));
        if let Some((h, g)) = seen.filter(|_| skip == 0) {
            return Some((h.lot, h.at, g));
        }
        // a friend or a cousin in the watch
        let friend = q.ties.iter().filter(|t| t.like > 0.2 && t.who > 1 && self.p(t.who).role.law() && self.p(t.who).alive()).max_by(|a, b| a.like.total_cmp(&b.like)).map(|t| t.who);
        if let Some((l, at)) = friend.filter(|_| skip == 1).and_then(|g| self.would_look(id, g)) {
            return Some((l, at, friend.unwrap_or(0)));
        }
        place(&|a| serves(a).contains(&Goal::Guard)).map(|(_, l)| (Some(l), self.entry(l), 0))
    }

    /// Whichever of the watch would answer: somebody at a desk, or anybody carrying a handset
    /// who is not asleep.
    pub fn who_answers(&self, town: u16) -> Option<Id> {
        let now = self.clock.t;
        let at_desk = |i: Id| {
            let e = self.errands[i as usize].as_ref();
            e.is_some_and(|e| e.arrive <= now && matches!(e.goal, Goal::Guard | Goal::Work) && e.lot.is_some_and(|l| self.p(i).post.is_some_and(|p| (p.town, p.lot) == l)))
        };
        let up = |i: &Id| self.p(*i).body.conscious() && !self.errands[*i as usize].as_ref().is_some_and(|e| e.goal == Goal::Sleep && e.arrive <= now);
        self.law_in(town).filter(up).find(|i| at_desk(*i)).or_else(|| self.law_in(town).filter(up).find(|i| self.p(*i).bag.count(HANDSET) > 0))
    }

    /// Somebody of the watch is told, by whoever saw it or had it from somebody who did.
    /// They remember it as told, and it goes in the book when they are next at a desk, or
    /// at once if they carry something to say it into.
    pub fn tell_watch(&mut self, from: Id, guard: Id, w: &Word) {
        let trust = self.p(guard).tie(from).map_or(0.5, |t| 0.5 + 0.4 * t.trust);
        // (and as far as they go by the word of one of those who were made, if it is one: `whose`)
        let heard = Memory { sure: w.m.sure * (0.72 + 0.28 * trust) * self.word_of(guard, from), from, ..w.m.clone() };
        self.hear(guard, &heard, from);
        let now = self.clock.t;
        self.p_mut(from).remember(Memory { when: now, act: Deed::Told, by: from, to: w.m.by, place: w.m.place, feel: -0.05, sure: 1.0, from: 0, note: String::new() });
        self.p_mut(from).word = None;
        if self.p(guard).bag.count(HANDSET) > 0 && (heard.sure > 0.3 || !self.p(from).made()) {
            self.enter(guard, &heard, w.at, from);
        }
    }

    /// Write it in the book of the town the guard answers to.
    fn enter(&mut self, guard: Id, m: &Memory, at: [f32; 3], by: Id) {
        let cost = self.costs(guard, m);
        let town = self.p(guard).town as usize;
        if cost <= 0.0 || m.by == 0 || m.when <= self.p(m.by).squared || self.towns[town].book.iter().any(|c| c.who == m.by && c.act == m.act && c.to == m.to && (c.when - m.when).abs() < 90.0) {
            return;
        }
        let now = self.clock.t;
        self.towns[town].book.push(Charge { who: m.by, act: m.act, to: m.to, when: m.when, at, by, filed: now, price: cost, done: false });
        if cost > 15.0 {
            let text = format!("{} is wanted by the watch: {}", self.name(m.by), self.tell(m));
            let n = News { t: now, town: town as u16, act: m.act, by: m.by, to: m.to, text };
            self.towns[town].news.push(n.clone());
            self.notable.push(n);
        }
        self.reprice(m.by);
    }

    /// One of the watch back at their desk: what they know goes in the book, and what is in
    /// the book is now known to them.
    pub fn brief(&mut self, guard: Id) {
        let v: Vec<Memory> = self.p(guard).memory.iter().filter(|m| self.costs(guard, m) > 0.0 && m.by != 0 && m.sure > 0.3 && !self.p(m.by).role.law()).cloned().collect();
        let at = self.p(guard).at;
        for m in v {
            let from = if m.from != 0 { m.from } else { guard };
            self.enter(guard, &m, at, from);
        }
        self.p_mut(guard).read = self.clock.t;
    }

    /// The price on somebody's head is whatever the books add up to.
    pub fn reprice(&mut self, who: Id) {
        self.p_mut(who).wanted = 0.0;
        let n: f32 = self.towns.iter().flat_map(|t| &t.book).filter(|c| c.who == who && !c.done).map(|c| c.price).sum();
        self.p_mut(who).wanted = n;
    }

    /// What one of the watch has against somebody, in coins: only what they themselves have
    /// seen, been told or read.
    pub fn holds_against(&self, guard: Id, who: Id) -> f32 {
        let (g, w) = (self.p(guard), self.p(who));
        let book = &self.towns[g.town as usize].book;
        let read: f32 = book.iter().filter(|c| c.who == who && !c.done && (c.filed <= g.read || g.memory.iter().any(|m| m.by == who && m.act == c.act && (m.when - c.when).abs() < 90.0))).map(|c| c.price).sum();
        let own: f32 = g.memory.iter().filter(|m| m.by == who && m.when > w.squared && m.sure > 0.3 && !book.iter().any(|c| c.who == who && c.act == m.act && (m.when - c.when).abs() < 90.0)).map(|m| self.costs(guard, m)).sum();
        read + own
    }

    /// Paid for, one way or another.
    pub fn settle_up(&mut self, who: Id) {
        for c in self.towns.iter_mut().flat_map(|t| &mut t.book).filter(|c| c.who == who) {
            c.done = true;
        }
        let now = self.clock.t;
        let p = self.p_mut(who);
        p.squared = now;
        p.wanted = 0.0;
    }

    /// Ask one of the watch to come. They set out from wherever they are; what they were
    /// doing is left undone.
    pub fn call_out(&mut self, guard: Id, at: [f32; 3], why: String) {
        let now = self.clock.t;
        if !self.live.contains(&guard) {
            self.finish(guard);
        }
        if !self.p(guard).alive() {
            return;
        }
        self.drop_errand(guard);
        let from = self.p(guard).at;
        let arrive = now + self.journey(guard, from, at, Goal::Guard, true);
        self.set(guard, Errand { goal: Goal::Guard, lot: None, spot: u16::MAX, with: 0, set_out: now, arrive, until: arrive + 25.0, from, to: at, why, task: 0, haste: true });
    }
    /// How many of those who heard would go: one for a purse, more for a body.
    pub fn party(&self, w: &Word) -> usize {
        1 + (price(&w.m) > 18.0) as usize + (price(&w.m) > 30.0) as usize
    }
    /// The guard has been told; who goes? Those who are with them, and whoever else can be
    /// reached by voice or handset.
    pub fn answer_call(&mut self, guard: Id, w: &Word) -> Vec<Id> {
        let now = self.clock.t;
        let lot = self.errands[guard as usize].as_ref().filter(|e| e.arrive <= now).and_then(|e| e.lot);
        let town = self.p(guard).town;
        let phone = self.p(guard).bag.count(HANDSET) > 0;
        let mut v = vec![guard];
        let more: Vec<Id> = self.law_in(town).filter(|i| *i != guard && self.p(*i).body.conscious()).filter(|i| {
            let e = self.errands[*i as usize].as_ref();
            let awake = !e.is_some_and(|e| e.goal == Goal::Sleep && e.arrive <= now);
            awake && (lot.is_some() && e.is_some_and(|e| e.lot == lot && e.arrive <= now) || phone && self.p(*i).bag.count(HANDSET) > 0)
        }).collect();
        for i in more {
            if v.len() >= self.party(w) {
                break;
            }
            self.hear(i, &Memory { from: guard, sure: w.m.sure * 0.9, ..w.m.clone() }, guard);
            v.push(i);
        }
        let why = format!("called out: {}", self.tell(&w.m));
        for i in &v {
            self.call_out(*i, w.at, why.clone());
        }
        v
    }

    /// Somebody has gone to where they thought the watch would be. Out of sight, this is how
    /// it goes when they get there.
    pub(super) fn report_in(&mut self, id: Id, e: &Errand) {
        let Some(mut w) = self.p_mut(id).word.take() else { return };
        let town = self.p(id).town;
        if w.ring {
            if e.lot.is_some_and(|l| has_bell(self.arch(l))) {
                self.toll(town, id);
            }
            return;
        }
        let near = |s: &Society, i: Id| { let a = s.whereabouts(i); (a[0] - e.to[0]).hypot(a[2] - e.to[2]) < 14.0 };
        let small = self.p(id).age(&self.clock) < 11.0;
        let who = if small { self.guardian(id).filter(|g| near(self, *g)) } else { self.law_in(town).find(|g| near(self, *g) && self.p(*g).body.conscious()) };
        match who {
            Some(g) if small => {
                // it is the grown-up's worry now
                let m = Memory { from: id, sure: w.m.sure * 0.8, ..w.m.clone() };
                self.hear(g, &m, id);
                self.take_up(g, &m, w.at, 0);
            }
            Some(g) => {
                self.tell_watch(id, g, &w);
                self.answer_call(g, &w);
            }
            None => {
                w.tried += 1;
                if w.tried < 4 {
                    self.p_mut(id).word = Some(w);
                }
            }
        }
    }

    /// The bell. Everybody in the town hears it, and nobody has to be told what it means.
    pub fn toll(&mut self, town: u16, by: Id) {
        self.towns[town as usize].alarm = 1.0;
        for i in self.towns[town as usize].folk.clone() {
            let q = self.p_mut(i);
            q.need.safety = (q.need.safety - 0.35).max(0.0);
            // whoever was running to ring it need not
            if q.word.as_ref().is_some_and(|w| w.ring) {
                q.word = None;
            }
        }
        self.tolled.push((town, by));
    }

    /// Overnight: books are tidied, small matters are let lie, and nobody runs to the watch
    /// about last month.
    pub(super) fn overnight_law(&mut self, town: usize) {
        let now = self.clock.t;
        let who: Vec<Id> = self.towns[town].book.iter().filter(|c| !c.done).map(|c| c.who).collect();
        self.towns[town].book.retain_mut(|c| {
            c.price -= 0.8;
            c.price > 0.5 && !(c.done && now - c.filed > 8.0 * DAY) && now - c.when < 90.0 * DAY
        });
        for i in who {
            self.reprice(i);
        }
        for i in self.towns[town].folk.clone() {
            if self.p(i).word.as_ref().is_some_and(|w| now - w.m.when > 2.0 * DAY) {
                self.p_mut(i).word = None;
            }
        }
    }

    /// What somebody says when they have found whoever they were looking for.
    pub fn report_line(&self, id: Id, w: &Word) -> String {
        let l = self.land.lot_at(w.at[0] as i32, w.at[2] as i32).and_then(|l| self.lots.get(&l)).map(|f| f.name.clone()).filter(|n| !n.is_empty());
        let at = l.map_or(String::new(), |n| if n.starts_with(char::is_lowercase) { format!(" At the {n}.") } else { format!(" At {n}.") });
        let hot = price(&w.m) > 15.0 || self.p(id).mood.fear > 0.4;
        let me = w.m.to == id;
        let who = |i: Id| if i == 0 { "Somebody".to_string() } else if self.p(id).tie(i).is_some_and(|t| t.known > 0.05) { self.p(i).name() } else if i == PLAYER { "A stranger".into() } else { format!("A {}", self.p(i).role.title()) };
        let to = if me { "me".to_string() } else if w.m.to == 0 { "somebody".into() } else { self.p(w.m.to).name() };
        // with one of those cattle prods, if that is what they would call it
        let with = super::say::with_kind(self, id, &w.m.note).and_then(|k| super::say::did(&w.m, &who(w.m.by), &to, &k));
        let what = format!("{}.{}", with.unwrap_or_else(|| format!("{} {} {to}", who(w.m.by), w.m.act.verb())), if me { super::after::numb(self.p(id)).map_or(String::new(), |l| format!(" I can't feel my {l}.")) } else { String::new() });
        if hot { format!("Come quickly! {what}{at}") } else { format!("I want to report something. {what}{at}") }
    }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;

    fn stage() -> (Society, u16, Vec<Id>, Vec<Id>) {
        let mut s = world(5);
        s.advance(s.clock.t + 5.0 * HOUR);
        let town = (0..s.towns.len() as u16).max_by_key(|t| s.towns[*t as usize].folk.len()).expect("a town");
        let c = s.clock;
        let folk: Vec<Id> = s.towns[town as usize].folk.iter().copied().filter(|i| !s.p(*i).made() && s.p(*i).adult(&c) && !s.p(*i).role.law() && s.p(*i).role != Role::Stock).collect();
        let law: Vec<Id> = s.towns[town as usize].folk.iter().copied().filter(|i| s.p(*i).role.law()).collect();
        (s, town, folk, law)
    }

    #[test]
    fn what_nobody_saw_nobody_knows() {
        let (mut s, _, folk, law) = stage();
        let (thief, owner) = (folk[0], folk[1]);
        assert_eq!(s.wrong(Deed::Killed, thief, 0, -1.0, [0.0; 3], &[]), 0);
        assert!(law.iter().all(|g| s.holds_against(*g, thief) == 0.0) && s.p(thief).wanted == 0.0);
        // seen by one person, it is known to that person
        s.wrong(Deed::Killed, thief, 0, -1.0, [0.0; 3], &[folk[2]]);
        assert!(law.iter().all(|g| s.holds_against(*g, thief) == 0.0) && s.p(thief).wanted == 0.0);
        assert!(s.p(folk[2]).memory.iter().any(|m| m.act == Deed::Killed && m.by == thief));
        assert!(!s.p(owner).memory.iter().any(|m| m.act == Deed::Killed && m.by == thief));
    }

    #[test]
    fn word_goes_from_mouth_to_mouth() {
        let (mut s, town, folk, law) = stage();
        let (thief, seen) = (folk[0], folk[2]);
        let g = law[0];
        let m = Memory { when: s.clock.t, act: Deed::Killed, by: thief, to: 0, place: town, feel: -1.0, sure: 1.0, from: 0, note: String::new() };
        let w = Word { m, at: s.p(folk[1]).at, ring: false, tried: 0 };
        s.p_mut(g).bag.take(HANDSET, 9);
        s.p_mut(seen).word = Some(w.clone());
        s.tell_watch(seen, g, &w);
        assert!(s.holds_against(g, thief) > MINOR && s.p(seen).word.is_none());
        // the guard knows; the others do not until it has been written down and read
        let other = law.iter().copied().find(|o| *o != g).expect("another guard");
        assert_eq!((s.holds_against(other, thief), s.p(thief).wanted), (0.0, 0.0));
        s.brief(g);
        assert!(s.p(thief).wanted > 20.0 && s.holds_against(other, thief) == 0.0);
        s.brief(other);
        assert!(s.holds_against(other, thief) > MINOR);
        s.settle_up(thief);
        assert!(law.iter().all(|g| s.holds_against(*g, thief) == 0.0) && s.p(thief).wanted == 0.0);
    }

    /// Left to themselves, somebody who saw a killing finds one of the watch and tells them,
    /// and they set out.
    #[test]
    fn somebody_goes_for_the_watch() {
        let (mut s, _, folk, law) = stage();
        let (mut told, mut went) = (0, 0);
        for k in 0..12 {
            let (by, to, w) = (folk[k * 5], folk[k * 5 + 1], folk[k * 5 + 2]);
            let at = s.whereabouts(to);
            s.p_mut(w).word = None;
            s.wrong(Deed::Killed, by, 0, -1.0, at, &[w]);
            if s.p(w).word.is_none() {
                continue;
            }
            // (nothing else that will not wait)
            s.p_mut(w).need = Needs { food: 0.9, water: 0.9, sleep: 0.9, relief: 0.9, ..Default::default() };
            s.finish(w);
            s.next(w);
            // (one in a dozen has no idea where the watch is to be found, and goes about their business)
            went += (s.errands[w as usize].as_ref().map(|e| e.goal) == Some(Goal::Report)) as u32;
            s.advance(s.clock.t + 3.0 * HOUR);
            told += law.iter().any(|g| s.holds_against(*g, by) > MINOR) as u32;
        }
        assert!(went >= 9, "only {went} of a dozen went to look for the watch");
        assert!(told >= 4, "only {told} of a dozen ever reached the watch");
    }

    #[test]
    fn nobody_informs_on_those_they_love() {
        let (mut s, town, folk, _) = stage();
        let (by, w) = (folk[0], folk[1]);
        let now = s.clock.t;
        let m = Memory { when: now, act: Deed::Stole, by, to: folk[3], place: town, feel: -0.45, sure: 1.0, from: 0, note: String::new() };
        s.p_mut(w).ties.clear();
        let cold = s.duty(w, &m, 0);
        let t = s.p_mut(w).tie_mut(by, now);
        (t.like, t.love, t.kin) = (0.9, 0.8, Kin::Spouse);
        assert!(s.duty(w, &m, 0) < cold - 1.0 && s.duty(w, &m, 0) < 0.0);
    }
}
