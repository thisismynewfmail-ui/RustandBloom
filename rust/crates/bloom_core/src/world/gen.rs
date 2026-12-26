//! Fills columns: rock, water, caves, ore, then whatever grows or was built.

use super::block::*;
use super::chunk::*;
use super::flora;
use super::map::*;
use crate::noise::*;
use crate::rng::{hash, hash01, Rng};
use std::sync::Arc;

/// Anything that reshapes the ground or builds on it: towns, roads, ruins.
pub trait Overlay: Send + Sync {
    /// Wanted ground height here and how strongly, 0..1.
    fn grade(&self, x: f32, z: f32) -> Option<(f32, f32)>;
    /// Keep trees and tall grass off this spot?
    fn cleared(&self, x: i32, z: i32) -> bool;
    /// Write blocks and props into a finished column.
    fn stamp(&self, col: &mut Column, ground: &dyn Fn(i32, i32) -> i32);
    /// Simplified masses for the horizon, inside a rectangle of world metres.
    fn skyline(&self, x0: f32, z0: f32, x1: f32, z1: f32, detail: u8, out: &mut Vec<super::far::Mass>);
    /// Paved or tilled ground as seen from afar.
    fn paint(&self, x: f32, z: f32) -> Option<State>;
}

/// Trees stand one to a cell of this many metres.
pub const LATTICE: i32 = 5;

pub struct Generator {
    pub map: Arc<Map>,
    pub over: Option<Arc<dyn Overlay>>,
}

impl Generator {
    pub fn height(&self, x: i32, z: i32) -> (i32, i32) {
        let (fx, fz) = (x as f32 + 0.5, z as f32 + 0.5);
        let (mut h, w) = self.map.ground(fx, fz);
        if let Some((t, k)) = self.over.as_ref().and_then(|o| o.grade(fx, fz)) {
            // graded ground never floods: build it up above the water instead
            let t = if w > 0.0 { t.max(w + 1.0) } else { t };
            h += (t - h) * k;
        }
        (h.floor() as i32, w as i32)
    }

    /// Surface and subsoil for a column of ground.
    pub fn skin(&self, wx: i32, wz: i32, h: i32, w: i32, slope: i32, b: Biome) -> (State, State) {
        let s = self.map.seed as u32;
        let (mut t, mut u) = b.soil();
        if h < w {
            return if w - h > 7 {
                (GRAVEL, STONE)
            } else if hash01(9, &[wx as i64 / 5, wz as i64 / 5]) < 0.18 {
                (CLAY, CLAY)
            } else {
                (SAND, SAND)
            };
        }
        if slope >= 5 && b != Biome::Blight {
            // too steep to hold soil
            (t, u) = match b {
                Biome::Desert => (SANDSTONE, SANDSTONE),
                Biome::Badlands => (RED_SANDSTONE, RED_SANDSTONE),
                Biome::Peaks if slope < 8 => (SNOW, STONE),
                _ => (STONE, STONE),
            };
        } else if b == Biome::Alpine && (slope >= 3 || perlin2(s ^ 61, wx as f32 * 0.05, wz as f32 * 0.05) > 0.25) {
            (t, u) = (STONE, STONE);
        } else if h <= w + 1 && w > 0 && matches!(t, GRASS) && hash01(8, &[wx as i64, wz as i64]) < 0.6 {
            t = if b == Biome::Marsh { MUD } else { SAND };
        }
        (t, u)
    }

    /// The tree rooted in one cell of the five-metre lattice, if any.
    pub fn tree_in(&self, gx: i32, gz: i32) -> Option<(i32, i32, u64, Biome, flora::Tree)> {
        let s = self.map.seed;
        let k = hash(s ^ 0x7E, &[gx as i64, gz as i64]);
        let mut r = Rng::new(k);
        let (tx, tz) = (gx * LATTICE + r.int(0, LATTICE - 1), gz * LATTICE + r.int(0, LATTICE - 1));
        let b = self.map.biome_at(tx as f32, tz as f32);
        if b.trees() <= 0.0 {
            return None;
        }
        let stand = fbm2(s as u32 ^ 82, tx as f32 * 0.017, tz as f32 * 0.017, 2) * 0.5 + 0.5;
        if !r.chance(b.trees() * (0.35 + 1.25 * stand)) || self.over.as_ref().is_some_and(|o| o.cleared(tx, tz)) {
            return None;
        }
        Some((tx, tz, k, b, flora::tree_for(b, &mut r)))
    }

    pub fn column(&self, cx: i32, cz: i32) -> Column {
        let mut c = Column::empty(cx, cz);
        let s = self.map.seed as u32;
        let (ox, oz) = (cx * 32, cz * 32);
        if ox < 0 || oz < 0 || ox >= SIZE as i32 || oz >= SIZE as i32 {
            for z in 0..32 {
                for x in 0..32 {
                    for y in 0..SEA as i32 {
                        c.set(x, y, z, if y < 30 { STONE } else { WATER });
                    }
                }
            }
            c.rebuild_top();
            return c;
        }
        let mut hm = [[(0i32, 0i32); 34]; 34];
        for (z, row) in hm.iter_mut().enumerate() {
            for (x, v) in row.iter_mut().enumerate() {
                *v = self.height(ox + x as i32 - 1, oz + z as i32 - 1);
            }
        }
        let top = hm.iter().flatten().map(|h| h.0.max(h.1)).max().unwrap_or(64);

        // caves: two noise sheets whose crossing makes tunnels, plus rare halls
        let caves = CaveField::new(s, ox, oz, top);

        let mut data = vec![AIR; (32 * 32 * (top + 2).max(1)) as usize];
        let at = |x: i32, y: i32, z: i32| ((y * 32 + z) * 32 + x) as usize;
        let mut biomes = [[Biome::Meadow; 32]; 32];
        for z in 0..32 {
            for x in 0..32 {
                let (h, w) = hm[z as usize + 1][x as usize + 1];
                let (wx, wz) = (ox + x, oz + z);
                let b = self.map.biome_at(wx as f32, wz as f32);
                biomes[z as usize][x as usize] = b;
                let slope = {
                    let g = |a: usize, b: usize| hm[b][a].0;
                    let (i, j) = (x as usize + 1, z as usize + 1);
                    (g(i + 1, j) - g(i - 1, j)).abs().max((g(i, j + 1) - g(i, j - 1)).abs())
                };
                let under = h < w;
                // nobody builds over a cave mouth, and nobody leaves one in a street
                let settled = self.over.as_ref().is_some_and(|o| o.cleared(wx, wz));
                let (t, u) = self.skin(wx, wz, h, w, slope, b);
                let depth = 3 + (hash01(7, &[wx as i64, wz as i64]) * 2.0) as i32;
                // broad strata, folded gently
                let fold = fbm2(s ^ 71, wx as f32 * 0.008, wz as f32 * 0.008, 2) * 16.0;
                for y in 0..=h {
                    let mut v = if y == h {
                        t
                    } else if y > h - depth {
                        u
                    } else {
                        let k = y as f32 + fold;
                        if y < 6 + (fold * 0.2) as i32 || k < 22.0 {
                            DEEPSTONE
                        } else {
                            match ((k * 0.115).floor() as i64).rem_euclid(9) {
                                2 => GRANITE,
                                5 => LIMESTONE,
                                7 => if b == Biome::Badlands { RED_SANDSTONE } else { CHALK },
                                _ => STONE,
                            }
                        }
                    };
                    if y > 2 && (y < h - if settled { 16 } else { 3 } || (y <= h && !settled && !under && slope < 5 && caves.mouth(x, z))) && caves.open(x, y, z) && !(under && y > h - 6) {
                        v = if y < 9 { LAVA } else { AIR };
                    }
                    data[at(x, y, z)] = v;
                }
                for y in (h + 1)..=w {
                    data[at(x, y, z)] = WATER;
                }
                if w > h && self.map.linear(&self.map.temp, wx as f32, wz as f32) < 0.15 && w > 0 {
                    data[at(x, w, z)] = ICE;
                }
            }
        }
        self.ores(&mut data, cx, cz, top);

        // hand the dense buffer over section by section
        for sy in 0..SECTIONS as i32 {
            if sy * 32 > top + 1 {
                break;
            }
            let mut v = vec![AIR; 32 * 32 * 32];
            for y in 0..32 {
                let wy = sy * 32 + y;
                if wy < top + 2 {
                    let a = at(0, wy, 0);
                    let b = ix(0, y, 0);
                    v[b..b + 1024].copy_from_slice(&data[a..a + 1024]);
                }
            }
            c.sec[sy as usize] = Sec::from_vec(v);
        }
        self.plants(&mut c, &hm, &biomes);
        if let Some(o) = &self.over {
            o.stamp(&mut c, &|x, z| {
                let (lx, lz) = (x - ox + 1, z - oz + 1);
                if (0..34).contains(&lx) && (0..34).contains(&lz) { hm[lz as usize][lx as usize].0 } else { self.height(x, z).0 }
            });
        }
        c.rebuild_top();
        c
    }

    fn ores(&self, d: &mut [State], cx: i32, cz: i32, top: i32) {
        let mut r = Rng::new(hash(self.map.seed ^ 0x0E, &[cx as i64, cz as i64]));
        let blight = self.map.biome_at(cx as f32 * 32.0 + 16.0, cz as f32 * 32.0 + 16.0) == Biome::Blight;
        // kind, veins per column, size, highest y
        let table = [
            (ORE_COAL, 11, 13, 130), (ORE_COPPER, 8, 10, 96), (ORE_IRON, 9, 9, 80), (ORE_SALT, 2, 14, 90), (ORE_SULFUR, 2, 8, 40),
            (ORE_SILVER, 3, 6, 46), (ORE_GOLD, 2, 6, 34), (ORE_RUBY, 1, 4, 24), (ORE_SAPPHIRE, 1, 4, 24), (CRYSTAL, 1, 12, 30), (CLAY, 2, 18, 60),
            (ORE_MARROW, if blight { 10 } else { 0 }, 14, 64),
        ];
        for (k, n, size, max) in table {
            for _ in 0..n {
                if matches!(k, ORE_RUBY | ORE_SAPPHIRE | CRYSTAL) && !r.chance(0.35) {
                    continue;
                }
                let (mut x, mut y, mut z) = (r.range(1.0, 31.0), r.range(4.0, (max.min(top - 4)).max(6) as f32), r.range(1.0, 31.0));
                let (a, b) = (r.f32() * 6.283, r.range(-0.4, 0.4));
                for _ in 0..size {
                    for (dx, dy, dz) in [(0, 0, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1)] {
                        let (ix, iy, iz) = (x as i32 + dx, y as i32 + dy, z as i32 + dz);
                        if (0..32).contains(&ix) && (0..32).contains(&iz) && iy > 1 && iy < top {
                            let i = ((iy * 32 + iz) * 32 + ix) as usize;
                            if matches!(d[i], STONE | DEEPSTONE | GRANITE | LIMESTONE | CHALK) && r.chance(0.72) {
                                d[i] = k;
                            }
                        }
                    }
                    x += a.cos() * 0.8 + r.range(-0.5, 0.5);
                    y += b + r.range(-0.4, 0.4);
                    z += a.sin() * 0.8 + r.range(-0.5, 0.5);
                }
            }
        }
    }

    fn plants(&self, c: &mut Column, hm: &[[(i32, i32); 34]; 34], biomes: &[[Biome; 32]; 32]) {
        let (ox, oz) = (c.cx * 32, c.cz * 32);
        let s = self.map.seed;
        let clear = |x: i32, z: i32| self.over.as_ref().is_some_and(|o| o.cleared(x, z));
        for z in 0..32 {
            for x in 0..32 {
                let (h, w) = hm[z as usize + 1][x as usize + 1];
                let b = biomes[z as usize][x as usize];
                let (wx, wz) = (ox + x, oz + z);
                if h < w {
                    let mut r = Rng::new(hash(s ^ 0xF2, &[wx as i64, wz as i64]));
                    if w - h <= 2 && b == Biome::Marsh && r.chance(0.10) {
                        c.set(x, w + 1, z, LILY);
                    }
                    continue;
                }
                let ground = c.get(x, h, z);
                if !matches!(ground, GRASS | SAND | MOSS | RED_SAND | BIO_SINEW | SNOW) || clear(wx, wz) {
                    continue;
                }
                let mut r = Rng::new(hash(s ^ 0xF1, &[wx as i64, wz as i64]));
                let patch = fbm2(s as u32 ^ 81, wx as f32 * 0.055, wz as f32 * 0.055, 2) * 0.5 + 0.5;
                let v = flora::cover(b, &mut r, patch);
                if v != AIR {
                    c.set(x, h + 1, z, v);
                } else if matches!(b, Biome::SnowTaiga | Biome::Tundra) && ground == GRASS {
                    c.set(x, h + 1, z, st(SNOW_LAYER, r.int(0, 1) as u16));
                }
            }
        }
        // trees on a jittered five-metre lattice, shared by neighbouring columns
        const G: i32 = LATTICE;
        let reach = 8;
        for gz in (oz - reach).div_euclid(G)..=(oz + 31 + reach).div_euclid(G) {
            for gx in (ox - reach).div_euclid(G)..=(ox + 31 + reach).div_euclid(G) {
                let Some((tx, tz, k, b, t)) = self.tree_in(gx, gz) else { continue };
                let (lx, lz) = (tx - ox + 1, tz - oz + 1);
                let (h, w) = if (0..34).contains(&lx) && (0..34).contains(&lz) { hm[lz as usize][lx as usize] } else { self.height(tx, tz) };
                if h < w || h > 176 {
                    continue;
                }
                // no trees clinging to cliffs
                let (h2, _) = self.map.ground(tx as f32 + 2.5, tz as f32 + 0.5);
                if (h2 - h as f32).abs() > 5.0 {
                    continue;
                }
                let snowy = matches!(b, Biome::SnowTaiga | Biome::Tundra | Biome::Peaks);
                flora::grow(t, k ^ 1, snowy, &mut |dx, dy, dz, v| {
                    let (x, y, z) = (tx + dx - ox, h + 1 + dy, tz + dz - oz);
                    if !(0..32).contains(&x) || !(0..32).contains(&z) || !(0..HEIGHT).contains(&y) {
                        return;
                    }
                    let was = c.get(x, y, z);
                    let k = fast()[id(was) as usize].kind;
                    let soft = matches!(k, Kind::Air | Kind::Plant | Kind::Layer);
                    let leaf = matches!(fast()[id(v) as usize].kind, Kind::Leaves | Kind::Layer);
                    if soft || (!leaf && k == Kind::Leaves) {
                        if fast()[id(v) as usize].kind == Kind::Layer && !matches!(k, Kind::Air) {
                            return;
                        }
                        c.set(x, y, z, v);
                    }
                });
            }
        }
    }
}

/// Coarse 3-D noise, interpolated: a cave system for the price of a few samples.
struct CaveField {
    a: Vec<f32>,
    b: Vec<f32>,
    hall: Vec<f32>,
    mouth: Vec<f32>,
    ny: usize,
}
impl CaveField {
    const XZ: usize = 9;
    fn new(s: u32, ox: i32, oz: i32, top: i32) -> CaveField {
        let ny = (top / 4 + 2) as usize;
        let n = Self::XZ * Self::XZ * ny;
        let mut c = CaveField { a: Vec::with_capacity(n), b: Vec::with_capacity(n), hall: Vec::with_capacity(n), mouth: vec![], ny };
        for y in 0..ny {
            for z in 0..Self::XZ {
                for x in 0..Self::XZ {
                    let (px, py, pz) = ((ox + x as i32 * 4) as f32, y as f32 * 4.0, (oz + z as i32 * 4) as f32);
                    c.a.push(perlin3(s ^ 91, px * 0.021, py * 0.034, pz * 0.021));
                    c.b.push(perlin3(s ^ 92, px * 0.021, py * 0.034, pz * 0.021));
                    c.hall.push(fbm3(s ^ 93, px * 0.012, py * 0.024, pz * 0.012, 2));
                }
            }
        }
        for z in 0..Self::XZ {
            for x in 0..Self::XZ {
                c.mouth.push(perlin2(s ^ 94, (ox + x as i32 * 4) as f32 * 0.018, (oz + z as i32 * 4) as f32 * 0.018));
            }
        }
        c
    }
    fn tri(&self, f: &[f32], x: i32, y: i32, z: i32) -> f32 {
        let (ix, iy, iz) = ((x / 4) as usize, ((y / 4) as usize).min(self.ny - 2), (z / 4) as usize);
        let (fx, fy, fz) = ((x % 4) as f32 / 4.0, (y as f32 / 4.0 - iy as f32).min(1.0), (z % 4) as f32 / 4.0);
        let g = |a: usize, b: usize, c: usize| f[((iy + b) * Self::XZ + iz + c) * Self::XZ + ix + a];
        let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
        l(
            l(l(g(0, 0, 0), g(1, 0, 0), fx), l(g(0, 0, 1), g(1, 0, 1), fx), fz),
            l(l(g(0, 1, 0), g(1, 1, 0), fx), l(g(0, 1, 1), g(1, 1, 1), fx), fz),
            fy,
        )
    }
    fn open(&self, x: i32, y: i32, z: i32) -> bool {
        let (a, b) = (self.tri(&self.a, x, y, z), self.tri(&self.b, x, y, z));
        if a * a + b * b < 0.0085 {
            return true;
        }
        y < 52 && self.tri(&self.hall, x, y, z) > 0.44
    }
    /// May a cave break the surface here?
    fn mouth(&self, x: i32, z: i32) -> bool {
        self.mouth[(z / 4) as usize * Self::XZ + (x / 4) as usize] > 0.36
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn columns_match_at_their_borders_and_come_quickly() {
        let g = Generator { map: Arc::new(Map::generate(7)), over: None };
        // find some land
        let i = g.map.h.iter().position(|h| *h > 90.0).unwrap() as i32;
        let (cx, cz) = (i % MAP, i / MAP);
        let t = std::time::Instant::now();
        let a = g.column(cx, cz);
        let b = g.column(cx + 1, cz);
        eprintln!("column: {:.1} ms", t.elapsed().as_secs_f32() * 500.0);
        for z in 0..32 {
            let (ha, _) = g.height(cx * 32 + 31, cz * 32 + z);
            let (hb, _) = g.height(cx * 32 + 32, cz * 32 + z);
            assert!((ha - hb).abs() < 14, "a cliff exactly on a chunk border");
        }
        // same column twice is the same column
        let c = g.column(cx, cz);
        for y in 0..200 {
            for k in 0..32 {
                assert_eq!(a.get(k, y, 31 - k), c.get(k, y, 31 - k));
            }
        }
        assert!(b.max_top() > 60);
    }
}
