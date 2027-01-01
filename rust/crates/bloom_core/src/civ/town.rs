//! Streets, squares, districts and plots.
//!
//! A town is planned around the roads that reach it. The pattern belongs to its people:
//! Meridian lays grids, the Crownlands draw boulevards, Hearthvale lets the cows decide.
//! Buildings are then dealt out along the street fronts, the ones everybody needs first
//! and nearest the middle, the rest wherever their trade and their purse put them.

use super::arch::*;
use super::canvas::{MarkKind, Stand};
use super::grow::{Field, Grow};
use super::history::{Kind, Settlement};
use super::place::Placed;
use super::plan::{self, Order};
use super::style::*;
use super::ward::{likes, Quarter};
use crate::noise::{fbm2, perlin2};
use crate::rng::{hash, Rng};
use crate::world::block::{fast, id, Id, DIR};
use crate::world::far::Mass;
use crate::world::map::Map;
use crate::world::props::{self, Use};

pub const WILD: u8 = 0;
pub const ROAD: u8 = 1;
pub const WALK: u8 = 2;
pub const PLAZA_T: u8 = 3;
pub const LOT: u8 = 4;
pub const WALL_T: u8 = 5;
pub const GREEN: u8 = 6;
/// What a town keeps open on purpose (`scheme`): a way through a garden, water between walls, mown grass, flowers, a paved or
/// trodden yard, beans in rows, rails, a pond, trees, a clipped hedge, a tower in the wall of the town, and graves.
pub const PATH_T: u8 = 7;
pub const CANAL: u8 = 8;
pub const LAWN: u8 = 9;
pub const BED: u8 = 10;
pub const YARD: u8 = 11;
pub const CROP: u8 = 12;
pub const RAIL_T: u8 = 13;
pub const POND: u8 = 14;
pub const GROVE: u8 = 15;
pub const HEDGE_T: u8 = 16;
pub const TOWER_T: u8 = 17;
pub const GRAVE_T: u8 = 18;
/// Water that somebody has dug, or let in.
pub fn dug(tile: u8) -> bool {
    matches!(tile, CANAL | POND)
}

/// `Lot::plot` of whatever was decided on after the story began.
pub const LATER: u8 = 255;

/// Somewhere inside a building that matters to the people who use it.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    /// world position of the thing itself
    pub at: [f32; 3],
    pub dir: u8,
    pub what: SpotKind,
    pub room: &'static str,
    /// storey, or a flat's own number (64 and up) where a corridor divides a floor
    pub unit: u16,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpotKind {
    /// how many can sleep here
    Bed(u8),
    /// a profession's own bench
    Bench(Id),
    Seat,
}

#[derive(Clone)]
pub struct Lot {
    pub order: Order,
    pub stand: Stand,
    pub spots: Vec<Spot>,
    /// world cell just outside the door
    pub entry: [i32; 3],
    /// its shape on the horizon
    pub mass: Vec<Mass>,
    /// Nought for what stands when the story opens. Otherwise the number of an empty
    /// plot: every design that might one day fill it carries the same one. `LATER` for
    /// what somebody has thought of since.
    pub plot: u8,
    /// has machinery of its own that somebody must draw
    pub geared: bool,
    /// has a chimney, or a sign over the door
    pub marked: bool,
}
impl Lot {
    pub fn beds(&self) -> u32 {
        self.spots.iter().map(|s| if let SpotKind::Bed(n) = s.what { n as u32 } else { 0 }).sum()
    }
    pub fn arch(&self) -> &'static Arch {
        &ARCHES[self.order.works_as() as usize]
    }
    /// Is it so large that nobody finds their way about in it without knowing the house? (`ways::Guide`)
    pub fn vast(&self) -> bool {
        let ground = self.stand.w * self.stand.d;
        ground > 700 && { let top = self.mass.iter().map(|m| m.hi[1]).fold(0.0f32, f32::max) - self.stand.y as f32; ground as f32 * top > 20_000.0 }
    }
    /// Is there enough of it left to live in? (`wear`)
    pub fn roofed(&self) -> bool {
        self.order.wear < 40
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Street {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub half: f32,
    pub walk: f32,
    /// what it is called: one more than its place in `Town::ways`, or 0 for a street nobody named
    pub name: u8,
    /// how much of a street it is, from 1, the ones everybody comes in by, to 4, where two people cannot pass; 0 if nobody has said
    pub rank: u8,
    /// what sort (`sort`)
    pub sort: u8,
}
/// Sorts of street, by what there is on it.
pub mod sort {
    /// like any other
    pub const PLAIN: u8 = 0;
    /// trees down the middle
    pub const AVENUE: u8 = 1;
    /// a tram down the middle
    pub const TRAM: u8 = 2;
    /// for walking up and down: gravel, trees to both sides
    pub const WALK: u8 = 3;
    /// the way something is carried in procession, between lions
    pub const SACRED: u8 = 4;
    /// boards, over mud or over water
    pub const BOARDS: u8 = 5;
    /// under a roof from one end to the other
    pub const COVERED: u8 = 6;
    /// between the backs of two rows
    pub const MEWS: u8 = 7;
}

/// Something that runs along, over or under the streets: water in a cut, rails on legs.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Run {
    pub a: [f32; 2],
    pub b: [f32; 2],
    /// half as wide as it is
    pub half: f32,
    /// how high it lies at each end, in blocks: the face of the water, or what one walks on
    pub y: [f32; 2],
    pub sort: u8,
}
pub mod run {
    /// water between walls, and the same round a wall
    pub const CANAL: u8 = 0;
    pub const MOAT: u8 = 1;
    /// rails on legs of iron, on a beam of concrete, on arches of stone
    pub const IRON: u8 = 2;
    pub const BEAM: u8 = 3;
    pub const ARCHES: u8 = 4;
    /// water on arches
    pub const AQUEDUCT: u8 = 5;
    /// a roof over a street
    pub const ROOF: u8 = 6;
    /// a tower in the wall of the town: where its middle is, and where the middle of the town is from there
    pub const TOWER: u8 = 7;
    /// a fountain: the middle of it, twice
    pub const FOUNT: u8 = 8;
    /// where the train stops
    pub const STOP: u8 = 9;
    /// a bridge, from one bank to the other
    pub const SPAN: u8 = 10;
    /// where a street goes through the wall, from one side of the street to the other
    pub const PORTAL: u8 = 11;
    /// Is it over one's head?
    pub fn over(sort: u8) -> bool {
        matches!(sort, IRON..=ROOF | STOP)
    }
}

#[derive(Clone)]
pub struct Town {
    pub place: u16,
    pub culture: u8,
    pub wealth: f32,
    pub kind: Kind,
    /// grid corner in the world, and its side
    pub x0: i32,
    pub z0: i32,
    pub n: i32,
    pub tile: Field<u8>,
    /// ground in half-blocks
    pub h2: Field<i16>,
    /// how strongly the land is levelled here, 0..255
    pub hold: Field<u8>,
    pub wet: Field<bool>,
    pub lots: Grow<Lot>,
    pub streets: Grow<Street>,
    /// furniture of the street: kind, x, z, facing
    pub kit: Grow<(u16, f32, f32, f32)>,
    pub trees: Grow<(i32, i32)>,
    pub radius: f32,
    pub seed: u64,
    /// its neighbourhoods; the first is the heart of it
    pub wards: Grow<super::ward::Ward>,
    /// which of them each few metres belong to
    pub chart: Field<u8>,
    /// names of streets
    pub ways: Grow<String>,
    /// what runs over and under them
    pub runs: Grow<Run>,
}

impl Town {
    /// Has somebody laid it out on purpose (`scheme`), or has it come about street by street?
    pub fn laid(&self) -> bool {
        self.streets.iter().next().is_some_and(|s| s.rank > 0)
    }
}

/// How far out a place goes. `plans`: how the towns of this world are laid out (`Genesis::plans`); as they are now, a place is as large as the
/// people in it need it to be.
pub(super) fn radius(s: &Settlement, set: &crate::world::genesis::Genesis) -> f32 {
    if set.plans > 0 && super::scheme::lays(s) {
        let p = (s.people.max(8) as f32).sqrt();
        let k = super::terms::girth(set);
        // (the same number of people takes less ground in a small world, where there is less of it)
        let p = p / k.powf(0.75);
        let r = match s.kind {
            Kind::Capital if matches!(s.culture, METRO | KURO) => (330.0 + p * 7.6).clamp(560.0, 690.0) * set.cities.powf(0.55),
            Kind::Capital => (270.0 + p * 7.0).clamp(480.0, 610.0) * set.cities.powf(0.55),
            Kind::Town => (112.0 + p * 9.0).clamp(238.0, 300.0) * set.cities.powf(0.4),
            // (a fort is as large as what stands in it)
            Kind::Village if s.calling == super::terms::Calling::Garrison => 170.0,
            Kind::Village => (70.0 + p * 8.6).clamp(140.0, 184.0),
            _ => (46.0 + p * 8.0).clamp(84.0, 108.0),
        };
        return (r * k).round();
    }
    match s.kind {
        // (the two whose houses are the highest once had less ground than the others; now one of those houses takes a fifth of it)
        Kind::Capital => if matches!(s.culture, METRO | KURO) && !super::own::great::stand() { 205.0 } else { 220.0 },
        Kind::Town => 128.0,
        Kind::Village => 80.0,
        Kind::Hamlet => 48.0,
        Kind::Works => if s.purpose == "heart" { 70.0 } else { 42.0 },
        Kind::Nest => super::own::nest::site::AROUND,
        _ => 30.0,
    }
}

/// One line of the building programme: what, from how many people, one per how many
/// more, and how far out it belongs (0 centre .. 4 outside).
pub(crate) type Need = (u16, u32, u32, u8);
pub(crate) const NEEDS: &[Need] = &[
    (TOWN_HALL, 60, 900, 0), (TAVERN, 12, 80, 0), (TEMPLE, 90, 220, 0), (CHAPEL, 26, 170, 1), (SHRINE, 14, 150, 2), (CATHEDRAL, 280, 900, 0),
    (GENERAL, 18, 110, 1), (BAKERY, 28, 90, 1), (WATCH_HOUSE, 28, 170, 1), (CLINIC, 34, 170, 1), (SMITHY, 20, 130, 2), (SCHOOL, 40, 190, 2),
    (INN, 40, 190, 1), (GROCER, 45, 120, 1), (BUTCHER, 42, 130, 1), (JOINERY, 34, 150, 2), (MARKET_HALL, 80, 320, 0), (CAFE, 58, 90, 0),
    (NOODLES, 24, 70, 1), (TEAHOUSE, 40, 110, 1), (RESTAURANT, 84, 140, 0), (MART, 24, 80, 1), (ELECTRONICS, 76, 160, 1),
    (HOSPITAL, 150, 340, 1), (LIBRARY, 78, 300, 0), (BANK, 88, 260, 0), (POST_OFFICE, 60, 300, 0), (GUILDHALL, 86, 320, 0), (BATHHOUSE, 60, 220, 1),
    (TAILOR, 56, 150, 1), (COBBLER, 58, 190, 1), (BARBER, 66, 150, 1), (PHARMACY, 60, 180, 1), (BOOKSHOP, 88, 200, 1), (FLORIST, 88, 210, 1),
    (JEWELLER, 96, 210, 0), (TOYSHOP, 118, 270, 1), (FURNITURE, 108, 250, 1), (TOOLSHOP, 58, 190, 2), (ARMS, 76, 230, 1), (PAWN, 100, 250, 2),
    (DEPARTMENT, 200, 500, 0), (THEATRE, 118, 320, 0), (MUSIC_HALL, 100, 300, 1), (CLUB, 100, 200, 1), (CASINO, 170, 500, 1), (ARCADE, 66, 200, 1),
    (GYM, 100, 260, 2), (HOTEL, 140, 320, 0), (STREETFOOD, 76, 190, 1), (COURTHOUSE, 200, 900, 0), (PRISON, 200, 900, 3), (MUSEUM, 250, 900, 0),
    (ACADEMY, 250, 900, 1), (FIRE_STATION, 100, 320, 2), (BARRACKS, 118, 320, 2), (PRESS_HOUSE, 118, 420, 1), (ORPHANAGE, 108, 420, 2),
    (EMBASSY, 260, 900, 1), (OBSERVATORY, 200, 900, 3), (CLOCK_TOWER, 100, 500, 0), (PAGODA, 88, 320, 1), (MONASTERY, 220, 900, 3), (ARENA, 280, 900, 3),
    (PARK, 80, 160, 1), (PLAYGROUND, 56, 190, 2), (BANDSTAND, 90, 420, 1), (MONUMENT, 70, 220, 0), (ARCH, 150, 900, 0), (TOILETS, 90, 260, 1),
    (POTTERY, 48, 210, 2), (WEAVER, 48, 190, 2), (TANNERY, 60, 230, 3), (SAWMILL, 36, 260, 3), (MASON, 66, 260, 3), (SOAPWORKS, 66, 260, 2),
    (GLASSWORKS, 118, 420, 2), (BINDERY, 108, 420, 2), (LABORATORY, 118, 320, 2), (FACTORY, 100, 180, 3), (FOUNDRY, 118, 320, 3), (WAREHOUSE, 66, 180, 3),
    (GENERATOR, 80, 420, 3), (BREWERY, 58, 260, 3), (WINERY, 58, 320, 3), (SMOKEHOUSE, 40, 260, 3), (DAIRY, 38, 220, 3), (GRANARY, 22, 150, 3),
    (GARAGE, 58, 200, 2), (BIKE_TOWER, 150, 420, 1), (STATION, 118, 900, 3), (WATER_TOWER, 58, 420, 3), (RADIO_MAST, 88, 900, 3), (WATCHTOWER, 58, 220, 3),
    (TRAM_STOP, 118, 130, 1), (GREENHOUSE, 76, 260, 3), (MINE_HEAD, 30, 260, 3),
    (STABLE, 22, 140, 3), (BARN, 10, 60, 4), (COOP, 10, 90, 4), (WINDMILL, 24, 180, 4), (GRAVEYARD, 28, 420, 4), (APIARY, 30, 220, 4),
    (FIELD, 6, 14, 4), (PASTURE, 18, 60, 4), (ORCHARD, 22, 90, 4),
];

/// A stretch of street to build along: facing, line, from, to, pavement, how central.
pub(super) type Front = (usize, i32, i32, i32, i32, f32);

pub(super) struct Planner<'a> {
    pub(super) map: &'a Map,
    pub(super) s: &'a Settlement,
    pub(super) t: Town,
    pub(super) r: Rng,
    pub(super) good: (f32, f32),
    /// squares that people gather in: middle and half the side
    pub(super) squares: Vec<(i32, i32, i32)>,
    /// its streets, while there are still some to be taken up again
    pub(super) lanes: Vec<Street>,
    /// the town stands already, and this is somebody adding to it
    pub(super) later: bool,
    /// houses are only marked on the ground, and drawn when all of them have a place (`scheme`)
    pub(super) marked: bool,
}

/// `ways` are unit vectors toward the roads that arrive here.
pub fn plan_town(map: &Map, s: &Settlement, ways: &[(f32, f32)]) -> Town {
    plan_town_at(map, s, ways, &[])
}
/// A road that comes to a town from elsewhere: where it crosses the edge of it, how wide it is, and how it goes on from there, with how high it lies.
#[derive(Clone, Debug)]
pub struct Gate {
    pub at: (f32, f32),
    pub half: f32,
    pub on: Vec<[f32; 3]>,
}
/// The same, where it is known exactly at which places those roads come to the edge of it.
pub fn plan_town_at(map: &Map, s: &Settlement, ways: &[(f32, f32)], gates: &[Gate]) -> Town {
    if s.kind == Kind::Ruin {
        return super::fallen::plan_fallen(map, s, ways);
    }
    if s.kind == Kind::Nest {
        return super::own::nest::site::plan_nest(map, s);
    }
    let rad = radius(s, &map.set);
    let n = (rad as i32 + 36) * 2 + 1;
    let cells = (n * n) as usize;
    let seed = s.seed;
    let mut r = Rng::new(seed);
    let a = r.f32() * std::f32::consts::TAU;
    let mut p = Planner {
        map,
        s,
        t: Town {
            place: s.id, culture: s.culture, wealth: s.wealth, kind: s.kind, x0: s.x - n / 2, z0: s.z - n / 2, n, tile: Field::all(WILD, cells), h2: Field::all(0, cells),
            hold: Field::all(0, cells), wet: Field::all(false, cells), lots: Grow::new(), streets: Grow::new(), kit: Grow::new(), trees: Grow::new(), radius: rad, seed, wards: Grow::new(), chart: Field::all(0, 0), ways: Grow::new(), runs: Grow::new(),
        },
        r,
        good: (a.cos(), a.sin()),
        squares: vec![],
        lanes: vec![],
        later: false,
        marked: false,
    };
    p.survey();
    match s.kind {
        // (whoever has settled it that way gets towns as they are laid out now)
        _ if map.set.plans > 0 && super::scheme::lays(s) => { super::scheme::lay(&mut p, ways, gates); return p.t }
        Kind::Works => p.works(),
        Kind::Outpost => p.lonely(),
        _ => {
            p.square();
            p.plan_streets(ways);
            p.square();
            p.build(ways);
            p.rejoin();
            // (what was laid round the great works since has no name yet)
            p.baptise(&mut Rng::new(crate::rng::hash(seed, &[0xBA97])));
            p.dress();
        }
    }
    p.settle_edges();
    p.t.streets = p.lanes.into();
    super::lately::streets(&mut p.t);
    p.t
}

impl Planner<'_> {
    #[inline]
    pub(super) fn i(&self, x: i32, z: i32) -> Option<usize> {
        let (a, b) = (x - self.t.x0, z - self.t.z0);
        (a >= 0 && b >= 0 && a < self.t.n && b < self.t.n).then_some((b * self.t.n + a) as usize)
    }
    pub(super) fn at(&self, x: i32, z: i32) -> u8 {
        self.i(x, z).map_or(255, |i| self.t.tile.at(i))
    }
    pub(super) fn dist(&self, x: f32, z: f32) -> f32 {
        ((x - self.s.x as f32).powi(2) + (z - self.s.z as f32).powi(2)).sqrt()
    }

    /// Read the land and decide how level it can be made.
    pub(super) fn survey(&mut self) {
        let n = self.t.n;
        let step = 4;
        let m = n / step + 2;
        let mut g = vec![0.0f32; (m * m) as usize];
        for b in 0..m {
            for a in 0..m {
                let (h, w) = self.map.ground((self.t.x0 + a * step) as f32, (self.t.z0 + b * step) as f32);
                g[(b * m + a) as usize] = h.max(w + 1.0);
            }
        }
        // broad smoothing: towns sit on terraces, not on every bump
        let reach = if self.s.kind == Kind::Capital { 9 } else if self.s.kind == Kind::Town { 7 } else { 5 };
        for _ in 0..3 {
            for along in [true, false] {
                let src = g.clone();
                for b in 0..m {
                    for a in 0..m {
                        let (mut s, mut k) = (0.0, 0.0);
                        for q in -reach..=reach {
                            let (x, z) = if along { (a + q, b) } else { (a, b + q) };
                            s += src[(z.clamp(0, m - 1) * m + x.clamp(0, m - 1)) as usize];
                            k += 1.0;
                        }
                        g[(b * m + a) as usize] = s / k;
                    }
                }
            }
        }
        for z in 0..n {
            for x in 0..n {
                let (fx, fz) = (x as f32 / step as f32, z as f32 / step as f32);
                let (a, b) = (fx as i32, fz as i32);
                let q = |a: i32, b: i32| g[(b.min(m - 1) * m + a.min(m - 1)) as usize];
                let (u, v) = (fx.fract(), fz.fract());
                let h = (q(a, b) * (1.0 - u) + q(a + 1, b) * u) * (1.0 - v) + (q(a, b + 1) * (1.0 - u) + q(a + 1, b + 1) * u) * v;
                self.t.h2.set((z * n + x) as usize, (h * 2.0).round() as i16);
            }
        }
        // where the water really is, at half resolution
        for z in (0..n).step_by(2) {
            for x in (0..n).step_by(2) {
                let (h, w) = self.map.ground((self.t.x0 + x) as f32 + 0.5, (self.t.z0 + z) as f32 + 0.5);
                if w > 0.0 && h < w {
                    for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        if x + a < n && z + b < n {
                            self.t.wet.set(((z + b) * n + x + a) as usize, true);
                        }
                    }
                }
            }
        }
        self.drain();
    }

    /// A pond in the way of a street is filled in; only a lake, a river or the sea is let be.
    fn drain(&mut self) {
        let n = self.t.n;
        let mut seen = vec![false; (n * n) as usize];
        for from in 0..(n * n) as usize {
            if !self.t.wet.at(from) || seen[from] {
                continue;
            }
            let (mut all, mut edge) = (vec![from], false);
            seen[from] = true;
            let mut k = 0;
            while k < all.len() {
                let (x, z) = (all[k] as i32 % n, all[k] as i32 / n);
                for (dx, dz) in DIR {
                    let (a, b) = (x + dx, z + dz);
                    if a < 0 || b < 0 || a >= n || b >= n {
                        edge = true;
                        continue;
                    }
                    let j = (b * n + a) as usize;
                    if self.t.wet.at(j) && !seen[j] {
                        seen[j] = true;
                        all.push(j);
                    }
                }
                k += 1;
            }
            if all.len() < if edge { 260 } else { 1100 } {
                all.into_iter().for_each(|i| self.t.wet.set(i, false));
            }
        }
    }

    // ------------------------------------------------------------ streets

    pub(super) fn street(&mut self, a: (f32, f32), b: (f32, f32), half: f32, walk: f32) {
        // nobody bridges a lake for the sake of a side street
        self.street_over(a, b, half, walk, if half >= 3.0 { 34.0 } else { 14.0 });
    }
    /// The same, for a street that is worth a bridge so many metres long.
    pub(super) fn street_over(&mut self, a: (f32, f32), b: (f32, f32), half: f32, walk: f32, most: f32) {
        let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let (mut b, mut len) = (b, len);
        let (mut run, mut k) = (0.0, 0.0);
        while k < len {
            let (x, z) = (a.0 + (b.0 - a.0) * k / len, a.1 + (b.1 - a.1) * k / len);
            if self.i(x as i32, z as i32).is_some_and(|i| self.t.wet.at(i)) { run += 2.0 } else { run = 0.0 }
            let ends_wet = most.is_finite() && k + 2.0 >= len && run > 3.0;
            if run > most || ends_wet {
                let stop = (k - run - 1.0).max(0.0);
                b = (a.0 + (b.0 - a.0) * stop / len, a.1 + (b.1 - a.1) * stop / len);
                len = stop;
                break;
            }
            k += 2.0;
        }
        if len < 4.0 {
            return;
        }
        let s = Street { a: [a.0, a.1], b: [b.0, b.1], half, walk, name: 0, rank: 0, sort: 0 };
        self.pave(&s);
        self.lanes.push(s);
    }
    /// Put a street on the ground.
    pub(super) fn pave(&mut self, s: &Street) {
        let (a, b, half, walk) = ((s.a[0], s.a[1]), (s.b[0], s.b[1]), s.half, s.walk);
        let len = (b.0 - a.0).hypot(b.1 - a.1).max(0.01);
        let r = half + walk;
        let (x0, x1) = ((a.0.min(b.0) - r) as i32, (a.0.max(b.0) + r) as i32 + 1);
        let (z0, z1) = ((a.1.min(b.1) - r) as i32, (a.1.max(b.1) + r) as i32 + 1);
        for z in z0..=z1 {
            for x in x0..=x1 {
                let (px, pz) = (x as f32 + 0.5 - a.0, z as f32 + 0.5 - a.1);
                let t = ((px * (b.0 - a.0) + pz * (b.1 - a.1)) / (len * len)).clamp(0.0, 1.0);
                let d = ((px - (b.0 - a.0) * t).powi(2) + (pz - (b.1 - a.1) * t).powi(2)).sqrt();
                let Some(i) = self.i(x, z) else { continue };
                if self.t.tile.at(i) == LOT {
                    continue; // what is built stays built
                }
                if d <= half {
                    self.t.tile.set(i, ROAD);
                } else if d <= r && self.open(self.t.tile.at(i)) {
                    self.t.tile.set(i, WALK);
                }
            }
        }
    }

    /// Widths of arterial, street and lane, with their pavements.
    pub(super) fn widths(&self) -> [(f32, f32); 3] {
        let big = matches!(self.s.kind, Kind::Capital | Kind::Town);
        match self.s.culture {
            METRO => if big { [(5.5, 4.0), (3.5, 3.0), (2.0, 1.0)] } else { [(3.5, 3.0), (3.0, 2.0), (1.5, 1.0)] },
            KURO => if big { [(5.0, 4.0), (3.0, 3.0), (1.5, 1.0)] } else { [(3.0, 3.0), (2.5, 2.0), (1.5, 1.0)] },
            CROWN => if big { [(4.5, 3.5), (3.0, 2.0), (1.5, 1.0)] } else { [(3.0, 2.0), (2.5, 1.0), (1.5, 0.0)] },
            OSSU | GRAU => [(3.5, 1.0), (2.5, 1.0), (1.5, 0.0)],
            YUKI => [(3.5, 1.0), (2.0, 0.0), (1.5, 0.0)],
            _ => [(2.5, 0.0), (2.0, 0.0), (1.4, 0.0)],
        }
    }

    pub(super) fn streets(&mut self, ways: &[(f32, f32)]) {
        let (cx, cz) = (self.s.x as f32, self.s.z as f32);
        let rad = self.t.radius;
        let [main, side, lane] = self.widths();
        let grid = matches!(self.s.culture, METRO | KURO);
        let formal = matches!(self.s.culture, YUKI | OSSU) && self.s.kind != Kind::Hamlet;
        let walled = self.walled();
        // every road that arrives runs to the middle; there are always at least two ways out
        let mut out: Vec<(f32, f32)> = vec![];
        for w in ways {
            let q = if grid || formal || walled { axis(*w) } else { *w };
            if out.iter().all(|o| o.0 * q.0 + o.1 * q.1 < 0.8) {
                out.push(q);
            }
        }
        for d in 0..4 {
            let q = (DIR[d].0 as f32, DIR[d].1 as f32);
            let need = if grid || formal { 4 } else { 2 };
            if out.len() < need && out.iter().all(|o| o.0 * q.0 + o.1 * q.1 < 0.5) {
                out.push(q);
            }
        }
        if self.s.culture == CROWN && self.s.kind != Kind::Hamlet {
            // boulevards from a star
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let d = (a.cos(), a.sin());
                let arterial = k % 2 == 0;
                if self.s.kind == Kind::Village && !arterial {
                    continue;
                }
                let e = rad * if arterial { 1.0 } else { 0.86 };
                let w = if arterial { main } else { side };
                self.street((cx, cz), (cx + d.0 * e, cz + d.1 * e), w.0, w.1);
            }
            let mut q = 44.0;
            while q < rad * 0.84 {
                let c = q * 0.42; // clipped corners keep the ring round
                let p = [(q - c, -q), (q, -q + c), (q, q - c), (q - c, q), (-q + c, q), (-q, q - c), (-q, -q + c), (-q + c, -q)];
                for k in 0..8 {
                    let (a, b) = (p[k], p[(k + 1) % 8]);
                    self.street((cx + a.0, cz + a.1), (cx + b.0, cz + b.1), side.0, side.1);
                }
                q += 43.0;
            }
        } else if grid || formal {
            let (bx, bz) = match self.s.culture { METRO => (58.0, 50.0), KURO => (50.0, 46.0), OSSU => (48.0, 48.0), _ => (46.0, 50.0) };
            let lines = |step: f32, r: &mut Rng| -> Vec<f32> {
                let mut v = vec![0.0];
                let mut p = step * 0.92;
                while p < rad * 0.94 {
                    v.push(p + r.range(-3.0, 3.0));
                    v.push(-p + r.range(-3.0, 3.0));
                    p += step;
                }
                v
            };
            let xs = lines(bx, &mut self.r);
            let zs = lines(bz, &mut self.r);
            for (k, x) in xs.iter().enumerate() {
                let e = (rad * rad - x * x).max(0.0).sqrt();
                let w = if k == 0 { main } else if k % 3 == 0 && grid { main } else { side };
                self.street((cx + x, cz - e), (cx + x, cz + e), w.0, w.1);
            }
            for (k, z) in zs.iter().enumerate() {
                let e = (rad * rad - z * z).max(0.0).sqrt();
                let w = if k == 0 { main } else { side };
                self.street((cx - e, cz + z), (cx + e, cz + z), w.0, w.1);
            }
        } else {
            // paths that became streets
            let count = if walled { out.len().max(4) } else { out.len() };
            for k in 0..count {
                let d = if k < out.len() { out[k] } else { (DIR[k % 4].0 as f32, DIR[k % 4].1 as f32) };
                let mut p = (cx, cz);
                let mut turn = 0.0f32;
                let steps = (rad / 15.0) as i32;
                let mut pts = vec![p];
                for _ in 0..steps {
                    turn = (turn + self.r.range(-0.20, 0.20)).clamp(-0.42, 0.42) * if walled { 0.35 } else { 1.0 };
                    let (c, s) = (turn.cos(), turn.sin());
                    let q = (d.0 * c - d.1 * s, d.0 * s + d.1 * c);
                    p = (p.0 + q.0 * 15.0, p.1 + q.1 * 15.0);
                    pts.push(p);
                }
                for w in pts.windows(2) {
                    self.street(w[0], w[1], main.0, main.1);
                }
                // side lanes, squarer than the street they leave
                let every = if self.s.kind == Kind::Hamlet { 99 } else { 3 };
                let large = matches!(self.s.kind, Kind::Capital | Kind::Town);
                for (j, q) in pts.iter().enumerate().skip(2) {
                    if (j + k) % every != 0 {
                        continue;
                    }
                    let ax = axis((-d.1, d.0));
                    for sgn in [-1.0, 1.0] {
                        let reach = rad * if large { self.r.range(0.50, 0.92) } else { self.r.range(0.34, 0.66) } * (1.0 - self.dist(q.0, q.1) / rad * 0.4);
                        let mut e = *q;
                        let mut left = reach;
                        let mut hop = 0;
                        while left > 0.0 {
                            let l = 18.0f32.min(left);
                            let j = self.r.range(-2.6, 2.6);
                            let nx = (e.0 + ax.0 * sgn * l + ax.1 * j, e.1 + ax.1 * sgn * l + ax.0 * j);
                            if self.dist(nx.0, nx.1) > rad || self.i(nx.0 as i32, nx.1 as i32).is_none_or(|i| self.t.wet.at(i)) {
                                break;
                            }
                            self.street(e, nx, side.0, side.1);
                            // back lanes run beside the main street, a plot's depth away
                            if large && hop % 3 == 2 {
                                for q in [-1.0, 1.0] {
                                    if self.r.chance(0.72) {
                                        let l2 = self.r.range(26.0, 44.0) * q;
                                        self.street(nx, (nx.0 + ax.1 * l2, nx.1 + ax.0 * l2), lane.0, lane.1);
                                    }
                                }
                            }
                            e = nx;
                            left -= l;
                            hop += 1;
                        }
                    }
                }
            }
        }
    }

    pub(super) fn walled(&self) -> bool {
        match self.s.culture {
            GRAU | OSSU => matches!(self.s.kind, Kind::Capital | Kind::Town),
            YUKI | CROWN => self.s.kind == Kind::Capital,
            _ => false,
        }
    }

    fn square(&mut self) {
        let r = match self.s.kind { Kind::Capital => 21, Kind::Town => 15, Kind::Village => 10, _ => 7 };
        self.squares.retain(|q| (q.0, q.1) != (self.s.x, self.s.z));
        self.squares.insert(0, (self.s.x, self.s.z, r));
        let round = self.s.culture == CROWN;
        for dz in -r..=r {
            for dx in -r..=r {
                if round && dx * dx + dz * dz > r * r {
                    continue;
                }
                if let Some(i) = self.i(self.s.x + dx, self.s.z + dz) {
                    self.t.tile.set(i, PLAZA_T);
                }
            }
        }
    }

    // ------------------------------------------------------------ plots

    /// How well-off this corner of town is.
    fn tier_at(&mut self, x: f32, z: f32) -> f32 {
        if let Some(w) = self.t.ward_at(x as i32, z as i32) {
            // neighbours differ, but not by much
            return w.tier + fbm2(self.s.seed as u32, x * 0.018, z * 0.018, 2) * 0.5 + self.r.range(-0.4, 0.4);
        }
        let rad = self.t.radius;
        let (dx, dz) = ((x - self.s.x as f32) / rad, (z - self.s.z as f32) / rad);
        let side = dx * self.good.0 + dz * self.good.1;
        let near = 0.55 - (dx * dx + dz * dz).sqrt();
        let patch = fbm2(self.s.seed as u32, x * 0.018, z * 0.018, 2);
        let spread = if matches!(self.s.kind, Kind::Capital | Kind::Town) { 1.0 } else { 0.6 };
        self.s.wealth + (side * 1.35 + near * 1.1 + patch * 0.9) * spread + self.r.range(-0.35, 0.35)
    }

    /// Ground that is nobody's yet. (The leftover middles of blocks are anybody's, later on.)
    #[inline]
    pub(super) fn open(&self, tile: u8) -> bool {
        tile == WILD || self.later && tile == GREEN
    }

    /// Try to stand a plot against the street at `u` along it. `f` is the way it faces.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn place(&mut self, o: &Order, f: usize, u: i32, line: i32, reach: i32, limit: f32) -> Option<(i32, i32)> {
        let (stand, front) = self.fit(o, f, u, line, reach, limit)?;
        self.pave_gap(f, u, line, stand.w, front);
        self.claim(o, stand);
        Some((stand.w, front))
    }
    /// Pave the gap between a front and its street.
    pub(super) fn pave_gap(&mut self, f: usize, u: i32, line: i32, w: i32, front: i32) {
        for a in 0..w {
            for v in 0..front {
                let (x, z) = from_line(f, line, u + a, v);
                if let Some(i) = self.i(x, z) {
                    if self.open(self.t.tile.at(i)) {
                        self.t.tile.set(i, WALK);
                    }
                }
            }
        }
    }
    /// Would it stand there? Where exactly, and how far back from the line of the street.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn fit(&self, o: &Order, f: usize, u: i32, line: i32, reach: i32, limit: f32) -> Option<(Stand, i32)> {
        let (w, d) = plan::footprint(o);
        let cell = |u: i32, v: i32| from_line(f, line, u, v);
        let mut front = 0;
        let mut least = i32::MAX;
        for a in 0..w {
            // first free cell past the pavement
            let mut v = 0;
            loop {
                let (x, z) = cell(u + a, v);
                match self.at(x, z) {
                    t if self.open(t) => break,
                    LOT | WALL_T | 255 => return None,
                    _ => {}
                }
                v += 1;
                if v > reach + 5 {
                    return None;
                }
            }
            front = front.max(v);
            least = least.min(v);
        }
        if front - least > 5 {
            return None;
        }
        let (mut lo, mut hi) = (i16::MAX, i16::MIN);
        for v in front..front + d {
            for a in 0..w {
                let (x, z) = cell(u + a, v);
                let i = self.i(x, z)?;
                if !self.open(self.t.tile.at(i)) || self.t.wet.at(i) {
                    return None;
                }
                lo = lo.min(self.t.h2.at(i));
                hi = hi.max(self.t.h2.at(i));
            }
        }
        // a mountain village cuts its terraces deep; a city has flatter ground to choose from
        if hi - lo > if matches!(self.s.kind, Kind::Capital | Kind::Town) { 15 } else { 26 } {
            return None;
        }
        let (cx, cz) = cell(u + w / 2, front + d / 2);
        if self.dist(cx as f32, cz as f32) > limit {
            return None;
        }
        let ((ax, az), (bx, bz)) = (cell(u, front), cell(u + w - 1, front + d - 1));
        let (x, z) = (ax.min(bx), az.min(bz));
        // sit level with the street at the door
        let (sx, sz) = cell(u + w / 2, front - 1);
        let y = (self.i(sx, sz).map_or(lo, |i| self.t.h2.at(i)) as i32).div_euclid(2);
        Some((Stand { x, y, z, rot: f as u8, w, d }, front))
    }

    /// Take the ground, raise the plan once to learn what is inside, and move on.
    pub(super) fn claim(&mut self, o: &Order, stand: Stand) {
        let (sw, sd) = stand.span();
        for z in stand.z..stand.z + sd {
            for x in stand.x..stand.x + sw {
                if let Some(i) = self.i(x, z) {
                    self.t.tile.set(i, LOT);
                    self.t.h2.set(i, (stand.y * 2) as i16);
                }
            }
        }
        self.t.lots.push(if self.marked { Lot { order: *o, stand, spots: vec![], entry: [stand.x, stand.y + 1, stand.z], mass: vec![], plot: 0, geared: false, marked: false } } else { inspect(o, stand) });
    }

    pub(super) fn order(&mut self, arch: u16, tier: f32) -> Order {
        let a = &ARCHES[arch as usize];
        Order { arch, culture: self.s.culture, tier: (tier.round().clamp(0.0, 4.0) as u8).clamp(a.tier.0, a.tier.1), seed: self.r.next_u64(), attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 }
    }

    /// The same, for a spot: built as its neighbourhood builds, by whoever lives there.
    pub(super) fn order_at(&mut self, arch: u16, tier: f32, x: f32, z: f32) -> Order {
        let mut o = self.order(arch, tier);
        // (where houses have a design that is handed on, it is that of the street with something of whoever builds it: `guild::gene`)
        if let Some(g) = self.t.ward_at(x as i32, z as i32).map(|w| (w.gene, w.culture)).filter(|g| g.0 != 0) {
            let of = if g.1 != o.culture && builds(g.1, arch) { g.1 } else { o.culture };
            o.form = super::scheme::tuned(super::guild::gene::Gene(g.0).child(of, 0.30, &mut self.r), &self.map.set).0;
        } else if self.map.set.plans > 0 && self.s.culture < 9 {
            o.form = super::scheme::tuned(super::guild::gene::Gene::of(self.s.culture, self.s.seed).child(self.s.culture, 0.30, &mut self.r), &self.map.set).0;
        }
        if let Some((look, culture)) = self.t.ward_at(x as i32, z as i32).map(|w| (w.look, w.culture)) {
            if culture != o.culture && builds(culture, arch) {
                (o.culture, o.look) = (culture, look);
            } else if culture == o.culture && self.r.chance(0.8) {
                o.look = look;
            }
            // and as well kept as its street
            let t = self.t.tier_of(x as i32, z as i32);
            if t < 1.6 && !self.later && !matches!(ARCHES[arch as usize].cat, Cat::Farm | Cat::Mega) {
                o.wear = ((1.6 - t) * 17.0 + self.r.range(-6.0, 9.0)).clamp(0.0, 34.0) as u8;
            }
        }
        o
    }
    /// The quarter a spot is in, if the town has any.
    pub(super) fn quarter(&self, x: f32, z: f32) -> Option<Quarter> {
        self.t.ward_at(x as i32, z as i32).map(|w| w.kind)
    }

    /// All the street fronts, nearest the middle first: facing, line, range, reach.
    pub(super) fn fronts(&self) -> Vec<Front> {
        let mut v = self.fronts_of(&self.lanes);
        // and the sides of the squares
        for (x, z, q) in &self.squares {
            let d = self.dist(*x as f32, *z as f32) + *q as f32;
            for (f, line) in [(0usize, z + q - 1), (2, z - q + 1), (3, x + q - 1), (1, x - q + 1)] {
                let c = if f % 2 == 0 { x } else { z };
                v.push((f, line, c - q - 4, c + q + 4, 3, d));
            }
        }
        v.sort_by(|a, b| a.5.total_cmp(&b.5));
        v
    }
    /// Both sides of some streets.
    pub(super) fn fronts_of(&self, lanes: &[Street]) -> Vec<Front> {
        let mut v = vec![];
        for s in lanes {
            let (dx, dz) = (s.b[0] - s.a[0], s.b[1] - s.a[1]);
            let along_x = dx.abs() >= dz.abs();
            let r = (s.half + s.walk).ceil() as i32;
            let (u0, u1) = if along_x { (s.a[0].min(s.b[0]), s.a[0].max(s.b[0])) } else { (s.a[1].min(s.b[1]), s.a[1].max(s.b[1])) };
            // long and slanting streets are taken in pieces so the front can follow them
            let pieces = ((u1 - u0) / if dx.abs().min(dz.abs()) > 3.0 { 14.0 } else { 60.0 }).ceil().max(1.0) as i32;
            for k in 0..pieces {
                let (a, b) = (u0 + (u1 - u0) * k as f32 / pieces as f32, u0 + (u1 - u0) * (k + 1) as f32 / pieces as f32);
                let m = (a + b) * 0.5;
                let line = if along_x { s.a[1] + dz / dx * (m - s.a[0]) } else { s.a[0] + dx / dz * (m - s.a[1]) };
                let (mx, mz) = if along_x { (m, line) } else { (line, m) };
                let d = self.dist(mx, mz);
                for f in if along_x { [0usize, 2] } else { [3, 1] } {
                    v.push((f, line as i32, a as i32, b as i32, r, d));
                }
            }
        }
        v
    }

    fn build(&mut self, ways: &[(f32, f32)]) {
        let c = self.s.culture;
        let people = self.s.people;
        self.centrepiece();
        if self.walled() {
            self.wall(ways);
        }
        // what else they are known for, while there is still room to choose from
        for a in super::site::great_works_of(self.s, self.map.seed, self.map.set.plans).into_iter().skip((self.s.kind == Kind::Capital) as usize) {
            if ARCHES[a as usize].own.is_some_and(|o| o.site == Site::Quay) {
                self.by_water(a, true, false);
            } else {
                self.precinct(a);
            }
        }
        self.great_yard();
        let (own, odd) = self.specialities();
        for (a, site) in odd {
            match site {
                Site::Height => self.on_a_height(a),
                _ => self.by_water(a, site == Site::Quay, false),
            };
        }
        let fronts = self.fronts();
        // two quarters are what they are because of what stands in them: those houses come before anybody else's
        let lit = self.evening(&fronts);
        self.from_home(&fronts);
        // then what makes the place theirs chooses its ground, the largest before the rest
        let mut own = own;
        own.sort_by_key(|(a, _)| { let q = &ARCHES[*a as usize]; std::cmp::Reverse(q.w.1 * q.d.1) });
        self.deal(&own, &fronts);
        // (and what a modern town is not to be without: on a street, or, if none had room for it, on one of its own)
        let fronts = if self.owed(&fronts) { self.fronts() } else { fronts };
        // ---- the programme
        let mut jobs: Vec<(u16, u8)> = vec![];
        for (a, from, per, zone) in NEEDS {
            if !builds(c, *a) || people < *from {
                continue;
            }
            if *a == MINE_HEAD && c != DEEP {
                continue;
            }
            let n = 1 + (people - from) / per;
            let n = match *a { FIELD => n.min(14), PASTURE | ORCHARD => n.min(5), _ => n.min(9) };
            let n = n.saturating_sub(lit.iter().filter(|l| *l == a).count() as u32);
            for _ in 0..n {
                jobs.push((*a, *zone));
            }
        }
        if self.s.kind == Kind::Capital {
            // a capital has at least one of everything its people know how to make
            for a in 0..PLAIN as u16 {
                let k = &ARCHES[a as usize];
                let shore = matches!(a, WHARF | BOATYARD | FISHERY | LIGHTHOUSE);
                if builds(c, a) && !matches!(k.cat, Cat::Mega | Cat::Husk | Cat::Home) && !matches!(a, RUIN | CAMP | QUARRY | GATEHOUSE | WELLHOUSE | WATERMILL) && !(shore && !self.s.coast) && !lit.contains(&a) && !jobs.iter().any(|j| j.0 == a) {
                    jobs.push((a, 3));
                }
            }
        }
        if self.s.coast {
            self.shore();
        }
        self.mill();
        // the first of every trade, then roofs over heads, then more of the same, then the
        // fields; and whatever room is left goes to those still without a bed
        let mut seen = std::collections::HashSet::new();
        let (mut first, mut more, mut land) = (vec![], vec![], vec![]);
        for j in jobs {
            if j.1 == 4 { land.push(j) } else if seen.insert(j.0) { first.push(j) } else { more.push(j) }
        }
        let small = matches!(self.s.kind, Kind::Hamlet | Kind::Village);
        if small {
            // a village is mostly houses: put the first few round the green
            self.deal(&first[..first.len().min(3)], &fronts);
            self.homes(&fronts, 0.6);
            self.deal(&first[first.len().min(3)..], &fronts);
        } else {
            let head = first.len() / 3;
            self.deal(&first[..head], &fronts);
            self.homes(&fronts, 0.35);
            self.deal(&first[head..], &fronts);
        }
        self.homes(&fronts, 1.0);
        self.deal(&more, &fronts);
        self.deal(&land, &fronts);
        self.homes(&fronts, 1.0);
        // where the streets are full or the ground was poor, houses stand back from the road
        let (x, z, rad) = (self.s.x, self.s.z, self.t.radius);
        let back: Vec<_> = (-4..=4i32)
            .flat_map(|k| {
                let at = k * 22 + 11;
                let d = at.abs() as f32;
                [(0usize, z + at, x - rad as i32, x + rad as i32, 2, d), (3, x + at, z - rad as i32, z + rad as i32, 2, d)]
            })
            .filter(|f| f.5 < rad)
            // a stretch at a time, and only where there is a street within a few steps
            .flat_map(|(f, line, u0, u1, reach, d)| (u0..u1).step_by(24).map(move |u| (f, line, u, (u + 24).min(u1), reach, d)))
            .filter(|(f, line, u0, u1, _, _)| {
                let m = (u0 + u1) / 2;
                let (x, z) = if f % 2 == 0 { (m, *line) } else { (*line, m) };
                (-24..=24).step_by(4).any(|b| (-24..=24).step_by(4).any(|a| self.at(x + a, z + b) == ROAD))
            })
            .collect();
        self.homes(&back, 0.95);
        self.squeeze();
        self.plots(&fronts, &back);
    }

    /// Ground kept free for what the town has not needed yet, with three designs drawn
    /// up for each piece of it.
    fn plots(&mut self, fronts: &[Front], back: &[Front]) {
        let c = self.s.culture;
        let rad = self.t.radius;
        let n = match self.s.kind { Kind::Capital => 6, Kind::Town => 4, Kind::Village => 3, _ => 1 };
        let trades: Vec<u16> = [BAKERY, SMITHY, TAVERN, CAFE, TEAHOUSE, GENERAL, JOINERY, TAILOR, LIBRARY, BOOKSHOP, POTTERY, FLORIST, NOODLES, BATHHOUSE, CLINIC, WEAVER, PARK].into_iter().filter(|a| builds(c, *a)).collect();
        let mut got = 0u8;
        let all: Vec<Front> = fronts.iter().rev().chain(back).copied().collect();
        for (k, (f, line, u0, u1, reach, _)) in all.iter().enumerate() {
            if got as usize >= n {
                break;
            }
            // homes and trades turn about
            let a = if got % 2 == 0 || trades.is_empty() { self.home_for(1.6, false, 1, None) } else { trades[(self.r.below(trades.len()) + k) % trades.len()] };
            let o = self.order(a, self.s.wealth + 0.4);
            let w = plan::footprint(&o).0;
            let hit = (*u0..=(*u1 - w).max(*u0)).step_by(5).any(|u| self.place(&o, *f, u, *line, *reach, rad + 14.0).is_some());
            if !hit {
                continue;
            }
            got += 1;
            let first = self.t.lots.last_mut().expect("just placed");
            first.plot = got;
            let stand = first.stand;
            // two more ways of using the same ground
            for t in 1..3 {
                let other = if t == 1 { a } else { self.home_for(2.4, true, 1, None) };
                let mut q = self.order(other, self.s.wealth + 0.4 * t as f32);
                (q.w, q.d) = (stand.w, stand.d);
                if plan::footprint(&q) == (stand.w, stand.d) {
                    let mut l = inspect(&q, stand);
                    l.plot = got;
                    self.t.lots.push(l);
                }
            }
        }
    }

    /// Give each trade in the list the best address still free.
    pub(super) fn deal(&mut self, jobs: &[(u16, u8)], fronts: &[Front]) {
        let rad = self.t.radius;
        for (a, zone) in jobs {
            let zone = *zone;
            // look for the best address for this trade: in a quarter where it belongs, about as far out as
            // it should be, and not next door to another of the same
            let want = [0.0, 0.26, 0.52, 0.86, 1.12][zone as usize] * rad;
            let limit = if zone == 4 { rad + 30.0 } else { rad };
            let same: Vec<(f32, f32)> = self.t.lots.iter().filter(|l| kin(l.order.arch) == kin(*a)).map(|l| (l.stand.x as f32, l.stand.z as f32)).collect();
            let mut order: Vec<(f32, usize)> = (0..fronts.len())
                .map(|i| {
                    let (f, line, u0, u1, _, d) = fronts[i];
                    let (mx, mz) = if f % 2 == 0 { ((u0 + u1) as f32 * 0.5, line as f32) } else { (line as f32, (u0 + u1) as f32 * 0.5) };
                    let jitter = self.r.range(-10.0, 10.0);
                    let v = match self.quarter(mx, mz) {
                        Some(q) if zone < 4 => (d - want).abs() * 0.4 - likes(q, *a) * rad * 0.7,
                        _ => (d - want).abs(),
                    };
                    let crowd = same.iter().any(|p| (p.0 - mx).hypot(p.1 - mz) < 85.0);
                    (v + jitter + if crowd { rad * 0.4 } else { 0.0 }, i)
                })
                .collect();
            order.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut done = false;
            for (_, i) in order.into_iter().take(if zone == 0 { 70 } else { 50 }) {
                let (f, line, u0, u1, reach, _) = fronts[i];
                let (mx, mz) = if f % 2 == 0 { ((u0 + u1) as f32 * 0.5, line as f32) } else { (line as f32, (u0 + u1) as f32 * 0.5) };
                let t = self.tier_at(mx, mz) + if zone == 0 { 0.5 } else { 0.0 };
                let o = self.order_at(*a, t, mx, mz);
                let w = plan::footprint(&o).0;
                let from = u0 - 2;
                let to = u1 + 2 - w;
                if to < from {
                    if self.place(&o, f, (u0 + u1 - w) / 2, line, reach, limit).is_some() {
                        done = true;
                        break;
                    }
                    continue;
                }
                let start = self.r.int(from, to);
                let hit = (start..=to).chain(from..start).step_by(3).any(|u| self.place(&o, f, u, line, reach, limit).is_some());
                if hit {
                    done = true;
                    break;
                }
            }
            if !done && self.s.kind == Kind::Capital {
                // squeeze it in somewhere
                let o = self.order(*a, self.s.wealth);
                let w = plan::footprint(&o).0;
                'all: for (f, line, u0, u1, reach, _) in fronts {
                    for u in (*u0 - 4..=*u1 + 4 - w).step_by(4) {
                        if self.place(&o, *f, u, *line, *reach, rad + 24.0).is_some() {
                            break 'all;
                        }
                    }
                }
            }
        }
    }

    /// Fill what is left with places to live until everyone has a bed.
    fn homes(&mut self, fronts: &[Front], share: f32) {
        let c = self.s.culture;
        let rad = self.t.radius;
        let mut beds: u32 = self.t.lots.iter().map(|l| l.beds_for_locals()).sum();
        let want = ((self.s.people + self.s.people / 12 + 2) as f32 * share) as u32;
        let dense = matches!(c, METRO | KURO | CROWN | GRAU) && matches!(self.s.kind, Kind::Capital | Kind::Town);
        // people live everywhere, but mostly where people live
        let mut order: Vec<(f32, &Front)> = fronts
            .iter()
            .map(|f| {
                let (mx, mz) = if f.0 % 2 == 0 { ((f.2 + f.3) as f32 * 0.5, f.1 as f32) } else { (f.1 as f32, (f.2 + f.3) as f32 * 0.5) };
                let k = match self.quarter(mx, mz) {
                    Some(Quarter::Homes) => 0.0,
                    Some(Quarter::Slum | Quarter::Foreign | Quarter::Villas) => 0.15,
                    Some(Quarter::Edge | Quarter::Harbour | Quarter::College | Quarter::Heart) => 0.4,
                    Some(Quarter::Works | Quarter::Garrison) => 0.7,
                    Some(_) => 0.6,
                    None => 0.0,
                };
                (k + f.5 / rad * 0.45 + if self.t.wards.is_empty() { 0.0 } else { self.r.f32() * 0.7 }, f)
            })
            .collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        let all = order.len();
        for pass in 0..2 {
            for (k, (f, line, u0, u1, reach, dist)) in order.iter().map(|o| o.1).enumerate() {
                // where there are more people than there is street, they live on top of one another
                let short = want.saturating_sub(beds) as f32;
                let tight = matches!(self.s.kind, Kind::Capital | Kind::Town) && short > (all - k) as f32 * if pass == 0 { 1.6 } else { 0.4 };
                let mut u = *u0 + 1;
                let mut row: Option<usize> = None;
                while u < *u1 {
                    if beds >= want {
                        return;
                    }
                    let (mx, mz) = if f % 2 == 0 { (u as f32, *line as f32) } else { (*line as f32, u as f32) };
                    let t = self.tier_at(mx, mz);
                    let inner = dist / rad < 0.6;
                    let a = if tight && self.r.chance(0.6) { self.block_of(t) } else { self.home_for(t, inner, pass, self.quarter(mx, mz)) };
                    let mut o = self.order_at(a, t, mx, mz);
                    let terrace = dense && inner && matches!(a, ROW_HOUSE | TOWNHOUSE | APARTMENTS | TENEMENT);
                    if terrace {
                        // share a wall with the last one if it is right there
                        let near = row.is_some();
                        let low = matches!(f, 0 | 1); // the building's left hand is toward smaller u
                        o.attached = if near { if low { [false, false, false, true] } else { [false, true, false, false] } } else { [false; 4] };
                    }
                    if let Some((w, _)) = self.place(&o, *f, u, *line, *reach, rad + 4.0) {
                        beds += self.t.lots.last().map_or(0, |l| l.beds_for_locals());
                        u += w;
                        row = terrace.then(|| self.t.lots.len() - 1);
                    } else {
                        u += 3;
                        row = None;
                    }
                }
            }
        }
    }

    /// The most beds these people know how to put on a plot.
    fn block_of(&mut self, t: f32) -> u16 {
        let list: &[u16] = match self.s.culture {
            METRO => if t > 1.6 { &[SKYSCRAPER, APARTMENTS] } else { &[TENEMENT, APARTMENTS] },
            KURO => if t > 1.6 { &[SKYSCRAPER, APARTMENTS] } else { &[CAPSULE, TENEMENT] },
            CROWN | GRAU | OSSU => if t > 1.0 { &[APARTMENTS] } else { &[TENEMENT] },
            DEEP => &[TENEMENT, LODGING],
            _ => &[LODGING, ROW_HOUSE],
        };
        list[self.r.below(list.len())]
    }
    fn home_for(&mut self, t: f32, inner: bool, pass: i32, q: Option<Quarter>) -> u16 {
        let c = self.s.culture;
        let t = (t + self.r.range(-0.3, 0.3)).round().clamp(0.0, 4.0) as i32;
        let big = matches!(self.s.kind, Kind::Capital | Kind::Town);
        // some quarters have ideas of their own
        let own: Option<&[u16]> = match q {
            Some(Quarter::Slum) => Some(match c { METRO => &[TENEMENT, TENEMENT, ROW_HOUSE], KURO => &[CAPSULE, TENEMENT, LODGING, CAPSULE], CROWN | GRAU => &[TENEMENT, LODGING, ROW_HOUSE], _ => &[SHACK, LODGING, SHACK, ROW_HOUSE, COTTAGE] }),
            Some(Quarter::Villas) => Some(match c { METRO | KURO => &[VILLA, SKYSCRAPER, MANSION, TOWNHOUSE], _ => &[VILLA, MANSION, TOWNHOUSE, VILLA] }),
            Some(Quarter::Heart | Quarter::Market | Quarter::Night) if self.r.chance(0.7) => Some(match c { METRO | KURO => &[APARTMENTS, SKYSCRAPER, LOFT], CROWN => &[APARTMENTS, TOWNHOUSE, LOFT], GRAU | OSSU => &[TOWNHOUSE, LOFT, APARTMENTS, ROW_HOUSE], _ => &[TOWNHOUSE, ROW_HOUSE, LODGING] }),
            Some(Quarter::Works | Quarter::Harbour) if self.r.chance(0.6) => Some(match c { METRO | KURO => &[TENEMENT, APARTMENTS, LODGING], _ => &[ROW_HOUSE, LODGING, COTTAGE] }),
            Some(Quarter::Edge) if self.r.chance(0.5) => Some(&[FARMHOUSE, COTTAGE, LONGHOUSE]),
            _ => None,
        };
        let list: &[u16] = own.unwrap_or(match (c, t) {
            (METRO, 0..=1) => &[TENEMENT, APARTMENTS, ROW_HOUSE],
            (METRO, 2) => &[APARTMENTS, APARTMENTS, TOWNHOUSE, SKYSCRAPER],
            (METRO, 3) => &[SKYSCRAPER, APARTMENTS, TOWNHOUSE],
            (METRO, _) => &[VILLA, SKYSCRAPER, MANSION],
            (KURO, 0..=1) => &[CAPSULE, TENEMENT, LODGING],
            (KURO, 2) => &[CAPSULE, APARTMENTS, ROW_HOUSE],
            (KURO, 3) => &[SKYSCRAPER, APARTMENTS],
            (KURO, _) => &[SKYSCRAPER, VILLA],
            (CROWN, 0) => &[TENEMENT, LODGING, ROW_HOUSE],
            (CROWN, 1..=2) => &[ROW_HOUSE, TOWNHOUSE, APARTMENTS],
            (CROWN, 3) => &[TOWNHOUSE, APARTMENTS, LOFT],
            (CROWN, _) => &[VILLA, MANSION, APARTMENTS],
            (_, 0) => &[SHACK, COTTAGE, LODGING, LONGHOUSE],
            (_, 1) => &[COTTAGE, ROW_HOUSE, COTTAGE, LODGING],
            (_, 2) => &[TOWNHOUSE, FARMHOUSE, ROW_HOUSE, COTTAGE],
            (_, 3) => &[TOWNHOUSE, VILLA, FARMHOUSE],
            _ => &[VILLA, MANSION, TOWNHOUSE],
        });
        let mut a = list[self.r.below(list.len())];
        // large blocks do not stand in villages, nor in what is left over on the second pass
        if (!big || pass > 0) && matches!(a, APARTMENTS | SKYSCRAPER | MANSION | TENEMENT | CAPSULE) {
            a = if matches!(c, METRO | KURO) { ROW_HOUSE } else { COTTAGE };
        }
        if !builds(c, a) {
            a = if builds(c, COTTAGE) { COTTAGE } else { ROW_HOUSE };
        }
        if inner && a == FARMHOUSE && big {
            a = TOWNHOUSE;
        }
        a
    }

    /// The thing in the middle of the square; in capitals, the thing beside it.
    fn centrepiece(&mut self) {
        let (cx, cz) = (self.s.x, self.s.z);
        let c = self.s.culture;
        let a = if matches!(self.s.kind, Kind::Hamlet | Kind::Village) && !matches!(c, METRO | KURO) { WELLHOUSE } else { MONUMENT };
        let o = self.order(a, self.s.wealth);
        let (w, d) = plan::footprint(&o);
        let y = (self.i(cx, cz).map_or(160, |i| self.t.h2.at(i)) as i32).div_euclid(2);
        self.claim(&o, Stand { x: cx - w / 2, y, z: cz - d / 2, rot: 2, w, d });
        if self.s.kind != Kind::Capital {
            return;
        }
        let mega = super::site::great_works(c, self.map.seed, self.map.set.plans)[0];
        let o = self.order(mega, 4.0);
        let (w, d) = plan::footprint(&o);
        // stand it at the head of the square, on whichever side is driest and flattest
        let mut best: Option<(f32, Stand)> = None;
        for f in 0..4usize {
            for off in [24, 30, 40, 54] {
                for slide in [0, -18, 18, -36, 36] {
                    // facing `f` means standing on the opposite side of the square
                    let (sw, sd) = if f % 2 == 0 { (w, d) } else { (d, w) };
                    let (x, z) = match f {
                        0 => (cx - sw / 2 + slide, cz + off),
                        2 => (cx - sw / 2 + slide, cz - off - sd + 1),
                        3 => (cx + off, cz - sd / 2 + slide),
                        _ => (cx - off - sw + 1, cz - sd / 2 + slide),
                    };
                    let (mut wet, mut lo, mut hi, mut road) = (0, i16::MAX, i16::MIN, 0);
                    let mut inside = true;
                    for b in (0..sd).step_by(3) {
                        for a in (0..sw).step_by(3) {
                            match self.i(x + a, z + b) {
                                None => inside = false,
                                Some(i) => {
                                    wet += self.t.wet.at(i) as i32;
                                    lo = lo.min(self.t.h2.at(i));
                                    hi = hi.max(self.t.h2.at(i));
                                    road += matches!(self.t.tile.at(i), LOT | PLAZA_T) as i32 * 9;
                                }
                            }
                        }
                    }
                    if !inside {
                        continue;
                    }
                    let score = -(wet as f32) * 4.0 - (hi - lo) as f32 * 1.2 - road as f32 - off as f32 * 0.4 - (slide as f32).abs() * 0.7;
                    if best.as_ref().is_none_or(|b| score > b.0) {
                        let y = (self.i(cx, cz).map_or(160, |i| self.t.h2.at(i)) as i32).div_euclid(2).max((lo as i32 + hi as i32) / 4);
                        best = Some((score, Stand { x, y, z, rot: f as u8, w, d }));
                    }
                }
            }
        }
        if let Some((_, s)) = best {
            // an approach from the square to its door
            let (sw, sd) = s.span();
            let (mx, mz) = (s.x + sw / 2, s.z + sd / 2);
            let (dx, dz) = DIR[s.rot as usize];
            let edge = (mx + dx * (sw / 2 + 1), mz + dz * (sd / 2 + 1));
            // straight out of the door as far as the edge of the square, and along that if it has to be
            let q = 19;
            let turn = if dx == 0 { (edge.0, cz - dz * q) } else { (cx - dx * q, edge.1) };
            self.street((edge.0 as f32, edge.1 as f32), (turn.0 as f32, turn.1 as f32), 5.0, 2.0);
            let side = if dx == 0 { (edge.0.clamp(cx - q, cx + q), turn.1) } else { (turn.0, edge.1.clamp(cz - q, cz + q)) };
            if side != turn {
                self.street((turn.0 as f32, turn.1 as f32), (side.0 as f32, side.1 as f32), 4.0, 2.0);
            }
            // nothing else may use the ground it stands on
            for z in s.z - 2..s.z + sd + 2 {
                for x in s.x - 2..s.x + sw + 2 {
                    if let Some(i) = self.i(x, z) {
                        if matches!(self.t.tile.at(i), ROAD | WALK | WILD) {
                            self.t.tile.set(i, WALK);
                            self.t.wet.set(i, false);
                            self.t.h2.set(i, (s.y * 2) as i16);
                        }
                    }
                }
            }
            self.claim(&o, s);
        }
    }

    /// A ring of wall with a gatehouse on each way out.
    fn wall(&mut self, _ways: &[(f32, f32)]) {
        let (cx, cz) = (self.s.x, self.s.z);
        let rw = self.t.radius + 3.0;
        // gates first: the four axes always leave through one
        for f in 0..4usize {
            let (dx, dz) = DIR[f];
            let o = self.order(GATEHOUSE, self.s.wealth);
            let (w, d) = plan::footprint(&o);
            let (gx, gz) = (cx + dx * rw as i32, cz + dz * rw as i32);
            if self.i(gx, gz).is_none_or(|i| self.t.wet.at(i)) {
                continue;
            }
            self.street((cx as f32, cz as f32), ((gx + dx * 14) as f32, (gz + dz * 14) as f32), 3.0, 1.0);
            let (sw, sd) = if f % 2 == 0 { (w, d) } else { (d, w) };
            let y = (self.i(gx, gz).map_or(160, |i| self.t.h2.at(i)) as i32).div_euclid(2);
            self.claim(&o, Stand { x: gx - sw / 2, y, z: gz - sd / 2, rot: f as u8, w, d });
        }
        let n = self.t.n;
        for b in 0..n {
            for a in 0..n {
                let (dx, dz) = ((self.t.x0 + a - cx) as f32, (self.t.z0 + b - cz) as f32);
                // a squircle: straighter sides than a circle, no weak corners
                let q = (dx.abs().powf(3.2) + dz.abs().powf(3.2)).powf(1.0 / 3.2);
                // out a little here and in a little there, but true at the four gates
                let t = dz.atan2(dx);
                let rw = rw * (1.0 + perlin2(self.s.seed as u32 ^ 0x3A11, t.cos() * 1.7, t.sin() * 1.7) * 0.16 * (2.0 * t).sin().abs());
                let i = (b * n + a) as usize;
                if (q - rw).abs() <= 1.6 && !self.t.wet.at(i) && self.t.tile.at(i) != LOT {
                    self.t.tile.set(i, WALL_T);
                }
            }
        }
    }

    /// A water mill, if there is a bank to put one on: dry underneath, and the race
    /// along its side close enough to the river to be fed by it.
    fn mill(&mut self) {
        if !builds(self.s.culture, WATERMILL) || self.s.people < 20 || !self.t.wet.iter().any(|w| w) {
            return;
        }
        for _ in 0..1 + (self.s.people > 160) as i32 {
            let o = self.order(WATERMILL, self.s.wealth);
            let (w, d) = plan::footprint(&o);
            let mut best: Option<(f32, Stand)> = None;
            for _ in 0..1400 {
                let f = self.r.below(4);
                let (sw, sd) = if f % 2 == 0 { (w, d) } else { (d, w) };
                let k = self.t.n / 2 - 4;
                let (x, z) = (self.s.x + self.r.int(-k, k - sw), self.s.z + self.r.int(-k, k - sd));
                let s = Stand { x, y: 0, z, rot: f as u8, w, d };
                let (mut lo, mut hi, mut ok) = (i16::MAX, i16::MIN, true);
                'ground: for v in (0..d).step_by(2).chain([d - 1]) {
                    for u in (0..w).step_by(2).chain([w - 1]) {
                        let (px, pz) = s.cell(u, v);
                        let Some(i) = self.i(px, pz).filter(|i| matches!(self.t.tile.at(*i), WILD | WALK) && !self.t.wet.at(*i)) else { ok = false; break 'ground };
                        lo = lo.min(self.t.h2.at(i));
                        hi = hi.max(self.t.h2.at(i));
                    }
                }
                if !ok || hi - lo > 9 || (0..d).any(|v| (0..w).any(|u| { let (px, pz) = s.cell(u, v); !matches!(self.at(px, pz), WILD | WALK) })) {
                    continue;
                }
                // how much of the bank lies along the wheel's side
                let wet = (0..d).filter(|v| (0..5).any(|k| { let (px, pz) = s.cell(w + k, *v); self.i(px, pz).is_some_and(|i| self.t.wet.at(i)) })).count() as f32 / d as f32;
                if wet < 0.4 {
                    continue;
                }
                let q = wet * 40.0 - (hi - lo) as f32 * 1.5 - self.dist((x + sw / 2) as f32, (z + sd / 2) as f32) * 0.3;
                if best.as_ref().is_none_or(|b| q > b.0) {
                    best = Some((q, Stand { y: (lo as i32).div_euclid(2), ..s }));
                }
            }
            let Some((_, s)) = best else { return };
            let (sw, sd) = s.span();
            let (dx, dz) = DIR[s.rot as usize];
            self.lane_to((s.x + sw / 2 + dx * (sw / 2 + 1), s.z + sd / 2 + dz * (sd / 2 + 1)));
            self.claim(&o, s);
        }
    }

    /// Quays, boatyards and the light, where land meets water.
    fn shore(&mut self) {
        let c = self.s.culture;
        let mut list = vec![WHARF];
        if self.s.people > 40 {
            list.extend([FISHERY, BOATYARD]);
        }
        if self.s.people > 70 {
            list.extend([WHARF, LIGHTHOUSE]);
        }
        if self.s.kind == Kind::Capital {
            list.extend([WHARF, WHARF]);
        }
        for a in list {
            if builds(c, a) {
                self.by_water(a, a == WHARF, a == LIGHTHOUSE);
            }
        }
    }

    /// Join a plot that stands apart to the nearest street.
    pub(super) fn lane_to(&mut self, e: (i32, i32)) {
        // round other people's houses, as anybody would walk
        if let Some(way) = self.way_between(e, 110.0) {
            for w in super::streets::simplify(&way, 0.9).windows(2) {
                self.street(w[0], w[1], 1.6, 0.0);
            }
            return;
        }
        let mut best = (f32::MAX, (self.s.x as f32, self.s.z as f32));
        for s in &self.lanes {
            for k in 0..=8 {
                let t = k as f32 / 8.0;
                let p = (s.a[0] + (s.b[0] - s.a[0]) * t, s.a[1] + (s.b[1] - s.a[1]) * t);
                let d = (p.0 - e.0 as f32).hypot(p.1 - e.1 as f32);
                if d < best.0 {
                    best = (d, p);
                }
            }
        }
        if best.0 < 90.0 {
            self.street((e.0 as f32, e.1 as f32), best.1, 1.6, 0.0);
        }
    }

    // ------------------------------------------------------------ street furniture

    fn dress(&mut self) {
        let c = self.s.culture;
        let modern = matches!(c, METRO | KURO);
        let paved = self.widths()[1].1 > 0.0;
        let streets = self.lanes.clone();
        let mut put: Vec<(f32, f32)> = vec![];
        let mut kit = vec![];
        let clear = |put: &[(f32, f32)], x: f32, z: f32, d: f32| put.iter().all(|p| (p.0 - x).abs() + (p.1 - z).abs() > d);
        for s in &streets {
            let (dx, dz) = (s.b[0] - s.a[0], s.b[1] - s.a[1]);
            let len = dx.hypot(dz);
            let (ux, uz) = (dx / len, dz / len);
            let edge = s.half + if s.walk >= 1.0 { 0.9 } else { 0.8 };
            let every = if self.s.kind == Kind::Hamlet { 22.0 } else { 15.0 };
            let mut t = 6.0;
            let mut k = 0;
            while t < len - 2.0 {
                for side in [-1.0f32, 1.0] {
                    if side > 0.0 && s.half < 3.0 {
                        continue;
                    }
                    let (x, z) = (s.a[0] + ux * t - uz * edge * side, s.a[1] + uz * t + ux * edge * side);
                    let tile = self.at(x.floor() as i32, z.floor() as i32);
                    if !(tile == WALK || (!paved && tile == WILD)) || !clear(&put, x, z, 7.0) {
                        continue;
                    }
                    // the lamp's arm reaches over the road
                    let face = if ux.abs() > uz.abs() { if side > 0.0 { 0.0 } else { 2.0 } } else if side > 0.0 { 1.0 } else { 3.0 };
                    let item = match (k + (side > 0.0) as i32) % 4 {
                        0 | 2 => props::p::STREET_LAMP,
                        1 if s.half >= 3.0 && s.walk >= 2.0 => 9999,
                        _ => {
                            let v = kerbside(self.quarter(x, z), modern);
                            v[self.r.below(v.len())]
                        }
                    };
                    // nobody has mended the lamps where the rent is lowest
                    if item == props::p::STREET_LAMP && self.t.tier_of(x as i32, z as i32) < 0.9 && self.r.chance(0.5) {
                        continue;
                    }
                    put.push((x, z));
                    if item == 9999 {
                        self.t.trees.push((x.floor() as i32, z.floor() as i32));
                    } else if item == props::p::STREET_LAMP || paved || self.r.chance(0.4) {
                        kit.push((item, x, z, face));
                    }
                }
                t += every * 0.5;
                k += 1;
            }
        }
        // the square: stalls, seats, a board for notices
        let q = match self.s.kind { Kind::Capital => 21, Kind::Town => 15, Kind::Village => 10, _ => 7 } as f32;
        let (cx, cz) = (self.s.x as f32 + 0.5, self.s.z as f32 + 0.5);
        let n = match self.s.kind { Kind::Capital => 16, Kind::Town => 10, Kind::Village => 6, _ => 2 };
        for k in 0..n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU + 0.2;
            let (x, z) = (cx + a.cos() * (q - 2.4), cz + a.sin() * (q - 2.4));
            if self.at(x as i32, z as i32) != PLAZA_T || !clear(&put, x, z, 3.0) {
                continue;
            }
            let item = [props::p::BENCH, props::p::STREET_LAMP, props::p::POT_PLANT, props::p::STREET_LAMP][k % 4];
            let face = if a.cos().abs() > a.sin().abs() { if a.cos() > 0.0 { 3.0 } else { 1.0 } } else if a.sin() > 0.0 { 0.0 } else { 2.0 };
            put.push((x, z));
            kit.push((item, x, z, face));
        }
        self.t.kit = kit.into();
    }

    // ------------------------------------------------------------ the rest

    fn works(&mut self) {
        let list: &[u16] = match self.s.purpose.as_str() {
            "heart" => &[HUSK_HEART],
            "pens" => &[HUSK_PEN, HUSK_PEN],
            "line" => &[HUSK_LINE, HUSK_PEN],
            "vats" => &[HUSK_VATS, HUSK_ARCHIVE],
            "render" => &[HUSK_RENDER, HUSK_SCRAP],
            "ledger" => &[HUSK_ARCHIVE, HUSK_PEN],
            _ => &[HUSK_SCRAP, HUSK_RENDER],
        };
        let (cx, cz) = (self.s.x, self.s.z);
        self.street((cx as f32, (cz - 34) as f32), (cx as f32, (cz + 34) as f32), 3.0, 0.0);
        for (k, a) in list.iter().enumerate() {
            let o = self.order(*a, 2.0);
            let (w, d) = plan::footprint(&o);
            let y = (self.i(cx, cz).map_or(160, |i| self.t.h2.at(i)) as i32).div_euclid(2);
            let s = if *a == HUSK_HEART {
                Stand { x: cx - w / 2, y, z: cz - d / 2, rot: 0, w, d }
            } else if k == 0 {
                Stand { x: cx + 4, y, z: cz - w / 2, rot: 3, w, d }
            } else {
                Stand { x: cx - 4 - d + 1, y, z: cz - w / 2, rot: 1, w, d }
            };
            self.claim(&o, s);
        }
        // the soil around is already theirs
        let n = self.t.n;
        for b in 0..n {
            for a in 0..n {
                let i = (b * n + a) as usize;
                let (x, z) = (self.t.x0 + a, self.t.z0 + b);
                let d = self.dist(x as f32, z as f32) + fbm2(9, x as f32 * 0.06, z as f32 * 0.06, 2) * 14.0;
                if self.t.tile.at(i) == WILD && d < self.t.radius && !self.t.wet.at(i) {
                    self.t.tile.set(i, GREEN);
                }
            }
        }
    }

    fn lonely(&mut self) {
        let p = self.s.purpose.clone();
        let list: &[u16] = {
            match p.as_str() {
                "mine" => &[MINE_HEAD, LODGING],
                "shrine" => &[SHRINE],
                "lighthouse" => &[LIGHTHOUSE],
                "camp" => &[CAMP],
                "watch" => &[WATCHTOWER, CAMP],
                "observatory" => &[OBSERVATORY],
                "monastery" => &[MONASTERY],
                "mast" => &[RADIO_MAST],
                "quarry" => &[QUARRY, SHACK],
                "monument" => &[MONUMENT],
                "mill" => &[WINDMILL, WATERMILL, FIELD],
                "graveyard" => &[GRAVEYARD],
                _ => &[RUIN],
            }
        };
        let (cx, cz) = (self.s.x, self.s.z);
        self.street((cx as f32, cz as f32 - 26.0), (cx as f32, cz as f32 + 26.0), 1.6, 0.0);
        if list.len() > 1 {
            self.street((cx as f32 - 26.0, cz as f32), (cx as f32 + 26.0, cz as f32), 1.6, 0.0);
        }
        let fronts = self.fronts();
        for a in list {
            // what a people cannot build, travellers from elsewhere have
            let mut o = self.order(*a, self.s.wealth);
            if !builds(self.s.culture, *a) {
                o.culture = (0..9).find(|c| builds(*c, *a)).unwrap_or(0);
            }
            let w = plan::footprint(&o).0;
            'put: for (f, line, u0, u1, reach, _) in &fronts {
                for u in (*u0 - w / 2..=*u1 + 6).step_by(2) {
                    if self.place(&o, *f, u, *line, *reach, 60.0).is_some() {
                        break 'put;
                    }
                }
            }
        }
    }

    /// Feather the levelled ground into the land around it.
    pub(super) fn settle_edges(&mut self) {
        let built: Vec<usize> = (0..self.t.tile.len()).filter(|i| self.t.tile.at(*i) != WILD).collect();
        self.feather(built);
    }
    /// The same, for some of it.
    pub(super) fn feather(&mut self, built: Vec<usize>) {
        let n = self.t.n;
        const REACH: i32 = 12;
        let mut near: Vec<(i32, i16)> = vec![(i32::MAX, 0); (n * n) as usize];
        let mut queue = std::collections::VecDeque::new();
        for i in built {
            if self.t.wet.at(i) && self.t.tile.at(i) != LOT {
                continue; // bridges leave the water alone
            }
            self.t.hold.set(i, 255);
            near[i] = (0, self.t.h2.at(i));
            queue.push_back(i);
        }
        while let Some(i) = queue.pop_front() {
            let (d, h) = near[i];
            if d >= REACH {
                continue;
            }
            let (x, z) = (i as i32 % n, i as i32 / n);
            for (dx, dz) in DIR {
                let (a, b) = (x + dx, z + dz);
                if a < 0 || b < 0 || a >= n || b >= n {
                    continue;
                }
                let j = (b * n + a) as usize;
                if near[j].0 > d + 1 {
                    near[j] = (d + 1, h);
                    queue.push_back(j);
                }
            }
        }
        // the leftover middles of city blocks are kept, one way or another
        let big = matches!(self.s.kind, Kind::Capital | Kind::Town);
        let modern = matches!(self.s.culture, METRO | KURO | CROWN);
        for i in 0..(n * n) as usize {
            let (d, h) = near[i];
            if big && d > 0 && d <= 9 && !self.t.wet.at(i) && self.t.tile.at(i) == WILD {
                let (x, z) = (self.t.x0 + i as i32 % n, self.t.z0 + i as i32 / n);
                let kept = modern || matches!(self.quarter(x as f32, z as f32), Some(Quarter::Slum | Quarter::Works | Quarter::Harbour | Quarter::Faith | Quarter::Villas | Quarter::Garrison));
                if kept && self.dist(x as f32, z as f32) < self.t.radius {
                    self.t.tile.set(i, GREEN);
                }
            }
            if d > 0 && d <= REACH && !self.t.wet.at(i) {
                let k = 1.0 - d as f32 / (REACH + 1) as f32;
                let hold = (k * k * (3.0 - 2.0 * k) * 255.0) as u8;
                // (what was levelled before, or lies nearer to something that was, stays as it is)
                if hold > self.t.hold.at(i) {
                    self.t.hold.set(i, hold);
                    self.t.h2.set(i, h);
                }
            }
        }
    }
}

/// A cell so far along the line of a street and so far back from it, on the side that faces `f`.
pub(super) fn from_line(f: usize, line: i32, u: i32, v: i32) -> (i32, i32) {
    match f {
        0 => (u, line + v),
        2 => (u, line - v),
        3 => (line + v, u),
        _ => (line - v, u),
    }
}

/// What stands about at the side of a street, which is most of what one remembers of it.
pub(super) fn kerbside(q: Option<Quarter>, modern: bool) -> &'static [u16] {
    use props::p::*;
    match (q, modern) {
        (Some(Quarter::Heart), true) => &[BENCH, POT_PLANT, ROAD_SIGN, POT_PLANT, STATUE, TRASH],
        (Some(Quarter::Heart), false) => &[BENCH, POT_PLANT, SIGNPOST, STATUE, FLAG, BENCH],
        (Some(Quarter::Market), true) => &[VENDING, TRASH, BICYCLE, ATM, BENCH, CRATE_S],
        (Some(Quarter::Market), false) => &[CART, BARREL, BASKET, CRATE_S, BENCH, SACK],
        (Some(Quarter::Villas), true) => &[POT_PLANT, BENCH, POT_PLANT, MAILBOX],
        (Some(Quarter::Villas), false) => &[POT_PLANT, BENCH, STATUE, POT_PLANT],
        (Some(Quarter::Slum), true) => &[TRASH, CRATE_S, TRASH, HYDRANT, BARROW, SACK],
        (Some(Quarter::Slum), false) => &[BARREL, CRATE_S, SACK, BROOM, BARROW, BUCKET],
        (Some(Quarter::Works), true) => &[CONE, HYDRANT, CRATE_S, BARREL, CRATE_S, TOOLBOX],
        (Some(Quarter::Works), false) => &[CRATE_S, BARREL, LOG_PILE, CART, BARROW, ORE_CART],
        (Some(Quarter::Harbour), _) => &[BARREL, NET, CRATE_S, ANCHOR, CRATE_S, BENCH],
        (Some(Quarter::Night), true) => &[VENDING, VENDING, TRASH, BICYCLE, SPEAKER, VENDING],
        (Some(Quarter::Night), false) => &[BARREL, BENCH, BRAZIER, SIGNPOST, BARREL],
        (Some(Quarter::Faith), _) => &[BENCH, STATUE, POT_PLANT, CANDLES],
        (Some(Quarter::Garrison), true) => &[CONE, FLAG, ROAD_SIGN, TRASH],
        (Some(Quarter::Garrison), false) => &[FLAG, BARREL, TARGET, CART],
        (Some(Quarter::College), true) => &[BICYCLE, BENCH, BICYCLE, POT_PLANT, STATUE],
        (Some(Quarter::College), false) => &[BENCH, STATUE, POT_PLANT, SIGNPOST],
        (Some(Quarter::Edge), _) => &[HAY_PILE, CART, BARREL, SIGNPOST, CHURN],
        (Some(Quarter::Foreign), true) => &[CRATE_S, BICYCLE, POT_PLANT, BASKET, BENCH],
        (Some(Quarter::Foreign), false) => &[BASKET, POT_PLANT, CART, BENCH, BARREL],
        (_, true) => &[TRASH, HYDRANT, ROAD_SIGN, VENDING, BICYCLE, BENCH, MAILBOX],
        (_, false) => &[BENCH, BARREL, SIGNPOST, POT_PLANT, CART],
    }
}

impl Lot {
    /// Beds somebody could call their own: not a cell, a ward or a hotel room.
    pub fn beds_for_locals(&self) -> u32 {
        self.spots.iter().map(|s| if let SpotKind::Bed(n) = s.what { if matches!(s.room, "cell" | "ward" | "guestroom" | "furniture" | "department" | "pens") { 0 } else { n as u32 } } else { 0 }).sum()
    }
}

/// Raise a plan and note everything in it that people will need to find.
pub fn inspect(o: &Order, stand: Stand) -> Lot {
    let p = plan::build(o);
    let mut spots = vec![];
    let room_of = |x: i32, y: i32, z: i32| p.c.rooms.iter().rev().find(|r| x >= r.x0 && x <= r.x1 && z >= r.z0 && z <= r.z1 && (r.y - y).abs() <= 1).map_or(("yard", 0), |r| (r.kind, r.unit));
    for q in &p.c.props {
        let what = match props::DEFS[q.kind as usize].what {
            Use::Sleep(_) => SpotKind::Bed(props::sleeps(q.kind)),
            Use::Sit(_) => SpotKind::Seat,
            _ => continue,
        };
        let (x, z) = stand.point(q.pos[0], q.pos[2]);
        let turn = ((-stand.yaw(q.yaw) / std::f32::consts::FRAC_PI_2).round() as i32).rem_euclid(4) as u8;
        let (room, unit) = room_of(q.pos[0] as i32, q.pos[1].round() as i32, q.pos[2] as i32);
        spots.push(Spot { at: [x, q.pos[1] + stand.y as f32, z], dir: turn, what, room, unit });
    }
    for y in -p.c.below..p.c.h {
        for z in 0..p.c.d {
            for x in 0..p.c.w {
                let s = p.c.get(x, y, z);
                if s == super::canvas::KEEP || fast()[id(s) as usize].kind != crate::world::block::Kind::Model {
                    continue;
                }
                let (wx, wz) = stand.cell(x, z);
                let d = stand.dir((crate::world::block::meta(s) & 3) as u8);
                let what = if id(s) == crate::world::block::ST_BED { SpotKind::Bed(1) } else { SpotKind::Bench(id(s)) };
                let (room, unit) = room_of(x, y, z);
                spots.push(Spot { at: [wx as f32 + 0.5, (y + stand.y) as f32, wz as f32 + 0.5], dir: d, what, room, unit });
            }
        }
    }
    let e = p.c.marks.iter().find(|m| m.kind == MarkKind::Entry).map_or((p.c.w / 2, 1, 0), |m| m.at);
    let (ex, ez) = stand.cell(e.0, e.2.max(0));
    let geared = !p.c.movers.is_empty() || p.c.marks.iter().any(|m| matches!(m.kind, MarkKind::Machine(_)));
    let marked = p.c.marks.iter().any(|m| matches!(m.kind, MarkKind::Smoke | MarkKind::Sign));
    let placed = Placed { stand, plan: std::sync::Arc::new(p) };
    let mut mass = vec![];
    placed.masses(&mut mass);
    Lot { order: *o, stand, spots, entry: [ex, stand.y + e.1, ez], mass, plot: 0, geared, marked }
}

pub(super) fn axis(d: (f32, f32)) -> (f32, f32) {
    if d.0.abs() > d.1.abs() { (d.0.signum(), 0.0) } else { (0.0, d.1.signum()) }
}

impl Town {
    #[inline]
    pub fn ix(&self, x: i32, z: i32) -> Option<usize> {
        let (a, b) = (x - self.x0, z - self.z0);
        (a >= 0 && b >= 0 && a < self.n && b < self.n).then_some((b * self.n + a) as usize)
    }
    pub fn tile_at(&self, x: i32, z: i32) -> u8 {
        self.ix(x, z).map_or(WILD, |i| self.tile.at(i))
    }
    /// How high a thing of the street stands that has been put there (`kit`). Pavement goes up by half steps. A lawn, and ground that is nobody's, goes up by whole ones: a heap lies on that, and does not hang
    /// half a step above it.
    pub fn stands_at(&self, kind: u16, i: usize) -> f32 {
        let h = self.h2.at(i) as i32;
        if matches!(kind, props::p::HEAD_HEAP | props::p::PART_HEAP) && matches!(self.tile.at(i), GREEN | WILD) { h.div_euclid(2) as f32 + 1.0 } else { h as f32 * 0.5 + 1.0 }
    }
    /// A letter for each tile, two metres to a character.
    pub fn sketch(&self) -> String {
        let mut s = String::new();
        for b in (0..self.n).step_by(4) {
            for a in (0..self.n).step_by(2) {
                let i = (b * self.n + a) as usize;
                 s.push(match self.tile.at(i) { ROAD => '.', WALK => ',', PLAZA_T => 'o', LOT => '#', WALL_T => 'W', GREEN => '"', _ => if self.wet.at(i) { '~' } else { ' ' } });
            }
            s.push('\n');
        }
        s
    }
    pub fn stamp_seed(&self, x: i32, z: i32) -> u64 {
        hash(self.seed, &[x as i64, z as i64])
    }
}

#[cfg(test)]
mod tests {
    use super::super::history::History;
    use super::*;
    #[test]
    fn towns_house_and_feed_their_people() {
        let m = Map::to_try(5);
        let h = History::write(&m);
        let mut kinds = std::collections::BTreeMap::new();
        for p in h.living() {
            kinds.entry((p.culture, p.kind as u8)).or_insert(p.clone());
        }
        let t0 = std::time::Instant::now();
        let mut n = 0;
        let mut worst = (0.0f32, String::new());
        for ((c, _), s) in &kinds {
            let t1 = std::time::Instant::now();
            let t = plan_town(&m, s, &[(1.0, 0.0), (0.0, -1.0)]);
            let ms = t1.elapsed().as_secs_f32() * 1e3;
            if ms > worst.0 {
                worst = (ms, s.name.clone());
            }
            n += 1;
            let beds: u32 = t.lots.iter().map(|l| l.beds_for_locals()).sum();
            let benches: usize = t.lots.iter().map(|l| l.spots.iter().filter(|s| matches!(s.what, SpotKind::Bench(_))).count()).sum();
            let types: std::collections::HashSet<u16> = t.lots.iter().map(|l| l.order.arch).collect();
            if matches!(s.kind, Kind::Capital) {
                eprintln!("{:16} {:?} {:4} people: {:3} lots, {:3} kinds, {beds} beds, {benches} benches, {:.0} ms", s.name, s.kind, s.people, t.lots.len(), types.len(), ms);
            }
            if std::env::var("SKETCH").is_ok_and(|v| v == format!("{c}{:?}", s.kind)) {
                eprintln!("{}", t.sketch());
            }
            if *c < 9 && matches!(s.kind, Kind::Hamlet | Kind::Village | Kind::Town | Kind::Capital) {
                assert!(beds as f32 >= s.people as f32 * 0.5, "{} ({:?}, {}): {} beds for {} people, {} lots\n{}", s.name, s.kind, PEOPLES[*c as usize], beds, s.people, t.lots.len(), t.sketch());
            }
            if s.kind == Kind::Capital {
                assert!(types.len() >= 55, "{} has only {} kinds of building", s.name, types.len());
            }
            // plots never overlap, except where several designs were drawn for one
            for (i, a) in t.lots.iter().enumerate() {
                for b in t.lots.iter().take(i).filter(|b| b.plot == 0 || b.plot != a.plot) {
                    let ((aw, ad), (bw, bd)) = (a.stand.span(), b.stand.span());
                    let hit = a.stand.x < b.stand.x + bw && b.stand.x < a.stand.x + aw && a.stand.z < b.stand.z + bd && b.stand.z < a.stand.z + ad;
                    assert!(!hit, "{}: {} on {}", s.name, a.arch().name, b.arch().name);
                }
            }
        }
        eprintln!("{n} towns in {:.0} ms, slowest {} at {:.0} ms", t0.elapsed().as_secs_f32() * 1e3, worst.1, worst.0);
        if let Some(s) = kinds.get(&(0, Kind::Village as u8)) {
            eprintln!("{}\n{}", s.name, plan_town(&m, s, &[(1.0, 0.1), (-0.2, -1.0)]).sketch());
        }
    }

    /// Every town of the sea people, in three worlds: nothing stands on anything else.
    #[test]
    fn harbours_have_room() {
        for seed in [3u64, 5, 21] {
            let m = Map::to_try(seed);
            let h = History::write(&m);
            for s in h.living().filter(|p| p.culture == SALT) {
                let t = plan_town(&m, s, &[(1.0, 0.0), (0.0, -1.0)]);
                for (i, a) in t.lots.iter().enumerate() {
                    for b in t.lots.iter().take(i).filter(|b| b.plot == 0 || b.plot != a.plot) {
                        let ((aw, ad), (bw, bd)) = (a.stand.span(), b.stand.span());
                        let hit = a.stand.x < b.stand.x + bw && b.stand.x < a.stand.x + aw && a.stand.z < b.stand.z + bd && b.stand.z < a.stand.z + ad;
                        assert!(!hit, "seed {seed}, {}: {} on {}", s.name, a.arch().name, b.arch().name);
                    }
                }
            }
        }
    }
}
