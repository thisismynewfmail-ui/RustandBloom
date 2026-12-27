//! The yard on the stage: everything with wheels that somebody might see, twenty times a second.
//!
//! A vehicle at rest is a box in the ground (`Column::guests`) and costs nothing. One that moves is
//! stepped by `motion.rs`; here is what comes of it: dents, broken lamps, people thrown aside, the
//! ones who saw it, fuel, noise, and where everybody inside has got to.

use super::*;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::life::beast::{is_beast, COW, HORSE};
use crate::life::item::{Arm, How as Harms};
use crate::life::live::{dir_of, wrap, yaw_of, Bound, React};
use crate::life::person::{Id, PLAYER};
use crate::life::space;
use crate::life::stage::{Event, Noise, Plea, Stage};
use crate::rng::hash01;
use crate::world::chunk::{Reader, Store};
use glam::Vec2;
use std::sync::Arc;

/// How far from the player vehicles are stood on the ground.
const NEAR: f32 = 112.0;

/// A stretch of road that something heavy is about to be on.
#[derive(Clone, Copy, Debug)]
pub struct Sweep {
    pub id: Vid,
    pub at: Vec2,
    pub dir: Vec2,
    /// half its width and half its length
    pub half: Vec2,
    pub speed: f32,
    pub y: f32,
}
impl Sweep {
    /// Seconds until it is level with a point, and how far to the side of it that is; if ever.
    pub fn meets(&self, p: Vec2) -> Option<(f32, f32)> {
        let d = p - self.at;
        let along = d.dot(self.dir);
        (along > -self.half.y && self.speed > 0.5).then(|| (((along - self.half.y) / self.speed).max(0.0), d.dot(road::right(self.dir))))
    }
}

/// Tell the ground that something stands there, or no longer does.
fn guest(store: &Store, id: Vid, old: &[[f32; 6]], new: &[[f32; 6]]) {
    let cells = |b: &[f32; 6]| {
        let (x0, x1, z0, z1) = ((b[0] - 1.3).floor() as i32 >> 5, (b[3] + 1.3).floor() as i32 >> 5, (b[2] - 1.3).floor() as i32 >> 5, (b[5] + 1.3).floor() as i32 >> 5);
        (z0..=z1).flat_map(move |z| (x0..=x1).map(move |x| (x, z)))
    };
    let mut at: Vec<(i32, i32)> = old.iter().chain(new).flat_map(cells).collect();
    at.sort_unstable();
    at.dedup();
    for (x, z) in at {
        let Some(c) = store.col(x, z) else { continue };
        let mut c = c.write();
        let n = c.guests.len();
        c.guests.retain(|g| g.0 != id);
        let gone = c.guests.len() != n;
        let more: Vec<_> = new.iter().filter(|b| cells(b).any(|k| k == (x, z))).map(|b| (id, *b)).collect();
        if gone || !more.is_empty() {
            c.guests.extend(more);
            c.ground = c.ground.wrapping_add(1);
        }
    }
}

impl Stage {
    /// Twice a second: who is near, what came up with the ground, and what has to be stood on it.
    fn yard(&mut self) {
        let c = self.you.pos;
        self.soc.fleet.eye = self.you.here.then_some(c);
        let store = self.store.clone();
        // ---- props that were laid down as furniture
        let mut fresh = vec![];
        let (cx, cz) = ((c.x.floor() as i32) >> 5, (c.z.floor() as i32) >> 5);
        for z in cz - 4..=cz + 4 {
            for x in cx - 4..=cx + 4 {
                let Some(k) = store.col(x, z) else { continue };
                let Some(r) = k.try_read() else { continue };
                fresh.extend(r.wheels.iter().filter(|q| !self.soc.fleet.all.contains_key(&q.id) && !self.soc.fleet.gone.contains(&q.id)).cloned());
                if r.props.iter().any(|q| is_vehicle(q.kind)) {
                    // a new building has brought its own
                    drop(r);
                    let mut w = k.write();
                    let (a, b): (Vec<_>, Vec<_>) = std::mem::take(&mut w.props).into_iter().partition(|q| is_vehicle(q.kind));
                    fresh.extend(a.iter().cloned());
                    w.wheels.extend(a);
                    w.props = b;
                    w.ground = w.ground.wrapping_add(1);
                }
            }
        }
        for q in fresh {
            let soc = &mut self.soc;
            if let Some(id) = soc.fleet.wake(&q, &soc.land, &soc.people, &soc.lots, &soc.clock) {
                let v = soc.fleet.get(id).expect("just woken");
                if v.owner > PLAYER && v.spec().motor() {
                    let (who, k) = (v.owner, v.keys());
                    if !soc.p(who).bag.iter().any(|s| s.id == k.id && s.data == id) {
                        let _ = soc.p_mut(who).bag.add(k);
                    }
                }
            }
        }
        // ---- who is near. (What the sums are driving is not to be seen until somebody drives it)
        let away: rustc_hash::FxHashSet<Vid> = self.soc.fleet.trips.values().filter(|t| t.gone).map(|t| t.id).collect();
        let was = std::mem::take(&mut self.soc.fleet.near);
        let mut near: Vec<(f32, Vid)> = self
            .soc
            .fleet
            .all
            .values()
            .filter_map(|v| {
                let d = (v.pos.x - c.x).hypot(v.pos.z - c.z);
                (d < NEAR && (v.crew[0] != 0 || !away.contains(&v.id)) && store.loaded(v.pos.x.floor() as i32, v.pos.z.floor() as i32)).then_some((d, v.id))
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.soc.fleet.near = near.iter().map(|n| n.1).collect();
        for id in was.into_iter().filter(|id| !near.iter().any(|n| n.1 == *id)) {
            self.unyard(id);
        }
        // ---- and stands where. (The nearest is the last, and the first to be put down)
        self.soc.fleet.due.clear();
        for (_, id) in &near {
            let Some(v) = self.soc.fleet.get(*id) else { continue };
            if !v.placed {
                if v.crew == [0; 6] && v.auto.is_none() {
                    self.soc.fleet.due.insert(0, *id);
                }
            } else if let Some(b) = v.told.first() {
                // the ground may have been taken up and laid again since
                let k = ((b[0].floor() as i32) >> 5, (b[2].floor() as i32) >> 5);
                if store.col(k.0, k.1).is_some_and(|c| c.try_read().is_some_and(|c| !c.guests.iter().any(|g| g.0 == *id))) {
                    guest(&store, *id, &[], &v.told.clone());
                } else if v.m.asleep && (self.time * 2.0) as u32 % 4 == *id / 2 % 4 {
                    self.still_there(*id);
                }
            }
        }
        // whatever is moved out of sight has been moved by somebody
        let mine: Vec<Vid> = self.soc.fleet.near.clone();
        for id in mine {
            self.harness(id);
        }
    }

    /// Out of sight: nothing of it is left on the ground.
    fn unyard(&mut self, id: Vid) {
        let store = self.store.clone();
        let Some(v) = self.soc.fleet.get_mut(id) else { return };
        guest(&store, id, &v.told, &[]);
        v.told.clear();
        v.placed = false;
        v.m = Motion::default();
        v.on = false;
        let team = std::mem::take(&mut v.team);
        self.herd.retain(|b| !team.contains(&b.id) || b.owner == PLAYER);
    }

    /// Has somebody dug the ground away from under it?
    fn still_there(&mut self, id: Vid) {
        let Some(v) = self.soc.fleet.get(id) else { return };
        let (make, p, y) = (v.make, v.place(), v.pos.y);
        let store = self.store.clone();
        let told = v.told.clone();
        let mut lie = std::mem::take(&mut self.lie);
        let space = &mut self.space;
        // (it would find itself in its own way)
        let h = under(&store, &mut |x, z| space.spans(&store, x, z), make, &p, &mut lie, &told);
        self.lie = lie;
        if h.is_none_or(|h| (h - y).abs() > 0.06) && !make.spec().floats() {
            self.stir(id);
        }
    }

    /// Put one on its wheels where it is said to be, or as near to that as it will go.
    pub(in crate::life) fn stand(&mut self, id: Vid) -> bool {
        let Some(v) = self.soc.fleet.get(id) else { return false };
        let (make, at, touched) = (v.make, v.place(), v.touched || v.house.is_some());
        let store = self.store.clone();
        let mut lie = std::mem::take(&mut self.lie);
        let space = &mut self.space;
        let mut furn = |x: i32, z: i32| space.spans(&store, x, z);
        let f = heading(at.yaw);
        let r = road::right(f);
        let mut found = None;
        // as laid down; a step to and fro; something smaller; and last, somewhere close by
        let mut tries = vec![make];
        if !touched {
            tries.extend(match make.spec().power { Power::Motor if !make.spec().leans() => &[Make::City, Make::Kei, Make::Scooter][..], Power::Motor => &[Make::Scooter, Make::Bicycle], Power::Beast | Power::Steam => &[Make::HandCart], _ => &[] });
        }
        'made: for m in tries {
            for (a, b) in [(0.0, 0.0), (0.6, 0.0), (-0.6, 0.0), (0.0, 0.35), (0.0, -0.35), (1.3, 0.0), (-1.3, 0.0), (0.0, 0.8), (0.0, -0.8), (2.2, 0.0), (-2.2, 0.0)] {
                let d = f * a + r * b;
                let p = Place { pos: at.pos + Vec3::new(d.x, 0.0, d.y), yaw: at.yaw };
                if let Some(y) = fits(&store, &mut furn, m, &p, &mut lie) {
                    found = Some((m, Place { pos: Vec3::new(p.pos.x, y, p.pos.z), ..p }));
                    break 'made;
                }
            }
        }
        if found.is_none() {
            // any clear bit of ground that is not further than one would push it
            'far: for k in 1..=10 {
                for a in 0..12 {
                    let d = Vec2::from_angle(a as f32 * 0.5236) * k as f32 * 1.1;
                    for turn in [0.0, 0.7854, 1.5708] {
                        let p = Place { pos: at.pos + Vec3::new(d.x, 0.0, d.y), yaw: wrap(at.yaw + turn) };
                        if let Some(y) = fits(&store, &mut furn, make, &p, &mut lie) {
                            found = Some((make, Place { pos: Vec3::new(p.pos.x, y, p.pos.z), ..p }));
                            break 'far;
                        }
                    }
                }
            }
        }
        let (m, p) = found.unwrap_or((make, at));
        let mut place = p;
        let mut motion = Motion::default();
        let body = Body { make: m, laden: 1.0, power: 0.0, top: 0.0, held: false, down: self.soc.fleet.get(id).is_some_and(|v| v.down) };
        let mut rd = Reader::new(&store);
        motion.settle(&body, &mut place, &mut lie, &mut rd, &mut furn, None);
        self.lie = lie;
        let Some(v) = self.soc.fleet.get_mut(id) else { return false };
        (v.make, v.pos, v.yaw, v.m, v.placed, v.news) = (m, place.pos, place.yaw, motion, true, true);
        v.m.asleep = true;
        self.at_rest(id);
        found.is_some()
    }

    /// It stands: from now on it is part of the ground.
    fn at_rest(&mut self, id: Vid) {
        let store = self.store.clone();
        let Some(v) = self.soc.fleet.get_mut(id) else { return };
        let b = v.boxes();
        guest(&store, id, &v.told, &b);
        (v.told, v.m.asleep, v.news) = (b, true, true);
    }

    /// It is about to move, or something has moved it.
    pub fn stir(&mut self, id: Vid) {
        let store = self.store.clone();
        let Some(v) = self.soc.fleet.get_mut(id) else { return };
        if !v.told.is_empty() {
            guest(&store, id, &v.told, &[]);
            v.told.clear();
        }
        (v.m.asleep, v.m.rest, v.touched, v.news) = (false, 0.0, true, true);
    }

    /// A cart in sight has its horse, and the horse has it.
    fn harness(&mut self, id: Vid) {
        let Some(v) = self.soc.fleet.get(id) else { return };
        let s = v.spec();
        if s.team == 0 || !v.placed {
            return;
        }
        let team: Vec<Id> = v.team.iter().copied().filter(|b| self.beast(*b).is_some_and(|b| b.alive())).collect();
        if team.len() == v.team.len() && !team.is_empty() {
            return;
        }
        let (seed, owner, first, n, lost) = (v.seed, v.owner, v.team.is_empty() && v.horses > 0, s.team, v.team.len() - team.len());
        let (poor, have, make) = (0.45 - 0.1 * v.tier as f32, v.horses as usize, v.make);
        let yokes = [v.yoke(0), v.yoke(1)];
        let mut team = team;
        if first {
            // an ox for the poor, horses for whoever can feed them
            let k = if make == Make::Wain && hash01(seed as u64, &[0x0C5]) < poor { COW } else { HORSE };
            for i in 0..n.min(have) {
                let (at, yaw) = yokes[i];
                let b = self.spawn(k, at, crate::rng::hash(seed as u64, &[i as i64, 0x4095]));
                if let Some(q) = self.beast_mut(b) {
                    (q.owner, q.yaw, q.hitch, q.trust) = (if owner == PLAYER { 0 } else { owner }, yaw, id, 0.6);
                }
                team.push(b);
            }
        }
        if let Some(v) = self.soc.fleet.get_mut(id) {
            v.horses = (v.horses as usize).saturating_sub(lost) as u8;
            v.team = team;
            v.news = true;
        }
    }

    /// Everything that moves, moves.
    pub(in crate::life) fn roll(&mut self, dt: f32) {
        self.yard_t -= dt;
        if self.yard_t <= 0.0 {
            self.yard_t = 0.5;
            self.yard();
        }
        // two at a time, so that nobody driving into a town is held up by what is parked there; but
        // all of them before anybody has looked
        for _ in 0..if self.time < 1.0 { 400 } else { 2 } {
            let Some(id) = self.soc.fleet.due.pop() else { break };
            if self.soc.fleet.get(id).is_some_and(|v| !v.placed && v.crew == [0; 6]) {
                self.stand(id);
                self.harness(id);
            }
        }
        self.sweeps.clear();
        if self.soc.fleet.mine.is_some() && (!self.soc.p(PLAYER).alive() || !self.you.here) {
            self.unseat_you();
        }
        let ids: Vec<Vid> = self.soc.fleet.near.iter().copied().filter(|id| self.soc.fleet.get(*id).is_some_and(|v| v.placed && (!v.m.asleep || v.crew != [0; 6] || v.open != v.ajar || v.horn > 0.0 || v.back_t > 0.0))).collect();
        if ids.is_empty() {
            return;
        }
        let sky = Sky { rain: self.soc.rain, frost: self.soc.cold > 1.02 };
        let store = self.store.clone();
        let mut lie = std::mem::take(&mut self.lie);
        for id in ids {
            let Some(mut v) = self.soc.fleet.all.remove(&id) else { continue };
            for (o, a) in v.open.iter_mut().zip(&v.ajar) {
                *o += (*a - *o).clamp(-dt * 2.6, dt * 2.6);
            }
            v.horn = (v.horn - dt).max(0.0);
            if v.back_t > 0.0 {
                v.back_t -= dt;
                if v.back_t <= 0.0 {
                    v.ajar[4] = 0.0;
                }
                v.news = true;
            }
            v.news |= v.open != v.ajar;
            v.hush = (v.hush - dt).max(0.0);
            // whoever has been lifted out of it by some other hand is not in it any more
            for i in 0..v.crew.len() {
                let c = v.crew[i];
                if c > PLAYER && self.get(c).is_none_or(|a| a.ride.is_none_or(|r| r.0 != id)) {
                    v.crew[i] = 0;
                    if i == 0 {
                        (v.auto, v.on, v.beacon, v.blink) = (None, false, false, 0);
                    }
                }
            }
            // ---- hands and feet
            let who = v.crew[0];
            v.want = match who {
                0 => Want { hand: !v.spec().floats(), ..Default::default() },
                PLAYER => self.you.drive.unwrap_or(Want { hand: true, ..Default::default() }),
                _ => self.chauffeur(&mut v, dt),
            };
            if who != 0 && !self.soc.p(who).body.conscious() {
                // nobody is driving any more, whoever is in the seat
                v.want = Want { gas: 0.0, turn: v.want.turn * 0.5, hand: false };
            }
            self.ignition(&mut v, dt);
            if v.m.asleep && (v.want.gas != 0.0 || v.auto.is_some()) {
                guest(&store, id, &v.told, &[]);
                v.told.clear();
                v.m.asleep = false;
            }
            if !v.m.asleep {
                let was = v.place();
                let others: Vec<Other> = self.soc.fleet.near.iter().filter_map(|o| self.soc.fleet.get(*o)).filter(|o| o.placed && (o.pos - v.pos).length_squared() < 196.0).map(|o| o.other()).collect();
                let mut body = v.body();
                if v.spec().power == Power::Beast {
                    (body.top, body.power) = self.pulled(&v, body.power);
                }
                let mut p = was;
                let bangs = {
                    let space = &mut self.space;
                    let mut r = Reader::new(&store);
                    let mut m = std::mem::take(&mut v.m);
                    let b = m.step(&body, &mut p, v.want, sky, &mut lie, &mut r, &mut |x, z| space.spans(&store, x, z), &others, None, dt);
                    v.m = m;
                    b
                };
                (v.pos, v.yaw) = (p.pos, p.yaw);
                let far = (p.pos - was.pos).length();
                v.far += far;
                v.touched |= far > 0.01;
                if v.on {
                    v.burn(far * (0.6 + 0.7 * v.want.gas.abs()) + dt * 0.5);
                }
                self.muddy(&mut v, far, sky);
                self.crunch(&mut v, bangs);
                self.lead(&mut v, dt);
                self.crowd(&mut v, dt);
                if v.m.wade > 0.85 && !v.spec().floats() && v.harm.works < 1.0 {
                    v.harm.works = (v.harm.works + dt * 0.5).min(1.0);
                    if v.harm.works >= 1.0 {
                        self.events.push(Event::Sound { name: "stall", at: v.pos, loud: 0.8 });
                    }
                }
                let speed = v.m.speed();
                if speed > 1.2 {
                    let o = v.other();
                    self.sweeps.push(Sweep { id, at: o.mid, dir: o.vel.normalize_or(o.fwd), half: o.half, speed, y: v.pos.y });
                }
                if v.horn > 0.0 && speed < 2.7 {
                    // whoever is being hooted at had better not wait to find out
                    let o = v.other();
                    self.sweeps.push(Sweep { id, at: o.mid, dir: o.fwd, half: o.half, speed: 3.0, y: v.pos.y });
                }
                v.news = true;
            }
            if v.on && v.fuel <= 0.0 && v.spec().motor() {
                v.on = false;
                self.events.push(Event::Sound { name: "stall", at: v.pos, loud: 0.7 });
                if who == PLAYER {
                    self.events.push(Event::Toast(if v.electric() { "The battery is flat." } else { "Not a drop left in the tank." }.into()));
                }
            }
            self.seats(&v);
            let done = v.m.rest > 0.7 && v.crew[0] == 0 && !v.spec().floats() && v.auto.is_none();
            self.soc.fleet.all.insert(id, v);
            if done && self.soc.fleet.get(id).is_some_and(|v| !v.m.asleep) {
                self.at_rest(id);
            }
        }
        self.lie = lie;
        self.scatter();
    }

    /// Turn the key when somebody means to go, and off again when they have gone.
    fn ignition(&mut self, v: &mut Vehicle, _dt: f32) {
        if !v.spec().motor() {
            return;
        }
        let who = v.crew[0];
        let runs = v.runs() && !v.down && who != 0;
        if !v.on && runs && v.want.gas != 0.0 {
            v.on = true;
            let name = if v.electric() { "whirr" } else if v.spec().power == Power::Steam { "steam" } else { "start" };
            self.events.push(Event::Sound { name, at: v.pos + Vec3::Y * 0.7, loud: 0.7 });
            v.lit |= self.soc.clock.is_night() && who != PLAYER;
        } else if !runs && !v.on && v.want.gas.abs() > 0.3 && who == PLAYER && v.hush <= 0.0 {
            // it turns over, and that is all
            v.hush = 1.6;
            self.events.push(Event::Sound { name: "cough", at: v.pos + Vec3::Y * 0.7, loud: 0.6 });
            let why = if v.down { "It is lying on its side." } else if v.fuel <= 0.0 { if v.electric() { "The battery is flat." } else if v.spec().power == Power::Steam { "The fire is out. It wants coal." } else { "The tank is empty." } } else { "Something in it is broken past starting." };
            self.events.push(Event::Toast(why.into()));
        } else if v.on && who == 0 {
            v.on = false;
        }
        if v.on && (v.harm.works >= 0.95) {
            v.on = false;
            self.events.push(Event::Sound { name: "stall", at: v.pos, loud: 0.8 });
        }
    }

    /// What the team can do just now.
    fn pulled(&self, v: &Vehicle, power: f32) -> (f32, f32) {
        let best = v.team.iter().filter_map(|b| self.beast(*b)).filter(|b| b.alive() && b.stun <= 0.0).map(|b| match b.kind { HORSE => 1.0, _ => 0.55 }).fold(0.0, f32::max);
        (v.spec().top[0] * best.max(0.1), if best > 0.0 && v.crew[0] != 0 { power.max(0.6) } else { 0.0 })
    }

    /// The beasts go where the shafts go.
    fn lead(&mut self, v: &mut Vehicle, dt: f32) {
        for (i, id) in v.team.clone().into_iter().enumerate() {
            let (at, yaw) = v.yoke(i);
            let store = self.store.clone();
            let mut r = Reader::new(&store);
            if let Some(b) = self.beast_mut(id) {
                let y = space::footing(&mut r, at.x, b.pos.y.max(v.pos.y - 0.6) + 0.3, at.z).0;
                let to = Vec3::new(at.x, if (y - v.pos.y).abs() < 1.6 { y } else { at.y }, at.z);
                b.vel = if dt > 0.0 { (to - b.pos) / dt } else { Vec3::ZERO };
                b.vel.y = 0.0;
                (b.pos, b.yaw) = (Vec3::new(to.x, b.pos.y + (to.y - b.pos.y).clamp(-4.0 * dt, 4.0 * dt), to.z), yaw);
                if (b.pos.y - to.y).abs() > 1.2 {
                    b.pos.y = to.y;
                }
            }
        }
    }

    /// Whoever sits in it is where it is.
    fn seats(&mut self, v: &Vehicle) {
        for (i, who) in v.aboard() {
            if who == PLAYER {
                continue;
            }
            let (at, yaw) = v.sits(i);
            let seat = v.seat(i);
            let Some(a) = self.get_mut(who) else { continue };
            (a.pos, a.yaw, a.bearing, a.vel) = (at, yaw, yaw, Vec3::ZERO);
            a.anchored = true;
            a.touch.ground = true;
            a.seat = seat.h / 32.0;
            a.ride = Some((v.id, i as u8));
            if seat.how == How::Shafts {
                // on foot, but not free to wander
                a.vel = v.m.vel;
                a.stance = Stance::Stand;
            } else if a.stance != Stance::Down {
                a.stance = if seat.how == How::Laid { Stance::Lie } else { Stance::Sit };
            }
        }
    }

    /// Roads leave their mark, and rain takes it off again.
    fn muddy(&mut self, v: &mut Vehicle, far: f32, sky: Sky) {
        let soft = (1.0 - v.m.hold).clamp(0.0, 1.0);
        v.dirt = (v.dirt + far * 0.00010 * (0.3 + 3.0 * soft * (1.0 + sky.rain))).min(1.0);
        if sky.rain > 0.3 {
            v.blood = (v.blood - far * 0.0008).max(0.0);
        }
    }

    /// What running into things does.
    fn crunch(&mut self, v: &mut Vehicle, bangs: Vec<Bang>) {
        let Some(worst) = bangs.iter().max_by(|a, b| a.speed().total_cmp(&b.speed())).copied() else { return };
        let f = heading(v.yaw);
        let r = road::right(f);
        let by = v.crew[0];
        for b in &bangs {
            let Bang::Other { id, at, push, speed } = *b else { continue };
            // the other one gets the same back
            self.stir(id);
            let Some(mut o) = self.soc.fleet.all.remove(&id) else { continue };
            let (spec, laden, pos) = (o.spec(), o.laden(), o.pos);
            o.m.pushed(spec, laden, pos, push, at);
            if speed > 2.4 {
                let k = push.length() / (spec.mass * laden) * 0.09;
                let n = push.normalize_or_zero();
                let of = heading(o.yaw);
                o.dent(n.dot(road::right(of)), n.dot(of), k.min(0.7), speed);
                let owner = o.owner;
                if by != 0 && owner != 0 && owner != by && speed > 3.0 && by == PLAYER {
                    self.spoiled(by, owner, o.pos, speed);
                }
            }
            self.soc.fleet.all.insert(id, o);
        }
        let speed = worst.speed();
        let at = match worst { Bang::Wall { at, .. } | Bang::Other { at, .. } => at, _ => v.pos };
        if speed > 1.6 && v.hush <= 0.0 {
            v.hush = 0.25;
            self.events.push(Event::Sound { name: if speed > 5.0 { "crash" } else { "bump" }, at, loud: (speed * 0.12).clamp(0.25, 1.6) });
            self.noises.push(Noise { at, loud: 5.0 + speed * 2.4, by: if by != 0 { by } else { v.owner }, dire: speed > 7.0, plea: Plea::None });
        }
        if speed < 2.4 {
            return;
        }
        let k = ((speed - 2.2) / 15.0).clamp(0.0, 1.0).powf(1.25) * if v.spec().mass > 3000.0 { 0.55 } else { 1.0 };
        match worst {
            Bang::Ground { .. } => {
                v.harm.works = (v.harm.works + k * 0.8).min(1.0);
                v.harm.front = (v.harm.front + k * 0.3).min(1.0);
            }
            Bang::Wall { n, .. } => v.dent(n.dot(r), n.dot(f), k, speed),
            Bang::Other { push, .. } => { let n = -push.normalize_or_zero(); v.dent(n.dot(r), n.dot(f), k, speed) }
        }
        if speed > 5.0 {
            self.events.push(Event::Spark { at });
        }
        // ---- and to whoever is inside
        let open = v.spec().leans() || matches!(v.spec().power, Power::Beast | Power::Hands);
        let crew: Vec<(usize, Id)> = v.aboard().collect();
        if open && speed > 5.5 && v.spec().leans() {
            // over the handlebars
            v.down = true;
            for (_, who) in &crew {
                self.thrown_off(v, *who, speed);
            }
            return;
        }
        for (_, who) in crew {
            if who == PLAYER {
                self.events.push(Event::Jolt { force: (speed * 0.09).min(1.5) });
            }
            if speed > 7.0 {
                let harm = (speed - 6.0) * if open { 2.4 } else { 1.6 };
                self.bruise(who, 0, 0.72, harm, Vec3::new(f.x, 0.0, f.y), "a crash");
            }
        }
    }

    /// Blunt harm with nobody's name on it, or with somebody's. `how` is what the stone will say.
    pub(in crate::life) fn bruise(&mut self, who: Id, by: Id, h: f32, harm: f32, dir: Vec3, how: &str) {
        let arm = Arm { how: Harms::Blunt, damage: harm, reach: 1.0, pace: 1.0, ammo: 0, load: 0, spread: 0.0, pellets: 1, two: false, noise: 4.0 };
        let was = is_beast(who) || self.soc.p(who).alive();
        let side = self.rng.range(-1.0, 1.0);
        self.wound(who, by, h, side, &arm, 1.0, dir);
        if was && !is_beast(who) && !self.soc.p(who).alive() {
            self.soc.p_mut(who).cause = how.into();
        }
    }

    /// Off a saddle and through the air.
    fn thrown_off(&mut self, v: &mut Vehicle, who: Id, speed: f32) {
        let i = v.crew.iter().position(|c| *c == who);
        let (at, _) = i.map_or((v.pos, 0.0), |i| v.sits(i));
        if let Some(i) = i {
            v.crew[i] = 0;
        }
        let fling = v.m.vel * 0.6 + dir_of(v.yaw) * speed * 0.35 + Vec3::Y * (2.0 + speed * 0.16);
        if who == PLAYER {
            self.events.push(Event::Thrown { at: at + Vec3::Y * 0.6, vel: fling });
        } else if let Some(a) = self.get_mut(who) {
            a.ride = None;
            a.anchored = false;
            a.pos = at + Vec3::Y * 0.4;
            a.vel = fling;
            a.seat = 0.0;
            a.stance = Stance::Down;
            a.react = React::Down { t: 3.5 };
            a.plan.clear();
        }
        v.auto = None;
        self.bruise(who, 0, 0.6, (speed - 3.5).max(1.0) * 2.2, dir_of(v.yaw), "a fall from the saddle");
    }

    /// People and beasts it has reached: shouldered aside if it is slow, thrown if it is not.
    fn crowd(&mut self, v: &mut Vehicle, _dt: f32) {
        let reach = v.spec().half().z + 1.6;
        let speed = v.m.speed();
        let o = v.other();
        let by = v.crew[0];
        let near: Vec<(Id, Vec3, f32, Vec3, f32)> = self.near(v.pos, reach).map(|s| (s.id, s.pos, s.wide, s.vel, s.tall)).collect();
        for (id, at, wide, vel, tall) in near {
            if v.crew.contains(&id) || v.team.contains(&id) || at.y > o.hi || at.y + tall < o.lo {
                continue;
            }
            // (whoever rides something else is as hard to reach as the thing they ride)
            let (at, riding) = match self.get(id) { Some(a) => (a.pos, a.ride.is_some()), None if id == PLAYER => (self.you.pos, self.ridden().is_some()), _ => (at, false) };
            if riding {
                continue;
            }
            let (far, n) = v.outside(at);
            if far > wide {
                continue;
            }
            let k = Vec2::new(at.x - v.pos.x, at.z - v.pos.z);
            let u = Vec2::new(v.m.vel.x, v.m.vel.z) + Vec2::new(v.m.spin * k.y, -v.m.spin * k.x) - Vec2::new(vel.x, vel.z);
            let into = u.dot(n);
            let out = Vec3::new(n.x, 0.0, n.y);
            if into < 3.3 || speed < 2.4 {
                // a shove with the wing
                if id == PLAYER {
                    continue; // (they see to that themselves)
                }
                let by = out * (wide - far + 0.02).min(0.35);
                if is_beast(id) {
                    if let Some(b) = self.beast_mut(id) {
                        b.pos += by;
                    }
                } else {
                    self.nudge(id, by);
                }
                continue;
            }
            // ---- struck
            let heavy = (v.spec().mass / 900.0).clamp(0.12, 1.6);
            let dir = (out * 0.45 + v.m.vel.normalize_or_zero()).normalize_or(out);
            let harm = ((into - 1.6).powf(1.55) * 1.35 * heavy.powf(0.6)).min(160.0);
            let fling = dir * into * (0.45 + 0.35 * heavy.min(1.0)) + Vec3::Y * (1.2 + into * 0.24).min(5.0);
            self.events.push(Event::Sound { name: "crash", at: at + Vec3::Y * 0.8, loud: (into * 0.07).clamp(0.2, 1.0) });
            if is_beast(id) {
                let dead = self.hurt_beast(id, by, harm, dir);
                if let Some(b) = self.beast_mut(id) {
                    b.vel += fling;
                    b.stun = b.stun.max(1.2);
                }
                v.blood = (v.blood + 0.12 + 0.2 * dead as u8 as f32).min(1.0);
            } else {
                // legs first, then the bonnet, then the road
                self.bruise(id, by, 0.28, harm * 0.45, dir, "the wheels of a car");
                if into > 4.5 {
                    self.bruise(id, by, 0.62, harm * 0.40, dir, "the wheels of a car");
                }
                if into > 7.0 {
                    self.bruise(id, by, 0.93, harm * 0.35, dir, "the wheels of a car");
                    self.events.push(Event::Blood { at: at + Vec3::Y * 0.9, dir, amount: (into * 0.07).min(1.4) });
                }
                if id == PLAYER {
                    self.events.push(Event::Thrown { at, vel: fling });
                } else if let Some(a) = self.get_mut(id) {
                    a.vel = fling;
                    a.touch.ground = false;
                    a.stance = Stance::Down;
                    a.react = React::Down { t: 2.0 + into * 0.35 };
                    a.act = Act::None;
                }
                v.blood = (v.blood + (into * 0.035).min(0.4)).min(1.0);
            }
            // it is not good for the car either
            let f = o.fwd;
            v.dent(-n.dot(road::right(f)), -n.dot(f), (into / 40.0 * if is_beast(id) { 2.0 } else { 0.7 }).min(0.3), into * 0.5);
            let slow = 1.0 - (70.0 / (v.spec().mass + 70.0)).min(0.6) * 0.8;
            v.m.vel *= slow;
            if v.spec().leans() && into > 5.0 {
                let crew: Vec<Id> = v.aboard().map(|c| c.1).collect();
                v.down = true;
                for who in crew {
                    self.thrown_off(v, who, into * 0.8);
                }
            }
            if by == PLAYER {
                self.events.push(Event::Jolt { force: 0.5 });
            }
        }
    }

    /// Moved bodily, if there is anywhere to move to.
    fn nudge(&mut self, id: Id, by: Vec3) {
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let mut sol = space::Solid::default();
        let Some(a) = self.get_mut(id) else { return };
        if a.anchored {
            return;
        }
        let (mut p, mut v) = (a.pos, by / 0.05);
        sol.gather(&mut r, None, p - Vec3::new(0.9, 0.7, 0.9), p + Vec3::new(0.9, a.bulk.h.max(0.8) + 0.4, 0.9));
        space::slide(&mut sol, &mut r, &mut p, &mut v, a.bulk, 0.05, 0.55);
        a.pos = Vec3::new(p.x, p.y, p.z);
    }

    /// Whoever stands in the road sees it coming, most of them, and most of those jump.
    fn scatter(&mut self) {
        if self.sweeps.is_empty() {
            return;
        }
        let list = self.sweeps.clone();
        let now = self.time;
        // a cat has more sense than to wait and see
        for b in self.herd.iter_mut().filter(|b| b.alive() && b.hitch == 0 && !b.kind().machine && b.grab == 0) {
            let p = Vec2::new(b.pos.x, b.pos.z);
            if let Some((s, _, x)) = list.iter().filter(|s| (s.y - b.pos.y).abs() < 2.5).find_map(|s| s.meets(p).filter(|(t, x)| *t < 2.0 && x.abs() < s.half.x + 0.8).map(|(t, x)| (*s, t, x))) {
                let d = road::right(s.dir) * if x < 0.0 { -1.0 } else { 1.0 };
                b.goal = Some(b.pos + Vec3::new(d.x, 0.0, d.y) * 4.5);
                b.urge = crate::life::beast::Urge::Roam;
                b.vel += Vec3::new(d.x, 0.0, d.y) * b.kind().run.min(6.0) * 0.35;
            }
        }
        for i in 0..self.live.len() {
            let Some(a) = &self.live[i] else { continue };
            if a.ride.is_some() || a.anchored || now < a.leap_t || a.bound != Bound::Free || !matches!(a.react, React::None | React::Gawk { .. } | React::Startle { .. } | React::Follow { .. } | React::Flee { .. }) {
                continue;
            }
            let p = Vec2::new(a.pos.x, a.pos.z);
            let Some((s, t, side)) = list.iter().filter(|s| (s.y - a.pos.y).abs() < 2.5 && s.speed > 2.6).find_map(|s| s.meets(p).filter(|(t, x)| *t < 1.5 && x.abs() < s.half.x + 0.55).map(|(t, x)| (*s, t, x))) else { continue };
            let who = a.id;
            // with one's back to it there is only the sound of it to go by, and that comes late; a
            // battery makes hardly any
            let to = Vec3::new(s.at.x - p.x, 0.0, s.at.y - p.y).normalize_or_zero();
            let behind = dir_of(a.yaw).dot(to) < -0.15;
            if behind {
                let quiet = self.soc.fleet.get(s.id).is_some_and(|v| v.electric() || !v.spec().motor()) as u8 as f32;
                if t > 0.9 * (1.0 + 8.0 / s.speed.max(3.0)) * hash01(who as u64 ^ 0xEA2, &[(now * 0.4) as i64]) * (1.0 - 0.3 * quiet) {
                    continue;
                }
            }
            let ph = self.soc.p_mut(who).pheno();
            let q = self.soc.p(who);
            let age = q.age(&self.soc.clock);
            let r = hash01(who as u64 ^ 0xD0D6E, &[(now * 0.7) as i64]);
            // a car can be heard; not by everybody, and not in time by everybody
            let slow = (age - 60.0).max(0.0) * 0.012 + q.body.drunk * 0.6 + (1.0 - q.body.gait()) * 0.4 + if age < 7.0 { 0.25 } else { 0.0 };
            let aware = r > 0.05 + slow * 0.5;
            let freeze = hash01(who as u64 ^ 0xF2EE, &[(now * 0.7) as i64]) < 0.07 + 0.16 * (ph.temper.neuro.max(0.0)) + slow * 0.3;
            let Some(a) = self.live[i].as_deref_mut() else { continue };
            a.leap_t = now + if aware { 1.6 } else { 0.5 };
            if !aware {
                continue;
            }
            a.gaze = Vec3::new(s.at.x, s.y + 1.0, s.at.y);
            a.feel("surprise", 0.6);
            a.feel("fear", 0.35 + 0.2 * (s.speed / 10.0).min(1.0));
            if freeze {
                a.react = React::Startle { t: 1.0 };
                a.halt();
                continue;
            }
            // out of it by the shorter way
            let k = if side.abs() < 0.12 { if r > 0.5 { 1.0 } else { -1.0 } } else { side.signum() };
            let d = road::right(s.dir) * k;
            let need = s.half.x + 0.75 - side.abs();
            let quick = (need / t.max(0.25)).clamp(2.2, 4.0 - slow.min(1.2));
            // it takes a moment to understand, and another to get one's feet to move
            let from = now + 0.16 + 0.20 * behind as u8 as f32 + 0.16 * r + slow * 0.25;
            a.leap = Some((Vec3::new(d.x, 0.0, d.y) * quick, from, from + (need / quick).clamp(0.2, 0.75)));
            a.halt();
            if s.speed > 6.0 && r > 0.6 && a.say.is_none() {
                let to = self.soc.fleet.get(s.id).map_or(0, |v| v.crew[0]);
                let mut b = self.live[i].take().expect("there");
                self.utter(&mut b, to, &crate::life::talk::Topic::Insult);
                self.live[i] = Some(b);
            }
        }
    }

    /// Is something about to go by, right where somebody is about to step?
    pub(in crate::life) fn traffic(&self, at: Vec3, step: Vec3) -> bool {
        let p = Vec2::new(at.x, at.z);
        let n = p + Vec2::new(step.x, step.z).normalize_or_zero() * 0.9;
        self.sweeps.iter().any(|s| {
            (s.y - at.y).abs() < 2.5
                && s.meets(n).is_some_and(|(t, x)| t < 2.4 && x.abs() < s.half.x + 0.7)
                // whoever is already in front of it does better to keep going
                && s.meets(p).is_none_or(|(_, x)| x.abs() > s.half.x + 0.35)
        })
    }

    /// Where the player would stand if they got out now, for the books.
    pub fn beside_you(&self) -> Option<Vec3> {
        let (id, seat) = self.ridden()?;
        way_out(&mut space::Space::default(), &self.store, self.soc.fleet.get(id)?, seat)
    }

    /// What the player sits in: which vehicle, which seat.
    pub fn ridden(&self) -> Option<(Vid, usize)> {
        let id = self.soc.fleet.mine?;
        let v = self.soc.fleet.get(id)?;
        v.crew.iter().position(|c| *c == PLAYER).map(|i| (id, i))
    }

    /// A vehicle has been knocked about, and it was somebody's.
    fn spoiled(&mut self, by: Id, owner: Id, at: Vec3, speed: f32) {
        let seen = self.onlookers(&[by]);
        if seen.is_empty() && !self.live.iter().flatten().any(|a| a.id == owner) {
            return;
        }
        let act = crate::life::person::Deed::Wrecked;
        self.soc.wrong(act, by, owner, act.weigh().0 * (speed / 10.0).min(1.0), at.into(), &seen);
    }
}

impl Bang {
    pub fn speed(&self) -> f32 {
        match self { Bang::Wall { speed, .. } | Bang::Ground { speed } | Bang::Other { speed, .. } => *speed }
    }
}

impl Vehicle {
    /// Pushed in on the side something came from: `x` and `z` say which way it was pushed, across
    /// and along.
    pub(in crate::life) fn dent(&mut self, x: f32, z: f32, k: f32, speed: f32) {
        let h = &mut self.harm;
        let bit = |n: i64| hash01(self.seed as u64, &[n, (speed * 10.0) as i64]);
        let up = |v: &mut f32, k: f32| *v = (*v + k).min(1.0);
        if z < -0.55 {
            up(&mut h.front, k);
            up(&mut h.works, k * 0.62);
            if k > 0.10 && bit(1) < 0.4 + k { h.lamps |= if x > 0.0 { 1 } else { 2 } }
            if k > 0.30 { h.lamps |= 3 }
            if k > 0.28 && bit(2) < k + 0.35 { h.glass |= 1 }
        } else if z > 0.55 {
            up(&mut h.rear, k);
            up(&mut h.works, k * 0.15);
            if k > 0.10 && bit(3) < 0.5 + k { h.lamps |= if x > 0.0 { 4 } else { 8 } }
            if k > 0.28 && bit(4) < k + 0.3 { h.glass |= 2 }
        } else if x > 0.0 {
            up(&mut h.left, k);
            up(&mut h.works, k * 0.2);
            if k > 0.18 { h.glass |= 4 }
        } else {
            up(&mut h.right, k);
            up(&mut h.works, k * 0.2);
            if k > 0.18 { h.glass |= 8 }
        }
        (self.news, self.touched) = (true, true);
    }

    /// Where the beasts stand: beside one another in front, as the shafts point.
    pub fn yoke(&self, i: usize) -> (Vec3, f32) {
        let s = self.spec();
        let back = self.make == Make::Coach;
        // a wain has its shafts fixed and the horse turns between them; a coach has a pole on a pivot
        let pivot = s.axle[0] / 32.0;
        let yaw = wrap(self.yaw + self.m.steer * if back { 1.0 } else { 0.55 });
        let f = heading(self.yaw);
        let at = Vec2::new(self.pos.x, self.pos.z) - f * pivot;
        let d = heading(yaw);
        let ahead = if back { 1.95 } else { 0.0 };
        let side = if s.team > 1 { (i as f32 - 0.5) * 0.86 } else { 0.0 };
        let p = at + d * ahead + road::right(d) * side;
        let y = if self.m.feel[0] > 0.0 { (self.m.feel[0] + self.m.feel[1]) * 0.5 } else { self.pos.y };
        (Vec3::new(p.x, y, p.y), yaw)
    }
}

/// Room for whoever gets out: beside the door if there is any, or anywhere near. Never in a wall,
/// never on the other side of one.
pub(in crate::life) fn way_out(space: &mut space::Space, store: &Arc<Store>, v: &Vehicle, seat: usize) -> Option<Vec3> {
    let s = v.seat(seat);
    let q = v.sits(seat).0;
    let half = v.spec().half();
    let f = heading(v.yaw);
    let r = road::right(f);
    let side = if s.at[0] < -1.0 { -1.0 } else if s.at[0] > 1.0 { 1.0 } else if keeps_left(v.culture) { 1.0 } else { -1.0 };
    let base = Vec2::new(q.x, q.z);
    let mid = Vec2::new(v.pos.x, v.pos.z);
    let mut spots = vec![];
    for k in [side, -side] {
        // level with the seat, a little back, a little forward
        for along in [0.0, 0.5, -0.5, 1.0, -1.0] {
            let a = (base - mid).dot(f) + along;
            spots.push(mid + f * a + r * k * (half.x + 0.55));
        }
    }
    for k in [-1.0f32, 1.0] {
        spots.push(mid + f * k * (half.z + 0.6));
    }
    let mut rd = Reader::new(store);
    let from = Vec3::new(q.x, q.y + 0.9, q.z);
    for p in spots {
        let (y, _) = space::footing(&mut rd, p.x, v.pos.y + 0.5, p.y);
        let at = Vec3::new(p.x, y, p.y);
        if (y - v.pos.y).abs() > 1.3 || space::parted(&mut rd, from, at + Vec3::Y * 0.9) {
            continue;
        }
        // stood up straight, does a body fit there?
        let mut sol = space::Solid::default();
        let spans = space.spans(store, (at.x.floor() as i32) >> 5, (at.z.floor() as i32) >> 5);
        sol.gather(&mut rd, spans.as_ref(), at - Vec3::new(0.5, 0.2, 0.5), at + Vec3::new(0.5, 2.0, 0.5));
        let clear = !sol.b.iter().any(|b| at.x + 0.24 > b[0] && at.x - 0.24 < b[3] && at.z + 0.24 > b[2] && at.z - 0.24 < b[5] && at.y + 1.7 > b[1] && at.y + 0.3 < b[4]);
        if clear {
            return Some(at);
        }
    }
    space.beside(store, v.pos, 5, |p| (p - v.pos).length()).filter(|p| { let mut r = Reader::new(store); !space::parted(&mut r, from, *p + Vec3::Y * 0.9) }).or_else(|| space.beside(store, v.pos, 8, |p| (p - v.pos).length()))
}

/// Can it pull?
pub fn is_team(k: u8) -> bool {
    k == HORSE || k == COW
}

/// Which way somebody faces to get in.
pub fn toward(v: &Vehicle, at: Vec3) -> f32 {
    yaw_of(v.pos - at)
}
