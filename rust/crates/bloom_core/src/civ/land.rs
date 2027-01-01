//! The settled world: every road, town and lonely light, laid over the terrain.

use super::arch::{self, ARCHES};
use super::grow::Grow;
use super::growth;
use super::history::{History, Kind, Settlement};
use super::place::Placed;
use super::plan;
use super::style::*;
use super::town::*;
use crate::noise::perlin2;
use crate::rng::{hash, hash01};
use crate::world::block::*;
use crate::world::chunk::*;
use crate::world::far::Mass;
use crate::world::flora::{self, Tree};
use crate::world::gen::Overlay;
use crate::world::map::*;
use crate::world::props::{self, Prop};
use parking_lot::{Mutex, RwLock};
use rustc_hash::{FxHashMap, FxHashSet};
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering as AtomicOrd};
use std::sync::Arc;

/// A stretch of road between two map cells.
#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub a: usize,
    pub b: usize,
    pub half: f32,
    pub culture: u8,
    pub ya: f32,
    pub yb: f32,
}

#[derive(Default)]
pub struct Roads {
    /// cells to a side of the map they lie on
    pub side: i32,
    pub links: Grow<Link>,
    pub near: Vec<Vec<u32>>,
    /// neighbours of each road cell, for travellers
    pub graph: FxHashMap<usize, Vec<usize>>,
    /// the road cell nearest each settlement when it was put on the map
    first_door: Grow<usize>,
    /// roads laid since the story began: the same two tables again, for those
    later: RwLock<Later>,
    any: AtomicBool,
    /// which cells hang together, and for how many links that was worked out
    webs: RwLock<(usize, FxHashMap<usize, usize>)>,
}
#[derive(Default)]
struct Later {
    near: FxHashMap<usize, Vec<u32>>,
    graph: FxHashMap<usize, Vec<usize>>,
    /// places that a road has been brought to since: which bit of it is at their door now
    doors: FxHashMap<usize, usize>,
}

/// Where a road passes through a map cell. Fixed, so every road through it meets there.
pub fn node(map: &Map, i: usize) -> (f32, f32) {
    let j = |k: i64| (hash01(map.seed ^ 0x40AD, &[i as i64, k]) - 0.5) * 15.0;
    let (x, z) = map.xz(i);
    ((x as f32 + 0.5) * CELL + j(1), (z as f32 + 0.5) * CELL + j(2))
}

/// What it costs to take a road from one map cell to its neighbour, by the lie of the land.
fn going(map: &Map, k: usize, m: usize, along: bool) -> f32 {
    let ((a, b), (ka, kb)) = (map.xz(m), map.xz(k));
    let run = if a != ka && b != kb { 1.414 } else { 1.0 };
    let wet = map.h[m] <= SEA || map.lake[m] > 0.0;
    let climb = (map.h[m].max(SEA) - map.h[k].max(SEA)).abs();
    let mut c = run * (1.0 + (climb * 0.16).powi(2) + map.rough[m] * 0.8) + if wet { 7.0 } else { 0.0 } + if map.flow[m] > 160.0 { 1.0 } else { 0.0 };
    if !map.wonders.is_empty() && map.sight_at(a * 32 + 16, b * 32 + 16, 34).is_some() {
        // round a landmark, not through it; and nobody lays a road through the Blight who can help it
        c += 30.0;
    } else if map.biome[m] == Biome::Blight as u8 {
        c += 3.0;
    }
    if along { c * 0.44 } else { c }
}
/// How high a road should lie where it passes a map cell, if nothing else is said.
fn rest(map: &Map, k: usize) -> f32 {
    let (x, z) = node(map, k);
    let mut s = 0.0;
    for (dx, dz) in [(0.0, 0.0), (12.0, 0.0), (-12.0, 0.0), (0.0, 12.0), (0.0, -12.0)] {
        let (h, w) = map.ground(x + dx, z + dz);
        s += if w > 0.0 && h < w { w + 3.5 } else { h };
    }
    s / 5.0
}
const AROUND: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)];
/// Where on the ground a point of the straight lines between nodes comes to lie: `Roads::at` bends
/// the world a little before it looks, and this bends it back.
pub fn unbend(seed: u64, x: f32, z: f32) -> (f32, f32) {
    let s = seed as u32;
    let (mut a, mut b) = (x, z);
    for _ in 0..4 {
        (a, b) = (x - perlin2(s ^ 0xB1, a * 0.027, b * 0.027) * 6.5, z - perlin2(s ^ 0xB2, a * 0.027, b * 0.027) * 6.5);
    }
    (a, b)
}

#[derive(PartialEq)]
struct Step(f32, usize);
impl Eq for Step {}
impl Ord for Step {
    fn cmp(&self, o: &Self) -> Ordering {
        o.0.total_cmp(&self.0).then(o.1.cmp(&self.1))
    }
}
impl PartialOrd for Step {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Roads {
    fn lay(map: &Map, h: &History) -> Roads {
        let n = map.cells();
        let mut road = vec![0u8; n];
        let mut links: FxHashMap<(usize, usize), f32> = FxHashMap::default();
        let cell = |p: &Settlement| map.ix(p.x / 32, p.z / 32);
        let live: Vec<&Settlement> = h.places.iter().filter(|p| !p.kind.theirs()).collect();
        let dist = |a: &Settlement, b: &Settlement| (((a.x - b.x) as f32).powi(2) + ((a.z - b.z) as f32).powi(2)).sqrt();
        // great roads join the capitals first; lesser places join whatever is nearest
        let mut pairs: Vec<(usize, usize, f32)> = vec![];
        let rank = |k: Kind| match k { Kind::Capital => 0, Kind::Town => 1, Kind::Village => 2, Kind::Hamlet => 3, _ => 4 };
        let mut order: Vec<usize> = (0..live.len()).collect();
        order.sort_by_key(|i| (rank(live[*i].kind), live[*i].id));
        for (k, &i) in order.iter().enumerate() {
            let a = live[i];
            let mut c: Vec<(f32, usize)> = order[..k].iter().map(|j| (dist(a, live[*j]), *j)).collect();
            c.sort_by(|a, b| a.0.total_cmp(&b.0));
            // (`Genesis::roads`: from none at all to twice as many)
            let much = map.set.roads;
            let take = match a.kind { Kind::Capital => 3, Kind::Town => 2, Kind::Village => 1 + (a.id % 3 == 0) as usize, _ => 1 };
            let half = match a.kind { Kind::Capital => 3.5, Kind::Town => 3.0, Kind::Village => 2.3, _ => 1.4 };
            let take = if (much - 1.0).abs() < 0.01 { take } else { (take as f32 * much + if much > 1.0 { 0.5 } else { 0.0 }).round() as usize };
            for (d, j) in c.into_iter().take(take) {
                if d < 16000.0 * if much < 0.99 { much.max(0.1) } else { 1.0 } {
                    pairs.push((i, j, half));
                }
            }
        }
        let mut cost = vec![f32::MAX; n];
        let mut from = vec![usize::MAX; n];
        let mut seen = vec![0u32; n];
        for (round, (i, j, half)) in pairs.iter().enumerate() {
            let (s, t) = (cell(live[*i]), cell(live[*j]));
            let round = round as u32 + 1;
            let goal = map.xz(t);
            let guess = |k: usize| { let (x, z) = map.xz(k); (((x - goal.0).pow(2) + (z - goal.1).pow(2)) as f32).sqrt() * 0.42 };
            let mut q = BinaryHeap::new();
            cost[s] = 0.0;
            from[s] = usize::MAX;
            seen[s] = round;
            q.push(Step(guess(s), s));
            let mut tries = 0;
            while let Some(Step(f, k)) = q.pop() {
                if k == t {
                    break;
                }
                tries += 1;
                if tries > 420_000 || f > cost[k] + guess(k) + 0.01 {
                    if tries > 420_000 { break }
                    continue;
                }
                let (x, z) = map.xz(k);
                for (dx, dz) in AROUND {
                    let (a, b) = (x + dx, z + dz);
                    if !(4..map.side - 4).contains(&a) || !(4..map.side - 4).contains(&b) {
                        continue;
                    }
                    let m = map.ix(a, b);
                    let c = cost[k] + going(map, k, m, road[m] > 0 && road[k] > 0);
                    if seen[m] != round || c < cost[m] {
                        seen[m] = round;
                        cost[m] = c;
                        from[m] = k;
                        q.push(Step(c + guess(m), m));
                    }
                }
            }
            if seen[t] != round || (from[t] == usize::MAX && t != s) {
                continue;
            }
            // nobody builds a mile of bridge to an island with six houses on it: those go by boat
            let (mut k, mut span, mut most) = (t, 0, 0);
            while from[k] != usize::MAX && k != s {
                span = if map.h[k] <= SEA { span + 1 } else { 0 };
                most = most.max(span);
                k = from[k];
            }
            if !map.old && most > if *half >= 3.0 { 90 } else { 26 } {
                continue;
            }
            let mut k = t;
            road[k] = 1;
            while from[k] != usize::MAX && k != s {
                let p = from[k];
                road[p] = 1;
                let e = links.entry((k.min(p), k.max(p))).or_insert(0.0);
                *e = e.max(*half);
                k = p;
            }
        }
        // ---- heights: follow the ground, but never climb faster than a cart can
        let mut y: FxHashMap<usize, f32> = FxHashMap::default();
        for (a, b) in links.keys() {
            for k in [*a, *b] {
                y.entry(k).or_insert_with(|| rest(map, k));
            }
        }
        let keys: Vec<(usize, usize)> = {
            let mut v: Vec<_> = links.keys().copied().collect();
            v.sort_unstable();
            v
        };
        for _ in 0..24 {
            for (a, b) in &keys {
                let (ya, yb) = (y[a], y[b]);
                let d = yb - ya;
                if d.abs() > 5.6 {
                    let fix = (d.abs() - 5.6) * 0.5 * d.signum();
                    y.insert(*a, ya + fix);
                    y.insert(*b, yb - fix);
                }
            }
        }
        let v = keys.into_iter().map(|(a, b)| {
            let mid = { let (p, q) = (map.xz(a), map.xz(b)); ((p.0 + q.0) * 16, (p.1 + q.1) * 16) };
            let culture = live.iter().filter(|p| p.culture < 9).min_by_key(|p| ((p.x - mid.0) as i64).pow(2) + ((p.z - mid.1) as i64).pow(2)).map_or(0, |p| p.culture);
            Link { a, b, half: links[&(a, b)], culture, ya: y[&a], yb: y[&b] }
        });
        let mut r = Self::of(map, v, vec![]);
        r.first_door = h.places.iter().map(|p| r.nearest(p.x, p.z)).collect();
        r
    }

    /// The tables that go with a set of links.
    pub fn of(map: &Map, links: impl Iterator<Item = Link>, door: Vec<usize>) -> Roads {
        let mut r = Roads { side: map.side, near: vec![vec![]; map.cells()], first_door: door.into(), ..Default::default() };
        for l in links {
            let k = r.links.len() as u32;
            r.graph.entry(l.a).or_default().push(l.b);
            r.graph.entry(l.b).or_default().push(l.a);
            for c in Self::reach(map, l.a, l.b) {
                r.near[c].push(k);
            }
            r.links.push(l);
        }
        r
    }
    /// The bit of road nearest to somewhere, or the place itself if there are no roads.
    pub fn nearest(&self, x: i32, z: i32) -> usize {
        let c = index(self.side, x / 32, z / 32);
        if !self.onward(c).is_empty() {
            return c;
        }
        let far = |k: usize| ((k as i32 % self.side - x / 32).pow(2) + (k as i32 / self.side - z / 32).pow(2), k);
        let new = if self.any.load(AtomicOrd::Acquire) { self.later.read().graph.keys().copied().min_by_key(|k| far(*k)) } else { None };
        self.graph.keys().copied().min_by_key(|k| far(*k)).into_iter().chain(new).min_by_key(|k| far(*k)).unwrap_or(c)
    }
    /// The best line for a new road between two map cells, using what road there is on the way. Nothing if it
    /// is too far, or too wet.
    pub fn line(&self, map: &Map, from: usize, to: usize) -> Option<Vec<usize>> {
        let goal = map.xz(to);
        let guess = |k: usize| { let (x, z) = map.xz(k); (((x - goal.0).pow(2) + (z - goal.1).pow(2)) as f32).sqrt() * 0.42 };
        let mut cost: FxHashMap<usize, (f32, usize)> = FxHashMap::default();
        let mut road: FxHashMap<usize, bool> = FxHashMap::default();
        let mut q = BinaryHeap::new();
        cost.insert(from, (0.0, from));
        q.push(Step(guess(from), from));
        let mut tries = 0;
        while let Some(Step(f, k)) = q.pop() {
            if k == to {
                let mut v = vec![to];
                while v[v.len() - 1] != from {
                    v.push(cost[&v[v.len() - 1]].1);
                }
                v.reverse();
                let (mut span, mut most) = (0, 0);
                for k in &v {
                    span = if map.h[*k] <= SEA { span + 1 } else { 0 };
                    most = most.max(span);
                }
                return (most <= 12).then_some(v);
            }
            let me = cost[&k].0;
            if f > me + guess(k) + 0.01 {
                continue;
            }
            tries += 1;
            if tries > 60_000 {
                return None;
            }
            let (x, z) = map.xz(k);
            let on = *road.entry(k).or_insert_with(|| !self.onward(k).is_empty());
            for (dx, dz) in AROUND {
                let (a, b) = (x + dx, z + dz);
                if !(4..map.side - 4).contains(&a) || !(4..map.side - 4).contains(&b) {
                    continue;
                }
                let m = map.ix(a, b);
                let along = on && *road.entry(m).or_insert_with(|| !self.onward(m).is_empty());
                let c = me + going(map, k, m, along);
                if cost.get(&m).is_none_or(|o| c < o.0) {
                    cost.insert(m, (c, k));
                    q.push(Step(c + guess(m), m));
                }
            }
        }
        None
    }
    /// The stretches still to be laid along a line, with heights a cart can climb that meet the roads there are.
    pub fn stretches(&self, map: &Map, line: &[usize], half: f32, culture: u8) -> Vec<Link> {
        let there = |k: usize| -> Option<f32> {
            let mut y = None;
            self.touching(k, |i| {
                let l = &self.links[i as usize];
                if l.a == k { y = Some(l.ya) } else if l.b == k { y = Some(l.yb) }
            });
            y
        };
        let fixed: Vec<Option<f32>> = line.iter().map(|k| there(*k)).collect();
        let mut y: Vec<f32> = line.iter().zip(&fixed).map(|(k, f)| f.unwrap_or_else(|| rest(map, *k))).collect();
        for _ in 0..12 {
            for i in 1..y.len() {
                let d = y[i] - y[i - 1];
                if d.abs() > 5.6 {
                    let fix = (d.abs() - 5.6) * d.signum();
                    match (fixed[i - 1].is_some(), fixed[i].is_some()) {
                        (true, true) => {}
                        (true, false) => y[i] -= fix,
                        (false, true) => y[i - 1] += fix,
                        _ => {
                            y[i] -= fix * 0.5;
                            y[i - 1] += fix * 0.5;
                        }
                    }
                }
            }
        }
        (1..line.len()).filter(|i| !self.onward(line[*i - 1]).contains(&line[*i])).map(|i| Link { a: line[i - 1], b: line[i], half, culture, ya: y[i - 1], yb: y[i] }).collect()
    }

    /// The bit of road at a settlement's door.
    pub fn door(&self, i: usize) -> usize {
        if self.any.load(AtomicOrd::Acquire) {
            if let Some(d) = self.later.read().doors.get(&i) {
                return *d;
            }
        }
        self.first_door[i]
    }
    /// It has one of its own now.
    pub fn open_door(&self, i: usize, cell: usize) {
        self.later.write().doors.insert(i, cell);
        self.any.store(true, AtomicOrd::Release);
    }
    /// Every link that touches a map cell, old and new.
    pub fn touching(&self, cell: usize, mut f: impl FnMut(u32)) {
        self.near[cell].iter().for_each(|k| f(*k));
        if self.any.load(AtomicOrd::Acquire) {
            if let Some(v) = self.later.read().near.get(&cell) {
                v.iter().for_each(|k| f(*k));
            }
        }
    }
    /// How many lengths of road there are, and all of them: from which cell to which.
    pub fn count(&self) -> usize {
        self.links.len()
    }
    pub fn all(&self) -> Vec<(usize, usize)> {
        self.links.iter().map(|l| (l.a, l.b)).collect()
    }
    /// Where one can go from a road cell by road.
    pub fn onward(&self, cell: usize) -> Vec<usize> {
        let mut v = self.graph.get(&cell).cloned().unwrap_or_default();
        if self.any.load(AtomicOrd::Acquire) {
            if let Some(q) = self.later.read().graph.get(&cell) {
                v.extend(q);
            }
        }
        v
    }
    /// Can one get from one bit of road to another without leaving it?
    pub fn joined(&self, a: usize, b: usize) -> bool {
        let n = self.links.len();
        if self.webs.read().0 != n || n == 0 {
            // which web of roads each cell belongs to, worked out afresh when a road is added
            let mut to: FxHashMap<usize, usize> = FxHashMap::default();
            fn root(to: &mut FxHashMap<usize, usize>, k: usize) -> usize {
                let mut r = k;
                while let Some(q) = to.get(&r).copied().filter(|q| *q != r) {
                    r = q;
                }
                to.insert(k, r);
                r
            }
            for l in self.links.iter() {
                let (p, q) = (root(&mut to, l.a), root(&mut to, l.b));
                to.insert(p.max(q), p.min(q));
            }
            let all: Vec<usize> = to.keys().copied().collect();
            let web = all.into_iter().map(|k| (k, root(&mut to, k))).collect();
            *self.webs.write() = (n, web);
        }
        let w = self.webs.read();
        a == b || w.1.get(&a).is_some() && w.1.get(&a) == w.1.get(&b)
    }
    /// Lay a new stretch between two neighbouring cells. Nothing if there is one already.
    pub fn add(&self, map: &Map, l: Link) -> Option<u32> {
        if l.a == l.b || self.onward(l.a).contains(&l.b) {
            return None;
        }
        let k = self.links.push(l) as u32;
        let mut q = self.later.write();
        q.graph.entry(l.a).or_default().push(l.b);
        q.graph.entry(l.b).or_default().push(l.a);
        for c in Self::reach(map, l.a, l.b) {
            q.near.entry(c).or_default().push(k);
        }
        self.any.store(true, AtomicOrd::Release);
        Some(k)
    }
    /// The map cells a stretch of road could be seen to touch.
    pub fn reach(map: &Map, a: usize, b: usize) -> Vec<usize> {
        let ((ax, az), (bx, bz)) = (node(map, a), node(map, b));
        let pad = 22.0;
        let (x0, x1) = (((ax.min(bx) - pad) / CELL) as i32, ((ax.max(bx) + pad) / CELL) as i32);
        (((az.min(bz) - pad) / CELL) as i32..=((az.max(bz) + pad) / CELL) as i32).flat_map(|z| (x0..=x1).map(move |x| map.ix(x, z))).collect()
    }

    /// Nearest road here: distance from its middle, half-width, height, link.
    fn at(&self, map: &Map, x: f32, z: f32) -> Option<(f32, f32, f32, u32)> {
        let (cx, cz) = map.cell(x, z);
        let cell = map.ix(cx, cz);
        if self.near[cell].is_empty() && !self.any.load(AtomicOrd::Relaxed) {
            return None;
        }
        // the same warp for every link, so junctions stay joined
        let s = map.seed as u32;
        let wx = x + perlin2(s ^ 0xB1, x * 0.027, z * 0.027) * 6.5;
        let wz = z + perlin2(s ^ 0xB2, x * 0.027, z * 0.027) * 6.5;
        let mut best: Option<(f32, f32, f32, u32)> = None;
        self.touching(cell, |k| {
            let l = &self.links[k as usize];
            let ((ax, az), (bx, bz)) = (node(map, l.a), node(map, l.b));
            let (dx, dz) = (bx - ax, bz - az);
            let t = (((wx - ax) * dx + (wz - az) * dz) / (dx * dx + dz * dz).max(1.0)).clamp(0.0, 1.0);
            let d = (wx - ax - dx * t).hypot(wz - az - dz * t);
            if best.is_none_or(|b| d - l.half < b.0 - b.1) {
                best = Some((d, l.half, l.ya + (l.yb - l.ya) * t, k));
            }
        });
        best
    }

    /// Where roads come to the edge of a place that goes so far out, and how each of them goes on from there.
    fn gates(&self, map: &Map, p: &Settlement, far: f32) -> Vec<Gate> {
        let c = (p.x as f32, p.z as f32);
        let out = |q: (f32, f32)| (q.0 - c.0).hypot(q.1 - c.1);
        // (roads are bent a little wherever they are drawn: `at`)
        let s = map.seed as u32;
        let bent = |q: (f32, f32)| { let mut v = q; for _ in 0..4 { v = (q.0 - perlin2(s ^ 0xB1, v.0 * 0.027, v.1 * 0.027) * 6.5, q.1 - perlin2(s ^ 0xB2, v.0 * 0.027, v.1 * 0.027) * 6.5); } v };
        let high: FxHashMap<usize, f32> = self.links.iter().flat_map(|l| [(l.a, l.ya), (l.b, l.yb)]).filter(|(k, _)| out(node(map, *k)) < far + 400.0).collect();
        let wide = |a: usize, b: usize| self.links.iter().find(|l| (l.a, l.b) == (a.min(b), a.max(b)) || (l.a, l.b) == (a.max(b), a.min(b))).map_or(2.0, |l| l.half);
        let mut v: Vec<Gate> = vec![];
        for l in &self.links {
            let (a, b) = (out(node(map, l.a)), out(node(map, l.b)));
            if (a < far) == (b < far) { continue }
            let (mut a, mut b) = if a < far { (l.a, l.b) } else { (l.b, l.a) };
            let (half, mut on, mut at) = (l.half, vec![], None);
            // from there on until it has left the map of the town altogether
            let edge = |q: (f32, f32)| (q.0 - c.0).abs().max((q.1 - c.1).abs()) > far + 44.0;
            'walk: for _ in 0..40 {
                let (p, q) = (node(map, a), node(map, b));
                let (y0, y1) = (high.get(&a).copied().unwrap_or(0.0), high.get(&b).copied().unwrap_or(0.0));
                let n = ((q.0 - p.0).hypot(q.1 - p.1) / 7.0).ceil().max(1.0) as i32;
                for k in 0..=n {
                    let t = k as f32 / n as f32;
                    let e = bent((p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t));
                    if at.is_none() && out(e) < far { continue }
                    at.get_or_insert(e);
                    on.push([e.0, e.1, y0 + (y1 - y0) * t]);
                    if edge(e) { break 'walk }
                }
                // (at a crossing it goes on with whichever leads away from here)
                let Some(next) = self.onward(b).into_iter().filter(|k| *k != a).max_by(|k, m| out(node(map, *k)).total_cmp(&out(node(map, *m)))) else { break };
                (a, b) = (b, next);
            }
            let Some(at) = at else { continue };
            let _ = wide;
            match v.iter().position(|g| (g.at.0 - at.0).hypot(g.at.1 - at.1) < 30.0) {
                Some(k) => if v[k].half < half { v[k] = Gate { at, half, on }; },
                None => v.push(Gate { at, half, on }),
            }
        }
        // (the same order whatever order the roads were laid in)
        v.sort_by(|a, b| b.half.total_cmp(&a.half).then(a.at.0.total_cmp(&b.at.0)).then(a.at.1.total_cmp(&b.at.1)));
        v.truncate(8);
        v
    }

    /// How far it is to the middle of the nearest road, if there is one near at all.
    pub fn by(&self, map: &Map, x: i32, z: i32) -> Option<f32> {
        self.at(map, x as f32 + 0.5, z as f32 + 0.5).map(|r| r.0)
    }

    /// Shortest way along the roads, cell by cell.
    pub fn route(&self, from: usize, to: usize) -> Option<Vec<usize>> {
        let side = self.side;
        let goal = (to as i32 % side, to as i32 / side);
        let guess = |k: usize| (((k as i32 % side - goal.0).pow(2) + (k as i32 / side - goal.1).pow(2)) as f32).sqrt();
        let mut cost: FxHashMap<usize, (f32, usize)> = FxHashMap::default();
        let mut q = BinaryHeap::new();
        cost.insert(from, (0.0, from));
        q.push(Step(guess(from), from));
        while let Some(Step(_, k)) = q.pop() {
            if k == to {
                let mut v = vec![to];
                let mut c = to;
                while c != from {
                    c = cost[&c].1;
                    v.push(c);
                }
                v.reverse();
                return Some(v);
            }
            let base = cost[&k].0;
            for m in self.onward(k) {
                let run = ((k as i32 % side - m as i32 % side).abs() + (k as i32 / side - m as i32 / side).abs()) as f32;
                let c = base + run.sqrt();
                if cost.get(&m).is_none_or(|o| c < o.0) {
                    cost.insert(m, (c, k));
                    q.push(Step(c + guess(m), m));
                }
            }
        }
        None
    }
}

/// Every settlement as it is now. One that outgrows its map is drawn again on a larger one, and whoever was
/// still reading the old one can finish.
#[derive(Default)]
pub struct Towns(Grow<Grow<Arc<Town>>>);
impl Towns {
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn get(&self, i: usize) -> Option<&Arc<Town>> {
        self.0.get(i)?.last()
    }
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &Arc<Town>> + ExactSizeIterator + Clone {
        (0..self.len()).map(|i| &self[i])
    }
    /// All of them as they are at this moment.
    pub fn now(&self) -> Vec<Arc<Town>> {
        self.iter().cloned().collect()
    }
    fn push(&self, t: Arc<Town>) -> usize {
        self.0.push([t].into_iter().collect())
    }
    /// The same place on a new sheet.
    fn redraw(&self, i: usize, t: Arc<Town>) {
        self.0[i].push(t);
    }
}
impl std::ops::Index<usize> for Towns {
    type Output = Arc<Town>;
    #[inline]
    fn index(&self, i: usize) -> &Arc<Town> {
        self.0[i].last().expect("a settlement has at least the map it was founded with")
    }
}
impl<'a> IntoIterator for &'a Towns {
    type Item = &'a Arc<Town>;
    type IntoIter = Box<dyn Iterator<Item = &'a Arc<Town>> + 'a>;
    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.iter())
    }
}

/// Which settlements touch each cell of the map: up to four to a cell, a word to them all.
struct Tally(Box<[AtomicU64]>, i32);
impl Tally {
    fn new(map: &Map) -> Tally {
        Tally((0..map.cells()).map(|_| AtomicU64::new(0)).collect(), map.side)
    }
    fn at(&self, cell: usize) -> impl Iterator<Item = u16> {
        let w = self.0[cell].load(AtomicOrd::Acquire);
        (0..4).map(move |k| (w >> (k * 16)) as u16).filter(|v| *v > 0).map(|v| v - 1)
    }
    fn add(&self, cell: usize, i: u16) {
        #[allow(deprecated)]
        let _ = self.0[cell].fetch_update(AtomicOrd::AcqRel, AtomicOrd::Acquire, |w| {
            let k = (0..4).find(|k| matches!((w >> (k * 16)) as u16, 0) || (w >> (k * 16)) as u16 == i + 1)?;
            Some(w | (i as u64 + 1) << (k * 16))
        });
    }
}

/// Everything people have put on the map.
pub struct Land {
    pub map: Arc<Map>,
    pub history: Arc<History>,
    pub roads: Roads,
    /// by settlement id
    pub towns: Towns,
    /// settlements touching each map cell
    index: Tally,
    /// raised plans, and those that have been asked for
    plans: Mutex<PlanCache>,
    /// lots that are not there: cleared away, or still only drawn
    pub gone: Mutex<FxHashSet<(u16, u16)>>,
    /// lots going up, as far as they have got
    pub rising: RwLock<FxHashMap<(u16, u16), Rising>>,
    /// what was used instead of what, where the right thing was not to be had
    pub made_do: RwLock<FxHashMap<(u16, u16), Vec<MadeDo>>>,
    /// what somebody has lately put right, or let go: how worn a lot is now, if not as it was drawn
    pub care: RwLock<FxHashMap<(u16, u16), u8>>,
    /// what people have taken out of the ground, or cut down, while nobody was looking: by column, block by block
    pub worked: RwLock<FxHashMap<(i32, i32), Vec<([i32; 3], State)>>>,
    /// which lots there are in every sixteen metres of a town, and how many of its lots have been written down there
    near: RwLock<FxHashMap<u16, (usize, FxHashMap<(i32, i32), Vec<u16>>)>>,
    /// what runs on the lines of each town, for whoever has been near enough to see it
    trains: Mutex<FxHashMap<u16, Arc<Vec<Arc<Placed>>>>>,
    /// trees that have been cut down, by their cell of the lattice, and when
    pub felled: RwLock<FxHashMap<(i32, i32), f64>>,
    /// goes up by one whenever something is added to the map that was not there when the story began
    edition: AtomicU32,
}

#[cfg(test)]
impl Land {
    /// The same land as it was settled, for somebody else to change: tests need a world each, and one takes ten seconds.
    /// (A town that grows does so where it is, and so each of them has its own.)
    pub fn twin(&self) -> Land {
        let r = &self.roads;
        Land {
            map: self.map.clone(),
            history: Arc::new((*self.history).clone()),
            roads: Roads { side: r.side, links: r.links.clone(), near: r.near.clone(), graph: r.graph.clone(), first_door: r.first_door.clone(), later: Default::default(), any: Default::default(), webs: Default::default() },
            towns: Towns(self.towns.iter().map(|t| [Arc::new((**t).clone())].into_iter().collect()).collect()),
            index: Tally(self.index.0.iter().map(|w| AtomicU64::new(w.load(AtomicOrd::Acquire))).collect(), self.index.1),
            plans: Default::default(),
            gone: Mutex::new(self.gone.lock().clone()),
            rising: Default::default(),
            made_do: Default::default(),
            care: RwLock::new(self.care.read().clone()),
            worked: RwLock::new(self.worked.read().clone()),
            felled: RwLock::new(self.felled.read().clone()),
            near: Default::default(),
            trains: Default::default(),
            edition: Default::default(),
        }
    }
}

/// A building part-built: every block of it in the order it should go up, and which are in.
pub struct Rising {
    pub cells: Arc<Vec<([i32; 3], State)>>,
    pub laid: Vec<bool>,
    /// how many of the first of them are ground to be cleared, dug and filled before there can be a wall
    pub dug: usize,
    /// lamps and the like that come with it, to be stood where they go on the last day
    pub kit: Vec<Prop>,
}
impl Rising {
    pub fn new(ground: Vec<([i32; 3], State)>, walls: Vec<([i32; 3], State)>, kit: Vec<Prop>) -> Rising {
        let dug = ground.len();
        let mut cells = ground;
        cells.extend(walls);
        Rising { laid: vec![false; cells.len()], cells: Arc::new(cells), dug, kit }
    }
}

/// Something that was built of other stuff than it was drawn in, from some height up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MadeDo {
    pub from: crate::world::block::Id,
    pub to: crate::world::block::Id,
    pub y: i32,
}

#[derive(Default)]
struct PlanCache {
    /// each with when it was last wanted
    by: FxHashMap<(u16, u16), (Arc<Placed>, u64)>,
    now: u64,
    asked: FxHashSet<(u16, u16)>,
    /// somebody is at it
    busy: bool,
}

impl PlanCache {
    fn get(&mut self, k: (u16, u16)) -> Option<Arc<Placed>> {
        self.now += 1;
        let now = self.now;
        self.by.get_mut(&k).map(|p| {
            p.1 = now;
            p.0.clone()
        })
    }
    /// Keep one more, and let go of those nobody has wanted for longest: when there are too many of them, or when they take up too much room. (A cottage is thirty thousand
    /// bytes, and a tower with a thousand desks five million.)
    fn keep(&mut self, k: (u16, u16), p: Arc<Placed>) {
        const MOST: usize = 640;
        const ROOM: usize = 200 << 20;
        self.now += 1;
        self.by.insert(k, (p, self.now));
        let mut left: usize = self.by.values().map(|p| p.0.plan.weight()).sum();
        if self.by.len() > MOST || left > ROOM {
            let mut v: Vec<_> = self.by.iter().map(|(k, p)| (p.1, *k)).collect();
            v.sort_unstable();
            let few = if self.by.len() > MOST { MOST / 5 } else { 0 };
            for (n, (_, k)) in v.iter().enumerate() {
                // (and never the last dozen: those are being built, or walked about in)
                if n + 12 >= v.len() || n >= few && left < ROOM * 4 / 5 { break }
                left -= self.by.remove(k).map_or(0, |p| p.0.plan.weight());
            }
        }
    }
}

impl Land {
    /// Settle a world. `say` hears how it is going: a line of history and how far along.
    pub fn settle(map: Arc<Map>, history: History, say: &(dyn Fn(&str, f32) + Sync)) -> Land {
        say("roads are worn between the towns", 0.30);
        let roads = Roads::lay(&map, &history);
        let n = history.places.len();
        let ways: Vec<Vec<(f32, f32)>> = history
            .places
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let c = roads.first_door[i];
                roads.graph.get(&c).map_or(vec![], |v| {
                    v.iter()
                        .map(|k| {
                            // look a few cells further for the true direction
                            let (mut a, mut b) = (c, *k);
                            for _ in 0..4 {
                                let Some(next) = roads.graph.get(&b).and_then(|v| v.iter().find(|m| **m != a)) else { break };
                                (a, b) = (b, *next);
                            }
                            let (x, z) = node(&map, b);
                            let (dx, dz) = (x - p.x as f32, z - p.z as f32);
                            let l = dx.hypot(dz).max(1.0);
                            (dx / l, dz / l)
                        })
                        .collect()
                })
            })
            .collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let out: Vec<Mutex<Option<Arc<Town>>>> = (0..n).map(|_| Mutex::new(None)).collect();
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 12);
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(|| loop {
                    let i = next.fetch_add(1, AtomicOrd::Relaxed);
                    if i >= n {
                        return;
                    }
                    let p = &history.places[i];
                    *out[i].lock() = Some(Arc::new(plan_town_at(&map, p, &ways[i], &if super::scheme::laid_out(&map, p) { roads.gates(&map, p, radius(p, &map.set)) } else { vec![] })));
                    if i % 9 == 0 {
                        say(&format!("{} is built", p.name), 0.34 + 0.6 * i as f32 / n as f32);
                    }
                });
            }
        });
        let towns = out.into_iter().map(|t| t.into_inner().expect("every town was planned")).collect();
        Land::of(map, history, roads, towns)
    }

    /// The same, with towns that were laid out before now (`atlas`), and their roads if they were written down.
    pub fn again(map: Arc<Map>, history: History, towns: Vec<Town>, roads: Option<(Vec<Link>, Vec<usize>)>) -> Result<Land, String> {
        if towns.len() != history.places.len() {
            return Err(format!("the map shows {} places and the chronicle speaks of {}", towns.len(), history.places.len()));
        }
        let roads = match roads {
            Some((links, door)) if door.len() == towns.len() => Roads::of(&map, links.into_iter(), door),
            _ => Roads::lay(&map, &history),
        };
        Ok(Land::of(map, history, roads, towns.into_iter().map(Arc::new).collect()))
    }

    fn of(map: Arc<Map>, history: History, roads: Roads, towns: Vec<Arc<Town>>) -> Land {
        let index = Tally::new(&map);
        for (i, t) in towns.iter().enumerate() {
            Self::survey(&index, i as u16, t);
        }
        // plots stay empty until somebody builds on them
        let drawn = towns.iter().enumerate().flat_map(|(i, t)| t.lots.iter().enumerate().filter(|l| l.1.plot > 0).map(move |(k, _)| (i as u16, k as u16))).collect();
        Land { map, history: Arc::new(history), roads, towns: { let t = Towns::default(); towns.into_iter().for_each(|v| { t.push(v); }); t }, index, plans: Default::default(), gone: Mutex::new(drawn), rising: Default::default(), made_do: Default::default(), care: Default::default(), worked: Default::default(), felled: Default::default(), near: Default::default(), trains: Default::default(), edition: AtomicU32::new(0) }
    }

    // ------------------------------------------------------------ what is added to it

    /// The trains of a town. Nobody has thought of them before somebody looks.
    pub fn trains(&self, town: u16) -> Arc<Vec<Arc<Placed>>> {
        self.trains.lock().entry(town).or_insert_with(|| Arc::new(super::trains::of(&self.towns[town as usize]).into_iter().map(Arc::new).collect())).clone()
    }
    /// How often the map has been added to.
    pub fn edition(&self) -> u32 {
        self.edition.load(AtomicOrd::Acquire)
    }

    /// Take up a draft. From now on the ground is spoken for, though nothing stands on it yet. Says which lot
    /// it is, or nothing if somebody else has built there in the meantime.
    pub fn take_up(&self, now: &Settlement, d: &growth::Draft, seed: u64) -> Option<u16> {
        let t = self.towns[now.id as usize].clone();
        let g = growth::carry_out(&self.map, now, &t, d, seed)?;
        if g.lots.is_empty() || t.lots.len() + g.lots.len() > 60_000 {
            return None;
        }
        if let Some((w, own)) = g.ward {
            let k = t.wards.push(w);
            own.into_iter().for_each(|c| t.chart.set(c as usize, k as u8));
        }
        g.ways.into_iter().for_each(|w| { t.ways.push(w); });
        for (i, tile, h, hold, wet) in g.cells {
            let i = i as usize;
            t.h2.set(i, h);
            t.wet.set(i, wet);
            t.tile.set(i, tile);
            t.hold.set(i, hold);
        }
        g.lanes.into_iter().for_each(|s| { t.streets.push(s); });
        g.kit.into_iter().for_each(|k| { t.kit.push(k); });
        g.trees.into_iter().for_each(|k| { t.trees.push(k); });
        let at = self.draw(&t, g.lots);
        self.edition.fetch_add(1, AtomicOrd::AcqRel);
        Some(at)
    }
    /// Put another building down for ground that has one already: it is only drawn, until somebody builds it.
    pub fn redesign(&self, l: (u16, u16), o: &plan::Order) -> u16 {
        let t = self.towns[l.0 as usize].clone();
        let at = self.draw(&t, vec![Lot { plot: LATER, ..inspect(o, t.lots[l.1 as usize].stand) }]);
        self.edition.fetch_add(1, AtomicOrd::AcqRel);
        at
    }
    /// A lot that is the same house as another: as worn, and made of whatever that was made of.
    pub fn same_house(&self, old: (u16, u16), new: (u16, u16)) {
        let (worn, made) = (self.care.read().get(&old).copied(), self.made_do.read().get(&old).cloned());
        worn.into_iter().for_each(|w| { self.care.write().insert(new, w); });
        made.into_iter().for_each(|m| { self.made_do.write().insert(new, m); });
        self.redraw(new);
    }
    /// Lots that nobody is to find standing.
    fn draw(&self, t: &Town, lots: Vec<Lot>) -> u16 {
        let at = t.lots.len() as u16;
        self.gone.lock().extend((0..lots.len()).map(|k| (t.place, at + k as u16)));
        lots.into_iter().for_each(|l| { t.lots.push(l); });
        at
    }

    /// Draw a settlement again on a larger sheet, for what it has become.
    pub fn enlarge(&self, now: &Settlement) {
        let i = now.id as usize;
        let t = Arc::new(growth::enlarge(&self.map, now, &self.towns[i]));
        Self::survey(&self.index, now.id, &t);
        self.towns.redraw(i, t);
        self.edition.fetch_add(1, AtomicOrd::AcqRel);
    }

    /// A new place on the map: tents, and a ring trodden round a fire, and neither of them there yet. Says
    /// its number.
    pub fn found(&self, mut s: Settlement) -> u16 {
        let id = self.towns.len() as u16;
        s.id = id;
        let door = self.roads.nearest(s.x, s.z);
        let (dx, dz) = { let (x, z) = node(&self.map, door); (x - s.x as f32, z - s.z as f32) };
        let l = dx.hypot(dz).max(1.0);
        // (a nest is there all at once: nobody has ever seen one being built)
        let t = Arc::new(if s.kind == Kind::Nest { super::own::nest::site::plan_nest(&self.map, &s) } else { growth::plan_camp(&self.map, &s, &[(dx / l, dz / l)]) });
        if s.kind != Kind::Nest { self.gone.lock().extend((0..t.lots.len()).map(|k| (id, k as u16))); }
        self.roads.first_door.push(door);
        // (whoever comes across the one can look up the other)
        self.history.places.put_by(s);
        self.towns.push(t.clone());
        self.history.places.show();
        Self::survey(&self.index, id, &t);
        self.edition.fetch_add(1, AtomicOrd::AcqRel);
        id
    }

    /// One more stretch of road.
    pub fn pave(&self, l: Link) -> bool {
        let new = self.roads.add(&self.map, l).is_some();
        self.edition.fetch_add(new as u32, AtomicOrd::AcqRel);
        new
    }

    /// Note which cells of the map a settlement touches.
    fn survey(index: &Tally, i: u16, t: &Town) {
        for cz in t.z0.div_euclid(32)..=(t.z0 + t.n).div_euclid(32) {
            for cx in t.x0.div_euclid(32)..=(t.x0 + t.n).div_euclid(32) {
                if (0..index.1).contains(&cx) && (0..index.1).contains(&cz) {
                    index.add(crate::world::map::index(index.1, cx, cz), i);
                }
            }
        }
    }
    fn here(&self, x: i32, z: i32) -> impl Iterator<Item = u16> {
        let on = x >= 0 && z >= 0 && x < self.map.side * 32 && z < self.map.side * 32;
        on.then(|| self.index.at(self.map.ix(x >> 5, z >> 5))).into_iter().flatten()
    }
    /// The settlement whose ground this is.
    pub fn town_at(&self, x: i32, z: i32) -> Option<&Arc<Town>> {
        self.here(x, z).map(|i| &self.towns[i as usize]).find(|t| t.ix(x, z).is_some_and(|i| t.hold.at(i) > 200))
    }
    /// The settlement whose map has this spot on it, built up or not. Not everybody one meets in
    /// a town lives there: ask this, and not where they are from.
    pub fn map_at(&self, x: i32, z: i32) -> Option<&Arc<Town>> {
        self.here(x, z).map(|i| &self.towns[i as usize]).find(|t| t.ix(x, z).is_some())
    }
    /// Does this spot belong to some other place than the one that asks, whatever its own map says?
    pub fn neighbour(&self, but: u16, x: i32, z: i32) -> bool {
        self.here(x, z).filter(|i| *i != but).map(|i| &self.towns[i as usize]).any(|t| t.ix(x, z).is_some_and(|i| t.hold.at(i) > 0))
    }
    /// The road here, as `Roads::at` has it; but where a town has been laid out its own streets are all there is, and no road goes on under them.
    fn road_at(&self, x: f32, z: f32) -> Option<(f32, f32, f32, u32)> {
        let r = self.roads.at(&self.map, x, z)?;
        let (ix, iz) = (x.floor() as i32, z.floor() as i32);
        let within = self.here(ix, iz).any(|i| { let t = &self.towns[i as usize]; let c = ((t.x0 + t.n / 2) as f32, (t.z0 + t.n / 2) as f32); (x - c.0).hypot(z - c.1) < t.radius && t.laid() });
        (!within).then_some(r)
    }
    /// Is this the road out in the country, or its verge? (Under a town's own ground there may be one still, that nobody sees.)
    pub fn high_road(&self, x: i32, z: i32) -> bool {
        self.town_at(x, z).is_none() && self.road_at(x as f32 + 0.5, z as f32 + 0.5).is_some_and(|r| r.0 < r.1 + 2.0)
    }
    /// How high one stands out of doors at a spot: as the builders levelled it, or as it grew.
    pub fn level(&self, x: f32, z: f32) -> f32 {
        let (i, k) = (x.floor() as i32, z.floor() as i32);
        self.map_at(i, k).and_then(|t| Some(t.h2.at(t.ix(i, k)?) as f32 * 0.5 + 1.0)).unwrap_or_else(|| self.map.ground(x, z).0)
    }
    /// Level dry ground that nobody has built on, this far from a spot or farther.
    pub fn open_ground(&self, by: (i32, i32), far: f32) -> Option<(i32, i32)> {
        (0..500).map(|i| { let a = i as f32 * 2.4; let r = far + i as f32 * 9.0; (by.0 + (a.cos() * r) as i32, by.1 + (a.sin() * r) as i32) }).find(|(x, z)| {
            let h = |a: i32, b: i32| self.map.ground((x + a) as f32, (z + b) as f32);
            *x > 200 && *z > 200 && *x < self.map.side * 32 - 200 && *z < self.map.side * 32 - 200 && self.map_at(*x, *z).is_none() && [(0, 0), (30, 0), (-30, 0), (0, 30), (0, -30)].iter().all(|(a, b)| { let (g, w) = h(*a, *b); g > SEA + 3.0 && w <= 0.0 && (g - h(0, 0).0).abs() < 5.0 })
        })
    }
    /// The nearest dry bit of street to a spot in a town, and how high it lies: where anybody
    /// is who is somewhere in the streets and nobody has been watching.
    pub fn street_by(&self, x: i32, z: i32) -> Option<[f32; 3]> {
        let t = self.map_at(x, z)?;
        let round = |r: i32| [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)].map(move |(a, b)| (x + a * r, z + b * r));
        (0..40).flat_map(round).find_map(|(x, z)| {
            let i = t.ix(x, z)?;
            (!t.wet.at(i) && matches!(t.tile.at(i), super::town::ROAD | super::town::WALK)).then(|| [x as f32 + 0.5, t.h2.at(i) as f32 * 0.5 + 1.0, z as f32 + 0.5])
        })
    }
    /// The settlement and lot standing on this spot. (Everybody asks this all the time, and a city has thousands of them: which there are in every sixteen metres is written down.)
    pub fn lot_at(&self, x: i32, z: i32) -> Option<(u16, u16)> {
        let cell = (x >> 4, z >> 4);
        for i in self.here(x, z) {
            let t = &self.towns[i as usize];
            let n = t.lots.len();
            let on = |k: u16| {
                let l = &t.lots[k as usize].stand;
                let (w, d) = l.span();
                x >= l.x && x < l.x + w && z >= l.z && z < l.z + d && self.stands((i, k))
            };
            if n < 40 {
                if let Some(k) = (0..n as u16).find(|k| on(*k)) { return Some((i, k)) }
                continue;
            }
            let known = self.near.read().get(&i).filter(|f| f.0 == n).map(|f| f.1.get(&cell).and_then(|v| v.iter().copied().find(|k| on(*k))));
            let hit = known.unwrap_or_else(|| {
                let mut all = self.near.write();
                let f = all.entry(i).or_default();
                for k in f.0..n {
                    let l = &t.lots[k].stand;
                    let (w, d) = l.span();
                    for a in l.x >> 4..=(l.x + w - 1) >> 4 { for b in l.z >> 4..=(l.z + d - 1) >> 4 { f.1.entry((a, b)).or_default().push(k as u16); } }
                }
                f.0 = n;
                f.1.get(&cell).and_then(|v| v.iter().copied().find(|k| on(*k)))
            });
            if let Some(k) = hit { return Some((i, k)) }
        }
        None
    }
    /// From one place to another, as far as either of them is in a house where one has to know the way: out of the one into the street, and in from there; or from floor to floor.
    /// (What is not at hand yet will be in a moment, and then it is worth asking again.)
    pub fn indoors(self: &Arc<Land>, from: glam::Vec3, to: glam::Vec3) -> (Vec<glam::Vec3>, Vec<glam::Vec3>) {
        let house = |p: glam::Vec3| self.lot_at(p.x.floor() as i32, p.z.floor() as i32).filter(|l| self.has_a_guide(*l));
        let (a, b) = (house(from), house(to));
        let of = |l: (u16, u16), from: Option<glam::Vec3>, to: Option<glam::Vec3>| -> Vec<glam::Vec3> {
            let Some(p) = self.at_hand(l.0, l.1) else { return vec![] };
            let s = p.stand;
            let in_it = |q: glam::Vec3| { let (x, z) = s.unpoint(q.x, q.z); [x, q.y - s.y as f32, z] };
            let v = p.plan.guide().way(from.map(in_it), to.map(in_it)).unwrap_or_default();
            v.into_iter().map(|q| { let (x, z) = s.point(q[0], q[2]); glam::Vec3::new(x, q[1] + s.y as f32, z) }).collect()
        };
        match (a, b) {
            (None, None) => Default::default(),
            (Some(a), Some(b)) if a == b => if (from.y - to.y).abs() > 2.5 || (from.x - to.x).hypot(from.z - to.z) > 24.0 { (vec![], of(a, Some(from), Some(to))) } else { Default::default() },
            _ => (a.map_or(vec![], |l| of(l, Some(from), None)), b.map_or(vec![], |l| of(l, None, Some(to)))),
        }
    }
    /// Is that in a house where one has to know the way?
    pub fn in_a_vast_house(&self, p: glam::Vec3) -> bool {
        self.lot_at(p.x.floor() as i32, p.z.floor() as i32).is_some_and(|l| self.has_a_guide(l))
    }
    /// Is that a house so large that one goes by what is known of it? (Not where machines stand about that are in no drawing: in a works there are landings, `Society::by_the_stairs`.)
    fn has_a_guide(&self, l: (u16, u16)) -> bool {
        let q = &self.towns[l.0 as usize].lots[l.1 as usize];
        let a = q.order.arch;
        q.vast() && !super::own::machina::unmakes(a) && !super::own::machina::makes(a) && !super::own::great::is_great(a) && !super::own::nest::is_nest(a)
    }
    /// Is this lot really there?
    pub fn stands(&self, l: (u16, u16)) -> bool {
        !self.gone.lock().contains(&l)
    }

    /// A lot's finished plan, raised again if it has been let go.
    pub fn raise(&self, town: u16, lot: u16) -> Arc<Placed> {
        let k = (town, lot);
        if let Some(p) = self.plans.lock().get(k) {
            return p;
        }
        let l = &self.towns[town as usize].lots[lot as usize];
        let mut o = l.order;
        if let Some(w) = self.care.read().get(&k) {
            o.wear = *w;
        }
        let mut plan = plan::build(&o);
        for q in self.made_do.read().get(&k).into_iter().flatten() {
            plan.c.swap(q.from, q.to, q.y - l.stand.y);
        }
        let p = Arc::new(Placed { stand: l.stand, plan: Arc::new(plan) });
        if self.has_a_guide(k) { p.plan.guide(); }
        self.plans.lock().keep(k, p.clone());
        p
    }

    /// The same for whoever cannot wait for it, as the picture cannot: what is at hand. What is not will be before long, and whoever
    /// asks again then has it.
    pub fn at_hand(self: &Arc<Land>, town: u16, lot: u16) -> Option<Arc<Placed>> {
        struct Free<'a>(&'a Land);
        impl Drop for Free<'_> {
            fn drop(&mut self) {
                self.0.plans.lock().busy = false;
            }
        }
        let k = (town, lot);
        {
            let mut c = self.plans.lock();
            if let Some(p) = c.get(k) {
                return Some(p);
            }
            c.asked.insert(k);
            if std::mem::replace(&mut c.busy, true) {
                return None;
            }
        }
        let land = self.clone();
        crate::crew::run("draughtsman", move || {
            crate::crew::humble();
            let _free = Free(&land);
            // (nobody else has this land any more: the world has been put away)
            while Arc::strong_count(&land) > 1 {
                let next = land.plans.lock().asked.iter().next().copied();
                let Some(k) = next else { return };
                land.raise(k.0, k.1);
                land.plans.lock().asked.remove(&k);
            }
        });
        None
    }

    /// Forget how a lot was drawn, because it is to be drawn differently.
    pub fn redraw(&self, l: (u16, u16)) {
        self.plans.lock().by.remove(&l);
    }
    /// Use something else from some height up, in the drawing and in whatever has not been laid of it yet.
    pub fn make_do(&self, l: (u16, u16), v: &[MadeDo]) {
        self.made_do.write().entry(l).or_default().extend(v.iter().copied());
        self.redraw(l);
        if let Some(r) = self.rising.write().get_mut(&l) {
            let dug = r.dug;
            let laid = &r.laid;
            for (i, (_, s)) in Arc::make_mut(&mut r.cells).iter_mut().enumerate().skip(dug).filter(|c| !laid[c.0]) {
                if let Some(q) = v.iter().find(|q| q.from == id(*s)) {
                    let _ = i;
                    *s = st(q.to, meta(*s));
                }
            }
        }
    }

    fn road_surface(culture: u8, half: f32, x: i32, z: i32, d: f32) -> State {
        let r = hash01(31, &[x as i64, z as i64]);
        let big = half >= 3.0;
        match culture {
            METRO | KURO if half >= 2.0 => if d > half - 0.9 { PAVER_DARK } else { ASPHALT },
            CROWN if big => if r < 0.12 { PAVER_WARM } else { COBBLE },
            GRAU if big => if r < 0.2 { MOSSY_COBBLE } else { COBBLE },
            OSSU => if r < 0.3 { SAND } else { SANDSTONE },
            YUKI => GRAVEL,
            DEEP => if r < 0.3 { COARSE_DIRT } else { GRAVEL },
            _ => if big && r < 0.35 { COBBLE } else if r < 0.6 { PATH } else { GRAVEL },
        }
    }

    // ------------------------------------------------------------ stamping

    fn stamp_roads(&self, col: &mut Column, ground: &dyn Fn(i32, i32) -> i32) {
        let (ox, oz) = (col.cx * CS, col.cz * CS);
        let mut close = vec![];
        self.roads.touching(self.map.ix(col.cx, col.cz), |k| close.push(k));
        if close.is_empty() {
            return;
        }
        for z in 0..CS {
            for x in 0..CS {
                let (wx, wz) = (ox + x, oz + z);
                let Some((d, half, y, k)) = self.road_at(wx as f32 + 0.5, wz as f32 + 0.5) else { continue };
                if d > half + 1.6 || self.town_at(wx, wz).is_some() {
                    continue;
                }
                let l = &self.roads.links[k as usize];
                let c = l.culture;
                let (g, w) = self.map.ground(wx as f32 + 0.5, wz as f32 + 0.5);
                let y2 = (y * 2.0).round() as i32;
                let yi = y2.div_euclid(2);
                let wet = w > 0.0 && g < w;
                let edge = d > half;
                let stone = match c { OSSU => SANDSTONE_BRICK, CROWN => LIMESTONE_BRICK, GRAU => GOTHIC_BRICK, METRO | KURO => CONCRETE, _ => STONE_BRICK };
                let wood = matches!(c, HEARTH | SALT | YUKI | DEEP) && half < 3.0;
                if wet || g < y - 3.0 {
                    // a bridge: deck, parapet, piers down to the bed
                    let deck = if wood { SPRUCE } else { stone };
                    if edge {
                        if d <= half + 1.0 {
                            col.set(x, yi, z, deck);
                            col.set(x, yi + 1, z, st(if wood { SPRUCE } else { stone }, if wood { shape::FENCE } else { shape::WALL }));
                        }
                    } else {
                        col.set(x, yi, z, if wood { deck } else { Self::road_surface(c, half, wx, wz, d) });
                        if !wood {
                            col.set(x, yi - 1, z, st(stone, shape::SLAB_TOP));
                        }
                        for q in 1..=4 {
                            col.set(x, yi + q, z, AIR);
                        }
                    }
                    let along = (wx + wz).rem_euclid(13);
                    if along < 2 && d <= half + 0.8 {
                        let bed = g.floor() as i32;
                        for q in (bed - 2).max(1)..yi {
                            col.set(x, q, z, if wood { SPRUCE_LOG } else { stone });
                        }
                    }
                    if !wood && along == 0 && edge && d <= half + 1.0 {
                        col.set(x, yi + 2, z, LANTERN);
                    }
                } else if g > y + 6.5 {
                    // a tunnel, arched and lined, lamplit
                    let arch = 5 - ((d / (half + 1.2)).powi(3) * 2.0) as i32;
                    let ring = d > half + 0.6;
                    for q in 0..=arch + 1 {
                        let v = if q == 0 { if ring { stone } else { Self::road_surface(c, half, wx, wz, d) } } else if ring || q == arch + 1 { stone } else { AIR };
                        col.set(x, yi + q, z, v);
                    }
                    if !ring && d < 0.7 && (wx + wz).rem_euclid(11) == 0 {
                        col.set(x, yi + arch, z, st(LANTERN, 1));
                    }
                } else if !edge {
                    let top = ground(wx, wz);
                    col.set(x, top, z, Self::road_surface(c, half, wx, wz, d));
                    if y2 & 1 == 1 && top == yi && !matches!(c, HEARTH | SALT) && half >= 2.0 {
                        col.set(x, top + 1, z, st(id(Self::road_surface(c, half, wx, wz, d)), shape::SLAB));
                    } else {
                        for q in 1..=3 {
                            col.set(x, top + q, z, AIR);
                        }
                    }
                }
            }
        }
        // milestones and lamps
        for k in close {
            let l = &self.roads.links[k as usize];
            let (nx, nz) = node(&self.map, l.a);
            let (px, pz) = (nx + l.half + 2.0, nz);
            let (lx, lz) = (px.floor() as i32 - ox, pz.floor() as i32 - oz);
            if !(0..CS).contains(&lx) || !(0..CS).contains(&lz) || self.town_at(px as i32, pz as i32).is_some() || self.road_at(px, pz).is_none() {
                continue;
            }
            let g = ground(px as i32, pz as i32);
            if col.get(lx, g + 1, lz) != AIR && fast()[id(col.get(lx, g + 1, lz)) as usize].kind != crate::world::block::Kind::Plant {
                continue;
            }
            let crossing = self.roads.onward(l.a).len() > 2;
            let kind = if crossing { props::p::SIGNPOST } else if l.half >= 3.0 && l.a % 2 == 0 { props::p::STREET_LAMP } else { continue };
            col.set(lx, g + 1, lz, AIR);
            push_prop(col, kind, [px, g as f32 + 1.0, pz], 0.0, l.culture, 1, l.a as u64);
        }
    }

    /// A street over somebody else's water: what one walks on, and what keeps one on it. What holds it up is in `over`, if it is worth looking at.
    #[allow(clippy::too_many_arguments)]
    fn over_water(&self, t: &Town, col: &mut Column, sort: u8, x: i32, z: i32, wx: i32, wz: i32, y2: i32, v: State) {
        let c = t.culture;
        let y = y2.div_euclid(2);
        let boards = sort == sort::BOARDS || matches!(c, HEARTH | SALT | YUKI);
        let deck = if boards { if c == SALT { GREY_WOOD } else { SPRUCE } } else { id(v) };
        let edge = DIR.iter().any(|(a, b)| t.ix(wx + a, wz + b).is_some_and(|j| t.tile.at(j) == WILD));
        col.set(x, y, z, deck);
        if y2 & 1 == 1 && full_opaque(deck) { col.set(x, y + 1, z, st(id(deck), shape::SLAB)); }
        let under = if boards { st(SPRUCE_LOG, shape::SLAB_TOP) } else { match c { METRO => STEEL_DARK, KURO => CONCRETE_DARK, DEEP => RUST_HEAVY, _ => super::over::masonry(c).0 } };
        if y > 1 { col.set(x, y - 1, z, under); }
        if sort == sort::BOARDS {
            // (a pier: posts, and somewhere to make fast to)
            if edge && (wx + wz).rem_euclid(5) == 0 {
                col.set(x, y + 1, z, st(SPRUCE_LOG, shape::POST));
                let bed = self.map.ground(wx as f32 + 0.5, wz as f32 + 0.5).0 as i32;
                for q in (bed - 2).max(1)..y { col.set(x, q, z, SPRUCE_LOG); }
            }
        } else if edge {
            col.set(x, y + 1, z, super::ground::rail(c));
        }
    }

    fn stamp_town(&self, i: u16, col: &mut Column) {
        let t = &self.towns[i as usize];
        let (ox, oz) = (col.cx * CS, col.cz * CS);
        let c = t.culture;
        // the purse and the ways of each part of town show underfoot; a few metres at a time will do
        let wards: Vec<Option<usize>> = (0..64).map(|k| t.ward_ix(ox + k % 8 * 4 + 2, oz + k / 8 * 4 + 2)).collect();
        let near: Vec<&Street> = t
            .streets
            .iter()
            .filter(|s| {
                let r = s.half + s.walk + 2.0;
                s.a[0].min(s.b[0]) - r < (ox + CS) as f32 && s.a[0].max(s.b[0]) + r > ox as f32 && s.a[1].min(s.b[1]) - r < (oz + CS) as f32 && s.a[1].max(s.b[1]) + r > oz as f32
            })
            .collect();
        let laid = t.laid();
        let patch = super::over::Patch::of(t, col.cx, col.cz);
        for z in 0..CS {
            for x in 0..CS {
                let (wx, wz) = (ox + x, oz + z);
                let Some(k) = t.ix(wx, wz) else { continue };
                let tile = t.tile.at(k);
                let y2 = t.h2.at(k) as i32;
                let y = y2.div_euclid(2);
                if tile == WILD || tile == LOT {
                    if laid { super::ground::bank(&patch, col, tile, x, z, wx, wz, y); }
                    continue;
                }
                let half = y2 & 1 == 1;
                let ward = wards[(z / 4 * 8 + x / 4) as usize].map(|k| &t.wards[k]);
                let tier = ward.map_or(t.wealth, |w| w.tier).round().clamp(0.0, 4.0) as u8;
                if laid {
                    if super::ground::lay(&patch, col, k, x, z, wx, wz, y, ward, tier) {
                        if !dug(tile) { super::ground::bank(&patch, col, tile, x, z, wx, wz, y); }
                        if matches!(tile, RAIL_T | YARD) { if let Some(w) = super::ground::wagon(t, wx, wz) { for (q, s) in w.into_iter().enumerate() { if s != AIR { col.set(x, y + 1 + q as i32, z, s); } } } }
                        continue;
                    }
                    if tile == TOWER_T { continue }
                    if matches!(tile, ROAD | WALK) {
                        let q = super::ground::spot(&near, wx, wz);
                        let v = if tile == WALK { pavement(c, tier, DIR.iter().any(|(a, b)| t.tile_at(wx + a, wz + b) == ROAD), wx, wz) } else { q.and_then(|q| super::ground::surface(c, tier, &q, wx, wz)).unwrap_or_else(|| q.map_or(ASPHALT, |q| street(c, tier, q.d, 9.0, q.s.half.min(3.9), Run::Aslant, wx, wz))) };
                        if t.wet.at(k) { self.over_water(t, col, q.map_or(0, |q| q.s.sort), x, z, wx, wz, y2, v); continue }
                        col.set(x, y, z, v);
                        if half && full_opaque(v) { col.set(x, y + 1, z, st(id(v), shape::SLAB)); }
                        if !super::ground::bridge(&patch, col, x, z, wx, wz, y) { super::ground::bank(&patch, col, tile, x, z, wx, wz, y); }
                        continue;
                    }
                }
                let v = match tile {
                    WALL_T => {
                        town_wall(col, t, x, z, wx, wz, y);
                        continue;
                    }
                    GREEN => {
                        if c == HUSK {
                            let r = hash01(5, &[wx as i64, wz as i64]);
                            let edge = perlin2(7, wx as f32 * 0.07, wz as f32 * 0.07);
                            col.set(x, y, z, if edge > 0.22 { BIO_VEIN } else if edge > -0.05 { BIO_SINEW } else { COARSE_DIRT });
                            if r < 0.010 {
                                col.set(x, y + 1, z, st(BIO_BONE, shape::POST));
                                col.set(x, y + 2, z, st(BIO_BONE, shape::THIN));
                            } else if r < 0.018 {
                                col.set(x, y + 1, z, GLOWCAP);
                            }
                        } else {
                            // lawns in the older and richer cities, hard standing in Kurogane
                            let r = hash01(6, &[wx as i64, wz as i64]);
                            let bed = perlin2(8, wx as f32 * 0.11, wz as f32 * 0.11);
                            if let Some((ground, over)) = ward.and_then(|w| leftover(c, w, wx, wz, r, bed)) {
                                col.set(x, y, z, ground);
                                if over != AIR {
                                    col.set(x, y + 1, z, over);
                                }
                            } else if c == KURO {
                                col.set(x, y, z, if bed > 0.25 { GRAVEL } else if r < 0.06 { VENT } else { PAVER_DARK });
                            } else {
                                col.set(x, y, z, GRASS);
                                col.set(x, y - 1, z, DIRT);
                                let v = if bed > 0.42 && r < 0.6 { [TULIP, DAISY, LAVENDER, POPPY][(wx.div_euclid(6) + wz.div_euclid(6)).rem_euclid(4) as usize] } else if bed < -0.46 { HEDGE } else if r < 0.10 { SHORT_GRASS } else { AIR };
                                if v != AIR {
                                    col.set(x, y + 1, z, v);
                                }
                            }
                        }
                        continue;
                    }
                    PLAZA_T => plaza(c, tier, wx - (t.x0 + t.n / 2), wz - (t.z0 + t.n / 2)),
                    ROAD => {
                        // the nearest street says which way the markings run
                        let mut best = (f32::MAX, 0.0f32, 0.0f32, 9.0f32);
                        let mut run = Run::Aslant;
                        for s in &near {
                            let (dx, dz) = (s.b[0] - s.a[0], s.b[1] - s.a[1]);
                            let len = dx.hypot(dz);
                            let (px, pz) = (wx as f32 + 0.5 - s.a[0], wz as f32 + 0.5 - s.a[1]);
                            let u = ((px * dx + pz * dz) / len).clamp(0.0, len);
                            let d = (px - dx / len * u).hypot(pz - dz / len * u);
                            if d - s.half < best.0 - best.3 {
                                best = (d, u, len, s.half);
                                run = if dz.abs() < dx.abs() * 0.04 { Run::Crosswise } else if dx.abs() < dz.abs() * 0.04 { Run::Upright } else { Run::Aslant };
                            }
                        }
                        street(c, tier, best.0, best.1, best.3, run, wx, wz)
                    }
                    _ => pavement(c, tier, DIR.iter().any(|(a, b)| t.tile_at(wx + a, wz + b) == ROAD), wx, wz),
                };
                if t.wet.at(k) {
                    // the street goes over the water
                    let deck = match c { METRO | KURO => CONCRETE, CROWN => LIMESTONE_BRICK, GRAU => STONE_BRICK, OSSU => SANDSTONE_BRICK, _ => SPRUCE };
                    let rail = DIR.iter().any(|(a, b)| t.ix(wx + a, wz + b).is_some_and(|j| t.tile.at(j) == WILD));
                    col.set(x, y, z, if rail { deck } else { id(v) });
                    if rail {
                        col.set(x, y + 1, z, st(deck, if deck == SPRUCE { shape::FENCE } else { shape::WALL }));
                    }
                    if (wx + wz).rem_euclid(9) < 2 {
                        let bed = self.map.ground(wx as f32 + 0.5, wz as f32 + 0.5).0 as i32;
                        for q in (bed - 2).max(1)..y {
                            col.set(x, q, z, if deck == SPRUCE { SPRUCE_LOG } else { deck });
                        }
                    }
                    continue;
                }
                col.set(x, y, z, v);
                if half && full_opaque(v) {
                    col.set(x, y + 1, z, st(id(v), shape::SLAB));
                }
                if laid { super::ground::bank(&patch, col, tile, x, z, wx, wz, y); }
            }
        }
        if laid { super::over::stamp(&patch, col); }
        // ---- buildings
        for (k, l) in t.lots.iter().enumerate() {
            let (w, d) = l.stand.span();
            if l.stand.x >= ox + CS || l.stand.x + w <= ox || l.stand.z >= oz + CS || l.stand.z + d <= oz {
                continue;
            }
            if self.stands((i, k as u16)) {
                self.raise(i, k as u16).stamp(col);
            } else if let Some(r) = self.rising.read().get(&(i, k as u16)) {
                for (n, (at, s)) in r.cells.iter().enumerate() {
                    if r.laid[n] && at[0] >= ox && at[0] < ox + CS && at[2] >= oz && at[2] < oz + CS {
                        col.set(at[0] - ox, at[1], at[2] - oz, *s);
                    }
                }
            } else if l.plot > 0 && (k == 0 || t.lots[k - 1].plot != l.plot) {
                // an empty plot is staked out at the corners
                for (x, z) in [(l.stand.x, l.stand.z), (l.stand.x + w - 1, l.stand.z), (l.stand.x, l.stand.z + d - 1), (l.stand.x + w - 1, l.stand.z + d - 1)] {
                    let (a, b) = (x - ox, z - oz);
                    if (0..CS).contains(&a) && (0..CS).contains(&b) {
                        let y = (l.stand.y + 1).clamp(1, HEIGHT - 2);
                        if passable(col.get(a, y, b)) {
                            col.set(a, y, b, st(OAK, shape::POST));
                        }
                    }
                }
            }
        }
        // ---- things in the street
        for (k, (kind, x, z, face)) in t.kit.iter().enumerate() {
            let (lx, lz) = (x.floor() as i32 - ox, z.floor() as i32 - oz);
            // (where a heap lies no sheet of iron lies as well, and nothing grows: whoever is at the edge of it would be in there. As far as it goes, also where that is into the next column)
            let heap = matches!(*kind, props::p::HEAD_HEAP | props::p::PART_HEAP);
            if heap {
                for (a, b) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (lx + a, lz + b))).filter(|(a, b)| (0..CS).contains(a) && (0..CS).contains(b)) {
                    let Some(j) = t.ix(ox + a, oz + b) else { continue };
                    let y = (t.h2.at(j) as i32).div_euclid(2) + 1;
                    match t.tile.at(j) {
                        GREEN => col.set(a, y, b, AIR),
                        WILD => for q in y - 16..=y + 16 {
                            if q < 2 || q > HEIGHT - 3 { continue }
                            let s = col.get(a, q, b);
                            // (nor whatever somebody has put down there that is not a wall)
                            let lies = s != AIR && !full_opaque(s) && full_opaque(col.get(a, q - 1, b)) && col.get(a, q + 1, b) == AIR;
                            if lies || matches!(fast()[id(s) as usize].kind, crate::world::block::Kind::Plant) { col.set(a, q, b, AIR) }
                        },
                        _ => {}
                    }
                }
            }
            if !(0..CS).contains(&lx) || !(0..CS).contains(&lz) {
                continue;
            }
            let Some(j) = t.ix(x.floor() as i32, z.floor() as i32) else { continue };
            if t.wet.at(j) || t.tile.at(j) == LOT {
                continue;
            }
            let mut y = t.stands_at(*kind, j);
            if heap && t.tile.at(j) == WILD {
                // (out at the edge of a town the ground is as high as it has always been, and not as high as the town would have it)
                let (from, free) = (y as i32, |q: i32| passable(col.get(lx, q, lz)));
                let on = if free(from) { (from - 16..=from).rev().find(|q| full_opaque(col.get(lx, q - 1, lz))) } else { (from..=from + 16).find(|q| free(*q)) };
                y = on.unwrap_or(from) as f32;
            }
            let tier = t.tier_of(x.floor() as i32, z.floor() as i32).round().clamp(0.0, 4.0) as u8;
            push_prop(col, *kind, [*x, y, *z], -face * std::f32::consts::FRAC_PI_2, c, tier, hash(t.seed, &[k as i64]));
        }
        for (x, z) in &t.trees {
            if x + 6 < ox || x - 6 >= ox + CS || z + 6 < oz || z - 6 >= oz + CS {
                continue;
            }
            let Some(j) = t.ix(*x, *z) else { continue };
            let y = (t.h2.at(j) as i32).div_euclid(2);
            let s = hash(t.seed ^ 0x7EE, &[*x as i64, *z as i64]);
            let kind = match c { KURO => Tree::Cherry, YUKI => Tree::Cherry, OSSU | SALT => Tree::Palm, GRAU => Tree::Maple, METRO => Tree::Birch, _ => Tree::Oak };
            flora::grow(kind, s, false, &mut |dx, dy, dz, v| {
                // street trees are pruned high enough to walk under with a hat on
                if dy < 3 && (dx, dz) != (0, 0) {
                    return;
                }
                let (a, b, h) = (x + dx - ox, z + dz - oz, y + 1 + dy);
                if laid && patch.cleared(x + dx, h, z + dz) { return }
                if (0..CS).contains(&a) && (0..CS).contains(&b) && (1..HEIGHT).contains(&h) {
                    let was = col.get(a, h, b);
                    if was == AIR || matches!(fast()[id(was) as usize].kind, crate::world::block::Kind::Plant) {
                        col.set(a, h, b, v);
                    }
                }
            });
        }
    }
}

fn push_prop(col: &mut Column, kind: u16, pos: [f32; 3], yaw: f32, culture: u8, tier: u8, seed: u64) {
    let id = (hash(0x51DE, &[(pos[0] * 8.0) as i64, (pos[2] * 8.0) as i64, kind as i64]) & 0x7FFF_FFFF) as u32 | 1;
    col.props.push(Prop { id, kind, pos, yaw, culture, tier: tier.min(4), seed: seed as u32, fill: 1.0, owner: 0 });
}

/// The ground behind and between the buildings, and what is growing or lying on it, where a quarter has
/// a use for it that the rest of the town does not.
fn leftover(c: u8, w: &super::ward::Ward, x: i32, z: i32, r: f32, bed: f32) -> Option<(State, State)> {
    use super::ward::Quarter::*;
    let modern = matches!(c, METRO | KURO);
    Some(match w.kind {
        Slum => (if bed > 0.2 { MUD } else if r < 0.3 { GRAVEL } else { COARSE_DIRT }, if r < 0.05 { DRY_GRASS } else if r > 0.985 { st(if modern { CORRUGATED_RUST } else { GREY_WOOD }, shape::SLAB) } else { AIR }),
        Works => (if bed > 0.3 { COARSE_DIRT } else if modern { CONCRETE_DARK } else { GRAVEL }, if r > 0.992 { CRATE } else if r > 0.985 { st(if modern { STEEL_DARK } else { SPRUCE_LOG }, shape::BEAM_X) } else if bed > 0.45 && r < 0.2 { DRY_GRASS } else { AIR }),
        Harbour => (if bed > 0.1 { SAND } else { GRAVEL }, if r > 0.99 { st(ROPE_BALE, shape::SLAB) } else if r < 0.05 { DRY_GRASS } else { AIR }),
        Night if modern => (if (x + z).rem_euclid(6) == 0 { PAVER } else { PAVER_DARK }, if r > 0.994 { st(NEON_BAR_CYAN, shape::POST) } else { AIR }),
        Faith => match c {
            YUKI => (GRAVEL, if r > 0.99 { st(STONE_BRICK, shape::WALL) } else if bed > 0.4 && r < 0.3 { FERN } else { AIR }),
            KURO => return None,
            _ => (GRASS, if (x.rem_euclid(9) == 0 || z.rem_euclid(9) == 0) && r < 0.9 { HEDGE } else if r < 0.06 { DAISY } else { AIR }),
        },
        // clipped, watered, and nobody sits on it
        Villas if c != OSSU => (GRASS, if (x.rem_euclid(11) == 0) != (z.rem_euclid(13) == 0) && r < 0.92 { HEDGE } else if bed > 0.3 && r < 0.5 { [PEONY, HYDRANGEA, TULIP, WILD_ROSE][(x.div_euclid(5) + z.div_euclid(5)).rem_euclid(4) as usize] } else { AIR }),
        Garrison => (if bed > 0.0 { COARSE_DIRT } else { GRAVEL }, AIR),
        Edge if c != KURO => (GRASS, if bed > 0.1 && z.rem_euclid(2) == 0 { [LAVENDER, SUNFLOWER, TALL_GRASS][x.div_euclid(12).rem_euclid(3) as usize] } else if r < 0.2 { SHORT_GRASS } else { AIR }),
        _ => return None,
    })
}

/// Which way a street goes, for whatever is laid along it.
#[derive(Clone, Copy, PartialEq)]
enum Run { Crosswise, Upright, Aslant }

/// The roadway, `d` metres from the middle and `u` along. Nobody drives in it. In the great modern cities the
/// broad streets have a tram down the middle, and people walk where they like.
fn street(c: u8, tier: u8, d: f32, u: f32, half: f32, run: Run, x: i32, z: i32) -> State {
    let r = hash01(33, &[x as i64, z as i64]);
    if tier == 0 && c != HUSK {
        // patched with whatever was going
        let worn = perlin2(41, x as f32 * 0.16, z as f32 * 0.16);
        if worn > 0.28 {
            return if matches!(c, METRO | KURO) { if r < 0.5 { CONCRETE_DARK } else { GRAVEL } } else if c == OSSU { SAND } else if r < 0.4 { MUD } else { COARSE_DIRT };
        }
    }
    match c {
        METRO | KURO if half >= 4.0 && d < 1.0 && run != Run::Aslant => if run == Run::Crosswise { TRAM_RAIL_X } else { TRAM_RAIL_Z },
        METRO | KURO if half >= 4.0 && d < 2.0 => PAVER_DARK,
        METRO | KURO if half >= 4.0 && d < 3.0 => if c == KURO { PAVER } else { TACTILE },
        METRO => if half >= 3.0 && u < 3.5 && u > 1.5 { PAVER_WARM } else if half >= 3.0 && d > half - 1.0 { PAVER_DARK } else if half >= 3.0 { if (x.div_euclid(2) + z.div_euclid(2)) % 2 == 0 { PAVER } else { CONCRETE } } else { ASPHALT },
        KURO => if half >= 3.0 && u < 4.5 && u > 1.5 { CROSSWALK } else if half < 2.0 { PAVER_DARK } else { ASPHALT },
        CROWN => if tier >= 2 && d > half - 1.1 { STONE_BRICK } else if r < 0.10 { PAVER_WARM } else { COBBLE },
        GRAU => if r < 0.16 { MOSSY_COBBLE } else if r < 0.24 { DEEP_COBBLE } else { COBBLE },
        YUKI => if half >= 3.0 && d < 1.6 { STONE_BRICK } else { GRAVEL },
        DEEP => if tier >= 2 && half >= 2.4 { if r < 0.2 { DEEP_COBBLE } else { COBBLE } } else { GRAVEL },
        SALT => if r < 0.18 { SAND } else if r < 0.5 { GRAVEL } else { GREY_WOOD },
        OSSU => if half >= 3.0 && d > half - 1.1 { SANDSTONE_BRICK } else if r < 0.18 { SAND } else { SANDSTONE },
        HUSK => if r < 0.3 { BIO_GRATE } else { BIO_PLATE },
        _ => if tier >= 3 && half >= 2.4 { if r < 0.3 { FIELD_STONE } else { COBBLE } } else if r < 0.25 { GRAVEL } else { PATH },
    }
}

fn pavement(c: u8, tier: u8, kerb: bool, x: i32, z: i32) -> State {
    let r = hash01(34, &[x as i64, z as i64]);
    match c {
        METRO => if kerb { CURB } else if (x + z).rem_euclid(23) == 0 && tier >= 2 { TACTILE } else { PAVER },
        KURO => if kerb { CURB } else if r < 0.05 { PAVER } else { PAVER_DARK },
        CROWN => if kerb { STONE_TRIM } else if tier >= 3 { PLAZA } else { PAVER_WARM },
        GRAU => STONE_BRICK,
        YUKI => if r < 0.35 { STONE_BRICK } else { GRAVEL },
        OSSU => SANDSTONE_BRICK,
        DEEP => if r < 0.4 { COBBLE } else { GRAVEL },
        SALT => GREY_WOOD,
        HUSK => BIO_PLATE,
        _ => if r < 0.5 { PATH } else { GRAVEL },
    }
}

fn plaza(c: u8, tier: u8, dx: i32, dz: i32) -> State {
    let q = ((dx * dx + dz * dz) as f32).sqrt();
    let ring = (q as i32) % 6 == 5;
    let spoke = dx == 0 || dz == 0 || dx.abs() == dz.abs();
    match c {
        CROWN => if ring { STONE_TRIM } else if spoke { PAVER_WARM } else { PLAZA },
        METRO => if (dx.div_euclid(3) + dz.div_euclid(3)) % 2 == 0 { PAVER } else { CONCRETE_WHITE },
        KURO => if ring { CIRCUIT } else if (dx + dz) % 7 == 0 { PAVER } else { PAVER_DARK },
        GRAU => if ring || spoke { GOTHIC_BRICK } else { COBBLE },
        YUKI => if spoke || ring { STONE_BRICK } else { GRAVEL },
        OSSU => if ring { SANDSTONE_GLYPH } else if tier >= 2 && (dx + dz) % 2 == 0 { TILE_TEAL } else { SANDSTONE_BRICK },
        DEEP => if ring { COPPER } else { COBBLE },
        SALT => GREY_WOOD,
        HUSK => BIO_PLATE,
        _ => if ring { FIELD_STONE } else if tier >= 2 { COBBLE } else { PATH },
    }
}

fn town_wall(col: &mut Column, t: &Town, x: i32, z: i32, wx: i32, wz: i32, y: i32) {
    let m = match t.culture { OSSU => SANDSTONE_BRICK, CROWN => LIMESTONE_BRICK, YUKI => PLASTER_WHITE, _ => STONE_BRICK };
    let trim = match t.culture { OSSU => SANDSTONE_GLYPH, GRAU => GOTHIC_TRIM, YUKI => ROOF_BLACK, _ => STONE_TRIM };
    let h = if t.kind == Kind::Capital { 10 } else { 7 };
    let (cx, cz) = (t.x0 + t.n / 2, t.z0 + t.n / 2);
    let outer = DIR.iter().any(|(a, b)| {
        let far = (wx + a - cx).pow(2) + (wz + b - cz).pow(2) > (wx - cx).pow(2) + (wz - cz).pow(2);
        far && t.tile_at(wx + a, wz + b) != WALL_T
    });
    for q in -4..=h {
        let v = if q <= 1 { if t.culture == OSSU { SANDSTONE } else { COBBLE } } else if q == h - 1 && outer { trim } else if hash01(12, &[wx as i64, q as i64, wz as i64]) < 0.06 && t.culture == GRAU { CRACKED_BRICK } else { m };
        col.set(x, y + q, z, v);
    }
    if outer {
        if t.culture == YUKI {
            col.set(x, y + h + 1, z, st(trim, shape::SLAB));
        } else {
            col.set(x, y + h + 1, z, m);
            if (wx + wz).rem_euclid(2) == 0 {
                col.set(x, y + h + 2, z, st(m, shape::SLAB));
            }
        }
    } else if (wx + wz * 3).rem_euclid(19) == 0 {
        col.set(x, y + h + 1, z, TORCH);
    }
}

impl Overlay for Land {
    fn felled(&self, gx: i32, gz: i32) -> bool {
        self.felled.read().contains_key(&(gx, gz))
    }
    fn grade(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        let (ix, iz) = (x.floor() as i32, z.floor() as i32);
        let mut out: Option<(f32, f32)> = None;
        for i in self.here(ix, iz) {
            let t = &self.towns[i as usize];
            if let Some(k) = t.ix(ix, iz) {
                let w = t.hold.at(k) as f32 / 255.0;
                if w > 0.0 && out.is_none_or(|o| w > o.1) {
                    out = Some(((t.h2.at(k) as i32).div_euclid(2) as f32 + 0.5, w));
                }
            }
        }
        if out.is_some_and(|o| o.1 >= 0.99) {
            return out;
        }
        if let Some((d, half, y, _)) = self.road_at(x, z) {
            let reach = half + 1.0;
            if d < reach + 9.0 {
                let (g, w) = self.map.ground(x, z);
                // bridges and tunnels leave the land alone
                if !(w > 0.0 && g < w || g < y - 3.0 || g > y + 6.5) {
                    let k = 1.0 - ((d - reach) / 9.0).clamp(0.0, 1.0);
                    let k = k * k * (3.0 - 2.0 * k);
                    let y = (y * 2.0).round() as i32;
                    let v = (y.div_euclid(2) as f32 + 0.5, k);
                    out = match out {
                        // where a road enters a town the town's streets take over gradually
                        Some(o) => Some(((o.0 * o.1 + v.0 * v.1 * (1.0 - o.1)) / (o.1 + v.1 * (1.0 - o.1)).max(0.01), o.1.max(v.1))),
                        None => Some(v),
                    };
                }
            }
        }
        out
    }

    fn cleared(&self, x: i32, z: i32) -> bool {
        for i in self.here(x, z) {
            let t = &self.towns[i as usize];
            if let Some(k) = t.ix(x, z) {
                if t.hold.at(k) > 170 {
                    return true;
                }
            }
        }
        self.road_at(x as f32 + 0.5, z as f32 + 0.5).is_some_and(|r| r.0 < r.1 + 1.8)
    }

    fn stamp(&self, col: &mut Column, ground: &dyn Fn(i32, i32) -> i32) {
        if col.cx < 0 || col.cz < 0 || col.cx >= self.map.side || col.cz >= self.map.side {
            return;
        }
        // what has been carried off is not there; and whatever has been built there since is, the road like the rest
        for (p, s) in self.worked.read().get(&(col.cx, col.cz)).into_iter().flatten() {
            col.set(p[0] & 31, p[1], p[2] & 31, *s);
        }
        self.stamp_roads(col, ground);
        for i in self.index.at(self.map.ix(col.cx, col.cz)) {
            self.stamp_town(i, col);
        }
    }

    fn skyline(&self, x0: f32, z0: f32, x1: f32, z1: f32, detail: u8, out: &mut Vec<Mass>) {
        let mut seen = FxHashSet::default();
        for cz in (z0 / CELL) as i32..=((z1 - 1.0) / CELL) as i32 {
            for cx in (x0 / CELL) as i32..=((x1 - 1.0) / CELL) as i32 {
                for i in self.index.at(self.map.ix(cx, cz)) {
                    if !seen.insert(i) {
                        continue;
                    }
                    let t = &self.towns[i as usize];
                    if detail == 2 && t.kind != Kind::Capital {
                        continue;
                    }
                    for r in t.runs.iter() {
                        let (x, z) = ((r.a[0] + r.b[0]) * 0.5, (r.a[1] + r.b[1]) * 0.5);
                        if x < x0 || x >= x1 || z < z0 || z >= z1 { continue }
                        out.extend(super::over::from_afar(t, r).into_iter().filter(|m| { let tall = m.hi[1] - m.lo[1]; match detail { 0 => true, 1 => tall > 3.0, _ => tall > 14.0 } }));
                    }
                    for (k, l) in t.lots.iter().enumerate() {
                        let ((x, z), (w, d)) = ((l.stand.x as f32, l.stand.z as f32), l.stand.span());
                        if x + (w as f32) < x0 || x >= x1 || z + (d as f32) < z0 || z >= z1 || !self.stands((i, k as u16)) {
                            continue;
                        }
                        // (each part of a house belongs to the ground its middle stands on)
                        let mid = |m: &Mass, i: usize| (m.lo[i] + m.hi[i]) * 0.5;
                        for m in l.mass.iter().filter(|m| (x0..x1).contains(&mid(m, 0)) && (z0..z1).contains(&mid(m, 2))) {
                            let tall = m.hi[1] - m.lo[1];
                            let keep = match detail { 0 => true, 1 => tall > 3.0, _ => tall > 14.0 };
                            if keep {
                                out.push(*m);
                            }
                        }
                    }
                }
            }
        }
    }

    fn paint(&self, x: f32, z: f32) -> Option<State> {
        let (ix, iz) = (x as i32, z as i32);
        for i in self.here(ix, iz) {
            let t = &self.towns[i as usize];
            let Some(k) = t.ix(ix, iz) else { continue };
            let tier = t.wealth.round() as u8;
            match t.tile.at(k) {
                WILD => {}
                q if q > GREEN => return super::ground::from_afar(t, q, ix, iz),
                ROAD => return Some(id(street(t.culture, tier, 3.0, 9.0, 3.0, Run::Aslant, ix, iz))),
                WALK => return Some(id(pavement(t.culture, tier, false, ix, iz))),
                PLAZA_T => return Some(id(plaza(t.culture, tier, 1, 2))),
                GREEN => return Some(match t.culture { HUSK => BIO_SINEW, KURO => PAVER_DARK, _ => GRASS }),
                WALL_T => return Some(STONE_BRICK),
                _ => {
                    let l = self.lot_at(ix, iz).map(|(_, l)| t.lots[l as usize].order.arch);
                    if l == Some(arch::FIELD) {
                        return Some(if t.lots[0].order.seed % 2 == 0 { HAY } else { FARMLAND });
                    }
                    return None;
                }
            }
        }
        let r = self.road_at(x, z)?;
        (r.0 < r.1 + 1.0).then(|| Self::road_surface(self.roads.links[r.3 as usize].culture, r.1, ix, iz, 1.0)).map(id)
    }
}

/// A quick census of what was built.
pub fn census(l: &Land) -> String {
    let mut by: std::collections::BTreeMap<&str, usize> = Default::default();
    let (mut lots, mut beds) = (0, 0);
    for t in &l.towns {
        for q in &t.lots {
            *by.entry(ARCHES[q.order.arch as usize].name).or_default() += 1;
            lots += 1;
            beds += q.beds_for_locals();
        }
    }
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by_key(|k| std::cmp::Reverse(k.1));
    format!("{} settlements, {lots} buildings of {} kinds, {beds} beds, {:.0} km of road", l.towns.len(), v.len(), l.roads.links.len() as f32 * 0.036)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use crate::world::gen::Generator;

    /// What has been taken down is not there, whoever asks: the lot under a better house is the better house's.
    #[test]
    fn what_is_gone_is_gone() {
        let s = crate::life::society::tests::world(5);
        let (t, l) = s.land.towns.iter().find_map(|t| t.lots.iter().position(|l| l.plot == 0).map(|l| (t.place, l as u16))).expect("a house");
        let q = s.land.towns[t as usize].lots[l as usize].stand;
        let (w, d) = q.span();
        let mid = (q.x + w / 2, q.z + d / 2);
        assert_eq!(s.land.lot_at(mid.0, mid.1), Some((t, l)));
        s.land.gone.lock().insert((t, l));
        assert_ne!(s.land.lot_at(mid.0, mid.1), Some((t, l)), "it is still said to stand there");
    }

    /// On ground that is nobody's there lies a sheet of iron here, and dry grass grows there; but not in a heap, or whoever lies at the edge of it would lie in the iron. And a heap lies on the ground, neither
    /// above it nor in it, and is to be found there by whoever goes by the books of the town.
    #[test]
    fn nothing_lies_in_a_heap() {
        let s = crate::life::society::tests::world(5);
        let (land, mut cols) = (s.land.clone(), FxHashMap::<(i32, i32), Column>::default());
        let g = Generator { map: land.map.clone(), over: Some(land.clone()) };
        let (mut n, mut lies, mut hangs) = (0, vec![], vec![]);
        for t in land.towns.iter().filter(|t| matches!(t.culture, METRO | KURO)) {
            for (kind, x, z, _) in t.kit.iter().filter(|k| matches!(k.0, props::p::HEAD_HEAP | props::p::PART_HEAP)) {
                let (wx, wz) = (x.floor() as i32, z.floor() as i32);
                let j = t.ix(wx, wz).expect("in the town");
                if t.wet.at(j) || t.tile.at(j) == LOT { continue }
                for c in (-1..=1).flat_map(|a| (-1..=1).map(move |b| ((wx + a) >> 5, (wz + b) >> 5))) { cols.entry(c).or_insert_with(|| g.column(c.0, c.1)); }
                let at = |x: i32, y: i32, z: i32| cols[&(x >> 5, z >> 5)].get(x & 31, y, z & 31);
                let Some(q) = cols[&(wx >> 5, wz >> 5)].props.iter().find(|q| q.kind == *kind && (q.pos[0] - x).abs() + (q.pos[2] - z).abs() < 0.01) else { hangs.push(format!("none at {wx} {wz}")); continue };
                n += 1;
                let (foot, by_the_books) = (q.pos[1], t.stands_at(*kind, j));
                // (whoever lies in one is looked for so far above and below where they are by the books, and further: `Stage::the_thing`)
                if (foot - by_the_books).abs() > 16.0 || passable(at(wx, foot.ceil() as i32 - 1, wz)) || !passable(at(wx, foot.floor() as i32, wz)) && foot.fract() == 0.0 {
                    hangs.push(format!("at {wx} {foot} {wz}, by the books {by_the_books}, tile {}, held {}", t.tile.at(j), t.hold.at(j)));
                }
                for (a, b) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (wx + a, wz + b))).filter(|q| matches!(t.tile_at(q.0, q.1), GREEN | WILD)) {
                    let v = at(a, foot.floor() as i32, b);
                    if v != AIR && !full_opaque(v) { lies.push(format!("{} at {a} {foot} {b}, tile {}", id(v), t.tile_at(a, b))) }
                }
            }
        }
        eprintln!("{n} heaps; what lies in them: {lies:?}; and these do not lie on the ground: {hangs:?}");
        assert!(n > 6 && lies.is_empty() && hangs.is_empty(), "{n} heaps; what lies in them: {lies:?}; and these do not lie on the ground: {hangs:?}");
    }

    /// Whoever digs there first, a road that is laid afterwards has no holes in it.
    #[test]
    fn a_road_goes_over_old_diggings() {
        let s = crate::life::society::tests::world(5);
        let (land, seed) = (s.land.clone(), s.land.map.seed);
        let g = Generator { map: land.map.clone(), over: Some(land.clone()) };
        // a stretch of it out in the country, and every block of its surface in one column
        let (c, before, dug) = land.roads.all().into_iter().find_map(|(a, b)| {
            let (p, q) = (node(&land.map, a), node(&land.map, b));
            let (x, z) = unbend(seed, (p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5);
            let c = (x as i32 >> 5, z as i32 >> 5);
            if land.map_at(x as i32, z as i32).is_some() || !land.high_road(x as i32, z as i32) {
                return None;
            }
            let col = g.column(c.0, c.1);
            let dug: Vec<([i32; 3], State)> = (0..CS * CS).filter_map(|i| {
                let (wx, wz) = (c.0 * CS + (i & 31), c.1 * CS + (i >> 5));
                let (d, half, _, k) = land.roads.at(&land.map, wx as f32 + 0.5, wz as f32 + 0.5).filter(|r| r.0 <= r.1)?;
                let y = g.height(wx, wz).0;
                (col.get(i & 31, y, i >> 5) == Land::road_surface(land.roads.links[k as usize].culture, half, wx, wz, d)).then_some(([wx, y, wz], AIR))
            }).collect();
            (dug.len() > 20).then_some((c, col, dug))
        }).expect("a road over dry land");
        land.worked.write().insert(c, dug.clone());
        let after = g.column(c.0, c.1);
        let holes = dug.iter().filter(|(p, _)| after.get(p[0] & 31, p[1], p[2] & 31) != before.get(p[0] & 31, p[1], p[2] & 31)).count();
        assert_eq!(holes, 0, "of {} blocks of road", dug.len());
    }

    #[test]
    fn a_settled_world() {
        let t0 = std::time::Instant::now();
        let map = Arc::new(Map::to_try(5));
        let h = History::write(&map);
        let land = Arc::new(Land::settle(map.clone(), h, &|_, _| {}));
        eprintln!("settled in {:.0} ms: {}", t0.elapsed().as_secs_f32() * 1e3, census(&land));
        // roads reach every living place
        let r = &land.roads;
        let cap: Vec<_> = land.history.places.iter().filter(|p| p.kind == Kind::Capital).collect();
        let joined = cap.iter().skip(1).filter(|p| r.route(r.door(cap[0].id as usize), r.door(p.id as usize)).is_some()).count();
        assert!(joined >= 7, "only {joined} capitals can be reached by road");
        // no road climbs like a stair
        let steep = r.links.iter().filter(|l| (l.ya - l.yb).abs() > 9.0).count();
        assert!(steep * 40 < r.links.len(), "{steep} of {} links are cliffs", r.links.len());
        // a column in the middle of a capital
        let g = Generator { map, over: Some(land.clone()) };
        let c = cap[1];
        let t1 = std::time::Instant::now();
        let mut n = 0;
        for a in -3..3 {
            for b in -3..3 {
                let col = g.column(c.x / 32 + a, c.z / 32 + b);
                n += col.props.len();
            }
        }
        eprintln!("36 columns of {} in {:.0} ms, {n} props", c.name, t1.elapsed().as_secs_f32() * 1e3);
        assert!(n > 500);
        let _ = Rng::new(1);
    }
}
