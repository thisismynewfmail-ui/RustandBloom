//! What only Ossuun builds: a hill turned upside down to get at the water, jars one drinks from by the dozen, a
//! head somebody buried up to the chin, a dog that lies on a roof and listens.

use super::kit::{cast, cast_model, lumps, v, Line, Lump, Work};
use super::own;
use crate::civ::canvas::*;
use crate::civ::mover::Motion;
use crate::civ::style::*;
use crate::rng::hash01;
use crate::world::block::*;
use crate::world::flora::Tree;
use crate::world::props::p;
use glam::Vec3;

own! {
    super::salt::END, OSSU;
    STEPWELL "stepwell" Works (29, 29) (33, 33) (5, 5) (0, 4) "one:shrine", "caretaker,priest", "", WELLHOUSE (24, 340) Inner stepwell;
    SOUK "vaulted souk" Shop (21, 21) (45, 45) (1, 1) (0, 4) "one:market", "seller*4,porter", "", MARKET_HALL (70, 380) Inner souk;
    BEEHIVES "beehive houses" Home (27, 27) (27, 27) (1, 1) (0, 2) "one:garret", "", "", LODGING (28, 120) Middle beehives;
    BEER_COURT "beer court" Table (27, 27) (25, 25) (1, 1) (0, 4) "one:tavern", "waiter*2,minstrel", "", TAVERN (40, 230) Inner beer_court;
    PIGEON_TOWER "pigeon tower" Farm (21, 21) (21, 21) (3, 3) (0, 3) "one:coop", "farmhand*2", "", COOP (26, 210) Outer pigeons;
    JACKAL_HOUSE "embalmers' house" Faith (21, 21) (38, 38) (2, 2) (1, 4) "one:crypt", "gravedigger,priest,nurse", "", GRAVEYARD (60, 420) Middle jackal;
    TOWER_OF_SILENCE "tower of silence" Faith (35, 35) (35, 35) (1, 1) (0, 4) "one:shrine", "gravedigger*2,priest", "", GRAVEYARD (90, 900) Height silence;
    SPEAKING_HEAD "speaking head" Faith (29, 29) (28, 28) (2, 2) (0, 4) "one:shrine", "priest", "", SHRINE (36, 520) Land speaking_head;
    SUN_BARGE "barge of the dead" Faith (42, 42) (20, 20) (1, 1) (1, 4) "one:shrine", "priest,monk", "", SHRINE (110, 700) Middle barge;
    ICE_DOME "ice dome" Farm (25, 25) (29, 29) (2, 2) (0, 3) "one:granary", "porter*2", "", GRANARY (54, 420) Outer ice_dome;
    HOUSE_OF_WINDS "house of winds" Home (31, 31) (19, 19) (5, 5) (2, 4) "one:lobby", "caretaker,servant", "", APARTMENTS (120, 420) Inner winds;
    INSTRUMENTS "court of instruments" Civic (41, 41) (37, 37) (2, 2) (2, 4) "one:observatory", "scholar*3", "", OBSERVATORY (180, 900) Outer instruments;
    TABLET_HOUSE "house of tablets" Civic (25, 25) (28, 28) (3, 3) (1, 4) "one:library", "librarian,scribe*3", "", LIBRARY (80, 600) Inner tablets;
    GLASS_FURNACES "glass furnaces" Craft (31, 31) (28, 28) (1, 1) (0, 3) "one:glassworks", "apprentice*2,labourer", "", GLASSWORKS (90, 480) Outer glass_furnaces;
    BULL_COURT "bull court" Play (41, 41) (43, 43) (1, 1) (1, 4) "one:arena", "gladiator*3,herder,priest", "", ARENA (200, 900) Middle bull_court;
    WINGED_BULL "the Winged Bull" Mega (65, 65) (90, 90) (9, 9) (3, 4) "one:temple", "ruler,priest*8,guard*6,acolyte*6", "", MEGA_ZIGGURAT (0, 1) Crown winged_bull;
    CARVED_CLIFF "the Carved Cliff" Mega (92, 92) (68, 68) (9, 9) (3, 4) "one:temple", "ruler,priest*6,guard*6,mason*6,cook*3", "", MEGA_TEMPLE (0, 1) Crown carved_cliff;
}

/// What has come since. The numbers of all the others are in saved worlds, so these have theirs behind everybody's.
pub mod since {
    use super::*;
    own! {
        super::super::salt::since::END, OSSU;
        COBRA_POST "cobra post" Civic (19, 19) (21, 21) (2, 2) (0, 4) "one:police", "guard*2", "", WATCH_HOUSE (24, 210) Inner cobra;
        COBRA_COURT "cobra court" Civic (41, 41) (43, 43) (3, 3) (0, 4) "one:police", "guard*7,captain,scribe", "", WATCH_HOUSE (150, 2000) Inner cobra;
        EMPTY_THRONE "house of the empty throne" Civic (45, 45) (47, 47) (4, 4) (2, 4) "one:council", "mayor,clerk*2,scribe*3,guard*2,caretaker", "", TOWN_HALL (250, 2000) Height empty_throne;
    }
}

/// The pointed arch of these people: how high the opening is so far from the middle of it.
fn ogive(q: f32, half: f32, spring: f32) -> f32 {
    let r = half * 1.55;
    spring + (r * r - (q.abs() + r - half).powi(2)).max(0.0).sqrt()
}
/// Cut one of those through whatever is there, along z, its middle at `x`.
fn gate(k: &mut Work, x: f32, (z0, z1): (i32, i32), half: f32, y: i32, spring: f32) {
    for z in z0..=z1 {
        for i in (x - half).floor() as i32..=(x + half).ceil() as i32 {
            let q = i as f32 + 0.5 - x;
            if q.abs() <= half {
                let up = ogive(q, half, spring);
                for h in 0..up.round() as i32 {
                    k.put(i, y + h, z, AIR);
                }
            }
        }
    }
}
/// A dome with a point to it, and gold on the point. The small ones are laid in rings.
fn onion(k: &mut Work, at: Vec3, r: f32, m: Id, hollow: bool) {
    let (x, z) = (at.x.floor() as i32, at.z.floor() as i32);
    let high = if r < 3.2 { (r * 1.5).round() as i32 + 1 } else { (r * 1.5).floor() as i32 };
    if r < 3.2 {
        k.turned(at.x - 0.5, at.y as i32, at.z - 0.5, high, m, |t| r * (1.0 - t.powf(2.4)).max(0.0).powf(0.62));
    } else {
        let line = Line::new(&[(r, 0.0), (r * 1.06, r * 0.35), (r * 0.92, r * 0.8), (r * 0.52, r * 1.2), (0.0, r * 1.5)]).bare();
        k.lathe(at, 1, &line, hollow.then_some(1.0), |_| m);
    }
    k.put(x, at.y as i32 + high, z, st(GILT, shape::POST));
    if r > 3.0 {
        k.put(x, at.y as i32 + high + 1, z, st(GILT, shape::THIN));
    }
}
/// Steps along the top of a wall, as on every wall they are proud of.
fn merlons(k: &mut Work, (x0, z0, x1, z1): (i32, i32, i32, i32), y: i32, m: Id, trim: Id) {
    for z in z0..=z1 {
        for x in x0..=x1 {
            if x != x0 && x != x1 && z != z0 && z != z1 {
                continue;
            }
            let i = if z == z0 || z == z1 { x - x0 } else { z - z0 };
            k.put(x, y, z, m);
            match i % 4 {
                1 => { k.put(x, y + 1, z, m); k.put(x, y + 2, z, st(trim, shape::SLAB)) }
                0 | 2 => k.put(x, y + 1, z, st(m, shape::SLAB)),
                _ => {}
            }
        }
    }
}
/// Cloth stretched between four corners (north-west, north-east, south-west, south-east), for the shade.
fn awn(k: &mut Work, (x0, z0, x1, z1): (i32, i32, i32, i32), y: [f32; 4], m: Id) {
    for z in z0..=z1 {
        for x in x0..=x1 {
            let (a, b) = ((x - x0) as f32 / (x1 - x0) as f32, (z - z0) as f32 / (z1 - z0) as f32);
            // it sags where nothing holds it
            let h = (y[0] * (1.0 - a) + y[1] * a) * (1.0 - b) + (y[2] * (1.0 - a) + y[3] * a) * b - 2.4 * (a * (1.0 - a) * b * (1.0 - b)) * 4.0;
            let h2 = (h * 2.0).round() as i32;
            k.soft(x, h2.div_euclid(2), z, st(m, if h2 % 2 == 0 { shape::CARPET } else { shape::SLAB }));
        }
    }
}
/// A roof on four posts with a dome on it, five across, its floor at `y`.
fn kiosk(k: &mut Work, x: i32, y: i32, z: i32, post: Id, top: Id) {
    for (a, b) in [(-2, -2), (2, -2), (-2, 2), (2, 2)] {
        k.column(x + a, z + b, y + 1, y + 4, post, post);
    }
    for b in -3..=3i32 {
        for a in -3..=3i32 {
            let e = a.abs().max(b.abs());
            k.put(x + a, y + 5, z + b, if e == 3 { st(post, shape::SLAB) } else { post });
        }
    }
    onion(k, v(x as f32 + 0.5, y as f32 + 6.0, z as f32 + 0.5), 2.4, top, false);
    k.put(x, y + 4, z, st(LANTERN, 1));
}

fn stepwell(k: &mut Work) {
    // two hundred steps down to the water in a dry year. It has gone down in dry years for so long that the ones
    // under the water are the most worn
    k.sheet(18, 22);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let rich = k.o.tier >= 3;
    let (stone, wall, trim) = (SANDSTONE_BRICK, if k.o.tier == 0 { SANDSTONE } else { RED_SANDSTONE }, if rich { GLAZE_ROSETTE } else { SANDSTONE_GLYPH });
    let (x0, x1, z0, z1) = (3, w - 4, 5, 23);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x + z) % 2 == 0 { SANDSTONE } else { SANDSTONE_BRICK });
    k.fill((x0 - 2, -21, z0 - 2), (x1 + 2, -1, d - 2), wall);
    let water = -13;
    for lv in 1..=6 {
        let (i, y) = ((lv - 1) * 2, -3 * lv);
        let (a, b, c) = (x0 + i, x1 - i, z0 + i);
        for z in c..=z1 {
            for x in a..=b {
                k.put(x, y, z, if lv > 4 { MOSSY_BRICK } else if (x + z) % 3 == 0 { SANDSTONE } else { stone });
                for h in y + 1..=1 {
                    k.put(x, h, z, if h <= water { WATER } else { AIR });
                }
            }
        }
        // stairs against every wall in pairs, up from either side to one landing
        let m = if lv > 4 { MOSSY_BRICK } else { stone };
        let up = y + 3;
        for (dir, len) in [(N, b - a + 1), (W, z1 - c + 1), (E, z1 - c + 1)] {
            let n = (len + 1) / 8;
            let from = (len - n * 8 + 1) / 2 + 3;
            let cell = |q: i32| match dir { N => (a + q, c), W => (a, c + q), _ => (b, c + q) };
            for t in 0..n {
                let mid = from + t * 8;
                for q in -3..=3i32 {
                    let (x, z) = cell(mid + q);
                    let top = up - (q.abs() - 1).max(0);
                    for h in y + 1..top {
                        k.put(x, h, z, m);
                    }
                    let to = if dir == N { if q < 0 { E } else { W } } else if q < 0 { S } else { N };
                    k.put(x, top, z, if q == 0 { trim } else { st(m, shape::STAIR + to as u16) });
                }
            }
        }
    }
    // the far side is a house going down: a porch to a floor, open to the well, cooler each time
    let (bz, back) = (z1 + 1, d - 2);
    for f in 0..4 {
        let y = -12 + f * 4;
        k.fill((x0, y + 1, bz), (x1, y + 3, back - 1), AIR);
        k.floor((x0, bz, x1, back - 1), y, |x, z| if (x + z) % 2 == 0 { TILE_TERRACOTTA } else { stone });
        k.walls((x0 - 1, bz, x1 + 1, back), y + 1, y + 4, wall);
        for x in x0..=x1 {
            for h in 1..=3 {
                let q = (x - cx).rem_euclid(4);
                k.put(x, y + h, bz, if q == 2 { stone } else if h == 1 && f > 0 { BALUSTER } else if h == 3 && q != 0 { st(stone, shape::STAIR_TOP + if q == 3 { W } else { E } as u16) } else { AIR });
            }
            k.put(x, y + 4, bz, if f == 3 { stone } else { trim });
        }
        for x in [cx - 8, cx - 4, cx, cx + 4] {
            k.put(x, y + 3, back - 3, st(LANTERN, 1));
        }
        if f > 0 {
            for x in [cx - 6, cx - 2, cx + 2] {
                k.prop(p::BENCH, x as f32 + 0.5, y as f32 + 1.0, back as f32 - 0.6, 0.0);
            }
        }
    }
    for x in cx - 1..=cx + 1 {
        for h in 1..=3 {
            k.put(x, -12 + h, bz, AIR);
        }
    }
    k.floor((x0 - 2, bz - 1, x1 + 2, d - 1), 0, |x, z| if (x + z) % 2 == 0 { TILE_TERRACOTTA } else { stone });
    for f in 0..3 {
        k.flight((x1 - 1, -11 + f * 4, back - 2), W, 4, 2, stone, KEEP);
    }
    k.bench(ST_ALTAR, cx - 6, -11, back - 1, N);
    k.prop(p::CANDLES, cx as f32 - 7.5, -11.0, back as f32 - 0.5, 0.0);
    k.prop(p::STATUE, cx as f32 - 3.0, -11.0, back as f32 - 0.6, 0.0);
    k.place("shrine", (x0, bz + 1, x1 - 6, back - 1), -11);
    k.place("lounge", (x0, bz + 1, x1 - 6, back - 1), -7);
    // up in the sun: a hall on columns, three domes, and a kiosk at each of the near corners
    for z in [bz, back] {
        for x in (x0 - 1..=x1 + 1).step_by(5) {
            k.column(x, z, 1, 5, stone, trim);
        }
    }
    k.floor((x0 - 2, bz - 1, x1 + 2, d - 1), 6, |x, z| if x == x0 - 2 || x == x1 + 2 || z == bz - 1 || z == d - 1 { trim } else { stone });
    let blue = if rich { TILE_TEAL } else { ADOBE_WHITE };
    for (x, r) in [(cx, 3.6f32), (cx - 9, 2.6), (cx + 9, 2.6)] {
        onion(k, v(x as f32 + 0.5, 7.0, (bz + back) as f32 * 0.5 + 0.5), r, blue, false);
    }
    for x in [2, w - 3] {
        kiosk(k, x, 0, 2, stone, blue);
    }
    k.prop(p::WELL, 6.0, 1.0, 1.8, 0.0);
    // a wheel of pots, let down from the porch, that lifts it for the fields
    let hub = v(cx as f32 - 3.5, -8.5, z1 as f32 - 0.5);
    k.gear(hub, 3, 2, 0.04, DARK_OAK, BRASS);
    for i in 0..8 {
        k.mover(hub, Motion::Ring { axis: 2, r: 4.2, rate: 0.04, late: i as f32 / 8.0 }, vec![([0, 0, 0], st(TILE_TERRACOTTA, shape::POST))]);
    }
    k.put(cx - 4, -9, z1, DARK_OAK);
    k.focus(cx, 1, 2, S);
    k.entry(cx, 0);
    k.storeys = 5;
    k.far([x0 - 2, 0, bz - 1], [x1 + 3, 7, d], 0.0, stone, trim, false);
    k.far([cx - 4, 7, bz], [cx + 5, 13, d - 1], 0.6, blue, blue, false);
}

fn souk(k: &mut Work) {
    k.sheet(30, 4);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let mx = cx as f32 + 0.5;
    let rich = k.o.tier >= 2;
    let wall = [ADOBE, ADOBE, SANDSTONE_BRICK, SANDSTONE_BRICK, SANDSTONE_BRICK][k.o.tier as usize];
    let tile = if rich { GLAZED_LAPIS } else { ADOBE_WHITE };
    let (z0, z1) = (5, d - 2);
    k.footing((1, z0, w - 2, z1), 0, SANDSTONE);
    k.fill((1, 1, z0), (w - 2, 7, z1), wall);
    k.floor((cx - 2, 0, cx + 2, d - 1), 0, |x, z| if x == cx { TILE_STAR } else if (x + z) % 2 == 0 { SANDSTONE_BRICK } else { TILE_TERRACOTTA });
    // the lane under its vault, with a star of sky let in at every pair of stalls
    let vault = Line::new(&[(3.4, 0.0), (3.4, 4.0), (2.6, 6.4), (1.2, 8.0), (0.0, 8.8)]).bare();
    k.vault(v(mx, 1.0, z0 as f32), v(mx, 1.0, z1 as f32 + 1.0), &vault, Some(1.0), |p| if p.y > 5.0 { ADOBE_WHITE } else { wall });
    let cloths = [AWNING_RED, AWNING_OCHRE, AWNING_INDIGO, AWNING_GREEN, CARPET_WEAVE, CARPET_RED, CARPET_BLUE];
    let n = (z1 - z0 - 1) / 5;
    let shift = k.r.below(7);
    for i in 0..n {
        let z = z0 + 1 + i * 5;
        let middle = i == n / 2;
        for a in -1..=1i32 {
            for b in -1..=1i32 {
                if (a.abs() + b.abs() < 2) && !middle {
                    for y in 8..=11 {
                        k.put(cx + a, y, z + 2 + b, AIR);
                    }
                }
            }
        }
        for s in [-1i32, 1] {
            let (xa, xb) = (cx + s * 4, cx + s * 8);
            let (a, b) = (xa.min(xb), xa.max(xb));
            // each is a room as deep as an arm can reach, with a small dome of its own
            for zz in z..=z + 3 {
                for x in a..=b {
                    for y in 1..=4 {
                        k.put(x, y, zz, AIR);
                    }
                    k.put(x, 0, zz, TILE_TERRACOTTA);
                }
                for x in [cx + s * 3] {
                    for y in 1..=4 {
                        k.put(x, y, zz, if y == 4 && (zz == z || zz == z + 3) { st(wall, shape::STAIR_TOP + if zz == z { N } else { S } as u16) } else { AIR });
                    }
                }
            }
            let mid = v((a + b) as f32 * 0.5 + 0.5, 5.0, z as f32 + 2.0);
            k.carve(mid - v(3.0, 0.0, 3.0), mid + v(3.0, 3.4, 3.0), |p| ((p - mid) / v(2.2, 3.0, 2.0)).length() < 1.0, |_| AIR);
            k.lathe(mid + v(0.0, 2.9, 0.0), 1, &Line::new(&[(2.7, 0.0), (2.5, 1.2), (1.4, 2.4), (0.0, 3.0)]), None, |_| if (i + (s > 0) as i32) % 3 == 0 { tile } else { ADOBE_WHITE });
            let j = (i as usize * 2 + (s > 0) as usize + shift) % 7;
            let out = if s > 0 { W } else { E };
            let back = if s > 0 { 3.0 } else { 1.0 };
            let (bx, fx) = (xb as f32 + 0.5 - s as f32 * 0.7, cx + s * 4);
            k.put((a + b) / 2, 4, z + 1, st(LANTERN, 1));
            let cloth = cloths[(j + i as usize) % 7];
            for zz in z..=z + 3 {
                k.put(cx + s * 2, 4, zz, st(cloth, shape::STAIR + if s > 0 { E } else { W } as u16));
            }
            match j {
                0 => {
                    // spices, in heaps
                    k.bench(ST_STALL, fx, 1, z + 1, out);
                    for (q, m) in [PLASTER_YELLOW, CARPET_RED, PLASTER_GREEN, SIDING_RED, TILE_TERRACOTTA].into_iter().enumerate() {
                        k.put(xb - s * (q as i32 / 4), 1, z + q as i32 % 4, st(m, shape::SLAB));
                    }
                }
                1 => {
                    k.bench(ST_SEWING, fx, 1, z + 1, out);
                    for q in 0..3 {
                        k.prop(p::WOOL_BALE, bx, 1.0 + q as f32 * 0.4, z as f32 + 1.0 + q as f32 * 0.6, back);
                    }
                    k.prop(p::DUMMY, bx, 1.0, z as f32 + 3.4, back);
                }
                2 => {
                    k.bench(ST_STALL, fx, 1, z + 1, out);
                    for (q, m) in [GLASS_AMBER, GLASS_BLUE, GLASS_GREEN, STAINED].into_iter().enumerate() {
                        // lamps for sale: every one of them lit
                        k.hang(xb - s * (q as i32 % 2), 4, z + q as i32, (q as i32) % 2, st(if q % 2 == 0 { LAMP_WARM } else { m }, shape::POST));
                    }
                }
                3 => {
                    k.bench(ST_STOVE, fx + s, 1, z + 3, out);
                    k.bench(ST_COUNTER, fx, 1, z + 1, out);
                    k.prop(p::BASKET, bx, 1.0, z as f32 + 0.8, 0.0);
                }
                4 => {
                    k.bench(ST_JEWELER, fx + s, 1, z + 1, out);
                    k.prop(p::DISPLAY_CASE, cx as f32 + 0.5 + s as f32 * 4.0, 1.0, z as f32 + 2.6, if s > 0 { 3.0 } else { 1.0 });
                }
                5 => {
                    k.bench(ST_STALL, fx, 1, z + 1, out);
                    for q in 0..3 {
                        k.put(xb, 1 + q, z + 1, st([CARPET_WEAVE, CARPET_BLUE, CARPET_RED][q as usize], shape::PLATE + if s > 0 { E } else { W } as u16));
                        k.put(xb, 1 + q, z + 2, st([CARPET_RED, CARPET_WEAVE, CARPET_GREEN][q as usize], shape::PLATE + if s > 0 { E } else { W } as u16));
                    }
                }
                _ => {
                    // this one sells nothing. There is a curtain, and people come out from behind it looking paid
                    for zz in z..=z + 3 {
                        for y in 1..=3 {
                            k.put(cx + s * 5, y, zz, if y == 3 || zz != z + 2 { CARPET_RED } else { AIR });
                        }
                    }
                    k.prop(p::STOOL, (cx + s * 7) as f32 + 0.5, 1.0, z as f32 + 1.0, back);
                    k.prop(p::BRAZIER, (cx + s * 7) as f32 + 0.5, 1.0, z as f32 + 3.0, 0.0);
                }
            }
            k.place("market", (a, z, b, z + 3), 1);
        }
        // cloth on a pole, going to and fro over everybody's head
        if i % 2 == 0 && !middle {
            let fan = (-1..=1i16).flat_map(|x| [([x, 0, 0], st(DARK_OAK, shape::BEAM_X)), ([x, -1, 0], st(cloths[(i as usize + shift) % 4], shape::PLATE + N as u16)), ([x, -2, 0], st(cloths[(i as usize + shift) % 4], shape::PLATE + N as u16))]).collect();
            k.mover(v(mx, 7.5, z as f32 + 4.0), Motion::Swing { axis: 0, far: 0.5, every: 4.2, late: i as f32 * 0.17 }, fan);
        }
    }
    // where the lanes would cross if there were two: a well of light with a dome on it
    let zm = (z0 + 1 + (n / 2) * 5) as f32 + 2.0;
    k.lathe(v(mx, 7.0, zm), 1, &Line::new(&[(4.4, 0.0), (4.4, 4.0)]).open().bare(), Some(1.0), |p| if (p.y as i32) == 9 { MASHRAB } else { wall });
    k.lathe(v(mx, 11.0, zm), 1, &Line::new(&[(5.0, 0.0), (5.2, 1.8), (4.3, 4.2), (2.2, 6.4), (0.0, 7.8)]).bare(), Some(1.0), |_| tile);
    k.put(cx, 18, zm as i32, st(GILT, shape::POST));
    k.put(cx, 19, zm as i32, st(GILT, shape::THIN));
    k.hang(cx, 16, zm as i32, 7, st(LANTERN, 1));
    k.prop(p::FOUNTAIN, mx, 1.0, zm, 0.0);
    for y in 1..=6 {
        for a in -3..=3i32 {
            for z in zm as i32 - 1..=zm as i32 + 1 {
                if a.abs() == 3 {
                    k.put(cx + a, y, z, if y <= 4 { AIR } else { wall });
                }
            }
        }
    }
    // the gate: three times as high as anybody needs, and blue
    let (gz0, gz1, high) = (2, 5, 15);
    k.fill((cx - 7, 0, gz0), (cx + 7, high, gz1), wall);
    gate(k, mx, (gz0, gz1), 2.6, 1, 4.0);
    for z in gz0..=gz0 + 1 {
        for x in cx - 5..=cx + 5 {
            let q = x as f32 + 0.5 - mx;
            for y in 1..=(ogive(q, 5.4, 7.0)).round() as i32 {
                if q.abs() > 2.6 || y as f32 > ogive(q, 2.6, 4.0) {
                    k.put(x, y, z, if z == gz0 { AIR } else if rich { if (x + y) % 3 == 0 { GLAZE_ROSETTE } else { GLAZED_LAPIS } } else { ADOBE_WHITE });
                }
            }
        }
    }
    for x in cx - 7..=cx + 7 {
        for y in 1..=high {
            let e = (x - cx).abs();
            if (e == 7 || e == 6 || y >= high - 1) && y > 1 {
                k.put(x, y, gz0, if rich { if e == 6 && y % 2 == 0 { GLAZE_BEAST } else if y == high - 1 { HIERO } else { tile } } else if y == high - 1 { SANDSTONE_GLYPH } else { wall });
            }
        }
    }
    merlons(k, (cx - 7, gz0, cx + 7, gz1), high + 1, wall, if rich { GILT } else { wall });
    for x in [cx - 7, cx + 7] {
        k.lathe(v(x as f32 + 0.5, 0.0, gz0 as f32 + 1.5), 1, &Line::new(&[(1.9, 0.0), (1.6, 8.0), (1.3, 17.0)]), None, |p| if rich && (p.y as i32) % 5 == 3 { GLAZE_ROSETTE } else { wall });
        onion(k, v(x as f32 + 0.5, 17.0, gz0 as f32 + 1.5), 1.9, tile, false);
    }
    for x in [cx - 3, cx + 3] {
        k.put(x, 4, gz0 + 1, LANTERN);
    }
    // and out at the back
    gate(k, mx, (z1 - 1, z1 + 1), 2.0, 1, 3.0);
    k.sign(cx, 8, gz0 + 1, N);
    k.floor((cx - 2, 0, cx + 2, gz0), 0, |x, z| if (x + z) % 2 == 0 { SANDSTONE_BRICK } else { TILE_TERRACOTTA });
    k.entry(cx, 0);
    k.far([1, 0, z0], [w - 1, 9, z1 + 1], 0.0, wall, ADOBE_WHITE, false);
    k.far([cx - 7, 0, gz0], [cx + 8, 17, gz1 + 1], 0.0, tile, wall, false);
    k.far([cx - 4, 9, zm as i32 - 4], [cx + 5, 18, zm as i32 + 5], 0.6, tile, tile, false);
}

fn beehives(k: &mut Work) {
    // mud, and nothing else. When one has gone too soft they let it fall in, and build the next out of it
    k.sheet(18, 4);
    let (w, d) = (k.w, k.d);
    let (cx, cz) = (w / 2, 13);
    k.floor((1, 1, w - 2, d - 2), 0, |x, z| if (x * 5 + z * 3) % 7 == 0 { ADOBE } else { CRACKED_EARTH });
    // round a yard, each looking at it: middle, how wide, how high, and which way its door is
    let list = [(5, 7, 3.7f32, 9.4f32, E), (4, 14, 3.3, 7.8, E), (6, 21, 3.8, 10.2, E), (13, 22, 3.6, 8.8, N), (20, 21, 3.8, 9.8, W), (22, 14, 3.4, 8.2, W), (21, 7, 3.6, 9.0, W)];
    // the wall that joins them first, so that they are cut out of it
    for (a, b) in list.iter().zip(list.iter().skip(1)) {
        k.strut((a.0, 1, a.1), (b.0, 1, b.1), ADOBE);
        k.strut((a.0, 2, a.1), (b.0, 2, b.1), ADOBE);
        k.strut((a.0, 3, a.1), (b.0, 3, b.1), st(ADOBE, shape::SLAB));
    }
    let kinds = ["garret", "garret", "dorm", "garret", "garret", "store", "garret"];
    let turn = k.r.below(7);
    for (i, (x, z, r, h, dir)) in list.into_iter().enumerate() {
        let (fx, fz) = (x as f32 + 0.5, z as f32 + 0.5);
        let h = h + k.r.f32() * 1.4 - 0.7;
        let m = if (i + turn) % 3 == 0 { ADOBE_WHITE } else { ADOBE };
        let line = Line::new(&[(r, 0.0), (r * 0.98, 2.4), (r * 0.80, h * 0.5), (r * 0.46, h * 0.78), (0.7, h)]).bare();
        for y in -3..=0 {
            k.disc(x as f32, z as f32, r - 0.4, y, ADOBE);
        }
        k.carve(v(fx - r, 1.0, fz - r), v(fx + r, h, fz + r), |p| line.far((p.x - fx).hypot(p.z - fz), p.y - 1.0, false) < 0.0, |_| AIR);
        k.turned(fx - 0.5, 1, fz - 0.5, h as i32, m, |t| line.at(t * h) + 0.1);
        // the smoke goes out at the top; the poles are to climb it by after rain
        k.put(x, h.floor() as i32, z, st(m, shape::WALL));
        k.put(x, h.floor() as i32 + 1, z, AIR);
        k.smoke(x, h as i32 + 1, z);
        for y in [4, 6] {
            for (q, (dx, dz)) in DIR.into_iter().enumerate() {
                let e = line.at(y as f32 - 0.5).round() as i32;
                if e > 1 && (q + y as usize + i) % 2 == 0 {
                    k.soft(x + dx * (e + 1), y, z + dz * (e + 1), st(PALM_LOG, if dx == 0 { shape::BEAM_Z } else { shape::BEAM_X }));
                }
            }
        }
        let (dx, dz) = DIR[dir];
        for q in 2..=5 {
            for y in 1..=2 {
                k.put(x + dx * q, y, z + dz * q, AIR);
            }
            k.put(x + dx * q, 0, z + dz * q, CRACKED_EARTH);
        }
        k.door(x + dx * 3, 1, z + dz * 3, dir, DOOR_PLANK);
        k.soft(x + dx * 4, 3, z + dz * 4, st(PALM_LOG, if dx == 0 { shape::BEAM_X } else { shape::BEAM_Z }));
        let q = r as i32 - 1;
        k.room(kinds[(i + turn) % 7], (x - q, z - q, x + q, z + q), 1, 5);
        k.soft(x, 5, z, st(LANTERN, 1));
        if i % 2 == 0 {
            k.soft(x + dx * 4 + dz, 2, z + dz * 4 + dx, LANTERN);
        }
    }
    // the yard is where everybody lives
    k.lathe(v(cx as f32 - 1.5, 1.0, cz as f32 + 3.5), 1, &Line::new(&[(1.6, 0.0), (1.5, 1.0), (0.8, 2.0), (0.3, 2.4)]), None, |_| ADOBE);
    k.bench(ST_OVEN, cx - 2, 1, cz + 1, N);
    k.bench(ST_WHEEL, cx + 4, 1, cz - 3, W);
    k.prop(p::WELL, cx as f32 + 0.5, 1.0, cz as f32 - 2.0, 0.0);
    for (x, z) in [(cx + 2, cz + 1), (cx + 6, cz + 1), (cx + 2, cz + 5), (cx + 6, cz + 5)] {
        k.post(x, z, 1, 3, st(PALM_LOG, shape::THIN));
    }
    k.floor((cx + 2, cz + 1, cx + 6, cz + 5), 4, |_, _| st(REED_MAT, shape::CARPET));
    k.floor((cx + 3, cz + 2, cx + 5, cz + 4), 1, |_, _| st(CARPET_WEAVE, shape::CARPET));
    for (x, z) in [(3.0, 2.2), (5.6, 2.6), (3.2, 4.6)] {
        k.prop(p::CUSHION, cx as f32 + x, 1.1, cz as f32 + z, 0.0);
    }
    k.prop(p::LAUNDRY, cx as f32 - 4.0, 1.0, cz as f32 - 5.0, 0.3);
    for (x, z) in [(9, 5), (17, 5), (9, 18)] {
        k.put(x, 1, z, st(TILE_TERRACOTTA, shape::POST));
        k.put(x, 2, z, st(TILE_TERRACOTTA, shape::SLAB));
    }
    // the gate: two posts and a skull that was here before
    for x in [cx - 3, cx + 3] {
        k.fill((x, 1, 3), (x, 4, 3), ADOBE);
        k.strut((x, 1, 3), (if x < cx { 5 } else { 21 }, 1, 5), ADOBE);
        k.strut((x, 2, 3), (if x < cx { 5 } else { 21 }, 2, 5), st(ADOBE, shape::SLAB));
    }
    for x in cx - 4..=cx + 4 {
        k.put(x, 5, 3, st(PALM_LOG, shape::BEAM_X));
    }
    k.model(&[Lump::limb(v(cx as f32 + 0.5, 5.8, 2.9), v(cx as f32 + 0.5, 4.2, 2.6), 0.7, 0.4, BIO_BONE), Lump::limb(v(cx as f32 - 0.6, 6.2, 3.2), v(cx as f32 - 2.2, 7.8, 3.0), 0.45, 0.25, BIO_BONE), Lump::limb(v(cx as f32 + 1.6, 6.2, 3.2), v(cx as f32 + 3.2, 7.8, 3.0), 0.45, 0.25, BIO_BONE)], 0.2);
    k.entry(cx, 0);
    for (x, z, r, h, _) in list {
        let q = r as i32;
        k.far([x - q, 0, z - q], [x + q + 1, h as i32, z + q + 1], 0.8, ADOBE, ADOBE, false);
    }
}

/// A jar as high as a house, its foot at `at`: how wide, how high, what of, and the band round its belly.
fn jar(k: &mut Work, at: Vec3, r: f32, h: f32, m: Id, band: Id) {
    let line = Line::new(&[(r * 0.32, 0.0), (r * 0.78, h * 0.22), (r, h * 0.52), (r * 0.78, h * 0.78), (r * 0.42, h * 0.92), (r * 0.56, h)]).open();
    let b = (at.y + h * 0.5, at.y + h * 0.66);
    k.lathe(at, 1, &line, Some(0.9), move |p| if p.y > b.0 && p.y < b.1 { band } else { m });
}

fn beer_court(k: &mut Work) {
    // one jar to a table and a reed to a mouth. There is a sixth jar that nobody is given a reed for
    k.sheet(20, 4);
    let (w, d) = (k.w, k.d);
    let (cx, mx) = (w / 2, (w / 2) as f32 + 0.5);
    let rich = k.o.tier >= 2;
    let (wall, band) = (if rich { ADOBE_WHITE } else { ADOBE }, if rich { GLAZE_ROSETTE } else { SANDSTONE_GLYPH });
    let (x0, x1, z0, z1) = (1, w - 2, 4, d - 2);
    k.footing((x0, z0, x1, z1), 0, SANDSTONE);
    k.floor((x0, z0, x1, z1), 0, |x, z| if (x + z) % 2 == 0 { TILE_TERRACOTTA } else { SANDSTONE_BRICK });
    k.walls((x0, z0, x1, z1), 1, 3, wall);
    for x in x0..=x1 {
        for z in [z0, z1] {
            k.put(x, 4, z, st(wall, if (x - x0) % 3 == 1 { shape::CUBE } else { shape::SLAB }));
        }
    }
    // the way in is between two that broke
    for s in [-1, 1] {
        jar(k, v(mx + s as f32 * 4.0, 1.0, 3.0), 2.4, 6.4, TILE_TERRACOTTA, band);
        k.put(cx + s * 4, 7, 3, LAMP_WARM);
    }
    gate(k, mx, (z0, z0), 2.0, 1, 3.0);
    k.floor((cx - 1, 0, cx + 1, z0), 0, |_, _| SANDSTONE_BRICK);
    for x in cx - 4..=cx + 4 {
        k.soft(x, 6, z0, st(PALM_LOG, shape::BEAM_X));
    }
    k.sign(cx, 6, z0 - 1, N);
    // five round the yard, each with its circle of people and a straw for every one of them
    for (i, (x, z, r, h)) in [(5.5f32, 9.5f32, 2.7f32, 7.6f32), (21.5, 9.5, 2.7, 7.0), (5.5, 17.5, 2.6, 6.8), (21.5, 17.5, 2.8, 7.8), (13.5, 13.5, 3.1, 8.6)].into_iter().enumerate() {
        jar(k, v(x, 0.4, z), r, h, [TILE_TERRACOTTA, ADOBE, TILE_TERRACOTTA, RED_SANDSTONE, TILE_TERRACOTTA][i], if i % 2 == 0 { band } else { HIERO });
        k.put(x as i32, h as i32 - 1, z as i32, if i == 4 { SNOW } else { HAY });
        for (dx, dz) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            let (lip, seat) = (v(x + dx * r * 0.3, h + 0.6, z + dz * r * 0.3), v(x + dx * (r + 0.9), 2.4, z + dz * (r + 0.9)));
            let bend = v(lip.x + dx * 0.7, h + 1.6, lip.z + dz * 0.7);
            k.strut((lip.x as i32, lip.y as i32, lip.z as i32), (bend.x as i32, bend.y as i32, bend.z as i32), st(REED_MAT, shape::THIN));
            k.strut((bend.x as i32, bend.y as i32, bend.z as i32), (seat.x as i32, 3, seat.z as i32), st(REED_MAT, shape::THIN));
            k.prop(p::STOOL, seat.x + dx * 0.4, 1.0, seat.z + dz * 0.4, 0.0);
        }
    }
    // the paddle in the middle one, which somebody else is turning
    let mut stir: Vec<([i16; 3], State)> = (0..=4i16).map(|y| ([0, y, 0], st(DARK_OAK, shape::POST))).collect();
    stir.extend([-2i16, -1, 1, 2].map(|x| ([x, 0, 0], st(DARK_OAK, shape::BEAM_X))));
    k.mover(v(13.5, 8.9, 13.5), Motion::Spin { axis: 1, rate: 0.07 }, stir);
    // the house at the back that keeps them full
    let bz = z1 - 4;
    k.fill((x0, 1, bz), (x1, 5, z1), wall);
    k.fill((x0 + 1, 1, bz + 1), (x1 - 1, 4, z1 - 1), AIR);
    k.floor((x0, bz, x1, z1), 5, |x, z| if x == x0 || x == x1 || z == bz || z == z1 { band } else { wall });
    for q in [-8, 0, 8] {
        gate(k, mx + q as f32, (bz, bz), 1.6, 1, 2.0);
    }
    for (b, x) in [(ST_TAP, -2), (ST_TAP, 2), (ST_BREWER, -7), (ST_BREWER, 9), (ST_STOVE, 6)] {
        k.bench(b, cx + x, 1, if b == ST_TAP { bz } else { z1 - 1 }, N);
    }
    for (t, x) in [(p::BARREL, -10.0), (p::SACK, -4.4), (p::SACK, -3.6), (p::BARREL, 4.0), (p::BASKET, 10.6)] {
        k.prop(t, mx + x, 1.0, z1 as f32 - 0.5, 0.0);
    }
    k.place("brewhouse", (x0 + 1, bz + 1, x1 - 1, z1 - 1), 1);
    for x in [cx - 8, cx, cx + 8] {
        k.put(x, 4, bz + 2, st(LANTERN, 1));
    }
    // up on its roof the sixth, sealed, with a wall round it
    jar(k, v(mx + 8.0, 6.0, z1 as f32 - 1.5), 1.9, 5.6, BLACK_MARBLE, SKULLS);
    k.put(cx + 8, 11, z1 - 2, IRON);
    // cloth over the lot, in strips
    for (i, (a, b)) in [(2, 7), (9, 17), (19, 24)].into_iter().enumerate() {
        let c = [AWNING_OCHRE, AWNING_RED, AWNING_INDIGO][(i + k.o.seed as usize) % 3];
        awn(k, (a, 6, b, bz - 1), [10.0, 11.0, 10.0, 9.0], c);
        for (x, z) in [(a, 6), (b, 6), (a, bz - 1), (b, bz - 1)] {
            let top = (4..14).find(|y| !k.free(x, *y, z)).unwrap_or(9);
            k.post(x, z, 1, top - 1, st(PALM_LOG, shape::THIN));
        }
    }
    for (x, z) in [(3, 13), (23, 13), (9, 6), (17, 6)] {
        k.soft(x, 1, z, st(SANDSTONE_BRICK, shape::WALL));
        k.soft(x, 2, z, LANTERN);
    }
    k.bench(ST_STAGE, cx - 4, 1, 7, E);
    k.place("tavern", (x0 + 1, z0 + 1, x1 - 1, bz - 1), 1);
    k.entry(cx, 0);
    k.far([x0, 0, z0], [x1 + 1, 4, z1 + 1], 0.0, wall, TILE_TERRACOTTA, false);
    k.far([10, 0, 10], [17, 9, 17], 0.4, TILE_TERRACOTTA, band, false);
}

/// Birds going round over something, wings out, a few together: so far out, this many blocks up from where they turn.
fn birds(k: &mut Work, at: Vec3, list: &[(f32, i16, f32)], m: Id, tip: Id, rate: f32) {
    let mut b = vec![];
    for (r, y, share) in list {
        let a = share * std::f32::consts::TAU;
        let (x, z) = ((a.cos() * r).round() as i16, (a.sin() * r).round() as i16);
        // a body, and wings across the way it is going
        let out = if x.abs() > z.abs() { (x.signum(), 0) } else { (0, z.signum()) };
        b.push(([x, *y, z], st(m, shape::SLAB)));
        b.push(([x - out.1, *y, z + out.0], st(m, shape::SLAB)));
        for q in 1..=2i16 {
            for s in [-1, 1] {
                b.push(([x + out.0 * q * s, *y + (q == 2) as i16, z + out.1 * q * s], st(if q == 2 { tip } else { m }, shape::CARPET)));
            }
        }
    }
    b.sort_by_key(|e| e.0);
    b.dedup_by_key(|e| e.0);
    k.mover(at, Motion::Spin { axis: 1, rate }, b);
}

fn pigeons(k: &mut Work) {
    // nine thousand holes. They are kept for what they leave behind, like everybody
    k.sheet(34, 4);
    let (cx, cz) = (k.w / 2, 11);
    let (mx, mz) = (cx as f32 + 0.5, cz as f32 + 0.5);
    let rich = k.o.tier >= 2;
    let (wall, band) = (if k.o.tier == 0 { ADOBE } else { ADOBE_WHITE }, if rich { GLAZE_ROSETTE } else { TILE_TERRACOTTA });
    let high = 15;
    for y in -3..=0 {
        k.disc(cx as f32, cz as f32, 7.4, y, SANDSTONE);
    }
    let line = Line::new(&[(7.9, 0.0), (7.4, 5.0), (7.0, 10.0), (7.3, 13.0), (7.9, high as f32)]).bare();
    k.lathe(v(mx, 1.0, mz), 1, &line, Some(2.0), |p| if (12.0..13.0).contains(&p.y) || (4.0..5.0).contains(&p.y) { band } else if p.y > 14.6 { ADOBE_WHITE } else { wall });
    // inside, a hole for every pair of them, and a way winding up past every hole
    for y in 1..high {
        for a in 0..34 {
            let t = (a as f32 + (y % 2) as f32 * 0.5) / 34.0 * std::f32::consts::TAU;
            let r = line.at(y as f32 - 0.5) - 1.5;
            let (x, z) = ((mx + t.sin() * r).floor() as i32, (mz - t.cos() * r).floor() as i32);
            if (a + y) % 2 == 0 && k.c.is_solid(x, y, z) {
                let nest = k.r.chance(0.3);
                k.put(x, y, z, if nest { st(HAY, shape::SLAB) } else { AIR });
            }
        }
    }
    k.lathe(v(mx, 1.0, mz), 1, &Line::new(&[(1.6, 0.0), (1.4, high as f32 + 2.0)]), None, |p| if (p.y as i32 + p.x as i32 + p.z as i32) % 2 == 0 { TILE_TERRACOTTA } else { wall });
    k.spiral((cx as f32, cz as f32), (3.4, 5.0), (0, high), 7.5, 0.0, SANDSTONE_BRICK, st(SANDSTONE_BRICK, shape::SLAB_TOP), false);
    // the roof: a round walk, one turret large enough to stand in and four that are not
    for z in cz - 9..=cz + 9 {
        for x in cx - 9..=cx + 9 {
            let q = (x as f32 + 0.5 - mx).hypot(z as f32 + 0.5 - mz);
            if (q > 5.4 && q < 7.8) || q < 3.2 {
                k.soft(x, high, z, SANDSTONE_BRICK);
            }
            if q > 6.9 && q <= 8.2 {
                k.put(x, high + 1, z, if (x + z) % 2 == 0 { wall } else { st(wall, shape::SLAB) });
            }
        }
    }
    k.lathe(v(mx, high as f32 + 1.0, mz), 1, &Line::new(&[(3.0, 0.0), (2.8, 6.0)]).bare(), Some(1.0), |p| if (p.y as i32 + (p.x + p.z) as i32) % 2 == 0 { wall } else { TILE_TERRACOTTA });
    for a in 0..20 {
        let t = a as f32 / 20.0 * std::f32::consts::TAU;
        for y in (high + 4..=high + 6).filter(|y| (y + a) % 2 == 0) {
            k.put((mx + t.sin() * 2.5).floor() as i32, y, (mz - t.cos() * 2.5).floor() as i32, AIR);
        }
    }
    onion(k, v(mx, high as f32 + 7.0, mz), 3.3, if rich { TILE_TEAL } else { ADOBE_WHITE }, false);
    for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let at = v(mx + a * 4.7, high as f32 + 1.0, mz + b * 4.7);
        k.lathe(at, 1, &Line::new(&[(1.3, 0.0), (1.2, 4.0)]), None, |p| if (p.y as i32) % 2 == 0 { wall } else { TILE_TERRACOTTA });
        onion(k, at + Vec3::Y * 4.0, 1.6, ADOBE_WHITE, false);
    }
    // the door, and the keeper's work round the foot of the pillar
    k.gap((cx + 1, 1, cz - 8), S, 3, 3);
    k.gap((cx + 1, 1, cz - 7), S, 3, 3);
    k.gap((cx + 1, 1, cz - 6), S, 3, 3);
    k.door(cx, 1, cz - 7, N, DOOR_PLANK);
    for x in [cx - 1, cx + 1] {
        k.post(x, cz - 7, 1, 3, PALM_LOG);
    }
    k.put(cx, 3, cz - 7, PALM_LOG);
    k.put(cx, 4, cz - 8, LANTERN);
    for (x, z, f) in [(cx - 3, cz - 1, E), (cx + 3, cz + 1, W), (cx, cz + 3, N)] {
        k.put(x, 1, z, AIR);
        k.bench(ST_COOP, x, 1, z, f);
    }
    k.prop(p::SACK, mx - 2.6, 1.0, mz - 2.4, 0.0);
    k.prop(p::BASKET, mx + 2.6, 1.0, mz - 2.4, 0.0);
    for y in [4, 9, 14] {
        k.soft(cx + 2, y, cz - 2, st(LANTERN, 1));
    }
    k.place("coop", (cx - 5, cz - 5, cx + 5, cz + 5), 1);
    birds(k, v(mx, high as f32 + 6.0, mz), &[(8.0, 0, 0.0), (9.0, 2, 0.2), (7.4, 4, 0.37), (9.4, 1, 0.55), (8.0, 3, 0.78)], PLASTER_WHITE, STONE, 0.09);
    birds(k, v(mx, high as f32 + 12.0, mz), &[(5.0, 0, 0.1), (6.4, -2, 0.45), (5.6, 1, 0.8)], STONE_BRICK, PLASTER_WHITE, -0.12);
    for (x, z) in [(2, 3), (18, 4), (3, 18)] {
        k.prop(p::HAY_PILE, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.4);
    }
    k.floor((cx - 1, 0, cx + 1, cz - 8), 0, |x, z| if (x + z) % 3 == 0 { GRAVEL } else { SANDSTONE });
    k.focus(cx + 5, high + 1, cz, W);
    k.entry(cx, 0);
    k.storeys = 3;
    k.far([cx - 7, 0, cz - 7], [cx + 8, high + 2, cz + 8], 0.05, wall, band, false);
    k.far([cx - 3, high + 2, cz - 3], [cx + 4, high + 12, cz + 4], 0.5, wall, ADOBE_WHITE, false);
}

fn jackal(k: &mut Work) {
    // whoever is carried in, it turns its ears to. It has never been seen to turn them for anybody carried out
    k.sheet(34, 9);
    let (cx, mx) = (k.w / 2, (k.w / 2) as f32 + 0.5);
    let rich = k.o.tier >= 3;
    let (stone, trim, fur) = (SANDSTONE_BRICK, if rich { GOLD } else { SANDSTONE_GLYPH }, if k.o.tier == 0 { BASALT } else { BLACK_MARBLE });
    let (z0, z1, high) = (7, 34, 9);
    // the box it lies on: walls that lean, writing in bands, a lip that rolls out over them
    let half = |y: i32| 8.4 - y as f32 * 0.14;
    k.footing((cx - 8, z0, cx + 8, z1), 0, SANDSTONE);
    for y in 1..=high {
        let h = half(y);
        for z in z0..=z1 {
            for x in cx - 9..=cx + 9 {
                let a = (x as f32 + 0.5 - mx).abs();
                let e = (z as f32 + 0.5 - z0 as f32 - (8.4 - h)).min(z1 as f32 + 0.5 - (8.4 - h) - z as f32);
                if a > h || e < 0.0 {
                    continue;
                }
                let skin = a > h - 1.6 || e < 1.6;
                let q = if a > h - 1.6 { z } else { x - cx };
                k.put(x, y, z, if !skin { AIR } else if y == 1 { BLACK_MARBLE } else if y == high || q.rem_euclid(6) == 0 { stone } else if matches!(y, 3 | 6) { HIERO } else if rich && y == 5 { GILT } else { stone });
            }
        }
    }
    k.floor((cx - 6, z0 + 1, cx + 6, z1 - 1), 0, |x, z| if (x + z) % 2 == 0 { BLACK_MARBLE } else { SANDSTONE_BRICK });
    for z in z0 - 1..=z1 + 1 {
        for x in cx - 9..=cx + 9 {
            let e = (9 - (x - cx).abs()).min(z - z0 + 1).min(z1 + 1 - z);
            k.put(x, high + 1, z, if e == 0 { let up = if x == cx - 9 { E } else if x == cx + 9 { W } else if z < z0 { S } else { N }; st(trim, shape::STAIR_TOP + up as u16) } else { stone });
            k.put(x, high + 2, z, if e == 0 { trim } else if e == 1 { st(trim, shape::SLAB) } else { st(stone, shape::SLAB) });
        }
    }
    // poles to lift it by, if that should ever be necessary
    for s in [-1, 1] {
        for z in 2..k.d - 1 {
            k.put(cx + s * 9, 3, z, st(if rich { GILT } else { TEAK }, shape::BEAM_Z));
        }
        for z in [z0 + 5, z1 - 5] {
            k.put(cx + s * 9, 2, z, st(BRASS, shape::POST));
        }
        k.put(cx + s * 9, 3, 1, st(BRASS, shape::BEAM_Z));
    }
    // the dog, lying down, head up
    let y = high as f32 + 2.4;
    let mut dog = vec![
        Lump::limb(v(mx, y + 2.6, z1 as f32 - 6.0), v(mx, y + 3.2, z0 as f32 + 10.0), 2.5, 2.7, fur),
        Lump::limb(v(mx, y + 3.4, z0 as f32 + 9.6), v(mx, y + 8.0, z0 as f32 + 6.6), 2.5, 1.5, fur),
        Lump::egg(v(mx, y + 9.4, z0 as f32 + 5.6), v(1.9, 1.7, 2.2), fur),
        Lump::limb(v(mx, y + 9.2, z0 as f32 + 4.6), v(mx, y + 8.6, z0 as f32 + 0.6), 1.15, 0.6, fur),
    ];
    for s in [-1.0f32, 1.0] {
        dog.push(Lump::limb(v(mx + s * 1.8, y + 2.6, z0 as f32 + 10.0), v(mx + s * 2.0, y + 0.6, z0 as f32 + 6.0), 1.2, 0.95, fur));
        dog.push(Lump::limb(v(mx + s * 2.0, y + 0.6, z0 as f32 + 6.0), v(mx + s * 2.0, y + 0.4, z0 as f32 + 0.4), 0.95, 0.8, fur));
        dog.push(Lump::egg(v(mx + s * 2.3, y + 2.0, z1 as f32 - 6.2), v(1.7, 2.5, 3.4), fur));
        dog.push(Lump::limb(v(mx + s * 3.0, y + 0.6, z1 as f32 - 4.0), v(mx + s * 3.0, y + 0.5, z1 as f32 - 10.0), 0.95, 0.8, fur));
    }
    k.model(&dog, 1.1);
    // a collar, eyes, and ears that move by themselves
    k.sculpt(v(mx - 4.0, y + 4.0, z0 as f32 + 3.0), v(mx + 4.0, y + 9.0, z0 as f32 + 12.0), |p| { let q = p - v(mx, y + 6.0, z0 as f32 + 8.0); let a = q.y * 0.84 - q.z * 0.54; let r = (q - v(0.0, 0.84, -0.54) * a).length(); (r - 2.5).max(a.abs() - 0.75).max(1.4 - r) }, |p| if (p.y as i32 + p.x as i32) % 2 == 0 { GILT } else { PLASTER_RED });
    for s in [-1, 1] {
        let x = (mx + s as f32 * 1.4).floor() as i32;
        if let Some(z) = (z0..z0 + 8).find(|z| k.c.is_solid(x, (y + 9.6) as i32, *z)) {
            k.put(x, (y + 9.6) as i32, z, LAMP_WARM);
        }
        let ear = cast_model(&[Lump::limb(v(0.5, 0.3, 0.5), v(0.5 + s as f32 * 0.4, 5.4, 0.9), 0.95, 0.25, fur), Lump::limb(v(0.5, 0.6, 0.1), v(0.5 + s as f32 * 0.3, 3.8, 0.3), 0.6, 0.2, GILT)], 0.1);
        k.mover(v(mx + s as f32 * 1.35, y + 10.6, z0 as f32 + 6.4), Motion::Swing { axis: 1, far: 0.6, every: 9.0, late: if s > 0 { 0.0 } else { 0.18 } }, ear);
    }
    let tail: Vec<Lump> = lumps(&[(v(mx, y + 2.0, z1 as f32 - 3.4), 0.9), (v(mx, y + 0.9, z1 as f32 - 0.4), 0.8), (v(mx, y - 1.6, z1 as f32 + 1.7), 0.8), (v(mx, y - 6.0, z1 as f32 + 1.4), 0.9), (v(mx, 2.4, z1 as f32 + 1.6), 0.5)], fur).collect();
    k.model(&tail, 0.3);
    // the door, tall and narrow, between two painted slabs
    k.fill((cx - 3, 1, z0 - 1), (cx + 3, 8, z0 + 1), stone);
    for y in 1..=7 {
        for x in [cx - 2, cx + 2, cx - 3, cx + 3] {
            k.put(x, y, z0 - 1, if (x - cx).abs() == 3 { trim } else { HIERO });
        }
    }
    for x in cx - 3..=cx + 3 {
        k.put(x, 8, z0 - 1, trim);
        k.put(x, 9, z0 - 1, st(trim, shape::STAIR_TOP + S as u16));
        if (x - cx).abs() <= 1 {
            for z in z0 - 1..=z0 + 1 {
                for y in 1..=5 {
                    k.put(x, y, z, AIR);
                }
            }
            k.put(x, 7, z0 - 1, if x == cx { LAMP_WARM } else { GLAZED_LAPIS });
            k.put(x, 6, z0 - 1, trim);
        }
    }
    k.door(cx, 1, z0 + 1, N, DOOR_GILT);
    for x in [cx - 1, cx + 1] {
        for y in 1..=5 {
            k.put(x, y, z0 + 1, if y == 3 { HIERO } else { stone });
        }
    }
    for y in 3..=5 {
        k.put(cx, y, z0 + 1, stone);
    }
    for x in [cx - 4, cx + 4] {
        k.prop(p::BRAZIER, x as f32 + 0.5, 1.0, z0 as f32 - 2.4, 0.0);
    }
    k.sign(cx, 6, z0 - 2, N);
    k.floor((cx - 1, 0, cx + 1, z0), 0, |_, z| if z % 2 == 0 { SANDSTONE_BRICK } else { TILE_TERRACOTTA });
    // where they are made ready: three slabs, salt to dry them, linen to wrap them, a jar for each part
    let inner = 6;
    for (i, z) in [z0 + 5, z0 + 10, z0 + 15].into_iter().enumerate() {
        k.bench(ST_SURGERY, cx - 3, 1, z, E);
        k.fill((cx + 3, 1, z - 1), (cx + 4, 1, z + 1), SANDSTONE);
        k.put(cx + 3, 1, z, SALT_CRUST);
        k.put(cx + 4, 1, z, SALT_CRUST);
        k.prop(p::WOOL_BALE, cx as f32 + 5.4, 1.0, z as f32 + 2.5, 1.0);
        for q in 0..4 {
            k.put(cx - inner, 1, z - 1 + q % 3, st([MARBLE, SANDSTONE][i % 2], shape::POST));
            k.put(cx - inner, 2, z - 1 + q % 3, st(BLACK_MARBLE, shape::SLAB));
        }
        for x in [cx - 1, cx + 1] {
            k.column(x * 2 - cx, z + 2, 1, high, stone, trim);
        }
        k.hang(cx, high, z, 3, st(LANTERN, 1));
    }
    k.place("surgery", (cx - 6, z0 + 2, cx + 6, z0 + 17), 1);
    // behind them the one who writes down what the heart weighed
    for y in 1..=high {
        for x in cx - 6..=cx + 6 {
            if (x - cx).abs() > 1 || y > 4 {
                k.put(x, y, z1 - 8, if y == 5 { HIERO } else { stone });
            }
        }
    }
    k.bench(ST_ALTAR, cx, 1, z1 - 3, N);
    k.bench(ST_DESK, cx - 4, 1, z1 - 4, E);
    k.prop(p::SCALE, cx as f32 + 3.0, 1.0, z1 as f32 - 3.0, 0.0);
    k.prop(p::CANDLES, cx as f32 - 1.2, 1.0, z1 as f32 - 2.6, 0.0);
    k.prop(p::CANDLES, cx as f32 + 2.2, 1.0, z1 as f32 - 2.6, 0.0);
    k.hang(cx, high, z1 - 5, 3, st(LANTERN, 1));
    k.place("temple", (cx - 6, z1 - 7, cx + 6, z1 - 2), 1);
    // and under it those who are waiting for the river
    k.fill((cx - 6, -7, z0 + 4), (cx + 6, -1, z1 - 3), stone);
    k.fill((cx - 5, -6, z0 + 5), (cx + 5, -2, z1 - 4), AIR);
    k.floor((cx - 5, z0 + 5, cx + 5, z1 - 4), -7, |_, _| BLACK_MARBLE);
    k.floor((cx - 6, z0 + 4, cx + 6, z1 - 3), 0, |x, z| if (x + z) % 2 == 0 { BLACK_MARBLE } else { SANDSTONE_BRICK });
    k.flight((cx + 5, -6, z1 - 12), S, 7, 1, stone, KEEP);
    for z in z1 - 9..=z1 - 5 {
        k.put(cx + 4, 1, z, st(BARS, shape::PANE));
    }
    for i in 0..4 {
        for x in [cx - 4, cx + 1] {
            if x < cx || i < 2 {
                k.prop(p::COFFIN, x as f32 + 0.5, -6.0, (z0 + 7 + i * 4) as f32 + 0.5, 1.0);
                k.put(x, -2, z0 + 7 + i * 4, HIERO);
            }
        }
        k.put(cx - 1, -2, z0 + 7 + i * 4, st(LANTERN, 1));
    }
    k.place("crypt", (cx - 5, z0 + 5, cx + 5, z1 - 4), -6);
    k.entry(cx, 0);
    k.far([cx - 8, 0, z0], [cx + 9, high + 2, z1 + 1], 0.08, stone, trim, false);
    k.far([cx - 3, high + 2, z0 + 6], [cx + 4, high + 8, z1 - 2], 0.1, fur, fur, false);
    k.far([cx - 2, high + 6, z0], [cx + 3, high + 14, z0 + 9], 0.2, fur, fur, false);
}

fn silence(k: &mut Work) {
    // the birds know the hour better than the priests do. There is a door on the inside too, up by the rim, and
    // its sill is worn
    k.sheet(26, 12);
    let (cx, cz) = (k.w / 2, 17);
    let (mx, mz) = (cx as f32 + 0.5, cz as f32 + 0.5);
    let wall = if k.o.tier >= 2 { ADOBE_WHITE } else { ADOBE };
    let high = 11;
    for y in -10..=0 {
        k.disc(cx as f32, cz as f32, 14.0 - y as f32 * 0.2, y, SANDSTONE);
    }
    k.lathe(v(mx, 1.0, mz), 1, &Line::new(&[(14.0, 0.0), (13.4, 4.0), (13.0, high as f32)]).open().bare(), Some(1.8), |p| if (p.y as i32) == high { SANDSTONE_GLYPH } else { wall });
    // three rings of shallow beds inside it, falling toward a well in the middle
    let deck = 6;
    for y in 1..=deck {
        k.disc(cx as f32, cz as f32, 11.6, y, if y == deck { SANDSTONE_BRICK } else { SANDSTONE });
    }
    k.lathe(v(mx, 1.0, mz), 1, &Line::new(&[(14.0, 0.0), (13.4, 4.0), (13.0, high as f32)]).open().bare(), Some(1.8), |p| if (p.y as i32) == high { SANDSTONE_GLYPH } else { wall });
    for z in cz - 12..=cz + 12 {
        for x in cx - 12..=cx + 12 {
            let (dx, dz) = (x as f32 + 0.5 - mx, z as f32 + 0.5 - mz);
            let q = dx.hypot(dz);
            let t = (dx.atan2(-dz) / std::f32::consts::TAU).rem_euclid(1.0);
            if q > 11.4 {
                continue;
            }
            for (r0, r1, n) in [(8.6, 11.2, 18.0), (5.2, 7.8, 12.0)] {
                if q > r0 && q < r1 {
                    let f = (t * n).fract();
                    if f > 0.24 {
                        k.put(x, deck, z, st(if k.o.tier >= 3 { MARBLE } else { SANDSTONE }, shape::SLAB));
                    }
                }
            }
            if q < 2.7 {
                for y in -9..=deck {
                    k.put(x, y, z, if y < -7 { SKULLS } else { AIR });
                }
            } else if q < 3.7 {
                k.put(x, deck + 1, z, st(SANDSTONE_GLYPH, shape::SLAB));
            }
        }
    }
    for i in 0..9 {
        let a = i as f32 * 2.399 + k.r.f32();
        let r = if i % 3 == 0 { 9.8 } else { 6.6 };
        k.prop(p::BONE_PILE, mx + a.sin() * r, deck as f32 + 0.5, mz - a.cos() * r, a);
    }
    // the ramp: once round the outside, wide enough for two and what they carry
    let to = k.spiral((cx as f32, cz as f32), (14.4, 16.2), (0, deck), 10.0, 0.0, SANDSTONE_BRICK, SANDSTONE, true);
    let a = to * std::f32::consts::TAU;
    for q in 100..=160 {
        let r = q as f32 * 0.1;
        for e in [-0.06f32, 0.0, 0.06] {
            let (x, z) = ((mx + (a - 0.04 + e).sin() * r).floor() as i32, (mz - (a - 0.04 + e).cos() * r).floor() as i32);
            if r < 14.6 {
                k.put(x, deck, z, SANDSTONE_BRICK);
                for y in deck + 1..=deck + 3 {
                    k.put(x, y, z, AIR);
                }
            }
        }
    }
    // a hut for whoever stays with them, and what he needs
    let (hx, hz) = (4, 3);
    k.lathe(v(hx as f32 + 0.5, 1.0, hz as f32 + 0.5), 1, &Line::new(&[(3.2, 0.0), (3.0, 3.0), (1.8, 5.0), (0.0, 5.8)]).bare(), Some(1.0), |_| wall);
    k.disc(hx as f32, hz as f32, 2.4, 0, REED_MAT);
    for y in 1..=2 {
        for x in hx + 1..=hx + 4 {
            k.put(x, y, hz, AIR);
        }
    }
    k.door(hx + 3, 1, hz, E, DOOR_PLANK);
    k.prop(p::BED, hx as f32 - 0.2, 1.0, hz as f32 + 0.5, 0.0);
    k.prop(p::BROOM, hx as f32 + 1.8, 1.0, hz as f32 + 2.0, 0.0);
    k.put(hx, 4, hz, st(LANTERN, 1));
    k.place("monkcell", (hx - 1, hz - 1, hx + 1, hz + 1), 1);
    k.bench(ST_ALTAR, k.w - 6, 1, 4, W);
    k.prop(p::BRAZIER, k.w as f32 - 5.5, 1.0, 2.4, 0.0);
    k.prop(p::BENCH, k.w as f32 - 9.5, 1.0, 2.4, 2.0);
    k.place("shrine", (k.w - 9, 2, k.w - 5, 6), 1);
    for x in [cx - 3, cx + 3] {
        k.lathe(v(x as f32 + 0.5, 0.0, 1.5), 1, &Line::new(&[(0.9, 0.0), (0.7, 5.0)]), None, |_| wall);
        k.put(x, 6, 1, st(LAMP_WARM, shape::SLAB));
    }
    k.floor((cx - 1, 0, cx + 1, 3), 0, |_, _| SANDSTONE_BRICK);
    birds(k, v(mx, high as f32 + 6.0, mz), &[(9.0, 0, 0.0), (11.0, 2, 0.3), (8.0, 5, 0.62), (12.0, 1, 0.8)], BLACK_BRICK, BLACK_BRICK, 0.035);
    birds(k, v(mx, high as f32 + 11.0, mz), &[(6.0, 0, 0.2), (7.5, 2, 0.7)], BLACK_BRICK, BLACK_BRICK, -0.05);
    for (x, y, z) in [(cx - 13, high + 1, cz), (cx + 9, high + 1, cz - 9)] {
        // and two who have eaten
        k.soft(x, y, z, st(BLACK_BRICK, shape::POST));
        k.soft(x, y + 1, z, st(BONE_BRICK, shape::SLAB));
    }
    k.focus(cx, 1, 2, S);
    k.entry(cx, 0);
    k.far([cx - 13, 0, cz - 13], [cx + 14, high, cz + 14], 0.05, wall, SANDSTONE, false);
}

fn barge(k: &mut Work) {
    // it stands in the middle of the town, on painted water, and is rowed all night. In the morning it is
    // where it was, and somebody has been taken over
    k.sheet(26, 5);
    let (w, d) = (k.w, k.d);
    let (cx, mx, mz) = (w / 2, w as f32 * 0.5, 11.5f32);
    let cz = mz as i32;
    let rich = k.o.tier >= 3;
    let (planks, gold) = (if rich { GILT } else { TEAK }, if k.o.tier >= 2 { GILT } else { SIDING_YELLOW });
    k.floor((0, 2, w - 1, d - 2), 0, |x, z| if x < 2 || x > w - 3 || !(4..d - 3).contains(&z) { SANDSTONE_BRICK } else { SANDSTONE });
    for z in 4..d - 3 {
        for x in 2..w - 2 {
            let rim = x == 2 || x == w - 3 || z == 4 || z == d - 4;
            k.put(x, 0, z, if rim { st(SANDSTONE_GLYPH, 0) } else { AIR });
            k.put(x, -1, z, if rim { SANDSTONE } else if (x + z * 2) % 7 < 3 { BLUE_BRICK } else { GLAZED_LAPIS });
        }
    }
    // the hull is a slice of the moon
    let along = 17.5f32;
    let rise = |x: f32| 3.0 + 9.0 * (x.abs() / along).powf(3.0);
    let shape_of = |p: Vec3| {
        let x = p.x - mx;
        let t = (x / along).clamp(-1.0, 1.0);
        let (b, h) = (3.9 * (1.0 - t * t).max(0.0).powf(0.55) + 0.55, 3.4 * (1.0 - 0.72 * t * t));
        let q = (((p.z - mz) / b).powi(2) + ((p.y - rise(x)) / h).powi(2)).sqrt();
        ((q - 1.0) * b.min(h) * 0.9).max(p.y - rise(x) - 0.6).max((x.abs() - along) * 0.9)
    };
    k.sculpt(v(0.0, -1.0, 4.0), v(w as f32, 16.0, 19.0), shape_of, |p| if p.y > rise(p.x - mx) - 0.7 { gold } else if (p.x as i32) % 6 == 0 { gold } else { planks });
    for s in [-1.0f32, 1.0] {
        // a stem at either end that opens into a flower and looks back
        let e = v(mx + s * along, rise(along) - 0.6, mz);
        let stem: Vec<Lump> = lumps(&[(e, 0.95), (e + v(s * 1.4, 3.4, 0.0), 0.85), (e + v(s * 0.8, 6.8, 0.0), 0.8), (e + v(-s * 1.2, 8.6, 0.0), 0.8)], gold).collect();
        k.model(&stem, 0.3);
        let f = e + v(-s * 2.2, 8.8, 0.0);
        k.model(&[Lump::limb(f, f + v(-s * 1.8, -0.2, 0.0), 0.9, 1.7, GLAZED_LAPIS), Lump::limb(f + v(-s * 1.6, -0.2, 0.0), f + v(-s * 2.4, -0.3, 0.0), 1.1, 0.7, LAMP_WARM)], 0.2);
    }
    // a deck to stand on, and up to it from the street
    let y = 4;
    for x in cx - 10..=cx + 10 {
        for z in cz - 3..=cz + 3 {
            if shape_of(v(x as f32 + 0.5, 3.0, z as f32 + 0.5)) < 0.3 {
                k.put(x, y, z, if (x + z) % 5 == 0 { TEAK } else { CHERRY });
                for h in 1..=4 {
                    k.put(x, y + h, z, AIR);
                }
            }
        }
    }
    let door = cx - 1;
    k.flight((door + 2, 1, 4), S, 4, 3, SANDSTONE_BRICK, SANDSTONE);
    for x in door..=door + 2 {
        k.put(x, y, 8, SANDSTONE_BRICK);
        k.put(x, y + 1, 8, AIR);
        k.put(x, y + 2, 8, AIR);
        for z in 5..=7 {
            k.put(x, 0, z, SANDSTONE);
        }
        k.floor((x, 0, x, 3), 0, |_, _| SANDSTONE_BRICK);
    }
    for x in [door - 1, door + 3] {
        k.lathe(v(x as f32 + 0.5, 1.0, 3.5), 1, &Line::new(&[(0.9, 0.0), (0.6, 6.0), (0.0, 7.0)]), None, |p| if p.y > 6.6 { GILT } else { HIERO });
    }
    // the house on it, with somebody in it who is not in a hurry
    let (x0, x1, z0, z1) = (cx + 3, cx + 9, cz - 2, cz + 2);
    for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1), (cx + 6, z0), (cx + 6, z1)] {
        k.column(x, z, y + 1, y + 5, if rich { CAPITAL_GOLD } else { PALM_LOG }, gold);
    }
    for z in z0 - 1..=z1 + 1 {
        for x in x0 - 1..=x1 + 1 {
            let e = (x - x0 + 1).min(x1 + 1 - x).min(z - z0 + 1).min(z1 + 1 - z);
            k.put(x, y + 6, z, if e == 0 { st(gold, shape::STAIR_TOP + if x == x0 - 1 { E } else if x == x1 + 1 { W } else if z < z0 { S } else { N } as u16) } else { GLAZED_LAPIS });
            if e == 0 {
                k.put(x, y + 7, z, st(gold, shape::SLAB));
            }
        }
    }
    k.sculpt(v(x0 as f32, y as f32 + 9.0, mz - 3.0), v(x1 as f32 + 1.0, y as f32 + 15.0, mz + 4.0), |p| ((p.x - cx as f32 - 6.5).hypot(p.y - y as f32 - 10.2) - 2.6).max((p.z - mz - 0.5).abs() - 0.6), |_| LAMP_WARM);
    for x in x0 + 1..x1 {
        for h in 1..=5 {
            k.put(x, y + h, z1, if h == 3 { HIERO } else { st(MASHRAB, 0) });
        }
    }
    k.put(cx + 6, y + 1, cz + 1, AIR);
    k.bench(ST_ALTAR, x1 - 1, y + 1, cz, W);
    k.prop(p::COFFIN, cx as f32 + 5.6, y as f32 + 1.0, mz + 0.4, 1.0);
    k.prop(p::CANDLES, x0 as f32 + 1.2, y as f32 + 1.0, z1 as f32 - 0.4, 0.0);
    k.put(cx + 6, y + 5, cz, st(LANTERN, 1));
    k.place("shrine", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), y + 1);
    // a mast with the sail tied up, a bench for the living, and the one who steers
    k.post(cx - 5, cz, y + 1, y + 13, TEAK);
    for x in cx - 10..=cx {
        k.put(x, y + 12, cz, st(TEAK, shape::BEAM_X));
        k.put(x, y + 11, cz, st(if x % 3 == 0 { TEAK } else { SAILCLOTH }, if x % 3 == 0 { shape::BEAM_X } else { shape::CUBE }));
    }
    k.put(cx - 5, y + 14, cz, st(GILT, shape::POST));
    k.prop(p::BENCH, cx as f32 - 7.5, y as f32 + 1.0, mz + 1.6, 0.0);
    k.prop(p::BRAZIER, cx as f32 - 2.4, y as f32 + 1.0, mz + 1.8, 0.0);
    let ferry = v(cx as f32 - 9.0, y as f32 + 1.0, mz);
    k.model(&[Lump::limb(ferry + v(0.0, 0.0, 0.5), ferry + v(0.0, 2.6, 0.5), 0.9, 0.6, BLACK_MARBLE), Lump::egg(ferry + v(0.0, 3.6, 0.5), v(0.7, 0.8, 0.7), BIO_BONE)], 0.2);
    // six oars to a side, all together, all night
    for i in 0..6 {
        let x = mx - 8.6 + i as f32 * 3.4;
        for s in [-1.0f32, 1.0] {
            let oar = (0..=6i16).map(|q| ([0, -(q * 2 / 3), q * s as i16], st(if q > 4 { gold } else { TEAK }, if q > 4 { shape::PLATE + E as u16 } else { shape::BEAM_Z }))).collect();
            k.mover(v(x, 4.5, mz + s * 3.6), Motion::Swing { axis: 1, far: 0.36, every: 5.0, late: 0.0 }, oar);
        }
    }
    k.sign(door + 1, 5, 2, N);
    for x in [4, w - 5] {
        k.soft(x, 1, 2, st(SANDSTONE_BRICK, shape::WALL));
        k.soft(x, 2, 2, LANTERN);
    }
    k.entry(door + 1, 0);
    k.far([cx - 12, 0, cz - 3], [cx + 13, 5, cz + 4], 0.0, planks, gold, false);
    for s in [0, 1] {
        let a = if s == 0 { 1 } else { cx + 12 };
        k.far([a, 5, cz - 1], [a + 6, 20, cz + 2], 0.4, gold, gold, false);
    }
}

fn ice_dome(k: &mut Work) {
    // ice in a country that has never seen any. The oldest of it is at the bottom, and is not to be sold
    k.sheet(26, 11);
    let (w, d) = (k.w, k.d);
    let (cx, mx, cz, mz) = (w / 2, (w / 2) as f32 + 0.5, 18, 18.5f32);
    let wall = if k.o.tier >= 2 { ADOBE_WHITE } else { ADOBE };
    k.floor((0, 1, w - 1, d - 1), 0, |x, z| if (x * 3 + z * 5) % 8 == 0 { SAND } else { CRACKED_EARTH });
    // the long wall that keeps the sun off, and the shallow beds in its shade where a cold night does the work
    for x in 0..w {
        let up = 6 + (x == 0 || x == w - 1) as i32;
        for y in 1..=up {
            k.put(x, y, 7, wall);
            if x % 5 == 2 && y < up {
                k.put(x, y, 8, if y == up - 1 { st(wall, shape::STAIR + N as u16) } else { wall });
            }
        }
        k.put(x, up + 1, 7, st(wall, if x % 2 == 0 { shape::CUBE } else { shape::SLAB }));
    }
    for i in 0..3 {
        let x0 = 1 + i * 8;
        for z in 2..=5 {
            for x in x0..=x0 + 6 {
                let rim = x == x0 || x == x0 + 6 || z == 2 || z == 5;
                if i == 1 && (x - cx).abs() <= 1 {
                    continue;
                }
                k.put(x, 0, z, if rim { wall } else if (x + z + i) % 5 == 0 { WATER } else { ICE });
                k.put(x, -1, z, wall);
            }
        }
    }
    for y in 1..=4 {
        for x in cx - 1..=cx + 1 {
            k.put(x, y, 7, AIR);
        }
    }
    k.floor((cx - 1, 0, cx + 1, 9), 0, |_, _| SANDSTONE);
    k.fill((cx - 2, 5, 7), (cx + 2, 8, 7), wall);
    onion(k, v(mx, 9.0, 7.5), 1.8, wall, false);
    // the dome, in rings, each a man's height and each a year's work
    let rad = |y: f32| 10.2 * (1.0 - (y / 19.0)).max(0.0).powf(0.72);
    k.fill((cx - 10, -10, cz - 9), (cx + 10, -1, d - 1), SANDSTONE);
    for y in 0..=18 {
        let step = (y / 2 * 2) as f32;
        k.ring(cx as f32, cz as f32, (rad(step) - 1.9).max(0.0), rad(step), y + 1, wall);
        k.disc(cx as f32, cz as f32, (rad(step) - 1.9).max(0.0), y + 1, AIR);
        if y % 2 == 1 {
            k.ring(cx as f32, cz as f32, rad(step + 2.0), rad(step), y + 1, st(wall, shape::SLAB));
        }
    }
    k.put(cx, 19, cz, AIR);
    k.put(cx, 20, cz, st(wall, shape::WALL));
    // down into it, round the wall, past last year's and the year's before
    let deep = -8;
    for y in deep..=0 {
        k.disc(cx as f32, cz as f32, 7.6, y, if y == deep { SANDSTONE_BRICK } else { AIR });
    }
    k.spiral((cx as f32, cz as f32), (5.6, 7.4), (deep, 0), 9.6, 1.0 - 8.0 / 9.6, SANDSTONE_BRICK, SANDSTONE, true);
    for (y, r, m) in [(deep + 1, 4.4, GLACIER), (deep + 2, 4.0, PACKED_ICE), (deep + 3, 3.4, PACKED_ICE), (deep + 4, 2.6, ICE), (deep + 5, 1.6, ICE)] {
        k.disc(cx as f32, cz as f32, r, y, m);
    }
    k.lathe(v(mx + 0.4, deep as f32 + 1.0, mz - 3.2), 1, &Line::new(&[(1.7, 0.0), (1.6, 3.6), (1.0, 4.6)]), None, |_| ICE);
    // somebody is in the big one, standing, with a hand up
    let who = v(mx + 0.4, deep as f32 + 1.2, mz - 3.2);
    k.model(&[Lump::limb(who, who + v(0.0, 2.0, 0.0), 0.5, 0.45, BIO_HIDE), Lump::egg(who + v(0.0, 2.9, 0.0), v(0.5, 0.55, 0.5), BIO_HIDE)], 0.0);
    // the door, and those who cut, carry, weigh and sell
    for z in cz - 11..=cz - 6 {
        for y in 1..=3 {
            for x in cx - 1..=cx + 1 {
                k.put(x, y, z, AIR);
            }
        }
        k.floor((cx - 1, z, cx + 1, z), 0, |_, _| SANDSTONE);
    }
    for (x, m) in [(cx - 2, PALM_LOG), (cx + 2, PALM_LOG)] {
        k.post(x, cz - 10, 1, 3, m);
    }
    for x in cx - 2..=cx + 2 {
        k.put(x, 4, cz - 10, PALM_LOG);
        k.put(x, 5, cz - 10, st(wall, shape::SLAB));
    }
    k.put(cx + 1, 3, cz - 10, st(LANTERN, 1));
    k.put(cx, 9, cz, st(LANTERN, 1));
    for y in 10..19 {
        k.put(cx, y, cz, CHAIN);
    }
    k.bench(ST_STALL, 4, 1, 10, N);
    k.bench(ST_WORKBENCH, w - 5, 1, 10, N);
    for (x, z) in [(2, 10), (3, 11), (2, 12)] {
        k.put(x, 1, z, PACKED_ICE);
    }
    k.prop(p::SCALE, 5.5, 1.0, 11.4, 0.0);
    k.prop(p::SACK, w as f32 - 2.6, 1.0, 11.0, 0.0);
    k.prop(p::CART, w as f32 - 4.0, 1.0, 13.6, 1.2);
    for (x, z) in [(1, 9), (7, 9), (1, 13), (7, 13)] {
        k.post(x, z, 1, 3, st(PALM_LOG, shape::THIN));
    }
    k.floor((1, 9, 7, 13), 4, |_, _| st(REED_MAT, shape::CARPET));
    // a block on its way up by rope, dripping
    k.mover(v(mx, -4.5, mz), Motion::Slide { axis: 1, far: 7.0, every: 44.0, rest: 0.2, late: 0.0 }, vec![([0, 0, 0], PACKED_ICE), ([0, 1, 0], st(IRON, shape::BEAM_X)), ([0, 2, 0], CHAIN), ([0, 3, 0], CHAIN)]);
    k.place("granary", (cx - 5, cz - 5, cx + 5, cz + 5), deep + 1);
    k.place("market", (1, 9, 7, 13), 1);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 10, 0, cz - 10], [cx + 11, 19, (cz + 11).min(d)], 0.92, wall, wall, false);
    k.far([0, 0, 7], [w, 7, 8], 0.0, wall, wall, false);
}

fn winds(k: &mut Work) {
    // nine hundred small windows, so that everybody in it can see the street and nobody can say who was looking
    let levels = if k.o.tier >= 3 { 5 } else { 4 };
    k.sheet(levels * 5 + 14, 4);
    let (cx, mx) = (k.w / 2, (k.w / 2) as f32 + 0.5);
    let (z0, z1) = (5, k.d - 2);
    let stone = [ASHLAR_ROSE, ASHLAR_ROSE, RED_SANDSTONE, ASHLAR_ROSE, SANDSTONE_BRICK][k.r.below(5)];
    let white = if k.o.tier >= 4 { MARBLE } else { ADOBE_WHITE };
    let half = |f: i32| [13, 13, 11, 8, 4, 0][(f + (5 - levels) * (f > 1) as i32).clamp(0, 5) as usize];
    k.footing((cx - 13, z0, cx + 13, z1), 0, SANDSTONE);
    k.floor((cx - 13, 0, cx + 13, z0), 0, |x, z| if (x + z) % 2 == 0 { SANDSTONE_BRICK } else { TILE_TERRACOTTA });
    let shaft = z1 - 3; // the wall before the stairs
    for f in 0..levels {
        let (y, h) = (f * 5, half(f));
        let below = if f > 0 { half(f - 1) } else { h };
        // (the stairs keep their width all the way up)
        for z in z0..=z1 {
            for x in cx - below..=cx + below {
                let a = (x - cx).abs();
                let inside = a <= h || z >= shaft && a <= 4;
                k.put(x, y, z, if inside { if f == 0 { TILE_STAR } else { TILE_TERRACOTTA } } else if (x + z) % 2 == 0 { SANDSTONE_BRICK } else { stone });
                if !inside {
                    // a terrace where the house steps back
                    if a == below || z == z0 || z == z1 {
                        k.put(x, y + 1, z, if (x + z) % 2 == 0 { white } else { st(white, shape::SLAB) });
                    }
                    continue;
                }
                let e = if z >= shaft && a <= 4 && h < 4 { 4 } else { h.max(if z >= shaft { 4 } else { 0 }) };
                for q in 1..=5 {
                    let wall = a == e || z == z0 || z == z1 || z == shaft || (z >= shaft && a == 4);
                    k.put(x, y + q, z, if wall { if q == 5 { white } else { stone } } else { AIR });
                }
            }
        }
        // on the street side a room in the air for every four steps, screened, with a hood
        for c in (-12..=12i32).step_by(4) {
            if c.abs() + 1 > h {
                continue;
            }
            let door = f == 0 && c == 0;
            for a in -1..=1i32 {
                let x = cx + c + a;
                for q in 0..=4 {
                    let front = if door { AIR } else if q == 0 { white } else if q == 1 { if a == 0 { white } else { stone } } else if q == 4 { white } else { MASHRAB };
                    if door && q > 3 {
                        k.put(x, y + q, z0 - 1, white);
                        continue;
                    }
                    if !door || q > 0 {
                        k.put(x, y + q, z0 - 1, if f == 0 && !door && q == 0 { white } else { front });
                    }
                    if q > 0 && q < 4 {
                        k.put(x, y + q, z0, if door { AIR } else if q == 1 && !door { st(white, shape::SLAB) } else { AIR });
                    }
                }
                k.put(x, y + 5, z0 - 1, st(white, shape::SLAB));
                k.put(x, y + 5, z0 - 2, st(white, shape::STAIR + S as u16));
                if f > 0 {
                    k.soft(x, y - 1, z0 - 1, st(white, shape::STAIR_TOP + S as u16));
                }
            }
            for a in [-2, 2] {
                for q in 0..=4 {
                    k.soft(cx + c + a, y + q, z0 - 1, st(white, shape::PANEL + S as u16));
                }
            }
            if !door {
                k.prop(p::CUSHION, mx + c as f32, y as f32 + 1.5, z0 as f32 + 0.5, 0.0);
                k.put(cx + c, y + 3, z0, st(LANTERN, 1));
            }
            // where there is sky above it, a dome no larger than a hat
            if c.abs() + 1 > half(f + 1) {
                onion(k, v(mx + c as f32, y as f32 + 6.0, z0 as f32), 1.7, white, false);
            }
        }
        // behind: a passage, and as many homes as fit
        let pz = shaft - 3;
        for x in cx - h + 1..cx + h {
            for q in 1..=4 {
                k.put(x, y + q, pz, PLASTER_CREAM);
            }
        }
        let rooms: &[(i32, i32)] = match h { 13 if f == 0 => &[(-12, -4), (4, 12)], 13 => &[(-12, -5), (-3, 3), (5, 12)], 11 => &[(-10, -4), (-2, 2), (4, 10)], 8 => &[(-7, -1), (1, 7)], _ => &[] };
        let mut last = -h;
        for (n, (a, b)) in rooms.iter().enumerate() {
            for x in [cx + a - 1, cx + b + 1] {
                for z in z0 + 1..pz {
                    for q in 1..=4 {
                        if x > cx + last {
                            k.put(x, y + q, z, PLASTER_CREAM);
                        }
                    }
                }
            }
            last = *b;
            k.door(cx + (a + b) / 2, y + 1, pz, S, DOOR_BLUE);
            k.room(if h == 8 && n == 1 { "study" } else { "flat" }, (cx + a, z0 + 1, cx + b, pz - 1), y + 1, y + 5);
        }
        if f == 0 {
            k.gap((cx + 1, 1, pz), S, 3, 3);
            k.bench(ST_DESK, cx - 2, 1, z0 + 3, E);
            k.prop(p::POT_PLANT, mx + 2.4, 1.0, z0 as f32 + 3.4, 0.0);
            k.put(cx, 4, z0 + 3, st(LANTERN, 1));
            k.place("lobby", (cx - 2, z0 + 1, cx + 2, pz - 1), 1);
        } else if h == 4 {
            k.gap((cx + 1, y + 1, pz), S, 3, 3);
            k.room("lounge", (cx - 3, z0 + 1, cx + 3, pz - 1), y + 1, y + 5);
        }
        for x in [cx - h / 2, cx + h / 2] {
            k.put(x, y + 4, pz + 1, st(LANTERN, 1));
        }
        // through to the stair, at whichever end it lands on this floor
        let x = if f == 0 || f % 2 == 0 { cx - 3 } else { cx + 3 };
        for q in 1..=3 {
            k.put(x, y + q, shaft, AIR);
        }
    }
    let top = levels * 5;
    for z in z0..=z1 {
        for x in cx - 4..=cx + 4 {
            let h = half(levels - 1).max(4);
            if (x - cx).abs() <= h {
                k.put(x, top, z, white);
            }
        }
    }
    k.switchback((cx - 3, z1 - 2), E, 5, 0, (levels - 1) * 5, SANDSTONE_BRICK, AIR);
    k.fill((cx - 4, top - 1, z1 - 2), (cx - 4, top - 1, z1 - 1), stone);
    // the crest: three domes, and what the wind has to say
    for (c, r) in [(-3.0f32, 1.8f32), (3.0, 1.8), (0.0, 2.8)] {
        onion(k, v(mx + c, top as f32 + 1.0, z0 as f32 + 3.0), r, if k.o.tier >= 4 { ROOF_GOLD } else { white }, false);
    }
    for (i, x) in [-12, -8, 8, 12].into_iter().enumerate() {
        let f = (0..levels).rev().find(|f| half(*f) > (x as i32).abs()).unwrap_or(0);
        let at = v(mx + x as f32, f as f32 * 5.0 + 11.5, z0 as f32 + 0.5);
        let b = [(1i16, 0i16), (0, 1), (-1, 0), (0, -1)].iter().flat_map(|(a, c)| [([*a, *c, 0], st([AWNING_RED, AWNING_OCHRE][i % 2], shape::PLATE + N as u16)), ([a * 2, c * 2, 0], st(GILT, shape::PLATE + N as u16))]).chain([([0, 0, 0], BRASS)]).collect();
        k.mover(at, Motion::Wind { axis: 2, rate: 0.3 + i as f32 * 0.07 }, b);
        k.post(cx + x, z0 + 1, f * 5 + 6, f * 5 + 11, st(BRASS, shape::THIN));
    }
    for x in [cx - 2, cx + 2] {
        k.put(x, 3, z0 - 2, LANTERN);
    }
    k.sign(cx, 4, z0 - 2, N);
    k.entry(cx, 0);
    k.storeys = levels;
    for f in 0..levels {
        let h = half(f);
        k.far([cx - h, f * 5, z0 - 1], [cx + h + 1, f * 5 + 5, z1 + 1], 0.0, stone, white, true);
    }
}

fn instruments(k: &mut Work) {
    // each of them measures something in the sky, but for one, and that one is never wrong
    k.sheet(32, 9);
    let (w, d) = (k.w, k.d);
    let (cx, mx) = (w / 2, (w / 2) as f32 + 0.5);
    let (stone, line) = (if k.o.tier >= 4 { MARBLE_BRICK } else { SANDSTONE_BRICK }, if k.o.tier >= 3 { GILT } else { RED_SANDSTONE });
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x - cx) % 6 == 0 || z % 6 == 0 { TILE_TERRACOTTA } else { SANDSTONE_BRICK });
    for z in 1..d {
        for x in 0..w {
            if (x == 0 || x == w - 1 || z == d - 1 || z == 1) && (x - cx).abs() > 2 {
                k.put(x, 1, z, RED_SANDSTONE);
                k.put(x, 2, z, st(RED_SANDSTONE, if (x + z) % 3 == 0 { shape::CUBE } else { shape::SLAB }));
            }
        }
    }
    // the stair that is the hand of a clock: one climbs it to stand in the sun's way
    let (g0, high) = (8, 19);
    for i in 0..high {
        let z = g0 + i;
        for a in -1..=1i32 {
            let top = i + 1;
            for y in 1..top {
                k.put(cx + a, y, z, if a != 0 && y + 1 == top { line } else { RED_SANDSTONE });
            }
            if a == 0 {
                k.put(cx, top, z, st(stone, shape::STAIR + S as u16));
                for y in 1..=3 {
                    k.put(cx, top + y, z, AIR);
                }
            } else {
                k.put(cx + a, top, z, line);
                k.put(cx + a, top + 1, z, st(stone, shape::STAIR + S as u16));
            }
        }
    }
    let back = g0 + high;
    for y in 1..=high {
        for z in back..=back + 4 {
            for x in cx - 2..=cx + 2 {
                k.put(x, y, z, if y == high { stone } else { RED_SANDSTONE });
            }
        }
    }
    for (z, s) in [(back - 8, 4.0), (back + 2, 6.0), (back - 3, 7.0)] {
        // cut through, so that it does not fall on somebody
        for x in cx - 2..=cx + 2 {
            for q in -1..=1i32 {
                for y in 1..=(ogive(q as f32, 1.6, s)) as i32 {
                    if y < z - g0 - 1 {
                        k.put(x, y, z + q, AIR);
                    }
                }
            }
        }
    }
    for (a, b) in [(-2, 0), (2, 0), (-2, 4), (2, 4)] {
        k.column(cx + a, back + b, high + 1, high + 4, stone, line);
    }
    k.floor((cx - 2, back, cx + 2, back + 4), high + 5, |_, _| stone);
    onion(k, v(mx, high as f32 + 6.0, back as f32 + 2.5), 2.6, if k.o.tier >= 3 { TILE_TEAL } else { ADOBE_WHITE }, false);
    k.put(cx, high + 4, back + 2, st(LANTERN, 1));
    for x in cx - 2..=cx + 2 {
        k.soft(x, high + 1, back + 4, BALUSTER);
    }
    for z in back + 1..back + 4 {
        for x in [cx - 2, cx + 2] {
            k.soft(x, high + 1, z, BALUSTER);
        }
    }
    k.prop(p::TELESCOPE, mx, high as f32 + 1.0, back as f32 + 2.8, 2.0);
    // the two arms its shadow falls on, a quarter of a circle each
    let mid = v(mx, 13.0, 19.5);
    for s in [-1.0f32, 1.0] {
        k.sculpt(v(0.0, 0.0, 17.0), v(w as f32, 16.0, 22.0), |p| { let (a, b) = ((p.x - mid.x) * s, mid.y - p.y); let q = a.hypot(b); (q - 12.4).max(11.0 - q).max((p.z - mid.z).abs() - 1.6).max(1.6 - a).max(-b - 0.4) }, |p| { let t = ((mid.y - p.y).atan2((p.x - mid.x).abs()) / std::f32::consts::FRAC_PI_2 * 12.0).rem_euclid(1.0); if (p.x - mid.x).hypot(p.y - mid.y) < 11.6 && t < 0.3 { line } else { MARBLE } });
        for i in 0..3 {
            let x = (mx + s * (8.0 + i as f32 * 1.6)) as i32;
            if let Some(top) = (1..14).find(|y| !k.free(x, *y, 19)) {
                k.fill((x, 1, 18), (x, top - 1, 20), RED_SANDSTONE);
            }
        }
    }
    // the sky as a cage of rings, going round as it does
    let sphere = v(8.5, 8.0, 9.5);
    k.lathe(v(8.5, 1.0, 9.5), 1, &Line::new(&[(2.4, 0.0), (1.6, 0.8), (0.8, 1.6), (0.9, 2.6)]), None, |_| stone);
    for (i, (axis, r, rate, m)) in [(1u8, 4.8f32, 0.02f32, BRASS), (0, 4.1, 0.033, GILT), (2, 3.4, -0.045, COPPER)].into_iter().enumerate() {
        let ring = move |p: Vec3| { let q = p - 0.5; let (a, b) = if i == 1 { (q.x, q.y.hypot(q.z)) } else if i == 2 { (q.z, q.x.hypot(q.y)) } else { (q.z, q.x.hypot(q.y)) }; ((b - r).abs() - 0.45).max(a.abs() - 0.45) };
        let b = cast(v(-6.0, -6.0, -6.0), v(7.0, 7.0, 7.0), ring, |_| m);
        k.mover(sphere, Motion::Spin { axis: if i == 1 { 1 } else { axis }, rate }, b);
    }
    k.mover(sphere, Motion::Spin { axis: 1, rate: 0.05 }, cast(v(-2.0, -2.0, -2.0), v(3.0, 3.0, 3.0), |p| (p - 0.5).length() - 1.3, |p| if p.y > 0.5 { TILE_TEAL } else { GLAZED_LAPIS }));
    k.ring(8.0, 9.0, 5.0, 5.8, 1, st(BARS, shape::PANE));
    k.post(8, 9, 3, 4, BRASS);
    // the one that looks down: a bowl in the ground, and a weight on a line that follows something under it
    let (bx, bz) = (w as f32 - 8.5, 9.5);
    k.carve(v(bx - 5.0, -5.0, bz - 5.0), v(bx + 5.0, 1.0, bz + 5.0), |p| (p - v(bx, 1.0, bz)).length() < 5.6 && p.y < 1.0, |p| if (p.x as i32 + p.z as i32) % 4 == 0 || (p.y as i32) == -2 { line } else { MARBLE });
    k.carve(v(bx - 5.0, -5.0, bz - 5.0), v(bx + 5.0, 1.0, bz + 5.0), |p| (p - v(bx, 1.0, bz)).length() < 4.6 && p.y < 1.0, |_| AIR);
    k.ring(bx - 0.5, bz - 0.5, 4.8, 5.6, 1, st(BARS, shape::PANE));
    for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (0.0, 1.4)] {
        k.strut(((bx + a * 4.4) as i32, 1, (bz + b * 4.0) as i32), (bx as i32, 9, bz as i32), st(TEAK, shape::POST));
    }
    let mut bob: Vec<([i16; 3], State)> = (1..=9i16).map(|y| ([0, -y, 0], CHAIN)).collect();
    bob.push(([0, -10, 0], BRASS));
    bob.push(([0, -11, 0], st(IRON, shape::THIN)));
    k.mover(v(bx, 9.5, bz), Motion::Swing { axis: 2, far: 0.24, every: 6.3, late: 0.0 }, bob);
    // twelve stones round a thirteenth
    let (cx2, cz2) = (8.5f32, 28.5f32);
    k.disc(cx2 - 0.5, cz2 - 0.5, 6.0, 0, MARBLE);
    for i in 0..12 {
        let a = i as f32 / 12.0 * std::f32::consts::TAU;
        let (x, z) = ((cx2 + a.sin() * 5.4).floor() as i32, (cz2 - a.cos() * 5.4).floor() as i32);
        let up = 2 + (i * 5) % 4;
        k.post(x, z, 1, up, RED_SANDSTONE);
        k.put(x, up + 1, z, st(if i % 3 == 0 { GILT } else { GLAZED_LAPIS }, shape::SLAB));
    }
    k.lathe(v(cx2, 1.0, cz2), 1, &Line::new(&[(0.9, 0.0), (0.4, 7.0), (0.0, 8.0)]), None, |p| if p.y > 7.0 { GILT } else { stone });
    for (x, z, f) in [(cx2 - 2.4, cz2 + 2.4, 2.0), (cx2 + 2.4, cz2 + 2.4, 2.0), (mx - 6.0, 4.0, 2.0), (mx + 6.0, 4.0, 2.0)] {
        k.prop(p::BENCH, x, 1.0, z, f);
    }
    // where the numbers are written down
    let (x0, x1, z0, z1) = (w - 13, w - 3, 24, 33);
    k.fill((x0, 1, z0), (x1, 6, z1), stone);
    k.fill((x0 + 1, 1, z0 + 1), (x1 - 1, 5, z1 - 1), AIR);
    k.floor((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 0, |_, _| TILE_STAR);
    gate(k, (x0 + x1) as f32 * 0.5 + 0.5, (z0, z0), 1.6, 1, 2.0);
    for x in x0..=x1 {
        k.put(x, 6, z0 - 1, st(line, shape::STAIR_TOP + S as u16));
        if (x - x0) % 3 == 1 && (x - (x0 + x1) / 2).abs() > 2 {
            k.put(x, 3, z0, MASHRAB);
            k.put(x, 4, z0, MASHRAB);
        }
    }
    let (hx, hz) = ((x0 + x1) as f32 * 0.5 + 0.5, (z0 + z1) as f32 * 0.5 + 0.5);
    k.carve(v(hx - 4.0, 6.0, hz - 4.0), v(hx + 4.0, 7.0, hz + 4.0), |p| (p - v(hx, 6.5, hz)).with_y(0.0).length() < 3.4, |_| AIR);
    k.lathe(v(hx, 7.0, hz), 1, &Line::new(&[(4.6, 0.0), (4.6, 1.2), (3.7, 3.4), (1.6, 5.0), (0.0, 5.6)]).bare(), Some(1.0), |p| if (p.x - hx).abs() < 0.8 && p.z < hz { AIR } else if (p.y as i32) % 3 != 0 { TILE_TEAL } else { ADOBE_WHITE });
    for (b, x, z, f) in [(ST_DESK, x0 + 2, z0 + 3, E), (ST_DESK, x0 + 2, z0 + 6, E), (ST_LECTERN, x1 - 2, z0 + 3, W)] {
        k.bench(b, x, 1, z, f);
    }
    k.prop(p::GLOBE, x1 as f32 - 1.0, 1.0, z1 as f32 - 1.2, 0.0);
    for i in 0..3 {
        k.prop(p::BOOKCASE, x0 as f32 + 2.6 + i as f32 * 1.8, 1.0, z1 as f32 - 0.6, 0.0);
    }
    k.prop(p::TABLE, hx, 1.0, hz + 0.4, 0.0);
    k.prop(p::STOOL, hx - 1.3, 1.0, hz + 0.4, 1.0);
    k.put(hx as i32 - 2, 5, z0 + 2, st(LANTERN, 1));
    k.put(hx as i32 + 2, 5, z0 + 2, st(LANTERN, 1));
    k.place("observatory", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1);
    // the gate, with the hour on it for those who will not come in
    for x in [cx - 4, cx + 4] {
        k.fill((x - 1, 1, 0), (x + 1, 9, 2), stone);
        k.floor((x - 1, 0, x + 1, 2), 10, |_, _| line);
        k.lathe(v(x as f32 + 0.5, 11.0, 1.5), 1, &Line::new(&[(1.3, 0.0), (1.4, 1.0), (0.0, 2.4)]), None, |_| GILT);
    }
    k.fill((cx - 3, 6, 1), (cx + 3, 13, 2), stone);
    for x in [cx - 2, cx + 2] {
        k.put(x, 5, 1, st(LANTERN, 1));
    }
    k.sculpt(v(mx - 5.0, 5.0, -1.0), v(mx + 5.0, 15.0, 1.0), |p| ((p.x - mx).hypot(p.y - 10.0) - 3.8).max(p.z - 1.0).max(0.4 - p.z), |p| { let q = (p.x - mx).hypot(p.y - 10.0); let t = ((p.x - mx).atan2(p.y - 10.0) / std::f32::consts::TAU * 12.0 + 0.5).rem_euclid(1.0); if q > 3.0 { line } else if q > 2.1 && (t - 0.5).abs() < 0.2 { GLAZED_LAPIS } else { MARBLE } });
    k.mover(v(mx, 10.0, 0.2), Motion::Hand { axis: 2, minutes: false }, (0..=2i16).map(|y| ([0, y, 0], st(BLACK_MARBLE, shape::THIN))).collect());
    k.focus(cx, 1, 4, S);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 1, 0, g0], [cx + 2, high, back + 5], 0.0, RED_SANDSTONE, line, false);
    k.far([cx - 12, 0, 18], [cx + 13, 13, 22], 0.0, MARBLE, line, false);
    k.far([x0, 0, z0], [x1 + 1, 12, z1 + 1], 0.3, stone, TILE_TEAL, false);
}

fn tablets(k: &mut Work) {
    // everything that was ever owed is written down here. The top gallery is for what has not been owed yet
    k.sheet(30, 4);
    let (cx, mx) = (k.w / 2, (k.w / 2) as f32 + 0.5);
    let (x0, x1, z0, z1) = (2, k.w - 3, 6, k.d - 2);
    let stone = [ADOBE, ADOBE, SANDSTONE_BRICK, SANDSTONE_BRICK, SANDSTONE_BRICK][k.o.tier as usize];
    let clay = [ADOBE, TILE_TERRACOTTA, ADOBE_WHITE][k.r.below(3)];
    let high = 16;
    k.footing((x0, z0, x1, z1), 0, SANDSTONE);
    k.fill((x0, 1, z0), (x1, high, z1), stone);
    k.fill((x0 + 2, 1, z0 + 2), (x1 - 2, high - 1, z1 - 2), AIR);
    k.floor((x0 + 2, z0 + 1, x1 - 2, z1 - 2), 0, |x, z| if (x + z) % 2 == 0 { TILE_TERRACOTTA } else { SANDSTONE_BRICK });
    for z in z0..=z1 {
        for x in x0..=x1 {
            let i = if x == x0 || x == x1 { z } else { x };
            if (x == x0 || x == x1 || z == z1) && i % 4 == 0 {
                for y in 1..=high {
                    let (px, pz) = if x == x0 { (x - 1, z) } else if x == x1 { (x + 1, z) } else { (x, z + 1) };
                    k.put(px, y, pz, st(stone, shape::PANEL + if x == x0 { E } else if x == x1 { W } else { N } as u16));
                }
            }
        }
    }
    merlons(k, (x0, z0, x1, z1), high + 1, stone, SANDSTONE_GLYPH);
    // the front of it is a page: round at the shoulders, ruled in lines, and written on by somebody very large
    let (half, top) = (8.6f32, 21.0f32);
    let page = move |p: Vec3| { let (a, b) = ((p.x - mx).abs() - half + 3.0, p.y - top + 3.0); (if a > 0.0 && b > 0.0 { a.hypot(b) - 3.0 } else { (a - 3.0).max(b - 3.0) }).max(3.0 - p.z).max(p.z - 6.6) };
    let seed = k.r.next_u64();
    k.sculpt(v(mx - 10.0, 0.0, 2.0), v(mx + 10.0, 23.0, 8.0), page, move |p| if (p.x - mx).abs() > half - 1.4 || p.y > top - 1.4 { clay } else { SANDSTONE_GLYPH });
    for y in (3..19).filter(|y| y % 3 != 0) {
        for x in cx - 6..=cx + 6 {
            // wedges, pressed in: a stroke down, a stroke across, or a breath
            let s = hash01(seed, &[x as i64, y as i64 / 3]);
            if s < 0.34 {
                k.put(x, y, 3, st(clay, if y % 3 == 2 { shape::STAIR_TOP + S as u16 } else { shape::PANEL + S as u16 }));
            } else if s < 0.56 && y % 3 == 1 {
                k.put(x, y, 3, st(clay, shape::STAIR + S as u16));
            }
        }
    }
    for y in [3, 6, 9, 12, 15, 18] {
        for x in cx - 7..=cx + 7 {
            k.put(x, y, 3, st(clay, shape::PANEL + S as u16));
        }
    }
    gate(k, mx, (3, z0 + 2), 1.8, 1, 3.2);
    k.floor((cx - 1, 0, cx + 1, z0 + 1), 0, |_, _| SANDSTONE_BRICK);
    // and here are his pens, stuck in the ground where he left off
    for (s, lean) in [(-1.0f32, 3.2f32), (1.0, 2.0)] {
        let (a, b) = (v(mx + s * 10.4, 0.0, 2.4), v(mx + s * (10.6 - lean), 24.0, 5.2));
        k.model(&[Lump::limb(a, a.lerp(b, 0.14), 0.25, 0.95, TEAK), Lump::limb(a.lerp(b, 0.14), b, 0.95, 0.85, BAMBOO_WALL)], 0.1);
        let ring = a.lerp(b, 0.55);
        k.model(&[Lump::limb(ring - (b - a) * 0.01, ring + (b - a) * 0.01, 1.2, 1.2, TEAK)], 0.0);
    }
    // inside three floors of shelves round a well of light
    let (a0, a1, b0, b1) = (x0 + 2, x1 - 2, z0 + 2, z1 - 2);
    let fired = [SANDSTONE_GLYPH, ADOBE, SANDSTONE_GLYPH, TILE_TERRACOTTA, BONE_BRICK];
    for y in 1..high {
        for z in b0 - 1..=b1 + 1 {
            for x in a0 - 1..=a1 + 1 {
                let edge = x == a0 - 1 || x == a1 + 1 || z == b1 + 1;
                if !edge || z < b0 {
                    continue;
                }
                let i = if x == a0 - 1 || x == a1 + 1 { z } else { x };
                let m = fired[k.r.below(5)];
                let gone = k.r.chance(0.12);
                k.put(x, y, z, if y % 5 == 0 || i % 5 == 0 { TEAK } else if gone { st(m, shape::SLAB) } else { m });
            }
        }
    }
    for f in 1..3 {
        let y = f * 5;
        for z in b0..=b1 {
            for x in a0..=a1 {
                let e = (x - a0).min(a1 - x).min(z - b0).min(b1 - z);
                if e < 3 {
                    k.put(x, y, z, TEAK);
                    if e == 2 {
                        k.put(x, y + 1, z, MASHRAB);
                    }
                }
            }
        }
    }
    // a flight to a floor, one on either hand
    k.flight((a1, 1, b0 + 4), S, 5, 1, TEAK, KEEP);
    k.flight((a0, 6, b1 - 4), N, 5, 1, TEAK, KEEP);
    for (x, z0, z1, y) in [(a1 - 1, b0 + 4, b0 + 7, 6), (a0 + 1, b1 - 7, b1 - 4, 11)] {
        for z in z0..=z1 {
            k.put(x, y, z, MASHRAB);
        }
    }
    for z in b0 + 3..=b1 - 3 {
        for x in a0 + 3..=a1 - 3 {
            k.put(x, high, z, if (x + z) % 2 == 0 { GLASS_AMBER } else { MASHRAB });
        }
    }
    k.bench(ST_DESK, cx - 3, 1, b0 + 4, E);
    k.bench(ST_DESK, cx + 3, 1, b0 + 4, W);
    k.bench(ST_LECTERN, cx, 1, b1 - 2, N);
    for z in [b0 + 7, b0 + 10] {
        k.prop(p::LONG_TABLE, mx, 1.0, z as f32 + 0.5, 0.0);
        for s in [-1.0, 1.0] {
            k.prop(p::STOOL, mx + s * 0.6, 1.0, z as f32 + 1.5, 0.0);
            k.prop(p::STOOL, mx + s * 0.6, 1.0, z as f32 - 0.5, 0.0);
        }
        k.prop(p::LAMP_TABLE, mx, 1.8, z as f32 + 0.5, 0.0);
    }
    for (x, z) in [(a0 + 1, b0 + 1), (a1 - 1, b1 - 1), (a0 + 1, b1 - 1), (cx, b1 - 1), (cx, b0 + 1)] {
        for y in [4, 9, 14] {
            if k.free(x, y, z) {
                k.put(x, y, z, st(LANTERN, 1));
            }
        }
    }
    k.prop(p::STOOL, a0 as f32 + 1.4, 6.0, b1 as f32 - 0.2, 0.0);
    k.prop(p::STOOL, a1 as f32 - 0.6, 11.0, b1 as f32 - 0.2, 0.0);
    // the page that nobody here wrote. It is in a hand like combs, and it is up to date
    k.put(cx, 12, b1 + 1, BIO_TAG);
    k.put(cx, 13, b1 + 1, BIO_TAG);
    for x in [cx - 1, cx, cx + 1] {
        for y in 11..=13 {
            k.put(x, y, b1, st(BARS, shape::PANE));
        }
    }
    k.put(cx, 14, b1, st(LAMP_WARM, shape::SLAB_TOP));
    k.place("library", (a0, b0, a1, b1), 1);
    k.place("archive", (a0, b0, a1, b1), 6);
    let load = vec![([0, 0, 0], st(SANDSTONE_GLYPH, shape::CUBE)), ([1, 0, 0], st(SANDSTONE_GLYPH, shape::CUBE)), ([0, 1, 0], st(SANDSTONE_GLYPH, shape::CUBE)), ([1, 1, 0], st(SANDSTONE_GLYPH, shape::CUBE)), ([0, 2, 0], CHAIN), ([0, 3, 0], CHAIN)];
    k.mover(v(mx - 0.5, 5.5, b1 as f32 - 4.0), Motion::Slide { axis: 1, far: 6.0, every: 38.0, rest: 0.18, late: 0.0 }, load);
    k.sign(cx, 5, 2, N);
    for x in [cx - 3, cx + 3] {
        k.put(x, 3, 2, LANTERN);
    }
    k.entry(cx, 0);
    k.storeys = 3;
    k.far([x0, 0, z0], [x1 + 1, high + 2, z1 + 1], 0.0, stone, TEAK, false);
    k.far([cx - 8, 0, 3], [cx + 9, 21, 7], 0.08, SANDSTONE_GLYPH, clay, false);
}

fn glass_furnaces(k: &mut Work) {
    // four ovens. The one in the corner has no mouth, and the smoke from it is a different colour
    k.sheet(24, 4);
    let (w, d) = (k.w, k.d);
    k.floor((0, 1, w - 1, d - 1), 0, |x, z| if (x * 7 + z * 5) % 9 < 2 { ASH } else if (x + z) % 5 == 0 { SAND } else { CRACKED_EARTH });
    let clay = [ADOBE, RED_BRICK, BROWN_BRICK][k.r.below(3)];
    let glass = [GLASS_BLUE, GLASS_GREEN, GLASS_AMBER, GLASS_BRONZE, STAINED, GLASS_FROST];
    for (i, (x, z, r, h)) in [(5, 19, 3.7f32, 12.0f32), (13, 21, 4.1, 14.0), (21, 19, 3.7, 11.0), (27, 23, 2.4, 9.0)].into_iter().enumerate() {
        let (fx, fz) = (x as f32 + 0.5, z as f32 + 0.5);
        let line = Line::new(&[(r, 0.0), (r * 1.05, h * 0.2), (r * 0.86, h * 0.42), (r * 0.42, h * 0.68), (r * 0.3, h * 0.84), (r * 0.36, h)]);
        for y in -3..=0 {
            k.disc(x as f32, z as f32, r, y, COBBLE);
        }
        k.lathe(v(fx, 1.0, fz), 1, &line.clone().open().bare(), Some(1.1), |p| if (p.y as i32) % 4 == 0 { SANDSTONE } else { clay });
        k.disc(x as f32, z as f32, r - 1.2, 0, EMBER);
        k.smoke(x, h as i32 + 2, z);
        if i == 3 {
            k.disc(x as f32, z as f32, 1.0, 1, EMBER);
            continue;
        }
        // the mouth, with the light coming out of it
        gate(k, fx, (z - 5, z - 2), 1.6, 1, 1.8);
        for a in -1..=1 {
            k.put(x + a, 1, z, EMBER);
            k.put(x + a, 2, z + 1, LAMP_WARM);
            k.put(x + a, 1, z - 1, st(EMBER, shape::SLAB));
        }
        k.put(x, 2, z, FIRE);
        k.bench(ST_KILN, x + 3, 1, z - 5, N);
        k.prop(p::LOG_PILE, fx - 3.2, 1.0, z as f32 - 4.4, 0.0);
        // somebody's breath, turning on the end of a pipe
        let mut b: Vec<([i16; 3], State)> = (0..=2i16).map(|q| ([0, 0, q], st(IRON, shape::BEAM_Z))).collect();
        b.extend(cast(v(-1.0, -1.0, 3.0), v(2.0, 2.0, 6.0), |p| (p - v(0.5, 0.5, 4.4)).length() - 0.95, |_| if i == 1 { LAMP_WARM } else { EMBER }));
        k.mover(v(fx, 2.6, z as f32 - 6.5), Motion::Spin { axis: 2, rate: 0.35 + i as f32 * 0.1 }, b);
        for h in 1..=2 {
            k.put(x, h, z - 6, st(IRON, if h == 2 { shape::SLAB } else { shape::THIN }));
        }
    }
    // a wall of what they make, for the sun to come through
    let (gx0, gx1) = (1, 13);
    for x in gx0..=gx1 {
        for y in 1..=7 {
            let frame = (x - gx0) % 3 == 0 || (y - 1) % 3 == 0;
            let g = glass[k.r.below(6)];
            k.put(x, y, 5, if frame { TEAK } else { g });
        }
        k.put(x, 8, 5, st(TEAK, shape::SLAB));
    }
    for x in [gx0, gx0 + 6, gx1] {
        k.strut((x, 1, 7), (x, 5, 6), TEAK);
    }
    // a bottle as high as the house, with a lamp in it: one sees it from the hills
    let (bx, bz) = (24.5f32, 5.5f32);
    k.lathe(v(bx, 0.0, bz), 1, &Line::new(&[(3.3, 0.0), (3.0, 1.4), (2.2, 2.2)]), None, |_| SANDSTONE_BRICK);
    let (tint, swirl) = [(GLASS_BLUE, GLASS_GREEN), (GLASS_AMBER, STAINED), (GLASS_GREEN, GLASS_BLUE)][k.r.below(3)];
    k.lathe(v(bx, 3.0, bz), 1, &Line::new(&[(1.0, 0.0), (3.0, 1.8), (3.3, 3.8), (2.4, 5.8), (1.0, 7.6), (0.9, 9.0), (1.9, 10.4)]).open(), Some(0.9), move |p| if (((p.z - bz).atan2(p.x - bx) / std::f32::consts::TAU * 3.0 + p.y * 0.22).rem_euclid(1.0)) < 0.3 { swirl } else { tint });
    k.fill((23, 5, 4), (25, 6, 6), LAMP_WARM);
    k.fill((24, 7, 5), (24, 8, 5), LAMP_WARM);
    // the shop: a counter in the shade, and shelves one is asked not to lean on
    let (x0, x1, z0, z1) = (15, 21, 5, 11);
    for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1), (x0, 8), (x1, 8)] {
        k.post(x, z, 1, 4, PALM_LOG);
    }
    for z in z0 - 1..=z1 + 1 {
        for x in x0 - 1..=x1 + 1 {
            k.put(x, 5, z, st(REED_MAT, if z == z0 - 1 { shape::SLAB } else { shape::CUBE }));
        }
    }
    k.floor((x0, z0, x1, z1), 0, |x, z| if (x + z) % 2 == 0 { TILE_AZUL } else { SANDSTONE_BRICK });
    k.bench(ST_REGISTER, x0 + 1, 1, z0 + 1, N);
    k.prop(p::DISPLAY_CASE, x0 as f32 + 3.0, 1.0, z0 as f32 + 1.5, 0.0);
    k.prop(p::DISPLAY_CASE, x0 as f32 + 4.6, 1.0, z0 as f32 + 1.5, 0.0);
    k.prop(p::GOODS, x1 as f32 - 0.6, 1.0, z0 as f32 + 4.0, 3.0);
    k.bench(ST_WORKBENCH, x0 + 1, 1, z1 - 1, N);
    k.prop(p::STOOL, x0 as f32 + 3.4, 1.0, z1 as f32 - 0.6, 0.0);
    k.put((x0 + x1) / 2, 4, 8, st(LANTERN, 1));
    for i in 0..5 {
        k.put(x0 + 1 + i, 4, z0, st(glass[i as usize % 6], shape::POST));
    }
    // yesterday's mistakes, sorted by colour
    for (i, (x, z)) in [(2, 10), (5, 11), (8, 10), (29, 15), (27, 13)].into_iter().enumerate() {
        k.turned(x as f32, 1, z as f32, 2, glass[i], |t| 1.9 * (1.0 - t));
    }
    k.prop(p::CART, 11.0, 1.0, 12.0, 0.8);
    k.prop(p::BARREL, 28.5, 1.0, 9.5, 0.0);
    k.place("glassworks", (2, 8, 28, 15), 1);
    k.sign((x0 + x1) / 2, 5, z0 - 2, N);
    k.floor(((x0 + x1) / 2 - 1, 0, (x0 + x1) / 2 + 1, z0), 0, |_, _| SANDSTONE_BRICK);
    k.entry((x0 + x1) / 2, 0);
    for (x, z, r, h) in [(5, 19, 4, 12), (13, 21, 4, 14), (21, 19, 4, 11), (27, 23, 2, 9)] {
        k.far([x - r, 0, z - r], [x + r + 1, h, z + r + 1], 0.7, clay, clay, false);
    }
    k.far([21, 2, 3], [28, 13, 9], 0.4, tint, tint, false);
}

/// A bull, walking, its feet at `at`, this many blocks long, looking along x or against it.
fn bull(at: Vec3, l: f32, dir: f32, hide: Id, horn: Id) -> Vec<Lump> {
    let q = |a: f32, b: f32, c: f32| at + v(a * l * dir, b * l, c * l);
    let mut v0 = vec![
        Lump::egg(q(0.0, 0.42, 0.0), v(0.40, 0.19, 0.16) * l, hide),
        Lump::egg(q(0.22, 0.50, 0.0), v(0.20, 0.21, 0.17) * l, hide),
        Lump::limb(q(0.34, 0.52, 0.0), q(0.50, 0.46, 0.0), 0.13 * l, 0.09 * l, hide),
        Lump::limb(q(0.50, 0.46, 0.0), q(0.60, 0.36, 0.0), 0.085 * l, 0.06 * l, hide),
        Lump::limb(q(-0.38, 0.48, 0.0), q(-0.46, 0.16, 0.0), 0.03 * l, 0.025 * l, hide),
    ];
    for s in [-1.0, 1.0] {
        for (i, a) in [0.24, -0.26].into_iter().enumerate() {
            let step = if (i as f32 - 0.5) * s > 0.0 { 0.07 } else { -0.05 };
            v0.push(Lump::limb(q(a, 0.36, s * 0.09), q(a + step, 0.03, s * 0.10), 0.07 * l, 0.045 * l, hide));
        }
        v0.push(Lump::limb(q(0.48, 0.54, s * 0.05), q(0.50, 0.60, s * 0.17), 0.035 * l, 0.03 * l, horn));
        v0.push(Lump::limb(q(0.50, 0.60, s * 0.17), q(0.55, 0.72, s * 0.15), 0.03 * l, 0.015 * l, horn));
    }
    v0
}

fn bull_court(k: &mut Work) {
    // the bull is bronze, and hollow, and goes round by itself. It is warm to the hand. On feast days it bellows,
    // and the priests say that is the wind
    k.sheet(32, 8);
    let w = k.w;
    let (cx, mx, cz, mz) = (w / 2, (w / 2) as f32 + 0.5, 22, 22.5f32);
    let rich = k.o.tier >= 3;
    let (stone, tile) = (SANDSTONE_BRICK, if k.o.tier >= 2 { GLAZED_LAPIS } else { RED_SANDSTONE });
    for y in -7..=0 {
        k.disc(cx as f32, cz as f32, 18.6, y, if y == 0 { stone } else { SANDSTONE });
    }
    // seats, two steps and a half step, three times over, then a wall with a walk behind arches
    for z in cz - 19..=cz + 19 {
        for x in cx - 19..=cx + 19 {
            let q = (x as f32 + 0.5 - mx).hypot(z as f32 + 0.5 - mz);
            if q < 8.4 {
                continue;
            }
            let h = if q < 10.4 { 0 } else if q < 11.4 { 1 } else if q < 13.4 { 2 } else if q < 14.4 { 3 } else if q < 16.4 { 4 } else { -1 };
            if h >= 0 {
                for y in 1..=h / 2 {
                    k.put(x, y, z, if y == h / 2 && h % 2 == 0 { SANDSTONE_BRICK } else { SANDSTONE });
                }
                if h % 2 == 1 {
                    k.put(x, h / 2 + 1, z, st(RED_SANDSTONE, shape::SLAB));
                }
            }
        }
    }
    k.lathe(v(mx, 1.0, mz), 1, &Line::new(&[(18.6, 0.0), (18.2, 5.0), (18.0, 9.0)]).open().bare(), Some(1.6), |p| if (p.y as i32) == 9 { SANDSTONE_GLYPH } else if (p.y as i32) == 5 && rich { GLAZE_ROSETTE } else { stone });
    for i in 0..28 {
        let a = (i as f32 + 0.5) / 28.0 * std::f32::consts::TAU;
        for r in [17.8f32, 17.0, 16.6] {
            for e in [-0.03f32, 0.03] {
                let (x, z) = ((mx + (a + e).sin() * r).floor() as i32, (mz - (a + e).cos() * r).floor() as i32);
                for y in 5..=8 {
                    if k.c.is_solid(x, y, z) && (y < 8 || e > 0.0) {
                        k.put(x, y, z, if r > 17.4 { MASHRAB } else { AIR });
                    }
                }
            }
        }
    }
    for i in 0..24 {
        // (not in front of the way in)
        let a = (i as f32 + 0.5) / 24.0 * std::f32::consts::TAU;
        if a.cos() > 0.95 {
            continue;
        }
        for (r, y) in [(9.8f32, 1.0f32), (12.8, 2.0), (15.8, 3.0)] {
            if (i + r as i32) % 2 == 0 {
                k.prop(p::BENCH, mx + a.sin() * r, y, mz - a.cos() * r, a / std::f32::consts::FRAC_PI_2);
            }
        }
    }
    // the pit, and what goes round in it
    for y in -4..=0 {
        k.disc(cx as f32, cz as f32, 7.6, y, AIR);
    }
    k.disc(cx as f32, cz as f32, 7.6, -5, SAND);
    k.ring(cx as f32, cz as f32, 6.9, 7.6, -4, tile);
    k.ring(cx as f32, cz as f32, 6.9, 7.6, -3, if rich { GLAZE_BEAST } else { SANDSTONE_GLYPH });
    k.ring(cx as f32, cz as f32, 7.6, 8.4, 1, WROUGHT);
    k.lathe(v(mx, -4.0, mz), 1, &Line::new(&[(1.6, 0.0), (1.2, 1.0), (1.0, 3.6), (1.6, 4.4)]), None, |p| if p.y > 0.0 { EMBER } else { BLACK_MARBLE });
    k.put(cx, 1, cz, FIRE);
    let beast = cast_model(&bull(v(0.5, -3.4, -4.1), 7.6, 1.0, COPPER, GILT), 0.6);
    k.mover(v(mx, -0.6, mz), Motion::Spin { axis: 4, rate: 0.028 }, beast);
    k.smoke(cx, 3, cz);
    // the gate: a tower, two horns that could lift a house, and the sun between them
    let (gz, high) = (1, 15);
    k.fill((cx - 7, 0, gz), (cx + 7, high, 6), stone);
    for y in 1..=high {
        for x in cx - 7..=cx + 7 {
            let e = (x - cx).abs();
            if y % 4 == 2 && e > 2 && k.o.tier >= 2 {
                k.put(x, y, gz, if (x + y) % 2 == 0 { GLAZE_BEAST } else { tile });
            } else if e > 2 && y % 4 != 0 {
                k.put(x, y, gz, tile);
            } else if y % 4 == 0 {
                k.put(x, y, gz, if rich { GLAZE_ROSETTE } else { SANDSTONE_GLYPH });
            }
        }
    }
    for z in gz..=9 {
        for x in cx - 2..=cx + 2 {
            for y in 1..=(ogive(x as f32 + 0.5 - mx, 2.6, 3.6)) as i32 {
                k.put(x, y, z, AIR);
            }
            k.put(x, 0, z, if (x + z) % 2 == 0 { TILE_TERRACOTTA } else { stone });
        }
    }
    for x in cx - 2..=cx + 2 {
        for z in 7..=13 {
            for y in 1..=4 {
                k.put(x, y, z, AIR);
            }
            k.put(x, 0, z, if (x + z) % 2 == 0 { TILE_TERRACOTTA } else { stone });
        }
    }
    k.ring(cx as f32, cz as f32, 7.6, 8.4, 1, WROUGHT);
    merlons(k, (cx - 7, gz, cx + 7, 6), high + 1, stone, if rich { GILT } else { stone });
    let base = high as f32 + 1.0;
    let mut horns = vec![];
    for s in [-1.0f32, 1.0] {
        horns.extend(lumps(&[(v(mx + s * 1.6, base, 3.8), 1.7), (v(mx + s * 5.6, base + 1.6, 3.8), 1.6), (v(mx + s * 8.2, base + 5.4, 3.6), 1.25), (v(mx + s * 7.6, base + 9.6, 3.2), 0.8), (v(mx + s * 6.2, base + 12.0, 2.9), 0.35)], if k.o.tier >= 2 { GILT } else { BIO_BONE }));
    }
    k.model(&horns, 0.6);
    k.sculpt(v(mx - 4.0, base + 1.0, 2.0), v(mx + 4.0, base + 9.0, 6.0), |p| ((p.x - mx).hypot(p.y - base - 4.6) - 3.1).max((p.z - 3.8).abs() - 0.7), |p| if (p.x - mx).hypot(p.y - base - 4.6) < 2.4 { LAMP_WARM } else { PLASTER_RED });
    for x in [cx - 4, cx + 4] {
        k.put(x, 4, gz - 1, LANTERN);
        k.prop(p::BRAZIER, x as f32 + 0.5, 1.0, 0.4, 0.0);
    }
    k.sign(cx, 7, gz - 1, N);
    // beside the ring, the living ones; and somebody who sells the seats
    let px = 1;
    for z in 3..=8 {
        for x in px..=px + 6 {
            let e = x == px || x == px + 6 || z == 3 || z == 8;
            k.put(x, 0, z, if e { SANDSTONE } else { COARSE_DIRT });
            if e {
                k.put(x, 1, z, st(PALM_LOG, shape::FENCE));
            }
        }
    }
    k.put(px + 6, 1, 5, AIR);
    k.bench(ST_TROUGH, px + 1, 1, 5, E);
    k.prop(p::HAY_PILE, px as f32 + 3.0, 1.0, 7.0, 0.0);
    k.bench(ST_STALL, w - 5, 1, 5, W);
    for (x, z) in [(w - 6, 4), (w - 2, 4), (w - 6, 7), (w - 2, 7)] {
        k.post(x, z, 1, 3, st(PALM_LOG, shape::THIN));
    }
    k.floor((w - 7, 3, w - 1, 8), 4, |x, _| st(if x % 2 == 0 { AWNING_RED } else { AWNING_OCHRE }, shape::CARPET));
    k.prop(p::BARREL, w as f32 - 2.4, 1.0, 5.6, 0.0);
    k.floor((8, 3, w - 8, 3), 0, |_, _| stone);
    // cloth on poles over the dear seats
    for i in 0..10 {
        let a = std::f32::consts::PI * (0.62 + i as f32 / 9.0 * 0.76);
        let (x, z) = ((mx + a.sin() * 17.4).floor() as i32, (mz - a.cos() * 17.4).floor() as i32);
        k.post(x, z, 10, 14, st(PALM_LOG, shape::POST));
        k.put(x, 15, z, st(GILT, shape::POST));
        for r in 0..7 {
            for e in -4..=4 {
                let t = a + e as f32 * 0.022;
                let (px, pz) = ((mx + t.sin() * (17.2 - r as f32)).floor() as i32, (mz - t.cos() * (17.2 - r as f32)).floor() as i32);
                k.soft(px, 14 - r / 3, pz, st([AWNING_RED, AWNING_OCHRE][i as usize % 2], shape::CARPET));
            }
        }
    }
    k.place("arena", (cx - 15, cz - 12, cx + 15, cz + 15), 1);
    k.focus(cx, 1, cz - 9, S);
    k.entry(cx, 0);
    k.far([cx - 18, 0, cz - 18], [cx + 19, 10, cz + 19], 0.02, stone, SANDSTONE, false);
    k.far([cx - 7, 0, gz], [cx + 8, high + 2, 7], 0.0, tile, stone, false);
    for s in [-8, 6] {
        k.far([cx + s, high + 2, 2], [cx + s + 3, high + 13, 6], 0.5, GILT, GILT, false);
    }
}

/// A face cut in stone, looking toward the street: its middle, and how large (thirteen high and ten across at
/// one). Flat planes and hard edges, as they cut them.
fn visage(at: Vec3, s: f32, stone: Id, lips: Id) -> Vec<Lump> {
    let q = |x: f32, y: f32, z: f32| at + v(x, y, z) * s;
    let b = |a: Vec3, b: Vec3, worn: f32, m: Id| Lump::block(a.min(b), a.max(b), worn * s, m);
    let mut f = vec![
        b(q(-5.2, -7.0, -5.0), q(5.2, 7.6, 6.0), 2.0, stone),
        b(q(-5.0, 2.7, -6.3), q(5.0, 4.1, -3.0), 0.35, stone),
        b(q(-0.85, -2.0, -6.9), q(0.85, 3.4, -3.0), 0.3, stone),
        b(q(-1.55, -2.7, -8.1), q(1.55, -1.0, -3.0), 0.45, stone),
        b(q(-2.7, -4.3, -6.3), q(2.7, -3.4, -3.0), 0.3, lips),
        b(q(-2.3, -5.5, -6.0), q(2.3, -4.6, -3.0), 0.3, lips),
    ];
    for x in [-1.0, 1.0] {
        f.push(Lump::egg(q(x * 3.7, -1.5, -4.6), v(1.6, 1.5, 1.3) * s, stone));
    }
    f
}
/// Its eyes, as they are when they are open: whites, a line of black round them, and a light behind.
fn gaze(k: &mut Work, at: Vec3, s: f32, white: Id, iris: Id) {
    for x in [-1.0f32, 1.0] {
        let e = at + v(x * 2.75, 1.5, -5.0) * s;
        let (a, b) = (v(1.75, 1.15, 0.9) * s, v(1.35, 0.8, 1.2) * s);
        k.carve(e - a, e + a, |p| ((p - e) / a).abs().max_element() < 1.0, |_| BLACK_MARBLE);
        k.carve(e - b, e + b, |p| ((p - e) / b).abs().max_element() < 1.0, |p| if (p.x - e.x).abs() < 0.62 * s { iris } else { white });
    }
}

fn speaking_head(k: &mut Work) {
    // there is a body under it, they say, standing up. It opens its eyes when nobody has asked it anything
    k.sheet(32, 6);
    let (cx, mx) = (k.w / 2, (k.w / 2) as f32 + 0.5);
    let stone = [SANDSTONE, SANDSTONE, RED_SANDSTONE, SANDSTONE_BRICK, LIMESTONE_BRICK][k.o.tier as usize];
    let (a, b) = if k.o.tier >= 3 { (GLAZED_LAPIS, GILT) } else { (SANDSTONE_GLYPH, stone) };
    let (cz, s) = (15.5f32, 1.42f32);
    let at = v(mx, 9.4, cz);
    for z in 1..k.d - 1 {
        for x in 1..k.w - 1 {
            // the sand has come up round it
            let q = ((x as f32 + 0.5 - mx) / 13.0).hypot((z as f32 + 0.5 - 16.5) / 11.5);
            if q < 1.0 {
                k.put(x, 0, z, SAND);
                if q > 0.7 && q < 0.92 && z > 9 {
                    k.put(x, 1, z, if q < 0.82 { SAND } else { st(SAND, shape::SLAB) });
                }
            }
        }
    }
    // a headcloth in stripes behind the ears, falling to the shoulders it may or may not have
    let cloth = move |p: Vec3| {
        let y = p.y - 1.0;
        let wide = if y > 17.0 { 8.6 - (y - 17.0) * 1.3 } else { 8.6 + (17.0 - y) * 0.24 };
        let deep = if y > 17.0 { 7.4 - (y - 17.0) * 1.1 } else { 7.4 };
        (((p.x - mx) / wide).powi(4) + ((p.z - cz - 2.4) / deep).powi(4)).powf(0.25) * 7.4 - 7.4
    };
    k.sculpt(v(0.0, 0.0, 4.0), v(k.w as f32, 24.0, 27.0), |p| cloth(p).max(p.y - 23.0).max(-p.y - 1.0).max(cz - 3.4 - p.z), move |p| if ((p.y + (p.x - mx).abs() * 0.35) as i32) % 3 == 0 { b } else { a });
    k.model(&visage(at, s, stone, if k.o.tier >= 3 { PLASTER_RED } else { stone }), 0.5);
    // a band across the forehead, and the snake on it
    k.model(&[Lump::block(at + v(-7.6, 7.2, -7.6), at + v(7.6, 9.2, 2.0), 0.6, b), Lump::limb(at + v(0.0, 8.6, -7.8), at + v(0.0, 12.2, -9.0), 0.9, 0.95, GILT), Lump::limb(at + v(0.0, 12.2, -9.0), at + v(0.0, 11.4, -10.6), 0.9, 0.5, GILT)], 0.3);
    // hollow: a room to ask in, and over it a smaller one, behind the eyes, for whoever answers
    let mz = 17.0f32;
    for (y0, y1, r) in [(1.0f32, 7.0f32, 5.7f32), (8.0, 14.0, 5.3)] {
        k.carve(v(mx - 6.0, y0, mz - 6.0), v(mx + 6.0, y1, mz + 6.0), |p| (p - v(mx, p.y, mz)).length() < r - (p.y - y0) * 0.18 && p.y > y0 && p.y < y1, |_| AIR);
        k.carve(v(mx - 7.0, y0 - 1.0, mz - 7.0), v(mx + 7.0, y0 - 0.1, mz + 7.0), |p| p.y < y0 && (p - v(mx, p.y, mz)).length() < r + 0.6, |p| if y0 < 2.0 && (p.x as i32 + p.z as i32) % 2 == 0 { TILE_MOSAIC } else { stone });
    }
    // in by the mouth, between the teeth
    for z in 4..=13 {
        for x in cx - 2..=cx + 2 {
            let e = (x - cx).abs();
            for y in 1..=4 {
                if y <= 4 - e / 2 {
                    k.put(x, y, z, AIR);
                }
            }
            k.put(x, 0, z, if e == 2 { stone } else { PLASTER_RED });
        }
    }
    for x in cx - 2..=cx + 2 {
        k.put(x, 4 - (x - cx).abs() / 2, 9, st(MARBLE, shape::SLAB_TOP));
    }
    k.floor((cx - 1, 0, cx + 1, 6), 0, |_, z| if z % 2 == 0 { SANDSTONE_BRICK } else { SAND });
    // the eyes roll shut and open again like a doll's
    for x in [-1.0f32, 1.0] {
        let e = at + v(x * 2.75, 1.5, -4.4) * s;
        k.carve(e - 3.0, e + 3.0, |p| ((p - e) / v(2.5, 1.9, 2.3)).abs().max_element() < 1.0 && p.z < e.z + 2.0, |_| AIR);
        let eye = cast(v(-3.0, -3.0, -3.0), v(4.0, 4.0, 4.0), |p| { let q = p - 0.5; (v(0.0, q.y, q.z).length() - 1.75).max(q.x.abs() - 2.0) }, |p| { let q = p - 0.5; if q.z < 0.0 && q.x.abs() < 0.7 && q.y.abs() < 0.8 { OBSIDIAN } else if q.z < 0.0 && q.x.abs() < 1.3 && q.y.abs() < 1.0 { LAMP_WARM } else if q.z < 0.0 && q.y.abs() < 1.0 { PLASTER_WHITE } else { stone } });
        k.mover(e, Motion::Swing { axis: 0, far: 1.35, every: 21.0, late: 0.0 }, eye);
        // (a little of its light falls through into the room behind)
        k.put(e.x.floor() as i32, e.y.floor() as i32, e.z.floor() as i32 + 2, GLASS_AMBER);
        k.put(e.x.floor() as i32, e.y.floor() as i32, e.z.floor() as i32 + 3, AIR);
    }
    // half of it is gone on one side, and lies about
    let wound = v(mx - 9.6, 17.0, 12.0);
    k.carve(wound - 5.0, wound + 5.0, |p| (p - wound).length() < 3.9 + ((p.x * 1.7).sin() + (p.y * 2.3).cos()) * 0.4, |_| AIR);
    for (x, z, r) in [(4.0f32, 4.6f32, 1.6f32), (6.6, 3.0, 0.9), (2.4, 8.0, 1.2), (24.6, 5.0, 0.9)] {
        k.model(&[Lump::block(v(x - r * 1.2, -0.4, z - r), v(x + r * 1.2, r * 1.3, z + r), 0.3, if r > 1.1 { a } else { stone })], 0.0);
    }
    k.bench(ST_ALTAR, cx, 1, 21, N);
    for x in [cx - 2, cx + 2] {
        k.prop(p::CANDLES, x as f32 + 0.5, 1.0, 21.0, 0.0);
    }
    for (x, z) in [(-1.6, 17.0), (0.0, 16.4), (1.6, 17.0)] {
        k.prop(p::CUSHION, mx + x, 1.0, z, 0.0);
    }
    k.place("shrine", (cx - 4, 13, cx + 4, 21), 1);
    k.put(cx, 6, 17, st(LANTERN, 1));
    // the way up is behind the tongue
    k.flight((cx + 4, 1, 20), N, 7, 1, stone, KEEP);
    for y in 8..=10 {
        for z in 12..=14 {
            k.put(cx + 4, y, z, AIR);
            k.put(cx + 3, y, z, AIR);
        }
    }
    k.floor((cx + 3, 12, cx + 4, 13), 7, |_, _| stone);
    k.bench(ST_LECTERN, cx, 8, 13, S);
    k.prop(p::BED, mx - 2.6, 8.0, 18.0, 0.0);
    k.prop(p::TRUNK, mx - 0.2, 8.0, 20.8, 0.0);
    k.put(cx, 13, 17, st(LANTERN, 1));
    k.place("monkcell", (cx - 3, 13, cx + 3, 20), 8);
    for (x, z) in [(2, 22), (26, 23), (26, 11)] {
        let t = [Tree::Palm, Tree::Olive][(x + z) as usize % 2];
        k.tree(t, x, 1, z);
    }
    for x in [cx - 4, cx + 4] {
        k.prop(p::BRAZIER, x as f32 + 0.5, 1.0, 3.6, 0.0);
    }
    k.meadow((1, 1, k.w - 2, k.d - 2), 1, 0.03, &[DEAD_BUSH, DRY_GRASS, AGAVE]);
    k.sign(cx, 5, 3, N);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 9, 0, 8], [cx + 10, 23, 26], 0.2, stone, a, false);
}

fn winged_bull(k: &mut Work) {
    // it was not built. They have the accounts for the wings, and for the crown, and for the stairs that were cut
    // inside it; there is no account for the bull
    k.sheet(100, 6);
    let (w, d) = (k.w, k.d);
    let (cx, mx) = (w / 2, (w / 2) as f32 + 0.5);
    let gold = if k.o.tier >= 3 { GILT } else { SANDSTONE_GLYPH };
    let (hide, hair, dye) = (if k.o.tier >= 4 { LIMESTONE_BRICK } else { SANDSTONE_BRICK }, GLAZED_LAPIS, RED_SANDSTONE);
    // ---- a plinth with a street through it
    for z in 2..d - 2 {
        for x in 4..w - 4 {
            let e = (x - 4).min(w - 5 - x).min(z - 2).min(d - 3 - z);
            let lane = (x - cx).abs() <= 4;
            for y in 0..=2 {
                k.put(x, y, z, if y > e { AIR } else if lane { if y == 0 { if (x + z) % 2 == 0 { TILE_TERRACOTTA } else { SANDSTONE_BRICK } } else { AIR } } else if e == y { st(SANDSTONE_BRICK, if y == 0 { shape::CUBE } else { shape::SLAB }) } else if y == 2 { if (x + z) % 7 == 0 { RED_SANDSTONE } else { SANDSTONE_BRICK } } else { HIERO });
            }
        }
    }
    k.footing((4, 2, w - 5, d - 3), -1, SANDSTONE);
    for z in (8..d - 8).step_by(9) {
        for s in [-1, 1] {
            k.flight((cx + s * 5, 1, z), if s > 0 { E } else { W }, 2, 3, SANDSTONE_BRICK, SANDSTONE);
        }
    }
    // ---- the beast: five legs, so that it stands whichever way one looks at it
    let mut b = vec![
        Lump::limb(v(mx, 41.0, 30.0), v(mx, 41.0, 68.0), 14.6, 14.0, hide),
        Lump::egg(v(mx, 43.0, 25.0), v(15.0, 16.0, 12.0), hide),
        Lump::egg(v(mx, 42.0, 72.0), v(14.4, 14.6, 11.0), hide),
        Lump::limb(v(mx, 50.0, 24.0), v(mx, 62.0, 18.0), 11.0, 8.6, hide),
    ];
    for s in [-1.0f32, 1.0] {
        let x = mx + s * 9.8;
        b.push(Lump::limb(v(x, 34.0, 25.0), v(x, 20.0, 24.0), 7.0, 5.4, hide));
        b.push(Lump::block(v(x - 5.2, 2.0, 18.6), v(x + 5.2, 26.0, 29.4), 1.6, hide));
        b.push(Lump::block(v(x - 5.8, 2.0, 17.0), v(x + 5.8, 7.0, 30.0), 1.2, BLACK_MARBLE));
        b.push(Lump::limb(v(x + s * 1.6, 34.0, 38.0), v(x + s * 1.8, 14.0, 42.0), 4.6, 3.4, hide));
        b.push(Lump::limb(v(x + s * 1.8, 14.0, 42.0), v(x + s * 1.8, 4.0, 40.0), 3.4, 3.2, hide));
        b.push(Lump::block(v(x + s * 1.8 - 3.8, 2.0, 36.0), v(x + s * 1.8 + 3.8, 6.0, 43.6), 1.0, BLACK_MARBLE));
        b.push(Lump::limb(v(x, 38.0, 70.0), v(x, 24.0, 74.0), 8.6, 5.8, hide));
        b.push(Lump::block(v(x - 5.2, 2.0, 67.6), v(x + 5.2, 26.0, 78.4), 1.6, hide));
        b.push(Lump::block(v(x - 5.8, 2.0, 66.0), v(x + 5.8, 7.0, 79.0), 1.2, BLACK_MARBLE));
    }
    k.model(&b, 3.4);
    // curls down the chest, the ribs and the haunch, in rows
    k.sculpt(v(mx - 9.0, 26.0, 8.0), v(mx + 9.0, 60.0, 24.0), |p| { let y = p.y; let half = 8.4 - (44.0 - y).max(0.0) * 0.32; let front = 13.4 + (44.0 - y).max(0.0) * 0.36; (((p.x - mx).abs() - half).max(front + ((p.x * 1.57).sin() * (p.y * 1.57).sin()).abs() * 1.0 - p.z)).max(p.z - 24.0).max(28.0 - y).max(y - 60.0) }, |p| if (p.y as i32) % 5 == 0 { gold } else { hair });
    // ---- the wings: feathers laid in three rows, the longest under the rest
    for s in [-1.0f32, 1.0] {
        for (row, n, far, r) in [(0, 10, 15.8f32, 2.3f32), (1, 8, 17.0, 2.0), (2, 6, 18.0, 1.7)] {
            let wx = mx + s * far;
            let long: Vec<(Vec3, Vec3)> = (0..n).map(|j| {
                let t = j as f32 / (n - 1) as f32;
                let root = v(wx, 40.0 + t * 14.0, 30.0 - t * 2.0);
                let len = [54.0, 34.0, 18.0][row] * (0.72 + 0.28 * t);
                let up = 0.06 + t * 0.46;
                (root, root + v(0.0, len * up, len * (1.0 - up * up).max(0.1).sqrt()))
            }).collect();
            let near = |p: Vec3| long.iter().enumerate().map(|(j, (a, b))| { let e = *b - *a; let q = v(wx, p.y, p.z); let t = ((q - *a).dot(e) / e.length_squared()).clamp(0.0, 1.0); ((q - *a - e * t).length() - r, j, t) }).fold((99.0f32, 0usize, 0.0f32), |a, b| if b.0 < a.0 { b } else { a });
            k.sculpt(v(wx - 2.0, 34.0, 22.0), v(wx + 2.0, 92.0, d as f32), |p| near(p).0.max((p.x - wx).abs() - 0.95), |p| { let (q, j, t) = near(p); if t > 0.93 { gold } else if q > -0.75 { hide } else if (j + row) % 3 == 0 { hair } else if (j + row) % 3 == 1 { dye } else { hide } });
        }
        k.model(&[Lump::egg(v(mx + s * 16.0, 47.0, 30.0), v(3.6, 9.0, 6.4), gold)], 0.0);
    }
    // ---- the head
    let (at, s) = (v(mx, 66.0, 14.0), 1.45f32);
    k.model(&[Lump::block(v(mx - 9.0, 52.0, 13.0), v(mx + 9.0, 72.0, 28.0), 2.4, hair), Lump::block(v(mx - 10.4, 50.0, 15.0), v(mx + 10.4, 60.0, 27.0), 2.4, hair)], 1.0);
    k.model(&visage(at, s, hide, PLASTER_RED), 0.5);
    gaze(k, at, s, MARBLE, LAMP_WARM);
    // brows like bows, a beard in bands down to the breast
    for x in [-1.0f32, 1.0] {
        k.model(&[Lump::limb(at + v(x * 1.2, 4.6, -9.4), at + v(x * 7.0, 5.4, -8.6), 0.9, 0.7, hair)], 0.0);
        k.model(&[Lump::limb(at + v(x * 7.0, 2.0, -1.0), at + v(x * 12.4, 0.6, 0.0), 1.7, 0.7, hide), Lump::limb(at + v(x * 7.6, 1.9, -1.6), at + v(x * 11.6, 0.7, -0.9), 0.9, 0.4, dye)], 0.3);
        k.sculpt(at + v(x * 9.4 - 2.0, -9.0, -3.0), at + v(x * 9.4 + 2.0, -1.0, 3.0), |p| ((p - at - v(x * 9.4, -5.0, 0.0)).length() - 1.6).abs() - 0.5, |_| gold);
    }
    k.sculpt(v(mx - 8.5, 40.0, 0.0), v(mx + 8.5, 63.0, 16.0), |p| { let half = 7.4 - (46.0 - p.y).max(0.0) * 0.4; let curl = ((p.x * 1.57 + (p.y as i32 / 3) as f32 * 1.57).sin()).abs() * 0.7; ((p.x - mx).abs() - half).max(5.4 + curl - p.z).max(p.z - 15.0).max(41.0 - p.y).max(p.y - 59.6 - ((p.x - mx).abs() - 3.6).max(0.0) * 2.4) }, |p| if (p.y as i32) % 6 == 0 { gold } else { hair });
    // ---- the crown: a tower with three pairs of horns on it and feathers round the top
    let base = 75.0f32;
    k.lathe(v(mx, base, 17.0), 1, &Line::new(&[(8.4, 0.0), (8.6, 3.0), (8.4, 9.0), (9.0, 14.0)]).open().bare(), Some(1.6), |p| { let y = p.y - base; if y < 2.0 { gold } else if (y as i32) % 4 == 3 { GLAZE_ROSETTE } else { hide } });
    for i in 0..3 {
        let y = base + 1.6 + i as f32 * 2.6;
        for x in [-1.0f32, 1.0] {
            let h: Vec<Lump> = lumps(&[(v(mx + x * 8.4, y, 16.0), 1.0), (v(mx + x * 7.4, y + 0.6, 10.4), 0.95), (v(mx + x * 3.6, y + 1.6, 7.8), 0.8), (v(mx + x * 0.8, y + 3.4, 7.6), 0.4)], gold).collect();
            k.model(&h, 0.3);
        }
    }
    for i in 0..18 {
        let t = i as f32 / 18.0 * std::f32::consts::TAU;
        let (x, z) = ((mx + t.sin() * 8.6).floor() as i32, (17.0 - t.cos() * 8.6).floor() as i32);
        k.post(x, z, 89, if i % 2 == 0 { 91 } else { 90 }, if i % 2 == 0 { gold } else { hair });
    }
    // ---- inside: the barrel of it is one hall, fifty long, on two rows of columns
    let (f0, hz0, hz1) = (33, 24, 59);
    let vault = Line::new(&[(9.6, 0.0), (9.8, 6.0), (8.4, 11.4), (5.0, 14.8), (0.0, 16.6)]).bare();
    let hall = |p: Vec3| vault.far((p.x - mx).abs(), p.y - f0 as f32 - 1.0, false);
    k.carve(v(mx - 10.0, f0 as f32 + 1.0, hz0 as f32), v(mx + 10.0, 52.0, 78.0), |p| hall(p) < 0.0 && p.y > f0 as f32 + 1.0 && p.z < 77.0, |_| AIR);
    k.sculpt(v(mx - 11.0, f0 as f32 + 1.0, hz0 as f32 - 1.0), v(mx + 11.0, 53.0, 78.0), |p| { let q = hall(p); q.max(-1.0 - q).max(f0 as f32 + 1.0 - p.y).max(p.z - 77.0).max(hz0 as f32 - p.z) }, |p| { let z = (p.z as i32 - hz0).rem_euclid(6); if z == 0 { gold } else if p.y > 44.0 { COFFER_BLUE } else if (p.y as i32) == 37 { GLAZE_BEAST } else if (p.y as i32) == 42 { HIERO } else { ADOBE_WHITE } });
    k.floor((cx - 10, hz0 - 4, cx + 10, 76), f0, |x, z| if (x - cx).abs() <= 1 { TILE_MOSAIC } else if (x + z) % 2 == 0 { MARBLE } else { BLACK_MARBLE });
    for z in (hz0 + 6..hz1 - 2).step_by(6) {
        for s in [-1, 1] {
            k.column(cx + s * 6, z, f0 + 1, f0 + 13, SANDSTONE_GLYPH, gold);
            k.prop(p::BRAZIER, (cx + s * 4) as f32 + 0.5, f0 as f32 + 1.0, z as f32 + 3.5, 0.0);
        }
        k.hang(cx, f0 + 15, z + 3, 5, st(LANTERN, 1));
        // between the feathers, on either side, a slit that lets in the evening
        for s in [-1, 1] {
            for y in f0 + 3..=f0 + 5 {
                for q in 9..21 {
                    if !k.free(cx + s * q, y, z + 3) {
                        k.put(cx + s * q, y, z + 3, if q == 10 { GLASS_AMBER } else { AIR });
                    }
                }
            }
        }
        k.prop(p::CUSHION, cx as f32 - 1.5, f0 as f32 + 1.0, z as f32 + 0.5, 0.0);
        k.prop(p::CUSHION, cx as f32 + 2.5, f0 as f32 + 1.0, z as f32 + 0.5, 0.0);
    }
    // up the legs, all four of them
    for (x, z) in [(cx - 10, 24), (cx + 10, 24), (cx - 10, 73)] {
        for y in 3..=f0 + 3 {
            k.fill((x - 2, y, z - 2), (x + 2, y, z + 2), if y <= f0 { hide } else { AIR });
        }
        k.winding((x, z), 1, 2, f0, SANDSTONE_BRICK, SANDSTONE_GLYPH);
        let s = if x < cx { 1 } else { -1 };
        for q in 2..=7 {
            for h in 3..=5 {
                k.put(x + s * q, h, z - 2, AIR);
            }
            if q > 2 {
                k.fill((x + s * q, 1, z - 2), (x + s * q, 2, z - 2), SANDSTONE_BRICK);
            }
        }
        k.flight(((x + s * 6).max(x + s * 7), 1, z - 4), S, 2, 2, SANDSTONE_BRICK, SANDSTONE);
        k.door(x + s * 5, 3, z - 2, if s > 0 { E } else { W }, DOOR_GILT);
        for y in (8..f0).step_by(8) {
            k.put(x, y, z - 2 + 1, LAMP_WARM);
        }
        for q in 1..=4 {
            for h in 1..=3 {
                for b in -2..=2 {
                    k.put(x + s * (1 + q), f0 + h, z + b, AIR);
                }
            }
        }
    }
    // the fourth has a stage in it that goes up and down with whatever is offered
    let (lx, lz) = (cx + 10, 73);
    k.fill((lx - 2, 3, lz - 2), (lx + 2, f0 + 3, lz + 2), AIR);
    k.fill((lx - 7, 3, lz - 1), (lx - 3, 6, lz + 1), AIR);
    for z in lz - 1..=lz + 1 {
        k.put(lx - 3, 3, z, st(BARS, shape::PANE));
        k.put(lx - 3, f0 + 1, z, st(BARS, shape::PANE));
    }
    let stage: Vec<([i16; 3], State)> = (-2..=2i16).flat_map(|x| (-2..=2i16).map(move |z| ([x, 0, z], if x.abs() == 2 && z.abs() == 2 { BRASS } else { TEAK }))).chain((1..=4i16).map(|y| ([0, y, 0], CHAIN))).collect();
    k.mover(v(lx as f32 + 0.5, 2.5, lz as f32 + 0.5), Motion::Slide { axis: 1, far: f0 as f32 - 2.0, every: 54.0, rest: 0.2, late: 0.0 }, stage);
    // the altar at the breast of it, and behind the altar a stair to the head
    let az = hz0 + 1;
    k.bench(ST_ALTAR, cx, f0 + 1, az + 1, S);
    for s in [-1, 1] {
        k.prop(p::CANDLES, mx + s as f32 * 1.6, f0 as f32 + 1.0, az as f32 + 1.4, 0.0);
        k.prop(p::STATUE, mx + s as f32 * 4.4, f0 as f32 + 1.0, az as f32 + 1.0, 2.0);
    }
    k.focus(cx, f0 + 1, az + 3, S);
    k.place("temple", (cx - 8, hz0, cx + 8, hz1 - 1), f0 + 1);
    let up = 60;
    let nz = 21;
    k.fill((cx - 2, f0 + 1, nz - 2), (cx + 2, up + 3, nz + 2), hide);
    k.winding((cx, nz), 1, f0, up, SANDSTONE_BRICK, SANDSTONE_GLYPH);
    for z in nz - 2..=nz + 3 {
        for h in 1..=3 {
            k.put(cx - 2, f0 + h, z, AIR);
        }
        k.put(cx - 2, f0, z, SANDSTONE_BRICK);
    }
    for x in cx - 5..=cx - 2 {
        for h in 1..=3 {
            k.put(x, f0 + h, nz + 3, AIR);
            k.put(x, f0 + h, nz + 4, AIR);
        }
    }
    for y in (f0 + 6..up).step_by(7) {
        k.put(cx, y, nz - 1, LAMP_WARM);
    }
    // ---- behind the eyes: a room with two windows, and somebody always at them
    k.fill((cx - 6, up + 1, 9), (cx + 6, up + 9, 24), AIR);
    k.floor((cx - 7, 8, cx + 7, 25), up, |x, z| if (x + z) % 2 == 0 { TILE_STAR } else { CARPET_RED });
    k.fill((cx - 2, up + 1, nz - 2), (cx + 2, up + 3, nz + 2), AIR);
    k.winding((cx, nz), 1, f0, up, SANDSTONE_BRICK, SANDSTONE_GLYPH);
    k.fill((cx - 1, up + 1, nz - 1), (cx + 1, up + 3, nz + 1), AIR);
    k.floor((cx - 1, nz - 1, cx + 1, nz + 1), up, |_, _| SANDSTONE_GLYPH);
    for s in [-1.0f32, 1.0] {
        let e = at + v(s * 2.75, 1.5, -5.0) * 1.45;
        for y in 0..2 {
            for x in -1..=1 {
                for z in 6..=9 {
                    k.put(e.x as i32 + x, e.y as i32 + y - 1, z, if z == 7 { if x == 0 { GLASS_AMBER } else { GLASS_FROST } } else { AIR });
                }
            }
        }
        k.prop(p::BENCH, e.x, up as f32 + 1.0, 10.6, 0.0);
        for y in 1..=6 {
            k.put(cx + s as i32 * 6, up + y, 12, if y % 2 == 0 { HIERO } else { gold });
        }
    }
    k.prop(p::THRONE, mx, up as f32 + 1.0, 17.2, 0.0);
    k.prop(p::GLOBE, mx - 4.0, up as f32 + 1.0, 15.0, 0.0);
    k.prop(p::BRAZIER, mx + 4.2, up as f32 + 1.0, 15.4, 0.0);
    k.hang(cx, up + 9, 14, 3, st(LANTERN, 1));
    k.place("throne", (cx - 6, 9, cx + 6, 19), up + 1);
    // and up again, through the crown, to stand on the top of its head in the wind
    let (tx, tz) = (cx + 4, 20);
    k.winding((tx, tz), 0, up, 88, SANDSTONE_BRICK, SANDSTONE_GLYPH);
    k.fill((tx - 1, up + 1, tz - 2), (tx + 1, up + 3, tz - 2), AIR);
    for y in [75, 88] {
        k.disc(cx as f32, 16.5, 7.0, y, if y == 88 { SANDSTONE_BRICK } else { TILE_MOSAIC });
    }
    for y in 76..88 {
        k.disc(cx as f32, 16.5, 6.6, y, AIR);
    }
    k.winding((tx, tz), 0, up, 88, SANDSTONE_BRICK, SANDSTONE_GLYPH);
    k.fill((tx, 89, tz), (tx, 91, tz), AIR);
    for i in 0..6 {
        let t = i as f32 / 6.0 * std::f32::consts::TAU + 0.5;
        let (x, z) = ((mx + t.sin() * 5.4).floor() as i32, (17.0 - t.cos() * 5.4).floor() as i32);
        if (x - tx).abs() > 1 || (z - tz).abs() > 1 {
            k.prop(p::BOOKCASE, x as f32 + 0.5, 76.0, z as f32 + 0.5, t / std::f32::consts::FRAC_PI_2);
        }
    }
    k.bench(ST_DESK, cx - 3, 76, 14, E);
    k.prop(p::TELESCOPE, mx - 2.0, 89.0, 14.4, 0.0);
    k.prop(p::BENCH, mx - 1.0, 89.0, 21.0, 0.0);
    k.hang(cx, 87, 16, 2, st(LANTERN, 1));
    k.lathe(v(mx, 89.0, 17.0), 1, &Line::new(&[(1.4, 0.0), (1.0, 0.8), (1.7, 1.8)]), None, |p| if p.y > 90.0 { EMBER } else { gold });
    k.put(cx, 91, 16, FIRE);
    k.place("observatory", (cx - 5, 12, cx + 5, 21), 76);
    // ---- the belly: whoever serves it lives behind the hall, on three floors
    for y in f0 + 1..=50 {
        for x in cx - 10..=cx + 10 {
            if hall(v(x as f32 + 0.5, y as f32 + 0.5, hz1 as f32)) < 0.0 {
                k.put(x, y, hz1, if y == 37 { HIERO } else { ADOBE_WHITE });
            }
        }
    }
    for y in [39, 45] {
        for z in hz1 + 1..=76 {
            for x in cx - 10..=cx + 10 {
                if hall(v(x as f32 + 0.5, y as f32 + 0.5, z as f32)) < 0.0 {
                    k.put(x, y, z, TILE_TERRACOTTA);
                }
            }
        }
    }
    k.switchback((cx - 1, hz1 + 1), S, 6, f0, 45, SANDSTONE_BRICK, AIR);
    k.door(cx - 3, f0 + 1, hz1, N, DOOR_BLUE);
    for (y, kinds) in [(f0, ["scullery", "library"]), (39, ["dorm", "dorm"]), (45, ["monkcell", "monkcell"])] {
        for (i, s) in [-1, 1].into_iter().enumerate() {
            let wx = if s < 0 { cx - 3 } else { cx + 2 };
            for z in hz1 + 1..=75 {
                for h in 1..=5 {
                    let x = wx;
                    if k.free(x, y + h, z) && z > hz1 + 9 {
                        k.put(x, y + h, z, ADOBE_WHITE);
                    }
                }
            }
            k.door(wx, y + 1, hz1 + 11, if s < 0 { E } else { W }, DOOR_PLANK);
            let (a, b) = if s < 0 { (cx - 8, wx - 1) } else { (wx + 1, cx + 8) };
            k.room(kinds[i], (a, hz1 + 10, b, 68), y + 1, y + 6);
        }
        k.soft(cx - 3, y + 4, hz1 + 4, st(LANTERN, 1));
    }
    // ---- the tail, and the birds
    let tail = cast_model(&lumps(&[(v(0.5, 0.5, 0.5), 1.5), (v(0.5, -8.0, 1.6), 1.2), (v(0.5, -20.0, 0.8), 1.0), (v(0.5, -26.0, 0.4), 1.8), (v(0.5, -31.0, 0.6), 0.6)], hide).collect::<Vec<_>>(), 0.4);
    k.mover(v(mx, 45.0, 84.0), Motion::Swing { axis: 2, far: 0.12, every: 15.0, late: 0.0 }, tail);
    birds(k, v(mx, 96.0, 20.0), &[(14.0, 0, 0.0), (17.0, 2, 0.35), (12.0, 3, 0.7)], BLACK_BRICK, BLACK_BRICK, 0.03);
    // ---- what stands along the street under it
    for z in (12..d - 10).step_by(12) {
        for s in [-1, 1] {
            if !(16..32).contains(&z) && !(64..82).contains(&z) {
                k.lathe(v(mx + s as f32 * 7.5, 3.0, z as f32), 1, &Line::new(&[(1.2, 0.0), (0.8, 8.0), (0.0, 9.4)]), None, |p| if p.y > 11.0 { gold } else { HIERO });
            }
            k.prop(p::BRAZIER, (cx + s * 4) as f32 + 0.5, 1.0, z as f32 + 4.5, 0.0);
        }
    }
    k.bench(ST_GUARD, cx - 3, 1, 6, N);
    k.bench(ST_STALL, cx + 3, 1, 48, W);
    k.sign(cx, 6, 3, N);
    k.entry(cx, 0);
    k.storeys = 9;
    k.far([cx - 14, 26, 14], [cx + 15, 56, 82], 0.1, hide, hide, false);
    for s in [-15, 4] {
        k.far([cx + s, 0, 18], [cx + s + 11, 28, 30], 0.05, hide, hide, false);
        k.far([cx + s, 0, 66], [cx + s + 11, 28, 79], 0.05, hide, hide, false);
    }
    k.far([cx - 10, 50, 6], [cx + 11, 74, 28], 0.05, hide, hair, false);
    k.far([cx - 8, 74, 9], [cx + 9, 91, 26], 0.0, gold, gold, false);
    for s in [-19, 15] {
        k.far([cx + s, 40, 26], [cx + s + 4, 72, 84], 0.3, hair, gold, false);
    }
}

fn carved_cliff(k: &mut Work) {
    // the front of it was finished in one man's life. They are still cutting at the back, and have met rooms there
    // that nobody cut
    k.sheet(78, 6);
    let (w, d) = (k.w, k.d);
    let (cx, mx) = (w / 2, w as f32 * 0.5);
    let flat = 52; // the top of it
    let beds = [MESA_RED, MESA_OCHRE, RED_SANDSTONE, MESA_RED, MESA_CREAM, MESA_RED, MESA_VIOLET, RED_SANDSTONE];
    let seed = k.r.below(1000) as u32;
    let bed = move |x: f32, y: f32, z: f32| beds[((y + crate::noise::fbm2(seed, x * 0.05, z * 0.05, 2) * 5.0 + 40.0) / 2.6) as usize % 8];
    // ---- the rock
    let (hx, hz, mid) = (mx - 2.0, d as f32 * 0.5 - 6.0, d as f32 * 0.5 + 5.0);
    for y in -6..=flat + 1 {
        for z in 0..d {
            for x in 0..w {
                let p = v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5);
                let (a, b) = ((p.x - mx).abs() - hx + 11.0, (p.z - mid).abs() - hz + 11.0);
                let q = a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - 11.0 + y.max(0) as f32 * 0.05;
                if q > 4.0 {
                    continue;
                }
                let n = if q > -5.0 { crate::noise::fbm3(seed, p.x * 0.09, p.y * 0.05, p.z * 0.09, 3) * 6.0 + if (y / 5) % 2 == 0 { 0.7 } else { -0.5 } } else { 0.0 };
                if q + n > 0.0 || y > flat && q + n > -3.0 - crate::noise::fbm2(seed + 1, p.x * 0.2, p.z * 0.2, 2) * 4.0 {
                    continue;
                }
                k.put(x, y, z, if y == flat + 1 { st(bed(p.x, p.y, p.z), shape::SLAB) } else { bed(p.x, p.y, p.z) });
            }
        }
    }
    let (rose, trim, gold) = (ASHLAR_ROSE, if k.o.tier >= 4 { MARBLE_BRICK } else { SANDSTONE_BRICK }, if k.o.tier >= 3 { GILT } else { SANDSTONE_GLYPH });
    // ---- the front: a bay cut back into the cliff, and a palace left standing in it
    let (fz, half, pod) = (17, 20, 3);
    for y in 1..=48 {
        for x in cx - half..cx + half {
            let e = (x as f32 + 0.5 - mx).abs();
            if y as f32 > 42.0 + (half as f32 - e).min(6.0) {
                continue;
            }
            for z in 0..fz {
                k.put(x, y, z, AIR);
            }
            k.put(x, y, fz, rose);
            k.put(x, y, fz + 1, rose);
        }
    }
    let deck = |k: &mut Work, (x0, x1): (i32, i32), z0: i32, y: i32, m: Id| { for x in x0..x1 { for z in z0..fz { k.put(x, y, z, m); } } };
    for i in 0..pod {
        k.fill((cx - 17 + i, 1, fz - 9 + i * 2), (cx + 16 - i, i + 1, fz - 1), SANDSTONE_BRICK);
        for x in cx - 17 + i..=cx + 16 - i {
            k.put(x, i + 1, fz - 9 + i * 2, st(SANDSTONE_BRICK, shape::STAIR + S as u16));
        }
    }
    // the lower order: six columns, a porch behind the middle four
    let shaft = |k: &mut Work, x: f32, z: f32, y0: i32, y1: i32, r: f32| {
        k.lathe(v(x, y0 as f32, z), 1, &Line::new(&[(r + 0.7, 0.0), (r + 0.5, 0.9), (r, 1.4), (r * 0.94, (y1 - y0) as f32 - 2.0), (r + 0.8, (y1 - y0) as f32 - 0.4), (r + 1.0, (y1 - y0) as f32 + 1.0)]), None, |p| if p.y < y0 as f32 + 1.0 || p.y > y1 as f32 - 1.0 { gold } else { COLUMN });
    };
    for x in cx - 12..cx + 12 {
        for y in pod + 1..=pod + 13 {
            for z in fz..=fz + 4 {
                k.put(x, y, z, if z == fz + 4 { if (y - pod) % 5 == 0 { trim } else { rose } } else { AIR });
            }
            k.put(x, pod, fz + 4, trim);
        }
        for z in fz..=fz + 4 {
            k.put(x, pod, z, if (x + z) % 2 == 0 { MARBLE } else { rose });
            k.put(x, pod + 14, z, COFFER_BLUE);
        }
    }
    for q in [4.0f32, 10.0, 16.0] {
        for s in [-1.0f32, 1.0] {
            shaft(k, mx + s * q, fz as f32 - 1.6, pod + 1, pod + 14, 1.25);
        }
    }
    let ent = pod + 15;
    deck(k, (cx - 18, cx + 18), fz - 3, ent, trim);
    deck(k, (cx - 18, cx + 18), fz - 3, ent + 1, HIERO);
    deck(k, (cx - 19, cx + 19), fz - 4, ent + 2, trim);
    for i in 0..5 {
        // a gable over the middle, with an eagle that has lost its head
        for x in cx - 12 + i * 2..cx + 12 - i * 2 {
            k.fill((x, ent + 3 + i, fz - 2), (x, ent + 3 + i, fz - 1), if x < cx - 10 + i * 2 || x >= cx + 10 - i * 2 { trim } else { rose });
            if x < cx - 10 + i * 2 || x >= cx + 10 - i * 2 {
                k.put(x, ent + 3 + i, fz - 3, st(trim, if x < cx { shape::STAIR + E as u16 } else { shape::STAIR + W as u16 }));
            }
        }
    }
    k.model(&[Lump::limb(v(mx, ent as f32 + 3.6, fz as f32 - 2.4), v(mx, ent as f32 + 6.0, fz as f32 - 2.4), 0.9, 0.7, gold), Lump::limb(v(mx, ent as f32 + 5.4, fz as f32 - 2.4), v(mx - 4.6, ent as f32 + 5.6, fz as f32 - 2.3), 0.9, 0.4, gold), Lump::limb(v(mx, ent as f32 + 5.4, fz as f32 - 2.4), v(mx + 4.6, ent as f32 + 5.6, fz as f32 - 2.3), 0.9, 0.4, gold)], 0.3);
    // the upper order: a round house in the middle, half a gable on either hand
    let up = ent + 8;
    deck(k, (cx - 18, cx + 18), fz - 3, up, trim);
    for s in [-1.0f32, 1.0] {
        for q in [9.4f32, 16.0] {
            shaft(k, mx + s * q, fz as f32 - 1.4, up + 1, up + 11, 1.05);
        }
        let (a, b) = if s < 0.0 { (cx - 18, cx - 8) } else { (cx + 8, cx + 18) };
        deck(k, (a, b), fz - 3, up + 12, trim);
        for i in 0..4 {
            let n = 10 - i * 2;
            let (a, b) = if s < 0.0 { (cx - 8 - n, cx - 8) } else { (cx + 8, cx + 8 + n) };
            k.fill((a, up + 13 + i, fz - 2), (b - 1, up + 13 + i, fz - 1), if i == 3 { gold } else { rose });
        }
        // a niche with somebody in it. The faces have been taken off all of them, carefully
        let x = mx + s * 12.6;
        k.carve(v(x - 2.0, up as f32 + 1.0, fz as f32 - 0.5), v(x + 2.0, up as f32 + 10.0, fz as f32 + 1.0), |p| (p.x - x).abs() < 1.9 && p.y < up as f32 + 8.0 && p.z < fz as f32 + 1.0, |_| AIR);
        k.model(&[Lump::limb(v(x, up as f32 + 1.4, fz as f32), v(x, up as f32 + 5.0, fz as f32), 0.95, 0.8, trim), Lump::egg(v(x, up as f32 + 6.6, fz as f32), v(0.6, 0.8, 0.5), trim)], 0.2);
    }
    let round = v(mx, up as f32 + 1.0, fz as f32 + 0.5);
    k.lathe(round, 1, &Line::new(&[(5.4, 0.0), (5.4, 12.0)]).bare(), Some(1.0), |p| if (p.y as i32 - up) % 11 == 1 { gold } else { rose });
    for i in 0..5 {
        let t = (i as f32 - 2.0) * 0.72;
        shaft(k, mx + t.sin() * 6.0, round.z - t.cos() * 6.0, up + 1, up + 11, 0.7);
    }
    k.lathe(round + Vec3::Y * 12.0, 1, &Line::new(&[(7.0, 0.0), (6.8, 1.0), (3.6, 3.6), (1.2, 5.4), (1.0, 6.4)]), None, |p| if p.y < up as f32 + 14.4 { trim } else { rose });
    k.lathe(round + Vec3::Y * 18.0, 1, &Line::new(&[(0.9, 0.0), (2.0, 1.4), (2.1, 2.8), (0.8, 4.0), (1.2, 4.8)]), None, |_| GILT);
    for x in cx - 1..=cx {
        // its window looks down the whole of the street
        for y in up + 3..=up + 7 {
            for z in fz - 7..=fz - 3 {
                if !k.free(x, y, z) {
                    k.put(x, y, z, GLASS_AMBER);
                }
            }
        }
    }
    // ---- the great hall behind the porch, and the hole in its roof that goes right up to the sky
    let (hx0, hx1, hz0, hz1, top) = (cx - 13, cx + 12, fz + 6, fz + 32, 24);
    k.fill((hx0 - 1, pod, hz0 - 1), (hx1 + 1, top + 1, hz1 + 1), rose);
    k.fill((hx0, pod + 1, hz0), (hx1, top, hz1), AIR);
    k.floor((hx0, hz0, hx1, hz1), pod, |x, z| if (x - cx).abs() <= 1 || x == cx - 1 { TILE_MOSAIC } else if (x + z) % 2 == 0 { MARBLE } else { ASHLAR_ROSE });
    for z in hz0..=hz1 {
        for x in hx0..=hx1 {
            let (a, b) = (x == hx0 || x == hx1, z == hz0 || z == hz1);
            let i = if a { z - hz0 } else { x - hx0 };
            if (a || b) && i % 5 == 2 {
                for y in pod + 1..=top {
                    k.put(x, y, z, if y == pod + 1 || y == top - 1 { gold } else { COLUMN });
                }
            }
            if a || b {
                k.put(x, top, z, trim);
                k.put(x, 14, z, HIERO);
            }
            if (x + z) % 4 == 0 && !(a || b) {
                k.put(x, top + 1, z, COFFER_BLUE);
            }
        }
    }
    for (q, high) in [(0, 9), (-9, 6), (8, 6)] {
        for x in cx + q - 2..cx + q + 2 {
            for y in pod + 1..=pod + high {
                for z in fz + 4..hz0 {
                    if (q == 0) || (x >= cx + q - 1 && x < cx + q + 1) {
                        k.put(x, y, z, AIR);
                    }
                }
            }
            k.floor((x, fz + 4, x, hz0), pod, |_, _| trim);
        }
        k.fill((cx + q - 3, pod + high + 1, fz + 3), (cx + q + 2, pod + high + 1, fz + 3), gold);
    }
    for y in top + 1..=flat + 2 {
        k.disc(mx - 0.5, (hz0 + hz1) as f32 * 0.5, 2.6, y, AIR);
    }
    let my = (hz0 + hz1) / 2;
    k.pool((cx - 3, my - 2, cx + 2, my + 3), pod, 2, MARBLE);
    k.bench(ST_ALTAR, cx, pod + 2, hz1 - 1, N);
    k.floor((cx - 4, hz1 - 3, cx + 4, hz1 - 1), pod + 1, |_, z| if z == hz1 - 3 { st(trim, shape::STAIR + S as u16) } else { trim });
    k.bench(ST_ALTAR, cx, pod + 2, hz1 - 1, N);
    for s in [-1.0f32, 1.0] {
        k.prop(p::BRAZIER, mx + s * 3.0, pod as f32 + 2.0, hz1 as f32 - 0.5, 0.0);
        k.prop(p::STATUE, mx + s * 8.0, pod as f32 + 1.0, hz1 as f32 - 1.0, 0.0);
        for z in [hz0 + 4, hz0 + 7] {
            k.prop(p::BENCH, mx + s * 5.0, pod as f32 + 1.0, z as f32 + 0.5, 2.0);
        }
        for z in [hz0 + 3, my, hz1 - 4] {
            k.hang((mx + s * 7.0) as i32, top, z, 8, st(LANTERN, 1));
        }
    }
    k.place("temple", (hx0 + 1, hz0 + 1, hx1 - 1, hz1 - 1), pod + 1);
    // rooms off it, three to a side
    for (i, kind) in ["crypt", "strongroom", "library", "scullery", "messhall", "study"].into_iter().enumerate() {
        let s = if i % 2 == 0 { -1 } else { 1 };
        let z0 = hz0 + (i as i32 / 2) * 9;
        let (x0, x1) = if s < 0 { (hx0 - 9, hx0 - 2) } else { (hx1 + 2, hx1 + 9) };
        k.fill((x0, pod + 1, z0), (x1, pod + 5, z0 + 7), AIR);
        k.floor((x0, z0, x1, z0 + 7), pod, |x, z| if (x + z) % 2 == 0 { TILE_TERRACOTTA } else { trim });
        let x = if s < 0 { hx0 - 1 } else { hx1 + 1 };
        k.put(x, pod + 3, z0 + 5, gold);
        k.door(x, pod + 1, z0 + 5, if s < 0 { E } else { W }, DOOR_BLUE);
        for h in 1..=2 {
            k.put(if s < 0 { hx0 } else { hx1 }, pod + h, z0 + 5, AIR);
        }
        k.room(kind, (x0, z0, x1, z0 + 7), pod + 1, pod + 6);
    }
    // ---- the city: in both shoulders of the cliff, floor over floor, streets of doors
    let kinds = [["store", "smithy", "warehouse"], ["tavern", "scullery", "flat"], ["flat", "flat", "flat"], ["flat", "dorm", "flat"], ["flat", "flat", "workshop"], ["pottery", "flat", "monkcell"], ["monkcell", "archive", "crypt"]];
    for s in [-1i32, 1] {
        let (x0, x1) = if s < 0 { (cx - 38, cx - 24) } else { (cx + 23, cx + 37) };
        for f in 0..7 {
            let y = pod + f * 6;
            // the street, two wide, along the inside of the face
            k.fill((x0, y + 1, 27), (x1, y + 4, 28), AIR);
            k.floor((x0, 27, x1, 28), y, |x, z| if (x + z) % 5 == 0 { TILE_TERRACOTTA } else { trim });
            for x in [x0 + 3, x1 - 3] {
                k.put(x, y + 4, 27, st(LANTERN, 1));
            }
            for (n, (a, b, c, e)) in [(x0, 18, x0 + 6, 25), (x1 - 6, 18, x1, 25), (if s < 0 { x0 } else { x1 - 5 }, 31, if s < 0 { x0 + 5 } else { x1 }, 38)].into_iter().enumerate() {
                k.fill((a, y + 1, b), (c, y + 5, e), AIR);
                k.floor((a, b, c, e), y, |x, z| if (x + z) % 2 == 0 { ADOBE } else { TILE_TERRACOTTA });
                let (dx, dz, dir) = ((a + c) / 2, if n < 2 { 26 } else { 29 }, if n < 2 { S } else { N });
                for z in if n < 2 { 26..=26 } else { 29..=30 } {
                    for h in 1..=2 {
                        k.put(dx, y + h, z, AIR);
                    }
                }
                k.door(dx, y + 1, dz, dir, [DOOR_BLUE, DOOR_PLANK, DOOR_GREEN, DOOR_RED][(n + f as usize) % 4]);
                k.room(if kinds[f as usize][n] == "archive" { "library" } else { kinds[f as usize][n] }, (a, b, c, e), y + 1, y + 6);
                k.soft((a + c) / 2, y + 5, (b + e) / 2, st(LANTERN, 1));
                if n < 2 {
                    // its window in the cliff: a frame, a sill, a light at night
                    for q in 0..2 {
                        for h in 2..=3 {
                            let x = (a + c) / 2 + q;
                            for z in (0..18).rev() {
                                if k.free(x, y + h, z) {
                                    if h == 3 {
                                        k.put(x, y + 4, z, st(trim, shape::SLAB));
                                        k.put(x, y + 1, z, st(trim, shape::SLAB_TOP));
                                    }
                                    break;
                                }
                                k.put(x, y + h, z, if z == 16 { GLASS_AMBER } else { AIR });
                            }
                        }
                    }
                }
            }
        }
        // and the stair they all share, up to the light
        let sx = if s < 0 { cx - 25 } else { cx + 23 };
        k.fill((sx - 1, pod + 1, 29), (sx + 2, flat - 1, 39), rose);
        k.switchback((sx, 30), S, 6, pod, pod + 48, SANDSTONE_BRICK, AIR);
        for f in 0..=8 {
            let y = pod + f * 6;
            if f % 2 == 0 {
                for x in sx..=sx + 1 {
                    for h in 1..=3 {
                        k.put(x, y + h, 29, AIR);
                    }
                    k.put(x, y, 29, trim);
                }
            } else {
                // on the odd floors it lands at the far end, and one walks back beside it
                let wx = if s < 0 { sx - 2 } else { sx + 2 };
                for z in 29..=37 {
                    for h in 1..=3 {
                        k.put(wx, y + h, z, AIR);
                    }
                    k.put(wx, y, z, trim);
                }
                k.put(wx, y + 4, 33, st(LANTERN, 1));
                let gap = if s < 0 { sx - 1 } else { sx + 2 };
                for h in 1..=3 {
                    k.put(gap, y + h, 37, AIR);
                    k.put(gap, y + h, 29, AIR);
                }
                k.put(gap, y, 37, trim);
            }
        }
    }
    // the two halves of it are joined, high up, behind the round house: its keeper lives inside
    let link = pod + 24;
    k.fill((cx - 24, link + 1, 27), (cx + 23, link + 4, 28), AIR);
    k.floor((cx - 24, 27, cx + 23, 28), link, |x, z| if (x + z) % 5 == 0 { TILE_TERRACOTTA } else { trim });
    for x in (cx - 20..cx + 20).step_by(8) {
        k.put(x, link + 4, 27, st(LANTERN, 1));
    }
    k.fill((cx - 1, link + 1, fz + 1), (cx, link + 4, 26), AIR);
    k.floor((cx - 1, fz - 4, cx, 26), link, |_, _| trim);
    k.disc(mx - 0.5, fz as f32, 4.2, link, TILE_MOSAIC);
    for y in link + 1..=link + 8 {
        k.disc(mx - 0.5, fz as f32, 4.2, y, AIR);
    }
    k.prop(p::BED, mx + 2.6, link as f32 + 1.0, fz as f32 + 0.6, 0.0);
    k.bench(ST_DESK, cx - 4, link + 1, fz, E);
    k.prop(p::STOOL, mx - 1.8, link as f32 + 1.0, fz as f32 + 1.6, 0.0);
    k.put(cx, link + 6, fz, st(LANTERN, 1));
    for y in link + 7..=link + 9 {
        k.soft(cx, y, fz, CHAIN);
    }
    k.place("keeper", (cx - 4, fz - 3, cx + 3, fz + 3), link + 1);
    // ---- the top: a flat place, a table with a groove cut round it, two needles, water, and trees
    for z in 14..d - 5 {
        for x in 6..w - 6 {
            if !k.free(x, flat, z) || !k.free(x, flat + 1, z) {
                k.put(x, flat + 1, z, AIR);
                if !k.free(x, flat - 1, z) {
                    let q = (x as f32 + 0.5 - mx).hypot(z as f32 - 38.0);
                    k.put(x, flat - 1, z, if q < 15.0 && (q as i32) % 4 == 0 { SANDSTONE_GLYPH } else if q < 15.0 { SANDSTONE_BRICK } else if (x * 3 + z * 5) % 11 == 0 { MOSS } else { MESA_OCHRE });
                    for y in flat..=flat + 3 {
                        if !(y == flat && k.r.chance(0.02)) {
                            k.put(x, y, z, AIR);
                        }
                    }
                }
            }
        }
    }
    for y in top + 1..=flat {
        k.disc(mx - 0.5, my as f32, 2.6, y, AIR);
    }
    k.ring(mx - 0.5, my as f32, 2.6, 3.6, flat, st(trim, shape::WALL));
    for s in [-1i32, 1] {
        let sx = if s < 0 { cx - 25 } else { cx + 23 };
        for z in 30..=38 {
            for x in sx - 1..=sx + 2 {
                let rim = x == sx - 1 || x == sx + 2 || z == 38;
                if rim {
                    k.put(x, flat, z, st(trim, shape::WALL));
                }
            }
        }
        for z in 28..=30 {
            for x in sx..=sx + 1 {
                for h in 0..=2 {
                    k.put(x, flat + h, z, AIR);
                }
            }
        }
        k.lathe(v(mx + s as f32 * 9.0, flat as f32, 28.0), 1, &Line::new(&[(1.5, 0.0), (1.0, 12.0), (0.0, 14.0)]), None, |p| if p.y > flat as f32 + 12.0 { GILT } else { HIERO });
        for (x, z) in [(30, 24), (32, 44), (18, 50)] {
            let t = [Tree::Olive, Tree::Palm, Tree::Cypress][(x + z) as usize % 3];
            k.put(cx + s * x, flat - 1, z, MOSS);
            k.tree(t, cx + s * x, flat, z);
        }
    }
    k.fill((cx - 3, flat, 50), (cx + 2, flat + 1, 53), RED_SANDSTONE);
    k.floor((cx - 2, 51, cx + 1, 52), flat + 1, |_, _| st(RED_SANDSTONE, shape::SLAB));
    k.floor((cx - 1, 49, cx, 49), flat, |_, _| st(RED_SANDSTONE, shape::STAIR + S as u16));
    k.prop(p::BRAZIER, mx - 5.0, flat as f32, 51.0, 0.0);
    k.prop(p::BRAZIER, mx + 5.0, flat as f32, 51.0, 0.0);
    k.bench(ST_ALTAR, cx, flat, 47, N);
    for x in [-12.0f32, 12.0] {
        k.prop(p::BENCH, mx + x, flat as f32, 38.0, if x < 0.0 { 1.0 } else { 3.0 });
    }
    k.place("shrine", (cx - 10, 30, cx + 10, 48), flat);
    // ---- water comes over the edge on the one side, and pots go up for more
    let wx = cx + 27;
    for x in wx..=wx + 2 {
        for z in 16..24 {
            k.put(x, flat - 1, z, WATER);
            k.put(x, flat, z, AIR);
        }
        for y in (1..flat).rev() {
            let Some(z) = (0..26).find(|z| !k.free(x, y, *z)) else { continue };
            k.put(x, y, (z - 1).max(0), WATER);
        }
    }
    k.pool((wx - 2, 4, wx + 5, 9), 0, 2, SANDSTONE_BRICK);
    for i in 0..5 {
        k.mover(v(cx as f32 - 28.5, 2.5, 8.5), Motion::Slide { axis: 1, far: flat as f32 - 1.0, every: 46.0, rest: 0.04, late: i as f32 / 5.0 }, vec![([i as i16 % 2, 0, 0], st(TILE_TERRACOTTA, shape::POST)), ([i as i16 % 2, 1, 0], CHAIN)]);
    }
    k.gear(v(cx as f32 - 28.0, flat as f32 + 3.5, 9.5), 3, 2, 0.06, TEAK, BRASS);
    k.strut((cx - 28, flat - 1, 14), (cx - 28, flat + 3, 10), TEAK);
    // a door in the middle of the cliff with nothing under it. The step is worn
    for y in 30..=32 {
        for z in (0..20).rev() {
            if k.free(cx - 30, y, z) {
                if y == 30 {
                    k.put(cx - 30, 29, z + 1, st(trim, shape::STAIR + S as u16));
                    k.door(cx - 30, 30, z + 2, N, DOOR_BLACK);
                    for h in 0..2 {
                        k.put(cx - 30, 30 + h, z + 1, AIR);
                    }
                }
                break;
            }
        }
    }
    birds(k, v(mx, flat as f32 + 14.0, 36.0), &[(16.0, 0, 0.0), (20.0, 3, 0.4), (13.0, 5, 0.75)], BLACK_BRICK, BLACK_BRICK, 0.025);
    for s in [-1, 1] {
        k.prop(p::BRAZIER, mx + s as f32 * 14.0, 1.0, 5.5, 0.0);
        k.bench(ST_STALL, cx + s * 22, 1, 6, N);
        k.lathe(v(mx + s as f32 * 19.0, 1.0, 5.0), 1, &Line::new(&[(1.4, 0.0), (0.9, 9.0), (0.0, 10.6)]), None, |p| if p.y > 10.0 { gold } else { HIERO });
    }
    k.floor((cx - 5, 0, cx + 4, fz - 9), 0, |x, z| if (x + z) % 2 == 0 { TILE_TERRACOTTA } else { SANDSTONE_BRICK });
    k.sign(cx, pod + 11, fz - 1, N);
    k.entry(cx, 0);
    k.storeys = 9;
    k.far([3, 0, 14], [w - 3, 30, d - 2], 0.04, MESA_RED, MESA_OCHRE, false);
    k.far([6, 30, 15], [w - 6, flat, d - 4], 0.06, RED_SANDSTONE, MESA_OCHRE, false);
    k.far([cx - 18, 0, fz - 4], [cx + 18, 46, fz + 1], 0.0, rose, trim, false);
}

/// How far a place is from the skin of something laid along these points, each so thick, and how far along it that is.
fn along(pts: &[(Vec3, f32)], p: Vec3) -> (f32, f32) {
    let (mut best, mut run) = ((99.0f32, 0.0f32), 0.0f32);
    for w in pts.windows(2) {
        let (a, b) = (w[0].0, w[1].0);
        let l = (b - a).length().max(0.01);
        let t = ((p - a).dot(b - a) / (l * l)).clamp(0.0, 1.0);
        let d = (p - a.lerp(b, t)).length() - (w[0].1 + (w[1].1 - w[0].1) * t);
        if d < best.0 {
            best = (d, run + l * t);
        }
        run += l;
    }
    best
}

/// What a snake is made of: its back, the marks on it, its belly, the gold.
#[derive(Clone, Copy)]
struct Hide {
    back: Id,
    mark: Id,
    belly: Id,
    trim: Id,
    red: Id,
}
impl Hide {
    /// The skin so far along it and so far round from the ridge of its back (one is the belly): bands, every one of them bent
    /// toward the tail, as on the ones that do not have to hide.
    fn at(&self, u: f32, w: f32) -> Id {
        let q = (u + w * 3.4).rem_euclid(9.0);
        if w > 0.86 { self.belly } else if q < 1.0 || (3.6..4.6).contains(&q) { self.trim } else if q < 3.6 { self.mark } else { self.back }
    }
}

/// The front of the snake from where it leaves its coils: up, a hood as wide as a house, a head that looks at whoever is in the
/// street, and the sun on the head. `at` is the root of the neck, `s` how large (one is twenty-seven high).
fn rearing(k: &mut Work, at: Vec3, s: f32, h: Hide) {
    let q = move |x: f32, y: f32, z: f32| at + v(x, y, z) * s;
    let spine = [(q(0.0, 0.0, 0.0), 3.3 * s), (q(0.0, 4.0, -1.4), 3.0 * s), (q(0.0, 9.0, -2.6), 2.7 * s), (q(0.0, 14.0, -3.0), 2.6 * s), (q(0.0, 18.0, -3.6), 2.5 * s), (q(0.0, 21.0, -4.4), 2.4 * s)];
    k.sculpt(q(-5.0, -4.0, -9.0), q(5.0, 25.0, 5.0), move |p| along(&spine, p).0, move |p| {
        let (_, u) = along(&spine, p);
        // (it has the belly in front)
        let c = q(0.0, (p.y - at.y) / s, -3.0);
        h.at(u, if p.z < c.z - 0.6 * s { 0.9 } else { ((p.x - at.x).abs() / (3.0 * s)).min(0.7) })
    });
    // the hood
    let (mid, wide, high) = (q(0.0, 11.4, -3.6), 7.9 * s, 7.8 * s);
    let edge = move |y: f32| { let t = (y - mid.y) / high; if t.abs() >= 1.0 { -1.0 } else { wide * (1.0 - (t - 0.12).abs().powf(2.3)).max(0.0).powf(0.62) } };
    k.sculpt(mid - v(wide + 1.0, high + 1.0, 4.0), mid + v(wide + 1.0, high + 1.0, 4.0), move |p| {
        let x = (p.x - at.x).abs();
        let bend = mid.z - (x / wide).powi(2) * 2.0 * s;
        (x - edge(p.y)).max((p.z - bend).abs() - (1.2 * s).max(0.8))
    }, move |p| {
        let (x, w) = ((p.x - at.x).abs(), edge(p.y));
        let bend = mid.z - (x / wide).powi(2) * 2.0 * s;
        let y = p.y.floor() as i32;
        if x > w - 1.1 { h.trim } else if p.z > bend + 0.2 { h.at(p.y, x / w * 0.7) } else if x < 1.9 * s { if y % 2 == 0 { h.belly } else { h.trim } } else if x < 1.9 * s + 1.0 { h.trim } else {
            // feathers, or flames, or whatever it is they see on it
            match (y + (x * 0.7) as i32).rem_euclid(4) { 0 => h.trim, 1 => h.red, _ => h.mark }
        }
    });
    // the head: two jaws, and the cheek that holds them
    // (a small one has a larger head for its size, as with most things)
    let g = s.max(0.9);
    let head = [Lump::egg(q(0.0, 22.6, -7.4), v(3.1, 1.9, 4.6) * g, h.back), Lump::egg(q(0.0, 22.0, -4.0), v(2.8, 2.6, 2.6) * g, h.back), Lump::egg(q(0.0, 17.0, -6.6), v(2.7, 1.1, 4.0) * s, h.belly)];
    k.model(&head, 0.5 * s);
    let brow = [Lump::limb(q(-2.5, 23.9, -9.0), q(-2.7, 24.1, -5.0), 0.6 * g, 0.7 * g, h.trim), Lump::limb(q(2.5, 23.9, -9.0), q(2.7, 24.1, -5.0), 0.6 * g, 0.7 * g, h.trim)];
    k.model(&brow, 0.0);
    // the sun, which it wears
    let r = (3.1 * s).max(2.4);
    let sun = q(0.0, 24.4, -5.6) + Vec3::Y * r;
    k.carve(sun - r - 2.0, sun + r + 2.0, move |p| (p.x - sun.x).hypot(p.y - sun.y) < r + 0.3 && (p.z - sun.z).abs() < 0.6, move |p| if (p.x - sun.x).hypot(p.y - sun.y) > r - 0.7 { h.trim } else { h.red });
    for x in [-1.0f32, 1.0] {
        let e = q(x * 1.9, 23.0, -14.0);
        let (ex, ey) = (e.x.floor() as i32, e.y.floor() as i32);
        if let Some(ez) = (e.z.floor() as i32..at.z as i32).find(|z| !k.free(ex, ey, *z)) {
            k.put(ex, ey, ez, LAMP_WARM);
            k.put(ex + x as i32, ey, ez + 1, OBSIDIAN);
            if s > 0.8 {
                k.put(ex, ey - 1, ez, OBSIDIAN);
                k.put(ex + x as i32, ey, ez, LAMP_WARM);
            }
        }
    }
}

fn cobra(k: &mut Work) {
    // it was lying here before there was a town, exactly like this, and they built the court in the middle of it because the middle
    // was empty. The scales over the pit hang level. When somebody is taken up in the streets they begin to lean, so that by the time
    // he is brought in everybody has been able to get used to it
    let big = k.w > 30;
    let (w, d, cx) = (k.w, k.d, k.w / 2);
    let mx = cx as f32 + 0.5;
    let stone = [ADOBE, SANDSTONE, SANDSTONE_BRICK, SANDSTONE_BRICK, LIMESTONE_BRICK][k.o.tier as usize];
    let hide = match k.o.tier {
        0 => Hide { back: ADOBE, mark: TILE_TERRACOTTA, belly: ADOBE_WHITE, trim: SANDSTONE, red: RED_SANDSTONE },
        1 => Hide { back: SANDSTONE, mark: k.pick(&[RED_SANDSTONE, PLASTER_TEAL]), belly: ADOBE_WHITE, trim: SANDSTONE_GLYPH, red: PLASTER_RED },
        2 => Hide { back: SANDSTONE_BRICK, mark: k.pick(&[TILE_TEAL, GLAZED_GREEN, GLAZED_LAPIS]), belly: ADOBE_WHITE, trim: BRASS, red: PLASTER_RED },
        _ => Hide { back: k.pick(&[SANDSTONE_BRICK, LIMESTONE_BRICK]), mark: GLAZED_LAPIS, belly: LIMESTONE, trim: GILT, red: GLAZED_OXBLOOD },
    };
    if big { cobra_court(k, (cx, mx, w, d), stone, hide) } else { cobra_post(k, (cx, mx, w, d), stone, hide) }
}

fn cobra_post(k: &mut Work, (cx, mx, w, d): (i32, f32, i32, i32), stone: Id, hide: Hide) {
    k.sheet(32, 4);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x - cx).abs() <= 1 && z < 6 { SANDSTONE_BRICK } else if (x * 3 + z * 7) % 8 < 3 { CRACKED_EARTH } else { SAND });
    // ---- a house with its feet apart, as they build whatever is to be leaned on
    k.hull((1, 1, 5), (w - 2, 6, d - 2), |x, y, z| (x - cx).abs() as f32 <= 7.4 - y as f32 * 0.16 && (z as f32 - 12.0).abs() <= 6.9 - y as f32 * 0.16, |_, y, _| if y == 5 { hide.trim } else { stone });
    k.soften((1, 1, 5), (w - 2, 6, d - 2));
    k.floor((cx - 6, 6, cx + 6, 18), 0, |x, z| if (x + z) % 2 == 0 { TILE_TERRACOTTA } else { SANDSTONE_BRICK });
    k.floor((cx - 6, 6, cx + 6, 18), 6, |_, _| TILE_TERRACOTTA);
    k.cells((cx - 6, 13, cx + 6, 17), (1, 6), N, 3, stone);
    k.ladder(cx + 2, 12, 1, 6, S);
    k.bench(ST_GUARD, cx - 3, 1, 9, E);
    k.prop(p::DESK, cx as f32 - 1.6, 1.0, 9.5, 3.0);
    k.prop(p::PAPYRUS, cx as f32 - 1.6, 1.0 + 25.0 / 32.0, 9.5, 1.0);
    k.prop(p::WEAPON_RACK, cx as f32 - 5.8, 1.0, 9.5, 1.0);
    k.prop(p::CLAY_BENCH, cx as f32 + 5.0, 1.0, 7.6, 2.0);
    k.prop(p::COOLING_JARS, cx as f32 + 6.0, 1.0, 10.6, 3.0);
    k.put(cx - 4, 5, 9, st(LANTERN, 1));
    k.put(cx + 4, 5, 9, st(LANTERN, 1));
    k.place("police", (cx - 6, 7, cx + 6, 12), 1);
    for (x, z) in [(cx - 7, 9), (cx + 7, 9), (cx - 7, 15), (cx + 7, 15)] {
        for q in [x - 1, x, x + 1] {
            if k.c.is_solid(q, 4, z) && (q - cx).abs() > 6 {
                k.put(q, 4, z, st(BARS, shape::PANE));
            }
        }
    }
    // ---- round the roof of it the snake lies, twice as long as the house, and has got up at the front
    let ring = |a: f32| { let (s, c) = (a * std::f32::consts::TAU).sin_cos(); v(mx + s.signum() * s.abs().powf(0.62) * 5.4, 8.2, 12.5 - c.signum() * c.abs().powf(0.62) * 4.7) };
    let mut body: Vec<(Vec3, f32)> = (0..=28).map(|i| { let a = 0.10 + i as f32 / 28.0 * 0.90; (ring(a), 1.75) }).collect();
    // (its tail hangs down over the edge)
    let tail = [(v(mx + 8.2, 1.2, 4.6), 0.35), (v(mx + 8.3, 2.0, 7.0), 0.7), (v(mx + 8.2, 5.0, 8.4), 1.1), (v(mx + 7.2, 7.6, 8.4), 1.5)];
    body.splice(0..0, tail);
    let skin = body.clone();
    k.sculpt(v(0.0, 0.0, 3.0), v(w as f32, 11.0, d as f32 - 1.0), move |p| along(&skin, p).0, move |p| { let (_, u) = along(&body, p); hide.at(u, ((9.9 - p.y) / 3.4).clamp(0.0, 1.0)) });
    rearing(k, v(mx, 7.4, 8.2), 0.68, hide);
    // what the watch is known by, on its chest
    k.shield((cx, 10, 4), hide.trim, GLAZED_LAPIS, if k.o.tier >= 2 { GOLD } else { SIDING_YELLOW });
    for y in 10..19 {
        for x in cx - 3..=cx + 3 {
            if !k.free(x, y, 4) {
                let back = (5..9).find(|z| !k.free(x, y, *z)).unwrap_or(5);
                k.fill((x, y, 5), (x, y, back), hide.back);
            }
        }
    }
    k.fill((cx, 7, 11), (cx, 9, 12), AIR);
    // up there one sleeps, as everybody does, on the roof
    k.prop(p::BEDROLL, cx as f32 - 1.6, 7.0, 13.4, 0.0);
    k.prop(p::BEDROLL, cx as f32 + 2.6, 7.0, 13.8, 0.0);
    k.prop(p::BRAZIER, mx, 7.0, 14.6, 0.0);
    k.place("guardpost", (cx - 3, 10, cx + 3, 15), 7);
    // ---- the door, and over the door what it is
    k.fill((cx - 2, 1, 4), (cx + 2, 4, 5), stone);
    k.fill((cx - 2, 5, 4), (cx + 2, 5, 5), hide.trim);
    k.fill((cx, 1, 4), (cx, 3, 6), AIR);
    k.door(cx, 1, 6, N, DOOR_PLANK);
    k.put(cx, 3, 6, st(MASHRAB, shape::CUBE));
    for x in [cx - 3, cx + 3] {
        k.put(x, 3, 4, st(LANTERN, 0));
        k.put(x, 2, 4, st(stone, shape::WALL));
        k.put(x, 1, 4, stone);
    }
    k.prop(p::PILLORY, cx as f32 - 5.6, 1.0, 2.8, 0.1);
    k.bench(ST_BOARD, cx + 5, 1, 3, N);
    tongue(k, v(mx, 7.4, 8.2) + v(0.0, 17.8, -10.2) * 0.68, 3);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 7, 0, 5], [cx + 8, 10, 19], 0.05, stone, hide.back, false);
    k.far([cx - 5, 10, 5], [cx + 6, 21, 8], 0.1, hide.mark, hide.trim, false);
    k.far([cx - 2, 21, 1], [cx + 3, 25, 8], 0.2, hide.back, hide.trim, false);
}

/// It tastes the air. That is how they do it.
fn tongue(k: &mut Work, at: Vec3, long: i16) {
    let mut b: Vec<([i16; 3], State)> = (0..long).map(|z| ([0, 0, -z], st(PLASTER_RED, shape::BEAM_Z))).collect();
    b.push(([1, 0, -long], st(PLASTER_RED, shape::BEAM_Z)));
    b.push(([-1, 0, -long], st(PLASTER_RED, shape::BEAM_Z)));
    k.mover(at, Motion::Swing { axis: 0, far: 0.22, every: 1.9, late: 0.0 }, b);
}

fn cobra_court(k: &mut Work, (cx, mx, w, d): (i32, f32, i32, i32), stone: Id, hide: Hide) {
    k.sheet(45, 11);
    let cz = 24;
    let mz = cz as f32 + 0.5;
    const R: f32 = 12.6;
    const FAT: f32 = 5.5;
    const PIT: i32 = -7;
    let low = v(mx, 4.0, mz);
    let coil = move |p: Vec3, at: Vec3, big: f32, fat: f32| { let q = p - at; ((q.x.hypot(q.z) - big).hypot(q.y) - fat, (q.x.atan2(-q.z) / std::f32::consts::TAU).rem_euclid(1.0) * std::f32::consts::TAU * big, ((-q.y / fat).clamp(-1.0, 1.0) + 1.0) * 0.5) };
    // ---- sand, a paved way, and the rock it lies on
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x - cx).abs() <= 3 && z < 12 { if (x + z) % 2 == 0 { SANDSTONE_BRICK } else { TILE_TERRACOTTA } } else if (x * 3 + z * 7) % 8 < 3 { CRACKED_EARTH } else { SAND });
    k.fill((cx - 12, PIT - 1, cz - 12), (cx + 12, 0, cz + 12), stone);
    // ---- the lowest of its coils, which is hollow; and one more on top
    let (lo, hi) = (v(0.0, 0.0, 4.0), v(w as f32, 16.0, d as f32));
    k.sculpt(lo, hi, move |p| coil(p, low, R, FAT).0, move |p| { let (_, u, w) = coil(p, low, R, FAT); hide.at(u, w) });
    let up = v(mx, 11.7, mz);
    k.sculpt(lo, hi, move |p| coil(p, up, 10.0, 3.3).0, move |p| { let (_, u, w) = coil(p, up, 10.0, 3.3); hide.at(u + 2.0, w) });
    k.carve(lo, hi, move |p| coil(p, low, R, FAT).0 < -1.05 && p.y > 1.0, |_| AIR);
    for z in 0..d {
        for x in 0..w {
            let q = (x as f32 + 0.5 - mx).hypot(z as f32 + 0.5 - mz);
            if (8.4..17.4).contains(&q) {
                k.put(x, 0, z, if (x + z) % 2 == 0 { TILE_TERRACOTTA } else { SANDSTONE_BRICK });
            }
        }
    }
    // its tail comes down over the outside, and lies in front of the gate as though it had been forgotten there
    let tail = [(v(mx + 6.4, 11.8, mz - 7.8), 3.0), (v(mx + 11.2, 10.4, mz - 11.8), 2.6), (v(mx + 15.0, 6.4, mz - 14.6), 2.3), (v(mx + 16.6, 2.4, mz - 17.4), 1.9), (v(mx + 14.6, 1.5, mz - 20.6), 1.4), (v(mx + 10.6, 1.2, mz - 21.4), 0.9), (v(mx + 7.6, 1.0, mz - 20.6), 0.35)];
    k.sculpt(v(cx as f32, 0.0, 0.0), v(w as f32, 16.0, mz), move |p| along(&tail, p).0, move |p| { let (_, u) = along(&tail, p); hide.at(u, if p.y < 1.0 { 0.9 } else { 0.3 }) });
    // ---- rooms in it, each with a wall across the snake and a door in the wall
    let hall = |k: &Work, x: i32, z: i32| { let q = (x as f32 + 0.5 - mx).hypot(z as f32 + 0.5 - mz); k.free(x, 1, z) && (8.6..17.0).contains(&q) };
    let across = |k: &mut Work, along_x: bool, at: i32, from: i32, to: i32, door: i32| {
        for i in from..=to {
            let (x, z) = if along_x { (i, at) } else { (at, i) };
            for y in 1..=8 {
                if hall(k, x, z) || y > 1 && k.free(x, y, z) && coil(v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5), low, R, FAT).0 < 0.0 {
                    k.put(x, y, z, if y == 5 { hide.trim } else { stone });
                }
            }
        }
        let (x, z) = if along_x { (door, at) } else { (at, door) };
        k.fill((x, 1, z), (x, 2, z), AIR);
        k.door(x, 1, z, if along_x { S } else { E }, DOOR_PLANK);
    };
    for q in [-1, 1] {
        let (a, b) = if q > 0 { (cx + 8, cx + 17) } else { (cx - 17, cx - 8) };
        across(k, true, cz, a, b, cx + q * 13);
        across(k, true, cz + 8, if q > 0 { cx + 5 } else { cx - 15 }, if q > 0 { cx + 15 } else { cx - 5 }, cx + q * 10);
        across(k, false, cx + q * 4, cz + 8, cz + 17, cz + 13);
        across(k, false, cx + q * 3, cz - 17, cz - 8, cz - 13);
    }
    // ---- the gate: between two leaning walls, under everything
    k.hull((cx - 6, 1, 4), (cx + 6, 9, 9), |x, y, z| (x - cx).abs() as f32 <= 6.3 - y as f32 * 0.15 && z as f32 >= 4.0 + y as f32 * 0.12, |x, y, _| if y >= 8 { hide.trim } else if (x - cx).abs() >= 4 && y % 3 == 0 { SANDSTONE_GLYPH } else { stone });
    k.fill((cx - 5, 1, 5), (cx + 5, 7, 9), stone);
    k.fill((cx - 6, 9, 4), (cx + 6, 9, 9), stone);
    k.put(cx - 7, 9, 4, KEEP);
    k.soften((cx - 7, 1, 3), (cx + 7, 8, 9));
    gate(k, mx, (3, cz - 8), 2.5, 1, 3.0);
    for z in 4..=cz - 8 {
        for x in cx - 2..=cx + 2 {
            k.put(x, 0, z, if (x + z) % 2 == 0 { SANDSTONE_BRICK } else { TILE_TERRACOTTA });
        }
    }
    for z in [6, 10, 14] {
        k.put(cx, 5, z, st(LANTERN, 1));
    }
    k.fill((cx - 2, 5, 5), (cx + 2, 5, 5), st(BARS, shape::PANE));
    for x in cx - 2..=cx + 2 {
        k.soft(x, 4, 5, st(BARS, shape::THIN));
    }
    k.badge((cx, 10, 5), 1, true);
    // ---- inside its ring one walks round the pit, under the bulge of it
    for z in cz - 9..=cz + 9 {
        for x in cx - 9..=cx + 9 {
            let q = (x as f32 + 0.5 - mx).hypot(z as f32 + 0.5 - mz);
            let e = (x - cx).abs().max((z - cz).abs());
            if q < 9.4 {
                k.put(x, 0, z, if e == 7 { hide.trim } else if (x + z) % 2 == 0 { SANDSTONE_BRICK } else { SANDSTONE });
                if e < 7 {
                    for y in PIT + 1..=0 {
                        k.put(x, y, z, AIR);
                    }
                }
            }
        }
    }
    k.fill((cx - 6, PIT + 1, cz - 6), (cx + 6, 0, cz + 6), AIR);
    k.floor((cx - 11, cz - 11, cx + 11, cz + 11), PIT, |x, z| { let q = (x - cx).abs().max((z - cz + 3).abs()); if q == 2 { TILE_STAR } else if q < 2 { BLACK_MARBLE } else if (x + z) % 3 == 0 { SAND } else { SANDSTONE } });
    for (r, dir) in [((cx - 11, cz - 6, cx - 7, cz + 6), E), ((cx + 7, cz - 6, cx + 11, cz + 6), W), ((cx - 6, cz - 11, cx + 6, cz - 7), S)] {
        k.cells(r, (PIT + 1, PIT + 5), dir, 3, stone);
    }
    for i in -6..=6 {
        for (x, z) in [(cx + i, cz - 7), (cx - 7, cz + i), (cx + 7, cz + i), (cx + i, cz + 7)] {
            k.put(x, PIT + 5, z, SANDSTONE_GLYPH);
            if !(z == cz + 7 && i.abs() <= 2) {
                k.soft(x, 1, z, MASHRAB);
            }
        }
    }
    for (a, b) in [(-7, -7), (7, -7), (-7, 7), (7, 7)] {
        k.fill((cx + a, 1, cz + b), (cx + a, 1, cz + b), stone);
        k.put(cx + a, 2, cz + b, LANTERN);
    }
    // the stair of judgement. One stands on it, and goes down
    k.flight((cx + 2, PIT + 1, cz), S, -PIT, 5, stone, stone);
    for x in [cx - 3, cx + 3] {
        for i in 0..=6 {
            k.fill((x, PIT + 1, cz + i), (x, PIT + 1 + i, cz + i), if i % 2 == 0 { SANDSTONE_GLYPH } else { stone });
        }
        k.put(x, PIT + 2, cz, LANTERN);
        k.fill((x, 1, cz + 6), (x, 1, cz + 6), stone);
    }
    k.prop(p::PILLORY, mx, PIT as f32 + 1.0, mz - 3.0, 2.0);
    for x in [cx - 5, cx + 5] {
        for z in [cz - 5, cz + 5] {
            k.prop(p::BRAZIER, x as f32 + 0.5, PIT as f32 + 1.0, z as f32 + 0.5, 0.0);
            k.put(x, PIT + 4, if z < cz { cz - 6 } else { cz + 6 }, st(LANTERN, 0));
        }
    }
    // at the head of it the one who asks, with his back to the wall
    let away = (cz + 8..cz + 18).rev().find(|z| k.free(cx, 1, *z)).unwrap_or(cz + 15);
    for z in cz + 7..=cz + 11 {
        for x in cx - 3..=cx + 3 {
            for y in 1..=ogive((x - cx) as f32, 3.6, 3.2).round() as i32 {
                if !k.free(x, y, z) {
                    k.put(x, y, z, AIR);
                }
            }
        }
    }
    k.fill((cx - 2, 1, away - 1), (cx + 2, 1, away), hide.belly);
    k.fill((cx - 2, 1, away - 2), (cx + 2, 1, away - 2), st(hide.belly, shape::STAIR + S as u16));
    k.prop(if k.o.tier >= 2 { p::THRONE } else { p::CARVED_CHAIR }, mx, 2.0, away as f32 + 0.3, 0.0);
    k.bench(ST_DESK, cx - 2, 1, cz + 11, E);
    k.prop(p::SCALE, cx as f32 + 2.5, 2.0, away as f32 - 0.4, 0.0);
    k.put(cx, 7, cz + 12, st(LANTERN, 1));
    k.place("court", (cx - 3, cz + 8, cx + 3, away), 1);
    // ---- where one is received
    let y = 1.0;
    k.bench(ST_GUARD, cx + 7, 1, cz - 13, W);
    k.prop(p::DESK, cx as f32 + 6.4, y, mz - 13.0, 1.0);
    k.prop(p::PAPYRUS, cx as f32 + 6.4, y + 25.0 / 32.0, mz - 12.8, 3.0);
    k.bench(ST_DESK, cx + 10, 1, cz - 9, N);
    k.bench(ST_BOARD, cx + 11, 1, cz - 12, W);
    k.prop(p::CLAY_BENCH, cx as f32 + 14.0, y, mz - 5.0, 3.0);
    k.prop(p::CLAY_BENCH, cx as f32 + 10.6, y, mz - 3.0, 1.0);
    k.prop(p::PALM_LAMP, cx as f32 + 15.0, y, mz - 2.4, 0.0);
    k.place("police", (cx + 4, cz - 15, cx + 15, cz - 1), 1);
    // to the other side of the gate one waits for somebody, with tea
    k.prop(p::DIVAN, cx as f32 - 8.0, y, mz - 13.6, 2.0);
    k.prop(p::DIVAN, cx as f32 - 14.6, y, mz - 5.0, 1.0);
    k.prop(p::TRAY_TABLE, cx as f32 - 10.6, y, mz - 9.0, 0.0);
    k.prop(p::MINT_TEA, cx as f32 - 10.6, y + 0.5, mz - 9.0, 0.0);
    k.prop(p::COOLING_JARS, cx as f32 - 10.0, y, mz - 2.6, 0.0);
    k.place("reception", (cx - 15, cz - 15, cx - 4, cz - 1), 1);
    // spears, shields; the captain; soup; mats
    for (i, a) in [(0, 0.27f32), (1, 0.295), (2, 0.32), (3, 0.345)] {
        let (s, c) = (a * std::f32::consts::TAU).sin_cos();
        k.prop([p::WEAPON_RACK, p::ARMOUR, p::WEAPON_RACK, p::ARMOUR][i], mx + s * 15.2, y, mz - c * 15.2, (a + 0.5) * 4.0);
        k.prop([p::BEDROLL, p::TRUNK, p::BEDROLL, p::BEDROLL][i], mx - s * 14.6, y, mz - c * 14.6, (0.5 - a) * 4.0);
        k.prop([p::BEDROLL, p::BEDROLL, p::TRUNK, p::BEDROLL][i], mx - s * 11.2, y, mz - c * 11.2, (0.5 - a) * 4.0);
    }
    k.bench(ST_WORKBENCH, cx + 11, 1, cz + 4, E);
    k.place("armoury", (cx + 9, cz + 1, cx + 16, cz + 7), 1);
    k.place("barracks", (cx - 16, cz + 1, cx - 9, cz + 7), 1);
    k.bench(ST_DESK, cx + 9, 1, cz + 12, W);
    k.prop(p::SAFE, cx as f32 + 6.0, y, cz as f32 + 15.0, 0.0);
    k.prop(p::LION_BED, cx as f32 + 6.2, y, cz as f32 + 10.4, 1.0);
    k.place("office", (cx + 5, cz + 9, cx + 12, cz + 15), 1);
    k.bench(ST_STOVE, cx - 6, 1, cz + 15, N);
    k.supper(p::LONG_TABLE, cx as f32 - 7.8, y, cz as f32 + 12.4, true, p::STOOL, &[p::FLATBREAD, p::STEW, p::DATES]);
    k.place("messhall", (cx - 12, cz + 9, cx - 5, cz + 15), 1);
    // light in it by day through slits, and by night out of them
    for i in 0..40 {
        let a = i as f32 / 40.0 * std::f32::consts::TAU;
        let (s, c) = a.sin_cos();
        for (from, to, y) in [(19.0f32, 16.0f32, 4), (7.0, 9.5, 4)] {
            if i % 2 == 0 && to > 10.0 || i % 4 == 1 && to < 10.0 {
                let n = 24;
                let out = (0..=n).map(|q| from + (to - from) * q as f32 / n as f32).map(|r| ((mx + s * r).floor() as i32, (mz - c * r).floor() as i32));
                let mut wall: Vec<(i32, i32)> = out.filter(|(x, z)| !k.free(*x, y, *z)).collect();
                wall.dedup();
                if (wall.is_empty()) || (s.abs() * 19.0 < 7.0 && c > 0.0) {
                    continue;
                }
                for (x, z) in &wall {
                    k.put(*x, y, *z, AIR);
                }
                let (x, z) = wall[0];
                k.put(x, y, z, if to > 10.0 { GLASS_AMBER } else { MASHRAB });
            }
        }
        if i % 5 == 2 {
            let (x, z) = ((mx + s * R).floor() as i32, (mz - c * R).floor() as i32);
            let y = (3..10).find(|y| !k.free(x, *y, z)).unwrap_or(8) - 1;
            k.soft(x, y, z, st(LANTERN, 1));
        }
    }
    // ---- the front of the snake; up through its throat, and out by its mouth onto its tongue, from where one sees the whole town
    let root = v(mx, 11.7, mz - 10.0);
    rearing(k, root, 1.0, hide);
    let (tx, tz) = (cx, cz - 13);
    let jaw = (root.y + 18.0).floor() as i32;
    for y in 7..=jaw {
        for a in -1..=1 {
            for b in -1..=1 {
                if (a, b) != (0, 0) {
                    k.soft(tx + a, y, tz + b, hide.back);
                }
            }
        }
    }
    // (a room over the gate, where the rope of the grating is)
    k.fill((cx - 5, 6, cz - 16), (cx + 5, 6, cz - 9), stone);
    for z in cz - 15..=cz - 10 {
        for x in cx - 5..=cx + 5 {
            for y in 7..=8 {
                if coil(v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5), low, R, FAT).0 < -0.7 {
                    k.put(x, y, z, AIR);
                }
            }
        }
    }
    k.ladder(cx + 5, cz - 12, 1, 6, W);
    k.fill((cx + 4, 1, cz - 12), (cx + 4, 6, cz - 12), stone);
    k.fill((cx + 5, 7, cz - 12), (cx + 5, 8, cz - 12), AIR);
    k.ladder(tx, tz, 7, jaw, S);
    k.fill((tx, 7, tz + 1), (tx, jaw, tz + 1), hide.back);
    for y in (13..jaw - 2).step_by(6) {
        k.put(tx - 1, y, tz, LAMP_WARM);
    }
    k.fill((cx - 1, jaw + 1, tz - 5), (cx + 1, jaw + 2, tz - 1), AIR);
    k.fill((tx, jaw + 1, tz), (tx, jaw + 2, tz), AIR);
    let lip = tz - 6;
    for z in lip..=tz - 1 {
        for x in cx - 2..=cx + 2 {
            if (x - cx).abs() < 2 || z > lip {
                k.put(x, jaw, z, if (x - cx).abs() < 2 { PLASTER_RED } else { hide.belly });
                if z == lip || (x - cx).abs() == 2 {
                    k.soft(x, jaw + 1, z, st(MARBLE, shape::THIN));
                }
            }
        }
    }
    k.fill((cx - 1, jaw + 1, lip), (cx + 1, jaw + 1, lip), st(MARBLE, shape::THIN));
    k.fill((cx - 1, jaw + 2, lip), (cx + 1, jaw + 2, lip), AIR);
    for x in [cx - 2, cx + 2] {
        k.put(x, jaw + 3, lip, st(MARBLE, shape::POST));
        k.put(x, jaw + 2, lip, st(MARBLE, shape::POST));
        k.soft(x, jaw + 1, lip, st(MARBLE, shape::THIN));
    }
    k.put(cx - 1, jaw + 2, tz - 1, st(LANTERN, 1));
    k.prop(p::STOOL, cx as f32 + 1.4, jaw as f32 + 1.0, tz as f32 - 1.2, 1.0);
    k.place("guardpost", (cx - 1, tz - 5, cx + 1, tz - 1), jaw + 1);
    tongue(k, v(mx, jaw as f32 + 0.3, lip as f32 - 0.4), 4);
    // ---- the scales
    let (sy, sz) = (8.0, mz - 2.0);
    k.fill((cx - 7, 11, cz - 2), (cx + 7, 11, cz - 2), st(DARK_LOG, shape::BEAM_X));
    k.fill((cx, 9, cz - 2), (cx, 10, cz - 2), CHAIN);
    let mut b: Vec<([i16; 3], State)> = (-5..=5i16).map(|x| ([x, 0, 0], if x == 0 { hide.trim } else { st(BRASS, shape::BEAM_X) })).collect();
    b.push(([0, -1, 0], st(BRASS, shape::POST)));
    for q in [-5i16, 5] {
        b.extend((1..=3).map(|y| ([q, -y, 0], CHAIN)));
        for (x, z) in [(-1i16, -1i16), (0, -1), (1, -1), (-1, 0), (0, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
            b.push(([q + x, -4, z], st(BRASS, shape::SLAB)));
        }
    }
    // (in one of them a feather, and in the other something wrapped up)
    b.push(([5, -3, 0], st(PLASTER_WHITE, shape::POST)));
    b.push(([-5, -3, 0], st(hide.red, shape::SLAB)));
    k.mover(v(mx, sy + 0.5, sz), Motion::Swing { axis: 2, far: 0.11, every: 23.0, late: 0.0 }, b);
    // ---- in front the law, on a stone, so that nobody can say he had not heard
    let (sx, z) = (cx - 11, 4);
    k.fill((sx - 3, 1, z - 1), (sx + 3, 1, z + 2), stone);
    for y in 2..=11 {
        for x in sx - 2..=sx + 2 {
            let a = (x - sx).abs();
            if y == 11 && a == 2 {
                continue;
            }
            k.put(x, y, z, BLACK_MARBLE);
            k.put(x, y, z + 1, BLACK_MARBLE);
            if y < 9 && a < 2 {
                k.put(x, y, z, SANDSTONE_GLYPH);
                k.put(x, y, z + 1, SANDSTONE_GLYPH);
            }
        }
    }
    k.put(sx, 10, z - 1, st(hide.trim, shape::PANEL + S as u16));
    for x in [cx - 6, cx + 6] {
        k.fill((x, 1, 1), (x, 2, 1), stone);
        k.put(x, 3, 1, st(stone, shape::SLAB));
        k.flame(v(x as f32 + 0.5, 3.5, 1.5), 1);
        k.put(x, 4, 1, st(LANTERN, 0));
    }
    k.tree(Tree::Palm, 3, 1, 8);
    k.tree(Tree::Palm, 3, 1, d - 5);
    k.tree(Tree::Palm, w - 4, 1, d - 4);
    k.entry(cx, 0);
    k.storeys = 3;
    k.far([cx - 18, 0, cz - 18], [cx + 19, 9, cz + 19], 0.12, hide.back, hide.mark, true);
    k.far([cx - 13, 9, cz - 13], [cx + 14, 15, cz + 14], 0.2, hide.back, hide.mark, false);
    k.far([cx - 7, 15, cz - 15], [cx + 8, 30, cz - 11], 0.1, hide.mark, hide.trim, false);
    k.far([cx - 3, 30, cz - 21], [cx + 4, 36, cz - 11], 0.3, hide.back, hide.trim, false);
}

fn empty_throne(k: &mut Work) {
    // the masons had carved somebody sitting in it. All of them say so, and none of them agrees with another about the face. In the
    // morning the cushion is warm, and there is a dent in it, which they smooth out every evening. The fans were never told to stop
    k.sheet(56, 4);
    let (w, d) = (k.w, k.d);
    let (cx, mx) = (w / 2, (w / 2) as f32 + 0.5);
    const F: i32 = 3;
    const SEAT: i32 = 17;
    let stone = [SANDSTONE, SANDSTONE, SANDSTONE_BRICK, LIMESTONE_BRICK, LIMESTONE_BRICK][k.o.tier as usize];
    let gold = if k.o.tier >= 3 { GILT } else { BRASS };
    let blue = k.pick(&[GLAZED_LAPIS, GLAZED_LAPIS, GLAZED_GREEN]);
    let red = [PLASTER_RED, PLASTER_RED, GLAZED_OXBLOOD, GLAZED_OXBLOOD, GLAZED_OXBLOOD][k.o.tier as usize];
    // (every edge of it is laid in like this: a stripe of gold, one of blue, one of gold)
    let inlay = move |i: i32| match i.rem_euclid(6) { 0 => gold, 1 | 2 => blue, 3 => gold, 4 => red, _ => blue };
    // ---- the ground, a footstool as wide as a street with those on it who were beaten, and steps up to it
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x - cx).abs() <= 2 && z < 6 { SANDSTONE_BRICK } else if z < 10 && (x + z) % 2 == 0 { TILE_TERRACOTTA } else if z < 10 { SANDSTONE } else if (x * 3 + z * 7) % 8 < 3 { CRACKED_EARTH } else { SAND });
    k.fill((cx - 11, 0, 5), (cx + 11, F, 14), stone);
    k.fill((cx - 19, 0, 12), (cx + 19, F, d - 4), stone);
    k.fill((cx - 11, F, 5), (cx + 11, F, 5), gold);
    k.flight((cx + 6, 1, 2), S, F, 13, stone, stone);
    for q in [-1, 1] {
        for x in 7..=11 {
            k.fill((cx + q * x, 0, 4), (cx + q * x, F, 4), if x == 7 || x == 11 { gold } else { stone });
            if x % 2 == 0 {
                // bows, all of them unstrung
                k.fill((cx + q * x, 1, 4), (cx + q * x, 2, 4), blue);
            }
        }
        k.fill((cx + q * 7, F + 1, 4), (cx + q * 7, F + 1, 4), LANTERN);
        k.fill((cx + q * 11, F + 1, 4), (cx + q * 11, F + 1, 4), LANTERN);
    }
    k.floor((cx - 10, 6, cx + 10, 14), F, |x, z| if (x - cx).abs() <= 2 { TILE_STAR } else if (x + z) % 2 == 0 { SANDSTONE_BRICK } else { TILE_TERRACOTTA });
    // ---- the seat: a box as high as a house, and what holds the box together
    let (x0, x1, z0, z1) = (cx - 12, cx + 12, 15, 34);
    k.fill((x0, F, z0), (x1, SEAT, z1), stone);
    k.fill((x0 + 1, F + 1, z0 + 1), (x1 - 1, SEAT - 2, z1 - 1), AIR);
    k.fill((x0 - 1, SEAT - 1, z0 - 1), (x1 + 1, SEAT, z1), stone);
    for x in x0 - 1..=x1 + 1 {
        k.put(x, SEAT, z0 - 1, gold);
        k.put(x, SEAT - 1, z0 - 1, inlay(x - cx));
        k.put(x, SEAT - 2, z0 - 1, st(gold, shape::STAIR_TOP + S as u16));
        k.put(x, F + 1, z0, blue);
        if (x - cx).abs() < 12 {
            k.put(x, SEAT - 3, z0, gold);
            k.put(x, SEAT - 4, z0, SANDSTONE_GLYPH);
            k.put(x, SEAT - 5, z0, gold);
        }
    }
    // the door in it goes up nearly to the seat; to either side the wall is a net
    gate(k, mx, (z0 - 1, z0), 2.6, F + 1, 2.6);
    for y in F + 1..=F + 8 {
        for x in cx - 4..=cx + 4 {
            let a = (x - cx).abs();
            if a >= 3 && y < F + 7 && !k.free(x, y, z0) {
                k.put(x, y, z0, if a == 3 { gold } else if y % 2 == 0 { blue } else { red });
            }
        }
        for q in [-1, 1] {
            for a in 6..=10 {
                k.put(cx + q * a, y, z0, if a == 6 || a == 10 || y == F + 8 { gold } else if y == F + 1 { stone } else { MASHRAB });
            }
        }
    }
    // ---- the hall under it: twelve stalks of papyrus with the seat lying on them
    k.floor((x0 + 1, z0, x1 - 1, z1 - 1), F, |x, z| if (x - cx).abs() <= 1 { TILE_STAR } else if (x + z) % 2 == 0 { TILE_MOSAIC } else { SANDSTONE_BRICK });
    for z in [18, 23, 28] {
        for x in [cx - 9, cx - 4, cx + 4, cx + 9] {
            for y in F + 1..SEAT - 1 {
                let t = y - F;
                let r = if t == 1 { 1.5 } else if y >= SEAT - 4 { 1.2 + (y - SEAT + 5) as f32 * 0.45 } else { 1.05 };
                k.disc(x as f32, z as f32, r, y, if t == 1 { gold } else if y >= SEAT - 4 { if y == SEAT - 2 { gold } else if y == SEAT - 4 { red } else { blue } } else if t % 4 == 0 { inlay(t / 4) } else { LIMESTONE });
            }
        }
        for x in [cx - 6, cx, cx + 6] {
            k.hang(x, SEAT - 1, z + 2, 3, st(LANTERN, 1));
        }
    }
    for x in x0 + 1..x1 {
        for z in z0 + 1..z1 {
            // (over it the sky, as it was on one particular night)
            k.put(x, SEAT - 1, z, if (x * 7 + z * 11) % 13 == 0 { gold } else { GLAZED_LAPIS });
        }
    }
    let seat = match k.o.tier { 4 => p::GILT_CHAIR, 3 => p::ARMCHAIR, _ => p::CARVED_CHAIR };
    let y = F as f32 + 1.0;
    for q in [-1.0f32, 1.0] {
        let turn = if q < 0.0 { 1.0 } else { 3.0 };
        // (they sit between the stalks, two and two)
        for z in [20.2, 21.4, 25.2, 26.4] {
            k.prop(seat, mx + q * 2.9, y, z, turn);
        }
        for z in [20.8, 25.8] {
            k.prop(p::TRAY_TABLE, mx + q * 4.7, y, z, turn);
            k.prop(if z < 22.0 { p::DATES } else { p::MINT_TEA }, mx + q * 4.7, y + 0.5, z, turn);
            k.prop(p::DIVAN, mx + q * 6.6, y, z, turn);
        }
        for z in [20.5, 30.6] {
            k.prop(p::CLAY_BENCH, mx + q * 10.7, y, z, turn);
        }
        for z in [18.5, 23.5, 28.5] {
            k.prop(p::PALM_LAMP, mx + q * 6.6, y, z, 0.0);
        }
    }
    // at the end of it another one, of a size for people. It is wiped every day, and nobody has ever been seen to
    k.fill((cx - 2, F + 1, z1 - 3), (cx + 2, F + 1, z1 - 1), stone);
    k.fill((cx - 2, F + 1, z1 - 4), (cx + 2, F + 1, z1 - 4), st(stone, shape::STAIR + S as u16));
    k.prop(p::THRONE, mx, y + 1.0, z1 as f32 - 1.0, 0.0);
    k.prop(p::PALM_LAMP, mx - 2.0, y + 1.0, z1 as f32 - 1.0, 0.0);
    k.prop(p::PALM_LAMP, mx + 2.0, y + 1.0, z1 as f32 - 1.0, 0.0);
    k.bench(ST_DESK, cx - 6, F + 1, z1 - 3, E);
    k.bench(ST_DESK, cx + 6, F + 1, z1 - 3, W);
    k.bench(ST_GUARD, cx + 5, F + 1, z0 + 2, W);
    k.place("council", (cx - 10, z0 + 2, cx + 10, z1 - 4), F + 1);
    // ---- the arms of it are two lions, and in the lions they write
    for q in [-1i32, 1] {
        let at = |x: i32| cx + q * x;
        let (a, b) = (at(13).min(at(19)), at(13).max(at(19)));
        let (l0, l1) = (17, 33);
        for y in F + 1..=13 {
            for z in l0..=l1 {
                for x in a..=b {
                    let edge = x == a || x == b || z == l0 || z == l1;
                    let i = if x == a || x == b { z - l0 } else { x - a };
                    k.put(x, y, z, if y == F + 5 || y == 13 { if edge { inlay(i) } else { TEAK } } else if !edge { AIR } else if i % 4 == 2 && (y == F + 2 || y == F + 3 || y == F + 7 || y == F + 8) { MASHRAB } else { stone });
                }
            }
        }
        k.floor((a + 1, l0 + 1, b - 1, l1 - 1), F, |x, z| if (x + z) % 2 == 0 { TILE_TERRACOTTA } else { SANDSTONE_BRICK });
        let fur = if k.o.tier >= 3 { GILT } else { SANDSTONE };
        let mane = if k.o.tier >= 3 { blue } else { RED_SANDSTONE };
        let p3 = |x: f32, y: f32, z: f32| v(mx + q as f32 * x, y, z);
        let mut l = vec![
            // the back of it, which is where one lays one's arm
            Lump::block(p3(12.6, 13.0, 15.0).min(p3(19.6, 13.0, 15.0)), p3(12.6, 20.4, 35.0).max(p3(19.6, 20.4, 35.0)), 2.6, fur),
            Lump::egg(p3(16.1, 18.0, 16.5), v(4.0, 5.0, 4.2), fur),
            // the mane, a wheel of it
            Lump::egg(p3(16.1, 22.6, 14.6), v(5.3, 5.9, 2.6), mane),
            Lump::egg(p3(16.1, 23.0, 12.4), v(3.4, 3.7, 3.2), fur),
            Lump::egg(p3(16.1, 21.6, 9.8), v(1.9, 1.6, 1.9), fur),
            Lump::egg(p3(16.1, 22.4, 8.4), v(0.9, 0.6, 0.6), OBSIDIAN),
            Lump::egg(p3(13.4, 26.2, 13.2), v(1.0, 1.3, 0.8), fur),
            Lump::egg(p3(18.8, 26.2, 13.2), v(1.0, 1.3, 0.8), fur),
        ];
        for x in [14.0f32, 18.2] {
            l.extend(lumps(&[(p3(x, 15.0, 15.0), 1.9), (p3(x, 9.0, 14.4), 1.55), (p3(x, F as f32 + 2.0, 14.4), 1.45)], fur));
            l.push(Lump::egg(p3(x, F as f32 + 1.5, 12.8), v(1.6, 1.3, 2.3), fur));
            l.extend(lumps(&[(p3(x, 15.0, 34.4), 2.1), (p3(x, 8.0, 35.6), 1.4), (p3(x, F as f32 + 1.6, 35.0), 1.3)], fur));
        }
        k.model(&l, 0.45);
        // (rays in the wheel)
        for i in 0..20 {
            let t = i as f32 / 20.0 * std::f32::consts::TAU;
            let c = p3(16.1, 22.6, 12.6);
            let (x, y) = ((c.x + t.sin() * 4.6).floor() as i32, (c.y - t.cos() * 5.1).floor() as i32);
            for z in 11..15 {
                if !k.free(x, y, z) {
                    k.put(x, y, z, gold);
                    break;
                }
            }
        }
        for x in [14.6f32, 17.6] {
            let e = p3(x, 23.8, 9.6);
            let (x, y) = (e.x.floor() as i32, e.y.floor() as i32);
            if let Some(z) = (7..14).find(|z| !k.free(x, y, *z)) {
                k.put(x, y, z, LAMP_WARM);
                k.put(x, y - 1, z, OBSIDIAN);
            }
        }
        let tail = [(p3(16.0, 17.0, 35.4), 0.9), (p3(17.0, 16.0, 38.0), 0.8), (p3(19.0, 19.0, 39.4), 0.7), (p3(18.4, 24.0, 39.8), 0.7), (p3(16.4, 26.6, 39.6), 1.3)];
        k.curve(&tail, fur);
        // in and out of it from the hall, and a flight to its upper floor
        for z in [21, 25, 26, 27] {
            if z == 21 { continue }
            k.fill((at(12), F + 1, z), (at(13), F + 3, z), if z == 26 { AIR } else { stone });
        }
        k.fill((at(12), F + 3, 26), (at(13), F + 3, 26), gold);
        k.door(at(13), F + 1, 26, if q > 0 { E } else { W }, DOOR_PLANK);
        let sx = at(18);
        k.flight((sx, F + 1, 23), S, 5, 1, TEAK, TEAK);
        k.fill((sx, F + 5, 21), (sx, F + 5, 22), TEAK);
        k.brink((a + 1, l0 + 1, b - 1, l1 - 1), F + 5, st(MASHRAB, shape::PANE));
        for z in [20, 29] {
            k.put(at(16), F + 4, z, st(LANTERN, 1));
            k.put(at(16), 12, z, st(LANTERN, 1));
        }
        k.room_from("offices", (a + 1, l0 + 1, b - 1, l1 - 1), F + 1, F + 5, &[(at(14), 26), (sx, 22)]);
        k.room_from(if q > 0 { "study" } else { "office" }, (a + 1, l0 + 1, b - 1, l1 - 1), F + 6, 13, &[(sx, 28)]);
    }
    // ---- the back of it, higher than anything has a right to be here, and written on
    let (b0, b1, top) = (z1 + 1, z1 + 7, 46);
    k.fill((x0 - 1, F, b0), (x1 + 1, top, b1), stone);
    for y in SEAT + 1..=top + 4 {
        for x in x0 - 1..=x1 + 1 {
            let a = (x - cx).abs();
            let high = top + if a < 9 { 2 - a / 5 } else { 0 };
            if y > high {
                continue;
            }
            // seen from the front: a border of three stripes, a field, and the sun coming up in the field over water
            let e = (13 - a).min(high - y);
            let s = (y - 36) as f32;
            let sun = ((x - cx) as f32).hypot(s);
            // (and there the gold is rubbed off, as high as the shoulders and as wide as the back of somebody)
            let worn = y < 31 && (x - cx).abs() < 7 - (y - 18) / 5 && (x * 7 + y * 3) % 11 != 0;
            let ray = ((x - cx) as f32).atan2(s) / std::f32::consts::TAU * 20.0;
            let m = if e == 0 || e == 2 { gold } else if e == 1 { inlay(if a == 12 { y } else { x - cx }) } else if sun < 3.6 { if sun > 2.6 { gold } else { red } } else if s > -2.0 && sun < 9.0 && (ray - ray.round()).abs() * sun < 0.55 { gold } else if worn { stone } else if y < 30 { match (y + ((x - cx).rem_euclid(6) - 3).abs()).rem_euclid(5) { 0 => gold, 1 | 2 => blue, _ => GLAZED_LAPIS } } else if y < 32 { SANDSTONE_GLYPH } else { stone };
            k.put(x, y, b0, m);
            if y > top {
                k.fill((x, y, b0 + 1), (x, y, b1), stone);
            }
        }
    }
    for z in b0..=b1 {
        for q in [-1, 1] {
            for y in F + 1..=top {
                k.put(cx + q * 13, y, z, if z == b0 || z == b1 { gold } else if y % 7 == 0 { inlay(y / 7) } else { stone });
            }
        }
    }
    // behind, where nobody was ever meant to stand: ribs from top to bottom, and what was decided, floor by floor
    for x in x0..=x1 {
        let rib = (x - cx).rem_euclid(5) == 0;
        for y in F + 1..top {
            if (y - F) % 7 == 0 || (y - F) % 7 == 6 {
                k.put(x, y, b1, if (y - F) % 7 == 0 { SANDSTONE_GLYPH } else { gold });
            }
            if rib {
                k.put(x, y, b1 + 1, st(stone, if (y - F) % 7 == 0 { shape::CUBE } else { shape::PANEL + N as u16 }));
            }
        }
    }
    for q in [-1.0f32, 1.0] {
        // the knobs of it: two birds that saw everything
        let g = |x: f32, y: f32, z: f32| v(mx + q * 11.0 + x, top as f32 + 1.0 + y, b0 as f32 + 3.0 + z);
        let hawk = [Lump::egg(g(0.0, 2.6, 0.4), v(2.1, 3.0, 2.2), blue), Lump::egg(g(0.0, 5.9, -0.8), v(1.6, 1.6, 1.7), gold), Lump::limb(g(0.0, 5.7, -2.2), g(0.0, 5.0, -3.1), 0.7, 0.3, OBSIDIAN), Lump::limb(g(-1.8, 3.6, 0.6), g(-1.2, 0.0, 2.8), 0.9, 0.5, gold), Lump::limb(g(1.8, 3.6, 0.6), g(1.2, 0.0, 2.8), 0.9, 0.5, gold), Lump::limb(g(0.0, 0.8, 1.6), g(0.0, -0.4, 3.6), 1.0, 0.6, blue)];
        k.model(&hawk, 0.3);
    }
    // in the back of it, floor over floor, everything that was ever decided. The stair is at one end
    let floors = [F, F + 7, SEAT, SEAT + 7, SEAT + 14, SEAT + 21];
    for (i, y) in floors.iter().enumerate() {
        let up = floors.get(i + 1).copied().unwrap_or(y + 7);
        k.fill((x0, y + 1, b0 + 1), (x1, up - 1, b1 - 1), AIR);
        k.fill((x0, *y, b0 + 1), (x1, *y, b1 - 1), if i == 0 { TILE_TERRACOTTA } else { TEAK });
        for x in x0 + 6..=x1 {
            let tall = if i == 2 { 3 } else { 4 };
            if (x - x0) % 5 != 0 {
                for h in 1..=tall {
                    k.put(x, y + h, b1 - 1, if (x * 5 + h * 3 + i as i32) % 7 == 0 { st(SANDSTONE_GLYPH, shape::SLAB) } else if (x + h) % 3 == 0 { ADOBE } else { SANDSTONE_GLYPH });
                }
            } else {
                k.fill((x, y + 1, b1 - 1), (x, up - 1, b1 - 1), TEAK);
            }
        }
        for x in (x0 + 8..x1).step_by(6) {
            k.put(x, up - 1, b0 + 3, st(LANTERN, 1));
            for h in 5..=if i == 2 { 5 } else { 6 } {
                k.put(x, y + h - 1, b1, if i % 2 == 0 { GLASS_AMBER } else { MASHRAB });
            }
        }
    }
    // (one stair to a floor, back and forth along the wall)
    for (i, y) in floors.iter().enumerate().take(5) {
        let (from, dir) = if i % 2 == 0 { (x0 + 1, E) } else { (x0 + 7, W) };
        let z = if dir == E { b0 + 1 } else { b0 + 2 };
        k.fill((x0, y + 7, b0 + 1), (x0 + 8, y + 7, b0 + 2), TEAK);
        for s in 0..7 {
            let x = if dir == E { from + s } else { from - s };
            k.fill((x, y + 2 + s, z), (x, y + 7, z), AIR);
        }
        k.flight((from, y + 1, z), dir, 7, 1, TEAK, KEEP);
    }
    for y in floors.iter().skip(1) {
        k.brink((x0, b0 + 1, x1, b1 - 1), *y, st(MASHRAB, shape::PANE));
    }
    for (i, y) in floors.iter().enumerate() {
        match i {
            0 => { k.bench(ST_DESK, cx + 4, y + 1, b0 + 2, S); k.prop(p::LONG_TABLE, mx - 1.0, *y as f32 + 1.0, b0 as f32 + 3.0, 1.0); }
            1 => { k.bench(ST_REGISTER, cx + 6, y + 1, b0 + 2, S); k.prop(p::STOOL, mx + 1.0, *y as f32 + 1.0, b0 as f32 + 3.4, 0.0); }
            2 => { k.prop(p::DIVAN, cx as f32 + 9.0, *y as f32 + 1.0, b0 as f32 + 1.6, 2.0); k.prop(p::WATER_CLOCK, cx as f32 + 5.0, *y as f32 + 1.0, b0 as f32 + 1.8, 2.0); }
            3 => { k.bench(ST_LECTERN, cx + 5, y + 1, b0 + 2, S); }
            _ => { k.prop(p::TELESCOPE, cx as f32 + 7.0, *y as f32 + 1.0, b0 as f32 + 3.0, 0.0); }
        }
        k.place(["library", "archive", "lounge", "library", "archive", "observatory"][i], (x0 + 8, b0 + 1, x1, b1 - 2), y + 1);
    }
    // from the hall into it, and out of it onto the seat
    for (y, x) in [(F, cx + 8), (F, cx - 8), (SEAT, cx + 11), (SEAT, cx - 11)] {
        if y == F && x < cx { continue }
        k.fill((x, y + 1, z1), (x, y + 2, b0), AIR);
        k.put(x, y, b0, TEAK);
        k.door(x, y + 1, b0, S, DOOR_PLANK);
    }
    // ---- a cushion, and a railing along the front of the seat for whoever has to speak from it
    let (cu, cv) = (mx, 25.0f32);
    k.hull((cx - 9, SEAT + 1, 17), (cx + 9, SEAT + 4, 33), |x, y, z| {
        let (a, b) = ((x as f32 + 0.5 - cu) / 9.4, (z as f32 + 0.5 - cv) / 8.2);
        let q = (a.powi(4) + b.powi(4)).powf(0.25);
        let dent = 1.9 * (1.0 - (a / 0.55).powi(2) - ((b - 0.1) / 0.62).powi(2)).max(0.0).sqrt();
        q <= 1.0 && (y - SEAT) as f32 <= 0.6 + 3.2 * (1.0 - q.powi(5)).max(0.0).sqrt() - dent
    }, |x, y, z| if (x - cx).abs() == 9 || z == 17 { gold } else if y == SEAT + 1 && (x + z) % 5 == 0 { gold } else { CLAD_RED });
    for z in 17..=33 {
        for x in cx - 9..=cx + 9 {
            for y in SEAT + 1..=SEAT + 4 {
                if !k.free(x, y, z) && k.free(x, y + 1, z) && id(k.c.get(x, y, z)) == CLAD_RED {
                    k.put(x, y, z, if (x - cx) % 4 == 0 && z % 4 == 0 { DAMASK_GOLD } else { DAMASK_RED });
                }
                if !k.free(x, y, z) && id(k.c.get(x, y, z)) == CLAD_RED { k.put(x, y, z, DAMASK_RED) }
            }
        }
    }
    for x in x0 - 1..=x1 + 1 {
        if k.free(x, SEAT + 1, z0 - 1) {
            k.put(x, SEAT + 1, z0 - 1, if (x - cx) % 6 == 0 { gold } else { MASHRAB });
        }
        if (x - cx).abs() == 6 {
            k.put(x, SEAT + 2, z0 - 1, LANTERN);
        }
    }
    k.focus(cx, SEAT + 1, z0, N);
    // ---- two fans, as tall as trees, that nobody is holding
    for q in [-1.0f32, 1.0] {
        let l = |a: (f32, f32), b: (f32, f32), r0: f32, r1: f32, m: Id| Lump::limb(v(a.0 + 0.5, a.1, 0.5), v(b.0 + 0.5, b.1, 0.5), r0, r1, m);
        let mut f = vec![l((0.0, 0.0), (0.0, 13.0), 0.45, 0.45, gold), Lump::egg(v(0.5, 13.0, 0.5), v(1.8, 1.4, 0.8), gold)];
        for i in 0..9 {
            let t = (i as f32 - 4.0) / 4.0 * 1.45;
            let (s, c) = t.sin_cos();
            f.push(l((s * 1.6, 13.0 + c * 1.4), (s * 6.4, 13.4 + c * 6.4), 0.55, 0.95, if i % 2 == 0 { SAILCLOTH } else { blue }));
            f.push(Lump::egg(v(0.5 + s * 6.9, 13.4 + c * 6.9, 0.5), v(1.0, 1.0, 0.6), red));
        }
        k.mover(v(mx + q * 16.5, 20.6, 36.5), Motion::Swing { axis: 2, far: 0.16, every: 6.4, late: if q > 0.0 { 0.0 } else { 0.5 } }, cast_model(&f, 0.0));
        let x = (mx + q * 16.5).floor() as i32;
        k.fill((x - 1, F + 1, 36), (x + 1, 19, 37), stone);
        k.fill((x - 1, 20, 36), (x + 1, 20, 37), gold);
        // and in the square two needles, from somewhere where they are missed
        let (nx, nz) = (cx + q as i32 * 17, 5);
        k.fill((nx - 2, 1, nz - 2), (nx + 2, 1, nz + 2), stone);
        for y in 2..=21 {
            let r = if y < 12 { 1 } else { 0 };
            for a in -r..=r {
                for b in -r..=r {
                    let edge = a != 0 && b != 0;
                    k.put(nx + a, y, nz + b, if y > 19 { gold } else if y >= 12 { RED_SANDSTONE } else if edge { RED_SANDSTONE } else { SANDSTONE_GLYPH });
                }
            }
        }
        k.put(nx, 22, nz, st(gold, shape::POST));
        k.prop(p::BRAZIER, mx + q * 12.6, 1.0, 2.0, 0.0);
        k.tree(Tree::Palm, cx + q as i32 * 20, 1, 9);
        k.tree(Tree::Palm, cx + q as i32 * 20, 1, 41);
    }
    k.badge((cx, F + 7, z0 - 2), 1, false);
    for y in F + 7..F + 18 {
        for x in cx - 6..=cx + 6 {
            if !k.free(x, y, z0 - 2) && k.free(x, y, z0 - 1) {
                k.put(x, y, z0 - 1, blue);
            }
        }
    }
    k.entry(cx, 0);
    k.storeys = 4;
    k.far([x0 - 1, 0, 13], [x1 + 2, SEAT, z1], 0.0, stone, red, true);
    k.far([x0 - 1, 0, b0], [x1 + 2, top + 2, b1 + 1], 0.0, stone, gold, true);
    for q in [-1i32, 1] {
        let (a, b) = ((cx + q * 13).min(cx + q * 19), (cx + q * 13).max(cx + q * 19));
        k.far([a, 0, 13], [b + 1, 20, 36], 0.1, stone, gold, true);
        k.far([a, 18, 8], [b + 1, 28, 17], 0.4, gold, blue, false);
    }
}
