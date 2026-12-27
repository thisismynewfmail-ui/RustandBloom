//! What people know of the world because they have been there, or because somebody told
//! them: places, things left lying about, where somebody was last seen, where not to go.
//!
//! Nothing here is looked up in the town's books. A shop nobody has shown them does not
//! exist for them. One they go to every week is as firm as their own name, and one they
//! passed once is gone in a week or two. Every time over makes it fade more slowly, and
//! how it turned out decides whether they go back.

use super::item::HANDSET;
use super::mind::{Errand, Goal};
use super::person::{Id, Person, Role, PLAYER};
use super::society::{serves, Society};
use crate::civ::arch::{Cat, ARCHES, BANDSTAND, CASINO, CLUB, HOTEL, INN, MART, MUSIC_HALL, NOODLES, RESTAURANT, STREETFOOD, TAVERN, THEATRE};
use crate::time::{DAY, HOUR};
use serde::{Deserialize, Serialize};

type Place = (u16, u16);

/// What a memory of somewhere is a memory of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum About {
    /// a building, and with it everything it is good for
    Place,
    /// something lying about or growing: which item
    Thing(u16),
    /// where somebody was last seen
    Soul(Id),
    /// ground that paid for the walk
    Ground,
    /// something there to keep away from
    Dread,
    /// something in the ground or against the sky that was worth stopping for (`findings::code`)
    Sight(u32),
}

/// One thing somebody could find again.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "Row", into = "Row")]
pub struct Haunt {
    pub what: About,
    pub lot: Option<Place>,
    pub at: [f32; 3],
    /// how firm it was when last gone over, 0..1
    pub sure: f32,
    /// how it has been there: -1 never again .. 1 nowhere better
    pub worth: f32,
    pub when: f64,
    /// on how many separate occasions it has been gone over
    pub times: u16,
    /// hours of the day it has been found open, and found shut: a bit for each
    pub open: u32,
    pub shut: u32,
    /// how many people are usually there
    pub heads: f32,
    /// who said so, when they have not seen it for themselves
    pub from: Id,
}

/// The same as it is written down: whole numbers, in the order above.
type Row = (u8, u32, u32, i32, i32, i32, u8, i8, i64, u16, u32, u32, u8, u32);
const NOWHERE: u32 = u32::MAX;

impl From<Haunt> for Row {
    fn from(h: Haunt) -> Row {
        let (k, v) = match h.what { About::Place => (0, 0), About::Thing(i) => (1, i as u32), About::Soul(i) => (2, i), About::Ground => (3, 0), About::Dread => (4, 0), About::Sight(i) => (5, i) };
        let d = |x: f32| (x * 10.0).round() as i32;
        let lot = h.lot.map_or(NOWHERE, |l| (l.0 as u32) << 16 | l.1 as u32);
        (k, v, lot, d(h.at[0]), d(h.at[1]), d(h.at[2]), (h.sure * 200.0).round() as u8, (h.worth * 100.0).round() as i8, h.when.round() as i64, h.times, h.open, h.shut, h.heads.round().clamp(0.0, 255.0) as u8, h.from)
    }
}
impl From<Row> for Haunt {
    fn from(r: Row) -> Haunt {
        let what = match r.0 { 0 => About::Place, 1 => About::Thing(r.1 as u16), 2 => About::Soul(r.1), 3 => About::Ground, 5 => About::Sight(r.1), _ => About::Dread };
        let lot = (r.2 != NOWHERE).then_some(((r.2 >> 16) as u16, r.2 as u16));
        Haunt { what, lot, at: [r.3 as f32 / 10.0, r.4 as f32 / 10.0, r.5 as f32 / 10.0], sure: r.6 as f32 / 200.0, worth: r.7 as f32 / 100.0, when: r.8 as f64, times: r.9, open: r.10, shut: r.11, heads: r.12 as f32, from: r.13 }
    }
}

impl Haunt {
    pub fn new(what: About, lot: Option<Place>, at: [f32; 3], when: f64) -> Haunt {
        Haunt { what, lot, at, sure: 0.0, worth: 0.0, when, times: 1, open: 0, shut: 0, heads: 0.0, from: 0 }
    }
    /// How firmly it is still held: what was, less what the days have worn away.
    pub fn firm(&self, now: f64) -> f32 {
        let days = ((now - self.when) / DAY).max(0.0) as f32;
        let lasts = match self.what {
            // people move about; a thing left lying may be gone tomorrow
            About::Soul(_) => 1.5 + 0.8 * self.times as f32,
            About::Thing(_) => 2.5 + self.times as f32,
            // a fright is not worn down like an address
            About::Dread => 14.0 + 8.0 * self.times as f32,
            // nobody forgets where the gold was
            About::Sight(_) => 40.0 + 10.0 * self.times as f32,
            _ => 2.5 + 3.5 * self.times as f32,
        };
        self.sure * (-days / lasts).exp()
    }
    fn is(&self, o: &Haunt) -> bool {
        self.what == o.what && match self.what {
            About::Place => self.lot == o.lot,
            About::Soul(_) => true,
            About::Dread if self.lot.is_some() || o.lot.is_some() => self.lot == o.lot,
            About::Thing(_) => (self.at[0] - o.at[0]).hypot(self.at[2] - o.at[2]) < 2.5,
            _ => (self.at[0] - o.at[0]).hypot(self.at[2] - o.at[2]) < 24.0,
        }
    }
    /// How many of a kind there is room for in one head.
    fn most(&self) -> usize {
        match self.what { About::Place => 24, About::Soul(_) => 9, About::Thing(_) => 5, About::Ground => 3, About::Dread => 5, About::Sight(_) => 6 }
    }
    fn kind(&self) -> u8 {
        match self.what { About::Place => 0, About::Thing(_) => 1, About::Soul(_) => 2, About::Ground => 3, About::Dread => 4, About::Sight(_) => 5 }
    }
}

/// What somebody goes somewhere for, in a word that fits after "the place for".
pub fn good_for(g: Goal) -> &'static str {
    match g {
        Goal::Eat => "food", Goal::Drink => "water", Goal::Drinkup => "drink", Goal::Shop => "shopping", Goal::Fun => "fun", Goal::Read => "books", Goal::Wash => "washing", Goal::Heal => "doctoring",
        Goal::Worship => "quiet prayer", Goal::Rest => "sitting down", Goal::Play => "games", Goal::Stroll => "walking", Goal::Work => "work", Goal::Learn => "learning", Goal::Relieve => "privacy", Goal::Guard | Goal::Report => "help",
        Goal::Arm => "blades and guns",
        _ => "company",
    }
}

/// Somewhere one person has told another about, for whoever is putting it into words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tip {
    pub h: Haunt,
    /// what they were told it is good for
    pub goal: Option<Goal>,
}

impl Person {
    pub fn place(&self, l: Place) -> Option<&Haunt> {
        self.haunts.iter().find(|h| h.what == About::Place && h.lot == Some(l))
    }
    pub fn last_saw(&self, who: Id) -> Option<&Haunt> {
        self.haunts.iter().find(|h| h.what == About::Soul(who))
    }
    /// Go over something again, or take it in for the first time. `by` is how strong an
    /// impression it makes, 0 to 1.
    pub fn impress(&mut self, h: Haunt, by: f32) -> &mut Haunt {
        let now = h.when;
        if let Some(i) = self.haunts.iter().position(|o| o.is(&h)) {
            let o = &mut self.haunts[i];
            let f = o.firm(now);
            o.sure = (f + (1.0 - f) * by).min(1.0);
            if now - o.when > 0.3 * DAY {
                o.times = o.times.saturating_add(1);
            }
            o.when = now;
            o.lot = h.lot.or(o.lot);
            o.at = h.at;
            o.open |= h.open;
            o.shut |= h.shut;
            // seen for themselves, whatever they were told
            if h.from == 0 {
                o.from = 0;
            }
            return &mut self.haunts[i];
        }
        let k = h.kind();
        if self.haunts.iter().filter(|o| o.kind() == k).count() >= h.most() {
            // the least of them makes room
            let v = |o: &Haunt| o.firm(now) * (0.35 + o.worth.abs());
            if let Some(i) = self.haunts.iter().enumerate().filter(|o| o.1.kind() == k).min_by(|a, b| v(a.1).total_cmp(&v(b.1))).map(|o| o.0) {
                self.haunts.swap_remove(i);
            }
        }
        self.haunts.push(Haunt { sure: by.clamp(0.0, 1.0), ..h });
        self.haunts.last_mut().expect("just pushed")
    }
    /// It was not there after all.
    pub fn unlearn(&mut self, what: About, at: [f32; 3]) {
        self.haunts.retain(|h| h.what != what || (h.at[0] - at[0]).hypot(h.at[2] - at[2]) > 3.0);
    }
    /// The nearest thing to dread within reach of a spot, 0 nothing .. 1 the worst: somewhere something happened, or
    /// where they last saw whoever did it.
    pub fn dreads(&self, at: [f32; 3], now: f64) -> f32 {
        self.haunts.iter().filter(|h| h.what == About::Dread).map(|h| { let d = (h.at[0] - at[0]).hypot(h.at[2] - at[2]); h.firm(now) * -h.worth.min(0.0) * (1.0 - d / 26.0).max(0.0) }).fold(self.shuns(at, now), f32::max)
    }
}

/// The hours anybody would guess such a place keeps, never having been.
fn custom(a: u16) -> (f32, f32) {
    match crate::civ::arch::kin(a) {
        TAVERN | INN | HOTEL | CLUB | CASINO => (17.0, 25.0),
        THEATRE | MUSIC_HALL => (18.0, 23.0),
        RESTAURANT | NOODLES | STREETFOOD => (11.5, 22.0),
        MART | BANDSTAND => (0.0, 24.0),
        _ if matches!(ARCHES[a as usize].cat, Cat::Shop | Cat::Craft) => (8.5, 17.5),
        _ => (0.0, 24.0),
    }
}

/// What a need sends people looking for.
const WANTS: [(&str, Goal); 8] = [("food", Goal::Eat), ("water", Goal::Drink), ("relief", Goal::Relieve), ("wash", Goal::Wash), ("fun", Goal::Drinkup), ("company", Goal::Chat), ("comfort", Goal::Rest), ("purpose", Goal::Worship)];

impl Society {
    /// How sure somebody is that they would find a door shut at this hour, 0..1.
    pub fn thinks_shut(&self, h: &Haunt, hour: f32) -> f32 {
        let bit = 1u32 << (hour.rem_euclid(24.0) as u32).min(23);
        match (h.open & bit != 0, h.shut & bit != 0) {
            (true, false) => 0.0,
            (false, true) => 0.95,
            // it has been both: they are not to be relied on
            (true, true) => 0.4,
            _ => {
                let (a, b) = h.lot.map_or((0.0, 24.0), |l| custom(self.arch(l)));
                if (hour >= a && hour < b) || hour + 24.0 < b { 0.1 } else { 0.7 }
            }
        }
    }

    /// What somebody who has lived here for years would know without being told.
    pub fn settle_in(&mut self, id: Id) {
        let i = id as usize;
        if self.people[i].made() {
            self.shown_round(id);
            return;
        }
        let (clock, now) = (self.clock, self.clock.t);
        let (town, at) = (self.people[i].town, self.people[i].home.map_or(self.people[i].at, |h| self.entry((h.town, h.lot))));
        let age = self.people[i].age(&clock);
        let Some(t) = self.land.towns.get(town as usize).cloned() else { return };
        if age < 3.0 || t.lots.is_empty() {
            return;
        }
        let new = self.people[i].pheno().temper.novelty;
        let grown = age >= 18.0;
        let minor = [Goal::Eat, Goal::Drink, Goal::Relieve, Goal::Wash, Goal::Play, Goal::Learn, Goal::Heal, Goal::Worship, Goal::Stroll];
        let adult = [Goal::Eat, Goal::Drink, Goal::Relieve, Goal::Wash, Goal::Shop, Goal::Drinkup, Goal::Heal, Goal::Worship, Goal::Stroll, Goal::Chat, Goal::Fun, Goal::Read, Goal::Guard, Goal::Mourn];
        let mut know: Vec<(u16, f32)> = vec![];
        // the two nearest of each kind, more or less
        let near = |g: Goal| {
            let mut v: Vec<(f32, u16)> = self.towns[town as usize].uses[g as usize]
                .iter()
                .map(|l| {
                    let e = t.lots[*l as usize].entry;
                    ((e[0] as f32 - at[0]).hypot(e[2] as f32 - at[2]) * (0.7 + 0.6 * crate::rng::hash01(id as u64, &[*l as i64, 7])), *l)
                })
                .collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            v.into_iter().take(2).map(|(d, l)| (l, d)).collect::<Vec<_>>()
        };
        for g in if grown { &adult[..] } else { &minor[..] } {
            know.extend(near(*g));
        }
        // where the lights are everybody knows who is old enough, whatever they think of it
        if grown {
            let lit: Vec<u16> = self.towns[town as usize].uses[Goal::Drinkup as usize].iter().chain(&self.towns[town as usize].uses[Goal::Fun as usize]).copied()
                .filter(|l| super::hours::merry(self.arch((town, *l))) && self.quarter_of((town, *l)) == Some(crate::civ::ward::Quarter::Night)).collect();
            for l in lit {
                if know.iter().all(|k| k.0 != l) && crate::rng::hash01(id as u64 ^ 0x116, &[l as i64]) < 0.6 {
                    let e = t.lots[l as usize].entry;
                    know.push((l, (e[0] as f32 - at[0]).hypot(e[2] as f32 - at[2]) * 0.6));
                }
            }
        }
        // and some they simply came across. (Where a blade or a gun is to be had is among those: there is only so much
        // room in a head, and nobody forgets for it where the watch is)
        let arms = if grown { near(Goal::Arm) } else { vec![] };
        for _ in arms.len()..(2.0 + 3.0 * (1.0 + new).max(0.0) + (age / 20.0).min(3.0)) as usize {
            let l = self.rng.below(t.lots.len());
            let e = t.lots[l].entry;
            know.push((l as u16, (e[0] as f32 - at[0]).hypot(e[2] as f32 - at[2])));
        }
        know.extend(arms);
        let post = self.people[i].post.filter(|p| p.town == town).map(|p| p.lot);
        for (l, d) in know {
            let k = (town, l);
            if !self.land.stands(k) || self.people[i].place(k).is_some() {
                continue;
            }
            let near = (1.0 - d / 260.0).clamp(0.1, 1.0);
            let (mut open, mut shut) = (0u32, 0u32);
            if let Some(f) = self.lots.get(&k) {
                for h in 0..24 {
                    if f.is_open(h as f32 + 0.5) { open |= 1 << h } else { shut |= 1 << h }
                }
            }
            let r = [self.rng.f32(), self.rng.f32(), self.rng.f32()];
            let times = ((4.0 + age.min(60.0) * 0.8) * near * (0.5 + r[0])) as u16 + 1;
            let h = Haunt { worth: 0.12 + (r[1] - 0.4) * 0.6, when: now - r[2] as f64 * DAY * (1.0 + 3.0 * (1.0 - near) as f64), times, open, shut, heads: 1.0, ..Haunt::new(About::Place, Some(k), self.entry(k), now) };
            self.people[i].impress(h, if Some(l) == post { 1.0 } else { 0.55 + 0.45 * near });
        }
    }

    /// Everybody who lives anywhere, and has nothing in their head yet about where.
    pub fn settle_everybody(&mut self) {
        for i in 2..self.people.len() as Id {
            if self.people[i as usize].alive() && self.people[i as usize].haunts.is_empty() && self.people[i as usize].role != Role::Stock {
                self.settle_in(i);
            }
        }
    }

    /// Doorways passed on the way from one place to another are half taken in.
    pub fn glimpse(&mut self, id: Id, from: [f32; 3], to: [f32; 3]) {
        let town = self.people[id as usize].town;
        let Some(t) = self.land.towns.get(town as usize).cloned() else { return };
        let (dx, dz) = (to[0] - from[0], to[2] - from[2]);
        let len2 = dx * dx + dz * dz;
        if t.lots.is_empty() || len2 < 25.0 {
            return;
        }
        for _ in 0..8 {
            let l = self.rng.below(t.lots.len());
            let e = t.lots[l].entry;
            let (px, pz) = (e[0] as f32 - from[0], e[2] as f32 - from[2]);
            let k = ((px * dx + pz * dz) / len2).clamp(0.0, 1.0);
            if (px - dx * k).hypot(pz - dz * k) < 15.0 {
                self.pass_by(id, (town, l as u16), 0.10);
            }
        }
    }
    /// Notice what a building is, in passing.
    pub fn pass_by(&mut self, id: Id, l: Place, by: f32) {
        if serves(self.arch(l)).is_empty() || !self.land.stands(l) {
            return;
        }
        let h = Haunt::new(About::Place, Some(l), self.entry(l), self.clock.t);
        self.people[id as usize].impress(h, by);
    }
    /// They saw somebody who matters to them, or might one day.
    pub fn sighted(&mut self, id: Id, who: Id, lot: Option<Place>, at: [f32; 3], by: f32) {
        if who == id || who == 0 {
            return;
        }
        let q = &self.people[id as usize];
        let role = self.p(who).role;
        let near = q.tie(who).map_or(0.0, |t| t.like.abs().max(t.love).max(t.fear) + t.known * 0.3);
        if near < 0.3 && !role.law() && !matches!(role, Role::Medic | Role::Nurse) {
            return;
        }
        let worth = q.tie(who).map_or(0.0, |t| (t.like - t.fear).clamp(-1.0, 1.0));
        let h = Haunt { worth, ..Haunt::new(About::Soul(who), lot, at, self.clock.t) };
        self.people[id as usize].impress(h, by).worth = worth;
    }

    /// Is the door open to a caller at the hour they get there? (What is so, not what
    /// anybody thinks.)
    pub fn received(&self, l: Place, t: f64) -> bool {
        self.keeps_open(l, t)
    }

    /// Coming away from somewhere: what they will think of it next time.
    pub fn been(&mut self, id: Id, e: &Errand, hours: f32, went: f32) {
        self.glimpse(id, e.from, e.to);
        let i = id as usize;
        let now = self.clock.t;
        if matches!(e.goal, Goal::Forage) && hours > 0.2 {
            let h = Haunt { worth: went, ..Haunt::new(About::Ground, None, e.to, now) };
            let h = self.people[i].impress(h, 0.5);
            h.worth += (went - h.worth) * 0.4;
            return;
        }
        let Some(l) = e.lot else { return };
        let bit = 1u32 << (((e.arrive / HOUR) % 24.0) as u32).min(23);
        let open = self.received(l, e.arrive);
        let home = self.people[i].home.is_some_and(|h| (h.town, h.lot) == l);
        let v: Vec<Id> = self.present(l).filter(|x| *x != id).take(12).collect();
        if !home {
            let h = Haunt::new(About::Place, Some(l), self.entry(l), now);
            let h = self.people[i].impress(h, 0.45);
            if open {
                h.open |= bit;
                h.shut &= !bit;
            } else {
                h.shut |= bit;
                h.open &= !bit;
            }
            let went = if open { went } else { -0.35 };
            h.worth = (h.worth + (went - h.worth) * 0.22).clamp(-1.0, 1.0);
            h.heads += (v.len() as f32 - h.heads) * 0.3;
        }
        let at = e.to;
        for w in v {
            self.sighted(id, w, Some(l), at, 0.6);
        }
    }

    /// Where somebody would go looking for another: the last place they saw them, if that
    /// was not long ago, and otherwise the house, if they know it.
    pub fn would_look(&self, id: Id, who: Id) -> Option<(Option<Place>, [f32; 3])> {
        let q = self.p(id);
        let o = self.p(who);
        if let Some(h) = q.last_saw(who).filter(|h| self.clock.t - h.when < 1.2 * HOUR) {
            return Some((h.lot, h.at));
        }
        let t = q.tie(who);
        let kin = t.is_some_and(|t| !matches!(t.kin, super::person::Kin::None));
        if t.is_some_and(|t| t.known > 0.22) || kin {
            // one knows roughly when a friend is at work
            let hour = self.clock.hour();
            let (a, b) = o.shift();
            if let Some(p) = o.post.filter(|_| hour >= a && hour < b) {
                return Some((Some((p.town, p.lot)), self.entry((p.town, p.lot))));
            }
            if let Some(h) = o.home {
                return Some((Some((h.town, h.lot)), self.entry((h.town, h.lot))));
            }
        }
        q.last_saw(who).filter(|h| h.firm(self.clock.t) > 0.15).map(|h| (h.lot, h.at))
    }

    /// The best place somebody knows of for something, as they see it.
    pub fn knows_for(&self, id: Id, g: Goal) -> Option<(f32, Place)> {
        let q = self.p(id);
        let now = self.clock.t;
        q.haunts
            .iter()
            .filter(|h| h.what == About::Place)
            .filter_map(|h| h.lot.map(|l| (h, l)))
            .filter(|(_, l)| l.0 == q.town && serves(self.arch(*l)).contains(&g))
            .map(|(h, l)| (h.firm(now) * (0.6 + h.worth), l))
            .filter(|v| v.0 > 0.08)
            .max_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Nobody has told them and they have never seen one: ask whoever is about, ring a
    /// friend, or go out and look.
    pub fn look_for(&mut self, id: Id, g: Goal) -> Option<Place> {
        let i = id as usize;
        let now = self.clock.t;
        let (town, at) = (self.people[i].town, self.people[i].at);
        let mut ask: Vec<Id> = self.land.lot_at(at[0] as i32, at[2] as i32).map(|l| self.present(l).filter(|x| *x != id && *x != PLAYER).take(4).collect()).unwrap_or_default();
        if self.people[i].bag.count(HANDSET) > 0 {
            ask.extend(self.people[i].ties.iter().filter(|t| t.like > 0.3 && t.who > 1).map(|t| t.who).filter(|w| { let p = self.p(*w); p.alive() && p.town == town && p.bag.count(HANDSET) > 0 }).take(3));
        }
        for w in ask {
            if self.p(w).tie(id).is_some_and(|t| t.like < -0.3) {
                continue;
            }
            if let Some((_, l)) = self.knows_for(w, g).filter(|(v, l)| *v > 0.2 && self.people[i].place(*l).is_none_or(|h| h.worth > -0.3)) {
                let told = Haunt { from: w, worth: self.p(w).place(l).map_or(0.0, |h| h.worth * 0.6), times: 1, when: now, ..Haunt::new(About::Place, Some(l), self.entry(l), now) };
                self.people[i].impress(told, 0.55);
                return Some(l);
            }
        }
        // there is a post on the corner, and somebody in it who has been asked that before, and does not forget anything
        if let Some((w, l)) = self.whom_to_ask(id).and_then(|w| {
            let t = &self.land.towns[town as usize];
            let far = |l: &u16| { let e = t.lots[*l as usize].entry; (e[0] as f32 - at[0]).hypot(e[2] as f32 - at[2]) };
            let l = self.towns[town as usize].uses[g as usize].iter().copied().filter(|l| self.land.stands((town, *l)) && self.people[i].place((town, *l)).is_none_or(|h| h.worth > -0.3)).min_by(|a, b| far(a).total_cmp(&far(b)))?;
            Some((w, (town, l)))
        }) {
            let told = Haunt { from: w, worth: 0.2, times: 1, when: now, ..Haunt::new(About::Place, Some(l), self.entry(l), now) };
            self.people[i].impress(told, 0.55);
            let k = self.p_mut(w).perch_mut();
            (k.done, k.quiet) = (k.done.saturating_add(1), 0.0);
            self.p_mut(w).tie_mut(id, now).known += 0.03;
            self.p_mut(id).tie_mut(w, now).known += 0.03;
            return Some(l);
        }
        // out into the street, then, and look at the signs
        let nose = 70.0 + 45.0 * self.people[i].pheno().temper.novelty.clamp(-1.0, 2.0);
        let t = self.land.towns[town as usize].clone();
        let near = |l: u16| { let e = t.lots[l as usize].entry; (e[0] as f32 - at[0]).hypot(e[2] as f32 - at[2]) };
        let best = self.towns[town as usize].uses[g as usize].iter().copied().filter(|l| self.people[i].place((town, *l)).is_none() && self.land.stands((town, *l))).map(|l| (near(l), l)).filter(|v| v.0 < nose).min_by(|a, b| a.0.total_cmp(&b.0));
        for _ in 0..6 {
            // whatever else, they have seen a few more doors
            let l = self.rng.below(t.lots.len().max(1)) as u16;
            if (l as usize) < t.lots.len() && near(l) < nose {
                self.pass_by(id, (town, l), 0.25);
            }
        }
        let l = (town, best?.1);
        self.pass_by(id, l, 0.35);
        Some(l)
    }

    /// Tell them of somewhere worth knowing: what they are short of, somewhere to keep
    /// away from, or simply the best place in town.
    pub fn share(&mut self, a: Id, b: Id) -> Option<Tip> {
        let now = self.clock.t;
        let (pa, pb) = (self.p(a), self.p(b));
        if a < 2 || pa.town != pb.town || pa.tie(b).is_some_and(|t| t.like < -0.2) {
            return None;
        }
        let known = |h: &Haunt| pb.haunts.iter().any(|o| o.is(h) && o.firm(now) > 0.25);
        let mut tip: Option<Tip> = None;
        let mut low: Vec<(f32, Goal)> = WANTS.iter().map(|(n, g)| (pb.need.get(n), *g)).filter(|v| v.0 < 0.55).collect();
        if pb.body.plight() > 0.15 {
            low.push((0.0, Goal::Heal));
        }
        low.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, g) in low {
            if self.knows_for(b, g).is_none_or(|v| v.0 < 0.2) {
                if let Some((v, l)) = self.knows_for(a, g) {
                    if v > 0.2 {
                        tip = pa.place(l).map(|h| Tip { h: *h, goal: Some(g) });
                        break;
                    }
                }
            }
        }
        // a warning
        let tip = tip.or_else(|| pa.haunts.iter().filter(|h| h.what == About::Dread && h.firm(now) > 0.4 && !known(h)).max_by(|x, y| x.firm(now).total_cmp(&y.firm(now))).map(|h| Tip { h: *h, goal: None }));
        // something they have seen that is not on anybody's map
        let seen = if tip.is_none() { self.pass_on(a, b) } else { None };
        let (pa, pb) = (self.p(a), self.p(b));
        let known = |h: &Haunt| pb.haunts.iter().any(|o| o.is(h) && o.firm(now) > 0.25);
        let tip = tip.or(seen.map(|h| Tip { h, goal: None }));
        // or somewhere they cannot stop talking about
        let tip = tip.or_else(|| pa.haunts.iter().filter(|h| h.what == About::Place && h.worth > 0.42 && h.firm(now) > 0.4 && !known(h)).max_by(|x, y| x.worth.total_cmp(&y.worth)).map(|h| Tip { h: *h, goal: h.lot.and_then(|l| serves(self.arch(l)).first().copied()) }))?;
        let trust = pb.tie(a).map_or(0.45, |t| (0.5 + 0.4 * t.trust + 0.2 * t.like).clamp(0.1, 1.0));
        let told = Haunt { from: a, worth: tip.h.worth * 0.6 * trust, times: 1, when: now, sure: 0.0, ..tip.h };
        self.p_mut(b).impress(told, 0.6 * trust);
        Some(tip)
    }

    /// How somebody would put it, from where they stand.
    pub fn put(&self, t: &Tip, from: [f32; 3]) -> super::talk::Topic {
        use super::talk::Topic;
        let way = self.whereabouts_of(&t.h, from);
        if let About::Sight(c) = t.h.what {
            return Topic::Sight(super::findings::words(c).into(), way);
        }
        match t.h.lot.filter(|_| t.h.what == About::Place) {
            None => Topic::Avoid(way),
            Some(l) => {
                let name = self.lots.get(&l).map(|f| if f.name.starts_with(char::is_lowercase) { format!("the {}", f.name) } else { f.name.clone() }).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("the {}", crate::civ::arch::ARCHES[self.arch(l) as usize].name));
                Topic::Where(name, t.goal.map_or("company", good_for), way)
            }
        }
    }

    /// The words for where something is, from where somebody stands.
    pub fn whereabouts_of(&self, h: &Haunt, from: [f32; 3]) -> String {
        let (dx, dz) = (h.at[0] - from[0], h.at[2] - from[2]);
        let d = dx.hypot(dz);
        let way = super::talk::compass(dx as i32, dz as i32);
        let on = self.address(h.at, 26.0);
        let on = if on.is_empty() { on } else { format!(", {on}") };
        if d < 14.0 { "just here".into() } else if d < 60.0 { format!("a little way {way}{on}") } else if d < 180.0 { format!("over to the {way}{on}") } else { format!("a good walk {way}{on}") }
    }
    /// Where a spot is, as one says it to somebody who has to find it: "on Butter Row, in Cheapacre". Nothing, where nobody
    /// has given anything a name.
    pub fn address(&self, at: [f32; 3], far: f32) -> String {
        let Some(t) = self.land.map_at(at[0] as i32, at[2] as i32) else { return String::new() };
        match (t.street_name(at[0], at[2], far), t.ward_at(at[0] as i32, at[2] as i32).map(|w| w.name.as_str())) {
            (Some(s), Some(w)) if s != w => format!("on {s}, in {w}"),
            (Some(s), _) => format!("on {s}"),
            (None, Some(w)) => format!("in {w}"),
            _ => String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;

    #[test]
    fn once_is_forgotten_and_often_is_not() {
        let mut p = world(5).people.remove(40);
        p.haunts.clear();
        let h = |d: f64| Haunt::new(About::Place, Some((0, 3)), [1.0, 2.0, 3.0], d * DAY);
        p.impress(h(0.0), 0.5);
        assert!(p.haunts[0].firm(DAY) > 0.35 && p.haunts[0].firm(20.0 * DAY) < 0.05, "one look is gone in weeks");
        for d in 1..12 {
            p.impress(h(d as f64), 0.5);
        }
        assert_eq!((p.haunts.len(), p.haunts[0].times), (1, 12));
        assert!(p.haunts[0].firm(40.0 * DAY) > 0.4, "a dozen visits are not: {}", p.haunts[0].firm(40.0 * DAY));
        // there is only so much room, and the faintest goes first
        for k in 0..60u16 {
            p.impress(Haunt::new(About::Place, Some((0, 10 + k)), [k as f32 * 30.0, 0.0, 0.0], 12.0 * DAY), 0.2);
        }
        assert!(p.haunts.len() <= 24 && p.place((0, 3)).is_some());
    }

    #[test]
    fn written_down_and_read_back() {
        let h = Haunt { sure: 0.5, worth: -0.25, times: 7, open: 0xFF00, shut: 3, heads: 4.0, from: 12, ..Haunt::new(About::Soul(88), Some((3, 200)), [-120.5, 64.0, 7.5], 900.0) };
        let t = serde_json::to_string(&h).expect("written");
        assert!(t.len() < 90, "{t}");
        assert_eq!(serde_json::from_str::<Haunt>(&t).expect("read"), h);
    }

    /// A stranger knows of nothing, asks, looks, and by the end of a week has a town.
    #[test]
    fn a_stranger_learns_a_town() {
        let mut s = world(5);
        let town = (0..s.towns.len() as u16).max_by_key(|t| s.towns[*t as usize].folk.len()).expect("a town");
        let c = s.land.history.places[town as usize].culture;
        let at = s.entry((town, 0));
        let id = s.conjure(c, true, 31.0, town, Role::None, at);
        s.p_mut(id).coins = 200.0;
        let before = s.p(id).haunts.iter().filter(|h| h.what == About::Place).count();
        let old = (2..s.people.len() as Id).find(|i| *i != id && s.p(*i).town == town && s.p(*i).alive() && s.p(*i).adult(&s.clock)).expect("a neighbour");
        assert!(before < 8, "knows {before} places already");
        assert!(s.p(old).haunts.iter().filter(|h| h.what == About::Place).count() > 9, "a neighbour knows {}", s.p(old).haunts.len());
        s.advance(s.clock.t + 7.0 * DAY);
        if !s.p(id).alive() {
            return;
        }
        let now = s.clock.t;
        let v: Vec<&Haunt> = s.p(id).haunts.iter().filter(|h| h.what == About::Place && h.firm(now) > 0.2).collect();
        assert!(v.len() > before.max(5), "after a week still only {}", v.len());
        assert!(v.iter().any(|h| h.times > 2), "and goes back to some of them");
    }
}
