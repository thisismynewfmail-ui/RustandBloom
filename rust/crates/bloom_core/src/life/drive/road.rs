//! Streets as somebody with wheels sees them: where one can go, which side to keep to, and where a
//! car may be left standing.
//!
//! A town's streets are ribbons on a grid of tiles (`civ/town.rs`). Here they become a graph: a node
//! wherever two meet, a link wherever the ground between two nodes really is open, a ring round the
//! middle of a square that has something standing in it. Kerbs are `Slot`s.

use super::keeps_left;
use crate::civ::land::Land;
use crate::civ::town::{Town, LOT, PLAZA_T, ROAD, WALK, WILD};
use crate::rng::hash01;
use glam::Vec2;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct Link {
    pub a: u32,
    pub b: u32,
    pub half: f32,
    pub long: f32,
}

/// Somewhere to leave a vehicle by the kerb.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub at: Vec2,
    /// which way traffic goes on that side
    pub dir: Vec2,
    pub link: u32,
    /// how far along it, metres
    pub u: f32,
}

pub struct Net {
    pub left: bool,
    pub nodes: Vec<Vec2>,
    pub links: Vec<Link>,
    from: Vec<Vec<u32>>,
    pub slots: Vec<Slot>,
}

pub fn right(f: Vec2) -> Vec2 {
    Vec2::new(-f.y, f.x)
}

/// How far from the middle of a street one drives.
pub fn lane(half: f32) -> f32 {
    if half >= 2.9 { (half * 0.40).min(1.9) } else if half < TRACK + 0.1 { 0.0 } else { 0.35 }
}

/// How fast people go down a street of that width.
pub fn pace(half: f32) -> f32 {
    if half >= 4.0 { 9.5 } else if half >= 2.9 { 8.0 } else if half < TRACK + 0.1 { 3.4 } else { 5.0 }
}

/// Half the width of a way that is no street: over the grass, across the pavement.
const TRACK: f32 = 1.45;

/// Ground in half-blocks, as it is built.
fn height(t: &Town, i: usize) -> i32 {
    let h = t.h2[i] as i32;
    if t.wet[i] { h.div_euclid(2) * 2 } else { h }
}

impl Net {
    pub fn of(t: &Town) -> Net {
        let mut n = Net { left: keeps_left(t.culture), nodes: vec![], links: vec![], from: vec![], slots: vec![] };
        // (a street goes over water on a deck, which has no half steps in it)
        let open = |p: Vec2| t.ix(p.x.floor() as i32, p.y.floor() as i32).is_some_and(|i| t.tile[i] == ROAD || t.tile[i] == PLAZA_T && !t.wet[i]);
        let high = |p: Vec2| t.ix(p.x.floor() as i32, p.y.floor() as i32).map_or(0, |i| height(t, i));
        let ends: Vec<(Vec2, Vec2)> = t.streets.iter().map(|s| (Vec2::from(s.a), Vec2::from(s.b))).collect();
        // ---- a ring round the square, when there is room for one
        let mid = Vec2::new((t.x0 + t.n / 2) as f32, (t.z0 + t.n / 2) as f32);
        let round = |r: f32, k: usize| mid + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 16.0) * r;
        let square = (2..30).rev().map(|r| r as f32).find(|r| (0..16).filter(|k| t.ix(round(*r, *k).x as i32, round(*r, *k).y as i32).is_some_and(|i| t.tile[i] == PLAZA_T)).count() >= 12);
        let ring = square.and_then(|most| (0..14).map(|i| most - 0.5 - i as f32 * 0.5).filter(|r| *r > 4.5).find(|r| (0..64).all(|k| [-1.1, 0.0, 1.1].iter().all(|d| open(mid + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 64.0) * (r + d))))));
        let node = |nodes: &mut Vec<Vec2>, p: Vec2| -> u32 {
            match nodes.iter().position(|q| (*q - p).length_squared() < 2.0) {
                Some(i) => i as u32,
                None => { nodes.push(p); nodes.len() as u32 - 1 }
            }
        };
        let mut gates: Vec<Vec2> = vec![];
        for (i, (a, b)) in ends.iter().enumerate() {
            let long = (*b - *a).length();
            if long < 3.0 {
                continue;
            }
            let d = (*b - *a) / long;
            let mut cuts = vec![0.0, long];
            for (j, (c, e)) in ends.iter().enumerate() {
                if i == j {
                    continue;
                }
                let long2 = (*e - *c).length().max(0.1);
                let d2 = (*e - *c) / long2;
                let cross = d.perp_dot(d2);
                if cross.abs() < 0.2 {
                    continue;
                }
                let w = *c - *a;
                let (u, v) = (w.perp_dot(d2) / cross, w.perp_dot(d) / cross);
                let (mi, mj) = (t.streets[i].half + 3.0, t.streets[j].half + 3.0);
                if u > -mj && u < long + mj && v > -mi && v < long2 + mi {
                    cuts.push(u);
                }
            }
            if let Some(r) = ring {
                // where it goes in and out of the square
                let w = *a - mid;
                let (h, k) = (w.dot(d), w.length_squared() - r * r);
                if h * h > k {
                    for u in [-h - (h * h - k).sqrt(), -h + (h * h - k).sqrt()] {
                        if u > 0.0 && u < long {
                            cuts.push(u);
                            gates.push(*a + d * u);
                        }
                    }
                }
            }
            cuts.sort_by(f32::total_cmp);
            // a bare end a step short of a crossing is that crossing
            cuts.dedup_by(|b, a| { let near = *b - *a < 2.0; if near && (*a == 0.0) { *a = *b } near });
            for w in cuts.windows(2) {
                let (u0, u1) = (w[0], w[1]);
                let half = t.streets[i].half;
                let free = |u: f32| { let p = *a + d * u; [-0.9, 0.0, 0.9].iter().all(|q| open(p + right(d) * *q)) && (high(p) - high(p + d)).abs() <= 1 };
                // what of it is really open, end to end
                let steps = ((u1 - u0) / 1.0).ceil().max(1.0) as i32;
                let mut run: Option<f32> = None;
                for k in 0..=steps + 1 {
                    let u = u0 + (u1 - u0) * (k as f32 / steps as f32).min(1.0);
                    let ok = k <= steps && free(u.clamp(u0 + 0.05, u1 - 0.05));
                    if ok {
                        run.get_or_insert(u);
                    } else if let Some(s) = run.take() {
                        let e = if k > steps { u1 } else { u0 + (u1 - u0) * ((k - 1) as f32 / steps as f32) };
                        if e - s > 2.5 {
                            let (p, q) = (node(&mut n.nodes, *a + d * s), node(&mut n.nodes, *a + d * e));
                            if p != q {
                                n.links.push(Link { a: p, b: q, half, long: (n.nodes[p as usize] - n.nodes[q as usize]).length() });
                            }
                        }
                    }
                }
            }
        }
        if let Some(r) = ring {
            // the ring goes from gate to gate
            let mut at: Vec<f32> = (0..16).map(|k| k as f32 * std::f32::consts::TAU / 16.0).collect();
            at.retain(|a| gates.iter().all(|g| ((*g - mid).to_angle() - a).sin().abs() > 0.16 || (*g - mid).dot(Vec2::from_angle(*a)) < 0.0));
            at.extend(gates.iter().map(|g| (*g - mid).to_angle().rem_euclid(std::f32::consts::TAU)));
            at.sort_by(f32::total_cmp);
            let ids: Vec<u32> = at.iter().map(|a| node(&mut n.nodes, mid + Vec2::from_angle(*a) * r)).collect();
            for k in 0..ids.len() {
                let (p, q) = (ids[k], ids[(k + 1) % ids.len()]);
                if p != q {
                    n.links.push(Link { a: p, b: q, half: 2.2, long: (n.nodes[p as usize] - n.nodes[q as usize]).length() });
                }
            }
        }
        n.from = vec![vec![]; n.nodes.len()];
        for (i, l) in n.links.iter().enumerate() {
            n.from[l.a as usize].push(i as u32);
            n.from[l.b as usize].push(i as u32);
        }
        // ---- kerbs
        for (i, l) in n.links.iter().enumerate() {
            if l.half < 2.4 || l.long < 11.0 {
                continue;
            }
            let (a, b) = (n.nodes[l.a as usize], n.nodes[l.b as usize]);
            let d = (b - a) / l.long;
            // a narrow street has cars on one side only
            let both = l.half >= 3.6;
            let one = if hash01(t.seed ^ 0x51D, &[a.x as i64, a.y as i64]) < 0.5 { 1.0 } else { -1.0 };
            for q in [-1.0f32, 1.0] {
                if !both && q != one {
                    continue;
                }
                let mut u = 6.5;
                while u < l.long - 5.5 {
                    let p = a + d * u + right(d) * q * (l.half - 1.08);
                    let level = [-2.0, 0.0, 2.0].iter().all(|s| { let e = p + d * *s; open(e) && high(e) == high(p) });
                    let kerb = p + right(d) * q * 1.9;
                    let edge = t.ix(kerb.x.floor() as i32, kerb.y.floor() as i32).is_some_and(|i| matches!(t.tile[i], WALK | LOT | WILD));
                    if level && edge {
                        n.slots.push(Slot { at: p, dir: if (q > 0.0) != n.left { d } else { -d }, link: i as u32, u });
                        u += 6.2;
                    } else {
                        u += 1.0;
                    }
                }
            }
        }
        n
    }

    /// Join what the streets leave apart, over grass and pavement if need be, the way drivers do.
    pub fn tie(&mut self, t: &Town) {
        // two metres to a cell: what it costs to cross, nought where nobody can
        let n = (t.n / 2) as usize;
        let mut cost = vec![0u8; n * n];
        for (k, c) in cost.iter_mut().enumerate() {
            let (x, z) = ((k % n) as i32 * 2, (k / n) as i32 * 2);
            let mut worst = 0u8;
            let (mut lo, mut hi) = (i32::MAX, i32::MIN);
            for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let Some(i) = t.ix(t.x0 + x + a, t.z0 + z + b) else { worst = 255; break };
                worst = worst.max(match t.tile[i] { ROAD => 2, _ if t.wet[i] => 255, PLAZA_T => 3, WALK => 6, crate::civ::town::GREEN => 11, WILD if t.hold[i] > 40 => 15, _ => 255 });
                (lo, hi) = (lo.min(height(t, i)), hi.max(height(t, i)));
            }
            *c = if worst == 255 || hi - lo > 1 { 0 } else { worst };
        }
        for (x, z) in &t.trees {
            let (a, b) = ((x - t.x0) / 2, (z - t.z0) / 2);
            if a >= 0 && b >= 0 && (a as usize) < n && (b as usize) < n {
                cost[b as usize * n + a as usize] = 0;
            }
        }
        let cell = |p: Vec2| { let (a, b) = (((p.x - t.x0 as f32) * 0.5) as i32, ((p.y - t.z0 as f32) * 0.5) as i32); (a >= 0 && b >= 0 && (a as usize) < n && (b as usize) < n).then(|| b as usize * n + a as usize) };
        let spot = |k: usize| Vec2::new(t.x0 as f32 + (k % n) as f32 * 2.0 + 1.0, t.z0 as f32 + (k / n) as f32 * 2.0 + 1.0);
        for _ in 0..12 {
            // the pieces
            let mut piece = vec![u32::MAX; self.nodes.len()];
            let mut size = vec![];
            for k in 0..self.nodes.len() {
                if piece[k] != u32::MAX {
                    continue;
                }
                let me = size.len() as u32;
                let (mut open, mut long) = (vec![k as u32], 0.0);
                while let Some(q) = open.pop() {
                    if piece[q as usize] != u32::MAX {
                        continue;
                    }
                    piece[q as usize] = me;
                    for l in &self.from[q as usize] {
                        let l = &self.links[*l as usize];
                        long += l.long;
                        open.push(if l.a == q { l.b } else { l.a });
                    }
                }
                size.push(long);
            }
            let Some(main) = (0..size.len()).max_by(|a, b| size[*a].total_cmp(&size[*b])) else { return };
            if size.iter().enumerate().all(|(i, s)| i == main || *s < 24.0) {
                return;
            }
            // whose cell is whose
            let mut whose = vec![0u32; n * n];
            for l in &self.links {
                let (a, b) = (self.nodes[l.a as usize], self.nodes[l.b as usize]);
                let p = piece[l.a as usize];
                if p as usize != main && size[p as usize] < 24.0 {
                    continue;
                }
                for k in 0..=(l.long as i32) {
                    if let Some(c) = cell(a.lerp(b, k as f32 / l.long.max(1.0))) {
                        whose[c] = p + 1;
                    }
                }
            }
            let mut best = vec![u32::MAX; n * n];
            let mut came = vec![u32::MAX; n * n];
            let mut heap = BinaryHeap::new();
            for (k, w) in whose.iter().enumerate() {
                if *w == main as u32 + 1 {
                    best[k] = 0;
                    heap.push((Reverse(0u32), k as u32));
                }
            }
            let mut found = None;
            while let Some((Reverse(c), k)) = heap.pop() {
                let k = k as usize;
                if c > best[k] {
                    continue;
                }
                if whose[k] != 0 && whose[k] != main as u32 + 1 {
                    found = Some(k);
                    break;
                }
                if c > 2600 {
                    break;
                }
                let (x, z) = ((k % n) as i32, (k / n) as i32);
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                    let (a, b) = (x + dx, z + dz);
                    if a < 0 || b < 0 || a >= n as i32 || b >= n as i32 {
                        continue;
                    }
                    let m = b as usize * n + a as usize;
                    if cost[m] == 0 || dx != 0 && dz != 0 && (cost[z as usize * n + a as usize] == 0 || cost[b as usize * n + x as usize] == 0) {
                        continue;
                    }
                    let (i, j) = (t.ix(t.x0 + x * 2, t.z0 + z * 2), t.ix(t.x0 + a * 2, t.z0 + b * 2));
                    if i.zip(j).is_none_or(|(i, j)| (height(t, i) - height(t, j)).abs() > 2) {
                        continue;
                    }
                    // close to a wall is no place for a car
                    let tight = (0..4).filter(|q| { let (c, d) = [(a + 1, b), (a - 1, b), (a, b + 1), (a, b - 1)][*q]; c < 0 || d < 0 || c >= n as i32 || d >= n as i32 || cost[d as usize * n + c as usize] == 0 }).count() as u32;
                    let c = c + (cost[m] as u32 + tight * 9) * if dx != 0 && dz != 0 { 3 } else { 2 };
                    if c < best[m] {
                        best[m] = c;
                        came[m] = k as u32;
                        heap.push((Reverse(c), m as u32));
                    }
                }
            }
            let Some(mut k) = found else { return };
            let mut way = vec![k];
            while came[k] != u32::MAX {
                k = came[k] as usize;
                way.push(k);
            }
            // pulled straight where there is nothing in between
            let clear = |a: usize, b: usize| { let (p, q) = (spot(a), spot(b)); let m = (p - q).length().ceil().max(1.0) as i32; (0..=m).all(|i| { let o = p.lerp(q, i as f32 / m as f32); let s = right((q - p).normalize_or_zero()) * 1.0; [o, o + s, o - s].iter().all(|o| cell(*o).is_some_and(|c| cost[c] != 0 && cost[c] <= cost[a].max(cost[b]).max(6))) }) };
            let mut line = vec![way[0]];
            let mut i = 0;
            while i + 1 < way.len() {
                let j = (i + 1..way.len()).rev().find(|j| *j == i + 1 || clear(way[i], way[*j])).unwrap_or(i + 1);
                line.push(way[j]);
                i = j;
            }
            // on to the streets at either end
            let (first, last) = (self.near(spot(line[0])), self.near(spot(line[line.len() - 1])));
            let ends = [first.map(|n| self.split(n.0, n.1)), None];
            let mut at = ends[0].unwrap_or(0);
            for (i, k) in line.iter().enumerate() {
                let end = i + 1 == line.len();
                let to = if end { last.and_then(|_| self.near(spot(*k))).map(|n| self.split(n.0, n.1)).unwrap_or(at) } else { self.nodes.push(spot(*k)); self.from.push(vec![]); self.nodes.len() as u32 - 1 };
                if to != at {
                    self.link(at, to, TRACK);
                }
                at = to;
            }
        }
    }
    fn link(&mut self, a: u32, b: u32, half: f32) {
        let long = (self.nodes[a as usize] - self.nodes[b as usize]).length();
        self.links.push(Link { a, b, half, long });
        let i = self.links.len() as u32 - 1;
        self.from[a as usize].push(i);
        self.from[b as usize].push(i);
    }
    /// A node on a link, so far along it. The kerbs further on move over to the new half.
    fn split(&mut self, l: u32, u: f32) -> u32 {
        let k = &self.links[l as usize];
        let (a, b, half, long) = (k.a, k.b, k.half, k.long);
        if u < 1.5 {
            return a;
        }
        if u > long - 1.5 {
            return b;
        }
        self.nodes.push(self.nodes[a as usize].lerp(self.nodes[b as usize], u / long));
        self.from.push(vec![l]);
        let m = self.nodes.len() as u32 - 1;
        self.from[b as usize].retain(|i| *i != l);
        let k = &mut self.links[l as usize];
        (k.b, k.long) = (m, u);
        self.link(m, b, half);
        let new = self.links.len() as u32 - 1;
        for s in self.slots.iter_mut().filter(|s| s.link == l && s.u > u) {
            (s.link, s.u) = (new, s.u - u);
        }
        m
    }

    /// The street somebody is on: which link, how far along, and how far off the middle.
    pub fn near(&self, p: Vec2) -> Option<(u32, f32, f32)> {
        self.links
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let (a, b) = (self.nodes[l.a as usize], self.nodes[l.b as usize]);
                let d = (b - a) / l.long.max(0.01);
                let u = (p - a).dot(d).clamp(0.0, l.long);
                (i as u32, u, (p - a - d * u).length())
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
    }

    /// Lengths of the ways from a place on the net, along with how one came.
    fn search(&self, from: (u32, f32), (facing, round): (Vec2, f32), to: (u32, f32, Option<Vec2>)) -> Option<Vec<(u32, bool)>> {
        // a state is a link and the way one goes along it: true from a to b
        let id = |l: u32, fwd: bool| (l as usize) * 2 + fwd as usize;
        let dir = |l: u32| { let k = &self.links[l as usize]; (self.nodes[k.b as usize] - self.nodes[k.a as usize]) / k.long.max(0.01) };
        let goal = |l: u32, fwd: bool| l == to.0 && to.2.is_none_or(|d| (dir(l).dot(d) > 0.0) == fwd);
        let mut best = vec![f32::MAX; self.links.len() * 2];
        let mut came = vec![u32::MAX; self.links.len() * 2];
        let mut heap = BinaryHeap::new();
        let key = |c: f32| Reverse((c * 100.0) as u64);
        for fwd in [true, false] {
            let turn = if (dir(from.0).dot(facing) >= 0.0) == fwd { 0.0 } else { round };
            if turn > 105.0 {
                // (a lorry does not turn in a street at all)
                continue;
            }
            let ahead = if fwd { to.1 - from.1 } else { from.1 - to.1 };
            if goal(from.0, fwd) && ahead > 7.0 {
                heap.push((key(turn + ahead), u32::MAX, id(from.0, fwd) as u32, true));
            }
            let l = &self.links[from.0 as usize];
            let c = turn + if fwd { l.long - from.1 } else { from.1 };
            best[id(from.0, fwd)] = c;
            heap.push((key(c), u32::MAX, id(from.0, fwd) as u32, false));
        }
        while let Some((Reverse(c), _, s, done)) = heap.pop() {
            let c = c as f32 / 100.0;
            if done {
                // there: and back along the way one came
                let mut v = vec![(s / 2, s % 2 == 1)];
                let mut k = s;
                if goal(from.0, k % 2 == 1) && k / 2 == from.0 && came[k as usize] == u32::MAX {
                    return Some(v);
                }
                while came[k as usize] != u32::MAX && v.len() < 200 {
                    k = came[k as usize];
                    v.push((k / 2, k % 2 == 1));
                }
                v.reverse();
                return Some(v);
            }
            if c > best[s as usize] + 0.02 {
                continue;
            }
            let (l, fwd) = (s / 2, s % 2 == 1);
            let k = &self.links[l as usize];
            let at = if fwd { k.b } else { k.a };
            let d = dir(l) * if fwd { 1.0 } else { -1.0 };
            for &m in &self.from[at as usize] {
                let q = &self.links[m as usize];
                let go = q.a == at;
                let e = dir(m) * if go { 1.0 } else { -1.0 };
                let bend = d.dot(e);
                // turning round in the road is a last resort
                let turn = if m == l || bend < -0.85 { round } else { (1.0 - bend) * 5.0 };
                let slow = 8.0 / pace(q.half);
                let t = id(m, go);
                if goal(m, go) {
                    let left = if go { to.1 } else { q.long - to.1 };
                    // (one has to be on it a little before one can stop at the kerb)
                    if left > 4.0 && best[t] == f32::MAX {
                        came[t] = s;
                        heap.push((key(c + turn + left * slow), m, t as u32, true));
                        continue;
                    }
                }
                let n = c + turn + q.long * slow;
                if n < best[t] - 0.01 {
                    best[t] = n;
                    came[t] = s;
                    heap.push((key(n), m, t as u32, false));
                }
            }
        }
        None
    }

    /// The line to drive from where one stands to a kerb: corners, and the pace for each stretch.
    /// `facing` comes with how far one would rather go than turn round in the road.
    pub fn route(&self, from: Vec2, facing: (Vec2, f32), to: &Slot) -> Option<Vec<(Vec2, f32)>> {
        let mut out = self.lanes(from, facing, to.link, to.u, Some(to.dir))?;
        // in to the kerb over the last few metres
        let end = out.pop()?;
        let d = out.last().map_or(to.dir, |p| (end.0 - p.0).normalize_or(to.dir));
        if out.last().is_none_or(|p| (end.0 - p.0).length() > 11.0) {
            out.push((end.0 - d * 10.0, end.1));
        }
        out.push((to.at - to.dir * 4.2, 3.0));
        out.push((to.at, 1.4));
        out.dedup_by(|b, a| (b.0 - a.0).length_squared() < 0.6);
        Some(out)
    }
    /// The same to where a street passes nearest to some other place.
    pub fn across(&self, from: Vec2, facing: (Vec2, f32), to: Vec2) -> Option<Vec<(Vec2, f32)>> {
        let (l, u, _) = self.near(to)?;
        self.lanes(from, facing, l, u, None)
    }

    fn lanes(&self, from: Vec2, facing: (Vec2, f32), link: u32, to: f32, dir: Option<Vec2>) -> Option<Vec<(Vec2, f32)>> {
        let (l0, u0, _) = self.near(from)?;
        let legs = self.search((l0, u0), facing, (link, to, dir))?;
        let side = if self.left { -1.0 } else { 1.0 };
        let mut lines: Vec<(Vec2, Vec2, f32)> = vec![];
        for (i, (l, fwd)) in legs.iter().enumerate() {
            let k = &self.links[*l as usize];
            let (mut a, mut b) = (self.nodes[k.a as usize], self.nodes[k.b as usize]);
            let d = (b - a) / k.long.max(0.01);
            if i == 0 {
                if *fwd { a += d * u0 } else { b = a + d * u0 }
            }
            if i + 1 == legs.len() {
                if *fwd { b = self.nodes[k.a as usize] + d * to } else { a = self.nodes[k.a as usize] + d * to }
            }
            if !fwd {
                std::mem::swap(&mut a, &mut b);
            }
            let d = (b - a).normalize_or(d * if *fwd { 1.0 } else { -1.0 });
            let off = right(d) * side * lane(k.half);
            lines.push((a + off, b + off, pace(k.half)));
        }
        let mut out: Vec<(Vec2, f32)> = vec![];
        // out from the kerb first
        out.push((lines[0].0 + (lines[0].1 - lines[0].0).normalize_or_zero() * 5.0f32.min((lines[0].1 - lines[0].0).length() * 0.5), lines[0].2 * 0.6));
        for w in lines.windows(2) {
            let ((a, b, p), (c, e, _)) = (w[0], w[1]);
            let (d1, d2) = ((b - a).normalize_or_zero(), (e - c).normalize_or_zero());
            let cross = d1.perp_dot(d2);
            if cross.abs() > 0.25 {
                // where the two lanes cross
                let u = (c - a).perp_dot(d2) / cross;
                out.push((a + d1 * u, p));
            } else if d1.dot(d2) > 0.0 {
                out.push(((b + c) * 0.5, p));
            } else {
                out.push((b, p));
                out.push((c, 2.5));
            }
        }
        let (_, b, p) = lines[lines.len() - 1];
        out.push((b, p));
        out.dedup_by(|b, a| (b.0 - a.0).length_squared() < 0.6);
        Some(out)
    }

    /// Free kerbs round a door, best first: near it, and on this side of the street if there is a
    /// choice.
    pub fn kerbs(&self, door: Vec2, most: f32) -> Vec<Slot> {
        let mut v: Vec<(f32, Slot)> = self.slots.iter().map(|s| ((s.at - door).length(), *s)).filter(|s| s.0 < most).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.truncate(24);
        v.into_iter().map(|s| s.1).collect()
    }
}

/// How far it is by road, near enough, for journeys nobody watches.
pub fn by_road(route: &[(Vec2, f32)]) -> (f32, f32) {
    let (mut far, mut secs) = (0.0, 0.0);
    for w in route.windows(2) {
        let d = (w[1].0 - w[0].0).length();
        far += d;
        secs += d / w[1].1.max(1.0);
    }
    (far, secs + route.len() as f32 * 0.8)
}

/// The high road from one town to another, as a line down the middle of it.
pub fn country(land: &Land, from: u16, to: u16) -> Option<Vec<Vec2>> {
    let r = &land.roads;
    let cells = r.route(*r.door.get(from as usize)?, *r.door.get(to as usize)?)?;
    let mut out: Vec<Vec2> = vec![];
    let bend = |p: Vec2| Vec2::from(crate::civ::land::unbend(land.map.seed, p.x, p.y));
    let nodes: Vec<Vec2> = cells.iter().map(|c| Vec2::from(crate::civ::land::node(land.map.seed, *c))).collect();
    for w in nodes.windows(2) {
        let n = ((w[1] - w[0]).length() / 5.0).ceil().max(1.0) as i32;
        for k in 0..n {
            out.push(bend(w[0].lerp(w[1], k as f32 / n as f32)));
        }
    }
    out.push(bend(*nodes.last()?));
    Some(out)
}
