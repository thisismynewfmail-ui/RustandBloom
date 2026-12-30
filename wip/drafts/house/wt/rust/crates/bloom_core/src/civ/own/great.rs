//! The two great works: a hall like a pair of scales in each of the metropolises, forty metres by sixty-four and eighty high, with a wall of boxes on either side of it. What is said of the scrap works in general stands in
//! `mill.rs`; here is what is different when there are a hundred and thirty-three stations and five hundred ways in one house.
//!
//! * `numbers.rs`: where everything stands, in metres from the left wall, from the street and over it;
//! * `rails.rs`: the ways, as they are written down in `ways.txt`, led to the mouths of the machines; `course.rs`: all of it together, and whether anything runs into anything;
//! * here: what it is built of, and in which order; `hall.rs`: the hall with its two walls, and all that stands and hangs in it; `back.rs`: the second house behind the boxes, alleys, towers, wells; `under.rs`: what lies
//!   under the floor; `front.rs`: what one sees from the street, and the rooms people are let into; `rooms.rs`: what stands about in those; `roof.rs`: what is over it; `black.rs`: how all that is otherwise in Kurogane;
//!   `lamps.rs`: every light there is; `boards.rs`: where the numbers hang; `afar.rs`: what is seen of it from the hills; `walk.rs`: how one gets from one place in it to another; `kinds.rs`: its two lines in the table of all buildings, and who has one.
//!
//! One draws in metres: `a` from the wall on the left hand, `b` from the street, `y` over the pavement, always from the first to the last but one ([`Pen`]). Whatever is said of the left wall is drawn on the right as in a
//! mirror, and in the black house every storey stands so much further in ([`Great::inset`]): so there is one drawing, and not four.

use crate::civ::own::kit::Work;
use crate::civ::own::mill;
use crate::noise::fbm2;
use crate::rng::hash01;
use crate::world::block::*;
use glam::IVec3;
use numbers::{great, Great};

pub mod course;
mod kinds;
pub mod numbers;
pub mod rails;
pub mod walk;
pub use kinds::*;

mod afar;
mod back;
pub mod boards;
mod black;
mod front;
mod hall;
pub mod lamps;
mod roof;
mod rooms;
mod under;

/// What it is made of: the floor of a box, the gallery before it, the edge of that; a wall as high as a hose reaches, and what is over it; the masonry of the hall, its iron, its rails; the wall on which the great shadow falls;
/// the rock round all of it; and the bones that hold it.
pub struct Skin {
    pub slab: Id,
    pub deck: Id,
    pub edge: Id,
    pub low: Id,
    pub high: Id,
    pub hall: Id,
    pub iron: Id,
    pub rail: Id,
    pub lime: Id,
    pub rock: Id,
    pub bone: [Id; 2],
}
const SKINS: [Skin; 2] = [
    Skin { slab: SLABS_DEEP, deck: LUGS, edge: IRON_WEEP, low: TEETH, high: UMBER, hall: BURNT, iron: RUST_PLATE, rail: RAILING, lime: ADOBE_WHITE, rock: CONCRETE_DARK, bone: [BACKBONE, BACKBONE_OLD] },
    Skin { slab: SLABS_BLACK, deck: LUGS, edge: IRON_WEEP, low: JET, high: HIDE_BLACK, hall: BURNT, iron: IRON_WEEP, rail: RAILING_BLACK, lime: PLASTER_CREAM, rock: BASALT, bone: [BACKBONE_BLACK, BACKBONE_BLACK_WET] },
];
/// The storeys with boxes in them, from the street down.
pub const STOREYS: [i32; 8] = [0, -7, -14, -21, -28, -35, -42, -49];

/// What one draws with.
pub(super) struct Pen<'p, 'w> {
    pub k: &'p mut Work<'w>,
    pub g: &'static Great,
    pub q: &'static Skin,
    /// 2 or 3
    pub n: u8,
    pub seed: u32,
    /// one is building the left wall; otherwise the right one, and everything is as in a mirror
    left: bool,
}
type Span = [i32; 2];
impl Pen<'_, '_> {
    pub fn side(&mut self, left: bool) {
        self.left = left;
    }
    pub fn is_left(&self) -> bool {
        self.left
    }
    /// By so much a storey stands further in.
    pub fn inset(&self, floor: i32) -> i32 {
        self.g.inset(floor) as i32
    }
    fn x(&self, a: i32) -> i32 {
        if self.left { numbers::WIDE as i32 - 1 - a } else { a }
    }
    /// The side of a block that looks into the hall, and the one that looks out of it.
    pub fn inward(&self) -> u16 {
        if self.left { W as u16 } else { E as u16 }
    }
    pub fn outward(&self) -> u16 {
        if self.left { E as u16 } else { W as u16 }
    }
    pub fn put(&mut self, a: i32, y: i32, b: i32, s: State) {
        let x = self.x(a);
        self.k.put(x, y, b, s);
    }
    pub fn get(&self, a: i32, y: i32, b: i32) -> State {
        self.k.c.get(self.x(a), y, b)
    }
    /// The same in all of it.
    pub fn fill(&mut self, a: Span, y: Span, b: Span, s: State) {
        self.each(a, y, b, |_, _, _| s);
    }
    /// Whatever one likes in each of them.
    pub fn each(&mut self, a: Span, y: Span, b: Span, f: impl Fn(i32, i32, i32) -> State) {
        for v in y[0]..y[1] { for w in b[0]..b[1] { for u in a[0]..a[1] { self.put(u, v, w, f(u, v, w)); } } }
    }
    /// Is a place worn? In patches, and here and there a single block; the larger `much`, the fewer of them.
    pub fn worn(&self, a: i32, y: i32, b: i32, much: f32) -> bool {
        worn(self.seed, a, y, b, much)
    }
    /// A floor that has been walked on.
    pub fn floor(&mut self, a: Span, y: i32, b: Span, m: Id) {
        let (seed, pool) = (self.seed, greasy(m));
        self.each(a, [y, y + 1], b, |a, y, b| if worn(seed, a, y, b, 0.78) { pool } else { m });
    }
    /// A wall as it is lined: tiles as high as a hose reaches, plaster over them, soot under the ceiling.
    pub fn lined(&mut self, a: Span, f: i32, b: Span, shape: u16) {
        let (seed, low, high) = (self.seed, self.q.low, self.q.high);
        self.each(a, [f + 1, f + 7], b, |a, y, b| st(lining(seed, a, y, b, y - f, low, high), shape));
    }
}
fn worn(seed: u32, a: i32, y: i32, b: i32, much: f32) -> bool {
    // (one size of patch for floors and walls alike, so that a stain that begins on a wall goes on over the floor)
    let (u, v) = ((a + b) as f32 * 0.21, y as f32 * 0.27 + (a - b) as f32 * 0.09);
    0.5 + 0.5 * fbm2(seed, u, v, 2) + 0.25 * hash01(9, &[a as i64, y as i64, b as i64]) > much
}
/// The same, where something has been spilt on it.
fn greasy(m: Id) -> Id {
    match m { SLABS_DEEP => SLABS_DEEP_POOL, SLABS => SLABS_POOL, SLABS_BLACK => SLABS_BLACK_POOL, LUGS => LUGS_POOL, m => m }
}
/// What is on a wall so high over its floor.
fn lining(seed: u32, a: i32, y: i32, b: i32, h: i32, low: Id, high: Id) -> Id {
    let old = worn(seed, a, y, b, 0.86);
    match h {
        1 => match low { TEETH => TEETH_FOOT, BILE => BILE_FOOT, JET => JET_FOOT, DRAWERS => DRAWERS_FOOT, m => m },
        2 | 3 if old => match low { TEETH => TEETH_GONE, BILE => BILE_GONE, JET => JET_GONE, m => m },
        3 => match low { TEETH => TEETH_RUN, BILE => BILE_RUN, JET => JET_RUN, m => m },
        2 => low,
        6 => match high { UMBER => UMBER_TOP, HIDE_BLACK => HIDE_TOP, m => m },
        _ if old => match high { UMBER => UMBER_PEEL, m => m },
        _ => high,
    }
}

/// Draw house 2 or 3.
pub fn draw(k: &mut Work, n: u8) {
    let g = great(n);
    let seed = (crate::rng::hash(k.o.seed, &[0x3115]) & 0xFFFF) as u32;
    k.sheet(if g.kuro { 60 } else { 88 }, 61);
    let mut p = Pen { k, g, q: &SKINS[g.kuro as usize], n, seed, left: true };
    rooms::heads(&mut p);
    p.fill([0, 92], [-61, 1], [0, 92], p.q.rock);
    under::draw(&mut p);
    back::draw(&mut p);
    hall::draw(&mut p);
    if g.kuro { black::draw(&mut p); } else { roof::draw(&mut p); front::draw(&mut p); }
    back::stairs(&mut p);
    hall::stands(&mut p);
    under::dome(&mut p);
    pierce(&mut p);
    lamps::hang(&mut p);
    rooms::furnish(&mut p);
    // ---- where one goes in, and what there is to be seen of it from far off
    let door = if g.kuro { 30 } else { 21 };
    let x = numbers::WIDE as i32 - 1 - door;
    p.k.sign(x, if g.kuro { 5 } else { 6 }, 12, N);
    p.k.storeys = 3;
    p.k.entry(x, 0);
    afar::draw(&mut p);
}
/// Holes, for whatever goes through a wall or through a floor ([`mill::cut`]); and wherever that has taken away a floor on which people walk, a grating, so that nobody puts a foot into it.
fn pierce(p: &mut Pen) {
    let l = mill::layout(p.n);
    let rock = |c: IVec3| c.y < 0 && (c.x < 1 || c.z < 1 || c.x > 90 || c.z > 90);
    let cells = || STOREYS.into_iter().flat_map(|y| (1..91).flat_map(move |z| (1..91).map(move |x| (x, y, z))));
    let floors: Vec<(i32, i32, i32)> = cells().filter(|c| { let s = p.k.c.get(c.0, c.1, c.2); s != AIR && !passable(s) && p.k.c.get(c.0, c.1 + 1, c.2) == AIR }).collect();
    mill::cut::holes(p.k, l, p.q.edge, &|_| None, &rock, &|y| STOREYS.contains(&y));
    for (x, y, z) in floors { if p.k.c.get(x, y, z) == AIR { p.k.put(x, y, z, st(GRATE, shape::CEIL)); } }
}

#[cfg(test)]
mod tests;
