//! The shop over the scrap works: what is given for a part and what is asked for one, what hangs on the pegs upstairs, who is on the shelves there, and what it all comes to at night.
//!
//! A works buys whatever is brought, by what it is worth, and does not ask. What becomes of whoever is brought is another matter, and has a folder of its own (`mill`): what comes up again
//! from down there comes up here. A head is worth more than the rest, and has somebody in it. There it waits. The town takes one now and then, for a lamp or a till, and now and then somebody
//! buys one who wanted to talk to somebody. When the shelves are full they go down again.
//!
//! A belt is what it looks like, wherever there is one (`Stage::belts`): whatever lies on it is carried along, whoever put it there.

use super::item::{Stack, SCRAP};
use super::live::Bound;
use super::person::{Deed, Id, Memory, Post, Role, PLAYER};
use super::society::Society;
use super::stage::{Event, Stage};
use super::tidings::Tone;
use super::works::{daily, resale, tide, Wanted, Yard, ASKS, GIVES, MOST};
use super::yard::Stuff;
use crate::civ::arch::RECYCLER;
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

/// Something on its way up the belt of an old yard, in a world that is older than the works are: `mill::fitted` carries it over.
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
fn unmade(by: Id, to: Id, place: u16, when: f64) -> Memory {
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
            // (those who hang on the wall down there are not for sale up here; and whoever is a block has a ticket of their own, among the blocks)
            q.at[1] > self.entry(l)[1] - 9.0 && q.droid.as_ref().is_some_and(|d| d.owner == 0 && d.torso.is_none() && d.pressed.is_none() && d.firm.is_none_or(|f| f == l) && matches!(d.berth, Berth::Set(..) | Berth::Free)) && self.land.lot_at(q.at[0].floor() as i32, q.at[2].floor() as i32) == Some(l)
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

    /// What can still be sold is hung up, and what cannot goes down the mouth.
    pub(super) fn kept_or_not(&mut self, l: Place, x: Lump) {
        if x.limb.broken() && x.on.iter().all(|o| o.is_none()) || x.worth() < 0.6 {
            self.is_thrown_away(l, x);
        } else {
            if let Some(f) = self.lots.get_mut(&l) {
                super::bay::shelves(f);
            }
            self.shelve(l, Stack::part(x));
        }
    }
    /// The first place of that sort up there that nobody is in. (The wall of faces down there is another matter: `mill`.)
    fn free_upstairs(&mut self, l: Place, ok: impl Fn(u16) -> bool) -> Option<berths::Place> {
        if !self.land.stands(l) { return None; }
        let street = self.entry(l)[1];
        let all = self.places_in(l);
        all.iter().find(|q| ok(q.kind) && q.at[1] > street - 9.0 && self.whoever_is_in(q.prop).iter().all(|o| o.0 != q.place)).copied()
    }
    /// A place among the others, with its face to the room. If there is none, somebody has to make one.
    pub(super) fn onto_a_shelf(&mut self, id: Id, l: Place) {
        let Some(d) = self.p(id).droid.as_deref() else { return };
        if d.head.broken() || super::bay::for_a_head(d, &self.clock) < LEAST {
            self.is_not_wanted(l, id);
            return;
        }
        let price = super::bay::for_a_head(d, &self.clock);
        let place = self.free_upstairs(l, |k| k == p::HEAD_SHELF).or_else(|| self.free_upstairs(l, |k| matches!(k, p::WAKING_FRAME | p::HEAD_HEAP)));
        let now = self.clock.t;
        let q = &mut self.people[id as usize];
        q.wear = Default::default();
        let d = q.droid.as_deref_mut().expect("just looked");
        (d.owner, d.firm, d.price) = (0, Some(l), Some(price));
        // (it is on. Nobody has gone round and seen to that; and the shelves have current in them, or one could not show them)
        d.charge = d.charge.max(0.5);
        let Some(s) = place else {
            self.is_not_wanted(l, id);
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

    // ------------------------------------------------------------- what is not worth a place

    /// A part is gravel now, in three sorts, and somebody builds something with it.
    pub(super) fn pressed(&mut self, l: Place, x: &Lump) {
        let mass = x.mass();
        if let Some(t) = self.towns.get_mut(l.0 as usize) {
            t.yard.put(Stuff::Metal, mass / 25.0);
        }
        if let Some(f) = self.lots.get_mut(&l) {
            f.stock.give(SCRAP, (mass / 8.0).round().clamp(1.0, 12.0) as u16);
        }
        self.heard_on_the_shelves(l);
    }
    /// Whoever is on the shelves hears it go through the house. One gets used to the sound of it.
    fn heard_on_the_shelves(&mut self, l: Place) {
        for i in self.on_the_shelves(l) {
            if !self.p(i).droid.as_ref().is_some_and(|d| d.on && d.boot <= 0.0) {
                continue;
            }
            let q = &mut self.people[i as usize];
            let k = 0.05 * (0.4 + q.nature().temper.neuro);
            let h = Mood { fear: k, sadness: 0.3 * k, ..Mood::default() };
            for n in Mood::NAMES {
                q.mood.add(n, h.get(n) * 0.6);
            }
            q.need.safety = (q.need.safety - 0.3 * k).max(0.0);
            if let Some(d) = q.droid.as_deref_mut() {
                d.dread = (d.dread + 0.004).min(1.0);
            }
            if self.live.contains(&i) {
                self.works.stirred.push((i, h));
            }
        }
    }
    /// Somebody has had one of them taken to pieces. Whoever was fond of them hears of it, and by whom; whoever had the papers for them was
    /// within their rights, and is thought the less of.
    pub(super) fn unmade_by(&mut self, id: Id, by: Id) {
        let (now, town) = (self.clock.t, self.p(id).town);
        let near: Vec<Id> = self.p(id).ties.iter().filter(|t| t.like > 0.25 && t.who > PLAYER && t.who != by).map(|t| t.who).collect();
        self.nothing_more_for(id);
        self.die(id, "being taken to pieces", 0);
        if by == 0 {
            return;
        }
        for w in near.into_iter().filter(|w| self.p(*w).alive()).collect::<Vec<_>>() {
            let care = self.p(w).tie(id).map_or(0.2, |t| t.like).max(0.1);
            self.lives_through(w, unmade(by, id, town, now));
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
        // ---- somebody for a lamp, if there is one that nobody is in; and somebody for a till. And what has come together downstairs is sold by weight
        if self.has_a_works(l) {
            self.the_town_orders(l, &mut r);
            self.is_sold_by_weight(l);
            self.is_as_the_town_is(l);
        }
        // ---- and the tickets on the shelves are written again
        for id in self.on_the_shelves(l) {
            if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
                d.price = d.price.map(|x| (x * 0.985).round().max(LEAST));
            }
        }
    }
    /// Off the shelf, and into whatever it is, for good, as far as anybody has thought about it.
    pub(super) fn is_put_to_use(&mut self, id: Id, hall: Option<Place>, s: berths::Place) {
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

/// How fast a belt goes, metres a second: the bars on it and whatever lies between those.
const SPEED: f32 = 12.0 / 32.0 / 2.0;
/// How high the top of it is over what it stands on, and how far it goes to either side of its middle.
const TOP: f32 = 0.68;
const REACH: f32 = 1.50;

/// Does something that has the lowest of it at that place, seen from a belt that lies along x, lie on it?
fn on_belt(at: Vec3) -> bool {
    at.x.abs() < REACH + 0.03 && at.z.abs() < 0.46 && (TOP - 0.10..TOP + 0.12).contains(&at.y)
}
/// What lies on a belt lies between two of its bars, and those are of rubber. It does not roll about there for long, however round it is, and as soon
/// as it has come to rest it goes where the belt goes. True, when it has.
fn settles(vel: &mut Vec3, spin: &mut Vec3, dt: f32) -> bool {
    let k = (-9.0 * dt).exp();
    (*vel, *spin) = (*vel * k, *spin * k);
    vel.length() < 0.6 && spin.length() < 3.0
}
/// Is it going?
fn goes_round(q: &Prop) -> bool {
    q.fill > 0.5 || q.fill == GOING
}
/// What there is of a belt for something to lie on and to knock against: boxes, in the world. It has a bed, and two cheeks that keep things on it.
pub(super) fn bed_of(q: &Prop) -> Option<Vec<[f32; 6]>> {
    if q.kind != p::CONVEYOR { return None; }
    let mut v: Vec<[f32; 6]> = vec![[-REACH, TOP - 0.14, -0.40, REACH, TOP, 0.40]];
    v.extend([-0.40, 0.34].map(|z| [-REACH, TOP, z, REACH, TOP + 0.12, z + 0.06]));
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
        Ok(n)
    }
    /// And for the whole of somebody. They stand on the scales, and whoever sold them goes out by the door: what comes after that is not to be seen from up here (`mill::desk`).
    pub fn scrap_droid(&mut self, by: Id, l: Place, id: Id) -> Result<f32, String> {
        let given = self.soc.p(id).given.clone();
        let n = self.is_scrapped(by, l, id, super::mill::desk::Ticks::default(), super::mill::desk::Why::None)?;
        if by == PLAYER {
            self.soc.is_handed_a_ticket(by, l, id);
            self.toast(Tone::Harm, format!("They count out \u{a4}{n:.2}, and give you a slip with a number on it. {given} is told to stand over there."));
        }
        Ok(n)
    }
    /// The same, with whatever has been ticked on the form, and what was written under reasons (`mill::bargain`).
    pub(super) fn is_scrapped(&mut self, by: Id, l: Place, id: Id, ticks: super::mill::desk::Ticks, why: super::mill::desk::Why) -> Result<f32, String> {
        self.may_touch(by, id)?;
        let q = self.soc.p(id);
        if !q.made() { return Err("They do not take that.".into()); }
        if self.soc.being_seen_to(id, None) {
            return Err(format!("They have {} on the bench.", q.given));
        }
        let (owner, owned) = (self.soc.says_mine(id), q.droid.as_deref().is_some_and(|d| d.owned()));
        let mut seen = self.onlookers(&[by, id]);
        seen.retain(|w| *w != by && *w != id);
        // (whoever has no papers for them has the money all the same, and somebody else has something to say about it)
        let thief = owned && owner != by && owner != 0;
        if thief { if let Some(d) = self.soc.p_mut(id).droid.as_deref_mut() { d.owner = by; } }
        let before = self.soc.p(by).coins;
        if self.soc.gives_up(id, by, l, ticks, why).is_none() { return Err("They do not take that.".into()); }
        let n = self.soc.p(by).coins - before;
        // the ticket for them, if they were in somebody's bag
        for s in &mut self.soc.p_mut(by).bag.slots {
            if s.as_ref().and_then(|s| s.lump.as_ref()).is_some_and(|x| x.limb.soul == id) {
                *s = None;
            }
        }
        let at: Vec3 = self.get(id).map_or(self.you.pos, |a| a.pos);
        self.events.push(Event::Sound { name: "coin", at: at + Vec3::Y, loud: 0.4 });
        if thief {
            if by == PLAYER {
                self.caught(owner, n * 2.0);
            } else {
                self.soc.wrong(Deed::Stole, by, owner, -0.8, at.into(), &seen);
            }
        }
        for w in seen {
            let (made, soft) = (self.soc.p(w).made(), self.soc.minds_for(w, id));
            if let Some(a) = self.get_mut(w) {
                a.feel("fear", if made { 0.5 } else { 0.05 });
                a.feel("disgust", 0.2 * soft);
            }
        }
        Ok(n)
    }
    /// There is nothing left of them to be seen.
    fn gone_for_good(&mut self, id: Id) {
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

    /// The belts: whatever lies on one goes where it goes, whoever put it there and whatever it is, and falls off at the end of it.
    pub(super) fn belts(&mut self, dt: f32) {
        self.belt_t -= dt;
        if self.belt_t <= 0.0 {
            self.belt_t = 1.5;
            self.moving = self.about(self.you.pos, 52.0, 26.0, |q| q.kind == p::CONVEYOR);
        }
        if self.moving.is_empty() {
            return;
        }
        let moving = std::mem::take(&mut self.moving);
        let run = |q: &Prop| Quat::from_rotation_y(q.yaw) * Vec3::X;
        let from = |q: &Prop, at: Vec3| Quat::from_rotation_y(-q.yaw) * (at - Vec3::from(q.pos));
        // (what it does to anything that lies on it: along; or over the end, for the last roller turns a good deal faster than the rest)
        let goes = |q: &Prop, at: Vec3| {
            let x = from(q, at);
            on_belt(x).then(|| if x.x + SPEED * dt > REACH { (run(q) * (SPEED * dt + 0.06) + Vec3::Y * 0.03, Some(run(q) * 0.7)) } else { (run(q) * SPEED * dt, None) })
        };
        // ---- what is only a thing
        for t in &mut self.things {
            let part = t.stack.lump.is_some();
            for q in moving.iter().filter(|q| goes_round(q)) {
                let x = from(q, t.pos);
                if !part && x.x.abs() < REACH - 0.08 && x.z.abs() < 0.42 && (TOP - 0.45..TOP + 0.12).contains(&x.y) {
                    // (a handful of something has no corners to lie on, and falls through a table: it is caught as it goes by)
                    (t.pos.y, t.vel, t.rest) = (q.pos[1] + TOP, Vec3::ZERO, true);
                }
                let Some((by, over)) = goes(q, t.pos) else { continue };
                t.pos += by;
                if let Some(v) = over {
                    (t.vel, t.rest, t.still) = (v, false, 0.0);
                } else if !t.rest && part && t.turn.is_some() && settles(&mut t.vel, &mut t.spin, dt) {
                    (t.rest, t.still) = (true, 0.0);
                }
                break;
            }
        }
        // ---- and whoever has nothing to get off it with
        let lying: Vec<(Id, Vec3)> = self.live.iter().flatten().filter(|a| a.put && !a.anchored && a.go == Go::Not).map(|a| (a.id, a.pos)).collect();
        for (id, pos) in lying {
            let Some((by, over)) = moving.iter().filter(|q| goes_round(q)).find_map(|q| goes(q, pos)) else { continue };
            if let Some(a) = self.get_mut(id) {
                a.taken_along(by);
                if let Some(v) = over { a.vel = v; }
                // it can see where it is going
                a.feel("fear", 0.5 * dt);
            }
        }
        self.moving = moving;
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

const _: () = assert!(GIVES < MOST && MOST < 0.5 && ASKS > 0.7);

#[cfg(test)]
mod tests {
    use super::super::bay::tests::{both, money, visit};
    use super::super::made::tests::in_order;
    use super::super::made::Draft;
    use super::super::works::Which;
    use super::*;
    use crate::droid::Droid;
    use crate::life::person::Role;

    fn droid(s: &Society, id: Id) -> &Droid {
        s.p(id).droid.as_deref().expect("somebody who was made")
    }
    fn only_a_head(s: &mut Society, id: Id) {
        for q in Seat::LIMBS.into_iter().chain([Seat::Torso]) {
            s.p_mut(id).droid.as_mut().expect("made").take(q);
        }
        s.p_mut(id).refitted();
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

    /// Whoever had the papers has the money, and it came out of somebody else's. They stand in the hall, and are afraid, and know what for. One in whom nothing does as it is told any more
    /// was not there when they turned round.
    #[test]
    fn whoever_is_brought_in_stands_in_the_hall() {
        let (mut s, _, y) = both();
        s.towns[y.0 as usize].treasury += 5000.0;
        let (id, who) = of_somebody(&mut s, y, Class::Nandroid);
        let (had, all, dread) = (s.p(who).coins, money(&s), droid(&s, id).dread);
        let n = s.sent_to_the_yard(id, who, y);
        let worth = droid(&s, id).worth();
        assert!(n > 3.0 && n < worth * MOST && (s.p(who).coins - had - n).abs() < 0.01 && (money(&s) - all).abs() < 0.05, "{n} for {worth}");
        let d = droid(&s, id);
        assert!(d.owner == 0 && d.firm == Some(y) && d.on && d.dread > dread + 0.1 && s.p(id).mood.fear > 0.3 && s.p(id).role == Role::None);
        assert!(s.p(id).tie(who).is_some_and(|t| t.trust < 0.0) && s.p(id).memory.iter().any(|m| m.act == Deed::Parted && m.by == who));
        assert!(d.berth.line().is_some() && s.p(id).put() && s.being_seen_to(id, None) && s.works.mills.at(y).is_some_and(|m| m.gate.iter().any(|a| a.who == id) && m.lots.iter().any(|t| t.who == id && t.by == who)));
        in_order(&s);
        // ---- and one that nothing holds
        let (id, who) = of_somebody(&mut s, y, Class::Fembot);
        s.p_mut(id).droid.as_mut().expect("made").govern = 0.0;
        s.sent_to_the_yard(id, who, y);
        let d = droid(&s, id);
        assert!(d.owner == 0 && d.firm.is_none() && d.whole() && !s.p(id).put() && s.p(id).mood.fear >= 0.8);
        in_order(&s);
    }

    /// Somebody buys a head because it was cheap, or because it said something. It is theirs, and it is somebody; and the shelf has the coins.
    #[test]
    fn buying_a_head_is_buying_somebody() {
        let (mut st, _, y) = visit();
        let (id, _) = of_somebody(&mut st.soc, y, Class::Basic);
        only_a_head(&mut st.soc, id);
        st.soc.onto_a_shelf(id, y);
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

    /// The whole of somebody, over the counter, for coins. It is not the end of them. They are told to stand over there.
    #[test]
    fn somebody_is_sold_for_what_the_pieces_are_worth() {
        let (mut st, _, y) = visit();
        st.soc.towns[y.0 as usize].treasury += 5000.0;
        let (id, _) = of_somebody(&mut st.soc, y, Class::Fembot);
        assert!(st.scrap_droid(PLAYER, y, id).is_err() && st.soc.p(id).alive(), "they are not the player's to sell");
        st.soc.give_android(id, PLAYER);
        let (all, worth) = (money(&st.soc), droid(&st.soc, id).worth());
        let n = st.scrap_droid(PLAYER, y, id).expect("the papers are in order");
        assert!(n > 0.0 && n < worth * MOST && (money(&st.soc) - all).abs() < 0.05 && (st.me().coins - n).abs() < 0.01);
        assert!(st.soc.p(id).alive() && droid(&st.soc, id).berth.line().is_some() && st.soc.works.mills.at(y).is_some_and(|m| m.gate.iter().any(|a| a.who == id)));
        in_order(&st.soc);
    }

    /// Something goes through the machines that nobody wanted: whoever is on the shelves hears it, and has heard it before.
    #[test]
    fn those_on_the_shelves_hear_it() {
        let (mut s, _, y) = both();
        let v: Vec<Id> = (0..2).map(|_| {
            let (id, _) = of_somebody(&mut s, y, Class::Basic);
            only_a_head(&mut s, id);
            s.onto_a_shelf(id, y);
            id
        }).collect();
        assert!(v.iter().all(|i| s.on_the_shelves(y).contains(i) && droid(&s, *i).on), "two heads on the shelves");
        for i in &v {
            s.p_mut(*i).mood = Mood::default();
            s.p_mut(*i).droid.as_mut().expect("made").dread = 0.2;
        }
        s.pressed(y, &Lump::from(Limb::new(Class::Basic, 0, Seat::ArmL, 5)));
        assert!(v.iter().all(|i| { let q = s.p(*i); q.mood.fear > 0.0 && q.mood.fear < 0.1 && droid(&s, *i).dread > 0.2 }));
        in_order(&s);
    }

    /// Whatever lies on a belt goes along with it and off at the end of it: an arm, a handful of something, somebody who is only a head. What lies beside it does not; and with the switch thrown nothing goes anywhere.
    #[test]
    fn whatever_lies_on_a_belt_goes_along() {
        for turn in 0..4 {
            let mut st = super::super::handle::tests::room();
            let foot = Vec3::new(6.5, 64.0, 6.5);
            let yaw = turn as f32 * std::f32::consts::FRAC_PI_2;
            let (run, side) = (Quat::from_rotation_y(yaw) * Vec3::X, Quat::from_rotation_y(yaw) * Vec3::Z);
            let belt = Prop { id: 0, kind: p::CONVEYOR, pos: foot.into(), yaw, culture: 2, tier: 2, seed: 3, fill: 1.0, owner: 0 };
            assert!(st.stand_prop(belt.clone()));
            st.you.pos = foot + side * 4.0;
            let on = |x: f32| foot + run * x + Vec3::Y * (TOP + 0.10);
            let arm = |n: u32| Stack::part(Lump::from(Limb::new(Class::Basic, 0, Seat::ArmL, n)));
            st.drop_at(arm(1), on(-0.6), Vec3::ZERO);
            st.drop_at(arm(2), foot + side * 1.7 + Vec3::Y * 0.3, Vec3::ZERO);
            let id = super::super::made::tests::one(&mut st.soc, Class::Basic);
            only_a_head(&mut st.soc, id);
            st.put_here(id, on(0.5));
            st.put_android(id, Berth::Free, on(0.5));
            let there = |st: &Stage, n: u32| st.things.iter().find(|t| t.stack.lump.as_ref().is_some_and(|l| l.limb.seed == n)).map(|t| t.pos - foot).expect("it is somewhere");
            let mut fear = 0.0f32;
            for _ in 0..400 {
                st.tick(0.05);
                fear = fear.max(st.get(id).map_or(0.0, |a| a.heat.fear));
            }
            let head = st.get(id).map(|a| a.pos - foot).expect("they are somewhere");
            assert!(there(&st, 1).dot(run) > REACH && there(&st, 1).y < TOP && there(&st, 2).dot(run).abs() < 1.0, "turned {turn}: {:?} {:?}", there(&st, 1), there(&st, 2));
            assert!(head.dot(run) > REACH - 0.2 && head.y < TOP && st.soc.p(id).alive() && fear > 0.05, "turned {turn}: the head is at {head:?}, and was {fear:.2} afraid");
            // ---- with the switch thrown
            let mut q = st.about(foot, 1.0, 2.0, |q| q.kind == p::CONVEYOR).pop().expect("the belt");
            super::super::handle::tests::clear(&mut st);
            q.fill = 0.0;
            st.stand_prop(q);
            st.drop_at(arm(3), on(-0.6), Vec3::ZERO);
            for _ in 0..200 { st.tick(0.05); }
            assert!(there(&st, 3).dot(run) < 0.0, "turned {turn}: {:?}", there(&st, 3));
        }
    }

    /// Nights in the shop: the town wants a head for one of its lamps, the works that makes them has what was as good as new, the cart has brought more, and what
    /// is paid for is paid for by somebody.
    #[test]
    fn what_goes_out_at_the_gate() {
        let (mut s, w, y) = both();
        s.towns[y.0 as usize].treasury += 3000.0;
        s.lots.get_mut(&w).expect("the works").coins += 2000.0;
        // (a good arm among the bad ones, and room for it on the other wall)
        let good = Lump::from(Limb::new(Class::Fembot, 0, Seat::ArmL, 4242));
        s.kept_or_not(y, good);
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
        for _ in 0..20 {
            s.clock.t += DAY;
            let all = money(&s);
            s.yard_at_night(y);
            assert!(money(&s) <= all + 0.05, "coins out of nothing");
        }
        assert!(had(&s) > few && s.lots[&w].stock.iter().any(|x| x.lump.as_deref().is_some_and(|l| l.limb.seed == 4242)), "{few} and then {}", had(&s));
        // (and the town wants a head for a lamp, and has paid for it: who that will be is settled down there, `mill`)
        let m = s.works.mills.at(y).expect("a works");
        assert!(m.orders.iter().any(|o| o.to.is_some() && o.paid > 0.0), "nobody wants anything");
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
        let of_them = |x: &Lump| x.all().any(|l| l.first == id);
        assert!(droid(&s, id).torso.is_none() && s.lots[&y].stock.iter().any(|x| x.lump.as_deref().is_some_and(of_them)));
        in_order(&s);
    }
}
