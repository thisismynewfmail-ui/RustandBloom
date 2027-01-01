//! Journeys nobody is watching: sums instead of wheels.
//!
//! Whoever owns something to ride in and has far to go walks to it, takes the road and walks the
//! rest, and is there that much sooner. Out of sight this is a `Trip`: when they set off, when they
//! get there, how many metres it is, and which kerb the thing stands at afterwards. The moment
//! somebody could see it, `driver.rs` does the same journey in earnest.

use super::*;
use crate::civ::style::*;
use crate::civ::town::{LOT, WALL_T};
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
        Power::Beast => 90.0,
        Power::Oars => f32::MAX,
    }
}

/// How fast it is reckoned to get about a town.
pub fn pace_of(m: Make) -> f32 {
    let s = m.spec();
    match s.power {
        Power::Hands => 1.3,
        Power::Beast => 3.4,
        _ => s.top[0] * 0.62,
    }
}

impl Trip {
    /// Where whoever makes it is: afoot, driving, afoot again.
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
        self.after(self.run(now))
    }
    /// How many metres of it are behind it by then.
    pub fn run(&self, now: f64) -> f32 {
        self.far * ((now - self.out) / (self.due - self.out).max(0.01)).clamp(0.0, 1.0) as f32
    }
    /// Where it is after so many metres, and which way it goes there.
    pub fn after(&self, run: f32) -> (Vec2, Vec2) {
        let ends = [Vec2::new(self.from.0.x, self.from.0.z), Vec2::new(self.to.0.x, self.to.0.z)];
        let Some(line) = &self.line else { return (ends[0].lerp(ends[1], (run / self.far.max(0.01)).clamp(0.0, 1.0)), (ends[1] - ends[0]).normalize_or(Vec2::NEG_Y)) };
        let mut left = run;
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
            None => self.walk_of(id, at, to) * if haste { 0.45 } else { 1.0 },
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
        let long = self.fleet.get(t.id).map_or(2.0, |v| v.spec().fore());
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
        self.fleet.of(id).iter().filter_map(|v| self.fleet.get(*v)).find(|v| (v.pos - at).length() < 90.0 && v.crew == [0; 6] && v.lent.is_none() && v.roadworthy()).map(|v| v.spec().name)
    }

    /// Could it be got onto the road as it stands? Not from behind a house, nor from the third floor
    /// of one.
    fn ready(&self, v: &Vehicle) -> bool {
        let (x, z) = (v.pos.x.floor() as i32, v.pos.z.floor() as i32);
        v.roadworthy() && v.crew == [0; 6] && self.land.map_at(x, z).is_none_or(|t| !matches!(t.tile_at(x, z), LOT | WALL_T)) && (v.pos.y - self.land.level(v.pos.x, v.pos.z)).abs() < 1.6
    }

    /// How far somebody thinks nothing of going, metres.
    pub(crate) fn reach(&self, id: Id) -> f32 {
        let at = Vec3::from(self.p(id).at);
        self.fleet.of(id).iter().filter_map(|v| self.fleet.get(*v)).filter(|v| (v.pos - at).length() < 70.0 && self.ready(v)).map(|v| match v.spec().power { Power::Legs => 210.0, _ => 130.0 }).fold(130.0, f32::max)
    }

    /// Whoever carries things for a living and has a bicycle is out on a round as often as not: a
    /// parcel, a letter, something that has to be fetched.
    pub(crate) fn round(&mut self, id: Id) -> Option<(u16, u16)> {
        let p = self.p(id);
        let (town, at) = (p.town, p.at);
        let trade = matches!(p.role, Role::Courier | Role::Porter | Role::Trader);
        let ok = trade && self.fleet.of(id).iter().filter_map(|v| self.fleet.get(*v)).any(|v| v.make == Make::Bicycle && self.ready(v) && apart(v.pos.into(), at) < 70.0);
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

    /// Old enough, awake enough and in one piece.
    pub fn fit_to_drive(&self, id: Id, make: Make) -> bool {
        let p = self.p(id);
        if let Some(d) = &p.droid {
            // (pedals, and a wheel)
            return p.alive() && d.moves() && d.go() == crate::droid::Go::Walk && d.able().hands == 2;
        }
        let age = p.age(&self.clock);
        let legs = p.body.legs();
        p.alive() && p.role != Role::Stock && legs[0].min(legs[1]) > 0.4 && age >= if make == Make::Bicycle { 8.0 } else { 12.0 } && p.body.health() > 45.0 && p.body.drunk < 0.35
    }

    /// Is there something to ride in for this journey, and does it pay? How long it takes, all told.
    pub(crate) fn ride(&mut self, id: Id, at: [f32; 3], to: [f32; 3], g: Goal, haste: bool) -> Option<(f64, Trip)> {
        let far = apart(at, to);
        if far < 25.0 || id <= PLAYER || self.fleet.all.is_empty() || matches!(g, Goal::Explore | Goal::Captive) {
            return None;
        }
        // at work they take what the house has; otherwise their own
        let p = self.p(id);
        let post = p.post.map(|w| (w.town, w.lot));
        let duty = matches!(g, Goal::Work | Goal::Trade);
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
            if far < worth(make) || !self.ready(v) || self.fleet.trips.values().any(|t| t.id == vid) || !self.may_drive(id, v) {
                continue;
            }
            // carts go to work and to market, not to the tavern
            if matches!(make.spec().power, Power::Hands | Power::Beast) && !matches!(make, Make::Coach) && !matches!(g, Goal::Work | Goal::Trade | Goal::Shop | Goal::Build) {
                continue;
            }
            // whoever can be seen gets into it in front of whoever is looking
            if !self.live.contains(&id) && self.fleet.watched(vid) {
                continue;
            }
            let from = [v.pos.x, v.pos.y, v.pos.z];
            let walk1 = apart(at, from);
            if walk1 > 70.0 || walk1 > far * 0.5 {
                continue;
            }
            let Some((line, (end, yaw))) = self.way(vid, to) else { continue };
            let walk2 = apart([end.x, end.y, end.z], to);
            let (long, secs) = road::by_road(&line);
            let top = pace_of(make) * if haste { 1.5 } else { 1.0 };
            let secs = secs.max(long / top.max(0.5));
            let pace = self.pace as f64;
            let foot = |d: f32| (d * 1.25 / 1.4) as f64 * pace * if haste { 0.45 } else { 1.0 };
            let (a, b, c) = (foot(walk1) + 5.0 * pace, secs as f64 * pace, foot(walk2) + 2.0 * pace);
            let all = a + b + c;
            if all > foot(far) * 0.92 {
                continue;
            }
            if best.as_ref().is_none_or(|q| all < q.0) {
                let now = self.clock.t;
                best = Some((all, Trip { id: vid, from: (Vec3::from(from), self.fleet.get(vid)?.yaw), to: (end, yaw), out: now + a, due: now + a + b, far: long, feet: [at, to], set_out: now, arrive: now + all, gone: false, line: Some(Arc::new(line)) }));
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
        let round = if spec.leans() { 15.0 } else if spec.team > 0 { 110.0 } else { 40.0 };
        let facing = (heading(yaw), round);
        let (ta, tb) = (land.town_at(pos.x as i32, pos.z as i32).map(|t| t.place), land.town_at(to[0] as i32, to[2] as i32).map(|t| t.place));
        let door = flat(to);
        if let (Some(a), Some(b)) = (ta, tb) {
            if a == b {
                let net = self.fleet.roads(&land, a);
                let small = self.fleet.get(vid)?.spec().leans();
                let full = self.fleet.about(door, 74.0, vid);
                let long = self.fleet.get(vid)?.spec().fore();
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
            // (whoever stands where the high road begins, and faces it, needs no street to get there)
            let out = mid[from] - here;
            let at_the_gate = out.length() < 14.0 && out.dot(facing.0) > 0.0;
            match first.across(here, facing, mid[from]) {
                Some(l) => line.extend(l),
                // (a team that would have to turn round in the road first has no way out of the town. Without this stretch the line would begin
                // beyond the houses, and go straight through them: so they walk)
                None if spec.team > 0 && !first.links.is_empty() && !at_the_gate => return None,
                None => {}
            }
            line.extend(mid[from..=till].iter().map(|p| (*p, 6.0)));
            let came = (mid[till] - mid[till.max(1) - 1]).normalize_or(Vec2::NEG_Y);
            let full = self.fleet.about(door, 82.0, vid);
            let long = self.fleet.get(vid)?.spec().fore();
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
        let now = self.clock.t;
        let land = self.land.clone();
        let mut over = vec![];
        // (whoever is on the road a long way off is looked up about once a second: nobody sees them jump, and there are a thousand of them at noon)
        let near = |t: &Trip| self.fleet.eye.is_some_and(|e| self.fleet.get(t.id).is_some_and(|v| (v.pos - e).length() < 900.0));
        let turn = (now * 20.0) as u64;
        let ids: Vec<Id> = self.fleet.trips.iter().filter(|(who, t)| !t.gone || now >= t.due || (turn + **who as u64).is_multiple_of(16) || near(t)).map(|q| *q.0).collect();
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
                    (v.touched, v.news) = (true, true);
                }
            }
            if t.gone {
                // where it is now, so that a map or a passer-by may say so
                let (at, f) = t.at(now);
                let mut done = now >= t.due;
                if done && self.fleet.eye.is_some_and(|e| (e.x - t.to.0.x).hypot(e.z - t.to.0.z) < crate::life::stage::REACH) {
                    // not out of thin air in front of the player: round the block once more, until
                    // they are seen to come (`drive_in`, which is asked no farther off than this) or are not looked for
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

    /// Once a night: fetched home, washed and mended, as far as the money goes.
    pub(crate) fn carts_home(&mut self) {
        let land = self.land.clone();
        let ids: Vec<Vid> = self.fleet.all.iter().filter(|(_, v)| v.touched && v.crew == [0; 6]).map(|(k, _)| *k).collect();
        for id in ids {
            if self.fleet.watched(id) || self.fleet.trips.values().any(|t| t.id == id) {
                continue;
            }
            let Some(v) = self.fleet.get(id) else { continue };
            let (owner, house, far, tier) = (v.owner, v.house, (v.pos - v.spot.0).length(), v.tier);
            if owner == PLAYER || v.thief == PLAYER {
                continue;
            }
            // rain and a cloth
            let hurt = v.harm;
            let wreck = hurt.works * 40.0 + (hurt.front + hurt.rear + hurt.left + hurt.right) * 14.0 + (hurt.glass.count_ones() + hurt.lamps.count_ones()) as f32 * 3.0;
            let purse = if owner > PLAYER && self.p(owner).alive() { self.p(owner).coins } else if house.is_some() { 1000.0 } else { 0.0 };
            let town = land.town_at(v.pos.x as i32, v.pos.z as i32).map(|t| t.place);
            let mend = wreck > 1.0 && purse > wreck * 2.2 && tier > 0;
            let home = far > 14.0 && !self.fleet.stands(Vec2::new(v.spot.0.x, v.spot.0.z), 5.6, id);
            let seen = home && self.fleet.eye.is_some_and(|e| (e - self.fleet.all[&id].spot.0).length() < 115.0);
            if mend {
                if owner > PLAYER {
                    self.p_mut(owner).coins -= wreck;
                }
                // the machine shop has it, or the smith
                if let Some(t) = town {
                    let shop = land.towns[t as usize].lots.iter().position(|l| l.order.works_as() == if matches!(land.towns[t as usize].culture, METRO | KURO) { crate::civ::arch::GARAGE } else { crate::civ::arch::SMITHY });
                    match shop.and_then(|l| self.lots.get_mut(&(t, l as u16))) {
                        Some(f) => { f.coins += wreck; f.took += wreck }
                        None => self.towns[t as usize].treasury += wreck,
                    }
                }
            }
            if let Some(v) = self.fleet.get_mut(id) {
                v.dirt = (v.dirt * if tier >= 2 { 0.4 } else { 0.85 }).max(0.03);
                v.blood *= 0.3;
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
        self.dirt = (self.dirt + far * 0.00004).min(1.0);
        (self.lit, self.m, self.placed, self.news, self.touched) = (false, Motion::default(), false, true, true);
        (self.crew, self.auto) = ([0; 6], None);
    }
    /// The same as `runs`, for a cart whose horse nobody has had to think of yet.
    pub fn roadworthy(&self) -> bool {
        self.harm.works < 0.9 && !self.down
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::society::tests::world;

    /// A cart with a horse before it, a few steps from where a street ends at the edge of a town. Faced inwards it goes wherever one likes.
    /// Faced outwards it goes nowhere, for nobody turns a team in the road: neither to the next corner, nor straight through the houses to
    /// the next town. What can be turned in the road is; and whoever has the high road before them simply drives out.
    #[test]
    fn a_team_at_the_end_of_a_street() {
        let mut s = world(5);
        let land = s.land.clone();
        let id = s.fleet.number();
        s.fleet.put(Vehicle::new(id, Make::Wain, HEARTH, 2, 7, Vec3::ZERO, 0.0));
        // where streets end that have no other beside them, and which way one looks who is about to drive off the end of one
        let ends = |net: &road::Net| -> Vec<(Vec2, Vec2)> {
            let off = |l: &road::Link, at: Vec2| { let (a, b) = (net.nodes[l.a as usize], net.nodes[l.b as usize]); let d = b - a; (at - a - d * ((at - a).dot(d) / d.length_squared().max(0.01)).clamp(0.0, 1.0)).length() };
            let mut v = vec![];
            for n in 0..net.nodes.len() as u32 {
                let on: Vec<&road::Link> = net.links.iter().filter(|l| l.a != l.b && (l.a == n || l.b == n)).collect();
                if let [l] = on[..] {
                    let (p, q) = (net.nodes[n as usize], net.nodes[if l.a == n { l.b } else { l.a } as usize]);
                    let out = (p - q).normalize_or_zero();
                    if l.long > 12.0 && net.links.iter().filter(|m| m.a != m.b && off(m, p - out * 5.0) < 3.0).count() == 1 {
                        v.push((p, out));
                    }
                }
            }
            v
        };
        let stand = |s: &mut Society, make: Make, (end, out): (Vec2, Vec2), inwards: bool| {
            let (p, d) = (end - out * 5.0, if inwards { -out } else { out });
            let y = s.land.level(p.x, p.y);
            let v = s.fleet.get_mut(id).expect("just put there");
            (v.make, v.pos, v.yaw) = (make, Vec3::new(p.x, y, p.y), yaw_of(Vec3::new(d.x, 0.0, d.y)));
            p
        };
        // somewhere with such a street, and a neighbour whom one gets to by some other
        let mut some = None;
        'found: for a in 0..s.towns.len() as u16 {
            if s.towns[a as usize].folk.is_empty() || land.towns[a as usize].culture >= HUSK {
                continue;
            }
            let net = s.fleet.roads(&land, a);
            for b in s.neighbours(a as usize) {
                let Some(gate) = road::country(&land, a, b).and_then(|mid| mid.into_iter().rev().find(|p| net.near(*p).is_some_and(|n| n.2 < 5.0))) else { continue };
                let doors: Vec<[f32; 3]> = (0..land.towns[b as usize].lots.len().min(60) as u16).step_by(7).map(|l| s.entry((b, l))).collect();
                for e in ends(&net).into_iter().filter(|e| (e.0 - gate).length() > 60.0) {
                    stand(&mut s, Make::Wain, e, true);
                    if let Some(to) = doors.iter().copied().find(|to| s.way(id, *to).is_some()) {
                        some = Some((a, b, gate, e, to));
                        break 'found;
                    }
                }
            }
        }
        let (a, b, gate, end, to) = some.expect("streets that end, and a way out of town from there");
        let name = |t: u16| land.history.places[t as usize].name.clone();
        let here = stand(&mut s, Make::Wain, end, true);
        let (line, _) = s.way(id, to).expect("just tried");
        eprintln!("from the end of a street in {} to {} in {:.0} m, by {} corners", name(a), name(b), road::by_road(&line).0, line.len());
        assert!((line[0].0 - here).length() < 16.0, "it begins {:.0} m away", (line[0].0 - here).length());
        // ---- the other way about
        stand(&mut s, Make::Wain, end, false);
        let w = s.way(id, to);
        assert!(w.is_none(), "it sets off for {} from {:?}, {:.0} m away behind the houses", name(b), w.as_ref().map(|w| w.0[0].0), w.as_ref().map_or(0.0, |w| (w.0[0].0 - here).length()));
        for make in [Make::HandCart, Make::Bicycle] {
            stand(&mut s, make, end, false);
            let (line, _) = s.way(id, to).expect("one turns that round");
            assert!((line[0].0 - here).length() < 16.0, "a {} begins {:.0} m away", make.spec().name, (line[0].0 - here).length());
        }
        // ---- and at the gate
        let net = s.fleet.roads(&land, a);
        if let Some(e) = ends(&net).into_iter().find(|e| (e.0 - gate).length() < 8.0 && (gate - e.0).dot(e.1) > -3.0) {
            let here = stand(&mut s, Make::Wain, e, false);
            let (line, _) = s.way(id, to).expect("it has the high road before it, and stays where it is");
            assert!((line[0].0 - here).length() < 16.0);
        }
    }
}
