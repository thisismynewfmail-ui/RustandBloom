//! What whoever made the world has settled about its history (`world::genesis`), in the numbers the chronicle goes by; and what a place lives by.
//!
//! A world from before one could choose is written down again from its seed every time it is opened, and has to come out the same to the
//! letter. So `Terms::of` says for such a world what `history` has always said, and nothing in there throws a die more for what is new unless `new`.

use super::arch::*;
use super::history::{Kind, Settlement, NOW};
use super::style::*;
use super::ward::Quarter;
use crate::rng::Rng;
use crate::world::genesis::Genesis;
use crate::world::map::{Biome, Map, SEA};
use serde::{Deserialize, Serialize};

pub struct Terms {
    /// towns are laid out as they are now, and history is written for that
    pub new: bool,
    /// the first year anything happened in
    pub first: i64,
    /// how much faster everything went than usual, where there was less time for it
    pub hurry: f32,
    /// cells between one seat and the next that are wanted, and that there must be; and from the edge of the world
    pub apart: f32,
    pub least: f32,
    pub rim: i32,
    /// how far from home somebody looks for a place of their own, from a capital, a town, a village; and how far from everybody else it has to be
    pub reach: [i32; 3],
    pub room: [f32; 3],
    /// no more living places than this at once
    pub most: usize,
    /// what a capital, a town, a village and a hamlet can feed, and how many people there are in each in the end
    pub cap: [f32; 4],
    pub heads: [(u32, u32); 4],
    /// how often somebody leaves to found another
    pub leave: f32,
    pub trouble: f32,
    pub luck: f32,
    pub war: f32,
    pub heat: f32,
    pub harvest: f32,
    pub ruins: f32,
    pub wealth: f32,
    /// works of the Husbandry, lost cities, lonely places
    pub works: i32,
    pub lost: i32,
    pub lonely: usize,
    /// how many towns have something that took three generations, for every one there is a plan for
    pub marvels: f32,
}

/// How large everything is built in such a world, beside one in which there is room for all of it: a small world has small cities in it, or there would be
/// nothing else.
pub fn girth(g: &Genesis) -> f32 {
    if g.plans == 0 { 1.0 } else { (g.size as f32 / 18_000.0).sqrt().clamp(0.52, 1.0) }
}

impl Terms {
    pub fn of(g: &Genesis) -> Terms {
        if g.plans == 0 {
            return Terms {
                new: false, first: 1, hurry: 1.0, apart: 160.0, least: 105.0, rim: 26, reach: [130, 84, 50], room: [24.0, 18.0, 12.0], most: 340, cap: [420.0, 130.0, 46.0, 17.0],
                heads: [(300, 460), (76, 150), (26, 58), (9, 20)], leave: 1.0, trouble: 0.045, luck: 0.0, war: 0.020, heat: 0.0, harvest: 1.0, ruins: 1.0, wealth: 0.0, works: 26, lost: 7, lonely: 150, marvels: 1.0,
            };
        }
        let b = g.breadth();
        // (a small world is fuller than a large one: everybody wanted to be on it)
        let full = b.powf(0.9);
        let crowd = g.crowd;
        let heads = |lo: f32, hi: f32, k: f32| ((lo * k).round().max(6.0) as u32, (hi * k).round().max(8.0) as u32);
        // (as far apart as two of them are wide, with a wood between)
        let k = girth(g);
        let many = k.powf(1.5);
        Terms {
            new: true,
            first: NOW + 1 - g.years as i64,
            hurry: (612.0 / g.years).clamp(0.5, 5.0).powf(0.9),
            apart: (160.0 * b).max(34.0),
            least: (105.0 * b).max(25.0),
            rim: (26.0 * b.sqrt()).round().max(14.0) as i32,
            reach: [130.0, 84.0, 50.0].map(|v: f32| (v * b.sqrt().max(0.4)) as i32),
            room: [34.0, 22.0, 18.0].map(|v: f32| v * k * g.cities.max(0.8).powf(0.55)),
            most: (340.0 * full * g.places).round().max(12.0) as usize,
            cap: [1900.0 * crowd * g.cities * many, 390.0 * crowd * g.cities.sqrt() * many, 138.0 * crowd * many, 48.0 * crowd * many],
            heads: [heads(1300.0, 2300.0, crowd * g.cities * many), heads(260.0, 460.0, crowd * g.cities.sqrt() * many), heads(90.0, 170.0, crowd * many), heads(30.0, 58.0, crowd * many)],
            leave: g.places.max(0.3),
            trouble: 0.045 * (1.0 + g.luck.abs() * 0.9),
            luck: g.luck,
            war: 0.020 * g.strife,
            heat: (g.strife - 1.0) * 0.16,
            harvest: g.harvest,
            ruins: g.ruins,
            wealth: g.wealth,
            works: (26.0 * full * g.husbandry).round() as i32,
            lost: g.lost.round() as i32,
            lonely: (150.0 * full * g.wilds).round() as usize,
            marvels: g.marvels,
        }
    }
    pub fn kind(k: Kind) -> usize {
        match k { Kind::Capital => 0, Kind::Town => 1, Kind::Village => 2, _ => 3 }
    }
}

/// What a place lives by. It decides what there is more of than elsewhere, which quarters it has, and how it is laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Calling {
    /// nobody has said
    #[default]
    None,
    /// where a people is ruled from
    Seat,
    Market,
    Farming,
    Herding,
    Fishing,
    /// ships, and what is in them
    Port,
    Mining,
    Quarry,
    Timber,
    Industry,
    Wine,
    Garrison,
    Pilgrims,
    College,
    /// hot water, and people with money sitting in it
    Spa,
    /// a river, and one place to cross it
    Bridge,
    /// it will not be here next year: tents, wagons, and a fire that has come all the way with them
    Camp,
}
impl Calling {
    /// What one calls such a place: a mining town, a fishing village.
    pub fn says(self) -> &'static str {
        match self {
            Calling::None => "", Calling::Seat => "the seat of", Calling::Market => "market", Calling::Farming => "farming", Calling::Herding => "herding", Calling::Fishing => "fishing", Calling::Port => "port", Calling::Mining => "mining",
            Calling::Quarry => "quarrying", Calling::Timber => "timber", Calling::Industry => "mill", Calling::Wine => "wine", Calling::Garrison => "garrison", Calling::Pilgrims => "pilgrim", Calling::College => "college", Calling::Spa => "spa", Calling::Bridge => "bridge", Calling::Camp => "nomad",
        }
    }
    /// What there is more of there than people need for themselves, for it is what they sell. Most particular first.
    pub fn wants(self) -> &'static [u16] {
        match self {
            Calling::None | Calling::Seat => &[],
            Calling::Market => &[MARKET_HALL, WAREHOUSE, INN, GENERAL, STABLE, GUILDHALL],
            Calling::Farming => &[GRANARY, BARN, BARN, DAIRY, SMITHY, BREWERY],
            Calling::Herding => &[STABLE, BARN, TANNERY, WEAVER, BUTCHER],
            Calling::Fishing => &[FISHERY, SMOKEHOUSE, BOATYARD, SMOKEHOUSE, TAVERN],
            Calling::Port => &[WAREHOUSE, WAREHOUSE, INN, BOATYARD, TAVERN, WAREHOUSE],
            Calling::Mining => &[FOUNDRY, WAREHOUSE, TAVERN, SMITHY, LODGING],
            Calling::Quarry => &[MASON, MASON, WAREHOUSE, SMITHY],
            Calling::Timber => &[SAWMILL, SAWMILL, JOINERY, FURNITURE, WAREHOUSE],
            Calling::Industry => &[FACTORY, FACTORY, FOUNDRY, WAREHOUSE, GENERATOR, TAVERN, WAREHOUSE],
            Calling::Wine => &[WINERY, WINERY, TAVERN, GLASSWORKS, INN],
            Calling::Garrison => &[BARRACKS, BARRACKS, ARMS, STABLE, SMITHY, TAVERN],
            Calling::Pilgrims => &[MONASTERY, TEMPLE, CHAPEL, SHRINE, INN, INN, PAGODA, SOAPWORKS, LODGING],
            Calling::College => &[ACADEMY, LIBRARY, BOOKSHOP, BINDERY, CAFE, LODGING],
            Calling::Spa => &[BATHHOUSE, BATHHOUSE, HOTEL, INN, TEAHOUSE, RESTAURANT, PHARMACY],
            Calling::Bridge => &[INN, MARKET_HALL, STABLE, TAVERN, WATCH_HOUSE],
            Calling::Camp => &[LODGING, WAREHOUSE, SMITHY, TAVERN],
        }
    }
    /// The quarters a town of such a sort has beside where people live.
    pub fn quarters(self) -> &'static [Quarter] {
        use Quarter::*;
        match self {
            Calling::None | Calling::Seat => &[],
            Calling::Market => &[Harbour, Market, Market, Villas, Night, Slum],
            Calling::Farming => &[Harbour, Market, Edge, Edge, Works],
            Calling::Herding => &[Edge, Edge, Works, Market, Slum],
            Calling::Fishing => &[Harbour, Harbour, Works, Market, Slum],
            Calling::Port => &[Harbour, Harbour, Market, Night, Slum, Foreign],
            Calling::Mining => &[Works, Works, Slum, Market, Night, Villas],
            Calling::Quarry | Calling::Timber => &[Works, Works, Harbour, Market, Edge],
            Calling::Industry => &[Works, Works, Harbour, Slum, Slum, Night, Villas],
            Calling::Wine => &[Edge, Villas, Market, Edge, Works],
            Calling::Garrison => &[Garrison, Garrison, Market, Works, Night, Slum],
            Calling::Pilgrims => &[Faith, Faith, Market, Villas, Slum],
            Calling::College => &[College, College, Villas, Market, Night],
            Calling::Spa => &[Villas, Villas, Night, Market, Faith],
            Calling::Bridge => &[Harbour, Market, Garrison, Works, Night],
            Calling::Camp => &[Edge, Market],
        }
    }
    /// How much of a wall such a place needs.
    pub fn fears(self) -> f32 {
        match self { Calling::Garrison => 1.0, Calling::Seat => 0.8, Calling::Bridge => 0.6, Calling::Market | Calling::Port => 0.4, _ => 0.2 }
    }
}

/// What a place will live by, from what there is round it, who lives there, and luck. `busy`: what the places near it do already; nobody opens a second
/// mine beside the first, if there is anything else to be had.
pub fn calling(m: &Map, s: &Settlement, busy: &[Calling], r: &mut Rng) -> Calling {
    use Calling::*;
    if s.kind == Kind::Capital {
        return Seat;
    }
    let (cx, cz) = (s.x / 32, s.z / 32);
    let (mut water, mut sea, mut rough, mut high, mut trees, mut grass, mut warm, mut n) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for b in (-9..=9).step_by(3) {
        for a in (-9..=9).step_by(3) {
            let i = m.ix(cx + a, cz + b);
            n += 1.0;
            sea += (m.h[i] <= SEA) as u8 as f32;
            water += (m.flow[i] > 0.35 || m.lake[i] > 0.0) as u8 as f32;
            rough += m.rough[i];
            high += m.h[i];
            let bio = Biome::from_u8(m.biome[i]);
            grass += bio.fertile();
            trees += matches!(bio, Biome::Oakwood | Biome::Birchwood | Biome::MapleWood | Biome::GoldenWood | Biome::Darkwood | Biome::Pinewood | Biome::Redwood | Biome::Taiga | Biome::SnowTaiga | Biome::Jungle) as u8 as f32;
            warm += m.temp[i];
        }
    }
    let [water, sea, rough, high, trees, grass, warm] = [water, sea, rough, high, trees, grass, warm].map(|v| v / n);
    let hot = m.vents.iter().any(|v| (v.x / 32.0 - cx as f32).hypot(v.z / 32.0 - cz as f32) < 22.0);
    let c = s.culture;
    let of = |v: &[u8]| v.contains(&c) as u8 as f32;
    let big = (s.kind == Kind::Town) as u8 as f32;
    let all = [
        (Market, 0.55 + big * 0.25 + grass * 0.3),
        (Farming, 0.35 + grass * 1.2 - rough * 0.8 - of(&[METRO, KURO, DEEP]) * 0.5 - big * 0.3),
        (Herding, 0.25 + grass * 0.6 + rough * 0.2 - of(&[METRO, KURO, DEEP]) * 0.9 - trees * 0.3 - big * 0.2),
        (Fishing, if s.coast { 0.75 + sea * 1.2 + of(&[SALT]) * 0.4 - big * 0.25 } else { water * 0.5 - 0.1 }),
        (Port, if s.coast { 0.35 + big * 0.6 + sea * 0.7 + of(&[SALT, METRO, KURO]) * 0.2 } else { -9.0 }),
        (Mining, rough * 1.9 + (high - 80.0).max(0.0) * 0.006 + of(&[DEEP]) * 0.9 - of(&[YUKI, METRO]) * 0.9),
        (Quarry, rough * 1.5 + of(&[GRAU, CROWN, OSSU]) * 0.2 - 0.25 - big * 0.2),
        (Timber, trees * 1.15 + water * 0.2 - of(&[OSSU, METRO, KURO]) * 0.9 - big * 0.15),
        (Industry, big * 0.75 + water * 0.4 + of(&[METRO, KURO, DEEP, CROWN]) * 0.45 - of(&[HEARTH, YUKI, OSSU]) * 0.8),
        (Wine, (1.0 - (warm - 0.62).abs() * 4.0).max(0.0) * 0.7 + rough * 0.3 + of(&[CROWN]) * 0.35 - of(&[KURO, YUKI, DEEP, METRO, SALT]) * 0.9),
        (Garrison, 0.15 + rough * 0.5 + of(&[GRAU, OSSU]) * 0.35 + big * 0.1),
        (Pilgrims, 0.10 + high * 0.002 + of(&[YUKI, OSSU, GRAU]) * 0.35 + big * 0.1 - of(&[METRO, KURO]) * 0.6),
        (College, big * 0.55 + of(&[CROWN, METRO, GRAU, KURO]) * 0.15 - 0.15),
        (Spa, if hot { 1.6 } else { 0.05 + water * 0.2 + big * 0.1 } + of(&[YUKI, CROWN]) * 0.25),
        (Bridge, water * 1.1 + big * 0.15 - 0.1),
        // (only what is small can be packed up)
        (Camp, if s.kind == Kind::Hamlet { 0.42 + (1.0 - trees) * 0.15 + of(&[OSSU, HEARTH, YUKI, SALT]) * 0.18 } else { -9.0 }),
    ];
    let mut best = (f32::MIN, Market);
    for (k, v) in all {
        let twice = busy.iter().filter(|b| **b == k).count() as f32;
        let v = v - twice * 0.34 + r.f32() * 0.55;
        if v > best.0 { best = (v, k); }
    }
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_calling_has_somewhere_to_work() {
        for c in [Calling::Market, Calling::Farming, Calling::Herding, Calling::Fishing, Calling::Port, Calling::Mining, Calling::Quarry, Calling::Timber, Calling::Industry, Calling::Wine, Calling::Garrison, Calling::Pilgrims, Calling::College, Calling::Spa, Calling::Bridge, Calling::Camp] {
            assert!(!c.says().is_empty() && !c.quarters().is_empty());
            // (whoever lives there builds at least two of those things themselves)
            for who in 0..9 {
                assert!(c.wants().iter().filter(|a| builds(who, **a)).count() >= 2, "{c:?} of {who}");
            }
        }
    }

    /// What was before one could choose is as it was.
    #[test]
    fn old_worlds_go_by_the_old_numbers() {
        let t = Terms::of(&Genesis::before());
        assert!(!t.new && t.first == 1 && t.most == 340 && t.heads[0] == (300, 460) && t.works == 26 && t.lost == 7 && t.lonely == 150);
        let t = Terms::of(&Genesis::default());
        assert!(t.new && t.first == 1 && t.most > 300);
    }
}
