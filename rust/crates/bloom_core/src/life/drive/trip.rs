//! Journeys nobody is watching: sums instead of wheels.
//!
//! Whoever owns something to ride in and has far to go walks to it, takes the road and walks the
//! rest, and is there that much sooner. Out of sight this is a `Trip`: when they pull out, when they
//! get there, how many metres of fuel it costs, and which kerb the vehicle stands at afterwards. The
//! moment somebody could see it, `chauffeur.rs` does the same journey in earnest.

use super::*;
use crate::civ::style::*;
use crate::life::live::yaw_of;
use crate::life::mind::Goal;
use crate::life::person::{Id, Role, PLAYER};
use crate::life::society::Society;
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Trip {
    pub id: Vid,
    pub from: (Vec3, f32),
    pub to: (Vec3, f32),
    /// when it pulls out, and when it gets there, on the world's clock
    pub out: f64,
    pub due: f64,
    /// metres by road
    pub far: f32,
    /// the driver's own two ends of it: where they walk from, and to
    pub feet: [[f32; 3]; 2],
    pub set_out: f64,
    pub arrive: f64,
    /// under way: it is not where it stood any more
    #[serde(default)]
    pub gone: bool,
    /// corners and pace, worked out again when they are wanted
    #[serde(skip)]
    pub line: Option<Arc<Vec<(Vec2, f32)>>>,
}

fn flat(a: [f32; 3]) -> Vec2 {
    Vec2::new(a[0], a[2])
}
fn apart(a: [f32; 3], b: [f32; 3]) -> f32 {
    (flat(a) - flat(b)).length()
}

/// Shortest journey worth getting it out for.
pub fn worth(m: Make) -> f32 {
    let s = m.spec();
    match s.power {
        Power::Legs => 38.0,
        Power::Hands => 25.0,
        Power::Beast | Power::Steam => 90.0,
        Power::Oars => f32::MAX,
        Power::Motor if s.leans() => 50.0,
        Power::Motor => 62.0,
    }
}

/// How fast it is reckoned to get about a town.
pub fn cruise(m: Make) -> f32 {
    let s = m.spec();
    match s.power {
        Power::Motor => s.top[0].min(7.5),
        Power::Hands => 1.3,
        Power::Beast => 3.4,
        _ => s.top[0] * 0.62,
    }
}

impl Trip {
    /// Where whoever makes it is: afoot, at the wheel, afoot again.
    pub fn whereabouts(&self, now: f64) -> [f32; 3] {
        let go = |a: [f32; 3], b: [f32; 3], t0: f64, t1: f64| {
            let k = ((now - t0) / (t1 - t0).max(0.01)).clamp(0.0, 1.0) as f32;
            [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
        };
        if now < self.out {
            go(self.feet[0], self.from.0.into(), self.set_out, self.out)
        } else if now < self.due {
            let (p, _) = self.at(now);
            let y = go(self.from.0.into(), self.to.0.into(), self.out, self.due)[1];
            [p.x, y, p.y]
        } else {
            go(self.to.0.into(), self.feet[1], self.due, self.arrive)
        }
    }
    /// Where on its way it is.
    pub fn at(&self, now: f64) -> (Vec2, Vec2) {
        let k = ((now - self.out) / (self.due - self.out).max(0.01)).clamp(0.0, 1.0) as f32;
        let ends = [Vec2::new(self.from.0.x, self.from.0.z), Vec2::new(self.to.0.x, self.to.0.z)];
        let Some(line) = &self.line else { return (ends[0].lerp(ends[1], k), (ends[1] - ends[0]).normalize_or(Vec2::NEG_Y)) };
        let mut left = self.far * k;
        let mut a = ends[0];
        for (b, _) in line.iter() {
            let d = (*b - a).length();
            if d >= left && d > 0.01 {
                return (a + (*b - a) * (left / d), (*b - a) / d);
            }
            left -= d;
            a = *b;
        }
        let end = heading(self.to.1);
        (ends[1], end)
    }
}

impl Society {
    /// Game minutes from one place to another: on foot, or on whatever they own that is quicker.
    /// Out of sight nothing more need happen for the vehicle to be where they went.
    pub(crate) fn journey(&mut self, id: Id, at: [f32; 3], to: [f32; 3], g: Goal, haste: bool) -> f64 {
        self.call_off(id);
        match self.ride(id, at, to, g, haste) {
            Some((t, trip)) => {
                self.fleet.trips.insert(id, trip);
                t
            }
            None => self.walk(at, to) * if haste { 0.45 } else { 1.0 },
        }
    }

    /// They have thought better of it. What is already on the road is left at the next free kerb.
    pub(crate) fn call_off(&mut self, id: Id) {
        let Some(t) = self.fleet.trips.remove(&id) else { return };
        if !t.gone {
            return;
        }
        let land = self.land.clone();
        let (at, f) = t.at(self.clock.t);
        let town = land.town_at(at.x as i32, at.y as i32).map(|t| t.place);
        let full = self.fleet.about(at, 60.0, t.id);
        let long = self.fleet.get(t.id).map_or(2.0, |v| v.spec().half().z);
        let slot = town.and_then(|n| self.fleet.roads(&land, n).kerbs(at, 50.0).into_iter().find(|s| Fleet::room(&full, s.at, long)));
        let (p, d) = slot.map_or((at, f), |s| (s.at, s.dir));
        if let Some(v) = self.fleet.get_mut(t.id) {
            (v.pos, v.yaw) = (Vec3::new(p.x, land.level(p.x, p.y), p.y), yaw_of(Vec3::new(d.x, 0.0, d.y)));
            v.arrive(t.far * 0.5);
        }
    }

    /// Could this person get about in this vehicle just now? Whose it is and what they are both
    /// up to, not how far away it stands.
    pub fn may_drive(&self, id: Id, v: &Vehicle) -> bool {
        let p = self.p(id);
        let mine = v.owner == id || v.owner != 0 && v.owner == p.partner || v.house.is_some_and(|h| p.post.is_some_and(|w| (w.town, w.lot) == h));
        mine && self.fit_to_drive(id, v.make) && v.thief == 0
    }
    /// What somebody has that could be asked for: it stands not far from where they are.
    pub fn lendable(&self, id: Id) -> Option<&'static str> {
        let at = Vec3::from(self.whereabouts(id));
        self.fleet.of(id).iter().filter_map(|v| self.fleet.get(*v)).find(|v| (v.pos - at).length() < 90.0 && v.crew == [0; 6] && v.lent.is_none() && v.runs_dry()).map(|v| v.spec().name)
    }

    /// How far somebody thinks nothing of going, metres.
    pub(crate) fn reach(&self, id: Id) -> f32 {
        let at = Vec3::from(self.p(id).at);
        self.fleet.of(id).iter().filter_map(|v| self.fleet.get(*v)).filter(|v| (v.pos - at).length() < 70.0 && v.runs_dry()).map(|v| match v.spec().power { Power::Motor => 340.0, Power::Legs => 210.0, _ => 130.0 }).fold(130.0, f32::max)
    }

    /// Whoever earns their bread at the wheel is out on a round as often as not: a fare across town,
    /// a parcel, something that has to be fetched.
    pub(crate) fn round(&mut self, id: Id) -> Option<(u16, u16)> {
        let p = self.p(id);
        let (town, at, post) = (p.town, p.at, p.post.map(|w| (w.town, w.lot)));
        let trade = matches!(p.role, Role::Courier | Role::Porter | Role::Mechanic | Role::Trader);
        let mine = self.fleet.of(id).iter().chain(post.filter(|_| trade).map_or(&[][..], |h| self.fleet.house(h)).iter());
        let ok = mine.filter_map(|v| self.fleet.get(*v)).any(|v| (v.make == Make::Taxi || trade && v.spec().motor()) && v.crew == [0; 6] && v.runs_dry() && apart(v.pos.into(), at) < 70.0);
        if !ok || !self.rng.chance(0.8) {
            return None;
        }
        let n = self.land.towns[town as usize].lots.len();
        for _ in 0..6 {
            let l = self.rng.below(n) as u16;
            let e = self.entry((town, l));
            if (90.0..420.0).contains(&apart(e, at)) && self.land.stands((town, l)) {
                return Some((town, l));
            }
        }
        None
    }

    /// Old enough, awake enough and in one piece. Nobody under eighteen is let near an engine.
    pub fn fit_to_drive(&self, id: Id, make: Make) -> bool {
        let p = self.p(id);
        let age = p.age(&self.clock);
        let s = make.spec();
        let legs = p.body.legs();
        p.alive() && p.role != Role::Stock && legs[0].min(legs[1]) > 0.4 && (!s.grown || p.adult(&self.clock)) && age >= 8.0 && (age < 80.0 || !s.grown) && p.body.health() > 45.0 && p.body.drunk < 0.35
    }

    /// Is there something to ride in for this journey, and does it pay? How long it takes, all told.
    pub(crate) fn ride(&mut self, id: Id, at: [f32; 3], to: [f32; 3], g: Goal, haste: bool) -> Option<(f64, Trip)> {
        let far = apart(at, to);
        if far < 25.0 || id <= PLAYER || self.fleet.all.is_empty() || matches!(g, Goal::Explore | Goal::Captive) {
            return None;
        }
        // on duty and in a hurry they take what the house has; otherwise their own
        let p = self.p(id);
        let post = p.post.map(|w| (w.town, w.lot));
        let duty = matches!(p.role, Role::Guard | Role::Captain) && (haste || g == Goal::Guard) || matches!(p.role, Role::Medic | Role::Nurse | Role::Firefighter) && haste || matches!(p.role, Role::Courier | Role::Mechanic | Role::Porter) && g == Goal::Work;
        // and what was taken out has to be brought back
        let duty = duty || g == Goal::Work && matches!(p.role, Role::Guard | Role::Captain | Role::Medic | Role::Nurse | Role::Firefighter) && post.is_some_and(|h| self.fleet.house(h).iter().filter_map(|v| self.fleet.get(*v)).any(|v| (v.pos - v.spot.0).length() > 40.0 && apart(v.pos.into(), at) < 60.0));
        let mut have: Vec<Vid> = self.fleet.of(id).to_vec();
        if p.partner != 0 {
            have.extend(self.fleet.of(p.partner));
        }
        if let (true, Some(h)) = (duty, post) {
            have.extend(self.fleet.house(h));
        }
        let mut best: Option<(f64, Trip)> = None;
        for vid in have {
            let Some(v) = self.fleet.get(vid) else { continue };
            let make = v.make;
            if far < worth(make) || !v.runs_dry() || v.crew != [0; 6] || self.fleet.trips.values().any(|t| t.id == vid) || !self.may_drive(id, v) {
                continue;
            }
            // carts go to work and to market, not to the tavern
            if matches!(make.spec().power, Power::Hands | Power::Beast | Power::Steam) && !matches!(make, Make::Coach) && !matches!(g, Goal::Work | Goal::Trade | Goal::Shop | Goal::Build) {
                continue;
            }
            // whoever can be seen gets into it in front of whoever is looking
            if !self.live.contains(&id) && self.fleet.watched(vid) {
                continue;
            }
            let from = [v.pos.x, v.pos.y, v.pos.z];
            let walk1 = apart(at, from);
            let need = if haste && v.house.is_some() { 0.5 } else { 1.0 };
            if walk1 > 70.0 || walk1 > far * 0.5 {
                continue;
            }
            let Some((line, (end, yaw))) = self.way(vid, to) else { continue };
            let walk2 = apart([end.x, end.y, end.z], to);
            let (long, secs) = road::by_road(&line);
            let top = cruise(make) * if haste { 1.5 } else { 1.0 };
            let secs = secs.max(long / top.max(0.5));
            let pace = self.pace as f64;
            let foot = |d: f32| (d * 1.25 / 1.4) as f64 * pace * if haste { 0.45 } else { 1.0 };
            let (a, b, c) = (foot(walk1) + 5.0 * pace, secs as f64 * pace, foot(walk2) + 2.0 * pace);
            let all = a + b + c;
            // (and what is in the van is half the reason for sending it)
            if all * need > foot(far) * 0.92 {
                continue;
            }
            if best.as_ref().is_none_or(|q| all * need < q.0) {
                let now = self.clock.t;
                best = Some((all * need, Trip { id: vid, from: (Vec3::from(from), self.fleet.get(vid)?.yaw), to: (end, yaw), out: now + a, due: now + a + b, far: long, feet: [at, to], set_out: now, arrive: now + all, gone: false, line: Some(Arc::new(line)) }));
            }
        }
        best
    }

    /// The way for a vehicle from where it stands to the best kerb near a place, and that kerb.
    pub(crate) fn way(&mut self, vid: Vid, to: [f32; 3]) -> Option<(Vec<(Vec2, f32)>, (Vec3, f32))> {
        let (pos, yaw) = self.fleet.get(vid).map(|v| (v.pos, v.yaw))?;
        let here = Vec2::new(pos.x, pos.z);
        let land = self.land.clone();
        let spec = self.fleet.get(vid)?.spec();
        let round = if spec.leans() { 15.0 } else { 30.0 + spec.base() * 26.0 };
        let facing = (heading(yaw), round);
        let (ta, tb) = (land.town_at(pos.x as i32, pos.z as i32).map(|t| t.place), land.town_at(to[0] as i32, to[2] as i32).map(|t| t.place));
        let door = flat(to);
        if let (Some(a), Some(b)) = (ta, tb) {
            if a == b {
                let net = self.fleet.roads(&land, a);
                let small = self.fleet.get(vid)?.spec().leans();
                let full = self.fleet.about(door, 74.0, vid);
                let long = self.fleet.get(vid)?.spec().half().z;
                for s in net.kerbs(door, if small { 40.0 } else { 62.0 }) {
                    if !Fleet::room(&full, s.at, long) {
                        continue;
                    }
                    let Some(line) = net.route(here, facing, &s) else { continue };
                    return Some((line, (Vec3::new(s.at.x, land.level(s.at.x, s.at.y), s.at.y), yaw_of(Vec3::new(s.dir.x, 0.0, s.dir.y)))));
                }
                return None;
            }
            // over land, by the high road
            let mid = road::country(&land, a, b)?;
            let (first, last) = (self.fleet.roads(&land, a), self.fleet.roads(&land, b));
            let mut line = vec![];
            let cut = |net: &road::Net, p: Vec2| net.near(p).map(|n| n.2).unwrap_or(f32::MAX);
            let from = mid.iter().rposition(|p| cut(&first, *p) < 5.0).unwrap_or(0);
            let till = mid.iter().position(|p| cut(&last, *p) < 5.0).unwrap_or(mid.len() - 1).max(from + 1).min(mid.len() - 1);
            line.extend(first.across(here, facing, mid[from]).unwrap_or_default());
            line.extend(mid[from..=till].iter().map(|p| (*p, 6.0)));
            let came = (mid[till] - mid[till.max(1) - 1]).normalize_or(Vec2::NEG_Y);
            let full = self.fleet.about(door, 82.0, vid);
            let long = self.fleet.get(vid)?.spec().half().z;
            for s in last.kerbs(door, 70.0) {
                if !Fleet::room(&full, s.at, long) {
                    continue;
                }
                let Some(l) = last.route(mid[till], (came, round), &s) else { continue };
                line.extend(l);
                return Some((line, (Vec3::new(s.at.x, land.level(s.at.x, s.at.y), s.at.y), yaw_of(Vec3::new(s.dir.x, 0.0, s.dir.y)))));
            }
        }
        None
    }

    /// They have driven out of sight: the rest of the way is reckoned.
    pub(crate) fn carry_on(&mut self, id: Id, mut t: Trip) {
        if let Some(e) = &mut self.errands[id as usize] {
            let len = (e.until - e.arrive).max(5.0);
            t.set_out = e.set_out;
            (e.arrive, e.until) = (t.arrive, t.arrive + len);
            let until = e.until;
            self.fleet.trips.insert(id, t);
            self.expect(id, until);
        }
    }

    /// Whatever has got somewhere since last time stands there now. Once in a while is enough.
    pub fn roll_on(&mut self) {
        self.attend();
        let now = self.clock.t;
        let land = self.land.clone();
        let mut over = vec![];
        let ids: Vec<Id> = self.fleet.trips.keys().copied().collect();
        for who in ids {
            let Some(t) = self.fleet.trips.get(&who).cloned() else { continue };
            let dead = self.people.get(who as usize).is_none_or(|p| !p.alive());
            let seen = self.live.contains(&who);
            if seen || dead {
                // the stage has them, or nobody has
                if dead {
                    over.push(who);
                }
                continue;
            }
            if self.errands.get(who as usize).and_then(|e| e.as_ref()).is_none_or(|e| e.set_out != t.set_out) {
                // something else came up
                self.call_off(who);
                continue;
            }
            if now >= t.out && !t.gone {
                // it leaves while nobody is looking, or not at all: then they walk after all
                let there = self.fleet.get(t.id).is_some_and(|v| v.crew == [0; 6] && (v.pos - t.from.0).length() < 3.0 && v.thief == 0);
                if !there || self.fleet.watched(t.id) {
                    over.push(who);
                    let left = self.walk(t.feet[0], t.feet[1]);
                    if let Some(e) = &mut self.errands[who as usize] {
                        let len = (e.until - e.arrive).max(5.0);
                        (e.arrive, e.until) = (t.set_out + left, t.set_out + left + len);
                    }
                    continue;
                }
                if let Some(q) = self.fleet.trips.get_mut(&who) {
                    q.gone = true;
                }
                if let Some(v) = self.fleet.get_mut(t.id) {
                    (v.touched, v.on, v.news) = (true, true, true);
                }
            }
            if t.gone {
                // where it is now, so that a map or a passer-by may say so
                let (at, f) = t.at(now);
                let mut done = now >= t.due;
                if done && self.fleet.eye.is_some_and(|e| (e - t.to.0).length() < 100.0) {
                    // not out of thin air in front of the player: round the block once more, until
                    // they are seen to come or are not looked for
                    done = false;
                    if let Some(q) = self.fleet.trips.get_mut(&who) {
                        q.due = now + 0.6;
                        let more = q.arrive.max(now + 0.8);
                        q.arrive = more;
                        if let Some(e) = &mut self.errands[who as usize] {
                            let len = (e.until - e.arrive).max(5.0);
                            (e.arrive, e.until) = (more, more + len);
                        }
                    }
                }
                let y = land.level(at.x, at.y);
                if let Some(v) = self.fleet.get_mut(t.id) {
                    (v.pos, v.yaw) = if done { t.to } else { (Vec3::new(at.x, y, at.y), yaw_of(Vec3::new(f.x, 0.0, f.y))) };
                    if done {
                        v.arrive(t.far);
                    }
                }
                if done {
                    over.push(who);
                }
            }
        }
        for who in over {
            self.fleet.trips.remove(&who);
        }
    }

    /// Once a night: fetched home, filled up, washed and mended, as far as the money goes.
    pub(crate) fn garage_night(&mut self) {
        let land = self.land.clone();
        let ids: Vec<Vid> = self.fleet.all.iter().filter(|(_, v)| v.touched && v.crew == [0; 6]).map(|(k, _)| *k).collect();
        for id in ids {
            if self.fleet.watched(id) || self.fleet.trips.values().any(|t| t.id == id) {
                continue;
            }
            let Some(v) = self.fleet.get(id) else { continue };
            let (owner, house, far, motor, tier) = (v.owner, v.house, (v.pos - v.spot.0).length(), v.spec().motor(), v.tier);
            if owner == PLAYER || v.thief == PLAYER {
                continue;
            }
            // rain and a cloth
            let need = 1.0 - v.fuel;
            let hurt = v.harm;
            let bill = if motor { need * 9.0 } else { 0.0 };
            let wreck = hurt.works * 40.0 + (hurt.front + hurt.rear + hurt.left + hurt.right) * 14.0 + (hurt.glass.count_ones() + hurt.lamps.count_ones()) as f32 * 3.0;
            let purse = if owner > PLAYER && self.p(owner).alive() { self.p(owner).coins } else if house.is_some() { 1000.0 } else { 0.0 };
            let town = land.town_at(v.pos.x as i32, v.pos.z as i32).map(|t| t.place);
            let fill = need > 0.35 && purse > bill * 1.5;
            let mend = wreck > 1.0 && purse > wreck * 2.2 && tier > 0;
            let home = far > 14.0 && !self.fleet.stands(Vec2::new(v.spot.0.x, v.spot.0.z), 5.6, id);
            let seen = home && self.fleet.eye.is_some_and(|e| (e - self.fleet.all[&id].spot.0).length() < 115.0);
            let cost = if fill { bill } else { 0.0 } + if mend { wreck } else { 0.0 };
            if cost > 0.0 {
                if owner > PLAYER {
                    self.p_mut(owner).coins -= cost;
                }
                // the town's garage has it, or the smith
                if let Some(t) = town {
                    let shop = land.towns[t as usize].lots.iter().position(|l| l.order.arch == if matches!(land.towns[t as usize].culture, METRO | KURO) { crate::civ::arch::GARAGE } else { crate::civ::arch::SMITHY });
                    match shop.and_then(|l| self.lots.get_mut(&(t, l as u16))) {
                        Some(f) => { f.coins += cost; f.took += cost }
                        None => self.towns[t as usize].treasury += cost,
                    }
                }
            }
            if let Some(v) = self.fleet.get_mut(id) {
                v.dirt = (v.dirt * if tier >= 2 { 0.4 } else { 0.85 }).max(0.03);
                v.blood *= 0.3;
                if fill { v.fuel = 0.96 }
                if mend { v.harm = Default::default() }
                if home && !seen {
                    (v.pos, v.yaw) = v.spot;
                    (v.down, v.thief) = (false, 0);
                    v.placed = false;
                }
                v.lit = false;
                v.news = true;
            }
        }
        // what belonged to somebody who has died goes to whoever is left
        let orphans: Vec<(Vid, Id)> = self.fleet.all.values().filter(|v| v.owner > PLAYER && !self.p(v.owner).alive()).map(|v| (v.id, v.owner)).collect();
        for (id, was) in orphans {
            let p = self.p(was);
            let heir = std::iter::once(p.partner).chain(p.children.iter().copied()).find(|i| *i > PLAYER && self.p(*i).alive() && self.p(*i).adult(&self.clock)).unwrap_or(0);
            self.fleet.give(id, heir);
        }
    }
}

impl Vehicle {
    /// It has come so many metres and stands still.
    pub fn arrive(&mut self, far: f32) {
        self.far += far;
        self.burn(far);
        self.dirt = (self.dirt + far * 0.00004).min(1.0);
        (self.on, self.lit, self.m, self.placed, self.news, self.touched) = (false, false, Motion::default(), false, true, true);
    }
    /// Fuel for so many metres.
    pub fn burn(&mut self, far: f32) {
        self.fuel = (self.fuel - self.spec().thirst * far * 0.001).max(0.0);
    }
    /// The same as `runs`, for a cart whose horse nobody has had to think of yet.
    pub fn runs_dry(&self) -> bool {
        self.harm.works < 0.9 && !self.down && !(self.spec().motor() && self.fuel < 0.03)
    }
}
