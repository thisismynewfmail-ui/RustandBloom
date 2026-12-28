//! The yard they come to afterwards: what is brought in and by whom, what is hung up again, who is on the shelves, and what goes on
//! the belt.
//!
//! A yard buys whatever is brought, by what it is worth, and does not ask. Somebody whose papers have been handed over is laid
//! on the sorting belt and taken to pieces by whoever works there; the pieces go on the pegs, and the head goes on a shelf, for it
//! is worth more than the rest and has somebody in it. There it waits. The town takes one now and then, for a lamp or a till, and now
//! and then somebody buys one who wanted to talk to somebody. When the shelves are full the ones that have been there longest go up
//! the belt with the arms that nobody wanted; and the shelves face that way, because that was where the light came from.
//!
//! Belt and press are what they look like (`Stage::belts`). Whatever lies on the one is carried to the other, whoever put it there.

use super::bay::{Ask, Held, Job};
use super::item::{Stack, SCRAP};
use super::live::Bound;
use super::mind::Goal;
use super::person::{Deed, Id, Memory, Post, Role, PLAYER};
use super::society::Society;
use super::stage::{Event, Msg, Noise, Plea, Stage};
use super::tidings::Tone;
use super::trade::civic;
use super::works::{daily, resale, tide, Bill, Leave, Wanted, Yard, ASKS, GIVES, MOST};
use super::yard::Stuff;
use crate::civ::arch::{Cat, ARCHES, RECYCLER, TOWN_HALL};
use crate::droid::{Berth, Change, Class, Go, Limb, Lump, Past, Seat};
use crate::mood::Mood;
use crate::rng::{hash, Rng};
use crate::time::{DAY, HOUR};
use crate::world::berths;
use crate::world::props::{p, Prop, GOING};
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

type Place = (u16, u16);

/// What is asked for somebody who is only a head, against what it is worth.
pub const HEADS: f32 = 0.72;
/// Under this it is not worth the room on the shelf, coins.
const LEAST: f32 = 4.0;

/// Something on its way up the belt.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Load {
    Part(Lump),
    /// there is somebody in it
    Head(Id),
}
impl Load {
    pub(super) fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        match self { Load::Part(l) => l.rename(re), Load::Head(id) => re(id) }
    }
}

/// Somebody has had them taken to pieces: what those make of it who knew them.
pub(super) fn unmade(by: Id, to: Id, place: u16, when: f64) -> Memory {
    Memory { when, act: Deed::Unmade, by, to, place, feel: -0.8, sure: 1.0, from: 0, note: String::new() }
}

impl Society {
    // ------------------------------------------------------------- over the scales

    /// What the yard is short of this week, and gives the most for: an arm or a leg or a body, of which sort, and how good it has
    /// to be. It is what there is least of on its own pegs, and it is what the board by the gate says.
    pub(super) fn short_of(&self, l: Place) -> Vec<(Seat, Class, u8)> {
        let week = (self.clock.t / (7.0 * DAY)).floor() as i64;
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, week, 0xB0A2]));
        let Some(f) = self.lots.get(&l) else { return vec![] };
        let mut v = vec![];
        for s in [Seat::ArmL, Seat::LegR, Seat::ArmR, Seat::Torso, Seat::LegL] {
            for c in Class::ALL {
                let have = f.stock.iter().filter_map(|x| x.lump.as_deref()).filter(|x| x.limb.seat == s && x.limb.class == c).count() as f32;
                v.push((have + 2.2 * r.f32() - c.share() / 30.0, s, c, 1 + r.below(3) as u8));
            }
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.truncate(4);
        v.into_iter().map(|q| (q.1, q.2, q.3)).collect()
    }
    /// What the yard gives for a part. Never half of what it is worth, whatever the board says (`works::MOST`), and by what it will be
    /// worth to the next one (`works::resale`).
    pub fn gives_for(&self, l: Place, x: &Lump) -> f32 {
        let short = self.short_of(l);
        let one = |q: &Limb| {
            let wanted = short.iter().any(|(s, c, g)| *s == q.seat && *c == q.class && q.grade >= *g);
            resale(q) * (if wanted { GIVES + 0.05 } else { GIVES } * tide(&self.clock, q)).min(MOST)
        };
        x.all().map(one).sum()
    }
    /// Those who are on its shelves, or on its heap, and are nobody's.
    pub(super) fn on_the_shelves(&self, l: Place) -> Vec<Id> {
        let Some(t) = self.towns.get(l.0 as usize) else { return vec![] };
        t.folk.iter().copied().filter(|i| {
            let q = self.p(*i);
            q.droid.as_ref().is_some_and(|d| d.owner == 0 && d.torso.is_none() && d.firm.is_none_or(|f| f == l) && matches!(d.berth, Berth::Set(..) | Berth::Free)) && self.land.lot_at(q.at[0].floor() as i32, q.at[2].floor() as i32) == Some(l)
        }).collect()
    }
    /// What is asked for one of them.
    pub(super) fn head_price(&self, l: Place, id: Id) -> Option<f32> {
        if self.arch(l) != RECYCLER || !self.p(id).alive() || !self.on_the_shelves(l).contains(&id) {
            return None;
        }
        self.p(id).droid.as_deref().map(|d| d.price.unwrap_or_else(|| super::bay::for_a_head(d, &self.clock)))
    }

    // ------------------------------------------------------------- what comes in

    /// Whoever had the papers has handed them over the counter. They are laid on the sorting belt when it is their turn; and one that has
    /// nothing left in it that does as it is told may be gone before anybody has turned round. Says what was given for them.
    pub(super) fn sent_to_the_yard(&mut self, id: Id, by: Id, l: Place) -> f32 {
        self.is_handed_over(id, by, l, None)
    }
    /// The same, with what whoever brought them has ticked on the form: what is to become of them, if that is not left to the yard.
    pub(super) fn is_handed_over(&mut self, id: Id, by: Id, l: Place, wish: Option<super::mill::Fate>) -> f32 {
        let now = self.clock.t;
        let q = &self.people[id as usize];
        let Some(d) = q.droid.as_deref().filter(|_| q.alive()) else { return 0.0 };
        let ph = q.nature();
        let bound = d.compelled(ph.temper.consc, ph.temper.agree);
        let (firm, town) = (d.firm, q.town);
        let runs = d.moves() && bound < 0.24 && !self.live.contains(&id);
        let worth: f32 = d.all().map(|(_, x)| self.gives_for(l, &Lump::from(*x))).sum();
        let pays = self.from_the_till(l, worth);
        if by != 0 && self.p(by).alive() {
            self.people[by as usize].coins += pays;
        } else if let Some(f) = firm.filter(|f| self.lots.contains_key(f)) {
            self.into_the_till(f, pays);
        } else {
            self.towns[town as usize].treasury += pays;
        }
        self.leave_post(id);
        if self.p(id).town != l.0 {
            let from = self.p(id).town;
            self.towns[from as usize].folk.retain(|x| *x != id);
            self.towns[l.0 as usize].folk.push(id);
            self.people[id as usize].town = l.0;
        }
        let q = &mut self.people[id as usize];
        (q.role, q.follows) = (Role::None, 0);
        q.home = Some(Post { town: l.0, lot: l.1, spot: u16::MAX });
        let nerve = q.nature().temper.neuro;
        let d = q.droid.as_deref_mut().expect("just looked");
        d.remember(Past { when: now, what: Change::Sold, seat: None, limb: None, by });
        (d.owner, d.price) = (0, None);
        if runs {
            // out by the gate, that nobody has shut since they lost the key
            d.firm = None;
            q.mood.fear = 0.8;
            self.refit(id);
            return pays;
        }
        d.firm = Some(l);
        if d.on {
            // everybody knows what sort of place it is
            d.dread = (d.dread + 0.25 * (0.6 + nerve)).min(1.0);
            q.mood.fear = (q.mood.fear + 0.4 + 0.5 * nerve).min(1.0);
            q.need.safety = 0.1;
            if by != 0 {
                let t = q.tie_mut(by, now);
                (t.like, t.trust) = ((t.like - 0.35).max(-1.0), (t.trust - 0.7).max(-1.0));
                q.remember(Memory { when: now, act: Deed::Parted, by, to: id, place: l.0, feel: -0.8, sure: 1.0, from: 0, note: String::new() });
            }
        }
        // ---- and there they are, on the other side of it
        if self.goes_in(id, by, l, wish) {
            return pays;
        }
        // (a yard with nothing under it: there are none any more, but a house may have fallen in)
        if self.p(id).droid.as_ref().is_some_and(|d| d.torso.is_none()) {
            self.onto_a_shelf(id, l);
            return pays;
        }
        let n = self.p(id).droid.as_ref().map_or(0, |d| d.all().count() - 1);
        if !self.live.contains(&id) {
            let at = self.entry(l);
            self.put_android(id, Berth::Free, at);
        }
        self.book_in(l, 0, Held::On(id, Seat::Torso), Ask::Undo, Bill { coins: 0.0, hours: 0.6 + 0.35 * n as f32 });
        if let Some(j) = self.works.jobs.last_mut() {
            // (how much there was of them when they came)
            j.slot = n as u16;
        }
        pays
    }
    /// It is their turn on the belt, and they can see it from where they stand. Most go: they have been told to. One in whom nothing does as it is told
    /// any more is out by the gate, and is nobody's. (Out of sight that is settled over the counter: `sent_to_the_yard`.)
    pub(super) fn walks_out(&mut self, id: Id) -> bool {
        let q = self.p(id);
        let t = &q.nature().temper;
        if q.droid.as_ref().is_none_or(|d| d.compelled(t.consc, t.agree) >= 0.24) {
            return false;
        }
        self.nothing_more_for(id);
        let q = &mut self.people[id as usize];
        q.mood.fear = q.mood.fear.max(0.8);
        if let Some(d) = q.droid.as_deref_mut() {
            (d.firm, d.price) = (None, None);
        }
        true
    }
    /// So far has it got: the arms first, and then the legs, and the body last of all. Nobody has told anybody to switch them off.
    pub(super) fn comes_apart(&mut self, k: usize, done: f32) {
        let j = self.works.jobs[k].clone();
        let Some(id) = j.whom() else { return };
        let all = j.slot.clamp(1, 5) as usize;
        loop {
            let Some(d) = self.p(id).droid.as_deref() else { return };
            let left = d.all().count() - 1;
            let next = Seat::LIMBS.into_iter().chain([Seat::Torso]).find(|s| d.has(*s));
            let Some(s) = next.filter(|_| done >= (all - left.min(all) + 1) as f32 / (all + 1) as f32) else { return };
            let how = if d.on { Leave::Force } else { Leave::Dark };
            if let Some(x) = self.comes_off(id, j.hands, how, s) {
                self.kept_or_not(j.lot, x);
            }
            if s == Seat::Torso {
                return;
            }
        }
    }
    /// And what is left of them goes on a shelf.
    pub(super) fn comes_to_the_end(&mut self, j: &Job) {
        let Some(id) = j.whom().filter(|i| self.p(*i).alive()) else { return };
        for s in Seat::LIMBS.into_iter().chain([Seat::Torso]) {
            let how = if self.p(id).droid.as_ref().is_some_and(|d| d.on) { Leave::Force } else { Leave::Dark };
            if let Some(x) = self.comes_off(id, j.hands, how, s) {
                self.kept_or_not(j.lot, x);
            }
        }
        self.onto_a_shelf(id, j.lot);
    }
    /// What can still be sold is hung up, and what cannot goes on the belt.
    pub(super) fn kept_or_not(&mut self, l: Place, x: Lump) {
        // (in at the mouth in the wall, like everything else: there is something under the yards that sees to it)
        if self.arch(l) == RECYCLER && self.is_handed_in(super::mill::What::Part(x, None), 0, l, None) {
            return;
        }
        if x.limb.broken() && x.on.iter().all(|o| o.is_none()) || x.worth() < 0.6 {
            self.works.belt.push((l, Load::Part(x)));
        } else {
            if let Some(f) = self.lots.get_mut(&l) {
                super::bay::shelves(f);
            }
            self.shelve(l, Stack::part(x));
        }
    }
    /// A place among the others, with its face to the room. If there is none, somebody has to make one.
    pub(super) fn onto_a_shelf(&mut self, id: Id, l: Place) {
        let Some(d) = self.p(id).droid.as_deref() else { return };
        if d.head.broken() || super::bay::for_a_head(d, &self.clock) < LEAST {
            self.works.belt.push((l, Load::Head(id)));
            return;
        }
        let price = super::bay::for_a_head(d, &self.clock);
        let place = self.free_place(l, berths::rack).or_else(|| self.free_place(l, |k| matches!(k, p::WAKING_FRAME | p::HEAD_HEAP)));
        let now = self.clock.t;
        let q = &mut self.people[id as usize];
        q.wear = Default::default();
        let d = q.droid.as_deref_mut().expect("just looked");
        (d.owner, d.firm, d.price) = (0, Some(l), Some(price));
        // (it is on. Nobody has gone round and seen to that; and the shelves have current in them, or one could not show them)
        d.charge = d.charge.max(0.5);
        let Some(s) = place else {
            self.works.belt.push((l, Load::Head(id)));
            return;
        };
        // whoever is on either side of it is the first it gets to know
        let by: Vec<Id> = self.towns[l.0 as usize].folk.iter().copied().filter(|i| *i != id && matches!(self.p(*i).droid.as_ref().map(|d| d.berth), Some(Berth::Set(q, i)) if q == s.prop && i.abs_diff(s.place) == 1)).collect();
        for o in by {
            for (a, b) in [(id, o), (o, id)] {
                let t = self.people[a as usize].tie_mut(b, now);
                t.known = (t.known + 0.15).min(1.0);
            }
        }
        self.sits_in(id, 0, &s);
    }

    // ------------------------------------------------------------- the belt

    /// A quarter of an hour in the yard. Whoever works there by day or by night has the belt to feed.
    pub(super) fn in_the_yard(&mut self, l: Place) {
        // ---- what nobody has seen go up has gone up. (Where there is a plant, that is where it goes: `mill::flow`)
        while let Some(k) = self.works.belt.iter().position(|b| b.0 == l && self.mill(l).is_none()) {
            match self.works.belt.remove(k).1 {
                Load::Part(x) => self.pressed(l, &x),
                Load::Head(id) => self.under_the_press(id, l, 0, &[]),
            }
        }
        let hands = self.present(l).filter(|i| self.errands[*i as usize].as_ref().is_some_and(|e| e.goal == Goal::Work) && !matches!(self.p(*i).role, Role::Keeper | Role::Guard | Role::Clerk)).count();
        if hands == 0 {
            return;
        }
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, (self.works.seen / super::bay::QUARTER) as i64, 0xBE17]));
        if !r.chance((0.10 + 0.05 * hands as f32).min(0.4)) {
            return;
        }
        // ---- the worst there is of what has been lying about for longest
        let tier = self.land.towns[l.0 as usize].lots[l.1 as usize].order.tier;
        let due = super::bay::due(RECYCLER, tier);
        let Some(f) = self.lots.get(&l) else { return };
        let v: Vec<Lump> = f.stock.iter().filter_map(|s| s.lump.as_deref().copied()).collect();
        let full = v.len() > due + 4;
        if let Some(x) = v.into_iter().filter(|x| x.limb.broken() || full).min_by(|a, b| a.worth().total_cmp(&b.worth())) {
            self.out_of_stock(l, &x);
            self.works.belt.push((l, Load::Part(x)));
            return;
        }
        // ---- or somebody. The shelves only hold so many
        let heads = self.on_the_shelves(l);
        let room = self.places_in(l).iter().filter(|q| !berths::trade_of(q.kind).is_some_and(|t| t.work())).count();
        if heads.len() * 20 > room * 19 && r.chance(0.12) {
            let cheap = |i: &Id| self.p(*i).droid.as_deref().map_or(0.0, |d| d.price.unwrap_or_else(|| d.worth()));
            if let Some(id) = heads.into_iter().min_by(|a, b| cheap(a).total_cmp(&cheap(b))) {
                self.works.belt.push((l, Load::Head(id)));
            }
        }
    }
    /// A part is gravel now, in three sorts, and somebody builds something with it.
    pub(super) fn pressed(&mut self, l: Place, x: &Lump) {
        let mass = x.mass();
        if let Some(t) = self.towns.get_mut(l.0 as usize) {
            t.yard.put(Stuff::Metal, mass / 25.0);
        }
        if let Some(f) = self.lots.get_mut(&l) {
            f.stock.give(SCRAP, (mass / 8.0).round().clamp(1.0, 12.0) as u16);
        }
        self.seen_from_the_shelves(l, 0, 0);
    }
    /// That was somebody. `by`: whoever put them there, if it was not anybody's work, and `seen` who was looking.
    pub(super) fn under_the_press(&mut self, id: Id, l: Place, by: Id, seen: &[Id]) {
        self.ends_in(id, l, by, seen, "the press");
    }
    /// The same, whatever it was that they ended in.
    pub(super) fn ends_in(&mut self, id: Id, l: Place, by: Id, seen: &[Id], how: &str) {
        if !self.p(id).alive() || self.p(id).fate.deathless {
            return;
        }
        let now = self.clock.t;
        self.seen_from_the_shelves(l, id, by);
        let q = &mut self.people[id as usize];
        if let Some(d) = q.droid.as_deref_mut() {
            d.remember(Past { when: now, what: Change::Scrapped, seat: None, limb: None, by });
            d.head.wear_by(1000.0 * d.head.class.tough());
            (d.on, d.price) = (false, None);
        }
        q.refitted();
        if let Some(t) = self.towns.get_mut(l.0 as usize) {
            t.yard.put(Stuff::Metal, 0.3);
        }
        self.nothing_more_for(id);
        self.die_before(id, how, by, seen);
    }
    /// Whoever is on the shelves faces that way. An arm is an arm; but when it was the one from the next place but two, that is
    /// something else.
    pub(super) fn seen_from_the_shelves(&mut self, l: Place, who: Id, by: Id) {
        let now = self.clock.t;
        for i in self.on_the_shelves(l) {
            if i == who || !self.p(i).droid.as_ref().is_some_and(|d| d.on && d.boot <= 0.0) {
                continue;
            }
            let near = if who != 0 { self.p(i).tie(who).map_or(0.0, |t| t.known.max(t.like)) } else { 0.0 };
            let q = &mut self.people[i as usize];
            let nerve = 0.4 + q.nature().temper.neuro;
            // (one gets used to the sound of it. Not to that)
            let k = if who == 0 { 0.05 } else { 0.35 + 0.5 * near } * nerve;
            let h = Mood { fear: k, sadness: 0.3 * k, grief: if who != 0 { 0.6 * near } else { 0.0 }, ..Mood::default() };
            for n in Mood::NAMES {
                q.mood.add(n, h.get(n) * 0.6);
            }
            q.need.safety = (q.need.safety - 0.3 * k).max(0.0);
            if let Some(d) = q.droid.as_deref_mut() {
                d.dread = (d.dread + if who == 0 { 0.004 } else { 0.05 * nerve }).min(1.0);
            }
            if who != 0 {
                q.remember(unmade(by, who, l.0, now));
            }
            if self.live.contains(&i) {
                self.works.stirred.push((i, h));
            }
        }
    }
    /// Somebody has had one of them taken to pieces. Whoever was fond of them hears of it, and by whom; whoever had the papers for them was
    /// within their rights, and is thought the less of.
    pub(super) fn unmade_by(&mut self, id: Id, by: Id) {
        let near = self.fond_of(id, by);
        self.nothing_more_for(id);
        self.die(id, "being taken to pieces", 0);
        if by != 0 {
            let (now, town) = (self.clock.t, self.p(id).town);
            self.gets_about(id, by, near, unmade(by, id, town, now));
        }
    }
    /// Whoever would mind, besides whoever did it.
    pub(super) fn fond_of(&self, id: Id, by: Id) -> Vec<Id> {
        self.p(id).ties.iter().filter(|t| t.like > 0.25 && t.who > PLAYER && t.who != by).map(|t| t.who).collect()
    }
    /// And they hear who it was.
    pub(super) fn gets_about(&mut self, id: Id, by: Id, near: Vec<Id>, what: Memory) {
        let now = self.clock.t;
        for w in near.into_iter().filter(|w| self.p(*w).alive()).collect::<Vec<_>>() {
            let care = self.p(w).tie(id).map_or(0.2, |t| t.like).max(0.1);
            self.lives_through(w, what.clone());
            let q = &mut self.people[w as usize];
            let t = q.tie_mut(by, now);
            (t.like, t.trust) = ((t.like - 0.7 * care).max(-1.0), (t.trust - 0.5 * care).max(-1.0));
            if q.made() {
                q.tie_mut(by, now).fear += 0.2;
            }
        }
    }

    // ------------------------------------------------------------- the yard at night

    /// What midnight is to a yard: the cart comes back, the good pieces go over to the works, the town takes a head for one of its
    /// lamps, and there is always somebody from somewhere else with a load.
    pub(super) fn yard_at_night(&mut self, l: Place) {
        let mut r = daily(self, 0x7A2D, l.0 as i64 * 4096 + l.1 as i64);
        if !self.lots.get(&l).is_some_and(|f| !f.staff.is_empty()) {
            return;
        }
        if let Some(f) = self.lots.get_mut(&l) {
            super::bay::shelves(f);
        }
        // ---- whoever has lain in the street for two nights with nobody in them, and is nobody's
        let lost: Vec<Id> = self.towns[l.0 as usize].folk.iter().copied().filter(|i| {
            let q = self.p(*i);
            !self.live.contains(i) && q.droid.as_ref().is_some_and(|d| !d.owned() && !d.on && d.berth == Berth::Free && d.price.is_none()) && !self.being_seen_to(*i, None) && self.land.lot_at(q.at[0].floor() as i32, q.at[2].floor() as i32) != Some(l)
        }).collect();
        for id in lost {
            if r.chance(0.16) {
                self.sent_to_the_yard(id, 0, l);
            }
        }
        // ---- one of those who work there because they like it is not there any more. There is always another, sooner or later. Nobody has asked where they come from
        if r.chance(0.12) {
            let there: Vec<&str> = self.crew(l).into_iter().filter_map(|i| self.p(i).droid.as_ref().map(|d| d.head.model().id)).collect();
            if let Some((name, role)) = crate::droid::crew::CREW.into_iter().find(|c| !there.contains(&c.0)) {
                self.another_of_the_crew(l, name, role, &mut r);
            }
        }
        let o = self.land.towns[l.0 as usize].lots[l.1 as usize].order;
        let due = super::bay::due(RECYCLER, o.tier);
        // ---- what is as good as new goes over to the works, who will ask twice as much for it
        if let Some(w) = self.house_in(l.0, true) {
            let want = super::bay::due(crate::civ::arch::ANDROID_FACTORY, self.land.towns[w.0 as usize].lots[w.1 as usize].order.tier);
            let least = 2 + (self.land.towns[w.0 as usize].lots[w.1 as usize].order.tier >= 2) as u8;
            for _ in 0..2 {
                let there = self.lots[&w].stock.iter().filter(|s| s.lump.is_some()).count();
                let best = self.lots[&l].stock.iter().filter_map(|s| s.lump.as_deref().copied()).filter(|x| x.limb.grade >= least).max_by(|a, b| a.worth().total_cmp(&b.worth()));
                let Some(x) = best.filter(|_| there < want) else { break };
                let price = self.asks_for(l, &x) * 0.8;
                if self.till(w) < price * 3.0 {
                    break;
                }
                let n = self.from_the_till(w, price);
                self.into_the_till(l, n);
                self.out_of_stock(l, &x);
                self.shelve(w, Stack::part(x));
            }
        }
        // ---- by the cart-load, from wherever else things come to an end
        let have = self.lots[&l].stock.iter().filter(|s| s.lump.is_some()).count();
        for _ in 0..((due.saturating_sub(have) + 2) / 3).min(4) {
            let (seed, wealth) = (self.seed, self.land.towns[l.0 as usize].wealth);
            let Some(f) = self.lots.get_mut(&l) else { return };
            let x = super::bay::next_in(seed, l, f, o.culture, 0.5 * (wealth + o.tier as f32), false);
            let price = x.all().map(resale).sum::<f32>() * GIVES;
            if self.till(l) < price * 2.0 {
                break;
            }
            self.from_the_till(l, price);
            self.kept_or_not(l, x);
        }
        // ---- somebody for a lamp, if there is one that nobody is in; and somebody for a till
        self.one_for_the_town(l, &mut r);
        self.one_for_a_house(l, &mut r);
        // ---- and the tickets on the shelves are written again
        for id in self.on_the_shelves(l) {
            if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
                d.price = d.price.map(|x| (x * 0.985).round().max(LEAST));
            }
        }
    }
    /// The town has bought a head: it sees to a light from now on, or minds a crossing, or tells people the way.
    fn one_for_the_town(&mut self, l: Place, r: &mut Rng) {
        if !r.chance(0.14) {
            return;
        }
        let land = self.land.clone();
        let t = &land.towns[l.0 as usize];
        let free: Vec<berths::Place> = self.places_outside(l.0).iter().filter(|q| berths::trade_of(q.kind).is_some_and(|t| t.work()) && self.whoever_is_in(q.prop).iter().all(|o| o.0 != q.place)).copied().collect();
        if free.is_empty() {
            return;
        }
        let s = free[r.below(free.len())];
        let Some((id, price)) = self.one_that_will_do(l) else { return };
        if self.towns[l.0 as usize].treasury < price * 5.0 + 60.0 {
            return;
        }
        // (from one of the town's pockets into another, where the yard is the town's)
        self.towns[l.0 as usize].treasury -= price;
        self.into_the_till(l, price);
        let hall = (0..t.lots.len() as u16).map(|i| (l.0, i)).filter(|k| self.land.stands(*k) && self.lots.contains_key(k)).min_by_key(|k| if self.arch(*k) == TOWN_HALL { 0 } else if civic(self.arch(*k)) { 1 } else { 2 });
        self.is_put_to_use(id, hall, s);
    }
    /// The cheapest on the shelves that is on, and can still see: that is what one asks for who wants one for a post.
    fn one_that_will_do(&self, l: Place) -> Option<(Id, f32)> {
        self.on_the_shelves(l).into_iter().filter(|i| !self.live.contains(i) && self.p(*i).droid.as_ref().is_some_and(|d| d.on && d.head.grade >= 2)).filter_map(|i| Some((i, self.head_price(l, i)?))).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// Some shop or office has a place for one as well, and nobody in it: behind the till, in the terminal, beside the door. It comes out of what
    /// they have taken. (One has to have been in a house to know that, so it is one house a night that anybody thinks of.)
    fn one_for_a_house(&mut self, l: Place, r: &mut Rng) {
        if !r.chance(0.16) {
            return;
        }
        let some: Vec<Place> = (0..self.land.towns[l.0 as usize].lots.len() as u16).map(|i| (l.0, i)).filter(|k| *k != l && self.land.stands(*k) && self.lots.get(k).is_some_and(|f| !f.staff.is_empty() && ARCHES[f.trade as usize].cat != Cat::Home)).collect();
        let Some((id, price)) = self.one_that_will_do(l).filter(|_| !some.is_empty()) else { return };
        let to = some[r.below(some.len())];
        if self.till(to) < price * 2.5 + 30.0 {
            return;
        }
        let Some(s) = self.free_place(to, |k| berths::trade_of(k).is_some_and(|t| t.work())) else { return };
        let n = self.from_the_till(to, price);
        self.into_the_till(l, n);
        self.is_put_to_use(id, Some(to), s);
    }
    /// Off the shelf, and into whatever it is, for good, as far as anybody has thought about it.
    fn is_put_to_use(&mut self, id: Id, hall: Option<Place>, s: berths::Place) {
        let now = self.clock.t;
        let q = &mut self.people[id as usize];
        q.home = hall.map(|h| Post { town: h.0, lot: h.1, spot: u16::MAX }).or(q.home);
        q.need.purpose = (q.need.purpose + 0.3).min(1.0);
        q.mood.surprise = 0.6;
        let d = q.droid.as_deref_mut().expect("it was on a shelf");
        (d.owner, d.firm, d.price) = (0, hall, None);
        d.dread = (d.dread - 0.1).max(0.0);
        d.remember(Past { when: now, what: Change::Sold, seat: None, limb: None, by: 0 });
        self.sits_in(id, 0, &s);
    }

    // ------------------------------------------------------------- the heap, and those who live off it

    /// Is there a heap one could go through, for somebody who has nothing better?
    pub(super) fn heap_for(&self, id: Id) -> Option<Place> {
        let q = self.p(id);
        if q.made() || !q.adult(&self.clock) || q.class() > 1 || !matches!(q.role, Role::None | Role::Beggar | Role::Wanderer) || !crate::droid::book::MAKERS.contains(&self.land.towns[q.town as usize].culture) {
            return None;
        }
        // (some do, and some would not be seen there)
        if crate::rng::hash01(self.seed ^ id as u64, &[0x91EA, self.clock.day() / 3]) > 0.55 {
            return None;
        }
        self.house_in(q.town, false)
    }
    /// So many hours of going through it, by hand: wire, a spring, a cell with something left in it; and once in a while something that
    /// the yard had not noticed was still good.
    pub(super) fn gleaned(&mut self, id: Id, l: Place, hours: f32) {
        let mut r = daily(self, 0x61EA, id as i64);
        let n = (hours * r.range(1.0, 3.0)).round() as u16;
        if n > 0 {
            let got = self.towns[l.0 as usize].market.sell(SCRAP, n as f32);
            self.people[id as usize].coins += got;
        }
        let q = &mut self.people[id as usize];
        q.need.wash = (q.need.wash - 0.12 * hours).max(0.0);
        q.mood.disgust = (q.mood.disgust + 0.08).min(1.0);
        if !r.chance(0.09 * hours) {
            return;
        }
        // (it is the yard's, strictly speaking. They give the watchman something)
        let v: Vec<Lump> = self.lots.get(&l).map_or(vec![], |f| f.stock.iter().filter_map(|s| s.lump.as_deref().copied()).filter(|x| x.limb.grade <= 2 && x.limb.seat != Seat::Torso).collect());
        if v.is_empty() || self.p(id).bag.slots.iter().all(|s| s.is_some()) {
            return;
        }
        let x = v[r.below(v.len())];
        let tip = 1.0f32.min(self.p(id).coins);
        self.people[id as usize].coins -= tip;
        self.into_the_till(l, tip);
        self.out_of_stock(l, &x);
        let _ = self.people[id as usize].bag.add(Stack::part(x));
    }
    /// The dead of the last day who were made, wherever they lie: what is still on them is worth something to somebody. (Once a night,
    /// for the whole world.)
    pub(super) fn gather_the_fallen(&mut self) {
        let now = self.clock.t;
        let v: Vec<Id> = self.people.iter().skip(2).filter(|q| q.died.is_some_and(|t| now - t < 4.0 * DAY) && q.droid.as_ref().is_some_and(|d| d.torso.is_some()) && !self.live.contains(&q.id)).map(|q| q.id).collect();
        for id in v {
            let Some(l) = self.house_in(self.p(id).town, false) else { continue };
            // (whole, as they lay there, and dark: there is a rail for that)
            if let Some(d) = self.people[id as usize].droid.as_deref().filter(|d| d.head.grade > 0 || d.torso.is_some()).cloned() {
                let dark = crate::droid::Droid { on: false, price: None, owner: 0, firm: None, berth: Berth::Free, head: Limb { soul: 0, ..d.head }, ..d };
                if self.arch(l) == RECYCLER && self.is_handed_in(super::mill::What::Husk(Box::new(dark)), 0, l, None) {
                    if let Some(d) = self.people[id as usize].droid.as_deref_mut() { (d.torso, d.limbs) = (None, [None; 4]) }
                    self.people[id as usize].refitted();
                    continue;
                }
            }
            let mut got = vec![];
            if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
                for s in Seat::LIMBS.into_iter().chain([Seat::Torso]) {
                    got.extend(d.take(s));
                }
                if d.head.grade > 0 {
                    // (wiped, and only a thing)
                    got.push(Lump::from(Limb { soul: 0, ..d.head }));
                }
            }
            self.people[id as usize].refitted();
            for x in got {
                self.kept_or_not(l, x);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------- what one sees and does there

/// How fast the belts go, metres a second: the bars on them and whatever lies between those.
const SPEED: f32 = 12.0 / 32.0 / 2.0;
/// How steep the climbing one is, and how far it goes along the ground from its middle.
const RISE: f32 = 0.554;
const REACH: f32 = 1.42;
/// Where on it things are laid that are to go up: far enough from the end of it that nothing hangs over.
const FOOT: f32 = -0.95;

/// How high the top of a belt is, so far along it from its middle, over what it stands on.
fn height_on(kind: u16, x: f32) -> Option<f32> {
    match kind { p::CONVEYOR => Some(0.68), p::CLIMBING_BELT => Some(1.0625 + RISE * x + 0.05), _ => None }
}
/// Where it is over with it.
fn last(kind: u16) -> f32 {
    if kind == p::CLIMBING_BELT { REACH - 0.03 } else { 1.50 }
}
/// Does something that has the lowest of it at that place, seen from a belt that lies along x, lie on it? `long` is how far it reaches
/// from its middle: what lies along a slope has one end of it lower than the belt is under the middle, and what is broad lies on the bar
/// ahead of it as well, and so a little higher.
fn on_belt(kind: u16, at: Vec3, long: f32) -> bool {
    let Some(top) = height_on(kind, at.x) else { return false };
    let (end, low, high) = if kind == p::CLIMBING_BELT { (REACH + 0.1, 0.10 + 0.5 * long, 0.12 + (0.6 * long).min(0.15)) } else { (1.53, 0.10, 0.12) };
    at.x.abs() < end && at.z.abs() < 0.46 && (top - low..top + high).contains(&at.y)
}
/// What lies on a belt lies between two of its bars, and those are of rubber. It does not roll about there for long, however round it is, and as soon
/// as it has come to rest it goes where the belt goes. True, when it has.
fn settles(vel: &mut Vec3, spin: &mut Vec3, dt: f32) -> bool {
    let k = (-9.0 * dt).exp();
    (*vel, *spin) = (*vel * k, *spin * k);
    vel.length() < 0.6 && spin.length() < 3.0
}
/// And has it fallen into the mouth of the press, as far down as the rollers?
fn in_the_mouth(at: Vec3) -> bool {
    at.x.abs() < 1.05 && (-1.0..1.0).contains(&at.z) && (1.45..2.35).contains(&at.y)
}
/// Is it going?
fn goes_round(q: &Prop) -> bool {
    q.fill > 0.5 || q.fill == GOING
}
/// What there is of a belt, or of the press, for something to lie on and to knock against: boxes, in the world. A belt has a bed, and two
/// cheeks that keep things on it; and the press is open at the top, or nothing would go in. (To whoever walks about there they are as
/// solid as they are large.) `time`: seconds, by the clock that the belts go by.
pub(super) fn bed_of(q: &Prop, time: f32) -> Option<Vec<[f32; 6]>> {
    let mut v: Vec<[f32; 6]> = vec![];
    match q.kind {
        p::CONVEYOR => {
            let top = height_on(q.kind, 0.0)?;
            v.push([-1.50, top - 0.14, -0.40, 1.50, top, 0.40]);
            v.extend([-0.40, 0.34].map(|z| [-1.50, top, z, 1.50, top + 0.12, z + 0.06]));
        }
        p::CLIMBING_BELT => {
            // from bar to bar it is a step, and the steps go up with it: whatever is round sits in the corner of one, and does not roll down again
            let w = 2.0 * REACH / 12.0;
            let along = if goes_round(q) { (time * SPEED) % w } else { 0.0 };
            for i in -1..12 {
                let x = w * i as f32 - REACH + along;
                let (a, b) = (x.max(-REACH), (x + w).min(REACH));
                if b - a < 0.01 {
                    continue;
                }
                let top = height_on(q.kind, x + w * 0.5)?;
                v.push([a, top - 0.20, -0.40, b, top, 0.40]);
                v.extend([-0.40, 0.34].map(|z| [a, top, z, b, top + 0.16, z + 0.06]));
            }
            // (and there is a plate across the foot of it)
            v.push([-REACH - 0.07, 0.10, -0.36, -REACH - 0.02, 0.62, 0.36]);
        }
        p::CRUSHER => {
            v.push([-1.16, 0.0, -0.76, 1.16, 1.66, 0.88]);
            for k in 0..3 {
                // the hopper: four walls, each leaning away from the others
                let (y, out) = (1.66 + 0.27 * k as f32, 0.10 * k as f32);
                let (x, front, back) = (0.90 + out, -0.46 - out, 0.64 + out);
                v.push([-x - 0.14, y, front - 0.14, -x, y + 0.27, back + 0.14]);
                v.push([x, y, front - 0.14, x + 0.14, y + 0.27, back + 0.14]);
                v.push([-x, y, front - 0.14, x, y + 0.27, front]);
                v.push([-x, y, back, x, y + 0.27, back + 0.14]);
            }
        }
        _ => return None,
    }
    let (turn, at) = (Quat::from_rotation_y(q.yaw), Vec3::from(q.pos));
    let (s, c) = (q.yaw.sin().abs(), q.yaw.cos().abs());
    Some(v.into_iter().map(|b| {
        let (lo, hi) = (Vec3::new(b[0], b[1], b[2]), Vec3::new(b[3], b[4], b[5]));
        let (mid, h) = (at + turn * ((lo + hi) * 0.5), (hi - lo) * 0.5);
        let h = Vec3::new(h.x * c + h.z * s, h.y, h.x * s + h.z * c);
        let (lo, hi) = (mid - h, mid + h);
        [lo.x, lo.y, lo.z, hi.x, hi.y, hi.z]
    }).collect())
}

impl Stage {
    /// What there is to be had at a yard: every part, with what is asked for it, and everybody on its shelves.
    pub fn yard_of(&self, l: Place) -> Yard {
        let parts: Vec<(Lump, f32)> = self.soc.lots.get(&l).map(|f| f.stock.iter().filter_map(|s| s.lump.as_deref().copied()).map(|x| (x, self.soc.asks_for(l, &x))).collect()).unwrap_or_default();
        let mut heads: Vec<(Id, f32)> = self.soc.on_the_shelves(l).into_iter().filter_map(|id| Some((id, self.soc.head_price(l, id)?))).collect();
        heads.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        let mine = self.soc.p(PLAYER).bag.slots.iter().enumerate().filter_map(|(i, s)| Some((i, s.as_ref().filter(|s| !s.locked())?.lump.as_deref()?))).map(|(i, x)| (i, self.soc.gives_for(l, x))).collect();
        Yard { parts, heads, pays: GIVES, mine }
    }
    /// One of its parts, for what is asked for it; or, counting on past the last of those, somebody off the shelves.
    pub fn take_from_yard(&mut self, by: Id, l: Place, i: usize) -> Result<(), String> {
        let y = self.yard_of(l);
        let Some((x, price)) = y.parts.get(i).copied() else {
            return match i.checked_sub(y.parts.len()).and_then(|k| y.heads.get(k)) { Some((id, _)) => self.buy_droid(by, l, Wanted::Standing(*id)).map(|_| ()), None => Err("Somebody else has had it.".into()) };
        };
        if self.soc.p(by).coins < price {
            return Err(format!("They want \u{a4}{price:.2} for it, and you have not got that."));
        }
        if self.soc.p_mut(by).bag.add(Stack::part(x)).is_some() {
            return Err("There is no room left in the bag.".into());
        }
        self.soc.out_of_stock(l, &x);
        self.soc.p_mut(by).coins -= price;
        self.soc.into_the_till(l, price);
        let at = if by == PLAYER { self.you.pos } else { self.soc.p(by).at.into() };
        self.events.push(Event::Sound { name: "coin", at: at + Vec3::Y, loud: 0.4 });
        self.rings_up(at);
        Ok(())
    }
    /// What a yard gives for a part, and it is gone.
    pub fn scrap_part(&mut self, by: Id, l: Place, slot: usize) -> Result<f32, String> {
        let Some(x) = self.soc.p(by).bag.slots.get(slot).and_then(|s| s.as_ref()).filter(|s| !s.locked()).and_then(|s| s.lump.as_deref().copied()) else { return Err("They do not take that.".into()) };
        let v = self.soc.gives_for(l, &x);
        if self.soc.till(l) < v {
            return Err("There is not that much in the till today.".into());
        }
        self.soc.p_mut(by).bag.slots[slot] = None;
        let n = self.soc.from_the_till(l, v);
        self.soc.p_mut(by).coins += n;
        self.soc.kept_or_not(l, x);
        let at = if by == PLAYER { self.you.pos } else { self.soc.p(by).at.into() };
        self.events.push(Event::Sound { name: "coin", at: at + Vec3::Y, loud: 0.4 });
        self.rings_up(at);
        Ok(n)
    }
    /// And for the whole of somebody, all the way down. That is the end of them, as soon as it is their turn.
    pub fn scrap_droid(&mut self, by: Id, l: Place, id: Id) -> Result<f32, String> {
        self.over_the_counter(by, l, id, Some(super::mill::Fate::Jaw))
    }
    /// Over the counter, whoever it is, for what is counted out for them. `wish` is what has been ticked on the form, if anything has: what is to become of them. They walk to
    /// the mark on the floor by themselves, if they walk; and from there on it takes its time, and one can stand at the window and see it.
    pub fn over_the_counter(&mut self, by: Id, l: Place, id: Id, wish: Option<super::mill::Fate>) -> Result<f32, String> {
        self.may_touch(by, id)?;
        let q = self.soc.p(id);
        let Some(d) = q.droid.as_deref() else { return Err("They do not take that.".into()) };
        if self.soc.being_seen_to(id, None) {
            return Err(format!("They have {} on the bench.", q.given));
        }
        if matches!(d.berth, Berth::Line(_)) {
            return Err(format!("They have {} already.", q.given));
        }
        let v: f32 = d.all().map(|(_, x)| self.soc.gives_for(l, &Lump::from(Limb { soul: 0, ..*x }))).sum();
        if self.soc.till(l) < v {
            return Err("There is not that much in the till today.".into());
        }
        let (given, owner, awake) = (q.given.clone(), self.soc.says_mine(id), d.on && d.boot <= 0.0);
        let (owned, whole, before) = (d.owned(), d.go() != crate::droid::Go::Not, self.soc.p(by).coins);
        let mut seen = self.onlookers(&[by, id]);
        seen.retain(|w| *w != by && *w != id);
        let down = wish.is_some_and(super::mill::Fate::down);
        if awake && down {
            // (they are told, or they are not; they can read the form upside down)
            self.soc.seen_from_the_shelves(l, id, by);
        }
        // the ticket for them, if they were in somebody's bag
        for s in &mut self.soc.p_mut(by).bag.slots {
            if s.as_ref().and_then(|s| s.lump.as_ref()).is_some_and(|x| x.limb.soul == id) {
                *s = None;
            }
        }
        let at: Vec3 = self.get(id).map_or(self.you.pos, |a| a.pos);
        // (what they have to say to that. It is asked first: afterwards they think otherwise)
        let mut r = self.rng.fork("counter");
        let answers = super::gloat::hands_over(&self.soc, by, id, &mut r).and_then(|t| t.1).filter(|_| awake);
        // (the books go by where they are, and that is where they stand just now, or in whose hands)
        if let Some((at, y)) = self.get(id).map(|a| (a.pos, a.yaw)) {
            let q = self.soc.p_mut(id);
            (q.at, q.yaw) = (at.into(), y);
        }
        self.soc.is_handed_over(id, by, l, wish);
        let n = self.soc.p(by).coins - before;
        self.refit(id);
        let now = self.soc.clock.t;
        let town = self.soc.p(by).town;
        self.events.push(Event::Sound { name: "coin", at: at + Vec3::Y, loud: 0.4 });
        self.rings_up(at);
        // ---- it was somebody else's
        if owned && owner != by && owner != 0 {
            if by == PLAYER {
                self.caught(owner, v * 2.0);
            } else {
                self.soc.wrong(Deed::Stole, by, owner, -0.8, at.into(), &seen);
            }
        }
        for w in seen {
            let (made, soft) = (self.soc.p(w).made(), self.soc.minds_for(w, id));
            if down && (made || soft > 0.6) {
                self.soc.hear(w, &unmade(by, id, town, now), by);
            }
            if let Some(a) = self.get_mut(w) {
                a.feel("fear", if made { if down { 0.7 } else { 0.4 } } else { 0.15 });
                a.feel("disgust", 0.3 * soft);
            }
        }
        if let Some(a) = self.get_mut(id).filter(|_| awake) {
            a.feel("fear", if down { 0.9 } else { 0.6 });
            a.feel("surprise", 0.5);
        }
        let long = answers.as_ref().map_or(0.6, |t| 1.6 + 0.052 * t.len() as f32);
        if let Some(text) = answers {
            self.mail.push((id, Msg::Later { from: by, text, secs: 0.7 }));
        }
        self.the_clerk_says(l, by, true, Some(id), long + 0.8);
        if by == PLAYER {
            let where_ = if whole { "goes and stands on the mark" } else { "is set down on the lip of the hatch, facing out" };
            self.toast(Tone::Harm, format!("They count out \u{a4}{n:.2}. {given} {where_}."));
        }
        Ok(n)
    }
    /// There is nothing left of them to be seen.
    pub(in crate::life) fn gone_for_good(&mut self, id: Id) {
        if let Some(i) = self.at.remove(&id) {
            if let Some(a) = self.live[i].take() {
                if a.bound != Bound::Free {
                    self.bonds.remove(&id);
                }
            }
        }
        self.soc.live.remove(&id);
        self.events.push(Event::Died { who: id });
    }

    /// The belts, and the press at the end of them. Whatever lies on one goes where it goes, whoever put it there and whatever it is; and
    /// what comes over the top falls in.
    pub(super) fn belts(&mut self, dt: f32) {
        self.belt_t -= dt;
        if self.belt_t <= 0.0 {
            self.belt_t = 1.5;
            self.moving = self.about(self.you.pos, 52.0, 26.0, |q| matches!(q.kind, p::CONVEYOR | p::CLIMBING_BELT | p::CRUSHER));
        }
        if self.moving.is_empty() {
            return;
        }
        let moving = std::mem::take(&mut self.moving);
        self.load_up(&moving);
        let press: Vec<&Prop> = moving.iter().filter(|q| q.kind == p::CRUSHER).collect();
        let on = |q: &Prop| goes_round(q);
        // (whichever way it was built, it runs towards the press, if there is one)
        let run = |q: &Prop| Quat::from_rotation_y(q.yaw) * Vec3::X;
        // (what it does to anything that lies on it: along, and up with the slope; or over the end)
        let goes = |q: &Prop, at: Vec3, long: f32| {
            let turn = Quat::from_rotation_y(-q.yaw);
            let from = turn * (at - Vec3::from(q.pos));
            if !on_belt(q.kind, from, long) {
                return None;
            }
            let x = from.x + SPEED * dt;
            Some(if x > last(q.kind) {
                let to = at + run(q) * (SPEED * dt + 0.06) + Vec3::Y * 0.03;
                (to - at, Some(over_the_end(to, run(q), &press)))
            } else {
                let rise = height_on(q.kind, x).unwrap_or(0.0) - height_on(q.kind, from.x).unwrap_or(0.0);
                (run(q) * SPEED * dt + Vec3::Y * rise, None)
            })
        };
        // ---- what is only a thing
        let mut eaten: Vec<u32> = vec![];
        for t in &mut self.things {
            let part = t.stack.lump.as_ref().map(|l| l.bulk().1.max_element());
            for q in moving.iter().filter(|q| q.kind != p::CRUSHER && on(q)) {
                if part.is_none() {
                    // (a handful of something has no corners to lie on, and falls through a table: it is caught as it goes by)
                    let from = Quat::from_rotation_y(-q.yaw) * (t.pos - Vec3::from(q.pos));
                    match height_on(q.kind, from.x) {
                        Some(top) if from.x.abs() < REACH && from.z.abs() < 0.42 && (top - 0.45..top + 0.12).contains(&from.y) => (t.pos.y, t.vel, t.rest) = (q.pos[1] + top, Vec3::ZERO, true),
                        _ => {}
                    }
                }
                let Some((by, over)) = goes(q, t.pos, part.unwrap_or(0.1)) else { continue };
                t.pos += by;
                if let Some(v) = over {
                    (t.vel, t.rest, t.still) = (v, false, 0.0);
                } else if !t.rest && part.is_some() && t.turn.is_some() && settles(&mut t.vel, &mut t.spin, dt) {
                    (t.rest, t.still) = (true, 0.0);
                }
                break;
            }
            // (what people tell each other stories about it spits out again)
            if t.stack.piece.is_none_or(|w| w.story == 0) && press.iter().any(|q| on(q) && in_the_mouth(Quat::from_rotation_y(-q.yaw) * (t.pos - Vec3::from(q.pos)))) {
                eaten.push(t.id);
            }
        }
        for id in eaten {
            let Some(k) = self.things.iter().position(|t| t.id == id) else { continue };
            let t = self.things.swap_remove(k);
            self.into_the_jaws(t.pos);
            let Some(l) = self.soc.land.lot_at(t.pos.x.floor() as i32, t.pos.z.floor() as i32) else { continue };
            match t.stack.lump {
                Some(x) => self.soc.pressed(l, &x),
                None => if let Some(f) = self.soc.lots.get_mut(&l) { f.stock.give(SCRAP, 1) },
            }
        }
        // ---- and whoever has nothing to get off it with
        let lying: Vec<(Id, Vec3, f32)> = self.live.iter().flatten().filter(|a| a.put && !a.anchored && a.go == Go::Not).map(|a| (a.id, a.pos, a.lay.as_ref().map_or(0.2, |l| l.stone.reach() * 0.6))).collect();
        for (id, pos, long) in lying {
            let up = moving.iter().filter(|q| q.kind != p::CRUSHER && on(q)).find_map(|q| Some((goes(q, pos, long)?, (q.kind == p::CLIMBING_BELT).then(|| run(q)))));
            if let Some(((by, over), up)) = up {
                if let Some(a) = self.get_mut(id) {
                    a.taken_along(by);
                    match (over, up) {
                        (Some(v), _) => a.vel = v,
                        (None, Some(up)) => a.held_by_the_bars(up, dt),
                        _ => {}
                    }
                    // it can see where it is going
                    a.feel("fear", 0.5 * dt);
                }
            }
            let Some(at) = self.get(id).map(|a| a.pos) else { continue };
            if press.iter().any(|q| on(q) && in_the_mouth(Quat::from_rotation_y(-q.yaw) * (at - Vec3::from(q.pos)))) {
                let l = self.soc.land.lot_at(at.x.floor() as i32, at.z.floor() as i32).unwrap_or((self.soc.p(id).town, 0));
                // whose hand was it? (The belt takes a quarter of a minute, and nobody else has touched them since)
                let by = self.get(id).and_then(|a| a.lay.as_ref()).filter(|l| l.t < 60.0).map_or(0, |l| l.by);
                self.into_the_jaws(at);
                self.put_into_it(id, l, by);
            }
        }
        self.moving = moving;
    }
    /// Somebody has gone into the press. If it was somebody's hand that put them there, or on the belt that goes there, then that is who it was:
    /// they know it, and so does whoever was looking.
    fn put_into_it(&mut self, id: Id, l: Place, by: Id) {
        let mut seen = if by != 0 { self.onlookers(&[by, id]) } else { vec![] };
        seen.retain(|w| *w != by && *w != id);
        self.soc.under_the_press(id, l, by, &seen);
        if self.soc.p(id).alive() {
            return;
        }
        self.gone_for_good(id);
        if by != 0 {
            let when = self.soc.clock.t;
            self.soc.p_mut(by).remember(Memory { act: Deed::Killed, feel: -0.6, note: "the press".into(), ..unmade(by, id, l.0, when) });
        }
        for w in seen {
            let (made, soft) = (self.soc.p(w).made(), self.soc.minds_for(w, id));
            if let Some(a) = self.get_mut(w) {
                a.feel("fear", if made { 0.8 } else { 0.2 });
                a.feel("disgust", 0.5 * soft);
            }
        }
    }
    /// Whatever somebody has sent up is lifted onto the foot of it.
    fn load_up(&mut self, moving: &[Prop]) {
        if self.soc.works.belt.is_empty() {
            return;
        }
        for q in moving.iter().filter(|q| q.kind == p::CLIMBING_BELT) {
            let Some(l) = self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32) else { continue };
            // (one at a time. There is somebody who sees to that)
            let turn = Quat::from_rotation_y(-q.yaw);
            let busy = |at: Vec3| { let at = turn * (at - Vec3::from(q.pos)); on_belt(q.kind, at, 0.8) && at.x < FOOT + 0.8 };
            if self.things.iter().any(|t| busy(t.pos)) || self.live.iter().flatten().any(|a| a.put && !a.anchored && busy(a.pos)) {
                continue;
            }
            let Some(k) = self.soc.works.belt.iter().position(|b| b.0 == l) else { continue };
            let foot = Vec3::from(q.pos) + Quat::from_rotation_y(q.yaw) * Vec3::new(FOOT, height_on(q.kind, FOOT).unwrap_or(0.6) + 0.06, 0.0);
            match self.soc.works.belt.remove(k).1 {
                Load::Part(x) => {
                    let owner = self.soc.lots.get(&l).map_or(0, |f| f.owner);
                    self.drop_at(Stack { owner, ..Stack::part(x) }, foot, Vec3::ZERO);
                    // laid along it, more or less, as anybody would lay it who has done it all day
                    if let Some(t) = self.things.last_mut() {
                        let askew = (t.yaw * 3.0).sin() * 0.16;
                        let turn = Quat::from_rotation_y(q.yaw + askew) * Quat::from_rotation_z(RISE.atan() + std::f32::consts::FRAC_PI_2);
                        t.turn = Some((turn, super::tumble::Stone::part(&x).low(turn).abs()));
                    }
                }
                Load::Head(id) => if self.soc.p(id).alive() {
                    self.put_android(id, Berth::Free, foot);
                    if self.get(id).is_none() {
                        self.embody(id);
                    }
                    if let Some(a) = self.get_mut(id) {
                        a.feel("fear", 0.8);
                        a.feel("surprise", 0.7);
                    }
                    // whoever can see it from where they are looks that way
                    let near: Vec<Id> = self.near(foot, 22.0).filter(|s| s.id != id && s.id != PLAYER).map(|s| s.id).collect();
                    for w in near {
                        self.mail.push((w, super::stage::Msg::Look { at: foot, who: id, pull: 1.1 }));
                    }
                },
            }
            self.events.push(Event::Sound { name: "metal", at: foot, loud: 0.6 });
        }
    }
    /// It takes whatever there is of anybody.
    fn into_the_jaws(&mut self, at: Vec3) {
        self.events.push(Event::Sound { name: "crunch", at, loud: 1.0 });
        self.events.push(Event::Sound { name: "metal", at, loud: 0.9 });
        for k in 0..3 {
            self.events.push(Event::Spark { at: at + Vec3::new(k as f32 * 0.14 - 0.14, 0.0, 0.05) });
        }
        self.noises.push(Noise { at, loud: 14.0, by: 0, dire: false, plea: Plea::None });
    }

    /// Somebody goes through a heap of arms and legs with their own hands. It belongs to whoever has the yard, and most of what is in
    /// it nobody would want.
    pub(super) fn through_the_heap(&mut self, q: &Prop) -> String {
        let l = self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32);
        let mut r = Rng::new(hash(self.soc.seed, &[q.id as i64, (self.soc.clock.t / HOUR) as i64, 0x4EA9]));
        let v: Vec<Lump> = l.and_then(|l| self.soc.lots.get(&l)).map_or(vec![], |f| f.stock.iter().filter_map(|s| s.lump.as_deref().copied()).filter(|x| x.limb.grade <= 2 && x.limb.seat != Seat::Torso).collect());
        if v.is_empty() || !r.chance(0.45) {
            return ["You get in up to the elbow. Something in there closes round your finger, and lets go again.", "Wire, and more wire, and a knee. Whatever was any good has been had.", "A hand, a left one. You turn it over, and there is a name scratched into the palm. You put it back."][r.below(3)].into();
        }
        let x = v[r.below(v.len())];
        let owner = l.map_or(0, |_| self.landlord(q.pos[0].floor() as i32, q.pos[2].floor() as i32));
        if self.me().bag.slots.iter().all(|s| s.is_some()) {
            return format!("There is a {} in there. You have nowhere to put it.", x.limb.label());
        }
        if let Some(l) = l {
            self.soc.out_of_stock(l, &x);
        }
        let _ = self.me().bag.add(Stack { owner, ..Stack::part(x) });
        if owner != 0 {
            self.caught(owner, x.worth());
        }
        format!("A {}. It comes out with a jerk, as if somebody had been holding the other end.", x.limb.label())
    }
}

/// Over the end of a belt: down, or, where there is a press, into it. (The last roller turns a good deal faster than the rest.)
fn over_the_end(at: Vec3, run: Vec3, press: &[&Prop]) -> Vec3 {
    let ahead = press.iter().map(|q| Vec3::from(q.pos)).filter(|c| { let d = *c - at; Vec3::new(d.x, 0.0, d.z).length() < 3.2 && d.dot(run) > 0.0 }).min_by(|a, b| (*a - at).length().total_cmp(&(*b - at).length()));
    match ahead {
        Some(c) => {
            // so that it comes down in the middle of the hopper, on the floor of it
            let (up, high) = (1.6f32, (at.y - (c.y + 1.8)).max(0.0));
            let t = (up + (up * up + 2.0 * super::tumble::PULL * high).sqrt()) / super::tumble::PULL;
            let d = Vec3::new(c.x - at.x, 0.0, c.z - at.z);
            d / t.max(0.2) + Vec3::Y * up
        }
        None => run * 0.7,
    }
}

const _: () = assert!(GIVES < MOST && MOST < 0.5 && ASKS > 0.7);

#[cfg(test)]
mod tests {
    use super::super::bay::tests::{both, money, visit};
    use super::super::made::tests::{everyone, in_order};
    use super::super::made::Draft;
    use super::super::works::Which;
    use super::*;
    use crate::droid::Droid;

    fn droid(s: &Society, id: Id) -> &Droid {
        s.p(id).droid.as_deref().expect("somebody who was made")
    }
    /// Somebody new, in the town of that yard, who belongs to somebody there.
    fn of_somebody(s: &mut Society, y: Place, c: Class) -> (Id, Id) {
        let who = s.mortals(y.0 as usize).find(|i| { let q = s.p(*i); *i > PLAYER && q.adult(&s.clock) && q.home.is_some() && q.role != Role::Stock }).expect("somebody with a door of their own");
        let (at, culture) = (s.entry(y), s.land.towns[y.0 as usize].culture);
        let id = s.make_android(&Draft::new(c, Role::Servant, y.0, culture), at);
        s.give_android(id, who);
        if let Some(d) = s.p_mut(id).droid.as_deref_mut() {
            d.govern = 1.0;
        }
        (id, who)
    }

    /// So many seconds of what is under it.
    fn it_goes(s: &mut Society, y: Place, secs: f32) {
        let k = s.mill_at(y).expect("there is a plant under it");
        s.run_mill(k, secs, 1.0);
    }
    /// Only a head any more, and the yard's, on one of the racks in the shop.
    fn on_a_rack(s: &mut Society, y: Place, c: Class) -> Id {
        let (id, _) = of_somebody(s, y, c);
        for q in Seat::LIMBS.into_iter().chain([Seat::Torso]) { s.p_mut(id).droid.as_mut().expect("made").take(q); }
        let d = s.p_mut(id).droid.as_mut().expect("made");
        (d.owner, d.firm) = (0, Some(y));
        s.onto_a_shelf(id, y);
        if !matches!(droid(s, id).berth, Berth::Set(..)) {
            // (there is always room for one more, if somebody else goes)
            s.works.belt.clear();
            let (o, at) = (s.on_the_shelves(y).into_iter().find(|i| *i != id && !s.is_down_there(*i, y)).expect("they are full"), s.entry(y));
            s.free_android(o, 0);
            s.put_android(o, Berth::Free, at);
            s.onto_a_shelf(id, y);
        }
        assert!(matches!(droid(s, id).berth, Berth::Set(..)) && s.on_the_shelves(y).contains(&id), "{:?}", droid(s, id).berth);
        id
    }

    /// Whoever had the papers has the money, and it came out of somebody else's. They are behind the glass from then on, as awake as they came, and know whose hand that was; one limb goes after another, and nobody
    /// has switched anybody off; what is good is hung up, and the head is with the others, with a price on it, and is somebody. One in whom nothing does as it is told any more was not
    /// there when they turned round.
    #[test]
    fn they_are_taken_to_pieces_and_are_still_there() {
        let (mut s, _, y) = both();
        s.towns[y.0 as usize].treasury += 5000.0;
        it_goes(&mut s, y, 1.0);
        let (id, who) = of_somebody(&mut s, y, Class::Nandroid);
        let (had, all, dread) = (s.p(who).coins, money(&s), droid(&s, id).dread);
        let worth = droid(&s, id).worth();
        let n = s.is_handed_over(id, who, y, Some(crate::life::mill::Fate::Apart));
        assert!(n > 3.0 && n < worth * MOST && (s.p(who).coins - had - n).abs() < 0.01 && (money(&s) - all).abs() < 0.05, "{n} for {worth}");
        let d = droid(&s, id);
        assert!(d.owner == 0 && d.firm == Some(y) && d.on && d.dread > dread + 0.1 && s.p(id).mood.fear > 0.3 && s.p(id).role == Role::None);
        assert!(s.p(id).tie(who).is_some_and(|t| t.trust < 0.0) && s.p(id).memory.iter().any(|m| m.act == Deed::Parted && m.by == who));
        in_order(&s);
        let mut seen: Vec<(usize, bool)> = vec![];
        let mut secs = 0;
        while secs < 6000 && !matches!(droid(&s, id).berth, Berth::Set(..)) {
            it_goes(&mut s, y, 1.0);
            secs += 1;
            let d = droid(&s, id);
            let now = (d.all().count(), d.on);
            if seen.last() != Some(&now) { seen.push(now) }
        }
        eprintln!("{secs} seconds, by way of {seen:?}; dread {dread:.2} and then {:.2}", droid(&s, id).dread);
        assert!(seen.len() >= 4 && seen.windows(2).all(|w| w[1].0 < w[0].0) && seen.iter().all(|q| q.1), "{seen:?}");
        let (q, d) = (s.p(id), droid(&s, id));
        assert!(q.alive() && d.all().count() == 1 && d.on && d.price.is_some() && matches!(d.berth, Berth::Set(..)) && s.is_in(id, y) && d.dread > dread + 0.3);
        assert!(q.memory.iter().filter(|m| m.act == Deed::Unlimbed && m.feel < -0.3).count() >= 3);
        assert!(s.on_the_shelves(y).contains(&id) && s.head_price(y, id) == d.price);
        // (some of them hang in the shop, and some on the hooks below it, and some are still on the belt)
        let down = |w: &crate::life::mill::What| matches!(w, crate::life::mill::What::Part(x, _) if x.all().any(|l| l.first == id));
        let theirs = s.lots[&y].stock.iter().filter_map(|x| x.lump.as_deref()).filter(|x| x.all().any(|l| l.first == id)).count() + s.mill(y).expect("there").loads.iter().filter(|l| down(&l.what)).count();
        assert!(theirs >= 3, "{theirs} of the pieces are to be had");
        in_order(&s);
        // ---- and one that nothing holds. It would not go to the belt if it were led there; the others go
        let (id, _) = of_somebody(&mut s, y, Class::Fembot);
        s.p_mut(id).droid.as_mut().expect("made").firm = Some(y);
        s.p_mut(id).droid.as_mut().expect("made").owner = 0;
        s.book_in(y, 0, Held::On(id, Seat::Torso), Ask::Undo, Bill { coins: 0.0, hours: 2.0 });
        assert!(!s.walks_out(id) && s.works.jobs.iter().any(|j| j.has(id)));
        s.p_mut(id).droid.as_mut().expect("made").govern = 0.0;
        assert!(s.walks_out(id) && s.works.jobs.iter().all(|j| !j.has(id)) && droid(&s, id).firm.is_none() && s.p(id).mood.fear >= 0.8);
        let (id, who) = of_somebody(&mut s, y, Class::Fembot);
        s.p_mut(id).droid.as_mut().expect("made").govern = 0.0;
        s.sent_to_the_yard(id, who, y);
        let d = droid(&s, id);
        assert!(d.owner == 0 && d.firm.is_none() && d.whole() && !s.p(id).put() && s.works.jobs.iter().all(|j| !j.has(id)));
        in_order(&s);
    }

    /// Somebody buys a head because it was cheap, or because it said something. It is theirs, and it is somebody; and the shelf has the coins.
    #[test]
    fn buying_a_head_is_buying_somebody() {
        let (mut st, _, y) = visit();
        let id = on_a_rack(&mut st.soc, y, Class::Basic);
        let shelf = st.yard_of(y);
        let (k, price) = shelf.heads.iter().enumerate().find(|(_, h)| h.0 == id).map(|(k, h)| (k, h.1)).expect("on the shelf");
        assert!(price < droid(&st.soc, id).head.worth() && shelf.parts.iter().all(|(x, ask)| *ask >= st.soc.gives_for(y, x) * 1.5));
        st.me().coins = price - 0.5;
        assert!(st.take_from_yard(PLAYER, y, shelf.parts.len() + k).is_err());
        st.me().coins = price + 1.0;
        let (all, chest) = (money(&st.soc), st.soc.towns[y.0 as usize].treasury);
        st.take_from_yard(PLAYER, y, shelf.parts.len() + k).expect("paid for");
        let d = droid(&st.soc, id);
        assert!(d.owner == PLAYER && d.price.is_none() && d.on && d.berth.bearer() == Some(PLAYER) && !st.soc.on_the_shelves(y).contains(&id), "{:?}", d.berth);
        assert!((st.me().coins - 1.0).abs() < 1e-3 && (money(&st.soc) - all).abs() < 0.05 && st.soc.towns[y.0 as usize].treasury > chest);
        assert!(st.soc.p(PLAYER).bag.iter().any(|s| s.locked()), "a ticket for them");
        in_order(&st.soc);
        // ---- a part, over the same counter, and back over it
        let (x, ask) = st.yard_of(y).parts[0];
        st.me().coins = ask;
        st.take_from_yard(PLAYER, y, 0).expect("paid for");
        let slot = st.soc.p(PLAYER).bag.find(|s| s.lump.as_deref() == Some(&x)).expect("in the bag");
        assert!(st.yard_of(y).mine.iter().any(|m| m.0 == slot) && st.yard_of(y).mine.iter().all(|m| !st.soc.p(PLAYER).bag.slots[m.0].as_ref().expect("a part").locked()));
        let back = st.scrap_part(PLAYER, y, slot).expect("they take anything");
        assert!(back < ask * 0.6 && (st.me().coins - back).abs() < 1e-3, "{back} for what was {ask}");
        // (they do not take the ticket for somebody)
        let head = st.soc.p(PLAYER).bag.find(|s| s.locked()).expect("a ticket");
        assert!(st.scrap_part(PLAYER, y, head).is_err() && st.bench_parts(PLAYER, y).iter().all(|o| o.which != Which::Slot(head)));
    }

    /// The whole of somebody, over the counter, for coins, with the last box ticked. That is the end of them, when it has got so far, and whoever was fond of them hears who it was.
    #[test]
    fn somebody_is_sold_for_what_the_pieces_are_worth() {
        let (mut st, _, y) = visit();
        st.soc.towns[y.0 as usize].treasury += 5000.0;
        let (id, friend) = of_somebody(&mut st.soc, y, Class::Fembot);
        assert!(st.scrap_droid(PLAYER, y, id).is_err() && st.soc.p(id).alive(), "they are not the player's to sell");
        let now = st.soc.clock.t;
        for (a, b) in [(id, friend), (friend, id)] {
            let t = st.soc.p_mut(a).tie_mut(b, now);
            (t.like, t.known) = (0.7, 0.8);
        }
        st.soc.give_android(id, PLAYER);
        let (all, worth) = (money(&st.soc), droid(&st.soc, id).worth());
        let n = st.scrap_droid(PLAYER, y, id).expect("the papers are in order");
        assert!(n > 0.0 && n < worth * MOST && (money(&st.soc) - all).abs() < 0.05 && (st.me().coins - n).abs() < 0.01);
        // (it is not the end of them there and then. They stand on the mark, and one can see them through the glass)
        assert!(st.soc.p(id).alive() && matches!(droid(&st.soc, id).berth, Berth::Line(_)) && st.scrap_droid(PLAYER, y, id).is_err());
        for _ in 0..6000 { if !st.soc.p(id).alive() { break } it_goes(&mut st.soc, y, 1.0) }
        assert!(!st.soc.p(id).alive() && everyone(&st.soc).all(|q| q.id != id));
        let q = st.soc.p(friend);
        assert!(q.memory.iter().any(|m| m.act == Deed::Unmade && m.by == PLAYER && m.to == id) && q.tie(PLAYER).is_some_and(|t| t.like < -0.2));
        in_order(&st.soc);
    }

    /// The shelves face that way. When somebody goes up the belt who stood two places off, those who knew them take it harder than those who
    /// did not, and nobody takes it easily; and an arm is only an arm.
    #[test]
    fn what_those_on_the_shelves_see() {
        let (mut s, _, y) = both();
        let v: Vec<Id> = (0..3).map(|_| on_a_rack(&mut s, y, Class::Basic)).collect();
        assert!(v.iter().all(|i| s.on_the_shelves(y).contains(i) && droid(&s, *i).on), "three heads on the shelves");
        let (a, b, c) = (v[0], v[1], v[2]);
        s.p_mut(b).genome = s.p(a).genome.clone();
        let now = s.clock.t;
        for i in &v {
            s.p_mut(*i).ties.clear();
            s.p_mut(*i).mood = Mood::default();
            s.p_mut(*i).droid.as_mut().expect("made").dread = 0.2;
        }
        let t = s.p_mut(a).tie_mut(c, now);
        (t.like, t.known) = (0.8, 0.9);
        // ---- an arm goes up
        s.pressed(y, &Lump::from(Limb::new(Class::Basic, 0, Seat::ArmL, 5)));
        let arm = (s.p(a).mood.fear, droid(&s, a).dread);
        assert!(arm.0 > 0.0 && arm.0 < 0.1);
        // ---- and somebody
        s.under_the_press(c, y, 0, &[]);
        assert!(!s.p(c).alive() && s.p(c).cause == "the press" && !s.towns[y.0 as usize].folk.contains(&c) && !s.on_the_shelves(y).contains(&c));
        let (x, z) = (s.p(a), s.p(b));
        assert!(x.mood.fear > z.mood.fear && z.mood.fear > arm.0 * 2.0 && x.mood.grief > 0.0 && droid(&s, b).dread > arm.1 + 0.01, "{} {} {}", x.mood.fear, z.mood.fear, arm.0);
        assert!([a, b].iter().all(|i| s.p(*i).memory.iter().any(|m| m.act == Deed::Unmade && m.to == c && m.by == 0)));
        in_order(&s);
    }

    /// A belt and the press at the end of it, as far from one another as they have always stood, turned so many quarters. (The yards have something else by now. These are still to be
    /// had, and there are some about in old worlds.)
    fn a_belt_and_a_press(quarters: u8) -> (Prop, Prop) {
        let yaw = quarters as f32 * std::f32::consts::FRAC_PI_2;
        let q = |kind: u16, at: Vec3, yaw: f32| Prop { id: 0, kind, pos: at.into(), yaw, culture: 2, tier: 1, seed: 7, fill: 1.0, owner: 0 };
        (q(p::CLIMBING_BELT, Vec3::Y, yaw), q(p::CRUSHER, Quat::from_rotation_y(yaw) * Vec3::X * 2.6, yaw - std::f32::consts::FRAC_PI_2))
    }

    /// Whichever way the belt lies, and whatever shape the head is that has been thrown on it: there are some as round as a ball, and they do not
    /// lie at the foot of it, rolling, for as long as it goes round.
    #[test]
    fn whoever_it_is_it_goes_up() {
        let mut st = super::super::handle::tests::room();
        let pairs: Vec<(Prop, Prop)> = (0..4).map(a_belt_and_a_press).collect();
        // (one of every model there is)
        let mut ids: Vec<Id> = vec![];
        for q in st.soc.people.iter().skip(20).filter(|q| q.made() && q.alive() && !q.put()) {
            let of = |i: Id| { let d = st.soc.p(i).droid.as_ref().expect("made"); (d.class(), d.model().name) };
            if !ids.iter().any(|i| of(*i) == of(q.id)) { ids.push(q.id) }
        }
        assert!(ids.len() > 12, "{} models", ids.len());
        let (mut most, mut n) = (0.0f32, 0);
        for (k, id) in ids.into_iter().enumerate() {
            let (belt, press) = &pairs[k % pairs.len()];
            let foot = Vec3::new(6.5, 64.0, 6.5);
            let by = foot - Vec3::from(belt.pos);
            let own = [belt, press].map(|q| {
                let at = Vec3::from(q.pos) + by;
                assert!(st.stand_prop(Prop { id: 0, pos: at.into(), fill: 1.0, owner: 0, ..q.clone() }));
                (st.next_prop, at.x.floor() as i32 >> 5, at.z.floor() as i32 >> 5)
            });
            let low = foot + Quat::from_rotation_y(belt.yaw) * Vec3::X * FOOT + Vec3::Y * (height_on(belt.kind, FOOT).expect("it is a belt") + 0.15);
            st.you.pos = foot + Quat::from_rotation_y(belt.yaw) * Vec3::Z * 4.0;
            let name = { let d = st.soc.p(id).droid.as_ref().expect("made"); format!("{:?} {}", d.class(), d.model().name) };
            for q in Seat::LIMBS.into_iter().chain([Seat::Torso]) {
                st.soc.p_mut(id).droid.as_mut().expect("made").take(q);
            }
            st.soc.p_mut(id).refitted();
            st.put_here(id, low);
            st.put_android(id, Berth::Free, low);
            let mut secs = 0.0;
            while st.soc.p(id).alive() && secs < 40.0 {
                st.tick(0.05);
                secs += 0.05;
            }
            assert!(!st.soc.p(id).alive(), "{name} is still at {:?}, on a belt at {:.2}", st.get(id).map(|a| a.pos - foot), belt.yaw);
            (most, n) = (most.max(secs), n + 1);
            for (q, cx, cz) in own {
                st.lift_prop(q, cx, cz).expect("it stood there");
            }
            st.moving.clear();
            st.belt_t = 0.0;
        }
        eprintln!("{n} heads, and the slowest of them took {most:.0} s");
        assert!(most < 22.0, "one of them took {most:.0} s, and it is ten feet");
    }

    /// An arm that is thrown on the belt goes up and falls in, and so does whoever is only a head. What lies beside it does not.
    #[test]
    fn whatever_lies_on_it_goes_in() {
        let (belt, press) = a_belt_and_a_press(3);
        let mut st = super::super::handle::tests::room();
        let foot = Vec3::new(6.5, 64.0, 6.5);
        let by = foot - Vec3::from(belt.pos);
        for q in [&belt, &press] {
            st.stand_prop(Prop { id: 0, pos: (Vec3::from(q.pos) + by).into(), fill: 1.0, owner: 0, ..q.clone() });
        }
        // (laid on it as one lays something down, with nothing of it hanging over the end; and as it happens to fall)
        let run = Quat::from_rotation_y(belt.yaw) * Vec3::X;
        let low = foot + run * FOOT + Vec3::Y * (height_on(belt.kind, FOOT).expect("it is a belt") + 0.15);
        let arm = |n: u32| Stack::part(Lump::from(Limb::new(Class::Basic, 0, Seat::ArmL, n)));
        let side = Quat::from_rotation_y(belt.yaw) * Vec3::Z;
        st.you.pos = foot + side * 4.0;
        st.drop_at(arm(1), low, Vec3::ZERO);
        st.drop_at(arm(2), foot + side * 1.6 + Vec3::Y * 0.3, Vec3::ZERO);
        let there = |st: &Stage, n: u32| st.things.iter().find(|t| t.stack.lump.as_ref().is_some_and(|l| l.limb.seed == n)).map(|t| t.pos);
        let (mut top, mut secs) = (0.0f32, 0.0);
        while let Some(at) = there(&st, 1).filter(|_| secs < 60.0) {
            top = top.max(at.y - 64.0);
            st.tick(0.05);
            secs += 0.05;
        }
        eprintln!("up to {top:.2} m, and it took {secs:.1} s; {belt:?}\n{press:?}");
        assert!(there(&st, 1).is_none() && top > 1.6, "it lies at {:?}", there(&st, 1));
        assert!(there(&st, 2).is_some_and(|at| (at - foot).length() < 2.5));
        // ---- and somebody: whatever sort of head that is, and whatever it has on it
        let mut slow = 0.0f32;
        for k in 0..20 {
            let id = super::super::made::tests::one(&mut st.soc, Class::ALL[(2 + k) % 5]);
            for q in Seat::LIMBS.into_iter().chain([Seat::Torso]) {
                st.soc.p_mut(id).droid.as_mut().expect("made").take(q);
            }
            st.soc.p_mut(id).refitted();
            st.put_here(id, low);
            st.put_android(id, Berth::Free, low);
            let mut fear = 0.0f32;
            let mut secs = 0.0;
            let mut way = vec![];
            while st.soc.p(id).alive() && secs < 60.0 {
                if way.len() as f32 * 5.0 <= secs {
                    way.extend(st.get(id).map(|a| { let v = a.pos - foot; [v.dot(run), v.y, v.dot(side)].map(|v| (v * 100.0).round() / 100.0) }));
                }
                st.tick(0.05);
                secs += 0.05;
                fear = fear.max(st.get(id).map_or(0.0, |a| a.heat.fear));
            }
            slow = slow.max(secs);
            if secs > 20.0 {
                eprintln!("{} ({:?}) took {secs:.1} s: along it, up and to the side, every five seconds {way:?}", st.soc.p(id).name(), Class::ALL[(2 + k) % 5]);
            }
            assert!(!st.soc.p(id).alive() && st.soc.p(id).cause == "the press" && st.get(id).is_none() && fear > 0.3, "{}: after {secs:.1} s it is at {:?}, and was {fear:.2} afraid", st.soc.p(id).name(), st.get(id).map(|a| a.pos));
        }
        eprintln!("twenty heads, and none of them was longer on the way than {slow:.1} s");
        assert!(slow < 30.0, "{slow:.1} s");
        // ---- with the switch thrown nothing goes anywhere
        let mut q = st.about(foot, 1.0, 2.0, |q| q.kind == p::CLIMBING_BELT).pop().expect("the belt");
        super::super::handle::tests::clear(&mut st);
        q.fill = 0.0;
        st.stand_prop(q);
        st.drop_at(arm(3), low, Vec3::ZERO);
        for _ in 0..200 {
            st.tick(0.05);
        }
        assert!(there(&st, 3).is_some_and(|at| (at - low).length() < 1.2));
    }

    /// Nights in the yard: the town has a head for one of its lamps, the works has what was as good as new, the cart has brought more, and what
    /// is paid for is paid for by somebody.
    #[test]
    fn what_goes_out_at_the_gate() {
        let (mut s, w, y) = both();
        s.towns[y.0 as usize].treasury += 3000.0;
        s.lots.get_mut(&w).expect("the works").coins += 2000.0;
        let set = |s: &Society| -> Vec<Id> { everyone(s).filter(|q| q.town == y.0 && matches!(q.droid.as_ref().map(|d| (d.berth, d.torso.is_none())), Some((Berth::Set(..), true))) && !s.is_in(q.id, y)).map(|q| q.id).collect() };
        let was = set(&s);
        for _ in 0..4 { on_a_rack(&mut s, y, Class::Nandroid); }
        // (a good arm among the bad ones, and room for it on the other wall)
        let good = Lump::from(Limb::new(Class::Fembot, 0, Seat::ArmL, 4242));
        s.shelve(y, Stack::part(good));
        for k in 0..12 {
            if let Some(q) = s.lots.get_mut(&w).and_then(|f| f.stock.slots.get_mut(k)) {
                *q = None;
            }
        }
        let had = |s: &Society| s.lots[&y].stock.iter().filter(|x| x.lump.is_some()).count();
        // (a lean week: a good part of what there was is gone, but not that one)
        for q in s.lots.get_mut(&y).into_iter().flat_map(|f| f.stock.slots.iter_mut().skip(20)) {
            if q.as_ref().is_some_and(|x| x.lump.as_deref() != Some(&good)) {
                *q = None;
            }
        }
        let few = had(&s);
        for _ in 0..60 {
            s.clock.t += DAY;
            let all = money(&s);
            s.yard_at_night(y);
            it_goes(&mut s, y, 700.0);
            assert!(money(&s) <= all + 0.05, "coins out of nothing");
        }
        assert!(had(&s) > few && s.lots[&w].stock.iter().any(|x| x.lump.as_deref().is_some_and(|l| l.limb.seed == 4242)), "{few} and then {}", had(&s));
        let new: Vec<Id> = set(&s).into_iter().filter(|i| !was.contains(i)).collect();
        eprintln!("{} of them have been put to use: {:?}", new.len(), new.iter().map(|i| (s.p(*i).name(), s.trade_there(*i), s.lots.get(&droid(&s, *i).firm.unwrap_or_default()).map(|f| f.name.clone()))).collect::<Vec<_>>());
        assert!(!new.is_empty(), "no lamp has got anybody");
        for i in new {
            let (q, d) = (s.p(i), droid(&s, i));
            assert!(d.owner == 0 && d.price.is_none() && d.firm.is_some_and(|l| l != y) && q.home.is_some() && d.on);
            // (and it is a lamp, or a till, and not only somewhere to be)
            assert!(s.trade_there(i).is_some_and(|t| t.work()), "{} does nothing there", q.name());
        }
        in_order(&s);
    }

    /// Some go through it by hand for a living: a few coins for wire, and now and then something that somebody will give more for.
    #[test]
    fn those_who_live_off_the_heap() {
        let (mut s, _, y) = both();
        let who = s.mortals(y.0 as usize).find(|i| *i > PLAYER && s.p(*i).adult(&s.clock) && s.p(*i).role != Role::Stock).expect("somebody");
        s.leave_post(who);
        let q = s.p_mut(who);
        (q.role, q.house, q.coins) = (Role::Beggar, Some(0), 2.0);
        q.bag = super::super::item::Bag::sized(6);
        let days: Vec<bool> = (0..24).map(|_| { s.clock.t += DAY; s.heap_for(who) == Some(y) }).collect();
        assert!(days.iter().any(|d| *d) && days.iter().any(|d| !*d), "{days:?}");
        let (had, coins) = (s.lots[&y].stock.iter().filter(|x| x.lump.is_some()).count(), s.p(who).coins);
        for _ in 0..40 {
            s.clock.t += DAY;
            s.gleaned(who, y, 2.0);
        }
        let got = s.p(who).bag.iter().filter(|x| x.lump.is_some()).count();
        assert!(got > 0 && got <= 6 && s.lots[&y].stock.iter().filter(|x| x.lump.is_some()).count() == had - got, "{got} of {had}");
        assert!(s.p(who).coins > coins && s.p(who).coins < coins + 40.0 * 4.0, "{}", s.p(who).coins);
        // ---- and whoever is on the ground with nobody in them is fetched, sooner or later
        let (id, _) = of_somebody(&mut s, y, Class::Labor);
        let at = s.middle(y.0);
        s.free_android(id, 0);
        s.switch_android(id, false, 0);
        s.put_android(id, Berth::Free, at);
        for _ in 0..80 {
            s.clock.t += DAY;
            if droid(&s, id).firm.is_none() {
                s.yard_at_night(y);
            }
        }
        assert!(droid(&s, id).firm == Some(y), "it still lies in the square");
        // ---- the dead as well, for what is still on them
        let (id, _) = of_somebody(&mut s, y, Class::Basic);
        s.die(id, "a fall", 0);
        s.gather_the_fallen();
        let on_it = s.mill(y).expect("there").loads.iter().any(|l| matches!(&l.what, crate::life::mill::What::Husk(d) if !d.on && d.all().any(|(_, l)| l.first == id)));
        assert!(droid(&s, id).torso.is_none() && on_it, "it hangs with the others");
        in_order(&s);
    }
}
