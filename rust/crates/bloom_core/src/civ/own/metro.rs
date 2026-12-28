//! What only Meridian builds. Everybody here is waiting for something: a number, a tram, a result. Nobody drives; the
//! last thing with an engine in it was put on a plinth and serves pancakes.

use super::crown::{cap, coil, egg, out, pipe, spot};
use super::kit::{lumps, v, Lump, Work};
use super::own;
use crate::civ::canvas::*;
use crate::civ::mover::Motion;
use crate::civ::style::*;
use crate::world::block::*;
use crate::world::flora::Tree;
use crate::world::props::p;
use glam::Vec3;
use std::f32::consts::TAU;

own! {
    super::crown::END, METRO;
    RAIL_DINER "rail diner" Table (35, 35) (19, 19) (1, 1) (0, 3) "one:cafe", "waiter*2,cook", "", CAFE (24, 300) Inner rail_diner;
    VELODROME "velodrome" Play (45, 45) (45, 45) (2, 2) (1, 4) "one:gym", "attendant*2", "", GYM (180, 900) Outer velodrome;
    OPEN_AIR "open-air cinema" Play (33, 33) (39, 39) (2, 2) (0, 4) "one:auditorium", "seller,usher", "", THEATRE (28, 520) Middle open_air;
    FOOD_HALL "food hall" Table (37, 37) (41, 41) (1, 1) (1, 4) "one:foodcourt", "waiter*2,cook*2,caretaker", "", MARKET_HALL (60, 520) Inner food_hall;
    LAUNDROMAT "laundromat" Shop (17, 17) (18, 18) (4, 4) (0, 3) "one:bathhall", "attendant", "", BATHHOUSE (26, 360) Inner laundromat;
    CONTAINER_VILLAGE "container village" Home (33, 33) (32, 32) (3, 3) (0, 2) "one:flat", "", "", LODGING (25, 140) Outer containers;
    CUBE_HOUSES "cube houses" Home (37, 37) (37, 37) (4, 4) (1, 4) "one:flat", "", "", APARTMENTS (42, 160) Middle cube_houses;
    HARVEST_WHEEL "harvest wheel" Farm (37, 37) (21, 21) (2, 2) (1, 4) "one:greenhouse", "gardener*3", "", GREENHOUSE (85, 700) Middle harvest_wheel;
    TELEVISION "television house" Civic (31, 31) (23, 23) (3, 3) (1, 4) "one:reception", "actor*3,clerk", "", PRESS_HOUSE (130, 900) Inner television;
    TWO_HANDS "church of two hands" Faith (35, 35) (37, 37) (2, 2) (1, 4) "one:chapel", "priest,choir*2,seller", "", CHAPEL (48, 620) Middle two_hands;
    DONOR_CENTRE "donor centre" Civic (23, 23) (27, 27) (1, 1) (0, 4) "one:ward", "surgeon,clerk", "", CLINIC (30, 560) Inner donor_centre;
    CREMATORIUM "crematorium" Faith (35, 35) (39, 39) (2, 2) (1, 4) "one:crypt", "gravedigger*2,clerk", "", GRAVEYARD (98, 700) Outer crematorium;
    FISH_BOWL "fish bowl" Play (35, 35) (37, 37) (2, 2) (1, 4) "one:museum", "attendant*2,seller", "", MUSEUM (150, 900) Shore fish_bowl;
    ROUNDHOUSE "tram roundhouse" Works (49, 49) (42, 42) (2, 2) (0, 4) "one:enginebay", "labourer*3,foreman", "", STATION (70, 900) Outer roundhouse;
    PRINT_HALL "print hall" Craft (37, 37) (25, 25) (2, 2) (1, 4) "one:factory", "labourer*2,clerk", "", FACTORY (160, 900) Middle print_hall;
    INTERCHANGE "the Interchange" Mega (67, 67) (91, 91) (6, 6) (2, 4) "one:ticket", "ruler,guard*6,attendant*6,waiter*4,caretaker*4", "", MEGA_HALL (0, 1) Crown interchange;
    THE_BOWL "the Bowl" Mega (87, 87) (91, 91) (4, 4) (2, 4) "one:foodcourt", "ruler,guard*8,waiter*6,attendant*6,caretaker*4", "", MEGA_HALL (0, 1) Crown the_bowl;
}

/// What has come since. The numbers of all the others are in saved worlds, so these have theirs behind everybody's.
pub mod since {
    use super::*;
    own! {
        super::super::crown::since::END, METRO;
        BEAT_HOUSE "beat house" Civic (25, 25) (21, 21) (2, 2) (0, 4) "one:police", "guard*2", "", WATCH_HOUSE (24, 200) Inner precinct;
        PRECINCT "precinct house" Civic (43, 43) (41, 41) (4, 4) (1, 4) "one:police", "guard*7,captain,clerk*3,scientist", "", WATCH_HOUSE (180, 2000) Height precinct;
        CIVIC_CENTRE "civic centre" Civic (57, 57) (53, 53) (14, 14) (2, 4) "one:council", "mayor,clerk*3,guard*3,attendant,caretaker*2", "", TOWN_HALL (250, 2000) Height civic_centre;
    }
}

fn rail_diner(k: &mut Work) {
    k.sheet(24, 4);
    let (w, d) = (k.w, k.d);
    let (z0, z1, x0, x1) = (7, 13, 3, w - 5); // the carriage, from its tail to its nose
    let (paint, glow) = [(CLAD_RED, NEON_BAR_PINK), (GLAZED_GREEN, NEON_BAR_GREEN), (CLAD_BLUE, NEON_BAR_CYAN)][k.r.below(3)];
    let chrome = if k.o.tier == 0 { CORRUGATED } else { IRON };
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (z0 - 1..=z1 + 1).contains(&z) { if z == z0 + 1 || z == z1 - 1 { STEEL_DARK } else if x % 3 == 0 { TARRED } else { GRAVEL } } else if z < z0 { if (x + z) % 2 == 0 { PAVER } else { CONCRETE } } else { GRAVEL });
    // it came in one night, on a line that had been taken up four years before, and somebody lit the stove
    let zc = (z0 + z1) / 2;
    let within = |x: i32, y: i32, z: i32, less: i32| {
        // blunt at the tail, round at the nose, and round over the roof
        let nose = x - (x1 - 4);
        let (half, tall) = match nose { ..=0 => (3, 6), 1 => (3, 6), 2 => (2, 5), 3 => (2, 4), _ => (1, 3) };
        let side = (z - zc).abs();
        x >= x0 + less && x <= x1 - less && side <= half - less && y <= tall - less + (less == 0) as i32 * 0 && (y < tall - less || side < half - less || half == less)
    };
    for x in x0..=x1 {
        for z in z0..=z1 {
            for y in 1..=7 {
                if !within(x, y, z, 0) {
                    continue;
                }
                let s = if y == 1 { TREAD_PLATE } else if within(x, y, z, 1) && within(x + 1, y, z, 0) { AIR } else {
                    match y {
                        2 => paint,
                        3 | 4 => if x % 4 == 0 && x < x1 - 3 || x < x0 + 2 { chrome } else { GLASS },
                        5 => paint,
                        _ => chrome,
                    }
                };
                k.put(x, y, z, s);
            }
            if within(x, 1, z, 0) {
                k.put(x, 1, z, if (x + z) % 2 == 0 { TILE_CHECK } else { TILE_TEAL });
            }
        }
        // a line of light under the roof, both sides, and wheels it will not need again
        for (z, side) in [(z0 - 1, S), (z1 + 1, N)] {
            if within(x, 5, if side == S { z0 } else { z1 }, 0) {
                k.put(x, 5, z, st(glow, shape::PLATE + side as u16));
            }
        }
    }
    for x in [x0 + 3, x0 + 6, x1 - 10, x1 - 7] {
        for z in [z0 - 1, z1 + 1] {
            k.put(x, 1, z, st(STEEL_DARK, shape::PANEL + if z < z0 { S } else { N } as u16));
            k.put(x, 0, z, STEEL_DARK);
        }
    }
    for z in zc - 1..=zc + 1 {
        k.put(x1, 2, z, if z == zc { LAMP } else { paint });
        k.put(x1, 1, z, STEEL_DARK);
        k.put(x1, 3, z, if z == zc { GLASS } else { chrome });
    }
    for z in [zc - 2, zc + 2] {
        k.put(x1 - 1, 2, z, LAMP_WARM);
    }
    for z in z0..=z1 {
        // where the line stops, and has always stopped
        k.put(1, 1, z, if z % 2 == 0 { HAZARD } else { STEEL_DARK });
        k.put(1, 2, z, st(HAZARD, shape::SLAB));
    }
    // two doors, and a step up to each
    for x in [x0 + 4, x1 - 8] {
        for i in 0..2 {
            k.hollow((x + i, z0, x + i, z0), 2, 3);
            k.door(x + i, 2, z0, N, DOOR_PANE);
            k.put(x + i, 1, z0 - 1, st(STEEL, shape::STAIR + S as u16));
        }
        k.put(x - 1, 4, z0 - 1, st(LAMP_WARM, shape::PLATE + S as u16));
    }
    // the counter down the middle, the stove behind it, stools in front
    let (c0, c1) = (x0 + 8, x1 - 10);
    for x in c0..=c1 {
        k.put(x, 2, z0 + 4, st(paint, shape::CUBE));
        k.put(x, 3, z0 + 4, AIR);
        k.put(x, 2, z0 + 4, if x % 2 == 0 { st(CLAD_WHITE, shape::CUBE) } else { paint });
        if (x - c0) % 2 == 0 {
            k.prop(p::BAR_STOOL, x as f32 + 0.5, 2.0, z0 as f32 + 3.4, 2.0);
        }
    }
    for (i, b) in [ST_REGISTER, ST_STOVE, ST_STOVE, ST_ESPRESSO, ST_TAP].into_iter().enumerate() {
        k.bench(b, c0 + i as i32 * 2, 2, z1 - 1, N);
    }
    for (x, t) in [(c0 + 1, p::PIE), (c0 + 4, p::CAKE), (c0 + 7, p::MUG)] {
        k.prop(t, x as f32 + 0.5, 3.0, z0 as f32 + 4.5, 0.0);
    }
    // tables at both ends. The conductor has the last one. He has not been told
    for (i, (x, z)) in [(x0 + 2, z0 + 4), (x1 - 5, z0 + 3)].into_iter().enumerate() {
        k.laid(p::TABLE, x as f32 + 0.5, 2.0, z as f32 + 0.6, 0.0, p::CHAIR, if i == 0 { &[W, E] } else { &[W] }, &[p::MUG, p::MEAL]);
        k.put(x, 6, z, st(LAMP_WARM, shape::CEIL));
    }
    k.prop(p::DUMMY, x1 as f32 - 3.2, 2.0, z0 as f32 + 3.6, 3.0);
    k.prop(p::JUKEBOX, x0 as f32 + 1.5, 2.0, z1 as f32 - 0.6, 0.0);
    for x in (c0..=c1).step_by(3) {
        k.put(x, 6, z0 + 3, st(LAMP_WARM, shape::CEIL));
    }
    k.place("cafe", (c0, z0 + 1, c1, z1 - 1), 2);
    // a scullery hung on behind
    let (a, b) = (c0 + 1, c0 + 8);
    k.fill((a, 0, z1 + 1), (b, 5, d - 2), CORRUGATED);
    k.hollow((a + 1, z1 + 2, b - 1, d - 3), 2, 4);
    k.fill((a + 1, 1, z1 + 2), (b - 1, 1, d - 3), TILE_WHITE);
    k.fill((a, 6, z1 + 1), (b, 6, d - 2), st(CORRUGATED, shape::SLAB));
    for z in z1..=z1 + 1 {
        k.hollow((b - 1, z, b - 1, z), 2, 3);
        k.put(b - 1, 1, z, TILE_WHITE);
    }
    k.door(b - 1, 2, z1 + 1, S, DOOR_STEEL);
    k.bench(ST_STOVE, a + 2, 2, d - 3, N);
    k.prop(p::FRIDGE, a as f32 + 4.6, 2.0, d as f32 - 2.6, 0.0);
    k.prop(p::SINK, a as f32 + 1.6, 2.0, z1 as f32 + 2.5, 1.0);
    k.put(a + 3, 4, z1 + 2, st(LAMP_WARM, shape::CEIL));
    k.place("scullery", (a + 1, z1 + 2, b - 1, d - 3), 2);
    k.put(b + 1, 3, d - 4, AC_UNIT);
    k.smoke(a + 2, 7, d - 3);
    // what one sees from three streets off: a cup as big as a shed going round over it, and the word
    let word = ["EAT", "PIE", "OPEN"][k.r.below(3)];
    let (sx, half) = ((x0 + x1) / 2 - 2, word.len() as i32 * 2);
    k.fill((sx - half - 1, 7, z0 + 3), (sx + half + 1, 14, z0 + 3), CLAD_BLACK);
    k.word(word, sx, 8, z0 + 2, N, LAMP_WARM);
    k.word(word, sx, 8, z0 + 4, S, LAMP_WARM);
    for x in sx - half - 1..=sx + half + 1 {
        for (y, m) in [(7, glow), (14, glow)] {
            k.put(x, y, z0 + 2, st(m, shape::PLATE + S as u16));
        }
    }
    let (px, pz) = (w - 4, 3);
    k.post(px, pz, 0, 11, st(STEEL_DARK, shape::POST));
    k.fill((px, 0, pz), (px, 1, pz), STEEL_DARK);
    let mut b: Vec<([i16; 3], State)> = vec![];
    for x in -3..=3i16 {
        for z in -3..=3i16 {
            let q = (x as f32).hypot(z as f32);
            if q <= 3.5 {
                b.push(([x, 0, z], st(CLAD_WHITE, shape::SLAB_TOP)));
            }
            for y in 1..=4i16 {
                let r = 2.1 + y as f32 * 0.18;
                if q <= r && (q > r - 1.0 || y == 1) {
                    b.push(([x, y, z], if y == 3 { glow } else { CLAD_WHITE }));
                } else if q <= r && y == 4 {
                    b.push(([x, y, z], DARK_OAK));
                }
            }
        }
    }
    b.extend([([4, 3, 0], CLAD_WHITE), ([4, 2, 0], st(CLAD_WHITE, shape::BEAM_X)), ([4, 4, 0], st(CLAD_WHITE, shape::SLAB))]);
    k.mover(v(px as f32 + 0.5, 12.0, pz as f32 + 0.5), Motion::Spin { axis: 1, rate: 0.07 }, b);
    k.smoke(px, 18, pz);
    // outside
    for (x, z) in [(6, 2), (12, 3), (18, 2)] {
        k.laid(p::TABLE, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0, p::CHAIR, &[E, W], &[p::MUG]);
        k.prop(p::PARASOL, x as f32 + 0.5, 1.0, z as f32 + 1.6, 0.0);
    }
    for i in 0..3 {
        k.prop(p::BICYCLE, w as f32 - 9.0 + i as f32 * 1.2, 1.0, 2.4, 0.1);
    }
    k.bench(ST_BOARD, x0 + 9, 1, z0 - 2, N);
    k.sign(x0 + 6, 5, z0 - 2, N);
    k.entry(x0 + 6, 0);
    k.far([x0, 1, z0], [x1, 7, z1 + 1], 0.0, chrome, chrome, true);
    k.far([px - 3, 12, pz - 3], [px + 4, 17, pz + 4], 0.0, CLAD_WHITE, DARK_OAK, false);
}

fn velodrome(k: &mut Work) {
    k.sheet(30, 8);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = k.mid();
    let (fx, fz) = (cx as f32, cz as f32);
    let q = |x: i32, z: i32| ((x - cx) as f32).hypot((z - cz) as f32);
    let (r0, r1) = (10.0f32, 15.4f32);
    let (skin, line) = [(CLAD_WHITE, CLAD_RED), (ROOF_ZINC, CLAD_BLUE), (CONCRETE_WHITE, SIDING_YELLOW)][k.r.below(3)];
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if q(x, z) > 20.6 { if (x + z) % 7 == 0 { PAVER_DARK } else { PAVER } } else { CONCRETE });
    // the boards, steeper the further out: flat enough to walk at the bottom and a wall at the top
    let bank = |r: f32| 1.0 + 5.2 * ((r - r0) / (r1 - r0)).clamp(0.0, 1.0).powf(1.35);
    for z in 0..d {
        for x in 0..w {
            let r = q(x, z);
            if r > r0 && r <= r1 {
                k.fill((x, 1, z), (x, bank(r) as i32 - 2, z), CONCRETE_DARK);
            }
        }
    }
    k.drape((cx - 17, cz - 17, cx + 17, cz + 17), BIRCH, |x, z| (r0..=r1).contains(&q(x, z)).then(|| bank(q(x, z))));
    for z in cz - 17..=cz + 17 {
        for x in cx - 17..=cx + 17 {
            // two lines round it, one to keep inside and one never to cross
            let r = q(x, z);
            let m = if (r0 + 0.8..r0 + 1.7).contains(&r) { CLAD_BLACK } else if (12.2..13.1).contains(&r) { line } else { continue };
            for y in 0..7 {
                let s = k.c.get(x, y, z);
                if id(s) == BIRCH {
                    k.put(x, y, z, st(m, meta(s)));
                }
            }
        }
    }
    // the infield, with somebody's rollers, a bar, and a stand of three steps nobody has ever stood on
    k.disc(fx, fz, r0, 0, TILE_TEAL);
    k.ring(fx, fz, 5.4, 6.0, 0, line);
    k.ring(fx, fz, r0 - 0.6, r0, 1, st(STEEL, shape::PANE));
    for (i, h) in [(-1, 1), (0, 2), (1, 1)] {
        k.fill((cx + i, 1, cz + 3), (cx + i, h, cz + 3), if i == 0 { GILT } else { CLAD_WHITE });
    }
    for (i, a) in [0.12f32, 0.88, 0.3, 0.7].into_iter().enumerate() {
        let (x, z) = out(fx + 0.5, fz + 0.5, a, 7.4);
        k.prop(if i < 2 { p::BICYCLE } else { p::BENCH }, x, 1.0, z, (a + 0.5) * 4.0);
    }
    k.prop(p::WEIGHTS, fx + 5.2, 1.0, fz - 1.0, 1.0);
    k.prop(p::PUNCHBAG, fx - 5.0, 1.0, fz + 1.0, 0.0);
    k.bench(ST_WORKBENCH, cx - 6, 1, cz - 3, E);
    k.bench(ST_REGISTER, cx + 6, 1, cz + 3, W);
    k.bench(ST_TAP, cx + 5, 1, cz + 5, N);
    k.prop(p::MIRROR, fx - 6.2, 1.0, fz + 3.0, 1.0);
    k.place("gym", (cx - 6, cz - 6, cx + 6, cz + 6), 1);
    // seats round the rim, and a rail between them and it
    for i in 0..3 {
        let (a, y) = (r1 + 0.4 + i as f32 * 1.4, 6 + i);
        for z in 0..d {
            for x in 0..w {
                if (a..a + 1.4).contains(&q(x, z)) {
                    k.fill((x, 1, z), (x, y - 1, z), if (x + z) % 5 == 0 { CONCRETE_RIB } else { CONCRETE });
                    k.put(x, y, z, [CLAD_BLACK, line, CLAD_WHITE][i as usize]);
                }
            }
        }
    }
    k.verge((cx - 17, cz - 17, cx + 17, cz + 17), 7, STEEL);
    for i in 0..18 {
        let a = (i as f32 + 0.5) / 18.0;
        if (a - 0.5).abs() < 0.06 || a.min(1.0 - a) < 0.07 {
            continue;
        }
        let (x, z) = out(fx + 0.5, fz + 0.5, a, r1 + 2.4);
        k.prop(p::BENCH, x, 8.0, z, (a + 0.5) * 4.0);
    }
    k.ring(fx, fz, 19.4, 20.4, 9, st(STEEL, shape::PANE));
    k.ring(fx, fz, 19.4, 20.4, 8, skin);
    for y in 1..8 {
        k.ring(fx, fz, 19.4, 20.4, y, if y == 7 { line } else { CONCRETE_RIB });
    }
    // up to them by two stairs at the back and front corners
    for s in [-1, 1] {
        let x = cx + s * 5;
        k.fill((x - 1, 1, 1), (x + 1, 9, 3), AIR);
        k.flight((x + 1, 1, 0), S, 6, 3, CONCRETE_WHITE, CONCRETE);
        for z in 5..=8 {
            for xx in x - 1..=x + 1 {
                k.fill((xx, 7, z), (xx, 11, z), AIR);
                if q(xx, z) > r1 + 0.4 {
                    k.fill((xx, 1, z), (xx, 6, z), CONCRETE);
                }
            }
        }
    }
    // under the boards into the middle of it
    for x in cx - 2..=cx + 2 {
        for z in 1..=13 {
            let deep = if z < 6 { 1 - z } else if z > 9 { z - 13 } else { -4 };
            if (x - cx).abs() == 2 {
                k.fill((x, -5, z), (x, if z < 4 || z > 11 { 1 } else { 0 }, z), CONCRETE_WHITE);
                if z < 4 {
                    k.put(x, 2, z, st(STEEL, shape::PANE));
                }
            } else {
                k.put(x, deep - 1, z, TILE_TEAL);
                k.fill((x, deep, z), (x, (deep + 3).max(if z < 4 { 3 } else { deep + 3 }), z), AIR);
            }
        }
    }
    k.flight((cx + 1, -4, 5), N, 5, 3, CONCRETE_WHITE, CONCRETE);
    k.flight((cx + 1, -4, 10), S, 5, 3, CONCRETE_WHITE, CONCRETE);
    for z in 6..=9 {
        for x in cx - 1..=cx + 1 {
            k.put(x, -5, z, TILE_TEAL);
            k.fill((x, -4, z), (x, -2, z), AIR);
            k.put(x, -1, z, if x == cx { LAMP_TUBE } else { CONCRETE });
        }
    }
    // a roof like a crisp, held up at its two low corners. It hums when they are all riding
    let saddle = move |x: i32, z: i32| {
        let (a, b) = ((x - cx) as f32 / 21.0, (z - cz) as f32 / 21.0);
        15.5 + 6.5 * a * a - 3.6 * b * b
    };
    k.drape((0, 0, w - 1, d - 1), skin, |x, z| (q(x, z) <= 21.6 && q(x, z) > 6.4).then(|| saddle(x, z)));
    for z in 0..d {
        for x in 0..w {
            let r = q(x, z);
            if r <= 21.6 && r > 6.4 {
                for y in 10..=24 {
                    let s = k.c.get(x, y, z);
                    if id(s) == skin && (r > 20.7 || (x - cx) % 6 == 0) {
                        k.put(x, y, z, st(if r > 20.7 { line } else { GLASS_FROST }, meta(s)));
                    }
                }
            }
        }
    }
    k.about(fx, fz, 20.0, 12, 0.04166, |c, x, z, _| c.fill((x, 9, z), (x, saddle(x, z) as i32 - 1, z), st(STEEL, shape::POST)));
    for i in 0..16 {
        let (x, z) = spot(fx, fz, i as f32 / 16.0, 13.0);
        k.put(x, saddle(x, z) as i32 - 2, z, LAMP);
    }
    // they have been going since Tuesday. The bell for the last lap has not stopped ringing either
    let bikes: Vec<(u16, [f32; 3], f32)> = [(0.0f32, 12.9f32), (0.07, 12.4), (0.12, 13.4), (0.43, 12.7), (0.5, 13.3), (0.83, 12.2)].into_iter().flat_map(|(a, r)| {
        let (x, z) = out(0.0, 0.0, a, r);
        [(p::BICYCLE, [x, bank(r) - 0.6, z], a * 4.0 + 1.0), (p::DUMMY, [x, bank(r) - 0.2, z], a * 4.0 + 1.0)]
    }).collect();
    k.carry(v(fx + 0.5, 1.0, fz + 0.5), Motion::Spin { axis: 1, rate: 0.055 }, vec![([0, 9, 0], AIR)], &bikes);
    // the lap board
    k.fill((cx - 5, 10, cz + 19), (cx + 5, 17, cz + 19), CLAD_BLACK);
    k.word("999", cx, 11, cz + 18, N, LAMP_WARM);
    k.word("999", cx, 11, cz + 20, S, LAMP_WARM);
    for s in [-1.0f32, 1.0] {
        for i in 0..4 {
            k.prop(p::BICYCLE, fx + 0.5 + s * (13.0 + i as f32 * 1.3), 1.0, 1.6, 0.0);
        }
        k.prop(p::STREET_LAMP, fx + 0.5 + s * 9.6, 1.0, 0.8, 0.0);
    }
    k.fill((cx - 4, 8, 1), (cx + 4, 8, 3), skin);
    let mut b: Vec<([i16; 3], State)> = vec![([0, 0, 0], GILT)];
    for x in -5..=5i16 {
        for y in -5..=5i16 {
            let r = (x as f32).hypot(y as f32);
            if (4.5..5.4).contains(&r) {
                b.push(([x, y, 0], CLAD_BLACK));
            } else if (3.7..4.5).contains(&r) {
                b.push(([x, y, 0], st(line, shape::PANEL + S as u16)));
            } else if r > 0.5 && r < 3.7 && (x == 0 || y == 0 || x.abs() == y.abs()) {
                b.push(([x, y, 0], st(STEEL, if y == 0 { shape::BEAM_X } else { shape::THIN })));
            }
        }
    }
    k.mover(v(fx + 0.5, 14.4, 0.6), Motion::Wind { axis: 2, rate: 0.12 }, b);
    k.post(cx, 1, 9, 13, STEEL_DARK);
    for x in [cx - 4, cx + 4] {
        k.post(x, 1, 1, 7, st(STEEL, shape::POST));
    }
    k.sign(cx, 7, 0, N);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 19, 0, cz - 19], [cx + 20, 9, cz + 20], 0.0, CONCRETE_RIB, line, false);
    k.far([cx - 20, 13, cz - 20], [cx + 21, 18, cz + 21], 0.0, skin, skin, false);
}

fn open_air(k: &mut Work) {
    k.sheet(28, 4);
    let (w, d, cx) = (k.w, k.d, k.w / 2);
    let tint = [NEON_BAR_PINK, NEON_BAR_CYAN, NEON_BAR_AMBER][k.r.below(3)];
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if z < 11 { if (x + z) % 3 == 0 { PAVER_DARK } else { PAVER } } else if (x - cx).abs() < 2 { PAVER_DARK } else { GRASS });
    // the screen. What is on tonight is the people who are watching it, seen from in front, and a moment ahead
    let (sz, x0, x1, y0, y1) = (d - 4, cx - 14, cx + 14, 4, 19);
    for x in x0..=x1 {
        for y in y0..=y1 {
            let edge = x == x0 || x == x1 || y == y0 || y == y1;
            k.put(x, y, sz, if edge { STEEL_DARK } else { CLAD_BLACK });
            k.put(x, y, sz + 1, if x % 7 == 0 { STEEL_DARK } else { st(CORRUGATED, 0) });
        }
    }
    let face = ["..ooo..", ".ooooo.", ".o#o#o.", ".ooooo.", "..o#o..", "..ooo..", ".#####."];
    let row = |k: &mut Work, y: i32, shift: i32, seed: i32| {
        for i in 0..4 {
            let at = x0 + 1 + shift + i * 7;
            for (r, line) in face.iter().enumerate() {
                for (c, b) in line.bytes().enumerate() {
                    let (x, yy) = (at + c as i32, y - r as i32);
                    if x <= x0 || x >= x1 || yy <= y0 {
                        continue;
                    }
                    // one of them is not looking at the film
                    let shut = (i + seed) % 5 == 2;
                    let m = match b {
                        b'o' => if r < 1 || c == 1 { LED_WHITE } else { LAMP },
                        b'#' if r == 2 && shut => LAMP,
                        b'#' if r == 6 => [LED_BLUE, LED_ROSE][((i + seed) % 2) as usize],
                        _ => continue,
                    };
                    k.put(x, yy, sz, m);
                }
            }
        }
    };
    row(k, y1 - 1, 0, 0);
    row(k, y1 - 8, 0, 3);
    for x in [x0 + 2, x0 + 9, x1 - 9, x1 - 2] {
        k.post(x, sz + 1, 1, y0 - 1, STEEL_DARK);
        k.strut((x, y1 - 2, sz + 2), (x, 1, d - 1), st(STEEL_DARK, shape::CUBE));
    }
    for x in x0..=x1 {
        k.put(x, y1 + 1, sz, st(tint, shape::SLAB));
    }
    // a projector as big as a house, on legs, with the reels going round. The operator lives in it
    let (px, pz) = (cx, 6);
    let body = if k.o.tier >= 2 { CLAD_BLACK } else { STEEL_DARK };
    for (a, b) in [(-3, -3), (3, -3), (-3, 3), (3, 3)] {
        k.post(px + a, pz + b, 1, 5, STEEL);
    }
    k.fill((px - 4, 6, pz - 4), (px + 4, 11, pz + 4), body);
    k.hollow((px - 3, pz - 3, px + 3, pz + 3), 7, 10);
    k.floor((px - 3, pz - 3, px + 3, pz + 3), 6, |_, _| CARPET_OFFICE);
    for t in -4..=4 {
        for (x, z) in [(px + t, pz - 5), (px + t, pz + 5), (px - 5, pz + t), (px + 5, pz + t)] {
            k.put(x, 11, z, st(STEEL, shape::SLAB));
            k.put(x, 6, z, st(tint, shape::SLAB_TOP));
        }
    }
    for x in px - 2..=px + 2 {
        k.put(x, 8, pz - 4, GLASS);
        k.put(x, 9, pz - 4, GLASS);
    }
    for z in [pz - 2, pz + 2] {
        k.put(px - 4, 8, z, WINDOW);
        k.put(px + 4, 8, z, WINDOW);
    }
    // the lens
    for i in 0..4 {
        for a in -2..=2i32 {
            for b in -2..=2i32 {
                let r = (a as f32).hypot(b as f32);
                let big = 1.4 + i as f32 * 0.35;
                if r <= big + 0.2 {
                    k.put(px + a, 9 + b, pz + 5 + i, if r > big - 0.8 { if i == 3 { GILT } else { STEEL } } else if i == 0 { LAMP } else { AIR });
                }
            }
        }
    }
    for (z, full) in [(pz - 5, 3.3f32), (pz + 5, 2.2)] {
        let mut b: Vec<([i16; 3], State)> = vec![];
        for a in -5..=5i16 {
            for c in -5..=5i16 {
                let r = (a as f32).hypot(c as f32);
                let spoke = ((a as f32).atan2(c as f32) / TAU * 5.0).rem_euclid(1.0);
                for x in [-1i16, 1] {
                    if (4.3..5.4).contains(&r) || r < 1.3 {
                        b.push(([x, a, c], if r < 1.3 { GILT } else { IRON }));
                    } else if r < 4.4 && (spoke - 0.5).abs() * r < 0.95 {
                        b.push(([x, a, c], st(IRON, shape::PANEL + if x > 0 { W } else { E } as u16)));
                    }
                }
                if r <= full {
                    b.push(([0, a, c], CLAD_BLACK));
                }
            }
        }
        k.mover(v(px as f32 + 0.5, 17.5, z as f32 + 0.5), Motion::Spin { axis: 0, rate: 0.07 }, b);
        k.strut((px, 12, pz + (z - pz) / 5 * 2), (px, 16, z), STEEL_DARK);
    }
    k.snail((px as f32 - 2.0, pz as f32 - 1.0), (0.8, 1.6), (0, 6), 0.75, 6.0, STEEL_DARK, STEEL);
    k.post(px - 2, pz - 1, 1, 9, st(STEEL, shape::POST));
    k.verge((px - 3, pz - 3, px + 3, pz + 3), 7, STEEL);
    k.prop(p::BED, px as f32 + 3.4, 7.0, pz as f32 - 1.6, 0.0);
    k.bench(ST_TERMINAL, px, 7, pz + 3, N);
    k.prop(p::STOOL, px as f32 + 0.5, 7.0, pz as f32 + 2.4, 2.0);
    k.prop(p::SHELF, px as f32 + 3.6, 8.0, pz as f32 + 1.6, 3.0);
    k.put(px + 2, 10, pz, st(LAMP_WARM, shape::CEIL));
    k.place("studio", (px, pz - 3, px + 3, pz + 3), 7);
    // popcorn, out of a carton three storeys high
    let (bx, bz) = (6, 5);
    for y in 1..=9 {
        let h = 2.4 + y as f32 * 0.13;
        for x in bx - 4..=bx + 4 {
            for z in bz - 4..=bz + 4 {
                let q = ((x - bx) as f32).abs().max(((z - bz) as f32).abs());
                if q <= h {
                    let m = if (x + z + 40) % 4 < 2 { CLAD_RED } else { CLAD_WHITE };
                    k.put(x, y, z, if q > h - 1.0 { m } else { AIR });
                }
            }
        }
    }
    k.floor((bx - 2, bz - 2, bx + 2, bz + 2), 0, |_, _| TILE_CHECK);
    for i in 0..22 {
        let (x, z) = (k.r.int(-3, 3), k.r.int(-3, 3));
        let y = 10 + (2.6 - (x as f32).hypot(z as f32) * 0.6).max(0.0) as i32;
        let m = if i % 4 == 0 { SIDING_YELLOW } else { SNOW };
        k.put(bx + x, y, bz + z, m);
    }
    k.floor((bx - 3, bz - 3, bx + 3, bz + 3), 9, |x, z| if (x * z) % 3 == 0 { SIDING_YELLOW } else { SNOW });
    k.put(bx, 8, bz, st(LAMP_WARM, shape::CEIL));
    k.hollow((bx + 2, bz - 1, bx + 3, bz), 1, 3);
    k.put(bx + 3, 4, bz, st(LAMP_WARM, shape::PLATE + W as u16));
    k.bench(ST_REGISTER, bx - 1, 1, bz - 1, E);
    k.bench(ST_STALL, bx - 1, 1, bz + 1, E);
    k.place("ticket", (bx - 1, bz - 1, bx + 1, bz + 1), 1);
    // and everybody on chairs brought from home, in rows, on grass
    for (n, z) in (15..=d - 9).step_by(2).enumerate() {
        for x in cx - 12..=cx + 12 {
            if (x - cx).abs() < 2 || (x + n as i32) % 7 == 3 {
                continue;
            }
            k.prop(if (x + n as i32 * 3) % 5 == 0 { p::CUSHION } else { p::CHAIR }, x as f32 + 0.5, 1.0, z as f32 + 0.5, 2.0);
        }
    }
    k.focus(cx, 1, d - 7, N);
    k.place("auditorium", (cx - 12, 14, cx + 12, d - 8), 1);
    for x in [cx - 15, cx + 15] {
        for z in [13, 21, 29] {
            k.post(x, z, 1, 5, st(STEEL_DARK, shape::POST));
        }
        k.garland(v(x as f32 + 0.5, 5.9, 13.5), v(x as f32 + 0.5, 5.9, 21.5), 0.4, CABLES, 2, st(LAMP_WARM, shape::THIN));
        k.garland(v(x as f32 + 0.5, 5.9, 21.5), v(x as f32 + 0.5, 5.9, 29.5), 0.4, CABLES, 2, st(LAMP_WARM, shape::THIN));
    }
    k.prop(p::SPEAKER, cx as f32 - 13.0, 1.0, d as f32 - 5.0, 0.0);
    k.prop(p::SPEAKER, cx as f32 + 14.0, 1.0, d as f32 - 5.0, 0.0);
    for i in 0..4 {
        k.prop(p::BICYCLE, cx as f32 + 9.0 + i as f32 * 1.3, 1.0, 3.0, 0.0);
    }
    k.prop(p::BENCH, cx as f32 + 11.0, 1.0, 9.0, 0.0);
    k.sign(bx, 6, bz - 5, N);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([x0, y0, sz], [x1 + 1, y1 + 1, sz + 2], 0.0, LED_WHITE, STEEL_DARK, false);
    k.far([px - 4, 6, pz - 4], [px + 5, 20, pz + 5], 0.0, body, STEEL, true);
    k.far([bx - 3, 0, bz - 3], [bx + 4, 12, bz + 4], 0.0, CLAD_RED, SNOW, false);
}

fn food_hall(k: &mut Work) {
    k.sheet(26, 4);
    let (w, d, cx, cz) = (k.w, k.d, k.w / 2, k.d / 2);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if x < 1 || x > w - 2 || z < 3 { PAVER } else if (x / 2 + z / 2) % 2 == 0 { TERRAZZO } else { TILE_WHITE });
    // a roof like a cloth shaken out, sewn from whatever tiles there were
    let (a, b) = (k.r.f32() * TAU, 0.9 + k.r.f32() * 0.3);
    let wave = move |x: i32, z: i32| 10.5 + 2.6 * (x as f32 * 0.36 * b + a).sin() + 1.4 * (z as f32 * 0.24 + a * 0.7).cos() + z as f32 * 0.05;
    let hues = [CLAD_RED, SIDING_YELLOW, GLAZED_GREEN, CLAD_BLUE, PLASTER_TEAL, ROOF_RED, PLASTER_PINK, GLAZED_OXBLOOD];
    let shift = k.r.below(8);
    k.drape((0, 4, w - 1, d - 1), CLAD_WHITE, |x, z| Some(wave(x, z)));
    for z in 4..d {
        for x in 0..w {
            // tiles in patches of six sides
            let row = z.div_euclid(3);
            let col = (x + (row % 2) * 2).div_euclid(4);
            let m = hues[((col * 5 + row * 3 + (col * row) % 4) as usize + shift) % 8];
            for y in 5..=17 {
                let s = k.c.get(x, y, z);
                if id(s) == CLAD_WHITE {
                    k.put(x, y, z, st(if (x + z * 3) % 23 == 0 { GLASS_FROST } else { m }, meta(s)));
                }
            }
        }
    }
    // held up by eight trees that are not trees
    for x in [7, w - 8] {
        for z in [7, 16, 25, 34] {
            let top = |x: f32, z: f32| wave(x as i32, z as i32) - 0.8;
            let foot = v(x as f32 + 0.5, 0.0, z as f32 + 0.5);
            k.limb(foot, foot + v(0.0, 5.0, 0.0), 0.95, 0.8, BEAM);
            for (dx, dz) in [(-3.4f32, -3.0f32), (3.4, -3.0), (-3.4, 3.0), (3.4, 3.0)] {
                let (tx, tz) = ((foot.x + dx).clamp(0.5, w as f32 - 0.6), (foot.z + dz).clamp(4.5, d as f32 - 0.6));
                k.limb(foot + v(0.0, 4.6, 0.0), v(tx, top(tx, tz), tz), 0.6, 0.5, BEAM);
            }
            k.put(x, 5, z - 1, st(LAMP_WARM, shape::PLATE + S as u16));
            k.put(x, 5, z + 1, st(LAMP_WARM, shape::PLATE + N as u16));
        }
    }
    // stalls down both sides and along the end. Number thirteen has a queue and no name
    let trades: [(Id, Id, u16); 13] = [(ST_STOVE, AWNING_RED, p::NOODLES), (ST_OVEN, AWNING_GREEN, p::BREAD), (ST_BUTCHER, AWNING_OCHRE, p::HAM), (ST_ESPRESSO, AWNING_INDIGO, p::MUG), (ST_STALL, AWNING_GREEN, p::FRUIT_BOWL), (ST_CHEESE, AWNING_RED, p::CHEESE), (ST_TAP, AWNING_INDIGO, p::TANKARD), (ST_STOVE, AWNING_OCHRE, p::PIE), (ST_STALL, AWNING_RED, p::FISH), (ST_STOVE, AWNING_GREEN, p::MEAL), (ST_OVEN, AWNING_OCHRE, p::CAKE), (ST_ESPRESSO, AWNING_RED, p::PASTRY), (ST_BUTCHER, AWNING_INDIGO, p::MEAT)];
    let mut at: Vec<(i32, i32, usize)> = vec![]; // the middle of its counter, and which way it looks
    for i in 0..5 {
        at.push((3, 7 + i * 6, E));
        at.push((w - 4, 7 + i * 6, W));
    }
    for x in [cx - 8, cx, cx + 8] {
        at.push((x, d - 4, N));
    }
    let first = k.r.below(12);
    for (i, (x, z, dir)) in at.into_iter().enumerate() {
        let last = i == 12;
        let (bench, cloth, ware) = trades[if last { 12 } else { (i + first) % 12 }];
        let ((fx, fz), (sx, sz)) = (DIR[dir], DIR[(dir + 1) % 4]);
        let cell = |f: i32, s: i32| (x + fx * f + sx * s, z + fz * f + sz * s);
        for f in -2..=1 {
            for s in -2..=2i32 {
                let (a, b) = cell(f, s);
                k.put(a, 0, b, if last { BLACK_MARBLE } else { TILE_CHECK });
                let edge = f == -2 || s.abs() == 2;
                for y in 1..=4 {
                    k.put(a, y, b, if f == -2 || edge && f < 1 && y < 2 { if last { CLAD_BLACK } else { CLAD_WHITE } } else if edge && y == 4 { STEEL } else { AIR });
                }
                k.put(a, 5, b, if last { CLAD_BLACK } else { cloth });
                if f == 1 {
                    // (the counter, with a gap at one end to get in by)
                    if s < 2 {
                        k.put(a, 1, b, if last { CLAD_BLACK } else { [CLAD_WHITE, STEEL][(s & 1) as usize] });
                    }
                    k.put(a + fx, 4, b + fz, st(if last { CLAD_BLACK } else { cloth }, shape::STAIR_TOP + (dir as u16 + 2) % 4));
                    k.put(a, 4, b, if s == 0 { LAMP_WARM } else { st(STEEL, shape::SLAB_TOP) });
                }
            }
        }
        let (a, b) = cell(-1, -1);
        k.bench(bench, a, 1, b, dir);
        let (a, b) = cell(-1, 1);
        if last {
            // whoever has eaten there goes back, and will not say what it was
            k.prop(p::FEEDER, a as f32 + 0.5, 1.0, b as f32 + 0.5, dir as f32);
            for t in 1..5 {
                let (a, b) = cell(2 + t, -1);
                k.prop(p::ROPE_POST, a as f32 + 0.5, 1.0, b as f32 + 0.5, 0.0);
            }
        } else {
            k.bench(ST_REGISTER, a, 1, b, dir);
            for s in [-1, 1] {
                let (a, b) = cell(1, s);
                k.prop(ware, a as f32 + 0.5, 2.0, b as f32 + 0.5, dir as f32);
            }
        }
    }
    // a counter in the round with somebody inside it, and plates that go past whether one is hungry or not
    let (rx, rz) = (cx, 13);
    k.ring(rx as f32, rz as f32, 2.2, 3.0, 1, st(CLAD_RED, 0));
    k.ring(rx as f32, rz as f32, 2.2, 3.0, 2, st(STEEL, shape::CARPET));
    k.put(rx, 1, rz + 3, AIR);
    k.put(rx, 2, rz + 3, AIR);
    k.bench(ST_COUNTER, rx, 1, rz, S);
    for i in 0..9 {
        let a = (i as f32 + 0.5) / 9.0;
        if (a - 0.5).abs() < 0.1 {
            continue;
        }
        let (x, z) = out(rx as f32 + 0.5, rz as f32 + 0.5, a, 4.1);
        k.prop(p::BAR_STOOL, x, 1.0, z, (a + 0.5) * 4.0);
    }
    for i in 0..10 {
        let food = [p::SUSHI, p::SUSHI, p::PASTRY, p::FISH, p::CAKE][i % 5];
        k.carry(v(rx as f32 + 0.5, 2.1, rz as f32 + 0.5), Motion::Ring { axis: 1, r: 2.7, rate: 0.022, late: i as f32 / 10.0 }, vec![([0, 0, 0], st([CLAD_WHITE, CLAD_BLUE, CLAD_RED][i % 3], shape::CARPET))], &[(food, [0.0, 0.08, 0.0], i as f32)]);
    }
    // long tables where nobody asks if the seat is taken
    for z in [20, 24, 28] {
        for x in [cx - 5, cx + 5] {
            k.laid(p::LONG_TABLE, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0, p::BENCH, &[N, S], &[p::PLATE, p::NOODLES, p::GLASS_CUP]);
        }
    }
    for i in 0..6 {
        let (x, z) = (cx - 6 + (i % 2) * 12, 9 + (i / 2) * 9);
        let y = wave(x, z) as i32 - 2;
        k.post(x, z, 8, y, st(CABLES, shape::THIN));
        k.put(x, 7, z, [PAPER_LANTERN, LAMP_WARM][(i % 2) as usize]);
    }
    k.place("foodcourt", (cx - 9, 6, cx + 9, d - 8), 1);
    // letters over the way in, one of which has gone out
    for x in 4..w - 4 {
        k.put(x, 7, 2, STEEL_DARK);
    }
    k.word("FOOD", cx, 8, 2, N, LAMP_WARM);
    for y in 8..=12 {
        for x in cx + 5..=cx + 7 {
            if k.c.get(x, y, 2) == LAMP_WARM {
                k.put(x, y, 2, CLAD_BLACK);
            }
        }
    }
    for x in [4, w - 5] {
        k.post(x, 2, 1, 7, st(STEEL_DARK, shape::POST));
    }
    for i in 0..5 {
        k.prop(p::BICYCLE, 6.0 + i as f32 * 1.2, 1.0, 1.4, 0.0);
    }
    k.prop(p::BENCH, w as f32 - 8.0, 1.0, 1.4, 0.0);
    k.smoke(6, 16, d - 6);
    k.sign(cx, 6, 2, N);
    k.entry(cx, 0);
    let _ = cz;
    k.far([1, 0, 4], [w - 1, 7, d - 1], 0.0, CLAD_WHITE, hues[shift], false);
    k.far([0, 8, 4], [w, 13, d], 0.0, hues[shift], hues[(shift + 3) % 8], false);
}

fn laundromat(k: &mut Work) {
    k.sheet(32, 4);
    let (w, d) = (k.w, k.d);
    let (x0, x1, z0, z1, top) = (1, w - 2, 3, d - 2, 22);
    let cx = w / 2;
    let hue = k.pick(&[CLAD_BLUE, CLAD_RED, PLASTER_TEAL]);
    let skin = if k.o.tier == 0 { CONCRETE_PANEL } else { CLAD_WHITE };
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x + z) % 2 == 0 { PAVER } else { CONCRETE });
    // a washing machine twenty-two high
    k.fill((x0, 0, z0), (x1, top, z1), skin);
    k.hollow((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1, top - 1);
    for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] {
        // rounded where a hand would rub it
        k.fill((x, 1, z), (x, top, z), st(skin, if x == x0 { shape::STAIR + E as u16 } else { shape::STAIR + W as u16 }));
        k.put(x, top, z, AIR);
    }
    for y in [0, top + 1] {
        k.walls((x0, z0, x1, z1), y, y, if y == 0 { STEEL_DARK } else { st(STEEL, shape::SLAB) });
    }
    // the board: a dial that turns itself, lamps, and how many minutes are left
    let y = top - 3;
    k.fill((x0 + 1, y - 1, z0), (x1 - 1, y + 2, z0), STEEL);
    k.fill((cx - 3, y, z0), (cx, y + 1, z0), SCREEN);
    for (i, x) in [x0 + 2, x0 + 3, cx + 2].into_iter().enumerate() {
        k.put(x, y, z0, [LAMP_WARM, CLAD_RED, LED_BLUE][i]);
    }
    let knob: Vec<([i16; 3], State)> = (-2..=2i16).flat_map(|a| (-2..=2i16).map(move |b| (a, b))).filter(|(a, b)| a * a + b * b < 6).map(|(a, b)| ([a, b, 0], if a == 0 && b > 0 { hue } else { CLAD_BLACK })).collect();
    k.mover(v(x1 as f32 - 2.5, y as f32 + 1.0, z0 as f32 - 0.4), Motion::Spin { axis: 5, rate: 0.01 }, knob);
    // the door of it, and what goes round behind the door: somebody's whole wardrobe, and possibly somebody
    let (py, r) = (11, 6);
    for a in -r - 1..=r + 1 {
        for b in -r - 1..=r + 1 {
            let q = (a as f32).hypot(b as f32);
            let (x, y) = (cx + a, py + b);
            if q <= 5.4 {
                k.put(x, y, z0, AIR);
                k.put(x, y, z0 - 1, if q > 4.5 { hue } else if (a + b == 4 || a + b == 5) && b > 0 { GLASS_FROST } else { GLASS });
            } else if q <= 6.5 {
                k.put(x, y, z0 - 1, STEEL);
                if q > 5.6 {
                    k.put(x, y, z0 - 2, st(STEEL, shape::PANEL + S as u16));
                }
            }
        }
    }
    k.fill((cx - 6, py - 1, z0 - 2), (cx - 6, py + 1, z0 - 2), STEEL_DARK);
    let mut b: Vec<([i16; 3], State)> = vec![];
    let cloths = [CARPET_RED, CARPET_BLUE, SIDING_YELLOW, CARPET_GREEN, SNOW, PAPER_STRIPE, GINGHAM];
    let mut dice = k.r.fork("wash");
    for x in -5..=5i16 {
        for y in -5..=5i16 {
            let q = (x as f32).hypot(y as f32);
            for z in 0..5i16 {
                if (4.4..5.4).contains(&q) {
                    b.push(([x, y, z], if (x + y + z) % 3 == 0 { GRATE } else { STEEL }));
                } else if q <= 5.4 && z == 4 {
                    b.push(([x, y, z], if (1.6..2.6).contains(&q) { LAMP } else { STEEL_DARK }));
                } else if q < 4.4 && (y < -1 || x < -2 && y < 2) && dice.chance(0.62) {
                    let m = cloths[dice.below(cloths.len())];
                    b.push(([x, y, z], if dice.chance(0.4) { st(m, shape::SLAB) } else { m }));
                }
            }
        }
    }
    k.carry(v(cx as f32 + 0.5, py as f32 + 0.5, z0 as f32 + 0.9), Motion::Spin { axis: 2, rate: 0.045 }, b, &[(p::DUMMY, [0.6, -3.4, 1.6], 0.0)]);
    // below, small ones like it, in rows
    let back = z0 + 7; // where the floors begin
    k.floor((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 0, |x, z| if (x + z) % 2 == 0 { TILE_CHECK } else { TILE_WHITE });
    k.floor((x0 + 1, z0 + 1, x1 - 1, back), 5, |x, _| if x % 4 == 0 { LAMP } else { CLAD_WHITE });
    for f in 1..=4 {
        k.floor((x0 + 1, back, x1 - 1, z1 - 1), f * 5 - (f == 4) as i32, |x, z| if (x + z) % 7 == 0 { CARPET_BLUE } else { CARPET_OFFICE });
        if f < 4 {
            k.fill((x0 + 1, f * 5 + 1, back), (x1 - 1, f * 5 + 4, back), CLAD_WHITE);
        }
    }
    k.fill((x0 + 1, 16, z0 + 1), (x1 - 1, 18, z0 + 1), CLAD_WHITE);
    for x in [x0 + 1, x1 - 1] {
        for z in z0 + 3..=z1 - 4 {
            // a washer: a white box with a dark round eye in it
            let side = if x < cx { E } else { W };
            for y in 1..=2 {
                k.put(x, y, z, if y == 1 { CLAD_WHITE } else { if (z % 2) == 0 { CLAD_WHITE } else { STEEL } });
            }
            k.put(x + DIR[side].0, 2, z, st(GLASS_BLUE, shape::PLATE + (side as u16 + 2) % 4));
            k.put(x + DIR[side].0, 1, z, st(GLASS_BLUE, shape::PLATE + (side as u16 + 2) % 4));
        }
    }
    k.bench(ST_COUNTER, cx, 1, z0 + 5, S);
    k.bench(ST_REGISTER, cx + 1, 1, z0 + 5, S);
    k.prop(p::BENCH, cx as f32 - 1.6, 1.0, z0 as f32 + 8.0, 2.0);
    k.prop(p::BASKET, cx as f32 + 2.4, 1.0, z0 as f32 + 7.6, 0.0);
    k.prop(p::VENDING, x0 as f32 + 1.8, 1.0, z1 as f32 - 1.0, 1.0);
    k.prop(p::LAUNDRY, cx as f32 + 0.5, 1.0, z1 as f32 - 2.6, 0.0);
    k.place("bathhall", (x0 + 2, z0 + 1, x1 - 2, z1 - 3), 1);
    // over them, for as long as a wash takes or a little longer, somewhere to lie down
    k.snail((x1 as f32 - 3.0, z1 as f32 - 3.0), (0.8, 1.6), (0, 15), 0.0, 5.0, STEEL, STEEL_DARK);
    k.post(x1 - 3, z1 - 3, 1, 18, st(hue, shape::POST));
    for f in 1..=3 {
        let y = f * 5 + 1;
        k.verge((x1 - 6, z1 - 6, x1 - 1, z1 - 1), y, STEEL_DARK);
        for i in 0..2 {
            // two bunks to a floor on the west side, each behind a curtain of glass
            let z = back + 1 + i * 3;
            let rooms = k.c.rooms.len();
            k.prop(p::BED, x0 as f32 + 2.5, y as f32, z as f32 + 1.0, 0.0);
            k.fill((x0 + 4, y, z), (x0 + 4, y + 1, z), st(GLASS_FROST, shape::PANE));
            k.put(x0 + 1, y + 2, z, st(LAMP_WARM, shape::PLATE + W as u16));
            k.place("pod", (x0 + 1, z, x0 + 3, z + 1), y);
            for q in &mut k.c.rooms[rooms..] {
                q.unit = 64 + (f * 2 + i) as u16;
            }
        }
        k.prop([p::LOCKER, p::SHOWER, p::BASIN][f as usize - 1], cx as f32 + 1.0, y as f32, back as f32 + 1.6, 2.0);
        k.put(cx, y + 2, back + 3, st(LAMP_WARM, shape::CEIL));
        for z in [back + 2, back + 5] {
            k.put(x0, y + 1, z, GLASS);
        }
        k.fill((cx - 2, y + 1, z1), (cx + 1, y + 1, z1), GLASS);
    }
    // the way in, through the drawer the powder goes in
    k.fill((cx - 3, 0, z0 - 1), (cx + 3, 4, z0 - 1), hue);
    k.hollow((cx - 1, z0 - 1, cx, z0), 1, 3);
    k.door(cx - 1, 1, z0, N, DOOR_PANE);
    k.door(cx, 1, z0, N, DOOR_PANE);
    for x in [cx - 3, cx + 2] {
        k.fill((x, 1, z0 - 1), (x + 1, 3, z0 - 1), GLASS_SHOP);
    }
    k.fill((cx - 3, 4, z0 - 2), (cx + 3, 4, z0 - 2), st(hue, shape::SLAB_TOP));
    k.put(cx - 1, 4, z0 - 2, st(LAMP, shape::SLAB_TOP));
    // it has boiled over
    let foam: Vec<(Vec3, f32)> = (0..30).map(|i| {
        let (a, fall) = (i as f32 * 0.7, (i / 8) as f32);
        (v(x0 as f32 + 0.4 + a.cos().abs() * 1.4, top as f32 + 1.6 - fall * 2.9 - (i % 3) as f32 * 0.4, z1 as f32 - 3.0 - a.sin() * 2.2), 1.0 + (i % 3) as f32 * 0.35)
    }).collect();
    k.carve(v(0.0, 8.0, z1 as f32 - 8.0), v(7.0, top as f32 + 4.0, d as f32), |q| (q.x < x0 as f32 || q.y > top as f32) && foam.iter().any(|(c, r)| (q - *c).length() < *r), |_| SNOW);
    k.fill((x1 - 3, top + 1, z1 - 2), (x1 - 1, top + 5, z1 - 1), STEEL);
    k.smoke(x1 - 2, top + 6, z1 - 1);
    k.fill((x1 + 1, 2, z1 - 3), (x1 + 1, 12, z1 - 3), PIPES);
    k.prop(p::BICYCLE, 2.0, 1.0, 1.2, 0.0);
    k.prop(p::BENCH, w as f32 - 3.4, 1.0, 1.2, 0.0);
    k.sign(cx + 1, 4, z0 - 2, N);
    k.entry(cx, 0);
    k.storeys = 4;
    k.far([x0, 0, z0], [x1 + 1, top + 1, z1 + 1], 0.0, skin, STEEL, false);
    k.far([cx - 5, 6, z0 - 1], [cx + 6, 17, z0], 0.0, GLASS_BLUE, hue, false);
}

fn containers(k: &mut Work) {
    k.sheet(34, 4);
    let (w, d) = (k.w, k.d);
    let hues = [BATTEN_RED, CLAD_BLUE, CORTEN, SIDING_TEAL, SIDING_YELLOW, CORRUGATED, SIDING_GREEN, CORRUGATED_RUST];
    let shift = k.r.below(8);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x * 3 + z * 5) % 11 < 3 { GRAVEL } else if (x + z) % 9 == 0 { MOSS } else { CONCRETE });
    // a box: nine long, five wide, five high, with one end glass and a door in its side
    let boxed = |k: &mut Work, x: i32, y: i32, z: i32, along_x: bool, m: Id, door: (i32, usize), unit: u16| {
        let (lx, lz) = if along_x { (9, 5) } else { (5, 9) };
        let (x1, z1) = (x + lx - 1, z + lz - 1);
        for yy in y..=y + 4 {
            for zz in z..=z1 {
                for xx in x..=x1 {
                    let (ex, ez) = (xx == x || xx == x1, zz == z || zz == z1);
                    let end = if along_x { ex } else { ez };
                    let s = if yy == y { if ex || ez { STEEL_DARK } else { OAK } } else if yy == y + 4 { if ex || ez { m } else { CORRUGATED } } else if ex && ez { m } else if end { if yy == y + 1 { m } else { GLASS } } else if ex || ez { m } else { AIR };
                    k.put(xx, yy, zz, s);
                }
            }
        }
        // (stencilled with a number, and a lamp over the door)
        let (t, dir) = door;
        let (dx, dz, ox, oz) = match dir { N => (x + t, z, 0, -1), S => (x + t, z1, 0, 1), E => (x1, z + t, 1, 0), _ => (x, z + t, -1, 0) };
        k.door(dx, y + 1, dz, dir, [DOOR_STEEL, DOOR_RED, DOOR_GREEN, DOOR_WHITE][unit as usize % 4]);
        k.soft(dx + ox, y + 3, dz + oz, st(LAMP_WARM, shape::PLATE + (dir as u16 + 2) % 4));
        let rooms = k.c.rooms.len();
        k.room(["flat", "pod", "flat", "garret"][unit as usize % 4], (x + 1, z + 1, x1 - 1, z1 - 1), y + 1, y + 4);
        for r in &mut k.c.rooms[rooms..] {
            r.unit = 64 + unit;
        }
        k.put(x + lx / 2, y + 3, z + lz / 2, st(LAMP_WARM, shape::CEIL));
    };
    // three storeys of them, each lot laid across the one below, with a yard in the middle that gets the sun at noon
    let hue = |i: usize| hues[(i + shift) % 8];
    boxed(k, 3, 0, 4, false, hue(0), (3, E), 0);
    boxed(k, 3, 0, 18, false, hue(1), (6, E), 1);
    boxed(k, w - 8, 0, 4, false, hue(2), (6, W), 2);
    boxed(k, w - 8, 0, 18, false, hue(3), (3, W), 3);
    boxed(k, 12, 0, d - 7, true, hue(4), (4, N), 4);
    // galleries outside the upper ones, all on one level, so that everybody passes everybody's door
    for (y, lo, hi) in [(5, 8, w - 9), (10, 8, w - 9)] {
        for z in 4..=d - 8 {
            for x in lo..=hi {
                if (x - lo).min(hi - x) < 2 || z >= d - 9 {
                    k.put(x, y, z, GRATE);
                }
            }
        }
    }
    boxed(k, 1, 5, 5, false, hue(5), (4, E), 5);
    boxed(k, 3, 5, 19, false, hue(6), (4, E), 6);
    boxed(k, w - 6, 5, 6, false, hue(7), (4, W), 7);
    boxed(k, w - 8, 5, 19, false, hue(0), (4, W), 8);
    boxed(k, 11, 5, d - 7, true, hue(2), (4, N), 9);
    boxed(k, 3, 10, 4, false, hue(3), (6, E), 10);
    boxed(k, w - 8, 10, 17, false, hue(1), (3, W), 11);
    boxed(k, 13, 10, d - 7, true, hue(5), (3, N), 12);
    for (x, z0, z1) in [(6, 5, 13), (7, 5, 13)] {
        // (where the first one hangs back from the gallery)
        for z in z0..=z1 {
            if k.free(x, 5, z) {
                k.put(x, 5, z, GRATE);
            }
        }
    }
    for z in 6..=14 {
        for x in w - 9..w - 6 {
            if k.free(x, 5, z) {
                k.put(x, 5, z, GRATE);
            }
        }
    }
    k.flight((14, 1, 19), W, 5, 2, TREAD_PLATE, KEEP);
    k.flight((w - 10, 6, 15), N, 5, 1, TREAD_PLATE, KEEP);
    for y in [6, 11] {
        k.verge((8, 4, w - 9, d - 8), y, STEEL);
    }
    for (x, z) in [(9, 5), (9, 20), (w - 10, 5), (w - 10, 20), (12, d - 9), (w - 13, d - 9)] {
        k.post(x, z, 1, 4, st(STEEL_DARK, shape::POST));
        k.soft(x, 6, z, st(STEEL_DARK, shape::POST));
        for y in 7..=9 {
            k.soft(x, y, z, st(STEEL_DARK, shape::POST));
        }
    }
    // the crane that brought them has not gone away. Every night it moves one, with whoever is in it
    let (cy, y0) = (27, 1);
    for x in [0, w - 1] {
        for z in [9, 21] {
            k.post(x, z, y0, cy, SIDING_YELLOW);
            k.put(x, y0, z, STEEL_DARK);
        }
        for y in (4..cy).step_by(6) {
            for z in 10..21 {
                k.put(x, y, z, st(SIDING_YELLOW, if z % 2 == 0 { shape::CUBE } else { shape::BEAM_Z }));
            }
        }
        k.strut((x, 5, 10), (x, cy - 1, 20), st(SIDING_YELLOW, shape::CUBE));
    }
    for z in [9, 21] {
        for x in 0..w {
            k.put(x, cy, z, if x % 6 == 0 { HAZARD } else { SIDING_YELLOW });
            k.put(x, cy + 1, z, st(STEEL_DARK, shape::PANE));
        }
    }
    k.word("NEXT", w / 2, cy + 1, 8, N, LAMP_WARM);
    let m = hue(6);
    let mut b: Vec<([i16; 3], State)> = vec![];
    for z in -7..=7i16 {
        for x in -1..=1i16 {
            b.push(([x, 0, z], if x == 0 { STEEL_DARK } else { SIDING_YELLOW }));
        }
    }
    for y in -7..=-1i16 {
        for (x, z) in [(-1i16, -3i16), (1, -3), (-1, 3), (1, 3)] {
            b.push(([x, y, z], st(CABLES, shape::THIN)));
        }
    }
    for x in -2..=2i16 {
        for y in -12..=-8i16 {
            for z in -4..=4i16 {
                let (ex, ey, ez) = (x.abs() == 2, y == -12 || y == -8, z.abs() == 4);
                if ex || ey || ez {
                    b.push(([x, y, z], if ez && !ex && !ey { GLASS_CURTAINED } else { m }));
                }
            }
        }
    }
    b.push(([0, -10, 0], LAMP_WARM));
    k.mover(v(9.5, cy as f32 - 0.5, 15.5), Motion::Slide { axis: 0, far: w as f32 - 19.0, every: 71.0, rest: 0.12, late: 0.3 }, b);
    // the yard
    let (cx, cz) = (w / 2, 13);
    k.prop(p::BRAZIER, cx as f32 + 0.5, 1.0, cz as f32 + 0.5, 0.0);
    for (dx, dz, dir) in [(-2.4f32, 0.0f32, 1.0f32), (2.4, 0.0, 3.0), (0.0, 2.6, 0.0)] {
        k.prop(p::BENCH, cx as f32 + 0.5 + dx, 1.0, cz as f32 + 0.5 + dz, dir);
    }
    k.prop(p::LAUNDRY, cx as f32 + 0.5, 6.0, d as f32 - 8.5, 0.0);
    k.prop(p::BICYCLE, 11.6, 1.0, 22.4, 0.3);
    k.prop(p::BICYCLE, 12.8, 1.0, 22.6, 0.1);
    k.prop(p::TRASH, w as f32 - 10.5, 1.0, 19.0, 0.0);
    k.prop(p::BARREL, 10.0, 1.0, 5.5, 0.0);
    for (x, z) in [(13, 4), (w - 14, 4)] {
        k.put(x, 1, z, CORTEN);
        k.tree(Tree::Bloom, x, 2, z);
    }
    for x in (6..w - 6).step_by(1) {
        if (x - cx).abs() > 3 {
            k.soft(x, 1, 1, st(CORRUGATED, shape::PANE));
        }
    }
    k.garland(v(9.0, 9.5, 9.0), v(w as f32 - 9.0, 9.5, 9.0), 1.6, CABLES, 3, st(LAMP_WARM, shape::THIN));
    k.garland(v(9.0, 9.5, 17.0), v(w as f32 - 9.0, 9.5, 17.0), 1.6, CABLES, 3, st(LAMP_WARM, shape::THIN));
    k.entry(cx, 0);
    k.storeys = 3;
    k.far([3, 0, 4], [8, 15, 28], 0.0, hue(0), hue(5), true);
    k.far([w - 8, 0, 4], [w - 3, 15, 28], 0.0, hue(2), hue(1), true);
    k.far([11, 0, d - 7], [22, 15, d - 2], 0.0, hue(4), hue(5), true);
    k.far([0, 26, 9], [w, 28, 22], 0.0, SIDING_YELLOW, SIDING_YELLOW, false);
}

fn cube_houses(k: &mut Work) {
    k.sheet(30, 4);
    let (w, d) = (k.w, k.d);
    // (three shades to a cube, or one would not see its corners)
    let (shades, rim) = [([SIDING_YELLOW, PLASTER_YELLOW, YELLOW_BRICK], CLAD_WHITE), ([CLAD_RED, PLASTER_RED, GLAZED_OXBLOOD], CLAD_WHITE), ([PLASTER_BLUE, CLAD_BLUE, GLAZED_LAPIS], CLAD_WHITE), ([CLAD_WHITE, CONCRETE, STEEL], CLAD_RED)][k.r.below(4)];
    let (shell, roof) = (shades[0], shades[1]);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x / 3 + z / 3) % 2 == 0 { PAVER_WARM } else { PAVER });
    // four cubes, each stood on one corner on a stalk, as if somebody had been about to throw them
    let (half, cy) = (5.4f32, 15.0f32);
    let at = [(9, 9), (w - 10, 9), (9, d - 10), (w - 10, d - 10)];
    let (up, out3) = ((1.0f32 / 3.0).sqrt(), (2.0f32 / 3.0).sqrt());
    for (n, (px, pz)) in at.into_iter().enumerate() {
        let turn = n as f32 * 0.25 + 0.125;
        let axes: Vec<Vec3> = (0..3).map(|i| { let a = (turn + i as f32 / 3.0) * TAU; v(a.sin() * out3, up, -a.cos() * out3) }).collect();
        let c = v(px as f32 + 0.5, cy, pz as f32 + 0.5);
        // how far out along each of its own three ways a point is
        let own = |q: Vec3| { let t = q - c; [t.dot(axes[0]), t.dot(axes[1]), t.dot(axes[2])] };
        let far = |q: Vec3| own(q).into_iter().fold(0.0f32, |a, b| a.max(b.abs()));
        let (lo, hi) = (c - Vec3::splat(9.8), c + Vec3::splat(9.8));
        k.carve(lo, hi, |q| far(q) <= half && far(q) > half - 1.15, |q| {
            let o = own(q);
            let i = (0..3).max_by(|a, b| o[*a].abs().total_cmp(&o[*b].abs())).unwrap_or(0);
            let (a, b) = (o[(i + 1) % 3].abs(), o[(i + 2) % 3].abs());
            let edge = a > half - 0.95 || b > half - 0.95;
            // a window in the middle of every side. The fourth house has its windows painted on
            if edge { rim } else if a < 2.0 && b < 2.0 { if n == 3 { CLAD_BLACK } else { GLASS } } else { shades[(i + (o[i] < 0.0) as usize) % 3] }
        });
        k.carve(lo, hi, |q| far(q) <= half - 1.15, |_| AIR);
        // the stalk: six-sided, with the stair in it and a door at the foot
        let door = if px < w / 2 { E } else { W };
        for y in 0..=8 {
            k.ring(px as f32, pz as f32, 2.4, 3.3, y, if y == 0 { STEEL_DARK } else { BOARD_CONCRETE });
            k.disc(px as f32, pz as f32, 2.4, y, if y == 0 { TILE_SLATE } else { AIR });
        }
        // floors: a kitchen in the point, a room as wide as the house, and a last one under the sky
        for (f, y) in [10, 14, 18].into_iter().enumerate() {
            for z in pz - 9..=pz + 9 {
                for x in px - 9..=px + 9 {
                    if far(v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5)) <= half - 0.6 {
                        k.put(x, y, z, if (x - px).pow(2) + (z - pz).pow(2) < 7 { STEEL_DARK } else { [TILE_WHITE, CARPET_GREY, BIRCH][f] });
                    }
                }
            }
        }
        k.snail((px as f32, pz as f32), (0.8, 1.8), (0, 18), if door == E { 0.25 } else { 0.75 }, 4.0, STEEL, STEEL_DARK);
        k.post(px, pz, 1, 20, st(shell, shape::POST));
        let (dx, _) = DIR[door];
        k.hollow(((px + dx * 2).min(px + dx * 3), pz, (px + dx * 2).max(px + dx * 3), pz), 1, 3);
        k.door(px + dx * 3, 1, pz, door, [DOOR_RED, DOOR_BLUE, DOOR_GREEN, DOOR_BLACK][n]);
        k.put(px + dx * 4, 4, pz, st(LAMP_WARM, shape::PLATE + (door as u16 + 2) % 4));
        // what fits in a corner that is not square
        let rooms = k.c.rooms.len();
        let put = |k: &mut Work, kind: u16, y: i32, share: f32, r: f32, face: f32| {
            let (x, z) = out(c.x, c.z, share, r);
            if far(v(x, y as f32 + 0.6, z)) < half - 1.5 {
                k.prop(kind, x, y as f32 + 1.0, z, face);
            }
        };
        let low = turn + 0.5; // (the kitchen's three corners lie between those of the roof)
        put(k, p::COOKER, 10, low, 4.2, ((low + 0.5) * 4.0).round());
        put(k, p::TABLE, 10, low + 1.0 / 3.0, 3.6, 0.0);
        put(k, p::STOOL, 10, low + 1.0 / 3.0 + 0.05, 2.9, 0.0);
        put(k, p::SINK, 10, low + 2.0 / 3.0, 4.0, ((low + 2.0 / 3.0 + 0.5) * 4.0).round());
        for (i, kind) in [p::BED, p::SOFA, p::DRESSER, p::TV, p::BATH, p::BOOKCASE].into_iter().enumerate() {
            let a = turn + (i as f32 + 0.5) / 6.0;
            put(k, kind, 14, a, 4.4, ((a + 0.5) * 4.0).round());
        }
        put(k, p::DESK, 18, turn, 4.0, ((turn + 0.5) * 4.0).round());
        put(k, p::ARMCHAIR, 18, turn + 1.0 / 3.0, 3.8, ((turn + 1.0 / 3.0 + 0.5) * 4.0).round());
        put(k, p::TELESCOPE, 18, turn + 2.0 / 3.0, 3.6, ((turn + 2.0 / 3.0) * 4.0).round());
        for (y, kind) in [(11, "kitchen"), (15, "flat"), (19, "study")] {
            k.place(kind, (px - 3, pz - 3, px + 3, pz + 3), y);
            k.put(px + 2, y + 2, pz + 2, st(LAMP_WARM, shape::CEIL));
        }
        for q in &mut k.c.rooms[rooms..] {
            q.unit = 64 + n as u16;
        }
        k.put(px, 24, pz, st(STEEL, shape::POST));
        let vane = vec![([0, 0, 0], st(STEEL, shape::THIN)), ([0, 1, 0], st(shell, 0))];
        k.mover(v(px as f32 + 0.5, 25.0, pz as f32 + 0.5), Motion::Wind { axis: 1, rate: 0.1 + n as f32 * 0.03 }, vane);
    }
    // under them a square with a chess board on it. The pieces are as tall as children, and have been moved
    let (cx, cz) = (w / 2, d / 2);
    k.floor((cx - 4, cz - 4, cx + 3, cz + 3), 0, |x, z| if (x + z) % 2 == 0 { CLAD_BLACK } else { CLAD_WHITE });
    for (i, (x, z)) in [(-4, -4), (-1, -3), (2, -4), (3, -2), (-3, 2), (0, 3), (2, 2), (-4, 1)].into_iter().enumerate() {
        let m = if i < 4 { CLAD_BLACK } else { CLAD_WHITE };
        k.put(cx + x, 1, cz + z, st(m, if i % 4 == 0 { shape::CUBE } else { shape::POST }));
        if i % 3 == 0 {
            k.put(cx + x, 2, cz + z, st(m, shape::POST));
        }
    }
    for (x, z, dir) in [(cx as f32 + 0.5, 3.0, 2.0), (cx as f32 + 0.5, d as f32 - 2.6, 0.0), (cx as f32 - 6.0, cz as f32 + 0.5, 1.0), (cx as f32 + 6.6, cz as f32 + 0.5, 3.0)] {
        k.prop(p::BENCH, x, 1.0, z, dir);
    }
    for (x, z) in [(cx, cz - 8), (cx, cz + 8)] {
        k.put(x, 0, z, GRASS);
        k.tree(Tree::Birch, x, 1, z);
    }
    k.prop(p::BICYCLE, cx as f32 - 3.0, 1.0, 1.6, 0.0);
    k.prop(p::BICYCLE, cx as f32 - 1.8, 1.0, 1.6, 0.0);
    k.prop(p::STREET_LAMP, cx as f32 + 4.5, 1.0, 1.5, 0.0);
    k.prop(p::STREET_LAMP, cx as f32 - 5.5, 1.0, d as f32 - 2.5, 0.0);
    k.entry(cx, 0);
    k.storeys = 4;
    for (px, pz) in at {
        k.far([px - 3, 0, pz - 3], [px + 4, 9, pz + 4], 0.0, BOARD_CONCRETE, BOARD_CONCRETE, false);
        k.far([px - 7, 9, pz - 7], [px + 8, 22, pz + 8], 0.35, shell, roof, true);
    }
}

fn harvest_wheel(k: &mut Work) {
    k.sheet(44, 5);
    let (w, d, cx, cz) = (k.w, k.d, k.w / 2, k.d / 2);
    let (hub, r) = (23.5f32, 14.2f32);
    let paint = k.pick(&[CLAD_WHITE, SIDING_YELLOW, CLAD_RED]);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x + z) % 2 == 0 { PAVER } else { CONCRETE });
    // it went round at the edge of a fair, with people in it. Now it goes round with lettuces
    let (z0, z1) = (cz - 3, cz + 3);
    for z in [z0, z1] {
        for s in [-1.0f32, 1.0] {
            let foot = v(cx as f32 + 0.5 + s * 9.0, 0.0, z as f32 + 0.5 + if z < cz { -1.6 } else { 1.6 });
            k.limb(foot, v(cx as f32 + 0.5, hub, z as f32 + 0.5), 0.95, 0.75, STEEL);
            k.fill((foot.x as i32 - 1, 0, foot.z as i32 - 1), (foot.x as i32 + 1, 1, foot.z as i32 + 1), CONCRETE_DARK);
        }
        for x in cx - 4..=cx + 4 {
            k.put(x, 12, z + if z < cz { -1 } else { 1 }, STEEL);
        }
    }
    let rate = 0.0075;
    let mut b: Vec<([i16; 3], State)> = vec![];
    for x in -13..=13i16 {
        for y in -13..=13i16 {
            let q = (x as f32).hypot(y as f32);
            let a = (x as f32).atan2(y as f32) / TAU * 12.0;
            let off = (a - a.round()).abs() / 12.0 * TAU * q;
            for z in [-2i16, 2] {
                let side = shape::PANEL + if z > 0 { N } else { S } as u16;
                if (11.5..12.5).contains(&q) {
                    b.push(([x, y, z], if off < 0.5 { LAMP_WARM } else { paint }));
                } else if q > 1.6 && q < 11.5 && off < 0.5 || (6.0..6.8).contains(&q) {
                    b.push(([x, y, z], st(if q < 7.0 { STEEL } else { paint }, side)));
                } else if q <= 1.6 {
                    b.push(([x, y, z], GILT));
                }
            }
            if q < 1.2 {
                b.extend((-1..=1i16).map(|z| ([x, y, z], STEEL_DARK)));
            }
        }
    }
    k.mover(v(cx as f32 + 0.5, hub, cz as f32 + 0.5), Motion::Spin { axis: 2, rate }, b);
    // twelve beds that never tip. One of them is a row of something that is not for sale
    let boxes = if paint == CLAD_WHITE { TEAK } else { CLAD_WHITE };
    for i in 0..12 {
        let crop = [LEAVES_BIRCH, TOMATO, LEAVES_BLOOM, LAVENDER, CORN, BERRY_BUSH, LEAVES_JUNGLE, WHEAT, TULIP, LEAVES_OLIVE, SUNFLOWER, EYE_STALK][i];
        let leafy = matches!(crop, LEAVES_BIRCH | LEAVES_BLOOM | LEAVES_JUNGLE | LEAVES_OLIVE);
        let mut b: Vec<([i16; 3], State)> = vec![];
        for x in -2..=2i16 {
            for z in -1..=1i16 {
                b.push(([x, -2, z], boxes));
                if x.abs() < 2 {
                    b.push(([x, -1, z], crop));
                    if leafy && (x + z) % 2 == 0 {
                        b.push(([x, 0, z], crop));
                    }
                }
                b.push(([x, 2, z], st(LED_ROSE, shape::SLAB)));
            }
        }
        for x in [-2i16, 2] {
            b.extend((-1..=1i16).map(|y| ([x, y, 0], st(STEEL, shape::POST))));
        }
        k.mover(v(cx as f32 + 0.5, hub, cz as f32 + 0.5), Motion::Ring { axis: 2, r, rate, late: i as f32 / 12.0 }, b);
    }
    // under the bottom of it a crate as big as a street, where they are cut as they come past
    let shed = (3, 1, w - 4, d - 2);
    let wood = k.pick(&[OAK, BIRCH, TEAK]);
    let pit = |x: i32, z: i32| (x - cx).abs() < 10 && (z - cz).abs() < 3;
    let board = |y: i32| matches!(y, 1 | 4 | 5 | 7 | 8);
    for z in shed.1..=shed.3 {
        for x in shed.0..=shed.2 {
            let edge = x == shed.0 || x == shed.2 || z == shed.1 || z == shed.3;
            let arm = (x - cx).abs() < 14 && (z - cz).abs() < 4;
            k.put(x, 0, z, if pit(x, z) { CONCRETE_DARK } else if (x + z) % 2 == 0 { TILE_WHITE } else { CONCRETE });
            if edge {
                let post = if z == shed.1 || z == shed.3 { (x - shed.0) % 10 == 0 } else { (z - shed.1) % 9 == 0 };
                for y in 1..=8 {
                    k.put(x, y, z, if board(y) || post { wood } else { GLASS });
                }
            }
            if !arm {
                k.soft(x, 7, z, if edge { STEEL } else if (x + z) % 4 == 0 { SOLAR } else { GLASS });
            } else if (z - cz).abs() == 3 {
                k.soft(x, 7, z, STEEL);
            }
        }
    }
    // the boards are nailed on from outside, and stand proud of the glass
    for y in (1..=8).filter(|y| board(*y)) {
        let nail = |a: i32, n: i32| y != 5 && y != 8 && a % n == 0;
        for x in shed.0..=shed.2 {
            for z in [0, d - 1] {
                if z > 0 || (x - cx).abs() > if y < 4 { 2 } else { 10 } {
                    k.put(x, y, z, if nail(x - shed.0, 10) { STEEL } else { wood });
                }
            }
        }
        for z in shed.1..=shed.3 {
            for x in [shed.0 - 1, shed.2 + 1] {
                k.put(x, y, z, if nail(z - shed.1, 9) { STEEL } else { wood });
            }
        }
    }
    for (x, z) in [(shed.0, shed.1), (shed.2 - 1, shed.1), (shed.0, shed.3 - 1), (shed.2 - 1, shed.3 - 1)] {
        k.fill((x, 1, z), (x + 1, 10, z + 1), wood);
    }
    // it has been packed in a hurry, and not all of it would go in
    let at = |x: f32, y: f32, z: f32| v(x, y, z);
    for (tip, top, r) in [(at(6.5, 7.6, 4.6), at(5.0, 15.0, 4.0), 1.7), (at(9.5, 7.6, 4.0), at(10.6, 17.5, 3.4), 1.9), (at(4.4, 8.0, 16.0), at(4.0, 11.2, 8.4), 1.7)] {
        k.limb_of(tip, top, 0.5, r, |p| if ((p - tip).length() * 1.0) as i32 % 3 == 2 { MESA_RED } else { COPPER });
        let up = (top - tip).normalize();
        for i in 0..5 {
            let (s, c) = (i as f32 / 5.0 * TAU + 0.3).sin_cos();
            let side = v(s, 0.25, c) * 1.0;
            k.curve(&[(top + up * r * 0.8, 0.6), (top + up * (r + 1.6) + side, 0.6), (top + up * (r + 2.6) + side * 2.6, 0.5)], if i % 2 == 0 { LEAVES_BIRCH } else { CACTUS });
        }
    }
    for (c, r) in [(at(28.4, 10.6, 4.4), 3.1), (at(25.6, 14.0, 5.2), 0.0), (at(33.2, 9.6, 12.4), 2.3)] {
        if r > 0.0 {
            k.ball(c, v(r, r * 0.9, r), CLAD_RED);
            for i in 0..5 {
                let (x, z) = spot(c.x - 0.5, c.z - 0.5, i as f32 / 5.0, 1.5);
                k.put(x, (c.y + r * 0.9) as i32, z, st(CACTUS, shape::SLAB));
            }
            k.post((c.x - 0.5).round() as i32, (c.z - 0.5).round() as i32, (c.y + r * 0.9) as i32, (c.y + r * 0.9) as i32 + 1, CACTUS);
        }
    }
    // a cob of corn, out of its husk
    k.limb_of(at(33.0, 8.0, 4.4), at(33.9, 17.8, 3.6), 1.75, 0.8, |p| if (p.x as i32 + p.y as i32 + p.z as i32) % 2 == 0 { GOLD } else { SIDING_YELLOW });
    for (a, b) in [(-1.0f32, 0.2f32), (0.9, 0.8), (0.3, -1.0)] {
        k.curve(&[(at(33.0 + a, 8.0, 4.4 + b), 0.9), (at(33.4 + a * 1.9, 11.5, 4.2 + b * 1.7), 0.7), (at(33.6 + a * 2.9, 14.0, 4.0 + b * 2.4), 0.5)], CACTUS);
    }
    // a cabbage, an aubergine
    k.ball(at(8.4, 10.6, 15.6), v(4.0, 3.7, 3.4), LEAVES_BIRCH);
    k.ball(at(8.4, 10.4, 15.6), v(3.2, 3.0, 2.6), GREEN_WALL);
    for i in 0..6 {
        let (s, c) = (i as f32 / 6.0 * TAU).sin_cos();
        k.curve(&[(at(8.4 + s * 3.8, 8.2, 15.6 + c * 3.2), 0.5), (at(8.4 + s * 3.7, 11.6, 15.6 + c * 3.1), 0.5), (at(8.4 + s * 1.6, 14.2, 15.6 + c * 1.4), 0.45)], CHALK);
    }
    k.curve(&[(at(27.4, 9.4, 16.8), 1.9), (at(27.0, 12.0, 16.6), 1.7), (at(26.0, 14.6, 16.4), 1.1)], OBSIDIAN);
    k.curve(&[(at(26.0, 15.4, 16.4), 1.25), (at(25.4, 17.2, 16.2), 0.5)], CACTUS);
    // and a potato, which has eyes, as they do
    let c = at(32.0, 10.0, 16.0);
    k.ball(c, v(3.0, 2.8, 3.2), ADOBE);
    for (a, h) in [(0.1f32, 0.3f32), (0.34, -0.1), (0.5, 0.55), (0.8, 0.1), (0.24, 0.8)] {
        let q = (1.0 - h * h).sqrt();
        let (x, z) = spot(c.x - 0.5, c.z - 0.5, a, q * 2.7);
        k.put(x, (c.y + h * 2.5).floor() as i32, z, BIO_EYE);
    }
    for x in cx - 10..=cx + 10 {
        for z in [cz - 3, cz + 3] {
            k.soft(x, 1, z, st(STEEL, shape::PANE));
        }
    }
    for z in cz - 2..=cz + 2 {
        k.soft(cx - 10, 1, z, st(STEEL, shape::PANE));
        k.soft(cx + 10, 1, z, st(STEEL, shape::PANE));
    }
    // racks against the walls under rose lamps, tanks with something grey in them, and the benches
    for x in (shed.0 + 2..shed.2 - 1).step_by(6) {
        for z in [shed.1 + 1, shed.3 - 1] {
            if (x - cx).abs() < 3 && z < cz {
                continue;
            }
            let wall = if z < cz { S } else { N };
            for t in 0..3 {
                k.put(x + t, 1, z, CLAD_WHITE);
                k.put(x + t, 2, z, [FERN, TOMATO, LEAVES_BIRCH, WHEAT][((x + t) % 4) as usize]);
                k.put(x + t, 4, z, st(LED_ROSE, shape::SLAB_TOP));
            }
            let _ = wall;
        }
    }
    for z in [cz - 5, cz + 4] {
        for x in [shed.0 + 2, shed.2 - 2] {
            k.fill((x, 1, z), (x, 2, z + 1), GLASS_BLUE);
        }
    }
    k.bench(ST_COMPOST, cx + 12, 1, cz + 5, N);
    k.bench(ST_LAB, cx - 12, 1, cz - 5, S);
    k.bench(ST_REGISTER, cx + 4, 1, shed.1 + 1, S);
    k.bench(ST_WORKBENCH, cx - 12, 1, cz + 5, N);
    k.prop(p::WATERING_CAN, cx as f32 + 12.0, 1.0, cz as f32 - 4.0, 0.3);
    k.prop(p::BASKET, cx as f32 - 5.4, 1.0, cz as f32 + 4.6, 0.0);
    k.prop(p::CRATE_S, cx as f32 + 6.6, 1.0, cz as f32 + 4.8, 0.0);
    k.prop(p::BENCH, cx as f32 - 6.0, 1.0, cz as f32 - 4.6, 0.0);
    k.place("greenhouse", (shed.0 + 1, shed.1 + 1, shed.2 - 1, cz - 4), 1);
    for i in 0..2 {
        k.hollow((cx - 1 + i, shed.1, cx - 1 + i, shed.1), 1, 3);
        k.door(cx - 1 + i, 1, shed.1, N, DOOR_PANE);
        k.put(cx - 1 + i, 3, shed.1, st(LAMP_WARM, shape::SLAB_TOP));
    }
    for x in [cx - 2, cx + 1] {
        k.post(x, shed.1, 1, 3, wood);
    }
    // a stair up to the axle, for whoever oils it, and for the view
    k.switchback((cx - 4, cz + 5), E, 7, 0, 21, TREAD_PLATE, STEEL_DARK);
    for z in cz + 3..=cz + 4 {
        for x in cx - 3..=cx + 5 {
            k.put(x, 21, z, GRATE);
            k.fill((x, 22, z), (x, 24, z), AIR);
        }
    }
    k.verge((cx - 3, cz + 3, cx + 5, cz + 6), 22, STEEL_DARK);
    for z in [cz + 5, cz + 6] {
        k.put(cx + 4, 22, z, st(STEEL_DARK, if z == cz + 5 { shape::PLATE + E as u16 } else { shape::PLATE_L + 1 }));
    }
    for (x, z) in [(cx - 5, cz + 4), (cx + 6, cz + 4), (cx - 5, cz + 7), (cx + 6, cz + 7)] {
        k.post(x, z, 8, 20, st(STEEL, shape::POST));
    }
    k.bench(ST_LEVER, cx - 2, 22, cz + 4, E);
    k.prop(p::TELESCOPE, cx as f32 + 5.4, 22.0, cz as f32 + 3.6, 1.0);
    k.put(cx, 24, cz + 4, st(LAMP_WARM, shape::SLAB_TOP));
    // the label, as there is one on every crate
    k.fill((cx - 10, 4, shed.1), (cx + 10, 11, shed.1), CLAD_BLACK);
    for x in cx - 10..=cx + 10 {
        for y in [4, 11] {
            k.put(x, y, 0, if (x - cx) % 4 == 0 { LAMP_WARM } else { paint });
        }
    }
    for x in [cx - 10, cx + 10] {
        k.post(x, 0, 5, 10, paint);
    }
    k.word("GROW", cx, 5, 0, N, LAMP);
    k.sign(cx + 3, 3, 0, N);
    k.entry(cx, 0);
    k.far([shed.0 - 1, 0, 0], [shed.2 + 2, 9, d], 0.0, wood, LEAVES_BIRCH, false);
    k.far([cx - 14, 8, cz - 2], [cx + 15, 37, cz + 3], 0.0, paint, paint, false);
}

fn television(k: &mut Work) {
    k.sheet(46, 4);
    let (w, d, cx) = (k.w, k.d, k.w / 2);
    let wood = [TEAK, CHERRY, DARK_OAK][k.r.below(3)];
    let (x0, x1, z0, z1, y0, y1) = (2, w - 3, 5, d - 5, 6, 24);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x / 2 + z) % 3 == 0 { PAVER_DARK } else { PAVER });
    // the set, as large as a block of flats, on four legs that lean out
    for (x, dx) in [(x0 + 3, -2.0f32), (x1 - 3, 2.0)] {
        for (z, dz) in [(z0 + 2, -1.6f32), (z1 - 2, 1.6)] {
            let top = v(x as f32 + 0.5, y0 as f32 + 0.5, z as f32 + 0.5);
            k.limb(top, top + v(dx, -6.2, dz), 1.1, 0.75, wood);
            k.put((top.x + dx) as i32, 0, (top.z + dz) as i32, GILT);
        }
    }
    for y in y0..=y1 {
        for z in z0..=z1 {
            for x in x0..=x1 {
                let (ex, ey, ez) = (x == x0 || x == x1, y == y0 || y == y1, z == z0 || z == z1);
                let corner = ex as i32 + ey as i32 + ez as i32;
                let s = if corner == 0 { AIR } else if corner > 1 { DARK_OAK } else if z == z1 { if (6..z1).contains(&(x - x0)) && y % 3 != 0 && y > y0 + 2 { VENT } else { wood } } else if ex && y % 8 > 2 && y % 8 < 6 && (z - z0) % 4 == 2 { GLASS } else { wood };
                k.put(x, y, z, s);
            }
        }
    }
    // the screen: a family that has been on the air for eleven years. The walls of its house have three sides
    let (sx0, sy1) = (x0 + 7, y1 - 2);
    let show = ["..................", "..hhhh.....kkkk...", ".hhhhhh...kkkkkk..", ".hooooh...kooook..", ".oooooo...oooooo..", ".oooooo...oooooo..", ".oommoo...oommoo..", "..oooo.bb..oooo...", "...oo.bbbb..oo....", ".sssssoooo.ddddd..", "sssssoooooodddddd.", "ssssssommo.dddddd.", "sssssccccccdddddd.", "sssssccccccdddddd."];
    for y in 0..=15 {
        for x in 0..=19 {
            let (px, py) = (sx0 - 1 + x, sy1 + 1 - y);
            if x == 0 || x == 19 || y == 0 || y == 15 {
                k.put(px, py, z0, CLAD_BLACK);
                k.put(px, py, z0 - 1, st(STEEL, shape::PANEL + S as u16));
                continue;
            }
            // (seen from the street, so written from the right)
            let b = show[y as usize - 1].as_bytes()[18 - x as usize];
            k.put(px, py, z0, match b { b'h' => CLAD_BLACK, b'k' => LAMP_WARM, b'o' => LAMP, b'm' => CLAD_RED, b'b' => DARK_OAK, b's' => STEEL_DARK, b'd' => LED_ROSE, b'c' => NEON_BAR_GREEN, _ => LED_BLUE });
            k.put(px, py, z0 + 1, CLAD_BLACK);
        }
    }
    // the knobs. Somebody is always trying to find another channel
    for (y, rate) in [(y1 - 4, 0.05f32), (y1 - 9, -0.02)] {
        let knob = (-2..=2i16).flat_map(|a| (-2..=2i16).map(move |b| (a, b))).filter(|(a, b)| a * a + b * b < 7).map(|(a, b)| ([a, b, 0], if a == 0 && b >= 0 { GILT } else { CLAD_BLACK })).collect();
        k.mover(v(x0 as f32 + 3.5, y as f32 + 0.5, z0 as f32 - 0.5), Motion::Swing { axis: 2, far: 1.3, every: 1.0 / rate.abs(), late: 0.0 }, knob);
    }
    for y in y0 + 2..y0 + 6 {
        k.fill((x0 + 2, y, z0), (x0 + 5, y, z0), if y % 2 == 0 { VENT } else { GILT });
    }
    // ears, with a red lamp at the end of each
    for s in [-1.0f32, 1.0] {
        let (a, b) = (v(cx as f32 + 0.5 + s, y1 as f32 + 1.0, z1 as f32 - 3.0), v(cx as f32 + 0.5 + s * 10.0, y1 as f32 + 18.0, z1 as f32 - 2.0));
        k.limb(a, b, 0.62, 0.5, STEEL);
        k.ball(b, Vec3::splat(1.1), if s > 0.0 { CLAD_RED } else { LAMP_WARM });
    }
    cap(k, cx as f32, z1 as f32 - 3.0, 2.6, wood, |t| y1 as f32 + 1.0 + 2.0 * t);
    k.prop(p::DISH, x0 as f32 + 4.0, y1 as f32 + 1.0, z0 as f32 + 5.0, 0.4);
    k.prop(p::DISH, x1 as f32 - 4.0, y1 as f32 + 1.0, z0 as f32 + 4.0, 3.6);
    // under it a glass lobby, and the lift that never comes
    let lobby = (cx - 8, z0 + 2, cx + 8, z1 - 1);
    for z in lobby.1..=lobby.3 {
        for x in lobby.0..=lobby.2 {
            let edge = x == lobby.0 || x == lobby.2 || z == lobby.1 || z == lobby.3;
            k.put(x, 0, z, if (x + z) % 2 == 0 { TERRAZZO } else { CARPET_RED });
            for y in 1..y0 {
                k.put(x, y, z, if !edge { AIR } else if (x - cx) % 4 == 0 && (z == lobby.1 || z == lobby.3) || (z - lobby.1) % 5 == 0 { STEEL } else { GLASS });
            }
            k.put(x, y0 - 1, z, if edge { STEEL } else if (x + z) % 5 == 0 { LAMP } else { CLAD_WHITE });
        }
    }
    for x in cx - 1..=cx {
        k.hollow((x, lobby.1, x, lobby.1), 1, 3);
        k.door(x, 1, lobby.1, N, DOOR_GLASS);
        k.put(x, 3, lobby.1, LAMP_WARM);
    }
    k.bench(ST_DESK, cx - 4, 1, z0 + 6, N);
    k.bench(ST_REGISTER, cx - 5, 1, z0 + 6, N);
    k.prop(p::SOFA, cx as f32 - 6.4, 1.0, z0 as f32 + 4.4, 1.0);
    k.prop(p::TV, cx as f32 + 7.0, 1.0, z0 as f32 + 4.0, 3.0);
    k.prop(p::VENDING, cx as f32 - 6.8, 1.0, z1 as f32 - 2.4, 1.0);
    k.place("reception", (lobby.0 + 1, lobby.1 + 1, lobby.2 - 1, lobby.3 - 1), 1);
    // the studio floor
    let (f1, f2) = (y0, y0 + 9);
    k.floor((x0 + 1, z0 + 2, x1 - 1, z1 - 1), f1, |x, z| if (x + z) % 9 == 0 { CONCRETE_DARK } else { CARPET_GREY });
    k.floor((x0 + 1, z0 + 2, x1 - 1, z1 - 1), f2, |x, z| if (x + z) % 2 == 0 { CARPET_OFFICE } else { CARPET_GREY });
    let (tx, tz) = (cx + 4, z1 - 5);
    k.snail((tx as f32, tz as f32), (0.8, 1.6), (0, f2), 0.0, 5.0, STEEL, STEEL_DARK);
    k.post(tx, tz, 1, f2 + 2, st(CLAD_RED, shape::POST));
    k.verge((tx - 3, tz - 3, tx + 3, tz + 3), f1 + 1, STEEL_DARK);
    k.verge((tx - 3, tz - 3, tx + 3, tz + 3), f2 + 1, STEEL_DARK);
    // their living room: a papered wall on three sides, and where the fourth would be, two cameras
    let (rx, rz) = (x0 + 1, z1 - 7);
    for y in f1 + 1..=f1 + 5 {
        k.fill((rx, y, z1 - 1), (rx + 9, y, z1 - 1), if y == f1 + 1 { WAINSCOT } else { PAPER_STRIPE });
        k.fill((rx + 9, y, z1 - 4), (rx + 9, y, z1 - 1), if y == f1 + 1 { WAINSCOT } else { PAPER_STRIPE });
    }
    k.fill((rx + 4, f1 + 3, z1 - 1), (rx + 5, f1 + 4, z1 - 1), PLASTER_BLUE);
    k.floor((rx, z1 - 5, rx + 8, z1 - 2), f1, |_, _| CARPET_BROWN);
    let y = f1 as f32 + 1.0;
    k.prop(p::SOFA, rx as f32 + 3.0, y, z1 as f32 - 1.8, 0.0);
    k.prop(p::DUMMY, rx as f32 + 1.4, y, z1 as f32 - 2.6, 0.2);
    k.prop(p::DUMMY, rx as f32 + 5.0, y, z1 as f32 - 2.4, 3.8);
    k.prop(p::DUMMY, rx as f32 + 3.4, y, z1 as f32 - 3.6, 0.0);
    k.prop(p::LAMP_FLOOR, rx as f32 + 7.6, y, z1 as f32 - 1.8, 0.0);
    k.prop(p::TV, rx as f32 + 0.8, y, z1 as f32 - 4.4, 1.0);
    for x in [rx + 2, rx + 6] {
        k.put(x, f1 + 1, rz - 1, st(CLAD_BLACK, shape::POST));
        k.put(x, f1 + 2, rz - 1, CLAD_BLACK);
        k.put(x, f1 + 2, rz, st(GLASS_BLUE, shape::PANEL + N as u16));
    }
    k.bench(ST_TERMINAL, rx + 4, f1 + 1, rz - 2, S);
    // and people brought in to laugh. There is a sign that tells them when
    for (r, z) in [(0, z0 + 3), (1, z0 + 4)] {
        for x in (cx + 1..=x1 - 2).step_by(2) {
            k.prop(p::CHAIR, x as f32 + 0.5, y, z as f32 + 0.5, 2.0);
        }
        let _ = r;
    }
    for x in (x0 + 2..x1 - 1).step_by(3) {
        k.put(x, f2 - 1, z0 + 6, LAMP);
        k.put(x, f2 - 1, z0 + 7, st(CLAD_BLACK, shape::SLAB_TOP));
    }
    k.bench(ST_DESK, x1 - 3, f1 + 1, z0 + 8, W);
    k.prop(p::MIRROR, x1 as f32 - 0.6, y, z1 as f32 - 2.5, 3.0);
    k.place("auditorium", (x0 + 1, z0 + 2, cx + 1, z1 - 2), f1 + 1);
    // over it the people who decide what happens to them next
    k.fill((cx - 2, f2 + 1, z0 + 2), (cx - 2, f2 + 7, z1 - 1), CLAD_WHITE);
    k.door(cx - 2, f2 + 1, z0 + 6, E, DOOR_GLASS);
    for i in 0..4 {
        k.bench(ST_TERMINAL, x0 + 3 + i * 2, f2 + 1, z0 + 4, N);
    }
    for x in x0 + 2..cx - 3 {
        for h in 3..=5 {
            k.put(x, f2 + h, z0 + 2, if (x + h) % 3 == 0 { LED_BLUE } else { SCREEN });
        }
    }
    k.prop(p::ARMCHAIR, x0 as f32 + 5.5, f2 as f32 + 1.0, z1 as f32 - 2.4, 0.0);
    k.prop(p::LONG_TABLE, x0 as f32 + 6.0, f2 as f32 + 1.0, z1 as f32 - 4.0, 0.0);
    k.place("signal", (x0 + 1, z0 + 3, cx - 3, z1 - 2), f2 + 1);
    k.room("office", (cx + 7, z0 + 3, x1 - 1, z1 - 2), f2 + 1, y1);
    for (x, y) in [(cx - 8, f2 + 8), (cx + 9, f2 + 8), (cx + 2, f2 + 8)] {
        k.put(x, y, z1 - 5, st(LAMP_WARM, shape::CEIL));
    }
    k.word("LIVE", cx, 1, 3, N, KEEP);
    k.prop(p::BENCH, 5.5, 1.0, 2.0, 0.0);
    k.prop(p::BICYCLE, w as f32 - 6.0, 1.0, 2.0, 0.0);
    k.prop(p::BICYCLE, w as f32 - 4.8, 1.0, 2.0, 0.0);
    k.sign(cx - 3, 4, lobby.1 - 1, N);
    k.entry(cx, 0);
    k.storeys = 3;
    k.far([x0, y0, z0], [x1 + 1, y1 + 1, z1 + 1], 0.0, wood, wood, false);
    k.far([sx0, y0 + 4, z0 - 1], [sx0 + 18, y1 - 1, z0], 0.0, LED_BLUE, wood, false);
    k.far([lobby.0, 0, lobby.1], [lobby.2 + 1, y0, lobby.3 + 1], 0.0, GLASS, wood, true);
}

/// Everything drawn so far, turned so that what looked east looks at the street. (Movers are put in afterwards.)
fn turned_east(k: &mut Work) {
    let s = Stand { x: 0, y: 0, z: 0, rot: 3, w: k.w, d: k.d };
    let mut c = Canvas::new(k.d, k.w, k.c.h, k.c.below);
    for y in -k.c.below..k.c.h {
        for z in 0..k.d {
            for x in 0..k.w {
                let (a, b) = s.cell(x, z);
                c.put(a, y, b, rotate(k.c.get(x, y, z), 3));
            }
        }
    }
    for mut q in std::mem::take(&mut k.c.props) {
        (q.pos[0], q.pos[2]) = s.point(q.pos[0], q.pos[2]);
        q.yaw = s.yaw(q.yaw);
        c.props.push(q);
    }
    for mut m in std::mem::take(&mut k.c.marks) {
        (m.at.0, m.at.2) = s.cell(m.at.0, m.at.2);
        m.dir = s.dir(m.dir);
        c.marks.push(m);
    }
    for mut r in std::mem::take(&mut k.c.rooms) {
        let ((a0, b0), (a1, b1)) = (s.cell(r.x0, r.z0), s.cell(r.x1, r.z1));
        (r.x0, r.z0, r.x1, r.z1) = (a0.min(a1), b0.min(b1), a0.max(a1), b0.max(b1));
        c.rooms.push(r);
    }
    k.c = c;
    std::mem::swap(&mut k.w, &mut k.d);
}

fn two_hands(k: &mut Work) {
    // (drawn from the side of the fingertips, and turned at the end: what one sees from the street is the back of a hand)
    std::mem::swap(&mut k.w, &mut k.d);
    k.sheet(50, 4);
    let (w, d, cx) = (k.w, k.d, 16);
    let skin = k.pick(&[CONCRETE_WHITE, TRAVERTINE, CLAD_WHITE]);
    let suit = k.pick(&[STEEL_DARK, CLAD_BLACK, CLAD_BLUE]);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x - cx).abs() < 3 && z < 12 { TERRAZZO } else if (x + z) % 2 == 0 { PAVER } else { CONCRETE });
    let mid = cx as f32 + 0.5;
    // two hands put together, sixteen storeys of concrete, and room for four hundred between the palms
    let inner = |y: f32| 8.9 - 0.09 * y + 0.9 * (y / 20.0 * std::f32::consts::PI).sin().max(0.0); // how far the middle of a palm is from the middle of the nave
    // (where each finger starts, where its tip is, how high, and how thick)
    let fingers = [(13.2f32, 11.2f32, 34.0f32, 2.0f32), (17.6, 17.0, 38.6, 2.15), (22.0, 22.8, 36.8, 2.1), (26.2, 28.4, 31.0, 1.85)];
    let lean = |y: f32, tip: f32| { let t = ((y - 19.0) / (tip - 19.0)).clamp(0.0, 1.0); inner(19.0) + (1.9 - inner(19.0)) * (0.35 * t + 0.65 * t * t) };
    let hand = |q: Vec3| {
        let x = (q.x - mid).abs();
        let mut s = f32::MAX;
        // the palm, narrower at the wrist
        if q.y < 18.6 {
            let wide = 6.4 + 3.4 * ((q.y - 2.0) / 7.0).clamp(0.0, 1.0);
            let (a, b) = ((x - inner(q.y)).abs() - 0.7, (q.z - 19.6).abs() - (wide - 0.8));
            s = s.min(a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - 0.8);
        }
        for (z0, z1, tip, r) in fingers {
            let mut last = v(inner(17.0), 17.0, z0);
            for i in 1..=7 {
                let t = i as f32 / 7.0;
                let y = 17.0 + (tip - 17.0) * t;
                let next = v(lean(y, tip), y, z0 + (z1 - z0) * t);
                s = s.min(pipe(v(x, q.y, q.z), last, next, r, r - 0.05));
                last = next;
            }
        }
        // the thumb lies along the front of it
        for (a, b, r0, r1) in [(v(8.4, 7.0, 11.0), v(7.4, 13.0, 7.6), 2.5, 2.2), (v(7.4, 13.0, 7.6), v(4.4, 18.6, 6.2), 2.2, 1.9), (v(4.4, 18.6, 6.2), v(1.9, 22.6, 6.4), 1.9, 1.4)] {
            s = s.min(pipe(v(x, q.y, q.z), a, b, r0, r1));
        }
        s
    };
    k.carve(v(0.0, 1.0, 2.0), v(w as f32, 41.0, 33.0), |q| hand(q) <= 0.0, |q| {
        // nails, cut short, and two joints to a finger
        let x = (q.x - mid).abs();
        for (z0, z1, tip, r) in fingers {
            let z = z0 + (z1 - z0) * ((q.y - 17.0) / (tip - 17.0)).clamp(0.0, 1.0);
            if q.y > 18.0 && (q.z - z).abs() <= r + 0.3 {
                if q.y > tip - 3.6 && q.y < tip - 0.4 && (q.z - z).abs() < 1.1 && x > lean(q.y, tip) + 0.5 {
                    return ASHLAR_ROSE;
                }
                if [0.36f32, 0.68].iter().any(|t| (q.y - 17.0 - (tip - 17.0) * t).abs() < 0.5) {
                    return CONCRETE;
                }
            }
        }
        skin
    });
    // glass where the fingers do not quite meet, and at both ends
    k.carve(v(0.0, 18.0, 10.0), v(w as f32, 34.0, 29.0), |q| {
        let x = (q.x - mid).abs();
        hand(q) > 0.0 && (12.0..27.4).contains(&q.z) && q.y < 32.0 && (x - lean(q.y, 36.0) + 1.2).abs() < 0.62
    }, |q| if (q.y as i32) % 6 == 0 { STEEL_DARK } else { GLASS_DARK });
    for z in [11, 28] {
        for x in cx - 9..=cx + 9 {
            for y in 1..=30 {
                let q = v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5);
                let half = if y < 19 { inner(q.y) } else { lean(q.y, 36.0) };
                if (q.x - mid).abs() < half && k.free(x, y, z) {
                    let u = (x - cx).abs();
                    let cross = z == 28 && (u == 0 && (6..=21).contains(&y) || u <= 4 && (16..=17).contains(&y));
                    k.put(x, y, z, if cross { LAMP } else if u % 4 == 3 || y % 6 == 0 { STEEL } else if z == 28 { GLASS_BLUE } else { GLASS });
                }
            }
        }
    }
    // the nave
    for z in 12..=27 {
        for x in cx - 9..=cx + 9 {
            let q = v(x as f32 + 0.5, 1.5, z as f32 + 0.5);
            if (q.x - mid).abs() < inner(1.5) {
                k.put(x, 0, z, if (x - cx).abs() < 2 { CARPET_GREY } else { TERRAZZO });
            }
        }
    }
    for (n, z) in (14..=20).step_by(2).enumerate() {
        for s in [-1.0f32, 1.0] {
            k.prop(p::PEW, mid + s * 4.0, 1.0, z as f32 + 0.5, 2.0);
        }
        let _ = n;
    }
    k.fill((cx - 4, 1, 24), (cx + 4, 1, 27), TERRAZZO);
    for x in cx - 4..=cx + 4 {
        k.put(x, 1, 23, st(TERRAZZO, shape::STAIR + S as u16));
    }

    k.bench(ST_ALTAR, cx, 2, 26, N);
    k.bench(ST_LECTERN, cx + 3, 2, 25, N);
    k.bench(ST_STAGE, cx - 3, 2, 26, N);
    k.prop(p::DRUM, mid - 4.0, 2.0, 27.0, 0.0);
    k.prop(p::SPEAKER, mid + 4.2, 2.0, 27.0, 0.0);
    k.focus(cx, 2, 24, N);
    k.place("chapel", (cx - 5, 12, cx + 5, 27), 1);
    // whatever it is they are holding, it is warm
    k.ball(v(mid, 32.0, 19.6), v(1.4, 1.6, 2.6), EMBER);
    for i in 0..4 {
        k.put(cx, 27 - i * 5, 14 + i * 4, LAMP_WARM);
        k.post(cx, 14 + i * 4, 28 - i * 5, 31, st(CABLES, shape::THIN));
    }
    // cuffs: the vestry in one, and in the other they will sell you a smaller pair
    for (s, kind) in [(-1i32, "study"), (1, "gift")] {
        let (lo, hi) = if s < 0 { (cx - 13, cx - 7) } else { (cx + 7, cx + 13) };
        for z in 12..=28 {
            for x in lo..=hi {
                let edge = x == lo || x == hi || z == 12 || z == 28;
                k.put(x, 0, z, if edge { suit } else { CARPET_GREY });
                for y in 1..=5 {
                    k.put(x, y, z, if y == 5 || y == 4 { if edge { CLAD_WHITE } else if y == 5 { suit } else { AIR } } else if edge { suit } else { AIR });
                }
            }
        }
        let out_x = if s < 0 { lo } else { hi };
        k.fill((out_x, 2, 19), (out_x, 3, 21), GLASS);
        k.fill((out_x, 2, 24), (out_x, 3, 26), GLASS);
        k.fill((out_x, 2, 14), (out_x, 3, 16), GLASS);
        k.put(out_x + s, 2, 18, GILT);
        k.put(out_x + s, 3, 18, st(GILT, shape::SLAB));
        let door = if s < 0 { hi } else { lo };
        k.hollow((door, 23, door, 23), 1, 2);
        k.door(door, 1, 23, if s < 0 { E } else { W }, DOOR_WHITE);
        for x in if s < 0 { hi + 1..=hi + 2 } else { lo - 2..=lo - 1 } {
            if (x - cx).abs() > 4 {
                k.hollow((x, 23, x, 23), 1, 3);
            }
        }
        if kind == "study" {
            k.room("study", (lo + 1, 13, hi - 1, 27), 1, 5);
        } else {
            k.bench(ST_REGISTER, cx + 9, 1, 24, W);
            k.bench(ST_COUNTER, cx + 9, 1, 14, S);
            for i in 0..4 {
                k.prop([p::BUST, p::GOODS, p::CANDLES, p::BUST][i], cx as f32 + 12.2, 1.0, 14.6 + i as f32 * 3.4, 3.0);
            }
            k.place("general", (lo + 1, 13, hi - 1, 27), 1);
        }
        k.put((lo + hi) / 2, 4, 20, st(LAMP_WARM, shape::CEIL));
    }
    // up the side of the nave to a loft for the choir
    k.flight((cx - 6, 1, 13), S, 9, 1, STEEL, STEEL);
    for z in 22..=27 {
        for x in cx - 7..=cx + 7 {
            if (x as f32 + 0.5 - mid).abs() < inner(10.0) - 1.2 && (z >= 25 || x < cx - 3) {
                k.put(x, 9, z, if z == 25 { STEEL } else { BIRCH });
                k.fill((x, 10, z), (x, 12, z), AIR);
            }
        }
    }
    k.verge((cx - 8, 13, cx + 8, 27), 10, GLASS);
    for x in [cx - 3, cx + 1, cx + 4] {
        k.prop(p::BENCH, x as f32 + 0.5, 10.0, 26.6, 0.0);
    }
    k.bench(ST_STAGE, cx - 5, 10, 26, N);
    // the way in from the street is through the cuff, and through the shop
    let (hi, front) = (cx + 13, w - 1);
    for z in 18..=22 {
        for x in hi + 1..=front {
            k.put(x, 0, z, if (x + z) % 2 == 0 { TERRAZZO } else { suit });
        }
        k.fill((hi, 1, z), (hi, 4, z), if z == 18 || z == 22 { GILT } else { CLAD_WHITE });
        k.put(hi + 1, 4, z, st(GILT, shape::SLAB_TOP));
    }
    for z in 19..=21 {
        k.door(hi, 1, z, E, DOOR_GLASS);
        k.put(hi, 3, z, GLASS);
    }
    for z in [14, 26] {
        k.put(hi + 1, 3, z, GILT);
        k.put(hi + 2, 3, z, st(GILT, shape::SLAB));
    }
    for z in [6.0f32, 12.0, 28.0, 33.0] {
        k.prop(if z > 11.0 && z < 29.0 { p::STREET_LAMP } else { p::BENCH }, front as f32 - 1.0, 1.0, z, 1.0);
    }
    for (x, z) in [(front - 3, 3), (front - 3, d - 4), (2, 3), (2, d - 4)] {
        k.put(x, 0, z, GRASS);
        k.tree(Tree::Birch, x, 1, z);
    }
    // the other way in, between the thumbs, is for the choir
    k.hollow((cx - 1, 10, cx + 1, 11), 1, 4);
    for x in cx - 1..=cx + 1 {
        k.door(x, 1, 11, N, DOOR_GLASS);
        k.put(x, 3, 11, GLASS);
        k.put(x, 4, 11, STEEL);
    }
    k.sign(hi + 1, 3, 24, E);
    k.entry(front, 20);
    turned_east(k);
    // a ring of light over the tips, which turns. The electricity is paid for by subscription
    let (hx, hz) = (20.1f32, front as f32 + 0.5 - cx as f32);
    let mut b: Vec<([i16; 3], State)> = vec![];
    for x in -7..=7i16 {
        for z in -7..=7i16 {
            let q = (x as f32).hypot(z as f32);
            if (5.6..6.6).contains(&q) {
                b.push(([x, 0, z], if (x + z) % 3 == 0 { LAMP_WARM } else { LAMP }));
            }
        }
    }
    k.mover(v(hx, 43.5, hz), Motion::Spin { axis: 1, rate: 0.03 }, b);
    k.storeys = 2;
    k.far([10, 0, front - cx - 11], [30, 20, front - cx + 12], 0.0, skin, skin, false);
    k.far([11, 20, front - cx - 8], [29, 38, front - cx + 9], 0.3, skin, ASHLAR_ROSE, false);
}

fn donor_centre(k: &mut Work) {
    k.sheet(40, 12);
    let (w, d, cx) = (k.w, k.d, k.w / 2);
    let (z0, cz) = (4, 14);
    let mid = v(cx as f32 + 0.5, 0.0, cz as f32 + 0.5);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x + z) % 2 == 0 { PAVER } else { CONCRETE });
    // what is given here has to go somewhere. The house is a heart, up to its waist in the ground: two chambers one can
    // walk about in, and two over them that beat
    let rooms = [(v(-2.6, 2.6, 0.0), v(8.3, 7.0, 10.0)), (v(4.2, 2.2, -1.0), v(6.8, 6.0, 8.8))];
    let heart = |q: Vec3, less: f32| rooms.iter().any(|(c, r)| ((q - mid - *c) / (*r - less)).length() <= 1.0);
    // (arteries: one down the crease in the middle, and what branches off it)
    let vein = |q: Vec3| {
        let (x, y) = (q.x - mid.x - 1.4, q.y);
        x.abs() < 0.55 || [8.0f32, 5.5].iter().any(|top| y < *top && (x.abs() - (top - y) * 1.5).abs() < 0.8 && x.abs() > 0.5)
    };
    let pane = |q: Vec3| {
        let up = q.y - 3.5;
        [-4.5f32, 1.0, 6.0].iter().any(|z| (q.x - mid.x).abs() > 6.0 && (q.z - mid.z - z).hypot(up) < 1.6) || [-6.0f32, 6.5].iter().any(|x| q.z < mid.z - 4.0 && (q.x - mid.x - x).hypot(up) < 1.6)
    };
    let (lo, hi) = (v(0.0, 0.0, 0.0), v(w as f32, 11.0, d as f32));
    k.carve(lo, hi, |q| heart(q, 0.0), |q| {
        if heart(q, 1.05) {
            return if q.y > 1.0 { AIR } else if (q.x as i32 + q.z as i32) % 2 == 0 { TILE_WHITE } else { CLAD_WHITE };
        }
        let grain = (q.x * 0.6 + q.y * 1.3 - q.z * 0.45).rem_euclid(4.0);
        if pane(q) { GLASS } else if vein(q) { GLAZED_OXBLOOD } else if grain < 1.0 { RED_LACQUER } else { CLAD_RED }
    });
    for (x, y, z, far) in [(7.2f32, 6.4f32, 3.6f32, 0.45), (-7.4, 7.0, 4.0, 0.6)] {
        let mut b = vec![];
        for (a, h, c) in (-4..=4i16).flat_map(|a| (-4..=4i16).flat_map(move |h| (-5..=5i16).map(move |c| (a, h, c)))) {
            let q = v(a as f32 / 3.3, h as f32 / 3.2, c as f32 / 4.3).length();
            if q <= 1.0 && q > 0.62 {
                b.push(([a, h, c], if (a + h * 2 + c).rem_euclid(5) == 0 { CLAD_RED } else { RED_LACQUER }));
            }
        }
        k.mover(mid + v(x, y, z), Motion::Slide { axis: 1, far, every: 1.1, rest: 0.16, late: x * 0.01 }, b);
    }
    // the pipes, cut off clean. The great one goes over the back and into the ground, like a root
    let at = |x: f32, y: f32, z: f32| mid + v(x, y, z);
    k.curve(&[(at(-2.6, 7.0, 3.4), 1.9), (at(-2.8, 11.4, 5.0), 1.8), (at(-4.8, 14.0, 6.8), 1.7), (at(-7.0, 12.4, 8.4), 1.6), (at(-7.6, 7.0, 9.6), 1.5), (at(-7.6, -1.0, 10.0), 1.4)], CLAD_RED);
    k.curve(&[(at(4.8, 6.4, -0.6), 1.9), (at(5.6, 10.0, 0.6), 1.7), (at(7.6, 12.6, 2.0), 1.6)], CLAD_BLUE);
    for (foot, tip, r, m) in [(at(-3.4, 13.0, 5.8), at(-2.8, 16.6, 6.2), 0.9, CLAD_RED), (at(-5.2, 13.6, 7.0), at(-5.6, 17.4, 7.8), 0.8, CLAD_RED), (at(6.2, 11.0, 1.0), at(4.2, 14.0, 2.4), 1.0, CLAD_BLUE)] {
        k.limb(foot, tip, r, r, m);
        k.ball(tip, v(0.6, 0.8, 0.6), GLAZED_OXBLOOD);
    }
    k.ball(at(8.2, 13.4, 2.4), v(0.9, 0.9, 0.9), GLAZED_OXBLOOD);
    k.limb(at(0.0, 7.6, 0.0), at(0.0, 9.0, 0.0), 2.4, 2.1, CLAD_BLUE);
    // the stand, and what hangs from it. It is full every morning
    let (px, pz) = (1, d - 4);
    k.post(px, pz, 1, 34, STEEL);
    for (a, b) in [(0, 0), (-1, 0), (1, 0), (0, 1), (0, -1)] {
        k.put(px + a, 1, pz + b, STEEL_DARK);
    }
    k.limb(v(px as f32 + 0.5, 34.5, pz as f32 + 0.5), v(cx as f32 + 0.5, 36.0, cz as f32 + 0.5), 0.8, 0.6, STEEL);
    k.post(cx, cz, 33, 35, st(STEEL, shape::POST));
    k.put(cx + 1, 33, cz, st(STEEL, shape::BEAM_X));
    let (c, level) = (v(cx as f32 + 0.5, 24.0, cz as f32 + 0.5), 27.0 + k.r.f32() * 3.0);
    let bag = |q: Vec3, less: f32| {
        let (a, b, t) = ((q.x - c.x).abs() / (6.6 - less), (q.y - c.y).abs() / (8.8 - less), (q.z - c.z).abs() / (2.9 - less));
        a.powf(3.4) + b.powf(3.4) + t.powf(2.6) <= 1.0
    };
    let (lo, hi) = (c - v(8.0, 10.0, 4.0), c + v(8.0, 10.0, 4.0));
    k.carve(lo, hi, |q| bag(q, 0.0), |q| if bag(q, 0.95) { if q.y < level { GLAZED_OXBLOOD } else { AIR } } else if q.y < level - 0.5 && (q.x - c.x).abs() < 6.0 { if (q.y as i32 + q.x as i32) % 7 == 0 { CLAD_RED } else { GLAZED_OXBLOOD } } else { GLASS });
    k.fill((cx - 3, 32, cz), (cx + 3, 33, cz), CLAD_WHITE);
    k.put(cx, 33, cz, STEEL);
    // whose it is, and that it is the right kind
    for x in cx - 4..=cx + 4 {
        for y in 20..=27 {
            for z in cz - 4..=cz {
                if bag(v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5), 0.0) {
                    k.put(x, y, z, if (x - cx).abs() == 4 || y == 20 || y == 27 { CLAD_WHITE } else { LAMP });
                    break;
                }
            }
        }
    }
    let kind = ["O+", "A+", "B+"][k.r.below(3)];
    k.word(kind, cx, 21, cz - 3, N, CLAD_RED);
    // the line down from it into the house, through the house, and further down than the house goes
    for y in -10..=15 {
        let chamber = (10..=13).contains(&y);
        if chamber {
            k.ring(cx as f32, cz as f32, 1.0, 1.4, y, GLASS);
        }
        k.put(cx, y, cz, if chamber { if y == 10 { GLAZED_OXBLOOD } else { AIR } } else { st(GLAZED_OXBLOOD, shape::POST) });
    }
    for y in [9, 14] {
        k.disc(cx as f32, cz as f32, 1.0, y, STEEL);
    }
    k.mover(v(cx as f32 + 0.5, 13.4, cz as f32 + 0.5), Motion::Slide { axis: 4, far: 2.6, every: 1.8, rest: 0.0, late: 0.0 }, vec![([0, 0, 0], st(CLAD_RED, shape::THIN))]);
    for y in 1..8 {
        k.ring(cx as f32, cz as f32, 1.0, 1.7, y, st(GLASS, shape::PANE));
    }
    k.fill((cx, 1, cz), (cx, 8, cz), st(GLAZED_OXBLOOD, shape::POST));
    // chairs in a ring round it, each with its own line. One gets tea afterwards, and a biscuit
    for i in 0..8 {
        let a = (i as f32 + 0.5) / 8.0;
        let (x, z) = out(cx as f32 + 0.5, cz as f32 + 0.5, a, 4.6);
        k.prop(p::ARMCHAIR, x, 1.0, z, (a + 0.5) * 4.0);
        // (the fourth on his other hand: there is a stair behind him)
        let (x, z) = out(cx as f32 + 0.5, cz as f32 + 0.5, a + if i == 3 { -0.045 } else { 0.045 }, 5.0);
        k.prop(p::IV_STAND, x, 1.0, z, a * 4.0);
    }
    k.prop(p::DUMMY, cx as f32 + 5.0, 1.0, cz as f32 - 1.0, 3.0);
    k.bench(ST_SURGERY, cx - 7, 1, cz, E);
    k.bench(ST_APOTHECARY, cx - 7, 1, cz + 4, E);
    k.bench(ST_DESK, cx + 3, 1, z0 + 3, N);
    k.bench(ST_REGISTER, cx + 4, 1, z0 + 3, N);
    k.prop(p::BENCH, cx as f32 - 5.4, 1.0, z0 as f32 + 3.4, 2.0);
    k.laid(p::TABLE, cx as f32 + 6.5, 1.0, cz as f32 + 5.5, 0.0, p::CHAIR, &[N, W], &[p::TEACUP, p::PASTRY]);
    k.prop(p::FRIDGE, cx as f32 - 4.0, 1.0, cz as f32 + 8.0, 0.0);
    k.prop(p::CLINIC_SIGN, cx as f32 - 5.4, 1.0, 1.2, 0.0);
    for (x, z) in [(cx - 5, cz - 5), (cx + 5, cz - 5), (cx - 5, cz + 5), (cx + 5, cz + 5)] {
        // (as high as the vault is there)
        if let Some(y) = (4..12).find(|y| !k.free(x, *y, z)) {
            k.hang(x, y - 1, z, 2, LAMP);
        }
    }
    k.place("ward", (cx - 7, cz - 5, cx + 7, cz + 5), 1);
    // below, the cold room
    k.fill((cx - 7, -10, cz - 5), (cx + 7, -1, cz + 7), CONCRETE_WHITE);
    k.hollow((cx - 6, cz - 4, cx + 6, cz + 6), -8, -4);
    k.floor((cx - 6, cz - 4, cx + 6, cz + 6), -9, |x, z| if (x + z) % 2 == 0 { TILE_WHITE } else { TILE_TEAL });
    k.fill((cx, -8, cz), (cx, -1, cz), st(GLAZED_OXBLOOD, shape::POST));
    k.flight((cx + 6, -8, cz + 5), W, 9, 1, CONCRETE_WHITE, CONCRETE_WHITE);
    k.verge((cx - 4, cz + 3, cx + 7, cz + 7), 1, STEEL);
    for i in 0..4 {
        let x = cx - 5 + i * 3 + (i > 1) as i32;
        k.fill((x, -8, cz - 4), (x + 1, -6, cz - 4), GLAZED_OXBLOOD);
        k.fill((x, -5, cz - 4), (x + 1, -5, cz - 4), STEEL);
    }
    k.prop(p::SPECIMEN, cx as f32 + 5.6, -8.0, cz as f32 - 1.0, 3.0);
    k.prop(p::STRETCHER, cx as f32 - 4.4, -8.0, cz as f32 + 1.0, 0.0);
    k.prop(p::TAG_BIN, cx as f32 + 5.6, -8.0, cz as f32 + 1.4, 3.0);
    k.bench(ST_LAB, cx - 5, -8, cz + 4, N);
    k.put(cx - 3, -4, cz, st(LAMP, shape::SLAB_TOP));
    k.put(cx + 3, -4, cz + 1, st(LAMP, shape::SLAB_TOP));
    k.place("cellar", (cx - 6, cz - 3, cx + 6, cz + 3), -8);
    // the way in is one more pipe, a white one, like something one would not mind being handed
    k.carve(v(cx as f32 - 4.0, 1.0, 2.0), v(cx as f32 + 5.0, 8.0, z0 as f32 + 4.0), |q| {
        let r = (q.x - mid.x).hypot(q.y - 2.4);
        q.z > 2.0 && q.z < z0 as f32 + 4.0 && r <= if q.z < 3.0 { 4.4 } else { 3.9 } && !heart(q, 1.05)
    }, |q| if q.z < 3.0 && (q.x - mid.x).hypot(q.y - 2.4) > 3.5 { CLAD_RED } else { CLAD_WHITE });
    for (y, half) in [(1, 2), (2, 2), (3, 2), (4, 1)] {
        k.fill((cx - half, y, 2), (cx + half, y, z0 - 1), AIR);
    }
    k.hollow((cx - 1, z0, cx + 1, z0 + 4), 1, 3);
    for x in cx - 1..=cx + 1 {
        k.door(x, 1, z0, N, DOOR_GLASS);
        k.put(x, 3, z0, GLASS);
        k.put(x, 3, z0 + 2, st(LAMP, shape::SLAB_TOP));
    }
    for (a, b) in [(0, 0), (-1, 0), (1, 0), (0, 1), (0, -1)] {
        k.put(cx + a, 9 + b, z0, CLAD_WHITE);
        k.put(cx + a, 9 + b, z0 - 1, st(LAMP, shape::PANEL + S as u16));
    }
    for t in 0..5 {
        k.prop(p::ROPE_POST, cx as f32 + 3.0 + t as f32 * 1.4, 1.0, 1.6, 0.0);
    }
    k.prop(p::BENCH, cx as f32 - 6.0, 1.0, 2.0, 0.0);
    k.put(cx, 7, z0, CLAD_WHITE);
    k.sign(cx, 5, 1, N);
    k.entry(cx, 0);
    k.far([1, 0, z0], [w - 1, 9, d - 3], 0.35, CLAD_RED, RED_LACQUER, false);
    k.far([cx - 6, 15, cz - 3], [cx + 7, 33, cz + 4], 0.0, GLAZED_OXBLOOD, GLASS, false);
    k.far([px, 0, pz], [px + 1, 35, pz + 1], 0.0, STEEL, STEEL, false);
}

fn crematorium(k: &mut Work) {
    k.sheet(52, 4);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (15, 23);
    let (fx, fz) = (cx as f32, cz as f32);
    let (plate, wax) = [(CLAD_BLUE, CONCRETE_WHITE), (GLAZED_GREEN, CONCRETE_WHITE), (STEEL, SNOW), (GILT, CONCRETE_WHITE)][k.r.below(4)];
    let q = |x: i32, z: i32| ((x - cx) as f32).hypot((z - cz) as f32);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if z < 10 && (x - cx).abs() < 12 { TERRAZZO } else if (x + z) % 3 == 0 { GRAVEL } else { PAVER });
    // a candlestick to be carried up to bed with, for somebody very much larger
    for y in 0..=6 {
        k.disc(fx, fz, 12.6, y, if y == 0 { TILE_SLATE } else if y == 6 { plate } else { AIR });
        k.ring(fx, fz, 11.6, 12.6, y, if y < 2 { CONCRETE_DARK } else { plate });
    }
    for (y, r0, r1) in [(6, 12.0f32, 13.6f32), (7, 13.0, 14.4), (8, 13.8, 14.8)] {
        k.ring(fx, fz, r0, r1, y, plate);
    }
    k.ring(fx, fz, 13.8, 14.8, 9, st(plate, shape::SLAB));
    // its ring, to put a finger through
    let grip = v(fx + 17.0, 5.0, fz + 0.5);
    k.carve(v(fx + 11.0, 0.0, fz - 2.0), v(w as f32, 12.0, fz + 3.0), |p0| { let t = p0 - grip; let r = t.x.hypot(t.y); (r - 3.6).hypot(t.z) <= 1.05 }, |_| plate);
    k.limb(v(fx + 12.0, 8.0, fz + 0.5), v(fx + 16.0, 8.8, fz + 0.5), 0.8, 0.8, plate);
    // the candle is the flue. It is lit every morning at eight, and has not yet burnt down
    let (r, top) = (4.6f32, 33);
    for y in 7..=top {
        k.ring(fx, fz, r - 1.0, r, y, wax);
        k.disc(fx, fz, r - 1.0, y, AIR);
    }
    for i in 0..9 {
        // drips, one of which reached the plate
        let a = i as f32 / 9.0 + k.r.f32() * 0.06;
        let (x, z) = out(fx + 0.5, fz + 0.5, a, r + 0.3);
        let low = if i == 3 { 7.0 } else { top as f32 - 5.0 - k.r.f32() * 13.0 };
        k.limb(v(x, top as f32 + 0.5, z), v(x, low, z), 0.75, 0.95, wax);
        k.ball(v(x, low, z), Vec3::splat(1.15), wax);
    }
    k.ball(v(fx + 0.5, 7.4, fz + 0.5), v(8.2, 1.3, 7.6), wax);
    for y in 7..=11 {
        k.disc(fx, fz, r - 1.0, y, AIR);
    }
    k.ring(fx, fz, r - 1.0, r + 0.6, top + 1, wax);
    let flame = |k: &mut Work, m: Motion, r: f32, h: f32, y: f32, hot: Id| {
        let mut b: Vec<([i16; 3], State)> = vec![];
        for y in 0..h as i16 {
            let t = y as f32 / h;
            let wide = r * (1.0 - (2.4 * t - 0.75).powi(2)).max(0.0).sqrt().max(if t > 0.65 { (1.0 - t) * 1.4 } else { 0.0 });
            for x in -4..=4i16 {
                for z in -4..=4i16 {
                    let q = (x as f32).hypot(z as f32);
                    if q <= wide && (q > wide - 1.2 || y == 0) {
                        b.push(([x, y, z], hot));
                    }
                }
            }
        }
        k.mover(v(fx + 0.5, y, fz + 0.5), m, b);
    };
    flame(k, Motion::Swing { axis: 2, far: 0.07, every: 2.3, late: 0.0 }, 2.9, 11.0, top as f32 + 4.0, EMBER);
    flame(k, Motion::Swing { axis: 0, far: 0.05, every: 1.7, late: 0.3 }, 1.7, 7.0, top as f32 + 4.5, LAMP);
    k.post(cx, cz, top + 1, top + 4, CLAD_BLACK);
    k.smoke(cx, top + 16, cz);
    // round the flue a stair, to a place under the flame where one can stand and be warm
    let look = 28;
    k.ring(fx, fz, r - 1.0, 7.2, look, GRATE);
    for y in 1..=5 {
        k.ring(fx, fz, r - 1.0, r, y, BOARD_CONCRETE);
        k.disc(fx, fz, r - 1.0, y, AIR);
    }
    k.snail((fx, fz), (1.8, 3.0), (0, look), 0.25, 8.0, STEEL, STEEL_DARK);
    for y in 1..=top + 1 {
        k.disc(fx, fz, 1.0, y, if y % 7 == 0 { STEEL } else { CONCRETE_DARK });
    }
    for a in [0.0f32, 0.25, 0.5, 0.75] {
        let (dx, dz) = out(0.0, 0.0, a, 1.0);
        for (y0, y1) in if a == 0.25 { vec![(1, 3), (look + 1, look + 3)] } else { vec![(look + 1, look + 3)] } {
            for t in 3..=5 {
                let (x, z) = (cx + (dx * t as f32).round() as i32, cz + (dz * t as f32).round() as i32);
                k.fill((x, y0, z), (x, y1, z), AIR);
            }
        }
    }
    for y in (10..look).step_by(6) {
        k.put(cx + 4, y, cz + 1, st(LAMP_WARM, shape::CUBE));
        k.put(cx - 4, y + 3, cz, GLASS_AMBER);
    }
    k.verge((cx - 8, cz - 8, cx + 8, cz + 8), look + 1, STEEL_DARK);
    k.about(fx, fz, 6.4, 8, 0.0, |c, x, z, _| c.put(x, look - 1, z, st(LAMP_WARM, shape::SLAB_TOP)));
    for (a, i) in [(0.0f32, 0), (0.5, 1)] {
        let (x, z) = out(fx + 0.5, fz + 0.5, a, 6.6);
        k.prop([p::BENCH, p::TELESCOPE][i], x, look as f32 + 1.0, z, (a + 0.5) * 4.0);
    }
    // on the ground floor everybody has a shelf. There are eleven thousand of them, and a light in each that is paid for
    for z in cz - 12..=cz + 12 {
        for x in cx - 12..=cx + 12 {
            let r = q(x, z);
            if !(10.7..11.7).contains(&r) {
                continue;
            }
            let a = (((x - cx) as f32).atan2(-(z - cz) as f32) / TAU).rem_euclid(1.0);
            if a.min(1.0 - a) < 0.07 {
                continue;
            }
            for y in 1..=5 {
                let n = ((a * 80.0) as i32 * 7 + y * 3) % 11;
                k.put(x, y, z, if y == 1 || y == 5 { STEEL_DARK } else if n < 2 { CLAD_BLACK } else if n < 7 { st(LAMP_WARM, shape::CUBE) } else { GLASS_FROST });
            }
        }
    }
    // benches, a curtain, and a belt that goes through it
    let belt = cz + 7;
    for x in cx - 8..=cx + 8 {
        if q(x, belt) < 10.6 {
            k.put(x, 1, belt, st(CLAD_BLACK, shape::SLAB));
            k.put(x, 1, belt + 1, st(CLAD_BLACK, shape::SLAB));
        }
    }
    for y in 1..=5 {
        k.fill((cx + 3, y, belt - 1), (cx + 3, y, belt + 3), if y < 4 { DAMASK_RED } else { CLAD_BLACK });
        k.fill((cx + 3, y, belt), (cx + 3, y, belt + 1), if y < 4 { st(DAMASK_RED, shape::PANE) } else { CLAD_BLACK });
        k.fill((cx - 4, y, belt - 1), (cx - 4, y, belt + 3), if y < 4 { DAMASK_RED } else { CLAD_BLACK });
        k.fill((cx - 4, y, belt), (cx - 4, y, belt + 1), if y < 4 { st(DAMASK_RED, shape::PANE) } else { CLAD_BLACK });
    }
    k.carry(v(cx as f32 - 1.6, 1.5, belt as f32 + 1.0), Motion::Slide { axis: 0, far: 4.2, every: 33.0, rest: 0.1, late: 0.0 }, vec![([0, 0, 0], st(GILT, shape::CARPET))], &[(p::COFFIN, [0.0, 0.05, 0.0], 1.0), (p::VASE, [0.0, 0.8, 0.0], 0.0)]);
    k.prop(p::PEW, cx as f32 + 0.5, 1.0, cz as f32 + 5.6, 2.0);
    k.bench(ST_LEVER, cx - 6, 1, belt - 1, S);
    k.bench(ST_DESK, cx - 6, 1, cz - 4, E);
    k.bench(ST_REGISTER, cx + 6, 1, cz - 4, W);
    k.bench(ST_LECTERN, cx + 2, 1, cz + 9, N);
    k.prop(p::VENDING, cx as f32 - 7.0, 1.0, cz as f32 + 1.0, 1.0);
    k.prop(p::VASE, cx as f32 + 7.6, 1.0, cz as f32 + 1.0, 0.0);
    k.prop(p::BENCH, cx as f32 - 7.4, 1.0, cz as f32 + 3.6, 1.0);
    k.prop(p::BENCH, cx as f32 + 8.4, 1.0, cz as f32 - 1.0, 3.0);
    for (x, z) in [(cx - 7, cz), (cx + 7, cz), (cx, cz + 6), (cx - 5, cz - 7), (cx + 5, cz - 7)] {
        k.put(x, 5, z, st(LAMP_WARM, shape::SLAB_TOP));
    }
    k.place("crypt", (cx - 9, cz + 4, cx + 9, cz + 9), 1);
    // the queue. It has been laid out for a great many more than come
    for (i, z) in [2, 4, 6, 8].into_iter().enumerate() {
        for x in cx - 10..=cx + 10 {
            let gap = if i % 2 == 0 { x > cx + 7 } else { x < cx - 7 };
            if !gap && !(i == 3 && (x - cx).abs() < 2) {
                k.put(x, 1, z, if (x - cx) % 4 == 0 { st(STEEL, shape::POST) } else { st(STEEL_DARK, shape::PANE) });
            }
        }
    }
    for z in 3..=8 {
        for x in [cx - 11, cx + 11] {
            k.put(x, 1, z, st(STEEL_DARK, shape::PANE));
        }
    }
    k.prop(p::DUMMY, cx as f32 + 4.0, 1.0, 5.5, 2.0);
    k.fill((cx - 1, 1, cz - 14), (cx + 1, 4, cz - 10), AIR);
    for x in cx - 1..=cx + 1 {
        k.put(x, 0, cz - 13, TILE_SLATE);
        k.door(x, 1, cz - 12, N, DOOR_BLACK);
        k.put(x, 3, cz - 12, GLASS_AMBER);
        k.put(x, 4, cz - 12, plate);
    }
    // now serving
    k.fill((cx - 7, 10, cz - 14), (cx + 7, 16, cz - 14), CLAD_BLACK);
    k.fill((cx - 7, 9, cz - 14), (cx - 7, 9, cz - 14), plate);
    k.fill((cx + 7, 9, cz - 14), (cx + 7, 9, cz - 14), plate);
    let n = ["412", "927", "310"][k.r.below(3)];
    k.word(n, cx, 11, cz - 15, N, LAMP_WARM);
    for x in [cx - 9, cx + 9] {
        k.put(x, 0, 11, GRASS);
        k.tree(Tree::Cypress, x, 1, 11);
    }
    for z in [18, 26, 32] {
        k.put(31, 0, z, GRASS);
        k.tree(Tree::Cypress, 31, 1, z);
    }
    k.sign(cx + 3, 4, cz - 13, N);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 13, 0, cz - 13], [cx + 14, 8, cz + 14], 0.0, plate, wax, false);
    k.far([cx - 4, 8, cz - 4], [cx + 5, top + 2, cz + 5], 0.0, wax, wax, false);
    k.far([cx - 2, top + 3, cz - 2], [cx + 3, top + 14, cz + 3], 0.5, EMBER, LAMP, false);
}

fn fish_bowl(k: &mut Work) {
    k.sheet(40, 4);
    let (w, d, cx, cz) = (k.w, k.d, k.w / 2, k.d / 2 + 1);
    let (fx, fz) = (cx as f32, cz as f32);
    let (ball, r) = (v(fx + 0.5, 18.5, fz + 0.5), 13.0f32);
    let (rim, trim) = [(CLAD_WHITE, CLAD_BLUE), (CLAD_WHITE, CLAD_RED), (STEEL, SIDING_YELLOW)][k.r.below(3)];
    let q = |x: i32, z: i32| ((x - cx) as f32).hypot((z - cz) as f32);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if q(x, z) > 16.6 { if (x + z) % 2 == 0 { PAVER } else { TERRAZZO } } else { CONCRETE });
    // below, a drum to stand it in
    let deck = 6;
    for y in 0..=deck {
        k.disc(fx, fz, 15.6, y, if y == 0 { TILE_TEAL } else if y == deck { rim } else { AIR });
        k.ring(fx, fz, 14.6, 15.6, y, if y == deck { trim } else if y < 2 { rim } else { rim });
    }
    for z in 0..d {
        for x in 0..w {
            let a = ((x - cx) as f32).atan2(-(z - cz) as f32) / TAU * 20.0;
            if (14.4..16.0).contains(&q(x, z)) && (a.rem_euclid(1.0) - 0.5).abs() < 0.34 {
                k.fill((x, 2, z), (x, 4, z), GLASS_BLUE);
            }
        }
    }
    // the bowl. It was won at a fair, and has been changed three times for a larger one
    // (only the top of the water is water: from the side it would look as if it were pouring)
    let level = 27;
    k.carve(ball - Vec3::splat(r + 1.0), ball + v(r + 1.0, 11.6, r + 1.0), |p0| (p0 - ball).length() <= r, |p0| {
        if (p0 - ball).length() > r - 1.15 { GLASS } else if p0.y as i32 == level { WATER } else if p0.y < ball.y - 8.6 + (p0.x * 0.7).sin() * 0.7 { if ((p0.x + p0.z) as i32) % 3 == 0 { CLAD_RED } else { SIDING_YELLOW } } else { AIR }
    });
    let top = 30;
    for (y, a) in [(top - 1, 7.0f32), (top, 7.8), (top + 1, 8.8)] {
        k.ring(fx, fz, a - 1.0, a + 0.4, y, if y == top + 1 { rim } else { GLASS });
        k.disc(fx, fz, a - 1.0, y, AIR);
    }
    k.about(fx, fz, 7.4, 14, 0.0, |c, x, z, _| c.put(x, top + 1, z, LAMP));
    k.about(fx, fz, 6.2, 9, 0.02, |c, x, z, _| {
        if let Some(y) = (6..14).rev().find(|y| c.is_solid(x, *y, z)) {
            c.put(x, y, z, LAMP_WARM);
        }
    });
    // the castle in it is from a real street. The weed is not real
    let (hx, hz, y0) = (cx - 3, cz + 2, 10);
    for y in y0..=y0 + 6 {
        for x in -2..=2i32 {
            for z in -2..=2i32 {
                let gate = z == -2 && x == 0 && y < y0 + 3;
                if (x.abs() == 2 || z.abs() == 2) && !gate && !(y == y0 + 6 && (x + z) % 2 != 0) {
                    k.put(hx + x, y, hz + z, if y == y0 + 4 && x == 0 { LAMP_WARM } else { MOSSY_BRICK });
                }
            }
        }
    }
    for i in 0..22 {
        let (x, z) = spot(fx, fz, i as f32 * 0.382, 2.4 + (i as f32).sqrt() * 1.25);
        let m = [GLAZED_GREEN, PLASTER_TEAL, GLAZED_GREEN, CLAD_RED, SIDING_GREEN][i % 5];
        let Some(foot) = (7..13).find(|y| k.c.is_solid(x, *y, z) && k.free(x, y + 1, z)) else { continue };
        for h in 1..=if m == CLAD_RED { 2 } else { 3 + i as i32 % 4 } {
            k.soft(x, foot + h, z, st(m, if h % 2 == 0 { shape::POST } else { shape::THIN }));
        }
    }
    // and what lives in it goes round, and looks out with one side of its head at a time
    let mut b: Vec<([i16; 3], State)> = vec![];
    let (skin, spots) = [(CLAD_RED, CLAD_WHITE), (SIDING_YELLOW, CLAD_RED), (CLAD_WHITE, CLAD_RED)][k.r.below(3)];
    for z in -9..=9i16 {
        for y in -5..=5i16 {
            for x in -3..=3i16 {
                let t = z as f32 / 7.4;
                let fat = (1.0 - t * t).max(0.0).sqrt() * if t > 0.0 { 1.0 } else { 1.0 + t * 0.35 };
                let inside = |m: f32| t.abs() < 1.0 && (x as f32 / (2.7 * fat * m).max(0.01)).hypot(y as f32 / (4.2 * fat * m).max(0.01)) <= 1.0;
                let at = |x: i16| 5 + x;
                if inside(1.0) {
                    if !inside(0.72) {
                        let eye = z == 4 && y == 1;
                        let jaw = z >= 6 && y < 1;
                        let patch = ((x as f32 * 1.3 + z as f32 * 0.8).sin() + (y as f32 * 0.9 + z as f32 * 0.4).cos()) > 0.8;
                        b.push(([at(x), y, z], if eye { BIO_EYE } else if jaw { BIO_TEETH } else if patch { spots } else { skin }));
                    }
                } else if x == 0 && (z < -6 && (y as f32).abs() < (-z as f32 - 5.0) * 1.3 || (-3..=2).contains(&z) && y == 5 || (-1..=0).contains(&z) && y == -5) {
                    b.push(([at(x), y, z], st(skin, shape::PANEL + E as u16)));
                }
            }
        }
    }
    k.mover(ball + v(0.0, 0.6, 0.0), Motion::Spin { axis: 1, rate: -0.0085 }, b);
    // a stair right round the outside of it, up to the edge, and a board out over the middle
    let (from, lid) = (0.55f32, top + 1);
    coil(k, |_| (fx, fz), (13.9, 15.4), (deck, lid), from, (lid - deck) as f32, rim, STEEL);
    let (dx, dz) = out(0.0, 0.0, from, 1.0);
    for z in 0..d {
        for x in 0..w {
            let (px, pz) = ((x - cx) as f32, (z - cz) as f32);
            let (along, off) = (px * dx + pz * dz, (px * dz - pz * dx).abs());
            if (1.6..16.0).contains(&along) && off < 1.1 && (along < 13.6 || k.free(x, lid, z)) {
                k.put(x, lid, z, if along < 7.6 { GRATE } else { rim });
                k.fill((x, lid + 1, z), (x, lid + 3, z), AIR);
            }
        }
    }
    k.verge((0, 0, w - 1, d - 1), lid + 1, STEEL);
    for i in 0..28 {
        let (x, z) = spot(fx, fz, i as f32 / 28.0, 14.8);
        if let Some(y) = (deck + 3..lid).find(|y| k.c.is_solid(x, *y, z)) {
            k.post(x, z, deck + 1, y - 1, st(STEEL, shape::POST));
        }
    }
    let (x, z) = spot(fx, fz, from, 8.4);
    k.bench(ST_LEVER, x, lid + 1, z, S);
    // underneath, where the ceiling is the bottom of the bowl
    for i in 0..10 {
        let a = (i as f32 + 0.5) / 10.0;
        let (x, z) = out(fx + 0.5, fz + 0.5, a, 7.6);
        if i % 2 == 0 {
            k.prop(p::BENCH, x, 1.0, z, (a + 0.5) * 4.0);
        } else {
            let (x, z) = spot(fx, fz, a, 10.4);
            k.column(x, z, 1, deck - 1, STEEL, STEEL);
        }
    }
    k.bench(ST_REGISTER, cx + 5, 1, cz - 11, N);
    k.bench(ST_REGISTER, cx - 5, 1, cz - 11, N);
    k.bench(ST_ESPRESSO, cx - 12, 1, cz, E);
    k.bench(ST_LAB, cx + 12, 1, cz + 2, W);
    k.bench(ST_COUNTER, cx + 9, 1, cz + 9, W);
    k.laid(p::TABLE, fx - 8.6, 1.0, fz + 4.4, 0.0, p::CHAIR, &[N, S], &[p::MUG]);
    k.laid(p::TABLE, fx - 8.6, 1.0, fz - 4.0, 0.0, p::CHAIR, &[N, S], &[p::PASTRY]);
    k.prop(p::GOODS, fx + 11.0, 1.0, fz + 7.0, 3.0);
    for i in 0..8 {
        let (x, z) = spot(fx, fz, (i as f32 + 0.25) / 8.0, 12.2);
        k.put(x, deck - 1, z, st(LAMP, shape::SLAB_TOP));
    }
    k.place("museum", (cx - 9, cz - 9, cx + 9, cz + 9), 1);
    // up to the deck by a stair cut through it, at the back
    k.flight((cx + 3, 1, cz + 13), W, deck, 1, STEEL, STEEL);
    k.verge((cx - 6, cz + 10, cx + 5, cz + 15), deck + 1, STEEL);
    k.ring(fx, fz, 15.0, 15.8, deck + 1, st(STEEL, shape::PANE));
    k.hollow((cx - 1, cz - 16, cx + 1, cz - 13), 1, 4);
    for x in cx - 1..=cx + 1 {
        k.door(x, 1, cz - 15, N, DOOR_GLASS);
        k.put(x, 3, cz - 15, GLASS);
        k.put(x, 4, cz - 15, trim);
    }
    for x in [6, 10, w - 11, w - 7] {
        k.prop(if x % 4 == 2 { p::STREET_LAMP } else { p::BENCH }, x as f32 + 0.5, 1.0, 1.4, 0.0);
    }
    k.sign(cx + 3, 4, cz - 16, N);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 15, 0, cz - 15], [cx + 16, deck + 1, cz + 16], 0.0, rim, trim, false);
    k.far([cx - 12, deck + 1, cz - 12], [cx + 13, 30, cz + 13], 0.25, GLASS_BLUE, GLASS, false);
}

/// A tram, five wide and so many long, its middle at `at`: blocks as a mover wants them, along x.
fn tram(long: i16, coat: Id, band: Id, dark: bool) -> Vec<([i16; 3], State)> {
    let half = long / 2;
    let mut b = vec![];
    for x in -half..=half {
        let end = (x.abs() - (half - 1)).max(0);
        for z in -2..=2i16 {
            for y in 0..=5i16 {
                let (side, tip) = (z.abs() == 2, x.abs() == half);
                if end == 1 && (side || y == 5) || y == 5 && side {
                    continue;
                }
                let glass = (2..=3).contains(&y);
                let s = match y {
                    0 => STEEL_DARK,
                    5 => ROOF_ZINC,
                    _ if tip && y == 1 && z == 0 => LAMP,
                    _ if (side || tip) && glass => if x % 4 == 0 && !tip { coat } else if dark { GLASS_CURTAINED } else { GLASS },
                    _ if side || tip => if y == 1 { band } else { coat },
                    1 if z.abs() == 1 && x % 2 == 0 => st(CARPET_RED, shape::SLAB),
                    4 if z == 0 && x % 3 == 0 => st(LAMP_WARM, shape::SLAB_TOP),
                    _ => continue,
                };
                b.push(([x, y, z], s));
            }
        }
    }
    // the arm it feeds itself with
    for (x, y) in [(-1i16, 6i16), (0, 7), (1, 8), (0, 8), (2, 8)] {
        b.push(([x, y, 0], st(STEEL_DARK, if y == 8 { shape::BEAM_X } else { shape::POST })));
    }
    b
}

fn roundhouse(k: &mut Work) {
    k.sheet(26, 4);
    let (w, d, cx, cz) = (k.w, k.d, k.w / 2, 16);
    let (fx, fz) = (cx as f32, cz as f32);
    let (wall, coat, band) = [(RED_BRICK, CLAD_WHITE, CLAD_RED), (YELLOW_BRICK, GLAZED_GREEN, CLAD_WHITE), (DARK_BRICK, SIDING_YELLOW, CLAD_BLUE)][k.r.below(3)];
    let q = |x: i32, z: i32| ((x - cx) as f32).hypot((z - cz) as f32);
    let share = |x: i32, z: i32| (((x - cx) as f32).atan2(-(z - cz) as f32) / TAU).rem_euclid(1.0);
    let (r0, r1) = (12.4f32, 23.4f32);
    let rail = |x: i32, z: i32| {
        // five roads out of the middle, and one that comes in from the street
        let (px, pz) = ((x - cx) as f32, (z - cz) as f32);
        [0.0f32, 0.25, 0.375, 0.5, 0.625, 0.75].iter().any(|a| {
            let (dx, dz) = out(0.0, 0.0, *a, 1.0);
            px * dx + pz * dz > 8.0 && ((px * dz - pz * dx).abs() - 1.0).abs() < 0.55
        })
    };
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if rail(x, z) { STEEL_DARK } else if (x * 3 + z * 5) % 13 < 2 { TARRED } else if q(x, z) < r0 || z < 14 { PAVER_DARK } else { GRAVEL });
    // the shed: five bays in a half ring, every one under a roof of its own
    let bay = |x: i32, z: i32| (share(x, z) - 0.1875) * 8.0; // 0..5 from the east round by the south
    let up = |x: i32, z: i32| {
        let (b, r) = (bay(x, z), q(x, z));
        9.0 + 6.0 * (b.rem_euclid(1.0) * std::f32::consts::PI).sin().powf(0.8) - (r - r0) * 0.16
    };
    let on = |x: i32, z: i32| (0.0..5.0).contains(&bay(x, z)) && (r0..=r1).contains(&q(x, z));
    k.drape((0, 0, w - 1, d - 1), ROOF_ZINC, |x, z| on(x, z).then(|| up(x, z)));
    for z in 0..d {
        for x in 0..w {
            if !on(x, z) {
                continue;
            }
            let (b, r, h) = (bay(x, z), q(x, z), up(x, z) as i32);
            let t = b.rem_euclid(1.0);
            let off = (t - 0.5).abs() * TAU / 8.0 * r; // from the middle of the bay
            let end = b * TAU / 8.0 * r < 1.05 || (5.0 - b) * TAU / 8.0 * r < 1.05;
            let part = t * TAU / 8.0 * r < 0.55 || (1.0 - t) * TAU / 8.0 * r < 0.55;
            let (front, back) = (r < r0 + 1.0, r > r1 - 1.0);
            k.put(x, 0, z, if rail(x, z) { STEEL_DARK } else if off < 0.6 { CONCRETE_DARK } else { CONCRETE });
            for y in 1..h {
                let s = if front && off < 2.9 && y < 8 { AIR } else if front && off < 3.6 { STEEL } else if front || end { wall } else if back { if y > 2 && off < 4.0 && (off as i32) % 2 == 0 && y < h - 1 { GLASS } else { wall } } else if part && (r < r0 + 3.0 || y > 5) { wall } else { AIR };
                k.put(x, y, z, s);
            }
            for y in 7..=16 {
                // glass along the crown of every bay
                let s = k.c.get(x, y, z);
                if id(s) == ROOF_ZINC && off < 1.4 && !front && !back {
                    k.put(x, y, z, st(GLASS, meta(s)));
                } else if id(s) == ROOF_ZINC && (front || back) {
                    k.put(x, y, z, st(band, meta(s)));
                }
            }
            if front && (off < 0.6 || (2.9..3.6).contains(&off)) {
                k.put(x, if off < 0.6 { 9 } else { 6 }, z, LAMP_WARM);
            }
            if off < 0.6 && (r as i32) % 4 == 2 && !front && !back {
                k.put(x, h - 1, z, st(LAMP, shape::SLAB_TOP));
            }
        }
    }
    // the table in the middle turns one that is looking for its line. The line has been closed for some time
    k.disc(fx, fz, 8.4, 0, CONCRETE_DARK);
    k.ring(fx, fz, 7.4, 8.4, 0, STEEL_DARK);
    k.disc(fx, fz, 7.4, -1, CONCRETE_DARK);
    k.disc(fx, fz, 7.4, 0, AIR);
    k.ring(fx, fz, 8.8, 9.6, 1, st(HAZARD, shape::FENCE));
    let mut b: Vec<([i16; 3], State)> = tram(13, coat, band, false).into_iter().map(|(q, s)| ([q[0], q[1] + 1, q[2]], s)).collect();
    for x in -7..=7i16 {
        for z in -2..=2i16 {
            b.push(([x, 0, z], if z.abs() == 1 { STEEL } else { TREAD_PLATE }));
        }
    }
    k.carry(v(fx + 0.5, 0.05, fz + 0.5), Motion::Spin { axis: 1, rate: 0.009 }, b, &[(p::DUMMY, [4.6, 2.0, 0.0], 1.0)]);
    // three more at home, which one can get into. Somebody has put curtains up in the last
    for (a, dark) in [(0.25f32, false), (0.5, false), (0.75, true)] {
        let (dx, dz) = (out(0.0, 0.0, a, 1.0).0.round() as i32, out(0.0, 0.0, a, 1.0).1.round() as i32);
        let at = (cx + dx * 18, cz + dz * 18);
        for (q, s) in tram(9, if dark { SIDING_PEELING } else { coat }, band, dark) {
            let (x, z) = if dx != 0 { (at.0 + q[0] as i32, at.1 + q[2] as i32) } else { (at.0 + q[2] as i32, at.1 + q[0] as i32) };
            let s = if dx == 0 && meta(s) == shape::BEAM_X { st(id(s), shape::BEAM_Z) } else { s };
            k.put(x, 1 + q[1] as i32, z, s);
        }
        // its doors, and a step
        let (sx, sz) = (dz.abs(), dx.abs());
        for t in [-1, 0] {
            let (x, z) = (at.0 + sx * 2 + dx.abs() * t, at.1 + sz * 2 + dz.abs() * t);
            let dir = if sx > 0 { E } else { S };
            k.fill((x, 2, z), (x, 3, z), AIR);
            k.door(x, 2, z, dir, DOOR_PANE);
            k.put(x + sx, 1, z + sz, st(STEEL, shape::STAIR + (dir as u16 + 2) % 4));
            k.fill((x - sx, 2, z - sz), (x - sx, 4, z - sz), AIR);
        }
        if dark {
            k.fill((at.0 - 3, 2, at.1 - 1), (at.0 + 3, 2, at.1 + 1), AIR);
            k.prop(p::BED, at.0 as f32 - 1.6, 2.0, at.1 as f32 - 0.4, 1.0);
            k.prop(p::STOOL, at.0 as f32 + 3.2, 2.0, at.1 as f32 + 0.5, 1.0);
            k.prop(p::KETTLE, at.0 as f32 + 3.2, 2.0, at.1 as f32 - 0.5, 0.0);
        }
    }
    // the two roads between are where things are mended
    for (a, stuff) in [(0.375f32, [ST_WORKBENCH, ST_ANVIL, ST_GENERATOR]), (0.625, [ST_WORKBENCH, ST_SAW, ST_LEVER])] {
        for (i, b) in stuff.into_iter().enumerate() {
            let (x, z) = spot(fx, fz, a + (i as f32 - 1.0) * 0.028, 20.6 - (i % 2) as f32 * 2.0);
            k.bench(b, x, 1, z, N);
        }
        for i in 0..3 {
            let (x, z) = out(fx + 0.5, fz + 0.5, a - 0.03 + i as f32 * 0.03, 16.4);
            k.prop([p::TOOLBOX, p::CRATE_S, p::BARREL][i], x, 1.0, z, i as f32);
        }
        let (x, z) = spot(fx, fz, a, 17.0);
        k.put(x, 7, z, st(LAMP_WARM, shape::CUBE));
        k.put(x, 8, z, CHAIN);
        k.put(x, 9, z, CHAIN);
    }
    for a in [0.25f32, 0.5, 0.75] {
        let (x, z) = spot(fx, fz, a + 0.035, 15.0);
        k.put(x, 8, z, LAMP_WARM);
    }
    k.place("enginebay", (cx - 14, cz + 8, cx - 8, cz + 14), 1);
    k.place("workshop", (cx + 8, cz + 8, cx + 14, cz + 14), 1);
    // a box on stilts with every signal in it, and a clock
    let (tx, tz) = (5, 5);
    for y in 0..=15 {
        for z in -3..=3i32 {
            for x in -3..=3i32 {
                let (a, b) = (x.abs(), z.abs());
                let edge = a == 3 || b == 3;
                let s = if y < 9 { if a.max(b) > 2 { continue } else if a == 2 || b == 2 { wall } else if y == 0 { TILE_CHECK } else { AIR } } else if y == 9 || y == 14 { if y == 9 { OAK } else { band } } else if y == 15 { st(ROOF_ZINC, shape::SLAB) } else if !edge { AIR } else if a == 3 && b == 3 { STEEL } else if y == 10 { coat } else { GLASS };
                k.put(tx + x, y, tz + z, s);
            }
        }
    }
    k.winding((tx, tz), 0, 0, 9, STEEL, st(STEEL, shape::POST));
    k.hollow((tx + 1, tz - 2, tx + 1, tz - 2), 1, 2);
    k.hollow((tx - 1, tz - 2, tx - 1, tz - 2), 1, 2);
    k.door(tx - 1, 1, tz - 2, N, DOOR_STEEL);
    k.verge((tx - 2, tz - 2, tx + 2, tz + 2), 10, STEEL);
    for (i, b) in [ST_LEVER, ST_LEVER, ST_TERMINAL].into_iter().enumerate() {
        k.bench(b, tx - 2 + i as i32 * 2, 10, tz + 2, N);
    }
    k.put(tx + 2, 13, tz, st(LAMP_WARM, shape::CEIL));
    k.place("signal", (tx - 2, tz - 2, tx + 2, tz + 2), 10);
    // the lines as they were when it was built. The black one is not in the timetable. It goes off the edge of the map, down
    // the wall and over the yard, to the one with the curtains
    for (row, line) in ["r.bk.", "r.b.k", "rrbrr", "ggbgr", "..bgr"].into_iter().enumerate() {
        for (col, c) in line.chars().enumerate() {
            let m = match c { 'r' => CLAD_RED, 'b' => CLAD_BLUE, 'g' => GLAZED_GREEN, 'k' => BLACK_MARBLE, _ => CLAD_WHITE };
            k.put(tx - 2 + col as i32, 8 - row as i32, tz - 2, m);
        }
    }
    for z in tz - 1..=tz + 2 {
        for y in 4..=8 {
            k.put(tx + 2, y, z, if y == 7 { BLACK_MARBLE } else { CLAD_WHITE });
        }
    }
    k.post(tx + 2, tz + 2, 1, 6, BLACK_MARBLE);
    k.fill((tx + 2, 0, tz + 2), (tx + 2, 0, cz - 3), BLACK_MARBLE);
    // signals over the roof, for whoever is still out
    k.post(tx, tz, 16, 24, STEEL);
    k.put(tx, 25, tz, st(band, shape::POST));
    for (i, y) in [23.5f32, 21.0, 18.5].into_iter().enumerate() {
        let s = if i == 1 { -1 } else { 1i16 };
        let arm = (0..=4i16).map(|a| ([a * s, 0, 0], if a == 0 { STEEL_DARK } else if a == 3 { st(CLAD_WHITE, shape::PANEL + S as u16) } else { st(CLAD_RED, shape::PANEL + S as u16) })).chain([([s, 1, 0], st(if i == 0 { LAMP } else { LAMP_WARM }, shape::SLAB))]).collect();
        k.mover(v(tx as f32 + 0.5, y, tz as f32 - 0.5), Motion::Swing { axis: 2, far: 0.42, every: 11.0 + i as f32 * 7.0, late: i as f32 * 0.3 }, arm);
    }
    k.dial((tx, 13, tz - 4), N, 3, CLAD_WHITE, band, CLAD_BLACK);
    k.hands(v(tx as f32 + 0.5, 13.5, tz as f32 - 4.3), N, 2, CLAD_BLACK);
    // where one waits for it
    for x in cx + 12..=cx + 20 {
        k.put(x, 4, 3, st(ROOF_ZINC, shape::SLAB));
        k.put(x, 4, 2, st(ROOF_ZINC, shape::SLAB));
        k.put(x, 1, 4, GLASS);
        k.put(x, 2, 4, GLASS);
        k.put(x, 3, 4, if x % 3 == 0 { LAMP_WARM } else { GLASS });
    }
    for x in [cx + 12, cx + 20] {
        k.post(x, 4, 1, 3, STEEL);
    }
    k.prop(p::BENCH, fx + 15.0, 1.0, 3.4, 0.0);
    k.prop(p::BENCH, fx + 18.4, 1.0, 3.4, 0.0);
    k.prop(p::SIGNPOST, fx + 11.0, 1.0, 2.0, 0.0);
    for i in 0..4 {
        k.prop(p::BICYCLE, 12.0 + i as f32 * 1.2, 1.0, 3.0, 0.0);
    }
    // the word stands on the far bay, over the one that is turning
    for x in cx - 8..=cx + 8 {
        k.put(x, 15, cz + 13, STEEL_DARK);
    }
    for x in [cx - 7, cx, cx + 7] {
        k.post(x, cz + 13, 9, 14, st(STEEL_DARK, shape::POST));
    }
    k.word("TRAM", cx, 16, cz + 13, N, LAMP_WARM);
    k.sign(tx, 8, tz - 3, N);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([1, 0, cz + 2], [w - 1, 9, d - 2], 0.15, wall, ROOF_ZINC, true);
    k.far([tx - 3, 0, tz - 3], [tx + 4, 15, tz + 4], 0.0, wall, ROOF_ZINC, true);
}

fn print_hall(k: &mut Work) {
    k.sheet(46, 4);
    let (w, d, cx) = (k.w, k.d, k.w / 2);
    let tint = k.pick(&[SIDING_YELLOW, CLAD_RED, PLASTER_TEAL]);
    let (x0, x1, z0, z1, bed) = (2, w - 3, 4, d - 4, 6);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x + z) % 2 == 0 { PAVER } else { CONCRETE });
    // the workshop is the foot of it
    for z in z0..=z1 {
        for x in x0..=x1 {
            let (ex, ez) = (x == x0 || x == x1, z == z0 || z == z1);
            let edge = ex || ez;
            k.put(x, 0, z, if edge { CONCRETE_DARK } else if (x / 2 + z / 2) % 2 == 0 { CONCRETE } else { CARPET_OFFICE });
            for y in 1..bed {
                let bay = if ez { (x - x0) % 6 } else { (z - z0) % 6 };
                k.put(x, y, z, if !edge { AIR } else if y == bed - 1 { tint } else if bay == 0 { STEEL } else if y == 1 { CLAD_WHITE } else { GLASS_SHOP });
            }
            k.put(x, bed, z, if edge { if (x + z) % 5 == 0 { LAMP } else { HAZARD } } else if (x + z) % 4 == 0 { TREAD_PLATE } else { STEEL });
        }
    }
    // the frame: four corners, a lid, and a screw up each that it climbs by
    let lid = 25;
    for x in [x0, x1] {
        for z in [z0, z1] {
            let (ox, oz) = (if x == x0 { 1 } else { -1 }, if z == z0 { 1 } else { -1 });
            k.fill((x.min(x + ox), bed + 1, z.min(z + oz)), (x.max(x + ox), lid, z.max(z + oz)), CLAD_BLACK);
            k.post(x + ox * 2, z + oz * 2, bed + 1, lid - 1, st(STEEL, shape::POST));
            for y in (bed + 3..lid).step_by(5) {
                k.put(x, y, z, LAMP_WARM);
            }
        }
    }
    for y in lid - 1..=lid {
        k.walls((x0, z0, x1, z1), y, y, if y == lid { CLAD_BLACK } else { tint });
        k.walls((x0 + 1, z0 + 1, x1 - 1, z1 - 1), y, y, CLAD_BLACK);
    }
    for x in (x0 + 4..x1 - 2).step_by(4) {
        for z in [z0 + 1, z1 - 1] {
            k.put(x, lid - 1, z, LAMP);
        }
    }
    // it has been printing the same woman for nine years. The face is last. She is lying down, under a sheet
    let (cz, y0) = ((z0 + z1) as f32 * 0.5 + 0.5, bed as f32 + 0.6);
    let long = (x1 - x0 - 8) as f32;
    let at = move |t: f32, y: f32, s: f32| v(x0 as f32 + 4.5 + t * long, y0 + y, cz + s);
    let body = move |q: Vec3| {
        let mut m = egg(q, at(0.91, 2.6, 0.0), v(2.7, 2.7, 2.3));
        for (a, b, r0, r1) in [
            (at(0.83, 1.8, 0.0), at(0.75, 2.0, 0.0), 1.4f32, 2.2f32),
            (at(0.75, 2.2, -1.7), at(0.5, 1.9, -1.0), 2.5, 2.3),
            (at(0.75, 2.2, 1.7), at(0.5, 1.9, 1.0), 2.5, 2.3),
            (at(0.5, 1.9, -1.2), at(0.27, 4.4, -1.2), 2.3, 1.8),
            (at(0.27, 4.4, -1.2), at(0.08, 1.0, -1.1), 1.8, 1.2),
            (at(0.5, 1.9, 1.2), at(0.05, 1.1, 1.1), 2.3, 1.3),
            (at(0.05, 1.0, 1.1), at(0.03, 3.4, 1.1), 1.0, 0.8),
            (at(0.07, 1.0, -1.1), at(0.05, 3.2, -1.1), 1.0, 0.8),
            (at(0.74, 1.8, -3.3), at(0.56, 1.2, -4.0), 1.3, 1.1),
            (at(0.56, 1.2, -4.0), at(0.46, 3.8, -0.8), 1.1, 1.0),
            (at(0.74, 1.8, 3.3), at(0.56, 1.2, 4.0), 1.3, 1.1),
            (at(0.56, 1.2, 4.0), at(0.47, 3.8, 0.9), 1.1, 1.0),
        ] {
            m = m.min(pipe(q, a, b, r0, r1));
        }
        m
    };
    let neck = at(0.85, 0.0, 0.0).x;
    k.carve(v(x0 as f32 + 2.0, bed as f32 + 1.0, z0 as f32 + 2.0), v(x1 as f32 - 1.0, bed as f32 + 9.0, z1 as f32 - 1.0), |q| body(q) <= 0.0 && (q.x < neck || q.y < y0 + 3.4), |q| {
        // where it has stopped one can see what she is filled with
        if q.x > neck && q.y > y0 + 2.4 && body(q) < -0.8 { if (q.x as i32 + q.z as i32) % 2 == 0 { SIDING_YELLOW } else { tint } } else if (q.y as i32) % 2 == 0 { CLAD_WHITE } else { CONCRETE_WHITE }
    });
    // the bridge goes over her from end to end
    let mut b: Vec<([i16; 3], State)> = vec![];
    let half = (z1 - z0) as i16 / 2 - 1;
    for x in x0 + 1..x1 {
        for t in [-half, half] {
            k.put(x, 18, cz as i32 + t as i32, STEEL);
        }
    }
    for z in -half..=half {
        b.push(([0, 0, z], tint));
        b.push(([1, 0, z], STEEL));
        b.push(([0, 1, z], st(CABLES, shape::SLAB)));
        if z.abs() == half {
            b.push(([-1, 0, z], STEEL_DARK));
            b.push(([2, 0, z], STEEL_DARK));
        }
    }
    for y in -4..=-1i16 {
        for (x, z) in [(0i16, 0i16), (1, 0), (0, 1), (1, 1)] {
            b.push(([x, y, z], if y == -4 { st(GILT, shape::SLAB_TOP) } else if y == -2 { tint } else { CLAD_BLACK }));
        }
    }
    b.push(([0, -5, 0], st(EMBER, shape::THIN)));
    k.mover(v(x0 as f32 + 5.5, 19.5, cz), Motion::Slide { axis: 0, far: long - 3.0, every: 38.0, rest: 0.05, late: 0.0 }, b);
    // what she is made of comes off a reel on the lid
    let mut b: Vec<([i16; 3], State)> = vec![];
    for x in -7..=7i16 {
        for y in -7..=7i16 {
            let q = (x as f32).hypot(y as f32);
            let spoke = ((x as f32).atan2(y as f32) / TAU * 6.0).rem_euclid(1.0);
            for z in -2..=2i16 {
                if z.abs() == 2 {
                    if (6.3..7.4).contains(&q) || q < 1.6 || (spoke - 0.5).abs() * q < 0.8 {
                        b.push(([x, y, z], if q < 1.6 { GILT } else { CLAD_BLACK }));
                    }
                } else if q < 5.6 && (q > 3.4 || q < 1.2) {
                    b.push(([x, y, z], if q < 1.2 { STEEL } else { tint }));
                }
            }
        }
    }
    k.mover(v(cx as f32 + 0.5, lid as f32 + 9.5, z1 as f32 - 2.5), Motion::Spin { axis: 2, rate: 0.02 }, b);
    for z in [z1 - 7, z1 + 1] {
        k.strut((cx - 4, lid, z.clamp(z0 + 1, z1)), (cx, lid + 9, z), STEEL);
        k.strut((cx + 4, lid, z.clamp(z0 + 1, z1)), (cx, lid + 9, z), STEEL);
        k.put(cx, lid + 9, z, GILT);
    }
    k.limb(v(cx as f32 - 4.0, lid as f32 + 8.0, z1 as f32 - 2.5), v(cx as f32 - 6.0, lid as f32 + 0.5, z1 as f32 - 2.5), 0.45, 0.45, tint);
    for x in x0..=x1 {
        k.soft(x, lid, z1 - 3, CLAD_BLACK);
    }
    // round the bed there is room to walk, and at her head a bench
    k.switchback((x1 - 7, z1 - 2), E, 3, 0, bed, TREAD_PLATE, STEEL);
    k.verge((x0, z0, x1, z1), bed + 1, STEEL_DARK);
    for x in x0 + 2..=x1 - 2 {
        for z in [z0, z1] {
            k.put(x, bed + 1, z, st(STEEL_DARK, shape::PANE));
        }
    }
    for z in z0 + 2..=z1 - 2 {
        for x in [x0, x1] {
            k.put(x, bed + 1, z, st(STEEL_DARK, shape::PANE));
        }
    }
    k.prop(p::BENCH, x1 as f32 - 0.4, bed as f32 + 1.0, z0 as f32 + 5.0, 3.0);
    k.prop(p::TELESCOPE, x1 as f32 - 0.6, bed as f32 + 1.0, z0 as f32 + 8.0, 3.0);
    k.bench(ST_TERMINAL, x0 + 1, bed + 1, z0 + 6, E);
    // below: small ones, on trial. Every one of them was somebody's idea of somebody
    for i in 0..5 {
        k.prop([p::BUST, p::DUMMY, p::STATUE, p::BUST, p::DUMMY][i], x0 as f32 + 3.0 + i as f32 * 3.4, 1.0, z1 as f32 - 0.9, 0.0);
    }
    for (i, bn) in [ST_LAB, ST_TERMINAL, ST_WORKBENCH].into_iter().enumerate() {
        k.bench(bn, x0 + 4 + i as i32 * 5, 1, z0 + 8, N);
    }
    k.prop(p::STOOL, x0 as f32 + 9.5, 1.0, z0 as f32 + 7.4, 2.0);
    // one sits here, in the light, and is asked to think of nothing
    let (bx, bz) = (x1 - 6, z0 + 6);
    k.ring(bx as f32, bz as f32, 2.0, 2.8, 0, LAMP);
    for y in 1..=4 {
        k.about(bx as f32, bz as f32, 2.6, 8, 0.0625, |c, x, z, i| c.put(x, y, z, if i == 3 || i == 4 { AIR } else { st(LAMP_TUBE, shape::POST) }));
    }
    k.prop(p::ARMCHAIR, bx as f32 + 0.5, 1.0, bz as f32 + 0.5, 0.0);
    k.bench(ST_REGISTER, cx + 5, 1, z0 + 4, W);
    k.prop(p::SOFA, cx as f32 - 5.0, 1.0, z0 as f32 + 1.8, 2.0);
    for x in (x0 + 4..x1).step_by(5) {
        k.put(x, bed - 1, z0 + 5, st(LAMP, shape::SLAB_TOP));
        k.put(x, bed - 1, z1 - 5, st(LAMP, shape::SLAB_TOP));
    }
    k.place("factory", (x0 + 1, z0 + 1, x1 - 1, z1 - 4), 1);
    for x in cx - 1..=cx {
        k.hollow((x, z0, x, z0), 1, 3);
        k.door(x, 1, z0, N, DOOR_PANE);
        k.put(x, 3, z0, LAMP_WARM);
    }
    k.word("PRINT", cx, lid + 1, z0, N, LAMP);
    k.prop(p::BENCH, x0 as f32 + 4.0, 1.0, 2.0, 0.0);
    k.prop(p::BICYCLE, x1 as f32 - 6.0, 1.0, 2.0, 0.0);
    k.prop(p::BICYCLE, x1 as f32 - 4.8, 1.0, 2.0, 0.0);
    k.sign(cx + 2, 4, z0 - 1, N);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([x0, 0, z0], [x1 + 1, bed + 1, z1 + 1], 0.0, GLASS, STEEL, true);
    k.far([x0 + 4, bed + 1, z0 + 5], [x1 - 3, bed + 6, z1 - 4], 0.0, CLAD_WHITE, CLAD_WHITE, false);
    k.far([x0, lid - 1, z0], [x1 + 1, lid + 1, z1 + 1], 0.0, CLAD_BLACK, CLAD_BLACK, false);
    k.far([cx - 7, lid + 2, z1 - 5], [cx + 8, lid + 17, z1], 0.0, tint, CLAD_BLACK, false);
}

fn interchange(k: &mut Work) {
    // everybody in the city goes through it twice a day. It was meant to look like a bird let go from two hands
    k.sheet(56, 21);
    let (w, d, cx, cz) = (k.w, k.d, k.w / 2, k.d / 2);
    let bone = k.pick(&[CLAD_WHITE, CONCRETE_WHITE]);
    // how much of everything there is at a place along it: nothing at the two ends, all of it in the middle
    let full = move |z: i32| (1.0 - ((z - cz) as f32 / 37.0).powi(2)).max(0.0);
    let wide = move |z: i32| 18.0 * full(z).powf(0.5);
    let high = move |z: i32| 16.0 + 18.0 * full(z).powf(0.85);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x + z * 2) % 9 == 0 { PAVER_DARK } else if (x - cx).abs() < 6 { TERRAZZO } else { PAVER });

    // ---- three floors down
    let (hall, plat) = (-9, -17); // the blocks one stands on
    k.fill((cx - 22, hall - 1, cz - 35), (cx + 22, -1, cz + 35), CONCRETE_WHITE);
    k.fill((cx - 13, plat - 2, 1), (cx + 13, hall - 1, d - 2), CONCRETE_WHITE);
    k.hollow((cx - 12, cz - 23, cx + 12, cz + 23), hall + 1, -2);
    for z in cz - 34..=cz + 34 {
        for x in cx - 21..=cx + 21 {
            k.put(x, hall, z, if (x - cx).abs() > 13 { TILE_WHITE } else if (x - cx) % 6 == 0 || (z - cz) % 6 == 0 { CONCRETE } else { MARBLE });
            k.put(x, -1, z, if (x + z) % 5 == 0 && (z - cz) % 4 == 0 { LAMP } else { CLAD_WHITE });
        }
    }
    k.hollow((cx - 11, 2, cx + 11, d - 3), plat + 1, hall - 2);
    for z in 2..=d - 3 {
        for x in cx - 11..=cx + 11 {
            let u = (x - cx).abs();
            k.put(x, plat, z, if u <= 6 { if u == 5 { TACTILE } else if (x + z) % 2 == 0 { TERRAZZO } else { TILE_WHITE } } else { AIR });
            if u > 6 {
                k.put(x, plat - 1, z, if u == 8 || u == 10 { STEEL_DARK } else if z % 2 == 0 { CONCRETE_DARK } else { GRAVEL });
            }
            k.put(x, hall - 1, z, if u == 0 && z % 3 != 0 { LAMP_TUBE } else { CLAD_WHITE });
        }
        for x in [cx - 12, cx + 12] {
            for y in plat + 1..hall - 1 {
                k.put(x, y, z, if y == plat + 5 { CLAD_BLUE } else if z % 12 < 4 && (y - plat) < 5 && y > plat + 1 { [LED_BLUE, AD_EYE, LED_ROSE][(z / 12) as usize % 3] } else { TILE_WHITE });
            }
        }
    }

    // ---- the ground floor, with a hole in it the whole length
    let well = |x: i32, z: i32| (x - cx).abs() <= 8 && (z - cz).abs() <= 22;
    for z in cz - 37..=cz + 37 {
        for x in cx - 18..=cx + 18 {
            if ((x - cx) as f32).abs() < wide(z) + 0.5 {
                if well(x, z) {
                    k.put(x, 0, z, AIR);
                    k.put(x, -1, z, AIR);
                } else {
                    k.put(x, 0, z, if (x + z) % 7 == 0 { CONCRETE } else { TERRAZZO });
                }
            }
        }
    }
    // the first gallery, twelve up, down both sides
    let g1 = 12;
    let inside = |x: i32, y: i32, z: i32| {
        // how far the ribs are from the middle at that height
        let t = ((y as f32) / high(z)).clamp(0.0, 1.0);
        let q = wide(z) * (1.0 - t.powf(2.1)).max(0.0).powf(0.62) + 1.0;
        ((x - cx) as f32).abs() < q
    };
    for z in cz - 24..=cz + 24 {
        for x in cx - 15..=cx + 15 {
            let u = (x - cx).abs();
            if u >= 8 && inside(x, g1 + 3, z) {
                k.put(x, g1, z, if u == 8 { STEEL } else if (x + z) % 2 == 0 { BIRCH } else { OAK });
            }
        }
    }

    // ---- the bones. One to every three paces on either side, up to the spine, through it, and out again as feathers
    let curve = |z: i32, t: f32| {
        let u = 1.0 - t;
        let (x0, x1, y1) = (wide(z), 1.4f32, high(z));
        (x0 * u * u + x0 * 1.12 * 2.0 * u * t + x1 * t * t, y1 * 0.42 * 2.0 * u * t + y1 * t * t)
    };
    let feather = |z: i32, t: f32| {
        let (u, g) = (1.0 - t, full(z).powf(0.7));
        let (y, tx, ty) = (high(z), 9.0 + 22.0 * g, 2.0 + 14.0 * g);
        (1.4 * u * u + (1.5 + 3.0 * g) * 2.0 * u * t + tx * t * t, y * u * u + (y + 9.0 * g + 1.0) * 2.0 * u * t + (y + ty) * t * t)
    };
    for z in cz - 36..=cz + 36 {
        let rib = (z - cz) % 3 == 0;
        for i in 0..=150 {
            let (px, py) = curve(z, i as f32 / 150.0);
            for s in [-1.0f32, 1.0] {
                let (x, y) = ((cx as f32 + s * px).round() as i32, py.round() as i32);
                if rib {
                    k.put(x, y, z, bone);
                    k.put(x - s as i32, y, z, bone);
                } else {
                    k.soft(x, y, z, if y <= 1 { STEEL } else { GLASS });
                }
            }
        }
        // (a slit of sky along the back of it)
        for x in cx - 1..=cx + 1 {
            k.put(x, high(z).round() as i32, z, if rib { bone } else { GLASS });
        }
        if rib && (z - cz).abs() < 35 {
            for i in 0..=130 {
                let t = i as f32 / 130.0;
                let (px, py) = feather(z, t);
                for s in [-1.0f32, 1.0] {
                    let (x, y) = ((cx as f32 + s * px).round() as i32, py.round() as i32);
                    k.put(x, y, z, bone);
                    if i == 130 {
                        k.put(x, y, z, LAMP);
                    }
                    if t < 0.62 {
                        k.put(x, y - 1, z, bone);
                    }
                    if t < 0.3 {
                        k.put(x + s as i32, y - 1, z, bone);
                    }
                }
            }
        }
    }
    // both ends are left open: one walks in between the last two bones
    for (z, dir) in [(cz - 36, N), (cz + 36, S)] {
        let step = DIR[dir].1;
        for x in cx - 5..=cx + 5 {
            for y in 1..=high(z - step * 2) as i32 {
                let u = (x - cx).abs();
                let zz = z - step;
                k.put(x, y, z, AIR);
                k.put(x, y, z + step, AIR);
                if u < 6 && y < 14 {
                    k.put(x, y, zz, if u == 5 || y == 5 || u == 2 && y < 5 { bone } else if y < 5 { AIR } else { GLASS });
                }
            }
        }
        for x in [cx - 4, cx - 3, cx - 1, cx, cx + 1, cx + 3, cx + 4] {
            k.door(x, 1, z - step, dir, DOOR_GLASS);
            k.put(x, 3, z - step, GLASS);
            k.put(x, 4, z - step, GLASS);
        }
        k.floor((cx - 5, z.min(z + step), cx + 5, z.max(z + step)), 0, |_, _| TERRAZZO);
    }

    // ---- ways. Down to the hall at both ends of the hole, down to the trains from the middle of it
    k.flight((cx - 3, hall + 1, cz - 14), N, 9, 7, MARBLE, CLAD_WHITE);
    k.flight((cx + 3, hall + 1, cz + 14), S, 9, 7, MARBLE, CLAD_WHITE);
    k.flight((cx - 5, plat + 1, cz + 4), N, 8, 2, STEEL, STEEL);
    k.flight((cx + 5, plat + 1, cz - 4), S, 8, 2, STEEL, STEEL);
    k.verge((cx - 12, cz - 12, cx + 12, cz + 12), hall + 1, GLASS);
    k.verge((cx - 17, cz - 24, cx + 17, cz + 24), 1, GLASS);
    // up to the gallery against the ribs, and from the gallery by a stair hung in the air to the deck under the spine
    let deck = 24;
    k.floor((cx - 2, cz - 21, cx + 2, cz + 21), deck, |x, z| if (x - cx).abs() == 2 { STEEL } else if z % 3 == 0 { GRATE } else { GLASS_FROST });
    for (x0, x1, near) in [(cx - 12, cx - 5, -1i32), (cx + 13, cx + 6, 1)] {
        k.switchback((x0, cz - 4), S, 6, 0, g1, STEEL, GLASS);
        for x in 5..=8 {
            for z in cz - 6..=cz - 4 {
                k.put(cx + near * x, g1, z, STEEL);
                k.fill((cx + near * x, g1 + 1, z), (cx + near * x, g1 + 3, z), AIR);
            }
        }
        k.switchback((x1, cz - 4), S, 6, g1, deck, STEEL, GLASS);
        for x in 2..=6 {
            for z in cz - 6..=cz - 5 {
                k.put(cx + near * x, deck, z, STEEL);
                k.fill((cx + near * x, deck + 1, z), (cx + near * x, deck + 3, z), AIR);
            }
        }
        for (y, x) in [(g1 + 1, x0), (deck + 1, x1)] {
            // (the landings let one off)
            k.put(x, y, cz - 4, AIR);
            k.put(x - 1, y, cz - 4, AIR);
        }
        for z in [cz - 5, cz + 4] {
            k.post(cx + near * 7, z, g1 + 1, high(z) as i32 - 6, st(CABLES, shape::THIN));
        }
    }
    k.verge((cx - 16, cz - 25, cx + 16, cz + 25), g1 + 1, GLASS);
    k.verge((cx - 7, cz - 22, cx + 7, cz + 22), deck + 1, GLASS);
    for z in (cz - 20..=cz + 20).step_by(5) {
        for x in [cx - 2, cx + 2] {
            k.post(x, z, deck + 2, high(z) as i32 - 1, st(CABLES, shape::THIN));
        }
    }

    // ---- what is sold in it: six shops down either side of the hall, and behind the stairs the people who clean it
    let shops = [["mart", "bakery", "electronics", "toys", "cafe", "apothecary"], ["florist", "noodle", "books", "tailor", "barber", "perfumer"]];
    for (n, (a, b, front, dir)) in [(cx - 21, cx - 14, cx - 13, E), (cx + 14, cx + 21, cx + 13, W)].into_iter().enumerate() {
        for i in 0..6 {
            let (z0, z1) = (cz - 26 + i * 9, cz - 19 + i * 9);
            k.hollow((a, z0, b, z1), hall + 1, -2);
            for z in z0..=z1 {
                for y in hall + 1..=-2 {
                    let m = z - z0;
                    k.put(front, y, z, if y == -2 { [CLAD_RED, CLAD_BLUE, SIDING_YELLOW, GLAZED_GREEN, LED_ROSE, CLAD_BLACK][(i as usize + n * 2) % 6] } else if m == 3 && y < hall + 3 { AIR } else if m == 0 || m == 7 { STEEL } else { GLASS_SHOP });
                }
            }
            k.door(front, hall + 1, z0 + 3, dir, DOOR_PANE);
            k.room(shops[n][i as usize], (a, z0, b, z1), hall + 1, -1);
        }
    }
    for (z0, z1, face, dir, kinds) in [(cz - 33, cz - 25, cz - 24, S, ["guardpost", "toilets", "office"]), (cz + 25, cz + 33, cz + 24, N, ["store", "messhall", "dorm"])] {
        k.hollow((cx - 12, z0, cx + 12, z1), hall + 1, -2);
        k.fill((cx - 12, hall + 1, face), (cx + 12, -2, face), CLAD_WHITE);
        for (i, kind) in kinds.into_iter().enumerate() {
            let x0 = cx - 12 + i as i32 * 9;
            let x1 = x0 + 6 + (i == 2) as i32 * 0;
            if i > 0 {
                k.fill((x0 - 1, hall + 1, z0), (x0 - 1, -2, z1), CLAD_WHITE);
                k.fill((x0 - 2, hall + 1, z0), (x0 - 2, -2, z1), CLAD_WHITE);
            }
            let door = if i == 1 { x0 + 6 } else { x0 + 3 };
            k.door(door, hall + 1, face, dir, [DOOR_STEEL, DOOR_WHITE, DOOR_BLACK][i]);
            k.room(kind, (x0, z0, x1, z1), hall + 1, hall + 6);
        }
    }

    // ---- in the middle of the hall a desk, a clock with four faces, and nobody who knows
    k.ring(cx as f32, cz as f32, 1.6, 2.4, hall + 1, st(CLAD_WHITE, 0));
    k.put(cx, hall + 1, cz + 2, AIR);
    k.put(cx - 1, hall + 1, cz + 2, AIR);
    k.bench(ST_TERMINAL, cx + 1, hall + 1, cz, W);
    k.post(cx, cz - 1, hall + 1, -1, STEEL);
    k.fill((cx - 2, 0, cz - 3), (cx + 2, 4, cz + 1), CLAD_BLACK);
    for (dir, (dx, dz)) in DIR.into_iter().enumerate() {
        let (x, z) = (cx + dx * 3, cz - 1 + dz * 3);
        k.dial((x, 2, z), dir, 2, LAMP, LAMP, CLAD_BLACK);
        k.hands(v(x as f32 + 0.5 + dx as f32 * 0.7, 2.5, z as f32 + 0.5 + dz as f32 * 0.7), dir, 2, CLAD_RED);
    }
    k.post(cx, cz - 1, 5, deck - 1, st(CABLES, shape::POST));
    // the board over the stair. It has never been wrong
    for (z, dir, t) in [(cz - 17, S, "LATE"), (cz + 17, N, "SOON")] {
        k.fill((cx - 9, 13, z), (cx + 9, 21, z), CLAD_BLACK);
        k.word(t, cx, 15, z + DIR[dir].1, dir, LAMP_WARM);
        for x in cx - 9..=cx + 9 {
            k.put(x, 21, z, STEEL);
            k.put(x, 13, z, if x % 2 == 0 { LED_BLUE } else { SCREEN });
        }
        for x in [cx - 8, cx + 8] {
            k.post(x, z, 22, deck + 3, st(CABLES, shape::THIN));
        }
    }

    // ---- the trains. They come in, wait, and go on to a place that is on every map and has no way out
    for (x, every, late, coat, band) in [(cx - 9, 47.0f32, 0.0f32, CLAD_WHITE, CLAD_BLUE), (cx + 9, 61.0, 0.37, STEEL, CLAD_RED)] {
        let b = tram(25, coat, band, false).into_iter().filter(|(q, _)| q[1] < 6).map(|(q, s)| ([q[2], q[1], q[0]], s)).collect();
        k.carry(v(x as f32 + 0.5, plat as f32 - 0.1, cz as f32 - 27.5), Motion::Slide { axis: 2, far: 56.0, every, rest: 0.16, late }, b, &[(p::DUMMY, [0.0, 1.2, 8.0], 0.0), (p::DUMMY, [1.0, 1.2, -4.0], 1.0)]);
    }
    for z in 2..=d - 3 {
        for x in [cx - 6, cx + 6] {
            k.put(x, plat + 1, z, st(GLASS, shape::PLATE + if x < cx { W } else { E } as u16));
            k.put(x, plat + 2, z, st(GLASS, shape::PLATE + if x < cx { W } else { E } as u16));
            if z % 10 == 5 {
                k.put(x, plat + 3, z, st(LAMP_TUBE, shape::SLAB));
            }
        }
        if z % 10 == 0 && (z - cz).abs() > 9 {
            k.column(cx, z, plat + 1, hall - 2, CLAD_BLUE, STEEL);
        }
    }
    for i in 0..8 {
        let z = 7.5 + i as f32 * 11.0;
        if (z - cz as f32).abs() > 9.0 {
            k.prop(p::BENCH, cx as f32 + 2.4, plat as f32 + 1.0, z, 1.0);
            k.prop(if i % 3 == 0 { p::VENDING } else { p::BENCH }, cx as f32 - 1.6, plat as f32 + 1.0, z, 3.0);
        }
    }
    // somebody has been waiting at the far end since it was opened
    k.prop(p::DUMMY, cx as f32 + 0.5, plat as f32 + 1.0, d as f32 - 4.5, 0.0);
    k.prop(p::TRUNK, cx as f32 + 1.8, plat as f32 + 1.0, d as f32 - 4.4, 0.0);
    k.place("ticket", (cx - 5, cz - 30, cx + 5, cz - 12), plat + 1);

    // ---- up on the ground floor and the gallery
    for s in [-1i32, 1] {
        for z in [cz - 20, cz - 12, cz + 8, cz + 16] {
            k.prop(p::BENCH, (cx + s * 11) as f32 + 0.5, 1.0, z as f32 + 0.5, if s < 0 { 1.0 } else { 3.0 });
            k.prop(p::POT_PLANT, (cx + s * 11) as f32 + 0.5, 1.0, z as f32 + 2.5, 0.0);
        }
        k.bench(ST_REGISTER, cx + s * 6, 1, cz - 27, S);
        k.bench(ST_REGISTER, cx + s * 6, 1, cz + 27, N);
        k.prop(p::ATM, (cx + s * 8) as f32 + 0.5, 1.0, cz as f32 - 26.4, 2.0);
        for (i, z) in [cz - 18, cz - 13, cz + 8, cz + 13].into_iter().enumerate() {
            k.laid(p::TABLE, (cx + s * 10) as f32 + 0.5, g1 as f32 + 1.0, z as f32 + 0.5, 0.0, p::CHAIR, &[N, S], &[[p::MUG, p::NOODLES][i % 2]]);
        }
        k.bench(if s < 0 { ST_ESPRESSO } else { ST_STOVE }, cx + s * 11, g1 + 1, cz + 18, if s < 0 { E } else { W });
        k.bench(ST_REGISTER, cx + s * 11, g1 + 1, cz + 20, if s < 0 { E } else { W });
        k.place(if s < 0 { "cafe" } else { "noodle" }, (cx + s * 11 - 2, cz - 20, cx + s * 11 + 2, cz - 10), g1 + 1);
    }
    for z in [cz - 18, cz + 18] {
        k.prop(p::BENCH, cx as f32 + 0.5, deck as f32 + 1.0, z as f32 + 0.5, 1.0);
        k.prop(p::TELESCOPE, cx as f32 + 0.5, deck as f32 + 1.0, z as f32 + if z < cz { -2.0 } else { 3.0 }, if z < cz { 0.0 } else { 2.0 });
    }
    for z in (cz - 30..=cz + 30).step_by(6) {
        for s in [-1i32, 1] {
            let x = cx + s * (wide(z) as i32 - 2);
            k.soft(x, 5, z, st(LAMP_WARM, shape::POST));
        }
    }

    // ---- outside
    for s in [-1i32, 1] {
        for z in [10, 20, d - 21, d - 11] {
            let x = cx + s * 25;
            k.fill((x - 1, 0, z - 1), (x + 1, 0, z + 1), GRASS);
            k.tree(Tree::Birch, x, 1, z);
        }
        k.pool((cx + s * 27 - 3, cz - 12, cx + s * 27 + 3, cz + 12), 0, 1, WATER);
        for i in 0..7 {
            k.prop(p::BICYCLE, cx as f32 + 0.5 + s as f32 * (9.0 + i as f32 * 1.2), 1.0, 2.6, 0.0);
            k.prop(p::BICYCLE, cx as f32 + 0.5 + s as f32 * (9.0 + i as f32 * 1.2), 1.0, d as f32 - 2.6, 2.0);
        }
        for z in [6, 16, d - 17, d - 7] {
            k.prop(p::STREET_LAMP, cx as f32 + 0.5 + s as f32 * 8.0, 1.0, z as f32, 0.0);
            k.prop(p::BENCH, cx as f32 + 0.5 + s as f32 * 20.0, 1.0, z as f32, if s < 0 { 1.0 } else { 3.0 });
        }
    }
    k.sign(cx, 6, cz - 38, N);
    k.entry(cx, 0);
    k.storeys = 6;
    k.far([cx - 17, 0, cz - 24], [cx + 18, 18, cz + 25], 0.2, bone, GLASS, false);
    k.far([cx - 11, 0, cz - 34], [cx + 12, 16, cz + 35], 0.3, bone, GLASS, false);
    k.far([cx - 11, 18, cz - 22], [cx + 12, 34, cz + 23], 0.8, bone, GLASS, false);
    for s in [-1i32, 1] {
        k.far([cx + s * 12 - 9, 41, cz - 18], [cx + s * 12 + 10, 45, cz + 19], 0.0, bone, bone, false);
        k.far([cx + s * 24 - 5, 46, cz - 12], [cx + s * 24 + 6, 49, cz + 13], 0.0, bone, bone, false);
    }
}

fn the_bowl(k: &mut Work) {
    // sixty thousand seats. It is full every other night, and the turnstiles have never let the same number out as in
    k.sheet(52, 10);
    let (w, d, cx, cz) = (k.w, k.d, k.w / 2, k.d / 2);
    let (hue, second, nest) = [(CLAD_RED, CLAD_WHITE, STEEL), (CLAD_BLUE, SIDING_YELLOW, CLAD_WHITE), (GLAZED_GREEN, CLAD_WHITE, CORTEN)][k.r.below(3)];
    // how far a place is from the edge of a small square in the middle: round at the corners, straight at the sides
    let far = move |x: i32, z: i32| (((x - cx).abs() - 7).max(0) as f32).hypot(((z - cz).abs() - 10).max(0) as f32);
    // and which way is out from there
    let away = move |x: i32, z: i32| { let (a, b) = ((x - cx).abs() - 7, (z - cz).abs() - 10); if a > b { if x > cx { E } else { W } } else if z > cz { S } else { N } };
    // so many paces along the wall, for whatever goes round it
    let round = move |x: i32, z: i32| {
        let (px, pz) = ((x - cx) as f32, (z - cz) as f32);
        px.atan2(-pz) / TAU
    };
    let (track, low, mid, top) = (9.0f32, 18.0f32, 23.0f32, 31.5f32);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x + z) % 2 == 0 { PAVER } else { CONCRETE });

    // ---- the field, striped, and a red track round it
    for z in cz - 24..=cz + 24 {
        for x in cx - 18..=cx + 18 {
            let q = far(x, z);
            if q > track {
                continue;
            }
            let (a, b) = ((x - cx).abs(), (z - cz).abs());
            let line = a <= 11 && b <= 15 && (a == 11 || b == 15 || b == 0 || (((x - cx) as f32).hypot((z - cz) as f32) - 4.6).abs() < 0.5 || a <= 6 && b == 11 || a == 6 && b > 11);
            let m = if q > 5.4 { if (q - 7.2).abs() < 0.35 { CLAD_WHITE } else { CLAD_RED } } else if line { SNOW } else if (z - cz + 60) / 3 % 2 == 0 { GRASS } else { MOSS };
            k.put(x, 0, z, m);
        }
    }
    for s in [-1i32, 1] {
        for x in cx - 2..=cx + 2 {
            k.put(x, 3, cz + s * 15, st(CLAD_WHITE, shape::BEAM_X));
            for y in 1..=2 {
                k.put(x, y, cz + s * 16, st(STEEL, shape::PANE));
            }
        }
        for x in [cx - 3, cx + 3] {
            k.post(x, cz + s * 15, 1, 3, st(CLAD_WHITE, shape::POST));
        }
    }

    // ---- the ring: seats low down, a street half way up, seats above it, and a skin like a nest
    let lower = |q: f32| 1 + ((q - track) * 0.55) as i32; // the block one stands on
    let upper = |q: f32| 9 + (q - mid) as i32;
    let deck = 6;
    for z in 0..d {
        for x in 0..w {
            let q = far(x, z);
            if q <= track || q > top {
                continue;
            }
            let dir = away(x, z);
            let straight = (x - cx).abs() <= 7 || (z - cz).abs() <= 10;
            let along = if dir % 2 == 0 { x - cx } else { z - cz };
            let every = if dir % 2 == 0 { 6 } else { 8 };
            let aisle = straight && (along.rem_euclid(every) == 0) && along.abs() <= if dir % 2 == 0 { 6 } else { 8 };
            // blocks of colour in the seats, so that it looks full when it is not
            let block = ((round(x, z) + 1.0) * 24.0) as i32;
            let seat = if (block + (q as i32) / 4) % 5 == 0 { second } else { hue };
            k.put(x, 0, z, CONCRETE);
            if q <= low {
                let y = lower(q);
                k.fill((x, 1, z), (x, y, z), CONCRETE_WHITE);
                k.hollow((x, z, x, z), y + 1, 40);
                if aisle && y > lower(q - 1.0) {
                    k.put(x, y, z, st(CONCRETE_WHITE, shape::STAIR + dir as u16));
                } else if !aisle && q > track + 1.2 && q < low - 0.8 {
                    // (a back to every row, and one walks along in front of it)
                    k.put(x, y + 1, z, st(seat, shape::PLATE + dir as u16));
                }
                continue;
            }
            // the street, with whatever is under it, and the steep seats over it
            k.put(x, deck, z, if (x + z) % 2 == 0 { TERRAZZO } else { CONCRETE });
            k.hollow((x, z, x, z), deck + 1, 40);
            if q > mid {
                let y = upper(q);
                k.fill((x, y - 1, z), (x, y, z), CONCRETE_WHITE);
                if aisle {
                    k.put(x, y, z, st(CONCRETE_WHITE, shape::STAIR + dir as u16));
                } else if q <= mid + 1.0 {
                    k.put(x, y + 1, z, st(GLASS, shape::PLATE + (dir as u16 + 2) % 4));
                } else if q < top - 1.5 {
                    k.put(x, y + 1, z, st(seat, shape::PLATE + dir as u16));
                }
                if q <= mid + 1.8 && !aisle && along.rem_euclid(9) == 4 {
                    k.fill((x, deck + 1, z), (x, y - 2, z), STEEL);
                }
            } else if aisle && q > 20.5 {
                // (steps up to them out of the street)
                let y = deck + (q - 20.0) as i32;
                k.fill((x, deck + 1, z), (x, y - 1, z), CONCRETE_WHITE);
                k.put(x, y, z, st(CONCRETE_WHITE, shape::STAIR + dir as u16));
            }
        }
    }
    // the outer wall, red, and in front of it the nest: beams laid across each other as if by something with a beak
    let skin = move |y: i32| 32.6 + 2.2 * ((y as f32 / 30.0) * std::f32::consts::PI).sin() - (y as f32 - 20.0).max(0.0) * 0.16;
    for z in 0..d {
        for x in 0..w {
            let q = far(x, z);
            for y in 1..=30 {
                let r = skin(y);
                if (top - 1.0..top).contains(&q) && y <= 21 {
                    let glow = if hue == CLAD_RED { LED_ROSE } else if hue == CLAD_BLUE { LED_BLUE } else { NEON_BAR_GREEN };
                    k.put(x, y, z, if y == 5 || y == 13 { STEEL } else if (y == 12 || y == 18) && q > top - 0.9 { glow } else if y > 6 && y < 10 && (round(x, z) * 96.0).rem_euclid(1.0) < 0.6 { GLASS } else { hue });
                }
                if (r - 0.55..r + 0.5).contains(&q) {
                    let s = round(x, z) * 210.0;
                    let t = y as f32;
                    let beam = [(0.62f32, 13.0f32, 0.0f32), (-0.7, 17.0, 5.0), (1.35, 23.0, 11.0), (-1.7, 29.0, 3.0), (0.16, 11.0, 4.0)].iter().any(|(slope, each, from)| {
                        let v = if *slope < 0.3 { (t - s * slope * 0.4 + from).rem_euclid(*each) } else { (s + t / slope + from).rem_euclid(*each) };
                        v < if *slope < 0.3 { 1.0 } else { 1.7 }
                    });
                    if beam || y == 30 || y == 1 && (s as i32) % 4 == 0 {
                        k.put(x, y, z, nest);
                    }
                }
            }
            // a roof over the seats, open over the field, of the same beams with frosted glass between
            if (14.0..=33.0).contains(&q) {
                let y = 30 + ((q - 14.0) * -0.06 + 1.2) as i32;
                let s = round(x, z) * 210.0;
                let beam = (s + q * 1.3).rem_euclid(15.0) < 1.7 || (s - q * 1.6).rem_euclid(19.0) < 1.7 || q < 15.0 || q > 32.0;
                k.put(x, y, z, if beam { nest } else if nest == CLAD_WHITE { GLASS_BLUE } else { GLASS_FROST });
                if q < 15.0 {
                    k.put(x, y - 1, z, if (s as i32) % 3 == 0 { LAMP } else { STEEL_DARK });
                }
            }
        }
    }
    k.verge((0, 0, w - 1, d - 1), deck + 1, STEEL);

    // ---- under the seats, at the level of the ground
    // four gates, with turnstiles that count
    for (dir, (dx, dz)) in DIR.into_iter().enumerate() {
        let near = if dir % 2 == 0 { 10 } else { 7 };
        let at = |out: i32, s: i32| (cx + dx * (near + out) + dz.abs() * s, cz + dz * (near + out) + dx.abs() * s);
        for out in 19..=36 {
            for s in -4..=4i32 {
                let (x, z) = at(out, s);
                if x < 0 || z < 0 || x >= w || z >= d {
                    continue;
                }
                let gate = out >= 30;
                for y in 1..=5 {
                    if gate && s.abs() == 4 {
                        k.put(x, y, z, hue);
                    } else if y < 5 || gate {
                        k.put(x, y, z, if y == 5 { st(LAMP, shape::SLAB_TOP) } else { AIR });
                    }
                }
                if out > 31 {
                    k.put(x, 6, z, hue);
                    k.put(x, 0, z, TERRAZZO);
                }
                if out == 31 && s.abs() < 4 {
                    k.put(x, 1, z, if s % 2 == 0 { st(STEEL, shape::POST) } else { AIR });
                }
            }
        }
        let n = ["A", "B", "C", "D"][dir];
        for s in -2..=2 {
            for y in 7..=13 {
                let (x, z) = at(37, s);
                if x >= 0 && z >= 0 && x < w && z < d {
                    k.put(x, y, z, CLAD_BLACK);
                }
            }
        }
        let (bx, bz) = at(38, 0);
        if bx >= 0 && bz >= 0 && bx < w && bz < d {
            k.word(n, bx, 8, bz, dir, LAMP);
        } else {
            let (bx, bz) = at(37, 0);
            k.word(n, bx, 8, bz, dir, LAMP);
        }
        // up from each gate to the street, on both sides
        for s in [-6i32, 6] {
            let (x, z) = at(27, s);
            let along = if dir % 2 == 0 { if s > 0 { E } else { W } } else if s > 0 { S } else { N };
            k.flight((x, 1, z), along, deck, 1, STEEL, STEEL);
        }
        for s in -5..=5 {
            for out in 24..=28 {
                let (x, z) = at(out, s);
                k.hollow((x, z, x, z), 1, 4);
            }
        }
    }
    // rooms, west and east, where the ring is straight
    for (kind, west, z0, z1) in [("changing", true, cz + 7, cz + 15), ("surgery", true, cz - 11, cz - 7), ("press", false, cz - 15, cz - 7), ("museum", false, cz + 7, cz + 11), ("office", false, cz + 13, cz + 16)] {
        let (x0, x1, door, dir) = if west { (cx - 36, cx - 30, cx - 29, E) } else { (cx + 30, cx + 36, cx + 29, W) };
        for z in z0 - 1..=z1 + 1 {
            for x in x0 - 1..=x1 + 1 {
                if far(x, z) < top - 1.0 {
                    let edge = x == x0 - 1 || x == x1 + 1 || z == z0 - 1 || z == z1 + 1 || far(x, z) > top - 2.2;
                    for y in 1..=5 {
                        k.put(x, y, z, if edge { CONCRETE_WHITE } else if y == 5 { CLAD_WHITE } else { AIR });
                    }
                    if !edge {
                        k.put(x, 0, z, if (x + z) % 2 == 0 { TILE_WHITE } else { CARPET_OFFICE });
                    }
                }
            }
        }
        k.door(door, 1, (z0 + z1) / 2, dir, DOOR_WHITE);
        k.room(kind, if west { (x0 + 1, z0, x1, z1) } else { (x0, z0, x1 - 1, z1) }, 1, 5);
    }
    // the way out onto the grass, and a smaller way down that is not on the plan they give you
    for x in cx - 24..=cx - 14 {
        for z in cz - 2..=cz + 2 {
            k.hollow((x, z, x, z), 1, 4);
            k.put(x, 0, z, if x % 2 == 0 { CLAD_BLACK } else { hue });
        }
        for z in [cz - 3, cz + 3] {
            k.fill((x, 1, z), (x, 4, z), CONCRETE_WHITE);
        }
        k.fill((x, 5, cz - 3), (x, 5, cz + 3), CONCRETE_WHITE);
    }
    k.fill((cx - 13, -8, cz - 16), (cx + 13, -1, cz + 16), CONCRETE_DARK);
    k.hollow((cx - 12, cz - 15, cx + 12, cz + 15), -7, -3);
    for z in cz - 15..=cz + 15 {
        for x in cx - 12..=cx + 12 {
            let aisle = (x - cx).abs() <= 1 || (z - cz).abs() <= 1 || (x - cx).abs() == 12;
            k.put(x, -8, z, if aisle { HAZARD } else { BIO_GRATE });
            if !aisle && (x - cx).rem_euclid(5) == 2 && (z - cz).abs() > 2 {
                k.fill((x, -7, z), (x, -5, z), st(BARS, shape::PANE));
            } else if !aisle && (z - cz).rem_euclid(6) == 3 {
                k.fill((x, -7, z), (x, -5, z), st(BARS, shape::PANE));
            }
        }
    }
    for (x, z) in [(cx - 6, cz - 8), (cx + 6, cz - 8), (cx - 6, cz + 8), (cx + 6, cz + 8), (cx, cz)] {
        k.put(x, -2, z, LAMP_TUBE);
        k.put(x, -3, z, st(LAMP_TUBE, shape::SLAB_TOP));
    }
    // the floor of it goes up. Nobody has asked what it is that is brought up in the interval
    k.bench(ST_LEVER, cx - 1, -7, cz - 13, S);
    k.bench(ST_TERMINAL, cx + 1, -7, cz - 13, S);
    k.prop(p::TAG_BIN, cx as f32 + 0.5, -7.0, cz as f32 + 13.4, 0.0);
    k.place("cells", (cx - 11, cz - 14, cx + 11, cz + 14), -7);
    k.flight((cx - 13, -7, cz), W, 8, 1, CONCRETE_DARK, CONCRETE_DARK);
    for i in 0..8 {
        for z in [cz - 1, cz + 1] {
            let (x, y) = (cx - 13 - i, -7 + i);
            for yy in y..=(y + 3).min(-1) {
                k.put(x, yy, z, CONCRETE_DARK);
            }
        }
    }
    k.verge((cx - 24, cz - 2, cx - 13, cz + 2), 1, STEEL);
    // the street up there: things to eat, things to drink, things to wave
    for i in 0..20 {
        let a = (i as f32 + 0.5) / 20.0;
        let (sx, sz) = out(0.0, 0.0, a, 1.0);
        // walk out from the middle until one is under the steep seats
        let Some((x, z)) = (10..46).map(|t| (cx + (sx * t as f32).round() as i32, cz + (sz * t as f32).round() as i32)).find(|(x, z)| *x > 0 && *z > 0 && *x < w - 1 && *z < d - 1 && far(*x, *z) >= 27.0) else { continue };
        let dir = (away(x, z) + 2) % 4;
        k.bench([ST_STALL, ST_TAP, ST_REGISTER, ST_ESPRESSO][i % 4], x, deck + 1, z, dir);
        let (x, z) = (x + DIR[(dir + 1) % 4].0 * 2 + DIR[dir].0, z + DIR[(dir + 1) % 4].1 * 2 + DIR[dir].1);
        k.prop([p::VENDING, p::BENCH, p::GOODS, p::TRASH][i % 4], x as f32 + 0.5, deck as f32 + 1.0, z as f32 + 0.5, dir as f32);
    }
    k.place("foodcourt", (cx - 4, 3, cx + 4, 8), deck + 1);
    for z in 0..d {
        for x in 0..w {
            let q = far(x, z);
            if (24.6..25.6).contains(&q) && ((round(x, z) * 60.0).rem_euclid(1.0)) < 0.22 {
                k.soft(x, upper(q) - 2, z, st(LAMP, shape::SLAB_TOP));
            }
        }
    }
    // some seats one can sit in
    for s in [-1i32, 1] {
        for r in 0..4 {
            let q = 11 + r * 2;
            for z in [-12, -10, -6, 6, 10, 12] {
                let y = lower(q as f32) + 1;
                k.put(cx + s * (7 + q), y, cz + z, AIR);
                k.prop(p::BENCH, (cx + s * (7 + q)) as f32 + 0.5, y as f32, (cz + z) as f32 + 0.5, if s < 0 { 1.0 } else { 3.0 });
            }
        }
        for z in [-6, 6] {
            let q = 26;
            k.put(cx + s * (7 + q), upper(q as f32) + 1, cz + z, AIR);
            k.prop(p::BENCH, (cx + s * (7 + q)) as f32 + 0.5, upper(q as f32) as f32 + 1.0, (cz + z) as f32 + 0.5, if s < 0 { 1.0 } else { 3.0 });
        }
    }

    // ---- over the middle a cube with four faces, turning, so that everybody knows what they are looking at
    let mut b: Vec<([i16; 3], State)> = vec![];
    for x in -4..=4i16 {
        for y in -3..=3i16 {
            for z in -4..=4i16 {
                let (ex, ey, ez) = (x.abs() == 4, y.abs() == 3, z.abs() == 4);
                if !(ex || ey || ez) {
                    continue;
                }
                let u = if ez { x * z.signum() } else { -z * x.signum() };
                // (a figure on it: nought, and one)
                let zero = (-3..=-1).contains(&u) && y.abs() <= 2 && (u != -2 || y.abs() == 2);
                let one = u == 2 && y.abs() <= 2 || u == 1 && y == 1 || (1..=3).contains(&u) && y == -2;
                b.push(([x, y, z], if ey || ex && ez { STEEL_DARK } else if zero || one { LAMP_WARM } else { CLAD_BLACK }));
            }
        }
    }
    for y in 4..=6i16 {
        b.push(([0, y, 0], STEEL_DARK));
    }
    k.mover(v(cx as f32 + 0.5, 23.5, cz as f32 + 0.5), Motion::Spin { axis: 1, rate: 0.012 }, b);
    for (dx, dz) in DIR {
        let near = if dx == 0 { 10 } else { 7 };
        for t in 1..near + 14 {
            k.soft(cx + dx * t, 30, cz + dz * t, st(CABLES, if dx == 0 { shape::BEAM_Z } else { shape::BEAM_X }));
        }
    }
    k.put(cx, 30, cz, STEEL_DARK);
    // screens at both ends
    for s in [-1i32, 1] {
        let z = cz + s * 28;
        k.fill((cx - 9, 21, z), (cx + 9, 28, z), CLAD_BLACK);
        k.word("HOME", cx, 23, z - s, if s < 0 { S } else { N }, LAMP);
        for x in cx - 9..=cx + 9 {
            k.put(x, 21, z, if x % 2 == 0 { LED_ROSE } else { SCREEN });
        }
    }
    // up through the wall to the rim, where the fire is. It was lit for the games. Nobody has been told that they are over
    let (tx, tz) = (cx - 33, cz - 22);
    for y in 1..=31 {
        k.walls((tx - 1, tz - 2, tx + 2, tz + 9), y, y, if y % 6 == 0 { STEEL } else { hue });
    }
    k.hollow((tx, tz - 1, tx + 1, tz + 8), 1, 34);
    k.switchback((tx + 1, tz), S, 6, 0, 30, STEEL, STEEL_DARK);
    k.floor((tx, tz - 1, tx + 1, tz - 1), 0, |_, _| STEEL);
    for y in [0, 6] {
        k.hollow((tx + 2, tz, tx + 3, tz), y + 1, y + 3);
        k.put(tx + 1, y + 1, tz, AIR);
    }
    for z in tz - 2..=tz + 9 {
        for x in tx - 1..=tx + 2 {
            k.hollow((x, z, x, z), 31, 34);
        }
    }
    for y in [31, 32] {
        k.verge((0, 0, w - 1, d - 1), y, STEEL);
    }
    k.prop(p::TELESCOPE, cx as f32 - 28.5, 31.0, cz as f32 + 4.5, 1.0);
    k.prop(p::BENCH, cx as f32 - 28.5, 31.0, cz as f32 - 4.5, 1.0);
    let (fx, fz) = (cx as f32, (cz - 30) as f32);
    for (y, r) in [(31, 1.2f32), (32, 1.6), (33, 2.4), (34, 3.2), (35, 3.8)] {
        k.ring(fx, fz, if y < 33 { 0.0 } else { r - 1.2 }, r, y, if y == 35 { GILT } else { STEEL_DARK });
    }
    for (m, every, late, radii) in [(EMBER, 2.1f32, 0.0f32, vec![2.2f32, 3.0, 3.4, 3.5, 3.3, 2.9, 2.4, 1.9, 1.4, 1.0, 0.6, 0.4]), (LAMP, 1.6, 0.3, vec![1.2, 1.8, 2.0, 1.9, 1.5, 1.0, 0.5])] {
        let mut b: Vec<([i16; 3], State)> = vec![];
        for (y, r) in radii.into_iter().enumerate() {
            for x in -4..=4i16 {
                for z in -4..=4i16 {
                    let q = (x as f32).hypot(z as f32);
                    if q <= r && (q > r - 1.3 || y == 0) {
                        b.push(([x, y as i16, z], m));
                    }
                }
            }
        }
        k.mover(v(fx + 0.5, 34.5, fz + 0.5), Motion::Swing { axis: if m == LAMP { 2 } else { 0 }, far: 0.07, every, late }, b);
    }
    // lights for the grass, which has forgotten what the sun is
    for (sx, sz) in [(-1i32, -1i32), (1, -1), (-1, 1), (1, 1)] {
        let (x, z) = (cx + sx * 17, cz + sz * 20);
        for t in -3..=3 {
            for y in 25..=28 {
                k.put(x + t, y, z - t * sx * sz, if y == 25 || t.abs() == 3 { STEEL_DARK } else { LAMP });
                k.soft(x + t + sx, y, z - t * sx * sz, STEEL_DARK);
            }
        }
        k.post(x + sx, z + sz, 29, 30, STEEL_DARK);
    }
    k.smoke(cx, 47, cz - 30);

    // ---- outside, room for a great many people to stand in line
    for (x, z) in [(3, 3), (w - 4, 3), (3, d - 4), (w - 4, d - 4), (9, 3), (w - 10, 3)] {
        k.put(x, 0, z, GRASS);
        k.tree(Tree::Birch, x, 1, z);
    }
    for s in [-1.0f32, 1.0] {
        for i in 0..6 {
            k.prop(p::BICYCLE, cx as f32 + 0.5 + s * (16.0 + i as f32 * 1.2), 1.0, 1.6, 0.0);
        }
        k.prop(p::STREET_LAMP, cx as f32 + 0.5 + s * 8.0, 1.0, 1.0, 0.0);
        k.prop(p::STREET_LAMP, cx as f32 + 0.5 + s * 30.0, 1.0, 4.0, 0.0);
    }
    k.sign(cx - 3, 5, 0, N);
    k.entry(cx, 0);
    k.storeys = 5;
    k.far([cx - 33, 0, cz - 40], [cx + 34, 30, cz + 41], 0.0, nest, hue, true);
    k.far([cx - 39, 0, cz - 33], [cx + 40, 30, cz + 34], 0.0, nest, hue, true);
}

/// One half of a pair of handcuffs, standing up and seen flat: how far out it goes, where round it the lock is and how much that
/// sticks out, and which part of it is wanted, as shares of the way round from the top. Teeth on the inside.
fn cuff(r: f32, (lock, fat): (f32, f32), part: impl Fn(f32) -> bool) -> Vec<([i16; 3], State)> {
    let n = (r + fat).ceil() as i16 + 2;
    let mut b = vec![];
    for y in -n..=n {
        for x in -n..=n {
            let q = (x as f32).hypot(y as f32);
            let a = ((x as f32).atan2(y as f32) / TAU).rem_euclid(1.0);
            if !part(a) {
                continue;
            }
            // the side with the lock in it is broader, and has a hole for a key
            let off = ((a - lock + 0.5).rem_euclid(1.0) - 0.5).abs();
            let locked = fat > 0.0 && off < 0.14;
            let (lo, hi) = (r - 0.8, r + 0.7 + if locked { fat } else { 0.0 });
            if q > lo && q <= hi {
                let hole = locked && off * TAU * r < 0.7 && q > lo + 0.7 && q < hi - 0.5;
                b.push(([x, y, 0], if hole { CLAD_BLACK } else if q > hi - 0.8 { IRON } else { STEEL }));
                b.push(([x, y, 1], STEEL_DARK));
            } else if !locked && q > lo - 0.9 && q <= lo && (a * r * 5.0).rem_euclid(1.0) < 0.5 {
                b.push(([x, y, 0], STEEL_DARK));
            }
        }
    }
    b
}
/// So many links from one place to another, turned about in turn, hanging a little.
fn links(k: &mut Work, a: Vec3, b: Vec3, n: i32, sag: f32, m: Id) {
    let at = |t: f32| a.lerp(b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t);
    for i in 0..n {
        let (p, q) = (at(i as f32 / n as f32), at((i + 1) as f32 / n as f32));
        let long = q - p;
        let side = if i % 2 == 0 { Vec3::Z } else { long.cross(Vec3::Z).normalize_or(Vec3::X) };
        let mid = (p + q) * 0.5;
        let ring: Vec<(Vec3, f32)> = (0..=8).map(|j| { let (s, c) = (j as f32 / 8.0 * TAU).sin_cos(); (mid + long * 0.62 * c + side * 1.05 * s, 0.52) }).collect();
        let l: Vec<Lump> = lumps(&ring, m).collect();
        k.model(&l, 0.0);
    }
}

fn precinct(k: &mut Work) {
    // on the floor inside the door there is somebody's outline, in yellow tape. It was there before the building was
    let big = k.w > 30;
    let (w, d, cx) = (k.w, k.d, k.w / 2);
    let conc = k.pick(&[BOARD_CONCRETE, CONCRETE_PANEL, CONCRETE_RIB, BOARD_CONCRETE]);
    let dark = k.pick(&[CONCRETE_DARK, CLAD_BLACK]);
    let (x0, x1, zf, zl, zb) = if big { (3, w - 4, 10, 14, d - 5) } else { (2, w - 3, 7, 9, d - 4) };
    let ys: Vec<i32> = if big { vec![0, 6, 11, 16, 21] } else { vec![0, 5, 10] };
    let (up, roof) = (ys[1], ys[ys.len() - 1]);
    k.sheet(roof + 18, 4);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if z < zl && (x + z / 2) % 7 == 0 { PAVER_DARK } else { PAVER });
    // ---- a box of concrete with its chin out over the street, and glass where the ground floor should be
    for y in 0..=roof {
        let low = y < up;
        let front = if low { zl } else { zf };
        for z in front..=zb {
            for x in x0..=x1 {
                let edge = x == x0 || x == x1 || z == front || z == zb;
                let slab = ys.contains(&y);
                let f = ys.iter().rposition(|q| *q <= y).unwrap_or(0);
                let h = y - ys[f];
                let along = if z == front || z == zb { x - x0 } else { z - zb };
                let pier = along.rem_euclid(6) == 0;
                let s = if !edge {
                    if y == 0 { TERRAZZO } else if y == roof { conc } else if slab { CARPET_OFFICE } else { AIR }
                } else if slab {
                    if y == 0 { dark } else { conc }
                } else if low && z == front {
                    if pier { STEEL } else { GLASS }
                } else if low {
                    if z == zb || h != 4 { dark } else if pier { dark } else { GLASS_FROST }
                } else if pier || h == 1 || h == 4 && !big {
                    conc
                } else if z == front {
                    // (slits, where the rest of the street would have windows)
                    if along.rem_euclid(3) == 2 { GLASS_DARK } else { FIN_STEEL }
                } else {
                    GLASS_DARK
                };
                k.put(x, y, z, s);
            }
        }
    }
    for x in x0..=x1 {
        // the line one is not to cross
        k.put(x, up - 1, zf, st(POLICE_LAMP, shape::SLAB_TOP));
        for z in zf..zl {
            k.soft(x, up - 1, z, if (x - x0) % 5 == 2 && (z - zf) % 3 == 1 { st(LAMP, shape::CEIL) } else { AIR });
        }
        k.put(x, roof + 1, zf, st(conc, shape::CUBE));
        k.put(x, roof + 1, zb, st(conc, shape::CUBE));
    }
    k.walls((x0, zf, x1, zb), roof + 1, roof + 1, conc);
    // ribs of the same up the other three sides of it, and behind it a star as well, for whoever tries to leave that way
    for y in up..=roof + 1 {
        for z in (zf..=zb).filter(|z| (z - zb).rem_euclid(6) == 0) {
            k.put(x0 - 1, y, z, st(conc, shape::PANEL + E as u16));
            k.put(x1 + 1, y, z, st(conc, shape::PANEL + W as u16));
        }
        for x in (x0..=x1).step_by(6) {
            k.put(x, y, zb + 1, st(conc, shape::PANEL + N as u16));
        }
    }
    k.shield((cx, if big { roof - 11 } else { roof - 7 }, zb + 1), CLAD_BLACK, CLAD_BLUE, LAMP);
    // ---- a pair of handcuffs as high as the house, over a hook. One goes in through the first of them. The other has been left
    // open, and moves about when nobody has touched it
    let (off, hy, qy, hr, fat) = if big { (10, 7, 7, 7.2f32, 1.3f32) } else { (5, 3, 6, 4.0, 0.0) };
    let (hx, qx) = (cx - off, cx + off);
    for y in up + 1..roof {
        for x in x0 + 1..x1 {
            if ((x - hx) as f32).hypot((y - hy) as f32) < hr - 0.6 {
                k.put(x, y, zf, if ys.contains(&y) { STEEL } else { GLASS });
            }
        }
    }
    if big {
        k.badge((qx, qy - 5, zf - 1), 1, false);
    } else {
        k.shield((qx, qy - 4, zf - 1), CLAD_BLACK, CLAD_BLUE, LAMP);
    }
    // (where it opens, the hinge at the lower end of that)
    let gap = |a: f32| big && (0.03..0.30).contains(&a);
    let ring = |k: &mut Work, (x, y): (i32, i32), b: Vec<([i16; 3], State)>| for (p, s) in b {
        let (x, y) = (x + p[0] as i32, y + p[1] as i32);
        if y >= 0 {
            k.put(x, y, zf - if p[2] == 1 { 1 } else { 2 }, s);
        }
    };
    ring(k, (hx, hy), cuff(hr, (0.25, fat), |_| true));
    ring(k, (qx, qy), cuff(hr, (0.75, fat), |a| !gap(a)));
    if big {
        let a = 0.30f32 * TAU;
        let (jx, jy) = (a.sin() * hr, a.cos() * hr);
        let (s, c) = 0.44f32.sin_cos();
        let mut jaw = vec![];
        for y in -3..=14i16 {
            for x in -12..=6i16 {
                // turned back to where it would be if it were shut
                let (px, py) = (x as f32 * c - y as f32 * s + jx, x as f32 * s + y as f32 * c + jy);
                let (q, a) = (px.hypot(py), (px.atan2(py) / TAU).rem_euclid(1.0));
                if gap(a) && (q - hr).abs() < 0.75 {
                    jaw.push(([x, y, 0], if q > hr { IRON } else { STEEL }));
                    jaw.push(([x, y, 1], STEEL_DARK));
                }
            }
        }
        k.mover(v(qx as f32 + 0.5 + jx, qy as f32 + 0.5 + jy, zf as f32 - 1.5), Motion::Swing { axis: 2, far: 0.05, every: 6.3, late: 0.1 }, jaw);
    }
    // the hook, and the chain that goes over it
    let (oy, oz) = (if big { roof - 1 } else { roof + 1 }, zf - 2);
    k.fill((cx, oy, oz), (cx, oy, zf), STEEL_DARK);
    k.put(cx, oy + 1, oz, st(STEEL_DARK, shape::SLAB));
    for (x, y, q) in [(hx, hy, 1.0f32), (qx, qy, -1.0)] {
        let a = (off as f32).atan2((oy - y) as f32);
        let from = v(x as f32 + 0.5 + q * a.sin() * (hr + 0.4), y as f32 + 0.5 + a.cos() * (hr + 0.4), oz as f32 + 0.5);
        links(k, from, v(cx as f32 + 0.5, oy as f32 + 0.6, oz as f32 + 0.5), if big { 3 } else { 2 }, 0.0, STEEL);
    }
    // ---- on the roof the word, and the lights that go round
    let wy = roof + 3 + !big as i32;
    k.word("POLICE", cx, wy, zf + 1, N, LAMP);
    for a in -11..=11 {
        k.put(cx + a, wy - 1, zf + 1, st(STEEL_DARK, shape::BEAM_X));
        if a % 4 == 1 {
            k.fill((cx + a, roof + 1, zf + 1), (cx + a, wy - 2, zf + 1), STEEL_DARK);
        }
    }
    for (i, x) in [x0 + 2, x1 - 2].into_iter().enumerate() {
        let z = if big { zb - 3 } else { zb - 2 };
        k.fill((x, roof + 1, z), (x, roof + 3, z), st(STEEL_DARK, shape::POST));
        let m = if i == 0 { POLICE_LAMP } else { NEON_RED };
        k.put(x, roof + 4, z, st(m, shape::SLAB));
        k.mover(v(x as f32 + 0.5, roof as f32 + 5.5, z as f32 + 0.5), Motion::Spin { axis: 1, rate: 0.7 }, vec![([0, 0, 0], st(STEEL, shape::POST)), ([1, 0, 0], st(m, 0)), ([-1, 0, 0], st(CLAD_BLACK, 0)), ([0, 1, 0], st(m, shape::SLAB))]);
    }
    // what they talk to each other with: three legs, a dish that turns, a red light on the point
    let (mx, mz, mh) = if big { (x1 - 5, zb - 9, 17) } else { (x1 - 5, zb - 4, 11) };
    for (a, b) in [(-2, -2), (2, -2), (0, 2)] {
        k.strut((mx + a, roof + 1, mz + b), (mx, roof + mh, mz), st(CLAD_RED, shape::POST));
    }
    for y in (roof + 4..roof + mh - 2).step_by(3) {
        k.put(mx, y, mz, st(CLAD_WHITE, shape::FENCE));
    }
    k.fill((mx, roof + mh, mz), (mx, roof + mh + 2, mz), st(CLAD_WHITE, shape::POST));
    k.put(mx, roof + mh + 3, mz, NEON_RED);
    let mut dish = vec![];
    for y in -2..=2i16 {
        for x in -2..=2i16 {
            if x * x + y * y < 7 {
                dish.push(([x, y, if x * x + y * y < 3 { -1 } else { -2 }], st(CLAD_WHITE, shape::PANEL + N as u16)));
            }
        }
    }
    dish.extend([([0, 0, 0], st(STEEL, shape::POST)), ([0, 0, -3], st(NEON_RED, shape::SLAB))]);
    k.mover(v(mx as f32 + 0.5, (roof + mh) as f32 - 3.5, mz as f32 + 0.5), Motion::Spin { axis: 1, rate: 0.05 }, dish);
    for (x, late) in [(x0, 0.0f32), (x1, 0.5)] {
        // and two who watch the corners
        let y = up + 3;
        let q = if x == x0 { -1 } else { 1 };
        k.put(x + q, y, zf, st(STEEL_DARK, shape::BEAM_X));
        let cam = vec![([0, 0, 0], CLAD_WHITE), ([0, 0, -1], CLAD_WHITE), ([0, 0, -2], st(GLASS_DARK, shape::PANEL + S as u16)), ([0, 1, 0], st(CLAD_WHITE, shape::SLAB)), ([0, 1, -1], st(CLAD_WHITE, shape::SLAB)), ([0, 0, 1], st(NEON_RED, shape::PLATE + N as u16))];
        k.mover(v((x + q) as f32 + 0.5, y as f32 - 0.6, zf as f32 - 0.6), Motion::Swing { axis: 1, far: 0.9, every: 17.0, late }, cam);
    }
    // ---- the forecourt: posts, though nothing has ever driven here; trees in pots; somewhere to sit and think about it
    for x in (1..w - 1).step_by(3) {
        if (x - hx).abs() > 1 {
            k.put(x, 1, 1, st(STEEL, shape::POST));
            k.put(x, 2, 1, st(LAMP, shape::SLAB));
        }
    }
    if big {
        for x in [1, w - 3] {
            k.fill((x, 1, 4), (x + 1, 1, 5), CONCRETE_PANEL);
            k.tree(Tree::Birch, x, 2, 4);
        }
        k.prop(p::FLAG, cx as f32 + 0.5, 1.0, 4.0, 0.0);
    }
    k.prop(p::BENCH, x1 as f32 - if big { 9.0 } else { 6.6 }, 1.0, zl as f32 - 1.0, 0.0);
    // ---- the way in
    for x in hx - 1..=hx + 1 {
        k.put(x, 1, zl, AIR);
        k.put(x, 2, zl, AIR);
        k.door(x, 1, zl, N, DOOR_GLASS);
        k.put(x, 3, zl, st(LAMP, shape::CUBE));
    }
    if big { inside_precinct(k, (x0, zl, x1, zb), &ys, hx, conc, dark) } else { inside_beat(k, (x0, zl, x1, zb), &ys, hx, dark) }
    k.entry(hx, 0);
    k.storeys = ys.len() as i32 - 1;
    k.far([x0, up, zf], [x1 + 1, roof + 1, zb + 1], 0.0, conc, conc, true);
    k.far([x0, 0, zl], [x1 + 1, up, zb + 1], 0.0, GLASS, conc, true);
    k.far([cx - 11, roof + 3, zf], [cx + 12, roof + 8, zf + 2], 0.0, LAMP, LAMP, false);
}

/// Somebody, laid down in tape: the middle of them, on the floor over `y`.
fn outline_of(k: &mut Work, x: i32, y: i32, z: i32) {
    for (row, l) in ["..x.x..", ".xxxx..", "x.xx...", "..xxxxx", "..xx..x", ".x..x..", "x...x..."].iter().enumerate() {
        for (a, q) in l.chars().enumerate() {
            if q == 'x' && k.free(x + a as i32 - 3, y, z + row as i32 - 3) {
                k.put(x + a as i32 - 3, y - 1, z + row as i32 - 3, TACTILE);
            }
        }
    }
}

fn inside_beat(k: &mut Work, (x0, z0, x1, zb): (i32, i32, i32, i32), ys: &[i32], hx: i32, dark: Id) {
    // the desk is behind glass, and the glass has a hole in it at the height of a mouth
    let (a, b) = (x0 + 1, x1 - 1);
    let bar = z0 + 4;
    k.fill((a, 1, bar), (hx + 3, 1, bar), PANEL_WHITE);
    k.fill((a, 2, bar), (hx + 3, 3, bar), GLASS);
    k.fill((a, 4, bar), (hx + 3, 4, bar), dark);
    k.bench(ST_GUARD, hx, 1, bar, S);
    k.put(hx, 2, bar, AIR);
    k.fill((hx + 4, 1, z0 + 1), (hx + 4, 4, zb - 1), dark);
    k.door(hx + 4, 1, bar - 2, E, DOOR_STEEL);
    k.door(hx + 3, 1, bar, N, DOOR_STEEL);
    k.put(hx + 3, 3, bar, dark);
    k.cells((hx + 5, bar, b, zb - 1), (1, 5), N, 4, dark);
    k.prop(p::BENCH, a as f32 + 1.2, 1.0, z0 as f32 + 1.6, 2.0);
    k.prop(p::WATER_COOLER, a as f32 + 0.5, 1.0, bar as f32 - 0.6, 1.0);
    k.prop(p::OFFICE_CHAIR, hx as f32 + 1.6, 1.0, bar as f32 + 1.5, 0.0);
    k.prop(p::FILES, hx as f32 + 2.4, 1.0, zb as f32 - 0.4, 0.0);
    k.prop(p::WHITEBOARD, hx as f32 + 1.0, 2.2, zb as f32 - 0.2, 0.0);
    k.prop(p::WATCH_ORDERS, a as f32 + 0.1, 2.0, z0 as f32 + 3.0, 1.0);
    k.place("police", (a, z0 + 1, hx + 3, zb - 1), 1);
    k.flight((a, 1, zb - 1), E, 5, 1, TREAD_PLATE, dark);
    k.brink((a, z0 - 1, b, zb - 1), ys[1], st(STEEL, shape::PANE));
    k.room_from("barracks", (a + 5, z0 - 1, hx + 5, zb - 2), ys[1] + 1, ys[2], &[(a + 5, zb - 2), (a + 6, zb - 2)]);
    k.fill((hx + 6, ys[1] + 1, z0 - 1), (hx + 6, ys[2] - 1, zb - 1), CLAD_WHITE);
    k.door(hx + 6, ys[1] + 1, z0 + 2, E, DOOR_STEEL);
    k.room("armoury", (hx + 7, z0 - 1, b, zb - 1), ys[1] + 1, ys[2]);
    for (x, y, z) in [(hx, 4, z0 + 2), (hx, 4, bar + 2), (hx + 7, 4, z0 + 2), (hx, ys[2] - 1, z0 + 2)] {
        k.put(x, y, z, st(LAMP, shape::CEIL));
    }
}

fn inside_precinct(k: &mut Work, (x0, z0, x1, zb): (i32, i32, i32, i32), ys: &[i32], hx: i32, conc: Id, dark: Id) {
    let (a, b, zf) = (x0 + 1, x1 - 1, 11);
    // where everything is divided: what one may see on the left, going in, and what one is taken into on the right
    let wall = 25;
    let (s0, s1) = (26, 29); // the stairs
    for f in 0..4 {
        let (y, z) = (ys[f], if f == 0 { z0 + 1 } else { zf });
        k.fill((wall, y + 1, z), (wall, ys[f + 1] - 1, zb - 1), if f == 0 { conc } else { CLAD_WHITE });
    }
    // ---- the ground floor: a hall with numbers in it, a counter behind glass, the store of what has been found on people
    let bar = z0 + 7;
    k.fill((a, 1, bar), (wall - 1, 1, bar), PANEL_WHITE);
    k.fill((a, 2, bar), (wall - 1, 3, bar), GLASS);
    k.fill((a, 4, bar), (wall - 1, 5, bar), dark);
    for (i, x) in [hx - 5, hx, hx + 5].into_iter().enumerate() {
        k.bench(ST_GUARD, x, 1, bar, S);
        k.put(x, 2, bar, AIR);
        k.put(x, 4, bar, [NEON_BAR_AMBER, NEON_BAR_GREEN, NEON_BAR_AMBER][i]);
        k.prop(p::OFFICE_CHAIR, x as f32 + 0.5, 1.0, bar as f32 + 1.6, 0.0);
        for q in [-1.0f32, 1.0] {
            k.prop(p::ROPE_POST, x as f32 + 0.5 + q * 1.3, 1.0, bar as f32 - 2.4, 1.0);
        }
    }
    k.door(wall - 1, 1, bar, N, DOOR_STEEL);
    k.put(wall - 1, 3, bar, dark);
    outline_of(k, hx + 7, 1, z0 + 3);
    k.prop(p::CONE, hx as f32 + 4.4, 1.0, z0 as f32 + 1.8, 0.0);
    for x in [a as f32 + 1.4, a as f32 + 3.6] {
        k.prop(p::BENCH, x, 1.0, z0 as f32 + 2.4, 2.0);
        k.prop(p::BENCH, x, 1.0, z0 as f32 + 4.4, 0.0);
    }
    k.prop(p::VENDING, a as f32 + 0.6, 1.0, bar as f32 - 0.7, 1.0);
    k.prop(p::WATER_COOLER, a as f32 + 0.4, 1.0, z0 as f32 + 3.4, 1.0);
    k.bench(ST_BOARD, wall - 1, 1, z0 + 2, W);
    k.place("police", (a, z0 + 1, wall - 1, bar + 2), 1);
    // rows of shelves to the back wall. Each has a year on it, and one of them is next year
    let e0 = bar + 4;
    k.fill((a, 1, e0), (wall - 1, 5, e0), conc);
    k.door(wall - 3, 1, e0, S, DOOR_STEEL);
    k.fill((wall - 6, 2, e0), (wall - 5, 3, e0), GLASS);
    k.bench(ST_DESK, wall - 5, 1, e0 + 1, S);
    let mut n = 0;
    for x in (a + 1..wall - 6).step_by(3) {
        for z in e0 + 2..zb - 1 {
            for y in 1..=3 {
                n += 1;
                let m = if x + 3 >= wall - 6 { STEEL } else { [BIO_TAG, CRATE, BIO_TAG, STEEL, CRATE][(n * 7 + z * 3) as usize % 5] };
                k.put(x, y, z, if m == STEEL { st(STEEL_DARK, shape::SLAB) } else { m });
            }
            k.put(x, 4, z, st(STEEL, shape::SLAB));
        }
    }
    k.prop(p::LOCKER, wall as f32 - 0.6, 1.0, zb as f32 - 1.6, 3.0);
    k.prop(p::LOCKER, wall as f32 - 0.6, 1.0, zb as f32 - 2.2, 3.0);
    k.prop(p::BICYCLE, wall as f32 - 2.4, 1.0, zb as f32 - 1.0, 1.0);
    k.place("store", (a, e0 + 1, wall - 1, zb - 1), 1);
    // ---- on the other side of the wall
    k.door(wall, 1, bar + 2, E, DOOR_STEEL);
    k.fill((s1 + 1, 1, z0 + 1), (s1 + 1, 5, zb - 1), conc);
    k.door(s1 + 1, 1, bar + 2, E, DOOR_BARS);
    k.bench(ST_GUARD, b - 1, 1, bar + 1, W);
    k.prop(p::SCREEN_WALL, b as f32 + 0.8, 2.4, bar as f32 + 1.5, 3.0);
    k.cells((s1 + 4, bar + 4, b, zb - 1), (1, 6), W, 3, conc);
    k.cells((s1 + 2, z0 + 1, b, z0 + 4), (1, 6), S, 2, conc);
    k.place("cells", (s1 + 2, bar - 2, b, bar + 3), 1);
    // ---- the stairs, one flight to a floor, turn and turn about
    for (i, (x, z, dir, n)) in [(s0 + 1, 24, S, 6), (s1 - 1, 29, N, 5), (s0 + 1, 25, S, 5), (s1 - 1, 29, N, 5)].into_iter().enumerate() {
        k.flight((x, ys[i] + 1, z), dir, n, 2, TREAD_PLATE, KEEP);
    }
    // ---- over the hall the room where the telephones are, two floors high, behind the round window
    for x in a..wall {
        for z in zf..28 {
            k.put(x, ys[2], z, if x > wall - 3 || z > 25 { CARPET_OFFICE } else { AIR });
        }
    }
    k.fill((a, ys[1] + 1, 28), (wall - 1, ys[3] - 1, 28), CLAD_WHITE);
    for z in zf + 2..26 {
        for y in ys[1] + 2..ys[1] + 8 {
            // the map of the town. Whoever is being looked for is a light on it
            k.put(a - 1, y, z, if (z * 5 + y * 3) % 11 == 0 { NEON_RED } else if y % 3 == 0 || z % 5 == 0 { SCREEN } else { LED_BLUE });
        }
    }
    for (i, z) in [zf + 4, zf + 8, zf + 12].into_iter().enumerate() {
        for x in (a + 4..wall - 4).step_by(3) {
            if i == 0 && x > a + 14 {
                continue;
            }
            k.bench(if (x + z) % 4 == 0 { ST_TERMINAL } else { ST_DESK }, x, ys[1] + 1, z, S);
            k.prop(p::OFFICE_CHAIR, x as f32 + 0.5, ys[1] as f32 + 1.0, z as f32 + 1.6, 0.0);
        }
    }
    k.place("signal", (a, zf, wall - 1, 27), ys[1] + 1);
    k.verge((a, zf, wall - 1, 27), ys[2] + 1, STEEL);
    // (the stairs come up at the far end of their hall on one floor, and at the near end on the next)
    k.door(wall, ys[1] + 1, 32, W, DOOR_GLASS);
    k.door(wall, ys[2] + 1, 23, W, DOOR_GLASS);
    k.door(a + 12, ys[1] + 1, 28, S, DOOR_GLASS);
    k.room("lounge", (a, 29, wall - 1, zb - 1), ys[1] + 1, ys[2]);
    k.door(a + 18, ys[2] + 1, 28, S, DOOR_GLASS);
    k.room("office", (a, 29, wall - 1, zb - 1), ys[2] + 1, ys[3]);
    // ---- the rooms along the other side of the stairs
    let kinds = [["", ""], ["interrogation", "interrogation"], ["changing", "armoury"], ["offices", "barracks"]];
    for f in 1..4 {
        let y = ys[f];
        k.fill((s1 + 1, y + 1, zf), (s1 + 1, ys[f + 1] - 1, zb - 1), CLAD_WHITE);
        k.fill((s1 + 2, y + 1, 21), (b, ys[f + 1] - 1, 21), CLAD_WHITE);
        k.door(s1 + 1, y + 1, if f == 2 { 22 } else { 32 }, E, if f == 1 { DOOR_STEEL } else { DOOR_GLASS });
        k.door(b - 2, y + 1, 21, N, DOOR_STEEL);
        if f == 1 {
            for z in [13, 14, 15] {
                // (from this side it is a mirror)
                k.put(s1 + 1, y + 2, z, GLASS_DARK);
                k.put(s1 + 1, y + 3, z, GLASS_DARK);
            }
        }
        k.room(kinds[f][0], (s1 + 2, zf, b, 20), y + 1, ys[f + 1]);
        k.room(kinds[f][1], (s1 + 2, 22, b, zb - 1), y + 1, ys[f + 1]);
    }
    k.fill((a, ys[3] + 1, 24), (wall - 1, ys[4] - 1, 24), CLAD_WHITE);
    k.door(a + 6, ys[3] + 1, 24, S, DOOR_GLASS);
    k.door(wall, ys[3] + 1, 32, W, DOOR_GLASS);
    k.room("lab", (a, zf, wall - 1, 23), ys[3] + 1, ys[4]);
    k.room("gym", (a, 25, wall - 1, zb - 1), ys[3] + 1, ys[4]);
    // ---- and on the roof a cage, for walking round in
    let top = ys[4];
    k.fill((s0, top + 1, 23), (s1, top + 4, 31), conc);
    k.fill((s0 + 1, top + 1, 24), (s1 - 1, top + 3, 30), AIR);
    k.flight((s1 - 1, ys[3] + 1, 29), N, 5, 2, TREAD_PLATE, KEEP);
    k.brink((s0 + 1, 24, s1 - 1, 30), top, st(STEEL, shape::PANE));
    k.door(s0, top + 1, 24, W, DOOR_STEEL);
    let (c0, c1) = (a + 2, s0 - 2);
    for x in c0..=c1 {
        for z in 16..=33 {
            let edge = x == c0 || x == c1 || z == 16 || z == 33;
            if edge {
                k.fill((x, top + 1, z), (x, top + 3, z), if (x == c0 || x == c1) && z % 5 == 0 { st(STEEL_DARK, shape::POST) } else { st(BARS, shape::PANE) });
            }
            k.put(x, top + 4, z, if edge { st(STEEL_DARK, if z == 16 || z == 33 { shape::BEAM_X } else { shape::BEAM_Z }) } else { st(GRATE, shape::CEIL) });
        }
    }
    k.door(c1, top + 1, 24, W, DOOR_BARS);
    k.prop(p::BENCH, c0 as f32 + 3.0, top as f32 + 1.0, 18.0, 2.0);
    k.prop(p::BENCH, c0 as f32 + 9.0, top as f32 + 1.0, 32.0, 0.0);
    k.place("park", (c0 + 1, 17, c1 - 1, 32), top + 1);
    for f in 0..4 {
        let y = ys[f + 1] - 1;
        for x in [a + 4, a + 10, a + 16, s0 + 1, s1 + 4, b - 2] {
            for z in [z0 + 3, z0 + 10, zb - 4] {
                if k.c.get(x, y, z) == AIR && k.c.is_solid(x, y + 1, z) {
                    k.put(x, y, z, st(LAMP, shape::CEIL));
                }
            }
        }
    }
}

/// A slab of offices bent round a middle: from one share of the way round to another, between two radii, so many storeys of
/// four, blank outside and all glass within. A stair winds up at the end nearer `foot`; what each storey is comes from a list.
#[allow(clippy::too_many_arguments)]
fn bent_tower(k: &mut Work, (fx, fz): (f32, f32), (a0, a1): (f32, f32), (r0, r1): (f32, f32), foot: f32, kinds: &[&'static str], conc: Id) {
    let n = kinds.len() as i32;
    let top = n * 4;
    let polar = |x: i32, z: i32| { let (dx, dz) = (x as f32 - fx, z as f32 - fz); ((dx.atan2(-dz) / TAU).rem_euclid(1.0), dx.hypot(dz)) };
    let on = |x: i32, z: i32| { let (a, q) = polar(x, z); q >= r0 && q <= r1 && a >= a0 && a <= a1 };
    let (lo, hi) = ((fx - r1) as i32 - 1, (fx + r1) as i32 + 1);
    let (zl, zh) = ((fz - r1) as i32 - 1, (fz + r1) as i32 + 1);
    let side = if a0 < 0.5 { (fx as i32 + 2, hi) } else { (lo, fx as i32 - 2) };
    // how far along the arc, in blocks, from the end the stair is at
    let along = |a: f32, q: f32| (a - foot).abs() * TAU * q;
    let mid = (r0 + r1) * 0.5;
    let sa = foot + if foot < (a0 + a1) * 0.5 { 1.0 } else { -1.0 } * 3.4 / (TAU * mid);
    let (sx, sz) = spot(fx, fz, sa, mid);
    for z in zl..=zh {
        for x in side.0..=side.1 {
            if !on(x, z) {
                // (so that nobody furnishes the air outside)
                for y in 1..=top {
                    if k.c.get(x, y, z) == KEEP { k.put(x, y, z, AIR) }
                }
                continue;
            }
            let (a, q) = polar(x, z);
            let edge = DIR.iter().any(|(p, r)| !on(x + p, z + r));
            let (inner, end) = (q < r0 + 1.0, along(a, q) < 1.0 || (a - if foot == a0 { a1 } else { a0 }).abs() * TAU * q < 1.0);
            for y in 0..=top + 1 {
                let slab = y % 4 == 0;
                let rib = (along(a, q) / 3.0).fract() < 0.36;
                let s = if y == top + 1 { if edge { conc } else { AIR } } else if slab { if edge { if inner { CONCRETE_WHITE } else { conc } } else if y == top { CONCRETE_PANEL } else { CARPET_OFFICE } } else if edge && end { conc } else if edge && inner { if (along(a, q) / 3.6).fract() < 0.28 { STEEL } else { CURTAIN_WALL } } else if edge { if rib { conc } else if y % 4 == 3 && y > 4 { GLASS_DARK } else { CONCRETE_RIB } } else { AIR };
                k.put(x, y, z, s);
            }
        }
    }
    // the stair, which lets one out facing into the building on every floor
    k.snail((sx as f32, sz as f32), (0.8, 1.9), (0, top), sa + if foot < (a0 + a1) * 0.5 { 0.25 } else { -0.25 }, 4.0, STEEL, AIR);
    k.fill((sx, 1, sz), (sx, top + 3, sz), st(CLAD_RED, shape::POST));
    k.verge((sx - 3, sz - 3, sx + 3, sz + 3), top + 1, STEEL);
    for (f, kind) in kinds.iter().enumerate() {
        let y = f as i32 * 4;
        let was = k.c.rooms.len();
        // (the stair is at the back, where the arc comes to its end; nothing is stood in front of it)
        let back = sz - 5;
        let mut ways: Vec<(i32, i32)> = (side.0..=side.1).filter(|x| k.free(*x, y + 1, back) && on(*x, back)).map(|x| (x, back)).collect();
        if f == 0 {
            // (and downstairs one comes in from the hall, half way along it)
            let q = if a0 < 0.5 { 1 } else { -1 };
            ways.extend((-1..=1).flat_map(|t| (16..=18).map(move |r| (fx as i32 + q * r, fz as i32 + t))).filter(|(x, z)| k.free(*x, 1, *z) && on(*x, *z)));
        }
        k.room_from(kind, (side.0, zl, side.1, back), y + 1, y + 4, &ways);
        for r in &mut k.c.rooms[was..] {
            r.unit = 64 + f as u16 + if a0 < 0.5 { 32 } else { 0 };
        }
        for t in 0..5 {
            let a = a0 + (a1 - a0) * (t as f32 + 0.5) / 5.0;
            let (x, z) = spot(fx, fz, a, mid);
            if k.c.get(x, y + 3, z) == AIR {
                k.put(x, y + 3, z, st(LAMP, shape::CEIL));
            }
        }
    }
}

fn civic_centre(k: &mut Work) {
    // whoever drew it had only ever been asked for two towers and a round room between them. From the air it is an eye. Nobody
    // admits to having planned that, and nobody has been able to say what it is that moves
    let (w, d, cx, cz) = (k.w, k.d, k.w / 2, 31);
    let kinds: [&[&'static str]; 2] = [&["offices", "offices", "library", "offices", "office", "library", "lounge", "offices", "control", "office", "gym", "offices", "office", "cafe"], &["reception", "offices", "press", "offices", "library", "office", "lounge", "offices", "council", "studio"]];
    let left = k.r.chance(0.5);
    let high = kinds[0].len() as i32 * 4;
    k.sheet(high + 18, 4);
    let (fx, fz) = (cx as f32, cz as f32);
    let mid = v(fx + 0.5, 0.0, fz + 0.5);
    let conc = k.pick(&[BOARD_CONCRETE, CONCRETE_PANEL, CONCRETE_WHITE]);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if z < 13 && (x - cx).abs() <= 2 { TERRAZZO } else if (x + z) % 8 == 0 || (x - z).rem_euclid(8) == 0 { PAVER_DARK } else { PAVER });
    // ---- two towers with their backs to everybody
    for (i, west) in [(0usize, left), (1, !left)] {
        let (a0, a1, foot) = if west { (0.555, 0.935, 0.555) } else { (0.065, 0.445, 0.445) };
        bent_tower(k, (fx, fz), (a0, a1), (15.0, 22.0), foot, kinds[i], conc);
    }
    // ---- under the round room a hall that belongs to anybody
    for z in cz - 15..=cz + 15 {
        for x in cx - 15..=cx + 15 {
            let q = (x as f32 - fx).hypot(z as f32 - fz);
            if q > 14.6 {
                continue;
            }
            let edge = q > 13.6;
            k.put(x, 0, z, if edge { CONCRETE_WHITE } else if (q as i32) % 4 == 0 { TERRAZZO } else { MARBLE });
            for y in 1..=5 {
                let turn = ((x as f32 - fx).atan2(fz - z as f32) / TAU * 40.0).round() as i32;
                k.put(x, y, z, if !edge { AIR } else if turn % 4 == 0 { STEEL } else { GLASS });
            }
            k.put(x, 6, z, if q > 13.0 { CONCRETE_WHITE } else if (x * 3 + z * 5) % 7 < 3 { ROOF_SEDUM } else { GRASS });
        }
    }
    k.ring(fx, fz, 13.4, 14.8, 6, CONCRETE_WHITE);
    for i in 0..10 {
        let (x, z) = spot(fx, fz, (i as f32 + 0.5) / 10.0, 9.0);
        k.fill((x, 1, z), (x, 5, z), CONCRETE_WHITE);
        let (x, z) = spot(fx, fz, i as f32 / 10.0, 11.0);
        k.put(x, 5, z, st(LAMP, shape::CEIL));
        let (x, z) = spot(fx, fz, i as f32 / 10.0, 6.6);
        k.put(x, 5, z, st(LAMP, shape::CEIL));
    }
    // ---- the round room, on its stalk
    let round = |y: f32| super::kit::outline(&[(7.0, 4.2), (8.0, 7.2), (9.0, 9.6), (10.0, 11.0), (11.0, 11.6), (13.0, 11.6), (14.0, 11.2), (15.0, 10.0), (16.0, 8.2), (17.0, 6.2)], y);
    k.drum(fx, fz, 3.6, 0, 7, CONCRETE_WHITE);
    k.disc(fx, fz, 3.6, 0, TERRAZZO);
    k.hull((cx - 12, 7, cz - 12), (cx + 12, 17, cz + 12), |x, y, z| y >= 7 && (x as f32 - fx).hypot(z as f32 - fz) <= round(y as f32) + 0.1, |x, y, z| {
        let turn = ((x as f32 - fx).atan2(fz - z as f32) / TAU * 48.0).round() as i32;
        // (a little bloodshot)
        if (11..=13).contains(&y) { if turn % 4 == 0 { CLAD_WHITE } else { GLASS_BLUE } } else if y > 14 && (turn * 5 + y) % 19 == 0 { PLASTER_PINK } else { CLAD_WHITE }
    });
    k.soften((cx - 13, 7, cz - 13), (cx + 13, 18, cz + 13));
    k.disc(fx, fz, 9.4, 10, CARPET_BLUE);
    k.level((cx - 12, cz - 12, cx + 12, cz + 12), 10, CARPET_BLUE);
    k.disc(fx, fz, 6.4, 17, CLAD_WHITE);
    let mut eye: Vec<([i16; 3], State)> = vec![];
    for a in -4..=4i16 {
        for c in -4..=4i16 {
            let q = (a as f32).hypot(c as f32);
            if q <= 4.2 {
                eye.push(([a, 0, c], st(if q < 1.9 { CLAD_BLACK } else if q > 3.6 { CLAD_BLUE } else { LED_BLUE }, if q < 1.9 { shape::SLAB } else { shape::CARPET })));
            }
        }
    }
    k.mover(v(mid.x - 2.0, 18.02, mid.z - 1.0), Motion::Slide { axis: 0, far: 4.0, every: 41.0, rest: 0.34, late: 0.0 }, eye);
    // ---- in it: a ring of places, a ring behind it for whoever wants to watch, and the stair comes up in the pupil
    k.snail((fx, fz), (0.9, 2.7), (0, 10), 0.0, 5.0, STEEL, AIR);
    k.fill((cx, 1, cz), (cx, 12, cz), st(STEEL, shape::POST));
    k.verge((cx - 4, cz - 4, cx + 4, cz + 4), 11, STEEL);
    for t in -1..=1 {
        k.fill((cx + t, 1, cz - 4), (cx + t, 3, cz - 3), AIR);
    }
    for i in 0..16 {
        let a = (i as f32 + 0.5) / 16.0;
        let (x, z) = out(mid.x, mid.z, a, 5.8);
        if i % 4 == 3 {
            continue;
        }
        k.prop(p::DESK, x, 11.0, z, a * 4.0);
        k.prop([p::PHONE, p::PAPER_CUP, p::LEDGER, p::COMPUTER][i % 4], x, 11.0 + 26.0 / 32.0, z, a * 4.0);
        let (x, z) = out(mid.x, mid.z, a, 6.9);
        k.prop(p::OFFICE_CHAIR, x, 11.0, z, (a + 0.5) * 4.0);
    }
    for i in 0..22 {
        let a = (i as f32 + 0.5) / 22.0;
        let (x, z) = out(mid.x, mid.z, a, 9.3);
        if i % 11 != 5 {
            k.prop(p::CHAIR, x, 11.0, z, (a + 0.5) * 4.0);
        }
    }
    for i in 0..12 {
        let (x, z) = spot(fx, fz, i as f32 / 12.0, 7.6);
        k.put(x, 14, z, st(LAMP, shape::CEIL));
    }
    k.focus(cx, 11, cz - 4, N);
    k.place("council", (cx - 8, cz - 8, cx + 8, cz + 8), 11);
    // ---- downstairs, whoever has come about something
    for (a, t) in [(0.12f32, ST_DESK), (0.25, ST_DESK), (0.38, ST_DESK), (0.62, ST_DESK), (0.75, ST_DESK), (0.88, ST_GUARD)] {
        let (x, z) = spot(fx, fz, a, 5.4);
        k.bench(t, x, 1, z, ((a * 4.0).round() as usize + 2) % 4);
        for q in [-0.035f32, 0.035] {
            let (x, z) = out(mid.x, mid.z, a + q, 7.8);
            k.prop(p::ROPE_POST, x, 1.0, z, a * 4.0 + 1.0);
        }
    }
    for a in [0.16f32, 0.21, 0.32, 0.42, 0.58, 0.68, 0.79, 0.84] {
        let (x, z) = out(mid.x, mid.z, a, 12.0);
        k.prop(p::BENCH, x, 1.0, z, (a + 0.5) * 4.0);
    }
    for (a, t) in [(0.47f32, p::VENDING), (0.53, p::VENDING), (0.36, p::WATER_COOLER), (0.64, p::WATER_COOLER)] {
        let (x, z) = out(mid.x, mid.z, a, 12.8);
        k.prop(t, x, 1.0, z, (a + 0.5) * 4.0);
    }
    k.place("lobby", (cx - 9, cz - 9, cx + 9, cz + 9), 1);
    for q in [-1, 1] {
        // through into the towers
        for a in 12..=16 {
            for t in -1..=1 {
                k.fill((cx + q * a, 1, cz + t), (cx + q * a, 3, cz + t), if a == 15 || a == 14 { AIR } else if k.c.get(cx + q * a, 1, cz + t) == KEEP { AIR } else { k.c.get(cx + q * a, 1, cz + t) });
                k.put(cx + q * a, 0, cz + t, TERRAZZO);
                k.fill((cx + q * a, 1, cz + t), (cx + q * a, 3, cz + t), AIR);
            }
            if a > 13 {
                for t in [-2, 2] {
                    for y in 1..=4 {
                        k.soft(cx + q * a, y, cz + t, GLASS);
                    }
                }
                for t in -2..=2 {
                    k.soft(cx + q * a, 4, cz + t, CONCRETE_WHITE);
                }
            }
        }
        k.door(cx + q * 15, 1, cz, if q > 0 { E } else { W }, DOOR_GLASS);
        k.fill((cx + q * 15, 1, cz - 1), (cx + q * 15, 3, cz - 1), GLASS);
        k.fill((cx + q * 15, 1, cz + 1), (cx + q * 15, 3, cz + 1), GLASS);
        k.put(cx + q * 15, 3, cz, GLASS);
    }
    for x in cx - 2..=cx + 2 {
        for z in cz - 15..=cz - 13 {
            k.fill((x, 1, z), (x, 3, z), AIR);
        }
        let z = cz - 14;
        if (x - cx).abs() < 2 { k.door(x, 1, z, N, DOOR_GLASS) } else { k.fill((x, 1, z), (x, 2, z), STEEL) }
        k.put(x, 3, z, LAMP);
    }
    // ---- in front of it water, three arches over the water, and the name of the place for people to be photographed with
    for q in [-1, 1] {
        let (a, b) = if q < 0 { (cx - 21, cx - 4) } else { (cx + 4, cx + 21) };
        k.pool((a, 5, b, 11), 0, 2, CONCRETE_WHITE);
        k.prop(p::BENCH, (a + b) as f32 * 0.5, 1.0, 13.0, 0.0);
        k.prop(p::BENCH, (a + b) as f32 * 0.5 + 4.0, 1.0, 13.0, 0.0);
    }
    for (z, tall) in [(6.5f32, 11.0f32), (8.5, 13.0), (10.5, 15.0)] {
        let pts: Vec<(Vec3, f32)> = (0..=16).map(|i| { let t = i as f32 / 8.0 - 1.0; (v(mid.x + t * 20.5, tall * (1.0 - t * t) - 0.4, z), 0.62) }).collect();
        let arch: Vec<Lump> = lumps(&pts, CONCRETE_WHITE).collect();
        k.model(&arch, 0.0);
    }
    // (one goes in through the middle of the word)
    k.fill((cx - 23, 0, 2), (cx - 4, 0, 2), STEEL_DARK);
    k.fill((cx + 4, 0, 2), (cx + 23, 0, 2), STEEL_DARK);
    k.word("MERI", cx + 14, 1, 2, N, LAMP);
    k.word("DIAN", cx - 14, 1, 2, N, LAMP);
    for q in [-26.0f32, 26.0] {
        k.prop(p::FLAG, cx as f32 + 0.5 + q, 1.0, 3.5, 0.0);
    }
    for x in [4, 5, 6, w - 7, w - 6] {
        k.prop(p::BICYCLE, x as f32 + 0.5, 1.0, 1.2, 0.0);
    }
    k.badge((cx, 7, cz - 15), 1, false);
    k.entry(cx, 0);
    k.storeys = kinds[0].len() as i32;
    for (i, west) in [(0usize, left), (1, !left)] {
        let h = kinds[i].len() as i32 * 4 + 1;
        let (a, b) = if west { (cx - 22, cx - 15) } else { (cx + 16, cx + 23) };
        k.far([a, 0, cz - 13], [b, h, cz + 14], 0.0, conc, conc, true);
        let (a, b) = if west { (cx - 18, cx - 8) } else { (cx + 9, cx + 19) };
        k.far([a, 0, cz - 19], [b, h, cz - 12], 0.0, conc, conc, true);
        k.far([a, 0, cz + 13], [b, h, cz + 20], 0.0, conc, conc, true);
    }
    k.far([cx - 11, 7, cz - 11], [cx + 12, 17, cz + 12], 0.3, CLAD_WHITE, CLAD_WHITE, false);
}
