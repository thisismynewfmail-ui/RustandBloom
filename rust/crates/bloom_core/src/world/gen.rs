//! Fills columns: rock, water, caves, ore, then whatever grows or was built.

use super::block::*;
use super::chunk::*;
use super::deep::{self, Caves};
use super::flora;
use super::map::*;
use super::wonders::{self, Dig};
use crate::noise::*;
use crate::rng::{hash, hash01, Rng};
use std::sync::Arc;

/// Anything that reshapes the ground or builds on it: towns, roads, ruins.
pub trait Overlay: Send + Sync {
    /// Wanted ground height here and how strongly, 0..1.
    fn grade(&self, x: f32, z: f32) -> Option<(f32, f32)>;
    /// Keep trees and tall grass off this spot?
    fn cleared(&self, x: i32, z: i32) -> bool;
    /// Has somebody cut down the tree that was rooted in this cell of the lattice?
    fn felled(&self, _gx: i32, _gz: i32) -> bool {
        false
    }
    /// Write blocks and props into a finished column.
    fn stamp(&self, col: &mut Column, ground: &dyn Fn(i32, i32) -> i32);
    /// Simplified masses for the horizon, inside a rectangle of world metres.
    fn skyline(&self, x0: f32, z0: f32, x1: f32, z1: f32, detail: u8, out: &mut Vec<super::far::Mass>);
    /// Paved or tilled ground as seen from afar.
    fn paint(&self, x: f32, z: f32) -> Option<State>;
}

/// Trees stand one to a cell of this many metres.
pub const LATTICE: i32 = 5;
/// Which cell that is, and the tree in it, block by block.
pub type Rooted = ((i32, i32), Vec<([i32; 3], State)>);

pub struct Generator {
    pub map: Arc<Map>,
    pub over: Option<Arc<dyn Overlay>>,
}

/// What the ground is made of a long way down.
#[derive(Clone, Copy, PartialEq)]
enum Rock { Laid, Pressed, Poured, Painted, Chalk }

type Lie = [[(i32, i32); 34]; 34];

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

    fn rock(&self, wx: i32, wz: i32, b: Biome) -> Rock {
        let m = &self.map;
        let (x, z) = (wx as f32, wz as f32);
        if m.linear(&m.mesa, x, z) > 0.12 || matches!(b, Biome::Badlands | Biome::BoneWaste) {
            Rock::Painted
        } else if b == Biome::Volcanic {
            Rock::Poured
        } else if m.linear(&m.cliff, x, z) > 0.35 && m.linear(&m.h, x, z) < SEA + 34.0 && perlin2(m.seed as u32 ^ 101, x * 0.0016, z * 0.0016) > -0.1 {
            Rock::Chalk
        } else if m.linear(&m.rough, x, z) > 0.40 {
            Rock::Pressed
        } else {
            Rock::Laid
        }
    }
    /// One block of the deep ground; `fold` bends the layers.
    fn layer(&self, of: Rock, x: i32, y: i32, z: i32, fold: f32) -> State {
        let k = y as f32 + fold;
        if y < 6 + (fold * 0.2) as i32 || k < 22.0 {
            return DEEPSTONE;
        }
        let i = (k * 0.115).floor() as i64;
        match of {
            Rock::Painted => return if y > 44 { super::wonders::band(y, x, z, self.map.seed as u32) } else { RED_SANDSTONE },
            Rock::Poured => return match i.rem_euclid(7) { 2 => CINDER, 5 => SLATE_ROCK, _ => BASALT },
            Rock::Chalk if y > 40 => return if (k * 0.31).floor() as i64 % 11 == 0 { LIMESTONE } else { CHALK },
            _ => {}
        }
        if of == Rock::Pressed {
            match i.rem_euclid(9) { 1 | 2 => GNEISS, 4 => GRANITE, 6 | 7 => SLATE_ROCK, _ => STONE }
        } else {
            match i.rem_euclid(9) { 2 => GRANITE, 5 => LIMESTONE, 7 => CHALK, _ => STONE }
        }
    }

    /// Surface and subsoil for a column of ground.
    pub fn skin(&self, wx: i32, wz: i32, h: i32, w: i32, slope: i32, b: Biome) -> (State, State) {
        use Biome::*;
        let m = &self.map;
        let s = m.seed as u32;
        let (x, z) = (wx as f32, wz as f32);
        let j = hash01(8, &[wx as i64, wz as i64]);
        if h < w {
            let deep = w - h;
            let warm = m.linear(&m.temp, x, z);
            let n = perlin2(s ^ 102, x * 0.045, z * 0.045);
            return if b == Volcanic {
                (BASALT, BASALT)
            } else if deep > 26 {
                if n > 0.2 { (MUD, STONE) } else { (GRAVEL, STONE) }
            } else if deep > 9 {
                if warm > 0.55 && n > -0.1 { (SAND, SAND) } else if n > 0.3 { (MOSS_ROCK, STONE) } else { (GRAVEL, STONE) }
            } else if hash01(9, &[wx as i64 / 5, wz as i64 / 5]) < 0.16 {
                (CLAY, CLAY)
            } else if matches!(b, Marsh | Mangrove) {
                (MUD, MUD)
            } else if n > 0.42 {
                (GRAVEL, GRAVEL)
            } else {
                (SAND, SAND)
            };
        }
        let (t, u) = b.soil();
        let n = fbm2(s ^ 62, x * 0.052, z * 0.052, 2) + (j - 0.5) * 0.24;
        if slope >= 5 && b != Blight {
            // too steep to hold soil: whatever lies underneath shows
            let bare = match self.rock(wx, wz, b) {
                Rock::Painted => super::wonders::band(h, wx, wz, s),
                Rock::Poured => if n > 0.2 { CINDER } else { BASALT },
                Rock::Chalk => CHALK,
                r => match b {
                    Desert | SaltFlat => SANDSTONE,
                    Peaks | Glacier if slope < 8 => return (SNOW, STONE),
                    Jungle | Bamboo | Redwood | Darkwood | Marsh | Mangrove if n > -0.15 => MOSS_ROCK,
                    Peaks | Glacier | Tundra | SnowTaiga | Alpine if n > 0.1 => LICHEN_ROCK,
                    _ if n > 0.32 => MOSS_ROCK,
                    _ => if r == Rock::Pressed && n < -0.2 { SLATE_ROCK } else { STONE },
                },
            };
            return (bare, bare);
        }
        if h <= w + 1 && w > 0 && t == GRASS && j < 0.6 {
            return (if matches!(b, Marsh | Jungle) { MUD } else if n > 0.3 { GRAVEL } else { SAND }, u);
        }
        let top = match b {
            Oakwood | Birchwood | MapleWood | GoldenWood => if n > 0.24 { LITTER } else if n < -0.52 { MOSS } else { t },
            Darkwood => if n > 0.20 { PODZOL } else if n < -0.34 { MOSS } else if n < -0.24 { MYCELIUM } else { t },
            Taiga => if n > 0.20 { NEEDLES } else if n < -0.44 { PODZOL } else { t },
            Pinewood => if n > 0.34 { t } else if n < -0.46 { MOSS } else { NEEDLES },
            Redwood => if n > 0.30 { MOSS } else if n < -0.40 { PODZOL } else { NEEDLES },
            Bamboo => if n > 0.16 { t } else if n < -0.44 { MOSS } else { GRASS },
            Jungle => if n > 0.42 { PODZOL } else if n < -0.42 { MOSS } else { t },
            SnowTaiga => if n > 0.36 { SNOW } else if n < -0.50 { NEEDLES } else { t },
            Tundra => if n > 0.24 { FROST_SOIL } else if n < -0.46 { GRAVEL } else if n < -0.34 { LICHEN_ROCK } else { t },
            Steppe | OliveHills => if n > 0.48 { COARSE_DIRT } else { t },
            Savanna => if n > 0.34 { COARSE_DIRT } else if n < -0.56 { RED_SAND } else { t },
            Desert => if n > 0.56 { SANDSTONE } else if n < -0.62 { GRAVEL } else { t },
            Badlands => {
                // the top of each bench is swept clean or drifted over
                if n > 0.05 { super::wonders::band(h, wx, wz, s) } else { t }
            }
            Marsh => if n > 0.34 { PEAT } else if n < -0.34 { MOSS } else if h <= w + 1 { MUD } else { t },
            Alpine => if slope >= 3 || n > 0.16 { if j < 0.4 { LICHEN_ROCK } else { STONE } } else if n < -0.4 { GRAVEL } else { t },
            Peaks => if n < -0.5 { PACKED_ICE } else { t },
            Glacier => if n > 0.34 { GLACIER } else if n < -0.45 { PACKED_ICE } else { t },
            Heath => if n > 0.40 { PEAT } else if n < -0.52 { LICHEN_ROCK } else { t },
            SaltFlat => if n < -0.6 { SANDSTONE } else { t },
            Volcanic => {
                // cracked like a crust, wider toward the fire
                let (a, b, _) = worley2(s ^ 103, x * 0.055 + 0.3 * n, z * 0.055);
                let hot = m.vents.iter().map(|v| 1.0 - (v.x - x).hypot(v.z - z) / (v.r + 170.0)).fold(0.0f32, f32::max);
                if hot > 0.10 && b - a < 0.02 + hot * 0.07 { MAGMA } else if n > 0.22 { CINDER } else if n < -0.38 { CINDER_RED } else if n < -0.24 { BASALT } else { t }
            }
            BoneWaste => if n > 0.42 { SALT_CRUST } else if n < -0.44 { COARSE_DIRT } else { t },
            Rustfields => if n > 0.30 { CINDER_RED } else if n < -0.34 { GRAVEL } else if j > 0.985 { RUST_PLATE } else { t },
            Blight => {
                // it has veins
                let v = perlin2(s ^ 104, x * 0.061, z * 0.061).abs();
                if v < 0.035 { BIO_VEIN } else if n > 0.32 { BIO_FLESH } else if n < -0.42 { ASH } else { t }
            }
            Beach | PalmCoast => if n < -0.58 { GRAVEL } else { t },
            Mangrove => if n > 0.34 { MOSS } else { t },
            _ => if n > 0.66 { COARSE_DIRT } else { t },
        };
        (top, u)
    }

    /// The tree rooted in one cell of the five-metre lattice, if any.
    pub fn tree_in(&self, gx: i32, gz: i32) -> Option<(i32, i32, u64, Biome, flora::Tree)> {
        let s = self.map.seed;
        let k = hash(s ^ 0x7E, &[gx as i64, gz as i64]);
        let mut r = Rng::new(k);
        let (tx, tz) = (gx * LATTICE + r.int(0, LATTICE - 1), gz * LATTICE + r.int(0, LATTICE - 1));
        let b = self.map.biome_at(tx as f32, tz as f32);
        // (the high ice has its own few)
        let thick = if b == Biome::Glacier { 0.05 } else { b.trees() };
        if thick <= 0.0 || self.over.as_ref().is_some_and(|o| o.felled(gx, gz)) {
            return None;
        }
        let stand = fbm2(s as u32 ^ 82, tx as f32 * 0.017, tz as f32 * 0.017, 2) * 0.5 + 0.5;
        if !r.chance(thick * (0.35 + 1.25 * stand) * self.map.set.woods) || self.over.as_ref().is_some_and(|o| o.cleared(tx, tz)) || self.map.sight_at(tx, tz, 3).is_some() {
            return None;
        }
        Some((tx, tz, k, b, flora::tree_for(b, gx, gz, &mut r)))
    }

    /// The same tree, if the ground lets it stand there: where its foot is, and what it is.
    fn rooted(&self, gx: i32, gz: i32, lie: &dyn Fn(i32, i32) -> (i32, i32)) -> Option<([i32; 3], u64, Biome, flora::Tree)> {
        let (tx, tz, k, b, t) = self.tree_in(gx, gz)?;
        let (h, w) = lie(tx, tz);
        if h < w - if t.wades() { 2 } else { 0 } || h > TREELINE && t.lives() {
            return None;
        }
        // no trees clinging to cliffs
        let (h2, _) = self.map.ground(tx as f32 + 2.5, tz as f32 + 0.5);
        if (h2 - h as f32).abs() > 5.0 {
            return None;
        }
        // and none over the mouth of a cave, with nothing under it to stand on. (In the worlds from before they hang there as they always have)
        if self.map.set.plans > 0 && deep::breaks_out(self.map.seed as u32, tx, h, tz, self.map.set.caves) {
            return None;
        }
        Some(([tx, h + 1, tz], k ^ 1, b, t))
    }

    /// The height of the ground and of the water on it. (As in `column`: water never stands above its own bank.)
    fn lie(&self, x: i32, z: i32) -> (i32, i32) {
        let (h, w) = self.height(x, z);
        let bank = if h < w { h } else { [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|(a, b)| self.height(x + a, z + b)).filter(|n| n.0 < n.1).map(|n| n.1).fold(h, i32::max) };
        (bank, w)
    }
    /// Does a tree stand in this cell of the lattice, as things are now?
    pub fn stands(&self, gx: i32, gz: i32) -> bool {
        self.rooted(gx, gz, &|x, z| self.lie(x, z)).is_some()
    }
    /// The tree in a cell of the lattice, block by block, for whoever has seen where its foot is: also one that the land knows nothing of any more.
    pub fn tree_from(&self, gx: i32, gz: i32, foot: [i32; 3]) -> Option<Rooted> {
        let (.., k, b, t) = self.tree_in(gx, gz)?;
        // (`rooted` turns the number by one)
        Some(((gx, gz), Self::drawn(foot, k ^ 1, b, t)))
    }
    fn drawn(foot: [i32; 3], k: u64, b: Biome, t: flora::Tree) -> Vec<([i32; 3], State)> {
        let mut all = vec![];
        flora::grow(t, k, b.snowy(), &mut |x, y, z, s| all.push(([foot[0] + x, foot[1] + y, foot[2] + z], s)));
        all
    }

    /// Every tree that reaches into a column: its cell of the lattice, and all of it, block by block, as it would be with nothing in its way.
    pub fn trees_over(&self, cx: i32, cz: i32) -> Vec<Rooted> {
        self.trees_about((cx * 32, cz * 32), (cx * 32 + 31, cz * 32 + 31))
    }
    /// The same for any piece of ground, from the one corner to the other.
    pub fn trees_about(&self, lo: (i32, i32), hi: (i32, i32)) -> Vec<Rooted> {
        let reach = |a: i32, b: i32| (a - flora::REACH).div_euclid(LATTICE)..=(b + flora::REACH).div_euclid(LATTICE);
        let mut v = vec![];
        for gz in reach(lo.1, hi.1) {
            for gx in reach(lo.0, hi.0) {
                let Some((at, k, b, t)) = self.rooted(gx, gz, &|x, z| self.lie(x, z)) else { continue };
                let all = Self::drawn(at, k, b, t);
                if all.iter().any(|(p, _)| (lo.0..=hi.0).contains(&p[0]) && (lo.1..=hi.1).contains(&p[2])) {
                    v.push(((gx, gz), all));
                }
            }
        }
        v
    }

    pub fn column(&self, cx: i32, cz: i32) -> Column {
        let mut c = Column::empty(cx, cz);
        let m = &self.map;
        let s = m.seed as u32;
        let (ox, oz) = (cx * 32, cz * 32);
        if cx < 0 || cz < 0 || cx >= m.side || cz >= m.side {
            for z in 0..32 {
                for x in 0..32 {
                    for y in 0..=SEA as i32 {
                        c.set(x, y, z, if y < 30 { STONE } else { WATER });
                    }
                }
            }
            c.rebuild_top();
            return c;
        }
        let mut hm: Lie = [[(0i32, 0i32); 34]; 34];
        for (z, row) in hm.iter_mut().enumerate() {
            for (x, v) in row.iter_mut().enumerate() {
                *v = self.height(ox + x as i32 - 1, oz + z as i32 - 1);
            }
        }
        // water never stands above its own bank
        let was = hm;
        for z in 0..34usize {
            for x in 0..34usize {
                if was[z][x].0 < was[z][x].1 {
                    continue;
                }
                for (a, b) in [(x + 1, z), (x.wrapping_sub(1), z), (x, z + 1), (x, z.wrapping_sub(1))] {
                    if let Some((h, w)) = was.get(b).and_then(|r| r.get(a)) {
                        if h < w && *w > hm[z][x].0 {
                            hm[z][x].0 = *w;
                        }
                    }
                }
            }
        }
        let sights = m.sights(ox, oz, ox + 31, oz + 31);
        let ground = hm.iter().flatten().map(|h| h.0.max(h.1)).max().unwrap_or(64);
        let fire = m.vents.iter().find(|v| (v.x - ox as f32 - 16.0).hypot(v.z - oz as f32 - 16.0) < v.r + 26.0).map(|v| v.fire as i32);
        let top = sights.iter().map(|w| w.y + w.tall + 3).chain([ground, fire.unwrap_or(0)]).max().unwrap_or(ground).min(HEIGHT - 3);

        let caves = Caves::new(s, ox, oz, ground, m.set.caves);
        let mut data = vec![AIR; (32 * 32 * (top + 2).max(1)) as usize];
        let at = |x: i32, y: i32, z: i32| ((y * 32 + z) * 32 + x) as usize;
        let mut biomes = [[Biome::Meadow; 32]; 32];
        let mut settled = [[false; 32]; 32];
        let mut steep = [[0i32; 32]; 32];
        for z in 0..32 {
            for x in 0..32 {
                let (i, j) = (x as usize + 1, z as usize + 1);
                let (h, w) = hm[j][i];
                let (wx, wz) = (ox + x, oz + z);
                let b = m.biome_at(wx as f32, wz as f32);
                biomes[j - 1][i - 1] = b;
                let slope = (hm[j][i + 1].0 - hm[j][i - 1].0).abs().max((hm[j + 1][i].0 - hm[j - 1][i].0).abs());
                steep[j - 1][i - 1] = slope;
                // nobody builds over a cave mouth, and nobody leaves one in a street
                settled[j - 1][i - 1] = self.over.as_ref().is_some_and(|o| o.cleared(wx, wz));
                let (t, u) = self.skin(wx, wz, h, w, slope, b);
                let depth = 3 + (hash01(7, &[wx as i64, wz as i64]) * 2.0) as i32;
                // broad strata, folded gently
                let fold = fbm2(s ^ 71, wx as f32 * 0.008, wz as f32 * 0.008, 2) * 16.0;
                let of = self.rock(wx, wz, b);
                for y in 0..=h {
                    data[at(x, y, z)] = if y == h { t } else if y > h - depth { u } else { self.layer(of, wx, y, wz, fold) };
                }
                for y in (h + 1)..=w {
                    data[at(x, y, z)] = WATER;
                }
                if w > h {
                    // over the lip and down
                    let hi = DIR.iter().map(|(a, b)| hm[(j as i32 + b) as usize][(i as i32 + a) as usize]).filter(|q| q.0 < q.1).map(|q| q.1).max().unwrap_or(0).min(top);
                    if hi > w + 1 {
                        for y in w + 1..=hi {
                            data[at(x, y, z)] = WATER;
                        }
                    } else if hi == w + 1 {
                        data[at(x, w + 1, z)] = st(WATER, 4);
                    }
                    if m.linear(&m.temp, wx as f32, wz as f32) < 0.15 && w > 0 && hi <= w {
                        data[at(x, w, z)] = ICE;
                    }
                }
                if let Some(l) = fire.filter(|l| *l > h && m.fire(wx as f32, wz as f32).is_some()) {
                    for y in h - 2..=h {
                        data[at(x, y, z)] = if (wx + y + wz) % 3 == 0 { MAGMA } else { OBSIDIAN };
                    }
                    for y in h + 1..=l {
                        data[at(x, y, z)] = LAVA;
                    }
                }
            }
        }
        // hollow it out, four metres at a time where there is nothing to hollow
        for by in 0..(ground / 4 + 1) as usize {
            for bz in 0..8usize {
                for bx in 0..8usize {
                    if !caves.maybe(bx, by, bz) {
                        continue;
                    }
                    for z in bz as i32 * 4..bz as i32 * 4 + 4 {
                        for x in bx as i32 * 4..bx as i32 * 4 + 4 {
                            let h = hm[z as usize + 1][x as usize + 1].0;
                            let town = settled[z as usize][x as usize];
                            // keep well clear of any water, or it would run out
                            let (i, j) = (x as usize + 1, z as usize + 1);
                            let bed = [(i, j), (i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)].iter().map(|(a, b)| hm[*b][*a]).filter(|q| q.0 < q.1).map(|q| q.0).min();
                            let breaks = !town && bed.is_none() && steep[z as usize][x as usize] < 5 && caves.mouth(x, z);
                            for y in (by as i32 * 4).max(3)..by as i32 * 4 + 4 {
                                if (y < h - if town { 16 } else { 3 } || y <= h && breaks) && bed.is_none_or(|b| y < b - 5) && caves.open(x, y, z) {
                                    data[at(x, y, z)] = if y < 9 { LAVA } else { AIR };
                                }
                            }
                        }
                    }
                }
            }
        }
        self.ores(&mut data, cx, cz, ground);
        let mut dig = Dig { d: &mut data, ox, oz, high: top + 1 };
        for w in &sights {
            wonders::stamp(m, w, &mut dig, &|x, z| {
                let (lx, lz) = (x - ox + 1, z - oz + 1);
                if (0..34).contains(&lx) && (0..34).contains(&lz) { hm[lz as usize][lx as usize].0 } else { self.height(x, z).0 }
            });
        }
        deep::furnish(m, &mut dig, &hm);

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
        // (no branch has grown into the lid of a box that was there before it)
        for h in sights.iter().flat_map(|w| w.holders(s)).filter(|h| (h.x.div_euclid(32), h.z.div_euclid(32)) == (cx, cz)) {
            (h.y..(h.y + 3).min(HEIGHT)).for_each(|y| c.set(h.x - ox, y, h.z - oz, AIR));
        }
        if let Some(o) = &self.over {
            o.stamp(&mut c, &|x, z| {
                let (lx, lz) = (x - ox + 1, z - oz + 1);
                if (0..34).contains(&lx) && (0..34).contains(&lz) { hm[lz as usize][lx as usize].0 } else { self.height(x, z).0 }
            });
        }
        // what came down with the star, and what whoever crept into the carcass had with him
        c.props.extend(sights.iter().flat_map(|w| w.holders(s)).filter(|h| (h.x.div_euclid(32), h.z.div_euclid(32)) == (cx, cz)).map(|h| h.prop(0)));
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
            // mountains carry their own, and show it
            (ORE_IRON, (top - 100).max(0) / 14, 11, 300), (ORE_COAL, (top - 100).max(0) / 18, 13, 260), (ORE_COPPER, (top - 110).max(0) / 26, 10, 220), (ORE_SILVER, (top - 150).max(0) / 50, 7, 250),
        ];
        let rich = self.map.set.ores;
        for (k, n, size, max) in table {
            // (a little of it is some of the time one and some of the time none)
            let n = if rich == 1.0 { n } else { let v = n as f32 * rich; v as i32 + r.chance(v.fract()) as i32 };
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
                            if matches!(d[i], STONE | DEEPSTONE | GRANITE | LIMESTONE | CHALK | GNEISS | SLATE_ROCK | BASALT | RED_SANDSTONE | MESA_RED | MESA_OCHRE | MESA_VIOLET | MESA_CREAM) && r.chance(0.72) {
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

    fn plants(&self, c: &mut Column, hm: &Lie, biomes: &[[Biome; 32]; 32]) {
        let (ox, oz) = (c.cx * 32, c.cz * 32);
        let m = &self.map;
        let s = m.seed;
        let clear = |x: i32, z: i32| self.over.as_ref().is_some_and(|o| o.cleared(x, z));
        for z in 0..32 {
            for x in 0..32 {
                let (h, w) = hm[z as usize + 1][x as usize + 1];
                let b = biomes[z as usize][x as usize];
                let (wx, wz) = (ox + x, oz + z);
                let mut r = Rng::new(hash(s ^ 0xF1, &[wx as i64, wz as i64]));
                let patch = fbm2(s as u32 ^ 81, wx as f32 * 0.055, wz as f32 * 0.055, 2) * 0.5 + 0.5;
                if h < w {
                    if c.get(x, h + 1, z) != WATER || clear(wx, wz) {
                        continue;
                    }
                    let (deep, warm) = (w - h, m.linear(&m.temp, wx as f32, wz as f32));
                    if deep <= 2 && matches!(b, Biome::Marsh | Biome::Mangrove | Biome::Bamboo | Biome::Jungle) && r.chance(0.12) && c.get(x, w + 1, z) == AIR {
                        c.set(x, w + 1, z, LILY);
                    }
                    let reef = perlin2(s as u32 ^ 105, wx as f32 * 0.031, wz as f32 * 0.031);
                    if w == SEA as i32 && warm > 0.60 && (2..15).contains(&deep) && reef > 0.10 {
                        // the reef builds on itself
                        if r.chance(0.55 * (reef * 3.0).min(1.0)) {
                            let k = worley2(s as u32 ^ 106, wx as f32 * 0.13, wz as f32 * 0.13).2;
                            c.set(x, h + 1, z, [CORAL_ROSE, CORAL_FLAME, CORAL_VIOLET, SEAGRASS][k as usize % 4]);
                        }
                    } else if w == SEA as i32 && warm < 0.62 && (5..24).contains(&deep) && reef > 0.12 {
                        if r.chance(0.16) {
                            for y in h + 1..h + 1 + r.int(2, deep - 2).max(2) {
                                c.set(x, y, z, KELP);
                            }
                        }
                    } else if deep > 1 && patch > 0.52 && r.chance(0.34) {
                        c.set(x, h + 1, z, SEAGRASS);
                    }
                    continue;
                }
                let ground = c.get(x, h, z);
                let q = &fast()[id(ground) as usize];
                let holds = q.flags & (f::SOIL | f::SAND | f::GRASS) != 0 || matches!(ground, MOSS | SNOW | BIO_SINEW | BIO_FLESH | ASH | MYCELIUM | PODZOL | LITTER | NEEDLES | PEAT | CRACKED_EARTH | FROST_SOIL | CINDER);
                if !holds || meta(ground) != 0 || c.get(x, h + 1, z) != AIR || clear(wx, wz) {
                    continue;
                }
                let which = worley2(s as u32 ^ 83, wx as f32 * if b == Biome::FlowerSea { 0.035 } else { 0.085 }, wz as f32 * 0.085).2;
                let v = flora::cover(b, &mut r, patch, which);
                if v != AIR {
                    c.set(x, h + 1, z, v);
                } else if matches!(b, Biome::SnowTaiga | Biome::Tundra) && ground != SNOW {
                    c.set(x, h + 1, z, st(SNOW_LAYER, r.int(0, 1) as u16));
                }
            }
        }
        // trees on a jittered five-metre lattice, shared by neighbouring columns
        const G: i32 = LATTICE;
        let reach = flora::REACH;
        let mut hidden = vec![];
        let lie = |x: i32, z: i32| {
            let (lx, lz) = (x - ox + 1, z - oz + 1);
            if (0..34).contains(&lx) && (0..34).contains(&lz) { hm[lz as usize][lx as usize] } else { self.height(x, z) }
        };
        for gz in (oz - reach).div_euclid(G)..=(oz + 31 + reach).div_euclid(G) {
            for gx in (ox - reach).div_euclid(G)..=(ox + 31 + reach).div_euclid(G) {
                let Some((at, k, b, t)) = self.rooted(gx, gz, &lie) else { continue };
                // (`rooted` has turned the number by one)
                if t == flora::Tree::Wreck && (k ^ 1) % 61 == 7 {
                    let a = (k >> 20 & 1023) as f32 / 163.0;
                    hidden.push((at[0] + (a.cos() * 3.9).round() as i32, at[2] + (a.sin() * 3.9).round() as i32, a));
                }
                flora::grow(t, k, b.snowy(), &mut |dx, dy, dz, v| {
                    let (x, y, z) = (at[0] + dx - ox, at[1] + dy, at[2] + dz - oz);
                    if !(0..32).contains(&x) || !(0..32).contains(&z) || !(0..HEIGHT).contains(&y) {
                        return;
                    }
                    let was = c.get(x, y, z);
                    let k = fast()[id(was) as usize].kind;
                    let light = matches!(fast()[id(v) as usize].kind, Kind::Leaves | Kind::Layer | Kind::Plant | Kind::Vine);
                    let soft = matches!(k, Kind::Air | Kind::Plant | Kind::Layer) || !light && k == Kind::Liquid;
                    if soft || (!light && k == Kind::Leaves) {
                        if light && fast()[id(v) as usize].kind != Kind::Leaves && k != Kind::Air {
                            return;
                        }
                        c.set(x, y, z, v);
                    }
                });
            }
        }
        // in the lee of a wreck, now and then, what somebody meant to come back for
        for (wx, wz, a) in hidden {
            let (x, z) = (wx - ox, wz - oz);
            if !(0..32).contains(&x) || !(0..32).contains(&z) || clear(wx, wz) || m.sight_at(wx, wz, 2).is_some() {
                continue;
            }
            let (h, w) = hm[z as usize + 1][x as usize + 1];
            let open = |y: i32| matches!(fast()[id(c.get(x, y, z)) as usize].kind, Kind::Air | Kind::Plant | Kind::Layer);
            if h < w || !full_opaque(c.get(x, h, z)) || !open(h + 1) || !open(h + 2) {
                continue;
            }
            c.set(x, h + 1, z, AIR);
            c.props.push(super::wonders::Holder { kind: super::props::p::STRONGBOX, x: wx, y: h + 1, z: wz, yaw: a }.prop(0));
        }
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
        let (cx, cz) = g.map.xz(i as usize);
        let t = std::time::Instant::now();
        let a = g.column(cx, cz);
        let b = g.column(cx + 1, cz);
        eprintln!("column: {:.1} ms", t.elapsed().as_secs_f32() * 500.0);
        for z in 0..32 {
            let (ha, _) = g.height(cx * 32 + 31, cz * 32 + z);
            let (hb, _) = g.height(cx * 32 + 32, cz * 32 + z);
            assert!((ha - hb).abs() < 20, "a cliff exactly on a chunk border");
        }
        // same column twice is the same column
        let c = g.column(cx, cz);
        for y in 0..HEIGHT {
            for k in 0..32 {
                assert_eq!(a.get(k, y, 31 - k), c.get(k, y, 31 - k));
            }
        }
        assert!(b.max_top() > 60);
    }

    /// Every tree has something under its foot, also where the ground is hollow.
    #[test]
    fn no_tree_hangs_over_a_hole() {
        let g = Generator { map: Arc::new(Map::made(5, &crate::world::genesis::Genesis { size: 9000, caves: 1.6, ..Default::default() })), over: None };
        let (mut feet, mut hang) = (0, vec![]);
        for i in 0..700 {
            let (cx, cz) = (4 + i * 37 % (g.map.side - 8), 4 + i * 91 % (g.map.side - 8));
            let trees = g.trees_over(cx, cz);
            if trees.is_empty() { continue }
            let c = g.column(cx, cz);
            for (at, k, ..) in trees.iter().filter_map(|t| g.rooted(t.0.0, t.0.1, &|x, z| g.lie(x, z))).filter(|t| (t.0[0] >> 5, t.0[2] >> 5) == (cx, cz)) {
                feet += 1;
                if c.get(at[0] & 31, at[1] - 1, at[2] & 31) == AIR { hang.push((at, k)) }
            }
        }
        eprintln!("{feet} trees looked at");
        assert!(feet > 2000 && hang.is_empty(), "{} of {feet} hang in the air: {:?}", hang.len(), &hang[..hang.len().min(5)]);
    }

    #[test]
    fn every_country_and_landmark_can_be_stood_in() {
        let g = Generator { map: Arc::new(Map::generate(5)), over: None };
        let m = &g.map;
        // a column out of the thick of each country
        let mut slow = (0.0f32, String::new());
        let mut look = |what: String, cx: i32, cz: i32| {
            let t = std::time::Instant::now();
            let c = g.column(cx, cz);
            let ms = t.elapsed().as_secs_f32() * 1e3;
            if ms > slow.0 {
                slow = (ms, what.clone());
            }
            // no sheet of water hangs in the air, but where it is on its way down
            for z in 1..31 {
                for x in 1..31 {
                    for y in 40..HEIGHT - 1 {
                        if id(c.get(x, y, z)) == WATER && y <= m.ground((cx * 32 + x) as f32 + 0.5, (cz * 32 + z) as f32 + 0.5).1 as i32 {
                            for (a, b) in DIR {
                                let k = fast()[id(c.get(x + a, y, z + b)) as usize].kind;
                                let under = fast()[id(c.get(x + a, y - 1, z + b)) as usize].kind;
                                assert!(k != Kind::Air || matches!(under, Kind::Liquid | Kind::Glass) || y > 40 && id(c.get(x, y + 1, z)) == AIR && under != Kind::Air, "{what}: a wall of water at {} {y} {}", cx * 32 + x, cz * 32 + z);
                            }
                        }
                    }
                }
            }
            ms
        };
        let mut all = vec![];
        for b in 0..Biome::COUNT as u8 {
            let at: Vec<i32> = (0..m.cells() as i32).filter(|i| m.biome[*i as usize] == b).collect();
            if let Some(i) = at.get(at.len() / 2) {
                all.push(look(Biome::from_u8(b).name().into(), i % m.side, i / m.side));
            }
        }
        let mut seen = vec![];
        for w in &m.wonders {
            if !seen.contains(&w.kind) {
                seen.push(w.kind);
                look(w.name(), w.x >> 5, w.z >> 5);
            }
        }
        eprintln!("{} countries at {:.1} ms a column; {} landmarks of {} kinds; slowest {:.1} ms ({})", all.len(), all.iter().sum::<f32>() / all.len() as f32, m.wonders.len(), seen.len(), slow.0, slow.1);
        assert!(m.wonders.len() > 250 && seen.len() >= 14, "{} landmarks of {} kinds", m.wonders.len(), seen.len());
    }

    /// What came down with a star lies on the ground beside it, and the box in a carcass stands on its floor, with room
    /// to lift the lid; and here and there in the rust there is one that nobody has told anybody about.
    #[test]
    fn what_there_is_to_be_opened_can_be_got_at() {
        use crate::world::props::p;
        let g = Generator { map: Arc::new(Map::generate(5)), over: None };
        let mut n = [0; 2];
        for w in g.map.wonders.iter().filter(|w| matches!(w.kind, wonders::Sight::Crater | wonders::Sight::Carcass)) {
            let k = (w.kind == wonders::Sight::Carcass) as usize;
            if n[k] >= 9 {
                continue;
            }
            n[k] += 1;
            for h in w.holders(g.map.seed as u32) {
                let c = g.column(h.x >> 5, h.z >> 5);
                let q = c.props.iter().find(|q| q.pos == [h.x as f32 + 0.5, h.y as f32, h.z as f32 + 0.5]).expect("it is where it is said to be");
                assert!(q.kind == h.kind && q.id >> 31 == 0 && q.id & 1 == 1);
                let at = |y: i32| c.get(h.x & 31, y, h.z & 31);
                assert!(full_opaque(at(h.y - 1)) && (0..3).all(|d| at(h.y + d) == AIR), "{} at {} {} {}: {:?}", w.name(), h.x, h.y, h.z, (h.y - 2..h.y + 3).map(at).collect::<Vec<_>>());
            }
        }
        assert!(n[0] >= 5 && n[1] >= 2, "{n:?}");
        // a stretch of the Rustfields
        let at: Vec<i32> = (0..g.map.cells() as i32).filter(|i| g.map.biome[*i as usize] == Biome::Rustfields as u8).collect();
        let mut boxes = 0;
        let some: Vec<&i32> = at.iter().step_by((at.len() / 160).max(1)).collect();
        for i in &some {
            let c = g.column(**i % g.map.side, **i / g.map.side);
            for q in c.props.iter().filter(|q| q.kind == p::STRONGBOX) {
                let (x, y, z) = (q.pos[0] as i32 & 31, q.pos[1] as i32, q.pos[2] as i32 & 31);
                assert!(full_opaque(c.get(x, y - 1, z)) && c.get(x, y, z) == AIR);
                boxes += 1;
            }
        }
        eprintln!("{boxes} boxes in {} columns of the Rustfields", some.len());
        assert!(boxes > 0 && boxes < some.len() / 2);
    }

    /// The passage into a cavern is one a person can walk, from the grass to the water at the bottom.
    #[test]
    fn a_cavern_can_be_walked_into() {
        let g = Generator { map: Arc::new(Map::generate(5)), over: None };
        let store = Store::default();
        let mut reached = 0;
        let caverns: Vec<_> = g.map.wonders.iter().filter(|w| w.kind == wonders::Sight::Cavern).take(4).collect();
        for w in &caverns {
            for cz in (w.z - w.r - 40) >> 5..=(w.z + w.r + 40) >> 5 {
                for cx in (w.x - w.r - 40) >> 5..=(w.x + w.r + 40) >> 5 {
                    if !store.loaded(cx * 32, cz * 32) {
                        store.insert(g.column(cx, cz));
                    }
                }
            }
            let mut rd = Reader::new(&store);
            let mut free = |x: i32, y: i32, z: i32| passable(rd.get(x, y, z)) && passable(rd.get(x, y + 1, z)) && !passable(rd.get(x, y - 1, z));
            // flood out from the mouth, a step up or down (or a hop of two down) at a time
            let mut start = None;
            for d in 0..14i32 {
                for (a, b) in [(d, 0), (-d, 0), (0, d), (0, -d)] {
                    for y in (w.y - 6..w.y + 6).rev() {
                        if start.is_none() && free(w.x + a, y, w.z + b) {
                            start = Some((w.x + a, y, w.z + b));
                        }
                    }
                }
            }
            let Some(start) = start else { continue };
            let mut seen: rustc_hash::FxHashSet<(i32, i32, i32)> = Default::default();
            let mut q = vec![start];
            let mut low = start.1;
            while let Some(c) = q.pop() {
                if (c.0 - w.x).abs().max((c.2 - w.z).abs()) > w.r + 30 || !seen.insert(c) || seen.len() > 60000 {
                    continue;
                }
                low = low.min(c.1);
                for (a, b) in DIR {
                    for y in [c.1, c.1 + 1, c.1 - 1, c.1 - 2] {
                        if free(c.0 + a, y, c.2 + b) {
                            q.push((c.0 + a, y, c.2 + b));
                            break;
                        }
                    }
                }
            }
            let (.., floor, _, _, _, _) = wonders::hall(w);
            eprintln!("{}: mouth at {}, walked down to {low}, floor at {floor:.0}", w.name(), w.y);
            reached += (low as f32 <= floor + 8.0) as i32;
        }
        assert!(reached as usize >= caverns.len().min(3), "only {reached} of {} can be walked", caverns.len());
    }
}
