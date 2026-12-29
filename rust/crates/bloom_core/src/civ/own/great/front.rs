//! What one sees of it from the street in Meridian, and the rooms people are let into: two storeys of black brick between buttresses, with two doors in them and a window forty-one metres long between those, in which heads go by;
//! over that one word in letters of five metres with fire behind them, and over the word the round window; and over all of it, on the ridge, the beam of a pair of scales, whose rods go down into a tower at either end. The hand of
//! the scales hangs before the window: so that is their dial.

use super::{worn, Pen};
use crate::civ::canvas::KEEP;
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::world::block::*;

/// The wall towards the street stands so far from the edge of the lot; so high are the wings, and so high is the middle.
const WALL: i32 = 13;
const TOP: i32 = 14;

pub(super) fn draw(p: &mut Pen) {
    p.side(true);
    square(p);
    house(p);
    for left in [true, false] { p.side(left); lane(p); wing(p); }
    p.side(true);
    word(p);
    beam(p);
}
/// Black pavement, with a slit in it behind a rail as high as a knee, out of which come light and steam and voices; and three lids.
fn square(p: &mut Pen) {
    let seed = p.seed;
    p.each([0, 92], [0, 1], [0, 26], |a, _, b| {
        // (to either door a way has been worn, and there it is wet)
        let way = matches!(a, 19..=23 | 71..=75);
        if way { if worn(seed, a, 0, b, 0.55) { SLABS_DEEP_POOL } else { SLABS_DEEP_Z } } else if worn(seed, a, 0, b, 0.74) { SLABS_DEEP_POOL } else { SLABS_DEEP }
    });
    p.fill([34, 58], [0, 1], [9, 11], GRATE);
    for a in 34..58 { for (b, side) in [(9, N), (10, S)] { p.put(a, 1, b, st(p.q.rail, shape::PLATE + side as u16)); } }
    for a in [18, 45, 73] { p.fill([a, a + 2], [0, 1], [7, 8], WARNED); }
}
/// The house itself.
fn house(p: &mut Pen) {
    let seed = p.seed;
    p.each([10, 82], [1, TOP], [WALL, 25], |a, y, b| {
        let shell = a == 10 || a == 81 || b == WALL;
        if y > 7 && !(26..66).contains(&a) { return KEEP; }
        if y == 7 { return if shell { IRON_WEEP } else { SLABS_DEEP }; }
        if !shell { return AIR; }
        if y < 4 { if worn(seed, a, y, b, 0.85) { TEETH_RUN } else { TEETH } } else if y == 4 { IRON_WEEP } else if worn(seed, a, y, b, 0.66) { BURNT_RUN } else { BURNT }
    });
    for b in WALL..25 { for y in 8..TOP { for a in [26, 65] { p.put(a, y, b, if y == 8 || y == TOP - 1 { IRON_WEEP } else { BURNT }); } } }
    p.each([26, 66], [TOP, TOP + 1], [WALL, 25], |_, _, b| if b == WALL { RIVETED } else { IRON_WEEP });
    p.each([10, 82], [7, 8], [WALL, 25], |a, _, b| if (26..66).contains(&a) { SLABS_DEEP } else if a == 10 || a == 81 || b == WALL { IRON_WEEP } else { tar(seed, a, b) });
    // ---- the hall people are let into, and behind it the wall with the curtain in it
    p.each([11, 81], [0, 1], [WALL + 1, 25], |a, _, b| if (a + b) % 7 == 0 { SLABS_POOL } else { SLABS });
    p.each([11, 81], [1, 7], [24, 25], |a, y, b| if y < 4 { if worn(seed, a, y, b, 0.86) { TEETH_GONE } else { TEETH } } else { UMBER });
    // ---- the long window, and the two doors on either side of it
    p.each([26, 67], [1, 6], [WALL, WALL + 1], |a, y, _| if y == 1 || y == 5 { IRON_WEEP } else if (a - 26) % 8 == 0 { RIVETED } else { GLASS_SHOP });
    for a0 in [20, 72] {
        p.fill([a0, a0 + 3], [1, 4], [WALL, WALL + 1], AIR);
        p.fill([a0 - 1, a0 + 4], [4, 5], [WALL, WALL + 1], RIVETED);
        for y in 1..4 { for a in [a0 - 1, a0 + 3] { p.put(a, y, WALL, IRON_HANDS); } }
    }
    // (into the offices from the roof of either wing)
    for a in [26, 65] { p.fill([a, a + 1], [8, 11], [23, 25], AIR); }
}
/// What a roof is covered with where nobody is meant to look at it: tar and cinders, and here and there a pool with soot on it.
pub(super) fn tar(seed: u32, a: i32, b: i32) -> Id {
    if worn(seed, a, 1, b, 0.78) { SLABS_DEEP_POOL } else if worn(seed, a, 5, b, 0.62) { SLAG } else { CINDER }
}
/// Buttresses before the middle, one at every mullion of the long window, and a cornice that throws a shadow on what is under it.
fn frame(p: &mut Pen) {
    let bone = p.q.bone[1];
    for k in 0..6 {
        let a = 26 + 8 * k - (k == 5) as i32;
        p.fill([a, a + 1], [1, TOP], [WALL - 1, WALL], BURNT);
        for y in [1, 6, 7] { p.put(a, y, WALL - 1, RIVETED); }
        for y in 8..TOP - 1 { p.put(a, y, WALL - 1, st(bone, shape::POST)); }
        p.put(a, TOP - 1, WALL - 1, IRON_WEEP);
        p.put(a, TOP + 1, WALL, IRON_WEEP);
        p.put(a, TOP + 2, WALL, st(IRON_WEEP, shape::POST));
    }
    p.fill([25, 67], [TOP, TOP + 1], [WALL - 1, WALL], RIVETED);
    for a in (27..65).step_by(2) { if (a - 26) % 8 != 0 { p.put(a, TOP - 1, WALL - 1, st(IRON_WEEP, shape::SLAB_TOP)); } }
}
/// Over the window in which their heads go by, across the whole front, what has become of them: every letter a hole in the wall, with panes in it and fire behind those.
fn word(p: &mut Pen) {
    frame(p);
    p.k.word("RECLAIMED", 45, 8, WALL, N, PANES_LIT);
}
/// Either end of it: three windows as high as the wall that nobody has washed since it was built; and at the corner a tower of brick into which a rod goes down.
fn wing(p: &mut Pen) {
    let seed = p.seed;
    for a0 in [12, 16, 24] { p.fill([a0, a0 + if a0 == 24 { 1 } else { 2 }], [1, 6], [WALL, WALL + 1], PANES); }
    for a in [10, 14, 18] { p.fill([a, a + 1], [1, 9], [WALL - 1, WALL], BURNT); for y in [1, 6] { p.put(a, y, WALL - 1, RIVETED); } p.put(a, 9, WALL - 1, st(IRON_WEEP, shape::SLAB)); }
    // the wall goes on over the roof, and over the doors there is a hood with a lamp in it
    p.each([10, 26], [8, 10], [WALL, WALL + 1], |a, y, b| if y == 9 { RIVETED } else if worn(seed, a, y, b, 0.66) { BURNT_RUN } else { BURNT });
    p.fill([19, 24], [5, 6], [WALL - 1, WALL], st(IRON_WEEP, shape::SLAB_TOP));
    // ---- the tower, hollow, with hoops round it
    for y in 8..ROD { for b in 22..25 { for a in 11..14 {
        let edge = a == 11 || a == 13 || b == 22 || b == 24;
        p.put(a, y, b, if !edge { AIR } else if y % 5 == 0 || y == ROD - 1 { RIVETED } else if worn(seed, a, y, b, 0.6) { BURNT_RUN } else { BURNT });
    } } }
}
/// On either side a lane goes right through under the terrace: lorries come in on the left, and leave on the right.
fn lane(p: &mut Pen) {
    p.fill([1, 9], [1, 7], [0, 90], AIR);
    p.each([1, 9], [0, 1], [0, 90], |a, _, b| if a == 2 || a == 7 { TRAM_RAIL_Z } else if b % 9 == 4 { HAZARD } else { ASPHALT });
    p.fill([0, 1], [1, 7], [WALL, 91], BURNT);
    p.fill([9, 10], [1, 7], [WALL, 90], BURNT);
    p.fill([0, 10], [7, 8], [WALL, 26], IRON_WEEP);
    for y in 1..7 { p.put(0, y, WALL, RIVETED); p.put(9, y, WALL, RIVETED); }
}
/// So high lies the beam, and so high are the towers at its ends.
const HIGH: f32 = 33.0;
const ROD: i32 = 24;
/// Sixty-eight metres of iron on the ridge, that nod once in sixteen beats; from the middle of it a hand hangs down before the window, and from its ends two rods go down into the ground.
fn beam(p: &mut Pen) {
    let (at, half) = (v(46.0, HIGH, 23.5), 34i16);
    let mut b: Vec<([i16; 3], State)> = vec![];
    for i in -half..=half {
        let t = (i as f32 / half as f32).abs();
        // (it is deepest where it is held)
        let deep = (3.4 - 2.2 * t) as i16;
        for y in -deep..=deep { if y.abs() == deep || i % 4 == 0 || (i + y).rem_euclid(5) == 0 { b.push(([i, y, 0], if y.abs() == deep { RIVETED } else { RUST_PLATE })); } }
    }
    for y in 4..=11i16 { b.push(([0, -y, 0], st(if y == 11 { RIVETED } else { STEEL_DARK }, shape::POST))); }
    let every = 16.0 * bloom_mill::pulse::LONG as f32 / 1000.0;
    p.k.mover(at, Motion::Swing { axis: 2, far: (3.5f32 / 34.0).asin(), every, late: 0.0 }, b);
    rods(p, HIGH, 23.5, every, 16);
    // what it lies on: a block of iron on the top of the gable
    p.each([42, 50], [29, 33], [24, 26], |a, y, _| if y == 32 || a == 42 || a == 49 { RIVETED } else { IRON_WEEP });
}
/// The rods at the ends of a beam that lies so high and so far from the street: as they are carried along by it, up and down seven metres, always plumb.
pub(super) fn rods(p: &mut Pen, high: f32, b: f32, every: f32, long: i16) {
    // (one goes up while the other goes down; and a rod knows nothing of angles)
    for (x, late) in [(79.5f32, 0.25f32), (12.5, 0.75)] {
        let v0 = v(x, high - 3.5, b);
        let of = (0..long).map(|y| ([0, -y, 0], st(if y % 6 == 0 { RIVETED } else { STEEL_DARK }, shape::POST))).collect();
        p.k.mover(v0, Motion::Slide { axis: 1, far: 7.0, every, rest: 0.0, late }, of);
    }
}
