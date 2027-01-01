//! Letters, and other reasons for taking up a pen.
//!
//! People write when they have something to say that they cannot say aloud: that they are fond of somebody, that they are owed
//! eleven coins, that it was they who had been at the till. They ask somebody to supper, and are there at the hour; they complain to the
//! mayor, and the council hears of it; they draw a friend the way to what they have found. What they write is a `Leaf`: a sheet
//! that is somewhere (`Spot`), in the post, on a door, on the board, in a pocket, and that does something when it is read, to whoever
//! it was meant for. The player can read whatever is not sealed, and be written to like anybody.
//!
//! Notebooks of explorers go the same way: home with whoever wrote them, or to the bookseller's; and those of the ones who did not
//! come home lie where they lie.

use super::folk;
use super::inkwell;
use super::item::{self, *};
use super::mind::Goal;
use super::pen::{Desk, Matter, Page, Paper, Why};
use super::person::{Id, *};
use super::recall::About;
use super::society::*;
use super::talk::compass;
use super::trek::{Sort, Trek};
use crate::civ::arch::{self, *};
use crate::time::{DAY, HOUR};
use serde::{Deserialize, Serialize};

/// Where a sheet of paper has got to.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Spot {
    /// in the post, and there at such a time
    Sent(f64),
    /// for the player, at the board or the post box of a town
    Waiting(u16),
    Door(u16, u16),
    Board(u16),
    With(Id),
    /// out in the open
    Lies([f32; 3]),
    /// for sale
    Shelf(u16, u16),
    /// thrown away, and in somebody's rubbish
    Torn(u16),
}

/// A sheet of paper that says something in particular.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Leaf {
    pub id: u32,
    pub why: Why,
    pub to: Id,
    pub page: Page,
    pub spot: Spot,
    pub until: f64,
    /// by the player
    #[serde(default)]
    pub read: bool,
    /// what it is about, for whoever hears of it by it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub news: Option<Memory>,
    /// coins, where it is about coins
    #[serde(default)]
    pub sum: f32,
    /// it is by one of those who were made, or about one of them
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tin: bool,
}

/// What somebody has on their conscience.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Guilt {
    pub who: Id,
    pub to: Id,
    pub when: f64,
    pub act: Deed,
    pub what: String,
}

/// All of it, as it is put away with the world.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Satchel {
    pub leaves: Vec<Leaf>,
    pub next_leaf: u32,
    #[serde(default)]
    pub guilt: Vec<Guilt>,
    #[serde(default)]
    pub clues: Vec<u16>,
    #[serde(default)]
    pub truths: Vec<u16>,
    #[serde(default)]
    pub dug: Vec<u16>,
    /// torn off a wall, and by whom does not matter
    #[serde(default)]
    pub taken: Vec<u32>,
}

/// A copy with a number from here on is a particular leaf, and not just any letter.
pub const LEAF: u32 = 0x1EAF_0000;
/// So many are kept.
const KEPT: usize = 420;

impl Society {
    pub fn satchel(&self) -> Satchel {
        Satchel { leaves: self.leaves.clone(), next_leaf: self.next_leaf, guilt: self.guilt.clone(), clues: self.clues.clone(), truths: self.truths.clone(), dug: self.dug.clone(), taken: vec![] }
    }
    pub fn unpack(&mut self, b: Satchel) {
        (self.leaves, self.next_leaf, self.guilt, self.clues, self.truths, self.dug) = (b.leaves, b.next_leaf, b.guilt, b.clues, b.truths, b.dug);
    }

    pub fn leaf(&self, id: u32) -> Option<&Leaf> {
        self.leaves.iter().find(|l| l.id == id)
    }
    /// The one that a copy with this number is, if it is one of them.
    pub fn leaf_of(&self, seed: u32, kind: u16) -> Option<&Leaf> {
        if seed & 0xFFFF_0000 != LEAF {
            return None;
        }
        self.leaf(seed - LEAF).filter(|l| l.page.paper.prop() == kind || matches!(kind, crate::world::props::p::LETTER | crate::world::props::p::PINNED_NOTE | crate::world::props::p::BILL))
    }
    /// Put a sheet somewhere, for so many days.
    pub fn leave(&mut self, why: Why, to: Id, page: Page, spot: Spot, days: f64) -> u32 {
        let aside = self.p(page.by).made();
        self.leave_aside(aside, why, to, page, spot, days)
    }
    /// The same for one that is by somebody who was made, or about one of them (`aside`).
    pub(super) fn leave_aside(&mut self, aside: bool, why: Why, to: Id, page: Page, spot: Spot, days: f64) -> u32 {
        // (numbers go round, long after anybody remembers the first. What somebody who was born writes is thrown for with the number it
        // gets: so those who were made have theirs from the upper half, and nobody's next letter reads otherwise for one of them)
        let id = if aside {
            let n = crate::rng::hash(page.by as u64, &[(self.clock.t / HOUR) as i64]) as u32 % 0x7FF0;
            (0..0x7FF0).map(|k| 0x8000 + (n + k) % 0x7FF0).find(|n| !self.leaves.iter().any(|l| l.id == *n)).unwrap_or(0xFFF0)
        } else {
            self.next_leaf = self.next_leaf % 0xFFF0 + 1;
            self.next_leaf
        };
        self.leaves.retain(|l| l.id != id);
        self.leaves.push(Leaf { id, why, to, page, spot, until: self.clock.t + days * DAY, read: false, news: None, sum: 0.0, tin: aside });
        // (as many as that of the one sort, and as many of the other: nobody's letter is cleared away sooner for one of those)
        if self.leaves.iter().filter(|l| l.tin == aside).count() > KEPT {
            let now = self.clock.t;
            let k = (0..self.leaves.len()).filter(|i| self.leaves[*i].tin == aside).min_by(|a, b| { let v = |i: usize| { let l = &self.leaves[i]; (l.to == PLAYER && !l.read) as u8 as f64 * 90.0 + (l.page.paper == Paper::Notebook) as u8 as f64 * 20.0 + (l.until - now) / DAY - matches!(l.spot, Spot::Torn(_)) as u8 as f64 * 9.0 }; v(*a).total_cmp(&v(*b)) }).unwrap_or(0);
            self.leaves.remove(k);
        }
        id
    }
    /// As something one can put in a pocket.
    pub fn leaf_item(&self, id: u32) -> Option<Stack> {
        let l = self.leaf(id)?;
        let mut s = Stack::new(item::goods(l.page.paper.prop()), 1);
        s.text = Some(l.page.bound());
        s.data = LEAF + id;
        s.make = Some([self.p(l.page.by).culture.min(8) as u32, 2, LEAF + id]);
        Some(s)
    }

    // ------------------------------------------------------------- reasons

    /// Something that somebody has on their mind and would sooner write than say, and how much.
    fn reason(&mut self, id: Id) -> Option<(f32, Why, Matter, Spot, Option<Memory>)> {
        let now = self.clock.t;
        let clock = self.clock;
        let q = self.p(id);
        let grown = q.adult(&clock);
        if id <= PLAYER || !q.alive() || q.age(&clock) < 13.0 || q.role == Role::Stock || q.plight.is_some() || !q.body.conscious() || self.leaves.iter().any(|l| l.page.by == id && (q.made() || !l.tin) && now - l.page.when < 3.0 * DAY) {
            return None;
        }
        if q.made() {
            return super::scrawl::reason(self, id);
        }
        let ph = q.nature();
        let t = &ph.temper;
        let town = q.town;
        let ti = town as usize;
        let mut v: Vec<(f32, Why, Matter, Spot, Option<Memory>)> = vec![];
        let post = |s: &Society, to: Id| -> Spot {
            // by the morning in the same town; as long as a cart takes to another
            let far = if s.p(to).town == town { 0.0 } else { let (a, b) = (&s.land.history.places[ti], &s.land.history.places[s.p(to).town as usize]); ((a.x - b.x) as f32).hypot((a.z - b.z) as f32) as f64 / 9000.0 * DAY };
            Spot::Sent(now + 5.0 * HOUR + far)
        };
        let ok = |i: Id| i > 0 && i != id && self.p(i).alive() && self.p(i).role != Role::Stock && (i != PLAYER || self.p(PLAYER).tie(id).is_some() || self.p(id).tie(PLAYER).is_some_and(|t| t.known > 0.1));
        // ---- fond of somebody, and both of an age to be
        if grown {
            if let Some(x) = q.ties.iter().filter(|x| x.love > 0.32 && x.kin != Kin::Spouse && ok(x.who) && self.p(x.who).adult(&clock)).max_by(|a, b| a.love.total_cmp(&b.love)) {
                let o = self.p(x.who);
                if folk::drawn_to(q, o) && !folk::akin(q, o) && q.at_ease_with(x.who) && o.at_ease_with(id) && (q.partner == 0 || q.partner == x.who) {
                    v.push((0.35 + x.love * 0.6 + 0.15 * q.has_tag("shy") as u8 as f32, Why::Love, Matter { to: x.who, ..Default::default() }, post(self, x.who), None));
                }
            }
        }
        // ---- owed something
        if let Some(x) = q.ties.iter().filter(|x| x.debt > 7.0 && ok(x.who)).max_by(|a, b| a.debt.total_cmp(&b.debt)) {
            v.push((0.35 + 0.25 * q.has_tag("greedy") as u8 as f32 + (x.debt / 90.0).min(0.3), Why::Debt, Matter { to: x.who, sum: x.debt.round(), ..Default::default() }, post(self, x.who), None));
        }
        // ---- wants company, of one person in particular
        if grown && !q.made() && (q.need.company < 0.5 || t.extra > 0.5) {
            let lot = self.towns[ti].uses.get(Goal::Drinkup as usize).and_then(|u| u.iter().copied().find(|l| self.lots.get(&(town, *l)).is_some_and(|f| !f.name.is_empty())));
            let friend = q.ties.iter().filter(|x| x.like > 0.4 && ok(x.who) && (self.p(x.who).town == town || x.who == PLAYER) && self.p(x.who).adult(&clock) && !self.p(x.who).made() && self.p(x.who).plan.is_empty()).max_by(|a, b| a.like.total_cmp(&b.like));
            if let (Some(l), Some(x)) = (lot, friend) {
                let n = self.lots[&(town, l)].name.trim_start_matches("The ").trim_start_matches("the ").to_string();
                let inn = if n.contains("'s ") { n } else { format!("the {n}") };
                let hour = [19.0, 19.5, 20.0, 20.5][id as usize % 4];
                let day = if clock.hour() > 11.0 { 1 } else { 0 };
                v.push((0.30 + 0.15 * t.extra.max(0.0) + if x.who == PLAYER { 0.15 } else { 0.0 }, Why::Invite, Matter { to: x.who, inn, hour, day, ..Default::default() }, post(self, x.who), None));
            }
        }
        // ---- has seen something that others ought to know of
        let dire = q.memory.iter().filter(|m| m.sure > 0.6 && now - m.when < 5.0 * DAY && matches!(m.act, Deed::Machine | Deed::Snatched | Deed::Unmasked | Deed::Watched | Deed::Vanished | Deed::Killed | Deed::Nightmare)).max_by(|a, b| a.when.total_cmp(&b.when)).cloned();
        if let Some(m) = &dire {
            let news = self.put_down(m, id);
            let mid = &self.land.history.places[ti];
            let way = q.haunts.iter().filter(|h| h.what == About::Dread).map(|h| format!("{} of here after dark", compass((h.at[0] - mid.x as f32) as i32, (h.at[2] - mid.z as f32) as i32))).next().unwrap_or("out by yourself after dark".into());
            let next = q.home.and_then(|h| (1..5u16).map(|k| h.lot.wrapping_add(k)).find(|l| (*l as usize) < self.land.towns[ti].lots.len() && self.land.stands((town, *l)) && ARCHES[self.drawn((town, *l)) as usize].cat == Cat::Home));
            let spot = match next.filter(|_| t.extra < 0.4) { Some(l) => Spot::Door(town, l), None => Spot::Board(town) };
            v.push((0.55 + 0.2 * q.mood.fear, Why::Warn, Matter { news, way, ..Default::default() }, spot, Some(m.clone())));
        }
        // ---- did something, and nobody knows
        if let Some(g) = self.guilt.iter().filter(|g| g.who == id && ok(g.to)).max_by(|a, b| a.when.total_cmp(&b.when)) {
            let w = 0.10 + 0.55 * q.mood.shame + 0.18 * t.empathy + 0.12 * t.consc + 0.2 * (q.has_tag("honest") || q.has_tag("devout")) as u8 as f32;
            let m = Memory { when: g.when, act: g.act, by: id, to: g.to, place: town, feel: -0.35, sure: 1.0, from: 0, note: g.what.clone() };
            v.push((w, Why::Confess, Matter { to: g.to, news: g.what.clone(), ..Default::default() }, post(self, g.to), Some(m)));
        }
        // ---- cannot find what they need, and is one to say so
        let (g, lack) = self.towns[ti].lack.iter().enumerate().map(|(i, v)| (i, *v)).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, 0.0));
        if grown && !q.made() && q.age(&clock) > 28.0 && lack > 1.5 && self.head_of(ti) != id {
            let said = self.leaves.iter().filter(|l| l.why == Why::Complain && l.spot == Spot::Board(town)).count();
            if said < 2 {
                v.push((0.16 + 0.14 * t.consc.max(0.0) + 0.2 * (q.has_tag("blunt") || q.has_tag("stubborn") || q.has_tag("diligent")) as u8 as f32, Why::Complain, Matter { what: inkwell::grievance(Goal::ALL[g.min(Goal::ALL.len() - 1)]).into(), sum: g as f32, ..Default::default() }, Spot::Board(town), None));
            }
        }
        // ---- owes somebody thanks
        if let Some(m) = q.memory.iter().filter(|m| m.to == id && ok(m.by) && now - m.when < 4.0 * DAY && matches!(m.act, Deed::Saved | Deed::Healed | Deed::Gift | Deed::Kind) && m.feel > 0.25).max_by(|a, b| a.feel.total_cmp(&b.feel)) {
            let news = self.tell_to(m, id, m.by);
            v.push((if m.act == Deed::Saved { 0.9 } else { 0.28 + 0.2 * t.agree }, Why::Thanks, Matter { to: m.by, news, ..Default::default() }, post(self, m.by), None));
        }
        // ---- a friend has lost somebody
        if let Some(x) = q.ties.iter().find(|x| x.like > 0.3 && ok(x.who) && x.who != PLAYER && self.p(x.who).mood.grief > 0.4 && self.p(x.who).home.map(|h| h.lot) != q.home.map(|h| h.lot)) {
            let gone = self.p(x.who).ties.iter().filter(|y| y.who > PLAYER && !self.p(y.who).alive()).max_by(|a, b| (a.like + (a.kin != Kin::None) as u8 as f32).total_cmp(&(b.like + (b.kin != Kin::None) as u8 as f32))).map(|y| self.p(y.who).given.clone());
            if let Some(who) = gone {
                v.push((0.4 + 0.2 * t.empathy, Why::Condole, Matter { to: x.who, who, ..Default::default() }, post(self, x.who), None));
            }
        }
        // ---- somebody of theirs has not come home
        let lost = q.ties.iter().filter(|x| x.who > PLAYER && !matches!(x.kin, Kin::None | Kin::Colleague | Kin::Boss | Kin::Rival | Kin::Ex) && self.p(x.who).role == Role::Stock && self.p(x.who).alive() && q.role != Role::Stock).map(|x| x.who).next();
        if let Some(who) = lost.filter(|w| !self.leaves.iter().any(|l| l.why == Why::Missing && l.page.text.contains(&self.p(*w).name()))) {
            let n = &self.p(who).given;
            v.push((0.6, Why::Missing, Matter { who: self.p(who).name(), place: self.land.history.places[ti].name.clone(), news: format!("{n} went out for {}, and the kettle was still on", ["wood", "water", "a breath of air", "the dog"][who as usize % 4]), ..Default::default() }, Spot::Board(town), None));
        }
        // ---- hates somebody, and has not the courage
        if grown && t.aggro > 0.4 {
            if let Some(x) = q.ties.iter().find(|x| x.like < -0.55 && ok(x.who) && self.p(x.who).adult(&clock) && self.p(x.who).town == town) {
                if let Some(m) = q.memory.iter().find(|m| m.by == x.who && m.act.weigh().0 < -0.1) {
                    // (they do not say who they are, and they do say what it is about)
                    let news = self.tell_to(m, 0, x.who);
                    v.push((0.2 + 0.2 * t.aggro, Why::Threat, Matter { to: x.who, news, ..Default::default() }, post(self, x.who), None));
                }
            }
        }
        // ---- lives beside somebody they cannot stand
        if let (true, Some(h)) = (grown, q.home) {
            if let Some(x) = q.ties.iter().find(|x| x.like < -0.25 && ok(x.who) && x.who != PLAYER && self.p(x.who).home.is_some_and(|k| k.town == h.town && k.lot != h.lot && k.lot.abs_diff(h.lot) < 4)) {
                let l = self.p(x.who).home.expect("just seen").lot;
                let what = ["Your hens have been in my beans", "The noise, at night. You know which noise", "It is your drain, and it is my cellar", "That tree is on my side, and so are its opinions", "You wave at me. Stop it"][(id as usize + l as usize) % 5];
                v.push((0.22, Why::Feud, Matter { to: x.who, what: what.into(), place: format!("number {}", l % 40 + 1), ..Default::default() }, Spot::Door(town, l), None));
            }
        }
        // ---- has found something, and there is one person whom they would tell
        if let Some(f) = self.towns[ti].finds.iter().filter(|f| f.by == id && f.worth > 0.45 && !matches!(f.sort, Sort::People | Sort::Machines | Sort::Rumour) && now - f.t < 25.0 * DAY).max_by(|a, b| a.worth.total_cmp(&b.worth)) {
            let friend = q.ties.iter().filter(|x| x.like > 0.35 && x.trust > 0.1 && ok(x.who)).max_by(|a, b| { let v = |x: &Tie| x.like + x.trust + (x.who == PLAYER) as u8 as f32 * 0.6; v(a).total_cmp(&v(b)) });
            if let Some(x) = friend {
                v.push((0.35 + if x.who == PLAYER { 0.3 } else { 0.0 }, Why::Found, Matter { to: x.who, ..self.matter_of(f, town) }, post(self, x.who), None));
            }
        }
        // ---- and people elsewhere whom one ought to have written to long ago
        if let Some(x) = q.ties.iter().filter(|x| x.who > PLAYER && ok(x.who) && self.p(x.who).town != town && (x.like > 0.25 || matches!(x.kin, Kin::Parent | Kin::Child | Kin::Sibling))).max_by(|a, b| (a.like + a.known).total_cmp(&(b.like + b.known))) {
            let m = q.memory.iter().filter(|m| m.act.weigh().1 >= 0.3 && m.to != x.who && m.by != x.who).max_by(|a, b| a.vivid(now).total_cmp(&b.vivid(now))).cloned();
            v.push((0.26 + 0.1 * t.bond, Why::Chat, Matter { to: x.who, ..Default::default() }, post(self, x.who), m));
        }
        // (what they have to say about those who were made is asked for by itself, `petition`: nobody's letter to anybody else is left unwritten for it)
        let k = (0..v.len()).max_by(|a, b| v[*a].0.total_cmp(&v[*b].0))?;
        Some(v.swap_remove(k))
    }

    /// Write it, and send it, or pin it up.
    pub fn take_up_pen(&mut self, id: Id, why: Why, m: Matter, spot: Spot, news: Option<Memory>) -> u32 {
        // nothing of the kind to or from anybody who is not grown, whoever asks for it
        let clock = self.clock;
        let why = if why == Why::Love && !(self.p(id).adult(&clock) && m.to > 0 && self.p(m.to).adult(&clock)) { Why::Chat } else { why };
        self.next_leaf += 1;
        let page = Desk::of(self, id, self.next_leaf as u64 * 7919 + clock.day() as u64).letter(id, why, &m);
        self.next_leaf -= 1;
        let days = match why { Why::Invite => 1.5, Why::Shut => 0.4, Why::Complain | Why::Warn | Why::Feud => 6.0, Why::Missing => 12.0, Why::Farewell => 10.0, _ => 25.0 };
        let aside = m.tin.is_some() || self.p(id).made();
        let n = self.leave_aside(aside, why, m.to, page, spot, days);
        if let Some(l) = self.leaves.iter_mut().find(|l| l.id == n) {
            (l.news, l.sum) = (news, m.sum);
        }
        self.p_mut(id).practise(Skill::Talk, 0.2);
        let town = self.p(id).town as usize;
        match why {
            // the council reads what is on the board, and it is on their minds that evening
            Why::Complain => {
                let g = m.sum as usize;
                if let Some(v) = self.towns[town].lack.get_mut(g) {
                    *v += 2.0;
                }
                let head = self.head_of(town);
                if head > PLAYER {
                    let (now, n) = (clock.t, self.p(id).name());
                    self.p_mut(head).note(now, format!("A letter on the board, from {n}: {}", m.what), 0.3, vec![id]);
                }
            }
            Why::Confess => {
                // it is off their chest, whatever comes of it
                self.p_mut(id).mood.shame *= 0.45;
                self.guilt.retain(|g| !(g.who == id && g.to == m.to));
            }
            Why::Invite => {
                if m.tin.is_some() {
                    self.asks_to_the_table(id, m.to, &m.inn);
                }
                // whoever asks somebody to supper is there
                if let Some(l) = self.towns[town].uses.get(Goal::Drinkup as usize).and_then(|u| u.iter().copied().find(|l| self.lots.get(&(town as u16, *l)).is_some_and(|f| [&f.name, &f.once].iter().any(|n| !n.is_empty() && n.ends_with(m.inn.trim_start_matches("the ")))))) {
                    let step = Intent { goal: Goal::Drinkup, lot: Some((town as u16, l)), who: 0, hour: m.hour, why: format!("they asked {} to be there", self.p(m.to).given), task: 0, at: None, from: (clock.day() + m.day as i64) as f64 * DAY };
                    self.p_mut(id).plan.push(step);
                }
            }
            _ => {}
        }
        n
    }

    /// For somebody who has been insulted, or is ashamed, and has made up their mind to put it in writing.
    pub(super) fn write_about_it(&mut self, id: Id, to: Id) {
        let town = self.p(id).town;
        let now = self.clock.t;
        let done = self.guilt.iter().find(|g| g.who == id).cloned();
        if let Some(g) = done {
            let m = Memory { when: g.when, act: g.act, by: id, to: g.to, place: town, feel: -0.35, sure: 1.0, from: 0, note: g.what.clone() };
            self.take_up_pen(id, Why::Confess, Matter { to: g.to, news: g.what, ..Default::default() }, Spot::Sent(now + 5.0 * HOUR), Some(m));
            return;
        }
        let what = self.p(id).memory.iter().rev().find(|m| m.to == id && m.act.weigh().0 < 0.0).map(|m| self.tell_to(m, id, to)).unwrap_or("I have been made a fool of, in front of everybody".into());
        let m = Matter { to, what: format!("{}, and I have not forgotten it", super::talk::cap(&what)), place: "the other end of it".into(), ..Default::default() };
        let spot = match self.p(to).home.filter(|h| to > PLAYER && h.town == town) { Some(h) => Spot::Door(town, h.lot), None => Spot::Board(town) };
        self.take_up_pen(id, Why::Feud, m, spot, None);
    }

    // ------------------------------------------------------------- the post

    /// Once an hour: what is due arrives, what has hung long enough comes down, and here and there somebody sharpens a pen.
    pub(super) fn postman(&mut self) {
        let h = (self.clock.t / HOUR) as i64;
        if self.posted >= h {
            return;
        }
        self.posted = h;
        let now = self.clock.t;
        let due: Vec<u32> = self.leaves.iter().filter(|l| matches!(l.spot, Spot::Sent(t) if t <= now)).map(|l| l.id).collect();
        for id in due {
            self.arrives(id);
        }
        for i in 0..self.leaves.len() {
            if self.leaves[i].until > now {
                continue;
            }
            let (id, spot) = (self.leaves[i].id, self.leaves[i].spot);
            match spot {
                Spot::With(w) => {
                    // nobody keeps everything
                    let b = &mut self.p_mut(w).bag;
                    if let Some(k) = b.find(|s| s.data == LEAF + id && s.text.is_some()).filter(|_| w != PLAYER) {
                        b.slots[k] = None;
                    }
                    let town = self.p(w).town;
                    (self.leaves[i].spot, self.leaves[i].until) = (Spot::Torn(town), now + 12.0 * DAY);
                }
                Spot::Shelf(t, l) => {
                    if let Some(f) = self.lots.get_mut(&(t, l)) {
                        if let Some(k) = f.stock.find(|s| s.data == LEAF + id && s.text.is_some()) {
                            f.stock.slots[k] = None;
                        }
                    }
                }
                _ => {}
            }
        }
        self.leaves.retain(|l| l.until > now);
        self.guilt.retain(|g| now - g.when < 30.0 * DAY);
        // ---- who writes tonight
        let hour = self.clock.hour();
        if !(6.5..23.0).contains(&hour) {
            return;
        }
        let me = self.p(PLAYER).at;
        // those to whom something has happened, first
        let mut asked = 0;
        while asked < 4 {
            let Some(i) = self.minded.pop_front() else { break };
            // (one of those who were made takes nobody's turn, and throws its own dice)
            asked += !self.p(i).made() as usize;
            if let Some((w, why, m, spot, news)) = self.reason(i).filter(|r| r.0 > 0.25) {
                self.other_dice(i);
                let yes = self.rng.f32() < w * 1.3;
                self.other_dice(i);
                if yes {
                    self.take_up_pen(i, why, m, spot, news);
                }
            }
            self.puts_it_on_paper(i);
        }
        for ti in 0..self.towns.len() {
            if self.souls(ti) < 6 || self.land.towns[ti].culture >= 9 {
                continue;
            }
            let q = &self.land.history.places[ti];
            let near = (q.x as f32 - me[0]).hypot(q.z as f32 - me[2]) < 1400.0;
            // (elsewhere it is enough that there is some post)
            if !near && (h + ti as i64) % 199 != 0 {
                continue;
            }
            if near && self.rng.chance(0.3) {
                self.lend(ti);
            }
            // (those who were made are asked after everybody else, as often as there are such, and with dice of their own: who else sits
            // down to write tonight is whoever would have if there were none of them)
            let (tin, folk): (Vec<Id>, Vec<Id>) = self.towns[ti].folk.iter().copied().partition(|i| self.p(*i).made());
            let share = tin.len() as f32 / (tin.len() + folk.len()).max(1) as f32;
            if !tin.is_empty() {
                self.write_about_them(&folk, near);
            }
            for (v, k) in [(folk, 1.0), (tin, share)] {
                let Some(one) = v.first().copied() else { continue };
                self.other_dice(one);
                let mut best: Option<(Id, (f32, Why, Matter, Spot, Option<Memory>))> = None;
                for _ in 0..if near { 9 } else { 5 } {
                    if k < 1.0 && !self.rng.chance(k) {
                        continue;
                    }
                    let i = v[self.rng.below(v.len())];
                    if self.live.contains(&i) && self.errands[i as usize].is_none() {
                        continue;
                    }
                    if let Some(r) = self.reason(i) {
                        if best.as_ref().is_none_or(|b| r.0 > b.1 .0) {
                            best = Some((i, r));
                        }
                    }
                }
                if let Some((i, (w, why, m, spot, news))) = best {
                    if self.rng.f32() < if near { w * 0.6 } else { w } {
                        self.take_up_pen(i, why, m, spot, news);
                    }
                }
                self.other_dice(one);
            }
        }
    }

    /// Somebody who has it lets a friend have it who has not. That is remembered, on both sides, and one day there is a letter.
    fn lend(&mut self, ti: usize) {
        // (whoever belongs to somebody has nothing to lend, and is not asked)
        let folk: Vec<Id> = self.mortals(ti).collect();
        let clock = self.clock;
        for _ in 0..4 {
            let i = folk[self.rng.below(folk.len())];
            let q = self.p(i);
            if i <= PLAYER || !q.alive() || !q.adult(&clock) || q.coins < 70.0 || q.role == Role::Stock || q.ties.iter().any(|t| t.debt > 7.0) {
                continue;
            }
            let poor = q.ties.iter().find(|t| t.who > PLAYER && t.like > 0.2 && t.debt == 0.0 && !matches!(t.kin, Kin::Spouse) && self.p(t.who).alive() && !self.p(t.who).made() && self.p(t.who).adult(&clock) && self.p(t.who).town as usize == ti && self.p(t.who).coins < 14.0).map(|t| t.who);
            let Some(o) = poor else { continue };
            let sum = (q.coins * self.rng.range(0.1, 0.25)).clamp(8.0, 60.0).round();
            let now = clock.t;
            self.p_mut(i).coins -= sum;
            self.p_mut(o).coins += sum;
            self.p_mut(i).tie_mut(o, now).debt = sum;
            self.p_mut(o).tie_mut(i, now).debt = -sum;
            let (a, b) = (self.p(i).given.clone(), self.p(o).given.clone());
            self.p_mut(i).note(now, format!("Let {b} have {sum:.0} coins. It will come back, or it will not."), 0.3, vec![o]);
            self.p_mut(o).note(now, format!("{a} let me have {sum:.0} coins. It has to go back."), 0.35, vec![i]);
            return;
        }
    }

    /// Somebody has a letter in their hand. What it does to them.
    fn arrives(&mut self, id: u32) {
        let now = self.clock.t;
        let Some(l) = self.leaf(id).cloned() else { return };
        let (to, by) = (l.to, l.page.by);
        if to == 0 || !self.p(to).alive() || self.p(to).role == Role::Stock && to != PLAYER {
            // returned to nobody
            let town = self.p(by.max(1)).town;
            if let Some(q) = self.leaves.iter_mut().find(|q| q.id == id) {
                (q.spot, q.until) = (Spot::Torn(town), now + 9.0 * DAY);
            }
            return;
        }
        if to == PLAYER {
            // at the board of whatever town they are in, or live in
            let me = self.p(PLAYER);
            let town = self.land.town_at(me.at[0] as i32, me.at[2] as i32).map(|t| t.place).filter(|t| !self.towns[*t as usize].folk.is_empty()).or(me.home.map(|h| h.town)).unwrap_or(me.town);
            if let Some(q) = self.leaves.iter_mut().find(|q| q.id == id) {
                (q.spot, q.until) = (Spot::Waiting(town), now + 30.0 * DAY);
            }
            let place = self.land.history.places[town as usize].name.clone();
            self.ledger.push(format!("There is a letter for you in {place}, at the notice board{}.", if by > PLAYER && self.p(by).tie(PLAYER).is_some_and(|t| t.known > 0.1) { format!(", from {}", self.p(by).given) } else { String::new() }));
            return;
        }
        if by != 0 && self.with_the_watch(by).is_some_and(|c| !c.told) && self.holder(by) == to {
            // (it was written in a cell: `custody`)
            self.hears_where_it_is(to, by, by);
        }
        let from = if by > 0 { self.p(by).given.clone() } else { "nobody who would sign it".into() };
        let clock = self.clock;
        let grown = by > 0 && self.p(to).adult(&clock) && self.p(by).adult(&clock);
        let mut like = 0.03;
        match l.why {
            Why::Love if grown => {
                let (a, b) = (self.p(to), self.p(by));
                let glad = folk::drawn_to(a, b) && !folk::akin(a, b) && a.at_ease_with(by) && a.tie(by).is_none_or(|t| t.like > -0.1);
                let free = a.partner == 0;
                let p = self.p_mut(to);
                if glad && free {
                    p.mood.love = (p.mood.love + 0.25).min(1.0);
                    let t = p.tie_mut(by, now);
                    t.love = (t.love + 0.10).min(1.0);
                    like = 0.06;
                } else {
                    p.mood.surprise = (p.mood.surprise + 0.3).min(1.0);
                    like = 0.0;
                }
            }
            Why::Debt => {
                let q = self.p(to);
                let honest = q.tie(by).map_or(0.0, |t| t.like) + 0.3 * q.nature().temper.consc + 0.3 * q.has_tag("honest") as u8 as f32;
                if q.coins > l.sum * 1.3 && honest > -0.3 {
                    self.p_mut(to).coins -= l.sum;
                    self.p_mut(by).coins += l.sum;
                    self.p_mut(to).tie_mut(by, now).debt = 0.0;
                    let t = self.p_mut(by).tie_mut(to, now);
                    t.debt = 0.0;
                    t.trust = (t.trust + 0.1).min(1.0);
                    let line = format!("{} has paid what was owing.", self.p(to).given);
                    self.p_mut(by).note(now, line, 0.25, vec![to]);
                } else {
                    let p = self.p_mut(to);
                    p.mood.shame = (p.mood.shame + 0.3).min(1.0);
                    like = -0.05;
                }
            }
            Why::Invite => {
                let town = self.p(by).town;
                let step = self.p(by).plan.iter().rev().find(|s| s.goal == Goal::Drinkup && s.lot.is_some()).cloned();
                if let Some(s) = step.filter(|_| self.p(to).town == town && self.p(to).plan.len() < 3) {
                    self.p_mut(to).plan.push(Intent { who: 0, why: format!("{from} asked them to be there"), ..s });
                    like = 0.05;
                }
            }
            Why::Confess => {
                if let Some(m) = &l.news {
                    let soft = 0.12 * self.p(to).nature().temper.agree;
                    self.p_mut(to).remember(Memory { from: by, ..m.clone() });
                    let t = self.p_mut(to).tie_mut(by, now);
                    t.trust = (t.trust - 0.05 + soft).clamp(-1.0, 1.0);
                    like = -0.12 + soft;
                }
            }
            Why::Threat => {
                let p = self.p_mut(to);
                p.mood.fear = (p.mood.fear + 0.35).min(1.0);
                p.need.safety = (p.need.safety - 0.2).max(0.0);
                like = 0.0;
            }
            Why::Condole => {
                let p = self.p_mut(to);
                p.mood.grief *= 0.85;
                like = 0.07;
            }
            Why::Thanks => like = 0.09,
            _ => {}
        }
        if let Some(m) = l.news.filter(|_| matches!(l.why, Why::Chat | Why::Warn)) {
            // news goes by post as well as by mouth. But nobody has seen it who has only read of it, and no watch goes by that alone
            self.hear(to, &Memory { sure: m.sure * 0.3, from: by, ..m }, by);
        }
        let p = self.p_mut(to);
        p.need.company = (p.need.company + 0.08).min(1.0);
        if by > 0 && by != to {
            let t = p.tie_mut(by, now);
            t.like = (t.like + like).clamp(-1.0, 1.0);
            t.known = (t.known + 0.03).min(1.0);
            t.last = now;
        }
        let what = l.page.text.lines().filter(|x| x.len() > 40).nth(0).unwrap_or("").chars().take(150).collect::<String>();
        p.note(now, format!("A letter came from {from}: \"{what}\""), 0.4, vec![by]);
        if self.post_in.len() >= 48 {
            self.post_in.remove(0);
        }
        self.post_in.push((now, by, to, l.page.text.clone()));
        // and they keep it about them for a while
        if let Some(s) = self.leaf_item(id) {
            let held = self.p(to).bag.iter().filter(|s| s.data & 0xFFFF_0000 == LEAF).count();
            let kept = held < 2 && self.p_mut(to).bag.add(s).is_none();
            let town = self.p(to).town;
            let until = now + if kept { 14.0 } else { 9.0 } * DAY;
            if let Some(q) = self.leaves.iter_mut().find(|q| q.id == id) {
                (q.spot, q.until) = (if kept { Spot::With(to) } else { Spot::Torn(town) }, until);
            }
        }
    }

    /// Letters that wait for the player here.
    pub fn letters_for_you(&self, town: u16) -> impl Iterator<Item = &Leaf> {
        self.leaves.iter().filter(move |l| l.to == PLAYER && matches!(l.spot, Spot::Waiting(t) if t == town))
    }
    /// Everything on the board that is not work: letters to the mayor, warnings, people who are missed.
    pub fn on_board(&self, town: u16) -> impl Iterator<Item = &Leaf> {
        self.leaves.iter().filter(move |l| l.spot == Spot::Board(town))
    }

    // ------------------------------------------------------------- notebooks

    /// Somebody has come home with a notebook. The bookseller will have it copied, if there is anything in it; if there is no
    /// bookseller, whoever sells everything else.
    pub fn publish(&mut self, who: Id, home: u16, notes: &[String]) -> Option<u32> {
        if notes.len() < 4 {
            return None;
        }
        let page = self.notebook(who, home, self.clock.t, notes, &[]);
        let n = self.land.towns[home as usize].lots.len() as u16;
        let mut v: Vec<(u8, u16)> = (0..n).filter(|l| self.land.stands((home, *l))).filter_map(|l| {
            let k = match arch::kin(self.drawn((home, l))) { BOOKSHOP => 0, BINDERY => 1, GENERAL => 2, MARKET_HALL | PAWN => 3, INN | TAVERN => 4, _ => return None };
            self.lots.get(&(home, l)).filter(|f| f.owner != 0).map(|_| (k, l))
        }).collect();
        v.sort();
        match v.first().copied() {
            Some((_, l)) => {
                let id = self.leave(Why::Chat, 0, page, Spot::Shelf(home, l), 40.0);
                let s = self.leaf_item(id)?;
                let f = self.lots.get_mut(&(home, l))?;
                // (one shelf for them, and the oldest makes room)
                let had: Vec<usize> = f.stock.slots.iter().enumerate().filter(|(_, x)| x.as_ref().is_some_and(|x| x.id == s.id && x.text.is_some())).map(|x| x.0).collect();
                if had.len() >= 3 {
                    f.stock.slots[had[0]] = None;
                }
                if f.stock.slots.iter().all(|x| x.is_some()) {
                    f.stock.slots.push(None);
                }
                let _ = f.stock.add(s);
                self.p_mut(who).coins += 4.0;
                Some(id)
            }
            None => {
                let id = self.leave(Why::Chat, 0, page, Spot::With(who), 40.0);
                let s = self.leaf_item(id)?;
                let _ = self.p_mut(who).bag.add(s);
                Some(id)
            }
        }
    }
    /// Somebody has not come home. Their notebook lies where they last wrote in it.
    pub(super) fn leave_notebook(&mut self, t: &Trek) {
        if t.notes.len() < 2 {
            return;
        }
        let mut notes = t.notes.clone();
        notes.push(crate::civ::phrase::phrase(&mut self.rng.fork("last line"), inkwell::LAST, &[]));
        notes.push("(The rest is blank.)".into());
        let page = self.notebook(t.lead, t.home, self.clock.t, &notes, &t.finds);
        self.leave(Why::Chat, 0, page, Spot::Lies(t.to), 70.0);
    }

    /// Everything that is told of a place, to somebody who asks: of the quarter one stands in first, then how it began, who came of
    /// it, and what is only said.
    pub fn tales_of(&self, town: u16, at: [f32; 3]) -> Vec<String> {
        let h = &self.land.history;
        let t = &self.land.towns[town as usize];
        let mut v: Vec<String> = t.ward_ix(at[0] as i32, at[2] as i32).and_then(|i| crate::civ::annals::ward_tale(h, t, i)).into_iter().collect();
        if h.places[town as usize].kept() {
            // (it is no secret to those who live in it)
            v.extend(h.lore.secret_of(town).map(|k| format!("{}.", k.truth.trim_end_matches('.'))));
        }
        v.extend(h.lore.founding(town).map(str::to_string));
        v.extend(h.lore.souls_of(town).map(|q| q.text.clone()));
        v.extend(h.lore.legends_of(town).map(str::to_string));
        v
    }
    /// Something in this town that gives away another one, and that the player has not seen yet.
    pub fn clue_here(&self, town: u16) -> Option<(u16, String)> {
        self.land.history.lore.clues_at(town).find(|k| !self.clues.contains(&k.place)).map(|k| (k.place, k.clue.clone()))
    }

    /// The player has read something: what they know now that they did not, in words.
    pub fn learn_from(&mut self, g: &Page) -> Vec<String> {
        let mut v = vec![];
        if g.gives > 0 {
            let id = g.gives - 1;
            let name = self.land.history.places[id as usize].name.clone();
            let there = g.paper == Paper::Plaque;
            if there && !self.truths.contains(&id) {
                self.truths.push(id);
                v.push(format!("Now you know what became of {name}."));
            }
            if !self.clues.contains(&id) {
                self.clues.push(id);
                self.bearings.learn(id, super::bearings::Ken::Told);
                if !there {
                    let spot = self.land.history.lore.secret_of(id).map_or(String::new(), |k| format!(" Something may still lie {}.", k.spot));
                    v.push(format!("{name} is on your map.{spot}"));
                }
            }
        }
        let mut n = 0;
        for f in &g.finds {
            if !self.told.iter().any(|o| o.cell == f.cell && o.sort == f.sort) {
                self.told.push(f.clone());
                n += 1;
            }
            if f.place > 0 {
                self.hear_of(f.place - 1);
            }
        }
        let k = self.told.len().saturating_sub(300);
        self.told.drain(..k);
        if n > 0 {
            v.push(if n == 1 { "You put it on your map.".into() } else { format!("You put {n} things on your map.") });
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;
    use crate::civ::phrase::whole;

    fn two(s: &Society, ok: impl Fn(&Society, Id, Id) -> bool) -> (Id, Id) {
        let c = s.clock;
        s.people.iter().skip(2).filter(|p| p.alive() && !p.made() && p.adult(&c) && p.role != Role::Stock && !s.live.contains(&p.id)).find_map(|p| p.ties.iter().map(|t| t.who).find(|o| *o > PLAYER && s.p(*o).alive() && s.p(*o).adult(&c) && s.p(*o).town == p.town && ok(s, p.id, *o)).map(|o| (p.id, o))).expect("two such people")
    }

    /// There is a reason for every sort of letter, it says what it is about, and it does something to whoever gets it.
    #[test]
    fn people_write_for_a_reason() {
        let mut s = world(5);
        let now = s.clock.t;
        // ---- fond of somebody
        let (a, b) = two(&s, |s, a, b| folk::drawn_to(s.p(a), s.p(b)) && folk::drawn_to(s.p(b), s.p(a)) && !folk::akin(s.p(a), s.p(b)) && s.p(a).partner == 0 && s.p(b).partner == 0);
        s.p_mut(a).memory.clear();
        s.p_mut(a).ties.retain(|t| t.who == b);
        s.p_mut(a).tie_mut(b, now).love = 0.9;
        let (_, why, m, spot, news) = s.reason(a).expect("something to say");
        assert_eq!((why, m.to), (Why::Love, b));
        let love = s.p(b).tie(a).map_or(0.0, |t| t.love);
        let id = s.take_up_pen(a, why, m, spot, news);
        let l = s.leaf(id).expect("a letter").clone();
        eprintln!("{}\n", l.page.text);
        assert!(whole(&l.page.text) && l.page.text.contains(&s.p(b).given) && l.page.text.contains(&s.p(a).given));
        s.clock.t += 6.0 * HOUR;
        s.postman();
        assert!(s.p(b).tie(a).is_some_and(|t| t.love > love) && s.leaf(id).is_some_and(|l| l.spot == Spot::With(b)) && s.p(b).bag.iter().any(|x| x.data == LEAF + id && x.text.is_some()));
        assert!(s.reason(a).is_none(), "one letter at a time");
        // ---- owed money
        let (a, b) = two(&s, |s, a, b| a != b && s.p(b).coins > 60.0 && !s.leaves.iter().any(|l| l.page.by == a));
        s.p_mut(a).ties.retain(|t| t.who == b);
        s.p_mut(a).memory.clear();
        (s.p_mut(a).tie_mut(b, now).love, s.p_mut(a).tie_mut(b, now).debt, s.p_mut(a).need.company) = (0.0, 22.0, 1.0);
        s.p_mut(b).tie_mut(a, now).like = 0.5;
        let had = (s.p(a).coins, s.p(b).coins);
        let id = s.take_up_pen(a, Why::Debt, Matter { to: b, sum: 22.0, ..Default::default() }, Spot::Sent(now), None);
        assert!(s.leaf(id).is_some_and(|l| l.page.text.contains("22 coins") && l.page.must == ["22"]), "{:?}", s.leaf(id));
        s.arrives(id);
        assert_eq!((s.p(a).coins, s.p(b).coins, s.p(a).tie(b).map(|t| t.debt)), (had.0 + 22.0, had.1 - 22.0, Some(0.0)));
        // ---- something on the conscience
        s.guilt.push(Guilt { who: a, to: b, when: now, act: Deed::Stole, what: "I took nine coins out of your till".into() });
        s.write_about_it(a, 0);
        let id = s.next_leaf;
        assert!(s.leaf(id).is_some_and(|l| l.why == Why::Confess && l.page.text.contains("nine coins")) && s.guilt.is_empty());
        s.arrives(id);
        assert!(s.p(b).memory.iter().any(|m| m.act == Deed::Stole && m.by == a), "now they know");
        // ---- something that is not to be had
        let ti = s.p(a).town as usize;
        s.towns[ti].lack = vec![0.0; Goal::ALL.len()];
        s.towns[ti].lack[Goal::Eat as usize] = 5.0;
        let id = s.take_up_pen(a, Why::Complain, Matter { what: inkwell::grievance(Goal::Eat).into(), sum: Goal::Eat as usize as f32, ..Default::default() }, Spot::Board(ti as u16), None);
        assert!(s.towns[ti].lack[Goal::Eat as usize] > 6.5 && s.on_board(ti as u16).any(|l| l.id == id && l.page.text.contains("come home hungry") && l.page.title.contains("mayor")));
    }

    #[test]
    fn nobody_courts_a_child() {
        let mut s = world(5);
        let c = s.clock;
        let kid = s.people.iter().skip(2).find(|p| p.alive() && (13.5..17.0).contains(&p.age(&c))).expect("somebody that age").id;
        let old = s.people.iter().skip(2).find(|p| p.alive() && !p.made() && p.adult(&c)).expect("somebody grown").id;
        for (a, b) in [(kid, old), (old, kid)] {
            s.p_mut(a).ties.clear();
            s.p_mut(a).tie_mut(b, c.t).love = 1.0;
            s.p_mut(a).tie_mut(b, c.t).like = 0.9;
            assert!(s.reason(a).is_none_or(|r| r.1 != Why::Love && r.1 != Why::Threat));
            let id = s.take_up_pen(a, Why::Love, Matter { to: b, ..Default::default() }, Spot::Board(0), None);
            assert_eq!(s.leaf(id).map(|l| l.why), Some(Why::Chat), "it is an ordinary letter or none");
        }
    }

    /// A few days of it: the post goes, boards fill and empty, nobody drowns in paper, and the player is written to.
    #[test]
    fn the_post_goes() {
        let mut s = world(5);
        let town = s.towns.iter().enumerate().max_by_key(|t| t.1.folk.len()).map(|t| t.0).expect("a town");
        let q = s.land.history.places[town].clone();
        s.people[PLAYER as usize].died = None;
        s.people[PLAYER as usize].born = s.clock.t - 30.0 * 48.0 * DAY;
        (s.p_mut(PLAYER).at, s.p_mut(PLAYER).town) = ([q.x as f32, 70.0, q.z as f32], town as u16);
        // somebody has been good to a good many people
        for i in s.towns[town].folk.clone().into_iter().take(150) {
            if s.p(i).adult(&s.clock) {
                let now = s.clock.t;
                s.p_mut(i).tie_mut(PLAYER, now).known = 0.5;
                s.p_mut(i).tie_mut(PLAYER, now).like = 0.6;
                s.p_mut(i).remember(Memory { when: now, act: Deed::Saved, by: PLAYER, to: i, place: town as u16, feel: 0.9, sure: 1.0, from: 0, note: String::new() });
            }
        }
        let mut why = std::collections::BTreeMap::new();
        let mut seen = std::collections::HashSet::new();
        let mut texts = std::collections::HashSet::new();
        for _ in 0..24 * 5 {
            s.advance(s.clock.t + HOUR);
            for l in &s.leaves {
                if seen.insert(l.id) {
                    *why.entry(format!("{:?}", l.why)).or_insert(0) += 1;
                    assert!(whole(&l.page.text) && whole(&l.page.title), "{:?}: {}", l.why, l.page.text);
                    // (a notice about somebody missing that has come down is put up again, and says what it said)
                    assert!(texts.insert(l.page.text.clone()) || l.why == Why::Missing, "written twice: {}", l.page.text);
                    let c = &s.clock;
                    assert!(l.why != Why::Love || s.p(l.page.by).adult(c) && s.p(l.to).adult(c));
                }
            }
        }
        eprintln!("{} sheets in five days: {why:?}; {} still about", seen.len(), s.leaves.len());
        for l in s.leaves.iter().step_by(s.leaves.len() / 5 + 1) {
            eprintln!("\n--- {:?}, {:?}: {}\n{}", l.why, l.spot, l.page.title, l.page.text);
        }
        // (what those who were made write lies in a heap of its own: `Leaf::tin`)
        assert!(seen.len() > 60 && why.len() >= 6 && [false, true].iter().all(|t| s.leaves.iter().filter(|l| l.tin == *t).count() <= KEPT), "{why:?}");
        assert!(s.letters_for_you(town as u16).count() > 0, "nobody has written to the player");
        assert!(s.ledger.iter().any(|l| l.contains("letter for you")));
        // notebooks have come home, and can be bought
        let sold: Vec<&Leaf> = s.leaves.iter().filter(|l| l.page.paper == Paper::Notebook).collect();
        assert!(sold.iter().any(|l| matches!(l.spot, Spot::Shelf(t, k) if s.lots[&(t, k)].stock.iter().any(|x| x.data == LEAF + l.id && x.text.is_some()))), "{} notebooks, none on a shelf", sold.len());
    }
}
