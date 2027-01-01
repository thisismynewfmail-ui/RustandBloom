//! The first continent: sixteen kilometres, 512 cells on a side, as `map.rs` once made it.
//!
//! Worlds begun on it are still standing on it. Ground nobody has touched is worked out afresh each
//! time a world is opened, so the recipe must stay exactly as it was: heights, lakes and rivers come
//! out of here to the last block, and are then set down in the corner of a larger sea. Nothing here
//! should ever change again.

use super::genesis::Genesis;
use super::map::{Biome, Map, Reach, CELL, SEA, USUAL as MAP};
use crate::noise::*;
use crate::rng::{hash01, splitmix};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// Its side, in cells.
const OLD: i32 = 512;

#[inline]
fn mi(x: i32, z: i32) -> usize {
    (z.clamp(0, OLD - 1) * OLD + x.clamp(0, OLD - 1)) as usize
}

#[derive(PartialEq)]
struct Cel(f32, usize);
impl Eq for Cel {}
impl Ord for Cel {
    fn cmp(&self, o: &Self) -> Ordering {
        o.0.partial_cmp(&self.0).unwrap_or(Ordering::Equal).then(o.1.cmp(&self.1))
    }
}
impl PartialOrd for Cel {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The small map while it is being made.
struct Old {
    seed: u64,
    h: Vec<f32>,
    lake: Vec<f32>,
    temp: Vec<f32>,
    rain: Vec<f32>,
    flow: Vec<f32>,
    biome: Vec<u8>,
    rough: Vec<f32>,
    reaches: Vec<Reach>,
}

impl Old {
    fn generate(seed: u64) -> Old {
        let n = (OLD * OLD) as usize;
        let s = splitmix(seed) as u32;
        let mut m = Old {
            seed, h: vec![0.0; n], lake: vec![0.0; n], temp: vec![0.0; n], rain: vec![0.0; n], flow: vec![0.0; n],
            biome: vec![0; n], rough: vec![0.0; n], reaches: vec![],
        };
        for z in 0..OLD {
            for x in 0..OLD {
                let (u, v) = (x as f32 / OLD as f32, z as f32 / OLD as f32);
                // warped coordinates keep coastlines from looking like noise
                let wx = u * 5.0 + 0.55 * fbm2(s ^ 1, u * 4.0, v * 4.0, 3);
                let wz = v * 5.0 + 0.55 * fbm2(s ^ 2, u * 4.0, v * 4.0, 3);
                let (dx, dz) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
                // two broad lobes of land, bitten into by the noise
                let edge = (dx * dx).max(dz * dz);
                let a = hash01(seed, &[1]) * 6.283;
                let (lx, lz) = (a.cos() * 0.34, a.sin() * 0.34);
                let lobe = (1.0 - ((dx - lx).powi(2) + (dz - lz).powi(2)).sqrt() / 0.86).max(1.0 - ((dx + lx).powi(2) + (dz + lz).powi(2)).sqrt() / 0.74);
                let cont = 0.02 + 0.62 * lobe + 0.88 * fbm2(s ^ 3, wx * 0.9, wz * 0.9, 6) - smooth(0.60, 0.95, edge + 0.22 * fbm2(s ^ 8, u * 6.0, v * 6.0, 3)) * 1.35;
                let e = if cont < 0.0 {
                    SEA + cont * 62.0 - 2.0
                } else {
                    let inland = smooth(0.0, 0.30, cont);
                    let mask = smooth(-0.04, 0.34, fbm2(s ^ 4, wx * 0.8 + 9.0, wz * 0.8, 3)) * inland;
                    let ridge = ridged2(s ^ 5, wx * 1.5, wz * 1.5, 5);
                    let hills = (fbm2(s ^ 6, wx * 3.2, wz * 3.2, 4) * 0.5 + 0.5) * inland;
                    m.rough[mi(x, z)] = (0.18 + 0.55 * mask + 0.35 * smooth(0.45, 0.8, hills)).min(1.0) * (0.35 + 0.65 * inland);
                    SEA + 2.4 + 9.0 * inland + 20.0 * hills * hills + 128.0 * mask * ridge.powf(1.35)
                };
                m.h[mi(x, z)] = e.clamp(12.0, 212.0);
            }
        }
        m.climate(s);
        m.drain();
        m.classify(s);
        m
    }

    fn climate(&mut self, s: u32) {
        for z in 0..OLD {
            // moisture carried on a westerly, dropped as the ground rises
            let mut wet = 1.0f32;
            let mut last = SEA;
            for x in 0..OLD {
                let i = mi(x, z);
                let h = self.h[i];
                let (u, v) = (x as f32 / OLD as f32, z as f32 / OLD as f32);
                if h <= SEA {
                    wet = (wet + 0.045).min(1.0);
                } else {
                    let lift = (h - last).max(0.0) * 0.012;
                    wet = (wet - lift - 0.0012).max(0.16);
                }
                last = h;
                let local = fbm2(s ^ 11, u * 6.0, v * 6.0, 4) * 0.58;
                self.rain[i] = (wet * 0.75 + 0.12 + local).clamp(0.0, 1.0);
                // cold in the north, warm in the south, colder with height
                let t = 0.10 + 0.86 * v + fbm2(s ^ 12, u * 4.0, v * 4.0, 3) * 0.20 - (h - SEA).max(0.0) * 0.0044;
                self.temp[i] = t.clamp(0.0, 1.0);
            }
        }
        // weather does not respect grid rows: mix rain across latitudes
        for _ in 0..3 {
            let src = self.rain.clone();
            for z in 0..OLD {
                for x in 0..OLD {
                    let mut a = 0.0;
                    for k in -4..=4 {
                        a += src[mi(x + k / 2, z + k)];
                    }
                    self.rain[mi(x, z)] = a / 9.0;
                }
            }
        }
    }

    /// Priority-flood: `(filled height, downhill neighbour, cells lowest first)`.
    fn flood(&self) -> (Vec<f32>, Vec<usize>, Vec<usize>) {
        let n = (OLD * OLD) as usize;
        let mut fill = vec![f32::MAX; n];
        let mut to = vec![usize::MAX; n];
        let mut order = Vec::with_capacity(n);
        let mut q = BinaryHeap::new();
        for z in 0..OLD {
            for x in 0..OLD {
                let i = mi(x, z);
                if self.h[i] <= SEA || x == 0 || z == 0 || x == OLD - 1 || z == OLD - 1 {
                    fill[i] = self.h[i];
                    q.push(Cel(self.h[i], i));
                }
            }
        }
        while let Some(Cel(e, i)) = q.pop() {
            if e > fill[i] {
                continue;
            }
            order.push(i);
            let (x, z) = (i as i32 % OLD, i as i32 / OLD);
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
                let (a, b) = (x + dx, z + dz);
                if !(0..OLD).contains(&a) || !(0..OLD).contains(&b) {
                    continue;
                }
                let j = mi(a, b);
                if fill[j] == f32::MAX {
                    // the tiny slope keeps water moving across flats
                    fill[j] = self.h[j].max(e + 0.012);
                    to[j] = i;
                    q.push(Cel(fill[j], j));
                }
            }
        }
        (fill, to, order)
    }

    /// Fill the basins, then send rain downhill.
    fn drain(&mut self) {
        let n = (OLD * OLD) as usize;
        let (fill, ..) = self.flood();
        for i in 0..n {
            // Shallow basins have long since silted up into plains, gently uneven ones,
            // so water still has to find its way across. Deep ones hold lakes.
            let d = fill[i] - self.h[i];
            if self.h[i] > SEA && d > 0.02 && d < 7.5 {
                let (x, z) = ((i as i32 % OLD) as f32, (i as i32 / OLD) as f32);
                self.h[i] = fill[i] + 1.4 + 1.3 * fbm2(self.seed as u32 ^ 77, x * 0.16, z * 0.16, 3);
            }
        }
        let (fill, to, order) = self.flood();
        for i in 0..n {
            self.flow[i] = if self.h[i] > SEA { 0.3 + self.rain[i] } else { 0.0 };
        }
        for &i in order.iter().rev() {
            if to[i] != usize::MAX {
                let f = self.flow[i];
                self.flow[to[i]] += f;
            }
        }
        for i in 0..n {
            if self.h[i] > SEA && fill[i] - self.h[i] > 1.6 {
                self.lake[i] = fill[i].floor();
            }
        }
        // rivers cut down in proportion to what they carry
        const T: f32 = 95.0;
        let width = |f: f32| (2.0 + (f - T).max(0.0).sqrt() * 0.21).min(17.0);
        let jit = |i: usize, k: i64| (hash01(self.seed, &[i as i64, k]) - 0.5) * 17.0;
        let centre = |i: usize| -> [f32; 2] {
            [((i as i32 % OLD) as f32 + 0.5) * CELL + jit(i, 1), ((i as i32 / OLD) as f32 + 0.5) * CELL + jit(i, 2)]
        };
        let surf: Vec<f32> = (0..n).map(|i| if self.h[i] <= SEA { SEA } else { (fill[i] - (width(self.flow[i]) * 0.16).min(2.4)).max(SEA) }).collect();
        for &i in &order {
            if to[i] == usize::MAX || self.flow[i] < T || self.h[i] <= SEA {
                continue;
            }
            let j = to[i];
            let r = Reach { a: centre(i), b: centre(j), wa: width(self.flow[i]), wb: width(self.flow[j].max(self.flow[i])), ya: surf[i], yb: surf[j].min(surf[i]), lip: 2.0 };
            self.reaches.push(r);
        }
        for i in 0..n {
            if self.flow[i] >= T && self.h[i] > SEA {
                self.rain[i] = (self.rain[i] + 0.15).min(1.0);
            }
        }
    }

    fn classify(&mut self, s: u32) {
        for z in 0..OLD {
            for x in 0..OLD {
                let i = mi(x, z);
                let (h, t, r) = (self.h[i], self.temp[i], self.rain[i]);
                let (u, v) = (x as f32 / OLD as f32, z as f32 / OLD as f32);
                let k = fbm2(s ^ 21, u * 11.0, v * 11.0, 2) * 0.5 + 0.5;
                let coast = h > SEA && h < SEA + 3.6 && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| self.h[mi(x + a, z + b)] <= SEA);
                self.biome[i] = if h <= SEA {
                    Biome::Ocean
                } else if coast {
                    if t > 0.72 { Biome::PalmCoast } else { Biome::Beach }
                } else if h > 168.0 || (h > 138.0 && t < 0.24) {
                    Biome::Peaks
                } else if h > 124.0 {
                    Biome::Alpine
                } else if t < 0.17 {
                    if r > 0.42 { Biome::SnowTaiga } else { Biome::Tundra }
                } else if t < 0.36 {
                    if r > 0.40 { Biome::Taiga } else { Biome::Meadow }
                } else if r > 0.78 && self.rough[i] < 0.34 && h < SEA + 14.0 {
                    Biome::Marsh
                } else if t > 0.66 && r < 0.34 {
                    if k > 0.56 { Biome::Badlands } else { Biome::Desert }
                } else if r < 0.44 {
                    if t > 0.50 { Biome::Steppe } else if k > 0.62 { Biome::Birchwood } else { Biome::Meadow }
                } else if r < 0.55 {
                    if k > 0.60 { Biome::Lavender } else { Biome::Meadow }
                } else {
                    match (k * 7.0) as i32 {
                        0 | 1 => Biome::Birchwood,
                        2 | 3 => Biome::Oakwood,
                        4 => if t < 0.56 { Biome::MapleWood } else { Biome::CherryGrove },
                        _ => if t < 0.60 { Biome::Darkwood } else { Biome::Oakwood },
                    }
                } as u8;
            }
        }
    }
}

/// The old continent, in the north-western corner of the new sea.
pub fn map(seed: u64) -> Map {
    let o = Old::generate(seed);
    let mut m = Map::empty(seed, &Genesis::before());
    m.old = true;
    for z in 0..MAP {
        for x in 0..MAP {
            // (its edges were sea all round, so what lies past them is more of the same)
            let (i, j) = (m.ix(x, z), mi(x, z));
            let inside = x < OLD && z < OLD;
            m.h[i] = o.h[j];
            m.temp[i] = o.temp[j];
            m.rain[i] = o.rain[j];
            m.biome[i] = if inside { o.biome[j] } else { Biome::Ocean as u8 };
            if inside {
                (m.lake[i], m.flow[i], m.rough[i]) = (o.lake[j], o.flow[j], o.rough[j]);
            }
        }
    }
    m.reaches = o.reaches;
    m.index_reaches();
    m
}

/// Ground as it lay there: `(height, water surface or 0)`.
pub fn ground(m: &Map, x: f32, z: f32) -> (f32, f32) {
    let s = m.seed as u32;
    let base = m.sample(&m.h, x, z);
    let rough = m.linear(&m.rough, x, z);
    let mut h = base;
    // foothills, then knolls; both fade out toward the shore
    let land = smooth(SEA - 1.0, SEA + 9.0, base);
    h += fbm2(s ^ 41, x * 0.0105, z * 0.0105, 3) * (2.5 + 17.0 * rough) * land;
    h += fbm2(s ^ 42, x * 0.041, z * 0.041, 2) * (0.7 + 4.2 * rough) * land;
    if rough > 0.55 {
        // broken crags high up
        h += (ridged2(s ^ 43, x * 0.022, z * 0.022, 3) - 0.45) * 26.0 * (rough - 0.55) * land;
    }
    if base < SEA {
        h = h.min(SEA - 1.0 + (base - SEA + 2.0).max(0.0));
    }
    let (cx, cz) = m.cell(x, z);
    let mut water = 0.0f32;
    // lakes: level surface over a softened bowl
    let lk = m.lake[m.ix(cx, cz)];
    let mut lake = lk;
    for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        lake = lake.max(m.lake[m.ix(cx + a, cz + b)]);
    }
    if lake > 0.0 && h < lake {
        h -= 1.0 + (lake - h).min(6.0) * 0.6;
        water = lake;
    }
    // rivers, with a wandering bank
    let near = &m.near[m.ix(cx, cz)];
    if !near.is_empty() {
        let wx = x + perlin2(s ^ 51, x * 0.034, z * 0.034) * 7.0;
        let wz = z + perlin2(s ^ 52, x * 0.034, z * 0.034) * 7.0;
        for &k in near {
            let r = &m.reaches[k as usize];
            let (ax, az) = (r.b[0] - r.a[0], r.b[1] - r.a[1]);
            let t = (((wx - r.a[0]) * ax + (wz - r.a[1]) * az) / (ax * ax + az * az).max(1.0)).clamp(0.0, 1.0);
            let d = ((wx - r.a[0] - ax * t).powi(2) + (wz - r.a[1] - az * t).powi(2)).sqrt();
            let w = r.wa + (r.wb - r.wa) * t;
            let y = (r.ya + (r.yb - r.ya) * t).floor();
            let bank = 9.0 + w * 1.6;
            if d < w {
                let depth = 1.2 + (w * 0.22).min(3.4);
                let bed = y - depth * (1.0 - (d / w).powi(2)).max(0.12);
                if h > bed || water == 0.0 {
                    h = h.min(bed);
                }
                water = water.max(y);
            } else if d < w + bank {
                let e = smooth(0.0, 1.0, (d - w) / bank);
                let lip = y + 0.8;
                h = if h > lip { lip + (h - lip) * e } else { h + (lip - h) * (1.0 - e) };
            }
        }
    }
    if h < SEA && water < SEA {
        water = SEA;
    }
    (h.clamp(4.0, 236.0), water)
}
