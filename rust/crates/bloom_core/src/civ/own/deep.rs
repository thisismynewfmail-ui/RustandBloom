//! What only the Deepworks builds: baths in a boiler, a mill that has not had all its feet off the ground since the
//! day it was built, a lamp the size of a church for those who did not come up, a tavern in the head of something
//! that was down there, a room where people sit in the dark and listen. And two that are worth a journey: the
//! Furnace Cathedral, and the Walker, which people live on.

use super::kit::{cast_model, lumps, oct, outline, v, Lump, Work};
use super::own;
use crate::civ::canvas::*;
use crate::civ::face::peak;
use crate::civ::mover::Motion;
use crate::civ::shell::{Front, Wing};
use crate::civ::style::*;
use crate::world::block::*;
use crate::world::props::p;

own! {
    super::yuki::END, DEEP;
    PIT_BATHS "pit baths" Play (25, 25) (37, 37) (1, 1) (1, 4) "one:bathhall", "attendant*2,engineer", "", BATHHOUSE (48, 260) Inner baths;
    STAMP_MILL "stamp mill" Craft (27, 27) (31, 31) (4, 4) (0, 3) "one:workshop", "labourer*4,foreman", "", FACTORY (60, 360) Outer stamps;
    BEAM_ENGINE "beam engine house" Works (19, 19) (32, 32) (4, 4) (0, 4) "one:boiler", "engineer*2,labourer", "", GENERATOR (42, 300) Middle beam;
    ORE_BRIDGE "ore bridge" Works (19, 19) (37, 37) (2, 2) (0, 3) "one:warehouse", "porter*3,foreman", "", WAREHOUSE (54, 320) Outer ore_bridge;
    MUSHROOM_CELLARS "mushroom cellars" Farm (25, 25) (27, 27) (1, 1) (0, 3) "one:store", "farmhand*3", "", BARN (36, 200) Outer mushrooms;
    LAMP_HOUSE "lamp house of the dead" Faith (19, 19) (22, 22) (4, 4) (0, 4) "one:shrine", "priest,keeper", "", SHRINE (26, 300) Middle dead_lamps;
    POWDER_HOUSE "powder magazine" Works (27, 27) (27, 27) (1, 1) (0, 3) "one:store", "guard*2,labourer", "", WAREHOUSE (90, 600) Land powder;
    GASWORKS "gasworks" Works (41, 41) (35, 35) (2, 2) (1, 4) "one:boiler", "engineer*2,labourer*3", "", GENERATOR (130, 900) Outer gasworks;
    SKULL_TAVERN "skull tavern" Table (27, 27) (37, 37) (2, 2) (0, 3) "one:tavern", "waiter*2,minstrel", "", TAVERN (28, 170) Inner skull;
    UNION_HALL "union hall" Civic (29, 29) (39, 39) (4, 4) (1, 4) "one:guild", "guildmaster,scribe,cook,caretaker", "", GUILDHALL (80, 600) Centre union_hall;
    CANARY_HOUSE "canary house" Farm (19, 19) (22, 22) (2, 2) (0, 4) "one:coop", "herder,farmhand", "", COOP (30, 240) Middle canaries;
    RESCUE_STATION "rescue station" Civic (25, 25) (28, 28) (3, 3) (1, 4) "one:enginebay", "firefighter*4,medic,nurse", "", FIRE_STATION (66, 420) Middle rescue;
    DRIFT_HOUSES "drift houses" Home (37, 37) (27, 27) (3, 3) (0, 2) "one:flat", "landlord", "", TENEMENT (22, 90) Outer drifts;
    LISTENING_POST "listening post" Civic (23, 23) (28, 28) (2, 2) (1, 4) "one:signal", "clerk*3,scholar", "", OBSERVATORY (110, 700) Outer listening;
    ASSAY_OFFICE "assay office" Shop (21, 21) (21, 21) (2, 2) (1, 4) "one:jeweller", "seller,guard,banker", "", JEWELLER (74, 380) Inner assay;
    FURNACE_CATHEDRAL "the Furnace Cathedral" Mega (65, 65) (91, 91) (6, 6) (3, 4) "one:nave", "ruler,priest*2,smelter*6,labourer*6,engineer*3,minstrel", "", MEGA_PIT (0, 1) Crown furnace;
    WALKER "the Walker" Mega (77, 77) (92, 92) (7, 7) (3, 4) "one:control", "ruler,engineer*6,labourer*6,miner*4,priest,teacher", "", MEGA_PIT (0, 1) Crown walker;
}

/// What has come since. The numbers of all the others are in saved worlds, so these have theirs behind everybody's.
pub mod since {
    use super::*;
    own! {
        super::super::yuki::since::END, DEEP;
        SHORT_ARM "short arm" Civic (21, 21) (23, 23) (3, 3) (0, 4) "one:police", "guard*2", "", WATCH_HOUSE (26, 210) Inner long_arm;
        LONG_ARM "long arm" Civic (33, 33) (37, 37) (5, 5) (1, 4) "one:police", "guard*7,captain,clerk", "bell", WATCH_HOUSE (150, 2000) Height long_arm;
        THE_GOVERNOR "the Governor" Civic (47, 47) (53, 53) (3, 3) (2, 4) "one:council", "mayor,clerk*2,scribe*2,guard*2,engineer*2,caretaker", "", TOWN_HALL (250, 2000) Height governor;
    }
}

/// A round chimney: its middle, half its width, from here to there, of what, and what its hoops are. It smokes.
fn stack(k: &mut Work, (x, z): (f32, f32), r: f32, y0: i32, y1: i32, m: Id, hoop: Id) {
    let h = (y1 - y0) as f32;
    for y in y0..=y1 {
        let t = (y - y0) as f32 / h;
        let lip = y > y1 - 3;
        k.disc(x, z, r * (1.1 - 0.22 * t) + if lip { 0.6 } else { 0.0 }, y, if lip && y < y1 || !lip && (y - y0) % 7 == 6 { hoop } else { m });
    }
    k.disc(x, z, (r * 0.45).max(0.3), y1, AIR);
    k.smoke(x.round() as i32, y1 + 1, z.round() as i32);
}

/// A cart on rails, and what is in it: for something that slides along x or along z.
fn cart(load: Id, along_x: bool) -> Vec<([i16; 3], State)> {
    let mut b = vec![];
    for a in -1..=1i16 {
        for c in 0..=1i16 {
            let at = |y: i16| if along_x { [a, y, c] } else { [c, y, a] };
            b.push((at(0), st(RUST_HEAVY, shape::SLAB_TOP)));
            b.push((at(1), RUST_PLATE));
            b.push((at(2), if a == 0 { load } else { st(load, shape::SLAB) }));
        }
    }
    b
}

/// Fill what is open under the ends of a roof, up to whatever is over it.
fn close(k: &mut Work, (x0, z0, x1, z1): (i32, i32, i32, i32), y: i32, m: Id) {
    for z in z0..=z1 {
        for x in x0..=x1 {
            if x == x0 || x == x1 || z == z0 || z == z1 {
                let top = (y..k.c.h).rev().find(|y| !matches!(k.c.get(x, *y, z), KEEP | AIR)).unwrap_or(y);
                for q in y..top {
                    k.soft(x, q, z, m);
                }
            }
        }
    }
}

/// Two timbers, a cap across them, and a crossing of braces: what holds up a deck. Its feet stand wider than its head.
fn bent(k: &mut Work, (x0, x1): (i32, i32), z: i32, y: i32, lean: i32, m: Id) {
    let h = y - 1;
    for q in 0..=h {
        let out = lean - lean * q / h.max(1);
        for x in [x0 - out, x1 + out] {
            k.put(x, q, z, m);
        }
    }
    k.fill((x0 - 1, h, z), (x1 + 1, h, z), m);
    let mut q = 1;
    while q + 6 < h {
        let (a, b) = (lean - lean * q / h, lean - lean * (q + 6) / h);
        if (q / 6) % 2 == 0 { k.strut((x0 - a, q, z), (x1 + b, q + 6, z), m) } else { k.strut((x1 + a, q, z), (x0 - b, q + 6, z), m) }
        k.fill((x0 - b, q + 6, z), (x1 + b, q + 6, z), st(m, shape::BEAM_X));
        q += 6;
    }
}

fn baths(k: &mut Work) {
    // they go in black, and come out the colour they were born. It was going to be a locomotive, until somebody asked
    // where it was to go. The clothes wait overhead, on chains, and from below they look like something else
    k.sheet(36, 5);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (r, yc) = (9.4f32, 5.0f32);
    let (z0, z1) = (8, d - 9);
    let rich = k.o.tier >= 3;
    let (plate, band) = if rich { (COPPER, BRASS) } else if k.o.tier == 2 { (RIVETED, BRASS) } else { (RUST_PLATE, RUST_HEAVY) };
    let inside = |x: i32, y: i32, z: i32| (z0..=z1).contains(&z) && ((x - cx) as f32).hypot(y as f32 - yc) <= r;
    k.hull((0, 1, z0), (w - 1, 16, z1), inside, |x, y, z| if z == z0 { if ((x - cx) as f32).hypot(y as f32 - yc) > r - 1.4 { band } else { STEEL_DARK } } else if (z - z0) % 6 == 0 || z == z1 { band } else if (x * 5 + y * 7 + z * 3).rem_euclid(23) == 0 { RUST_PLATE } else { plate });
    k.floor((cx - 8, z0 + 1, cx + 8, z1 - 1), 0, |x, z| if (x + z) % 2 == 0 { TILE_OCTAGON } else { TILE_WHITE });
    k.fill((cx - 8, 0, z0), (cx + 8, 0, z0), RUSTIC_DARK);
    k.fill((cx - 8, 0, z1), (cx + 8, 0, z1), RUSTIC_DARK);
    k.soften((0, 2, z0), (w - 1, 16, z1));
    // what it lies in, and a pipe along the widest part of it
    for z in [z0 + 1, z0 + 8, z0 + 15, z1 - 1] {
        for q in [-1, 1] {
            for y in 0..=4 {
                for x in 8..=10 + (y < 2) as i32 {
                    if !inside(cx + q * x, y, z) || y == 0 {
                        k.put(cx + q * x, y, z, if y == 4 { st(RUSTIC_DARK, shape::STAIR + if q < 0 { E } else { W } as u16) } else { RUSTIC_DARK });
                    }
                }
            }
        }
    }
    for z in z0 + 1..z1 {
        for q in [-1, 1] {
            k.soft(cx + q * 10, 6, z, st(PIPES_BRASS, shape::BEAM_Z));
        }
    }
    // ---- the way in is the door of the smokebox. It has never been shut
    let near = |x: i32, y: i32, by: f32| ((x - cx) as f32).hypot(y as f32 - 4.0) <= by;
    for y in 1..=8 {
        for x in cx - 5..=cx + 5 {
            if near(x, y, 3.4) {
                k.put(x, y, z0, AIR);
                k.put(x, y, z0 + 1, if y > 3 && near(x, y, 2.4) { GLASS_FROST } else { GLAZED_WHITE });
            } else if near(x, y, 4.5) {
                k.put(x, y, z0, band);
            }
        }
    }
    for y in 1..=8 {
        for z in 0..z0 {
            let q = ((z - 4) as f32).hypot(y as f32 - 4.4);
            if q <= 3.7 {
                k.put(cx + 5, y, z, if q > 2.8 { band } else { STEEL_DARK });
            }
        }
    }
    k.put(cx + 5, 0, 4, RUSTIC_DARK);
    k.put(cx + 4, 4, 4, st(BRASS, shape::BEAM_X));
    for (a, b) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
        k.put(cx + 4, 4 + a, 4 + b, st(BRASS, if a == 0 { shape::BEAM_Z } else { shape::POST }));
    }
    k.door(cx, 1, z0 + 1, N, DOOR_STEEL);
    for a in [-1.15f32, -0.72, 0.72, 1.15] {
        let (x, y) = (cx + (a.sin() * 6.9).round() as i32, (yc + a.cos() * 6.9).round() as i32);
        for (p, q) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            k.put(x + p, y + q, z0, if (p, q) == (0, 0) { GLASS_AMBER } else { BRASS });
        }
    }
    // a beam with buffers on it, and a lamp, for the look of it
    let red = if k.o.tier >= 2 { HULL_RED } else { RUST_PLATE };
    for q in [-1, 1] {
        for x in 4..=9 {
            k.put(cx + q * x, 2, z0 - 1, if x == 4 { AIR } else { red });
        }
        for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            k.put(cx + q * 7 + a, 2 + b, z0 - 4, st(STEEL_DARK, shape::PANEL + S as u16));
        }
        k.fill((cx + q * 7, 2, z0 - 3), (cx + q * 7, 2, z0 - 2), st(BRASS, shape::BEAM_Z));
    }
    k.fill((cx - 1, 12, z0 - 1), (cx + 1, 14, z0 - 1), band);
    k.put(cx, 13, z0 - 1, LAMP_WARM);
    k.put(cx, 15, z0 - 1, st(band, shape::SLAB));
    k.fill((cx - 1, 11, z0 - 1), (cx + 1, 11, z0 - 1), st(STEEL_DARK, shape::SLAB_TOP));
    k.sign(cx, 10, z0 - 1, N);
    // ---- what a locomotive has along the top of it
    let sm = if rich { BLACK_BRICK } else { STEEL_DARK };
    for (y, q) in [(13, 3.4f32), (14, 2.6), (15, 2.0), (16, 1.7), (17, 1.7), (18, 1.7), (19, 1.7), (20, 1.8), (21, 2.0), (22, 2.4), (23, 2.9), (24, 3.1), (25, 2.6)] {
        k.disc(cx as f32, z0 as f32 + 4.0, q, y, if y == 24 || y == 14 { band } else { sm });
    }
    k.disc(cx as f32, z0 as f32 + 4.0, 1.4, 25, AIR);
    k.smoke(cx, 26, z0 + 4);
    k.dome(cx as f32, 14, z0 as f32 + 11.0, 3.3, 5, BRASS, Some(st(BRASS, shape::POST)));
    for q in [-1, 1] {
        k.fill((cx + q, 14, z0 + 16), (cx + q, 17, z0 + 16), st(BRASS, shape::POST));
        k.put(cx + q, 18, z0 + 16, st(BRASS, shape::SLAB));
    }
    k.smoke(cx + 1, 19, z0 + 16);
    // ---- the hall of it: a wall of white brick, and behind that the water
    let zw = z0 + 7;
    for x in cx - 8..=cx + 8 {
        for y in 1..=13 {
            if k.c.get(x, y, zw) == AIR {
                k.put(x, y, zw, if y > 5 && (x - cx).abs() % 3 != 0 { GLASS_FROST } else { GLAZED_WHITE });
            }
        }
    }
    k.fill((cx - 1, 1, zw), (cx + 1, 4, zw), AIR);
    k.put(cx - 1, 4, zw, st(GLAZED_WHITE, shape::STAIR_TOP + W as u16));
    k.put(cx + 1, 4, zw, st(GLAZED_WHITE, shape::STAIR_TOP + E as u16));
    let (pz0, pz1) = (zw + 3, z1 - 4);
    k.pool((cx - 4, pz0, cx + 4, pz1), 0, 2, TILE_TEAL);
    for x in cx - 1..=cx + 1 {
        k.put(x, -1, pz0, st(TILE_TEAL, shape::STAIR + N as u16));
        k.put(x, 0, pz0, WATER);
    }
    for (a, b) in [(-3.0, 1.0), (3.0, 4.0), (0.0, 7.0)] {
        k.smoke((cx as f32 + a) as i32, 1, (pz0 as f32 + b) as i32);
    }
    let cloths = [CARPET_BROWN, CARPET_GREY, BATTEN_TAR, CARPET_OFFICE, AWNING_OCHRE];
    for (i, z) in (pz0..=pz1).step_by(2).enumerate() {
        for (j, a) in [-3, 0, 3].into_iter().enumerate() {
            let top = if a == 0 { 13 } else { 12 };
            let kept = i == 2 && j == 2;
            let c = if kept { DAMASK_FADED } else { cloths[k.r.below(cloths.len())] };
            let boots = k.r.chance(0.6);
            k.fill((cx + a, 11, z), (cx + a, top, z), CHAIN);
            let mut b = vec![([0, 0, 0], st(GRATE, shape::SLAB)), ([0, -1, 0], st(c, shape::PANEL)), ([0, -2, 0], st(c, shape::PANEL))];
            b.extend((1..=5).map(|y| ([0, y, 0], CHAIN)));
            if boots {
                b.push(([0, 0, 0], st(CARPET_BROWN, shape::SLAB)));
            }
            if kept {
                // this one does not come down. There is a lock on it
                for (p, s) in b {
                    k.soft(cx + a + p[0] as i32, 7 + p[1] as i32, z + p[2] as i32, s);
                }
                k.put(cx + 6, 1, z, st(CANDLE, 4));
                continue;
            }
            let (every, late) = (k.r.range(17.0, 31.0), k.r.f32());
            k.mover(v((cx + a) as f32 + 0.5, 5.5, z as f32 + 0.5), Motion::Slide { axis: 1, far: 2.4, every, rest: 0.22, late }, b);
        }
    }
    for i in 0..3 {
        for q in [-1.0f32, 1.0] {
            k.prop(p::BENCH, cx as f32 + 0.5 + q * 6.9, 1.0, zw as f32 + 4.0 + i as f32 * 3.4, if q < 0.0 { 1.0 } else { 3.0 });
        }
    }
    for q in [-1, 1] {
        k.hang(cx + q * 6, 11, zw + 5, 2, st(LANTERN, 1));
        k.hang(cx + q * 6, 11, zw + 11, 2, st(LANTERN, 1));
        k.hang(cx + q * 5, 11, z0 + 4, 2, st(LANTERN, 1));
    }
    k.place("bathhall", (cx - 7, zw + 1, cx + 7, z1 - 1), 1);
    // ---- in front of the wall: a number is hung up, and a chain given out
    k.bench(ST_DESK, cx + 4, 1, z0 + 4, W);
    for i in 0..5 {
        k.prop(p::LOCKER, cx as f32 - 6.4, 1.0, z0 as f32 + 2.5 + i as f32 * 0.8, 1.0);
        k.prop(p::LOCKER, cx as f32 + 7.4, 1.0, z0 as f32 + 2.5 + i as f32 * 0.8, 3.0);
    }
    k.prop(p::BENCH, cx as f32 - 4.0, 1.0, z0 as f32 + 4.5, 1.0);
    k.prop(p::BASIN, cx as f32 - 4.5, 1.0, zw as f32 - 0.3, 0.0);
    k.prop(p::MIRROR, cx as f32 - 4.5, 2.4, zw as f32 - 0.05, 0.0);
    k.place("changing", (cx - 7, z0 + 2, cx + 7, zw - 1), 1);
    // ---- the cab end: where it is stoked
    let (a0, a1, b1) = (cx - 7, cx + 7, d - 3);
    k.fill((a0, 0, z1), (a1, 0, b1), RUSTIC_DARK);
    k.walls((a0, z1, a1, b1), 1, 9, if rich { DARK_BRICK } else { RIVETED });
    k.hollow((a0 + 1, z1 + 1, a1 - 1, b1 - 1), 1, 9);
    for x in a0 - 1..=a1 + 1 {
        // (bent like the roof of any cab, and out over the back)
        let q = (x - cx).abs();
        let y = [13, 13, 13, 12, 12, 11, 11, 10, 10][q as usize];
        for z in z1..=d - 1 {
            if q <= 7 && (z == z1 || z == b1) {
                k.fill((x, 10, z), (x, y - 1, z), if rich { DARK_BRICK } else { RIVETED });
            } else if q < 7 && z < b1 {
                k.fill((x, 10, z), (x, y - 1, z), AIR);
            }
            let s = if q == 8 { st(band, shape::SLAB_TOP) } else if z == z1 || z == d - 1 || q == 7 { band } else { plate };
            k.put(x, y, z, s);
        }
        if q % 2 == 1 && q < 8 && y > 10 {
            k.put(x, y, d - 1, st(band, shape::SLAB_TOP));
        }
    }
    for x in [a0, a1] {
        for z in [z1, b1] {
            k.fill((x, 1, z), (x, 9, z), band);
        }
        k.fill((x, 4, z1 + 2), (x, 6, z1 + 4), GLASS_AMBER);
    }
    for q in [-1, 1] {
        k.about((cx + q * 4) as f32, 7.0, 1.6, 12, 0.0, |c, x, y, _| c.put(x, y, b1, band));
        k.fill((cx + q * 4 - 1, 7, b1), (cx + q * 4 + 1, 7, b1), GLASS_AMBER);
        k.fill((cx + q * 4, 6, b1), (cx + q * 4, 8, b1), GLASS_AMBER);
    }
    for y in 1..=9 {
        for x in a0 + 1..a1 {
            k.put(x, y, z1, if near(x, y, 2.0) && y > 1 { MAGMA } else if near(x, y, 3.0) { band } else if y == 5 && (x - cx).abs() == 5 { GAUGES } else { STEEL_DARK });
        }
    }
    k.put(cx, 2, z1 - 1, st(GRATE, shape::PANEL + S as u16));
    k.door(cx + 5, 1, z1, S, DOOR_STEEL);
    k.door(a1, 1, z1 + 3, E, DOOR_STEEL);
    k.bench(ST_GENERATOR, cx - 3, 1, z1 + 1, S);
    k.prop(p::BARROW, cx as f32 + 1.5, 1.0, b1 as f32 - 0.9, 1.0);
    k.prop(p::STOOL, cx as f32 - 4.6, 1.0, b1 as f32 - 0.6, 0.0);
    k.prop(p::TOOLBOX, cx as f32 - 5.4, 1.0, b1 as f32 - 1.6, 1.0);
    k.hang(cx, 9, z1 + 3, 1, st(LANTERN, 1));
    k.place("boiler", (a0 + 1, z1 + 1, a1 - 1, b1 - 1), 1);
    k.cone(a1 as f32 + 3.0, 1, b1 as f32 - 1.0, 2.6, 3, 1.0, CINDER, None);
    k.floor((a1 + 1, z1 + 2, w - 1, z1 + 4), 0, |_, _| COBBLE);
    // ---- the yard
    k.floor((cx - 2, 0, cx + 2, z0), 0, |x, z| if (x - cx).abs() == 2 { RUSTIC_DARK } else if (x + z) % 7 == 0 { GRAVEL } else { COBBLE });
    for x in [cx - 5, cx + 8] {
        k.fill((x, 1, 1), (x, 4, 1), st(STEEL_DARK, shape::POST));
        k.put(x, 5, 1, st(LANTERN, 0));
    }
    k.prop(p::BENCH, cx as f32 - 5.6, 1.0, 5.5, 1.0);
    k.entry(cx, 0);
}

fn stamps(k: &mut Work) {
    // eight iron feet, and never all of them off the ground at once. Whoever lives near it wakes up when it stops
    k.sheet(48, 4);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let poor = k.o.tier < 2;
    let wall = if poor { k.pick(&[CORRUGATED_RUST, GREY_WOOD, SIDING_PEELING]) } else { k.pick(&[BATTEN_DARK, SPRUCE, RIVETED]) };
    let roof = if poor { CORRUGATED_RUST } else { k.pick(&[CORRUGATED, ROOF_RUST, CORRUGATED_RUST]) };
    let post = MINE_TIMBER;
    // three roofs, one behind the other and higher, the way it comes down through it: where from and to, front to
    // back, and the height of the eaves
    let steps = [(2, w - 3, 5, 13, 11), (4, w - 5, 14, 21, 22), (7, w - 8, 22, 28, 32)];
    let top = |z: i32, (_, _, z0, _, y): (i32, i32, i32, i32, i32)| y + (z - z0) / 2;
    for (i, s) in steps.into_iter().enumerate() {
        let (x0, x1, z0, z1, _) = s;
        for z in z0..=z1 {
            let t = top(z, s);
            for x in x0..=x1 {
                let side = x == x0 || x == x1;
                let front = z == z0 && i > 0;
                let back = z == z1 && (i == 2 || x < steps[i + 1].0 || x > steps[i + 1].1);
                k.put(x, 0, z, if (x + z) % 4 == 0 { GRAVEL } else { DEEP_COBBLE });
                for y in 1..t {
                    let timber = (side && (z - z0) % 4 == 0) || ((front || back) && (x - x0) % 5 == 0) || y == t - 1;
                    let bay = if side { (z - z0) % 4 } else { (x - x0) % 5 };
                    let glass = if front { t - y == 3 || t - y == 4 } else { y % 8 == 4 || y % 8 == 5 } && bay == 2 || front && bay == 3 && (t - y == 3 || t - y == 4);
                    let skin = side || back || front && y >= top(z - 1, steps[i - 1]) - 1;
                    k.put(x, y, z, if !skin { AIR } else if timber { post } else if glass { GLASS_AMBER } else if y == 1 { DEEP_COBBLE } else { wall });
                }
            }
            for x in x0 - 1..=x1 + 1 {
                let flat = (z - z0) % 2 == 0;
                k.put(x, t, z, if flat { st(roof, shape::SLAB) } else { roof });
                if flat {
                    k.soft(x, t - 1, z, if x < x0 || x > x1 { KEEP } else { roof });
                }
            }
        }
        for x in x0 - 1..=x1 + 1 {
            k.put(x, top(z0, s) - 1, z0 - 1, st(roof, shape::SLAB_TOP));
        }
    }
    // ---- floors in it, and stairs
    let floors = [(9, 12), (18, 14), (27, 22)];
    for (y, z0) in floors {
        for z in z0..28 {
            let (x0, x1, ..) = steps[if z < 14 { 0 } else if z < 22 { 1 } else { 2 }];
            for x in x0 + 1..x1 {
                k.put(x, y, z, if (x + z) % 9 == 0 { GREY_WOOD } else { SPRUCE });
            }
        }
    }
    for x in 3..w - 3 {
        k.soft(x, 10, 12, st(SPRUCE_LOG, shape::FENCE));
    }
    let (sx0, sx1) = (steps[1].0, steps[1].1);
    k.switchback((steps[2].0 + 1, 26), E, 9, 0, 27, SPRUCE, MINE_TIMBER);
    k.put(steps[2].1 - 1, 10, 26, AIR);
    k.put(steps[2].0 + 1, 19, 26, AIR);
    for y in [18, 27] {
        // (a rail along the well of it)
        for x in steps[2].0 + 1..steps[2].1 {
            let landing = if y == 18 { x < steps[2].0 + 3 } else { x > steps[2].1 - 3 };
            if !landing {
                k.soft(x, y + 1, 25, st(SPRUCE_LOG, shape::FENCE));
            }
        }
    }
    for x in steps[2].0 + 1..steps[2].1 - 2 {
        k.soft(x, 10, 25, st(SPRUCE_LOG, shape::FENCE));
    }
    // ---- the batteries: posts, two rails to run between, and the feet
    let order = [0, 4, 2, 6, 1, 5, 3, 7];
    let xs = [3, 5, 7, 9, w - 10, w - 8, w - 6, w - 4];
    for x in [2, 10, w - 11, w - 3] {
        k.fill((x, 0, 4), (x, 10, 4), DARK_LOG);
        k.fill((x, 0, 7), (x, 10, 7), DARK_LOG);
        k.fill((x, 1, 5), (x, 2, 6), DARK_LOG);
        k.put(x, 10, 5, DARK_LOG);
        k.put(x, 10, 6, DARK_LOG);
    }
    for (a, b) in [(2, 10), (w - 11, w - 3)] {
        for y in [6, 9] {
            k.fill((a, y, 4), (b, y, 4), st(DARK_LOG, shape::BEAM_X));
            k.fill((a, y, 7), (b, y, 7), st(DARK_LOG, shape::BEAM_X));
        }
        k.fill((a + 1, 1, 5), (b - 1, 1, 6), RIVETED);
        k.fill((a + 1, 2, 4), (b - 1, 2, 4), st(GRATE, shape::PANE));
        k.fill((a + 1, 1, 4), (b - 1, 1, 4), RUST_HEAVY);
        k.fill((a + 1, 2, 7), (b - 1, 3, 7), st(RIVETED, shape::PANEL + N as u16));
        // copper, with quicksilver on it, and water running over
        for x in a + 1..b {
            k.put(x, 1, 3, st(COPPER, shape::STAIR + S as u16));
            k.put(x, 1, 2, st(COPPER, shape::SLAB));
            k.put(x, 0, 1, WATER);
            k.put(x, 0, 0, st(GREY_WOOD, 0));
        }
        let b = (0..=b - a - 2).flat_map(|i| {
            let i = i as i16;
            let mut s = vec![([i, 0, 0], st(DARK_LOG, shape::BEAM_X))];
            if i % 2 == 0 {
                s.push(match (i / 2) % 4 { 0 => ([i, 1, 0], st(RIVETED, shape::POST)), 1 => ([i, 0, 1], st(RIVETED, shape::BEAM_Z)), 2 => ([i, -1, 0], st(RIVETED, shape::POST)), _ => ([i, 0, -1], st(RIVETED, shape::BEAM_Z)) });
            }
            s
        });
        k.mover(v(a as f32 + 1.5, 7.5, 7.5), Motion::Spin { axis: 0, rate: 0.42 }, b.collect());
    }
    for (i, x) in xs.into_iter().enumerate() {
        let mut b = vec![([0, 0, 0], STEEL_DARK), ([0, 1, 0], RIVETED), ([0, 4, 0], BRASS)];
        b.extend([2, 3, 5, 6].map(|y| ([0, y, 0], st(IRON, shape::POST))));
        k.mover(v(x as f32 + 0.5, 2.5, 5.5), Motion::Slide { axis: 1, far: 2.0, every: 2.4, rest: 0.05, late: order[i] as f32 / 8.0 }, b);
        // a chute to each, from the bins
        for (y, z) in [(9, 11), (8, 10), (7, 9), (6, 8)] {
            k.soft(x, y, z, st(RUST_PLATE, shape::STAIR + S as u16));
        }
    }
    for x in 3..w - 3 {
        if !(11..=w - 12).contains(&x) {
            k.put(x, 10, 11, RUST_PLATE);
            k.put(x, 11, 11, st(ORE_COPPER, shape::SLAB));
        }
    }
    // ---- what drives it
    let ex = w - 6;
    k.fill((ex, 1, 10), (ex, 4, 11), RIVETED);
    k.mover(v(w as f32 - 1.5, 5.5, 11.5), Motion::Spin { axis: 0, rate: 0.21 }, wheel(4, RUST_HEAVY, STEEL_DARK));
    k.fill((w - 3, 5, 11), (w - 3, 5, 11), BRASS);
    k.bench(ST_GENERATOR, 4, 1, 11, E);
    k.bench(ST_WORKBENCH, sx1 - 1, 1, 16, W);
    k.bench(ST_WORKBENCH, sx1 - 1, 1, 19, W);
    k.door(steps[2].1, 1, 24, E, DOOR_PLANK);
    k.prop(p::BARREL, 3.8, 1.0, 9.0, 0.0);
    k.prop(p::ORE_CART, cx as f32 - 3.0, 1.0, 17.5, 0.0);
    k.prop(p::ORE_CART, cx as f32 + 0.6, 1.0, 18.5, 0.3);
    k.place("workshop", (3, 9, w - 4, 20), 1);
    // the picking floor: what is not wanted is thrown out by hand
    k.fill((cx - 4, 10, 16), (cx + 4, 10, 16), st(RUST_PLATE, shape::SLAB_TOP));
    for i in 0..5 {
        k.prop(p::STOOL, cx as f32 - 3.3 + i as f32 * 1.9, 10.0, 17.5, 0.0);
        k.prop(p::STOOL, cx as f32 - 3.3 + i as f32 * 1.9, 10.0, 15.4, 2.0);
    }
    for x in cx - 4..=cx + 4 {
        if x % 2 == 0 {
            k.put(x, 11, 16, st(ORE_COPPER, shape::CARPET));
        }
    }
    k.room_from("store", (steps[2].0 + 1, 22, steps[2].1 - 1, 24), 10, 18, &[(cx, 21)]);
    k.place("workshop", (sx0 + 1, 14, sx1 - 1, 20), 10);
    // the bins, and over everything the foreman, who can see who is not at it
    k.fill((sx0 + 1, 19, 14), (sx1 - 1, 19, 14), RUST_PLATE);
    for i in 0..3 {
        k.supper(p::TABLE, sx0 as f32 + 4.0 + i as f32 * 5.0, 19.0, 17.6, true, p::STOOL, &[p::MEAL, p::TANKARD]);
    }
    k.bench(ST_STOVE, sx1 - 1, 19, 18, W);
    k.place("messhall", (sx0 + 1, 15, sx1 - 1, 20), 19);
    k.room_from("office", (steps[2].0 + 1, 23, steps[2].1 - 1, 24), 28, 32, &[(steps[2].1 - 1, 25)]);
    // ---- the skip that brings it up
    let hx = steps[2].1 + 2;
    for z in [23, 26] {
        k.fill((hx - 1, 0, z), (hx - 1, 39, z), st(STEEL_DARK, shape::POST));
        k.fill((hx + 1, 0, z), (hx + 1, 39, z), st(STEEL_DARK, shape::POST));
        for y in (6..39).step_by(6) {
            k.put(hx, y, z, st(STEEL_DARK, shape::BEAM_X));
        }
    }
    k.fill((hx - 1, 40, 23), (hx + 1, 40, 26), STEEL_DARK);
    k.fill((hx, 40, 24), (hx, 40, 25), AIR);
    k.mover(v(hx as f32 + 0.5, 1.5, 25.5), Motion::Slide { axis: 1, far: 31.0, every: 26.0, rest: 0.12, late: 0.0 }, vec![([0, 0, 0], RUST_PLATE), ([0, 0, -1], RUST_PLATE), ([0, 1, 0], ORE_COPPER), ([0, 1, -1], st(ORE_COPPER, shape::SLAB)), ([0, 2, 0], CHAIN), ([0, 3, 0], CHAIN), ([0, 4, 0], CHAIN)]);
    k.mover(v(hx as f32 + 0.5, 43.5, 25.0), Motion::Spin { axis: 0, rate: 0.16 }, wheel(2, RUST_HEAVY, STEEL_DARK));
    for x in [hx - 1, hx + 1] {
        k.strut((x, 40, 23), (x, 43, 25), st(STEEL_DARK, shape::POST));
        k.strut((x, 40, 26), (x, 43, 25), st(STEEL_DARK, shape::POST));
    }
    // at the back a hatch to every floor, and a beam to let things down by
    let bz = steps[2].3;
    for y in [10, 19, 28] {
        for a in -2..=2i32 {
            for q in 0..=4 {
                if a.abs() == 2 || q == 4 {
                    k.put(cx + a, y + q, bz, post);
                } else {
                    k.put(cx + a, y + q, bz, st(DARK_OAK, 0));
                    k.put(cx + a, y + q, bz + 1, st(if a == 0 { RUST_HEAVY } else { BATTEN_DARK }, shape::PLATE + N as u16));
                }
            }
        }
        k.fill((cx - 2, y - 1, bz + 1), (cx + 2, y - 1, bz + 1), st(post, shape::SLAB_TOP));
        k.put(cx + 2, y + 3, bz + 1, st(LANTERN, 1));
        k.put(cx + 2, y + 4, bz + 1, st(post, shape::SLAB_TOP));
    }
    k.fill((cx, 33, bz - 1), (cx, 33, d - 1), DARK_LOG);
    k.put(cx, 32, bz + 1, st(DARK_LOG, shape::STAIR_TOP + N as u16));
    let mut b: Vec<_> = (1..=18i16).map(|y| ([0, y, 0], CHAIN)).collect();
    b.extend([([0, 0, 0], ROPE_BALE), ([0, -1, 0], ROPE_BALE), ([0, 1, 0], st(ROPE_BALE, shape::SLAB))]);
    k.mover(v(cx as f32 + 0.5, 3.5, d as f32 - 0.5), Motion::Slide { axis: 1, far: 11.0, every: 52.0, rest: 0.2, late: 0.3 }, b);
    for (x, y, z) in [(cx, 9, 9), (cx - 5, 7, 16), (cx + 4, 7, 18), (cx - 3, 16, 19), (cx + 4, 16, 19), (cx - 4, 22, 18), (cx + 4, 22, 18), (cx, 31, 24)] {
        if k.free(x, y, z) {
            k.put(x, y, z, st(LANTERN, 1));
            let mut q = y + 1;
            while k.free(x, q, z) && q < y + 7 {
                k.put(x, q, z, CHAIN);
                q += 1;
            }
        }
    }
    k.floor((11, 0, w - 12, 8), 0, |x, z| if (x * 3 + z) % 5 == 0 { GRAVEL } else { COBBLE });
    k.fill((11, 1, 0), (w - 12, 8, 8), AIR);
    k.sign(cx, 8, 4, N);
    k.fill((11, 9, 4), (w - 12, 9, 4), DARK_LOG);
    k.entry(cx, 0);
    k.storeys = 4;
}

/// A wheel with six spokes and nothing on its rim, on edge, its axle along x.
fn wheel(r: i32, m: Id, hub: Id) -> Vec<([i16; 3], State)> {
    let mut b = vec![];
    for a in -r..=r {
        for c in -r..=r {
            let q = (a as f32).hypot(c as f32);
            let turn = ((c as f32).atan2(a as f32) / std::f32::consts::TAU * 6.0 + 6.0).fract();
            let s = if q < 0.8 { hub } else if q <= r as f32 + 0.35 && q > r as f32 - 0.75 { m } else if q < r as f32 && (turn - turn.round()).abs() * q < 0.55 { st(m, if a.abs() > c.abs() { shape::POST } else { shape::BEAM_Z }) } else { continue };
            b.push(([0, a as i16, c as i16], s));
        }
    }
    b
}

fn beam(k: &mut Work) {
    // the water would be back in a week. It nods at whoever comes in, whoever they are, and it has nodded at five
    // generations of the same family, one of whom it killed
    k.sheet(46, 14);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (x0, x1, z0, z1) = (cx - 5, cx + 5, 12, d - 8);
    k.family(if k.o.tier == 0 { 2 } else { 3 });
    k.s.wall = k.pick(&[[DEEP_COBBLE, COBBLE, FIELD_STONE], [SLATE_ROCK, COBBLE, BROWN_BRICK]][(k.o.tier >= 2) as usize]);
    (k.s.upper, k.s.gable) = (k.s.wall, k.s.wall);
    (k.s.frame, k.s.trim) = (ASHLAR_GREY, ASHLAR_GREY);
    k.s.roof = k.pick(&[ROOF_SLATE, ROOF_SCALE, ROOF_ASH]);
    let (iron, trim) = (STEEL_DARK, DARK_BRICK);
    let ys = vec![0, 7, 14, 21];
    let bob = 17;
    // (the boilers lie behind it, and go up first)
    let (a0, a1, b0, b1) = (x0 + 1, x1 - 1, z1 + 1, d - 2);
    k.block((a0, b0 - 1, a1, b1), 0, 1, Roof::Low, Front::Blank, "", "");
    k.house_with(vec![Wing::new(x0, z0, x1, z1, 3, Roof::Steep)], ys.clone(), Front::Blank, "", "", |s| { s.lined = false; s.back_door = false });
    // the wall that carries it is twice as thick as the rest, and open above
    k.fill((x0, 0, z0 - 1), (x1, bob - 1, z0), k.s.wall);
    for x in x0..=x1 {
        for y in 1..bob {
            if (x == x0 || x == x1) && y % 2 == 0 || y == bob - 1 {
                k.put(x, y, z0 - 1, trim);
            }
        }
    }
    k.fill((cx - 2, bob, z0 - 2), (cx + 2, bob + 7, z0 + 3), AIR);
    k.fill((cx - 2, bob - 1, z0 - 2), (cx + 2, bob - 1, z0), RUSTIC_DARK);
    for y in bob..=bob + 6 {
        for x in [cx - 3, cx + 3] {
            k.put(x, y, z0, trim);
        }
    }
    k.fill((cx - 3, bob + 7, z0), (cx + 3, bob + 7, z0), trim);
    // ---- the beam. One end has the piston on it and the other has the mine
    let (py, pz) = (bob as f32 + 3.5, z0 as f32 + 0.5);
    let reach = 9i16;
    let mut b = vec![];
    for a in -reach..=reach {
        // cast in one piece, deep in the middle, with a knuckle at each end
        let deep = if a.abs() < 5 { 2 } else if a.abs() < 8 || a.abs() == reach { 1 } else { 0 };
        for y in -deep..=deep {
            let hole = deep == 2 && a.abs() > 1 && y == 0;
            b.push(([0, y, a], if hole { st(RIVETED, shape::PANEL + E as u16) } else if y.abs() == deep { RIVETED } else { iron }));
        }
        if deep == 1 && a.abs() < 8 {
            b.push(([0, 2, a], st(RIVETED, shape::SLAB)));
            b.push(([0, -2, a], st(RIVETED, shape::SLAB_TOP)));
        }
    }
    for x in [-1, 1] {
        b.push(([x, 0, reach], BRASS));
        b.push(([x, 0, -reach], BRASS));
        b.push(([x, 1, 0], BRASS));
        b.push(([x, -1, 0], BRASS));
    }
    b.extend([-1, 1].map(|x| ([x, 0, 0], st(BRASS, shape::BEAM_X))));
    let far = 0.17f32;
    let every = 5.2;
    k.mover(v(cx as f32 + 0.5, py, pz), Motion::Swing { axis: 0, far, every, late: 0.75 }, b);
    let lift = 2.0 * reach as f32 * far.sin();
    for q in [-2, 2] {
        k.fill((cx + q, bob, z0), (cx + q, bob + 3, z0), iron);
    }
    // the rod that goes down, and the one that comes up out of the cylinder
    let mz = z0 - reach as i32;
    let rod = (0..32).map(|y| ([0, -y, 0], st(if y % 6 == 5 { iron } else { SPRUCE_LOG }, shape::POST))).collect();
    k.mover(v(cx as f32 + 0.5, py - lift * 0.5, mz as f32 + 0.5), Motion::Slide { axis: 1, far: lift, every, rest: 0.0, late: 0.0 }, rod);
    let cz = z0 + reach as i32;
    let rod = (0..8).map(|y| ([0, -y, 0], st(BRASS, shape::POST))).collect();
    k.mover(v(cx as f32 + 0.5, py - lift * 0.5, cz as f32 + 0.5), Motion::Slide { axis: 1, far: lift, every, rest: 0.0, late: 0.5 }, rod);
    // ---- the hole
    let deep = k.c.below;
    for z in mz - 3..=mz + 3 {
        for x in cx - 3..=cx + 3 {
            let edge = (x - cx).abs() == 3 || (z - mz).abs() == 3;
            for y in 1 - deep..=0 {
                k.put(x, y, z, if edge { if y == 0 { RUSTIC_DARK } else if y % 4 == 0 { MINE_TIMBER } else { SLATE_ROCK } } else if y < 4 - deep { WATER } else { AIR });
            }
            if edge {
                k.put(x, 1, z, st(iron, shape::FENCE));
            }
        }
    }
    for y in (6 - deep..0).step_by(5) {
        k.put(cx - 2, y, mz - 2, st(LANTERN, 0));
        k.put(cx - 2, y - 1, mz - 2, MINE_TIMBER);
    }
    for (a, b) in [(-3, -3), (3, -3), (-3, 3), (3, 3)] {
        k.fill((cx + a, 1, mz + b), (cx + a, 9, mz + b), MINE_TIMBER);
    }
    for (a, b, c, e) in [(-3, -3, 3, -3), (-3, 3, 3, 3)] {
        k.fill((cx + a, 9, mz + b), (cx + c, 9, mz + e), MINE_TIMBER);
        k.fill((cx - 1, 9, mz + b), (cx - 1, 9, mz + b), MINE_TIMBER);
    }
    for q in [-3, 3] {
        k.fill((cx + q, 9, mz - 3), (cx + q, 9, mz + 3), MINE_TIMBER);
    }
    // ---- a stage under the beam, for whoever greases it. He goes out there every two hours, whatever the weather
    let (s0, s1) = (z0 - 5, z0 - 2);
    k.fill((x0, 14, s0), (x1, 14, s1), DARK_OAK);
    k.fill((cx - 1, 14, s0), (cx + 1, 14, s0), DARK_OAK);
    for x in [x0, cx - 3, cx + 3, x1] {
        k.fill((x, 13, s0), (x, 13, s1), st(MINE_TIMBER, 0));
        k.strut((x, 12, s0 + 1), (x, 9, s1), MINE_TIMBER);
    }
    k.rail((x0, s0, x1, s1), 15, st(iron, shape::FENCE));
    k.fill((x0 + 1, 15, s1), (x1 - 1, 15, s1), AIR);
    k.fill((x0 + 2, 15, z0), (x0 + 2, 16, z0), AIR);
    k.door(x0 + 2, 15, z0 - 1, N, DOOR_PLANK);
    k.put(x1 - 1, 16, s1, st(LANTERN, 0));
    k.put(x1 - 1, 15, s1, st(MINE_TIMBER, shape::POST));
    // ---- inside: the cylinder goes up through all of it
    for y in 1..=12 {
        k.disc(cx as f32, cz as f32, 1.6, y, if y % 5 == 1 { BRASS } else { RIVETED });
    }
    k.disc(cx as f32, cz as f32, 1.6, 13, BRASS);
    k.put(cx, 13, cz, AIR);
    for f in [7, 14] {
        k.fill((x0 + 1, f, z0 + 1), (x1 - 1, f, z1 - 1), DARK_OAK);
        k.disc(cx as f32, cz as f32, 1.6, f, if f == 7 { RIVETED } else { AIR });
        k.about(cx as f32, cz as f32, 2.4, 16, 0.0, |c, x, z, _| c.soft(x, f + 1, z, st(BRASS, shape::FENCE)));
    }
    k.fill((cx, 14, z0 + 3), (cx, 14, cz + 1), AIR);
    k.flight((x0 + 1, 1, z0 + 9), N, 7, 1, DARK_OAK, KEEP);
    k.flight((x1 - 1, 8, z0 + 9), N, 7, 1, DARK_OAK, KEEP);
    for z in z0 + 4..=z0 + 9 {
        k.soft(x0 + 2, 8, z, st(BRASS, shape::FENCE));
        k.soft(x1 - 2, 15, z, st(BRASS, shape::FENCE));
    }
    for z in z0 + 3..=cz - 3 {
        for x in [cx - 1, cx + 1] {
            k.soft(x, 15, z, st(BRASS, shape::FENCE));
        }
    }
    k.soft(cx, 15, z0 + 2, st(BRASS, shape::FENCE));
    k.door(cx + 3, 1, z0 - 1, N, DOOR_PLANK);
    k.fill((cx + 3, 1, z0), (cx + 3, 2, z0), AIR);
    k.fill((cx + 2, 3, z0 - 1), (cx + 4, 3, z0 - 1), trim);
    k.bench(ST_GENERATOR, cx + 3, 1, cz, W);
    k.bench(ST_LEVER, cx, 8, cz - 3, N);
    k.prop(p::ARMCHAIR, cx as f32 + 0.5, 8.0, z0 as f32 + 1.6, 2.0);
    k.prop(p::LONGCASE, cx as f32 - 1.6, 8.0, z0 as f32 + 1.3, 2.0);
    k.prop(p::TOOLBOX, x0 as f32 + 1.8, 1.0, z1 as f32 - 0.4, 0.0);
    k.prop(p::BED, x0 as f32 + 1.5, 15.0, z1 as f32 - 1.4, 2.0);
    k.prop(p::TRUNK, x0 as f32 + 3.8, 15.0, z1 as f32 - 0.4, 0.0);
    k.prop(p::DESK, x1 as f32 - 1.6, 15.0, z1 as f32 - 0.4, 0.0);
    k.prop(p::LAMP_TABLE, x1 as f32 - 2.0, 15.85, z1 as f32 - 0.4, 0.0);
    k.fill((cx - 1, 9, z0 + 1), (cx - 1, 10, z0 + 1), GAUGES);
    k.place("control", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 8);
    k.place("keeper", (x0 + 1, cz + 2, x1 - 1, z1 - 1), 15);
    k.place("boiler", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1);
    for (x, y, z) in [(x0 + 2, 6, z0 + 2), (x1 - 2, 6, z1 - 2), (x0 + 2, 13, z1 - 2), (x1 - 2, 13, z0 + 2), (x0 + 2, 19, z1 - 3), (x1 - 2, 19, z1 - 3)] {
        k.soft(x, y, z, st(LANTERN, 1));
    }
    // ---- the boilers behind it, and the stack that has leaned since before anybody
    k.fill((cx - 1, 1, z1), (cx + 1, 3, z1), AIR);
    k.hollow((a0 + 1, b0, a1 - 1, b0), 1, 4);
    for q in [-2, 2] {
        k.bench(ST_GENERATOR, cx + q, 1, b1 - 1, N);
        k.hang(cx + q, 4, b0 + 1, 0, st(LANTERN, 1));
    }
    k.put(cx, 1, b1 - 1, GAUGES);
    k.put(cx, 2, b1 - 1, GAUGES);
    k.prop(p::LOCKER, a0 as f32 + 1.5, 1.0, b0 as f32 + 0.7, 1.0);
    k.prop(p::TRASH, a1 as f32 - 0.4, 1.0, b0 as f32 + 0.6, 0.0);
    k.place("boiler", (a0 + 1, b0, a1 - 1, b1 - 1), 1);
    stack(k, (x1 as f32 + 3.0, z1 as f32 - 1.0), 2.4, 20, 40, DARK_BRICK, if k.o.tier >= 3 { BRASS } else { ASHLAR_GREY });
    for y in 0..20 {
        k.disc(x1 as f32 + 3.0, z1 as f32 - 1.0, 3.1 - y as f32 * 0.02, y, if y == 19 { ASHLAR_GREY } else { k.s.wall });
    }
    k.floor((cx + 2, 0, w - 1, z0 - 2), 0, |x, z| if (x * 5 + z * 3) % 11 == 0 { CINDER } else { COBBLE });
    for x in 0..=1 {
        for z in 4..=10 {
            if (x + z) % 3 > 0 {
                k.put(x, 1, z, st(CINDER, if x == 0 { shape::CUBE } else { shape::SLAB }));
            }
        }
    }
    k.prop(p::BENCH, w as f32 - 1.6, 1.0, z0 as f32 - 4.0, 3.0);
    k.prop(p::BARROW, 2.6, 1.0, 8.5, 0.4);
    k.entry(cx + 5, 0);
    k.storeys = 4;
}

fn ore_bridge(k: &mut Work) {
    // the carts go out by themselves, loaded, and come back by themselves, empty. That is what the slope is for. One
    // of them has always come back with something in it, under a sheet
    k.sheet(40, 4);
    let (w, d) = (k.w, k.d);
    let t = k.o.tier;
    let timber = if t >= 3 { STEEL_DARK } else { MINE_TIMBER };
    let boards = k.pick(&[SPRUCE, GREY_WOOD, DARK_OAK]);
    let skin = if t >= 2 { k.pick(&[BATTEN_DARK, RIVETED, SIDING_RED]) } else { k.pick(&[CORRUGATED_RUST, GREY_WOOD, SIDING_PEELING]) };
    let roof = k.pick(&[CORRUGATED, CORRUGATED_RUST, ROOF_RUST]);
    let y = 14;
    let (x0, x1, back) = (4, 13, d - 3);
    k.floor((2, 0, w - 2, d - 2), 0, |x, z| if (x * 7 + z * 5) % 11 < 3 { CINDER } else if (x + z * 3) % 7 == 0 { COBBLE } else { GRAVEL });
    for z in [8, 14, 20, 26, 32] {
        bent(k, (x0 + 1, x1 - 1), z, y, 2, timber);
    }
    for x in [x0 + 1, 8, x1 - 1] {
        k.fill((x, y - 1, 2), (x, y - 1, back), st(timber, 0));
    }
    // ---- the deck: a line out, a line home, and a plank to walk on
    for z in 2..=back {
        for x in x0..=x1 {
            let over = z < 8 && (5..=9).contains(&x) && z > 2;
            k.put(x, y, z, if over { AIR } else if x == x0 || x == x1 { timber } else { boards });
        }
        for x in [5, 6, 8, 9] {
            if z % 2 == 0 && z >= 8 {
                k.put(x, y, z, timber);
            }
        }
        for x in [5, 8] {
            if z >= 8 {
                k.put(x, y + 1, z, st(RAIL, 0));
                k.put(x + 1, y + 1, z, st(RAIL, 0));
            }
        }
        for x in [x0, x1, 10] {
            k.put(x, y + 1, z, st(if x == 10 { SPRUCE_LOG } else { timber }, shape::FENCE));
        }
    }
    k.rail((x0, 2, x1, back), y + 1, st(timber, shape::FENCE));
    for (x, late, load) in [(5, 0.0, ORE_COPPER), (8, 0.5, CINDER)] {
        let mut c = cart(load, false);
        if x == 8 {
            c.iter_mut().filter(|b| b.0[1] == 2).for_each(|b| b.1 = if b.0[2] == 0 { SAILCLOTH } else { st(SAILCLOTH, shape::SLAB) });
        }
        k.mover(v(x as f32 + 0.5, y as f32 + 1.2, back as f32 - 2.0), Motion::Slide { axis: 5, far: (back - 12) as f32, every: 38.0, rest: 0.08, late }, c);
    }
    // ---- over the street, the house where they are tipped, and the man who writes down how many
    let (a0, a1, b1) = (x0 - 1, x1 + 1, 9);
    for (x, z) in [(a0 + 1, 2), (a1 - 1, 2)] {
        for q in 0..y {
            let out = 2 - 2 * q / y;
            k.put(x + if x < 9 { -out } else { out }, q, z, timber);
            k.put(x + if x < 9 { -out } else { out }, q, z + 5, timber);
        }
        k.strut((x, 7, z), (x, 13, z + 5), timber);
    }
    k.fill((a0, y - 1, 1), (a1, y - 1, 1), timber);
    k.fill((a0, y, 1), (a1, y, 1), boards);
    for z in 1..=b1 {
        for x in a0..=a1 {
            let edge = x == a0 || x == a1 || z == 1 || z == b1;
            for q in 1..=6 {
                let post = (x == a0 || x == a1) && (z == 1 || z == b1 || z == 5);
                k.put(x, y + q, z, if !edge { AIR } else if post || q == 6 { timber } else if q > 2 && q < 5 && ((x + 1) % 4 < 2 || x == a0 || x == a1) { GLASS_AMBER } else { skin });
            }
            if x == a0 || x == a1 {
                k.put(x, y, z, timber);
            }
        }
    }
    for x in 5..=9 {
        k.fill((x, y + 1, b1), (x, y + 5, b1), AIR);
    }
    k.fill((11, y + 1, b1), (12, y + 4, b1), AIR);
    k.roof((a0, 1, a1, b1), y + 6, Roof::Barn, roof, 1);
    close(k, (a0, 1, a1, b1), y + 7, skin);
    k.fill((10, y + 1, 2), (10, y + 1, b1 - 1), st(SPRUCE_LOG, shape::FENCE));
    k.fill((5, y + 1, 8), (9, y + 1, 8), AIR);
    // the hopper that hangs out of it
    for q in 0..7 {
        let e = if q < 4 { 2 } else { 2 - (q - 3) / 2 };
        for z in 3 + (2 - e)..=7 - (2 - e) {
            for x in 7 - e..=7 + e {
                let edge = x == 7 - e || x == 7 + e || z == 3 + 2 - e || z == 7 - 2 + e;
                k.put(x, y - q, z, if edge { if q % 3 == 0 { RUST_HEAVY } else { RUST_PLATE } } else if q > 1 { ORE_COPPER } else { AIR });
            }
        }
    }
    k.fill((6, y - 7, 4), (8, y - 7, 6), st(RUST_HEAVY, shape::SLAB_TOP));
    k.mover(v(7.5, 20.0, 5.5), Motion::Spin { axis: 0, rate: 0.12 }, wheel(2, RUST_HEAVY, BRASS));
    k.prop(p::CART, 7.5, 1.0, 5.0, 0.0);
    k.bench(ST_DESK, 12, y + 1, 4, W);
    k.prop(p::STOOL, 12.6, y as f32 + 1.0, 6.6, 3.0);
    k.prop(p::RADIO, 12.6, y as f32 + 1.95, 4.2, 3.0);
    k.hang(11, y + 6, 5, 1, st(LANTERN, 1));
    k.hang(7, y + 6, 3, 1, st(LANTERN, 1));
    k.place("office", (11, 2, 13, b1 - 1), y + 1);
    // ---- under it, the bays: each kind of stone in its own
    for (i, z) in [10, 16].into_iter().enumerate() {
        let ore = [k.pick(&[ORE_COPPER, ORE_IRON]), k.pick(&[ORE_COAL, ORE_SILVER, ORE_SULFUR])][i];
        for q in [z - 2, z + 4] {
            k.fill((3, 1, q), (9, 3, q), boards);
            k.put(10, 1, q, boards);
            k.put(10, 2, q, st(boards, shape::SLAB));
        }
        k.fill((2, 1, z - 2), (2, 4, z + 4), boards);
        for x in 3..=10 {
            for q in z - 1..=z + 3 {
                let h = (4.6 - (x - 3) as f32 * 0.55 - (q - z - 1).abs() as f32 * 0.4 + ((x * 5 + q * 3) % 4) as f32 * 0.25).max(0.0);
                for e in 1..=h as i32 {
                    k.put(x, e, q, if (x + e + q) % 3 == 0 { COBBLE } else { ore });
                }
                if h.fract() > 0.5 {
                    k.put(x, h as i32 + 1, q, st(ore, shape::SLAB));
                }
            }
        }
    }
    // ---- and at the back the carters live, with it going over their heads
    let (h0, h1, hz0, hz1) = (3, 12, 21, 33);
    for z in hz0..=hz1 {
        for x in h0..=h1 {
            let edge = x == h0 || x == h1 || z == hz0 || z == hz1;
            for q in 1..y - 1 {
                let post = edge && ((x == h0 || x == h1) && (z == hz0 || z == hz1 || (z - hz0) % 4 == 0) || q == 6);
                let pane = (q == 3 || q == 4 || q == 9 || q == 10) && ((x == h0 || x == h1) && (z - hz0) % 4 == 2 || (z == hz0 || z == hz1) && (x == 5 || x == 10));
                k.put(x, q, z, if post { timber } else if pane { GLASS_AMBER } else if edge { if q == 1 { DEEP_COBBLE } else { skin } } else { AIR });
            }
            k.put(x, 0, z, if edge { DEEP_COBBLE } else { boards });
            k.put(x, 6, z, if edge { timber } else { boards });
            k.put(x, y - 1, z, if edge { timber } else { boards });
        }
    }
    k.flight((h0 + 1, 1, hz0 + 4), S, 6, 1, boards, KEEP);
    for z in hz0 + 4..=hz0 + 8 {
        k.soft(h0 + 2, 7, z, st(SPRUCE_LOG, shape::FENCE));
    }
    k.soft(h0 + 1, 7, hz0 + 3, st(SPRUCE_LOG, shape::FENCE));
    k.door(h1, 1, hz0 + 3, E, DOOR_PLANK);
    k.bench(ST_WORKBENCH, h1 - 1, 1, hz1 - 2, W);
    k.mover(v(7.5, 3.5, hz1 as f32 - 1.5), Motion::Spin { axis: 0, rate: 0.12 }, wheel(2, STEEL_DARK, BRASS));
    for x in [6, 9] {
        k.fill((x, 1, hz1 - 2), (x, 3, hz1 - 2), timber);
    }
    k.fill((6, 1, hz1 - 4), (9, 1, hz1 - 4), st(timber, shape::FENCE));
    k.supper(p::TABLE, 8.0, 1.0, hz0 as f32 + 3.6, true, p::STOOL, &[p::TANKARD, p::BREAD]);
    k.prop(p::BARREL, h0 as f32 + 1.8, 1.0, hz0 as f32 + 1.6, 0.0);
    k.hang(8, 5, hz0 + 4, 0, st(LANTERN, 1));
    k.hang(8, 5, hz1 - 5, 0, st(LANTERN, 1));
    k.place("messhall", (h0 + 1, hz0 + 1, h1 - 1, hz1 - 5), 1);
    for i in 0..4 {
        k.prop(p::BUNK, h1 as f32 - 1.0, 7.0, hz0 as f32 + 1.8 + i as f32 * 2.6, 3.0);
        k.prop(p::TRUNK, h0 as f32 + 4.0, 7.0, hz0 as f32 + 1.8 + i as f32 * 2.6, 1.0);
    }
    k.hang(7, 12, hz0 + 3, 1, st(LANTERN, 1));
    k.hang(7, 12, hz1 - 3, 1, st(LANTERN, 1));
    k.place("dorm", (h0 + 1, hz0 + 1, h1 - 1, hz1 - 1), 7);
    // ---- up to the deck
    k.switchback((x1 + 3, 23), S, 7, 0, y, boards, timber);
    for z in [22, 32] {
        for x in [x1 + 1, x1 + 4] {
            k.fill((x, 0, z), (x, y + 2, z), timber);
        }
        k.fill((x1 + 1, y + 2, z), (x1 + 4, y + 2, z), timber);
    }
    k.put(x1 + 1, y, 23, boards);
    k.put(x1, y + 1, 23, AIR);
    k.put(x1 + 1, y + 1, 23, AIR);
    k.fill((x1 + 2, y + 1, 22), (x1 + 3, y + 1, 22), st(timber, shape::FENCE));
    k.floor((x1 + 1, 0, x1 + 4, 22), 0, |_, _| COBBLE);
    k.fill((x1 + 1, 1, 23), (x1 + 1, 3, 23), AIR);
    for (x, q, z) in [(x1, y + 2, 14), (x1, y + 2, 30), (x0, y + 2, 20), (x0, y + 2, back)] {
        k.put(x, q, z, st(timber, shape::POST));
        k.put(x, q + 1, z, st(LANTERN, 0));
    }
    k.prop(p::BENCH, x1 as f32 - 0.6, y as f32 + 1.0, 18.5, 3.0);
    k.prop(p::ORE_CART, 15.0, 1.0, 15.0, 0.4);
    k.prop(p::CRATE_S, 16.4, 1.0, 11.5, 0.2);
    k.place("warehouse", (11, 8, 16, 20), 1);
    k.sign(9, y + 3, 0, N);
    k.floor((10, 0, 14, 8), 0, |_, _| COBBLE);
    k.entry(12, 0);
    k.storeys = 3;
}

fn mushrooms(k: &mut Work) {
    // what else will grow down there. They wear cloths over their mouths, and do not go in alone. It did best in the
    // third bed from the end, the year somebody did not come up, and nobody has turned that bed since
    k.sheet(34, 13);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let brick = k.pick(&[BROWN_BRICK, DARK_BRICK, BRICK_LONG]);
    let (z0, z1) = (7, d - 3);
    let vault = |x: i32, y: i32| ((x - cx) as f32 / 7.4).hypot(y as f32 / 7.2) <= 1.0;
    k.hull((0, 1, z0), (w - 1, 8, z1), |x, y, z| (z0..=z1).contains(&z) && y >= 1 && vault(x, y), |x, y, z| if (x * 7 + y * 3 + z * 5).rem_euclid(9) < 2 + (z > 16) as i32 * 2 { MOSS } else if (z - z0) % 5 == 0 { RUSTIC_DARK } else { brick });
    k.soften((0, 2, z0), (w - 1, 8, z1));
    k.floor((cx - 7, z0, cx + 7, z1), 0, |x, z| if (x + z) % 5 == 0 { MOSSY_BRICK } else { STONE_BRICK });
    // the end of it that people see: a wall with shoulders, a door for barrows, two eyes to breathe through
    for x in cx - 8..=cx + 8 {
        let a = (x - cx).abs();
        let h = [12, 12, 11, 11, 9, 9, 7, 7, 5][a as usize];
        for y in 0..=h {
            k.put(x, y, z0, if y == h { RUSTIC_DARK } else if y == 1 || a == 8 { DEEP_COBBLE } else { brick });
        }
        k.soft(x, h + 1, z0, st(RUSTIC_DARK, shape::SLAB));
    }
    for (x, y) in [(cx - 5, 5), (cx + 5, 5), (cx, 9)] {
        k.about(x as f32, y as f32, 1.5, 12, 0.0, |c, a, b, _| c.put(a, b, z0, RUSTIC_DARK));
        k.fill((x - 1, y, z0), (x + 1, y, z0), st(WROUGHT, 0));
        k.fill((x, y - 1, z0), (x, y + 1, z0), st(WROUGHT, 0));
    }
    k.fill((cx - 2, 1, z0), (cx + 2, 4, z0), RUSTIC_DARK);
    k.fill((cx - 1, 1, z0), (cx + 1, 3, z0), AIR);
    for q in [-1, 1] {
        k.put(cx + q * 2, 1, z0 - 1, st(BATTEN_DARK, shape::PLATE + if q < 0 { E } else { W } as u16));
    }
    // ---- four lungs. The hats turn out of the wind
    for (x, z, h) in [(cx - 9, z0 + 4, 13), (cx + 9, z0 + 4, 11), (cx - 9, z1 - 4, 10), (cx + 9, z1 - 4, 14)] {
        k.fill((x - 1, 0, z - 1), (x + 1, h, z + 1), brick);
        k.fill((x - 1, h, z - 1), (x + 1, h, z + 1), RUSTIC_DARK);
        k.fill((x - 1, 1, z - 1), (x + 1, 1, z + 1), RUSTIC_DARK);
        for q in (3..h - 1).step_by(3) {
            for (a, b) in DIR {
                k.put(x + a, q, z + b, VENT);
            }
        }
        k.put(x, h, z, st(RIVETED, shape::POST));
        let hat = vec![([0, 0, 0], st(RIVETED, shape::POST)), ([0, 1, 0], CORRUGATED), ([0, 1, 1], CORRUGATED), ([0, 2, 0], st(CORRUGATED, shape::SLAB)), ([0, 2, 1], st(CORRUGATED, shape::SLAB)), ([1, 1, 0], st(CORRUGATED, shape::STAIR + W as u16)), ([-1, 1, 0], st(CORRUGATED, shape::STAIR + E as u16)), ([0, 1, -1], st(BASALT, shape::PANEL + S as u16)), ([0, 1, 2], st(RUST_HEAVY, shape::BEAM_Z)), ([0, 1, 3], st(RUST_HEAVY, shape::PANEL + S as u16))];
        let (rate, back) = (k.r.range(0.03, 0.08), k.r.chance(0.5));
        k.mover(v(x as f32 + 0.5, h as f32 + 1.5, z as f32 + 0.5), Motion::Wind { axis: if back { 4 } else { 1 }, rate }, hat);
    }
    // ---- down
    let low = -11;
    let (vx0, vx1, vz0, vz1) = (cx - 9, cx + 9, z0 + 2, d - 2);
    for z in vz0 - 1..=vz1 {
        for x in vx0 - 1..=vx1 + 1 {
            for y in low..=-1 {
                let edge = x < vx0 || x > vx1 || z < vz0 || z == vz1;
                let bay = (x - cx + 9).rem_euclid(6) - 3;
                let roof = y >= -1 - (bay.abs() - 1).max(0);
                k.put(x, y, z, if edge || roof { if (x * 5 + y * 3 + z * 7).rem_euclid(9) < 2 { MOSSY_BRICK } else { brick } } else if y == low { if (x + z * 3) % 7 == 0 { MUD } else { COBBLE } } else { AIR });
            }
        }
    }
    for x in [cx - 9, cx - 3, cx + 3, cx + 9] {
        for z in (vz0 + 3..vz1).step_by(6) {
            k.fill((x, low + 1, z), (x, -2, z), RUSTIC_DARK);
        }
    }
    // the beds, one over the other, and what is in them
    for (i, x) in [cx - 6, cx, cx + 6].into_iter().enumerate() {
        for z in vz0 + 5..vz1 - 1 {
            if i == 1 && z < vz0 + 9 || (z - vz0) % 6 == 2 {
                continue;
            }
            let dead = i == 1 && (z - vz0) / 6 == 2;
            for a in -1..=1 {
                k.put(x + a, low + 1, z, if a == 0 { PEAT } else { st(SPRUCE, 0) });
                if a != 0 {
                    k.put(x + a, low + 1, z, if (x + z) % 3 == 0 { MYCELIUM } else { PEAT });
                }
                if dead {
                    continue;
                }
                let m = k.pick(&[MUSHROOM_BROWN, MUSHROOM_BROWN, GLOWCAP, AIR]);
                if a != 0 || i != 1 {
                    k.put(x + a, low + 2, z, m);
                }
            }
        }
    }
    // him. His lamp has not gone out
    let (hx, hz) = (cx, vz0 + 14);
    let y = low + 2;
    for (a, b, s) in [(0, 0, st(MYCELIUM, shape::SLAB)), (0, 1, st(MYCELIUM, 0)), (0, 2, st(MYCELIUM, shape::SLAB)), (-1, 1, st(BIO_BONE, shape::CARPET)), (1, 1, st(BIO_BONE, shape::CARPET)), (0, -1, st(BIO_BONE, shape::SLAB))] {
        k.put(hx + a, y, hz + b, s);
    }
    k.put(hx, y + 1, hz + 1, MUSHROOM_BROWN);
    k.put(hx + 1, y, hz - 1, st(LANTERN, 0));
    k.put(hx - 1, y, hz + 2, GLOWCAP);
    // and what came of him: through the vault, through the roof, and it is not finished
    let lean = if k.r.chance(0.5) { 1.0 } else { -1.0 };
    let (sx, sz) = (cx as f32 + 0.5, hz as f32 + 3.5);
    let path = [(v(sx, low as f32 + 2.0, sz), 1.7), (v(sx + lean * 0.6, -3.0, sz + 0.4), 1.5), (v(sx - lean * 0.5, 4.0, sz), 1.7), (v(sx + lean * 1.4, 11.0, sz - 0.8), 1.5), (v(sx + lean * 3.0, 17.0, sz - 1.4), 1.3)];
    k.curve(&path, SHROOM_STEM);
    for i in 0..9 {
        let a = i as f32 / 9.0 * std::f32::consts::TAU;
        k.curve(&[(v(sx, 5.5, sz), 0.9), (v(sx + a.sin() * 3.4, 6.6, sz + a.cos() * 2.6), 0.6), (v(sx + a.sin() * 5.6, 4.4, sz + a.cos() * 4.2), 0.35)], SHROOM_STEM);
    }
    let (mx, my, mz) = (sx + lean * 3.4, 18.0f32, sz - 1.6);
    let ragged = |a: f32| 8.2 + (a * 3.0).sin() * 1.1 + (a * 5.0 + 1.0).sin() * 0.6;
    k.carve(v(mx - 11.0, my - 6.0, mz - 11.0), v(mx + 11.0, my + 5.0, mz + 11.0), |p| {
        let (a, q) = ((p.x - mx).atan2(p.z - mz), (p.x - mx).hypot(p.z - mz));
        let r = ragged(a);
        // a hat that has begun to hang
        let top = my + 3.0 - (q / r).powi(3) * 5.4;
        q <= r && p.y <= top && p.y >= top - 1.6 - (1.0 - q / r) * 1.4
    }, |p| { let q = (p.x - mx).hypot(p.z - mz) / ragged((p.x - mx).atan2(p.z - mz)); if q < 0.30 { MYCELIUM } else if q < 0.56 { DRIPSTONE } else if q > 0.86 { SHROOM_STEM } else { GNEISS } });
    for i in 0..14 {
        // it drips
        let a = i as f32 / 14.0 * std::f32::consts::TAU;
        let r = ragged(a) - 0.6;
        let (x, z) = ((mx + a.sin() * r) as i32, (mz + a.cos() * r) as i32);
        if let Some(y) = (8..my as i32 + 3).find(|y| k.c.is_solid(x, *y, z)) {
            k.soft(x, y - 1, z, st(SHROOM_STEM, shape::THIN));
            if i % 3 == 0 {
                k.soft(x, y - 2, z, st(SHROOM_STEM, shape::THIN));
            }
            if i % 4 == 1 {
                k.put(x, y, z, GLOW_MOSS);
            }
        }
    }
    for (x, y, z, r) in [(cx - 7, 4, z1 - 3, 1.8f32), (cx + 7, 3, z1 - 7, 2.0), (cx + 5, 6, z1 - 2, 1.5), (cx - 5, 6, z0 + 8, 1.4)] {
        k.carve(v(x as f32 - r, y as f32, z as f32 - r), v(x as f32 + r + 1.0, y as f32 + 1.0, z as f32 + r + 1.0), |p| p.y < y as f32 + 1.0 && p.y > y as f32 && (p.x - x as f32 - 0.5).hypot(p.z - z as f32 - 0.5) <= r, |_| st(SHROOM_STEM, shape::SLAB_TOP));
    }
    // ---- the way down, and up here the room where they are looked over, weighed, and packed
    k.flight((cx - 4, -10, z0 + 14), N, 10, 2, STONE_BRICK, COBBLE);
    k.fill((cx - 4, 0, z0 + 4), (cx - 3, 0, z0 + 4), STONE_BRICK);
    for z in z0 + 5..=z0 + 12 {
        for x in [cx - 5, cx - 2] {
            k.soft(x, 1, z, st(DARK_OAK, shape::FENCE));
        }
    }
    for x in cx - 5..=cx - 2 {
        k.soft(x, 1, z0 + 13, st(DARK_OAK, shape::FENCE));
    }
    k.bench(ST_COUNTER, cx + 2, 1, z0 + 4, W);
    k.bench(ST_COMPOST, cx + 4, 1, z0 + 7, W);
    k.bench(ST_COMPOST, cx - 4, low + 1, vz0 + 1, S);
    k.prop(p::SCALE, cx as f32 + 2.5, 2.0, z0 as f32 + 5.5, 3.0);
    for (i, z) in [z0 + 9, z0 + 10, z0 + 11].into_iter().enumerate() {
        k.prop(p::BASKET, cx as f32 + 5.3, 1.0, z as f32 + 0.5, i as f32);
        k.prop(p::CRATE_S, cx as f32 + 4.2, 1.0, z as f32 + 0.5, 0.0);
    }
    k.prop(p::COAT_RACK, cx as f32 - 4.6, 1.0, z0 as f32 + 2.0, 1.0);
    k.prop(p::BENCH, cx as f32 + 4.0, 1.0, z0 as f32 + 1.8, 0.0);
    k.hang(cx, 6, z0 + 3, 1, st(LANTERN, 1));
    k.hang(cx, 6, z0 + 10, 1, st(LANTERN, 1));
    k.place("store", (cx - 5, z0 + 1, cx + 5, z0 + 12), 1);
    k.place("cellar", (vx0, vz0, vx1, vz1 - 1), low + 1);
    for (x, z) in [(vx0 + 1, vz0 + 1), (vx1 - 1, vz0 + 1), (vx0 + 3, vz1 - 1), (vx1 - 3, vz1 - 1)] {
        k.soft(x, -3, z, st(LANTERN, 1));
        k.soft(x, -2, z, CHAIN);
    }
    k.prop(p::STOOL, cx as f32 + 8.6, low as f32 + 1.0, vz0 as f32 + 1.4, 3.0);
    k.prop(p::BUCKET, cx as f32 + 7.6, low as f32 + 1.0, vz0 as f32 + 0.8, 0.0);
    // ---- the yard
    k.floor((cx - 2, 0, cx + 2, z0 - 1), 0, |x, z| if (x + z) % 4 == 0 { MUD } else { COBBLE });
    k.prop(p::BARROW, cx as f32 + 4.4, 1.0, z0 as f32 - 2.0, 1.2);
    k.prop(p::BASKET, cx as f32 + 5.8, 1.0, z0 as f32 - 1.2, 0.0);
    for x in [cx - 4, cx + 7] {
        k.fill((x, 1, 3), (x, 3, 3), st(MINE_TIMBER, shape::POST));
        k.put(x, 4, 3, st(LANTERN, 0));
    }
    k.meadow((0, z1 - 8, w - 1, d - 1), 1, 0.22, &[MUSHROOM_BROWN, GLOWCAP, FERN]);
    k.sign(cx, 7, z0 - 1, N);
    k.entry(cx, 0);
}

fn dead_lamps(k: &mut Work) {
    // whoever goes down hangs up a token and is given a lamp. Whoever does not bring it back is given one here. They
    // burn without being filled. There is one lit already for somebody who had breakfast this morning
    k.sheet(52, 4);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, d - 10);
    let (fx, fz) = (cx as f32, cz as f32);
    let (body, trim) = match k.o.tier { 0 => (RUST_PLATE, RUST_HEAVY), 1 => (RIVETED, COPPER), 2 => (COPPER, BRASS), _ => (BRASS, GILT) };
    let glass = GLASS;
    // ---- the part that holds the oil
    k.disc(fx, fz, 8.6, 0, RUSTIC_DARK);
    k.disc(fx, fz, 6.6, 0, BLACK_MARBLE);
    for (y, r, m) in [(1, 8.2f32, trim), (2, 7.8, body), (3, 7.8, body), (4, 7.8, body), (5, 7.8, body), (6, 7.8, trim), (7, 7.2, body)] {
        k.drum(fx, fz, r, y, y, m);
    }
    k.disc(fx, fz, 7.4, 8, trim);
    // ---- the glass, and the standards round it
    k.drum(fx, fz, 6.2, 9, 18, glass);
    k.disc(fx, fz, 7.4, 19, trim);
    k.about(fx, fz, 7.4, 8, 1.0 / 16.0, |c, x, z, _| {
        for y in 8..=30 {
            c.put(x, y, z, st(trim, if y == 8 || y == 19 || y == 30 { 0 } else { shape::POST }));
        }
    });
    // ---- the gauze, which is what makes it safe
    k.drum(fx, fz, 5.4, 20, 29, st(GRATE, 0));
    for y in [20, 25, 29] {
        k.drum(fx, fz, 5.4, y, y, body);
    }
    k.disc(fx, fz, 7.4, 30, trim);
    k.drum(fx, fz, 5.8, 31, 31, body);
    k.dome(fx, 32, fz, 5.4, 4, body, None);
    k.disc(fx, fz, 1.6, 36, trim);
    // and the ring it was carried by, lying as it fell
    let tilt = if k.r.chance(0.5) { 0.35f32 } else { -0.35 };
    for i in 0..64 {
        let a = i as f32 / 64.0 * std::f32::consts::TAU;
        let (p, q) = (a.sin() * 4.6, 4.4 - a.cos() * 4.6);
        k.ball(v(fx + 0.5 + p * tilt.cos() + q * tilt.sin() * 0.6, 36.6 + q, fz + 0.5 + p * tilt.sin()), v(0.8, 0.8, 0.8), trim);
    }
    k.about(fx, fz, 6.9, 8, 0.0, |c, x, z, _| {
        for y in [9, 20] {
            c.soft(x, y, z, st(LANTERN, 0));
        }
    });
    // ---- floors, and the stair, which goes round the wall behind the lamps
    let floors = [(8, 6.6f32), (19, 5.6), (25, 4.8)];
    for (y, r) in floors {
        k.disc(fx, fz, r, y, if y == 8 { st(TREAD_PLATE, 0) } else { DARK_OAK });
    }
    k.helix((fx, fz), (4.4, 6.0), (0, 8), 13.0, 0.56, body, KEEP);
    k.helix((fx, fz), (3.8, 5.4), (8, 19), 14.0, 0.30, st(GRATE, 0), KEEP);
    for (y, r) in [(8, 6), (19, 6)] {
        k.brink((cx - r, cz - r, cx + r, cz + r), y, st(trim, shape::FENCE));
    }
    k.ladder(cx, cz + 4, 20, 25, S);
    // ---- the wick, and what is on it
    k.disc(fx, fz, 1.3, 9, trim);
    k.fill((cx, 9, cz), (cx, 10, cz), body);
    k.put(cx, 11, cz, EMBER);
    k.flame(v(fx + 0.5, 12.0, fz + 0.5), 2);
    k.about(fx, fz, 2.6, 12, 0.0, |c, x, z, _| c.soft(x, 9, z, st(trim, shape::FENCE)));
    // ---- them
    let mut n = 0;
    for y in [2, 4, 6] {
        k.about(fx, fz, 6.7, 34, 0.0, |c, x, z, _| {
            n += 1;
            if c.get(x, y, z) == AIR && (z > cz - 5 || y > 3) {
                c.put(x, y, z, if (n * 7) % 11 == 3 { st(trim, shape::THIN) } else { st(LANTERN, 1) });
            }
        });
    }
    k.bench(ST_ALTAR, cx, 1, cz + 1, N);
    for q in [-1, 1] {
        k.prop(p::PEW, fx + 0.5 + q as f32 * 2.3, 1.0, fz - 2.4, 2.0);
        k.prop(p::CANDLES, fx + 0.5 + q as f32 * 2.0, 1.0, fz + 1.6, 0.0);
    }
    k.focus(cx, 1, cz, N);
    k.place("shrine", (cx - 5, cz - 5, cx + 5, cz + 2), 1);
    // the book is in the gauze, where it is too light to sleep. The keeper sleeps over it
    k.bench(ST_LECTERN, cx - 2, 20, cz - 2, S);
    k.prop(p::BOOKCASE, fx + 2.8, 20.0, fz - 3.0, 2.0);
    k.prop(p::STOOL, fx + 3.4, 20.0, fz + 0.4, 3.0);
    k.prop(p::BENCH, fx - 3.4, 9.0, fz - 1.4, 1.0);
    k.place("study", (cx - 4, cz - 4, cx + 4, cz + 4), 20);
    k.prop(p::BED, fx - 1.9, 26.0, fz - 1.6, 2.0);
    k.prop(p::TRUNK, fx + 2.2, 26.0, fz - 2.8, 0.0);
    k.prop(p::SIDE_TABLE, fx + 0.3, 26.0, fz - 3.2, 0.0);
    k.prop(p::LAMP_TABLE, fx + 0.3, 26.7, fz - 3.2, 0.0);
    k.place("keeper", (cx - 4, cz - 4, cx + 4, cz + 4), 26);
    k.hang(cx, 24, cz, 0, st(LANTERN, 1));
    k.hang(cx, 30, cz, 1, st(LANTERN, 1));
    // ---- the door, and tokens on both sides of it
    let zf = cz - 8;
    k.fill((cx - 2, 1, zf), (cx + 2, 5, zf + 1), body);
    k.fill((cx - 2, 5, zf - 1), (cx + 2, 5, zf - 1), st(trim, shape::SLAB_TOP));
    k.fill((cx - 1, 1, zf), (cx + 1, 4, zf), AIR);
    k.fill((cx - 1, 1, zf + 1), (cx + 1, 3, zf + 1), body);
    k.fill((cx, 1, zf + 2), (cx, 2, zf + 2), AIR);
    k.door(cx, 1, zf + 1, N, DOOR_STEEL);
    k.floor((cx - 1, 0, cx + 1, zf), 0, |_, _| RUSTIC_DARK);
    for q in [-1, 1] {
        for z in 0..zf {
            k.put(cx + q * 2, 0, z, GRAVEL);
        }
        k.fill((cx + q * 3, 1, 1), (cx + q * 3, 3, 1), st(MINE_TIMBER, shape::POST));
        k.put(cx + q * 3, 4, 1, st(LANTERN, 0));
        k.prop(p::BENCH, (cx + q * 6) as f32 + 0.5, 1.0, 1.6, 2.0);
    }
    k.entry(cx, 0);
    k.storeys = 4;
}

fn powder(k: &mut Work) {
    // it is the second one. The first is what it stands in. The names are on the wall by the door, and the last of them
    // was put up the evening before
    k.sheet(40, 5);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, d / 2 + 1);
    let (fx, fz) = (cx as f32, cz as f32);
    let old = k.pick(&[BLACK_BRICK, DARK_BRICK, DEEP_COBBLE]);
    let stone = k.pick(&[FIELD_STONE, COBBLE, RUSTIC_GREY]);
    let start = k.r.f32() * 6.3;
    // how high the ground and the old wall still stand, going round
    let left = |a: f32| (3.6 + (a * 2.0 + start).sin() * 2.8 + (a * 5.0 + start * 2.0).sin() * 2.0 + (a * 11.0).sin() * 1.1).clamp(0.6, 9.0);
    for z in 0..d {
        for x in 0..w {
            let q = (x as f32 - fx).hypot(z as f32 - fz);
            let a = (x as f32 - fx).atan2(fz - z as f32);
            let way = (x - cx).abs() <= 2 && z < cz;
            if q <= 9.6 {
                k.put(x, 0, z, if way { COBBLE } else if q > 7.5 && (x * 5 + z * 3) % 7 < 2 { ASH } else { CINDER });
            } else if q <= 10.8 && !way {
                let h = left(a);
                for y in 0..=h as i32 {
                    k.put(x, y, z, if (x * 3 + y * 5 + z * 7).rem_euclid(5) == 0 { CINDER } else { old });
                }
                if h.fract() > 0.4 {
                    k.put(x, h as i32 + 1, z, st(old, shape::SLAB));
                }
            } else if q <= 13.4 && !way {
                let h = (2.6 - (q - 11.4).abs() * 1.1 + (a * 6.0 + start).sin() * 0.5).max(0.0);
                for y in 0..=h as i32 {
                    k.put(x, y, z, if y == h as i32 { if (x * 7 + z * 3) % 5 == 0 { COARSE_DIRT } else { GRASS } } else { DIRT });
                }
            } else if way {
                k.put(x, 0, z, if (x + z) % 5 == 0 { GRAVEL } else { COBBLE });
            }
        }
    }
    // a corner of a floor of it, and a doorway with nothing on either side
    for z in cz + 4..=cz + 9 {
        for x in cx + 3..=cx + 9 {
            if (x as f32 - fx).hypot(z as f32 - fz) > 7.4 && (x * 3 + z * 5) % 7 != 0 && k.free(x, 5, z) && (x as f32 - fx).hypot(z as f32 - fz) < 10.0 {
                k.put(x, 5, z, st(old, shape::SLAB));
            }
        }
    }
    k.strut((cx + 5, 4, cz + 5), (cx + 9, 6, cz + 8), TARRED);
    k.strut((cx - 9, 1, cz + 3), (cx - 6, 5, cz + 7), TARRED);
    k.fill((cx - 8, 1, cz - 5), (cx - 8, 5, cz - 5), old);
    k.fill((cx - 6, 1, cz - 7), (cx - 6, 5, cz - 7), old);
    k.strut((cx - 8, 6, cz - 5), (cx - 6, 6, cz - 7), old);
    // ---- the new one: a beehive with walls two thick, and not a nail in it
    let hive = |y: f32| 6.4 * outline(&[(0.0, 1.0), (4.0, 0.97), (7.0, 0.86), (10.0, 0.66), (12.0, 0.45), (13.6, 0.16)], y);
    for y in 0..=13 {
        for z in cz - 8..=cz + 8 {
            for x in cx - 8..=cx + 8 {
                let q = (x as f32 - fx).hypot(z as f32 - fz);
                let r = hive(y as f32);
                if q <= r {
                    let inner = y > 0 && y < 11 && q <= r - 1.9;
                    k.put(x, y, z, if inner { AIR } else if y == 0 { COPPER } else if (x * 5 + y * 3 + z * 7).rem_euclid(13) == 0 { MOSS_ROCK } else { stone });
                }
            }
        }
    }
    k.soften((cx - 8, 4, cz - 8), (cx + 8, 14, cz + 8));
    k.put(cx, 14, cz, COPPER);
    k.disc(fx, fz, 4.2, 0, COPPER);
    // the wall one walks round to get in, so that nothing gets out in a straight line
    let zd = cz - 6;
    k.fill((cx - 2, 1, zd - 4), (cx + 2, 4, zd - 4), stone);
    k.fill((cx - 2, 5, zd - 4), (cx + 2, 5, zd - 4), st(COPPER, shape::SLAB));
    for x in [cx - 1, cx + 1] {
        k.put(x, 3, zd - 5, st(BLACK_MARBLE, shape::PLATE + S as u16));
        k.put(x, 2, zd - 5, st(BLACK_MARBLE, shape::PLATE + S as u16));
    }
    k.put(cx, 3, zd - 5, st(BLACK_MARBLE, shape::PLATE + S as u16));
    k.fill((cx - 4, 0, zd - 5), (cx + 4, 0, zd - 1), COBBLE);
    k.fill((cx - 4, 1, zd - 3), (cx + 4, 3, zd - 1), AIR);
    for x in [cx - 4, cx - 3, cx + 3, cx + 4] {
        k.fill((x, 0, zd - 5), (x, 0, zd - 1), COBBLE);
        k.fill((x, 1, zd - 5), (x, 6, zd - 1), AIR);
    }
    k.fill((cx - 1, 1, zd - 1), (cx + 1, 4, zd), stone);
    k.fill((cx - 1, 4, zd - 1), (cx + 1, 4, zd - 1), COPPER);
    k.fill((cx, 1, zd - 1), (cx, 2, zd + 2), AIR);
    k.door(cx, 1, zd, N, DOOR_GILT);
    // lamps outside, behind glass, shining in
    for (x, z, dx, dz) in [(cx - 6, cz, 1, 0), (cx + 6, cz, -1, 0), (cx, cz + 6, 0, -1)] {
        k.put(x, 3, z, st(LANTERN, 0));
        k.put(x + dx, 3, z + dz, GLASS);
        k.put(x + 2 * dx, 3, z + 2 * dz, AIR);
        k.put(x - dx, 3, z - dz, st(COPPER, shape::PLATE + if dx > 0 { E } else if dx < 0 { W } else { N } as u16));
        k.put(x, 2, z, stone);
        k.put(x, 4, z, stone);
    }
    for i in 0..9 {
        let a = (i as f32 + 1.5) / 11.0 * std::f32::consts::TAU;
        let (x, z) = (fx + 0.5 + a.sin() * 3.4, fz + 0.5 - a.cos() * 3.4);
        if (z - fz - 0.5).abs() > 0.6 {
            k.prop(p::BARREL, x, 1.0, z, a);
            if i % 2 == 0 && i > 0 {
                k.prop(p::BARREL, x, 1.8, z, a + 0.4);
            }
        }
    }
    k.prop(p::STOOL, fx + 0.5, 1.0, fz + 1.2, 0.0);
    k.place("store", (cx - 3, cz - 3, cx + 3, cz + 3), 1);
    // ---- a mast for the lightning to go to instead
    let (mx, mz) = (cx + 8, cz - 6);
    k.fill((mx - 1, 0, mz - 1), (mx + 1, 3, mz + 1), old);
    for y in 4..=32 {
        k.put(mx, y, mz, if y < 24 { st(MINE_TIMBER, if y < 12 { 0 } else { shape::POST }) } else { st(COPPER, shape::THIN) });
    }
    k.put(mx, 33, mz, GOLD);
    for y in 4..24 {
        k.soft(mx + 1, y, mz, st(COPPER, shape::PLATE + W as u16));
    }
    // a red flag, when it is full
    k.mover(v(mx as f32 + 0.5, 20.5, mz as f32 - 0.3), Motion::Swing { axis: 1, far: 0.35, every: 3.4, late: 0.0 }, (1..=4).flat_map(|z| (0..3).map(move |y| ([0, y, -z], st(CARPET_RED, shape::PANEL + E as u16)))).collect());
    // ---- the guard has a hut and no stove
    let (gx, gz) = (cx - 7, 1);
    k.walls((gx - 2, gz, gx + 2, gz + 4), 1, 4, if k.o.tier < 2 { GREY_WOOD } else { BATTEN_DARK });
    k.hollow((gx - 1, gz + 1, gx + 1, gz + 3), 1, 4);
    k.floor((gx - 2, gz, gx + 2, gz + 4), 0, |_, _| SPRUCE);
    k.put(gx, 3, gz, GLASS_AMBER);
    k.put(gx - 2, 3, gz + 2, GLASS_AMBER);
    k.roof((gx - 2, gz, gx + 2, gz + 4), 5, Roof::Hip, CORRUGATED_RUST, 1);
    k.floor((gx - 2, 5, gx + 2, 5), 0, |_, _| SPRUCE);
    k.fill((gx - 2, 5, gz), (gx + 2, 5, gz + 4), SPRUCE);
    k.door(gx + 2, 1, gz + 2, E, DOOR_PLANK);
    k.bench(ST_GUARD, gx, 1, gz + 1, S);
    k.prop(p::COT, gx as f32 - 0.4, 1.0, gz as f32 + 2.9, 1.0);
    k.hang(gx, 4, gz + 2, 0, st(LANTERN, 1));
    k.place("guardpost", (gx - 1, gz + 1, gx + 1, gz + 3), 1);
    k.fill((gx + 3, 0, gz + 1), (cx - 2, 0, gz + 3), COBBLE);
    k.fill((gx + 3, 1, gz + 1), (cx - 3, 4, gz + 3), AIR);
    k.prop(p::BENCH, cx as f32 + 4.6, 1.0, 2.0, 2.0);
    k.fill((cx + 3, 0, 1), (cx + 6, 0, 3), COBBLE);
    k.fill((cx + 3, 1, 1), (cx + 6, 4, 3), AIR);
    k.entry(cx, 0);
}

fn gasworks(k: &mut Work) {
    // it breathes: in all day, and out all night. When it is low the lamps in the street burn blue, and one goes home,
    // because by that light it can be seen who is not breathing
    k.sheet(48, 6);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w - 14, d - 14);
    let (fx, fz) = (cx as f32, cz as f32);
    let brick = k.pick(&[BROWN_BRICK, DARK_BRICK, BRICK_DIAPER]);
    let iron = if k.o.tier >= 2 { STEEL_DARK } else { RUST_HEAVY };
    let holder = k.pick(&[RIVETED, HULL_GREEN, HULL_RED, RUST_PLATE]);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x * 7 + z * 5) % 13 < 4 { CINDER } else { COBBLE });
    // ---- the tank, and what floats in it
    k.disc(fx, fz, 9.4, -5, STONE);
    k.drum(fx, fz, 9.6, -5, 3, brick);
    k.disc(fx, fz, 8.7, -4, WATER);
    for y in -4..=1 {
        k.disc(fx, fz, 8.7, y, WATER);
    }
    k.ring(fx, fz, 8.6, 10.0, 4, RUSTIC_DARK);
    // (two lifts, one out of the other)
    let late = k.r.f32();
    for (r, y, tall, far, lid) in [(8.3f32, 6.5, 9i16, 5.0, false), (7.2, 7.5, 9, 11.0, true)] {
        let mut b = vec![];
        for x in -8..=8i16 {
            for z in -8..=8i16 {
                let q = (x as f32).hypot(z as f32);
                if q > r {
                    continue;
                }
                if q > r - 1.05 {
                    b.extend((-tall..=0).map(|y| ([x, y, z], if y == 0 || y == -5 { iron } else { holder })));
                } else if lid {
                    let up = 1 + (q < 5.0) as i16;
                    b.push(([x, up, z], if q < 1.2 { BRASS } else if (x == 0 || z == 0 || x.abs() == z.abs()) && q > 2.0 { iron } else { holder }));
                    if up == 2 && q > 3.9 {
                        b.push(([x, 1, z], holder));
                    }
                }
            }
        }
        k.mover(v(fx + 0.5, y, fz + 0.5), Motion::Slide { axis: 1, far, every: 150.0, rest: 0.12, late }, b);
    }
    // ---- the frame it goes up and down in, with a walk round the head of it
    let top = 23;
    k.about(fx, fz, 10.2, 12, 1.0 / 24.0, |c, x, z, _| {
        for y in 1..=top {
            c.put(x, y, z, if y % 11 == 1 { RUSTIC_DARK } else { iron });
        }
    });
    for y in [9, 16, top] {
        k.ring(fx, fz, 9.5, 10.6, y, if y == top { iron } else { st(iron, shape::SLAB) });
    }
    let up = k.o.tier >= 2;
    if up {
        k.ring(fx, fz, 9.1, 12.0, top, st(GRATE, 0));
        k.helix((fx, fz), (10.7, 12.2), (0, top), 24.0, 0.53, TREAD_PLATE, KEEP);
        k.hem((cx - 12, cz - 12, cx + 12, cz + 12), top, WROUGHT);
        k.prop(p::BENCH, fx + 0.5, top as f32 + 1.0, fz - 9.4, 0.0);
    }
    // ---- the retort house. They are drawn, raked and charged again every six hours, whoever is ill
    let (x0, x1, z0, z1) = (1, 12, 6, d - 3);
    k.family(3);
    (k.s.wall, k.s.upper, k.s.gable, k.s.roof) = (brick, brick, brick, ROOF_SLATE);
    k.house_with(vec![Wing::new(x0, z0, x1, z1, 1, Roof::Gable)], vec![0, 11], Front::Bay, "", "", |s| { s.lined = false; s.back_door = false });
    k.floor((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 0, |x, z| if (x + z) % 6 == 0 { ASH } else { PAVER_DARK });
    let ridge = peak(&k.c, (x0 + x1) / 2, (z0 + z1) / 2).unwrap_or(18);
    k.fill((x0 + 3, ridge - 1, z0 + 4), (x1 - 3, ridge + 1, z1 - 4), CORRUGATED);
    for z in z0 + 5..z1 - 4 {
        for x in [x0 + 3, x1 - 3] {
            k.put(x, ridge, z, if z % 2 == 0 { VENT } else { CORRUGATED });
        }
    }
    k.roof((x0 + 3, z0 + 4, x1 - 3, z1 - 4), ridge + 2, Roof::Low, CORRUGATED_RUST, 1);
    k.smoke(x0 + 4, ridge + 3, z0 + 8);
    // the bench of them: three high, all along one wall
    let (rz0, rz1) = (z0 + 4, z1 - 3);
    k.fill((x0 + 1, 1, rz0), (x0 + 3, 8, rz1), BLACK_BRICK);
    for z in rz0..=rz1 {
        k.put(x0 + 3, 8, z, RUSTIC_DARK);
        for (i, y) in [2, 4, 6].into_iter().enumerate() {
            if (z - rz0) % 2 == 1 {
                let open = (z * 3 + i as i32 * 5) % 7 == 0;
                k.put(x0 + 3, y, z, if open { MAGMA } else { RIVETED });
                if !open {
                    k.put(x0 + 4, y, z, st(RIVETED, shape::PLATE + W as u16));
                }
            }
        }
        if (z - rz0) % 4 == 0 {
            k.fill((x0 + 4, 1, z), (x0 + 4, 9, z), st(iron, shape::POST));
        }
    }
    for y in [9, 10] {
        k.fill((x0 + 3, y, rz0), (x0 + 3, y, rz1), st(PIPES_BRASS, shape::BEAM_Z));
    }
    for z in [rz0 + 3, rz0 + 9, rz0 + 15] {
        if z < rz1 {
            k.put(x0 + 4, 1, z, st(EMBER, shape::SLAB));
            k.put(x0 + 5, 1, z, st(CINDER, shape::CARPET));
        }
    }
    k.bench(ST_GENERATOR, x1 - 1, 1, z0 + 4, W);
    k.bench(ST_FORGE, x1 - 1, 1, z0 + 9, W);
    k.bench(ST_WORKBENCH, x1 - 1, 1, z1 - 4, W);
    k.prop(p::BARROW, x1 as f32 - 2.6, 1.0, z0 as f32 + 7.0, 1.4);
    k.prop(p::BARROW, x1 as f32 - 2.4, 1.0, z0 as f32 + 14.0, 0.6);
    k.prop(p::BENCH, x1 as f32 - 0.6, 1.0, z0 as f32 + 12.4, 3.0);
    k.prop(p::BARREL, x1 as f32 - 0.6, 1.0, z1 as f32 - 1.0, 0.0);
    for z in [z0 + 3, z0 + 9, z0 + 15] {
        k.hang(x1 - 4, 10, z, 2, st(LANTERN, 1));
    }
    k.door(x1, 1, z1 - 2, E, DOOR_STEEL);
    k.place("foundry", (x0 + 5, z0 + 1, x1 - 1, z1 - 1), 1);
    for z in [z0 + 6, z0 + 13] {
        stack(k, (x0 as f32 + 1.0, z as f32), 1.2, 10, ridge + 9, brick, iron);
    }
    // ---- what comes off it is washed, and cooled, and sent across
    let (tx, tz) = (15, d - 4);
    for y in 0..=18 {
        k.disc(tx as f32, tz as f32, 2.0, y, if y % 6 == 0 { BRASS } else { RUST_PLATE });
    }
    k.dome(tx as f32, 19, tz as f32, 2.2, 2, BRASS, Some(st(iron, shape::THIN)));
    let pipe = |k: &mut Work, pts: &[(i32, i32, i32)]| {
        for q in pts.windows(2) {
            k.strut(q[0], q[1], RIVETED);
        }
        for q in pts {
            k.put(q.0, q.1, q.2, BRASS);
        }
    };
    pipe(k, &[(x0 + 3, 10, rz1), (x0 + 3, 10, tz), (tx - 2, 10, tz)]);
    pipe(k, &[(tx + 2, 14, tz), (cx - 6, 14, tz), (cx - 5, 14, cz + 8), (cx - 5, 4, cz + 8)]);
    k.mover(v(tx as f32 + 0.5, 12.5, tz as f32 - 2.2), Motion::Spin { axis: 2, rate: 0.09 }, vec![([0, 0, 0], BRASS), ([1, 0, 0], st(BRASS, shape::BEAM_X)), ([-1, 0, 0], st(BRASS, shape::BEAM_X)), ([0, 1, 0], st(BRASS, shape::POST)), ([0, -1, 0], st(BRASS, shape::POST))]);
    // ---- what is too much is burnt, over everybody's heads
    let (hx, hz) = (15, 10);
    k.fill((hx - 1, 0, hz - 1), (hx + 1, 2, hz + 1), brick);
    k.fill((hx, 3, hz), (hx, 27, hz), st(iron, shape::WALL));
    for y in [8, 15, 22] {
        k.put(hx, y, hz, BRASS);
        for (a, b) in [(-4, 0), (4, 0), (0, -4), (0, 4)] {
            if y == 22 {
                k.garland(v(hx as f32 + 0.5, 22.0, hz as f32 + 0.5), v((hx + a) as f32 + 0.5, 2.5, (hz + b) as f32 + 0.5), 0.3, CHAIN, 0, KEEP);
            }
        }
    }
    k.put(hx, 28, hz, EMBER);
    k.flame(v(hx as f32 + 0.5, 29.0, hz as f32 + 0.5), 1);
    // ---- the office, with the dial on it that tells the town how long it has
    let (ox0, ox1, oz0, oz1) = (17, 25, 1, 7);
    k.block((ox0, oz0, ox1, oz1), 0, 1, Roof::Hip, Front::House, "one:control", "");
    let mx = (ox0 + ox1) / 2;
    let dial = peak(&k.c, mx, (oz0 + oz1) / 2).unwrap_or(9);
    for y in 0..=6 {
        for x in -3..=3i32 {
            let q = (x as f32).hypot(y as f32 - 3.0);
            if q <= 3.3 {
                k.put(mx + x, dial - 1 + y, oz0 + 2, if q > 2.4 { BRASS } else if y > 3 && x < -1 { GLAZED_OXBLOOD } else { PLASTER_WHITE });
                k.put(mx + x, dial - 1 + y, oz0 + 3, BRASS);
            }
        }
    }
    k.mover(v(mx as f32 + 0.5, dial as f32 + 2.5, oz0 as f32 + 1.7), Motion::Swing { axis: 2, far: 1.1, every: 150.0, late: late - 0.25 }, vec![([0, 0, 0], st(STEEL_DARK, shape::THIN)), ([0, 1, 0], st(STEEL_DARK, shape::THIN)), ([0, 2, 0], st(STEEL_DARK, shape::THIN))]);
    for (x, z) in [(15, 2), (28, 3), (w - 2, 3)] {
        k.fill((x, 1, z), (x, 4, z), st(iron, shape::POST));
        k.put(x, 5, z, st(LANTERN, 0));
    }
    k.prop(p::BENCH, 31.5, 1.0, 2.6, 2.0);
    k.cone(w as f32 - 4.0, 1, 5.0, 3.4, 4, 1.0, ORE_COAL, None);
    k.sign((x0 + x1) / 2, 9, z0 - 1, N);
    k.entry(13, 0);
    k.storeys = 2;
}

fn skull(k: &mut Work) {
    // the ninth level broke into it. It took two years to bring up, and four of them sleep in it still. There was a
    // third eye, over the other two; that one was shut from inside, and has been riveted over from without
    k.sheet(32, 6);
    let w = k.w;
    let cx = w / 2;
    let fx = cx as f32;
    let (bone, dark, tooth) = (k.pick(&[BIO_BONE, LIMESTONE, ADOBE_WHITE]), DRIPSTONE, CHALK);
    let top = |z: f32| outline(&[(3.0, 8.8), (4.6, 10.0), (9.0, 10.8), (12.4, 11.6), (13.0, 17.6), (17.0, 19.4), (22.0, 19.0), (26.0, 15.6), (28.0, 11.0), (29.0, 7.0)], z);
    let half = |z: f32| outline(&[(3.0, 2.6), (5.0, 3.8), (9.0, 4.4), (12.4, 6.2), (13.0, 9.6), (18.0, 10.4), (22.0, 10.0), (26.0, 7.8), (28.0, 5.0), (29.0, 2.6)], z);
    let low = |z: f32| outline(&[(3.0, 6.2), (9.0, 6.0), (13.0, 5.6), (16.5, 1.4), (17.5, 0.0), (29.0, 0.0)], z);
    let inside = |x: i32, y: i32, z: i32| {
        let zf = z as f32 + 0.5;
        if !(3..29).contains(&z) || y < 0 {
            return false;
        }
        let (a, b) = (low(zf), top(zf));
        let mid = (a + b) * 0.5;
        let q = (y as f32 + 0.5 - mid) / ((b - a) * 0.5);
        let q = if q < 0.0 && z > 15 { q * 0.55 } else { q };
        ((x - cx) as f32 / half(zf)).abs().powf(2.7) + q.abs().powf(2.7) <= 1.0
    };
    k.hull((0, 0, 2), (w - 1, 20, 29), inside, |x, y, z| {
        // a seam, and two bands of iron where it broke on the way up
        if z == 8 || z == 21 { RUST_HEAVY } else if ((x - cx) as f32 + (z as f32 * 0.9).sin() * 1.6).abs() < 0.6 && z > 13 { dark } else if (x * 5 + y * 3 + z * 7).rem_euclid(17) == 0 { BIO_BONE } else { bone }
    });
    k.soften((0, 1, 2), (w - 1, 21, 30));
    // ---- what it saw with: two holes one could stand in, and light at the back of them
    let glow = if k.o.tier >= 2 { GLASS_AMBER } else { LATTICE };
    for q in [-1i32, 1] {
        for y in 10..=18 {
            for a in 1..=10 {
                let e = ((a as f32 - 5.6) * 0.92).hypot(y as f32 - 14.2 + (a as f32 - 5.6) * 0.22);
                if e > 4.0 {
                    continue;
                }
                for z in 11..=15 {
                    let x = cx + q * a;
                    if e <= 2.8 {
                        k.put(x, y, z, if z == 15 { glow } else { KEEP });
                    } else if k.c.get(x, y, z) != KEEP {
                        k.put(x, y, z, if e <= 3.4 || z > 13 { dark } else { bone });
                    }
                }
            }
        }
        let f = q as f32;
        // a brow with a horn begun on it, a cheek one could walk behind, and the hinge of the jaw
        k.curve(&[(v(fx + 0.5 + f * 1.6, 15.6, 12.4), 0.8), (v(fx + 0.5 + f * 5.0, 18.0, 11.6), 1.2), (v(fx + 0.5 + f * 9.0, 17.4, 12.6), 1.2), (v(fx + 0.5 + f * 11.4, 19.4, 14.4), 0.8), (v(fx + 0.5 + f * 12.2, 22.4, 16.4), 0.4)], bone);
        k.curve(&[(v(fx + 0.5 + f * 8.4, 10.2, 12.8), 1.0), (v(fx + 0.5 + f * 11.8, 7.4, 16.5), 1.0), (v(fx + 0.5 + f * 10.6, 5.4, 22.0), 1.2)], bone);
        // the lower jaw lies where it dropped
        k.curve(&[(v(fx + 0.5 + f * 10.4, 4.0, 19.0), 1.4), (v(fx + 0.5 + f * 8.6, 1.4, 13.6), 1.1), (v(fx + 0.5 + f * 6.2, 0.7, 7.0), 1.0), (v(fx + 0.5 + f * 3.6, 0.2, 2.6), 0.8)], bone);
        // teeth: how long they are, front to back
        let spike = |k: &mut Work, x: i32, y: i32, z: i32, n: i32, down: i32| {
            for i in 0..n {
                k.put(x, y + down * i, z, st(tooth, if n - i > 2 { shape::CUBE } else if n - i == 2 { shape::POST } else { shape::THIN }));
            }
        };
        for (i, z) in (3..=12).enumerate() {
            let x = cx + q * (half(z as f32 + 0.5) - 0.4).round() as i32;
            let from = (2..9).find(|y| inside(x, *y, z)).unwrap_or(6) - 1;
            let n = [2, 5, 4, 2, 3, 1, 3, 1, 2, 1][i];
            spike(k, x, from, z, n, -1);
            if i == 1 || i == 2 {
                spike(k, x - q, from, z, 1, -1);
            }
            let x = cx + q * outline(&[(3.0, 4.0), (7.0, 6.0), (12.0, 8.0)], z as f32).round() as i32;
            if i % 2 == 0 {
                let y = (0..4).rev().find(|y| k.c.is_solid(x, *y, z)).unwrap_or(0) + 1;
                spike(k, x, y, z, [4, 0, 3, 0, 2, 0, 2, 0, 1, 0][i], 1);
            }
        }
    }
    // the hole it smelled with. The stove draws through it
    for (x, y) in [(-1, 9), (1, 9), (-1, 8), (1, 8), (0, 9), (-1, 10), (1, 10)] {
        for z in 3..=4 {
            if k.c.get(cx + x, y, z) != KEEP {
                k.put(cx + x, y, z, if z == 4 { BASALT } else { KEEP });
            }
        }
    }
    for y in 0..3 {
        for x in -1..=1i32 {
            let z = (3..20).find(|z| k.c.is_solid(cx + x, 16 + y, *z)).unwrap_or(15);
            k.put(cx + x, 16 + y, z, if (x, y) == (0, 1) { RUST_HEAVY } else { RIVETED });
        }
    }
    k.smoke(cx, 10, 2);
    // ---- its neck goes on, down, into the hill
    for i in 0..3 {
        let (y, z) = (4.6 - i as f32 * 2.2, 30.5 + i as f32 * 2.2);
        k.ball(v(fx + 0.5, y, z), v(2.5, 2.3, 1.0), bone);
        k.curve(&[(v(fx + 0.5, y + 1.6, z), 0.8), (v(fx + 0.5, y + 5.4, z + 1.2), 0.45)], bone);
        for q in [-1.0, 1.0] {
            k.curve(&[(v(fx + 0.5 + q * 2.0, y, z), 0.8), (v(fx + 0.5 + q * 5.4, y + 0.8, z + 0.8), 0.5)], bone);
        }
    }
    // ---- the mouth: one sits in it, in fair weather, and somebody always says it
    k.floor((cx - 8, 3, cx + 8, 17), 0, |x, z| if (x + z) % 3 == 0 { HERRING_STONE } else { COBBLE });
    k.floor((cx - 2, 0, cx + 2, 3), 0, |_, _| COBBLE);
    for (x, z) in [(cx - 4, 7), (cx + 4, 7), (cx - 5, 13), (cx + 5, 13)] {
        let y = (2..9).find(|y| k.c.is_solid(x, *y, z)).unwrap_or(6);
        k.fill((x, 1, z), (x, y - 1, z), MINE_TIMBER);
    }
    for z in [7, 13] {
        k.fill((cx - 5, 5, z), (cx + 5, 5, z), MINE_TIMBER);
    }
    for q in [-1.0f32, 1.0] {
        k.supper(p::TABLE, fx + 0.5 + q * 3.3, 1.0, 10.2, false, p::STOOL, &[p::TANKARD, p::MEAL]);
        k.hang((fx + q * 3.0) as i32, 5, 10, 0, st(LANTERN, 1));
    }
    // ---- a wall where its throat was
    for x in cx - 10..=cx + 10 {
        for y in 1..=7 {
            if k.c.get(x, y, 16) == AIR || k.c.get(x, y, 16) == KEEP && inside(x, y, 17) {
                k.put(x, y, 16, if (x - cx).abs() % 4 == 2 || y == 5 { MINE_TIMBER } else if y > 2 && y < 5 && (x - cx).abs() > 2 { GLASS_AMBER } else { SPRUCE });
            }
        }
    }
    k.door(cx, 1, 16, N, DOOR_PLANK);
    k.put(cx - 1, 3, 15, st(LANTERN, 1));
    k.sign(cx, 4, 15, N);
    // ---- behind it, the tavern
    k.level((0, 16, w - 1, 29), 0, SPRUCE);
    k.floor((cx - 7, 17, cx + 7, 26), 0, |x, z| if (x + z) % 7 == 0 { DARK_OAK } else { SPRUCE });
    k.level((0, 3, w - 1, 29), 7, DARK_OAK);
    for z in [19, 23] {
        for x in 0..w {
            if k.c.get(x, 6, z) == AIR {
                k.put(x, 6, z, MINE_TIMBER);
            }
        }
        for x in [cx - 5, cx + 5] {
            k.fill((x, 1, z), (x, 5, z), MINE_TIMBER);
        }
    }
    k.flight((cx + 3, 1, 26), W, 7, 1, DARK_OAK, KEEP);
    for x in cx - 3..=cx + 3 {
        k.soft(x, 8, 25, st(DARK_OAK, shape::FENCE));
    }
    k.soft(cx + 4, 8, 26, st(DARK_OAK, shape::FENCE));
    for (x, dir) in [(cx - 6, E), (cx + 6, W)] {
        k.bench(ST_TAP, x, 1, 20, dir);
        k.bench(ST_TAP, x, 1, 21, dir);
    }
    k.bench(ST_STOVE, cx + 7, 1, 23, W);
    k.prop(p::BARREL, fx - 6.4, 1.0, 23.5, 0.0);
    k.prop(p::BARREL, fx - 6.4, 1.0, 24.5, 0.0);
    k.supper(p::TABLE, fx + 0.5, 1.0, 21.4, true, p::STOOL, &[p::TANKARD, p::BOTTLE]);
    k.prop(p::DRUM, fx - 3.4, 1.0, 17.8, 0.0);
    k.hang(cx, 5, 21, 0, st(LANTERN, 1));
    k.focus(cx - 3, 1, 18, S);
    k.place("tavern", (cx - 7, 17, cx + 7, 25), 1);
    // ---- over it, where it did its thinking
    k.supper(p::LONG_TABLE, fx + 0.5, 8.0, 19.6, true, p::STOOL, &[p::CHESS, p::TANKARD, p::TANKARD]);
    for (i, x) in [-6.0f32, -4.0, 4.0, 6.0].into_iter().enumerate() {
        k.prop(p::BED, fx + 0.5 + x, 8.0, if i % 3 == 0 { 22.0 } else { 23.2 }, 0.0);
    }
    k.prop(p::ARMCHAIR, fx - 4.4, 8.0, 14.6, 3.0);
    k.prop(p::ARMCHAIR, fx + 5.4, 8.0, 14.6, 1.0);
    k.prop(p::BENCH, fx - 2.4, 8.0, 7.5, 1.0);
    k.prop(p::BENCH, fx + 3.4, 8.0, 7.5, 3.0);
    k.prop(p::LOW_TABLE, fx + 0.5, 8.0, 7.6, 1.0);
    k.prop(p::BOTTLE, fx + 0.5, 8.41, 7.4, 0.0);
    for (x, z, y) in [(cx - 6, 14, 13), (cx + 6, 14, 13), (cx, 18, 16), (cx, 23, 15), (cx, 10, 10)] {
        let y = (8..=y).rev().find(|y| k.free(x, *y, z)).unwrap_or(y);
        k.put(x, y, z, st(LANTERN, 1));
    }
    k.place("lounge", (cx - 6, 12, cx + 6, 21), 8);
    k.place("guestroom", (cx - 7, 21, cx + 7, 24), 8);
    k.entry(cx, 0);
    k.storeys = 2;
}

/// A man in bronze, so high to the shoulder: where his feet stand, which side of the door he is on, and where his
/// raised hand is.
fn bronze(k: &mut Work, (x, y, z): (f32, f32, f32), h: f32, side: f32, hand: glam::Vec3) {
    let u = h / 10.0;
    let m = |p: glam::Vec3| { let q = (p.x as i32 * 5 + p.y as i32 * 3 + p.z as i32 * 7).rem_euclid(11); if q < 2 { VERDIGRIS } else { ROOF_PATINA } };
    let at = |a: f32, b: f32, c: f32| v(x + a * u, y + b * u, z + c * u);
    // boots, legs, one of them forward
    k.limb_of(at(side * 1.5, 0.4, -1.2), at(side * 1.5, 0.4, 0.4), 0.9 * u, 0.9 * u, m);
    k.limb_of(at(-side * 1.5, 0.4, 0.2), at(-side * 1.5, 0.4, 1.6), 0.9 * u, 0.9 * u, m);
    k.limb_of(at(side * 1.5, 0.8, -0.2), at(side * 0.9, 4.8, 0.2), 0.85 * u, 1.15 * u, m);
    k.limb_of(at(-side * 1.5, 0.8, 1.2), at(-side * 0.9, 4.8, 0.6), 0.85 * u, 1.15 * u, m);
    // a coat, and what is in it
    k.limb_of(at(0.0, 5.0, 0.4), at(0.0, 8.4, 0.2), 1.7 * u, 2.1 * u, m);
    k.limb_of(at(-1.8, 9.2, 0.2), at(1.8, 9.2, 0.2), 1.1 * u, 1.1 * u, m);
    let face = at(0.0, 11.6, -0.4);
    k.ball(face, v(1.25 * u, 1.45 * u, 1.3 * u), COPPER);
    k.ball(face + v(0.0, 0.8 * u, 0.0), v(1.6 * u, 1.1 * u, 1.7 * u), BRASS);
    let lamp = face + v(0.0, 0.7 * u, -1.8 * u);
    k.put(lamp.x as i32, lamp.y as i32, lamp.z as i32, LAMP_WARM);
    // the arm that carries, and the arm that works
    let elbow = at(side * 3.2, 10.6, -0.2);
    k.limb_of(at(side * 2.6, 9.3, 0.1), elbow, 0.95 * u, 0.8 * u, m);
    k.limb_of(elbow, hand, 0.8 * u, 0.7 * u, m);
    k.ball(hand, v(1.0, 0.9, 1.0) * u, COPPER);
    let (el, fist) = (at(-side * 3.4, 7.0, 0.0), at(-side * 3.0, 4.6, -1.6));
    k.limb_of(at(-side * 2.6, 9.1, 0.1), el, 0.95 * u, 0.8 * u, m);
    k.limb_of(el, fist, 0.8 * u, 0.7 * u, m);
    k.limb(fist + v(0.0, 1.4 * u, 0.0), fist - v(0.0, 4.2 * u, 0.0), 0.35, 0.35, DARK_LOG);
    k.limb(fist + v(-1.3 * u, -4.0 * u, 0.0), fist + v(1.3 * u, -4.0 * u, 0.0), 0.7 * u, 0.7 * u, STEEL_DARK);
}

fn union_hall(k: &mut Work) {
    // it was the wheel of the first engine, and they carried it here on their backs the day they stopped. A chair is
    // kept for the one who called it. What the chair says is written down with the rest
    k.sheet(42, 6);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (x0, x1, z0, z1) = (3, w - 4, 9, d - 3);
    let rich = k.o.tier >= 3;
    k.family(if rich { 5 } else { 3 });
    let brick = if rich { BLACK_BRICK } else { k.pick(&[BROWN_BRICK, DARK_BRICK]) };
    (k.s.wall, k.s.upper, k.s.gable) = (brick, brick, brick);
    k.s.roof = if rich { ROOF_COPPER } else { ROOF_SLATE };
    let ys = vec![0, 8, 14];
    k.house_with(vec![Wing::new(x0, z0, x1, z1, 2, Roof::Barn)], ys, Front::Blank, "", "", |s| { s.lined = false; s.back_door = false });
    // ---- the front of it: a door for a crowd, with two of them on either side holding up the time
    for x in x0..=x1 {
        for y in 1..=16 {
            let a = (x - cx).abs();
            k.put(x, y, z0, if a > 9 && a % 3 == 1 || y == 16 { BRASS } else if y < 3 { RUSTIC_DARK } else { brick });
            if a <= 3 && y <= 7 - a / 3 {
                k.put(x, y, z0, AIR);
            } else if a <= 4 && y <= 8 {
                k.put(x, y, z0, RUSTIC_DARK);
            }
        }
    }
    let (gy, gz) = (24, 6);
    for q in [-1, 1] {
        let x = cx + q * 7;
        k.fill((x - 3, 0, 2), (x + 3, 2, 8), RUSTIC_DARK);
        k.fill((x - 3, 3, 2), (x + 3, 3, 8), st(BRASS, shape::CARPET));
        k.fill((x - 3, 3, 2), (x + 3, 3, 2), AIR);
        bronze(k, (x as f32 + 0.5, 3.0, 5.6), 10.5, q as f32, v(cx as f32 + 0.5 + q as f32 * 7.4, 18.6, 5.6));
    }
    // the wheel they have on their shoulders, and the hours in the middle of it
    for a in -6..=6i32 {
        for b in -6..=6i32 {
            let q = (a as f32).hypot(b as f32);
            if q <= 5.6 {
                let turn = (a as f32).atan2(b as f32) / std::f32::consts::TAU * 12.0;
                let mark = q > 3.9 && q < 5.0 && (turn - turn.round()).abs() * q < 0.9;
                k.put(cx + a, gy + b, gz + 1, if q > 4.9 { BRASS } else if mark { STEEL_DARK } else { GLASS_FROST });
                k.put(cx + a, gy + b, gz + 2, if q > 4.9 { BRASS } else if mark { STEEL_DARK } else { LAMP });
            }
        }
    }
    let mut b = vec![];
    for a in -10..=10i16 {
        for c in -10..=10i16 {
            let q = (a as f32).hypot(c as f32);
            let turn = ((c as f32).atan2(a as f32) / std::f32::consts::TAU * 16.0).rem_euclid(1.0);
            if q > 6.0 && (q <= 7.9 || q <= 9.4 && turn < 0.55) {
                for z in 0..=1 {
                    b.push(([a, c, z], if q > 7.0 { RUST_PLATE } else { STEEL_DARK }));
                }
            }
        }
    }
    k.mover(v(cx as f32 + 0.5, gy as f32 + 0.5, gz as f32 + 0.5), Motion::Spin { axis: 2, rate: 0.006 }, b);
    k.hands(v(cx as f32 + 0.5, gy as f32 + 0.5, gz as f32 + 0.2), N, 4, STEEL_DARK);
    // ---- the works of it, in a loft over the door
    k.fill((cx - 5, 15, z0), (cx + 5, 30, z0 + 6), AIR);
    k.walls((cx - 5, z0, cx + 5, z0 + 6), 15, 29, if rich { TEAK } else { brick });
    k.hollow((cx - 4, z0 + 1, cx + 4, z0 + 5), 15, 29);
    for y in [22, 29] {
        k.fill((cx - 5, y, z0), (cx + 5, y, z0 + 6), if y == 29 { BRASS } else { DARK_OAK });
    }
    k.fill((cx - 5, 15, z0), (cx + 5, 15, z0 + 6), DARK_OAK);
    k.roof((cx - 5, z0, cx + 5, z0 + 6), 30, Roof::Hip, k.s.roof, 1);
    for x in [cx - 5, cx + 5] {
        k.fill((x, 24, z0 + 2), (x, 26, z0 + 4), GLASS_AMBER);
        k.fill((x, 17, z0 + 2), (x, 19, z0 + 4), GLASS_AMBER);
    }
    k.fill((cx, gy, gz + 2), (cx, gy, z0 + 1), st(BRASS, shape::BEAM_Z));
    k.gear(v(cx as f32 + 0.5, gy as f32 + 0.5, z0 as f32 + 2.5), 3, 2, 0.05, BRASS, STEEL_DARK);
    // ---- the hall
    let ridge = peak(&k.c, cx, z0 + 14).unwrap_or(24);
    k.hollow((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1, 7);
    k.fill((x0 + 6, 8, z0 + 7), (x1 - 6, 8, z1 - 1), AIR);
    k.floor((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 0, |x, z| if (x - cx).abs() < 2 { CARPET_RED } else if (x + z) % 2 == 0 { TILE_SLATE } else { HERRING_STONE });
    k.fill((x0 + 1, 8, z0 + 1), (x1 - 1, 8, z0 + 6), DARK_OAK);
    for x in x0 + 1..x1 {
        for z in z0 + 1..z1 {
            // (nothing over it but the roof)
            if k.c.get(x, 14, z) != AIR && z > z0 + 6 && (x0 + 2..x1 - 1).contains(&x) {
                k.put(x, 14, z, if (z - z0) % 6 == 3 { BEAM } else { AIR });
            }
        }
    }
    for q in [-1, 1] {
        let rail = cx + q * 5;
        for z in z0 + 7..z1 {
            k.soft(rail + q, 9, z, st(BRASS, shape::FENCE));
            if (z - z0) % 6 == 3 {
                k.fill((rail + q, 1, z), (rail + q, 7, z), st(STEEL_DARK, shape::WALL));
                k.fill((rail + q, 9, z), (rail + q, 13, z), st(STEEL_DARK, shape::WALL));
                k.prop(p::BANNER, (rail + q) as f32 + 0.5 - q as f32 * 0.55, 4.6, z as f32 + 0.5, if q < 0 { 1.0 } else { 3.0 });
            }
        }
    }
    for x in cx - 4..=cx + 4 {
        k.soft(x, 9, z0 + 6, st(BRASS, shape::FENCE));
    }
    // on the outside of the far end, as high as the wall: the same two tools, in brass, and a red cloth on either side
    let gz = z1 + 1;
    for q in [-1, 1] {
        k.strut((cx - q * 4, 10, gz), (cx + q * 4, 18, gz), if q < 0 { BRASS } else { DARK_LOG });
        k.fill((cx + q * 8, 5, gz), (cx + q * 9, 14, gz), st(HULL_RED, shape::PLATE + N as u16));
        k.fill((cx + q * 7, 15, gz), (cx + q * 10, 15, gz), st(BRASS, shape::BEAM_X));
        k.put(cx + q * 8, 4, gz, st(HULL_RED, shape::PLATE + N as u16));
        k.put(cx + q * 6, 4, gz, st(LANTERN, 1));
        k.put(cx + q * 6, 5, gz, st(BRASS, shape::SLAB_TOP));
    }
    k.fill((cx + 2, 18, gz), (cx + 5, 18, gz), STEEL_DARK);
    k.fill((cx + 2, 19, gz), (cx + 5, 19, gz), STEEL_DARK);
    k.fill((cx - 5, 17, gz), (cx - 3, 19, gz), IRON);
    k.put(cx - 4, 20, gz, st(IRON, shape::SLAB));
    // who speaks stands there, under what they made of the first shovel
    let s0 = z1 - 6;
    k.fill((cx - 5, 1, s0), (cx + 5, 1, z1 - 1), DARK_OAK);
    k.fill((cx - 5, 1, s0), (cx - 4, 1, s0), st(DARK_OAK, shape::STAIR + S as u16));
    k.fill((cx + 4, 1, s0), (cx + 5, 1, s0), st(DARK_OAK, shape::STAIR + S as u16));
    k.bench(ST_LECTERN, cx, 2, s0 + 1, S);
    k.focus(cx, 2, s0 + 2, N);
    k.fill((cx - 4, 2, z1 - 1), (cx + 4, 12, z1 - 1), DAMASK_RED);
    for (a, b) in [(-3, 5), (-2, 6), (-1, 7), (0, 8), (1, 9), (2, 10)] {
        k.put(cx + a, b, z1 - 2, st(IRON, 0));
        k.put(cx - a, b, z1 - 2, st(DARK_LOG, 0));
    }
    k.fill((cx - 4, 10, z1 - 2), (cx - 2, 10, z1 - 2), IRON);
    for (i, x) in [-3.0f32, -1.5, 1.5, 3.0].into_iter().enumerate() {
        // (that one)
        k.prop(if i == 2 { p::THRONE } else { p::CHAIR }, cx as f32 + 0.5 + x, 2.0, z1 as f32 - 2.8, 0.0);
    }
    for i in 0..5 {
        for q in [-1.0f32, 1.0] {
            k.prop(p::PEW, cx as f32 + 0.5 + q * 3.1, 1.0, z0 as f32 + 8.5 + i as f32 * 2.2, 2.0);
        }
    }
    k.place("guild", (x0 + 1, z0 + 7, x1 - 1, z1 - 1), 1);
    // ---- under the loft: soup on one side, on the other a table where one is written down
    for q in [-1, 1] {
        k.fill((cx + q * 4, 1, z0 + 1), (cx + q * 4, 7, z0 + 5), brick);
        k.fill((cx + q * 4, 1, z0 + 6), (cx + q * 4, 7, z0 + 6), BRASS);
        k.door(cx + q * 4, 1, z0 + 3, if q < 0 { W } else { E }, DOOR_DARK);
        k.fill((cx + q * 5, 1, z0 + 6), (cx + q * 10, 7, z0 + 6), brick);
    }
    k.room("kitchen", (x0 + 1, z0 + 1, cx - 5, z0 + 5), 1, 8);
    k.room("office", (cx + 5, z0 + 1, x1 - 1, z0 + 5), 1, 8);
    // stairs in both back corners, and up the inside of the loft
    k.flight((x0 + 1, 1, z1 - 3), N, 8, 2, DARK_OAK, brick);
    k.flight((x1 - 2, 1, z1 - 3), N, 8, 2, DARK_OAK, brick);
    k.brink((x0 + 1, z0 + 7, x1 - 1, z1 - 1), 8, st(BRASS, shape::FENCE));
    for q in [-1, 1] {
        for i in 0..3 {
            k.prop(p::BENCH, cx as f32 + 0.5 + q as f32 * 9.0, 9.0, z0 as f32 + 9.5 + i as f32 * 3.0, if q < 0 { 1.0 } else { 3.0 });
        }
    }
    k.room_from("library", (x0 + 1, z0 + 1, cx - 2, z0 + 5), 9, 14, &[(x0 + 2, z0 + 6)]);
    k.supper(p::LONG_TABLE, cx as f32 + 5.5, 9.0, z0 as f32 + 3.4, true, p::CHAIR, &[p::LETTER, p::MUG, p::BOOK]);
    k.place("council", (cx + 2, z0 + 1, x1 - 1, z0 + 5), 9);
    k.ladder(cx, z0 + 1, 9, 15, N);
    k.ladder(cx - 4, z0 + 5, 16, 22, W);
    k.bench(ST_WORKBENCH, cx + 4, 16, z0 + 3, W);
    k.prop(p::BED, cx as f32 + 3.0, 16.0, z0 as f32 + 5.0, 1.0);
    k.prop(p::STOOL, cx as f32 + 3.4, 23.0, z0 as f32 + 4.6, 3.0);
    k.prop(p::TOOLBOX, cx as f32 - 2.6, 23.0, z0 as f32 + 5.4, 0.0);
    k.place("keeper", (cx - 4, z0 + 1, cx + 4, z0 + 5), 16);
    k.place("workshop", (cx - 4, z0 + 1, cx + 4, z0 + 5), 23);
    for (x, y, z, n) in [(cx, ridge - 2, z0 + 10, 5), (cx, ridge - 2, z0 + 17, 5), (cx, 7, z0 + 3, 0), (cx - 9, 7, z0 + 13, 1), (cx + 9, 7, z0 + 13, 1), (cx + 2, 21, z0 + 3, 1), (cx + 1, 28, z0 + 4, 0), (cx + 8, 13, z0 + 3, 0), (cx - 8, 13, z0 + 3, 0)] {
        let y = (1..=y).rev().find(|y| k.free(x, *y, z)).unwrap_or(y);
        k.hang(x, y, z, n, st(LANTERN, 1));
    }
    k.floor((cx - 3, 0, cx + 3, z0), 0, |x, z| if (x + z) % 2 == 0 { RUSTIC_DARK } else { HERRING_STONE });
    for q in [-1, 1] {
        k.prop(p::BRAZIER, (cx + q * 12) as f32 + 0.5, 1.0, 4.5, 0.0);
        k.prop(p::BENCH, (cx + q * 12) as f32 + 0.5, 1.0, 7.4, 0.0);
    }
    k.entry(cx, 0);
    k.storeys = 4;
}

fn canaries(k: &mut Work) {
    // they are bred for it, ten to a shift. The one under the cloth has been down eleven times and is not taken any
    // more. It sings at night, and on those days nobody goes down
    k.sheet(42, 4);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, d - 10);
    let (fx, fz) = (cx as f32, cz as f32);
    let bar = if k.o.tier >= 2 { BRASS } else if k.o.tier == 1 { COPPER } else { RUST_HEAVY };
    let brick = k.pick(&[BROWN_BRICK, DARK_BRICK, FIELD_STONE]);
    // ---- the stand of it, where they live who keep them
    for y in 0..=6 {
        k.drum(fx, fz, 7.6, y, y, match y { 0 => RUSTIC_DARK, 1 => RUSTIC_DARK, 6 => bar, _ => brick });
    }
    k.disc(fx, fz, 6.7, 0, SPRUCE);
    k.disc(fx, fz, 8.4, 7, bar);
    k.about(fx, fz, 7.6, 12, 1.0 / 24.0, |c, x, z, _| {
        for y in 1..=6 {
            c.put(x, y, z, if y == 6 { bar } else { MINE_TIMBER });
        }
    });
    k.about(fx, fz, 7.6, 12, 0.0, |c, x, z, _| {
        if z > cz - 7 {
            for y in 3..=4 {
                c.put(x, y, z, GLASS_AMBER);
            }
        }
    });
    // ---- the cage
    let hoops = [8, 13, 18];
    let bend = |y: f32| outline(&[(18.0, 7.6), (20.5, 7.2), (23.0, 6.0), (25.0, 4.4), (26.6, 2.4), (27.4, 0.9)], y);
    k.about(fx, fz, 7.6, 24, 0.0, |c, x, z, _| {
        for y in 8..=18 {
            c.put(x, y, z, st(bar, shape::POST));
        }
    });
    for y in hoops {
        k.ring(fx, fz, 6.9, 7.8, y, if y == 8 { bar } else { st(bar, shape::SLAB) });
    }
    for i in 0..12 {
        let a = i as f32 / 12.0 * std::f32::consts::TAU;
        let mut last = (i32::MIN, 0, 0);
        for q in 0..=60 {
            let y = 18.0 + q as f32 / 60.0 * 9.4;
            let r = bend(y);
            let at = ((fx + a.sin() * r).round() as i32, y as i32, (fz - a.cos() * r).round() as i32);
            if at != last {
                k.put(at.0, at.1, at.2, st(bar, if at.1 > last.1 && (at.0, at.2) == (last.0, last.2) { shape::POST } else { shape::SLAB_TOP }));
                last = at;
            }
        }
    }
    k.ring(fx, fz, 5.0, 6.1, 23, st(bar, shape::SLAB));
    k.disc(fx, fz, 1.6, 27, bar);
    k.fill((cx, 28, cz), (cx, 29, cz), st(bar, shape::POST));
    for i in 0..40 {
        let a = i as f32 / 40.0 * std::f32::consts::TAU;
        k.put((fx + a.sin() * 3.3).round() as i32, (32.8 - a.cos() * 3.3).round() as i32, cz, bar);
    }
    // ---- inside: earth, a tree that died of them, perches, and somewhere to sit and count
    k.disc(fx, fz, 6.8, 7, PODZOL);
    k.disc(fx, fz, 6.8, 6, DARK_OAK);
    let tree = DEAD_LOG;
    k.curve(&[(v(fx + 2.5, 8.0, fz + 1.5), 0.9), (v(fx + 2.0, 12.0, fz + 1.0), 0.7), (v(fx + 0.5, 16.0, fz - 0.5), 0.5), (v(fx - 1.5, 20.0, fz), 0.4)], tree);
    k.curve(&[(v(fx + 2.0, 12.0, fz + 1.0), 0.5), (v(fx + 4.5, 15.0, fz + 3.0), 0.4), (v(fx + 5.0, 18.0, fz + 2.0), 0.3)], tree);
    k.curve(&[(v(fx + 1.5, 13.6, fz + 0.6), 0.5), (v(fx - 1.0, 14.8, fz + 3.4), 0.35)], tree);
    k.curve(&[(v(fx + 0.5, 16.0, fz - 0.5), 0.4), (v(fx + 1.6, 18.6, fz - 3.4), 0.3)], tree);
    k.fill((cx - 5, 12, cz - 3), (cx + 5, 12, cz - 3), st(SPRUCE_LOG, shape::BEAM_X));
    k.fill((cx - 4, 17, cz + 2), (cx - 4, 17, cz - 4), st(SPRUCE_LOG, shape::BEAM_Z));
    let yellow = PLASTER_YELLOW;
    for (y, n, r0, rate) in [(11.0f32, 5, 5.0f32, 0.07f32), (15.0, 6, 4.4, -0.055), (20.0, 5, 3.6, 0.045)] {
        let mut b = vec![];
        for i in 0..n {
            let a = (i as f32 + k.r.f32() * 0.7) / n as f32 * std::f32::consts::TAU;
            let (x, z) = ((a.sin() * r0).round() as i16, (-a.cos() * r0).round() as i16);
            let up = k.r.int(-1, 1) as i16;
            let along = a.cos().abs() > a.sin().abs();
            b.push(([x, up, z], st(yellow, if along { shape::BEAM_X } else { shape::BEAM_Z })));
            for q in [-1, 1] {
                b.push((if along { [x, up, z + q] } else { [x + q, up, z] }, st(yellow, shape::CEIL)));
            }
        }
        k.mover(v(fx + 0.5, y, fz + 0.5), Motion::Spin { axis: if rate < 0.0 { 4 } else { 1 }, rate: rate.abs() }, b);
    }
    k.about(fx, fz, 6.6, 8, 1.0 / 16.0, |c, x, z, _| c.soft(x, 12, z, st(LANTERN, 1)));
    for (x, y, z) in [(cx - 3, 13, cz - 3), (cx, 13, cz - 3), (cx + 4, 13, cz - 3), (cx - 4, 18, cz - 2), (cx - 4, 18, cz + 1)] {
        k.soft(x, y, z, st(yellow, shape::BEAM_Z));
    }
    // ---- up: round the inside of the stand
    k.helix((fx, fz), (4.2, 6.0), (0, 7), 11.0, 0.42, SPRUCE, KEEP);
    k.brink((cx - 6, cz - 6, cx + 6, cz + 6), 7, st(bar, shape::FENCE));
    k.prop(p::BENCH, fx + 0.5, 8.0, fz - 5.2, 2.0);
    k.bench(ST_COOP, cx + 5, 8, cz - 2, W);
    k.bench(ST_COOP, cx + 5, 8, cz, W);
    k.prop(p::SACK, fx + 4.6, 8.0, fz - 3.4, 0.4);
    k.place("coop", (cx - 5, cz - 5, cx + 5, cz + 5), 8);
    // ---- the room under them: small cages, each with a number, and scales
    k.bench(ST_COUNTER, cx - 3, 1, cz - 3, S);
    k.bench(ST_COOP, cx + 5, 1, cz - 3, W);
    k.prop(p::BED, fx + 0.3, 1.0, fz + 1.6, 1.0);
    k.prop(p::STOOL, fx - 1.0, 1.0, fz - 1.2, 0.0);
    k.prop(p::SCALE, fx - 2.4, 2.05, fz - 2.4, 0.0);
    k.prop(p::SACK, fx + 1.8, 1.0, fz + 3.6, 0.0);
    for (i, x) in [-3, -1, 1, 3].into_iter().enumerate() {
        let z = cz - 2 + (i as i32 % 2) * 3;
        k.put(cx + x, 5, z, CHAIN);
        k.put(cx + x, 4, z, st(bar, shape::SLAB_TOP));
        k.mover(v((cx + x) as f32 + 0.5, 4.0, z as f32 + 0.5), Motion::Swing { axis: 0, far: 0.08, every: 3.0 + i as f32 * 0.4, late: 0.0 }, vec![([0, -1, 0], st(BARS, 0)), ([0, -2, 0], st(bar, shape::SLAB_TOP))]);
    }
    k.hang(cx, 5, cz, 0, st(LANTERN, 1));
    k.hang(cx - 2, 22, cz - 2, 3, st(LANTERN, 1));
    k.put(cx - 2, 23, cz - 2, st(bar, shape::BEAM_X));
    k.place("keeper", (cx - 4, cz - 4, cx + 4, cz + 4), 1);
    // ---- the door
    let zf = cz - 8;
    k.fill((cx - 2, 1, zf), (cx + 2, 5, zf + 1), brick);
    k.fill((cx - 2, 5, zf - 1), (cx + 2, 5, zf - 1), st(bar, shape::SLAB_TOP));
    k.fill((cx - 1, 1, zf), (cx + 1, 4, zf), AIR);
    k.fill((cx, 1, zf + 2), (cx, 2, zf + 2), AIR);
    k.door(cx, 1, zf + 1, N, DOOR_PLANK);
    k.sign(cx, 6, zf - 1, N);
    k.floor((cx - 1, 0, cx + 1, zf), 0, |_, _| COBBLE);
    // ---- and that one, by itself, on a post
    let side = if k.r.chance(0.5) { -1 } else { 1 };
    let (px, pz) = (cx + side * 7, 3);
    k.fill((px, 1, pz), (px, 8, pz), st(MINE_TIMBER, shape::POST));
    k.put(px, 1, pz, MINE_TIMBER);
    k.fill((px - side, 8, pz), (px - side * 2, 8, pz), st(MINE_TIMBER, shape::BEAM_X));
    let mut b = vec![([0, 0, 0], CHAIN)];
    for x in -1..=1i16 {
        for z in -1..=1i16 {
            for y in -4..=-1i16 {
                if (x, z) == (0, 0) || x != 0 && z != 0 && y == -1 {
                    continue;
                }
                b.push(([x, y, z], if y == -1 { st(CARPET_GREY, shape::SLAB) } else { BATTEN_TAR }));
            }
        }
    }
    b.push(([0, -1, 0], BATTEN_TAR));
    k.mover(v((px - side * 2) as f32 + 0.5, 7.9, pz as f32 + 0.5), Motion::Swing { axis: 2, far: 0.07, every: 4.2, late: 0.3 }, b);
    k.prop(p::BENCH, (cx - side * 6) as f32 + 0.5, 1.0, 2.4, 2.0);
    k.entry(cx, 0);
    k.storeys = 2;
}

fn rescue(k: &mut Work) {
    // when the bell goes the whole street stands still and counts its own. The thing on the rope takes one man lying
    // down or two who are friends. It has come up with three
    k.sheet(44, 20);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (hx, hz) = (cx, 6);
    let iron = if k.o.tier >= 2 { STEEL_DARK } else { RUST_HEAVY };
    let red = HULL_RED;
    let (x0, x1, z0, z1) = (2, w - 3, 13, d - 3);
    k.family(if k.o.tier >= 2 { 3 } else { 0 });
    (k.s.wall, k.s.upper, k.s.gable) = (GLAZED_WHITE, k.pick(&[BROWN_BRICK, DARK_BRICK]), DARK_BRICK);
    k.s.roof = ROOF_SLATE;
    let ys = vec![0, 6, 11];
    k.house_with(vec![Wing::new(x0, z0, x1, z1, 2, Roof::Hip)], ys, Front::Blank, "", "", |s| { s.lined = false; s.back_door = false });
    // two doors as wide as a stretcher is long, always open
    for q in [-1, 1] {
        let x = cx + q * 5;
        for a in -3..=3i32 {
            for y in 1..=5 {
                k.put(x + a, y, z0, if a.abs() == 3 || y == 5 { red } else { AIR });
                if a.abs() == 2 && y < 5 {
                    k.put(x + a, y, z0 - 1, st(red, shape::PLATE + if a < 0 { W } else { E } as u16));
                }
            }
        }
        k.put(x - 2, 4, z0, st(red, shape::STAIR_TOP + W as u16));
        k.put(x + 2, 4, z0, st(red, shape::STAIR_TOP + E as u16));
    }
    // ---- the frame: four legs over the hole, two more back over the roof, and the wheel
    let top = 30;
    for (a, b) in [(-1, -1), (1, -1)] {
        k.strut((hx + a * 4, 0, hz + b * 4), (hx + a * 2, top, hz + b * 2), iron);
    }
    for a in [-1, 1] {
        k.strut((hx + a * 4, 0, hz + 4), (hx + a * 2, top, hz + 2), iron);
        k.strut((hx + a * 2, top, hz + 2), (hx + a * 5, 14, z1 - 3), iron);
    }
    for y in [8, 15, 22] {
        let e = 4 - y * 2 / top;
        k.rail((hx - e, hz - e, hx + e, hz + e), y, st(iron, 0));
        for (p, q) in [((hx - e, hz - e), (hx + e, hz - e)), ((hx - e, hz + e), (hx - e, hz - e)), ((hx + e, hz - e), (hx + e, hz + e))] {
            let mid = ((p.0 + q.0) / 2, (p.1 + q.1) / 2);
            k.strut((p.0, y - 6, p.1), (mid.0, y, mid.1), st(iron, shape::WALL));
            k.strut((q.0, y - 6, q.1), (mid.0, y, mid.1), st(iron, shape::WALL));
        }
    }
    k.fill((hx - 3, top, hz - 3), (hx + 3, top, hz + 3), iron);
    k.fill((hx - 1, top, hz - 2), (hx + 1, top, hz + 2), AIR);
    for x in [hx - 1, hx + 1] {
        k.fill((x, top, hz - 2), (x, top, hz + 2), iron);
        k.fill((x, top + 1, hz), (x, top + 4, hz), iron);
    }
    k.put(hx - 1, top + 4, hz, BRASS);
    k.put(hx + 1, top + 4, hz, BRASS);
    k.mover(v(hx as f32 + 0.5, top as f32 + 4.5, hz as f32 + 0.5), Motion::Swing { axis: 0, far: 6.0, every: 70.0, late: 0.0 }, wheel(4, red, BRASS));
    k.put(hx, top + 9, hz, st(iron, shape::POST));
    k.put(hx, top + 10, hz, LAMP_WARM);
    k.strut((hx + 1, top, hz + 1), (hx, top + 9, hz), st(iron, shape::POST));
    // ---- the hole, and what goes down it
    let deep = k.c.below;
    for z in hz - 3..=hz + 3 {
        for x in hx - 3..=hx + 3 {
            let e = (x - hx).abs().max((z - hz).abs());
            for y in 1 - deep..=0 {
                k.put(x, y, z, if e == 3 { if y == 0 { HAZARD } else if y % 5 == 0 { MINE_TIMBER } else { SLATE_ROCK } } else if y < 3 - deep { ORE_COAL } else { AIR });
            }
            if e == 3 && !(z == hz + 3 && (x - hx).abs() < 2) {
                k.put(x, 1, z, st(iron, shape::FENCE));
            }
        }
    }
    k.fill((hx - 1, 1, hz + 3), (hx + 1, 1, hz + 3), st(CHAIN, 0));
    for y in (4 - deep..0).step_by(6) {
        for q in [-2, 2] {
            k.put(hx + q, y, hz - 2, st(LANTERN, 0));
            k.put(hx + q, y - 1, hz - 2, MINE_TIMBER);
        }
    }
    let mut b = vec![];
    for x in -1..=1i16 {
        for z in -1..=1i16 {
            for y in 0..=5i16 {
                let edge = x != 0 && z != 0;
                b.push(([x, y, z], match y { 0 | 5 => st(iron, if edge { shape::SLAB } else { shape::CUBE }), 3 if !edge && (x, z) != (0, 0) => GLASS_AMBER, 3 if (x, z) == (0, 0) => LAMP_WARM, 1 | 4 => red, _ => if edge { iron } else { PLASTER_WHITE } }));
            }
        }
    }
    b.extend((6..=30).map(|y| ([0, y, 0], CHAIN)));
    k.mover(v(hx as f32 + 0.5, 3.0 - deep as f32, hz as f32 + 0.5), Motion::Slide { axis: 1, far: deep as f32 + 1.0, every: 70.0, rest: 0.10, late: 0.0 }, b);
    // ---- the ground floor: what one puts on, and where one is laid
    k.floor((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 0, |x, z| if (x + z) % 2 == 0 { TILE_WHITE } else { TILE_CHECK });
    k.fill((cx, 1, z0 + 1), (cx, 5, z1 - 1), GLAZED_WHITE);
    k.fill((cx, 1, z0 + 6), (cx, 3, z0 + 8), AIR);
    k.flight((x0 + 1, 1, z1 - 2), N, 6, 2, TREAD_PLATE, DARK_BRICK);
    for i in 0..4 {
        k.prop(p::ARMOUR, cx as f32 - 0.6, 1.0, z0 as f32 + 1.6 + i as f32 * 1.2, 3.0);
    }
    k.prop(p::STRETCHER, cx as f32 - 5.0, 1.0, z0 as f32 + 3.0, 0.0);
    k.bench(ST_WORKBENCH, cx - 1, 1, z1 - 2, W);
    k.place("enginebay", (x0 + 1, z0 + 1, cx - 1, z1 - 1), 1);
    k.bench(ST_SURGERY, cx + 5, 1, z0 + 5, S);
    k.bench(ST_APOTHECARY, x1 - 1, 1, z0 + 3, W);
    k.prop(p::STRETCHER, cx as f32 + 2.2, 1.0, z1 as f32 - 1.6, 0.0);
    k.prop(p::STRETCHER, cx as f32 + 5.4, 1.0, z1 as f32 - 1.6, 0.0);
    k.prop(p::STRETCHER, cx as f32 + 8.4, 1.0, z1 as f32 - 1.6, 0.0);
    k.prop(p::IV_STAND, cx as f32 + 7.0, 1.0, z1 as f32 - 0.6, 0.0);
    k.prop(p::CABINET, x1 as f32 - 0.1, 1.0, z0 as f32 + 7.0, 3.0);
    k.place("surgery", (cx + 1, z0 + 1, x1 - 1, z1 - 1), 1);
    // ---- over that they sleep in their boots, and one of them does not
    k.brink((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 6, st(iron, shape::FENCE));
    for i in 0..5 {
        k.prop(p::BED, x1 as f32 - 1.1, 7.0, z0 as f32 + 1.6 + i as f32 * 1.9, 3.0);
        k.prop(p::LOCKER, x1 as f32 - 3.4, 7.0, z0 as f32 + 1.4 + i as f32 * 1.9, 3.0);
    }
    k.supper(p::LONG_TABLE, cx as f32 - 1.0, 7.0, z1 as f32 - 3.6, true, p::CHAIR, &[p::MEAL, p::CHESS, p::MUG]);
    k.bench(ST_STOVE, cx - 2, 7, z1 - 1, N);
    k.bench(ST_GUARD, cx - 1, 7, z0 + 1, S);
    k.prop(p::BELL, cx as f32 + 1.6, 9.0, z0 as f32 + 1.4, 0.0);
    k.prop(p::PHONE, cx as f32 - 0.4, 8.0, z0 as f32 + 1.4, 2.0);
    k.fill((cx - 4, 8, z0), (cx + 4, 9, z0), GLASS_AMBER);
    k.place("barracks", (cx + 3, z0 + 1, x1 - 1, z1 - 1), 7);
    k.place("messhall", (x0 + 4, z0 + 5, cx + 1, z1 - 1), 7);
    k.place("control", (cx - 5, z0 + 1, cx + 1, z0 + 4), 7);
    for (x, y, z) in [(cx - 5, 5, z0 + 5), (cx + 5, 5, z0 + 5), (cx + 5, 5, z1 - 3), (cx - 3, 10, z0 + 4), (cx + 5, 10, z0 + 6), (cx - 5, 10, z1 - 4)] {
        k.soft(x, y, z, st(LANTERN, 1));
    }
    let (sx, bz) = (x0 + 5, z1 + 1);
    k.flight((sx + 7, 1, bz), W, 6, 2, TREAD_PLATE, KEEP);
    k.fill((sx - 1, 6, bz), (sx + 1, 6, bz + 1), TREAD_PLATE);
    k.hollow((sx - 1, bz, sx + 1, bz + 1), 7, 10);
    for x in sx - 1..=sx + 7 {
        let y = 7 - (x - sx - 1).max(0);
        k.put(x, y, d - 1, st(iron, shape::PLATE + S as u16));
        if x <= sx + 1 {
            k.fill((x, 5, bz), (x, 5, bz + 1), st(iron, shape::SLAB_TOP));
        }
    }
    for x in [sx - 1, sx + 1] {
        k.fill((x, 1, d - 1), (x, 5, d - 1), st(iron, shape::WALL));
    }
    k.fill((sx, 7, z1), (sx, 8, z1), AIR);
    k.door(sx, 7, z1, S, DOOR_STEEL);
    k.fill((sx, 7, z1 - 1), (sx, 9, z1 - 1), AIR);
    k.put(sx + 1, 9, bz, st(LANTERN, 1));
    k.put(sx + 1, 10, bz, st(iron, shape::SLAB_TOP));
    // ---- the yard: where they wait
    k.floor((x0, 0, x1, z0 - 1), 0, |x, z| if (x - hx).abs() <= 3 && (z - hz).abs() <= 3 { KEEP } else if (x + z) % 5 == 0 { GRAVEL } else { COBBLE });
    for z in hz - 3..=hz + 3 {
        for x in hx - 3..=hx + 3 {
            let e = (x - hx).abs().max((z - hz).abs());
            k.put(x, 0, z, if e == 3 { HAZARD } else { AIR });
        }
    }
    for q in [-1, 1] {
        k.prop(p::BENCH, (cx + q * 8) as f32 + 0.5, 1.0, 4.0, if q < 0 { 1.0 } else { 3.0 });
        k.prop(p::BENCH, (cx + q * 8) as f32 + 0.5, 1.0, 8.0, if q < 0 { 1.0 } else { 3.0 });
        k.fill((cx + q * 9, 1, 1), (cx + q * 9, 4, 1), st(iron, shape::POST));
        k.put(cx + q * 9, 5, 1, st(LANTERN, 0));
    }
    k.sign(cx, 8, z0 - 1, N);
    k.entry(cx - 6, 0);
    k.storeys = 3;
}

fn drifts(k: &mut Work) {
    // it began as a hole to look for copper in, and somebody who had nowhere to go stayed. There is a stove in every
    // one. Number six was walled up with bricks, from inside, and still has a light in it
    k.sheet(34, 3);
    let (w, d) = (k.w, k.d);
    let rock = k.pick(&[SLATE_ROCK, GNEISS, DEEPSTONE, MOSS_ROCK]);
    let start = k.r.f32() * 6.0;
    let bump = |x: i32, y: i32| ((x as f32 * 0.7 + start).sin() + (x as f32 * 0.31 + y as f32 * 0.6 + start * 2.0).sin()) * 0.8;
    // how high the hill is at a place, and how far forward its face stands at a height
    let crest = |x: i32| 19.0 + (x as f32 * 0.24 + start).sin() * 3.0 - ((x as f32 - w as f32 * 0.46).abs() - 11.0).max(0.0) * 1.05;
    let face = |x: i32, y: i32| if y < 6 { 5.6 } else if y < 12 { 7.2 } else { 9.2 + (y - 12) as f32 * 0.35 } + bump(x, y) * 0.5;
    for z in 3..d {
        for x in 0..w {
            for y in 0..26 {
                if (y as f32) <= crest(x) + bump(z, x) - (z as f32 - 13.0).max(0.0) * 0.5 - (z as f32 - 17.0).max(0.0) * (1.6 + bump(x, z) * 0.12) && z as f32 >= face(x, y) {
                    k.put(x, y, z, if (x * 3 + y * 7 + z * 5).rem_euclid(13) == 0 { ORE_COPPER } else if (y * 5 + x + z).rem_euclid(9) < 2 { STONE } else { rock });
                }
            }
        }
    }
    for z in 3..d {
        for x in 0..w {
            if let Some(y) = (1..27).rev().find(|y| k.c.is_solid(x, *y, z)) {
                if y > 5 || z > 14 {
                    k.put(x, y, z, if (x + z * 3) % 5 == 0 { MOSS } else { GRASS });
                }
            }
        }
    }
    k.soften((0, 1, 2), (w - 1, 26, d - 1));
    // ---- three rows of them: where each begins, how high it is, and how far back
    let boards = k.pick(&[SPRUCE, GREY_WOOD, DARK_OAK]);
    let homes = [(2, 0, 5), (9, 0, 5), (16, 0, 5), (23, 0, 5), (10, 6, 7), (17, 6, 7), (24, 6, 7), (9, 12, 9), (16, 12, 9)];
    // the walks along the front of them
    for (y, x0, x1, z) in [(6, 3, 31, 5), (12, 3, 24, 7)] {
        k.fill((x0, y, z), (x1, y, z + 1), boards);
        k.hollow((x0, z, x1, z + 1), y + 1, y + 4);
        for x in x0..=x1 {
            k.put(x, y + 1, z, st(boards, shape::FENCE));
            if (x - x0) % 7 == 3 {
                k.fill((x, y - 5, z), (x, y - 1, z), st(MINE_TIMBER, shape::POST));
                k.put(x, y - 1, z, MINE_TIMBER);
            }
        }
    }
    let doors = [DOOR_PLANK, DOOR_BLUE, DOOR_GREEN, DOOR_RED, DOOR_OAK, DOOR_BLACK];
    for (i, (x0, y, z0)) in homes.into_iter().enumerate() {
        let (x1, z1) = (x0 + 6, z0 + 7);
        let front = k.pick(&[BROWN_BRICK, COBBLE, FIELD_STONE, SPRUCE, SIDING_GREEN, SIDING_PEELING, SIDING_RED]);
        k.fill((x0, y, z0), (x1, y + 5, z1), rock);
        k.hollow((x0 + 1, z0 + 1, x1 - 1, z1 - 1), y + 1, y + 4);
        k.floor((x0 + 1, z0, x1 - 1, z1 - 1), y, |x, z| if (x + z) % 4 == 0 { GREY_WOOD } else { boards });
        k.hollow((x0, z0 - 2, x1, z0 - 1), y + 1, y + 4);
        // a front let into the rock, round at the top
        for a in 0..=6 {
            for h in 1..=5 {
                let q = ((a - 3) as f32 / 3.2).hypot((h as f32 - 2.0).max(0.0) / 3.4);
                if q <= 1.0 {
                    let win = (a == 4 || a == 5) && (h == 2 || h == 3);
                    k.put(x0 + a, y + h, z0, if win { GLASS_AMBER } else if h == 1 { DEEP_COBBLE } else { front });
                } else if q < 1.45 {
                    k.put(x0 + a, y + h, z0, if a % 2 == 0 { ASHLAR_GREY } else { STONE_BRICK });
                }
            }
        }
        let shut = i == 5;
        let (dx, dy) = (x0 + 2, y + 1);
        if shut {
            k.fill((dx, dy, z0), (dx, dy + 1, z0), RED_BRICK);
            k.put(x0 + 4, y + 2, z0, RED_BRICK);
            k.put(x0 + 5, y + 2, z0, RED_BRICK);
            k.put(x0 + 5, y + 3, z0, RED_BRICK);
            k.put(x0 + 3, y + 3, z0 + 3, st(LANTERN, 1));
            k.put(x0 + 3, y + 4, z0 + 3, CHAIN);
        } else {
            let m = doors[k.r.below(doors.len())];
            k.door(dx, dy, z0, N, m);
            k.put(dx, dy + 2, z0 - 1, st(MINE_TIMBER, shape::SLAB_TOP));
            // one room: a bed, a stove with its pipe going up through the hill, a table
            let warm = (x1 - 1) as f32;
            k.prop(p::BED, x0 as f32 + 2.0, (y + 1) as f32, z1 as f32 - 1.1, 0.0);
            k.bench(ST_STOVE, x1 - 1, y + 1, z1 - 2, W);
            k.prop(p::TRUNK, x0 as f32 + 4.0, (y + 1) as f32, z1 as f32 - 0.4, 0.0);
            k.prop(p::SHELF, warm + 0.75, (y + 3) as f32, z0 as f32 + 2.6, 3.0);
            k.prop([p::ARMCHAIR, p::ROCKER, p::CHAIR][i % 3], warm + 0.3, (y + 1) as f32, z0 as f32 + 2.2, 3.0);
            k.prop(p::STOOL, x0 as f32 + 1.6, (y + 1) as f32, z0 as f32 + 3.4, 1.0);
            k.prop(p::SIDE_TABLE, x0 as f32 + 1.5, (y + 1) as f32, z0 as f32 + 2.2, 1.0);
            k.prop([p::MUG, p::BREAD, p::LETTER, p::CHESS][i % 4], x0 as f32 + 1.5, y as f32 + 1.7, z0 as f32 + 2.2, 0.3);
            k.hang(x0 + 3, y + 4, z0 + 3, 0, st(LANTERN, 1));
            k.place("flat", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), y + 1);
            let up = (y + 5..30).rev().find(|q| k.c.is_solid(x1 - 1, *q, z1 - 2)).unwrap_or(y + 6);
            k.fill((x1 - 1, y + 2, z1 - 2), (x1 - 1, y + 4, z1 - 2), st(RIVETED, shape::POST));
            k.fill((x1 - 1, up + 1, z1 - 2), (x1 - 1, up + 3, z1 - 2), st(RUST_HEAVY, shape::WALL));
            k.put(x1 - 1, up + 4, z1 - 2, st(RUST_HEAVY, shape::SLAB_TOP));
            k.smoke(x1 - 1, up + 5, z1 - 2);
        }
        k.put(x0 + 3, y + 4, z0 - 1, st(LANTERN, 1));
        k.put(x0 + 3, y + 5, z0 - 1, st(MINE_TIMBER, shape::SLAB_TOP));
    }
    // ---- up: at one end, and then at the other
    k.hollow((31, 3, w - 1, 6), 1, 11);
    k.floor((30, 3, w - 1, 6), 0, |_, _| GRAVEL);
    k.flight((w - 1, 1, 6), W, 5, 2, boards, KEEP);
    k.put(w - 6, 6, 5, st(boards, shape::STAIR + W as u16));
    k.put(w - 6, 6, 6, st(boards, shape::STAIR + W as u16));
    k.fill((31, 6, 5), (31, 6, 6), boards);
    k.put(31, 7, 5, AIR);
    k.fill((31, 7, 4), (31, 7, 4), KEEP);
    k.hollow((3, 7, 9, 8), 7, 16);
    k.hollow((3, 6, 10, 6), 13, 16);
    k.fill((3, 6, 7), (9, 6, 8), boards);
    k.fill((3, 12, 6), (10, 12, 7), boards);
    k.fill((3, 13, 7), (10, 13, 7), AIR);
    k.flight((9, 7, 8), W, 6, 1, boards, KEEP);
    k.put(3, 12, 8, boards);
    for x in 3..=10 {
        k.put(x, 13, 6, st(boards, shape::FENCE));
        if x > 3 && x < 10 {
            k.put(x, 13, 7, st(boards, shape::PLATE + S as u16));
        }
    }
    for z in 6..=8 {
        k.soft(2, 13, z, st(boards, shape::FENCE));
        k.soft(2, 12, z, boards);
    }
    // ---- washing, a pump, pines that hold on
    k.garland(v(6.5, 5.2, 4.0), v(14.5, 5.2, 4.0), 0.4, CHAIN, 0, KEEP);
    k.prop(p::LAUNDRY, 27.5, 1.0, 2.0, 0.0);
    k.prop(p::WELL, 15.5, 1.0, 2.0, 0.0);
    k.prop(p::BENCH, 21.5, 1.0, 2.0, 0.0);
    k.prop(p::BENCH, 13.5, 13.0, 10.0 - 1.4, 0.0);
    k.prop(p::BARREL, 8.4, 1.0, 4.0, 0.0);
    k.tree(crate::world::flora::Tree::Pine, 27, 13 + (crest(27) - 13.0).max(0.0) as i32, 14);
    k.floor((0, 0, w - 1, 4), 0, |x, z| if (x * 7 + z * 5) % 11 < 4 { GRAVEL } else if (x + z) % 6 == 0 { COARSE_DIRT } else { COBBLE });
    k.entry(12, 0);
    k.storeys = 3;
}

fn listening(k: &mut Work) {
    // slippers, no talking, two hours at a time. They sit at the bottom with the horns to their ears and write down
    // what knocks. For nine years it was the rock settling. In the spring it began to knock back; since last week it
    // has been using their own signals, and it is good at them
    k.sheet(40, 19);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, 12);
    let (fx, fz) = (cx as f32, cz as f32);
    let (tin, lip) = match k.o.tier { 0 | 1 => (COPPER, RUST_HEAVY), 2 => (BRASS, COPPER), _ => (BRASS, GOLD) };
    let stone = k.pick(&[BASALT, SLATE_ROCK, BLACK_BRICK]);
    // ---- up here: one round room, thick, with nothing in it that could fall over
    k.disc(fx, fz, 7.4, 0, RUSTIC_DARK);
    for y in 1..=6 {
        for z in cz - 8..=cz + 8 {
            for x in cx - 8..=cx + 8 {
                let q = (x as f32 - fx).hypot(z as f32 - fz);
                if q <= 7.2 {
                    k.put(x, y, z, if q > 6.0 { if y == 6 || y == 1 { RUSTIC_DARK } else { stone } } else { AIR });
                }
            }
        }
    }
    k.disc(fx, fz, 6.0, 0, CARPET_GREY);
    k.cone(fx, 7, fz, 7.8, 7, 1.0, if k.o.tier >= 2 { ROOF_COPPER } else { ROOF_SLATE }, None);
    k.disc(fx, fz, 5.4, 7, stone);
    k.about(fx, fz, 6.8, 5, 0.15, |c, x, z, d| {
        let (a, b) = DIR[(d + 1) % 4];
        for y in 3..=4 {
            c.put(x, y, z, GLASS_AMBER);
            if c.is_solid(x + a, y, z + b) {
                c.put(x + a, y, z + b, GLASS_AMBER);
            }
        }
    });
    // ---- the ears. Two are for the sky, and one of those has been turned round
    let f = v(fx + 0.5, 0.0, fz + 0.5);
    for y in 13..=17 {
        k.disc(fx, fz, 1.5, y, if y == 15 { lip } else { tin });
    }
    let side = if k.r.chance(0.5) { 1.0f32 } else { -1.0 };
    for (pts, r) in [
        (vec![f + v(0.0, 15.0, 0.0), f + v(-side * 2.6, 20.0, -0.6), f + v(-side * 5.0, 24.6, -3.0), f + v(-side * 5.6, 27.4, -6.4)], 4.6f32),
        (vec![f + v(0.0, 15.0, 0.0), f + v(side * 3.0, 18.4, -1.0), f + v(side * 6.4, 20.6, -2.4), f + v(side * 8.0, 20.4, -6.0)], 3.5),
        (vec![f + v(0.0, 15.0, 0.0), f + v(side * 1.0, 21.6, 1.2), f + v(side * 2.8, 27.6, 3.0), f + v(side * 3.6, 33.0, 4.0)], 3.4),
        (vec![f + v(0.0, 15.0, 0.0), f + v(-side * 4.0, 17.0, 3.0), f + v(-side * 8.0, 13.4, 5.4), f + v(-side * 8.2, 7.6, 6.0), f + v(-side * 8.0, 2.4, 6.0)], 2.9),
        (vec![f + v(0.0, 15.0, 0.0), f + v(side * 4.0, 16.6, 3.0), f + v(side * 8.2, 12.0, 4.0), f + v(side * 8.2, 6.4, 4.0), f + v(side * 8.0, 2.4, 4.0)], 2.7),
    ] {
        k.horn(&pts, 0.85, r, tin, lip);
    }
    for (a, b) in [(-side * 8.0, 6.0f32), (side * 8.0, 4.0)] {
        k.disc((fx + a).round(), fz + b, 3.0, 0, RUSTIC_DARK);
    }
    // ---- down
    let low = -17;
    let room = 9.4f32;
    let (dz, wz) = (d - 1, cz + 9);
    for y in low..=-1 {
        let r = if y == low { room + 1.0 } else if y <= low + 6 { room - ((y - low) as f32 / 6.0).powi(3) * 2.0 } else { 0.0 };
        for z in cz - 11..=cz + 11 {
            for x in cx - 11..=cx + 11 {
                let q = (x as f32 - fx).hypot(z as f32 - fz);
                if q <= 5.6 && y > low {
                    k.put(x, y, z, if q <= 4.5 { AIR } else if y % 4 == 0 { MINE_TIMBER } else { stone });
                }
                if q <= r && y > low {
                    k.put(x, y, z, AIR);
                } else if q <= r + 1.4 && r > 0.0 {
                    k.put(x, y, z, if y == low { if q <= room { CARPET_GREY } else { stone } } else if (x * 5 + y * 3 + z * 7).rem_euclid(5) == 0 { DEEPSTONE } else { SLATE_ROCK });
                } else if y == low + 7 && q <= room && q > 4.5 {
                    k.put(x, y, z, SLATE_ROCK);
                }
            }
        }
    }
    for a in 0..8 {
        let a = (a as f32 + 0.5) / 8.0 * std::f32::consts::TAU;
        let (x, z) = ((fx + a.sin() * 5.4).round() as i32, (fz - a.cos() * 5.4).round() as i32);
        k.fill((x, low + 1, z), (x, low + 7, z), MINE_TIMBER);
    }
    k.helix((fx, fz), (2.0, 4.0), (low, 0), 8.0, 0.40, SPRUCE, KEEP);
    k.brink((cx - 5, cz - 5, cx + 5, cz + 5), 0, st(DARK_OAK, shape::FENCE));
    // a horn to every chair
    for i in 0..7 {
        let a = (i as f32 + 0.5) / 7.0 * std::f32::consts::TAU;
        if a.cos() < -0.8 {
            continue;
        }
        let (x, z) = ((fx + a.sin() * 7.6).round() as i32, (fz - a.cos() * 7.6).round() as i32);
        let dir = if a.sin().abs() > a.cos().abs() { if a.sin() > 0.0 { W } else { E } } else if a.cos() > 0.0 { S } else { N };
        k.bench(ST_DESK, x, low + 1, z, dir);
        let (px, pz) = (x + DIR[dir].0, z + DIR[dir].1);
        for y in low + 4..=low + 6 {
            k.soft(px, y, pz, st(tin, shape::THIN));
        }
        k.soft(px, low + 3, pz, st(tin, shape::SLAB_TOP));
        k.prop(p::CANDLES, x as f32 + 0.5, low as f32 + 1.9, z as f32 + 0.5, 0.0);
    }
    k.place("signal", (cx - 7, cz - 7, cx + 7, cz + 7), low + 1);
    // ---- the south wall was sound until the spring. It is boarded, and propped, and there are gaps between the boards
    for z in wz - 1..=dz {
        for x in cx - 3..=cx + 3 {
            for y in low..=low + 5 {
                let hole = ((x - cx) as f32 / 2.4).hypot((y - low - 2) as f32 / 2.6) <= 1.0 && z < dz;
                k.put(x, y, z, if hole && y > low { AIR } else if (x + y + z).rem_euclid(4) == 0 { DEEPSTONE } else { SLATE_ROCK });
            }
        }
    }
    k.hollow((cx - 2, wz - 1, cx + 2, wz - 1), low + 1, low + 4);
    for y in low + 1..=low + 4 {
        for x in cx - 2..=cx + 2 {
            // (at the height of one's eyes there is a gap one can put a lamp to)
            let gap = y == low + 2 && (x == cx || x == cx - 1) || y == low + 4 && x == cx + 1;
            if !gap {
                k.put(x, y, wz, st(if (x + y) % 2 == 0 { GREY_WOOD } else { SPRUCE }, shape::PANEL + N as u16));
            }
        }
    }
    for x in [cx - 2, cx + 2] {
        k.fill((x, low + 1, wz - 1), (x, low + 4, wz - 1), MINE_TIMBER);
    }
    k.strut((cx + 1, low + 3, wz - 1), (cx + 1, low + 1, wz - 3), st(MINE_TIMBER, 0));
    // (two of them, close together, a good way in)
    k.put(cx, low + 2, dz - 1, st(LAMP_WARM, shape::THIN));
    k.put(cx - 1, low + 2, dz - 1, st(LAMP_WARM, shape::THIN));
    k.prop(p::BLACKBOARD, fx + 4.6, low as f32 + 2.2, fz + 7.4, 0.0);
    k.prop(p::BLACKBOARD, fx - 4.4, low as f32 + 2.2, fz + 7.4, 0.0);
    k.prop(p::BENCH, fx - 0.5, low as f32 + 1.0, fz - 5.6, 2.0);
    for i in 0..4 {
        let a = (i as f32 + 0.5) / 4.0 * std::f32::consts::TAU;
        k.put((fx + a.sin() * 6.6).round() as i32, low + 5, (fz - a.cos() * 6.6).round() as i32, st(LANTERN, 1));
    }
    k.put(cx, -5, cz, st(LANTERN, 1));
    for y in -4..=6 {
        k.soft(cx, y, cz, CHAIN);
    }
    k.hang(cx - 3, 6, cz - 3, 1, st(LANTERN, 1));
    k.hang(cx + 3, 6, cz + 3, 1, st(LANTERN, 1));
    // ---- by the door: hooks for coats, a shelf for shoes, somebody to say hush
    let zf = cz - 7;
    k.fill((cx - 1, 1, zf), (cx + 1, 3, zf + 2), AIR);
    k.fill((cx - 1, 1, zf + 1), (cx + 1, 3, zf + 1), stone);
    k.door(cx, 1, zf + 1, N, DOOR_BLACK);
    k.fill((cx - 1, 4, zf - 1), (cx + 1, 4, zf - 1), st(lip, shape::SLAB));
    k.prop(p::COAT_RACK, fx + 4.0, 1.0, fz - 3.0, 0.0);
    k.bench(ST_DESK, cx - 4, 1, cz - 4, E);
    k.place("lobby", (cx - 4, cz - 5, cx + 4, cz + 4), 1);
    k.floor((cx - 1, 0, cx + 1, zf), 0, |x, z| if (x + z) % 3 == 0 { GRAVEL } else { RUSTIC_DARK });
    for q in [-1, 1] {
        k.prop(p::BENCH, (cx + q * 5) as f32 + 0.5, 1.0, 1.8, 2.0);
        k.fill((cx + q * 3, 1, 1), (cx + q * 3, 2, 1), st(stone, shape::WALL));
        k.put(cx + q * 3, 3, 1, st(LANTERN, 0));
    }
    k.entry(cx, 0);
    k.storeys = 2;
}

fn assay(k: &mut Work) {
    // what is brought up is weighed here, and paid for. So is what is not brought up: they set his share in the one pan
    // and, in the other, what there was to bury
    k.sheet(42, 9);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (x0, x1, z0, z1) = (2, w - 3, 5, d - 3);
    let mz = (z0 + z1) / 2;
    let rich = k.o.tier >= 3;
    let (board, band, stud) = if rich { (k.pick(&[SIDING_BLACK, DARK_OAK, LACQUER_BLACK]), BRASS, GOLD) } else { (DARK_OAK, RIVETED, BRASS) };
    // ---- a strongbox, with bands round it, and a lid
    let hz = (z1 - z0) as f32 * 0.5;
    let lid = |z: i32, y: i32| ((z as f32 - z0 as f32 - hz) / (hz + 0.4)).hypot((y - 9) as f32 / 7.4) <= 1.0;
    k.fill((x0, 0, z0), (x1, 0, z1), RUSTIC_DARK);
    k.hull((x0, 1, z0), (x1, 17, z1), |x, y, z| (x0..=x1).contains(&x) && (z0..=z1).contains(&z) && y >= 1 && (y <= 9 || lid(z, y)), |x, y, z| {
        let hoop = (x - x0) % 5 == 0 || x == x1 || x == x0;
        let edge = y == 1 || y == 9 || (x == x0 || x == x1) && (z == z0 || z == z1);
        if edge || hoop { if edge && hoop || (y + z) % 4 == 0 && hoop { stud } else { band } } else { board }
    });
    k.fill((x0 - 1, 9, z0 - 1), (x1 + 1, 9, z0 - 1), st(band, shape::SLAB_TOP));
    k.fill((x0 - 1, 10, z0 - 1), (x1 + 1, 10, z0 - 1), st(band, shape::SLAB));
    k.soften((x0, 10, z0 - 1), (x1, 18, z1 + 1));
    for x in [x0, x1] {
        for z in [z0, z1] {
            for (a, b) in [(-1, 0), (0, -1), (1, 0), (0, 1), (0, 0)] {
                k.soft(x + a, 1, z + b, band);
                k.soft(x + a, 0, z + b, band);
            }
        }
        // a ring to lift it by
        let out = if x == x0 { -1 } else { 1 };
        for i in 0..20 {
            let a = i as f32 / 20.0 * std::f32::consts::TAU;
            k.put(x + out, (5.4 + a.cos() * 2.0).round() as i32, (mz as f32 + a.sin() * 2.4).round() as i32, stud);
        }
    }
    // ---- the lock is the way in
    for y in 1..=11 {
        for x in cx - 4..=cx + 4 {
            let e = (x - cx).abs();
            if y < 11 || e < 4 {
                k.put(x, y, z0 - 1, if e == 4 || y == 11 || y == 10 && e == 3 { stud } else { BRASS });
            }
            let hole = (e as f32).hypot(y as f32 - 6.5) <= 2.0;
            let slot = y < 6 && e <= 1;
            if hole || slot {
                k.put(x, y, z0 - 1, AIR);
                k.put(x, y, z0, if y > 4 { LAMP_WARM } else { BLACK_MARBLE });
                if y > 4 {
                    k.put(x, y, z0, GLASS_AMBER);
                }
            }
        }
    }
    k.fill((cx, 1, z0), (cx, 2, z0), AIR);
    k.door(cx, 1, z0, N, DOOR_GILT);
    k.put(cx, 3, z0, GLASS_AMBER);
    k.sign(cx, 13, z0 - 1, N);
    // ---- on the lid, the thing itself
    let base = 17;
    k.disc(cx as f32, mz as f32, 2.6, base - 1, band);
    k.disc(cx as f32, mz as f32, 2.6, base, stud);
    for (y, r) in [(base + 1, 1.5f32), (base + 2, 1.2), (base + 10, 1.2)] {
        k.disc(cx as f32, mz as f32, r, y, BRASS);
    }
    k.fill((cx, base + 3, mz), (cx, base + 14, mz), BRASS);
    for y in base + 3..base + 10 {
        for (a, b) in DIR {
            k.put(cx + a, y, mz + b, st(BRASS, shape::PLATE + match (a, b) { (0, -1) => S, (1, 0) => W, (0, 1) => N, _ => E } as u16));
        }
    }
    k.put(cx, base + 15, mz, stud);
    k.put(cx, base + 16, mz, st(stud, shape::POST));
    // a dial at its throat, and a tongue on the beam to point at it
    for a in -3..=3i32 {
        k.put(cx + a, base + 9 - (3 - a.abs()) / 2, mz - 1, st(if a == 0 { GOLD } else { PLASTER_CREAM }, shape::PANEL + S as u16));
    }
    let (py, reach, far, every) = (base as f32 + 13.5, 8i16, 0.13f32, 21.0);
    let mut b = vec![];
    for a in -reach..=reach {
        b.push(([a, 0, 0], if a.abs() < 6 { BRASS } else { st(BRASS, shape::BEAM_X) }));
        if a.abs() < 4 {
            b.push(([a, 1, 0], st(BRASS, shape::SLAB)));
        }
        if a.abs() == reach {
            b.push(([a, 1, 0], st(stud, shape::POST)));
        }
    }
    b.extend((1..=4).map(|y| ([0, -y, -1], st(STEEL_DARK, shape::THIN))));
    k.mover(v(cx as f32 + 0.5, py, mz as f32 + 0.5), Motion::Swing { axis: 2, far, every, late: 0.75 }, b);
    // (about the axis that goes away from the street, the end with the higher x goes up first)
    let lift = 2.0 * reach as f32 * far.sin();
    for (q, late) in [(1i32, 0.0f32), (-1, 0.5)] {
        let mut b = vec![([0, 0, 0], CHAIN), ([0, -1, 0], st(BRASS, shape::POST)), ([0, -2, 0], st(BRASS, 0))];
        for (a, c) in [(-1i16, -1i16), (1, -1), (-1, 1), (1, 1)] {
            b.push(([a, -3, c], CHAIN));
            b.push(([a, -4, c], CHAIN));
            b.push(([a, -5, c], CHAIN));
        }
        b.push(([-1, -2, 0], st(BRASS, shape::BEAM_X)));
        b.push(([1, -2, 0], st(BRASS, shape::BEAM_X)));
        for a in -2..=2i16 {
            for c in -2..=2i16 {
                let l = (a as f32).hypot(c as f32);
                if l <= 2.3 {
                    b.push(([a, -7, c], if l > 1.6 { BRASS } else { st(BRASS, shape::SLAB) }));
                    if l > 1.6 {
                        b.push(([a, -6, c], st(BRASS, shape::CARPET)));
                    }
                }
            }
        }
        if q > 0 {
            for (a, y, c, s) in [(0, -6, 0, GOLD), (1, -6, 0, GOLD), (0, -6, 1, GOLD), (-1, -6, 0, st(GOLD, shape::SLAB)), (0, -6, -1, st(GOLD, shape::SLAB)), (0, -5, 0, st(GOLD, shape::SLAB))] {
                b.push(([a, y, c], s));
            }
        } else {
            for (a, y, c, s) in [(0, -6, -1, st(SAILCLOTH, shape::SLAB)), (0, -6, 0, SAILCLOTH), (0, -6, 1, st(SAILCLOTH, shape::SLAB)), (1, -6, 0, st(LANTERN, 0))] {
                b.push(([a, y, c], s));
            }
        }
        k.mover(v((cx + q * reach as i32) as f32 + 0.5, py - lift * 0.5 - 0.4, mz as f32 + 0.5), Motion::Slide { axis: 1, far: lift, every, rest: 0.0, late }, b);
    }
    // ---- inside: a counter to push it over, and the people who know what it is
    k.floor((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 0, |x, z| if (x + z) % 2 == 0 { TILE_CHECK } else { BLACK_MARBLE });
    k.level((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 8, DARK_OAK);
    for x in [x0 + 5, x1 - 5] {
        for z in [mz - 2, mz + 3] {
            k.fill((x, 1, z), (x, 7, z), st(band, shape::WALL));
        }
    }
    k.flight((x1 - 1, 1, z0 + 2), S, 8, 1, DARK_OAK, KEEP);
    k.brink((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 8, st(stud, shape::FENCE));
    k.bench(ST_REGISTER, cx - 2, 1, mz, N);
    k.bench(ST_COUNTER, cx - 1, 1, mz, N);
    k.bench(ST_COUNTER, cx, 1, mz, N);
    k.bench(ST_JEWELER, x0 + 1, 1, mz - 1, E);
    k.bench(ST_JEWELER, x0 + 1, 1, mz + 1, E);
    k.bench(ST_FORGE, x0 + 1, 1, z1 - 2, E);
    k.prop(p::SCALE, cx as f32 - 0.4, 2.05, mz as f32 + 0.5, 0.0);
    k.prop(p::SAFE, cx as f32 + 3.5, 1.0, z1 as f32 - 0.6, 0.0);
    k.prop(p::BENCH, cx as f32 - 3.0, 1.0, z0 as f32 + 1.6, 2.0);
    k.prop(p::BENCH, cx as f32 + 3.6, 1.0, z0 as f32 + 1.6, 2.0);
    k.prop(p::CABINET, cx as f32 - 2.0, 1.0, z1 as f32 - 0.4, 0.0);
    k.prop(p::FLASKS, x0 as f32 + 1.6, 2.0, mz as f32 + 0.5, 1.0);
    k.place("jeweller", (x0 + 1, z0 + 1, x1 - 2, z1 - 1), 1);
    // ---- in the lid, the books, and whoever keeps them
    k.bench(ST_DESK, cx - 3, 9, mz - 2, S);
    k.prop(p::BOOKCASE, cx as f32 - 3.0, 9.0, z1 as f32 - 1.6, 0.0);
    k.prop(p::BOOKCASE, cx as f32 - 1.0, 9.0, z1 as f32 - 1.6, 0.0);
    k.prop(p::DOUBLE_BED, x0 as f32 + 2.2, 9.0, mz as f32 + 1.0, 1.0);
    k.prop(p::ARMCHAIR, cx as f32 + 1.6, 9.0, z1 as f32 - 2.0, 0.0);
    k.prop(p::TRUNK, x0 as f32 + 1.8, 9.0, mz as f32 - 1.8, 1.0);
    k.place("office", (cx - 4, z0 + 3, cx + 3, z1 - 3), 9);
    k.place("bedroom", (x0 + 1, z0 + 3, cx - 5, z1 - 3), 9);
    // ---- and under the floor, everything that has not been fetched
    let low = -7;
    k.fill((x0 + 1, low, z0 + 1), (x1 - 1, -1, z1 - 1), RIVETED);
    k.hollow((x0 + 2, z0 + 2, x1 - 2, z1 - 2), low + 1, -1);
    k.floor((x0 + 2, z0 + 2, x1 - 2, z1 - 2), low, |_, _| TREAD_PLATE);
    k.flight((cx + 3, low + 1, z1 - 2), W, 7, 2, TREAD_PLATE, RIVETED);
    k.fill((cx - 4, 0, z1 - 3), (cx - 4, 0, z1 - 2), BLACK_MARBLE);
    k.brink((x0 + 2, z0 + 2, x1 - 3, z1 - 1), 0, st(stud, shape::FENCE));
    for (i, x) in [x0 + 3, x0 + 6, x0 + 9, x0 + 12].into_iter().enumerate() {
        if i == 1 || i == 2 {
            k.bench(ST_VAULT, x, low + 1, z0 + 2, S);
        } else {
            k.prop(p::GOLD_BARS, x as f32 + 0.5, low as f32 + 1.0, z0 as f32 + 2.6, 2.0);
        }
    }
    for i in 0..3 {
        k.prop(p::SAFE, x0 as f32 + 2.7, low as f32 + 1.0, z0 as f32 + 4.6 + i as f32 * 1.6, 1.0);
        k.prop(p::GOLD_BARS, x1 as f32 - 1.8, low as f32 + 1.0, z0 as f32 + 4.6 + i as f32 * 1.6, 3.0);
    }
    k.place("strongroom", (x0 + 2, z0 + 2, x1 - 2, z1 - 4), low + 1);
    for (x, y, z) in [(cx - 4, 7, mz - 3), (cx + 3, 7, mz - 3), (cx - 3, 7, mz + 4), (cx - 1, 14, mz), (cx + 4, 13, mz), (cx - 4, -1, z0 + 4), (cx + 4, -1, z0 + 4)] {
        k.soft(x, y, z, st(LANTERN, 1));
    }
    k.floor((cx - 2, 0, cx + 2, z0 - 1), 0, |x, _| if (x - cx).abs() == 2 { RUSTIC_DARK } else { TILE_SLATE });
    for q in [-1, 1] {
        k.fill((cx + q * 6, 1, 1), (cx + q * 6, 4, 1), st(band, shape::WALL));
        k.put(cx + q * 6, 5, 1, st(LANTERN, 0));
        k.prop(p::BENCH, (cx + q * 8) as f32 + 0.5, 1.0, 2.0, 2.0);
    }
    k.entry(cx, 0);
    k.storeys = 2;
}

fn furnace(k: &mut Work) {
    // it has not been out since it was lit, and it was lit before the town. Four hundred feed it and call that a service.
    // The first of every tapping is run into a mould by itself and set aside: it is always the same weight. They asked
    // a doctor once what that is the weight of, and he told them
    k.sheet(104, 14);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let fx = cx as f32;
    let (zf, ze) = (10, 57);
    let fz = 72.0f32;
    let brick = k.pick(&[DARK_BRICK, BLACK_BRICK, BROWN_BRICK]);
    let (iron, trim) = (RIVETED, if k.o.tier >= 4 { BRASS } else { COPPER });
    let roof = if k.o.tier >= 4 { ROOF_COPPER } else { VERDIGRIS };
    let bays = [14, 22, 30, 38, 46, 54];
    // ---- the ground it stands on
    k.floor((2, 0, w - 3, d - 2), 0, |x, z| if (x * 7 + z * 5) % 13 < 3 { CINDER } else if (x + z) % 2 == 0 { PAVER_DARK } else { COBBLE });
    // ---- the nave: ribs of iron, with brick between them, sprung from both sides and meeting in a point
    let spring = 32;
    let arch = |a: i32| spring + (14.4 * (1.0 - (a.abs().min(13) as f32 / 13.4).powf(1.55)).powf(0.82)).round() as i32;
    for z in zf..=ze {
        let rib = bays.contains(&z) || z == zf || z == ze;
        for x in cx - 13..=cx + 13 {
            let a = (x - cx).abs();
            let t = arch(a);
            let from = if a == 13 { spring } else { arch(a + 1).min(t - 1) + 1 };
            for y in 1..=t + 1 {
                let s = if y == t + 1 {
                    if rib || a == 0 { trim } else { roof }
                } else if y >= from.min(t) {
                    if rib { iron } else if a < 5 && (z % 8 == 1 || z % 8 == 3) { GLASS_AMBER } else { iron }
                } else if a == 13 {
                    if rib { iron } else { brick }
                } else if rib && y >= from - 2 && a > 0 && y > spring - 1 {
                    trim
                } else {
                    AIR
                };
                k.put(x, y, z, s);
            }
            k.put(x, 0, z, if a > 11 { RUSTIC_DARK } else if a < 7 { if (x + z) % 2 == 0 { TREAD_PLATE } else { TILE_SLATE } } else { HERRING_STONE });
        }
    }
    // tall windows over the aisles, and buttresses of pipe from outside
    for (i, z) in bays.into_iter().enumerate() {
        for q in [-1, 1] {
            k.fill((cx + q * 13, 1, z - 1), (cx + q * 12, spring, z + 1), iron);
            for y in [1, 2, 11, 12, 22, 23, spring] {
                k.fill((cx + q * 13, y, z - 1), (cx + q * 12, y, z + 1), if y < 3 { RUSTIC_DARK } else { trim });
            }
            k.put(cx + q * 11, 8, z, st(iron, shape::STAIR_TOP + if q < 0 { W } else { E } as u16));
            k.put(cx + q * 11, 7, z, st(LANTERN, 1));
            if i < 5 {
                for a in 2..=6 {
                    for y in 25..=31 {
                        if y < 31 || (a - 4i32).abs() < 2 {
                            k.put(cx + q * 13, y, z + a, if a == 4 && y < 31 { iron } else { GLASS_AMBER });
                        }
                    }
                }
            }
            // (in at the wall, out over the aisle, and down into the ground)
            let o = |x: f32, y: f32| v(fx + 0.5 + q as f32 * x, y, z as f32 + 0.5);
            k.curve(&[(o(13.6, 30.0), 0.9), (o(19.0, 28.6), 1.0), (o(25.0, 24.0), 1.1), (o(28.4, 15.0), 1.2), (o(28.6, 1.0), 1.4)], if i % 2 == 0 { iron } else { trim });
            for y in [4, 10, 16] {
                k.about(fx + q as f32 * 28.4, z as f32, 1.2, 12, 0.0, |c, x, z, _| c.put(x, y, z, trim));
            }
        }
    }
    // ---- the aisles: work below, and those who work asleep above it
    let (g, up) = (12, 13);
    for q in [-1, 1] {
        let (out, inn) = (cx + q * 25, cx + q * 14);
        let (x0, x1) = (out.min(inn), out.max(inn));
        for z in zf..=ze - 1 {
            for x in x0..=x1 {
                let a = (x - cx).abs();
                let t = 19 + (25 - a) / 2;
                let edge = a == 25 || z == zf || z == ze - 1;
                for y in 0..=t + 1 {
                    let post = bays.contains(&z) || z == zf || z == ze - 1;
                    let bay = (z - 14).rem_euclid(8);
                    let glass = a == 25 && (2..=6).contains(&bay) && ((3..=8).contains(&y) || (14..=17).contains(&y)) && bay != 4;
                    k.put(x, y, z, if y > t { if (25 - a) % 2 == 0 { st(roof, shape::SLAB) } else { roof } } else if y == t { iron } else if y == 0 { if edge { RUSTIC_DARK } else if (x + z) % 2 == 0 { PAVER_DARK } else { BLACK_BRICK } } else if y == g { if edge { trim } else { DARK_OAK } } else if edge { if post { iron } else if glass { GLASS_AMBER } else if y == 1 { RUSTIC_DARK } else { brick } } else { AIR });
                }
            }
        }
        // arches through to the nave, and a gallery that looks down into it
        for (i, z) in bays[..5].iter().enumerate() {
            for a in 2..=6 {
                let h = 9 + [0, 1, 2, 1, 0][a as usize - 2];
                k.fill((cx + q * 13, 1, z + a), (cx + q * 13, h, z + a), AIR);
                k.put(cx + q * 13, h + 1, z + a, trim);
                k.fill((cx + q * 13, up + 1, z + a), (cx + q * 13, up + 4, z + a), AIR);
                k.put(cx + q * 13, up, z + a, st(trim, shape::FENCE));
            }
            for x in [15, 16, 17, 18, 19, 20, 21, 22, 23, 24] {
                if i > 0 {
                    k.fill((cx + q * x, 1, *z), (cx + q * x, g - 1, *z), brick);
                    if x > 18 {
                        k.fill((cx + q * x, up, *z), (cx + q * x, 22, *z), brick);
                    }
                }
            }
            if i > 0 {
                k.fill((cx + q * 15, 1, *z), (cx + q * 16, 3, *z), AIR);
            }
            // rooms behind the gallery, each with its door
            k.fill((cx + q * 19, up, z + 1), (cx + q * 19, 22, z + 7), brick);
            k.door(cx + q * 19, up, z + 4, if q < 0 { E } else { W }, DOOR_STEEL);
        }
        for z in [zf + 1, zf + 2, zf + 3] {
            k.fill((cx + q * 14, up, z), (cx + q * 24, 17, z), AIR);
        }
        k.fill((cx + q * 19, up, 54), (cx + q * 19, 22, ze - 2), brick);
        k.fill((cx + q * 20, up, 54), (cx + q * 24, 22, 54), brick);
    }
    let rect = |q: i32, a: i32, b: i32, z0: i32, z1: i32| ((cx + q * a).min(cx + q * b), z0, (cx + q * a).max(cx + q * b), z1);
    let below = [["smithy", "foundry", "workshop", "armoury"], ["messhall", "kitchen", "surgery", "warehouse"]];
    let above = [["dorm", "dorm", "monkcell", "library", "dorm"], ["office", "study", "guestroom", "dorm", "council"]];
    for (s, q) in [-1, 1].into_iter().enumerate() {
        for (i, z) in bays[..5].iter().enumerate() {
            if i < 4 {
                k.room_from(below[s][i], rect(q, 14, 24, z + 1, z + 7), 1, g, &[(cx + q * 14, z + 4), (cx + q * 14, z + 3)]);
            }
            k.room(above[s][i], rect(q, 20, 24, z + 1, z + 7), up, 19);
            k.soft(cx + q * 16, 11, z + 4, st(LANTERN, 1));
            k.soft(cx + q * 16, 18, z + 4, st(LANTERN, 1));
        }
    }
    // ---- the front: eight chimneys in a row, short to tall to short, and the mouth between them
    k.fill((4, 0, 3), (w - 5, 7, zf), RUSTIC_DARK);
    k.fill((4, 8, 3), (w - 5, 8, zf), trim);
    for i in 0..4 {
        for q in [-1, 1] {
            let x = cx + q * (7 + i * 5 + (i > 0) as i32);
            let h = 78 - i * 11;
            for y in 1..=h {
                let r = if y > h - 4 { 2.9 } else if y < 10 { 2.7 } else { 2.35 };
                k.disc(x as f32, 6.0, r, y, if y > h - 4 && y < h || (y - 10) % 9 == 0 { trim } else if y < 10 { RUSTIC_DARK } else if (x * 3 + y * 5) % 17 == 0 { RUST_PLATE } else { iron });
            }
            k.disc(x as f32, 6.0, 1.5, h, AIR);
            k.disc(x as f32, 6.0, 1.5, h - 1, EMBER);
            k.smoke(x, h + 2, 6);
            // it is stoked from the street, by whoever is owing
            for y in 2..=5 {
                for a in -1..=1i32 {
                    if y < 5 || a == 0 {
                        k.put(x + a, y, 3, if y == 5 || a != 0 && y == 4 { trim } else if a == 0 || y < 4 { AIR } else { trim });
                        k.put(x + a, y, 4, if y < 4 || a == 0 && y < 5 { EMBER } else { trim });
                    }
                }
            }
            k.fill((x - 1, 2, 3), (x + 1, 2, 3), st(iron, shape::SLAB));
            k.put(x, 3, 3, st(GRATE, shape::PANEL + N as u16));
            // the lip a pipe has, that makes it sing
            for y in 0..3 {
                for a in -1..=1i32 {
                    if (a.abs() + y) < 3 {
                        k.put(x + a, 14 + y, 4, if y == 0 { trim } else { BASALT });
                    }
                }
            }
        }
    }
    for y in 9..=46 {
        for x in cx - 5..=cx + 5 {
            if y <= arch(x - cx) {
                k.put(x, y, zf - 1, if y % 8 == 0 || (x - cx).abs() == 5 { trim } else { iron });
            }
        }
    }
    let my = 29;
    for a in -8..=8i32 {
        for b in -8..=8i32 {
            let q = (a as f32).hypot(b as f32);
            if q <= 8.3 {
                let bar = a.rem_euclid(3) == 0 || b.rem_euclid(3) == 0;
                for z in 4..=zf {
                    let deep = z == zf;
                    if q > 6.6 && z >= 5 {
                        k.put(cx + a, my + b, z, if z == 5 { trim } else { iron });
                    } else if q <= 6.6 {
                        k.put(cx + a, my + b, z, if deep { iron } else if z == zf - 1 { if (a * 3 + b * 5).rem_euclid(4) == 0 { EMBER } else { MAGMA } } else if z == 6 && bar { st(STEEL_DARK, 0) } else { AIR });
                    }
                }
            }
        }
    }
    // the door under it
    for y in 1..=14 {
        for x in cx - 5..=cx + 5 {
            for z in 3..=zf {
                let e = (x - cx).abs();
                let step = (z - 3) / 2;
                let open = e as f32 <= (4.6 - step as f32 * 0.5) * (1.0 - ((y - 7).max(0) as f32 / 7.0).powf(1.6)).max(0.0).sqrt();
                if open {
                    k.put(x, y, z, if y > 7 && z == zf { GLASS_AMBER } else { AIR });
                } else {
                    k.put(x, y, z, if (z - 3) % 2 == 0 { trim } else { iron });
                }
            }
        }
    }
    k.fill((cx - 3, 0, 0), (cx + 3, 0, zf), TREAD_PLATE);
    k.fill((cx - 3, 7, zf), (cx + 3, 7, zf), trim);
    for q in [-1, 1] {
        for y in 1..=6 {
            for z in 7..=9 {
                k.put(cx + q * 3, y, z, st(iron, shape::PLATE + if q < 0 { W } else { E } as u16));
            }
        }
    }
    // ---- what runs down the middle of it: from the hearth, under three bridges, to the beds of sand by the door
    for z in 15..=61 {
        for x in cx - 2..=cx + 2 {
            k.fill((x, -2, z), (x, 0, z), BLACK_BRICK);
            if (x - cx).abs() <= 1 {
                k.put(x, 0, z, LAVA);
            } else if z > 27 {
                k.put(x, 1, z, st(iron, shape::SLAB));
            }
        }
    }
    for z in 15..=27 {
        for x in cx - 7..=cx + 7 {
            let e = (x - cx).abs();
            if e > 1 {
                k.put(x, -1, z, BLACK_BRICK);
                k.put(x, 0, z, if z % 2 == 0 && e < 7 && z > 15 && z < 27 { if e == 6 { MAGMA } else { LAVA } } else { SAND });
            }
        }
    }
    k.rail((cx - 8, 14, cx + 8, 28), 1, st(iron, shape::FENCE));
    for z in [30, 42, 54] {
        for x in cx - 4..=cx + 4 {
            // (high enough over it that people will set foot on them)
            let e = (x - cx).abs();
            let up = if x < cx { E } else { W } as u16;
            for a in -1..=1i32 {
                k.fill((x, 1, z + a), (x, 5, z + a), AIR);
                if e > 1 {
                    k.put(x, 1, z + a, if e == 4 { st(iron, shape::STAIR + up) } else { iron });
                }
                if e < 4 {
                    k.put(x, 2, z + a, if e == 3 { st(iron, shape::STAIR + up) } else { TREAD_PLATE });
                }
                if a != 0 && e < 4 {
                    k.put(x, 2, z + a * 2, st(iron, shape::SLAB_TOP));
                    k.put(x, 3, z + a * 2, st(trim, shape::FENCE));
                }
            }
        }
    }
    for x in cx - 7..=cx + 7 {
        for z in [28, 29] {
            if (x - cx).abs() > 3 {
                k.put(x, 0, z, TREAD_PLATE);
            }
        }
    }
    // the ladle goes up and down over everybody's heads
    for q in [-1, 1] {
        k.fill((cx + q * 11, 23, zf + 1), (cx + q * 11, 23, ze - 1), st(iron, shape::SLAB_TOP));
        k.fill((cx + q * 11, 24, zf + 1), (cx + q * 11, 24, ze - 1), st(trim, shape::BEAM_Z));
        for z in bays {
            k.put(cx + q * 11, 22, z, st(iron, shape::STAIR_TOP + if q < 0 { W } else { E } as u16));
        }
    }
    let mut b = vec![];
    for x in -11..=11i16 {
        for z in [-1, 1] {
            b.push(([x, 0, z], if x.abs() % 4 == 3 { trim } else { STEEL_DARK }));
        }
        if x.abs() % 3 == 0 {
            b.push(([x, 0, 0], st(STEEL_DARK, shape::BEAM_Z)));
        }
    }
    for y in 1..=4 {
        for (x, z) in [(-2, 0), (2, 0)] {
            b.push(([x, -y, z], CHAIN));
        }
    }
    for y in 0..=5i16 {
        for x in -3..=3i16 {
            for z in -3..=3i16 {
                let q = (x as f32).hypot(z as f32);
                let r = 2.6 + (y == 0) as i32 as f32 * 0.5 - (y == 5) as i32 as f32 * 0.6;
                if q <= r {
                    b.push(([x, -5 - y, z], if q > r - 1.0 || y == 5 { if y == 0 || y == 3 { trim } else { RUST_PLATE } } else if y == 0 { continue } else if y == 1 { EMBER } else { continue }));
                }
            }
        }
    }
    k.mover(v(fx + 0.5, 25.5, 20.5), Motion::Slide { axis: 2, far: 30.0, every: 96.0, rest: 0.10, late: 0.0 }, b);
    // seats, in rows, on both sides of the river
    for z in (32..=52).step_by(3) {
        if (40..=44).contains(&z) || z == 53 {
            continue;
        }
        for q in [-1.0f32, 1.0] {
            for a in [5.6, 8.4] {
                k.prop(p::PEW, fx + 0.5 + q * a, 1.0, z as f32 + 0.5, 2.0);
            }
        }
    }
    k.bench(ST_ALTAR, cx - 5, 1, ze - 1, N);
    k.bench(ST_ANVIL, cx + 5, 1, ze - 1, N);
    k.focus(cx - 5, 1, ze - 2, N);
    for q in [-1, 1] {
        k.prop(p::BRAZIER, (cx + q * 8) as f32 + 0.5, 1.0, ze as f32 - 0.5, 0.0);
    }
    k.place("nave", (cx - 10, 31, cx + 10, 53), 1);
    // ---- over the door a loft, where the pipes are played: that is what the chimneys are
    k.fill((cx - 12, g, zf + 1), (cx + 12, g, zf + 4), DARK_OAK);
    for x in cx - 12..=cx + 12 {
        k.put(x, g, zf + 4, trim);
        k.put(x, up, zf + 4, st(trim, shape::FENCE));
    }
    for q in [-1, 1] {
        k.fill((cx + q * 13, up, zf + 1), (cx + q * 13, up + 3, zf + 2), AIR);
        for i in 0..5 {
            let x = cx + q * (4 + i * 2);
            k.fill((x, up + 1, zf + 1), (x, up + 14 - i * 2, zf + 1), st(BRASS, shape::POST));
            k.put(x, up, zf + 1, BRASS);
        }
    }
    k.fill((cx - 2, up, zf + 1), (cx + 2, up + 1, zf + 1), GREEBLE_DARK);
    k.put(cx, up + 1, zf + 1, st(GAUGES, 0));
    k.bench(ST_STAGE, cx + 1, up, zf + 2, S);
    k.prop(p::BENCH, fx - 1.2, up as f32, zf as f32 + 3.0, 0.0);
    k.place("concert", (cx - 3, zf + 2, cx + 3, zf + 3), up);
    // a pulpit on one of the piers, for whoever calls the shifts
    let py = 6;
    k.fill((cx - 11, py - 1, 37), (cx - 9, py - 1, 39), trim);
    k.fill((cx - 10, py - 2, 38), (cx - 10, py - 2, 38), st(trim, shape::STAIR_TOP + W as u16));
    k.rail((cx - 11, 37, cx - 9, 39), py, st(trim, shape::FENCE));
    k.flight((cx - 11, 1, 44), N, 5, 1, iron, KEEP);
    k.put(cx - 11, py - 1, 39, trim);
    k.put(cx - 11, py, 39, AIR);
    k.put(cx - 10, py, 39, AIR);
    k.bench(ST_LECTERN, cx - 9, py, 38, W);
    k.fill((cx - 11, py + 4, 37), (cx - 9, py + 4, 39), st(trim, shape::SLAB_TOP));

    // ---- the hearth itself. It stands where the altar would, and goes up through the roof
    let body = |y: f32| outline(&[(0.0, 10.8), (9.0, 10.6), (12.0, 8.8), (16.0, 8.8), (24.0, 11.2), (30.0, 10.8), (44.0, 8.4), (60.0, 6.2), (66.0, 5.6)], y);
    let near = |x: i32, z: i32| (x as f32 - fx).hypot(z as f32 - fz);
    // a ring to walk in, all the way round, and its roof
    for z in ze - 2..d {
        for x in 0..w {
            let q = near(x, z);
            if q > 17.4 || z < ze {
                continue;
            }
            let t = 20 + ((17.4 - q) * 0.8) as i32;
            for y in 0..=t + 1 {
                let turn = ((x as f32 - fx).atan2(z as f32 - fz) / std::f32::consts::TAU * 16.0).rem_euclid(1.0);
                k.put(x, y, z, if y == t + 1 { roof } else if y == t { iron } else if y == 0 { if (x + z) % 2 == 0 { TREAD_PLATE } else { BLACK_BRICK } } else if q > 16.2 { if y == 1 || y > 17 { RUSTIC_DARK } else if turn < 0.22 || turn > 0.78 { iron } else if (4..=15).contains(&y) { GLASS_AMBER } else { brick } } else { AIR });
            }
        }
    }
    k.fill((cx - 11, 1, ze - 2), (cx + 11, 21, ze + 3), AIR);
    // (the wall over the arch, where the nave stops)
    for x in cx - 13..=cx + 13 {
        for y in 20..=arch(x - cx) {
            let e = (x - cx).abs();
            let gap = (e as f32 / 11.6).powi(2) + ((y - 14) as f32 / 13.0).powi(2) <= 1.0;
            for z in [ze - 1, ze] {
                if gap { k.put(x, y, z, AIR) } else { k.put(x, y, z, if (e as f32 / 12.6).powi(2) + ((y - 14) as f32 / 14.2).powi(2) <= 1.0 { trim } else { brick }) }
            }
        }
    }
    let skin = |x: i32, y: i32, z: i32| {
        let crack = ((x * 3 + z * 5) as f32 * 0.31 + (y as f32 * 0.55).sin() * 2.2).sin().abs() < 0.10 && (12..=34).contains(&y);
        if crack { MAGMA } else if y % 6 == 0 { trim } else if (x * 5 + y * 3 + z * 7).rem_euclid(13) < 2 { RUST_PLATE } else { iron }
    };
    k.hull((0, 1, 40), (w - 1, 66, d - 1), |x, y, z| (1..=66).contains(&y) && near(x, z) <= body(y as f32), skin);
    k.disc(fx, fz, 9.6, 1, BLACK_BRICK);
    // where it is tapped
    let tz = (fz - 10.8) as i32;
    for y in 0..=9 {
        for x in cx - 4..=cx + 4 {
            let e = (x - cx).abs();
            let hole = (e as f32 / 2.4).powi(2) + (y as f32 / 6.0).powi(2) <= 1.0;
            for z in tz - 1..=tz + 3 {
                if hole {
                    k.put(x, y, z, if y == 0 || y == 1 && z > tz { LAVA } else if z == tz + 3 { MAGMA } else { AIR });
                } else if z <= tz + 1 && (e as f32 / 4.4).powi(2) + (y as f32 / 9.0).powi(2) <= 1.0 {
                    k.put(x, y, z, if z == tz - 1 { trim } else { BLACK_BRICK });
                }
            }
        }
    }
    for z in tz - 3..tz {
        for x in cx - 1..=cx + 1 {
            k.put(x, 0, z, LAVA);
            k.put(x, 1, z, AIR);
        }
        for x in [cx - 2, cx + 2] {
            k.put(x, 0, z, BLACK_BRICK);
            k.put(x, 1, z, st(iron, shape::SLAB));
        }
    }
    // the ring that gives it breath
    for i in 0..120 {
        let a = i as f32 / 120.0 * std::f32::consts::TAU;
        k.ball(v(fx + 0.5 + a.sin() * 13.2, 13.6, fz + 0.5 - a.cos() * 13.2), v(1.3, 1.3, 1.3), if i % 15 < 2 { trim } else { COPPER });
    }
    for i in 0..10 {
        let a = (i as f32 + 0.5) / 10.0 * std::f32::consts::TAU;
        k.curve(&[(v(fx + 0.5 + a.sin() * 13.0, 12.6, fz + 0.5 - a.cos() * 13.0), 0.8), (v(fx + 0.5 + a.sin() * 11.6, 10.4, fz + 0.5 - a.cos() * 11.6), 0.7), (v(fx + 0.5 + a.sin() * 9.8, 9.6, fz + 0.5 - a.cos() * 9.8), 0.7)], trim);
        let (x, z) = ((fx + a.sin() * 15.2).round() as i32, (fz - a.cos() * 15.2).round() as i32);
        if k.free(x, 9, z) {
            k.put(x, 9, z, st(LANTERN, 1));
            let mut y = 10;
            while k.free(x, y, z) && y < 24 {
                k.put(x, y, z, CHAIN);
                y += 1;
            }
        }
    }
    for (i, a) in [0.30f32, 0.44, 0.56, 0.70].into_iter().enumerate() {
        let a = a * std::f32::consts::TAU;
        let (x, z) = (fx + 0.5 + a.sin() * 15.0, fz + 0.5 - a.cos() * 15.0);
        k.prop(p::BENCH, x, 1.0, z, if i == 0 { 3.0 } else if i == 3 { 1.0 } else { 0.0 });
    }
    k.place("foundry", (cx - 15, 78, cx + 15, 86), 1);
    // ---- four posts by two all round it, and a stair that goes round between
    let (r0, r1, y0, y1) = (9.8f32, 12.0f32, 36, 60);
    k.about(fx, fz, 13.0, 10, 0.05, |c, x, z, _| {
        for y in 22..=y1 + 1 {
            c.put(x, y, z, if y % 12 == 0 { trim } else { iron });
        }
    });
    for y in [y0, y1] {
        k.ring(fx, fz, if y == y0 { 9.6 } else { 5.4 }, 12.9, y, TREAD_PLATE);
        k.ring(fx, fz, 12.3, 13.3, y, iron);
    }
    k.ring(fx, fz, 12.3, 13.3, 48, iron);
    let at = 0.90;
    k.helix((fx, fz), (r0, r1), (y0, y1), 25.4, at, TREAD_PLATE, KEEP);
    for z in (fz - 15.0) as i32..=(fz + 15.0) as i32 {
        for x in cx - 15..=cx + 15 {
            let q = near(x, z);
            if q <= r1 + 0.35 || q > r1 + 1.35 {
                continue;
            }
            // a string and a handrail for it
            let turn = ((x as f32 - fx).atan2(fz - z as f32) / std::f32::consts::TAU - at).rem_euclid(1.0);
            let h = turn * 25.4;
            if h < (y1 - y0) as f32 {
                k.soft(x, y0 + 1 + h as i32, z, st(iron, 0));
                k.soft(x, y0 + 2 + h as i32, z, st(trim, shape::FENCE));
            }
            k.soft(x, y1 + 1, z, st(trim, shape::FENCE));
        }
    }
    k.brink((cx - 12, (fz - 12.0) as i32, cx + 12, (fz + 12.0) as i32), y1, st(trim, shape::FENCE));
    // the throat of it. One can look in
    for y in y1 + 1..=66 {
        k.disc(fx, fz, 6.0, y, KEEP);
    }
    k.disc(fx, fz, 5.4, y1 - 1, MAGMA);
    k.disc(fx, fz, 5.8, y1, iron);
    k.disc(fx, fz, 4.4, y1, EMBER);
    k.ring(fx, fz, 4.4, 5.6, y1 + 1, st(trim, shape::WALL));
    k.flame(v(fx + 0.5, y1 as f32 + 1.0, fz + 0.5), 4);
    k.smoke(cx, y1 + 16, fz as i32);
    for q in [-1, 1] {
        k.prop(p::BENCH, fx + 0.5 + q as f32 * 9.0, y1 as f32 + 1.0, fz + 0.5, if q < 0 { 1.0 } else { 3.0 });
    }
    // and behind, over the hoist, the hut of the one who says how much, and when
    let (h0, h1) = (fz as i32 + 11, fz as i32 + 16);
    k.fill((cx - 4, y1, h0), (cx + 4, y1, h1), DARK_OAK);
    k.walls((cx - 4, h0, cx + 4, h1), y1 + 1, y1 + 5, brick);
    k.hollow((cx - 3, h0 + 1, cx + 3, h1 - 1), y1 + 1, y1 + 5);
    for x in [cx - 4, cx + 4] {
        k.fill((x, y1 + 2, h0 + 2), (x, y1 + 4, h0 + 3), GLASS_AMBER);
        for z in [h0, h1] {
            k.fill((x, y1 + 1, z), (x, y1 + 5, z), iron);
        }
    }
    k.fill((cx - 2, y1 + 2, h0), (cx + 2, y1 + 4, h0), GLASS_AMBER);
    k.roof((cx - 4, h0, cx + 4, h1), y1 + 6, Roof::Hip, roof, 1);
    k.fill((cx - 4, y1 + 6, h0), (cx + 4, y1 + 6, h1), DARK_OAK);
    k.door(cx - 3, y1 + 1, h0, N, DOOR_STEEL);
    for z in h0 - 2..h0 {
        for x in cx - 4..=cx - 2 {
            if k.free(x, y1, z) || k.c.get(x, y1, z) == iron {
                k.put(x, y1, z, TREAD_PLATE);
            }
            k.fill((x, y1 + 1, z), (x, y1 + 3, z), AIR);
        }
    }
    k.bench(ST_LEVER, cx + 1, y1 + 1, h0 + 1, S);
    k.prop(p::BED, cx as f32 + 2.6, y1 as f32 + 1.0, h1 as f32 - 1.1, 0.0);
    k.prop(p::DESK, cx as f32 - 1.0, y1 as f32 + 1.0, h1 as f32 - 0.6, 0.0);
    k.hang(cx, y1 + 5, h0 + 2, 0, st(LANTERN, 1));
    k.place("keeper", (cx - 3, h0 + 1, cx + 3, h1 - 1), y1 + 1);
    for x in [cx - 2, cx + 2] {
        for z in [d - 3, d - 1] {
            k.fill((x, 0, z), (x, y1 + 11, z), iron);
        }
        for y in (6..y1 + 10).step_by(9) {
            k.put(x, y, d - 2, trim);
            k.fill((cx - 1, y, d - 1), (cx + 1, y, d - 1), st(iron, shape::BEAM_X));
        }
    }
    k.fill((cx - 2, y1 + 11, d - 3), (cx + 2, y1 + 11, d - 1), iron);
    k.mover(v(fx + 0.5, 2.0, d as f32 - 1.6), Motion::Slide { axis: 1, far: y1 as f32 + 1.0, every: 40.0, rest: 0.14, late: 0.0 }, (-1..=1).flat_map(|x| (0..=2).map(move |y| ([x, y, 0], if y == 2 { ORE_COAL } else { RUST_PLATE }))).chain((3..=6).map(|y| ([0, y, 0], CHAIN))).collect());
    k.mover(v(fx + 0.5, y1 as f32 + 13.5, d as f32 - 1.6), Motion::Swing { axis: 0, far: 9.0, every: 40.0, late: 0.0 }, wheel(2, RUST_HEAVY, trim));

    // ---- two stoves, that heat the wind for it. At the foot of each there is a chapel
    for (s, q) in [-1i32, 1].into_iter().enumerate() {
        let (sx, sz) = (cx + q * 18, 82);
        let (sf, zf) = (sx as f32, sz as f32);
        for y in 0..=40 {
            k.drum(sf, zf, 5.0, y, y, if y == 0 { RUSTIC_DARK } else if y % 10 == 0 || y == 1 { trim } else if (y * 7) % 11 == 0 { RUST_PLATE } else { iron });
        }
        k.disc(sf, zf, 4.6, 0, BLACK_MARBLE);
        k.disc(sf, zf, 4.6, 11, iron);
        k.dome(sf, 41, zf, 5.4, 5, trim, Some(st(trim, shape::POST)));
        k.smoke(sx, 48, sz);
        let e = v(fx, 0.0, fz) - v(sf, 0.0, zf);
        let u = e / e.length();
        for t in 0..18 {
            let p = v(sf, 0.0, zf) + u * (3.0 + t as f32 * 0.4);
            for a in -1..=1 {
                for y in 1..=4 {
                    let (x, z) = ((p.x - u.z * a as f32).round() as i32, (p.z + u.x * a as f32).round() as i32);
                    if near(x, z) > 14.0 {
                        k.put(x, y, z, AIR);
                        k.put(x, 0, z, BLACK_MARBLE);
                    }
                }
            }
        }
        k.curve(&[(v(sf + 0.5, 44.0, zf + 0.5), 1.4), (v(sf + 0.5 + u.x * 3.0, 47.0, zf + u.z * 3.0), 1.5), (v(sf + u.x * 7.0, 40.0, zf + u.z * 7.0), 1.4), (v(fx + 0.5 - u.x * 9.6, 26.0, fz + 0.5 - u.z * 9.6), 1.4)], trim);
        if s == 0 {
            // whoever went in is in every rail and every nail since. There is no stone; there is this
            k.bench(ST_ALTAR, sx - 2, 1, sz + 1, E);
            k.prop(p::CANDLES, sf - 1.4, 1.0, zf + 3.4, 0.0);
            k.prop(p::PEW, sf + 1.6, 1.0, zf + 2.6, 3.0);
            k.place("chapel", (sx - 3, sz - 3, sx + 3, sz + 3), 1);
        } else {
            k.prop(p::STRETCHER, sf + 2.6, 1.0, zf + 1.0, 0.0);
            k.prop(p::STRETCHER, sf + 0.4, 1.0, zf + 2.4, 0.0);
            k.bench(ST_APOTHECARY, sx + 3, 1, sz - 2, W);
            k.place("ward", (sx - 3, sz - 3, sx + 3, sz + 3), 1);
        }
        for (a, b) in [(-2, 0), (2, 0)] {
            k.hang(sx + a, 10, sz + b, 5, st(LANTERN, 1));
        }
    }

    // ---- a tower on each side, for the stairs, and for whoever has to live near it
    for (s, q) in [-1, 1].into_iter().enumerate() {
        let (x0, x1) = ((cx + q * 25).min(cx + q * 14), (cx + q * 25).max(cx + q * 14));
        let (z0, z1) = (ze - 1, ze + 9);
        let top = 50;
        for y in 0..=top {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    let (a, b) = (x == x0 || x == x1, z == z0 || z == z1);
                    let level = y % 12 == 0 && y < top;
                    let i = if a { z - z0 } else { x - x0 };
                    let post = a && b || (a || b) && i % 5 == 0;
                    let glass = (a || b) && (4..=8).contains(&(y % 12)) && i % 5 != 0 && !(a && b) && (y > 12 || a);
                    k.put(x, y, z, if a || b { if level || y == top { trim } else if post { iron } else if glass { GLASS_AMBER } else if y < 3 { RUSTIC_DARK } else { brick } } else if level { DARK_OAK } else { AIR });
                }
            }
        }
        let lane = if q < 0 { x0 + 2 } else { x1 - 1 };
        k.switchback((lane, z0 + 1), S, 6, 0, 48, TREAD_PLATE, iron);
        for y in [12, 24, 36] {
            // (one gets off here)
            let inner = if q < 0 { lane } else { lane - 1 };
            k.put(inner, y + 1, z0 + 1, AIR);
            if q < 0 {
                k.put(lane - 1, y + 1, z0 + 1, st(iron, shape::PLATE_L + 3));
            } else {
                k.put(lane, y + 1, z0 + 1, st(iron, shape::PLATE_L));
            }
        }
        let rail = if q < 0 { lane + 1 } else { lane - 2 };
        for y in [12, 24, 36, 48] {
            for z in z0 + 2..z1 {
                k.soft(rail, y + 1, z, st(trim, shape::FENCE));
            }
        }
        let room = if q < 0 { (rail + 1, z0 + 1, x1 - 1, z1 - 1) } else { (x0 + 1, z0 + 1, rail - 1, z1 - 1) };
        let kinds = [["store", "servants", "armoury"], ["lobby", "study", "library"]][s];
        let way = |z: i32| (if q < 0 { rail + 1 } else { rail - 1 }, z);
        // doors: to the ring below, to the gallery, and at the third landing out to the stair that goes round
        let face = if q < 0 { x1 } else { x0 };
        for x in [face, face - q, face - 2 * q, face - 3 * q] {
            for y in 1..=4 {
                for z in 60..=62 {
                    if near(x, z) > 11.4 {
                        k.put(x, y, z, AIR);
                    }
                }
            }
            for z in 60..=62 {
                k.put(x, 0, z, TREAD_PLATE);
            }
        }
        k.fill((face, 1, 60), (face, 4, 60), iron);
        k.fill((face, 1, 62), (face, 4, 62), iron);
        k.put(face, 3, 61, iron);
        k.put(face, 4, 61, iron);
        k.door(face, 1, 61, if q < 0 { E } else { W }, DOOR_STEEL);
        k.door(if q < 0 { x1 - 2 } else { x0 + 2 }, 13, z0, N, DOOR_STEEL);
        k.fill((face, 37, 61), (face, 40, 63), iron);
        k.door(face, 37, 62, if q < 0 { E } else { W }, DOOR_STEEL);
        for x in 1..=9 {
            let x = face - q * x;
            for z in 61..=63 {
                if near(x, z) > r0 + 0.35 && (k.free(x, 36, z) || k.c.get(x, 36, z) == iron) {
                    k.put(x, 36, z, TREAD_PLATE);
                }
                if near(x, z) > r0 + 0.35 {
                    k.fill((x, 37, z), (x, 39, z), AIR);
                }
            }
            for z in [60, 64] {
                if near(x, z) > 13.4 {
                    k.put(x, 36, z, iron);
                    k.put(x, 37, z, st(trim, shape::FENCE));
                }
            }
        }
        // a way out at the side
        let side = if q < 0 { x0 } else { x1 };
        k.door(side, 1, z1 - 2, if q < 0 { W } else { E }, DOOR_STEEL);
        k.fill((side + if q < 0 { 1 } else { -1 }, 1, z1 - 2), (side + if q < 0 { 1 } else { -1 }, 3, z1 - 2), AIR);
        for (i, kind) in kinds.into_iter().enumerate() {
            let y = i as i32 * 12;
            let at = if i == 0 { vec![(face + q, 61), way(z1 - 1)] } else { vec![way(z0 + 1), (if q < 0 { x1 - 2 } else { x0 + 2 }, z0 + 1)] };
            if i > 0 || s == 0 {
                k.room_from(kind, room, y + 1, y + 11, &at);
            } else {
                k.place(kind, room, 1);
                k.bench(ST_DESK, x0 + 3, 1, z0 + 2, S);
                k.prop(p::BENCH, x0 as f32 + 5.0, 1.0, z1 as f32 - 0.4, 0.0);
            }
        }
        // under the roof, somewhere to look from
        let ty = 49;
        k.prop(p::TELESCOPE, (if q < 0 { x1 - 3 } else { x0 + 3 }) as f32 + 0.5, ty as f32, z0 as f32 + 2.4, 0.0);
        k.prop(p::BENCH, (if q < 0 { x1 - 3 } else { x0 + 3 }) as f32 + 0.5, ty as f32, z1 as f32 - 0.4, 0.0);
        k.place("observatory", room, ty);
        k.fill((x0 - 1, top + 1, z0 - 1), (x1 + 1, top + 1, z1 + 1), iron);
        k.hollow((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 49, top + 5);
        k.walls((x0, z0, x1, z1), top + 1, top + 5, AIR);
        for z in z0..=z1 {
            for x in x0..=x1 {
                let (a, b) = (x == x0 || x == x1, z == z0 || z == z1);
                if a || b {
                    let i = if a { z - z0 } else { x - x0 };
                    let post = a && b || i % 5 == 0;
                    k.fill((x, 49, z), (x, top + 5, z), if post { iron } else { AIR });
                    k.put(x, 49, z, if post { iron } else { st(trim, shape::FENCE) });
                    k.put(x, top + 5, z, trim);
                }
            }
        }
        k.cone((x0 + x1) as f32 / 2.0, top + 6, (z0 + z1) as f32 / 2.0, 7.4, 15, 0.0, roof, Some(st(trim, shape::THIN)));
        for y in [10, 22, 34, 46] {
            let x = (room.0 + room.2) / 2;
            k.soft(x, y, (z0 + z1) / 2, st(LANTERN, 1));
            k.soft(x, y + 1, (z0 + z1) / 2, CHAIN);
        }
    }

    // ---- and down: what does not burn is brought here
    let low = -12;
    let (a0, a1, b0, b1) = (cx - 11, cx + 11, 18i32, 53i32);
    for z in b0 - 1..=b1 + 1 {
        for x in a0 - 1..=a1 + 1 {
            let edge = x < a0 || x > a1 || z < b0 || z > b1;
            for y in low..=-3 {
                let bay = ((x - cx).rem_euclid(8) - 4).abs().max(((z - b0).rem_euclid(8) - 4).abs());
                let vault = y >= -3 - (bay == 4) as i32 * 2 - (bay == 3) as i32;
                k.put(x, y, z, if edge { if (x + y + z).rem_euclid(5) == 0 { MOSSY_BRICK } else { BLACK_BRICK } } else if vault { if (x - cx).abs() < 2 && (z * 3 + x).rem_euclid(5) < 2 { MAGMA } else { BLACK_BRICK } } else if y == low { if (x - cx).abs() < 2 { TILE_SLATE } else if (x * 5 + z * 3).rem_euclid(7) < 2 { ASH } else { RUSTIC_DARK } } else { AIR });
            }
            if !edge && (x - cx).rem_euclid(8) == 0 && (z - b0).rem_euclid(8) == 0 && (x - cx) != 0 {
                k.fill((x, low + 1, z), (x, -3, z), iron);
            }
        }
    }
    for z in (b0 + 4..b1).step_by(4) {
        for q in [-1.0f32, 1.0] {
            k.prop(p::COFFIN, fx + 0.5 + q * 10.0, low as f32 + 1.0, z as f32 + 0.5, if q < 0.0 { 1.0 } else { 3.0 });
            if z % 8 == 2 {
                k.put((fx + q * 5.0) as i32, low + 1, z, st(ASH, shape::SLAB));
                k.put((fx + q * 6.0) as i32, low + 1, z, ASH);
            }
        }
    }
    k.bench(ST_ALTAR, cx, low + 1, b1 - 1, N);
    for q in [-1.0f32, 1.0] {
        k.prop(p::CANDLES, fx + 0.5 + q * 1.6, low as f32 + 1.0, b1 as f32 - 0.6, 0.0);
        k.prop(p::PEW, fx + 0.5 + q * 2.0, low as f32 + 1.0, b1 as f32 - 4.0, 2.0);
    }
    for z in (b0 + 2..b1).step_by(12) {
        for q in [-4, 4] {
            k.put(cx + q, -5, z, st(LANTERN, 1));
            k.put(cx + q, -4, z, CHAIN);
        }
    }
    k.place("crypt", (a0, b0, a1, b1), low + 1);
    // (the last bay on the left has the stair to it)
    k.fill((cx - 24, 0, 47), (cx - 14, 0, 53), PAVER_DARK);
    for i in 0..12 {
        k.fill((cx - 12 - i, low + 1 + i, 49), (cx - 12 - i, low + 6 + i, 52), if i < 1 { AIR } else { BLACK_BRICK });
        k.fill((cx - 12 - i, low + 1 + i, 50), (cx - 12 - i, low + 5 + i, 51), AIR);
    }
    k.flight((cx - 12, low + 1, 51), W, 12, 2, STONE_BRICK, BLACK_BRICK);
    for i in 0..12 {
        for z in [50, 51] {
            for y in low + 2 + i..=low + 5 + i {
                k.put(cx - 12 - i, y, z, AIR);
            }
        }
    }
    k.brink((cx - 24, 48, cx - 14, 53), 0, st(trim, shape::FENCE));
    k.prop(p::BENCH, fx - 19.0, 1.0, 47.6, 2.0);
    k.place("lobby", (cx - 24, 47, cx - 14, 48), 1);

    // ---- the square in front
    for q in [-1, 1] {
        for x in [9, 17, 25] {
            k.fill((cx + q * x, 1, 1), (cx + q * x, 5, 1), st(iron, shape::WALL));
            k.put(cx + q * x, 6, 1, st(LANTERN, 0));
        }
        k.prop(p::BENCH, (cx + q * 13) as f32 + 0.5, 1.0, 1.8, 2.0);
        k.prop(p::BENCH, (cx + q * 21) as f32 + 0.5, 1.0, 1.8, 2.0);
    }
    k.entry(cx, 0);
    k.storeys = 6;
    k.far([cx - 13, 0, zf], [cx + 14, 46, ze], 0.16, brick, roof, true);
    k.far([cx - 25, 0, zf], [cx + 26, 22, ze], 0.05, brick, roof, true);
    k.far([cx - 11, 0, fz as i32 - 11], [cx + 12, 62, fz as i32 + 12], 0.35, iron, MAGMA, false);
    for q in [-1, 1] {
        k.far([(cx + q * 25).min(cx + q * 14), 0, ze - 1], [(cx + q * 25).max(cx + q * 14) + 1, 56, ze + 10], 0.0, brick, roof, true);
        k.far([(cx + q * 10).min(cx + q * 5), 0, 4], [(cx + q * 10).max(cx + q * 5) + 1, 78, 9], 0.0, iron, iron, false);
        k.far([(cx + q * 25).min(cx + q * 10), 0, 4], [(cx + q * 25).max(cx + q * 10) + 1, 56, 9], 0.2, iron, iron, false);
    }
}

/// A leg of it: hip, knee, and where the foot is set down.
fn leg(k: &mut Work, hip: glam::Vec3, knee: glam::Vec3, foot: glam::Vec3, iron: Id, trim: Id) {
    let bolt = |p: glam::Vec3| if (p.y * 0.9 + p.x * 0.4 + p.z * 0.3).rem_euclid(6.0) < 1.0 { trim } else if (p.x as i32 * 3 + p.y as i32 * 7 + p.z as i32 * 5).rem_euclid(13) < 2 { RUST_PLATE } else { iron };
    let ankle = foot + v(0.0, 4.6, 0.0);
    k.limb_of(hip, knee, 2.9, 2.3, bolt);
    k.limb_of(knee, ankle, 2.3, 1.5, bolt);
    // the pads. Each has its own bell
    k.disc(foot.x, foot.z, 5.4, 0, STEEL_DARK);
    k.disc(foot.x, foot.z, 5.4, 1, iron);
    k.disc(foot.x, foot.z, 4.4, 2, trim);
    k.disc(foot.x, foot.z, 3.4, 3, iron);
    k.disc(foot.x, foot.z, 2.4, 4, iron);
    for (at, r) in [(knee, 3.3f32), (hip, 3.5)] {
        k.carve(at - r - 1.0, at + r + 1.0, |p| { let e = p - at; e.y.hypot(e.x) <= r && e.z.abs() <= 2.6 }, |p| { let e = p - at; if e.y.hypot(e.x) < 1.2 { STEEL_DARK } else if e.z.abs() > 1.6 { trim } else { iron } });
    }
    // and what pulls on it
    let out = (knee - hip).with_y(0.0).normalize_or_zero();
    let (a, b) = (hip.lerp(knee, 0.62) - v(0.0, 2.6, 0.0), knee.lerp(ankle, 0.42) - out * 2.2);
    k.limb(a, b, 0.75, 0.75, BRASS);
    k.limb(a, a.lerp(b, 0.45), 1.15, 1.15, STEEL_DARK);
}

/// One of the houses on its back: what it stands on, how high, how many floors, what of, which side the street is
/// on, and what its rooms are for.
#[allow(clippy::too_many_arguments)]
fn shack(k: &mut Work, (x0, z0, x1, z1): (i32, i32, i32, i32), y: i32, wall: Id, roof: Id, street: usize, kinds: &[&'static str]) {
    let n = kinds.len() as i32;
    let top = y + n * 5;
    let post = k.pick(&[MINE_TIMBER, RUST_HEAVY, STEEL_DARK]);
    for z in z0..=z1 {
        for x in x0..=x1 {
            let (a, b) = (x == x0 || x == x1, z == z0 || z == z1);
            for q in y + 1..=top {
                let h = (q - y - 1) % 5;
                let i = if a { z - z0 } else { x - x0 };
                k.put(x, q, z, if h == 4 { if a || b { post } else { SPRUCE } } else if a && b { post } else if a || b { if (h == 1 || h == 2) && i % 3 == 2 { GLASS_AMBER } else { wall } } else { AIR });
            }
        }
    }
    k.roof((x0, z0, x1, z1), top + 1, if n > 1 { Roof::Low } else { Roof::Vault }, roof, 1);
    let mz = (z0 + z1) / 2;
    let (dx, inside) = if street == E { (x1, x1 - 1) } else { (x0, x0 + 1) };
    let m = [DOOR_PLANK, DOOR_GREEN, DOOR_RED, DOOR_BLUE][k.r.below(4)];
    k.door(dx, y + 1, mz, street, m);
    k.put(dx + DIR[street].0, y + 4, mz, st(LANTERN, 1));
    k.put(dx + DIR[street].0, y + 5, mz, st(post, shape::SLAB_TOP));
    // a ladder in the corner by the back wall
    let back = if street == E { x0 + 1 } else { x1 - 1 };
    for f in 0..n - 1 {
        k.ladder(back, z0 + 1, y + 1 + f * 5, y + 5 + f * 5, if street == E { W } else { E });
    }
    for (f, kind) in kinds.iter().enumerate() {
        let f = f as i32;
        if f == 0 {
            k.room_from(kind, (x0 + 1, z0 + 1, x1 - 1, z1 - 1), y + 1, y + 5, &[(inside, mz)]);
        } else {
            k.room_from(kind, (x0 + 1, z0 + 1, x1 - 1, z1 - 1), y + 1 + f * 5, y + 5 + f * 5, &[(back, z0 + 1)]);
        }
    }
    // a stove, and its pipe
    let (sx, sz) = (if street == E { x0 + 1 } else { x1 - 1 }, z1 - 1);
    let up = (top..top + 8).rev().find(|q| k.c.is_solid(sx, *q, sz)).unwrap_or(top + 1);
    k.fill((sx, up + 1, sz), (sx, up + 2, sz), st(RUST_HEAVY, shape::WALL));
    k.smoke(sx, up + 3, sz);
}

fn walker(k: &mut Work) {
    // it came over the hills when the last seam gave out, with eight hundred people on its back, and the town is where
    // it stopped. Nobody has stood at the levers since. The book by them says that it takes one step a year, always in
    // the winter, always at night, and always the same way. What balances the wheel is everybody who has died on it
    k.sheet(104, 9);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let fx = cx as f32;
    let rich = k.o.tier >= 4;
    let (iron, trim) = if rich { (RIVETED, BRASS) } else { (k.pick(&[RIVETED, RUST_PLATE]), COPPER) };
    let (eng, low, deck) = (24, 32, 40);
    let mid = 53.0f32;
    // ---- what is left of the ground
    for z in 0..d {
        for x in 0..w {
            let q = ((x - cx) as f32 / 34.0).powi(4) + ((z as f32 - 48.0) / 48.0).powi(4);
            if q <= 1.0 {
                let (a, b) = (x as f32, z as f32);
                let m = (a * 0.31 + b * 0.12).sin() + (b * 0.27 - a * 0.09).sin() + (a * 0.9 + b * 1.3).sin() * 0.35;
                k.put(x, 0, z, if m > 0.95 { MUD } else if m > -0.5 { if (x * 7 + z * 11) % 13 == 0 { GRAVEL } else { COARSE_DIRT } } else { CINDER });
            }
        }
    }
    // it has stood in other places: here, and here, and there was a house under this one
    for (i, (x, z)) in [(17, 78), (59, 60), (18, 41)].into_iter().enumerate() {
        k.ring(x as f32, z as f32, 4.4, 6.0, 1, st(MUD, shape::SLAB));
        k.disc(x as f32, z as f32, 4.8, 0, AIR);
        k.disc(x as f32, z as f32, 4.8, -1, if i == 0 { CRACKED_BRICK } else { MUD });
        if i == 0 {
            for (a, b, s) in [(-1, 0, RED_BRICK), (2, 1, st(RED_BRICK, shape::SLAB)), (0, -2, st(OAK, shape::SLAB)), (-2, 2, st(WHITE_BRICK, shape::SLAB)), (1, -1, st(BATTEN_DARK, shape::CARPET))] {
                k.put(x + a, 0, z + b, s);
            }
        }
    }
    // ---- legs, six
    for (z, kz, hz) in [(25.0f32, 32.0f32, 40.0f32), (53.0, 53.0, 53.0), (81.0, 74.0, 66.0)] {
        for q in [-1.0f32, 1.0] {
            leg(k, v(fx + 0.5 + q * 17.0, 29.5, hz), v(fx + 0.5 + q * 29.0, 45.0, kz), v(fx + q * 31.0, 0.0, z), iron, trim);
        }
    }
    // ---- the body
    let wide = |y: i32| outline(&[(21.0, 10.0), (23.0, 14.0), (27.0, 16.4), (32.0, 17.8), (40.0, 18.4)], y as f32);
    let plan = |x: i32, z: i32, hw: f32| ((x - cx) as f32 / hw).abs().powi(4) + ((z as f32 - mid) / (21.4 - (18.4 - hw) * 0.7)).abs().powi(4) <= 1.0;
    k.hull((0, 21, 24), (w - 1, deck, 82), |x, y, z| (21..=deck).contains(&y) && plan(x, z, wide(y)), |x, y, z| {
        let side = (x - cx).abs() > 10;
        let i = if side { z } else { x };
        if y == eng || y == low || y == deck { trim } else if (y == 28 || y == 29 || y == 35 || y == 36) && i.rem_euclid(5) < 2 { if (i.div_euclid(5) + y / 5).rem_euclid(3) == 0 { LAMP_WARM } else { GLASS_AMBER } } else if i.rem_euclid(5) == 3 { STEEL_DARK } else if (x * 5 + y * 3 + z * 7).rem_euclid(11) < 2 { RUST_PLATE } else { iron }
    });
    for y in [eng, low] {
        for z in 28..=78 {
            for x in 0..w {
                if k.c.get(x, y, z) == AIR {
                    k.put(x, y, z, if y == eng { if (x + z) % 5 == 0 { GRATE } else { TREAD_PLATE } } else if (x + z) % 7 == 0 { DARK_OAK } else { SPRUCE });
                }
            }
        }
    }
    for z in 28..=78 {
        for x in 0..w {
            if !plan(x, z, 18.4) {
                continue;
            }
            let edge = DIR.iter().any(|(a, b)| !plan(x + a, z + b, 18.4));
            k.put(x, deck, z, if edge { trim } else if (x - cx).abs() <= 5 { if (x * 3 + z) % 7 == 0 { RUST_PLATE } else { TREAD_PLATE } } else { SPRUCE });
            if edge {
                k.put(x, deck + 1, z, iron);
                k.put(x, deck + 2, z, st(trim, shape::SLAB));
                if (x + z) % 9 == 0 {
                    k.put(x, deck + 2, z, st(iron, shape::POST));
                    k.put(x, deck + 3, z, st(LANTERN, 0));
                }
            }
        }
    }
    // the ring it turns on, and lamps under its belly
    for a in 0..72 {
        let t = a as f32 / 72.0 * std::f32::consts::TAU;
        for r in [10.4f32, 11.4, 12.4] {
            if r < 12.0 || a % 3 > 0 {
                let (x, z) = ((fx + t.sin() * r).round() as i32, (mid + t.cos() * r).round() as i32);
                k.fill((x, 19, z), (x, 20, z), if r > 12.0 { STEEL_DARK } else { trim });
            }
        }
    }
    k.mover(v(fx + 9.5, 18.5, mid + 9.5), Motion::Spin { axis: 1, rate: 0.03 }, vec![([0, 0, 0], trim), ([1, 0, 0], STEEL_DARK), ([-1, 0, 0], STEEL_DARK), ([0, 0, 1], STEEL_DARK), ([0, 0, -1], STEEL_DARK), ([2, 0, 0], st(STEEL_DARK, shape::BEAM_X)), ([-2, 0, 0], st(STEEL_DARK, shape::BEAM_X)), ([0, 0, 2], st(STEEL_DARK, shape::BEAM_Z)), ([0, 0, -2], st(STEEL_DARK, shape::BEAM_Z))]);
    for (a, b) in [(-7, -8), (7, -8), (-7, 8), (7, 8), (-12, 0), (12, 0)] {
        let (x, z) = (cx + a, mid as i32 + b);
        let y = (15..30).find(|y| k.c.is_solid(x, *y, z)).unwrap_or(22);
        k.hang(x, y - 1, z, 3, st(LANTERN, 1));
    }

    // ---- the wheel: three storeys of teeth, going round very slowly, a hand's breadth into the square
    let (hy, hz) = (11.5f32, 15.5f32);
    k.bucket_wheel(v(fx + 0.5, hy, hz), 11, 5, 0, 0.022, STEEL_DARK, RUST_PLATE);
    for z in 2..=29 {
        for x in cx - 4..=cx + 4 {
            let deep = (((z as f32 - hz) / 13.0).powi(2) * -1.0 + 1.0).max(0.0).sqrt() * 13.0 - (hy - 0.5);
            let e = (x - cx).abs();
            for y in -4..=0 {
                k.put(x, y, z, if e < 4 && (y as f32) > -deep { AIR } else if e == 4 && y == 0 { MINE_TIMBER } else if (x + y * 3 + z) % 4 == 0 { COBBLE } else { DIRT });
            }
            if e == 4 || z == 2 || z == 29 {
                k.put(x, 1, z, st(iron, shape::FENCE));
                k.put(x, 0, z, MINE_TIMBER);
            }
        }
    }
    for q in [-1, 1] {
        let x = cx + q * 5;
        for (a, r) in [(v(x as f32 + 0.5, 30.0, 34.0), 1.0f32), (v(x as f32 + 0.5, 24.0, 35.0), 1.0)] {
            k.limb(a, v(x as f32 + 0.5, hy, hz), r, 0.9, iron);
        }
        for i in 0..5 {
            let t = i as f32 / 5.0;
            let at = |y: f32, t: f32| v(x as f32 + 0.5, y, 34.5).lerp(v(x as f32 + 0.5, hy, hz), t);
            k.limb(at(30.0, t), at(24.0, t + 0.14), 0.45, 0.45, trim);
        }
        k.carve(v(x as f32 - 1.0, hy - 4.0, hz - 4.0), v(x as f32 + 2.0, hy + 4.0, hz + 4.0), |p| (p.y - hy).hypot(p.z - hz) <= 2.8 && p.x > x as f32 && p.x < x as f32 + 1.0, |p| if (p.y - hy).hypot(p.z - hz) < 1.1 { STEEL_DARK } else { trim });
        k.put(x + q, hy as i32, hz as i32, LAMP_WARM);
    }
    // where it tips what it has bitten off
    for z in 27..=34 {
        for x in cx - 3..=cx + 3 {
            let e = (x - cx).abs();
            let y = 22 + (z - 27) / 3;
            k.put(x, y, z, RUST_HEAVY);
            k.put(x, y + 1, z, if e == 3 { RUST_PLATE } else if (x + z) % 3 == 0 { COBBLE } else { st(DIRT, shape::SLAB) });
            if e == 3 {
                k.put(x, y + 2, z, st(RUST_PLATE, shape::SLAB));
            }
        }
    }

    // ---- the way up: a stair in a cage, down out of the middle of it
    let (sx, sz) = (cx - 2, 38);
    for y in 0..deck {
        for (x, z) in [(sx - 2, sz - 1), (sx + 1, sz - 1), (sx - 2, sz + 10), (sx + 1, sz + 10)] {
            k.put(x, y, z, if y % 8 == 0 { trim } else { iron });
        }
        for z in sz..=sz + 9 {
            for x in [sx - 2, sx + 1] {
                if y > 0 && y < 21 {
                    k.put(x, y, z, if y % 8 == 0 { iron } else { st(GRATE, shape::PANE) });
                } else if y > eng && y != low {
                    k.put(x, y, z, if y % 8 < 4 && y % 8 > 0 { st(GRATE, shape::PANE) } else { iron });
                }
            }
        }
    }
    k.switchback((sx, sz), S, 8, 0, deck, TREAD_PLATE, iron);
    for (y, z) in [(eng, sz + 9), (low, sz)] {
        for x in [sx - 1, sx] {
            k.put(x, y + 1, z, AIR);
        }
    }
    k.fill((sx - 1, 0, sz - 5), (sx, 0, sz), TREAD_PLATE);
    k.fill((sx - 2, 0, sz - 1), (sx + 1, 0, sz - 1), TREAD_PLATE);
    k.fill((sx - 1, 1, sz - 1), (sx, 4, sz - 1), AIR);
    for y in [eng, low] {
        k.fill((sx - 2, y, sz - 1), (sx + 1, y, sz - 1), TREAD_PLATE);
        k.fill((sx - 2, y, sz + 10), (sx + 1, y, sz + 10), TREAD_PLATE);
    }

    // ---- first the engines. They are all running, and all of them are warm
    for q in [-1, 1] {
        let bx = cx + q * 10;
        for z in 45..=64 {
            for a in -3..=3i32 {
                for b in -3..=3i32 {
                    let e = (a as f32).hypot(b as f32);
                    if e <= 3.3 {
                        k.put(bx + a, 28 + b, z, if e < 2.2 && z > 45 && z < 64 { AIR } else if z == 45 { if e < 1.6 { MAGMA } else if e < 2.6 { STEEL_DARK } else { trim } } else if z % 5 == 0 { trim } else { iron });
                    }
                }
            }
        }
        for z in [48, 54, 60] {
            k.fill((bx - 1, eng + 1, z), (bx + 1, eng + 1, z), RUSTIC_DARK);
            k.fill((bx, 31, z), (bx, 31, z), trim);
        }
        k.bench(ST_GENERATOR, cx + q * 13, eng + 1, 41, if q < 0 { E } else { W });
        k.bench(ST_GENERATOR, cx + q * 5, eng + 1, 66, N);
        k.prop(p::BARROW, bx as f32 + 0.5 - q as f32 * 2.0, eng as f32 + 1.0, 42.5, 0.5);
        k.prop(p::STOOL, bx as f32 + 1.5, eng as f32 + 1.0, 43.4, 2.0);
        k.gear(v(cx as f32 + 0.5 + q as f32 * 4.0, 28.5, 58.5), 2, 0, if q < 0 { 0.09 } else { 0.05 }, trim, STEEL_DARK);
        k.fill((cx + q * 5, eng + 1, 57), (cx + q * 5, eng + 5, 57), iron);
        k.fill((cx + q * 5, eng + 1, 60), (cx + q * 5, eng + 5, 60), iron);
        k.fill((cx + q * 5, eng + 5, 58), (cx + q * 5, eng + 5, 59), iron);
    }
    k.mover(v(fx + 0.5, 28.5, 55.5), Motion::Spin { axis: 0, rate: 0.13 }, wheel(2, STEEL_DARK, trim));
    k.fill((cx - 2, eng + 4, 55), (cx - 2, eng + 4, 55), trim);
    k.fill((cx + 2, eng + 4, 55), (cx + 2, eng + 4, 55), trim);
    for x in [cx - 2, cx + 2] {
        k.fill((x, eng + 1, 55), (x, eng + 3, 55), iron);
    }
    k.fill((cx - 1, eng + 1, 53), (cx + 1, eng + 1, 53), st(trim, shape::FENCE));
    k.fill((cx - 1, eng + 1, 57), (cx + 1, eng + 1, 57), st(trim, shape::FENCE));
    k.bench(ST_WORKBENCH, cx + 7, eng + 1, 36, S);
    k.bench(ST_WORKBENCH, cx - 9, eng + 1, 36, S);
    k.prop(p::TOOLBOX, fx + 9.6, eng as f32 + 1.0, 36.6, 0.0);
    k.place("boiler", (cx - 6, 50, cx + 6, 68), eng + 1);
    for (a, z) in [(-6, 40), (6, 40), (-4, 63), (4, 63), (0, 52), (-6, 50), (6, 50)] {
        k.soft(cx + a, 31, z, st(LANTERN, 1));
    }

    // ---- over them they sleep, by shifts, and it is always warm
    let board = k.pick(&[SPRUCE, BATTEN_DARK, GREY_WOOD]);
    let lots = [36, 44, 52, 60, 68];
    for q in [-1, 1] {
        for z in 34..=72 {
            for y in low + 1..deck {
                if k.c.get(cx + q * 7, y, z) == AIR {
                    k.put(cx + q * 7, y, z, if z % 4 == 0 { MINE_TIMBER } else { board });
                }
            }
        }
        for z in lots {
            for x in 8..=18 {
                for y in low + 1..deck {
                    if k.c.get(cx + q * x, y, z) == AIR {
                        k.put(cx + q * x, y, z, board);
                    }
                }
            }
        }
        for (i, z) in lots[..4].iter().enumerate() {
            k.door(cx + q * 7, low + 1, z + 4, if q < 0 { E } else { W }, DOOR_PLANK);
            let kind = [["dorm", "surgery", "dorm", "classroom"], ["kitchen", "store", "dorm", "changing"]][(q > 0) as usize][i];
            let far = (8..18).rev().find(|x| (z + 1..z + 8).all(|z| k.c.get(cx + q * x, low + 1, z) == AIR && k.c.get(cx + q * x, low, z) != AIR)).unwrap_or(13);
            k.room_from(kind, ((cx + q * 8).min(cx + q * far), z + 1, (cx + q * 8).max(cx + q * far), z + 7), low + 1, deck, &[(cx + q * 8, z + 4)]);
        }
    }
    for i in 0..3 {
        k.supper(p::LONG_TABLE, fx + 0.5, low as f32 + 1.0, 53.0 + i as f32 * 4.2, true, p::STOOL, &[p::MEAL, p::TANKARD, p::BREAD]);
    }
    k.bench(ST_STOVE, cx - 2, low + 1, 67, N);
    k.bench(ST_STOVE, cx + 2, low + 1, 67, N);
    k.place("messhall", (cx - 6, 50, cx + 6, 66), low + 1);
    for z in [36, 50, 56, 62, 68] {
        k.soft(cx + 3, deck - 1, z, st(LANTERN, 1));
        k.soft(cx - 4, deck - 1, z, st(LANTERN, 1));
    }

    // ---- and on its back, a street
    let tin = [CORRUGATED_RUST, SIDING_PEELING, GREY_WOOD, SIDING_GREEN, SIDING_RED, RUST_PLATE, BATTEN_DARK, SIDING_TEAL];
    let plans: [[&[&str]; 4]; 2] = [[&["tavern", "guestroom"], &["living", "bedroom", "nursery"], &["general", "flat"], &["chapel"]], [&["flat", "flat", "garret"], &["smithy", "bedroom"], &["living", "bedroom"], &["flat", "garret"]]];
    for (s, q) in [-1, 1].into_iter().enumerate() {
        for (i, z) in [38, 46, 54, 62].into_iter().enumerate() {
            let out = if i == 0 || i == 3 { 14 } else { 16 };
            let (a, b) = ((cx + q * 7).min(cx + q * out), (cx + q * 7).max(cx + q * out));
            let (m, roof) = (tin[k.r.below(tin.len())], [CORRUGATED, CORRUGATED_RUST, ROOF_RUST][k.r.below(3)]);
            shack(k, (a, z, b, z + 6), deck, m, roof, if q < 0 { E } else { W }, plans[s][i]);
        }
    }
    for z in [45, 61] {
        for (y, sag) in [(deck + 7, 1.0), (deck + 9, 1.6)] {
            k.garland(v(fx - 5.5, y as f32, z as f32 + 0.5), v(fx + 6.5, y as f32, z as f32 + 0.5), sag, CHAIN, 3, st([CARPET_RED, SAILCLOTH, AWNING_OCHRE][(z + y) as usize % 3], shape::PANEL));
        }
    }
    k.brink((cx - 5, 37, cx + 2, 50), deck, st(trim, shape::FENCE));
    for z in sz + 8..=sz + 11 {
        for x in sx - 1..=sx {
            k.put(x, deck + 1, z, AIR);
        }
    }
    k.prop(p::BENCH, fx + 4.6, deck as f32 + 1.0, 42.0, 3.0);
    k.prop(p::BENCH, fx + 4.6, deck as f32 + 1.0, 66.5, 3.0);
    k.prop(p::WELL, fx + 0.5, deck as f32 + 1.0, 52.0, 0.0);
    k.place("plaza", (cx - 5, 50, cx + 5, 55), deck + 1);
    // ---- the mast, with a stair in it, for whoever keeps the watch
    let mz = 59;
    let nest = 80;
    k.winding((cx, mz), 0, deck, nest, TREAD_PLATE, STEEL_DARK);
    for y in deck + 1..=nest + 9 {
        for (a, b) in [(-2, -2), (2, -2), (-2, 2), (2, 2)] {
            k.put(cx + a, y, mz + b, if y % 6 == 0 { trim } else { iron });
        }
        if y % 6 == 0 && y <= nest {
            for t in -1..=1 {
                for (a, b) in [(t, -2), (t, 2), (-2, t), (2, t)] {
                    k.put(cx + a, y, mz + b, st(iron, shape::SLAB_TOP));
                }
            }
        }
    }
    for z in mz - 6..=mz + 6 {
        for x in cx - 6..=cx + 6 {
            let e = (x - cx).abs().max((z - mz).abs());
            let c = (x - cx).abs() + (z - mz).abs();
            if c > 9 {
                continue;
            }
            if e > 1 {
                k.put(x, nest, z, if c == 9 || e == 6 { trim } else { TREAD_PLATE });
            }
            if c == 9 || e == 6 {
                k.put(x, nest + 1, z, st(trim, shape::FENCE));
            }
            k.put(x, nest + 8, z, iron);
        }
    }
    k.put(cx - 1, nest, mz - 1, TREAD_PLATE);
    k.fill((cx - 1, nest + 1, mz - 2), (cx - 1, nest + 3, mz - 2), AIR);
    k.fill((cx - 2, nest + 1, mz - 1), (cx - 2, nest + 3, mz - 1), AIR);
    k.cone(fx, nest + 9, mz as f32, 6.4, 5, 0.0, if rich { ROOF_COPPER } else { CORRUGATED_RUST }, Some(st(trim, shape::THIN)));
    k.put(cx, nest + 15, mz, LAMP_WARM);
    k.prop(p::TELESCOPE, fx + 0.5, nest as f32 + 1.0, mz as f32 - 3.6, 0.0);
    k.prop(p::BENCH, fx + 0.5, nest as f32 + 1.0, mz as f32 + 5.0, 0.0);
    k.prop(p::BELL, fx + 4.0, nest as f32 + 5.0, mz as f32 + 0.5, 1.0);
    k.hang(cx - 3, nest + 7, mz + 3, 1, st(LANTERN, 1));
    k.hang(cx + 3, nest + 7, mz - 3, 1, st(LANTERN, 1));
    k.place("observatory", (cx - 4, mz - 4, cx + 4, mz + 4), nest + 1);
    // two timbers to hold it up, and ropes to both ends of everything
    for q in [-1.0f32, 1.0] {
        k.limb(v(fx + 0.5 + q * 17.4, deck as f32, 61.4), v(fx + 0.5 + q * 2.4, nest as f32, 60.0), 0.9, 0.8, iron);
        for (a, b) in [((4.0, nest as f32 + 1.0, mz as f32), (5.0, 13.0, 16.0)), ((4.0, nest as f32 + 1.0, mz as f32), (5.0, 21.0, 25.0)), ((4.0, nest as f32 + 1.0, mz as f32 + 2.0), (7.0, 48.0, d as f32 - 3.0)), ((3.0, nest as f32 - 12.0, mz as f32 + 2.0), (7.0, 48.0, 79.0))] {
            k.strut((cx + (q * a.0) as i32, a.1 as i32, a.2 as i32), (cx + (q * b.0) as i32, b.1 as i32, b.2 as i32), STEEL_DARK);
        }
    }

    // ---- in front, on stilts over the wheel, the cabin with the levers
    let (c0, c1, d0, d1) = (cx - 6, cx + 6, 29, 35);
    let cab = deck + 5;
    k.fill((c0, cab, d0), (c1, cab, d1), trim);
    for (x, z) in [(c0, d0), (c1, d0), (c0, d1), (c1, d1)] {
        k.fill((x, cab + 1, z), (x, cab + 7, z), iron);
    }
    for (x, z) in [(c0 + 1, d1), (c1 - 1, d1), (c0 + 1, d1 - 1), (c1 - 1, d1 - 1)] {
        k.fill((x, deck + 1, z), (x, cab - 1, z), iron);
    }
    for q in [-1, 1] {
        k.strut((cx + q * 6, cab - 1, d0), (cx + q * 6, deck - 2, d1 + 1), iron);
    }
    for z in d0..=d1 {
        for x in c0..=c1 {
            let edge = x == c0 || x == c1 || z == d0 || z == d1;
            for y in cab + 1..=cab + 6 {
                let post = (x == c0 || x == c1) && (z == d0 || z == d1) || (z == d0 || z == d1) && (x - c0) % 4 == 0;
                k.put(x, y, z, if !edge { AIR } else if post { iron } else if y == cab + 1 || y == cab + 6 { if y == cab + 1 { iron } else { trim } } else if z == d1 { board } else { GLASS_AMBER });
            }
        }
    }
    k.roof((c0, d0, c1, d1), cab + 7, Roof::Low, if rich { ROOF_COPPER } else { CORRUGATED_RUST }, 1);
    k.fill((c0, cab + 7, d0), (c1, cab + 7, d1), iron);
    k.flight((cx + 4, deck + 1, d1 + 6), N, 5, 2, TREAD_PLATE, KEEP);
    k.fill((cx + 4, cab, d1 + 1), (cx + 5, cab, d1 + 1), TREAD_PLATE);
    k.fill((cx + 4, cab + 1, d1 + 1), (cx + 5, cab + 3, d1 + 1), AIR);
    k.fill((cx + 3, cab, d1 + 1), (cx + 3, cab, d1 + 1), TREAD_PLATE);
    k.put(cx + 3, cab + 1, d1 + 1, st(trim, shape::FENCE));
    k.door(cx + 4, cab + 1, d1, S, DOOR_STEEL);
    for x in [cx - 3, cx - 1, cx + 1, cx + 3] {
        k.bench(ST_LEVER, x, cab + 1, d0 + 1, S);
    }
    k.prop(p::ARMCHAIR, fx + 0.5, cab as f32 + 1.0, d0 as f32 + 3.4, 2.0);
    k.prop(p::DESK, fx - 3.4, cab as f32 + 1.0, d1 as f32 - 0.6, 0.0);
    k.prop(p::BOOK, fx - 3.2, cab as f32 + 1.85, d1 as f32 - 0.6, 0.3);
    k.prop(p::STOOL, fx - 3.4, cab as f32 + 1.0, d1 as f32 - 1.7, 0.0);
    k.hang(cx - 2, cab + 6, d0 + 3, 0, st(LANTERN, 1));
    k.put(cx, cab + 4, d0 - 1, LAMP_WARM);
    k.place("control", (c0 + 1, d0 + 1, c1 - 1, d1 - 1), cab + 1);

    // ---- behind, at the end of a bridge, what it is weighed against. They are not put in the ground, because it moves on
    let (r0, r1) = (76, d - 2);
    k.fill((cx - 2, deck, 72), (cx + 2, deck, r1), TREAD_PLATE);
    for x in [cx - 3, cx + 3] {
        k.fill((x, deck - 1, 70), (x, deck, r1), iron);
        k.fill((x, deck + 1, 75), (x, deck + 1, r1), st(trim, shape::FENCE));
    }
    k.fill((cx - 2, deck + 1, 72), (cx + 2, deck + 4, 76), AIR);
    for q in [-1, 1] {
        let (a, b) = (cx + q * 4, cx + q * 9);
        for z in r0..=r1 {
            for y in deck - 7..=deck + 9 {
                for x in a.min(b)..=a.max(b) {
                    let shelf = (y - deck + 7) % 4 == 0;
                    let post = (z - r0) % 5 == 0 && (x == a || x == b);
                    k.put(x, y, z, if shelf { iron } else if post { STEEL_DARK } else { AIR });
                }
            }
        }
        // head to the outside, two and two, a lamp for every year, and room at the top for this one
        for y in (deck - 6..deck + 8).step_by(4) {
            for bay in 0..(r1 - r0) / 5 {
                for i in 0..3 {
                    let z = (r0 + bay * 5) as f32 + 1.35 + i as f32 * 1.3;
                    if y == deck + 6 && bay == 2 && i > 0 {
                        continue;
                    }
                    k.prop(p::COFFIN, fx + 0.5 + q as f32 * 5.7, y as f32, z, if q < 0 { 1.0 } else { 3.0 });
                }
                k.fill((b - q, y, r0 + bay * 5 + 1), (b - q, y, r0 + bay * 5 + 4), if (y + bay) % 3 == 0 { RUST_PLATE } else { iron });
                k.put(a, y + 2, r0 + bay * 5 + 3, st(LANTERN, 1));
            }
        }
        k.fill((a, deck + 10, r0), (b, deck + 10, r1), st(iron, shape::SLAB));
    }
    k.fill((cx - 3, deck - 1, r1 - 3), (cx + 3, deck - 1, r1), iron);
    k.fill((cx - 3, deck, r1 - 3), (cx + 3, deck, r1), trim);
    k.fill((cx - 3, deck + 1, r1), (cx + 3, deck + 9, r1), iron);
    k.fill((cx - 1, deck + 3, r1), (cx + 1, deck + 6, r1), STAINED);
    k.bench(ST_ALTAR, cx, deck + 1, r1 - 1, N);
    k.prop(p::CANDLES, fx - 1.0, deck as f32 + 1.0, r1 as f32 - 0.6, 0.0);
    k.prop(p::CANDLES, fx + 2.0, deck as f32 + 1.0, r1 as f32 - 0.6, 0.0);
    k.prop(p::BENCH, fx + 0.5, deck as f32 + 1.0, r1 as f32 - 4.4, 2.0);
    k.place("chapel", (cx - 2, r1 - 6, cx + 2, r1 - 1), deck + 1);
    // ---- the chimneys, three
    for (x, z, h) in [(cx - 9, 70, 66), (cx + 9, 70, 63), (cx - 12, 69, 60)] {
        stack(k, (x as f32, z as f32), 1.7, deck + 1, h, iron, trim);
    }

    // ---- and under it, in its shade, the market that has always followed it
    for (x, z, dir) in [(cx - 12, 47, E), (cx - 12, 53, E), (cx + 9, 45, W), (cx + 9, 52, W), (cx + 9, 59, W)] {
        k.bench(ST_STALL, x, 1, z, dir);
        k.prop(p::CRATE_S, x as f32 + 0.5, 1.0, z as f32 + 2.0, 0.3);
        k.prop(p::BASKET, x as f32 + 0.5, 1.0, z as f32 - 1.0, 0.0);
    }
    k.prop(p::BENCH, fx - 3.0, 1.0, 58.5, 0.0);
    k.prop(p::BENCH, fx + 2.6, 1.0, 62.5, 2.0);
    k.prop(p::CAMPFIRE, fx - 0.5, 1.0, 60.6, 0.0);
    k.place("market", (cx - 14, 42, cx + 10, 64), 1);
    for (x, z) in [(18, 2), (24, 2), (18, 16), (24, 16), (18, 30), (30, 34)] {
        k.fill((x, 1, z), (x, 4, z), st(MINE_TIMBER, shape::POST));
        k.put(x, 5, z, st(LANTERN, 0));
        k.put(x, 0, z, COBBLE);
    }
    k.fill((19, 0, 0), (23, 0, 33), COBBLE);
    k.fill((19, 0, 33), (cx - 1, 0, 36), COBBLE);
    k.fill((19, 1, 0), (23, 4, 33), AIR);
    k.fill((19, 1, 33), (cx - 1, 4, 36), AIR);
    k.entry(21, 0);
    k.storeys = 7;
    k.far([cx - 18, 21, 33], [cx + 19, deck + 2, 75], 0.0, iron, trim, true);
    k.far([cx - 16, deck + 2, 38], [cx + 17, deck + 13, 69], 0.1, CORRUGATED_RUST, CORRUGATED, true);
    k.far([cx - 2, deck, mz - 2], [cx + 3, nest + 12, mz + 3], 0.0, iron, trim, false);
    k.far([cx - 9, deck - 7, r0], [cx + 10, deck + 10, r1], 0.0, iron, iron, false);
    k.far([cx - 5, 2, 4], [cx + 6, 24, 28], 0.0, STEEL_DARK, STEEL_DARK, false);
    for q in [-1, 1] {
        for z in [25, 53, 81] {
            k.far([cx + q * 31 - 2, 0, z - 2], [cx + q * 31 + 3, 47, z + 3], 0.0, iron, iron, false);
        }
    }
}

fn long_arm(k: &mut Work) {
    // the company had ordered a statue of the law, with a lamp in his hand. This much of it was delivered, and stands where it was
    // set down. According to the invoice the rest of him is on its way up
    let big = k.w > 26;
    let (w, d) = (k.w, k.d);
    let (cx, cz, s) = if big { (21, 21, 1.0f32) } else { (14, 14, 0.66) };
    let (fx, fz) = (cx as f32, cz as f32);
    let levels: &[i32] = if big { &[-7, -14] } else { &[-6] };
    let deep = levels[levels.len() - 1];
    k.sheet(if big { 64 } else { 46 }, 3 - deep);
    let (glove, hoop) = match k.o.tier { 0 => (IRON, RUST_PLATE), 1 => (IRON, COPPER), 2 => (STEEL, BRASS), _ => (k.pick(&[STEEL, BRASS]), BRASS) };
    let hoop = if glove == BRASS { COPPER } else { hoop };
    let sleeve = if k.o.tier == 0 { RUST_HEAVY } else { RIVETED };
    // ---- the ground, which it has come up through
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x * 3 + z * 7) % 11 < 4 { COBBLE } else { GRAVEL });
    let foot = 7.0 * s;
    for z in 0..d {
        for x in 0..w {
            let q = (x as f32 - fx).hypot(z as f32 - fz);
            let a = (x as f32 - fx).atan2(z as f32 - fz);
            let top = 5.4 * s * (1.0 - ((q - foot) / (4.6 * s + 0.6)).clamp(0.0, 1.0)) + ((a * 5.0).sin() + (a * 9.0 + 1.0).cos()) * 0.7;
            if q > foot - 1.0 && q < foot + 4.6 * s + 0.6 {
                for y in 0..=top.round() as i32 {
                    k.put(x, y, z, if (x * 7 + y * 5 + z * 3) % 13 == 0 { ORE_IRON } else if (x + y * 2 + z) % 5 == 0 { DEEPSTONE } else { SLATE_ROCK });
                }
            }
        }
    }
    // ---- the lodge in front of it
    let (l0, m0, l1, m1) = if big { (2, 7, 12, 19) } else { (1, 5, 8, 13) };
    k.family(if k.o.tier >= 3 { 5 } else if k.o.tier >= 1 { 3 } else { 4 });
    k.s.roof = if k.o.tier >= 1 { ROOF_SLATE } else { CORRUGATED_RUST };
    let ys = if big { vec![0, 6, 11] } else { vec![0, 5, 9] };
    k.known(|k| {
        k.house(vec![Wing::new(l0, m0, l1, m1, 2, Roof::Hip)], ys, Front::House, "one:police", if big { "split:barracks/7,office/4" } else { "one:barracks" });
    });
    // ---- the arm: a sleeve of plates, hooped, and the cuff of a gauntlet over the end of the sleeve
    let girth = |y: f32| outline(&[(0.0, 7.8), (6.0, 7.0), (12.0, 6.4), (18.0, 5.8), (22.0, 5.4), (27.0, 5.4)], y / s) * s;
    let flare = |y: f32| outline(&[(11.0, 9.4), (12.0, 9.4), (16.0, 7.6), (21.0, 5.9)], y / s) * s;
    let (wrist, lamp) = ((24.0 * s) as i32, (42.0 * s) as i32);
    k.hull((cx - 9, 1, cz - 9), (cx + 9, wrist, cz + 9), |x, y, z| y >= 1 && (x as f32 - fx).hypot(z as f32 - fz) <= girth(y as f32) + 0.2, |x, y, z| {
        let a = (x as f32 - fx).atan2(z as f32 - fz) / std::f32::consts::TAU * 8.0;
        if y % 6 == 0 { hoop } else if (a - a.round()).abs() < 0.10 { STEEL_DARK } else { sleeve }
    });
    let (g0, g1) = ((11.0 * s) as i32, (21.0 * s) as i32);
    for y in g0..=g1 {
        for z in cz - 10..=cz + 10 {
            for x in cx - 10..=cx + 10 {
                let q = (x as f32 - fx).hypot(z as f32 - fz);
                if q <= flare(y as f32) + 0.2 && q > girth(y as f32) - 0.9 {
                    let a = (x as f32 - fx).atan2(z as f32 - fz) / std::f32::consts::TAU * 12.0;
                    k.put(x, y, z, if y <= g0 + 1 { hoop } else if (a - a.round()).abs() < 0.13 { STEEL_DARK } else { glove });
                }
            }
        }
    }
    k.soften((cx - 10, g0, cz - 10), (cx + 10, g1, cz + 10));
    // the fist, seen from the street: a dark palm, four fingers across it one over the other, their knuckles on the left, and a
    // thumb laid over the ends of them
    let p = |x: f32, y: f32, z: f32| v(fx + 0.5 - x * s, y * s, fz + 0.5 + z * s);
    let palm = [Lump::egg(p(-0.4, 30.4, 0.6), v(7.0, 7.8, 6.6) * s, STEEL_DARK), Lump::limb(p(0.0, 21.5, 0.0), p(0.0, 25.0, 0.4), 5.6 * s, 6.0 * s, glove), Lump::egg(p(-0.6, 30.0, 3.0), v(6.8, 6.8, 4.8) * s, glove)];
    k.model(&palm, 0.6 * s);
    for i in 0..4 {
        let y = 25.6 + i as f32 * 3.3;
        let out = [0.0, 0.5, 0.6, 0.1][i];
        let r = [1.45, 1.55, 1.6, 1.5][i] * s;
        k.model(&lumps(&[(p(-6.6, y, 2.4), r), (p(-7.2, y, -2.2), r * 1.06), (p(-4.4, y, -6.2 - out), r), (p(1.2, y, -7.4 - out), r), (p(5.4, y, -6.0), r * 0.94), (p(6.2, y, -3.6), r * 0.8)], glove).collect::<Vec<_>>(), 0.0);
        // (a ring of the other metal at every joint)
        for (a, b, z0, z1) in [(-6.9f32, -5.6f32, -3.3f32, -5.0f32), (-1.2, 0.1, -7.0, -7.3)] {
            k.model(&[Lump::limb(p(a, y, z0 - out), p(b, y, z1 - out), r * 1.18, r * 1.18, hoop)], 0.0);
        }
    }
    k.model(&lumps(&[(p(6.2, 24.6, 3.4), 2.0 * s), (p(7.4, 28.0, -1.6), 2.0 * s), (p(6.6, 31.8, -6.6), 1.85 * s), (p(3.6, 34.4, -9.0), 1.6 * s)], glove).collect::<Vec<_>>(), 0.2);
    k.model(&[Lump::limb(p(7.2, 29.2, -3.4), p(6.9, 30.4, -4.9), 2.25 * s, 2.2 * s, hoop)], 0.0);
    // ---- the lamp he holds: a cup, a rail, a room of glass one can sit in
    let r = if big { 5.6f32 } else { 4.3 };
    let high = if big { 7 } else { 5 };
    for y in (36.0 * s) as i32..=lamp {
        let t = (y as f32 - 36.0 * s) / (lamp as f32 - 36.0 * s);
        k.disc(fx, fz, 3.4 * s + (r + 1.6 - 3.4 * s) * t.powf(1.6), y, if y == lamp || t < 0.3 { hoop } else if y % 2 == 0 { sleeve } else { hoop });
    }
    for y in lamp + 1..=lamp + high {
        k.drum(fx, fz, r, y, y, if y == lamp + 1 || y == lamp + high { hoop } else { GLASS });
    }
    k.about(fx, fz, r, 8, 0.0, |c, x, z, _| for y in lamp + 1..=lamp + high { c.put(x, y, z, hoop) });
    for i in 0..40 {
        let (s0, c0) = (i as f32 / 40.0 * std::f32::consts::TAU).sin_cos();
        k.soft((fx + 0.5 + s0 * (r + 1.5)).floor() as i32, lamp + 1, (fz + 0.5 - c0 * (r + 1.5)).floor() as i32, st(STEEL_DARK, shape::FENCE));
    }
    k.disc(fx, fz, r + 0.8, lamp + high + 1, hoop);
    k.cone(fx, lamp + high + 2, fz, r + 0.8, if big { 5 } else { 4 }, 1.0, if k.o.tier >= 2 { VERDIGRIS } else { RUST_PLATE }, None);
    let ring: Vec<Lump> = lumps(&(0..=10).map(|i| { let a = i as f32 / 10.0 * std::f32::consts::TAU; (v(fx + 0.5 + a.sin() * 2.2 * s.max(0.8), (lamp + high) as f32 + if big { 8.6 } else { 7.0 } - a.cos() * 2.2 * s.max(0.8), fz + 0.5), 0.55) }).collect::<Vec<_>>(), hoop).collect();
    k.model(&ring, 0.0);
    // ---- up through the middle of it, all the way from the cells to the light
    let well = if big { 2.7 } else { 2.1 };
    for y in deep + 1..=lamp {
        k.disc(fx, fz, well + if y > 0 && y < wrist { 0.0 } else { 0.3 }, y, if y == lamp { hoop } else { AIR });
    }
    let floors: Vec<i32> = if big { vec![8, 16, 26] } else { vec![7] };
    for y in &floors {
        for z in cz - 8..=cz + 8 {
            for x in cx - 8..=cx + 8 {
                if (x as f32 - fx).hypot(z as f32 - fz) <= girth(*y as f32) - 0.8 + if *y > wrist { 0.9 } else { 0.0 } && *y <= wrist + 3 { k.put(x, *y, z, TREAD_PLATE) }
            }
        }
    }
    k.disc(fx, fz, girth(1.0) - 0.8, 0, TREAD_PLATE);
    k.disc(fx, fz, well + 0.6, deep, TREAD_PLATE);
    if big {
        // (in the fist itself there is a room, as high as two people)
        k.carve(v(fx - 5.0, 27.0, fz - 5.0), v(fx + 6.0, 32.0, fz + 6.0), |p| (p.x - fx - 0.5).hypot(p.z - fz - 0.5) < 5.0 && p.y > 27.0 && p.y < 32.0, |_| AIR);
    }
    k.snail((fx, fz), (0.8, well), (deep, lamp), 0.5, if big { 7.0 } else { 6.0 }, STEEL_DARK, AIR);
    k.fill((cx, deep + 1, cz), (cx, lamp + 2, cz), st(STEEL_DARK, shape::POST));
    for y in floors.iter().copied().chain([0, lamp]) {
        k.verge((cx - 5, cz - 5, cx + 5, cz + 5), y + 1, STEEL_DARK);
    }
    // the light goes round, and somebody sits by it who does not
    let long = r as i16 - 1;
    let mut b: Vec<([i16; 3], State)> = vec![([0, 0, 0], BRASS), ([0, 1, 0], st(BRASS, shape::POST))];
    for q in [-1i16, 1] {
        for a in 1..=long {
            b.push(([q * a, 0, 0], if a == long { LAMP_WARM } else { st(BRASS, shape::BEAM_X) }));
        }
        b.push(([q * long, 1, 0], st(LAMP_WARM, shape::SLAB)));
        b.push(([q * long, -1, 0], st(LAMP_WARM, shape::SLAB_TOP)));
    }
    k.mover(v(fx + 0.5, (lamp + high) as f32 - 0.5, fz + 0.5), Motion::Spin { axis: 1, rate: 0.09 }, b);
    k.put(cx, lamp + high + 1, cz, LAMP);
    k.about(fx, fz, r - 1.4, 8, 0.0, |c, x, z, _| c.put(x, lamp + high + 1, z, LAMP_WARM));
    k.prop(p::STOOL, fx + 0.5 + r - 1.3, lamp as f32 + 1.0, fz + 0.5, 3.0);
    k.place("guardpost", (cx + 2, cz - 1, cx + 4, cz + 1), lamp + 1);
    // ---- what is kept in the sleeve: things to hit people with, the captain, the cells' laundry
    if big {
        for (f, kind) in floors.iter().zip(["armoury", "store", "lounge"]) {
            for (x, z) in [(cx, cz - 5), (cx - 5, cz), (cx, cz + 5), (cx + 5, cz)] {
                if k.c.is_solid(x, f + 3, z) || !k.free(x, f + 3, z) { k.put(x, f + 3, z, GLASS_AMBER) }
            }
            let e = (girth(*f as f32) - 1.0) as i32;
            for (i, a) in [(0, 0.25f32), (1, 0.5), (2, 0.75), (3, 0.12)] {
                let q = if *f > wrist { 4.3 } else { girth(*f as f32) - 1.6 };
                let t = a * std::f32::consts::TAU;
                let (x, z) = (fx + 0.5 + t.sin() * q, fz + 0.5 - t.cos() * q);
                let item = match kind { "armoury" => p::WEAPON_RACK, "store" => [p::LOCKER, p::FILES, p::CABINET, p::CRATE_S][i], _ => [p::STOOL, p::CLOCK, p::STOOL, p::BARREL][i] };
                k.prop(item, x, *f as f32 + 1.0, z, (a + 0.5) * 4.0);
            }
            k.place(kind, (cx - e, cz - e, cx + e, cz + e), f + 1);
            k.put(cx - 2, f + 5, cz - 2, st(LANTERN, 1));
        }
        for (i, a) in [0.3f32, 0.45, 0.6].into_iter().enumerate() {
            let t = a * std::f32::consts::TAU;
            k.prop([p::ARMOUR, p::WEAPON_RACK, p::LOCKER][i], fx + 0.5 + t.sin() * 5.0, 1.0, fz + 0.5 - t.cos() * 5.0, (a + 0.5) * 4.0);
        }
    }
    k.put(cx - 2, 5, cz - 2, st(LANTERN, 1));
    // from the lodge into the foot of it
    k.sweep((l1 - 3, cz - if big { 4 } else { 3 }, l1, cz - if big { 2 } else { 1 }), 1);
    let tz = cz - if big { 3 } else { 2 };
    for x in l1..=cx - if big { 4 } else { 2 } {
        for t in -1..=1 {
            let rock = t != 0;
            for y in 0..=4 {
                if rock || y == 0 || y == 4 {
                    if k.free(x, y, tz + t) && x > l1 { k.put(x, y, tz + t, SLATE_ROCK) }
                } else {
                    k.put(x, y, tz + t, AIR);
                }
            }
        }
        k.put(x, 0, tz, TREAD_PLATE);
    }
    k.fill((l1 - 1, 1, tz), (l1 - 1, 2, tz), AIR);
    k.door(l1, 1, tz, E, DOOR_STEEL);
    k.put(l1, 3, tz, DARK_BRICK);
    // ---- under it: cells cut in the rock, and the cage they are let down in
    let sx = if big { 6 } else { 4 };
    for y in levels {
        let (a0, a1, b0, b1) = if big { (4, 27, 21, 27) } else { (2, 17, 16, 18) };
        k.fill((a0 - 1, *y, b0 - 5), (a1 + 1, y + 5, b1 + 5), SLATE_ROCK);
        for z in b0 - 5..=b1 + 5 {
            for x in a0 - 1..=a1 + 1 {
                for h in 0..=5 {
                    if (x * 7 + (y + h) * 5 + z * 3).rem_euclid(17) == 0 { k.put(x, y + h, z, [ORE_COAL, ORE_COPPER, ORE_IRON][(x + z).rem_euclid(3) as usize]) }
                }
            }
        }
        k.fill((a0, y + 1, b0), (a1, y + 4, b1), AIR);
        k.floor((a0, b0, a1, b1), *y, |x, z| if (x + z) % 4 == 0 { TREAD_PLATE } else { DEEP_COBBLE });
        k.fill((cx - 2, y + 1, cz + 1), (cx + 2, y + 4, b0), AIR);
        k.disc(fx, fz, well + 0.6, *y, TREAD_PLATE);
        for h in 1..=4 {
            k.disc(fx, fz, well + 0.3, y + h, AIR);
        }
        k.cells((a0 + 6, b1 + 1, a1, b1 + if big { 5 } else { 4 }), (y + 1, y + 5), N, if big { 3 } else { 2 }, SLATE_ROCK);
        if big {
            k.cells((a0 + 1, b0 - 5, cx - 5, b0 - 1), (y + 1, y + 5), S, 2, SLATE_ROCK);
        }
        for x in (a0 + 2..a1).step_by(5) {
            k.put(x, y + 4, b0 + 1, st(LANTERN, 1));
            k.fill((x, y + 1, b1), (x, y + 3, b1), if big && (x - a0) % 10 == 2 { st(MINE_TIMBER, shape::POST) } else { AIR });
            k.put(x, y + 4, b1, st(MINE_TIMBER, shape::BEAM_X));
        }
        k.bench(ST_GUARD, a1 - 1, y + 1, b0 + 1, W);
        k.place("cells", (a0, b0, a1, b1), y + 1);
    }
    // (the snail goes down past all of this: put it back where the floors were laid over it)
    k.snail((fx, fz), (0.8, well), (deep, 0), 0.5, if big { 7.0 } else { 6.0 }, STEEL_DARK, AIR);
    k.fill((cx, deep + 1, cz), (cx, 0, cz), st(STEEL_DARK, shape::POST));
    for y in levels {
        k.verge((cx - 4, cz - 4, cx + 4, cz + 4), y + 1, STEEL_DARK);
    }
    let hz = if big { 24 } else { 17 };
    for y in deep + 1..=0 {
        k.fill((sx - 1, y, hz - 1), (sx + 1, y, hz + 1), AIR);
    }
    for (a, b) in [(-2, -2), (2, -2), (-2, 2), (2, 2)] {
        k.fill((sx + a, 0, hz + b), (sx + a, 8, hz + b), st(MINE_TIMBER, shape::CUBE));
        for y in deep + 1..0 {
            if k.free(sx + a, y, hz + b) { k.put(sx + a, y, hz + b, st(STEEL_DARK, shape::THIN)) }
        }
    }
    k.rail((sx - 2, hz - 2, sx + 2, hz + 2), 1, st(STEEL_DARK, shape::FENCE));
    for y in levels {
        k.rail((sx - 2, hz - 2, sx + 2, hz + 2), y + 1, st(BARS, shape::PANE));
    }
    k.rail((sx - 2, hz - 2, sx + 2, hz + 2), 8, st(MINE_TIMBER, 0));
    k.fill((sx, 8, hz - 2), (sx, 8, hz + 2), st(MINE_TIMBER, shape::BEAM_Z));
    k.roof((sx - 2, hz - 2, sx + 2, hz + 2), 9, Roof::Hip, k.s.roof, 1);
    let mut cage: Vec<([i16; 3], State)> = (4..=8 - deep as i16).map(|y| ([0, y, 0], CHAIN)).collect();
    for a in -1..=1i16 {
        for c in -1..=1i16 {
            cage.push(([a, 0, c], st(STEEL_DARK, shape::SLAB)));
            cage.push(([a, 4, c], st(STEEL_DARK, shape::SLAB_TOP)));
            if a != 0 || c != 0 {
                cage.extend((1..=3).map(|y| ([a, y, c], if a != 0 && c != 0 { st(STEEL_DARK, shape::POST) } else { st(BARS, shape::PANE) })));
            }
        }
    }
    k.mover(v(sx as f32 + 0.5, deep as f32 + 1.0, hz as f32 + 0.5), Motion::Slide { axis: 1, far: 1.0 - deep as f32, every: 58.0, rest: 0.18, late: 0.0 }, cage);
    let turning = wheel(2, HULL_RED, BRASS);
    k.mover(v(sx as f32 + 2.9, 6.5, hz as f32 + 0.5), Motion::Swing { axis: 0, far: 5.0, every: 58.0, late: 0.0 }, turning);
    // ---- in front, a kerb, two lamps, a bench for whoever has been told to wait
    for x in 0..w {
        k.put(x, 0, 0, if x % 2 == 0 { HAZARD } else { COBBLE });
    }
    let door = (l0 + l1) / 2;
    k.floor((door - 1, 1, door + 1, m0 - 1), 0, |_, _| TREAD_PLATE);
    for x in [door - 3, door + 3] {
        k.fill((x, 1, 1), (x, 3, 1), st(STEEL_DARK, shape::POST));
        k.put(x, 4, 1, LANTERN);
    }
    k.prop(p::BENCH, l1 as f32 + 3.4, 1.0, m0 as f32 - 3.0, 0.0);
    k.bench(ST_BOARD, l1 + 1, 1, m0 - 2, N);
    k.entry(door, 0);
    k.storeys = if big { 5 } else { 3 };
    k.far([cx - (6.0 * s) as i32, 0, cz - (6.0 * s) as i32], [cx + (6.0 * s) as i32 + 1, g0, cz + (6.0 * s) as i32 + 1], 0.2, sleeve, sleeve, false);
    k.far([cx - (7.0 * s) as i32, g0, cz - (7.0 * s) as i32], [cx + (7.0 * s) as i32 + 1, lamp, cz + (7.0 * s) as i32 + 1], 0.1, glove, glove, false);
    k.far([cx - r as i32 - 1, lamp, cz - r as i32 - 1], [cx + r as i32 + 2, lamp + high + 6, cz + r as i32 + 2], 0.4, GLASS_AMBER, hoop, false);
}

fn governor(k: &mut Work) {
    // an engine that may run as fast as it likes shakes itself to pieces, so they gave it a governor; and when they had seen how
    // well that went they gave the town one. The shaft of it goes down through the table and on through the floor. Nobody has
    // found out which end does the turning
    k.sheet(66, 16);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, 32);
    let (fx, fz) = (cx as f32, cz as f32);
    const F: i32 = 3;
    const UP: i32 = 10;
    let brick = k.pick(&[DARK_BRICK, BRICK_DIAPER, BROWN_BRICK]);
    let band = k.pick(&[BRICK_BANDED, ASHLAR_GREY, STONE_TRIM]);
    let brass = if k.o.tier >= 4 { GILT } else { BRASS };
    let slate = k.pick(&[ROOF_SLATE, ROOF_SCALE, ROOF_PATINA]);
    let e = |x: i32, z: i32| oct((x - cx) as f32, (z - cz) as f32);
    k.floor((0, 0, w - 1, 12), 0, |x, z| if (x - cx).abs() <= 2 { TREAD_PLATE } else if z == 0 { if x % 2 == 0 { HAZARD } else { COBBLE } } else if (x + z) % 6 == 0 { PAVER_DARK } else { COBBLE });
    k.fill((2, 0, 11), (w - 3, F, d - 3), RUSTIC_DARK);
    // ---- a long house to either hand: on one side they write, on the other it is kept
    k.family(3);
    (k.s.wall, k.s.upper, k.s.roof, k.s.gable) = (brick, brick, slate, brick);
    for (a, b, down, up) in [(2, 12, "split:offices/6,offices/5", "split:offices/5,office/4"), (w - 13, w - 3, "split:library/7,study/4", "split:control/5,messhall/6")] {
        k.known(|k| { k.house(vec![Wing::new(a, 22, b, 41, 2, Roof::Hip)], vec![F, UP, UP + 5], Front::House, down, up); });
        for y in [F + 1, UP + 1] {
            if a < cx { k.sweep((b - 3, cz - 2, b, cz + 2), y) } else { k.sweep((a, cz - 2, a + 3, cz + 2), y) }
        }
    }
    // ---- the hall in the middle, on eight sides, as they build round an engine that is too good for a shed
    let eave = 25;
    k.hull((cx - 11, F + 1, cz - 11), (cx + 11, eave, cz + 11), |x, y, z| y > F && y <= eave && e(x, z) <= 10.5, |x, y, z| {
        let (a, b) = ((x - cx).abs(), (z - cz).abs());
        let (i, flat) = (a.min(b), a.max(b) >= 10);
        let rib = if flat { i == 4 } else { (a - b).abs() >= 4 };
        let glass = if flat { i <= 2 } else { (a - b).abs() <= 1 };
        let arch = y - 21 + if flat { i } else { (a - b).abs() };
        if y >= eave - 1 { if y == eave { DENTIL_DARK } else { brass } } else if rib { band } else if y == UP + 5 { brass } else if glass && y > UP + 5 && arch < 2 { if y % 3 == 0 { STEEL_DARK } else { GLASS_AMBER } } else if y % 5 == 0 { band } else { brick }
    });
    // a ring of glass over it, a hat of slate on the glass, and out of the hat the thing itself
    k.fill((cx - 10, eave, cz - 10), (cx + 10, eave, cz + 10), KEEP);
    for z in cz - 11..=cz + 11 {
        for x in cx - 11..=cx + 11 {
            let q = e(x, z);
            if q <= 10.5 && q > 7.0 {
                k.put(x, eave, z, if q > 9.5 { DENTIL_DARK } else { slate });
            } else if q <= 7.0 {
                k.put(x, eave, z, AIR);
            }
            if q > 9.5 && q <= 10.5 {
                k.put(x, eave + 1, z, st(WROUGHT, shape::PANE));
            }
        }
    }
    k.hull((cx - 9, eave + 1, cz - 9), (cx + 9, eave + 5, cz + 9), |x, _, z| e(x, z) <= 8.2, |x, y, z| {
        let (a, b) = ((x - cx).abs(), (z - cz).abs());
        if y == eave + 5 || a.min(b) == 3 || (a - b).abs() == 3 && a.min(b) > 3 { brass } else { GLASS_AMBER }
    });
    let dome = |y: f32| outline(&[(30.0, 9.6), (32.0, 8.6), (35.0, 6.0), (38.0, 3.0), (39.0, 2.4)], y);
    k.hull((cx - 10, eave + 5, cz - 10), (cx + 10, 39, cz + 10), |x, y, z| e(x, z) <= dome(y as f32), |x, y, z| {
        let (a, b) = ((x - cx).abs(), (z - cz).abs());
        if y == eave + 5 || y == 39 || a == b { brass } else { slate }
    });
    k.soften((cx - 11, eave + 6, cz - 11), (cx + 11, 39, cz + 11));
    let spin = Motion::Spin { axis: 1, rate: 0.11 };
    let l = |a: (f32, f32), b: (f32, f32), r: f32, m: Id| Lump::limb(v(a.0 + 0.5, a.1, 0.5), v(b.0 + 0.5, b.1, 0.5), r, r, m);
    let mut fly = vec![l((0.0, -3.0), (0.0, 12.0), 0.7, STEEL), Lump::egg(v(0.5, 11.4, 0.5), v(1.7, 1.2, 1.7), brass), Lump::egg(v(0.5, 1.6, 0.5), v(1.8, 1.0, 1.8), brass), l((0.0, 12.0), (0.0, 14.2), 0.4, brass)];
    for q in [-1.0f32, 1.0] {
        fly.push(l((q * 0.8, 11.2), (q * 8.4, 4.6), 0.75, IRON));
        fly.push(l((q * 5.0, 7.4), (q * 1.0, 1.8), 0.5, STEEL_DARK));
        fly.push(Lump::egg(v(0.5 + q * 9.0, 3.8, 0.5), v(3.1, 3.1, 3.1), brass));
    }
    k.mover(v(fx + 0.5, 41.0, fz + 0.5), spin, cast_model(&fly, 0.3));
    // ---- in front a gable with a gauge in it. It has a green part, a yellow part and a red part
    let (x0, x1, z0, z1) = (cx - 10, cx + 10, 12, cz - 9);
    let low = 16;
    for z in z0..=z1 {
        for x in x0..=x1 {
            let a = (x - cx).abs();
            let top = low + (10 - a) + 1;
            for y in F + 1..=top {
                if e(x, z) <= 9.5 {
                    continue;
                }
                let (side, front) = (a == 10, z == z0);
                let s = if front && y > low { if y >= top { band } else { brick } } else if y >= top { slate } else if side || front { if a % 5 == 0 && front || side && (z - z0) % 4 == 0 { band } else if y == UP + 1 || y == low { brass } else if side && (z - z0) % 4 == 2 && (y % 7 > 1 && y % 7 < 5) { GLASS_AMBER } else { brick } } else { AIR };
                k.put(x, y, z, s);
            }
        }
    }
    k.soften((x0 - 1, low, z0 + 1), (x1 + 1, low + 12, z1));
    k.floor((x0 + 1, z0 + 1, x1 - 1, z1), F, |x, z| if (x + z) % 2 == 0 { TILE_SLATE } else { BLACK_MARBLE });
    for z in z0 + 1..=z1 {
        for x in x0 + 1..x1 {
            if e(x, z) > 9.5 {
                k.put(x, UP, z, HERRING_DARK);
            }
        }
    }
    let gy = 20;
    for b in -6..=6i32 {
        for a in -6..=6i32 {
            let q = (a as f32).hypot(b as f32);
            // (clockwise from the bottom, as it is read from the street)
            let t = ((-a as f32).atan2(b as f32) / std::f32::consts::TAU + 0.5).rem_euclid(1.0);
            let s = if q > 6.35 { continue } else if q > 5.4 { brass } else if q > 3.9 && (0.12..0.88).contains(&t) { if t < 0.5 { GLAZED_GREEN } else if t < 0.7 { SIDING_YELLOW } else { CLAD_RED } } else if b < -2 && a.abs() < 2 { GAUGES } else { ASHLAR_WHITE };
            k.put(cx + a, gy + b, z0 - 1, s);
            k.put(cx + a, gy + b, z0, brick);
        }
    }
    let at = 0.80 * std::f32::consts::TAU + std::f32::consts::PI;
    let tip = v(0.5 - at.sin() * 4.6, 0.5 + at.cos() * 4.6, 0.5);
    let needle = [Lump::limb(v(0.5, 0.5, 0.5), tip, 0.62, 0.35, STEEL_DARK), Lump::egg(v(0.5, 0.5, 0.5), v(1.0, 1.0, 0.8), brass)];
    k.mover(v(fx + 0.5, gy as f32 + 0.5, z0 as f32 - 1.6), Motion::Swing { axis: 2, far: 0.10, every: 2.7, late: 0.0 }, cast_model(&needle, 0.1));
    // ---- three doors, a balcony over them, and a trumpet at either end of it for those at the back
    k.flight((cx + 8, 1, z0 - 3), S, F, 17, STONE_BRICK, RUSTIC_DARK);
    for x in [cx - 5, cx, cx + 5] {
        for a in -1..=1i32 {
            for y in F + 1..=F + 5 {
                k.put(x + a, y, z0, if y > F + 3 { if a == 0 || y == F + 4 { GLASS_AMBER } else { band } } else { AIR });
            }
            if a.abs() < 2 {
                k.door(x + a, F + 1, z0, N, DOOR_STEEL);
                k.put(x + a, F + 3, z0, brass);
            }
        }
    }
    for x in cx - 7..=cx + 7 {
        for z in z0 - 3..z0 {
            k.put(x, UP, z, if z == z0 - 3 { brass } else { TREAD_PLATE });
            if z == z0 - 3 || (x - cx).abs() == 7 {
                k.put(x, UP + 1, z, st(WROUGHT, shape::PANE));
            }
        }
        if (x - cx).abs() % 7 == 0 || (x - cx).abs() == 3 {
            k.fill((x, F + 1, z0 - 3), (x, UP - 1, z0 - 3), st(STEEL_DARK, shape::POST));
            k.fill((x, F, z0 - 3), (x, F, z0 - 3), RUSTIC_DARK);
            k.put(x, UP - 1, z0 - 2, st(STEEL_DARK, shape::STAIR_TOP + S as u16));
        }
    }
    for q in [-1.0f32, 1.0] {
        let p = |a: f32, y: f32, z: f32| v(fx + 0.5 + q * a, y, z);
        k.horn(&[p(8.6, 12.0, z0 as f32 + 0.4), p(9.0, 12.4, z0 as f32 - 2.6), p(9.6, 14.0, z0 as f32 - 5.0), p(10.6, 15.6, z0 as f32 - 8.0)], 0.75, 3.1, brass, COPPER);
        k.fill((cx + q as i32 * 9, F + 1, z0 - 3), (cx + q as i32 * 9, 11, z0 - 3), st(PIPES_BRASS, shape::POST));
        k.fill((cx + q as i32 * 9, 0, z0 - 3), (cx + q as i32 * 9, F, z0 - 3), RUSTIC_DARK);
        for z in [3, 7] {
            k.fill((cx + q as i32 * 14, 1, z), (cx + q as i32 * 14, 4, z), st(STEEL_DARK, shape::POST));
            k.put(cx + q as i32 * 14, 5, z, LANTERN);
            k.prop(p::BENCH, fx + 0.5 + q * 17.0, 1.0, z as f32 + 1.0, 0.0);
        }
        k.prop(p::FLAG, fx + 0.5 + q * 20.0, 1.0, 9.0, 0.0);
    }
    k.fill((cx - 1, UP + 1, z0), (cx + 1, UP + 3, z0), GLASS_AMBER);
    k.fill((cx, UP + 1, z0), (cx, UP + 2, z0), AIR);
    k.door(cx, UP + 1, z0, N, DOOR_STEEL);
    k.focus(cx, UP + 1, z0 - 2, N);
    for q in [-1, 1] {
        for x in [3, 7] {
            // (a lamp on every post of the balcony, and one under it)
            k.put(cx + q * x, UP + 2, z0 - 3, LANTERN);
            k.put(cx + q * x, UP - 1, z0 - 1, st(LANTERN, 1));
        }
        for x in [6, 8] {
            k.put(cx + q * x, F + 4, z0 - 1, st(LAMP_WARM, shape::PANEL + S as u16));
        }
    }
    // ---- the hall inside the gable: stairs to both hands
    for q in [-1, 1] {
        let x = cx + q * 9;
        k.flight((if q < 0 { x } else { x - 1 }, F + 1, z0 + 8), N, UP - F, 2, TREAD_PLATE, brick);
        k.fill((cx + q * 7, F + 1, z0 + 8), (cx + q * 7, F + 1, z0 + 9), AIR);
    }
    k.brink((x0 + 1, z0 + 1, x1 - 1, z1), UP, st(STEEL_DARK, shape::FENCE));
    k.bench(ST_GUARD, cx - 4, F + 1, z0 + 3, N);
    k.prop(p::BENCH, fx + 4.6, F as f32 + 1.0, z0 as f32 + 5.0, 0.0);
    k.prop(p::STATUE, fx - 3.4, F as f32 + 1.0, z1 as f32 - 0.6, 0.0);
    k.prop(p::STATUE, fx + 4.4, F as f32 + 1.0, z1 as f32 - 0.6, 0.0);
    k.place("lobby", (cx - 6, z0 + 1, cx + 6, z1 - 1), F + 1);
    k.bench(ST_DESK, cx - 3, UP + 1, z0 + 2, S);
    k.bench(ST_TERMINAL, cx + 4, UP + 1, z0 + 2, S);
    k.prop(p::TELEGRAPH, fx + 5.8, UP as f32 + 2.0, z0 as f32 + 1.3, 2.0);
    k.prop(p::GAUGE_WALL, fx - 5.0, UP as f32 + 2.0, z0 as f32 + 1.1, 2.0);
    k.place("signal", (cx - 6, z0 + 1, cx + 6, z1 - 1), UP + 1);
    for (x, y) in [(cx - 3, UP - 1), (cx + 3, UP - 1), (cx - 3, low), (cx + 3, low)] {
        k.hang(x, y, z0 + 4, 1, st(LANTERN, 1));
    }
    for (y, h) in [(F, 5), (UP, 4)] {
        // through the wall between the two
        for x in cx - 2..=cx + 2 {
            for z in cz - 11..=cz - 9 {
                k.fill((x, y + 1, z), (x, y + h, z), if (x - cx).abs() == 2 && y == F && z == cz - 10 { brass } else { AIR });
                k.put(x, y, z, if y == F { TILE_SLATE } else { HERRING_DARK });
            }
        }
    }
    // ---- the chamber: a table with a hole in it, and in the hole the shaft, going round. They keep their elbows in
    k.hull((cx - 10, F, cz - 10), (cx + 10, F, cz + 10), |_, _, _| false, |_, _, _| AIR);
    for z in cz - 10..=cz + 10 {
        for x in cx - 10..=cx + 10 {
            let q = e(x, z);
            if q <= 9.6 {
                let r = ((x - cx) as f32).hypot((z - cz) as f32);
                k.put(x, F, z, if r < 1.6 { AIR } else if r < 2.8 { GRATE } else if r < 4.0 { brass } else if (x + z) % 2 == 0 { TILE_SLATE } else { BLACK_MARBLE });
                if q > 6.4 {
                    k.put(x, UP, z, if q < 7.4 { brass } else { TREAD_PLATE });
                }
                if q > 6.4 && q <= 7.4 {
                    k.put(x, UP + 1, z, st(WROUGHT, shape::PANE));
                }
            }
        }
    }
    let y = F as f32 + 1.0;
    for i in 0..12 {
        let t = (i as f32 + 0.5) / 12.0;
        let (sn, cs) = (t * std::f32::consts::TAU).sin_cos();
        let (tx, tz) = (fx + 0.5 + sn * 4.0, fz + 0.5 - cs * 4.0);
        k.prop(p::TABLE, tx, y, tz, t * 4.0);
        k.prop([p::LEDGER, p::MUG, p::LUNCH_PAILS, p::LAMP_TABLE][i % 4], tx, y + 25.0 / 32.0, tz, t * 4.0);
        k.prop(if k.o.tier >= 3 { p::PLATE_CHAIR } else { p::CHAIR }, fx + 0.5 + sn * 5.4, y, fz + 0.5 - cs * 5.4, (t + 0.5) * 4.0);
    }
    let shaft: Vec<([i16; 3], State)> = (-12..=36i16).map(|y| ([0, y, 0], if y.rem_euclid(9) == 0 { brass } else { st(STEEL, shape::POST) })).chain((-1..=1i16).flat_map(|a| (-1..=1i16).map(move |c| ([a, 18, c], st(brass, shape::SLAB))))).collect();
    k.mover(v(fx + 0.5, F as f32 + 0.5, fz + 0.5), spin, shaft);
    k.gear(v(fx + 0.5, 23.5, fz + 0.5), 4, 1, 0.11, brass, STEEL);
    k.gear(v(fx + 6.4, 23.5, fz + 0.5), 1, 1, -0.33, COPPER, STEEL);
    for y in 1 - k.c.below..F {
        for z in cz - 2..=cz + 2 {
            for x in cx - 2..=cx + 2 {
                let q = ((x - cx) as f32).hypot((z - cz) as f32);
                k.put(x, y, z, if q < 1.6 { if y < 3 - k.c.below { EMBER } else { AIR } } else { SLATE_ROCK });
            }
        }
    }
    for i in 0..8 {
        let t = (i as f32 + 0.5) / 8.0 * std::f32::consts::TAU;
        let (x, z) = ((fx + t.sin() * 7.0).round() as i32, (fz - t.cos() * 7.0).round() as i32);
        k.soft(x, UP - 1, z, st(LANTERN, 1));
        let (x, z) = ((fx + t.sin() * 8.6).round() as i32, (fz - t.cos() * 8.6).round() as i32);
        if i % 4 == 3 && k.free(x, UP + 1, z) {
            k.prop(p::BENCH, fx + 0.5 + t.sin() * 8.6, UP as f32 + 1.0, fz + 0.5 - t.cos() * 8.6, (t / std::f32::consts::TAU + 0.5) * 4.0);
        }
        k.soft(x, UP + 5, z, st(LANTERN, 0));
        k.soft(x, UP + 4, z, st(PIPES_BRASS, shape::POST));
        k.soft(x, UP + 3, z, st(PIPES_BRASS, shape::POST));
        k.soft(x, UP + 2, z, st(PIPES_BRASS, shape::POST));
        k.soft(x, UP + 1, z, st(PIPES_BRASS, shape::POST));
    }
    k.place("council", (cx - 6, cz - 6, cx + 6, cz + 6), F + 1);
    // out of it on both floors, into the long houses
    for q in [-1, 1] {
        for (y, h) in [(F, 3), (UP, 3)] {
            for x in (cx + q * 9).min(cx + q * 13)..=(cx + q * 9).max(cx + q * 13) {
                for z in cz - 2..=cz + 2 {
                    let out = (x - cx).abs() > 10;
                    let edge = (z - cz).abs() == 2;
                    if out && (x - cx).abs() < 13 || !edge {
                        k.put(x, y, z, TREAD_PLATE);
                        for t in 1..=h + 1 {
                            if edge || t == h + 1 { if out { k.put(x, y + t, z, brick) } } else { k.put(x, y + t, z, AIR) }
                        }
                    }
                }
            }
            let x = cx + q * 13;
            k.door(x - q * 2, y + 1, cz, if q > 0 { E } else { W }, DOOR_STEEL);
            for z in [cz - 1, cz + 1] {
                k.fill((x - q * 2, y + 1, z), (x - q * 2, y + 3, z), brick);
            }
            k.put(x - q * 2, y + 3, cz, brick);
        }
    }
    // ---- and behind it what drives it, or is driven by it
    let (b0, b1) = (43, d - 4);
    for z in b0..=b1 {
        for x in cx - 11..=cx + 11 {
            let edge = x == cx - 11 || x == cx + 11 || z == b0 || z == b1;
            k.put(x, F, z, COBBLE);
            for y in F + 1..=F + 7 {
                k.put(x, y, z, if !edge { AIR } else if (x - cx) % 5 == 0 { band } else if y > F + 2 && y < F + 6 && (x - cx).rem_euclid(5) > 1 { GLASS_AMBER } else { brick });
            }
        }
    }
    k.roof((cx - 11, b0, cx + 11, b1), F + 8, Roof::Saw, CORRUGATED, 1);
    k.fill((cx - 1, F + 1, b0 - 1), (cx + 1, F + 3, b0), AIR);
    for z in cz + 9..b0 {
        for x in cx - 2..=cx + 2 {
            let edge = (x - cx).abs() == 2;
            k.put(x, F, z, TREAD_PLATE);
            for t in 1..=4 {
                if edge || t == 4 { if z > cz + 10 { k.put(x, F + t, z, brick) } } else { k.put(x, F + t, z, AIR) }
            }
        }
    }
    k.door(cx, F + 1, b0, S, DOOR_STEEL);
    for x in [cx - 1, cx + 1] {
        k.fill((x, F + 1, b0), (x, F + 3, b0), brick);
    }
    k.put(cx, F + 3, b0, brick);
    for x in [cx - 6, cx + 6] {
        k.bench(ST_GENERATOR, x, F + 1, b1 - 2, N);
        k.put(x, F + 7, b1 - 2, st(LANTERN, 1));
    }
    k.prop(p::ORE_CART, fx + 0.5, F as f32 + 1.0, b1 as f32 - 1.0, 1.0);
    k.prop(p::TOOLBOX, fx + 3.0, F as f32 + 1.0, b0 as f32 + 1.4, 0.0);
    k.place("boiler", (cx - 10, b0 + 1, cx + 10, b1 - 1), F + 1);
    for q in [-1.0f32, 1.0] {
        stack(k, (fx + q * 14.0, b1 as f32 - 2.0), 2.2, F, 34, brick, brass);
    }
    k.entry(cx, 0);
    k.storeys = 3;
    k.far([x0, 0, z0], [x1 + 1, low, z1], 0.0, brick, slate, true);
    k.far([x0, low, z0], [x1 + 1, low + 11, z1], 0.9, brick, slate, false);
    k.far([cx - 10, 0, cz - 10], [cx + 11, eave, cz + 11], 0.0, brick, slate, true);
    k.far([cx - 9, eave, cz - 9], [cx + 10, 39, cz + 10], 0.6, slate, slate, false);
    k.far([cx - 11, 42, cz - 2], [cx + 12, 48, cz + 3], 0.2, brass, brass, false);
}
