//! What people put up for sale themselves, who reads it, and who comes for it.
//!
//! A shop has a counter. Whoever has none, and has something to sell, says so where others will see it: on the board of the town, or, among
//! peoples who carry a handset, on the net, where everybody reads it who has one, whatever town they live in. It is a notice like any other
//! (`board`: [`Task::Sale`]), only that the money goes the other way: nothing is put by for it, and whoever answers brings it with them. They
//! go there, as one goes to see anybody; and when they have been, the thing is theirs, and one of those who were made goes along with its
//! papers, by the same door by which everybody parts with one (`theirs::hands_it_over`).
//!
//! Notices that somebody is waiting on (`Notice::soon`: a mind has put them up) are not left hanging until those with time on their hands
//! come by of a morning. A few times an hour somebody reads them, and makes up their mind by what it is worth to them. All of it is thrown
//! with dice of its own: where nobody waits for anything, everything is as it was.

use super::board::{How, Notice, Task};
use super::item::{self, *};
use super::mind::Goal;
use super::person::{Id, *};
use super::society::Society;
use crate::rng::{hash, Rng};
use crate::time::{DAY, HOUR};
use serde::{Deserialize, Serialize};

/// What is for sale.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Ware {
    Thing { item: u16, n: u16 },
    /// this one in particular
    Arm { piece: Piece },
    /// one of those who were made, with the papers
    Android { who: Id },
}

/// Something that had been asked for, or offered, and is over: for whoever waited on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Settled {
    pub id: u32,
    pub by: Id,
    pub taker: Id,
    pub what: String,
    pub pay: f32,
    /// it came off; or it has only come down
    pub done: bool,
    /// whoever has changed hands with it, for whoever has them before their eyes
    pub whom: Id,
}

/// One sixth of an hour, twice over: how often somebody looks.
const EVERY: f64 = 20.0;

impl Society {
    /// As one would say it: "two loaves of bread", "Juno, a nandroid, and the papers with it".
    pub fn ware(&self, w: &Ware) -> String {
        match w {
            Ware::Thing { item, n } => item::some(*n, item::def(*item).name),
            Ware::Arm { piece } => bloom_arms::name::called(&piece.facts()),
            Ware::Android { who } => format!("{}, {}, and the papers with it", self.p(*who).given, crate::civ::phrase::an(self.p(*who).sort())),
        }
    }
    /// Is it theirs to sell, and have they still got it?
    pub fn has_ware(&self, who: Id, w: &Ware) -> bool {
        let q = self.p(who);
        match w {
            Ware::Thing { item, n } => q.bag.count(*item) >= *n as u32,
            Ware::Arm { piece } => q.bag.iter().any(|s| s.arms() == Some(*piece)),
            Ware::Android { who: a } => self.people.get(*a as usize).is_some_and(|p| p.alive() && p.droid.as_ref().is_some_and(|d| d.owner == who && d.price.is_none())),
        }
    }
    /// Is there anything left of it, for whoever comes? (One of forty loaves is eaten before the day is out, and the others are for sale all the same.)
    pub(super) fn has_any_of(&self, who: Id, w: &Ware) -> bool {
        match w { Ware::Thing { item, .. } => self.has_ware(who, &Ware::Thing { item: *item, n: 1 }), w => self.has_ware(who, w) }
    }
    /// Does somebody read what is on the net?
    pub fn on_the_net(&self, who: Id) -> bool {
        self.p(who).bag.count(HANDSET) > 0
    }

    /// Let it be known that one has something to sell. What was up already about the same thing comes down for it.
    pub fn put_up(&mut self, by: Id, ware: Ware, price: f32, text: &str, how: How) -> Result<u32, String> {
        let grown = self.p(by).adult(&self.clock);
        if !grown || self.p(by).made() || self.p(by).role == Role::Stock {
            return Err("You have nothing that is yours to sell.".into());
        }
        if !self.has_ware(by, &ware) {
            return Err(match ware { Ware::Android { who } => format!("You have no papers for {}.", self.p(who).given), w => format!("You do not have {}.", self.ware(&w)) });
        }
        if how == How::Net && !self.on_the_net(by) {
            return Err("You have no handset to put it on the net with.".into());
        }
        let price = price.round().clamp(1.0, 1e6);
        self.notices.retain(|n| !(n.by == by && matches!(n.task, Task::Sale { ware: w, .. } if w == ware)));
        self.next_notice += 1;
        let (id, now, town) = (self.next_notice, self.clock.t, self.p(by).town);
        let text = if text.trim().is_empty() { format!("For sale: {}.", self.ware(&ware)) } else { text.trim().to_string() };
        self.notices.push(Notice { id, by, town, task: Task::Sale { ware, price }, pay: 0.0, text, when: now, until: now + DAY * 6.0, how, to: 0, taker: 0, from: 0, soon: true });
        Ok(id)
    }

    /// Whoever has said that they will have it stands before whoever has it. The money for the thing; and it is off the board.
    pub fn close_sale(&mut self, id: u32) -> Result<f32, String> {
        let Some(n) = self.notice(id).cloned() else { return Err("That is over and done with.".into()) };
        let Task::Sale { ware, price } = n.task else { return Err("That is not for sale.".into()) };
        let (from, to) = (n.by, n.taker);
        // (whoever has eaten one of the loaves meanwhile sells the others, and for so much less)
        let (ware, price) = match ware {
            Ware::Thing { item, n: k } => { let has = self.p(from).bag.count(item).min(k as u32) as u16; if has > 0 && has < k { (Ware::Thing { item, n: has }, (price * has as f32 / k as f32).round().max(1.0)) } else { (ware, price) } }
            w => (w, price),
        };
        if to == 0 {
            return Err("Nobody has said that they would have it.".into());
        }
        let off = |s: &mut Society, why: String| {
            if let Some(n) = s.notices.iter_mut().find(|n| n.id == id) {
                n.taker = 0;
            }
            s.p_mut(to).plan.retain(|p| p.task != id);
            Err(why)
        };
        if !self.p(from).alive() || !self.p(to).alive() || !self.has_ware(from, &ware) {
            self.notices.retain(|x| x.id != id);
            self.over_with(&n, 0.0, false);
            return Err("It is not there to be had any more.".into());
        }
        if self.p(to).coins < price {
            return off(self, "There is not the money for it.".into());
        }
        let whom = match ware {
            Ware::Android { who } => {
                if let Err(e) = self.hands_it_over(from, who, to, price) {
                    return off(self, e);
                }
                who
            }
            Ware::Arm { piece } => {
                if !self.hand_over(from, to, piece, price) {
                    return off(self, "There is nowhere to put it.".into());
                }
                0
            }
            Ware::Thing { item, n: k } => {
                for mut s in self.p_mut(from).bag.pull(item, k) {
                    s.owner = 0;
                    s.trade();
                    let _ = self.p_mut(to).bag.add(s);
                }
                self.p_mut(to).coins -= price;
                self.p_mut(from).coins += price;
                0
            }
        };
        self.notices.retain(|x| x.id != id);
        let now = self.clock.t;
        for (a, b) in [(from, to), (to, from)] {
            if a > PLAYER {
                let t = self.p_mut(a).tie_mut(b, now);
                (t.like, t.trust, t.known, t.last) = ((t.like + 0.05).min(1.0), (t.trust + 0.06).min(1.0), (t.known + 0.1).min(1.0), now);
            }
        }
        let what = self.ware(&ware);
        let (a, b) = (self.p(from).name(), self.p(to).name());
        if from > PLAYER {
            self.p_mut(from).note(now, format!("Sold {what} to {b} for {price:.0} coins."), 0.35, vec![to]);
        }
        if to > PLAYER {
            self.p_mut(to).note(now, format!("Bought {what} from {a} for {price:.0} coins."), 0.35, vec![from]);
        }
        self.settled_with(Settled { id, by: from, taker: to, what, pay: price, done: true, whom });
        Ok(price)
    }
    /// It is over with a notice, for whoever waited on it.
    pub(super) fn over_with(&mut self, n: &Notice, pay: f32, done: bool) {
        let what = match n.task { Task::Sale { ware, .. } => self.ware(&ware), _ => n.terms(self) };
        self.settled_with(Settled { id: n.id, by: n.by, taker: n.taker, what, pay, done, whom: 0 });
    }
    fn settled_with(&mut self, s: Settled) {
        // (where nobody listens, nobody has to be told of all of it: the oldest goes)
        if self.settled.len() >= 400 {
            self.settled.drain(..200);
        }
        self.settled.push(s);
    }

    // ------------------------------------------------------------- whoever reads it

    /// Three times an hour somebody looks at what is waited on. Whoever would have it, or would do it, says so, and goes.
    pub(super) fn readers(&mut self) {
        let slot = (self.clock.t / EVERY).floor() as i64;
        if slot == self.browsed {
            return;
        }
        self.browsed = slot;
        self.go_again();
        let now = self.clock.t;
        let open: Vec<Notice> = self.notices.iter().filter(|n| n.soon && n.taker == 0 && n.to == 0 && now - n.when > 25.0 && now < n.until).cloned().collect();
        if open.is_empty() {
            return;
        }
        for n in open {
            let mut r = Rng::new(hash(self.seed, &[n.id as i64, slot, 0xAD]));
            let towns: Vec<usize> = if n.how == How::Net { (0..self.towns.len()).filter(|t| matches!(self.land.towns[*t].culture, crate::civ::style::METRO | crate::civ::style::KURO) || *t == n.town as usize).collect() } else { vec![n.town as usize] };
            let all: Vec<Id> = towns.iter().flat_map(|t| self.towns[*t].folk.iter().copied()).collect();
            if all.is_empty() {
                continue;
            }
            // (nobody asks everybody: whoever happens to look)
            let mut best: Option<(f32, Id)> = None;
            for _ in 0..40.min(all.len()) {
                let i = *r.pick(&all);
                let Some(k) = self.answers_to(i, &n) else { continue };
                if best.is_none_or(|b| k > b.0) {
                    best = Some((k, i));
                }
            }
            if let Some((k, i)) = best {
                if r.chance((0.10 + 0.5 * k).min(0.75)) && self.take_on(i, n.id).is_ok() {
                    // (they go when they have finished what they are about; but not next week)
                    self.p_mut(i).plan.sort_by_key(|p| p.task != n.id);
                }
            }
        }
    }
    /// Whoever has said that they will, and has nothing of it in mind any more: they have been there, and nobody was in, or a day has come between. Where somebody waits for it a walk for
    /// nothing is no reason to let it be: they go again, a little later.
    fn go_again(&mut self) {
        let now = self.clock.t;
        let lost: Vec<Notice> = self.notices.iter().filter(|n| n.soon && n.taker > PLAYER && now < n.until && self.p(n.taker).alive()).filter(|n| !self.p(n.taker).plan.iter().any(|p| p.task == n.id) && self.errands[n.taker as usize].as_ref().is_none_or(|e| e.task != n.id)).cloned().collect();
        for n in lost {
            if matches!(n.task, Task::Sale { price, .. } if self.p(n.taker).coins < price) {
                // (they have not got the money any more: somebody else may have it)
                if let Some(x) = self.notices.iter_mut().find(|x| x.id == n.id) {
                    x.taker = 0;
                }
                continue;
            }
            let mut v = self.what_it_takes(&n);
            if self.done(&n) && v.len() > 1 {
                // (they have what was wanted, and have only to bring it)
                v.remove(0);
            }
            for i in &mut v {
                i.from = now + HOUR;
            }
            self.p_mut(n.taker).plan.extend(v);
        }
    }
    /// How much somebody would like to have it, or do it, 0..1; nothing, if they would not, or could not, or have not looked.
    pub fn answers_to(&self, i: Id, n: &Notice) -> Option<f32> {
        let q = self.p(i);
        if i <= PLAYER || i == n.by || !q.alive() || q.made() || q.role == Role::Stock || !q.adult(&self.clock) || q.plight.is_some() || q.body.plight() > 0.25 || !q.plan.is_empty() {
            return None;
        }
        if n.how == How::Net && !self.on_the_net(i) {
            return None;
        }
        // (whoever is asleep, or a long way from home, reads nothing; and nobody goes to another country for a loaf)
        if self.errands[i as usize].as_ref().is_none_or(|e| matches!(e.goal, Goal::Sleep | Goal::Explore | Goal::Trade | Goal::Captive)) || self.is_away(i) {
            return None;
        }
        let far = if q.town == n.town { 0.0 } else { let (a, b) = (&self.land.history.places[q.town as usize], &self.land.history.places[n.town as usize]); ((a.x - b.x) as f32).hypot((a.z - b.z) as f32) };
        let like = q.tie(n.by).map_or(0.0, |t| t.like);
        if like < -0.35 {
            return None;
        }
        match n.task {
            Task::Sale { ware, price } => {
                if q.coins < price * 1.25 + 4.0 || far > 900.0 && price < 60.0 || far > 5000.0 {
                    return None;
                }
                match ware {
                    Ware::Thing { item, n: k } => {
                        let d = item::def(item);
                        if matches!(d.kind, What::Weapon(_) | What::Ammo) && !q.adult(&self.clock) {
                            return None;
                        }
                        let fair = self.towns[q.town as usize].market.price(item).max(0.05) * k as f32;
                        let ratio = price / fair;
                        (ratio < 1.35 + 0.3 * like).then(|| (1.35 - ratio + 0.3 * like).clamp(0.05, 1.0) * 0.8)
                    }
                    Ware::Arm { piece } => {
                        let fair = piece.facts().value.max(1.0);
                        (price / fair < 1.15 + 0.3 * like && !self.p(i).goes_armed()).then_some(0.35)
                    }
                    Ware::Android { who } => self.would_have_it(i, who, price).is_ok().then(|| {
                        let worth = self.p(who).droid.as_ref().map_or(1.0, |d| d.worth()).max(1.0);
                        (1.3 - price / worth).clamp(0.08, 1.0) * if q.need.company < 0.5 { 1.0 } else { 0.7 }
                    }),
                }
            }
            t => {
                if far > 0.0 && !matches!(t, Task::Favour | Task::Deliver { .. }) || far > 2500.0 {
                    return None;
                }
                let free = q.post.is_none() || matches!(q.role, Role::Explorer | Role::Hunter | Role::Courier | Role::Wanderer | Role::Trader | Role::Labourer);
                let brave = q.skill(Skill::Fight) > 0.35 || q.ties.iter().any(|t| matches!(n.task, Task::Rescue { who: w } if w == t.who) && t.like > 0.5);
                if matches!(t, Task::Rescue { .. } | Task::Hunt { .. }) && !brave || matches!(t, Task::Work { .. }) && q.post.is_some() {
                    return None;
                }
                let need = 1.0 - (q.coins / 90.0).min(1.0);
                let k = n.pay * (0.8 + need * 0.6 + like * 0.5) / hard(&t).max(1.0) * if free { 1.0 } else { 0.55 };
                (k > 1.0).then(|| ((k - 1.0) * 0.6 + 0.12).min(1.0))
            }
        }
    }

    // ------------------------------------------------------------- over a counter

    /// What stands on the shelves of a house that sells things, and what one asks for it.
    pub fn on_sale(&self, l: (u16, u16)) -> Vec<(u16, u16, f32)> {
        let Some(f) = self.lots.get(&l).filter(|f| super::folk::sells(f.trade)) else { return vec![] };
        let mut v: Vec<(u16, u16, f32)> = vec![];
        for s in f.stock.iter().filter(|s| s.lump.is_none() && s.arms().is_none() && !s.locked()) {
            match v.iter_mut().find(|x| x.0 == s.id) { Some(x) => x.1 += s.n, None => v.push((s.id, s.n, self.shelf_price(l, s))) }
        }
        v
    }
    fn shelf_price(&self, l: (u16, u16), s: &Stack) -> f32 {
        let dear = self.towns[l.0 as usize].market.price(s.id) / s.def().value.max(0.01);
        (s.value() * dear.clamp(0.5, 3.0) * 1.2).max(0.1)
    }
    /// Somebody buys something off the shelf, over the counter, at what it costs: what they have got, and what they paid.
    pub fn off_the_shelf(&mut self, who: Id, l: (u16, u16), item: u16, n: u16) -> Result<(Stack, f32), String> {
        let name = item::def(item).name;
        let Some(f) = self.lots.get(&l).filter(|f| super::folk::sells(f.trade)) else { return Err("Nothing is sold here.".into()) };
        if !self.received(l, self.clock.t) {
            return Err(format!("{} is shut: open {}.", f.name, super::hours::board(f)));
        }
        let Some(k) = f.stock.find(|s| s.id == item && s.lump.is_none() && s.arms().is_none() && !s.locked()) else {
            let has: Vec<String> = self.on_sale(l).into_iter().take(10).map(|x| format!("{} ({:.1})", item::def(x.0).name, x.2)).collect();
            return Err(format!("There is no {name} here. {}", if has.is_empty() { "The shelves are bare.".into() } else { format!("There is: {}.", has.join(", ")) }));
        };
        let s = f.stock.slots[k].clone().expect("just found");
        let one = self.shelf_price(l, &s);
        let n = n.min(s.n).max(1);
        let bill = (one * n as f32 * 10.0).round() / 10.0;
        if self.p(who).coins < bill {
            return Err(format!("That comes to {bill:.1} coins, and you have {:.1}.", self.p(who).coins));
        }
        let mut t = Stack { n, owner: 0, ..s };
        if let Some(back) = { t.trade(); self.p_mut(who).bag.add(t.clone()) } {
            // (there is no pocket for all of it)
            t.n -= back.n.min(t.n);
            if t.n == 0 {
                return Err("You have nowhere to put it.".into());
            }
        }
        let bill = one * t.n as f32;
        self.p_mut(who).coins -= bill;
        if let Some(f) = self.lots.get_mut(&l) {
            f.coins += bill;
            f.took += bill;
            if let Some(s) = &mut f.stock.slots[k] {
                s.n -= t.n.min(s.n);
            }
            if f.stock.slots[k].as_ref().is_some_and(|s| s.n == 0) {
                f.stock.slots[k] = None;
            }
        }
        Ok((t, bill))
    }
    /// Those of them who stand in the window here, and what they cost.
    pub fn in_the_window(&self, l: (u16, u16)) -> Vec<(Id, f32)> {
        self.on_offer(l).into_iter().filter_map(|i| Some((i, self.p(i).droid.as_ref()?.price?))).collect()
    }
    /// Somebody buys one of them who stand here, for themselves, and goes home with it.
    pub fn buys_one_of_them(&mut self, who: Id, l: (u16, u16), whom: Id) -> Result<f32, String> {
        let Some((_, price)) = self.in_the_window(l).into_iter().find(|x| x.0 == whom) else { return Err(format!("{} is not for sale here.", self.p(whom).given)) };
        if self.p(who).made() || !self.p(who).adult(&self.clock) || self.p(who).role == Role::Stock {
            return Err("Nobody would make out papers to you.".into());
        }
        if self.p(who).coins < price {
            return Err(format!("{} costs {price:.0} coins, and you have {:.0}.", self.p(whom).given, self.p(who).coins));
        }
        if !self.received(l, self.clock.t) {
            return Err("They are shut.".into());
        }
        let had = self.p(who).coins;
        let now = self.clock.t;
        self.works.wants.insert(who, super::owners::Want { aim: super::owners::Aim::Buy, whom, seat: None, much: 1.0, coins: price, since: now, tried: 0 });
        match self.about_a_part(who, Some(l)) {
            Some(_) if self.p(whom).droid.as_ref().is_some_and(|d| d.owner == who) => Ok(had - self.p(who).coins),
            _ => {
                self.works.wants.remove(&who);
                Err("Nothing came of it: it is more than you can well spare.".into())
            }
        }
    }
}
/// What a piece of work is worth, to whoever would have to do it.
pub fn hard(t: &Task) -> f32 {
    match t { Task::Rescue { .. } => 60.0, Task::Hunt { n, .. } => 14.0 * *n as f32, Task::Scout { .. } => 30.0, Task::Fetch { item, n } => item::def(*item).value * *n as f32 + 3.0, Task::Work { .. } => 0.0, Task::Return { .. } => 9.0, _ => 6.0 }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;

    /// Somebody of a town who has nothing planned, and is up.
    fn folk(s: &Society, town: u16, not: &[Id]) -> Id {
        s.towns[town as usize].folk.iter().copied().find(|i| { let q = s.p(*i); !not.contains(i) && *i > PLAYER && q.alive() && !q.made() && q.adult(&s.clock) && q.role != Role::Stock && q.home.is_some() && q.plan.is_empty() && q.plight.is_none() }).expect("somebody")
    }

    /// Bread on the board: somebody reads it, says so, comes for it, and the bread and the money have changed hands.
    #[test]
    fn somebody_comes_for_it() {
        let mut s = world(5);
        let to = (s.clock.t / DAY).floor() * DAY + 9.0 * HOUR;
        s.advance(to);
        let by = folk(&s, 0, &[]);
        let bread = item::by_name("loaf of bread").expect("bread");
        s.p_mut(by).bag = Bag::sized(12);
        assert!(s.put_up(by, Ware::Thing { item: bread, n: 4 }, 3.0, "", How::Board).is_err(), "nobody sells what they do not have");
        // (as much of it as is worth coming for, and for a little less than over the counter)
        s.p_mut(by).bag.give(bread, 40);
        let price = (s.towns[0].market.price(bread) * 40.0 * 0.8).round().max(1.0);
        let id = s.put_up(by, Ware::Thing { item: bread, n: 40 }, price, "Bread, baked this morning.", How::Board).expect("it is up");
        assert!(s.notice(id).is_some_and(|n| n.soon && n.pay == 0.0 && n.terms(&s).contains("bread")));
        let had = s.p(by).coins;
        let mut days = 0;
        let mut heard = vec![];
        while s.notice(id).is_some() && days < 40 {
            let t = s.clock.t + 3.0 * HOUR;
            s.advance(t);
            heard.append(&mut s.settled);
            days += 1;
        }
        let x = heard.iter().find(|x| x.id == id).cloned().unwrap_or_else(|| panic!("nobody has come for it, at {price}: {:?}", s.notice(id)));
        assert!(x.done && x.by == by && x.taker > PLAYER && x.pay > 0.0 && x.pay <= price, "{x:?}");
        assert!(s.p(x.taker).journal.iter().any(|n| n.text.starts_with("Bought")) && s.p(by).journal.iter().any(|n| n.text.contains(&format!("for {:.0} coins", x.pay))), "{had}");
    }

    /// One of those who were made, with its papers: it belongs to whoever has paid for it, and knows it.
    #[test]
    fn an_android_goes_with_its_papers() {
        use super::super::made::Draft;
        use crate::droid::{Change, Class};
        let mut s = world(5);
        let to = (s.clock.t / DAY).floor() * DAY + 10.0 * HOUR;
        s.advance(to);
        let by = folk(&s, 0, &[]);
        let buyer = folk(&s, 0, &[by]);
        let (town, culture, at) = (s.p(by).town, s.p(by).culture, s.p(by).at);
        let id = s.make_android(&Draft::new(Class::Nandroid, Role::None, town, culture), at);
        assert!(s.put_up(by, Ware::Android { who: id }, 100.0, "", How::Board).is_err(), "not without papers");
        s.give_android(id, by);
        let n = s.put_up(by, Ware::Android { who: id }, 40.0, "", How::Board).expect("with papers");
        s.p_mut(buyer).coins = 4000.0;
        s.p_mut(buyer).stand = 0.8;
        let t = s.clock.t;
        s.p_mut(buyer).tie_mut(id, t).like = 0.6;
        assert!(s.answers_to(buyer, s.notice(n).expect("up")).is_some_and(|k| k > 0.0));
        s.take_on(buyer, n).expect("it is free");
        assert!(s.p(buyer).plan.iter().any(|p| p.task == n && p.who == by));
        let had = (s.p(by).coins, s.p(buyer).coins);
        assert_eq!(s.close_sale(n), Ok(40.0));
        assert_eq!((s.p(by).coins, s.p(buyer).coins), (had.0 + 40.0, had.1 - 40.0));
        let d = s.p(id).droid.as_ref().expect("made");
        assert!(d.owner == buyer && d.past.iter().any(|p| p.what == Change::Sold && p.by == buyer) && s.notice(n).is_none());
        assert!(s.settled.iter().any(|x| x.id == n && x.done && x.whom == id));
    }

    /// Where nobody waits on anything, nothing is otherwise than it was; and what is on the net is read only by whoever has a handset.
    #[test]
    fn only_whoever_can_read_it() {
        let mut s = world(5);
        let by = folk(&s, 0, &[]);
        let apple = item::by_name("apple").expect("apples");
        s.p_mut(by).bag = Bag::sized(9);
        s.p_mut(by).bag.give(apple, 3);
        s.p_mut(by).bag.take(HANDSET, 9);
        assert!(s.put_up(by, Ware::Thing { item: apple, n: 3 }, 1.0, "", How::Net).is_err());
        s.p_mut(by).bag.give(HANDSET, 1);
        let n = s.put_up(by, Ware::Thing { item: apple, n: 3 }, 1.0, "", How::Net).expect("on the net");
        let to = (s.clock.t / DAY).floor() * DAY + 10.0 * HOUR;
        s.advance(to);
        let o = folk(&s, 0, &[by]);
        s.p_mut(o).coins = 100.0;
        s.p_mut(o).bag.take(HANDSET, 9);
        let q = s.notice(n).cloned();
        if let Some(q) = q.filter(|q| q.taker == 0) {
            assert!(s.answers_to(o, &q).is_none());
            assert!(!s.notices_for(o, Some(0)).iter().any(|x| x.id == n));
            s.p_mut(o).bag.give(HANDSET, 1);
            assert!(s.notices_for(o, Some(3)).iter().any(|x| x.id == n), "from wherever they are");
        }
    }

    #[test]
    fn off_the_shelf_and_paid_for() {
        let mut s = world(5);
        let to = (s.clock.t / DAY).floor() * DAY + 11.0 * HOUR;
        s.advance(to);
        let who = folk(&s, 0, &[]);
        let mut v: Vec<(u16, u16)> = s.lots.keys().copied().filter(|l| l.0 == 0 && !s.on_sale(*l).is_empty() && s.received(*l, s.clock.t)).collect();
        v.sort();
        let l = *v.first().expect("a shop that is open");
        let (item, n, price) = s.on_sale(l)[0];
        s.p_mut(who).bag = Bag::sized(18);
        s.p_mut(who).coins = 0.0;
        assert!(s.off_the_shelf(who, l, item, 1).unwrap_err().contains("coins"));
        s.p_mut(who).coins = 500.0;
        let till = s.lots[&l].coins;
        let (got, bill) = s.off_the_shelf(who, l, item, 1).expect("bought");
        assert!(got.n == 1 && (bill - price).abs() < 0.2 && s.p(who).bag.count(item) == 1 && (s.p(who).coins + bill - 500.0).abs() < 0.01 && s.lots[&l].coins > till, "{n} {bill} {price}");
    }
}
