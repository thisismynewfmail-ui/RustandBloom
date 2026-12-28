//! What catches the eye that is neither a person nor an animal: a thread of gold in a bank, a way down into the
//! dark, a roof where nobody said there was one.
//!
//! Every few seconds whoever has nothing better to look at lets their eyes go along three or four lines, and either
//! something stops them or nothing does. If it is worth it they stop as well: they point, they say so, those beside
//! them look, and if there is time they go up to it. They remember where it was. Whoever goes out for a living, or carries a
//! handset, tells the town, and then it is a find like any other (`trek`); a baker who saw it can only tell people,
//! and sooner or later tells somebody who goes out for a living.
//!
//! Nobody is told what is there. A line of sight has to end on it, there has to be light on it, and it has to be the land's: the
//! lamp by somebody's door is no find.

use super::live::*;
use super::mind::Goal;
use super::person::{Id, *};
use super::recall::{About, Haunt};
use super::society::{Find, Society};
use super::space;
use super::stage::{Msg, Stage};
use super::talk::Topic;
use super::trek::{vein, Seen as Sight, Sort};
use crate::anim::clip::Act;
use crate::time::HOUR;
use crate::world::block::{f, fast, id, passable, Kind, AIR};
use crate::world::chunk::Reader;
use crate::world::gen::Generator;
use crate::world::map::{mi, MAP};
use glam::{IVec3, Vec3};

/// Lines of sight to one look, and how far they go by day, metres.
const LINES: usize = 4;
const REACH: f32 = 34.0;
/// Smoke, and things that stand against the sky, are seen from further.
const FAR: f32 = 150.0;
/// So much of the way to them is gone over block by block, for whatever stands there. After that it is the hills that count.
const NEAR: f32 = 60.0;

/// What the eyes rest on, for as long as they do.
#[derive(Clone, Debug, PartialEq)]
pub struct Spotted {
    pub sort: Sort,
    pub what: String,
    pub at: Vec3,
    pub until: f32,
}

/// A sight as a memory keeps it: which sort, and which thing.
pub fn code(sort: Sort, item: u16) -> u32 {
    (sort as u32) << 16 | item as u32
}
/// And in words, when all that is left of it is the memory.
pub fn words(code: u32) -> &'static str {
    let item = code as u16;
    if let Some(v) = crate::world::block::BLOCKS.iter().enumerate().find_map(|(b, _)| vein(b as u16).filter(|v| v.3 == item && item != 0)) {
        return v.0;
    }
    match Sort::ALL.get((code >> 16) as usize) {
        Some(Sort::Cave) => "a cave that breathes",
        Some(Sort::Wonder) => "something nobody would believe",
        Some(Sort::Ruin) => "a place with nobody in it",
        Some(Sort::People) => "people we do not know",
        Some(Sort::Machines) => "a place where the ground hums",
        _ => "something worth going back for",
    }
}

fn flat(a: [i32; 3], b: [i32; 3]) -> f32 {
    ((a[0] - b[0]) as f32).hypot((a[2] - b[2]) as f32)
}
/// Are these two the same thing? A vein is where it is; a city is seen from many places.
fn same(sort: Sort, a: [i32; 3], other: Sort, b: [i32; 3]) -> bool {
    sort == other && flat(a, b) < if matches!(sort, Sort::Ore | Sort::Gems) { 12.0 } else if sort == Sort::Cave { 30.0 } else { 90.0 }
}
/// Is it among what a town has been told of?
fn among(finds: &[Find], sort: Sort, at: [i32; 3], place: u16) -> bool {
    finds.iter().any(|f| same(sort, at, f.sort, f.at) || place != 0 && f.place == place)
}
/// Has somebody got this in their head already, whether they stood in front of it or were told?
fn minds(p: &Person, code: u32, at: [i32; 3]) -> bool {
    p.haunts.iter().any(|h| h.what == About::Sight(code) && (h.at[0] - at[0] as f32).hypot(h.at[2] - at[2] as f32) < 30.0)
}

/// How much light there is on a spot, 0..1: its share of the day, or a lamp, if that is more.
fn lit(r: &mut Reader, c: IVec3, sun: f32) -> f32 {
    let l = r.light(c.x, c.y, c.z);
    let lamp = (l >> 8 & 15).max(l >> 4 & 15).max(l & 15);
    ((l >> 12) as f32 * sun).max(lamp as f32) / 15.0
}
/// What is left of the distance one sees by day, by so much light: the measure that goes for people too (`clarity`).
fn sees(light: f32) -> f32 {
    0.22 + 0.78 * light
}

impl Stage {
    /// One look about. Costs a few lines of sight, and only if somebody has the time for it.
    pub(super) fn gaze_over(&mut self, a: &mut Live) {
        if a.spotted.as_ref().is_some_and(|s| s.until < self.time) {
            a.spotted = None;
        }
        if self.looks <= 0 || a.anchored || a.posed || !a.react.is_none() || a.busy_with_you || a.chat.is_some() || a.bound != Bound::Free || a.spotted.is_some() || !a.rng.chance(0.4) {
            return;
        }
        let q = self.soc.p(a.id);
        if q.role == Role::Stock || q.plight.is_some() {
            return;
        }
        let role = q.role;
        // some have an eye for it
        let keen = 0.20 * q.nature().temper.novelty + match role { Role::Miner | Role::Explorer => 0.55, Role::Hunter | Role::Mason | Role::Woodcutter | Role::Wanderer => 0.25, _ => 0.05 };
        self.looks -= 1;
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let (eye, yaw) = (a.eye(), a.yaw + a.head);
        let sun = self.soc.clock.sun_height().clamp(0.03, 1.0);
        let mut best: Option<(f32, Sight, Vec3)> = None;
        let mut take = |s: Sight, c: Vec3| {
            if best.as_ref().is_none_or(|b| s.worth.abs() > b.0) {
                best = Some((s.worth.abs(), s, c));
            }
        };
        for k in 0..LINES {
            // most of what is worth seeing is in a bank or underfoot: a little below the eyes. And the head turns
            let wide = if k % 2 == 0 { 0.7 } else { 1.4 };
            let d = dir_of(yaw + a.rng.range(-wide, wide)) + Vec3::Y * a.rng.range(-0.45, 0.14);
            let Some(h) = space::cast(&mut r, eye, d, REACH, false) else { continue };
            let (hit, last) = (IVec3::new(h.cell.0, h.cell.1, h.cell.2), (eye + d.normalize_or_zero() * (h.dist - 0.3)).floor().as_ivec3());
            // by night one makes out what is close by, or has a lamp on it
            let light = lit(&mut r, last, sun);
            let ore = if h.dist < REACH * sees(light) { lode(&mut r, hit).filter(|(s, _)| !self.soc.built(s.at[0], s.at[2])) } else { None };
            if let Some((s, c)) = ore {
                take(s, c);
            } else if h.dist > 3.0 && h.dist < REACH * sees(light.max(sun)) {
                // (a hole is dark by itself: what shows it is the daylight round about)
                if let Some((s, c)) = self.mouth(&mut r, eye, hit, last) {
                    take(s, c);
                }
            }
        }
        if a.rng.chance(0.4) {
            // and up, to where the hills are
            let ti = self.soc.p(a.id).town as usize;
            for s in self.soc.landmarks(ti, a.pos.x as i32, a.pos.z as i32, FAR * sees(sun)) {
                let y = if s.at[1] > 0 { s.at[1] as f32 + 7.0 } else { self.soc.land.map.ground(s.at[0] as f32, s.at[2] as f32).0 + 9.0 };
                let c = Vec3::new(s.at[0] as f32, y, s.at[2] as f32);
                let to = c - eye;
                let ahead = Vec3::new(to.x, 0.0, to.z).normalize_or_zero().dot(dir_of(yaw)) > 0.55;
                // (what is close about one hides it, or a hill further off, or nothing does)
                if ahead && space::cast(&mut r, eye, to, to.length().min(NEAR), false).is_none_or(|h| h.dist > to.length() - 14.0) && !self.soc.behind_a_hill(eye, c, &s) {
                    take(s, c);
                }
            }
        }
        let Some((_, s, c)) = best else { return };
        // ---- is it anything to them?
        let mine = minds(self.soc.p(a.id), code(s.sort, s.item), s.at);
        let old = self.soc.town_knows(self.soc.p(a.id).town as usize, &s);
        let pull = s.worth.abs() * 0.8 + keen - if old { 0.45 } else { 0.0 } - (c - eye).length() * 0.004;
        if mine || pull < 0.60 {
            // it has the eyes for a moment, and that is all
            if !mine && pull > 0.35 {
                a.focus = Focus { at: c, who: 0, pull: 0.6, until: self.time + 1.2 };
            }
            return;
        }
        self.struck_by(a, s, c);
    }

    /// Stopped in their tracks.
    fn struck_by(&mut self, a: &mut Live, s: Sight, c: Vec3) {
        let now = self.soc.clock.t;
        a.focus = Focus { at: c, who: 0, pull: 1.3, until: self.time + 3.4 };
        a.spotted = Some(Spotted { sort: s.sort, what: s.what.clone(), at: c, until: self.time + 7.0 });
        a.feel("surprise", 0.25 + 0.3 * s.worth.abs());
        a.feel(if s.worth > 0.0 { "joy" } else { "fear" }, 0.35 * s.worth.abs());
        let at = [s.at[0] as f32 + 0.5, s.at[1] as f32, s.at[2] as f32 + 0.5];
        self.soc.p_mut(a.id).impress(Haunt { worth: s.worth, ..Haunt::new(About::Sight(code(s.sort, s.item)), None, at, now) }, 0.8);
        if a.say.is_none() {
            self.utter_at(a, 0, &Topic::Sight(s.what.clone(), String::new()), 0.6);
        }
        for o in self.near(a.pos, 9.0).filter(|o| o.id != a.id && o.kind == super::stage::Being::Person).map(|o| o.id).take(4).collect::<Vec<_>>() {
            self.mail.push((o, Msg::Look { at: c, who: 0, pull: 1.0 }));
        }
        // ---- up to it, if nobody is waiting for them
        let away = (c - a.pos).length();
        let free = self.soc.errands[a.id as usize].as_ref().is_none_or(|e| !e.haste && matches!(e.goal, Goal::Stroll | Goal::Explore | Goal::Forage | Goal::Play | Goal::Trade)) || matches!(self.soc.p(a.id).role, Role::Miner | Role::Explorer);
        if free && s.worth > 0.0 && (2.6..REACH + 6.0).contains(&away) && matches!(s.sort, Sort::Ore | Sort::Gems | Sort::Cave) {
            if let Some(foot) = self.beside_it(a, c, s.sort == Sort::Cave) {
                if self.within_reach(a, foot, 1.2, 1500) {
                    a.halt();
                    a.t = 0.0;
                    let touch = if s.sort == Sort::Cave { Act::LookAround } else { Act::PickUp };
                    for q in [Step::Do { act: touch, secs: 2.4, at: Some(c) }, Step::Face(c), Step::Go { to: foot, ok: 1.2, pace: Pace::Brisk }] {
                        a.plan.push_front(q);
                    }
                }
            }
        }
        a.plan.push_front(Step::Do { act: Act::Point, secs: 1.5, at: Some(c) });
        a.t = 0.0;
        let id = a.id;
        self.soc.saw(id, s);
    }

    /// Somewhere to stand from which one could put a hand on it.
    pub(super) fn beside_it(&mut self, a: &Live, c: Vec3, inside: bool) -> Option<Vec3> {
        let store = self.store.clone();
        let me = a.pos;
        [-1.0, 0.0, -2.0, 1.0, -3.0, 2.0].iter().find_map(|dy| {
            self.space.beside(&store, c + Vec3::Y * *dy, 2, |q| {
                let d = (q.x - c.x).hypot(q.z - c.z);
                (q - me).length() * 0.1 + if inside { d } else { (d - 1.2).abs() + if d < 0.6 { 4.0 } else { 0.0 } }
            })
        })
    }

    /// Does this line of sight end under a roof of rock, or at the edge of a hole in it? (`hit` is the stone it ends on and `last` the air
    /// before that.) Then one looks again: is there more of it further in, and is it dark?
    fn mouth(&mut self, r: &mut Reader, eye: Vec3, hit: IVec3, last: IVec3) -> Option<(Sight, Vec3)> {
        let sky = |r: &mut Reader, c: IVec3| r.light(c.x, c.y, c.z) >> 12;
        let rock = |s: u16| { let k = &fast()[id(s) as usize]; k.kind == Kind::Mat && k.flags & f::NATURAL != 0 && k.flags & f::WOOD == 0 };
        if sky(r, eye.floor().as_ivec3()) < 12 || !rock(r.get(hit.x, hit.y, hit.z)) {
            return None;
        }
        // the way in: air with a roof of rock on it, and less than all of the daylight. (The shade of a tree has no roof)
        let mut ways: Vec<(u16, IVec3)> = vec![];
        for e in 0..76 {
            let q = if e == 0 { last } else { hit + IVec3::new((e - 1) % 5 - 2, (e - 1) / 25 - 1, (e - 1) / 5 % 5 - 2) };
            if !passable(r.get(q.x, q.y, q.z)) || !passable(r.get(q.x, q.y + 1, q.z)) && !passable(r.get(q.x, q.y - 1, q.z)) {
                continue;
            }
            let l = sky(r, q);
            if l < 15 && (1..6).any(|y| rock(r.get(q.x, q.y + y, q.z))) {
                ways.push((l, q));
            }
        }
        // the darkest of it that is in plain view: nobody knows what is under the ground they stand on
        ways.sort_by_key(|w| (w.0, (w.1 - last).abs().element_sum()));
        let c = ways.into_iter().take(5).map(|w| w.1).find(|q| space::sight(r, eye, q.as_vec3() + Vec3::splat(0.5)) > 0.3)?;
        if self.soc.built(c.x, c.z) {
            // somebody's cellar
            return None;
        }
        let (mut open, mut seen) = (std::collections::VecDeque::from([c]), rustc_hash::FxHashSet::default());
        seen.insert(c);
        let (mut dark, mut walls) = (0, 0);
        // the mouth of it is where the daylight begins to go
        let mut door = (0, c);
        while let Some(q) = open.pop_front() {
            if dark >= 16 && walls >= 24 && door.0 >= 13 || seen.len() > 900 {
                break;
            }
            let s = r.get(q.x, q.y, q.z);
            if !passable(s) {
                walls += rock(s) as i32;
                continue;
            }
            let l = sky(r, q);
            if l >= 15 {
                continue;
            }
            if l > door.0 {
                door = (l, q);
            }
            dark += (l <= 8) as i32;
            for e in [IVec3::X, IVec3::NEG_X, IVec3::Y, IVec3::NEG_Y, IVec3::Z, IVec3::NEG_Z] {
                let q = q + e;
                if (q - c).abs().max_element() <= 12 && seen.insert(q) {
                    open.push_back(q);
                }
            }
        }
        if dark < 16 || walls < 24 {
            return None;
        }
        let m = door.1;
        if self.soc.built(m.x, m.z) {
            // (or a mine: how far in it goes nobody has marked, but that somebody has been digging at the door of it)
            return None;
        }
        Some((Sight { sort: Sort::Cave, at: [m.x, m.y, m.z], what: "a cave that breathes".into(), worth: 0.62, item: 0, left: 0.0, place: 0 }, m.as_vec3() + Vec3::splat(0.5)))
    }
}

/// Something in the rock at this spot or right beside it, with air to one side of it: what, and how much shows.
fn lode(r: &mut Reader, c: IVec3) -> Option<(Sight, Vec3)> {
    const SIDES: [IVec3; 6] = [IVec3::X, IVec3::NEG_X, IVec3::Y, IVec3::NEG_Y, IVec3::Z, IVec3::NEG_Z];
    let bare = |r: &mut Reader, q: IVec3| SIDES.iter().any(|e| { let p = q + *e; let s = r.get(p.x, p.y, p.z); s == AIR || passable(s) });
    let mut hit = None;
    'near: for d in 0..3 {
        for x in -d..=d {
            for y in -d..=d {
                for z in -d..=d {
                    let e = IVec3::new(x, y, z);
                    if e.abs().max_element() != d || d == 2 {
                        continue;
                    }
                    let q = c + e;
                    let s = r.get(q.x, q.y, q.z);
                    if s != AIR && vein(id(s)).is_some() && bare(r, q) {
                        hit = Some((q, id(s)));
                        break 'near;
                    }
                }
            }
        }
    }
    let (q, b) = hit?;
    let (what, worth, sort, item) = vein(b)?;
    // how much of it shows, within a few steps
    let mut n = 0;
    for x in -4..=4 {
        for y in -3..=3 {
            for z in -4..=4 {
                let p = q + IVec3::new(x, y, z);
                let s = r.get(p.x, p.y, p.z);
                n += (s != AIR && id(s) == b && bare(r, p)) as i32;
            }
        }
    }
    let s = Sight { sort, at: [q.x, q.y, q.z], what: what.into(), worth: (worth + (n as f32 * 0.01).min(0.1)).min(1.0), item, left: n as f32 * 9.0, place: 0 };
    Some((s, q.as_vec3() + Vec3::splat(0.5)))
}

impl Society {
    /// Has somebody built here, a town or the player? Then whatever glitters is a lamp, and whatever is black is a cellar or a heap of coal in a
    /// yard, and none of it is the land's.
    fn built(&self, x: i32, z: i32) -> bool {
        self.land.neighbour(u16::MAX, x, z) || self.is_yours(x, z)
    }
    /// Does a hill stand in front of something, further off than it is gone over block by block? Its own ground hides nothing: whoever sees the
    /// side of a burning mountain sees the mountain, and of a town the first roofs will do.
    fn behind_a_hill(&self, eye: Vec3, c: Vec3, s: &Sight) -> bool {
        let far = (c - eye).length();
        let g = Generator { map: self.land.map.clone(), over: Some(self.land.clone()) };
        let town = (s.place as usize).checked_sub(1).and_then(|i| self.land.towns.get(i));
        let own = |x: i32, z: i32| match town {
            Some(t) => t.ix(x, z).is_some_and(|i| t.hold.at(i) > 0),
            None => self.land.map.sight_at(x, z, 0).is_some_and(|w| (w.x, w.z) == (s.at[0], s.at[2])),
        };
        (0..).map(|k: i32| NEAR + k as f32 * 8.0).take_while(|d| *d < far - 14.0).any(|d| {
            let p = eye.lerp(c, d / far);
            let (x, z) = (p.x.floor() as i32, p.z.floor() as i32);
            g.height(x, z).0 as f32 + 1.0 > p.y && !own(x, z)
        })
    }

    /// Does the town know of this already?
    pub(super) fn town_knows(&self, ti: usize, s: &Sight) -> bool {
        self.towns.get(ti).is_some_and(|t| among(&t.finds, s.sort, s.at, s.place))
    }

    /// Somebody has seen something with their own eyes. A party keeps it for the notebook, and anybody else until they
    /// have somebody to tell.
    pub fn saw(&mut self, id: Id, s: Sight) {
        let ti = self.p(id).town as usize;
        if self.town_knows(ti, &s) || self.unsaid.iter().any(|(w, f)| *w == id && same(s.sort, s.at, f.sort, f.at)) {
            return;
        }
        self.next_find += 1;
        let f = Find { id: self.next_find, cell: (s.at[0] >> 5, s.at[2] >> 5), at: s.at, what: s.what, worth: s.worth, by: id, t: self.clock.t, sort: s.sort, item: s.item, left: s.left, place: s.place, trips: 0 };
        let j = mi(f.cell.0.clamp(0, MAP - 1), f.cell.1.clamp(0, MAP - 1));
        self.trail[j] = (self.trail[j] + f.worth * 0.5).clamp(-1.5, 3.0);
        if let Some(t) = self.treks.iter_mut().find(|t| t.who.contains(&id)) {
            if !t.finds.iter().any(|q| same(q.sort, q.at, f.sort, f.at)) {
                t.worth += f.worth.abs();
                t.finds.push(f);
            }
            return;
        }
        self.to_tell(id, f);
    }

    /// One more thing for somebody to tell, seen or heard of. Nobody carries more than three of them about, and the dead carry none.
    fn to_tell(&mut self, id: Id, f: Find) {
        let people = &self.people;
        // (the oldest of it was not that much)
        let mut over = (self.unsaid.iter().filter(|u| u.0 == id).count() + 1).saturating_sub(3);
        self.unsaid.retain(|(w, _)| {
            let out = *w == id && over > 0;
            over -= out as usize;
            !out && people.get(*w as usize).is_some_and(|p| p.alive())
        });
        self.unsaid.push((id, f));
        let k = self.unsaid.len().saturating_sub(400);
        self.unsaid.drain(..k);
    }

    /// Whoever has something to tell, and is somebody people listen to about such things, tells it: at home, or into a
    /// handset. How many things.
    pub(super) fn tell_town(&mut self, id: Id) -> usize {
        if !self.unsaid.iter().any(|u| u.0 == id) {
            return 0;
        }
        let p = self.p(id);
        if !p.alive() {
            self.unsaid.retain(|u| u.0 != id);
            return 0;
        }
        let (ti, at) = (p.town as usize, p.at);
        let rings = p.bag.count(super::item::HANDSET) > 0;
        let goes = matches!(p.role, Role::Miner | Role::Explorer | Role::Hunter | Role::Woodcutter | Role::Mayor | Role::Clerk | Role::Guard);
        let home = self.land.town_at(at[0] as i32, at[2] as i32).is_some_and(|t| t.place as usize == ti);
        // what the town knows by now is nothing to tell, whoever it was that brought it home and whatever trade one has
        if let Some(t) = self.towns.get(ti) {
            self.unsaid.retain(|(w, f)| *w != id || !among(&t.finds, f.sort, f.at, f.place));
        }
        // (nobody is stopped in the street in the first minute of it)
        let ripe = |f: &Find| self.clock.t - f.t > 0.05 * HOUR;
        if ti >= self.towns.len() || self.trek_of(id).is_some() || !(goes && home || rings) || !self.unsaid.iter().any(|u| u.0 == id && ripe(&u.1)) {
            return 0;
        }
        let (mine, rest) = std::mem::take(&mut self.unsaid).into_iter().partition(|u| u.0 == id);
        self.unsaid = rest;
        let mut n = 0;
        for (_, f) in Vec::from(mine) {
            let s = Sight { sort: f.sort, at: f.at, what: f.what.clone(), worth: f.worth, item: f.item, left: f.left, place: f.place };
            if !self.town_knows(ti, &s) {
                // (and nobody else of the place need bring it home any more)
                let people = &self.people;
                self.unsaid.retain(|(w, q)| people.get(*w as usize).is_none_or(|p| p.town as usize != ti) || !same(f.sort, f.at, q.sort, q.at));
                self.reported(ti, f, !home);
                n += 1;
            }
        }
        n
    }

    /// Something one of them saw and the other has not heard of: now both have something to tell. What the whole town knows is no news, and
    /// nobody is told a thing twice.
    pub(super) fn pass_on(&mut self, a: Id, b: Id) -> Option<Haunt> {
        let (p, q) = (self.p(a), self.p(b));
        if p.town != q.town || !q.adult(&self.clock) {
            return None;
        }
        let town = self.towns.get(p.town as usize);
        let news = |f: &Find| town.is_none_or(|t| !among(&t.finds, f.sort, f.at, f.place)) && !minds(q, code(f.sort, f.item), f.at) && !self.unsaid.iter().any(|(o, u)| *o == b && same(f.sort, f.at, u.sort, u.at));
        let f = self.unsaid.iter().find(|(w, f)| *w == a && news(f)).map(|u| u.1.clone())?;
        let h = Haunt { worth: f.worth, ..Haunt::new(About::Sight(code(f.sort, f.item)), None, [f.at[0] as f32 + 0.5, f.at[1] as f32, f.at[2] as f32 + 0.5], self.clock.t) };
        self.to_tell(b, f);
        Some(h)
    }

    /// What a party that has stopped to look is looking at, if it is near enough to go up to.
    pub(super) fn before_them(&self, id: Id) -> Option<Find> {
        let t = self.trek_of(id).filter(|t| t.leg == super::trek::Leg::Look)?;
        let near = |f: &&Find| f.at[1] > 0 && (f.at[0] as f32 - t.to[0]).hypot(f.at[2] as f32 - t.to[2]) < 90.0;
        let town = &self.towns[t.home as usize].finds;
        match t.aim {
            super::trek::Aim::Fetch(k) | super::trek::Aim::Under(k) if !t.back && t.way.is_empty() => town.iter().find(|f| f.id == k).filter(near).cloned(),
            // (what they have rung up about is the town's already)
            _ => t.finds.iter().rev().chain(town.iter().rev().filter(|f| t.who.contains(&f.by) && self.clock.t - f.t < 3.0 * HOUR)).find(near).cloned(),
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::person::PLAYER;
    use super::super::society::tests::world;
    use super::*;
    use crate::civ::town::Town;
    use crate::world::block::{CRYSTAL_BLUE, GRASS, ORE_COAL, ORE_COPPER, ORE_GOLD, STONE};
    use crate::world::chunk::{ix, ColRef, Column, Store};
    use crate::world::light;
    use std::sync::Arc;

    #[derive(Clone, Copy, PartialEq)]
    pub enum Bank { Shows, Hides, Hollow, Nook }

    /// Grass, and along it a bank of stone two storeys high. Seven metres along there is gold in it, showing or a step further in;
    /// or a way in, with nothing to see at the end of it but the dark; or a way in that is over after two steps.
    pub fn bank(what: Bank) -> Arc<Store> {
        let s = Store::default();
        for z in -3..=3 {
            for x in -3..=3 {
                let mut c = Column::empty(x, z);
                for i in 0..1024 {
                    c.set(i & 31, 63, i >> 5, GRASS);
                    let (wx, wz) = (x * 32 + (i & 31), z * 32 + (i >> 5));
                    if (10..26).contains(&wz) && (-60..60).contains(&wx) {
                        for y in 64..70 {
                            let vein = matches!(what, Bank::Shows | Bank::Hides) && (6..9).contains(&wx) && (65..67).contains(&y) && wz == if what == Bank::Shows { 10 } else { 12 };
                            let hole = matches!(what, Bank::Hollow | Bank::Nook) && (6..9).contains(&wx) && y < 67 && wz < if what == Bank::Nook { 12 } else { 22 };
                            if !hole {
                                c.set(i & 31, y, i >> 5, if vein { ORE_GOLD } else { STONE });
                            }
                        }
                    }
                }
                c.rebuild_top();
                s.insert(c);
            }
        }
        // and daylight on it
        let mut sc = light::Scratch::default();
        for z in -2..=2 {
            for x in -2..=2 {
                let near: Vec<ColRef> = (0..9).map(|i| s.col(x + i % 3 - 1, z + i / 3 - 1).expect("ground")).collect();
                let near: [ColRef; 9] = near.try_into().unwrap_or_else(|_| panic!("nine of them"));
                let l = light::solve(&near, &mut sc);
                let mut c = near[4].write();
                c.light = l;
                c.lit = true;
            }
        }
        Arc::new(s)
    }

    /// Somebody grown whom nothing keeps from a walk, without a handset, and with at least so much of an eye for what is new.
    fn idler(st: &Stage, novelty: f32) -> Id {
        let clock = st.soc.clock;
        (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && p.adult(&clock) && p.role != Role::Stock && p.plight.is_none() && p.follows == 0 && st.soc.trek_of(*i).is_none() && p.bag.count(crate::life::item::HANDSET) == 0 && p.nature().temper.novelty > novelty }).expect("somebody")
    }

    /// Walk somebody along the bank at noon and see what they make of it.
    fn walk_past(role: Role, what: Bank) -> (Stage, Id, Vec<String>) {
        let mut st = Stage::new(world(5), bank(what));
        st.soc.pace = 0.0;
        st.soc.clock.t += 5.0 * HOUR;
        let clock = st.soc.clock;
        let who = idler(&st, f32::MIN);
        st.soc.p_mut(who).role = role;
        st.soc.errands[who as usize] = Some(super::super::mind::Errand { goal: Goal::Stroll, lot: None, spot: u16::MAX, with: 0, set_out: clock.t, arrive: clock.t, until: clock.t + 600.0, from: [-14.0, 64.0, 4.0], to: [26.0, 64.0, 4.0], why: "to get out for a bit".into(), task: 0, haste: false });
        let mut l = Live::new(who, Vec3::new(-14.0, 64.0, 4.0), yaw_of(Vec3::X), 1.7, 9);
        l.plan.push_back(Step::Go { to: Vec3::new(26.0, 64.0, 4.0), ok: 1.0, pace: Pace::Stroll });
        l.plan.push_back(Step::Stay(Stay::Still));
        st.live.push(Some(Box::new(l)));
        st.at.insert(who, 0);
        let mut said: Vec<String> = vec![];
        for _ in 0..20 * 70 {
            st.time += 0.05;
            st.looks = 4;
            // (`sit_in` moves them and has no eyes; a whole `tick` would take them off the stage, with nobody there to see them)
            let mut a = st.live[0].take().expect("on the stage");
            st.notice(&mut a, &[], 0.05);
            // (and they look about them far more than anybody does: it is not their luck that is tried here)
            if a.say.is_none() {
                st.gaze_over(&mut a);
            }
            st.live[0] = Some(a);
            st.sit_in(0.05);
            let a = st.get(who).expect("on the stage");
            if let Some(q) = a.say.as_ref().map(|s| s.text.clone()).filter(|t| said.last() != Some(t)) {
                said.push(q);
            }
        }
        (st, who, said)
    }

    #[test]
    fn gold_in_a_bank_ends_up_among_the_finds_of_the_town() {
        let (mut st, who, said) = walk_past(Role::Miner, Bank::Shows);
        let gold = |h: &Haunt| h.what == About::Sight(code(Sort::Gems, ORE_GOLD));
        assert!(st.soc.p(who).haunts.iter().any(gold), "walked past it and saw nothing; said {said:?}");
        assert!(said.iter().any(|s| s.to_lowercase().contains("gold")), "saw it and said nothing about it: {said:?}");
        let f = st.soc.unsaid.iter().find(|u| u.0 == who).expect("something to tell").1.clone();
        assert!((6..9).contains(&f.at[0]) && f.at[2] == 10 && f.item == ORE_GOLD && f.left > 9.0, "{f:?}");
        // up to it, and a hand on it
        // (out here there is nobody to tell)
        let ti = st.soc.p(who).town as usize;
        assert_eq!(st.soc.tell_town(who), 0);
        // at home, a little later, there is
        let s = st.soc.land.history.places[ti].clone();
        st.soc.p_mut(who).at = [s.x as f32, s.z as f32 * 0.0 + 64.0, s.z as f32];
        st.soc.clock.t += HOUR;
        let had = st.soc.towns[ti].finds.len();
        assert_eq!(st.soc.tell_town(who), 1, "came home and kept it quiet");
        assert_eq!(st.soc.towns[ti].finds.len(), had + 1);
        let q = st.soc.towns[ti].finds.last().expect("just told");
        assert_eq!((q.at, q.item, q.by, q.sort), (f.at, ORE_GOLD, who, Sort::Gems));
        assert!(st.soc.towns[ti].news.iter().any(|n| n.text.contains("gold")), "and it is not in the news");
        // once is enough
        assert!(st.soc.unsaid.iter().all(|u| u.0 != who));
    }

    #[test]
    fn nobody_sees_what_is_under_the_rock() {
        // (the same person, the same walk, and the only difference is a block of stone in front of it)
        let (st, who, _) = walk_past(Role::Miner, Bank::Shows);
        assert!(st.soc.p(who).haunts.iter().any(|h| matches!(h.what, About::Sight(_))));
        let (st, who, said) = walk_past(Role::Miner, Bank::Hides);
        assert!(!st.soc.p(who).haunts.iter().any(|h| matches!(h.what, About::Sight(_))), "saw through stone; said {said:?}");
        assert!(st.soc.unsaid.is_empty());
    }

    #[test]
    fn a_way_down_into_the_dark_is_something_to_point_at() {
        let (st, who, said) = walk_past(Role::Explorer, Bank::Hollow);
        assert!(st.soc.p(who).haunts.iter().any(|h| h.what == About::Sight(code(Sort::Cave, 0))), "walked past a cave; said {said:?}");
        let f = &st.soc.unsaid.iter().find(|u| u.0 == who).expect("something to tell").1;
        // where the daylight stops, and not somewhere in the rock
        assert!((5..10).contains(&f.at[0]) && (8..16).contains(&f.at[2]) && f.sort == Sort::Cave, "{f:?}");
    }

    #[test]
    fn a_doorstep_is_not_a_cave() {
        // (two steps in, and then stone)
        let (st, who, said) = walk_past(Role::Explorer, Bank::Nook);
        assert!(!st.soc.p(who).haunts.iter().any(|h| matches!(h.what, About::Sight(_))), "made a cave out of a nook; said {said:?}");
    }

    /// Somebody stands at a spot and lets their eyes go, until something stops them or they have had every chance.
    fn stare(st: &mut Stage, who: Id, at: Vec3, to: Vec3) -> Option<Spotted> {
        st.soc.p_mut(who).haunts.clear();
        st.soc.unsaid.clear();
        let mut a = Live::new(who, at, yaw_of(to - at), 1.7, 9);
        for _ in 0..900 {
            st.looks = 1;
            st.gaze_over(&mut a);
            if a.spotted.is_some() {
                break;
            }
        }
        a.spotted
    }

    /// Level grass in full daylight round a spot, and on it whatever is put there.
    fn green(x: i32, z: i32, put: &[([i32; 3], u16)]) -> Arc<Store> {
        let s = Store::default();
        for k in 0..49 {
            let (cx, cz) = ((x >> 5) + k % 7 - 3, (z >> 5) + k / 7 - 3);
            let mut c = Column::empty(cx, cz);
            for i in 0..1024 {
                c.set(i & 31, 63, i >> 5, GRASS);
            }
            for (q, b) in put.iter().filter(|q| (q.0[0] >> 5, q.0[2] >> 5) == (cx, cz)) {
                c.set(q[0] & 31, q[1], q[2] & 31, *b);
            }
            c.rebuild_top();
            s.insert(c);
        }
        Arc::new(s)
    }

    /// The middle of the first plot of a place.
    fn doorstep(t: &Town) -> (i32, i32) {
        let l = &t.lots[0].stand;
        let (w, d) = l.span();
        (l.x + w / 2, l.z + d / 2)
    }

    /// In the dark nobody makes out what is twenty metres off, unless there is a lamp on it. What people have built of, or have lying in the
    /// yard, is no find. And a landmark with a ridge in front of it is not seen, however far the ridge is from whoever looks; but nothing stands in
    /// its own way.
    #[test]
    fn eyes_go_no_further_than_the_light_and_the_land_let_them() {
        let mut st = Stage::new(world(5), bank(Bank::Shows));
        let who = idler(&st, 0.0);
        st.soc.p_mut(who).role = Role::Miner;
        let seven = st.soc.clock.t;
        let (noon, night) = (seven + 5.0 * HOUR, seven + 19.0 * HOUR);
        // ---- twenty metres from the bank, and looking at it
        let (at, to) = (Vec3::new(7.5, 64.0, -10.5), Vec3::new(7.5, 64.0, 10.0));
        let gold = |s: Option<Spotted>| s.is_some_and(|s| s.sort == Sort::Gems);
        st.soc.clock.t = noon;
        assert!(gold(stare(&mut st, who, at, to)), "stands before it at noon and sees nothing");
        st.soc.clock.t = night;
        assert_eq!(stare(&mut st, who, at, to), None, "makes out gold at two in the morning");
        assert!(gold(stare(&mut st, who, Vec3::new(7.5, 64.0, 5.5), to)), "does not see what is in front of their nose");
        {
            let c = st.store.col(0, 0).expect("ground");
            let mut c = c.write();
            for i in 0..7 * 5 * 3 {
                c.light[2].set(ix(4 + i % 7, 64 + i / 7 % 5, 7 + i / 35), 0x0DB7);
            }
        }
        assert!(gold(stare(&mut st, who, at, to)), "does not see it by a lamp either");
        // a hole in it is dark by day as well, and seen
        (st.store, st.space) = (bank(Bank::Hollow), Default::default());
        assert_eq!(stare(&mut st, who, at, to), None, "a black hole, in the black");
        st.soc.clock.t = noon;
        assert!(stare(&mut st, who, at, to).is_some_and(|s| s.sort == Sort::Cave), "stands before a cave and sees none");
        // (unless the player has been digging at the door of it: how deep a mine goes nobody has marked)
        st.soc.mine.extend([(6 >> 2, 10 >> 2), (8 >> 2, 10 >> 2)]);
        assert_eq!(stare(&mut st, who, at, to), None, "the player's own mine is a find");
        st.soc.mine.clear();
        // (which it is from the first blow, also in the side of a cliff)
        (st.store, st.space) = (bank(Bank::Hides), Default::default());
        assert!(st.smash((20, 65, 10), PLAYER, false) && st.smash((20, 65, 13), PLAYER, false));
        assert!(st.soc.is_yours(20, 10) && !st.soc.is_yours(20, 13));
        st.soc.mine.clear();

        // ---- a post of crystal and a heap of coal on somebody's ground, in a place with nothing else to be seen from it
        let land = st.soc.land.clone();
        let ti = (0..land.towns.len()).find(|i| {
            let t = &land.towns[*i];
            if t.lots.is_empty() {
                return false;
            }
            let (x, z) = doorstep(t);
            (0..15).all(|k| t.ix(x + k % 5, z + k / 5).is_some_and(|k| t.hold.at(k) > 0)) && st.soc.landmarks(*i, x, z, FAR + 20.0).is_empty()
        }).expect("a place by itself");
        st.soc.p_mut(who).town = ti as u16;
        st.soc.towns[ti].finds.clear();
        let t = land.towns[ti].clone();
        let (x, z) = doorstep(&t);
        let mut v: Vec<([i32; 3], u16)> = (64..67).map(|y| ([x, y, z], CRYSTAL_BLUE)).collect();
        v.extend([(3, 64, 1), (4, 64, 1), (3, 65, 1), (3, 64, 2)].map(|(a, y, b)| ([x + a, y, z + b], ORE_COAL)));
        (st.store, st.space) = (green(x, z, &v), Default::default());
        let (at, to) = (Vec3::new(x as f32 + 0.5, 64.0, z as f32 - 11.5), Vec3::new(x as f32 + 0.5, 64.0, z as f32));
        assert_eq!(stare(&mut st, who, at, to), None, "the lamp by somebody's door is a find");
        // the same where nobody has built anything
        for i in 0..41 * 41 {
            if let Some(k) = t.ix(x + i % 41 - 20, z + i / 41 - 20) {
                t.hold.set(k, 0);
            }
        }
        assert!(stare(&mut st, who, at, to).is_some_and(|s| matches!(s.sort, Sort::Gems | Sort::Ore)), "and out in the country it is none");
        // what the player has built out there is on no town's map
        st.soc.mine.extend((0..25).map(|i| ((x >> 2) + i % 5 - 2, (z >> 2) + i / 5 - 2)));
        assert_eq!(stare(&mut st, who, at, to), None, "the lamp by the player's door is a find");
        st.soc.mine.clear();

        // ---- a landmark a hundred metres beyond its own edge, over open country and then with a ridge in between; and one that lies behind its own near
        // side, as the middle of a burning mountain does from half way up. There is nothing at all close by
        let g = Generator { map: land.map.clone(), over: Some(land.clone()) };
        let grass = |x: f32, z: f32| g.height(x.floor() as i32, z.floor() as i32).0 as f32 + 1.0;
        for before in ["nothing", "a ridge", "its own side"] {
            let near = before == "its own side";
            let (at, c, what) = land.map.wonders.iter().filter(|w| near || w.r <= 40).flat_map(|w| (0..16).map(move |k| (w, k))).find_map(|(w, k)| {
                let (a, d) = (k as f32 * 0.39, if near { w.r as f32 * 0.9 + 45.0 } else { w.r as f32 + 100.0 });
                let (x, z) = (w.x as f32 + a.cos() * d, w.z as f32 + a.sin() * d);
                let at = Vec3::new(x, grass(x, z), z);
                let (eye, c) = (at + Vec3::Y * 1.7 * 0.925, Vec3::new(w.x as f32, w.y as f32 + 7.0, w.z as f32));
                // the line to it so many metres on: how high does it go over the land, and is that the thing's own ground? Past the first sixty it is well
                // clear of the land, or under it for eight together
                let far = (c - eye).length();
                let on = |m: i32| eye.lerp(c, m as f32 / far);
                let over = |m: i32| { let p = on(m); p.y - grass(p.x, p.z) };
                let own = |m: i32| { let p = on(m); land.map.sight_at(p.x.floor() as i32, p.z.floor() as i32, 0).is_some_and(|q| (q.x, q.z) == (w.x, w.z)) };
                let end = far as i32 - 24;
                let fits = match before {
                    "nothing" => (58..end + 12).all(|m| over(m) > 2.0),
                    "a ridge" => (61..end).any(|m| (m..m + 8).all(|m| over(m) < 0.0 && !own(m))),
                    _ => (60..end + 12).all(own) && (61..end).any(|m| (m..m + 8).all(|m| over(m) < 0.0)),
                };
                (fits && st.soc.landmarks(ti, x as i32, z as i32, FAR).len() == 1).then(|| (at, c, w.name()))
            }).expect("a landmark like that");
            let s = Store::default();
            for k in 0..49 {
                s.insert(Column::empty((at.x as i32 >> 5) + k % 7 - 3, (at.z as i32 >> 5) + k / 7 - 3));
            }
            (st.store, st.space) = (Arc::new(s), Default::default());
            st.soc.clock.t = noon;
            let seen = stare(&mut st, who, at, c).map(|s| s.what);
            if before == "a ridge" {
                assert_eq!(seen, None, "{what} is seen through a hill");
                continue;
            }
            assert_eq!(seen, Some(what.clone()), "with {before} in front of it nobody sees {what}");
            if !near {
                st.soc.clock.t = night;
                assert_eq!(stare(&mut st, who, at, c), None, "{what}, in the dark");
            }
        }
    }

    /// A baker does not go to the council about it. She tells people, and one of them goes out for a living. After that it is no news to anybody.
    #[test]
    fn it_gets_round_to_somebody_who_minds() {
        let mut s = world(5);
        let clock = s.clock;
        let ti = (0..s.towns.len()).find(|t| s.towns[*t].folk.len() > 60).expect("a town");
        let v: Vec<Id> = s.towns[ti].folk.iter().copied().filter(|i| { let p = s.p(*i); *i > PLAYER && p.alive() && !p.made() && p.adult(&clock) && p.bag.count(crate::life::item::HANDSET) == 0 && s.trek_of(*i).is_none() }).take(2).collect();
        let (a, b) = (v[0], v[1]);
        (s.p_mut(a).role, s.p_mut(b).role) = (Role::Baker, Role::Explorer);
        let h = s.land.history.places[ti].clone();
        for i in [a, b] {
            s.p_mut(i).at = [h.x as f32, 64.0, h.z as f32];
            s.p_mut(i).haunts.clear();
            s.p_mut(i).ties.clear();
            s.p_mut(i).need = Default::default();
        }
        let iron = |x: i32| Sight { sort: Sort::Ore, at: [h.x + x, 70, h.z], what: "a seam of iron in the rock".into(), worth: 0.8, item: crate::world::block::ORE_IRON, left: 54.0, place: 0 };
        s.saw(a, iron(900));
        s.clock.t += HOUR;
        assert_eq!(s.tell_town(a), 0, "nobody asks a baker");
        let mut told = None;
        for _ in 0..12 {
            // (she may have other things to tell them first)
            if let Some(t) = s.share(a, b) {
                if matches!(t.h.what, About::Sight(_)) {
                    told = Some(s.put(&t, [h.x as f32, 64.0, h.z as f32]));
                    break;
                }
            }
        }
        let Some(Topic::Sight(what, way)) = told else { panic!("she never mentioned it") };
        assert!(what.contains("iron") && way.contains("east"), "{what}, {way}");
        assert!(s.p(b).haunts.iter().any(|h| matches!(h.what, About::Sight(_))), "in at one ear");
        assert_eq!(s.tell_town(b), 1, "and there it stopped");
        // ---- the whole town knows it: she has nothing left to tell, to him or to anybody
        assert!(s.unsaid.is_empty(), "{:?}", s.unsaid);
        let hears = |s: &mut Society| (0..12).filter(|_| s.share(a, b).is_some_and(|t| matches!(t.h.what, About::Sight(_)))).count();
        assert_eq!(hears(&mut s), 0);
        // nor is it news to him when the town has lost its list, for he has it in his head
        s.towns[ti].finds.clear();
        s.saw(a, iron(900));
        assert_eq!((s.unsaid.len(), hears(&mut s)), (1, 0), "she tells him again what he told the town");
        // and it does not matter who brought it home: a baker forgets about it too
        let f = s.unsaid[0].1.clone();
        s.reported(ti, Find { by: b, ..f }, false);
        assert_eq!((s.tell_town(a), s.unsaid.len()), (0, 0), "she carries it about for ever");
        // ---- nobody carries more than three such things about, whoever they have them from, and whoever dies takes theirs along
        let has = |s: &Society| [a, b].map(|i| s.unsaid.iter().filter(|u| u.0 == i).count());
        for k in 0..6 {
            s.saw(a, Sight { item: ORE_COPPER, ..iron(1400 + k * 60) });
            s.pass_on(a, b);
        }
        assert_eq!(has(&s), [3, 3]);
        s.die(a, "the cold", 0);
        s.saw(b, iron(2000));
        assert_eq!(has(&s), [0, 3], "the dead are still telling people things");
    }
}
