//! Gardens, yards and fields: the ground nobody lives on.
//!
//! A park is laid out by whoever had the money for it, and one can tell: straight walks that meet at a basin, paths that wander round a lake,
//! four squares of roses with water between. Inside a block is what is left when everybody has built: a court with one tree, a strip of beans, a
//! yard where the carts stand. And outside, along the roads, lie the fields of whoever feeds all of them.

use super::pen::*;
use super::*;
use crate::civ::arch::*;
use crate::civ::plan;
use crate::noise::{fbm2, perlin2};
use crate::rng::hash01;
use crate::world::block::DIR;

/// How a park is laid out.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Garden {
    /// straight walks, clipped hedges, a round basin where they meet
    Formal,
    /// paths that meet by threes, lawns between, a lake
    Common,
    /// a pond with an island, stones, one path that never goes straight
    Stroll,
    /// four parts with water between them
    Quartered,
    /// grass, a pond, a large tree: where the geese are
    Green,
    /// hardly kept any more
    Graves,
}

impl Draft<'_, '_> {
    /// A garden in a shape round a place. `r` is as far as any of it goes.
    pub fn garden(&mut self, c: P, r: f32, kind: Garden, shape: impl Fn(f32, f32) -> bool) {
        let v: Vec<usize> = self.over(c, r, &shape).into_iter().filter(|i| matches!(self.p.t.tile.at(*i), WILD) && !self.p.t.wet.at(*i)).collect();
        if v.len() < 60 {
            return;
        }
        self.keep(&v, LAWN);
        let seed = self.p.s.seed as u32 ^ 0x6A4D;
        let n = self.p.t.n;
        let at = |i: usize| -> P { ((self.p.t.x0 + i as i32 % n) as f32 + 0.5 - c.0, (self.p.t.z0 + i as i32 / n) as f32 + 0.5 - c.1) };
        // how far in from the edge of it
        let depth = |x: f32, z: f32| { let mut k = 0; while k < 8 && DIR.iter().all(|(a, b)| shape(x + (*a * (k + 1)) as f32, z + (*b * (k + 1)) as f32)) { k += 1; } k };
        let flat = self.steep(c, r * 0.5) < 5.0;
        let mut put: Vec<(usize, u8)> = vec![];
        let mut trees: Vec<(i32, i32)> = vec![];
        let big = r > 26.0;
        // ---- water first, for paths go round it
        let lake = |x: f32, z: f32| -> bool {
            if !flat { return false }
            match kind {
                Garden::Formal => x.hypot(z) < (r * 0.14).clamp(2.5, 7.0),
                Garden::Common => big && { let (a, b) = (x - r * 0.22, z + r * 0.12); let w = perlin2(seed, x * 0.07, z * 0.07) * r * 0.16; a.hypot(b * 1.35) < r * 0.30 + w },
                Garden::Stroll => { let w = perlin2(seed, x * 0.09, z * 0.09) * r * 0.18; let q = (x * 0.8).hypot(z * 1.1); q < r * 0.36 + w && (x - r * 0.1).hypot(z) > (r * 0.10).max(1.6) },
                Garden::Quartered => (x.abs() < 1.1 || z.abs() < 1.1) && x.abs().max(z.abs()) > 2.0 || x.hypot(z) < 2.6,
                Garden::Green => (x - r * 0.18).hypot((z + r * 0.05) * 1.3) < (r * 0.24).min(7.0) + perlin2(seed, x * 0.2, z * 0.2) * 1.6,
                Garden::Graves => false,
            }
        };
        // ---- the middles of the lawns, for paths that run between them
        let step = if big { 21.0 } else { 15.0 };
        let middle = |a: i32, b: i32| -> P { let h = |k: i64| hash01(self.p.s.seed, &[a as i64, b as i64, k, c.0 as i64]) - 0.5; ((a as f32 + 0.5 + h(1) * 0.75) * step, (b as f32 + 0.5 + h(2) * 0.75) * step) };
        for &i in &v {
            let (x, z) = at(i);
            let edge = depth(x, z);
            let wet = lake(x, z);
            if wet && edge > 2 { put.push((i, POND)); continue }
            let shore = (-2..=2).any(|a| (-2..=2).any(|b| lake(x + a as f32, z + b as f32)));
            let r0 = hash01(self.p.s.seed ^ 0x77, &[i as i64]);
            let path = match kind {
                Garden::Formal => {
                    let q = x.hypot(z);
                    let axis = x.abs() < 2.1 || z.abs() < 2.1;
                    let slant = big && (x.abs() - z.abs()).abs() < 1.6;
                    axis || slant || shore || (q - r * 0.52).abs() < 1.3 || edge == 2 || edge == 3
                }
                Garden::Common => {
                    let (a, b) = ((x / step).floor() as i32, (z / step).floor() as i32);
                    let mut d: Vec<f32> = (-1..=1).flat_map(|p| (-1..=1).map(move |q| (p, q))).map(|(p, q)| { let m = middle(a + p, b + q); (m.0 - x).hypot(m.1 - z) }).collect();
                    d.sort_by(f32::total_cmp);
                    d[1] - d[0] < 2.5 || shore
                }
                Garden::Stroll => { let a = z.atan2(x); let q = x.hypot(z); (q - r * (0.60 + perlin2(seed ^ 5, a.cos() * 1.4, a.sin() * 1.4) * 0.20)).abs() < 0.9 },
                Garden::Quartered => shore || edge == 1 || edge == 2 || x.abs().max(z.abs()) < 4.5,
                Garden::Green => (x * 0.5 + z + perlin2(seed, x * 0.06, 3.0) * 6.0).abs() < 1.0,
                Garden::Graves => x.abs() < 1.3 || (z.rem_euclid(13.0) - 6.0).abs() < 0.9,
            };
            if path { put.push((i, PATH_T)); continue }
            let t = match kind {
                Garden::Formal => if edge == 0 || edge == 1 { HEDGE_T } else if x.abs() < 3.4 || z.abs() < 3.4 { BED } else if ((x.abs() - z.abs()).abs() < 2.6) && big { HEDGE_T } else { LAWN },
                Garden::Common => if edge == 0 && r0 < 0.5 { HEDGE_T } else if perlin2(seed ^ 9, x * 0.10, z * 0.10) > 0.44 { BED } else { LAWN },
                Garden::Stroll => if edge == 0 { HEDGE_T } else if shore && r0 < 0.3 { BED } else if perlin2(seed ^ 3, x * 0.09, z * 0.09) > 0.30 { GROVE } else if perlin2(seed ^ 3, x * 0.09, z * 0.09) < -0.34 { YARD } else { LAWN },
                Garden::Quartered => if edge == 0 { HEDGE_T } else if (x.abs() as i32 + z.abs() as i32) % 4 == 0 { HEDGE_T } else { BED },
                Garden::Green => LAWN,
                Garden::Graves => if edge == 0 { HEDGE_T } else if edge == 1 { LAWN } else { GRAVE_T },
            };
            if t != LAWN { put.push((i, t)); }
        }
        // trees: in rows where there are straight walks, in clumps where there are none
        let gap = match kind { Garden::Formal => 6.0, Garden::Quartered => 7.0, Garden::Green => 11.0, Garden::Graves => 9.0, _ => 7.5 };
        let taken: std::collections::HashMap<usize, u8> = put.iter().copied().collect();
        let mut near: Vec<P> = vec![];
        for &i in &v {
            if taken.get(&i).is_some_and(|t| !matches!(*t, GROVE)) { continue }
            let (x, z) = at(i);
            let want = match kind {
                Garden::Formal => { let (a, b) = (x.abs(), z.abs()); ((a - 5.0).abs() < 0.6 && b > 6.0 || (b - 5.0).abs() < 0.6 && a > 6.0) && ((a.max(b) - 6.5).rem_euclid(6.0) < 1.0) || (x.hypot(z) - r * 0.52 - 3.0).abs() < 0.6 && hash01(3, &[i as i64]) < 0.3 },
                Garden::Green => hash01(5, &[i as i64]) < 0.012,
                Garden::Quartered => (x.abs() as i32) % 7 == 3 && (z.abs() as i32) % 7 == 3,
                Garden::Graves => hash01(5, &[i as i64]) < 0.02,
                _ => hash01(5, &[i as i64]) < if perlin2(seed ^ 3, x * 0.06, z * 0.06) > 0.05 { 0.05 } else { 0.006 },
            };
            if want && near.iter().all(|q| (q.0 - x).hypot(q.1 - z) > gap) { near.push((x, z)); trees.push(((x + c.0).floor() as i32, (z + c.1).floor() as i32)); }
        }
        for (i, t) in put { self.p.t.tile.set(i, t); }
        for t in trees { self.p.t.trees.push(t); }
        // somewhere to sit, by the paths
        let benches: Vec<usize> = v.iter().copied().filter(|i| self.p.t.tile.at(*i) == LAWN && hash01(11, &[*i as i64]) < 0.03 && [1i32, -1, n, -n].iter().any(|q| self.p.t.tile.at((*i as i32 + q) as usize) == PATH_T)).take(if big { 22 } else { 8 }).collect();
        for i in benches {
            let (x, z) = (self.p.t.x0 + i as i32 % n, self.p.t.z0 + i as i32 / n);
            let f = (0..4).find(|f| self.p.i(x + DIR[*f].0, z + DIR[*f].1).is_some_and(|i| self.p.t.tile.at(i) == PATH_T)).unwrap_or(0);
            self.p.t.kit.push((if hash01(12, &[i as i64]) < 0.3 { crate::world::props::p::STREET_LAMP } else { crate::world::props::p::BENCH }, x as f32 + 0.5, z as f32 + 0.5, f as f32));
        }
    }

    /// What is left: inside the blocks, in the corners, and outside along the roads.
    pub fn green(&mut self) {
        self.stake();
        self.number();
        let c = self.culture();
        let n = self.p.t.n;
        for k in 0..self.blocks.len() {
            let b = self.blocks[k].clone();
            let id = k as u16 + 1;
            let q = self.p.t.wards.get(b.ward).map_or(Quarter::Homes, |w| w.kind);
            let v: Vec<usize> = (b.z0..=b.z1).flat_map(|z| (b.x0..=b.x1).map(move |x| (x, z))).filter_map(|(x, z)| self.p.i(x, z)).filter(|i| self.at[*i] == id).collect();
            let by_street = v.iter().any(|i| [1i32, -1, n, -n].iter().any(|q| { let j = *i as i32 + q; j >= 0 && j < n * n && self.street_at(j as usize) }));
            let small = v.len() < 26;
            // (some of it is nobody's: that is where the town grows)
            let spare = v.len() > 90 && self.r.chance(0.42);
            let t = match q {
                _ if spare => GREEN,
                _ if small => YARD,
                Quarter::Works | Quarter::Harbour | Quarter::Garrison | Quarter::Night | Quarter::Slum => YARD,
                Quarter::Edge => if self.r.chance(0.6) { CROP } else { LAWN },
                Quarter::Heart | Quarter::Market => if by_street { YARD } else if matches!(c, HEARTH | CROWN | YUKI) { LAWN } else { YARD },
                _ => match c { HEARTH => if self.r.chance(0.5) { CROP } else { LAWN }, KURO | DEEP | OSSU => YARD, SALT | GRAU => if self.r.chance(0.4) { CROP } else { YARD }, _ => LAWN },
            };
            self.keep(&v, t);
            // a tree where there is room for one, and a second and third
            if v.len() >= 34 && t != CROP {
                let m = (v.len() / if t == YARD { 130 } else { 70 }).clamp(1, 9);
                let mut had: Vec<P> = vec![];
                for _ in 0..m * 5 {
                    if had.len() >= m { break }
                    let i = v[self.r.below(v.len())];
                    let p = ((self.p.t.x0 + i as i32 % n) as f32, (self.p.t.z0 + i as i32 / n) as f32);
                    let room = (-1..=1).all(|a| (-1..=1).all(|b| self.p.i(p.0 as i32 + a, p.1 as i32 + b).is_some_and(|j| self.at[j] == id)));
                    if room && had.iter().all(|q| apart(*q, p) > 6.5) { had.push(p); self.p.t.trees.push((p.0 as i32, p.1 as i32)); }
                }
            }
        }
        self.fields();
    }

    /// Ground that is spoken for and not built on yet, with three designs drawn up for each piece of it.
    fn stake(&mut self) {
        let n = match self.kind() { Kind::Capital => 7, Kind::Town => 5, Kind::Village => 3, _ => 1 };
        // from among the houses people live in, the last ones that were dealt out
        let v: Vec<usize> = (0..self.p.t.lots.len()).rev().filter(|k| { let l = &self.p.t.lots[*k]; l.arch().cat == Cat::Home && l.stand.w <= 16 && l.stand.d <= 24 }).step_by(7).take(n).collect();
        for (i, k) in v.into_iter().enumerate() {
            let l = self.p.t.lots[k].clone();
            self.p.t.lots.get_mut(k).expect("it is there").plot = i as u8 + 1;
            for _ in 0..2 {
                let mut o = l.order;
                o.seed = self.r.next_u64();
                o.form = Gene(o.form).child(o.culture, 0.6, &mut self.r).0;
                o.tier = (o.tier + 1).min(l.arch().tier.1);
                self.p.t.lots.push(Lot { order: o, plot: i as u8 + 1, ..l.clone() });
                self.loose.push(true);
            }
        }
        // (the designs for one piece of ground stand next to one another in the list)
        let mut all: Vec<Lot> = self.p.t.lots.iter().cloned().collect();
        let (mut plain, mut staked): (Vec<Lot>, Vec<Lot>) = { let (a, b) = all.drain(..).partition(|l: &Lot| l.plot == 0); (a, b) };
        staked.sort_by_key(|l| l.plot);
        plain.extend(staked);
        self.p.t.lots = plain.into();
    }

    /// The land behind the last house: along every road that leaves, and as far as somebody cares to walk before the sun is up.
    fn fields(&mut self) {
        let c = self.culture();
        let much = self.set.fields;
        if much <= 0.0 { return }
        let people = self.p.s.people as f32;
        let n = match self.kind() { Kind::Capital => 10.0, Kind::Town => 9.0, Kind::Village => 4.0 + people * 0.10, _ => 2.0 + people * 0.10 } * much * match c { METRO | KURO => 0.0, DEEP | OSSU => 0.6, _ => 1.0 };
        let town = self.edge.clone();
        let far = (self.p.t.n / 2 - 5) as f32;
        // the roads go on to where the map of the town ends
        self.nameless();
        let w = self.way(1);
        for g in if self.roads.is_empty() { self.gates.clone() } else { vec![] } {
            let a = self.angle(g);
            self.lay(g, out(self.m, a, far), Way { walk: 0.0, rank: 2, ..w });
        }
        // (as the road out there really goes, and by degrees as high)
        for g in self.roads.clone() {
            let line: Vec<P> = g.on.iter().map(|q| (q[0], q[1])).filter(|q| self.cell(*q).is_some()).collect();
            let v = Way { half: g.half.max(w.half * 0.6).min(w.half), walk: 0.0, rank: 2, ..w };
            let n = line.len();
            for k in 1..n { self.lay(line[k - 1], line[k], v); }
            for k in 1..n {
                let (a, b) = (line[k - 1], line[k]);
                for z in (a.1.min(b.1) - v.half - 1.0) as i32..=(a.1.max(b.1) + v.half + 1.0) as i32 { for x in (a.0.min(b.0) - v.half - 1.0) as i32..=(a.0.max(b.0) + v.half + 1.0) as i32 {
                    let Some(i) = self.p.i(x, z) else { continue };
                    let (d, t) = beside((x as f32 + 0.5, z as f32 + 0.5), a, b);
                    if d > v.half || self.p.t.tile.at(i) != ROAD || self.p.t.wet.at(i) { continue }
                    let q = (k as f32 - 1.0 + t) / (n as f32 - 1.0).max(1.0);
                    let (y, was) = (g.on[k - 1][2] + (g.on[k][2] - g.on[k - 1][2]) * t, self.p.t.h2.at(i) as f32 * 0.5);
                    self.p.t.h2.set(i, ((was + (y - was) * q * q * (3.0 - 2.0 * q)) * 2.0).round() as i16);
                } }
            }
        }
        if n < 1.0 { return }
        self.edge = vec![far; pen::ROUND];
        // (only what is out there)
        let was: Vec<bool> = self.held.clone();
        let t = &self.p.t;
        for i in 0..self.held.len() {
            let (x, z) = (t.x0 + i as i32 % t.n, t.z0 + i as i32 / t.n);
            let p = (x as f32 + 0.5, z as f32 + 0.5);
            let a = (p.1 - self.m.1).atan2(p.0 - self.m.0).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * pen::ROUND as f32;
            if apart(p, self.m) < town[a as usize % pen::ROUND] - 4.0 { self.held[i] = true; }
        }
        let mut left = n.round() as i32;
        let mut tracks: Vec<P> = vec![];
        // along the roads first; then behind those fields, by a track
        for round in 0..3 {
            if left <= 0 { break }
            self.number();
            let mut sides = self.sides();
            self.r.shuffle(&mut sides);
            for s in &sides {
                if left <= 0 { break }
                let kinds: &[u16] = match c { YUKI => &[FIELD, FIELD, ORCHARD], CROWN => &[FIELD, ORCHARD, PASTURE, FIELD], SALT | GRAU => &[PASTURE, FIELD, PASTURE], OSSU => &[ORCHARD, FIELD], _ => &[FIELD, PASTURE, ORCHARD, FIELD] };
                let a = kinds[self.r.below(kinds.len())];
                if !builds(c, a) { continue }
                let m = s.mid();
                let mut o = self.order_of(a, self.p.s.wealth, m);
                let (w, d) = plan::footprint(&o);
                if s.len() < w { continue }
                let k = self.r.int(0, (s.len() - w).max(0));
                let Some(p) = self.place_on(s, k, w, (d - 8, d + 6)) else { continue };
                (o.w, o.d) = (p.w, p.d);
                if self.kind() == Kind::Hamlet || round > 0 || self.r.chance(0.9) { self.take(&o, p, true); left -= 1; }
            }
            if round < 2 && left > 0 {
                // a track out into the land, from any road; and no two beside one another
                for _ in 0..3 {
                    let Some(s) = (!self.p.lanes.is_empty()).then(|| self.p.lanes[self.r.below(self.p.lanes.len())]) else { break };
                    let p = mix((s.a[0], s.a[1]), (s.b[0], s.b[1]), 0.5);
                    if self.cell(p).is_none_or(|i| self.held[i] && self.p.t.tile.at(i) != ROAD) || apart(p, self.m) < self.rad * 0.9 { continue }
                    let (ux, uz) = ((s.b[0] - s.a[0]), (s.b[1] - s.a[1]));
                    let a = uz.atan2(ux) + if self.r.chance(0.5) { 1.57 } else { -1.57 };
                    let q = out(p, a, 46.0);
                    if self.cell(q).is_some() && tracks.iter().all(|t| apart(*t, p) > 52.0) && self.nearest(mix(p, q, 0.6), 4).is_none_or(|n| n.1 > 20.0) { tracks.push(p); self.stray(p, q, 2.0, way(1.5, 0.0, 6.0)); }
                }
            }
        }
        self.held = was;
        // and where somebody has ploughed between them
        for i in 0..self.owner.len() { if self.owner[i] > 0 { self.held[i] = true; } }
        let seed = self.p.s.seed as u32 ^ 0xF1E;
        if !matches!(c, METRO | KURO | DEEP) {
            let t = &self.p.t;
            let v: Vec<usize> = (0..self.held.len()).filter(|i| {
                let (x, z) = (t.x0 + *i as i32 % t.n, t.z0 + *i as i32 / t.n);
                let q = apart((x as f32, z as f32), self.m);
                t.tile.at(*i) == WILD && !t.wet.at(*i) && !self.held[*i] && q < self.rad + 26.0 * much.min(1.6) && q > self.rad * 0.5 && fbm2(seed, x as f32 * 0.016, z as f32 * 0.016, 2) > 0.16
            }).collect();
            // (only whole pieces, on ground that is not too steep)
            for i in v {
                let (x, z) = (self.p.t.x0 + i as i32 % self.p.t.n, self.p.t.z0 + i as i32 / self.p.t.n);
                if self.steep((x as f32, z as f32), 5.0) < 2.5 && (x.rem_euclid(23) != 0) && (z.rem_euclid(31) != 0) { self.p.t.tile.set(i, CROP); } else if x.rem_euclid(23) == 0 || z.rem_euclid(31) == 0 { self.p.t.tile.set(i, if hash01(8, &[i as i64]) < 0.8 { HEDGE_T } else { GREEN }); }
            }
        }
        self.edge = town;
    }
}
