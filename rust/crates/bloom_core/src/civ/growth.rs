//! A town, going on.
//!
//! What was laid out before the story began is only where a place starts from. From then on somebody has to
//! want something, look for ground to put it on, wear a path to it and build it. This is the looking: for a
//! kind of building, the few best places, along the streets there are or along a new lane that feels its way
//! into open country; what each of them is like; and what the map says once one has been taken. Who wants
//! what, and which place they settle on, is `life::council`.

use super::arch::*;
use super::canvas::Stand;
use super::grow::Field;
use super::history::{Kind, Settlement};
use super::names;
use super::plan::{self, Order};
use super::style::*;
use super::town::{self, *};
use super::ward::{self, likes, Quarter, Ward};
use crate::noise::perlin2;
use crate::rng::{hash, Rng};
use crate::world::block::DIR;
use crate::world::map::Map;
use crate::world::props::p;
use rustc_hash::FxHashMap;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// How many things there are to notice about a piece of ground.
pub const GROUND: usize = 12;

/// Somewhere a building could go.
#[derive(Clone)]
pub struct Draft {
    pub order: Order,
    pub stand: Stand,
    /// lanes that have to be worn first, to get to it
    pub lanes: Vec<Street>,
    /// the lane goes on from one that is there, and keeps this name
    name: u8,
    /// which side of what line it stands on, where along it, and how far back
    front: Option<(usize, i32, i32, i32)>,
    /// how near the middle, whether it belongs in the quarter, how level, how near another of the same, how
    /// many live around, water, the size of the street, whether the purse fits, smoke, how much new lane,
    /// whatever was worth being near, and how green it is: 0..1 each
    pub x: [f32; GROUND],
    /// for what stands by water or on a height, everything there is to it already
    whole: Option<Box<Growth>>,
}

/// What a town has more of once a draft has been taken up.
#[derive(Clone, Default)]
pub struct Growth {
    pub lots: Vec<Lot>,
    pub lanes: Vec<Street>,
    pub kit: Vec<(u16, f32, f32, f32)>,
    pub trees: Vec<(i32, i32)>,
    pub ways: Vec<String>,
    /// a neighbourhood that began with this, and which few metres of the chart are its own
    pub ward: Option<(Ward, Vec<u32>)>,
    /// ground that is not as it was: which cell, what it is, how high, how firmly held, how wet
    pub cells: Vec<(u32, u8, i16, u8, bool)>,
}

/// What whoever is looking knows and the map does not.
pub struct Hint<'a> {
    /// places worth being near, and how much
    pub pull: &'a [(f32, f32, f32)],
    /// ground that is somebody's although nothing of the town's stands on it: no lane is laid there and nothing is built
    pub barred: &'a dyn Fn(i32, i32) -> bool,
    /// ground that a lane may cross and a house may not stand on: the high road
    pub road: &'a dyn Fn(i32, i32) -> bool,
    /// built for a purse of this size, or for whatever is usual there
    pub tier: Option<f32>,
    /// how many places to come back with
    pub most: usize,
}

impl<'a> Planner<'a> {
    /// Take up the plan of a town that stands already.
    fn again(map: &'a Map, s: &'a Settlement, t: &Town, seed: u64) -> Planner<'a> {
        let q = match t.kind { Kind::Capital => 21, Kind::Town => 15, Kind::Village => 10, _ => 7 };
        Planner { map, s, t: t.clone(), r: Rng::new(seed), good: (1.0, 0.0), squares: vec![(s.x, s.z, q)], lanes: t.streets.iter().copied().collect(), later: true, marked: false }
    }

    /// How far out a thing belongs, 0 the middle .. 4 outside.
    fn zone(a: u16) -> u8 {
        if let Some(o) = ARCHES[a as usize].own {
            return match o.site { Site::Centre | Site::Crown => 0, Site::Inner => 1, Site::Middle => 2, Site::Outer | Site::Quay | Site::Shore | Site::Height => 3, Site::Land => 4 };
        }
        NEEDS.iter().find(|n| n.0 == a).map_or(match ARCHES[a as usize].cat { Cat::Home => 2, Cat::Farm => 4, Cat::Craft | Cat::Works => 3, _ => 1 }, |n| n.3)
    }

    /// How promising a stretch of street looks from a distance; less is better.
    fn from_afar(&mut self, a: u16, zone: u8, f: &Front) -> f32 {
        let rad = self.t.radius;
        let (mx, mz) = middle_of(f);
        let want = [0.0, 0.26, 0.52, 0.86, 1.12][zone as usize] * rad;
        let out = (f.5 - want).abs() * if zone < 4 { 0.4 } else { 1.0 };
        let kind = self.quarter(mx, mz);
        let suits = if ARCHES[a as usize].cat == Cat::Home {
            match kind {
                Some(Quarter::Homes) | None => 0.9,
                Some(Quarter::Slum | Quarter::Foreign | Quarter::Villas) => 0.75,
                Some(Quarter::Edge | Quarter::Harbour | Quarter::College | Quarter::Heart) => 0.5,
                Some(_) => 0.2,
            }
        } else {
            kind.map_or(0.0, |q| likes(q, a))
        };
        out - suits * rad * 0.7 + self.r.range(-14.0, 14.0)
    }

    /// What one notices about a place, standing in the middle of it.
    fn look_round(&self, o: &Order, s: &Stand, lanes: &[Street], pull: &[(f32, f32, f32)]) -> [f32; GROUND] {
        let (sw, sd) = s.span();
        let (cx, cz) = (s.x + sw / 2, s.z + sd / 2);
        let (fx, fz) = (cx as f32, cz as f32);
        let (mut lo, mut hi) = (i16::MAX, i16::MIN);
        for z in (s.z..s.z + sd).step_by(3) {
            for x in (s.x..s.x + sw).step_by(3) {
                if let Some(i) = self.i(x, z) {
                    lo = lo.min(self.t.h2.at(i));
                    hi = hi.max(self.t.h2.at(i));
                }
            }
        }
        let (mut twin, mut homes, mut smoke) = (999.0f32, 0.0f32, 0.0f32);
        for l in self.t.lots.iter() {
            let d = (l.stand.x as f32 + l.stand.w as f32 * 0.5 - fx).hypot(l.stand.z as f32 + l.stand.d as f32 * 0.5 - fz);
            if kin(l.order.arch) == kin(o.arch) {
                twin = twin.min(d);
            }
            if d < 75.0 {
                match l.arch().cat {
                    Cat::Home => homes += 1.0,
                    Cat::Works => smoke += 1.0,
                    Cat::Craft if matches!(kin(l.order.arch), TANNERY | FOUNDRY | FACTORY | SOAPWORKS | SMOKEHOUSE) => smoke += 1.0,
                    _ => {}
                }
            }
        }
        let (mut wet, mut green, mut n) = (0.0f32, 0.0f32, 0.0f32);
        for k in 0..24 {
            let t = k as f32 * 0.2618;
            let r = 10.0 + sw.max(sd) as f32 * 0.5 + (k % 3) as f32 * 7.0;
            if let Some(i) = self.i(cx + (t.cos() * r) as i32, cz + (t.sin() * r) as i32) {
                n += 1.0;
                wet += self.t.wet.at(i) as u8 as f32;
                green += self.open(self.t.tile.at(i)) as u8 as f32;
            }
        }
        let front = self.lanes.iter().chain(lanes).filter(|q| {
            let (dx, dz) = (q.b[0] - q.a[0], q.b[1] - q.a[1]);
            let t = (((fx - q.a[0]) * dx + (fz - q.a[1]) * dz) / (dx * dx + dz * dz).max(0.01)).clamp(0.0, 1.0);
            (fx - q.a[0] - dx * t).hypot(fz - q.a[1] - dz * t) < sw.max(sd) as f32 * 0.5 + q.half + 7.0
        }).map(|q| q.half).fold(1.0, f32::max);
        let new: f32 = lanes.iter().map(|q| (q.b[0] - q.a[0]).hypot(q.b[1] - q.a[1])).sum();
        let near = pull.iter().map(|(x, z, w)| w * (-(x - fx).hypot(z - fz) / 90.0).exp()).fold(0.0, f32::max);
        [
            (1.0 - self.dist(fx, fz) / self.t.radius.max(1.0)).clamp(0.0, 1.0),
            self.quarter(fx, fz).map_or(0.4, |q| if o.arch < PLAIN as u16 && ARCHES[o.arch as usize].cat == Cat::Home { match q { Quarter::Homes | Quarter::Villas | Quarter::Foreign => 1.0, Quarter::Slum | Quarter::Edge | Quarter::College => 0.7, _ => 0.25 } } else { likes(q, o.arch) }),
            (1.0 - (hi.max(lo) - lo.min(hi)) as f32 / 24.0).clamp(0.0, 1.0),
            (1.0 - (twin - 30.0) / 130.0).clamp(0.0, 1.0),
            (homes / 10.0).min(1.0),
            (wet / n.max(1.0) * 4.0).min(1.0),
            ((front - 1.0) / 4.5).clamp(0.0, 1.0),
            (1.0 - (self.t.tier_of(cx, cz) - o.tier as f32).abs() / 3.0).clamp(0.0, 1.0),
            (smoke / 3.0).min(1.0),
            (new / 60.0).min(1.0),
            near.clamp(0.0, 1.0),
            green / n.max(1.0),
        ]
    }

    /// Feel the way from a street into open country, a few steps at a time: along the slope rather than up it,
    /// round what is in the way, and onto another street if one turns up. Where it has got to.
    fn feel(&self, from: (f32, f32), dir: (f32, f32), len: f32, half: f32) -> Vec<(f32, f32)> {
        const BIT: f32 = 7.0;
        let square = matches!(self.s.culture, METRO | KURO | YUKI | OSSU);
        let high = |x: f32, z: f32| self.i(x.floor() as i32, z.floor() as i32).map(|i| self.lie(i, x, z));
        let mut path = vec![from];
        let (mut at, mut th) = (from, dir.1.atan2(dir.0));
        let mut y = high(at.0, at.1).unwrap_or(0.0);
        for k in 0..(len / BIT).ceil() as i32 {
            let turns: &[f32] = if square { &[0.0] } else { &[0.0, 0.2, -0.2, 0.42, -0.42, 0.7, -0.7] };
            let mut best: Option<(f32, f32, (f32, f32), f32, bool)> = None;
            'way: for t in turns {
                let a = th + t;
                let (c, s) = (a.cos(), a.sin());
                let (mut p, mut joined) = (at, false);
                for q in 1..=BIT as i32 {
                    p = (at.0 + c * q as f32, at.1 + s * q as f32);
                    // (the first few steps are still on the street it leaves)
                    let early = k == 0 && q as f32 <= half + 6.0;
                    let w = (half + 1.4).ceil() as i32;
                    for e in -w..=w {
                        let (x, z) = ((p.0 - s * e as f32).floor() as i32, (p.1 + c * e as f32).floor() as i32);
                        match self.i(x, z).map(|i| (self.t.tile.at(i), self.t.wet.at(i))) {
                            None | Some((LOT | WALL_T | PLAZA_T, _)) => continue 'way,
                            Some((_, true)) => continue 'way,
                            Some((ROAD, _)) if e == 0 && !early => joined = true,
                            _ => {}
                        }
                    }
                    if joined {
                        break;
                    }
                }
                let Some(h) = high(p.0, p.1) else { continue };
                let climb = (h - y).abs();
                if climb > 3.2 {
                    continue;
                }
                let v = climb * climb * 0.9 + t.abs() * 1.5 + perlin2(self.s.seed as u32 ^ 0x9A, p.0 * 0.05, p.1 * 0.05) * 0.5 - joined as u8 as f32 * 0.6;
                if best.as_ref().is_none_or(|b| v < b.0) {
                    best = Some((v, a, p, h, joined));
                }
            }
            let Some((_, a, p, h, joined)) = best else { break };
            (th, at, y) = (a, p, h);
            path.push(p);
            if joined {
                break;
            }
        }
        path
    }

    /// Room for three abreast? And would it want a bridge?
    fn clear(&self, x: i32, z: i32, bridges: bool) -> Option<bool> {
        let mut wet = false;
        for b in -1..=1 {
            for a in -1..=1 {
                let i = self.i(x + a, z + b)?;
                let t = self.t.tile.at(i);
                if !matches!(t, ROAD | WALK | PLAZA_T) && !self.open(t) {
                    return None;
                }
                wet |= self.t.wet.at(i) && t != ROAD;
            }
        }
        (bridges || !wet).then_some(wet)
    }
    /// The way somebody would walk from a door to the nearest street, if they could not walk through houses.
    pub(super) fn way_between(&self, from: (i32, i32), far: f32) -> Option<Vec<(f32, f32)>> {
        self.way_to(from, far, false, &|x, z| matches!(self.at(x, z), ROAD | PLAZA_T))
    }
    /// The same, to anywhere that will do, over the water if there is no way round.
    fn way_to(&self, from: (i32, i32), far: f32, bridges: bool, will_do: &dyn Fn(i32, i32) -> bool) -> Option<Vec<(f32, f32)>> {
        self.clear(from.0, from.1, bridges)?;
        // a window round the door is all that is ever looked at
        let r = far.ceil() as i32 + 1;
        let side = 2 * r + 1;
        let ix = |p: (i32, i32)| -> Option<usize> { let (a, b) = (p.0 - from.0 + r, p.1 - from.1 + r); (a >= 0 && b >= 0 && a < side && b < side).then_some((b * side + a) as usize) };
        let mut cost = vec![f32::MAX; (side * side) as usize];
        let mut back = vec![0u8; (side * side) as usize];
        const WAYS: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)];
        let mut open: BinaryHeap<Reverse<(u32, (i32, i32))>> = BinaryHeap::new();
        cost[ix(from)?] = 0.0;
        open.push(Reverse((0, from)));
        while let Some(Reverse((c, p))) = open.pop() {
            let me = cost[ix(p)?];
            if c as f32 > me * 16.0 + 1.0 {
                continue;
            }
            if me > far {
                return None;
            }
            if will_do(p.0, p.1) {
                let mut v = vec![(p.0 as f32 + 0.5, p.1 as f32 + 0.5)];
                let mut q = p;
                while q != from {
                    let (dx, dz) = WAYS[back[ix(q)?] as usize];
                    q = (q.0 - dx, q.1 - dz);
                    v.push((q.0 as f32 + 0.5, q.1 as f32 + 0.5));
                }
                // (from the street to the door, as it will be walked)
                return Some(v);
            }
            let y = self.i(p.0, p.1).map_or(0, |i| self.t.h2.at(i));
            for (k, (dx, dz)) in WAYS.into_iter().enumerate() {
                let q = (p.0 + dx, p.1 + dz);
                let Some(j) = ix(q) else { continue };
                let Some(wet) = self.clear(q.0, q.1, bridges) else { continue };
                let climb = (self.i(q.0, q.1).map_or(0, |i| self.t.h2.at(i)) - y).abs() as f32 * 0.5;
                let v = me + if dx * dz != 0 { 1.414 } else { 1.0 } * (1.0 + climb * climb * 3.0 + if wet { 3.0 } else { 0.0 });
                if v < cost[j] {
                    cost[j] = v;
                    back[j] = k as u8;
                    open.push(Reverse(((v * 16.0) as u32, q)));
                }
            }
        }
        None
    }

    /// The shortest way over open ground from a piece of street that is cut off to one that is not, if it is a short one.
    fn step_across(&self, lost: &[usize], seen: &[bool]) -> Option<Vec<(f32, f32)>> {
        const FAR: u16 = 36;
        let n = self.t.n;
        let mut from: FxHashMap<usize, (usize, u16)> = lost.iter().map(|i| (*i, (*i, 0))).collect();
        let mut open: std::collections::VecDeque<usize> = lost.iter().copied().collect();
        while let Some(i) = open.pop_front() {
            let d = from[&i].1;
            let (x, z) = (i as i32 % n, i as i32 / n);
            for (dx, dz) in DIR {
                let (a, b) = (x + dx, z + dz);
                if a < 1 || b < 1 || a >= n - 1 || b >= n - 1 {
                    continue;
                }
                let j = (b * n + a) as usize;
                if from.contains_key(&j) {
                    continue;
                }
                if seen[j] {
                    let mut way = vec![j, i];
                    while from[way.last().expect("two of them")].0 != *way.last().expect("two of them") {
                        way.push(from[way.last().expect("two of them")].0);
                    }
                    return Some(way.into_iter().rev().map(|i| ((self.t.x0 + i as i32 % n) as f32 + 0.5, (self.t.z0 + i as i32 / n) as f32 + 0.5)).collect());
                }
                let free = matches!(self.t.tile.at(j), WILD | GREEN | WALK) && !self.t.wet.at(j) && self.t.hold.at(j) == 0 && (self.t.h2.at(j) - self.t.h2.at(i)).abs() <= 3;
                if free && d < FAR {
                    from.insert(j, (i, d + 1));
                    open.push_back(j);
                }
            }
        }
        None
    }

    /// Streets that something has been built across are joined up again, round it.
    pub(super) fn rejoin(&mut self) {
        for _ in 0..8 {
            let seen = self.reached();
            let n = self.t.n;
            let mut found = vec![false; seen.len()];
            let mut lost: Vec<Vec<usize>> = vec![];
            for i in 0..seen.len() {
                if seen[i] || found[i] || self.t.tile.at(i) != ROAD {
                    continue;
                }
                let (mut all, mut k) = (vec![i], 0);
                found[i] = true;
                while k < all.len() {
                    let (x, z) = (all[k] as i32 % n, all[k] as i32 / n);
                    for (dx, dz) in DIR {
                        let (a, b) = (x + dx, z + dz);
                        if a >= 0 && b >= 0 && a < n && b < n {
                            let j = (b * n + a) as usize;
                            if !found[j] && self.t.tile.at(j) == ROAD {
                                found[j] = true;
                                all.push(j);
                            }
                        }
                    }
                    k += 1;
                }
                if all.len() > 20 {
                    lost.push(all);
                }
            }
            lost.sort_by_key(|v| std::cmp::Reverse(v.len()));
            let mut joined = false;
            for v in &lost {
                let at = |i: usize| (self.t.x0 + i as i32 % n, self.t.z0 + i as i32 / n);
                let from: Vec<(i32, i32)> = v.iter().step_by((v.len() / 5).max(1)).map(|i| at(*i)).filter(|p| self.clear(p.0, p.1, false).is_some()).take(3).collect();
                // (it may only be a step from one end to the other, where a finer search sees nothing but corners)
                let way = self.step_across(v, &seen).or_else(|| from.iter().find_map(|p| self.way_to(*p, 140.0, true, &|x, z| self.i(x, z).is_some_and(|i| seen[i]))));
                if let Some(way) = way {
                    for w in super::streets::simplify(&way, 0.9).windows(2) {
                        if (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1) < 4.0 {
                            // too short to be called a street, and still one has to get across
                            let s = Street { a: [w[0].0, w[0].1], b: [w[1].0, w[1].1], half: 1.6, walk: 0.0, name: 0, rank: 0, sort: 0 };
                            self.pave(&s);
                            self.lanes.push(s);
                        } else {
                            self.street_over(w[0], w[1], 1.6, 0.0, f32::INFINITY);
                        }
                    }
                    joined = true;
                    break;
                }
            }
            if !joined {
                return;
            }
        }
    }

    /// How high the ground lies of itself, whatever has been done to it nearby.
    fn lie(&self, i: usize, x: f32, z: f32) -> f32 {
        match self.t.hold.at(i) {
            0 => self.t.h2.at(i) as f32 * 0.5,
            255 => self.t.h2.at(i) as f32 * 0.5,
            // on the slope between a terrace and the land, part of the way from one to the other
            k => {
                let mut s = 0.0;
                for (a, b) in [(0.0, 0.0), (4.0, 0.0), (-4.0, 0.0), (0.0, 4.0), (0.0, -4.0)] {
                    let (h, w) = self.map.ground(x + a, z + b);
                    s += h.max(w + 1.0) / 5.0;
                }
                let k = k as f32 / 255.0;
                self.t.h2.at(i) as f32 * 0.5 * k + s * (1.0 - k)
            }
        }
    }

    /// Lay some lanes end to end, sloping no more than one can push a barrow up. Returns the ground as it was.
    fn lay(&mut self, lanes: &[Street]) -> Vec<(u32, u8, i16)> {
        let mut was = vec![];
        if lanes.is_empty() {
            return was;
        }
        // the height along it, a metre at a time
        let mut along: Vec<(f32, f32)> = vec![];
        for s in lanes {
            let len = (s.b[0] - s.a[0]).hypot(s.b[1] - s.a[1]).max(0.01);
            along.extend((0..len.ceil() as i32).map(|k| { let t = k as f32 / len; (s.a[0] + (s.b[0] - s.a[0]) * t, s.a[1] + (s.b[1] - s.a[1]) * t) }));
        }
        let mut y: Vec<f32> = along.iter().map(|(x, z)| self.i(x.floor() as i32, z.floor() as i32).map_or(0.0, |i| self.lie(i, *x, *z) * 2.0)).collect();
        let fixed: Vec<bool> = along.iter().map(|(x, z)| self.i(x.floor() as i32, z.floor() as i32).is_some_and(|i| self.t.hold.at(i) == 255)).collect();
        for _ in 0..2 {
            for k in 1..y.len() {
                if !fixed[k] { y[k] = y[k].clamp(y[k - 1] - 0.5, y[k - 1] + 0.5) }
            }
            for k in (0..y.len().saturating_sub(1)).rev() {
                if !fixed[k] { y[k] = y[k].clamp(y[k + 1] - 0.5, y[k + 1] + 0.5) }
            }
        }
        for s in lanes {
            let r = s.half + s.walk + 1.0;
            let cells: Vec<usize> = ((s.a[1].min(s.b[1]) - r) as i32..=(s.a[1].max(s.b[1]) + r) as i32 + 1).flat_map(|z| ((s.a[0].min(s.b[0]) - r) as i32..=(s.a[0].max(s.b[0]) + r) as i32 + 1).map(move |x| (x, z))).filter_map(|(x, z)| self.i(x, z)).collect();
            let old: Vec<(u32, u8, i16)> = cells.iter().map(|i| (*i as u32, self.t.tile.at(*i), self.t.h2.at(*i))).collect();
            self.pave(s);
            for (i, tile, h) in old {
                let i = i as usize;
                if self.t.tile.at(i) == tile {
                    continue;
                }
                was.push((i as u32, tile, h));
                if self.t.hold.at(i) == 255 {
                    continue;
                }
                let (x, z) = ((self.t.x0 + i as i32 % self.t.n) as f32 + 0.5, (self.t.z0 + i as i32 / self.t.n) as f32 + 0.5);
                let k = (0..along.len()).min_by(|a, b| { let d = |k: usize| (along[k].0 - x).powi(2) + (along[k].1 - z).powi(2); d(*a).total_cmp(&d(*b)) });
                if let Some(k) = k {
                    self.t.h2.set(i, y[k].round() as i16);
                }
            }
        }
        was
    }
    fn unlay(&mut self, was: Vec<(u32, u8, i16)>) {
        for (i, tile, h) in was.into_iter().rev() {
            self.t.tile.set(i as usize, tile);
            self.t.h2.set(i as usize, h);
        }
    }

    /// Where a new lane could set out from: the open end of an old one, or somewhere along its side.
    fn set_out(&mut self) -> Option<((f32, f32), (f32, f32), u8)> {
        if self.lanes.is_empty() {
            return None;
        }
        let k = self.r.below(self.lanes.len());
        let s = self.lanes[k];
        let (dx, dz) = (s.b[0] - s.a[0], s.b[1] - s.a[1]);
        let len = dx.hypot(dz);
        if len < 3.0 {
            return None;
        }
        let d = (dx / len, dz / len);
        let ends = |p: [f32; 2]| self.lanes.iter().enumerate().all(|(j, o)| j == k || {
            let (ex, ez) = (o.b[0] - o.a[0], o.b[1] - o.a[1]);
            let t = (((p[0] - o.a[0]) * ex + (p[1] - o.a[1]) * ez) / (ex * ex + ez * ez).max(0.01)).clamp(0.0, 1.0);
            (p[0] - o.a[0] - ex * t).hypot(p[1] - o.a[1] - ez * t) > o.half + 1.5
        });
        if self.r.chance(0.55) {
            if ends(s.b) {
                return Some(((s.b[0], s.b[1]), d, s.name));
            }
            if ends(s.a) {
                return Some(((s.a[0], s.a[1]), (-d.0, -d.1), s.name));
            }
        }
        let t = self.r.range(0.12, 0.88);
        let side = if self.r.chance(0.5) { 1.0 } else { -1.0 };
        Some(((s.a[0] + dx * t, s.a[1] + dz * t), (-d.1 * side, d.0 * side), 0))
    }

    /// Would a lane here run along beside another one with no room for anything between them?
    fn crowds(&self, path: &[(f32, f32)]) -> bool {
        let (mut n, mut close) = (0, 0);
        for w in path.windows(2) {
            let (dx, dz) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let l = dx.hypot(dz).max(0.01);
            let (px, pz) = (-dz / l, dx / l);
            n += 1;
            let m = ((w[0].0 + w[1].0) * 0.5, (w[0].1 + w[1].1) * 0.5);
            let road = |q: f32| self.at((m.0 + px * q).floor() as i32, (m.1 + pz * q).floor() as i32) == ROAD;
            close += (5..=18).any(|q| road(q as f32) || road(-(q as f32))) as i32;
        }
        n == 0 || close * 5 > n * 2
    }

    /// The nearest thing to a name for a part of town that has begun with this.
    fn begin_ward(&mut self, a: u16, x: i32, z: i32, tier: f32) -> Option<(Ward, Vec<u32>)> {
        if self.t.wards.is_empty() || self.t.wards.len() > 60 {
            return None;
        }
        let near = self.t.wards.iter().map(|w| ((w.x - x) as f32).hypot((w.z - z) as f32)).fold(f32::MAX, f32::min);
        let (bx, bz) = Quarter::Homes.block(self.s.culture);
        if near < (bx + bz) * 0.72 {
            return None;
        }
        let kind = match ARCHES[a as usize].cat {
            Cat::Home if tier < 0.9 => Quarter::Slum,
            Cat::Home if tier > 3.1 => Quarter::Villas,
            Cat::Home => Quarter::Homes,
            Cat::Shop => Quarter::Market,
            Cat::Table | Cat::Play => if self.r.chance(0.5) { Quarter::Night } else { Quarter::Market },
            Cat::Faith => Quarter::Faith,
            Cat::Craft | Cat::Works => if self.look_wet(x, z) { Quarter::Harbour } else { Quarter::Works },
            Cat::Farm => Quarter::Edge,
            Cat::Civic if matches!(kin(a), BARRACKS | WATCH_HOUSE | PRISON) => Quarter::Garrison,
            Cat::Civic if matches!(kin(a), SCHOOL | ACADEMY | LIBRARY) => Quarter::College,
            _ => Quarter::Homes,
        };
        let had: Vec<String> = self.t.wards.iter().map(|w| w.name.clone()).collect();
        let name = ward::christen(self.s.culture, kind, self.s.culture, &had, &mut self.r);
        let look = 1 + self.r.below(super::face::families(self.s.culture).len().max(1)) as u8;
        let w = Ward { quarter: name.clone(), name, kind, x, z, tier: tier.clamp(0.0, 4.0), look, culture: self.s.culture, gene: self.t.wards.first().map_or(0, |w| w.gene) };
        // whatever is nearer to it than to anybody else, and has nothing on it yet
        let m = ward::across(&self.t);
        let mut own = vec![];
        for b in 0..m {
            for q in 0..m {
                let (cx, cz) = (self.t.x0 + q * ward::FINE + ward::FINE / 2, self.t.z0 + b * ward::FINE + ward::FINE / 2);
                let d = ((cx - x) as f32).hypot((cz - z) as f32);
                if d < 90.0 && self.t.wards.iter().all(|w| ((w.x - cx) as f32).hypot((w.z - cz) as f32) > d) && self.i(cx, cz).is_some_and(|i| self.open(self.t.tile.at(i))) {
                    own.push((b * m + q) as u32);
                }
            }
        }
        Some((w, own))
    }
    fn look_wet(&self, x: i32, z: i32) -> bool {
        (0..16).any(|k| { let t = k as f32 * 0.3927; self.i(x + (t.cos() * 26.0) as i32, z + (t.sin() * 26.0) as i32).is_some_and(|i| self.t.wet.at(i)) })
    }

    /// Lamps and odds and ends along a new lane.
    fn furnish_lanes(&mut self, lanes: &[Street]) {
        let modern = matches!(self.s.culture, METRO | KURO);
        let mut walked = self.r.range(0.0, 8.0);
        for s in lanes {
            let (dx, dz) = (s.b[0] - s.a[0], s.b[1] - s.a[1]);
            let len = dx.hypot(dz).max(0.01);
            let (ux, uz) = (dx / len, dz / len);
            let edge = s.half + 0.8;
            let mut t = 0.0;
            while t < len {
                walked += 1.0;
                if walked >= 8.0 {
                    walked = 0.0;
                    let k = self.r.below(5);
                    let (x, z) = (s.a[0] + ux * t - uz * edge, s.a[1] + uz * t + ux * edge);
                    let tile = self.at(x.floor() as i32, z.floor() as i32);
                    let free = (tile == WALK || self.open(tile)) && self.t.kit.iter().all(|q| (q.1 - x).abs() + (q.2 - z).abs() > 5.0);
                    if free && k < 4 {
                        let face = if ux.abs() > uz.abs() { 2.0 } else { 3.0 };
                        let item = if k < 2 { p::STREET_LAMP } else { let v = town::kerbside(self.quarter(x, z), modern); v[self.r.below(v.len())] };
                        self.t.kit.push((item, x, z, face));
                        super::lately::relight(&mut self.t, usize::MAX);
                    }
                }
                t += 1.0;
            }
        }
    }
}

fn middle_of(f: &Front) -> (f32, f32) {
    if f.0 % 2 == 0 { ((f.2 + f.3) as f32 * 0.5, f.1 as f32) } else { (f.1 as f32, (f.2 + f.3) as f32 * 0.5) }
}

/// Everything that is different between a town and a plan made from it.
fn difference(t: &Town, p: Planner) -> Growth {
    let n = t.tile.len();
    let q = p.t;
    let cells = (0..n)
        .filter(|i| t.tile.at(*i) != q.tile.at(*i) || t.h2.at(*i) != q.h2.at(*i) || t.hold.at(*i) != q.hold.at(*i) || t.wet.at(*i) != q.wet.at(*i))
        .map(|i| (i as u32, q.tile.at(i), q.h2.at(i), q.hold.at(i), q.wet.at(i)))
        .collect();
    Growth {
        lots: q.lots.iter().skip(t.lots.len()).cloned().map(|l| Lot { plot: LATER, ..l }).collect(),
        lanes: p.lanes[t.streets.len().min(p.lanes.len())..].to_vec(),
        kit: q.kit.iter().skip(t.kit.len()).copied().collect(),
        trees: q.trees.iter().skip(t.trees.len()).copied().collect(),
        ways: q.ways.iter().skip(t.ways.len()).cloned().collect(),
        ward: None,
        cells,
    }
}

/// The ground whose tiles are not what they were, for feathering.
fn built(t: &Town, p: &Planner) -> Vec<usize> {
    (0..t.tile.len()).filter(|i| t.tile.at(*i) != p.t.tile.at(*i) && p.t.tile.at(*i) != WILD).collect()
}

/// Somewhere to put one of these: a few places, each with what there is to notice about it. `s` is the
/// settlement as it is now, not as it was when the story began.
pub fn drafts(map: &Map, s: &Settlement, t: &Town, a: u16, hint: &Hint, seed: u64) -> Vec<Draft> {
    let q = &ARCHES[a as usize];
    let mut p = Planner::again(map, s, t, seed);
    let taken = |x: i32, z: i32| (hint.barred)(x, z) || (hint.road)(x, z);
    let site = q.own.map(|o| o.site);
    let quay = kin(a) == WHARF || site == Some(Site::Quay);
    let shore = quay || matches!(kin(a), BOATYARD | FISHERY | LIGHTHOUSE) || site == Some(Site::Shore);
    if shore || site == Some(Site::Height) {
        let there = if shore { p.by_water(a, quay, kin(a) == LIGHTHOUSE) } else { p.on_a_height(a) };
        let last = p.t.lots.last().filter(|_| there).map(|l| (l.order, l.stand));
        let Some((order, stand)) = last else { return vec![] };
        let (w, d) = stand.span();
        if (stand.z..stand.z + d).step_by(3).any(|z| (stand.x..stand.x + w).step_by(3).any(|x| taken(x, z))) {
            return vec![];
        }
        let new = p.lanes[t.streets.len()..].to_vec();
        let x = p.look_round(&order, &stand, &new, hint.pull);
        let b = built(t, &p);
        p.feather(b);
        return vec![Draft { order, stand, lanes: vec![], name: 0, front: None, x, whole: Some(Box::new(difference(t, p))) }];
    }
    let zone = Planner::zone(a);
    let limit = t.radius + if zone == 4 { 30.0 } else { 22.0 };
    let mut out: Vec<Draft> = vec![];
    let clear = |s: &Stand| { let (w, d) = s.span(); !(s.z..s.z + d).step_by(2).any(|z| (s.x..s.x + w).step_by(2).any(|x| taken(x, z))) };
    let apart = |out: &[Draft], s: &Stand| out.iter().all(|o| (o.stand.x - s.x).abs() + (o.stand.z - s.z).abs() > 13);
    // ---- along the streets there are
    let fronts = p.fronts();
    let mut order: Vec<(f32, usize)> = (0..fronts.len()).map(|i| (p.from_afar(a, zone, &fronts[i]), i)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, i) in order.into_iter().take(90) {
        if out.len() >= hint.most {
            break;
        }
        let (f, line, u0, u1, reach, _) = fronts[i];
        let (mx, mz) = middle_of(&fronts[i]);
        let tier = hint.tier.unwrap_or_else(|| t.tier_of(mx as i32, mz as i32)) + p.r.range(-0.35, 0.35);
        let o = p.order_at(a, tier, mx, mz);
        let w = plan::footprint(&o).0;
        let (from, to) = (u0 - 2, (u1 + 2 - w).max(u0 - 2));
        let start = p.r.int(from, to);
        let hit = (start..=to).chain(from..start).step_by(3).find_map(|u| p.fit(&o, f, u, line, reach, limit).map(|v| (u, v)));
        if let Some((u, (stand, front))) = hit.filter(|h| clear(&h.1 .0) && apart(&out, &h.1 .0)) {
            let x = p.look_round(&o, &stand, &[], hint.pull);
            out.push(Draft { order: o, stand, lanes: vec![], name: 0, front: Some((f, line, u, front)), x, whole: None });
        }
    }
    // ---- and along lanes that nobody has worn yet
    let [_, side, lane] = p.widths();
    let mut new = 0;
    for _ in 0..44 {
        if new >= 1 + hint.most / 3 {
            break;
        }
        let Some((from, dir, name)) = p.set_out() else { continue };
        let (half, walk) = if zone >= 3 || p.r.chance(0.4) { lane } else { side };
        let len = p.r.range(22.0, 46.0);
        let path = p.feel(from, dir, len, half);
        if path.len() < 4 || p.crowds(&path[1..]) || path.iter().any(|q| (hint.barred)(q.0 as i32, q.1 as i32)) || path.iter().any(|q| p.dist(q.0, q.1) > limit) {
            continue;
        }
        let bits: Vec<Street> = path.windows(2).map(|w| Street { a: [w[0].0, w[0].1], b: [w[1].0, w[1].1], half, walk, name: 0, rank: 0, sort: 0 }).collect();
        let was = p.lay(&bits);
        let mut found = None;
        let mut fr = p.fronts_of(&bits);
        p.r.shuffle(&mut fr);
        for (f, line, u0, u1, reach, d) in fr {
            let (mx, mz) = middle_of(&(f, line, u0, u1, reach, d));
            let tier = hint.tier.unwrap_or_else(|| t.tier_of(mx as i32, mz as i32)) + p.r.range(-0.35, 0.35);
            let o = p.order_at(a, tier, mx, mz);
            let w = plan::footprint(&o).0;
            if let Some((u, (stand, front))) = ((u0 + u1) / 2 - w..=(u0 + u1) / 2).step_by(2).find_map(|u| p.fit(&o, f, u, line, reach, limit + 12.0).map(|v| (u, v))).filter(|h| clear(&h.1 .0)) {
                found = Some((o, stand, (f, line, u, front)));
                break;
            }
        }
        if let Some((o, stand, front)) = found.filter(|f| apart(&out, &f.1)) {
            let x = p.look_round(&o, &stand, &bits, hint.pull);
            out.push(Draft { order: o, stand, lanes: bits, name, front: Some(front), x, whole: None });
            new += 1;
        }
        p.unlay(was);
    }
    // ---- and if every street is full, wherever there is ground at all, at the end of a path between the houses
    if out.len() < 2 {
        let k = (t.radius + 14.0) as i32;
        let mut spots: Vec<(f32, Order, Stand)> = vec![];
        for _ in 0..500 {
            let f = p.r.below(4);
            let (x, z) = (s.x + p.r.int(-k, k), s.z + p.r.int(-k, k));
            let o = p.order_at(a, hint.tier.unwrap_or_else(|| t.tier_of(x, z)), x as f32, z as f32);
            let (w, d) = plan::footprint(&o);
            let stand = Stand { x, y: 0, z, rot: f as u8, w, d };
            let (sw, sd) = stand.span();
            let (mut lo, mut hi, mut ok) = (i16::MAX, i16::MIN, true);
            'ground: for b in (-1..=sd).step_by(3).chain([sd]) {
                for q in (-1..=sw).step_by(3).chain([sw]) {
                    let Some(i) = p.i(x + q, z + b).filter(|i| p.open(p.t.tile.at(*i)) && !p.t.wet.at(*i)) else { ok = false; break 'ground };
                    lo = lo.min(p.t.h2.at(i));
                    hi = hi.max(p.t.h2.at(i));
                }
            }
            if ok && hi - lo <= 20 && clear(&stand) && p.vacant(&stand, |t| matches!(t, WILD | GREEN)) {
                let near = p.dist((x + sw / 2) as f32, (z + sd / 2) as f32);
                spots.push((near + (hi - lo) as f32 * 2.0, o, Stand { y: (lo as i32 + hi as i32).div_euclid(4), ..stand }));
            }
        }
        spots.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, o, mut stand) in spots.into_iter().take(40) {
            if out.len() >= 3 {
                break;
            }
            if !apart(&out, &stand) {
                continue;
            }
            let (sw, sd) = stand.span();
            let (dx, dz) = DIR[stand.rot as usize];
            let door = (stand.x + sw / 2 + dx * (sw / 2 + 2), stand.z + sd / 2 + dz * (sd / 2 + 2));
            // (the ground it will stand on is not to be walked across to get to it)
            let held: Vec<(u32, u8, i16)> = (stand.z..stand.z + sd).flat_map(|b| (stand.x..stand.x + sw).map(move |q| (q, b))).filter_map(|(q, b)| p.i(q, b)).map(|i| (i as u32, p.t.tile.at(i), p.t.h2.at(i))).collect();
            held.iter().for_each(|c| p.t.tile.set(c.0 as usize, LOT));
            let way = p.way_between(door, 110.0);
            if let Some(way) = way.filter(|w| w.len() > 1 && w.iter().step_by(3).all(|q| !(hint.barred)(q.0 as i32, q.1 as i32))) {
                let line = super::streets::simplify(&way, 0.8);
                let bits: Vec<Street> = line.windows(2).map(|w| Street { a: [w[0].0, w[0].1], b: [w[1].0, w[1].1], half: 1.2, walk: 0.0, name: 0, rank: 0, sort: 0 }).collect();
                let was = p.lay(&bits);
                if let Some(i) = p.i(door.0, door.1) {
                    stand.y = (p.t.h2.at(i) as i32).div_euclid(2);
                }
                p.unlay(was);
                let x = p.look_round(&o, &stand, &bits, hint.pull);
                out.push(Draft { order: o, stand, lanes: bits, name: 0, front: None, x, whole: None });
            }
            p.unlay(held);
        }
    }
    out
}

/// Work out everything that taking up a draft means for the town. Nothing, if somebody has got there first.
pub fn carry_out(map: &Map, s: &Settlement, t: &Town, d: &Draft, seed: u64) -> Option<Growth> {
    if let Some(g) = &d.whole {
        return Some((**g).clone());
    }
    let mut p = Planner::again(map, s, t, seed);
    let (w, dd) = d.stand.span();
    let (cx, cz) = (d.stand.x + w / 2, d.stand.z + dd / 2);
    let tier = d.order.tier as f32;
    let ward = if d.lanes.is_empty() { None } else { p.begin_ward(d.order.arch, cx, cz, tier) };
    let mut lanes = d.lanes.clone();
    if !lanes.is_empty() {
        // it goes by the old name if it goes on from an old street, and by a new one if it is long enough to need it
        let len: f32 = lanes.iter().map(|q| (q.b[0] - q.a[0]).hypot(q.b[1] - q.a[1])).sum();
        let mut name = d.name;
        if name == 0 && len > 26.0 && t.ways.len() < 250 {
            p.t.ways.push(names::street(s.culture, false, &mut p.r));
            name = p.t.ways.len() as u8;
        }
        lanes.iter_mut().for_each(|q| q.name = name);
        p.lay(&lanes);
        p.lanes.extend(lanes.iter().copied());
    }
    let free = (d.stand.z..d.stand.z + dd).all(|z| (d.stand.x..d.stand.x + w).all(|x| p.i(x, z).is_some_and(|i| p.open(p.t.tile.at(i)) && !p.t.wet.at(i))));
    if !free {
        return None;
    }
    if let Some((f, line, u, front)) = d.front {
        p.pave_gap(f, u, line, d.stand.w, front);
    }
    p.claim(&d.order, d.stand);
    if d.front.is_none() {
        // from the end of the path along the front of it to wherever the door turned out to be
        let (dx, dz) = DIR[d.stand.rot as usize];
        let end = (cx + dx * (w / 2 + 2), cz + dz * (dd / 2 + 2));
        let e = p.t.lots.last().map_or(end, |l| (l.entry[0], l.entry[2]));
        let y = p.i(end.0, end.1).map_or(0, |i| p.t.h2.at(i));
        let (a, b) = if dx == 0 { (e.0.min(end.0), e.0.max(end.0)) } else { (e.1.min(end.1), e.1.max(end.1)) };
        for u in a - 1..=b + 1 {
            for k in 1..=2 {
                let c = if dx == 0 { (u, cz + dz * (dd / 2 + k)) } else { (cx + dx * (w / 2 + k), u) };
                if let Some(i) = p.i(c.0, c.1).filter(|i| p.open(p.t.tile.at(*i)) && !p.t.wet.at(*i)) {
                    p.t.tile.set(i, WALK);
                    p.t.h2.set(i, y);
                }
            }
        }
        for (x, z) in [(e.0, e.1), (e.0 + dx, e.1 + dz)] {
            if let Some(i) = p.i(x, z).filter(|i| p.open(p.t.tile.at(*i))) {
                p.t.tile.set(i, WALK);
                p.t.h2.set(i, y);
            }
        }
    }
    p.furnish_lanes(&lanes);
    let b = built(t, &p);
    p.feather(b);
    let mut g = difference(t, p);
    g.ward = ward;
    Some(g)
}

/// The same town on a larger sheet, now that it is a larger town. `s.kind` says what it has become.
pub fn enlarge(map: &Map, s: &Settlement, t: &Town) -> Town {
    let mut rad = town::radius(s, &map.set).max(t.radius + 24.0);
    // (the chart of neighbourhoods is in steps of a few metres, and has to stay in step)
    while ((rad as i32 + 36) - t.n / 2) % ward::FINE != 0 {
        rad += 1.0;
    }
    let n = (rad as i32 + 36) * 2 + 1;
    let cells = (n * n) as usize;
    let fresh = Town {
        kind: s.kind, wealth: s.wealth, x0: s.x - n / 2, z0: s.z - n / 2, n, radius: rad,
        tile: Field::all(WILD, cells), h2: Field::all(0, cells), hold: Field::all(0, cells), wet: Field::all(false, cells),
        ..t.clone()
    };
    let mut p = Planner { map, s, t: fresh, r: Rng::new(hash(t.seed, &[n as i64])), good: (1.0, 0.0), squares: vec![], lanes: vec![], later: true, marked: false };
    p.survey();
    let off = n / 2 - t.n / 2;
    for z in 0..t.n {
        for x in 0..t.n {
            let (i, j) = ((z * t.n + x) as usize, ((z + off) * n + x + off) as usize);
            p.t.tile.set(j, t.tile.at(i));
            p.t.hold.set(j, t.hold.at(i));
            p.t.wet.set(j, t.wet.at(i));
            if t.hold.at(i) > 0 {
                p.t.h2.set(j, t.h2.at(i));
            }
        }
    }
    if s.kind != Kind::Hamlet && p.t.wards.is_empty() {
        // what was the whole village is the old middle of town now
        let had = vec![];
        let name = ward::christen(s.culture, Quarter::Heart, s.culture, &had, &mut p.r);
        p.t.wards.push(Ward { quarter: name.clone(), name, kind: Quarter::Heart, x: s.x, z: s.z, tier: t.wealth, look: 0, culture: s.culture, gene: 0 });
    }
    let chart = ward::chart(&p.t);
    let m = ward::across(&p.t);
    for k in 0..chart.len() as i32 {
        let (x, z) = (p.t.x0 + k % m * ward::FINE + ward::FINE / 2, p.t.z0 + k / m * ward::FINE + ward::FINE / 2);
        if let Some(w) = t.ward_ix(x, z) {
            chart.set(k as usize, w as u8);
        }
    }
    p.t.chart = chart;
    p.t
}

/// The first map of a place that has only just been thought of: a ring trodden round a fire, a way out, and
/// somewhere to put the tents.
pub fn plan_camp(map: &Map, s: &Settlement, ways: &[(f32, f32)]) -> Town {
    let rad = town::radius(s, &map.set);
    let n = (rad as i32 + 36) * 2 + 1;
    let cells = (n * n) as usize;
    let t = Town {
        place: s.id, culture: s.culture, wealth: s.wealth, kind: s.kind, x0: s.x - n / 2, z0: s.z - n / 2, n, tile: Field::all(WILD, cells), h2: Field::all(0, cells),
        hold: Field::all(0, cells), wet: Field::all(false, cells), lots: Default::default(), streets: Default::default(), kit: Default::default(), trees: Default::default(),
        radius: rad, seed: s.seed, wards: Default::default(), chart: Field::all(0, 0), ways: Default::default(), runs: Default::default(),
    };
    let mut p = Planner { map, s, t, r: Rng::new(s.seed), good: (1.0, 0.0), squares: vec![], lanes: vec![], later: false, marked: false };
    p.survey();
    let r = 6;
    for z in -r..=r {
        for x in -r..=r {
            if x * x + z * z <= r * r + 2 {
                if let Some(i) = p.i(s.x + x, s.z + z) {
                    p.t.tile.set(i, PLAZA_T);
                }
            }
        }
    }
    p.squares.push((s.x, s.z, r));
    let [_, _, lane] = p.widths();
    let out: Vec<(f32, f32)> = if ways.is_empty() { vec![(1.0, 0.0)] } else { ways.iter().take(2).copied().collect() };
    for d in out {
        let path = p.feel((s.x as f32 + d.0 * 5.0, s.z as f32 + d.1 * 5.0), if matches!(s.culture, METRO | KURO | YUKI | OSSU) { town::axis(d) } else { d }, 34.0, lane.0);
        if path.len() > 2 {
            let bits: Vec<Street> = path.windows(2).map(|w| Street { a: [w[0].0, w[0].1], b: [w[1].0, w[1].1], half: lane.0, walk: 0.0, name: 0, rank: 0, sort: 0 }).collect();
            p.lay(&bits);
            p.lanes.extend(bits);
        }
    }
    // the tents, and the well there is going to be
    let camp = p.order(CAMP, 0.0);
    let fronts = p.fronts();
    'put: for (f, line, u0, u1, reach, _) in &fronts {
        for u in (u0 - 6..=u1 + 6).step_by(2) {
            if p.place(&camp, *f, u, *line, *reach, rad).is_some() {
                break 'put;
            }
        }
    }
    let well = p.order(if matches!(s.culture, METRO | KURO) { MONUMENT } else { WELLHOUSE }, s.wealth);
    let (w, d) = plan::footprint(&well);
    let y = (p.i(s.x, s.z).map_or(160, |i| p.t.h2.at(i)) as i32).div_euclid(2);
    p.claim(&well, Stand { x: s.x - w / 2, y, z: s.z - d / 2, rot: 2, w, d });
    let b: Vec<usize> = (0..p.t.tile.len()).filter(|i| p.t.tile.at(*i) != WILD).collect();
    p.feather(b);
    let lots = std::mem::take(&mut p.t.lots);
    p.t.lots = lots.iter().cloned().map(|l| Lot { plot: LATER, ..l }).collect();
    p.t.streets = p.lanes.into();
    p.t
}

/// Is the sea near enough to smell?
pub fn shore(map: &Map, x: i32, z: i32) -> bool {
    use crate::world::map::SEA;
    let (cx, cz) = (x >> 5, z >> 5);
    (-4..=4).any(|b| (-4..=4).any(|a| { let (p, q) = (cx + a, cz + b); (0..map.side).contains(&p) && (0..map.side).contains(&q) && map.h[map.ix(p, q)] < SEA }))
}

/// Is there room here for a village: dry, level enough, and nobody else's? How good a place it is, or nothing.
pub fn room_for_more(map: &Map, x: i32, z: i32) -> Option<f32> {
    let (mut lo, mut hi, mut wet, mut n) = (f32::MAX, f32::MIN, 0.0, 0.0);
    for b in -3..=3 {
        for a in -3..=3 {
            let (h, w) = map.ground((x + a * 14) as f32, (z + b * 14) as f32);
            n += 1.0;
            if w > 0.0 && h < w {
                wet += 1.0;
                continue;
            }
            lo = lo.min(h);
            hi = hi.max(h);
        }
    }
    if wet / n > 0.3 || hi - lo > 26.0 || map.ground(x as f32, z as f32).0 < map.ground(x as f32, z as f32).1 {
        return None;
    }
    let far = DIR.iter().flat_map(|(dx, dz)| (3..9).map(move |k| (x + dx * k * 16, z + dz * k * 16))).any(|(a, b)| { let (h, w) = map.ground(a as f32, b as f32); w > 0.0 && h < w });
    Some(1.0 - (hi - lo) / 40.0 + if far { 0.35 } else { 0.0 } - wet / n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::history::NOW;
    use crate::life::society::tests::world;
    use crate::world::gen::Generator;

    /// A village, a harbour, a gridded town and a walled city each find room for more, and what they do about it
    /// fits what is there.
    #[test]
    fn there_is_always_room_for_one_more() {
        let s = world(5);
        let land = s.land.clone();
        let mut made = 0;
        for (kind, c) in [(Kind::Hamlet, HEARTH), (Kind::Village, HEARTH), (Kind::Village, YUKI), (Kind::Village, OSSU), (Kind::Town, METRO), (Kind::Town, SALT), (Kind::Town, DEEP), (Kind::Capital, GRAU), (Kind::Capital, KURO), (Kind::Capital, CROWN)] {
            let Some(p) = land.history.places.iter().find(|p| p.kind == kind && p.culture == c && p.ended.is_none()) else { continue };
            {
                // (how much of its street can be walked to from the square at all)
                let t = &land.towns[p.id as usize];
                let all = (0..t.tile.len()).filter(|i| t.tile.at(*i) == ROAD).count();
                let (mut seen, mut open) = (rustc_hash::FxHashSet::default(), vec![(p.x, p.z)]);
                (-24..=24).for_each(|k| open.extend([(p.x + k, p.z - 24 + k.abs() % 9), (p.x + k, p.z), (p.x, p.z + k)]));
                // (where there is a green in the middle, or a fort, from the street round it)
                if t.laid() { open.extend((0..t.n * t.n).filter(|i| t.tile.at(*i as usize) == ROAD).map(|i| (t.x0 + i % t.n, t.z0 + i / t.n)).min_by_key(|q| (q.0 - p.x).pow(2) + (q.1 - p.z).pow(2))); }
                let mut n = 0;
                while let Some(q) = open.pop() {
                    if !matches!(t.tile_at(q.0, q.1), ROAD | WALK | PLAZA_T) || !seen.insert(q) {
                        continue;
                    }
                    n += (t.tile_at(q.0, q.1) == ROAD) as usize;
                    open.extend(DIR.iter().map(|(dx, dz)| (q.0 + dx, q.1 + dz)));
                }
                let part = n as f32 / all.max(1) as f32;
                eprintln!("{}: {:.0}% of its streets", p.name, part * 100.0);
                assert!(part > 0.9, "whole streets of {} cannot be got to", p.name);
            }
            for a in [COTTAGE, ROW_HOUSE, BAKERY, FIELD, SMITHY, SCHOOL].into_iter().filter(|a| builds(c, *a)) {
                let t = land.towns[p.id as usize].clone();
                let seed = 7 + a as u64;
                let v = drafts(&land.map, p, &t, a, &Hint { pull: &[], barred: &|_, _| false, road: &|_, _| false, tier: None, most: 6 }, seed);
                // a town that is full thinks of itself as a larger one, and looks again
                let (t, v) = if v.is_empty() {
                    land.enlarge(p);
                    let t = land.towns[p.id as usize].clone();
                    let v = drafts(&land.map, p, &t, a, &Hint { pull: &[], barred: &|_, _| false, road: &|_, _| false, tier: None, most: 6 }, seed);
                    (t, v)
                } else {
                    (t, v)
                };
                assert!(!v.is_empty(), "no room for a {} in {}", ARCHES[a as usize].name, p.name);
                assert!(v.iter().all(|d| d.x.iter().all(|x| (0.0..=1.0).contains(x))), "{:?}", v[0].x);
                let d = v.iter().max_by(|a, b| a.lanes.len().cmp(&b.lanes.len())).expect("some");
                let (lots, streets) = (t.lots.len(), t.streets.len());
                // what one could already walk to from the square, and what there was of street at all
                let was: Vec<bool> = (0..t.tile.len()).map(|i| matches!(t.tile.at(i), ROAD | PLAZA_T)).collect();
                let old = |x: i32, z: i32| t.ix(x, z).is_some_and(|i| was[i]);
                let k = land.take_up(p, d, seed).expect("nobody else is building");
                made += 1;
                assert!(k as usize == lots && t.lots.len() == lots + 1 && t.streets.len() == streets + d.lanes.len());
                let l = &t.lots[k as usize];
                assert!(l.plot == LATER && !land.stands((p.id, k)), "it is only drawn");
                // on ground of its own, dry, and level
                let (w, dd) = l.stand.span();
                for (j, o) in t.lots.iter().enumerate().filter(|(j, o)| *j != k as usize && (o.plot == 0 || o.plot == LATER)) {
                    let (ow, od) = o.stand.span();
                    assert!(l.stand.x + w <= o.stand.x || o.stand.x + ow <= l.stand.x || l.stand.z + dd <= o.stand.z || o.stand.z + od <= l.stand.z, "on top of number {j} in {}", p.name);
                }
                for z in l.stand.z..l.stand.z + dd {
                    for x in l.stand.x..l.stand.x + w {
                        let i = t.ix(x, z).expect("on the map");
                        assert!(t.tile.at(i) == LOT && !t.wet.at(i) && t.hold.at(i) == 255 && t.h2.at(i) as i32 == l.stand.y * 2);
                    }
                }
                // and one can get to it: from the door along ground that is somebody's street, to one that was there
                let mut seen = rustc_hash::FxHashSet::default();
                // (out through the front garden, if there is one)
                let (gx, gz) = DIR[l.stand.rot as usize];
                let mut e = (l.entry[0], l.entry[2]);
                while e.0 >= l.stand.x && e.1 >= l.stand.z && e.0 < l.stand.x + w && e.1 < l.stand.z + dd {
                    e = (e.0 + gx, e.1 + gz);
                }
                let mut open = vec![e, (e.0 + gx, e.1 + gz)];
                let mut there = false;
                while let Some(q) = open.pop() {
                    if old(q.0, q.1) {
                        there = true;
                        break;
                    }
                    if !matches!(t.tile_at(q.0, q.1), ROAD | WALK | PLAZA_T) || !seen.insert(q) {
                        continue;
                    }
                    open.extend(DIR.iter().map(|(dx, dz)| (q.0 + dx, q.1 + dz)));
                }
                if !there && kind != Kind::Capital {
                    let mut m = String::new();
                    for z in l.stand.z - 9..l.stand.z + dd + 9 {
                        for x in l.stand.x - 46..l.stand.x + w + 30 {
                            m.push(if (x, z) == (l.entry[0], l.entry[2]) { 'E' } else if seen.contains(&(x, z)) { '+' } else { match t.tile_at(x, z) { ROAD => '.', WALK => ',', PLAZA_T => 'o', LOT => if x >= l.stand.x && z >= l.stand.z && x < l.stand.x + w && z < l.stand.z + dd { '@' } else { '#' }, _ => if t.ix(x, z).is_some_and(|i| t.wet.at(i)) { '~' } else { ' ' } } });
                        }
                        m.push('\n');
                    }
                    eprintln!("{m}{:?}, door {e:?}, square {:?}, lanes {:?}", l.stand, (p.x, p.z), d.lanes);
                }
                assert!(there || kind == Kind::Capital, "nobody could walk to the new {} in {}", ARCHES[a as usize].name, p.name);
                // no lane climbs like a ladder
                for q in &d.lanes {
                    let h = |p: [f32; 2]| t.h2.at(t.ix(p[0] as i32, p[1] as i32).expect("on the map")) as f32 * 0.5;
                    let len = (q.a[0] - q.b[0]).hypot(q.a[1] - q.b[1]);
                    assert!((h(q.a) - h(q.b)).abs() <= len * 0.6 + 1.0, "a lane in {} goes up {} in {len}", p.name, (h(q.a) - h(q.b)).abs());
                }
            }
        }
        eprintln!("{made} new lots");
        assert!(made > 35);
    }

    #[test]
    fn a_larger_map_of_the_same_place() {
        let s = world(5);
        let land = s.land.clone();
        for kind in [Kind::Hamlet, Kind::Village, Kind::Town] {
            let p = land.history.places.iter().filter(|p| p.kind == kind && p.ended.is_none()).nth(3).expect("one of them").clone();
            let old = land.towns[p.id as usize].clone();
            land.enlarge(&Settlement { kind: match kind { Kind::Hamlet => Kind::Village, _ => Kind::Town }, ..p.clone() });
            let new = land.towns[p.id as usize].clone();
            assert!(new.n > old.n && new.lots.len() == old.lots.len() && new.streets.len() == old.streets.len());
            for z in old.z0..old.z0 + old.n {
                for x in old.x0..old.x0 + old.n {
                    let (i, j) = (old.ix(x, z).expect("in"), new.ix(x, z).expect("in"));
                    assert!(old.tile.at(i) == new.tile.at(j) && old.hold.at(i) == new.hold.at(j) && old.wet.at(i) == new.wet.at(j));
                    assert!(old.hold.at(i) == 0 || old.h2.at(i) == new.h2.at(j));
                    assert!(old.wards.is_empty() || old.ward_ix(x, z) == new.ward_ix(x, z), "it has changed neighbourhoods");
                }
            }
            assert_eq!(land.town_at(p.x, p.z).map(|t| t.n), Some(new.n));
        }
    }

    /// Out in the country with nobody about: a ring, a fire, and room to put up the tents.
    #[test]
    fn a_place_that_was_not_there() {
        let s = world(5);
        let land = s.land.clone();
        let from = land.history.places.iter().find(|p| p.kind == Kind::Village && p.culture == HEARTH).expect("a village").clone();
        let mut r = Rng::new(9);
        let at = (0..4000)
            .map(|_| (from.x + r.int(-2500, 2500), from.z + r.int(-2500, 2500)))
            .find(|(x, z)| room_for_more(&land.map, *x, *z).is_some_and(|v| v > 0.6) && land.history.places.iter().all(|p| (p.x - x).abs().max((p.z - z).abs()) > 420))
            .expect("somewhere nobody has been");
        let n = land.towns.len();
        let id = land.found(Settlement { id: 0, name: "Newstead".into(), kind: Kind::Hamlet, x: at.0, z: at.1, founded: NOW, people: 8, wealth: 1.0, seed: 77, purpose: String::new(), parent: Some(from.id), ..from.clone() });
        assert!(id as usize == n && land.towns.len() == n + 1 && land.history.places.len() == n + 1);
        let t = land.towns[n].clone();
        assert!(t.lots.iter().any(|l| l.order.arch == CAMP) && (0..t.lots.len()).all(|k| !land.stands((id, k as u16))));
        assert!(land.town_at(at.0, at.1).is_some_and(|q| q.place == id), "it is on the map");
        // the ground there is made as the new map says, and nothing stands on it yet
        let g = Generator { map: land.map.clone(), over: Some(land.clone()) };
        let c = g.column(at.0 >> 5, at.1 >> 5);
        assert_eq!((c.cx, c.cz), (at.0 >> 5, at.1 >> 5));
        // and then a road is brought to it, a stretch at a time
        let door = land.map.ix(at.0 / 32, at.1 / 32);
        let line = land.roads.line(&land.map, land.roads.door(from.id as usize), door).expect("a way there");
        let v = land.roads.stretches(&land.map, &line, 1.4, HEARTH);
        let links = land.roads.links.len();
        for l in &v {
            assert!((l.ya - l.yb).abs() < 14.0);
            assert!(land.pave(*l));
            assert!(!land.pave(*l), "it is there already");
        }
        assert_eq!(land.roads.links.len(), links + v.len());
        assert!(land.roads.joined(land.roads.door(from.id as usize), door));
        assert!(land.roads.route(land.roads.door(from.id as usize), door).is_some());
        // and all of that survives being written down
        let b = crate::civ::atlas::write(&crate::civ::atlas::Survey::of(&land)).expect("written");
        let (towns, roads) = crate::civ::atlas::read(&b).expect("read");
        assert!(towns.len() == n + 1 && towns[n].lots.iter().all(|l| l.plot == LATER));
        assert_eq!(roads.expect("roads").0.len(), links + v.len());
    }
}
