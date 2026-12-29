//! The same in Kurogane, from outside: a plinth of black tiles over all of the lot, seven metres high and without a window; on that one black slab, fifty-six metres high, with a slit in it as wide as a door; and behind the slit it
//! burns. Nothing else shows what it is.

use super::{worn, Pen};
use crate::civ::mover::Motion;
use crate::civ::own::kit::v;
use crate::world::block::*;

/// The front of the plinth stands so far from the edge of the lot, and the slab so far; and so high is that.
const WALL: i32 = 13;
const SLAB: i32 = 23;
const TOP: i32 = 56;
/// The slit: from the plinth up, and between which two blocks.
const SLIT: [i32; 2] = [44, 48];

pub(super) fn draw(p: &mut Pen) {
    p.side(true);
    plinth(p);
    for left in [true, false] { p.side(left); lane(p); flank(p); }
    p.side(true);
    slab(p);
    beam(p);
}
fn plinth(p: &mut Pen) {
    let seed = p.seed;
    p.each([0, 92], [0, 1], [0, WALL], |a, _, b| if worn(seed, a, 0, b, 0.70) { SLAG } else { CINDER });
    let skin = move |along: i32, y: i32, a: i32, b: i32| if along % 8 == 0 || y == 7 { IRON_WEEP } else if y < 4 { if worn(seed, a, y, b, 0.88) { JET_RUN } else { JET } } else { HIDE_BLACK };
    p.each([0, 92], [1, 8], [WALL, WALL + 1], |a, y, b| skin(a - 6, y, a, b));
    p.each([0, 92], [1, 8], [91, 92], |a, y, b| skin(a - 6, y, a, b));
    for a in [0, 91] { p.each([a, a + 1], [1, 8], [WALL, 92], |a, y, b| skin(b - WALL, y, a, b)); }
    // its roof, on which nobody has any business: black gravel, and what comes down on it
    p.each([1, 91], [7, 8], [WALL + 1, 91], |a, _, b| if (b - 26) % 16 == 0 { RIVETED } else if worn(seed, a, 0, b, 0.60) { SLAG } else { CINDER });
    // ---- the hall people are let into: lacquer, and one row of lamps that leaves the faces dark
    p.fill([10, 82], [1, 7], [WALL + 1, 25], AIR);
    p.each([10, 82], [0, 1], [WALL + 1, 25], |a, _, b| if worn(seed, a, 0, b, 0.8) { SLABS_BLACK_POOL } else { SLABS_BLACK });
    p.each([10, 82], [1, 7], [24, 25], |a, y, b| if y == 4 { IRON_WEEP } else if y < 4 { if worn(seed, a, y, b, 0.86) { JET_GONE } else { JET } } else { HIDE_TOP });
    // (a wall between the stair and the shop, round which one gets behind the counter)
    p.each([19, 20], [1, 7], [16, 24], |a, y, b| if y == 4 { IRON_WEEP } else if y < 4 { if worn(seed, a, y, b, 0.86) { JET_GONE } else { JET } } else { HIDE_TOP });
    // ---- the slot at the height of one's eyes, twenty-five metres long, behind which they go by
    p.each([33, 59], [2, 5], [WALL, WALL + 1], |a, y, _| if y == 3 { GLASS_DARK } else if a % 8 == 1 { RIVETED } else { IRON_WEEP });
    for a0 in [29, 60] {
        p.fill([a0, a0 + 3], [1, 4], [WALL, WALL + 1], AIR);
        p.fill([a0 - 1, a0 + 4], [4, 5], [WALL, WALL + 1], RIVETED);
        for y in 1..4 { for a in [a0 - 1, a0 + 3] { p.put(a, y, WALL, IRON_HANDS); } }
    }
}
fn lane(p: &mut Pen) {
    p.fill([1, 9], [1, 7], [WALL, 90], AIR);
    p.each([1, 9], [0, 1], [0, 90], |a, _, b| if a == 2 || a == 7 { TRAM_RAIL_Z } else if b % 9 == 4 { WARNED } else { SLABS_BLACK });
    p.fill([9, 10], [1, 7], [WALL, 90], IRON_WEEP);
    for y in 1..8 { p.put(9, y, WALL, RIVETED); }
}
/// One side of the slab: outside black and smooth, with a seam at every storey; inside the ribs on which it stands.
fn flank(p: &mut Pen) {
    let (seed, bone) = (p.seed, p.q.bone);
    p.each([32, 33], [8, TOP], [SLAB, 92], |a, y, b| lacquer(seed, a, y, b, (b - 26).rem_euclid(16) == 0));
    p.each([33, 34], [8, TOP], [26, 90], |a, y, b| if (y - 8) % 7 == 6 { IRON_WEEP } else if worn(seed, a, y, b, 0.72) { BURNT_RUN } else { BURNT });
    p.fill([33, 34], [8, TOP], [SLAB, 26], IRON_WEEP);
    for k in 0..8 { let b = 26 + 8 * k; for y in 8..TOP { p.put(34, y, b, st(if y % 7 == 0 { IRON_WEEP } else { bone[(y % 3 == 1) as usize] }, shape::POST)); } }
    // (where the beam comes out of it; and a door under that, for whoever oils it)
    p.fill([32, 34], [16, 26], [24, 25], AIR);
    p.fill([32, 34], [8, 11], [24, 25], AIR);
}
/// What it is clad in: something black that gives back hardly any light, in sheets as high as a storey; one sees the seams only from close by.
fn lacquer(seed: u32, a: i32, y: i32, b: i32, seam: bool) -> Id {
    if seam || (y - 8) % 7 == 6 { HIDE_TOP } else if worn(seed, a, y, b, 0.90) { JET_RUN } else { HIDE_BLACK }
}
/// Between these heights the blade goes up and down behind the slit.
const BLADE: std::ops::Range<i32> = 14..28;
fn slab(p: &mut Pen) {
    let (seed, lime, high) = (p.seed, p.q.lime, p.q.high);
    // ---- the front, and the slit in it: open, with a bar across it at every storey
    let slit = |a: i32, y: i32| (SLIT[0]..SLIT[1]).contains(&a) && y < 52;
    p.each([32, 60], [8, TOP], [SLAB, SLAB + 1], |a, y, b| if slit(a, y) { if (y - 8) % 7 == 6 { st(IRON_WEEP, shape::BEAM_X) } else { AIR } } else { lacquer(seed, a, y, b, a == SLIT[0] - 1 || a == SLIT[1]) });
    p.fill([34, 58], [8, TOP - 1], [24, 25], AIR);
    // (behind it burns what one sees, from the plinth to the roof; only where the blade goes by it burns one wall further back)
    p.each([33, 59], [8, TOP], [25, 26], |a, y, b| if slit(a, y) { if BLADE.contains(&y) { if (a - SLIT[0]) % 3 == 0 { EMBER } else { MAGMA } } else { st(IRON_WEEP, shape::CUBE) } } else if worn(seed, a, y, b, 0.93) { high } else { lime });
    for y in 8..52 { if !BLADE.contains(&y) { for a in SLIT[0]..SLIT[1] { p.put(a, y, 24, if (a - SLIT[0]) % 3 == 0 { EMBER } else { FIRE }); } } }
    p.fill([45, 47], [8, 10], [25, 26], AIR);
    p.each([33, 59], [8, TOP], [90, 91], |a, y, b| if y % 7 == 0 { RIVETED } else if worn(seed, a, y, b, 0.72) { BURNT_RUN } else { BURNT });
    p.each([33, 59], [8, TOP], [91, 92], |a, y, b| lacquer(seed, a, y, b, (a - 46).rem_euclid(8) == 0));
    p.fill([34, 58], [7, TOP], [26, 90], AIR);
    // ---- the roof: flat, and sharp at the edge; and five low mouths out of which the smoke lies down over it
    p.each([32, 60], [TOP, TOP + 1], [SLAB, 92], |a, _, b| if a == 32 || a == 59 || b == SLAB || b == 91 { IRON_WEEP } else if (b - 26).rem_euclid(8) == 0 { RIVETED } else { HIDE_BLACK });
    for k in 0..5 {
        let b = 34 + 11 * k;
        p.fill([39, 53], [TOP + 1, TOP + 3], [b, b + 3], IRON_WEEP);
        p.fill([40, 52], [TOP + 1, TOP + 3], [b + 1, b + 2], EMBER);
        p.fill([40, 52], [TOP + 2, TOP + 3], [b + 1, b + 2], AIR);
        p.k.smoke(45, TOP + 4, b + 1);
    }
    // under it four beams for the wheels, a long way down
    for b in [42, 50, 58, 66] { p.fill([34, 58], [22, 23], [b, b + 1], st(STEEL_DARK, shape::BEAM_X)); for a in [38, 46, 54] { for y in 23..TOP { if (y + a) % 9 != 0 || y > 30 { p.put(a, y, b, st(STEEL_DARK, shape::POST)); } } } }
}
/// A blade behind the slit: once in nine seconds a black line goes by before the fire. Its ends come out of the slab's flanks, over the plinth.
fn beam(p: &mut Pen) {
    let half = 34i16;
    let mut b: Vec<([i16; 3], State)> = vec![];
    for i in -half..=half {
        let t = (i as f32 / half as f32).abs();
        let deep = (2.6 - 1.8 * t) as i16;
        for y in -deep..=deep { b.push(([i, y, 0], if i % 8 == 0 { RIVETED } else { IRON_WEEP })); }
    }
    let every = 16.0 * bloom_mill::pulse::LONG as f32 / 1000.0;
    p.k.mover(v(46.0, 21.0, 24.5), Motion::Swing { axis: 2, far: (3.5f32 / 34.0).asin(), every, late: 0.0 }, b);
    // ---- and what hangs from it goes down into the plinth, by a box of iron at either end
    super::front::rods(p, 21.0, 24.5, every, 14);
    for left in [true, false] {
        p.side(left);
        p.each([11, 14], [8, 12], [23, 26], |a, y, b| if a == 12 && b == 24 { AIR } else if y == 11 { RIVETED } else { IRON_WEEP });
    }
    p.side(true);
}
