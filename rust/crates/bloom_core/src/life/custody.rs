//! One of those who were made is with the watch: whom that costs, who comes for it, and what becomes of it if nobody does.
//!
//! What one of them does to somebody it has done itself. But it has no purse, and nobody fines a kettle for boiling over: the watch asks
//! whose it is. Whoever has the papers is sent word, and pays, or comes for it, or thinks about what it would cost to have another
//! ([`Society::wants_it_back`]). Meanwhile it sits in the cell, and there is somewhere where it ought to be. For the worst of it there is the
//! switch, and after some days the yard; and all that there is between the yard and a door that opens is somebody who stands before the
//! desk and says that they know it. If they are believed it comes home, with something at the back of its head screwed down as far as it
//! goes. One that is its own has nobody to send for, and answers for itself as anybody does (`Stage::take_in`).
//!
//! And it may not have been that one at all. All of one model have one face (`whose::alike`), and people name the one that comes to mind.
//! Whoever was with that one at the time can say so, if they think that it is worth the bother ([`Society::stood_up_for`]).

use super::berth::{soul_of, Bear};
use super::clockwork::regard;
use super::estate::Place;
use super::fight::FINE;
use super::item::{Skill, HANDSET};
use super::law::MINOR;
use super::live::*;
use super::mind::{Errand, Goal};
use super::person::{Id, *};
use super::society::{serves, Society};
use super::stage::*;
use super::talk::{cap, Ask, Choice, Parley};
use super::tidings::Tone;
use super::trade::civic;
use super::whose::Whose;
use crate::anim::clip::Act;
use crate::civ::arch::RECYCLER;
use crate::droid::Berth;
use crate::rng::{hash, Rng};
use crate::time::{DAY, HOUR};
use serde::{Deserialize, Serialize};

/// What is bad enough for the switch, in coins before the law.
const GRAVE: f32 = 20.0;
/// How long they keep one like that, before it goes to the yard, days.
const KEPT: f64 = 3.0;

/// One of them that the watch has in a cell.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Custody {
    pub who: Id,
    /// in which house, and where in it; and which of the watch it was that brought it in
    pub lot: Place,
    pub at: [f32; 3],
    pub by: Id,
    /// the worst of what it has done, and to whom
    pub act: Deed,
    pub to: Id,
    pub since: f64,
    /// what whoever has the papers is to pay, coins; and until when anybody waits for them
    pub due: f32,
    pub till: f64,
    /// it has been bad enough for the switch
    #[serde(default)]
    pub grave: bool,
    /// whoever has the papers has been sent word
    #[serde(default)]
    pub told: bool,
    /// how often somebody has spoken for it, and has not been believed
    #[serde(default)]
    pub tried: u8,
}

/// Something that one of the watch has against somebody.
#[derive(Clone, Copy, Debug)]
struct Against {
    act: Deed,
    to: Id,
    when: f64,
    cost: f32,
}

impl Custody {
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        [&mut self.who, &mut self.by, &mut self.to].into_iter().for_each(re);
    }
}

impl Society {
    /// Is that one with the watch, and what for?
    pub fn with_the_watch(&self, id: Id) -> Option<&Custody> {
        self.custody.iter().find(|c| c.who == id)
    }
    /// The same in a few words, for whoever asks what it is doing. (It is told so itself in the same words, by whatever speaks for it.)
    pub(super) fn what_it_sits_for(&self, id: Id) -> Option<String> {
        let c = self.with_the_watch(id)?;
        let over = if c.to == 0 { String::new() } else { format!(", over what happened to {}", self.p(c.to).name()) };
        let on = self.p(id).droid.as_ref().is_some_and(|d| d.on);
        Some(format!("{} at {}{over}", if on { "in the cell" } else { "switched off, in the cell" }, self.house_of(c.lot)))
    }
    /// Where a town puts whoever it has by the arm: in a cell, if somebody has drawn one; or wherever the watch hangs up its coats.
    pub(super) fn cell_in(&self, town: u16) -> Option<(Place, [f32; 3])> {
        let t = self.land.towns.get(town as usize)?;
        let v = || (0..t.lots.len() as u16).map(|l| (town, l)).filter(|l| self.land.stands(*l));
        let cell = v().find_map(|l| t.lots[l.1 as usize].spots.iter().find(|s| matches!(s.room, "cell" | "cells")).map(|s| (l, s.at)));
        cell.or_else(|| v().find(|l| serves(self.arch(*l)).contains(&Goal::Guard)).map(|l| (l, self.entry(l))))
    }
    /// The worst of what that one of the watch has against somebody: in the book, or in their own head.
    fn worst_of(&self, guard: Id, who: Id) -> Option<Against> {
        let (g, w) = (self.p(guard), self.p(who));
        let book = self.towns[g.town as usize].book.iter().filter(|c| c.who == who && !c.done).map(|c| Against { act: c.act, to: c.to, when: c.when, cost: c.price });
        let own = g.memory.iter().filter(|m| m.by == who && m.when > w.squared && m.sure > 0.3).map(|m| Against { act: m.act, to: m.to, when: m.when, cost: self.costs(guard, m) });
        book.chain(own).filter(|a| a.cost > 0.0).max_by(|a, b| a.cost.total_cmp(&b.cost))
    }
    /// Whoever keeps the desk there: who is asked, and listens, or does not.
    fn desk(&self, town: u16) -> Id {
        let law = |i: &Id| self.p(*i).alive() && self.p(*i).role.law() && !self.p(*i).made();
        let v = &self.towns[town as usize].folk;
        v.iter().copied().filter(law).find(|i| self.p(*i).role == Role::Captain).or_else(|| v.iter().copied().find(law)).unwrap_or(0)
    }

    // ------------------------------------------------------------- was it that one?

    /// Is there anybody who was with it when that was done, somewhere else, and would say so? And would that one of the watch take their word
    /// for it? Whoever they are, they were in the same room with it, and have not forgotten that (`Society::was_elsewhere`). `there`: only
    /// those can say so who are standing there; otherwise whoever knows it is asked by and by.
    pub(super) fn stood_up_for(&self, guard: Id, who: Id, there: Option<&[Id]>) -> Option<Id> {
        let a = self.worst_of(guard, who)?;
        let could = |i: Id| self.p(i).memory.iter().any(|m| m.act == Deed::Worked && m.by == who && m.to == i && (m.when - a.when).abs() < 45.0);
        let would = |i: Id| {
            let q = self.p(i);
            let t = q.nature();
            let like = q.tie(who).map_or(0.0, |t| t.like);
            q.alive() && 0.9 * like + 0.7 * (t.temper.consc - 0.35) + 0.2 * regard(self, i, Some(who)).0 > 0.0
        };
        let heard = |i: Id| if self.p(i).made() { self.word_of(guard, i) > 0.55 } else { self.p(guard).tie(i).is_none_or(|t| t.trust > -0.35) };
        let v: Vec<Id> = match there { Some(v) => v.to_vec(), None => self.p(who).ties.iter().map(|t| t.who).filter(|i| *i > PLAYER).collect() };
        v.into_iter().find(|i| *i != who && *i != guard && could(*i) && would(*i) && heard(*i))
    }
    /// Then it was another one. What there was against it is struck out, and it knows who said so.
    pub(super) fn it_was_another(&mut self, guard: Id, who: Id, says: Id) {
        let Some(a) = self.worst_of(guard, who) else { return };
        let (now, town) = (self.clock.t, self.p(guard).town as usize);
        for c in self.towns[town].book.iter_mut().filter(|c| c.who == who && c.act == a.act && (c.when - a.when).abs() < 90.0) {
            c.done = true;
        }
        self.p_mut(guard).memory.retain(|m| !(m.by == who && m.act == a.act && (m.when - a.when).abs() < 90.0));
        self.reprice(who);
        let place = self.p(who).town;
        let q = self.p_mut(who);
        q.remember(Memory { when: now, act: Deed::Saved, by: says, to: who, place, feel: 0.6, sure: 1.0, from: 0, note: String::new() });
        q.mood.fear *= 0.6;
        let t = q.tie_mut(says, now);
        (t.like, t.trust) = ((t.like + 0.30).min(1.0), (t.trust + 0.35).min(1.0));
    }

    // ------------------------------------------------------------- it is taken along

    /// One of the watch has it by the arm, and it is somebody's. It goes into the cell; what it has done is closed as far as the book goes, and
    /// open as far as whoever has the papers goes. For the worst of it a hand goes to the back of its neck as soon as it is inside.
    pub(super) fn takes_it_in(&mut self, guard: Id, who: Id) -> Option<Custody> {
        let Whose::Theirs(boss) = self.whose(who) else { return None };
        let now = self.clock.t;
        let town = self.p(guard).town;
        let a = self.worst_of(guard, who).unwrap_or(Against { act: Deed::Hit, to: 0, when: now, cost: 0.0 });
        let due = (self.p(who).wanted.max(self.holds_against(guard, who)) * FINE).round();
        let grave = a.cost >= GRAVE;
        let (lot, at) = self.cell_in(town).unwrap_or_else(|| (self.p(guard).post.map_or((town, 0), |p| (p.town, p.lot)), self.p(guard).at));
        self.settle_up(who);
        self.deed(Deed::Arrested, guard, who, town, None, String::new());
        let till = now + if grave { KEPT * DAY } else { ((6.0 + 1.5 * due) as f64).min(72.0) * HOUR };
        let c = Custody { who, lot, at, by: guard, act: a.act, to: a.to, since: now, due, till, grave, told: false, tried: 0 };
        self.custody.retain(|c| c.who != who);
        self.custody.push(c.clone());
        // (nobody walks behind anybody into a cell)
        self.p_mut(who).follows = 0;
        self.p_mut(who).mood.add("fear", 0.3);
        // whoever it was done to is told now whose it was, if they did not know that
        if a.to > PLAYER && self.p(a.to).alive() && !self.knows_whose(a.to, who) {
            self.held_against_its_people(who, a.to, a.act.weigh().0);
        }
        // word is sent. Where there are handsets it is there before anybody has sat down; and where there are none it may write itself
        if boss == PLAYER {
            self.tells_you(who);
        } else if boss > PLAYER && self.p(boss).alive() && self.p(boss).bag.count(HANDSET) > 0 && self.p(guard).bag.count(HANDSET) > 0 {
            self.hears_where_it_is(boss, who, guard);
        } else {
            self.minded.push_back(who);
        }
        Some(c)
    }
    /// The player has one of them who has not come home, and here is why.
    fn tells_you(&mut self, it: Id) {
        let Some(c) = self.custody.iter_mut().find(|c| c.who == it) else { return };
        c.told = true;
        let c = c.clone();
        let (name, [he, him, ..]) = (self.p(it).given.clone(), self.p(it).spoken_of());
        let to = if c.to == 0 { "somebody".to_string() } else { self.p(c.to).name() };
        let place = self.land.history.places[c.lot.0 as usize].name.clone();
        let more = if c.grave { format!("They have switched {him} off, and in {KEPT:.0} days {he} goes to the yard, unless somebody speaks for {him}.") } else { format!("They want {:.0} coins for it. Any of the watch will tell you where to put them.", c.due) };
        self.works.word.push((Tone::Warn, format!("The watch in {place} has {name}: {he} {} {to}. {more}", c.act.verb())));
    }
    /// Whoever has the papers is told where it is, and what it has done; and makes up their mind.
    pub(super) fn hears_where_it_is(&mut self, boss: Id, it: Id, from: Id) {
        let Some(c) = self.custody.iter_mut().find(|c| c.who == it) else { return };
        c.told = true;
        let c = c.clone();
        let now = self.clock.t;
        let (name, [he, him, ..]) = (self.p(it).given.clone(), self.p(it).spoken_of());
        let to = if c.to == 0 { "somebody".to_string() } else { self.p(c.to).name() };
        let back = self.wants_it_back(boss, it);
        let m = Memory { when: c.since, act: Deed::Arrested, by: c.by, to: it, place: c.lot.0, feel: -0.35, sure: 1.0, from, note: String::new() };
        let fond = self.p(boss).tie(it).map_or(0.0, |t| t.like);
        let q = self.p_mut(boss);
        q.remember(m);
        q.mood.add(if fond > 0.25 { "fear" } else { "anger" }, 0.3);
        q.mood.add("shame", 0.2);
        let t = q.tie_mut(it, now);
        (t.trust, t.like) = ((t.trust - 0.12 - 0.006 * c.due.min(60.0)).max(-1.0), (t.like - 0.04).max(-1.0));
        let line = format!("The watch has {name}. {} {} {to}. {}", cap(he), c.act.verb(), match (back, c.grave) { (true, true) => format!("They have put {him} out, and they mean to send {him} to the yard. I have to go and speak for {him}."), (true, false) => format!("It is {:.0} coins, and I am to come for {him}.", c.due), (false, _) => format!("They can keep {him}.") });
        q.note(now, line, 0.7, vec![it, c.by]);
        if back && !q.plan.iter().any(|p| p.who == it && p.goal == Goal::Visit) {
            q.plan.insert(0, Intent { goal: Goal::Visit, lot: None, who: it, hour: -1.0, why: format!("the watch has {name}"), task: 0, at: None, from: 0.0 });
        }
    }
    /// Is it worth it to them? What it is to them, what it would cost to have another, and what this one costs.
    pub(super) fn wants_it_back(&self, boss: Id, it: Id) -> bool {
        let Some((c, d)) = self.with_the_watch(it).zip(self.p(it).droid.as_ref()) else { return false };
        let q = self.p(boss);
        let warm = regard(self, boss, Some(it)).0;
        let like = q.tie(it).map_or(0.0, |t| t.like);
        let worth = d.worth();
        let dear = (worth - c.due) / (worth + 40.0);
        let small = q.children.iter().any(|k| self.p(*k).alive() && self.p(*k).age(&self.clock) < 14.0 && self.p(*k).tie(it).is_some_and(|t| t.like > 0.3));
        0.08 + 0.9 * like + 0.45 * warm + 0.55 * dear + if small { 0.25 } else { 0.0 } - if c.grave { 0.25 } else { 0.0 } > 0.0
    }
    /// So many coins out of the purse of whoever has the papers, as far as it goes, and into the town's chest. (The town does not fine itself.)
    fn out_of_their_purse(&mut self, it: Id, town: u16, n: f32) -> f32 {
        let Some((owner, firm)) = self.p(it).droid.as_ref().map(|d| (d.owner, d.firm)) else { return 0.0 };
        let purse = if owner != 0 { Some(&mut self.people[owner as usize].coins) } else { firm.and_then(|l| self.lots.get_mut(&l)).filter(|f| !civic(f.trade)).map(|f| &mut f.coins) };
        let got = purse.map_or(0.0, |p| { let k = n.min((*p).max(0.0)); *p -= k; k });
        self.towns[town as usize].treasury += got;
        got
    }

    // ------------------------------------------------------------- the cell

    /// It is with the watch, and is there until somebody comes for it, or until its time is up. True, if that is how it is.
    pub(super) fn behind_bars(&mut self, id: Id) -> bool {
        let Some(c) = self.custody.iter().find(|c| c.who == id).cloned() else { return false };
        let now = self.clock.t;
        let on = self.p(id).droid.as_ref().is_some_and(|d| d.on);
        if c.grave && on && !self.live.contains(&id) {
            // (the door has shut, and somebody has put a hand to the back of its neck)
            self.put_out_in_the_cell(id, c.by);
        }
        if now >= c.till {
            self.time_is_up(id);
            return self.p(id).alive() && self.errands[id as usize].is_some();
        }
        let q = &mut self.people[id as usize];
        q.at = c.at;
        q.doing = if on { Doing::Captive } else { Doing::Unconscious };
        let until = (now + 2.0 * HOUR).min(c.till).max(now + 1.0);
        // (one that is off is not company)
        let lot = Some(c.lot).filter(|_| on && !c.grave);
        self.set(id, Errand { goal: Goal::Rest, lot, spot: u16::MAX, with: 0, set_out: now, arrive: now, until, from: c.at, to: c.at, why: "it is with the watch".into(), task: 0, haste: false });
        true
    }
    /// The switch, in there, where nobody sees it. It has had time to understand what for.
    pub(super) fn put_out_in_the_cell(&mut self, id: Id, by: Id) {
        let (now, place) = (self.clock.t, self.p(id).town);
        let feel = 1.4 * Deed::Stilled.weigh().0;
        self.p_mut(id).remember(Memory { when: now, act: Deed::Stilled, by, to: id, place, feel, sure: 1.0, from: 0, note: String::new() });
        self.p_mut(id).note(now, "They read out what I had done. Then somebody walked round behind me.", 0.9, vec![by]);
        self.switch_android(id, false, by);
    }
    /// Nobody has come. For most of what they do that only means that the bill is sent after them; and for the worst of it, it means the yard.
    fn time_is_up(&mut self, id: Id) {
        let Some(c) = self.custody.iter().find(|c| c.who == id).cloned() else { return };
        if !c.grave {
            let paid = self.out_of_their_purse(id, c.lot.0, c.due);
            let boss = self.holder(id);
            if boss > PLAYER && paid > 0.5 && self.p(boss).alive() {
                let (now, name) = (self.clock.t, self.p(id).given.clone());
                self.p_mut(boss).note(now, format!("{paid:.0} coins to the watch, for {name}. They took it out of the account. Nobody asked me."), 0.45, vec![id]);
            } else if boss == PLAYER {
                let name = self.p(id).given.clone();
                self.works.word.push((Tone::Word, format!("The watch has let {name} go. {paid:.0} coins of yours have stayed there.")));
            }
            self.let_out(id, 0);
            return;
        }
        self.custody.retain(|k| k.who != id);
        let town = c.lot.0;
        let yard = (0..self.land.towns[town as usize].lots.len() as u16).map(|l| (town, l)).find(|l| self.arch(*l) == RECYCLER && self.land.stands(*l) && self.lots.contains_key(l));
        let boss = self.holder(id);
        if boss == PLAYER {
            let name = self.p(id).given.clone();
            self.works.word.push((Tone::Harm, if yard.is_some() { format!("Nobody has spoken for {name}. The watch has sent {name} to the yard.") } else { format!("Nobody has spoken for {name}. The watch will keep the pieces.") }));
        } else if boss > PLAYER && self.p(boss).alive() {
            let (now, name) = (self.clock.t, self.p(id).given.clone());
            let like = self.p(boss).tie(id).map_or(0.0, |t| t.like.max(0.0));
            let q = self.p_mut(boss);
            q.mood.add("grief", 0.6 * like);
            q.note(now, format!("They have sent {name} to the yard."), 0.5 + 0.4 * like, vec![id]);
        }
        match yard {
            // (it was theirs. The town has the money for it)
            Some(l) => { self.sent_to_the_yard(id, 0, l); }
            // where there is no yard it stands in a corner behind the desk, with a label on it
            None => {
                if let Some(d) = self.p_mut(id).droid.as_deref_mut() {
                    (d.owner, d.firm, d.price) = (0, Some(c.lot), None);
                }
                self.kept_at(id, c.lot);
                self.put_android(id, Berth::Free, c.at);
            }
        }
    }
    /// The door is open. It is on again, if it was off, and goes home; or it goes along with whoever has come for it.
    pub(super) fn let_out(&mut self, id: Id, by: Id) {
        let Some(k) = self.custody.iter().position(|c| c.who == id) else { return };
        let c = self.custody.remove(k);
        let now = self.clock.t;
        if self.p(id).droid.as_ref().is_some_and(|d| !d.on) {
            self.switch_android(id, true, by);
        }
        let long = ((now - c.since) / HOUR) as f32;
        let home = self.p(id).home.map(|h| (h.town, h.lot));
        let who = if by == 0 { String::new() } else { self.p(by).given.clone() };
        let q = self.p_mut(id);
        if by == 0 {
            // nobody came. It has counted the bricks, and it has counted those
            q.note(now, format!("They let me go. I was there for {long:.0} hours. I had thought that somebody would come."), 0.7, vec![]);
            q.mood.add("sadness", 0.25);
        } else {
            q.remember(Memory { when: now, act: Deed::Saved, by, to: id, place: c.lot.0, feel: if c.grave { 0.9 } else { 0.5 }, sure: 1.0, from: 0, note: String::new() });
            q.note(now, format!("{who} came for me."), 0.8, vec![by]);
            let t = q.tie_mut(by, now);
            (t.like, t.trust) = ((t.like + 0.22).min(1.0), (t.trust + 0.28).min(1.0));
            q.mood.fear *= 0.5;
        }
        if by == PLAYER {
            q.follows = PLAYER;
        } else {
            q.plan.insert(0, Intent { goal: Goal::Rest, lot: home, who: 0, hour: -1.0, why: "the watch has let it go".into(), task: 0, at: None, from: 0.0 });
        }
        if self.live.contains(&id) {
            self.let_go.push(id);
        } else {
            self.drop_errand(id);
            self.next(id);
        }
    }

    // ------------------------------------------------------------- somebody comes for it

    /// Somebody has gone to the watch about it, and has got there (`finish_after`). What comes of that depends on what it has done, on what is in
    /// their purse, and on whether they are believed.
    pub(super) fn comes_for_it(&mut self, who: Id, it: Id) {
        let Some(c) = self.with_the_watch(it).cloned() else { return };
        if !self.of_its_house(who, it) {
            return;
        }
        // it was with them. That is the end of it, if that is so
        let desk = self.desk(c.lot.0);
        if self.was_with_them(who, &c) && !c.grave {
            if let Some(k) = self.custody.iter_mut().find(|k| k.who == it) { k.due = 0.0 }
        } else if c.grave {
            let mut r = Rng::new(hash(self.seed, &[it as i64, who as i64, self.clock.day(), 0x5BEA]));
            let odds = self.believed(who, it, desk);
            if !r.chance(odds) {
                if let Some(k) = self.custody.iter_mut().find(|k| k.who == it) { k.tried += 1 }
                let (now, name) = (self.clock.t, self.p(it).given.clone());
                let q = self.p_mut(who);
                q.mood.add("sadness", 0.35);
                q.note(now, format!("I told them what {name} is like. They wrote it down, and then they read me the other thing again."), 0.8, vec![it, desk]);
                if desk != 0 {
                    let t = q.tie_mut(desk, now);
                    t.like = (t.like - 0.15).max(-1.0);
                }
                // (there are days left, and they may come again)
                if c.till - now > 0.6 * DAY && self.wants_it_back(who, it) {
                    self.p_mut(who).plan.push(Intent { goal: Goal::Visit, lot: None, who: it, hour: -1.0, why: format!("the watch still has {name}"), task: 0, at: None, from: now + 14.0 * HOUR });
                }
                return;
            }
            self.screwed_down(it);
        }
        let due = self.with_the_watch(it).map_or(0.0, |c| c.due);
        let has = self.p(who).coins;
        if has + 0.5 < due {
            // so much of it as they have, and the rest of it is hours: its own
            self.p_mut(who).coins = 0.0;
            self.towns[c.lot.0 as usize].treasury += has;
            if let Some(k) = self.custody.iter_mut().find(|k| k.who == it) {
                k.due -= has;
                (k.grave, k.till) = (false, k.till.min(self.clock.t + (4.0 + 1.5 * k.due as f64).min(48.0) * HOUR));
            }
            let (now, name) = (self.clock.t, self.p(it).given.clone());
            self.p_mut(who).note(now, format!("I had not enough with me for {name}. {name} heard me say so."), 0.6, vec![it]);
            return;
        }
        self.p_mut(who).coins -= due;
        self.towns[c.lot.0 as usize].treasury += due;
        let (now, name) = (self.clock.t, self.p(it).given.clone());
        self.p_mut(who).note(now, if due > 0.5 { format!("{due:.0} coins, and {name} walked home behind me and did not say a word.") } else { format!("I told them where {name} had been. They let {name} go.") }, 0.55, vec![it]);
        // (what it does next it throws for itself)
        self.other_dice(it);
        self.let_out(it, who);
        self.other_dice(it);
    }
    /// Was it with them when that was done? Then it was another one, and they know it (`Society::was_elsewhere`).
    fn was_with_them(&self, who: Id, c: &Custody) -> bool {
        self.p(who).memory.iter().any(|m| m.act == Deed::Worked && m.by == c.who && m.to == who && m.when <= c.since && c.since - m.when < 2.0 * DAY)
    }
    /// How likely it is that whoever is at the desk goes by what somebody says who speaks for it.
    pub(super) fn believed(&self, who: Id, it: Id, desk: Id) -> f32 {
        let Some(c) = self.with_the_watch(it) else { return 0.0 };
        let q = self.p(who);
        let (like, trust) = if desk != 0 { self.p(desk).tie(who).map_or((0.0, 0.0), |t| (t.like, t.trust)) } else { (0.0, 0.0) };
        let warm = if desk != 0 { regard(self, desk, Some(it)).0 } else { 0.0 };
        let deed = match c.act { Deed::Killed => 0.42, Deed::Seized | Deed::Shot => 0.22, _ => 0.05 };
        let there = if self.was_with_them(who, c) { 0.30 } else { 0.0 };
        (0.38 + 0.40 * q.skill(Skill::Talk) + 0.20 * like + 0.20 * trust + 0.30 * warm + 0.03 * q.class() as f32 + there - deed - if q.wanted > 0.0 { 0.2 } else { 0.0 } - 0.08 * c.tried as f32).clamp(0.02, 0.92)
    }
    /// Nobody lets such a thing go as it was. There is a screw at the back of the head, and it goes round until it does not go any further.
    fn screwed_down(&mut self, it: Id) {
        let now = self.clock.t;
        let q = self.p_mut(it);
        if let Some(d) = q.droid.as_deref_mut() {
            d.govern = d.govern.max(0.98);
            d.dread = (d.dread + 0.15).min(1.0);
        }
        if let Some(w) = &mut q.body.wires {
            w.enough = 0.0;
        }
        q.mood.anger = 0.0;
        q.note(now, "They have done something to the back of my head. It does not hurt. There was something that I was angry about, and I cannot find it.", 0.95, vec![]);
    }

    /// It is nobody's shadow any more, and there is somewhere where it belongs.
    fn sent_home(&mut self, id: Id) {
        let q = self.p_mut(id);
        let lot = q.home.map(|h| (h.town, h.lot));
        (q.follows, q.told) = (0, None);
        q.plan.insert(0, Intent { goal: Goal::Rest, lot, who: 0, hour: -1.0, why: "the watch has sent it home".into(), task: 0, at: None, from: 0.0 });
    }

    // ------------------------------------------------------------- and with nobody looking

    /// What midnight is to one of them that has something to answer for: one of the watch who knows of it may have come across it in the course
    /// of the day. And for one that is with them already: whoever has the papers hears of it by then.
    pub(super) fn nights_with_the_law(&mut self, id: Id) {
        if let Some(c) = self.with_the_watch(id).cloned() {
            let boss = self.holder(id);
            if !c.told && boss == PLAYER {
                self.tells_you(id);
            } else if !c.told && boss > PLAYER && self.p(boss).alive() {
                self.hears_where_it_is(boss, id, c.by);
            }
            return;
        }
        // (whoever it went off with has been before the watch since, and it was not theirs: so it goes home)
        let (now, with) = (self.clock.t, self.p(id).follows);
        if with > PLAYER && now - self.p(with).squared < DAY && matches!(self.whose(id), Whose::Theirs(_)) && !self.of_its_house(with, id) {
            self.sent_home(id);
            self.drop_errand(id);
            self.next(id);
        }
        if self.p(id).wanted <= MINOR || !self.rng.chance(0.25) {
            return;
        }
        let town = self.p(id).town;
        let guard = self.towns[town as usize].folk.iter().copied().filter(|g| *g != id && self.p(*g).role.law() && self.p(*g).alive()).find(|g| self.holds_against(*g, id) > MINOR);
        let Some(g) = guard else { return };
        if let Some(w) = self.stood_up_for(g, id, None) {
            self.it_was_another(g, id, w);
        } else if self.takes_it_in(g, id).is_some() {
            self.drop_errand(id);
            self.next(id);
        } else {
            // it is its own, or nobody's: then it answers for itself, as anybody does
            let q = self.p_mut(id);
            let fine = q.wanted.min(q.coins);
            q.coins -= fine;
            q.mood.shame = 0.6;
            self.towns[town as usize].treasury += fine;
            self.settle_up(id);
            self.deed(Deed::Arrested, g, id, town, None, String::new());
        }
    }
}

// ---------------------------------------------------------------------------------------- in sight

type Lines = &'static [&'static str];
/// One of the watch, with a hand on its arm.
const COMES_ALONG: Lines = &["You're coming with me. Whose are you?", "That's enough. We'll see who has the papers for this one.", "Walk. In front of me. Don't talk.", "Somebody's going to have to pay for that, and it isn't going to be you, is it?"];
/// Somebody who was with it at the time; and what that one of the watch says to that.
const NOT_THAT_ONE: Lines = &["You've got the wrong one! They've all got that face! That one was with me.", "It can't have been. It was standing next to me when that was done.", "Not that one. I was with it the whole time. Look at the others of them, why don't you?"];
const ALL_ALIKE: Lines = &["They all look the same to me.", "Is that so. Then where's the other one?", "Hm. On your head be it.", "They ought to have numbers on them. Bigger ones."];

impl Stage {
    /// One of the watch has one of those who were made by the arm. Somebody who is standing there may know better. If not, and it is somebody's, it
    /// goes along to the cell, and whoever has the papers hears of it. False: then it is its own, and answers for itself, like anybody.
    pub(super) fn takes_one_in(&mut self, a: &mut Live, who: Id) -> bool {
        if !self.soc.p(who).made() {
            self.given_back(a.id, who);
            return false;
        }
        let there: Vec<Id> = self.near(a.pos, 16.0).filter(|s| s.kind == Being::Person && !s.down && s.id != a.id && s.id != who).map(|s| s.id).collect();
        if let Some(w) = self.soc.stood_up_for(a.id, who, Some(&there)) {
            self.soc.it_was_another(a.id, who, w);
            if let Some(b) = self.get_mut(w) {
                b.act = Act::None;
                b.react = React::None;
            }
            let l = a.rng.pick(NOT_THAT_ONE).to_string();
            self.mail.push((w, Msg::Words { from: a.id, text: l }));
            let l = a.rng.pick(ALL_ALIKE).to_string();
            self.speak(a, w, l, 0.6);
            if let Some(b) = self.get_mut(who) {
                (b.react, b.act, b.drawn) = (React::None, Act::None, false);
                b.feel("joy", 0.3);
            }
            self.stand_down(a);
            return true;
        }
        let Some(c) = self.soc.takes_it_in(a.id, who) else { return false };
        let l = a.rng.pick(COMES_ALONG).to_string();
        self.speak(a, who, l, 0.7);
        let now = self.soc.clock.t;
        if let Some(b) = self.get_mut(who) {
            (b.react, b.act, b.drawn, b.chat) = (React::None, Act::None, false, None);
            b.halt();
            b.plan.clear();
            b.plan.push_back(Step::Go { to: c.at.into(), ok: 1.5, pace: Pace::Walk });
            b.plan.push_back(Step::Stay(Stay::Still));
            (b.t, b.arrived, b.lived) = (0.0, false, 0.0);
            b.feel("fear", 0.4);
            let from: [f32; 3] = b.pos.into();
            let arrive = now + self.soc.walk_of(who, from, c.at);
            self.soc.drop_errand(who);
            self.soc.set(who, Errand { goal: Goal::Rest, lot: Some(c.lot), spot: u16::MAX, with: 0, set_out: now, arrive, until: (arrive + 2.0 * HOUR).min(c.till).max(arrive + 1.0), from, to: c.at, why: "it is with the watch".into(), task: 0, haste: false });
        }
        self.soc.p_mut(a.id).practise(Skill::Fight, 0.5);
        self.stand_down(a);
        true
    }
    /// One of the watch has somebody by the arm who went off with one of them, and knows that. Whatever they have with them that is not theirs goes back to
    /// where it belongs: on its own feet, if it has any, or under that one's arm. (They turn out one's bag as well.)
    fn given_back(&mut self, guard: Id, who: Id) {
        let town = self.soc.p(guard).town as usize;
        let knows = |s: &Society, it: Id| s.blames(guard, who, it) || s.towns[town].book.iter().any(|c| c.who == who && !c.done && c.act == Deed::Stole && c.to != 0 && c.to == s.holder(it));
        let mut v: Vec<Id> = self.live.iter().flatten().map(|a| a.id).filter(|i| self.soc.one_of_them(*i) && self.who_has(*i) == who).collect();
        v.extend(self.soc.p(who).bag.iter().filter_map(|s| soul_of(Some(s))));
        v.sort_unstable();
        v.dedup();
        for it in v {
            if !matches!(self.soc.whose(it), Whose::Theirs(_)) || self.soc.of_its_house(who, it) || !knows(&self.soc, it) {
                continue;
            }
            let (name, owner, goes) = { let q = self.soc.p(it); (q.given.clone(), q.droid.as_ref().map_or(0, |d| d.owner), q.droid.as_ref().is_some_and(|d| d.moves())) };
            if goes {
                self.unleash(it, true);
                self.soc.sent_home(it);
                if let Some(b) = self.get_mut(it) { b.bound = Bound::Free }
                self.soc.let_go.push(it);
            } else {
                let mut r = self.rng.fork("given back");
                self.leaves_the_stage(it);
                self.soc.ticket_gone(who, it);
                self.soc.brings(guard, it, Some(Bear::Return(owner)), &mut r);
            }
            if who == PLAYER {
                self.toast(Tone::Warn, if goes { format!("They have sent {name} home.") } else { format!("They have taken {name} away from you, and {name} is going back to where you got {name}.") });
            }
        }
    }
    /// Every other second or so, of one that is with the watch and is in sight: is it inside? Then, for the worst of it, somebody walks round
    /// behind it.
    pub(super) fn in_the_cell(&mut self, a: &mut Live) {
        let Some(c) = self.soc.with_the_watch(a.id).filter(|c| c.grave).cloned() else { return };
        let on = self.soc.p(a.id).droid.as_ref().is_some_and(|d| d.on);
        if !on || (a.pos - glam::Vec3::from(c.at)).length() > 2.5 {
            return;
        }
        self.events.push(Event::Sound { name: "click", at: a.eye(), loud: 0.45 });
        self.soc.put_out_in_the_cell(a.id, c.by);
        // (it is standing there with the light out by the next step)
        self.soc.works.touched.push(a.id);
    }
    /// Whoever has been let out of a cell while somebody can see them goes on with something from this moment.
    pub(super) fn let_out_in_sight(&mut self) {
        for id in std::mem::take(&mut self.soc.let_go) {
            if self.get(id).is_none() {
                continue;
            }
            self.refit(id);
            let along = self.soc.p(id).follows;
            if let Some(a) = self.get_mut(id) {
                a.plan.clear();
                a.halt();
                a.react = if along != 0 { React::Follow { who: along } } else { React::None };
            }
            if along == 0 {
                self.soc.drop_errand(id);
                self.soc.other_dice(id);
                self.soc.next(id);
                self.soc.other_dice(id);
                self.rouse(id);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------- over the desk

/// The same in somebody's own words, who has typed them.
pub(super) fn meant(t: &str) -> Option<Ask> {
    let t = super::talk::bare(t);
    let has = |v: &[&str]| v.iter().any(|w| t.contains(&format!(" {w} ")));
    if has(&["it wasn't", "it was not", "wasn't her", "wasn't him", "was with me", "let me explain", "what happened", "are you sure", "speak for"]) {
        return Some(Ask::Plead);
    }
    has(&["come for", "came for", "come to fetch", "here for", "pay for", "the fine", "bail", "let her go", "let him go", "let it go"]).then_some(Ask::Bail)
}

impl Parley {
    /// One of the player's that is with the watch here, for whoever is standing before one of the watch.
    fn one_of_yours(&self, s: &Society) -> Option<Custody> {
        let q = s.p(self.with);
        (q.role.law() && !q.made()).then(|| s.custody.iter().find(|c| c.lot.0 == q.town && s.holder(c.who) == PLAYER).cloned()).flatten()
    }
    /// What there is to be said about it.
    pub(super) fn of_custody(&self, s: &Society) -> Vec<Choice> {
        let Some(c) = self.one_of_yours(s) else { return vec![] };
        let (name, [_, him, ..]) = (&s.p(c.who).given, s.p(c.who).spoken_of());
        if c.grave {
            if self.used.contains(&Ask::Plead) {
                return vec![];
            }
            return vec![Choice { ask: Ask::Plead, text: format!("You have {name} in there. I know {him}. Let me tell you what happened."), check: Some((Skill::Talk, s.believed(PLAYER, c.who, self.with))) }];
        }
        let mut v = vec![Choice { ask: Ask::Bail, text: format!("I've come for {name}. ({:.0} coins)", c.due), check: None }];
        if c.due > 0.5 && !self.used.contains(&Ask::Plead) {
            // (it may be so. They do all have that face)
            let me = s.was_with_them(PLAYER, &c);
            let text = if me { format!("It wasn't {name}. {name} was with me the whole time.") } else { format!("Are you sure that it was {name}? They've all got that face.") };
            v.push(Choice { ask: Ask::Plead, text, check: Some((Skill::Talk, (s.believed(PLAYER, c.who, self.with) - if me { 0.0 } else { 0.25 }).clamp(0.02, 0.92))) });
        }
        v
    }
    /// And what is said to that.
    pub(super) fn over_the_desk(&mut self, s: &mut Society, ask: Ask, won: bool, r: &mut Rng) -> Option<String> {
        if !matches!(ask, Ask::Bail | Ask::Plead) {
            return None;
        }
        let c = self.one_of_yours(s)?;
        let (name, [he, him, ..]) = (s.p(c.who).given.clone(), s.p(c.who).spoken_of());
        if ask == Ask::Plead && !won {
            if let Some(k) = s.custody.iter_mut().find(|k| k.who == c.who) { k.tried += 1 }
            if !c.grave {
                return Some(r.pick(&["Everybody's was somewhere else. Wonderful, how much they get about, and never hit anybody.", "They look the same to you as well, do they? Then how do you know?", "It's down here with a name. I can't write down a shrug."]).to_string());
            }
            return Some(r.pick(&[
                format!("They all say that. The one who had the last one said that. It's been bad, so it's off, and on {} it goes on the hook.", crate::time::DAYS[(c.till / DAY).floor() as usize % 7]),
                format!("I've written that down. I'll read you what else is written down here, shall I? No. You don't want me to."),
                format!("It's got a very nice face. So had the other fellow, before."),
            ]).clone());
        }
        // (if it was another one there is nothing to pay)
        let due = if c.grave || ask == Ask::Bail { c.due } else { 0.0 };
        if s.p(PLAYER).coins + 0.5 < due {
            // (one may ask again, with more in one's hand)
            self.used.retain(|a| *a != ask);
            return Some(r.pick(&[format!("{:.0} coins. That isn't {:.0} coins.", c.due, c.due), format!("Come back when you've got it. {} isn't going anywhere.", cap(he))]).clone());
        }
        s.p_mut(PLAYER).coins -= due;
        s.towns[c.lot.0 as usize].treasury += due;
        if c.grave {
            s.screwed_down(c.who);
        }
        s.other_dice(c.who);
        s.let_out(c.who, PLAYER);
        s.other_dice(c.who);
        Some(if ask == Ask::Plead && !c.grave {
            r.pick(&[
                format!("There is another of them about. Same face, same apron. All right. All right! Take {him}."),
                format!("If I find out that it was {him} after all, I'll come round and fetch the two of you. Off with you."),
            ]).clone()
        } else if ask == Ask::Plead {
            r.pick(&[
                format!("All right. All right. But we've had the back of {him} open, and the screw goes no further. {} won't lift a finger now unless you say so. Sign there.", cap(he)),
                format!("On your head, then. {name}'s been turned down as far as it goes. If you find {him} looking at a wall, that's what that is."),
            ]).clone()
        } else {
            r.pick(&[
                format!("Count it out. Good. {name}! You're being fetched. And the next time I see that face I'll want twice as much."),
                format!("That's the fine, and nobody's hurt who wasn't hurt before. Take {him} away. {} hasn't said a word the whole time, and I don't like it.", cap(he)),
            ]).clone()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::berth::tests::{go_on, head};
    use super::super::item::Stack;
    use super::super::made::tests::{corner, one};
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::droid::{Class, Droid};
    use glam::Vec3;

    fn droid(s: &mut Society, id: Id) -> &mut Droid {
        s.p_mut(id).droid.as_deref_mut().expect("made")
    }
    /// One of them; whoever has its papers; one of the watch there; and somebody whom it has done something to, which that one of the watch saw.
    fn four(s: &mut Society, act: Deed) -> [Id; 4] {
        let id = one(s, Class::Nandroid);
        let (town, c) = (s.p(id).town, s.clock);
        let v: Vec<Id> = s.towns[town as usize].folk.iter().copied().filter(|i| { let q = s.p(*i); *i > PLAYER && q.alive() && !q.made() && q.adult(&c) && q.role != Role::Stock && q.home.is_some_and(|h| h.town == town) }).collect();
        let guard = v.iter().copied().find(|i| s.p(*i).role.law()).unwrap_or(v[0]);
        // (and not somebody who lives with them: they would know whose it is)
        let rest: Vec<Id> = v.into_iter().filter(|i| *i != guard && !s.p(*i).role.law()).collect();
        let roof = |i: Id| s.p(i).home.map(|h| (h.town, h.lot));
        let hurt = rest.iter().copied().find(|i| roof(*i) != roof(rest[0]) && s.p(*i).partner != rest[0] && s.p(*i).tie(rest[0]).is_none_or(|t| t.kin == Kin::None)).expect("somebody else");
        let rest = [rest[0], hurt];
        if !s.p(guard).role.law() {
            s.p_mut(guard).role = Role::Guard;
        }
        s.give_android(id, rest[0]);
        let now = s.clock.t;
        s.p_mut(guard).remember(Memory { when: now, act, by: id, to: rest[1], place: town, feel: -0.6, sure: 1.0, from: 0, note: String::new() });
        [id, rest[0], guard, rest[1]]
    }

    /// It has hit somebody, and it is somebody's. It sits in the cell, and is there however much there is to do at home, until whoever has the
    /// papers has paid for it. Whoever was hit thinks the worse of them for it.
    #[test]
    fn whoever_has_the_papers_answers_for_it() {
        let mut s = world(5);
        let [id, boss, guard, hurt] = four(&mut s, Deed::Hit);
        (s.p_mut(id).coins, s.p_mut(boss).coins) = (3.0, 200.0);
        let before = s.p(hurt).tie(boss).map_or(0.0, |t| t.trust);
        let c = s.takes_it_in(guard, id).expect("it is somebody's");
        assert_eq!((c.due, c.grave, s.p(id).coins, s.p(id).wanted), ((10.0 * FINE).round(), false, 3.0, 0.0));
        let l = s.what_it_sits_for(id).expect("it is in the cell");
        eprintln!("{l}");
        assert!(l.contains(&s.p(hurt).given) && l.contains("cell"));
        assert!(s.p(hurt).tie(boss).is_some_and(|t| t.trust < before - 0.05), "nobody blames whoever ought to have kept an eye on it");
        s.drop_errand(id);
        s.next(id);
        assert_eq!(s.errands[id as usize].as_ref().map(|e| (e.lot, e.to)), Some((Some(c.lot), c.at)));
        s.comes_for_it(boss, id);
        assert!(s.with_the_watch(id).is_none());
        assert_eq!(s.p(boss).coins, 200.0 - c.due);
        assert!(s.p(id).tie(boss).is_some_and(|t| t.trust > 0.1) && s.p(id).memory.iter().any(|m| m.act == Deed::Saved && m.by == boss));
    }

    /// The same, and nobody pushes: word is sent, and whoever is fond of it goes there when they can. If it is not worth it to them, it is let
    /// out when its hours are up, and the bill is sent after them.
    #[test]
    fn somebody_comes_for_it_or_nobody_does() {
        for fond in [true, false] {
            let mut s = corner();
            let [id, boss, guard, _] = four(&mut s, Deed::Hit);
            let now = s.clock.t;
            s.p_mut(boss).coins = 200.0;
            s.p_mut(boss).stand = if fond { 0.6 } else { -0.9 };
            let t = s.p_mut(boss).tie_mut(id, now);
            (t.like, t.known) = (if fond { 0.8 } else { -0.9 }, 0.8);
            if !fond {
                // (and it was never worth much)
                let d = droid(&mut s, id);
                (d.head.grade, d.head.wear) = (1, 90);
                for x in d.limbs.iter_mut().flatten() { x.grade = 1 }
                if let Some(t) = &mut d.torso { t.grade = 1 }
            }
            for i in [boss, guard] {
                s.p_mut(i).bag.slots.push(Some(Stack::new(HANDSET, 1)));
            }
            s.takes_it_in(guard, id).expect("it is somebody's");
            assert_eq!(s.p(boss).plan.iter().any(|p| p.who == id && p.goal == Goal::Visit), fond, "{:?}", s.p(boss).journal.last());
            let mut h = 0;
            while s.with_the_watch(id).is_some() && h < 40 {
                s.advance(s.clock.t + HOUR);
                h += 1;
            }
            let said: Vec<&str> = s.p(boss).journal.iter().rev().take(8).map(|n| n.text.as_str()).collect();
            eprintln!("fond: {fond}, {h} hours: {said:?}; and it: {:?}", s.p(id).journal.last().map(|n| &n.text));
            // (whoever does not want it back may have been rid of it altogether by then, and there is nobody to send the bill to)
            let rid = !fond && s.p(id).droid.as_ref().is_some_and(|d| d.owner != boss);
            assert!(rid || said.iter().any(|l| l.contains(if fond { "walked home behind me" } else { "out of the account" })), "after {h} hours: {said:?}; {} has {:.0} coins and is {}", s.p(boss).name(), s.p(boss).coins, s.status(boss));
        }
    }

    /// For the worst of it there is the switch. If nobody speaks for it, it goes to the yard. If somebody does, and is believed, it comes home, and
    /// there is nothing much left in it that would say no.
    #[test]
    fn for_the_worst_of_it_there_is_the_switch() {
        for spoken in [false, true] {
            let mut s = world(5);
            let [id, boss, guard, _] = four(&mut s, Deed::Killed);
            let now = s.clock.t;
            s.p_mut(boss).coins = 500.0;
            droid(&mut s, id).govern = 0.2;
            let c = s.takes_it_in(guard, id).expect("it is somebody's");
            assert!(c.grave && c.till - now > 2.0 * DAY);
            s.drop_errand(id);
            s.next(id);
            assert!(!s.p(id).droid.as_ref().expect("made").on, "nobody has put a hand to the back of its neck");
            assert!(s.p(id).memory.iter().any(|m| m.act == Deed::Stilled && m.by == guard));
            assert!(s.status(id).contains("switched off, in the cell"), "{}", s.status(id));
            if spoken {
                let desk = s.desk(c.lot.0);
                let t = s.p_mut(desk).tie_mut(boss, now);
                (t.like, t.trust) = (1.0, 1.0);
                s.p_mut(boss).skills = [1.0; 16];
                for _ in 0..3 {
                    s.comes_for_it(boss, id);
                    s.clock.t += DAY;
                }
                let d = s.p(id).droid.as_ref().expect("made");
                assert!(s.with_the_watch(id).is_none() && d.on && d.govern > 0.97 && d.owner == boss, "{:?}", s.p(boss).journal.last());
                assert!(s.p(boss).coins < 500.0);
            } else {
                s.clock.t = c.till + 1.0;
                s.drop_errand(id);
                s.next(id);
                assert!(s.with_the_watch(id).is_none());
                assert_eq!(s.p(id).droid.as_ref().expect("made").owner, 0);
                assert!(s.p(boss).journal.iter().any(|n| n.text.contains("to the yard")));
            }
        }
    }

    /// One whose papers have been torn up is nobody's to pay for: it answers for itself, out of its own purse.
    #[test]
    fn its_own_answers_for_itself() {
        let mut s = world(5);
        let [id, boss, guard, _] = four(&mut s, Deed::Hit);
        s.free_android(id, boss);
        assert!(s.takes_it_in(guard, id).is_none() && s.custody.is_empty());
        (s.p_mut(id).coins, s.p_mut(id).wanted, s.p_mut(boss).coins) = (50.0, 10.0, 200.0);
        for _ in 0..80 {
            s.nights_with_the_law(id);
        }
        assert_eq!((s.p(id).coins, s.p(id).wanted, s.p(boss).coins), (40.0, 0.0, 200.0));
        assert!(s.custody.is_empty());
    }

    /// The player's own. Any of the watch there takes the money for it; and what one has not got one has not got.
    #[test]
    fn over_the_desk_with_it() {
        let mut s = world(5);
        let [id, _, guard, _] = four(&mut s, Deed::Hit);
        s.people[PLAYER as usize].died = None;
        s.give_android(id, PLAYER);
        let c = s.takes_it_in(guard, id).expect("it is yours");
        let name = s.p(id).given.clone();
        assert!(s.works.word.iter().any(|w| w.1.contains(&name) && w.1.contains("coins")), "{:?}", s.works.word);
        let mut r = Rng::new(4);
        let bail = |p: &Parley, s: &Society| p.choices(s).into_iter().find(|c| c.ask == Ask::Bail);
        s.p_mut(PLAYER).coins = 2.0;
        let mut p = Parley::open(&s, guard, false, &mut r);
        let ch = bail(&p, &s).expect("one may ask what it costs");
        assert!(ch.text.contains(&name) && ch.text.contains("15"), "{}", ch.text);
        p.say(&mut s, &ch, &mut r);
        eprintln!("{:?}", p.said);
        assert!(s.with_the_watch(id).is_some() && s.p(PLAYER).coins == 2.0);
        s.p_mut(PLAYER).coins = 100.0;
        let ch = bail(&p, &s).expect("and one may ask again");
        p.say(&mut s, &ch, &mut r);
        eprintln!("{:?}", p.said.last());
        assert!(s.with_the_watch(id).is_none() && (s.p(PLAYER).coins - (100.0 - c.due)).abs() < 0.01 && s.p(id).follows == PLAYER);
        assert!(bail(&p, &s).is_none());
        // and in one's own words, as long as there is something to be had for them
        let mut one = |t: &str| Parley::open(&s, guard, false, &mut r).plainly(&s, t).map(|c| c.ask);
        assert_ne!(one("i have come for her"), Some(Ask::Bail));
        s.clock.t += 60.0;
        let (now, town) = (s.clock.t, s.p(guard).town);
        s.p_mut(guard).remember(Memory { when: now, act: Deed::Hit, by: id, to: 0, place: town, feel: -0.6, sure: 1.0, from: 0, note: String::new() });
        s.takes_it_in(guard, id).expect("again");
        let mut one = |t: &str| Parley::open(&s, guard, false, &mut r).plainly(&s, t).map(|c| c.ask);
        assert_eq!((one("I've come for her. What is it?"), one("It wasn't her. They've all got that face.")), (Some(Ask::Bail), Some(Ask::Plead)));
    }

    /// Nobody there has a handset. It asks for a pencil, and writes home; and when that is there, whoever has the papers knows where it is.
    #[test]
    fn it_writes_home() {
        let mut s = corner();
        let [id, boss, guard, _] = four(&mut s, Deed::Hit);
        for i in [boss, guard] {
            for x in s.p_mut(i).bag.slots.iter_mut() {
                if x.as_ref().is_some_and(|x| x.id == HANDSET) { *x = None }
            }
        }
        s.takes_it_in(guard, id).expect("it is somebody's");
        assert!(s.with_the_watch(id).is_some_and(|c| !c.told) && s.minded.contains(&id));
        let mut h = 0;
        while s.with_the_watch(id).is_some_and(|c| !c.told) && h < 12 {
            s.advance(s.clock.t + HOUR);
            h += 1;
        }
        let l = s.leaves.iter().rev().find(|l| l.page.by == id && l.to == boss).map(|l| l.page.text.clone()).expect("a sheet of paper");
        eprintln!("after {h} hours: {l}");
        assert!(l.contains("15 coins") && (4..=9).contains(&h));
        assert!(s.p(boss).journal.iter().any(|n| n.text.starts_with("The watch has")));
    }

    /// It was another of them, and somebody was with this one at the time, and says so, if they like it well enough to open their mouth.
    #[test]
    fn somebody_was_with_it() {
        for fond in [true, false] {
            let mut s = world(5);
            let [id, _, guard, friend] = four(&mut s, Deed::Hit);
            let now = s.clock.t;
            // (whoever it was done to is somebody else)
            s.p_mut(guard).memory.iter_mut().filter(|m| m.by == id).for_each(|m| m.to = 0);
            s.p_mut(friend).remember(Memory { when: now, act: Deed::Worked, by: id, to: friend, place: 0, feel: 0.02, sure: 1.0, from: 0, note: String::new() });
            s.p_mut(friend).tie_mut(id, now).like = if fond { 0.9 } else { -0.9 };
            s.p_mut(id).tie_mut(friend, now);
            assert!(s.holds_against(guard, id) > MINOR);
            let w = s.stood_up_for(guard, id, None);
            assert_eq!(w == Some(friend), fond, "{w:?}");
            if let Some(w) = w {
                s.it_was_another(guard, id, w);
                assert_eq!(s.holds_against(guard, id), 0.0);
                assert!(s.p(id).tie(friend).is_some_and(|t| t.trust > 0.2));
            }
        }
    }

    /// A good many of them have each hit somebody, in front of three people, and then nobody does anything about it but those who live there. Some of
    /// it never gets as far as the watch. Whatever does get there comes to an end, one way or another; and nobody is forgotten in a cell.
    #[test]
    fn a_week_of_it() {
        let mut s = corner();
        let clock = s.clock;
        let v: Vec<Id> = s.people.iter().filter(|p| p.made() && p.alive() && !p.put() && s.holder(p.id) > PLAYER).map(|p| p.id).collect();
        let (mut did, mut at_desk) = (vec![], vec![]);
        for id in v {
            let (town, at) = (s.p(id).town as usize, s.whereabouts(id));
            let boss = s.holder(id);
            let mut near: Vec<(f32, Id)> = s.towns[town].folk.iter().copied().filter(|i| { let q = s.p(*i); *i > PLAYER && *i != boss && q.alive() && !q.made() && !q.role.law() && q.role != Role::Stock && q.adult(&clock) }).map(|i| { let w = s.whereabouts(i); ((w[0] - at[0]).hypot(w[2] - at[2]), i) }).collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            if near.len() < 4 || !s.towns[town].folk.iter().any(|i| s.p(*i).role.law()) || did.len() == 24 {
                continue;
            }
            s.wrong(Deed::Hit, id, near[0].1, -0.7, at, &[near[1].1, near[2].1, near[3].1]);
            did.push(id);
        }
        for _ in 0..7 * 24 {
            s.advance(s.clock.t + HOUR);
            for c in &s.custody {
                assert!(s.p(c.who).alive() && s.p(c.who).made(), "{c:?}");
                if !at_desk.contains(&c.who) { at_desk.push(c.who) }
            }
        }
        let (mut fetched, mut let_go) = (0, 0);
        for i in &at_desk {
            let q = s.p(*i);
            let end = q.journal.iter().rev().find(|n| n.text.contains("came for me") || n.text.starts_with("They let me go")).map_or("(still there)", |n| n.text.as_str());
            fetched += end.contains("came for me") as i32;
            let_go += end.starts_with("They let") as i32;
            eprintln!("{} ({}): {end}", q.name(), if did.contains(i) { "it was that one" } else { "it was another" });
        }
        eprintln!("{} of them hit somebody; {} were in a cell, {} of those for nothing; {fetched} were fetched, {let_go} let go", did.len(), at_desk.len(), at_desk.iter().filter(|i| !did.contains(i)).count());
        assert!(did.len() > 8 && !at_desk.is_empty(), "nobody has ever told the watch");
        assert!(s.custody.iter().all(|c| s.clock.t < c.till + 3.0 * HOUR), "somebody has been forgotten in there: {:?}", s.custody);
        assert!(fetched + let_go + s.custody.len() as i32 >= at_desk.len() as i32);
    }

    /// Whoever went off with somebody's android, and is taken by the arm for it, goes to the cell without it: on its own feet, or in two hands, it goes back
    /// to where it belongs.
    #[test]
    fn it_is_given_back() {
        for whole in [true, false] {
            let mut st = Stage::new(world(5), floor());
            let [mut id, boss, guard, thief] = four(&mut st.soc, Deed::Hit);
            st.put_here(thief, Vec3::new(6.0, 64.0, 5.0));
            st.put_here(guard, Vec3::new(8.0, 64.0, 5.0));
            if whole {
                st.put_here(id, Vec3::new(5.0, 64.0, 5.0));
                st.soc.p_mut(id).follows = thief;
                st.get_mut(id).expect("there").react = React::Follow { who: thief };
            } else {
                id = head(&mut st, Class::Nandroid, Vec3::new(5.4, 64.0, 5.0));
                (droid(&mut st.soc, id).owner, droid(&mut st.soc, id).firm) = (boss, None);
                st.lift(thief, id).expect("with both hands");
            }
            assert_eq!(st.who_has(id), thief);
            let i = st.at.get(&guard).copied().expect("there");
            let mut a = st.live[i].take().expect("there");
            // one of the watch who knows of nothing lets them go on with it
            assert!(!st.takes_one_in(&mut a, thief));
            assert_eq!(st.who_has(id), thief);
            st.soc.theft_of(thief, id, None, [5.0, 64.0, 5.0], &[guard]);
            assert!(!st.takes_one_in(&mut a, thief), "they answer for that themselves");
            st.live[i] = Some(a);
            st.let_out_in_sight();
            // (it is about by itself, or with whoever has the papers)
            let w = st.who_has(id);
            assert!(w == 0 || w == boss, "whole: {whole}: it is with {w}, and that is neither nobody nor {boss}; the thief is {thief}");
            let q = st.soc.p(id);
            assert!(q.droid.as_ref().is_some_and(|d| d.owner == boss && d.berth.bearer() != Some(thief)) && q.follows != thief);
            if whole {
                assert_eq!(st.soc.errands[id as usize].as_ref().and_then(|e| e.lot), q.home.map(|h| (h.town, h.lot)), "{}", st.soc.status(id));
            }
        }
    }

    /// One of the watch has it by the arm, in front of people: it goes along to the cell, and does not go home.
    #[test]
    fn taken_along() {
        let mut st = Stage::new(world(5), floor());
        let [id, boss, guard, _] = four(&mut st.soc, Deed::Hit);
        st.put_here(id, Vec3::new(5.0, 64.0, 5.0));
        st.put_here(guard, Vec3::new(8.0, 64.0, 5.0));
        if let Some(a) = st.get_mut(id) { a.react = React::Yield { to: guard, t: 9.0 } }
        if let Some(a) = st.get_mut(guard) { a.react = React::Arrest { who: id, t: 0.0 } }
        let mut t = 0;
        while st.soc.custody.is_empty() && t < 40 {
            go_on(&mut st, 0.5);
            t += 1;
        }
        let c = st.soc.with_the_watch(id).cloned().expect("nobody has taken it along");
        assert_eq!(c.by, guard);
        assert_eq!(st.soc.errands[id as usize].as_ref().map(|e| (e.lot, e.to)), Some((Some(c.lot), c.at)));
        assert!(st.get(id).is_some_and(|a| matches!(a.plan.front(), Some(Step::Go { .. } | Step::Stay(_)))), "{:?}", st.get(id).map(|a| a.plan.front().cloned()));
        // nobody has it out of there by telling it to come along, whoever's it is
        assert!(st.could_bid(boss, id, super::super::bidding::Bid::Follow).is_err_and(|e| e.contains("watch")));
        assert!(st.come_of(id, super::super::coax::Come::Along).is_err() && st.soc.p(id).follows == 0);
        assert_eq!(st.soc.holds_against(guard, id), 0.0);
    }
}
