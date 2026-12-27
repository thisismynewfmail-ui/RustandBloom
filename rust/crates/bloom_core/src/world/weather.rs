//! Weather over the whole continent on a 64x64 grid, half a kilometre to a cell.
//!
//! Pressure systems drift east and set the wind. The wind carries heat and moisture;
//! moisture rises off the sea and wet ground, and falls again where air is lifted by
//! mountains, squeezed along fronts, or cooled past what it can hold.

use super::map::{Map, MAP, SEA, SIZE};
use crate::noise::fbm3;
use crate::time::*;
use glam::Vec2;
use serde::{Deserialize, Serialize};

pub const N: usize = 64;
/// metres to a cell
const M: f32 = SIZE / N as f32;
const STEP: f64 = 6.0; // in-game minutes between updates

#[derive(Clone, Serialize, Deserialize)]
pub struct Weather {
    seed: u32,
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
}
impl Local {
    pub fn describe(&self) -> &'static str {
        let w = self.wind.length();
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
}
impl Drifts {
    /// The same everywhere.
    pub fn even(snow: f32) -> Drifts {
        Drifts { snow: vec![snow; N * N], mild: vec![true; N * N] }
    }
    /// In steps of about a sixteenth of a block.
    pub fn at(&self, x: f32, y: f32, z: f32) -> u8 {
        if self.snow.is_empty() {
            return 0;
        }
        let (u, v) = ((x / M - 0.5).clamp(0.0, N as f32 - 1.001), (z / M - 0.5).clamp(0.0, N as f32 - 1.001));
        let (ix, iz) = (u as usize, v as usize);
        let (fx, fz) = (u - ix as f32, v - iz as f32);
        let q = |a: usize, b: usize| self.snow[(iz + b) * N + ix + a];
        let s = (q(0, 0) * (1.0 - fx) + q(1, 0) * fx) * (1.0 - fz) + (q(0, 1) * (1.0 - fx) + q(1, 1) * fx) * fz;
        let high = if self.mild[iz * N + ix] { 0.0 } else { ((y - 128.0) * 0.012).max(0.0) };
        ((s + high) * 7.0).clamp(0.0, 9.0) as u8
    }
}

fn hold(t: f32) -> f32 {
    // moisture air can carry, roughly doubling every eleven degrees
    0.30 * 2f32.powf((t - 8.0) / 13.0)
}

/// Climate fraction to degrees.
pub fn celsius(t: f32) -> f32 {
    -15.0 + t * 46.0
}

impl Weather {
    pub fn new(map: &Map) -> Weather {
        let k = MAP as usize / N;
        let avg = |f: &dyn Fn(usize) -> f32| -> Vec<f32> {
            (0..N * N)
                .map(|i| {
                    let (x, z) = (i % N * k, i / N * k);
                    let mut s = 0.0;
                    for b in 0..k {
                        for a in 0..k {
                            s += f((z + b) * MAP as usize + x + a);
                        }
                    }
                    s / (k * k) as f32
                })
                .collect()
        };
        let base = avg(&|i| celsius(map.temp[i]));
        let height = avg(&|i| map.h[i].max(SEA));
        let sea = avg(&|i| (map.h[i] <= SEA || map.lake[i] > 0.0) as u8 as f32);
        let n = N * N;
        let mut w = Weather {
            seed: map.seed as u32 ^ 0xA1B, temp: base.clone(), vapour: base.iter().map(|t| hold(*t) * 0.55).collect(),
            base, height, sea, cloud: vec![0.1; n], rain: vec![0.0; n], front: vec![0.0; n], wind: vec![Vec2::X; n], snow: vec![0.0; n],
            wet: vec![0.0; n], last: 0.0,
        };
        for i in 0..n {
            w.snow[i] = ((2.0 - w.base[i]) * 0.06).clamp(0.0, 0.8);
        }
        w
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
        let p = |x: f32, z: f32| {
            // systems a few kilometres across, crossing the map in about two days
            fbm3(self.seed, x * 0.055 - day * 1.05, z * 0.055 + day * 0.12, day * 0.35, 3)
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
                let (dx, dz) = (g(x + 2, z + 1) - g(x, z + 1), g(x + 1, z + 2) - g(x + 1, z));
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
        for z in 0..N {
            for x in 0..N {
                let i = z * N + x;
                // metres per second to cells per step, sped up to match the short year
                let k = self.wind[i] * hours * 0.62;
                let (a, b) = (x as f32 - k.x, z as f32 - k.y);
                t2[i] = at(&self.temp, a, b);
                v2[i] = at(&self.vapour, a, b);
                c2[i] = at(&self.cloud, a, b);
            }
        }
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

    pub fn at(&self, x: f32, y: f32, z: f32, c: &Clock) -> Local {
        let (u, v) = ((x / M - 0.5).clamp(0.0, N as f32 - 1.001), (z / M - 0.5).clamp(0.0, N as f32 - 1.001));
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
        }
    }

    /// The lying snow by itself, for whoever draws it.
    pub fn drifts(&self) -> Drifts {
        Drifts { snow: self.snow.clone(), mild: self.base.iter().map(|b| *b >= 12.0).collect() }
    }

    /// Snow, wetness, cloud and rain as an RGBA picture for shaders and the map screen.
    pub fn picture(&self) -> Vec<u8> {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
        (0..N * N).flat_map(|i| [q(self.snow[i] * 1.4), q(self.wet[i]), q(self.cloud[i]), q(self.rain[i])]).collect()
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
        let spots: Vec<(f32, f32)> = [(0.3, 0.3), (0.6, 0.35), (0.35, 0.65), (0.6, 0.7), (0.5, 0.5), (0.7, 0.25)].iter().map(|(a, b)| (a * SIZE, b * SIZE)).collect();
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
}
