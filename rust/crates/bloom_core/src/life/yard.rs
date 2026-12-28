//! What there is to build with.
//!
//! Every block is made of something, and a town either has that something in its yard or has not. The land
//! round about gives what it gives to whoever goes out for it, workshops make more of it, carts bring some from
//! where there is plenty, and anybody may bring what they have. When the right stuff is not to be had, and has
//! not been for longer than whoever is in charge can bear, something else does instead.

use super::item::{self, *};
use super::person::Role;
use crate::civ::arch::{self, *};
use crate::civ::land::Land;
use crate::civ::style::*;
use crate::world::block::{self, *};
use crate::world::map::{mi, Biome, MAP};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// What things are made of, as far as somebody with a barrow is concerned.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stuff { Timber, Stone, Clay, Lime, Glass, Metal, Fibre, Earth, Cement, Fine, Flesh }
pub const STUFFS: usize = 11;

impl Stuff {
    pub const ALL: [Stuff; STUFFS] = [Stuff::Timber, Stuff::Stone, Stuff::Clay, Stuff::Lime, Stuff::Glass, Stuff::Metal, Stuff::Fibre, Stuff::Earth, Stuff::Cement, Stuff::Fine, Stuff::Flesh];
    pub fn text(self) -> &'static str {
        match self {
            Stuff::Timber => "timber", Stuff::Stone => "stone", Stuff::Clay => "brick and tile", Stuff::Lime => "plaster", Stuff::Glass => "glass", Stuff::Metal => "metal",
            Stuff::Fibre => "thatch and cloth", Stuff::Earth => "earth and gravel", Stuff::Cement => "cement", Stuff::Fine => "fine stone and gilding", Stuff::Flesh => "something that grew",
        }
    }
    /// Something a person could bring that would do for it.
    pub fn sample(self) -> u16 {
        match self {
            Stuff::Timber => OAK_LOG, Stuff::Stone => COBBLE, Stuff::Clay => RED_BRICK, Stuff::Lime => PLASTER_WHITE, Stuff::Glass => GLASS, Stuff::Metal => IRON_INGOT, Stuff::Fibre => THATCH,
            Stuff::Earth => GRAVEL, Stuff::Cement => CONCRETE, Stuff::Fine => MARBLE, Stuff::Flesh => BIO_BONE,
        }
    }
    /// What a cartload of it fetches, by the block.
    pub fn price(self) -> f32 {
        match self { Stuff::Earth => 0.02, Stuff::Timber | Stuff::Stone | Stuff::Fibre => 0.05, Stuff::Clay | Stuff::Lime | Stuff::Cement => 0.08, Stuff::Glass => 0.14, Stuff::Metal => 0.22, Stuff::Fine => 0.7, Stuff::Flesh => 0.3 }
    }
}

/// What a block is made of. Nothing for what is carried in by hand, or grows, or was never made at all.
pub fn stuff(i: block::Id) -> Option<Stuff> {
    static ALL: OnceLock<Vec<Option<Stuff>>> = OnceLock::new();
    *ALL.get_or_init(|| BLOCKS.iter().map(sort).collect()).get(i as usize)?
}
fn sort(b: &Block) -> Option<Stuff> {
    let has = |w: &[&str]| w.iter().any(|q| b.name.contains(q));
    if !matches!(b.kind, Kind::Mat | Kind::Glass) || has(&["snow", "ice", "glacier"]) {
        return None;
    }
    if b.flags & f::BIO != 0 {
        return Some(Stuff::Flesh);
    }
    if b.light != (0, 0, 0) {
        return None;
    }
    if b.flags & f::FINE != 0 && b.cost >= 6.0 && b.flags & f::WOOD == 0 {
        return Some(Stuff::Fine);
    }
    if b.kind == Kind::Glass {
        return Some(if b.flags & f::ROCK != 0 { Stuff::Stone } else if b.flags & f::WOOD != 0 { Stuff::Timber } else if b.flags & f::CUT != 0 && b.flags & f::METAL != 0 { Stuff::Metal } else { Stuff::Glass });
    }
    if b.flags & f::METAL != 0 && b.flags & f::WOOD == 0 {
        return Some(Stuff::Metal);
    }
    if b.flags & f::WOOD != 0 {
        return Some(Stuff::Timber);
    }
    if has(&["concrete", "precast", "asphalt", "lane marking", "crosswalk", "pavers", "tactile", "kerb", "cladding", "terrazzo", "breeze", "screed"]) {
        return Some(Stuff::Cement);
    }
    if has(&["thatch", "hay", "carpet", "cloth", "awning", "tatami", "wool", "canvas", "rope", "reed", "straw", "felt", "matting", "banner", "leather", "hide", "rug", "sack"]) {
        return Some(Stuff::Fibre);
    }
    if has(&["plaster", "stucco", "whitewash", "render", "daub", "paper"]) {
        return Some(Stuff::Lime);
    }
    if has(&["brick", "roof tile", "tile", "mosaic", "terracotta", "adobe", "ceramic", "pantile", "majolica", "faience"]) && !has(&["stone brick", "limestone", "sandstone", "mossy", "cracked", "gothic", "marble", "slate"]) {
        return Some(Stuff::Clay);
    }
    if b.flags & f::ROCK != 0 {
        return Some(Stuff::Stone);
    }
    if b.flags & (f::SAND | f::SOIL) != 0 {
        return Some(Stuff::Earth);
    }
    if b.flags & f::NATURAL != 0 { None } else { Some(Stuff::Lime) }
}

/// How much of a whole block goes into a shape cut from it.
pub fn measure(s: State) -> f32 {
    if BLOCKS[(id(s) as usize).min(BLOCKS.len() - 1)].kind != Kind::Mat {
        return 0.5;
    }
    match meta(s) {
        shape::CUBE => 1.0,
        m if (shape::STAIR..shape::PANEL).contains(&m) => 0.75,
        shape::SLAB | shape::SLAB_TOP | shape::WALL => 0.5,
        m if (shape::PANEL..shape::WALL).contains(&m) => 0.5,
        shape::FENCE | shape::BEAM_X | shape::BEAM_Z => 0.35,
        shape::POST | shape::PANE | shape::PLATE_L => 0.25,
        _ => 0.12,
    }
}

/// What a thing somebody brings is worth to the yard: what sort of stuff, and how many blocks' worth.
pub fn worth(i: u16) -> Option<(Stuff, f32)> {
    Some(match i {
        OAK_LOG | BIRCH_LOG | SPRUCE_LOG | DARK_LOG | CHERRY_LOG | PALM_LOG => (Stuff::Timber, 4.0),
        STICK => (Stuff::Timber, 0.25),
        ORE_IRON | ORE_COPPER => (Stuff::Metal, 4.0),
        ORE_SILVER | ORE_GOLD | ORE_RUBY | ORE_SAPPHIRE => (Stuff::Fine, 6.0),
        CLAY | CLAY_LUMP => (Stuff::Clay, 2.0),
        SAND | RED_SAND => (Stuff::Glass, 1.0),
        LIMESTONE | CHALK => (Stuff::Lime, 2.0),
        IRON_INGOT | COPPER_INGOT => (Stuff::Metal, 8.0),
        GOLD_INGOT => (Stuff::Fine, 12.0),
        NAILS | SPRING => (Stuff::Metal, 0.5),
        GEAR => (Stuff::Metal, 2.0),
        WOOL => (Stuff::Fibre, 2.0),
        LEATHER | HIDE => (Stuff::Fibre, 3.0),
        _ if i < PROP0 && (i as usize) < BLOCKS.len() => (stuff(i)?, 1.0),
        _ => return None,
    })
}

/// The common yard.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Yard {
    /// blocks' worth of each sort of stuff
    pub have: [f32; STUFFS],
    /// what has been asked for lately and was not there
    pub want: [f32; STUFFS],
}
impl Yard {
    pub fn has(&self, s: State) -> bool {
        stuff(id(s)).is_none_or(|k| self.have[k as usize] >= measure(s))
    }
    /// Take what one block needs. Nothing is taken if there is not enough.
    pub fn take(&mut self, s: State) -> bool {
        let Some(k) = stuff(id(s)) else { return true };
        let n = measure(s);
        if self.have[k as usize] < n {
            self.want[k as usize] += n;
            return false;
        }
        self.have[k as usize] -= n;
        true
    }
    pub fn put(&mut self, k: Stuff, n: f32) {
        self.have[k as usize] += n;
    }
    /// Overnight what was wanted yesterday is a little less urgent, and what cannot be kept dry is lost.
    pub fn settle(&mut self) {
        self.want.iter_mut().for_each(|w| *w *= 0.6);
        for k in [Stuff::Fibre, Stuff::Lime, Stuff::Cement] {
            self.have[k as usize] *= 0.995;
        }
    }
}

/// What the country round a town gives to whoever goes out for it, and what its workshops add: about 1 where
/// there is plenty.
pub fn gives(land: &Land, ti: usize) -> [f32; STUFFS] {
    let t = &land.towns[ti];
    let m = &land.map;
    let (cx, cz) = ((t.x0 + t.n / 2) >> 5, (t.z0 + t.n / 2) >> 5);
    let (mut trees, mut rock, mut wet, mut sand, mut grass, mut n) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for b in (-10..=10).step_by(2) {
        for a in (-10..=10).step_by(2) {
            let (x, z) = ((cx + a).clamp(0, MAP - 1), (cz + b).clamp(0, MAP - 1));
            let i = mi(x, z);
            let k = Biome::from_u8(m.biome[i]);
            n += 1.0;
            trees += k.trees();
            rock += ((m.rough[i] * 1.4).min(0.8) + if matches!(k, Biome::Alpine | Biome::Peaks | Biome::Badlands | Biome::Volcanic) { 0.6 } else { 0.0 }).min(1.0);
            wet += (m.lake[i] > 0.0 || m.flow[i] > 60.0 || matches!(k, Biome::Marsh | Biome::Mangrove | Biome::Ocean)) as u8 as f32;
            sand += matches!(k, Biome::Desert | Biome::Beach | Biome::PalmCoast | Biome::Badlands | Biome::SaltFlat) as u8 as f32;
            grass += k.grass();
        }
    }
    let part = |x: f32| x / n;
    let mut g = [0.0f32; STUFFS];
    g[Stuff::Timber as usize] = 0.12 + part(trees) * 1.7;
    g[Stuff::Stone as usize] = 0.35 + part(rock) * 1.5;
    g[Stuff::Clay as usize] = 0.2 + part(wet) * 1.4;
    g[Stuff::Lime as usize] = 0.2 + part(rock) * 0.5 + part(wet) * 0.2;
    g[Stuff::Glass as usize] = 0.08 + part(sand) * 0.7;
    g[Stuff::Metal as usize] = 0.05 + part(rock) * 0.25;
    g[Stuff::Fibre as usize] = 0.25 + part(grass) * 0.8 + part(wet) * 0.4;
    g[Stuff::Earth as usize] = 1.6;
    g[Stuff::Cement as usize] = 0.08;
    g[Stuff::Fine as usize] = 0.02;
    // what they are good at, and have somebody to send for it
    let own: &[(Stuff, f32)] = match t.culture {
        METRO | KURO => &[(Stuff::Cement, 1.3), (Stuff::Glass, 0.7), (Stuff::Metal, 0.7), (Stuff::Clay, 0.3)],
        CROWN => &[(Stuff::Stone, 0.4), (Stuff::Lime, 0.4), (Stuff::Fine, 0.12), (Stuff::Glass, 0.2)],
        GRAU => &[(Stuff::Stone, 0.6), (Stuff::Metal, 0.1)],
        YUKI => &[(Stuff::Timber, 0.4), (Stuff::Lime, 0.5), (Stuff::Clay, 0.3)],
        DEEP => &[(Stuff::Metal, 0.8), (Stuff::Stone, 0.6), (Stuff::Clay, 0.3)],
        SALT => &[(Stuff::Timber, 0.6), (Stuff::Fibre, 0.4)],
        OSSU => &[(Stuff::Stone, 0.6), (Stuff::Clay, 0.6), (Stuff::Lime, 0.3)],
        HUSK => &[(Stuff::Flesh, 2.0), (Stuff::Metal, 1.0)],
        _ => &[(Stuff::Timber, 0.3), (Stuff::Fibre, 0.4), (Stuff::Lime, 0.2)],
    };
    own.iter().for_each(|(k, v)| g[*k as usize] += v);
    // and what is made here
    let gone = land.gone.lock();
    let mut made: FxHashMap<u16, f32> = FxHashMap::default();
    for (i, l) in t.lots.iter().enumerate() {
        if !gone.contains(&(ti as u16, i as u16)) {
            *made.entry(arch::kin(l.order.works_as())).or_insert(0.0) += 1.0;
        }
    }
    let size = (t.lots.len() as f32 / 40.0).max(1.0);
    for (a, k, v) in [
        (SAWMILL, Stuff::Timber, 1.0), (JOINERY, Stuff::Timber, 0.3), (QUARRY, Stuff::Stone, 1.4), (MASON, Stuff::Stone, 0.5), (MASON, Stuff::Lime, 0.5), (MINE_HEAD, Stuff::Stone, 0.7), (MINE_HEAD, Stuff::Metal, 0.9),
        (POTTERY, Stuff::Clay, 0.8), (GLASSWORKS, Stuff::Glass, 1.2), (SMITHY, Stuff::Metal, 0.25), (FOUNDRY, Stuff::Metal, 1.1), (RECYCLER, Stuff::Metal, 0.7), (RECYCLER, Stuff::Fine, 0.1), (FACTORY, Stuff::Cement, 1.0), (FACTORY, Stuff::Metal, 0.5), (FACTORY, Stuff::Glass, 0.4),
        (WEAVER, Stuff::Fibre, 0.5), (FIELD, Stuff::Fibre, 0.12), (PASTURE, Stuff::Fibre, 0.15), (JEWELLER, Stuff::Fine, 0.15),
    ] {
        g[k as usize] += made.get(&a).map_or(0.0, |n| v * n.min(4.0) / size);
    }
    g
}

/// How good each trade is at bringing in each sort of stuff.
pub fn brings(r: Role) -> &'static [(Stuff, f32)] {
    match r {
        Role::Woodcutter => &[(Stuff::Timber, 1.6)],
        Role::Carpenter | Role::Shipwright => &[(Stuff::Timber, 0.5)],
        Role::Miner => &[(Stuff::Stone, 1.4), (Stuff::Metal, 1.2), (Stuff::Clay, 0.8), (Stuff::Fine, 0.5)],
        Role::Mason => &[(Stuff::Stone, 1.2), (Stuff::Lime, 1.2), (Stuff::Clay, 0.9), (Stuff::Cement, 1.0), (Stuff::Fine, 0.4)],
        Role::Smith | Role::Mechanic => &[(Stuff::Metal, 0.6), (Stuff::Cement, 0.4)],
        Role::Farmer | Role::Herder | Role::Weaver => &[(Stuff::Fibre, 0.35)],
        Role::Labourer | Role::Builder => &[(Stuff::Timber, 0.8), (Stuff::Stone, 0.8), (Stuff::Clay, 0.8), (Stuff::Lime, 0.7), (Stuff::Glass, 0.7), (Stuff::Metal, 0.6), (Stuff::Fibre, 0.9), (Stuff::Earth, 1.0), (Stuff::Cement, 0.9), (Stuff::Fine, 0.3)],
        _ => &[(Stuff::Timber, 0.4), (Stuff::Stone, 0.4), (Stuff::Fibre, 0.5), (Stuff::Earth, 0.6)],
    }
}

/// Blocks' worth an ordinary pair of hands brings home in an hour from country that has plenty.
pub const LOAD: f32 = 34.0;

/// What a block is like from across the street, 0..1.
pub fn colour(k: block::Id) -> [f32; 3] {
    let c = crate::world::tex::mean(crate::world::tex::id(BLOCKS[(k as usize).min(BLOCKS.len() - 1)].tex[1]));
    [c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0]
}

/// The nearest thing to a block that is made of something else: about the same colour, for the same sort of
/// job, and nothing out of the ordinary. Nothing if there is no such thing.
pub fn instead(k: block::Id, of: Stuff) -> Option<block::Id> {
    static KNOWN: OnceLock<parking_lot::Mutex<FxHashMap<(block::Id, Stuff), Option<block::Id>>>> = OnceLock::new();
    let known = KNOWN.get_or_init(Default::default);
    if let Some(v) = known.lock().get(&(k, of)) {
        return *v;
    }
    let me = &BLOCKS[(k as usize).min(BLOCKS.len() - 1)];
    let c = colour(k);
    let job = f::ROOF | f::FLOOR;
    let mut best: Option<(f32, block::Id)> = None;
    for (i, b) in BLOCKS.iter().enumerate() {
        let i = i as block::Id;
        if i == k || stuff(i) != Some(of) || b.kind != me.kind || b.light != (0, 0, 0) || b.cost > 4.0 && of != Stuff::Fine || b.flags & f::NATURAL != 0 && of != Stuff::Earth && !matches!(i, SANDSTONE | LIMESTONE) {
            continue;
        }
        if matches!(i, HAZARD | BOOKSHELF | CRATE | SLUICE | SLUICE_UP | FARMLAND | HAY) || b.flags & f::SOFT != 0 && me.flags & f::ROOF == 0 && of != Stuff::Fibre {
            continue;
        }
        let t = colour(i);
        let off: f32 = (0..3).map(|j| (t[j] - c[j]).abs()).sum();
        let v = off + if (b.flags ^ me.flags) & job != 0 { 0.5 } else { 0.0 } + (me.beauty - b.beauty).max(0.0) * 0.2 + b.cost * 0.03;
        if best.is_none_or(|q| v < q.0) {
            best = Some((v, i));
        }
    }
    let v = best.map(|b| b.1);
    known.lock().insert((k, of), v);
    v
}

/// How gladly a builder turns from one sort of stuff to another.
pub fn kinship(from: Stuff, to: Stuff) -> f32 {
    use Stuff::*;
    match (from, to) {
        (Stone, Clay) | (Clay, Stone) => 0.9,
        (Stone, Cement) | (Cement, Stone) | (Clay, Cement) | (Cement, Clay) => 0.8,
        (Lime, Timber) | (Lime, Clay) => 0.75,
        (Timber, Clay) | (Timber, Stone) => 0.6,
        (Stone, Timber) | (Clay, Timber) | (Cement, Timber) => 0.65,
        (Clay, Fibre) | (Timber, Fibre) => 0.5,
        (Fibre, Timber) => 0.75,
        (Metal, Timber) => 0.5,
        (Metal, Stone) => 0.35,
        (Fine, Stone) => 0.9,
        (Fine, Lime) => 0.6,
        (Glass, Timber) => 0.4,
        (Fibre, Clay) => 0.6,
        (_, Earth | Flesh | Fine | Glass) => 0.0,
        _ => 0.25,
    }
}

/// What has been brought, in words.
pub fn some_of(i: u16, n: u32) -> String {
    item::some(n.min(u16::MAX as u32) as u16, item::def(i).name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_made_of_something() {
        let mut by: Vec<Vec<&str>> = vec![vec![]; STUFFS + 1];
        for (i, b) in BLOCKS.iter().enumerate() {
            by[stuff(i as u16).map_or(STUFFS, |s| s as usize)].push(b.name);
        }
        for (k, v) in by.iter().enumerate() {
            eprintln!("{}: {}", Stuff::ALL.get(k).map_or("by hand", |s| s.text()), v.join(", "));
        }
        for (a, b) in [(OAK, Stuff::Timber), (COBBLE, Stuff::Stone), (RED_BRICK, Stuff::Clay), (PLASTER_WHITE, Stuff::Lime), (THATCH, Stuff::Fibre), (IRON, Stuff::Metal), (GLASS, Stuff::Glass), (CONCRETE, Stuff::Cement), (GRASS, Stuff::Earth), (GOLD, Stuff::Fine), (ROOF_RED, Stuff::Clay), (ROOF_SLATE, Stuff::Stone), (STONE_BRICK, Stuff::Stone)] {
            assert_eq!(stuff(a), Some(b), "{}", BLOCKS[a as usize].name);
        }
        // what will do for what: a stone wall in timber is still a wall, and a tiled roof in thatch still a roof
        for (a, k) in [(COBBLE, Stuff::Timber), (STONE_BRICK, Stuff::Clay), (ROOF_RED, Stuff::Fibre), (ROOF_SLATE, Stuff::Timber), (PLASTER_WHITE, Stuff::Timber), (CONCRETE, Stuff::Stone), (OAK, Stuff::Stone)] {
            let b = instead(a, k).expect("something will do");
            eprintln!("{} in {}: {}", BLOCKS[a as usize].name, k.text(), BLOCKS[b as usize].name);
            assert!(stuff(b) == Some(k) && BLOCKS[b as usize].kind == BLOCKS[a as usize].kind);
            assert_eq!(BLOCKS[a as usize].flags & f::ROOF, BLOCKS[b as usize].flags & f::ROOF, "{}", BLOCKS[b as usize].name);
        }
        // every sort of stuff has something one could bring for it
        for k in Stuff::ALL {
            assert_eq!(worth(k.sample()).map(|w| w.0), Some(k), "{}", k.text());
        }
        let mut y = Yard::default();
        assert!(!y.take(COBBLE) && y.want[Stuff::Stone as usize] == 1.0);
        y.put(Stuff::Stone, 1.6);
        assert!(y.take(COBBLE) && y.take(st(COBBLE, shape::SLAB)) && !y.has(st(COBBLE, shape::SLAB)) && y.take(LANTERN));
    }
}
