//! One of the great halls, to try things in before a wall of the real house is drawn: how much of it one can afford, what its light and its air are like, and above all what it is like when a wall moves.
//! `BloomWorld.open({"hall": "meridian", "wild": 1, "beasts": 1})` or `kurogane`; `godot/scripts/studio_hall.gd` looks at it, and `studio_live.gd` keeps it open.
//!
//! It is that very hall, to the metre: forty by sixty-four, eighty high, with a wall of boxes on either side, seven wide and eight high; at one end the fires, at the other the bare wall with the round window
//! ([`block`], which knows both houses, for the black one steps in as it goes up: [`inset`]). In the boxes stand the machines there are, and where there is none yet one of about that size. Two wheels go round under the
//! roof with seventy people on them, one ring runs behind the parapets and one over the floor. And one row falls: five in their boxes, on a slant, one storey down and one box nearer to the fire each time, and four who
//! wait over one another at the pier before the first of them. When that happens, and how, is written in `bloom_mill/src/fall.rs`.
//!
//! For whoever draws it, it is house 2 or house 3 (`great.rs`): everything one sees of it goes through `works.rs` and what belongs to that, as the real one will. There is no clockwork behind it. Where everybody is
//! follows from the time alone ([`Trial::look`]), so that any moment of it can be looked at as often as one likes.
//!
//! *a* is metres from the left wall as one comes in, *b* metres from the street, as on the drawings; the room of the house has x = 92 - a, z = b, and the pavement at nought.

use crate::great::{self, Great};
use crate::mill_air::{Cone, Ray, Shines, Vent, Works};
use crate::mill_lamps::{self, Lamp};
use crate::great_shade::Place;
use crate::great_window::Window;
use crate::works_trial::{now as as_they_are, trunk, whole, FOLK, HEADS};
use bloom_core::anim::servo::Make as Built;
use bloom_core::anim::Stance;
use bloom_core::body::build::PersonLook;
use bloom_core::body::wardrobe::{Garment, Pattern};
use bloom_core::civ::canvas::Stand;
use bloom_core::civ::own::mill::course::{self, Layout, Machine};
use bloom_core::civ::own::mill::numbers;
use bloom_core::life::mill::look::{Doing, Look, Piece, Plate, Seen, Station, Way};
use bloom_core::life::mill::Bulk;
use bloom_core::life::person::Id;
use bloom_core::life::stage::{Puppet, Stage};
use bloom_core::droid::form::Figure;
use bloom_core::droid::Class;
use bloom_core::mood::Mood;
use bloom_core::rng::hash01;
use bloom_core::world::block::*;
use bloom_core::world::chunk::{Column, CS};
use bloom_core::world::far::Mass;
use bloom_core::world::gen::Overlay;
use bloom_core::world::map::{Biome, Map, MAP};
use bloom_mill::dice::soft;
use bloom_mill::fall::{self, Leg, Stroke, Wall};
use bloom_mill::flow::{End, Kind, Runs, St, Tok, Tr};
use bloom_mill::hall::Hearth;
use bloom_mill::lights::Fixture;
use bloom_mill::plan;
use bloom_mill::pulse::{gear, LONG};
use bloom_mill::ride::{Lay, Net};
use bloom_mill::score::{Fx, Score, BEAT};
use bloom_mill::station::{self, takes, Job, Mind, Spec};
use bloom_mill::track::Track;
use bloom_mill::works::{Docket, What};
use glam::{Affine3A, IVec3, Vec2, Vec3};
use godot::prelude::*;
use parking_lot::Mutex;
use rustc_hash::FxHashMap;
use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;

/// How wide and deep the ground is.
const LOT: i32 = 92;
/// How deep it goes under the pavement, and how high the roof is over it, in either house.
const DEEP: i32 = -57;
const TOP: [i32; 2] = [32, 57];
/// The walls: where a box begins, where the gallery before it, and where that ends, metres from the side of the ground; where the first box begins and the last ends, metres from the street; and how wide one is.
const BOX: i32 = 15;
const GALLERY: i32 = 21;
const EDGE: i32 = 26;
const ROW: (i32, i32) = (26, 82);
const BAY: i32 = 8;
/// The floor of the hall, and the last wall behind the fires.
const FLOOR: i32 = -49;
const BACK: i32 = 90;
/// Whoever hangs before the edge hangs so far from the side; and so high over a floor runs the rail under the next one.
const LINE: f32 = 27.2;
const RAIL: f32 = 6.05;

/// How far a storey stands in from the lowest one, metres: in Meridian nowhere, in Kurogane every one stands two metres farther in than the one under it, up to the neck of the bottle.
pub fn inset(house: u8, floor: i32) -> i32 {
    if great::black(house) == 0 { return 0; }
    match floor { f if f < -35 => 0, f if f < -28 => 2, f if f < -21 => 4, f if f < -14 => 6, _ => 8 }
}

// ------------------------------------------------------------------------------------------ the building

/// What it is made of: floors, the edge of one, walls low and high, the great walls of the hall, iron, the rail.
struct Skin { slab: State, deck: State, edge: State, low: State, high: State, hall: State, iron: State, rail: State, lime: State, rock: State }
const SKIN: [Skin; 2] = [
    Skin { slab: SLABS_DEEP, deck: LUGS, edge: IRON_WEEP, low: TEETH, high: UMBER, hall: BURNT, iron: RUST_PLATE, rail: RAILING, lime: ADOBE_WHITE, rock: CONCRETE_DARK },
    Skin { slab: SLABS_BLACK, deck: LUGS, edge: IRON_WEEP, low: JET, high: HIDE_BLACK, hall: BURNT, iron: IRON_WEEP, rail: RAILING_BLACK, lime: PLASTER_CREAM, rock: BASALT },
];
/// Which sides of a block of the wall are worn, one block in so many: the same for ever.
fn worn(a: i32, y: i32, b: i32, much: f32) -> bool {
    soft((a + b) as f32 * 0.21, y as f32 * 0.27 + (a - b) as f32 * 0.09, 77) + 0.25 * hash01(9, &[a as i64, y as i64, b as i64]) > much
}
/// The block at a place of the house, `a`, `y` and `b` in whole metres; nothing: it is not the house's.
pub fn block(house: u8, a: i32, y: i32, b: i32) -> Option<State> {
    let k = great::black(house);
    let s = &SKIN[k as usize];
    let left = a < LOT / 2;
    let t = if left { a } else { LOT - 1 - a };
    let f = y.div_euclid(7) * 7;
    let (i, h) = (inset(house, f.max(FLOOR)), y - f);
    if y < DEEP || !(0..LOT).contains(&a) || !(0..LOT).contains(&b) { return None; }
    let within = |v: i32, lo: i32, hi: i32| v >= lo && v < hi;
    // ---- over the pavement there is only the hall, and what leans against it on either side
    if y > 0 {
        let (wall, top) = if k == 1 { (32, TOP[1] - 1) } else { (25, 22 + (t - 25).max(0) * 9 / 21) };
        if t < wall || !within(b, ROW.0 - 1, BACK + 1) {
            if y > 7 || !within(b, ROW.0 - 1, BACK + 1) || t < 14 + i { return None; }
        } else if y > top { return None; }
        else if y == top { return Some(if (b - 26) % 8 == 0 { RIVETED } else if worn(a, 0, b, 0.7) { RUST_HEAVY } else { s.iron }); }
        else if t == wall && y > 7 {
            // tall windows, half of whose panes are lit
            if k == 0 && within(y, 10, 19) && within((b - 26).rem_euclid(8), 2, 6) && within(b, 28, 82) { return Some(if hash01(5, &[a as i64, y as i64, b as i64]) < 0.35 { GLASS_AMBER } else { GLASS_FROST }); }
            return Some(if (b - 26).rem_euclid(8) == 0 { RIVETED } else { s.hall });
        } else if y > 7 && t < EDGE + i && within(b, ROW.0, BACK) { return Some(AIR); }
    }
    // ---- the two ends: the bare wall toward the street with the round window in it, and the one behind the fires
    if b == ROW.0 - 1 && t >= 15 {
        let (u, v) = (a as f32 + 0.5 - 46.0, y as f32 + 0.5 - 19.0);
        let r = u.hypot(v);
        if k == 0 && r < 8.2 && r >= 7.0 { return Some(IRON_WEEP); }
        if k == 0 && r < 7.0 { return Some(if a.rem_euclid(3) == 1 || y.rem_euclid(3) == 1 { STEEL_DARK } else { PLASTER_WHITE }); }
        if k == 1 && within(a, 44, 47) && within(y, 7, 52) { return Some(PLASTER_WHITE); }
        // (the door on to the balcony)
        if within(a, 45, 47) && within(y, 8, 10) { return Some(AIR); }
        if t < EDGE + i && y <= 0 { return Some(s.rock); }
        return Some(if y > 7 { if worn(a, y, b, 0.93) { UMBER_PEEL } else { PLASTER_CREAM } } else if worn(a, y, b, 0.90) { s.high } else { s.lime });
    }
    if b < ROW.0 - 1 { return Some(if within(a, 45, 47) && within(y, 8, 10) && b > 5 { AIR } else if y > 0 { return None } else { s.rock }); }
    if b >= BACK { return Some(if b > BACK { s.rock } else if h == 0 { RIVETED } else if worn(a, y, b, 0.72) { BURNT_RUN } else { BURNT }); }
    // ---- the pit under the middle, and the floor of the hall
    let pit = within(a, 42, 50) && within(b, 48, 60);
    if y < FLOOR {
        return Some(if pit && y > DEEP { AIR } else if pit { if (a * 7 + b * 3) % 5 < 2 { EMBER } else { MAGMA } } else { s.rock });
    }
    if y == FLOOR && t >= BOX - 2 {
        if pit { return Some(AIR); }
        let rim = within(a, 41, 51) && within(b, 47, 61);
        let press = t < 33 && b < 42;
        // (before the fires it is dry sand, black and dull; between the presses and round the pit wet iron)
        return Some(if rim || press && (t == 32 || b == 41) { HAZARD } else if b >= 66 { if worn(a, 3, b, 0.62) { SLAG } else { ASH } } else if a.rem_euclid(10) == 3 { GRATE } else if worn(a, 3, b, 0.55) { LUGS_POOL } else { TREAD_PLATE });
    }
    // ---- what stands in the middle of it
    if let Some(q) = middle(house, a, y, b) { return Some(q); }
    if t >= EDGE + i { return Some(AIR); }
    // ---- the two walls. (The lowest boxes toward the street are the room of a press, three storeys high)
    if b < 42 && y < -28 && t >= 12 { return Some(if t >= EDGE - 2 && h == 0 && y > FLOOR { s.deck } else { AIR }); }
    if b >= ROW.1 {
        // the way round behind them
        if b < 84 && t >= BOX && y > FLOOR { return Some(if h == 0 { s.slab } else { AIR }); }
        if y < -42 && t >= 22 { return Some(AIR); }
        return Some(s.hall);
    }
    if t < 14 + i { return Some(s.rock); }
    // (a lamp in the edge over every place where the row that falls hangs, and over every one where it comes home: they go from light to light, with seven metres of dark between)
    if h == 0 && y > FLOOR && left && t == EDGE + i - 1 && edges(y, b) { return Some(LAMP_WARM); }
    if h == 0 && y > FLOOR { return Some(if t >= EDGE + i - 1 { s.edge } else if t >= GALLERY + i { if worn(a, y, b, 0.8) { LUGS_POOL } else { s.deck } } else if worn(a, y, b, 0.75) { if k == 1 { SLABS_BLACK_POOL } else { SLABS_DEEP_POOL } } else { s.slab }); }
    if t == 14 + i { return Some(if h == 6 { UMBER_TOP } else if h <= 3 { if worn(a, y, b, 0.88) { if k == 1 { JET_GONE } else { TEETH_GONE } } else { s.low } } else { s.high }); }
    let pier = (b - ROW.0) % BAY == 0;
    if pier && t < GALLERY - 1 + i { return Some(if h == 6 { RIVETED } else if h <= 3 { s.low } else if worn(a, y, b, 0.8) { UMBER_RUN } else { s.high }); }
    if h == 1 && t == EDGE + i - 1 && y > FLOOR { return Some(st(s.rail, shape::PLATE + if left { W as u16 } else { E as u16 })); }
    // (light for whoever only sees it from the other side: a lamp over every box, in the blocks)
    if h == 5 && t == BOX + 3 + i && (b - ROW.0) % BAY == 4 { return Some(if left { LAMPLIGHT } else { LIMELIGHT }); }
    Some(AIR)
}
/// Does the row that falls in this hall hang, or come home, under the edge of the floor at this height, so far from the street?
fn edges(y: i32, b: i32) -> bool {
    let n = (-7 - y).div_euclid(7);
    (b == 41 || b == 42) && y >= -7 || (0..=4).contains(&n) && [48 + 8 * n, 40 + 8 * n].iter().any(|e| (b == e + 1 || b == e + 2) && (*e > 40 || n == 0)) && b < ROW.1 - 1
}
/// What stands in the middle of the hall: she who is fed, the cabin on its legs, the mast, the bridges, the stairs, the beams.
fn middle(house: u8, a: i32, y: i32, b: i32) -> Option<State> {
    let k = great::black(house);
    let s = &SKIN[k as usize];
    let within = |v: i32, lo: i32, hi: i32| v >= lo && v < hi;
    let left = a < LOT / 2;
    let t = if left { a } else { LOT - 1 - a };
    let i = inset(house, (y.div_euclid(7) * 7).max(FLOOR));
    // ---- the old lady: masonry from the floor up through the roof, with four eyes, a mouth, and fire in her joints
    let slim = if y < -28 { 0 } else if y < -7 { 1 } else { 2 };
    if within(a, 41 + slim, 51 - slim) && within(b, 80 + slim, BACK) {
        // (she herself is a machine as high as four storeys, `station/old.rs`: this is only her neck)
        if y < -20 { return None; }
        let (u, v) = ((a as f32 - 45.5).abs(), 84.5 - b as f32);
        if u + v.max(0.0) > 7.6 - slim as f32 * 0.6 { return None; }
        if y.rem_euclid(7) == 0 { return Some(RIVETED); }
        return Some(if hash01(3, &[a as i64, y as i64, b as i64]) < 0.012 { EMBER } else if worn(a, y, b, 0.60) { BURNT_RUN } else { BURNT });
    }
    // (her two sisters have a flue each, as thick as a man is tall, up the wall behind them)
    if (within(a, 35, 38) || within(a, 54, 57)) && within(b, 87, 90) && y > -40 { return Some(if y.rem_euclid(5) == 0 { RIVETED } else { RUST_HEAVY }); }
    // ---- the cabin on four legs, and the mast on its roof
    if within(a, 40, 52) && within(b, 48, 60) && within(y, -28, -20) {
        let shell = a == 40 || a == 51 || b == 48 || b == 59;
        if y == -28 || y == -21 { return Some(if shell { RIVETED } else { IRON_WEEP }); }
        if !shell { return Some(if y == -22 && a == 46 && b == 54 { LAMP_WARM } else { AIR }); }
        if within(y, -26, -23) && (within((a - 40).rem_euclid(4), 1, 3) || within((b - 48).rem_euclid(4), 1, 3)) { return Some(GLASS_AMBER); }
        return Some(IRON_WEEP);
    }
    if (a == 41 || a == 50) && (b == 49 || b == 58) && within(y, FLOOR, -28) { return Some(if y.rem_euclid(4) == 0 { RIVETED } else { s.iron }); }
    if within(a, 45, 47) && within(b, 53, 55) && within(y, -20, 15) { return Some(if y.rem_euclid(7) == 0 { RIVETED } else { s.iron }); }
    if within(a, 44, 48) && within(b, 52, 56) && within(y, 15, 20) { return Some(if within(y, 16, 19) && (a + b) % 2 == 0 { GLASS_AMBER } else { IRON_WEEP }); }
    // ---- bridges, from wall to wall; the walk of the Edge and the deck before it; the balcony, and the walks between the wheels
    let rail = |d: usize| Some(st(s.rail, shape::PLATE + d as u16));
    for (at, b0, b1) in [(-28, 61, 63), (-14, 45, 47), (-7, 70, 73)] {
        if within(b, b0, b1) && t >= EDGE + i {
            if y == at { return Some(if b == b0 || b == b1 - 1 { s.edge } else { GRATE }); }
            if y == at + 1 && b == b0 { return rail(N); }
            if y == at + 1 && b == b1 - 1 && at != -7 { return rail(S); }
        }
    }
    if within(a, 35, 57) && within(b, 73, 80) && y == -7 { return Some(if (a + b) % 4 == 0 { HAZARD } else { s.deck }); }
    if within(a, 41, 51) && within(b, 26, 29) {
        if y == 7 { return Some(GRATE); }
        if y == 8 { if a == 41 { return rail(E); } if a == 50 { return rail(W); } if b == 28 && !within(a, 45, 47) { return rail(S); } }
    }
    if within(a, 45, 47) && (y == 7 && within(b, 29, 53) || y == 16 && within(b, 39, 52)) { return Some(GRATE); }
    if within(a, 45, 47) && (y == 8 && within(b, 29, 53) || y == 17 && within(b, 39, 52)) { return rail(if a == 45 { E } else { W }); }
    // ---- a stair down either wall: a landing before a box on every storey, and seven steps
    if y <= 0 && y > FLOOR && t >= EDGE + i {
        let n = (-y).div_euclid(7);
        let top = -7 * n;
        let at = b - (29 + 8 * n);
        let i = inset(house, top);
        if y == top && within(at, 0, 2) && t < 30 + i { return Some(s.deck); }
        if y < top && within(t, 28 + i, 30 + i) && at == 1 + (top - y) { return Some(st(LUGS, shape::STAIR + N as u16)); }
    }
    // ---- beams: under the roof for the wheels, over the floor for the bells, and three to run on
    if k == 0 && y == 21 && [42, 50, 58, 66].contains(&b) && t >= 25 { return Some(st(STEEL_DARK, shape::BEAM_X)); }
    if y == -33 && (b == 70 || b == 75) || y == -36 && b == 67 { if t >= EDGE + i { return Some(if b == 67 { RUST_PLATE } else { RIVETED }); } }
    for (at, b0, _) in BELLS { if y == at + 2 && b == b0 && t >= EDGE + i { return Some(st(STEEL_DARK, shape::BEAM_X)); } }
    None
}
/// The bells that light the hall hang in pairs: so high, so far from the street, and how far either is from the left. (The beam they hang from goes from wall to wall, and passes between the places where the rows fall. Those over
/// the bridges hang at their ends: whoever stands on one to see the walls move does not stand in the light of a lamp, or there would be nothing beyond it.)
const BELLS: [(i32, i32, [f32; 2]); 8] = [(-34, 31, [36.0, 56.0]), (-34, 45, [36.0, 56.0]), (-34, 61, [36.0, 56.0]), (-34, 77, [36.0, 56.0]), (-21, 62, [30.5, 61.5]), (-7, 46, [30.5, 61.5]), (0, 71, [36.0, 56.0]), (26, 54, [36.0, 56.0])];
/// Where the great lamp hangs beside her neck, in either house: a, y, b.
pub const LANTERN: [Vec3; 2] = [Vec3::new(38.0, 18.5, 78.1), Vec3::new(54.0, 18.5, 78.1)];
/// A place on the drawing in the room of the house.
pub fn at(a: f32, b: f32, y: f32) -> Vec3 {
    Vec3::new(LOT as f32 - a, y, b)
}
fn solid(house: u8, p: Vec3) -> bool {
    let q = p.floor().as_ivec3();
    match block(house, LOT - 1 - q.x, q.y, q.z) { Some(s) if s == AIR || matches!(id(s), LAMPLIGHT | LIMELIGHT) => false, Some(s) => full_opaque(s) || { let mut v = vec![]; boxes(s, 0, &mut v); let f = p - p.floor(); v.iter().any(|b| f.x >= b[0] && f.y >= b[1] && f.z >= b[2] && f.x <= b[3] && f.y <= b[4] && f.z <= b[5]) }, None => p.y < 0.0 }
}

struct Ground { o: IVec3, house: u8 }
impl Overlay for Ground {
    fn grade(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        let out = (self.o.x as f32 - 14.0 - x).max(x - (self.o.x + LOT) as f32 - 14.0).max((self.o.z as f32 - 14.0 - z).max(z - (self.o.z + LOT) as f32 - 14.0));
        (out < 40.0).then(|| (self.o.y as f32 + 0.5, (1.0 - out / 40.0).clamp(0.0, 1.0)))
    }
    fn cleared(&self, x: i32, z: i32) -> bool {
        x > self.o.x - 14 && x < self.o.x + LOT + 14 && z > self.o.z - 14 && z < self.o.z + LOT + 14
    }
    fn stamp(&self, col: &mut Column, _: &dyn Fn(i32, i32) -> i32) {
        let (ox, oz) = (col.cx * CS, col.cz * CS);
        for z in self.o.z.max(oz)..(self.o.z + LOT).min(oz + CS) {
            for x in self.o.x.max(ox)..(self.o.x + LOT).min(ox + CS) {
                for y in DEEP..=TOP[great::black(self.house) as usize] {
                    if let Some(s) = block(self.house, LOT - 1 - (x - self.o.x), y, z - self.o.z) { col.set(x - ox, self.o.y + y, z - oz, s); }
                }
            }
        }
    }
    fn skyline(&self, _: f32, _: f32, _: f32, _: f32, _: u8, _: &mut Vec<Mass>) {}
    fn paint(&self, _: f32, _: f32) -> Option<State> { None }
}

// ------------------------------------------------------------------------------------------ what stands in it

/// What stands where: what the plan of the great houses calls it, which machine it is, on which floor, its middle (a, b), and which way it looks: into the hall from the left, from the right, toward the street, away from it.
#[rustfmt::skip]
const STANDS: &[(&str, &str, i32, f32, f32, char)] = &[
    ("porter", "porter", 0, 18.0, 30.0, 'E'), ("magpie", "magpie", 0, 18.0, 38.0, 'E'), ("rattle", "rattle", 0, 18.0, 46.0, 'E'), ("locks", "locks", 0, 18.0, 54.0, 'E'), ("broker", "broker", 0, 18.0, 62.0, 'E'), ("receive", "receive", 0, 18.0, 70.0, 'E'), ("hang.a", "hang", 0, 18.0, 78.0, 'E'),
    ("strip.a", "strip", -7, 18.0, 30.0, 'E'), ("strip.b", "strip", -7, 18.0, 38.0, 'E'), ("sorter.a", "sorter", -7, 18.0, 46.0, 'E'), ("sorter.b", "sorter", -7, 18.0, 54.0, 'E'), ("interview.a", "interview", -7, 18.0, 62.0, 'E'), ("interview.b", "interview", -7, 18.0, 70.0, 'E'), ("hang.c", "hang", -7, 18.0, 78.0, 'E'),
    ("undoer.a", "undoer", -14, 18.0, 30.0, 'E'), ("undoer.b", "undoer", -14, 18.0, 38.0, 'E'), ("undoer.c", "undoer", -14, 18.0, 46.0, 'E'), ("pull", "pull", -14, 18.0, 54.0, 'E'), ("exam.b", "exam", -14, 18.0, 62.0, 'E'),
    ("headline", "headline", -21, 18.0, 30.0, 'E'), ("header.a", "header", -21, 18.0, 38.0, 'E'), ("header.b", "header", -21, 18.0, 46.0, 'E'), ("header.c", "header", -21, 18.0, 54.0, 'E'), ("header.d", "header", -21, 18.0, 62.0, 'E'), ("copyist", "copyist", -21, 17.8, 74.0, 'E'),
    ("exam.a", "exam", -28, 18.0, 30.0, 'E'), ("wipe.a", "wipe", -28, 18.0, 38.0, 'E'), ("drain.a", "drain", -28, 18.0, 46.0, 'E'), ("drain.b", "drain", -28, 18.0, 54.0, 'E'), ("drain.c", "drain", -28, 18.0, 62.0, 'E'), ("drain.d", "drain", -28, 18.0, 70.0, 'E'), ("quiet", "quiet", -28, 18.0, 78.0, 'E'),
    ("wipe.b", "wipe", -35, 18.0, 46.0, 'E'), ("lamps.a", "lamps", -35, 18.0, 54.0, 'E'), ("lamps.b", "lamps", -35, 18.0, 62.0, 'E'), ("lamps.c", "lamps", -35, 18.0, 70.0, 'E'), ("unwind.d", "unwind", -35, 18.0, 78.0, 'E'),
    ("scullery.a", "scullery", -42, 18.0, 46.0, 'E'), ("scullery.b", "scullery", -42, 18.0, 54.0, 'E'), ("unwind.a", "unwind", -42, 18.0, 62.0, 'E'), ("unwind.b", "unwind", -42, 18.0, 70.0, 'E'), ("unwind.c", "unwind", -42, 18.0, 78.0, 'E'),
    ("cuber.a", "cuber", -49, 18.0, 46.0, 'E'), ("cuber.b", "cuber", -49, 18.0, 54.0, 'E'), ("mangle", "mangle", -49, 18.0, 62.0, 'E'), ("jaws", "jaws", -49, 18.0, 70.0, 'E'), ("shredder", "shredder", -49, 18.0, 78.0, 'E'),
    ("graver.b", "graver", 0, 74.0, 30.0, 'W'), ("graver.a", "graver", 0, 74.0, 38.0, 'W'), ("round", "round", 0, 74.0, 46.0, 'W'), ("proof.b", "proof", 0, 74.0, 54.0, 'W'), ("proof.a", "proof", 0, 74.0, 66.0, 'W'), ("crossing.d", "crossing", 0, 74.0, 78.0, 'W'),
    ("rasp.c", "rasp", -7, 74.0, 30.0, 'W'), ("saddler.a", "saddler", -7, 74.0, 38.0, 'W'), ("saddler.e", "saddler", -7, 74.0, 46.0, 'W'), ("rasp.e", "rasp", -7, 74.0, 54.0, 'W'), ("clasp.h", "clasp", -7, 74.0, 62.0, 'W'), ("rebuild.a", "rebuild", -7, 74.0, 78.0, 'W'),
    ("parlour", "parlour", -14, 74.0, 30.0, 'W'), ("saddler.b", "saddler", -14, 74.0, 38.0, 'W'), ("clasp.a", "clasp", -14, 74.0, 46.0, 'W'), ("rasp.d", "rasp", -14, 74.0, 54.0, 'W'), ("saddler.d", "saddler", -14, 74.0, 62.0, 'W'), ("rasp.b", "rasp", -14, 74.0, 70.0, 'W'), ("scullery.c", "scullery", -14, 74.0, 78.0, 'W'),
    ("saddler.c", "saddler", -21, 74.0, 30.0, 'W'), ("graft.a", "graft", -21, 74.0, 38.0, 'W'), ("crossing.a", "crossing", -21, 74.0, 46.0, 'W'), ("fitting", "fitting", -21, 74.0, 54.5, 'W'), ("crossing.b", "crossing", -21, 74.0, 62.3, 'W'), ("crossing.c", "crossing", -21, 74.0, 70.0, 'W'), ("clasp.g", "clasp", -21, 74.0, 78.0, 'W'),
    ("graft.b", "graft", -28, 74.0, 30.0, 'W'), ("harp", "harp", -28, 74.0, 38.0, 'W'), ("clasp.c", "clasp", -28, 74.0, 46.0, 'W'), ("last.b", "last", -28, 74.0, 54.0, 'W'), ("last.d", "last", -28, 74.0, 62.0, 'W'), ("rasp.a", "rasp", -28, 74.0, 70.0, 'W'), ("clasp.f", "clasp", -28, 74.0, 78.0, 'W'),
    ("clasp.d", "clasp", -35, 74.0, 46.0, 'W'), ("last.c", "last", -35, 74.0, 54.0, 'W'), ("husk.b", "husk", -35, 74.0, 62.0, 'W'), ("last.a", "last", -35, 74.0, 70.0, 'W'), ("clasp.e", "clasp", -35, 74.0, 78.0, 'W'),
    ("wipe.c", "wipe", -42, 74.0, 46.0, 'W'), ("husk.d", "husk", -42, 74.0, 54.0, 'W'), ("husk.c", "husk", -42, 74.0, 62.0, 'W'), ("clasp.b", "clasp", -42, 74.0, 70.0, 'W'), ("husk.a", "husk", -42, 74.0, 78.0, 'W'),
    ("stand.1", "stand", -49, 74.0, 46.0, 'W'), ("stand.2", "stand", -49, 74.0, 54.0, 'W'), ("stand.3", "stand", -49, 74.0, 62.0, 'W'), ("stand.4", "stand", -49, 74.0, 70.0, 'W'), ("stand.5", "stand", -49, 74.0, 78.0, 'W'),
    ("usher.a", "usher", -7, 38.9, 77.0, 'S'), ("usher.b", "usher", -7, 46.2, 77.0, 'S'), ("usher.c", "usher", -7, 53.4, 77.0, 'S'),
    ("press.w", "tower", -49, 19.5, 34.0, 'E'), ("press.e", "tower", -49, 72.5, 34.0, 'W'), ("furnace.a", "furnace", -49, 36.6, 83.6, 'S'), ("furnace.b", "furnace", -49, 55.4, 83.6, 'S'),
    ("cast.a", "cast", -49, 37.0, 70.5, 'S'), ("cast.b", "cast", -49, 55.0, 70.5, 'S'), ("forge.a", "forge", -49, 36.4, 52.6, 'E'), ("forge.b", "forge", -49, 55.6, 50.0, 'W'), ("book", "book", -49, 36.3, 41.0, 'W'),
    ("ladle.a", "ladle", -49, 46.0, 72.4, 'E'), ("old", "old", -49, 46.0, 84.7, 'S'), ("two", "two", -49, 30.0, 88.0, 'S'), ("regulator", "regulator", 14, 46.0, 27.9, 'S'), ("points", "points", 14, 46.0, 54.0, 'S'),
    ("lantern", "lantern", 17, 38.0, 78.1, 'S'),
];
/// As long as a machine has not been built there stands one of about its size in its box.
fn stands_in(make: &str) -> &'static str {
    match make {
        "clasp" => "wipe", "crossing" => "graft", "fitting" => "rebuild", "saddler" => "unwind", "rasp" => "lamps", "last" => "strip", "husk" => "pull", "harp" => "drain", "parlour" => "interview", "proof" => "quiet", "graver" => "exam",
        "round" => "headline", "usher" => "hang", _ => "",
    }
}
/// (`plinths`: only what there is)
fn layout(house: u8, plinths: bool) -> Layout {
    let machines = STANDS.iter().filter_map(|&(id, make, floor, a, b, way)| {
        let own = station::by_id(make).or_else(|| if plinths { None } else { station::by_id(stands_in(make)) })?;
        let i = inset(house, floor) as f32;
        let a = if a < 27.0 && way == 'E' { a + i } else if a > 65.0 && way == 'W' { a - i } else { a };
        // (two hang where they are wanted, and not on a floor)
        let (a, y) = match id { "regulator" => (a, 15.3), "lantern" => { let l = LANTERN[great::black(house) as usize]; (l.x, l.y) }, _ => (a, floor as f32 + 1.0) };
        let dir = match way { 'E' => W, 'W' => E, 'S' => N, _ => S };
        let p = at(a, b, y);
        // (which of the two towers it is, and which of the five rolls)
        let long = match id { "ladle.a" => 24.0, "press.e" | "stand.2" => 2.0, "stand.3" => 3.0, "stand.4" => 4.0, "stand.5" => 5.0, _ => 1.0 };
        let spec = Spec { variant: (a as u32 + b as u32) as u8 % 3, long, house: great::black(house) };
        let at = numbers::stands((p.x, p.z), p.y, dir);
        Some(Machine { id, make: own.id, floor: floor as i8, bay: 0, at, dir, spec, places: vec![], desk: at * Affine3A::from_translation(Vec3::new(2.4, 0.0, -3.0)) })
    }).collect();
    Layout { house, machines, ways: vec![], racks: vec![], pegs: vec![], cubes: vec![] }
}

// ------------------------------------------------------------------------------------------ the ways

/// Where everybody goes in there: the ways by their numbers, and what is known of them besides.
struct Rounds {
    net: Net,
    /// rings: their ways, how fast they go, how many places there are on them, and how many of those are taken
    rings: Vec<Ring>,
    /// the row that falls, box by box: the ways of each step (out, down, in), and where the next one begins
    steps: Vec<Step>,
}
struct Ring { ways: Vec<Tr>, long: f32, speed: f32, places: usize, taken: usize }
struct Step { ways: Vec<Tr>, leg: Leg, /** the box they come into, by its name */ to: Option<&'static str> }

/// Into the hall, and into the wall: as a frame looks that hangs before the left one.
const HALL: f32 = FRAC_PI_2;
const WALL: f32 = -FRAC_PI_2;

fn rounds(house: u8, plan: &Layout) -> Rounds {
    let k = great::black(house);
    let mut ways: Vec<Lay> = vec![];
    let mut nodes = 0;
    let mut node = || { nodes += 1; End::Node(nodes - 1) };
    let mut ring = |name: &str, p: Vec<Vec3>, floor: i8, speed: f32, places: usize, taken: usize| -> Ring {
        // (in three pieces, because nobody is at the end of a way and at its beginning at once)
        let n = p.len();
        let ends = [node(), node(), node()];
        let from = ways.len() as Tr;
        for q in 0..3 {
            let (a, b) = (n * q / 3, n * (q + 1) / 3);
            let pts: Vec<Vec3> = (a..=b).map(|i| p[i % n]).collect();
            ways.push(Lay::new(&format!("{name}.{}", q + 1), Kind::Rail, [ends[q], ends[(q + 1) % 3]], floor, 1.5, Track::new(&pts, 1.2, false)));
        }
        let own: Vec<Tr> = (from..from + 3).collect();
        Ring { long: own.iter().map(|w| ways[*w as usize].long()).sum(), ways: own, speed, places, taken }
    };
    // ---- the two wheels under the roof: round ones, or long ones where the hall is narrow. The great one goes toward the street on the left, the small one on the right
    let beats = 4.0 * LONG as f32 / 1000.0;
    let oval = |ra: f32, rb: f32, y: f32, back: bool| -> Vec<Vec3> {
        let n = 72;
        (0..n).map(|i| {
            let u = i as f32 / n as f32 * std::f32::consts::TAU * if back { -1.0 } else { 1.0 };
            let straight = (rb - ra).max(0.0);
            at(46.0 - ra * u.cos(), 54.0 - ra * u.sin() - straight * u.sin().signum() * if u.sin().abs() > 1e-4 { 1.0 } else { 0.0 }, y)
        }).collect()
    };
    let (g, s) = if k == 1 { ((9.2, 20.0), (6.2, 15.0)) } else { ((17.3, 17.3), (13.0, 13.0)) };
    let long = |r: (f32, f32)| std::f32::consts::TAU * r.0 + 4.0 * (r.1 - r.0);
    let mut rings = vec![
        ring("great", oval(g.0, g.1, 20.05, false), 14, long(g) / 48.0 / beats, 48, 40),
        ring("small", oval(s.0, s.1, 15.5, true), 7, long(s) / 36.0 / beats, 36, 30),
    ];
    // ---- the ring on -7: out before the parapet all along the left wall, back in along the machines. And the one over the floor, that crosses before the fires
    let i = inset(house, -7) as f32;
    let p = |v: &[[f32; 2]], y: f32, i: f32| v.iter().map(|q| at(q[0] + i, q[1], y)).collect::<Vec<_>>();
    rings.push(ring("ring7", p(&[[25.6, 83.2], [28.9, 83.2], [32.0, 78.6], [32.0, 66.0], [32.0, 52.0], [32.0, 34.4], [30.8, 28.7], [27.4, 28.8], [24.0, 33.6], [24.0, 47.0], [24.0, 60.0], [24.0, 74.4]], -0.95, i), -7, 0.5, 30, 20));
    let low = at(0.0, 0.0, -42.95).y;
    rings.push(ring("floor", [[37.6, 29.0], [31.8, 31.4], [31.8, 46.0], [31.8, 62.0], [33.8, 64.2], [46.0, 64.2], [58.2, 64.2], [60.2, 62.0], [60.2, 46.0], [60.2, 31.4], [56.0, 29.0], [46.0, 29.0]].iter().map(|q| at(q[0], q[1], low)).collect(), -49, 0.5, 20, 9));
    // ---- the row beside the stair: down the pier at b 42, a storey at a stroke, and then from box to box
    let mut steps = vec![];
    let mut last = node();
    let lay = |ways: &mut Vec<Lay>, name: String, kind: Kind, a: End, b: End, floor: i32, p: &[Vec3], look: (f32, f32)| { ways.push(Lay::new(&name, kind, [a, b], floor as i8, 2.4, Track::new(p, 0.0, false)).turned(look.0, look.1)); (ways.len() - 1) as Tr };
    for f in [14, 7, 0] {
        let q = at(LINE + inset(house, f - 7) as f32, 42.0, f as f32 + RAIL);
        let to = node();
        let w = lay(&mut ways, format!("drop.pier3.{f}"), Kind::Drop, last, to, f - 7, &[q, q - Vec3::Y * fall::STOREY], (WALL, WALL));
        last = to;
        steps.push(Step { leg: Leg { edge: 0.0, foot: fall::STOREY, long: fall::STOREY }, ways: vec![w], to: None });
    }
    let boxes = ["undoer.c", "header.c", "drain.c", "lamps.c", "unwind.c"];
    let of = |n: usize| plan.machines.iter().position(|m| m.id == boxes[n]).map(|i| End::At(i as St));
    let gate = |n: usize, side: f32| { let f = -14 - 7 * n as i32; at(20.9 + inset(house, f) as f32, 46.0 + 8.0 * n as f32 + side, f as f32 + RAIL) };
    for n in 0..=boxes.len() {
        // out of the box before (or off the pier), down before the edge, and in
        let f = -14 - 7 * n as i32;
        let i = inset(house, f + 7) as f32;
        let edge = at(LINE + i, 42.0 + 8.0 * n as f32, (f + 7) as f32 + RAIL);
        let mut own = vec![];
        let mut a = last;
        if n > 0 {
            let to = node();
            let from = of(n - 1).unwrap_or(a);
            // (after the last box they do not fall any more in this hall: they go out by the door behind the fires)
            let out = if n == boxes.len() { at(LINE, 82.6, edge.y) } else { edge };
            own.push(lay(&mut ways, format!("row3.{}.out", f + 7), Kind::Rail, from, to, f + 7, &[gate(n - 1, 2.6), out], (HALL, HALL)));
            a = to;
        }
        if n < boxes.len() {
            let foot = node();
            own.push(lay(&mut ways, format!("drop.row3.{f}"), Kind::Drop, a, foot, f, &[edge, edge - Vec3::Y * fall::STOREY], if n == 0 { (WALL, WALL) } else { (HALL, HALL) }));
            let to = of(n).unwrap_or(foot);
            own.push(lay(&mut ways, format!("row3.{f}.in"), Kind::Rail, foot, to, f, &[edge - Vec3::Y * fall::STOREY, gate(n, -2.6)], if n == 0 { (WALL, WALL) } else { (HALL, HALL + std::f32::consts::PI) }));
        }
        let l: Vec<f32> = own.iter().map(|w| ways[*w as usize].long()).collect();
        let out = if n > 0 { l[0] } else { 0.0 };
        let long: f32 = l.iter().sum();
        steps.push(Step { leg: Leg { edge: out, foot: if n < boxes.len() { out + fall::STOREY } else { out }, long }, ways: own, to: boxes.get(n).copied() });
    }
    Rounds { net: Net { ways }, rings, steps }
}

// ------------------------------------------------------------------------------------------ light and air

fn lamps(house: u8, plan: &Layout) -> Vec<Lamp> {
    let k = great::black(house);
    let rests = |is: Fixture| { let r = is.rig(k); r.solve(&r.still(), &[]).bones[bloom_mill::lights::HEAD] };
    let floor = |y: f32| (great::storey(y).clamp(FLOOR, 14) - FLOOR) / 7;
    let lamp = |is: Fixture, hook: Affine3A, of: Option<u8>| Lamp { is, hook, of, storey: floor(hook.translation.y - 1.0) as u8, seed: (hook.translation.x * 131.0 + hook.translation.y * 17.0 + hook.translation.z * 7.0) as u32, rest: rests(is) };
    // ---- over every machine the lamp that such a one has in the towns, and as it hangs there; for one that is new a plain one over whoever stands before it
    let (town, laid) = (mill_lamps::laid(k), course::layout(k));
    let mut v: Vec<Lamp> = plan.machines.iter().enumerate().filter(|(_, m)| !matches!(m.id, "lantern" | "regulator" | "points" | "old" | "ladle.a" | "two")).map(|(n, m)| {
        let known = town.iter().find_map(|l| { let q = &laid.machines[l.of? as usize]; (q.make == m.make).then(|| (l.is, q.at.inverse() * l.hook)) });
        let (is, hook) = known.unwrap_or((if k == 1 { Fixture::Carbide } else { Fixture::Shade }, Affine3A::from_translation(Vec3::new(0.0, 5.6, -2.4))));
        // (on the left they are amber, and on the right white: so one knows where one is. Only where somebody is taken apart it is as light as day, on either side)
        let is = match is { Fixture::Shade | Fixture::Carbide => if m.at.translation.x > LOT as f32 * 0.5 { Fixture::Shade } else { Fixture::Carbide }, _ => is };
        lamp(is, m.at * hook, Some(n as u8))
    }).collect();
    // ---- and the bells, two by two, over the hall
    for (y, b, a) in BELLS { for a in a { v.push(lamp(Fixture::Hood, Affine3A::from_translation(at(a, b as f32 + 0.5, y as f32 + 2.35)), None)); } }
    v
}
pub fn air(house: u8) -> Works {
    let k = great::black(house);
    let v = |a: f32, b: f32, y: f32| at(a, b, y);
    let fire = |at: Vec3, power: f32, reach: f32, seed: u32| Hearth { at, reach, power, seed, ..Default::default() };
    let up = |at: Vec3, what: Fx, much: f32| Vent { at, way: Vec3::Y, what, much };
    let out = |at: Vec3, what: Fx, much: f32| Vent { at, way: Vec3::new(0.0, 0.7, -0.7), what, much };
    let top = TOP[k as usize] as f32 - 1.0;
    let i = inset(house, 0) as f32;
    let mut w = Works {
        lo: v(66.0 + 12.0, 25.9, FLOOR as f32), hi: v(14.0, 90.1, 0.9), fume: 1.0, slab: Some((FLOOR as f32 + 0.5, [26.0 + i * 0.5, 26.0, 66.0 - i * 0.5, 90.0])), lid: top, hut: [26.0 + i - 1.0, 25.0, 66.0 - i + 1.0, 91.0], house: Some(house), mouth: Vec3::NEG_Z,
        bank: Some([-18.0, -10.0, 0.055]),
        // her mouth; the doors of the two beside her; the pit; the two ladles; the bar that goes through the rolls; and the great lamp
        fires: vec![
            fire(v(46.0, 78.9, -46.4), 1.35, 60.0, 1), fire(v(36.6, 78.6, -45.4), 0.95, 60.0, 2), fire(v(55.4, 78.6, -45.4), 0.95, 60.0, 3), fire(v(46.0, 54.0, -49.0), 0.95, 60.0, 4),
            fire(v(40.0, 70.6, -39.0), 0.75, 60.0, 5), fire(v(52.0, 75.2, -39.0), 0.60, 60.0, 6), fire(v(69.5, 62.0, -46.8), 0.40, 46.0, 7), fire(v(LANTERN[k as usize].x, LANTERN[k as usize].z - 1.2, LANTERN[k as usize].y), 0.55, 60.0, 8),
        ],
        ..Default::default()
    };
    for (n, a) in [(0, 46.0f32), (1, 36.6), (2, 55.4)] {
        let b = if n == 0 { 79.6 } else { 79.4 };
        w.vents.extend([out(v(a - 0.9, b, -47.2), Fx::Fire, 5.0), out(v(a + 0.8, b, -47.0), Fx::Fire, 5.0), up(v(a, b - 0.6, -44.0), Fx::Embers, 2.2), up(v(a, b - 0.4, -43.0), Fx::Smoke, 2.6)]);
    }
    for (a, b, much) in [(44.0, 50.0, 5.0), (48.2, 52.0, 6.0), (45.0, 55.5, 6.0), (47.6, 58.0, 5.0)] { w.vents.push(up(v(a, b, -54.6), Fx::Fire, much)); }
    for (a, b) in [(44.6, 51.0), (47.4, 56.6)] { w.vents.extend([up(v(a, b, -53.0), Fx::Embers, 2.6), up(v(a, b, -52.0), Fx::Smoke, 3.0)]); }
    // ---- the lamps of whoever has been emptied there: forty of them on hooks along the parapet of -35, that glow and light nothing
    let j = inset(house, -35) as f32;
    w.lamps = (0..40).map(|n| { let r = |q: i64| hash01(35, &[n, q]); Cone { power: 0.5 + 0.3 * r(1), ..Cone::small(v(26.3 + j, 50.4 + 0.6 * n as f32, -32.55 + 0.12 * r(2)), if r(3) < 0.2 { [0.45, 0.80, 1.0] } else { [1.0, 0.70, 0.34] }, 1.1) } }).collect();
    if k == 0 {
        // the windows of the hall, seven on either side; by night a lamp in the lane shines in at two of them
        let window = |left: bool, n: i32, from: Shines, down: f32, hue: [f32; 3], power: f32| {
            let into = if left { Vec3::NEG_X } else { Vec3::X };
            Ray { at: v(if left { 26.0 } else { 66.0 }, 30.0 + 8.0 * n as f32, 14.5), way: (into - Vec3::Y * down).normalize(), across: Vec3::Z * 2.0, up: Vec3::Y * 4.5, long: 46.0, panes: [4, 9], hue, power, from }
        };
        for n in 0..7 { for left in [true, false] { w.rays.push(window(left, n, Shines::Sun, 0.0, [1.0, 0.86, 0.64], 0.055)); } }
        for (left, n) in [(true, 2), (false, 5)] { w.rays.push(window(left, n, Shines::Lamp, 0.62, [1.0, 0.62, 0.28], 0.030)); }
    } else {
        // one slit as high as the house, and through it the light of the town, white and cold: a blade that goes down the whole hall, through both wheels
        w.rays.push(Ray { at: v(45.5, 26.0, 29.5), way: Vec3::new(0.0, -0.52, 0.85).normalize(), across: Vec3::X * 1.5, up: Vec3::Y * 22.0, long: 84.0, panes: [1, 11], hue: [0.62, 0.78, 1.0], power: 0.030, from: Shines::Always });
    }
    w
}

/// Where the great lamp hangs: beside her neck, and at what it looks (the balcony, the window, the gable); and in her mouth, before the bare wall.
pub fn shade(house: u8) -> [Place; 2] {
    let k = great::black(house) as usize;
    let l = LANTERN[k];
    let up = if k == 1 { [1.0, 0.86, 0.72] } else { [1.0, 0.74, 0.42] };
    [Place { from: at(l.x, l.z - 0.1, l.y), at: at(46.0, 26.0, 17.0), hue: up, power: 1.0 }, Place { from: at(46.0, 79.7, -47.0), at: at(46.0, 26.0, -38.0), hue: if k == 1 { [1.0, 0.42, 0.20] } else { [1.0, 0.60, 0.26] }, power: 1.25 }]
}

/// What there is to be seen of it from the street: the round window over the door, and in the black house a slit as high as the wall.
fn window(house: u8) -> Window {
    if great::black(house) == 0 { Window { at: at(46.0, 24.96, 19.0), half: Vec2::splat(7.0), round: true, bars: 3.0 } } else { Window { at: at(45.5, 24.96, 29.5), half: Vec2::new(1.5, 22.5), round: false, bars: 4.0 } }
}
/// At the door of the cabin, in glass: one of the two towers, and the old lady over her fires (`bloom_mill::station::control` has made the cases, and between them the two wheels).
pub fn cases() -> Vec<(&'static str, Affine3A, f32)> {
    use bloom_mill::station::control::CASES;
    let Some(q) = bloom_core::civ::own::great::numbers::place(2, "control") else { return vec![] };
    let room = bloom_core::civ::own::mill::numbers::stands((bloom_core::civ::own::great::numbers::WIDE - q.a, q.b), q.y, q.dir);
    CASES.map(|(id, p, k)| (id, room * Affine3A::from_translation(p.into()), k)).to_vec()
}

// ------------------------------------------------------------------------------------------ the hall as it runs

/// What a station does there over and over: out of what that is written, what it is called, how long it takes by its own score, and when.
#[derive(Clone, Copy)]
struct Does { job: Job, option: &'static str, long: f32, takes: u8, how: How }
#[derive(Clone, Copy, PartialEq)]
enum How {
    /// somebody comes into it with every stroke: it is one of the falling row
    Row,
    /// again as soon as it is through, after a moment
    Over,
    /// what is heavy goes by the beat of the house: once in so many, beginning with that one of them; `same`: whoever is in it stays in it
    Beats { every: u32, on: u32, same: bool },
}
struct Trial {
    house: u8,
    stand: Stand,
    room: Affine3A,
    plan: &'static Layout,
    ways: Rounds,
    stroke: Stroke,
    /// how many beats are between two strokes, and with which beat it has begun
    every: u32,
    from: f64,
    /// and with which one the current goes, if it does
    out: f64,
    secs: f64,
    seen: f32,
    /// what each station does over and over
    jobs: Vec<Option<Does>>,
    heads: Vec<u8>,
    names: Vec<Arc<str>>,
    sent: FxHashMap<Id, u64>,
    puppets: Vec<Puppet>,
    looks: Vec<(Id, u64, PersonLook)>,
}
static IT: Mutex<Option<Trial>> = Mutex::new(None);

/// Put it up, instead of the land that would be there: `hall` meridian or kurogane; `beat` with which beat of a stroke it begins; `every` how many beats there are between two; `plinths=1` nothing in place of machines
/// that have not been built; `falls`, `home`, `in`: other beats for the fall itself; `out` with which beat the current goes from all of the house, for forty-eight of them.
#[allow(clippy::type_complexity)]
pub fn raise(map: &Map, o: &VarDictionary) -> Option<(Arc<dyn Overlay>, Affine3A, Vec<(String, Vec3, Vec3)>)> {
    let words = |k: &str| o.get(k).map(|v| v.to_string()).unwrap_or_default();
    let num = |k: &str, d: f32| words(k).parse::<f32>().unwrap_or(d);
    let house = if words("hall").starts_with('k') { 3 } else { 2 };
    let i = (0..(MAP * MAP) as usize)
        .filter(|i| map.biome[*i] == Biome::Meadow as u8 && map.near[*i].is_empty() && map.lake[*i] == 0.0)
        .min_by_key(|i| (*i as i32 % MAP - MAP / 2).pow(2) + (*i as i32 / MAP - MAP / 2).pow(2))? as i32;
    let (x, z) = (i % MAP * 32, i / MAP * 32);
    let y = (map.ground(x as f32, z as f32).0 as i32 + 3).max(62);
    let stand = Stand { x, y, z, rot: 0, w: LOT, d: LOT };
    let room = course::in_the_world(&stand);
    let plan = layout(house, num("plinths", 0.0) > 0.5);
    let ways = rounds(house, &plan);
    let (lamps, air) = (lamps(house, &plan), air(house));
    let net = Net { ways: ways.net.ways.clone() };
    let stroke = Stroke { falls: num("falls", fall::FALLS), home: num("home", fall::HOME), within: num("in", fall::IN), ..Stroke::default() };
    let every = num("every", gear::STROKE as f32).max(32.0) as u32;
    great::tells(Great { house, every, stroke, wide: [LOT as f32; 2], drawn: vec![true; net.ways.len()], net, solid: Box::new(move |p| solid(house, p)), lamps, air, doors: vec![("furnace.a", 1), ("furnace.b", 2), ("ladle.a", 4)], cases: cases(), window: Some(window(house)), shade: shade(house), plan });
    let plan = &great::known(house)?.plan;
    let g = plan::graph(great::black(house), &|_| None);
    // (as many heads as run such a one in the towns; and of one that is new, as many as it has collars for)
    let collars = |m: &Machine| station::by_id(m.make).map_or(0, |k| k.bones(&m.spec).sockets.iter().filter(|s| s.name.starts_with("neck.")).count() as u8);
    let heads = plan.machines.iter().map(|m| g.posts.iter().find(|p| p.make == m.make).map_or_else(|| collars(m), |p| match p.runs { Runs::Heads(n) => n, _ => 0 })).collect();
    let mut t = Trial {
        house, room, plan, stroke, every, from: num("beat", 108.0) as f64, out: num("out", -1.0) as f64, secs: 0.0, seen: -1.0, jobs: vec![], heads, names: ways.net.ways.iter().map(|w| w.id.as_str().into()).collect(), ways,
        sent: Default::default(), puppets: vec![], looks: vec![], stand: stand.clone(),
    };
    t.jobs = plan.machines.iter().enumerate().map(|(n, m)| t.job(n, m)).collect();
    *IT.lock() = Some(t);
    let all = plan.machines.iter().map(|m| (format!("{}/{}", m.id, m.make), room.transform_point3(m.spot([0.0; 3])), room.transform_vector3(m.at.transform_vector3(Vec3::NEG_Z)))).collect();
    Some((Arc::new(Ground { o: IVec3::new(x, y, z), house }), room, all))
}
pub fn stand() -> Option<Stand> {
    IT.lock().as_ref().map(|t| t.stand.clone())
}
pub fn folk(v: &mut Vec<Puppet>, looks: &mut Vec<(Id, u64, PersonLook)>) {
    if let Some(t) = IT.lock().as_mut() {
        v.append(&mut t.puppets);
        looks.append(&mut t.looks);
    }
}
pub fn looks(st: &mut Stage) -> Vec<Arc<Look>> {
    let mut it = IT.lock();
    let Some(t) = it.as_mut() else { return vec![] };
    let gone = if t.seen < 0.0 { 0.0 } else { (st.time - t.seen).clamp(0.0, 60.0) };
    t.seen = st.time;
    t.secs += gone as f64;
    vec![Arc::new(t.look())]
}

/// One of them for whoever draws people, and what they look like if that has not been said yet (`sent`): by their docket.
fn somebody(id: Id, d: &Docket, at: Vec3, clock: f64, sent: &mut FxHashMap<Id, u64>, looks: &mut Vec<(Id, u64, PersonLook)>) -> Puppet {
    let (q, (_, b, seed)) = (as_they_are(d), whole(d.lot));
    let key = q.key();
    if sent.insert(id, key) != Some(key) {
        let mut l = PersonLook::reference(q.model().build.person(b.size));
        (l.outfit, l.seed) = (Default::default(), seed as u64);
        if q.class() == Class::Nandroid && q.torso.is_some() {
            for (n, c) in [("nanuniform", 0x4A66C4 ^ (seed & 0x3F3F3F)), ("lobecap", 0xF2F0EC)] { l.outfit.put(Garment::named(n, c, 0xE8E4DC, Pattern::Solid, 1)); }
        }
        l.droid = Some(Arc::new(Figure::of(&q, b, 0.9)));
        looks.push((id, key, l));
    }
    let r = |n: i64| hash01(id as u64, &[n, 9]);
    let mut mood = Mood::default();
    for (k, x) in [("fear", 0.45 + 0.5 * r(1)), ("pain", 0.35 * r(2)), ("anger", if r(3) > 0.7 { 0.6 } else { 0.0 }), ("grief", 0.4 * r(4))] { mood.add(k, x); }
    let t = clock as f32;
    Puppet {
        id, key, pos: at, gaze: at + Vec3::new((t * 0.4 + r(6) * 9.0).sin() * 3.0, 0.3, (t * 0.3 + r(7) * 9.0).cos() * 3.0), mood, stance: Stance::Stand, talk: (hash01(id as u64, &[(clock / 2.5) as i64, 21]) < 0.10) as u8 as f32, tall: q.tall(),
        make: Some(Built { held: true, ..Built::of(&q, &b) }), rate: 1.0, ..Default::default()
    }
}

/// Which of the boxes of the falling row that is, if it is one.
fn boxed(t: &Trial, id: &str) -> Option<usize> {
    t.ways.steps.iter().position(|s| s.to == Some(id))
}
/// What there is left of somebody who has come so far down the row: in the first box the limbs come off, in the second the head.
fn left(step: usize) -> (What, u8) {
    match step { 0..=3 => (What::Body, 0x3F), 4 => (What::Body, 0x03), _ => (What::Trunk, 0x02) }
}
impl Trial {
    /// What a station does there over and over: the first thing it can do with somebody whole, or with what there is left of them; and how long that takes, by its own score.
    fn job(&self, n: usize, m: &Machine) -> Option<Does> {
        let make = station::by_id(m.make)?;
        let row = boxed(self, m.id);
        // (the great ones; and the ladle, that goes up, across the whole hall and back, over and over: it is the sun of the place)
        let great = match m.id {
            "ladle.a" => Some(("over", How::Over)),
            "old" => Some(("tap", How::Beats { every: gear::TAP, on: 0, same: false })),
            "regulator" => Some(("beat", How::Beats { every: 64, on: 0, same: true })),
            "press.w" => Some(("brick", How::Beats { every: 64, on: 0, same: false })),
            "press.e" => Some(("bar", How::Beats { every: 64, on: 32, same: false })),
            "points" => Some(("call", How::Beats { every: 16, on: 8, same: false })),
            "two" => Some(("look", How::Beats { every: 32, on: 20, same: false })),
            "stand.1" | "stand.2" | "stand.3" | "stand.4" | "stand.5" => Some(("iron", How::Beats { every: 128, on: 24 * (m.spec.long as u32 - 1), same: false })),
            _ => None,
        };
        if let Some((option, how)) = great {
            let option = make.option(option)?;
            let q = &make.options[option as usize];
            let whole = q.takes & takes::BODY != 0;
            let beat = if let How::Beats { on, .. } = how { on } else { 0 };
            let job = Job { option, seed: 5 + n as u64 * 31, has: if whole { 0x3F } else { 0 }, tall: 1.65, grade: 4, awake: whole, cruel: 0.5, fight: 0.6, much: 1.0, at: Vec3::new(0.0, 0.0, -12.0), beat, ..Default::default() };
            let s = (make.score)(&make.bones(&m.spec), &m.spec, &job);
            return Some(Does { job, option: q.id, long: s.long, takes: q.takes, how });
        }
        // (whoever stands empty in the drawing is empty here: only so many hang in the boxes at a time)
        let busy = row.is_some() || matches!(m.id, "undoer.a" | "undoer.b" | "header.a" | "drain.a" | "drain.b" | "lamps.a" | "unwind.a" | "jaws" | "pull" | "header.d" | "strip.a" | "strip.b" | "sorter.a" | "interview.a" | "interview.b" | "cuber.a" | "mangle");
        if !busy { return None; }
        let has = match row { Some(s) => left(s).1, None if matches!(m.make, "drain" | "lamps" | "unwind" | "jaws") => 0x02, None if m.make == "header" => 0x03, _ => 0x3F };
        let kind = if has & 1 != 0 { takes::BODY } else { takes::TRUNK };
        let option = make.options.iter().position(|o| o.takes & kind != 0)?;
        let job = Job { option: option as u8, seed: 77 + n as u64 * 31, has, tall: 1.65, grade: 4, awake: has & 1 != 0, cruel: 0.5, fight: 0.6, much: 0.5, ..Default::default() };
        let rig = make.bones(&m.spec);
        let s: Score = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (make.score)(&rig, &m.spec, &job))).ok()?;
        Some(Does { job, option: make.options[option].id, long: s.long, takes: make.options[option].takes, how: if row.is_some() { How::Row } else { How::Over } })
    }
    fn piece(&self, tok: Tok, d: &Docket) -> Piece {
        let is = match d.what { What::Frame => Seen::Empty, What::Trunk => trunk(d).map_or(Seen::Empty, Seen::Part), _ => Seen::Soul(FOLK + d.lot) };
        Piece { tok, what: d.what, is, plate: Plate { lot: d.lot, ..Plate::default() }, to: None }
    }
    /// Everything there is to be seen of it at this moment.
    fn look(&mut self) -> Look {
        // (its clock is the house's own: whoever divides that by the length of a beat knows which one it is)
        let now = self.from * self.stroke.beat as f64 + self.secs;
        let beat = now / self.stroke.beat as f64;
        let every = self.every as f64;
        let (n, u) = ((beat / every).floor() as i64, (beat % every) as f32);
        let (net, home) = (&self.ways.net, self.stroke.within);
        let mut on: Vec<Vec<(f32, Piece)>> = vec![vec![]; net.ways.len()];
        let mut all: Vec<(Docket, Vec3)> = vec![];
        let body = |lot: u32, what: What, has: u8| { let q = whole(lot).0; Docket { what, lot, some: what == What::Body, on: what == What::Body, has, cm: (q.tall() * 100.0) as u16, ..Docket::default() } };
        // ---- the rings: somebody at so many of the places, and an empty frame at the others
        for (r, ring) in self.ways.rings.iter().enumerate() {
            for i in 0..ring.places {
                let mut s = (i as f32 * ring.long / ring.places as f32 + (ring.speed as f64 * self.secs % ring.long as f64) as f32) % ring.long;
                let w = ring.ways.iter().copied().find(|w| { let l = net.way(*w).long(); if s < l { true } else { s -= l; false } }).unwrap_or(ring.ways[0]);
                let taken = (i + 1) * ring.taken / ring.places > i * ring.taken / ring.places;
                let lot = 1000 * (r as u32 + 1) + i as u32;
                let d = if taken { body(lot, What::Body, 0x3F) } else { Docket { what: What::Frame, lot: 0, ..Docket::default() } };
                on[w as usize].push((s, self.piece(lot, &d)));
                if taken { all.push((d, net.way(w).at(s).0)); }
            }
        }
        // ---- the row: whoever was at one of its places before the stroke is at the next after it
        let mut inside: Vec<Option<(Docket, Tok)>> = vec![None; self.ways.steps.len()];
        for (k, step) in self.ways.steps.iter().enumerate() {
            let lot = 9000 + (n - k as i64).rem_euclid(4000) as u32;
            let (what, has) = left(k);
            let d = body(lot, what, has);
            let tok = 0x8000 + lot;
            if u >= home && step.to.is_some() {
                // (they are in their box, with as much on them as they have come in with)
                inside[k] = Some((d, tok));
                continue;
            }
            if u >= home && k + 1 == self.ways.steps.len() { continue; }
            let mut s = step.leg.along(&self.stroke, u);
            let mut w = step.ways[0];
            for q in &step.ways { w = *q; let l = net.way(*q).long(); if s < l || *q == step.ways[step.ways.len() - 1] { break; } s -= l; }
            on[w as usize].push((s.min(net.way(w).long()), self.piece(tok, &d)));
            if d.some { all.push((d, net.way(w).at(s).0)); }
        }
        // ---- the stations
        let mind = |k: u32| { let r = |n: i64| hash01(k as u64, &[n, 77]); Mind { there: true, on: true, glad: r(1) * 1.4 - 0.4, fear: r(2) * 0.5, cross: r(3) * 0.6, size: Vec3::new(0.36, 0.38, 0.36), class: 0, ..Default::default() } };
        let stations: Vec<Station> = self.plan.machines.iter().enumerate().map(|(i, m)| {
            let mut doing = None;
            if let Some(Does { job, option, long, takes, how }) = self.jobs[i] {
                let whole = |lot: u32| body(lot, if job.has & 1 != 0 { What::Body } else { What::Trunk }, job.has);
                let mut job = job;
                let (t, rate, turn, who, tok) = match how {
                    How::Row => {
                        let k = boxed(self, m.id).unwrap_or(0);
                        let Some((d, tok)) = &inside[k] else { return self.idle(i, m, mind) };
                        // (it has the time there is until the next stroke)
                        let have = (every as f32 - home) * self.stroke.beat;
                        (((u - home) * self.stroke.beat * (long / have).clamp(0.7, 1.4)).min(long - 0.05), 1.0, (n * 32 + k as i64) as u64, d.clone(), *tok)
                    }
                    How::Over => {
                        let round = long as f64 + 6.0;
                        let s = self.secs + i as f64 * 7.3;
                        let t = (s % round) as f32;
                        if t > long { return self.idle(i, m, mind); }
                        (t, 1.0, (s / round) as u64 * 256 + i as u64, whole(7000 + i as u32), 0x4000 + i as Tok)
                    }
                    How::Beats { every, on, same } => {
                        // (a beat of a score is as long as one of the house when nobody has touched the wheel: what falls on a beat there falls on one here)
                        let k = ((beat - on as f64) / every as f64).floor().max(0.0);
                        let into = beat - on as f64 - k * every as f64;
                        let t = (into * BEAT as f64) as f32;
                        if into < 0.0 || t > long { return self.idle(i, m, mind); }
                        job.beat = (k * every as f64) as u32 + on;
                        let who = 20_000 + i as u32 * 64 + if same { 0 } else { k as u32 % 64 };
                        (t, BEAT / self.stroke.beat, k as u64 * 256 + i as u64, whole(who), 0x1_0000 + who)
                    }
                };
                let nobody = takes & (takes::BODY | takes::TRUNK) == 0;
                let who = if nobody {
                    // (what runs, or has just stopped running; or there is nothing in it at all)
                    let load = Piece { tok, what: What::Load, is: Seen::Load { of: Bulk::Metal, kg: if m.make == "ladle" { 6000.0 } else { 90.0 }, hot: true }, plate: Plate::default(), to: None };
                    if takes & takes::LOAD != 0 { vec![Some(load)] } else { vec![] }
                } else {
                    if who.some { all.push((who.clone(), m.spot([0.0, 1.5, -0.8]))); }
                    (job.tall, job.seed) = (who.cm as f32 / 100.0, job.seed + turn);
                    vec![Some(self.piece(tok, &who))]
                };
                doing = Some(Doing { option, job, t, rate, long, done: 0, who, things: vec![], hands: 0, turn });
                if m.make == "ladle" || how == (How::Beats { every: 64, on: 0, same: true }) { return Station { doing, state: 0.9, ..self.idle(i, m, mind) }; }
            }
            Station { doing, ..self.idle(i, m, mind) }
        }).collect();
        for (i, m) in self.plan.machines.iter().enumerate() { for k in 0..self.heads[i] as u32 { let id = i as u32 * 8 + k; all.push((Docket { what: What::Head, lot: HEADS + id, some: true, on: true, ..Docket::default() }, m.spot([0.0, 1.5, -1.0]))); } }
        let dark = self.out >= 0.0 && beat >= self.out && beat < self.out + 48.0;
        let stations = stations.into_iter().map(|s| Station { dark: s.dark || dark, ..s }).collect();
        // ---- and everybody who is somebody in it, for whoever draws people
        for (d, at) in all {
            let id = if d.lot >= HEADS { d.lot } else { FOLK + d.lot };
            let at = self.room.transform_point3(at);
            self.puppets.push(somebody(id, &d, at, self.secs, &mut self.sent, &mut self.looks));
        }
        // (whatever goes with the wall is as fast as whoever hangs in it, at every moment)
        let falls = |w: Tr| self.ways.steps.iter().find(|s| s.ways.contains(&w)).map(|s| s.leg.speed(&self.stroke, u));
        let speed = |w: Tr| self.ways.rings.iter().find(|r| r.ways.contains(&w)).map(|r| r.speed).or_else(|| falls(w)).unwrap_or(0.0);
        let row = Wall { ways: self.ways.steps.iter().flat_map(|s| s.ways.iter().copied()).collect(), since: n as f64 * every, next: (n + 1) as f64 * every };
        let ways = on.into_iter().enumerate().map(|(i, mut q)| { q.sort_by(|a, b| b.0.total_cmp(&a.0)); Way { tr: i as Tr, id: self.names[i].clone(), long: net.ways[i].long(), speed: speed(i as Tr), on: q } }).collect();
        Look { lot: (0, 0), house: self.house, now, stations, ways, kept: vec![], with: vec![], yours: vec![], walls: vec![row], does: vec![], next: vec![], power: if dark { 0 } else { 0xFF }, still: vec![], tank: [120.0; 8], board: [900.0, 340.0], hooter: 900.0, ..Look::default() }
    }
    /// One that has nobody in it just now.
    fn idle(&self, i: usize, m: &Machine, mind: impl Fn(u32) -> Mind) -> Station {
        let heads = (0..self.heads[i] as u32).map(|k| (HEADS + i as u32 * 8 + k, mind(i as u32 * 8 + k))).collect();
        Station { st: i as St, id: m.id, make: m.make, doing: None, halt: false, stuck: false, dark: false, still: false, heads, state: 0.4, empty: 20.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever hangs in this hall, wherever the rails and the fall take them, has nothing of the house in their way: not under them, not beside them; and nobody hangs lower than a head over the floor of the hall.
    #[test]
    fn nobody_in_the_hall_hangs_in_a_wall() {
        for house in [2, 3] {
            let r = rounds(house, &layout(house, false));
            for w in &r.net.ways {
                let mut s = 0.0;
                while s <= w.long() {
                    let p = w.at(s).0;
                    for i in 0..10 { for (x, z) in [(0.0, 0.0), (0.4, 0.0), (-0.4, 0.0), (0.0, 0.4), (0.0, -0.4)] {
                        let q = p + Vec3::new(x, -0.12 - 0.33 * i as f32, z);
                        assert!(!solid(house, q), "house {house}, {}, {s:.1} m along it: there is something at a {:.1}, b {:.1}, {:.1}", w.id, LOT as f32 - q.x, q.z, q.y);
                    } }
                    assert!(p.y - 3.1 > FLOOR as f32 + 1.0 + 1.6, "{}", w.id);
                    s += 0.25;
                }
            }
        }
    }
    /// The ways are cut into stretches, each of them a model: every way is in one, and only what goes from wall to wall or all along the hall is longer than a wall is high.
    #[test]
    fn the_ways_are_cut_into_stretches() {
        let r = rounds(2, &layout(2, false));
        let v = bloom_mill::ways::stretches(&r.net);
        assert_eq!(v.iter().map(|g| g.1.len()).sum::<usize>(), r.net.ways.len());
        for (name, ways) in v.iter().filter(|g| !g.0.ends_with(".all")) {
            let (lo, hi) = ways.iter().flat_map(|t| r.net.way(*t).track.points().to_vec()).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
            assert!((hi - lo).max_element() < 56.0, "{name}: {}", hi - lo);
        }
    }
    /// The wheels go on by a hook every four beats: so a shadow goes over the window in every bar of two.
    #[test]
    fn a_hook_goes_by_every_four_beats() {
        for house in [2, 3] {
            for r in &rounds(house, &layout(house, false)).rings[..2] {
                let beats = r.long / r.places as f32 / r.speed / fall::Stroke::default().beat;
                assert!((beats - 4.0).abs() < 0.08, "{beats}");
            }
        }
    }
}
