//! What stands along the streets: trees, lamps, seats, and whatever somebody has left there.
//!
//! Where a street has been laid out on purpose, its trees stand as far from one another as somebody measured, on both sides, and between every two of
//! them a lamp. Where it has come about by itself there is a lamp at the corner and a barrel under it.

use super::pen::*;
use super::*;
use crate::rng::hash01;
use crate::world::props::p;

/// How much is done for whoever walks there, by rank of street.
#[derive(Clone, Copy, Debug)]
pub struct Kerb {
    /// metres from one tree to the next on a street of the first and of the second rank; nought is none
    pub trees: [f32; 2],
    /// and from one lamp to the next, for all four
    pub lamps: [f32; 4],
    /// and from one thing to the next that is neither
    pub things: f32,
    /// squares have trees round them
    pub shade: bool,
}
impl Default for Kerb {
    fn default() -> Kerb {
        Kerb { trees: [0.0, 0.0], lamps: [18.0, 24.0, 34.0, 0.0], things: 16.0, shade: false }
    }
}

impl Draft<'_, '_> {
    pub fn dress(&mut self) {
        let k = self.of.kerb();
        let modern = matches!(self.culture(), METRO | KURO);
        let lanes = self.p.lanes.clone();
        let mut put: Vec<P> = vec![];
        let mut kit: Vec<(u16, f32, f32, f32)> = vec![];
        // (nothing grows under what goes over the street, nor where there is a roof over it)
        let over: Vec<Run> = self.p.t.runs.iter().filter(|r| run::over(r.sort) || r.sort == run::SPAN).copied().collect();
        let under = |q: P| over.iter().any(|r| { let w = r.half + if r.sort == run::STOP { 6.0 } else { 2.6 }; (r.a[0].min(r.b[0]) - w..r.a[0].max(r.b[0]) + w).contains(&q.0) && (r.a[1].min(r.b[1]) - w..r.a[1].max(r.b[1]) + w).contains(&q.1) && beside(q, (r.a[0], r.a[1]), (r.b[0], r.b[1])).0 < w });
        let clear = |put: &[P], q: P, d: f32| put.iter().all(|p| (p.0 - q.0).abs() + (p.1 - q.1).abs() > d);
        for s in &lanes {
            let (a, b) = ((s.a[0], s.a[1]), (s.b[0], s.b[1]));
            let len = apart(a, b);
            if len < 1.0 { continue }
            let (ux, uz) = ((b.0 - a.0) / len, (b.1 - a.1) / len);
            let rank = s.rank.clamp(1, 4) as usize;
            // (so that the next stretch of the same street goes on where this one stops, one counts from a line in the land and not from its end)
            let from = a.0 * ux + a.1 * uz;
            let every = |step: f32, late: f32| -> Vec<f32> { if step <= 0.0 { return vec![] } let mut t = step - (from + late).rem_euclid(step); let mut v = vec![]; while t < len { v.push(t); t += step; } v };
            let middle = matches!(s.sort, sort::AVENUE | sort::WALK);
            if s.sort == sort::COVERED { continue }
            if middle && s.half >= 3.0 {
                for t in every(7.0, 0.0) {
                    let q = (a.0 + ux * t, a.1 + uz * t);
                    if self.cell(q).is_some_and(|i| self.p.t.tile.at(i) == ROAD && !self.p.t.wet.at(i)) && clear(&put, q, 5.0) && !under(q) { put.push(q); self.p.t.trees.push((q.0.floor() as i32, q.1.floor() as i32)); }
                }
            }
            for side in [-1.0f32, 1.0] {
                // at the kerb, where there is one
                let off = s.half + if s.walk >= 1.5 { 0.9 } else { 0.5 };
                let at = |t: f32| -> P { (a.0 + ux * t - uz * off * side, a.1 + uz * t + ux * off * side) };
                let face = if ux.abs() > uz.abs() { if side > 0.0 { 0.0 } else { 2.0 } } else if side > 0.0 { 1.0 } else { 3.0 };
                let good = |d: &Self, q: P| d.cell(q).is_some_and(|i| (d.p.t.tile.at(i) == WALK || s.walk < 1.0 && d.p.t.tile.at(i) == ROAD && s.half > 2.0) && !d.p.t.wet.at(i));
                // trees and lamps turn about, and never stand before somebody's door
                if rank <= 2 && k.trees[rank - 1] > 0.0 && s.walk >= 2.0 {
                    for t in every(k.trees[rank - 1], 0.0) {
                        let q = at(t);
                        if good(self, q) && clear(&put, q, 4.5) && !self.at_a_door(q) && !under(q) { put.push(q); self.p.t.trees.push((q.0.floor() as i32, q.1.floor() as i32)); }
                    }
                }
                let step = k.lamps[rank - 1];
                for t in every(step, step * 0.5 + if side > 0.0 && rank > 1 { step * 0.5 } else { 0.0 }) {
                    let q = at(t);
                    // (nobody has mended them where the rent is lowest)
                    let dark = self.p.t.tier_of(q.0 as i32, q.1 as i32) < 0.9 && hash01(9, &[q.0 as i64, q.1 as i64]) < 0.5;
                    if good(self, q) && clear(&put, q, 4.0) && !dark && !self.at_a_door(q) { put.push(q); kit.push((p::STREET_LAMP, q.0, q.1, face)); }
                }
                if rank <= 3 {
                    for t in every(k.things, 5.0 + side * 3.0) {
                        let q = at(t);
                        if good(self, q) && clear(&put, q, 4.0) && !self.at_a_door(q) && self.r.chance(0.55) {
                            let v = kerbside(self.p.quarter(q.0, q.1), modern);
                            put.push(q);
                            kit.push((v[self.r.below(v.len())], q.0, q.1, face));
                        }
                    }
                }
            }
        }
        // squares: a ring of seats and lamps, and of trees outside those
        for (x, z, r) in self.p.squares.clone() {
            let c = (x as f32 + 0.5, z as f32 + 0.5);
            let r = r as f32;
            if r < 5.0 { continue }
            let n = (r * 0.8).round().max(4.0) as i32;
            for i in 0..n * 2 {
                let t = i as f32 / (n * 2) as f32 * std::f32::consts::TAU + 0.13;
                let trees = self.of.kerb().shade && i % 2 == 0;
                // as far out as it is still square
                let Some(q) = (0..(r * 1.5) as i32).rev().map(|q| out(c, t, q as f32)).find(|q| self.cell(*q).is_some_and(|i| self.p.t.tile.at(i) == PLAZA_T && !self.p.t.wet.at(i))) else { continue };
                let q = mix(q, c, if trees { 2.0 } else { 3.2 } / apart(q, c).max(3.3));
                if self.cell(q).is_none_or(|i| self.p.t.tile.at(i) != PLAZA_T) || !clear(&put, q, 3.4) { continue }
                put.push(q);
                if trees { self.p.t.trees.push((q.0.floor() as i32, q.1.floor() as i32)); continue }
                let item = [p::BENCH, p::STREET_LAMP, p::POT_PLANT, p::STREET_LAMP][(i / 2) as usize % 4];
                let face = if t.cos().abs() > t.sin().abs() { if t.cos() > 0.0 { 3.0 } else { 1.0 } } else if t.sin() > 0.0 { 0.0 } else { 2.0 };
                kit.push((item, q.0, q.1, face));
            }
        }
        for q in kit { self.p.t.kit.push(q); }
    }
    /// Does somebody step out of their house there?
    fn at_a_door(&self, q: P) -> bool {
        let (x, z) = (q.0.floor() as i32, q.1.floor() as i32);
        // (the lots round about: whoever owns the ground behind the pavement)
        for a in -4..=4 {
            for b in -4..=4 {
                let Some(k) = self.p.i(x + a, z + b).map(|i| self.owner[i]).filter(|k| *k > 0) else { continue };
                if let Some(l) = self.p.t.lots.get(k as usize - 1) { if (l.entry[0] - x).abs() + (l.entry[2] - z).abs() < 3 { return true } }
            }
        }
        false
    }
}
