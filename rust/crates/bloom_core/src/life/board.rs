//! Work that somebody wants done: pinned to a board, asked across a counter, or rung
//! through. Whoever does it is paid out of money that was put by when it was asked.

use super::adverts::Ware;
use super::beast;
use super::folk;
use super::item::{self, *};
use super::mind::{Errand, Goal};
use super::person::{Id, *};
use super::society::Society;
use crate::civ::arch::*;
use crate::civ::history::Kind as Size;
use crate::civ::town::SpotKind;
use crate::time::{DAY, HOUR};
use crate::world::map::CELL;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Task {
    Fetch { item: u16, n: u16 },
    /// a letter, into one particular pair of hands
    Deliver { to: Id },
    Hunt { kind: u8, n: u16 },
    Rescue { who: Id },
    Scout { cell: (i32, i32) },
    /// a place at a bench, for as long as both can stand it
    Work { role: Role, lot: (u16, u16), spot: u16 },
    /// anything else; whoever asked says when it is done
    Favour,
    /// one of those who were made, which is not where it belongs: it is to be there again, and nobody else's shadow
    Return { who: Id },
    /// something that whoever asks is selling: whoever takes it on brings the money (`adverts`)
    Sale { ware: Ware, price: f32 },
}

/// How word of it goes out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum How { #[default] Board, Person, Phone, /** wherever anybody has a handset */ Net }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Notice {
    pub id: u32,
    pub by: Id,
    pub town: u16,
    pub task: Task,
    /// put by already
    pub pay: f32,
    pub text: String,
    pub when: f64,
    pub until: f64,
    pub how: How,
    /// asked of one person only; 0 of anyone
    #[serde(default)]
    pub to: Id,
    #[serde(default)]
    pub taker: Id,
    /// what had already been killed when it was taken on
    #[serde(default)]
    pub from: u32,
    /// somebody is waiting for it, and it does not hang there until those with time on their hands come by (`adverts`)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub soon: bool,
}

impl Notice {
    /// What has to be true for the money to change hands, in a few words.
    pub fn terms(&self, s: &Society) -> String {
        match self.task {
            Task::Fetch { item, n } => format!("Bring {}", item::some(n, item::def(item).name)),
            Task::Deliver { to } => format!("Carry a letter to {} in {}", s.p(to).name(), s.land.history.places[s.p(to).town as usize].name),
            Task::Hunt { kind, n } => format!("Put down {}", item::some(n, beast::kind(kind).name)),
            Task::Rescue { who } => format!("Bring {} home from {}", s.p(who).name(), if s.nest_of(who).is_some() { "wherever they are kept" } else { "the machines" }),
            Task::Scout { cell } => {
                let q = &s.land.history.places[self.town as usize];
                format!("Go and see what lies {} of {}", super::talk::compass(cell.0 * 32 - q.x, cell.1 * 32 - q.z), q.name)
            }
            Task::Work { role, .. } => format!("Work as {} {}", if "aeiou".contains(&role.title()[..1]) { "an" } else { "a" }, role.title()),
            Task::Favour => "As asked".into(),
            Task::Return { who } => format!("Bring {} back to {}", s.p(who).given, if self.by != 0 { s.p(self.by).name() } else { "where it belongs".into() }),
            Task::Sale { ware, price } => format!("For sale: {}, for {price:.0} coins", s.ware(&ware)),
        }
    }
}

impl Society {
    pub fn notice(&self, id: u32) -> Option<&Notice> {
        self.notices.iter().find(|n| n.id == id)
    }
    /// Everything pinned up in a town, and everything asked of one person.
    pub fn notices_for(&self, who: Id, town: Option<u16>) -> Vec<&Notice> {
        let net = self.on_the_net(who);
        self.notices.iter().filter(|n| n.taker == who || n.taker == 0 && (n.to == who || n.to == 0 && n.by != who && if n.how == How::Net { net } else { Some(n.town) == town })).collect()
    }

    /// Ask for something to be done. The money leaves the asker's purse now.
    #[allow(clippy::too_many_arguments)]
    pub fn ask_for(&mut self, by: Id, town: u16, task: Task, pay: f32, text: String, how: How, to: Id) -> Option<u32> {
        let pay = pay.max(0.0).round();
        // a business pays from the till, a town from its chest, anyone else from their pocket
        let firm = self.p(by).post.map(|p| (p.town, p.lot)).filter(|l| self.lots.get(l).is_some_and(|f| f.owner == by && f.coins >= pay));
        if let Some(l) = firm {
            self.lots.get_mut(&l)?.coins -= pay;
        } else if matches!(self.p(by).role, Role::Mayor | Role::Ruler | Role::Captain) && self.towns[town as usize].treasury >= pay {
            self.towns[town as usize].treasury -= pay;
        } else if self.p(by).coins >= pay {
            self.p_mut(by).coins -= pay;
        } else {
            return None;
        }
        self.next_notice += 1;
        let id = self.next_notice;
        let now = self.clock.t;
        self.notices.push(Notice { id, by, town, task, pay, text, when: now, until: now + DAY * 6.0, how, to, taker: 0, from: 0, soon: false });
        Some(id)
    }

    /// Say one will do it.
    pub fn take_on(&mut self, who: Id, id: u32) -> Result<(), String> {
        let killed = self.kills.clone();
        let now = self.clock.t;
        let Some(n) = self.notices.iter_mut().find(|n| n.id == id) else { return Err("Somebody has taken that down.".into()) };
        if n.taker != 0 && n.taker != who || n.to != 0 && n.to != who || n.by == who {
            return Err("That is not yours to take.".into());
        }
        n.taker = who;
        n.until = now + DAY * 8.0;
        if let Task::Hunt { kind, .. } = n.task {
            n.from = killed.get(&kind).copied().unwrap_or(0);
        }
        let n = n.clone();
        match n.task {
            Task::Work { role, lot, spot } => {
                let Some(f) = self.lots.get_mut(&lot) else { return Err("The place is gone.".into()) };
                if !f.staff.contains(&who) {
                    f.staff.push(who);
                }
                f.benches.iter_mut().filter(|b| b.0 == spot).for_each(|b| b.1 = who);
                if let Some(old) = self.p(who).post.map(|p| (p.town, p.lot)).filter(|l| *l != lot) {
                    if let Some(f) = self.lots.get_mut(&old) {
                        f.staff.retain(|x| *x != who);
                        f.benches.iter_mut().filter(|b| b.1 == who).for_each(|b| b.1 = 0);
                    }
                }
                let p = self.p_mut(who);
                p.role = role;
                p.post = Some(Post { town: lot.0, lot: lot.1, spot });
                self.pay_for(&n);
            }
            Task::Deliver { to } if who == PLAYER => {
                let mut s = Stack::new(goods(crate::world::props::p::LETTER), 1);
                s.text = Some(format!("To {}, by hand.\n\n{}\n\n{}", self.p(to).name(), n.text, self.p(n.by).given));
                s.data = id;
                let _ = self.p_mut(who).bag.add(s);
            }
            _ => {}
        }
        if who != PLAYER {
            let v = self.what_it_takes(&n);
            self.p_mut(who).plan.extend(v);
        }
        Ok(())
    }
    /// What whoever has said that they will do it has to do for that, one thing after another.
    pub(super) fn what_it_takes(&self, n: &Notice) -> Vec<Intent> {
        let step = |goal, w, lot| Intent { goal, lot, who: w, hour: -1.0, why: "there is money in it".into(), task: n.id, at: None, from: 0.0 };
        match n.task {
            Task::Fetch { .. } => vec![step(Goal::Forage, 0, None), step(Goal::Visit, n.by, None)],
            Task::Deliver { to } => vec![step(Goal::Visit, to, None)],
            Task::Hunt { .. } => vec![step(Goal::Forage, 0, None), step(Goal::Visit, n.by, None)],
            Task::Rescue { .. } | Task::Scout { .. } => vec![step(Goal::Explore, 0, None)],
            Task::Favour => vec![step(Goal::Visit, n.by, None)],
            // (one goes about, and asks, and looks round corners)
            Task::Return { .. } => vec![step(Goal::Stroll, 0, None), step(Goal::Visit, n.by, None)],
            Task::Sale { ware, .. } => vec![Intent { why: format!("to see about {}", self.ware(&ware)), ..step(Goal::Visit, n.by, None) }],
            Task::Work { .. } => vec![],
        }
    }

    /// Has the taker done what was asked?
    pub fn done(&self, n: &Notice) -> bool {
        match n.task {
            Task::Fetch { item, n: k } => self.p(n.taker).bag.count(item) >= k as u32,
            Task::Hunt { kind, n: k } => n.taker == PLAYER && self.kills.get(&kind).copied().unwrap_or(0) >= n.from + k as u32,
            Task::Rescue { who } => self.p(who).alive() && self.p(who).role != Role::Stock,
            Task::Scout { cell } => self.known.contains(&cell),
            Task::Return { who } => self.back_again(who),
            // (the money is there, and so is whoever sells it)
            Task::Sale { ware, price } => self.p(n.taker).coins >= price && self.has_any_of(n.by, &ware) && { let (a, b) = (self.whereabouts(n.taker), self.whereabouts(n.by)); (a[0] - b[0]).hypot(a[2] - b[2]) < 9.0 },
            Task::Deliver { .. } | Task::Work { .. } | Task::Favour => false,
        }
    }

    /// Hand over what was wanted and be paid for it.
    pub fn hand_in(&mut self, id: u32) -> Result<f32, String> {
        let Some(n) = self.notice(id).cloned() else { return Err("That is over and done with.".into()) };
        if matches!(n.task, Task::Sale { .. }) {
            return if self.done(&n) { self.close_sale(id) } else { Err("One goes there, and brings the money.".into()) };
        }
        if n.taker == 0 || !self.done(&n) && !matches!(n.task, Task::Deliver { .. } | Task::Favour) {
            return Err("It isn't done yet.".into());
        }
        if let Task::Fetch { item, n: k } = n.task {
            let got = self.p_mut(n.taker).bag.pull(item, k);
            let shop = self.p(n.by).post.map(|p| (p.town, p.lot)).filter(|l| self.lots.get(l).is_some_and(|f| f.owner == n.by));
            let b = match shop { Some(l) => &mut self.lots.get_mut(&l).expect("just seen").stock, None => &mut self.p_mut(n.by).bag };
            for s in got {
                let _ = b.add(Stack { owner: 0, ..s });
            }
        }
        if let Task::Return { who } = n.task {
            // (somebody who had it all along, and is known to have, has the pleasure of bringing it back, and nothing else)
            let now = self.clock.t;
            if self.p(n.by).memory.iter().any(|m| m.act == Deed::Stole && m.by == n.taker && m.to == n.by && now - m.when < 40.0 * DAY) {
                let given = self.p(who).given.clone();
                self.notices.retain(|x| x.id != n.id);
                self.p_mut(n.by).coins += n.pay;
                self.p_mut(n.by).note(now, format!("{given} is back. So is whoever had {given}, with a hand held out. I looked at the hand."), 0.5, vec![n.taker, who]);
                return Ok(0.0);
            }
        }
        Ok(self.pay_for(&n))
    }
    /// Is one that was gone where it belongs again, and nobody's shadow?
    pub(super) fn back_again(&self, who: Id) -> bool {
        let q = self.p(who);
        let near = |h: Post| { let (e, at) = (self.entry((h.town, h.lot)), self.whereabouts(who)); (e[0] - at[0]).hypot(e[2] - at[2]) < 40.0 };
        q.alive() && super::dealings::gone_with(self, who).is_none() && q.post.or(q.home).is_some_and(near)
    }
    /// It has been brought back by somebody who may never have looked at the board. What was put by for whoever did is theirs.
    pub(super) fn brought_back(&mut self, who: Id, by: Id) -> f32 {
        let Some(n) = self.notices.iter_mut().find(|n| n.task == Task::Return { who } && (n.taker == 0 || n.taker == by) && n.by != by) else { return 0.0 };
        n.taker = by;
        let id = n.id;
        self.hand_in(id).unwrap_or(0.0)
    }

    fn pay_for(&mut self, n: &Notice) -> f32 {
        self.notices.retain(|x| x.id != n.id);
        self.over_with(n, n.pay, true);
        self.p_mut(n.taker).coins += n.pay;
        let now = self.clock.t;
        if n.by != 0 && self.p(n.by).alive() {
            let t = self.p_mut(n.by).tie_mut(n.taker, now);
            t.like = (t.like + 0.12).min(1.0);
            t.trust = (t.trust + 0.16).min(1.0);
            t.known = (t.known + 0.1).min(1.0);
        }
        if n.taker > PLAYER {
            let t = self.p_mut(n.taker).tie_mut(n.by, now);
            t.like = (t.like + 0.05).min(1.0);
        }
        if let Task::Deliver { to } = n.task {
            let feel = Memory { when: now, act: Deed::Kind, by: n.by, to, place: self.p(to).town, feel: 0.35, sure: 1.0, from: n.taker, note: "a letter".into() };
            self.p_mut(to).remember(feel);
            let word = format!("A letter came from {}: \"{}\"", self.p(n.by).given, n.text);
            self.p_mut(to).note(now, word, 0.5, vec![n.by]);
            let t = self.p_mut(to).tie_mut(n.by, now);
            t.like = (t.like + 0.06).min(1.0);
            t.last = now;
        }
        let who = n.taker;
        if !matches!(n.task, Task::Work { .. }) {
            self.deed(Deed::Kind, who, n.by, n.town, None, String::new());
        }
        n.pay
    }

    // ------------------------------------------------------------- people doing it

    /// The next step of whatever somebody has planned, if its hour has come.
    pub fn intend(&mut self, id: Id) -> Option<Errand> {
        let q = self.p(id);
        // (what is for tomorrow does not stand in the way of what is for today)
        let k = q.plan.iter().position(|s| s.from <= self.clock.t)?;
        let s = q.plan[k].clone();
        let n = &q.need;
        // the body comes first
        if n.food < 0.10 || n.water < 0.08 || n.sleep < 0.12 || n.relief < 0.08 || self.towns[q.town as usize].alarm > 0.75 {
            return None;
        }
        let hour = self.clock.hour();
        if s.hour >= 0.0 {
            if (0.4..21.0).contains(&(s.hour - hour).rem_euclid(24.0)) {
                return None;
            }
        } else if !(6.5..22.0).contains(&hour) {
            return None;
        }
        self.p_mut(id).plan.remove(k);
        // (whoever has been made a child since does not keep a grown person's appointments)
        if matches!(s.goal, Goal::Drinkup | Goal::Court | Goal::Revel | Goal::Steal | Goal::Guard) && !self.p(id).adult(&self.clock) {
            return None;
        }
        self.toward(id, &s)
    }

    /// Make an errand of an intention: somewhere in particular, or somebody.
    pub fn toward(&mut self, id: Id, s: &Intent) -> Option<Errand> {
        let now = self.clock.t;
        let at = self.p(id).at;
        let span = |g: Goal| { let (a, b) = g.hours(); (a + (b - a) * 0.6) as f64 * HOUR };
        if let Some(to) = s.at {
            let arrive = now + self.journey(id, at, to, s.goal, false);
            return Some(Errand { goal: s.goal, lot: None, spot: u16::MAX, with: 0, set_out: now, arrive, until: arrive + 8.5 * HOUR, from: at, to, why: s.why.clone(), task: 0, haste: false });
        }
        let mut e = if s.who != 0 && s.who != id && self.p(s.who).alive() {
            let to = if s.who == PLAYER { self.p(PLAYER).at } else { self.whereabouts(s.who) };
            let lot = self.errands.get(s.who as usize).and_then(|e| e.as_ref()).filter(|e| e.arrive <= now && s.who != PLAYER).and_then(|e| e.lot);
            let goal = match s.goal { Goal::Chat | Goal::Visit | Goal::Court | Goal::Drinkup | Goal::Fun | Goal::Stroll | Goal::Eat => s.goal, _ => Goal::Chat };
            let arrive = now + self.journey(id, at, to, goal, false);
            Errand { goal, lot, spot: u16::MAX, with: s.who, set_out: now, arrive, until: self.last_orders_at(id, goal, lot, arrive, arrive + span(goal)), from: at, to, why: s.why.clone(), task: s.task, haste: false }
        } else if let Some(l) = s.lot.filter(|l| self.land.towns.get(l.0 as usize).is_some_and(|t| t.lots.len() > l.1 as usize)) {
            let own = self.p(id).post.filter(|p| (p.town, p.lot) == l && s.goal == Goal::Work).map(|p| p.spot);
            let spot = own.unwrap_or_else(|| self.seat(l));
            let to = self.spot(l, spot).map_or_else(|| self.entry(l), |s| s.at);
            let arrive = now + self.journey(id, at, to, s.goal, false);
            Errand { goal: s.goal, lot: Some(l), spot, with: 0, set_out: now, arrive, until: self.last_orders_at(id, s.goal, Some(l), arrive, arrive + span(s.goal)), from: at, to, why: s.why.clone(), task: s.task, haste: false }
        } else {
            let mut e = self.arrange(id, s.goal, &s.why)?;
            e.task = s.task;
            e
        };
        // some errands know where they are bound
        let goal = match self.notice(s.task).map(|n| n.task) {
            Some(Task::Scout { cell }) if e.goal == Goal::Explore => Some(((cell.0 as f32 + 0.5) * CELL as f32, (cell.1 as f32 + 0.5) * CELL as f32)),
            Some(Task::Rescue { who }) if e.goal == Goal::Explore => { let q = &self.land.history.places[self.p(who).town as usize]; Some((q.x as f32, q.z as f32)) }
            _ => None,
        };
        if let Some((x, z)) = goal {
            e.to = [x, self.land.level(x, z), z];
            e.lot = None;
            e.arrive = now + self.journey(id, at, e.to, e.goal, false);
            e.until = e.arrive + self.rng.range(2.0, 6.0) as f64 * HOUR;
        }
        Some(e)
    }

    /// An errand that answered a notice is over: see what came of it.
    pub fn answer(&mut self, id: Id, e: &Errand) {
        let Some(n) = self.notice(e.task).cloned().filter(|n| n.taker == id) else { return };
        let q = self.p(id);
        let skill = q.skill(Skill::Endure).max(q.skill(Skill::Trade));
        let give_up = |s: &mut Society| {
            if let Some(n) = s.notices.iter_mut().find(|x| x.id == e.task) {
                n.taker = 0;
            }
            s.p_mut(id).plan.retain(|p| p.task != e.task);
        };
        match n.task {
            // (they have been, and seen it, and have it; or whatever stood in the way)
            Task::Sale { .. } => { let _ = self.close_sale(n.id); }
            Task::Fetch { item, n: k } if e.goal == Goal::Forage => {
                let short = (k as u32).saturating_sub(self.p(id).bag.count(item)) as u16;
                if short == 0 {
                    return;
                }
                // bought if anyone has it and the sum still makes sense, found if not
                let town = self.p(id).town;
                let from = self.lots.iter().filter(|(l, f)| l.0 == town && f.owner != n.by && f.stock.count(item) >= short as u32).map(|(l, _)| *l).min();
                let bill = item::def(item).value * 1.2 * short as f32;
                if let Some(l) = from.filter(|_| bill < n.pay && self.p(id).coins >= bill) {
                    let f = self.lots.get_mut(&l).expect("just found");
                    let got = f.stock.pull(item, short);
                    f.coins += bill;
                    self.p_mut(id).coins -= bill;
                    for s in got {
                        let _ = self.p_mut(id).bag.add(s);
                    }
                } else if self.rng.chance(0.30 + 0.55 * skill) {
                    let p = self.p_mut(id);
                    p.bag.give(item, short);
                    if item::class_of(item).is_some() {
                        // (a board from before there were gunsmiths may still ask for a knife. The one they find is one in
                        // particular all the same)
                        let (culture, good, n) = (p.culture, p.class(), crate::rng::hash(p.genome.dev, &[e.task as i64, 0x01D]));
                        super::armoury::christen_all(&mut p.bag, culture, good, n);
                    }
                } else {
                    give_up(self);
                }
            }
            Task::Hunt { .. } if e.goal == Goal::Forage => {
                // (and by what they have to do it with)
                let odds = (0.14 + 0.24 * self.strength(id)).min(0.92);
                self.spend_rounds(id, 8);
                if self.rng.chance(odds) {
                    self.p_mut(id).practise(Skill::Fight, 1.5);
                    self.pay_for(&n);
                    self.p_mut(id).plan.retain(|p| p.task != e.task);
                } else {
                    let force = self.rng.range(10.0, 34.0);
                    let hit = self.people[id as usize].hurt(super::med::Part::ForeArmL, How2::Point, force, 0.1, &mut self.rng);
                    give_up(self);
                    if hit.killed {
                        self.die(id, "a hunt that went badly", 0);
                    }
                }
            }
            // (whoever is home already, because somebody else was there first, does not have to be fetched)
            Task::Rescue { who } if self.p(who).role != Role::Stock || !self.p(who).alive() => give_up(self),
            Task::Rescue { who } => {
                let odds = 0.06 + 0.16 * self.strength(id).min(3.2) + 0.15 * self.p(id).skill(Skill::Stealth) + if e.with > 1 { 0.12 } else { 0.0 };
                // (out of a cage, or off a hook, is one thing; whoever has been closed into something has to be undone first, and that takes its time)
                let odds = odds * if self.nest_of(who).is_some_and(|n| n.way_out_for(who) != super::nest::touch::Way::Now) { 0.6 } else { 1.0 };
                let works = self.p(who).town;
                if self.rng.chance(odds) {
                    self.free(who, id);
                    self.pay_for(&n);
                } else {
                    give_up(self);
                    if self.rng.chance(0.35) {
                        if self.nest(works).is_some() { self.is_found_in_there(works, id); } else { self.seize(id, works); }
                    }
                }
            }
            Task::Scout { cell } => {
                self.known.insert(cell);
                self.pay_for(&n);
            }
            Task::Return { who } if e.goal == Goal::Stroll => {
                // whoever goes about asking comes across it, or does not. (Nobody takes it out of the traveller's hands who has only been
                // round the houses, nor from before their eyes)
                let mut r = crate::rng::Rng::new(crate::rng::hash(self.seed, &[id as i64, who as i64, self.clock.t as i64, 0x2E7]));
                let out = self.live.contains(&who) || super::dealings::gone_with(self, who) == Some(PLAYER);
                let odds = 0.12 + 0.3 * skill + if self.p(who).town == self.p(id).town { 0.15 } else { 0.0 };
                if self.back_again(who) {
                    self.pay_for(&n);
                } else if !out && self.p(who).alive() && r.chance(odds) {
                    self.p_mut(who).follows = 0;
                    self.brings(id, who, Some(super::berth::Bear::Return(self.p(who).droid.as_ref().map_or(0, |d| d.owner))), &mut r);
                    self.pay_for(&n);
                } else {
                    give_up(self);
                }
            }
            Task::Deliver { .. } if e.goal != Goal::Forage => { self.pay_for(&n); }
            Task::Fetch { .. } | Task::Hunt { .. } if e.with == n.by && self.done(&n) => { let _ = self.hand_in(n.id); }
            _ => {}
        }
    }

    // ------------------------------------------------------------- the board itself

    /// Once a day: what has gone stale comes down, and what the town lacks goes up.
    pub fn pin_up(&mut self, ti: u16) {
        let now = self.clock.t;
        let clock = self.clock;
        for n in std::mem::take(&mut self.notices) {
            let over = now > n.until || !self.p(n.by).alive() || n.taker > PLAYER && !self.p(n.taker).alive();
            let moot = match n.task { Task::Rescue { who } => !self.p(who).alive() || n.taker == 0 && self.p(who).role != Role::Stock, Task::Deliver { to } => !self.p(to).alive(), Task::Return { who } => !self.p(who).alive() || n.taker == 0 && self.back_again(who), Task::Sale { ware, .. } => !self.has_any_of(n.by, &ware), _ => false };
            if n.town == ti && (over || moot) {
                self.p_mut(n.by).coins += n.pay;
                if n.taker > PLAYER {
                    self.p_mut(n.taker).plan.retain(|p| p.task != n.id);
                }
                self.over_with(&n, 0.0, false);
            } else {
                self.notices.push(n);
            }
        }
        let folk: Vec<Id> = self.mortals(ti as usize).collect();
        if folk.len() < 14 {
            return;
        }
        let room = 5usize.saturating_sub(self.notices.iter().filter(|n| n.town == ti && n.to == 0).count());
        let mut made = 0;
        // ---- somebody is missing, and somebody is missing them
        for id in &folk {
            if made >= room {
                break;
            }
            let q = self.p(*id);
            if q.coins < 12.0 || !q.adult(&clock) {
                continue;
            }
            let lost = q.ties.iter().filter(|t| t.who > PLAYER && (t.like > 0.45 || !matches!(t.kin, Kin::None | Kin::Colleague | Kin::Boss | Kin::Rival | Kin::Ex))).map(|t| t.who).find(|w| self.p(*w).role == Role::Stock && self.p(*w).alive() && !self.notices.iter().any(|n| n.task == Task::Rescue { who: *w }));
            if let Some(who) = lost {
                let pay = (q.coins * 0.8).clamp(12.0, 260.0);
                let [he, him, ..] = self.p(who).spoken_of();
                let text = if self.nest_of(who).is_some() { format!("{} All I have to whoever brings {him} back.", self.who_has_them(*id, who)) } else { format!("The machines have {}. {} is somewhere in that place, I know it. All I have to whoever brings {him} back.", self.p(who).given, super::talk::cap(he)) };
                made += self.ask_for(*id, ti, Task::Rescue { who }, pay, text, How::Board, 0).is_some() as usize;
                if self.rng.chance(0.5) {
                    break;
                }
            }
        }
        // ---- shelves that are nearly bare
        let mut shops: Vec<(u16, u16)> = self.lots.iter().filter(|(l, f)| l.0 == ti && f.owner > PLAYER && folk::sells(f.trade) && f.coins > 30.0).map(|(l, _)| *l).collect();
        shops.sort();
        self.rng.shuffle(&mut shops);
        let shelves = self.notices.iter().filter(|n| n.town == ti && matches!(n.task, Task::Fetch { .. })).count();
        for l in shops.into_iter().take(2usize.saturating_sub(shelves / 2)) {
            if made + 1 >= room {
                break;
            }
            let f = &self.lots[&l];
            let (by, trade, purse) = (f.owner, f.trade, f.coins);
            let short: Vec<u16> = folk::wares(trade).iter().filter_map(|(n, _)| item::by_name(n)).filter(|i| f.stock.count(*i) < 2 && item::def(*i).value < 40.0).collect();
            if short.is_empty() {
                continue;
            }
            let item = *self.rng.pick(&short);
            let d = item::def(item);
            let n = ((18.0 / d.value.max(0.4)) as u16).clamp(1, 10).min(d.stack.max(1));
            let pay = (d.value * n as f32 * 1.7 + 4.0).min(purse * 0.5);
            let text = self.rng.pick(&["We have run out again and the carter is no use to me. I need {n}.", "Wanted: {n}, good ones. Ask at {f}.", "I will take {n} off anybody who has them, no questions.", "If you are passing the right sort of place, bring me {n}. I'll make it worth the walk."]).replace("{n}", &item::some(n, d.name)).replace("{f}", &self.lots[&l].name);
            made += self.ask_for(by, ti, Task::Fetch { item, n }, pay, text, How::Board, 0).is_some() as usize;
        }
        // ---- something has been at the animals
        let mut raided = self.culled.iter().filter(|(l, _)| l.0 == ti).map(|(l, _)| self.lots.get(l).map_or(0, |f| f.owner)).find(|o| *o > PLAYER);
        if raided.is_none() && self.rng.chance(0.12) {
            raided = folk.iter().copied().find(|i| matches!(self.p(*i).role, Role::Farmer | Role::Herder) && self.p(*i).coins > 45.0);
        }
        if let Some(by) = raided.filter(|_| made < room && !self.notices.iter().any(|n| n.town == ti && matches!(n.task, Task::Hunt { .. }))) {
            // whoever lives round here and does that sort of thing
            let land = self.land.clone();
            let home = &land.history.places[ti as usize];
            let kind = beast::web::nuisance(&land.map, &self.wild, home.x as f32, home.z as f32, &mut self.rng).unwrap_or(beast::WOLF);
            let q = beast::kind(kind);
            let n = if q.herd.1 > 2 { 3 } else if q.hp > 60.0 { 1 } else { 2 };
            let text = if beast::nature(kind).meat() {
                format!("Something has been at my animals and the prints say {}. I want it seen to before there is nothing left to feed.", q.name)
            } else {
                format!("Something has been in my field every night this week and it is {}. I grow it to eat it myself.", q.name)
            };
            let pay = 22.0 + self.rng.range(0.0, 20.0) + q.hp * q.bold * 0.25;
            made += self.ask_for(by, ti, Task::Hunt { kind, n }, pay, text, How::Board, 0).is_some() as usize;
        }
        // ---- people elsewhere who are thought of
        if made < room && self.rng.chance(0.6) {
            let who = folk.iter().copied().filter(|i| self.p(*i).coins > 14.0).find_map(|i| self.p(i).ties.iter().filter(|t| t.who > PLAYER && (t.like > 0.2 || matches!(t.kin, Kin::Parent | Kin::Child | Kin::Sibling))).map(|t| t.who).find(|w| self.p(*w).alive() && self.p(*w).town != ti && self.p(*w).role != Role::Stock && !self.towns[self.p(*w).town as usize].folk.is_empty()).map(|w| (i, w)));
            // or a word between two shops in the same line
            let who = who.or_else(|| {
                let here = &self.land.history.places[ti as usize];
                let next = self.land.history.living().filter(|p| p.id != ti && self.souls(p.id as usize) > 10 && !p.kind.theirs()).min_by_key(|p| (p.x - here.x).pow(2) + (p.z - here.z).pow(2))?.id;
                let by = folk.iter().copied().find(|i| self.p(*i).coins > 24.0 && self.p(*i).post.is_some_and(|p| self.lots.get(&(p.town, p.lot)).is_some_and(|f| f.owner == *i)))?;
                let to = self.mortals(next as usize).find(|i| self.p(*i).role == self.p(by).role).or_else(|| self.mortals(next as usize).find(|i| self.p(*i).adult(&clock)))?;
                Some((by, to))
            });
            if let Some((by, to)) = who {
                let (a, b) = (self.land.history.places[ti as usize].clone(), self.land.history.places[self.p(to).town as usize].clone());
                let far = ((a.x - b.x) as f32).hypot((a.z - b.z) as f32);
                let text = self.rng.pick(&["I should have written sooner. Come home when you can.", "We are well. Are you? The post takes a month and I cannot wait a month.", "Do not believe what they told you about me.", "Somebody asks after you every night. Put them out of it.", "The same terms as last year, if you will have them. Send word by whoever brings this."]).to_string();
                made += self.ask_for(by, ti, Task::Deliver { to }, (6.0 + far / 160.0).min(self.p(by).coins * 0.7), text, How::Board, 0).is_some() as usize;
            }
        }
        // ---- the seat wants to know what is out there
        let seat = folk.iter().copied().find(|i| matches!(self.p(*i).role, Role::Mayor | Role::Ruler));
        if let Some(by) = seat.filter(|_| made < room && self.towns[ti as usize].treasury > 120.0 && !self.notices.iter().any(|n| n.town == ti && matches!(n.task, Task::Scout { .. }))) {
            if let Some((cell, _)) = self.frontier(by) {
                let text = "The map stops too close to our own doors. Walk out, look, come back, and say honestly what you saw.".to_string();
                let pay = 30.0 + self.rng.range(0.0, 25.0);
                self.ask_for(by, ti, Task::Scout { cell }, pay, text, How::Board, 0);
            }
        }
        self.look_for_work(ti, &folk);
    }

    /// Those with time and no money read the board, but not the day it goes up.
    fn look_for_work(&mut self, ti: u16, folk: &[Id]) {
        let now = self.clock.t;
        let clock = self.clock;
        let open: Vec<u32> = self.notices.iter().filter(|n| n.town == ti && n.taker == 0 && n.to == 0 && !n.soon && now - n.when > DAY * 1.5).map(|n| n.id).collect();
        if open.is_empty() {
            return;
        }
        let mut able: Vec<Id> = folk.iter().copied().filter(|i| {
            let q = self.p(*i);
            let free = q.post.is_none() || matches!(q.role, Role::Explorer | Role::Hunter | Role::Courier | Role::Wanderer | Role::Trader);
            q.adult(&clock) && free && q.plan.is_empty() && !self.live.contains(i) && q.role != Role::Stock && (q.coins < 60.0 || q.has_tag("adventurous") || q.has_tag("greedy")) && q.body.plight() < 0.2
        }).collect();
        self.rng.shuffle(&mut able);
        for (who, id) in able.into_iter().zip(open).take(2) {
            let Some(n) = self.notice(id) else { continue };
            // nobody walks into the Works lightly
            let brave = self.p(who).skill(Skill::Fight) > 0.35 || self.p(who).ties.iter().any(|t| matches!(n.task, Task::Rescue { who: w } if w == t.who) && t.like > 0.5);
            if matches!(n.task, Task::Rescue { .. } | Task::Hunt { .. }) && !brave || n.by == who {
                continue;
            }
            let _ = self.take_on(who, id);
        }
    }

    /// An empty bench at a going concern, for whoever is offered it.
    pub fn opening(&self, l: (u16, u16)) -> Option<(u16, Role)> {
        let f = self.lots.get(&l)?;
        let t = self.land.towns.get(l.0 as usize)?;
        if t.place != l.0 || self.land.history.places[l.0 as usize].kind.theirs() {
            return None;
        }
        t.lots.get(l.1 as usize)?.spots.iter().enumerate().find_map(|(i, s)| match s.what {
            SpotKind::Bench(b) if f.benches.iter().all(|x| x.0 != i as u16 || x.1 == 0) => {
                let r = folk::role_at(b, f.trade);
                (r != Role::None && ARCHES[f.trade as usize].cat != Cat::Home).then_some((i as u16, r))
            }
            _ => None,
        })
    }
}
use super::item::How as How2;

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;

    /// What was said for tomorrow evening is not done today, and does not stand in the way of what is for today.
    #[test]
    fn tomorrow_is_tomorrow() {
        let mut s = world(5);
        let id = (20..4000).find(|i| s.p(*i).alive() && !s.p(*i).made() && s.p(*i).adult(&s.clock) && s.p(*i).home.is_some() && s.p(*i).plan.is_empty() && s.p(*i).plight.is_none()).expect("somebody");
        let day = (s.clock.t / crate::time::DAY).floor() * crate::time::DAY;
        s.advance(day + 19.6 * HOUR);
        s.p_mut(id).need = Default::default();
        let to = s.p(id).at;
        let step = |why: &str, from: f64| Intent { goal: Goal::Chat, lot: None, who: 0, hour: 19.5, why: why.into(), task: 0, at: Some(to), from };
        s.p_mut(id).plan = vec![step("tomorrow", day + crate::time::DAY), step("today", 0.0)];
        assert_eq!(s.intend(id).map(|e| e.why), Some("today".to_string()));
        assert!(s.intend(id).is_none() && s.p(id).plan.len() == 1, "the evening before");
        s.clock.t += crate::time::DAY;
        assert_eq!(s.intend(id).map(|e| e.why), Some("tomorrow".to_string()));
    }

    #[test]
    fn asked_for_done_and_paid() {
        let mut s = world(5);
        let ti = (0..s.towns.len()).max_by_key(|t| s.towns[*t].folk.len()).expect("a town") as u16;
        s.p_mut(PLAYER).town = ti;
        let by = s.towns[ti as usize].folk.iter().copied().find(|i| !s.p(*i).made() && s.p(*i).coins > 40.0 && s.p(*i).post.is_none() && s.p(*i).adult(&s.clock)).expect("somebody with money");
        let had = s.p(by).coins;
        let apple = item::by_name("apple").expect("apples");
        let id = s.ask_for(by, ti, Task::Fetch { item: apple, n: 3 }, 9.0, "apples".into(), How::Board, 0).expect("asked");
        assert_eq!(s.p(by).coins, had - 9.0, "the money is put by");
        assert!(s.hand_in(id).is_err());
        s.take_on(PLAYER, id).expect("taken");
        assert!(s.take_on(by, id).is_err());
        assert!(s.hand_in(id).is_err(), "not without apples");
        s.p_mut(PLAYER).bag = Bag::sized(9);
        s.p_mut(PLAYER).bag.give(apple, 4);
        let purse = s.p(PLAYER).coins;
        assert_eq!(s.hand_in(id), Ok(9.0));
        assert_eq!((s.p(PLAYER).coins, s.p(PLAYER).bag.count(apple)), (purse + 9.0, 1));
        assert!(s.p(by).tie(PLAYER).expect("remembered").like > 0.1 && s.notice(id).is_none());
    }

    #[test]
    fn towns_put_up_work_and_people_do_it() {
        let mut s = world(5);
        // machines have taken a few people that others will miss
        for ti in 0..3u16 {
            let w = s.land.history.places.iter().find(|p| p.kind == Size::Works).expect("a works").id;
            s.raid(w, ti);
        }
        let (mut put, mut kinds) = (rustc_hash::FxHashSet::default(), std::collections::BTreeMap::new());
        let mut paid = 0;
        for d in 0..9 {
            let before: Vec<(u32, Id)> = s.notices.iter().map(|n| (n.id, n.taker)).collect();
            let to = s.clock.t + DAY;
            s.advance(to);
            for n in &s.notices {
                if put.insert(n.id) {
                    *kinds.entry(format!("{:?}", n.task).split_whitespace().next().unwrap_or("").to_string()).or_insert(0) += 1;
                }
            }
            paid += before.iter().filter(|b| b.1 != 0 && s.notice(b.0).is_none()).count();
            if d == 8 {
                for n in s.notices.iter().step_by(s.notices.len() / 6 + 1) {
                    eprintln!("  {} — {} ({:.0} coins, {})", n.terms(&s), n.text, n.pay, s.p(n.by).name());
                }
            }
        }
        eprintln!("{} notices in nine days {kinds:?}, {paid} of those taken were settled", put.len());
        assert!(put.len() > 60 && kinds.len() >= 4, "{kinds:?}");
        assert!(paid > 10, "{paid}");
        assert!(s.notices.iter().all(|n| s.p(n.by).alive() && n.pay >= 0.0));
    }

    /// What a board from before there were gunsmiths still asks for, a knife, is found somewhere, and is one knife in
    /// particular like all the others.
    #[test]
    fn a_knife_off_an_old_board() {
        let mut s = world(5);
        let ti = (0..s.towns.len()).max_by_key(|t| s.towns[*t].folk.len()).expect("a town") as u16;
        let two: Vec<Id> = s.towns[ti as usize].folk.iter().copied().filter(|i| !s.p(*i).made() && s.p(*i).coins > 40.0 && s.p(*i).post.is_none() && s.p(*i).adult(&s.clock)).take(2).collect();
        let (by, who) = (two[0], two[1]);
        for l in s.lots.values_mut() {
            l.stock.slots.iter_mut().filter(|s| s.as_ref().is_some_and(|s| s.id == KNIFE)).for_each(|s| *s = None);
        }
        (s.p_mut(by).bag, s.p_mut(who).bag) = (Bag::sized(9), Bag::sized(9));
        let id = s.ask_for(by, ti, Task::Fetch { item: KNIFE, n: 1 }, 9.0, "a knife".into(), How::Board, 0).expect("asked");
        let (now, at) = (s.clock.t, s.p(who).at);
        let e = Errand { goal: Goal::Forage, lot: None, spot: u16::MAX, with: 0, set_out: now, arrive: now, until: now, from: at, to: at, why: String::new(), task: id, haste: false };
        for _ in 0..30 {
            if s.p(who).bag.count(KNIFE) == 0 {
                let _ = s.take_on(who, id);
                s.answer(who, &e);
            }
        }
        let p = s.p(who).bag.iter().find(|s| s.id == KNIFE).expect("thirty times out, and no knife").piece;
        assert!(p.is_some_and(|p| p.class == Class::Knife));
        assert_eq!(s.hand_in(id), Ok(9.0));
        assert!(s.p(by).bag.iter().any(|s| s.piece == p) && s.p(who).bag.count(KNIFE) == 0);
    }
}
