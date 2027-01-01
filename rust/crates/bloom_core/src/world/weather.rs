//! Weather over the whole continent on a 64x64 grid, half a kilometre to a cell in a world of the usual size.
//!
//! Pressure systems drift east and set the wind. The wind carries heat and moisture;
//! moisture rises off the sea and wet ground, and falls again where air is lifted by
//! mountains, squeezed along fronts, or cooled past what it can hold. Over dry ground a gale
//! lifts the ground itself, and downwind of a burning mountain ash comes down.

use super::map::{Biome, Map, CELL, SEA, USUAL};
use crate::noise::fbm3;
use crate::time::*;
use glam::Vec2;
use serde::{Deserialize, Serialize};

pub const N: usize = 64;
/// metres to a cell, where nobody says otherwise
const WAS: f32 = USUAL as f32 * CELL / N as f32;
fn was() -> f32 {
    WAS
}
const STEP: f64 = 6.0; // in-game minutes between updates

#[derive(Clone, Serialize, Deserialize)]
pub struct Weather {
    seed: u32,
    /// metres to a cell of it
    #[serde(default = "was")]
    pub wide: f32,
    /// climate mean, degrees C
    base: Vec<f32>,
    height: Vec<f32>,
    sea: Vec<f32>,
    pub temp: Vec<f32>,
    pub vapour: Vec<f32>,
    pub cloud: Vec<f32>,
    pub rain: Vec<f32>,
    pub front: Vec<f32>,
    pub wind: Vec<Vec2>,
    /// lying snow, 0..1 is thin cover to deep drifts
    pub snow: Vec<f32>,
    pub wet: Vec<f32>,
    last: f64,
    /// how willingly the ground here goes with the wind, 0..1
    #[serde(default)]
    loose: Vec<f32>,
    /// sand in the air, 0 none .. 1 a wall of it
    #[serde(default)]
    pub dust: Vec<f32>,
    /// mountains with a fire in them: where, and how far their slopes reach
    #[serde(default)]
    vents: Vec<[f32; 3]>,
}

/// What the sky is doing at one place.
#[derive(Clone, Copy, Debug, Default)]
pub struct Local {
    pub temp: f32,
    /// relative, 0..1
    pub humid: f32,
    pub cloud: f32,
    /// 0 dry .. 1 downpour
    pub rain: f32,
    pub snowing: bool,
    pub wind: Vec2,
    pub fog: f32,
    pub thunder: f32,
    pub snow: f32,
    pub wet: f32,
    pub front: f32,
    /// sand on the wind
    pub dust: f32,
    /// what a burning mountain lets fall
    pub ash: f32,
}
impl Local {
    /// The numbers of a picture (`Weather::picture`) with this weather everywhere.
    pub fn everywhere(&self) -> Vec<f32> {
        [self.snow * 1.4, self.wet, self.cloud, self.rain].map(|v| v.clamp(0.0, 1.0)).repeat(N * N)
    }
    /// How far one would rather be indoors for something other than water.
    pub fn choking(&self) -> f32 {
        self.dust.max(self.ash * 0.5)
    }
    pub fn describe(&self) -> &'static str {
        let w = self.wind.length();
        if self.dust > 0.45 {
            return "sandstorm";
        }
        if self.rain > 0.06 && self.snowing {
            return if w > 11.0 { "blizzard" } else if self.rain > 0.4 { "heavy snow" } else { "light snow" };
        }
        if self.thunder > 0.3 {
            return "thunderstorm";
        }
        if self.rain > 0.55 {
            return "downpour";
        }
        if self.rain > 0.06 {
            return if self.rain > 0.25 { "rain" } else { "drizzle" };
        }
        if self.fog > 0.4 {
            return "fog";
        }
        if self.ash > 0.35 {
            return "falling ash";
        }
        if self.dust > 0.15 {
            return "blowing sand";
        }
        if self.cloud > 0.75 {
            return "overcast";
        }
        if w > 12.0 {
            return "gale";
        }
        if self.cloud > 0.35 { "broken cloud" } else { "clear" }
    }
}

/// How deep snow lies over the whole continent.
#[derive(Clone, Default)]
pub struct Drifts {
    snow: Vec<f32>,
    mild: Vec<bool>,
    wide: f32,
}
impl Drifts {
    /// The same everywhere.
    pub fn even(snow: f32) -> Drifts {
        Drifts { snow: vec![snow; N * N], mild: vec![true; N * N], wide: WAS }
    }
    /// In steps of about a sixteenth of a block.
    pub fn at(&self, x: f32, y: f32, z: f32) -> u8 {
        if self.snow.is_empty() {
            return 0;
        }
        let (u, v) = ((x / self.wide - 0.5).clamp(0.0, N as f32 - 1.001), (z / self.wide - 0.5).clamp(0.0, N as f32 - 1.001));
        let (ix, iz) = (u as usize, v as usize);
        let (fx, fz) = (u - ix as f32, v - iz as f32);
        let q = |a: usize, b: usize| self.snow[(iz + b) * N + ix + a];
        let s = (q(0, 0) * (1.0 - fx) + q(1, 0) * fx) * (1.0 - fz) + (q(0, 1) * (1.0 - fx) + q(1, 1) * fx) * fz;
        let high = if self.mild[iz * N + ix] { 0.0 } else { ((y - 128.0) * 0.012).max(0.0) };
        ((s + high) * 7.0).clamp(0.0, 9.0) as u8
    }
}

/// Metres a second from which dry ground goes along.
const GALE: f32 = 6.6;

fn hold(t: f32) -> f32 {
    // moisture air can carry, roughly doubling every eleven degrees
    0.30 * 2f32.powf((t - 8.0) / 13.0)
}

/// Does this ground lie still in a gale?
fn loose(b: Biome) -> f32 {
    match b {
        Biome::Desert => 1.0,
        Biome::Badlands | Biome::BoneWaste => 0.8,
        Biome::SaltFlat | Biome::Rustfields => 0.6,
        Biome::Volcanic => 0.4,
        Biome::Steppe | Biome::Savanna => 0.22,
        _ => 0.0,
    }
}

/// Climate fraction to degrees.
pub fn celsius(t: f32) -> f32 {
    -15.0 + t * 46.0
}

/// Every cell of the map under one of the sky's.
fn under(map: &Map, i: usize, mut f: impl FnMut(usize)) {
    let side = map.side as usize;
    let (x, z) = (i % N, i / N);
    for b in z * side / N..(z + 1) * side / N {
        for a in x * side / N..(x + 1) * side / N {
            f(b * side + a);
        }
    }
}

impl Weather {
    pub fn new(map: &Map) -> Weather {
        let avg = |f: &dyn Fn(usize) -> f32| -> Vec<f32> {
            (0..N * N)
                .map(|i| {
                    let (mut s, mut n) = (0.0, 0);
                    under(map, i, |j| {
                        s += f(j);
                        n += 1;
                    });
                    s / n as f32
                })
                .collect()
        };
        let base = avg(&|i| celsius(map.temp[i]));
        let height = avg(&|i| map.h[i].max(SEA));
        let sea = avg(&|i| (map.h[i] <= SEA || map.lake[i] > 0.0) as u8 as f32);
        let n = N * N;
        let mut w = Weather {
            seed: map.seed as u32 ^ 0xA1B, wide: map.metres() / N as f32, temp: base.clone(), vapour: base.iter().map(|t| hold(*t) * 0.55).collect(),
            base, height, sea, cloud: vec![0.1; n], rain: vec![0.0; n], front: vec![0.0; n], wind: vec![Vec2::X; n], snow: vec![0.0; n],
            wet: vec![0.0; n], last: 0.0, loose: vec![], dust: vec![], vents: vec![],
        };
        for i in 0..n {
            w.snow[i] = ((2.0 - w.base[i]) * 0.06).clamp(0.0, 0.8);
        }
        w.mend(map);
        w
    }

    /// What a world put away before there was sand on the wind does not know about its own ground.
    pub fn mend(&mut self, map: &Map) {
        self.wide = map.metres() / N as f32;
        if self.loose.len() != N * N {
            self.loose = (0..N * N)
                .map(|i| {
                    let (mut all, mut n) = (0.0, 0);
                    under(map, i, |j| {
                        all += loose(Biome::from_u8(map.biome[j]));
                        n += 1;
                    });
                    all / n as f32
                })
                .collect();
        }
        if self.dust.len() != N * N || self.dust.iter().any(|v| !v.is_finite()) {
            self.dust = vec![0.0; N * N];
        }
        self.vents = map.vents.iter().map(|v| [v.x, v.z, v.foot]).collect();
    }

    /// Nothing missing, nothing gone to infinity.
    pub fn whole(&self) -> bool {
        [&self.base, &self.height, &self.sea, &self.temp, &self.vapour, &self.cloud, &self.rain, &self.front, &self.snow, &self.wet].iter().all(|v| v.len() == N * N && v.iter().all(|x| x.is_finite())) && self.wind.len() == N * N
    }

    /// Let the air settle into a plausible state before anyone sees it.
    pub fn spin_up(&mut self, c: &Clock) {
        let mut q = *c;
        q.t -= DAY * 4.0;
        self.last = q.t;
        while q.t < c.t {
            q.t += STEP;
            self.advance(&q);
        }
    }

    /// Bring the weather up to the clock. Long gaps are taken in bounded strides.
    pub fn advance(&mut self, c: &Clock) {
        if c.t - self.last > DAY * 2.0 || self.last > c.t {
            self.last = c.t - DAY;
        }
        while c.t - self.last >= STEP {
            self.last += STEP;
            let q = Clock { t: self.last, ..*c };
            self.step(&q);
        }
    }

    fn step(&mut self, c: &Clock) {
        let hours = (STEP / HOUR) as f32;
        let day = (c.t / DAY) as f32;
        let warm = warmth(c.season());
        let sun = c.sun_height().max(0.0);
        // (in a smaller world each of these cells is smaller, and a storm is as large as anywhere)
        let wide = self.wide / WAS;
        let p = |x: f32, z: f32| {
            // systems a few kilometres across, crossing the map in about two days
            fbm3(self.seed, x * wide * 0.055 - day * 1.05, z * wide * 0.055 + day * 0.12, day * 0.35, 3)
        };
        // pressure is smooth, so every other cell is sampled and the rest interpolated
        const H: usize = N / 2 + 2;
        let mut half = [0.0f32; H * H];
        for (i, v) in half.iter_mut().enumerate() {
            *v = p((i % H * 2) as f32 - 1.0, (i / H * 2) as f32 - 1.0);
        }
        let mut pr = vec![0.0f32; (N + 2) * (N + 2)];
        for z in 0..N + 2 {
            for x in 0..N + 2 {
                let q = |a: usize, b: usize| half[(z / 2 + b).min(H - 1) * H + (x / 2 + a).min(H - 1)];
                let (fx, fz) = ((x & 1) as f32 * 0.5, (z & 1) as f32 * 0.5);
                pr[z * (N + 2) + x] = (q(0, 0) * (1.0 - fx) + q(1, 0) * fx) * (1.0 - fz) + (q(0, 1) * (1.0 - fx) + q(1, 1) * fx) * fz;
            }
        }
        let g = |x: usize, z: usize| pr[z * (N + 2) + x];
        for z in 0..N {
            for x in 0..N {
                let i = z * N + x;
                let (dx, dz) = ((g(x + 2, z + 1) - g(x, z + 1)) / wide, (g(x + 1, z + 2) - g(x + 1, z)) / wide);
                // wind runs along the isobars, spills a little toward the low, rides a westerly
                let v = Vec2::new(-dz, dx) * 26.0 - Vec2::new(dx, dz) * 9.0 + Vec2::new(3.6, 0.0);
                let rough = 1.0 - 0.25 * (1.0 - self.sea[i]);
                self.wind[i] = self.wind[i].lerp(v * rough, 0.35);
            }
        }
        // carry heat, vapour and cloud (semi-Lagrangian)
        let at = |f: &[f32], x: f32, z: f32| {
            let (x, z) = (x.clamp(0.0, N as f32 - 1.001), z.clamp(0.0, N as f32 - 1.001));
            let (ix, iz) = (x as usize, z as usize);
            let (fx, fz) = (x - ix as f32, z - iz as f32);
            let q = |a: usize, b: usize| f[(iz + b).min(N - 1) * N + (ix + a).min(N - 1)];
            (q(0, 0) * (1.0 - fx) + q(1, 0) * fx) * (1.0 - fz) + (q(0, 1) * (1.0 - fx) + q(1, 1) * fx) * fz
        };
        let (mut t2, mut v2, mut c2) = (self.temp.clone(), self.vapour.clone(), self.cloud.clone());
        let mut d2 = self.dust.clone();
        let sandy = d2.len() == N * N && self.loose.len() == N * N;
        for z in 0..N {
            for x in 0..N {
                let i = z * N + x;
                // metres per second to cells per step, sped up to match the short year
                let k = self.wind[i] * hours * 0.62 / wide;
                let (a, b) = (x as f32 - k.x, z as f32 - k.y);
                t2[i] = at(&self.temp, a, b);
                v2[i] = at(&self.vapour, a, b);
                c2[i] = at(&self.cloud, a, b);
                if sandy {
                    // a gale takes the dry ground with it, and drops it again farther on
                    let blow = ((self.gust(i) - GALE) / 2.8).clamp(0.0, 1.0) * self.loose[i] * (1.0 - 2.0 * self.wet[i] - 4.0 * self.snow[i]).max(0.0);
                    let have = at(&self.dust, a, b);
                    d2[i] = (have + (blow - have).max(0.0) * (hours * 2.6).min(1.0)) * (1.0 - (0.42 + 4.0 * self.rain[i]) * hours).max(0.0);
                }
            }
        }
        self.dust = d2;
        for z in 0..N {
            for x in 0..N {
                let i = z * N + x;
                let sea = self.sea[i];
                // the sea keeps its temper; land swings with sun and season
                let swing = (11.5 - self.base[i] * 0.20) * (1.0 - 0.45 * sea);
                let ground = self.base[i] + warm * swing + (sun * 9.0 - 3.6) * (1.0 - 0.8 * sea) * (1.0 - 0.55 * c2[i]) - self.snow[i].min(1.0) * 1.2;
                t2[i] += (ground - t2[i]) * (0.10 * hours * 10.0).min(0.5) * 0.42;
                let (xm, xp) = (x.saturating_sub(1), (x + 1).min(N - 1));
                let (zm, zp) = (z.saturating_sub(1), (z + 1).min(N - 1));
                let slope = Vec2::new(self.height[z * N + xp] - self.height[z * N + xm], self.height[zp * N + x] - self.height[zm * N + x]);
                let lift = self.wind[i].dot(slope) * 0.0011;
                // a front is where air has become much colder or warmer than its neighbours should be
                let an = |j: usize| self.temp[j] - self.base[j];
                let grad = Vec2::new(an(z * N + xp) - an(z * N + xm), an(zp * N + x) - an(zm * N + x)).length();
                self.front[i] = (self.front[i] * 0.8 + grad * 0.2).min(12.0);
                let low = -g(x + 1, z + 1);
                let holds = hold(t2[i]);
                let evap = (0.070 * sea + 0.034 * self.wet[i] + 0.0115) * (0.4 + 0.6 * sun) * hours * holds * 9.0;
                v2[i] += evap * (1.0 - v2[i] / holds).max(0.0);
                let cap = holds * (0.80 - lift.clamp(-0.18, 0.34) - low * 0.62 - (self.front[i] - 2.5).max(0.0) * 0.035).clamp(0.18, 1.25);
                let extra = v2[i] - cap;
                if extra > 0.0 {
                    let k = extra * (0.55 * hours * 5.0).min(0.6);
                    v2[i] -= k;
                    c2[i] += k * 5.2 / (0.35 + holds);
                } else {
                    c2[i] += extra * hours * 1.6;
                }
                c2[i] = c2[i].clamp(0.0, 2.2);
                let fall = ((c2[i] - 0.70) * 1.75).max(0.0);
                self.rain[i] = (self.rain[i] * 0.45 + fall * 0.55).min(1.2);
                c2[i] -= self.rain[i] * hours * 0.62;
                c2[i] = (c2[i] * (1.0 - 0.085 * hours)).max(0.0);
                let r = self.rain[i];
                if r > 0.05 {
                    if t2[i] < 0.8 {
                        self.snow[i] = (self.snow[i] + r * hours * 0.34).min(1.6);
                    } else {
                        self.wet[i] = (self.wet[i] + r * hours * 2.2).min(1.0);
                        self.snow[i] = (self.snow[i] - r * hours * 0.12).max(0.0);
                    }
                }
                if t2[i] > 0.8 {
                    let m = (t2[i] - 0.8) * 0.022 * hours * (0.6 + sun);
                    if self.snow[i] > 0.0 {
                        self.wet[i] = (self.wet[i] + m * 0.6).min(0.8);
                    }
                    self.snow[i] = (self.snow[i] - m).max(0.0);
                }
                self.wet[i] *= 1.0 - (0.30 + 0.5 * sun + self.wind[i].length() * 0.02) * hours;
            }
        }
        self.temp = t2;
        self.vapour = v2;
        self.cloud = c2;
    }

    /// What the wind does in its worst moments: before a front it comes in blows.
    pub fn gust(&self, i: usize) -> f32 {
        self.wind[i].length() + self.front[i] * 0.8
    }

    pub fn at(&self, x: f32, y: f32, z: f32, c: &Clock) -> Local {
        let (u, v) = ((x / self.wide - 0.5).clamp(0.0, N as f32 - 1.001), (z / self.wide - 0.5).clamp(0.0, N as f32 - 1.001));
        let (ix, iz) = (u as usize, v as usize);
        let (fx, fz) = (u - ix as f32, v - iz as f32);
        let w = [(ix, iz, (1.0 - fx) * (1.0 - fz)), (ix + 1, iz, fx * (1.0 - fz)), (ix, iz + 1, (1.0 - fx) * fz), (ix + 1, iz + 1, fx * fz)];
        let s = |f: &[f32]| w.iter().map(|(a, b, k)| f[b.min(&(N - 1)) * N + a.min(&(N - 1))] * k).sum::<f32>();
        let wind = w.iter().map(|(a, b, k)| self.wind[b.min(&(N - 1)) * N + a.min(&(N - 1))] * *k).sum::<Vec2>();
        // thinner air is colder
        let temp = s(&self.temp) - (y - s(&self.height)) * 0.05;
        let humid = (s(&self.vapour) / hold(temp)).clamp(0.0, 1.0);
        let rain = s(&self.rain).min(1.0);
        let cloud = s(&self.cloud).min(1.0);
        let front = s(&self.front);
        // (the ground under one's own feet has a say in it: sand stays where there is sand)
        let dust = if self.dust.len() == N * N { (s(&self.dust) * 1.35 * (0.25 + 0.75 * (s(&self.loose) * 1.6).min(1.0))).clamp(0.0, 1.0) } else { 0.0 };
        let h = c.hour();
        let dawn = (1.0 - ((h - 6.0).abs() / 3.4)).max(0.0);
        let calm = (1.0 - wind.length() / 9.0).max(0.0);
        Local {
            temp,
            humid,
            cloud,
            rain: if rain < 0.05 { 0.0 } else { rain },
            snowing: temp < 0.8,
            wind,
            fog: ((humid - 0.62) * 2.4).clamp(0.0, 1.0) * calm * (0.18 + dawn),
            thunder: ((rain - 0.42) * 2.2).clamp(0.0, 1.0) * ((temp - 9.0) / 9.0).clamp(0.0, 1.0) * (0.5 + 0.12 * front).min(1.0),
            snow: s(&self.snow) + ((y - 128.0) * 0.012).max(0.0) * (self.base[iz * N + ix] < 12.0) as u8 as f32,
            wet: s(&self.wet),
            front,
            dust,
            ash: self.ash(x, z, wind, rain, c.t),
        }
    }

    /// Ash comes down on the slopes themselves, and in a long plume to leeward, thicker on some days
    /// than on others.
    fn ash(&self, x: f32, z: f32, wind: Vec2, rain: f32, t: f64) -> f32 {
        let mut most = 0.0f32;
        for (k, v) in self.vents.iter().enumerate() {
            let (d, w) = (Vec2::new(x - v[0], z - v[1]), wind.normalize_or(Vec2::X));
            let far = d.length() / v[2];
            if far > 5.0 {
                continue;
            }
            let near = 1.0 - ((far - 0.45) / 0.65).clamp(0.0, 1.0);
            let (along, across) = (d.dot(w) / v[2], (d.x * w.y - d.y * w.x).abs() / v[2]);
            let plume = if along > 0.0 { (1.0 - along / 5.0).max(0.0) * (1.0 - across / (0.30 + 0.20 * along)).max(0.0) } else { 0.0 };
            let breath = (0.62 + 0.9 * fbm3(self.seed ^ 0xF1, k as f32 * 7.7, (t / DAY) as f32 * 1.4, 0.5, 2)).clamp(0.15, 1.0);
            most = most.max(near.max(plume * 0.8) * breath);
        }
        (most * (1.0 - 0.7 * rain)).clamp(0.0, 1.0)
    }

    /// The lying snow by itself, for whoever draws it.
    pub fn drifts(&self) -> Drifts {
        Drifts { snow: self.snow.clone(), mild: self.base.iter().map(|b| *b >= 12.0).collect(), wide: self.wide }
    }

    /// Snow, wetness, cloud and rain, four numbers to a cell, for shaders.
    pub fn picture(&self) -> Vec<f32> {
        (0..N * N).flat_map(|i| [self.snow[i] * 1.4, self.wet[i], self.cloud[i], self.rain[i]]).map(|v| v.clamp(0.0, 1.0)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_year_of_weather() {
        let m = Map::generate(5);
        let mut w = Weather::new(&m);
        let mut c = Clock::new(600, 4);
        w.spin_up(&c);
        let t0 = std::time::Instant::now();
        let mut tally = std::collections::BTreeMap::new();
        let (mut hot, mut cold) = (f32::MIN, f32::MAX);
        let (mut summer, mut winter) = ((0.0, 0), (0.0, 0));
        // a spot in each quarter of the land
        let spots: Vec<(f32, f32)> = [(0.3, 0.3), (0.6, 0.35), (0.35, 0.65), (0.6, 0.7), (0.5, 0.5), (0.7, 0.25)].iter().map(|(a, b)| (a * m.metres(), b * m.metres())).collect();
        let mut changes = 0;
        let mut last = vec![""; spots.len()];
        // five days out of the middle of each season
        for h in 0..20 * 24 {
            c.t += if h % 120 == 0 { DAY * 7.0 } else { HOUR };
            w.advance(&c);
            for (k, (x, z)) in spots.iter().enumerate() {
                let l = w.at(*x, 80.0, *z, &c);
                assert!(l.temp.is_finite() && l.wind.is_finite());
                hot = hot.max(l.temp);
                cold = cold.min(l.temp);
                *tally.entry(l.describe()).or_insert(0) += 1;
                if l.describe() != last[k] {
                    changes += 1;
                    last[k] = l.describe();
                }
                let s = c.season();
                if (0.5..1.5).contains(&s) { summer.0 += l.temp; summer.1 += 1; }
                if (2.5..3.5).contains(&s) { winter.0 += l.temp; winter.1 += 1; }
            }
        }
        let n = (20 * 24 * spots.len()) as f32;
        eprintln!("four seasons in {:.0} ms, {cold:.0}..{hot:.0} C, summer {:.1} winter {:.1}, {} changes", t0.elapsed().as_secs_f32() * 1e3, summer.0 / summer.1 as f32, winter.0 / winter.1 as f32, changes);
        for (k, v) in &tally {
            eprintln!("  {k:14} {:.1}%", *v as f32 / n * 100.0);
        }
        assert!(summer.0 / summer.1 as f32 > winter.0 / winter.1 as f32 + 8.0);
        let wetd: f32 = tally.iter().filter(|(k, _)| ["rain", "drizzle", "downpour", "thunderstorm", "heavy snow", "light snow", "blizzard"].contains(*k)).map(|(_, v)| *v as f32).sum::<f32>() / n;
        assert!((0.08..0.40).contains(&wetd), "it falls {:.0}% of the time", wetd * 100.0);
        assert!(tally.contains_key("clear") && tally["clear"] as f32 / n > 0.2);
    }

    #[test]
    fn sand_goes_with_a_gale_and_ash_with_a_fire() {
        let m = Map::generate(5);
        let mut w = Weather::new(&m);
        let mut c = Clock::new(600, 4);
        w.spin_up(&c);
        let place = |b: Biome| (0..m.cells()).filter(|i| m.biome[*i] == b as u8).map(|i| { let (x, z) = m.xz(i); (x as f32 * 32.0 + 16.0, z as f32 * 32.0 + 16.0) }).step_by(97).take(60).collect::<Vec<_>>();
        let (sand, green) = (place(Biome::Desert), place(Biome::Oakwood));
        assert!(sand.len() > 10 && green.len() > 10);
        let (mut storms, mut hours, mut worst) = (0, 0, 0.0f32);
        for h in 0..30 * 24 {
            c.t += if h % 120 == 0 { DAY * 6.0 } else { HOUR };
            w.advance(&c);
            for (x, z) in &sand {
                let l = w.at(*x, 80.0, *z, &c);
                storms += (l.dust > 0.45) as u32;
                hours += 1;
                worst = worst.max(l.dust);
                assert!(l.dust.is_finite() && (0.0..=1.0).contains(&l.dust));
            }
            for (x, z) in &green {
                assert!(w.at(*x, 80.0, *z, &c).dust < 0.45, "a sandstorm in an oak wood");
            }
        }
        eprintln!("sand flies {:.1}% of the time in the desert, at worst {worst:.2}", storms as f32 / hours as f32 * 100.0);
        assert!(worst > 0.6 && storms > 0 && (storms as f32) < hours as f32 * 0.15);
        // under a burning mountain ash falls; a day's ride off it does not
        let v = m.vents.first().expect("there is always a mountain with a fire in it");
        let over = (0..48).map(|h| w.at(v.x + v.foot * 0.3, 150.0, v.z, &Clock { t: c.t + h as f64 * HOUR, ..c }).ash).fold(0.0f32, f32::max);
        assert!(over > 0.35, "{over}");
        let far = m.vents.iter().fold((v.x, v.z), |a, _| a);
        let off = [(-1.0f32, -1.0f32), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)].iter().map(|(a, b)| (far.0 + a * v.foot * 9.0, far.1 + b * v.foot * 9.0)).find(|(x, z)| m.vents.iter().all(|u| (u.x - x).hypot(u.z - z) > u.foot * 5.5)).expect("somewhere clear of all of them");
        assert_eq!(w.at(off.0, 80.0, off.1, &c).ash, 0.0);
        // one that was put away without any of it is made good
        let mut t = serde_json::to_value(&w).unwrap();
        for k in ["loose", "dust", "vents"] {
            t.as_object_mut().unwrap().remove(k);
        }
        let mut old: Weather = serde_json::from_value(t).unwrap();
        assert!(old.whole() && old.at(sand[0].0, 80.0, sand[0].1, &c).dust == 0.0);
        old.mend(&m);
        old.advance(&Clock { t: c.t + DAY, ..c });
        assert!(old.loose == w.loose && old.dust.len() == N * N);
    }
}
