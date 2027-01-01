//! Landmarks: things worth walking a week to see, and worth walking back to tell of.
//!
//! They are strewn once, when the map is made, so that a column of ground, the horizon, the people who
//! lay roads and the ones who go looking all mean the same arch. Each is a shape in the ground made
//! of whatever the ground is made of there. Nobody built any of them.

use super::block::*;
use super::flora::{self, Tree};
use super::map::*;
use super::props::{p, Prop};
use crate::color::Rgb;
use crate::noise::*;
use crate::rng::{hash, hash01, Rng};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Sight { Arch, Towers, Stacks, Giant, Crystals, GreatTree, Cavern, Springs, Crater, Hoodoos, Spires, Carcass, Ring, Oasis, Causeway, Falls, Fire }
pub const SIGHTS: [Sight; 17] = [
    Sight::Arch, Sight::Towers, Sight::Stacks, Sight::Giant, Sight::Crystals, Sight::GreatTree, Sight::Cavern, Sight::Springs, Sight::Crater, Sight::Hoodoos, Sight::Spires, Sight::Carcass, Sight::Ring,
    Sight::Oasis, Sight::Causeway, Sight::Falls, Sight::Fire,
];
impl Sight {
    pub fn what(self) -> &'static str {
        match self {
            Sight::Arch => "natural arch",
            Sight::Towers => "stone forest",
            Sight::Stacks => "sea stacks",
            Sight::Giant => "giant's bones",
            Sight::Crystals => "standing crystals",
            Sight::GreatTree => "great tree",
            Sight::Cavern => "great cavern",
            Sight::Springs => "hot springs",
            Sight::Crater => "fallen star",
            Sight::Hoodoos => "field of hoodoos",
            Sight::Spires => "ice spires",
            Sight::Carcass => "carcass of a machine",
            Sight::Ring => "ring of giant mushrooms",
            Sight::Oasis => "oasis",
            Sight::Causeway => "basalt causeway",
            Sight::Falls => "waterfall",
            Sight::Fire => "burning mountain",
        }
    }
    /// What could be carried home from it: goods by the block that yields them, and how it bears on a
    /// people's wish to come back in numbers.
    pub fn yields(self) -> &'static [Id] {
        match self {
            Sight::Crystals => &[CRYSTAL_BLUE, CRYSTAL_GREEN, CRYSTAL],
            Sight::Crater => &[ORE_IRON, ORE_SAPPHIRE, OBSIDIAN],
            Sight::Cavern => &[ORE_IRON, ORE_SILVER, ORE_GOLD, CRYSTAL],
            Sight::Carcass => &[RUST_HEAVY, BIO_PLATE, PIPES, ORE_MARROW],
            Sight::Giant => &[BIO_BONE],
            Sight::Towers | Sight::Stacks => &[LIMESTONE, CHALK],
            Sight::Springs => &[TRAVERTINE, ORE_SULFUR],
            Sight::GreatTree => &[OAK_LOG],
            Sight::Ring => &[SHROOM_RED, MUSHROOM_BROWN],
            Sight::Causeway | Sight::Fire => &[BASALT, OBSIDIAN, ORE_SULFUR],
            Sight::Oasis => &[PALM_LOG, REED],
            _ => &[],
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Wonder {
    pub kind: Sight,
    pub x: i32,
    pub z: i32,
    /// the ground there
    pub y: i32,
    /// nothing of it lies farther out than this
    pub r: i32,
    /// nor higher above the ground
    pub tall: i32,
    pub seed: u64,
}
impl Wonder {
    /// What people call it, once somebody has been.
    pub fn name(&self) -> String {
        let mut r = Rng::new(hash(self.seed, &[0x4E]));
        let p = |r: &mut Rng, v: &[&str]| v[r.below(v.len())].to_string();
        match self.kind {
            Sight::Arch => format!("the {} {}", p(&mut r, &["Weeping", "Broken", "Bridal", "Patient", "Hanged Man's", "Red", "Long", "Listening"]), p(&mut r, &["Arch", "Gate", "Door", "Eye"])),
            Sight::Towers => format!("{} {}", p(&mut r, &["the Nine", "the Hundred", "the Silent", "the Drowned", "the Green", "the Kneeling"]), p(&mut r, &["Pillars", "Fingers", "Judges", "Sisters", "Monks"])),
            Sight::Stacks => format!("the {}", p(&mut r, &["Widows", "Three Brothers", "Old Teeth", "Lamplighters", "Drowned Men", "Needles", "Watchers"])),
            Sight::Giant => format!("the {} {}", p(&mut r, &["Sleeping", "First", "Hollow", "Picked", "Kneeling", "Unfinished"]), p(&mut r, &["Giant", "King", "Mother", "Ploughman", "Saint"])),
            Sight::Crystals => format!("the {} {}", p(&mut r, &["Singing", "Cold", "Glass", "Blue", "Splintered", "Ringing"]), p(&mut r, &["Orchard", "Choir", "Thorns", "Lanterns", "Teeth"])),
            Sight::GreatTree => format!("the {} {}", p(&mut r, &["Mother", "Hanging", "World", "Lightning", "Hollow", "Bride's", "Elder"]), p(&mut r, &["Tree", "Crown", "Pillar", "House"])),
            Sight::Cavern => format!("{} {}", p(&mut r, &["the Breathing", "the Lower", "the Lost", "the Blind", "the Whispering", "Nobody's"]), p(&mut r, &["Hall", "Deep", "Throat", "Cellar", "Vault", "Cathedral"])),
            Sight::Springs => format!("the {} {}", p(&mut r, &["Steaming", "White", "Healing", "Milk", "Seven"]), p(&mut r, &["Steps", "Basins", "Baths", "Bowls"])),
            Sight::Crater => format!("the {} {}", p(&mut r, &["Fallen", "Burnt", "Black", "Last"]), p(&mut r, &["Star", "Bowl", "Coin", "Lamp"])),
            Sight::Hoodoos => format!("the {}", p(&mut r, &["Congregation", "Petrified Court", "Tall Strangers", "Bishops", "Queue", "Stone Orchard"])),
            Sight::Spires => format!("the {} {}", p(&mut r, &["Frozen", "Blue", "Howling", "Winter"]), p(&mut r, &["Crown", "Harp", "Fence", "Steeples"])),
            Sight::Carcass => format!("the {} {}", p(&mut r, &["Dead", "Beached", "Rusting", "Weeping", "Quiet"]), p(&mut r, &["Shepherd", "Walker", "Midwife", "Reaper", "Drover"])),
            Sight::Ring => format!("the {} {}", p(&mut r, &["Witches'", "Red", "Whispering", "Sleepers'"]), p(&mut r, &["Ring", "Parlour", "Table", "Dance"])),
            Sight::Oasis => format!("{} {}", p(&mut r, &["Camel's", "Mercy's", "the Last", "the Sweet", "Seven Palm"]), p(&mut r, &["Well", "Water", "Pool", "Shade"])),
            Sight::Causeway => format!("the {}", p(&mut r, &["Giant's Stair", "Organ", "Black Pavement", "Broken Quay", "Anvil Yard"])),
            Sight::Falls => format!("{} {}", p(&mut r, &["the Bride's", "the Roaring", "Thunder", "the Long", "Hangman's", "the White"]), p(&mut r, &["Fall", "Leap", "Veil", "Drop", "Curtain"])),
            Sight::Fire => format!("Mount {}", p(&mut r, &["Ember", "Sorrow", "Anvil", "Cinder", "Hearth", "Ruin", "Brand"])),
        }
    }
    fn rng(&self) -> Rng {
        Rng::new(self.seed)
    }
    /// What stands about in it that somebody could open, in a world of this seed. The first of them is the one that
    /// everybody would go to. (What there is in them: `life/armoury.rs`.)
    pub fn holders(&self, world: u32) -> Vec<Holder> {
        let mut r = Rng::new(hash(self.seed, &[0x401D]));
        let mut v = vec![];
        match self.kind {
            Sight::Crater => {
                // beside what fell, and flung out of it when it struck
                let a = r.f32() * std::f32::consts::TAU;
                let n = r.int(1, 3);
                for i in 0..=n {
                    let (a, l) = if i == 0 { (a, 5.8) } else { (a + i as f32 * 1.7 + r.range(-0.4, 0.4), self.r as f32 * r.range(0.26, 0.56)) };
                    let (x, z) = (self.x + (a.cos() * l).round() as i32, self.z + (a.sin() * l).round() as i32);
                    // (all of them are well inside the rim, where the ground is as the star left it)
                    v.push(Holder { kind: if i == 0 { p::STAR_NEST } else { p::STAR_POD }, x, y: self.bowl(world, x, z, 0) + 1, z, yaw: r.f32() * 6.283 });
                }
            }
            Sight::Carcass => {
                // as far from the hatch as one can get, where it is darkest
                let (turn, half) = lies(self);
                let u = -half * 0.60;
                v.push(Holder { kind: p::STRONGBOX, x: self.x + (u * turn.cos()).round() as i32, y: self.y + 1, z: self.z + (u * turn.sin()).round() as i32, yaw: -turn - std::f32::consts::FRAC_PI_2 });
            }
            _ => {}
        }
        v
    }
    /// How high the ground is where a star came down, `g` being how high it was.
    fn bowl(&self, world: u32, x: i32, z: i32, g: i32) -> i32 {
        let l = ((x - self.x) as f32).hypot((z - self.z) as f32);
        let rim = self.r as f32 * 0.74 + 3.0 * perlin2(world ^ 80, x as f32 * 0.08, z as f32 * 0.08);
        let deep = self.r as f32 * 0.32;
        let t = l / rim;
        (if t < 1.0 { self.y as f32 - deep * (1.0 - t * t) + 5.0 * t.powi(6) } else { g as f32 + 5.0 * ((1.32 - t) / 0.32).clamp(0.0, 1.0) }) as i32
    }
}

/// Something out in the country with a lid to it: which piece of furniture, the spot it stands on, and which way round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Holder {
    pub kind: u16,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub yaw: f32,
}
impl Holder {
    /// The thing itself, as it was set down with the ground.
    pub fn prop(&self, culture: u8) -> Prop {
        let k = hash(0xF0D, &[self.x as i64, self.z as i64, self.kind as i64]);
        Prop { id: (k & 0x7FFF_FFFF) as u32 | 1, kind: self.kind, pos: [self.x as f32 + 0.5, self.y as f32, self.z as f32 + 0.5], yaw: self.yaw, culture, tier: 1, seed: (k >> 32) as u32, fill: 1.0, owner: 0 }
    }
}

/// Side of the squares wonders are looked up by, in metres.
const TILE: i32 = 256;
pub type Sites = rustc_hash::FxHashMap<(i32, i32), Vec<u16>>;

/// Strew them. Called once, when everything else about the map is settled.
pub fn scatter(m: &Map) -> Vec<Wonder> {
    use Biome as B;
    let mut out: Vec<Wonder> = vec![];
    for (i, v) in m.vents.iter().enumerate() {
        out.push(Wonder { kind: Sight::Fire, x: v.x as i32, z: v.z as i32, y: v.rim as i32, r: v.r as i32 + 26, tall: 4, seed: hash(m.seed, &[0xF1E, i as i64]) });
    }
    // the falls people talk about are the wide high ones
    let mut falls: Vec<&Reach> = m.reaches.iter().filter(|r| r.lip < 1.0 && r.ya - r.yb >= 7.0 && r.wa > 3.0).collect();
    falls.sort_by(|a, b| ((b.ya - b.yb) * b.wa).total_cmp(&((a.ya - a.yb) * a.wa)));
    for r in falls {
        let (x, z) = ((r.a[0] + (r.b[0] - r.a[0]) * r.lip) as i32, (r.a[1] + (r.b[1] - r.a[1]) * r.lip) as i32);
        if out.len() < 44 && out.iter().all(|w| (w.x - x).abs().max((w.z - z).abs()) > 700) {
            out.push(Wonder { kind: Sight::Falls, x, z, y: r.ya as i32, r: r.wa as i32 + 12, tall: 2, seed: hash(m.seed, &[0xFA11, x as i64, z as i64]) });
        }
    }
    const S: i32 = 16;
    for tz in 1..m.side / S - 1 {
        for tx in 1..m.side / S - 1 {
            let mut r = Rng::new(hash(m.seed, &[0x51, tx as i64, tz as i64]));
            if !r.chance(0.42 * m.set.wonders) {
                continue;
            }
            for _ in 0..7 {
                let (cx, cz) = (tx * S + r.int(1, S - 2), tz * S + r.int(1, S - 2));
                let i = m.ix(cx, cz);
                let (h, b) = (m.h[i], Biome::from_u8(m.biome[i]));
                let (x, z) = (cx * 32 + r.int(6, 26), cz * 32 + r.int(6, 26));
                let wet = m.lake[i] > 0.0 || !m.near[i].is_empty();
                let shore = h > SEA - 9.0 && h < SEA - 1.5 && [(3, 0), (-3, 0), (0, 3), (0, -3)].iter().any(|(a, b)| m.h[m.ix(cx + a, cz + b)] > SEA + 4.0);
                let k = r.f32();
                let kind = if shore {
                    if k < 0.8 { Sight::Stacks } else if m.temp[i] < 0.4 { Sight::Causeway } else { continue }
                } else if h <= SEA + 3.0 || wet {
                    continue
                } else {
                    let of: &[(f32, Sight)] = match b {
                        B::Badlands => &[(0.36, Sight::Arch), (0.40, Sight::Hoodoos), (0.12, Sight::Cavern), (0.12, Sight::Giant)],
                        B::Desert => &[(0.34, Sight::Oasis), (0.22, Sight::Arch), (0.24, Sight::Giant), (0.10, Sight::Crater), (0.10, Sight::Carcass)],
                        B::BoneWaste => &[(0.62, Sight::Giant), (0.24, Sight::Carcass), (0.14, Sight::Hoodoos)],
                        B::Rustfields => &[(0.66, Sight::Carcass), (0.16, Sight::Crater), (0.18, Sight::Cavern)],
                        B::Blight => &[(0.60, Sight::Carcass), (0.40, Sight::Giant)],
                        B::SaltFlat => &[(0.60, Sight::Crystals), (0.40, Sight::Giant)],
                        B::Jungle => &[(0.40, Sight::Towers), (0.34, Sight::GreatTree), (0.26, Sight::Cavern)],
                        B::Bamboo => &[(0.62, Sight::Towers), (0.20, Sight::Cavern), (0.18, Sight::Springs)],
                        B::Redwood | B::CherryGrove | B::Jacaranda | B::GoldenWood => &[(0.72, Sight::GreatTree), (0.28, Sight::Cavern)],
                        B::Darkwood => &[(0.46, Sight::Ring), (0.30, Sight::GreatTree), (0.24, Sight::Cavern)],
                        B::Marsh => &[(0.60, Sight::Ring), (0.40, Sight::Carcass)],
                        B::Volcanic => &[(0.38, Sight::Causeway), (0.30, Sight::Springs), (0.20, Sight::Crystals), (0.12, Sight::Cavern)],
                        B::Glacier => &[(0.72, Sight::Spires), (0.16, Sight::Crystals), (0.12, Sight::Carcass)],
                        B::Peaks | B::Alpine => &[(0.34, Sight::Crystals), (0.26, Sight::Arch), (0.22, Sight::Cavern), (0.18, Sight::Springs)],
                        B::SnowTaiga | B::Tundra => &[(0.32, Sight::Springs), (0.26, Sight::Spires), (0.20, Sight::Cavern), (0.22, Sight::Crater)],
                        B::Heath | B::Steppe | B::Savanna => &[(0.24, Sight::GreatTree), (0.22, Sight::Crater), (0.20, Sight::Arch), (0.20, Sight::Cavern), (0.14, Sight::Giant)],
                        B::Ocean | B::Beach | B::PalmCoast | B::Mangrove => continue,
                        _ => &[(0.32, Sight::GreatTree), (0.36, Sight::Cavern), (0.14, Sight::Crater), (0.18, Sight::Arch)],
                    };
                    let mut a = 0.0;
                    of.iter().find(|(w, _)| { a += w; k < a }).map_or(of[0].1, |q| q.1)
                };
                let (rad, tall) = match kind {
                    Sight::Arch => (r.int(22, 44), r.int(18, 40)),
                    Sight::Towers => (r.int(60, 100), 78),
                    Sight::Stacks => (r.int(34, 56), 62),
                    Sight::Giant => (r.int(30, 48), 26),
                    Sight::Crystals => (r.int(14, 24), 34),
                    Sight::GreatTree => (32, r.int(66, 92)),
                    Sight::Cavern => (r.int(56, 84), 4),
                    Sight::Springs => (r.int(16, 26), 13),
                    Sight::Crater => (r.int(26, 46), 8),
                    Sight::Hoodoos => (r.int(30, 52), 34),
                    Sight::Spires => (r.int(22, 40), 46),
                    Sight::Carcass => (44, 30),
                    Sight::Ring => (24, 34),
                    Sight::Oasis => (r.int(20, 32), 18),
                    Sight::Causeway => (r.int(24, 42), 16),
                    Sight::Falls | Sight::Fire => unreachable!("placed above"),
                };
                // it stands on ground that will carry it
                let level = if matches!(kind, Sight::Carcass | Sight::Ring | Sight::Oasis | Sight::Springs | Sight::Crater | Sight::GreatTree) { 0.42 } else { 0.8 };
                if m.rough[i] > level && kind != Sight::Stacks || out.iter().any(|w| (w.x - x).abs().max((w.z - z).abs()) < w.r + rad + 70) {
                    continue;
                }
                let y = m.ground(x as f32, z as f32).0 as i32;
                if y + tall > 372 || y < 40 {
                    continue;
                }
                out.push(Wonder { kind, x, z, y, r: rad, tall, seed: r.next_u64() });
                break;
            }
        }
    }
    out
}

/// By tile, for looking up.
pub fn index(v: &[Wonder]) -> Sites {
    let mut s = Sites::default();
    for (i, w) in v.iter().enumerate() {
        for tz in (w.z - w.r).div_euclid(TILE)..=(w.z + w.r).div_euclid(TILE) {
            for tx in (w.x - w.r).div_euclid(TILE)..=(w.x + w.r).div_euclid(TILE) {
                s.entry((tx, tz)).or_default().push(i as u16);
            }
        }
    }
    s
}
impl Map {
    /// Landmarks that touch a rectangle.
    pub fn sights(&self, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<&Wonder> {
        let mut v: Vec<u16> = vec![];
        for tz in z0.div_euclid(TILE)..=z1.div_euclid(TILE) {
            for tx in x0.div_euclid(TILE)..=x1.div_euclid(TILE) {
                v.extend(self.sites.get(&(tx, tz)).into_iter().flatten());
            }
        }
        v.sort_unstable();
        v.dedup();
        v.into_iter().map(|i| &self.wonders[i as usize]).filter(|w| w.x + w.r >= x0 && w.x - w.r <= x1 && w.z + w.r >= z0 && w.z - w.r <= z1).collect()
    }
    /// Which of them somebody is standing in, if in any: its place in `wonders`.
    pub fn sight_no(&self, x: i32, z: i32, pad: i32) -> Option<usize> {
        self.sites.get(&(x.div_euclid(TILE), z.div_euclid(TILE)))?.iter().map(|i| *i as usize).find(|i| {
            let w = &self.wonders[*i];
            (w.x - x).pow(2) + (w.z - z).pow(2) < (w.r + pad).pow(2)
        })
    }
    /// Ground that a landmark takes up, so nothing is planted, laid or built on it.
    pub fn sight_at(&self, x: i32, z: i32, pad: i32) -> Option<&Wonder> {
        self.sites.get(&(x.div_euclid(TILE), z.div_euclid(TILE)))?.iter().map(|i| &self.wonders[*i as usize]).find(|w| {
            let r = pad + match w.kind {
                Sight::Cavern => 14,
                Sight::GreatTree => 13,
                Sight::Falls => w.r,
                _ => w.r * 9 / 10,
            };
            (w.x - x).pow(2) + (w.z - z).pow(2) < r * r
        })
    }
}

/// A column of ground while it is being filled: dense, in world coordinates.
pub struct Dig<'a> {
    pub d: &'a mut [State],
    pub ox: i32,
    pub oz: i32,
    /// blocks high
    pub high: i32,
}
impl Dig<'_> {
    #[inline]
    fn ix(&self, x: i32, y: i32, z: i32) -> Option<usize> {
        let (x, z) = (x - self.ox, z - self.oz);
        ((0..32).contains(&x) && (0..32).contains(&z) && y > 0 && y < self.high).then(|| ((y * 32 + z) * 32 + x) as usize)
    }
    #[inline]
    pub fn get(&self, x: i32, y: i32, z: i32) -> State {
        self.ix(x, y, z).map_or(STONE, |i| self.d[i])
    }
    #[inline]
    pub fn put(&mut self, x: i32, y: i32, z: i32, s: State) {
        if let Some(i) = self.ix(x, y, z) {
            self.d[i] = s;
        }
    }
    /// Every spot of the column within `r` of a point: calls with how far off it is.
    fn round(&self, x: i32, z: i32, r: i32) -> impl Iterator<Item = (i32, i32, f32)> {
        let (x0, x1) = (self.ox.max(x - r), (self.ox + 31).min(x + r));
        let (z0, z1) = (self.oz.max(z - r), (self.oz + 31).min(z + r));
        (z0..=z1).flat_map(move |b| (x0..=x1).map(move |a| (a, b, ((a - x) as f32).hypot((b - z) as f32)))).filter(move |q| q.2 <= r as f32)
    }
    /// A tapering rod from `a` to `b`.
    fn rod(&mut self, a: [f32; 3], b: [f32; 3], ra: f32, rb: f32, of: &mut dyn FnMut(i32, i32, i32) -> State) {
        let r = ra.max(rb) + 1.0;
        let lo = [a[0].min(b[0]) - r, a[1].min(b[1]) - r, a[2].min(b[2]) - r];
        let hi = [a[0].max(b[0]) + r, a[1].max(b[1]) + r, a[2].max(b[2]) + r];
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let l2 = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).max(0.01);
        for z in (lo[2] as i32).max(self.oz)..=(hi[2] as i32).min(self.oz + 31) {
            for x in (lo[0] as i32).max(self.ox)..=(hi[0] as i32).min(self.ox + 31) {
                for y in (lo[1] as i32).max(1)..=(hi[1] as i32).min(self.high - 1) {
                    let p = [x as f32 - a[0], y as f32 - a[1], z as f32 - a[2]];
                    let t = ((p[0] * d[0] + p[1] * d[1] + p[2] * d[2]) / l2).clamp(0.0, 1.0);
                    let q = (p[0] - d[0] * t).powi(2) + (p[1] - d[1] * t).powi(2) + (p[2] - d[2] * t).powi(2);
                    let r = ra + (rb - ra) * t;
                    if q < r * r {
                        let s = of(x, y, z);
                        self.put(x, y, z, s);
                    }
                }
            }
        }
    }
    fn ball(&mut self, c: [f32; 3], r: [f32; 3], seed: u32, rag: f32, of: &mut dyn FnMut(&Self, i32, i32, i32) -> Option<State>) {
        for z in ((c[2] - r[2] - 1.0) as i32).max(self.oz)..=((c[2] + r[2] + 1.0) as i32).min(self.oz + 31) {
            for x in ((c[0] - r[0] - 1.0) as i32).max(self.ox)..=((c[0] + r[0] + 1.0) as i32).min(self.ox + 31) {
                let j = if rag > 0.0 { rag * (perlin2(seed, x as f32 * 0.23, z as f32 * 0.23) + 0.6 * hash01(seed as u64, &[x as i64, z as i64]) - 0.3) } else { 0.0 };
                for y in ((c[1] - r[1] - 1.0) as i32).max(1)..=((c[1] + r[1] + 1.0) as i32).min(self.high - 1) {
                    let q = ((x as f32 - c[0]) / r[0]).powi(2) + ((y as f32 - c[1]) / r[1]).powi(2) + ((z as f32 - c[2]) / r[2]).powi(2);
                    if q < 1.0 + j {
                        if let Some(s) = of(self, x, y, z) {
                            self.put(x, y, z, s);
                        }
                    }
                }
            }
        }
    }
    fn tree(&mut self, t: Tree, seed: u64, x: i32, y: i32, z: i32) {
        if x < self.ox - flora::REACH || x > self.ox + 31 + flora::REACH || z < self.oz - flora::REACH || z > self.oz + 31 + flora::REACH {
            return;
        }
        flora::grow(t, seed, false, &mut |a, b, c, s| {
            let was = self.get(x + a, y + b, z + c);
            if matches!(fast()[id(was) as usize].kind, Kind::Air | Kind::Plant | Kind::Layer) || fast()[id(was) as usize].kind == Kind::Leaves && fast()[id(s) as usize].kind != Kind::Leaves {
                self.put(x + a, y + b, z + c, s);
            }
        });
    }
}

/// The bands the dry country is made of, by height.
pub fn band(y: i32, x: i32, z: i32, seed: u32) -> State {
    let k = y as f32 + 3.0 * perlin2(seed ^ 71, x as f32 * 0.011, z as f32 * 0.011);
    [MESA_RED, MESA_RED, MESA_OCHRE, MESA_RED, RED_SANDSTONE, RED_SANDSTONE, MESA_CREAM, MESA_RED, MESA_VIOLET, MESA_OCHRE, MESA_OCHRE, MESA_RED, RED_SANDSTONE, MESA_CREAM, MESA_CREAM, MESA_VIOLET][k.floor().rem_euclid(16.0) as usize]
}

/// Set whatever part of `w` falls in this column. `ground` is the lie of the land before it.
pub fn stamp(m: &Map, w: &Wonder, d: &mut Dig, ground: &dyn Fn(i32, i32) -> i32) {
    let s = m.seed as u32;
    let b = m.biome_at(w.x as f32, w.z as f32);
    let mut r = w.rng();
    let grain = |x: i32, y: i32, z: i32| hash01(w.seed, &[x as i64, y as i64, z as i64]);
    let turn = r.f32() * std::f32::consts::TAU;
    let (ca, sa) = (turn.cos(), turn.sin());
    // along and across
    let axis = |x: i32, z: i32| {
        let (a, b) = ((x - w.x) as f32, (z - w.z) as f32);
        (a * ca + b * sa, b * ca - a * sa)
    };
    let from = |u: f32, v: f32| (w.x as f32 + u * ca - v * sa, w.z as f32 + u * sa + v * ca);
    let dry = matches!(b, Biome::Badlands | Biome::Savanna | Biome::BoneWaste);
    let stone = |x: i32, y: i32, z: i32| -> State {
        if dry {
            band(y, x, z, s)
        } else if b == Biome::Desert {
            [SANDSTONE, SANDSTONE, LIMESTONE, SANDSTONE][(y as usize / 3) % 4]
        } else if matches!(b, Biome::Volcanic) {
            if grain(x / 2, y / 2, z / 2) < 0.2 { CINDER } else { BASALT }
        } else if matches!(b, Biome::Jungle | Biome::Bamboo | Biome::Redwood | Biome::Darkwood) {
            if perlin3(s ^ 72, x as f32 * 0.16, y as f32 * 0.16, z as f32 * 0.16) > 0.08 { MOSS_ROCK } else { LIMESTONE }
        } else if matches!(b, Biome::Peaks | Biome::Alpine | Biome::Tundra | Biome::SnowTaiga | Biome::Heath) {
            if grain(x / 2, y / 2, z / 2) < 0.34 { LICHEN_ROCK } else if (y / 3) % 3 == 0 { GNEISS } else { STONE }
        } else if (y + (4.0 * perlin2(s ^ 73, x as f32 * 0.05, z as f32 * 0.05)) as i32).rem_euclid(9) < 2 {
            CHALK
        } else if grain(x / 2, y / 2, z / 2) < 0.24 {
            MOSS_ROCK
        } else {
            LIMESTONE
        }
    };
    match w.kind {
        Sight::Falls | Sight::Fire => {}
        Sight::Arch => {
            let n = r.int(1, 2);
            for k in 0..n {
                let half = w.r as f32 * if k == 0 { 0.80 } else { 0.42 };
                let high = (w.tall as f32 - 7.0) * if k == 0 { 1.0 } else { 0.55 };
                let off = if k == 0 { 0.0 } else { w.r as f32 * 0.42 };
                let (thick, wide) = (r.range(2.6, 4.0), r.range(3.4, 5.6));
                for (x, z, _) in d.round(w.x, w.z, w.r).collect::<Vec<_>>() {
                    let (u, v) = axis(x, z);
                    let v = v - off + 2.2 * perlin2(s ^ 74, x as f32 * 0.06, z as f32 * 0.06);
                    let q = u / half;
                    if q.abs() > 1.2 || v.abs() > wide * 2.4 {
                        continue;
                    }
                    let g = ground(x, z);
                    let c = high * (1.0 - q * q);
                    let lean = (2.0 * high * q / half).hypot(1.0);
                    let grow = 1.0 + 1.1 * q * q;
                    for y in (w.y - 6).min(g - 2)..=(w.y + w.tall) {
                        let e = (y as f32 - w.y as f32 - c) / lean;
                        let rag = 0.34 * perlin3(s ^ 75, x as f32 * 0.14, y as f32 * 0.14, z as f32 * 0.14);
                        if (e / (thick * grow)).powi(2) + (v / (wide * grow)).powi(2) < 1.0 + rag {
                            d.put(x, y, z, stone(x, y, z));
                        }
                    }
                }
            }
        }
        Sight::Towers | Sight::Stacks | Sight::Hoodoos => {
            let sea = w.kind == Sight::Stacks;
            let thin = w.kind == Sight::Hoodoos;
            let n = if thin { r.int(16, 34) } else if sea { r.int(3, 7) } else { r.int(9, 19) };
            for i in 0..n {
                let mut q = Rng::new(hash(w.seed, &[i as i64]));
                let l = (q.f32().sqrt()) * (w.r as f32 - 14.0).max(8.0);
                let a = q.f32() * 6.283;
                let (cx, cz) = (w.x + (a.cos() * l) as i32, w.z + (a.sin() * l) as i32);
                let (rad, high) = if thin { (q.range(1.3, 2.7), q.range(7.0, 26.0)) } else if sea { (q.range(4.0, 9.0), q.range(14.0, 40.0)) } else { (q.range(5.0, 12.0), q.range(22.0, 70.0)) };
                let reach = rad as i32 + 5;
                if cx + reach < d.ox || cx - reach > d.ox + 31 || cz + reach < d.oz || cz - reach > d.oz + 31 {
                    continue;
                }
                let foot = if sea { SEA as i32 } else { ground(cx, cz) };
                let top = foot + high as i32;
                for (x, z, l) in d.round(cx, cz, reach).collect::<Vec<_>>() {
                    let g = ground(x, z).min(foot);
                    let mut peak = 0;
                    for y in g - 2..=top + 2 {
                        let t = (y - foot) as f32 / high;
                        let rag = 1.0 + 0.34 * perlin3(s ^ 76, x as f32 * 0.15, y as f32 * 0.09, z as f32 * 0.15);
                        let r = if thin {
                            // a cap of harder rock keeps the rain off its neck
                            rad * if t > 0.84 && t < 0.98 { 1.62 } else { 1.12 - 0.45 * (t * 3.0).sin().abs() * 0.8 }
                        } else {
                            // undercut at the foot, blunt at the top
                            rad * (1.0 - 0.20 * t.max(0.0)) * if t > 0.9 { (1.0 - (t - 0.9) * 6.0).max(0.0).sqrt() } else if t < 0.10 && sea { 0.82 } else { 1.0 }
                        };
                        if l < r * rag {
                            d.put(x, y, z, stone(x, y, z));
                            peak = y;
                        }
                    }
                    if peak > foot + 4 && !thin && !dry {
                        // something always gets a hold on top
                        let j = grain(x, 1, z);
                        d.put(x, peak, z, if j < 0.75 { GRASS } else { MOSS });
                        if j < 0.4 {
                            d.put(x, peak + 1, z, if j < 0.2 { FERN } else { TALL_GRASS });
                        }
                        if l > rad * 0.72 && j > 0.62 {
                            // and hangs over the edge
                            for y in 1..(3.0 + j * 9.0) as i32 {
                                for (dx, dz) in DIR {
                                    if d.get(x + dx, peak - y, z + dz) == AIR && d.get(x, peak - y, z) != AIR {
                                        d.put(x + dx, peak - y, z + dz, HANGING_MOSS);
                                    }
                                }
                            }
                        }
                    }
                }
                if !thin && !dry && rad > 4.5 {
                    let t = match b { Biome::Jungle => Tree::JungleTree, Biome::Bamboo => Tree::Pine, Biome::Badlands | Biome::Desert => Tree::DryBush, _ => if m.temp[m.ix(w.x / 32, w.z / 32)] < 0.4 { Tree::Pine } else { Tree::Olive } };
                    d.tree(t, q.next_u64(), cx, top - 1, cz);
                }
            }
        }
        Sight::Giant => {
            // it lay down on its side, a long time before anybody
            let half = w.r as f32 - 10.0;
            let n = (half / 4.4) as i32;
            let mut bone = |x: i32, y: i32, z: i32| if grain(x, y, z) < 0.07 { CRACKED_EARTH } else { BIO_BONE };
            let base = w.y as f32;
            let bend = r.range(-0.5, 0.5);
            let spine = |t: f32| {
                let (x, z) = from(t * half * 0.86 - 4.0, bend * half * 0.35 * (t * t));
                [x, base + 1.0 + 1.6 * (t * 2.2).cos(), z]
            };
            for i in 0..n * 4 {
                let t = i as f32 / (n * 4 - 1) as f32 * 2.0 - 1.0;
                let a = spine(t);
                d.rod(a, spine(t + 0.5 / n as f32), 1.3, 1.2, &mut bone);
                if i % 3 == 0 {
                    d.rod(a, [a[0], a[1] + 2.6, a[2]], 0.8, 0.5, &mut bone);
                }
            }
            for i in 0..n {
                let t = i as f32 / (n - 1) as f32 * 1.5 - 0.86;
                let a = spine(t);
                let w = (1.0 - (t + 0.1).abs().powf(2.2)).max(0.0);
                let (out, up) = (4.0 + 8.5 * w, 6.0 + 15.0 * w);
                for side in [-1.0f32, 1.0] {
                    // up, out, and over
                    let mut p = a;
                    for k in 1..=9 {
                        let u = k as f32 / 9.0;
                        let v = side * out * (u * 2.55).sin() * if u > 0.8 { 0.92 } else { 1.0 };
                        let q = [a[0] - v * sa, a[1] + up * (1.0 - (u * 1.62).cos()) * 0.62, a[2] + v * ca];
                        d.rod(p, q, 1.02 - 0.34 * u, 0.98 - 0.34 * u, &mut bone);
                        p = q;
                    }
                }
            }
            // the skull, and what looks out of it
            let c = spine(1.12);
            let k = [c[0] + ca * 5.0, base + 4.0, c[2] + sa * 5.0];
            d.ball(k, [6.6, 5.4, 6.6], s ^ 77, 0.10, &mut |_, x, y, z| Some(bone(x, y, z)));
            d.ball([k[0], k[1] - 1.0, k[2]], [4.6, 3.4, 4.6], 0, 0.0, &mut |_, _, _, _| Some(AIR));
            for side in [-1.0f32, 1.0] {
                let e = [k[0] + ca * 5.0 - side * sa * 2.7, k[1] + 1.2, k[2] + sa * 5.0 + side * ca * 2.7];
                d.ball(e, [2.1, 1.7, 2.1], 0, 0.0, &mut |_, _, _, _| Some(AIR));
            }
            for q in -4i32..=4 {
                let (x, z) = ((k[0] + ca * 6.4 - q as f32 * sa).round() as i32, (k[2] + sa * 6.4 + q as f32 * ca).round() as i32);
                d.put(x, w.y + 1, z, if q % 2 == 0 { BIO_BONE } else { AIR });
                d.put(x, w.y + 2, z, AIR);
            }
        }
        Sight::Crystals => {
            let n = r.int(9, 17);
            let of = if b == Biome::Volcanic { OBSIDIAN } else { [CRYSTAL_BLUE, CRYSTAL_GREEN, CRYSTAL][r.below(3)] };
            for i in 0..n {
                let mut q = Rng::new(hash(w.seed, &[i as i64, 3]));
                let l = q.f32().sqrt() * w.r as f32 * 0.55;
                let a = q.f32() * 6.283;
                let (x, z) = (w.x as f32 + a.cos() * l, w.z as f32 + a.sin() * l);
                let long = q.range(7.0, 28.0) * (1.0 - l / w.r as f32 * 0.7);
                let lean = q.range(0.05, 0.62) * long;
                let y = ground(x as i32, z as i32) as f32 - 2.0;
                let r = q.range(1.0, 2.7);
                d.rod([x, y, z], [x + a.cos() * lean, y + long, z + a.sin() * lean], r, r * 0.42, &mut |x, y, z| if of == OBSIDIAN && grain(x, y, z) < 0.1 { MAGMA } else { of });
            }
            for (x, z, l) in d.round(w.x, w.z, w.r * 3 / 4).collect::<Vec<_>>() {
                let g = ground(x, z);
                let j = grain(x, 0, z);
                if j < 0.55 * (1.0 - l / w.r as f32) && fast()[id(d.get(x, g, z)) as usize].flags & f::OPAQUE != 0 {
                    d.put(x, g, z, if j < 0.2 { of } else { SLATE_ROCK });
                    if j < 0.05 {
                        d.put(x, g + 1, z, of);
                    }
                }
            }
        }
        Sight::GreatTree => great_tree(w, b, d, ground, &mut r),
        Sight::Cavern => cavern(m, w, b, d, ground),
        Sight::Springs => {
            // steps of white stone, each a basin, the hottest at the top
            let high = r.range(4.0, 6.4);
            let lie = |x: i32, z: i32| {
                let l = ((x - w.x) as f32).hypot((z - w.z) as f32);
                let lump = 0.24 * perlin2(s ^ 78, x as f32 * 0.075, z as f32 * 0.075) + 0.07 * perlin2(s ^ 79, x as f32 * 0.19, z as f32 * 0.19);
                (1.0 - l / w.r as f32 + lump).clamp(0.0, 1.0) * high
            };
            for (x, z, _) in d.round(w.x, w.z, w.r).collect::<Vec<_>>() {
                let g = ground(x, z);
                let e = lie(x, z);
                let step = e.floor() as i32;
                let y = w.y + step;
                if step < 1 {
                    if e > 0.12 && grain(x, 0, z) < 0.3 + e * 0.7 {
                        d.put(x, g, z, TRAVERTINE);
                    }
                    continue;
                }
                for q in (w.y - 3).min(g)..=y {
                    d.put(x, q, z, TRAVERTINE);
                }
                for q in y + 1..=g.max(y) {
                    d.put(x, q, z, AIR);
                }
                // a rim runs along every edge where the next step down begins, and holds the water in
                if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|(a, b)| lie(x + a, z + b).floor() as i32 >= step) {
                    d.put(x, y, z, WATER);
                    d.put(x, y - 1, z, if step as f32 >= high - 2.0 && grain(x, 5, z) < 0.5 { ORE_SULFUR } else { TRAVERTINE });
                }
            }
        }
        Sight::Crater => {
            for (x, z, l) in d.round(w.x, w.z, w.r).collect::<Vec<_>>() {
                let g = ground(x, z);
                let t = l / (w.r as f32 * 0.74 + 3.0 * perlin2(s ^ 80, x as f32 * 0.08, z as f32 * 0.08));
                let y = w.bowl(s, x, z, g);
                for q in (y + 1)..=(g + 2) {
                    d.put(x, q, z, AIR);
                }
                let j = grain(x, 2, z);
                for q in (y - 3).min(g)..=y {
                    d.put(x, q, z, if t < 0.30 { OBSIDIAN } else if t < 0.62 { if j < 0.5 { CINDER } else { ASH } } else if j < 0.3 { CRACKED_EARTH } else { SLATE_ROCK });
                }
            }
            // what fell
            let c = [w.x as f32, w.y as f32 - w.r as f32 * 0.32 + 1.0, w.z as f32];
            d.ball(c, [3.4, 2.9, 3.0], s ^ 82, 0.3, &mut |_, x, y, z| Some(match (grain(x, y, z) * 9.0) as i32 { 0 | 1 => ORE_SAPPHIRE, 2 => MAGMA, 3..=5 => ORE_IRON, _ => OBSIDIAN }));
        }
        Sight::Spires => {
            let n = r.int(9, 20);
            for i in 0..n {
                let mut q = Rng::new(hash(w.seed, &[i as i64, 5]));
                let l = q.f32().sqrt() * w.r as f32 * 0.8;
                let a = q.f32() * 6.283;
                let (x, z) = (w.x as f32 + a.cos() * l, w.z as f32 + a.sin() * l);
                let long = q.range(9.0, 44.0) * (1.0 - l / w.r as f32 * 0.6);
                let y = ground(x as i32, z as i32) as f32 - 3.0;
                let (lx, lz) = (q.range(-0.14, 0.14) * long, q.range(-0.14, 0.14) * long);
                d.rod([x, y, z], [x + lx, y + long, z + lz], 1.2 + long * 0.075, 0.5, &mut |x, y, z| if grain(x, y / 3, z) < 0.5 { GLACIER } else { PACKED_ICE });
            }
        }
        Sight::Carcass => carcass(w, d, ground, turn, &mut r),
        Sight::Ring => {
            for (x, z, l) in d.round(w.x, w.z, w.r - 3).collect::<Vec<_>>() {
                let g = ground(x, z);
                let j = grain(x, 0, z);
                if j < 1.3 - l / (w.r - 3) as f32 {
                    d.put(x, g, z, if j < 0.7 { MYCELIUM } else { PODZOL });
                    d.put(x, g + 1, z, if j < 0.05 { MUSHROOM_BROWN } else if j < 0.10 { GLOWCAP } else if j < 0.13 { MUSHROOM } else { AIR });
                }
            }
            let n = r.int(9, 13);
            for i in 0..n {
                let a = i as f32 / n as f32 * 6.283;
                let l = w.r as f32 * 0.62;
                let (x, z) = (w.x + (a.cos() * l) as i32, w.z + (a.sin() * l) as i32);
                d.tree(if i % 3 == 1 { Tree::BlueShroom } else { Tree::Shroom }, hash(w.seed, &[i as i64]), x, ground(x, z) + 1, z);
            }
            // the old one in the middle
            let (y, high) = (w.y as f32, r.range(18.0, 27.0));
            d.rod([w.x as f32, y - 2.0, w.z as f32], [w.x as f32 + 1.0, y + high, w.z as f32], 3.2, 1.7, &mut |_, _, _| SHROOM_STEM);
            let rad = high * 0.44;
            let top = y + high;
            for (x, z, l) in d.round(w.x + 1, w.z, rad as i32 + 1).collect::<Vec<_>>() {
                if l > rad {
                    continue;
                }
                let up = (1.0 - (l / rad).powi(2)).max(0.0).sqrt() * rad * 0.62;
                let edge = if l > rad - 2.0 { 3 } else { 0 };
                for q in (top + up) as i32 - 1 - edge..=(top + up) as i32 {
                    let spot = hash01(w.seed, &[x as i64 / 3, z as i64 / 3]) < 0.17;
                    d.put(x, q, z, if spot { SHROOM_STEM } else { SHROOM_RED });
                }
                if grain(x, 9, z) < 0.05 && l > 3.0 {
                    for q in 1..(2.0 + 9.0 * grain(x, 8, z)) as i32 {
                        d.put(x, (top + up) as i32 - 1 - edge - q, z, GLOW_VINE);
                    }
                }
            }
        }
        Sight::Oasis => {
            let pool = w.r as f32 * 0.46;
            let level = w.y - 1;
            for (x, z, l) in d.round(w.x, w.z, w.r).collect::<Vec<_>>() {
                let g = ground(x, z);
                let e = l + 3.4 * perlin2(s ^ 84, x as f32 * 0.09, z as f32 * 0.09);
                let j = grain(x, 0, z);
                if e < pool {
                    let bed = level - (3.6 * (1.0 - e / pool)) as i32 - 1;
                    for q in bed + 1..=g.max(level) + 3 {
                        d.put(x, q, z, if q <= level { WATER } else { AIR });
                    }
                    for q in bed - 2..=bed {
                        d.put(x, q, z, if j < 0.3 { CLAY } else { SAND });
                    }
                } else if e < pool + 9.0 {
                    // green for as far as the water seeps
                    let t = (e - pool) / 9.0;
                    let y = (level as f32 + 1.0 + (g as f32 - level as f32 - 1.0) * t * t) as i32;
                    for q in y + 1..=g + 1 {
                        d.put(x, q, z, AIR);
                    }
                    for q in (y - 3).min(g)..=y {
                        d.put(x, q, z, if q == y && j > t { GRASS } else { SAND });
                    }
                    if j > t {
                        d.put(x, y + 1, z, if j < 0.25 + t * 0.5 { REED } else if j < 0.7 { TALL_GRASS } else if j > 0.94 { ALOE_BLOOM } else { AIR });
                    }
                }
            }
            let n = r.int(6, 12);
            for i in 0..n {
                let a = i as f32 / n as f32 * 6.283 + r.range(-0.3, 0.3);
                let l = pool + r.range(3.0, 7.5);
                let (x, z) = (w.x + (a.cos() * l) as i32, w.z + (a.sin() * l) as i32);
                let seed = r.next_u64();
                let t = ((l - pool) / 9.0).powi(2);
                d.tree(Tree::Palm, seed, x, level + 2 + ((ground(x, z) - level - 1) as f32 * t) as i32, z);
            }
        }
        Sight::Causeway => {
            for (x, z, l) in d.round(w.x, w.z, w.r).collect::<Vec<_>>() {
                // six-sided, near enough: every other row shifted half a column
                let row = z.div_euclid(3);
                let col = (x + (row & 1) * 2).div_euclid(4);
                let j = hash01(w.seed, &[col as i64, row as i64]);
                let t = 1.0 - l / w.r as f32;
                let up = (t * 17.0 * (0.45 + 0.75 * j)) as i32;
                let g = ground(x, z).max(if b == Biome::Volcanic { 0 } else { SEA as i32 - 3 });
                if up < 1 {
                    continue;
                }
                let seam = (x + (row & 1) * 2).rem_euclid(4) == 0 || z.rem_euclid(3) == 0;
                for y in g - 4..=g + up {
                    d.put(x, y, z, if seam && y > g && grain(x, y, z) < 0.10 { SLATE_ROCK } else { BASALT });
                }
            }
        }
    }
    // whatever stands about in it stands level, with room to get at it
    for h in w.holders(s) {
        for (x, z) in (-1..=1).flat_map(|b| (-1..=1).map(move |a| (h.x + a, h.z + b))) {
            (h.y..h.y + 3).for_each(|y| d.put(x, y, z, AIR));
            if d.get(x, h.y - 1, z) == AIR {
                d.put(x, h.y - 1, z, if w.kind == Sight::Crater { OBSIDIAN } else { BIO_PLATE });
            }
        }
    }
}

/// One tree that got away with it: hollow, with a way up the inside and a floor under the crown.
fn great_tree(w: &Wonder, b: Biome, d: &mut Dig, ground: &dyn Fn(i32, i32) -> i32, r: &mut Rng) {
    let (log, leaf) = match b {
        Biome::Redwood => (REDWOOD_LOG, LEAVES_REDWOOD),
        Biome::Jungle => (JUNGLE_LOG, LEAVES_JUNGLE),
        Biome::CherryGrove => (CHERRY_LOG, LEAVES_CHERRY),
        Biome::Jacaranda => (JACARANDA_LOG, LEAVES_JACARANDA),
        Biome::GoldenWood => (BIRCH_LOG, LEAVES_GOLD),
        Biome::MapleWood => (OAK_LOG, LEAVES_CRIMSON),
        Biome::Darkwood => (DARK_LOG, LEAVES_OAK),
        Biome::Savanna | Biome::Steppe => (ACACIA_LOG, LEAVES_ACACIA),
        Biome::Heath => (PINE_LOG, LEAVES_PINE),
        _ => (OAK_LOG, LEAVES_OAK),
    };
    let (cx, cz) = (w.x as f32, w.z as f32);
    let y0 = w.y;
    let high = w.tall - 18;
    let s = w.seed as u32;
    let (r0, r1) = (r.range(6.4, 7.8), r.range(4.6, 5.4));
    // buttresses
    let mut wood = |_: i32, _: i32, _: i32| log;
    for i in 0..9 {
        let a = i as f32 * 0.698 + r.range(-0.15, 0.15);
        let l = r.range(11.0, 17.0);
        let (x, z) = (cx + a.cos() * l, cz + a.sin() * l);
        let g = ground(x as i32, z as i32) as f32;
        d.rod([cx + a.cos() * 4.0, y0 as f32 + r.range(5.0, 11.0), cz + a.sin() * 4.0], [x, g - 1.0, z], 2.5, 0.9, &mut wood);
    }
    // trunk
    for (x, z, l) in d.round(w.x, w.z, 10).collect::<Vec<_>>() {
        for y in y0 - 6..=y0 + high {
            let t = (y - y0).max(0) as f32 / high as f32;
            let rad = r0 + (r1 - r0) * t.min(1.0) + 1.6 * (1.0 - t * 8.0).max(0.0) + 0.7 * perlin3(s, x as f32 * 0.3, y as f32 * 0.05, z as f32 * 0.3);
            if l < rad {
                d.put(x, y, z, log);
            }
        }
    }
    // boughs, and the clouds of leaf they carry
    let mut ends = vec![];
    let n = 11;
    for i in 0..n {
        let a = i as f32 * 2.4 + r.range(-0.2, 0.2);
        let t = i as f32 / n as f32;
        let from = y0 as f32 + high as f32 * (0.58 + 0.40 * t);
        let l = r.range(13.0, 22.0) * (1.0 - 0.35 * t);
        let mid = [cx + a.cos() * l * 0.55, from + r.range(2.0, 5.0), cz + a.sin() * l * 0.55];
        let e = [cx + a.cos() * l, from + r.range(4.0, 10.0), cz + a.sin() * l];
        d.rod([cx, from, cz], mid, 2.6, 1.8, &mut wood);
        d.rod(mid, e, 1.8, 0.9, &mut wood);
        ends.push((e, r.range(6.5, 9.5)));
        let c = a + 0.8;
        let f = [mid[0] + c.cos() * 6.0, mid[1] + 4.0, mid[2] + c.sin() * 6.0];
        d.rod(mid, f, 1.3, 0.8, &mut wood);
        ends.push((f, r.range(5.0, 7.0)));
    }
    ends.push(([cx, (y0 + high) as f32 + 5.0, cz], 11.5));
    for (i, (e, rad)) in ends.iter().enumerate() {
        d.ball([e[0], e[1] + 1.5, e[2]], [*rad, rad * 0.52, *rad], s ^ i as u32, 0.42, &mut |d, x, y, z| (d.get(x, y, z) == AIR && y as f32 >= e[1] - 1.0 - 2.0 * hash01(s as u64, &[x as i64, z as i64])).then_some(leaf));
    }
    // it is hollow. A stair goes round and round to a floor among the boughs
    let deck = y0 + (high as f32 * 0.72) as i32;
    for (x, z, l) in d.round(w.x, w.z, 6).collect::<Vec<_>>() {
        let a = ((z - w.z) as f32).atan2((x - w.x) as f32) / 6.2832 + 0.5;
        for y in y0 + 1..=deck + 4 {
            let t = (y - y0) as f32 / high as f32;
            let inner = (r0 + (r1 - r0) * t - 1.7).max(2.6);
            if l >= inner {
                continue;
            }
            let mut v = AIR;
            // sixteen up to a turn, so there is always room overhead
            let k = ((y - y0) as f32 / 16.0 - a).rem_euclid(1.0) * 16.0;
            if l > 0.9 && y < deck && k < 1.0 {
                v = if y % 2 == 0 { OAK } else { DARK_OAK };
            } else if l <= 0.9 && y < deck {
                v = log;
            }
            if y == deck && (l < 0.9 || (l > 0.9 && (a * 16.0 - (deck - y0) as f32).rem_euclid(16.0) < 11.0)) {
                v = OAK;
            }
            if v == AIR && l > inner - 1.0 && y % 9 == 5 && hash01(s as u64, &[y as i64, (a * 4.0) as i64]) < 0.5 {
                v = GLOW_MOSS;
            }
            d.put(x, y, z, v);
        }
    }
    // doors where the roots part, windows at the top
    for (dx, dz, y, tall) in [(1, 0, y0 + 1, 4), (-1, 0, y0 + 1, 4), (0, 1, deck + 1, 3), (0, -1, deck + 1, 3), (1, 0, deck + 1, 3)] {
        for k in 2..14 {
            for v in -1..=1i32 {
                let (x, z) = (w.x + dx * k + dz * v, w.z + dz * k + dx * v);
                if d.get(x, y, z) == log || d.get(x, y + 1, z) == log {
                    for q in 0..tall - (v != 0) as i32 {
                        if y + q > ground(x, z) {
                            d.put(x, y + q, z, AIR);
                        }
                    }
                }
            }
        }
    }
}

/// Which way a fallen walker points, and half of how long it is.
fn lies(w: &Wonder) -> (f32, f32) {
    let mut r = w.rng();
    (r.f32() * std::f32::consts::TAU, r.range(21.0, 27.0))
}
/// A walker of the Husbandry that never got home. The door it opened for others is still open.
fn carcass(w: &Wonder, d: &mut Dig, ground: &dyn Fn(i32, i32) -> i32, turn: f32, r: &mut Rng) {
    let s = w.seed as u32;
    let (ca, sa) = (turn.cos(), turn.sin());
    let half = r.range(21.0, 27.0);
    let (wide, high) = (r.range(7.6, 9.4), r.range(7.4, 9.0));
    let base = w.y as f32 + 2.0;
    let at = |u: f32, y: f32, v: f32| [w.x as f32 + u * ca - v * sa, y, w.z as f32 + u * sa + v * ca];
    let grain = |x: i32, y: i32, z: i32| hash01(w.seed, &[x as i64, y as i64, z as i64]);
    // legs first, so the body sits over their roots
    for i in 0..6 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let u = (i / 2) as f32 * half * 0.52 - half * 0.5;
        let hip = at(u, base + 3.0, side * wide * 0.8);
        let up = r.range(9.0, 17.0);
        let knee = at(u + r.range(-5.0, 5.0), base + up, side * (wide + r.range(5.0, 8.0)));
        let out = side * (wide + r.range(11.0, 15.0));
        let toe = at(u + r.range(-7.0, 7.0), 0.0, out);
        let toe = [toe[0], ground(toe[0] as i32, toe[2] as i32) as f32, toe[2]];
        d.rod(hip, knee, 1.9, 1.3, &mut |x, y, z| if grain(x, y, z) < 0.4 { RUST_HEAVY } else { BIO_SPINE });
        if i != 3 {
            d.rod(knee, toe, 1.4, 0.7, &mut |x, y, z| if grain(x, y, z) < 0.3 { RUST_PLATE } else { BIO_BONE });
        }
        d.ball(knee, [2.1, 2.1, 2.1], 0, 0.0, &mut |_, _, _, _| Some(RIVETED));
    }
    // the hull: ribs outside, meat inside, and a floor you can walk
    let floor = w.y;
    for (x, z, _) in d.round(w.x, w.z, half as i32 + 3).collect::<Vec<_>>() {
        let (a, b) = ((x - w.x) as f32, (z - w.z) as f32);
        let (u, v) = (a * ca + b * sa, b * ca - a * sa);
        let along = 1.0 - (u / half).powi(2);
        if along <= 0.0 {
            continue;
        }
        let k = along.powf(0.42);
        for y in (base - high) as i32..=(base + high * 1.2) as i32 {
            let q = ((v / (wide * k)).powi(2) + ((y as f32 - base) / (high * k)).powi(2)).sqrt();
            if q > 1.0 {
                continue;
            }
            let skin = q > 1.0 - 1.7 / (high * k).max(2.0);
            let rib = (u + 100.0).rem_euclid(4.0) < 1.0;
            let hole = perlin3(s, x as f32 * 0.11, y as f32 * 0.11, z as f32 * 0.11) > 0.30 && y as f32 > base - 1.0;
            let v = if skin {
                if rib { BIO_RIB } else if hole { AIR } else if grain(x / 2, y / 2, z / 2) < 0.36 { RUST_HEAVY } else { BIO_PLATE }
            } else if y <= floor {
                if (x + z) % 5 == 0 { BIO_VEIN } else if grain(x, y, z) < 0.3 { BIO_SINEW } else { BIO_FLESH }
            } else if rib && q > 0.80 {
                BIO_CONDUIT
            } else if y == floor + 1 && grain(x, 1, z) < 0.045 {
                [SKULLS, BIO_SAC, BIO_BONE, RUST_PLATE][(grain(x, 2, z) * 4.0) as usize % 4]
            } else if q > 0.66 && y as f32 > base + 1.0 && grain(x, 3, z) < 0.10 {
                // what still hangs from the rail
                if grain(x, 4, z) < 0.5 { CHAIN } else { st(BIO_SINEW, shape::THIN) }
            } else {
                AIR
            };
            d.put(x, y, z, v);
        }
    }
    // it looked where it was going
    let head = at(half + 1.0, base + 1.5, 0.0);
    d.ball(head, [5.0, 4.4, 5.0], s ^ 9, 0.12, &mut |_, x, y, z| Some(if grain(x, y, z) < 0.3 { BIO_BONE } else { BIO_PLATE }));
    for i in 0..7 {
        let a = i as f32 * 0.9;
        let e = at(half + 5.2, base + 1.6 + a.sin() * 2.2, a.cos() * 2.6);
        d.put(e[0].round() as i32, e[1].round() as i32, e[2].round() as i32, BIO_EYE);
    }
    for i in -3i32..=3 {
        let e = at(half + 4.6, base - 2.2, i as f32);
        d.put(e[0].round() as i32, e[1].round() as i32, e[2].round() as i32, BIO_TEETH);
    }
    // the hatch in its flank is as wide as a cart, and stands open
    for u in -2i32..=2 {
        for k in 0..9 {
            let e = at(u as f32, 0.0, wide - 4.0 + k as f32);
            let (x, z) = (e[0].round() as i32, e[2].round() as i32);
            let g = ground(x, z);
            for y in floor + 1..=floor + 4 {
                d.put(x, y, z, AIR);
            }
            if k > 3 && g < floor {
                d.put(x, floor, z, TREAD_PLATE);
            }
            if k > 3 && g > floor {
                for y in floor + 1..=g + 2 {
                    d.put(x, y, z, AIR);
                }
                d.put(x, floor, z, TREAD_PLATE);
            }
        }
    }
}

/// How a cavern lies: `(middle x, z, floor, half width, height, mouth x, z)`.
pub fn hall(w: &Wonder) -> (f32, f32, f32, f32, f32, f32, f32) {
    let mut r = Rng::new(hash(w.seed, &[0xCA]));
    let a = r.f32() * 6.283;
    let wide = w.r as f32 * r.range(0.40, 0.52);
    let off = w.r as f32 - wide - 2.0;
    let floor = (w.y as f32 - r.range(30.0, 46.0)).max(13.0);
    let high = (w.y as f32 - floor - 8.0).min(r.range(18.0, 34.0)).max(9.0);
    (w.x as f32 + a.cos() * off, w.z as f32 + a.sin() * off, floor, wide, high, w.x as f32, w.z as f32)
}

/// A hall under the ground with a lake in it, and a passage up to the daylight that a person can walk.
fn cavern(m: &Map, w: &Wonder, b: Biome, d: &mut Dig, ground: &dyn Fn(i32, i32) -> i32) {
    let s = w.seed as u32;
    let (hx, hz, floor, wide, high, mx, mz) = hall(w);
    let kind = super::deep::Under::of_hall(b, m.temp[m.ix(w.x / 32, w.z / 32)], w.seed);
    for (x, z, l) in d.round(hx as i32, hz as i32, wide as i32 + 5).collect::<Vec<_>>() {
        let e = l / wide + 0.22 * perlin2(s ^ 1, x as f32 * 0.07, z as f32 * 0.07);
        if e >= 1.0 {
            continue;
        }
        let k = (1.0 - e * e).max(0.0).sqrt();
        let y0 = floor + 2.4 * perlin2(s ^ 2, x as f32 * 0.045, z as f32 * 0.045) + 5.0 * e.powi(6) - 1.4;
        let y1 = floor + high * k * (0.86 + 0.24 * perlin2(s ^ 3, x as f32 * 0.09, z as f32 * 0.09));
        // stone left standing
        let pillar = perlin2(s ^ 4, x as f32 * 0.13, z as f32 * 0.13) > 0.52;
        let sky = ground(x, z) - 6;
        for y in (y0 as i32 + 1)..=(y1 as i32).min(sky) {
            if !pillar {
                d.put(x, y, z, if (y as f32) <= floor - 1.5 { kind.pool() } else { AIR });
            }
        }
    }
    // the way down: round and round a well until what is left can be walked straight, and nowhere
    // steeper than a stair
    const FALL: f32 = 0.60;
    const WELL: f32 = 9.0;
    let (dx, dz) = (hx - mx, hz - mz);
    let far = dx.hypot(dz).max(1.0);
    let (nx, nz) = (dx / far, dz / far);
    let drop = w.y as f32 - floor;
    // it starts at the mouth and turns about a point to one side of it
    let (cx, cz) = (mx - nz * WELL, mz + nx * WELL);
    let from = (mz - cz).atan2(mx - cx);
    let end = |turn: f32| (cx + (from + turn).cos() * WELL, cz + (from + turn).sin() * WELL);
    let goal = (hx - nx * wide * 0.45, hz - nz * wide * 0.45);
    let rest = |turn: f32| { let p = end(turn); (goal.0 - p.0).hypot(goal.1 - p.1) };
    let mut turn = 0.0;
    while turn * WELL + rest(turn) < drop / FALL {
        turn += 0.1;
    }
    let (round, straight) = (turn * WELL, rest(turn));
    let out = end(turn);
    let steps = ((round + straight) * 2.0) as i32;
    for i in 0..=steps {
        let l = i as f32 * 0.5;
        let (x, z) = if l < round { end(l / WELL) } else { let t = (l - round) / straight.max(0.1); (out.0 + (goal.0 - out.0) * t, out.1 + (goal.1 - out.1) * t) };
        let y = (w.y as f32 - l * FALL).max(floor).floor() as i32;
        let r = 2.5 + 0.7 * perlin2(s ^ 5, l * 0.13, 3.0) + if l < 5.0 { 1.4 } else { 0.0 };
        for (a, c, l) in d.round(x as i32, z as i32, 4).collect::<Vec<_>>() {
            if l > r {
                continue;
            }
            let up = (4.6 * (1.0 - (l / (r + 0.6)).powi(2)).max(0.0).sqrt()) as i32;
            for q in y + 1..=y + 1 + up {
                // (never into the lake it leads to)
                if d.get(a, q, c) != kind.pool() {
                    d.put(a, q, c, AIR);
                }
            }
            if d.get(a, y, c) == AIR {
                d.put(a, y, c, STONE);
            }
        }
    }
    // the mouth is a hole in the ground with ferns round it, or whatever passes for ferns here
    for (x, z, l) in d.round(w.x, w.z, 9).collect::<Vec<_>>() {
        let g = ground(x, z);
        let j = hash01(w.seed, &[x as i64, z as i64]);
        if l > 3.0 && j < 0.34 && d.get(x, g, z) != AIR {
            for y in 0..=(j * 7.0) as i32 {
                d.put(x, g + y, z, if j < 0.2 { MOSS_ROCK } else { STONE });
            }
        }
    }
}

/// Rough boxes for the horizon.
pub fn outline(m: &Map, w: &Wonder, out: &mut Vec<super::far::Mass>) {
    use super::far::Mass;
    let c = |s: State| super::tex::mean(fast()[id(s) as usize].layers[1]);
    let b = m.biome_at(w.x as f32, w.z as f32);
    let rock = match b { Biome::Badlands | Biome::Savanna | Biome::BoneWaste => c(MESA_RED), Biome::Desert => c(SANDSTONE), Biome::Volcanic => c(BASALT), _ => c(LIMESTONE) };
    let mut put = |x: f32, z: f32, y0: f32, y1: f32, r: f32, taper: f32, wall: Rgb, roof: Rgb| out.push(Mass { lo: [x - r, y0, z - r], hi: [x + r, y1, z + r], wall, roof, taper, windows: false, glow: false });
    let (x, z, y) = (w.x as f32, w.z as f32, w.y as f32);
    let green = c(LEAVES_JUNGLE).lerp(Rgb(70, 110, 40), 0.5);
    match w.kind {
        Sight::Arch => {
            let mut r = w.rng();
            let a = r.f32() * std::f32::consts::TAU;
            let half = w.r as f32 * 0.8;
            for k in -3i32..=3 {
                let u = k as f32 / 3.4;
                let top = y + (w.tall as f32 - 7.0) * (1.0 - u * u) + 3.0;
                put(x + a.cos() * u * half, z + a.sin() * u * half, if k.abs() == 3 { y - 2.0 } else { top - 9.0 }, top, 5.0, 0.0, rock, rock);
            }
        }
        Sight::Towers | Sight::Stacks | Sight::Hoodoos => {
            let mut r = w.rng();
            r.f32();
            let (sea, thin) = (w.kind == Sight::Stacks, w.kind == Sight::Hoodoos);
            let n = if thin { r.int(16, 34) } else if sea { r.int(3, 7) } else { r.int(9, 19) };
            for i in 0..n {
                let mut q = Rng::new(hash(w.seed, &[i as i64]));
                let l = (q.f32().sqrt()) * (w.r as f32 - 14.0).max(8.0);
                let a = q.f32() * 6.283;
                let (rad, high) = if thin { (q.range(1.3, 2.7), q.range(7.0, 26.0)) } else if sea { (q.range(4.0, 9.0), q.range(14.0, 40.0)) } else { (q.range(5.0, 12.0), q.range(22.0, 70.0)) };
                let foot = if sea { SEA } else { y };
                put(x + a.cos() * l, z + a.sin() * l, foot - 6.0, foot + high, rad * 0.9, 0.16, rock, if thin || b == Biome::Badlands { rock } else { green });
            }
        }
        Sight::GreatTree => {
            let leaf = match b { Biome::CherryGrove => c(LEAVES_CHERRY), Biome::Jacaranda => c(LEAVES_JACARANDA), Biome::GoldenWood => c(LEAVES_GOLD), Biome::MapleWood => c(LEAVES_CRIMSON), _ => Rgb(62, 98, 40) };
            let high = w.tall as f32 - 18.0;
            put(x, z, y, y + high, 6.0, 0.2, c(OAK_LOG), c(OAK_LOG));
            put(x, z, y + high * 0.72, y + high + 4.0, 21.0, 0.22, leaf, leaf);
            put(x, z, y + high + 4.0, y + high + 13.0, 12.0, 0.35, leaf, leaf);
        }
        Sight::Crystals => put(x, z, y - 1.0, y + 22.0, w.r as f32 * 0.26, 0.6, c(CRYSTAL_BLUE), c(CRYSTAL_BLUE)),
        Sight::Spires => {
            for k in 0..6 {
                let a = k as f32 * 1.1;
                let l = w.r as f32 * 0.12 * k as f32;
                put(x + a.cos() * l, z + a.sin() * l, y - 2.0, y + 34.0 - k as f32 * 4.0, 3.4, 0.86, c(GLACIER), c(PACKED_ICE));
            }
        }
        Sight::Carcass => {
            put(x, z, y - 2.0, y + 11.0, 10.0, 0.3, c(BIO_PLATE), c(RUST_HEAVY));
            for k in 0..4 {
                let a = k as f32 * 1.57 + 0.5;
                put(x + a.cos() * 17.0, z + a.sin() * 17.0, y - 1.0, y + 15.0, 1.4, 0.4, c(BIO_SPINE), c(BIO_SPINE));
            }
        }
        Sight::Giant => {
            for k in -2..=2 {
                put(x + k as f32 * 7.0, z, y, y + 15.0 - (k as f32).abs() * 2.0, 1.2, 0.0, c(BIO_BONE), c(BIO_BONE));
            }
        }
        Sight::Ring => put(x, z, y + 20.0, y + 30.0, 9.0, 0.5, c(SHROOM_RED), c(SHROOM_RED)),
        Sight::Causeway => put(x, z, y - 3.0, y + 11.0, w.r as f32 * 0.5, 0.5, c(BASALT), c(BASALT)),
        Sight::Springs => put(x, z, y - 1.0, y + 7.0, w.r as f32 * 0.5, 0.5, c(TRAVERTINE), c(TRAVERTINE)),
        Sight::Cavern | Sight::Crater | Sight::Oasis | Sight::Falls | Sight::Fire => {}
    }
}
