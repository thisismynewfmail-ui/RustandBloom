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
use super::made::{kept_up, strain};
use super::person::{Deed, Id, Kin, Memory, Role, PLAYER};
use super::society::Society;
use super::stage::{Event, Msg, Stage};
use super::talk::Topic;
use super::trade::civic;
use super::works::{daily, hands_of, Bill, Leave, Place, GIVES};
use crate::anim::clip::Act;
use crate::civ::arch::*;
use crate::droid::{book, Berth, Change, Droid, Lump, Past, Seat};
use crate::rng::Rng;
use crate::time::DAY;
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
    fn has_it(&mut self, of: Purse, n: f32) {
        match of { Purse::Of(id) => self.people[id as usize].coins += n, Purse::Till(l) => self.into_the_till(l, n), Purse::Town(t) => self.towns[t as usize].treasury += n }
    }

    // ------------------------------------------------------------- where one would go

    /// Every place in a town that has a bench for it: the works, and whoever does it in the street.
    fn benches_in(&self, town: u16) -> Vec<Place> {
        let Some(t) = self.land.towns.get(town as usize) else { return vec![] };
        (0..t.lots.len() as u16).map(|l| (town, l)).filter(|l| self.lots.get(l).is_some_and(|f| matches!(f.trade, ANDROID_FACTORY | GARAGE | ELECTRONICS | TOOLSHOP | SMITHY | PAWN) && !f.staff.is_empty()) && self.land.stands(*l) && self.bench_of(*l).is_some()).collect()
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
    /// The cheapest there is in a town for such a place on such a body, as good as that at least: at which house, and what it is.
    fn cheapest(&self, town: u16, d: &Droid, at: Seat, least: u8, most: f32) -> Option<(Place, Lump, f32)> {
        let mut best: Option<(f32, Place, Lump, f32)> = None;
        for (l, _) in [true, false].into_iter().filter_map(|m| Some((self.house_in(town, m)?, m))) {
            for x in self.lots[&l].stock.iter().filter_map(|s| s.lump.as_deref()) {
                if x.limb.grade < least.max(1) || !x.limb.seat.goes(at) || at == Seat::Torso && d.gear().legs() != x.limb.model().gear.legs() {
                    continue;
                }
                let price = self.asks_for(l, x);
                if price > most {
                    continue;
                }
                // (one that goes with the rest is worth something to anybody; and so is one that is a left one)
                let v = price * if x.limb.same_make(&d.head) { 0.55 } else if x.limb.class == d.class() { 0.8 } else { 1.0 } * if x.limb.seat == at { 1.0 } else { 1.25 } / (0.4 + 0.2 * x.limb.grade as f32);
                if best.as_ref().is_none_or(|b| v < b.0) {
                    best = Some((v, l, *x, price));
                }
            }
        }
        best.map(|b| (b.1, b.2, b.3))
    }

    /// Where somebody has to go about it, and whom they would have to bring.
    pub(super) fn where_about_parts(&self, id: Id) -> Option<(Place, Id)> {
        if let Some(j) = self.works.jobs.iter().find(|j| j.has(id) && !j.ready()) {
            // (it has been left there, and is waiting its turn)
            return Some((j.lot, 0));
        }
        let w = self.works.wants.get(&id)?;
        let town = self.p(id).town;
        let with = if w.whom != id { w.whom } else { 0 };
        let l = match w.aim {
            Aim::Mend => self.bench_for(w.whom, w.coins),
            Aim::Fill => { let d = self.p(w.whom).droid.as_deref()?; self.cheapest(town, d, w.seat?, 1, self.spare(self.purse(w.whom)).max(1.0)).map(|c| c.0) }
            // (what can stand in a window again goes to the works. They give a little more for it, and one need not look)
            Aim::Sell if self.p(w.whom).droid.as_ref().is_some_and(|d| d.health() > 0.62) => self.house_in(town, true).or_else(|| self.house_in(town, false)),
            Aim::Swap | Aim::Sell | Aim::Hawk => self.house_in(town, false),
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
        if self.works.jobs.iter().any(|j| j.has(id) && !j.ready()) {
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
        let mut out = match w.aim {
            Aim::Mend => self.leaves_it_to_be_mended(w, l),
            Aim::Fill => self.has_one_put_on(w, l),
            Aim::Swap => self.has_a_worse_one_put_on(id, w, l),
            Aim::Sell => self.is_rid_of_them(id, w, l),
            Aim::Buy => self.has_one_of_them(id, l),
            Aim::Hawk => self.sells_what_is_in_the_bag(id, l),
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
        out
    }
    fn leaves_it_to_be_mended(&mut self, w: Want, l: Place) -> Option<Dealt> {
        let bench = self.bench_of(l)?;
        let at = w.seat?;
        let d = self.p(w.whom).droid.as_deref()?;
        let x = *d.limb(at).filter(|l| l.grade < 5)?;
        let of = self.purse(w.whom);
        // as good as it was meant to be, or as good as can be done here, or as good as there is money for
        let want = (kept_up(self.p(w.whom).class() as f32).round() as u8).clamp(x.grade + 1, 5).min(bench.best);
        let k = if bench.rough { ROUGH } else { 1.0 };
        let spare = self.spare(of);
        let (to, coins, hours) = (x.grade + 1..=want).rev().map(|to| { let (c, h) = x.mending(to); (to, (c * k).max(1.0), h) }).find(|q| q.1 <= spare)?;
        self.pays(of, l, coins);
        self.take_in(l, self.on_whose_account(w.whom), Held::On(w.whom, at), Ask::Mend(to), Bill { coins, hours });
        Some(Dealt { what: format!("a {} put right", at.kind()), bill: coins, ..Dealt::default() })
    }
    /// Who is told when it is done: whoever has the papers, or they themselves.
    fn on_whose_account(&self, id: Id) -> Id {
        self.p(id).droid.as_ref().map_or(id, |d| if d.owner > PLAYER { d.owner } else { id })
    }
    fn has_one_put_on(&mut self, w: Want, l: Place) -> Option<Dealt> {
        let at = w.seat?;
        let of = self.purse(w.whom);
        let spare = self.spare(of);
        let d = self.p(w.whom).droid.as_deref()?;
        let (there, x, price) = self.cheapest(self.p(w.whom).town, d, at, 1, spare)?;
        if there != l || self.lots.get(&l).is_none() {
            return None;
        }
        let own = hands_of(self.p(w.whom), Some(at)) > 0 && at != Seat::Torso;
        let fitter = self.bench_of(l).is_some();
        if !fitter && !own && w.whom == self.on_whose_account(w.whom) {
            // (nobody to do it, and no hand to do it with)
            return None;
        }
        self.pays(of, l, price);
        self.out_of_stock(l, &x);
        let what = format!("a {}", x.limb.plain());
        if fitter {
            self.take_in(l, self.on_whose_account(w.whom), Held::On(w.whom, at), Ask::Fit(x), Bill { coins: price, hours: 0.6 });
        } else {
            // there and then, against the wall, by whoever has a hand free
            let by = if own { w.whom } else { self.on_whose_account(w.whom) };
            let how = if by == w.whom { Leave::Own } else { Leave::Papers };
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
        let (there, x, price) = self.cheapest(self.p(w.whom).town, d, at, 1, gets * 0.6)?;
        if there != l || x.limb.worth() > good.limb.worth() * 0.6 || self.till(l) < gets {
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
    fn is_rid_of_them(&mut self, id: Id, w: Want, l: Place) -> Option<Dealt> {
        let q = self.p(w.whom);
        let d = q.droid.as_deref().filter(|d| q.alive() && d.owner == id)?;
        let name = q.given.clone();
        let what = format!("something for {name}");
        if self.arch(l) != ANDROID_FACTORY {
            let n = self.sent_to_the_yard(w.whom, id, l);
            return Some(Dealt { what, bill: -n, ..Dealt::default() });
        }
        let gets: f32 = d.all().map(|(_, x)| self.gives_for(l, &Lump::from(*x))).sum::<f32>() * 1.1;
        let ask = (d.worth() * 1.08).round();
        if self.till(l) < gets {
            return None;
        }
        let n = self.from_the_till(l, gets);
        self.people[id as usize].coins += n;
        let now = self.clock.t;
        let q = &mut self.people[w.whom as usize];
        let t = q.tie_mut(id, now);
        (t.like, t.trust) = ((t.like - 0.25).max(-1.0), (t.trust - 0.4).max(-1.0));
        q.remember(Memory { when: now, act: Deed::Parted, by: id, to: w.whom, place: l.0, feel: -0.5, sure: 1.0, from: 0, note: String::new() });
        if let Some(d) = q.droid.as_deref_mut() {
            d.remember(Past { when: now, what: Change::Sold, seat: None, limb: None, by: id });
            d.dread = (d.dread + 0.12).min(1.0);
        }
        self.into_the_window(l, w.whom, ask);
        Some(Dealt { what, bill: -n, ..Dealt::default() })
    }
    /// Somebody stands before those who stand there, and goes home with one of them; or before the shelves.
    fn has_one_of_them(&mut self, id: Id, l: Place) -> Option<Dealt> {
        let spare = self.spare(Purse::Of(id));
        let ph = self.p(id).nature();
        let lonely = 1.0 - self.p(id).need.company;
        let v: Vec<(Id, f32)> = if self.arch(l) == ANDROID_FACTORY { self.on_offer(l).into_iter().filter_map(|i| Some((i, self.p(i).droid.as_ref()?.price?))).collect() } else { self.on_the_shelves(l).into_iter().filter_map(|i| Some((i, self.head_price(l, i)?))).collect() };
        let taste = |i: Id, price: f32| {
            let q = self.p(i);
            let d = q.droid.as_deref().expect("somebody who was made");
            let own = crate::rng::hash01(self.seed ^ id as u64, &[d.class() as i64, d.head.model as i64, 0xF2]);
            let warm = q.nature().temper.agree * lonely * 0.5 + if d.torso.is_none() { 0.25 * lonely * d.on as u8 as f32 } else { 0.0 };
            0.5 * own + 0.5 * d.health() + warm - 0.55 * (price / spare.max(1.0)) + 0.1 * ph.temper.empathy
        };
        let (who, price) = v.into_iter().filter(|q| q.1 <= spare).map(|(i, p)| (taste(i, p), i, p)).max_by(|a, b| a.0.total_cmp(&b.0)).map(|q| (q.1, q.2))?;
        let live = self.live.contains(&who);
        let whole = self.p(who).droid.as_ref().is_some_and(|d| d.go() != crate::droid::Go::Not);
        if !self.bought(who, id, l, price) {
            return None;
        }
        let name = self.p(who).given.clone();
        let home = self.p(id).home.map(|h| (h.town, h.lot));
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
            // home, under somebody's arm, and onto the table
            let at = home.map_or(self.p(id).at, |h| self.on_the_table(h, id));
            self.put_android(who, Berth::Free, at);
        }
        Some(Dealt { what: name, bill: price, with: if whole { who } else { 0 }, ..Dealt::default() })
    }
    /// Somewhere in the house where one would put somebody who is only a head: where they sit, or by the bed.
    fn on_the_table(&self, l: Place, who: Id) -> [f32; 3] {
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
        let Some(d) = q.droid.as_deref() else { return };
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
            let t = o.nature().temper;
            (o.tie(id).map_or(0.0, |t| t.like), 0.5 * t.agree + 0.5 * t.empathy, o.has_tag("greedy") as u8 as f32 + 0.5 * o.has_tag("sly") as u8 as f32)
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
            let done = (0.42 - health).max(0.0) * 0.10 + (-like - 0.3).max(0.0) * 0.02 + if self.p(owner).coins < 6.0 { 0.012 } else { 0.0 };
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
        // ---- something is missing
        if let Some(s) = lack {
            let d = self.p(id).droid.as_deref().expect("it was made");
            let any = self.cheapest(self.p(id).town, d, s, 1, f32::MAX);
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
        // ---- or it has seen better days
        let Some((_, s, l)) = worst else { return };
        let least = if free { 2.6 } else { kept_up(means) };
        if l.grade as f32 + 0.5 > least && !l.broken() {
            return;
        }
        let to = l.grade + 1;
        let cost = l.mending(to).0;
        let past_it = l.broken() && s != Seat::Head && cost > spare;
        if past_it {
            // cheaper to have another
            let d = self.p(id).droid.as_deref().expect("it was made");
            if let Some((_, _, price)) = self.cheapest(self.p(id).town, d, s, 1, spare) {
                want(self, goer, Aim::Fill, Some(s), 0.85, price);
            }
            return;
        }
        if self.benches_in(self.p(id).town).is_empty() {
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
            self.fit_out(l);
            if makes { self.window_at_night(l) } else { self.yard_at_night(l) }
        }
        let tin: Vec<Id> = self.towns[ti].folk.iter().copied().filter(|i| self.p(*i).made()).collect();
        if tin.is_empty() && !book::MAKERS.contains(&self.land.towns[ti].culture) {
            return;
        }
        let mut r = daily(self, 0x0712, town as i64);
        self.with_a_spanner(town, &tin, &mut r);
        self.would_like_one(town, &mut r);
        // whoever was being carried home has been carried home, and is on the table
        for id in tin {
            let q = self.p(id);
            let Some(w) = q.droid.as_ref().filter(|d| d.owner > PLAYER).and_then(|d| d.berth.bearer().filter(|w| *w == d.owner)) else { continue };
            if self.live.contains(&id) || self.live.contains(&w) {
                continue;
            }
            if let Some(h) = self.p(w).home.map(|h| (h.town, h.lot)) {
                let at = self.on_the_table(h, w);
                self.put_android(id, Berth::Free, at);
            }
        }
        // and what nobody means any more, or who is not there to mean it
        let now = self.clock.t;
        let stale: Vec<Id> = self.works.wants.iter().filter(|(who, w)| self.p(**who).town == town && (now - w.since > 40.0 * DAY || !self.p(**who).alive() || w.whom != 0 && w.aim != Aim::Buy && !self.p(w.whom).alive())).map(|q| *q.0).collect();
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
            self.missed(owner, whom, &x.limb);
            self.guilt.push(super::post::Guilt { who: id, to: owner, when: self.clock.t, act: Deed::Stole, what: format!("it was I who had the {} off {}, while there was nobody in", s.name(), self.p(whom).given) });
            let k = self.guilt.len().saturating_sub(240);
            self.guilt.drain(..k);
        } else {
            self.wrong(Deed::Stole, id, owner, -0.45, at, &seen);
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
        for _ in 0..3 {
            let i = folk[r.below(folk.len())];
            let q = self.p(i);
            if !q.adult(&clock) || q.home.is_none() || q.role == Role::Stock || self.live.contains(&i) || self.is_away(i) || self.works.wants.contains_key(&i) || self.trek_of(i).is_some() {
                continue;
            }
            let has = self.androids_of(i).len();
            let spare = self.spare(Purse::Of(i));
            let alone = q.partner == 0 && (q.need.company < 0.35 || q.mood.grief > 0.3 || q.has_tag("loner"));
            let odds = if has == 0 && q.class() >= 3 { 0.30 } else if has == 1 && q.class() >= 4 { 0.10 } else if has == 0 && alone && spare > 5.0 { 0.35 } else { 0.0 };
            if !r.chance(odds) {
                continue;
            }
            let (coins, now) = (spare, self.clock.t);
            self.works.wants.insert(i, Want { aim: Aim::Buy, whom: 0, seat: None, much: 0.75, coins, since: now, tried: 0 });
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
        // (the books go by where they are)
        self.soc.p_mut(a.id).at = a.pos.into();
        if self.soc.works.jobs.iter().any(|j| j.has(a.id) && !j.ready()) {
            // it has been left already, and one waits
            a.act = Act::LookAround;
            return false;
        }
        let Some(b) = self.soc.about_a_part(a.id, Some(l)) else {
            a.act = if a.rng.chance(0.5) { Act::Shrug } else { Act::ShakeHead };
            return false;
        };
        let keeper = self.shade(b.keeper).copied().filter(|s| b.keeper != 0 && (s.pos - a.pos).length() < 6.0);
        if let Some(s) = keeper {
            a.yaw = yaw_of(s.pos - a.pos);
        }
        self.utter(a, b.keeper, &Topic::Order(b.what.clone()));
        if keeper.is_some() {
            self.mail.push((b.keeper, Msg::Say { from: a.id, topic: Topic::Price(b.what.clone(), b.bill.abs()), secs: 2.4 }));
        }
        if b.bill != 0.0 {
            self.events.push(Event::Sound { name: "coin", at: a.pos + Vec3::Y, loud: 0.4 });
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
        if a.t < if on { 3.2 } else { 6.0 } {
            return false;
        }
        (a.act, a.tgt) = (Act::None, None);
        self.soc.works.wants.remove(&a.id);
        let Some(s) = self.soc.best_of(whom) else { return true };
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
        let how = if on { Leave::Force } else { Leave::Dark };
        let seen: Vec<Id> = self.onlookers(&[a.id, whom]).into_iter().filter(|w| *w != a.id && *w != whom).collect();
        let Some(x) = self.soc.comes_off(whom, a.id, how, s) else { return true };
        self.refit(whom);
        self.events.push(Event::Sound { name: "servo", at: pos + Vec3::Y * 1.2, loud: 0.5 });
        self.events.push(Event::Spark { at: pos + Vec3::Y * 1.2 });
        if seen.is_empty() { self.soc.missed(owner, whom, &x.limb) } else { self.soc.wrong(Deed::Stole, a.id, owner, -0.45, pos.into(), &seen); }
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
