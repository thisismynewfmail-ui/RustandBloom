//! Under the ground: where the rock is hollow, and what has made itself at home there.
//!
//! Tunnels are the crossing of two sheets of noise, with rare halls low down; the great caverns are
//! landmarks (`wonders.rs`). Every few hundred metres the dark has another character: dripstone,
//! glowing moss, crystal, ice under the cold country, fire near the mountains that have it, and flesh
//! wherever the Blight stands overhead.

use super::block::*;
use super::map::*;
use super::wonders::Dig;
use crate::noise::*;
use crate::rng::hash01;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Under { Plain, Drip, Glow, Crystal, Ice, Flesh, Fire, Bone }
impl Under {
    /// What fills the lowest part of a hall.
    pub fn pool(self) -> State {
        match self {
            Under::Fire => LAVA,
            Under::Flesh => ICHOR,
            Under::Ice => PACKED_ICE,
            _ => WATER,
        }
    }
    pub fn of_hall(b: Biome, temp: f32, seed: u64) -> Under {
        match b {
            Biome::Blight => Under::Flesh,
            Biome::Volcanic => Under::Fire,
            Biome::BoneWaste => Under::Bone,
            _ if temp < 0.17 => Under::Ice,
            _ => [Under::Glow, Under::Drip, Under::Glow, Under::Crystal][(seed >> 5) as usize % 4],
        }
    }
}

/// The character of the dark under one spot.
fn here(m: &Map, x: i32, y: i32, z: i32) -> Under {
    let s = m.seed as u32;
    let b = m.biome_at(x as f32, z as f32);
    if b == Biome::Blight {
        return Under::Flesh;
    }
    if y < 13 || m.vents.iter().any(|v| (v.x - x as f32).hypot(v.z - z as f32) < v.foot * 0.5) {
        return Under::Fire;
    }
    let (fx, fz) = (x as f32, z as f32);
    let k = worley2(s ^ 95, fx * 0.0062 + 0.4 * perlin2(s ^ 96, fx * 0.02, fz * 0.02), fz * 0.0062).2 % 100;
    if m.linear(&m.temp, fx, fz) < 0.17 {
        return if k < 70 { Under::Ice } else { Under::Plain };
    }
    if b == Biome::BoneWaste && k < 60 {
        return Under::Bone;
    }
    match k { 0..=33 => Under::Drip, 34..=57 => Under::Glow, 58..=68 => Under::Crystal, _ => Under::Plain }
}

/// Coarse 3-D noise, interpolated: a cave system for the price of a few samples.
pub struct Caves {
    a: Vec<f32>,
    b: Vec<f32>,
    hall: Vec<f32>,
    mouth: Vec<f32>,
    ny: usize,
    /// half the width of the sheets whose crossing is open, and from where on a hall is one
    thin: f32,
    vast: f32,
}
const XZ: usize = 9;
/// Half the width of the sheets whose crossing is open.
const THIN: f32 = 0.0085;
impl Caves {
    /// `much`: how much of the rock is hollow, beside what is usual.
    pub fn new(s: u32, ox: i32, oz: i32, top: i32, much: f32) -> Caves {
        let ny = (top / 4 + 2) as usize;
        let n = XZ * XZ * ny;
        let mut c = Caves { a: Vec::with_capacity(n), b: Vec::with_capacity(n), hall: Vec::with_capacity(n), mouth: vec![], ny, thin: THIN * much, vast: if much > 0.0 { 0.44 - 0.14 * (much - 1.0) } else { 9.0 } };
        for y in 0..ny {
            for z in 0..XZ {
                for x in 0..XZ {
                    let (px, py, pz) = ((ox + x as i32 * 4) as f32, y as f32 * 4.0, (oz + z as i32 * 4) as f32);
                    c.a.push(perlin3(s ^ 91, px * 0.021, py * 0.034, pz * 0.021));
                    c.b.push(perlin3(s ^ 92, px * 0.021, py * 0.034, pz * 0.021));
                    c.hall.push(if y * 4 < 60 { fbm3(s ^ 93, px * 0.012, py * 0.024, pz * 0.012, 2) } else { 0.0 });
                }
            }
        }
        for z in 0..XZ {
            for x in 0..XZ {
                c.mouth.push(perlin2(s ^ 94, (ox + x as i32 * 4) as f32 * 0.018, (oz + z as i32 * 4) as f32 * 0.018));
            }
        }
        c
    }
    /// Which four-metre cubes of rock could be open at all. Most cannot, and are never asked again.
    pub fn maybe(&self, cx: usize, cy: usize, cz: usize) -> bool {
        let cy = cy.min(self.ny - 2);
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for k in 0..8 {
            let i = ((cy + (k >> 2)) * XZ + cz + (k >> 1 & 1)) * XZ + cx + (k & 1);
            for (j, f) in [&self.a, &self.b, &self.hall].into_iter().enumerate() {
                (lo[j], hi[j]) = (lo[j].min(f[i]), hi[j].max(f[i]));
            }
        }
        let w = self.thin.sqrt();
        lo[0] < w && hi[0] > -w && lo[1] < w && hi[1] > -w || hi[2] > self.vast
    }
    fn tri(&self, f: &[f32], x: i32, y: i32, z: i32) -> f32 {
        let (ix, iy, iz) = ((x / 4) as usize, ((y / 4) as usize).min(self.ny - 2), (z / 4) as usize);
        let (fx, fy, fz) = ((x % 4) as f32 / 4.0, (y as f32 / 4.0 - iy as f32).min(1.0), (z % 4) as f32 / 4.0);
        let g = |a: usize, b: usize, c: usize| f[((iy + b) * XZ + iz + c) * XZ + ix + a];
        let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
        l(
            l(l(g(0, 0, 0), g(1, 0, 0), fx), l(g(0, 0, 1), g(1, 0, 1), fx), fz),
            l(l(g(0, 1, 0), g(1, 1, 0), fx), l(g(0, 1, 1), g(1, 1, 1), fx), fz),
            fy,
        )
    }
    pub fn open(&self, x: i32, y: i32, z: i32) -> bool {
        let (a, b) = (self.tri(&self.a, x, y, z), self.tri(&self.b, x, y, z));
        if a * a + b * b < self.thin {
            return true;
        }
        y < 52 && self.tri(&self.hall, x, y, z) > self.vast
    }
    /// May a cave break the surface here?
    pub fn mouth(&self, x: i32, z: i32) -> bool {
        self.mouth[(z / 4) as usize * XZ + (x / 4) as usize] > 0.36
    }
}

/// Might a cave come out at the top just here, at the height of the ground? The same answer as `Caves` gives (`mouth` and `open`), for one spot, without working out
/// the whole column: whoever plants something wants to know whether there will be ground under it. (Under a steep bank and beside water none does come out, and this
/// does not know of that.)
pub fn breaks_out(s: u32, x: i32, y: i32, z: i32, much: f32) -> bool {
    let (bx, by, bz) = (x & !3, y & !3, z & !3);
    if perlin2(s ^ 94, bx as f32 * 0.018, bz as f32 * 0.018) <= 0.36 {
        return false;
    }
    let (fx, fy, fz) = ((x & 3) as f32 / 4.0, (y & 3) as f32 / 4.0, (z & 3) as f32 / 4.0);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let sheet = |k: u32| {
        let g = |a: i32, b: i32, c: i32| perlin3(s ^ k, (bx + a * 4) as f32 * 0.021, (by + b * 4) as f32 * 0.034, (bz + c * 4) as f32 * 0.021);
        let level = |b: i32| l(l(g(0, b, 0), g(1, b, 0), fx), l(g(0, b, 1), g(1, b, 1), fx), fz);
        l(level(0), level(1), fy)
    };
    let (a, b) = (sheet(91), sheet(92));
    a * a + b * b < THIN * much
}

/// Dress every floor and ceiling below the ground. `hm` is the lie of the land, one wider each way.
pub fn furnish(m: &Map, d: &mut Dig, hm: &[[(i32, i32); 34]; 34]) {
    let (ox, oz) = (d.ox, d.oz);
    // one character to a four-metre cube, asked for only where there is a hollow to dress
    let mut known: rustc_hash::FxHashMap<(i32, i32, i32), Under> = Default::default();
    for z in oz..oz + 32 {
        for x in ox..ox + 32 {
            let h = hm[(z - oz) as usize + 1][(x - ox) as usize + 1].0;
            let mut y = 3;
            while y < h - 5 {
                if d.get(x, y, z) != AIR {
                    y += 1;
                    continue;
                }
                // a gap: from its floor to its roof
                let foot = y;
                while y < h && d.get(x, y, z) == AIR {
                    y += 1;
                }
                if y >= h {
                    break;
                }
                let head = y - 1;
                let tall = head - foot + 1;
                let u = *known.entry((x >> 2, foot >> 3, z >> 2)).or_insert_with(|| here(m, x, foot, z));
                let floor = d.get(x, foot - 1, z);
                let j = |k: i64| hash01(m.seed ^ 0xCA7E, &[x as i64, foot as i64, z as i64, k]);
                let rocky = |s: State| fast()[id(s) as usize].flags & f::ROCK != 0;
                let (a, b, c) = (j(0), j(1), j(2));
                match u {
                    Under::Plain => {
                        if rocky(floor) && a < 0.10 {
                            d.put(x, foot - 1, z, GRAVEL);
                        } else if rocky(floor) && a < 0.13 && tall > 2 {
                            d.put(x, foot, z, if b < 0.6 { MUSHROOM_BROWN } else { MUSHROOM });
                        }
                    }
                    Under::Drip => {
                        if rocky(floor) && a < 0.45 {
                            d.put(x, foot - 1, z, DRIPSTONE);
                        }
                        if b < 0.45 {
                            d.put(x, head + 1, z, DRIPSTONE);
                        }
                        // a drop at a time, for as long as it takes to meet in the middle
                        let near = perlin2(m.seed as u32 ^ 97, x as f32 * 0.21, z as f32 * 0.21) > 0.05;
                        if near && c < 0.16 && tall >= 3 {
                            let n = 1 + (j(3) * (tall as f32 * 0.55).min(6.0)) as i32;
                            for k in 0..n {
                                d.put(x, head - k, z, if k + 1 == n { st(DRIPSTONE, shape::THIN) } else if k + 2 == n { st(DRIPSTONE, shape::POST) } else { DRIPSTONE });
                            }
                            if j(4) < 0.6 && n < tall - 1 {
                                let up = 1 + (j(5) * (tall - n - 1).min(4) as f32) as i32;
                                for k in 0..up {
                                    d.put(x, foot + k, z, if k + 1 == up { st(DRIPSTONE, shape::THIN) } else { DRIPSTONE });
                                }
                            }
                        }
                    }
                    Under::Glow => {
                        if rocky(floor) {
                            d.put(x, foot - 1, z, if a < 0.42 { GLOW_MOSS } else if a < 0.72 { MOSS } else { MYCELIUM });
                            if tall > 1 {
                                let v = if b < 0.05 { GLOWCAP } else if b < 0.09 { MUSHROOM_BROWN } else if b < 0.16 { FERN } else { AIR };
                                if v != AIR {
                                    d.put(x, foot, z, v);
                                }
                            }
                            if tall >= 8 && c < 0.006 {
                                toadstool(d, x, foot, z, (tall - 3).min(4 + (j(6) * 7.0) as i32), if j(7) < 0.7 { SHROOM_BLUE } else { SHROOM_RED });
                            }
                        }
                        if c > 0.90 && tall > 3 {
                            for k in 0..1 + (j(3) * (tall as f32 * 0.6).min(7.0)) as i32 {
                                d.put(x, head - k, z, GLOW_VINE);
                            }
                        }
                        if j(8) < 0.24 {
                            d.put(x, head + 1, z, MOSS_ROCK);
                        }
                    }
                    Under::Crystal => {
                        let of = if (x.div_euclid(64) + z.div_euclid(64)) & 1 == 0 { CRYSTAL_BLUE } else { CRYSTAL_GREEN };
                        let near = perlin2(m.seed as u32 ^ 98, x as f32 * 0.17, z as f32 * 0.17);
                        if near > 0.22 && rocky(floor) {
                            d.put(x, foot - 1, z, if a < 0.5 { of } else { SLATE_ROCK });
                            if b < 0.20 && tall > 2 {
                                let n = 1 + (j(3) * (tall as f32 * 0.5).min(4.0)) as i32;
                                for k in 0..n {
                                    d.put(x, foot + k, z, if k + 1 == n { st(of, shape::THIN) } else { of });
                                }
                            }
                        }
                        if near < -0.24 && c < 0.24 && tall > 2 {
                            let n = 1 + (j(4) * (tall as f32 * 0.4).min(3.0)) as i32;
                            for k in 0..n {
                                d.put(x, head - k, z, if k + 1 == n { st(of, shape::THIN) } else { of });
                            }
                        }
                    }
                    Under::Ice => {
                        if rocky(floor) {
                            d.put(x, foot - 1, z, if a < 0.4 { PACKED_ICE } else if a < 0.7 { GLACIER } else { SNOW });
                        }
                        d.put(x, head + 1, z, if b < 0.5 { GLACIER } else { PACKED_ICE });
                        if c < 0.18 && tall > 3 {
                            let n = 1 + (j(3) * 4.0) as i32;
                            for k in 0..n.min(tall - 2) {
                                d.put(x, head - k, z, st(PACKED_ICE, if k + 1 == n { shape::THIN } else { shape::POST }));
                            }
                        }
                    }
                    Under::Flesh => {
                        d.put(x, foot - 1, z, if a < 0.5 { BIO_FLESH } else if a < 0.8 { BIO_SINEW } else { BIO_VEIN });
                        d.put(x, head + 1, z, if b < 0.6 { BIO_FLESH } else { BIO_VEIN });
                        if c < 0.05 && tall > 2 {
                            d.put(x, head, z, st(BIO_SINEW, shape::THIN));
                            d.put(x, head - 1, z, if j(3) < 0.6 { BIO_SAC } else { BIO_EYE });
                        } else if c > 0.965 {
                            d.put(x, foot, z, if j(4) < 0.5 { BONE_FLOWER } else { EYE_STALK });
                        } else if c > 0.955 {
                            d.put(x, foot, z, SKULLS);
                        }
                    }
                    Under::Fire => {
                        if rocky(floor) {
                            let vein = perlin2(m.seed as u32 ^ 99, x as f32 * 0.14, z as f32 * 0.14).abs();
                            d.put(x, foot - 1, z, if vein < 0.05 { MAGMA } else if a < 0.65 { BASALT } else { OBSIDIAN });
                        }
                        if b < 0.7 {
                            d.put(x, head + 1, z, BASALT);
                        }
                    }
                    Under::Bone => {
                        if rocky(floor) && a < 0.35 {
                            d.put(x, foot - 1, z, CRACKED_EARTH);
                        }
                        if c < 0.02 && tall > 2 {
                            d.put(x, foot, z, if b < 0.4 { SKULLS } else { BIO_BONE });
                        } else if c > 0.985 && tall > 3 {
                            for k in 0..tall {
                                d.put(x, foot + k, z, st(BIO_BONE, shape::POST));
                            }
                        }
                    }
                }
            }
        }
    }
}

fn toadstool(d: &mut Dig, x: i32, y: i32, z: i32, h: i32, cap: Id) {
    for k in 0..h {
        d.put(x, y + k, z, SHROOM_STEM);
    }
    for c in -2..=2i32 {
        for a in -2..=2i32 {
            let l = a.abs().max(c.abs());
            if a.abs() + c.abs() < 4 && matches!(d.get(x + a, y + h - (l == 2) as i32, z + c), AIR | GLOW_VINE) {
                d.put(x + a, y + h - (l == 2) as i32, z + c, cap);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever asks about one spot hears the same as whoever works out the whole column.
    #[test]
    fn one_spot_or_a_whole_column() {
        let (mut open, mut all) = (0, 0);
        for c in 0..260 {
            let (ox, oz, much) = (32 * (c * 37 % 400), 32 * (c * 53 % 400), [1.0, 1.0, 1.6, 0.0][c as usize % 4]);
            let caves = Caves::new(5, ox, oz, 110, much);
            for (x, z) in (0..32).flat_map(|z| (0..32).map(move |x| (x, z))) {
                for y in [63, 70, 77, 84, 110] {
                    let (a, b) = (caves.mouth(x, z) && caves.open(x, y, z), breaks_out(5, ox + x, y, oz + z, much));
                    assert_eq!(a, b, "at {x} {y} {z} of {ox} {oz}");
                    (open, all) = (open + a as u32, all + 1);
                }
            }
        }
        assert!(open > 50, "{open} of {all}: too few to say anything");
    }
}
