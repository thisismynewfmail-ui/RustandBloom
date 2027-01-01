//! Where people go when they go.
//!
//! Nobody has to stay where they were born. Somebody without a bed, or without work, or whose friends have
//! all left, hears of a place that has room and one morning is on the road with whatever they can carry. And
//! when everywhere they know of is full, a handful of them who can stand one another walk out to somewhere an
//! explorer has seen, put up tents round a fire, and by the second winter it has a name on the map. A road
//! comes later, a stretch at a time, dug by whoever wants to be visited.

use super::build::{Idea, Place};
use super::item::*;
use super::mind::{Errand, Goal};
use super::person::{Id, *};
use super::society::*;
use super::yard::{Stuff, Yard, STUFFS};
use crate::civ::arch::{self, *};
use crate::civ::growth;
use crate::civ::history::{Deed as Turn, Event, Kind as Size, Settlement, NOW};
use crate::civ::names;
use crate::civ::style::*;
use crate::civ::town::SpotKind;
use crate::time::{DAY, HOUR};
use crate::world::map::{Biome, CELL};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

/// People on their way to begin somewhere.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Party {
    pub lead: Id,
    pub who: Vec<Id>,
    pub from: u16,
    pub at: (i32, i32),
    pub arrive: f64,
    pub name: String,
    pub coins: f32,
    pub yard: Yard,
    /// why there, in the words of whoever had been
    pub why: String,
    /// and why it is called that
    #[serde(default)]
    pub called: String,
}

/// A road being brought somewhere.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Roadworks {
    /// where it is to go, as people say it
    pub to: u16,
    /// the cells of the map it runs through, and how many of them have been reached
    pub line: Vec<u32>,
    pub done: usize,
    pub half: f32,
    /// hours put in toward the next stretch
    pub sweat: f32,
}

/// How far a place spreads its beds before people start to look elsewhere.
fn ease(k: Size) -> usize {
    match k { Size::Hamlet => 26, Size::Village => 78, Size::Town => 190, Size::Capital => 420, _ => 12 }
}

impl Society {
    /// Beds nobody has a claim to, and benches with nobody at them.
    pub fn openings(&self, ti: usize) -> (i32, i32) {
        let t = &self.land.towns[ti];
        let gone = self.land.gone.lock();
        // (tents are no beds; and what the player has bought is for the player, and for whoever lives there with them)
        let counts = |l: u16| arch::kin(t.lots[l as usize].order.arch) != CAMP && !self.is_your_lot((ti as u16, l));
        let (mut beds, mut jobs) = (0i32, 0i32);
        for (i, l) in t.lots.iter().enumerate() {
            let k = (ti as u16, i as u16);
            if gone.contains(&k) {
                continue;
            }
            let n = l.beds_for_locals() as i32;
            if n > 0 && counts(k.1) {
                beds += n;
            }
            jobs += (l.arch().cat != Cat::Home && self.lots.get(&k).is_none_or(|f| f.staff.is_empty()) && l.spots.iter().any(|s| matches!(s.what, SpotKind::Bench(b) if super::folk::role_at(b, l.order.works_as()) != Role::None))) as i32;
        }
        let housed = self.mortals(ti).chain([PLAYER]).filter_map(|i| self.p(i).home).filter(|h| h.town as usize == ti && counts(h.lot)).count() as i32;
        (beds - housed, jobs)
    }
    /// The beds of a town that nobody sleeps in, house by house, the player counted with everybody else.
    pub(super) fn free_beds(&self, town: u16) -> Vec<Post> {
        let mut taken: FxHashMap<(u16, u16), u8> = FxHashMap::default();
        for h in self.mortals(town as usize).chain([PLAYER]).filter_map(|i| self.p(i).home).filter(|h| h.town == town) {
            *taken.entry((h.lot, h.spot)).or_insert(0) += 1;
        }
        let mut free = vec![];
        for (li, l) in self.land.towns[town as usize].lots.iter().enumerate() {
            if !self.land.stands((town, li as u16)) || l.beds_for_locals() == 0 {
                continue;
            }
            for (si, s) in l.spots.iter().enumerate() {
                if let SpotKind::Bed(n) = s.what {
                    if !matches!(s.room, "cell" | "ward" | "guestroom" | "furniture" | "department" | "pens") {
                        let used = taken.get(&(li as u16, si as u16)).copied().unwrap_or(0);
                        free.extend((used..n).map(|_| Post { town, lot: li as u16, spot: si as u16 }));
                    }
                }
            }
        }
        free
    }

    /// How a place looks from a day's walk away.
    fn draws(&self, ti: usize) -> f32 {
        let t = &self.towns[ti];
        let (beds, jobs) = self.openings(ti);
        let hurt = t.news.iter().rev().take(12).filter(|n| matches!(n.act, Deed::Machine | Deed::Snatched | Deed::Killed) && self.clock.t - n.t < 20.0 * DAY).count() as f32;
        0.38 * (beds.max(0) as f32 / 4.0).min(1.0) + 0.28 * (jobs.max(0) as f32 / 3.0).min(1.0) + 0.05 * self.land.towns[ti].wealth + 0.18 * t.zeal - 0.6 * t.alarm - 0.05 * hurt
    }

    /// Everybody who would go if this one went.
    pub fn household(&self, id: Id) -> Vec<Id> {
        let clock = self.clock;
        let p = self.p(id);
        let mut v = vec![id];
        let near = |i: Id| i > PLAYER && self.p(i).alive() && self.p(i).town == p.town && self.p(i).role != Role::Stock;
        v.extend(Some(p.partner).filter(|i| near(*i)));
        for k in v.clone() {
            v.extend(self.p(k).children.iter().copied().filter(|c| near(*c) && !self.p(*c).adult(&clock)));
        }
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Whoever is married to the player goes nowhere without them.
    fn waits_for_you(&self, id: Id) -> bool {
        self.p(id).partner == PLAYER && self.p(PLAYER).alive()
    }

    /// How little is keeping them.
    fn restless(&self, id: Id) -> f32 {
        let p = self.p(id);
        let t = p.nature().temper;
        let here = p.ties.iter().filter(|q| q.who > PLAYER && q.like > 0.3 && self.p(q.who).town == p.town && self.p(q.who).alive()).count() as f32;
        let own = p.post.is_some_and(|w| self.lots.get(&(w.town, w.lot)).is_some_and(|f| f.owner == id));
        let tents = p.home.is_some_and(|h| arch::kin(self.drawn((h.town, h.lot))) == CAMP);
        (p.home.is_none() || tents) as u8 as f32 * 0.55 + p.post.is_none() as u8 as f32 * 0.32 + 0.14 * t.novelty - 0.10 * t.bond + 0.25 * p.mood.fear + 0.15 * p.mood.boredom - (here * 0.035).min(0.35) - own as u8 as f32 * 0.6
    }

    /// Each night a few people in the world decide that they have had enough of where they are.
    pub(super) fn drift(&mut self) {
        let clock = self.clock;
        // (those who were made go wherever whoever has them goes, and are neither counted here nor thrown for)
        let all: Vec<Id> = self.people.iter().skip(2).filter(|p| !p.made()).map(|p| p.id).collect();
        let alive = all.len() + 2;
        let mut moved = 0;
        for _ in 0..(alive / 130).clamp(16, 160) {
            if moved >= 2 + alive / 5000 {
                break;
            }
            let id = all.get(self.rng.below(all.len().max(1))).copied().unwrap_or(0);
            let p = self.p(id);
            if !p.alive() || p.made() || !p.adult(&clock) || p.age(&clock) > 62.0 || self.live.contains(&id) || p.town as usize >= self.towns.len() || matches!(p.role, Role::Stock | Role::Ruler | Role::Mayor | Role::Captain) || p.follows != 0 || p.plight.is_some() || self.is_away(id) || self.trek_of(id).is_some() || self.waits_for_you(id) {
                continue;
            }
            let (ti, c) = (p.town as usize, p.culture);
            let push = self.restless(id);
            if push < 0.26 || self.land.towns[ti].culture >= HUSK {
                continue;
            }
            // where they have heard of: places with a road to them, and wherever a friend has gone
            let mut v = self.neighbours(ti);
            v.extend(self.p(id).ties.iter().filter(|t| t.who > PLAYER && t.like > 0.35).map(|t| self.p(t.who).town).filter(|t| *t as usize != ti));
            v.sort_unstable();
            v.dedup();
            let me = &self.land.history.places[ti];
            let at = (me.x as f32, me.z as f32);
            let mut best: Option<(f32, u16)> = None;
            for o in v {
                let s = &self.land.history.places[o as usize];
                if s.culture >= HUSK || self.towns[o as usize].folk.is_empty() {
                    continue;
                }
                let friend = self.p(id).ties.iter().any(|t| t.like > 0.35 && t.who > PLAYER && self.p(t.who).town == o && self.p(t.who).alive());
                let like = if s.culture == c { 0.2 } else { self.land.history.ties[(c as usize).min(8)][s.culture as usize] * 0.25 };
                let v = self.draws(o as usize) + friend as u8 as f32 * 0.3 + like - (s.x as f32 - at.0).hypot(s.z as f32 - at.1) / 14_000.0;
                if best.is_none_or(|b| v > b.0) {
                    best = Some((v, o));
                }
            }
            let Some((v, o)) = best.filter(|b| push + b.0 > 0.52 + self.rng.f32() * 0.36) else { continue };
            let all = self.household(id);
            if self.openings(o as usize).0 < all.len() as i32 || all.iter().any(|i| self.live.contains(i) || self.is_away(*i) || self.trek_of(*i).is_some()) {
                continue;
            }
            let _ = v;
            let why = if self.p(id).home.is_none() { "there was no bed for them where they were" } else if self.p(id).post.is_none() { "there was no work for them where they were" } else { "they wanted to see somewhere else" };
            self.remove_to(&all, o, why);
            moved += 1;
        }
    }

    /// Off to live somewhere else, with whatever they can carry.
    pub fn remove_to(&mut self, who: &[Id], to: u16, why: &str) {
        let Some(head) = who.first().copied() else { return };
        let from = self.p(head).town;
        let left = self.p(head).home.map(|h| (h.town, h.lot)).filter(|h| self.dwellers(*h).iter().all(|i| who.contains(i)) && self.p(head).adult(&self.clock));
        // beds first: whoever gets there and finds nothing has only themselves to blame
        let t = self.land.towns[to as usize].clone();
        let mut free = self.free_beds(to);
        // (a house the player has bought may well look empty from outside)
        free.retain(|f| !self.is_your_lot((to, f.lot)));
        // under one roof, if there is a roof with room for all of them
        let mut by: FxHashMap<u16, usize> = FxHashMap::default();
        free.iter().for_each(|f| *by.entry(f.lot).or_insert(0) += 1);
        // and among their own, if there are any of them there
        let own = self.p(head).culture;
        free.sort_by_key(|f| { let n = by[&f.lot]; let o = t.lots[f.lot as usize].order.culture; (n < who.len(), o != own && (o != t.culture || t.wards.iter().any(|w| w.culture == own)), arch::kin(t.lots[f.lot as usize].order.arch) == CAMP, n, f.lot, f.spot) });
        let now = self.clock.t;
        let armoury = self.armouries(from as usize).first().copied();
        for (k, id) in who.iter().copied().enumerate() {
            self.drop_errand(id);
            self.leave_post(id);
            if self.p(id).lore.lent.is_some() {
                // (the watch counts them before anybody goes)
                self.hand_back(id, armoury);
            }
            self.towns[from as usize].folk.retain(|x| *x != id);
            self.towns[to as usize].folk.push(id);
            let bed = free.get(k).copied();
            let p = self.p_mut(id);
            p.town = to;
            p.home = bed;
            p.word = None;
            if !matches!(p.role, Role::Child | Role::Explorer | Role::Builder | Role::Labourer) {
                p.role = Role::None;
            }
            p.mood.sadness = (p.mood.sadness + 0.15).min(1.0);
            p.need.purpose = (p.need.purpose + 0.2).min(1.0);
            let at = p.at;
            let (lot, dest) = match bed { Some(b) => (Some((b.town, b.lot)), self.entry((b.town, b.lot))), None => (None, self.middle(to)) };
            let arrive = now + self.walk(at, dest);
            let place = self.land.history.places[to as usize].name.clone();
            self.set(id, Errand { goal: Goal::Rest, lot, spot: u16::MAX, with: if id == head { who.get(1).copied().unwrap_or(0) } else { head }, set_out: now, arrive, until: arrive + 1.5 * HOUR, from: at, to: dest, why: format!("they live in {place} now"), task: 0, haste: false });
        }
        self.goes_along(who);
        let (a, b) = (self.land.history.places[from as usize].name.clone(), self.land.history.places[to as usize].name.clone());
        // they leave a word on the door
        if let Some(h) = left.filter(|h| h.0 == from) {
            let what = super::talk::cap(&why.replace("for them where they were", "for us").replace("they wanted", "we wanted"));
            self.take_up_pen(head, super::pen::Why::Farewell, super::pen::Matter { place: b.clone(), what, ..Default::default() }, super::post::Spot::Door(h.0, h.1), None);
        }
        let who = if who.len() > 1 { format!("the {} family", self.p(head).family) } else { self.name(head) };
        self.towns[from as usize].news.push(News { t: now, town: from, act: Deed::Joined, by: head, to: 0, text: format!("{who} left for {b}: {why}") });
        self.towns[to as usize].news.push(News { t: now, town: to, act: Deed::Joined, by: head, to: 0, text: format!("{who} came from {a} to live here: {why}") });
    }

    pub fn is_away(&self, id: Id) -> bool {
        self.parties.iter().any(|q| q.who.contains(&id))
    }

    // ------------------------------------------------------------- beginning somewhere

    /// Whoever set out to begin a place and has got there begins it, at whatever hour that is.
    pub(super) fn arrivals(&mut self) {
        let now = self.clock.t;
        if !self.parties.iter().any(|p| p.arrive <= now) {
            return;
        }
        let due: Vec<Party> = {
            let (a, b): (Vec<_>, Vec<_>) = std::mem::take(&mut self.parties).into_iter().partition(|p| p.arrive <= now);
            self.parties = b;
            a
        };
        for p in due {
            self.settle_down(p);
        }
    }
    /// Is there somewhere to go, and are there enough people who would rather be there than here?
    pub(super) fn go_forth(&mut self) {
        let new = self.land.towns.len().saturating_sub(self.land.history.places.iter().filter(|p| p.founded < NOW).count());
        if self.parties.len() > 2 || new > 90 {
            return;
        }
        // places near the player think of it rather more often: that is where it will be seen
        let you = self.p(PLAYER).at;
        let n = self.towns.len();
        for _ in 0..7 {
            let ti = self.rng.below(n);
            let t = &self.land.towns[ti];
            let folk = self.souls(ti);
            if t.culture >= HUSK || self.land.history.places[ti].kept() || folk < 22 || self.towns[ti].treasury < 220.0 {
                continue;
            }
            let near = ((t.x0 + t.n / 2) as f32 - you[0]).hypot((t.z0 + t.n / 2) as f32 - you[2]) < 3000.0;
            let press = (folk as f32 / ease(t.kind) as f32 - 0.75).clamp(0.0, 1.0) * 0.5 + (-self.openings(ti).0).max(0) as f32 * 0.06 + self.towns[ti].zeal * 0.2;
            if self.rng.f32() < (0.05 + press) * if near { 1.0 } else { 0.35 } {
                self.set_forth(ti);
                return;
            }
        }
    }

    /// The best piece of nowhere that anybody here has seen.
    fn somewhere(&mut self, ti: usize) -> Option<((i32, i32), String)> {
        let s = self.land.history.places[ti].clone();
        let mut best: Option<(f32, (i32, i32), String)> = None;
        for _ in 0..140 {
            let (a, d) = (self.rng.f32() * std::f32::consts::TAU, self.rng.range(480.0, 2600.0));
            let (x, z) = (s.x + (a.cos() * d) as i32, s.z + (a.sin() * d) as i32);
            // only where somebody has been
            if !self.known.contains(&(x >> 5, z >> 5)) || self.is_yours(x, z) {
                continue;
            }
            let Some(room) = growth::room_for_more(&self.land.map, x, z) else { continue };
            if self.land.history.places.iter().any(|p| (p.x - x).abs().max((p.z - z).abs()) < if matches!(p.kind, Size::Capital | Size::Town) { 560 } else { 400 }) || self.parties.iter().any(|p| (p.at.0 - x).abs().max((p.at.1 - z).abs()) < 420) {
                continue;
            }
            let find = self.towns[ti].finds.iter().filter(|f| f.worth > 0.3).min_by_key(|f| (f.cell.0 * 32 - x).abs() + (f.cell.1 * 32 - z).abs()).filter(|f| ((f.cell.0 * 32 - x) as f32).hypot((f.cell.1 * 32 - z) as f32) < 420.0);
            let b = Biome::from_u8(self.land.map.biome[self.land.map.ix(x >> 5, z >> 5)]);
            let ground = b.fertile() * 0.5 + b.trees().min(0.5) * 0.5;
            let v = room + find.map_or(0.0, |f| f.worth * 0.8) + ground * 0.5 - d / 6000.0 - (b == Biome::Blight) as u8 as f32 * 3.0;
            if best.as_ref().is_none_or(|b| v > b.0) {
                let why = find.map_or_else(|| "there is room there, and water".to_string(), |f| format!("{} found {} there", self.p(f.by).given, f.what));
                best = Some((v, (x, z), why));
            }
        }
        best.filter(|b| b.0 > 0.55).map(|b| (b.1, b.2))
    }

    /// One of them has made up their mind, and goes round to see who else would come.
    pub fn set_forth(&mut self, ti: usize) -> bool {
        let clock = self.clock;
        let Some((at, why)) = self.somewhere(ti) else { return false };
        let folk: Vec<Id> = self.mortals(ti).collect();
        let fit = |s: &Society, i: Id| { let p = s.p(i); i > PLAYER && p.adult(&clock) && p.age(&clock) < 55.0 && !s.live.contains(&i) && p.follows == 0 && p.plight.is_none() && !matches!(p.role, Role::Ruler | Role::Mayor | Role::Stock) && !s.is_away(i) && s.trek_of(i).is_none() && !s.waits_for_you(i) };
        // (nobody leaves a husband behind who is somewhere in the hills with a notebook)
        let whole = |s: &Society, i: Id| s.household(i).iter().all(|q| s.trek_of(*q).is_none() && !s.is_away(*q));
        let lead = folk.iter().copied().filter(|i| fit(self, *i) && whole(self, *i)).max_by(|a, b| {
            let v = |i: Id| { let p = self.p(i); let t = p.nature().temper; self.restless(i) + 0.3 * t.novelty + 0.25 * t.extra + 0.2 * t.consc + (p.role == Role::Explorer) as u8 as f32 * 0.35 + p.skill(Skill::Talk) * 0.3 };
            v(*a).total_cmp(&v(*b))
        });
        let Some(lead) = lead else { return false };
        // friends first, and friends of whoever has already said yes
        let mut who = self.household(lead);
        let want = 7 + self.rng.below(6);
        while who.len() < want {
            let next = folk
                .iter()
                .copied()
                .filter(|i| !who.contains(i) && fit(self, *i) && whole(self, *i))
                .map(|i| {
                    let fond = who.iter().filter_map(|w| self.p(i).tie(*w)).map(|t| t.like).fold(0.0, f32::max);
                    let use_ = match self.p(i).role { Role::Builder | Role::Carpenter | Role::Farmer | Role::Mason | Role::Woodcutter | Role::Hunter | Role::Labourer => 0.2, _ => 0.0 };
                    (self.restless(i) + fond * 0.6 + use_ + 0.1 * crate::rng::hash01(i as u64, &[clock.day()]), i)
                })
                .max_by(|a, b| a.0.total_cmp(&b.0));
            match next.filter(|n| n.0 > 0.22) {
                Some((_, i)) => {
                    let h = self.household(i);
                    who.extend(h.into_iter().filter(|x| !who.contains(x)).collect::<Vec<_>>());
                }
                None => break,
            }
        }
        if who.len() < 5 || who.iter().any(|i| self.live.contains(i)) {
            return false;
        }
        let c = self.land.towns[ti].culture;
        let mut r = self.rng.fork("newplace");
        let had = |n: &str| self.land.history.places.iter().any(|p| p.name == n);
        let name = (0..20).map(|_| names::place(c, &mut r)).find(|n| !had(n)).unwrap_or_else(|| format!("New {}", self.land.history.places[ti].name));
        // what the old place can spare
        let mut yard = Yard::default();
        for k in 0..STUFFS {
            let n = (self.towns[ti].yard.have[k] * 0.22).min(260.0);
            self.towns[ti].yard.have[k] -= n;
            yard.have[k] = n;
        }
        yard.put(Stuff::Timber, 120.0);
        yard.put(Stuff::Fibre, 60.0);
        let coins = (self.towns[ti].treasury * 0.3).clamp(60.0, 260.0);
        self.towns[ti].treasury -= coins;
        let now = clock.t;
        let to = [at.0 as f32 + 0.5, self.land.level(at.0 as f32, at.1 as f32), at.1 as f32 + 0.5];
        // they leave together in the morning, and walk as fast as the slowest
        let from = self.middle(ti as u16);
        let leave = now + (30.0 - clock.hour() as f64).rem_euclid(24.0) * HOUR;
        let arrive = leave + self.walk(from, to) * 1.15;
        for i in &who {
            self.drop_errand(*i);
            self.leave_post(*i);
            let p = self.p_mut(*i);
            p.home = None;
            p.plan.clear();
            let at = p.at;
            self.set(*i, Errand { goal: Goal::Explore, lot: None, spot: u16::MAX, with: if *i == lead { 0 } else { lead }, set_out: leave, arrive, until: arrive + 2.0 * HOUR, from: at, to, why: format!("there is to be a place called {name}"), task: 0, haste: false });
        }
        let text = format!("{} and {} others set out to begin somewhere of their own: {why}", self.name(lead), who.len() - 1);
        let n = News { t: now, town: ti as u16, act: Deed::Explored, by: lead, to: 0, text };
        self.towns[ti].news.push(n.clone());
        self.cry(ti as u16, format!("{}.", n.text));
        self.notable.push(n);
        let called = crate::civ::phrase::phrase(&mut self.rng.fork("called"), &["it was written on the side of the cart", "that was the first word anybody said there", "{who} had a [grandmother|cow] of that name", "nobody could think of anything better, and it was getting dark", "it is what one shouts there, and what comes back", "they drew it out of a hat, and it was the only one that was not somebody's surname"], &[("who", &self.p(lead).given.clone())]);
        self.parties.push(Party { lead, who, from: ti as u16, at, arrive, name, coins, yard, why, called });
        self.think_of_a_name(lead);
        true
    }

    /// What is it to be called? There is time to think about it, on the way.
    pub(super) fn think_of_a_name(&mut self, lead: Id) {
        use super::advice::*;
        let Some(from) = self.parties.iter().find(|p| p.lead == lead).map(|p| p.from) else { return };
        if !self.worth_asking(from) {
            return;
        }
        self.advised(Matter::Name(lead), 9.0, |s| {
            let q = s.parties.iter().find(|p| p.lead == lead)?;
            let home = &s.land.history.places[q.from as usize];
            let b = Biome::from_u8(s.land.map.biome[s.land.map.ix(q.at.0 >> 5, q.at.1 >> 5)]);
            let others: Vec<String> = s.land.history.places.iter().filter(|p| p.culture == home.culture).take(24).map(|p| p.name.clone()).collect();
            Some(Question {
                matter: Matter::Name(lead), who: lead, about: format!("What {} calls the new place", s.p(lead).given),
                facts: vec![format!("{} and {} others have left {} to begin a village of their own, {:.1} km to the {}, in {}.", s.name(lead), q.who.len() - 1, home.name, ((q.at.0 - home.x) as f32).hypot((q.at.1 - home.z) as f32) / 1000.0, super::talk::compass(q.at.0 - home.x, q.at.1 - home.z), b.name()), format!("Why there: {}.", q.why), format!("For the time being they call it {}.", q.name), format!("Other places of theirs are called {}. It must not be one of those.", others.join(", "))],
                ways: vec![], asked: 0.0, until: 0.0, sent: false,
            })
        });
    }
    /// Somebody has thought of a better name. It has to be one, and nobody else's.
    pub(super) fn christen(&mut self, lead: Id, name: &str, said: &str) {
        let Some(name) = super::advice::a_name(name).filter(|n| !self.land.history.places.iter().any(|p| p.name.eq_ignore_ascii_case(n))) else { return };
        let Some(k) = self.parties.iter().position(|p| p.lead == lead) else { return };
        let old = std::mem::replace(&mut self.parties[k].name, name.clone());
        if said.len() > 6 {
            self.parties[k].called = said.trim_end_matches('.').to_string();
        }
        for i in self.parties[k].who.clone() {
            if let Some(e) = self.errands[i as usize].as_mut() {
                e.why = e.why.replace(&old, &name);
            }
        }
        let about = format!("What {} calls the new place", self.p(lead).given);
        self.verdict(&about, name);
    }

    /// They are there. Tents first.
    fn settle_down(&mut self, q: Party) -> Option<u16> {
        let who: Vec<Id> = q.who.iter().copied().filter(|i| self.p(*i).alive() && self.p(*i).role != Role::Stock).collect();
        if who.len() < 3 {
            return None;
        }
        let home = self.land.history.places[q.from as usize].clone();
        let coast = growth::shore(&self.land.map, q.at.0, q.at.1);
        let year = NOW + (self.clock.t / (DAY * self.clock.year_days() as f64)) as i64;
        let mut s = Settlement { calling: Default::default(), id: 0, name: q.name.clone(), culture: home.culture, kind: Size::Hamlet, x: q.at.0, z: q.at.1, founded: year.max(NOW), ended: None, people: who.len() as u32, wealth: (home.wealth * 0.7).clamp(0.6, 2.6), parent: Some(q.from), coast, seed: self.rng.next_u64(), purpose: String::new() };
        // (what there is round it decides what they will live by, and not what the last two have done)
        if self.land.map.set.plans > 0 {
            let near: Vec<_> = self.land.history.living().filter(|p| (p.x as f32 - s.x as f32).hypot(p.z as f32 - s.z as f32) < 3600.0).map(|p| p.calling).collect();
            s.calling = crate::civ::terms::calling(&self.land.map, &s, &near, &mut crate::rng::Rng::new(s.seed ^ 0xCA11));
        }
        let id = self.land.found(s);
        self.founded.push(id);
        self.towns.push(TownState { treasury: q.coins, yard: q.yard.clone(), zeal: 1.0, uses: vec![vec![]; super::mind::NG], ..Default::default() });
        let now = self.clock.t;
        let mid = self.middle(id);
        for i in &who {
            self.drop_errand(*i);
            self.leave_post(*i);
            self.towns[q.from as usize].folk.retain(|x| x != i);
            self.towns[id as usize].folk.push(*i);
            // (whoever is looked at stays where they are)
            let seen = self.live.contains(i);
            let p = self.p_mut(*i);
            p.town = id;
            p.home = None;
            if !seen { p.at = mid }
            p.mood.pride = (p.mood.pride + 0.5).min(1.0);
            p.need.purpose = 1.0;
        }
        // somebody has to do everything
        let clock = self.clock;
        let mut grown: Vec<Id> = who.iter().copied().filter(|i| self.p(*i).adult(&clock)).collect();
        grown.sort_by(|a, b| self.handy(*b).total_cmp(&self.handy(*a)));
        for (k, i) in grown.iter().enumerate() {
            let r = match k { 0 | 1 => Role::Builder, 2 => Role::Farmer, 3 => Role::Hunter, 4 => Role::Labourer, 5 => Role::Explorer, 6 => Role::Woodcutter, _ => Role::None };
            if *i == q.lead && k > 1 { continue }
            self.p_mut(*i).role = r;
        }
        let lots: Vec<u16> = (0..self.land.towns[id as usize].lots.len() as u16).collect();
        for l in lots {
            let a = arch::kin(self.drawn((id, l)));
            let why = if a == CAMP { "somewhere to sleep tonight" } else { "there has to be something in the middle" };
            self.begin((id, l), Idea { why: why.into(), foreman: grown.first().copied().unwrap_or(0), looks: 0.5, ..Default::default() }, vec![], vec![]);
        }
        // the tents are up before dark
        let camp: Vec<Place> = self.towns[id as usize].sites.iter().map(|s| (id, s.lot)).filter(|l| arch::kin(self.drawn(*l)) == CAMP).collect();
        for l in camp {
            self.towns[id as usize].yard.have.iter_mut().for_each(|v| *v += 200.0);
            self.labour_on(id, Some(l.1), 4000.0);
            self.towns[id as usize].yard.have.iter_mut().for_each(|v| *v = (*v - 200.0).max(0.0));
            let beds: Vec<u16> = self.land.towns[id as usize].lots[l.1 as usize].spots.iter().enumerate().filter(|s| matches!(s.1.what, SpotKind::Bed(_))).map(|s| s.0 as u16).collect();
            for (k, i) in who.iter().enumerate() {
                if !beds.is_empty() {
                    self.p_mut(*i).home = Some(Post { town: id, lot: l.1, spot: beds[k % beds.len()] });
                }
            }
        }
        for i in &who {
            self.next(*i);
        }
        self.known.insert((q.at.0 >> 5, q.at.1 >> 5));
        let far = ((home.x - q.at.0) as f32).hypot((home.z - q.at.1) as f32);
        let way = super::talk::compass(q.at.0 - home.x, q.at.1 - home.z);
        let text = format!("{} was founded by {} with {} from {}, {:.1} km to the {way}: {}", q.name, self.name(q.lead), if who.len() == 2 { "one other".into() } else { format!("{} others", who.len() - 1) }, home.name, far / 1000.0, q.why);
        let text = if q.called.is_empty() { text } else { format!("{text}. It is called {} because {}", q.name, q.called.trim_start_matches("Because ").trim_start_matches("because ")) };
        self.land.history.since.push(Event { year: year.max(NOW), deed: Turn::Founding, cultures: vec![home.culture], place: Some(id), people: vec![self.name(q.lead)], text: text.clone() });
        let n = News { t: now, town: id, act: Deed::Built, by: q.lead, to: 0, text };
        self.towns[id as usize].news.push(n.clone());
        self.towns[q.from as usize].news.push(News { town: q.from, ..n.clone() });
        self.cry(id, format!("{}.", n.text));
        self.notable.push(n);
        for i in &who {
            let m = Memory { when: now, act: Deed::Explored, by: q.lead, to: 0, place: id, feel: 0.8, sure: 1.0, from: 0, note: format!("the day we began {}", q.name) };
            self.p_mut(*i).remember(m);
        }
        self.near.clear();
        Some(id)
    }

    // ------------------------------------------------------------- roads

    /// A place with no road to it, or one that has found somebody worth visiting, begins to dig its way there.
    pub(super) fn roads(&mut self, ti: usize) {
        if self.towns[ti].road.is_none() {
            self.think_of_a_road(ti);
        }
        let clock = self.clock;
        let gang = self.towns[ti].folk.iter().filter(|i| { let p = self.p(**i); p.adult(&clock) && matches!(p.role, Role::Labourer | Role::Builder | Role::Miner | Role::Mason) && p.gait() > 0.6 }).count() as f32;
        let purse = self.towns[ti].treasury;
        let Some(mut w) = self.towns[ti].road.take() else { return };
        // (a hamlet's whole strength, or a few of a town's)
        w.sweat += gang.min(7.0) * 6.0 * (1.0 + 0.6 * self.towns[ti].zeal);
        let price = 14.0 + 16.0 * w.half * w.half;
        let line: Vec<usize> = w.line.iter().map(|c| *c as usize).collect();
        let c = self.land.towns[ti].culture;
        while w.sweat >= price && purse > 12.0 && w.done + 1 < line.len() {
            // stretches that are there already are only walked along
            let next = self.land.roads.stretches(&self.land.map, &line[w.done..(w.done + 2).min(line.len())], w.half, c);
            w.done += 1;
            if let Some(l) = next.first() {
                if self.land.pave(*l) {
                    w.sweat -= price;
                    self.towns[ti].treasury -= 1.5;
                    self.paved.push((l.a, l.b));
                }
            }
        }
        if w.done + 1 >= line.len() {
            let me = self.land.history.places[ti].clone();
            let cell = self.land.map.ix(me.x / 32, me.z / 32);
            if self.land.roads.door(ti) != cell && !self.land.roads.onward(cell).is_empty() {
                self.land.roads.open_door(ti, cell);
            }
            let to = self.land.history.places[w.to as usize].name.clone();
            let text = format!("the road between {} and {to} is finished", me.name);
            let n = News { t: self.clock.t, town: ti as u16, act: Deed::Built, by: 0, to: 0, text };
            self.towns[ti].news.push(n.clone());
            self.cry(ti as u16, format!("{}.", super::talk::cap(&n.text)));
            self.notable.push(n);
            self.near.clear();
            return;
        }
        self.towns[ti].road = Some(w);
    }

    fn think_of_a_road(&mut self, ti: usize) {
        let s = self.land.history.places[ti].clone();
        if s.culture >= HUSK || self.towns[ti].folk.len() < 6 || self.towns[ti].treasury < 40.0 {
            return;
        }
        let cell = self.land.map.ix(s.x / 32, s.z / 32);
        if self.land.roads.onward(cell).is_empty() && matches!(self.land.towns[ti].kind, Size::Hamlet | Size::Village | Size::Town) {
            // nobody can get a cart to the door. To the parent, or to whatever road is nearest
            let door = self.land.roads.door(ti);
            let to = s.parent.map_or(door, |p| self.land.roads.door(p as usize));
            let near = |k: usize| { let (a, b) = self.land.map.xz(k); ((a - s.x / 32).abs() + (b - s.z / 32).abs()) as f32 * CELL };
            let goal = if near(door) * 1.6 < near(to) { door } else { to };
            if let Some(line) = self.land.roads.line(&self.land.map, goal, cell) {
                let to = s.parent.unwrap_or(ti as u16);
                self.towns[ti].road = Some(Roadworks { to, line: line.into_iter().rev().map(|c| c as u32).collect(), done: 0, half: 1.4, sweat: 0.0 });
                return;
            }
        }
        // whoever they have agreed with and cannot get a cart to: that was promised
        let (me, door) = (ti as u16, self.land.roads.door(ti));
        let mut far: Vec<(i32, u16)> = self.pacts.iter().filter(|(k, v)| **v > super::council::AGREED && (k.0 == me || k.1 == me)).map(|(k, _)| if k.0 == me { k.1 } else { k.0 }).filter(|o| !self.towns[*o as usize].folk.is_empty() && !self.land.roads.joined(door, self.land.roads.door(*o as usize))).map(|o| { let p = &self.land.history.places[o as usize]; ((p.x - s.x).abs().max((p.z - s.z).abs()), o) }).collect();
        far.sort_unstable();
        for (_, o) in far {
            if self.road_to(ti, o, self.width_between(me, o)) {
                return;
            }
        }
    }
    /// A road between two hamlets is a cart wide; where a town lies at one end, two can pass.
    pub(super) fn width_between(&self, a: u16, b: u16) -> f32 {
        if [a, b].iter().any(|t| matches!(self.land.towns[*t as usize].kind, Size::Town | Size::Capital)) { 2.3 } else { 1.4 }
    }

    /// Begin a road to somewhere in particular. False if there is no way, or they are busy with another.
    pub fn road_to(&mut self, ti: usize, to: u16, half: f32) -> bool {
        if self.towns[ti].road.is_some() {
            return false;
        }
        let (a, b) = (&self.land.history.places[ti], &self.land.history.places[to as usize]);
        let (ca, cb) = (self.land.map.ix(a.x / 32, a.z / 32), self.land.map.ix(b.x / 32, b.z / 32));
        let Some(line) = self.land.roads.line(&self.land.map, ca, cb) else { return false };
        if self.land.roads.stretches(&self.land.map, &line, half, a.culture).is_empty() {
            return false;
        }
        self.towns[ti].road = Some(Roadworks { to, line: line.into_iter().map(|c| c as u32).collect(), done: 0, half, sweat: 0.0 });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;

    /// A road that has been promised is dug stretch by stretch, night after night, until one can drive along it; and then people do.
    #[test]
    fn a_road_is_dug_to_its_end() {
        let mut s = world(5);
        let all: Vec<u16> = (0..s.towns.len() as u16).filter(|t| s.towns[*t as usize].folk.len() > 25 && s.land.towns[*t as usize].culture < HUSK && s.towns[*t as usize].road.is_none() && matches!(s.land.towns[*t as usize].kind, Size::Village | Size::Town)).collect();
        let far = |s: &Society, a: u16, b: u16| { let (p, q) = (&s.land.history.places[a as usize], &s.land.history.places[b as usize]); ((p.x - q.x) as f32).hypot((p.z - q.z) as f32) };
        // two places near one another that have no straight way between them
        let mut pairs: Vec<(u16, u16)> = all.iter().flat_map(|a| all.iter().filter(move |b| *b > a).map(move |b| (*a, *b))).filter(|p| far(&s, p.0, p.1) < 2600.0).collect();
        pairs.sort_by(|p, q| far(&s, p.0, p.1).total_cmp(&far(&s, q.0, q.1)));
        let (a, b) = pairs.into_iter().find(|p| s.road_to(p.0 as usize, p.1, 1.4)).expect("everybody has a road to everybody");
        let (ti, paved) = (a as usize, s.paved.len());
        let w = s.towns[ti].road.clone().expect("begun");
        s.settled_between(a, b, 0.6);
        let mut nights = 0;
        while s.towns[ti].road.is_some() {
            s.towns[ti].treasury = s.towns[ti].treasury.max(200.0);
            s.roads(ti);
            nights += 1;
            assert!(nights < 400, "it is never finished: {} of {} stretches", s.towns[ti].road.as_ref().map_or(0, |r| r.done), w.line.len());
        }
        assert!(s.paved.len() > paved, "nothing was laid");
        // every step of it can be driven
        assert!(w.line.windows(2).all(|q| s.land.roads.onward(q[0] as usize).contains(&(q[1] as usize)) || s.land.roads.onward(q[1] as usize).contains(&(q[0] as usize))), "there is a gap in it");
        assert!(s.land.roads.joined(s.land.roads.door(ti), s.land.roads.door(b as usize)));
        assert!(s.neighbours(ti).contains(&b) && s.towns[ti].news.iter().any(|n| n.text.contains("is finished")));
        eprintln!("{} nights for {:.0} m from {} to {}", nights, far(&s, a, b), s.land.history.places[ti].name, s.land.history.places[b as usize].name);
    }

    /// Whoever is married to the player does not go off to begin a village without them, however little else is keeping them.
    #[test]
    fn nobody_leaves_the_player_behind() {
        let mut s = world(5);
        s.people[PLAYER as usize].died = None;
        let clock = s.clock;
        let mate = (0..s.towns.len())
            .find_map(|ti| {
                let p = s.land.history.places[ti].clone();
                if s.land.towns[ti].culture >= HUSK || s.towns[ti].folk.len() < 40 {
                    return None;
                }
                let who = s.towns[ti].folk.iter().copied().find(|i| { let p = s.p(*i); p.partner == 0 && (20.0..40.0).contains(&p.age(&clock)) && p.children.is_empty() && !matches!(p.role, Role::Ruler | Role::Mayor | Role::Captain | Role::Stock) && s.trek_of(*i).is_none() })?;
                // no bed, no work and no friends; and they are afraid of the place, and bored with it
                s.leave_post(who);
                let q = s.p_mut(who);
                (q.home, q.partner, q.mood.fear, q.mood.boredom) = (None, PLAYER, 1.0, 1.0);
                q.ties.clear();
                for z in -85..=85 {
                    for x in -85..=85 {
                        s.known.insert(((p.x >> 5) + x, (p.z >> 5) + z));
                    }
                }
                s.towns[ti].treasury = 900.0;
                s.set_forth(ti).then_some(who)
            })
            .expect("nobody has had enough of anywhere");
        assert!(!s.is_away(mate) && s.restless(mate) > 0.7, "and nobody had more cause to go");
    }

    /// A handful of people who have had enough set out, get where they were going at whatever hour that is, and begin. Nobody is
    /// taken along who is out in the hills with a notebook, nobody turns round and goes home for supper first, and nobody
    /// keeps a post in a place they have left.
    #[test]
    fn they_begin_when_they_get_there() {
        let mut s = world(5);
        assert!(s.treks.len() > 20, "nobody is out anywhere");
        let ti = (0..s.towns.len())
            .find(|ti| {
                let p = s.land.history.places[*ti].clone();
                if s.land.towns[*ti].culture >= HUSK || s.towns[*ti].folk.len() < 40 {
                    return false;
                }
                for z in -85..=85 {
                    for x in -85..=85 {
                        s.known.insert(((p.x >> 5) + x, (p.z >> 5) + z));
                    }
                }
                s.towns[*ti].treasury = 900.0;
                s.set_forth(*ti)
            })
            .expect("nobody has had enough of anywhere");
        let q = s.parties.last().expect("they have just set out");
        let (who, at, arrive) = (q.who.clone(), q.at, q.arrive);
        assert!(who.iter().all(|i| s.trek_of(*i).is_none() && s.p(*i).post.is_none() && s.p(*i).town as usize == ti));
        let n = s.land.towns.len();
        s.advance(arrive - 2.0);
        assert_eq!(s.land.towns.len(), n, "there before anybody has got there");
        for i in &who {
            assert!(s.p(*i).post.is_none(), "{} was given a post on the way out", s.name(*i));
            let e = s.errands[*i as usize].as_ref().expect("on the road");
            assert!((e.to[0] - at.0 as f32).hypot(e.to[2] - at.1 as f32) < 30.0, "{} is going somewhere else: {}", s.name(*i), e.why);
        }
        s.advance(arrive + 6.0);
        assert_eq!(s.land.towns.len(), n + 1, "they are there, and have not begun");
        let new = n as u16;
        for i in who.iter().filter(|i| s.p(**i).alive()) {
            let p = s.p(*i);
            assert!(p.town == new && s.towns[n].folk.contains(i) && !s.towns[ti].folk.contains(i));
            assert!(p.post.is_none_or(|q| q.town == new) && !s.lots.iter().any(|(l, f)| l.0 != new && f.staff.contains(i)), "{} still has a post at home", s.name(*i));
            let w = s.whereabouts(*i);
            assert!((w[0] - at.0 as f32).hypot(w[2] - at.1 as f32) < 260.0, "{} is {:.0} m off", s.name(*i), (w[0] - at.0 as f32).hypot(w[2] - at.1 as f32));
        }
        eprintln!("{} people of {} have begun {}", who.len(), s.land.history.places[ti].name, s.land.history.places[n].name);
        // ---- and nobody builds on the high road, or on what is the neighbours'
        let t = s.land.towns[ti].clone();
        let on = |x: i32, z: i32| s.land.high_road(x, z) || s.land.neighbour(ti as u16, x, z);
        let v = growth::drafts(&s.land.map, &s.now(ti), &t, COTTAGE, &growth::Hint { pull: &[], barred: &|x, z| s.land.neighbour(ti as u16, x, z), road: &|x, z| s.land.high_road(x, z), tier: None, most: 9 }, 77);
        assert!(!v.is_empty(), "there is nowhere left to build");
        for d in &v {
            let (w, h) = d.stand.span();
            let n = (d.stand.z..d.stand.z + h).flat_map(|z| (d.stand.x..d.stand.x + w).map(move |x| (x, z))).filter(|c| on(c.0, c.1)).count();
            assert!(n * 30 < (w * h) as usize, "{n} of {} cells of a cottage stand on the road", w * h);
        }
    }
}
