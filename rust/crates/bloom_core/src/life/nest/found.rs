//! How a nest comes to be somewhere, who hatches in it, and whom it holds already by the time anybody has heard of it.
//!
//! In some worlds there is none, and in none are there more than three ([`Society::the_nests_come`]). Each has come down near a town (`civ/own/nest/site.rs`), but nobody has told it which: that they will most likely find
//! the people of that town before any others is only because those are nearest to walk to.

use super::{Caste, Nest};
use crate::body::build::{Mark, MarkKind};
use crate::body::wardrobe;
use crate::civ::history::{Deed as Turn, Event, Kind as Size, Settlement, NOW};
use crate::civ::own::nest::{self as house, site};
use crate::civ::style::HUSK;
use crate::life::bearings::Ken;
use crate::life::folk;
use crate::life::mind::NG;
use crate::life::person::{Deed, Doing, Id, Kin, Memory, Needs, Role, Tie};
use crate::life::society::{Society, TownState};
use crate::rng::{hash, Rng};
use crate::time::DAY;
use crate::world::block::DIR;
use glam::Vec3;

/// Who hatches in one, of each sort how many.
pub const BROOD: [(Caste, usize); 9] = [(Caste::Proctor, 1), (Caste::Warder, 5), (Caste::Skimmer, 3), (Caste::Caller, 3), (Caste::Drover, 4), (Caste::Ferrier, 1), (Caste::Teller, 2), (Caste::Wright, 11), (Caste::Tender, 5)];

/// What they call the place. Two of their sounds, and what it does.
fn called(r: &mut Rng) -> String {
    let a = *r.pick(&["Oss", "Ulth", "Khel", "Nnem", "Zhor", "Ish", "Vess", "Hruu", "Yith", "Qord", "Aeph", "Dzul"]);
    let b = *r.pick(&["uith", "anek", "orra", "ule", "iddim", "eth", "omai", "issar", "ahn", "urun"]);
    format!("{a}{b}")
}

impl Society {
    /// Once for every world: how many there are, and near whom.
    pub fn the_nests_come(&mut self) {
        let mut r = Rng::new(hash(self.seed, &[0x4E57, 1]));
        let n = match r.f32() { x if x < 0.14 => 0, x if x < 0.52 => 1, x if x < 0.84 => 2, _ => 3 };
        // (how many more, or fewer, than come of themselves: `Genesis::nests`)
        let much = self.land.map.set.nests;
        let n = if (much - 1.0).abs() < 0.01 { n } else { (n.max((much > 1.2) as usize) as f32 * much).round() as usize };
        for _ in 0..n {
            let mut towns: Vec<(f32, u16)> = self.land.history.living().filter(|p| p.culture < 9 && !p.kept() && matches!(p.kind, Size::Capital | Size::Town | Size::Village) && self.towns[p.id as usize].folk.len() > 24).filter(|p| self.nests.iter().all(|n| { let q = &self.land.history.places[n.town as usize]; (q.x as f32 - p.x as f32).hypot(q.z as f32 - p.z as f32) > 2600.0 })).map(|p| ((self.towns[p.id as usize].folk.len() as f32).sqrt(), p.id)).collect();
            while !towns.is_empty() {
                let k = r.weighted(&towns.iter().map(|t| t.0).collect::<Vec<_>>());
                let (_, t) = towns.swap_remove(k);
                let (since, held) = (r.range(20.0, 160.0), r.range(0.20, 0.40));
                if self.found_nest(t, since, held, site::OFF, None).is_some() { break }
            }
        }
    }

    /// One comes down near a town: it has been there for so many days, and so much of it is full. Says its number, if there was a place for it.
    pub fn found_nest(&mut self, near: u16, since: f32, held: f32, off: (f32, f32), not: Option<(f32, f32, f32)>) -> Option<u16> {
        let mut r = Rng::new(hash(self.seed, &[0x4E57, near as i64, self.nests.len() as i64, (self.clock.t / 60.0) as i64]));
        let (x, z) = site::look_for(&self.land, near, off, not, &mut r)?;
        // (no two of them are called the same)
        let mut name = called(&mut r);
        while self.land.history.places.iter().any(|p| p.name == name) { name = called(&mut r); }
        let year = NOW + (self.clock.t / (DAY * self.clock.year_days() as f64)) as i64;
        let s = Settlement { id: 0, name: name.clone(), culture: HUSK, kind: Size::Nest, x, z, founded: year, ended: None, people: 0, calling: Default::default(), wealth: 2.0, parent: None, coast: false, seed: r.next_u64(), purpose: "nest".into() };
        let id = self.land.found(s);
        self.founded.push(id);
        self.towns.push(TownState { uses: vec![vec![]; NG], ..Default::default() });
        self.near.clear();
        self.bearings.learn(id, Ken::Told);
        let now = self.clock.t;
        self.nests.push(Nest::new(id, now - since as f64 * DAY, now, &mut r));
        // (and what their craft burns: as much as they have come by up to now)
        if let Some(n) = self.nest_mut(id) { n.puts_by(vec![super::super::item::Stack::new(super::super::item::LODE, r.int(10, 22 + (since * 0.5).min(30.0) as i32) as u16)], &mut r); }
        // ---- who hatches
        for (caste, n) in BROOD { for _ in 0..n {
            let at = self.nest_place(id, self.somewhere_in_a_nest(caste, &mut r));
            self.hatch(caste, id, at.to_array(), &mut r);
        } }
        self.whom_it_holds(id, near, held, &mut r);
        // ---- whoever has been there for a while knows the places round about: some from their lights, some from those who are from there
        if since > 10.0 {
            let own: Vec<Id> = self.nest(id).map_or(vec![], |n| n.held.keys().copied().collect());
            let me = (x, z);
            let mut v: Vec<(i64, u16)> = self.land.history.living().filter(|p| p.culture < 9 && !p.kept() && !p.kind.theirs()).map(|p| (((p.x - me.0) as i64).pow(2) + ((p.z - me.1) as i64).pow(2), p.id)).collect();
            v.sort_unstable();
            for (k, (_, t)) in v.into_iter().take(3).enumerate() { if r.chance([0.95, 0.35, 0.12][k]) { let sure = r.range(0.35, 0.8); if let Some(n) = self.nest_mut(id) { n.knows(t).sure = sure; } } }
            let own: Vec<Id> = own.into_iter().filter(|c| self.p(*c).ties.len() > 2).collect();
            for c in own { if r.chance(0.25) { self.has_told_them(id, c); } }
        }
        let brood: Vec<Id> = self.towns[id as usize].folk.iter().copied().filter(|i| self.p(*i).hatched()).collect();
        for b in brood { self.next(b); }
        let town = self.land.history.places[near as usize].clone();
        let way = crate::life::talk::compass(x - town.x, z - town.z);
        let text = format!("something came down in the night to the {way} of {}, and there has been a light over the trees there ever since", town.name);
        self.land.history.since.push(Event { year, deed: Turn::Founding, cultures: vec![], place: Some(id), people: vec![], text });
        Some(id)
    }

    /// Where one of them is most of the time, in the nest's own room.
    fn somewhere_in_a_nest(&self, c: Caste, r: &mut Rng) -> Vec3 {
        let l = house::plan();
        let hand = |w: house::Works| l.stand(w).map_or(Vec3::new(48.0, -37.0, 45.0), |s| s.hand);
        match c {
            Caste::Warder => l.posts[r.below(l.posts.len())].0,
            Caste::Wright => hand(*r.pick(&[house::Works::Turn, house::Works::Roll, house::Works::Set, house::Works::Fit, house::Works::Thread, house::Works::Square])),
            Caste::Tender => hand(*r.pick(&[house::Works::Vat, house::Works::Tap, house::Works::Comb, house::Works::Helm])),
            Caste::Teller => hand(house::Works::Table),
            Caste::Proctor => Vec3::new(48.0, -37.0, 17.0),
            Caste::Drover => Vec3::new(48.0 + r.range(-6.0, 6.0), 1.0, 52.0),
            _ => Vec3::new(20.0 + r.range(-4.0, 4.0), -25.0, 75.0),
        }
    }
    /// From the nest's own room into the world.
    pub fn nest_place(&self, nest: u16, at: Vec3) -> Vec3 {
        self.land.towns[nest as usize].lots.first().map_or(at, |l| site::in_the_world(&l.stand).transform_point3(at))
    }

    /// Those it has already. Most of them are from so far off, or from so long ago, that nobody near here would know them; some are from the next town, and are looked for.
    fn whom_it_holds(&mut self, nest: u16, near: u16, held: f32, r: &mut Rng) {
        let l = house::plan();
        let n = (l.room() as f32 * held.clamp(0.0, 1.0)) as usize;
        let clock = self.clock;
        let me = (self.land.history.places[nest as usize].x, self.land.history.places[nest as usize].z);
        let mut from: Vec<(i64, u16)> = self.land.history.living().filter(|q| q.culture < 9 && !q.kept() && q.people > 8).map(|q| (((q.x - me.0) as i64).pow(2) + ((q.z - me.1) as i64).pow(2), q.id)).collect();
        from.sort_unstable();
        from.truncate(9);
        // ---- whoever is really gone from there: one in forty at the most, and never two of one house
        let mut own: Vec<Id> = vec![];
        for (_, t) in from.iter().take(3) {
            let mut v: Vec<Id> = self.towns[*t as usize].folk.iter().copied().filter(|i| self.has_a_line(*i) && !self.live.contains(i) && self.trek_of(*i).is_none() && !self.is_away(*i) && !own.contains(&self.p(*i).partner)).collect();
            let most = (self.towns[*t as usize].folk.len() / 40).min(if *t == near { 6 } else { 3 });
            for _ in 0..most { if v.is_empty() { break } let id = v.swap_remove(r.below(v.len())); own.push(id); }
        }
        for id in own.iter().take(n / 3) {
            let when = clock.t - r.range(1.0, 24.0) as f64 * DAY;
            self.is_gone(*id, nest, when, false);
            self.has_nothing_left(nest, *id, r);
            self.in_a_smock(*id, r);
            self.put_in(nest, *id, None, r);
        }
        // ---- and the others: each of them with people who still think of them, somewhere. The last few have only just come, and sit in the yard
        let more = n.saturating_sub(own.len().min(n / 3));
        let new = more.min(5 + r.below(5));
        for k in 0..more {
            let (_, t) = from[r.below(from.len())];
            let id = self.somebody_from(t, nest, r);
            // (whoever is still in the yard still has on what they came in)
            let new = k + new >= more;
            if new { self.p_mut(id).dressed = 0; } else { self.in_a_smock(id, r); }
            self.put_in(nest, id, new.then_some(crate::civ::own::nest::Form::Caged), r);
        }
    }
    /// A grown woman from a town, who has not been there for a while.
    fn somebody_from(&mut self, town: u16, nest: u16, r: &mut Rng) -> Id {
        let clock = self.clock;
        let year = clock.year_days() as f64 * DAY;
        let c = self.land.history.places[town as usize].culture;
        let kin = { let v = &self.towns[town as usize].folk; (0..12).filter_map(|_| v.get(r.below(v.len().max(1))).copied()).find(|i| *i > 1 && self.p(*i).adult(&clock) && !self.p(*i).made() && !self.p(*i).hatched()) };
        let fam = kin.map(|k| self.p(k).family.clone()).unwrap_or_default();
        let mut p = folk::newborn(folk::founder(c, false, self.seed, r), c, &fam, clock.t - r.range(19.5, 54.0) as f64 * year, nest, r);
        let id = self.people.len() as Id;
        p.id = id;
        folk::flesh_out(&mut p, &clock, r);
        let when = clock.t - r.range(8.0, 120.0) as f64 * DAY;
        if let Some(k) = kin {
            let how = if r.chance(0.4) { Kin::Sibling } else { Kin::Friend };
            p.ties.push(Tie { who: k, like: 0.8, trust: 0.8, love: 0.0, fear: 0.0, known: 0.9, debt: 0.0, last: when, kin: how });
            let q = self.p_mut(k);
            q.ties.push(Tie { who: id, like: 0.8, trust: 0.7, love: 0.0, fear: 0.0, known: 0.9, debt: 0.0, last: when, kin: how });
            q.memory.push(Memory { when, act: Deed::Vanished, by: 0, to: id, place: town, feel: -0.9, sure: 0.9, from: 0, note: String::new() });
        }
        p.memory.push(Memory { when, act: Deed::Snatched, by: 0, to: id, place: town, feel: -1.0, sure: 1.0, from: 0, note: super::words::FETCHED[r.below(super::words::FETCHED.len())].into() });
        self.people.push(p);
        self.grow();
        self.is_theirs(id, nest);
        self.has_nothing_left(nest, id, r);
        id
    }

    /// Somebody is not where they lived any more. Whoever would miss them does; if nobody saw it, all they know is that.
    pub(super) fn is_gone(&mut self, id: Id, nest: u16, when: f64, seen: bool) {
        let from = self.p(id).town;
        if let Some(w) = self.p(id).ties.iter().filter(|t| t.who > 1 && !matches!(t.kin, Kin::None | Kin::Colleague | Kin::Boss | Kin::Rival | Kin::Ex) && self.p(t.who).alive()).map(|t| t.who).next() { self.minded.push_back(w); }
        let mut r = self.rng.fork("gone");
        let m = Memory { when, act: Deed::Snatched, by: 0, to: id, place: from, feel: -1.0, sure: 1.0, from: 0, note: super::words::FETCHED[r.below(super::words::FETCHED.len())].into() };
        self.p_mut(id).remember(m);
        if !seen {
            let kin: Vec<Id> = self.p(id).ties.iter().filter(|t| t.who > 1 && (t.like > 0.35 || matches!(t.kin, Kin::Spouse | Kin::Parent | Kin::Child | Kin::Sibling))).map(|t| t.who).filter(|w| self.p(*w).alive()).collect();
            for w in kin { self.hear(w, &Memory { when, act: Deed::Vanished, by: 0, to: id, place: from, feel: -0.95, sure: 0.9, from: 0, note: String::new() }, 0); }
        }
        self.drop_errand(id);
        self.leave_post(id);
        self.is_theirs(id, nest);
    }
    /// They are one of the nest's from now on: nothing of theirs is with them any more but what they stand in, and that is not theirs either.
    fn is_theirs(&mut self, id: Id, nest: u16) {
        let was = self.p(id).town;
        self.towns[was as usize].folk.retain(|x| *x != id);
        if !self.towns[nest as usize].folk.contains(&id) { self.towns[nest as usize].folk.push(id); }
        let p = self.p_mut(id);
        (p.town, p.role, p.home, p.word) = (nest, Role::Stock, None, None);
        p.doing = Doing::Captive;
        p.need = Needs { food: 0.6, water: 0.6, sleep: 0.5, wash: 0.3, company: 0.2, fun: 0.1, comfort: 0.1, safety: 0.05, purpose: 0.1, ..Default::default() };
        p.mood.fear = 0.8;
        p.mood.sadness = 0.5;
        p.dressed = p.outfit_key();
    }
    /// What everybody has on in there who has been through the scales and past the table: what they had on under everything else, and over that a smock; and a number at the nape of their neck.
    pub(super) fn in_a_smock(&mut self, id: Id, r: &mut Rng) {
        let p = self.p_mut(id);
        p.wear.items.retain(|g| matches!(g.slot(), wardrobe::Slot::InnerTop | wardrobe::Slot::InnerBottom));
        if let Some(d) = wardrobe::def("nestshift") { p.wear.put(wardrobe::Garment::make(d, 3, r)); }
        p.dressed = p.outfit_key();
        if !p.ink.iter().any(|m| matches!(m.kind, MarkKind::Barcode)) { p.ink.push(Mark { part: 5, x: 2, y: 1, kind: MarkKind::Barcode, size: 2.0, heal: 1.0, seed: r.next_u64() as u32 }); }
    }
}

/// The side of the lot that the gate is on, as a step.
pub fn gate_way(rot: u8) -> (i32, i32) {
    DIR[rot as usize % 4]
}
