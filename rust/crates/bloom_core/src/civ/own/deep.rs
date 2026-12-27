//! What only the Deepworks builds: baths in a boiler, a mill that has not had all its feet off the ground since the
//! day it was built, a lamp the size of a church for those who did not come up, a tavern in the head of something
//! that was down there, a room where people sit in the dark and listen. And two that are worth a journey: the
//! Furnace Cathedral, and the Walker, which people live on.

use super::kit::{birds, outline, v, Work};
use super::own;
use crate::civ::canvas::*;
use crate::civ::face::peak;
use crate::civ::mover::{Motion, Mover};
use crate::civ::shell::{Front, Wing};
use crate::civ::style::*;
use crate::world::block::*;
use crate::world::props::{self, p};

own! {
    super::yuki::END, DEEP;
    PIT_BATHS "pit baths" Play (25, 25) (37, 37) (1, 1) (1, 4) "one:bathhall", "attendant*2,engineer", "", BATHHOUSE (30, 260) Inner baths;
    STAMP_MILL "stamp mill" Craft (27, 27) (31, 31) (4, 4) (0, 3) "one:workshop", "labourer*4,foreman", "", FACTORY (40, 360) Outer stamps;
    BEAM_ENGINE "beam engine house" Works (19, 19) (32, 32) (4, 4) (0, 4) "one:boiler", "engineer*2,labourer", "", GENERATOR (28, 300) Middle beam;
    ORE_BRIDGE "ore bridge" Works (19, 19) (37, 37) (2, 2) (0, 3) "one:warehouse", "porter*3,foreman", "", WAREHOUSE (36, 320) Outer ore_bridge;
    MUSHROOM_CELLARS "mushroom cellars" Farm (25, 25) (27, 27) (1, 1) (0, 3) "one:store", "farmhand*3", "", BARN (24, 200) Outer mushrooms;
    LAMP_HOUSE "lamp house of the dead" Faith (19, 19) (22, 22) (4, 4) (0, 4) "one:shrine", "priest,keeper", "", SHRINE (24, 300) Middle dead_lamps;
    POWDER_HOUSE "powder magazine" Works (27, 27) (27, 27) (1, 1) (0, 3) "one:store", "guard*2,labourer", "", WAREHOUSE (60, 600) Land powder;
    GASWORKS "gasworks" Works (37, 37) (31, 31) (2, 2) (1, 4) "one:boiler", "engineer*2,labourer*3", "", GENERATOR (90, 900) Outer gasworks;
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
        k.strut((x0 - a, q, z), (x1 + b, q + 6, z), st(m, shape::POST));
        k.strut((x1 + a, q, z), (x0 - b, q + 6, z), st(m, shape::POST));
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
    k.fill((a0 - 1, 10, z1 - 1), (a1 + 1, 10, b1 + 1), band);
    k.fill((a0, 11, z1), (a1, 11, b1), st(band, shape::SLAB));
    for x in [a0, a1] {
        for z in [z1, b1] {
            k.fill((x, 1, z), (x, 9, z), band);
        }
        k.fill((x, 4, z1 + 2), (x, 6, z1 + 4), GLASS_AMBER);
    }
    k.fill((cx - 4, 4, b1), (cx + 4, 6, b1), GLASS_AMBER);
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
    k.prop(p::BED, x0 as f32 + 2.0, 15.0, z1 as f32 - 1.4, 2.0);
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
        k.strut((x, 3, z), (x, 9, z + 5), st(timber, shape::POST));
        k.strut((x, 9, z + 5), (x, 13, z), st(timber, shape::POST));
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
    let (cx, cz) = (w - 13, d - 13);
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
        k.ring(fx, fz, 9.4, 11.8, top, st(GRATE, 0));
        k.helix((fx, fz), (10.7, 12.2), (0, top), 24.0, 0.53, TREAD_PLATE, KEEP);
        k.about(fx, fz, 9.6, 60, 0.0, |c, x, z, _| c.soft(x, top + 1, z, st(iron, shape::FENCE)));
        k.about(fx, fz, 11.8, 74, 0.0, |c, x, z, _| if c.get(x, top, z) == st(GRATE, 0) { c.soft(x, top + 1, z, st(iron, shape::FENCE)) });
        k.prop(p::BENCH, fx + 0.5, top as f32 + 1.0, fz - 10.4, 0.0);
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
    let (tx, tz) = (16, d - 5);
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
    pipe(k, &[(tx + 2, 14, tz), (cx - 4, 14, tz), (cx - 4, 6, tz), (cx - 4, 1, tz)]);
    k.mover(v(tx as f32 + 0.5, 12.5, tz as f32 - 2.2), Motion::Spin { axis: 2, rate: 0.09 }, vec![([0, 0, 0], BRASS), ([1, 0, 0], st(BRASS, shape::BEAM_X)), ([-1, 0, 0], st(BRASS, shape::BEAM_X)), ([0, 1, 0], st(BRASS, shape::POST)), ([0, -1, 0], st(BRASS, shape::POST))]);
    // ---- what is too much is burnt, over everybody's heads
    let (hx, hz) = (15, 13);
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
    let (ox0, ox1, oz0, oz1) = (15, 23, 1, 7);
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
    for (x, z) in [(13, 2), (26, 3), (w - 2, 3)] {
        k.fill((x, 1, z), (x, 4, z), st(iron, shape::POST));
        k.put(x, 5, z, st(LANTERN, 0));
    }
    k.prop(p::BENCH, 28.5, 1.0, 2.6, 2.0);
    k.cone(w as f32 - 4.0, 1, 5.0, 3.4, 4, 1.0, ORE_COAL, None);
    k.sign((x0 + x1) / 2, 9, z0 - 1, N);
    k.entry(13, 0);
    k.storeys = 2;
}
