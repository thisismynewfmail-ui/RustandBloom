//! The continental map: 512x512 cells of 32 m, sixteen kilometres on a side.
//!
//! Elevation comes first, then rain, then water is actually run downhill: basins
//! fill into lakes, drainage gathers into rivers, and rivers cut the valleys that
//! people later settle in. Everything finer is derived from this on demand.

use super::block::*;
use crate::noise::*;
use crate::rng::{hash01, splitmix};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

pub const MAP: i32 = 512;
pub const CELL: f32 = 32.0;
pub const SIZE: f32 = MAP as f32 * CELL;
pub const SEA: f32 = 62.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Biome {
    Ocean, Beach, Meadow, Oakwood, Birchwood, Darkwood, CherryGrove, MapleWood, Taiga, SnowTaiga, Tundra,
    Steppe, Desert, Badlands, Marsh, PalmCoast, Alpine, Peaks, Lavender, Blight,
}
impl Biome {
    pub const ALL: [Biome; 20] = [
        Biome::Ocean, Biome::Beach, Biome::Meadow, Biome::Oakwood, Biome::Birchwood, Biome::Darkwood, Biome::CherryGrove,
        Biome::MapleWood, Biome::Taiga, Biome::SnowTaiga, Biome::Tundra, Biome::Steppe, Biome::Desert, Biome::Badlands,
        Biome::Marsh, Biome::PalmCoast, Biome::Alpine, Biome::Peaks, Biome::Lavender, Biome::Blight,
    ];
    pub fn from_u8(v: u8) -> Biome {
        Biome::ALL[(v as usize).min(19)]
    }
    pub fn name(self) -> &'static str {
        [
            "open sea", "shore", "meadow", "oak wood", "birch wood", "dark wood", "cherry grove", "maple wood", "taiga", "snow taiga",
            "tundra", "golden steppe", "desert", "badlands", "marsh", "palm coast", "alpine slope", "high peaks", "lavender fields", "the blight",
        ][self as usize]
    }
    /// surface, subsurface
    pub fn soil(self) -> (Id, Id) {
        match self {
            Biome::Ocean => (GRAVEL, SAND),
            Biome::Beach | Biome::PalmCoast => (SAND, SAND),
            Biome::Desert => (SAND, SANDSTONE),
            Biome::Badlands => (RED_SAND, RED_SANDSTONE),
            Biome::Marsh => (GRASS, MUD),
            Biome::Peaks => (SNOW, STONE),
            Biome::Alpine => (GRASS, STONE),
            Biome::Blight => (BIO_SINEW, BIO_FLESH),
            _ => (GRASS, DIRT),
        }
    }
    /// 0 barren .. 1 dense
    pub fn trees(self) -> f32 {
        match self {
            Biome::Oakwood => 0.62,
            Biome::Birchwood => 0.58,
            Biome::Darkwood => 0.85,
            Biome::CherryGrove => 0.42,
            Biome::MapleWood => 0.60,
            Biome::Taiga => 0.66,
            Biome::SnowTaiga => 0.52,
            Biome::Meadow => 0.05,
            Biome::Lavender => 0.06,
            Biome::Steppe => 0.03,
            Biome::Marsh => 0.18,
            Biome::PalmCoast => 0.14,
            Biome::Alpine => 0.12,
            Biome::Tundra => 0.03,
            Biome::Blight => 0.20,
            _ => 0.0,
        }
    }
    pub fn grass(self) -> f32 {
        match self {
            Biome::Meadow => 0.62,
            Biome::Lavender => 0.66,
            Biome::Steppe => 0.72,
            Biome::Oakwood | Biome::Birchwood | Biome::MapleWood | Biome::CherryGrove => 0.34,
            Biome::Marsh => 0.55,
            Biome::Taiga | Biome::Darkwood => 0.26,
            Biome::Alpine => 0.30,
            Biome::SnowTaiga | Biome::Tundra => 0.08,
            Biome::PalmCoast => 0.05,
            _ => 0.0,
        }
    }
    /// How a farmer sees it.
    pub fn fertile(self) -> f32 {
        match self {
            Biome::Meadow => 1.0,
            Biome::Lavender => 0.95,
            Biome::Steppe => 0.75,
            Biome::Oakwood | Biome::Birchwood | Biome::MapleWood | Biome::CherryGrove => 0.7,
            Biome::Marsh => 0.55,
            Biome::Darkwood | Biome::Taiga => 0.45,
            Biome::Alpine => 0.3,
            Biome::PalmCoast | Biome::Beach => 0.25,
            Biome::Tundra | Biome::SnowTaiga => 0.15,
            Biome::Badlands => 0.1,
            _ => 0.0,
        }
    }
}

/// One reach of river between two cells.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Reach {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub wa: f32,
    pub wb: f32,
    /// water surface
    pub ya: f32,
    pub yb: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Map {
    pub seed: u64,
    pub h: Vec<f32>,
    /// standing water surface, 0 when dry
    pub lake: Vec<f32>,
    pub temp: Vec<f32>,
    pub rain: Vec<f32>,
    pub flow: Vec<f32>,
    pub biome: Vec<u8>,
    pub rough: Vec<f32>,
    pub reaches: Vec<Reach>,
    /// reach indices per cell
    pub near: Vec<Vec<u32>>,
}

#[inline]
pub fn mi(x: i32, z: i32) -> usize {
    (z.clamp(0, MAP - 1) * MAP + x.clamp(0, MAP - 1)) as usize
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

impl Map {
    pub fn generate(seed: u64) -> Map {
        let n = (MAP * MAP) as usize;
        let s = splitmix(seed) as u32;
        let mut m = Map {
            seed, h: vec![0.0; n], lake: vec![0.0; n], temp: vec![0.0; n], rain: vec![0.0; n], flow: vec![0.0; n],
            biome: vec![0; n], rough: vec![0.0; n], reaches: vec![], near: vec![vec![]; n],
        };
        for z in 0..MAP {
            for x in 0..MAP {
                let (u, v) = (x as f32 / MAP as f32, z as f32 / MAP as f32);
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
        for z in 0..MAP {
            // moisture carried on a westerly, dropped as the ground rises
            let mut wet = 1.0f32;
            let mut last = SEA;
            for x in 0..MAP {
                let i = mi(x, z);
                let h = self.h[i];
                let (u, v) = (x as f32 / MAP as f32, z as f32 / MAP as f32);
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
            for z in 0..MAP {
                for x in 0..MAP {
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
        let n = (MAP * MAP) as usize;
        let mut fill = vec![f32::MAX; n];
        let mut to = vec![usize::MAX; n];
        let mut order = Vec::with_capacity(n);
        let mut q = BinaryHeap::new();
        for z in 0..MAP {
            for x in 0..MAP {
                let i = mi(x, z);
                if self.h[i] <= SEA || x == 0 || z == 0 || x == MAP - 1 || z == MAP - 1 {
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
            let (x, z) = (i as i32 % MAP, i as i32 / MAP);
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
                let (a, b) = (x + dx, z + dz);
                if !(0..MAP).contains(&a) || !(0..MAP).contains(&b) {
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
        let n = (MAP * MAP) as usize;
        let (fill, ..) = self.flood();
        for i in 0..n {
            // Shallow basins have long since silted up into plains, gently uneven ones,
            // so water still has to find its way across. Deep ones hold lakes.
            let d = fill[i] - self.h[i];
            if self.h[i] > SEA && d > 0.02 && d < 7.5 {
                let (x, z) = ((i as i32 % MAP) as f32, (i as i32 / MAP) as f32);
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
            [((i as i32 % MAP) as f32 + 0.5) * CELL + jit(i, 1), ((i as i32 / MAP) as f32 + 0.5) * CELL + jit(i, 2)]
        };
        let surf: Vec<f32> = (0..n).map(|i| if self.h[i] <= SEA { SEA } else { (fill[i] - (width(self.flow[i]) * 0.16).min(2.4)).max(SEA) }).collect();
        for &i in &order {
            if to[i] == usize::MAX || self.flow[i] < T || self.h[i] <= SEA {
                continue;
            }
            let j = to[i];
            let r = Reach { a: centre(i), b: centre(j), wa: width(self.flow[i]), wb: width(self.flow[j].max(self.flow[i])), ya: surf[i], yb: surf[j].min(surf[i]) };
            let k = self.reaches.len() as u32;
            self.reaches.push(r);
            let (x0, x1) = (r.a[0].min(r.b[0]) - 46.0, r.a[0].max(r.b[0]) + 46.0);
            let (z0, z1) = (r.a[1].min(r.b[1]) - 46.0, r.a[1].max(r.b[1]) + 46.0);
            for cz in (z0 / CELL).floor() as i32..=(z1 / CELL).floor() as i32 {
                for cx in (x0 / CELL).floor() as i32..=(x1 / CELL).floor() as i32 {
                    if (0..MAP).contains(&cx) && (0..MAP).contains(&cz) {
                        self.near[mi(cx, cz)].push(k);
                    }
                }
            }
        }
        for i in 0..n {
            if self.flow[i] >= T && self.h[i] > SEA {
                self.rain[i] = (self.rain[i] + 0.15).min(1.0);
            }
        }
    }

    fn classify(&mut self, s: u32) {
        for z in 0..MAP {
            for x in 0..MAP {
                let i = mi(x, z);
                let (h, t, r) = (self.h[i], self.temp[i], self.rain[i]);
                let (u, v) = (x as f32 / MAP as f32, z as f32 / MAP as f32);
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

    pub fn cell(&self, x: f32, z: f32) -> (i32, i32) {
        (((x / CELL) as i32).clamp(0, MAP - 1), ((z / CELL) as i32).clamp(0, MAP - 1))
    }
    pub fn biome_at(&self, x: f32, z: f32) -> Biome {
        // feathered edges: borders wander by a few metres instead of running straight
        let s = self.seed as u32;
        let j = 15.0;
        let (dx, dz) = (perlin2(s ^ 31, x * 0.031, z * 0.031) * j, perlin2(s ^ 32, x * 0.031, z * 0.031) * j);
        let (cx, cz) = self.cell(x + dx, z + dz);
        Biome::from_u8(self.biome[mi(cx, cz)])
    }

    /// Catmull-Rom over cell centres.
    pub fn sample(&self, f: &[f32], x: f32, z: f32) -> f32 {
        let (u, v) = (x / CELL - 0.5, z / CELL - 0.5);
        let (ix, iz) = (u.floor() as i32, v.floor() as i32);
        let (fx, fz) = (u - ix as f32, v - iz as f32);
        let w = |t: f32| {
            let (t2, t3) = (t * t, t * t * t);
            [-0.5 * t3 + t2 - 0.5 * t, 1.5 * t3 - 2.5 * t2 + 1.0, -1.5 * t3 + 2.0 * t2 + 0.5 * t, 0.5 * t3 - 0.5 * t2]
        };
        let (wx, wz) = (w(fx), w(fz));
        let mut s = 0.0;
        for (b, wb) in wz.iter().enumerate() {
            for (a, wa) in wx.iter().enumerate() {
                s += f[mi(ix + a as i32 - 1, iz + b as i32 - 1)] * wa * wb;
            }
        }
        s
    }
    pub fn linear(&self, f: &[f32], x: f32, z: f32) -> f32 {
        let (u, v) = (x / CELL - 0.5, z / CELL - 0.5);
        let (ix, iz) = (u.floor() as i32, v.floor() as i32);
        let (fx, fz) = (u - ix as f32, v - iz as f32);
        let g = |a: i32, b: i32| f[mi(ix + a, iz + b)];
        (g(0, 0) * (1.0 - fx) + g(1, 0) * fx) * (1.0 - fz) + (g(0, 1) * (1.0 - fx) + g(1, 1) * fx) * fz
    }

    /// Ground before anyone built on it: `(height, water surface or 0)`.
    pub fn ground(&self, x: f32, z: f32) -> (f32, f32) {
        let s = self.seed as u32;
        let base = self.sample(&self.h, x, z);
        let rough = self.linear(&self.rough, x, z);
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
        let (cx, cz) = self.cell(x, z);
        let mut water = 0.0f32;
        // lakes: level surface over a softened bowl
        let lk = self.lake[mi(cx, cz)];
        let mut lake = lk;
        for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            lake = lake.max(self.lake[mi(cx + a, cz + b)]);
        }
        if lake > 0.0 && h < lake {
            h -= 1.0 + (lake - h).min(6.0) * 0.6;
            water = lake;
        }
        // rivers, with a wandering bank
        let near = &self.near[mi(cx, cz)];
        if !near.is_empty() {
            let wx = x + perlin2(s ^ 51, x * 0.034, z * 0.034) * 7.0;
            let wz = z + perlin2(s ^ 52, x * 0.034, z * 0.034) * 7.0;
            for &k in near {
                let r = &self.reaches[k as usize];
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

    /// Small top-down picture for the world screen: RGB, `n` cells square.
    pub fn picture(&self, n: i32) -> Vec<u8> {
        let mut out = Vec::with_capacity((n * n * 3) as usize);
        let k = MAP as f32 / n as f32;
        for z in 0..n {
            for x in 0..n {
                let (cx, cz) = ((x as f32 * k) as i32, (z as f32 * k) as i32);
                let i = mi(cx, cz);
                let h = self.h[i];
                let c = if h <= SEA {
                    crate::color::Rgb::hex(0x16324A).lerp(crate::color::Rgb::hex(0x3E7AA0), ((h - 20.0) / 42.0).clamp(0.0, 1.0))
                } else if self.lake[i] > 0.0 || self.flow[i] > 150.0 {
                    crate::color::Rgb::hex(0x4A86AE)
                } else {
                    let b = Biome::from_u8(self.biome[i]);
                    let base = crate::color::Rgb::hex(match b {
                        Biome::Beach | Biome::PalmCoast => 0xE0D09A,
                        Biome::Meadow => 0x8FB45A,
                        Biome::Lavender => 0x9C92B4,
                        Biome::Steppe => 0xC2AE58,
                        Biome::Desert => 0xDCC284,
                        Biome::Badlands => 0xB86A40,
                        Biome::Oakwood => 0x5E8A3C,
                        Biome::Birchwood => 0x7BA34E,
                        Biome::Darkwood => 0x3C5E34,
                        Biome::CherryGrove => 0xE0A0B8,
                        Biome::MapleWood => 0xC47A38,
                        Biome::Taiga => 0x4A6E50,
                        Biome::SnowTaiga => 0xA8BEB8,
                        Biome::Tundra => 0xD8DEDC,
                        Biome::Marsh => 0x5C7048,
                        Biome::Alpine => 0x8C9080,
                        Biome::Peaks => 0xF2F6FA,
                        Biome::Blight => 0x6E2E34,
                        Biome::Ocean => 0x2A5A80,
                    });
                    let lit = 1.0 + (self.h[mi(cx, cz)] - self.h[mi(cx + 1, cz + 1)]).clamp(-14.0, 14.0) * 0.022;
                    base.scale(lit)
                };
                out.extend_from_slice(&[c.0, c.1, c.2]);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_believable_continent() {
        let t = std::time::Instant::now();
        let m = Map::generate(42);
        eprintln!("map: {:.0} ms, {} reaches", t.elapsed().as_secs_f32() * 1000.0, m.reaches.len());
        let land = m.h.iter().filter(|h| **h > SEA).count() as f32 / m.h.len() as f32;
        assert!((0.25..0.8).contains(&land), "land {land}");
        assert!(m.reaches.len() > 400);
        for r in &m.reaches {
            assert!(r.yb <= r.ya + 1e-3, "water runs uphill");
        }
        let mut kinds = std::collections::HashSet::new();
        m.biome.iter().for_each(|b| {
            kinds.insert(*b);
        });
        assert!(kinds.len() >= 13, "{}", kinds.len());
        // the edges are sea, so nobody walks off the world
        for i in 0..MAP {
            assert!(m.h[mi(i, 0)] <= SEA && m.h[mi(0, i)] <= SEA && m.h[mi(MAP - 1, i)] <= SEA);
        }
    }
}
