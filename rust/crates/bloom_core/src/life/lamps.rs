//! Who has a light on.
//!
//! A lamp burns because somebody is up who needs it: a kitchen for as long as anybody sits in it, a shop until it shuts,
//! a sign while there is something to be had under it, the street from dusk. So one can read a town at night from the
//! hill: which quarter has gone to bed, who cannot sleep, and where it is only beginning.
//!
//! Whoever is in sight puts lamps out with their own hand (`Step::Lamps`, `pastime`). For the rest the stage goes round,
//! a few at a time, nearest first. Ground that has only just been laid out burns every light it has, and is seen to
//! before anybody looks (`Column::tended`).

use super::estate::Place;
use super::folk::role_at;
use super::live::*;
use super::mind::Goal;
use super::person::{Role, PLAYER};
use super::society::Society;
use super::stage::*;
use crate::anim::clip::Act;
use crate::civ::arch::{self, Cat, *};
use crate::civ::canvas::Room;
use crate::civ::style::{DEEP, GRAU, HEARTH, KURO, METRO, SALT, YUKI};
use crate::civ::town::{Lot, Spot, SpotKind};
use crate::civ::ward::Quarter;
use crate::rng::hash01;
use crate::time::DAY;
use crate::world::block::{self, *};
use crate::world::props::{self, Prop, Use};
use glam::Vec3;
use rustc_hash::FxHashMap;

type Cell = (i32, i32, i32);
type Col = (i32, i32);

/// Whose business it is whether a light burns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Part {
    /// nobody's in particular: the street
    Street,
    /// the shop, the hall, the house as a whole
    House(u16, u16),
    /// one household among several, or over the shop: the number of a flat, or a storey counted from 1
    Flat(u16, u16, u16),
    /// a room that is let by the night
    Guest(u16, u16, u16),
}

struct Wick {
    at: Cell,
    /// nought for a block
    prop: u32,
    part: Part,
    /// a hearth or a stove, which is let go down when it is warm
    fire: bool,
    /// there is a place in it for somebody who sees to it, and nobody else does (`attended`)
    manned: bool,
}

#[derive(Default)]
pub struct Lamps {
    wicks: FxHashMap<Col, Vec<Wick>>,
    /// each part of a building that has lamps: in which columns, and are they burning
    parts: FxHashMap<Part, (Vec<Col>, bool)>,
    /// how the street lamps of a column burn: 0 out, 1 all of them, 2 every other one
    street: FxHashMap<Col, u8>,
    round: Vec<Part>,
    turn: usize,
    t: f32,
    /// hours have gone by at once: for so many seconds everything is seen to together, and not house by house
    rush: f32,
}
impl Lamps {
    pub(super) fn hurry(&mut self) {
        (self.rush, self.turn, self.t) = (4.0, 0, 0.0);
    }
}

/// Below what height of the sun lamps are lit.
const DUSK: f32 = 0.07;

impl Society {
    /// Is there cause for a light there, and for a fire? Nothing, where it is not for anybody else to say.
    pub fn burns(&self, p: Part) -> Option<(bool, bool)> {
        let hour = self.clock.hour();
        let chill = self.cold > 0.42 || (5.5..9.5).contains(&hour) || (16.5..21.5).contains(&hour);
        let l = match p {
            Part::Street => return None,
            Part::House(t, l) | Part::Flat(t, l, _) | Part::Guest(t, l, _) => (t, l),
        };
        let a = self.drawn(l);
        let cat = ARCHES[a as usize].cat;
        let me = self.p(PLAYER);
        // one's own lamps are one's own
        if cat == Cat::Husk || matches!(arch::kin(a), RUIN) || me.home.is_some_and(|h| (h.town, h.lot) == l) || self.lots.get(&l).is_some_and(|f| f.owner == PLAYER) {
            return None;
        }
        let day = (self.clock.t / DAY).floor() as i64;
        let on = match p {
            // (those who never shut their eyes need no lamp to see by: `awake_in`)
            Part::Flat(_, _, u) => self.present(l).filter(|i| !self.p(*i).made()).any(|i| {
                let e = self.errands[i as usize].as_ref();
                let mine = self.p(i).home.filter(|h| (h.town, h.lot) == l).and_then(|h| self.spot(l, h.spot)).is_some_and(|s| household(s.unit) == u);
                mine && e.is_some_and(|e| e.goal != Goal::Sleep)
            }),
            // somebody reading in a strange bed
            Part::Guest(_, _, u) => { let k = hash01(self.seed ^ 0x6057, &[l.0 as i64, l.1 as i64, u as i64, day]); k < 0.45 && (hour > 18.5 || hour < k * 5.0) }
            _ if cat == Cat::Home => self.awake_in(l) || many(self, l) && (5.0..23.5).contains(&hour) || {
                // one is left burning for whoever is still out, in most houses
                let who = self.lots.get(&l).map_or(0, |f| f.owner);
                hour > 16.0 && who > PLAYER && self.p(who).alive() && self.errands[who as usize].as_ref().is_some_and(|e| e.goal != Goal::Sleep) && hash01(self.seed ^ 0x1EF7, &[l.0 as i64, l.1 as i64, day]) < 0.6
            },
            _ if cat == Cat::Faith => (5.0..22.0).contains(&hour),
            _ if super::hours::sleepless(a) => true,
            // (and a family over whose kitchen there is a board now sits in it after closing time as it always did)
            _ => self.attended(l) || self.keeps_open(l, self.clock.t) && !self.barred(l) || ARCHES[self.land.towns[l.0 as usize].lots[l.1 as usize].order.arch as usize].cat == Cat::Home && self.awake_in(l),
        };
        Some((on, on && (chill || cat != Cat::Home)))
    }

    /// How the lamps of a street burn at this hour, 0 not at all, 1 every one, 2 every other one: where people go home early
    /// somebody goes round at midnight and saves the oil.
    fn street_light(&self, x: i32, z: i32) -> u8 {
        let k = hash01(self.seed ^ 0x57EE7, &[x as i64 >> 5, z as i64 >> 5]);
        if self.clock.sun_height() > DUSK + (k - 0.5) * 0.09 {
            return 0;
        }
        let hour = self.clock.hour();
        let Some(t) = self.land.map_at(x, z) else { return 1 };
        let q = t.ward_at(x, z).map(|w| w.kind);
        let late = !(5.2 + k * 0.6..22.5 + k * 1.6).contains(&hour);
        if !late || matches!(q, Some(Quarter::Night | Quarter::Harbour | Quarter::Heart | Quarter::Market | Quarter::Garrison)) || matches!(t.culture, METRO | KURO) && q.is_some() {
            return 1;
        }
        if q.is_none() && matches!(t.culture, HEARTH | GRAU | YUKI | DEEP | SALT) { 0 } else { 2 }
    }
}
/// The number a household goes by: its flat, or the storey it has to itself.
fn household(unit: u16) -> u16 {
    if unit >= 64 { unit } else { unit + 1 }
}
/// Is that a room where the people live who keep a shop, and not the shop? A storey with beds in it, over it, is theirs. On the floor of
/// the shop itself, and where nobody has numbered the floors, it is the room with the bed and no other, unless they work in it as well.
fn behind_the_shop(l: &Lot, r: &Room) -> bool {
    let here = |q: &&Spot| q.unit == r.unit && (r.unit > 0 || q.room == r.kind);
    let slept = l.spots.iter().filter(here).any(|q| matches!(q.what, SpotKind::Bed(_)) && !matches!(q.room, "cell" | "ward" | "guestroom" | "furniture" | "department" | "pens" | "barracks" | "dorm" | "guardpost"));
    slept && !(r.unit == 0 && l.spots.iter().filter(here).any(|q| matches!(q.what, SpotKind::Bench(b) if role_at(b, l.order.works_as()) != Role::None)))
}
/// Several doors to one stair.
fn many(s: &Society, l: Place) -> bool {
    s.land.towns[l.0 as usize].lots[l.1 as usize].spots.iter().any(|q| q.unit >= 64)
}

/// So many new columns have their lamps seen to in one step.
const FRESH: usize = 16;

impl Stage {
    /// Is that a lamp in some part of a house where none is to burn now?
    pub(super) fn has_gone_dark(&self, q: &Prop) -> bool {
        self.soc.burns(self.part_at(q.pos.map(|v| v.floor() as i32).into())).is_some_and(|b| !b.0)
    }
    /// Which part of which building a light belongs to.
    fn part_at(&self, at: Cell) -> Part {
        let Some(l) = self.soc.land.lot_at(at.0, at.2) else { return Part::Street };
        let s = self.soc.land.raise(l.0, l.1);
        let (x, z) = s.stand.uncell(at.0, at.2);
        let y = at.1 - s.stand.y;
        // (down in a works nobody ever puts a light out)
        if y < 0 && crate::civ::own::machina::unmakes(s.plan.order.arch) { return Part::Street }
        let home = ARCHES[s.plan.order.works_as() as usize].cat == Cat::Home;
        // (a lamp on the wall is in the room it shines into)
        let room = s.plan.c.rooms.iter().filter(|r| x >= r.x0 - 1 && x <= r.x1 + 1 && z >= r.z0 - 1 && z <= r.z1 + 1 && r.y <= y + 1).max_by_key(|r| (r.y, (x >= r.x0 && x <= r.x1 && z >= r.z0 && z <= r.z1) as u8));
        let Some(r) = room else { return Part::House(l.0, l.1) };
        if r.kind == "guestroom" {
            return Part::Guest(l.0, l.1, r.unit);
        }
        if r.unit >= 64 {
            return if matches!(r.kind, "flat" | "pod" | "garret" | "monkcell") { Part::Flat(l.0, l.1, r.unit) } else { Part::House(l.0, l.1) };
        }
        if !home && behind_the_shop(&self.soc.land.towns[l.0 as usize].lots[l.1 as usize], r) { Part::Flat(l.0, l.1, household(r.unit)) } else { Part::House(l.0, l.1) }
    }

    /// See to a stretch of ground that has only just been laid out: find every light on it, and put out those nobody needs.
    /// False if somebody else has hold of it just now.
    fn tend(&mut self, k: Col) -> bool {
        let Some(col) = self.store.col(k.0, k.1) else { return true };
        let mut v: Vec<(Cell, u32, bool, bool)> = vec![];
        {
            let Some(c) = col.try_read() else { return false };
            for (s, sec) in c.sec.iter().enumerate() {
                let crate::world::chunk::Sec::Full(b) = sec else { continue };
                for (i, q) in b.iter().enumerate() {
                    if lamp(block::id(*q)) {
                        v.push(((k.0 * 32 + (i & 31) as i32, (s * 32 + (i >> 10)) as i32, k.1 * 32 + (i >> 5 & 31) as i32), 0, false, false));
                    }
                }
            }
            for q in c.props.iter().filter(|q| matches!(q.def().what, Use::Light | Use::Warm(_))) {
                v.push((q.pos.map(|v| v.floor() as i32).into(), q.id, matches!(q.def().what, Use::Warm(_)), crate::world::berths::sockets(q.kind) > 0));
            }
        }
        let wicks: Vec<Wick> = v.into_iter().map(|(at, prop, fire, manned)| Wick { at, prop, part: self.part_at(at), fire, manned }).collect();
        // ---- what each of them ought to be doing
        let mut want: FxHashMap<Part, Option<(bool, bool)>> = FxHashMap::default();
        for w in &wicks {
            want.entry(w.part).or_insert_with(|| self.soc.burns(w.part));
        }
        let street = self.soc.street_light(k.0 * 32 + 16, k.1 * 32 + 16);
        let Some(mut c) = col.try_write() else { return false };
        let mut near = vec![];
        for (i, w) in wicks.iter().enumerate() {
            let on = if w.manned { Some(self.soc.seen_to(w.prop)) } else if w.part == Part::Street { if w.fire { None } else { Some(street == 1 || street == 2 && i % 2 == 0) } } else { want[&w.part].map(|q| if w.fire { q.1 } else { q.0 }) };
            if on.is_some_and(|on| put(&mut c, w, on)) {
                near.push(w.at);
            }
        }
        c.tended = true;
        drop(c);
        for w in &wicks {
            if w.part != Part::Street {
                let e = self.lamps.parts.entry(w.part).or_insert_with(|| (vec![], want[&w.part].is_none_or(|q| q.0)));
                if !e.0.contains(&k) {
                    e.0.push(k);
                }
            }
        }
        if wicks.iter().any(|w| w.part == Part::Street) {
            self.lamps.street.insert(k, street);
        }
        self.lamps.wicks.insert(k, wicks);
        self.relight(k, &near);
        true
    }
    /// Something stands there that did not, or it goes by another number: its lamps have to be sorted again before anybody goes round.
    pub(super) fn sort_lamps(&mut self, l: Place) {
        let s = self.soc.land.towns[l.0 as usize].lots[l.1 as usize].stand;
        let (w, d) = s.span();
        // (with the lantern by the door, which hangs outside)
        for cz in (s.z - 3) >> 5..=(s.z + d + 3) >> 5 {
            for cx in (s.x - 3) >> 5..=(s.x + w + 3) >> 5 {
                if let Some(c) = self.store.col(cx, cz) {
                    c.write().tended = false;
                }
            }
        }
    }
    /// The light has changed in these places: say so once for each corner of the column.
    fn relight(&mut self, k: Col, at: &[Cell]) {
        // (where nobody has worked out any light yet there is none to be put right)
        let seen = (-1..=1).any(|a| (-1..=1).any(|b| self.store.col(k.0 + a, k.1 + b).is_some_and(|c| c.try_read().is_none_or(|c| c.lit))));
        if !seen {
            return;
        }
        let mut had = [false; 4];
        for c in at {
            let q = ((c.0 & 31) / 16 + (c.2 & 31) / 16 * 2) as usize;
            if !std::mem::replace(&mut had[q], true) {
                self.events.push(Event::Block { x: c.0, y: c.1, z: c.2 });
            }
        }
    }
    /// Light or put out whatever `which` picks out in one column.
    fn trim(&mut self, k: Col, which: impl Fn(usize, &Wick) -> Option<bool>) -> bool {
        let (Some(col), Some(v)) = (self.store.col(k.0, k.1), self.lamps.wicks.get(&k)) else { return true };
        let Some(mut c) = col.try_write() else { return false };
        let near: Vec<Cell> = v.iter().enumerate().filter_map(|(i, w)| which(i, w).filter(|on| put(&mut c, w, *on)).map(|_| w.at)).collect();
        drop(c);
        self.relight(k, &near);
        true
    }

    /// New ground first, and at once, even while the world stands still: whoever draws it waits for that before they work out the light
    /// in it, or they would do so three times over. Says whether there is more of it than could be seen to just now.
    pub fn new_ground(&mut self) -> bool {
        let me = self.you.pos;
        let far = |k: &Col| ((k.0 * 32 + 16) as f32 - me.x).hypot((k.1 * 32 + 16) as f32 - me.z);
        let mut fresh: Vec<(f32, Col)> = self.store.cols.read().iter().filter(|(_, c)| c.try_read().is_some_and(|c| !c.tended)).map(|(k, _)| (far(k), *k)).collect();
        fresh.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, k) in fresh.iter().take(FRESH) {
            self.tend(*k);
        }
        fresh.len() > FRESH
    }

    /// Go round, four times a second.
    pub(super) fn mind_lamps(&mut self, dt: f32) {
        let more = self.new_ground();
        self.lamps.t -= dt;
        if self.lamps.t > 0.0 || more {
            return;
        }
        self.lamps.t = 0.25;
        let me = self.you.pos;
        let far = |k: &Col| ((k.0 * 32 + 16) as f32 - me.x).hypot((k.1 * 32 + 16) as f32 - me.z);
        // ---- what has been rolled up behind
        if self.lamps.turn == 0 {
            let store = self.store.clone();
            let cols = store.cols.read();
            self.lamps.wicks.retain(|k, _| cols.contains_key(k));
            self.lamps.street.retain(|k, _| cols.contains_key(k));
            self.lamps.parts.retain(|_, p| { p.0.retain(|k| cols.contains_key(k)); !p.0.is_empty() });
            self.lamps.round = self.lamps.parts.keys().copied().collect();
            self.lamps.round.sort_unstable();
        }
        let n = self.lamps.round.len();
        let from = self.lamps.turn;
        self.lamps.rush -= 0.25;
        let (many, most) = if self.lamps.rush > 0.0 { (n.max(1), 24) } else { (70, 0) };
        self.lamps.turn = if from + many >= n { 0 } else { from + many };
        let dark = self.soc.clock.sun_height() < DUSK + 0.12;
        // (where somebody is about to do it with their own hand, it is left to them)
        let by_hand: Vec<Place> = self.live.iter().flatten().flat_map(|a| a.plan.iter().take(9)).filter_map(|s| match s { Step::Usher { lot } | Step::Lamps { lot, .. } => Some(*lot), _ => None }).collect();
        let mut due: Vec<(f32, Part, (bool, bool))> = vec![];
        for p in self.lamps.round[from..(from + many).min(n)].iter() {
            let Some((cols, was)) = self.lamps.parts.get(p) else { continue };
            let d = cols.iter().map(far).fold(f32::MAX, f32::min);
            // (nobody can tell from the next street, at noon)
            if !dark && d > 75.0 || matches!(p, Part::House(t, l) if by_hand.contains(&(*t, *l))) {
                continue;
            }
            if let Some(on) = self.soc.burns(*p).filter(|on| on.0 != *was) {
                due.push((d, *p, on));
            }
        }
        // one house at a time, and with it whatever else is to be done on the same ground
        due.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        if let Some((_, first, _)) = due.first().copied() {
            let on: Vec<Col> = self.lamps.parts[&first].0.clone();
            let with: Vec<(Part, (bool, bool))> = due.iter().enumerate().filter(|(i, d)| *i < most || d.1 == first || self.lamps.parts[&d.1].0.iter().all(|k| on.contains(k)) && d.0 > 45.0).map(|(_, d)| (d.1, d.2)).collect();
            for (p, to) in with {
                self.light_part(p, to);
            }
        }
        for _ in 0..if most > 0 { 9 } else { due.is_empty() as usize } {
            let Some((k, _)) = self.lamps.street.iter().map(|(k, s)| (*k, *s)).filter(|(k, s)| self.soc.street_light(k.0 * 32 + 16, k.1 * 32 + 16) != *s).min_by(|a, b| far(&a.0).total_cmp(&far(&b.0)).then(a.0.cmp(&b.0))) else { break };
            let to = self.soc.street_light(k.0 * 32 + 16, k.1 * 32 + 16);
            if self.trim(k, |i, w| (w.part == Part::Street && !w.fire && !w.manned).then_some(to == 1 || to == 2 && i % 2 == 0)) {
                self.lamps.street.insert(k, to);
            }
        }
    }
    /// All the lamps of one part of a building, and its fires.
    fn light_part(&mut self, p: Part, to: (bool, bool)) {
        let Some(cols) = self.lamps.parts.get(&p).map(|q| q.0.clone()) else { return };
        let ok = cols.into_iter().map(|k| self.trim(k, |_, w| (w.part == p && !w.manned).then_some(if w.fire { to.1 } else { to.0 }))).all(|v| v);
        if let Some(q) = self.lamps.parts.get_mut(&p).filter(|_| ok) {
            q.1 = to.0;
        }
    }

    /// A shop is lit, or put out, by whoever keeps it: the two or three lamps on the way by hand, and the rest with them.
    /// Where there is a switch by the door, that.
    pub(super) fn go_round(&mut self, a: &mut Live, l: Place, on: bool, dt: f32) -> (Vec3, bool) {
        let p = Part::House(l.0, l.1);
        if self.lamps.parts.get(&p).is_some_and(|q| q.1 == on) {
            (a.act, a.tgt) = (Act::None, None);
            return (Vec3::ZERO, true);
        }
        let c = self.soc.land.towns[l.0 as usize].lots[l.1 as usize].order.culture;
        let switch = matches!(c, METRO | KURO);
        let me = a.pos;
        let next = if switch || a.sub >= 3.0 || a.t > 20.0 { None } else {
            self.lamps.parts.get(&p).into_iter().flat_map(|q| &q.0).filter_map(|k| self.lamps.wicks.get(k)).flatten().filter(|w| w.part == p && !w.fire && !w.manned).map(|w| (w.at, Vec3::new(w.at.0 as f32 + 0.5, w.at.1 as f32 + 0.5, w.at.2 as f32 + 0.5)))
                .filter(|(c, at)| (at.y - me.y) < 3.6 && at.y > me.y - 0.5 && (*at - me).length() < 11.0 && self.roofed(*at - Vec3::Y * 2.0) && self.burning(*c) == Some(!on))
                .min_by(|x, y| (x.1 - me).length_squared().total_cmp(&(y.1 - me).length_squared()))
        };
        let Some((cell, at)) = next else {
            // the switch
            if a.act != Act::Open {
                (a.act, a.tgt, a.t) = (Act::Open, Some(me + dir_of(a.yaw) * 0.5 + Vec3::Y * 1.2), 100.0);
            }
            if a.t < 100.6 {
                return (Vec3::ZERO, false);
            }
            self.light_part(p, (on, on));
            self.events.push(Event::Sound { name: if switch { "click" } else if on { "match" } else { "breath" }, at: me + Vec3::Y, loud: 0.35 });
            (a.act, a.tgt) = (Act::None, None);
            return (Vec3::ZERO, true);
        };
        let d = Vec3::new(at.x - me.x, 0.0, at.z - me.z);
        if d.length() > 1.5 {
            match self.go(a, Vec3::new(at.x, me.y, at.z), 1.3, Pace::Walk, dt) {
                Reach::Going(v) => return (v, false),
                Reach::There => {}
                Reach::Cannot => {
                    a.sub = 3.0;
                    return (Vec3::ZERO, false);
                }
            }
        }
        a.halt();
        self.turn(a, yaw_of(d), dt);
        a.queue += dt;
        (a.act, a.tgt) = (Act::Open, Some(at));
        if a.queue > 0.7 {
            a.queue = 0.0;
            a.sub += 1.0;
            (a.act, a.tgt) = (Act::None, None);
            self.trim((cell.0 >> 5, cell.2 >> 5), |_, w| (w.at == cell).then_some(on));
            self.events.push(Event::Sound { name: if on { "match" } else { "breath" }, at, loud: 0.35 });
        }
        (Vec3::ZERO, false)
    }
    /// Is that lamp burning? Nothing, if there is none there any more.
    pub fn burning(&self, c: Cell) -> Option<bool> {
        let s = self.store.get(c.0, c.1, c.2)?;
        if lamp(block::id(s)) {
            return Some(!unlit(s));
        }
        self.find_prop(Vec3::new(c.0 as f32 + 0.5, c.1 as f32, c.2 as f32 + 0.5), 0.8, |q| matches!(q.def().what, Use::Light)).map(|q| q.fill > 0.5)
    }
    #[cfg(test)]
    pub(super) fn wicks_in(&self, l: Place) -> String {
        self.lamps.wicks.values().flatten().filter(|w| matches!(w.part, Part::House(t, q) | Part::Flat(t, q, _) | Part::Guest(t, q, _) if (t, q) == l)).map(|w| format!("{:?} {} {:?}{}; ", w.at, if w.prop == 0 { "block" } else { "thing" }, w.part, if w.fire { " fire" } else { "" })).collect()
    }
    /// How many lights there are in a building and how many of them burn: for tests, and for whoever looks into it.
    pub fn lit_in(&self, l: Place) -> (usize, usize) {
        let mut n = (0, 0);
        for w in self.lamps.wicks.values().flatten().filter(|w| !w.fire && matches!(w.part, Part::House(t, q) | Part::Flat(t, q, _) | Part::Guest(t, q, _) if (t, q) == l)) {
            let on = if w.prop == 0 { self.store.get(w.at.0, w.at.1, w.at.2).map(|s| lamp(block::id(s)) && !unlit(s)) } else { self.store.col(w.at.0 >> 5, w.at.2 >> 5).and_then(|c| c.read().props.iter().find(|q| q.id == w.prop).map(|q| q.fill > 0.5)) };
            n.0 += on.is_some() as usize;
            n.1 += (on == Some(true)) as usize;
        }
        n
    }
}

/// Light one, or put it out. True if that changed anything.
fn put(c: &mut crate::world::chunk::Column, w: &Wick, on: bool) -> bool {
    if w.prop != 0 {
        let Some(q) = c.props.iter_mut().find(|q| q.id == w.prop) else { return false };
        // (what somebody has just set going, or has in the hand, is their affair)
        if q.fill < 0.0 || q.fill == props::GOING || (q.fill > 0.5) == on {
            return false;
        }
        q.fill = if on { 1.0 } else { 0.0 };
        c.version += 1;
        return true;
    }
    let (x, z) = (w.at.0 & 31, w.at.2 & 31);
    let s = c.get(x, w.at.1, z);
    let to = lit(s, on);
    if to == s {
        return false;
    }
    // (not `space::put`: a lamp being lit is nobody's work to be saved)
    c.set(x, w.at.1, z, to);
    c.version += 1;
    true
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;
    use crate::time::HOUR;
    use crate::world::gen::Generator;

    /// Lay out the ground round a spot, as the terrain would.
    fn ground(st: &Stage, at: [f32; 3], r: i32) {
        let g = Generator { map: st.soc.land.map.clone(), over: Some(st.soc.land.clone()) };
        let (cx, cz) = ((at[0] as i32) >> 5, (at[2] as i32) >> 5);
        for z in -r..=r {
            for x in -r..=r {
                st.store.insert(g.column(cx + x, cz + z));
            }
        }
    }

    /// Ground that has just been laid out has its lamps seen to before anybody works out the light in it: all of it within a second, and
    /// without a word to whoever draws it, for nothing of it has been drawn. Once it has been, they are told.
    #[test]
    fn new_ground_is_seen_to_at_once() {
        let mut st = Stage::new(world(5), Default::default());
        let town = st.soc.land.history.capital(HEARTH).expect("a capital").id as usize;
        let at = { let t = &st.soc.land.towns[town]; [(t.x0 + t.n / 2) as f32, 70.0, (t.z0 + t.n / 2) as f32] };
        let noon = (st.soc.clock.t / crate::time::DAY).floor() * crate::time::DAY + 36.0 * HOUR;
        st.soc.advance(noon);
        ground(&st, at, 6);
        st.you.pos = at.into();
        st.events.clear();
        let fresh = |st: &Stage| st.store.cols.read().values().filter(|c| !c.read().tended).count();
        let all = fresh(&st);
        for _ in 0..all.div_ceil(FRESH) {
            st.mind_lamps(0.05);
        }
        let told = |st: &Stage| st.events.iter().filter(|e| matches!(e, Event::Block { .. })).count();
        assert!(all > 150 && fresh(&st) == 0 && told(&st) == 0, "{} of {all} columns left, {} words said", fresh(&st), told(&st));
        let n = st.lamps.wicks.values().flatten().filter(|w| w.part == Part::Street).count();
        assert!(n > 20 && st.lamps.street.values().all(|s| *s == 0), "{n} street lamps, and it is noon");
        // somebody has worked out the light by now, and evening comes
        st.store.cols.read().values().for_each(|c| c.write().lit = true);
        st.soc.advance(noon + 9.0 * HOUR);
        for _ in 0..40 {
            st.mind_lamps(0.25);
        }
        assert!(st.lamps.street.values().any(|s| *s != 0) && told(&st) > 0, "the lamps are lit, and whoever draws them hears of it");
    }

    /// The lodger has the garret, and not the taproom under it because there is a bed in the house; and whoever bakes in the one room they
    /// have works by the light of the shop.
    #[test]
    fn a_bed_upstairs_is_no_bed_in_the_taproom() {
        use crate::civ::canvas::Stand;
        use crate::civ::plan::{self, Order};
        let rooms = |o: &Order| -> Vec<(&'static str, u16, bool)> {
            let (w, d) = plan::footprint(o);
            let l = crate::civ::town::inspect(o, Stand { x: 0, y: 64, z: 0, rot: 0, w, d });
            plan::build(o).c.rooms.iter().map(|r| (r.kind, r.unit, behind_the_shop(&l, r))).collect()
        };
        let order = |arch: u16, culture: u8, seed: u64| Order { arch, culture, tier: ARCHES[arch as usize].tier.1.min(2), seed, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 };
        let cellar = ARCHES.iter().position(|a| a.name == "cellar tavern").expect("they have one in Grauholt") as u16;
        let v = rooms(&order(cellar, GRAU, 7));
        assert!(v.iter().any(|r| r.0 == "garret" && r.2) && v.iter().any(|r| r.0 == "tavern") && v.iter().all(|r| r.0 == "garret" || !r.2), "{v:?}");
        // over a baker's, all of the floor with the beds on it
        let v = (7..60).map(|k| rooms(&order(BAKERY, HEARTH, k))).find(|v| v.iter().any(|r| r.1 > 0 && r.2)).expect("somebody who sleeps over their shop");
        assert!(v.iter().all(|r| r.1 > 0 || !r.2), "{v:?}");
        // an oven in a shack, where there is no other room, and in a cottage, where there is one to sleep in
        for a in [SHACK, COTTAGE] {
            let mut all = (0..9u8).filter(|c| builds(*c, a)).flat_map(|c| (0..20).map(move |k| (c, 40 + k)));
            let o = all.find_map(|(c, k)| { let o = order(a, c, k); plan::room_for(&o, ST_OVEN).map(|f| Order { fit: Some(f), ..o }) }).expect("room for an oven");
            let v = rooms(&o);
            assert!(!v.is_empty() && v.iter().all(|r| r.0 == "bedroom" || !r.2), "{v:?}");
        }
    }

    /// Somebody carries an oven into a house, and it goes by another number: its lamps are the shop's from then on, and not nobody's.
    #[test]
    fn the_lamps_go_with_the_house() {
        let mut st = Stage::new(world(5), Default::default());
        let evening = st.soc.clock.t + (20.0 - st.soc.clock.hour()).rem_euclid(24.0) as f64 * HOUR;
        st.soc.advance(evening);
        let mut empty: Vec<Place> = (0..st.soc.towns.len()).filter(|t| st.soc.land.towns[*t].culture < 9).flat_map(|t| st.soc.standing_empty(t).into_iter().map(move |l| (t as u16, l))).collect();
        empty.retain(|l| st.soc.land.towns[l.0 as usize].lots[l.1 as usize].arch().cat == Cat::Home);
        let (l, had) = empty
            .into_iter()
            .take(30)
            .find_map(|l| {
                crate::civ::plan::room_for(&st.soc.land.towns[l.0 as usize].lots[l.1 as usize].order, ST_OVEN)?;
                let at = st.soc.entry(l);
                ground(&st, at, 1);
                st.you.pos = Vec3::from(at) + Vec3::Y * 40.0;
                for _ in 0..12 {
                    st.mind_lamps(0.25);
                }
                Some((l, st.lit_in(l).0)).filter(|q| q.1 > 1)
            })
            .expect("an empty house with lamps in it");
        let new = st.fit_out(l, ST_OVEN).expect("there is room for it");
        for _ in 0..12 {
            st.mind_lamps(0.25);
        }
        assert_eq!((st.lit_in(l).0, st.lit_in(new).0), (0, had), "{}", st.wicks_in(new));
    }

    /// At noon and at three in the morning in one street: the shops are dark when they are shut, and so are the houses whose
    /// people are asleep; and it all comes on again.
    #[test]
    fn the_lamps_of_a_street() {
        let mut st = Stage::new(world(5), Default::default());
        let town = (0..st.soc.towns.len()).filter(|t| st.soc.land.history.places[*t].culture == HEARTH).max_by_key(|t| st.soc.towns[*t].folk.len()).expect("a town") as u16;
        // a corner of it with houses and shops both
        let at = {
            let t = &st.soc.land.towns[town as usize];
            let n = |e: [i32; 3], k: Cat| t.lots.iter().filter(|l| l.arch().cat == k && (l.entry[0] - e[0]).pow(2) + (l.entry[2] - e[2]).pow(2) < 60 * 60).count();
            let l = t.lots.iter().max_by_key(|l| n(l.entry, Cat::Home).min(4 * n(l.entry, Cat::Shop))).expect("a lot");
            l.entry.map(|v| v as f32 + 0.5)
        };
        ground(&st, at, 3);
        st.you.pos = Vec3::from(at) + Vec3::Y * 90.0;
        let go = |st: &mut Stage, hour: f32| {
            let ahead = (hour - st.soc.clock.hour()).rem_euclid(24.0) as f64 * HOUR;
            st.soc.advance(st.soc.clock.t + ahead);
            for _ in 0..4000 {
                st.mind_lamps(0.25);
            }
        };
        let near: Vec<Place> = (0..st.soc.land.towns[town as usize].lots.len() as u16).map(|l| (town, l)).filter(|l| { let e = st.soc.entry(*l); (e[0] - at[0]).hypot(e[2] - at[2]) < 80.0 && st.soc.land.stands(*l) }).collect();
        let count = |st: &Stage, ok: &dyn Fn(&Society, Place) -> bool| near.iter().filter(|l| ok(&st.soc, **l)).map(|l| st.lit_in(*l)).filter(|n| n.0 > 0).fold((0, 0), |a, n| (a.0 + 1, a.1 + (n.1 * 2 > n.0) as i32));
        let home = |s: &Society, l: Place| ARCHES[s.drawn(l) as usize].cat == Cat::Home;
        // (whoever stands guard in the jeweller's all night has a lamp by them; and whoever never sleeps keeps a shop open all night, and is not left to
        // stand there in the dark)
        let kept = |s: &Society, l: Place| s.present(l).any(|i| s.p(i).tireless()) || s.minds_the_till(l) || s.towns[l.0 as usize].folk.iter().any(|i| s.errands[*i as usize].as_ref().is_some_and(|e| e.goal == Goal::Guard && e.lot == Some(l) && e.arrive <= s.clock.t));
        let shop = |s: &Society, l: Place| ARCHES[s.drawn(l) as usize].cat == Cat::Shop && !super::super::hours::sleepless(s.drawn(l)) && !kept(s, l);
        go(&mut st, 20.0);
        let (n, dusk) = count(&st, &home);
        go(&mut st, 3.0);
        // (somebody always is up; but a lamp by itself is nobody's)
        let (_, night) = count(&st, &|s, l| home(s, l) && !s.awake_in(l));
        let (m, shut) = count(&st, &shop);
        assert!(n > 4 && m > 0, "{n} houses and {m} shops");
        assert!(dusk * 4 >= n && dusk > 0 && night == 0, "{dusk} of {n} houses lit at eight, {night} at three with nobody up in them");
        let up: Vec<String> = near.iter().filter(|l| shop(&st.soc, **l)).filter(|l| { let n = st.lit_in(**l); n.1 * 2 > n.0 }).map(|l| format!("the {} ({:?}, {:?}): {:?}", ARCHES[st.soc.drawn(*l) as usize].name, st.lit_in(*l), st.soc.lots.get(l).map(|f| f.open), st.soc.towns[town as usize].folk.iter().filter(|i| st.soc.errands[**i as usize].as_ref().is_some_and(|e| e.lot == Some(*l) && e.arrive <= st.soc.clock.t)).map(|i| (st.soc.p(*i).role, st.soc.errands[*i as usize].as_ref().map(|e| e.goal))).collect::<Vec<_>>())).collect();
        assert_eq!(shut, 0, "a shop with its lamps on at three in the morning, of {m}: {up:?}");
        // the clock is moved on, and everything is seen to in the first few seconds, not house by house
        let noon = st.soc.clock.t + 9.0 * HOUR;
        st.let_pass(noon);
        for _ in 0..12 {
            st.mind_lamps(0.25);
        }
        assert_eq!(st.lamps.street.values().filter(|s| **s != 0).count(), 0, "a street lamp burns at noon");
        go(&mut st, 10.0);
        if st.soc.clock.weekday() == super::super::hours::rest_day(HEARTH) as usize {
            go(&mut st, 9.0);
            go(&mut st, 10.0);
        }
        let (_, open) = count(&st, &|s, l| shop(s, l) && s.attended(l));
        assert!(open > 0, "and on again in the morning");
        // nobody has touched the ground: there is nothing in it to be saved
        assert!(st.store.cols.read().values().all(|c| !c.read().edited && c.read().tended));
    }
}
