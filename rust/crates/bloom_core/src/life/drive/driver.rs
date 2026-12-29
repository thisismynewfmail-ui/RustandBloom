//! People on the box, between the shafts and on the pedals.
//!
//! They keep to their side, slow for corners, go round what stands and stop for what walks, and draw
//! up at a kerb near the door. When it cannot be done they pull up where they are, get down and go on
//! foot. All of it goes through the same hands and feet as the player's.

use super::roll::way_out;
use super::*;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::civ::town::{LOT, PLAZA_T, ROAD, WALL_T};
use crate::life::beast::is_beast;
use crate::life::live::{wrap, yaw_of, Bound, Live, Pace, React, Step};
use crate::life::person::{Id, PLAYER};
use crate::life::stage::{Event, Stage};
use crate::world::block::passable;
use crate::world::chunk::Reader;
use glam::Vec2;

/// Not more than so many go about where the player can see them.
const ABOUT: usize = 10;

/// How often somebody goes to and fro in one place before they get down and walk.
const PATIENCE: u8 = 7;

/// Somebody is driving it somewhere.
#[derive(Clone, Debug, Default)]
pub struct Auto {
    pub who: Id,
    /// corners, and the pace for the stretch before each
    pub line: Vec<(Vec2, f32)>,
    pub i: usize,
    /// where it is to be left, and facing which way
    pub end: (Vec3, f32),
    /// out of the way, everybody
    pub haste: bool,
    /// what they are waiting for
    pub why: &'static str,
    /// how far to the right of the line they keep just now, and mean to
    pub shift: f32,
    pub aim: f32,
    look_t: f32,
    /// what is ahead allows no more than this
    pub limit: f32,
    stuck: f32,
    back: f32,
    tries: u8,
    pub done: bool,
}

impl Auto {
    pub fn new(who: Id, line: Vec<(Vec2, f32)>, end: (Vec3, f32), haste: bool) -> Auto {
        Auto { who, line, end, haste, limit: 30.0, ..Default::default() }
    }
    /// The line from a place on it onwards: metres ahead, a point and which way it goes there.
    fn ahead(&self, from: Vec2, step: f32, n: usize) -> Vec<(f32, Vec2, Vec2)> {
        let mut out = Vec::with_capacity(n);
        let mut i = self.i;
        // back onto the line, not straight for the next corner from wherever one has strayed to
        let mut a = match (self.i.checked_sub(1).and_then(|k| self.line.get(k)), self.line.get(self.i)) {
            (Some((p, _)), Some((q, _))) => {
                let d = *q - *p;
                *p + d * ((from - *p).dot(d) / d.length_squared().max(0.01)).clamp(0.0, 1.0)
            }
            _ => from,
        };
        let mut at = 0.0;
        let mut next = step;
        while out.len() < n {
            let Some((b, _)) = self.line.get(i) else { break };
            let d = (*b - a).length();
            let dir = (*b - a).normalize_or(heading(self.end.1));
            while next <= at + d && out.len() < n {
                out.push((next, a + dir * (next - at), dir));
                next += step;
            }
            at += d;
            a = *b;
            i += 1;
        }
        // and a little past the end of it, so as to draw up straight
        let dir = heading(self.end.1);
        let last = Vec2::new(self.end.0.x, self.end.0.z);
        while out.len() < n && out.last().is_none_or(|o| o.0 < at + 3.5) {
            out.push((next, last + dir * (next - at), dir));
            next += step;
        }
        out
    }
    /// Metres still to go.
    pub fn left(&self, from: Vec2) -> f32 {
        let mut a = from;
        self.line.iter().skip(self.i).map(|(b, _)| { let d = (*b - a).length(); a = *b; d }).sum()
    }
}

impl Stage {
    /// How many are driving themselves about just now.
    fn moving(&self) -> usize {
        self.soc.fleet.near.iter().filter(|id| self.soc.fleet.get(**id).is_some_and(|v| v.auto.is_some())).count()
    }

    /// What the driver does this instant.
    pub(super) fn drives(&mut self, v: &mut Vehicle, dt: f32) -> Want {
        let hold = Want { go: 0.0, turn: 0.0, hold: true };
        let Some(mut a) = v.auto.take() else { return hold };
        let spec = v.spec();
        let p = Vec2::new(v.pos.x, v.pos.z);
        let f = heading(v.yaw);
        let along = Vec2::new(v.m.vel.x, v.m.vel.z).dot(f);
        // ---- how far along they are
        while let Some((c, _)) = a.line.get(a.i) {
            let from = if a.i == 0 { p } else { a.line[a.i - 1].0 };
            let d = (*c - from).normalize_or_zero();
            let last = a.i + 1 >= a.line.len();
            let near = (*c - p).length() < if last { 0.0 } else { 1.6 + along.max(0.0) * 0.22 };
            if !last && (near || a.i > 0 && (p - *c).dot(d) > 0.0 && (p - *c).length() < 9.0) {
                a.i += 1;
                // (whatever was in the way is behind one now)
                a.tries = a.tries.saturating_sub(1);
            } else {
                break;
            }
        }
        let end = Vec2::new(a.end.0.x, a.end.0.z);
        let left = a.left(p);
        let last = a.i + 1 >= a.line.len();
        let past = last && (p - end).dot(heading(a.end.1)) > -0.12 && (p - end).length() < 4.0;
        if past && along >= 0.6 && !a.done {
            // over the mark: stop there, and do not go round and round it
            a.why = "";
            v.auto = Some(a);
            return Want { go: -0.7, turn: 0.0, hold: false };
        }
        if (past || last && left < 0.4) && along < 0.6 || a.done {
            if !a.done {
                (a.done, a.why) = (true, "there");
            }
            v.auto = Some(a);
            return hold;
        }
        // ---- eyes
        a.look_t -= dt;
        if a.look_t <= 0.0 {
            a.look_t = 0.15;
            self.look_out(v, &mut a, p, along);
        }
        a.shift += (a.aim - a.shift).clamp(-1.7 * dt, 1.7 * dt);
        // ---- pace: the street, the corners, what is ahead, the end
        let hurry = if a.haste { 1.55 } else { 1.0 };
        let top = if spec.power == Power::Beast { self.team_pace(v) } else { v.flat_out() * 0.9 };
        let pace = a.line.get(a.i).map_or(2.0, |l| l.1) * hurry;
        let mut go = pace.min(top).min(a.limit);
        let mut from = p;
        let mut dir = f;
        let mut sum = 0.0;
        for (k, (c, _)) in a.line.iter().enumerate().skip(a.i) {
            let d = *c - from;
            sum += d.length();
            let next = d.normalize_or(dir);
            if k > a.i {
                let bend = dir.dot(next).clamp(-1.0, 1.0).acos();
                if bend > 0.25 {
                    let slow = (11.0 / bend.max(0.3)).sqrt().clamp(2.4, 8.0) * if a.haste { 1.25 } else { 1.0 };
                    let to = (sum - d.length()).max(0.0);
                    go = go.min((slow * slow + 2.0 * 2.2 * to).sqrt());
                }
            }
            (from, dir) = (*c, next);
            if sum > 40.0 {
                break;
            }
        }
        go = go.min((2.0 * 1.7 * (left - 0.12).max(0.0)).sqrt().max(if left > 0.3 { 0.8 } else { 0.0 }));
        // ---- where to point it
        let look = (1.9 + 0.50 * along.max(0.0)).clamp(2.2, 9.0).max(spec.base() * 0.95);
        let pts = a.ahead(p, 0.5, (look / 0.5) as usize + 2);
        let t = pts.iter().rev().find(|q| q.0 <= look + 0.01).or(pts.first()).copied().unwrap_or((look, end, f));
        let aim = t.1 + road::right(t.2) * a.shift;
        let rear = p - f * (spec.axle[1] / 32.0);
        let to = aim - rear;
        let off = wrap(yaw_of(Vec3::new(to.x, 0.0, to.y)) - v.yaw);
        let need = (2.0 * spec.base() * off.sin() / to.length().max(0.8)).atan();
        let mut turn = (need / v.m.reach(spec)).clamp(-1.0, 1.0);
        // facing quite the other way: round, in as many goes as it takes, and not over the kerb
        if off.abs() > 0.8 {
            go = go.min(if spec.team > 0 { 1.1 } else if off.abs() > 1.3 { 2.2 } else { 3.2 });
            let town = self.soc.land.town_at(p.x as i32, p.y as i32).cloned();
            let road = |q: Vec2| town.as_ref().is_none_or(|t| matches!(t.tile_at(q.x.floor() as i32, q.y.floor() as i32), ROAD | PLAZA_T));
            let long = spec.half().z;
            // (a team is led round nearly on the spot, and needs no backing)
            if road(p) && !spec.leans() && spec.team == 0 {
                if a.back <= 0.0 && a.tries <= PATIENCE && off.abs() > 1.0 && !road(p + f * (long + 0.5)) && along < 1.4 {
                    (a.stuck, a.back) = (0.0, 2.4);
                    a.tries += 1;
                } else if a.back > 0.0 && !road(p - f * (long + 0.5)) {
                    a.back = 0.0;
                }
            }
        }
        if off.abs() > 1.75 {
            turn = off.signum();
        }
        // ---- stuck?
        if a.back > 0.0 && self.near(Vec3::new(p.x - f.x * (spec.half().z + 1.4), v.pos.y, p.y - f.y * (spec.half().z + 1.4)), 1.7).any(|s| !s.kept && !v.crew.contains(&s.id)) {
            // somebody is standing behind it
            a.back = 0.0;
        }
        if a.back > 0.0 {
            a.back -= dt;
            a.why = "backing out";
            // (no further back either: something is behind it)
            a.stuck = if along > -0.08 { a.stuck + dt } else { 0.0 };
            if a.stuck > 1.2 {
                (a.stuck, a.back) = (0.0, 0.0);
            }
            let w = Want { go: -0.7, turn: -turn, hold: false };
            v.auto = Some(a);
            return w;
        }
        if go > 0.5 && along.abs() < 0.22 && v.m.spin.abs() < 0.12 {
            a.stuck += dt;
            if a.stuck > 1.6 {
                (a.stuck, a.back) = (0.0, 1.1 + 0.25 * a.tries as f32);
                a.tries += 1;
            }
        } else if along > 1.2 {
            a.stuck = 0.0;
        }
        if go <= 0.5 && along < 0.3 && left > 2.0 {
            // waiting for somebody: one rings, or calls out, and in the end one looks for a way round
            a.stuck += dt * 0.34;
            if a.stuck > 0.9 && v.bell <= 0.0 && spec.power == Power::Legs && (self.time * 0.5) as u32 % 4 == v.id / 2 % 4 {
                self.ring(v);
            }
            let patience = if a.why == "the way is blocked" { 0.35 } else { 3.2 };
            if a.stuck > patience {
                (a.stuck, a.back) = (0.0, 1.5);
                a.tries += 1;
            }
        }
        if a.tries > PATIENCE {
            // it is quicker on foot
            a.done = true;
            a.why = "gave it up";
        }
        let err = go - along;
        let push = if err > 0.0 { (err * 0.55 + 0.08).min(1.0) } else if err < -0.35 { (err * 0.42).max(-1.0) } else { 0.0 };
        if !a.done && (a.why == "backing out" || go > 1.0) {
            a.why = "";
        }
        v.auto = Some(a);
        // (at a standstill with nowhere to go it is held there)
        if go < 0.12 && along < 0.3 { hold } else { Want { go: push, turn, hold: false } }
    }

    fn team_pace(&self, v: &Vehicle) -> f32 {
        v.team.iter().filter_map(|b| self.beast(*b)).map(|b| if b.kind == crate::life::beast::HORSE { 1.0 } else { 0.5 }).fold(0.3, f32::max) * v.spec().top[0] * 0.8
    }

    /// The bell, on whatever has one.
    pub(in crate::life) fn ring(&mut self, v: &mut Vehicle) {
        v.bell = 0.7;
        if v.spec().power != Power::Legs || self.she_calls_out(v) {
            return;
        }
        let at = v.pos + Vec3::Y * 0.8;
        self.events.push(Event::Sound { name: "bikebell", at, loud: 1.0 });
        self.noises.push(crate::life::stage::Noise { at, loud: 16.0, by: v.crew[0], dire: false, plea: crate::life::stage::Plea::None });
    }

    /// What is on the road between here and as far as it takes to stop.
    fn look_out(&mut self, v: &Vehicle, a: &mut Auto, p: Vec2, along: f32) {
        let spec = v.spec();
        let half = spec.half();
        let (w, l) = (spec.hull[0][3] / 32.0, if v.team.is_empty() { half.z } else { spec.fore() });
        let speed = along.max(0.0);
        let reach = 5.0 + l + speed * 1.2 + speed * speed / (spec.stop * 1.1);
        let pts = a.ahead(p, 1.0, reach.ceil() as usize);
        a.limit = 30.0;
        // things that stand
        let near: Vec<Other> = self.soc.fleet.near.iter().filter(|o| **o != v.id).filter_map(|o| self.soc.fleet.get(*o)).filter(|o| o.placed && (o.pos - v.pos).length() < reach + 7.0 && (o.pos.y - v.pos.y).abs() < 3.0).map(|o| o.other()).collect();
        let town = self.soc.land.town_at(v.pos.x as i32, v.pos.z as i32).cloned();
        let tile = |q: Vec2| town.as_ref().map_or(ROAD, |t| t.tile_at(q.x.floor() as i32, q.y.floor() as i32));
        let gap = |q: Vec2, o: &Other| {
            let d = q - o.mid;
            let (x, z) = (d.dot(road::right(o.fwd)).abs() - o.half.x, d.dot(o.fwd).abs() - o.half.y);
            Vec2::new(x.max(0.0), z.max(0.0)).length() + x.max(z).min(0.0)
        };
        let still = |o: &Other| o.vel.length_squared() < 0.6;
        // lamp posts, benches, whatever somebody has put down or built
        let store = self.store.clone();
        let (y, tall) = (v.pos.y, spec.hull.iter().map(|h| h[4]).fold(0.0, f32::max) / 32.0);
        let mut posts: Vec<[f32; 4]> = vec![];
        let (lo, hi) = pts.iter().fold((p, p), |b, q| (b.0.min(q.1), b.1.max(q.1)));
        for cz in ((lo.y - 4.0).floor() as i32) >> 5..=((hi.y + 4.0).floor() as i32) >> 5 {
            for cx in ((lo.x - 4.0).floor() as i32) >> 5..=((hi.x + 4.0).floor() as i32) >> 5 {
                let Some(s) = self.space.spans(&store, cx, cz) else { continue };
                posts.extend(s.furn.iter().map(|f| f.0).filter(|b| b[3] > lo.x - 4.0 && b[0] < hi.x + 4.0 && b[5] > lo.y - 4.0 && b[2] < hi.y + 4.0 && b[4] > y + CLIMB && b[1] < y + tall + 0.6).map(|b| [b[0], b[2], b[3], b[5]]));
            }
        }
        let mut r = Reader::new(&store);
        let land = self.soc.land.clone();
        let mut clear = |s: f32| -> f32 {
            for (d, c, dir) in &pts {
                let q = *c + road::right(*dir) * s;
                if *d > l * 0.4 && near.iter().filter(|o| still(o)).any(|o| gap(q, o) < w + 0.28) {
                    return *d;
                }
                if posts.iter().any(|b| (q.x - q.x.clamp(b[0], b[2])).hypot(q.y - q.y.clamp(b[1], b[3])) < w + 0.16) {
                    return *d;
                }
                // the whole height of it: a coach does not go under everything a handcart does
                let foot = land.level(q.x, q.y).clamp(y - 3.0, y + 3.0);
                let (up, top) = ((foot + 0.75).floor() as i32, (foot + tall - 0.1).floor() as i32);
                if [-w, 0.0, w].iter().any(|k| { let e = q + road::right(*dir) * *k; (up..=top.max(up)).any(|h| { let s = r.get(e.x.floor() as i32, h, e.y.floor() as i32); !passable(s) && (h == up || !leafy(s)) }) }) {
                    return *d;
                }
                // off the street is no way round
                if s != 0.0 {
                    let on = tile(*c);
                    if [-w, w].iter().any(|k| { let t = tile(q + road::right(*dir) * *k); t == LOT || t == WALL_T || matches!(on, ROAD | PLAZA_T) && !matches!(t, ROAD | PLAZA_T) }) {
                        return *d;
                    }
                }
            }
            f32::MAX
        };
        let mut best = (f32::MIN, 0.0, f32::MAX);
        for k in 0..13 {
            let s = (k as f32 * 0.5).copysign(if k % 2 == 0 { 1.0 } else { -1.0 }) * if k % 2 == 0 { 0.5 } else { 0.5 };
            let s = if k == 0 { 0.0 } else { s + if k % 2 == 0 { 0.0 } else { -0.25 } };
            for s in [s, -s] {
                let far = clear(s);
                let score = far.min(reach) - s.abs() * 1.3 - (s - a.shift).abs() * 0.5;
                if score > best.0 {
                    best = (score, s, far);
                }
            }
        }
        a.aim = best.1;
        // still beside the line one means to take, with something standing just ahead: gently
        if let Some((_, c, dir)) = pts.first() {
            let beside = (p - *c).dot(road::right(*dir)) - best.1;
            let nose = p + heading(v.yaw) * (l + 1.4);
            if beside.abs() > 0.7 && near.iter().filter(|o| still(o)).any(|o| gap(nose, o) < w) {
                a.limit = a.limit.min(1.5);
            }
        }
        if best.2 < reach {
            let room = (best.2 - l - 0.9).max(0.0);
            a.limit = a.limit.min((2.0 * 2.4 * room).sqrt());
            if room < 0.5 {
                a.why = "the way is blocked";
            }
        }
        // ---- things that move
        for o in near.iter().filter(|o| !still(o)) {
            let v2 = o.vel.length();
            let to = o.vel / v2;
            for (d, c, dir) in &pts {
                let q = *c + road::right(*dir) * a.shift;
                // where it will be by the time one is there
                let t = (*d / speed.max(2.0)).min(3.0);
                let then = Other { mid: o.mid + o.vel * t * 0.8, ..*o };
                let same = dir.dot(to);
                if gap(q, o) < w + 0.35 && same > 0.4 {
                    // behind it: keep the length of a breath
                    a.limit = a.limit.min((v2 * same + (*d - l - o.half.y * 0.2 - 2.4) * 0.55).max(0.0));
                    a.why = "somebody ahead";
                    break;
                }
                if same < 0.4 && gap(q, &then) < w + 0.4 {
                    let room = (*d - l - 1.6).max(0.0);
                    // coming the other way, or across: the one with the lower number goes first
                    if same < -0.6 {
                        a.aim += 0.8;
                        a.limit = a.limit.min(if v.id < o.id { 4.5 } else { (2.0 * 2.0 * room).sqrt().min(3.0) });
                    } else if v.id > o.id || a.limit < 1.0 {
                        a.limit = a.limit.min((2.0 * 2.6 * room).sqrt());
                    }
                    a.why = "giving way";
                    break;
                }
            }
        }
        // ---- whoever is up there with the lamp says that somebody is to cross
        if !a.haste {
            if let Some(d) = self.held_up(pts.iter().map(|(d, c, _)| (*d, Vec3::new(c.x, v.pos.y, c.y)))) {
                a.limit = a.limit.min((2.0 * 3.0 * (d - l - 0.6).max(0.0)).sqrt());
                a.why = "told to wait";
            }
        }
        // ---- people, and what walks on four legs
        for s in self.near(v.pos, reach + 4.0) {
            if s.kept || v.crew.contains(&s.id) || v.team.contains(&s.id) || (s.pos.y - v.pos.y).abs() > 1.8 || self.get(s.id).is_some_and(|b| b.ride.is_some()) || s.id == PLAYER && self.ridden().is_some() {
                continue;
            }
            let at = Vec2::new(s.pos.x, s.pos.z);
            let vel = Vec2::new(s.vel.x, s.vel.z);
            for (d, c, dir) in &pts {
                let r = road::right(*dir);
                let x = (at - *c - r * a.shift).dot(r);
                if (at - *c).dot(*dir).abs() > 0.8 {
                    continue;
                }
                let room = (*d - l - 1.1).max(0.0);
                // (whoever stands beside it is not in front of it)
                let wide = if *d < l + 0.2 { w + s.wide * 0.4 } else { w + s.wide + 0.30 };
                let coming = x.abs() < wide + 1.3 && vel.dot(r) * x < -0.3;
                if s.head && s.tall < 0.6 {
                    // (whatever that is, it is small. One slows down, and does not look too closely)
                    if x.abs() < wide {
                        a.limit = a.limit.min(if a.haste { 9.0 } else { 3.6f32.max((2.0 * 2.0 * room).sqrt()) });
                        a.why = "something in the road";
                    }
                } else if x.abs() < wide {
                    a.limit = a.limit.min(if a.haste && !s.down { (2.0 * 4.0 * room).sqrt().max(2.2) } else { (2.0 * 3.2 * room).sqrt() });
                    if room < 1.0 {
                        a.why = if is_beast(s.id) { "a beast in the road" } else { "somebody in the road" };
                    }
                } else if coming {
                    a.limit = a.limit.min((2.0 * 3.0 * room).sqrt().max(1.4));
                }
                break;
            }
        }
    }

    // ------------------------------------------------------------- getting there

    /// Where one stands to get in on a given side.
    pub(in crate::life) fn door_of(&self, v: &Vehicle, seat: usize) -> Vec3 {
        let s = v.seat(seat);
        let f = heading(v.yaw);
        let r = road::right(f);
        let k = if s.at[0].abs() < 1.0 { if keeps_left(v.culture) { 1.0 } else { -1.0 } } else { s.at[0].signum() };
        let half = v.spec().half();
        let p = Vec2::new(v.pos.x, v.pos.z) - f * (s.at[2] / 32.0) + r * k * (half.x + 0.42);
        Vec3::new(p.x, v.pos.y, p.y)
    }

    /// An errand far enough off, and something to ride in: the plan begins with walking up to it.
    pub(in crate::life) fn by_cart(&mut self, a: &mut Live) {
        let now = self.soc.clock.t;
        let Some(t) = self.soc.fleet.trips.get(&a.id).cloned() else { return };
        let Some(e) = self.soc.errands[a.id as usize].as_ref() else { return };
        if e.set_out != t.set_out || now >= t.due && t.gone {
            return;
        }
        let haste = e.haste;
        let ok = self.soc.fleet.get(t.id).is_some_and(|v| v.placed && (v.crew == [0; 6] || v.crew[0] == a.id) && v.thief == 0 && v.roadworthy()) && self.moving() < ABOUT && a.bound == Bound::Free;
        if !ok {
            if !t.gone {
                self.soc.call_off(a.id);
                // on foot it takes longer
                let left = self.soc.walk(a.pos.into(), t.feet[1]);
                if let Some(e) = &mut self.soc.errands[a.id as usize] {
                    let len = (e.until - e.arrive).max(5.0);
                    (e.arrive, e.until) = (now + left, now + left + len);
                }
            }
            return;
        }
        let v = self.soc.fleet.get(t.id).expect("just looked");
        if v.crew[0] == a.id {
            a.plan.push_front(Step::Drive(t.id));
            return;
        }
        let to = self.door_of(v, 0);
        a.plan.push_front(Step::Drive(t.id));
        a.plan.push_front(Step::Board(t.id));
        a.plan.push_front(Step::Go { to, ok: 0.75, pace: if haste { Pace::Run } else { Pace::Walk } });
    }

    /// Nothing came of riding: on foot, then.
    pub(in crate::life) fn on_foot(&mut self, a: &mut Live) {
        a.plan.retain(|s| !matches!(s, Step::Board(_) | Step::Drive(_)));
        self.soc.fleet.trips.remove(&a.id);
        a.halt();
        a.t = 0.0;
    }

    /// Standing at the door of it. True when they are in.
    pub(in crate::life) fn board(&mut self, a: &mut Live, id: Vid) -> bool {
        let Some(v) = self.soc.fleet.get(id) else { self.on_foot(a); return false };
        let far = v.outside(a.pos).0;
        if !v.placed || v.crew[0] != 0 || far > 2.4 || v.down {
            self.on_foot(a);
            return false;
        }
        let mid = v.pos;
        a.tgt = Some(mid + Vec3::Y * 0.9);
        let to = yaw_of(mid - a.pos);
        self.turn(a, to, 0.05);
        if a.t < 0.06 {
            a.act = Act::PickUp;
        }
        if a.t < 0.3 {
            return false;
        }
        a.act = Act::None;
        a.tgt = None;
        self.take_seat(a.id, id, 0);
        a.ride = Some((id, 0));
        a.anchored = true;
        a.stance = Stance::Sit;
        a.vel = Vec3::ZERO;
        true
    }

    /// Put somebody in a seat. (Where they are drawn follows from that.)
    pub(in crate::life) fn take_seat(&mut self, who: Id, id: Vid, seat: usize) {
        self.stir(id);
        let Some(v) = self.soc.fleet.get_mut(id) else { return };
        v.crew[seat] = who;
        v.ajar = [0.0; 3];
        v.down = false;
        (v.news, v.touched) = (true, true);
        if who == PLAYER {
            self.soc.fleet.mine = Some(id);
        } else if let Some(a) = self.get_mut(who) {
            a.ride = Some((id, seat as u8));
            a.anchored = true;
            a.halt();
        }
    }

    /// Out of it, onto a free bit of ground beside it. Says where; nothing if there is nowhere.
    pub(in crate::life) fn leave_seat(&mut self, who: Id) -> Option<Vec3> {
        let (id, seat) = if who == PLAYER { self.ridden()? } else { let a = self.get(who)?; let r = a.ride?; (r.0, r.1 as usize) };
        let v = self.soc.fleet.get(id)?.clone();
        let store = self.store.clone();
        let at = way_out(&mut self.space, &store, &v, seat)?;
        let door = v.door(seat);
        if let Some(v) = self.soc.fleet.get_mut(id) {
            v.crew[seat] = 0;
            if seat == 0 {
                v.auto = None;
                if v.crew == [0; 6] {
                    v.lit = false;
                }
            }
            v.news = true;
        }
        if who == PLAYER {
            self.soc.fleet.mine = None;
        }
        if door.is_some() {
            self.events.push(Event::Sound { name: "door_shut", at: v.pos + Vec3::Y, loud: 0.5 });
        }
        Some(at)
    }

    /// Everything somebody does who sits in something.
    pub(in crate::life) fn riding(&mut self, a: &mut Live, dt: f32) {
        let Some((id, seat)) = a.ride else { return };
        let there = self.soc.fleet.get(id).is_some_and(|v| v.crew[seat as usize] == a.id);
        if !there {
            a.ride = None;
            self.dismount(a);
            return;
        }
        // whoever has been hurt, seized or frightened out of their wits does not go on driving
        let out = matches!(a.react, React::Down { .. }) || a.bound != Bound::Free;
        if out {
            if let Some(v) = self.soc.fleet.get_mut(id).filter(|_| seat == 0) {
                v.auto = None;
            }
            if let React::Down { t } = a.react {
                a.react = if t - dt <= 0.0 && self.soc.p(a.id).body.conscious() { React::None } else { React::Down { t: (t - dt).max(0.0) } };
            }
            return;
        }
        let with = match a.react { React::Follow { who } => Some(who), _ => None };
        if let Some(who) = with {
            // they came along with somebody, and get out when that one does
            let gone = if who == PLAYER { self.ridden().is_none_or(|r| r.0 != id) } else { self.get(who).is_none_or(|b| b.ride.is_none_or(|r| r.0 != id)) };
            if gone && self.soc.fleet.get(id).is_some_and(|v| v.m.speed() < 1.5) {
                self.alight(a);
            }
            return;
        }
        a.react = React::None;
        if a.chat.is_some() {
            a.chat = None;
        }
        a.t += dt;
        match a.plan.front().cloned() {
            Some(Step::Drive(v)) if v == id && seat == 0 => self.under_way(a, id),
            _ => {
                // nowhere to be driven to any more
                if self.soc.fleet.get(id).is_some_and(|v| v.m.speed() < 1.0) {
                    self.alight(a);
                }
            }
        }
    }

    fn under_way(&mut self, a: &mut Live, id: Vid) {
        let Some(v) = self.soc.fleet.get(id) else { return };
        match &v.auto {
            None => {
                let (to, haste) = self.soc.errands[a.id as usize].as_ref().map_or(([0.0; 3], false), |e| (e.to, e.haste));
                let Some((line, end)) = self.soc.way(id, to) else {
                    a.plan.pop_front();
                    self.alight(a);
                    self.on_foot(a);
                    return;
                };
                let night = self.soc.clock.is_night();
                if let Some(v) = self.soc.fleet.get_mut(id) {
                    v.auto = Some(Box::new(Auto::new(a.id, line, end, haste)));
                    v.lit = night;
                }
            }
            Some(q) if q.done && v.m.speed() < 0.4 => {
                a.plan.pop_front();
                a.t = 0.0;
                let gave = q.why == "gave it up";
                self.alight(a);
                self.soc.fleet.trips.remove(&a.id);
                if gave {
                    a.feel("anger", 0.4);
                }
            }
            _ => {}
        }
    }

    /// One of the live gets out.
    pub(in crate::life) fn alight(&mut self, a: &mut Live) {
        // (they are out of the list while they are being thought about)
        let Some((id, seat)) = a.ride else { return };
        let Some(v) = self.soc.fleet.get(id).cloned() else { a.ride = None; return };
        let store = self.store.clone();
        let Some(at) = way_out(&mut self.space, &store, &v, seat as usize) else { return };
        let door = v.door(seat as usize);
        if let Some(v) = self.soc.fleet.get_mut(id) {
            v.crew[seat as usize] = 0;
            if seat == 0 {
                (v.auto, v.lit) = (None, false);
            }
            if let Some(d) = door {
                v.open[d] = 1.0;
                v.ajar[d] = 0.0;
            }
            v.news = true;
        }
        if door.is_some() {
            self.events.push(Event::Sound { name: "door_shut", at: v.pos + Vec3::Y, loud: 0.5 });
        }
        a.ride = None;
        a.anchored = false;
        a.seat = 0.0;
        a.stance = Stance::Stand;
        a.pos = at;
        a.vel = Vec3::ZERO;
        a.yaw = yaw_of(at - v.pos);
        a.halt();
    }

    // ------------------------------------------------------------- into sight and out of it

    /// Somebody on the road in the diary comes into view, driving. False if there is no good
    /// place to begin; they will be asked again further on.
    pub(in crate::life) fn drive_in(&mut self, id: Id) -> Option<bool> {
        let now = self.soc.clock.t;
        let t = self.soc.fleet.trips.get(&id).cloned()?;
        let set_out = self.soc.errands[id as usize].as_ref()?.set_out;
        if !t.gone || now >= t.due || set_out != t.set_out {
            return None;
        }
        let (c, look) = (self.you.pos, self.you.look);
        // never out of thin air in front of the player
        let seen = |p: Vec2| {
            let far = (p.x - c.x).hypot(p.y - c.z);
            far < 24.0 || far < 62.0 && Vec3::new(p.x - c.x, 0.0, p.y - c.z).normalize_or_zero().dot(look) > 0.1
        };
        if self.moving() >= ABOUT {
            return Some(false);
        }
        let run = t.run(now);
        let mut tries = vec![run];
        if t.due - now < 0.7 && seen(t.after(run).0) {
            // (they are all but there, and that is just where somebody waits for them, who would wait for ever: so they come up the last of the
            // road once more, from where one does not see them begin)
            tries = (1..60).map(|k| run - k as f32 * 7.0).take_while(|r| *r > 0.0).filter(|r| { let p = t.after(*r).0; !seen(p) && (p.x - c.x).hypot(p.y - c.z) < 100.0 }).take(8).collect();
        }
        let make = self.soc.fleet.get(t.id)?.make;
        let store = self.store.clone();
        let mut from = None;
        for run in tries {
            let (p, d) = t.after(run);
            if seen(p) || self.soc.fleet.near.iter().filter_map(|o| self.soc.fleet.get(*o)).any(|o| o.id != t.id && (Vec2::new(o.pos.x, o.pos.z) - p).length() < 6.5) {
                continue;
            }
            let at = Place { pos: Vec3::new(p.x, self.soc.land.level(p.x, p.y), p.y), yaw: yaw_of(Vec3::new(d.x, 0.0, d.y)) };
            let mut lie = std::mem::take(&mut self.lie);
            let space = &mut self.space;
            let ok = fits(&store, &mut |x, z| space.spans(&store, x, z), make, &at, &mut lie);
            self.lie = lie;
            if let Some(y) = ok {
                from = Some((at, y, d, run));
                break;
            }
        }
        let Some((at, y, d, gone)) = from else { return Some(false) };
        let line = match &t.line {
            Some(l) => l.to_vec(),
            None => {
                if let Some(v) = self.soc.fleet.get_mut(t.id) {
                    (v.pos, v.yaw) = (at.pos, at.yaw);
                }
                self.soc.way(t.id, t.feet[1])?.0
            }
        };
        // the first corner still ahead
        let mut i = 0;
        let (mut run, mut a) = (0.0, Vec2::new(t.from.0.x, t.from.0.z));
        for (k, (b, _)) in line.iter().enumerate() {
            run += (*b - a).length();
            a = *b;
            i = k;
            if run > gone + 1.0 {
                break;
            }
        }
        let haste = self.soc.errands[id as usize].as_ref().is_some_and(|e| e.haste);
        let night = self.soc.clock.is_night();
        let v = self.soc.fleet.get_mut(t.id)?;
        (v.pos, v.yaw, v.placed, v.m) = (Vec3::new(at.pos.x, y, at.pos.z), at.yaw, true, Motion::default());
        let mut auto = Auto::new(id, line, t.to, haste);
        auto.i = i;
        v.auto = Some(Box::new(auto));
        v.crew = [0; 6];
        v.crew[0] = id;
        v.m.vel = Vec3::new(d.x, 0.0, d.y) * 5.0f32.min(v.spec().top[0] * 0.6);
        (v.lit, v.touched, v.news) = (night, true, true);
        if !self.soc.fleet.near.contains(&t.id) {
            self.soc.fleet.near.push(t.id);
        }
        Some(true)
    }

    /// The other way: they drive out of sight, and the sums take over.
    pub(in crate::life) fn drive_out(&mut self, a: &mut Live) -> Option<Trip> {
        let (id, seat) = a.ride.take()?;
        let now = self.soc.clock.t;
        let pace = self.soc.pace as f64;
        let v = self.soc.fleet.get_mut(id)?;
        v.crew[seat as usize] = 0;
        let auto = v.auto.take()?;
        if seat != 0 || auto.done {
            return None;
        }
        let p = Vec2::new(v.pos.x, v.pos.z);
        let line: Vec<(Vec2, f32)> = auto.line[auto.i.min(auto.line.len())..].to_vec();
        let far = auto.left(p).max(1.0);
        let make = v.make;
        let (from, to) = ((v.pos, v.yaw), auto.end);
        let e = self.soc.errands[a.id as usize].as_ref()?;
        let secs = far / pace_of(make).max(0.5);
        let walk = ((to.0.x - e.to[0]).hypot(to.0.z - e.to[2]) * 1.25 / 1.4) as f64;
        let due = now + secs as f64 * pace;
        Some(Trip { id, from, to, out: now, due, far, feet: [from.0.into(), e.to], set_out: now, arrive: due + walk * pace, gone: true, line: Some(std::sync::Arc::new(line)) })
    }
}

