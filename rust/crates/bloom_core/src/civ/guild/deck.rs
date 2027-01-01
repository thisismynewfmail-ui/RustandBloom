//! Flat roofs, and what collects on them.
//!
//! From the street nobody sees it; from the next house everybody does. A parapet, a hut where the stairs come up, tanks on
//! legs, ducts that go nowhere in particular, and a chair that somebody has carried up there.

use super::wall::*;
use super::Build;
use crate::civ::canvas::KEEP;
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::rng::Rng;
use crate::world::block::*;
use crate::world::props::p;

/// What may stand on a roof.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum On {
    /// the hut over the stairs
    Hut,
    /// a tank of boards on iron legs
    Tank,
    /// grey boxes that hum, with a fan in them
    Cooler,
    /// ducts
    Duct,
    Mast,
    Solar,
    /// beds of earth and a tree
    Garden,
    /// chairs, a parasol, washing
    Life,
    Dish,
    /// a tower that catches the wind and sends it down
    Catcher,
}

impl Build<'_> {
    /// A parapet on every wall that ends in the sky: `high` blocks of it and a coping.
    pub fn parapet(&mut self, high: i32, m: Id, cap: State) {
        for q in self.faces_last() {
            self.parapet_on(&q, high, m, cap);
        }
    }
    pub fn parapet_on(&mut self, q: &Face, high: i32, m: Id, cap: State) {
        for u in 0..q.len {
            for k in 1..=high {
                self.put(q, u, q.hi + k, 0, m);
            }
            if cap != KEEP {
                self.put(q, u, q.hi + high + 1, 0, cap);
            }
        }
    }
    /// Cells of flat roof over a storey, so far in from its edge that one would dare to stand there.
    pub fn roof_cells(&self, f: i32, inset: i32) -> Vec<(i32, i32)> {
        let on = |x: i32, z: i32| self.sh.mask(f, x, z) && !self.sh.mask(f + 1, x, z);
        (0..self.k.d)
            .flat_map(|z| (0..self.k.w).map(move |x| (x, z)))
            .filter(|(x, z)| (-inset..=inset).all(|b| (-inset..=inset).all(|a| on(x + a, z + b))) && !self.tops.iter().any(|t| t.at(*x as f32 + 0.5, *z as f32 + 0.5).is_some()))
            .collect()
    }
    /// A tree that has been told not to grow: as high as a door and a half.
    pub fn small_tree(&mut self, x: i32, y: i32, z: i32) {
        use crate::civ::style::*;
        let (log, leaf) = match self.k.o.culture { YUKI | KURO => (CHERRY_LOG, LEAVES_CHERRY), GRAU => (DARK_LOG, LEAVES_CRIMSON), OSSU | SALT => (PALM_LOG, LEAVES_OLIVE), METRO => (BIRCH_LOG, LEAVES_BIRCH), _ => (OAK_LOG, LEAVES_OAK) };
        for k in 0..2 {
            self.k.soft(x, y + k, z, st(log, shape::POST));
        }
        for (a, h, b) in [(0, 2, 0), (1, 2, 0), (-1, 2, 0), (0, 2, 1), (0, 2, -1), (0, 3, 0)] {
            self.k.soft(x + a, y + h, z + b, leaf);
        }
    }
    /// Is there nothing on the roof there, over so many cells?
    fn roof_free(&self, x: i32, z: i32, w: i32, d: i32, y: i32, cells: &[(i32, i32)]) -> bool {
        (0..d).all(|b| (0..w).all(|a| cells.contains(&(x + a, z + b)) && matches!(self.k.c.get(x + a, y, z + b), KEEP | AIR)))
    }

    /// Put things on the roof over a storey: as many as there is room for, up to `n`, out of these.
    pub fn clutter(&mut self, f: i32, n: i32, of: &[On]) {
        let cells = self.roof_cells(f, 1);
        if cells.len() < 6 || of.is_empty() {
            return;
        }
        let y = self.sh.ys[f as usize + 1] + 1;
        let mut r = self.k.r.fork("roof");
        for i in 0..n {
            let what = if (i as usize) < of.len() { of[i as usize] } else { of[r.below(of.len())] };
            let (w, d) = match what { On::Hut => (3, 3), On::Tank => (3, 3), On::Cooler => (2, 2), On::Duct => (4, 1), On::Solar => (3, 2), On::Garden => (4, 3), On::Life => (3, 2), On::Catcher => (3, 3), _ => (1, 1) };
            for _ in 0..14 {
                let (x, z) = cells[r.below(cells.len())];
                if self.roof_free(x, z, w, d, y, &cells) {
                    self.stand_on_roof(what, x, y, z, &mut r);
                    break;
                }
            }
        }
    }
    fn stand_on_roof(&mut self, what: On, x: i32, y: i32, z: i32, r: &mut Rng) {
        let m = self.m;
        match what {
            On::Hut => {
                self.k.walls((x, z, x + 2, z + 2), y, y + 2, m.upper);
                self.k.fill((x, y + 3, z), (x + 2, y + 3, z + 2), low(m.trim));
                self.k.put(x + 1, y + 1, z + 1, AIR);
                self.k.door(x + 1, y, z, N, DOOR_STEEL);
                self.k.soft(x + 1, y + 2, z - 1, slope(m.metal));
            }
            On::Tank => {
                let c = (x as f32 + 1.0, z as f32 + 1.0);
                for (a, b) in [(0, 0), (2, 0), (0, 2), (2, 2)] {
                    self.k.post(x + a, z + b, y, y + 1, st(m.metal, shape::THIN));
                }
                self.k.fill((x, y + 2, z), (x + 2, y + 4, z + 2), SPRUCE);
                self.k.cone(c.0, y + 5, c.1, 1.8, 2, 1.0, m.metal, None);
            }
            On::Cooler => {
                self.k.fill((x, y, z), (x + 1, y, z + 1), VENT);
                // the fan lies on its back in it
                let at = v(x as f32 + 1.0, y as f32 + 1.1, z as f32 + 1.0);
                let b = vec![([0, 0, 0], st(STEEL_DARK, shape::CARPET)), ([-1, 0, 0], st(STEEL, shape::CARPET)), ([0, 0, -1], st(STEEL, shape::CARPET)), ([-1, 0, -1], st(STEEL_DARK, shape::CARPET))];
                self.moves(at, Motion::Spin { axis: 1, rate: 0.9 }, b, false);
            }
            On::Duct => {
                for a in 0..4 {
                    self.k.put(x + a, y, z, if a % 3 == 1 { VENT } else { st(CORRUGATED, shape::CUBE) });
                }
                self.k.put(x + 3, y + 1, z, VENT);
            }
            On::Mast => {
                let h = r.int(5, 11);
                for k in 0..h {
                    self.k.put(x, y + k, z, st(m.metal, if k < 2 { shape::POST } else { shape::THIN }));
                }
                self.k.put(x, y + h, z, st(NEON_RED, shape::WALL));
                for k in (2..h).step_by(3) {
                    self.k.soft(x + 1, y + k, z, st(m.metal, shape::BEAM_X));
                    self.k.soft(x - 1, y + k, z, st(m.metal, shape::BEAM_X));
                }
            }
            On::Solar => {
                for b in 0..2 {
                    for a in 0..3 {
                        self.k.put(x + a, y, z + b, if b == 0 { st(SOLAR, shape::SLAB) } else { st(SOLAR, shape::STAIR + S as u16) });
                    }
                }
            }
            On::Garden => {
                for b in 0..3 {
                    for a in 0..4 {
                        let rim = a == 0 || a == 3 || b == 0 || b == 2;
                        self.k.put(x + a, y, z + b, if rim { st(m.trim, shape::SLAB) } else { GRASS });
                        if !rim || r.chance(0.3) {
                            continue;
                        }
                    }
                }
                self.small_tree(x + 1, y + 1, z + 1);
                self.k.put(x + 2, y + 1, z + 1, HEDGE);
            }
            On::Life => {
                self.k.prop(p::CHAIR, x as f32 + 0.5, y as f32, z as f32 + 0.6, 1.0);
                self.k.prop(p::LAUNDRY, x as f32 + 1.6, y as f32, z as f32 + 1.5, 0.0);
                self.k.prop(p::POT_PLANT, x as f32 + 2.5, y as f32, z as f32 + 0.5, 0.0);
            }
            On::Dish => self.k.prop(p::DISH, x as f32 + 0.5, y as f32, z as f32 + 0.5, 2.0),
            On::Catcher => {
                self.k.walls((x, z, x + 2, z + 2), y, y + 4, m.upper);
                for (a, b) in [(1, 0), (0, 1), (2, 1), (1, 2)] {
                    for k in 2..=3 {
                        self.k.put(x + a, y + k, z + b, st(m.rail, shape::PANE));
                    }
                }
                self.k.fill((x, y + 5, z), (x + 2, y + 5, z + 2), low(m.trim));
            }
        }
    }
}
