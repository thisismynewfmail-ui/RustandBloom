//! The map of a world: cells of 32 m, and as many of them to a side as somebody has asked for (`Genesis::size`), from four
//! kilometres to forty-eight.
//!
//! Plates of land lean on one another and mountains rise along some of their seams. Then water runs
//! downhill for a very long time: every cell is worn down by what drains through it, which is what
//! gives mountains their branching valleys and rivers somewhere to go. Basins fill into lakes, big
//! rivers cut the valleys that people later settle in, steep ones go over a lip. Climate comes from
//! wind, sea and height, and what grows from the climate. Everything finer is derived from this on
//! demand, in `ground`.
//!
//! Worlds begun on the first, smaller continent stay on it: `old.rs`.

use super::block::*;
use super::genesis::{Genesis, Shape};
use super::wonders::{self, Sites, Wonder};
use crate::noise::*;
use crate::rng::{hash, hash01, splitmix, Rng};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// How many cells there were to a side of every world before one could choose (`Genesis::size`).
pub const USUAL: i32 = 1024;
pub const CELL: f32 = 32.0;
pub const SEA: f32 = 62.0;
/// No ground stands higher.
pub const TOP: f32 = 326.0;
/// Nothing with a trunk grows higher.
pub const TREELINE: i32 = 214;

macro_rules! biomes {
    ($($id:ident $name:literal ($soil:ident $sub:ident) $trees:literal $grass:literal $fertile:literal;)*) => {
        /// Saved nowhere, but told apart by number in pictures and tables: new ones at the end.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[repr(u8)]
        pub enum Biome { $($id),* }
        const NAMES: &[&str] = &[$($name),*];
        const SOILS: &[(Id, Id)] = &[$(($soil, $sub)),*];
        const TREES: &[f32] = &[$($trees),*];
        const GRASSES: &[f32] = &[$($grass),*];
        const FERTILE: &[f32] = &[$($fertile),*];
        impl Biome {
            pub const COUNT: usize = NAMES.len();
            pub const ALL: [Biome; Biome::COUNT] = [$(Biome::$id),*];
        }
    };
}
// name, ground and what lies under it, how thick the trees stand (0 barren .. 1 dense), how much
// grass and flowers, and how a farmer sees it
biomes! {
    Ocean "open sea" (GRAVEL SAND) 0.0 0.0 0.0;
    Beach "shore" (SAND SAND) 0.0 0.0 0.25;
    Meadow "meadow" (GRASS DIRT) 0.05 0.62 1.0;
    Oakwood "oak wood" (GRASS DIRT) 0.62 0.34 0.7;
    Birchwood "birch wood" (GRASS DIRT) 0.58 0.34 0.7;
    Darkwood "dark wood" (GRASS DIRT) 0.85 0.26 0.45;
    CherryGrove "cherry grove" (GRASS DIRT) 0.42 0.34 0.7;
    MapleWood "maple wood" (GRASS DIRT) 0.60 0.34 0.7;
    Taiga "taiga" (GRASS DIRT) 0.66 0.26 0.45;
    SnowTaiga "snow taiga" (GRASS DIRT) 0.52 0.08 0.15;
    Tundra "tundra" (GRASS DIRT) 0.03 0.08 0.15;
    Steppe "golden steppe" (GRASS DIRT) 0.03 0.72 0.75;
    Desert "desert" (SAND SANDSTONE) 0.012 0.0 0.0;
    Badlands "badlands" (RED_SAND RED_SANDSTONE) 0.010 0.0 0.1;
    Marsh "marsh" (GRASS MUD) 0.18 0.55 0.55;
    PalmCoast "palm coast" (SAND SAND) 0.14 0.05 0.25;
    Alpine "alpine slope" (GRASS STONE) 0.12 0.30 0.3;
    Peaks "high peaks" (SNOW STONE) 0.0 0.0 0.0;
    Lavender "lavender fields" (GRASS DIRT) 0.06 0.66 0.95;
    Blight "the blight" (BIO_SINEW BIO_FLESH) 0.20 0.0 0.0;
    Redwood "redwood forest" (NEEDLES DIRT) 0.50 0.22 0.5;
    Jungle "jungle" (GRASS DIRT) 0.92 0.60 0.6;
    Mangrove "mangrove" (MUD MUD) 0.50 0.10 0.2;
    Bamboo "bamboo forest" (PODZOL DIRT) 0.95 0.20 0.5;
    Savanna "savanna" (GRASS DIRT) 0.09 0.70 0.6;
    Jacaranda "jacaranda grove" (GRASS DIRT) 0.36 0.45 0.8;
    GoldenWood "golden wood" (GRASS DIRT) 0.56 0.30 0.7;
    SaltFlat "salt flat" (SALT_CRUST SANDSTONE) 0.0 0.0 0.0;
    Volcanic "cinder slopes" (ASH CINDER) 0.05 0.0 0.05;
    Glacier "ice field" (SNOW GLACIER) 0.0 0.0 0.0;
    Heath "heath" (GRASS PEAT) 0.02 0.74 0.35;
    FlowerSea "sea of flowers" (GRASS DIRT) 0.03 0.95 0.9;
    BoneWaste "bone waste" (CRACKED_EARTH COARSE_DIRT) 0.03 0.05 0.0;
    Rustfields "the rustfields" (COARSE_DIRT GRAVEL) 0.05 0.12 0.05;
    Pinewood "pine wood" (NEEDLES DIRT) 0.46 0.22 0.45;
    OliveHills "olive hills" (GRASS DIRT) 0.20 0.42 0.8;
}
impl Biome {
    pub fn from_u8(v: u8) -> Biome {
        Biome::ALL[(v as usize).min(Biome::COUNT - 1)]
    }
    pub fn name(self) -> &'static str {
        NAMES[self as usize]
    }
    /// surface, subsurface
    pub fn soil(self) -> (Id, Id) {
        SOILS[self as usize]
    }
    /// 0 barren .. 1 dense
    pub fn trees(self) -> f32 {
        TREES[self as usize]
    }
    pub fn grass(self) -> f32 {
        GRASSES[self as usize]
    }
    /// How a farmer sees it.
    pub fn fertile(self) -> f32 {
        FERTILE[self as usize]
    }
    /// Lies under snow the year round, or nearly.
    pub fn snowy(self) -> bool {
        matches!(self, Biome::SnowTaiga | Biome::Tundra | Biome::Peaks | Biome::Glacier)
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
    /// how far along it goes over a lip, 0..1; more than 1 if it only slopes
    pub lip: f32,
}

/// A mountain with a fire in it.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Vent {
    pub x: f32,
    pub z: f32,
    /// of the crater
    pub r: f32,
    pub rim: f32,
    /// the level the fire stands at
    pub fire: f32,
    /// how far its slopes reach
    pub foot: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Map {
    pub seed: u64,
    /// how many cells there are to a side
    pub side: i32,
    /// what was settled before it was made
    pub set: Genesis,
    /// begun before the world was made larger
    pub old: bool,
    pub h: Vec<f32>,
    /// standing water surface, 0 when dry
    pub lake: Vec<f32>,
    pub temp: Vec<f32>,
    pub rain: Vec<f32>,
    pub flow: Vec<f32>,
    pub biome: Vec<u8>,
    pub rough: Vec<f32>,
    /// how far the land is cut into benches, 0..1
    pub mesa: Vec<f32>,
    /// how far the sand is heaped into dunes, 0..1
    pub dune: Vec<f32>,
    /// how sheerly the land ends at the sea, 0..1
    pub cliff: Vec<f32>,
    /// how far the ground is a bog full of pools, 0..1
    pub bog: Vec<f32>,
    pub reaches: Vec<Reach>,
    /// reach indices per cell
    pub near: Vec<Vec<u32>>,
    pub vents: Vec<Vent>,
    /// where the Blight has got to: middle and reach, in cells, the greatest first
    pub sores: Vec<(i32, i32, i32)>,
    pub wonders: Vec<Wonder>,
    pub sites: Sites,
}

/// The place of a cell in the lists of a map so many cells wide; whatever is beyond its edge counts as the edge.
#[inline]
pub fn index(side: i32, x: i32, z: i32) -> usize {
    (z.clamp(0, side - 1) * side + x.clamp(0, side - 1)) as usize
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
/// Ground cut into steps `step` high: level for most of each, then up in one go.
fn benches(h: f32, step: f32, tread: f32) -> f32 {
    let k = (h / step).floor();
    (k + smooth(tread, (tread + 0.24).min(1.0), h / step - k)) * step
}

/// Fill in rows of a square of numbers, several at a time.
fn rows(n: usize, f: impl Fn(usize, usize) -> f32 + Sync) -> Vec<f32> {
    let mut v = vec![0.0f32; n * n];
    let threads = std::thread::available_parallelism().map_or(4, |t| t.get()).clamp(1, 12);
    let share = n.div_ceil(threads);
    std::thread::scope(|s| {
        for (k, part) in v.chunks_mut(share * n).enumerate() {
            let f = &f;
            s.spawn(move || {
                for (i, o) in part.iter_mut().enumerate() {
                    *o = f(i % n, k * share + i / n);
                }
            });
        }
    });
    v
}

/// Which two plates meet nearest here, and how far off the seam is.
fn plates(s: u32, x: f32, z: f32) -> (f32, u32, u32) {
    let (xi, zi) = (x.floor() as i32, z.floor() as i32);
    let (mut a, mut b) = ((9.0f32, 0u32), (9.0f32, 0u32));
    for dz in -1..=1 {
        for dx in -1..=1 {
            let h = hash(s as u64, &[(xi + dx) as i64, (zi + dz) as i64]) as u32;
            let (px, pz) = ((xi + dx) as f32 + (h & 0xFFFF) as f32 / 65536.0, (zi + dz) as f32 + (h >> 16) as f32 / 65536.0);
            let d = (px - x).hypot(pz - z);
            if d < a.0 {
                b = a;
                a = (d, h);
            } else if d < b.0 {
                b = (d, h);
            }
        }
    }
    (b.0 - a.0, a.1.min(b.1), a.1.max(b.1))
}

/// Priority-flood over a square of heights: `(filled height, downhill neighbour, cells lowest
/// first)`. Whatever is at or below `sea`, and the rim, is where everything ends up.
fn flood(h: &[f32], n: i32, sea: f32, tilt: f32) -> (Vec<f32>, Vec<u32>, Vec<u32>) {
    let len = (n * n) as usize;
    let mut fill = vec![f32::MAX; len];
    let mut to = vec![u32::MAX; len];
    let mut order = Vec::with_capacity(len);
    let mut q = BinaryHeap::with_capacity(len / 4);
    for i in 0..len {
        let (x, z) = (i as i32 % n, i as i32 / n);
        if h[i] <= sea || x == 0 || z == 0 || x == n - 1 || z == n - 1 {
            fill[i] = h[i];
            q.push(Cel(h[i], i));
        }
    }
    while let Some(Cel(e, i)) = q.pop() {
        if e > fill[i] {
            continue;
        }
        order.push(i as u32);
        let (x, z) = (i as i32 % n, i as i32 / n);
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
            let (a, b) = (x + dx, z + dz);
            if !(0..n).contains(&a) || !(0..n).contains(&b) {
                continue;
            }
            let j = (b * n + a) as usize;
            if fill[j] == f32::MAX {
                // the tiny slope keeps water moving across flats
                fill[j] = h[j].max(e + tilt);
                to[j] = i as u32;
                q.push(Cel(fill[j], j));
            }
        }
    }
    (fill, to, order)
}

/// Whether there is land at a place, by the lie of the whole: nought and less is sea, one the middle of it. `(dx, dz)` go
/// from -1 to 1 across the world.
struct Lie {
    shape: Shape,
    /// round patches: middle, and how far they reach
    lobes: Vec<(f32, f32, f32)>,
    /// which way it is turned
    turn: (f32, f32),
}
impl Lie {
    fn new(set: &Genesis, seed: u64) -> Lie {
        let turn = (hash01(seed, &[1]) * 6.283).sin_cos();
        let lobes = match set.shape {
            // (a few dozen of them in a sea of the usual size, each a day's walk across at the most)
            Shape::Isles => (0..(14.0 + 62.0 * set.area().sqrt()) as i64)
                .map(|i| {
                    let r = |k: i64| hash01(seed, &[92, i, k]);
                    let (a, d) = (r(0) * std::f32::consts::TAU, r(1).sqrt() * 0.80);
                    (a.cos() * d, a.sin() * d, (0.055 + 0.16 * r(2) * r(3)) * (1.0 / set.breadth().max(0.35)).sqrt())
                })
                .collect(),
            _ => (0..5)
                .map(|i| {
                    let r = |k: i64| hash01(seed, &[91, i, k]);
                    let a = r(0) * 1.1 + i as f32 / 5.0 * std::f32::consts::TAU + hash01(seed, &[1]) * 6.283;
                    let d = 0.20 + 0.38 * r(1);
                    (a.cos() * d, a.sin() * d, 0.40 + 0.26 * r(2))
                })
                .collect(),
        };
        Lie { shape: set.shape, lobes, turn: (turn.1, turn.0) }
    }
    fn at(&self, dx: f32, dz: f32) -> f32 {
        let round = || self.lobes.iter().map(|l| 1.0 - (dx - l.0).hypot(dz - l.1) / l.2).fold(-1.0f32, f32::max);
        // along the way it is turned, and across
        let (t, q) = (dx * self.turn.0 + dz * self.turn.1, dz * self.turn.0 - dx * self.turn.1);
        match self.shape {
            Shape::Continent | Shape::Isles | Shape::Shards => round(),
            Shape::Great => 0.92 - (dx.abs().max(dz.abs()) - 0.86).max(0.0) * 4.0,
            Shape::Twins => 0.78 - (t.abs() - 0.50).abs() * 1.7 - (q.abs() - 0.55).max(0.0) * 1.6,
            Shape::Ring => 0.86 - (dx.hypot(dz) - 0.60).abs() * 2.7,
            Shape::Horn => {
                // three quarters of a ring, thick at the one end and a point at the other
                let (x, z) = (t + 0.10, q);
                let a = (z.atan2(x) / std::f32::consts::TAU + 0.5).clamp(0.0, 1.0);
                let thick = 0.14 + 0.24 * smooth(0.10, 0.85, a);
                0.95 - ((x.hypot(z) - 0.56).abs() / thick) * 0.62 - smooth(0.12, 0.0, a) * 1.4
            }
        }
    }
}

/// Nine peoples have to stand somewhere. Where a world that was meant to be small has come out all sea, the sea goes down.
fn enough(mut cont: Vec<f32>, set: &Genesis) -> Vec<f32> {
    let share = match set.shape { Shape::Isles => 0.24, Shape::Twins | Shape::Ring | Shape::Horn => 0.36, _ => 0.46 } * set.land.min(1.3);
    let mut v = cont.clone();
    let k = ((1.0 - share) * v.len() as f32) as usize;
    let (_, level, _) = v.select_nth_unstable_by(k.min(cont.len() - 1), f32::total_cmp);
    let up = -level.min(0.0);
    if up > 0.0 {
        cont.iter_mut().for_each(|c| *c += up);
    }
    cont
}

/// Land that has been rained on: heights on a square half as fine as the map, `w` cells to a side.
fn weathered(set: &Genesis, seed: u64, s: u32, w: i32) -> Vec<f32> {
    let n = w as usize;
    // what is so many metres wide is that wide in a world of any size: `q` times as much of it goes into this one as into
    // the one there always was. `fit` is how much of the map is the world that was asked for; round it there is only sea
    let q = (w * 2) as f32 * CELL / 32_768.0;
    let fit = (set.size as f32 / ((w * 2) as f32 * CELL)).min(1.0);
    let lie = Lie::new(set, seed);
    let rim = if set.shape == Shape::Great { (0.90, 0.985) } else { (0.80, 0.97) };
    // (the land of a small world reaches its rim nearly everywhere: there the rim has bays and heads of its own, or one would see a ruler)
    let small = (1.0 - q).clamp(0.0, 1.0);
    let (bays, often) = (0.12 + 0.16 * small, 9.0 * q.max(0.62));
    // how much a place is land: above nought it is
    let cont = rows(n, |x, z| {
        let (u, v) = (x as f32 / n as f32, z as f32 / n as f32);
        // warped coordinates keep coastlines from looking like noise
        let wx = u * 6.2 * q + 0.62 * fbm2(s ^ 1, u * 5.0 * q, v * 5.0 * q, 4);
        let wz = v * 6.2 * q + 0.62 * fbm2(s ^ 2, u * 5.0 * q, v * 5.0 * q, 4);
        let (dx, dz) = ((u * 2.0 - 1.0) / fit, (v * 2.0 - 1.0) / fit);
        let lobe = lie.at(dx, dz);
        let edge = dx.abs().max(dz.abs()) + small * (dx.abs().min(dz.abs()) - 0.55).max(0.0) * 0.6;
        // islands, in strings, where nothing else is
        let isle = smooth(0.66, 0.86, ridged2(s ^ 7, wx * 0.8 + 40.0, wz * 0.8, 3)) * smooth(-0.02, -0.30, lobe) * 0.42;
        let mut c = -0.10 + 0.62 * lobe.max(-0.45) + 0.80 * set.coast * fbm2(s ^ 3, wx, wz, 6) + isle * set.isles - smooth(rim.0, rim.1, edge + bays * fbm2(s ^ 8, u * often, v * often, 3)) * 1.7;
        if set.shape == Shape::Shards {
            // the sea has got in along every crack
            c -= 0.62 * smooth(0.70, 0.94, ridged2(s ^ 9, wx * 1.9, wz * 1.9, 3)) * smooth(0.75, 0.10, c);
        }
        c + (set.land - 1.0) * 0.55
    });
    let cont = if small > 0.0 { enough(cont, set) } else { cont };
    // (and its plates are smaller, or the one range that is there would be all of it)
    let p = if q < 1.0 { q.sqrt() } else { q };
    // how fast the ground rises under it
    let lift = rows(n, |x, z| {
        let c = cont[z * n + x];
        if c <= 0.0 {
            return 0.0;
        }
        let (u, v) = (x as f32 / n as f32, z as f32 / n as f32);
        let px = u * 5.0 * p + 0.34 * fbm2(s ^ 21, u * 7.0 * p, v * 7.0 * p, 4);
        let pz = v * 5.0 * p + 0.34 * fbm2(s ^ 22, u * 7.0 * p, v * 7.0 * p, 4);
        let (d, a, b) = plates(s ^ 23, px, pz);
        let push = ((hash01(seed, &[a as i64, b as i64]) - 0.30) / 0.70).max(0.0);
        let belt = (1.0 - smooth(0.0, 0.46, d)).powf(1.25) * push.powf(0.6) * (0.70 + 0.75 * fbm2(s ^ 24, u * 14.0 * q, v * 14.0 * q, 3));
        let hills = smooth(-0.05, 0.42, fbm2(s ^ 6, u * 11.0 * q, v * 11.0 * q, 4));
        let high = smooth(0.12, 0.34, fbm2(s ^ 25, u * 4.0 * q, v * 4.0 * q, 3)) * 0.05;
        // (the coast itself hardly rises, except where a range runs out to sea)
        (0.028 + 0.120 * set.hills * hills + high * set.hills) * smooth(0.0, 0.16, c) + 1.12 * set.peaks * belt.max(0.0) * smooth(0.0, 0.10, c)
    });
    let mut h: Vec<f32> = (0..n * n)
        .map(|i| {
            let c = cont[i];
            if c <= 0.0 { SEA - 2.0 + (c * 74.0).max(-48.0) } else { SEA + 1.8 + 10.0 * smooth(0.0, 0.24, c) + 3.0 * hash01(seed, &[i as i64]) }
        })
        .collect();
    // a very long time, in fourteen strides (or as many as were asked for). Each cell is raised, and worn towards the one it
    // drains into by as much water as passes through it (solved from the sea upward, so any stride is safe)
    let strides = ((14.0 * set.worn).round() as i32).clamp(3, 35);
    let (rise, wear) = (14.0 / strides as f32, 0.34 * (1.0 + 0.45 * (set.worn - 1.0)));
    let mut area = vec![0.0f32; n * n];
    for _ in 0..strides {
        let (_, to, order) = flood(&h, w, SEA, 0.004);
        area.fill(1.0);
        for &i in order.iter().rev() {
            if to[i as usize] != u32::MAX {
                area[to[i as usize] as usize] += area[i as usize];
            }
        }
        for &i in &order {
            let i = i as usize;
            if to[i] == u32::MAX || h[i] <= SEA {
                continue;
            }
            let f = wear * area[i].sqrt();
            h[i] = (h[i] + 1.5 * 17.5 * lift[i] * rise + f * h[to[i] as usize]) / (1.0 + f);
        }
        // and soil creeps
        let was = h.clone();
        for z in 1..n - 1 {
            for x in 1..n - 1 {
                let i = z * n + x;
                if was[i] > SEA + 1.0 {
                    let around = (was[i - 1] + was[i + 1] + was[i - n] + was[i + n]) * 0.25;
                    h[i] = (was[i] + (around - was[i]) * 0.10).max(SEA + 1.0);
                }
            }
        }
    }
    h
}

/// How far a river has wandered from its course here.
fn bank(s: u32, x: f32, z: f32) -> (f32, f32) {
    (x + perlin2(s ^ 51, x * 0.034, z * 0.034) * 7.0 + perlin2(s ^ 53, x * 0.012, z * 0.012) * 9.0, z + perlin2(s ^ 52, x * 0.034, z * 0.034) * 7.0 + perlin2(s ^ 54, x * 0.012, z * 0.012) * 9.0)
}

impl Map {
    pub(super) fn empty(seed: u64, set: &Genesis) -> Map {
        let side = set.side();
        let n = (side * side) as usize;
        Map {
            seed, side, set: set.clone(), old: false, h: vec![0.0; n], lake: vec![0.0; n], temp: vec![0.0; n], rain: vec![0.0; n], flow: vec![0.0; n], biome: vec![0; n], rough: vec![0.0; n],
            mesa: vec![0.0; n], dune: vec![0.0; n], cliff: vec![0.0; n], bog: vec![0.0; n], reaches: vec![], near: vec![vec![]; n], vents: vec![], sores: vec![], wonders: vec![], sites: Default::default(),
        }
    }
    /// The ground a saved world stands on: `version` and `set` are what its card says.
    pub fn of(seed: u64, version: u32, set: Option<&Genesis>) -> Map {
        match (version, set) {
            (0 | 1, _) => super::old::map(seed),
            (_, None) => Map::made(seed, &Genesis::before()),
            (_, Some(g)) => Map::made(seed, g),
        }
    }
    /// A world as it is made when nobody has said anything.
    pub fn generate(seed: u64) -> Map {
        Map::made(seed, &Genesis::default())
    }

    /// A world for the tests: as they are made now, only smaller, for most of them need but a few towns and one takes its time over a city. `BLOOM_WORLD=before` has
    /// them try it on a world from before, and `BLOOM_WORLD="size=32000 shape=isles"` on any other.
    #[cfg(test)]
    pub fn to_try(seed: u64) -> Map {
        let words = std::env::var("BLOOM_WORLD").unwrap_or("size=14120 crowd=0.5".into());
        if words == "before" { return Map::of(seed, 2, None) }
        Map::made(seed, &Genesis::said(words.split_whitespace()))
    }

    pub fn made(seed: u64, set: &Genesis) -> Map {
        let set = &set.clone().sane();
        let s = splitmix(seed) as u32;
        let mut m = Map::empty(seed, set);
        let side = m.side;
        let mi = move |x: i32, z: i32| index(side, x, z);
        let w = side / 2;
        let coarse = weathered(set, seed, s, w);
        let at = |x: i32, z: i32| coarse[(z.clamp(0, w - 1) * w + x.clamp(0, w - 1)) as usize];
        let k = side / w;
        let n = side as usize;
        let up = rows(n, |x, z| {
            let (u, v) = ((x as f32 + 0.5) / k as f32 - 0.5, (z as f32 + 0.5) / k as f32 - 0.5);
            let (ix, iz) = (u.floor() as i32, v.floor() as i32);
            let (fx, fz) = (u - ix as f32, v - iz as f32);
            let h = (at(ix, iz) * (1.0 - fx) + at(ix + 1, iz) * fx) * (1.0 - fz) + (at(ix, iz + 1) * (1.0 - fx) + at(ix + 1, iz + 1) * fx) * fz;
            let relief = (at(ix - 1, iz) - at(ix + 2, iz + 1)).abs().max((at(ix, iz - 1) - at(ix + 1, iz + 2)).abs());
            // spurs and gullies too small for the first pass
            let (a, b) = (x as f32, z as f32);
            if h <= SEA { h + fbm2(s ^ 26, a * 0.05, b * 0.05, 3) * 5.0 * smooth(SEA, SEA - 10.0, h) } else { h + ((ridged2(s ^ 5, a * 0.085, b * 0.085, 3) - 0.42) * 0.42 * relief).min(26.0) + fbm2(s ^ 27, a * 0.11, b * 0.11, 2) * 1.6 }
        });
        m.h = up;
        m.fires(s);
        m.hollows(s);
        for h in &mut m.h {
            // the highest ground crowds up under the sky without ever being cut off flat
            let over = (*h - 190.0).max(0.0);
            *h = (*h - over + 118.0 * (1.0 - (-over / 118.0).exp())).max(12.0);
        }
        // the edge of the map is sea, whatever else happens
        for i in 0..side {
            for (x, z) in [(i, 0), (0, i), (i, side - 1), (side - 1, i)] {
                m.h[mi(x, z)] = m.h[mi(x, z)].min(SEA - 20.0);
            }
        }
        m.steepness();
        m.climate(s);
        m.drain();
        m.steepness();
        m.classify(s);
        m.wonders = wonders::scatter(&m);
        m.sites = wonders::index(&m.wonders);
        m
    }

    /// How uneven the land is round each cell, 0 a table .. 1 the high mountains.
    fn steepness(&mut self) {
        let side = self.side;
        let mi = move |x: i32, z: i32| index(side, x, z);
        let h = &self.h;
        self.rough = rows(side as usize, |x, z| {
            let (x, z) = (x as i32, z as i32);
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for (a, b) in [(0, 0), (2, 0), (-2, 0), (0, 2), (0, -2), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
                let v = h[mi(x + a, z + b)].max(SEA - 2.0);
                (lo, hi) = (lo.min(v), hi.max(v));
            }
            ((hi - lo - 1.5) / 58.0).clamp(0.0, 1.0).powf(0.72)
        });
    }

    /// Two or three mountains that are still being made.
    fn fires(&mut self, s: u32) {
        let side = self.side;
        let mi = move |x: i32, z: i32| index(side, x, z);
        let mut r = Rng::new(hash(self.seed, &[0xF1]));
        let want = (r.int(2, 4) as f32 * self.set.fires * self.set.area().max(0.34)).round() as usize;
        // (on a small piece of land one of them has to be a small one)
        let small = self.set.breadth().min(1.0).powf(0.6);
        let edge = self.part(70, 24);
        for _ in 0..4000 {
            if self.vents.len() >= want {
                break;
            }
            let (x, z) = (r.int(edge, side - edge - 1), r.int(edge, side - edge - 1));
            let h = self.h[mi(x, z)];
            let apart = self.vents.iter().all(|v| (v.x / CELL - x as f32).hypot(v.z / CELL - z as f32) > 190.0 * small / self.set.fires.max(1.0).sqrt());
            if !(SEA + 4.0..150.0).contains(&h) || !apart {
                continue;
            }
            let (foot, tall) = (r.range(24.0, 36.0) * small, r.range(120.0, 175.0) * small.max(0.55));
            let rim = (h + tall).min(TOP - 40.0);
            for b in -40..=40 {
                for a in -40..=40 {
                    let d = (a as f32).hypot(b as f32) * (1.0 + 0.16 * perlin2(s ^ 28, (x + a) as f32 * 0.12, (z + b) as f32 * 0.12));
                    let i = mi(x + a, z + b);
                    if d < foot {
                        let t = 1.0 - d / foot;
                        self.h[i] = self.h[i].max(SEA + 1.0) * (1.0 - t.powf(0.8)) + rim * t.powf(1.75).max(t * 0.12) * t.powf(0.2) + (h * t.powf(0.8) * (1.0 - t));
                    }
                }
            }
            self.vents.push(Vent { x: (x as f32 + 0.5) * CELL, z: (z as f32 + 0.5) * CELL, r: r.range(46.0, 74.0), rim, fire: rim - r.range(26.0, 38.0), foot: foot * CELL });
        }
    }

    /// Basins scooped by ice and by sinking ground, for lakes.
    fn hollows(&mut self, s: u32) {
        let side = self.side;
        let mi = move |x: i32, z: i32| index(side, x, z);
        if self.set.lakes <= 0.0 {
            return;
        }
        let lip = 0.54 - 0.13 * (self.set.lakes - 1.0);
        for z in 4..side - 4 {
            for x in 4..side - 4 {
                let i = mi(x, z);
                let h = self.h[i];
                if h < SEA + 5.0 || h > 210.0 {
                    continue;
                }
                let b = perlin2(s ^ 9, x as f32 * 0.052, z as f32 * 0.052) + 0.35 * perlin2(s ^ 10, x as f32 * 0.13, z as f32 * 0.13);
                if b > lip {
                    self.h[i] = (h - (b - lip) * 92.0).max(SEA + 2.0);
                }
            }
        }
    }

    fn climate(&mut self, s: u32) {
        let (q, set) = (self.side as f32 * CELL / 32_768.0, self.set.clone());
        let side = self.side;
        let mi = move |x: i32, z: i32| index(side, x, z);
        for z in 0..side {
            // moisture carried on a westerly, dropped as the ground rises
            let mut wet = 1.0f32;
            let mut last = SEA;
            for x in 0..side {
                let i = mi(x, z);
                let h = self.h[i];
                let (u, v) = (x as f32 / side as f32, z as f32 / side as f32);
                if h <= SEA {
                    wet = (wet + 0.026).min(1.0);
                } else {
                    let lift = (h - last).max(0.0) * 0.0068;
                    wet = (wet - lift - 0.0007).max(0.16);
                }
                last = h;
                let local = fbm2(s ^ 11, u * 11.0 * q, v * 11.0 * q, 4) * 0.62;
                self.rain[i] = (wet * 0.72 + 0.13 + local).clamp(0.0, 1.0);
                // cold in the north, warm in the south, colder with height
                let north = 0.05 + 0.94 * v;
                let north = if set.span == 1.0 { north } else { 0.50 + (north - 0.50) * set.span };
                let t = north + fbm2(s ^ 12, u * 6.0 * q, v * 6.0 * q, 3) * 0.20 - (h - SEA).max(0.0) * 0.0030 + set.heat * 0.42;
                self.temp[i] = t.clamp(0.0, 1.0);
            }
        }
        // weather does not respect grid rows: mix rain across latitudes
        for _ in 0..4 {
            let src = std::mem::take(&mut self.rain);
            self.rain = rows(side as usize, |x, z| (-6..=6).map(|k| src[mi(x as i32 + k / 2, z as i32 + k)]).sum::<f32>() / 13.0);
        }
        // every world has its deserts and its rain woods, however its mountains happen to lie: how
        // wet a place is counts by how many places are drier
        let mut all: Vec<f32> = (0..self.h.len()).filter(|i| self.h[*i] > SEA).map(|i| self.rain[i]).collect();
        all.sort_unstable_by(f32::total_cmp);
        if !all.is_empty() {
            for r in &mut self.rain {
                *r = 0.25 * *r + 0.75 * all.partition_point(|v| v < r) as f32 / all.len() as f32;
                if set.rain != 0.0 {
                    *r = (*r + set.rain * 0.42).clamp(0.0, 1.0);
                }
            }
        }
    }

    /// Fill the basins, then send rain downhill.
    fn drain(&mut self) {
        let side = self.side;
        let n = (side * side) as usize;
        let (fill, ..) = flood(&self.h, side, SEA, 0.012);
        let silt = 6.5 * (1.0 - 0.34 * (self.set.lakes - 1.0)).clamp(0.3, 1.34);
        for i in 0..n {
            // Shallow basins have long since silted up into plains, gently uneven ones,
            // so water still has to find its way across. Deep ones hold lakes.
            let d = fill[i] - self.h[i];
            if self.h[i] > SEA && d > 0.02 && (d < silt || self.set.lakes <= 0.0) {
                let (x, z) = ((i as i32 % side) as f32, (i as i32 / side) as f32);
                self.h[i] = fill[i] + 1.4 + 1.3 * fbm2(self.seed as u32 ^ 77, x * 0.16, z * 0.16, 3);
            }
        }
        let (fill, to, order) = flood(&self.h, side, SEA, 0.012);
        for i in 0..n {
            self.flow[i] = if self.h[i] > SEA { 0.25 + self.rain[i] } else { 0.0 };
        }
        for &i in order.iter().rev() {
            let i = i as usize;
            if to[i] != u32::MAX {
                let f = self.flow[i];
                self.flow[to[i] as usize] += f;
            }
        }
        for i in 0..n {
            if self.h[i] > SEA && fill[i] - self.h[i] > 1.6 && self.set.lakes > 0.0 {
                self.lake[i] = fill[i].floor();
            }
        }
        // rivers cut down in proportion to what they carry
        let most = if self.set.rivers > 0.0 { 120.0 / self.set.rivers.powf(1.35) } else { f32::MAX };
        let width = |f: f32| (2.0 + (f - most).max(0.0).sqrt() * 0.17).min(24.0);
        let jit = |i: usize, k: i64| (hash01(self.seed, &[i as i64, k]) - 0.5) * 19.0;
        let centre = |i: usize| -> [f32; 2] {
            [((i as i32 % side) as f32 + 0.5) * CELL + jit(i, 1), ((i as i32 / side) as f32 + 0.5) * CELL + jit(i, 2)]
        };
        let surf: Vec<f32> = (0..n).map(|i| if self.h[i] <= SEA { SEA } else { (fill[i] - (width(self.flow[i]) * 0.16).min(2.8)).max(SEA) }).collect();
        for &i in &order {
            let i = i as usize;
            if to[i] == u32::MAX || self.flow[i] < most || self.h[i] <= SEA {
                continue;
            }
            let j = to[i] as usize;
            let (ya, yb) = (surf[i], surf[j].min(surf[i]));
            // what falls faster than a boat could go falls all at once
            let lip = if ya - yb > 2.6 { 0.30 + 0.40 * hash01(self.seed, &[i as i64, 3]) } else { 2.0 };
            self.reaches.push(Reach { a: centre(i), b: centre(j), wa: width(self.flow[i]), wb: width(self.flow[j].max(self.flow[i])), ya, yb, lip });
        }
        self.index_reaches();
        for i in 0..n {
            if self.flow[i] >= most && self.h[i] > SEA {
                self.rain[i] = (self.rain[i] + 0.12).min(1.0);
            }
        }
    }
    /// Note which reaches pass by each cell.
    pub(super) fn index_reaches(&mut self) {
        let side = self.side;
        let mi = move |x: i32, z: i32| index(side, x, z);
        let pad = if self.old { 46.0 } else { 78.0 };
        for (k, r) in self.reaches.iter().enumerate() {
            let (x0, x1) = (r.a[0].min(r.b[0]) - pad, r.a[0].max(r.b[0]) + pad);
            let (z0, z1) = (r.a[1].min(r.b[1]) - pad, r.a[1].max(r.b[1]) + pad);
            for cz in (z0 / CELL).floor() as i32..=(z1 / CELL).floor() as i32 {
                for cx in (x0 / CELL).floor() as i32..=(x1 / CELL).floor() as i32 {
                    if (0..side).contains(&cx) && (0..side).contains(&cz) {
                        self.near[mi(cx, cz)].push(k as u32);
                    }
                }
            }
        }
    }

    fn classify(&mut self, s: u32) {
        let side = self.side;
        let mi = move |x: i32, z: i32| index(side, x, z);
        use Biome::*;
        for z in 0..side {
            for x in 0..side {
                let i = mi(x, z);
                let (h, t, r, rough) = (self.h[i], self.temp[i], self.rain[i], self.rough[i]);
                let (fx, fz) = (x as f32, z as f32);
                let k = fbm2(s ^ 21, fx * 0.022, fz * 0.022, 2) * 0.5 + 0.5;
                // countries a mile or so across, each with leanings of its own
                let (wx, wz) = (fx / 46.0 + 0.5 * perlin2(s ^ 34, fx * 0.03, fz * 0.03), fz / 46.0 + 0.5 * perlin2(s ^ 35, fx * 0.03, fz * 0.03));
                let q = (worley2(s ^ 36, wx, wz).2 % 1000) as f32 / 1000.0;
                let coast = h > SEA && h < SEA + 3.8 && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| self.h[mi(x + a, z + b)] <= SEA);
                let flat = rough < 0.20;
                self.biome[i] = if h <= SEA {
                    Ocean
                } else if coast {
                    if t > 0.70 { if r > 0.62 && flat { Mangrove } else { PalmCoast } } else { Beach }
                } else if h > 236.0 || (h > 176.0 && t < 0.13) {
                    if flat && r > 0.5 { Glacier } else { Peaks }
                } else if h > 162.0 {
                    Alpine
                } else if t < 0.16 {
                    if q < 0.22 && rough < 0.5 { Glacier } else if r > 0.44 { SnowTaiga } else { Tundra }
                } else if t < 0.34 {
                    if r > 0.56 { if q > 0.64 && t > 0.22 { Redwood } else { Taiga } } else if r > 0.30 { if q < 0.22 { Heath } else if q > 0.62 { Pinewood } else if q > 0.50 { Birchwood } else { Taiga } } else if q < 0.45 { Heath } else { Meadow }
                } else if r > 0.76 && rough < 0.14 && h < SEA + 10.0 && q < 0.62 {
                    if t > 0.68 { Mangrove } else { Marsh }
                } else if t > 0.64 {
                    if r < 0.27 {
                        if q < 0.14 && flat { SaltFlat } else if q < 0.24 && rough < 0.6 { BoneWaste } else if k > 0.52 || rough > 0.42 { Badlands } else { Desert }
                    } else if r < 0.42 {
                        if q > 0.88 && rough < 0.5 { Rustfields } else if q > 0.34 { Savanna } else { Steppe }
                    } else if r < 0.58 {
                        if q > 0.70 { Jacaranda } else if q > 0.44 { OliveHills } else if k > 0.5 { Savanna } else { Meadow }
                    } else if q < 0.28 {
                        Bamboo
                    } else {
                        Jungle
                    }
                } else if r < 0.25 {
                    if t > 0.50 { if q > 0.86 && rough < 0.5 { Rustfields } else if q < 0.3 { OliveHills } else { Steppe } } else if q < 0.34 { Heath } else { Steppe }
                } else if r < 0.42 {
                    if q > 0.82 { FlowerSea } else if q > 0.66 { Lavender } else if q < 0.12 { Heath } else if k > 0.62 { Birchwood } else { Meadow }
                } else {
                    match (q * 10.0) as i32 {
                        0 | 1 => Birchwood,
                        2 | 3 => Oakwood,
                        4 => if t < 0.52 { MapleWood } else { CherryGrove },
                        5 => if t < 0.50 { GoldenWood } else { CherryGrove },
                        6 => if t < 0.46 { Redwood } else if r > 0.64 { Bamboo } else { Oakwood },
                        7 => if t < 0.44 { Pinewood } else { MapleWood },
                        _ => if t < 0.58 { Darkwood } else { Oakwood },
                    }
                } as u8;
            }
        }
        for v in &self.vents {
            let (cx, cz, r) = ((v.x / CELL) as i32, (v.z / CELL) as i32, (v.foot / CELL * 0.62) as i32);
            for b in -r..=r {
                for a in -r..=r {
                    let d = (a as f32).hypot(b as f32) + 13.0 * fbm2(s ^ 37, (cx + a) as f32 * 0.11, (cz + b) as f32 * 0.11, 3);
                    let i = mi(cx + a, cz + b);
                    if d < r as f32 && self.h[i] > SEA {
                        self.biome[i] = Volcanic as u8;
                        self.lake[i] = 0.0;
                    }
                }
            }
        }
        self.sicken(s);
        // the shapes that go with some countries fade in over a few cells
        let soft = |f: &(dyn Fn(usize) -> f32 + Sync)| -> Vec<f32> {
            let a = rows(side as usize, |x, z| (-2..=2).map(|k| f(mi(x as i32 + k, z as i32))).sum::<f32>() / 5.0);
            rows(side as usize, |x, z| (-2..=2).map(|k| a[mi(x as i32, z as i32 + k)]).sum::<f32>() / 5.0)
        };
        let (h, biome) = (&self.h, &self.biome);
        let mesa = soft(&|i| (biome[i] == Badlands as u8) as u8 as f32);
        let dune = soft(&|i| (biome[i] == Desert as u8) as u8 as f32);
        let bog = soft(&|i| matches!(Biome::from_u8(biome[i]), Marsh | Mangrove) as u8 as f32);
        let cliff = rows(side as usize, |x, z| {
            let v = h[mi(x as i32, z as i32)];
            if !(SEA - 16.0..SEA + 40.0).contains(&v) { return 0.0 }
            smooth(0.04, 0.34, perlin2(s ^ 13, x as f32 * 0.028, z as f32 * 0.028))
        });
        (self.mesa, self.dune, self.cliff, self.bog) = (mesa, dune, cliff, bog);
    }

    /// The Blight: a few sores a long way from one another, ragged at the edge.
    fn sicken(&mut self, s: u32) {
        let side = self.side;
        let mi = move |x: i32, z: i32| index(side, x, z);
        let mut r = Rng::new(hash(self.seed, &[0xB1]));
        let (bad, small) = (self.set.blight, self.set.breadth().min(1.0).sqrt());
        let want = r.int(4, 6) as f32 * bad * self.set.area().max(0.2);
        let want = if bad > 0.0 { want.round().max(1.0) as usize } else { 0 };
        let edge = self.part(60, 16);
        let apart = (150.0 * small / bad.max(1.0).sqrt()) as i32;
        for _ in 0..6000 {
            if self.sores.len() >= want {
                break;
            }
            let (x, z) = (r.int(edge, side - edge - 1), r.int(edge, side - edge - 1));
            let i = mi(x, z);
            if !(SEA + 5.0..140.0).contains(&self.h[i]) || self.lake[i] > 0.0 || self.rough[i] > 0.42 || self.sores.iter().any(|q| ((q.0 - x).pow(2) + (q.1 - z).pow(2)) < apart * apart) {
                continue;
            }
            let reach = if self.sores.is_empty() { 26 } else { r.int(10, 18) };
            let reach = (reach as f32 * small * (1.0 + 0.16 * (bad - 1.0))) as i32;
            for b in -40..=40 {
                for a in -40..=40 {
                    // arms of it reach out along whatever lies low
                    let d = (a as f32).hypot(b as f32) * (1.0 + 0.75 * fbm2(s ^ 38, (x + a) as f32 * 0.055, (z + b) as f32 * 0.055, 4)) + 5.0 * perlin2(s ^ 40, (x + a) as f32 * 0.21, (z + b) as f32 * 0.21);
                    let j = mi(x + a, z + b);
                    if d < reach as f32 && self.h[j] > SEA + 1.0 {
                        self.biome[j] = Biome::Blight as u8;
                    }
                }
            }
            self.sores.push((x, z, reach));
        }
    }

    /// Where a cell is in the lists; what is beyond the edge counts as the edge.
    #[inline]
    pub fn ix(&self, x: i32, z: i32) -> usize {
        index(self.side, x, z)
    }
    /// And which cell it is that is in such a place.
    #[inline]
    pub fn xz(&self, i: usize) -> (i32, i32) {
        (i as i32 % self.side, i as i32 / self.side)
    }
    /// Is such a cell on it, and not at the very edge?
    pub fn holds(&self, c: (i32, i32)) -> bool {
        (4..self.side - 4).contains(&c.0) && (4..self.side - 4).contains(&c.1)
    }
    pub fn cells(&self) -> usize {
        (self.side * self.side) as usize
    }
    /// From edge to edge.
    pub fn metres(&self) -> f32 {
        self.side as f32 * CELL
    }
    /// So many cells in a world of the usual size, and as large a part of this one (at least so many).
    pub fn part(&self, cells: i32, least: i32) -> i32 {
        (cells * self.side / USUAL).max(least)
    }
    /// What grows in a cell.
    pub fn biome_of(&self, c: (i32, i32)) -> Biome {
        Biome::from_u8(self.biome[self.ix(c.0, c.1)])
    }
    /// Somewhere green and dry near the middle of it, metres: where things are put up to be looked at.
    pub fn green(&self) -> Option<(i32, i32)> {
        let far = |i: &usize| { let (x, z) = self.xz(*i); (x - self.side / 2).pow(2) + (z - self.side / 2).pow(2) };
        let i = (0..self.cells()).filter(|i| self.biome[*i] == Biome::Meadow as u8 && self.near[*i].is_empty() && self.lake[*i] == 0.0).min_by_key(far)?;
        let (x, z) = self.xz(i);
        Some((x * CELL as i32, z * CELL as i32))
    }
    pub fn cell(&self, x: f32, z: f32) -> (i32, i32) {
        (((x / CELL) as i32).clamp(0, self.side - 1), ((z / CELL) as i32).clamp(0, self.side - 1))
    }
    pub fn biome_at(&self, x: f32, z: f32) -> Biome {
        let side = self.side;
        let mi = move |x: i32, z: i32| index(side, x, z);
        // feathered edges: borders wander by a few metres instead of running straight
        let s = self.seed as u32;
        let j = 15.0;
        let (mut dx, mut dz) = (perlin2(s ^ 31, x * 0.031, z * 0.031) * j, perlin2(s ^ 32, x * 0.031, z * 0.031) * j);
        if !self.old {
            dx += perlin2(s ^ 33, x * 0.0071, z * 0.0071) * 38.0;
            dz += perlin2(s ^ 39, x * 0.0071, z * 0.0071) * 38.0;
        }
        let (cx, cz) = self.cell(x + dx, z + dz);
        Biome::from_u8(self.biome[mi(cx, cz)])
    }

    /// Catmull-Rom over cell centres.
    pub fn sample(&self, f: &[f32], x: f32, z: f32) -> f32 {
        let side = self.side;
        let mi = move |x: i32, z: i32| index(side, x, z);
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
        let side = self.side;
        let mi = move |x: i32, z: i32| index(side, x, z);
        let (u, v) = (x / CELL - 0.5, z / CELL - 0.5);
        let (ix, iz) = (u.floor() as i32, v.floor() as i32);
        let (fx, fz) = (u - ix as f32, v - iz as f32);
        let g = |a: i32, b: i32| f[mi(ix + a, iz + b)];
        (g(0, 0) * (1.0 - fx) + g(1, 0) * fx) * (1.0 - fz) + (g(0, 1) * (1.0 - fx) + g(1, 1) * fx) * fz
    }

    /// Ground before anyone built on it: `(height, water surface or 0)`.
    pub fn ground(&self, x: f32, z: f32) -> (f32, f32) {
        let side = self.side;
        let mi = move |x: i32, z: i32| index(side, x, z);
        if self.old {
            return super::old::ground(self, x, z);
        }
        let s = self.seed as u32;
        let base = self.sample(&self.h, x, z);
        let rough = self.linear(&self.rough, x, z);
        let (cx, cz) = self.cell(x, z);
        let near = &self.near[mi(cx, cz)];
        let mut h = base;
        // foothills, then knolls; both fade out toward the shore
        let land = smooth(SEA - 1.0, SEA + 9.0, base);
        let broad = fbm2(s ^ 41, x * 0.0105, z * 0.0105, 3);
        h += broad * (2.2 + 15.0 * rough) * land;
        h += fbm2(s ^ 42, x * 0.041, z * 0.041, 2) * (0.6 + 3.8 * rough) * land;
        if rough > 0.44 {
            // broken crags high up, standing in ledges
            let k = smooth(0.44, 0.9, rough);
            h += (ridged2(s ^ 43, x * 0.022, z * 0.022, 3) - 0.42) * 25.0 * k * land;
            let step = 7.5 + 2.5 * broad;
            h += (benches(h + broad * 6.0, step, 0.50) - broad * 6.0 - h) * 0.52 * k * land;
        }
        let dune = self.linear(&self.dune, x, z);
        if dune > 0.02 {
            // long crests across the wind: a slow climb and a slip
            let a = x * 0.0125 + z * 0.0048 + fbm2(s ^ 61, x * 0.0042, z * 0.0042, 2) * 1.7;
            let t = a - a.floor();
            let lee = if t < 0.72 { smooth(0.0, 0.72, t) } else { 1.0 - smooth(0.72, 1.0, t) };
            h += dune * lee * (6.0 + 9.0 * (perlin2(s ^ 62, x * 0.009, z * 0.009) + 0.35).max(0.0)) * land;
        }
        for v in &self.vents {
            let d = (x - v.x).hypot(z - v.z);
            if d < v.r + 26.0 {
                let w = d + perlin2(s ^ 63, x * 0.05, z * 0.05) * 7.0;
                let bowl = v.fire - 9.0 + (w / v.r).powi(2).min(1.0) * (v.rim + 3.0 - v.fire + 9.0);
                let t = smooth(v.r + 24.0, v.r - 2.0, w);
                h += (if w < v.r { bowl } else { v.rim + 3.0 } - h) * t;
            }
        }
        if base < SEA {
            h = h.min(SEA - 1.0 + (base - SEA + 2.0).max(0.0));
        }
        let cliff = self.linear(&self.cliff, x, z);
        if cliff > 0.02 && base > SEA - 7.0 && base < SEA + 30.0 {
            // where the land ends sheer: what would have been a beach is a drop
            let t = (h - (SEA - 5.0)) / 17.0;
            if (0.0..1.0).contains(&t) {
                h += (SEA - 5.0 + 17.0 * smooth(0.40, 0.55, t) - h) * cliff;
            }
        }
        let mesa = self.linear(&self.mesa, x, z);
        let mut water = 0.0f32;
        // lakes: level surface over a softened bowl
        let mut lake = self.lake[mi(cx, cz)];
        for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            lake = lake.max(self.lake[mi(cx + a, cz + b)]);
        }
        if lake > 0.0 && h < lake {
            h -= 1.0 + (lake - h).min(6.0) * 0.6;
            water = lake;
        }
        let bog = self.linear(&self.bog, x, z);
        if bog > 0.3 && water == 0.0 && h > SEA + 0.6 {
            // pools, each lying at one level: none spans a step in the ground
            let level = (base - 0.4).floor();
            let f = base - 0.4 - level;
            let n = perlin2(s ^ 67, x * 0.043, z * 0.043) + 0.5 * perlin2(s ^ 68, x * 0.11, z * 0.11) + 0.35 * bog - 0.40;
            let deep = n * smooth(0.0, 0.16, f) * smooth(1.0, 0.84, f);
            if deep > 0.02 {
                h = h.min(level - 0.4 - (deep * 7.0).min(2.6));
                water = level;
            } else {
                // and the ground between them hardly rises above it
                h += (level + 1.1 + (h - level - 1.1).clamp(-0.4, 1.4) * 0.5 - h) * bog * 0.8;
            }
        }
        if mesa > 0.02 {
            // tablelands standing over the plain, in two storeys, with buttes broken off their edges
            let a = perlin2(s ^ 64, x * 0.0046, z * 0.0046) + 0.32 * perlin2(s ^ 65, x * 0.017, z * 0.017);
            let up = 27.0 * smooth(0.02, 0.10, a) + 19.0 * smooth(0.26, 0.32, a) + 13.0 * smooth(0.52, 0.60, perlin2(s ^ 66, x * 0.026, z * 0.026));
            h += up * mesa * land;
        }
        // rivers, with a wandering bank
        if !near.is_empty() {
            let (wx, wz) = bank(s, x, z);
            // the lowest bed over this spot; failing that, the bank that lies nearest
            let (mut bed, mut shore) = (f32::MAX, (1.0f32, 0.0f32));
            for &k in near {
                let r = &self.reaches[k as usize];
                let (ax, az) = (r.b[0] - r.a[0], r.b[1] - r.a[1]);
                let t = (((wx - r.a[0]) * ax + (wz - r.a[1]) * az) / (ax * ax + az * az).max(1.0)).clamp(0.0, 1.0);
                let d = ((wx - r.a[0] - ax * t).powi(2) + (wz - r.a[1] - az * t).powi(2)).sqrt();
                let mut w = r.wa + (r.wb - r.wa) * t;
                let mut deeper = 0.0;
                let y = if r.lip < 1.0 {
                    // over the edge, into a pool it has dug for itself
                    let pool = (1.0 - ((t - r.lip - 0.12) / 0.22).powi(2)).max(0.0) * (t > r.lip) as u8 as f32;
                    w += pool * 2.5;
                    deeper = pool * 2.4;
                    if t < r.lip { r.ya } else { r.yb }
                } else {
                    r.ya + (r.yb - r.ya) * t
                }
                .floor();
                let bank = 9.0 + w * 1.6 + mesa * 34.0;
                if d < w {
                    let depth = 1.2 + (w * 0.22).min(4.6) + deeper;
                    bed = bed.min(y - depth * (1.0 - (d / w).powi(2)).max(0.12));
                    water = water.max(y);
                } else if d < w + bank {
                    let e = smooth(0.0, 1.0, (d - w) / bank);
                    if e < shore.0 {
                        shore = (e, y + 0.8);
                    }
                }
            }
            if bed < f32::MAX {
                h = h.min(bed);
            } else if shore.0 < 1.0 && water == 0.0 {
                let (e, lip) = shore;
                h = if h > lip { lip + (h - lip) * e } else { h + (lip - h) * (1.0 - e) };
            }
        }
        if mesa > 0.02 && h > water + 1.4 && h > SEA + 1.0 {
            // the dry country is cut into benches, and so are the walls of its rivers
            let lean = broad * 4.0;
            h += ((benches(h + lean, 10.0, 0.58) - lean).max(water + 1.0) - h) * smooth(0.1, 0.7, mesa);
        }
        if h < SEA && water < SEA {
            water = SEA;
        }
        (h.clamp(4.0, TOP), water)
    }
    /// Where on the ground a point of the straight course of a river comes to lie.
    pub fn on_river(&self, x: f32, z: f32) -> (f32, f32) {
        let (mut a, mut b) = (x, z);
        for _ in 0..5 {
            let w = bank(self.seed as u32, a, b);
            (a, b) = (a + (x - w.0), b + (z - w.1));
        }
        (a, b)
    }
    /// The level a fire stands at here, inside a mountain that has one.
    pub fn fire(&self, x: f32, z: f32) -> Option<f32> {
        self.vents.iter().find(|v| (x - v.x).hypot(z - v.z) < v.r + 2.0).map(|v| v.fire)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_believable_continent() {
        for seed in [42u64, 5] {
            let t = std::time::Instant::now();
            let m = Map::generate(seed);
            let took = t.elapsed().as_secs_f32() * 1000.0;
            let n = m.h.len() as f32;
            let land = m.h.iter().filter(|h| **h > SEA).count() as f32 / n;
            let high = m.h.iter().filter(|h| **h > 160.0).count() as f32 / n;
            let falls = m.reaches.iter().filter(|r| r.lip < 1.0).count();
            let lakes = m.lake.iter().filter(|l| **l > 0.0).count();
            let mut by = vec![0usize; Biome::COUNT];
            m.biome.iter().for_each(|b| by[*b as usize] += 1);
            eprintln!("seed {seed}: {took:.0} ms, land {:.0}%, mountains {:.1}%, highest {:.0}, {} reaches, {falls} falls, {lakes} cells of lake, {} vents, {} sores", land * 100.0, high * 100.0, m.h.iter().copied().fold(0.0, f32::max), m.reaches.len(), m.vents.len(), m.sores.len());
            eprintln!("  {}", by.iter().enumerate().filter(|b| *b.1 > 0).map(|(i, c)| format!("{} {:.1}%", Biome::ALL[i].name(), *c as f32 / n / land * 100.0)).collect::<Vec<_>>().join(", "));
            assert!((0.28..0.75).contains(&land), "land {land}");
            assert!(high > 0.004, "no mountains");
            assert!(m.reaches.len() > 2500 && falls > 60);
            for r in &m.reaches {
                assert!(r.yb <= r.ya + 1e-3, "water runs uphill");
            }
            assert!(by.iter().filter(|b| **b > 30).count() >= 22, "only {} countries", by.iter().filter(|b| **b > 30).count());
            // the edges are sea, so nobody walks off the world
            for i in 0..m.side {
                assert!(m.h[m.ix(i, 0)] <= SEA && m.h[m.ix(0, i)] <= SEA && m.h[m.ix(m.side - 1, i)] <= SEA);
            }
        }
    }

    /// Worlds begun before the map was larger stand on exactly the ground they stood on.
    #[test]
    fn the_first_continent_has_not_moved() {
        type Golden = (u64, usize, &'static [(f32, f32, u8)]);
        const WAS: &[Golden] = &[
            (5, 6629, &[(12.000001, 62.0, 0), (141.50676, 0.0, 17), (76.65992, 0.0, 3), (77.50423, 0.0, 2), (76.201965, 0.0, 3), (42.276146, 62.0, 0), (85.514694, 0.0, 8), (67.32183, 0.0, 12), (84.598305, 0.0, 2), (96.87129, 0.0, 4), (48.49515, 62.0, 0), (11.999999, 62.0, 0), (78.67841, 0.0, 12), (49.517902, 62.0, 0), (63.217262, 77.0, 11), (15.640268, 62.0, 0), (137.6763, 0.0, 17), (81.9701, 0.0, 11), (72.926125, 0.0, 2), (81.75983, 83.0, 2), (109.64915, 0.0, 10), (100.82272, 0.0, 2), (45.109943, 62.0, 0), (81.29594, 0.0, 2)]),
            (42, 6065, &[(12.732632, 62.0, 0), (71.94008, 0.0, 2), (115.1931, 0.0, 11), (65.79412, 0.0, 8), (80.315285, 0.0, 11), (12.0, 62.0, 0), (100.446655, 0.0, 2), (50.29193, 62.0, 0), (77.82517, 0.0, 2), (77.938385, 0.0, 11), (37.3872, 62.0, 0), (96.43055, 0.0, 8), (56.280396, 62.0, 0), (66.61136, 0.0, 8), (79.354256, 0.0, 11), (43.445568, 62.0, 0), (126.61214, 0.0, 16), (117.571846, 0.0, 11), (55.904984, 62.0, 0), (115.37344, 0.0, 2), (50.12261, 62.0, 0), (84.982346, 0.0, 4), (27.714844, 62.0, 0), (68.76135, 0.0, 2)]),
            (612, 5546, &[(12.000001, 62.0, 0), (100.49707, 0.0, 8), (56.862732, 62.0, 0), (117.21025, 0.0, 10), (89.68005, 0.0, 2), (42.426243, 62.0, 0), (77.71764, 0.0, 8), (73.9751, 0.0, 12), (103.41499, 0.0, 10), (63.703323, 0.0, 1), (23.85194, 62.0, 0), (16.95258, 62.0, 0), (73.55926, 0.0, 13), (76.441605, 0.0, 8), (88.96262, 0.0, 11), (36.38908, 62.0, 0), (130.52184, 0.0, 16), (67.58097, 0.0, 2), (67.75069, 0.0, 2), (77.52452, 78.0, 11), (46.080276, 62.0, 0), (82.27937, 0.0, 2), (12.209136, 62.0, 0), (109.83908, 0.0, 10)]),
        ];
        for (seed, reaches, spots) in WAS {
            let m = Map::of(*seed, 1, None);
            assert_eq!(m.reaches.len(), *reaches);
            for (i, (h, w, b)) in spots.iter().enumerate() {
                let i = i as i32;
                let (x, z) = (900.5 + (i * 7919 % 14500) as f32, 700.5 + (i * 6007 % 14900) as f32);
                let (h2, w2) = m.ground(x, z);
                assert!((h2 - h).abs() < 1e-3 && (w2 - w).abs() < 1e-3, "seed {seed}, spot {i}: {h2} {w2}, and was {h} {w}");
                assert_eq!(m.biome_at(x, z) as u8, *b);
            }
        }
    }

    /// And so do those from before one could say how a world was to be made: no dial in the middle of its range moves a stone.
    #[test]
    fn worlds_from_before_there_were_dials_have_not_moved() {
        type Golden = (u64, usize, usize, &'static [(f32, f32, u8)]);
        const WAS: &[Golden] = &[
            (5, 17508, 808, &[(11.99996, 62.0, 0), (74.0, 0.0, 2), (68.89868, 0.0, 14), (57.789307, 62.0, 0), (61.270607, 62.0, 0), (80.29722, 0.0, 9), (65.04276, 0.0, 34), (77.13328, 0.0, 4), (55.171043, 62.0, 0), (154.47937, 0.0, 31), (67.81096, 0.0, 9), (12.9541235, 62.0, 0), (76.677635, 0.0, 3), (62.80067, 0.0, 35), (52.089363, 62.0, 0), (52.054417, 62.0, 0), (193.888, 0.0, 17), (181.62663, 0.0, 16), (73.091034, 0.0, 12), (21.335363, 62.0, 0), (48.889717, 62.0, 0), (73.05717, 0.0, 7), (11.999999, 62.0, 0), (102.644005, 0.0, 21)]),
            (42, 17861, 790, &[(12.61447, 62.0, 0), (189.2302, 0.0, 17), (74.06378, 0.0, 11), (65.51738, 0.0, 11), (43.372765, 62.0, 0), (32.59932, 62.0, 0), (190.92635, 0.0, 17), (206.22194, 0.0, 17), (75.01053, 0.0, 21), (64.63688, 0.0, 2), (72.23113, 0.0, 10), (27.772163, 62.0, 0), (63.112522, 0.0, 14), (157.11685, 0.0, 16), (41.77026, 62.0, 0), (39.836807, 62.0, 0), (146.05054, 0.0, 10), (70.98834, 0.0, 4), (46.081142, 62.0, 0), (40.20195, 62.0, 0), (100.973305, 0.0, 29), (84.32068, 0.0, 4), (13.856258, 62.0, 0), (81.56772, 0.0, 2)]),
            (612, 15469, 743, &[(12.717653, 62.0, 0), (49.543213, 62.0, 0), (62.49524, 0.0, 5), (93.857376, 0.0, 30), (32.077515, 62.0, 0), (57.003105, 62.0, 0), (149.86848, 0.0, 10), (73.25877, 0.0, 11), (61.002327, 62.0, 0), (58.172493, 62.0, 0), (58.31206, 62.0, 0), (12.657747, 62.0, 0), (90.08077, 0.0, 3), (103.93517, 0.0, 3), (39.43549, 62.0, 0), (59.21817, 62.0, 0), (93.032455, 0.0, 30), (74.0, 0.0, 11), (111.45849, 0.0, 2), (58.789, 62.0, 0), (73.20266, 0.0, 8), (73.80914, 0.0, 4), (11.983257, 62.0, 0), (77.80928, 0.0, 23)]),
        ];
        for (seed, reaches, sights, spots) in WAS {
            let m = Map::of(*seed, 2, None);
            assert_eq!((m.side, m.reaches.len(), m.wonders.len()), (USUAL, *reaches, *sights));
            for (i, (h, w, b)) in spots.iter().enumerate() {
                let i = i as i32;
                let (x, z) = (1700.5 + (i * 7919 % 29000) as f32, 1900.5 + (i * 6007 % 28800) as f32);
                let (h2, w2) = m.ground(x, z);
                assert!((h2 - h).abs() < 1e-3 && (w2 - w).abs() < 1e-3, "seed {seed}, spot {i}: {h2} {w2}, and was {h} {w}");
                assert_eq!(m.biome_at(x, z) as u8, *b);
            }
        }
    }

    /// From four kilometres to forty-eight, however the land lies and whatever is turned as far as it goes: there is land to
    /// stand on, sea all round it, water that runs downhill and nothing that is not a number.
    #[test]
    fn worlds_of_every_size_and_shape() {
        use crate::world::genesis::{Genesis, KNOBS, LEAST, MOST};
        let well = |g: &Genesis, seed: u64| {
            let m = Map::made(seed, g);
            let what = format!("{g:?}");
            assert_eq!(m.side, g.clone().sane().side());
            assert!(m.h.iter().chain(&m.temp).chain(&m.rain).chain(&m.flow).chain(&m.rough).all(|v| v.is_finite()), "{what}");
            let dry = m.h.iter().filter(|h| **h > SEA).count() as f32 / m.cells() as f32;
            (0..m.side).for_each(|i| assert!([(i, 0), (0, i), (m.side - 1, i), (i, m.side - 1)].iter().all(|c| m.h[m.ix(c.0, c.1)] <= SEA), "one could walk off it: {what}"));
            assert!(m.reaches.iter().all(|r| r.yb <= r.ya + 1e-3), "water runs uphill: {what}");
            assert!(m.reaches.iter().all(|r| [r.a[0], r.a[1], r.b[0], r.b[1]].iter().all(|v| (0.0..=m.metres()).contains(v))), "{what}");
            dry
        };
        for (i, (shape, ..)) in Shape::ALL.iter().enumerate() {
            for (size, seed) in [(LEAST, 3 + i as u64), (11_000, 40 + i as u64)] {
                let dry = well(&Genesis { size, shape: *shape, ..Genesis::default() }, seed);
                assert!((0.16..0.97).contains(&dry), "{shape:?} at {size}: {:.0}% of it is land", dry * 100.0);
            }
        }
        for far in [|k: &crate::world::genesis::Knob| k.lo, |k: &crate::world::genesis::Knob| k.hi] {
            let mut g = Genesis { size: 6_000, ..Genesis::default() };
            KNOBS.iter().for_each(|k| assert!(g.turn(k.key, far(k))));
            well(&g, 9);
            for k in KNOBS {
                let mut g = Genesis { size: LEAST, ..Genesis::default() };
                g.turn(k.key, far(k));
                well(&g, 11);
            }
        }
        well(&Genesis { size: MOST, ..Genesis::default() }, 5);
    }
}
