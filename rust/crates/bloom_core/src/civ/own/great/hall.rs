//! The hall: forty metres by sixty-four, from the floor of the fires to the ridge, and on either side of it a wall of boxes, seven wide and eight high, every one of them open to it over its whole width.

use super::{lining, worn, Pen, STOREYS};
use crate::rng::hash01;
use crate::world::block::*;

pub(super) fn draw(p: &mut Pen) {
    p.side(true);
    open(p);
    ground(p);
    for left in [true, false] {
        p.side(left);
        for f in STOREYS { storey(p, f); }
        long_stair(p);
    }
    p.side(true);
    ends(p);
}
/// And what stands and hangs in the middle of it, when all the rest is there.
pub(super) fn stands(p: &mut Pen) {
    p.side(true);
    middle(p);
}
/// All the air there is in it, storey by storey.
fn open(p: &mut Pen) {
    for f in STOREYS {
        let i = p.inset(f);
        p.fill([26 + i, 66 - i], [if f == -49 { -48 } else { f }, f + 7], [26, 90], AIR);
    }
}
/// The floor before the fires is dry sand, black and dull; between the presses and round the pit it is wet iron, so that the light has somewhere to begin.
fn ground(p: &mut Pen) {
    let seed = p.seed;
    p.fill([14, 78], [-48, -42], [26, 84], AIR);
    p.each([14, 78], [-49, -48], [26, 90], |a, y, b| {
        if (42..50).contains(&a) && (48..60).contains(&b) { return AIR; }
        let press = |a: i32| a < 33 && b < 42;
        if (41..51).contains(&a) && (47..61).contains(&b) || press(a) && (a == 32 || b == 41) || press(91 - a) && (a == 59 || b == 41) { return WARNED; }
        if b >= 66 { return if worn(seed, a, 3, b, 0.62) { SLAG } else { ASH }; }
        if a.rem_euclid(10) == 3 { return GRATE; }
        if worn(seed, a, 3, b, 0.55) { LUGS_POOL } else { TREAD_PLATE }
    });
}

// ---------------------------------------------------------------- the two walls

/// The road that a box belongs to, by its storey and its column; nought: to none.
fn road(p: &Pen, f: i32, k: usize) -> u8 {
    use bloom_mill::plan_great::RIGHT;
    if p.is_left() { return 0; }
    RIGHT.iter().find(|r| r.0 as i32 == f).and_then(|r| r.1.get(k)).and_then(|s| bloom_mill::plan_great_roads::stop_of(s)).map_or(0, |r| r.0)
}
/// Every workshop has in all its boxes a floor and a wall of its own, so that seven of them do not become one wall: straw for the Kennels, plates for the Plate Room, carpet and paper for the Parlour, cobbles for the Mews, sleepers
/// for the Proof House, black cloth for the Lamp Room, green for the Glovers. What is on the wall as high as a hose reaches, what is over it, and what one stands on.
fn workshop(p: &Pen, road: u8) -> [Id; 3] {
    match (road, p.g.kuro) {
        (1, false) => [GLAZED_WHITE, BURNT, HAY],
        (1, true) => [JET, IRON_NUMBER, CINDER],
        (2, false) => [IRON_PATCH, UMBER, TREAD_PLATE],
        (2, true) => [IRON_PATCH, HIDE_BLACK, TREAD_PLATE],
        (3, false) => [WAINSCOT, DAMASK_FADED, CARPET_BROWN],
        (3, true) => [PANEL_DARK, DAMASK_RED, CARPET_RED],
        (4, false) => [DARK_BRICK, UMBER, COBBLE],
        (4, true) => [BLACK_BRICK, HIDE_BLACK, DEEP_COBBLE],
        (5, false) => [BURNT, CONCRETE_DARK, MINE_TIMBER],
        (5, true) => [BASALT, HIDE_BLACK, MINE_TIMBER],
        (6, _) => [CLAD_BLACK, CLAD_BLACK, SLABS_BLACK],
        (7, false) => [PANEL_OAK, UMBER, CARPET_GREEN],
        (7, true) => [PANEL_DARK, HIDE_BLACK, CARPET_GREY],
        _ => [p.q.low, p.q.high, p.q.slab],
    }
}
/// One storey of a wall: seven boxes, the gallery before them, and what carries the next one.
fn storey(p: &mut Pen, f: i32) {
    let i = p.inset(f);
    let floor = f == -49;
    // (where the great presses stand there are three storeys in one)
    let press = matches!(f, -35 | -42 | -49);
    let from = if press { 42 } else { 26 };
    p.fill([15 + i, 26 + i], [f + 1, f + 7], [26, 82], AIR);
    if press { p.fill([12, 26 + i], [f + floor as i32, f + if f == -35 { 6 } else { 7 }], [26, 42], AIR); }
    // ---- the gallery, with an edge of iron, and a rail on it
    if !floor {
        let (deck, edge, rail) = (p.q.deck, p.q.edge, p.q.rail);
        p.floor([21 + i, 25 + i], f, [from, 82], deck);
        p.fill([25 + i, 26 + i], [f, f + 1], [from, 82], edge);
        if press { p.fill([24, 26], [f, f + 1], [26, 42], GRATE); }
        let side = p.inward();
        let stair = 30 - f / 7 * 8;
        for b in 26..82 { if b != stair { p.put(25 + i, f + 1, b, st(rail, shape::PLATE + side)); } }
        for b in falls(p, f) { p.fill([25 + i, 26 + i], [f, f + 1], [b - 1, b + 1], LAMP_WARM); }
    }
    // ---- the boxes, one by one
    for k in (if press { 2 } else { 0 })..7 {
        let b = 26 + 8 * k as i32;
        let [low, high, under] = workshop(p, road(p, f, k));
        let seed = p.seed;
        if !floor { p.floor([15 + i, 21 + i], f, [b, b + 8], under); }
        // its back, with a hatch in it
        let back = 14 + i;
        p.each([back, back + 1], [f + 1, f + 7], [b, b + 8], |a, y, b| lining(seed, a, y, b, y - f, low, high));
        p.fill([back, back + 1], [f + 1, f + 3], [b + 1, b + 2], AIR);
    }
    // ---- and the walls between them, a metre thick, with a bone in the end of each
    for j in (if press { 2 } else { 0 })..8 { if !is_missing(p, f, j) { pier(p, f, j); } }
}
/// Where somebody who goes down the left wall comes past the edge of a storey, so far from the street: there is a lamp in it, as wide as they are. So they go from light to light, with seven metres of dark between.
fn falls(p: &Pen, f: i32) -> Vec<i32> {
    if !p.is_left() { return vec![]; }
    let l = crate::civ::own::mill::layout(p.n);
    let g = bloom_mill::plan::graph(p.n, &|_| None);
    let mut v: Vec<i32> = g.ways.iter().zip(&l.ways).filter(|(w, _)| w.fall[1] > 0).filter_map(|(w, c)| {
        let a = c.track.at(w.fall[0] as f32 / 1e6).0;
        // (it hangs six metres over the floor from which it falls, and is let down as far as the next)
        let from = ((a.y - 6.0) / 7.0).round() as i32 * 7;
        (a.x > 46.0 && (f == from || f == from - 7)).then_some(a.z.round() as i32)
    }).collect();
    v.sort_unstable();
    v.dedup();
    v
}
/// Where something needs more than eight metres there is no wall between two boxes: the lane, the plain bodies, the stage of the copyist, the fitting room with the sights beside it.
fn is_missing(p: &Pen, f: i32, j: usize) -> bool {
    if p.is_left() { matches!((f, j), (-14, 6) | (-21, 6)) } else { matches!((f, j), (-21, 4) | (0, 5) | (-7, 6)) }
}
fn pier(p: &mut Pen, f: i32, j: usize) {
    let (i, b) = (p.inset(f), 26 + 8 * j as i32);
    let seed = p.seed;
    let k = if j < 7 { j } else { 6 };
    let look = [workshop(p, road(p, f, j.saturating_sub(1).min(6))), workshop(p, road(p, f, k))];
    for (c, half, [low, high, _]) in [(b - 1, S, look[0]), (b, N, look[1])] {
        if c < 26 { continue; }
        p.each([15 + i, 19 + i], [f + 1, f + 7], [c, c + 1], |a, y, b| st(lining(seed, a, y, b, y - f, low, high), shape::PANEL + half as u16));
        // (the end of it is iron, with a course of rivets under the slab)
        p.each([19 + i, 20 + i], [f + 1, f + 7], [c, c + 1], |_, y, _| st(if y == f + 6 || y == f + 1 { RIVETED } else { IRON_WEEP }, shape::PANEL + half as u16));
    }
    // what carries it: a backbone from the lowest floor to the street, let into the end of every wall
    let bone = p.q.bone[(hash01(seed as u64, &[f as i64, j as i64, p.is_left() as i64]) < 0.35) as usize];
    for y in f + 1..f + 7 { p.put(20 + i, y, if j == 0 { b } else { b - 1 }, st(if y == f + 6 { p.q.edge } else { bone }, shape::POST)); }
}

// ---------------------------------------------------------------- before them, and between them

/// One stair goes down the left wall and one up the right: at every storey a landing before a box, and fourteen steps to the next.
fn long_stair(p: &mut Pen) {
    let (deck, edge, rail) = (p.q.deck, p.q.edge, p.q.rail);
    for q in 0..7 {
        let f = -7 * q;
        let (i, up, b) = (p.inset(f), p.inset(f + 7), 30 + 8 * q);
        let far = 31 + if q > 0 { up.max(i) } else { i };
        p.fill([26 + i, far], [f, f + 1], [b, b + 1], deck);
        p.put(far - 1, f, b, edge);
        let down = if q < 6 { 1 } else { -1 };
        for z in 0..7 {
            let c = b + down * (1 + z);
            for a in [29 + i, 30 + i] {
                p.put(a, f - z, c, st(deck, shape::STAIR + if q < 6 { N } else { S } as u16));
                for y in 1..4 { p.put(a, f - z + y, c, AIR); }
            }
            let (l, r) = (p.outward(), p.inward());
            p.put(29 + i, f - z + 1, c, st(rail, shape::PLATE + l));
            p.put(30 + i, f - z + 1, c, st(rail, shape::PLATE + r));
        }
        let r = p.inward();
        p.put(far - 1, f + 1, b, st(rail, shape::PLATE + r));
        for a in 26 + i..29 + i { p.put(a, f + 1, b, st(rail, shape::PLATE + if q < 6 { S } else { N } as u16)); }
    }
}
/// The bare wall towards the street, on which the great shadow falls, and the one behind the fires.
fn ends(p: &mut Pen) {
    let (seed, lime, high, hall, rock) = (p.seed, p.q.lime, p.q.high, p.q.hall, p.q.rock);
    p.each([14, 78], [-48, 7], [25, 26], |a, y, b| if worn(seed, a, y, b, 0.90) { high } else { lime });
    p.each([14, 78], [-48, 7], [90, 91], |a, y, b| if y.rem_euclid(7) == 0 { RIVETED } else if worn(seed, a, y, b, 0.72) { BURNT_RUN } else { hall });
    let _ = rock;
}
/// What stands and hangs in the middle of it.
fn middle(p: &mut Pen) {
    let (deck, edge, rail, iron) = (p.q.deck, p.q.edge, p.q.rail, p.q.iron);
    // ---- the bridges from wall to wall, and the walk of the Knife Edge with its deck
    for (f, b0, b1) in [(-28, 61, 63), (-14, 45, 47), (-7, 71, 73)] {
        let i = p.inset(f);
        p.each([26 + i, 66 - i], [f, f + 1], [b0, b1], |_, _, b| if b == b0 { edge } else { GRATE });
        for a in 26 + i..66 - i {
            p.put(a, f + 1, b0, st(rail, shape::PLATE + N as u16));
            if f != -7 { p.put(a, f + 1, b1 - 1, st(rail, shape::PLATE + S as u16)); }
        }
    }
    let e = [p.g.edge[0].round() as i32 - 4, p.g.edge[2].round() as i32 + 4];
    p.each(e, [-7, -6], [73, 80], |a, _, b| if b == 79 || a == e[0] || a == e[1] - 1 { WARNED } else { deck });
    // ---- the balcony behind the door, the walk to the mast, and the one between the wheels
    p.each([41, 51], [7, 8], [26, 29], |a, _, b| if a == 41 || a == 50 || b == 28 { edge } else { GRATE });
    p.each([45, 47], [7, 8], [29, 53], |_, _, b| if b % 6 == 5 { edge } else { GRATE });
    for a in 41..51 { if !(45..47).contains(&a) { p.put(a, 8, 28, st(rail, shape::PLATE + S as u16)); } }
    for b in 26..29 { let (l, r) = (p.outward(), p.inward()); if b < 28 { p.put(41, 8, b, st(rail, shape::PLATE + l)); p.put(50, 8, b, st(rail, shape::PLATE + r)); } }
    p.put(41, 8, 28, st(rail, corner(E, S)));
    p.put(50, 8, 28, st(rail, corner(S, W)));
    let near = if p.g.kuro { 39 } else { 38 };
    p.each([45, 47], [16, 17], [near, 50], |_, _, b| if b % 6 == 5 { edge } else { GRATE });
    // (two steps down from it to where the Pointsman stands)
    for a in [45, 46] { p.put(a, 16, 50, st(deck, shape::STAIR + N as u16)); p.put(a, 15, 51, st(deck, shape::STAIR + N as u16)); }
    for (y, from, to) in [(8, 29, 52), (17, near, 50)] { for b in from..to { p.put(45, y, b, st(rail, shape::PLATE + E as u16)); p.put(46, y, b, st(rail, shape::PLATE + W as u16)); } }
    cabin(p);
    mast(p);
    doors(p);
    beams(p);
    lady(p);
}
/// Two sheets that meet in a corner of a block.
fn corner(a: usize, b: usize) -> u16 {
    shape::PLATE_L + match (a, b) { (N, E) => 0, (E, S) => 1, (S, W) => 2, _ => 3 }
}
/// The cabin over the middle of the floor, on four legs like those of something that is getting up: from its windows one sees both walls, and from everywhere one sees its windows.
fn cabin(p: &mut Pen) {
    let iron = p.q.iron;
    for a in [41, 50] { for b in [49, 58] {
        for y in -48..-28 { p.put(a, y, b, if y == -48 || y.rem_euclid(5) == 0 { RIVETED } else { iron }); }
        // (they have a foot each, and a brace to where the floor of it is stiffest)
        for (x, z) in [(a - 1, b), (a + 1, b), (a, b - 1), (a, b + 1)] { p.put(x, -48, z, st(RIVETED, shape::SLAB)); }
        let (u, v) = (if a == 41 { 1 } else { -1 }, if b == 49 { 1 } else { -1 });
        let (e, s) = (if u > 0 { E } else { W }, if v > 0 { N } else { S });
        p.put(a + u, -29, b, st(iron, shape::STAIR_TOP + e as u16));
        p.put(a, -29, b + v, st(iron, shape::STAIR_TOP + s as u16));
    } }
    p.each([40, 52], [-28, -27], [48, 60], |a, _, b| if a == 40 || a == 51 || b == 48 || b == 59 { RIVETED } else if (a + b) % 3 == 0 { IRON_PATCH } else { IRON_WEEP });
    p.each([40, 52], [-21, -20], [48, 60], |a, _, b| if a == 40 || a == 51 || b == 48 || b == 59 { RIVETED } else { IRON_WEEP });
    p.fill([41, 51], [-27, -21], [49, 59], AIR);
    // walls half as thick as others, and in each two windows, as wide as somebody is tall
    for y in -27..-21 {
        let glass = (-26..-23).contains(&y);
        for k in 0..12 {
            let open = glass && matches!(k, 1..=4 | 7..=10);
            let end = k == 0 || k == 11;
            for (a, b, side) in [(40 + k, 48, N), (40 + k, 59, S), (40, 48 + k, E), (51, 48 + k, W)] {
                if end { p.put(a, y, b, st(if y == -27 || y == -22 { RIVETED } else { IRON_WEEP }, shape::WALL)); continue; }
                p.put(a, y, b, if open { st(GLASS_AMBER, shape::PLATE + side as u16) } else { st(if y == -22 { IRON_NUMBER } else { IRON_WEEP }, shape::PANEL + side as u16) });
            }
        }
    }
}
/// How one gets into it: over a plank from the bridge behind it; down the mast, by a hatch in its roof; or up a ladder beside one of its legs, by a trap in the floor.
fn doors(p: &mut Pen) {
    let deck = p.q.deck;
    for a in [45, 46] { p.put(a, -28, 60, deck); p.fill([a, a + 1], [-27, -24], [59, 60], AIR); }
    p.put(45, -27, 59, st(DOOR_STEEL, N as u16));
    p.put(45, -26, 59, st(DOOR_STEEL, N as u16 | 8));
    p.put(46, -27, 59, IRON_WEEP);
    p.put(46, -26, 59, IRON_WEEP);
    for a in [45, 46] { p.put(a, -25, 59, IRON_WEEP); }
    for y in -48..-27 { p.put(49, y, 58, st(LADDER, W as u16)); }
    for y in -26..-20 { p.put(45, y, 53, st(LADDER, W as u16)); }
}
/// From its roof to where the Pointsman stands: a mast of bars, with a ladder in it.
fn mast(p: &mut Pen) {
    for y in -20..14i32 {
        let ring = y.rem_euclid(7) == 0;
        for (a, b, c) in [(46, 53, corner(W, N)), (46, 54, corner(S, W)), (45, 54, corner(E, S))] { p.put(a, y, b, if ring { st(RIVETED, shape::CUBE) } else { st(BARS, c) }); }
        p.put(45, y, 53, st(LADDER, W as u16));
    }
    let (edge, rail) = (p.q.edge, p.q.rail);
    p.each([43, 50], [14, 15], [51, 57], |a, _, b| if a == 45 && b == 53 { st(LADDER, W as u16) } else if a == 43 || a == 49 || b == 51 || b == 56 { edge } else { GRATE });
    for a in 43..50 { if !(45..47).contains(&a) { p.put(a, 15, 51, st(rail, shape::PLATE + N as u16)); } p.put(a, 15, 56, st(rail, shape::PLATE + S as u16)); }
    for b in 52..56 { p.put(43, 15, b, st(rail, shape::PLATE + E as u16)); p.put(49, 15, b, st(rail, shape::PLATE + W as u16)); }
}
/// Beams from wall to wall: three on which something runs, eight on which a lamp hangs, and under the roof four for the wheels.
fn beams(p: &mut Pen) {
    for (y, b) in [(-33, 70), (-33, 75), (-36, 67)] { p.fill([31, 61], [y, y + 1], [b, b + 1], RIVETED); }
    // (they hang from the Knife Edge, by rods as thick as an arm)
    for a in [38, 46, 54] { for y in -32..-7 { p.put(a, y, 75, st(STEEL_DARK, shape::POST)); } }
    for (y, b, _) in LAMPS { let i = p.inset(y.div_euclid(7) * 7); p.fill([26 + i, 66 - i], [y + 2, y + 3], [b, b + 1], st(STEEL_DARK, shape::BEAM_X)); }
}
/// So high, so far from the street, and so far from the left hang the great lamps, two and two. The beams from which they hang go from wall to wall between the places at which the rows fall; and those over the bridges hang at their ends, for
/// whoever stands on one to see the walls move does not stand in the light of a lamp, or there would be nothing beyond it.
pub(super) const LAMPS: [(i32, i32, [f32; 2]); 8] =
    [(-34, 31, [36.0, 56.0]), (-34, 45, [36.0, 56.0]), (-34, 61, [36.0, 56.0]), (-34, 77, [36.0, 56.0]), (-21, 62, [30.5, 61.5]), (-7, 46, [30.5, 61.5]), (0, 71, [36.0, 56.0]), (26, 54, [36.0, 56.0])];
/// She who is fed: under this she is a machine of her own (`station/old.rs`), and from here on masonry, through the roof and as high as a steeple, with hoops round it, and fire in her joints.
fn lady(p: &mut Pen) {
    let seed = p.seed;
    let top = p.g.hat as i32;
    let bone = p.q.bone;
    for y in -20..top {
        // (slimmer the higher it gets, and at the neck once more)
        let t = (y + 20) as f32 / (top + 20) as f32;
        let r = 4.75 - 1.1 * t - 0.45 * (-((t - 0.80) / 0.10).powi(2)).exp();
        let hoop = y.rem_euclid(7) == 0;
        for b in 79..91 { for a in 40..52 {
            let (u, v) = (a as f32 + 0.5 - 46.0, b as f32 + 0.5 - 84.7);
            let d = u.abs().max(v.abs()).max((u.abs() + v.abs()) * 0.7071 * 1.02);
            if d > r + if hoop { 0.3 } else { 0.0 } { continue; }
            let hot = hash01(3, &[a as i64, y as i64, b as i64]) < if y < 0 { 0.020 } else { 0.006 };
            p.put(a, y, b, if hoop { RIVETED } else if hot { MAGMA } else if worn(seed, a, y, b, 0.60) { BURNT_RUN } else { BURNT });
        } }
        // two backbones up her front
        if !hoop { for a in [43, 48] { let b = (84.7 - r).floor() as i32 - 1; if p.get(a, y, b) == AIR || p.get(a, y, b) == crate::civ::canvas::KEEP { p.put(a, y, b, st(bone[(y.rem_euclid(9) == 0) as usize], shape::POST)); } } }
    }
}
