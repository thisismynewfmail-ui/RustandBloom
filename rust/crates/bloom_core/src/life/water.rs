//! Water that goes where it can.
//!
//! What was there when the world was made is a spring: it never fails. Whatever runs
//! from it falls first, spreads second, and thins as it goes; cut it off and it dries.
//! Only water beside something that has changed is ever thought about.

use super::person::PLAYER;
use super::stage::{Event, Stage};
use crate::world::block::*;
use crate::world::chunk::Reader;
use glam::Vec3;
use rustc_hash::FxHashSet;
use std::collections::VecDeque;

pub type Cell = (i32, i32, i32);
/// Falling from above, rather than lying there.
const FALLS: u16 = 8;
const SIX: [Cell; 6] = [(0, 1, 0), (0, -1, 0), (1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)];

#[derive(Default)]
pub struct Flood {
    open: VecDeque<Cell>,
    known: FxHashSet<Cell>,
    t: f32,
}

fn wet(s: State) -> bool {
    id(s) == WATER
}
/// Gives way to water.
fn soaks(s: State) -> bool {
    matches!(fast()[id(s) as usize].kind, Kind::Air | Kind::Plant | Kind::Crop | Kind::Torch | Kind::Flat | Kind::Layer)
}
fn plus(a: Cell, b: Cell) -> Cell {
    (a.0 + b.0, a.1 + b.1, a.2 + b.2)
}

/// What a cell ought to hold, going by its neighbours. Nothing if it should be let be.
fn wanted(r: &mut Reader, c: Cell) -> Option<State> {
    let s = r.get(c.0, c.1, c.2);
    if wet(s) && meta(s) == 0 || !wet(s) && !soaks(s) {
        return None;
    }
    // through a raised gate as if it were not there
    let beyond = |r: &mut Reader, d: Cell| {
        let n = plus(c, d);
        let q = r.get(n.0, n.1, n.2);
        if id(q) == SLUICE_UP { let n = plus(n, d); (r.get(n.0, n.1, n.2), n, 1) } else { (q, n, 0) }
    };
    let above = beyond(r, (0, 1, 0)).0;
    if wet(above) {
        return Some(st(WATER, FALLS));
    }
    let (mut best, mut springs) = (9, 0);
    for d in [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)] {
        let (q, n, far) = beyond(r, d);
        if !wet(q) {
            continue;
        }
        let m = meta(q);
        if m == 0 {
            springs += 1;
            best = best.min(1 + far);
            continue;
        }
        // it only spreads where it cannot fall
        let under = r.get(n.0, n.1 - 1, n.2);
        if soaks(under) || wet(under) && meta(under) != 0 {
            continue;
        }
        best = best.min(if m & FALLS != 0 { 1 } else { (m & 7) + 1 } + far);
    }
    let under = r.get(c.0, c.1 - 1, c.2);
    if springs >= 2 && (under == WATER || !soaks(under) && !wet(under)) {
        // between two springs is a third
        return Some(WATER);
    }
    if best <= 7 { Some(st(WATER, best)) } else if wet(s) { Some(AIR) } else { None }
}

impl Stage {
    /// Something has changed here: water nearby may have somewhere to go.
    pub fn wake_water(&mut self, c: Cell) {
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let near = SIX.iter().map(|d| plus(c, *d)).chain([c]);
        let touched: Vec<Cell> = near.collect();
        if !touched.iter().any(|q| matches!(id(r.get(q.0, q.1, q.2)), WATER | SLUICE_UP)) {
            return;
        }
        for q in touched {
            if self.flood.known.insert(q) {
                self.flood.open.push_back(q);
            }
        }
    }

    /// Let it run on a little.
    pub fn run_water(&mut self, dt: f32) {
        self.flood.t += dt;
        if self.flood.t < 0.18 || self.flood.open.is_empty() {
            return;
        }
        self.flood.t = 0.0;
        let store = self.store.clone();
        let mut round = std::mem::take(&mut self.flood.open);
        let later = round.split_off(round.len().min(360));
        // everyone looks before anyone moves
        let mut r = Reader::new(&store);
        let moves: Vec<(Cell, State)> = round
            .iter()
            .filter_map(|c| {
                self.flood.known.remove(c);
                wanted(&mut r, *c).filter(|w| *w != r.get(c.0, c.1, c.2)).map(|w| (*c, w))
            })
            .collect();
        drop(r);
        self.flood.open = later;
        let mut loud: Option<Vec3> = None;
        for (c, w) in moves {
            if super::space::put(&self.store, c.0, c.1, c.2, w).is_none() {
                continue;
            }
            self.events.push(Event::Block { x: c.0, y: c.1, z: c.2 });
            if wet(w) {
                loud = Some(Vec3::new(c.0 as f32, c.1 as f32, c.2 as f32));
            }
            for d in SIX {
                let q = plus(c, d);
                if self.flood.known.insert(q) {
                    self.flood.open.push_back(q);
                }
            }
            // a raised gate passes it on
            for d in SIX {
                let q = plus(c, d);
                if self.store.get(q.0, q.1, q.2).is_some_and(|s| id(s) == SLUICE_UP) {
                    let q = plus(q, d);
                    if self.flood.known.insert(q) {
                        self.flood.open.push_back(q);
                    }
                }
            }
        }
        if let Some(at) = loud.filter(|_| self.rng.chance(0.35)) {
            self.events.push(Event::Sound { name: "splash", at, loud: 0.45 });
        }
    }

    /// Raise a floodgate, or let it down, and every gate joined to it.
    pub fn work_gate(&mut self, c: Cell) -> usize {
        let Some(s) = self.store.get(c.0, c.1, c.2).filter(|s| matches!(id(*s), SLUICE | SLUICE_UP)) else { return 0 };
        let (was, to) = if id(s) == SLUICE { (SLUICE, st(SLUICE_UP, shape::CEIL)) } else { (SLUICE_UP, SLUICE) };
        let mut open = vec![c];
        let mut done = FxHashSet::default();
        while let Some(q) = open.pop() {
            if done.len() > 160 || !self.store.get(q.0, q.1, q.2).is_some_and(|s| id(s) == was) || !done.insert(q) {
                continue;
            }
            super::space::put(&self.store, q.0, q.1, q.2, to);
            self.changed(q);
            open.extend(SIX.iter().map(|d| plus(q, *d)));
        }
        for q in &done {
            self.wake_water(*q);
        }
        let at = Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5, c.2 as f32 + 0.5);
        self.events.push(Event::Sound { name: "metal", at, loud: 0.7 });
        done.len()
    }

    /// A lever works whatever gates are within a few strides of it.
    pub fn pull_lever(&mut self, c: Cell) -> usize {
        const R: i32 = 9;
        let mut gates = vec![];
        for y in c.1 - 6..=c.1 + 6 {
            for z in c.2 - R..=c.2 + R {
                for x in c.0 - R..=c.0 + R {
                    if self.store.get(x, y, z).is_some_and(|s| matches!(id(s), SLUICE | SLUICE_UP)) {
                        gates.push((x, y, z));
                    }
                }
            }
        }
        // each run of gates turns over once, however many cells it has
        let before: Vec<(Cell, u16)> = gates.iter().filter_map(|g| self.store.get(g.0, g.1, g.2).map(|s| (*g, id(s)))).collect();
        let mut n = 0;
        for (g, was) in before {
            if self.store.get(g.0, g.1, g.2).is_some_and(|s| id(s) == was) {
                n += self.work_gate(g);
            }
        }
        if n > 0 {
            self.soc.p_mut(PLAYER).practise(super::item::Skill::Metal, 0.05);
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;

    #[test]
    fn it_runs_falls_thins_and_dries() {
        let mut st_ = Stage::new(world(5), floor());
        let set = |s: &mut Stage, c: Cell, b: State| { super::super::space::put(&s.store, c.0, c.1, c.2, b); s.wake_water(c) };
        let at = |s: &Stage, c: Cell| s.store.get(c.0, c.1, c.2).unwrap_or(AIR);
        // a walled channel along x from a spring, with a gate in it and a drop at the end
        for x in -2..16 {
            for z in [4, 6] {
                set(&mut st_, (x, 64, z), STONE);
            }
        }
        set(&mut st_, (-2, 64, 5), STONE);
        set(&mut st_, (3, 64, 5), SLUICE);
        for x in 7..9 {
            set(&mut st_, (x, 63, 5), AIR);
            set(&mut st_, (x, 62, 5), STONE);
        }
        set(&mut st_, (0, 64, 5), WATER);
        let run = |s: &mut Stage, secs: f32| for _ in 0..(secs / 0.05) as i32 { s.run_water(0.05) };
        run(&mut st_, 6.0);
        assert_eq!((meta(at(&st_, (1, 64, 5))), meta(at(&st_, (2, 64, 5)))), (1, 2), "it thins as it goes");
        assert_eq!(at(&st_, (4, 64, 5)), AIR, "the gate holds");
        assert_eq!(st_.work_gate((3, 64, 5)), 1);
        run(&mut st_, 8.0);
        assert!(wet(at(&st_, (4, 64, 5))) && wet(at(&st_, (6, 64, 5))));
        assert!(wet(at(&st_, (7, 63, 5))) && meta(at(&st_, (7, 63, 5))) & FALLS != 0, "over the edge");
        assert_eq!(at(&st_, (12, 64, 5)), AIR, "and no further than it can");
        assert!(st_.pull_lever((4, 65, 2)) == 1);
        run(&mut st_, 14.0);
        assert!((4..12).all(|x| at(&st_, (x, 64, 5)) == AIR) && at(&st_, (7, 63, 5)) == AIR, "cut off, it dries");
        assert_eq!(at(&st_, (0, 64, 5)), WATER, "the spring does not fail");
        assert!(st_.flood.open.is_empty(), "and then it is still");
        // two springs make a third between them
        set(&mut st_, (2, 64, 5), WATER);
        run(&mut st_, 2.0);
        assert_eq!(at(&st_, (1, 64, 5)), WATER);
    }
}
