//! Where the streets go.
//!
//! First the ways in: from every road that arrives to the square, going round hills and over water where it
//! is narrow, straight if these are people who like things straight. Then a way from every neighbourhood to
//! the next, preferring what is already there. Then each neighbourhood fills itself in with streets of its
//! own, close together or far apart as suits it, and no straighter than its people would have had them.
//! Whatever is left joined to nothing is joined, or taken up again.

use super::history::Kind;
use super::names;
use super::style::*;
use super::town::{Planner, Street, GREEN, LOT, PLAZA_T, ROAD, WALK, WILD};
use super::ward::{self, Quarter};
use crate::noise::perlin2;
use crate::rng::Rng;
use crate::world::block::DIR;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Side of a step when looking for a way, metres.
const STEP: i32 = 4;

impl Planner<'_> {
    /// How far a street strays from a straight line, in metres.
    fn wander(&self) -> f32 {
        match self.s.culture { METRO => 0.0, KURO => 0.5, YUKI => 1.2, OSSU | CROWN => 1.4, GRAU => 3.6, SALT => 4.4, _ => 5.0 }
    }

    /// Quarters, and the streets of all of them.
    pub(super) fn plan_streets(&mut self, ways: &[(f32, f32)]) {
        let capital_of = self.s.culture;
        let mut r = self.r.fork("wards");
        self.t.wards = ward::lay_out(&self.t, ways, capital_of, None, 1.0, &mut r).into();
        self.t.chart = ward::chart(&self.t);
        if self.t.wards.is_empty() {
            return self.streets(ways);
        }
        let (cx, cz) = (self.s.x as f32, self.s.z as f32);
        let rad = self.t.radius;
        let [main, side, _] = self.widths();
        let square = matches!(self.s.culture, METRO | KURO | YUKI | OSSU);
        // ---- every road that arrives runs to the middle; there are always at least two ways out
        let mut out: Vec<(f32, f32)> = vec![];
        let walled = self.walled();
        for w in ways {
            let q = if square || walled { super::town::axis(*w) } else { *w };
            if out.iter().all(|o| o.0 * q.0 + o.1 * q.1 < 0.8) {
                out.push(q);
            }
        }
        for d in DIR {
            let q = (d.0 as f32, d.1 as f32);
            let need = if square || walled { 4 } else { 3 };
            if out.len() < need && out.iter().all(|o| o.0 * q.0 + o.1 * q.1 < 0.5) {
                out.push(q);
            }
        }
        let mut name = 0;
        if self.s.culture == CROWN && self.s.kind != Kind::Village {
            // boulevards from a star, and a ring they all meet
            let ring = rad * 0.46;
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let e = ring * if k % 2 == 0 { 1.0 } else { 0.94 };
                let w = if k % 2 == 0 { main } else { side };
                name += 1;
                self.t.ways.push(names::street(CROWN, true, &mut r));
                self.named(name, |p| p.street((cx, cz), (cx + a.cos() * e, cz + a.sin() * e), w.0, w.1));
            }
            for q in if ring > 80.0 { vec![44.0, ring] } else { vec![ring] } {
                let c = q * 0.42;
                let p = [(q - c, -q), (q, -q + c), (q, q - c), (q - c, q), (-q + c, q), (-q, q - c), (-q, -q + c), (-q + c, -q)];
                for k in 0..8 {
                    let (a, b) = (p[k], p[(k + 1) % 8]);
                    self.street((cx + a.0, cz + a.1), (cx + b.0, cz + b.1), side.0, side.1);
                }
            }
        }
        for d in &out {
            let e = rad * if walled { 1.03 } else { 0.99 };
            let goal = (cx + d.0 * e, cz + d.1 * e);
            name += 1;
            self.t.ways.push(names::street(self.s.culture, true, &mut r));
            self.avenue(name, goal, (cx, cz), main, square || walled);
        }
        // ---- from each neighbourhood to whatever is already joined, nearest the middle first
        let mut mids: Vec<(f32, f32, f32)> = self.t.wards.iter().skip(1).map(|w| (w.x as f32, w.z as f32, (w.x as f32 - cx).hypot(w.z as f32 - cz))).collect();
        mids.sort_by(|a, b| a.2.total_cmp(&b.2));
        for (x, z, _) in &mids {
            name += 1;
            self.t.ways.push(names::street(self.s.culture, false, &mut r));
            self.avenue(name, (*x, *z), (cx, cz), side, square);
        }
        // and round the town from one to the next, so that not every errand goes through the square
        let ring: Vec<(f32, f32)> = {
            let mut v: Vec<(f32, (f32, f32))> = mids.iter().filter(|m| m.2 > rad * 0.55).map(|m| ((m.1 - cz).atan2(m.0 - cx), (m.0, m.1))).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            v.into_iter().map(|v| v.1).collect()
        };
        if self.s.kind != Kind::Village && ring.len() > 2 {
            for k in 0..ring.len() {
                let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
                if (a.0 - b.0).hypot(a.1 - b.1) < rad * 1.1 {
                    self.avenue(0, a, b, side, square);
                }
            }
        }
        // ---- small squares, where a neighbourhood has a middle worth the name
        for w in self.t.wards.clone().iter().skip(1) {
            let q = match w.kind { Quarter::Market | Quarter::Faith => 8, Quarter::Night | Quarter::Foreign | Quarter::College => 6, Quarter::Homes | Quarter::Harbour if r.chance(0.4) => 6, _ => continue };
            if self.s.kind != Kind::Village {
                self.little_square(w.x, w.z, q);
            }
        }
        for k in 0..self.t.wards.len() {
            self.fill_in(k);
        }
        self.join_up();
        self.prune();
        self.embank();
        self.baptise(&mut r);
    }

    /// Whatever has no name yet gets one: what runs on in a straight line is one street, and it is called as whoever lives in
    /// that quarter would call it.
    pub(super) fn baptise(&mut self, r: &mut Rng) {
        if self.t.wards.is_empty() {
            return;
        }
        let v: Vec<usize> = (0..self.lanes.len()).filter(|k| self.lanes[*k].name == 0).collect();
        let way = |s: &Street| { let d = (s.b[0] - s.a[0], s.b[1] - s.a[1]); let l = d.0.hypot(d.1).max(0.01); ((d.0 / l, d.1 / l), l) };
        let mut of: Vec<usize> = (0..v.len()).collect();
        for i in 0..v.len() {
            for j in 0..i {
                let (p, q) = (self.lanes[v[i]], self.lanes[v[j]]);
                let ((d, _), (e, _)) = (way(&p), way(&q));
                if (d.0 * e.0 + d.1 * e.1).abs() < 0.90 {
                    continue;
                }
                // end to end, or with a crossing between them
                let gap = [p.a, p.b].iter().flat_map(|a| [q.a, q.b].map(|b| { let g = (b[0] - a[0], b[1] - a[1]); (g.0 * d.1 - g.1 * d.0, g.0.hypot(g.1)) })).any(|(side, far)| far < 15.0 && side.abs() < 3.5);
                if gap {
                    let (a, b) = (of[i], of[j]);
                    of.iter_mut().filter(|o| **o == a).for_each(|o| *o = b);
                }
            }
        }
        let mut all: Vec<usize> = of.clone();
        all.sort_unstable();
        all.dedup();
        for g in all {
            let mine: Vec<usize> = (0..v.len()).filter(|i| of[*i] == g).map(|i| v[i]).collect();
            // (a few steps between two houses is nobody's street)
            if mine.iter().map(|k| way(&self.lanes[*k]).1).sum::<f32>() < 16.0 || self.t.ways.len() > 250 {
                continue;
            }
            let s = self.lanes[mine[0]];
            let c = self.t.ward_at(((s.a[0] + s.b[0]) * 0.5) as i32, ((s.a[1] + s.b[1]) * 0.5) as i32).map_or(self.s.culture, |w| w.culture);
            let mut n = names::street(c, false, r);
            for _ in 0..12 {
                if !self.t.ways.iter().any(|w| *w == n) {
                    break;
                }
                n = names::street(c, false, r);
            }
            self.t.ways.push(n);
            let k = self.t.ways.len().min(255) as u8;
            for i in mine {
                self.lanes[i].name = k;
            }
        }
    }

    /// Take up the few yards of street that lead nowhere.
    fn prune(&mut self) {
        for _ in 0..2 {
            let ends: Vec<bool> = self
                .lanes
                .iter()
                .enumerate()
                .map(|(k, s)| {
                    let len = (s.b[0] - s.a[0]).hypot(s.b[1] - s.a[1]);
                    if len > 17.0 || s.name != 0 {
                        return false;
                    }
                    // does anything carry on from each end of it?
                    let on = |p: [f32; 2]| {
                        self.squares.iter().any(|q| (q.0 as f32 - p[0]).abs().max((q.1 as f32 - p[1]).abs()) < q.2 as f32 + 4.0)
                            || self.lanes.iter().enumerate().any(|(j, o)| {
                                let (dx, dz) = (o.b[0] - o.a[0], o.b[1] - o.a[1]);
                                let t = (((p[0] - o.a[0]) * dx + (p[1] - o.a[1]) * dz) / (dx * dx + dz * dz).max(0.01)).clamp(0.0, 1.0);
                                j != k && (p[0] - o.a[0] - dx * t).hypot(p[1] - o.a[1] - dz * t) < o.half + 1.5
                            })
                    };
                    !(on(s.a) && on(s.b))
                })
                .collect();
            if !ends.iter().any(|e| *e) {
                break;
            }
            let mut k = ends.into_iter();
            self.lanes.retain(|_| !k.next().unwrap_or(false));
        }
        for i in (0..self.t.tile.len()).filter(|i| matches!(self.t.tile.at(*i), ROAD | WALK)) {
            self.t.tile.set(i, WILD);
        }
        for s in self.lanes.clone() {
            self.pave(&s);
        }
    }

    /// Do something that lays streets, and give what it laid a name.
    fn named(&mut self, name: usize, f: impl FnOnce(&mut Self)) {
        let n = self.lanes.len();
        f(self);
        for s in &mut self.lanes[n..] {
            s.name = name.min(255) as u8;
        }
    }

    /// The best way from somewhere to somewhere: easy ground, few bridges, and along what is there already.
    fn avenue(&mut self, name: usize, from: (f32, f32), to: (f32, f32), (half, walk): (f32, f32), square: bool) {
        let m = self.t.n / STEP;
        let cell = |p: (f32, f32)| (((p.0 - self.t.x0 as f32) / STEP as f32) as i32, ((p.1 - self.t.z0 as f32) / STEP as f32) as i32);
        let (a, b) = (cell(from), cell(to));
        let inside = |p: (i32, i32)| p.0 >= 0 && p.1 >= 0 && p.0 < m && p.1 < m;
        if !inside(a) || !inside(b) {
            return;
        }
        let at = |p: (i32, i32)| ((p.1 * STEP + STEP / 2) * self.t.n + p.0 * STEP + STEP / 2) as usize;
        let ix = |p: (i32, i32)| (p.1 * m + p.0) as usize;
        let mut cost = vec![f32::MAX; (m * m) as usize];
        let mut prev = vec![(u32::MAX, 9u8); (m * m) as usize];
        let mut open: BinaryHeap<Reverse<(u32, (i32, i32))>> = BinaryHeap::new();
        let guess = |p: (i32, i32)| ((p.0 - b.0) as f32).hypot((p.1 - b.1) as f32) * 0.34;
        cost[ix(a)] = 0.0;
        open.push(Reverse((0, a)));
        let turns: &[(i32, i32)] = if square { &[(0, -1), (1, 0), (0, 1), (-1, 0)] } else { &[(0, -1), (1, 0), (0, 1), (-1, 0), (1, -1), (1, 1), (-1, 1), (-1, -1)] };
        let mut end = None;
        while let Some(Reverse((_, p))) = open.pop() {
            let me = cost[ix(p)];
            // anything already joined will do, once one is on it
            if p == b || me > 0.0 && matches!(self.t.tile.at(at(p)), PLAZA_T) {
                end = Some(p);
                break;
            }
            for (d, (dx, dz)) in turns.iter().enumerate() {
                let q = (p.0 + dx, p.1 + dz);
                if !inside(q) {
                    continue;
                }
                let (i, j) = (at(p), at(q));
                let run = if dx * dz != 0 { 1.414 } else { 1.0 };
                let climb = (self.t.h2.at(j) - self.t.h2.at(i)).abs() as f32 * 0.5;
                let road = self.t.tile.at(j) == ROAD;
                // onto a street that is there already, or well away from it; not along beside it
                let beside = !road && [(3, 0), (-3, 0), (0, 3), (0, -3), (2, 0), (-2, 0), (0, 2), (0, -2)].iter().any(|(a, b)| { let o = (q.0 + a, q.1 + b); inside(o) && self.t.tile.at(at(o)) == ROAD });
                let bend = if prev[ix(p)].1 != 9 && prev[ix(p)].1 != d as u8 { if square { 2.2 } else { 0.35 } } else { 0.0 };
                let stray = if square { 0.0 } else { perlin2(self.s.seed as u32 ^ 0x51, q.0 as f32 * 0.21, q.1 as f32 * 0.21) * 0.35 };
                let v = me + run * (1.0 + climb * climb * 0.8 + if self.t.wet.at(j) { 9.0 } else { 0.0 } + stray + if beside { 0.8 } else { 0.0 }) * if road { 0.36 } else { 1.0 } + bend + if self.t.tile.at(j) == LOT { 60.0 } else { 0.0 };
                if v < cost[ix(q)] {
                    cost[ix(q)] = v;
                    prev[ix(q)] = (ix(p) as u32, d as u8);
                    open.push(Reverse((((v + guess(q)) * 64.0) as u32, q)));
                }
            }
        }
        let Some(mut p) = end else { return };
        let mut path = vec![];
        loop {
            path.push(((self.t.x0 + p.0 * STEP + STEP / 2) as f32, (self.t.z0 + p.1 * STEP + STEP / 2) as f32));
            let (k, _) = prev[ix(p)];
            if k == u32::MAX || path.len() > 4000 {
                break;
            }
            p = (k as i32 % m, k as i32 / m);
        }
        if path.len() < 3 {
            return;
        }
        // nobody builds a bridge half a mile long to a dozen houses
        let (mut run, mut most) = (0, 0);
        for p in &path {
            run = if self.i(p.0 as i32, p.1 as i32).is_some_and(|i| self.t.wet.at(i) && self.t.tile.at(i) != ROAD) { run + STEP } else { 0 };
            most = most.max(run);
        }
        if most > if half >= 3.0 { 96 } else { 72 } {
            return;
        }
        // straight stretches as one street each, and corners rounded where people round them
        let line = simplify(&path, if square { 1.0 } else { 3.2 });
        let line = if square { line } else { round_off(&line) };
        self.named(name, |s| {
            for w in line.windows(2) {
                // (what is laid already is not laid again)
                let len = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
                let n = (len / 7.0).ceil().max(1.0) as i32;
                let p = |k: i32| { let t = k as f32 / n as f32; (w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t) };
                let there: Vec<bool> = (0..n).map(|k| [p(k), p(k + 1)].iter().all(|p| s.i(p.0 as i32, p.1 as i32).is_some_and(|i| matches!(s.t.tile.at(i), ROAD | PLAZA_T)))).collect();
                let mut k = 0;
                while k < n {
                    if there[k as usize] {
                        k += 1;
                        continue;
                    }
                    let from = k;
                    while k < n && !there[k as usize] {
                        k += 1;
                    }
                    s.street_over(p(from), p(k), half, walk, f32::INFINITY);
                }
            }
        });
    }

    fn little_square(&mut self, x: i32, z: i32, r: i32) {
        let ok = (-r..=r).step_by(2).all(|b| (-r..=r).step_by(2).all(|a| self.i(x + a, z + b).is_some_and(|i| !self.t.wet.at(i) && self.t.tile.at(i) != LOT)));
        if !ok || self.squares.iter().any(|q| (q.0 - x).abs().max((q.1 - z).abs()) < q.2 + r + 14) {
            return;
        }
        let round = matches!(self.s.culture, CROWN | HEARTH | SALT);
        for b in -r..=r {
            for a in -r..=r {
                if round && a * a + b * b > r * r + 2 {
                    continue;
                }
                if let Some(i) = self.i(x + a, z + b) {
                    self.t.tile.set(i, PLAZA_T);
                }
            }
        }
        self.squares.push((x, z, r));
    }

    /// The streets of one neighbourhood.
    fn fill_in(&mut self, k: usize) {
        let w = self.t.wards[k].clone();
        let (bx, bz) = w.kind.block(self.s.culture);
        let [_, side, lane] = self.widths();
        let big = self.s.kind != Kind::Village;
        let (half, walk) = match w.kind {
            Quarter::Slum => lane,
            Quarter::Night if self.s.culture != METRO => lane,
            Quarter::Edge => lane,
            _ => side,
        };
        let (n, x0, z0) = (self.t.n, self.t.x0, self.t.z0);
        let wander = self.wander();
        let rad = self.t.radius * 0.97;
        for along_x in [false, true] {
            let step = if along_x { bz } else { bx };
            let mid = if along_x { w.z } else { w.x } as f32;
            let off = self.r.range(0.32, 0.68) * step;
            for j in -7..=7 {
                let line = mid + off + j as f32 * step + self.r.range(-2.5, 2.5) * (wander > 1.0) as u8 as f32;
                // stretches of it that are in this neighbourhood, dry and not too steep
                let ok = |s: &Self, u: i32| -> Option<usize> {
                    let (x, z) = if along_x { (u, line as i32) } else { (line as i32, u) };
                    let i = s.i(x, z)?;
                    (s.t.ward_ix(x, z) == Some(k) && !s.t.wet.at(i) && s.t.tile.at(i) != LOT && s.dist(x as f32, z as f32) < rad).then_some(i)
                };
                let (from, to) = if along_x { (x0, x0 + n) } else { (z0, z0 + n) };
                let mut start: Option<i32> = None;
                let mut runs = vec![];
                let mut u = from;
                while u <= to {
                    match (ok(self, u), start) {
                        (Some(_), None) => start = Some(u),
                        (None, Some(a)) => {
                            runs.push((a, u - 1));
                            start = None;
                        }
                        _ => {}
                    }
                    u += 2;
                }
                for (a, b) in runs {
                    if b - a < if big { 20 } else { 26 } {
                        continue;
                    }
                    // not so near another going the same way that nothing would fit between
                    let most = (step * 0.56) as i32;
                    let road = |s: &Self, u: i32, q: i32| { let (x, z) = if along_x { (u, line as i32 + q) } else { (line as i32 + q, u) }; matches!(s.at(x, z), ROAD | PLAZA_T) };
                    let mut close = 0;
                    let mut all = 0;
                    for u in (a..=b).step_by(6) {
                        all += 1;
                        close += (-most..=most).step_by(3).any(|q| road(self, u, q) && road(self, u - 9, q) && road(self, u + 9, q)) as i32;
                    }
                    if close * 10 > all * 3 {
                        continue;
                    }
                    // on to the next street, if there is one near enough
                    let reach = |s: &Self, u: i32, d: i32| -> i32 {
                        for q in 1..=26 {
                            let v = u + d * q;
                            let (x, z) = if along_x { (v, line as i32) } else { (line as i32, v) };
                            match s.i(x, z).map(|i| (s.t.tile.at(i), s.t.wet.at(i))) {
                                Some((ROAD | PLAZA_T, _)) => return v,
                                Some((LOT, _)) | None | Some((_, true)) => return u,
                                _ => {}
                            }
                        }
                        u
                    };
                    let (a, b) = (reach(self, a, -1), reach(self, b, 1));
                    // bent as much as these people bend things
                    let bits = if wander > 1.0 { ((b - a) as f32 / 19.0).ceil().max(1.0) as i32 } else { 1 };
                    let p = |s: &Self, i: i32| -> (f32, f32) {
                        let u = a as f32 + (b - a) as f32 * i as f32 / bits as f32;
                        let q = if i == 0 || i == bits { 0.0 } else { perlin2(s.s.seed as u32 ^ 0xB3, u * 0.031, line * 0.09) * wander * 1.7 };
                        if along_x { (u, line + q) } else { (line + q, u) }
                    };
                    for i in 0..bits {
                        let (a, b) = (p(self, i), p(self, i + 1));
                        self.street(a, b, half, walk);
                    }
                }
            }
        }
    }

    /// Every street can be got to from the square. What cannot be joined is taken up.
    pub(super) fn join_up(&mut self) {
        for _ in 0..3 {
            let seen = self.reached();
            let lost: Vec<usize> = (0..self.lanes.len()).filter(|k| { let s = &self.lanes[*k]; !(0..=4).any(|q| { let t = q as f32 / 4.0; self.i((s.a[0] + (s.b[0] - s.a[0]) * t) as i32, (s.a[1] + (s.b[1] - s.a[1]) * t) as i32).is_some_and(|i| seen[i]) }) }).collect();
            if lost.is_empty() {
                return;
            }
            let [_, side, _] = self.widths();
            let square = matches!(self.s.culture, METRO | KURO | YUKI | OSSU);
            let mut last = (f32::MAX, f32::MAX);
            for k in lost {
                let a = self.lanes[k].a;
                if (a[0] - last.0).hypot(a[1] - last.1) > 40.0 {
                    last = (a[0], a[1]);
                    self.avenue(0, last, (self.s.x as f32, self.s.z as f32), side, square);
                }
            }
        }
        let seen = self.reached();
        let gone: Vec<Street> = {
            let (keep, gone): (Vec<_>, Vec<_>) = std::mem::take(&mut self.lanes).into_iter().partition(|s| (0..=4).any(|q| { let t = q as f32 / 4.0; self.i((s.a[0] + (s.b[0] - s.a[0]) * t) as i32, (s.a[1] + (s.b[1] - s.a[1]) * t) as i32).is_some_and(|i| seen[i]) }));
            self.lanes = keep;
            gone
        };
        for s in gone {
            let r = s.half + s.walk + 1.0;
            for z in (s.a[1].min(s.b[1]) - r) as i32..=(s.a[1].max(s.b[1]) + r) as i32 {
                for x in (s.a[0].min(s.b[0]) - r) as i32..=(s.a[0].max(s.b[0]) + r) as i32 {
                    if let Some(i) = self.i(x, z).filter(|i| !seen[*i] && matches!(self.t.tile.at(*i), ROAD | WALK)) {
                        self.t.tile.set(i, WILD);
                    }
                }
            }
        }
    }

    /// Which cells of road and square can be walked to from the middle of town.
    pub(super) fn reached(&self) -> Vec<bool> {
        let n = self.t.n;
        let mut seen = vec![false; (n * n) as usize];
        let mut open = vec![];
        // (from anywhere in the square: there may be a monument in the middle of it)
        for z in -21..=21 {
            for x in -21..=21 {
                if let Some(i) = self.i(self.s.x + x, self.s.z + z).filter(|i| (x, z) == (0, 0) || self.t.tile.at(*i) == PLAZA_T) {
                    seen[i] = true;
                    open.push(i as i32);
                }
            }
        }
        // (and if something stands in the middle that is larger than any square, from the street nearest to it: `scheme`)
        if self.marked && open.iter().all(|i| !matches!(self.t.tile.at(*i as usize), ROAD | PLAZA_T)) {
            let c = (self.s.x - self.t.x0, self.s.z - self.t.z0);
            if let Some(i) = (0..n * n).filter(|i| matches!(self.t.tile.at(*i as usize), ROAD | PLAZA_T)).min_by_key(|i| (i % n - c.0).pow(2) + (i / n - c.1).pow(2)) {
                seen[i as usize] = true;
                open.push(i);
            }
        }
        while let Some(i) = open.pop() {
            let (x, z) = (i % n, i / n);
            for (dx, dz) in DIR {
                let (a, b) = (x + dx, z + dz);
                if a < 0 || b < 0 || a >= n || b >= n {
                    continue;
                }
                let j = (b * n + a) as usize;
                if !seen[j] && matches!(self.t.tile.at(j), ROAD | PLAZA_T) {
                    seen[j] = true;
                    open.push(j as i32);
                }
            }
        }
        seen
    }

    /// A walk along the water, where the town comes down to it.
    fn embank(&mut self) {
        if self.s.kind == Kind::Village {
            return;
        }
        let n = self.t.n;
        let rad = self.t.radius * 0.86;
        let mut put = vec![];
        for z in 2..n - 2 {
            for x in 2..n - 2 {
                let i = (z * n + x) as usize;
                if self.t.wet.at(i) || self.t.tile.at(i) != WILD || self.dist((self.t.x0 + x) as f32, (self.t.z0 + z) as f32) > rad {
                    continue;
                }
                let near = |r: i32| DIR.iter().chain(&[(1, 1), (-1, 1), (1, -1), (-1, -1)]).any(|(a, b)| self.t.wet.at(((z + b * r) * n + x + a * r) as usize));
                if near(1) || near(2) {
                    let ward = self.t.ward_at(self.t.x0 + x, self.t.z0 + z).map(|w| w.kind);
                    // (the poor side of the river is a mud bank)
                    if !matches!(ward, None | Some(Quarter::Slum | Quarter::Edge)) {
                        put.push(i);
                    }
                }
            }
        }
        for i in put {
            self.t.tile.set(i, WALK);
        }
        let _ = GREEN;
    }
}

/// Leave out the corners that are hardly corners.
pub(super) fn simplify(p: &[(f32, f32)], most: f32) -> Vec<(f32, f32)> {
    let (a, b) = (p[0], p[p.len() - 1]);
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let l = dx.hypot(dz).max(1e-3);
    let far = p.iter().enumerate().map(|(i, q)| (i, ((q.0 - a.0) * dz - (q.1 - a.1) * dx).abs() / l)).max_by(|a, b| a.1.total_cmp(&b.1));
    match far {
        Some((i, d)) if d > most && i > 0 && i < p.len() - 1 => {
            let mut v = simplify(&p[..=i], most);
            v.pop();
            v.extend(simplify(&p[i..], most));
            v
        }
        _ => vec![a, b],
    }
}
/// Cut each corner twice.
fn round_off(p: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut v = p.to_vec();
    for _ in 0..2 {
        if v.len() < 3 {
            break;
        }
        let mut w = vec![v[0]];
        for q in v.windows(2) {
            let l = (q[1].0 - q[0].0).hypot(q[1].1 - q[0].1);
            // (a long street keeps its length and only turns near its ends)
            let k = (7.0 / l.max(1.0)).min(0.25);
            w.push((q[0].0 + (q[1].0 - q[0].0) * k, q[0].1 + (q[1].1 - q[0].1) * k));
            w.push((q[1].0 - (q[1].0 - q[0].0) * k, q[1].1 - (q[1].1 - q[0].1) * k));
        }
        w.push(v[v.len() - 1]);
        v = w;
    }
    v
}
