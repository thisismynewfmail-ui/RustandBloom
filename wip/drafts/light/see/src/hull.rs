// (taken out of mill_hall.rs)
#![allow(dead_code, unused_imports)]
use glam::*;
use bloom_mill::dice::soft;
pub type State = u16;
pub const N: usize = 0; pub const E: usize = 1; pub const S: usize = 2; pub const W: usize = 3;
pub mod shape { pub const PLATE: u16 = 22; pub const STAIR: u16 = 3; pub const BEAM_X: u16 = 17; pub const BEAM_Z: u16 = 18; }
pub const fn st(id: u16, m: u16) -> u16 { id | m << 10 }
pub const AIR: u16 = 0;
fn hash01(s: u64, p: &[i64]) -> f32 { let mut h = s ^ 0x9E37; for q in p { h = bloom_mill::dice::mix(h ^ *q as u64); } (h >> 40) as f32 / 16777216.0 }
pub static COLOURS: &[[u8; 3]] = &[[0, 0, 0],
    [196, 184, 160], // ADOBE_WHITE
    [58, 54, 52], // ASH
    [38, 38, 42], // BASALT
    [92, 48, 34], // BURNT
    [70, 36, 28], // BURNT_RUN
    [52, 50, 50], // CONCRETE_DARK
    [255, 110, 30], // EMBER
    [255, 180, 80], // GLASS_AMBER
    [120, 130, 140], // GLASS_FROST
    [66, 62, 60], // GRATE
    [150, 120, 40], // HAZARD
    [34, 31, 33], // HIDE_BLACK
    [74, 58, 48], // IRON_WEEP
    [24, 25, 30], // JET
    [44, 42, 42], // JET_GONE
    [0, 0, 0], // LAMPLIGHT
    [255, 250, 240], // LAMP_TUBE
    [255, 200, 110], // LAMP_WARM
    [70, 62, 55], // LUGS
    [48, 44, 42], // LUGS_POOL
    [255, 150, 50], // MAGMA
    [186, 170, 136], // PLASTER_CREAM
    [214, 208, 196], // PLASTER_WHITE
    [90, 70, 50], // RAILING
    [40, 38, 40], // RAILING_BLACK
    [82, 70, 62], // RIVETED
    [104, 54, 30], // RUST_HEAVY
    [118, 66, 36], // RUST_PLATE
    [30, 30, 33], // SLABS_BLACK
    [24, 24, 27], // SLABS_BLACK_POOL
    [92, 84, 74], // SLABS_DEEP
    [66, 60, 54], // SLABS_DEEP_POOL
    [40, 34, 32], // SLAG
    [40, 40, 44], // STEEL_DARK
    [168, 150, 112], // TEETH
    [120, 100, 76], // TEETH_GONE
    [78, 72, 68], // TREAD_PLATE
    [86, 62, 44], // UMBER
    [120, 96, 72], // UMBER_PEEL
    [72, 50, 36], // UMBER_RUN
    [58, 42, 32], // UMBER_TOP
];
pub const ADOBE_WHITE: u16 = 1;
pub const ASH: u16 = 2;
pub const BASALT: u16 = 3;
pub const BURNT: u16 = 4;
pub const BURNT_RUN: u16 = 5;
pub const CONCRETE_DARK: u16 = 6;
pub const EMBER: u16 = 7;
pub const GLASS_AMBER: u16 = 8;
pub const GLASS_FROST: u16 = 9;
pub const GRATE: u16 = 10;
pub const HAZARD: u16 = 11;
pub const HIDE_BLACK: u16 = 12;
pub const IRON_WEEP: u16 = 13;
pub const JET: u16 = 14;
pub const JET_GONE: u16 = 15;
pub const LAMPLIGHT: u16 = 16;
pub const LAMP_TUBE: u16 = 17;
pub const LAMP_WARM: u16 = 18;
pub const LUGS: u16 = 19;
pub const LUGS_POOL: u16 = 20;
pub const MAGMA: u16 = 21;
pub const PLASTER_CREAM: u16 = 22;
pub const PLASTER_WHITE: u16 = 23;
pub const RAILING: u16 = 24;
pub const RAILING_BLACK: u16 = 25;
pub const RIVETED: u16 = 26;
pub const RUST_HEAVY: u16 = 27;
pub const RUST_PLATE: u16 = 28;
pub const SLABS_BLACK: u16 = 29;
pub const SLABS_BLACK_POOL: u16 = 30;
pub const SLABS_DEEP: u16 = 31;
pub const SLABS_DEEP_POOL: u16 = 32;
pub const SLAG: u16 = 33;
pub const STEEL_DARK: u16 = 34;
pub const TEETH: u16 = 35;
pub const TEETH_GONE: u16 = 36;
pub const TREAD_PLATE: u16 = 37;
pub const UMBER: u16 = 38;
pub const UMBER_PEEL: u16 = 39;
pub const UMBER_RUN: u16 = 40;
pub const UMBER_TOP: u16 = 41;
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
    if (house & 1) == 0 { return 0; }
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
    let k = (house & 1);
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
    if h == 5 && t == BOX + 3 + i && (b - ROW.0) % BAY == 4 { return Some(if left { LAMPLIGHT } else { st(LAMP_TUBE, shape::BEAM_Z) }); }
    Some(AIR)
}
/// Does the row that falls in this hall hang, or come home, under the edge of the floor at this height, so far from the street?
fn edges(y: i32, b: i32) -> bool {
    let n = (-7 - y).div_euclid(7);
    (b == 41 || b == 42) && y >= -7 || (0..=4).contains(&n) && [48 + 8 * n, 40 + 8 * n].iter().any(|e| (b == e + 1 || b == e + 2) && (*e > 40 || n == 0)) && b < ROW.1 - 1
}
/// What stands in the middle of the hall: she who is fed, the cabin on its legs, the mast, the bridges, the stairs, the beams.
fn middle(house: u8, a: i32, y: i32, b: i32) -> Option<State> {
    let k = (house & 1);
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
pub const BELLS: [(i32, i32, [f32; 2]); 8] = [(-34, 31, [36.0, 56.0]), (-34, 45, [36.0, 56.0]), (-34, 61, [36.0, 56.0]), (-34, 77, [36.0, 56.0]), (-21, 62, [30.5, 61.5]), (-7, 46, [30.5, 61.5]), (0, 71, [36.0, 56.0]), (26, 54, [36.0, 56.0])];
/// Where the great lamp hangs beside her neck, in either house: a, y, b.
pub const LANTERN: [Vec3; 2] = [Vec3::new(38.0, 18.5, 78.1), Vec3::new(54.0, 18.5, 78.1)];
/// A place on the drawing in the room of the house.
pub fn at(a: f32, b: f32, y: f32) -> Vec3 {
    Vec3::new(LOT as f32 - a, y, b)
}

pub const STANDS: &[(&str, &str, i32, f32, f32, char)] = &[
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
pub fn stands_in(make: &str) -> &'static str {
    match make {
        "clasp" => "wipe", "crossing" => "graft", "fitting" => "rebuild", "saddler" => "unwind", "rasp" => "lamps", "last" => "strip", "husk" => "pull", "harp" => "drain", "parlour" => "interview", "proof" => "quiet", "graver" => "exam",
        "round" => "headline", "usher" => "hang", _ => "",
    }
}
