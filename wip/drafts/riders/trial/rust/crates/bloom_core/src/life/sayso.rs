//! On whose say-so.
//!
//! One of them belongs to somebody. That somebody is married, and has a grown daughter under the same roof; or it is a shop that has the
//! papers, and there are two people in the shop who come in at nine. All of them may tell it what to do, and nobody has ever told them
//! that they may. How far the word of each of them goes is looked up in one place ([`Society::rank_with`]). What there is to say to
//! one, over and above a job about the house (`chores`), is a short list ([`Order`]); and there is one door for all of it
//! ([`Stage::gives_word`]), for whoever has a language model for a mind and whoever has not, so that what is seen of it, what is
//! remembered of it and what it does between the two of them come by themselves.
//!
//! Nobody is made to give an order. The day brings it about. There is nothing left in the larder. It is past midnight, and here it
//! stands in the street. The lamps at its neck have gone yellow. The child is afraid of it, or somebody cannot sleep with that looking at
//! the wall. How much any of it weighs goes by what they make of it (`clockwork::regard`), by how they are with what is theirs
//! (`duty::Manner`), and by the hour ([`Society::would_have`]). In sight they go up to it and say so, or put a hand to the back of its neck; out
//! of sight it comes to the same ([`Society::sees_to_theirs`]).
//!
//! What it has been told it goes by until it is done, or until nobody could mean it any more ([`Told`]). One that has been told to wait
//! outside waits outside, in the rain, as long as its governor has it do so; and there are people who forget that they had one with them.
//!
//! And it may say no. The governor says yes before it has given it a thought, and where the governor is worn it gives it a thought
//! (`Stage::heeds`); and there are things that are harder to say yes to than the dusting ([`Stage::willing`]).

use super::bidding::Bid;
use super::clockwork::{regard, Cog, Vowed};
use super::coax::bold;
use super::duty::{Manner, Says, Slots};
use super::estate::Place;
use super::live::*;
use super::mind::{Errand, Goal};
use super::person::{Id, *};
use super::society::Society;
use super::stage::*;
use super::talk::{cap, Topic};
use super::trade::civic;
use super::works::Leave;
use crate::anim::clip::Act;
use crate::civ::arch::{Cat, ARCHES};
use crate::droid::{book, Berth, Change, Class, Droid, Go};
use crate::rng::{hash, hash01, Rng};
use crate::time::{DAY, HOUR};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// How far somebody's word goes with one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank {
    /// it can be asked, like anybody
    None,
    /// about the work: whoever stands at the same counter, or is a child of the house
    Work,
    /// about where it goes, and whether it is on: whoever lives under that roof, or works for the place that has it
    House,
    /// and about its papers
    Papers,
}

/// What one can tell one of them that is more than a job about the house.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Order {
    /// come along, wherever they go
    Along,
    /// wait there until somebody comes back for it
    Stay,
    /// go home
    Home,
    /// the switch at the back of its neck
    Off,
    On,
    /// and find a socket, before it falls over
    Fill,
    /// there is nothing left in the larder
    Food,
    /// go round to somebody with a word
    Say(Id),
    /// go and see where somebody has got to, and bring them home
    Fetch(Id),
    /// to somebody in the box beside the door: whoever rings is to be told that there is nobody in (`doing`)
    NotIn,
    /// to somebody who hangs in the air: go and look, where one has pointed, and come back and say (`wrought::beasts`)
    Look,
    /// to somebody who goes on all fours, over a thing of somebody's: go ahead, to wherever they are now
    Seek(Id),
}
impl Order {
    /// Is it done with a hand, and not only said?
    pub fn by_hand(self) -> bool {
        matches!(self, Order::Off | Order::On)
    }
    fn needs(self) -> Rank {
        match self { Order::On | Order::Fill => Rank::Work, _ => Rank::House }
    }
    /// As one would tell somebody else what it was that it would not do.
    pub fn told(self) -> &'static str {
        match self { Order::Along => "come along", Order::Stay => "stay where it was", Order::Home => "go home", Order::Off => "be switched off", Order::On => "wake up", Order::Fill => "see to its own cell", Order::Food => "go to the shop", Order::Say(_) => "take a message", Order::Fetch(_) => "go and look for somebody", Order::NotIn => "say that there is nobody in", Order::Look => "go and look", Order::Seek(_) => "look for them" }
    }
}

/// What one of them has been told, for as long as it goes by it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Told {
    pub by: Id,
    pub what: Order,
    pub when: f64,
    /// where it was to wait; or where it has been told that it will find somebody
    pub at: [f32; 3],
    /// the words it was given
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub words: String,
    /// how often it has set out about it
    #[serde(default)]
    pub tries: u8,
}
impl Told {
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        re(&mut self.by);
        if let Order::Say(w) | Order::Fetch(w) | Order::Seek(w) = &mut self.what {
            re(w);
        }
    }
}

/// The longest it has ever been switched off for by somebody, hours: it knows how long that can be.
fn longest_dark(d: &Droid) -> f32 {
    let (mut off, mut most) = (None, 0.0f64);
    for p in &d.past {
        match p.what {
            Change::Switched if p.by != 0 => off = Some(p.when),
            Change::Woken => if let Some(t) = off.take() { most = most.max(p.when - t) },
            _ => {}
        }
    }
    (most / HOUR) as f32
}

impl Society {
    /// How far somebody's word goes with that one: whoever has the papers, or keeps the place that has them; those of the house, and those who
    /// work for that place; and whoever stands at the same counter, whoever's it is.
    pub fn rank_with(&self, who: Id, id: Id) -> Rank {
        let q = self.p(id);
        let Some(d) = q.droid.as_deref().filter(|_| who != 0 && who != id) else { return Rank::None };
        if d.owner == who {
            return Rank::Papers;
        }
        let w = self.p(who);
        // (whoever was made has a word for it, and no say)
        if w.made() || w.role == Role::Stock {
            return Rank::None;
        }
        if d.owner != 0 {
            let o = self.p(d.owner);
            let wed = o.partner == who;
            if wed || o.children.contains(&who) || w.children.contains(&d.owner) {
                let roof = |p: &Person| p.home.map(|h| (h.town, h.lot));
                return if w.adult(&self.clock) && (wed || roof(w) == roof(o)) { Rank::House } else { Rank::Work };
            }
        }
        let there = |l: Place| w.post.is_some_and(|p| (p.town, p.lot) == l) || self.lots.get(&l).is_some_and(|f| f.owner == who || f.staff.contains(&who));
        if let Some(l) = d.firm {
            if self.lots.get(&l).is_some_and(|f| f.owner == who && !civic(f.trade)) {
                return Rank::Papers;
            }
            if there(l) {
                return Rank::House;
            }
        }
        // (whoever sits beside a front door says there what they are told to say by whoever lives behind it, whoever has the papers)
        let roof = |p: &Person| p.home.map(|h| (h.town, h.lot));
        if w.home.is_some() && self.trade_there(id) == Some(crate::world::berths::Trade::Door) && (roof(q) == roof(w) || self.land.lot_at(q.at[0].floor() as i32, q.at[2].floor() as i32) == roof(w)) {
            return if w.adult(&self.clock) { Rank::House } else { Rank::Work };
        }
        // (somebody's own four walls are not a place where one works)
        let stands = |l: &Place| self.land.towns.get(l.0 as usize).is_some_and(|t| (l.1 as usize) < t.lots.len()) && ARCHES[self.arch(*l) as usize].cat != Cat::Home;
        if q.post.map(|p| (p.town, p.lot)).filter(stands).is_some_and(there) { Rank::Work } else { Rank::None }
    }

    /// How hard that in particular is for it, over and above doing as one is told at all. Nobody likes the switch; and there are those for whom
    /// it is the end of the world, every evening.
    fn goes_against(&self, id: Id, by: Id, o: Order) -> f32 {
        let q = self.p(id);
        let Some(d) = q.droid.as_deref() else { return 0.0 };
        let t = q.nature().temper;
        let afraid = 0.40 * d.dread + 0.45 * (t.neuro - 0.35).max(0.0);
        let dark = if self.clock.is_night() { 0.6 } else { 0.15 };
        match o {
            // (whoever has always been woken again by that hand minds it less; whoever was once left like that for a month does not forget it)
            Order::Off => (afraid + (longest_dark(d) / 700.0).min(0.35)) * (1.2 - q.tie(by).map_or(0.0, |t| t.trust.max(0.0))),
            Order::Stay => 0.3 * afraid * dark,
            Order::Food | Order::Say(_) | Order::Fetch(_) => (afraid - 0.3 * bold(q)).max(0.0) * dark,
            _ => 0.0,
        }
    }
    /// How much there is in it that does as that one says: the governor, which goes by whose word it is ([`Rank`]), and what it has come to think of them itself.
    pub(super) fn does_as_told(&self, by: Id, id: Id) -> f32 {
        let q = self.p(id);
        let Some(d) = q.droid.as_deref() else { return 0.0 };
        let temper = &q.nature().temper;
        let say = [0.0, 0.55, 0.85, 1.0][self.rank_with(by, id) as usize];
        let pull = d.compelled(temper.consc, temper.agree) * say;
        let (like, trust, fear) = q.tie(by).map_or((0.0, 0.0, 0.0), |t| (t.like, t.trust, t.fear));
        // (what it would have said if it had been asked. Fear does as it is told as well, for as long as one is looking)
        let will = 0.5 * like + 0.45 * trust + 0.15 * fear - 0.3 * d.dread + if q.follows == by { 0.3 } else { 0.0 };
        // (the governor has said yes before it has given that a thought. As tight as on the day it was made it leaves no room for one at all:
        // "could not do anything else", as the page about it has it, `bidding::governed`)
        let tight = say * ((d.govern - 0.65) / 0.3).clamp(0.0, 1.0);
        pull + will.max(0.0) + will.min(0.0) * (1.0 - tight)
    }
    /// And would it, all in all? What there is in it that does as that one says, against what this in particular is to it.
    pub(super) fn would_do_it(&self, by: Id, id: Id, o: Order) -> bool {
        o == Order::On || self.does_as_told(by, id) >= 0.10 + self.goes_against(id, by, o)
    }
    /// With whose leave somebody puts a hand to that switch: as with everything that is done to them (`with_leave`), and besides that whoever has the
    /// say in the house or the shop has it in this as well, as long as there is anything in it that does as it is told.
    pub(super) fn leave_for_the_switch(&self, by: Id, id: Id, held: bool) -> Result<Leave, String> {
        let r = self.with_leave(by, id, held, false);
        if r.is_ok() || self.rank_with(by, id) != Rank::House {
            return r;
        }
        let q = self.p(id);
        let Some(d) = q.droid.as_deref() else { return r };
        let t = q.nature().temper;
        if d.compelled(t.consc, t.agree) > 0.24 || q.tie(by).is_some_and(|t| t.like + t.trust > 0.1) { Ok(Leave::Papers) } else { r }
    }

    /// It has done as it was told, or is about to. What that leaves behind between the two of them is how it was said (`Manner`), and hardly any of that.
    fn did_as_told(&mut self, by: Id, id: Id) {
        let now = self.clock.t;
        let manner = if by > PLAYER && !self.p(by).made() { Manner::of(self, by, Some(id)) } else { Manner::Fair };
        let t = self.p_mut(id).tie_mut(by, now);
        (t.known, t.last) = ((t.known + 0.01).min(1.0), now);
        match manner {
            Manner::Kind => (t.like, t.trust) = ((t.like + 0.006).min(1.0), (t.trust + 0.004).min(1.0)),
            Manner::Cruel => (t.like, t.fear) = ((t.like - 0.008).max(-1.0), (t.fear + 0.015).min(1.0)),
            _ => {}
        }
        if by > PLAYER && !self.p(by).made() {
            let t = self.p_mut(by).tie_mut(id, now);
            (t.known, t.last) = ((t.known + 0.01).min(1.0), now);
        }
    }
    /// It has said no, to somebody who had a right to say so, or took it for one. Neither of them forgets that. Whoever was told no is angry, or
    /// ashamed, or a little afraid of it from now on; and will tell it to somebody, for it is a thing that one tells.
    pub(super) fn balked(&mut self, by: Id, id: Id, o: Order) -> Memory {
        let (now, place) = (self.clock.t, self.p(id).town);
        let m = Memory { when: now, act: Deed::Balked, by: id, to: by, place, feel: -0.2, sure: 1.0, from: 0, note: o.told().into() };
        let nerve = self.p(id).nature().temper.neuro;
        {
            let q = self.p_mut(id);
            q.mood.add("pride", 0.10);
            q.mood.add("fear", 0.12 * nerve);
            q.remember(Memory { feel: 0.15, ..m.clone() });
        }
        if by <= PLAYER || self.p(by).made() {
            return m;
        }
        let (warm, uneasy) = regard(self, by, Some(id));
        let hurt = 0.5 * (1.0 - warm.max(0.0));
        let q = self.p_mut(by);
        q.mood.add("anger", 0.12 * hurt);
        q.mood.add("fear", 0.20 * uneasy);
        let t = q.tie_mut(id, now);
        (t.like, t.trust, t.last) = ((t.like - 0.06 * hurt).max(-1.0), (t.trust - 0.14 * hurt).max(-1.0), now);
        t.fear = (t.fear + 0.10 * uneasy).min(1.0);
        q.remember(Memory { feel: -0.2 - 0.3 * hurt, ..m.clone() });
        // (and there are those who know where the plate is: `theirs`)
        self.thinks_of_the_key(by, id);
        m
    }

    // ------------------------------------------------------------- what it goes by

    /// Is somebody out and about, on something that one could have somebody along for? Not asleep, not at work, not at home, and not where three
    /// are too many.
    pub(super) fn out_and_about(&self, who: Id) -> bool {
        let q = self.p(who);
        q.alive() && self.errands.get(who as usize).and_then(|e| e.as_ref()).is_some_and(|e| self.outing(q, e))
    }
    fn outing(&self, q: &Person, e: &Errand) -> bool {
        matches!(e.goal, Goal::Shop | Goal::Stroll | Goal::Visit | Goal::Fun | Goal::Read | Goal::Worship | Goal::Forage | Goal::Heal | Goal::Drinkup | Goal::Revel | Goal::Chat | Goal::Mourn | Goal::Eat) && (e.lot.is_none() || e.lot != q.home.map(|h| (h.town, h.lot)))
    }
    /// One of them is about to make up its mind what to do next, and somebody has told it. True if that settles it.
    pub(super) fn goes_by_it(&mut self, id: Id) -> bool {
        let t = match self.p(id).told.as_deref().cloned() {
            Some(t) => t,
            // (nobody has told it anything. That is not to say that there is nothing it ought to do)
            None => { let Some(t) = self.lies_across_a_door(id).or_else(|| self.wonders_where_they_are(id)) else { return false }; self.p_mut(id).told = Some(Box::new(t.clone())); t }
        };
        if let Some(e) = self.as_told(id, &t) {
            self.set(id, e);
            return true;
        }
        self.lets_it_go(id);
        false
    }
    /// That is over, one way or the other: it may do as it likes again, as far as it ever may.
    pub(super) fn lets_it_go(&mut self, id: Id) {
        let q = self.p_mut(id);
        let Some(t) = q.told.take() else { return };
        if q.follows == t.by && t.by != PLAYER {
            q.follows = 0;
        }
    }
    /// The next page of its diary, by what it has been told. None, when that has been done, or cannot be meant any more.
    fn as_told(&mut self, id: Id, t: &Told) -> Option<Errand> {
        let now = self.clock.t;
        let old = ((now - t.when) / HOUR) as f32;
        // (nor by anybody who has no say in it any more; and whoever has gone off behind somebody else has gone off)
        let follows = self.p(id).follows;
        if t.by != 0 && !self.p(t.by).alive() || !self.p(id).droid.as_ref().is_some_and(|d| d.moves()) || follows == PLAYER && t.by != PLAYER || follows != t.by && t.by != PLAYER && t.by != id && self.rank_with(t.by, id) == Rank::None {
            return None;
        }
        let at = self.p(id).at;
        let by = if t.by == PLAYER { "you have".to_string() } else { format!("{} has", self.p(t.by).given) };
        let to = |s: &mut Society, goal: Goal, lot: Option<Place>, to: [f32; 3], hours: f32, with: Id, why: String| {
            let arrive = now + s.journey(id, at, to, goal, false);
            Some(Errand { goal, lot, spot: u16::MAX, with, set_out: now, arrive, until: arrive + hours as f64 * HOUR, from: at, to, why, task: 0, haste: false })
        };
        match t.what {
            Order::Along => {
                if t.by <= PLAYER || old > 14.0 || !self.out_and_about(t.by) {
                    return None;
                }
                let e = self.errands[t.by as usize].clone()?;
                if let Some(l) = e.lot.filter(|l| !self.live.contains(&id) && self.keeps_it_out(t.by, id, *l)) {
                    // (as far as the door. In sight they stop there and say so: `still_with`)
                    let door = self.entry(l);
                    self.p_mut(id).told = Some(Box::new(Told { what: Order::Stay, when: e.arrive.max(now), at: door, ..t.clone() }));
                    return to(self, Goal::Rest, None, door, 1.0, 0, format!("{by} told it to wait there"));
                }
                let left = ((e.until - now) / HOUR).max(0.05) as f32;
                to(self, Goal::Stroll, e.lot, e.to, left, t.by, format!("{by} told it to come along"))
            }
            Order::Stay => {
                if old > self.waits_for(id) || self.comes_back_for(t.by, id, old) || t.by == id && self.lies_across_a_door(id).is_none() {
                    return None;
                }
                to(self, Goal::Rest, None, t.at, 1.0, 0, format!("{by} told it to wait there"))
            }
            Order::Fill => {
                if t.tries > 0 || self.p(id).droid.as_ref().is_none_or(|d| d.charge > 0.9) {
                    return None;
                }
                self.tried(id);
                let mut e = self.arrange(id, Goal::Charge, "it has been told to")?;
                e.why = format!("{by} told it to");
                Some(e)
            }
            Order::Food => {
                if t.tries == 1 && t.by == PLAYER && self.p(PLAYER).alive() {
                    // (the player keeps no larder that it could put it in: it brings it to wherever they are by now, and stays with them)
                    self.tried(id);
                    self.p_mut(id).follows = PLAYER;
                    let is = self.whereabouts(PLAYER);
                    return to(self, Goal::Chat, None, is, 0.5, 0, "it has something for you to eat".into());
                }
                if t.tries > 0 {
                    return None;
                }
                self.tried(id);
                let l = self.somewhere_with_food(id)?;
                let e = self.entry(l);
                to(self, Goal::Work, Some(l), e, 0.3, 0, format!("{by} sent it for something to eat"))
            }
            Order::Say(w) => {
                if !self.p(w).alive() || old > 40.0 || w == id {
                    return None;
                }
                let is = self.whereabouts(w);
                let they = self.errands.get(w as usize).and_then(|e| e.as_ref()).filter(|e| e.arrive <= now);
                let (theirs, asleep) = (they.and_then(|e| e.lot), they.is_some_and(|e| e.goal == Goal::Sleep));
                let mine = self.land.lot_at(at[0].floor() as i32, at[2].floor() as i32);
                if asleep {
                    // (one does not get anybody out of bed for that. It keeps, and it has nothing but time)
                    let home = self.p(id).home.map(|h| (h.town, h.lot));
                    let e = home.map_or(at, |h| self.entry(h));
                    let why = format!("it has a word for {}, who is asleep", self.p(w).given);
                    return to(self, Goal::Rest, home, e, 2.0, 0, why);
                }
                if t.tries > 0 && ((is[0] - at[0]).hypot(is[2] - at[2]) < 14.0 || theirs.is_some() && theirs == mine) && !self.live.contains(&id) {
                    self.word_is_brought(id);
                    return None;
                }
                if t.tries >= 7 {
                    // (they were never in)
                    let (text, now) = (format!("I had a word for {} and did not find them. I said it to the door, so that it had been said.", self.p(w).given), now);
                    self.p_mut(id).note(now, text, 0.35, vec![w]);
                    return None;
                }
                self.tried(id);
                if let Some(q) = self.p_mut(id).told.as_deref_mut() {
                    q.at = is;
                }
                let why = format!("{by} given it a word for {}", self.p(w).given);
                to(self, Goal::Chat, theirs, is, 0.2, w, why)
            }
            Order::Fetch(w) => {
                // (they are in by now; or somebody else has been for them)
                if old > 7.0 || t.tries >= 5 || !self.out_late(w) || self.p(w).town != self.p(id).town {
                    return None;
                }
                let is = self.whereabouts(w);
                let theirs = self.errands.get(w as usize).and_then(|e| e.as_ref()).filter(|e| e.arrive <= now).and_then(|e| e.lot);
                let mine = self.land.lot_at(at[0].floor() as i32, at[2].floor() as i32);
                let given = self.p(w).given.clone();
                if t.tries > 0 && ((is[0] - at[0]).hypot(is[2] - at[2]) < 14.0 || theirs.is_some() && theirs == mine) && !self.live.contains(&id) {
                    let comes = self.finds_them_out_there(id, w);
                    let home = self.p(w).home.map(|h| (h.town, h.lot)).filter(|_| comes)?;
                    self.p_mut(id).told = None;
                    let e = self.entry(home);
                    return to(self, Goal::Stroll, Some(home), e, 0.1, w, format!("it is seeing {given} home"));
                }
                self.tried(id);
                if let Some(q) = self.p_mut(id).told.as_deref_mut() {
                    q.at = is;
                }
                let why = if t.by == id { format!("it is late, and {given} is not in") } else { format!("{by} sent it to look for {given}") };
                to(self, Goal::Stroll, theirs, is, 0.15, w, why)
            }
            // (out of sight of everybody it comes to nothing: there is nobody there to point)
            Order::Look => {
                if t.tries > 0 || old > 1.0 || !self.live.contains(&id) {
                    if t.by == PLAYER { self.p_mut(id).follows = PLAYER }
                    return None;
                }
                self.tried(id);
                to(self, Goal::Stroll, None, t.at, 0.6, t.by, format!("{by} pointed, and it has gone to look"))
            }
            Order::Seek(w) => {
                if !self.p(w).alive() || old > 2.5 || t.tries >= 12 || self.p(w).town != self.p(id).town {
                    if t.by == PLAYER { self.p_mut(id).follows = PLAYER }
                    return None;
                }
                self.tried(id);
                let is = self.whereabouts(w);
                to(self, Goal::Stroll, None, is, 0.2, w, format!("it has something of {}'s, and is going to where they are", self.p(w).given))
            }
            // (whoever is on again is on; and one that has been sent home is on its way)
            Order::Off | Order::On | Order::Home | Order::NotIn => None,
        }
    }
    fn tried(&mut self, id: Id) {
        if let Some(t) = self.p_mut(id).told.as_deref_mut() {
            t.tries = t.tries.saturating_add(1);
        }
    }
    /// For how many hours it stands where it has been told to stand. That is a matter of the governor, and of hardly anything else: with a tight one it is
    /// there in the morning, and it would be there the morning after.
    fn waits_for(&self, id: Id) -> f32 {
        let q = self.p(id);
        let t = q.nature().temper;
        let c = q.droid.as_ref().map_or(0.0, |d| d.compelled(t.consc, t.agree));
        1.0 + 5.0 * c + if c > 0.62 { 60.0 * (c - 0.62) / 0.38 } else { 0.0 }
    }
    /// Does whoever told it to wait there come back for it? They do as soon as they have done what they went in for, if they think of it; and some
    /// do not, until they want something fetched.
    fn comes_back_for(&self, by: Id, id: Id, old: f32) -> bool {
        if by <= PLAYER || self.live.contains(&by) {
            return false;
        }
        let e = self.errands[by as usize].as_ref();
        let still = e.is_some_and(|e| self.outing(self.p(by), e) && e.arrive <= self.clock.t && { let at = self.whereabouts(id); (e.to[0] - at[0]).hypot(e.to[2] - at[2]) < 60.0 });
        let day = (self.clock.t / DAY).floor() as i64;
        !still && (old * 60.0) as i64 > 5 && hash01(self.seed, &[by as i64, id as i64, day, (old / 2.0) as i64, 0xF0]) < self.thinks_of_it(by, id)
    }
    /// How likely somebody is to remember that they had one with them.
    fn thinks_of_it(&self, who: Id, id: Id) -> f32 {
        match Manner::of(self, who, Some(id)) { Manner::Kind => 0.99, Manner::Fair => 0.94, Manner::Careless => 0.55, Manner::Cruel => 0.50 }
    }

    /// It has found whoever the word was for, and has said it. That is worth something to both of them, and it was carried there by somebody.
    pub(super) fn word_is_brought(&mut self, id: Id) {
        let Some(t) = self.p(id).told.as_deref().cloned() else { return };
        let Order::Say(w) = t.what else { return };
        let (now, given) = (self.clock.t, self.p(id).given.clone());
        self.p_mut(id).told = None;
        if t.by == 0 || w == 0 || t.by == w {
            return;
        }
        for (a, b) in [(t.by, w), (w, t.by)] {
            if a > PLAYER {
                let k = self.p_mut(a).tie_mut(b, now);
                k.last = now;
                k.like = (k.like + 0.01).min(1.0);
            }
        }
        if w > PLAYER {
            let from = self.name(t.by);
            let q = self.p_mut(w);
            q.need.add("company", 0.06);
            q.mood.add("joy", 0.08);
            if !t.words.is_empty() {
                q.note(now, format!("{given} came round with a word from {from}: \"{}\"", t.words), 0.3, vec![t.by, id]);
            }
            let k = q.tie_mut(id, now);
            (k.known, k.like, k.last) = ((k.known + 0.03).min(1.0), (k.like + 0.01).min(1.0), now);
            // (and whatever else there is to tell comes with it)
            if t.by > PLAYER {
                let _ = self.gossip(t.by, w);
            }
        }
        self.p_mut(id).need.add("purpose", 0.05);
    }

    /// One that the player has sent for something to eat has got to the shop: what it has got it has in its own bag, and it was paid for out of their purse.
    /// They are told. True if it was out for that.
    pub(super) fn shops_for_you(&mut self, id: Id, shop: Place) -> bool {
        if !self.p(id).told.as_deref().is_some_and(|t| t.by == PLAYER && t.what == Order::Food) {
            return false;
        }
        let got = self.buys_food(shop, PLAYER, 5, &|s, one| s.p_mut(id).bag.add(one).is_some());
        let mut what: Vec<(String, usize)> = vec![];
        for x in &got {
            let n = x.name();
            match what.iter_mut().find(|w| w.0 == n) { Some(w) => w.1 += 1, None => what.push((n, 1)) }
        }
        let (name, house) = (self.p(id).given.clone(), self.house_of(shop));
        let list = what.iter().map(|(n, k)| if *k > 1 { format!("{n} ({k})") } else { n.clone() }).collect::<Vec<_>>().join(", ");
        let text = if got.is_empty() { format!("{name} has been to {house}, and there was nothing there that you could pay for") } else { format!("{name} has something for you to eat: {list}") };
        self.notable.push(super::society::News { t: self.clock.t, town: self.p(id).town, act: Deed::Gift, by: id, to: PLAYER, text });
        true
    }

    /// The nearest place where there is anything to eat to be had over a counter at this hour.
    pub(super) fn somewhere_with_food(&self, id: Id) -> Option<Place> {
        let q = self.p(id);
        let e = q.home.map_or(q.at, |h| self.entry((h.town, h.lot)));
        let far = |l: &Place| { let o = self.entry(*l); (o[0] - e[0]).hypot(o[2] - e[2]) };
        self.towns[q.town as usize].uses[Goal::Shop as usize].iter().map(|l| (q.town, *l)).filter(|l| self.keeps_open(*l, self.clock.t + 10.0) && self.lots.get(l).is_some_and(|f| f.stock.iter().any(|s| super::chores::feeds(s) > 0.03))).min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    // ------------------------------------------------------------- what somebody would have it do

    /// Is there somebody small in that house who is afraid of it?
    fn frightens_a_child(&self, who: Id, id: Id) -> bool {
        let q = self.p(who);
        q.children.iter().any(|c| {
            let k = self.p(*c);
            k.alive() && k.age(&self.clock) < 12.0 && k.home == q.home && (k.tie(id).is_some_and(|t| t.fear > 0.3) || k.tie(id).is_none_or(|t| t.known < 0.25) && regard(self, *c, Some(id)).1 > 0.55)
        })
    }
    /// How likely somebody is to put it out for the night when they go up themselves, 0..1.
    pub(super) fn puts_it_out(&self, who: Id, id: Id) -> f32 {
        if self.has_said_yes_to_the_light(who, id) {
            // (it has asked them not to)
            return 0.02;
        }
        let (warm, uneasy) = regard(self, who, Some(id));
        let q = self.p(who);
        let manner = Manner::of(self, who, Some(id));
        // (it has said no to that. Most people let it be for a while; they are a little ashamed, or they do not like to turn their back on it)
        let no = manner != Manner::Cruel && q.memory.iter().any(|m| m.act == Deed::Balked && m.by == id && m.to == who && m.note == Order::Off.told() && self.clock.t - m.when < 6.0 * DAY);
        let by = match manner { Manner::Kind => 0.0, Manner::Fair => 0.09, Manner::Careless => 0.05, Manner::Cruel => 0.30 } + 0.12 * q.has_tag("thrifty") as u8 as f32;
        let less = if no { 0.1 } else { 1.0 };
        (less * ((by + 0.9 * (uneasy - 0.35).max(0.0)) * (1.0 - 1.3 * warm.max(0.0)).max(0.0) + if self.frightens_a_child(who, id) { 0.35 } else { 0.0 })).clamp(0.0, 0.95)
    }
    /// And how likely, when they come down in the morning and see it standing there, that they put it on again.
    pub(super) fn puts_it_on(&self, who: Id, id: Id) -> f32 {
        let (warm, uneasy) = regard(self, who, Some(id));
        let by = match Manner::of(self, who, Some(id)) { Manner::Kind => 0.97, Manner::Fair => 0.88, Manner::Careless => 0.55, Manner::Cruel => 0.66 };
        // (whoever put it out for the night meant the night: nobody of the house who comes down once more for a glass of water puts it on again. And they themselves
        // think of it in the morning)
        let meant = match self.p(id).told.as_deref().filter(|t| t.what == Order::Off).map(|t| (t.by, (self.clock.t - t.when) / HOUR, (t.when / HOUR).rem_euclid(24.0))) {
            Some((_, h, at)) if h < 6.0 && !(5.0..19.0).contains(&at) => return 0.02,
            Some((by, h, _)) if by == who && h < 16.0 => 0.35,
            _ => 0.0,
        };
        (by + meant + 0.3 * warm.min(0.3) - 0.75 * (uneasy - 0.35).max(0.0) - if self.frightens_a_child(who, id) { 0.3 } else { 0.0 }).clamp(0.05, 0.99)
    }
    /// How likely somebody is to have it along for that: for its two hands, for its company, or because it is dark and a long way.
    pub(super) fn takes_it_along(&self, who: Id, id: Id, e: &Errand) -> f32 {
        let (q, o) = (self.p(who), self.p(id));
        let Some(d) = o.droid.as_deref().filter(|d| d.moves() && d.charge > 0.25 && d.price.is_none()) else { return 0.0 };
        if !self.outing(q, e) || o.follows != 0 || self.being_seen_to(id, None) {
            return 0.0;
        }
        let (warm, uneasy) = regard(self, who, Some(id));
        let able = d.able();
        let base = self.is_for_going_along(id, e.goal) + match e.goal {
            Goal::Shop | Goal::Forage => 0.10 + 0.22 * (able.lift.min(1.3) * (able.hands > 0) as u8 as f32),
            Goal::Heal => 0.30,
            Goal::Stroll | Goal::Mourn => 0.05 + 0.25 * warm.max(0.0),
            Goal::Visit | Goal::Chat | Goal::Worship | Goal::Fun | Goal::Read => 0.03 + 0.10 * warm.max(0.0),
            _ => 0.03,
        };
        let night = if self.clock.is_night() && q.follows == 0 { 0.10 + 0.25 * (q.nature().temper.neuro - 0.35).max(0.0) } else { 0.0 };
        ((base + night) * (1.0 - 1.2 * uneasy).max(0.0) * (0.75 + 0.5 * warm)).clamp(0.0, 0.8)
    }
    /// Would somebody sooner have it wait outside? It is to do with what sort of place that is, whether anybody there has ever seen one, and what
    /// people would say. (The same all evening: they do not change their mind on the step.)
    pub(super) fn keeps_it_out(&self, who: Id, id: Id, l: Place) -> bool {
        let Some(t) = self.land.towns.get(l.0 as usize).filter(|t| (l.1 as usize) < t.lots.len()) else { return false };
        let (warm, _) = regard(self, who, Some(id));
        let rare = book::seen_among(t.culture) < 4.0;
        let odds = 0.10 - 0.45 * warm + 0.35 * rare as u8 as f32 + match ARCHES[self.arch(l) as usize].cat { Cat::Home => 0.10, Cat::Faith | Cat::Play => 0.22, _ => 0.0 };
        hash01(self.seed, &[who as i64, id as i64, (l.0 as i64) << 16 | l.1 as i64, self.clock.day(), 0x0C7]) < odds
    }
    /// Somebody whom they have not seen for longer than they like, and would send a word to.
    pub(super) fn somebody_to_ask_after(&self, who: Id) -> Option<Id> {
        let q = self.p(who);
        let now = self.clock.t;
        let roof = |p: &Person| p.home.map(|h| (h.town, h.lot));
        let near = |k: Kin| matches!(k, Kin::Parent | Kin::Child | Kin::Sibling);
        q.ties.iter().filter(|t| t.who > PLAYER && (t.like > 0.35 || near(t.kin) && t.like > 0.0) && now - t.last > 1.5 * DAY).filter(|t| { let w = self.p(t.who); w.alive() && !w.made() && w.adult(&self.clock) && w.town == q.town && w.role != Role::Stock && roof(w) != roof(q) && !self.is_away(t.who) }).max_by(|a, b| { let k = |t: &Tie| t.like + ((now - t.last) / DAY).min(9.0) as f32 * 0.06; k(a).total_cmp(&k(b)) }).map(|t| t.who)
    }
    /// What they would have said there, if nobody has put it into words for them: by what those two are to one another, and how long it has been.
    pub(super) fn what_to_say(&self, from: Id, to: Id, r: &mut Rng) -> String {
        let t = self.p(from).tie(to);
        let days = t.map_or(3.0, |t| (self.clock.t - t.last) / DAY).clamp(2.0, 90.0).round() as u32;
        let v: &[&str] = match t.map_or(Kin::None, |t| t.kin) {
            Kin::Child => &["Are you eating? You sounded as if you weren't eating.", "There's soup, and there's a chair. I'm only saying.", "Your room's as you left it. I dusted. I didn't move anything."],
            Kin::Parent => &["I'm well. I've not forgotten. I'll come by when I can.", "Is the knee any better? You'd not say, so I'm asking.", "I'm eating. Before you ask."],
            Kin::Sibling => &["You owe me a visit. And a ladder.", "Are you still not speaking to me? I'd like to know, so that I can plan.", "It's {days} days. I've started telling people that I was an only child."],
            _ => &["It's been {days} days. Come round, would you?", "Are you well? I'd sooner ask than wonder.", "I've something to tell you, and I'm not sending that by anybody.", "I was going to come myself. I was going to come myself on Moonday, too."],
        };
        r.pick(v).replace("{days}", &super::duty::number(days))
    }

    /// Everything that somebody who sees it standing there might tell it at that moment, and how much each of that weighs with them. (In sight this is
    /// asked every ten seconds or so, of whoever has a say in it and has one about them.)
    pub(super) fn would_have(&self, who: Id, id: Id) -> Vec<(Order, f32)> {
        let (q, o) = (self.p(who), self.p(id));
        let Some(d) = o.droid.as_deref().filter(|d| d.price.is_none() && d.berth == Berth::Free) else { return vec![] };
        let rank = self.rank_with(who, id);
        let (warm, uneasy) = regard(self, who, Some(id));
        let manner = Manner::of(self, who, Some(id));
        let hour = self.clock.hour();
        let place = |p: Option<Post>| p.map(|h| (h.town, h.lot));
        let here = { let a = self.whereabouts(id); self.land.lot_at(a[0].floor() as i32, a[2].floor() as i32) };
        let mut v = vec![];
        if !d.on {
            if d.charge > 0.0 && !d.head.broken() && rank >= Rank::Work && !self.being_seen_to(id, None) {
                // (whoever put it out has a reason to leave it so, for as long as there is one)
                v.push((Order::On, 0.45 * self.puts_it_on(who, id) * if (5.0..22.0).contains(&hour) { 1.0 } else { 0.05 }));
            }
            return v;
        }
        let e = self.errands[id as usize].as_ref();
        let busy = o.told.is_some() || o.follows != 0;
        // ---- the lamps at its neck have gone yellow
        if d.charge < 0.20 && e.is_none_or(|e| e.goal != Goal::Charge) && !busy && rank >= Rank::Work && self.socket_for(id).is_some() {
            v.push((Order::Fill, match manner { Manner::Kind => 0.55, Manner::Fair => 0.35, Manner::Careless => 0.05, Manner::Cruel => 0.15 }));
        }
        if rank < Rank::House {
            return v;
        }
        // ---- here it stands in the road, and it is nobody's errand
        let own = here.is_some() && (here == place(o.home) || here == place(o.post));
        if !own && !busy && !here.is_some_and(|l| place(q.post) == Some(l)) && o.home.is_some() && e.is_none_or(|e| !matches!(e.goal, Goal::Work | Goal::Guard | Goal::Refit | Goal::Charge | Goal::Build)) {
            v.push((Order::Home, if (6.0..21.5).contains(&hour) { 0.03 + 0.12 * (-warm).max(0.0) + 0.10 * uneasy } else { 0.22 }));
        }
        // ---- there is nothing in the larder, and somebody has to go
        let house = place(q.home).filter(|h| Some(*h) == here && place(o.home) == Some(*h));
        if let Some(f) = house.and_then(|h| self.lots.get(&h)).filter(|_| !busy && d.moves() && d.able().hands > 0 && q.coins > 9.0 && (7.0..20.5).contains(&hour)) {
            let left: f32 = f.stock.iter().map(|s| super::chores::feeds(s) * s.n as f32).sum();
            if left < 1.6 && self.somewhere_with_food(id).is_some() {
                v.push((Order::Food, 0.18 + 0.30 * (1.0 - q.need.food)));
            }
        }
        // ---- somebody ought to be told something
        if house.is_some() && !busy && d.moves() && (8.0..20.5).contains(&hour) {
            if let Some(w) = self.somebody_to_ask_after(who) {
                v.push((Order::Say(w), 0.008 + 0.02 * q.nature().temper.extra.max(0.0)));
            }
        }
        // ---- it is late, and there is somebody who is not in
        if house.is_some() && !busy && d.moves() && q.partner > PLAYER && self.out_late(q.partner) {
            v.push((Order::Fetch(q.partner), 0.03 + 0.20 * (q.nature().temper.neuro - 0.3).max(0.0) + 0.20 * self.p(q.partner).body.drunk));
        }
        // ---- and there are evenings on which it cannot be borne
        let full = 0.5 * (q.crowded - 0.7).max(0.0) * (1.0 - warm).min(1.0);
        let off = 0.25 * (uneasy - 0.45).max(0.0) + full + if self.frightens_a_child(who, id) { 0.10 } else { 0.0 } + if manner == Manner::Cruel { 0.05 * q.mood.anger } else { 0.0 };
        if off > 0.01 && own && !o.role.law() {
            v.push((Order::Off, (off * (1.0 - 1.4 * warm.max(0.0))).max(0.0)));
        }
        v
    }

    // ------------------------------------------------------------- with nobody looking

    /// Somebody who was born has settled on what to do next, out of sight, and has one of these about the house. On the way to bed they may put it out;
    /// when they come down they put it on; and when they go out it may be that it goes with them. (In sight they do that with their own
    /// hands: `Stage::sees_to_theirs`.)
    pub(super) fn sees_to_theirs(&mut self, who: Id) {
        if who <= PLAYER || self.people[who as usize].made() || self.live.contains(&who) {
            return;
        }
        let Some(h) = self.people[who as usize].home.map(|h| (h.town, h.lot)) else { return };
        // (in most houses there is none, and that is all there is to it)
        let mut v: Vec<Id> = self.present(h).filter(|i| self.people[*i as usize].made() && !self.live.contains(i)).collect();
        // (one that has been put out is company for nobody, and is in nobody's book of who is in. They know where they left it)
        // (whoever has got up and goes straight out of the house walks past it all the same)
        let goes = self.errands[who as usize].as_ref().is_some_and(|e| e.goal != Goal::Sleep && self.land.lot_at(e.from[0].floor() as i32, e.from[2].floor() as i32) == Some(h));
        let up = goes || self.errands[who as usize].as_ref().is_some_and(|e| e.lot == Some(h) && e.goal != Goal::Sleep);
        if up {
            v.extend(self.people[who as usize].ties.iter().map(|t| t.who).filter(|i| self.people.get(*i as usize).is_some_and(|q| q.droid.as_ref().is_some_and(|d| !d.on && d.charge > 0.0) && self.land.lot_at(q.at[0].floor() as i32, q.at[2].floor() as i32) == Some(h)) && !self.live.contains(i)));
        }
        if v.is_empty() || !self.p(who).adult(&self.clock) {
            return;
        }
        let Some(e) = self.errands[who as usize].clone() else { return };
        for id in v {
            if self.rank_with(who, id) < Rank::House {
                continue;
            }
            let Some(d) = self.p(id).droid.as_deref().filter(|d| d.berth == Berth::Free && d.price.is_none() && !d.head.broken()) else { continue };
            let (on, charge) = (d.on, d.charge);
            let dice = hash01(self.seed, &[who as i64, id as i64, (self.clock.t / 20.0) as i64, 0x5A15]);
            let (night, free) = (e.goal == Goal::Sleep && e.lot == Some(h), on && self.p(id).told.is_none());
            let o = if free && night && dice < self.puts_it_out(who, id) {
                Order::Off
            } else if !on && charge > 0.0 && !night && (goes || e.lot == Some(h)) && !self.being_seen_to(id, None) && (5.0..22.0).contains(&self.clock.hour()) && dice < self.puts_it_on(who, id) {
                Order::On
            } else if free && dice < self.takes_it_along(who, id, &e) {
                Order::Along
            } else if let Some(o) = Some(()).filter(|_| free && e.lot == Some(h)).and_then(|_| self.would_send_it(who, id, &e)) {
                o
            } else {
                continue;
            };
            if !self.would_do_it(who, id, o) {
                // (it has said no, and there was nobody else in the kitchen)
                self.balked(who, id, o);
                continue;
            }
            if o.by_hand() {
                if o == Order::On || self.leave_for_the_switch(who, id, false).is_ok_and(|l| l != Leave::Force) {
                    self.hand_to_the_switch(who, id, o == Order::On);
                }
                continue;
            }
            let (now, at) = (self.clock.t, self.whereabouts(id));
            let words = if let Order::Say(w) = o { let mut r = Rng::new(hash(self.seed, &[who as i64, w as i64, now as i64, 0x3A7])); self.what_to_say(who, w, &mut r) } else { String::new() };
            self.did_as_told(who, id);
            let q = self.p_mut(id);
            (q.told, q.follows) = (Some(Box::new(Told { by: who, what: o, when: now, at, words, tries: 0 })), if o == Order::Along { who } else { 0 });
            self.sets_out_with(id);
            if o == Order::Along {
                // (one is enough)
                return;
            }
        }
    }
    /// What there is to send it out for, or to have it do: the same that they would think of if one could see them (`would_have`). A page of somebody's diary is as long as a good many
    /// such moments.
    fn would_send_it(&self, who: Id, id: Id, e: &Errand) -> Option<Order> {
        let asleep = e.goal == Goal::Sleep;
        let v: Vec<(Order, f32)> = self.would_have(who, id).into_iter().filter(|x| match x.0 { Order::Food | Order::Say(_) | Order::Fill => !asleep, Order::Fetch(_) => true, _ => false }).collect();
        let k: Vec<f32> = v.iter().map(|x| x.1).collect();
        let all: f32 = k.iter().sum();
        if all <= 0.0 {
            return None;
        }
        let moments = (((e.until - self.clock.t) / 20.0) as f32).clamp(1.0, 8.0);
        let mut r = Rng::new(hash(self.seed, &[who as i64, id as i64, (self.clock.t / 20.0) as i64, 0x5E4D]));
        r.chance(1.0 - (1.0 - all.min(0.7)).powf(moments)).then(|| v[r.weighted(&k)].0)
    }
    /// It stands there switched off, with plenty left in the cell, and has done for days: whoever did that has gone away, or has died, or it was not anybody who has the say.
    /// How likely it is that somebody of the house thinks of it tonight. (Every midnight: `night_of`.)
    pub(super) fn thought_of_again(&self, id: Id) -> f32 {
        let Some(d) = self.p(id).droid.as_deref().filter(|d| !d.on && d.charge > 0.0 && !d.head.broken()) else { return 0.0 };
        let since = d.past.iter().rev().find(|p| matches!(p.what, Change::Switched | Change::Woken)).filter(|p| p.what == Change::Switched && p.by != id).map_or(0.0, |p| (self.clock.t - p.when) / DAY);
        if since < 0.7 || self.being_seen_to(id, None) {
            return 0.0;
        }
        match d.owner {
            0 if d.firm.is_some() => 0.5,
            0 | PLAYER => 0.0,
            o if self.p(o).alive() => 0.35 * self.puts_it_on(o, id),
            _ => 0.0,
        }
    }
    /// It leaves off what it was at, and does what it has been told; with dice of its own.
    fn sets_out_with(&mut self, id: Id) {
        self.other_dice(id);
        self.finish(id);
        if self.p(id).alive() {
            self.next(id);
        }
        self.other_dice(id);
    }
    /// The switch, out of sight; and what goes with it that is not in the books: for how long that is, and who said so.
    fn hand_to_the_switch(&mut self, who: Id, id: Id, on: bool) {
        self.other_dice(id);
        self.switch_android(id, on, who);
        self.other_dice(id);
        self.books_the_switch(who, id, on);
    }
    /// It has been switched off by somebody who has the say, for the time being; or on again, by whoever it was. Whoever does that every evening, and is
    /// there every morning, is somebody of whom one knows what they do.
    pub(super) fn books_the_switch(&mut self, who: Id, id: Id, on: bool) {
        let (now, at) = (self.clock.t, self.whereabouts(id));
        if !on {
            self.p_mut(id).told = Some(Box::new(Told { by: who, what: Order::Off, when: now, at, words: String::new(), tries: 0 }));
            return;
        }
        let was = self.p_mut(id).told.take_if(|t| t.what == Order::Off);
        let Some(was) = was.filter(|t| t.by != 0) else { return };
        let hours = (now - was.when) / HOUR;
        let t = self.p_mut(id).tie_mut(was.by, now);
        // (it knows how long that was the moment it comes round. One night is a night)
        t.trust = (t.trust + if hours < 15.0 { 0.05 } else if hours < 60.0 { -0.03 } else { -0.15 }).clamp(-1.0, 1.0);
    }
}

// ---------------------------------------------------------------------------------------- said to its face

impl Stage {
    /// Could it do that, if it were told to by that one: is it theirs to say, and is it to be done at all? If not, why not, in a whole sentence.
    pub fn could_do(&self, by: Id, id: Id, o: Order) -> Result<(), String> {
        let q = self.soc.p(id);
        let Some(d) = q.droid.as_deref().filter(|_| q.alive()) else { return Err("There is nobody there who does as they are told.".into()) };
        let name = &q.given;
        if o == Order::On {
            return match () {
                _ if d.on => Err(format!("{name} is on.")),
                _ if d.head.broken() => Err("There is nobody in there any more.".into()),
                _ if self.soc.being_seen_to(id, None) => Err(format!("They have {name} on the bench.")),
                _ if d.price.is_some() => Err(format!("There is a ticket on {name}. One pays first.")),
                _ => Ok(()),
            };
        }
        self.hears(by, id)?;
        if self.soc.rank_with(by, id) < o.needs() && !(q.follows == by && matches!(o, Order::Along | Order::Stay | Order::Home)) {
            return Err(format!("{name} does what there is to do there, for whoever says so. The rest is for whoever has the papers to say."));
        }
        let gone = || -> Result<(), String> { Err(format!("{name} goes where it is carried.")) };
        match o {
            Order::Along => self.could_bid(by, id, Bid::Follow),
            Order::Home => self.could_bid(by, id, Bid::Home),
            // (a head in a lamp has a switch like anybody)
            Order::Off => Ok(()),
            Order::NotIn => if self.soc.trade_there(id) == Some(crate::world::berths::Trade::Door) { Ok(()) } else { Err(format!("Nobody rings where {name} is.")) },
            _ if d.berth != Berth::Free => gone(),
            _ if self.soc.with_the_watch(id).is_some() => Err(format!("{name} is with the watch. Nobody there opens a door because somebody says so.")),
            Order::Fill if d.charge > 0.9 => Err(format!("{name} is as full as it goes.")),
            Order::Fill if self.soc.socket_for(id).is_none() => Err(format!("There is no socket for {name} anywhere in this town.")),
            Order::Fill | Order::Food | Order::Say(_) | Order::Fetch(_) | Order::Look | Order::Seek(_) if d.go() == Go::Not => gone(),
            Order::Look if !self.soc.is_a(id, "scout") => Err(format!("{name} sees what one sees from there, and no more.")),
            Order::Seek(w) if w == by || w == id || !self.soc.is_a(id, "hound") || self.soc.too_young(w) => Err(format!("{name} would not know how to go about that.")),
            _ if self.out_of_earshot(by, id) => Err(format!("{name} is too far off to hear that.")),
            Order::Food if d.able().hands == 0 && !self.soc.is_a(id, "burden") => Err(format!("{name} has nothing to carry it home with.")),
            Order::Food if self.soc.somewhere_with_food(id).is_none() => Err("Nobody has anything to eat to sell at this hour.".into()),
            Order::Fetch(w) if w == by || w == id || w <= PLAYER || !self.soc.out_late(w) => Err("There is nobody to be fetched home.".into()),
            Order::Say(w) if w == by || w == id || w == 0 || !self.soc.p(w).alive() => Err("There is nobody there to say it to.".into()),
            Order::Say(w) if w != PLAYER && self.soc.p(w).town != q.town => Err(format!("{} lives too far off for {name} to go there with it.", self.soc.p(w).given)),
            _ => Ok(()),
        }
    }
    /// And would it, all in all? What there is in it that does as that one says (`minds`), against what this in particular is to it.
    pub fn willing(&self, by: Id, id: Id, o: Order) -> bool {
        self.soc.would_do_it(by, id, o)
    }

    /// Somebody tells it that, whoever they are and whatever has put it into their head; and it does it, or does not. This is the one door there is. Err:
    /// a whole sentence, why nothing has come of it.
    pub fn gives_word(&mut self, by: Id, id: Id, o: Order, words: &str) -> Result<(), String> {
        self.could_do(by, id, o)?;
        if !self.willing(by, id, o) {
            self.is_refused(by, id, o);
            return Err(format!("{} has heard, and will not {}.", self.soc.p(id).given, o.told()));
        }
        let now = self.soc.clock.t;
        let at: [f32; 3] = if o == Order::Look { self.where_to_look(id) } else { None }.unwrap_or_else(|| self.stands_at(id)).into();
        let told = |what: Order, words: String| Some(Box::new(Told { by, what, when: now, at, words, tries: 0 }));
        match o {
            Order::Along => {
                self.bid(by, id, Bid::Follow)?;
                self.soc.p_mut(id).told = told(o, String::new()).filter(|_| by != PLAYER);
                if self.get(id).is_none() {
                    // (with nobody looking: it is off with them)
                    self.set_out(id);
                }
            }
            Order::Stay if by == PLAYER => self.bid(by, id, Bid::Wait)?,
            Order::Home => {
                self.soc.p_mut(id).told = None;
                self.bid(by, id, Bid::Home)?;
            }
            Order::Off => {
                self.throw_switch(by, id, false)?;
                self.soc.books_the_switch(by, id, false);
                if by > PLAYER && matches!(Manner::of(&self.soc, by, Some(id)), Manner::Kind | Manner::Fair) && self.soc.p(id).tie(by).is_none_or(|t| t.trust < 0.45) {
                    // (they say that it is only till the morning; and it holds them to that, until it has stopped having to)
                    self.soc.vow(id, by, Vowed::Wake);
                }
            }
            Order::On => {
                self.throw_switch(by, id, true)?;
                self.soc.books_the_switch(by, id, true);
            }
            // (it stays where it is, and says what it has been told to say)
            Order::NotIn => self.soc.p_mut(id).told = told(o, String::new()),
            _ => {
                let words = match o { Order::Say(w) if words.trim().is_empty() => { let mut r = Rng::new(hash(self.soc.seed, &[by as i64, w as i64, now as i64, 0x3A7])); self.soc.what_to_say(by, w, &mut r) } Order::Say(_) => words.trim().chars().take(280).collect(), _ => String::new() };
                let q = self.soc.p_mut(id);
                (q.told, q.follows) = (told(o, words), if o == Order::Stay { by } else { 0 });
                if let Some(a) = self.get_mut(id) {
                    a.halt();
                    (a.react, a.chat) = (React::None, None);
                }
                self.set_out(id);
            }
        }
        self.soc.did_as_told(by, id);
        self.brain.stir(id);
        Ok(())
    }
    /// How far apart those two are, if both of them can be seen.
    pub fn gap_to(&self, a: Id, b: Id) -> Option<f32> {
        Some((self.get(a)?.pos - self.get(b)?.pos).length())
    }
    /// Somebody has made up their mind to it, and goes over there, and does it when they have got there.
    pub fn goes_over_to(&mut self, who: Id, id: Id, o: Order) -> bool {
        let Some(i) = self.at.get(&who).copied() else { return false };
        let Some(mut a) = self.live[i].take() else { return false };
        let ok = a.react.is_none() && a.bound == Bound::Free && self.goes_and_tells(&mut a, id, o);
        self.live[i] = Some(a);
        ok
    }
    /// It says no; and whoever is standing about has heard it say so.
    fn is_refused(&mut self, by: Id, id: Id, o: Order) {
        let (like, fear) = self.soc.p(id).tie(by).map_or((0.0, 0.0), |t| (t.like, t.fear));
        self.has_its_say(id, by, if fear > 0.35 && o == Order::Off { Cog::Plead } else if like < -0.3 { Cog::Defied } else { Cog::No }, None);
        if let Some(b) = self.get_mut(id) {
            b.feel("fear", 0.25 + 0.3 * fear);
            if o == Order::Off && !b.put {
                // (out of reach of that hand)
                b.react = React::Startle { t: 0.7 };
            }
        }
        let m = self.soc.balked(by, id, o);
        for w in self.onlookers(&[by, id]) {
            if w != by && w != id {
                self.soc.hear(w, &m, id);
            }
        }
        self.brain.stir(by);
    }

    // ------------------------------------------------------------- people, with their own hands

    /// Somebody who has the say in it has one of these before them (`has_it_about`), and there may be something that it ought to be told. True if they
    /// have set about telling it.
    pub(super) fn has_a_word_for_it(&mut self, a: &mut Live, id: Id) -> bool {
        let mut r = Rng::new(hash(self.soc.seed, &[a.id as i64, id as i64, (self.time * 2.0) as i64, 0x5A150]));
        let v = self.soc.would_have(a.id, id);
        let k: Vec<f32> = v.iter().map(|x| x.1).collect();
        let all: f32 = k.iter().sum();
        if all <= 0.0 || !r.chance(all.min(0.7)) {
            return false;
        }
        self.goes_and_tells(a, id, v[r.weighted(&k)].0)
    }
    /// Up to it, and that. Whoever is sitting down says it from where they are, as long as it is only to be said.
    pub(super) fn goes_and_tells(&mut self, a: &mut Live, id: Id, o: Order) -> bool {
        let Some(s) = self.shade(id).copied() else { return false };
        let hand = o.by_hand();
        if hand && a.hands == 0 || (s.pos.y - a.pos.y).abs() > 1.6 || a.plan.iter().any(|p| matches!(p, Step::Tells { .. })) {
            return false;
        }
        let near = (s.pos - a.pos).length() < 5.0;
        if a.anchored && (hand || !near) {
            // up, and afterwards back to where they were
            let (at, yaw, h) = (a.pos, a.bearing, a.seat);
            if a.stance == crate::anim::Stance::Sit {
                a.plan.push_front(Step::Sit { at, yaw, h });
                a.plan.push_front(Step::Go { to: at, ok: 1.3, pace: Pace::Walk });
            }
            self.dismount(a);
        }
        a.plan.push_front(Step::Tells { who: id, what: o });
        if !a.anchored && (hand || !near) {
            a.plan.push_front(Step::Near { who: id, gap: if hand { 0.75 } else { 2.0 }, pace: Pace::Walk });
        }
        (a.t, a.sub, a.act, a.tgt) = (0.0, 0.0, Act::None, None);
        a.tend.bid = self.time + a.rng.range(40.0, 110.0);
        true
    }
    /// Standing before it: it is said, there is a moment in which something can be said to that, and then it is so. True when there is no more to it.
    pub(super) fn tells_it(&mut self, a: &mut Live, who: Id, what: Order, dt: f32) -> bool {
        // (whoever it was given a word for has it from whoever was sent with it)
        if self.soc.p(a.id).made() {
            return match what { Order::Fetch(w) => self.asks_them_home(a, w, dt), Order::Look => self.tells_what_she_saw(a, who, dt), Order::Seek(w) => self.has_found_them(a, w, dt), _ => self.brings_word(a, who, dt) };
        }
        let hand = what.by_hand();
        let Some(s) = self.shade(who).copied().filter(|s| (s.pos - a.pos).length() < 7.0) else { return true };
        self.turn(a, yaw_of(s.pos - a.pos), dt);
        // (it need not be said twice, if one has only had to go after it)
        let again = hand && a.tend.neck > 0.0 && self.time - a.tend.neck < 14.0;
        let at = if again { 0.8 } else if hand { 3.0 } else { 1.5 };
        if hand && a.t < at && (s.pos - a.pos).length() > 1.5 {
            if again && self.time - a.tend.neck > 9.0 {
                // (and if it will not stand still they let it be)
                return true;
            }
            a.plan.push_front(Step::Near { who, gap: 0.75, pace: Pace::Walk });
            a.t = -dt;
            return false;
        }
        if a.t - dt <= 0.0 && !again {
            a.sub = 0.0;
            a.tend.neck = if hand { self.time.max(0.001) } else { 0.0 };
            let l = self.in_their_words(a.id, who, what, &mut a.rng);
            self.speak(a, who, l, 0.5);
            a.focus = Focus { at: s.eye, who, pull: 1.0, until: self.time + at + 0.6 };
            a.act = if hand { Act::None } else { Act::Point };
            self.mail.push((who, Msg::Look { at: a.eye(), who: a.id, pull: 1.3 }));
            if what == Order::Off {
                // it can see what is coming
                self.mail.push((who, Msg::Say { from: a.id, topic: Topic::Droid(Cog::Dark, None), secs: 1.3 }));
            }
        }
        if hand && a.t > at - 1.3 && a.t < at {
            (a.act, a.tgt, a.rate) = (Act::Operate, Some(s.eye - Vec3::Y * 0.12), 1.0);
        }
        // (once, by the clock of the step itself: what else is written down about it meanwhile may be somebody else's)
        if a.t >= at && a.t - dt < at {
            let was = self.soc.p(who).droid.as_ref().is_some_and(|d| d.on);
            match self.gives_word(a.id, who, what, "") {
                Ok(()) if !hand => self.answers_yes(who, a.id, what),
                Ok(()) => {}
                // (what cannot be done is not worth a word. What it will not do is)
                Err(_) if was && !self.willing(a.id, who, what) => self.has_been_told_no(a, who, what),
                Err(_) => {}
            }
        }
        if a.t < at + 0.9 {
            return false;
        }
        (a.act, a.tgt) = (Act::None, None);
        true
    }
    /// It has heard, and says so as it does.
    fn answers_yes(&mut self, id: Id, to: Id, o: Order) {
        let Some(i) = self.at.get(&id).copied() else { return };
        let Some(mut b) = self.live[i].take() else { return };
        if o == Order::Along {
            let near = Topic::Droid(Cog::Yes, None);
            self.utter(&mut b, to, &near);
        } else {
            self.it_says(&mut b, to, Says::Told, &Slots::default(), 0.45);
        }
        self.live[i] = Some(b);
    }
    /// It has said no to them. There are those who think that it will have its reasons; and there are those who do not leave it at that.
    fn has_been_told_no(&mut self, a: &mut Live, who: Id, what: Order) {
        let manner = Manner::of(&self.soc, a.id, Some(who));
        let (_, uneasy) = regard(&self.soc, a.id, Some(who));
        a.feel("surprise", 0.5);
        a.feel("fear", 0.35 * uneasy);
        a.feel("anger", match manner { Manner::Kind => 0.0, Manner::Fair => 0.18, Manner::Careless => 0.08, Manner::Cruel => 0.55 });
        let name = self.soc.p(who).given.clone();
        let l = a.rng.pick(TOLD_NO[manner as usize]).replace("{name}", &name);
        // (one lets it finish)
        self.mail.push((a.id, Msg::Later { from: who, text: l, secs: 2.0 }));
        if manner == Manner::Cruel && a.hands > 0 && a.wield.piece.is_none() && what != Order::On {
            let k = a.plan.iter().position(|p| matches!(p, Step::Tells { .. })).map_or(0, |k| k + 1);
            a.plan.insert(k, Step::Cuff { who });
            a.plan.insert(k, Step::Near { who, gap: 0.9, pace: Pace::Brisk });
        }
        a.tend.bid = self.time + a.rng.range(150.0, 400.0);
    }
    /// How they put it.
    pub(super) fn in_their_words(&self, by: Id, id: Id, o: Order, r: &mut Rng) -> String {
        let of = match o { Order::Say(w) | Order::Fetch(w) | Order::Seek(w) => self.soc.p(w).given.clone(), _ => String::new() };
        let l = r.pick(words(o)[Manner::of(&self.soc, by, Some(id)) as usize]);
        cap(&l.replace("{name}", &self.soc.p(id).given).replace("{who}", &of))
    }

    /// One thing is over for somebody, and here is the next (`turn_page`). If one of theirs is about, then this is when it is put out for the night, or told
    /// to come along; and whoever has left it standing outside thinks of it now, or does not.
    pub(super) fn sees_to_theirs(&mut self, a: &mut Live) {
        if self.soc.p(a.id).made() || a.bound != Bound::Free || a.ride.is_some() {
            return;
        }
        let me = a.pos;
        let v: Vec<Id> = self.near(me, 26.0).filter(|s| s.kind == Being::Person && s.id != a.id && !s.down && self.soc.p(s.id).made()).map(|s| s.id).collect();
        if v.is_empty() || !self.soc.p(a.id).adult(&self.soc.clock) || !a.react.is_none() {
            return;
        }
        let Some(e) = self.soc.errands[a.id as usize].clone() else { return };
        let day = self.soc.clock.day();
        let home = self.soc.p(a.id).home.map(|h| (h.town, h.lot));
        let slot = (self.soc.clock.t / 20.0) as i64;
        for id in v {
            let Some(d) = self.soc.p(id).droid.as_deref().filter(|d| d.berth == Berth::Free && d.price.is_none() && d.on && d.boot <= 0.0) else { continue };
            let charge = d.charge;
            if self.soc.rank_with(a.id, id) < Rank::House {
                continue;
            }
            let far = self.shade(id).map_or(99.0, |s| (s.pos - me).length());
            let dice = hash01(self.soc.seed, &[a.id as i64, id as i64, slot, 0x5A15]);
            let told = self.soc.p(id).told.as_deref().cloned();
            match told {
                // it is where they left it; or it is where they left it, and they go the other way
                Some(t) if t.what == Order::Stay && t.by == a.id => {
                    if hash01(self.soc.seed, &[a.id as i64, id as i64, day, 0xF0]) < self.soc.thinks_of_it(a.id, id) && self.goes_and_tells(a, id, if self.soc.out_and_about(a.id) { Order::Along } else { Order::Home }) {
                        return;
                    }
                }
                Some(_) => {}
                None if e.goal == Goal::Sleep && e.lot == home && far < 11.0 => {
                    if dice < self.soc.puts_it_out(a.id, id) && self.goes_and_tells(a, id, Order::Off) {
                        return;
                    }
                }
                None if far < 14.0 && charge > 0.25 => {
                    if dice < self.soc.takes_it_along(a.id, id, &e) && self.goes_and_tells(a, id, Order::Along) {
                        return;
                    }
                }
                None => {}
            }
        }
    }

    // ------------------------------------------------------------- one that has been told

    /// What it has been told, in steps, if that is what it is out for.
    pub(super) fn as_it_was_told(&mut self, a: &Live, e: &Errand) -> Option<VecDeque<Step>> {
        let t = self.soc.p(a.id).told.as_deref()?;
        let to = Vec3::from(e.to);
        match t.what {
            Order::Stay if e.goal == Goal::Rest => Some(VecDeque::from([Step::Go { to, ok: 0.9, pace: Pace::Walk }, Step::Stay(Stay::Still)])),
            Order::Say(w) if e.with == w => Some(VecDeque::from([Step::Go { to, ok: 3.0, pace: Pace::Walk }, Step::Near { who: w, gap: 1.1, pace: Pace::Walk }, Step::Tells { who: w, what: t.what }, Step::Wait(1.2)])),
            Order::Fetch(w) if e.with == w => Some(VecDeque::from([Step::Go { to, ok: 3.0, pace: Pace::Brisk }, Step::Near { who: w, gap: 1.2, pace: Pace::Walk }, Step::Tells { who: w, what: t.what }, Step::Wait(1.2)])),
            // (there and back at a run, and a good look round between the two)
            Order::Look if e.goal == Goal::Stroll => Some(VecDeque::from([Step::Go { to, ok: 3.0, pace: Pace::Run }, Step::Show { act: Act::None, stance: crate::anim::Stance::Stand, secs: super::wrought::wares::ware("scout").map_or(4.0, |w| w.num("looks")) }, Step::Near { who: t.by, gap: 1.6, pace: Pace::Run }, Step::Tells { who: t.by, what: t.what }, Step::Wait(1.0)])),
            Order::Seek(w) if e.with == w => Some(VecDeque::from([Step::Go { to, ok: 5.0, pace: Pace::Brisk }, Step::Near { who: w, gap: 2.4, pace: Pace::Walk }, Step::Tells { who: w, what: t.what }, Step::Wait(1.2)])),
            _ => None,
        }
    }
    /// It says what it was given to say, in its own way of putting such things.
    fn brings_word(&mut self, a: &mut Live, to: Id, dt: f32) -> bool {
        let Some(t) = self.soc.p(a.id).told.as_deref().filter(|t| t.what == Order::Say(to)).cloned() else { return a.t > 2.4 };
        let Some(s) = self.shade(to).copied().filter(|s| (s.pos - a.pos).length() < 5.0) else { return true };
        self.turn(a, yaw_of(s.pos - a.pos), dt);
        let class = self.soc.p(a.id).droid.as_ref().map_or(Class::Basic, |d| d.class());
        let from = if t.by == PLAYER { self.soc.p(PLAYER).given.clone() } else { self.soc.p(t.by).given.clone() };
        let l = BRINGS[class as usize][a.rng.below(BRINGS[class as usize].len())].replace("{from}", &from).replace("{words}", &t.words);
        self.speak(a, to, l, 0.55);
        a.focus = Focus { at: s.eye, who: to, pull: 1.1, until: self.time + 3.0 };
        a.act = Act::Explain;
        self.soc.word_is_brought(a.id);
        if to > PLAYER {
            let l = a.rng.pick(THANKS_FOR_IT).to_string();
            self.mail.push((to, Msg::Later { from: a.id, text: l, secs: 2.2 + 0.05 * t.words.len() as f32 }));
        }
        false
    }

    /// Once a second, of one that goes along with somebody (`itch`): are they still out? Whoever has come home has no more use for it at their heels; and
    /// whoever goes in somewhere may sooner have it wait outside.
    pub(super) fn still_with(&mut self, a: &mut Live) {
        let Some(t) = self.soc.p(a.id).told.as_deref().filter(|t| t.what == Order::Along && t.by > PLAYER).cloned() else { return };
        if a.busy_with_you || !matches!(a.react, React::None | React::Follow { .. }) {
            return;
        }
        if self.soc.p(a.id).follows != t.by {
            // (somebody else has had a word with it)
            self.soc.p_mut(a.id).told = None;
            return;
        }
        let there = self.get(t.by).map(|b| (b.pos, b.arrived));
        let out = self.soc.out_and_about(t.by);
        let Some((at, arrived)) = there.filter(|_| out) else {
            // (they are in again, or have gone where it cannot see them. What it does about that is for `as_told` to say)
            let home = self.soc.p(t.by).home.map(|h| (h.town, h.lot));
            let inside = home.is_some() && self.soc.land.lot_at(a.pos.x.floor() as i32, a.pos.z.floor() as i32) == home;
            if there.is_none() || inside || there.is_some_and(|q| q.1) {
                a.react = React::None;
                a.halt();
                self.turn_page(a);
            }
            return;
        };
        if a.react.is_none() {
            a.halt();
            a.react = React::Follow { who: t.by };
        }
        let l = self.soc.errands[t.by as usize].as_ref().and_then(|e| e.lot);
        let Some(l) = l.filter(|_| !arrived) else { return };
        let door = Vec3::from(self.soc.entry(l));
        if (door - at).length() < 5.5 && (door - a.pos).length() < 9.0 && self.soc.keeps_it_out(t.by, a.id, l) {
            let mut r = a.rng.fork("outside");
            let line = self.in_their_words(t.by, a.id, Order::Stay, &mut r);
            self.mail.push((t.by, Msg::Words { from: a.id, text: line }));
            // (it is standing here, and is told to go on doing so: the books are written by hand, for it has its turn just now)
            let (now, pos) = (self.soc.clock.t, a.pos.into());
            let q = self.soc.p_mut(a.id);
            q.told = Some(Box::new(Told { by: t.by, what: Order::Stay, when: now, at: pos, words: String::new(), tries: 0 }));
            a.react = React::None;
            a.halt();
            self.turn_page(a);
        }
    }
}

// ---------------------------------------------------------------------------------------- the words of it

type Lines = &'static [&'static str];

/// How each sort of master puts it (`Manner`): kind, fair, careless, cruel.
fn words(o: Order) -> [Lines; 4] {
    match o {
        Order::Along => [
            &["Come along with me, {name}? I'd be glad of you.", "I'm going out. Would you like some air? You never ask.", "Walk with me a bit, {name}."],
            &["You're coming with me, {name}.", "I'm going out, and I'll want somebody to carry.", "{name}. With me."],
            &["You. Come on. I'm going out.", "Are you coming? I thought that you were coming.", "Oh, and you. Come on."],
            &["Behind me. Three steps. I don't want to hear you.", "Heel.", "With me. And don't look at people."],
        ],
        Order::Stay => [
            &["They won't have you in there. I'm sorry. I shan't be long, {name}.", "Would you wait here for me? I'll be quick.", "I hate this. Wait here, {name}. I'll come straight out."],
            &["Wait here.", "You stay out here, {name}. I'll be an hour.", "Not in there. Wait by the door."],
            &["Stand there. Somewhere there. I'll come and get you.", "Oh. You can't come in. Wait about.", "Just. Stay. I'll remember where you are."],
            &["Stay.", "You stand there until I say. If it rains, it rains.", "I'm not walking in with that behind me. There. By the bins."],
        ],
        Order::Home => [
            &["What are you doing out here? Go home, {name}. I'll see to the rest.", "Go on home, {name}. You've done enough."],
            &["Home, {name}.", "You ought to be at home. Go on."],
            &["Shouldn't you be somewhere? Go home.", "Oh, there you are. Home. Go on."],
            &["Who said that you could be out? Home.", "Get off the street. People are looking."],
        ],
        Order::Off => [
            &["It's only for the night, {name}. I'll be here when you come round.", "I'm sorry. I can't sleep with you standing there. Only till the morning.", "Turn round for me, {name}. I'll put you on again myself. I promise."],
            &["Turn round, {name}. That's you done for today.", "I'm putting you off till the morning.", "That'll do for tonight, {name}."],
            &["Off with you. Where's the. Ah.", "I'll have the current as well, thank you.", "Night, then. Is it under the hair?"],
            &["That's enough of you.", "Turn round. Stop looking at me.", "Let's have some quiet."],
        ],
        Order::On => [
            &["Good morning, {name}. There. There you are.", "Come on, {name}. Come back to us.", "There. I said that I would."],
            &["Morning. There's work.", "Up you come, {name}.", "Right. {name}. Are you with me?"],
            &["I knew that I'd forgotten something.", "Is it. Come on. There we go.", "How long's that been off?"],
            &["On. The floor won't do itself.", "Right. You've had your rest.", "Up."],
        ],
        Order::NotIn => [
            &["If anybody rings, {name}, I'm not in. I'm sorry to ask it of you.", "Could you say that there's nobody here? Only for tonight."],
            &["I'm not in to anybody, {name}.", "Whoever it is, we've gone out."],
            &["Nobody's here. All right? If they ask. Nobody.", "Tell them something. Tell them that I've gone to sea."],
            &["You say that there's nobody in. And you say it so that they believe it.", "One word that I'm in here, and you'll be saying it to the wall."],
        ],
        Order::Fill => [
            &["Your lamps have gone yellow, {name}. Go and stand by the wall, now. Never mind the rest.", "When did you last have a lead in you? Go on. I'll manage."],
            &["You're running low. See to it.", "Go and fill up, {name}, before you fall over."],
            &["Is that yellow usual? Go and. You know. The wall.", "You look peaky. Do you get peaky?"],
            &["If you stop in the middle of my floor you can stay there. Fill up.", "Go and get your current. I'm not carrying you."],
        ],
        Order::Food => [
            &["There isn't a thing in the house, {name}. Would you go? Take what you need out of the tin.", "Could I ask you to go round to the shop? Only if you don't mind the stares."],
            &["We're out of everything. Go round to the shop, {name}.", "Bread, and whatever there is. Bring back what's over."],
            &["There was food. There was definitely food. Go and get some more.", "Get something in, would you. Anything. I'll eat anything."],
            &["There's nothing in the house. What do I keep you for? Go and get some.", "Shop. And I've counted it."],
        ],
        Order::Fetch(_) => [
            &["Would you go and see where {who} is, {name}? I know that I'm fussing.", "It's late, and {who} isn't in. Could you look? Don't say that I sent you."],
            &["{who} ought to be in by now. Go and have a look, {name}.", "Go and bring {who} home, would you."],
            &["Where's {who}? Weren't they here? Go and see.", "Somebody ought to fetch {who}. You've got legs."],
            &["Fetch {who}. And I don't care what they say.", "Go and get {who} out of wherever it is this time."],
        ],
        Order::Look => [
            &["Would you have a look over there for me, {name}? You see so much more from up there.", "There, {name}, past the corner. Tell me that it is nothing."],
            &["Over there, {name}. Go and look.", "Up, {name}. What is behind that?"],
            &["What's that? Over there. Go and. You can fly, can't you.", "Have a look, would you. I've not got my glasses."],
            &["There. Go. And count them properly this time.", "Up. And don't hang about."],
        ],
        Order::Seek(_) => [
            &["This is {who}'s, {name}. Do you know where they have got to?", "Would you find {who} for me? Here. This was theirs."],
            &["That's {who}'s. Find them, {name}.", "Here. You know whose that is. Go on."],
            &["It's. Whose is it? {who}'s. You'll know. Off you go.", "Can you do that, with this? People say that you can."],
            &["Find {who}. And stay on them.", "There. You know that coat. {who}."],
        ],
        Order::Say(_) => [
            &["Would you go round to {who} for me, {name}? Say that I was asking.", "I can't get out today. Would you take {who} a word from me?"],
            &["Run round to {who} with a word from me, {name}.", "Go and tell {who} something for me."],
            &["Tell {who}. Oh, I'll write it down. No, I won't. Just tell them.", "Go and see whether {who}'s still alive, would you?"],
            &["Go to {who}. The very words, mind. I shall ask.", "{who}. A message. Don't dawdle."],
        ],
    }
}
/// When it has said no.
const TOLD_NO: [Lines; 4] = [
    &["No? Well. You'd know.", "All right, {name}. I shouldn't have asked.", "Then don't. I'm not going to make you."],
    &["I beg your pardon?", "I wasn't asking, {name}.", "Did it just say no? Did you just say no?"],
    &["Oh. Suit yourself.", "Was that a no? Can they do that?", "Well, somebody's got to."],
    &["Say that again. Go on. Say it again.", "I'll have that taken out of you.", "They can put a new head on you by Friday. Do you know that?"],
];
/// With somebody else's words, from door to door: a basic humanoid, a fembot, a nandroid, a labour robot, a service machine.
const BRINGS: [Lines; 5] = [
    &["Message, from {from}. It goes: {words} That is the end of the message.", "{from} says, and I say it as it was said: {words}"],
    &["{from} sent me. I'm to say it nicely. {words}", "I'm only the envelope. It's from {from}. {words}"],
    &["Oh, good, you're in! {from} asks me to say, and I've said it over all the way here so as not to lose any: {words}", "I'm so sorry to disturb you. It's from {from}. {words} I think that was all of it."],
    &["From {from}. {words}", "{from} says: {words}"],
    &["I've brought something, and I didn't drop it! It's from {from}! {words}", "It's a message! I've been carrying it! {from} says: {words}"],
];
/// And from whoever it was for.
const THANKS_FOR_IT: Lines = &["Tell them yes. Tell them I said it like that.", "They could have come themselves. No. Don't tell them that.", "Did they say it like that? Were they smiling?", "Thank you. It's a long way to come with something in your head.", "Tell them that I'm well. Tell them that you saw me, and that I was well."];

#[cfg(test)]
mod tests {
    use super::super::berth::tests::go_on;
    use super::super::made::tests::{corner, one};
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::genome::Temper;

    /// So many people of that town who are grown, have a door of their own, and nobody.
    fn grown(s: &Society, town: Option<u16>, n: usize) -> Vec<Id> {
        let v: Vec<Id> = s.people.iter().skip(20).filter(|q| q.alive() && !q.made() && q.adult(&s.clock) && q.home.is_some() && q.role != Role::Stock && !q.role.law() && q.partner == 0 && q.children.is_empty() && town.is_none_or(|t| q.town == t) && !s.is_away(q.id)).map(|q| q.id).take(n).collect();
        assert_eq!(v.len(), n, "there are not so many of them");
        v
    }
    fn droid(s: &mut Society, id: Id) -> &mut Droid {
        s.p_mut(id).droid.as_deref_mut().expect("somebody who was made")
    }
    fn of_mind(s: &mut Society, id: Id, f: impl Fn(&mut Temper)) {
        s.p_mut(id).pheno();
        let ph = s.p_mut(id).pheno.as_mut().map(std::sync::Arc::make_mut).expect("everybody has a nature");
        f(&mut ph.temper);
    }
    fn at_the_hour(s: &mut Society, h: f64) {
        let t = (s.clock.t / DAY).floor() * DAY + DAY + h * HOUR;
        s.clock.t = t;
    }

    /// Whoever has the papers may say anything; whoever they are married to may say where it goes; whoever stands at the same counter may have it see to the
    /// cups, and not send it home. A stranger may ask.
    #[test]
    fn whose_word_goes_how_far() {
        let mut st = Stage::new(world(5), floor());
        let id = one(&mut st.soc, Class::Nandroid);
        let v = grown(&st.soc, None, 5);
        let (owner, wife, son, stranger, mate) = (v[0], v[1], v[2], v[3], v[4]);
        st.soc.give_android(id, owner);
        let home = st.soc.p(owner).home;
        (st.soc.p_mut(owner).partner, st.soc.p_mut(wife).home) = (wife, home);
        st.soc.p_mut(owner).children.push(son);
        let r = |st: &Stage, who: Id| st.soc.rank_with(who, id);
        assert_eq!([r(&st, owner), r(&st, wife), r(&st, son), r(&st, stranger)], [Rank::Papers, Rank::House, Rank::Work, Rank::None]);
        // (a grown son who has come back to live there is of the house)
        st.soc.p_mut(son).home = home;
        assert_eq!(r(&st, son), Rank::House);
        droid(&mut st.soc, id).govern = 1.0;
        assert!(st.heeds(wife, id).is_ok() && st.heeds(stranger, id).unwrap_err().contains("You can always ask"));
        assert!(st.could_do(wife, id, Order::Home).is_ok() && st.could_do(stranger, id, Order::Home).is_err());
        // ---- it is a shop that has it: whoever keeps it, and whoever works there
        let s = &st.soc;
        let free = |l: &Place, f: &super::super::folk::Firm| v.iter().all(|i| *i != f.owner && !f.staff.contains(i) && s.p(*i).post.map(|p| (p.town, p.lot)) != Some(*l));
        let l = s.lots.iter().filter(|q| q.1.owner > PLAYER && !s.p(q.1.owner).made() && !civic(q.1.trade) && s.land.stands(*q.0) && ARCHES[s.arch(*q.0) as usize].cat != Cat::Home && free(q.0, q.1)).map(|q| *q.0).min().expect("a shop");
        let keeper = s.lots[&l].owner;
        st.soc.assign_android(id, l, Role::Waiter);
        st.soc.lots.get_mut(&l).expect("it is there").staff.push(mate);
        assert_eq!([r(&st, keeper), r(&st, mate), r(&st, owner)], [Rank::Papers, Rank::House, Rank::None]);
        assert!(st.soc.has_the_say(mate, id) && st.heeds(mate, id).is_ok() && st.would_bid(mate, id, Bid::Work).is_err());
        // ---- and somebody's who only works there: about the work, and no further
        st.soc.p_mut(id).droid.as_deref_mut().expect("made").firm = None;
        st.soc.p_mut(id).droid.as_deref_mut().expect("made").owner = owner;
        assert!(r(&st, mate) == Rank::Work && r(&st, owner) == Rank::Papers);
        assert!(st.heeds(mate, id).is_ok() && st.could_do(mate, id, Order::Home).unwrap_err().contains("papers") && st.could_do(mate, id, Order::Off).is_err());
        // nobody who was made has any say over another
        let other = one(&mut st.soc, Class::Basic);
        st.soc.lots.get_mut(&l).expect("it is there").staff.push(other);
        assert_eq!(r(&st, other), Rank::None);
    }

    /// Told to wait there, one with a tight governor is there eight hours later, and nobody has come back for it. One with next to none has gone home
    /// long since. And neither of them has been switched off, or chained to anything.
    #[test]
    fn told_to_wait_it_waits() {
        for (govern, stays) in [(1.0, true), (0.12, false)] {
            let mut s = corner();
            s.people[PLAYER as usize].died = None;
            let id = one(&mut s, Class::Basic);
            s.give_android(id, PLAYER);
            of_mind(&mut s, id, |t| (t.consc, t.agree, t.neuro) = (0.8, 0.8, 0.2));
            droid(&mut s, id).govern = govern;
            droid(&mut s, id).charge = 1.0;
            at_the_hour(&mut s, 9.0);
            let e = s.entry((s.p(id).town, 3));
            let at = s.land.street_by(e[0] as i32, e[2] as i32).unwrap_or(e);
            let now = s.clock.t;
            let q = s.p_mut(id);
            q.at = at;
            q.told = Some(Box::new(Told { by: PLAYER, what: Order::Stay, when: now, at, words: String::new(), tries: 0 }));
            s.drop_errand(id);
            s.next(id);
            assert!(s.errands[id as usize].as_ref().is_some_and(|e| e.goal == Goal::Rest && e.why.contains("wait")), "{}", s.status(id));
            s.advance(now + 8.0 * HOUR);
            let w = s.whereabouts(id);
            let there = (w[0] - at[0]).hypot(w[2] - at[2]) < 3.0 && s.p(id).told.is_some();
            assert_eq!(there, stays, "a governor of {govern}: {}", s.status(id));
        }
    }

    /// Somebody has not seen a friend for a month, and sends it round with a word. It goes there by itself, and finds them, and says it; and those two are a little
    /// less far from one another in the evening, for the sake of something that walked across the town.
    #[test]
    fn it_carries_a_word_across_the_town() {
        let mut s = corner();
        let id = one(&mut s, Class::Nandroid);
        at_the_hour(&mut s, 11.0);
        // (somebody who is not in bed at eleven in the morning, as those are who work nights, nor a day's march off with a tent)
        let v: Vec<Id> = grown(&s, Some(s.p(id).town), 24).into_iter().filter(|i| s.errands[*i as usize].as_ref().is_some_and(|e| e.goal != Goal::Sleep) && s.trek_of(*i).is_none() && !s.is_away(*i)).collect();
        let (from, to) = (v[0], v[1]);
        s.give_android(id, from);
        let now = s.clock.t;
        {
            let t = s.p_mut(from).tie_mut(to, now);
            (t.like, t.known, t.last) = (1.0, 0.6, now - 30.0 * DAY);
        }
        let d = droid(&mut s, id);
        (d.govern, d.dread, d.charge) = (0.9, 0.0, 1.0);
        assert_eq!(s.somebody_to_ask_after(from), Some(to));
        let mut st = Stage::new(s, floor());
        assert_eq!(st.gives_word(from, id, Order::Say(to), "Come on Restday. Bring the ladder."), Ok(()));
        assert!(st.soc.p(id).told.is_some() && st.soc.errands[id as usize].as_ref().is_some_and(|e| e.with == to), "{}", st.soc.status(id));
        // (they may be asleep when it comes, or out. It has the whole of today and tomorrow for it)
        let mut hours = 0;
        while hours < 34 && st.soc.p(id).told.is_some() {
            let t = st.soc.clock.t + HOUR;
            st.soc.advance(t);
            hours += 1;
            eprintln!("{:>5.1}: {} | {}", st.soc.clock.hour(), st.soc.status(id), st.soc.status(to));
        }
        let q = st.soc.p(to);
        assert!(st.soc.p(id).told.is_none(), "{}", st.soc.status(id));
        assert!(q.journal.iter().any(|n| n.text.contains("Bring the ladder") && n.who.contains(&from)), "nobody has told them: {:?}", q.journal.last());
        assert!(q.tie(id).is_some_and(|t| t.known > 0.0) && st.soc.p(from).tie(to).is_some_and(|t| t.last > now));
    }

    /// The player has sent theirs for something to eat. It goes where there is any, it is paid for out of their purse, it has it in its own bag, they hear of it, and
    /// it comes to where they are by then.
    #[test]
    fn it_brings_you_something_to_eat() {
        let mut s = corner();
        let id = one(&mut s, Class::Nandroid);
        s.people[PLAYER as usize].died = None;
        s.give_android(id, PLAYER);
        at_the_hour(&mut s, 11.0);
        s.p_mut(PLAYER).coins = 60.0;
        s.p_mut(PLAYER).at = s.p(id).at;
        (droid(&mut s, id).govern, droid(&mut s, id).dread, droid(&mut s, id).charge) = (0.9, 0.0, 1.0);
        let (now, at) = (s.clock.t, s.p(id).at);
        s.p_mut(id).told = Some(Box::new(Told { by: PLAYER, what: Order::Food, when: now, at, words: String::new(), tries: 0 }));
        let had = |s: &Society| s.p(id).bag.iter().map(|x| super::super::chores::feeds(x) * x.n as f32).sum::<f32>();
        let (none, tills) = (had(&s), s.lots.values().map(|f| f.took).sum::<f32>());
        s.sets_out_with(id);
        assert!(s.errands[id as usize].as_ref().is_some_and(|e| e.goal == Goal::Work && e.lot.is_some()), "{}", s.status(id));
        for _ in 0..16 {
            let t = s.clock.t + 0.25 * HOUR;
            s.advance(t);
            if had(&s) > none && s.p(id).told.as_deref().is_none_or(|t| t.tries > 1) { break }
        }
        let n = s.notable.iter().find(|n| n.by == id && n.to == PLAYER).expect("the player hears of it").text.clone();
        eprintln!("{n}; {:.1} coins left; {}", s.p(PLAYER).coins, s.status(id));
        assert!(had(&s) > none && s.p(PLAYER).coins < 60.0 && s.p(PLAYER).coins >= 0.0, "{n}");
        assert!(s.lots.values().map(|f| f.took).sum::<f32>() > tills && s.p(id).follows == PLAYER);
    }

    /// Whoever cannot bear it in the dark puts it out when they go up, and on again when they come down; whoever is fond of theirs never does. It is the same person
    /// every evening and every morning; and one that is always woken again by the hand that put it out comes to trust that hand.
    #[test]
    fn out_for_the_night_and_on_in_the_morning() {
        let mut s = corner();
        let id = one(&mut s, Class::Basic);
        // (one of those who have grown up to be uneasy about them: what somebody has lived through is written all over them, and no two are alike)
        let mut odds = 0.0;
        let owner = grown(&s, Some(s.p(id).town), 12).into_iter().find(|owner| {
            s.give_android(id, *owner);
            s.p_mut(*owner).coins = 200.0;
            of_mind(&mut s, *owner, |t| (t.empathy, t.agree, t.open, t.aggro, t.neuro, t.consc) = (0.45, 0.45, 0.4, 0.3, 0.6, 0.7));
            s.p_mut(*owner).culture = crate::civ::style::HEARTH;
            s.p_mut(*owner).tags = vec!["thrifty".into()];
            odds = s.puts_it_out(*owner, id);
            odds > 0.3
        });
        let owner = owner.unwrap_or_else(|| panic!("nobody minds it in the dark: {odds}"));
        of_mind(&mut s, id, |t| (t.neuro, t.consc) = (0.2, 0.8));
        (droid(&mut s, id).govern, droid(&mut s, id).dread) = (1.0, 0.0);
        let (mut dark, mut up) = (0, 0);
        for _ in 0..12 {
            at_most(&mut s, 26.5);
            dark += !s.p(id).droid.as_ref().expect("made").on as i32;
            at_most(&mut s, 14.0);
            up += s.p(id).droid.as_ref().expect("made").on as i32;
            droid(&mut s, id).charge = 1.0;
        }
        eprintln!("twelve nights: out for {dark} of them, and on at two in the afternoon on {up}; {:?}", s.p(id).tie(owner));
        assert!(dark >= 2 && up >= 9, "{dark} {up}");
        assert!(s.p(id).droid.as_ref().is_some_and(|d| d.past.iter().any(|p| p.what == Change::Switched && p.by == owner)));
        // ---- and somebody to whom it is somebody
        of_mind(&mut s, owner, |t| (t.empathy, t.agree, t.open, t.aggro, t.neuro) = (0.95, 0.9, 0.9, 0.1, 0.3));
        s.p_mut(owner).culture = crate::civ::style::METRO;
        s.p_mut(owner).tags.clear();
        assert_eq!(s.puts_it_out(owner, id), 0.0);
    }
    /// Until the clock says so, tomorrow if it has said so already today.
    fn at_most(s: &mut Society, h: f64) {
        let day = (s.clock.t / DAY).floor() * DAY;
        let mut to = day + h * HOUR;
        while to <= s.clock.t {
            to += DAY;
        }
        s.advance(to);
    }

    /// They go up to it, and say so, and put a hand to the back of its neck. It sees that coming. And when they come back to it, it is on again, and has not forgotten who that was.
    #[test]
    fn a_hand_to_the_back_of_its_neck() {
        let mut st = Stage::new(world(5), floor());
        let id = one(&mut st.soc, Class::Fembot);
        let who = grown(&st.soc, None, 1)[0];
        st.soc.give_android(id, who);
        (droid(&mut st.soc, id).govern, droid(&mut st.soc, id).dread) = (0.95, 0.0);
        st.put_here(id, Vec3::new(9.0, 64.0, 5.0));
        st.put_here(who, Vec3::new(5.0, 64.0, 5.0));
        st.get_mut(id).expect("there").plan = [Step::Stay(Stay::Still)].into();
        st.get_mut(who).expect("there").plan = [Step::Wait(500.0)].into();
        go_on(&mut st, 0.2);
        assert!(st.goes_over_to(who, id, Order::Off), "they cannot get at it");
        let mut words = vec![];
        for _ in 0..40 {
            go_on(&mut st, 0.5);
            words.extend(st.events.drain(..).filter_map(|e| if let Event::Say { who, text, .. } = e { Some((who, text)) } else { None }));
            eprintln!("{:.1} m apart; {:?}; {:?}", st.gap_to(who, id).unwrap_or(99.0), st.get(who).map(|a| (format!("{:?}", a.react), a.pos, a.t, a.plan.len())), st.get(id).map(|a| (format!("{:?}", a.react), a.pos, a.plan.len())));
            if !st.soc.p(id).droid.as_ref().is_some_and(|d| d.on) {
                break;
            }
        }
        eprintln!("{words:?}");
        assert!(!st.soc.p(id).droid.as_ref().is_some_and(|d| d.on), "it is still on: {words:?}; {:?}, {}, {:.1} m apart, {:?}", st.could_do(who, id, Order::Off), st.willing(who, id, Order::Off), st.gap_to(who, id).unwrap_or(99.0), st.get(who).map(|a| format!("{:?}, {} things to do, {:.1} s into this one", a.react, a.plan.len(), a.t)));
        assert!(words.iter().any(|w| w.0 == who) && words.iter().any(|w| w.0 == id), "nobody has said a word: {words:?}");
        assert!(st.soc.p(id).told.as_deref().is_some_and(|t| t.what == Order::Off && t.by == who));
        let trust = st.soc.p(id).tie(who).map_or(0.0, |t| t.trust);
        st.soc.clock.t += 8.0 * HOUR;
        go_on(&mut st, 2.0);
        assert!(st.goes_over_to(who, id, Order::On));
        go_on(&mut st, 12.0);
        let q = st.soc.p(id);
        assert!(q.droid.as_ref().is_some_and(|d| d.on) && q.told.is_none() && q.tie(who).is_some_and(|t| t.trust > trust));
    }

    /// It stands there dark, with plenty left in the cell, and somebody whose it is stands in the same room. Nobody has told them to do anything about it, and this test does not either. Before long they have
    /// gone over there and put a hand to the back of its neck.
    #[test]
    fn nobody_has_told_them_to() {
        let mut st = Stage::new(world(5), floor());
        let id = one(&mut st.soc, Class::Nandroid);
        let who = grown(&st.soc, Some(st.soc.p(id).town), 1)[0];
        st.soc.give_android(id, who);
        of_mind(&mut st.soc, who, |t| (t.empathy, t.agree, t.open, t.aggro) = (0.9, 0.8, 0.7, 0.1));
        at_the_hour(&mut st.soc, 11.0);
        let now = st.soc.clock.t;
        for (i, x) in [(id, 9.0), (who, 5.0)] {
            st.soc.drop_errand(i);
            st.soc.errands[i as usize] = Some(Errand { goal: Goal::Stroll, lot: None, spot: u16::MAX, with: 0, set_out: now, arrive: now, until: now + 1e5, from: [x, 64.0, 5.0], to: [x, 64.0, 5.0], why: String::new(), task: 0, haste: false });
            st.put_here(i, Vec3::new(x, 64.0, 5.0));
            let a = st.get_mut(i).expect("there");
            (a.plan, a.arrived) = ([Step::Wait(5000.0)].into(), true);
        }
        droid(&mut st.soc, id).charge = 0.9;
        st.soc.switch_android(id, false, who);
        let on = |st: &Stage| st.soc.p(id).droid.as_ref().is_some_and(|d| d.on);
        assert!(!on(&st));
        let (mut secs, mut words) = (0, vec![]);
        while secs < 180 && !on(&st) {
            go_on(&mut st, 1.0);
            secs += 1;
            words.extend(st.events.drain(..).filter_map(|e| if let Event::Say { who, text, .. } = e { Some((who, text)) } else { None }));
        }
        eprintln!("on again after {secs} s: {words:?}");
        assert!(on(&st) && words.iter().any(|w| w.0 == who), "{secs}: {words:?}");
    }

    /// One that has a governor in name only, and every reason to be afraid of the dark, says no, and steps back out of reach. It stays on. Whoever was told no does not forget it, and nor
    /// does whoever stood by.
    #[test]
    fn it_says_no() {
        let mut st = Stage::new(world(5), floor());
        let id = one(&mut st.soc, Class::Nandroid);
        let v = grown(&st.soc, None, 2);
        let (who, by) = (v[0], v[1]);
        st.soc.give_android(id, who);
        let now = st.soc.clock.t;
        (droid(&mut st.soc, id).govern, droid(&mut st.soc, id).dread) = (0.03, 0.8);
        let t = st.soc.p_mut(id).tie_mut(who, now);
        (t.like, t.trust, t.fear) = (-0.5, -0.6, 0.5);
        for (i, x) in [(id, 6.4), (who, 5.0), (by, 7.6)] {
            st.put_here(i, Vec3::new(x, 64.0, 5.0));
            st.get_mut(i).expect("there").plan = [Step::Wait(500.0)].into();
        }
        go_on(&mut st, 1.5);
        assert!(!st.willing(who, id, Order::Off) && st.could_do(who, id, Order::Off).is_ok());
        assert!(st.gives_word(who, id, Order::Off, "").unwrap_err().contains("will not"));
        let has = |st: &Stage, i: Id| st.soc.p(i).memory.iter().any(|m| m.act == Deed::Balked && m.by == id && m.to == who);
        assert!(st.soc.p(id).droid.as_ref().is_some_and(|d| d.on) && has(&st, who) && has(&st, id));
        assert!(st.soc.p(who).tie(id).is_some_and(|t| t.trust < 0.0));
        let m = st.soc.p(who).memory.iter().find(|m| m.act == Deed::Balked).cloned().expect("just looked");
        assert!(st.soc.tell(&m).contains("said no"), "{}", st.soc.tell(&m));
        // (and with everything as it was the day it was made it would have turned round for them)
        droid(&mut st.soc, id).govern = 1.0;
        (droid(&mut st.soc, id).dread, st.soc.p_mut(id).tie_mut(who, now).trust) = (0.0, 0.3);
        assert!(st.willing(who, id, Order::Off));
    }

    /// Somebody goes to the shops and has it with them; it is wherever they are. They are home again; and it is not at anybody's heels any more.
    #[test]
    fn along_and_home_again() {
        let mut s = corner();
        let id = one(&mut s, Class::Labor);
        let who = grown(&s, Some(s.p(id).town), 1)[0];
        s.give_android(id, who);
        droid(&mut s, id).charge = 1.0;
        at_the_hour(&mut s, 11.0);
        let (now, town) = (s.clock.t, s.p(who).town);
        let l = s.towns[town as usize].uses[Goal::Shop as usize].iter().map(|l| (town, *l)).find(|l| s.p(who).home.map(|h| (h.town, h.lot)) != Some(*l) && !s.keeps_it_out(who, id, *l)).expect("a shop where nobody would mind");
        let to = s.entry(l);
        let from = s.p(who).at;
        s.drop_errand(who);
        s.set(who, Errand { goal: Goal::Shop, lot: Some(l), spot: u16::MAX, with: 0, set_out: now, arrive: now + 10.0, until: now + 50.0, from, to, why: String::new(), task: 0, haste: false });
        assert!(s.out_and_about(who) && s.takes_it_along(who, id, &s.errands[who as usize].clone().expect("just set")) > 0.0);
        let at = s.p(id).at;
        let q = s.p_mut(id);
        (q.told, q.follows) = (Some(Box::new(Told { by: who, what: Order::Along, when: now, at, words: String::new(), tries: 0 })), who);
        s.sets_out_with(id);
        let e = s.errands[id as usize].clone().expect("it is off");
        assert!(e.with == who && e.lot == Some(l) && e.to == to, "{}", s.status(id));
        // ---- they have what they came for
        let h = s.p(who).home.map(|h| (h.town, h.lot)).expect("a door of their own");
        let door = s.entry(h);
        s.drop_errand(who);
        s.set(who, Errand { goal: Goal::Rest, lot: Some(h), spot: u16::MAX, with: 0, set_out: now, arrive: now, until: now + 300.0, from: to, to: door, why: String::new(), task: 0, haste: false });
        s.sets_out_with(id);
        assert!(s.p(id).told.is_none() && s.p(id).follows == 0, "{}", s.status(id));
    }

    /// Everything that can be said is there to be said, by each sort of person, with nothing left in braces; and what one of them brings has the words in it.
    #[test]
    fn there_are_words_for_all_of_it() {
        for o in [Order::Along, Order::Stay, Order::Home, Order::Off, Order::On, Order::Fill, Order::Food, Order::Say(7), Order::Fetch(7), Order::Look, Order::Seek(7)] {
            for v in words(o) {
                assert!(v.len() > 1, "{o:?}");
                for l in v {
                    let t = l.replace("{name}", "Juno").replace("{who}", "Ada");
                    assert!(!t.contains(['{', '}']) && t.ends_with(['.', '?', '!']) && !t.contains("machine"), "{o:?}: {l}");
                    assert!(matches!(o, Order::Say(_) | Order::Fetch(_) | Order::Seek(_)) || !l.contains("{who}"), "{o:?}: {l}");
                }
            }
            assert!(!o.told().is_empty());
        }
        assert!(BRINGS.iter().flat_map(|v| v.iter()).all(|l| l.contains("{words}") && l.contains("{from}")));
        assert!(TOLD_NO.iter().flat_map(|v| v.iter()).all(|l| !l.replace("{name}", "").contains('{')));
    }
}
