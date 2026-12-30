//! What one sees of it from the street in Meridian, and the rooms people are let into: two storeys of black brick with two doors in them and a window forty-one metres long between those, in which heads go by; over that the round
//! window, and before it the beam.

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
    for left in [true, false] { p.side(left); lane(p); }
    p.side(true);
    beam(p);
}
/// Black pavement, with a slit in it behind a rail as high as a knee, out of which come light and steam and voices; and three lids.
fn square(p: &mut Pen) {
    let seed = p.seed;
    p.each([0, 92], [0, 1], [0, 26], |a, _, b| if b < WALL && b % 6 == 5 { CURB } else if worn(seed, a, 0, b, 0.72) { PAVER_DARK } else { PAVER });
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
    p.each([10, 82], [7, 8], [WALL, 25], |a, _, b| if (26..66).contains(&a) { SLABS_DEEP } else if a == 10 || a == 81 || b == WALL { IRON_WEEP } else { CONCRETE_PANEL });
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
    // windows of the offices, tall and narrow; one of them is lit all night
    for a in 28..64 { if (a - 28) % 4 < 2 { for y in 9..12 { p.put(a, y, WALL, if a / 4 == 12 { GLASS_AMBER } else { GLASS_DARK }); } } }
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
/// Sixty-eight metres of iron over both doors, that nod once in sixteen beats; and from its ends two rods go down into the ground.
fn beam(p: &mut Pen) {
    let (at, half) = (v(46.0, 20.6, 23.5), 34i16);
    let mut b: Vec<([i16; 3], State)> = vec![];
    for i in -half..=half {
        let t = (i as f32 / half as f32).abs();
        // (it is deepest where it is held)
        let deep = (3.4 - 2.2 * t) as i16;
        for y in -deep..=deep { if y.abs() == deep || i % 4 == 0 || (i + y).rem_euclid(5) == 0 { b.push(([i, y, 0], if y.abs() == deep { RIVETED } else { RUST_PLATE })); } }
    }
    let every = 16.0 * bloom_mill::pulse::LONG as f32 / 1000.0;
    p.k.mover(at, Motion::Swing { axis: 2, far: (3.5f32 / 34.0).asin(), every, late: 0.0 }, b);
    // what it lies on: two uprights, let into the front
    for a in [44, 47] { for y in 15..21 { for b in 22..24 { p.put(a, y, b, if y == 20 { RIVETED } else { IRON_WEEP }); } } }
}
