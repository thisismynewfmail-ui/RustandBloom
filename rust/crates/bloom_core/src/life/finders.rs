//! What other people do with a head that lies there.
//!
//! It has eyes, and it can say please. Most people walk past; that is what makes the others remarkable. Somebody stops for a word.
//! Somebody picks it up and takes it home, because it was raining. Somebody knows whose it is; somebody else knows where they give
//! money for such things, and ask nothing. Somebody has a lamp on the corner with nobody in it. And somebody has had a bad day.
//! (Nobody does that who is not grown: whoever is small squats down, and asks what it is called.)
//!
//! And then there are those who were made themselves. They do not kick it, nor sell it, and they do not look away: that could be
//! them, and they know it. What they can do about it is not much, for nobody can be theirs; but they can carry one home, to where
//! they are kept, and somebody finds it on the kitchen table in the morning (`fellow_feeling`).
//!
//! What it is to be is weighed in one place (`designs_on`), by who they are, what they are short of and whose it is, and it is the
//! same whether anybody is looking or not. In sight they go there, bend down, and carry it (`bears`), and somebody else may be
//! quicker. Out of sight it is done at midnight, for the day that has gone (`heads_by_night`).

use super::berth::Bear;
use super::estate::Place;
use super::live::*;
use super::person::*;
use super::society::Society;
use super::space;
use super::stage::*;
use super::talk::Topic;
use crate::anim::clip::Act;
use crate::civ::arch::{PAWN, RECYCLER};
use crate::droid::{book, Berth, Change, Past};
use crate::rng::{hash, Rng};
use crate::time::DAY;
use crate::world::berths::{self, Trade};
use crate::world::chunk::Reader;
use crate::world::props::{self, p};
use glam::{Quat, Vec3};
use std::sync::Arc;

// ---------------------------------------------------------------------------------------- with nobody looking

impl Society {
    /// What becomes, between one midnight and the next, of those who can be picked up by anybody. The same things that happen to them
    /// while somebody is looking, and as often.
    pub(super) fn heads_by_night(&mut self, ti: usize) {
        let day = (self.clock.t / DAY).floor() as i64;
        let v: Vec<Id> = self.towns[ti].folk.iter().copied().filter(|i| self.p(*i).prone() && !self.live.contains(i)).collect();
        for id in v {
            let mut r = Rng::new(hash(self.seed, &[id as i64, day, 0x4EAD]));
            let Some(d) = self.p(id).droid.as_ref() else { continue };
            match d.berth {
                // whoever has one under their arm does not go to bed with it
                Berth::Held(w) | Berth::Bagged(w) if w > PLAYER && !self.live.contains(&w) => {
                    if r.chance(0.8) {
                        let b = self.designs_on(w, id, true, &mut r);
                        self.brings(w, id, b, &mut r);
                    }
                }
                Berth::Free if d.price.is_none() => {
                    let at = self.p(id).at;
                    let indoors = self.land.lot_at(at[0].floor() as i32, at[2].floor() as i32);
                    let home = self.p(id).home.map(|h| (h.town, h.lot));
                    // (it may be a long way from where anybody knows it. It is who lives there that finds it)
                    let Some(here) = self.land.town_at(at[0].floor() as i32, at[2].floor() as i32).map(|t| t.place as usize) else {
                        // (nobody lives out there. Somebody has to have heard of it, and go and look: `beheld`)
                        self.looked_for(id, &mut r);
                        continue;
                    };
                    if indoors.is_some() && indoors == home {
                        continue;
                    }
                    // it lies in the street, and can be heard; or on somebody's floor, and cannot be overlooked
                    let mute = self.p(id).perch.as_ref().map_or(0.0, |k| k.mute);
                    let loud = if indoors.is_some() { 0.9 } else if self.p(id).wakeful() { 0.42 * (1.0 - mute) + 0.10 } else { 0.08 };
                    if r.chance(loud) {
                        let found = match indoors { Some(l) => self.somebody_of(l, &mut r), None => self.passer_by(here, id, &mut r) };
                        let Some(w) = found else { continue };
                        let b = self.designs_on(w, id, true, &mut r);
                        self.brings(w, id, b, &mut r);
                    }
                }
                // (whoever is part of one is where she belongs)
                Berth::Rig(..) if d.into.is_some() => {}
                // somebody has left it on somebody's cart
                Berth::Rig(v, _) => {
                    let Some(w) = self.fleet.get(v).map(|v| v.owner).filter(|w| *w > PLAYER && !self.live.contains(w) && self.p(*w).alive() && !self.p(*w).made() && self.p(*w).town as usize == ti) else { continue };
                    if d.owner != w && r.chance(0.6) {
                        let b = self.designs_on(w, id, true, &mut r);
                        self.brings(w, id, b, &mut r);
                    }
                }
                Berth::Set(..) => {
                    // somebody has a screwdriver, and somebody else to sell to
                    let street = self.trade_there(id).is_some_and(|t| matches!(t, Trade::Light | Trade::Signal | Trade::Answer | Trade::Fortune));
                    if street && r.chance(0.0035) {
                        let Some(w) = self.thief(ti, &mut r) else { continue };
                        self.brings_off(w, id, &mut r);
                    }
                }
                _ => {}
            }
        }
    }
    /// Somebody who came past: grown, on their feet, and not one of those who belong to anybody.
    fn passer_by(&self, ti: usize, id: Id, r: &mut Rng) -> Option<Id> {
        let v: Vec<Id> = self.mortals(ti).filter(|i| *i > PLAYER && !self.live.contains(i) && { let q = self.p(*i); q.adult(&self.clock) && q.role != Role::Stock && q.body.conscious() && q.body.gait() > 0.5 && !self.is_away(*i) }).collect();
        // whoever it belongs to hears of it, sooner or later
        let owner = self.p(id).droid.as_ref().map_or(0, |d| d.owner);
        if v.contains(&owner) && r.chance(0.6) {
            return Some(owner);
        }
        // and there are those who are about when nobody else is, because nobody has told them to stop
        let made: Vec<Id> = self.towns[ti].folk.iter().copied().filter(|i| *i != id && *i > PLAYER && !self.live.contains(i) && self.steps_out(*i)).collect();
        if !made.is_empty() && r.chance((2.0 * made.len() as f32 / (2.0 * made.len() as f32 + v.len() as f32)).min(0.4)) {
            return Some(*r.pick(&made));
        }
        (!v.is_empty()).then(|| *r.pick(&v))
    }
    /// Whoever lives in that house, or works there, and is grown.
    fn somebody_of(&self, l: Place, r: &mut Rng) -> Option<Id> {
        let at = |w: Option<Post>| w.is_some_and(|w| (w.town, w.lot) == l);
        let v: Vec<Id> = self.mortals(l.0 as usize).filter(|i| *i > PLAYER && !self.live.contains(i) && { let q = self.p(*i); (at(q.home) || at(q.post)) && q.adult(&self.clock) && q.role != Role::Stock }).collect();
        (!v.is_empty()).then(|| *r.pick(&v))
    }
    /// One of those who were made, awake, on their own feet, and with a hand to do anything with.
    fn steps_out(&self, i: Id) -> bool {
        let q = self.p(i);
        // (whoever works in a scrap works does not come up)
        q.alive() && q.wakeful() && !q.put() && q.droid.as_ref().is_some_and(|d| d.able().hands > 0 && d.price.is_none()) && self.works_there(i).is_none()
    }
    fn thief(&self, ti: usize, r: &mut Rng) -> Option<Id> {
        let v: Vec<Id> = self.mortals(ti).filter(|i| *i > PLAYER && !self.live.contains(i) && { let q = self.p(*i); q.adult(&self.clock) && q.role != Role::Stock && !q.role.law() && q.coins < 40.0 && (q.has_tag("sly") || q.has_tag("greedy") || q.nature().temper.agree < -0.5) }).collect();
        (!v.is_empty()).then(|| *r.pick(&v))
    }

    /// What somebody would do about a head that lies there and speaks: by who they are, what they are short of, and whose it is.
    /// `sure`: they have stopped for it, and will do something.
    pub(super) fn designs_on(&self, who: Id, id: Id, sure: bool, r: &mut Rng) -> Option<Bear> {
        let q = self.p(who);
        let d = self.p(id).droid.as_ref()?;
        let ph = q.nature();
        let t = &ph.temper;
        let grown = q.adult(&self.clock);
        if d.owner == who {
            // (it stands on the kitchen table, where it lives. Nobody carries it round to the front door for that; one has a word with it, or one has not)
            let at = self.whereabouts(id);
            let there = self.land.lot_at(at[0].floor() as i32, at[2].floor() as i32);
            if d.berth.bearer().is_none() && there.is_some() && there == q.home.map(|h| (h.town, h.lot)) {
                let warm = super::clockwork::regard(self, who, Some(id)).0;
                return (sure || r.chance((0.10 + 0.35 * warm + 0.5 * (0.6 - q.need.company)).clamp(0.02, 0.7))).then_some(Bear::Word);
            }
            return Some(Bear::Home);
        }
        if q.made() {
            return self.fellow_feeling(who, id, sure, r);
        }
        if !grown {
            // (whoever is small stops, and squats down, and asks what it is called)
            return r.chance(0.5).then_some(Bear::Word);
        }
        let like = q.tie(id).map_or(0.0, |t| t.like);
        let has = |w: &str| q.has_tag(w) as u8 as f32;
        let awake = self.p(id).wakeful();
        let (warm, uneasy) = super::clockwork::regard(self, who, Some(id));
        let (soft, hard) = (0.53 + 0.68 * warm, 0.43 * t.aggro - 0.19 - 0.34 * warm - 0.35 * like + 0.7 * q.mood.anger + 0.5 * q.body.drunk + 0.3 * has("hot-tempered"));
        let poor = (1.0 - q.coins / 45.0).clamp(0.0, 1.0);
        let grasping = 0.35 * has("greedy") + 0.3 * has("sly") + 0.15 * has("thrifty") - 0.4 * has("honest");
        let theirs = self.is_somebodys(id, q.town);
        let sells = self.where_they_buy(q.town);
        // (a cube with somebody in it goes into no lamp, on no heap of heads, and hurts whoever kicks it)
        let only_head = d.torso.is_none() && d.pressed.is_none();
        // (it is worse to go past when it is raining into its eyes. And where nobody builds such things a head that says good evening
        // is not somebody who has had bad luck: it is a head that says good evening)
        let (wet, odd) = (self.wet_through(id), !book::MAKERS.contains(&q.culture));
        let w = [
            (Bear::Word, (0.55 + 0.5 * t.extra.max(0.0) + 0.4 * soft.max(0.0)) * (1.05 - uneasy).max(0.3)),
            (Bear::Home, if awake { (0.10 + 0.75 * soft + 0.35 * wet) * if theirs { 0.4 } else { 1.0 } } else { 0.05 + 0.2 * soft }.max(0.0)),
            (Bear::Return(d.owner), if theirs { 0.25 + 0.4 * t.consc.max(0.0) + 0.3 * has("honest") } else { 0.0 }),
            (Bear::Into(0, 0), if only_head && awake && !odd { 0.22 + 0.2 * t.consc.max(0.0) + 0.5 * matches!(q.role, Role::Caretaker | Role::Labourer | Role::Mechanic) as u8 as f32 } else { 0.0 }),
            (Bear::Sell(sells.unwrap_or_default()), if sells.is_some() { (0.08 + 0.55 * poor + 0.8 * grasping - 0.45 * soft).max(0.0) * if theirs { 0.6 } else { 1.0 } } else { 0.0 }),
            (Bear::Aside, 0.12 + 0.2 * has("tidy") + 0.35 * (q.role == Role::Caretaker) as u8 as f32),
            // (where there is a heap already, one more is hardly anything)
            (Bear::Heap(0), if only_head && self.land.towns[q.town as usize].kit.iter().any(|k| k.0 == p::HEAD_HEAP) { (0.10 + 0.5 * hard + 0.2 * (q.role == Role::Labourer) as u8 as f32 - 0.3 * soft).max(0.0) } else { 0.0 }),
            (Bear::Kick, if only_head { (0.45 * (hard + 0.6 * uneasy * t.neuro - 0.55)).max(0.0) } else { 0.0 }),
        ];
        let k: Vec<f32> = w.iter().map(|x| x.1).collect();
        let all: f32 = k.iter().sum();
        // (most people go past. It is what makes the others remarkable)
        if !sure && !r.chance((0.10 * all).min(0.32)) {
            return None;
        }
        Some(w[r.weighted(&k)].0)
    }
    /// The same for somebody who was made, and has it all before them. Papers are papers, to whoever goes by them: what belongs to
    /// somebody is brought back to them. What belongs to nobody they cannot leave there; and there is not one of them who would
    /// put a boot to it, or ask what it would fetch.
    fn fellow_feeling(&self, who: Id, id: Id, sure: bool, r: &mut Rng) -> Option<Bear> {
        let (q, d) = (self.p(who), self.p(id).droid.as_ref()?);
        let me = q.droid.as_ref()?;
        if me.able().hands == 0 {
            return Some(Bear::Word).filter(|_| sure || r.chance(0.4));
        }
        let ph = q.nature();
        let t = &ph.temper;
        let like = q.tie(id).map_or(0.0, |t| t.like);
        let (awake, only_head) = (self.p(id).wakeful(), d.torso.is_none() && d.pressed.is_none());
        let theirs = self.is_somebodys(id, q.town);
        // (whoever is held to the letter of it goes by whose it is; whoever is not, by what it is like down there)
        let law = me.govern.clamp(0.0, 1.0);
        let soft = (0.35 + 0.55 * t.empathy + 0.25 * t.agree + 0.4 * me.dread + 0.6 * like).max(0.0);
        let w = [
            (Bear::Word, 0.9 + 0.5 * t.extra.max(0.0)),
            (Bear::Home, if awake { 0.25 + 0.9 * soft + 0.3 * self.wet_through(id) } else { 0.15 + 0.4 * soft } * if theirs { 0.6 - 0.45 * law } else { 1.0 }),
            (Bear::Return(d.owner), if theirs { 0.35 + 0.5 * t.consc.max(0.0) + 0.8 * law } else { 0.0 }),
            (Bear::Into(0, 0), if only_head && awake { 0.12 + 0.35 * t.consc.max(0.0) } else { 0.0 }),
            (Bear::Aside, 0.25 + 0.2 * t.consc.max(0.0)),
        ];
        let k: Vec<f32> = w.iter().map(|x| x.1).collect();
        // (work is work, and pulls: but this is harder to go past than most things are)
        let odds = 0.42 + 0.22 * soft.min(1.0) - 0.22 * law * (q.doing == Doing::Working) as u8 as f32;
        if !sure && !r.chance(odds) {
            return None;
        }
        Some(w[r.weighted(&k)].0)
    }
    /// How much of what is coming down comes down on it: 0 dry, or under a roof .. 1 pouring.
    fn wet_through(&self, id: Id) -> f32 {
        let at = self.p(id).at;
        if self.land.lot_at(at[0].floor() as i32, at[2].floor() as i32).is_some() { 0.0 } else { self.rain.clamp(0.0, 1.0) }
    }
    /// Has anybody in that town the papers for it: a person, or a house there?
    fn is_somebodys(&self, id: Id, town: u16) -> bool {
        self.p(id).droid.as_ref().is_some_and(|d| if d.owner != 0 { self.p(d.owner).alive() && self.p(d.owner).town == town } else { d.firm.is_some_and(|l| l.0 == town && self.land.stands(l)) })
    }
    /// Where they give money for a head in that town, and ask nothing: the yard, or whoever lends on things.
    pub(super) fn where_they_buy(&self, town: u16) -> Option<Place> {
        let t = self.land.towns.get(town as usize)?;
        let find = |a: u16| t.lots.iter().enumerate().map(|(i, _)| (town, i as u16)).find(|l| self.arch(*l) == a && self.land.stands(*l) && self.lots.get(l).is_some_and(|f| f.owner != 0));
        find(RECYCLER).or_else(|| find(PAWN))
    }

    /// And does it, with nobody looking.
    pub(super) fn brings(&mut self, who: Id, id: Id, what: Option<Bear>, r: &mut Rng) {
        let now = self.clock.t;
        let held = self.p(id).droid.as_ref().is_some_and(|d| d.berth.bearer() == Some(who));
        self.p_mut(id).tie_mut(who, now).known += 0.05;
        {
            let k = self.p_mut(id).perch_mut();
            (k.quiet, k.mute) = (0.0, (k.mute - 0.1).max(0.0));
        }
        match what {
            Some(Bear::Home) => self.takes_home(who, id, r),
            Some(Bear::Return(o)) => {
                let boss = self.holder(id);
                if boss != 0 && boss != who && self.p(boss).alive() {
                    let town = self.p(boss).town;
                    self.deed(Deed::Kind, who, boss, town, None, String::new());
                }
                // (it may be a house that has the papers, and nobody in particular)
                match self.p(id).droid.as_ref().and_then(|d| d.firm).filter(|_| o == 0) {
                    Some(l) => { self.kept_at(id, l); self.stands_in(who, id, l, r) }
                    None => self.takes_home(o, id, r),
                }
            }
            Some(Bear::Sell(l)) => self.sells_it(who, id, l, r),
            Some(Bear::Into(..)) => {
                let town = self.p(who).town;
                match self.empty_place(town, r) { Some(q) => self.puts_into(who, id, &q), None => self.takes_home(who, id, r) }
            }
            Some(Bear::Heap(_)) => {
                let town = self.p(who).town;
                let v = self.places_outside(town);
                let free: Vec<&berths::Place> = v.iter().filter(|q| q.kind == p::HEAD_HEAP && self.whoever_is_in(q.prop).iter().all(|o| o.0 != q.place)).collect();
                self.deed(Deed::Hit, who, id, town, None, String::new());
                self.p_mut(id).tie_mut(who, now).like -= 0.3;
                match free.first() {
                    Some(q) => { let q = **q; self.puts_into(who, id, &q) }
                    None => { let at = v.iter().find(|q| q.kind == p::HEAD_HEAP).map_or(self.whereabouts(id), |q| q.at); self.put_android(id, Berth::Free, at) }
                }
            }
            Some(Bear::Kick) => {
                let (town, at) = (self.p(id).town, self.p(id).at);
                self.p_mut(id).hurt(super::med::Part::Head, super::item::How::Blunt, 9.0, 0.0, r);
                self.deed(Deed::Hit, who, id, town, None, String::new());
                let a = r.range(0.0, std::f32::consts::TAU);
                let to = self.land.street_by((at[0] + a.cos() * 7.0) as i32, (at[2] + a.sin() * 7.0) as i32).unwrap_or(at);
                self.put_android(id, Berth::Free, to);
                self.p_mut(id).perch_mut().turn = tipped(r).to_array();
                if self.p(id).droid.as_ref().is_some_and(|d| d.head.broken()) {
                    self.die(id, "a kick", who);
                }
            }
            Some(Bear::Aside) | None if held => {
                let at = self.whereabouts(who);
                self.put_android(id, Berth::Free, at);
            }
            _ => { self.meet(id, who, 0.2); }
        }
    }
    /// It stands on a table in somebody's house now, or in whatever they had with a place for it; and it is theirs, if it was
    /// nobody's.
    pub(super) fn takes_home(&mut self, who: Id, id: Id, r: &mut Rng) {
        let Some(h) = self.p(who).home.map(|h| (h.town, h.lot)) else {
            let at = self.whereabouts(who);
            self.put_android(id, Berth::Free, at);
            return;
        };
        if self.p(id).droid.as_ref().is_some_and(|d| d.owner != who) {
            self.deed(Deed::Kind, who, id, h.0, None, String::new());
        }
        self.found_a_home(who, id, h);
        self.stands_in(who, id, h, r);
        self.meet(id, who, 1.0);
        let now = self.clock.t;
        let t = self.p_mut(id).tie_mut(who, now);
        (t.like, t.trust) = ((t.like + 0.2).min(1.0), (t.trust + 0.18).min(1.0));
    }
    /// Somewhere in that house, by somebody's hand.
    pub(super) fn stands_in(&mut self, by: Id, id: Id, l: Place, r: &mut Rng) {
        let (at, berth, kind) = self.somewhere_in(id, l, r);
        let now = self.clock.t;
        // (whoever puts it down does not always think of what it will have before its eyes)
        self.p_mut(id).yaw = r.range(-std::f32::consts::PI, std::f32::consts::PI);
        self.put_android(id, berth, at);
        let k = self.p_mut(id).perch_mut();
        (k.by, k.since, k.kind, k.turn) = (by, now, kind, [0.0; 4]);
    }
    /// The papers, if nobody has any; and among whom it lives.
    pub(super) fn found_a_home(&mut self, who: Id, id: Id, l: Place) {
        let whose = self.p(id).droid.as_ref().map_or(0, |d| d.owner);
        let gone = whose != 0 && (!self.p(whose).alive() || self.p(whose).town != l.0);
        let house = self.p(who).class();
        self.kept_at(id, l);
        if whose == 0 || gone {
            // (whoever was made has nobody: it is with whoever has them, or it is as free as they are)
            let (boss, firm) = self.p(who).droid.as_ref().map_or((who, None), |q| (q.owner, q.firm));
            if let Some(d) = self.p_mut(id).droid.as_deref_mut() {
                (d.owner, d.firm, d.price) = (boss, firm, None);
            }
            let now = self.clock.t;
            let p = self.p_mut(id);
            p.house = Some(house);
            if boss != 0 {
                p.tie_mut(boss, now).kin = Kin::Boss;
            }
        }
    }
    /// A place for a head in a house: a thing made for one, if there is one with nobody in it; the top of a table; a corner.
    fn somewhere_in(&mut self, id: Id, l: Place, r: &mut Rng) -> ([f32; 3], Berth, Option<u16>) {
        let v = self.places_in(l);
        // (a head on a trunk goes into nothing that was made for a head)
        let bust = self.p(id).droid.as_ref().is_some_and(|d| d.torso.is_some());
        let size = self.how_large(id);
        let free: Vec<&berths::Place> = v.iter().filter(|q| !bust && berths::takes(q.kind, size) && self.whoever_is_in(q.prop).iter().all(|o| o.0 != q.place)).collect();
        if !free.is_empty() && r.chance(0.7) {
            let q = *r.pick(&free);
            return (q.at, Berth::Set(q.prop, q.place), Some(q.kind));
        }
        let s = self.land.raise(l.0, l.1);
        let tops: Vec<[f32; 3]> = s.plan.c.props.iter().filter(|q| q.pos[1] < 3.5).filter_map(|q| { let (h, _) = props::top(q.kind, q.culture, q.tier)?; let (x, z) = s.stand.point(q.pos[0], q.pos[2]); (0.35..1.4).contains(&h).then_some([x, q.pos[1] + s.stand.y as f32 + h, z]) }).take(24).collect();
        if !tops.is_empty() {
            return (*r.pick(&tops), Berth::Free, None);
        }
        let spots = &self.land.towns[l.0 as usize].lots[l.1 as usize].spots;
        let at = if spots.is_empty() { self.entry(l) } else { spots[r.below(spots.len())].at };
        (at, Berth::Free, None)
    }
    /// Every place for a head there is in a house. It has to be drawn for that, and is then remembered.
    pub(super) fn places_in(&mut self, l: Place) -> Arc<Vec<berths::Place>> {
        if let Some(v) = self.heads.places.get(&l) {
            return v.clone();
        }
        let v = Arc::new(berths::in_house(&self.land.raise(l.0, l.1), l.1));
        if self.heads.places.len() > 160 {
            self.heads.places.clear();
        }
        self.heads.places.insert(l, v.clone());
        v
    }
    /// And along the streets.
    pub(super) fn places_outside(&mut self, town: u16) -> Arc<Vec<berths::Place>> {
        if let Some(v) = self.heads.streets.get(&town) {
            return v.clone();
        }
        let v = Arc::new(self.land.towns.get(town as usize).map(|t| berths::in_street(t)).unwrap_or_default());
        self.heads.streets.insert(town, v.clone());
        v
    }
    /// A lamp or a signal in the streets of a town with nobody in it.
    fn empty_place(&mut self, town: u16, r: &mut Rng) -> Option<berths::Place> {
        let v = self.places_outside(town);
        let free: Vec<&berths::Place> = v.iter().filter(|q| q.kind != p::HEAD_HEAP && self.whoever_is_in(q.prop).is_empty()).collect();
        (!free.is_empty()).then(|| **r.pick(&free))
    }
    fn puts_into(&mut self, who: Id, id: Id, q: &berths::Place) {
        let now = self.clock.t;
        if self.p(id).droid.as_ref().is_some_and(|d| d.torso.is_some()) || !self.goes_into(id, q.kind) {
            return;
        }
        self.put_android(id, Berth::Set(q.prop, q.place), q.at);
        let p = self.p_mut(id);
        p.yaw = q.yaw;
        let k = p.perch_mut();
        (k.by, k.since, k.kind, k.turn) = (who, now, Some(q.kind), Quat::from_rotation_y(q.yaw).to_array());
        // (it is the town's lamp, and what is in it is the town's, unless somebody says otherwise)
        if let Some(l) = self.keeps_the_town(q.lot.map(|l| (self.p(id).town, l)), self.p(id).town) {
            let owned = self.p(id).droid.as_ref().is_some_and(|d| d.owned());
            if !owned {
                if let Some(d) = self.p_mut(id).droid.as_deref_mut() {
                    d.firm = Some(l);
                }
                self.kept_at(id, l);
            }
        }
    }
    /// Money changes hands, and so does it. The yard has what it has in its till, and gives no more than that.
    pub(super) fn sells_it(&mut self, who: Id, id: Id, l: Place, r: &mut Rng) {
        if self.arch(l) == RECYCLER {
            // (a yard has scales, and a purse of its own: the town's)
            self.sent_to_the_yard(id, who, l);
            return;
        }
        let worth = self.p(id).droid.as_ref().map_or(0.0, |d| d.worth());
        let price = (worth * 0.34).round().max(1.0).min(self.lots.get(&l).map_or(0.0, |f| f.coins * 0.5));
        if let Some(f) = self.lots.get_mut(&l) {
            f.coins -= price;
        }
        self.people[who as usize].coins += price;
        let now = self.clock.t;
        if let Some(d) = self.p_mut(id).droid.as_deref_mut() {
            (d.owner, d.firm, d.price) = (0, Some(l), None);
            d.remember(Past { when: now, what: Change::Sold, seat: None, limb: None, by: who });
        }
        self.kept_at(id, l);
        self.stands_in(who, id, l, r);
        let t = self.p_mut(id).tie_mut(who, now);
        (t.like, t.trust) = ((t.like - 0.45).max(-1.0), (t.trust - 0.5).max(-1.0));
        self.p_mut(id).remember(Memory { when: now, act: Deed::Cheated, by: who, to: id, place: l.0, feel: -0.7, sure: 1.0, from: 0, note: String::new() });
    }
    /// Out of a lamp by night, and off to wherever nobody asks.
    fn brings_off(&mut self, who: Id, id: Id, r: &mut Rng) {
        let (town, at) = (self.p(id).town, self.p(id).at);
        let holder = self.holder(id);
        let seen: Vec<Id> = self.towns[town as usize].folk.iter().copied().filter(|i| *i != id && *i != who && self.p(*i).wakeful() && { let a = self.p(*i).at; (a[0] - at[0]).hypot(a[2] - at[2]) < 24.0 }).take(3).collect();
        self.deed(Deed::Stole, who, id, town, None, String::new());
        self.theft_of(who, id, None, at, &seen);
        if !seen.contains(&holder) {
            self.finds_it_gone(id);
        }
        match self.where_they_buy(town) { Some(l) if r.chance(0.8) => self.sells_it(who, id, l, r), _ => self.takes_home(who, id, r) }
    }
    /// Which house answers for a thing that stands there: the one it is in; and in the street, whichever keeps the town.
    fn keeps_the_town(&self, l: Option<Place>, town: u16) -> Option<Place> {
        l.or_else(|| self.keeper(town))
    }
    /// The house a head is in has been pulled down, or its lamp with it: whoever was in there is in the road before it.
    pub(super) fn turned_out(&mut self, l: Place) {
        let s = self.land.towns[l.0 as usize].lots[l.1 as usize].stand;
        let (w, d) = s.span();
        let inside = |a: [f32; 3]| a[0] >= s.x as f32 && a[0] < (s.x + w) as f32 && a[2] >= s.z as f32 && a[2] < (s.z + d) as f32;
        for id in self.towns[l.0 as usize].folk.clone() {
            let q = self.p(id);
            if q.prone() && !self.live.contains(&id) && q.droid.as_ref().is_some_and(|d| d.berth.bearer().is_none()) && inside(q.at) {
                let e = self.entry(l);
                self.put_android(id, Berth::Free, e);
                self.p_mut(id).perch_mut().kind = None;
            }
        }
        self.heads.places.remove(&l);
    }
}
/// However it happened to come down.
fn tipped(r: &mut Rng) -> Quat {
    let side = *r.pick(&[Vec3::X, Vec3::NEG_X, Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::Z, Vec3::NEG_Z]);
    Quat::from_rotation_y(r.range(0.0, std::f32::consts::TAU)) * Quat::from_rotation_arc(side, Vec3::Y)
}

// ---------------------------------------------------------------------------------------- in sight

impl Stage {
    /// Somebody on their feet has made out that there is a head there, and that there is somebody in it.
    pub(super) fn comes_across(&mut self, a: &mut Live, s: &Shade) -> bool {
        let made = self.soc.p(a.id).made();
        if !s.head || a.anchored || a.hands == 0 && !made || (s.pos - a.pos).length() > 12.0 || self.soc.p(a.id).follows != 0 {
            return false;
        }
        let b = self.soc.p(s.id).droid.as_ref().map_or(Berth::Free, |d| d.berth);
        let busy = a.plan.iter().take(2).any(|p| p.firm()) || a.plan.iter().any(|p| matches!(p, Step::Bear { .. })) || matches!(a.plan.front(), Some(Step::Stay(Stay::Bed | Stay::Serve | Stay::Teach))) || self.soc.p(a.id).role.law() && self.soc.p(a.id).follows == 0 && a.react != React::None;
        if busy || self.soc.p(a.id).role == Role::Stock || self.in_hand(a.id).is_some() {
            return false;
        }
        let now = self.soc.clock.t;
        if a.met.get(&s.id).is_some_and(|t| now - t < 240.0) {
            return false;
        }
        a.met.insert(s.id, now);
        let what = match b {
            // (whoever has a place is in its place)
            Berth::Free => { let mut r = a.rng.fork("heads"); self.soc.designs_on(a.id, s.id, false, &mut r) }
            Berth::Set(..) if !made && self.has_a_screwdriver(a, s.id) => self.soc.where_they_buy(self.soc.p(a.id).town).map(Bear::Sell),
            Berth::Set(..) if self.soc.trade_there(s.id).is_some_and(|t| t.spoken_to() || t == Trade::Show) => a.rng.chance(0.10 + 0.15 * (0.6 - self.soc.p(a.id).need.company).max(0.0)).then_some(Bear::Word),
            _ => None,
        };
        let Some(what) = what else { return false };
        self.means_to(a, s.id, what)
    }
    /// It is the middle of the night, there is a head in a lamp that somebody would give money for, and there is nobody about but the
    /// one in the lamp. There are people who think of that. (Out of sight it comes to the same: `heads_by_night`.)
    fn has_a_screwdriver(&self, a: &mut Live, id: Id) -> bool {
        let (q, hour) = (self.soc.p(a.id), self.soc.clock.hour());
        let sort = q.adult(&self.soc.clock) && !q.role.law() && q.coins < 40.0 && (q.has_tag("sly") || q.has_tag("greedy") || q.nature().temper.agree < -0.5);
        if !sort || (5.0..22.5).contains(&hour) || !self.soc.trade_there(id).is_some_and(|t| matches!(t, Trade::Light | Trade::Signal | Trade::Answer | Trade::Fortune)) {
            return false;
        }
        let alone = !self.near(a.pos, 24.0).any(|s| s.id != a.id && !s.head && !s.down && matches!(s.kind, Being::Person | Being::You) && !matches!(s.stance, crate::anim::Stance::Lie | crate::anim::Stance::Side));
        alone && a.rng.chance(0.18)
    }
    /// The first moment of making out that there is a head there, and that it is looking.
    pub(super) fn meets_a_head(&mut self, a: &mut Live, s: &Shade, busy: bool) {
        let now = self.soc.clock.t;
        let d = (s.pos - a.pos).length();
        let q = self.soc.p(a.id);
        let made = q.made();
        let t = q.tie(s.id).copied();
        let (warm, uneasy) = super::clockwork::regard(&self.soc, a.id, Some(s.id));
        if s.down {
            // (nobody in it, and never will be again)
            if t.is_some_and(|t| t.like > 0.3) {
                a.feel("grief", 0.7);
            } else if made {
                a.feel("fear", 0.4);
            }
            return;
        }
        let fresh = t.is_none_or(|t| t.known < 0.05);
        if made {
            // that could be them. It is what it looks like
            a.feel("fear", if fresh { 0.30 } else { 0.10 });
            a.feel("sadness", 0.15);
        } else if fresh && !book::MAKERS.contains(&self.soc.p(a.id).culture) {
            // (nobody has told them that there are such things, or they have been told, and did not believe it)
            a.feel("surprise", 0.7);
            a.feel("fear", 0.12 + 0.5 * uneasy);
            if !busy && d < 9.0 && a.say.is_none() {
                self.utter(a, 0, &Topic::Shock);
            }
        } else if fresh {
            a.feel(if warm > -0.1 { "sadness" } else { "disgust" }, 0.06 + 0.10 * warm.abs());
            a.feel("fear", 0.4 * (uneasy - 0.25).max(0.0));
        }
        // somebody whom they knew when there was more of them
        if let Some(t) = t.filter(|t| t.like > 0.35) {
            let low = self.soc.p(s.id).perch.as_ref().is_some_and(|k| now - k.since < 3.0 * DAY);
            a.feel(if low { "grief" } else { "joy" }, 0.3 * t.like);
        }
        if busy || d > 12.0 {
            return;
        }
        if self.comes_across(a, s) {
            return;
        }
        let last = a.met.get(&s.id).copied().unwrap_or(-1e9);
        if t.is_some_and(|t| t.known > 0.12 && t.like > 0.0) && d < 7.0 && now - last > 90.0 && !a.anchored && a.act == Act::None && a.plan.front().is_none_or(|p| !p.firm()) {
            a.met.insert(s.id, now);
            a.plan.push_front(Step::Do { act: Act::Nod, secs: 1.0, at: None });
            a.t = 0.0;
            if a.rng.chance(0.4) {
                self.utter(a, s.id, &Topic::Greet);
            }
        }
    }
    /// They have come because it called; and they do not only go away again. (What they do comes after the talk.)
    pub(super) fn stops_for(&mut self, a: &mut Live, id: Id) {
        let loose = self.soc.p(id).droid.as_ref().is_some_and(|d| d.berth == Berth::Free);
        if !loose || self.in_hand(a.id).is_some() || a.plan.iter().any(|p| matches!(p, Step::Bear { .. })) {
            return;
        }
        let mut r = a.rng.fork("came");
        if let Some(what) = self.soc.designs_on(a.id, id, true, &mut r).filter(|w| *w != Bear::Word) {
            self.means_to(a, id, what);
        }
    }

    /// It has asked somebody in so many words. That is harder to walk past.
    pub(super) fn is_asked(&mut self, who: Id, id: Id) {
        let Some(i) = self.at.get(&who).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        let q = self.soc.p(who);
        let free = !a.put && a.react.is_none() && a.chat.is_none() && !a.busy_with_you && !a.anchored && q.role != Role::Stock && !a.plan.iter().any(|p| matches!(p, Step::Bear { .. })) && !a.plan.iter().take(2).any(|p| p.firm()) && self.in_hand(who).is_none();
        let like = q.tie(id).map_or(0.0, |t| t.like);
        let soft = if q.made() { let ph = q.nature(); 0.22 + 0.16 * ph.temper.empathy + 0.10 * ph.temper.agree + 0.5 * like } else { let (warm, uneasy) = super::clockwork::regard(&self.soc, who, Some(id)); 0.35 + 0.12 * warm - 0.15 * uneasy + 0.42 * like } - 0.4 * q.crowded;
        if free && a.rng.chance(soft.clamp(0.03, 0.75)) {
            let mut r = a.rng.fork("asked");
            let loose = self.soc.p(id).droid.as_ref().is_some_and(|d| d.berth == Berth::Free);
            // (what stands on a shelf with a number on it cannot simply be taken off it)
            let what = if loose { self.soc.designs_on(who, id, true, &mut r) } else { Some(Bear::Word) };
            if let Some(what) = what {
                self.means_to(&mut a, id, what);
            }
        }
        self.live[i] = Some(a);
    }
    /// They mean to do that, and set about it.
    pub(super) fn means_to(&mut self, a: &mut Live, id: Id, what: Bear) -> bool {
        let Some(at) = self.shade(id).map(|b| b.pos) else { return false };
        // which lamp? The nearest there is with nobody in it. And which heap? The nearest
        let what = match what {
            Bear::Into(0, _) => match self.nearest_empty(at, id) { Some((q, i)) => Bear::Into(q, i), None => Bear::Home },
            Bear::Heap(0) => self.about(at, 40.0, 4.0, |q| matches!(q.kind, p::HEAD_HEAP | p::PART_HEAP)).into_iter().min_by(|a, b| (Vec3::from(a.pos) - at).length().total_cmp(&(Vec3::from(b.pos) - at).length())).map_or(Bear::Aside, |q| Bear::Heap(q.id)),
            w => w,
        };
        a.act = Act::None;
        a.halt();
        match what {
            Bear::Word => {
                a.plan.push_front(Step::Talk { who: id, turns: 4 });
                a.plan.push_front(Step::Near { who: id, gap: 1.0, pace: Pace::Walk });
            }
            w => a.plan.push_front(Step::Bear { who: id, what: w }),
        }
        a.t = 0.0;
        true
    }
    fn nearest_empty(&self, at: Vec3, id: Id) -> Option<(u32, u8)> {
        let size = self.soc.how_large(id);
        let mut v = self.about(at, 40.0, 4.0, |q| matches!(berths::trade_of(q.kind), Some(Trade::Light | Trade::Signal | Trade::Answer)) && q.id >> 31 == 0 && berths::takes(q.kind, size));
        v.sort_by(|a, b| (Vec3::from(a.pos) - at).length().total_cmp(&(Vec3::from(b.pos) - at).length()));
        v.into_iter().find_map(|q| self.room_in(&q, None).filter(|_| self.whoever_is_in(q.id).is_empty()).map(|i| (q.id, i)))
    }

    /// Go to it, pick it up, take it there, and put it there: whatever of that has not been done yet. True when there is no more to it.
    pub(super) fn bears(&mut self, a: &mut Live, who: Id, what: Bear, dt: f32) -> (Vec3, bool) {
        let nothing = (Vec3::ZERO, true);
        let berth = match self.soc.p(who).droid.as_ref().filter(|_| self.soc.p(who).alive()) { Some(d) if d.go() == crate::droid::Go::Not => d.berth, _ => return nothing };
        let Some(b) = self.shade(who).copied() else { return nothing };
        let mine = berth == Berth::Held(a.id);
        if a.t > 90.0 && !mine {
            return nothing;
        }
        if !mine {
            if let Some(w) = berth.bearer() {
                // somebody was quicker
                self.beaten_to_it(a, who, w);
                return nothing;
            }
            let d = Vec3::new(b.pos.x - a.pos.x, 0.0, b.pos.z - a.pos.z);
            if d.length() > 1.15 {
                (a.act, a.tgt) = (Act::None, None);
                a.sub = 0.0;
                return match self.go(a, b.pos, 1.05, Pace::Walk, dt) {
                    Reach::Going(v) => (v, false),
                    Reach::There => (Vec3::ZERO, false),
                    Reach::Cannot => nothing,
                };
            }
            a.halt();
            self.turn(a, yaw_of(d), dt);
            let was = a.sub;
            a.sub += dt;
            a.tgt = Some(b.eye);
            if what == Bear::Kick {
                a.act = Act::Punt;
                if was < 0.44 && a.sub >= 0.44 {
                    let gone = self.punt(a.id, who, d).is_err();
                    a.feel("anger", -0.2);
                    if a.say.is_none() {
                        let l = *a.rng.pick(&["Out of the road.", "Shut it, will you.", "Nobody asked you.", "Go on. Roll."]);
                        self.speak(a, who, l.into(), 0.6);
                    }
                    if gone {
                        (a.act, a.tgt) = (Act::None, None);
                        return nothing;
                    }
                }
                let over = a.sub > 1.1;
                if over { (a.act, a.tgt) = (Act::None, None) }
                return (Vec3::ZERO, over);
            }
            a.act = Act::TakeUp;
            if was < 1.05 && a.sub >= 1.05 {
                a.hold = [0; 2];
                if self.lift_for(a, who).is_err() {
                    (a.act, a.tgt) = (Act::None, None);
                    return nothing;
                }
                let (kind, made) = (self.soc.minds_for(a.id, who) > 0.35, self.soc.p(a.id).made());
                if a.say.is_none() {
                    let l = match what {
                        // (whoever was made knows what that is like, or can work it out)
                        _ if made => *a.rng.pick(&["I have you. I have you with both hands.", "You are coming with me. I shall say that I found you.", "They will say that I ought to have left you there.", "Is there anybody whom I ought to tell?", "Don't look down. I have got you.", "It could have been me. Come along."]),
                        Bear::Sell(_) => *a.rng.pick(&["Somebody'll give something for this.", "Quiet, you. You're worth more quiet.", "Let's see what they'll say to you."]),
                        Bear::Return(_) => *a.rng.pick(&["I know whose you are.", "They'll be looking for you."]),
                        _ if kind => *a.rng.pick(&["There, there. I've got you.", "Come on, then. Let's have you out of the wet.", "All right. All right. Up you come.", "Who's left you here, then?"]),
                        _ => *a.rng.pick(&["Can't leave that lying about.", "Up. Off the road."]),
                    };
                    self.speak(a, who, l.into(), 0.5);
                }
            }
            return (Vec3::ZERO, false);
        }
        // ---- it is in their hands; and it may be that whatever it was in has hold of it still
        if let Some(secs) = self.still_in(who) {
            a.halt();
            (a.act, a.tgt) = (Act::TakeUp, Some(b.eye));
            a.sub = a.sub.min(1.2);
            let _ = secs;
            return (Vec3::ZERO, false);
        }
        // ---- where to?
        if !matches!(a.act, Act::TakeUp) || a.sub > 2.2 {
            (a.act, a.tgt) = (Act::Behold, None);
        }
        a.sub += dt;
        let (to, near) = match self.whither(a, what) { Some(v) => v, None => { self.lays_down(a, who); return nothing } };
        if a.sub < 1.5 {
            return (Vec3::ZERO, false);
        }
        match self.go(a, to, near, Pace::Walk, dt) {
            Reach::Going(v) => (v * 0.85, false),
            Reach::There => {
                a.halt();
                self.delivers(a, who, what);
                (a.act, a.tgt) = (Act::Place, None);
                (Vec3::ZERO, true)
            }
            Reach::Cannot => {
                self.lays_down(a, who);
                nothing
            }
        }
    }
    /// The same as `lift`, for whoever has their turn just now and is not on the list.
    fn lift_for(&mut self, a: &mut Live, who: Id) -> Result<(), String> {
        let hands = a.hands;
        let ok = if hands == 0 { Err("There are no hands to do it with.".into()) } else { self.lift(a.id, who) };
        if ok.is_ok() {
            a.met.insert(who, self.soc.clock.t);
        }
        ok
    }
    fn beaten_to_it(&mut self, a: &mut Live, who: Id, by: Id) {
        (a.act, a.tgt) = (Act::None, None);
        a.feel("surprise", 0.3);
        a.feel("anger", 0.12);
        if a.say.is_none() && a.rng.chance(0.7) {
            let l = *a.rng.pick(&["I saw it first.", "Have it, then.", "I was going to... Never mind.", "You'll look after it, will you?"]);
            self.speak(a, by, l.into(), 0.5);
        }
        a.met.insert(who, self.soc.clock.t);
    }
    /// Where they are going with it, and how near is near enough.
    fn whither(&mut self, a: &Live, what: Bear) -> Option<(Vec3, f32)> {
        let at = |s: &Stage, l: Place| Vec3::from(s.soc.entry(l));
        match what {
            Bear::Home => self.soc.p(a.id).home.map(|h| (at(self, (h.town, h.lot)), 1.0)),
            Bear::Return(0) => self.in_hand(a.id).and_then(|h| self.soc.p(h).droid.as_ref()?.firm).map(|l| (at(self, l), 1.0)),
            Bear::Return(o) => {
                let s = self.shade(o).map(|s| (s.pos, 1.6));
                s.or_else(|| self.soc.p(o).home.map(|h| (at(self, (h.town, h.lot)), 1.0)))
            }
            Bear::Sell(l) => Some((at(self, l), 1.2)),
            Bear::Into(q, _) => {
                let q = self.about(a.pos, 48.0, 6.0, |x| x.id == q).into_iter().next()?;
                let f = Vec3::from(q.pos) + dir_of(q.yaw) * 0.7;
                let store = self.store.clone();
                Some((Vec3::new(f.x, space::footing(&mut Reader::new(&store), f.x, q.pos[1] + 0.3, f.z).0, f.z), 1.3))
            }
            // (from as far off as one can throw it)
            Bear::Heap(q) => self.about(a.pos, 48.0, 6.0, |x| x.id == q).into_iter().next().map(|q| (q.pos.into(), 2.4)),
            Bear::Aside => {
                // the side of the road
                let g = a.goal.unwrap_or_else(|| a.pos + Vec3::new(-dir_of(a.yaw).z, 0.0, dir_of(a.yaw).x) * 3.5);
                Some((g, 1.2))
            }
            _ => None,
        }
    }
    /// There.
    fn delivers(&mut self, a: &mut Live, who: Id, what: Bear) {
        let me = a.id;
        let mut r = a.rng.fork("there");
        match what {
            Bear::Into(q, i) => {
                if let Some(q) = self.about(a.pos, 5.0, 6.0, |x| x.id == q).into_iter().next() {
                    if let Some((i, m)) = self.room_in(&q, Some(i)).and_then(|i| self.seat_in(&q, i, who).map(|m| (i, m))) {
                        self.seated(me, who, &q, i, m);
                        a.feel("pride", 0.25);
                        return;
                    }
                }
                self.lays_down(a, who);
            }
            Bear::Heap(q) => {
                let to = self.about(a.pos, 6.0, 6.0, |x| x.id == q).into_iter().next().map_or(a.pos + dir_of(a.yaw) * 2.0, |q| Vec3::from(q.pos) + Vec3::Y * 0.7);
                let d = to - (a.pos + Vec3::Y * 1.3);
                self.turn(a, yaw_of(d), 1.0);
                // (so that it comes down on it, and not on the other side)
                let t = 0.55;
                if self.hurl(me, who, Vec3::new(d.x / t, d.y / t + 0.5 * super::tumble::PULL * t, d.z / t)).is_err() {
                    self.lays_down(a, who);
                }
            }
            Bear::Sell(l) => {
                self.words_over_a_bag(a, l);
                self.leaves_the_stage(who);
                self.soc.sells_it(me, who, l, &mut r);
                self.events.push(Event::Sound { name: "coin", at: a.pos + Vec3::Y, loud: 0.4 });
            }
            Bear::Home => {
                self.leaves_the_stage(who);
                self.soc.takes_home(me, who, &mut r);
                a.feel("joy", 0.2);
            }
            Bear::Return(o) => {
                if o != 0 && self.shade(o).is_some_and(|s| (s.pos - a.pos).length() < 3.0) && o != PLAYER {
                    self.mail.push((o, Msg::Say { from: me, topic: Topic::Thanks, secs: 0.5 }));
                }
                self.leaves_the_stage(who);
                self.soc.brings(me, who, Some(Bear::Return(o)), &mut r);
            }
            _ => self.lays_down(a, who),
        }
    }
    /// Behind a door, where one does not see what becomes of it. (Where it is now, it will be seen to be, by whoever goes in.)
    pub(super) fn leaves_the_stage(&mut self, id: Id) {
        if let Some(i) = self.at.remove(&id) {
            self.live[i] = None;
            self.soc.live.remove(&id);
        }
    }
    /// Down on the ground before them, and that is that.
    fn lays_down(&mut self, a: &mut Live, who: Id) {
        let f = a.pos + dir_of(a.yaw) * 0.55;
        let store = self.store.clone();
        let y = space::footing(&mut Reader::new(&store), f.x, a.pos.y + 0.3, f.z).0;
        (a.act, a.tgt) = (Act::None, None);
        let yaw = a.yaw + std::f32::consts::PI;
        for at in [Vec3::new(f.x, y, f.z), a.pos] {
            if self.set_down(a.id, who, at, yaw).is_ok() {
                return;
            }
        }
        self.drops(a.id, who, Vec3::ZERO);
    }
    /// Somebody has a head in their hands and has forgotten what they were going to do with it: something came between. Then they think
    /// about it again.
    pub(super) fn what_with_it(&mut self, a: &mut Live) {
        let Some(id) = self.in_hand(a.id) else { return };
        if a.plan.iter().any(|p| matches!(p, Step::Bear { .. })) || !a.react.is_none() || a.chat.is_some() || a.busy_with_you || self.soc.p(a.id).prone() {
            return;
        }
        let mut r = a.rng.fork("again");
        let what = match self.soc.designs_on(a.id, id, true, &mut r) { Some(Bear::Word | Bear::Kick) | None => Bear::Aside, Some(w) => w };
        if !self.means_to(a, id, what) {
            self.lays_down(a, id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::berth::tests::{go_on, head, somebody};
    use super::super::made::Draft;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::civ::history::Kind as Size;
    use crate::civ::style::METRO;
    use crate::droid::{Class, Seat};
    use crate::time::HOUR;
    use std::collections::BTreeMap;

    /// Heads lie in the streets of a town, and people go by at night. By the end of the month they are in people's houses, in lamps, at the
    /// yard, or still there: every one of them somewhere, with somebody in it. No child had anything to do with it but to talk.
    #[test]
    fn what_becomes_of_them_by_night() {
        // (three towns, and nobody else: a month goes by in this)
        let mut s = super::super::made::tests::corner();
        let t = s.land.history.living().filter(|h| h.culture == METRO && h.kind != Size::Works).max_by_key(|h| s.souls(h.id as usize)).expect("a town").id;
        let e: Vec<[f32; 3]> = (0..s.land.towns[t as usize].lots.len() as u16).filter(|l| s.land.stands((t, *l))).map(|l| s.entry((t, l))).filter_map(|e| s.land.street_by(e[0] as i32, e[2] as i32)).filter(|e| s.land.lot_at(e[0].floor() as i32, e[2].floor() as i32).is_none()).take(24).collect();
        let mut ids = vec![];
        for (k, at) in e.iter().enumerate() {
            let id = s.make_android(&Draft::new(Class::ALL[k % 5], Role::None, t, METRO), *at);
            s.p_mut(id).droid.as_mut().expect("made").take(Seat::Torso);
            s.refit(id);
            s.put_android(id, Berth::Free, *at);
            ids.push(id);
        }
        assert!(ids.len() > 10, "{}", ids.len());
        let day = s.clock.t;
        for _ in 0..30 {
            s.advance(s.clock.t + DAY);
        }
        let mut n = BTreeMap::<&str, usize>::new();
        for (id, was) in ids.iter().zip(&e) {
            let q = s.p(*id);
            if !q.alive() {
                assert!(q.cause == "a kick" || q.made(), "{}", q.cause);
                *n.entry("dead").or_default() += 1;
                continue;
            }
            let d = q.droid.as_ref().expect("made");
            assert!(d.berth.bearer().is_none_or(|w| s.p(w).alive() && s.p(w).adult(&s.clock)));
            let what = match d.berth { Berth::Set(..) if s.trade_there(*id).is_some_and(|t| t.work()) => "work", Berth::Set(..) => "shelf", Berth::Held(_) => "held", _ if q.at == *was => "there", _ => "elsewhere" };
            *n.entry(what).or_default() += 1;
            assert!(s.towns[q.town as usize].folk.contains(id), "it is nobody's neighbour");
            for m in q.memory.iter().filter(|m| m.act == Deed::Hit && m.by != 0 && m.when > day) {
                assert!(s.p(m.by).adult(&s.clock), "a child did that");
            }
        }
        let moved: usize = n.iter().filter(|(k, _)| **k != "there").map(|x| x.1).sum();
        assert!(moved > ids.len() / 2 && n.len() >= 3, "{n:?}");
    }

    /// Somebody calls out in the road for company. Somebody hears, comes, and does not simply go away again.
    #[test]
    fn somebody_stops() {
        let mut st = Stage::new(world(5), floor());
        // (at noon, with everybody about)
        st.soc.clock.t = (st.soc.clock.t / DAY).floor() * DAY + 12.0 * HOUR;
        let id = head(&mut st, Class::Nandroid, Vec3::new(8.5, 64.0, 8.5));
        go_on(&mut st, 0.2);
        let (mut came, mut word) = (0, 0);
        let mut had = vec![];
        for k in 0..10 {
            // (ten different people, on twelve different days: one of them by themselves may be somebody who only ever has a word for it, and ten
            // throws of the dice are not enough to say anything by)
            let who = somebody(&mut st, Vec3::new(3.5, 64.0, 8.5), &had);
            had.push(who);
            {
                let q = st.soc.p_mut(who);
                (q.crowded, q.need.company) = (0.0, 0.2);
            }
            let i = st.at[&who];
            let mut a = st.live[i].take().expect("there");
            for day in 0..12 {
                a.plan = [Step::Wait(30.0)].into();
                a.rng = Rng::new(k * 12 + day);
                st.stops_for(&mut a, id);
                came += a.plan.iter().any(|p| matches!(p, Step::Bear { .. })) as i32;
                word += a.plan.iter().any(|p| matches!(p, Step::Talk { .. })) as i32;
            }
            st.live[i] = Some(a);
            st.dismiss(who);
        }
        // (they have had their talk by then. It is for what comes after it that they are asked: a good many do nothing more, and a good many do)
        assert!((30..110).contains(&came) && word == 0, "{came} of 120, {word}");
        // and it says so, when it is alone
        st.soc.p_mut(id).need.company = 0.05;
        st.events.clear();
        go_on(&mut st, 200.0);
        let n = st.events.iter().filter(|e| matches!(e, Event::Say { who, .. } if *who == id)).count();
        assert!((2..80).contains(&n), "{n}");
    }

    /// Whoever was made does not walk past, and does none of the worst of it: the head is spoken to, brought back to whoever has the papers,
    /// or taken home; and it is then with whoever has the one who brought it. Nobody who was made has anybody.
    #[test]
    fn whoever_was_made_does_not_walk_past() {
        let mut s = super::super::made::tests::corner();
        let (who, id) = (super::super::made::tests::one(&mut s, Class::Nandroid), super::super::made::tests::one(&mut s, Class::Basic));
        s.p_mut(id).droid.as_mut().expect("made").take(Seat::Torso);
        s.refit(id);
        let town = s.p(who).town;
        let e = s.entry((town, 0));
        s.put_android(id, Berth::Free, e);
        let clock = s.clock;
        let boss = s.mortals(town as usize).find(|i| *i > PLAYER && s.p(*i).adult(&clock) && s.p(*i).home.is_some()).expect("somebody");
        s.give_android(who, boss);
        {
            let d = s.p_mut(id).droid.as_deref_mut().expect("made");
            (d.owner, d.firm, d.price) = (0, None, None);
        }
        let mut r = Rng::new(8);
        let count = |s: &Society, r: &mut Rng| {
            let mut n = BTreeMap::<&str, usize>::new();
            for _ in 0..600 {
                let k = match s.designs_on(who, id, true, r).expect("they have stopped for it") { Bear::Word => "word", Bear::Home => "home", Bear::Return(_) => "return", Bear::Into(..) => "into", Bear::Aside => "aside", w => panic!("{w:?}") };
                *n.entry(k).or_default() += 1;
            }
            n
        };
        let n = count(&s, &mut r);
        assert!(n["home"] > 100 && n["word"] > 60 && !n.contains_key("return"), "{n:?}");
        // it is somebody's: then papers are papers
        let other = s.mortals(town as usize).filter(|i| *i > PLAYER && *i != boss && s.p(*i).adult(&clock)).find(|i| s.p(*i).home.is_some()).expect("somebody else");
        s.give_android(id, other);
        s.p_mut(who).droid.as_deref_mut().expect("made").govern = 0.95;
        s.put_android(id, Berth::Free, e);
        let n = count(&s, &mut r);
        assert!(n["return"] > n.get("home").copied().unwrap_or(0) * 2, "{n:?}");
        // ---- and home with it
        {
            let d = s.p_mut(id).droid.as_deref_mut().expect("made");
            (d.owner, d.firm) = (0, None);
        }
        s.takes_home(who, id, &mut r);
        let q = s.p(id);
        assert!(q.droid.as_ref().is_some_and(|d| d.owner == boss && d.berth.bearer().is_none()) && q.home.map(|h| (h.town, h.lot)) == s.p(who).home.map(|h| (h.town, h.lot)));
        assert!(q.memory.iter().any(|m| m.act == Deed::Kind && m.by == who) && q.tie(who).is_some_and(|t| t.like > 0.2));
        // whoever sees one of them come home with a head has seen somebody do a kindness, and nobody has been robbed
        assert!(s.p(boss).memory.iter().all(|m| !(m.act == Deed::Stole && m.by == who)));
    }

    /// Two in the morning, a head in a lamp, and somebody who needs the money. Not at noon, not with anybody looking, and not somebody who is
    /// well off and minds what is whose.
    #[test]
    fn somebody_has_a_screwdriver() {
        use super::super::berth::tests::put_prop;
        let mut st = Stage::new(world(5), floor());
        let q = put_prop(&mut st, p::HEAD_LAMP, Vec3::new(8.5, 64.0, 8.5), 0.0);
        let id = head(&mut st, Class::Basic, Vec3::new(8.5, 64.0, 7.4));
        let who = somebody(&mut st, Vec3::new(8.5, 64.0, 6.6), &[]);
        go_on(&mut st, 0.2);
        st.lift(who, id).expect("up");
        st.put_in(who, id, q.id, None).expect("in");
        st.dismiss(who);
        let thief = somebody(&mut st, Vec3::new(8.5, 64.0, 6.6), &[who]);
        let at = |st: &mut Stage, h: f64| { let t = &mut st.soc.clock.t; *t = (*t / DAY).floor() * DAY + DAY + h * HOUR; };
        let odds = |st: &mut Stage| {
            go_on(st, 0.1);
            let i = st.at[&thief];
            let mut a = st.live[i].take().expect("there");
            let n = (0..200).filter(|_| st.has_a_screwdriver(&mut a, id)).count();
            st.live[i] = Some(a);
            n
        };
        at(&mut st, 2.0);
        {
            let q = st.soc.p_mut(thief);
            q.coins = 3.0;
            q.tags.push("sly".into());
        }
        assert!((10..80).contains(&odds(&mut st)));
        st.soc.p_mut(thief).coins = 400.0;
        assert_eq!(odds(&mut st), 0);
        st.soc.p_mut(thief).coins = 3.0;
        at(&mut st, 12.0);
        assert_eq!(odds(&mut st), 0);
        at(&mut st, 2.0);
        let watch = somebody(&mut st, Vec3::new(13.5, 64.0, 6.6), &[who, thief]);
        assert_eq!(odds(&mut st), 0, "somebody is looking");
        st.dismiss(watch);
        // ---- and out with it. (Somebody up there looks to the light every other second)
        go_on(&mut st, 3.0);
        assert!(st.the_thing(q.id, q.pos.into()).expect("the lamp").fill > 0.5);
        st.events.clear();
        // (right under it: from where they have been looking up at it nobody has arms that long)
        st.dismiss(thief);
        st.put_here(thief, Vec3::new(8.5, 64.0, 7.7));
        st.lift(thief, id).expect("out");
        go_on(&mut st, 1.0);
        assert!(st.the_thing(q.id, q.pos.into()).expect("the lamp").fill < 0.5, "the street is light, and nobody is in it");
        assert!(st.events.iter().any(|e| matches!(e, Event::Say { who, .. } if *who == id)), "it does not say a word");
    }
}
