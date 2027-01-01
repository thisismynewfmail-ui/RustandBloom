//! Blocks: what lies between the streets, and how it is divided.
//!
//! The great streets leave pieces of land of every shape. Each of them is cut across its longer side by a lesser street, and what
//! comes of that again, until a block has the size that these people in that quarter are used to; so every street leads
//! from one street to another, and hardly anything leads nowhere. Where the next block has a street that arrives just there, the cut takes
//! it up and goes on. Then the blocks are numbered, and each of their sides is a front on which houses can stand (`Side`).

use super::pen::*;
use super::*;
use crate::civ::streets::simplify;
use crate::noise::perlin2;
use crate::world::block::DIR;

/// How large a block is to be, from left to right and from top to bottom as the map lies, by what sort of street it is divided, how
/// much those bend, and how much they are off the mark.
#[derive(Clone, Copy, Debug)]
pub struct Grain {
    pub w: f32,
    pub d: f32,
    pub way: Way,
    pub bend: f32,
    pub shake: f32,
}

#[derive(Clone, Debug)]
pub struct Block {
    pub cells: i32,
    /// the smallest rectangle it lies in
    pub x0: i32,
    pub z0: i32,
    pub x1: i32,
    pub z1: i32,
    pub mid: P,
    pub ward: usize,
}

/// One side of a block, as one sees it from the street.
#[derive(Clone, Debug)]
pub struct Side {
    /// which way a house on it looks
    pub f: usize,
    /// the first cell of it, along the street
    pub u0: i32,
    /// for each cell along: where the free ground begins, and how far it goes back
    pub v: Vec<i32>,
    pub deep: Vec<i32>,
    /// how much of a street it is on
    pub rank: u8,
    /// it looks on a square, on water
    pub square: bool,
    pub water: bool,
    pub ward: usize,
    pub block: u16,
    /// how far from the middle of the town, in parts of its radius
    pub far: f32,
}
impl Side {
    pub fn len(&self) -> i32 {
        self.v.len() as i32
    }
    pub fn mid(&self) -> P {
        let k = self.v.len() / 2;
        let (x, z) = from_line(self.f, 0, self.u0 + k as i32, self.v[k]);
        (x as f32, z as f32)
    }
}

impl Draft<'_, '_> {
    /// Ground that somebody may build on.
    pub fn free(&self, i: usize) -> bool {
        self.p.t.tile.at(i) == WILD && !self.p.t.wet.at(i) && !self.held[i]
    }
    pub fn street_at(&self, i: usize) -> bool {
        matches!(self.p.t.tile.at(i), ROAD | WALK | PLAZA_T)
    }

    /// Find every piece of free ground there is inside the town, and number them.
    pub fn number(&mut self) {
        let n = self.p.t.n;
        self.at.iter_mut().for_each(|a| *a = 0);
        self.blocks.clear();
        let open: Vec<bool> = (0..(n * n) as usize).map(|i| self.free(i) && self.inside(self.p.t.x0 + i as i32 % n, self.p.t.z0 + i as i32 / n)).collect();
        let mut todo: Vec<i32> = vec![];
        for from in 0..(n * n) as usize {
            if !open[from] || self.at[from] != 0 || self.blocks.len() > 60_000 {
                continue;
            }
            let k = self.blocks.len() as u16 + 1;
            self.at[from] = k;
            todo.push(from as i32);
            let mut b = Block { cells: 0, x0: i32::MAX, z0: i32::MAX, x1: i32::MIN, z1: i32::MIN, mid: (0.0, 0.0), ward: 0 };
            let (mut sx, mut sz) = (0i64, 0i64);
            while let Some(i) = todo.pop() {
                let (x, z) = (i % n, i / n);
                b.cells += 1;
                (sx, sz) = (sx + x as i64, sz + z as i64);
                b = Block { x0: b.x0.min(x), z0: b.z0.min(z), x1: b.x1.max(x), z1: b.z1.max(z), ..b };
                for (dx, dz) in DIR {
                    let (p, q) = (x + dx, z + dz);
                    if p < 0 || q < 0 || p >= n || q >= n { continue }
                    let j = (q * n + p) as usize;
                    if open[j] && self.at[j] == 0 { self.at[j] = k; todo.push(j as i32); }
                }
            }
            let (x0, z0) = (self.p.t.x0, self.p.t.z0);
            b.mid = (x0 as f32 + sx as f32 / b.cells as f32, z0 as f32 + sz as f32 / b.cells as f32);
            b = Block { x0: b.x0 + x0, z0: b.z0 + z0, x1: b.x1 + x0, z1: b.z1 + z0, ..b };
            b.ward = self.p.t.ward_ix(b.mid.0 as i32, b.mid.1 as i32).unwrap_or(0);
            self.blocks.push(b);
        }
    }

    /// Cut what is too large, until nothing is.
    pub fn divide(&mut self) {
        for round in 0..11 {
            self.number();
            let todo: Vec<(usize, Grain)> = (0..self.blocks.len())
                .filter_map(|k| {
                    let b = &self.blocks[k];
                    if b.cells < 500 { return None }
                    let q = self.p.t.wards.get(b.ward).map_or(Quarter::Homes, |w| w.kind);
                    let g = self.of.grain(self, q, apart(b.mid, self.m) / self.rad);
                    // (houses are deeper than they were when that was written down, and there are gardens behind them)
                    let g = Grain { w: g.w * 1.36, d: g.d * 1.42, ..g };
                    let (w, d) = ((b.x1 - b.x0) as f32, (b.z1 - b.z0) as f32);
                    // (a long narrow piece along a hillside is not large, whatever its corners say)
                    (((w / g.w).max(d / g.d) > 1.5) && b.cells as f32 > g.w * g.d * 1.25).then_some((k, g))
                })
                .collect();
            if todo.is_empty() {
                break;
            }
            let mut any = false;
            for (k, g) in todo {
                any |= self.cut(k, &g, round);
            }
            if !any {
                break;
            }
        }
    }

    /// One street through one block, across its longer side.
    fn cut(&mut self, k: usize, g: &Grain, round: i32) -> bool {
        let b = self.blocks[k].clone();
        let id = k as u16 + 1;
        let (w, d) = ((b.x1 - b.x0 + 1) as f32, (b.z1 - b.z0 + 1) as f32);
        for along_z in if w / g.w >= d / g.d { [true, false] } else { [false, true] } {
            // (a street from north to south cuts it from left to right)
            let (len, want, lo) = if along_z { (w, g.w, b.x0) } else { (d, g.d, b.z0) };
            if len / want < 1.5 { continue }
            let n = (len / want).round().max(2.0);
            let aim = lo as f32 + len * (n * 0.5).floor() / n + self.r.range(-g.shake, g.shake) * want;
            // a little to either side there may be a street already that only has to be carried on
            let mut best: Option<(f32, i32, i32, i32)> = None;
            for off in [0, 1, -1, 2, -2, 3, -3, 5, -5, 7, -7, 9, -9] {
                let line = aim.round() as i32 + off;
                if (line - lo) as f32 <= want * 0.42 || (lo as f32 + len - line as f32) <= want * 0.42 { continue }
                let Some((u0, u1)) = self.stretch(id, along_z, line, &b) else { continue };
                let (a, c) = (self.meets(along_z, line, u0, -1), self.meets(along_z, line, u1, 1));
                let v = (u1 - u0) as f32 * 0.5 - off.abs() as f32 * 1.2 + a + c;
                if best.is_none_or(|b| v > b.0) { best = Some((v, line, u0, u1)); }
            }
            let Some((_, line, u0, u1)) = best else { continue };
            if u1 - u0 < 12 { continue }
            let p = |u: i32, off: f32| if along_z { (line as f32 + 0.5 + off, u as f32) } else { (u as f32, line as f32 + 0.5 + off) };
            // as far as the middle of the street at either end
            let reach = |s: &Self, u: i32, step: i32| (1..=14).find(|q| { let c = p(u + step * q, 0.0); s.cell(c).is_some_and(|i| matches!(s.p.t.tile.at(i), ROAD | PLAZA_T)) }).map(|q| u + step * (q + 1));
            let (ea, eb) = (reach(self, u0, -1), reach(self, u1, 1));
            if ea.is_none() && eb.is_none() { continue }
            let (a, e) = (ea.unwrap_or(u0 + 2), eb.unwrap_or(u1 - 2));
            let sid = self.p.s.seed as u32 ^ 0xB10C ^ round as u32;
            let mut w = g.way;
            // (the first cuts are the better streets)
            if round > 3 && w.rank < 3 { w = self.way(3); }
            self.nameless();
            if g.bend > 0.8 && e - a > 24 {
                let n = ((e - a) as f32 / 13.0).ceil() as i32;
                let v: Vec<P> = (0..=n).map(|i| { let t = i as f32 / n as f32; let u = a + ((e - a) as f32 * t) as i32; p(u, perlin2(sid, u as f32 * 0.027, line as f32 * 0.11) * g.bend * 2.4 * (t * (1.0 - t) * 4.0).min(1.0)) }).collect();
                let v = simplify(&v, 0.4);
                self.bend(&v, w);
            } else {
                self.lay(p(a, 0.0), p(e, 0.0), w);
            }
            return true;
        }
        false
    }
    /// The longest stretch of a line that lies in a block.
    fn stretch(&self, id: u16, along_z: bool, line: i32, b: &Block) -> Option<(i32, i32)> {
        let (from, to) = if along_z { (b.z0, b.z1) } else { (b.x0, b.x1) };
        let (mut best, mut start): (Option<(i32, i32)>, Option<i32>) = (None, None);
        for u in from..=to + 1 {
            let (x, z) = if along_z { (line, u) } else { (u, line) };
            let here = u <= to && self.p.i(x, z).is_some_and(|i| self.at[i] == id);
            match (here, start) {
                (true, None) => start = Some(u),
                (false, Some(s)) => {
                    if best.is_none_or(|b| u - 1 - s > b.1 - b.0) { best = Some((s, u - 1)); }
                    start = None;
                }
                _ => {}
            }
        }
        best
    }
    /// Does a street go on beyond the one at the end of a line, or arrive a few steps beside it, which is worse than none?
    fn meets(&self, along_z: bool, line: i32, u: i32, step: i32) -> f32 {
        let at = |q: i32, o: i32| { let c = if along_z { (line + o, u + step * q) } else { (u + step * q, line + o) }; self.p.i(c.0, c.1).map(|i| self.p.t.tile.at(i)) };
        // over the street that is there
        let Some(road) = (1..=14).find(|q| at(*q, 0) == Some(ROAD)) else { return if (1..=6).any(|q| at(q, 0) == Some(PLAZA_T)) { 6.0 } else { -4.0 } };
        let Some(past) = (road..road + 16).find(|q| at(*q, 0) != Some(ROAD) && at(*q, 0) != Some(WALK)) else { return 14.0 };
        // (if it is street for a long way, it goes on)
        let near = (-9..=9i32).filter(|o| at(past + 2, *o) == Some(ROAD)).min_by_key(|o| o.abs());
        match near { Some(o) if o.abs() <= 1 => 14.0, Some(o) => -9.0 + o.abs() as f32 * 0.5, None => 0.0 }
    }

    /// What was not reached is reached, and what leads to nothing is taken up again. The rank of every cell of street is written down anew.
    pub fn mend(&mut self) {
        for s in &mut self.p.lanes { if s.rank == 0 { s.rank = 3; } }
        self.p.join_up();
        self.rank.iter_mut().for_each(|r| *r = 0);
        for i in 0..self.rank.len() { if self.p.t.tile.at(i) == PLAZA_T { self.rank[i] = 1; } }
        for s in self.p.lanes.clone() { self.pave(&Street { rank: if s.rank == 0 { 3 } else { s.rank }, ..s }); }
        for s in &mut self.p.lanes { if s.rank == 0 { s.rank = 3; } }
        for i in 0..self.rank.len() { if self.rank[i] == 0 && self.street_at(i) { self.rank[i] = 3; } }
    }

    /// Every front there is, facing one way after the other.
    pub fn sides(&self) -> Vec<Side> {
        let t = &self.p.t;
        let n = t.n;
        let mut out = vec![];
        for f in 0..4usize {
            // rows lie along `u`, and go back from the street along `v`
            let (us, vs) = match f { 0 => ((t.x0, t.x0 + n), (t.z0, t.z0 + n)), 2 => ((t.x0, t.x0 + n), (1 - t.z0 - n, 1 - t.z0)), 3 => ((t.z0, t.z0 + n), (t.x0, t.x0 + n)), _ => ((t.z0, t.z0 + n), (1 - t.x0 - n, 1 - t.x0)) };
            let mut going: Vec<Side> = vec![];
            for u in us.0..us.1 {
                // where free ground begins behind a street in this line, and how far it goes
                let mut here: Vec<(i32, i32, u16, u8, bool, bool)> = vec![];
                let mut was: Option<usize> = None;
                let mut v = vs.0;
                while v < vs.1 {
                    let (x, z) = from_line(f, 0, u, v);
                    let i = self.p.i(x, z);
                    if let (Some(a), Some(b)) = (was, i) {
                        if self.at[b] != 0 && self.street_at(a) {
                            let id = self.at[b];
                            let from = v;
                            while v < vs.1 && v - from < 64 { let (x, z) = from_line(f, 0, u, v); if self.p.i(x, z).is_none_or(|i| self.at[i] != id || !self.free(i)) { break } v += 1; }
                            // (water on the other side of the street is something to look at)
                            let water = (2..14).any(|q| { let (x, z) = from_line(f, 0, u, from - q); self.p.i(x, z).is_some_and(|i| t.wet.at(i) || dug(t.tile.at(i))) });
                            let square = (1..6).any(|q| { let (x, z) = from_line(f, 0, u, from - q); self.p.i(x, z).is_some_and(|i| t.tile.at(i) == PLAZA_T) });
                            here.push((from, v - from, id, self.rank[a].max(1), square, water));
                            was = None;
                            continue;
                        }
                    }
                    was = i;
                    v += 1;
                }
                // each of these goes on with one from the line before, or begins another front
                let mut next: Vec<Side> = vec![];
                for (from, deep, id, rank, square, water) in here {
                    let k = going.iter().position(|s| s.block == id && (s.v[s.v.len() - 1] - from).abs() <= 2 && s.square == square);
                    match k {
                        Some(k) => { let mut s = going.swap_remove(k); s.v.push(from); s.deep.push(deep); s.rank = s.rank.min(rank); s.water |= water; next.push(s); }
                        None => { let b = &self.blocks[id as usize - 1]; next.push(Side { f, u0: u, v: vec![from], deep: vec![deep], rank, square, water, ward: b.ward, block: id, far: 0.0 }); }
                    }
                }
                out.append(&mut going);
                going = next;
            }
            out.append(&mut going);
        }
        out.retain(|s| s.len() >= 5 && s.deep.iter().filter(|d| **d >= 6).count() * 2 > s.v.len());
        for s in &mut out { s.far = apart(s.mid(), self.m) / self.rad; }
        out
    }
}
