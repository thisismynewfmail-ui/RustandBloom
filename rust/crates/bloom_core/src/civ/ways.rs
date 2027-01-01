//! Nobody lives in a room without a way in.
//!
//! A finished drawing is walked through from the street, by the same rules people walk the
//! world by. Whatever cannot be reached gets the cheapest way in there is: a lamp taken down
//! from over a stair, a chair moved aside, a doorway cut through a partition, a ladder where
//! a floor was left without one.

use super::canvas::*;
use crate::life::space::{leaves, prop_box, shaft, step, surface, Legs, Span, BODY, CLIMB, FURN};
use crate::world::block::*;
use crate::world::chunk::HEIGHT;
use crate::world::props::{self, Prop, Use};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

const LEGS: Legs = Legs { tall: 1.7, swim: false, crawl: true, jump: true, arms: true, drop: 1.2, key: true, keys: [[0; 4]; 4], haul: 1.15, stairs: true, rungs: true, squeeze: false, scout: false };
const NEVER: f32 = 1e6;
const CORNERS: [(i32, i32); 4] = [(1, -1), (1, 1), (-1, 1), (-1, -1)];

/// What is really there: open air over the ground, earth beneath it.
fn real(c: &Canvas, x: i32, y: i32, z: i32) -> State {
    match c.get(x, y, z) {
        KEEP if y <= 0 => STONE,
        KEEP => AIR,
        s => s,
    }
}

/// Every surface of a drawing, and which of them somebody coming in from the street gets to.
pub(super) struct Walk {
    w: i32,
    d: i32,
    below: i32,
    start: Vec<u32>,
    v: Vec<Span>,
    seen: Vec<bool>,
}
impl Walk {
    pub(super) fn of(c: &Canvas) -> Walk {
        Walk::by(c, &LEGS)
    }
    /// The same on somebody else's legs.
    pub(super) fn by(c: &Canvas, legs: &Legs) -> Walk {
        Walk::among(c, legs, &[])
    }
    /// The same, and boxes stand about in it that nobody walks through: machines.
    pub(super) fn among(c: &Canvas, legs: &Legs, more: &[[f32; 6]]) -> Walk {
        Walk::scan(c, legs, more, None)
    }
    /// The same drawing after something small has been done to it: only those shafts are looked at again in which anything can be different.
    fn again(&self, c: &Canvas, changed: &[bool]) -> Walk {
        Walk::scan(c, &LEGS, &[], Some((self, changed)))
    }
    fn scan(c: &Canvas, legs: &Legs, more: &[[f32; 6]], old: Option<(&Walk, &[bool])>) -> Walk {
        let row = (c.w * c.d) as usize;
        let stale = |i: usize| old.is_none_or(|o| o.1[i]);
        // (over the last thing there is in a shaft there is nothing to stand on)
        let mut tops = vec![0i32; row];
        if old.is_none() {
            for (y, l) in c.b.chunks(row).enumerate() {
                for (t, s) in tops.iter_mut().zip(l) { if *s != KEEP && *s != AIR { *t = y as i32; } }
            }
        } else {
            for (i, t) in tops.iter_mut().enumerate().filter(|t| stale(t.0)) { *t = (0..c.b.len() / row).rev().find(|y| { let s = c.b[y * row + i]; s != KEEP && s != AIR }).unwrap_or(0) as i32; }
        }
        let mut k = Walk { w: c.w, d: c.d, below: c.below, start: Vec::with_capacity((c.w * c.d + 1) as usize), v: Vec::with_capacity(old.map_or(2048, |o| o.0.v.len() + 64)), seen: vec![] };
        let mut close = vec![];
        // (what stands near each cell, in the order in which it was put there)
        let mut furn: Vec<[f32; 6]> = vec![];
        let mut by: Vec<Vec<u32>> = vec![vec![]; row];
        for b in c.props.iter().filter(|q| props::DEFS[q.kind as usize].solid).map(prop_box).chain(more.iter().copied()) {
            let b = [b[0], b[1] + c.below as f32, b[2], b[3], b[4] + c.below as f32, b[5]];
            let n = furn.len() as u32;
            let mut near = false;
            for z in ((b[2] - 1.8).floor() as i32).max(0)..=((b[5] + 0.8).ceil() as i32).min(c.d - 1) {
                for x in ((b[0] - 1.8).floor() as i32).max(0)..=((b[3] + 0.8).ceil() as i32).min(c.w - 1) { let i = (z * c.w + x) as usize; if stale(i) { by[i].push(n); near = true; } }
            }
            if near { furn.push(b); }
        }
        for z in 0..c.d {
            for x in 0..c.w {
                k.start.push(k.v.len() as u32);
                let i = (z * c.w + x) as usize;
                if let Some((o, _)) = old.filter(|_| !stale(i)) { k.v.extend_from_slice(&o.v[o.at(x, z)]); continue }
                let at = (x as f32 + 0.5, z as f32 + 0.5);
                close.clear();
                close.extend(by[i].iter().map(|i| furn[*i as usize]).filter(|b| at.0 + 1.3 > b[0] && at.0 - 1.3 < b[3] && at.1 + 1.3 > b[2] && at.1 - 1.3 < b[5]));
                let hi = (tops[i].max(c.below) + 3).min(HEIGHT - 2);
                shaft(|y| real(c, x, y - c.below, z), |_, _| None, hi, at, &close, &mut k.v);
            }
        }
        k.start.push(k.v.len() as u32);
        k.seen = vec![false; k.v.len()];
        // (in something enormous, whoever got somewhere before gets there now, and only goes on from where it is different)
        let vast = c.b.len() > 2_200_000;
        if let Some((o, _)) = old.filter(|_| vast) {
            let mut open: Vec<(i32, i32, usize)> = vec![];
            for z in 0..c.d {
                for x in 0..c.w {
                    if !stale((z * c.w + x) as usize) {
                        let (a, b) = (k.at(x, z), o.at(x, z));
                        let edge = (-1..=1).any(|e| (-1..=1).any(|f| { let (p, q) = (x + e, z + f); p >= 0 && q >= 0 && p < c.w && q < c.d && stale((q * c.w + p) as usize) }));
                        for (i, j) in a.zip(b) { if o.seen[j] { k.seen[i] = true; if edge { open.push((x, z, i)); } } }
                    }
                }
            }
            k.on_from(open, legs);
            return k;
        }
        k.flood(legs);
        k
    }
    /// Every place from which somebody who does not look where they go would step down further than so many metres: where they stood, and how far.
    #[cfg(test)]
    pub(super) fn falls(&self, c: &Canvas, deep: f32) -> Vec<((i32, i32, i32), f32)> {
        let legs = Legs { drop: 200.0, tall: 1.0, jump: false, ..LEGS };
        let mut v = vec![];
        for z in 0..self.d {
            for x in 0..self.w {
                for i in self.at(x, z).filter(|i| self.seen[*i]) {
                    let me = self.v[i];
                    for d in (0..4).filter(|d| me.lets_out(*d, false)) {
                        let (dx, dz) = DIR[d];
                        // (the highest floor there is under that step, and nothing between the two but air: how high a room is, is only measured as far as somebody's head)
                        let far = self.at(x + dx, z + dz).filter(|j| self.v[*j].height() <= me.height() + 0.6).map(|j| self.v[j]).max_by(|a, b| a.height().total_cmp(&b.height()));
                        let far = far.filter(|f| (f.y as i32 + 1..=me.y as i32 + 1).all(|y| { let s = real(c, x + dx, y - self.below, z + dz); passable(s) || leaves(s) != 0 }));
                        // (nor does anybody go through a rail, a curtain, a shutter on the other side of the line)
                        if leaves(real(c, x + dx, me.y as i32 - self.below, z + dz)) >> ((d + 2) % 4) & 1 == 1 { continue; }
                        if let Some(far) = far.filter(|f| me.height() - f.height() > deep && step(&me, f, d, &legs).is_some()) { v.push(((x, me.y as i32 - self.below, z), me.height() - far.height())); }
                    }
                }
            }
        }
        v
    }
    /// Everywhere somebody gets to, but not away from again: a hole they cannot climb out of. (Reckoned from the street backwards: whoever can step to somebody who gets out gets out.)
    #[cfg(test)]
    pub(super) fn traps(&self, legs: &Legs) -> Vec<(i32, i32, i32)> {
        let mut out = vec![false; self.v.len()];
        let mut open: Vec<(i32, i32, usize)> = (0..self.w).flat_map(|x| self.at(x, 0).map(move |i| (x, 0, i))).filter(|q| self.seen[q.2]).collect();
        open.iter().for_each(|q| out[q.2] = true);
        while let Some((x, z, i)) = open.pop() {
            if self.v[i].flags & CLIMB != 0 { for j in self.at(x, z) { if self.seen[j] && !out[j] && (self.v[j].y as i32 - self.v[i].y as i32).abs() == 1 { out[j] = true; open.push((x, z, j)); } } }
            for d in 0..8 {
                let (dx, dz) = if d < 4 { DIR[d] } else { CORNERS[d - 4] };
                let (a, b) = (x - dx, z - dz);
                for j in self.at(a, b) { if self.seen[j] && !out[j] && self.v[j].lets_out(d, false) && step(&self.v[j], &self.v[i], d, legs).is_some() { out[j] = true; open.push((a, b, j)); } }
            }
        }
        let mut v = vec![];
        for z in 0..self.d { for x in 0..self.w { for i in self.at(x, z) { if self.seen[i] && !out[i] { v.push((x, self.v[i].y as i32 - self.below, z)); } } } }
        v
    }
    fn at(&self, x: i32, z: i32) -> std::ops::Range<usize> {
        if x < 0 || z < 0 || x >= self.w || z >= self.d {
            return 0..0;
        }
        let i = (z * self.w + x) as usize;
        self.start[i] as usize..self.start[i + 1] as usize
    }
    fn flood(&mut self, legs: &Legs) {
        let mut open: Vec<(i32, i32, usize)> = vec![];
        let street = |k: &Walk, open: &mut Vec<(i32, i32, usize)>, x: i32, z: i32| open.extend(k.at(x, z).filter(|i| (k.v[*i].y as i32 - k.below - 1).abs() <= 1 && k.v[*i].flags & FURN == 0).map(|i| (x, z, i)));
        for x in 0..self.w {
            street(self, &mut open, x, 0);
        }
        if open.is_empty() {
            for z in 0..self.d {
                street(self, &mut open, 0, z);
                street(self, &mut open, self.w - 1, z);
            }
        }
        open.iter().for_each(|o| self.seen[o.2] = true);
        self.on_from(open, legs);
    }
    /// From all of these places to wherever one gets from there.
    fn on_from(&mut self, mut open: Vec<(i32, i32, usize)>, legs: &Legs) {
        while let Some((x, z, i)) = open.pop() {
            let me = self.v[i];
            if me.flags & CLIMB != 0 {
                for j in self.at(x, z) {
                    if (self.v[j].y as i32 - me.y as i32).abs() == 1 && !std::mem::replace(&mut self.seen[j], true) {
                        open.push((x, z, j));
                    }
                }
            }
            let mut side = [false; 4];
            for d in 0..8 {
                let (dx, dz) = if d < 4 { DIR[d] } else { CORNERS[d - 4] };
                if d >= 4 && !(side[d - 4] && side[(d - 3) % 4]) || !me.lets_out(d, false) {
                    continue;
                }
                for j in self.at(x + dx, z + dz) {
                    if step(&me, &self.v[j], d, legs).is_none() {
                        continue;
                    }
                    if d < 4 && (self.v[j].height() - me.height()).abs() <= 0.62 {
                        side[d] = true;
                    }
                    if !std::mem::replace(&mut self.seen[j], true) {
                        open.push((x + dx, z + dz, j));
                    }
                }
            }
        }
    }
    /// Has anybody been within arm's reach of there?
    pub(super) fn near(&self, x: i32, y: i32, z: i32) -> bool {
        // (a shaft is known from the bottom up)
        (-1..=1).any(|a| (-1..=1).any(|b| { let r = self.at(x + a, z + b); let from = r.start + self.v[r.clone()].partition_point(|s| (s.y as i32) < y + self.below - 1); (from..r.end).take_while(|i| self.v[*i].y as i32 - self.below - y <= 1).any(|i| self.seen[i]) }))
    }
    /// Has anybody stood with their feet in this cell, or on the stair just under it?
    fn stood(&self, x: i32, y: i32, z: i32) -> bool {
        self.at(x, z).any(|i| self.seen[i] && { let k = self.v[i].y as i32 - self.below; k == y || k + 1 == y && self.v[i].lift >= 8 })
    }
}

/// The way about a large house, worked out once: from everywhere in it the step before it, if one comes from the street. Nobody finds the stairs to a twentieth floor by
/// trying every square of nineteen. They know the house, or read the signs.
pub struct Guide {
    w: i32,
    d: i32,
    below: i32,
    start: Vec<u32>,
    /// how high somebody's feet are there, sixteenths over the lowest cellar
    high: Vec<u16>,
    /// its place in this same list; whoever stands in the street came from nowhere, and nobody gets to what has `NONE`
    back: Vec<u32>,
    far: Vec<u16>,
}
const NONE: u32 = u32::MAX;
const STREET: u32 = u32::MAX - 1;
impl Guide {
    pub fn of(c: &Canvas) -> Guide {
        let k = Walk::scan(c, &LEGS, &[], None);
        let mut g = Guide { w: k.w, d: k.d, below: k.below, high: k.v.iter().map(|s| s.y * 16 + s.lift as u16).collect(), back: vec![NONE; k.v.len()], far: vec![u16::MAX; k.v.len()], start: vec![] };
        // ---- upright and by the stairs, as far as one gets like that; and only then on hands and knees
        let polite = Legs { crawl: false, jump: false, arms: false, haul: 0.62, drop: 0.7, ..LEGS };
        let mut open: std::collections::VecDeque<(i32, i32, usize)> = Default::default();
        for x in 0..k.w { for i in k.at(x, 0) { if k.seen[i] && (k.v[i].y as i32 - k.below - 1).abs() <= 1 { (g.back[i], g.far[i]) = (STREET, 0); open.push_back((x, 0, i)); } } }
        if open.is_empty() {
            for z in 0..k.d { for x in [0, k.w - 1] { for i in k.at(x, z) { if k.seen[i] && (k.v[i].y as i32 - k.below - 1).abs() <= 1 { (g.back[i], g.far[i]) = (STREET, 0); open.push_back((x, z, i)); } } } }
        }
        for legs in [polite, LEGS] {
            let mut all: Vec<(i32, i32, usize)> = vec![];
            while let Some((x, z, i)) = open.pop_front() {
                let (me, far) = (k.v[i], g.far[i].saturating_add(1));
                all.push((x, z, i));
                if me.flags & CLIMB != 0 { for j in k.at(x, z) { if g.back[j] == NONE && (k.v[j].y as i32 - me.y as i32).abs() == 1 { (g.back[j], g.far[j]) = (i as u32, far); open.push_back((x, z, j)); } } }
                for d in (0..4).filter(|d| me.lets_out(*d, false)) {
                    let (a, b) = (x + DIR[d].0, z + DIR[d].1);
                    for j in k.at(a, b) { if g.back[j] == NONE && step(&me, &k.v[j], d, &legs).is_some() { (g.back[j], g.far[j]) = (i as u32, far); open.push_back((a, b, j)); } }
                }
            }
            open = all.into();
        }
        g.start = k.start;
        g
    }
    pub(super) fn weight(&self) -> usize {
        self.start.len() * 4 + self.high.len() * 8
    }
    fn at(&self, x: i32, z: i32) -> std::ops::Range<usize> {
        if x < 0 || z < 0 || x >= self.w || z >= self.d { return 0..0 }
        let i = (z * self.w + x) as usize;
        self.start[i] as usize..self.start[i + 1] as usize
    }
    /// The place nearest to one in the drawing that one gets to.
    fn near(&self, p: [f32; 3]) -> Option<usize> {
        let (x, z) = (p[0].floor() as i32, p[2].floor() as i32);
        let mut best: Option<(f32, usize)> = None;
        for (a, b) in (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))) {
            for i in self.at(x + a, z + b).filter(|i| self.back[*i] != NONE) {
                let up = (self.high[i] as f32 / 16.0 - self.below as f32 - p[1]).abs();
                if up > 1.6 { continue }
                let far = ((x + a) as f32 + 0.5 - p[0]).hypot((z + b) as f32 + 0.5 - p[2]) + up * 0.7;
                if best.is_none_or(|b| far < b.0) { best = Some((far, i)); }
            }
        }
        best.map(|b| b.1)
    }
    /// From one place in the drawing to another, or out into the street, or in from there: where one turns, and where one comes off a stair. Nothing, if there is no way.
    pub fn way(&self, from: Option<[f32; 3]>, to: Option<[f32; 3]>) -> Option<Vec<[f32; 3]>> {
        let (mut a, mut b) = (from.map_or(Some(NONE), |p| self.near(p).map(|i| i as u32))?, to.map_or(Some(NONE), |p| self.near(p).map(|i| i as u32))?);
        let (mut out, mut inn) = (vec![], vec![]);
        // (back along both ways until they meet, or both are in the street)
        while a != b {
            let far = |i: u32| if i >= STREET { -1 } else { self.far[i as usize] as i32 };
            if far(a) < 0 && far(b) < 0 { break }
            if far(a) >= far(b) { out.push(a); a = self.back[a as usize]; } else { inn.push(b); b = self.back[b as usize]; }
        }
        if a < STREET { out.push(a); }
        out.extend(inn.into_iter().rev());
        // ---- and of all those squares, the ones worth naming
        let whole: Vec<[f32; 3]> = out.iter().map(|i| { let c = self.start.partition_point(|s| *s <= *i) as i32 - 1; [(c % self.w) as f32 + 0.5, self.high[*i as usize] as f32 / 16.0 - self.below as f32, (c / self.w) as f32 + 0.5] }).collect();
        let n = whole.len();
        let mut v = vec![];
        let mut last = 0;
        for k in 1..n.saturating_sub(1) {
            let (rises, rose) = ((whole[k + 1][1] - whole[k][1]).abs() > 0.1, (whole[k][1] - whole[k - 1][1]).abs() > 0.1);
            if k - last >= 9 || k - last >= 3 && rises != rose { v.push(whole[k]); last = k; }
        }
        Some(v)
    }
}

/// What it would take to clear one cell for somebody's feet, or the part of it they need
/// for the rest of them, measured from the bottom.
fn clearing(c: &Canvas, x: i32, y: i32, z: i32, feet: bool, need: f32) -> f32 {
    let s = real(c, x, y, z);
    let kind = fast()[id(s) as usize].kind;
    let outer = || if DIR.iter().any(|(a, b)| c.get(x + a, y, z + b) == KEEP) { 12.0 } else { 0.0 };
    match kind {
        Kind::Mat | Kind::Glass => match meta(s) & 31 {
            shape::CARPET | 22..=25 | 28..=31 => 0.0,
            shape::CEIL => if need <= 0.8 { 0.0 } else { 1.0 },
            shape::SLAB | shape::STAIR..=6 if feet => 0.0,
            shape::SLAB_TOP | 7..=10 if need <= 0.5 => 0.0,
            shape::STAIR..=6 => 40.0,
            shape::CUBE => (if kind == Kind::Glass { 12.0 } else { 8.0 }) + outer(),
            _ => 3.0 + outer() * 0.5,
        },
        Kind::Model => NEVER,
        Kind::Liquid => 6.0,
        Kind::Leaves => 1.0,
        _ if passable(s) => 0.0,
        Kind::Layer => 0.5,
        _ => 5.0,
    }
}

/// On a stair or a slab one stands half a block up, and needs the room for it.
fn lifted(c: &Canvas, (x, y, z): Cell) -> f32 {
    let s = real(c, x, y, z);
    if matches!(fast()[id(s) as usize].kind, Kind::Mat | Kind::Glass) && matches!(meta(s) & 31, shape::SLAB | shape::STAIR..=6) { 0.5 } else { 0.0 }
}
/// Clearing room for somebody who stands here and goes on to a place `up` higher.
fn body(c: &Canvas, p: Cell, up: i32, mut each: impl FnMut(i32, f32)) -> f32 {
    let tall = LEGS.tall + lifted(c, p) + up.max(0) as f32;
    let mut sum = 0.0;
    let mut h = 0;
    while (h as f32) < tall - 0.01 {
        let v = clearing(c, p.0, p.1 + h, p.2, h == 0, (tall - h as f32).min(1.0));
        if v > 0.0 {
            each(p.1 + h, v);
        }
        sum += v;
        h += 1;
    }
    sum
}

/// Is there a floor under these feet, or would there be once the cell is clear?
fn floored(c: &Canvas, x: i32, y: i32, z: i32) -> bool {
    let s = real(c, x, y, z);
    surface(real(c, x, y - 1, z)) || matches!(fast()[id(s) as usize].kind, Kind::Mat | Kind::Glass) && matches!(meta(s) & 31, shape::SLAB | shape::STAIR..=6)
}

/// The way a stair climbs, for feet on it or in it.
fn flight(c: &Canvas, (x, y, z): Cell) -> Option<u16> {
    [y, y - 1].into_iter().map(|y| real(c, x, y, z)).find(|s| fast()[id(*s) as usize].kind == Kind::Mat && matches!(meta(*s) & 31, shape::STAIR..=6)).map(|s| (meta(s) & 31) - shape::STAIR)
}
/// Stairs are taken head on, or side by side with others climbing the same way.
fn head_on(c: &Canvas, a: Cell, b: Cell, d: usize) -> bool {
    match (flight(c, a), flight(c, b)) {
        (None, None) => true,
        (Some(p), Some(q)) if p == q && a.1 == b.1 => true,
        (p, q) => p.into_iter().chain(q).all(|k| k as usize % 2 == d % 2),
    }
}

/// The way a door is gone through, if there is one here.
fn hinge(c: &Canvas, (x, y, z): Cell) -> Option<u16> {
    let s = real(c, x, y, z);
    (fast()[id(s) as usize].kind == Kind::Door).then_some(meta(s) & 1)
}
/// Doors that would have to come off for somebody to go this way.
fn unhinged(c: &Canvas, a: Cell, b: Cell, d: usize) -> f32 {
    [a, b].into_iter().filter(|p| hinge(c, *p).is_some_and(|k| k as usize != d % 2)).count() as f32 * 3.0
}

/// Boards, shutters and wallpaper hung across the line between two cells: the ones a body would go through.
fn hung(c: &Canvas, a: Cell, b: Cell, d: usize) -> impl Iterator<Item = Cell> + '_ {
    [(a, d), (b, (d + 2) % 4)].into_iter().flat_map(move |(p, side)| (0..2).map(move |h| ((p.0, p.1 + h, p.2), side))).filter(|(p, side)| leaves(real(c, p.0, p.1, p.2)) >> side & 1 == 1).map(|(p, _)| p)
}

/// Furniture that stops somebody going from the middle of one cell to the middle of another.
fn in_the_way(q: &Prop, a: (i32, i32, i32), b: (i32, i32, i32)) -> bool {
    if !props::DEFS[q.kind as usize].solid {
        return false;
    }
    let k = prop_box(q);
    let y = a.1.min(b.1) as f32;
    let (x0, x1, z0, z1) = (a.0.min(b.0) as f32 + 0.5 - BODY, a.0.max(b.0) as f32 + 0.5 + BODY, a.2.min(b.2) as f32 + 0.5 - BODY, a.2.max(b.2) as f32 + 0.5 + BODY);
    k[1] < a.1.max(b.1) as f32 + 1.3 && k[4] > y + 0.3 && x1 > k[0] && x0 < k[3] && z1 > k[2] && z0 < k[5]
}
fn missed(q: &Prop) -> f32 {
    match props::DEFS[q.kind as usize].what {
        Use::Sleep(_) => 16.0,
        Use::Sit(_) => 3.0,
        _ => 2.0,
    }
}

type Cell = (i32, i32, i32);

/// Which pieces of furniture there are about each cell: in a great house nobody looks at all of them every time.
struct Near {
    w: i32,
    d: i32,
    /// layers of eight, from the lowest thing there is
    n: i32,
    from: i32,
    /// where in `v` the list of each place begins
    start: Vec<u32>,
    v: Vec<u32>,
}
impl Near {
    /// Whatever reaches within two steps of a cell, on its own storey, in the order in which it was put there.
    fn of(c: &Canvas) -> Near {
        let (lo, hi) = (-c.below - 8, c.h + 8);
        let n = (hi - lo) / 8 + 1;
        let mut k = Near { w: c.w, d: c.d, n, from: lo, start: vec![0; (c.w * c.d * n) as usize + 1], v: vec![] };
        let area: Vec<[i32; 6]> = c.props.iter().map(|q| { let b = prop_box(q); [((b[0] - 2.6).floor() as i32).max(0), k.layer((b[1] - 2.5).floor() as i32), ((b[2] - 2.6).floor() as i32).max(0), ((b[3] + 1.6).ceil() as i32).min(c.w - 1), k.layer((b[4] + 1.0).ceil() as i32), ((b[5] + 1.6).ceil() as i32).min(c.d - 1)] }).collect();
        let each = |q: &[i32; 6], f: &mut dyn FnMut(usize, usize)| if q[3] >= q[0] { for l in q[1]..=q[4] { for z in q[2]..=q[5] { let at = ((l * c.d + z) * c.w) as usize; f(at + q[0] as usize, at + q[3] as usize); } } };
        for q in &area { each(q, &mut |a, b| k.start[a + 1..=b + 1].iter_mut().for_each(|n| *n += 1)); }
        let mut sum = 0;
        for n in &mut k.start { sum += *n; *n = sum; }
        k.v = vec![0; sum as usize];
        let mut next = k.start.clone();
        for (i, q) in area.iter().enumerate() { each(q, &mut |a, b| for n in &mut next[a..=b] { k.v[*n as usize] = i as u32; *n += 1; }); }
        k
    }
    fn layer(&self, y: i32) -> i32 {
        ((y - self.from).div_euclid(8)).clamp(0, self.n - 1)
    }
    /// Some of it has been carried out, and everything after that has moved up in the list.
    fn without(&mut self, gone: &[usize]) {
        let (mut to, mut from) = (0, 0);
        let first = gone.first().copied().unwrap_or(usize::MAX) as u32;
        for p in 0..self.start.len() - 1 {
            let end = self.start[p + 1] as usize;
            self.start[p] = to as u32;
            for i in from..end {
                let g = self.v[i];
                if g < first { self.v[to] = g; to += 1; continue }
                let n = gone.partition_point(|k| *k < g as usize);
                if gone.get(n) != Some(&(g as usize)) { self.v[to] = g - n as u32; to += 1; }
            }
            from = end;
        }
        *self.start.last_mut().expect("one more than there are places") = to as u32;
        self.v.truncate(to);
    }
    fn at(&self, x: i32, y: i32, z: i32) -> impl Iterator<Item = usize> + '_ {
        let (x, z) = (x.clamp(0, self.w - 1), z.clamp(0, self.d - 1));
        let i = ((self.layer(y) * self.d + z) * self.w + x) as usize;
        self.v[self.start[i] as usize..self.start[i + 1] as usize].iter().map(|i| *i as usize)
    }
}

/// The cheapest way from somewhere nobody can get to, to somewhere they can: each cell, and
/// whether it is passed on a ladder. Nothing if it would cost more than `most`.
fn dig(c: &Canvas, k: &Walk, near: &Near, to: Cell, own: Option<usize>, most: f32) -> Option<Vec<(Cell, bool)>> {
    let ix = |p: Cell, l: bool| (((p.1 + c.below) * c.d + p.2) * c.w + p.0) as usize * 2 + l as usize;
    let inside = |p: Cell| p.0 >= 0 && p.2 >= 0 && p.0 < c.w && p.2 < c.d && p.1 > -c.below && p.1 < c.h - 2;
    let bulky = |a: Cell, b: Cell| near.at(a.0.min(b.0), a.1.min(b.1), a.2.min(b.2)).filter(|i| Some(*i) != own && in_the_way(&c.props[*i], a, b)).map(|i| missed(&c.props[i])).sum::<f32>();
    let mut cost: rustc_hash::FxHashMap<usize, f32> = Default::default();
    let mut from: rustc_hash::FxHashMap<usize, (Cell, bool)> = Default::default();
    let mut open: BinaryHeap<Reverse<(u32, Cell, bool)>> = BinaryHeap::new();
    let q = |f: f32| (f * 64.0) as u32;
    for (dx, dy, dz) in [0, -1, 1].into_iter().flat_map(|h| (-1..=1).flat_map(move |a| (-1..=1).map(move |b| (a, h, b)))) {
        let p = (to.0 + dx, to.1 + dy, to.2 + dz);
        // beside it, not on it; a bench can only be stood in front of
        if (dx, dz) == (0, 0) || !inside(p) || !floored(c, p.0, p.1, p.2) {
            continue;
        }
        let v = body(c, p, 0, |_, _| ()) + bulky(p, p) + if dx != 0 && dz != 0 { 1.0 } else { 0.0 } + dy.abs() as f32 * 2.0;
        if v < most {
            cost.insert(ix(p, false), v);
            open.push(Reverse((q(v), p, false)));
        }
    }
    while let Some(Reverse((_, p, ladder))) = open.pop() {
        let me = cost[&ix(p, ladder)];
        if !ladder && k.stood(p.0, p.1, p.2) {
            let mut way = vec![(p, ladder)];
            let mut at = (p, ladder);
            while let Some(b) = from.get(&ix(at.0, at.1)) {
                way.push(*b);
                at = *b;
            }
            return Some(way);
        }
        let mut go = |t: Cell, l: bool, v: f32| {
            if inside(t) && me + v < most && me + v < cost.get(&ix(t, l)).copied().unwrap_or(f32::MAX) - 1e-3 {
                cost.insert(ix(t, l), me + v);
                from.insert(ix(t, l), (p, ladder));
                open.push(Reverse((q(me + v), t, l)));
            }
        };
        // up and down a ladder, best against something
        if !ladder {
            go(p, true, 4.0);
        } else {
            if floored(c, p.0, p.1, p.2) {
                go(p, false, 0.0);
            }
            for dy in [-1, 1] {
                let t = (p.0, p.1 + dy, p.2);
                if !inside(t) {
                    continue;
                }
                let held = DIR.iter().any(|(a, b)| full_opaque(real(c, t.0 + a, t.1, t.2 + b)));
                go(t, true, 1.5 + body(c, t, 0, |_, _| ()).min(NEVER) + if held { 0.0 } else { 5.0 });
            }
        }
        for (d, (dx, dz)) in DIR.into_iter().enumerate() {
            for dy in [0, 1, -1] {
                let t = (p.0 + dx, p.1 + dy, p.2 + dz);
                if !inside(t) || !floored(c, t.0, t.1, t.2) || ladder && dy != 0 || !head_on(c, p, t, d) {
                    continue;
                }
                // (a block and a half is a wall, and coming down it is a fall)
                if (dy as f32 + lifted(c, t) - lifted(c, p)).abs() > 1.1 {
                    continue;
                }
                // whoever is lower needs headroom to step up
                let head = if dy > 0 { body(c, p, 1, |_, _| ()) - body(c, p, 0, |_, _| ()) } else { 0.0 };
                go(t, false, 1.0 + dy.abs() as f32 * 0.6 + body(c, t, (dy < 0) as i32, |_, _| ()) + head + bulky(p, t) + unhinged(c, p, t, d) + hung(c, p, t, d).count() as f32);
            }
        }
    }
    None
}

/// Make the way that was found. Says in which shafts anything is different now, and what was carried out.
fn cut(c: &mut Canvas, near: &Near, way: &[(Cell, bool)], own: Option<usize>) -> (Vec<bool>, Vec<usize>) {
    let mut gone: Vec<usize> = vec![];
    let mut changed = vec![false; (c.w * c.d) as usize];
    let (w, d) = (c.w, c.d);
    let mut mark = |x0: i32, z0: i32, x1: i32, z1: i32| for z in z0.max(0)..=z1.min(d - 1) { for x in x0.max(0)..=x1.min(w - 1) { changed[(z * w + x) as usize] = true; } };
    for (p, _) in way { mark(p.0 - 1, p.2 - 1, p.0 + 1, p.2 + 1); }
    for w in way.windows(2).map(|w| (w[0].0, w[1].0)).chain(way.first().map(|w| (w.0, w.0))) {
        gone.extend(near.at(w.0 .0.min(w.1 .0), w.0 .1.min(w.1 .1), w.0 .2.min(w.1 .2)).filter(|i| Some(*i) != own && in_the_way(&c.props[*i], w.0, w.1)));
    }
    // and whatever was standing on it
    let tops: Vec<[f32; 6]> = gone.iter().map(|i| prop_box(&c.props[*i])).collect();
    gone.extend((0..c.props.len()).filter(|i| { let p = c.props[*i].pos; tops.iter().any(|b| (p[1] - b[4]).abs() < 0.12 && p[0] > b[0] && p[0] < b[3] && p[2] > b[2] && p[2] < b[5]) }));
    gone.sort_unstable();
    gone.dedup();
    for i in &gone { let b = prop_box(&c.props[*i]); mark(b[0].floor() as i32 - 3, b[2].floor() as i32 - 3, b[3].ceil() as i32 + 2, b[5].ceil() as i32 + 2); }
    for i in gone.iter().rev() {
        c.props.remove(*i);
    }
    // the door that belongs in this house
    let mut kinds: std::collections::BTreeMap<Id, u32> = Default::default();
    for s in c.b.iter().filter(|s| **s != KEEP && fast()[id(**s) as usize].kind == Kind::Door && id(**s) != DOOR_BARS) {
        *kinds.entry(id(*s)).or_default() += 1;
    }
    let leaf = kinds.into_iter().max_by_key(|k| k.1).map(|k| k.0);
    let solid = |c: &Canvas, x: i32, y: i32, z: i32| full_opaque(real(c, x, y, z));
    for (i, (p, ladder)) in way.iter().enumerate() {
        let (x, y, z) = *p;
        if *ladder {
            continue;
        }
        let was = solid(c, x, y, z) && solid(c, x, y + 1, z);
        let before = i.checked_sub(1).map(|j| way[j].0);
        let after = way.get(i + 1).map(|w| w.0);
        if let Some(k) = hinge(c, *p) {
            // two doors in one corner: this one stands open for good
            if [before, after].into_iter().flatten().any(|q| (q.0 != x || q.2 != z) && (q.0 != x) != (k == 1)) {
                c.put(x, y, z, AIR);
                c.put(x, y + 1, z, AIR);
            }
        }
        let up = [before, after].into_iter().flatten().map(|q| q.1 - y).max().unwrap_or(0);
        let mut out = vec![];
        body(c, *p, up, |h, _| out.push(h));
        for h in out {
            c.put(x, h, z, AIR);
        }
        if let Some(q) = after.filter(|q| q.0 != x || q.2 != z) {
            if let Some(d) = DIR.iter().position(|d| *d == (q.0 - x, q.2 - z)) {
                for p in hung(c, *p, q, d).collect::<Vec<_>>() {
                    c.put(p.0, p.1, p.2, AIR);
                }
            }
        }
        // straight through a wall: hang a door in it
        if let (true, Some(a), Some(b), Some(leaf)) = (was, before, after, leaf) {
            let along = (b.0 - a.0, b.2 - a.2);
            let side = if along.0 == 0 { (1, 0) } else { (0, 1) };
            let framed = [-1, 1].iter().all(|k| solid(c, x + side.0 * k, y, z + side.1 * k) && solid(c, x + side.0 * k, y + 1, z + side.1 * k));
            if a.1 == y && b.1 == y && (along.0.abs() == 2 && along.1 == 0 || along.1.abs() == 2 && along.0 == 0) && framed {
                let f = if along.0 == 0 { N } else { E } as u16;
                c.put(x, y, z, st(leaf, f));
                c.put(x, y + 1, z, st(leaf, f | 8));
            }
        }
    }
    // each climb is one ladder, against whichever side offers most to lean on
    let mut i = 0;
    while i < way.len() {
        if !way[i].1 {
            i += 1;
            continue;
        }
        let mut j = i;
        while j + 1 < way.len() && way[j + 1].1 {
            j += 1;
        }
        let ((x, a, z), (_, b, _)) = (way[i].0, way[j].0);
        let (lo, hi) = (a.min(b), a.max(b));
        let d = (0..4).max_by_key(|d| ((lo..=hi).filter(|y| solid(c, x + DIR[*d].0, *y, z + DIR[*d].1)).count(), 4 - d)).unwrap_or(0);
        for y in lo..=hi {
            c.put(x, y, z, st(LADDER, d as u16));
        }
        if clearing(c, x, hi + 1, z, false, 0.7) > 0.0 {
            c.put(x, hi + 1, z, AIR);
        }
        i = j + 1;
    }
    (changed, gone)
}

/// Set right what later work has left hanging in the air or walled in, and forget rooms whose
/// floor is gone. Says how many things had to go, or be hung elsewhere: what stood on those has nothing under it now.
fn tidy(c: &mut Canvas) -> usize {
    let holds = |x: f32, y: f32, z: f32| !passable(real(c, x.floor() as i32, y.floor() as i32, z.floor() as i32));
    let boxes: Vec<[f32; 6]> = c.props.iter().map(prop_box).collect();
    let near = Near::of(c);
    // where each thing should be, if anywhere
    let place: Vec<Option<[f32; 3]>> = c
        .props
        .iter()
        .enumerate()
        .map(|(i, q)| {
            let d = &props::DEFS[q.kind as usize];
            let (p, b) = (q.pos, boxes[i]);
            let stands = [(p[0], p[2]), (b[0], b[2]), (b[3], b[2]), (b[0], b[5]), (b[3], b[5])].iter().any(|(x, z)| holds(*x, p[1] - 0.06, *z) || holds(*x, p[1] - 0.3, *z))
                || near.at(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32).map(|j| (j, &boxes[j])).any(|(j, o)| j != i && (o[4] - p[1]).abs() < 0.2 && p[0] > o[0] - 0.1 && p[0] < o[3] + 0.1 && p[2] > o[2] - 0.1 && p[2] < o[5] + 0.1);
            if q.kind == props::p::BOAT {
                return Some(p); // afloat, or drawn up
            }
            if d.solid || matches!(d.what, Use::Sit(_) | Use::Sleep(_)) {
                return (stands && !full_opaque(real(c, p[0].floor() as i32, (p[1] + 0.3).floor() as i32, p[2].floor() as i32))).then_some(p);
            }
            let mid = (b[1] + b[4]) * 0.5;
            if stands || holds(p[0], mid, p[2]) || (0..if q.kind == props::p::CHANDELIER { 16 } else { 5 }).any(|k| holds(p[0], b[4] + 0.1 + k as f32, p[2])) {
                return Some(p);
            }
            // hung on a wall, or meant to be: bring it up against the nearest
            (0..3).find_map(|k| DIR.iter().find(|(a, z)| holds(p[0] + *a as f32 * (0.7 + k as f32), mid, p[2] + *z as f32 * (0.7 + k as f32))).map(|(a, z)| [p[0] + (a * k) as f32, p[1], p[2] + (z * k) as f32]))
        })
        .collect();
    let n = place.iter().zip(&c.props).filter(|(p, q)| **p != Some(q.pos)).count();
    let mut at = place.into_iter();
    c.props.retain_mut(|q| match at.next().flatten() {
        Some(p) => {
            q.pos = p;
            true
        }
        None => false,
    });
    let rooms = std::mem::take(&mut c.rooms);
    c.rooms = rooms
        .into_iter()
        .filter(|r| {
            let cells = (r.z0..=r.z1).flat_map(|z| (r.x0..=r.x1).map(move |x| (x, z)));
            let (all, floor) = cells.fold((0, 0), |a, (x, z)| (a.0 + 1, a.1 + !passable(real(c, x, r.y - 1, z)) as i32));
            floor * 3 >= all
        })
        .collect();
    n
}

/// See to it that everything in a building can be got to. Says how many ways were made.
pub fn open_up(c: &mut Canvas) -> usize {
    // (taking away a table leaves its lamp in the air: look again)
    while tidy(c) > 0 {}
    let mut made = 0;
    let mut hopeless: Vec<Cell> = vec![];
    let row = (c.w * c.d) as usize;
    let benches: Vec<Cell> = c.b.iter().enumerate().filter(|(_, s)| **s != KEEP && fast()[id(**s) as usize].kind == Kind::Model).map(|(i, _)| ((i % c.w as usize) as i32, (i / row) as i32 - c.below, (i % row) as i32 / c.w)).collect();
    let mut k = Walk::of(c);
    let mut near = Near::of(c);
    while made < 90 {
        // beds, seats and benches first, then rooms with nothing in them to miss
        let mut lost: Option<(Cell, Option<usize>, f32)> = None;
        for (i, q) in c.props.iter().enumerate() {
            if matches!(props::DEFS[q.kind as usize].what, Use::Sleep(_) | Use::Sit(_)) {
                let p = (q.pos[0].floor() as i32, q.pos[1].round() as i32, q.pos[2].floor() as i32);
                if !k.near(p.0, p.1, p.2) && !hopeless.contains(&p) {
                    lost = Some((p, Some(i), 80.0));
                    break;
                }
            }
        }
        if lost.is_none() {
            lost = benches.iter().find(|p| !k.near(p.0, p.1, p.2) && !hopeless.contains(p)).map(|p| (*p, None, 80.0));
        }
        if lost.is_none() {
            lost = c.rooms.iter().filter(|r| r.x1 > r.x0 && r.z1 > r.z0).map(|r| (r, ((r.x0 + r.x1) / 2, r.y, (r.z0 + r.z1) / 2))).find(|(r, p)| !hopeless.contains(p) && !(r.z0..=r.z1).any(|z| (r.x0..=r.x1).any(|x| k.stood(x, r.y, z)))).map(|(_, p)| (p, None, 34.0));
        }
        let Some((to, own, most)) = lost else { break };
        match dig(c, &k, &near, to, own, most) {
            Some(way) => {
                let (changed, gone) = cut(c, &near, &way, own);
                made += 1;
                if !gone.is_empty() { near.without(&gone); }
                k = k.again(c, &changed);
                let at = own.map_or(to, |_| to);
                if !k.near(at.0, at.1, at.2) {
                    hopeless.push(to);
                }
            }
            None => hopeless.push(to),
        }
    }
    while made > 0 && tidy(c) > 0 {}
    made
}

/// How many beds, seats and benches of a drawing nobody could get to.
pub fn unreached(c: &Canvas) -> usize {
    let k = Walk::of(c);
    let row = (c.w * c.d) as usize;
    let props = c.props.iter().filter(|q| matches!(props::DEFS[q.kind as usize].what, Use::Sleep(_) | Use::Sit(_))).map(|q| (q.pos[0].floor() as i32, q.pos[1].round() as i32, q.pos[2].floor() as i32));
    let benches = c.b.iter().enumerate().filter(|(_, s)| **s != KEEP && fast()[id(**s) as usize].kind == Kind::Model).map(|(i, _)| ((i % c.w as usize) as i32, (i / row) as i32 - c.below, (i % row) as i32 / c.w));
    props.chain(benches).filter(|p| !k.near(p.0, p.1, p.2)).count()
}

/// What nobody can get to after all has no business there: a chair is taken out again, a bench too.
pub fn clear_lost(c: &mut Canvas) {
    let k = Walk::of(c);
    let away = |x: i32, y: i32, z: i32| !k.near(x, y, z);
    let (w, d) = (c.w, c.d);
    let benches: Vec<Cell> = (-c.below..c.h).flat_map(|y| (0..d).flat_map(move |z| (0..w).map(move |x| (x, y, z)))).filter(|p| { let s = c.get(p.0, p.1, p.2); s != KEEP && fast()[id(s) as usize].kind == Kind::Model && away(p.0, p.1, p.2) }).collect();
    c.props.retain(|q| !matches!(props::DEFS[q.kind as usize].what, Use::Sleep(_) | Use::Sit(_)) || !away(q.pos[0].floor() as i32, q.pos[1].round() as i32, q.pos[2].floor() as i32));
    benches.into_iter().for_each(|p| c.put(p.0, p.1, p.2, AIR));
}

/// Which those are.
#[cfg(test)]
pub fn lost(c: &Canvas) -> Vec<(i32, i32, i32)> {
    tests::lost(c).1
}

#[cfg(test)]
mod tests {
    use super::super::arch::{builds, Cat, ARCHES, COUNT, RUIN};
    use super::super::mover::Motion;
    use super::super::plan::{build, Order};
    use super::*;

    /// Beds, seats and benches of a drawing that nobody could get to.
    pub fn lost(c: &Canvas) -> (usize, Vec<Cell>) {
        let k = Walk::of(c);
        let mut v: Vec<Cell> = c.props.iter().filter(|q| matches!(props::DEFS[q.kind as usize].what, Use::Sleep(_) | Use::Sit(_))).map(|q| (q.pos[0].floor() as i32, q.pos[1].round() as i32, q.pos[2].floor() as i32)).collect();
        for y in -c.below..c.h {
            for z in 0..c.d {
                for x in 0..c.w {
                    let s = c.get(x, y, z);
                    if s != KEEP && fast()[id(s) as usize].kind == Kind::Model {
                        v.push((x, y, z));
                    }
                }
            }
        }
        let n = v.len();
        v.retain(|p| !k.near(p.0, p.1, p.2));
        (n, v)
    }

    /// Moving parts can be pushed against and ridden on by whoever plays (`mover.rs`). So none may stand in the only way to anything for
    /// most of the time: every one of them is followed all the way round, and where it is oftener than not counts as built up.
    #[test]
    fn what_moves_bars_nobodys_way() {
        let jobs: Vec<Order> = (0..COUNT as u16)
            .filter(|a| ARCHES[*a as usize].cat != Cat::Husk && *a != RUIN)
            .flat_map(|a| (0..9u8).filter(move |c| builds(*c, a)).flat_map(move |c| (0..3u64).map(move |s| (a, c, s))))
            .map(|(a, c, s)| {
                let t = ARCHES[a as usize].tier;
                Order { arch: a, culture: c, tier: t.0 + ((c as u64 + a as u64 + s) % (t.1 - t.0 + 1) as u64) as u8, seed: 900 + a as u64 * 97 + c as u64 * 13 + s, attached: [false, s == 1, false, s >= 1], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 }
            })
            .collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let barred = parking_lot::Mutex::new(std::collections::BTreeMap::<&str, String>::new());
        const TIMES: usize = 64;
        std::thread::scope(|sc| {
            for _ in 0..4 {
                sc.spawn(|| {
                    while let Some(o) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                        let mut c = build(o).c;
                        if c.movers.is_empty() {
                            continue;
                        }
                        let mut here = std::collections::HashMap::<Cell, usize>::new();
                        for m in &c.movers {
                            let every = match m.motion { Motion::Spin { rate, .. } | Motion::Wind { rate, .. } | Motion::Ring { rate, .. } => 1.0 / rate.abs().max(1e-4), Motion::Swing { every, .. } | Motion::Slide { every, .. } | Motion::Belt { every, .. } => every, Motion::Hand { .. } | Motion::Track { .. } => 0.0 };
                            let parts = m.solids();
                            for t in 0..TIMES {
                                let (at, turn) = m.pose(every * t as f32 / TIMES as f32, 4.0, 0.0);
                                let on: std::collections::HashSet<Cell> = parts
                                    .iter()
                                    .map(|b| (glam::Vec3::from(m.at) + at + turn * glam::Vec3::new(b[0] + b[3], b[1] + b[4], b[2] + b[5]) * 0.5).floor().as_ivec3())
                                    .map(|q| (q.x, q.y, q.z))
                                    .collect();
                                for q in on {
                                    *here.entry(q).or_default() += 1;
                                }
                            }
                        }
                        let before = unreached(&c);
                        for (q, n) in &here {
                            if *n * 2 > TIMES && c.inside(q.0, q.1, q.2) && passable(real(&c, q.0, q.1, q.2)) {
                                c.put(q.0, q.1, q.2, STONE);
                            }
                        }
                        let after = unreached(&c);
                        if after > before {
                            barred.lock().entry(ARCHES[o.arch as usize].name).or_default().push_str(&format!(" [{} seed {}: {before} to {after}, {:?}]", o.culture, o.seed, lost(&c).1.into_iter().take(4).collect::<Vec<_>>()));
                        }
                    }
                });
            }
        });
        let v = barred.into_inner();
        assert!(v.is_empty(), "{v:#?}");
    }

    #[test]
    fn every_room_has_a_way_in() {
        let jobs: Vec<Order> = (0..COUNT as u16)
            .filter(|a| ARCHES[*a as usize].cat != Cat::Husk && *a != RUIN)
            .flat_map(|a| (0..9u8).filter(move |c| builds(*c, a)).flat_map(move |c| (0..3u64).map(move |s| (a, c, s))))
            .map(|(a, c, s)| {
                let t = ARCHES[a as usize].tier;
                Order { arch: a, culture: c, tier: t.0 + ((c as u64 + a as u64 + s) % (t.1 - t.0 + 1) as u64) as u8, seed: 900 + a as u64 * 97 + c as u64 * 13 + s, attached: [false, s == 1, false, s >= 1], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 }
            })
            .collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let sum = parking_lot::Mutex::new((0, 0, std::collections::BTreeMap::<&str, (u32, String)>::new()));
        let loose = parking_lot::Mutex::new(std::collections::BTreeMap::<&str, u32>::new());
        std::thread::scope(|sc| {
            for _ in 0..4 {
                sc.spawn(|| loop {
                    let Some(o) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) else { return };
                    let mut p = build(o);
                    let (n, v) = lost(&p.c);
                    if tidy(&mut p.c) > 0 {
                        *loose.lock().entry(ARCHES[o.arch as usize].name).or_default() += 1;
                    }
                    let mut s = sum.lock();
                    s.0 += n;
                    s.1 += v.len();
                    if !v.is_empty() {
                        let e = s.2.entry(ARCHES[o.arch as usize].name).or_insert((0, format!("{o:?}: {:?}", &v[..v.len().min(3)])));
                        e.0 += v.len() as u32;
                    }
                });
            }
        });
        let (n, bad, who) = sum.into_inner();
        eprintln!("{} buildings, {bad} of {n} places out of reach", jobs.len());
        for (k, (n, how)) in who {
            eprintln!("  {k}: {n}, such as {how}");
        }
        let loose = loose.into_inner();
        assert!(loose.is_empty(), "things are left hanging in {loose:?}");
        assert!(bad * 5000 < n, "too many places nobody can get to");
    }

    /// ONE=arch,culture,tier,seed,west,east,behind : where one drawing goes wrong.
    #[test]
    #[ignore]
    fn look_at_one() {
        let v: Vec<u64> = std::env::var("ONE").unwrap_or_default().split(',').filter_map(|x| x.parse().ok()).collect();
        let b = |i: usize| v.get(i).is_some_and(|x| *x > 0);
        let o = Order { arch: v[0] as u16, culture: v[1] as u8, tier: v[2] as u8, seed: v[3], attached: [false, b(5), b(6), b(4)], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 };
        let p = build(&o);
        let k = Walk::of(&p.c);
        for t in lost(&p.c).1.into_iter().take(4) {
            let own = p.c.props.iter().position(|q| (q.pos[0].floor() as i32, q.pos[1].round() as i32, q.pos[2].floor() as i32) == t);
            let Some(way) = dig(&p.c, &k, &Near::of(&p.c), t, own, 1e5) else {
                eprintln!("{t:?} {own:?}: no way whatever; {:?}", own.map(|i| (&props::DEFS[p.c.props[i].kind as usize].name, p.c.props[i].pos)));
                for z in t.2 - 1..=t.2 + 1 {
                    eprintln!("     {}", (t.0 - 1..=t.0 + 1).map(|x| (t.1 - 2..=t.1 + 1).map(|y| { let s = real(&p.c, x, y, z); format!("{}/{}", BLOCKS[id(s) as usize].name, meta(s)) }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" | "));
                }
                continue;
            };
            eprintln!("{t:?} {own:?}: {way:?}, cheap enough: {}", dig(&p.c, &k, &Near::of(&p.c), t, own, 80.0).is_some());
            for w in way.windows(2) {
                let ((x, y, z), (a, b, c)) = (w[0].0, w[1].0);
                let find = |x: i32, y: i32, z: i32| k.at(x, z).map(|i| k.v[i]).find(|s| { let h = s.y as i32 - k.below; h == y || h + 1 == y && s.lift >= 8 });
                let (p1, p2) = (find(x, y, z), find(a, b, c));
                let d = DIR.iter().position(|d| *d == (a - x, c - z));
                let ok = match (p1, p2, d) { (Some(p), Some(q), Some(d)) => p.lets_out(d, false) && step(&p, &q, d, &LEGS).is_some(), _ => false };
                if !ok {
                    eprintln!("   stuck between {:?} {p1:?} and {:?} {p2:?}: blocks {} {} | {} {}", w[0], w[1], BLOCKS[id(real(&p.c, x, y, z)) as usize].name, BLOCKS[id(real(&p.c, x, y + 1, z)) as usize].name, BLOCKS[id(real(&p.c, a, b, c)) as usize].name, BLOCKS[id(real(&p.c, a, b + 1, c)) as usize].name);
                    break;
                }
            }
        }
        if let Some(y0) = v.get(7) {
            for y in *y0 as i32..*y0 as i32 + 3 {
                eprintln!("y {y}");
                for z in 0..p.c.d {
                    let row: String = (0..p.c.w).map(|x| if k.at(x, z).any(|i| k.seen[i] && k.v[i].y as i32 - k.below == y) { '*' } else if k.at(x, z).any(|i| k.v[i].y as i32 - k.below == y) { if k.at(x, z).any(|i| k.v[i].y as i32 - k.below == y && k.v[i].flags & FURN != 0) { 'f' } else { '.' } } else if real(&p.c, x, y, z) == AIR { ' ' } else { '#' }).collect();
                    eprintln!("   {row}");
                }
            }
        }
    }
}
