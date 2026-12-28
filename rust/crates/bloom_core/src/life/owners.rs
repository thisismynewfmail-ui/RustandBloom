//! What everybody else has to do with parts: those who own somebody and have them seen to, or put it off; those who are short, and have
//! a good arm taken off and a cheap one put on; those who are rid of somebody, and those who would like to have one; whoever goes
//! about at night with a spanner; and those who belong to nobody but themselves and are saving up for a leg.
//!
//! Nothing is done about it here at midnight but making up one's mind (`Want`). Then somebody has to go: to the works, to the yard, or to the man
//! in the next street with the soldering iron (`Goal::Refit`). What is agreed on over the counter there is agreed on in one place
//! (`about_a_part`), whoever is looking, and it is paid for out of somebody's purse into somebody's till.
//!
//! So a town's androids come to look like the town. In a good street what is worn is mended before it shows; in a bad one it is
//! put off until it is an arm that is missing, and then it is whatever arm there was.

use super::bay::{Ask, Held, ROUGH};
use super::item::Stack;
use super::live::{Live, yaw_of};
use super::made::{calls_for, kept_up, strain, suits};
use super::person::{Deed, Id, Kin, Memory, Role, PLAYER};
use super::society::Society;
use super::stage::{Event, Msg, Stage};
use super::talk::Topic;
use super::trade::civic;
use super::works::{daily, hands_of, Bill, Leave, Place, GIVES};
use crate::anim::clip::Act;
use crate::civ::arch::*;
use crate::droid::{book, Berth, Change, Droid, Limb, Lump, Past, Seat};
use crate::rng::{hash, Rng};
use crate::time::DAY;
use crate::world::props::p;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// What somebody means to do about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Aim {
    /// have something made better
    Mend,
    /// have one put on, where there is none or one that is past it
    Fill,
    /// have a good one taken off, for what it brings, and a cheap one put on
    Swap,
    /// be rid of somebody, for money
    Sell,
    /// have one of them for oneself
    Buy,
    /// there is a part in their bag, and they would rather have coins
    Hawk,
    /// take one off somebody, at night, who is not looking
    Lift,
    /// have the governor of one of theirs turned as far as it goes, for it has said no to them; or have it let out, so that it can (`theirs`)
    Curb,
    Ease,
    /// have a look round a yard: for iron, for nothing in particular, or for somebody they knew (`whom`) who has gone that way. (What is new comes last: they are written down by their number.)
    Look,
}
/// Something somebody has made up their mind about, or is saving up for.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Want {
    pub aim: Aim,
    /// whom it is about: themselves, or somebody of theirs, or nobody they have met yet
    pub whom: Id,
    #[serde(default)]
    pub seat: Option<Seat>,
    /// 0 it can wait .. 1 it cannot. Under a half they have not got the money together, or cannot make up their mind
    pub much: f32,
    /// what it is likely to cost
    pub coins: f32,
    pub since: f64,
    #[serde(default)]
    pub tried: u8,
}

/// What came of going there.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dealt {
    /// what was asked for, as one would ask for it: "a left arm"
    pub what: String,
    /// coins out of their purse; under nought, into it
    pub bill: f32,
    pub keeper: Id,
    /// somebody who goes home with them
    pub with: Id,
}

/// Whose money it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Purse { Of(Id), Till(Place), Town(u16) }

impl Society {
    fn purse(&self, id: Id) -> Purse {
        let q = self.p(id);
        match q.droid.as_ref().map(|d| (d.owner, d.firm)) {
            Some((o, _)) if o != 0 => Purse::Of(o),
            Some((_, Some(l))) if self.lots.get(&l).is_some_and(|f| !civic(f.trade)) => Purse::Till(l),
            Some((_, Some(l))) => Purse::Town(l.0),
            _ => Purse::Of(id),
        }
    }
    /// What there is in it that one could spend on such a thing, and still eat.
    fn spare(&self, of: Purse) -> f32 {
        match of {
            Purse::Of(id) => { let q = self.p(id); if q.made() { q.coins } else { (q.coins - 8.0) * 0.6 } }
            Purse::Till(l) => self.till(l) * 0.35,
            Purse::Town(t) => self.towns.get(t as usize).map_or(0.0, |t| (t.treasury - 60.0) * 0.12),
        }.max(0.0)
    }
    fn pays(&mut self, of: Purse, to: Place, n: f32) {
        match of { Purse::Of(id) => self.people[id as usize].coins -= n, Purse::Till(l) => { self.from_the_till(l, n); } Purse::Town(t) => self.towns[t as usize].treasury -= n }
        self.into_the_till(to, n);
    }

    // ------------------------------------------------------------- where one would go

    /// Every place in a town that has a bench for it: the works, and whoever does it in the street.
    fn benches_in(&self, town: u16) -> Vec<Place> {
        let Some(t) = self.land.towns.get(town as usize) else { return vec![] };
        (0..t.lots.len() as u16).map(|l| (town, l)).filter(|l| self.lots.get(l).is_some_and(|f| matches!(f.trade, ANDROID_FACTORY | GARAGE | ELECTRONICS | TOOLSHOP | SMITHY | PAWN) && !f.staff.is_empty()) && self.land.stands(*l) && self.bench_of(*l).is_some()).collect()
    }
    /// Where they would have a part of it seen to. (What is broken is a thing for a works, and for nobody else.)
    pub(super) fn bench_to_mend(&self, id: Id, at: Option<Seat>, coins: f32) -> Option<Place> {
        let broken = at.and_then(|s| self.p(id).droid.as_deref()?.limb(s)).is_some_and(|l| l.broken());
        if broken { self.house_in(self.p(id).town, true).filter(|l| self.bench_of(*l).is_some()) } else { self.bench_for(id, coins) }
    }
    /// The one they would take such a thing to: a works, unless there is none, or they have not got the money for that sort of light.
    pub(super) fn bench_for(&self, id: Id, coins: f32) -> Option<Place> {
        let q = self.p(id);
        let spare = self.spare(self.purse(id));
        let at = q.at;
        let score = |l: &Place| {
            let b = self.bench_of(*l).expect("it is one of them");
            let e = self.entry(*l);
            let far = (e[0] - at[0]).hypot(e[2] - at[2]) / 400.0;
            let dear = if spare < coins * 1.6 { 0.9 } else { 0.0 };
            b.best as f32 * 0.4 - far + if b.rough { dear - 0.6 } else { 0.0 }
        };
        self.benches_in(q.town).into_iter().max_by(|a, b| score(a).total_cmp(&score(b)))
    }
    /// The two houses of a town, as far as it has them.
    fn both_in(&self, town: u16) -> Vec<Place> {
        [true, false].into_iter().filter_map(|m| self.house_in(town, m)).collect()
    }
    /// What would be got for such a place on such a body, in any of those houses: in which, what it is, and what is asked for it. `means`,
    /// 0..4, is how well off whoever pays for it is: a poor house buys what is cheap, and a good one buys what is good, and what goes with
    /// the rest.
    fn best_buy(&self, houses: &[Place], d: &Droid, at: Seat, most: f32, means: u8) -> Option<(Place, Lump, f32)> {
        let care = means.min(4) as f32 / 4.0;
        let mut best: Option<(f32, Place, Lump, f32)> = None;
        for l in houses.iter().copied() {
            for x in self.lots.get(&l).into_iter().flat_map(|f| f.stock.iter()).filter_map(|s| s.lump.as_deref()) {
                if x.limb.broken() || !x.limb.seat.goes(at) || at == Seat::Torso && d.gear().legs() != x.limb.model().gear.legs() {
                    continue;
                }
                let price = self.asks_for(l, x);
                if price > most {
                    continue;
                }
                // (one that goes with the rest is worth something to anybody; and so is one that is a left one)
                let v = price.powf(1.0 - 0.75 * care) * if x.limb.same_make(&d.head) { 0.55 } else if x.limb.class == d.class() { 0.8 } else { 1.0 } * if x.limb.seat == at { 1.0 } else { 1.25 } / (0.4 + 0.2 * x.limb.grade as f32).powf(1.0 + 2.0 * care);
                if best.as_ref().is_none_or(|b| v < b.0) {
                    best = Some((v, l, *x, price));
                }
            }
        }
        best.map(|b| (b.1, b.2, b.3))
    }

    /// Where somebody has to go about it, and whom they would have to bring.
    pub(super) fn where_about_parts(&self, id: Id) -> Option<(Place, Id)> {
        let town = self.p(id).town;
        if let Some(j) = self.works.jobs.iter().find(|j| j.has(id) && !j.ready() && j.lot.0 == town) {
            // (it has been left there, and is waiting its turn)
            return Some((j.lot, 0));
        }
        let w = self.works.wants.get(&id)?;
        let with = if w.whom != id && w.aim != Aim::Look { w.whom } else { 0 };
        let l = match w.aim {
            Aim::Mend => self.bench_to_mend(w.whom, w.seat, w.coins),
            Aim::Curb | Aim::Ease => self.bench_for(w.whom, w.coins),
            // (a house that can afford it has what goes with the rest, and if there is none it is made)
            Aim::Fill if self.p(w.whom).class() >= 3 && self.house_in(town, true).is_some_and(|l| self.bench_of(l).is_some()) => self.house_in(town, true),
            Aim::Fill => { let q = self.p(w.whom); self.best_buy(&self.both_in(town), q.droid.as_deref()?, w.seat?, self.spare(self.purse(w.whom)).max(1.0), q.class()).map(|c| c.0) }
            // (what can stand in a window again goes to the works. They give no more for it, but one need not look)
            Aim::Sell if self.p(w.whom).droid.as_ref().is_some_and(|d| d.health() > 0.62) => self.house_in(town, true).or_else(|| self.house_in(town, false)),
            Aim::Swap | Aim::Sell | Aim::Hawk | Aim::Look => self.house_in(town, false),
            Aim::Buy => {
                let purse = self.spare(Purse::Of(id));
                let there = |l: &Place| self.on_offer(*l).iter().any(|i| self.p(*i).droid.as_ref().and_then(|d| d.price).is_some_and(|p| p <= purse));
                self.house_in(town, true).filter(there).or_else(|| self.house_in(town, false))
            }
            Aim::Lift => None,
        };
        l.map(|l| (l, with))
    }
    /// How much it is on their mind just now, 0..1, for whoever is deciding what to do next.
    pub(super) fn part_pull(&self, id: Id) -> f32 {
        if self.works.jobs.is_empty() && self.works.wants.is_empty() {
            return 0.0;
        }
        if self.works.jobs.iter().any(|j| j.has(id) && !j.ready() && j.lot.0 == self.p(id).town) {
            return 1.0;
        }
        self.works.wants.get(&id).filter(|w| w.aim != Aim::Lift && w.much >= 0.5).map_or(0.0, |w| w.much)
    }
    /// Whom somebody has their eye on, who goes about at night with a spanner: and where they are now.
    pub(super) fn easy_arm(&self, id: Id) -> Option<(Id, [f32; 3])> {
        let w = self.works.wants.get(&id).filter(|w| w.aim == Aim::Lift)?;
        let q = self.p(w.whom);
        (q.alive() && q.town == self.p(id).town).then(|| (w.whom, self.whereabouts(w.whom)))
    }

    // ------------------------------------------------------------- over the counter

    /// Somebody has come about a part. What is agreed on is done and paid for; and what it is that has to be done to somebody is
    /// written on a ticket. Nothing, if nothing came of it: they had not got one, or it was more than there was in the purse.
    pub(super) fn about_a_part(&mut self, id: Id, lot: Option<Place>) -> Option<Dealt> {
        let l = lot?;
        if self.works.jobs.iter().any(|j| j.has(id) && !j.ready()) {
            return None;
        }
        let w = self.works.wants.get(&id).copied()?;
        let there = w.whom == id || matches!(w.aim, Aim::Buy | Aim::Hawk | Aim::Look) || self.is_brought(w.whom, l);
        let mut out = match w.aim {
            _ if !there => None,
            Aim::Mend => self.leaves_it_to_be_mended(w, l),
            Aim::Fill => self.has_one_put_on(w, l),
            Aim::Swap => self.has_a_worse_one_put_on(id, w, l),
            Aim::Sell => self.is_rid_of_them(id, w.whom, l),
            Aim::Buy => self.has_one_of_them(id, l),
            Aim::Hawk => self.sells_what_is_in_the_bag(id, l),
            Aim::Curb | Aim::Ease => self.has_a_governor_turned(id, w, l),
            Aim::Look => self.looks_round(id, w, l),
            Aim::Lift => None,
        };
        match &mut out {
            Some(d) => {
                self.works.wants.remove(&id);
                d.keeper = self.present(l).find(|x| *x != id && self.lots.get(&l).is_some_and(|f| f.staff.contains(x))).unwrap_or(0);
                if d.keeper != 0 && id != 0 {
                    self.meet(id, d.keeper, 0.15);
                }
            }
            None => {
                // three times, and they let it be for the time being
                let gone = self.works.wants.get_mut(&id).is_some_and(|w| { w.tried += 1; w.much *= 0.85; w.tried >= 3 });
                if gone {
                    self.works.wants.remove(&id);
                }
            }
        }
        if w.aim == Aim::Buy && out.is_some() {
            self.and_the_old_one(id);
        }
        out
    }
    /// There is a new one in the house. What is to become of the old one has mostly been decided on the way home; and it has carried things in and out of that house for years, and knows
    /// how somebody looks at something that is in the way.
    fn and_the_old_one(&mut self, id: Id) {
        let (now, town) = (self.clock.t, self.p(id).town);
        let old = self.towns[town as usize].folk.iter().copied().filter_map(|i| {
            let q = self.p(i);
            let d = q.droid.as_deref().filter(|d| q.alive() && d.owner == id && d.berth == Berth::Free && d.price.is_none() && d.torso.is_some())?;
            // (not the one who came through the door just now)
            (!d.past.last().is_some_and(|p| p.what == Change::Sold && now - p.when < 0.5 * DAY)).then(|| (d.health(), i))
        }).min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((health, old)) = old else { return };
        let like = self.p(id).tie(old).map_or(0.0, |t| t.like);
        let mut r = daily(self, 0x01D0, old as i64);
        if self.being_seen_to(old, None) || !r.chance((1.05 - 0.75 * health - 0.9 * like.max(0.0)).clamp(0.04, 0.94)) {
            return;
        }
        self.works.wants.insert(id, Want { aim: Aim::Sell, whom: old, seat: None, much: 0.9, coins: 0.0, since: now, tried: 0 });
        let new = self.p(id).given.clone();
        let q = &mut self.people[old as usize];
        if q.wakeful() {
            (q.mood.fear, q.need.safety) = ((q.mood.fear + 0.25).min(1.0), (q.need.safety - 0.3).max(0.0));
            q.note(now, format!("There is another one in the hall, and it is standing where I stand. {new} has asked me whether I still have the box that I came in."), 0.8, vec![id]);
        }
    }
    /// Whoever it is about has come along, or has been brought: on a barrow, or under somebody's arm. (Not from under the eyes of anybody
    /// who is looking at them somewhere else.)
    fn is_brought(&mut self, whom: Id, l: Place) -> bool {
        if self.is_in(whom, l) {
            return true;
        }
        if self.live.contains(&whom) || self.p(whom).town != l.0 || !self.p(whom).droid.as_ref().is_some_and(|d| d.berth == Berth::Free) {
            return false;
        }
        let at = self.entry(l);
        self.put_android(whom, Berth::Free, at);
        true
    }
    /// And whoever has been carried there and cannot walk is fetched again, when there is nothing more to be done about them.
    fn is_fetched(&mut self, id: Id) {
        let Some(d) = self.p(id).droid.as_deref() else { return };
        let away = d.owner > PLAYER && d.berth == Berth::Free && !d.moves() && !self.live.contains(&id) && !self.being_seen_to(id, None) && self.both_in(self.p(id).town).iter().any(|l| self.is_in(id, *l));
        let owner = d.owner;
        let Some(h) = self.p(owner).home.map(|h| (h.town, h.lot)).filter(|h| away && h.0 == self.p(id).town) else { return };
        if self.p(id).prone() {
            let mut r = daily(self, 0x7AB1, id as i64);
            self.takes_home(owner, id, &mut r);
        } else {
            let at = self.beside_a_chair(h, owner);
            self.put_android(id, Berth::Free, at);
        }
    }
    fn leaves_it_to_be_mended(&mut self, w: Want, l: Place) -> Option<Dealt> {
        let bench = self.bench_of(l)?;
        let at = w.seat?;
        let d = self.p(w.whom).droid.as_deref()?;
        let x = *d.limb(at).filter(|l| l.grade < 5 && bench.takes(l))?;
        let of = self.purse(w.whom);
        // as good as it was meant to be, or as good as can be done here, or as good as there is money for
        let want = (kept_up(self.p(w.whom).class() as f32).round() as u8).clamp(x.grade + 1, 5).min(bench.best);
        let k = if bench.rough { ROUGH } else { 1.0 };
        let spare = self.spare(of);
        let (to, coins, hours) = (x.grade + 1..=want).rev().map(|to| { let (c, h) = x.mending(to); (to, (c * k).max(1.0), h) }).find(|q| q.1 <= spare)?;
        self.pays(of, l, coins);
        self.book_in(l, self.on_whose_account(w.whom), Held::On(w.whom, at), Ask::Mend(to), Bill { coins, hours });
        Some(Dealt { what: format!("a {} put right", at.kind()), bill: coins, ..Dealt::default() })
    }
    /// The plate at the back of a neck is opened, and something in there is turned, one way or the other. That is done while they wait; what comes of it is another matter (`theirs`).
    fn has_a_governor_turned(&mut self, id: Id, w: Want, l: Place) -> Option<Dealt> {
        let bill = if self.bench_of(l)?.rough { 9.0 } else { super::theirs::A_TURN };
        let of = self.purse(w.whom);
        if self.rank_with(id, w.whom) != super::sayso::Rank::Papers || self.spare(of) < bill {
            return None;
        }
        self.pays(of, l, bill);
        self.turns_the_governor(id, w.whom, w.aim == Aim::Curb);
        Some(Dealt { what: if w.aim == Aim::Curb { "a governor tightened" } else { "a governor let out" }.into(), bill, ..Dealt::default() })
    }
    /// Who is told when it is done: whoever has the papers, or they themselves.
    fn on_whose_account(&self, id: Id) -> Id {
        self.p(id).droid.as_ref().map_or(id, |d| if d.owner > PLAYER { d.owner } else { id })
    }
    fn has_one_put_on(&mut self, w: Want, l: Place) -> Option<Dealt> {
        let at = w.seat?;
        let of = self.purse(w.whom);
        let spare = self.spare(of);
        let q = self.p(w.whom);
        let d = q.droid.as_deref()?;
        let bench = self.bench_of(l).filter(|b| !b.rough && q.class() >= 3);
        let hangs = self.best_buy(&[l], d, at, spare, q.class()).map(|b| (b.1, b.2));
        let goes = |b: &(Lump, f32)| b.0.limb.same_make(&d.head) && b.0.limb.grade >= 4;
        // in a good house nothing is put on that does not go with the rest. If there is none of that sort on the pegs, one is made
        let cast = || bench.and_then(|b| { let l = self.one_like_it(w.whom, at)?; let (coins, hours) = l.mending(b.best); (coins <= spare).then(|| (Lump::from(Limb { grade: b.best, ..l }), coins, hours)) });
        let (x, price, hours, stock) = match hangs {
            Some(b) if bench.is_none() || goes(&b) => (b.0, b.1, 0.6, true),
            _ => match cast() { Some((x, coins, hours)) => (x, coins, hours + 0.6, false), None => { let b = hangs?; (b.0, b.1, 0.6, true) } },
        };
        let own = hands_of(self.p(w.whom), Some(at)) > 0 && at != Seat::Torso;
        let fitter = self.bench_of(l).is_some();
        // by whoever has a hand free: they themselves, or whoever has brought them, or somebody who works there and has nothing better to do
        let boss = self.on_whose_account(w.whom);
        let by = if own { Some(w.whom) } else if boss != w.whom && hands_of(self.p(boss), None) == 2 { Some(boss) } else { self.fitters(l).into_iter().next() };
        let by = by.or(fitter.then_some(0))?;
        self.pays(of, l, price);
        if stock {
            self.out_of_stock(l, &x);
        }
        let what = format!("a {}", x.limb.plain());
        if fitter {
            self.book_in(l, self.on_whose_account(w.whom), Held::On(w.whom, at), Ask::Fit(x), Bill { coins: price, hours });
        } else {
            // there and then, against the wall
            let how = if by == w.whom { Leave::Own } else if by == boss { Leave::Papers } else { Leave::Trust };
            if let Some(old) = self.comes_off(w.whom, by, how, at) {
                self.kept_or_not(l, old);
            }
            if let Err((x, _)) = self.goes_on(w.whom, by, how, at, x) {
                self.kept_or_not(l, x);
            }
        }
        Some(Dealt { what, bill: price, ..Dealt::default() })
    }
    /// The good one goes over the counter, and whatever was cheapest goes on. There is something left over, or nobody would do it.
    fn has_a_worse_one_put_on(&mut self, id: Id, w: Want, l: Place) -> Option<Dealt> {
        let at = w.seat?;
        let d = self.p(w.whom).droid.as_deref()?;
        let good = Lump::from(*d.limb(at)?);
        // (a grade the worse for coming off)
        let mut off = good;
        off.limb.taken_off();
        let gets = self.gives_for(l, &off);
        // (whatever is cheapest: that is the point of it)
        let (_, x, price) = self.best_buy(&[l], d, at, gets * 0.6, 0)?;
        if x.limb.worth() > good.limb.worth() * 0.6 || self.till(l) < gets || hands_of(self.p(id), None) < 2 {
            return None;
        }
        let old = self.comes_off(w.whom, id, Leave::Papers, at)?;
        let n = self.from_the_till(l, gets);
        self.people[id as usize].coins += n;
        self.kept_or_not(l, old);
        self.people[id as usize].coins -= price;
        self.into_the_till(l, price);
        self.out_of_stock(l, &x);
        if let Err((x, _)) = self.goes_on(w.whom, id, Leave::Papers, at, x) {
            self.kept_or_not(l, x);
        }
        // it knows exactly what that was for
        let (now, town) = (self.clock.t, self.p(id).town);
        let q = &mut self.people[w.whom as usize];
        if q.droid.as_ref().is_some_and(|d| d.on) {
            let t = q.tie_mut(id, now);
            (t.like, t.trust) = ((t.like - 0.12).max(-1.0), (t.trust - 0.18).max(-1.0));
            q.remember(Memory { when: now, act: Deed::Cheated, by: id, to: w.whom, place: town, feel: -0.4, sure: 1.0, from: 0, note: good.limb.plain() });
        }
        Some(Dealt { what: format!("something for a {}", good.limb.plain()), bill: price - n, ..Dealt::default() })
    }
    /// They do not look round when they go.
    pub(super) fn is_rid_of_them(&mut self, id: Id, whom: Id, l: Place) -> Option<Dealt> {
        let q = self.p(whom);
        let d = q.droid.as_deref().filter(|d| q.alive() && d.owner == id)?;
        let name = q.given.clone();
        let what = format!("something for {name}");
        if self.arch(l) != ANDROID_FACTORY {
            let n = self.sent_to_the_yard(whom, id, l);
            return Some(Dealt { what, bill: -n, ..Dealt::default() });
        }
        if d.health() < 0.45 || d.torso.is_none() {
            // (they have a window, and people walk past it)
            return None;
        }
        let gets: f32 = d.all().map(|(_, x)| self.gives_for(l, &Lump::from(*x))).sum::<f32>();
        let ask = (d.worth() * 1.08).round();
        if self.till(l) < gets {
            return None;
        }
        let n = self.from_the_till(l, gets);
        self.people[id as usize].coins += n;
        let now = self.clock.t;
        let q = &mut self.people[whom as usize];
        let t = q.tie_mut(id, now);
        (t.like, t.trust) = ((t.like - 0.25).max(-1.0), (t.trust - 0.4).max(-1.0));
        q.remember(Memory { when: now, act: Deed::Parted, by: id, to: whom, place: l.0, feel: -0.5, sure: 1.0, from: 0, note: String::new() });
        if let Some(d) = q.droid.as_deref_mut() {
            d.remember(Past { when: now, what: Change::Sold, seat: None, limb: None, by: id });
            d.dread = (d.dread + 0.12).min(1.0);
        }
        self.into_the_window(l, whom, ask);
        let mut r = Rng::new(hash(self.seed, &[whom as i64, self.clock.t as i64, 0xB1A6]));
        if self.furniture(l, |k| k == p::BLANKER).first().is_some() && r.chance(0.55) {
            // (nobody wants to be told about the last people. It takes a minute, and it is in the price)
            self.is_emptied(whom, 0);
        }
        Some(Dealt { what, bill: -n, ..Dealt::default() })
    }
    /// Somebody stands before those who stand there, and goes home with one of them; or before the shelves.
    fn has_one_of_them(&mut self, id: Id, l: Place) -> Option<Dealt> {
        let spare = self.spare(Purse::Of(id));
        let ph = self.p(id).nature();
        let lonely = 1.0 - self.p(id).need.company;
        let v: Vec<(Id, f32)> = if self.arch(l) == ANDROID_FACTORY { self.on_offer(l).into_iter().filter_map(|i| Some((i, self.p(i).droid.as_ref()?.price?))).collect() } else {
            // (nobody is let down to where the rest of them are. One takes what is there: on the racks, or on the rail behind the counter, as it comes round)
            let mut v: Vec<(Id, f32)> = self.on_the_shelves(l).into_iter().filter(|i| !self.is_down_there(*i, l)).filter_map(|i| Some((i, self.head_price(l, i)?))).collect();
            v.extend(self.whole_ones(l));
            v
        };
        let taste = |i: Id, price: f32| {
            let q = self.p(i);
            let d = q.droid.as_deref().expect("somebody who was made");
            let own = crate::rng::hash01(self.seed ^ id as u64, &[d.class() as i64, d.head.model as i64, 0xF2]);
            let warm = q.nature().temper.agree * lonely * 0.5 + if d.torso.is_none() { 0.25 * lonely * d.on as u8 as f32 } else { 0.0 };
            0.5 * own + 0.5 * d.health() + warm - 0.55 * (price / spare.max(1.0)) + 0.1 * ph.temper.empathy
        };
        let (who, price) = v.into_iter().filter(|q| q.1 <= spare).map(|(i, p)| (taste(i, p), i, p)).max_by(|a, b| a.0.total_cmp(&b.0)).map(|q| (q.1, q.2))?;
        self.takes_along(id, who, price, l)
    }
    /// It is paid for, and the two of them go home, or whatever there is of the second.
    fn takes_along(&mut self, id: Id, who: Id, price: f32, l: Place) -> Option<Dealt> {
        let live = self.live.contains(&who);
        let whole = self.p(who).droid.as_ref().is_some_and(|d| d.go() != crate::droid::Go::Not);
        if !self.bought(who, id, l, price) {
            return None;
        }
        let name = self.p(who).given.clone();
        if self.is_sent_for(who, id, l) {
            // (they are on the rail, and it has to come round first. Whoever has paid waits, or they are sent after them)
            return Some(Dealt { what: name, bill: price, ..Dealt::default() });
        }
        if live {
            // (whoever is looking sees them get down, and go along)
            let d = self.people[who as usize].droid.as_deref_mut().expect("it was made");
            d.berth = if whole { Berth::Free } else { Berth::Held(id) };
            self.people[who as usize].at = self.p(id).at;
            self.works.touched.push(who);
        } else if whole {
            let at = self.entry(l);
            self.put_android(who, Berth::Free, at);
        } else {
            // home, under somebody's arm, and onto the table, or into whatever they have with a place for one (`finders`)
            let mut r = daily(self, 0x7AB1, who as i64);
            self.takes_home(id, who, &mut r);
        }
        Some(Dealt { what: name, bill: price, with: if whole { who } else { 0 }, ..Dealt::default() })
    }
    /// Have they come without having come for anything?
    pub(super) fn only_looks(&self, id: Id) -> bool {
        self.works.wants.get(&id).is_some_and(|w| w.aim == Aim::Look)
    }
    /// Whoever goes to a yard for a look. Some have a use for iron; some have come for a face, and go along the racks until they have seen all of them; and some stand at the window behind the
    /// counter, where they go by, and could not say what they are there for.
    fn looks_round(&mut self, id: Id, w: Want, l: Place) -> Option<Dealt> {
        let now = self.clock.t;
        let mut r = daily(self, 0x100C, id as i64);
        let by: Vec<(Id, f32)> = self.whole_ones(l);
        // ---- for somebody
        if w.whom != id {
            let name = self.p(w.whom).given.clone();
            let price = by.iter().find(|q| q.0 == w.whom).map(|q| q.1).or_else(|| (self.on_the_shelves(l).contains(&w.whom) && !self.is_down_there(w.whom, l)).then(|| self.head_price(l, w.whom)).flatten());
            if let Some(n) = price.filter(|n| *n <= self.spare(Purse::Of(id))) {
                return self.takes_along(id, w.whom, n, l);
            }
            let q = &mut self.people[id as usize];
            q.mood.grief = (q.mood.grief + 0.12).min(1.0);
            q.note(now, match price {
                Some(n) => format!("{name} is at the yard, with a ticket on. {n:.0} coins. I have not got that. I said that I would be back, and I do not know who I said it to."),
                None => format!("I went to the yard to ask after {name}. They let me look along the racks. They were all very quiet while I did, and then one of them asked me who I was looking for."),
            }, 0.75, vec![w.whom]);
            return None;
        }
        // ---- for iron
        let q = self.p(id);
        if matches!(q.role, Role::Smith | Role::Mechanic | Role::Engineer) {
            let each = Stack::new(super::item::SCRAP, 1).value().max(0.3);
            let most = (self.spare(Purse::Of(id)) / each) as u32;
            let n = self.lots.get(&l).map_or(0, |f| f.stock.count(super::item::SCRAP)).min(most).min(3 + r.below(8) as u32) as u16;
            if n > 0 {
                let post = q.post.map(|w| (w.town, w.lot)).filter(|w| *w != l);
                if let Some(f) = self.lots.get_mut(&l) { f.stock.take(super::item::SCRAP, n); }
                let bill = (each * n as f32).max(0.5);
                self.people[id as usize].coins -= bill;
                self.into_the_till(l, bill);
                match post.and_then(|w| self.lots.get_mut(&w)) { Some(f) => f.stock.give(super::item::SCRAP, n), None => self.people[id as usize].bag.give(super::item::SCRAP, n) }
                return Some(Dealt { what: "scrap iron".into(), bill, ..Dealt::default() });
            }
        }
        // ---- and for nothing. It is dry in there, and warm, and there is always something going past
        let seen = by.iter().map(|q| q.0).find(|i| self.p(*i).wakeful());
        let t = self.p(id).nature().temper;
        let made = self.p(id).made();
        let (feels, text) = match seen {
            Some(_) if made => (-0.5, "I went to see. They go by behind the glass, with a hand's breadth of air under their feet. I stood so that they could see that somebody was there."),
            Some(_) if t.empathy < 0.35 => (0.4, "Had a look at them going round behind the window. One of them looked at me, so I waved. It is as good as the pictures, and it costs nothing."),
            Some(_) if t.empathy > 0.65 => (-0.4, "There is a window at the yard, and they go past behind it, by the neck, with tickets on. One of them looked at me until the rail took her round. I bought nothing. I have thought of it all day."),
            Some(_) => (-0.05, "Went round the yard. One gets used to the smell. I did not know that they are switched on."),
            None => (0.05, "Went round the yard. Arms, mostly. I had one in my hand for a while, and it was warm."),
        };
        let q = &mut self.people[id as usize];
        if feels > 0.0 { q.mood.joy = (q.mood.joy + 0.3 * feels).min(1.0) } else { q.mood.grief = (q.mood.grief - 0.25 * feels).min(1.0) }
        if made { q.mood.fear = (q.mood.fear + 0.2).min(1.0) }
        q.note(now, text, 0.2 + 0.6 * f32::abs(feels), seen.into_iter().collect());
        Some(Dealt::default())
    }
    /// Somewhere in the house where one would leave somebody who cannot stand up by themselves: by the chair, or by the bed.
    fn beside_a_chair(&self, l: Place, who: Id) -> [f32; 3] {
        let e = self.entry(l);
        let Some(lot) = self.land.towns.get(l.0 as usize).and_then(|t| t.lots.get(l.1 as usize)) else { return e };
        let bed = self.p(who).home.filter(|h| (h.town, h.lot) == l).and_then(|h| lot.spots.get(h.spot as usize)).map(|s| s.at);
        let seat = lot.spots.iter().filter(|s| matches!(s.what, crate::civ::town::SpotKind::Seat)).map(|s| s.at).min_by(|a, b| { let to = bed.unwrap_or(e); let far = |p: &[f32; 3]| (p[0] - to[0]).hypot(p[2] - to[2]) + (p[1] - to[1]).abs() * 3.0; far(a).total_cmp(&far(b)) });
        seat.or(bed).map_or(e, |a| [a[0] + 0.55, a[1], a[2] + 0.1])
    }
    fn sells_what_is_in_the_bag(&mut self, id: Id, l: Place) -> Option<Dealt> {
        let v: Vec<usize> = self.p(id).bag.slots.iter().enumerate().filter(|(_, s)| s.as_ref().is_some_and(|s| s.lump.is_some() && !s.locked())).map(|q| q.0).collect();
        let (mut got, mut what) = (0.0, String::new());
        for k in v {
            let Some(x) = self.p(id).bag.slots[k].as_ref().and_then(|s| s.lump.as_deref().copied()) else { continue };
            let pays = self.gives_for(l, &x);
            if self.till(l) < pays {
                break;
            }
            self.people[id as usize].bag.slots[k] = None;
            let n = self.from_the_till(l, pays);
            self.people[id as usize].coins += n;
            got += n;
            what = format!("something for a {}", x.limb.plain());
            self.kept_or_not(l, x);
        }
        (!what.is_empty()).then(|| Dealt { what, bill: -got, ..Dealt::default() })
    }

    // ------------------------------------------------------------- making up one's mind

    /// What whoever has the papers makes of the state it is in tonight, and it itself, if nobody has. (Whose it is that the player has is for
    /// the player to see to.)
    pub(super) fn thinks_of(&mut self, id: Id) {
        let now = self.clock.t;
        if let Some(w) = self.works.wants.get(&id) {
            // (nobody means to for ever)
            if now - w.since > 9.0 * DAY && self.p(id).tireless() || !self.p(w.whom).alive() {
                self.works.wants.remove(&id);
            }
        }
        let q = self.p(id);
        let Some(d) = q.droid.as_deref().filter(|_| id > PLAYER) else { return };
        if d.price.is_some() || d.owner == PLAYER || q.follows == PLAYER || self.being_seen_to(id, None) || d.berth.fixed() || d.torso.is_none() {
            return;
        }
        let owner = d.owner;
        if owner != 0 && (self.works.wants.contains_key(&owner) || !self.p(owner).alive()) {
            return;
        }
        let mut r = daily(self, 0x0571, id as i64);
        let of = self.purse(id);
        let spare = self.spare(of);
        let means = q.class().min(4) as f32;
        let free = owner == 0 && d.firm.is_none();
        let walks = d.moves();
        // ---- what is the matter with it: what is not there at all, and then the worst of what is
        let lack = d.lacks().filter(|s| *s != Seat::Torso).max_by(|a, b| (strain(q.role, *a) + a.leg() as u8 as f32).total_cmp(&(strain(q.role, *b) + b.leg() as u8 as f32)));
        let worst = Seat::ALL.into_iter().filter_map(|s| d.limb(s).map(|l| (l.grade as f32 - l.wear as f32 / 100.0 - 0.2 * strain(q.role, s), s, *l))).min_by(|a, b| a.0.total_cmp(&b.0));
        let health = d.health();
        let (like, soft, greedy) = if owner != 0 {
            let o = self.p(owner);
            let (warm, _) = super::clockwork::regard(self, owner, Some(id));
            (o.tie(id).map_or(0.0, |t| t.like), (0.40 + 0.31 * warm).clamp(0.0, 1.0), o.has_tag("greedy") as u8 as f32 + 0.5 * o.has_tag("sly") as u8 as f32)
        } else {
            (0.3, 0.5, 0.0)
        };
        // whoever is its own sees to itself, as far as the coins go; anybody else is seen to as far as somebody can be troubled
        let care = if free { 1.0 } else { (0.35 + 0.16 * means + 0.6 * like + 0.5 * (soft - 0.5)).clamp(0.05, 1.3) };
        let goer = if walks { id } else if owner != 0 && self.p(owner).town == q.town && !self.is_away(owner) { owner } else { 0 };
        let want = |s: &mut Society, who: Id, aim: Aim, seat: Option<Seat>, much: f32, coins: f32| {
            if who > PLAYER && !s.works.wants.contains_key(&who) {
                s.works.wants.insert(who, Want { aim, whom: id, seat, much, coins, since: now, tried: 0 });
            }
        };
        // ---- nobody means to have it for much longer
        if owner != 0 {
            // (somebody may be fond of it, and there is nothing the matter with it, and they have begun to put a chair against the door at night)
            let afraid = (super::clockwork::regard(self, owner, Some(id)).1 - 0.40).max(0.0) * 0.04;
            let done = (0.42 - health).max(0.0) * 0.10 + (-like - 0.3).max(0.0) * 0.02 + if self.p(owner).coins < 6.0 { 0.012 } else { 0.0 } + afraid;
            if r.chance(done * (1.2 - soft).max(0.2) * (1.0 - like.max(0.0))) {
                let grown = self.p(owner).adult(&self.clock) && !self.live.contains(&owner);
                if grown && health < 0.34 && r.chance(0.45 - 0.05 * means) {
                    self.put_out(id, owner);
                } else if grown && self.p(owner).town == self.p(id).town {
                    want(self, owner, Aim::Sell, None, 0.8, 0.0);
                }
                return;
            }
            // ---- there is a good arm on it, and rent to be paid
            if means <= 1.0 && walks {
                let d = self.p(id).droid.as_deref().expect("it was made");
                let good = Seat::LIMBS.into_iter().filter_map(|s| d.limb(s).map(|l| (l.worth(), s, l.grade))).filter(|q| q.2 >= 4).max_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((worth, s, _)) = good.filter(|g| g.0 * GIVES > 6.0) {
                    let need = (1.0 - self.p(owner).coins / 40.0).max(0.0);
                    if r.chance((0.008 + 0.02 * greedy + 0.02 * need) * (1.3 - soft) * (1.0 - like.max(0.0))) {
                        want(self, owner, Aim::Swap, Some(s), 0.75, worth);
                        return;
                    }
                }
            }
        }
        // ---- a place that has one about that is falling to bits has it fetched, some night or other
        if owner == 0 && !free && health < 0.30 && !self.live.contains(&id) && r.chance(0.03) {
            if let Some(y) = self.house_in(self.p(id).town, false) {
                self.sent_to_the_yard(id, 0, y);
                return;
            }
        }
        // ---- something is missing
        if let Some(s) = lack {
            let q = self.p(id);
            let d = q.droid.as_deref().expect("it was made");
            let houses = self.both_in(q.town);
            // (what there is money for; and if there is none for anything, what there would have to be)
            let any = self.best_buy(&houses, d, s, spare, q.class()).or_else(|| self.best_buy(&houses, d, s, f32::MAX, 0));
            if let Some((_, _, price)) = any {
                let can = price <= spare;
                if free {
                    // a jar, on a shelf, with a number on it; and every night it is counted
                    let t = &mut self.works.wants;
                    let w = t.entry(id).or_insert(Want { aim: Aim::Fill, whom: id, seat: Some(s), much: 0.3, coins: price, since: now, tried: 0 });
                    if w.aim == Aim::Fill || can {
                        *w = Want { aim: Aim::Fill, whom: id, seat: Some(s), much: if can { 0.95 } else { (0.45 * spare / price.max(1.0)).min(0.45) }, coins: price, ..*w };
                    }
                } else if can && r.chance(0.10 + 0.16 * care) {
                    want(self, goer, Aim::Fill, Some(s), 0.85, price);
                }
                return;
            }
        }
        // ---- something on it is not what it was made with. In a good house that is seen from across the room; and one that is its own, and has
        // never got used to it, has thought of it every night
        let d = self.p(id).droid.as_deref().expect("it was made");
        let odd = Seat::LIMBS.into_iter().filter(|s| d.limb(*s).is_some_and(|l| !l.same_make(&d.head))).min_by(|a, b| d.own[a.i() - 1].total_cmp(&d.own[b.i() - 1]));
        if let Some(s) = odd {
            let much = if free { if d.own[s.i() - 1] < 0.45 && self.p(id).class() >= 3 { 0.10 } else { 0.0 } } else if owner != 0 && means >= 3.0 { 0.035 * (means - 2.0) } else { 0.0 };
            let coins = self.one_like_it(id, s).map_or(f32::MAX, |l| l.mending(5).0);
            if much > 0.0 && coins < spare * 0.8 && self.house_in(self.p(id).town, true).is_some() && r.chance(much) {
                want(self, if free { id } else { goer }, Aim::Fill, Some(s), 0.8, coins);
                return;
            }
        }
        // ---- or it has seen better days
        let Some((_, s, l)) = worst else { return };
        let least = if free { 2.6 } else { kept_up(means) };
        if l.grade as f32 + 0.5 > least && !l.broken() {
            return;
        }
        let to = l.grade + 1;
        let cost = l.mending(to).0;
        let works = !l.broken() || self.bench_to_mend(id, Some(s), cost).is_some();
        let past_it = l.broken() && s != Seat::Head && (cost > spare || !works);
        if past_it {
            // cheaper to have another
            let d = self.p(id).droid.as_deref().expect("it was made");
            if let Some((_, _, price)) = self.best_buy(&self.both_in(self.p(id).town), d, s, spare, self.p(id).class()) {
                want(self, goer, Aim::Fill, Some(s), 0.85, price);
            }
            return;
        }
        if !works || self.benches_in(self.p(id).town).is_empty() {
            return;
        }
        if free {
            let much = if cost * 1.05 <= spare { 0.8 } else { 0.35 };
            self.works.wants.entry(id).or_insert(Want { aim: Aim::Mend, whom: id, seat: Some(s), much, coins: cost, since: now, tried: 0 }).much = much;
        } else if cost <= spare && r.chance(0.05 + 0.13 * care) {
            want(self, goer, Aim::Mend, Some(s), 0.8, cost);
        }
    }
    /// Out by the back door in the night, and the key turned. Nobody has told it that it may go; nobody has told it anything.
    fn put_out(&mut self, id: Id, owner: Id) {
        let now = self.clock.t;
        let at = self.whereabouts(id);
        let to = self.land.street_by(at[0] as i32, at[2] as i32).unwrap_or(at);
        self.leave_post(id);
        let town = self.p(id).town;
        let q = &mut self.people[id as usize];
        (q.role, q.house) = (Role::None, None);
        let d = q.droid.as_deref_mut().expect("it was made");
        (d.owner, d.firm) = (0, None);
        d.dread = (d.dread + 0.2).min(1.0);
        if d.on {
            q.mood.grief = (q.mood.grief + 0.5).min(1.0);
            q.need.purpose = (q.need.purpose - 0.4).max(0.0);
            let t = q.tie_mut(owner, now);
            t.kin = Kin::None;
            (t.like, t.trust) = ((t.like - 0.3).max(-1.0), (t.trust - 0.6).max(-1.0));
            // (the word for it is the same as for people)
            q.remember(Memory { when: now, act: Deed::Parted, by: owner, to: id, place: town, feel: -0.85, sure: 1.0, from: 0, note: String::new() });
        }
        self.put_android(id, Berth::Free, to);
    }

    /// Once a night in every town: the two houses put up their shutters and take stock, and whoever has been thinking about it has thought.
    pub(super) fn parts_overnight(&mut self, ti: usize) {
        let town = ti as u16;
        if self.towns[ti].folk.is_empty() || self.land.history.places[ti].kept() {
            return;
        }
        for makes in [true, false] {
            let Some(l) = self.house_in(town, makes) else { continue };
            self.fill_the_shelves(l);
            if makes { self.window_at_night(l) } else { self.yard_at_night(l) }
        }
        let tin: Vec<Id> = self.towns[ti].folk.iter().copied().filter(|i| self.p(*i).made()).collect();
        if tin.is_empty() && !book::MAKERS.contains(&self.land.towns[ti].culture) {
            return;
        }
        let mut r = daily(self, 0x0712, town as i64);
        self.with_a_spanner(town, &tin, &mut r);
        self.would_like_one(town, &mut r);
        self.would_look_round(town, &mut r);
        self.a_place_would_like_one(town, &mut r);
        self.nobody_to_do_it(town);
        // (whoever has a head under their arm puts it down somewhere by themselves: `heads_by_night`)
        for id in tin {
            self.is_fetched(id);
        }
        // and what nobody means any more, or who is not there to mean it
        let now = self.clock.t;
        let stale: Vec<Id> = self.works.wants.iter().filter(|(who, w)| self.p(**who).town == town && (now - w.since > if w.aim == Aim::Look { 4.0 } else { 40.0 } * DAY || !self.p(**who).alive() || w.whom != 0 && w.aim != Aim::Buy && !self.p(w.whom).alive())).map(|q| *q.0).collect();
        for who in stale {
            self.works.wants.remove(&who);
        }
        // a part in somebody's bag who has no use for it
        let hawk: Vec<Id> = self.towns[ti].folk.iter().copied().filter(|i| *i > PLAYER && !self.live.contains(i) && !self.works.wants.contains_key(i) && self.p(*i).bag.iter().any(|s| s.lump.is_some() && !s.locked())).collect();
        for who in hawk {
            self.works.wants.insert(who, Want { aim: Aim::Hawk, whom: who, seat: None, much: 0.8, coins: 0.0, since: now, tried: 0 });
        }
    }
    /// There is money in an arm, and there are always some about with nobody in, or nobody near.
    fn with_a_spanner(&mut self, town: u16, tin: &[Id], r: &mut Rng) {
        let wealth = self.land.towns[town as usize].wealth;
        if tin.len() < 5 || !r.chance((0.05 + 0.07 * (3.0 - wealth)).clamp(0.02, 0.24)) {
            return;
        }
        let clock = self.clock;
        let folk: Vec<Id> = self.mortals(town as usize).filter(|i| *i > PLAYER).collect();
        if folk.is_empty() {
            return;
        }
        // somebody who would
        let mut who = None;
        for _ in 0..14 {
            let i = folk[r.below(folk.len())];
            let q = self.p(i);
            let t = q.nature().temper;
            let bad = 0.5 * q.has_tag("sly") as u8 as f32 + 0.4 * q.has_tag("greedy") as u8 as f32 + 0.3 * (q.class() <= 1) as u8 as f32 + 0.6 * (0.45 - t.empathy) + 0.4 * (0.5 - t.self_control);
            if q.adult(&clock) && !q.role.law() && !matches!(q.role, Role::Stock | Role::Ruler | Role::Mayor) && !self.live.contains(&i) && !self.is_away(i) && self.trek_of(i).is_none() && !self.works.wants.contains_key(&i) && hands_of(q, None) == 2 && bad > 0.35 {
                who = Some(i);
                break;
            }
        }
        let Some(who) = who else { return };
        // and somebody who would not notice, or could not do much
        let v: Vec<(Id, f32)> = tin.iter().copied().filter(|i| !self.live.contains(i)).filter_map(|i| {
            let q = self.p(i);
            let d = q.droid.as_deref()?;
            if d.berth != Berth::Free || d.price.is_some() || d.owner == PLAYER || d.owner == who {
                return None;
            }
            let worth = Seat::LIMBS.into_iter().filter_map(|s| d.limb(s)).filter(|l| l.grade > 1).map(|l| l.worth()).fold(0.0, f32::max);
            let alone = if !d.on { 1.0 } else if !d.owned() { 0.5 } else if q.post.is_none() { 0.35 } else { 0.10 };
            (worth > 8.0).then_some((i, alone * worth.sqrt() / d.able().hit.max(0.4)))
        }).collect();
        if v.is_empty() {
            return;
        }
        let whom = v[r.weighted(&v.iter().map(|x| x.1).collect::<Vec<_>>())].0;
        let now = self.clock.t;
        self.works.wants.insert(who, Want { aim: Aim::Lift, whom, seat: None, much: 0.9, coins: 0.0, since: now, tried: 0 });
    }
    /// They were there, and alone with them, and had what one needs for it. Out of sight; in sight it is done with the hands
    /// (`Stage::unscrew`).
    pub(super) fn lifts_a_limb(&mut self, id: Id, whom: Id) {
        self.works.wants.remove(&id);
        let Some(s) = self.best_of(whom) else { return };
        let q = self.p(whom);
        let Some(d) = q.droid.as_deref().filter(|d| q.alive() && d.berth == Berth::Free) else { return };
        let mut r = daily(self, 0x11F7, id as i64);
        let on = d.on;
        let seen: Vec<Id> = { let at = self.whereabouts(whom); self.land.lot_at(at[0].floor() as i32, at[2].floor() as i32).map_or(vec![], |l| self.present(l).filter(|i| *i != id && *i != whom && self.p(*i).body.conscious()).take(6).collect()) };
        if on && (!seen.is_empty() || r.chance((0.25 + 0.3 * d.able().hit - 0.2 * self.p(id).muscle).clamp(0.1, 0.9))) {
            // (it did not hold still)
            let now = self.clock.t;
            let q = &mut self.people[whom as usize];
            q.mood.fear = (q.mood.fear + 0.5).min(1.0);
            q.need.safety = (q.need.safety - 0.3).max(0.0);
            let t = q.tie_mut(id, now);
            (t.fear, t.like) = ((t.fear + 0.4).min(1.0), (t.like - 0.4).max(-1.0));
            return;
        }
        let owner = self.says_mine(whom);
        let how = if on { Leave::Force } else { Leave::Dark };
        let Some(x) = self.comes_off(whom, id, how, s) else { return };
        let at = self.whereabouts(whom);
        if seen.is_empty() {
            self.part_missed(owner, whom, &x.limb);
            self.guilt.push(super::post::Guilt { who: id, to: owner, when: self.clock.t, act: Deed::Stole, what: format!("it was I who had the {} off {}, while there was nobody in", s.name(), self.p(whom).given) });
            let k = self.guilt.len().saturating_sub(240);
            self.guilt.drain(..k);
        } else {
            self.theft_of(id, whom, Some(&x.limb), at, &seen);
            if !seen.contains(&owner) {
                self.part_missed(owner, whom, &x.limb);
            }
        }
        if on {
            self.wrong(Deed::Unlimbed, id, whom, -0.7, at, &seen);
        }
        if let Some(s) = self.people[id as usize].bag.add(Stack { owner, ..Stack::part(x) }) {
            // (pockets full. It was dropped a street further on)
            if let (Some(l), Some(x)) = (self.house_in(self.p(id).town, false), s.lump) {
                self.kept_or_not(l, *x);
            }
        }
    }
    /// What on somebody would bring the most.
    pub(super) fn best_of(&self, id: Id) -> Option<Seat> {
        let d = self.p(id).droid.as_deref()?;
        Seat::LIMBS.into_iter().filter_map(|s| d.limb(s).map(|l| (l.worth(), s))).filter(|q| q.0 > 4.0).max_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1)
    }
    /// Those who could do with a pair of hands about the house, and those who could do with somebody to say good night to.
    fn would_like_one(&mut self, town: u16, r: &mut Rng) {
        let folk: Vec<Id> = self.mortals(town as usize).filter(|i| *i > PLAYER).collect();
        if folk.is_empty() || self.house_in(town, true).is_none() && self.house_in(town, false).is_none() {
            return;
        }
        let clock = self.clock;
        let has: Vec<Id> = self.towns[town as usize].folk.iter().filter_map(|i| self.p(*i).droid.as_ref().map(|d| d.owner)).filter(|o| *o != 0).collect();
        for i in folk {
            let q = self.p(i);
            let n = has.iter().filter(|o| **o == i).count();
            // whoever has money and has none thinks of it now and then, and whoever has one, of another. And whoever comes home to nobody thinks of it
            // more often than they would say, and looks in at the yard, where there are some that cost less
            let alone = q.partner == 0 && (q.need.company < 0.35 || q.mood.grief > 0.3 || q.has_tag("loner"));
            let odds = if n == 0 && q.class() >= 3 { 0.022 } else if n == 1 && q.class() >= 4 { 0.008 } else if n == 0 && alone { 0.010 } else { 0.0 };
            // (and nobody pays money to have something in the passage that makes the hair stand up on their neck)
            let odds = if odds > 0.0 { odds * (1.15 - 1.2 * super::clockwork::regard(self, i, None).1).max(0.08) } else { 0.0 };
            if odds == 0.0 || !r.chance(odds) {
                continue;
            }
            let spare = self.spare(Purse::Of(i));
            if spare < 5.0 || !q.adult(&clock) || q.home.is_none() || q.role == Role::Stock || self.live.contains(&i) || self.is_away(i) || self.works.wants.contains_key(&i) || self.trek_of(i).is_some() {
                continue;
            }
            let (coins, now) = (spare, self.clock.t);
            self.works.wants.insert(i, Want { aim: Aim::Buy, whom: 0, seat: None, much: 0.75, coins, since: now, tried: 0 });
        }
    }

    /// Most of those one meets in a yard have not come to have anything done. Whoever works in iron looks in every other week; so does whoever has one at home with a bad knee, in case; there are always
    /// a few who like to look; and if somebody was fond of one who has gone that way they are there the next morning.
    fn would_look_round(&mut self, town: u16, r: &mut Rng) {
        let Some(y) = self.house_in(town, false) else { return };
        let (clock, now) = (self.clock, self.clock.t);
        let folk = self.towns[town as usize].folk.clone();
        let owners: Vec<Id> = folk.iter().filter_map(|i| self.p(*i).droid.as_ref().map(|d| d.owner)).filter(|o| *o > PLAYER).collect();
        let staff = self.lots.get(&y).map_or(vec![], |f| f.staff.clone());
        // (whoever has sold them there does not come and look)
        let inside: Vec<Id> = self.works.mills.iter().filter(|m| m.lot == y).flat_map(|m| m.loads.iter().filter_map(|l| l.what.who())).chain(self.on_the_shelves(y)).filter(|i| self.p(*i).alive()).collect();
        let mut v: Vec<(f32, Id, Id)> = vec![];
        for i in folk.iter().copied().filter(|i| *i > PLAYER) {
            let q = self.p(i);
            if !q.alive() || !q.adult(&clock) || staff.contains(&i) || inside.contains(&i) || q.role == Role::Stock || self.live.contains(&i) || self.is_away(i) || self.works.wants.contains_key(&i) || self.trek_of(i).is_some() {
                continue;
            }
            if q.droid.as_ref().is_some_and(|d| d.owner != 0 || d.firm.is_some() || d.price.is_some() || !d.on || !d.moves()) {
                continue;
            }
            let of = inside.iter().filter(|k| !self.p(**k).memory.iter().any(|m| m.act == Deed::Parted && m.by == i)).filter_map(|k| q.tie(*k).map(|t| (t.like + if t.kin != Kin::None { 0.4 } else { 0.0 }, *k))).max_by(|a, b| a.0.total_cmp(&b.0)).filter(|b| b.0 > 0.45);
            let t = q.nature().temper;
            let trade = matches!(q.role, Role::Smith | Role::Mechanic | Role::Engineer) as u8 as f32;
            let odds = 0.012 + 0.10 * trade + 0.05 * owners.contains(&i) as u8 as f32 + 0.10 * (0.42 - t.empathy).max(0.0) + 0.05 * (q.has_tag("nosy") || q.has_tag("cruel")) as u8 as f32 + 0.05 * q.made() as u8 as f32;
            if let Some((_, k)) = of.filter(|_| r.chance(0.45)) {
                v.push((r.f32() - 1.0, i, k));
            } else if r.chance(odds) {
                v.push((r.f32(), i, i));
            }
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.truncate(5 + folk.len() / 16);
        for (_, i, whom) in v {
            self.works.wants.insert(i, Want { aim: Aim::Look, whom, seat: None, much: 0.8, coins: 0.0, since: now, tried: 0 });
        }
    }

    /// A shop, a school, the town: what a place would have one for, if it could (`made::calls_for`). It takes one out of the window that was drawn for
    /// such work, or as near to that as there is money for; and those who have been doing that work until now may look on while it is shown the way.
    fn a_place_would_like_one(&mut self, town: u16, r: &mut Rng) {
        let Some(w) = self.house_in(town, true).filter(|_| r.chance(0.22)) else { return };
        let there: Vec<Id> = self.on_offer(w).into_iter().filter(|i| !self.live.contains(i)).collect();
        let some: Vec<Place> = (0..self.land.towns[town as usize].lots.len() as u16).map(|l| (town, l)).filter(|l| *l != w && self.land.stands(*l) && self.lots.get(l).is_some_and(|f| !f.staff.is_empty() && f.owner != PLAYER) && ARCHES[self.arch(*l) as usize].cat != Cat::Home && !calls_for(self.arch(*l)).is_empty()).collect();
        if there.is_empty() || some.is_empty() {
            return;
        }
        let l = some[r.below(some.len())];
        let of = if civic(self.arch(l)) { Purse::Town(town) } else { Purse::Till(l) };
        // (it is not bought every day)
        let most = self.spare(of) * 1.6;
        let staff: Vec<Id> = self.lots[&l].staff.iter().copied().filter(|i| self.p(*i).made()).collect();
        let open: Vec<(Role, f32)> = calls_for(self.arch(l)).iter().filter(|c| staff.iter().filter(|i| self.p(**i).role == c.0).count() < c.1 as usize).map(|c| (c.0, c.2)).collect();
        let best = there.iter().flat_map(|i| open.iter().map(move |o| (*i, *o))).filter_map(|(i, (role, pull))| {
            let d = self.p(i).droid.as_deref()?;
            let price = d.price.filter(|p| *p <= most)?;
            let fits = suits(d.class(), role) * if d.model().jobs.contains(&role) { 1.6 } else { 1.0 } * pull.sqrt();
            (fits > 0.35).then_some((fits * d.health() - 0.4 * price / most, i, role, price))
        }).max_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, id, role, price)) = best else { return };
        self.pays(of, w, price);
        let (now, at) = (self.clock.t, self.entry(w));
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
            d.remember(Past { when: now, what: Change::Sold, seat: None, limb: None, by: 0 });
            (d.price, d.dread) = (None, (d.dread - 0.12).max(0.0));
        }
        if self.p(id).droid.as_ref().is_some_and(|d| !d.on && !d.head.broken()) {
            self.wake(id, 0);
        }
        self.put_android(id, Berth::Free, at);
        self.assign_android(id, l, role);
        let place = self.lots.get(&l).map_or(String::new(), |f| f.name.clone());
        let q = &mut self.people[id as usize];
        q.need.purpose = (q.need.purpose + 0.35).min(1.0);
        q.mood.joy = (q.mood.joy + 0.2).min(1.0);
        q.note(now, format!("I am a {} now, at {place}. They asked what I cost, and not what I am called.", role.title()), 0.6, vec![]);
        // (whoever works there is told, and says good morning, or does not)
        for o in self.lots.get(&l).map_or(vec![], |f| f.staff.clone()).into_iter().filter(|o| *o != id && *o > PLAYER).take(2) {
            self.meet(o, id, 0.4);
        }
    }

    // ------------------------------------------------------------- what a hand knows

    /// A night's thoughts of a hand that is not theirs: it goes on knowing what it knew, and they come to know a little of it. And whoever
    /// sees somebody every day with their own arm on, and has theirs, may come to think that there is something to be done about it.
    pub(super) fn learns_from_the_hand(&mut self, id: Id) {
        let q = self.p(id);
        let Some(d) = q.droid.as_deref().filter(|d| d.on) else { return };
        let mut v = vec![];
        for s in [Seat::ArmL, Seat::ArmR] {
            let Some(l) = d.limb(s).filter(|l| l.first != id && l.first > PLAYER && l.grade > 0) else { continue };
            let was = self.p(l.first);
            if was.made() && was.role != Role::None {
                v.push((was.role.skill(), 0.6 * d.own[s.i() - 1]));
            }
        }
        for (k, hours) in v {
            // (as much as the hand had learnt, and no more)
            let far = self.p(id).skill(k);
            if far < 0.6 {
                self.people[id as usize].practise(k, hours);
            }
        }
    }
    /// Two who are friends, and each has on what was the other's. It costs both of them a grade, and they do it all the same.
    pub(super) fn give_back(&mut self, a: Id, b: Id) -> bool {
        let friends = |x: Id, y: Id| self.p(x).tie(y).is_some_and(|t| t.like > 0.2 && t.trust > 0.1);
        if !friends(a, b) || !friends(b, a) {
            return false;
        }
        let theirs = |of: Id, on: Id| {
            let d = self.p(on).droid.as_deref()?;
            Seat::LIMBS.into_iter().find(|s| d.limb(*s).is_some_and(|l| l.first == of && l.grade > 1))
        };
        let (Some(x), Some(y)) = (theirs(a, b), theirs(b, a)) else { return false };
        if !x.goes(y) || [a, b].iter().any(|i| hands_of(self.p(*i), None) < 2 || self.p(*i).droid.as_ref().is_none_or(|d| !d.on || d.price.is_some() || d.berth != Berth::Free) || self.being_seen_to(*i, None)) {
            return false;
        }
        let (Some(mine), Some(hers)) = (self.comes_off(b, a, Leave::Trust, x), self.comes_off(a, b, Leave::Trust, y)) else { return false };
        for (who, by, at, l) in [(a, b, y, mine), (b, a, x, hers)] {
            if let Err((l, _)) = self.goes_on(who, by, Leave::Trust, at, l) {
                let _ = self.people[who as usize].bag.add(Stack::part(l));
            }
        }
        true
    }
}

// ---------------------------------------------------------------------------------------- the same in sight

impl Stage {
    /// Somebody stands at the counter about a part, or about one of them. The bargain is the one they would have struck out of sight, and it is
    /// struck at once; then they say what it was about, and the keeper says what it comes to. True when there is no more to it.
    pub(super) fn over_a_part(&mut self, a: &mut Live, l: Place, dt: f32) -> bool {
        if a.t - dt > 0.0 {
            if a.t > 2.2 {
                a.act = Act::None;
            }
            return a.t > 2.2;
        }
        // (the books go by where they are, and where whoever has come along with them is)
        self.soc.p_mut(a.id).at = a.pos.into();
        let with = self.soc.works.wants.get(&a.id).map_or(0, |w| w.whom);
        if let Some(at) = self.get(with).map(|b| b.pos).filter(|_| with != a.id) {
            self.soc.p_mut(with).at = at.into();
        }
        if self.soc.works.jobs.iter().any(|j| j.has(a.id) && !j.ready()) {
            // it has been left already, and one waits
            a.act = Act::LookAround;
            return false;
        }
        // (whoever gives up theirs says something first, and is answered. It has to be asked before the papers have gone over)
        let yard = self.soc.arch(l) == RECYCLER;
        let bye = self.soc.works.wants.get(&a.id).filter(|w| w.aim == Aim::Sell && yard).map(|w| w.whom).and_then(|whom| { let mut r = a.rng.fork("bye"); Some((whom, super::gloat::hands_over(&self.soc, a.id, whom, &mut r)?)) });
        let bringing = self.soc.works.wants.get(&a.id).is_some_and(|w| matches!(w.aim, Aim::Sell | Aim::Hawk));
        let Some(b) = self.soc.about_a_part(a.id, Some(l)) else {
            a.act = if a.rng.chance(0.5) { Act::Shrug } else { Act::ShakeHead };
            return false;
        };
        let keeper = self.shade(b.keeper).copied().filter(|s| b.keeper != 0 && (s.pos - a.pos).length() < 6.0);
        if let Some(s) = keeper {
            a.yaw = yaw_of(s.pos - a.pos);
        }
        if b.what.is_empty() {
            // (they were only looking)
            a.act = Act::LookAround;
            if a.rng.chance(0.4) { self.the_clerk_says(l, a.id, false, None, 1.0) }
            return false;
        }
        if let Some((whom, (says, answer))) = bye {
            let long = 1.6 + 0.052 * says.len() as f32;
            self.speak(a, whom, says, 0.55);
            let mut then = long;
            if let Some(text) = answer {
                then += 1.6 + 0.052 * text.len() as f32;
                self.mail.push((whom, Msg::Later { from: a.id, text, secs: long }));
            }
            self.the_clerk_says(l, a.id, true, Some(whom), then);
            if b.bill != 0.0 {
                self.events.push(Event::Sound { name: "coin", at: a.pos + Vec3::Y, loud: 0.4 });
                self.rings_up(a.pos);
            }
            a.act = Act::Point;
            return false;
        }
        self.utter(a, b.keeper, &Topic::Order(b.what.clone()));
        if yard && a.rng.chance(0.6) {
            self.the_clerk_says(l, a.id, bringing, None, 2.6);
        } else if keeper.is_some() {
            self.mail.push((b.keeper, Msg::Say { from: a.id, topic: Topic::Price(b.what.clone(), b.bill.abs()), secs: 2.4 }));
        }
        if b.bill != 0.0 {
            self.events.push(Event::Sound { name: "coin", at: a.pos + Vec3::Y, loud: 0.4 });
            self.rings_up(a.pos);
        }
        a.act = Act::Point;
        false
    }

    /// Beside somebody who does not move, or had better not, with a spanner. It takes as long as it takes; whoever comes round the corner sees
    /// it, and so does whoever it is done to, if there is anybody in. True when it is over, one way or the other.
    pub(super) fn unscrew(&mut self, a: &mut Live, whom: Id, dt: f32) -> bool {
        let Some((pos, put, on)) = self.get(whom).map(|v| (v.pos, v.vel.length() < 0.4, self.soc.p(whom).droid.as_ref().is_some_and(|d| d.on))) else { return true };
        if (pos - a.pos).length() > 1.9 || !put || !self.soc.p(whom).alive() {
            (a.act, a.tgt) = (Act::None, None);
            return true;
        }
        if a.t - dt <= 0.0 {
            // (not with somebody standing there)
            let eyes = self.near(a.pos, 11.0).filter(|s| s.id != a.id && s.id != whom && !s.down).count();
            if eyes > 0 && a.rng.chance(0.8) {
                self.soc.works.wants.remove(&a.id);
                return true;
            }
        }
        self.turn(a, yaw_of(pos - a.pos), dt);
        (a.act, a.tgt) = (Act::Operate, Some(pos + Vec3::Y * 1.1));
        if a.rng.chance(dt * 1.2) {
            self.events.push(Event::Sound { name: "metal", at: pos + Vec3::Y, loud: 0.25 });
        }
        if on && a.t > 1.2 {
            // it has felt something
            self.mail.push((whom, Msg::Look { at: a.eye(), who: a.id, pull: 1.4 }));
        }
        let Some(s) = self.soc.best_of(whom) else { return true };
        let how = if on { Leave::Force } else { Leave::Dark };
        if a.t < self.soc.takes(a.id, whom, s, how) {
            return false;
        }
        (a.act, a.tgt) = (Act::None, None);
        self.soc.works.wants.remove(&a.id);
        if on {
            // whoever is awake, and has a hand, has something to say about it
            let hit = self.soc.p(whom).droid.as_ref().map_or(0.0, |d| d.able().hit);
            if a.rng.chance((0.25 + 0.35 * hit - 0.2 * self.soc.p(a.id).muscle).clamp(0.1, 0.9)) {
                let me = a.pos;
                if let Some(v) = self.get_mut(whom) {
                    v.feel("fear", 0.8);
                    v.feel("anger", 0.4);
                    v.react = super::live::React::Flee { from: me, t: 8.0 };
                }
                return true;
            }
        }
        // (whoever does it is not on the stage while they are at it: it is done in the books, and they are told)
        let owner = self.soc.says_mine(whom);
        let seen: Vec<Id> = self.onlookers(&[a.id, whom]).into_iter().filter(|w| *w != a.id && *w != whom).collect();
        let Some(x) = self.soc.comes_off(whom, a.id, how, s) else { return true };
        self.refit(whom);
        self.events.push(Event::Sound { name: "servo", at: pos + Vec3::Y * 1.2, loud: 0.5 });
        self.events.push(Event::Spark { at: pos + Vec3::Y * 1.2 });
        self.soc.theft_of(a.id, whom, Some(&x.limb), pos.into(), &seen);
        if !seen.contains(&owner) {
            self.soc.part_missed(owner, whom, &x.limb);
        }
        if on {
            self.soc.wrong(Deed::Unlimbed, a.id, whom, -0.7, pos.into(), &seen);
        }
        a.hold = [0, Stack::part(x).id];
        if let Some(s) = self.soc.p_mut(a.id).bag.add(Stack { owner, ..Stack::part(x) }) {
            self.drop_at(s, a.pos + Vec3::Y, Vec3::ZERO);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::bay::tests::{both, money, until};
    use super::super::made::tests::{everyone, in_order};
    use super::super::made::Draft;
    use super::*;
    use crate::droid::Class;

    fn droid(s: &Society, id: Id) -> &Droid {
        s.p(id).droid.as_deref().expect("somebody who was made")
    }
    /// Somebody grown, with a door of their own, in that town.
    fn someone(s: &Society, town: u16, ok: impl Fn(&super::super::person::Person) -> bool) -> Id {
        s.mortals(town as usize).find(|i| { let q = s.p(*i); *i > PLAYER && q.adult(&s.clock) && q.home.is_some() && q.role != Role::Stock && !s.is_away(*i) && ok(q) }).expect("somebody like that")
    }
    fn made(s: &mut Society, town: u16, c: Class, owner: Id) -> Id {
        let (at, culture) = (s.middle(town), s.land.towns[town as usize].culture);
        let id = s.make_android(&Draft::new(c, Role::None, town, culture), at);
        if owner != 0 {
            s.give_android(id, owner);
        }
        id
    }
    fn wants(aim: Aim, whom: Id, seat: Option<Seat>, coins: f32) -> Want {
        Want { aim, whom, seat, much: 0.9, coins, since: 0.0, tried: 0 }
    }
    fn grade(s: &Society, id: Id, at: Seat) -> Option<u8> {
        droid(s, id).limb(at).map(|l| l.grade)
    }

    /// There are always some who only look. A smith goes home with iron, and has paid for it; and whoever was fond of one of those on the racks is there before the week is out, and takes them along.
    #[test]
    fn somebody_comes_and_looks() {
        let (mut s, _, y) = both();
        let town = y.0;
        let id = s.on_the_shelves(y).into_iter().find(|i| !s.is_down_there(*i, y) && s.p(*i).wakeful()).expect("there is somebody on a rack");
        let staff = s.lots[&y].staff.clone();
        let who = someone(&s, town, |q| !staff.contains(&q.id) && !matches!(q.role, Role::Smith | Role::Mechanic | Role::Engineer));
        let now = s.clock.t;
        (s.p_mut(who).coins, s.p_mut(who).tie_mut(id, now).like) = (4000.0, 0.9);
        let mut r = Rng::new(77);
        let (mut looks, mut nights) = (0, 0);
        while nights < 30 && !s.works.wants.get(&who).is_some_and(|w| w.whom == id) {
            s.works.wants.clear();
            s.would_look_round(town, &mut r);
            looks += s.works.wants.values().filter(|w| w.aim == Aim::Look).count();
            nights += 1;
        }
        eprintln!("{looks} of them in {nights} nights");
        assert!(nights < 30 && looks >= 3 * nights, "{looks} in {nights} nights");
        assert_eq!(s.where_about_parts(who), Some((y, 0)), "nobody has to be brought");
        let all = money(&s);
        let d = s.about_a_part(who, Some(y)).expect("there is money for it");
        assert!(d.what == s.p(id).given && d.bill > 0.0 && droid(&s, id).owner == who && !matches!(droid(&s, id).berth, Berth::Line(_)), "{d:?} {:?}", droid(&s, id).berth);
        assert!((money(&s) - all).abs() < 0.01, "what the one has less the other has more");
        // ---- iron
        let smith = someone(&s, town, |q| matches!(q.role, Role::Smith | Role::Mechanic | Role::Engineer) && !staff.contains(&q.id));
        s.p_mut(smith).coins = 60.0;
        let all = money(&s);
        s.lots.get_mut(&y).expect("the yard").stock.give(super::super::item::SCRAP, 12);
        s.works.wants.insert(smith, wants(Aim::Look, smith, None, 0.0));
        let had = s.lots[&y].stock.count(super::super::item::SCRAP);
        let d = s.about_a_part(smith, Some(y)).expect("something comes of it");
        assert!(d.bill > 0.0 && s.lots[&y].stock.count(super::super::item::SCRAP) < had && (money(&s) - all).abs() < 0.01, "{d:?}");
        // ---- and nothing at all, but for what is in their journal that night
        let idle = someone(&s, town, |q| !staff.contains(&q.id) && !matches!(q.role, Role::Smith | Role::Mechanic | Role::Engineer) && q.id != who);
        s.works.wants.insert(idle, wants(Aim::Look, idle, None, 0.0));
        let n = s.p(idle).journal.len();
        let d = s.about_a_part(idle, Some(y)).expect("one may look");
        assert!(d.bill == 0.0 && d.what.is_empty() && s.p(idle).journal.len() == n + 1 && !s.works.wants.contains_key(&idle));
        in_order(&s);
    }

    /// Whatever anybody agrees on over either counter, what one purse has less another has more; nobody pays with what they have not got;
    /// and what was agreed on is so.
    #[test]
    fn what_one_has_less_another_has_more() {
        let (mut s, w, y) = both();
        s.lots.get_mut(&w).expect("the works").coins += 4000.0;
        s.towns[y.0 as usize].treasury += 8000.0;
        let owner = someone(&s, w.0, |_| true);
        s.p_mut(owner).coins = 3000.0;
        let deal = |s: &mut Society, id: Id, want: Want, l: Place| {
            s.works.wants.insert(id, want);
            let all = money(s);
            let got = s.about_a_part(id, Some(l));
            assert!((money(s) - all).abs() < 0.1, "{want:?}: {} and then {}", all, money(s));
            assert!(s.people.iter().all(|q| q.coins > -0.01) && s.towns.iter().all(|t| t.treasury.is_finite()));
            in_order(s);
            got
        };
        // ---- an arm is to be mended: it is written down, and paid for
        let id = made(&mut s, w.0, Class::Fembot, owner);
        s.p_mut(id).droid.as_mut().and_then(|d| d.limb_mut(Seat::ArmL)).expect("an arm").grade = 2;
        let d = deal(&mut s, id, wants(Aim::Mend, id, Some(Seat::ArmL), 10.0), w).expect("they can do that");
        assert!(d.bill > 0.0 && s.works.jobs.iter().any(|j| j.has(id) && matches!(j.ask, Ask::Mend(g) if g > 2) && (j.coins - d.bill).abs() < 0.01) && !s.works.wants.contains_key(&id));
        // ---- one is missing: out of what hangs there. (Three thousand coins make a good house, and there it would be made for them:
        // `in_a_good_house_everything_matches`. This one is kept as a modest house keeps one)
        let id = made(&mut s, w.0, Class::Basic, owner);
        s.p_mut(id).house = Some(1);
        s.comes_off(id, 0, Leave::Papers, Seat::ArmR);
        let have = |s: &Society, l: Place| s.lots[&l].stock.iter().filter(|x| x.lump.is_some()).count();
        let (l, _) = { s.works.wants.insert(id, wants(Aim::Fill, id, Some(Seat::ArmR), 10.0)); s.where_about_parts(id).expect("there is an arm to be had somewhere") };
        let n = have(&s, l);
        let d = deal(&mut s, id, wants(Aim::Fill, id, Some(Seat::ArmR), 10.0), l).expect("they have one");
        assert!(d.bill > 0.0 && have(&s, l) + 1 == n, "{} for {}, and there are {} where there were {n}: {:?} {}", d.bill, d.what, have(&s, l), (l == w, l == y), s.p(id).class());
        assert!(grade(&s, id, Seat::ArmR).is_some_and(|g| g > 0) || s.works.jobs.iter().any(|j| j.has(id) && matches!(j.ask, Ask::Fit(_))));
        // ---- a good one for a bad one, and something over
        let id = made(&mut s, w.0, Class::Labor, owner);
        s.kept_or_not(y, Lump::from(Limb { grade: 1, ..Limb::new(Class::Basic, 0, Seat::LegL, 77) }));
        s.kept_or_not(y, Lump::from(Limb { grade: 1, ..Limb::new(Class::Basic, 0, Seat::ArmL, 78) }));
        let had = s.p(owner).coins;
        let d = deal(&mut s, owner, wants(Aim::Swap, id, Some(Seat::ArmL), 10.0), y).expect("somebody will have it");
        assert!(d.bill < 0.0 && (s.p(owner).coins - had + d.bill).abs() < 0.01 && droid(&s, id).limb(Seat::ArmL).is_some_and(|l| l.first != id && l.grade > 0 && l.worth() < Limb::new(Class::Labor, droid(&s, id).head.model, Seat::ArmL, 1).worth() * 0.6));
        assert!(s.p(id).tie(owner).is_some_and(|t| t.trust < 0.2) && s.p(id).memory.iter().any(|m| m.act == Deed::Cheated && m.by == owner));
        // ---- somebody is sold to the works, and stands in the window
        let id = made(&mut s, w.0, Class::Nandroid, owner);
        let d = deal(&mut s, owner, wants(Aim::Sell, id, None, 0.0), w).expect("as good as new");
        assert!(d.bill < 0.0 && s.on_offer(w).contains(&id) && droid(&s, id).price.is_some_and(|p| p > -d.bill * 1.6));
        // ---- and bought again by somebody else, who goes home with whoever they like best
        let buyer = someone(&s, w.0, |q| q.id != owner);
        s.p_mut(buyer).coins = 9000.0;
        let n = s.androids_of(buyer).len();
        let d = deal(&mut s, buyer, wants(Aim::Buy, 0, None, 0.0), w).expect("there are some in the window");
        assert!(d.bill > 0.0 && s.androids_of(buyer).len() == n + 1 && s.androids_of(buyer).iter().any(|i| s.p(*i).given == d.what && droid(&s, *i).price.is_none() && droid(&s, *i).berth == Berth::Free));
        // ---- to the yard, with what is left of one
        let id = made(&mut s, w.0, Class::Basic, owner);
        let d = deal(&mut s, owner, wants(Aim::Sell, id, None, 0.0), y).expect("they take anything");
        assert!(d.bill < 0.0 && droid(&s, id).owner == 0);
        // ---- something in a bag
        let who = someone(&s, w.0, |q| q.id != owner && q.id != buyer);
        let _ = s.p_mut(who).bag.add(Stack::part(Lump::from(Limb { grade: 3, ..Limb::new(Class::Fembot, 0, Seat::ArmL, 79) })));
        let d = deal(&mut s, who, wants(Aim::Hawk, who, None, 0.0), y).expect("they take anything");
        assert!(d.bill < 0.0 && s.p(who).bag.iter().all(|x| x.lump.is_none()));
        // ---- and nobody gives anything on credit
        let id = made(&mut s, w.0, Class::Fembot, owner);
        s.p_mut(id).droid.as_mut().and_then(|d| d.limb_mut(Seat::ArmL)).expect("an arm").grade = 1;
        s.p_mut(owner).coins = 3.0;
        for _ in 0..3 {
            assert!(deal(&mut s, id, wants(Aim::Mend, id, Some(Seat::ArmL), 10.0), w).is_none());
        }
        assert!(s.works.jobs.iter().all(|j| !j.has(id)));
        // (three times, and they let it be)
        s.works.wants.insert(id, wants(Aim::Mend, id, Some(Seat::ArmL), 10.0));
        (0..3).for_each(|_| { let _ = s.about_a_part(id, Some(w)); });
        assert!(!s.works.wants.contains_key(&id));
    }

    /// She belongs to herself, and one leg is not there. Every night she counts what there is in the jar, and one day there is enough; then she
    /// goes and has it done, and it is a leg that somebody else had before.
    #[test]
    fn one_who_is_her_own_saves_up_for_a_leg() {
        let (mut s, w, y) = both();
        let id = made(&mut s, w.0, Class::Fembot, 0);
        s.p_mut(id).coins = 0.0;
        s.comes_off(id, 0, Leave::Dark, Seat::LegR);
        s.works.unfelt.clear();
        // (there is one to be had, and it is not a new one)
        s.kept_or_not(y, Lump::from(Limb { grade: 3, first: 77, ..Limb::new(Class::Basic, 0, Seat::LegR, 91) }));
        s.thinks_of(id);
        let jar = *s.works.wants.get(&id).expect("she has thought of it");
        assert!(jar.aim == Aim::Fill && jar.seat == Some(Seat::LegR) && jar.much < 0.5 && jar.coins > 0.0 && s.part_pull(id) == 0.0);
        s.p_mut(id).coins = jar.coins * 0.6;
        s.thinks_of(id);
        let more = *s.works.wants.get(&id).expect("she still thinks of it");
        assert!(more.much > jar.much && more.much < 0.5 && more.since == jar.since);
        s.p_mut(id).coins = jar.coins * 1.4;
        s.thinks_of(id);
        assert!(s.part_pull(id) > 0.9 && s.where_about_parts(id).is_some());
        // ---- and she goes, all by herself
        s.refit(id);
        let took = until(&mut s, 6.0, |s| droid(s, id).has(Seat::LegR) && s.works.jobs.iter().all(|j| !j.has(id)));
        let took = took.unwrap_or_else(|| panic!("she never got there: {:?} {:?} {:?}", s.errands[id as usize], s.works.wants.get(&id), s.works.jobs.iter().find(|j| j.has(id))));
        let d = droid(&s, id);
        eprintln!("after {took:.1} hours: {}; {:.1} left of {:.1}", d.describe(), s.p(id).coins, jar.coins * 1.4);
        assert!(d.moves() && d.berth == Berth::Free && d.on && s.p(id).coins < jar.coins * 1.4 && !s.works.wants.contains_key(&id));
        // (either somebody at a bench saw to it, or she went to the yard, where nobody does that for anybody, and did it herself. She has it down
        // either way)
        let q = s.p(id);
        assert!(q.memory.iter().any(|m| m.act == Deed::Healed) || d.past.last().is_some_and(|p| p.what == Change::Fitted && p.by == id));
        assert!(q.journal.iter().any(|n| n.text.contains("right leg") && n.weight > 0.6), "{:?}", q.journal);
        in_order(&s);
    }

    /// Whoever has the papers for one that is falling to bits sees to it, if there is money in the house and any kindness; and in a house with
    /// neither it is put off, and put off, and one night there is somebody standing in the street.
    #[test]
    fn it_is_seen_to_or_it_is_put_off() {
        let mut out = vec![];
        for (rich, kind) in [(true, 0.9f32), (false, -0.6)] {
            let (mut s, w, _) = both();
            let owner = someone(&s, w.0, |q| if rich { q.class() >= 2 } else { q.class() <= 1 });
            s.p_mut(owner).coins = if rich { 4000.0 } else { 4.0 };
            let (mut seen, mut gone, mut sold) = (0, 0, 0);
            for _ in 0..20 {
                let id = made(&mut s, w.0, Class::Basic, owner);
                for q in Seat::LIMBS {
                    if let Some(l) = s.p_mut(id).droid.as_mut().and_then(|d| d.limb_mut(q)) {
                        l.grade = 1;
                    }
                }
                s.p_mut(id).droid.as_mut().expect("made").head.grade = 2;
                let now = s.clock.t;
                s.p_mut(owner).tie_mut(id, now).like = kind;
                for _ in 0..40 {
                    s.clock.t += DAY;
                    s.thinks_of(id);
                    if droid(&s, id).owner == 0 {
                        gone += 1;
                        assert!(s.p(id).alive() && s.p(id).role == Role::None && s.p(id).memory.iter().any(|m| m.act == Deed::Parted && m.by == owner));
                        break;
                    }
                    if s.works.wants.get(&owner).is_some_and(|w| w.aim == Aim::Sell) {
                        sold += 1;
                        break;
                    }
                    if s.works.wants.values().any(|w| w.whom == id && w.aim == Aim::Mend) {
                        seen += 1;
                        break;
                    }
                }
                s.works.wants.clear();
            }
            in_order(&s);
            eprintln!("{}: {seen} were to be mended, {gone} stood in the street, {sold} were to be sold", if rich { "well off, and fond of them" } else { "with nothing, and not" });
            out.push((seen, gone + sold));
        }
        assert!(out[0].0 >= 15 && out[1].0 <= 2 && out[1].1 >= 5, "{out:?}");
    }

    /// Somebody with a spanner, at night, and one who is not in. In the morning there is an arm less, and nobody knows who; the thief has it,
    /// and a bad conscience, and sells it.
    #[test]
    fn an_arm_in_the_night() {
        let (mut s, w, y) = both();
        s.towns[y.0 as usize].treasury += 500.0;
        let (owner, thief) = { let a = someone(&s, w.0, |_| true); (a, someone(&s, w.0, |q| q.id != a)) };
        let id = made(&mut s, w.0, Class::Labor, owner);
        s.switch_android(id, false, owner);
        let at = s.middle(w.0);
        s.put_android(id, Berth::Free, at);
        s.works.wants.insert(thief, wants(Aim::Lift, id, None, 0.0));
        assert!(s.easy_arm(thief).is_some_and(|q| q.0 == id) && s.part_pull(thief) == 0.0);
        s.lifts_a_limb(thief, id);
        let d = droid(&s, id);
        assert!(d.lacks().count() == 1 && s.works.unfelt.len() == 1 && !s.works.wants.contains_key(&thief));
        let x = s.p(thief).bag.iter().find_map(|x| x.lump.as_deref().map(|l| (*l, x.owner))).expect("in their bag");
        assert!(x.0.limb.first == id && x.0.limb.grade == 4 && x.1 == owner);
        let known: Vec<Id> = s.p(owner).memory.iter().filter(|m| m.act == Deed::Stole).map(|m| m.by).collect();
        assert!(!known.is_empty() && known.iter().all(|b| *b == 0 || *b == thief), "{known:?}");
        // ---- it is worth something at the other end of town
        s.parts_overnight(w.0 as usize);
        assert!(s.works.wants.get(&thief).is_some_and(|w| w.aim == Aim::Hawk));
        let had = s.p(thief).coins;
        s.about_a_part(thief, Some(y)).expect("they do not ask");
        assert!(s.p(thief).coins > had && s.p(thief).bag.iter().all(|x| x.lump.is_none()));
        // ---- somebody plugs it in, and it counts
        s.wake(id, owner);
        s.finds_out();
        assert!(s.p(id).memory.iter().any(|m| m.act == Deed::Unlimbed && m.by == 0));
        in_order(&s);
    }

    /// In a good house everything is to match. She has had somebody else's arm for a year and does not look at it any more; it is a builder's, and there
    /// are guests. One is made for her.
    #[test]
    fn in_a_good_house_everything_matches() {
        let (mut s, w, _) = both();
        s.lots.get_mut(&w).expect("the works").coins += 2000.0;
        let owner = someone(&s, w.0, |_| true);
        (s.p_mut(owner).coins, s.p_mut(owner).house) = (6000.0, Some(4));
        let id = made(&mut s, w.0, Class::Nandroid, owner);
        s.p_mut(id).house = Some(4);
        s.comes_off(id, 0, Leave::Own, Seat::ArmR).expect("an arm");
        s.goes_on(id, 0, Leave::Own, Seat::ArmR, Lump::from(Limb { first: 77, ..Limb::new(Class::Labor, 0, Seat::ArmR, 5) })).map_err(|e| e.1).expect("anything fits");
        s.p_mut(id).droid.as_mut().expect("made").own[2] = 0.9;
        let mut nights = 0;
        while s.works.wants.is_empty() && nights < 200 {
            s.clock.t += DAY;
            nights += 1;
            s.thinks_of(id);
        }
        let (who, want) = s.works.wants.iter().next().map(|(k, v)| (*k, *v)).expect("somebody has noticed");
        assert!(want.aim == Aim::Fill && want.whom == id && want.seat == Some(Seat::ArmR), "{want:?} after {nights} nights");
        assert_eq!(s.where_about_parts(who).map(|q| q.0), Some(w));
        let all = money(&s);
        let d = s.about_a_part(who, Some(w)).expect("they make it");
        assert!(d.bill > 20.0 && (money(&s) - all).abs() < 0.1);
        let j = s.works.jobs.iter().find(|j| j.has(id)).expect("a ticket").clone();
        assert!(matches!(&j.ask, Ask::Fit(x) if x.limb.same_make(&droid(&s, id).head) && x.limb.grade == s.bench_of(w).expect("a bench").best && x.limb.first == 0), "{:?}", j.ask);
        let at = s.entry(w);
        s.put_android(id, Berth::Free, at);
        until(&mut s, 5.0, |s| s.works.jobs.iter().all(|j| !j.has(id))).expect("somebody does it");
        let d = droid(&s, id);
        assert!(d.on && d.all().all(|(_, l)| l.same_make(&d.head)) && s.p(id).memory.iter().any(|m| m.act == Deed::Unlimbed && m.by == owner), "she knows whose idea it was");
        in_order(&s);
    }

    /// Two who are friends, and each has on what was the other's.
    #[test]
    fn whoever_is_a_friend_gives_it_back() {
        let (mut s, w, _) = both();
        let (a, b) = (made(&mut s, w.0, Class::Fembot, 0), made(&mut s, w.0, Class::Fembot, 0));
        for (x, l, y, r) in [(a, Seat::ArmL, b, Seat::ArmR)] {
            let (one, other) = (s.comes_off(x, 0, Leave::Own, l).expect("an arm"), s.comes_off(y, 0, Leave::Own, r).expect("an arm"));
            s.goes_on(x, 0, Leave::Own, l, other).map_err(|e| e.1).expect("it fits");
            s.goes_on(y, 0, Leave::Own, r, one).map_err(|e| e.1).expect("it fits");
        }
        assert!(!s.give_back(a, b), "they have never met");
        let now = s.clock.t;
        for (x, y) in [(a, b), (b, a)] {
            let t = s.p_mut(x).tie_mut(y, now);
            (t.like, t.trust) = (0.6, 0.5);
        }
        assert!(s.give_back(a, b));
        assert!([a, b].iter().all(|i| droid(&s, *i).all().all(|(_, l)| l.first == *i || l.grade == 5) && droid(&s, *i).all().filter(|(_, l)| l.first != *i).count() == 0));
        assert!(!s.give_back(a, b) && s.p(a).memory.iter().any(|m| m.act == Deed::Healed && m.by == b));
        in_order(&s);
    }

    /// The hand goes on knowing what it knew, and whoever has it on comes to know a little of it.
    #[test]
    fn a_hand_that_has_nursed() {
        let (mut s, w, _) = both();
        let (id, nurse) = (made(&mut s, w.0, Class::Basic, 0), made(&mut s, w.0, Class::Nandroid, 0));
        s.p_mut(nurse).role = Role::Nurse;
        let x = s.comes_off(nurse, 0, Leave::Own, Seat::ArmL).expect("an arm");
        s.comes_off(id, 0, Leave::Own, Seat::ArmL).expect("an arm");
        s.goes_on(id, 0, Leave::Own, Seat::ArmL, x).map_err(|e| e.1).expect("it fits");
        let k = Role::Nurse.skill();
        let was = s.p(id).skill(k);
        // (the first evening it is only an arm. What it knows it gives away as it becomes theirs, a night at a time)
        s.learns_from_the_hand(id);
        assert!((s.p(id).skill(k) - was).abs() < 1e-4);
        for _ in 0..40 {
            s.clock.t += DAY;
            s.night_of(id);
        }
        let own = droid(&s, id).own[1];
        assert!(own > 0.4 && s.p(id).skill(k) > was + 0.05, "{was} and then {}, and {own} its own", s.p(id).skill(k));
    }

    /// Forty days of it, with nobody looking. Work is taken in and done, whoever is sold is sold, arms change hands; every list says the same thing;
    /// and by then the rich have theirs in better order than the poor.
    #[test]
    fn forty_days_of_it() {
        let (mut s, w, _) = both();
        let start = s.clock.t;
        let kinds = |s: &Society| everyone(s).filter(|q| q.town == w.0).count();
        for ti in s.houses().iter().filter(|h| h.1 && !s.lots[&h.0].staff.is_empty()).map(|h| h.0.0) {
            let mut v = [0; 5];
            s.mortals(ti as usize).for_each(|i| v[s.p(i).class().min(4) as usize] += 1);
            eprintln!("town {ti}: by how well off they are {v:?}, {:.0} put by; in the window {:?}", s.towns[ti as usize].treasury, s.on_offer(s.house_in(ti, true).expect("one of them")).iter().filter_map(|i| droid(&s, *i).price).collect::<Vec<_>>());
        }
        let first = kinds(&s);
        let mut asked: std::collections::BTreeMap<String, usize> = Default::default();
        let mut open: std::collections::BTreeMap<u32, String> = Default::default();
        let mut minds: std::collections::BTreeMap<String, usize> = Default::default();
        let mut gone = std::collections::BTreeMap::<String, usize>::new();
        let alive: Vec<Id> = everyone(&s).map(|q| q.id).collect();
        let works: Vec<Place> = s.houses().into_iter().filter(|h| h.1 && !s.lots[&h.0].staff.is_empty()).map(|h| h.0).collect();
        let (mut week, mut there, mut idle) = (0, vec![0; works.len()], vec![0; works.len()]);
        while s.clock.t < start + 40.0 * DAY {
            let t = s.clock.t + 60.0;
            s.advance(t);
            for (k, l) in works.iter().enumerate() {
                let v = s.at_work(*l);
                there[k] += v.len();
                idle[k] += v.iter().filter(|f| s.works.jobs.iter().all(|j| j.hands != **f)).count();
            }
            if (s.clock.t - start) / DAY >= week as f64 * 5.0 {
                week += 1;
                eprintln!("day {:>2}: {}", (week - 1) * 5, works.iter().enumerate().map(|(k, l)| format!("{:.0} in the till, {} of {} places in the window, {} on the pegs, {} hours at the benches and {} of them with nothing to do", s.till(*l), s.on_offer(*l).len(), s.furniture(*l, |k| k == crate::world::props::p::PLINTH).len(), s.lots[l].stock.iter().filter(|x| x.lump.is_some()).count(), there[k], idle[k])).collect::<Vec<_>>().join("; "));
            }
            for j in &s.works.jobs {
                let k = format!("{:?}", j.ask);
                let k = k.split('(').next().unwrap_or("").to_string() + match j.what { Held::Part(_) => " a part", Held::On(..) => " on somebody", Held::New(..) => " somebody" };
                if open.insert(j.id, k.clone()).is_none() {
                    *asked.entry(k).or_default() += 1;
                }
            }
            for w in s.works.wants.values() {
                if w.since > t - 60.0 {
                    *minds.entry(format!("{:?}", w.aim)).or_default() += 1;
                }
            }
        }
        let since = |what: Change| everyone(&s).flat_map(|q| droid(&s, q.id).past.iter().map(|p| (p.what, p.when))).filter(|p| p.0 == what && p.1 > start).count();
        eprintln!("{} of them have changed hands, {} parts have come off and {} gone on; {} are new", since(Change::Sold), since(Change::Lost), since(Change::Fitted), everyone(&s).filter(|q| q.born > start).count());
        let done = open.keys().filter(|k| s.works.jobs.iter().all(|j| j.id != **k)).count();
        for i in alive.iter().filter(|i| !s.p(**i).alive()) {
            *gone.entry(s.p(*i).cause.clone()).or_default() += 1;
        }
        eprintln!("{first} of them in the first town, and {} now; on the benches: {asked:?}, {done} of them done; on their minds: {minds:?}; gone: {gone:?}", kinds(&s));
        in_order(&s);
        // (nobody is taken to pieces on a bench any more. There is something under the yards for that)
        let down: usize = s.works.mills.iter().map(|m| m.count[super::super::mill::tally::SOMEBODY] as usize).sum();
        eprintln!("{down} of them have gone down through the floor of a yard");
        assert!(asked.len() >= 3 && done > 20 && down > 0, "{asked:?} {done} {down}");
        assert!(minds.len() >= 4, "{minds:?}");
        for (l, makes) in s.houses() {
            if s.lots[&l].staff.is_empty() {
                continue;
            }
            let parts = s.lots[&l].stock.iter().filter(|x| x.lump.is_some()).count();
            eprintln!("{l:?} makes: {makes}, {parts} parts, {} on offer, {} on the shelves, {:.0} in the till", s.on_offer(l).len(), s.on_the_shelves(l).len(), s.till(l));
            assert!(parts > 2);
        }
        let v: Vec<(f32, f32)> = everyone(&s).filter_map(|q| Some((q.house? as f32, q.droid.as_deref().filter(|d| d.owner != 0)?.health()))).collect();
        let mean = |f: &dyn Fn(f32) -> bool| { let w: Vec<f32> = v.iter().filter(|q| f(q.0)).map(|q| q.1).collect(); (w.iter().sum::<f32>() / w.len().max(1) as f32, w.len()) };
        let (rich, poor) = (mean(&|c| c >= 3.0), mean(&|c| c <= 1.0));
        eprintln!("with the rich {rich:?}, with the poor {poor:?}");
        // (two dozen of them, in two towns: that says which way it goes, and not how far)
        assert!(rich.1 + poor.1 > 15 && rich.0 > poor.0 + 0.05);
        // (nobody lies on a bench that nobody has written anything down about)
        for q in everyone(&s) {
            let d = droid(&s, q.id);
            if let Berth::Set(k, _) = d.berth {
                let bench = s.houses().iter().any(|(l, _)| s.furniture(*l, |k| matches!(k, crate::world::props::p::ASSEMBLY_BENCH | crate::world::props::p::CONVEYOR)).iter().any(|b| b.id == k));
                assert!(!bench || s.works.jobs.iter().any(|j| j.has(q.id)), "{} has been forgotten on a bench: {:?}", q.name(), d.past.last());
            }
        }
        assert!(s.works.wants.len() < 400 && s.works.unfelt.len() < 200 && s.works.jobs.len() < 200);
        assert!(everyone(&s).all(|q| q.coins.is_finite() && q.coins > -1.0));
    }
}
