//! Who lives where, and how many of them.
//!
//! Each country has a web of its own: something that grazes, something that browses, something that
//! hunts them, something that comes afterwards, something small, something that flies; and wherever
//! there is water, what lives in it and what stands in it on one leg. The numbers are heads to a square
//! kilometre, when nothing has disturbed them.
//!
//! The land is divided into ranges of half a kilometre. As long as nobody interferes a range holds what its
//! countries feed, more after the births and fewer after the winter. Where somebody has (a hunter, the
//! player, a pack that has done too well) it is counted from then on: `Wild::pass` lives a day for it, and
//! once it is as it would have been it is forgotten again. So a year for the whole continent costs nothing,
//! and an empty valley is empty for a reason, and fills again from next door.

use super::nature::*;
use super::*;
use crate::time::Clock;
use crate::world::map::{Biome, Map, CELL};
use std::collections::BTreeMap;

/// Side of a range, in cells of the map: sixteen of them are half a kilometre.
pub const RANGE: i32 = 16;
const KM2: f32 = (RANGE as f32 * CELL / 1000.0) * (RANGE as f32 * CELL / 1000.0);

/// What lives in a country: kind, and heads to a square kilometre.
pub fn dwellers(b: Biome) -> &'static [(u8, f32)] {
    match b {
        Biome::Ocean => &[(GULL, 30.0)],
        Biome::Beach => &[(GULL, 110.0), (CRAB, 120.0), (SEAL, 26.0), (HERON, 6.0), (FOX, 5.0), (OTTER, 8.0), (EAGLE, 3.0), (CROW, 24.0)],
        Biome::Meadow => &[(RABBIT, 90.0), (HARE, 26.0), (DEER, 46.0), (TARPAN, 20.0), (FOX, 9.0), (WOLF, 5.0), (CROW, 36.0), (STARLING, 40.0), (FINCH, 26.0), (BUTTERFLY, 60.0), (BEES, 10.0), (EAGLE, 2.0), (OWL, 6.0), (BADGER, 5.0), (GROUSE, 12.0), (MOTH, 16.0), (BAT, 14.0)],
        Biome::Oakwood => &[(DEER, 60.0), (BOAR, 34.0), (SQUIRREL, 60.0), (ELK, 20.0), (FOX, 8.0), (WOLF, 7.0), (BADGER, 10.0), (BEAR, 3.0), (LYNX, 3.0), (FINCH, 60.0), (CROW, 24.0), (OWL, 10.0), (BEES, 10.0), (FIREFLY, 24.0), (MOTH, 24.0), (BAT, 24.0), (RABBIT, 30.0)],
        Biome::Birchwood => &[(DEER, 50.0), (MOOSE, 7.0), (HARE, 40.0), (SQUIRREL, 44.0), (GROUSE, 34.0), (FOX, 8.0), (LYNX, 5.0), (BEAR, 3.0), (WOLF, 6.0), (FINCH, 60.0), (CROW, 20.0), (OWL, 8.0), (BUTTERFLY, 24.0), (MOTH, 20.0), (BAT, 16.0)],
        Biome::Darkwood => &[(BOAR, 44.0), (DEER, 34.0), (WOLF, 16.0), (BEAR, 6.0), (LYNX, 6.0), (BADGER, 12.0), (CROW, 60.0), (OWL, 20.0), (SQUIRREL, 26.0), (BAT, 50.0), (MOTH, 50.0), (VIPER, 10.0), (ELK, 10.0)],
        Biome::CherryGrove => &[(DEER, 70.0), (BOAR, 20.0), (RABBIT, 40.0), (FOX, 12.0), (LYNX, 3.0), (CRANE, 14.0), (FINCH, 70.0), (BUTTERFLY, 60.0), (BEES, 20.0), (OWL, 6.0), (CROW, 16.0), (SQUIRREL, 24.0), (FIREFLY, 40.0), (WOLF, 4.0)],
        Biome::MapleWood => &[(DEER, 54.0), (ELK, 24.0), (MOOSE, 5.0), (SQUIRREL, 60.0), (BEAR, 5.0), (LYNX, 5.0), (WOLF, 7.0), (FOX, 8.0), (GROUSE, 24.0), (FINCH, 50.0), (CROW, 24.0), (OWL, 8.0), (BADGER, 6.0), (MOTH, 20.0), (BAT, 18.0)],
        Biome::GoldenWood => &[(ELK, 40.0), (DEER, 40.0), (BISON, 14.0), (SQUIRREL, 60.0), (BEAR, 6.0), (WOLF, 8.0), (FOX, 8.0), (FINCH, 50.0), (STARLING, 24.0), (CROW, 24.0), (OWL, 8.0), (BUTTERFLY, 20.0), (BEES, 10.0), (GROUSE, 20.0)],
        Biome::Taiga => &[(MOOSE, 12.0), (ELK, 24.0), (HARE, 50.0), (GROUSE, 40.0), (SQUIRREL, 30.0), (WOLF, 14.0), (LYNX, 7.0), (BEAR, 5.0), (WOLVERINE, 4.0), (CROW, 30.0), (OWL, 10.0), (EAGLE, 2.0), (FINCH, 24.0), (REINDEER, 20.0)],
        Biome::SnowTaiga => &[(REINDEER, 70.0), (MOOSE, 10.0), (HARE, 60.0), (GROUSE, 34.0), (WOLF, 16.0), (LYNX, 6.0), (WOLVERINE, 7.0), (OWL, 10.0), (CROW, 24.0), (BEAR, 2.0)],
        Biome::Tundra => &[(REINDEER, 120.0), (MAMMOTH, 14.0), (HARE, 60.0), (GROUSE, 44.0), (GOOSE, 40.0), (WOLF, 14.0), (WOLVERINE, 7.0), (ICE_BEAR, 1.6), (OWL, 10.0), (CROW, 14.0), (EAGLE, 2.0), (FOX, 8.0)],
        Biome::Glacier => &[(ICE_BEAR, 5.0), (SEAL, 24.0), (REINDEER, 24.0), (MAMMOTH, 7.0), (FOX, 8.0), (CROW, 10.0), (GULL, 16.0), (HARE, 14.0)],
        Biome::Steppe => &[(TARPAN, 60.0), (BISON, 44.0), (GAZELLE, 50.0), (HARE, 40.0), (MARMOT, 80.0), (WOLF, 13.0), (FOX, 8.0), (JACKAL, 6.0), (EAGLE, 6.0), (VULTURE, 7.0), (CRANE, 12.0), (GROUSE, 30.0), (STARLING, 30.0), (BUTTERFLY, 24.0), (VIPER, 6.0)],
        Biome::Desert => &[(ORYX, 20.0), (CAMEL, 16.0), (GAZELLE, 22.0), (TORTOISE, 14.0), (MONITOR, 14.0), (VIPER, 20.0), (JACKAL, 9.0), (VULTURE, 10.0), (EAGLE, 2.0), (OWL, 4.0), (BAT, 14.0), (HYENA, 5.0)],
        Biome::Badlands => &[(IBEX, 40.0), (GAZELLE, 16.0), (TORTOISE, 16.0), (VIPER, 24.0), (MONITOR, 10.0), (JACKAL, 9.0), (LEOPARD, 3.0), (VULTURE, 14.0), (EAGLE, 4.0), (BAT, 24.0), (HYENA, 5.0), (HARE, 14.0)],
        Biome::Marsh => &[(BUFFALO, 14.0), (BOAR, 26.0), (MOOSE, 6.0), (BEAVER, 14.0), (HERON, 24.0), (CRANE, 24.0), (DUCK, 70.0), (GOOSE, 24.0), (FROG, 190.0), (OTTER, 10.0), (FOX, 6.0), (VIPER, 10.0), (FIREFLY, 60.0), (EAGLE, 2.0), (CROW, 16.0), (BAT, 24.0)],
        Biome::Mangrove => &[(CROCODILE, 14.0), (MONITOR, 14.0), (HERON, 24.0), (FLAMINGO, 40.0), (CRAB, 150.0), (FROG, 110.0), (TAPIR, 10.0), (TIGER, 2.6), (VIPER, 10.0), (BAT, 50.0), (FIREFLY, 60.0), (EAGLE, 3.0), (BUFFALO, 12.0)],
        Biome::PalmCoast => &[(CRAB, 150.0), (GULL, 90.0), (TORTOISE, 24.0), (HERON, 8.0), (FLAMINGO, 24.0), (MONITOR, 8.0), (JACKAL, 5.0), (FINCH, 24.0), (BAT, 14.0), (EAGLE, 2.0)],
        Biome::Alpine => &[(IBEX, 80.0), (CHAMOIS, 80.0), (MARMOT, 110.0), (HARE, 24.0), (SNOW_LEOPARD, 3.4), (WOLF, 7.0), (EAGLE, 9.0), (VULTURE, 8.0), (CROW, 24.0), (GROUSE, 20.0), (BUTTERFLY, 30.0), (BEAR, 2.0)],
        Biome::Peaks => &[(IBEX, 50.0), (CHAMOIS, 34.0), (SNOW_LEOPARD, 4.4), (EAGLE, 8.0), (VULTURE, 12.0), (CROW, 14.0), (HARE, 14.0)],
        Biome::Lavender => &[(RABBIT, 70.0), (HARE, 30.0), (DEER, 40.0), (FOX, 10.0), (BEES, 44.0), (BUTTERFLY, 120.0), (FINCH, 34.0), (STARLING, 40.0), (GROUSE, 14.0), (CROW, 16.0), (OWL, 6.0), (MOTH, 24.0), (BADGER, 5.0), (WOLF, 3.0)],
        Biome::FlowerSea => &[(RABBIT, 60.0), (HARE, 40.0), (DEER, 40.0), (TARPAN, 24.0), (BEES, 60.0), (BUTTERFLY, 170.0), (CRANE, 14.0), (FINCH, 34.0), (STARLING, 34.0), (FOX, 9.0), (WOLF, 4.0), (EAGLE, 3.0), (FIREFLY, 60.0), (MOTH, 24.0)],
        Biome::Heath => &[(DEER, 34.0), (ELK, 24.0), (GROUSE, 90.0), (HARE, 44.0), (VIPER, 24.0), (FOX, 10.0), (WOLF, 6.0), (EAGLE, 4.0), (CROW, 24.0), (BEES, 24.0), (STARLING, 24.0), (BUTTERFLY, 24.0), (GOAT, 14.0), (OWL, 6.0)],
        Biome::Redwood => &[(ELK, 40.0), (DEER, 34.0), (BEAR, 9.0), (SQUIRREL, 44.0), (LYNX, 5.0), (WOLF, 6.0), (OWL, 14.0), (EAGLE, 5.0), (CROW, 24.0), (FINCH, 24.0), (BAT, 24.0), (MOTH, 24.0), (BADGER, 5.0)],
        Biome::Pinewood => &[(DEER, 40.0), (ELK, 20.0), (BOAR, 20.0), (SQUIRREL, 60.0), (GROUSE, 34.0), (LYNX, 6.0), (WOLF, 9.0), (BEAR, 4.0), (FOX, 8.0), (OWL, 12.0), (CROW, 24.0), (FINCH, 34.0), (MOTH, 14.0), (BAT, 14.0)],
        Biome::Bamboo => &[(TAPIR, 20.0), (BOAR, 24.0), (DEER, 24.0), (TIGER, 3.4), (LEOPARD, 2.4), (FINCH, 60.0), (VIPER, 14.0), (SQUIRREL, 24.0), (FIREFLY, 60.0), (BAT, 24.0), (MONITOR, 6.0), (OWL, 6.0), (CROW, 10.0), (BUTTERFLY, 24.0)],
        Biome::Jungle => &[(TAPIR, 30.0), (BOAR, 24.0), (ELEPHANT, 10.0), (DEER, 24.0), (TIGER, 4.0), (LEOPARD, 4.0), (VIPER, 24.0), (MONITOR, 14.0), (FROG, 60.0), (BAT, 60.0), (BUTTERFLY, 100.0), (FINCH, 90.0), (FIREFLY, 60.0), (MOTH, 40.0), (EAGLE, 3.0), (BUFFALO, 8.0)],
        Biome::Savanna => &[(GAZELLE, 130.0), (ZEBRA, 60.0), (ELEPHANT, 16.0), (GIRAFFE, 16.0), (BUFFALO, 40.0), (ORYX, 16.0), (LION, 9.0), (LEOPARD, 3.0), (HYENA, 14.0), (JACKAL, 9.0), (VULTURE, 16.0), (EAGLE, 3.0), (TORTOISE, 10.0), (HARE, 24.0), (STARLING, 30.0), (VIPER, 8.0), (CRANE, 10.0), (MONITOR, 6.0)],
        Biome::Jacaranda => &[(GAZELLE, 50.0), (DEER, 34.0), (GIRAFFE, 8.0), (ZEBRA, 20.0), (LEOPARD, 4.0), (JACKAL, 8.0), (FINCH, 70.0), (BUTTERFLY, 90.0), (BEES, 24.0), (TORTOISE, 10.0), (HARE, 20.0), (VULTURE, 5.0), (BAT, 24.0), (FIREFLY, 34.0), (CROW, 12.0)],
        Biome::OliveHills => &[(GOAT, 34.0), (HARE, 40.0), (BOAR, 24.0), (DEER, 20.0), (TORTOISE, 24.0), (FOX, 10.0), (LYNX, 4.0), (JACKAL, 5.0), (VIPER, 14.0), (EAGLE, 4.0), (VULTURE, 6.0), (FINCH, 44.0), (BEES, 20.0), (CROW, 20.0), (OWL, 6.0), (BUTTERFLY, 34.0), (STARLING, 20.0)],
        Biome::SaltFlat => &[(FLAMINGO, 90.0), (ORYX, 24.0), (GAZELLE, 14.0), (JACKAL, 8.0), (HYENA, 4.0), (VULTURE, 9.0), (GULL, 24.0), (VIPER, 6.0), (SOLIFUGE, 2.0)],
        Biome::Volcanic => &[(CINDER_ADDER, 24.0), (SALAMANDER, 14.0), (VENT_CRAB, 60.0), (IBEX, 16.0), (BAT, 50.0), (OSSIFRAGE, 5.0), (VULTURE, 8.0), (RUST_RAT, 14.0)],
        Biome::BoneWaste => &[(CRACKER, 14.0), (HARE, 14.0), (SOLIFUGE, 22.0), (PITJAW, 34.0), (OSSIFRAGE, 18.0), (HYENA, 14.0), (SEXTON, 28.0), (VULTURE, 24.0), (ORYX, 14.0), (TORTOISE, 10.0), (GAZELLE, 14.0), (VIPER, 10.0)],
        Biome::Rustfields => &[(NAILBACK, 32.0), (IRON_SNAIL, 30.0), (RUST_RAT, 90.0), (CROW, 60.0), (JACKAL, 10.0), (CRACKER, 3.0), (GOAT, 24.0), (HARE, 14.0), (VULTURE, 8.0), (MOTH, 24.0), (SOLIFUGE, 4.0), (OWL, 5.0)],
        Biome::Blight => &[(RASPER, 24.0), (TICK, 34.0), (SEXTON, 34.0), (LANCET, 9.0), (TEAR_MOTH, 24.0), (CYST_SOW, 9.0), (CROW, 60.0), (RUST_RAT, 24.0)],
    }
}

/// What lives in the water of a country, or on it.
pub fn swimmers(b: Biome, sea: bool, warm: bool) -> &'static [(u8, f32)] {
    match b {
        _ if sea && warm => &[(MACKEREL, 90.0), (MINNOW, 60.0), (JELLYFISH, 90.0), (SHARK, 9.0), (GULL, 40.0), (CRAB, 30.0)],
        _ if sea => &[(MACKEREL, 110.0), (SEAL, 24.0), (JELLYFISH, 40.0), (SHARK, 4.0), (GULL, 60.0), (GOOSE, 14.0)],
        Biome::Blight => &[(SLOUGH_EEL, 80.0)],
        Biome::BoneWaste | Biome::Volcanic => &[(SALAMANDER, 20.0), (EEL, 30.0)],
        Biome::Mangrove | Biome::Jungle => &[(CROCODILE, 24.0), (CARP, 90.0), (EEL, 40.0), (MINNOW, 90.0), (HERON, 24.0), (FROG, 60.0)],
        Biome::Savanna | Biome::Steppe | Biome::Jacaranda | Biome::OliveHills if warm => &[(CARP, 90.0), (EEL, 24.0), (MINNOW, 60.0), (DUCK, 60.0), (HERON, 18.0), (CROCODILE, 9.0), (FROG, 60.0)],
        Biome::SaltFlat => &[(FLAMINGO, 160.0)],
        Biome::Tundra | Biome::Glacier | Biome::SnowTaiga | Biome::Peaks => &[(TROUT, 60.0), (GOOSE, 60.0), (OTTER, 9.0), (MINNOW, 30.0)],
        Biome::Marsh => &[(PIKE, 40.0), (EEL, 50.0), (CARP, 60.0), (MINNOW, 90.0), (DUCK, 110.0), (HERON, 34.0), (FROG, 150.0), (BEAVER, 10.0)],
        _ => &[(TROUT, 90.0), (PIKE, 24.0), (CARP, 50.0), (EEL, 24.0), (MINNOW, 90.0), (DUCK, 90.0), (HERON, 24.0), (OTTER, 14.0), (BEAVER, 9.0), (GOOSE, 16.0), (FROG, 60.0)],
    }
}

/// Is it about at all at this time of the year? Insects and frogs are not, in the cold, and the birds
/// that can have gone south.
pub fn about(k: u8, season: f32, temp: f32) -> f32 {
    let winter = (1.0 - (season - 3.0).abs()).max(0.0);
    match k {
        BEES | BUTTERFLY | FIREFLY | FROG | VIPER | TORTOISE => if temp < 5.0 { 0.0 } else { (1.0 - winter * 1.6).max(0.0) },
        MOTH | BAT => if temp < 1.0 { 0.0 } else { (1.0 - winter * 1.3).max(0.05) },
        CRANE | GOOSE | FLAMINGO => 1.0 - 0.75 * winter,
        MARMOT | BADGER | BEAR => 1.0 - 0.85 * winter,
        _ => 1.0,
    }
}

/// How one season's births and another's deaths lie on the year: 1 on the average, higher after the
/// young have come and lower at the end of the winter.
pub fn tide(k: u8, season: f32) -> f32 {
    let n = nature(k);
    if n.rut < 0.0 {
        return 1.0;
    }
    let born = born_in(k);
    let since = (season - born).rem_euclid(4.0) / 4.0;
    // up quickly at the births, and slowly down again until the next
    let swing = (n.litter.1 as f32 * 0.09).min(0.40);
    1.0 + swing * (1.0 - 2.0 * since)
}
/// The season its young come in.
pub fn born_in(k: u8) -> f32 {
    let n = nature(k);
    (n.rut.max(0.0) + n.carry / 12.0).rem_euclid(4.0)
}

/// How many of each a range holds when it is left alone.
pub fn holds(map: &Map, range: u16) -> Vec<(u8, f32)> {
    let n = map.side / RANGE;
    let (rx, rz) = ((range as i32 % n) * RANGE, (range as i32 / n) * RANGE);
    let mut v: BTreeMap<u8, f32> = BTreeMap::new();
    let share = KM2 / (RANGE * RANGE) as f32;
    for z in rz..rz + RANGE {
        for x in rx..rx + RANGE {
            let i = map.ix(x, z);
            let b = Biome::from_u8(map.biome[i]);
            for (k, d) in dwellers(b) {
                *v.entry(*k).or_default() += d * share * map.set.beasts;
            }
            let sea = map.h[i] <= crate::world::map::SEA;
            if sea || map.lake[i] > 0.0 || !map.near[i].is_empty() {
                let wet = if sea || map.lake[i] > 0.0 { 1.0 } else { 0.3 };
                for (k, d) in swimmers(b, sea, map.temp[i] > 0.55) {
                    *v.entry(*k).or_default() += d * share * wet * map.set.beasts;
                }
            }
        }
    }
    v.into_iter().filter(|e| e.1 > 0.0).collect()
}
pub fn range_of(map: &Map, x: f32, z: f32) -> u16 {
    let c = |v: f32| ((v / CELL) as i32).clamp(0, map.side - 1) / RANGE;
    (c(z) * (map.side / RANGE) + c(x)) as u16
}

/// A range somebody has interfered with, or that has not yet got over it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Range {
    /// heads of each kind
    pub now: BTreeMap<u8, f32>,
    /// what it would hold by itself
    #[serde(skip)]
    pub full: BTreeMap<u8, f32>,
}

/// The wild as far as it is not simply as it should be.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Wild {
    pub ranges: BTreeMap<u16, Range>,
    /// dens that have been gone through already
    #[serde(default)]
    pub looted: std::collections::BTreeSet<(i32, i32)>,
    #[serde(default)]
    pub day: i64,
}

impl Wild {
    /// The books on a range: opened, if they were not.
    pub fn book(&mut self, map: &Map, range: u16) -> &mut Range {
        let r = self.ranges.entry(range).or_default();
        if r.full.is_empty() {
            r.full = holds(map, range).into_iter().collect();
            for (k, n) in &r.full {
                r.now.entry(*k).or_insert(*n);
            }
        }
        r
    }
    /// What share of its usual number a kind has here.
    pub fn share(&self, map: &Map, k: u8, x: f32, z: f32) -> f32 {
        let range = range_of(map, x, z);
        let Some(r) = self.ranges.get(&range) else { return 1.0 };
        let now = r.now.get(&k).copied();
        let full = if r.full.is_empty() { holds(map, range).iter().find(|e| e.0 == k).map(|e| e.1) } else { r.full.get(&k).copied() };
        match (now, full) { (Some(n), Some(f)) if f > 0.0 => (n / f).clamp(0.0, 2.5), (None, _) => 1.0, _ => 0.0 }
    }
    /// So many fewer of them, or more.
    pub fn count(&mut self, map: &Map, k: u8, x: f32, z: f32, by: f32) {
        let r = self.book(map, range_of(map, x, z));
        let n = r.now.entry(k).or_default();
        *n = (*n + by).max(0.0);
    }
    /// Take up to `n` of what can be hunted about a place, the commonest first. Says what it came to.
    pub fn hunt(&mut self, map: &Map, x: f32, z: f32, want: u16, r: &mut Rng) -> Option<u8> {
        let b = self.book(map, range_of(map, x, z));
        let v: Vec<(u8, f32)> = b.now.iter().filter(|(k, n)| **n >= 1.0 && nature(**k).class() & want != 0 && nature(**k).dread < 0.6 && nature(**k).way != Way::Cloud).map(|(k, n)| (*k, *n)).collect();
        if v.is_empty() {
            return None;
        }
        let k = v[r.weighted(&v.iter().map(|e| e.1.sqrt()).collect::<Vec<_>>())].0;
        // the fewer there are, the longer one walks
        let rich = b.now[&k] / b.full.get(&k).copied().unwrap_or(1.0).max(0.1);
        if !r.chance((0.35 + rich).min(1.0)) {
            return None;
        }
        *b.now.get_mut(&k)? -= 1.0;
        Some(k)
    }

    /// Days go by for every range that has its books open.
    pub fn pass(&mut self, map: &Map, clock: &Clock) {
        let today = clock.day();
        if self.day == 0 || today - self.day > 400 {
            self.day = today;
        }
        while self.day < today {
            self.day += 1;
            let ids: Vec<u16> = self.ranges.keys().copied().collect();
            for id in ids {
                self.book(map, id);
                let r = self.ranges.get_mut(&id).expect("just opened");
                live_a_day(r, clock.year_days() as f32);
                // whoever is short of neighbours gets them from next door
                let even = r.full.iter().all(|(k, f)| (r.now.get(k).copied().unwrap_or(0.0) - f).abs() < (f * 0.04).max(0.25));
                if even {
                    self.ranges.remove(&id);
                }
            }
        }
    }
}

/// Who sings in a country at this hour, and how loudly: names of choruses out of `sound/voices.rs`.
pub fn choir(b: Biome, clock: &Clock, temp: f32, rain: f32) -> Vec<(&'static str, f32)> {
    use Biome::*;
    let (hour, sun, season) = (clock.hour(), clock.sun_height(), clock.season());
    // loudest before anybody has got up; again, less, when they come home
    let bell = |x: f32, mid: f32, wide: f32| (1.0 - ((x - mid) / wide).powi(2)).max(0.0);
    let day = if hour < 12.0 { bell(sun, 0.06, 0.24) } else { bell(sun, 0.05, 0.16) * 0.55 }.max(if sun > 0.1 { 0.16 } else { 0.0 });
    let year = [1.0, 0.75, 0.35, 0.10][(season as usize).min(3)];
    let dry = (1.0 - rain * 0.8).max(0.1);
    let (sings, how) = match b {
        Oakwood | Birchwood | CherryGrove | MapleWood | GoldenWood | Jacaranda => ("dawn_wood", 1.0),
        Darkwood | Taiga | Redwood | Pinewood => ("dawn_wood", 0.7),
        SnowTaiga => ("dawn_wood", 0.25),
        Meadow | Steppe | Lavender | FlowerSea => ("dawn_open", 0.9),
        Heath | Alpine => ("dawn_open", 0.6),
        Tundra => ("dawn_open", 0.3),
        Marsh => ("dawn_marsh", 1.0),
        Jungle | Mangrove => ("dawn_jungle", 1.0),
        Bamboo | PalmCoast => ("dawn_jungle", 0.6),
        Savanna | OliveHills => ("dawn_dry", 0.9),
        Desert | Badlands => ("dawn_dry", 0.3),
        Blight => ("dread", 1.0),
        BoneWaste => ("dread", 0.5),
        Rustfields => ("dread", 0.3),
        _ => ("", 0.0),
    };
    let mut v = vec![];
    if sings == "dread" {
        v.push((sings, how * 0.5));
    } else if how > 0.0 {
        v.push((sings, how * day * if warm_all_year(b) { 0.9 } else { year } * dry * 0.55));
    }
    let frogs = match b { Marsh => 1.0, Mangrove | Jungle => 0.8, Bamboo | Meadow | FlowerSea => 0.18, Oakwood | GoldenWood | CherryGrove => 0.10, _ => 0.0 };
    if frogs > 0.0 && temp > 7.0 {
        // they begin when the sun goes, and rain is no objection
        v.push(("frogs", frogs * bell(sun, -0.10, 0.34).max(if sun < -0.1 { 0.35 } else { 0.0 }) * if hour < 12.0 { 0.5 } else { 1.0 } * (0.8 + rain * 0.4).min(1.2) * 0.5));
    }
    let hot = match b { OliveHills | PalmCoast | Savanna | Jungle => 1.0, Jacaranda | Pinewood | Badlands | Lavender => 0.6, Meadow | Steppe | Bamboo => 0.25, _ => 0.0 };
    if hot > 0.0 && temp > 21.0 && sun > 0.35 {
        v.push(("cicadas", hot * ((sun - 0.35) * 2.5).min(1.0) * ((temp - 21.0) / 6.0).min(1.0) * dry * 0.4));
    }
    v.retain(|e| e.1 > 0.004);
    v
}
fn warm_all_year(b: Biome) -> bool {
    matches!(b, Biome::Jungle | Biome::Mangrove | Biome::PalmCoast | Biome::Savanna)
}

/// What people in a place would complain about: something of the neighbourhood that eats animals, or crops.
pub fn nuisance(map: &Map, wild: &Wild, x: f32, z: f32, r: &mut Rng) -> Option<u8> {
    let mut v: Vec<(u8, f32)> = vec![];
    for (dx, dz) in [(0.0, 0.0), (380.0, 0.0), (-380.0, 0.0), (0.0, 380.0), (0.0, -380.0)] {
        for (k, dens) in dwellers(map.biome_at(x + dx, z + dz)) {
            let n = nature(*k);
            let bad = n.meat() && n.eats & (MIDDLING | LARGE | BLOOD) != 0 && n.mass > 4.0 || n.eats & CROP != 0 && n.mass > 25.0;
            let there = wild.share(map, *k, x + dx, z + dz) * dens;
            if bad && n.way == Way::Foot && there > 0.4 && kind(*k).hp < 400.0 {
                v.push((*k, there.sqrt()));
            }
        }
    }
    (!v.is_empty()).then(|| v[r.weighted(&v.iter().map(|e| e.1).collect::<Vec<_>>())].0)
}

/// Somebody who lives here, is up, and can be heard from the next valley. Mostly nobody.
pub fn from_afar(b: Biome, clock: &Clock, dice: f32) -> &'static str {
    if dice > 0.45 {
        return "";
    }
    let (hour, sun) = (clock.hour(), clock.sun_height());
    let v: Vec<&'static str> = dwellers(b).iter().filter(|e| nature(e.0).awake(hour, sun)).map(|e| kind(e.0).call).filter(|c| crate::sound::voices::carry(c).is_some_and(|f| f > 160.0)).collect();
    if v.is_empty() { "" } else { v[((dice / 0.45 * 97.0) as usize) % v.len()] }
}

/// A land with next to nobody in it, for whoever only wants to look at the animals. (One hamlet stays, in the
/// furthest corner: the rest of the world cannot imagine that there is nobody at all.)
pub fn wilderness(map: std::sync::Arc<Map>, clock: Clock, seed: u64) -> crate::life::society::Society {
    use crate::civ::history::{History, Kind as Size};
    let mut h = History::write(&map);
    let mid = (map.metres() * 0.5) as i64;
    let mut one = h.living().max_by_key(|p| (p.x as i64 - mid).pow(2) + (p.z as i64 - mid).pow(2)).expect("somebody somewhere").clone();
    (one.id, one.kind, one.parent) = (0, Size::Hamlet, None);
    h.places = [one].into_iter().collect();
    h.events.clear();
    let land = std::sync::Arc::new(crate::civ::land::Land::settle(map, h, &|_, _| {}));
    let (people, lots) = crate::life::folk::populate(&land, &clock, seed, &|_, _| {});
    crate::life::society::Society::new(land, clock, people, lots, seed)
}

/// Has it somewhere to be when it is not its hour? Then it is not to be seen.
fn hides(n: &Nature) -> bool {
    matches!(n.home, Home::Den | Home::Burrow | Home::Hive) || n.way == Way::Cloud
}

/// How much livelier it is than it would be if one had to walk as far as one really has to.
const LIVELY: f32 = 1.7;
/// No more of them than this are about at once; and so many over it, in all, while day and night change places.
const MOST: i32 = 64;
const OVER: i32 = 10;
const SQUARE: f32 = 48.0;
/// Which square of country a place lies in.
fn square_of(p: Vec3) -> (i32, i32) {
    ((p.x / SQUARE).floor() as i32, (p.z / SQUARE).floor() as i32)
}
/// Is it one of those that nobody keeps?
fn wild(b: &Creature) -> bool {
    b.owner == 0 && b.pen == 0.0 && b.hitch == 0 && b.alive() && !b.kind().machine
}
/// One company in seven or so does not go home when its hour is over, and is found at its own front door. Not the same ones every day.
fn lingers(pack: u32, day: i64) -> bool {
    hash01(pack as u64, &[71, day]) < 0.15
}

impl Stage {
    /// Give every square of country within reach its company, once: whoever lives there at this hour and
    /// season, in the numbers there are of them. When day turns to night, or night to day, whoever sleeps the
    /// other half of it changes places with whoever has a hole to go to.
    pub(super) fn settle_wild(&mut self, c: Vec3, land: &crate::civ::land::Land, store: &crate::world::chunk::Store) {
        let clock = self.soc.clock;
        let (hour, sun, season) = (clock.hour(), clock.sun_height(), clock.season());
        let far = |p: Vec3| (p.x - c.x).hypot(p.z - c.z);
        // ---- off to bed, unless somebody is watching: those who sleep, and those of the twilight who only lie there until it comes again.
        // (One that limps stays where it has lain down: there may be somebody on its trail)
        for b in self.herd.iter_mut().filter(|b| wild(b)) {
            let n = nature(b.kind);
            if hides(n) && !n.awake(hour, sun) && far(b.pos) > 46.0 && b.limp == 0 && (n.way == Way::Cloud || matches!(b.urge, Urge::Sleep | Urge::Rest) && !lingers(b.pack, clock.day())) {
                b.gone = true;
            }
        }
        self.herd.retain(|b| !b.gone);
        let mut room = MOST - self.herd.iter().filter(|b| wild(b)).count() as i32;
        let day = sun > 0.0;
        if self.daylit.replace(day).is_some_and(|d| d != day) {
            self.shift = self.cells.iter().copied().collect();
            self.shift.sort_unstable();
        }
        self.pass_over(c, sun, season);
        // ---- those who are only getting up now, a few squares at a time. (They may come when it is full already: ten in all, and not ten at a time)
        let mut late = (room + OVER).max(0);
        for _ in 0..9 {
            let Some(k) = self.shift.pop() else { break };
            let d = far(Vec3::new((k.0 as f32 + 0.5) * SQUARE, 0.0, (k.1 as f32 + 0.5) * SQUARE));
            if (62.0..158.0).contains(&d) {
                self.company_of(k, true, &mut late, land, store);
            }
        }
        room = room.min(late - OVER);
        // ---- and country that nobody has seen yet
        let first = self.cells.is_empty();
        let (cx, cz) = ((c.x / SQUARE).floor() as i32, (c.z / SQUARE).floor() as i32);
        let mut near: Vec<(i32, i32)> = (-3..=3).flat_map(|a| (-3..=3).map(move |b| (cx + a, cz + b))).filter(|k| !self.cells.contains(k)).collect();
        near.sort_by_key(|k| (k.0 - cx).pow(2) + (k.1 - cz).pow(2));
        for k in near {
            let (x, z) = ((k.0 as f32 + 0.5) * SQUARE, (k.1 as f32 + 0.5) * SQUARE);
            let d = (x - c.x).hypot(z - c.z);
            // (nothing comes out of the air before one's eyes)
            if room <= 0 || d > 158.0 || !store.loaded(x as i32, z as i32) || !store.loaded(x as i32 - 20, z as i32 - 20) || !store.loaded(x as i32 + 20, z as i32 + 20) {
                continue;
            }
            if !first && d < 62.0 {
                self.cells.insert(k);
                continue;
            }
            if first && d < 20.0 {
                continue;
            }
            self.cells.insert(k);
            self.company_of(k, false, &mut room, land, store);
        }
    }

    /// One square of country, and who is in it: everybody, or, when it is `late`, only those who slept until now. (Whoever has slept the hours
    /// away themselves finds the last lot still there: those are not dealt out again.)
    fn company_of(&mut self, k: (i32, i32), late: bool, room: &mut i32, land: &crate::civ::land::Land, store: &crate::world::chunk::Store) {
        let clock = self.soc.clock;
        let (hour, sun, season) = (clock.hour(), clock.sun_height(), clock.season());
        let (x, z) = ((k.0 as f32 + 0.5) * SQUARE, (k.1 as f32 + 0.5) * SQUARE);
        if !store.loaded(x as i32, z as i32) {
            return;
        }
        // the same square holds different company from one day to the next
        let mut r = Rng::new(hash(self.soc.seed, &[k.0 as i64, k.1 as i64, (clock.t / DAY * 2.0) as i64, late as i64]));
        let town = land.town_at(x as i32, z as i32).is_some();
        let b = land.map.biome_at(x, z);
        let i = land.map.ix((x / CELL) as i32, (z / CELL) as i32);
        let warm = land.map.temp[i];
        let temp = -11.0 + 42.0 * warm + 8.0 * crate::time::warmth(season);
        let sea = land.map.h[i] <= crate::world::map::SEA;
        // is there water in it, and where?
        let mut wet = vec![];
        for a in 0..6 {
            for e in 0..6 {
                let (px, pz) = (k.0 as f32 * SQUARE + a as f32 * 8.0, k.1 as f32 * SQUARE + e as f32 * 8.0);
                if let Some(p) = self.plot_at(px + 1.0, pz + 1.0).filter(|p| p.water > 3) {
                    wet.push(Vec3::new((px / 8.0).floor() * 8.0 + p.wet_at.0 as f32 + 0.5, p.y as f32, (pz / 8.0).floor() * 8.0 + p.wet_at.1 as f32 + 0.5));
                }
            }
        }
        let soaked = (wet.len() as f32 / 12.0).min(1.5);
        let dry = 1.0 - (wet.len() as f32 / 36.0).min(1.0);
        let list = dwellers(b).iter().map(|e| (e.0, e.1 * dry, false)).chain(swimmers(b, sea, warm > 0.55).iter().map(|e| (e.0, e.1 * soaked, true))).collect::<Vec<_>>();
        for (kd, dens, water) in list {
            if *room <= 0 {
                return;
            }
            let (n, q) = (nature(kd), kind(kd));
            // a street has sparrows, and rats of the ordinary sort that nobody counts
            if town && !matches!(kd, CROW | FINCH | STARLING | BAT | MOTH | BUTTERFLY | GULL) {
                continue;
            }
            let up = n.awake(hour, sun);
            if late && (!(up && hides(n) && !if sun > 0.0 { n.awake(1.0, -0.8) } else { n.awake(12.0, 0.8) }) || self.herd.iter().any(|b| b.kind == kd && wild(b) && square_of(b.home) == k)) {
                continue;
            }
            let share = self.soc.wild.share(&land.map, kd, x, z) * about(kd, season, temp) * tide(kd, season) * if up { 1.0 } else if hides(n) { 0.12 } else { 0.8 };
            // (whoever hunts goes about, and is met with more often than there are of them)
            let about = if n.meat() && n.way == Way::Foot && n.mass > 4.0 { 2.2 } else { 1.0 };
            let heads = dens * share * (SQUARE / 1000.0).powi(2) * LIVELY * about;
            let mean = (q.herd.0 + q.herd.1) as f32 * 0.5;
            if heads <= 0.0 || !r.chance(heads / mean) {
                continue;
            }
            let many = r.int(q.herd.0, q.herd.1).min(*room);
            let mid = if water && !wet.is_empty() { *r.pick(&wet) } else { Vec3::new(x + r.range(-19.0, 19.0), 0.0, z + r.range(-19.0, 19.0)) };
            *room -= self.band(kd, mid, many, &mut r, up, season, water);
        }
    }

    /// A herd, a pack, a pair: whoever goes about together, with their young if it is the time for that.
    pub(super) fn band(&mut self, kd: u8, mid: Vec3, many: i32, r: &mut Rng, up: bool, season: f32, water: bool) -> i32 {
        let (n, q) = (nature(kd), kind(kd));
        // (whoever is met with out of their hour is one of those who do not go home that day, or they would be gone again in a moment)
        let day = self.soc.clock.day();
        let seed = if up || !hides(n) { r.next_u64() } else { (0..99).map(|_| r.next_u64()).find(|s| lingers(*s as u32 | 1, day)).unwrap_or(1) };
        let store = self.store.clone();
        let mut rd = Reader::new(&store);
        let now = self.soc.clock.t;
        let year = self.soc.clock.year_days() as f32;
        // how long ago the young of this year came
        let since = if n.rut < 0.0 { r.range(0.0, year) } else { (season - born_in(kd)).rem_euclid(4.0) / 4.0 * year };
        let harem = q.herd.1 >= 4 && n.way == Way::Foot && n.horned != Horned::All;
        let wide = 1.5 + q.size[2] * 2.0;
        let (mut made, mut mothers) = (0, vec![]);
        let mut home = None;
        for i in 0..many {
            let at = mid + Vec3::new(r.range(-1.0, 1.0), 0.0, r.range(-1.0, 1.0)) * wide * (many as f32).sqrt() * 0.8;
            let put = if n.way == Way::Fin || water && n.wet == Wet::Both {
                self.pool(&mut rd, at.x, at.z, mid.y).filter(|p| p.1 - p.0 >= if q.size[1] > 0.4 { 1.6 } else { 0.7 }).map(|p| Vec3::new(at.x, if n.way == Way::Fin { (p.0 + p.1) * 0.5 } else { p.1 - 0.3 }, at.z))
            } else {
                self.turf(at).filter(|p| self.in_the_open(*p))
            };
            let Some(at) = put else { continue };
            // one bull to a herd of cows, and the odd young one
            let male = if harem { Some(i == 0 || r.chance(0.14)) } else { None };
            let id = self.spawn_as(kd, at, hash(seed, &[i as i64]), male);
            let den = *home.get_or_insert(at);
            let perch = if n.way == Way::Wing && matches!(kd, OWL | EAGLE | CROW | VULTURE | OSSIFRAGE) && (!up || r.chance(0.4)) { self.perch_by(&mut rd, at, 26.0, r) } else { None };
            let Some(b) = self.beast_mut(id) else { continue };
            b.pack = seed as u32 | 1;
            b.home = den;
            if let Some(p) = perch {
                (b.pos, b.perch, b.urge) = (p, true, Urge::Perch);
            } else if matches!(kd, EAGLE | VULTURE | OSSIFRAGE) && up {
                (b.pos.y, b.air, b.urge, b.goal, b.up) = (b.pos.y + q.fly, true, Urge::Soar, Some(den), q.fly * r.range(0.7, 1.2));
                b.seek = r.range(10.0, 50.0);
            } else if !up && n.hours == Hours::Dusk && n.way == Way::Foot && r.chance(0.8) {
                (b.urge, b.doing, b.t) = (Urge::Rest, Doing::Lie, 40.0);
                b.seek = r.range(5.0, 50.0);
            } else if !up && n.way != Way::Fin && n.way != Way::Cloud {
                (b.urge, b.doing) = (Urge::Sleep, Doing::Sleep);
                b.rest = r.range(0.1, 0.6);
            }
            if !b.genes.male && n.way != Way::Cloud && n.way != Way::Fin {
                mothers.push((id, at));
            }
            made += 1;
        }
        if since < n.grow {
            for (m, at) in mothers.into_iter().take(4) {
                if !r.chance(if n.rut < 0.0 { 0.35 } else { 0.7 }) {
                    continue;
                }
                for j in 0..r.int(n.litter.0 as i32, (n.litter.1 as i32).min(3)) {
                    let id = self.spawn_as(kd, at + Vec3::new(r.range(-0.8, 0.8), 0.0, r.range(-0.8, 0.8)), hash(seed, &[m as i64, j as i64, 5]), None);
                    if let Some(b) = self.beast_mut(id) {
                        (b.pack, b.home, b.mother, b.born) = (seed as u32 | 1, mid, m, now - (since * DAY as f32) as f64);
                        b.urge = Urge::Follow(m);
                    }
                    made += 1;
                }
            }
        }
        if n.home == Home::Den && n.meat() && n.mass > 6.0 {
            if let Some(at) = home {
                self.den(at, r);
            }
        }
        made
    }

    /// What lies about where something eats and sleeps. Some of it was carrying things.
    fn den(&mut self, at: Vec3, r: &mut Rng) {
        let k = ((at.x / SQUARE).floor() as i32, (at.z / SQUARE).floor() as i32);
        if !self.soc.wild.looted.insert(k) {
            return;
        }
        let mut v = vec![Stack::new(BONE, r.int(1, 4) as u16)];
        if r.chance(0.5) { v.push(Stack::new([HIDE, PELT, FEATHER, ANTLER, HORN][r.below(5)], 1)) }
        if r.chance(0.30) { v.push(Stack::new([COIN, KNIFE, LIGHTER, COMPASS, BANDAGE, RATION, TAG, ROPE_COIL, SILVER_INGOT, RUBY][r.below(10)], if r.chance(0.5) { 1 } else { 2 })) }
        if r.chance(0.12) { v.push(Stack::new(COIN, r.int(5, 40) as u16)) }
        for mut s in v {
            s.n = s.n.min(s.def().stack.max(1));
            s.q = r.int(2, 4) as u8;
            let p = at + Vec3::new(r.range(-1.6, 1.6), 0.3, r.range(-1.6, 1.6));
            self.drop_at(s, p, Vec3::ZERO);
        }
    }

    /// In spring and in autumn the sky is a road: geese and cranes, high up, on their way.
    fn pass_over(&mut self, c: Vec3, sun: f32, season: f32) {
        let (spring, autumn) = (season < 0.45 || season > 3.7, (1.7..2.5).contains(&season));
        if sun < 0.0 || !(spring || autumn) || !self.rng.chance(0.006) || self.herd.iter().any(|b| b.air && matches!(b.kind, GOOSE | CRANE)) {
            return;
        }
        let k = if self.rng.chance(0.6) { GOOSE } else { CRANE };
        // south in the autumn, that is down the map, and north again in spring
        let way = Vec3::new(self.rng.range(-0.5, 0.5), 0.0, if autumn { 1.0 } else { -1.0 }).normalize();
        let from = c - way * 128.0 + Vec3::new(self.rng.range(-40.0, 40.0), 0.0, 0.0);
        let seed = self.rng.next_u64();
        let many = self.rng.int(7, 13);
        for i in 0..many {
            let id = self.spawn_as(k, from + Vec3::new((i % 2 * 2 - 1) as f32 * i as f32 * 0.8, c.y - from.y + 34.0, 0.0) - way * i as f32 * 0.9, hash(seed, &[i as i64]), None);
            if let Some(b) = self.beast_mut(id) {
                (b.pack, b.air, b.urge, b.goal, b.up, b.seek) = (seed as u32 | 1, true, Urge::Roam, Some(c + way * 400.0), 34.0, 90.0);
                b.vel = way * 9.0;
                b.yaw = yaw_of(way);
            }
        }
    }
}

/// One day in a range. Births and deaths follow what there is to eat: grass for those who eat it, and
/// them for the others.
pub fn live_a_day(r: &mut Range, year: f32) {
    // how well the hunters are supplied: what lives here that somebody eats, against what should
    let mass = |of: &BTreeMap<u8, f32>, class: u16| of.iter().filter(|(k, _)| nature(**k).class() & class != 0 && !nature(**k).meat()).map(|(k, n)| nature(*k).mass.powf(0.75) * n).sum::<f32>();
    let table = |eats: u16| {
        let class = eats & (SMALL | MIDDLING | LARGE | nature::FISH);
        let full = mass(&r.full, class);
        if class == 0 || full < 1.0 { 1.0 } else { (mass(&r.now, class) / full).clamp(0.05, 2.0) }
    };
    // and how hard they are hunted
    let hunters = |k: u8| {
        let class = nature(k).class();
        let (mut now, mut full) = (0.0, 0.0);
        for (p, n) in &r.full {
            if nature(*p).meat() && nature(*p).eats & class != 0 {
                full += n * nature(*p).mass.sqrt();
                now += r.now.get(p).copied().unwrap_or(0.0) * nature(*p).mass.sqrt();
            }
        }
        if full <= 0.0 { 1.0 } else { (now / full).clamp(0.0, 3.0) }
    };
    let mut next = BTreeMap::new();
    for (k, full) in &r.full {
        let n = nature(*k);
        let now = r.now.get(k).copied().unwrap_or(0.0);
        // so many of them could be born to each in a year, and most of those would die
        let speed = ((n.litter.0 + n.litter.1) as f32 * 0.35 + 0.25).min(2.2) / year;
        let (room, toll) = if n.meat() { (table(n.eats), 0.0) } else { (1.0, (hunters(*k) - 1.0) * 0.18 / year) };
        let cap = full * (0.25 + 0.75 * room);
        // a few hide where nobody finds them: the last ones are the hardest to catch
        let hid = (now / (now + full * 0.08)).min(1.0);
        let came = full * 0.12 / year * (1.0 - now / full).max(0.0);
        let to = now + now * speed * (1.0 - now / cap.max(0.01)).max(-2.0) - now * toll * hid + came;
        next.insert(*k, to.clamp(0.0, full * 2.5));
    }
    // (whoever is not at home here wanders off)
    for (k, n) in &r.now {
        if !r.full.contains_key(k) && *n > 0.3 {
            next.insert(*k, n * 0.9);
        }
    }
    r.now = next;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_country_has_a_web_of_its_own() {
        for b in Biome::ALL {
            let v = dwellers(b);
            let has = |f: &dyn Fn(&Nature, &Kind) -> bool| v.iter().any(|(k, d)| *d > 0.0 && f(nature(*k), kind(*k)));
            if b == Biome::Ocean {
                continue;
            }
            assert!(v.iter().filter(|e| e.1 > 0.0).count() >= 7, "{}: only {}", b.name(), v.len());
            assert!(has(&|n, _| n.meat()), "nobody hunts in {}", b.name());
            assert!(has(&|n, _| n.eats & (CARRION | BONES) != 0), "nobody clears up in {}", b.name());
            assert!(has(&|n, _| n.flies()), "nothing flies in {}", b.name());
            assert!(has(&|n, _| n.eats & (GRASS | LEAF | CROP | SORE | RUST | BUGS) != 0 && !n.flies()), "nobody grazes in {}", b.name());
            // everybody who hunts here finds something of the right size
            for (k, d) in v.iter().filter(|e| e.1 > 0.0 && nature(e.0).meat()) {
                let n = nature(*k);
                let wet = swimmers(b, false, true);
                let blood = n.eats & BLOOD != 0 && v.iter().any(|(p, _)| p != k && nature(*p).mass > 4.0);
                assert!(blood || n.eats & (SORE | CARRION | BUGS | CROP) != 0 || v.iter().chain(wet).any(|(p, _)| p != k && nature(*p).class() & n.eats != 0), "{} starve in {} ({d})", kind(*k).name, b.name());
            }
        }
        // and everybody lives somewhere
        for (i, q) in KINDS.iter().enumerate().filter(|k| !k.1.machine) {
            let i = i as u8;
            let kept = matches!(i, COW | SHEEP | PIG | HEN | HORSE | DOG | CAT);
            let wild = Biome::ALL.iter().any(|b| dwellers(*b).iter().chain(swimmers(*b, false, true)).chain(swimmers(*b, true, true)).chain(swimmers(*b, true, false)).any(|e| e.0 == i && e.1 > 0.0));
            assert!(kept || wild, "{} live nowhere", q.name);
        }
    }

    /// A year goes by with nobody looking, and then two more: nobody dies out and nobody overruns the place,
    /// wherever they began.
    #[test]
    fn numbers_settle_by_themselves() {
        for b in Biome::ALL {
            let full: BTreeMap<u8, f32> = dwellers(b).iter().filter(|e| e.1 > 0.0).map(|(k, d)| (*k, d * KM2)).collect();
            for (what, start) in [("half gone", 0.5f32), ("doubled", 2.0), ("nearly shot out", 0.06)] {
                let mut r = Range { now: full.iter().map(|(k, n)| (*k, n * start)).collect(), full: full.clone() };
                for day in 0..48 * 12 {
                    live_a_day(&mut r, 48.0);
                    for (k, n) in &r.now {
                        assert!(n.is_finite() && *n <= full[k] * 2.5 + 1e-3, "{} overrun {} on day {day}", kind(*k).name, b.name());
                    }
                    if day == 47 && start == 0.5 {
                        for (k, n) in &r.now {
                            assert!(*n > full[k] * 0.5, "{} are not coming back in {}: {n} of {}", kind(*k).name, b.name(), full[k]);
                        }
                    }
                }
                for (k, n) in &r.now {
                    assert!((0.72..1.30).contains(&(n / full[k])), "{} in {}, {what}: {n:.2} of {:.2} after twelve years", kind(*k).name, b.name(), full[k]);
                }
            }
            // no wolves: more deer for a while, and still not a plague
            let mut r = Range { now: full.iter().map(|(k, n)| (*k, if nature(*k).meat() { 0.0 } else { *n })).collect(), full: full.clone() };
            for _ in 0..48 {
                live_a_day(&mut r, 48.0);
            }
            for (k, n) in r.now.iter().filter(|e| !nature(*e.0).meat()) {
                assert!((0.9..1.6).contains(&(n / full[k])), "{} without anybody to eat them: {n} of {}", kind(*k).name, full[k]);
            }
        }
    }

    /// Whoever comes at noon and waits for the night meets those who slept through the day, and they have come from
    /// somewhere, not out of the air. (And the empty land that pictures are taken in can live a while.)
    #[test]
    fn night_brings_out_whoever_slept_through_the_day() {
        let map = crate::life::society::tests::world(5).land.map.clone();
        let at = |i: i32| ((i % map.side) as f32 * CELL + 9.0, (i / map.side) as f32 * CELL + 9.0);
        // the middle of a wood
        let same = |i: i32| [-3, 3, -3 * map.side, 3 * map.side].iter().all(|d| map.biome.get((i + d) as usize) == Some(&(Biome::Oakwood as u8)));
        let i = (0..map.biome.len() as i32).find(|i| map.biome[*i as usize] == Biome::Oakwood as u8 && same(*i)).expect("oaks");
        let (x, z) = at(i);
        let gen = crate::world::gen::Generator { map: map.clone(), over: None };
        let store = std::sync::Arc::new(crate::world::chunk::Store::default());
        for a in -6..=6 {
            for b in -6..=6 {
                store.insert(gen.column((x as i32 >> 5) + a, (z as i32 >> 5) + b));
            }
        }
        let mut clock = Clock::new(612, 4);
        clock.t = ((612.0 * 48.0 + 16.0f64).floor()) * DAY + 12.0 * 60.0;
        let mut st = Stage::new(wilderness(map, clock, 5), store);
        st.soc.pace = 0.0;
        let y = st.store.col(x as i32 >> 5, z as i32 >> 5).expect("ground").read().top[((z as i32 & 31) << 5 | (x as i32 & 31)) as usize] as f32;
        (st.you.pos, st.you.here) = (Vec3::new(x, y, z), true);
        let live = |st: &mut Stage, n: i32| (0..n).for_each(|_| { st.time += 0.05; st.sit_in(0.05) });
        live(&mut st, 200);
        let (hour, sun) = (st.soc.clock.hour(), st.soc.clock.sun_height());
        assert!(sun > 0.3, "it is noon, and the sun stands at {sun}");
        let sleeper = |b: &Creature| hides(nature(b.kind)) && !nature(b.kind).awake(hour, sun);
        let (all, up) = (st.herd.len(), st.herd.iter().filter(|b| sleeper(b)).count());
        assert!(all > 12, "only {all} animals in a wood at noon");
        let known: std::collections::BTreeSet<Id> = st.herd.iter().map(|b| b.id).collect();
        st.soc.clock.t += 11.0 * 60.0;
        // (looked at the moment they come, before they have gone anywhere)
        let mut met = 0;
        for _ in 0..12 {
            let before: std::collections::BTreeSet<Id> = st.herd.iter().map(|b| b.id).collect();
            st.lay.left = 40;
            st.stock();
            for b in st.herd.iter().filter(|b| !before.contains(&b.id)) {
                let d = (b.pos.x - x).hypot(b.pos.z - z);
                assert!(d > 38.0, "{} comes out of the air {d:.0} m away", b.kind().name);
                met += 1;
            }
        }
        let now = st.herd.iter().filter(|b| sleeper(b)).count();
        assert!(met >= 3 && now > up, "{up} of them at noon, {now} by night, {met} new");
        let day = |b: &Creature| hides(nature(b.kind)) && !nature(b.kind).awake(st.soc.clock.hour(), st.soc.clock.sun_height());
        let late: Vec<&str> = st.herd.iter().filter(|b| known.contains(&b.id) && day(b) && nature(b.kind).way == Way::Cloud && (b.pos.x - x).hypot(b.pos.z - z) > 46.0).map(|b| b.kind().name).collect();
        assert!(late.is_empty(), "still out in the middle of the night: {late:?}");
        eprintln!("{all} animals at noon, {} by night, {met} of them new", st.herd.len());

        // ---- a country as full as it gets, and somebody in it who goes to bed with the sun: nine nights running they see nobody go home. There
        // are never more than a few over the number, and whoever came in the first days does not stay for good
        let count = |st: &Stage| st.herd.iter().filter(|b| wild(b)).count() as i32;
        while count(&st) < MOST {
            let a = st.herd.len() as f32 * 2.4;
            st.spawn(DEER, Vec3::new(x + a.cos() * 90.0, y, z + a.sin() * 90.0), 7);
        }
        let midnight = (st.soc.clock.t / DAY).floor() * DAY;
        let mut came: std::collections::BTreeSet<Id> = Default::default();
        for n in 1..=9 {
            for h in [6.0, 12.0, 19.0] {
                st.soc.clock.t = midnight + n as f64 * DAY + h * 60.0;
                let (hour, sun) = (st.soc.clock.hour(), st.soc.clock.sun_height());
                for b in st.herd.iter_mut().filter(|b| h == 12.0 && hides(nature(b.kind)) && !nature(b.kind).awake(hour, sun)) {
                    // (as they do of their own accord)
                    b.urge = if nature(b.kind).hours == Hours::Dusk { Urge::Rest } else { Urge::Sleep };
                }
                for _ in 0..7 {
                    st.lay.left = 40;
                    st.stock();
                    // (the last to come may have a litter with them)
                    assert!(count(&st) <= MOST + OVER + 12, "{} of them at {h} on day {n}", count(&st));
                }
            }
            if n <= 3 {
                came.extend(st.herd.iter().filter(|b| sleeper(b)).map(|b| b.id));
            }
        }
        let stuck: Vec<&str> = st.herd.iter().filter(|b| sleeper(b) && came.contains(&b.id) && (b.pos.x - x).hypot(b.pos.z - z) > 46.0).map(|b| b.kind().name).collect();
        assert!(came.len() >= 5 && stuck.is_empty(), "of {} who came in the first days these never went home: {stuck:?}", came.len());

        // ---- a few of them are met with by day all the same, and they are still there a moment later
        let (land, store) = (st.soc.land.clone(), st.store.clone());
        let k = square_of(Vec3::new(x + 72.0, y, z));
        let noon = (10..99).map(|n| midnight + n as f64 * DAY + 12.0 * 60.0).find(|t| !lingers(3, (*t / DAY).floor() as i64)).expect("a day on which the third lot goes home");
        let mut met = 0;
        for n in 0..16 {
            st.soc.clock.t = noon + n as f64 * DAY;
            st.herd.clear();
            for i in 0..49 {
                st.company_of((k.0 + i % 7 - 4, k.1 + i / 7 - 3), false, &mut 99, &land, &store);
            }
            let lie: Vec<Id> = st.herd.iter().filter(|b| sleeper(b) && nature(b.kind).way != Way::Cloud && (b.pos.x - x).hypot(b.pos.z - z) < 150.0).map(|b| b.id).collect();
            st.stock();
            assert!(lie.iter().all(|i| st.beast(*i).is_some()), "some of them were there and gone again");
            met += lie.len();
        }
        assert!(met > 0, "nobody ever meets a fox by day");
        // ---- when the others of its lot go home, one that limps is still there for whoever has followed it
        st.soc.clock.t = noon;
        st.herd.clear();
        for (kd, limp) in [(RABBIT, 1), (FOX, 1), (BOAR, 1), (BOAR, 0)] {
            let id = st.spawn(kd, Vec3::new((k.0 as f32 + 0.5) * SQUARE, y, (k.1 as f32 + 0.5) * SQUARE), 3);
            let b = st.beast_mut(id).expect("just made");
            (b.limp, b.urge) = (limp, Urge::Rest);
        }
        st.stock();
        st.herd.retain(|b| b.pack == 3);
        assert!(st.herd.len() == 3 && st.herd.iter().all(|b| b.limp > 0), "{} of the lot are left", st.herd.len());
        // ---- and a square that has them still is not given them again, whatever the evening
        st.soc.clock.t = noon + 7.0 * 60.0;
        for _ in 0..60 {
            st.soc.clock.t += DAY;
            st.company_of(k, true, &mut 99, &land, &store);
        }
        assert!(st.herd.len() > 3, "nobody lives there at all");
        for kd in [RABBIT, FOX, BOAR] {
            assert_eq!(st.herd.iter().filter(|b| b.kind == kd).count(), 1, "a second {} in the same square", kind(kd).name);
        }
    }

    #[test]
    fn what_is_shot_is_missing_and_comes_back() {
        let map = crate::life::society::tests::world(5).land.map.clone();
        let i = (0..map.biome.len()).find(|i| map.biome[*i] == Biome::Oakwood as u8).expect("oaks") as i32;
        let (x, z) = ((i % map.side) as f32 * CELL + 9.0, (i / map.side) as f32 * CELL + 9.0);
        let mut w = Wild::default();
        assert_eq!(w.share(&map, DEER, x, z), 1.0);
        let had = w.book(&map, range_of(&map, x, z)).now[&DEER];
        w.count(&map, DEER, x, z, -had * 0.7);
        assert!((w.share(&map, DEER, x, z) - 0.3).abs() < 0.01);
        let mut c = Clock::new(612, 4);
        w.pass(&map, &c);
        for _ in 0..12 {
            c.t += DAY * 48.0;
            w.pass(&map, &c);
        }
        assert!(w.share(&map, DEER, x, z) > 0.9, "only {}", w.share(&map, DEER, x, z));
        assert!(w.ranges.is_empty(), "the books are closed once all is as it was");
    }
}
