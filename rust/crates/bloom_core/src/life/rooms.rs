//! What a room is for.
//!
//! Four walls, a roof and a door make a room; whatever stands in it to be worked at
//! makes it a bakery, a forge or a surgery. Nobody has to say so: the first time a bench
//! is used indoors the place is looked over, given a name, and from then on it has a
//! till, shelves, customers, and room for as many hands as it has benches.

use super::folk::{self, Firm};
use super::hands::Box_;
use super::item::{self, *};
use super::market;
use super::person::{Id, *};
use super::society::Society;
use super::stage::{Event, Stage};
use super::water::Cell;
use crate::civ::arch::{self, *};
use crate::civ::history::Kind as Size;
use crate::world::block::*;
use crate::world::chunk::Reader;
use crate::world::props::{self, Use};
use glam::Vec3;
use rustc_hash::FxHashSet;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Somebody's own place of business, wherever they chose to build it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Premises {
    pub id: u32,
    pub owner: Id,
    pub trade: u16,
    pub lo: Cell,
    pub hi: Cell,
    pub door: Cell,
    pub benches: Vec<(Cell, u16)>,
    pub firm: Firm,
    pub hands: Vec<Id>,
    /// 0 a shed .. 1 people cross the road to look
    pub looks: f32,
    /// days the hands have gone unpaid
    #[serde(default)]
    pub owing: u8,
}
impl Premises {
    pub fn holds(&self, c: Cell) -> bool {
        c.0 >= self.lo.0 - 1 && c.1 >= self.lo.1 - 1 && c.2 >= self.lo.2 - 1 && c.0 <= self.hi.0 + 1 && c.1 <= self.hi.1 + 1 && c.2 <= self.hi.2 + 1
    }
}

/// What a look round finds.
#[derive(Clone, Debug, PartialEq)]
pub struct Survey {
    pub lo: Cell,
    pub hi: Cell,
    pub doors: Vec<Cell>,
    pub benches: Vec<(Cell, u16)>,
    pub floor: usize,
    pub seats: usize,
    pub beds: usize,
    pub looks: f32,
}

/// Why a place will not do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flaw { Open, Cramped, NoDoor }
impl Flaw {
    pub fn text(self) -> &'static str {
        match self { Flaw::Open => "It is open to the weather: wall it in and roof it over, and it could be a business.", Flaw::Cramped => "There is not room to swing a cat in here, let alone a hammer.", Flaw::NoDoor => "A place of business wants a door." }
    }
}

pub use crate::civ::plan::trade_of;

/// What the next grade of a bench asks for.
pub fn upgrade(grade: u8) -> Option<&'static [(u16, u16)]> {
    match grade {
        0 => Some(&[(IRON_INGOT, 4), (NAILS, 8)]),
        1 => Some(&[(COPPER_INGOT, 4), (GEAR, 3), (LEATHER, 2)]),
        2 => Some(&[(GOLD_INGOT, 1), (GEAR, 6), (SPRING, 4)]),
        _ => None,
    }
}
pub const GRADES: [&str; 4] = ["plain", "sound", "fine", "master's"];

impl Stage {
    /// Walk the inside of a room from one spot in it.
    pub fn survey(&self, from: Cell) -> Result<Survey, Flaw> {
        let mut r = Reader::new(&self.store);
        let kind = |s: State| fast()[id(s) as usize].kind;
        let free = |s: State| passable(s) && kind(s) != Kind::Door;
        let mut open = VecDeque::new();
        for d in [(0, 1, 0), (1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1), (0, 0, 0)] {
            let c = (from.0 + d.0, from.1 + d.1, from.2 + d.2);
            if free(r.get(c.0, c.1, c.2)) {
                open.push_back(c);
                break;
            }
        }
        let mut seen: FxHashSet<Cell> = open.iter().copied().collect();
        let mut v = Survey { lo: from, hi: from, doors: vec![], benches: vec![], floor: 0, seats: 0, beds: 0, looks: 0.0 };
        let mut stuff: FxHashSet<u16> = Default::default();
        let mut light = 0.0f32;
        while let Some(c) = open.pop_front() {
            if seen.len() > 2200 || r.top(c.0, c.2).is_none_or(|t| t <= c.1) {
                return Err(Flaw::Open);
            }
            v.lo = (v.lo.0.min(c.0), v.lo.1.min(c.1), v.lo.2.min(c.2));
            v.hi = (v.hi.0.max(c.0), v.hi.1.max(c.1), v.hi.2.max(c.2));
            if !free(r.get(c.0, c.1 - 1, c.2)) {
                v.floor += 1;
                stuff.insert(id(r.get(c.0, c.1 - 1, c.2)));
            }
            light += (r.light(c.0, c.1, c.2) & 0xFFF != 0) as u8 as f32;
            for d in [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1), (0, 1, 0), (0, -1, 0)] {
                let n = (c.0 + d.0, c.1 + d.1, c.2 + d.2);
                let s = r.get(n.0, n.1, n.2);
                match kind(s) {
                    Kind::Door => {
                        let foot = if meta(s) & 8 != 0 { (n.0, n.1 - 1, n.2) } else { n };
                        if !v.doors.contains(&foot) {
                            v.doors.push(foot);
                        }
                    }
                    Kind::Model => {
                        if !v.benches.iter().any(|b| b.0 == n) {
                            v.benches.push((n, id(s)));
                            v.beds += (id(s) == ST_BED) as usize;
                        }
                    }
                    _ if free(s) => {
                        if seen.insert(n) {
                            open.push_back(n);
                        }
                    }
                    _ => { stuff.insert(id(s)); }
                }
            }
        }
        if v.floor < 6 || seen.len() < 14 {
            return Err(Flaw::Cramped);
        }
        if v.doors.is_empty() {
            return Err(Flaw::NoDoor);
        }
        let mut charm = 0.0;
        for cx in v.lo.0 >> 5..=v.hi.0 >> 5 {
            for cz in v.lo.2 >> 5..=v.hi.2 >> 5 {
                let Some(c) = self.store.col(cx, cz) else { continue };
                for q in &c.read().props {
                    let at = (q.pos[0].floor() as i32, q.pos[1].floor() as i32, q.pos[2].floor() as i32);
                    if at.0 < v.lo.0 || at.0 > v.hi.0 || at.1 < v.lo.1 || at.1 > v.hi.1 || at.2 < v.lo.2 || at.2 > v.hi.2 {
                        continue;
                    }
                    let d = &props::DEFS[q.kind as usize];
                    v.seats += matches!(d.what, Use::Sit(_)) as usize;
                    v.beds += matches!(d.what, Use::Sleep(_)) as usize;
                    charm += d.beauty;
                }
            }
        }
        // space, variety, light and things worth looking at
        let n = seen.len() as f32;
        v.looks = ((v.floor as f32 / 60.0).min(0.25) + (stuff.len() as f32 / 9.0).min(0.25) + (light / n) * 0.25 + (charm / 6.0).min(0.25)).clamp(0.0, 1.0);
        Ok(v)
    }

    /// A bench has been put to use. If the room round it is somebody's own, know it for
    /// what it is. Says something the first time, or when it changes.
    pub fn reckon(&mut self, bench: Cell) -> Option<String> {
        // somebody else's house: the shop it makes is theirs
        if let Some(l) = self.soc.land.lot_at(bench.0, bench.2).filter(|l| self.soc.lots.get(l).is_some_and(|f| f.owner != PLAYER && f.owner != 0)) {
            return self.somebodys(l, bench);
        }
        let was = self.soc.premises.iter().position(|q| q.holds(bench));
        let v = match self.survey(bench) {
            Ok(v) => v,
            Err(f) => {
                return match was {
                    Some(i) => {
                        let q = self.soc.premises.remove(i);
                        self.disband(q);
                        Some(f.text().into())
                    }
                    None => None,
                }
            }
        };
        let kinds: Vec<u16> = v.benches.iter().map(|b| b.1).filter(|b| *b != ST_CHEST && *b != ST_BED).collect();
        let trade = trade_of(&kinds, v.seats, v.beds)?;
        let culture = self.soc.p(PLAYER).culture;
        let given = self.soc.p(PLAYER).given.clone();
        let name = format!("{given}'s {}", arch::title(trade, culture));
        match was {
            Some(i) => {
                let q = &mut self.soc.premises[i];
                let changed = q.trade != trade;
                (q.lo, q.hi, q.door, q.looks, q.trade, q.firm.trade) = (v.lo, v.hi, v.doors[0], v.looks, trade, trade);
                q.benches = v.benches;
                if changed {
                    q.firm.name = name.clone();
                    return Some(format!("This is {name} now."));
                }
                None
            }
            None => {
                self.soc.next_room += 1;
                let firm = Firm { name: name.clone(), owner: PLAYER, stock: Bag::sized(24), open: (8.0, 19.0), trade, ..Default::default() };
                self.soc.premises.push(Premises { id: self.soc.next_room, owner: PLAYER, trade, lo: v.lo, hi: v.hi, door: v.doors[0], benches: v.benches, firm, hands: vec![], looks: v.looks, owing: 0 });
                let town = self.soc.land.town_at(bench.0, bench.2).map_or(self.soc.p(PLAYER).town, |t| t.place);
                self.soc.deed(Deed::Built, PLAYER, 0, town, None, name.clone());
                Some(format!("Four walls, a roof, a door. This is {name}."))
            }
        }
    }

    /// The same rule under another man's roof. What was drawn there is what it always was, a stove in a kitchen or a workbench in a
    /// shed; but a bench that somebody has carried in since makes a shop of the place, and whoever lives there has a trade.
    fn somebodys(&mut self, l: (u16, u16), bench: Cell) -> Option<String> {
        if ARCHES[self.soc.drawn(l) as usize].cat != Cat::Home || super::takeover::too_large(&self.soc.land.towns[l.0 as usize].lots[l.1 as usize]) {
            return None;
        }
        let v = self.survey(bench).ok()?;
        let s = self.soc.land.raise(l.0, l.1);
        let at = |c: Cell| { let (x, z) = s.stand.uncell(c.0, c.2); (x, c.1 - s.stand.y, z) };
        let new = |b: &(Cell, u16)| { let (x, y, z) = at(b.0); s.plan.c.inside(x, y, z) && id(s.plan.c.get(x, y, z)) != b.1 };
        let list: Vec<(Cell, u16)> = v.benches.into_iter().filter(|b| b.1 != ST_CHEST && b.1 != ST_BED && new(b)).collect();
        let trade = trade_of(&list.iter().map(|b| b.1).collect::<Vec<_>>(), 0, 0)?;
        // (of several, the one that makes it what it is)
        let (c, b) = *list.iter().find(|b| trade_of(&[b.1], 0, 0) == Some(trade))?;
        let (x, y, z) = at(c);
        let way = meta(self.store.get(c.0, c.1, c.2)?) & 3;
        let fit = crate::civ::plan::Fit { bench: b, at: [x as i16, y as i16, z as i16], dir: ((way as u8) + 4 - s.stand.rot) % 4 };
        let name = self.soc.turn_over(l, fit)?;
        self.sort_lamps(l);
        Some(format!("Somebody can make a living at that. This is {name} now."))
    }

    fn disband(&mut self, q: Premises) {
        for h in q.hands {
            let p = self.soc.p_mut(h);
            p.plan.retain(|s| s.at.is_none());
            p.role = Role::None;
        }
        self.me().coins += q.firm.coins;
        let at = Vec3::new(q.door.0 as f32 + 0.5, q.door.1 as f32 + 0.5, q.door.2 as f32 + 0.5);
        for s in q.firm.stock.slots.into_iter().flatten() {
            self.drop_at(s, at, Vec3::Y * 2.0);
        }
    }

    /// Money into the till, or out of it. Says how much there is now.
    pub fn till(&mut self, room: u32, put: f32) -> f32 {
        let purse = self.soc.p(PLAYER).coins;
        let Some(q) = self.soc.room_mut(room) else { return 0.0 };
        let n = put.clamp(-q.firm.coins, purse);
        q.firm.coins += n;
        let left = q.firm.coins;
        self.me().coins -= n;
        left
    }

    pub fn grade(&self, c: Cell) -> u8 {
        self.grades.get(&c).copied().unwrap_or(0)
    }
    /// Make a bench better than it was.
    pub fn improve(&mut self, c: Cell) -> Result<u8, String> {
        let g = self.grade(c);
        let Some(need) = upgrade(g) else { return Err("There is nothing left to improve.".into()) };
        if let Some((i, n)) = need.iter().find(|(i, n)| self.soc.p(PLAYER).bag.count(*i) < *n as u32) {
            return Err(format!("It wants {}.", item::some(*n, item::def(*i).name)));
        }
        for (i, n) in need {
            self.me().bag.take(*i, *n);
        }
        self.grades.insert(c, g + 1);
        self.me().practise(Skill::Craft, 1.0);
        let at = Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 1.0, c.2 as f32 + 0.5);
        self.events.push(Event::Spark { at });
        self.events.push(Event::Sound { name: "hammer", at, loud: 0.9 });
        Ok(g + 1)
    }

    /// News from the shop, once a day.
    pub fn read_ledger(&mut self) {
        for t in std::mem::take(&mut self.soc.ledger) {
            self.toast(super::tidings::Tone::Gift, t);
        }
    }
}

impl Society {
    pub fn room(&self, id: u32) -> Option<&Premises> {
        self.premises.iter().find(|q| q.id == id)
    }
    pub fn room_mut(&mut self, id: u32) -> Option<&mut Premises> {
        self.premises.iter_mut().find(|q| q.id == id)
    }
    /// A bench of the player's with nobody at it, and what whoever took it would be.
    pub fn want_hand(&self) -> Option<(u32, usize, Role)> {
        self.premises.iter().filter(|q| q.owner == PLAYER).find_map(|q| {
            let jobs: Vec<Role> = q.benches.iter().map(|b| folk::role_at(b.1, q.trade)).filter(|r| *r != Role::None).collect();
            jobs.get(q.hands.len()).map(|r| (q.id, q.hands.len(), *r))
        })
    }
    /// Somebody comes to work for the player.
    pub fn take_hand(&mut self, who: Id) -> Option<String> {
        let (room, k, role) = self.want_hand()?;
        if let Some(l) = self.p(who).post.map(|p| (p.town, p.lot)) {
            if let Some(f) = self.lots.get_mut(&l) {
                f.staff.retain(|x| *x != who);
                f.benches.iter_mut().filter(|b| b.1 == who).for_each(|b| b.1 = 0);
            }
        }
        let p = self.p_mut(who);
        (p.post, p.role) = (None, role);
        let q = self.room_mut(room)?;
        q.hands.push(who);
        let name = q.firm.name.clone();
        let bench = q.benches[k.min(q.benches.len() - 1)].0;
        self.roster(who, bench);
        Some(name)
    }
    fn roster(&mut self, who: Id, bench: Cell) {
        let at = [bench.0 as f32 + 0.5, bench.1 as f32, bench.2 as f32 + 0.5];
        let p = self.p_mut(who);
        p.plan.retain(|s| s.at.is_none());
        p.plan.insert(0, Intent { goal: super::mind::Goal::Work, lot: None, who: 0, hour: 8.0, why: "there is work to do".into(), task: 0, at: Some(at), from: 0.0 });
    }

    /// A day at the player's own places: what was made, what was sold, who was paid.
    pub fn keep_shop(&mut self) {
        let mut rooms = std::mem::take(&mut self.premises);
        let season = self.clock.season();
        for q in &mut rooms {
            let mid = ((q.lo.0 + q.hi.0) / 2, (q.lo.2 + q.hi.2) / 2);
            let near = self.land.history.living().filter(|s| s.kind != Size::Works && !self.towns[s.id as usize].folk.is_empty()).min_by_key(|s| (s.x - mid.0).pow(2) + (s.z - mid.1).pow(2)).map(|s| (s.id, ((s.x - mid.0) as f32).hypot((s.z - mid.1) as f32)));
            let Some((town, far)) = near else { continue };
            let reach = self.land.towns[town as usize].radius + 90.0;
            // ---- hands
            q.hands.retain(|h| self.p(*h).alive() && self.p(*h).role != Role::Stock);
            let mut quit = vec![];
            let mut wages = 0.0;
            for (k, h) in q.hands.clone().into_iter().enumerate() {
                let role = self.p(h).role;
                let skill = self.p(h).skill(role.skill());
                let bench = q.benches.get(k).copied().unwrap_or(q.benches[0]);
                let mut r = self.rng.fork("hand");
                market::labour(role, bench.1, skill, 8.0, season, &mut q.firm, &mut self.towns[town as usize].market, &mut r);
                if super::armoury::makes_arms(bench.1) {
                    super::armoury::sign(self.seed, (u16::MAX, q.id as u16), &mut q.firm, self.p(h).culture, skill);
                }
                self.p_mut(h).practise(role.skill(), 8.0);
                // (nobody pays for the use of what is theirs)
                let wage = if self.p(h).droid.as_ref().is_some_and(|d| d.owner == PLAYER) { 0.0 } else { role.wage() * (0.6 + 0.8 * skill) };
                if q.firm.coins >= wage {
                    q.firm.coins -= wage;
                    self.earn(h, wage);
                    wages += wage;
                } else {
                    let now = self.clock.t;
                    let t = self.p_mut(h).tie_mut(PLAYER, now);
                    t.like -= 0.12;
                    t.trust -= 0.15;
                    q.owing += 1;
                    if q.owing > 2 {
                        quit.push(h);
                    }
                }
                self.roster(h, bench.0);
            }
            for h in quit {
                q.hands.retain(|x| *x != h);
                let p = self.p_mut(h);
                p.plan.retain(|s| s.at.is_none());
                p.role = Role::None;
                self.ledger.push(format!("{} has stopped coming to work at {}. There was no pay in it.", self.p(h).given, q.firm.name));
                q.owing = 0;
            }
            if wages > 0.0 {
                q.owing = 0;
            }
            // ---- customers
            let folk: Vec<Id> = self.mortals(town as usize).collect();
            if far > reach || folk.is_empty() || q.firm.stock.is_empty() {
                continue;
            }
            let counter = q.benches.iter().any(|b| matches!(b.1, ST_COUNTER | ST_REGISTER | ST_STALL | ST_TAP | ST_ESPRESSO)) as u8 as f32;
            let tended = 0.4 + 0.6 * (!q.hands.is_empty()) as u8 as f32;
            let come = (folk.len() as f32 * 0.22 * (0.35 + q.looks) * (0.7 + 0.5 * counter) * tended).min(40.0) as usize + 1;
            let (mut took, mut sold) = (0.0, 0u32);
            for _ in 0..come {
                let who = *self.rng.pick(&folk);
                let k = self.rng.below(q.firm.stock.slots.len().max(1));
                let Some(s) = q.firm.stock.slots.get(k).and_then(|s| s.as_ref()) else { continue };
                let price = self.towns[town as usize].market.price(s.id) * s.value() / s.def().value.max(0.01) * 1.12;
                let arm = s.piece.is_some();
                let n = if arm { 1 } else { ((self.p(who).coins * 0.2 / price.max(0.05)) as u16).clamp(0, 4).min(s.n) };
                if n == 0 || who == PLAYER || self.p(who).tie(PLAYER).is_some_and(|t| t.like < -0.4) {
                    continue;
                }
                let bill = price * n as f32;
                let it = s.id;
                // a weapon is not sold to a child, nor to somebody who only came in out of the rain
                if arm && !super::armoury::would_have(self, who, &s.clone(), price) {
                    continue;
                }
                // (what they take home is what stood there, and not another of the same kind)
                let mut one = Stack { n, ..s.clone() };
                if s.n > n {
                    q.firm.stock.slots[k].iter_mut().for_each(|s| s.n -= n);
                } else {
                    q.firm.stock.slots[k] = None;
                }
                one.trade();
                self.p_mut(who).coins -= bill;
                if self.p(who).need.food < 0.6 && matches!(item::def(it).kind, What::Food { .. }) {
                    self.p_mut(who).need.food = (self.p(who).need.food + 0.3).min(1.0);
                } else {
                    if arm {
                        let lore = &mut self.p_mut(who).lore;
                        (lore.wish, lore.lack) = (None, None);
                    }
                    let _ = self.p_mut(who).bag.add(one);
                }
                q.firm.coins += bill;
                took += bill;
                sold += n as u32;
            }
            q.firm.earn = took - wages;
            if sold > 0 {
                self.ledger.push(format!("{}: {sold} sold, {took:.0} coins in the till{}.", q.firm.name, if wages > 0.0 { format!(", {wages:.0} out in wages") } else { String::new() }));
            }
        }
        self.premises = rooms;
    }
}

/// Is this box a room's shelves?
pub fn shelves(b: Box_) -> Option<u32> {
    if let Box_::Room(i) = b { Some(i) } else { None }
}

#[cfg(test)]
mod tests {
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::time::DAY;
    use crate::world::props::p;

    #[test]
    fn four_walls_a_roof_and_a_door() {
        let mut s = Stage::new(world(5), floor());
        s.soc.p_mut(PLAYER).bag = Bag::sized(36);
        let town = s.soc.land.towns.iter().position(|t| s.soc.towns[t.place as usize].folk.len() > 60).expect("a town") as u16;
        let set = |s: &Stage, c: Cell, b: State| { super::super::space::put(&s.store, c.0, c.1, c.2, b); };
        for y in 64..68 {
            for x in 0..8 {
                for z in 0..7 {
                    let wall = x == 0 || x == 7 || z == 0 || z == 6 || y == 67;
                    set(&s, (x, y, z), if wall { OAK } else { AIR });
                }
            }
        }
        let oven = (5, 64, 4);
        set(&s, oven, st(ST_OVEN, 0));
        assert_eq!(s.survey(oven), Err(Flaw::NoDoor));
        assert_eq!(s.reckon(oven), None, "not yet");
        set(&s, (3, 64, 0), st(DOOR_OAK, 0));
        set(&s, (3, 65, 0), st(DOOR_OAK, 8));
        let v = s.survey(oven).expect("a room");
        assert_eq!((v.doors.as_slice(), v.benches.len(), v.floor >= 29), (&[(3, 64, 0)][..], 1, true));
        assert!(s.reckon(oven).expect("said so").contains("bakery"));
        assert_eq!(s.reckon(oven), None, "and only once");
        // a hand, a night, and money in the till
        let who = s.soc.towns[town as usize].folk.iter().copied().find(|i| !s.soc.p(*i).made() && s.soc.p(*i).adult(&s.soc.clock) && s.soc.p(*i).role != Role::Stock).expect("somebody");
        assert_eq!(s.soc.want_hand().map(|w| w.2), Some(Role::Baker));
        assert!(s.soc.take_hand(who).expect("hired").contains("bakery"));
        assert!(s.soc.want_hand().is_none() && s.soc.p(who).plan[0].at.is_some());
        // the building stands in no town: put the nearest one on its doorstep
        let c = { let q = &s.soc.land.history.places[town as usize]; (q.x, q.z) };
        let q = &mut s.soc.premises[0];
        (q.lo.0, q.hi.0, q.lo.2, q.hi.2) = (c.0, c.0 + 6, c.1, c.1 + 6);
        // flour has to be bought before bread can be sold, and there are days on which nobody wants any
        q.firm.coins = 160.0;
        for _ in 0..4 {
            s.soc.keep_shop();
            s.soc.clock.t += DAY;
        }
        let q = &s.soc.premises[0];
        eprintln!("{:?}\n{} coins, {} loaves left", s.soc.ledger, q.firm.coins, q.firm.stock.count(goods(p::BREAD)));
        assert!(!s.soc.ledger.is_empty() && q.hands == [who]);
        // and a better oven bakes better bread
        assert!(s.improve(oven).is_err());
        s.soc.p_mut(PLAYER).bag.give(IRON_INGOT, 4);
        s.soc.p_mut(PLAYER).bag.give(NAILS, 9);
        assert_eq!((s.improve(oven), s.grade(oven), s.soc.p(PLAYER).bag.count(NAILS)), (Ok(1), 1, 1));
    }
}
